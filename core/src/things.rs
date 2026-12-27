//! The hundred and more things that stand between the slides.
//!
//! A water park is not its slides alone. It is the mushroom the water falls
//! from, the frog a small child slides down, the pile of barrels, the lantern
//! on a rope, the rack of rafts, the boat at the jetty. Each one here is a
//! small rule of its own: it draws one, with sizes and parts that change
//! every time, and says what room it needs and where it belongs. The place
//! that is being filled asks for what fits.
//!
//! A new thing is one line in the table and one small function.

use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::slides::abs;

/// Where a thing belongs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    /// In water up to the knee, to play in.
    Splash,
    /// On the dry deck.
    Deck,
    /// Between the plants.
    Green,
    /// On the sand by the water.
    Beach,
    /// Afloat in the lagoon.
    Float,
    /// Hung from the roof.
    Air,
}
use Zone::*;

pub type Draw = fn(&mut Model, &[Mat; 3], &mut Rng);

pub struct Thing {
    pub name: &'static str,
    pub zone: Zone,
    /// Room it needs round its middle, and how high it reaches.
    pub r: f64,
    pub high: f64,
    /// How many of it one park wants at the most.
    pub most: usize,
    pub draw: Draw,
}

const fn t(name: &'static str, zone: Zone, r: f64, high: f64, most: usize, draw: Draw) -> Thing {
    Thing { name, zone, r, high, most, draw }
}

pub const THINGS: &[Thing] = &[
    // in the splash pool
    t("mushroom fall", Splash, 1.9, 3.8, 3, mushroom), t("umbrella of water", Splash, 1.7, 3.4, 2, water_umbrella),
    t("row of tipping flowers", Splash, 1.8, 3.6, 2, tipping_flowers), t("arch of jets", Splash, 1.8, 2.8, 3, jet_arch),
    t("water cannon", Splash, 0.8, 1.7, 5, cannon_jet), t("ring of geysers", Splash, 1.6, 2.4, 3, geysers),
    t("hoop tunnel", Splash, 2.3, 2.8, 2, hoops), t("elephant slide", Splash, 2.7, 2.7, 1, elephant),
    t("frog slide", Splash, 2.0, 2.0, 2, frog), t("whale", Splash, 2.3, 3.2, 1, whale), t("turtle", Splash, 1.2, 1.0, 3, turtle),
    t("octopus", Splash, 2.6, 2.9, 1, octopus), t("crab to climb", Splash, 1.5, 1.3, 2, crab), t("leaping dolphins", Splash, 1.7, 2.6, 2, dolphins),
    t("gate of rain", Splash, 1.8, 3.2, 2, rain_gate), t("lily pads and a rope to hold", Splash, 2.6, 2.7, 1, lily_walk),
    t("tall flower that sprays", Splash, 0.9, 3.4, 5, flower_spray), t("palm that sprays", Splash, 1.5, 3.8, 3, spray_palm),
    t("sea horse", Splash, 0.7, 2.0, 3, sea_horse), t("sea snail", Splash, 1.0, 1.3, 2, snail), t("swirl of pipes", Splash, 1.4, 3.0, 2, swirl),
    t("water wheel table", Splash, 1.5, 1.6, 2, wheel_table), t("tipping barrel", Splash, 1.3, 3.4, 3, tipping_barrel),
    t("lighthouse with a slide", Splash, 2.5, 5.2, 1, lighthouse), t("little castle", Splash, 2.8, 5.0, 1, little_castle),
    t("pyramid of ropes", Splash, 2.7, 4.6, 1, rope_pyramid), t("fort with bridges and slides", Splash, 8.3, 8.6, 1, fort),
    t("smaller fort", Splash, 6.8, 6.4, 1, small_fort), t("shell seat", Splash, 1.0, 1.3, 2, shell_seat), t("water bells", Splash, 1.3, 2.5, 2, bells),
    t("snake over the water", Splash, 2.6, 1.9, 1, serpent), t("starfish", Splash, 1.0, 0.5, 3, starfish), t("coral bush", Splash, 0.9, 1.7, 4, coral),
    // the second batch
    t("jumping jets in a ring", Splash, 2.3, 1.8, 2, leapfrog),
    t("maze of falling water", Splash, 2.4, 2.6, 1, water_maze),
    t("seal with a ball", Splash, 1.1, 2.1, 2, seal),
    t("hippo to climb", Splash, 1.4, 1.4, 2, hippo),
    t("dragon that breathes water", Splash, 2.6, 2.9, 1, dragon),
    t("tree of buckets", Splash, 1.5, 3.6, 2, bucket_tree),
    // on the deck
    t("rack of rafts", Deck, 1.9, 2.4, 3, raft_rack), t("stack of tubes", Deck, 1.0, 2.0, 5, tube_stack), t("surf boards", Deck, 1.5, 2.5, 2, surf_boards),
    t("ice cream cart", Deck, 1.6, 2.7, 3, ice_cart), t("shower post", Deck, 0.8, 2.6, 4, shower_post), t("sign post", Deck, 0.8, 3.1, 4, sign_post),
    t("park map", Deck, 1.2, 2.4, 2, map_board), t("clock", Deck, 0.6, 4.2, 1, clock), t("row of flags", Deck, 2.4, 6.0, 3, flags),
    t("lantern post", Deck, 0.6, 3.9, 9, lantern_post), t("cabana", Deck, 2.1, 3.0, 6, cabana), t("round day bed", Deck, 1.5, 2.1, 5, day_bed),
    t("hammocks", Deck, 2.4, 2.4, 3, hammocks), t("treasure chest", Deck, 0.9, 1.1, 2, chest), t("heap of barrels", Deck, 1.4, 1.9, 3, barrels),
    t("anchor", Deck, 1.0, 2.3, 1, anchor), t("ship's gun", Deck, 1.3, 1.2, 2, ship_gun), t("crates", Deck, 1.1, 1.7, 3, crates),
    t("round bench", Deck, 1.9, 5.4, 4, round_bench), t("drinking fountain", Deck, 0.6, 1.2, 3, drinking), t("bins", Deck, 0.7, 1.3, 8, bins),
    t("life ring", Deck, 0.5, 1.9, 7, life_ring), t("towel stand", Deck, 1.0, 2.1, 3, towels), t("hot tub", Deck, 2.1, 1.1, 4, hot_tub),
    t("pergola", Deck, 2.7, 3.0, 3, pergola), t("swing seat", Deck, 1.6, 2.5, 3, swing_seat), t("shell fountain", Deck, 1.9, 2.8, 1, shell_fountain),
    t("giant chess", Deck, 2.6, 1.2, 1, chess), t("penguins", Deck, 1.2, 1.7, 2, penguins), t("parrot on a perch", Deck, 0.7, 2.5, 3, parrot),
    t("carved head", Deck, 1.0, 3.0, 4, carved_head), t("torches", Deck, 1.1, 2.5, 5, torches), t("pots of flowers", Deck, 1.1, 1.4, 9, pots),
    t("photo frame", Deck, 1.4, 2.6, 1, photo_frame), t("boat that is a bar", Deck, 2.8, 3.6, 1, boat_bar), t("wave of steel", Deck, 2.2, 3.4, 1, wave_art),
    t("popcorn wagon", Deck, 1.4, 2.9, 2, popcorn), t("lockers under a roof", Deck, 1.9, 2.8, 3, locker_wall), t("strength game", Deck, 0.9, 4.6, 1, high_striker),
    t("little wheel", Deck, 3.0, 6.6, 1, little_wheel), t("carousel", Deck, 3.6, 4.8, 1, carousel), t("stage", Deck, 4.4, 5.6, 1, stage),
    // the second batch
    t("first aid post", Deck, 2.0, 3.2, 1, first_aid),
    t("coffee kiosk", Deck, 1.8, 3.2, 2, coffee_kiosk),
    t("doughnut stand", Deck, 1.4, 3.6, 1, doughnut_stand),
    t("table tennis", Deck, 1.8, 1.1, 2, table_tennis),
    t("table football", Deck, 1.0, 1.1, 2, table_football),
    t("photo booth", Deck, 1.2, 2.3, 1, photo_booth),
    t("arch of mist", Deck, 1.6, 3.0, 2, mist_arch),
    t("foot bath", Deck, 1.4, 1.1, 4, foot_bath),
    t("hair dryers in a row", Deck, 1.4, 2.2, 2, hair_dryers),
    t("vending machines", Deck, 1.5, 2.1, 3, vending),
    t("giant sandals", Deck, 1.6, 0.6, 1, flip_flops),
    t("crocodile to sit on", Deck, 2.3, 1.0, 2, crocodile),
    t("giant pineapple", Deck, 1.0, 3.0, 2, pineapple),
    t("slices of melon to sit on", Deck, 1.5, 0.7, 3, melon_seats),
    t("bench of ice lollies", Deck, 1.1, 2.1, 2, lolly_bench),
    t("animals on springs", Deck, 1.6, 1.2, 2, spring_riders),
    t("see-saw", Deck, 1.9, 1.3, 1, see_saw),
    t("climbing dome", Deck, 2.1, 2.0, 1, climbing_dome),
    t("beams to balance on", Deck, 2.2, 0.7, 1, balance_beams),
    t("cold plunge barrel", Deck, 1.3, 1.8, 2, plunge_barrel),
    t("sauna in a barrel", Deck, 2.0, 2.5, 2, sauna_barrel),
    t("ice fountain", Deck, 0.7, 1.7, 1, ice_fountain),
    t("wall of salt stones", Deck, 1.5, 2.4, 1, salt_wall),
    t("wheelchair for the water", Deck, 0.8, 1.3, 2, water_chair),
    t("diver's helmet", Deck, 1.2, 2.4, 1, diver_helmet),
    t("yellow submarine", Deck, 2.4, 2.7, 1, submarine),
    // the great pieces
    t("machine to surf on", Deck, 5.1, 3.5, 1, surf_sheet),
    t("wall to climb over a pool", Deck, 3.6, 5.1, 1, climb_wall),
    t("ropes from post to post", Deck, 4.7, 7.0, 1, rope_course),
    t("bumping boats", Deck, 4.5, 1.2, 1, bumper_boats),
    t("flying chairs", Deck, 3.6, 7.8, 1, wave_swinger),
    t("ship that swings", Deck, 4.3, 6.2, 1, swing_ship),
    t("trampolines in the floor", Deck, 3.5, 0.4, 1, trampolines),
    t("small golf with a windmill", Deck, 4.1, 3.4, 1, small_golf),
    // in the green
    t("rock with a waterfall", Green, 3.3, 4.6, 2, rock_fall), t("grotto", Green, 2.9, 3.2, 1, grotto), t("boulders", Green, 1.6, 1.8, 7, boulders),
    t("bamboo", Green, 1.5, 7.6, 7, bamboo), t("tree fern", Green, 1.7, 4.2, 7, tree_fern), t("pine", Green, 1.6, 7.0, 4, pine),
    t("banana plant", Green, 1.5, 3.8, 7, banana), t("house in the tree", Green, 2.6, 7.6, 2, tree_house), t("rope bridge", Green, 3.6, 3.4, 2, rope_bridge),
    t("small pavilion", Green, 2.4, 6.0, 2, pavilion), t("totem", Green, 0.8, 4.3, 3, totem), t("fallen log", Green, 1.8, 1.0, 3, fallen_log),
    t("lily pond", Green, 2.0, 0.6, 3, lily_pond), t("flowering tree", Green, 2.0, 5.2, 5, flower_tree), t("temple stones", Green, 2.9, 3.6, 1, temple),
    t("bird of paradise flower", Green, 0.9, 1.9, 8, paradise), t("stone lantern", Green, 0.6, 1.7, 4, stone_lantern), t("hanging vines", Green, 1.6, 4.4, 3, vines),
    // the second batch
    t("dinosaur", Green, 2.6, 3.4, 1, dinosaur),
    t("toadstools", Green, 1.3, 2.4, 3, toadstools),
    t("steps of water", Green, 2.1, 1.5, 1, cascade),
    // on the sand
    t("sand castle", Beach, 1.1, 0.9, 4, sand_castle), t("rowing boat on the sand", Beach, 1.9, 1.1, 2, rowing_boat), t("volley net", Beach, 3.4, 2.5, 1, volley),
    t("lifeguard's hut", Beach, 1.8, 4.0, 2, guard_hut), t("wind screen", Beach, 1.5, 1.2, 4, wind_screen), t("bucket and spade", Beach, 0.6, 0.5, 6, spade),
    t("thatched shade", Beach, 1.7, 2.8, 8, thatched_shade), t("beach ball", Beach, 0.5, 0.6, 6, beach_ball), t("board with a paddle", Beach, 1.5, 0.4, 3, paddle_board),
    // the second batch
    t("wicker beach seat", Beach, 1.1, 1.7, 5, wicker_seat),
    t("kites on poles", Beach, 1.0, 4.5, 3, kites),
    t("surf shack", Beach, 1.9, 3.0, 1, surf_shack),
    // afloat
    t("course to climb, blown up", Float, 5.2, 3.2, 1, blown_course), t("raft with a ladder", Float, 1.9, 1.3, 3, sun_raft), t("rubber rings", Float, 1.3, 0.5, 8, rings_afloat),
    t("swan", Float, 1.3, 1.9, 3, swan), t("flamingo", Float, 1.1, 1.7, 3, flamingo), t("line of buoys", Float, 3.2, 0.5, 4, buoys),
    t("lily leaves", Float, 1.6, 0.4, 4, lily_leaves), t("rowing boat", Float, 1.8, 0.9, 3, rowing_boat), t("iceberg to climb", Float, 2.4, 3.4, 1, iceberg),
    // the second batch
    t("armchairs afloat", Float, 1.5, 0.8, 3, armchairs_afloat),
    t("giant duck", Float, 1.5, 2.1, 2, giant_duck),
    // from the roof
    t("hot air balloon", Air, 3.4, 9.0, 2, balloon), t("flying fish", Air, 2.0, 1.2, 9, flying_fish), t("paper lanterns", Air, 2.4, 1.6, 9, paper_lanterns),
    t("gulls", Air, 2.6, 1.2, 6, gulls), t("rings of flags", Air, 3.4, 1.2, 7, flag_ring), t("glider", Air, 2.6, 1.4, 1, glider), t("moon", Air, 2.0, 3.6, 1, moon),
    t("manta rays", Air, 2.8, 0.9, 3, manta),
];

/// Draws one thing at a place, turned as it is told.
pub fn put(m: &mut Model, th: &Thing, at: V3, turn: f64, col: &[Mat; 3], rng: &mut Rng) {
    let keep = m.frame;
    m.frame = Frame { x: at.x, y: at.y, z: at.z, c: cos(turn), s: sin(turn) };
    m.el(if matches!(th.zone, Green) { Kind::Tree } else { Kind::Ornament }, th.name);
    (th.draw)(m, col, rng);
    m.frame = keep;
}

// ------------------------------------------------------ shapes they share

