//! A hundred moves a tower can make, in seven families. A design takes one
//! move from each family and two materials, so every combination is a design
//! and has a number of its own. The moves are rules over angle and height,
//! not drawings, and they multiply.

use crate::math::*;
use crate::model::Mat;

pub struct Move {
    pub id: &'static str,
    pub name: &'static str,
    /// How much it draws the eye: 0 quiet, 1 clear, 2 loud.
    pub loud: u8,
}

const fn mv(id: &'static str, name: &'static str, loud: u8) -> Move {
    Move { id, name, loud }
}

pub const PLAN: usize = 0;
pub const RISE: usize = 1;
pub const MOTION: usize = 2;
pub const CUT: usize = 3;
pub const JOIN: usize = 4;
pub const SKIN: usize = 5;
pub const CROWN: usize = 6;

pub const FAMILIES: [(&str, usize); 7] = [("Plan", 18), ("Rise", 14), ("Motion", 14), ("Cut", 12), ("Joining", 12), ("Skin", 18), ("Crown", 12)];

pub const MOVES: [Move; 100] = [
    // The outline of a floor.
    mv("square", "Square plan", 0), mv("bar", "Long bar plan", 0), mv("circle", "Round plan", 0), mv("ellipse", "Elliptical plan", 0),
    mv("squircle", "Soft square plan", 0), mv("triangle", "Triangular plan", 1), mv("pentagon", "Five-sided plan", 1), mv("hexagon", "Six-sided plan", 0),
    mv("octagon", "Eight-sided plan", 0), mv("trefoil", "Three-lobed plan", 1), mv("petals", "Petal plan", 1), mv("wye", "Three-winged plan", 2),
    mv("cross", "Cross plan", 1), mv("bean", "Bean plan", 1), mv("leaf", "Leaf plan", 1), mv("drop", "Drop plan", 1),
    mv("pinwheel", "Pinwheel plan", 1), mv("bundle", "Bundle of tubes", 2),
    // How the floor grows and shrinks on the way up.
    mv("prism", "Straight sides", 0), mv("taper", "Taper", 1), mv("bottle", "Bottle neck", 1), mv("hourglass", "Hourglass", 2),
    mv("gherkin", "Swelling middle", 1), mv("flare", "Wider at the top", 1), mv("setbacks", "Setbacks", 1), mv("pagoda", "Flaring tiers", 2),
    mv("bamboo", "Bamboo joints", 1), mv("ripple", "Swelling waves", 1), mv("needle", "Needle", 2), mv("shoulders", "Shoulders", 1),
    mv("bell", "Bell foot", 1), mv("drums", "Stacked drums", 1),
    // How the floors turn and travel on the way up.
    mv("upright", "Upright", 0), mv("turn", "Gentle twist", 1), mv("twist", "Full twist", 2), mv("ease", "Twist that settles", 1),
    mv("return", "Twist there and back", 1), mv("fan", "Turned blocks", 2), mv("sway", "S-curve", 2), mv("lean", "Lean", 1),
    mv("curl", "Corkscrew", 2), mv("bow", "Bow", 1), mv("snake", "Snake", 2), mv("coil", "Coiled ridges", 2),
    mv("shift", "Shifted boxes", 2), mv("wring", "Wrung waist", 2),
    // What is taken away.
    mv("whole", "Uncut", 0), mv("gardens", "Sky gardens", 1), mv("spiral-gardens", "Spiral of sky gardens", 1), mv("cleft", "Cleft", 1),
    mv("canyon", "Spiral canyon", 2), mv("waist", "Open waist", 1), mv("terraces", "Four heights of terrace", 1), mv("erosion", "Eroded corners", 2),
    mv("pixels", "Pixel terraces", 2), mv("raised", "Raised on columns", 1), mv("arches", "Arched foot", 1), mv("belts", "Garden belts", 1),
    // How towers join.
    mv("single", "One tower", 0), mv("skybridge", "Twins with a sky bridge", 1), mv("ladder", "Twins with many bridges", 1), mv("kiss", "Towers that touch", 2),
    mv("arch", "Towers joined in an arch", 2), mv("braid", "Two towers braided", 2), mv("triple-braid", "Three towers braided", 2), mv("skydeck", "Three towers under a sky deck", 2),
    mv("family", "Family of four heights", 1), mv("fork", "Forked tower", 2), mv("ring", "Tower through a ring", 2), mv("vines", "Twins joined by tubes", 2),
    // The skin.
    mv("glass", "Glass grid", 0), mv("fins", "Upright fins", 0), mv("wave-fins", "Waving fins", 1), mv("shelves", "Sun shelves", 0),
    mv("wave-shelves", "Waving sun shelves", 1), mv("balconies", "Balconies", 0), mv("wave-balconies", "Waving balconies", 2), mv("planted", "Planted balconies", 1),
    mv("braces", "Great braces", 1), mv("diagrid", "Diagonal grid", 1), mv("honeycomb", "Honeycomb", 2), mv("cells", "Irregular cells", 2),
    mv("ribs", "Spiral ribs", 1), mv("chequer", "Chequered panels", 1), mv("drift", "Drifting panels", 1), mv("deep", "Deep stone grid", 0),
    mv("pleats", "Pleated glass", 1), mv("scales", "Glass scales", 1),
    // The top.
    mv("garden", "Roof garden", 0), mv("slant", "Slanted crown", 1), mv("lantern", "Lantern", 1), mv("mast", "Mast", 0),
    mv("tips", "Stepped tip", 1), mv("dome", "Dome", 1), mv("horns", "Two horns", 2), mv("bloom", "Open petals", 2),
    mv("halo", "Halo", 2), mv("pergola", "Pergola", 0), mv("helix", "Spiral crown", 2), mv("point", "Pointed roof", 1),
];

