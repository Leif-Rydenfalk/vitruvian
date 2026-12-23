//! Plans the ranges of a castle or palace. A range has a gallery along its
//! court and rooms behind it, with an exit stair at each end and a lift. The
//! search gives every storey its rooms; what a room is then sets its windows,
//! buttresses, vault and furniture, so the outside tells what is inside.

use crate::furnish::{furnish, Look, Room};
use crate::historic::merlons;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, way, NONE};

/// What a room needs, and how it shows on the outside.
struct Want {
    name: &'static str,
    /// Width in bays.
    least: usize,
    most: usize,
    /// Storeys high.
    tall: usize,
    /// 0 service, 1 state rooms, 2 private rooms.
    zone: usize,
    /// How often it may occur, and how welcome it is.
    times: usize,
    worth: f64,
    /// Floor area for each person.
    load: f64,
    lit: Lit,
    vault: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Lit {
    Slits,
    Lancets,
    Great,
    Stained,
    Oriel,
    Glass,
}

const WANTS: &[Want] = &[
    Want { name: "great hall", least: 5, most: 7, tall: 2, zone: 1, times: 1, worth: 9.0, load: 1.39, lit: Lit::Great, vault: false },
    Want { name: "chapel", least: 3, most: 4, tall: 2, zone: 1, times: 1, worth: 7.0, load: 1.39, lit: Lit::Stained, vault: true },
    Want { name: "throne room", least: 3, most: 5, tall: 2, zone: 1, times: 1, worth: 5.0, load: 1.39, lit: Lit::Great, vault: true },
    Want { name: "library", least: 3, most: 4, tall: 2, zone: 1, times: 1, worth: 5.5, load: 9.29, lit: Lit::Great, vault: false },
    Want { name: "vaulted pool", least: 4, most: 5, tall: 1, zone: 0, times: 1, worth: 6.0, load: 4.65, lit: Lit::Lancets, vault: true },
    Want { name: "medieval kitchen", least: 2, most: 3, tall: 1, zone: 0, times: 1, worth: 6.0, load: 18.58, lit: Lit::Slits, vault: true },
    Want { name: "wine cellar", least: 1, most: 2, tall: 1, zone: 0, times: 1, worth: 3.0, load: 0.0, lit: Lit::Slits, vault: true },
    Want { name: "armoury", least: 2, most: 3, tall: 1, zone: 0, times: 1, worth: 3.5, load: 0.0, lit: Lit::Slits, vault: true },
    Want { name: "store", least: 1, most: 1, tall: 1, zone: 0, times: 3, worth: 0.8, load: 0.0, lit: Lit::Slits, vault: true },
    Want { name: "workshop", least: 1, most: 2, tall: 1, zone: 0, times: 1, worth: 2.0, load: 18.58, lit: Lit::Slits, vault: true },
    Want { name: "gym", least: 2, most: 3, tall: 1, zone: 0, times: 1, worth: 3.0, load: 4.65, lit: Lit::Glass, vault: true },
    Want { name: "home cinema", least: 2, most: 2, tall: 1, zone: 0, times: 1, worth: 3.0, load: 1.39, lit: Lit::Slits, vault: false },
    Want { name: "guard room", least: 1, most: 2, tall: 1, zone: 0, times: 2, worth: 1.6, load: 18.58, lit: Lit::Slits, vault: true },
    Want { name: "dining room", least: 2, most: 3, tall: 1, zone: 1, times: 1, worth: 3.5, load: 1.39, lit: Lit::Lancets, vault: false },
    Want { name: "drawing room", least: 2, most: 3, tall: 1, zone: 1, times: 3, worth: 2.6, load: 18.58, lit: Lit::Oriel, vault: false },
    Want { name: "music room", least: 2, most: 2, tall: 1, zone: 1, times: 1, worth: 2.6, load: 18.58, lit: Lit::Glass, vault: false },
    Want { name: "study", least: 1, most: 2, tall: 1, zone: 1, times: 4, worth: 1.6, load: 18.58, lit: Lit::Lancets, vault: false },
    Want { name: "suite", least: 2, most: 3, tall: 1, zone: 2, times: 99, worth: 2.4, load: 18.58, lit: Lit::Lancets, vault: false },
    Want { name: "study", least: 1, most: 1, tall: 1, zone: 2, times: 99, worth: 0.9, load: 18.58, lit: Lit::Oriel, vault: false },
    Want { name: "family room", least: 2, most: 3, tall: 1, zone: 2, times: 3, worth: 1.9, load: 18.58, lit: Lit::Glass, vault: false },
];

/// What the walls are made of, and how much of them is modern.
#[derive(Clone, Copy)]
pub struct Coat {
    pub stone: Mat,
    pub trim: Mat,
    pub metal: Mat,
    pub roof: Mat,
    pub tint: i8,
    /// 0 pointed, 1 round, 2 flat with a segment, 3 ogee, 4 plain.
    pub arch: usize,
    /// 0 all old, 1 a glass gallery, 2 glass boxes, 3 both.
    pub modern: usize,
    /// 0 steep roof with dormers, 1 battlements and a terrace.
    pub flat: bool,
}

/// One range in its own frame: rooms to +y, the gallery and the court to -y.
#[derive(Clone, Copy)]
pub struct Range {
    pub at: V3,
    pub turn: f64,
    pub long: f64,
    pub floors: usize,
    /// Which ends meet a corner tower: west, east.
    pub joined: [bool; 2],
    /// The way in from the court, along the gallery.
    pub entry: bool,
    pub coat: Coat,
}

pub const RISE: f64 = 4.8;
pub const GALLERY: f64 = 3.1;
pub const DEEP: f64 = 9.6;
const SHAFT: f64 = 2.9;
const SLAB: f64 = 0.4;

struct Cell {
    want: usize,
    from: usize,
    to: usize,
}

fn top_of(arch: usize) -> Top {
    [Top::Pointed, Top::Round, Top::Segment, Top::Ogee, Top::Flat][arch % 5]
}

/// Finds rooms for the free bays of a storey: many tries, and the best stays.
fn fill(free: &Vec<bool>, zone: usize, room_above: &Vec<bool>, used: &Vec<usize>, rng: &mut Rng) -> Vec<Cell> {
    let n = free.len();
    let mut best = Vec::new();
    let mut score = -1.0e9;
    for _ in 0..500 {
        let mut now: Vec<Cell> = Vec::new();
        let mut seen = used.clone();
        let mut s = 0.0;
        let mut i = 0;
        while i < n {
            if !free[i] {
                i += 1;
                continue;
            }
            let mut left = 0;
            while i + left < n && free[i + left] {
                left += 1;
            }
            let mut pick = None;
            for _ in 0..24 {
                let k = rng.below(WANTS.len());
                let w = &WANTS[k];
                if w.zone != zone || w.least > left || seen[k] >= w.times {
                    continue;
                }
                let size = w.least + rng.below(w.most - w.least + 1);
                let size = if size > left { left } else { size };
                if w.tall > 1 && !(i..i + size).all(|b| room_above[b]) {
                    continue;
                }
                pick = Some((k, size));
                break;
            }
            match pick {
                Some((k, size)) => {
                    let w = &WANTS[k];
                    s += w.worth * size as f64 / (1.0 + 0.7 * seen[k] as f64);
                    if let Some(p) = now.last() {
                        // Kitchens sit by cellars, and dining by drawing rooms.
                        let pair = (WANTS[p.want].name, w.name);
                        s += match pair {
                            ("medieval kitchen", "wine cellar") | ("wine cellar", "medieval kitchen") | ("dining room", "drawing room") | ("drawing room", "dining room") | ("gym", "vaulted pool") | ("vaulted pool", "gym") => 4.0,
                            ("home cinema", "music room") | ("chapel", "great hall") | ("great hall", "library") => 1.5,
                            (a, b) if a == b => -2.5,
                            _ => 0.0,
                        };
                    }
                    // The chapel stands at an end of the range.
                    if w.name == "chapel" && i > 0 && i + size < n {
                        s -= 3.0;
                    }
                    seen[k] += 1;
                    now.push(Cell { want: k, from: i, to: i + size });
                    i += size;
                }
                None => {
                    s -= 6.0;
                    i += 1;
                }
            }
        }
        if s > score {
            score = s;
            best = now;
        }
    }
    best
}

/// Ribs that cross over each bay, on shafts at the walls.
fn vault(m: &mut Model, c: &Coat, x0: f64, x1: f64, y0: f64, y1: f64, n: usize, spring: f64, crown: f64) {
    m.el(Kind::Vault, "rib vault");
    let step = (x1 - x0) / n as f64;
    let lift = |t: f64| spring + (crown - spring) * root(max(0.0, 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0)));
    for i in 0..n + 1 {
        let x = x0 + step * i as f64;
        for y in [y0, y1] {
            m.drum(c.trim, limit(x, x0 + 0.15, x1 - 0.15), y, 0.17, spring - 2.6, spring + 0.1, 8);
        }
        let ribs: Vec<(V2, V2)> = if i < n { vec![(p2(x, y0), p2(x, y1)), (p2(x, y0), p2(x + step, y1)), (p2(x + step, y0), p2(x, y1))] } else { vec![(p2(x, y0), p2(x, y1))] };
        for (a, b) in ribs.iter() {
            let q = |t: f64| p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lift(t));
            for k in 0..12 {
                m.bar(c.trim, q(k as f64 / 12.0), q((k + 1) as f64 / 12.0), 0.2, 0.24);
            }
        }
        if i < n {
            // The webs between the ribs, as a fine net.
            let mut net = Vec::new();
            for a in 0..9 {
                let mut row = Vec::new();
                for b in 0..13 {
                    let (u, v) = (a as f64 / 8.0, b as f64 / 12.0);
                    let dip = 0.35 * (1.0 - sin(u * PI)) * sin(v * PI);
                    row.push(p3(x + step * u, lerp(y0, y1, v), lift(v) + 0.14 - dip * 0.2));
                }
                net.push(row);
            }
            m.grid(c.stone, &net, false, 1);
        }
    }
}

