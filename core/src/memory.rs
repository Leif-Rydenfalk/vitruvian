//! The rooms of the complex: each is a place somebody remembers from when
//! they were small.
//!
//! A kind of room is one line in the table: how much floor and height it
//! needs, how far it opens to the corridor, what its floor and its walls are
//! made of, which loose things may stand about in it, and the rule that
//! fills it. The rule is given the largest rectangle that was found in the
//! room and fills any size of it: more lanes, more rows, a longer train.
//!
//! Two kinds can be merged. Then the filling is of the one and the floor,
//! the walls and the light are of the other, and that is how a skate park
//! comes to lie under a sky of stars.

use crate::memories::*;
use crate::scifi::*;
use crate::terraces::*;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::slides::{self, abs};

/// The rectangle that is to be filled. Its middle is the origin, the long
/// side lies along x, and the door is towards minus y.
pub struct At {
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub col: [Mat; 3],
}

/// Circles of floor that are taken: nothing loose is put on them.
pub type Taken = Vec<(V2, f64)>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Floor {
    Plain,
    Check,
    Stripe,
    Rings,
    Islands,
    Diamond,
    Dots,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Light {
    Lamps,
    Stars,
    Strips,
    Globes,
}

pub struct Memory {
    pub name: &'static str,
    /// Floor inside the rectangle: at least, and what is too much.
    pub least: f64,
    pub most: f64,
    /// The least width of its narrow side, and the least clear height.
    pub side: f64,
    pub high: f64,
    /// How far the front is of glass: 0 a wall, 1 all glass.
    pub open: f64,
    pub floor: (Mat, Mat, Floor),
    pub wall: (Mat, Mat),
    pub light: Light,
    pub fill: &'static [&'static str],
    /// How many loose things for each hundred square metres.
    pub thick: f64,
    pub draw: fn(&mut Model, &At, &mut Taken, &mut Rng),
}

/// Where the rooms after pictures begin in the table.
pub const PICTURES: usize = 33;

macro_rules! kinds {
    ($($name:literal $least:literal $most:literal $side:literal $high:literal $open:literal, $a:ident $b:ident $f:ident, $w:ident $v:ident $l:ident, [$($t:literal),*] $k:literal $d:ident;)*) => {
        pub const KINDS: &[Memory] = &[$(Memory {
            name: $name, least: $least, most: $most, side: $side, high: $high, open: $open,
            floor: (Mat::$a, Mat::$b, Floor::$f), wall: (Mat::$w, Mat::$v), light: Light::$l, fill: &[$($t),*], thick: $k, draw: $d,
        }),*];
    };
}

kinds! {
    // name, least, most, side, high, glass, floor, walls, light, loose things
    "toilets and changing" 12.0 60.0 2.4 2.6 0.0, PoolTile WetDeck Check, Tile Aqua Strips, [] 0.0 changing;
    "skate park" 150.0 900.0 9.0 4.4 0.8, Concrete Concrete Plain, Concrete Coral Strips, [] 0.0 skate;
    "ball pit" 30.0 240.0 5.0 3.0 1.0, Rubber Aqua Dots, Citrus Aqua Globes, ["animals on springs"] 1.5 ball_pit;
    "tiled pool rooms" 60.0 700.0 7.0 3.4 0.3, PoolTile Tile Plain, Tile PoolTile Lamps, [] 0.0 pool_rooms;
    "games arcade" 40.0 260.0 5.0 2.8 0.7, Rug Violet Islands, DarkMetal Violet Strips, ["photo booth", "table football", "table tennis", "vending machines"] 3.0 arcade;
    "bowling alley" 150.0 600.0 7.0 3.2 0.7, Oak FloorWood Plain, Violet DarkTimber Strips, [] 0.0 bowling;
    "cinema" 70.0 340.0 7.0 4.2 0.0, Rug RedPaint Plain, RedPaint DarkTimber Stars, [] 0.0 cinema;
    "classroom" 40.0 120.0 5.5 2.8 0.3, FloorWood Oak Stripe, Whitewash Citrus Lamps, [] 0.0 classroom;
    "giant's bedroom" 60.0 340.0 6.5 4.4 0.4, Rug Blossom Dots, Blossom Whitewash Stars, ["giant sandals"] 1.0 bedroom;
    "railway room" 60.0 420.0 7.0 3.0 0.8, Grass Paving Plain, Lagoon Whitewash Lamps, [] 0.0 railway;
    "camp in the woods" 70.0 520.0 6.5 5.0 0.5, Grass Earth Islands, DarkTimber Leaf Stars, ["fallen log", "boulders", "toadstools", "tree fern", "stone lantern"] 6.0 camp;
    "birthday room" 34.0 150.0 5.0 3.0 0.8, Citrus Coral Check, Blossom Citrus Globes, ["bench of ice lollies", "slices of melon to sit on"] 1.5 birthday;
    "sweet shop" 26.0 130.0 4.6 3.0 1.0, Tile Coral Check, Whitewash Blossom Globes, ["bench of ice lollies"] 1.5 sweets;
    "library of towers" 50.0 320.0 6.0 3.6 0.6, FloorWood Rug Rings, Oak DarkTimber Globes, ["slices of melon to sit on"] 1.0 library;
    "roller disco" 130.0 600.0 9.0 4.0 0.7, Violet Aqua Check, DarkMetal Blossom Stars, [] 0.0 disco;
    "aquarium" 60.0 420.0 6.0 3.4 0.2, FloorStone Lagoon Plain, Lagoon DarkMetal Lamps, ["diver's helmet", "yellow submarine"] 0.6 aquarium;
    "climbing hall" 80.0 420.0 7.0 5.6 0.8, Rubber Lagoon Stripe, Plaster Lime Strips, ["climbing dome", "beams to balance on"] 0.8 climbing;
    "trampoline hall" 100.0 700.0 8.0 5.0 0.8, Rubber Citrus Plain, Aqua Citrus Strips, [] 0.0 bounce;
    "school gym" 130.0 640.0 9.5 5.0 0.4, Oak FloorWood Stripe, Whitewash Oak Strips, ["beams to balance on"] 0.4 gym;
    "little town" 80.0 700.0 7.5 4.6 0.7, Paving Asphalt Plain, Aqua Whitewash Globes, ["see-saw", "animals on springs"] 0.8 town;
    "winter room" 70.0 460.0 7.0 4.4 0.5, Snow Snow Plain, Whitewash Aqua Lamps, ["ice fountain", "pine", "stone lantern"] 3.5 winter;
    "dunes" 80.0 620.0 7.5 4.0 0.6, Sand Sand Plain, Citrus Sand Lamps, ["beach ball", "bucket and spade", "sand castle", "wicker beach seat"] 3.0 dunes;
    "dodgems" 110.0 520.0 8.5 4.0 0.9, Steel DarkMetal Check, RedPaint Citrus Globes, [] 0.0 dodgems;
    "mirror maze" 50.0 300.0 6.0 2.8 0.0, Marble Granite Diamond, Violet DarkMetal Strips, [] 0.0 mirrors;
    "museum of dinosaurs" 90.0 600.0 7.5 4.6 0.6, FloorStone Marble Diamond, Limestone Slate Lamps, ["dinosaur", "boulders"] 1.6 museum;
    "fairground" 110.0 800.0 8.5 5.6 0.9, FloorWood Coral Rings, Citrus RedPaint Globes, ["carousel", "popcorn wagon", "photo booth"] 1.0 fair;
    "under the kitchen table" 60.0 380.0 7.0 4.6 0.7, Tile Lime Check, Whitewash Lime Lamps, [] 0.0 kitchen;
    "climbing cubes" 60.0 460.0 6.5 4.6 0.9, Rubber Lime Dots, Lagoon Citrus Strips, ["round bench"] 0.6 cubes;
    "room of planets" 60.0 460.0 6.5 4.0 0.3, Rug Lagoon Rings, Lagoon Violet Stars, [] 0.0 planets;
    "cafe" 40.0 300.0 5.0 2.8 1.0, FloorWood Tile Diamond, Oak Whitewash Globes, ["coffee kiosk"] 0.4 cafe;
    "building blocks" 40.0 340.0 5.5 3.4 0.8, Whitewash Citrus Dots, Coral Lagoon Lamps, ["see-saw"] 0.6 blocks;
    "small golf" 90.0 520.0 7.5 4.0 0.8, Grass Lime Islands, Aqua Lime Lamps, ["small golf with a windmill", "toadstools", "boulders", "giant pineapple"] 2.4 golf;
    "tents and pillows" 26.0 200.0 4.6 2.8 0.5, Rug Linen Stripe, Fabric Blossom Stars, [] 0.0 pillows;
    // After pictures that were kept: see memories.rs.
    "sunken lounge" 40.0 260.0 5.6 3.0 0.4, WetStone Slate Plain, Stone Slate Stars, [] 0.0 sunken;
    "leather lounge" 34.0 240.0 5.0 2.9 0.7, BlackMarble BlackMarble Plain, Slate RoughStone Stars, [] 0.0 leather;
    "garage loft" 90.0 700.0 7.5 3.6 0.6, Concrete Concrete Plain, Concrete DarkMetal Strips, [] 0.0 loft;
    "bar and billiards" 34.0 240.0 4.8 2.8 0.5, FloorWood FloorWood Plain, Olive Walnut Stars, [] 0.0 taproom;
    "playing den" 26.0 200.0 4.6 2.7 0.3, Carpet Carpet Plain, WoolNavy Walnut Stars, [] 0.0 den;
    "fireside" 34.0 260.0 5.0 2.9 0.5, FloorWood FloorWood Plain, Plaster Walnut Stars, [] 0.0 fireside;
    "office after the party" 50.0 600.0 6.0 2.6 0.4, Carpet Fabric Plain, Whitewash Fabric Strips, [] 0.0 office;
    "wave slides" 60.0 420.0 7.4 3.4 0.7, Rubber Lagoon Plain, Lime Citrus Strips, [] 0.0 waves;
    "carpet terraces" 50.0 520.0 6.0 3.2 0.6, Carpet Carpet Plain, Plaster Oak Lamps, [] 0.0 terraces;
    "mall court" 90.0 800.0 8.0 3.0 0.9, Tile RedClay Check, Whitewash Tile Lamps, [] 0.0 court;
    "filling station" 90.0 600.0 7.5 3.8 0.8, Asphalt Asphalt Plain, Slate Concrete Stars, [] 0.0 station;
    "flooded vaults" 40.0 600.0 5.5 2.9 0.3, PoolTile PoolTile Plain, Tile PoolTile Stars, [] 0.0 vaults;
    "patchwork room" 50.0 320.0 6.6 3.6 0.8, Citrus Lagoon Check, ShellWhite Violet Globes, [] 0.0 patchwork;
    // Inside the machine: see scifi.rs. The lining covers wall and floor.
    "command deck" 30.0 160.0 5.2 2.8 0.4, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 bridge;
    "crew lounge" 34.0 170.0 5.6 2.8 0.4, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 mess;
    "sleeping capsules" 26.0 150.0 5.4 2.8 0.4, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 sleepers;
    "garden deck" 26.0 220.0 5.0 2.8 0.4, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 growing;
    "reactor hall" 40.0 320.0 6.4 3.6 0.7, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 engine;
    "satellite workshop" 34.0 240.0 5.6 2.9 0.5, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 mending;
    "hall of machines" 26.0 300.0 4.8 2.8 0.4, DarkMetal DarkMetal Plain, Steel DarkMetal Stars, [] 0.0 thinking;
    "hall of columns" 1500.0 9000.0 30.0 20.0 4.0, Grass Grass Plain, Concrete Concrete Stars, [] 0.0 expanse;
    // Great rooms with floors at many heights: see terraces.rs.
    "cave home" 700.0 2600.0 25.0 14.0 2.0, Screen Screen Plain, Screen Screen Globes, [] 0.0 cave_home;
    "star house" 700.0 2600.0 25.0 14.0 2.0, Screen Screen Plain, Screen Screen Globes, [] 0.0 star_house;
    "garden hall" 700.0 2600.0 25.0 14.0 2.0, Screen Screen Plain, Screen Screen Globes, [] 0.0 garden_hall;
    "brass house" 700.0 2600.0 25.0 14.0 2.0, Screen Screen Plain, Screen Screen Globes, [] 0.0 brass_house;
    // The last one is for whatever is left over.
    "pump room" 20.0 90.0 3.4 2.8 0.6, Concrete Concrete Plain, Concrete Aqua Strips, [] 0.0 pumps;
}

// ------------------------------------------------------ shapes they share

fn ball(m: &mut Model, mat: Mat, c: V3, r: f64, n: usize) {
    let rows = n / 2 + 1;
    let prof: Vec<(f64, f64)> = (0..=rows).map(|i| {
        let a = PI * i as f64 / rows as f64 - PI / 2.0;
        (r * max(cos(a), 0.0), c.z + r * sin(a))
    }).collect();
    m.lathe(mat, c.x, c.y, &prof, n, 0.0, TAU, 1);
}

/// Three colours that go together and some that always do.
fn paint(a: &At, rng: &mut Rng) -> Mat {
    [a.col[0], a.col[1], a.col[2], Mat::Citrus, Mat::Coral, Mat::Lagoon, Mat::Lime][rng.below(7)]
}

fn take(t: &mut Taken, x0: f64, y0: f64, x1: f64, y1: f64) {
    let s = max(min(x1 - x0, y1 - y0), 0.6);
    let (nx, ny) = (ceil((x1 - x0) / s) as usize, ceil((y1 - y0) / s) as usize);
    for i in 0..nx {
        for j in 0..ny {
            t.push((p2(x0 + (i as f64 + 0.5) * (x1 - x0) / nx as f64, y0 + (j as f64 + 0.5) * (y1 - y0) / ny as f64), s * 0.72));
        }
    }
}

/// Flags on a line between two points.
fn bunting(m: &mut Model, a: &At, p: V3, q: V3, rng: &mut Rng) {
    let n = max(3.0, len(sub(q, p)) / 0.45) as usize;
    let at = |t: f64| {
        let v = add(p, mul(sub(q, p), t));
        p3(v.x, v.y, v.z - 2.0 * t * (1.0 - t))
    };
    m.el(Kind::Ornament, "flags on a line");
    for i in 0..n {
        let (u, v) = (at(i as f64 / n as f64), at((i as f64 + 1.0) / n as f64));
        m.bar(Mat::Linen, u, v, 0.012, 0.012);
        let w = mul(add(u, v), 0.5);
        let c = paint(a, rng);
        let low = p3(w.x, w.y, w.z - 0.36);
        m.tri(c, u, low, v);
        m.tri(c, v, low, u);
    }
}

/// Steps up to a deck: along plus y from y, with a rail on both sides.
fn steps(m: &mut Model, x0: f64, x1: f64, y: f64, high: f64, mat: Mat) -> f64 {
    let n = max(1.0, ceil(high / 0.17)) as usize;
    for i in 0..n {
        let z = high * (i as f64 + 1.0) / n as f64;
        m.cube(mat, x0, y + i as f64 * 0.29, 0.0, x1, y + (i as f64 + 1.0) * 0.29, z);
    }
    let l = n as f64 * 0.29;
    if high > 0.5 {
        for x in [x0 + 0.03, x1 - 0.03] {
            m.bar(Mat::Chrome, p3(x, y, 0.95), p3(x, y + l, high + 0.95), 0.04, 0.04);
            m.bar(Mat::Chrome, p3(x, y + 0.1, 0.0), p3(x, y + 0.1, 0.97), 0.035, 0.035);
            m.bar(Mat::Chrome, p3(x, y + l - 0.05, high), p3(x, y + l - 0.05, high + 0.95), 0.035, 0.035);
        }
    }
    l
}

// ------------------------------------------------------------ the fillings