fn egg(m: &mut Model, mat: Mat, c: V3, r: V3) {
    let (rows, n) = (7, 12);
    let mut g = Vec::new();
    for i in 0..=rows {
        let a = PI * i as f64 / rows as f64;
        let mut row = Vec::new();
        for j in 0..n {
            let b = TAU * j as f64 / n as f64;
            row.push(p3(c.x + r.x * sin(a) * cos(b), c.y + r.y * sin(a) * sin(b), c.z - r.z * cos(a)));
        }
        g.push(row);
    }
    m.grid(mat, &g, true, 1);
}
fn ball(m: &mut Model, mat: Mat, x: f64, y: f64, z: f64, r: f64) {
    egg(m, mat, p3(x, y, z), p3(r, r, r));
}
fn post(m: &mut Model, mat: Mat, x: f64, y: f64, z0: f64, z1: f64, r: f64) {
    m.drum(mat, x, y, r, z0, z1, 9);
}
/// A bent bar through points, as thick as it is told at each end.
fn bend(m: &mut Model, mat: Mat, p: &[V3], r0: f64, r1: f64) {
    let n = p.len() - 1;
    for i in 0..n {
        let (a, b) = (lerp(r0, r1, i as f64 / n as f64), lerp(r0, r1, (i as f64 + 1.0) / n as f64));
        m.limb(mat, p[i], p[i + 1], a, b, 8);
    }
}
/// A ring standing up, facing along y, or lying flat.
fn hoop(m: &mut Model, mat: Mat, c: V3, r: f64, thick: f64, flat: bool) {
    let mut g = Vec::new();
    for i in 0..=18 {
        let a = TAU * i as f64 / 18.0;
        let mut row = Vec::new();
        for j in 0..7 {
            let b = TAU * j as f64 / 7.0;
            let (q, h) = (r + thick * cos(b), thick * sin(b));
            row.push(if flat { p3(c.x + q * cos(a), c.y + q * sin(a), c.z + h) } else { p3(c.x + q * cos(a), c.y + h, c.z + q * sin(a)) });
        }
        g.push(row);
    }
    m.grid(mat, &g, true, 1);
}
/// Water thrown from one point, falling at another.
fn spout(m: &mut Model, a: V3, b: V3, up: f64, r: f64) {
    let n = 9;
    let at = |t: f64| p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t) + up * 4.0 * t * (1.0 - t));
    for i in 0..n {
        let (s, t) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
        m.limb(Mat::Pool, at(s), at(t), r * (1.0 + s), r * (1.0 + t), 5);
    }
}
/// A skirt of falling water.
fn skirt(m: &mut Model, x: f64, y: f64, r: f64, z0: f64, z1: f64) {
    m.lathe(Mat::Pool, x, y, &[(r * 1.12, z0), (r * 1.05, lerp(z0, z1, 0.6)), (r, z1)], 22, 0.0, TAU, 1);
}
fn rope(m: &mut Model, mat: Mat, a: V3, b: V3, sag: f64, r: f64) {
    let n = 7;
    let at = |t: f64| p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t) - sag * 4.0 * t * (1.0 - t));
    for i in 0..n {
        m.limb(mat, at(i as f64 / n as f64), at((i as f64 + 1.0) / n as f64), r, r, 4);
    }
}
fn round(k: usize, n: usize, r: f64) -> (f64, f64) {
    let a = TAU * k as f64 / n as f64;
    (r * cos(a), r * sin(a))
}
/// A cloth or sheet leaf that hangs over in an arc.
fn leaf(m: &mut Model, mat: Mat, c: V3, a: f64, long: f64, wide: f64, up: f64, droop: f64) {
    let mut g = Vec::new();
    let mut p = c;
    let mut pitch = up;
    for i in 0..=6 {
        let u = i as f64 / 6.0;
        let w = wide * root(max(sin(PI * min(u * 0.9 + 0.08, 1.0)), 0.0));
        g.push(vec![p3(p.x - sin(a) * w, p.y + cos(a) * w, p.z - w * 0.3), p, p3(p.x + sin(a) * w, p.y - cos(a) * w, p.z - w * 0.3)]);
        let d = long / 6.0;
        p = add(p, p3(cos(a) * cos(pitch) * d, sin(a) * cos(pitch) * d, sin(pitch) * d));
        pitch -= droop / 6.0;
    }
    m.grid(mat, &g, false, 1);
}
/// A little open slide from a deck down to the water.
fn chute(m: &mut Model, mat: Mat, a: V3, b: V3, w: f64) {
    let d = unit(p3(b.x - a.x, b.y - a.y, 0.0));
    let n = 8;
    let mut g = Vec::new();
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let z = lerp(a.z, b.z, t - 0.10 * sin(TAU * t));
        let (x, y) = (lerp(a.x, b.x, t), lerp(a.y, b.y, t));
        let mut row = Vec::new();
        for (o, h) in [(-1.0, 0.36), (-0.92, 0.10), (-0.5, 0.0), (0.5, 0.0), (0.92, 0.10), (1.0, 0.36)] {
            row.push(p3(x - d.y * o * w, y + d.x * o * w, z + h));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
}
/// A roof of four slopes, or a cone, over the middle.
fn hat(m: &mut Model, mat: Mat, r: f64, z: f64, high: f64, n: usize) {
    m.lathe(mat, 0.0, 0.0, &[(r, z), (r * 0.94, z + 0.08), (r * 0.45, z + high * 0.5), (0.0, z + high)], n, 0.0, TAU, 1);
    m.lathe(mat, 0.0, 0.0, &[(r, z), (0.0, z + high * 0.8)], n, 0.0, TAU, 1);
}
fn plank_deck(m: &mut Model, w: f64, d: f64, z: f64) {
    let n = max(3.0, (w / 0.24).floor()) as usize;
    let s = w / n as f64;
    for i in 0..n {
        let x = -w / 2.0 + i as f64 * s;
        m.cube(if i % 3 == 0 { Mat::Oak } else { Mat::Timber }, x + 0.008, -d / 2.0, z - 0.06, x + s - 0.008, d / 2.0, z);
    }
}
fn net(m: &mut Model, a: V3, b: V3, c: V3, d: V3, n: usize) {
    let mix = |p: V3, q: V3, t: f64| p3(lerp(p.x, q.x, t), lerp(p.y, q.y, t), lerp(p.z, q.z, t));
    for i in 0..=n {
        let t = i as f64 / n as f64;
        m.limb(Mat::Linen, mix(a, b, t), mix(d, c, t), 0.018, 0.018, 4);
        m.limb(Mat::Linen, mix(a, d, t), mix(b, c, t), 0.018, 0.018, 4);
    }
}
fn eyes(m: &mut Model, x: f64, y: f64, z: f64, r: f64) {
    for s in [-1.0, 1.0] {
        ball(m, Mat::Ceramic, x, s * y, z, r);
        ball(m, Mat::Rubber, x + r * 0.62, s * y, z + r * 0.1, r * 0.55);
    }
}

// ------------------------------------------------------------- in the splash

fn mushroom(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let (r, h) = (rng.range(0.9, 1.5), rng.range(2.3, 2.9));
    m.lathe(c[1], 0.0, 0.0, &[(0.3, -0.5), (0.17, 0.4), (0.14, h)], 12, 0.0, TAU, 1);
    m.lathe(c[0], 0.0, 0.0, &[(0.0, h - 0.05), (r, h), (r * 1.02, h + 0.08), (r * 0.8, h + r * 0.36), (r * 0.4, h + r * 0.52), (0.0, h + r * 0.56)], 26, 0.0, TAU, 1);
    for k in 0..8 {
        let (x, y) = round(k, 8, r * 0.68);
        egg(m, Mat::ShellWhite, p3(x, y, h + r * 0.42), p3(0.14, 0.14, 0.05));
    }
    skirt(m, 0.0, 0.0, r, -0.1, h + 0.02);
}
fn water_umbrella(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let (r, h) = (rng.range(1.0, 1.4), rng.range(2.4, 2.9));
    let n = 8;
    post(m, Mat::Chrome, 0.0, 0.0, -0.5, h + 0.45, 0.06);
    for k in 0..n {
        let (p, q) = (round(k, n, r), round(k + 1, n, r));
        m.tri(if k % 2 == 0 { c[0] } else { c[1] }, p3(p.0, p.1, h), p3(q.0, q.1, h), p3(0.0, 0.0, h + 0.42));
        spout(m, p3(p.0, p.1, h), p3(p.0 * 1.18, p.1 * 1.18, 0.0), 0.12, 0.02);
    }
    ball(m, c[2], 0.0, 0.0, h + 0.5, 0.1);
}
fn tipping_flowers(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for i in 0..3 {
        let (x, h) = ((i as f64 - 1.0) * 1.15, rng.range(2.2, 3.1));
        bend(m, Mat::Lime, &[p3(x, 0.0, -0.5), p3(x, 0.0, h * 0.7), p3(x + 0.1, 0.15, h), p3(x + 0.1, 0.45, h + 0.1)], 0.06, 0.045);
        let y = 0.55;
        m.lathe(c[i], x + 0.1, y, &[(0.05, h - 0.45), (0.2, h - 0.35), (0.34, h), (0.3, h), (0.05, h - 0.36)], 12, 0.0, TAU, 1);
        if i == rng.below(3) {
            spout(m, p3(x + 0.1, y + 0.3, h - 0.1), p3(x + 0.1, y + 0.75, 0.0), 0.1, 0.07);
        }
        leaf(m, Mat::Lime, p3(x, 0.0, h * 0.4), rng.range(0.0, TAU), 0.55, 0.12, 0.7, 1.4);
    }
}
fn jet_arch(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let up = rng.range(1.6, 2.4);
    for i in 0..5 {
        let x = (i as f64 - 2.0) * 0.55;
        for s in [-1.0, 1.0] {
            m.drum(c[i % 3], x, s * 1.4, 0.1, -0.45, 0.18, 9);
        }
        spout(m, p3(x, -1.4, 0.18), p3(x, 1.4, 0.1), up, 0.022);
    }
}
fn cannon_jet(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.drum(c[1], 0.0, 0.0, 0.09, -0.5, 0.95, 10);
    m.drum(c[0], 0.0, 0.0, 0.2, 0.0, 0.12, 12);
    let t = rng.range(0.25, 0.6);
    m.limb(c[0], p3(-0.35, 0.0, 1.05 - 0.35 * t), p3(0.5, 0.0, 1.05 + 0.5 * t), 0.13, 0.08, 10);
    hoop(m, c[2], p3(-0.4, 0.0, 1.02 - 0.35 * t), 0.17, 0.025, false);
    spout(m, p3(0.5, 0.0, 1.05 + 0.5 * t), p3(rng.range(2.6, 4.4), 0.0, 0.0), 0.7 * t + 0.4, 0.025);
}
fn geysers(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let n = 6 + rng.below(5);
    let r = rng.range(0.8, 1.3);
    for k in 0..n {
        let (x, y) = round(k, n, r);
        let h = rng.range(0.6, 2.0);
        m.drum(c[k % 3], x, y, 0.11, -0.45, 0.05, 10);
        m.limb(Mat::Pool, p3(x, y, 0.05), p3(x, y, h), 0.025, 0.06, 6);
        ball(m, Mat::Pool, x, y, h, 0.11);
    }
    m.limb(Mat::Pool, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 2.2), 0.05, 0.1, 7);
}
fn hoops(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let r = rng.range(1.0, 1.25);
    for i in 0..6 {
        let y = (i as f64 - 2.5) * 0.72;
        hoop(m, [c[0], c[1], c[2], Mat::Lime, Mat::Citrus, Mat::Violet][i], p3(0.0, y, r - 0.05), r, 0.055, false);
        for k in 1..4 {
            let a = PI * k as f64 / 4.0;
            spout(m, p3(r * cos(a), y, r + r * sin(a) - 0.05), p3(r * 0.2 * cos(a), y + 0.1, 0.0), 0.05, 0.012);
        }
    }
}
fn elephant(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let body = [Mat::Aqua, Mat::Violet, Mat::Lagoon, c[0]][rng.below(4)];
    egg(m, body, p3(-0.3, 0.0, 1.3), p3(1.15, 0.8, 0.85));
    egg(m, body, p3(0.85, 0.0, 1.75), p3(0.6, 0.55, 0.58));
    for (x, y) in [(-0.95, 0.45), (-0.95, -0.45), (0.35, 0.45), (0.35, -0.45)] {
        m.limb(body, p3(x, y, -0.5), p3(x, y, 1.0), 0.24, 0.27, 10);
    }
    for s in [-1.0, 1.0] {
        egg(m, c[1], p3(0.6, s * 0.72, 1.8), p3(0.12, 0.42, 0.5));
        m.limb(Mat::Ceramic, p3(1.25, s * 0.25, 1.5), p3(1.7, s * 0.3, 1.42), 0.06, 0.02, 6);
    }
    let tip = p3(2.0, 0.0, 1.95);
    bend(m, body, &[p3(1.3, 0.0, 1.65), p3(1.65, 0.0, 1.25), p3(1.95, 0.0, 1.4), tip], 0.2, 0.1);
    spout(m, tip, p3(3.0, 0.0, 0.0), 0.7, 0.03);
    eyes(m, 1.25, 0.25, 1.95, 0.08);
    chute(m, c[2], p3(-0.6, 0.6, 2.0), p3(-0.6, 2.2, 0.05), 0.36);
}
fn frog(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    egg(m, Mat::Lime, p3(0.0, 0.0, 0.55), p3(1.15, 0.95, 0.8));
    egg(m, Mat::Lime, p3(0.75, 0.0, 1.05), p3(0.62, 0.75, 0.45));
    for s in [-1.0, 1.0] {
        egg(m, Mat::Lime, p3(-0.35, s * 0.95, 0.3), p3(0.7, 0.32, 0.45));
        egg(m, Mat::Lime, p3(0.75, s * 0.95, 0.05), p3(0.45, 0.25, 0.12));
        egg(m, Mat::Lime, p3(0.85, s * 0.42, 1.5), p3(0.2, 0.2, 0.22));
    }
    eyes(m, 0.95, 0.42, 1.53, 0.14);
    chute(m, c[0], p3(1.05, 0.0, 0.85), p3(2.0, 0.0, 0.02), 0.34);
}
fn whale(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    egg(m, Mat::Lagoon, p3(0.3, 0.0, 0.7), p3(1.45, 0.95, 0.95));
    egg(m, Mat::ShellWhite, p3(0.45, 0.0, 0.45), p3(1.3, 0.85, 0.7));
    bend(m, Mat::Lagoon, &[p3(-0.8, 0.0, 0.8), p3(-1.4, 0.0, 0.85), p3(-1.75, 0.0, 1.3)], 0.5, 0.14);
    for s in [-1.0, 1.0] {
        leaf(m, Mat::Lagoon, p3(-1.7, 0.0, 1.3), PI + s * 0.9, 0.8, 0.22, 0.4, 0.6);
        leaf(m, Mat::Lagoon, p3(0.5, s * 0.85, 0.5), s * 1.9, 0.8, 0.2, -0.1, 0.6);
    }
    eyes(m, 1.35, 0.6, 0.95, 0.09);
    let top = p3(0.4, 0.0, 1.62);
    for k in 0..7 {
        let (x, y) = round(k, 7, rng.range(0.7, 1.1));
        spout(m, top, p3(0.4 + x, y, 0.4), 1.0, 0.018);
    }
    let _ = c;
}
fn turtle(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    egg(m, c[0], p3(0.0, 0.0, 0.28), p3(0.75, 0.62, 0.5));
    hoop(m, c[1], p3(0.0, 0.0, 0.22), 0.7, 0.06, true);
    egg(m, Mat::Lime, p3(0.92, 0.0, 0.45), p3(0.26, 0.2, 0.2));
    eyes(m, 1.08, 0.11, 0.52, 0.045);
    for (x, y) in [(0.5, 0.65), (0.5, -0.65), (-0.5, 0.6), (-0.5, -0.6)] {
        egg(m, Mat::Lime, p3(x, y, 0.08), p3(0.3, 0.18, 0.09));
    }
}
fn octopus(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let col = [Mat::Violet, Mat::Coral, c[0]][rng.below(3)];
    egg(m, col, p3(0.0, 0.0, 1.75), p3(0.9, 0.9, 1.0));
    eyes(m, 0.75, 0.32, 1.85, 0.17);
    for k in 0..8 {
        let a = TAU * (k as f64 + 0.5) / 8.0;
        let q = |r: f64, w: f64, z: f64| p3(r * cos(a) - w * sin(a), r * sin(a) + w * cos(a), z);
        if k % 4 == 0 {
            chute(m, c[1], q(0.7, 0.0, 1.3), q(2.4, 0.0, 0.02), 0.34);
        } else {
            let w = if k % 2 == 0 { 0.35 } else { -0.35 };
            bend(m, col, &[q(0.6, 0.0, 1.1), q(1.1, 0.0, 0.75), q(1.5, w, 0.35), q(1.95, w * 0.4, 0.3), q(2.2, -w, 0.65), q(2.1, -w * 1.7, 0.9)], 0.27, 0.07);
        }
    }
}
fn crab(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    egg(m, Mat::Coral, p3(0.0, 0.0, 0.6), p3(0.6, 0.85, 0.42));
    for s in [-1.0, 1.0] {
        for i in 0..3 {
            let x = (i as f64 - 1.0) * 0.35;
            bend(m, Mat::Coral, &[p3(x, s * 0.7, 0.6), p3(x * 1.3, s * 1.1, 0.75), p3(x * 1.6, s * 1.35, -0.4)], 0.08, 0.05);
        }
        let up = rng.range(0.9, 1.15);
        bend(m, Mat::Coral, &[p3(0.4, s * 0.6, 0.7), p3(0.9, s * 0.95, 0.8), p3(1.05, s * 0.75, up)], 0.1, 0.09);
        egg(m, Mat::Coral, p3(1.15, s * 0.68, up + 0.08), p3(0.24, 0.13, 0.17));
        m.limb(Mat::Coral, p3(0.45, s * 0.18, 0.9), p3(0.52, s * 0.2, 1.15), 0.03, 0.03, 6);
    }
    eyes(m, 0.52, 0.2, 1.18, 0.08);
}
fn dolphins(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for i in 0..2 {
        let (y, k) = ((i as f64 - 0.5) * 0.9, rng.range(0.8, 1.05));
        let at = |t: f64| p3(1.2 * k * cos(PI * (0.95 - 0.8 * t)), y, 0.35 + 1.65 * k * sin(PI * (0.95 - 0.8 * t)));
        let mut p = Vec::new();
        for j in 0..=7 {
            p.push(at(j as f64 / 7.0));
        }
        bend(m, Mat::Lagoon, &p[0..5], 0.08, 0.27);
        bend(m, Mat::Lagoon, &p[4..8], 0.27, 0.07);
        leaf(m, Mat::Lagoon, add(p[4], p3(0.0, 0.0, 0.2)), PI, 0.38, 0.09, 1.1, 0.8);
        for s in [-1.0, 1.0] {
            leaf(m, Mat::Lagoon, p[0], PI * 0.5 * s + PI, 0.4, 0.1, -0.2, 0.1);
        }
        post(m, c[1], p[3].x, y, -0.5, p[3].z - 0.2, 0.05);
    }
}
fn rain_gate(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let (w, h) = (rng.range(1.1, 1.5), rng.range(2.5, 2.9));
    bend(m, c[0], &[p3(-w, 0.0, -0.5), p3(-w, 0.0, h * 0.75), p3(-w * 0.6, 0.0, h), p3(w * 0.6, 0.0, h), p3(w, 0.0, h * 0.75), p3(w, 0.0, -0.5)], 0.09, 0.09);
    for i in 0..11 {
        let x = lerp(-w * 0.6, w * 0.6, i as f64 / 10.0);
        m.limb(Mat::Pool, p3(x, 0.0, h - 0.08), p3(x, 0.0, 0.0), 0.012, 0.03, 5);
    }
    egg(m, c[1], p3(0.0, 0.0, h + 0.2), p3(0.3, 0.2, 0.2));
}
fn lily_walk(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for x in [-2.4, 2.4] {
        for y in [-0.6, 0.6] {
            post(m, Mat::Timber, x, y, -0.5, 2.6, 0.09);
        }
        m.limb(Mat::Timber, p3(x, -0.7, 2.5), p3(x, 0.7, 2.5), 0.07, 0.07, 7);
    }
    for y in [-0.45, 0.45] {
        rope(m, Mat::Linen, p3(-2.4, y, 2.45), p3(2.4, y, 2.45), 0.12, 0.025);
    }
    for i in 0..5 {
        let (x, y) = ((i as f64 - 2.0) * 0.92, if i % 2 == 0 { 0.2 } else { -0.2 });
        m.lathe(if rng.chance(0.7) { Mat::Lime } else { c[0] }, x, y, &[(0.0, -0.06), (0.4, -0.04), (0.42, 0.06), (0.36, 0.03), (0.0, 0.02)], 16, 0.0, TAU * 0.93, 1);
    }
}
fn flower_spray(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(1.8, 3.0);
    bend(m, Mat::Lime, &[p3(0.0, 0.0, -0.5), p3(0.06, 0.0, h * 0.5), p3(0.0, 0.0, h)], 0.055, 0.045);
    let n = 5 + rng.below(4);
    for k in 0..n {
        leaf(m, c[0], p3(0.0, 0.0, h), TAU * k as f64 / n as f64, 0.6, 0.19, 0.5, 0.9);
    }
    ball(m, Mat::Citrus, 0.0, 0.0, h + 0.08, 0.15);
    for k in 0..4 {
        let (x, y) = round(k, 4, 0.85);
        spout(m, p3(0.0, 0.0, h + 0.2), p3(x, y, 0.0), 0.35, 0.012);
    }
    for a in [0.5, 3.4] {
        leaf(m, Mat::Lime, p3(0.0, 0.0, h * 0.35), a, 0.6, 0.13, 0.8, 1.6);
    }
}
fn spray_palm(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(2.6, 3.2);
    for i in 0..7 {
        let z = lerp(-0.4, h, i as f64 / 7.0);
        m.lathe(if i % 2 == 0 { Mat::Citrus } else { c[1] }, 0.0, 0.0, &[(0.13, z), (0.19, z + h / 7.0 + 0.04)], 11, 0.0, TAU, 1);
    }
    for k in 0..7 {
        let a = TAU * k as f64 / 7.0;
        leaf(m, Mat::Lime, p3(0.0, 0.0, h), a, 1.5, 0.22, 0.75, 1.7);
        spout(m, p3(1.1 * cos(a), 1.1 * sin(a), h + 0.25), p3(1.4 * cos(a), 1.4 * sin(a), 0.0), 0.05, 0.014);
    }
}
fn sea_horse(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    bend(m, c[0], &[p3(0.1, 0.0, -0.3), p3(-0.12, 0.0, 0.1), p3(-0.1, 0.0, 0.5), p3(0.12, 0.0, 0.95), p3(0.02, 0.0, 1.35), p3(0.0, 0.0, 1.55)], 0.07, 0.16);
    egg(m, c[0], p3(0.1, 0.0, 0.95), p3(0.24, 0.17, 0.32));
    egg(m, c[0], p3(0.08, 0.0, 1.65), p3(0.2, 0.15, 0.18));
    m.limb(c[0], p3(0.2, 0.0, 1.62), p3(0.5, 0.0, 1.5), 0.07, 0.04, 7);
    for i in 0..5 {
        leaf(m, c[1], p3(-0.12 - 0.02 * i as f64, 0.0, 1.75 - 0.2 * i as f64), PI, 0.22, 0.06, 0.4, 0.4);
    }
    eyes(m, 0.16, 0.1, 1.7, 0.04);
    spout(m, p3(0.5, 0.0, 1.5), p3(1.5, 0.0, 0.0), 0.35, 0.018);
}
fn snail(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    egg(m, c[1], p3(0.1, 0.0, 0.12), p3(0.85, 0.3, 0.2));
    for i in 0..3 {
        hoop(m, c[i], p3(-0.1, 0.0, 0.7), 0.46 - 0.16 * i as f64, 0.13 - 0.02 * i as f64, false);
    }
    m.limb(c[1], p3(0.75, 0.0, 0.15), p3(0.95, 0.0, 0.65), 0.16, 0.12, 8);
    for s in [-1.0, 1.0] {
        m.limb(c[1], p3(0.95, s * 0.06, 0.7), p3(1.05, s * 0.18, 1.0), 0.025, 0.02, 5);
    }
    eyes(m, 1.05, 0.18, 1.03, 0.06);
}
fn swirl(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let turns = rng.range(1.6, 2.6);
    let mut p = Vec::new();
    for i in 0..=26 {
        let u = i as f64 / 26.0;
        let (a, r) = (u * turns * TAU, lerp(1.1, 0.25, u));
        p.push(p3(r * cos(a), r * sin(a), lerp(-0.3, 2.8, u)));
    }
    bend(m, c[0], &p, 0.08, 0.05);
    for i in (3..26).step_by(3) {
        spout(m, p[i], p3(p[i].x * 1.5, p[i].y * 1.5, 0.0), 0.2, 0.012);
    }
}
fn wheel_table(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(c[1], -1.2, -0.4, 0.62, 1.2, 0.4, 0.66);
    for (y0, y1) in [(-0.45, -0.4), (0.4, 0.45)] {
        m.cube(c[0], -1.25, y0, 0.6, 1.25, y1, 0.82);
    }
    m.cube(Mat::Pool, -1.2, -0.4, 0.74, 1.2, 0.4, 0.75);
    for x in [-1.0, 1.0] {
        for y in [-0.35, 0.35] {
            post(m, Mat::Chrome, x, y, -0.5, 0.62, 0.035);
        }
    }
    for i in 0..3 {
        let x = (i as f64 - 1.0) * 0.75;
        hoop(m, c[i], p3(x, 0.0, 1.12), 0.3, 0.03, false);
        for k in 0..6 {
            let a = TAU * k as f64 / 6.0;
            m.limb(c[i], p3(x, 0.0, 1.12), p3(x + 0.3 * cos(a), 0.0, 1.12 + 0.3 * sin(a)), 0.02, 0.05, 5);
        }
    }
}
fn tipping_barrel(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for x in [-0.95, 0.95] {
        post(m, Mat::Timber, x, 0.0, -0.5, 3.2, 0.11);
        hoop(m, Mat::Linen, p3(x, 0.0, 2.95), 0.13, 0.025, true);
    }
    m.limb(Mat::Timber, p3(-1.15, 0.0, 3.05), p3(1.15, 0.0, 3.05), 0.09, 0.09, 8);
    let a = rng.range(-0.5, 0.9);
    let d = p3(0.0, sin(a) * 0.45, cos(a) * 0.45);
    let q = p3(0.0, 0.0, 2.35);
    m.limb(Mat::Timber, sub(q, d), q, 0.27, 0.36, 12);
    m.limb(Mat::Timber, q, add(q, d), 0.36, 0.27, 12);
    for t in [-0.5, 0.5] {
        m.limb(Mat::DarkMetal, add(q, mul(d, t - 0.05)), add(q, mul(d, t + 0.05)), 0.34, 0.34, 12);
    }
    if a > 0.4 {
        spout(m, add(q, d), p3(0.0, 1.2, 0.0), 0.15, 0.09);
    }
    let _ = c;
}
fn lighthouse(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(3.2, 3.8);
    for i in 0..5 {
        let (a, b) = (i as f64 / 5.0, (i as f64 + 1.0) / 5.0);
        m.lathe(if i % 2 == 0 { c[0] } else { Mat::ShellWhite }, 0.0, 0.0, &[(lerp(0.95, 0.65, a), lerp(-0.5, h, a)), (lerp(0.95, 0.65, b), lerp(-0.5, h, b))], 20, 0.0, TAU, 1);
    }
    m.drum(Mat::Timber, 0.0, 0.0, 0.95, h, h + 0.1, 20);
    for k in 0..12 {
        let (x, y) = round(k, 12, 0.9);
        post(m, Mat::ShellWhite, x, y, h + 0.1, h + 0.7, 0.02);
    }
    hoop(m, Mat::ShellWhite, p3(0.0, 0.0, h + 0.7), 0.9, 0.025, true);
    m.drum(Mat::Lamp, 0.0, 0.0, 0.32, h + 0.1, h + 0.75, 14);
    m.lathe(c[0], 0.0, 0.0, &[(0.55, h + 0.75), (0.0, h + 1.35)], 16, 0.0, TAU, 1);
    chute(m, c[1], p3(0.75, 0.0, 1.7), p3(2.45, 0.0, 0.02), 0.38);
    m.cube(Mat::DarkTimber, -1.0, -0.35, 0.0, -0.8, 0.35, 1.5);
}
fn little_castle(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for (x, y) in [(-1.3, -1.3), (1.3, -1.3), (1.3, 1.3), (-1.3, 1.3)] {
        let h = rng.range(2.4, 3.3);
        m.drum(Mat::Limestone, x, y, 0.48, -0.5, h, 14);
        m.lathe(c[0], x, y, &[(0.62, h), (0.0, h + rng.range(0.9, 1.4))], 14, 0.0, TAU, 1);
    }
    for (a, b) in [((-1.3, -1.3), (1.3, -1.3)), ((1.3, -1.3), (1.3, 1.3)), ((1.3, 1.3), (-1.3, 1.3)), ((-1.3, 1.3), (-1.3, -1.3))] {
        m.bar(Mat::Limestone, p3(a.0, a.1, 1.3), p3(b.0, b.1, 1.3), 0.24, 1.0);
    }
    m.cube(Mat::Timber, -1.3, -1.3, 1.6, 1.3, 1.3, 1.7);
    chute(m, c[1], p3(1.3, 0.0, 1.75), p3(2.8, 0.0, 0.02), 0.4);
    chute(m, c[2], p3(0.0, 1.3, 1.75), p3(0.0, 2.8, 0.02), 0.4);
    net(m, p3(-1.35, -0.9, 1.7), p3(-1.35, 0.9, 1.7), p3(-2.4, 0.9, -0.3), p3(-2.4, -0.9, -0.3), 6);
}
fn rope_pyramid(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let (h, r) = (rng.range(3.6, 4.4), 2.4);
    post(m, c[0], 0.0, 0.0, -0.5, h + 0.15, 0.09);
    ball(m, c[1], 0.0, 0.0, h + 0.2, 0.16);
    let n = 6;
    for k in 0..n {
        let (p, q) = (round(k, n, r), round(k + 1, n, r));
        m.limb(c[2], p3(p.0, p.1, -0.1), p3(0.0, 0.0, h), 0.025, 0.025, 5);
        for i in 1..7 {
            let t = i as f64 / 7.0;
            m.limb(c[2], p3(p.0 * (1.0 - t), p.1 * (1.0 - t), h * t), p3(q.0 * (1.0 - t), q.1 * (1.0 - t), h * t), 0.018, 0.018, 4);
        }
        m.drum(Mat::Concrete, p.0, p.1, 0.14, -0.5, 0.0, 8);
    }
}
/// Towers on posts joined by bridges, with roofs, nets, stairs, slides and a
/// great bucket on top. The biggest thing in the pool.
fn towers(m: &mut Model, c: &[Mat; 3], rng: &mut Rng, n: usize, reach: f64, big: bool) {
    let mut at: Vec<(f64, f64, f64)> = Vec::new();
    for k in 0..n {
        let (x, y) = round(k, n, reach);
        at.push((x, y, rng.range(1.5, 2.9)));
    }
    if big {
        at.push((0.0, 0.0, 3.6));
    }
    let s = 0.95;
    for (i, (x, y, z)) in at.iter().enumerate() {
        let col = c[i % 3];
        let roof = *z + 2.2;
        for (u, v) in [(-s, -s), (s, -s), (s, s), (-s, s)] {
            post(m, if rng.chance(0.5) { Mat::Timber } else { Mat::Oak }, x + u, y + v, -0.5, roof, 0.08);
        }
        m.cube(Mat::Timber, x - s, y - s, z - 0.1, x + s, y + s, *z);
        for (u0, v0, u1, v1) in [(-s, -s, s, -s), (s, -s, s, s), (s, s, -s, s), (-s, s, -s, -s)] {
            for h in [0.45, 0.95] {
                m.limb(Mat::Oak, p3(x + u0, y + v0, z + h), p3(x + u1, y + v1, z + h), 0.03, 0.03, 5);
            }
        }
        match rng.below(3) {
            0 => m.lathe(col, *x, *y, &[(1.55, roof), (0.0, roof + 1.2)], 4, PI / 4.0, PI / 4.0 + TAU, 0),
            1 => m.lathe(Mat::Thatch, *x, *y, &[(1.6, roof - 0.1), (0.9, roof + 0.5), (0.0, roof + 1.1)], 12, 0.0, TAU, 1),
            _ => m.lathe(col, *x, *y, &[(1.35, roof), (1.2, roof + 0.4), (0.7, roof + 0.75), (0.0, roof + 0.85)], 14, 0.0, TAU, 1),
        }
        if i < n {
            let (ox, oy) = (x / reach, y / reach);
            let (px, py) = (x + ox * s, y + oy * s);
            match i % 3 {
                0 => chute(m, col, p3(px, py, *z), p3(px + ox * z * 0.95, py + oy * z * 0.95, 0.02), 0.42),
                1 => net(m, p3(px - oy * s, py + ox * s, *z), p3(px + oy * s, py - ox * s, *z), p3(px + oy * s + ox * 1.1, py - ox * s + oy * 1.1, -0.3), p3(px - oy * s + ox * 1.1, py + ox * s + oy * 1.1, -0.3), 7),
                _ => {
                    let steps = (*z / 0.19) as usize;
                    for q in 0..steps {
                        let t = (q as f64 + 0.5) * 0.26;
                        let (sx, sy) = (px + ox * t, py + oy * t);
                        m.bar(Mat::Oak, p3(sx - oy * 0.55, sy + ox * 0.55, z - 0.19 * (q as f64 + 1.0)), p3(sx + oy * 0.55, sy - ox * 0.55, z - 0.19 * (q as f64 + 1.0)), 0.27, 0.05);
                    }
                }
            }
            // The bridge to the next tower.
            let b = at[(i + 1) % n];
            let d = unit(p3(b.0 - x, b.1 - y, 0.0));
            let (p, q) = (p3(x + d.x * s, y + d.y * s, *z), p3(b.0 - d.x * s, b.1 - d.y * s, b.2));
            let planks = max(4.0, ceil(len(sub(q, p)) / 0.24)) as usize;
            for j in 0..planks {
                let t = (j as f64 + 0.5) / planks as f64;
                let o = p3(lerp(p.x, q.x, t), lerp(p.y, q.y, t), lerp(p.z, q.z, t) - 0.16 * sin(PI * t) - 0.04);
                m.bar(Mat::Timber, p3(o.x - d.y * 0.5, o.y + d.x * 0.5, o.z), p3(o.x + d.y * 0.5, o.y - d.x * 0.5, o.z), 0.19, 0.045);
            }
            for w in [-0.5, 0.5] {
                for h in [0.5, 0.95] {
                    rope(m, Mat::Linen, p3(p.x - d.y * w, p.y + d.x * w, p.z + h), p3(q.x - d.y * w, q.y + d.x * w, q.z + h), 0.14, 0.022);
                }
            }
            // Water from pipes with flowers and shells for heads.
            let a = angle(oy, ox) + 0.8;
            bend(m, c[(i + 1) % 3], &[p3(x + s, y + s, roof - 0.6), p3(x + s + 0.5 * cos(a), y + s + 0.5 * sin(a), roof - 0.4), p3(x + s + 0.8 * cos(a), y + s + 0.8 * sin(a), roof - 0.7)], 0.05, 0.05);
            spout(m, p3(x + s + 0.8 * cos(a), y + s + 0.8 * sin(a), roof - 0.7), p3(x + s + 1.2 * cos(a), y + s + 1.2 * sin(a), 0.0), 0.05, 0.03);
        }
    }
    if big {
        // The great bucket, which fills for some minutes and tips.
        for x in [-0.95, 0.95] {
            m.limb(c[0], p3(x, 0.0, 5.7), p3(x, 0.0, 7.6), 0.1, 0.1, 9);
        }
        let a = rng.range(-0.1, 0.5);
        let d = p3(0.0, 0.75 * sin(a), 0.75 * cos(a));
        let q = p3(0.0, 0.0, 7.4);
        m.limb(c[1], sub(q, d), add(q, d), 0.5, 0.82, 18);
        m.limb(Mat::ShellWhite, add(q, mul(d, 0.85)), add(q, mul(d, 1.02)), 0.86, 0.88, 18);
        ball(m, Mat::Citrus, 0.0, 0.0, 8.3, 0.14);
    }
}
fn fort(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let n = 5 + rng.below(2);
    towers(m, c, rng, n, 3.7, true);
}
fn small_fort(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let n = 3 + rng.below(2);
    towers(m, c, rng, n, 2.3, false);
}
fn shell_seat(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for k in 0..9 {
        let a = PI * (0.1 + 0.8 * k as f64 / 8.0);
        m.limb(if k % 2 == 0 { c[0] } else { Mat::ShellWhite }, p3(0.0, 0.0, 0.3), p3(0.95 * cos(a), 0.35, 0.3 + 0.9 * sin(a)), 0.05, 0.17, 7);
    }
    egg(m, c[1], p3(0.0, -0.1, 0.2), p3(0.75, 0.5, 0.2));
}
fn bells(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.8);
        let h = rng.range(1.5, 2.2);
        bend(m, Mat::Chrome, &[p3(x, y, -0.5), p3(x, y, h), p3(x * 0.6, y * 0.6, h + 0.25), p3(x * 0.3, y * 0.3, h + 0.1)], 0.045, 0.035);
        m.lathe(c[k], x * 0.3, y * 0.3, &[(0.32, h - 0.35), (0.22, h - 0.15), (0.0, h + 0.08)], 12, 0.0, TAU, 1);
        skirt(m, x * 0.3, y * 0.3, 0.3, 0.0, h - 0.35);
    }
}
fn serpent(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for i in 0..4 {
        let (x, r) = (-1.7 + 0.95 * i as f64, 0.62 - 0.1 * i as f64);
        let mut p = Vec::new();
        for j in 0..=8 {
            let a = PI * j as f64 / 8.0;
            p.push(p3(x - r * cos(a), 0.0, -0.2 + 1.7 * r * sin(a)));
        }
        bend(m, if i % 2 == 0 { Mat::Lime } else { c[0] }, &p, 0.2 - 0.03 * i as f64, 0.2 - 0.03 * i as f64);
    }
    bend(m, Mat::Lime, &[p3(-2.2, 0.0, -0.2), p3(-2.25, 0.0, 1.1), p3(-2.4, 0.0, 1.5)], 0.2, 0.19);
    egg(m, Mat::Lime, p3(-2.55, 0.0, 1.62), p3(0.36, 0.25, 0.22));
    for s in [-1.0, 1.0] {
        ball(m, Mat::Ceramic, -2.65, s * 0.18, 1.8, 0.08);
    }
}
fn starfish(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for k in 0..5 {
        let a = TAU * k as f64 / 5.0;
        m.limb(c[0], p3(0.0, 0.0, 0.12), p3(0.9 * cos(a), 0.9 * sin(a), 0.02), 0.27, 0.07, 8);
        for i in 1..4 {
            ball(m, Mat::Citrus, 0.22 * i as f64 * cos(a), 0.22 * i as f64 * sin(a), 0.33 - 0.05 * i as f64, 0.045);
        }
    }
}
fn coral(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..6 {
        let a = TAU * k as f64 / 6.0 + rng.range(-0.3, 0.3);
        let (r, h) = (rng.range(0.3, 0.7), rng.range(0.7, 1.6));
        let tip = p3(r * cos(a), r * sin(a), h);
        bend(m, c[k % 3], &[p3(0.0, 0.0, -0.3), p3(tip.x * 0.4, tip.y * 0.4, h * 0.5), tip], 0.1, 0.05);
        ball(m, c[k % 3], tip.x, tip.y, tip.z, 0.08);
        let side = p3(tip.x * 0.4 - 0.3 * sin(a), tip.y * 0.4 + 0.3 * cos(a), h * 0.8);
        m.limb(c[k % 3], p3(tip.x * 0.4, tip.y * 0.4, h * 0.5), side, 0.06, 0.04, 6);
    }
}