pub const FRAMES: [Mat; 10] = [Mat::Whitewash, Mat::Limestone, Mat::Steel, Mat::Bronze, Mat::Concrete, Mat::ClayTile, Mat::DarkMetal, Mat::Granite, Mat::Timber, Mat::GlazedTile];
pub const METALS: [Mat; 5] = [Mat::Steel, Mat::Whitewash, Mat::Bronze, Mat::DarkMetal, Mat::Gold];

/// One move from each family.
pub type Pick = [usize; 7];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Design {
    pub pick: Pick,
    pub frame: usize,
    pub metal: usize,
}

/// Where a family starts in `MOVES`.
pub fn first(family: usize) -> usize {
    let mut n = 0;
    for f in 0..family {
        n += FAMILIES[f].1;
    }
    n
}

/// How many designs there are, before a seed varies their proportions.
pub fn count() -> u64 {
    let mut n = (FRAMES.len() * METALS.len()) as u64;
    for f in FAMILIES.iter() {
        n *= f.1 as u64;
    }
    n
}

/// The number of a design, from 1.
pub fn number(d: &Design) -> u64 {
    let mut n = (d.frame * METALS.len() + d.metal) as u64;
    for f in 0..7 {
        n = n * FAMILIES[f].1 as u64 + d.pick[f] as u64;
    }
    n + 1
}

/// The design with a number. Numbers past the last start again.
pub fn from_number(n: u64) -> Design {
    let mut n = (if n > 0 { n - 1 } else { 0 }) % count();
    let mut pick = [0; 7];
    for i in 0..7 {
        let f = 6 - i;
        pick[f] = (n % FAMILIES[f].1 as u64) as usize;
        n /= FAMILIES[f].1 as u64;
    }
    Design { pick, frame: n as usize / METALS.len(), metal: n as usize % METALS.len() }
}

/// What a request fixes; the rest is free.
#[derive(Clone, Copy)]
pub struct Lock {
    pub pick: [Option<usize>; 7],
    pub frame: Option<usize>,
    pub metal: Option<usize>,
}

pub const OPEN: Lock = Lock { pick: [None; 7], frame: None, metal: None };