/// A skate park is one surface: quarter pipes, banks, a spine, a box to jump
/// and a bowl in a raised deck, each a rule for the height at a point.
fn skate(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (x, y) = (a.x - 0.3, a.y - 0.3);
    let deck = min(rng.range(1.3, 2.3), a.h - 2.9);
    let r = deck * rng.range(1.15, 1.6);
    let run = root(r * r - (r - deck) * (r - deck));
    // Height of the round slope, a distance from its foot.
    let curve = |s: f64| if s <= 0.0 { 0.0 } else if s >= run { deck } else { r - root(r * r - s * s) };
    let plat = rng.range(1.3, 2.0);
    // What stands between the two ends: each takes its length of the hall.
    #[derive(Clone, Copy)]
    enum Mod {
        Spine(f64),
        Fun(f64, f64, f64),
        Bowl(f64, f64, f64, f64),
        Bumps(f64, f64),
        Flat,
    }
    let room = 2.0 * x - 2.0 * (plat + run);
    let mut mods: Vec<(f64, f64, Mod)> = Vec::new();
    let mut at = -x + plat + run + 1.6;
    let end = x - plat - run - 1.6;
    let mut last = 9;
    while at < end - 3.0 {
        let left = end - at;
        let mut k = rng.below(5);
        if k == last {
            k = (k + 1) % 5;
        }
        last = k;
        let (l, w) = match k {
            0 if left > 2.0 * run + 0.6 => (2.0 * run + 0.6, Mod::Spine(rng.range(0.6, 1.0))),
            1 if left > 6.0 => {
                let l = min(rng.range(6.0, 9.0), left);
                (l, Mod::Fun(rng.range(0.6, 1.1), rng.range(0.22, 0.36), rng.range(0.35, 0.75)))
            }
            2 if left > 2.0 * run + 5.0 && 2.0 * y > 2.0 * run + 5.5 => {
                let l = min(rng.range(2.0 * run + 6.0, 2.0 * run + 13.0), left);
                (l, Mod::Bowl(rng.range(0.0, 0.3), rng.range(2.0, 4.99).floor(), rng.range(0.0, TAU), rng.range(0.6, 0.95)))
            }
            3 => (min(rng.range(4.0, 8.0), left), Mod::Bumps(rng.range(2.2, 3.4), rng.range(0.35, 0.6))),
            _ => (min(rng.range(2.4, 4.0), left), Mod::Flat),
        };
        mods.push((at, at + l, w));
        at += l + 1.4;
    }
    let open = 2.0 * y > 13.0;
    let height = |u: f64, v: f64| -> f64 {
        let mut z = max(curve(u - (x - plat - run)), curve(-u - (x - plat - run)));
        if open {
            // In a broad hall a bank runs along the back as well.
            z = max(z, limit((v - (y - 2.6)) / 2.0, 0.0, 1.0) * deck * 0.7);
        }
        for (p, q, w) in mods.iter() {
            if u < *p || u > *q {
                continue;
            }
            let (c, half) = ((p + q) / 2.0, (q - p) / 2.0);
            z = max(z, match w {
                Mod::Spine(s) => if abs(v) < y * s { curve(half - abs(u - c)) } else { 0.0 },
                Mod::Fun(h, k, s) => min(*h, min((half - abs(u - c)) * k * 1.6, max(y * s - abs(v), 0.0) * 0.9)),
                Mod::Bowl(wave, n, f, s) => {
                    // The rim, and how far inside it the point lies.
                    let (ax, ay) = (half - 1.5, min(y * s, y - 1.6) - 0.2);
                    let (du, dv) = ((u - c) / ax, v / ay);
                    let d = root(du * du + dv * dv);
                    let e = (1.0 + wave * sin(n * angle(dv, du + 1e-9) + f) * 0.6 - d) * min(ax, ay);
                    let rim = min(half - abs(u - c), y * s + 1.2 - abs(v));
                    let out = limit(rim / 1.1, 0.0, 1.0) * deck;
                    if e > 0.0 { min(out, curve(run - e)) } else { out }
                }
                Mod::Bumps(l, h) => {
                    let s = sin((u - c) / l * TAU + PI / 2.0) * 0.5 + 0.5;
                    s * h * smooth(limit((half - abs(u - c)) / 1.2, 0.0, 1.0)) * smooth(limit((y * 0.8 - abs(v)) / 1.0, 0.0, 1.0))
                }
                Mod::Flat => 0.0,
            });
        }
        z
    };
    let step = 0.34;
    let (nx, ny) = (ceil(2.0 * x / step) as usize, ceil(2.0 * y / step) as usize);
    m.el(Kind::Ornament, "skate park");
    let mat = [Mat::Concrete, Mat::FloorWood, Mat::Whitewash][rng.below(3)];
    let rows: Vec<Vec<V3>> = (0..=ny).map(|j| (0..=nx).map(|i| {
        let (u, v) = (lerp(-x, x, i as f64 / nx as f64), lerp(-y, y, j as f64 / ny as f64));
        p3(u, v, height(u, v) + 0.03)
    }).collect()).collect();
    m.grid(mat, &rows, false, 1);
    // Its sides down to the floor.
    for (row, turn) in [(rows[0].clone(), false), (rows[ny].clone(), true)] {
        let low: Vec<V3> = row.iter().map(|p| p3(p.x, p.y, 0.0)).collect();
        m.grid(a.col[0], &if turn { vec![row, low] } else { vec![low, row] }, false, 0);
    }
    for i in [0, nx] {
        let col: Vec<V3> = rows.iter().map(|r| r[i]).collect();
        let low: Vec<V3> = col.iter().map(|p| p3(p.x, p.y, 0.0)).collect();
        m.grid(a.col[0], &if i == 0 { vec![col, low] } else { vec![low, col] }, false, 0);
    }
    // Steel coping along the edge of each end, and a rail behind the deck.
    m.el(Kind::Railing, "coping and rails");
    for s in [-1.0, 1.0] {
        let e = s * (x - plat);
        m.bar(Mat::Chrome, p3(e, -y, deck + 0.04), p3(e, y, deck + 0.04), 0.06, 0.06);
        for z in [0.55, 1.1] {
            m.bar(Mat::Steel, p3(s * (x - 0.04), -y, deck + z), p3(s * (x - 0.04), y, deck + z), 0.045, 0.045);
        }
        for i in 0..=(y as usize) {
            let v = lerp(-y, y, i as f64 / max(y.floor(), 1.0));
            m.bar(Mat::Steel, p3(s * (x - 0.04), v, deck), p3(s * (x - 0.04), v, deck + 1.1), 0.045, 0.045);
        }
    }
    for (p, q, w) in mods.iter() {
        if let Mod::Flat = w {
            // A rail to slide on, and a ledge.
            let v = rng.range(-0.5, 0.5) * y;
            m.bar(Mat::Citrus, p3(*p, v, 0.45), p3(*q, v, 0.45), 0.06, 0.06);
            for u in [p + 0.3, q - 0.3] {
                m.bar(Mat::Citrus, p3(u, v, 0.03), p3(u, v, 0.45), 0.05, 0.05);
            }
            let o = if v > 0.0 { v - y * 0.6 } else { v + y * 0.6 };
            m.cube(a.col[1], *p, o - 0.3, 0.03, *q, o + 0.3, 0.42);
        }
    }
    // Colour thrown on the floor of it: broad arrows to follow.
    let _ = room;
    take(t, -a.x, -a.y, a.x, a.y);
    let kinds: Vec<&str> = mods.iter().map(|q| match q.2 {
        Mod::Spine(_) => "spine",
        Mod::Fun(..) => "box to jump",
        Mod::Bowl(..) => "bowl",
        Mod::Bumps(..) => "pump bumps",
        Mod::Flat => "rail and ledge",
    }).collect();
    m.fact("Skate park", format!("{:.0} by {:.0} m, ends {:.1} m high on a radius of {:.1} m; between them: {}", 2.0 * x, 2.0 * y, deck, r, if kinds.is_empty() { "open floor".to_string() } else { kinds.join(", ") }));
}

fn ball_pit(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (x, y) = (a.x - 1.0, a.y - 1.2);
    let n = 2.0 + rng.below(4) as f64;
    let deep = rng.range(0.55, 0.8);
    // A soft ring of the shape of a cloud.
    let rim = |u: f64, k: f64| {
        let w = 1.0 + 0.09 * sin(n * u) - 0.09;
        p2((x * w - k) * cos(u), (y * w - k) * sin(u))
    };
    m.el(Kind::Ornament, "ball pit");
    let c = 48;
    let row = |k: f64, z: f64| (0..c).map(|i| { let p = rim(i as f64 / c as f64 * TAU, k); p3(p.x, p.y, z) }).collect::<Vec<V3>>();
    m.grid(a.col[0], &vec![row(0.0, 0.0), row(0.0, deep), row(0.1, deep + 0.12), row(0.42, deep + 0.12), row(0.5, deep), row(0.5, 0.05)], true, 1);
    m.grid(a.col[1], &vec![row(0.5, 0.06), row(max(x, y) - 0.2, 0.06)], true, 0);
    // The balls on top: those below are never seen.
    let many = limit(x * y * 26.0, 200.0, 1500.0) as usize;
    let mut own = Rng::new(rng.next());
    for _ in 0..many {
        let u = own.range(0.0, TAU);
        let k = root(own.unit());
        let p = rim(u, 0.62);
        let mat = [Mat::Coral, Mat::Citrus, Mat::Lagoon, Mat::Lime, Mat::Blossom, Mat::Aqua][own.below(6)];
        ball(m, mat, p3(p.x * k, p.y * k, deep - own.range(0.12, 0.3) + 0.1), 0.085, 6);
    }
    // One or two slides into it, from a small tower.
    let h = min(1.5, a.h - 2.2);
    m.el(Kind::Ornament, "tower at the ball pit");
    let q = -x * 0.35;
    m.cube(a.col[2], q - 0.8, -y - 0.6, 0.0, q + 0.8, -y + 0.9, h);
    m.quad(Mat::Citrus, p3(q - 0.45, -y + 0.9, h), p3(q - 0.45, -y + 3.0, deep), p3(q + 0.45, -y + 3.0, deep), p3(q + 0.45, -y + 0.9, h));
    m.quad(Mat::Citrus, p3(q + 0.45, -y + 0.9, h - 0.05), p3(q + 0.45, -y + 3.0, deep - 0.05), p3(q - 0.45, -y + 3.0, deep - 0.05), p3(q - 0.45, -y + 0.9, h - 0.05));
    take(t, -a.x, -a.y, a.x, a.y);
}

/// The dream of an empty bath: white tiles, square pillars, still water that
/// goes on behind the next arch.
fn pool_rooms(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (x, y) = (a.x - 0.2, a.y - 0.2);
    let high = 0.51;
    let front = 1.5 + 0.9;
    m.el(Kind::Ornament, "tiled basin");
    let wide = rng.range(1.0, 1.6);
    // A raised deck all round with the water inside it.
    let (x0, y0, x1, y1) = (-x, -y + front, x, y);
    for (p, q, r, s) in [(x0, y0, x1, y0 + wide), (x0, y1 - wide, x1, y1), (x0, y0 + wide, x0 + wide, y1 - wide), (x1 - wide, y0 + wide, x1, y1 - wide)] {
        m.cube(Mat::Tile, p, q, 0.0, r, s, high);
    }
    m.cap(Mat::PoolTile, &[p2(x0 + wide, y0 + wide), p2(x1 - wide, y0 + wide), p2(x1 - wide, y1 - wide), p2(x0 + wide, y1 - wide)], 0.02, true);
    m.cap(Mat::Pool, &[p2(x0 + wide, y0 + wide), p2(x1 - wide, y0 + wide), p2(x1 - wide, y1 - wide), p2(x0 + wide, y1 - wide)], high - 0.09, true);
    let l = steps(m, -1.2, 1.2, y0 - 3.0 * 0.29, high, Mat::Tile);
    let _ = l;
    // Pillars in rows, with arches from one to the next.
    let gap = rng.range(2.8, 4.4);
    let (nx, ny) = (max(1.0, ((x1 - x0 - 2.0 * wide) / gap).floor()) as usize, max(1.0, ((y1 - y0 - 2.0 * wide) / gap).floor()) as usize);
    let s = rng.range(0.24, 0.4);
    let round = rng.chance(0.4);
    let top = min(a.h, 5.0);
    m.el(Kind::Ornament, "tiled pillars");
    for i in 1..nx {
        for j in 0..=ny {
            let (u, v) = (lerp(x0 + wide, x1 - wide, i as f64 / nx as f64), lerp(y0 + wide * 0.5, y1 - wide * 0.5, j as f64 / ny as f64));
            if round {
                m.drum(Mat::Tile, u, v, s, 0.0, top, 16);
            } else {
                m.cube(Mat::Tile, u - s, v - s, 0.0, u + s, v + s, top);
            }
            if j < ny {
                let w = lerp(y0 + wide * 0.5, y1 - wide * 0.5, (j as f64 + 1.0) / ny as f64);
                // The arch: a wall with a round hole, in steps.
                let r = (w - v) / 2.0 - s;
                for q in 0..10 {
                    let b = |q: usize| PI * q as f64 / 10.0;
                    let (b0, b1) = (b(q), b(q + 1));
                    let c = (v + w) / 2.0;
                    let foot = top - min(r, top * 0.4) - 0.35;
                    let f = min(r, top * 0.4) / r;
                    let (p0, p1) = (p2(c - r * cos(b0), foot + r * f * sin(b0)), p2(c - r * cos(b1), foot + r * f * sin(b1)));
                    for e in [-1.0, 1.0] {
                        let g = u + e * s * 0.7;
                        let ring = [p3(g, p0.x, p0.y), p3(g, p1.x, p1.y), p3(g, p1.x, top), p3(g, p0.x, top)];
                        if e > 0.0 { m.quad(Mat::Tile, ring[0], ring[1], ring[2], ring[3]) } else { m.quad(Mat::Tile, ring[3], ring[2], ring[1], ring[0]) }
                    }
                    m.quad(Mat::Tile, p3(u - s * 0.7, p0.x, p0.y), p3(u - s * 0.7, p1.x, p1.y), p3(u + s * 0.7, p1.x, p1.y), p3(u + s * 0.7, p0.x, p0.y));
                }
            }
        }
    }
    if rng.chance(0.6) {
        ball(m, a.col[0], p3(rng.range(-0.5, 0.5) * x, (y0 + y1) / 2.0, high + 0.12), 0.3, 14);
    }
    take(t, -a.x, -a.y, a.x, a.y);
}

fn arcade(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let rows = max(1.0, ((2.0 * a.y - 1.8) / 3.6).floor()) as usize;
    for j in 0..rows {
        let v = a.y - 1.0 - j as f64 * 3.6;
        let n = ((2.0 * a.x - 2.4) / 0.92).floor() as usize;
        for i in 0..n {
            if rng.chance(0.08) {
                continue;
            }
            let u = -a.x + 1.3 + i as f64 * 0.92;
            let c = paint(a, rng);
            m.el(Kind::Furniture, "arcade machine");
            for s in if j == 0 { vec![-1.0] } else { vec![-1.0, 1.0] } {
                let o = v - s * 0.02;
                let q = |p: f64| o + s * p;
                // Side walls with a sloping desk, seen from the side.
                let side = [(0.05, 0.0), (0.72, 0.0), (0.78, 0.92), (0.46, 1.05), (0.36, 1.55), (0.58, 1.85), (0.05, 1.85)];
                for w in 0..side.len() {
                    let (p, r) = (side[w], side[(w + 1) % side.len()]);
                    let mat = match w { 2 => Mat::DarkMetal, 3 => Mat::Screen, 4 => Mat::Lamp, _ => c };
                    let (k0, k1) = (p3(u, q(p.0), p.1), p3(u, q(r.0), r.1));
                    let (g0, g1) = (p3(u + 0.72, q(p.0), p.1), p3(u + 0.72, q(r.0), r.1));
                    if s > 0.0 { m.quad(mat, k0, k1, g1, g0) } else { m.quad(mat, g0, g1, k1, k0) }
                }
                for (e, flip) in [(u, s > 0.0), (u + 0.72, s < 0.0)] {
                    for w in 1..side.len() - 1 {
                        let (p, r, k) = (side[0], side[w], side[w + 1]);
                        let (p, r, k) = (p3(e, q(p.0), p.1), p3(e, q(r.0), r.1), p3(e, q(k.0), k.1));
                        if flip { m.tri(c, p, k, r) } else { m.tri(c, p, r, k) }
                    }
                }
                m.drum(Mat::RedPaint, u + 0.25, q(0.62), 0.03, 0.98, 1.1, 6);
            }
            t.push((p2(u + 0.36, v), 1.5));
        }
    }
}