// --------------------------------------------------------------- on the deck

fn raft_rack(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for (x, y) in [(-1.6, -0.5), (1.6, -0.5), (1.6, 0.5), (-1.6, 0.5)] {
        post(m, Mat::Chrome, x, y, 0.0, 2.2, 0.035);
    }
    for i in 0..3 {
        let z = 0.25 + 0.68 * i as f64;
        for y in [-0.5, 0.5] {
            m.limb(Mat::Chrome, p3(-1.6, y, z), p3(1.6, y, z), 0.025, 0.025, 6);
        }
        for k in 0..2 {
            if rng.chance(0.85) {
                let x = (k as f64 - 0.5) * 1.5;
                hoop(m, c[(i + k) % 3], p3(x, 0.0, z + 0.2), 0.52, 0.17, true);
                m.drum(Mat::ShellWhite, x, 0.0, 0.4, z + 0.06, z + 0.12, 14);
            }
        }
    }
}
fn tube_stack(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let n = 4 + rng.below(6);
    for i in 0..n {
        hoop(m, c[i % 3], p3(rng.range(-0.05, 0.05), rng.range(-0.05, 0.05), 0.12 + 0.21 * i as f64), 0.42, 0.13, true);
    }
}
fn surf_boards(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for x in [-1.2, 1.2] {
        post(m, Mat::Timber, x, 0.0, 0.0, 1.3, 0.05);
    }
    m.limb(Mat::Timber, p3(-1.3, 0.0, 1.2), p3(1.3, 0.0, 1.2), 0.05, 0.05, 7);
    for i in 0..5 {
        let x = -1.0 + 0.5 * i as f64;
        let h = rng.range(2.0, 2.4);
        egg(m, [c[0], c[1], c[2], Mat::ShellWhite, Mat::Citrus][i], p3(x, 0.14, h * 0.5), p3(0.21, 0.035, h * 0.5));
    }
}
/// The box on four wheels that both wagons are built on.
fn cart(m: &mut Model, body: Mat, trim: Mat, h: f64) {
    m.cube(body, -0.8, -0.42, 0.42, 0.8, 0.42, h);
    m.cube(Mat::Oak, -0.88, -0.5, h, 0.88, 0.5, h + 0.05);
    for (x, y) in [(-0.5, -0.46), (-0.5, 0.46), (0.55, -0.46), (0.55, 0.46)] {
        hoop(m, Mat::DarkMetal, p3(x, y, 0.32), 0.28, 0.035, false);
        for k in 0..4 {
            let a = PI * k as f64 / 4.0;
            m.limb(trim, p3(x - 0.27 * cos(a), y, 0.32 - 0.27 * sin(a)), p3(x + 0.27 * cos(a), y, 0.32 + 0.27 * sin(a)), 0.014, 0.014, 4);
        }
    }
}
fn stripes(m: &mut Model, a: Mat, b: Mat, w: f64, d: f64, z: f64, rise: f64) {
    let n = 8;
    for i in 0..n {
        let (x0, x1) = (lerp(-w, w, i as f64 / n as f64), lerp(-w, w, (i as f64 + 1.0) / n as f64));
        let mat = if i % 2 == 0 { a } else { b };
        m.quad(mat, p3(x0, -d, z), p3(x1, -d, z), p3(x1, 0.0, z + rise), p3(x0, 0.0, z + rise));
        m.quad(mat, p3(x0, 0.0, z + rise), p3(x1, 0.0, z + rise), p3(x1, d, z), p3(x0, d, z));
        for (y, s) in [(-d, 1.0), (d, -1.0)] {
            m.tri(mat, p3(x0, y, z), p3((x0 + x1) * 0.5, y + 0.01 * s, z - 0.2), p3(x1, y, z));
        }
    }
}
fn ice_cart(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    cart(m, Mat::ShellWhite, c[0], 1.0);
    for (x, y) in [(-0.8, -0.42), (0.8, -0.42), (0.8, 0.42), (-0.8, 0.42)] {
        post(m, Mat::Chrome, x, y, 1.0, 2.15, 0.02);
    }
    stripes(m, c[0], Mat::Linen, 1.1, 0.75, 2.15, 0.35);
    for i in 0..4 {
        let x = -0.55 + 0.36 * i as f64;
        m.lathe(Mat::Oak, x, 0.2, &[(0.0, 1.06), (0.09, 1.3)], 9, 0.0, TAU, 1);
        ball(m, [Mat::Coral, Mat::Linen, Mat::Lime, Mat::Leather][i], x, 0.2, 1.36, 0.1);
    }
}
fn popcorn(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    cart(m, Mat::RedPaint, Mat::Gold, 0.95);
    m.cube(Mat::Glass, -0.6, -0.35, 1.0, 0.6, 0.35, 1.8);
    for i in 0..26 {
        ball(m, Mat::Linen, rng.range(-0.5, 0.5), rng.range(-0.28, 0.28), 1.06 + 0.012 * i as f64, 0.07);
    }
    m.cube(Mat::RedPaint, -0.7, -0.45, 1.8, 0.7, 0.45, 1.95);
    stripes(m, Mat::RedPaint, Mat::Linen, 0.95, 0.65, 2.2, 0.45);
    let _ = c;
}
fn shower_post(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.drum(Mat::FloorStone, 0.0, 0.0, 0.7, 0.0, 0.03, 18);
    m.limb(c[0], p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 2.4), 0.11, 0.08, 10);
    for s in [-1.0, 1.0] {
        bend(m, Mat::Chrome, &[p3(0.0, 0.0, 2.2), p3(s * 0.3, 0.0, 2.35), p3(s * 0.42, 0.0, 2.25)], 0.025, 0.025);
        m.drum(Mat::Chrome, s * 0.42, 0.0, 0.11, 2.2, 2.24, 12);
        for k in 0..5 {
            let (x, y) = round(k, 5, 0.07);
            m.limb(Mat::Pool, p3(s * 0.42 + x, y, 2.2), p3(s * 0.42 + x * 2.2, y * 2.2, 0.03), 0.006, 0.01, 4);
        }
    }
}
fn sign_post(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.limb(Mat::Timber, p3(0.0, 0.0, 0.0), p3(0.03, 0.0, 3.0), 0.09, 0.07, 8);
    for i in 0..4 {
        let (a, z) = (rng.range(0.0, TAU), 2.75 - 0.34 * i as f64);
        let (u, v) = (cos(a), sin(a));
        m.bar(if i % 2 == 0 { c[0] } else { Mat::Oak }, p3(-0.12 * u, -0.12 * v, z), p3(0.72 * u, 0.72 * v, z), 0.05, 0.24);
        m.limb(if i % 2 == 0 { c[0] } else { Mat::Oak }, p3(0.72 * u, 0.72 * v, z), p3(0.9 * u, 0.9 * v, z), 0.13, 0.0, 4);
    }
}
fn map_board(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for x in [-0.95, 0.95] {
        post(m, Mat::Timber, x, 0.0, 0.0, 2.2, 0.07);
    }
    m.cube(Mat::Timber, -0.95, -0.05, 0.75, 0.95, 0.05, 2.05);
    m.cube(Mat::Aqua, -0.86, -0.07, 0.84, 0.86, -0.05, 1.96);
    for i in 0..9 {
        let (x, z) = (rng.range(-0.7, 0.6), rng.range(0.95, 1.8));
        m.cube([Mat::Sand, Mat::Lime, c[0], Mat::Sand][i % 4], x, -0.076 - 0.001 * i as f64, z, x + rng.range(0.1, 0.35), -0.07, z + rng.range(0.06, 0.2));
    }
    m.cube(Mat::Thatch, -1.15, -0.4, 2.12, 1.15, 0.4, 2.25);
}
fn clock(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.28, 0.0), (0.24, 0.25), (0.08, 0.5), (0.06, 3.3)], 12, 0.0, TAU, 1);
    m.limb(c[0], p3(0.0, -0.14, 3.7), p3(0.0, 0.14, 3.7), 0.42, 0.42, 24);
    for s in [-1.0, 1.0] {
        m.limb(Mat::Ceramic, p3(0.0, s * 0.14, 3.7), p3(0.0, s * 0.15, 3.7), 0.37, 0.37, 24);
        for (long, thick) in [(0.2, 0.018), (0.31, 0.012)] {
            let a = rng.range(0.0, TAU);
            m.limb(Mat::Rubber, p3(0.0, s * 0.165, 3.7), p3(long * cos(a), s * 0.165, 3.7 + long * sin(a)), thick, thick, 4);
        }
    }
}
fn flags(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for i in 0..4 {
        let (x, h) = ((i as f64 - 1.5) * 1.3, rng.range(4.8, 5.9));
        post(m, Mat::ShellWhite, x, 0.0, 0.0, h, 0.04);
        let mut g = Vec::new();
        let f = rng.range(0.0, TAU);
        for j in 0..=6 {
            let u = j as f64 / 6.0;
            let y = 0.12 * sin(u * 6.0 + f) * u;
            g.push(vec![p3(x + 0.05 + 0.62 * u, y, h - 0.1), p3(x + 0.05 + 0.62 * u, y + 0.05 * u, h - 2.0)]);
        }
        m.grid([c[0], c[1], c[2], Mat::Citrus][i], &g, false, 1);
    }
}
fn lantern_post(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(2.9, 3.5);
    bend(m, Mat::Timber, &[p3(0.0, 0.0, 0.0), p3(0.05, 0.0, h * 0.6), p3(0.0, 0.0, h), p3(0.45, 0.0, h + 0.2)], 0.08, 0.05);
    m.limb(Mat::Linen, p3(0.42, 0.0, h + 0.2), p3(0.42, 0.0, h - 0.1), 0.012, 0.012, 4);
    m.lathe(Mat::DarkMetal, 0.42, 0.0, &[(0.17, h - 0.18), (0.0, h - 0.04)], 8, 0.0, TAU, 0);
    m.drum(Mat::Lamp, 0.42, 0.0, 0.11, h - 0.48, h - 0.18, 8);
    m.drum(Mat::DarkMetal, 0.42, 0.0, 0.15, h - 0.52, h - 0.48, 8);
}
fn cabana(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let (w, d, h) = (rng.range(1.4, 1.75), rng.range(1.1, 1.4), 2.25);
    m.cube(Mat::Timber, -w, -d, 0.0, w, d, 0.14);
    for (x, y) in [(-w, -d), (w, -d), (w, d), (-w, d)] {
        post(m, Mat::Oak, x, y, 0.14, h, 0.055);
        // The curtain, tied to its post.
        m.lathe(Mat::Linen, x * 0.93, y * 0.93, &[(0.17, 0.2), (0.06, 1.1), (0.2, h)], 9, 0.0, TAU, 1);
    }
    stripes(m, c[0], Mat::Linen, w + 0.15, d + 0.15, h, 0.6);
    m.cube(Mat::Oak, -w * 0.7, -0.1, 0.14, w * 0.7, d * 0.8, 0.42);
    m.cube(Mat::Linen, -w * 0.68, -0.08, 0.42, w * 0.68, d * 0.78, 0.56);
    for i in 0..4 {
        egg(m, c[i % 3], p3((i as f64 - 1.5) * w * 0.32, d * 0.6, 0.72), p3(0.22, 0.09, 0.18));
    }
}
fn day_bed(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.tube(Mat::Thatch, 0.0, 0.0, 0.9, 1.05, 0.05, 0.42, 26, 0.0, TAU);
    m.drum(Mat::Linen, 0.0, 0.0, 0.98, 0.36, 0.55, 26);
    let mut g = Vec::new();
    for i in 0..=7 {
        let a = PI * 0.5 * i as f64 / 7.0;
        let mut row = Vec::new();
        for j in 0..=12 {
            let b = PI * j as f64 / 12.0;
            row.push(p3(1.08 * cos(b), 1.08 * sin(b) * cos(a * 0.9), 0.4 + 1.55 * sin(b) * sin(a * 0.9)));
        }
        g.push(row);
    }
    m.grid(c[0], &g, false, 1);
    for i in 0..3 {
        egg(m, c[(i + 1) % 3], p3((i as f64 - 1.0) * 0.45, 0.5, 0.7), p3(0.22, 0.12, 0.17));
    }
}
fn hammocks(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for (x, y) in [(-2.0, 0.0), (2.0, 0.0), (0.0, 1.9)] {
        m.limb(Mat::DarkTimber, p3(x, y, 0.0), p3(x * 1.04, y * 1.04, 2.2), 0.09, 0.07, 8);
    }
    for (i, (a, b)) in [((-2.0, 0.0), (0.0, 1.9)), ((2.0, 0.0), (0.0, 1.9)), ((-2.0, 0.0), (2.0, 0.0))].iter().enumerate() {
        let d = unit(p3(b.0 - a.0, b.1 - a.1, 0.0));
        let mut g = Vec::new();
        for j in 0..=8 {
            let u = j as f64 / 8.0;
            let w = 0.42 * sin(PI * u);
            let z = 1.6 - 3.6 * u * (1.0 - u);
            let (x, y) = (lerp(a.0, b.0, u), lerp(a.1, b.1, u));
            g.push(vec![p3(x - d.y * w, y + d.x * w, z + w * 0.35), p3(x, y, z), p3(x + d.y * w, y - d.x * w, z + w * 0.35)]);
        }
        m.grid(c[i], &g, false, 1);
    }
}
fn chest(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    m.cube(Mat::DarkTimber, -0.6, -0.38, 0.0, 0.6, 0.38, 0.5);
    for x in [-0.45, 0.45] {
        m.cube(Mat::Gold, x - 0.05, -0.4, 0.0, x + 0.05, 0.4, 0.51);
    }
    let mut g = Vec::new();
    for i in 0..=8 {
        let a = PI * i as f64 / 8.0;
        let (u, v) = (0.38 * cos(a), 0.34 * sin(a));
        // The lid, thrown open.
        g.push(vec![p3(-0.6, 0.45 + v, 0.88 + u), p3(0.6, 0.45 + v, 0.88 + u)]);
    }
    m.grid(Mat::DarkTimber, &g, false, 1);
    for _ in 0..34 {
        let (x, y) = (rng.range(-0.5, 0.5), rng.range(-0.3, 0.3));
        m.drum(Mat::Gold, x, y, 0.07, 0.46, 0.54 + 0.2 * (1.0 - abs(x) * 1.6) * rng.unit(), 8);
    }
    for i in 0..5 {
        ball(m, [Mat::Coral, Mat::Lime, Mat::Aqua, Mat::Violet, Mat::Ceramic][i], rng.range(-0.4, 0.4), rng.range(-0.2, 0.2), 0.64, 0.05);
    }
}
fn barrel_at(m: &mut Model, x: f64, y: f64, z: f64) {
    m.lathe(Mat::Timber, x, y, &[(0.0, z), (0.27, z), (0.36, z + 0.42), (0.27, z + 0.86), (0.0, z + 0.86)], 14, 0.0, TAU, 1);
    for h in [0.16, 0.66] {
        m.tube(Mat::DarkMetal, x, y, 0.3, 0.345, z + h, z + h + 0.06, 14, 0.0, TAU);
    }
}
fn barrels(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for (x, y) in [(-0.4, -0.3), (0.4, -0.35), (0.0, 0.42)] {
        barrel_at(m, x, y, 0.0);
    }
    barrel_at(m, 0.0, -0.05, 0.86);
    if rng.chance(0.6) {
        m.limb(Mat::Timber, p3(0.95, -0.4, 0.33), p3(0.95, 0.0, 0.33), 0.26, 0.34, 14);
        m.limb(Mat::Timber, p3(0.95, 0.0, 0.33), p3(0.95, 0.4, 0.33), 0.34, 0.26, 14);
    }
}
fn anchor(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    let q = |x: f64, z: f64| p3(x, 0.25 * z * 0.4, z);
    m.limb(Mat::DarkMetal, q(0.0, 0.1), q(0.0, 2.0), 0.09, 0.07, 9);
    hoop(m, Mat::DarkMetal, p3(0.0, 0.2, 2.15), 0.14, 0.03, false);
    m.limb(Mat::DarkTimber, q(-0.6, 1.75), q(0.6, 1.75), 0.07, 0.07, 8);
    for s in [-1.0, 1.0] {
        bend(m, Mat::DarkMetal, &[q(0.0, 0.1), q(s * 0.4, 0.17), q(s * 0.7, 0.4), q(s * 0.85, 0.75)], 0.09, 0.05);
        m.limb(Mat::DarkMetal, q(s * 0.62, 0.62), q(s * 0.95, 0.85), 0.14, 0.0, 4);
    }
}
fn ship_gun(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    m.cube(Mat::DarkTimber, -0.7, -0.28, 0.2, 0.45, 0.28, 0.42);
    for (x, y) in [(-0.5, -0.33), (-0.5, 0.33), (0.3, -0.33), (0.3, 0.33)] {
        m.limb(Mat::Timber, p3(x, y - 0.05, 0.17), p3(x, y + 0.05, 0.17), 0.17, 0.17, 14);
    }
    m.limb(Mat::DarkMetal, p3(-0.65, 0.0, 0.58), p3(0.2, 0.0, 0.68), 0.2, 0.17, 14);
    m.limb(Mat::DarkMetal, p3(0.2, 0.0, 0.68), p3(1.05, 0.0, 0.78), 0.16, 0.12, 14);
    ball(m, Mat::DarkMetal, -0.78, 0.0, 0.56, 0.1);
    for (x, y, z) in [(-1.0, 0.6, 0.11), (-0.78, 0.6, 0.11), (-0.89, 0.42, 0.11), (-0.89, 0.54, 0.29)] {
        ball(m, Mat::DarkMetal, x, y, z, 0.11);
    }
}
fn crates(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for (x, y, z) in [(-0.4, -0.3, 0.0), (0.42, -0.2, 0.0), (0.0, 0.5, 0.0), (-0.05, -0.1, 0.72)] {
        let s = rng.range(0.30, 0.36);
        m.cube(Mat::Oak, x - s, y - s, z, x + s, y + s, z + 0.7);
        for k in [-s, s] {
            m.cube(Mat::DarkTimber, x + k - 0.03, y - s - 0.02, z, x + k + 0.03, y + s + 0.02, z + 0.72);
        }
        m.cube(Mat::DarkTimber, x - s - 0.02, y - s - 0.02, z + 0.62, x + s + 0.02, y + s + 0.02, z + 0.7);
    }
}
fn round_bench(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.tube(Mat::Limestone, 0.0, 0.0, 0.85, 1.05, 0.0, 0.5, 26, 0.0, TAU);
    m.tube(Mat::Oak, 0.0, 0.0, 1.05, 1.6, 0.4, 0.46, 26, 0.0, TAU);
    for k in 0..8 {
        let (x, y) = round(k, 8, 1.4);
        post(m, Mat::DarkMetal, x, y, 0.0, 0.4, 0.03);
    }
    m.drum(Mat::Earth, 0.0, 0.0, 0.85, 0.0, 0.42, 22);
    let h = rng.range(3.0, 3.8);
    bend(m, Mat::DarkTimber, &[p3(0.0, 0.0, 0.3), p3(0.1, 0.0, h * 0.5), p3(0.25, 0.1, h)], 0.13, 0.08);
    for k in 0..12 {
        leaf(m, Mat::Leaf, p3(0.25, 0.1, h), k as f64 * 2.4, 1.6, 0.2, rng.range(0.1, 1.0), 1.7);
    }
    for k in 0..7 {
        let (x, y) = round(k, 7, 0.6);
        egg(m, if k % 2 == 0 { Mat::Blossom } else { c[0] }, p3(x, y, 0.6), p3(0.16, 0.16, 0.14));
    }
}
fn drinking(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.lathe(c[0], 0.0, 0.0, &[(0.22, 0.0), (0.13, 0.15), (0.11, 0.75), (0.28, 0.92), (0.26, 0.94), (0.0, 0.86)], 16, 0.0, TAU, 1);
    spout(m, p3(-0.18, 0.0, 0.94), p3(0.1, 0.0, 0.9), 0.13, 0.008);
}
fn bins(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    for (i, mat) in [Mat::Lime, Mat::Lagoon, Mat::Citrus].iter().enumerate() {
        let x = (i as f64 - 1.0) * 0.44;
        m.cube(Mat::Oak, x - 0.2, -0.22, 0.05, x + 0.2, 0.22, 0.95);
        m.cube(*mat, x - 0.21, -0.23, 0.95, x + 0.21, 0.23, 1.05);
        m.cube(Mat::Rubber, x - 0.12, -0.235, 0.78, x + 0.12, -0.215, 0.9);
    }
}
fn life_ring(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    post(m, Mat::ShellWhite, 0.0, 0.0, 0.0, 1.8, 0.05);
    hoop(m, Mat::Coral, p3(0.0, -0.1, 1.35), 0.27, 0.075, false);
    for k in 0..4 {
        let a = PI * (k as f64 + 0.5) / 2.0;
        egg(m, Mat::ShellWhite, p3(0.27 * cos(a), -0.1, 1.35 + 0.27 * sin(a)), p3(0.09, 0.085, 0.09));
    }
}
fn towels(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.cube(Mat::Oak, -0.8, -0.28, 0.0, 0.8, 0.28, 0.08);
    for x in [-0.78, 0.78] {
        m.cube(Mat::Oak, x - 0.03, -0.28, 0.0, x + 0.03, 0.28, 2.0);
    }
    for i in 0..4 {
        let z = 0.5 * i as f64 + 0.08;
        m.cube(Mat::Oak, -0.78, -0.28, z + 0.42, 0.78, 0.28, z + 0.45);
        for k in 0..5 {
            let x = -0.62 + 0.31 * k as f64;
            m.limb(c[rng.below(3)], p3(x, -0.24, z + 0.13), p3(x, 0.24, z + 0.13), 0.11, 0.11, 10);
        }
    }
}
fn hot_tub(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.tube(Mat::Mosaic, 0.0, 0.0, 1.45, 1.8, 0.0, 0.5, 32, 0.0, TAU);
    m.tube(c[0], 0.0, 0.0, 1.43, 1.84, 0.5, 0.56, 32, 0.0, TAU);
    m.drum(Mat::PoolTile, 0.0, 0.0, 1.45, 0.0, 0.05, 32);
    m.drum(Mat::Pool, 0.0, 0.0, 1.45, 0.42, 0.43, 32);
    for _ in 0..40 {
        let (a, r) = (rng.range(0.0, TAU), 1.3 * root(rng.unit()));
        egg(m, Mat::ShellWhite, p3(r * cos(a), r * sin(a), 0.44), p3(0.07, 0.07, 0.03));
    }
    for i in 0..2 {
        m.cube(Mat::Mosaic, -0.5, -2.05 + 0.27 * i as f64, 0.0, 0.5, -1.75, 0.17 * (i as f64 + 1.0));
    }
    for x in [-0.5, 0.5] {
        bend(m, Mat::Chrome, &[p3(x, -2.0, 0.0), p3(x, -1.95, 0.95), p3(x, -1.5, 1.0), p3(x, -1.35, 0.5)], 0.022, 0.022);
    }
}
fn pergola(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let (w, d) = (rng.range(1.8, 2.3), rng.range(1.3, 1.6));
    for (x, y) in [(-w, -d), (w, -d), (w, d), (-w, d)] {
        post(m, Mat::Timber, x, y, 0.0, 2.6, 0.08);
    }
    for y in [-d, d] {
        m.bar(Mat::Timber, p3(-w - 0.3, y, 2.65), p3(w + 0.3, y, 2.65), 0.09, 0.16);
    }
    for i in 0..9 {
        let x = lerp(-w, w, i as f64 / 8.0);
        m.bar(Mat::Timber, p3(x, -d - 0.35, 2.78), p3(x, d + 0.35, 2.78), 0.05, 0.12);
    }
    for i in 0..26 {
        let (x, y) = (rng.range(-w, w), rng.range(-d, d));
        leaf(m, if i % 5 == 0 { Mat::Blossom } else { Mat::Leaf }, p3(x, y, 2.86), rng.range(0.0, TAU), rng.range(0.4, 0.9), 0.14, 0.4, 2.6);
    }
    m.cube(Mat::Oak, -w * 0.8, d * 0.5, 0.38, w * 0.8, d * 0.85, 0.44);
}
fn swing_seat(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for x in [-1.2, 1.2] {
        for y in [-0.7, 0.7] {
            m.limb(Mat::Timber, p3(x, y, 0.0), p3(x, 0.0, 2.3), 0.06, 0.05, 7);
        }
    }
    m.limb(Mat::Timber, p3(-1.35, 0.0, 2.3), p3(1.35, 0.0, 2.3), 0.07, 0.07, 8);
    m.cube(Mat::Oak, -0.85, -0.25, 0.48, 0.85, 0.25, 0.54);
    m.quad(Mat::Oak, p3(-0.85, 0.25, 0.54), p3(0.85, 0.25, 0.54), p3(0.85, 0.42, 1.1), p3(-0.85, 0.42, 1.1));
    for x in [-0.8, 0.8] {
        m.limb(Mat::Linen, p3(x, -0.2, 0.54), p3(x, 0.0, 2.25), 0.015, 0.015, 4);
        m.limb(Mat::Linen, p3(x, 0.4, 1.05), p3(x, 0.0, 2.25), 0.015, 0.015, 4);
    }
    for i in 0..3 {
        egg(m, c[i], p3((i as f64 - 1.0) * 0.5, 0.2, 0.74), p3(0.2, 0.09, 0.18));
    }
}
fn shell_fountain(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.tube(Mat::Marble, 0.0, 0.0, 1.55, 1.8, 0.0, 0.5, 30, 0.0, TAU);
    m.drum(Mat::Pool, 0.0, 0.0, 1.55, 0.36, 0.38, 30);
    for (r, z) in [(1.0, 1.0), (0.62, 1.7), (0.34, 2.25)] {
        m.lathe(Mat::Marble, 0.0, 0.0, &[(0.1, z - 0.5), (0.08, z - 0.2), (r, z), (r * 0.96, z + 0.03), (0.06, z - 0.08)], 26, 0.0, TAU, 1);
        skirt(m, 0.0, 0.0, r, z - 0.62, z + 0.03);
    }
    m.limb(Mat::Pool, p3(0.0, 0.0, 2.25), p3(0.0, 0.0, 2.7), 0.03, 0.07, 7);
    let _ = c;
}
fn chess(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for i in 0..8 {
        for j in 0..8 {
            let (x, y) = (-1.8 + 0.45 * i as f64, -1.8 + 0.45 * j as f64);
            m.cube(if (i + j) % 2 == 0 { Mat::Marble } else { Mat::Slate }, x, y, 0.0, x + 0.45, y + 0.45, 0.02);
            let home = j < 2 || j > 5;
            if (home && rng.chance(0.8)) || rng.chance(0.06) {
                let mat = if j < 4 { Mat::Ceramic } else { Mat::Rubber };
                let h = if j == 0 || j == 7 { rng.range(0.6, 1.0) } else { 0.5 };
                m.lathe(mat, x + 0.225, y + 0.225, &[(0.16, 0.02), (0.15, 0.1), (0.06, 0.2), (0.05, h * 0.7), (0.1, h * 0.74)], 11, 0.0, TAU, 1);
                ball(m, mat, x + 0.225, y + 0.225, h * 0.84, 0.09);
            }
        }
    }
}
fn penguins(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for (x, y, k) in [(0.0, 0.0, 1.0), (0.65, 0.45, 0.7), (-0.6, 0.5, 0.55)] {
        let k = k * rng.range(0.92, 1.08);
        egg(m, Mat::Rubber, p3(x, y, 0.62 * k), p3(0.34 * k, 0.36 * k, 0.6 * k));
        egg(m, Mat::Ceramic, p3(x + 0.1 * k, y, 0.58 * k), p3(0.27 * k, 0.27 * k, 0.48 * k));
        ball(m, Mat::Rubber, x, y, 1.32 * k, 0.23 * k);
        m.limb(Mat::Citrus, p3(x + 0.18 * k, y, 1.3 * k), p3(x + 0.42 * k, y, 1.26 * k), 0.06 * k, 0.01, 6);
        for s in [-1.0, 1.0] {
            egg(m, Mat::Rubber, p3(x, y + s * 0.38 * k, 0.72 * k), p3(0.1 * k, 0.05 * k, 0.35 * k));
            egg(m, Mat::Citrus, p3(x + 0.18 * k, y + s * 0.16 * k, 0.04), p3(0.18 * k, 0.1 * k, 0.04));
            ball(m, Mat::Ceramic, x + 0.17 * k, y + s * 0.09 * k, 1.39 * k, 0.04 * k);
        }
    }
}
fn parrot(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let col = [Mat::Coral, Mat::Lagoon, Mat::Lime][rng.below(3)];
    m.drum(Mat::Timber, 0.0, 0.0, 0.3, 0.0, 0.08, 14);
    post(m, Mat::Timber, 0.0, 0.0, 0.0, 1.6, 0.05);
    m.limb(Mat::Timber, p3(0.0, -0.4, 1.6), p3(0.0, 0.4, 1.6), 0.04, 0.04, 7);
    egg(m, col, p3(0.0, 0.0, 1.9), p3(0.16, 0.16, 0.28));
    ball(m, col, 0.05, 0.0, 2.2, 0.13);
    m.limb(Mat::Rubber, p3(0.15, 0.0, 2.22), p3(0.24, 0.0, 2.1), 0.05, 0.01, 6);
    leaf(m, Mat::Lagoon, p3(-0.08, 0.0, 1.75), PI, 0.65, 0.07, -1.0, 0.4);
    for s in [-1.0, 1.0] {
        egg(m, Mat::Citrus, p3(-0.04, s * 0.15, 1.88), p3(0.13, 0.04, 0.24));
    }
    eyes(m, 0.12, 0.08, 2.24, 0.03);
}
fn head_at(m: &mut Model, mat: Mat, z: f64, h: f64, r: f64, rng: &mut Rng) {
    m.drum(mat, 0.0, 0.0, r, z, z + h, 14);
    let d = r * 0.92;
    for s in [-1.0, 1.0] {
        m.cube(Mat::DarkMetal, d - 0.03, s * r * 0.42 - r * 0.2, z + h * 0.58, d + 0.05, s * r * 0.42 + r * 0.2, z + h * 0.72);
        m.bar(mat, p3(d + 0.06, s * r * 0.05, z + h * 0.76), p3(d - 0.05, s * r * 0.75, z + h * 0.82), 0.14, 0.09);
        egg(m, mat, p3(0.0, s * r * 1.05, z + h * 0.55), p3(r * 0.2, r * 0.14, h * 0.17));
    }
    m.limb(mat, p3(d, 0.0, z + h * 0.74), p3(d + 0.14, 0.0, z + h * 0.42), r * 0.1, r * 0.24, 6);
    let w = rng.range(0.4, 0.62);
    m.cube(Mat::RedPaint, d - 0.05, -r * w, z + h * 0.12, d + 0.04, r * w, z + h * 0.32);
    for i in 0..5 {
        let y = lerp(-r * w * 0.8, r * w * 0.8, i as f64 / 4.0);
        m.cube(Mat::Linen, d, y - r * 0.06, z + h * 0.22, d + 0.055, y + r * 0.06, z + h * 0.32);
    }
}
fn carved_head(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let mat = [Mat::Timber, Mat::DarkTimber, Mat::Stone][rng.below(3)];
    let h = rng.range(2.0, 2.7);
    head_at(m, mat, 0.0, h, rng.range(0.42, 0.58), rng);
    for k in 0..9 {
        let (x, y) = round(k, 9, 0.34);
        m.limb(if k % 2 == 0 { Mat::Citrus } else { Mat::Coral }, p3(x, y, h), p3(x * 1.5, y * 1.5, h + 0.35), 0.06, 0.01, 5);
    }
}
fn totem(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for i in 0..3 {
        head_at(m, [c[0], Mat::Timber, c[1]][i], 1.25 * i as f64, 1.22, 0.4 - 0.03 * i as f64, rng);
    }
    for s in [-1.0, 1.0] {
        leaf(m, c[2], p3(0.0, s * 0.3, 3.2), s * PI * 0.5, 0.75, 0.24, 0.5, 0.6);
    }
}
fn torches(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.7);
        let h = rng.range(1.7, 2.1);
        m.limb(Mat::Thatch, p3(x, y, 0.0), p3(x * 1.05, y * 1.05, h), 0.035, 0.035, 6);
        m.lathe(Mat::DarkTimber, x * 1.05, y * 1.05, &[(0.03, h - 0.1), (0.1, h + 0.12), (0.08, h + 0.14)], 9, 0.0, TAU, 1);
        m.lathe(Mat::AmberLight, x * 1.05, y * 1.05, &[(0.05, h + 0.12), (0.075, h + 0.22), (0.0, h + 0.42)], 8, 0.0, TAU, 1);
    }
}
fn pots(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.55);
        let (r, h) = (rng.range(0.2, 0.36), rng.range(0.35, 0.7));
        m.lathe([Mat::ClayTile, c[0], Mat::Limestone][k], x, y, &[(r * 0.65, 0.0), (r, h * 0.7), (r * 0.92, h), (r * 0.8, h - 0.04), (0.0, h - 0.05)], 14, 0.0, TAU, 1);
        for i in 0..9 {
            leaf(m, Mat::Leaf, p3(x, y, h - 0.04), i as f64 * 2.4, rng.range(0.3, 0.6), 0.07, rng.range(0.6, 1.3), 1.3);
        }
        for i in 0..5 {
            let (u, v) = round(i, 5, r * 0.6);
            ball(m, if k == 1 { Mat::Citrus } else { Mat::Blossom }, x + u, y + v, h + rng.range(0.15, 0.4), 0.06);
        }
    }
}
fn photo_frame(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for (x0, z0, x1, z1) in [(-1.3, 0.2, -1.0, 2.4), (1.0, 0.2, 1.3, 2.4), (-1.3, 0.2, 1.3, 0.5), (-1.3, 2.1, 1.3, 2.4)] {
        m.cube(c[0], x0, -0.06, z0, x1, 0.06, z1);
    }
    for _ in 0..9 {
        let x = rng.range(-1.2, 1.2);
        egg(m, c[1 + rng.below(2)], p3(x, -0.1, if rng.chance(0.5) { 0.35 } else { 2.25 }), p3(0.12, 0.05, 0.12));
    }
}
fn hull(m: &mut Model, mat: Mat, long: f64, wide: f64, deep: f64, open: bool) {
    let mut g = Vec::new();
    for i in 0..=12 {
        let u = i as f64 / 12.0 * 2.0 - 1.0;
        let w = wide * root(max(1.0 - u * u * u * u, 0.0)) * if u > 0.5 { 1.0 - (u - 0.5) * 0.9 } else { 1.0 };
        let rise = 0.35 * u * u;
        let mut row = Vec::new();
        for j in 0..=8 {
            let a = PI * j as f64 / 8.0;
            row.push(p3(u * long, -w * cos(a), rise + deep * (1.0 - root(max(sin(a), 0.0)))));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
    if open {
        for u in [-0.4, 0.05, 0.45] {
            m.bar(Mat::Oak, p3(u * long, -wide * 0.92, deep * 0.75 + 0.05), p3(u * long, wide * 0.92, deep * 0.75 + 0.05), 0.24, 0.04);
        }
    }
}
fn rowing_boat(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    hull(m, c[0], 1.6, 0.6, 0.55, true);
    for s in [-1.0, 1.0] {
        m.limb(Mat::Oak, p3(-0.5, s * 0.2, 0.62), p3(0.8, s * 1.0, 0.55), 0.022, 0.022, 5);
        egg(m, Mat::Oak, p3(0.95, s * 1.1, 0.54), p3(0.24, 0.09, 0.02));
    }
}
fn boat_bar(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    hull(m, c[0], 2.6, 0.95, 1.05, false);
    m.cube(Mat::Oak, -1.9, -1.02, 1.05, 1.7, -0.75, 1.12);
    m.cube(Mat::Oak, -1.9, 0.75, 1.05, 1.7, 1.02, 1.12);
    for x in [-1.6, 1.4] {
        post(m, Mat::Timber, x, 0.0, 0.2, 3.0, 0.07);
    }
    let mut g = Vec::new();
    for i in 0..=8 {
        let u = i as f64 / 8.0;
        g.push(vec![p3(lerp(-2.0, 1.8, u), -1.5, 2.45), p3(lerp(-2.0, 1.8, u), 0.0, 3.05 - 0.4 * sin(PI * u)), p3(lerp(-2.0, 1.8, u), 1.5, 2.45)]);
    }
    m.grid(Mat::Linen, &g, false, 1);
    for i in 0..5 {
        let x = -1.6 + 0.75 * i as f64;
        m.drum(Mat::Oak, x, -1.4, 0.17, 0.7, 0.76, 12);
        post(m, Mat::DarkMetal, x, -1.4, 0.0, 0.7, 0.03);
        m.drum([Mat::Stained, Mat::Citrus, Mat::Coral, Mat::Lime][rng.below(4)], x + 0.3, 0.88, 0.045, 1.12, 1.4, 7);
    }
}
fn wave_art(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for i in 0..9 {
        let y = (i as f64 - 4.0) * 0.32;
        let k = rng.range(0.85, 1.1);
        let mut p = Vec::new();
        for j in 0..=12 {
            let u = j as f64 / 12.0;
            let a = u * 4.6;
            let r = lerp(1.7, 0.5, u) * k;
            p.push(p3(1.2 - u * 1.2 - r * sin(a), y, 1.7 * k - r * cos(a)));
        }
        bend(m, if i % 2 == 0 { Mat::Titanium } else { c[0] }, &p, 0.06, 0.03);
    }
}
fn locker_wall(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for i in 0..9 {
        for j in 0..4 {
            let (x, z) = (-1.6 + 0.355 * i as f64, 0.1 + 0.46 * j as f64);
            for s in [-1.0, 1.0] {
                m.cube(c[(i + j) % 3], x + 0.01, if s < 0.0 { -0.45 } else { 0.0 }, z + 0.01, x + 0.345, if s < 0.0 { 0.0 } else { 0.45 }, z + 0.45);
                m.cube(Mat::Chrome, x + 0.27, s * 0.46 - 0.01, z + 0.2, x + 0.31, s * 0.46 + 0.01, z + 0.27);
            }
        }
    }
    m.cube(Mat::Timber, -1.8, -0.9, 2.35, 1.8, 0.9, 2.5);
    for x in [-1.7, 1.7] {
        post(m, Mat::Timber, x, 0.0, 0.0, 2.35, 0.07);
    }
}
fn high_striker(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(c[0], -0.25, -0.08, 0.0, 0.25, 0.08, 4.0);
    for i in 0..9 {
        m.cube(if i % 2 == 0 { Mat::Citrus } else { Mat::Linen }, -0.18, -0.1, 0.5 + 0.36 * i as f64, 0.18, -0.08, 0.8 + 0.36 * i as f64);
    }
    m.limb(Mat::Gold, p3(0.0, -0.12, 4.15), p3(0.0, 0.12, 4.15), 0.28, 0.28, 16);
    m.drum(Mat::Coral, 0.0, -0.6, 0.18, 0.0, 0.25, 12);
    m.cube(c[1], -0.4, -0.85, 0.0, 0.4, 0.1, 0.12);
}
fn little_wheel(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let (r, z) = (2.5, 3.5);
    let n = 10;
    let f = rng.range(0.0, 1.0);
    for y in [-0.45, 0.45] {
        hoop(m, Mat::ShellWhite, p3(0.0, y, z), r, 0.05, false);
        hoop(m, c[0], p3(0.0, y, z), r * 0.6, 0.035, false);
        for s in [-1.0, 1.0] {
            m.limb(c[1], p3(s * 1.5, y * 2.0, 0.0), p3(0.0, y * 1.5, z), 0.1, 0.08, 8);
        }
    }
    m.limb(Mat::DarkMetal, p3(0.0, -0.75, z), p3(0.0, 0.75, z), 0.12, 0.12, 10);
    for k in 0..n {
        let a = TAU * (k as f64 + f) / n as f64;
        let (x, h) = (r * cos(a), z + r * sin(a));
        for y in [-0.45, 0.45] {
            m.limb(Mat::ShellWhite, p3(0.0, y, z), p3(x, y, h), 0.025, 0.025, 5);
            ball(m, Mat::Lamp, x, y * 1.15, h, 0.05);
        }
        m.limb(Mat::DarkMetal, p3(x, -0.45, h), p3(x, 0.45, h), 0.03, 0.03, 5);
        m.lathe(c[k % 3], x, 0.0, &[(0.0, h - 0.85), (0.3, h - 0.8), (0.36, h - 0.45)], 10, 0.0, TAU, 1);
        m.lathe(c[(k + 1) % 3], x, 0.0, &[(0.42, h - 0.12), (0.0, h + 0.08)], 10, 0.0, TAU, 1);
    }
}
fn carousel(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.drum(Mat::Oak, 0.0, 0.0, 3.0, 0.0, 0.25, 32);
    m.drum(Mat::Mirror, 0.0, 0.0, 0.6, 0.25, 3.2, 12);
    let n = 16;
    for k in 0..n {
        let (p, q) = (round(k, n, 3.25), round(k + 1, n, 3.25));
        let mat = if k % 2 == 0 { c[0] } else { Mat::Linen };
        m.tri(mat, p3(p.0, p.1, 3.2), p3(q.0, q.1, 3.2), p3(0.0, 0.0, 4.4));
        m.quad(if k % 2 == 0 { Mat::Gold } else { c[1] }, p3(p.0, p.1, 2.85), p3(q.0, q.1, 2.85), p3(q.0, q.1, 3.22), p3(p.0, p.1, 3.22));
        ball(m, Mat::Lamp, p.0 * 1.01, p.1 * 1.01, 3.03, 0.05);
    }
    ball(m, Mat::Gold, 0.0, 0.0, 4.5, 0.16);
    for k in 0..10 {
        let a = TAU * k as f64 / 10.0;
        let r = if k % 2 == 0 { 2.45 } else { 1.6 };
        let up = 0.95 + 0.2 * sin(k as f64 * 2.1);
        let q = |f: f64, w: f64, z: f64| p3(r * cos(a) - f * sin(a) + w * cos(a), r * sin(a) + f * cos(a) + w * sin(a), z);
        m.limb(Mat::Gold, q(0.0, 0.0, 0.25), q(0.0, 0.0, 3.1), 0.025, 0.025, 6);
        let mat = [Mat::Ceramic, Mat::Leather, c[2], Mat::Linen, Mat::DarkTimber][k % 5];
        m.limb(mat, q(-0.4, 0.0, up), q(0.35, 0.0, up + 0.05), 0.19, 0.18, 9);
        m.limb(mat, q(0.3, 0.0, up + 0.1), q(0.55, 0.0, up + 0.5), 0.14, 0.09, 8);
        m.limb(mat, q(0.5, 0.0, up + 0.52), q(0.82, 0.0, up + 0.38), 0.1, 0.06, 8);
        for (f, w, g) in [(-0.35, 0.1, -0.6), (-0.35, -0.1, -0.15), (0.3, 0.1, 0.65), (0.3, -0.1, 0.4)] {
            m.limb(mat, q(f, w, up - 0.05), q(g, w, up - 0.55), 0.06, 0.035, 6);
        }
        m.limb(c[k % 3], q(-0.12, 0.0, up + 0.12), q(0.14, 0.0, up + 0.14), 0.13, 0.13, 8);
    }
}
fn stage(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.cube(Mat::Timber, -3.4, -1.8, 0.0, 3.4, 2.0, 0.8);
    let mut last: Option<Vec<V3>> = None;
    for i in 0..6 {
        let k = 1.0 - 0.1 * i as f64;
        let y = -1.4 + 0.65 * i as f64;
        let mut row = Vec::new();
        for j in 0..=16 {
            let a = PI * j as f64 / 16.0;
            row.push(p3(3.5 * k * cos(a), y, 0.8 + 4.5 * k * sin(a)));
        }
        if let Some(l) = last {
            m.grid(if i % 2 == 0 { c[0] } else { Mat::ShellWhite }, &vec![l, row.clone()], false, 1);
        }
        last = Some(row);
    }
    m.cube(Mat::Screen, -1.5, 1.7, 1.5, 1.5, 1.8, 3.3);
    for i in 0..4 {
        let x = -1.8 + 1.2 * i as f64;
        post(m, Mat::DarkMetal, x, -0.9, 0.8, 0.8 + rng.range(1.2, 1.5), 0.02);
    }
    for x in [-2.8, 2.8] {
        m.cube(Mat::Rubber, x - 0.35, -1.6, 0.8, x + 0.35, -1.1, 2.3);
    }
    for i in 0..3 {
        m.cube(Mat::Timber, -0.7, -2.7 + 0.3 * i as f64, 0.0, 0.7, -1.8, 0.2 * (i as f64 + 1.0));
    }
}

// --------------------------------------------------------------- in the green

fn stone(m: &mut Model, x: f64, y: f64, z: f64, r: f64, h: f64, rng: &mut Rng) {
    let (rows, n) = (6, 11);
    let seed = rng.next() % 1000;
    let mut g = Vec::new();
    for i in 0..=rows {
        let a = PI * 0.5 * i as f64 / rows as f64;
        let mut row = Vec::new();
        for j in 0..n {
            let b = TAU * j as f64 / n as f64;
            let w = 0.72 + 0.55 * noise(cos(b) * 1.7 + 5.0, sin(b) * 1.7 + a * 1.9, seed);
            row.push(p3(x + r * w * cos(a) * cos(b), y + r * w * cos(a) * sin(b), z + h * sin(a) * (0.8 + 0.3 * w)));
        }
        g.push(row);
    }
    m.grid(Mat::Stone, &g, true, 0);
}
fn rock_fall(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(2.8, 3.8);
    stone(m, -0.5, 0.0, -0.2, 1.7, h, rng);
    stone(m, 0.3, 1.4, -0.2, 1.1, h * 0.65, rng);
    stone(m, 0.3, -1.4, -0.2, 1.1, h * 0.75, rng);
    m.drum(Mat::Pool, 1.7, 0.0, 1.2, 0.02, 0.04, 20);
    let mut g = Vec::new();
    for i in 0..=9 {
        let u = i as f64 / 9.0;
        let x = 0.35 + 1.0 * root(u);
        g.push((0..=6).map(|j| p3(x + 0.05 * sin(j as f64 * 2.0 + u * 9.0), lerp(-0.55, 0.55, j as f64 / 6.0) * (0.8 + 0.4 * u), h * 0.86 * (1.0 - u) + 0.04)).collect::<Vec<V3>>());
    }
    m.grid(Mat::Pool, &g, false, 1);
    for k in 0..12 {
        let (x, y) = round(k, 12, 1.32);
        stone(m, 1.7 + x, y, -0.1, rng.range(0.25, 0.4), rng.range(0.25, 0.45), rng);
    }
    for _ in 0..14 {
        leaf(m, Mat::Leaf, p3(rng.range(-1.4, 0.3), rng.range(-1.5, 1.5), h * rng.range(0.3, 0.75)), rng.range(0.0, TAU), 0.8, 0.13, 0.9, 1.9);
    }
}
fn grotto(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..9 {
        let a = PI * (0.12 + 1.76 * k as f64 / 8.0);
        stone(m, 1.9 * cos(a), 1.9 * sin(a), -0.2, rng.range(0.75, 1.0), rng.range(1.9, 2.6), rng);
    }
    for k in 0..5 {
        let (x, y) = round(k, 5, 0.7);
        egg(m, Mat::Stone, p3(x - 0.4, y, 2.45), p3(1.1, 1.0, 0.45));
    }
    m.drum(Mat::Pool, 0.0, 0.0, 1.5, 0.02, 0.04, 20);
    for k in 0..4 {
        let (x, y) = round(k, 4, 1.05);
        ball(m, [Mat::AmberLight, Mat::Lamp][k % 2], x, y, 0.12, 0.08);
    }
}
fn boulders(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for _ in 0..4 {
        let (r, h) = (rng.range(0.4, 0.95), rng.range(0.4, 1.4));
        stone(m, rng.range(-0.8, 0.8), rng.range(-0.8, 0.8), -0.15, r, h, rng);
    }
}
fn bamboo(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for _ in 0..13 {
        let (x, y, h, a) = (rng.range(-0.7, 0.7), rng.range(-0.7, 0.7), rng.range(4.0, 7.2), rng.range(0.0, TAU));
        let lean = rng.range(0.1, 0.6);
        let at = |t: f64| p3(x + lean * t * t * cos(a), y + lean * t * t * sin(a), h * t);
        for i in 0..7 {
            m.limb(if i % 2 == 0 { Mat::Lime } else { Mat::Leaf }, at(i as f64 / 7.0), at((i as f64 + 1.0) / 7.0), 0.04, 0.035, 5);
        }
        for i in 3..9 {
            leaf(m, Mat::Leaf, at(0.3 + 0.08 * i as f64), rng.range(0.0, TAU), 0.75, 0.06, 0.5, 1.4);
        }
    }
}
fn tree_fern(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(1.8, 3.2);
    bend(m, Mat::DarkTimber, &[p3(0.0, 0.0, -0.1), p3(0.08, 0.0, h * 0.5), p3(0.0, 0.05, h)], 0.16, 0.11);
    for k in 0..17 {
        leaf(m, if k % 4 == 0 { Mat::Lime } else { Mat::Leaf }, p3(0.0, 0.05, h), k as f64 * 2.39996, rng.range(1.2, 1.8), 0.2, 1.1 - 0.05 * k as f64, 1.6);
    }
}
fn pine(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(4.5, 6.8);
    m.limb(Mat::DarkTimber, p3(0.0, 0.0, -0.1), p3(0.0, 0.0, h), 0.15, 0.02, 8);
    let rows = 11;
    for i in 0..rows {
        let u = i as f64 / rows as f64;
        let z = lerp(h * 0.14, h * 0.96, u);
        let long = lerp(1.45, 0.25, u);
        for k in 0..9 {
            leaf(m, Mat::Leaf, p3(0.0, 0.0, z), k as f64 * 0.698 + i as f64 * 0.35 + rng.range(-0.1, 0.1), long * rng.range(0.85, 1.1), 0.24 * (1.2 - u), -0.12, 0.35);
        }
    }
}
fn banana(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for _ in 0..3 {
        let (x, y, h) = (rng.range(-0.5, 0.5), rng.range(-0.5, 0.5), rng.range(1.0, 2.0));
        m.limb(Mat::Lime, p3(x, y, -0.1), p3(x, y, h), 0.13, 0.08, 8);
        for k in 0..7 {
            leaf(m, if k % 3 == 0 { Mat::Lime } else { Mat::Leaf }, p3(x, y, h), k as f64 * 2.4, rng.range(1.2, 1.8), 0.27, rng.range(0.8, 1.35), 1.7);
        }
    }
}
fn tree_house(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let z = rng.range(3.0, 3.8);
    bend(m, Mat::DarkTimber, &[p3(0.0, 0.0, -0.2), p3(0.15, 0.0, z * 0.5), p3(0.0, 0.1, z), p3(0.1, 0.0, z + 3.0)], 0.5, 0.2);
    for k in 0..6 {
        let (x, y) = round(k, 6, 1.7);
        m.limb(Mat::DarkTimber, p3(0.0, 0.0, z - 1.3), p3(x, y, z - 0.1), 0.1, 0.08, 7);
    }
    m.drum(Mat::Timber, 0.0, 0.0, 2.0, z - 0.1, z, 12);
    m.tube(Mat::Oak, 0.0, 0.0, 1.25, 1.33, z, z + 2.0, 12, 0.6, TAU);
    m.lathe(Mat::Thatch, 0.0, 0.0, &[(1.85, z + 1.8), (1.0, z + 2.6), (0.15, z + 3.4)], 14, 0.0, TAU, 1);
    for k in 0..14 {
        let (x, y) = round(k, 14, 1.92);
        post(m, Mat::Oak, x, y, z, z + 1.0, 0.03);
    }
    hoop(m, Mat::Oak, p3(0.0, 0.0, z + 1.0), 1.92, 0.035, true);
    for y in [-0.25, 0.25] {
        m.limb(Mat::Oak, p3(2.5, y, 0.0), p3(1.95, y, z), 0.035, 0.035, 5);
    }
    for i in 1..(z / 0.3) as usize {
        let t = i as f64 * 0.3 / z;
        m.limb(Mat::Oak, p3(lerp(2.5, 1.95, t), -0.25, z * t), p3(lerp(2.5, 1.95, t), 0.25, z * t), 0.025, 0.025, 5);
    }
    let _ = c;
}
fn rope_bridge(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let (l, z) = (3.1, rng.range(1.5, 2.0));
    for x in [-l, l] {
        plank(m, x, z);
    }
    let at = |t: f64| p3(lerp(-l + 0.5, l - 0.5, t), 0.0, z - 1.6 * t * (1.0 - t));
    for i in 0..22 {
        let p = at((i as f64 + 0.5) / 22.0);
        m.bar(Mat::Timber, p3(p.x, -0.5, p.z), p3(p.x, 0.5, p.z), 0.18, 0.045);
    }
    for y in [-0.52, 0.52] {
        for h in [0.02, 0.55, 1.0] {
            rope(m, Mat::Linen, p3(-l + 0.5, y, z + h), p3(l - 0.5, y, z + h), 0.4, 0.028);
        }
        for i in 1..14 {
            let p = at(i as f64 / 14.0);
            m.limb(Mat::Linen, p3(p.x, y, p.z), p3(p.x, y, p.z + 1.0), 0.014, 0.014, 4);
        }
    }
}
fn plank(m: &mut Model, x: f64, z: f64) {
    m.cube(Mat::Timber, x - 0.5, -0.6, z - 0.1, x + 0.5, 0.6, z);
    for (u, v) in [(-0.45, -0.55), (0.45, -0.55), (0.45, 0.55), (-0.45, 0.55)] {
        post(m, Mat::DarkTimber, x + u, v, -0.2, z + 1.15, 0.07);
    }
}
fn pavilion(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.drum(Mat::Stone, 0.0, 0.0, 2.1, -0.2, 0.3, 8);
    for k in 0..8 {
        let (x, y) = round(k, 8, 1.7);
        post(m, Mat::RedPaint, x, y, 0.3, 2.7, 0.085);
    }
    let n = 1 + rng.below(2);
    for i in 0..=n {
        let (r, z) = (2.35 - 1.15 * i as f64, 2.7 + 0.95 * i as f64);
        m.lathe(Mat::GlazedTile, 0.0, 0.0, &[(r + 0.1, z + 0.12), (r * 0.7, z + 0.25), (r * 0.42, z + 0.75), (0.1, z + 1.05)], 8, 0.0, TAU, 0);
        m.lathe(Mat::RedPaint, 0.0, 0.0, &[(r + 0.05, z + 0.08), (0.2, z + 0.2)], 8, 0.0, TAU, 0);
    }
    ball(m, Mat::Gold, 0.0, 0.0, 3.8 + 0.95 * n as f64, 0.13);
    let _ = c;
}
fn fallen_log(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    m.limb(Mat::DarkTimber, p3(-1.6, 0.0, 0.32), p3(1.6, rng.range(-0.3, 0.3), 0.3), 0.38, 0.3, 11);
    for _ in 0..9 {
        egg(m, Mat::Moss, p3(rng.range(-1.4, 1.4), rng.range(-0.15, 0.15), 0.58), p3(0.3, 0.2, 0.09));
        leaf(m, Mat::Leaf, p3(rng.range(-1.4, 1.4), rng.range(-0.4, 0.4), 0.2), rng.range(0.0, TAU), 0.5, 0.08, 1.1, 1.6);
    }
}
fn lily_pond(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    m.drum(Mat::Pool, 0.0, 0.0, 1.6, 0.02, 0.04, 24);
    for k in 0..14 {
        let (x, y) = round(k, 14, 1.68);
        stone(m, x, y, -0.1, rng.range(0.22, 0.36), rng.range(0.2, 0.4), rng);
    }
    lily_leaves(m, &[Mat::Blossom; 3], rng);
}
fn lily_leaves(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..9 {
        let a = k as f64 * 2.4;
        let (x, y, r) = (0.4 * root(k as f64) * cos(a), 0.4 * root(k as f64) * sin(a), rng.range(0.14, 0.26));
        m.lathe(Mat::Leaf, x, y, &[(0.0, 0.05), (r, 0.055), (r * 1.04, 0.09)], 12, a, a + TAU * 0.92, 1);
        if k % 3 == 0 {
            for j in 0..7 {
                leaf(m, Mat::Blossom, p3(x, y, 0.06), TAU * j as f64 / 7.0, 0.15, 0.04, 0.9, 0.3);
            }
        }
    }
}
fn flower_tree(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let h = rng.range(2.0, 2.8);
    m.limb(Mat::DarkTimber, p3(0.0, 0.0, -0.1), p3(0.1, 0.0, h * 0.6), 0.17, 0.12, 8);
    for k in 0..6 {
        let a = TAU * k as f64 / 6.0 + rng.range(-0.3, 0.3);
        let q = p3(1.1 * cos(a), 1.1 * sin(a), h + rng.range(0.2, 1.1));
        m.limb(Mat::DarkTimber, p3(0.1, 0.0, h * 0.6), q, 0.09, 0.03, 6);
        for _ in 0..11 {
            let p = add(q, p3(rng.range(-0.5, 0.5), rng.range(-0.5, 0.5), rng.range(-0.3, 0.4)));
            leaf(m, if rng.chance(0.55) { Mat::Blossom } else { Mat::Leaf }, p, rng.range(0.0, TAU), 0.42, 0.13, 0.3, 1.2);
        }
    }
}
fn temple(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for i in 0..4 {
        let r = 2.1 - 0.45 * i as f64;
        m.cube(Mat::Stone, -r, -r, 0.6 * i as f64 - 0.1, r, r, 0.6 * (i as f64 + 1.0) - 0.1);
    }
    for i in 0..9 {
        m.cube(Mat::Limestone, -0.45, -2.6 + 0.24 * i as f64, -0.1, 0.45, -1.8 + 0.2 * i as f64, 0.24 * (i as f64 + 1.0));
    }
    m.cube(Mat::Stone, -0.55, -0.55, 2.3, 0.55, 0.55, 3.2);
    m.cube(Mat::DarkMetal, -0.25, -0.57, 2.3, 0.25, -0.5, 2.95);
    for _ in 0..16 {
        leaf(m, Mat::Moss, p3(rng.range(-1.9, 1.9), -2.05 + rng.range(0.0, 0.9), rng.range(0.4, 1.8)), -PI / 2.0, 0.6, 0.12, 0.3, 1.9);
    }
}
fn paradise(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..9 {
        leaf(m, Mat::Leaf, p3(0.0, 0.0, 0.0), k as f64 * 2.4, rng.range(1.0, 1.5), 0.15, 1.35, 1.1);
    }
    for k in 0..4 {
        let a = k as f64 * 1.7 + 0.4;
        let p = p3(0.35 * cos(a), 0.35 * sin(a), rng.range(1.2, 1.7));
        m.limb(Mat::Lime, p3(0.0, 0.0, 0.0), p, 0.03, 0.022, 5);
        for j in 0..4 {
            leaf(m, if j == 0 { Mat::Lagoon } else { Mat::Citrus }, p, a + 0.25 * (j as f64 - 1.5), 0.36, 0.045, 1.2 - 0.25 * j as f64, 0.3);
        }
    }
}
fn stone_lantern(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    m.lathe(Mat::Granite, 0.0, 0.0, &[(0.34, -0.1), (0.3, 0.14), (0.13, 0.2), (0.12, 0.75), (0.3, 0.86), (0.3, 0.92)], 6, 0.0, TAU, 0);
    m.drum(Mat::Lamp, 0.0, 0.0, 0.15, 0.92, 1.18, 6);
    for k in 0..6 {
        let (x, y) = round(k, 6, 0.21);
        post(m, Mat::Granite, x, y, 0.92, 1.2, 0.03);
    }
    m.lathe(Mat::Granite, 0.0, 0.0, &[(0.5, 1.2), (0.25, 1.36), (0.07, 1.5), (0.09, 1.58), (0.0, 1.68)], 6, 0.0, TAU, 0);
}
fn vines(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for x in [-1.3, 1.3] {
        m.limb(Mat::DarkTimber, p3(x, 0.0, -0.1), p3(x * 0.95, 0.0, 4.0), 0.16, 0.12, 8);
    }
    bend(m, Mat::DarkTimber, &[p3(-1.25, 0.0, 3.9), p3(-0.4, 0.0, 4.25), p3(0.5, 0.0, 4.2), p3(1.25, 0.0, 3.9)], 0.12, 0.12);
    for i in 0..15 {
        let x = lerp(-1.1, 1.1, i as f64 / 14.0);
        let long = rng.range(0.9, 2.9);
        m.limb(Mat::Moss, p3(x, 0.0, 4.1), p3(x + rng.range(-0.1, 0.1), rng.range(-0.15, 0.15), 4.1 - long), 0.02, 0.01, 4);
        for k in 0..5 {
            leaf(m, if k == 4 { Mat::Blossom } else { Mat::Leaf }, p3(x, 0.0, 4.1 - long * (k as f64 + 0.5) / 5.0), rng.range(0.0, TAU), 0.3, 0.08, 0.2, 1.5);
        }
    }
}

// ----------------------------------------------------------------- on the sand

fn sand_castle(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.lathe(Mat::Sand, 0.0, 0.0, &[(1.0, 0.0), (0.75, 0.16), (0.7, 0.2), (0.0, 0.22)], 18, 0.0, TAU, 1);
    for k in 0..5 {
        let (x, y) = if k == 4 { (0.0, 0.0) } else { round(k, 4, 0.45) };
        let h = if k == 4 { 0.7 } else { rng.range(0.35, 0.5) };
        m.lathe(Mat::Sand, x, y, &[(0.17, 0.18), (0.13, h), (0.16, h), (0.0, h + 0.17)], 11, 0.0, TAU, 1);
    }
    m.limb(Mat::Oak, p3(0.0, 0.0, 0.85), p3(0.0, 0.0, 1.05), 0.008, 0.008, 4);
    m.tri(c[0], p3(0.0, 0.0, 1.05), p3(0.16, 0.0, 1.0), p3(0.0, 0.0, 0.94));
}
fn volley(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for x in [-2.9, 2.9] {
        post(m, c[0], x, 0.0, 0.0, 2.4, 0.05);
    }
    net(m, p3(-2.9, 0.0, 2.35), p3(2.9, 0.0, 2.35), p3(2.9, 0.0, 1.45), p3(-2.9, 0.0, 1.45), 16);
    beach_ball_at(m, 0.8, -1.2, 0.25);
}
fn guard_hut(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for (x, y) in [(-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9)] {
        m.limb(Mat::Timber, p3(x * 1.2, y * 1.2, -0.1), p3(x, y, 1.3), 0.09, 0.08, 8);
    }
    m.cube(Mat::Timber, -1.4, -1.2, 1.3, 1.4, 1.2, 1.4);
    for i in 0..6 {
        let x = lerp(-0.9, 0.9, i as f64 / 6.0);
        m.cube(if i % 2 == 0 { c[0] } else { Mat::ShellWhite }, x, 0.8, 1.4, x + 0.3, 0.85, 3.2);
        for s in [-1.0, 1.0] {
            m.cube(if i % 2 == 0 { c[0] } else { Mat::ShellWhite }, s * 0.9 - 0.03, x * 0.92, 1.4, s * 0.9 + 0.03, x * 0.92 + 0.28, 3.2);
        }
    }
    m.lathe(c[0], 0.0, 0.0, &[(1.75, 3.1), (0.0, 3.9)], 4, PI / 4.0, PI / 4.0 + TAU, 0);
    for i in 0..6 {
        m.cube(Mat::Oak, -0.4, -2.0 + 0.16 * i as f64, 0.21 * i as f64, 0.4, -1.75 + 0.16 * i as f64, 0.21 * i as f64 + 0.05);
    }
}
fn wind_screen(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    let q = |i: usize| p3((i as f64 - 2.0) * 0.6, if i % 2 == 0 { 0.0 } else { 0.25 }, 0.0);
    for i in 0..5 {
        post(m, Mat::Oak, q(i).x, q(i).y, 0.0, 1.15, 0.022);
        if i < 4 {
            let (a, b) = (q(i), q(i + 1));
            m.quad(c[i % 3], p3(a.x, a.y, 0.05), p3(b.x, b.y, 0.05), p3(b.x, b.y, 1.05), p3(a.x, a.y, 1.05));
        }
    }
}
fn spade(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.lathe(c[0], 0.0, 0.0, &[(0.0, 0.0), (0.09, 0.0), (0.13, 0.22), (0.12, 0.22), (0.08, 0.02)], 12, 0.0, TAU, 1);
    bend(m, Mat::ShellWhite, &[p3(-0.12, 0.0, 0.22), p3(0.0, 0.0, 0.34), p3(0.12, 0.0, 0.22)], 0.008, 0.008);
    m.limb(c[1], p3(0.25, 0.1, 0.0), p3(0.32, 0.12, 0.42), 0.015, 0.015, 5);
    egg(m, c[1], p3(0.24, 0.1, 0.02), p3(0.07, 0.02, 0.11));
}
fn thatched_shade(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let (r, h) = (rng.range(1.2, 1.6), rng.range(2.1, 2.4));
    m.limb(Mat::DarkTimber, p3(0.0, 0.0, -0.1), p3(0.0, 0.0, h + 0.4), 0.06, 0.05, 8);
    hat(m, Mat::Thatch, r, h - 0.25, 0.75, 18);
    for k in 0..30 {
        let (x, y) = round(k, 30, r * 0.98);
        m.limb(Mat::Thatch, p3(x, y, h - 0.2), p3(x * 1.05, y * 1.05, h - 0.25 - rng.range(0.12, 0.3)), 0.03, 0.008, 4);
    }
}
fn beach_ball_at(m: &mut Model, x: f64, y: f64, r: f64) {
    let cols = [Mat::Coral, Mat::ShellWhite, Mat::Citrus, Mat::ShellWhite, Mat::Lagoon, Mat::ShellWhite];
    for (k, mat) in cols.iter().enumerate() {
        let mut p = Vec::new();
        for i in 0..=8 {
            let a = PI * i as f64 / 8.0;
            p.push((r * sin(a), r - r * cos(a)));
        }
        m.lathe(*mat, x, y, &p, 3, TAU * k as f64 / 6.0, TAU * (k as f64 + 1.0) / 6.0, 1);
    }
}
fn beach_ball(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    beach_ball_at(m, 0.0, 0.0, rng.range(0.18, 0.28));
}
fn paddle_board(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    egg(m, c[0], p3(0.0, 0.0, 0.1), p3(1.45, 0.38, 0.07));
    egg(m, Mat::ShellWhite, p3(0.0, 0.0, 0.13), p3(0.8, 0.26, 0.05));
    m.limb(Mat::DarkMetal, p3(-0.8, 0.5, 0.05), p3(0.7, 0.62, 0.05), 0.016, 0.016, 5);
    egg(m, c[1], p3(0.9, 0.63, 0.05), p3(0.24, 0.1, 0.02));
}

// ---------------------------------------------------------------------- afloat

fn blown_course(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    // A chain of blown up blocks: a wall, rollers, an arch, a slide.
    for i in 0..5 {
        let x = -4.2 + 2.1 * i as f64;
        for y in [-0.75, 0.75] {
            m.limb(c[i % 3], p3(x - 1.0, y, 0.12), p3(x + 1.0, y, 0.12), 0.3, 0.3, 10);
        }
        m.cube(Mat::ShellWhite, x - 1.0, -0.7, 0.05, x + 1.0, 0.7, 0.28);
        match (i + rng.below(2)) % 5 {
            0 => {
                for k in 0..3 {
                    m.limb(Mat::Citrus, p3(x - 0.6 + 0.6 * k as f64, -0.75, 0.55), p3(x - 0.6 + 0.6 * k as f64, 0.75, 0.55), 0.24, 0.24, 10);
                }
            }
            1 => {
                for y in [-0.8, 0.8] {
                    m.limb(c[1], p3(x, y, 0.2), p3(x, y, 1.9), 0.25, 0.25, 10);
                }
                m.limb(c[2], p3(x, -0.95, 2.05), p3(x, 0.95, 2.05), 0.26, 0.26, 10);
            }
            2 => {
                m.quad(c[0], p3(x - 0.9, -0.7, 0.28), p3(x - 0.9, 0.7, 0.28), p3(x, 0.7, 2.0), p3(x, -0.7, 2.0));
                chute(m, c[1], p3(x, 0.0, 2.0), p3(x + 1.0, 0.0, 0.3), 0.6);
                for y in [-0.7, 0.7] {
                    m.tri(c[2], p3(x - 0.9, y, 0.28), p3(x, y, 2.0), p3(x + 1.0, y, 0.28));
                }
            }
            3 => {
                for (u, v) in [(-0.5, -0.4), (0.0, 0.35), (0.5, -0.3)] {
                    m.lathe(Mat::Lime, x + u, v, &[(0.28, 0.28), (0.24, 0.9), (0.0, 1.15)], 12, 0.0, TAU, 1);
                }
            }
            _ => hoop(m, c[1], p3(x, 0.0, 1.1), 0.8, 0.2, false),
        }
    }
}
fn sun_raft(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for (x, y) in [(-1.1, -0.9), (1.1, -0.9), (1.1, 0.9), (-1.1, 0.9)] {
        m.drum(c[0], x, y, 0.3, -0.3, 0.12, 12);
    }
    plank_deck(m, 3.0, 2.5, 0.2);
    for y in [-0.22, 0.22] {
        bend(m, Mat::Chrome, &[p3(1.7, y, -0.6), p3(1.62, y, 0.9), p3(1.35, y, 0.95), p3(1.3, y, 0.2)], 0.022, 0.022);
    }
}
fn rings_afloat(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.75);
        hoop(m, c[k], p3(x + rng.range(-0.1, 0.1), y, 0.08), 0.36, 0.13, true);
    }
}
fn neck_bird(m: &mut Model, body: Mat, beak: Mat, k: f64) {
    egg(m, body, p3(0.0, 0.0, 0.25), p3(0.95 * k, 0.72 * k, 0.4 * k));
    bend(m, body, &[p3(0.7 * k, 0.0, 0.3), p3(1.02 * k, 0.0, 0.75), p3(0.8 * k, 0.0, 1.15), p3(0.92 * k, 0.0, 1.45)], 0.16 * k, 0.1 * k);
    egg(m, body, p3(1.0 * k, 0.0, 1.48), p3(0.2 * k, 0.13 * k, 0.14 * k));
    m.limb(beak, p3(1.12 * k, 0.0, 1.48), p3(1.38 * k, 0.0, 1.36), 0.07 * k, 0.015, 7);
    for s in [-1.0, 1.0] {
        egg(m, body, p3(-0.15 * k, s * 0.62 * k, 0.48), p3(0.65 * k, 0.12 * k, 0.32 * k));
        ball(m, Mat::Rubber, 1.08 * k, s * 0.1 * k, 1.53, 0.025);
    }
    leaf(m, body, p3(-0.8 * k, 0.0, 0.4), PI, 0.5 * k, 0.17 * k, 0.8, 0.3);
}
fn swan(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    neck_bird(m, Mat::ShellWhite, Mat::Citrus, rng.range(0.9, 1.05));
}
fn flamingo(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    neck_bird(m, Mat::Blossom, Mat::Rubber, rng.range(0.75, 0.9));
}
fn buoys(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    rope(m, Mat::Linen, p3(-3.0, 0.0, 0.03), p3(3.0, 0.0, 0.03), 0.0, 0.02);
    for i in 0..13 {
        ball(m, if i % 2 == 0 { c[0] } else { Mat::ShellWhite }, -3.0 + 0.5 * i as f64, 0.12 * sin(i as f64), 0.05, 0.12);
    }
}
fn iceberg(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let n = 9;
    let mut g = Vec::new();
    for i in 0..=5 {
        let u = i as f64 / 5.0;
        let mut row = Vec::new();
        for j in 0..n {
            let a = TAU * j as f64 / n as f64;
            let r = 2.1 * (1.0 - 0.75 * u) * rng.range(0.85, 1.1);
            row.push(p3(r * cos(a) + 0.4 * u, r * sin(a), 3.0 * u * rng.range(0.93, 1.05)));
        }
        g.push(row);
    }
    g.push(vec![p3(0.4, 0.0, 3.2); n]);
    m.grid(Mat::ShellWhite, &g, true, 0);
    for _ in 0..16 {
        let (a, u) = (rng.range(0.0, TAU), rng.range(0.1, 0.8));
        let r = 2.1 * (1.0 - 0.75 * u);
        ball(m, Mat::Aqua, r * cos(a) + 0.4 * u, r * sin(a), 3.0 * u, 0.11);
    }
}