/// Reads move names, material names and a design number, split by commas.
pub fn read(text: &str, base: Lock) -> Lock {
    let mut l = base;
    for word in text.split(',') {
        let word = word.trim();
        if let Ok(n) = word.parse::<u64>() {
            let d = from_number(n);
            for f in 0..7 {
                l.pick[f] = Some(d.pick[f]);
            }
            l.frame = Some(d.frame);
            l.metal = Some(d.metal);
        }
        for f in 0..7 {
            for i in 0..FAMILIES[f].1 {
                if MOVES[first(f) + i].id == word {
                    l.pick[f] = Some(i);
                }
            }
        }
        for i in 0..FRAMES.len() {
            if crate::model::mat_name(FRAMES[i]) == word {
                l.frame = Some(i);
            }
        }
    }
    l
}

/// Fixes one move by name.
pub fn with(base: Lock, id: &str) -> Lock {
    read(id, base)
}

pub fn is(d: &Design, family: usize, id: &str) -> bool {
    MOVES[first(family) + d.pick[family]].id == id
}

fn size(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// The distance from 0 round the circle, between minus and plus half a turn.
pub fn wrap(a: f64) -> f64 {
    let t = a / TAU + 0.5;
    (t - t.floor() - 0.5) * TAU
}

/// Where a ray from the middle leaves a box, or 0.
fn exit(c: f64, s: f64, b: [f64; 4]) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0e9);
    for (d, p, q) in [(c, b[0], b[2]), (s, b[1], b[3])] {
        if size(d) < 1e-9 {
            if p > 0.0 || q < 0.0 {
                return 0.0;
            }
        } else {
            let (u, v) = (p / d, q / d);
            lo = max(lo, min(u, v));
            hi = min(hi, max(u, v));
        }
    }
    if hi >= lo { hi } else { 0.0 }
}

fn polygon(n: f64, a: f64) -> f64 {
    let step = TAU / n;
    let u = a / step;
    cos(step / 2.0) / cos((u - u.floor() - 0.5) * step)
}

/// The edge of the floor at an angle, about 1 from the middle. `t` is the
/// height, which only the bundle of tubes needs; `k` holds free numbers.
pub fn outline(i: usize, a: f64, t: f64, k: &[f64; 12]) -> f64 {
    let (c, s) = (cos(a), sin(a));
    match i {
        0 => min(polygon(4.0, a - PI / 4.0) * 1.2, 1.12),
        1 => exit(c, s, [-1.32, -0.74, 1.32, 0.74]),
        2 => 1.0,
        3 => 1.0 / root(c * c / (1.3 * 1.3) + s * s / (0.78 * 0.78)),
        4 => 1.0 / root(root(c * c * c * c + s * s * s * s)),
        5 => min(polygon(3.0, a) * 1.5, 1.3),
        6 => min(polygon(5.0, a) * 1.15, 1.12),
        7 => polygon(6.0, a) * 1.08,
        8 => polygon(8.0, a) * 1.04,
        9 => 0.95 + 0.2 * cos(3.0 * a),
        10 => {
            let n = 5.0 + (k[0] * 3.99).floor();
            0.86 + 0.24 * size(cos(n * a / 2.0))
        }
        11 | 12 => {
            let (n, half, long) = if i == 11 { (3, 0.42, 1.25) } else { (4, 0.52, 1.2) };
            let mut r = 0.0;
            for q in 0..n {
                let b = a - q as f64 / n as f64 * TAU;
                r = max(r, exit(cos(b), sin(b), [-0.1, -half, long, half]));
            }
            r
        }
        13 => 0.92 + 0.26 * cos(2.0 * a) - 0.18 * s,
        14 => {
            // Two arcs that meet at the tips.
            let (d, r) = (0.72, 1.45);
            let u = size(s);
            root(d * d * u * u - d * d + r * r) - d * u
        }
        15 => {
            let u = (1.0 + c) / 2.0;
            0.76 + 0.6 * u * u * u
        }
        16 => {
            let u = a / TAU * 5.0;
            0.8 + 0.34 * (u - u.floor())
        }
        _ => {
            let mut r = exit(c, s, [-0.62, -0.62, 0.62, 0.62]);
            for (q, (x, y)) in [(0.52, 0.52), (-0.52, 0.52), (-0.52, -0.52), (0.52, -0.52)].iter().enumerate() {
                if t < 0.38 + 0.6 * k[1 + q] {
                    r = max(r, exit(c, s, [x - 0.46, y - 0.46, x + 0.46, y + 0.46]));
                }
            }
            r
        }
    }
}