fn bowling(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let lane = 1.55;
    let n = max(1.0, ((2.0 * a.y - 2.6) / lane).floor()) as usize;
    let start = -a.x + 4.6;
    let y0 = a.y - 0.4 - n as f64 * lane;
    m.el(Kind::Furniture, "bowling lanes");
    for i in 0..n {
        let v = y0 + i as f64 * lane;
        m.cube(Mat::Oak, start, v + 0.25, 0.0, a.x - 0.9, v + 1.31, 0.09);
        for g in [v, v + 1.31] {
            m.cube(Mat::DarkMetal, start, g + 0.02, 0.0, a.x - 0.9, g + 0.22, 0.035);
        }
        m.cube(a.col[i % 3], start, v + 1.53, 0.0, a.x - 0.9, v + 1.57, 0.14);
        for r in 0..4 {
            for k in 0..=r {
                let (px, py) = (a.x - 2.0 + r as f64 * 0.264, v + 0.78 + (k as f64 - r as f64 / 2.0) * 0.305);
                m.lathe(Mat::Whitewash, px, py, &[(0.0, 0.09), (0.03, 0.09), (0.06, 0.2), (0.022, 0.34), (0.033, 0.43), (0.0, 0.47)], 8, 0.0, TAU, 1);
            }
        }
        if rng.chance(0.7) {
            ball(m, paint(a, rng), p3(lerp(start, a.x - 3.0, rng.unit()), v + rng.range(0.5, 1.05), 0.2), 0.108, 12);
        }
    }
    // The mask over the pins, with screens.
    m.cube(a.col[0], a.x - 2.4, y0, 0.75, a.x - 0.9, a.y - 0.4, 1.75);
    m.cube(a.col[1], a.x - 0.9, y0, 0.0, a.x - 0.75, a.y - 0.4, 1.75);
    m.el(Kind::Furniture, "ball stand and seats");
    for i in 0..n.div_ceil(2) {
        // The last one of an odd number would stand in the wall.
        let v = min(y0 + i as f64 * 2.0 * lane + lane, a.y - 1.2);
        m.cube(Mat::DarkMetal, start - 1.5, v - 0.7, 0.0, start - 1.0, v + 0.7, 0.55);
        for b in 0..5 {
            ball(m, paint(a, rng), p3(start - 1.25, v - 0.52 + b as f64 * 0.26, 0.66), 0.108, 10);
        }
        m.cube(a.col[2], start - 3.4, v - 1.0, 0.0, start - 2.8, v + 1.0, 0.44);
        m.cube(a.col[2], start - 3.6, v - 1.0, 0.0, start - 3.4, v + 1.0, 0.92);
    }
    m.el(Kind::Ornament, "score screens");
    for i in 0..n.div_ceil(2) {
        let v = y0 + i as f64 * 2.0 * lane + lane;
        m.cube(Mat::Screen, start + 0.4, v - 0.55, 2.3, start + 0.46, v + 0.55, 2.9);
        m.bar(Mat::Chrome, p3(start + 0.43, v, 2.9), p3(start + 0.43, v, a.h), 0.04, 0.04);
    }
    take(t, -a.x, y0, a.x, a.y);
}

fn cinema(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // The screen on one end, and rows that climb away from it.
    let rise = 0.17;
    let row = 1.05;
    let rows = min(((2.0 * a.x - 5.0) / row).floor(), ((a.h - 2.5) / rise).floor()) as usize;
    let screen = min(2.0 * a.y - 1.0, (a.h - 1.0) * 1.9);
    m.el(Kind::Furniture, "cinema screen");
    m.cube(Mat::DarkMetal, -a.x + 0.12, -screen / 2.0 - 0.12, 0.7, -a.x + 0.2, screen / 2.0 + 0.12, 0.94 + screen / 1.9);
    m.cube(Mat::Screen, -a.x + 0.2, -screen / 2.0, 0.82, -a.x + 0.22, screen / 2.0, 0.82 + screen / 1.9);
    for s in [-1.0, 1.0] {
        for i in 0..6 {
            m.drum(Mat::Curtain, -a.x + 0.36, s * (screen / 2.0 + 0.12 + i as f64 * 0.12), 0.09, 0.05, min(a.h - 0.1, 1.2 + screen / 1.9), 8);
        }
    }
    let x0 = -a.x + 4.4;
    let aisle = 0.65;
    for r in 0..rows {
        let (u, z) = (x0 + r as f64 * row, r as f64 * rise);
        m.el(Kind::Stair, "raked floor");
        if r > 0 {
            m.cube(Mat::Rug, u, -a.y + 0.2, 0.0, u + row, a.y - 0.2, z);
        }
        m.el(Kind::Furniture, "cinema seat");
        let n = ((2.0 * a.y - 0.6 - 2.0 * aisle) / 0.62).floor() as usize;
        for i in 0..n {
            let v = (i as f64 - n as f64 / 2.0) * 0.62;
            if abs(v + 0.31) < aisle {
                continue;
            }
            m.cube(a.col[0], u + 0.35, v + 0.06, z, u + 0.85, v + 0.56, z + 0.44);
            m.cube(a.col[0], u + 0.8, v + 0.06, z, u + 0.95, v + 0.56, z + 0.98);
            m.cube(Mat::DarkTimber, u + 0.4, v, z, u + 0.9, v + 0.06, z + 0.62);
        }
    }
    let _ = rng;
    take(t, -a.x, -a.y, a.x, a.y);
}

fn classroom(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    m.el(Kind::Furniture, "blackboard");
    m.cube(Mat::Oak, -a.x + 0.03, -1.9, 0.85, -a.x + 0.08, 1.9, 2.25);
    m.cube(Mat::Slate, -a.x + 0.08, -1.82, 0.93, -a.x + 0.1, 1.82, 2.17);
    m.cube(Mat::Oak, -a.x + 1.4, -0.8, 0.7, -a.x + 2.1, 0.8, 0.75);
    for v in [-0.74, 0.62] {
        m.cube(Mat::Oak, -a.x + 1.45, v, 0.0, -a.x + 2.05, v + 0.12, 0.7);
    }
    let (nx, ny) = (((2.0 * a.x - 4.6) / 1.5).floor() as usize, ((2.0 * a.y - 1.2) / 1.55).floor() as usize);
    for i in 0..nx {
        for j in 0..ny {
            let (u, v) = (-a.x + 3.4 + i as f64 * 1.5, (j as f64 - (ny as f64 - 1.0) / 2.0) * 1.55);
            m.el(Kind::Furniture, "school desk");
            m.cube(Mat::Oak, u, v - 0.55, 0.66, u + 0.5, v + 0.55, 0.7);
            for (p, q) in [(0.05, -0.5), (0.45, -0.5), (0.05, 0.5), (0.45, 0.5)] {
                m.bar(a.col[0], p3(u + p, v + q, 0.0), p3(u + p, v + q, 0.66), 0.035, 0.035);
            }
            for s in [-0.28, 0.28] {
                let c = a.col[rng.below(3)];
                m.cube(c, u + 0.62, v + s - 0.18, 0.38, u + 0.98, v + s + 0.18, 0.41);
                m.cube(c, u + 0.96, v + s - 0.18, 0.5, u + 0.99, v + s + 0.18, 0.78);
                for (p, q) in [(0.64, -0.15), (0.96, -0.15), (0.64, 0.15), (0.96, 0.15)] {
                    m.bar(Mat::Steel, p3(u + p, v + s + q, 0.0), p3(u + p, v + s + q, if p > 0.9 { 0.78 } else { 0.38 }), 0.022, 0.022);
                }
            }
            if rng.chance(0.3) {
                m.cube(Mat::Books, u + 0.1, v - 0.2, 0.7, u + 0.34, v, 0.76);
            }
        }
    }
    // Drawings on a line along the back.
    m.el(Kind::Ornament, "drawings on the wall");
    for i in 0..((2.0 * a.y / 0.6) as usize) {
        let v = -a.y + 0.3 + i as f64 * 0.6;
        m.cube(paint(a, rng), a.x - 0.06, v, 1.3, a.x - 0.04, v + 0.42, 1.3 + rng.range(0.3, 0.55));
    }
    take(t, -a.x, -a.y, a.x, a.y);
}

/// Everything twice as large as it should be, as it was when we were four.
fn bedroom(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let k = limit(min(a.x / 2.6, a.y / 1.7), 1.6, 3.6);
    let (l, w, b) = (2.0 * k, 1.05 * k, 0.42 * k);
    let (x0, y1) = (-a.x + 0.4, a.y - 0.3);
    m.el(Kind::Furniture, "giant bed");
    for x in [x0, x0 + l] {
        m.cube(Mat::Oak, x, y1 - w, 0.0, x + 0.09 * k, y1, if x == x0 { 0.95 * k } else { 0.6 * k });
        for v in [y1 - w, y1 - 0.08 * k] {
            ball(m, Mat::Oak, p3(x + 0.045 * k, v + 0.04 * k, if x == x0 { 1.0 * k } else { 0.65 * k }), 0.07 * k, 10);
        }
    }
    m.cube(Mat::Oak, x0, y1 - w, b * 0.55, x0 + l, y1, b * 0.8);
    m.cube(Mat::Linen, x0 + 0.1 * k, y1 - w + 0.03 * k, b * 0.8, x0 + l, y1 - 0.03 * k, b * 1.15);
    // The quilt in patches, a little too long.
    let (nx, ny) = (7, 5);
    for i in 0..nx {
        for j in 0..ny {
            let (u0, u1) = (x0 + l * (0.36 + 0.64 * i as f64 / nx as f64), x0 + l * (0.36 + 0.64 * (i as f64 + 1.0) / nx as f64));
            let (v0, v1) = (y1 - w * (1.0 - j as f64 / ny as f64), y1 - w * (1.0 - (j as f64 + 1.0) / ny as f64));
            m.cube(a.col[(i * 2 + j) % 3], u0, v0, b * 1.15, u1, v1, b * 1.24);
        }
    }
    ball_flat(m, Mat::Linen, p3(x0 + 0.32 * k, y1 - w / 2.0, b * 1.22), p3(0.2 * k, 0.4 * k, 0.09 * k));
    // A lamp, a stack of books as steps up to the bed, blocks with a side of a metre.
    m.el(Kind::Furniture, "giant night table and lamp");
    let tx = x0 + 0.35 * k;
    let ty = y1 - w - 0.3 * k - 0.25;
    if ty - 0.3 * k > -a.y + 1.0 {
        m.cube(a.col[1], tx - 0.25 * k, ty - 0.25 * k, 0.0, tx + 0.25 * k, ty + 0.25 * k, 0.5 * k);
        m.drum(Mat::Bronze, tx, ty, 0.03 * k, 0.5 * k, 0.8 * k, 8);
        m.lathe(Mat::Lamp, tx, ty, &[(0.2 * k, 0.72 * k), (0.11 * k, 0.98 * k)], 18, 0.0, TAU, 1);
        t.push((p2(tx, ty), 0.5 * k));
    }
    m.el(Kind::Furniture, "books as steps");
    let sx = x0 + l * 0.62;
    let mut high = 0.0;
    let mut i = 0;
    while high < b * 1.1 && i < 9 {
        let e = 0.17;
        let y = y1 - w - 0.1 - (b * 1.1 / e - i as f64) * 0.3;
        m.cube([Mat::Coral, Mat::Lagoon, Mat::Citrus, Mat::Lime][i % 4], sx - 0.6, y, high, sx + 0.6, y1 - w - 0.03 - 0.04 * k, high + e);
        high += e;
        i += 1;
    }
    take(t, x0, y1 - w - 0.3 * i as f64, x0 + l + 0.4, y1);
    for i in 0..rng.below(5) + 3 {
        let s = 0.22 * k * rng.range(0.8, 1.2);
        let (u, v) = (lerp(x0 + l + 0.8 + s, a.x - s, rng.unit()), rng.range(-0.9, 0.9) * (a.y - s));
        if u > a.x - s || u < x0 + l + 0.8 + s || t.iter().any(|q| dist2(q.0, p2(u, v)) < q.1 + s) {
            continue;
        }
        toy_block(m, p3(u, v, 0.0), s, rng.range(0.0, 1.5), a.col[i % 3]);
        t.push((p2(u, v), s * 1.4));
    }
}

fn ball_flat(m: &mut Model, mat: Mat, c: V3, r: V3) {
    let (rows, n) = (8, 16);
    let g: Vec<Vec<V3>> = (0..=rows).map(|i| {
        let u = PI * i as f64 / rows as f64;
        (0..n).map(|j| {
            let v = j as f64 / n as f64 * TAU;
            p3(c.x + r.x * sin(u) * cos(v), c.y + r.y * sin(u) * sin(v), c.z - r.z * cos(u))
        }).collect()
    }).collect();
    m.grid(mat, &g, true, 1);
}

/// A wooden block with a frame of another colour on each side.
fn toy_block(m: &mut Model, at: V3, s: f64, turn: f64, col: Mat) {
    let f = m.frame;
    let (c, k) = (cos(turn), sin(turn));
    m.frame = Frame { x: f.x + f.c * at.x - f.s * at.y, y: f.y + f.s * at.x + f.c * at.y, z: f.z + at.z, c: f.c * c - f.s * k, s: f.s * c + f.c * k };
    m.el(Kind::Ornament, "building block");
    m.cube(Mat::Oak, -s, -s, 0.0, s, s, 2.0 * s);
    let (e, w) = (s * 1.012, s * 0.72);
    for q in 0..4 {
        let g = m.frame;
        let (c, k) = (cos(q as f64 * PI / 2.0), sin(q as f64 * PI / 2.0));
        m.frame = Frame { c: g.c * c - g.s * k, s: g.s * c + g.c * k, ..g };
        m.quad(col, p3(-w, -e, s - w), p3(w, -e, s - w), p3(w, -e, s + w), p3(-w, -e, s + w));
        // A letter of three strokes.
        let e = e * 1.004;
        let z = s * 0.45;
        m.quad(Mat::Whitewash, p3(-w * 0.55, -e, z), p3(-w * 0.25, -e, z), p3(w * 0.1, -e, z + s), p3(-w * 0.2, -e, z + s));
        m.quad(Mat::Whitewash, p3(w * 0.25, -e, z), p3(w * 0.55, -e, z), p3(w * 0.2, -e, z + s), p3(-w * 0.1, -e, z + s));
        if q % 2 == 0 {
            m.quad(Mat::Whitewash, p3(-w * 0.3, -e * 1.003, z + s * 0.3), p3(w * 0.3, -e * 1.003, z + s * 0.3), p3(w * 0.25, -e * 1.003, z + s * 0.5), p3(-w * 0.25, -e * 1.003, z + s * 0.5));
        }
        m.frame = g;
    }
    m.cap(col, &[p2(-w, -w), p2(w, -w), p2(w, w), p2(-w, w)], 2.0 * s * 1.004, true);
    m.frame = f;
}

fn railway(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // A track that runs round the room, bent in and out, for a train to ride.
    let (x, y) = (a.x - 1.5, a.y - 1.5);
    let n = 2.0 + rng.below(3) as f64;
    let w = min(0.16, 0.5 / n);
    let f = rng.range(0.0, TAU);
    let at = |u: f64| {
        let k = 1.0 - w + w * sin(n * u + f);
        p2(x * k * cos(u), y * k * sin(u))
    };
    let c = 96;
    m.el(Kind::Ornament, "small railway");
    let g = 0.21;
    let mut sides: [Vec<V2>; 2] = [Vec::new(), Vec::new()];
    for i in 0..=c {
        let u = i as f64 / c as f64 * TAU;
        let (p, q) = (at(u - 0.01), at(u + 0.01));
        let l = along(p, q);
        let o = at(u);
        for (e, s) in [(0, -g), (1, g)] {
            sides[e].push(p2(o.x + l.dy * s, o.y - l.dx * s));
        }
        if i < c {
            m.bar(Mat::DarkTimber, p3(o.x + l.dy * -0.36, o.y - l.dx * -0.36, 0.03), p3(o.x + l.dy * 0.36, o.y - l.dx * 0.36, 0.03), 0.13, 0.05);
        }
    }
    for s in sides.iter() {
        for i in 0..c {
            m.bar(Mat::Steel, p3(s[i].x, s[i].y, 0.09), p3(s[i + 1].x, s[i + 1].y, 0.09), 0.04, 0.06);
        }
    }
    let u0 = rng.range(0.0, TAU);
    let mut u = u0;
    let keep = m.frame;
    for i in 0..4 + rng.below(4) {
        let (p, q) = (at(u), at(u + 0.02));
        let l = along(p, q);
        m.frame = Frame { x: keep.x + keep.c * p.x - keep.s * p.y, y: keep.y + keep.s * p.x + keep.c * p.y, z: keep.z, c: keep.c * l.dx - keep.s * l.dy, s: keep.s * l.dx + keep.c * l.dy };
        m.el(Kind::Ornament, if i == 0 { "small engine" } else { "small carriage" });
        let col = a.col[i % 3];
        for (px, py) in [(-0.4, -0.24), (0.4, -0.24), (-0.4, 0.24), (0.4, 0.24)] {
            m.bar(Mat::DarkMetal, p3(px, py - 0.03, 0.23), p3(px, py + 0.03, 0.23), 0.24, 0.24);
        }
        m.cube(Mat::DarkMetal, -0.72, -0.34, 0.26, 0.72, 0.34, 0.34);
        if i == 0 {
            m.bar(col, p3(-0.15, 0.0, 0.62), p3(0.68, 0.0, 0.62), 0.46, 0.46);
            m.cube(col, -0.7, -0.34, 0.34, -0.15, 0.34, 1.05);
            m.cube(Mat::RedPaint, -0.78, -0.42, 1.05, -0.06, 0.42, 1.12);
            m.lathe(Mat::DarkMetal, 0.5, 0.0, &[(0.07, 0.8), (0.07, 1.05), (0.13, 1.18)], 10, 0.0, TAU, 1);
        } else {
            for (y0, y1) in [(-0.34, -0.3), (0.3, 0.34)] {
                m.cube(col, -0.7, y0, 0.34, 0.7, y1, 0.66);
            }
            for x in [-0.7, -0.05, 0.62] {
                m.cube(col, x, -0.34, 0.34, x + 0.08, 0.34, 0.82);
            }
            m.cube(Mat::Oak, -0.62, -0.3, 0.34, 0.62, 0.3, 0.42);
        }
        m.frame = keep;
        u -= 1.62 / max(root(x * x * sin(u) * sin(u) + y * y * cos(u) * cos(u)), 1.0);
    }
    for i in 0..60 {
        t.push((at(i as f64 / 60.0 * TAU), 0.95));
    }
    // Hills and small houses in the middle.
    m.el(Kind::Ornament, "toy hill");
    for _ in 0..2 + rng.below(3) {
        let r = rng.range(0.16, 0.3) * min(x, y);
        let q = p2(rng.range(-0.35, 0.35) * x, rng.range(-0.3, 0.3) * y);
        if t.iter().any(|o| dist2(o.0, q) < o.1 + r) {
            continue;
        }
        let h = r * rng.range(0.5, 0.9);
        m.lathe(Mat::Grass, q.x, q.y, &[(r, 0.0), (r * 0.8, h * 0.45), (r * 0.45, h * 0.85), (0.0, h)], 20, 0.0, TAU, 1);
        t.push((q, r));
        for _ in 0..4 {
            let (u, k) = (rng.range(0.0, TAU), r * rng.range(1.1, 1.8));
            let p = p2(q.x + k * cos(u), q.y + k * sin(u));
            if t.iter().all(|o| dist2(o.0, p) > o.1 + 0.4) {
                m.lathe(Mat::Leaf, p.x, p.y, &[(0.32, 0.25), (0.0, 1.15)], 9, 0.0, TAU, 1);
                m.drum(Mat::DarkTimber, p.x, p.y, 0.05, 0.0, 0.25, 6);
                t.push((p, 0.35));
            }
        }
    }
}