/// Trusses of dark timber over a hall.
fn hammerbeams(m: &mut Model, x0: f64, x1: f64, y0: f64, y1: f64, n: usize, z: f64, top: f64) {
    m.el(Kind::Beam, "hammerbeam truss");
    for i in 0..n + 1 {
        let x = lerp(x0 + 0.2, x1 - 0.2, i as f64 / n as f64);
        let mid = (y0 + y1) / 2.0;
        for s in [-1.0, 1.0] {
            let wall = mid + s * (y1 - y0) / 2.0;
            let e = wall - s * 2.3;
            m.bar(Mat::DarkTimber, p3(x, wall, z), p3(x, e, z), 0.3, 0.3);
            m.bar(Mat::DarkTimber, p3(x, e, z), p3(x, e, top - 0.3), 0.24, 0.24);
            for k in 0..6 {
                let q = |t: f64| p3(x, wall - s * 2.3 * sin(t * PI / 2.0), z - 1.9 * cos(t * PI / 2.0));
                m.bar(Mat::DarkTimber, q(k as f64 / 6.0), q((k + 1) as f64 / 6.0), 0.18, 0.2);
                let q = |t: f64| p3(x, lerp(e, mid, sin(t * PI / 2.0)), z + (top - 0.4 - z) * (1.0 - cos(t * PI / 2.0)));
                m.bar(Mat::DarkTimber, q(k as f64 / 6.0), q((k + 1) as f64 / 6.0), 0.18, 0.2);
            }
        }
    }
    for t in [0.2, 0.36, 0.5, 0.64, 0.8] {
        m.cube(Mat::DarkTimber, x0, lerp(y0, y1, t) - 0.09, top - 0.26, x1, lerp(y0, y1, t) + 0.09, top - 0.06);
    }
}

/// A ring of candles on a chain.
fn chandelier(m: &mut Model, x: f64, y: f64, z: f64, top: f64, r: f64) {
    m.el(Kind::Furniture, "chandelier");
    m.tube(Mat::DarkMetal, x, y, r - 0.06, r, z, z + 0.1, 20, 0.0, TAU);
    m.drum(Mat::DarkMetal, x, y, 0.02, z + 1.4, top, 5);
    let n = 10;
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        let (u, v) = (x + r * cos(a), y + r * sin(a));
        m.drum(Mat::Linen, u, v, 0.03, z + 0.1, z + 0.3, 6);
        m.lathe(Mat::Lamp, u, v, &[(0.0, z + 0.3), (0.045, z + 0.38), (0.0, z + 0.52)], 6, 0.0, TAU, 1);
        if i % 2 == 0 {
            m.bar(Mat::DarkMetal, p3(u, v, z + 0.1), p3(x, y, z + 1.5), 0.02, 0.02);
        }
    }
}

fn banner(m: &mut Model, x: f64, y: f64, z: f64, w: f64, h: f64, s: f64, mat: Mat) {
    m.el(Kind::Ornament, "banner");
    let q = |u: f64, zz: f64| p3(x + u * s, y, zz);
    m.quad(mat, q(-w / 2.0, z), q(w / 2.0, z), q(w / 2.0, z + h), q(-w / 2.0, z + h));
    m.tri(mat, q(0.0, z - w * 0.6), q(w / 2.0, z), q(-w / 2.0, z));
    let d = 0.012 * -s;
    m.quad(Mat::Gold, p3(x - w * 0.2 * s, y + d, z + h * 0.45), p3(x + w * 0.2 * s, y + d, z + h * 0.45), p3(x + w * 0.2 * s, y + d, z + h * 0.7), p3(x - w * 0.2 * s, y + d, z + h * 0.7));
}

fn pew(m: &mut Model, x: f64, y: f64, z: f64, w: f64) {
    m.cube(Mat::DarkTimber, x, y - w / 2.0, z + 0.42, x + 0.42, y + w / 2.0, z + 0.47);
    m.cube(Mat::DarkTimber, x, y - w / 2.0, z, x + 0.05, y + w / 2.0, z + 0.92);
}