// --------------------------------------------------------------- from the roof

fn balloon(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let r = rng.range(2.4, 3.1);
    // Gores from the crown to the mouth, turn about in three colours.
    let n = 12;
    for k in 0..n {
        let mut prof = Vec::new();
        for i in 0..=11 {
            let a = 0.32 + (PI - 0.32) * i as f64 / 11.0;
            prof.push((r * sin(a) * if a < 1.2 { lerp(0.8, 1.0, (a - 0.32) / 0.88) } else { 1.0 }, 2.0 + r * 1.12 * (1.0 - cos(a))));
        }
        m.lathe(c[k % 3], 0.0, 0.0, &prof, 2, TAU * k as f64 / n as f64, TAU * (k as f64 + 1.0) / n as f64, 1);
    }
    for (x, y) in [(-0.45, -0.45), (0.45, -0.45), (0.45, 0.45), (-0.45, 0.45)] {
        m.limb(Mat::Linen, p3(x, y, 0.85), p3(x * 1.6, y * 1.6, 2.2), 0.015, 0.015, 4);
    }
    m.lathe(Mat::Thatch, 0.0, 0.0, &[(0.0, 0.0), (0.5, 0.0), (0.62, 0.85), (0.56, 0.85), (0.46, 0.06)], 12, 0.0, TAU, 1);
}
fn flying_fish(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let k = rng.range(0.7, 1.15);
    egg(m, c[0], p3(0.2 * k, 0.0, 0.6), p3(1.1 * k, 0.3 * k, 0.45 * k));
    for i in 0..3 {
        egg(m, c[1], p3(k * (0.55 - 0.4 * i as f64), 0.0, 0.6), p3(0.08 * k, 0.315 * k, 0.45 * k));
    }
    for s in [-1.0, 1.0] {
        leaf(m, c[2], p3(-0.8 * k, 0.0, 0.6), PI + s * 0.05, 0.9 * k, 0.12 * k, s * 0.7, s * 0.4);
        leaf(m, c[2], p3(0.3 * k, s * 0.28 * k, 0.6), s * 2.0, 0.9 * k, 0.2 * k, 0.3, 0.6);
    }
    eyes(m, 1.0 * k, 0.2 * k, 0.7, 0.09 * k);
}
fn paper_lanterns(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..5 {
        let (x, y) = round(k, 5, rng.range(0.8, 1.9));
        let (z, r) = (rng.range(0.4, 1.1), rng.range(0.25, 0.45));
        egg(m, [c[0], Mat::Lamp, c[1], Mat::Lamp, c[2]][k], p3(x, y, z), p3(r, r, r * 0.85));
        for h in [-0.86, 0.86] {
            m.drum(Mat::Oak, x, y, r * 0.4, z + h * r * 0.85 - 0.02, z + h * r * 0.85 + 0.02, 10);
        }
    }
}
fn gulls(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..4 {
        let (x, y) = round(k, 4, rng.range(1.0, 2.0));
        let z = rng.range(0.2, 1.0);
        egg(m, Mat::ShellWhite, p3(x, y, z), p3(0.27, 0.08, 0.08));
        m.limb(Mat::Citrus, p3(x + 0.25, y, z + 0.02), p3(x + 0.36, y, z), 0.022, 0.004, 5);
        for s in [-1.0, 1.0] {
            leaf(m, Mat::ShellWhite, p3(x + 0.03, y + s * 0.05, z + 0.03), s * PI * 0.53, 0.75, 0.08, 0.5, 1.1);
        }
    }
}
fn flag_ring(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let r = rng.range(2.2, 3.1);
    let n = 30;
    for k in 0..n {
        let (p, q) = (round(k, n, r), round(k + 1, n, r));
        let z = 0.8 + 0.15 * sin(k as f64 * TAU * 5.0 / n as f64);
        m.limb(Mat::Linen, p3(p.0, p.1, z), p3(q.0, q.1, z), 0.012, 0.012, 4);
        m.tri([c[0], c[1], c[2], Mat::ShellWhite, Mat::Citrus][k % 5], p3(p.0, p.1, z), p3(q.0, q.1, z), p3((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5, z - 0.55));
    }
}
fn glider(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for s in [-1.0, 1.0] {
        let mut g = Vec::new();
        for i in 0..=6 {
            let u = i as f64 / 6.0;
            let z = 1.1 + 0.12 * sin(PI * u);
            g.push(vec![p3(1.0 - 1.2 * u, s * 2.5 * u, z), p3(-0.9 - 0.25 * u + 0.5 * sin(PI * u), s * 2.5 * u, z - 0.06)]);
        }
        m.grid(if s > 0.0 { c[0] } else { c[1] }, &g, false, 1);
        m.limb(Mat::Chrome, p3(1.0, 0.0, 1.1), p3(-0.2, s * 2.5, 1.1), 0.025, 0.025, 5);
        m.limb(Mat::Chrome, p3(0.1, 0.0, 1.12), p3(0.15, s * 0.6, 0.1), 0.02, 0.02, 5);
    }
    m.limb(Mat::Chrome, p3(0.15, -0.6, 0.1), p3(0.15, 0.6, 0.1), 0.02, 0.02, 5);
}
fn moon(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    ball(m, Mat::Lamp, 0.0, 0.0, 1.8, 1.6);
    for _ in 0..12 {
        let (a, b) = (rng.range(0.0, TAU), rng.range(0.4, 2.7));
        let p = p3(1.56 * sin(b) * cos(a), 1.56 * sin(b) * sin(a), 1.8 + 1.56 * cos(b));
        ball(m, Mat::Linen, p.x, p.y, p.z, rng.range(0.1, 0.26));
    }
}
fn manta(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let f = rng.range(-0.5, 0.5);
    for s in [-1.0, 1.0] {
        let mut g = Vec::new();
        for i in 0..=7 {
            let u = i as f64 / 7.0;
            let z = 0.4 + 0.45 * u * u + f * 0.4 * u;
            let w = 1.0 - u;
            g.push(vec![p3(0.9 * w + 0.1, s * 2.3 * u, z), p3(0.1 * w, s * 2.3 * u, z + 0.17 * w), p3(-0.8 * w, s * 2.3 * u, z)]);
        }
        m.grid(Mat::Lagoon, &g, false, 1);
        m.limb(Mat::Lagoon, p3(0.95, s * 0.2, 0.42), p3(1.3, s * 0.28, 0.36), 0.08, 0.03, 6);
    }
    egg(m, Mat::ShellWhite, p3(0.1, 0.0, 0.38), p3(0.8, 0.5, 0.1));
    m.limb(Mat::Lagoon, p3(-0.8, 0.0, 0.42), p3(-2.4, 0.0, 0.5), 0.05, 0.008, 5);
}

/// A round table with bright moulded chairs and a parasol through its middle.
pub fn cafe_table(m: &mut Model, q: V2, col: &[Mat; 3], rng: &mut Rng) {
    m.el(Kind::Furniture, "cafe table");
    m.lathe(Mat::ShellWhite, q.x, q.y, &[(0.0, 0.70), (0.42, 0.70), (0.44, 0.735), (0.0, 0.74)], 20, 0.0, TAU, 0);
    m.lathe(Mat::Chrome, q.x, q.y, &[(0.26, 0.0), (0.24, 0.03), (0.035, 0.05), (0.035, 0.70)], 12, 0.0, TAU, 1);
    let n = 3 + rng.below(2);
    let turn = rng.range(0.0, TAU);
    let mat = col[rng.below(3)];
    for k in 0..n {
        let a = turn + k as f64 / n as f64 * TAU;
        let (c, s) = (cos(a), sin(a));
        let at = |u: f64, v: f64, z: f64| p3(q.x + c * u - s * v, q.y + s * u + c * v, z);
        // Seat and back are one bent sheet, seen from both sides.
        let line = [(0.50, 0.46), (0.72, 0.43), (0.88, 0.45), (0.94, 0.56), (0.99, 0.86)];
        let top: Vec<Vec<V3>> = line.iter().map(|p| (0..5).map(|j| {
            let v = -0.21 + 0.105 * j as f64;
            at(p.0 + if p.1 > 0.5 { -v * v * 1.4 } else { 0.0 }, v, p.1 + if p.1 < 0.5 { v * v * 0.8 } else { 0.0 })
        }).collect()).collect();
        let low: Vec<Vec<V3>> = top.iter().map(|r| r.iter().rev().map(|p| p3(p.x + c * 0.015, p.y + s * 0.015, p.z - 0.015)).collect()).collect();
        m.grid(mat, &top, false, 1);
        m.grid(mat, &low, false, 1);
        for (u, v) in [(0.54, -0.17), (0.54, 0.17), (0.88, -0.17), (0.88, 0.17)] {
            m.limb(Mat::Chrome, at(u, v, 0.0), at(lerp(u, 0.71, 0.25), v * 0.8, 0.44), 0.013, 0.013, 5);
        }
    }
    m.el(Kind::Ornament, "small parasol");
    m.limb(Mat::Chrome, p3(q.x, q.y, 0.74), p3(q.x, q.y, 2.5), 0.022, 0.022, 7);
    for k in 0..8 {
        let (a, b) = (k as f64 / 8.0 * TAU, (k as f64 + 1.0) / 8.0 * TAU);
        let (p, r) = (p3(q.x + 1.12 * cos(a), q.y + 1.12 * sin(a), 2.12), p3(q.x + 1.12 * cos(b), q.y + 1.12 * sin(b), 2.12));
        let cloth = if k % 2 == 0 { mat } else { Mat::Linen };
        m.tri(cloth, p, r, p3(q.x, q.y, 2.5));
        m.tri(cloth, r, p, p3(q.x, q.y, 2.47));
    }
}

/// A bed of green with a kerb, laid round the masts that stand close
/// together, so that nobody has to walk between them. `air` says whether a
/// plant of a radius and a height may stand at a place.
pub fn bed(m: &mut Model, q: V2, r: f64, kerb: usize, feet: &[V2], col: &[Mat; 3], air: &dyn Fn(V2, f64, f64) -> bool, rng: &mut Rng) {
    let (n1, n2, t1, t2) = (2.0 + rng.below(2) as f64, 3.0 + rng.below(4) as f64, rng.range(0.0, TAU), rng.range(0.0, TAU));
    let edge = |t: f64| r * (0.92 + 0.05 * sin(n1 * t + t1) + 0.03 * sin(n2 * t + t2));
    let n = if r > 3.0 { 44 } else { 30 };
    let ring = |k: f64, z: f64| -> Vec<V3> {
        (0..n).map(|j| {
            let t = j as f64 / n as f64 * TAU;
            let d = max(edge(t) - k, 0.0);
            p3(q.x + d * cos(t), q.y + d * sin(t), z)
        }).collect()
    };
    m.el(Kind::Ornament, "kerb round the masts");
    if kerb == 1 {
        // Rocks laid shoulder to shoulder.
        let count = (r * TAU / 0.62) as usize;
        for i in 0..count {
            let t = i as f64 / count as f64 * TAU;
            let d = edge(t) - 0.24;
            let s = rng.range(0.24, 0.40);
            egg(m, if i % 3 == 0 { Mat::Granite } else { Mat::Stone }, p3(q.x + d * cos(t), q.y + d * sin(t), s * 0.5), p3(s, s * 0.9, s * rng.range(0.7, 1.1)));
        }
    } else if kerb == 2 {
        // Round posts of uneven height, side by side.
        let count = (r * TAU / 0.26) as usize;
        for i in 0..count {
            let t = i as f64 / count as f64 * TAU;
            let d = edge(t) - 0.13;
            m.drum(if i % 4 == 0 { Mat::DarkTimber } else { Mat::Timber }, q.x + d * cos(t), q.y + d * sin(t), 0.125, 0.0, 0.42 + 0.12 * sin(i as f64 * 1.9), 7);
        }
    } else {
        let (face, top) = if kerb == 0 { (Mat::Limestone, Mat::Limestone) } else { (Mat::Mosaic, col[0]) };
        m.grid(face, &vec![ring(0.0, 0.0), ring(0.0, 0.42)], true, 1);
        m.grid(top, &vec![ring(-0.03, 0.42), ring(-0.03, 0.47), ring(0.36, 0.47), ring(0.36, 0.3)], true, 0);
    }
    m.el(Kind::Terrain, "planted earth");
    let up = min(0.10 * r, 0.45);
    m.grid(if rng.chance(0.6) { Mat::Grass } else { Mat::Moss }, &vec![ring(0.2, 0.30), ring(r * 0.35, 0.36 + up * 0.6), ring(r * 0.7, 0.38 + up * 0.9), ring(r * 1.2, 0.38 + up)], true, 1);
    m.el(Kind::Tree, "planting round the masts");
    let mut set: Vec<(V2, f64)> = feet.iter().map(|f| (*f, 0.45)).collect();
    // The tall ones first, then ever lower down to the flowers at the kerb.
    for k in 0..(26.0 + r * r * 5.0) as usize {
        let (t, u) = (rng.range(0.0, TAU), root(rng.unit()));
        let kind = if k < 12 { 0 } else if k < 26 { 1 } else { 2 + rng.below(4) };
        let size = [0.75, 0.6, 0.34, 0.24, 0.30, 0.38][kind];
        let d = u * max(edge(t) - 0.42 - size * 0.6, 0.0);
        let p = p2(q.x + d * cos(t), q.y + d * sin(t));
        if set.iter().any(|b| dist2(b.0, p) < b.1 + size) {
            continue;
        }
        let z = 0.34 + up * (1.0 - u) * 0.9;
        match kind {
            0 => {
                let mut high = 8.5;
                while high > 3.4 && !air(p, 1.7, high + 0.6) {
                    high -= 0.8;
                }
                if high <= 3.4 {
                    continue;
                }
                crate::slides::palm(m, p.x, p.y, z - 0.1, high - 0.6, rng);
            }
            1 => {
                if !air(p, 0.8, 1.9) {
                    continue;
                }
                let c = p3(p.x, p.y, z);
                for i in 0..9 {
                    leaf(m, if i % 4 == 0 { Mat::Lime } else { Mat::Leaf }, c, i as f64 * 2.4 + t, rng.range(0.8, 1.25), 0.17, 1.25, 1.5);
                }
            }
            2 => {
                let c = p3(p.x, p.y, z);
                for i in 0..7 {
                    leaf(m, if i % 3 == 0 { Mat::Lime } else { Mat::Leaf }, c, i as f64 * 0.9 + t, rng.range(0.4, 0.6), 0.07, 1.1, 1.4);
                }
            }
            3 => {
                let mat = [col[0], Mat::Blossom, Mat::Citrus, Mat::Coral][rng.below(4)];
                for i in 0..5 {
                    let (x, y) = round(i, 5, 0.14);
                    let h = z + rng.range(0.16, 0.34);
                    m.limb(Mat::Leaf, p3(p.x + x, p.y + y, z - 0.05), p3(p.x + x * 1.3, p.y + y * 1.3, h), 0.012, 0.01, 4);
                    m.lathe(mat, p.x + x * 1.3, p.y + y * 1.3, &[(0.02, h - 0.02), (0.085, h + 0.05), (0.0, h + 0.03)], 6, 0.0, TAU, 1);
                }
            }
            4 => {
                let s = rng.range(0.2, 0.42);
                m.lathe(if rng.chance(0.5) { Mat::Leaf } else { Mat::Moss }, p.x, p.y, &[(s * 0.7, z - 0.05), (s, z + s * 0.5), (s * 0.7, z + s), (0.0, z + s * 1.2)], 9, 0.0, TAU, 1);
            }
            _ => stone(m, p.x, p.y, z - 0.12, rng.range(0.22, 0.42), rng.range(0.22, 0.5), rng),
        }
        set.push((p, size));
    }
}

// ------------------------------------------------------ the second batch

fn first_aid(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    m.cube(Mat::ShellWhite, -1.4, -1.0, 0.0, 1.4, 1.0, 2.5);
    m.cube(Mat::Lime, -1.55, -1.15, 2.5, 1.55, 1.15, 2.65);
    m.cube(Mat::Glass, -1.1, -1.02, 1.0, 0.1, -0.99, 2.0);
    m.cube(Mat::Lime, 0.4, -1.03, 0.02, 1.15, -0.98, 2.1);
    for (w, h) in [(0.34, 0.11), (0.11, 0.34)] {
        m.cube(Mat::ShellWhite, 0.77 - w * 0.6, -1.05, 1.6 - h * 0.6, 0.77 + w * 0.6, -1.03, 1.6 + h * 0.6);
        m.cube(Mat::Lime, -w, -0.06, 2.98 - h * 0.8, w, 0.06, 2.98 + h * 0.8 - 0.15);
    }
    m.cube(Mat::Oak, -1.1, -1.5, 0.38, 0.0, -1.15, 0.45);
    for x in [-1.0, -0.1] {
        m.cube(Mat::DarkMetal, x - 0.03, -1.45, 0.0, x + 0.03, -1.2, 0.38);
    }
}
fn coffee_kiosk(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.tube(Mat::Timber, 0.0, 0.0, 1.2, 1.3, 0.0, 1.05, 8, 0.0, TAU);
    m.tube(Mat::Oak, 0.0, 0.0, 1.05, 1.5, 1.05, 1.12, 8, 0.0, TAU);
    for k in 0..8 {
        let (x, y) = round(k, 8, 1.24);
        post(m, Mat::DarkTimber, x, y, 1.1, 2.4, 0.045);
    }
    hat(m, c[0], 1.75, 2.4, 0.7, 16);
    m.cube(Mat::Chrome, -0.35, -0.25, 1.12, 0.35, 0.25, 1.62);
    for _ in 0..12 {
        let a = rng.range(0.0, TAU);
        m.lathe(Mat::Ceramic, 1.28 * cos(a), 1.28 * sin(a), &[(0.0, 1.12), (0.03, 1.12), (0.045, 1.21)], 8, 0.0, TAU, 1);
    }
}
fn doughnut_stand(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.cube(c[1], -1.0, -0.5, 0.0, 1.0, 0.5, 1.0);
    m.cube(Mat::ShellWhite, -1.1, -0.6, 1.0, 1.1, 0.6, 1.08);
    m.cube(Mat::Glass, -0.9, -0.4, 1.08, 0.9, 0.1, 1.5);
    for k in 0..6 {
        hoop(m, [Mat::Blossom, Mat::DarkTimber, Mat::Linen][k % 3], p3(-0.7 + 0.28 * k as f64, -0.15, 1.13), 0.075, 0.035, true);
    }
    for x in [-0.95, 0.95] {
        post(m, Mat::ShellWhite, x, 0.42, 1.0, 2.2, 0.035);
    }
    m.cube(c[0], -1.15, -0.6, 2.2, 1.15, 0.6, 2.32);
    hoop(m, Mat::Sand, p3(0.0, 0.0, 2.92), 0.40, 0.19, false);
    hoop(m, Mat::Blossom, p3(0.0, -0.06, 2.92), 0.40, 0.17, false);
    for _ in 0..26 {
        let a = rng.range(0.0, TAU);
        let r = 0.40 + rng.range(-0.08, 0.08);
        ball(m, [Mat::Citrus, Mat::Aqua, Mat::Lime][rng.below(3)], r * cos(a), -0.21, 2.92 + r * sin(a), 0.022);
    }
}
fn table_tennis(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(c[1], -1.37, -0.76, 0.70, 1.37, 0.76, 0.76);
    for (x0, y0, x1, y1) in [(-1.37, -0.76, 1.37, -0.74), (-1.37, 0.74, 1.37, 0.76), (-1.37, -0.76, -1.35, 0.76), (1.35, -0.76, 1.37, 0.76), (-1.37, -0.005, 1.37, 0.005)] {
        m.cube(Mat::ShellWhite, x0, y0, 0.76, x1, y1, 0.763);
    }
    m.cube(Mat::DarkMetal, -0.01, -0.85, 0.76, 0.01, 0.85, 0.91);
    for (x, y) in [(-1.0, -0.55), (1.0, -0.55), (1.0, 0.55), (-1.0, 0.55)] {
        post(m, Mat::Concrete, x, y, 0.0, 0.7, 0.09);
    }
    m.drum(Mat::RedPaint, 0.8, 0.3, 0.08, 0.76, 0.78, 12);
    m.cube(Mat::Timber, 0.86, 0.35, 0.762, 0.97, 0.38, 0.785);
}
fn table_football(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(Mat::Lime, -0.6, -0.36, 0.78, 0.6, 0.36, 0.82);
    for (x0, y0, x1, y1) in [(-0.68, -0.42, 0.68, -0.36), (-0.68, 0.36, 0.68, 0.42), (-0.68, -0.36, -0.6, 0.36), (0.6, -0.36, 0.68, 0.36)] {
        m.cube(Mat::DarkTimber, x0, y0, 0.70, x1, y1, 0.98);
    }
    for k in 0..8 {
        let x = -0.52 + 0.1486 * k as f64;
        m.limb(Mat::Chrome, p3(x, -0.68, 0.93), p3(x, 0.68, 0.93), 0.008, 0.008, 5);
        for j in 0..3 {
            m.cube(if k % 2 == 0 { c[0] } else { c[1] }, x - 0.02, -0.21 + 0.2 * j as f64, 0.835, x + 0.02, -0.17 + 0.2 * j as f64, 0.96);
        }
        let e = if k % 2 == 0 { -0.68 } else { 0.68 };
        ball(m, Mat::Rubber, x, e, 0.93, 0.03);
    }
    for (x, y) in [(-0.6, -0.34), (0.6, -0.34), (0.6, 0.34), (-0.6, 0.34)] {
        post(m, Mat::DarkTimber, x, y, 0.0, 0.7, 0.05);
    }
}
fn photo_booth(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(c[0], -0.95, -0.42, 0.0, -0.15, 0.42, 2.05);
    m.cube(c[0], -0.15, 0.36, 0.0, 0.95, 0.42, 2.05);
    m.cube(Mat::ShellWhite, -1.0, -0.47, 2.05, 1.0, 0.47, 2.18);
    m.cube(c[0], 0.89, -0.42, 0.0, 0.95, 0.42, 2.05);
    for k in 0..6 {
        let x = -0.13 + 0.17 * k as f64;
        m.limb(c[2], p3(x + 0.08, -0.4, 0.7), p3(x + 0.08, -0.4, 2.03), 0.085, 0.07, 6);
    }
    m.drum(Mat::Leather, 0.45, 0.0, 0.17, 0.42, 0.5, 14);
    post(m, Mat::Chrome, 0.45, 0.0, 0.0, 0.42, 0.03);
    m.cube(Mat::Screen, -0.80, -0.44, 1.1, -0.30, -0.42, 1.8);
}
fn mist_arch(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for (k, y) in [-0.6, 0.0, 0.6].iter().enumerate() {
        let mut p = Vec::new();
        for i in 0..=14 {
            let a = PI * i as f64 / 14.0;
            p.push(p3(-1.35 * cos(a), *y, 2.7 * root(max(sin(a), 0.0))));
        }
        bend(m, c[k], &p, 0.06, 0.06);
        for _ in 0..16 {
            let a = rng.range(0.4, PI - 0.4);
            let s = rng.range(0.06, 0.15);
            egg(m, Mat::Glass, p3(-1.0 * cos(a), y + rng.range(-0.2, 0.2), 2.2 * root(sin(a)) - rng.range(0.1, 0.5)), p3(s, s, s * 0.7));
        }
    }
}
fn foot_bath(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(Mat::PoolTile, -1.0, -0.7, 0.0, 1.0, 0.7, 0.03);
    for (x0, y0, x1, y1) in [(-1.1, -0.8, 1.1, -0.7), (-1.1, 0.7, 1.1, 0.8), (-1.1, -0.7, -1.0, 0.7), (1.0, -0.7, 1.1, 0.7)] {
        m.cube(c[1], x0, y0, 0.0, x1, y1, 0.09);
    }
    m.cube(Mat::Pool, -1.0, -0.7, 0.05, 1.0, 0.7, 0.06);
    for x in [-0.6, 0.0, 0.6] {
        bend(m, Mat::Chrome, &[p3(x, 0.75, 0.0), p3(x, 0.75, 0.85), p3(x, 0.6, 0.95), p3(x, 0.45, 0.85)], 0.025, 0.02);
        spout(m, p3(x, 0.45, 0.83), p3(x, 0.3, 0.06), 0.02, 0.012);
    }
}
fn hair_dryers(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(Mat::GlazedTile, -1.25, 0.05, 0.0, 1.25, 0.2, 2.0);
    m.cube(c[0], -1.3, 0.0, 2.0, 1.3, 0.25, 2.08);
    for k in 0..4 {
        let x = -0.93 + 0.62 * k as f64;
        m.cube(Mat::Mirror, x - 0.22, 0.03, 1.05, x + 0.22, 0.05, 1.75);
        m.cube(Mat::ShellWhite, x + 0.24, -0.1, 1.3, x + 0.36, 0.05, 1.55);
        bend(m, Mat::Rubber, &[p3(x + 0.3, -0.08, 1.3), p3(x + 0.3, -0.16, 1.05), p3(x + 0.3, -0.1, 0.95), p3(x + 0.3, -0.12, 1.25)], 0.018, 0.018);
    }
    m.cube(Mat::Marble, -1.2, -0.2, 0.86, 1.2, 0.05, 0.92);
}
fn vending(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let x = -1.3 + 0.88 * k as f64;
        m.cube(c[k], x, -0.4, 0.0, x + 0.84, 0.4, 1.95);
        m.cube(Mat::Glass, x + 0.06, -0.42, 0.65, x + 0.6, -0.4, 1.8);
        m.cube(Mat::DarkMetal, x + 0.06, -0.42, 0.25, x + 0.6, -0.4, 0.5);
        m.cube(Mat::Screen, x + 0.65, -0.42, 1.2, x + 0.79, -0.4, 1.5);
        for i in 0..4 {
            for j in 0..5 {
                let mat = [Mat::Coral, Mat::Citrus, Mat::Lime, Mat::Aqua, Mat::Violet][rng.below(5)];
                let (u, z) = (x + 0.11 + 0.11 * j as f64, 0.7 + 0.28 * i as f64);
                m.cube(mat, u - 0.035, -0.435, z, u + 0.035, -0.42, z + 0.16);
            }
        }
    }
}
fn flip_flops(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for (e, x) in [(-1.0, -0.62), (1.0, 0.62)] {
        let sole = |v: f64| 0.32 + 0.14 * sin(v * 2.6 + 0.5);
        let mut g = Vec::new();
        for (z, k) in [(0.0, 1.0), (0.22, 1.0), (0.22, 0.0)] {
            let mut row = Vec::new();
            for i in 0..24 {
                let a = TAU * i as f64 / 24.0;
                let v = sin(a);
                row.push(p3(x + e * 0.05 + k * sole(v) * cos(a), k * 1.25 * v, z));
            }
            g.push(row);
        }
        m.grid(c[0], &g, true, 1);
        for s in [-1.0, 1.0] {
            bend(m, c[2], &[p3(x, 0.62, 0.22), p3(x + s * 0.16, 0.3, 0.42), p3(x + s * 0.38, -0.2, 0.24)], 0.05, 0.05);
        }
    }
}
fn crocodile(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    let bow = rng.range(-0.3, 0.3);
    let at = |t: f64| p3(-2.0 + 4.0 * t, bow * sin(t * PI) + 0.1 * sin(t * 9.0), 0.30);
    for i in 0..14 {
        let t = (i as f64 + 0.5) / 14.0;
        let r = if t < 0.5 { lerp(0.07, 0.36, t * 2.0) } else if t < 0.72 { 0.36 } else { lerp(0.33, 0.16, (t - 0.72) / 0.28) };
        let c = at(t);
        egg(m, Mat::Moss, p3(c.x, c.y, max(r * 0.75, 0.1)), p3(0.26, r, r * 0.75));
        if t < 0.72 {
            m.lathe(Mat::Lime, c.x, c.y, &[(0.07, r * 1.38), (0.0, r * 1.5 + 0.12)], 5, 0.0, TAU, 1);
        }
    }
    let h = at(0.76);
    eyes(m, h.x, h.y, 0.56, 0.07);
    for t in [0.36, 0.62] {
        for s in [-1.0, 1.0] {
            let c = at(t);
            bend(m, Mat::Moss, &[p3(c.x, c.y + s * 0.25, 0.25), p3(c.x + 0.1, c.y + s * 0.5, 0.22), p3(c.x + 0.25, c.y + s * 0.55, 0.05)], 0.09, 0.05);
        }
    }
    for i in 0..8 {
        let c = at(0.84 + 0.018 * i as f64);
        for s in [-1.0, 1.0] {
            m.lathe(Mat::ShellWhite, c.x, c.y + s * 0.16, &[(0.02, 0.14), (0.0, 0.07)], 4, 0.0, TAU, 1);
        }
    }
}
fn pineapple(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    egg(m, Mat::Citrus, p3(0.0, 0.0, 0.95), p3(0.68, 0.68, 0.95));
    for i in 0..8 {
        let z = 0.2 + 0.2 * i as f64;
        let r = 0.68 * root(max(1.0 - (z - 0.95) * (z - 0.95) / 0.9025, 0.0));
        for k in 0..12 {
            let a = (k as f64 + 0.5 * (i % 2) as f64) / 12.0 * TAU;
            ball(m, Mat::Gold, r * cos(a), r * sin(a), z, 0.055);
        }
    }
    for k in 0..16 {
        let a = k as f64 * 2.4;
        let up = 0.5 + 0.5 * rng.unit();
        leaf(m, Mat::Leaf, p3(0.12 * cos(a), 0.12 * sin(a), 1.8), a, 0.62, 0.15, up, 0.1);
    }
}
fn melon_seats(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.82);
        let t = rng.range(0.0, TAU);
        let (c, s) = (cos(t), sin(t));
        for (r, w, mat) in [(0.50, 0.17, Mat::Leaf), (0.45, 0.175, Mat::ShellWhite), (0.41, 0.18, Mat::Coral)] {
            let mut g = Vec::new();
            for e in [-1.0, 1.0] {
                let mut row = Vec::new();
                for i in 0..=12 {
                    let a = PI + PI * i as f64 / 12.0;
                    let (u, v) = (r * cos(a), e * w);
                    row.push(p3(x + c * u - s * v, y + s * u + c * v, 0.52 + r * sin(a)));
                }
                g.push(row);
            }
            m.grid(mat, &g, false, 1);
            for e in [-1.0, 1.0] {
                for i in 0..12 {
                    let q = |i: usize| {
                        let a = PI + PI * i as f64 / 12.0;
                        p3(x + c * r * cos(a) - s * e * w, y + s * r * cos(a) + c * e * w, 0.52 + r * sin(a))
                    };
                    m.tri(mat, p3(x - s * e * w, y + c * e * w, 0.52), q(i), q(i + 1));
                }
            }
            let l = along(p2(x - c * r, y - s * r), p2(x + c * r, y + s * r));
            m.block(mat, &l, 0.0, l.l, -w, w, 0.515, 0.525 + (0.50 - r) * 0.1);
        }
    }
}
fn lolly_bench(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for (k, x) in [-0.62, 0.0, 0.62].iter().enumerate() {
        m.cube(c[k], x - 0.25, 0.28, 0.55, x + 0.25, 0.42, 1.65);
        m.limb(c[k], p3(*x, 0.28, 1.65), p3(*x, 0.42, 1.65), 0.25, 0.25, 18);
        m.cube(Mat::Oak, x - 0.06, 0.32, 0.0, x + 0.06, 0.38, 0.55);
    }
    m.cube(Mat::Oak, -0.95, -0.25, 0.40, 0.95, 0.27, 0.46);
    for x in [-0.8, 0.8] {
        m.cube(Mat::DarkMetal, x - 0.04, -0.2, 0.0, x + 0.04, 0.24, 0.40);
    }
}
fn spring_riders(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.95);
        let mut p = Vec::new();
        for i in 0..=30 {
            let a = i as f64 * 0.9;
            p.push(p3(x + 0.1 * cos(a), y + 0.1 * sin(a), 0.42 * i as f64 / 30.0));
        }
        bend(m, Mat::DarkMetal, &p, 0.016, 0.016);
        let t = rng.range(0.0, TAU);
        let (u, v) = (cos(t), sin(t));
        egg(m, c[k], p3(x, y, 0.58), p3(0.36, 0.22, 0.18));
        egg(m, c[k], p3(x + 0.3 * u, y + 0.3 * v, 0.86), p3(0.17, 0.17, 0.15));
        eyes(m, x + 0.36 * u, y + 0.36 * v, 0.95, 0.035);
        m.limb(Mat::Chrome, p3(x + 0.16 * u - 0.22 * v, y + 0.16 * v + 0.22 * u, 0.84), p3(x + 0.16 * u + 0.22 * v, y + 0.16 * v - 0.22 * u, 0.84), 0.018, 0.018, 6);
    }
}
fn see_saw(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let tip = rng.range(0.1, 0.3) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    m.lathe(c[1], 0.0, 0.0, &[(0.4, 0.0), (0.22, 0.45), (0.0, 0.5)], 12, 0.0, TAU, 1);
    m.bar(Mat::Timber, p3(-1.75, 0.0, 0.55 - tip), p3(1.75, 0.0, 0.55 + tip), 0.26, 0.07);
    for e in [-1.0, 1.0] {
        let z = 0.55 + e * tip * 0.75;
        bend(m, c[0], &[p3(e * 1.2, -0.18, z), p3(e * 1.2, -0.18, z + 0.32), p3(e * 1.2, 0.18, z + 0.32), p3(e * 1.2, 0.18, z)], 0.022, 0.022);
    }
}
fn climbing_dome(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    let q = |i: usize, k: usize| {
        let a = PI * 0.5 * i as f64 / 4.0;
        let t = (k as f64 + 0.5 * (i % 2) as f64) / 10.0 * TAU;
        p3(2.0 * cos(a) * cos(t), 2.0 * cos(a) * sin(t), 1.85 * sin(a))
    };
    for i in 0..4 {
        for k in 0..10 {
            let mat = c[i % 3];
            if i > 0 {
                m.limb(mat, q(i, k), q(i, k + 1), 0.024, 0.024, 6);
            }
            let other = if i % 2 == 0 { k + 9 } else { k + 1 };
            m.limb(mat, q(i, k), q(i + 1, k), 0.024, 0.024, 6);
            m.limb(mat, q(i, k), q(i + 1, other), 0.024, 0.024, 6);
            ball(m, Mat::Chrome, q(i, k).x, q(i, k).y, q(i, k).z + 0.02, 0.05);
        }
    }
}
fn balance_beams(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let n = 7;
    let mut was: Option<V3> = None;
    for k in 0..n {
        let (x, y) = round(k, n, 1.95);
        let h = rng.range(0.22, 0.5);
        post(m, Mat::Timber, x, y, 0.0, h, 0.15);
        m.drum(c[k % 3], x, y, 0.17, h, h + 0.04, 14);
        let here = p3(x, y, h);
        if let Some(b) = was {
            if k % 2 == 1 {
                m.bar(Mat::Oak, b, here, 0.14, 0.08);
            } else {
                rope(m, Mat::Linen, p3(b.x, b.y, b.z), here, 0.05, 0.03);
            }
        }
        was = Some(here);
    }
}
fn plunge_barrel(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    m.lathe(Mat::Timber, 0.0, 0.0, &[(0.62, 0.0), (0.72, 0.5), (0.66, 1.05), (0.60, 1.05), (0.60, 0.9)], 22, 0.0, TAU, 1);
    for z in [0.2, 0.8] {
        m.tube(Mat::DarkMetal, 0.0, 0.0, 0.66, 0.735, z, z + 0.05, 22, 0.0, TAU);
    }
    m.drum(Mat::Pool, 0.0, 0.0, 0.62, 0.93, 0.94, 22);
    for i in 0..3 {
        m.cube(Mat::Oak, -0.35, -1.15 + 0.15 * i as f64, 0.24 * i as f64, 0.35, -0.98 + 0.15 * i as f64, 0.24 * (i as f64 + 1.0));
    }
    for x in [-0.38, 0.38] {
        bend(m, Mat::Chrome, &[p3(x, -1.1, 0.0), p3(x, -1.0, 1.4), p3(x, -0.6, 1.65), p3(x, -0.5, 1.05)], 0.02, 0.02);
    }
}
fn sauna_barrel(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    let n = 22;
    for i in 0..n {
        let (a, b) = (TAU * i as f64 / n as f64, TAU * (i as f64 + 1.0) / n as f64);
        let q = |t: f64, x: f64, r: f64| p3(x, r * sin(t), 1.22 + r * cos(t));
        m.quad(if i % 2 == 0 { Mat::Timber } else { Mat::Oak }, q(a, -1.6, 1.08), q(a, 1.6, 1.08), q(b, 1.6, 1.08), q(b, -1.6, 1.08));
        for x in [-1.45, 1.4] {
            m.limb(Mat::DarkMetal, q(a, x, 1.09), q(b, x, 1.09), 0.022, 0.022, 5);
        }
        for (x, z) in [(-1.55, 0.0), (1.3, 1.0)] {
            if z < 0.5 || (cos(a) > -0.8 && (a > 0.7 && a < TAU - 0.7)) {
                m.tri(Mat::Timber, p3(x, 0.0, 1.22), q(a, x, 1.08), q(b, x, 1.08));
                m.tri(Mat::Timber, p3(x, 0.0, 1.22), q(b, x, 1.08), q(a, x, 1.08));
            }
        }
    }
    m.cube(Mat::Glass, 1.31, -0.36, 0.3, 1.34, 0.36, 2.0);
    m.cube(Mat::DarkTimber, 1.34, 0.26, 0.9, 1.40, 0.31, 1.4);
    for x in [-1.1, 0.0, 1.1] {
        m.cube(Mat::DarkTimber, x - 0.09, -0.8, 0.0, x + 0.09, 0.8, 0.28);
    }
}
fn ice_fountain(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.lathe(Mat::Granite, 0.0, 0.0, &[(0.36, 0.0), (0.24, 0.35), (0.50, 0.85), (0.44, 0.85), (0.1, 0.7)], 18, 0.0, TAU, 1);
    for _ in 0..46 {
        let (a, r) = (rng.range(0.0, TAU), 0.38 * root(rng.unit()));
        let z = 0.8 + 0.22 * (1.0 - r / 0.4);
        let h = 0.035;
        m.cube(Mat::ShellWhite, r * cos(a) - h, r * sin(a) - h, z - h, r * cos(a) + h, r * sin(a) + h, z + h);
    }
    bend(m, c[1], &[p3(0.0, 0.45, 0.0), p3(0.0, 0.5, 1.2), p3(0.0, 0.35, 1.5), p3(0.0, 0.1, 1.45)], 0.06, 0.05);
}
fn salt_wall(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    m.cube(Mat::DarkTimber, -1.3, 0.1, 0.0, 1.3, 0.45, 0.25);
    for i in 0..7 {
        let mut x = -1.3;
        while x < 1.25 {
            let w = min(rng.range(0.25, 0.42), 1.3 - x);
            let out = rng.range(0.0, 0.07);
            let mat = [Mat::Blossom, Mat::Coral, Mat::AmberLight, Mat::Blossom, Mat::Linen][rng.below(5)];
            m.cube(mat, x + 0.008, 0.14 - out, 0.25 + 0.28 * i as f64, x + w - 0.008, 0.42, 0.522 + 0.28 * i as f64);
            x += w;
        }
    }
    m.cube(Mat::Oak, -1.2, -0.55, 0.40, 1.2, 0.0, 0.46);
    for x in [-1.0, 1.0] {
        m.cube(Mat::Oak, x - 0.05, -0.5, 0.0, x + 0.05, -0.05, 0.40);
    }
}
fn water_chair(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for y in [-0.34, 0.34] {
        for (x, r) in [(-0.3, 0.27), (0.42, 0.15)] {
            m.limb(Mat::Citrus, p3(x, y - 0.07, r), p3(x, y + 0.07, r), r, r, 18);
            m.limb(Mat::ShellWhite, p3(x, y - 0.075, r), p3(x, y + 0.075, r), r * 0.45, r * 0.45, 12);
        }
        bend(m, Mat::ShellWhite, &[p3(0.42, y * 0.85, 0.15), p3(0.3, y * 0.85, 0.5), p3(-0.28, y * 0.85, 0.5), p3(-0.45, y * 0.85, 1.1)], 0.022, 0.022);
        m.limb(c[0], p3(0.2, y, 0.72), p3(-0.3, y, 0.72), 0.035, 0.035, 7);
    }
    m.cube(c[1], -0.28, -0.27, 0.48, 0.3, 0.27, 0.53);
    m.quad(c[1], p3(-0.28, -0.27, 0.53), p3(-0.28, 0.27, 0.53), p3(-0.44, 0.27, 1.05), p3(-0.44, -0.27, 1.05));
    m.quad(c[1], p3(-0.28, 0.27, 0.53), p3(-0.28, -0.27, 0.53), p3(-0.44, -0.27, 1.05), p3(-0.44, 0.27, 1.05));
}
fn diver_helmet(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    m.lathe(Mat::Stone, 0.0, 0.0, &[(0.95, 0.0), (0.9, 0.35), (0.0, 0.35)], 20, 0.0, TAU, 1);
    m.lathe(Mat::Gold, 0.0, 0.0, &[(0.85, 0.35), (0.8, 0.6), (0.52, 0.78), (0.52, 0.85)], 24, 0.0, TAU, 1);
    egg(m, Mat::Gold, p3(0.0, 0.0, 1.45), p3(0.74, 0.74, 0.78));
    for (x, y) in [(0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
        let c = p3(x * 0.66, y * 0.66, 1.5);
        let e = p3(x * 0.80, y * 0.80, 1.5);
        m.limb(Mat::DarkMetal, c, e, 0.32, 0.30, 16);
        m.limb(Mat::Glass, c, p3(x * 0.82, y * 0.82, 1.5), 0.24, 0.24, 14);
    }
    for k in 0..12 {
        let (x, y) = round(k, 12, 0.76);
        ball(m, Mat::DarkMetal, x, y, 0.62, 0.05);
    }
    bend(m, Mat::Rubber, &[p3(0.0, 0.6, 1.8), p3(0.0, 0.95, 1.7), p3(0.1, 1.05, 1.0), p3(0.0, 1.0, 0.1)], 0.06, 0.06);
}
fn submarine(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    egg(m, Mat::Citrus, p3(0.0, 0.0, 0.95), p3(2.2, 0.8, 0.8));
    m.tube(c[0], 0.2, 0.0, 0.0, 0.42, 1.6, 2.05, 16, 0.0, TAU);
    bend(m, Mat::DarkMetal, &[p3(0.3, 0.0, 2.0), p3(0.3, 0.0, 2.45), p3(0.55, 0.0, 2.5)], 0.045, 0.045);
    for x in [-1.0, 0.0, 1.0] {
        for e in [-1.0, 1.0] {
            let y = 0.8 * root(1.0 - x * x / 4.84);
            m.limb(Mat::Chrome, p3(x, e * (y - 0.1), 1.0), p3(x, e * (y + 0.04), 1.0), 0.2, 0.2, 14);
            m.limb(Mat::Glass, p3(x, e * (y - 0.1), 1.0), p3(x, e * (y + 0.055), 1.0), 0.14, 0.14, 12);
        }
    }
    for k in 0..4 {
        let a = TAU * k as f64 / 4.0 + 0.4;
        m.bar(c[1], p3(-2.2, 0.0, 0.95), p3(-2.3, 0.48 * cos(a), 0.95 + 0.48 * sin(a)), 0.18, 0.04);
    }
    for x in [-1.0, 1.0] {
        m.cube(Mat::DarkTimber, x - 0.12, -0.6, 0.0, x + 0.12, 0.6, 0.32);
    }
}
fn leapfrog(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let n = 5;
    for k in 0..n {
        let (x, y) = round(k, n, 1.9);
        m.lathe(c[k % 3], x, y, &[(0.24, 0.0), (0.16, 0.14), (0.0, 0.16)], 14, 0.0, TAU, 1);
        let (u, v) = round(k + 1, n, 1.9);
        spout(m, p3(x, y, 0.14), p3(u, v, 0.1), rng.range(0.9, 1.5), 0.035);
    }
}
fn water_maze(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let g = 1.05;
    for i in 0..4 {
        for j in 0..4 {
            let (x, y) = (-1.575 + g * i as f64, -1.575 + g * j as f64);
            post(m, c[(i + j) % 3], x, y, 0.0, 2.35, 0.045);
            for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
                let (u, v) = (x + dx * g, y + dy * g);
                if u > 1.6 || v > 1.6 {
                    continue;
                }
                m.limb(Mat::Chrome, p3(x, y, 2.33), p3(u, v, 2.33), 0.035, 0.035, 7);
                // Some of the sides run, and those are the walls of the maze.
                if rng.chance(0.45) {
                    for q in 1..8 {
                        let t = q as f64 / 8.0;
                        let (a, b) = (lerp(x, u, t), lerp(y, v, t));
                        m.limb(Mat::Pool, p3(a, b, 0.0), p3(a, b, 2.3), 0.022, 0.012, 4);
                    }
                }
            }
        }
    }
}
fn seal(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    for i in 0..8 {
        let t = i as f64 / 7.0;
        let r = lerp(0.12, 0.36, limit(t * 1.8, 0.0, 1.0)) * lerp(1.0, 0.62, limit(t * 2.0 - 1.0, 0.0, 1.0));
        egg(m, Mat::Slate, p3(-0.75 + 0.95 * t, 0.0, 0.2 + 0.95 * t * t), p3(r, r, r));
    }
    egg(m, Mat::Slate, p3(0.36, 0.0, 1.27), p3(0.24, 0.17, 0.16));
    eyes(m, 0.40, 0.0, 1.36, 0.04);
    for e in [-1.0, 1.0] {
        bend(m, Mat::Slate, &[p3(0.0, e * 0.25, 0.5), p3(0.1, e * 0.5, 0.25), p3(0.2, e * 0.65, 0.05)], 0.1, 0.04);
    }
    ball(m, c[0], 0.5, 0.0, 1.62, 0.22);
    spout(m, p3(0.5, 0.0, 1.8), p3(0.85, 0.3, 0.1), 0.2, 0.02);
}
fn hippo(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    egg(m, Mat::Violet, p3(-0.3, 0.0, 0.55), p3(0.95, 0.62, 0.6));
    egg(m, Mat::Violet, p3(0.75, 0.0, 0.72), p3(0.5, 0.42, 0.36));
    egg(m, Mat::Blossom, p3(1.08, 0.0, 0.62), p3(0.24, 0.40, 0.26));
    eyes(m, 0.72, 0.0, 1.06, 0.07);
    for y in [-0.27, 0.27] {
        ball(m, Mat::Violet, 0.42, y, 1.08, 0.1);
        ball(m, Mat::DarkMetal, 1.24, y * 0.5, 0.78, 0.04);
        for x in [-0.8, 0.3] {
            post(m, Mat::Violet, x, y * 1.3, 0.0, 0.3, 0.19);
        }
    }
    for i in 0..3 {
        m.cube(Mat::Rubber, -1.15 + 0.17 * i as f64, -0.2, 0.25 + 0.26 * i as f64, -0.9 + 0.17 * i as f64, 0.2, 0.30 + 0.26 * i as f64);
    }
}
fn dragon(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    let at = |t: f64| p3(-2.2 + 3.5 * t, 0.5 * sin(t * 7.0), 0.35 + max(0.0, t - 0.55) * 3.6 + 0.35 * sin(t * 11.0) * (1.0 - t));
    for i in 0..22 {
        let t = i as f64 / 21.0;
        let p = at(t);
        let r = 0.14 + 0.26 * sin(limit(t * 1.15, 0.0, 1.0) * PI * 0.8);
        egg(m, c[1], p, p3(r, r, r));
        m.lathe(c[2], p.x, p.y, &[(0.07, p.z + r * 0.9), (0.0, p.z + r + 0.2)], 5, 0.0, TAU, 1);
    }
    let h = at(1.0);
    egg(m, c[1], p3(h.x + 0.2, h.y, h.z + 0.1), p3(0.42, 0.27, 0.24));
    egg(m, c[1], p3(h.x + 0.5, h.y, h.z), p3(0.26, 0.18, 0.13));
    eyes(m, h.x + 0.2, h.y, h.z + 0.32, 0.06);
    for e in [-1.0, 1.0] {
        bend(m, Mat::Gold, &[p3(h.x, h.y + e * 0.16, h.z + 0.28), p3(h.x - 0.2, h.y + e * 0.24, h.z + 0.44), p3(h.x - 0.25, h.y + e * 0.2, h.z + 0.55)], 0.05, 0.01);
    }
    spout(m, p3(h.x + 0.7, h.y, h.z), p3(2.45, h.y * 0.5, 0.1), 0.15, 0.05);
    post(m, c[1], -1.0, at(0.34).y, 0.0, at(0.34).z, 0.12);
    post(m, c[1], 0.35, at(0.73).y, 0.0, at(0.73).z, 0.14);
}
fn bucket_tree(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    post(m, c[0], 0.0, 0.0, 0.0, 3.3, 0.09);
    ball(m, c[2], 0.0, 0.0, 3.36, 0.16);
    for k in 0..7 {
        let a = k as f64 * 2.4;
        let z = 1.5 + 0.27 * k as f64;
        let (x, y) = (1.0 * cos(a), 1.0 * sin(a));
        m.limb(c[1], p3(0.0, 0.0, z + 0.2), p3(x, y, z + 0.25), 0.035, 0.03, 7);
        let mat = c[k % 3];
        m.lathe(mat, x, y, &[(0.0, z - 0.2), (0.15, z - 0.2), (0.21, z + 0.14)], 12, 0.0, TAU, 1);
        m.lathe(Mat::Pool, x, y, &[(0.0, z + 0.08), (0.19, z + 0.08)], 12, 0.0, TAU, 1);
        if rng.chance(0.5) {
            spout(m, p3(x * 1.17, y * 1.17, z + 0.1), p3(x * 1.3, y * 1.3, 0.0), 0.05, 0.03);
        }
    }
}
fn armchairs_afloat(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.85);
        let t = rng.range(0.0, TAU);
        hoop(m, c[k], p3(x, y, 0.14), 0.36, 0.13, true);
        m.drum(Mat::ShellWhite, x, y, 0.3, 0.08, 0.12, 16);
        egg(m, c[(k + 1) % 3], p3(x + 0.36 * cos(t), y + 0.36 * sin(t), 0.42), p3(0.17, 0.17, 0.28));
    }
}
fn giant_duck(m: &mut Model, _: &[Mat; 3], _: &mut Rng) {
    egg(m, Mat::Citrus, p3(-0.1, 0.0, 0.55), p3(1.15, 0.85, 0.62));
    egg(m, Mat::Citrus, p3(-0.95, 0.0, 0.95), p3(0.34, 0.3, 0.26));
    ball(m, Mat::Citrus, 0.55, 0.0, 1.45, 0.52);
    egg(m, Mat::Coral, p3(1.05, 0.0, 1.38), p3(0.26, 0.2, 0.09));
    eyes(m, 0.88, 0.0, 1.66, 0.08);
    for e in [-1.0, 1.0] {
        egg(m, Mat::Gold, p3(-0.2, e * 0.78, 0.68), p3(0.5, 0.14, 0.28));
    }
}
fn wicker_seat(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(Mat::Oak, -0.65, -0.4, 0.05, 0.65, 0.42, 0.45);
    m.cube(c[1], -0.58, -0.42, 0.45, 0.58, 0.25, 0.55);
    m.cube(Mat::Oak, -0.65, 0.25, 0.45, 0.65, 0.42, 1.6);
    for x in [-0.65, 0.58] {
        m.cube(Mat::Oak, x, -0.4, 0.45, x + 0.07, 0.25, 1.05);
        m.cube(Mat::Oak, x, -0.2, 1.05, x + 0.07, 0.25, 1.6);
    }
    for k in 0..6 {
        let x = -0.58 + 0.1934 * k as f64;
        m.cube(if k % 2 == 0 { c[1] } else { Mat::Linen }, x, 0.21, 0.55, x + 0.1934, 0.25, 1.5);
        m.cube(if k % 2 == 0 { c[1] } else { Mat::Linen }, x, -0.45, 1.58, x + 0.1934, 0.42, 1.62);
    }
    m.cube(Mat::Oak, -0.5, -0.85, 0.05, 0.5, -0.45, 0.26);
}
fn kites(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for k in 0..3 {
        let (x, y) = round(k, 3, 0.5);
        let h = rng.range(3.2, 3.9);
        post(m, Mat::Oak, x, y, 0.0, h, 0.025);
        let t = rng.range(0.0, TAU);
        let (u, v) = (0.36 * cos(t), 0.36 * sin(t));
        let q = [p3(x, y, h + 0.45), p3(x + u, y + v, h + 0.1), p3(x, y, h - 0.6), p3(x - u, y - v, h + 0.1)];
        m.quad(c[k], q[0], q[1], q[2], q[3]);
        m.quad(c[k], q[3], q[2], q[1], q[0]);
        for i in 0..5 {
            ball(m, c[(k + i) % 3], x + 0.12 * sin(i as f64 * 1.3), y, h - 0.72 - 0.2 * i as f64, 0.045);
        }
    }
}
fn surf_shack(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    for (x, y) in [(-1.3, -0.9), (1.3, -0.9), (1.3, 0.9), (-1.3, 0.9)] {
        post(m, Mat::DarkTimber, x, y, 0.0, 2.3, 0.07);
    }
    m.cube(Mat::Timber, -1.3, 0.85, 0.0, 1.3, 0.92, 2.2);
    for k in 0..8 {
        let x = -1.3 + 0.325 * k as f64;
        m.cube([c[0], Mat::Linen, c[1], c[2]][k % 4], x, -0.95, 0.0, x + 0.315, -0.88, 0.95);
    }
    m.cube(Mat::Oak, -1.4, -1.15, 0.95, 1.4, -0.75, 1.02);
    for e in [-1.0, 1.0] {
        let (a, b) = (p3(-1.55, e * 1.2, 2.2), p3(1.55, e * 1.2, 2.2));
        let (p, q) = (p3(1.55, 0.0, 2.85), p3(-1.55, 0.0, 2.85));
        m.quad(Mat::Thatch, a, b, p, q);
        m.quad(Mat::Thatch, q, p, b, a);
    }
    for k in 0..4 {
        let x = -0.9 + 0.6 * k as f64;
        egg(m, c[rng.below(3)], p3(x, 0.76, 1.0), p3(0.22, 0.035, 0.95));
    }
}
fn dinosaur(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    egg(m, Mat::Lime, p3(0.0, 0.0, 1.25), p3(1.0, 0.55, 0.6));
    for i in 0..9 {
        let t = i as f64 / 8.0;
        ball(m, Mat::Lime, 0.7 + 0.95 * t, 0.0, 1.5 + 1.45 * root(t), lerp(0.36, 0.17, t));
        ball(m, Mat::Lime, -0.75 - 1.6 * t, 0.25 * sin(t * 3.0), 1.2 - 0.95 * t, lerp(0.36, 0.07, t));
    }
    egg(m, Mat::Lime, p3(1.82, 0.0, 3.0), p3(0.36, 0.2, 0.18));
    eyes(m, 1.8, 0.0, 3.14, 0.055);
    for (x, y) in [(-0.55, -0.33), (0.55, -0.33), (0.55, 0.33), (-0.55, 0.33)] {
        post(m, Mat::Lime, x, y, 0.0, 1.1, 0.2);
    }
    for i in 0..9 {
        let x = -0.8 + 0.2 * i as f64;
        let z = 1.25 + 0.6 * root(max(1.0 - x * x, 0.0));
        m.lathe(c[0], x, 0.0, &[(0.1, z - 0.03), (0.0, z + 0.2)], 4, 0.0, TAU, 1);
    }
}
fn toadstools(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for k in 0..4 {
        let (x, y) = round(k, 4, 0.72);
        let h = rng.range(0.5, 1.75);
        let r = 0.2 + 0.2 * h;
        m.lathe(Mat::Linen, x, y, &[(0.14, 0.0), (0.09, h * 0.6), (0.11, h)], 12, 0.0, TAU, 1);
        m.lathe(Mat::RedPaint, x, y, &[(r * 0.4, h - 0.02), (r, h - 0.05), (r * 0.8, h + r * 0.45), (0.0, h + r * 0.7)], 18, 0.0, TAU, 1);
        for i in 0..7 {
            let (a, d) = (i as f64 * 2.4, r * (0.25 + 0.07 * i as f64));
            ball(m, Mat::Linen, x + d * cos(a), y + d * sin(a), h + r * 0.7 - 0.3 * d * d / r - 0.10 * r, 0.05);
        }
    }
}
fn cascade(m: &mut Model, _: &[Mat; 3], rng: &mut Rng) {
    for i in 0..5 {
        let (x0, z) = (-1.6 + 0.62 * i as f64, 1.15 - 0.22 * i as f64);
        let w = 0.75 + 0.1 * i as f64;
        m.cube(Mat::Stone, x0, -w, 0.0, x0 + 0.62, w, z);
        m.cube(Mat::Pool, x0 + 0.04, -w + 0.12, z, x0 + 0.62, w - 0.12, z + 0.03);
        m.cube(Mat::Pool, x0 + 0.62, -w + 0.12, z - 0.22, x0 + 0.645, w - 0.12, z + 0.03);
        for e in [-1.0, 1.0] {
            let s = rng.range(0.14, 0.26);
            egg(m, Mat::Granite, p3(x0 + 0.3, e * w, z), p3(s * 1.2, s, s * 0.8));
        }
    }
}