fn camp(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    m.el(Kind::Ornament, "camp fire");
    let q = p2(rng.range(-0.3, 0.3) * a.x, rng.range(0.0, 0.3) * a.y);
    for i in 0..9 {
        let u = i as f64 / 9.0 * TAU;
        ball(m, Mat::Stone, p3(q.x + 0.55 * cos(u), q.y + 0.55 * sin(u), 0.08), 0.13, 7);
    }
    for i in 0..5 {
        let u = i as f64 / 5.0 * TAU;
        m.limb(Mat::DarkTimber, p3(q.x + 0.4 * cos(u), q.y + 0.4 * sin(u), 0.03), p3(q.x, q.y, 0.5), 0.05, 0.03, 6);
        m.lathe(Mat::Lamp, q.x + 0.12 * cos(u), q.y + 0.12 * sin(u), &[(0.1, 0.12), (0.12, 0.3), (0.0, 0.62)], 7, 0.0, TAU, 1);
    }
    t.push((q, 1.4));
    for i in 0..3 + (a.x * a.y / 26.0) as usize {
        let u = i as f64 * 2.4 + 0.6;
        let k = 3.2 + 0.55 * i as f64;
        let p = p2(q.x + k * cos(u), q.y + k * sin(u));
        let (l, w, h) = (rng.range(1.1, 1.5), rng.range(0.8, 1.1), rng.range(1.2, 1.7));
        if abs(p.x) > a.x - l || abs(p.y) > a.y - l || t.iter().any(|o| dist2(o.0, p) < o.1 + l + 0.2) {
            continue;
        }
        let keep = m.frame;
        let g = along(p, q);
        m.frame = Frame { x: keep.x + keep.c * p.x - keep.s * p.y, y: keep.y + keep.s * p.x + keep.c * p.y, z: keep.z, c: keep.c * g.dx - keep.s * g.dy, s: keep.s * g.dx + keep.c * g.dy };
        m.el(Kind::Ornament, "tent");
        let c = a.col[i % 3];
        for s in [-1.0, 1.0] {
            let r = [p3(-l, s * w, 0.0), p3(l, s * w, 0.0), p3(l * 0.9, 0.0, h), p3(-l * 0.9, 0.0, h)];
            m.quad(c, r[0], r[1], r[2], r[3]);
            m.quad(Mat::Linen, r[3], r[2], r[1], r[0]);
            m.limb(Mat::Oak, p3(l, s * w * 1.02, 0.0), p3(l * 0.9, -s * 0.1, h + 0.12), 0.03, 0.03, 6);
        }
        m.tri(c, p3(-l, w, 0.0), p3(-l * 0.9, 0.0, h), p3(-l, -w, 0.0));
        m.tri(c, p3(-l, -w, 0.0), p3(-l * 0.9, 0.0, h), p3(-l, w, 0.0));
        m.cube(Mat::Rug, -l * 0.9, -w * 0.7, 0.01, l * 0.9, w * 0.7, 0.05);
        m.frame = keep;
        t.push((p, l + 0.2));
    }
    // Trunks up to the ceiling, with a crown of boards.
    for _ in 0..(a.x * a.y / 7.0) as usize {
        let p = p2(rng.range(-0.95, 0.95) * a.x, rng.range(-0.8, 0.95) * a.y);
        if t.iter().any(|o| dist2(o.0, p) < o.1 + 1.0) {
            continue;
        }
        m.el(Kind::Tree, "trunk to the ceiling");
        m.limb(Mat::DarkTimber, p3(p.x, p.y, 0.0), p3(p.x + rng.range(-0.3, 0.3), p.y, a.h - 0.05), rng.range(0.15, 0.3), 0.1, 9);
        for _ in 0..5 {
            let (u, k) = (rng.range(0.0, TAU), rng.range(0.6, 1.5));
            let z = a.h * rng.range(0.6, 0.92);
            ball_flat(m, Mat::Leaf, p3(p.x + k * cos(u), p.y + k * sin(u), z), p3(0.8, 0.8, 0.3));
        }
        t.push((p, 0.5));
    }
}

fn birthday(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let l = a.x * rng.range(0.55, 0.75);
    let c = p2(0.0, 0.15 * a.y);
    m.el(Kind::Furniture, "long table");
    m.cube(Mat::Linen, c.x - l, c.y - 0.55, 0.68, c.x + l, c.y + 0.55, 0.74);
    m.cube(a.col[0], c.x - l, c.y - 0.2, 0.74, c.x + l, c.y + 0.2, 0.748);
    for s in [-1.0, 1.0] {
        m.cube(Mat::Oak, c.x + s * l * 0.8 - 0.06, c.y - 0.45, 0.0, c.x + s * l * 0.8 + 0.06, c.y + 0.45, 0.68);
    }
    let n = (2.0 * l / 0.7).floor() as usize;
    for i in 0..n {
        let u = c.x - l + 0.35 + i as f64 * 0.7;
        for s in [-1.0, 1.0] {
            let v = c.y + s * 0.85;
            let k = paint(a, rng);
            m.el(Kind::Furniture, "party chair");
            m.cube(k, u - 0.18, v - 0.18, 0.4, u + 0.18, v + 0.18, 0.44);
            m.cube(k, u - 0.18, v + s * 0.17 - 0.02, 0.44, u + 0.18, v + s * 0.17 + 0.02, 0.82);
            for (p, q) in [(-0.15, -0.15), (0.15, -0.15), (-0.15, 0.15), (0.15, 0.15)] {
                m.bar(Mat::Whitewash, p3(u + p, v + q, 0.0), p3(u + p, v + q, 0.4), 0.03, 0.03);
            }
            m.drum(Mat::Whitewash, u, c.y + s * 0.36, 0.12, 0.74, 0.755, 14);
            m.lathe(k, u + 0.2, c.y + s * 0.42, &[(0.03, 0.74), (0.04, 0.84)], 8, 0.0, TAU, 1);
            m.lathe(paint(a, rng), u - 0.18, c.y + s * 0.3, &[(0.07, 0.74), (0.0, 0.94)], 8, 0.0, TAU, 1);
        }
    }
    // The cake, one storey for each few years.
    m.el(Kind::Ornament, "birthday cake");
    let tiers = 2 + rng.below(3);
    let mut z = 0.75;
    for i in 0..tiers {
        let r = 0.42 * (1.0 - i as f64 / (tiers as f64 + 0.6));
        m.drum([Mat::Blossom, Mat::Linen, Mat::Coral][i % 3], c.x, c.y, r, z, z + 0.2, 24);
        for k in 0..12 {
            let u = k as f64 / 12.0 * TAU;
            ball(m, Mat::Whitewash, p3(c.x + r * cos(u), c.y + r * sin(u), z + 0.2), 0.035, 6);
        }
        z += 0.2;
    }
    for k in 0..5 {
        let u = k as f64 / 5.0 * TAU;
        m.drum(Mat::Aqua, c.x + 0.08 * cos(u), c.y + 0.08 * sin(u), 0.008, z, z + 0.13, 5);
        ball(m, Mat::Lamp, p3(c.x + 0.08 * cos(u), c.y + 0.08 * sin(u), z + 0.15), 0.018, 6);
    }
    take(t, c.x - l - 0.4, c.y - 1.4, c.x + l + 0.4, c.y + 1.4);
    // Balloons under the ceiling, each on its string.
    for _ in 0..(a.x * a.y * 1.2) as usize {
        let (u, v) = (rng.range(-0.95, 0.95) * a.x, rng.range(-0.95, 0.95) * a.y);
        let z = min(a.h, 4.5) - rng.range(0.25, 0.5);
        m.el(Kind::Ornament, "balloon");
        ball_flat(m, paint(a, rng), p3(u, v, z), p3(0.16, 0.16, 0.2));
        m.bar(Mat::Linen, p3(u, v, z - 0.2), p3(u + 0.05, v, z - rng.range(0.7, 1.2)), 0.006, 0.006);
    }
    let z = min(a.h - 0.3, 3.4);
    bunting(m, a, p3(-a.x, -a.y, z), p3(a.x, a.y, z), rng);
    bunting(m, a, p3(-a.x, a.y, z), p3(a.x, -a.y, z), rng);
}

fn sweets(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Jars on shelves along the back and the counter before them.
    let n = ((2.0 * a.x - 0.6) / 0.36).floor() as usize;
    m.el(Kind::Furniture, "shelves of sweets");
    let rows = 5;
    for k in 0..=rows {
        m.cube(Mat::Whitewash, -a.x + 0.3, a.y - 0.42, 0.35 + k as f64 * 0.42, a.x - 0.3, a.y - 0.06, 0.38 + k as f64 * 0.42);
    }
    for k in 0..rows {
        for i in 0..n {
            let (u, z) = (-a.x + 0.48 + i as f64 * 0.36, 0.38 + k as f64 * 0.42);
            m.drum(paint(a, rng), u, a.y - 0.24, 0.115, z, z + rng.range(0.14, 0.27), 9);
            m.drum(Mat::Chrome, u, a.y - 0.24, 0.09, z + 0.3, z + 0.335, 9);
        }
    }
    m.cube(a.col[0], -a.x * 0.6, a.y - 1.9, 0.0, a.x * 0.6, a.y - 1.4, 0.9);
    m.cube(Mat::Marble, -a.x * 0.62, a.y - 1.95, 0.9, a.x * 0.62, a.y - 1.35, 0.95);
    take(t, -a.x, a.y - 2.0, a.x, a.y);
    // Giant canes and lollies to walk between.
    for _ in 0..(a.x * a.y / 3.0) as usize + 2 {
        let p = p2(rng.range(-0.9, 0.9) * a.x, rng.range(-0.55, 0.5) * a.y);
        if t.iter().any(|o| dist2(o.0, p) < o.1 + 1.1) {
            continue;
        }
        let h = min(rng.range(1.6, 2.6), a.h - 0.7);
        if rng.chance(0.5) {
            m.el(Kind::Ornament, "giant lolly");
            m.drum(Mat::Whitewash, p.x, p.y, 0.04, 0.0, h, 8);
            let r = rng.range(0.35, 0.5);
            for k in 0..4 {
                let q = r * (1.0 - k as f64 / 4.0);
                m.bar([a.col[0], Mat::Whitewash][k % 2], p3(p.x, p.y - 0.06 - 0.004 * k as f64, h), p3(p.x, p.y + 0.06 + 0.004 * k as f64, h), 1.7 * q, 1.7 * q);
            }
        } else {
            m.el(Kind::Ornament, "giant sugar cane");
            let c = 22;
            let at = |i: usize| {
                let s = i as f64 / c as f64 * (h + 0.9);
                if s < h { p3(p.x, p.y, s) } else { let u = (s - h) / 0.3; p3(p.x + 0.3 - 0.3 * cos(u), p.y, h + 0.3 * sin(u)) }
            };
            for i in 0..c {
                m.limb([Mat::RedPaint, Mat::Whitewash][i % 2], at(i), at(i + 1), 0.08, 0.08, 9);
            }
        }
        t.push((p, 0.5));
    }
}

fn library(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Round towers of books with a seat inside, and walls full of them.
    let high = min(a.h - 0.4, 5.2);
    m.el(Kind::Furniture, "wall of books");
    let rows = (high / 0.36).floor() as usize;
    for k in 0..rows {
        let z = k as f64 * 0.36;
        m.cube(Mat::Oak, -a.x + 0.05, a.y - 0.36, z, a.x - 0.05, a.y - 0.04, z + 0.03);
        let mut u = -a.x + 0.1;
        while u < a.x - 0.5 {
            let w = rng.range(0.25, 0.9);
            m.cube([Mat::Books, Mat::Books, a.col[0], a.col[1], Mat::RedPaint][rng.below(5)], u, a.y - 0.3, z + 0.03, min(u + w, a.x - 0.1), a.y - 0.08, z + rng.range(0.22, 0.31));
            u += w + if rng.chance(0.15) { 0.3 } else { 0.0 };
        }
    }
    take(t, -a.x, a.y - 1.2, a.x, a.y);
    for _ in 0..(a.x * a.y / 5.0) as usize + 1 {
        let r = rng.range(0.9, 1.6);
        let p = p2(rng.range(-1.0, 1.0) * (a.x - r - 0.2), rng.range(-0.8, 0.6) * (a.y - r));
        if t.iter().any(|o| dist2(o.0, p) < o.1 + r + 1.0) {
            continue;
        }
        let gap = rng.range(0.0, TAU);
        let h = min(rng.range(1.8, 4.2), a.h - 0.5);
        m.el(Kind::Furniture, "tower of books");
        let c = (r * 9.0) as usize + 8;
        for k in 0..(h / 0.36).floor() as usize {
            let z = k as f64 * 0.36;
            m.tube(Mat::Oak, p.x, p.y, r - 0.3, r, z, z + 0.03, 20, gap + 0.45, gap + TAU - 0.45);
            for i in 0..c {
                let u = gap + 0.5 + (TAU - 1.0) * i as f64 / c as f64;
                let v = gap + 0.5 + (TAU - 1.0) * (i as f64 + 0.9) / c as f64;
                m.tube([Mat::Books, a.col[0], a.col[1], a.col[2], Mat::RedPaint][rng.below(5)], p.x, p.y, r - 0.24, r - 0.04, z + 0.03, z + rng.range(0.2, 0.31), 1, u, v);
            }
        }
        m.drum(a.col[2], p.x, p.y, r * 0.45, 0.0, 0.4, 16);
        t.push((p, r + 0.2));
    }
}

fn disco(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // An oval to skate round, with a rail, and the ball of mirrors over it.
    let (x, y) = (a.x - 1.2, a.y - 1.2);
    m.el(Kind::Railing, "rail round the rink");
    let c = 44;
    let at = |i: usize| { let u = i as f64 / c as f64 * TAU; let s = |v: f64| if v < 0.0 { -root(-v) } else { root(v) }; p2(x * s(cos(u)), y * s(sin(u))) };
    for i in 0..c {
        let (p, q) = (at(i), at((i + 1) % c));
        // The way in, towards the door.
        if q.y < -y * 0.7 && abs(p.x) < 2.0 {
            continue;
        }
        m.bar(a.col[0], p3(p.x, p.y, 0.95), p3(q.x, q.y, 0.95), 0.07, 0.07);
        m.bar(a.col[0], p3(p.x, p.y, 0.5), p3(q.x, q.y, 0.5), 0.04, 0.04);
        m.bar(Mat::Chrome, p3(p.x, p.y, 0.0), p3(p.x, p.y, 0.95), 0.05, 0.05);
    }
    m.el(Kind::Ornament, "ball of mirrors");
    let r = rng.range(0.4, 0.7);
    let z = a.h - r - 0.5;
    let rows = 10;
    for i in 0..rows {
        let (u, v) = (PI * i as f64 / rows as f64, PI * (i as f64 + 0.9) / rows as f64);
        let n = max(4.0, 20.0 * sin((u + v) / 2.0)) as usize;
        for j in 0..n {
            let (p, q) = (j as f64 / n as f64 * TAU, (j as f64 + 0.9) / n as f64 * TAU);
            let s = |u: f64, p: f64| p3(r * sin(u) * cos(p), r * sin(u) * sin(p), z - r * cos(u));
            m.quad(if (i + j) % 7 == 0 { Mat::Lamp } else { Mat::Mirror }, s(u, p), s(u, q), s(v, q), s(v, p));
        }
    }
    m.bar(Mat::Chrome, p3(0.0, 0.0, z + r), p3(0.0, 0.0, a.h), 0.03, 0.03);
    for i in 0..12 {
        let u = i as f64 / 12.0 * TAU;
        let p = p3(x * 0.8 * cos(u), y * 0.8 * sin(u), a.h - 0.25);
        ball(m, [Mat::RedLight, Mat::AmberLight, Mat::GreenLight, Mat::Lamp][i % 4], p, 0.16, 9);
        m.bar(Mat::DarkMetal, p3(p.x, p.y, a.h - 0.15), p3(p.x, p.y, a.h), 0.05, 0.05);
    }
    // The one who plays the records.
    m.el(Kind::Furniture, "record desk");
    m.cube(a.col[1], -1.1, -0.45, 0.0, 1.1, 0.45, 1.0);
    for s in [-0.6, 0.6] {
        m.drum(Mat::DarkMetal, s, 0.0, 0.28, 1.0, 1.04, 18);
        m.cube(Mat::DarkMetal, s * 3.0 - 0.35, -0.3, 0.0, s * 3.0 + 0.35, 0.3, 1.7);
    }
    take(t, -a.x, -a.y, a.x, a.y);
}