/// Angles where the outline has a corner, which the points must hit.
pub fn corners(i: usize, k: &[f64; 12]) -> Vec<f64> {
    let mut out = Vec::new();
    let around = |n: usize, from: f64, out: &mut Vec<f64>| {
        for q in 0..n {
            out.push(from + q as f64 / n as f64 * TAU);
        }
    };
    match i {
        0 => {
            for e in [-0.2, 0.2] {
                around(4, PI / 4.0 + e, &mut out);
            }
        }
        1 => {
            for a in [0.5109, PI - 0.5109, PI + 0.5109, TAU - 0.5109] {
                out.push(a);
            }
        }
        5 => {
            for e in [-0.15, 0.15] {
                around(3, e, &mut out);
            }
        }
        6 => around(5, 0.0, &mut out),
        7 => around(6, 0.0, &mut out),
        8 => around(8, 0.0, &mut out),
        10 => {
            let n = 5 + (k[0] * 3.99) as usize;
            around(n, PI / n as f64, &mut out);
        }
        11 => {
            for e in [-0.3242, 0.3242, PI / 3.0] {
                around(3, e, &mut out);
            }
        }
        12 => {
            for e in [-0.4089, 0.4089, PI / 4.0] {
                around(4, e, &mut out);
            }
        }
        14 => around(2, 0.0, &mut out),
        16 => around(5, 0.0, &mut out),
        17 => {
            for e in [PI / 4.0, 0.0612, -0.0612] {
                around(4, e, &mut out);
            }
        }
        _ => {}
    }
    out
}

/// How wide the floor is at a height, as a share of the widest.
pub fn rise(i: usize, t: f64, k: &[f64; 12]) -> f64 {
    match i {
        0 => 1.0,
        1 => 1.0 - (0.3 + 0.2 * k[5]) * t,
        2 => 1.0 - (0.35 + 0.15 * k[5]) * smooth((t - 0.4) / 0.55),
        3 => 1.0 - (0.24 + 0.12 * k[5]) * sin(PI * limit(t * 1.05, 0.0, 1.0)),
        4 => 0.72 + 0.3 * sin(PI * (0.12 + 0.76 * t)) - 0.12 * t,
        5 => 0.72 + 0.34 * t * t,
        6 => {
            let n = 4.0 + (k[5] * 2.99).floor();
            1.0 - 0.56 * (t * n).floor() / n
        }
        7 => {
            let n = 6.0 + (k[5] * 3.99).floor();
            let u = t * n - (t * n).floor();
            (0.8 + 0.2 * u) * (1.0 - 0.28 * t)
        }
        8 => {
            let c = cos(PI * t * (5.0 + (k[5] * 2.99).floor()));
            1.0 - 0.16 * c * c * c * c * c * c - 0.12 * t
        }
        9 => 0.9 + 0.12 * sin(TAU * (2.0 + k[5]) * t + 1.0) - 0.08 * t,
        10 => 1.0 - 0.7 * t * root(t),
        11 => 1.0 - 0.24 * smooth((t - 0.5) / 0.06) - 0.24 * smooth((t - 0.8) / 0.05),
        12 => {
            let u = 1.0 - t;
            0.62 + 0.42 * u * u * u * u * u
        }
        _ => if (t * (7.0 + (k[5] * 3.99).floor())) as usize % 2 == 0 { 1.0 } else { 0.83 },
    }
}

/// How far the floor has turned at a height.
pub fn turned(i: usize, t: f64, level: f64, floors: f64, k: &[f64; 12]) -> f64 {
    let hand = if k[6] < 0.5 { -1.0 } else { 1.0 };
    hand * match i {
        1 => (0.7 + 0.5 * k[7]) * t,
        2 => (1.9 + 1.0 * k[7]) * t,
        3 => (1.4 + 0.8 * k[7]) * smooth(t),
        4 => (0.8 + 0.5 * k[7]) * sin(PI * t),
        5 => {
            let tier = 6.0 + (k[7] * 5.0).floor();
            (level / tier).floor() * (0.14 + 0.16 * k[8]) * min(1.0, 50.0 / floors)
        }
        13 => (1.6 + 1.0 * k[7]) * smooth((t - 0.25) / 0.5),
        _ => 0.0,
    }
}