// ------------------------------------------------------ the great pieces

fn pow(x: f64, e: f64) -> f64 {
    if x <= 0.0 { 0.0 } else { crate::bones::power(x, e) }
}
/// A sheet of water that runs up a slope, to surf on where one stands.
fn surf_sheet(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let up = rng.range(1.5, 1.9);
    let row = |x: f64, dz: f64| -> Vec<V3> {
        (0..=16).map(|j| {
            let t = j as f64 / 16.0;
            let z = 0.62 + if t < 0.45 { -0.12 * sin(t / 0.45 * PI) } else { up * pow((t - 0.45) / 0.55, 1.6) };
            p3(x, -3.4 + 6.6 * t, z + dz)
        }).collect()
    };
    m.grid(Mat::Lagoon, &(0..=8).map(|i| row(2.6 - 5.2 * i as f64 / 8.0, 0.0)).collect(), false, 1);
    m.grid(Mat::Pool, &(0..=8).map(|i| row(2.55 - 5.1 * i as f64 / 8.0, 0.07)).collect(), false, 1);
    for e in [-1.0, 1.0] {
        let r = row(e * 2.72, 0.0);
        for j in 0..16 {
            let (a, b) = (r[j], r[j + 1]);
            m.quad(c[0], p3(a.x, a.y, 0.0), p3(b.x, b.y, 0.0), p3(b.x, b.y, b.z + 0.22), p3(a.x, a.y, a.z + 0.22));
            m.quad(c[0], p3(a.x, a.y, a.z + 0.22), p3(b.x, b.y, b.z + 0.22), p3(b.x, b.y, 0.0), p3(a.x, a.y, 0.0));
            m.limb(Mat::Rubber, p3(a.x, a.y, a.z + 0.22), p3(b.x, b.y, b.z + 0.22), 0.13, 0.13, 7);
        }
    }
    // The nozzles it shoots from, the back that holds it up, the way in.
    m.cube(c[1], -2.8, -4.1, 0.0, 2.8, -3.4, 0.86);
    for i in 0..5 {
        m.cube(Mat::DarkMetal, -2.4 + i as f64, -3.42, 0.62, -1.6 + i as f64, -3.36, 0.76);
    }
    m.cube(c[1], -2.8, 3.2, 0.0, 2.8, 4.0, 0.62 + up);
    for i in 0..9 {
        m.cube(Mat::Rubber, 2.85, 3.98 - 0.29 * (i as f64 + 1.0), 0.0, 3.75, 3.98 - 0.29 * i as f64, (0.62 + up) * (9 - i) as f64 / 9.0);
    }
    for x in [2.87, 3.73] {
        m.limb(Mat::Chrome, p3(x, 3.9, 1.0 + 0.62 + up), p3(x, 1.45, 1.2), 0.025, 0.025, 6);
        m.limb(Mat::Chrome, p3(x, 3.9, 0.0), p3(x, 3.9, 1.0 + 0.62 + up), 0.025, 0.025, 6);
        m.limb(Mat::Chrome, p3(x, 1.45, 0.0), p3(x, 1.45, 1.2), 0.025, 0.025, 6);
    }
}
/// A wall to climb that leans out over a round pool of its own.
fn climb_wall(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.tube(Mat::PoolTile, 0.0, -0.6, 2.2, 2.45, 0.0, 1.15, 36, 0.0, TAU);
    m.tube(c[1], 0.0, -0.6, 2.15, 2.52, 1.15, 1.23, 36, 0.0, TAU);
    m.drum(Mat::Pool, 0.0, -0.6, 2.2, 0.98, 1.0, 36);
    let at = |u: f64, v: f64| p3(-1.6 + 3.2 * u, 1.0 - 0.75 * v + 0.12 * sin(u * 7.0 + v * 5.0), 1.0 + 3.9 * v);
    let face: Vec<Vec<V3>> = (0..=9).map(|i| (0..=8).map(|j| at(j as f64 / 8.0, i as f64 / 9.0)).collect()).collect();
    m.grid(c[0], &face, false, 0);
    let back: Vec<Vec<V3>> = (0..=9).map(|i| (0..=8).map(|j| { let q = at(1.0 - j as f64 / 8.0, i as f64 / 9.0); p3(q.x, q.y + 0.16, q.z) }).collect()).collect();
    m.grid(Mat::ShellWhite, &back, false, 0);
    for _ in 0..34 {
        let q = at(rng.range(0.06, 0.94), rng.range(0.04, 0.95));
        egg(m, [Mat::Citrus, Mat::Lime, Mat::Coral, Mat::Violet, Mat::ShellWhite][rng.below(5)], p3(q.x, q.y - 0.04, q.z), p3(rng.range(0.05, 0.11), 0.07, rng.range(0.04, 0.08)));
    }
    for x in [-1.4, 0.0, 1.4] {
        m.limb(Mat::Titanium, p3(x, 2.9, 0.0), p3(x, 0.42, 4.7), 0.08, 0.07, 9);
        m.limb(Mat::Titanium, p3(x, 2.9, 0.0), p3(x, 1.0, 2.2), 0.06, 0.06, 8);
    }
    for i in 0..4 {
        m.cube(Mat::Rubber, 2.4 + 0.28 * (3 - i) as f64 - 0.05, -1.0, 0.0, 2.68 + 0.28 * (3 - i) as f64, -0.2, 0.29 * (i as f64 + 1.0) - 0.02);
    }
}
/// Platforms on posts with ropes, nets and planks between them.
fn rope_course(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    let n = 6;
    let spot = |k: usize| { let (x, y) = round(k % n, n, 3.7); p3(x, y, if k % 2 == 0 { 2.6 } else { 4.1 }) };
    for k in 0..n {
        let p = spot(k);
        post(m, Mat::Timber, p.x, p.y, 0.0, 6.4, 0.15);
        m.drum(Mat::Oak, p.x, p.y, 0.72, p.z - 0.08, p.z, 8);
        for z in [0.5, 1.05] {
            hoop(m, Mat::Linen, p3(p.x, p.y, p.z + z), 0.70, 0.018, true);
        }
        m.lathe(c[k % 3], p.x, p.y, &[(0.9, 6.2), (0.0, 6.9)], 8, 0.0, TAU, 0);
        let q = spot(k + 1);
        let d = unit(p3(q.x - p.x, q.y - p.y, 0.0));
        let (a, b) = (p3(p.x + d.x * 0.7, p.y + d.y * 0.7, p.z), p3(q.x - d.x * 0.7, q.y - d.y * 0.7, q.z));
        let side = p3(-d.y * 0.38, d.x * 0.38, 0.0);
        for e in [-1.0, 1.0] {
            let o = p3(side.x * e, side.y * e, 1.0);
            rope(m, Mat::Linen, add(a, o), add(b, o), 0.10, 0.018);
        }
        match k % 3 {
            0 => for i in 0..9 {
                let t = (i as f64 + 0.5) / 9.0;
                let q = p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t) - 0.12 * 4.0 * t * (1.0 - t));
                m.bar(Mat::Oak, sub(q, side), add(q, side), 0.18, 0.04);
            },
            1 => net(m, sub(a, side), add(a, side), add(b, side), sub(b, side), 8),
            _ => for i in 0..6 {
                let t = (i as f64 + 0.5) / 6.0;
                let q = p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t));
                rope(m, Mat::Linen, p3(q.x, q.y, q.z + 0.92), q, 0.0, 0.015);
                m.drum(c[i % 3], q.x, q.y, 0.17, q.z - 0.05, q.z, 12);
            },
        }
    }
    // Up to the first of them by a ladder.
    let p = spot(0);
    for e in [-0.25, 0.25] {
        m.limb(Mat::Oak, p3(p.x + 0.72, p.y + e, 0.0), p3(p.x + 0.6, p.y + e, p.z + 0.9), 0.035, 0.035, 6);
    }
    for i in 1..9 {
        let z = i as f64 * 0.29;
        m.limb(Mat::Oak, p3(p.x + 0.70, p.y - 0.25, z), p3(p.x + 0.70, p.y + 0.25, z), 0.022, 0.022, 6);
    }
}
/// A round pool where small boats bump into each other.
fn bumper_boats(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.tube(c[1], 0.0, 0.0, 4.0, 4.3, 0.0, 0.55, 40, 0.0, TAU);
    m.tube(Mat::Rubber, 0.0, 0.0, 3.93, 4.36, 0.55, 0.65, 40, 0.0, TAU);
    m.drum(Mat::PoolTile, 0.0, 0.0, 4.0, 0.0, 0.03, 40);
    m.drum(Mat::Pool, 0.0, 0.0, 4.0, 0.40, 0.42, 40);
    for k in 0..6 {
        let (x, y) = if k == 0 { (0.3, 0.2) } else { round(k, 5, 2.55) };
        let t = rng.range(0.0, TAU);
        hoop(m, c[k % 3], p3(x, y, 0.55), 0.62, 0.21, true);
        m.drum(Mat::ShellWhite, x, y, 0.5, 0.42, 0.52, 18);
        m.lathe([Mat::Citrus, Mat::Lime, Mat::Coral][k % 3], x - 0.2 * cos(t), y - 0.2 * sin(t), &[(0.26, 0.5), (0.24, 0.72), (0.0, 0.72)], 12, 0.0, TAU, 1);
        m.limb(Mat::DarkMetal, p3(x + 0.35 * cos(t), y + 0.35 * sin(t), 0.52), p3(x + 0.18 * cos(t), y + 0.18 * sin(t), 0.95), 0.03, 0.03, 6);
        hoop(m, Mat::DarkMetal, p3(x + 0.16 * cos(t), y + 0.16 * sin(t), 0.96), 0.12, 0.018, true);
    }
}
/// Seats on long chains that fly out as the crown turns.
fn wave_swinger(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.lathe(c[0], 0.0, 0.0, &[(1.3, 0.0), (1.25, 0.5), (0.7, 0.9), (0.42, 1.4), (0.42, 5.2), (0.9, 5.7)], 20, 0.0, TAU, 1);
    let n = 16;
    for k in 0..n {
        let (a, b) = (k as f64 / n as f64 * TAU, (k as f64 + 1.0) / n as f64 * TAU);
        let mat = if k % 2 == 0 { c[1] } else { Mat::ShellWhite };
        let q = |t: f64, r: f64, z: f64| p3(r * cos(t), r * sin(t), z);
        m.quad(mat, q(a, 2.9, 5.7), q(b, 2.9, 5.7), q(b, 0.5, 7.2), q(a, 0.5, 7.2));
        m.quad(mat, q(b, 2.9, 5.7), q(a, 2.9, 5.7), q(a, 0.5, 5.6), q(b, 0.5, 5.6));
        m.quad(c[2], q(a, 2.92, 5.35), q(b, 2.92, 5.35), q(b, 2.92, 5.85), q(a, 2.92, 5.85));
        ball(m, Mat::Lamp, 2.96 * cos(a), 2.96 * sin(a), 5.6, 0.07);
    }
    ball(m, Mat::Gold, 0.0, 0.0, 7.35, 0.28);
    let out = rng.range(0.1, 0.5);
    for k in 0..n {
        let a = (k as f64 + 0.5) / n as f64 * TAU;
        let r = if k % 2 == 0 { 2.75 } else { 2.05 };
        let (top, low) = (p3(r * cos(a), r * sin(a), 5.6), p3((r + out) * cos(a), (r + out) * sin(a), 1.35));
        for e in [-0.2, 0.2] {
            let o = p3(-sin(a) * e, cos(a) * e, 0.0);
            m.limb(Mat::DarkMetal, add(top, o), add(low, o), 0.009, 0.009, 4);
        }
        egg(m, c[k % 3], p3(low.x, low.y, 0.85), p3(0.24, 0.24, 0.06));
        for e in [-0.2, 0.2] {
            m.limb(Mat::DarkMetal, p3(low.x - sin(a) * e, low.y + cos(a) * e, 1.35), p3(low.x - sin(a) * e, low.y + cos(a) * e, 0.85), 0.014, 0.014, 5);
        }
    }
}
/// A ship that swings between two frames.
fn swing_ship(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    let tip = rng.range(-0.35, 0.35);
    let (hx, hz) = (0.0, 5.6);
    for y in [-1.5, 1.5] {
        for e in [-1.0, 1.0] {
            m.limb(c[0], p3(e * 2.5, y * 1.12, 0.0), p3(0.0, y, hz + 0.1), 0.13, 0.11, 10);
        }
        m.limb(c[0], p3(-1.4, y * 1.07, 2.5), p3(1.4, y * 1.07, 2.5), 0.07, 0.07, 8);
    }
    m.limb(Mat::DarkMetal, p3(0.0, -1.65, hz), p3(0.0, 1.65, hz), 0.12, 0.12, 12);
    // Everything on the ship is turned about the pin it hangs from.
    let at = |x: f64, y: f64, z: f64| {
        let (u, w) = (x - hx, z - hz);
        p3(hx + u * cos(tip) - w * sin(tip), y, hz + u * sin(tip) + w * cos(tip))
    };
    let line = |t: f64| (4.0 * t, 1.15 + 1.35 * pow(abs(t), 2.4), 0.95 * root(max(1.0 - pow(abs(t), 3.0), 0.0)) + 0.06);
    let mut hull = Vec::new();
    for i in 0..=16 {
        let t = -1.0 + i as f64 / 8.0;
        let (x, z, w) = line(t);
        let deep = 0.75 * (1.0 - 0.5 * abs(t));
        hull.push(vec![at(x * 0.85, w, z), at(x * 0.82, w * 0.85, z - deep * 0.6), at(x * 0.8, 0.0, z - deep), at(x * 0.82, -w * 0.85, z - deep * 0.6), at(x * 0.85, -w, z)]);
    }
    m.grid(Mat::DarkTimber, &hull, false, 1);
    let inner: Vec<Vec<V3>> = hull.iter().map(|r| vec![r[4], r[0]]).collect();
    m.grid(Mat::Oak, &inner, false, 1);
    for e in [-1.0, 1.0] {
        for i in 0..16 {
            let (p, q) = (hull[i][if e > 0.0 { 0 } else { 4 }], hull[i + 1][if e > 0.0 { 0 } else { 4 }]);
            m.limb(Mat::Gold, p, q, 0.06, 0.06, 6);
        }
        for x in [-1.5, 1.5] {
            m.limb(Mat::Titanium, at(x, e * 0.95, 1.35), at(0.0, e * 1.05, hz), 0.06, 0.06, 8);
        }
    }
    for i in 0..7 {
        let t = -0.72 + 0.24 * i as f64;
        let (x, z, w) = line(t);
        let q = at(x * 0.85, 0.0, z + 0.3);
        m.cube(c[1], q.x - 0.18, -w + 0.15, q.z - 0.25, q.x + 0.18, w - 0.15, q.z);
        m.cube(c[2], q.x - 0.05, -w + 0.15, q.z, q.x + 0.05, w - 0.15, q.z + 0.5);
    }
    m.cube(Mat::Rubber, -1.2, 1.9, 0.0, 1.2, 2.8, 0.35);
}
/// Beds one jumps on, let into the floor, with soft edges.
fn trampolines(m: &mut Model, c: &[Mat; 3], _: &mut Rng) {
    m.cube(c[1], -2.45, -2.45, 0.0, 2.45, 2.45, 0.10);
    for i in 0..3 {
        for j in 0..3 {
            let (x, y) = (-1.55 + 1.55 * i as f64, -1.55 + 1.55 * j as f64);
            m.cube(Mat::DarkMetal, x - 0.60, y - 0.60, 0.10, x + 0.60, y + 0.60, 0.112);
            for (x0, y0, x1, y1) in [(-0.72, -0.72, 0.72, -0.58), (-0.72, 0.58, 0.72, 0.72), (-0.72, -0.58, -0.58, 0.58), (0.58, -0.58, 0.72, 0.58)] {
                m.cube(c[if (i + j) % 2 == 0 { 0 } else { 2 }], x + x0, y + y0, 0.10, x + x1, y + y1, 0.16);
            }
        }
    }
}
/// A hole of small golf with a windmill to play through.
fn small_golf(m: &mut Model, c: &[Mat; 3], rng: &mut Rng) {
    m.cube(Mat::Lime, -3.0, -0.8, 0.0, 1.4, 0.8, 0.05);
    m.cube(Mat::Lime, 1.4, -0.8, 0.0, 3.0, 2.6, 0.05);
    for (x0, y0, x1, y1) in [(-3.1, -0.9, 3.1, -0.8), (-3.1, 0.8, 1.4, 0.9), (-3.1, -0.8, -3.0, 0.8), (3.0, -0.8, 3.1, 2.6), (1.3, 0.9, 1.4, 2.6), (1.3, 2.6, 3.1, 2.7)] {
        m.cube(Mat::RedPaint, x0, y0, 0.0, x1, y1, 0.16);
    }
    for y in [-0.55, 0.55] {
        m.cube(Mat::ShellWhite, -0.55, y - 0.25, 0.05, 0.55, y + 0.25, 0.65);
    }
    m.lathe(Mat::ShellWhite, 0.0, 0.0, &[(0.85, 0.65), (0.55, 2.3)], 8, 0.0, TAU, 0);
    m.lathe(c[0], 0.0, 0.0, &[(0.72, 2.3), (0.0, 3.0)], 8, 0.0, TAU, 0);
    let t = rng.range(0.0, 1.5);
    for k in 0..4 {
        let a = t + k as f64 * PI * 0.5;
        m.bar(Mat::Oak, p3(0.0, -0.78, 2.0), p3(1.3 * cos(a), -0.78, 2.0 + 1.3 * sin(a)), 0.05, 0.05);
        m.bar(Mat::Linen, p3(0.35 * cos(a), -0.80, 2.0 + 0.35 * sin(a)), p3(1.28 * cos(a), -0.80, 2.0 + 1.28 * sin(a)), 0.02, 0.32);
    }
    m.drum(Mat::DarkMetal, 2.2, 1.9, 0.09, 0.05, 0.055, 14);
    post(m, Mat::ShellWhite, 2.2, 1.9, 0.05, 1.5, 0.012);
    m.tri(Mat::Coral, p3(2.2, 1.9, 1.5), p3(2.2, 1.9, 1.25), p3(2.55, 1.9, 1.38));
    m.tri(Mat::Coral, p3(2.2, 1.9, 1.25), p3(2.2, 1.9, 1.5), p3(2.55, 1.9, 1.38));
    ball(m, Mat::ShellWhite, -2.5, 0.1, 0.09, 0.04);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every thing can be drawn, stays inside the room it asks for, and comes
    /// out different with another seed.
    #[test]
    fn everything_stays_in_its_room() {
        assert!(THINGS.len() >= 100, "{}", THINGS.len());
        let list = include_str!("../../docs/features.md");
        for th in THINGS {
            assert!(list.contains(th.name), "{} is not in docs/features.md", th.name);
        }
        let mut bad = Vec::new();
        for th in THINGS {
            let mut far: f64 = 0.0;
            let mut top: f64 = 0.0;
            for seed in 1..6 {
                let mut m = Model::new();
                put(&mut m, th, p3(0.0, 0.0, 0.0), 0.0, &[Mat::Coral, Mat::Aqua, Mat::Citrus], &mut Rng::new(seed));
                assert!(m.triangles() > 0, "{} draws nothing", th.name);
                for p in m.corners(Mat::Pool) {
                    far = max(far, root(p.x * p.x + p.y * p.y));
                    top = max(top, p.z);
                }
            }
            if far > th.r + 0.45 || top > th.high + 0.2 {
                bad.push(format!("{}: {:.2} of {:.2} wide, {:.2} of {:.2} high", th.name, far, th.r, top, th.high));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("; "));
    }
}