fn fish(m: &mut Model, at: V3, l: f64, turn: f64, col: Mat) {
    let (c, s) = (cos(turn), sin(turn));
    let q = |u: f64, v: f64, w: f64| p3(at.x + c * u - s * v, at.y + s * u + c * v, at.z + w);
    let ring = |u: f64, h: f64| (0..6).map(|k| { let b = k as f64 / 6.0 * TAU; q(u, h * 0.35 * cos(b), h * sin(b)) }).collect::<Vec<V3>>();
    m.grid(col, &vec![ring(-l * 0.45, 0.02), ring(-l * 0.1, l * 0.24), ring(l * 0.25, l * 0.2), ring(l * 0.5, 0.01)], true, 1);
    let tail = [q(-l * 0.42, 0.0, 0.0), q(-l * 0.72, 0.0, l * 0.2), q(-l * 0.72, 0.0, -l * 0.2)];
    m.tri(col, tail[0], tail[1], tail[2]);
    m.tri(col, tail[0], tail[2], tail[1]);
}

fn aquarium(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Tanks on three sides, from the floor to over the head, and drums of
    // water in the middle.
    let deep = min(rng.range(1.3, 2.2), a.y * 0.4);
    let high = min(a.h - 0.3, 3.8);
    let mut tank = |m: &mut Model, x0: f64, y0: f64, x1: f64, y1: f64, rng: &mut Rng| {
        m.el(Kind::Ornament, "tank of fish");
        m.cube(Mat::Slate, x0, y0, 0.0, x1, y1, 0.45);
        m.cube(Mat::Slate, x0, y0, high - 0.2, x1, y1, high);
        m.cap(Mat::Sand, &[p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)], 0.5, true);
        m.cap(Mat::Pool, &[p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)], high - 0.3, true);
        for (p, q) in [(p2(x0, y0), p2(x1, y0)), (p2(x1, y0), p2(x1, y1)), (p2(x1, y1), p2(x0, y1)), (p2(x0, y1), p2(x0, y0))] {
            m.block(Mat::Glass, &along(p, q), 0.0, dist2(p, q), -0.03, 0.03, 0.45, high - 0.2);
        }
        for _ in 0..(((x1 - x0) * (y1 - y0)) * 2.2) as usize + 5 {
            let l = rng.range(0.14, 0.42);
            let p = p3(rng.range(x0 + 0.5, x1 - 0.5), rng.range(y0 + 0.4, y1 - 0.4), rng.range(0.8, high - 0.6));
            fish(m, p, l, rng.range(0.0, TAU), [Mat::Citrus, Mat::Coral, Mat::Blossom, Mat::Chrome, Mat::Lagoon][rng.below(5)]);
        }
        for _ in 0..((x1 - x0) * 1.4) as usize {
            let p = p2(rng.range(x0 + 0.3, x1 - 0.3), rng.range(y0 + 0.3, y1 - 0.3));
            m.limb([Mat::Leaf, Mat::Coral, Mat::Moss][rng.below(3)], p3(p.x, p.y, 0.5), p3(p.x + rng.range(-0.3, 0.3), p.y, 0.5 + rng.range(0.4, 1.6)), 0.06, 0.02, 5);
        }
    };
    tank(m, -a.x + 0.1, a.y - deep, a.x - 0.1, a.y - 0.1, rng);
    take(t, -a.x, a.y - deep, a.x, a.y);
    let side = a.y - deep - 0.6;
    if a.x > 5.5 {
        tank(m, -a.x + 0.1, -a.y + 1.6, -a.x + 0.1 + deep, side, rng);
        take(t, -a.x, -a.y + 1.6, -a.x + deep, side);
    }
    for _ in 0..(a.x / 2.5) as usize {
        let r = rng.range(0.6, 1.1);
        let p = p2(rng.range(-0.6, 0.9) * (a.x - r), rng.range(-0.6, 0.3) * a.y);
        if t.iter().any(|o| dist2(o.0, p) < o.1 + r + 1.3) {
            continue;
        }
        m.el(Kind::Ornament, "drum of water");
        m.drum(Mat::DarkMetal, p.x, p.y, r + 0.08, 0.0, 0.4, 24);
        m.tube(Mat::Glass, p.x, p.y, r - 0.03, r, 0.4, a.h - 0.35, 24, 0.0, TAU);
        m.drum(Mat::DarkMetal, p.x, p.y, r + 0.08, a.h - 0.35, a.h - 0.02, 24);
        for i in 0..9 {
            let u = i as f64 / 9.0 * TAU;
            let k = r * 0.6;
            fish(m, p3(p.x + k * cos(u), p.y + k * sin(u), rng.range(0.8, a.h - 0.7)), rng.range(0.12, 0.24), u + PI / 2.0, a.col[i % 3]);
        }
        t.push((p, r + 0.2));
    }
}

fn climbing(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // The back wall leans out and in by facets; the holds follow it.
    let high = min(a.h - 0.3, 8.0);
    let n = max(3.0, (a.x / 1.1).floor()) as usize;
    let rows = 4;
    let out: Vec<Vec<f64>> = (0..=rows).map(|k| (0..=n).map(|_| 0.35 + rng.range(0.0, 0.9) * k as f64 / rows as f64 + rng.range(0.0, 0.4)).collect()).collect();
    let at = |i: usize, k: usize| p3(lerp(-a.x + 0.2, a.x - 0.2, i as f64 / n as f64), a.y - out[k][i], high * k as f64 / rows as f64);
    m.el(Kind::Ornament, "climbing wall");
    for k in 0..rows {
        for i in 0..n {
            let c = [Mat::Plaster, a.col[0], Mat::Whitewash, a.col[1]][rng.below(4)];
            m.quad(c, at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1));
            for _ in 0..5 {
                let (u, v) = (rng.unit(), rng.unit());
                let p = add(add(mul(at(i, k), (1.0 - u) * (1.0 - v)), mul(at(i + 1, k), u * (1.0 - v))), add(mul(at(i + 1, k + 1), u * v), mul(at(i, k + 1), (1.0 - u) * v)));
                ball(m, paint(a, rng), p, rng.range(0.05, 0.12), 7);
            }
        }
    }
    let top: Vec<V3> = (0..=n).map(|i| at(i, rows)).collect();
    let back: Vec<V3> = top.iter().map(|p| p3(p.x, a.y, p.z)).collect();
    m.grid(Mat::Plaster, &vec![top, back], false, 0);
    m.el(Kind::Furniture, "thick mat");
    m.cube(a.col[2], -a.x + 0.2, a.y - 3.4, 0.0, a.x - 0.2, a.y - 0.3, 0.3);
    for i in 0..n {
        if i % 2 == 0 {
            let p = at(i, rows);
            m.bar(Mat::Citrus, p3(p.x, p.y - 0.2, 0.3), p3(p.x, p.y - 0.12, high), 0.02, 0.02);
        }
    }
    take(t, -a.x, a.y - 3.6, a.x, a.y);
    // One free standing rock.
    if a.y > 5.0 {
        let p = p2(rng.range(-0.4, 0.4) * a.x, -a.y * 0.25);
        slides::rock(m, p.x, p.y, 0.0, min(a.y * 0.3, 1.8), min(a.h - 2.2, 3.0), rng);
        t.push((p, 2.4));
    }
}

fn bounce(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Beds set in a raised frame, with the outer ones tilted up the wall.
    let front = 2.2;
    let (x, y0, y1) = (a.x - 0.2, -a.y + front, a.y - 0.2);
    let high = 0.85;
    let (nx, ny) = (max(1.0, (2.0 * x / rng.range(2.4, 3.3)).floor()) as usize, max(1.0, ((y1 - y0) / rng.range(2.4, 3.3)).floor()) as usize);
    let (w, d) = (2.0 * x / nx as f64, (y1 - y0) / ny as f64);
    m.el(Kind::Furniture, "field of trampolines");
    for i in 0..nx {
        for j in 0..ny {
            let (u, v) = (-x + i as f64 * w, y0 + j as f64 * d);
            let e = 0.28;
            let c = a.col[(i + j) % 3];
            for (p, q, r, s) in [(u, v, u + w, v + e), (u, v + d - e, u + w, v + d), (u, v + e, u + e, v + d - e), (u + w - e, v + e, u + w, v + d - e)] {
                m.cap(c, &[p2(p, q), p2(r, q), p2(r, s), p2(p, s)], high, true);
            }
            m.cap(Mat::DarkMetal, &[p2(u + e, v + e), p2(u + w - e, v + e), p2(u + w - e, v + d - e), p2(u + e, v + d - e)], high - 0.05, true);
        }
    }
    m.quad(a.col[0], p3(-x, y0, 0.0), p3(x, y0, 0.0), p3(x, y0, high), p3(-x, y0, high));
    for s in [-1.0, 1.0] {
        let r = [p3(s * x, y0, 0.0), p3(s * x, y1, 0.0), p3(s * x, y1, high), p3(s * x, y0, high)];
        if s > 0.0 { m.quad(a.col[0], r[0], r[1], r[2], r[3]) } else { m.quad(a.col[0], r[3], r[2], r[1], r[0]) }
    }
    // Beds that lean on the back wall.
    let up = min(2.2, a.h - high - 1.6);
    for i in 0..nx {
        let u = -x + i as f64 * w;
        m.quad(Mat::DarkMetal, p3(u + 0.2, y1 - 0.8, high + 0.02), p3(u + w - 0.2, y1 - 0.8, high + 0.02), p3(u + w - 0.2, y1, high + up), p3(u + 0.2, y1, high + up));
        for q in [u + 0.1, u + w - 0.1] {
            m.bar(a.col[1], p3(q, y1 - 0.82, high + 0.05), p3(q, y1 - 0.02, high + up + 0.03), 0.22, 0.1);
        }
    }
    steps(m, -1.3, 1.3, y0 - 1.45, high, Mat::Rubber);
    // A pit of foam, deep and full.
    let _ = rng;
    take(t, -a.x, -a.y, a.x, a.y);
}

fn gym(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    m.el(Kind::Slab, "lines on the gym floor finish");
    let (x, y) = (a.x - 1.2, a.y - 1.2);
    let line = |m: &mut Model, c: Mat, p: V2, q: V2, z: f64| m.block(c, &along(p, q), 0.0, dist2(p, q), -0.025, 0.025, 0.0, z);
    for (p, q) in [(p2(-x, -y), p2(x, -y)), (p2(x, -y), p2(x, y)), (p2(x, y), p2(-x, y)), (p2(-x, y), p2(-x, -y)), (p2(0.0, -y), p2(0.0, y))] {
        line(m, Mat::Whitewash, p, q, 0.006);
    }
    for (r, c) in [(1.8, a.col[0]), (min(y, 3.2), a.col[1])] {
        for i in 0..36 {
            let u = |i: usize| i as f64 / 36.0 * TAU;
            line(m, c, p2(r * cos(u(i)), r * sin(u(i))), p2(r * cos(u(i + 1)), r * sin(u(i + 1))), 0.009);
        }
    }
    for s in [-1.0, 1.0] {
        m.el(Kind::Furniture, "basket on the wall");
        let e = s * (a.x - 0.7);
        let z = min(3.05, a.h - 1.0);
        m.cube(Mat::Whitewash, min(e, e + s * 0.04), -0.9, z - 0.15, max(e, e + s * 0.04), 0.9, z + 0.9);
        m.bar(Mat::Steel, p3(e, 0.0, z + 0.4), p3(s * a.x, 0.0, z + 0.4), 0.1, 0.1);
        let o = e - s * 0.38;
        for i in 0..14 {
            let u = |i: usize| i as f64 / 14.0 * TAU;
            m.bar(Mat::Coral, p3(o + 0.225 * cos(u(i)), 0.225 * sin(u(i)), z), p3(o + 0.225 * cos(u(i + 1)), 0.225 * sin(u(i + 1)), z), 0.02, 0.02);
            m.bar(Mat::Linen, p3(o + 0.225 * cos(u(i)), 0.225 * sin(u(i)), z), p3(o + 0.13 * cos(u(i + 1)), 0.13 * sin(u(i + 1)), z - 0.45), 0.008, 0.008);
        }
    }
    // Wall bars along the back.
    m.el(Kind::Furniture, "wall bars");
    let n = (2.0 * a.x * 0.7 / 0.95).floor() as usize;
    for i in 0..=n {
        let u = -a.x * 0.7 + i as f64 * 0.95;
        m.cube(Mat::Oak, u - 0.03, a.y - 0.2, 0.0, u + 0.03, a.y - 0.05, 2.6);
        if i < n {
            for k in 0..14 {
                let z = 0.2 + k as f64 * 0.18;
                m.bar(Mat::Oak, p3(u, a.y - 0.16, z), p3(u + 0.95, a.y - 0.16, z), 0.035, 0.035);
            }
        }
    }
    // Ropes, a box to jump and mats.
    for i in 0..5 {
        let u = -a.x * 0.55 + i as f64 * 0.9;
        m.limb(Mat::Linen, p3(u, y * 0.55, 0.4), p3(u, y * 0.55, a.h), 0.022, 0.022, 6);
        ball(m, Mat::Linen, p3(u, y * 0.55, 0.4), 0.06, 8);
    }
    let q = p2(a.x * 0.4, -y * 0.4);
    for k in 0..5 {
        let f = 1.0 - 0.07 * k as f64;
        m.cube(if k == 4 { Mat::Leather } else { Mat::Oak }, q.x - 0.75 * f, q.y - 0.4 * f, k as f64 * 0.22, q.x + 0.75 * f, q.y + 0.4 * f, k as f64 * 0.22 + 0.21);
    }
    m.cube(a.col[0], q.x + 1.2, q.y - 0.7, 0.0, q.x + 3.2, q.y + 0.7, 0.2);
    for _ in 0..4 {
        ball(m, paint(a, rng), p3(rng.range(-0.7, 0.7) * x, rng.range(-0.8, 0.2) * y, 0.12), 0.12, 12);
    }
    t.push((q, 1.6));
    t.push((p2(q.x + 2.2, q.y), 1.4));
    take(t, -a.x * 0.75, y * 0.3, a.x * 0.75, a.y);
}