/// How far the floor has travelled sideways, as a share of its radius.
pub fn travel(i: usize, t: f64, level: f64, k: &[f64; 12]) -> V2 {
    let a = k[8] * TAU;
    let (x, y) = match i {
        6 => (0.5 * sin(TAU * t), 0.16 * sin(PI * t)),
        7 => (0.75 * t, 0.0),
        8 => {
            let (w, g) = (TAU * (1.1 + 0.6 * k[7]), 0.42 * smooth(t * 2.2));
            (g * cos(w * t), g * sin(w * t) * if k[6] < 0.5 { -1.0 } else { 1.0 })
        }
        9 => (0.62 * sin(PI * t), 0.0),
        10 => (0.4 * sin(TAU * 1.75 * t) * min(1.0, 5.0 * t), 0.1 * sin(TAU * t)),
        12 => {
            let tier = 8.0 + (k[7] * 6.0).floor();
            let n = (level / tier).floor();
            let q = n * 2.4;
            if n < 1.0 { (0.0, 0.0) } else { (0.24 * cos(q), 0.24 * sin(q)) }
        }
        _ => (0.0, 0.0),
    };
    p2(x * cos(a) - y * sin(a), x * sin(a) + y * cos(a))
}

/// Extra swelling that depends on angle and height together.
pub fn ridges(i: usize, a: f64, t: f64, k: &[f64; 12]) -> f64 {
    match i {
        11 => {
            let n = 3.0 + (k[7] * 3.99).floor();
            1.0 + 0.11 * sin(n * a + (4.0 + 4.0 * k[8]) * t)
        }
        13 => {
            let u = (t - 0.5) / 0.3;
            1.0 - 0.24 * max(0.0, 1.0 - u * u)
        }
        _ => 1.0,
    }
}

/// A smooth hollow: 1 in the middle of `half`, 0 at its edge.
fn dip(d: f64, half: f64) -> f64 {
    let u = 1.0 - d * d / (half * half);
    if u > 0.0 { root(u) } else { 0.0 }
}

/// What is left of the radius after cutting. 0 leaves the core alone.
pub fn cut(i: usize, a: f64, t: f64, level: f64, floors: f64, k: &[f64; 12], seed: u64) -> f64 {
    let dice = |x: usize, y: usize| -> f64 { Rng::new(seed ^ (x as u64 * 7919 + y as u64 * 104729 + 17)).unit() };
    match i {
        1 | 2 => {
            let n = (floors / if i == 1 { 7.0 } else { 6.0 }) as usize;
            let mut left = 1.0;
            for q in 0..n {
                let at = if i == 1 { dice(q, 1) * TAU } else { q as f64 * 0.85 + k[9] * TAU };
                let from = 5.0 + if i == 1 { dice(q, 2) * (floors - 12.0) } else { q as f64 * 6.0 };
                let high = 3.0 + (dice(q, 3) * 3.0).floor();
                if level >= from.floor() && level < from.floor() + high && level < floors - 2.0 && size(wrap(a - at)) < 0.2 + 0.22 * dice(q, 4) {
                    left = 0.72;
                }
            }
            left
        }
        3 => if t > 0.05 { 1.0 - 0.36 * dip(wrap(a - k[9] * TAU), 0.24) } else { 1.0 },
        4 => 1.0 - 0.3 * dip(wrap(a - k[9] * TAU - (1.6 + 1.4 * k[10]) * t), 0.62) * smooth(t * 12.0),
        5 => if t > 0.56 && t < 0.56 + 4.0 / floors { 0.5 } else { 1.0 },
        6 => {
            let q = ((a / TAU - (a / TAU).floor()) * 4.0) as usize % 4;
            let order = [[0, 2, 1, 3], [1, 0, 3, 2], [3, 1, 2, 0], [2, 3, 0, 1]][(k[9] * 3.99) as usize];
            let top = 0.42 + 0.18 * order[q] as f64;
            if t < top { 1.0 } else { 0.68 }
        }
        7 => {
            let step = (level / 5.0).floor() * 5.0 / floors;
            let u = size(wrap(4.0 * a - PI)) / 4.0;
            if u < 0.08 + 0.3 * step { 1.0 - 0.32 * step - 0.05 } else { 1.0 }
        }
        8 => {
            let x = ((a / TAU - (a / TAU).floor()) * 14.0) as usize;
            if level > 3.0 && dice(x, (level / 3.0) as usize) < 0.1 + 0.34 * t { 0.84 } else { 1.0 }
        }
        9 => if level < 4.0 + (k[9] * 3.0).floor() { 0.0 } else { 1.0 },
        10 => {
            let c = size(sin(a + k[9] * PI));
            if level < 9.0 * (c - 0.45) / 0.55 { 0.4 } else { 1.0 }
        }
        11 => {
            let n = 9.0 + (k[9] * 6.0).floor();
            if level > 2.0 && level - (level / n).floor() * n >= n - 1.0 { 0.86 } else { 1.0 }
        }
        _ => 1.0,
    }
}