/// Furnishes the great rooms, which the furniture engine does not know.
/// `r` is the free floor, with doors on its south side.
pub fn dress(m: &mut Model, c: &Coat, name: &str, r: [f64; 4], n: usize, z: f64, h: f64, doors: &Vec<f64>, rng: &mut Rng) -> bool {
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    match name {
        "great hall" => {
            hammerbeams(m, r[0], r[2], r[1], r[3], n, z + h * 0.62, z + h);
            m.el(Kind::Slab, "dais");
            m.cube(Mat::Oak, r[2] - 4.0, r[1] + 1.4, z, r[2], r[3], z + 0.17);
            m.el(Kind::Furniture, "high table");
            m.cube(Mat::Oak, r[2] - 2.6, r[1] + 2.4, z + 0.88, r[2] - 1.7, r[3] - 1.2, z + 0.95);
            for i in 0..4 {
                let y = lerp(r[1] + 2.8, r[3] - 1.6, i as f64 / 3.0);
                m.cube(Mat::DarkTimber, r[2] - 2.3, y - 0.05, z + 0.17, r[2] - 2.0, y + 0.05, z + 0.88);
                m.cube(Mat::DarkTimber, r[2] - 1.2, y - 0.32, z + 0.17, r[2] - 0.65, y + 0.32, z + 0.64);
                m.cube(Mat::DarkTimber, r[2] - 0.7, y - 0.32, z + 0.17, r[2] - 0.6, y + 0.32, z + if i == 1 || i == 2 { 1.9 } else { 1.5 });
                m.cube(Mat::RedPaint, r[2] - 1.18, y - 0.28, z + 0.64, r[2] - 0.72, y + 0.28, z + 0.7);
            }
            m.el(Kind::Furniture, "long tables");
            let (a, b) = (r[0] + 2.0, r[2] - 5.8);
            for y in [r[1] + 2.7, r[3] - 2.7] {
                m.cube(Mat::Oak, a, y - 0.45, z + 0.72, b, y + 0.45, z + 0.79);
                let k = ((b - a) / 2.4) as usize;
                for i in 0..k + 1 {
                    let x = lerp(a + 0.4, b - 0.4, i as f64 / k as f64);
                    m.cube(Mat::DarkTimber, x - 0.05, y - 0.35, z, x + 0.05, y + 0.35, z + 0.72);
                    for s in [-1.0, 1.0] {
                        m.cube(Mat::DarkTimber, x - 0.04, y + s * 0.85 - 0.12, z, x + 0.04, y + s * 0.85 + 0.12, z + 0.42);
                    }
                    m.lathe(Mat::Bronze, x, y, &[(0.0, z + 0.79), (0.1, z + 0.8), (0.03, z + 0.86), (0.03, z + 1.05), (0.08, z + 1.08)], 10, 0.0, TAU, 1);
                    m.lathe(Mat::Lamp, x, y, &[(0.0, z + 1.1), (0.03, z + 1.16), (0.0, z + 1.26)], 6, 0.0, TAU, 1);
                }
                for s in [-1.0, 1.0] {
                    m.cube(Mat::Oak, a, y + s * 0.85 - 0.16, z + 0.42, b, y + s * 0.85 + 0.16, z + 0.47);
                }
            }
            for i in 0..n {
                let x = lerp(r[0], r[2], (i as f64 + 0.5) / n as f64);
                if i % 2 == 0 {
                    chandelier(m, x, cy, z + h * 0.46, z + h - 0.3, 1.1);
                }
                banner(m, lerp(r[0], r[2], i as f64 / n as f64) + 0.6, r[1] + 0.06, z + h * 0.45, 0.9, 2.6, -1.0, if i % 2 == 0 { Mat::RedPaint } else { Mat::SignBlue });
            }
            // A hearth that a person can stand in.
            let x = r[0] + 0.02;
            m.el(Kind::Furniture, "great hearth");
            for y in [cy - 1.7, cy + 1.3] {
                m.cube(c.trim, x, y, z, x + 0.9, y + 0.4, z + 2.0);
            }
            m.cube(c.trim, x, cy - 1.9, z + 2.0, x + 1.05, cy + 1.9, z + 2.4);
            m.hexa(c.stone, [
                p3(x, cy - 1.8, z + 2.4), p3(x + 0.95, cy - 1.8, z + 2.4), p3(x + 0.95, cy + 1.8, z + 2.4), p3(x, cy + 1.8, z + 2.4),
                p3(x, cy - 0.9, z + h * 0.8), p3(x + 0.35, cy - 0.9, z + h * 0.8), p3(x + 0.35, cy + 0.9, z + h * 0.8), p3(x, cy + 0.9, z + h * 0.8),
            ]);
            for i in 0..6 {
                let y = lerp(cy - 1.0, cy + 1.0, i as f64 / 5.0);
                m.bar(Mat::DarkTimber, p3(x + 0.25, y - 0.2, z + 0.12), p3(x + 0.6, y + 0.2, z + 0.2), 0.12, 0.12);
                m.lathe(Mat::AmberLight, x + 0.45, y, &[(0.0, z + 0.2), (0.12, z + 0.35), (0.06, z + 0.65), (0.0, z + 0.9 + 0.15 * (i % 2) as f64)], 8, 0.0, TAU, 1);
            }
        }
        "chapel" => {
            vault(m, c, r[0], r[2], r[1], r[3], n, z + h * 0.5, z + h - 0.35);
            m.el(Kind::Furniture, "altar");
            m.cube(c.trim, r[2] - 3.4, cy - 2.4, z, r[2], cy + 2.4, z + 0.16);
            m.cube(Mat::Marble, r[2] - 1.9, cy - 1.1, z + 0.16, r[2] - 1.1, cy + 1.1, z + 1.1);
            m.cube(Mat::Gold, r[2] - 0.5, cy - 0.06, z + 1.1, r[2] - 0.42, cy + 0.06, z + 3.4);
            m.cube(Mat::Gold, r[2] - 0.5, cy - 0.7, z + 2.5, r[2] - 0.42, cy + 0.7, z + 2.62);
            m.el(Kind::Furniture, "pews");
            let k = ((r[2] - r[0] - 6.0) / 1.0) as usize;
            for i in 0..k {
                let x = r[0] + 1.6 + i as f64;
                for y in [cy - 2.2, cy + 2.2] {
                    pew(m, x, y, z, 2.8);
                }
            }
            for i in 0..n {
                chandelier(m, lerp(r[0], r[2], (i as f64 + 0.5) / n as f64), cy, z + h * 0.42, z + h - 0.5, 0.7);
            }
        }
        "throne room" => {
            vault(m, c, r[0], r[2], r[1], r[3], n, z + h * 0.52, z + h - 0.35);
            m.el(Kind::Slab, "throne steps");
            for i in 0..3 {
                let o = 3.0 - i as f64 * 0.7;
                m.cube(c.trim, r[2] - o - 0.8, cy - o, z, r[2], cy + o, z + 0.16 * (i + 1) as f64);
            }
            m.el(Kind::Furniture, "throne");
            m.cube(Mat::DarkTimber, r[2] - 1.4, cy - 0.5, z + 0.48, r[2] - 0.6, cy + 0.5, z + 0.95);
            m.cube(Mat::Gold, r[2] - 0.7, cy - 0.6, z + 0.48, r[2] - 0.55, cy + 0.6, z + 2.7);
            for s in [-1.0, 1.0] {
                m.lathe(Mat::Gold, r[2] - 0.62, cy + s * 0.6, &[(0.12, z + 0.48), (0.08, z + 2.7), (0.18, z + 2.9), (0.0, z + 3.7)], 8, 0.0, TAU, 1);
                m.cube(Mat::DarkTimber, r[2] - 1.4, cy + s * 0.5 - 0.06, z + 0.95, r[2] - 0.7, cy + s * 0.5 + 0.06, z + 1.25);
            }
            m.el(Kind::Furniture, "carpet");
            m.cube(Mat::RedPaint, r[0] + 0.6, cy - 0.9, z, r[2] - 3.8, cy + 0.9, z + 0.012);
            for i in 0..n {
                let x = lerp(r[0], r[2], (i as f64 + 0.5) / n as f64);
                chandelier(m, x, cy, z + h * 0.44, z + h - 0.5, 1.0);
                banner(m, x, r[1] + 0.06, z + h * 0.42, 1.0, 3.0, -1.0, Mat::RedPaint);
            }
        }
        "library" => {
            hammerbeams(m, r[0], r[2], r[1], r[3], n, z + h * 0.7, z + h);
            m.el(Kind::Furniture, "book walls");
            for (x, s) in [(r[0], 1.0), (r[2], -1.0)] {
                for t in 0..2 {
                    let zt = z + t as f64 * 3.3;
                    let (y0, y1) = (r[1] + 0.6, r[3] - 0.7);
                    let k = ((y1 - y0) / 1.1) as usize;
                    for i in 0..k + 1 {
                        let y = lerp(y0, y1, i as f64 / k as f64);
                        m.cube(Mat::DarkTimber, min(x, x + s * 0.4), y - 0.03, zt, max(x, x + s * 0.4), y + 0.03, zt + 2.7);
                    }
                    for i in 0..7 {
                        let zz = zt + i as f64 * 0.43;
                        m.cube(Mat::DarkTimber, min(x, x + s * 0.42), y0, zz, max(x, x + s * 0.42), y1, zz + 0.04);
                        if i < 6 {
                            m.cube(Mat::Books, min(x, x + s * 0.32), y0 + 0.05, zz + 0.04, max(x, x + s * 0.32), y1 - 0.05, zz + 0.3 + 0.06 * rng.unit());
                        }
                    }
                    if t == 1 {
                        m.el(Kind::Railing, "book gallery");
                        m.cube(Mat::Oak, min(x, x + s * 1.3), y0, zt - 0.12, max(x, x + s * 1.3), y1, zt);
                        m.rail(c.metal, p2(x + s * 1.25, y0), p2(x + s * 1.25, y1), zt, 1.07, 0.2);
                        m.el(Kind::Furniture, "book walls");
                    }
                }
            }
            m.el(Kind::Furniture, "reading tables");
            for i in 0..n - 1 {
                let x = lerp(r[0] + 2.6, r[2] - 2.6, (i as f64 + 0.5) / (n - 1) as f64);
                m.table(x - 0.6, cy - 1.6, z, 1.2, 3.2, 8);
                m.lathe(Mat::Bronze, x, cy, &[(0.12, z + 0.75), (0.02, z + 0.8), (0.02, z + 1.1)], 8, 0.0, TAU, 1);
                m.lathe(Mat::Lamp, x, cy, &[(0.16, z + 1.1), (0.08, z + 1.26), (0.0, z + 1.27)], 10, 0.0, TAU, 1);
            }
            for i in 0..2 {
                chandelier(m, lerp(r[0], r[2], 0.3 + 0.4 * i as f64), cy, z + h * 0.45, z + h - 0.3, 1.1);
            }
        }
        "vaulted pool" => {
            vault(m, c, r[0], r[2], r[1], r[3], n, z + h * 0.45, z + h - 0.12);
            m.el(Kind::Slab, "indoor pool");
            let (a, b) = ([r[0] + 2.0, r[1] + 2.6, r[2] - 2.0, r[3] - 1.0], 0.35);
            m.cube(Mat::Marble, a[0], a[1], z, a[2], a[3], z + 0.45);
            m.quad(Mat::Water, p3(a[0] + b, a[1] + b, z + 0.46), p3(a[2] - b, a[1] + b, z + 0.46), p3(a[2] - b, a[3] - b, z + 0.46), p3(a[0] + b, a[3] - b, z + 0.46));
            for i in 0..3 {
                m.cube(Mat::Marble, a[0] - 0.3 * (3 - i) as f64, cy - 1.0, z, a[0], cy + 1.0, z + 0.15 * (i + 1) as f64);
            }
            m.el(Kind::Furniture, "pool lights");
            for i in 0..n * 2 {
                let x = lerp(a[0] + 0.6, a[2] - 0.6, i as f64 / (n * 2 - 1) as f64);
                m.cube(Mat::Lamp, x - 0.12, a[1] - 0.012, z + 0.12, x + 0.12, a[1], z + 0.2);
            }
        }
        "armoury" => {
            vault(m, c, r[0], r[2], r[1], r[3], n, z + h * 0.45, z + h - 0.12);
            m.el(Kind::Furniture, "suits of armour");
            for i in 0..n * 2 {
                let x = lerp(r[0] + 0.9, r[2] - 0.9, i as f64 / (n * 2 - 1) as f64);
                let y = r[3] - 0.9;
                m.cube(Mat::DarkTimber, x - 0.35, y - 0.35, z, x + 0.35, y + 0.35, z + 0.15);
                m.lathe(Mat::Chrome, x, y, &[(0.16, z + 0.15), (0.11, z + 0.65), (0.17, z + 1.0), (0.15, z + 1.15), (0.25, z + 1.45), (0.2, z + 1.62), (0.07, z + 1.68), (0.12, z + 1.78), (0.1, z + 1.95), (0.0, z + 2.02)], 12, 0.0, TAU, 1);
                m.bar(Mat::DarkTimber, p3(x + 0.34, y, z + 0.15), p3(x + 0.34, y, z + 2.3), 0.03, 0.03);
                m.lathe(Mat::Chrome, x + 0.34, y, &[(0.05, z + 2.25), (0.0, z + 2.6)], 4, 0.0, TAU, 0);
            }
            m.el(Kind::Furniture, "shields");
            for i in 0..n * 2 {
                let x = lerp(r[0] + 1.0, r[2] - 1.0, i as f64 / (n * 2 - 1) as f64);
                if doors.iter().all(|d| size_of(d - x) > 1.0) {
                    m.lathe(if i % 2 == 0 { Mat::Bronze } else { Mat::RedPaint }, x, r[1] + 0.02, &[(0.0, z + 1.4), (0.3, z + 1.7), (0.3, z + 2.0), (0.0, z + 2.3)], 10, 0.0, PI, 1);
                }
            }
        }
        _ => return false,
    }
    true
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// Coloured panes behind the tracery, in a pattern of their own.
fn stained(m: &mut Model, l: &Line, u: f64, w: f64, z0: f64, z1: f64, v: f64, rng: &mut Rng) {
    m.el(Kind::Window, "coloured glass");
    let (a, b) = (5, ((z1 - z0) / 0.42) as usize);
    let hue = [Mat::SignBlue, Mat::RedPaint, Mat::AmberLight, Mat::GlazedTile, Mat::Lamp, Mat::SignBlue];
    let seed = rng.next();
    for j in 0..b {
        for i in 0..a {
            let k = i.min(a - 1 - i);
            let mat = hue[Rng::new(seed ^ (k * 31 + j / 2 * 7) as u64).below(6)];
            let (u0, u1) = (u - w / 2.0 + w * i as f64 / a as f64, u - w / 2.0 + w * (i + 1) as f64 / a as f64);
            let (za, zb) = (lerp(z0, z1, j as f64 / b as f64), lerp(z0, z1, (j + 1) as f64 / b as f64));
            // The head of the window closes in.
            let up = (zb - (z1 - w * 0.8)) / (w * 0.8);
            if up > 0.0 && size_of((u0 + u1) / 2.0 - u) > w / 2.0 * (1.0 - up * up) {
                continue;
            }
            m.quad(mat, l.at(u0 + 0.015, v, za + 0.015), l.at(u1 - 0.015, v, za + 0.015), l.at(u1 - 0.015, v, zb - 0.015), l.at(u0 + 0.015, v, zb - 0.015));
            m.quad(mat, l.at(u1 - 0.015, v - 0.01, za + 0.015), l.at(u0 + 0.015, v - 0.01, za + 0.015), l.at(u0 + 0.015, v - 0.01, zb - 0.015), l.at(u1 - 0.015, v - 0.01, zb - 0.015));
        }
    }
}

/// The outside wall of one bay. Returns the glass in it.
fn bay(m: &mut Model, c: &Coat, l: &Line, z: f64, h: f64, lit: Lit, deep: bool, rng: &mut Rng) -> f64 {
    let n = l.l;
    let (a, b) = (l.flat(0.0, 0.0), l.flat(n, 0.0));
    let top = top_of(c.arch);
    let t = 0.9;
    let mut glass = 0.0;
    let near = m.lod == 0;
    let mut open = Vec::new();
    match lit {
        Lit::Slits => {
            for u in [n * 0.33, n * 0.67] {
                open.push(Open { u, w: 0.55, sill: 1.7, head: 3.4, top: if c.arch == 4 { Top::Flat } else { Top::Round }, fill: Fill::Window(1, 2) });
            }
        }
        Lit::Lancets => {
            for u in [n * 0.29, n * 0.71] {
                open.push(Open { u, w: 1.05, sill: 0.85, head: 3.6, top, fill: Fill::Window(2, 3) });
            }
        }
        Lit::Great | Lit::Stained => {
            open.push(Open { u: n / 2.0, w: min(2.3, n - 1.5), sill: 1.5, head: h - 1.3, top, fill: Fill::Window(3, 6) });
        }
        Lit::Oriel | Lit::Glass => {
            open.push(Open { u: n / 2.0, w: min(2.6, n - 1.1), sill: 0.45, head: 3.5, top: Top::Flat, fill: Fill::Void });
        }
    }
    for o in open.iter() {
        glass += o.w * (o.head - o.sill) * 0.82;
    }
    m.wall(Kind::Wall, c.stone, a, b, z, h, t, &open);
    m.el(Kind::Ornament, "string course");
    m.block(c.trim, l, -0.02, n + 0.02, t / 2.0 - 0.05, t / 2.0 + 0.16, z - 0.14, z + 0.1);
    for o in open.iter() {
        if near && o.top != Top::Flat {
            m.archivolt(c.trim, a, b, z, o, t / 2.0 - 0.02, t / 2.0 + 0.12, 0.2);
        }
        if o.fill != Fill::Void {
            m.el(Kind::Ornament, "sill");
            m.block(c.trim, l, o.u - o.w / 2.0 - 0.15, o.u + o.w / 2.0 + 0.15, t / 2.0 - 0.1, t / 2.0 + 0.17, z + o.sill - 0.18, z + o.sill);
        }
        if lit == Lit::Stained && near {
            stained(m, l, o.u, o.w - 0.1, z + o.sill, z + o.head, -0.12, rng);
        }
    }
    if lit == Lit::Oriel || lit == Lit::Glass {
        let o = open[0];
        let modern = c.modern >= 2 && lit == Lit::Glass || c.modern == 2;
        let (z0, z1) = (z + o.sill, z + o.head);
        let (u0, u1) = (o.u - o.w / 2.0, o.u + o.w / 2.0);
        if modern {
            // A plain glass box that slides out of the old wall.
            let d = t / 2.0 + 1.5;
            m.el(Kind::Slab, "glass box");
            for (za, zb) in [(z0 - 0.3, z0), (z1, z1 + 0.22)] {
                m.block(c.metal, l, u0 - 0.12, u1 + 0.12, -t / 2.0, d, za, zb);
            }
            m.el(Kind::CurtainWall, "glass box");
            m.block(Mat::Glass, l, u0, u1, d - 0.05, d - 0.02, z0, z1);
            for u in [u0, u1] {
                m.quad(Mat::Glass, l.at(u, t / 2.0, z0), l.at(u, d, z0), l.at(u, d, z1), l.at(u, t / 2.0, z1));
                m.block(c.metal, l, u - 0.05, u + 0.05, d - 0.1, d, z0, z1);
            }
        } else {
            // Three sides of tracery on a corbel, under a small roof.
            let d = t / 2.0 + 1.05;
            let k = [l.flat(u0 - 0.1, t / 2.0), l.flat(u0 + 0.62, d), l.flat(u1 - 0.62, d), l.flat(u1 + 0.1, t / 2.0)];
            for i in 0..3 {
                // Seen from outside the sides run the other way along the wall.
                let e = along(k[i], k[i + 1]);
                let o = Open { u: e.l / 2.0, w: e.l - 0.34, sill: 0.35, head: o.head - o.sill - 0.15, top: if c.arch == 4 { Top::Flat } else { top }, fill: Fill::Window(if i == 1 { 3 } else { 1 }, 3) };
                m.wall(Kind::Wall, c.trim, k[i], k[i + 1], z0, z1 - z0, 0.22, &[o]);
            }
            m.el(Kind::Ornament, "corbel");
            for i in 0..4 {
                let s = 1.0 - 0.24 * i as f64;
                let v = lerp(t / 2.0, d, s);
                m.block(c.trim, l, lerp(o.u, u0, s) - 0.05, lerp(o.u, u1, s) + 0.05, t / 2.0 - 0.1, v, z0 - 0.24 * (i + 1) as f64, z0 - 0.24 * i as f64);
            }
            m.el(Kind::Roof, "oriel roof");
            let q = |i: usize| p3(k[i].x, k[i].y, z1);
            let (e, f) = (l.at(u0 + 0.7, t / 2.0, z1 + 1.1), l.at(u1 - 0.7, t / 2.0, z1 + 1.1));
            m.tri(c.roof, q(0), q(1), e);
            m.quad(c.roof, q(1), q(2), f, e);
            m.tri(c.roof, q(2), q(3), f);
        }
    }
    if deep {
        // A stepped buttress at the start of the bay.
        m.el(Kind::Wall, "buttress");
        for (za, zb, v) in [(z - 0.2, z + h * 0.45, 1.75), (z + h * 0.45, z + h * 0.82, 1.35)] {
            m.block(c.stone, l, -0.42, 0.42, 0.3, v, za, zb);
            let q = |u: f64, vv: f64, zz: f64| l.at(u, vv, zz);
            m.quad(c.trim, q(-0.42, v, zb), q(0.42, v, zb), q(0.42, v - 0.45, zb + 0.7), q(-0.42, v - 0.45, zb + 0.7));
            for u in [-0.42, 0.42] {
                let (a, b, d) = (q(u, v, zb), q(u, v - 0.45, zb + 0.7), q(u, v - 0.45, zb));
                if u < 0.0 {
                    m.tri(c.trim, a, b, d);
                } else {
                    m.tri(c.trim, a, d, b);
                }
            }
        }
        m.block(c.stone, l, -0.36, 0.36, 0.3, 0.95, z + h * 0.82, z + h);
    }
    glass
}

pub fn pinnacle(m: &mut Model, c: &Coat, at: V3, r: f64, h: f64) {
    m.el(Kind::Ornament, "pinnacle");
    m.lathe(c.trim, at.x, at.y, &[(r, at.z - 0.6), (r, at.z + h * 0.35), (r * 1.3, at.z + h * 0.37), (r * 1.0, at.z + h * 0.42), (0.0, at.z + h)], 4, PI / 4.0, TAU + PI / 4.0, 2);
    m.lathe(c.metal, at.x, at.y, &[(0.05, at.z + h - 0.1), (0.12, at.z + h + 0.1), (0.0, at.z + h + 0.6)], 6, 0.0, TAU, 0);
}

/// A bath, a wardrobe and an entry by the gallery, and a bedroom by the wall.
fn suite(m: &mut Model, r: [f64; 4], z: f64, clear: f64, gallery: usize, flip: bool, doors: &mut Vec<Open>, u0: f64, c: &Coat, rng: &mut Rng) -> usize {
    let w = r[2] - r[0];
    let ym = r[1] + 3.0;
    let at = |t: f64| if flip { r[2] - t } else { r[0] + t };
    let pair = |a: f64, b: f64| (min(at(a), at(b)), max(at(a), at(b)));
    let (b0, b1) = pair(0.0, 3.0);
    let (e0, e1) = pair(3.0, 5.0);
    let (w0, w1) = pair(5.0, w);
    let bed = m.space("bedroom", r[0], ym, r[2], r[3], clear, 18.58, true);
    let bath = m.space("bathroom", b0, r[1], b1, ym, clear, 0.0, false);
    let entry = m.space("entry", e0, r[1], e1, ym, clear, 0.0, false);
    let robe = m.space("wardrobe", w0, r[1], w1, ym, clear, 0.0, false);
    let me = (e0 + e1) / 2.0;
    way(m, gallery, entry, me, 0.0, 1.0);
    way(m, entry, bed, me, ym, 0.95);
    way(m, entry, bath, at(3.0), r[1] + 1.6, 0.95);
    way(m, entry, robe, at(5.0), r[1] + 1.6, 0.95);
    doors.push(door(me - u0, 1.0, 2.2));
    let part = |m: &mut Model, a: V2, b: V2, o: &[Open]| m.wall(Kind::Partition, Mat::Partition, a, b, z, clear, 0.16, o);
    part(m, p2(r[0], ym), p2(r[2], ym), &[door(me - r[0], 0.95, 2.15)]);
    for t in [3.0, 5.0] {
        part(m, p2(at(t), r[1]), p2(at(t), ym), &[door(1.6 , 0.95, 2.15)]);
    }
    let look = if c.modern > 0 && rng.chance(0.5) { Look::Modern } else { Look::Classic };
    let mut q = Room::new([b0, r[1], b1, ym], z, clear, [false; 4], vec![(true, at(3.0), r[1] + 1.6, 0.95)], look);
    furnish(m, "en suite", &mut q, rng);
    let mut q = Room::new([w0, r[1], w1, ym], z, clear, [false; 4], vec![(true, at(5.0), r[1] + 1.6, 0.95)], look);
    furnish(m, "wardrobe", &mut q, rng);
    let mut q = Room::new([r[0], ym, r[2], r[3]], z, clear, [false, false, true, false], vec![(false, ym, me, 0.95)], look);
    furnish(m, "main bedroom", &mut q, rng);
    bed
}

/// Builds a range. `used` counts the rooms that the castle already has.
/// Returns its top and its galleries, one on each storey.
pub fn range(m: &mut Model, g: &Range, used: &mut Vec<usize>, rng: &mut Rng) -> (f64, Vec<usize>) {
    while used.len() < WANTS.len() {
        used.push(0);
    }
    let c = &g.coat;
    m.place(g.at.x, g.at.y, g.at.z, g.turn);
    let was = m.tint;
    let (x0, x1) = (-g.long / 2.0, g.long / 2.0);
    let (a, b) = (x0 + SHAFT + 2.5, x1 - SHAFT - 2.4);
    let n = max(2.0, ((b - a) / 4.1 + 0.4).floor()) as usize;
    let step = (b - a) / n as f64;
    let near = m.lod == 0;
    // The rooms of all storeys, before anything is drawn.
    let mut open: Vec<Vec<bool>> = vec![vec![true; n]; g.floors + 1];
    let mut plan: Vec<Vec<Cell>> = Vec::new();
    for f in 0..g.floors {
        let zone = if f == 0 { 0 } else if f < 3 { 1 } else { 2 };
        let above = if f + 1 < g.floors { open[f + 1].clone() } else { vec![false; n] };
        let cells = fill(&open[f], zone, &above, used, rng);
        for q in cells.iter() {
            used[q.want] += 1;
            if WANTS[q.want].tall > 1 {
                for i in q.from..q.to {
                    open[f + 1][i] = false;
                }
            }
        }
        plan.push(cells);
    }
    m.tint = c.tint;
    m.el(Kind::Footing, "plinth");
    m.cube(c.stone, x0 - 0.2, -GALLERY - 0.7, -3.0, x1 + 0.2, DEEP + 0.8, -0.02);
    m.tint = 0;
    let mut galleries = Vec::new();
    for f in 0..g.floors {
        m.storey = f as i32;
        let z = f as f64 * RISE;
        if near && m.storeys.len() <= f {
            m.storeys.push(Storey { level: g.at.z + z, height: RISE });
        }
        m.deck = Some((f as i32, m.base.z + g.at.z + z));
        let clear = RISE - SLAB;
        let last = f + 1 == g.floors;
        let mut holes: Vec<[f64; 4]> = Vec::new();
        if f > 0 {
            holes.push([x0 + 0.1, 1.3, x0 + SHAFT - 0.1, 6.3]);
            holes.push([x1 - SHAFT + 0.1, 1.3, x1 - 0.1, 6.3]);
            holes.push([x0 + SHAFT + 0.06, 0.06, x0 + SHAFT + 2.4, 1.85]);
            for i in 0..n {
                if !open[f][i] {
                    holes.push([a + step * i as f64 - 0.01, 0.0, a + step * (i + 1) as f64 + 0.01, DEEP - 0.45]);
                }
            }
        }
        m.el(Kind::Slab, "floor slab");
        if near {
            deck(m, Mat::Concrete, [x0, -GALLERY, x1, DEEP], z - SLAB, z - 0.02, &holes);
            deck(m, if f == 0 || f == 1 { Mat::FloorStone } else { Mat::FloorWood }, [x0, -GALLERY, x1, DEEP], z - 0.02, z, &holes);
        }
        let gallery = m.space("gallery", x0, -GALLERY, x1, 0.0, clear, 18.58, false);
        galleries.push(gallery);
        m.check("corridor.width", GALLERY - 0.6, 1.118, false);
        m.check("exit.deadend", 1.5, 6.096, true);
        let mut doors = vec![door(SHAFT / 2.0 - 0.6, 1.0, 2.1), door(g.long - SHAFT / 2.0 - 0.6, 1.0, 2.1)];
        for (x, name) in [(x0, "exit stair A"), (x1 - SHAFT, "exit stair B")] {
            let s = m.space(name, x, 0.0, x + SHAFT, 6.4, clear, 0.0, false);
            m.spaces[s].exit = true;
            way(m, gallery, s, x + SHAFT / 2.0 - 0.6, 0.0, 1.0);
        }
        // Toilets beside the east stair, and a store behind the lift.
        let wc = m.space("cloakroom", b, 0.0, x1 - SHAFT, DEEP, clear, 0.0, false);
        way(m, gallery, wc, b + 1.2, 0.0, 1.0);
        doors.push(door(b + 1.2 - x0, 1.0, 2.1));
        let mut outside: Vec<(usize, Lit, usize)> = Vec::new();
        for i in 0..n {
            outside.push((NONE, Lit::Lancets, 1));
            let _ = i;
        }
        for q in plan[f].iter() {
            let w = &WANTS[q.want];
            let (r0, r1) = (a + step * q.from as f64, a + step * q.to as f64);
            let bays = q.to - q.from;
            let high = if w.tall > 1 { RISE + clear } else { clear };
            let mid = (r0 + r1) / 2.0;
            let id;
            if w.name == "suite" && r1 - r0 > 6.4 {
                id = suite(m, [r0, 0.0, r1, DEEP], z, clear, gallery, q.from % 2 == 0, &mut doors, x0, c, rng);
            } else {
                let name = if w.name == "suite" { "study" } else { w.name };
                let show = match name {
                    "medieval kitchen" => "castle kitchen",
                    "home cinema" => "cinema",
                    _ => name,
                };
                id = m.space(show, r0, 0.0, r1, DEEP, high, w.load, w.zone > 0);
                let ways: Vec<f64> = if bays > 2 { vec![r0 + 1.6, r1 - 1.6] } else { vec![mid] };
                for x in ways.iter() {
                    let wide = if w.tall > 1 { 1.8 } else { 1.1 };
                    doors.push(if w.tall > 1 { Open { u: x - x0, w: wide, sill: 0.0, head: 2.9, top: if c.arch == 4 { Top::Flat } else { top_of(c.arch) }, fill: Fill::Door } } else { door(x - x0, wide, 2.2) });
                    way(m, gallery, id, *x, 0.0, wide);
                }
                if near {
                    let inner = [r0 + 0.25, 0.2, r1 - 0.25, DEEP - 0.5];
                    if !dress(m, c, name, inner, bays, z, high, &ways, rng) {
                        let look = if name == "gym" || name == "home cinema" || (c.modern > 0 && rng.chance(0.4)) { Look::Modern } else if w.zone == 0 { Look::Medieval } else { Look::Classic };
                        if w.vault {
                            vault(m, c, inner[0], inner[2], inner[1], inner[3], bays, z + high * 0.45, z + high - 0.12);
                        }
                        let v = ways.iter().map(|x| (false, 0.0, *x, 1.1)).collect();
                        let mut room = Room::new(inner, z, clear, [false, false, true, false], v, look);
                        furnish(m, name, &mut room, rng);
                    }
                }
            }
            if near && q.from > 0 {
                m.wall(Kind::Partition, c.trim, p2(r0, 0.0), p2(r0, DEEP - 0.45), z, high, 0.4, &[]);
            }
            for i in q.from..q.to {
                outside[i] = (id, w.lit, w.tall);
            }
        }
        // Halls look into the gallery above them, over a guard.
        if near {
            for i in 0..n {
                if !open[f][i] {
                    let x = a + step * (i as f64 + 0.5);
                    doors.push(Open { u: x - x0, w: step - 1.2, sill: 0.0, head: 3.3, top: if c.arch == 4 { Top::Flat } else { Top::Round }, fill: Fill::Void });
                    m.rail(c.metal, p2(x - step / 2.0 + 0.6, 0.0), p2(x + step / 2.0 - 0.6, 0.0), z, 1.07, 0.14);
                }
            }
            for i in 1..doors.len() {
                let mut j = i;
                while j > 0 && doors[j - 1].u > doors[j].u {
                    doors.swap(j - 1, j);
                    j -= 1;
                }
            }
            let lift = x0 + SHAFT;
            let (mut lw, mut rw) = (Vec::new(), Vec::new());
            for o in doors.iter() {
                if o.u + x0 < lift {
                    lw.push(*o);
                } else {
                    rw.push(Open { u: o.u - (SHAFT + 2.42), ..*o });
                }
            }
            m.wall(Kind::Partition, Mat::Plaster, p2(x0, 0.0), p2(lift + 0.05, 0.0), z, clear, 0.3, &lw);
            m.wall(Kind::Partition, Mat::Plaster, p2(lift + 2.42, 0.0), p2(x1, 0.0), z, clear, 0.3, &rw);
            m.lift(lift + 0.06, 0.0, z - if f > 0 { SLAB } else { 0.0 }, RISE, false, f == 0);
            m.wall(Kind::Partition, Mat::Interior, p2(lift, 0.0), p2(lift, DEEP - 0.45), z, clear, 0.25, &[]);
            m.wall(Kind::Partition, Mat::Interior, p2(x1 - SHAFT, 0.0), p2(x1 - SHAFT, DEEP - 0.45), z, clear, 0.25, &[]);
            for (x, _) in [(a, 0), (b, 0)] {
                m.wall(Kind::Partition, Mat::Interior, p2(x, 0.0), p2(x, DEEP - 0.45), z, clear, 0.25, &[]);
            }
            for x in [x0, x1 - SHAFT] {
                m.wall(Kind::Partition, Mat::Interior, p2(x + 0.2, 6.4), p2(x + SHAFT - 0.1, 6.4), z, clear, 0.2, &[]);
                if !last {
                    m.exit_stair(x + 0.2, 0.18, z, RISE, 1.18, false);
                }
            }
            for k in 0..3 {
                m.bath(b + 0.25, 2.4 + 2.1 * k as f64, z);
            }
        }
        // Outside, seen from the land side, bay by bay from the east.
        m.tint = c.tint;
        let face = along(p2(x1, DEEP), p2(x0, DEEP));
        for (u0, u1) in [(0.0, x1 - b), (x1 - a, g.long)] {
            let l = along(face.flat(u0, 0.0), face.flat(u1, 0.0));
            m.wall(Kind::Wall, c.stone, l.flat(0.0, 0.0), l.flat(l.l, 0.0), z, RISE, 0.9, &[Open { u: l.l * 0.25, w: 0.5, sill: 1.5, head: 3.2, top: if c.arch == 4 { Top::Flat } else { Top::Round }, fill: Fill::Window(1, 2) }]);
            m.block(c.trim, &l, 0.0, l.l, 0.4, 0.61, z - 0.14, z + 0.1);
        }
        for i in 0..n {
            if !open[f][i] {
                continue;
            }
            let (id, lit, tall) = outside[i];
            let xe = a + step * (i + 1) as f64;
            let l = along(p2(xe, DEEP), p2(xe - step, DEEP));
            let h = if tall > 1 { 2.0 * RISE } else { RISE };
            let glass = bay(m, c, &l, z, h, lit, tall > 1 || i % 3 == 0 && f < 2, rng);
            if id < NONE {
                m.spaces[id].glazing += glass;
            }
        }
        // The court side: a cloister, or a gallery of plain glass.
        let l = along(p2(x0, -GALLERY), p2(x1, -GALLERY));
        let k = max(4.0, (g.long / 3.7 + 0.5).floor()) as usize;
        let w = g.long / k as f64;
        let mut lit = 0.0;
        if c.modern % 2 == 1 && f > 0 {
            m.el(Kind::CurtainWall, "glass gallery");
            m.block(Mat::Glass, &l, 0.0, g.long, -0.04, 0.0, z, z + RISE - 0.4);
            m.block(c.metal, &l, 0.0, g.long, -0.3, 0.12, z + RISE - 0.42, z + RISE);
            for i in 0..k * 2 + 1 {
                let u = g.long * i as f64 / (k * 2) as f64;
                m.block(c.metal, &l, max(0.0, u - 0.04), min(g.long, u + 0.04), -0.05, 0.2, z, z + RISE - 0.4);
            }
            lit = g.long * 4.0;
        } else {
            let mut o = Vec::new();
            for i in 0..k {
                let u = w * (i as f64 + 0.5);
                let entry = f == 0 && g.entry && size_of(u - g.long / 2.0) < w * 0.6;
                o.push(Open { u, w: if entry { 1.9 } else { w - 1.35 }, sill: if entry { 0.0 } else { 0.55 }, head: 3.8, top: top_of(c.arch), fill: if entry { Fill::Door } else { Fill::Window(3, 3) } });
                lit += (w - 1.35) * 2.6;
            }
            m.wall(Kind::Wall, c.stone, p2(x0, -GALLERY), p2(x1, -GALLERY), z, RISE, 0.7, &o);
            if near {
                for q in o.iter() {
                    m.archivolt(c.trim, p2(x0, -GALLERY), p2(x1, -GALLERY), z, q, 0.33, 0.46, 0.2);
                }
            }
            m.el(Kind::Ornament, "string course");
            m.block(c.trim, &l, 0.0, g.long, 0.3, 0.52, z - 0.14, z + 0.1);
            for i in 1..k {
                m.el(Kind::Wall, "buttress");
                m.block(c.stone, &l, w * i as f64 - 0.3, w * i as f64 + 0.3, 0.3, if f == 0 { 1.0 } else { 0.75 }, z, z + RISE);
            }
        }
        m.spaces[gallery].glazing = lit;
        if f == 0 && g.entry {
            for x in [-w / 2.0, w / 2.0] {
                way(m, gallery, OUTSIDE, if k % 2 == 0 { x } else { 0.0 }, -GALLERY, 1.9);
            }
        }
        // The free ends, with a window or a door to the gallery.
        for (i, end) in [(0, (p2(x0, DEEP), p2(x0, -GALLERY))), (1, (p2(x1, -GALLERY), p2(x1, DEEP)))] {
            if g.joined[i] {
                continue;
            }
            let full = DEEP + GALLERY;
            let u = if i == 0 { full - GALLERY / 2.0 } else { GALLERY / 2.0 };
            let mut o = vec![if f == 0 { Open { u, w: 1.2, sill: 0.0, head: 2.6, top: top_of(c.arch), fill: Fill::Door } } else { Open { u, w: 1.3, sill: 0.9, head: 3.6, top: top_of(c.arch), fill: Fill::Window(2, 3) } }];
            o.push(Open { u: if i == 0 { 4.0 } else { full - 4.0 }, w: 0.6, sill: 1.4, head: 3.3, top: if c.arch == 4 { Top::Flat } else { Top::Round }, fill: Fill::Window(1, 2) });
            m.wall(Kind::Wall, c.stone, end.0, end.1, z, RISE, 0.9, &o);
            let l = along(end.0, end.1);
            m.block(c.trim, &l, 0.0, l.l, 0.4, 0.61, z - 0.14, z + 0.1);
            if f == 0 {
                way(m, gallery, OUTSIDE, if i == 0 { x0 } else { x1 }, -GALLERY / 2.0, 1.2);
            }
        }
        m.tint = 0;
    }
    // The top: corbels and battlements, then a roof or a terrace.
    m.storey = g.floors as i32 - 1;
    let z = g.floors as f64 * RISE;
    m.tint = c.tint;
    let e = [p2(x0, -GALLERY), p2(x1, -GALLERY), p2(x1, DEEP), p2(x0, DEEP)];
    for i in 0..4 {
        let l = along(e[i], e[(i + 1) % 4]);
        m.el(Kind::Ornament, "corbel table");
        m.block(c.trim, &l, -0.7, l.l + 0.7, 0.2, 0.85, z - 0.3, z + 0.15);
        let k = (l.l / 1.1) as usize;
        if near {
            for j in 0..k + 1 {
                let u = l.l * j as f64 / k as f64;
                m.block(c.trim, &l, u - 0.14, u + 0.14, 0.3, 0.72, z - 0.75, z - 0.3);
            }
        }
        merlons(m, c.stone, e[i], e[(i + 1) % 4], z + 0.1, 0.62, 0.38);
    }
    m.check("guard.height", 1.9, 1.067, false);
    for i in 0..n + 1 {
        let q = p3(b - step * i as f64, DEEP + 0.55, z + 1.6);
        if i % 2 == 0 {
            pinnacle(m, c, q, 0.42, 4.4);
        }
    }
    m.tint = 0;
    let top;
    if c.flat {
        m.el(Kind::Roof, "roof terrace");
        m.cube(Mat::Paving, x0, -GALLERY, z - 0.05, x1, DEEP, z + 0.12);
        // The old roof carries a new garden and a pool of its own.
        m.el(Kind::Slab, "roof pool");
        m.cube(Mat::Whitewash, a, 1.2, z + 0.1, a + (b - a) * 0.45, DEEP - 1.6, z + 0.62);
        m.quad(Mat::Water, p3(a + 0.3, 1.5, z + 0.63), p3(a + (b - a) * 0.45 - 0.3, 1.5, z + 0.63), p3(a + (b - a) * 0.45 - 0.3, DEEP - 1.9, z + 0.63), p3(a + 0.3, DEEP - 1.9, z + 0.63));
        m.el(Kind::Slab, "roof pavilion");
        let (p0, p1) = (a + (b - a) * 0.58, b);
        m.cube(Mat::Whitewash, p0 - 0.8, 0.2, z + 3.1, p1 + 0.8, DEEP - 0.8, z + 3.4);
        m.el(Kind::CurtainWall, "roof pavilion");
        for (u, v) in [(p2(p0, 1.0), p2(p1, 1.0)), (p2(p1, 1.0), p2(p1, DEEP - 1.8)), (p2(p1, DEEP - 1.8), p2(p0, DEEP - 1.8)), (p2(p0, DEEP - 1.8), p2(p0, 1.0))] {
            let l = along(u, v);
            m.block(Mat::Glass, &l, 0.0, l.l, -0.04, 0.0, z + 0.12, z + 3.1);
            m.block(c.metal, &l, -0.06, 0.06, -0.06, 0.06, z + 0.12, z + 3.1);
        }
        top = z + 3.4;
    } else {
        let slope = 1.55;
        top = m.gable(c.roof, c.stone, x0 + 0.5, -GALLERY + 0.7, x1 - 0.5, DEEP - 0.7, z + 0.15, slope, 0.05, 0.25);
        // Dormers on both slopes, and spikes on the ridge.
        let half = (DEEP + GALLERY) / 2.0 - 0.7;
        let mid = (DEEP - GALLERY) / 2.0;
        for s in [-1.0, 1.0] {
            for i in 0..n {
                if i % 2 == 1 {
                    continue;
                }
                let x = a + step * (i as f64 + 0.5);
                let was = m.seat(x, mid, 0.0, if s > 0.0 { 2 } else { 0 });
                let (y0, zd) = (-half + 0.9, z + 0.15 + 0.9 * slope);
                m.tint = c.tint;
                m.wall(Kind::Wall, c.trim, p2(-1.0, y0), p2(1.0, y0), zd, 2.5, 0.25, &[Open { u: 1.0, w: 1.05, sill: 0.45, head: 2.2, top: top_of(c.arch), fill: Fill::Window(2, 2) }]);
                m.el(Kind::Wall, "dormer cheek");
                for q in [-1.0, 1.0] {
                    let (a, b, d) = (p3(q, y0, zd), p3(q, y0, zd + 2.5), p3(q, y0 + 2.5 / slope, zd + 2.5));
                    if q < 0.0 {
                        m.tri(c.trim, a, b, d);
                    } else {
                        m.tri(c.trim, a, d, b);
                    }
                }
                m.tint = 0;
                m.el(Kind::Roof, "dormer roof");
                let back = y0 + 5.0 / slope;
                let (p, l0, r0, l1, r1) = (p3(0.0, y0 - 0.25, zd + 5.2), p3(-1.25, y0 - 0.25, zd + 2.35), p3(1.25, y0 - 0.25, zd + 2.35), p3(-1.25, y0 + 2.4 / slope, zd + 2.35), p3(1.25, y0 + 2.4 / slope, zd + 2.35));
                let q = p3(0.0, back, zd + 5.2);
                m.quad(c.roof, l1, l0, p, q);
                m.quad(c.roof, r0, r1, q, p);
                m.tri(c.trim, p3(-1.1, y0 - 0.12, zd + 2.5), p3(1.1, y0 - 0.12, zd + 2.5), p3(0.0, y0 - 0.12, zd + 5.0));
                m.lathe(c.metal, 0.0, y0 - 0.2, &[(0.05, zd + 5.1), (0.12, zd + 5.5), (0.0, zd + 6.4)], 6, 0.0, TAU, 0);
                m.frame = was;
            }
        }
        m.el(Kind::Ornament, "ridge spikes");
        let k = (g.long / 1.8) as usize;
        for i in 0..k + 1 {
            let x = lerp(x0 + 0.9, x1 - 0.9, i as f64 / k as f64);
            let t = if i % 5 == 0 { 2.6 } else { 1.0 };
            m.lathe(c.metal, x, mid, &[(0.08, top - 0.2), (0.05, top + t * 0.4), (0.18, top + t * 0.5), (0.0, top + t)], 5, 0.0, TAU, 0);
        }
        m.el(Kind::Ornament, "chimney");
        m.tint = c.tint;
        for x in [x0 + 2.2, x1 - 2.0] {
            m.cube(c.stone, x - 0.7, mid + 1.8, z, x + 0.7, mid + 3.0, top + 1.6);
            for u in [-0.42, 0.0, 0.42] {
                m.drum(c.trim, x + u, mid + 2.4, 0.17, top + 1.6, top + 2.8, 8);
            }
        }
        m.tint = 0;
    }
    m.tint = was;
    (g.at.z + top, galleries)
}

/// A square tower at a corner, whose hall on each storey joins two galleries.
/// `doors` are the two walls with the doors: (side, place along it, gallery).
pub fn corner(m: &mut Model, c: &Coat, at: V3, half: V2, floors: usize, doors: &[(usize, f64, &Vec<usize>)]) -> f64 {
    m.place(at.x, at.y, at.z, 0.0);
    let e = [p2(-half.x, -half.y), p2(half.x, -half.y), p2(half.x, half.y), p2(-half.x, half.y)];
    let near = m.lod == 0;
    m.tint = c.tint;
    m.el(Kind::Footing, "plinth");
    m.cube(c.stone, -half.x - 0.8, -half.y - 0.8, -9.0, half.x + 0.8, half.y + 0.8, -0.02);
    let names = ["guard hall", "map room", "music room", "winter garden", "trophy room", "observatory", "gallery hall", "games room"];
    for f in 0..floors {
        m.storey = f as i32;
        let z = f as f64 * RISE;
        m.tint = 0;
        m.el(Kind::Slab, "floor slab");
        m.cube(Mat::Concrete, -half.x, -half.y, z - SLAB, half.x, half.y, z - 0.02);
        m.cube(if f % 2 == 0 { Mat::FloorStone } else { Mat::FloorWood }, -half.x, -half.y, z - 0.02, half.x, half.y, z);
        let joined = doors.iter().any(|d| f < d.2.len());
        if near && m.storeys.len() <= f && joined {
            m.storeys.push(Storey { level: at.z + z, height: RISE });
        }
        m.deck = Some((f as i32, m.base.z + at.z + z));
        let id = if joined { Some(m.space(names[(f + (at.x > 0.0) as usize * 3) % 8], -half.x + 0.4, -half.y + 0.4, half.x - 0.4, half.y - 0.4, RISE - SLAB, 4.65, true)) } else { None };
        let mut glass = 0.0;
        for i in 0..4 {
            let (a, b) = (e[i], e[(i + 1) % 4]);
            let l = along(a, b);
            let mut o = Vec::new();
            let mut blind = false;
            for d in doors.iter() {
                if d.0 == i && f < d.2.len() {
                    blind = true;
                    o.push(Open { u: d.1, w: 1.5, sill: 0.0, head: 2.7, top: top_of(c.arch), fill: Fill::Door });
                    if let Some(s) = id {
                        let q = l.flat(d.1, 0.0);
                        way(m, s, d.2[f], q.x, q.y, 1.5);
                    }
                }
            }
            if !blind {
                // The lights at the base are narrow, so they stand closer
                // together and reach lower: even a guard hall is a room where
                // people stay, and it needs its daylight.
                let k = max(2.0, (l.l / if f == 0 { 2.1 } else { 4.2 } + 0.4).floor()) as usize;
                for j in 0..k {
                    let q = Open { u: l.l * (j as f64 + 0.5) / k as f64, w: if f == 0 { 1.4 } else { 1.7 }, sill: if f == 0 { 1.2 } else { 0.7 }, head: 3.8, top: top_of(c.arch), fill: Fill::Window(if f == 0 { 2 } else { 3 }, 3) };
                    glass += q.w * (q.head - q.sill) * 0.82;
                    o.push(q);
                }
            }
            m.tint = c.tint;
            m.wall(Kind::Wall, c.stone, a, b, z, RISE, 0.9, &o);
            m.el(Kind::Ornament, "string course");
            m.block(c.trim, &l, -0.4, l.l + 0.4, 0.4, 0.66, z - 0.16, z + 0.12);
            if near && !blind {
                for q in o.iter() {
                    m.archivolt(c.trim, a, b, z, q, 0.42, 0.58, 0.2);
                }
            }
            m.tint = 0;
        }
        if let Some(s) = id {
            m.spaces[s].glazing = glass;
            if near {
                let h = RISE - SLAB;
                vault(m, c, -half.x + 0.5, half.x - 0.5, -half.y + 0.5, half.y - 0.5, 3, z + h * 0.42, z + h - 0.1);
                chandelier(m, 0.0, 0.0, z + h * 0.56, z + h - 0.3, 1.2);
                m.sofa(-2.6, -2.6, z, 2.4);
                m.sofa(0.6, 1.6, z, 2.4);
                m.table(-0.8, -0.6, z, 1.6, 1.0, 0);
            }
        }
    }
    let z = floors as f64 * RISE;
    m.tint = c.tint;
    for i in 0..4 {
        let l = along(e[i], e[(i + 1) % 4]);
        m.el(Kind::Ornament, "corbel table");
        m.block(c.trim, &l, -1.0, l.l + 1.0, 0.2, 1.1, z - 0.4, z + 0.2);
        let k = (l.l / 1.1) as usize;
        for j in 0..k + 1 {
            let u = l.l * j as f64 / k as f64;
            m.block(c.trim, &l, u - 0.16, u + 0.16, 0.3, 0.95, z - 1.1, z - 0.4);
        }
        merlons(m, c.stone, e[i], e[(i + 1) % 4], z + 0.2, 0.85, 0.42);
    }
    m.check("guard.height", 1.9, 1.067, false);
    m.tint = 0;
    let top = if c.flat {
        m.cube(Mat::Paving, -half.x, -half.y, z - 0.05, half.x, half.y, z + 0.15);
        z + 2.2
    } else {
        let t = m.hip(c.roof, -half.x + 1.0, -half.y + 1.0, half.x - 1.0, half.y - 1.0, z + 0.15, 2.7, 0.1);
        for s in [-1.0, 1.0] {
            m.lathe(c.metal, s * (half.x - half.y) * 0.95, 0.0, &[(0.18, t - 0.6), (0.3, t + 0.2), (0.08, t + 1.0), (0.0, t + 4.5)], 6, 0.0, TAU, 0);
        }
        t + 4.5
    };
    at.z + top
}