fn town(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Small houses in two rows along a street, no two alike.
    let k = limit(a.h / 6.5, 0.55, 1.0);
    let mut side = |m: &mut Model, y: f64, s: f64, rng: &mut Rng| {
        let mut u = -a.x + 0.3;
        while u < a.x - 2.2 {
            let w = min(rng.range(2.0, 3.6), a.x - 0.2 - u);
            let d = rng.range(1.6, 2.2);
            let h = min(rng.range(2.6, 4.4) * k, a.h - 1.5);
            let c = [a.col[0], a.col[1], a.col[2], Mat::Blossom, Mat::Citrus, Mat::Whitewash, Mat::Lime][rng.below(7)];
            let (y0, y1) = if s > 0.0 { (y - d, y) } else { (y, y + d) };
            let f = if s > 0.0 { y0 } else { y1 };
            m.el(Kind::Ornament, "small house");
            m.cube(c, u, y0, 0.0, u + w, y1, h);
            let (e, r) = (0.14, min(w * rng.range(0.35, 0.6), a.h - h - 0.15));
            let roof = [Mat::ClayTile, Mat::Slate, Mat::RedPaint][rng.below(3)];
            let mid = u + w / 2.0;
            if rng.chance(0.65) {
                // The gable to the street.
                let (p, q) = (y0 - e, y1 + e);
                m.quad(roof, p3(u - e, q, h - 0.06), p3(u - e, p, h - 0.06), p3(mid, p, h + r), p3(mid, q, h + r));
                m.quad(roof, p3(u + w + e, p, h - 0.06), p3(u + w + e, q, h - 0.06), p3(mid, q, h + r), p3(mid, p, h + r));
                m.tri(c, p3(u, y0, h), p3(u + w, y0, h), p3(mid, y0, h + r - 0.06));
                m.tri(c, p3(u + w, y1, h), p3(u, y1, h), p3(mid, y1, h + r - 0.06));
            } else {
                // Steps, as by a canal.
                for i in 0..4 {
                    let q = w * 0.5 * i as f64 / 4.0;
                    m.cube(c, u + q, y0, h + r * i as f64 / 4.0, u + w - q, y1, h + r * (i as f64 + 1.0) / 4.0);
                }
            }
            // A door one can go through as a child, and windows that glow.
            let g = |z0: f64, z1: f64, p: f64, q: f64, mat: Mat, m: &mut Model, o: f64| m.cube(mat, p, min(f, f - s * o), z0, q, max(f, f - s * o), z1);
            let dx = u + rng.range(0.25, max(w - 1.1, 0.3));
            g(0.0, 1.55 * k + 0.2, dx, dx + 0.8, Mat::DoorWood, m, 0.05);
            g(0.0, 1.65 * k + 0.22, dx - 0.08, dx + 0.88, Mat::Whitewash, m, 0.03);
            let floors = max(1.0, (h / (1.45 * k + 0.2)).floor()) as usize;
            for l in 0..floors {
                let z = 0.75 * k + l as f64 * h / floors as f64;
                let n = (w / 0.95).floor() as usize;
                for i in 0..n {
                    let p = u + (i as f64 + 0.5) * w / n as f64;
                    if l == 0 && abs(p - dx - 0.4) < 0.85 {
                        continue;
                    }
                    g(z - 0.05, z + 0.75 * k + 0.05, p - 0.31, p + 0.31, Mat::Whitewash, m, 0.04);
                    g(z, z + 0.75 * k, p - 0.26, p + 0.26, if rng.chance(0.6) { Mat::Lamp } else { Mat::Glazing }, m, 0.055);
                }
            }
            u += w + rng.range(0.05, 0.5);
        }
    };
    side(m, a.y - 0.1, 1.0, rng);
    take(t, -a.x, a.y - 2.6, a.x, a.y);
    if a.y > 5.4 {
        // The other row leaves the door free.
        let keep = m.frame;
        side(m, -a.y * 0.28, -1.0, rng);
        take(t, -a.x, -a.y * 0.28 - 0.4, a.x, -a.y * 0.28 + 2.6);
        m.frame = keep;
    }
    for i in 0..(a.x / 2.4) as usize {
        let p = p2(-a.x + 1.4 + i as f64 * 4.8, a.y - 3.2);
        m.el(Kind::Ornament, "small street lamp");
        m.drum(Mat::DarkMetal, p.x, p.y, 0.04, 0.0, 2.1, 8);
        ball(m, Mat::Lamp, p3(p.x, p.y, 2.22), 0.15, 10);
        t.push((p, 0.3));
    }
}

fn winter(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // A hill to sledge down, and a snowman beside it.
    let h = min(a.h - 2.3, rng.range(1.6, 2.6));
    let (l, w) = (a.x * 1.2, a.y * rng.range(0.6, 0.8));
    let n = (22, 12);
    let z = |u: f64, v: f64| h * smooth(limit(1.0 - u * 1.05, 0.0, 1.0)) * smooth(limit((1.0 - abs(2.0 * v - 1.0)) * 2.6, 0.0, 1.0)) * smooth(limit(u * 9.0, 0.0, 1.0));
    m.el(Kind::Ornament, "hill of snow");
    let rows: Vec<Vec<V3>> = (0..=n.1).map(|j| (0..=n.0).map(|i| {
        let (u, v) = (i as f64 / n.0 as f64, j as f64 / n.1 as f64);
        p3(-a.x + 0.1 + l * u, a.y - 0.1 - w + w * v, z(u, v) + 0.01)
    }).collect()).collect();
    m.grid(Mat::Snow, &rows, false, 1);
    take(t, -a.x, a.y - w, -a.x + l, a.y);
    for i in 0..3 {
        let u = 0.2 + 0.25 * i as f64;
        let (x, y) = (-a.x + 0.1 + l * u, a.y - w * rng.range(0.35, 0.65));
        let k = z(u, 0.5);
        m.el(Kind::Ornament, "sledge");
        let s = (z(u + 0.05, 0.5) - k) / (l * 0.05);
        let q = |d: f64, v: f64, e: f64| p3(x + d, y + v, k + 0.03 + d * s + e);
        for v in [-0.22, 0.22] {
            m.bar(Mat::Steel, q(-0.45, v, 0.02), q(0.5, v, 0.02), 0.03, 0.05);
        }
        for d in 0..5 {
            m.bar(a.col[i % 3], q(-0.4 + d as f64 * 0.2, -0.26, 0.16), q(-0.4 + d as f64 * 0.2, 0.26, 0.16), 0.15, 0.03);
        }
    }
    let p = p2(a.x * 0.55, -a.y * 0.2);
    m.el(Kind::Ornament, "snowman");
    for (r, z) in [(0.55, 0.5), (0.4, 1.25), (0.27, 1.8)] {
        ball(m, Mat::Snow, p3(p.x, p.y, z), r, 14);
    }
    m.drum(Mat::DarkMetal, p.x, p.y, 0.32, 2.02, 2.05, 14);
    m.drum(Mat::DarkMetal, p.x, p.y, 0.2, 2.05, 2.4, 14);
    m.limb(Mat::Citrus, p3(p.x, p.y - 0.25, 1.8), p3(p.x, p.y - 0.55, 1.78), 0.05, 0.005, 7);
    m.tube(Mat::RedPaint, p.x, p.y, 0.2, 0.31, 1.52, 1.62, 14, 0.0, TAU);
    t.push((p, 0.9));
    // Columns of ice that hold the room together.
    for _ in 0..(a.x * a.y / 12.0) as usize {
        let p = p2(rng.range(-0.95, 0.95) * a.x, rng.range(-0.9, 0.9) * a.y);
        if t.iter().any(|o| dist2(o.0, p) < o.1 + 0.7) {
            continue;
        }
        m.el(Kind::Ornament, "column of ice");
        let r = rng.range(0.2, 0.42);
        m.lathe(Mat::Aqua, p.x, p.y, &[(r * 1.6, 0.0), (r, a.h * 0.25), (r * 0.6, a.h * 0.55), (r * 0.9, a.h * 0.8), (r * 2.0, a.h)], 7, 0.0, TAU, 0);
        t.push((p, r * 1.6));
    }
}

fn dunes(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let seed = rng.next() % 9000;
    let h = min(1.5, a.h - 2.4);
    let l = rng.range(3.0, 5.0);
    let (x, y0, y1) = (a.x - 0.1, -a.y + 1.4, a.y - 0.1);
    let (nx, ny) = (ceil(2.0 * x / 0.5) as usize, ceil((y1 - y0) / 0.5) as usize);
    let z = |u: f64, v: f64| {
        let e = min(min(x - abs(u), y1 - v), (v - y0) * 0.6);
        h * noise(u / l, v / l, seed) * smooth(limit(e / 1.6, 0.0, 1.0))
    };
    m.el(Kind::Ornament, "dunes");
    let rows: Vec<Vec<V3>> = (0..=ny).map(|j| (0..=nx).map(|i| {
        let (u, v) = (lerp(-x, x, i as f64 / nx as f64), lerp(y0, y1, j as f64 / ny as f64));
        p3(u, v, z(u, v) + 0.015)
    }).collect()).collect();
    m.grid(Mat::Sand, &rows, false, 1);
    // The sun on the wall, and palms.
    m.el(Kind::Ornament, "painted sun");
    let r = min(a.h * 0.3, 1.4);
    m.bar(Mat::Lamp, p3(-a.x * 0.4, a.y - 0.05, a.h * 0.6), p3(-a.x * 0.4, a.y - 0.02, a.h * 0.6), r, r);
    for _ in 0..2 + (a.x * a.y / 24.0) as usize {
        let p = p2(rng.range(-0.85, 0.85) * a.x, rng.range(-0.3, 0.8) * a.y);
        if t.iter().all(|o| dist2(o.0, p) > o.1 + 2.0) {
            slides::palm(m, p.x, p.y, z(p.x, p.y), min(a.h - 1.3, rng.range(2.6, 5.0)), rng);
            t.push((p, 0.6));
        }
    }
    take(t, -a.x, -a.y + 2.4, a.x, a.y);
}

fn dodgems(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (x, y) = (a.x - 0.8, a.y - 0.8);
    m.el(Kind::Railing, "bumper round the dodgems");
    for (p, q) in [(p2(-x, -y), p2(-1.2, -y)), (p2(1.2, -y), p2(x, -y)), (p2(x, -y), p2(x, y)), (p2(x, y), p2(-x, y)), (p2(-x, y), p2(-x, -y))] {
        m.block(Mat::Rubber, &along(p, q), 0.0, dist2(p, q), -0.12, 0.12, 0.0, 0.36);
        m.block(a.col[0], &along(p, q), 0.0, dist2(p, q), -0.1, 0.1, 0.36, 0.44);
    }
    let z = min(a.h - 0.4, 3.4);
    m.el(Kind::Ornament, "net over the dodgems");
    let g = 1.0;
    for i in 0..=(2.0 * x / g) as usize {
        let u = -x + i as f64 * g;
        m.bar(Mat::Chrome, p3(u, -y, z), p3(u, y, z), 0.02, 0.02);
    }
    for i in 0..=(2.0 * y / g) as usize {
        let v = -y + i as f64 * g;
        m.bar(Mat::Chrome, p3(-x, v, z), p3(x, v, z), 0.02, 0.02);
    }
    for (u, v) in [(-x, -y), (x, -y), (x, y), (-x, y)] {
        m.drum(a.col[1], u, v, 0.09, 0.0, a.h, 10);
    }
    let mut had: Vec<V2> = Vec::new();
    for _ in 0..400 {
        let p = p2(rng.range(-1.0, 1.0) * (x - 1.2), rng.range(-1.0, 1.0) * (y - 1.2));
        if had.len() > (x * y / 7.0) as usize || had.iter().any(|o| dist2(*o, p) < 2.3) {
            continue;
        }
        had.push(p);
        let keep = m.frame;
        let (c, s) = { let u = rng.range(0.0, TAU); (cos(u), sin(u)) };
        m.frame = Frame { x: keep.x + keep.c * p.x - keep.s * p.y, y: keep.y + keep.s * p.x + keep.c * p.y, z: keep.z, c: keep.c * c - keep.s * s, s: keep.s * c + keep.c * s };
        let k = paint(a, rng);
        m.el(Kind::Furniture, "dodgem");
        let row = |r: f64, z: f64, f: f64| (0..20).map(|i| { let u = i as f64 / 20.0 * TAU; p3(0.95 * r * cos(u), 0.62 * r * sin(u) * (1.0 - f * max(cos(u), 0.0)), z) }).collect::<Vec<V3>>();
        m.grid(Mat::Rubber, &vec![row(0.96, 0.1, 0.2), row(1.04, 0.16, 0.2), row(1.04, 0.32, 0.2), row(0.95, 0.38, 0.2)], true, 1);
        m.grid(k, &vec![row(0.95, 0.38, 0.2), row(0.9, 0.6, 0.25), row(0.74, 0.7, 0.3), row(0.62, 0.55, 0.3), row(0.56, 0.3, 0.3), row(0.02, 0.3, 0.3)], true, 1);
        m.cube(Mat::Leather, -0.5, -0.32, 0.3, -0.12, 0.32, 0.48);
        m.cube(Mat::Leather, -0.6, -0.32, 0.3, -0.46, 0.32, 0.92);
        m.limb(Mat::DarkMetal, p3(0.42, 0.0, 0.4), p3(0.2, 0.0, 0.72), 0.025, 0.02, 6);
        m.tube(Mat::DarkMetal, 0.18, 0.0, 0.12, 0.15, 0.7, 0.73, 12, 0.0, TAU);
        m.bar(Mat::Chrome, p3(-0.72, 0.0, 0.6), p3(-0.8, 0.0, z), 0.03, 0.03);
        m.frame = keep;
    }
    take(t, -a.x, -a.y, a.x, a.y);
}

fn mirrors(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // A maze on a net of squares: walls are taken out until one can walk to
    // every square, and never more, so there is one way and it winds.
    let g = 1.5;
    let (nx, ny) = (max(2.0, ((2.0 * a.x - 0.6) / g).floor()) as usize, max(2.0, ((2.0 * a.y - 2.0) / g).floor()) as usize);
    let (x0, y0) = (-(nx as f64) * g / 2.0, a.y - 0.3 - ny as f64 * g);
    let mut right = vec![true; nx * ny];
    let mut up = vec![true; nx * ny];
    let mut seen = vec![false; nx * ny];
    let mut stack = vec![nx / 2];
    seen[nx / 2] = true;
    while let Some(c) = stack.last().copied() {
        let (i, j) = (c % nx, c / nx);
        let mut can = Vec::new();
        if i + 1 < nx && !seen[c + 1] { can.push(c + 1) }
        if i > 0 && !seen[c - 1] { can.push(c - 1) }
        if j + 1 < ny && !seen[c + nx] { can.push(c + nx) }
        if j > 0 && !seen[c - nx] { can.push(c - nx) }
        if can.is_empty() {
            stack.pop();
            continue;
        }
        let o = can[rng.below(can.len())];
        if o == c + 1 { right[c] = false } else if o + 1 == c { right[o] = false } else if o == c + nx { up[c] = false } else { up[o] = false }
        seen[o] = true;
        stack.push(o);
    }
    // A few more, so that there is a way round.
    for _ in 0..nx * ny / 8 {
        let c = rng.below(nx * ny);
        if c % nx + 1 < nx { right[c] = false }
    }
    m.el(Kind::Partition, "mirror");
    let h = 2.3;
    let mut wall = |m: &mut Model, p: V2, q: V2| {
        let l = along(p, q);
        m.block(Mat::Mirror, &l, 0.05, l.l - 0.05, -0.02, 0.02, 0.05, h);
        for u in [0.0, l.l] {
            m.block(a.col[0], &l, u - 0.05, u + 0.05, -0.05, 0.05, 0.0, h + 0.05);
        }
        m.block(Mat::Lamp, &l, 0.05, l.l - 0.05, -0.03, 0.03, h, h + 0.05);
    };
    for j in 0..ny {
        for i in 0..nx {
            let (u, v) = (x0 + i as f64 * g, y0 + j as f64 * g);
            if right[j * nx + i] && i + 1 < nx {
                wall(m, p2(u + g, v), p2(u + g, v + g));
            }
            if up[j * nx + i] && j + 1 < ny {
                wall(m, p2(u, v + g), p2(u + g, v + g));
            }
            if j == 0 && i != nx / 2 && i != 0 {
                wall(m, p2(u, v), p2(u + g, v));
            }
        }
    }
    take(t, -a.x, y0, a.x, a.y);
}