/// How well the parts go together: one or two strong moves, the rest quiet,
/// and no moves that hide each other.
pub fn harmony(d: &Design) -> f64 {
    let mut loud = 0;
    for f in 0..7 {
        loud += MOVES[first(f) + d.pick[f]].loud as usize;
    }
    let mut s = [-4.0, -1.0, 1.0, 3.0, 4.2, 4.2, 3.0, 1.0, -1.5, -4.0, -7.0, -10.0, -13.0, -16.0, -19.0][loud];
    let p = &d.pick;
    let (move_, cut_, join) = (p[MOTION], p[CUT], p[JOIN]);
    // A turning tower needs a plan that shows it turn.
    if [1, 2, 3, 4, 5, 13].contains(&move_) && (p[PLAN] == 2 || p[PLAN] == 8) {
        s -= 5.0;
    }
    // Two moves for the same thing.
    if move_ == 12 && [6, 7, 13].contains(&p[RISE]) || move_ == 11 && [9, 10, 16].contains(&p[PLAN]) {
        s -= 3.0;
    }
    if cut_ >= 6 && cut_ <= 8 && [6, 7, 8, 13].contains(&p[RISE]) {
        s -= 3.0;
    }
    // Joined towers travel together already.
    if join > 2 && join != 8 && join != 10 && move_ >= 5 {
        s -= 4.0;
    }
    // Nets and pleats want a skin without many cuts.
    if (p[SKIN] >= 8 && p[SKIN] <= 12) && [1, 2, 6, 7, 8, 11].contains(&cut_) {
        s -= 4.0;
    }
    if p[CROWN] >= 4 && [3, 4, 5].contains(&(p[RISE])) == false && p[RISE] == 5 && p[CROWN] == 11 {
        s -= 2.0;
    }
    if d.frame == d.metal && FRAMES[d.frame] == METALS[d.metal] {
        s -= 0.5;
    }
    s
}

/// Draws a design that keeps to the lock.
pub fn draw(l: &Lock, homes: bool, rng: &mut Rng) -> Design {
    let mut pick = [0; 7];
    for f in 0..7 {
        let mut any = rng.below(FAMILIES[f].1);
        // Half of all towers stand alone, and few wear a pointed hat.
        if f == JOIN && rng.chance(0.5) || f == CROWN && any == 11 && rng.chance(0.6) {
            any = 0;
        }
        pick[f] = l.pick[f].unwrap_or(any);
        // Homes want somewhere to sit outside.
        if f == SKIN && homes && l.pick[f].is_none() && rng.chance(0.6) {
            pick[f] = 5 + rng.below(3);
        }
    }
    let (a, b) = (rng.below(FRAMES.len()), rng.below(METALS.len()));
    Design { pick, frame: l.frame.unwrap_or(a), metal: l.metal.unwrap_or(b) }
}