fn museum(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // A skeleton as long as the room, on a low stage: a spine, ribs, legs.
    let l = min(a.x * 1.5, 15.0);
    let k = min(l / 10.0, (a.h - 0.8) / 3.6);
    let l = k * 10.0;
    m.el(Kind::Ornament, "stage for the skeleton");
    m.cube(Mat::Slate, -l * 0.56, a.y * 0.2 - 1.5 * k, 0.0, l * 0.56, a.y * 0.2 + 1.5 * k, 0.25);
    let y = a.y * 0.2;
    let at = |s: f64| p3(lerp(-l * 0.52, l * 0.5, s), y + 0.3 * k * sin(s * 7.0), 0.25 + k * (1.7 + 1.1 * smooth(limit((s - 0.62) / 0.3, 0.0, 1.0)) - 0.9 * smooth(limit((0.4 - s) / 0.4, 0.0, 1.0)) + 0.25 * sin(s * PI)));
    m.el(Kind::Ornament, "skeleton of a dinosaur");
    let n = 34;
    for i in 0..n {
        let (p, q) = (at(i as f64 / n as f64), at((i as f64 + 0.8) / n as f64));
        let r = k * (0.05 + 0.09 * sin(PI * limit(i as f64 / n as f64, 0.0, 1.0)));
        m.limb(Mat::Limestone, p, q, r, r, 7);
        m.bar(Mat::Limestone, p, p3(p.x, p.y, p.z + 2.4 * r), r * 0.5, r * 0.5);
        let s = i as f64 / n as f64;
        if s > 0.36 && s < 0.66 {
            let w = k * (0.75 - 9.0 * (s - 0.5) * (s - 0.5));
            for e in [-1.0, 1.0] {
                let mut o = p;
                for j in 1..6 {
                    let u = j as f64 / 5.0 * 2.5;
                    let q = p3(p.x - 0.05 * k * j as f64, p.y + e * w * sin(u) * 0.8, p.z - w * (1.0 - cos(u)) * 0.75);
                    m.limb(Mat::Limestone, o, q, 0.03 * k, 0.025 * k, 5);
                    o = q;
                }
            }
        }
    }
    for (s, h) in [(0.38, 1.0), (0.64, 0.85)] {
        let p = at(s);
        for e in [-1.0, 1.0] {
            let hip = p3(p.x, p.y + e * 0.35 * k, p.z - 0.15 * k);
            let knee = p3(p.x + 0.28 * k * h, p.y + e * 0.55 * k, 0.25 + (p.z - 0.25) * 0.5);
            let foot = p3(p.x - 0.05 * k + e * 0.2 * k, p.y + e * 0.55 * k, 0.32);
            m.limb(Mat::Limestone, hip, knee, 0.1 * k, 0.07 * k, 7);
            m.limb(Mat::Limestone, knee, foot, 0.08 * k, 0.05 * k, 7);
            for q in [-0.12, 0.0, 0.12] {
                m.limb(Mat::Limestone, foot, p3(foot.x + 0.36 * k, foot.y + q * 2.0 * k, 0.28), 0.045 * k, 0.015 * k, 5);
            }
        }
    }
    let h = at(1.0);
    ball_flat(m, Mat::Limestone, p3(h.x + 0.3 * k, h.y, h.z + 0.05 * k), p3(0.5 * k, 0.2 * k, 0.22 * k));
    m.limb(Mat::Limestone, p3(h.x + 0.05 * k, h.y, h.z - 0.2 * k), p3(h.x + 0.75 * k, h.y, h.z - 0.35 * k), 0.1 * k, 0.04 * k, 6);
    take(t, -l * 0.58, y - 1.6 * k, l * 0.58, y + 1.6 * k);
    // Glass cases along the front.
    let n = (a.x / 1.6) as usize;
    for i in 0..n {
        let p = p2(-a.x + 1.2 + i as f64 * 3.2, -a.y + 2.4);
        if abs(p.x) < 1.6 || t.iter().any(|o| dist2(o.0, p) < o.1 + 0.8) {
            continue;
        }
        m.el(Kind::Furniture, "glass case");
        m.cube(Mat::DarkTimber, p.x - 0.5, p.y - 0.4, 0.0, p.x + 0.5, p.y + 0.4, 0.85);
        for (u, v) in [(p2(p.x - 0.5, p.y - 0.4), p2(p.x + 0.5, p.y - 0.4)), (p2(p.x + 0.5, p.y - 0.4), p2(p.x + 0.5, p.y + 0.4)), (p2(p.x + 0.5, p.y + 0.4), p2(p.x - 0.5, p.y + 0.4)), (p2(p.x - 0.5, p.y + 0.4), p2(p.x - 0.5, p.y - 0.4))] {
            m.block(Mat::Glass, &along(u, v), 0.0, dist2(u, v), -0.008, 0.008, 0.85, 1.55);
        }
        ball_flat(m, [Mat::Limestone, Mat::Bronze, a.col[0]][rng.below(3)], p3(p.x, p.y, 1.02), p3(0.24, 0.16, 0.17));
        t.push((p, 0.8));
    }
}

fn fair(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Stalls with striped roofs along the back, lights on lines between them.
    let n = max(1.0, (2.0 * a.x / 3.4).floor()) as usize;
    let w = 2.0 * a.x / n as f64;
    let games = rng.below(3);
    for i in 0..n {
        let (u0, u1) = (-a.x + i as f64 * w + 0.15, -a.x + (i as f64 + 1.0) * w - 0.15);
        let (y0, y1) = (a.y - 1.9, a.y - 0.1);
        let c = a.col[i % 3];
        m.el(Kind::Furniture, "stall");
        m.cube(c, u0, y0, 0.0, u1, y0 + 0.4, 0.95);
        for u in [u0, u1 - 0.08] {
            for v in [y0, y1 - 0.08] {
                m.cube(Mat::Whitewash, u, v, 0.0, u + 0.08, v + 0.08, 2.5);
            }
        }
        let k = 8;
        for j in 0..k {
            let (p, q) = (lerp(u0 - 0.1, u1 + 0.1, j as f64 / k as f64), lerp(u0 - 0.1, u1 + 0.1, (j as f64 + 1.0) / k as f64));
            let mat = if j % 2 == 0 { c } else { Mat::Linen };
            m.quad(mat, p3(p, y0 - 0.7, 2.25), p3(q, y0 - 0.7, 2.25), p3(q, y1, 2.95), p3(p, y1, 2.95));
            m.quad(mat, p3(p, y1, 2.92), p3(q, y1, 2.92), p3(q, y0 - 0.7, 2.22), p3(p, y0 - 0.7, 2.22));
            m.quad(mat, p3(p, y0 - 0.71, 2.0), p3(q, y0 - 0.71, 2.0), p3(q, y0 - 0.71, 2.25), p3(p, y0 - 0.71, 2.25));
        }
        // What is played for or bought there.
        match (i + games) % 3 {
            0 => for r in 0..3 {
                for j in 0..(4 - r) {
                    let u = (u0 + u1) / 2.0 + (j as f64 - (3 - r) as f64 / 2.0) * 0.2;
                    m.drum(paint(a, rng), u, y1 - 0.4, 0.075, 1.0 + r as f64 * 0.2, 1.18 + r as f64 * 0.2, 10);
                }
            },
            1 => for j in 0..6 {
                let u = lerp(u0 + 0.4, u1 - 0.4, j as f64 / 5.0);
                ball(m, paint(a, rng), p3(u, y0 + 0.2, 1.08), 0.12, 9);
            },
            _ => for j in 0..5 {
                let u = lerp(u0 + 0.4, u1 - 0.4, j as f64 / 4.0);
                let k = paint(a, rng);
                ball(m, k, p3(u, y1 - 0.3, 1.5), 0.2, 9);
                ball(m, k, p3(u, y1 - 0.34, 1.76), 0.13, 9);
                for e in [-0.1, 0.1] {
                    ball(m, k, p3(u + e, y1 - 0.34, 1.87), 0.05, 7);
                }
            },
        }
    }
    take(t, -a.x, a.y - 2.9, a.x, a.y);
    let z = min(a.h - 0.5, 4.4);
    m.el(Kind::Ornament, "lines of lights");
    for i in 0..4 {
        let u = lerp(-a.x * 0.9, a.x * 0.9, i as f64 / 3.0);
        let c = (2.0 * a.y / 0.8) as usize;
        let at = |j: usize| { let s = j as f64 / c as f64; p3(u * (1.0 - s) - u * 0.3 * s, lerp(-a.y, a.y, s), z - 2.4 * s * (1.0 - s)) };
        for j in 0..c {
            m.bar(Mat::DarkMetal, at(j), at(j + 1), 0.012, 0.012);
            let p = at(j);
            ball(m, [Mat::Lamp, Mat::AmberLight][j % 2], p3(p.x, p.y, p.z - 0.07), 0.05, 6);
        }
    }
}

/// The table is a roof and the chairs are towers: one is a hand high here.
fn kitchen(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let k = min((a.h - 0.5) / 1.0, 6.0);
    let (tx, ty) = (min(a.x * 0.62, 1.1 * k), min(a.y * 0.42, 0.55 * k));
    let c = p2(-a.x * 0.12, a.y * 0.1);
    let top = 0.75 * k;
    m.el(Kind::Furniture, "giant table");
    m.cube(Mat::Oak, c.x - tx, c.y - ty, top - 0.05 * k, c.x + tx, c.y + ty, top);
    for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = p2(c.x + u * (tx - 0.09 * k), c.y + v * (ty - 0.09 * k));
        m.lathe(Mat::Oak, p.x, p.y, &[(0.03 * k, 0.0), (0.045 * k, 0.1 * k), (0.03 * k, 0.16 * k), (0.05 * k, 0.5 * k), (0.06 * k, 0.7 * k)], 16, 0.0, TAU, 1);
        t.push((p, 0.1 * k));
    }
    // The cloth hangs down in points.
    let n = (tx * 2.0 / (0.16 * k)) as usize;
    for i in 0..n {
        let (u0, u1) = (lerp(c.x - tx, c.x + tx, i as f64 / n as f64), lerp(c.x - tx, c.x + tx, (i as f64 + 1.0) / n as f64));
        for s in [-1.0, 1.0] {
            let v = c.y + s * (ty + 0.02);
            let p = [p3(u0, v, top), p3((u0 + u1) / 2.0, v, top - 0.16 * k), p3(u1, v, top)];
            m.tri(a.col[0], p[0], p[1], p[2]);
            m.tri(a.col[0], p[2], p[1], p[0]);
        }
    }
    m.cap(a.col[0], &[p2(c.x - tx, c.y - ty), p2(c.x + tx, c.y - ty), p2(c.x + tx, c.y + ty), p2(c.x - tx, c.y + ty)], top + 0.01, true);
    // Plate, cup, spoon, an apple.
    m.el(Kind::Ornament, "giant plate, cup and apple");
    m.lathe(Mat::Ceramic, c.x - tx * 0.4, c.y, &[(0.0, top + 0.02), (0.08 * k, top + 0.02), (0.14 * k, top + 0.04 * k)], 28, 0.0, TAU, 1);
    let low = min(a.h - top - 0.05, 0.14 * k);
    m.lathe(a.col[1], c.x + tx * 0.35, c.y, &[(0.0, top + 0.01), (0.035 * k, top + 0.01), (0.05 * k, top + low)], 20, 0.0, TAU, 1);
    let q = p2(a.x * 0.72, -a.y * 0.25);
    let r = min(0.11 * k, 0.6);
    ball_flat(m, Mat::RedPaint, p3(q.x, q.y, r * 0.95), p3(r, r, r));
    m.limb(Mat::DarkTimber, p3(q.x, q.y, 1.8 * r), p3(q.x + 0.15 * r, q.y, 2.5 * r), 0.05 * r, 0.04 * r, 6);
    t.push((q, r + 0.3));
    // Chairs: a seat to climb to by the rungs.
    for (u, s) in [(-0.45, 1.0), (0.45, 1.0), (0.0, -1.0)] {
        let w = 0.21 * k;
        let p = p2(c.x + u * tx * 1.2, c.y + s * (ty + 0.24 * k + 0.05));
        if abs(p.y) + w > a.y || abs(p.x) + w > a.x || (s < 0.0 && a.y < 6.0) {
            continue;
        }
        let z = 0.45 * k;
        m.el(Kind::Furniture, "giant chair");
        m.cube(a.col[2], p.x - w, p.y - w, z - 0.03 * k, p.x + w, p.y + w, z);
        for (e, f) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let back = f * s > 0.0;
            m.drum(Mat::Oak, p.x + e * (w - 0.03 * k), p.y + f * (w - 0.03 * k), 0.02 * k, 0.0, if back { min(0.92 * k, a.h - 0.1) } else { z }, 10);
            t.push((p2(p.x + e * w, p.y + f * w), 0.3));
        }
        let b = p.y + s * (w - 0.03 * k);
        for j in 0..3 {
            let z = min(0.92 * k, a.h - 0.1) - 0.05 * k - j as f64 * 0.12 * k;
            m.cube(a.col[2], p.x - w, b - 0.01 * k, z - 0.035 * k, p.x + w, b + 0.01 * k, z + 0.035 * k);
        }
    }
    let _ = rng;
}

/// A frame of cubes to climb in: each cube is open, netted, a floor or a
/// tube, by a rule that keeps a way up through it.
fn cubes(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let g = 1.25;
    let (nx, ny) = (max(2.0, ((2.0 * a.x - 1.6) / g).floor()) as usize, max(2.0, ((2.0 * a.y - 3.4) / g).floor()) as usize);
    let nz = limit(((a.h - 0.5) / g).floor(), 1.0, 5.0) as usize;
    let (x0, y0) = (-(nx as f64) * g / 2.0, a.y - 0.4 - ny as f64 * g);
    let steps_down = rng.chance(0.6);
    let high: Vec<usize> = (0..nx * ny).map(|c| {
        let j = c / nx;
        let most = if steps_down { 1 + (j + 1) * nz / ny } else { nz };
        let v = slides::few(most, nz);
        if rng.chance(0.2) && v > 1 { v - 1 } else { v }
    }).collect();
    let up = |i: i32, j: i32| if i < 0 || j < 0 || i >= nx as i32 || j >= ny as i32 { 0 } else { high[j as usize * nx + i as usize] };
    m.el(Kind::Ornament, "frame of cubes");
    for j in 0..=ny as i32 {
        for i in 0..=nx as i32 {
            let h = [up(i - 1, j - 1), up(i, j - 1), up(i - 1, j), up(i, j)].into_iter().fold(0, slides::many);
            if h > 0 {
                let (u, v) = (x0 + i as f64 * g, y0 + j as f64 * g);
                m.drum(a.col[((i + j) % 3) as usize], u, v, 0.055, 0.0, h as f64 * g + 0.06, 8);
            }
            for k in 1..=nz {
                let (u, v, z) = (x0 + i as f64 * g, y0 + j as f64 * g, k as f64 * g);
                if slides::many(up(i, j), up(i, j - 1)) >= k {
                    m.bar(Mat::Citrus, p3(u, v, z), p3(u + g, v, z), 0.075, 0.075);
                }
                if slides::many(up(i, j), up(i - 1, j)) >= k {
                    m.bar(Mat::Citrus, p3(u, v, z), p3(u, v + g, z), 0.075, 0.075);
                }
            }
        }
    }
    for j in 0..ny as i32 {
        for i in 0..nx as i32 {
            for k in 0..up(i, j) {
                let (u, v, z) = (x0 + i as f64 * g, y0 + j as f64 * g, k as f64 * g);
                let hatch = (i + 2 * j + k as i32) % 5 == 0;
                if k > 0 && !hatch {
                    m.cube(a.col[(i + j) as usize % 3], u + 0.05, v + 0.05, z - 0.04, u + g - 0.05, v + g - 0.05, z + 0.04);
                }
                // A net on the open side, so that nobody falls out.
                for (e, p, q) in [(up(i, j - 1), p2(u, v), p2(u + g, v)), (up(i + 1, j), p2(u + g, v), p2(u + g, v + g)), (up(i - 1, j), p2(u, v + g), p2(u, v)), (up(i, j + 1), p2(u + g, v + g), p2(u, v + g))] {
                    if e > k || (k == 0 && rng.chance(0.5)) {
                        continue;
                    }
                    for s in 1..4 {
                        let f = s as f64 / 4.0;
                        m.bar(Mat::Linen, p3(lerp(p.x, q.x, f), lerp(p.y, q.y, f), z), p3(lerp(p.x, q.x, f), lerp(p.y, q.y, f), z + g), 0.012, 0.012);
                        m.bar(Mat::Linen, p3(p.x, p.y, z + g * f), p3(q.x, q.y, z + g * f), 0.012, 0.012);
                    }
                }
                if rng.chance(0.12) {
                    ball(m, paint(a, rng), p3(u + g / 2.0, v + g / 2.0, z + 0.32), 0.24, 9);
                }
            }
        }
    }
    // A slide out of the front.
    let i = rng.below(nx) as i32;
    let z = min(up(i, 0) as f64 - 0.0, 2.0) * g;
    let u = x0 + i as f64 * g;
    let l = min(z * 1.5, y0 + a.y - 1.4);
    if l > 1.0 {
        m.el(Kind::Ornament, "slide out of the cubes");
        let c = 12;
        let at = |s: f64| (y0 - l * s, 0.1 + (z - 0.1) * (1.0 - smooth(s)));
        for (p, q, e) in [(0.15, g - 0.15, 0.0), (0.1, 0.15, 0.22), (g - 0.15, g - 0.1, 0.22)] {
            for s in 0..c {
                let ((v0, z0), (v1, z1)) = (at(s as f64 / c as f64), at((s as f64 + 1.0) / c as f64));
                m.hexa(a.col[0], [
                    p3(u + p, v1, z1 - 0.05), p3(u + q, v1, z1 - 0.05), p3(u + q, v0, z0 - 0.05), p3(u + p, v0, z0 - 0.05),
                    p3(u + p, v1, z1 + e), p3(u + q, v1, z1 + e), p3(u + q, v0, z0 + e), p3(u + p, v0, z0 + e),
                ]);
            }
        }
        take(t, u - 0.2, y0 - l - 1.2, u + g + 0.2, y0);
    }
    take(t, x0, y0, -x0, a.y);
}

fn planets(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // The sun low in the middle, and each planet further out on its ring.
    let r = min(a.y * 0.24, a.h * 0.22);
    let z = max(a.h * 0.55, 2.4 + r * 0.4);
    m.el(Kind::Ornament, "sun and planets");
    ball(m, Mat::Lamp, p3(0.0, 0.0, z), r, 20);
    m.bar(Mat::DarkMetal, p3(0.0, 0.0, z + r), p3(0.0, 0.0, a.h), 0.03, 0.03);
    let n = 6 + rng.below(4);
    for i in 0..n {
        let k = lerp(1.7, 0.95 * a.x / r, (i as f64 + 0.5) / n as f64) * r;
        let u = i as f64 * 2.4 + rng.range(-0.4, 0.4);
        let squash = min(1.0, (a.y - 0.6) / k);
        let s = r * [0.14, 0.2, 0.22, 0.18, 0.5, 0.42, 0.3, 0.3, 0.12, 0.1][i];
        let p = p3(k * cos(u), k * squash * sin(u), limit(z + rng.range(-0.3, 0.5), 2.3 + s, a.h - s - 0.1));
        let c = [Mat::Limestone, Mat::Citrus, Mat::Lagoon, Mat::Coral, Mat::Oak, Mat::Citrus, Mat::Aqua, Mat::Lagoon, Mat::Stone, Mat::Violet][i];
        ball(m, c, p, s, 16);
        if i == 5 {
            m.tube(Mat::Sand, p.x, p.y, s * 1.3, s * 2.0, p.z - 0.01, p.z + 0.01, 28, 0.0, TAU);
        }
        m.bar(Mat::DarkMetal, p3(p.x, p.y, p.z + s), p3(p.x, p.y, a.h), 0.015, 0.015);
        // Its way round, set in the floor.
        for j in 0..40 {
            let v = |j: usize| j as f64 / 40.0 * TAU;
            m.bar(Mat::Chrome, p3(k * cos(v(j)), k * squash * sin(v(j)), 0.0), p3(k * cos(v(j + 1)), k * squash * sin(v(j + 1)), 0.0), 0.04, 0.012);
        }
    }
    // Cushions to lie on and look up from.
    for _ in 0..(a.x * a.y / 3.0) as usize {
        let p = p2(rng.range(-0.9, 0.9) * a.x, rng.range(-0.6, 0.9) * a.y);
        if t.iter().all(|o| dist2(o.0, p) > o.1 + 0.9) {
            m.el(Kind::Furniture, "cushion");
            ball_flat(m, paint(a, rng), p3(p.x, p.y, 0.18), p3(0.55, 0.5, 0.18));
            t.push((p, 0.6));
        }
    }
}

fn cafe(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    m.el(Kind::Furniture, "cafe counter");
    let l = a.x * 0.6;
    m.cube(a.col[0], -l, a.y - 2.1, 0.0, l, a.y - 1.5, 1.0);
    m.cube(Mat::Marble, -l - 0.05, a.y - 2.18, 1.0, l + 0.05, a.y - 1.45, 1.05);
    m.block(Mat::Glass, &along(p2(-l * 0.8, a.y - 2.05), p2(0.0, a.y - 2.05)), 0.0, l * 0.8, -0.01, 0.01, 1.05, 1.45);
    for i in 0..(l * 0.75 / 0.28) as usize {
        m.lathe([Mat::Coral, Mat::Citrus, Mat::Linen, Mat::DarkTimber][i % 4], -l * 0.78 + i as f64 * 0.28, a.y - 1.8, &[(0.09, 1.05), (0.1, 1.12), (0.0, 1.22)], 9, 0.0, TAU, 1);
    }
    m.cube(Mat::Chrome, l * 0.4, a.y - 1.95, 1.05, l * 0.75, a.y - 1.6, 1.5);
    for i in 0..(2.0 * l / 1.1) as usize {
        let u = -l + 0.5 + i as f64 * 1.1;
        m.bar(Mat::DarkMetal, p3(u, a.y - 1.9, 2.1), p3(u, a.y - 1.9, a.h), 0.012, 0.012);
        m.lathe(a.col[1], u, a.y - 1.9, &[(0.16, 1.92), (0.03, 2.12)], 14, 0.0, TAU, 1);
        ball(m, Mat::Lamp, p3(u, a.y - 1.9, 1.95), 0.05, 8);
        m.drum(a.col[2], u, a.y - 2.6, 0.18, 0.68, 0.73, 14);
        m.drum(Mat::Chrome, u, a.y - 2.6, 0.025, 0.0, 0.68, 8);
    }
    take(t, -a.x, a.y - 3.0, a.x, a.y);
    let g = 2.7;
    let (nx, ny) = ((2.0 * a.x / g).floor() as usize, ((2.0 * a.y - 3.4) / g).floor() as usize);
    for i in 0..nx {
        for j in 0..ny {
            let p = p2((i as f64 - (nx as f64 - 1.0) / 2.0) * g + rng.range(-0.2, 0.2), -a.y + 1.5 + j as f64 * g + rng.range(-0.2, 0.2));
            if abs(p.x) < 1.2 && j == 0 {
                continue;
            }
            crate::things::cafe_table(m, p, &a.col, rng);
            t.push((p, 1.25));
        }
    }
}

fn blocks(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Bricks with knobs, built up into walls and towers with a gate.
    let g = 0.4;
    let brick = |m: &mut Model, x: f64, y: f64, z: f64, w: usize, d: usize, c: Mat| {
        let (l, k) = (w as f64 * g, d as f64 * g);
        m.cube(c, x + 0.004, y + 0.004, z + 0.002, x + l - 0.004, y + k - 0.004, z + 0.48);
        for i in 0..w {
            for j in 0..d {
                m.drum(c, x + (i as f64 + 0.5) * g, y + (j as f64 + 0.5) * g, 0.12, z + 0.48, z + 0.56, 9);
            }
        }
    };
    let n = ((2.0 * a.x - 1.0) / g).floor() as usize;
    let rows = limit(((a.h - 0.8) / 0.48).floor(), 2.0, 7.0) as usize;
    m.el(Kind::Ornament, "wall of toy bricks");
    let gate = n / 3 + rng.below(slides::many(n / 3, 1));
    let tops: Vec<f64> = (0..5).map(|_| rng.range(0.45, 1.0)).collect();
    for k in 0..rows {
        let mut i = if k % 2 == 0 { 0 } else { 1 };
        while i < n {
            let w = slides::few([2, 3, 4][rng.below(3)], n - i);
            let here = tops[i * 5 / n];
            let door = k < 5 && i + w > gate && i < gate + 4;
            if !door && (k as f64) < here * rows as f64 {
                brick(m, -a.x + 0.5 + i as f64 * g, a.y - 1.5, k as f64 * 0.48, w, 2, paint(a, rng));
            }
            i += w;
        }
    }
    take(t, -a.x, a.y - 1.8, a.x, a.y);
    for _ in 0..(a.x * a.y / 4.0) as usize + 2 {
        let p = p2(rng.range(-0.85, 0.85) * a.x, rng.range(-0.6, 0.5) * a.y);
        if t.iter().any(|o| dist2(o.0, p) < o.1 + 1.5) {
            continue;
        }
        if rng.chance(0.5) {
            m.el(Kind::Ornament, "pile of toy bricks");
            for k in 0..1 + rng.below(3) {
                let s = if k % 2 == 0 { (4, 2) } else { (2, 4) };
                brick(m, p.x - s.0 as f64 * g / 2.0, p.y - s.1 as f64 * g / 2.0, k as f64 * 0.48, s.0, s.1, paint(a, rng));
            }
        } else {
            let s = rng.range(0.3, 0.55);
            toy_block(m, p3(p.x, p.y, 0.0), s, rng.range(0.0, 1.5), a.col[rng.below(3)]);
            if rng.chance(0.4) {
                toy_block(m, p3(p.x, p.y, 2.01 * s), s * 0.7, rng.range(0.0, 1.5), a.col[rng.below(3)]);
            }
        }
        t.push((p, 1.0));
    }
}

fn golf(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Winding holes: a felt track with an edge, a hill or a gate on the way.
    let n = max(2.0, (a.x / 2.4).floor()) as usize;
    let w = 2.0 * a.x / n as f64;
    for i in 0..n {
        let u = -a.x + (i as f64 + 0.5) * w;
        let (y0, y1) = (-a.y + 2.4, a.y - 0.8);
        let bend = rng.range(-0.5, 0.5) * (w - 1.6);
        let f = rng.range(0.6, 1.4);
        let c = 18;
        let at = |s: f64| p2(u + bend * sin(s * PI * f), lerp(y0, y1, s));
        let hill = rng.range(0.0, 0.35);
        let z = |s: f64| 0.05 + hill * sin(PI * limit((s - 0.3) / 0.4, 0.0, 1.0));
        let half = 0.55;
        m.el(Kind::Ornament, "hole of small golf");
        let mut rows = Vec::new();
        let mut edge: [Vec<V3>; 2] = [Vec::new(), Vec::new()];
        for j in 0..=c {
            let s = j as f64 / c as f64;
            let l = along(at(s - 0.01), at(s + 0.01));
            let p = at(s);
            let k = half * if j == c { 1.0 } else { 1.0 };
            let (q, r) = (p2(p.x - l.dy * k, p.y + l.dx * k), p2(p.x + l.dy * k, p.y - l.dx * k));
            rows.push(vec![p3(q.x, q.y, z(s)), p3(r.x, r.y, z(s))]);
            edge[0].push(p3(q.x, q.y, z(s) + 0.05));
            edge[1].push(p3(r.x, r.y, z(s) + 0.05));
        }
        m.grid(Mat::Felt, &rows, false, 1);
        for e in edge.iter() {
            for j in 0..c {
                m.bar(a.col[i % 3], e[j], e[j + 1], 0.09, 0.14 + 2.0 * hill);
            }
        }
        let p = at(0.95);
        m.drum(Mat::DarkMetal, p.x, p.y, 0.06, 0.0, z(0.95) + 0.006, 12);
        m.drum(Mat::Whitewash, p.x, p.y, 0.012, 0.0, 1.5, 6);
        for (q, r) in [(0.0, 0.004), (0.0, -0.004)] {
            let _ = q;
            let f = [p3(p.x, p.y + r, 1.5), p3(p.x, p.y + r, 1.2), p3(p.x + 0.4, p.y + r, 1.35)];
            if r > 0.0 { m.tri(Mat::Coral, f[0], f[1], f[2]) } else { m.tri(Mat::Coral, f[2], f[1], f[0]) }
        }
        ball(m, Mat::Whitewash, p3(at(0.12).x, at(0.12).y, z(0.12) + 0.03), 0.03, 7);
        for j in 0..=8 {
            t.push((at(j as f64 / 8.0), 0.85));
        }
    }
}

fn pillows(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Sheets over lines: a tent between the walls, and all the cushions.
    let n = max(1.0, (a.x / 1.9).floor()) as usize;
    let w = 2.0 * a.x / n as f64;
    for i in 0..n {
        let (u0, u1) = (-a.x + i as f64 * w + 0.25, -a.x + (i as f64 + 1.0) * w - 0.25);
        let (y0, y1) = (-a.y + 1.9, a.y - 0.2);
        if y1 - y0 < 1.6 {
            continue;
        }
        let h = min(rng.range(1.5, 2.3), a.h - 0.4);
        let mid = (u0 + u1) / 2.0;
        let c = 10;
        m.el(Kind::Ornament, "tent of sheets");
        let sheet = |s: f64, e: f64| (0..=c).map(|j| { let v = j as f64 / c as f64; p3(lerp(mid, if e > 0.0 { u1 } else { u0 }, s), lerp(y0, y1, v), h * (1.0 - s) * (1.0 - 0.1 * sin(v * PI)) + 0.3 * s * (1.0 - s) * sin(v * 19.0) * 0.2 - 0.35 * s * (1.0 - s) + 0.01) }).collect::<Vec<V3>>();
        for e in [-1.0, 1.0] {
            let rows: Vec<Vec<V3>> = (0..=6).map(|k| sheet(k as f64 / 6.0, e)).collect();
            let mut back = rows.clone();
            back.reverse();
            m.grid([a.col[i % 3], Mat::Linen][(i + if e > 0.0 { 1 } else { 0 }) % 2], &rows, false, 1);
            m.grid(Mat::Linen, &back, false, 1);
        }
        m.bar(Mat::Oak, p3(mid, y0 - 0.1, h), p3(mid, y1 + 0.1, h), 0.05, 0.05);
        for v in [y0 - 0.05, y1 + 0.05] {
            m.bar(Mat::Oak, p3(mid, v, 0.0), p3(mid, v, h), 0.05, 0.05);
        }
        for _ in 0..5 {
            let p = p2(rng.range(u0 + 0.6, u1 - 0.5), rng.range(y0 + 0.4, y1 - 0.4));
            ball_flat(m, paint(a, rng), p3(p.x, p.y, 0.13), p3(0.36, 0.3, 0.13));
        }
        for k in 0..6 {
            ball(m, Mat::Lamp, p3(mid + 0.06, lerp(y0, y1, k as f64 / 5.0), h - 0.1), 0.03, 6);
        }
        take(t, u0, y0, u1, y1);
    }
}

fn pumps(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // The filters that keep the water clean, behind glass, for all to see.
    let r = limit(min(a.y * 0.35, (a.h - 0.9) * 0.45), 0.4, 1.1);
    let n = max(1.0, ((2.0 * a.x - 0.6) / (2.0 * r + 0.6)).floor()) as usize;
    let y = a.y - r - 0.4;
    for i in 0..n {
        let u = (i as f64 - (n as f64 - 1.0) / 2.0) * (2.0 * r + 0.6);
        let c = a.col[i % 3];
        m.el(Kind::Furniture, "sand filter");
        m.lathe(c, u, y, &[(r * 0.5, 0.0), (r * 0.5, 0.3), (r * 0.9, 0.45), (r, 0.8), (r, 0.5 + 1.5 * r), (r * 0.7, 0.75 + 1.8 * r), (0.0, 0.85 + 1.9 * r)], 24, 0.0, TAU, 1);
        m.tube(Mat::Steel, u, y, r, r + 0.03, 0.9, 0.98, 24, 0.0, TAU);
        m.el(Kind::Ornament, "pipes of the filters");
        for (k, z) in [(0, 0.7), (1, 0.4 + 1.5 * r)] {
            m.limb([Mat::Lagoon, Mat::Lime][k], p3(u, y - r + 0.02, z), p3(u, y - r - 0.35, z), 0.07, 0.07, 9);
        }
        m.drum(Mat::RedPaint, u, y - r - 0.35, 0.1, 0.68 + 0.09, 0.8, 10);
    }
    m.el(Kind::Ornament, "pipes of the filters");
    let l = (n as f64 - 1.0) / 2.0 * (2.0 * r + 0.6) + r;
    for (c, z) in [(Mat::Lagoon, 0.7), (Mat::Lime, 0.4 + 1.5 * r)] {
        m.limb(c, p3(-l, y - r - 0.35, z), p3(l, y - r - 0.35, z), 0.09, 0.09, 10);
        m.limb(c, p3(l, y - r - 0.35, z), p3(l, y - r - 0.35, a.h), 0.09, 0.09, 10);
    }
    let _ = rng;
    take(t, -a.x, y - r - 0.8, a.x, a.y);
}

fn changing(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let lk = slides::look(rng);
    let n = max(1.0, ((2.0 * a.x - 0.3) / 1.28).floor()) as usize;
    let deep = min(1.3, a.y);
    // Closets along the back, basins and lockers on the other side.
    let w = slides::cubicles(m, -a.x + 0.1, a.y - deep - 0.05, n, deep, 0.0, &lk, rng);
    for i in 0..n {
        if i % 2 == 0 {
            m.el(Kind::Furniture, "closet");
            let u = -a.x + 0.1 + (i as f64 + 0.5) * w / n as f64;
            m.lathe(Mat::Ceramic, u, a.y - 0.75, &[(0.12, 0.0), (0.1, 0.2), (0.19, 0.4), (0.13, 0.41)], 12, 0.0, TAU, 1);
        }
    }
    if a.y > 2.2 {
        let n = max(1.0, (a.x / 0.8).floor()) as usize;
        for i in 0..n {
            let u = a.x - 0.5 - i as f64 * 0.75;
            if u < 1.0 {
                break;
            }
            m.el(Kind::Furniture, "basin");
            m.cube(Mat::Ceramic, u - 0.25, -a.y + 0.05, 0.72, u + 0.25, -a.y + 0.45, 0.85);
            m.cube(Mat::Mirror, u - 0.25, -a.y + 0.02, 1.15, u + 0.25, -a.y + 0.04, 1.85);
        }
        let k = ((a.x - 1.2) / 0.38).floor();
        if k > 1.0 {
            slides::lockers(m, -a.x + 0.1, -a.y + 0.05, k as usize, 0.0, false, &lk, rng);
        }
    }
    take(t, -a.x, -a.y, a.x, a.y);
}
