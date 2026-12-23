//! The grounds of a villa: arrival, boundary, gates, pool, guest houses,
//! gardens, courts and the systems that serve them. Each part is placed where
//! it fits best around the house that stands, and paths then find their way
//! between the doors.

use crate::grammar::{Grammar, Move};
use crate::home;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::Style;
use crate::shell::*;
use crate::site::{self, Field, Site};
use crate::space::panel;

const ARRIVALS: &[Move] = &[("avenue", "Avenue of trees", 0), ("round-court", "Turning circle", 0), ("forecourt", "Paved forecourt", 0), ("winding-drive", "Winding drive", 0), ("carriage-loop", "In and out drive", 1), ("quiet-drive", "Drive along the side", 0)];
const LINES: &[Move] = &[("hedge-line", "Clipped hedge", 0), ("stone-line", "Stone wall", 0), ("board-line", "Timber boards", 0), ("rail-line", "Iron railings", 0), ("white-line", "White wall", 0), ("post-line", "Post and rail", 0)];
const GATES: &[Move] = &[("swing-gate", "Pair of swing gates", 0), ("sliding-gate", "Sliding gate", 0), ("timber-gate", "Timber gate", 0), ("lodge-gate", "Gate with a lodge", 1), ("arch-gate", "Gate under an arch", 1), ("canopy-gate", "Gate under a flying roof", 1)];
const POOLS: &[Move] = &[("lap-pool", "Lap pool", 0), ("wide-pool", "Wide pool", 0), ("ell-pool", "L-shaped pool", 0), ("round-pool", "Round pool", 1), ("terrace-pool", "Raised pool with a spill edge", 1), ("natural-pool", "Natural swimming pond", 1), ("spa-pool", "Pool with a hot tub", 0), ("no-pool", "No pool", 0)];
const GUESTS: &[Move] = &[("one-guest", "Guest house", 0), ("two-guests", "Two guest houses", 0), ("guest-row", "Row of three cabins", 1), ("pool-house", "Pool house", 0), ("guest-studio", "Guest house and studio", 0), ("hamlet", "Guest house, studio and pool house", 1)];
const GARDENS: &[Move] = &[("parterre", "Parterre", 1), ("open-lawn", "Open lawn", 0), ("orchard", "Orchard", 0), ("meadow", "Flower meadow", 0), ("kitchen-garden", "Kitchen garden and greenhouse", 0), ("gravel-garden", "Gravel and stones", 1), ("grove", "Grove", 0)];
const COURTS: &[Move] = &[("tennis", "Tennis or padel", 0), ("boules", "Boules", 0), ("fire-pit", "Sunken fire pit", 0), ("ball-court", "Ball court", 0), ("sauna", "Sauna and plunge tub", 0), ("playground", "Playground", 0), ("no-court", "Nothing more", 0)];
const SYSTEMS: &[Move] = &[("solar-field", "Solar field", 0), ("solar-port", "Solar car port", 0), ("rain-tanks", "Rainwater tanks", 0), ("reed-bed", "Reed bed for waste water", 0), ("wind-mast", "Small wind turbine", 1), ("borehole", "Well and pump house", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "estate", name: "Grounds of an estate",
    families: &[("Arrival", ARRIVALS), ("Boundary", LINES), ("Gate", GATES), ("Pool", POOLS), ("Guests", GUESTS), ("Garden", GARDENS), ("Court", COURTS), ("Systems", SYSTEMS)],
};

/// What stands on the land: middle, half sizes and quarter turns.
#[derive(Clone, Copy)]
struct Lot {
    x: f64,
    y: f64,
    w: f64,
    d: f64,
}

struct Land {
    west: f64,
    east: f64,
    south: f64,
    north: f64,
    taken: Vec<Lot>,
    ways: Vec<(Vec<V2>, f64)>,
}

impl Land {
    fn clear(&self, l: &Lot, gap: f64) -> bool {
        if l.x - l.w < self.west + 2.4 || l.x + l.w > self.east - 2.4 || l.y - l.d < self.south + 3.0 || l.y + l.d > self.north - 2.4 {
            return false;
        }
        for t in self.taken.iter() {
            let (dx, dy) = (if l.x > t.x { l.x - t.x } else { t.x - l.x }, if l.y > t.y { l.y - t.y } else { t.y - l.y });
            if dx < l.w + t.w + gap && dy < l.d + t.d + gap {
                return false;
            }
        }
        for (line, h) in self.ways.iter() {
            for i in 0..5 {
                for j in 0..5 {
                    let p = p2(l.x + l.w * (i as f64 / 2.0 - 1.0), l.y + l.d * (j as f64 / 2.0 - 1.0));
                    if site::off(line, p) < h + 1.6 {
                        return false;
                    }
                }
            }
        }
        true
    }
    /// The best place for something of a size, tried many times.
    fn find(&mut self, w: f64, d: f64, gap: f64, turn: bool, like: &dyn Fn(V2) -> f64, rng: &mut Rng) -> Option<Lot> {
        let mut best = None;
        let mut top = -1.0e9;
        for _ in 0..700 {
            let (w, d) = if turn && rng.chance(0.5) { (d, w) } else { (w, d) };
            let l = Lot { x: rng.range(self.west, self.east), y: rng.range(self.south, self.north), w, d };
            let s = like(p2(l.x, l.y)) + rng.range(0.0, 1.5);
            if s > top && self.clear(&l, gap) {
                top = s;
                best = Some(l);
            }
        }
        if let Some(l) = best {
            self.taken.push(l);
        }
        best
    }
}

fn ribbon(m: &mut Model, mat: Mat, line: &Vec<V2>, half: f64, z: f64, kerb: bool) {
    let mut at = Vec::new();
    for p in line.iter() {
        if at.is_empty() || dist2(p2((at[at.len() - 1] as V3).x, (at[at.len() - 1] as V3).y), *p) > 0.05 {
            at.push(p3(p.x, p.y, z));
        }
    }
    if at.len() < 2 {
        return;
    }
    let s = Spine::new(at, &|_| p3(0.0, 0.0, 1.0));
    sweep(m, mat, &s, &|_| slab(-half, -0.12, half, 0.0), 0);
    if kerb {
        for e in [-1.0, 1.0] {
            sweep(m, Mat::Granite, &s, &|_| slab(e * half - 0.06, -0.12, e * half + 0.06, 0.03), 0);
        }
    }
}

/// Lights at knee height along a way.
fn lights(m: &mut Model, line: &Vec<V2>, half: f64, clear: &dyn Fn(V2) -> bool) {
    let mut left = 2.0;
    let mut e = 1.0;
    for i in 1..line.len() {
        let (a, b) = (line[i - 1], line[i]);
        let d = dist2(a, b);
        left -= d;
        if left > 0.0 || d < 1e-6 {
            continue;
        }
        left = 5.5;
        e = -e;
        let (x, y) = (b.x - (b.y - a.y) / d * e * (half + 0.35), b.y + (b.x - a.x) / d * e * (half + 0.35));
        if !clear(p2(x, y)) {
            continue;
        }
        m.el(Kind::Furniture, "path light");
        m.drum(Mat::DarkMetal, x, y, 0.045, 0.0, 0.52, 8);
        m.drum(Mat::Lamp, x, y, 0.04, 0.52, 0.58, 8);
        m.drum(Mat::DarkMetal, x, y, 0.055, 0.58, 0.6, 8);
    }
}

/// One stretch of the boundary.
fn fence(m: &mut Model, sort: usize, a: V2, b: V2, h: f64, rng: &mut Rng) {
    let whole = along(a, b);
    let n = max(1.0, (whole.l / 2.4).floor());
    for i in 0..n as usize {
        let (p, q) = (whole.flat(whole.l * i as f64 / n, 0.0), whole.flat(whole.l * (i + 1) as f64 / n, 0.0));
        let l = along(p, q);
        match sort {
            0 => {
                m.el(Kind::Tree, "hedge");
                let was = m.frame;
                m.frame = Frame { x: p.x, y: p.y, z: 0.0, c: (q.x - p.x) / l.l, s: (q.y - p.y) / l.l };
                m.shrub([-0.04, -0.4, l.l + 0.04, 0.4], 0.0, h, 0.05, None, rng);
                m.frame = was;
            }
            1 | 4 => {
                m.el(Kind::Wall, "garden wall");
                m.block(if sort == 1 { Mat::Stone } else { Mat::Whitewash }, &l, 0.0, l.l, -0.15, 0.15, -0.1, h * 0.95);
                m.block(if sort == 1 { Mat::Limestone } else { Mat::ClayTile }, &l, 0.0, l.l, -0.2, 0.2, h * 0.95, h * 0.95 + 0.07);
            }
            2 => {
                m.el(Kind::Railing, "fence");
                m.block(Mat::DarkTimber, &l, -0.06, 0.06, -0.06, 0.06, -0.1, h + 0.05);
                for j in 0..(h / 0.14) as usize {
                    let z = 0.06 + j as f64 * 0.14;
                    m.block(Mat::Timber, &l, 0.0, l.l, 0.05, 0.075, z, z + 0.12);
                }
            }
            3 => {
                m.el(Kind::Railing, "railings");
                m.block(Mat::Limestone, &l, 0.0, l.l, -0.16, 0.16, -0.1, 0.35);
                m.block(Mat::DarkMetal, &l, -0.035, 0.035, -0.035, 0.035, 0.0, h + 0.1);
                m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.02, 0.02, h - 0.12, h - 0.08);
                for j in 0..(l.l / 0.13) as usize {
                    let u = 0.13 * (j as f64 + 0.5);
                    m.block(Mat::DarkMetal, &l, u - 0.009, u + 0.009, -0.009, 0.009, 0.35, h);
                }
            }
            _ => {
                m.el(Kind::Railing, "post and rail");
                m.block(Mat::Oak, &l, -0.07, 0.07, -0.07, 0.07, -0.1, min(h, 1.3));
                for z in [0.35, 0.72, 1.08] {
                    m.block(Mat::Oak, &l, 0.0, l.l, -0.03, 0.03, z, z + 0.11);
                }
            }
        }
    }
}

/// The gate across a drive at `at`, whose fence runs along x.
fn gate(m: &mut Model, sort: usize, at: V2, w: f64, wall: Mat, rng: &mut Rng) {
    m.el(Kind::Column, "gate piers");
    let pier = if sort == 2 { Mat::Oak } else { wall };
    let k = if sort == 2 { 0.12 } else { 0.32 };
    let high = if sort == 4 { 4.2 } else { 2.1 };
    for e in [-1.0, 1.0] {
        let x = at.x + e * (w + k);
        m.cube(pier, x - k, at.y - k, -0.1, x + k, at.y + k, high);
        if sort != 4 {
            m.cube(Mat::Limestone, x - k - 0.06, at.y - k - 0.06, high, x + k + 0.06, at.y + k + 0.06, high + 0.1);
            m.cube(Mat::Lamp, x - 0.09, at.y - 0.09, high + 0.1, x + 0.09, at.y + 0.09, high + 0.34);
        }
    }
    m.el(Kind::Door, "gate");
    let metal = |m: &mut Model, a: V2, b: V2| {
        let l = along(a, b);
        m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.03, 0.03, 0.1, 0.18);
        m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.03, 0.03, 1.55, 1.63);
        for j in 0..(l.l / 0.12) as usize {
            let u = 0.12 * (j as f64 + 0.5);
            m.block(Mat::DarkMetal, &l, u - 0.012, u + 0.012, -0.012, 0.012, 0.18, 1.62 + 0.25 * sin(PI * u / l.l));
        }
    };
    match sort {
        1 | 5 => {
            // Slid half open, behind the fence.
            let l = along(p2(at.x - w * 1.9, at.y + 0.5), p2(at.x + w * 0.1, at.y + 0.5));
            m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.04, 0.04, 0.08, 0.16);
            for j in 0..11 {
                let z = 0.2 + j as f64 * 0.145;
                m.block(if sort == 1 { Mat::Timber } else { Mat::DarkMetal }, &l, 0.0, l.l, -0.025, 0.025, z, z + 0.115);
            }
        }
        2 => {
            for e in [-1.0, 1.0] {
                let (a, b) = (p2(at.x + e * w, at.y), p2(at.x + e * w * 0.45, at.y + w * 0.84));
                let l = along(a, b);
                for z in [0.2, 0.48, 0.76, 1.04, 1.3] {
                    m.block(Mat::Oak, &l, 0.0, l.l, -0.025, 0.025, z, z + 0.1);
                }
                m.bar(Mat::Oak, l.at(0.05, 0.0, 0.25), l.at(l.l - 0.05, 0.0, 1.32), 0.06, 0.1);
            }
        }
        _ => {
            for e in [-1.0, 1.0] {
                metal(m, p2(at.x + e * w, at.y), p2(at.x + e * w * 0.4, at.y + w * 0.8));
            }
        }
    }
    if sort == 4 {
        m.el(Kind::Wall, "gate arch");
        let o = void(w + 0.64, w * 2.0, 0.0, 3.0, Top::Round);
        m.wall(Kind::Wall, wall, p2(at.x - w - 0.64, at.y), p2(at.x + w + 0.64, at.y), 0.0, w + 3.9, 0.62, &[o]);
        m.cube(Mat::Limestone, at.x - w - 0.8, at.y - 0.45, w + 3.9, at.x + w + 0.8, at.y + 0.45, w + 4.1);
    } else if sort == 5 {
        m.el(Kind::Roof, "gate roof");
        m.cube(Mat::DarkMetal, at.x - w - 2.0, at.y - 1.9, 3.2, at.x + w + 1.2, at.y + 1.9, 3.42);
        m.cube(Mat::Timber, at.x - w - 1.9, at.y - 1.8, 3.14, at.x + w + 1.1, at.y + 1.8, 3.2);
        for (x, y) in [(-w - 1.4, -1.3), (-w - 1.4, 1.3), (w + 0.7, -1.3), (w + 0.7, 1.3)] {
            m.drum(Mat::DarkMetal, at.x + x, at.y + y, 0.07, 0.0, 3.2, 12);
        }
    } else if sort == 3 {
        m.el(Kind::Wall, "gate lodge");
        let (x, y) = (at.x + w + 3.4, at.y + 2.6);
        let (a, b) = (2.1, 1.9);
        let c = [p2(x - a, y - b), p2(x + a, y - b), p2(x + a, y + b), p2(x - a, y + b)];
        for i in 0..4 {
            let long = dist2(c[i], c[(i + 1) % 4]);
            let o = if i == 3 { door(long * 0.5, 0.95, 2.1) } else { window(long * 0.5, long * 0.45, 0.9, 2.2) };
            m.wall(Kind::Wall, wall, c[i], c[(i + 1) % 4], 0.0, 2.8, 0.25, &[o]);
        }
        m.hip(Mat::Slate, x - a, y - b, x + a, y + b, 2.8, 0.8, 0.45);
    }
    let _ = rng;
}

/// A sun bed, headed north.
fn lounger(m: &mut Model, x: f64, y: f64, turn: f64) {
    let f = m.frame;
    m.place(x, y, 0.05, turn);
    m.el(Kind::Furniture, "sun bed");
    m.cube(Mat::Oak, -0.35, -1.0, 0.2, 0.35, 0.9, 0.27);
    m.cube(Mat::Linen, -0.32, -0.95, 0.27, 0.32, 0.25, 0.36);
    m.hexa(Mat::Linen, [p3(-0.32, 0.25, 0.27), p3(0.32, 0.25, 0.27), p3(0.32, 0.36, 0.27), p3(-0.32, 0.36, 0.27), p3(-0.32, 0.78, 0.72), p3(0.32, 0.78, 0.72), p3(0.32, 0.88, 0.68), p3(-0.32, 0.88, 0.68)]);
    for (a, b) in [(-0.3, -0.9), (0.3, -0.9), (-0.3, 0.8), (0.3, 0.8)] {
        m.cube(Mat::Oak, a - 0.03, b - 0.03, 0.0, a + 0.03, b + 0.03, 0.2);
    }
    m.frame = f;
}

fn parasol(m: &mut Model, x: f64, y: f64) {
    m.el(Kind::Furniture, "parasol");
    m.drum(Mat::Granite, x, y, 0.28, 0.05, 0.13, 16);
    m.drum(Mat::Oak, x, y, 0.028, 0.1, 2.6, 8);
    for i in 0..8 {
        let (a, b) = (i as f64 / 8.0 * TAU, (i + 1) as f64 / 8.0 * TAU);
        let (p, q, t) = (p3(x + 1.5 * cos(a), y + 1.5 * sin(a), 2.15), p3(x + 1.5 * cos(b), y + 1.5 * sin(b), 2.15), p3(x, y, 2.62));
        m.tri(Mat::Linen, p, q, t);
        m.tri(Mat::Linen, q, p, t);
    }
}

/// The pool, its paving, its barrier and what stands around it. Draws the
/// ground of its lot, with the hole.
fn pool(m: &mut Model, l: &Lot, sort: usize, slab_: Mat, rng: &mut Rng) {
    let raised = if sort == 4 { 0.55 } else { 0.0 };
    let (a, b) = (l.w - 2.9, l.d - 2.9);
    let (wide, long) = (min(a, b), max(a, b));
    let flip = b > a;
    let wob = rng.range(0.0, TAU);
    let water = |x: f64, y: f64| -> f64 {
        let (u, v) = if flip { (y - l.y, x - l.x) } else { (x - l.x, y - l.y) };
        let (p, q) = (if u < 0.0 { -u } else { u }, if v < 0.0 { -v } else { v });
        match sort {
            2 => max(min(long - p, min(v + wide, -wide * 0.1 - v)), min(min(u + long, -long * 0.25 - u), wide - q)),
            3 => wide - root(u * u + v * v),
            5 => {
                let r = root(u * u + v * v) + 1e-9;
                let (c, s) = (u / r, v / r);
                long * wide / root(wide * wide * c * c + long * long * s * s) * (0.86 + 0.09 * cos(3.0 * angle(s, c) + wob) + 0.05 * cos(5.0 * angle(s, c))) - r
            }
            _ => min(long - p, wide - q),
        }
    };
    let step = 0.25;
    let blank = Field { x: l.x - l.w, y: l.y - l.d, step, n: (2.0 * l.w / step) as usize + 1, m: (2.0 * l.d / step) as usize + 1, v: Vec::new() };
    let field = |g: &dyn Fn(f64, f64) -> f64| -> Field {
        let mut f = blank.clone();
        for j in 0..f.m {
            for i in 0..f.n {
                let p = f.spot(i, j);
                f.v.push(g(p.x, p.y));
            }
        }
        f
    };
    let wild = sort == 5;
    m.el(Kind::Terrain, "pool");
    let basin = field(&water);
    let floor = if wild { -1.1 } else { -1.45 + raised };
    let rim = site::fill(m, if wild { Mat::Earth } else { Mat::Tile }, &basin, floor);
    for (p, q) in rim.iter() {
        m.quad(if wild { Mat::Stone } else { Mat::Tile }, p3(q.x, q.y, floor), p3(p.x, p.y, floor), p3(p.x, p.y, 0.04 + raised), p3(q.x, q.y, 0.04 + raised));
    }
    site::fill(m, Mat::Water, &basin, raised - if sort == 4 { 0.0 } else { 0.08 });
    m.el(Kind::Terrain, "pool terrace");
    let deck = field(&|x, y| -water(x, y));
    site::fill(m, if wild { Mat::Grass } else { slab_ }, &deck, 0.03);
    if raised > 0.0 || wild {
        let ring = field(&|x, y| min(water(x, y) + 0.34, -water(x, y)));
        let rim = site::fill(m, if wild { Mat::Stone } else { Mat::Limestone }, &ring, raised + 0.05);
        for (p, q) in rim.iter() {
            m.quad(if wild { Mat::Stone } else { slab_ }, p3(p.x, p.y, 0.0), p3(q.x, q.y, 0.0), p3(q.x, q.y, raised + 0.05), p3(p.x, p.y, raised + 0.05));
        }
    }
    if wild {
        for _ in 0..90 {
            let (x, y) = (l.x + rng.range(-l.w, l.w), l.y + rng.range(-l.d, l.d));
            let w = water(x, y);
            if w < 0.3 && w > -1.1 {
                m.el(Kind::Tree, "reeds");
                m.tuft(x, y, -0.1, rng.range(0.7, 1.5), 40, Mat::Leaf, rng);
            }
        }
        m.el(Kind::Slab, "jetty");
        m.cube(Mat::Timber, l.x - 0.8, l.y - l.d + 0.3, 0.16, l.x + 0.8, l.y - l.d * 0.35, 0.24);
    } else {
        m.el(Kind::Ornament, "pool ladder");
        let e = if flip { p2(l.x - wide + 0.1, l.y + long * 0.6) } else { p2(l.x + long * 0.6, l.y - wide + 0.1) };
        if sort != 3 && sort != 2 {
            for q in [-0.25, 0.25] {
                let o = if flip { p2(e.x, e.y + q) } else { p2(e.x + q, e.y) };
                m.limb(Mat::Chrome, p3(o.x, o.y, floor + 0.4), p3(o.x, o.y, raised + 0.8), 0.022, 0.022, 8);
            }
        }
        let n = 2 + rng.below(3);
        for i in 0..n {
            let t = (i as f64 - (n as f64 - 1.0) * 0.5) * 1.35;
            if flip { lounger(m, l.x + wide + 1.4, l.y + t, PI * 0.5) } else { lounger(m, l.x + t, l.y + wide + 1.4, 0.0) }
        }
        let t = n as f64 * 0.72 + 1.0;
        if flip { parasol(m, l.x + wide + 1.6, l.y + t) } else { parasol(m, l.x + t, l.y + wide + 1.6) }
        if sort == 6 {
            m.el(Kind::Terrain, "hot tub");
            let o = if flip { p2(l.x, l.y - long - 1.5) } else { p2(l.x - long - 1.5, l.y) };
            m.tube(Mat::Timber, o.x, o.y, 0.95, 1.15, 0.0, 0.75, 32, 0.0, TAU);
            m.drum(Mat::Water, o.x, o.y, 0.95, 0.1, 0.62, 32);
        }
    }
    // A barrier that a small child cannot pass, with a gate.
    let high = 1.25;
    m.el(Kind::Railing, "pool barrier");
    let c = [p2(l.x - l.w, l.y - l.d), p2(l.x + l.w, l.y - l.d), p2(l.x + l.w, l.y + l.d), p2(l.x - l.w, l.y + l.d)];
    for i in 0..4 {
        let line = along(c[i], c[(i + 1) % 4]);
        let n = max(2.0, (line.l / 1.6).floor());
        for k in 0..n as usize {
            let (u, v) = (line.l * k as f64 / n, line.l * (k + 1) as f64 / n);
            let way = i == 0 && k == n as usize / 2;
            m.block(Mat::Glass, &line, u + 0.03, v - 0.03, -0.008, 0.008, 0.06, high);
            m.block(Mat::Chrome, &line, u - 0.02, u + 0.02, -0.02, 0.02, 0.0, high);
            if way {
                m.block(Mat::Chrome, &line, u + 0.03, v - 0.03, -0.014, 0.014, high - 0.03, high);
                m.block(Mat::Chrome, &line, v - 0.16, v - 0.08, -0.05, 0.05, high - 0.3, high - 0.1);
            }
        }
    }
    m.check("pool.barrier", high, 1.219, false);
    m.fact("Pool water", format!("{} m2", {
        let mut n = 0.0;
        for v in basin.v.iter() {
            if *v > 0.0 {
                n += step * step;
            }
        }
        (n + 0.5) as i64
    }));
}

/// An open pavilion with a bar, a shower and a store.
fn pavilion(m: &mut Model, l: &Lot, st: &Style) {
    let (x0, y0, x1, y1) = (l.x - l.w, l.y - l.d, l.x + l.w, l.y + l.d);
    m.el(Kind::Slab, "pool house floor");
    m.cube(Mat::Limestone, x0, y0, -0.1, x1, y1, 0.12);
    m.el(Kind::Column, "pool house posts");
    for x in [x0 + 0.2, (x0 + x1) * 0.5, x1 - 0.2] {
        m.cube(st.trim, x - 0.07, y0 + 0.13, 0.12, x + 0.07, y0 + 0.27, 2.7);
    }
    m.wall(Kind::Wall, st.wall, p2(x1, y1 - 0.12), p2(x0, y1 - 0.12), 0.12, 2.58, 0.24, &[]);
    m.wall(Kind::Wall, st.wall, p2(x1 - 0.12, y0 + l.d), p2(x1 - 0.12, y1), 0.12, 2.58, 0.24, &[]);
    m.wall(Kind::Wall, st.wall, p2(x1 - l.w * 0.6, y1), p2(x1 - l.w * 0.6, y0 + l.d), 0.12, 2.58, 0.14, &[door(l.d * 0.5, 0.9, 2.1)]);
    m.el(Kind::Roof, "pool house roof");
    m.cube(st.trim, x0 - 0.7, y0 - 0.9, 2.7, x1 + 0.4, y1 + 0.3, 2.94);
    m.cube(Mat::Timber, x0 - 0.6, y0 - 0.8, 2.64, x1 + 0.3, y1 + 0.2, 2.7);
    m.el(Kind::Furniture, "bar");
    m.cube(Mat::Oak, x0 + 0.5, y1 - 1.5, 0.12, x0 + l.w * 1.1, y1 - 0.95, 1.12);
    m.cube(Mat::Worktop, x0 + 0.42, y1 - 1.58, 1.12, x0 + l.w * 1.1 + 0.08, y1 - 0.9, 1.17);
    for i in 0..4 {
        let x = x0 + 0.9 + i as f64 * 0.7;
        if x < x0 + l.w * 1.05 {
            m.drum(Mat::DarkMetal, x, y1 - 2.0, 0.03, 0.12, 0.8, 8);
            m.drum(Mat::Leather, x, y1 - 2.0, 0.19, 0.8, 0.88, 16);
        }
    }
    m.sofa(x0 + 0.4, y0 + 0.5, 0.12, 2.2);
}

/// A whole small house of the same design, with its rooms and its checks.
fn cottage(m: &mut Model, st: &Style, h: &home::Home, p: &home::Plans, l: &Lot, turn: f64, rng: &mut Rng) {
    m.base = Frame { x: l.x, y: l.y, z: 0.0, c: cos(turn), s: sin(turn) };
    m.place(0.0, 0.0, 0.0, 0.0);
    let n = m.storeys.len();
    home::raise(m, st, h, p, rng);
    m.storeys.truncate(n);
    m.storey = 0;
    m.base = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
    m.place(0.0, 0.0, 0.0, 0.0);
}

fn garden(m: &mut Model, l: &Lot, sort: usize, rng: &mut Rng) {
    let (w, d) = (l.w, l.d);
    let at = |u: f64, v: f64| p2(l.x + u * w, l.y + v * d);
    match sort {
        0 => {
            // Four quarters around a fountain, each with its own figure.
            m.el(Kind::Terrain, "gravel");
            m.cube(Mat::Limestone, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.035);
            let ring = rng.chance(0.5);
            for (a, b) in [(-0.52, -0.52), (0.52, -0.52), (0.52, 0.52), (-0.52, 0.52)] {
                let o = at(a, b);
                let (p, q) = (w * 0.38, d * 0.38);
                m.el(Kind::Terrain, "bed");
                m.cube(Mat::Earth, o.x - p, o.y - q, 0.0, o.x + p, o.y + q, 0.09);
                for r in [[-p, -q, p, -q + 0.4], [-p, q - 0.4, p, q], [-p, -q, -p + 0.4, q], [p - 0.4, -q, p, q]] {
                    m.shrub([o.x + r[0], o.y + r[1], o.x + r[2], o.y + r[3]], 0.0, 0.5, 0.05, None, rng);
                }
                let bloom = Some([Mat::Blossom, Mat::Whitewash, Mat::Gold][rng.below(3)]);
                if ring {
                    for i in 0..10 {
                        let a = i as f64 / 10.0 * TAU;
                        let (x, y) = (o.x + p * 0.5 * cos(a), o.y + q * 0.5 * sin(a));
                        m.shrub([x - 0.4, y - 0.4, x + 0.4, y + 0.4], 0.0, 0.55, 0.6, bloom, rng);
                    }
                }
                m.shrub([o.x - 0.55, o.y - 0.55, o.x + 0.55, o.y + 0.55], 0.0, 1.7, 0.1, None, rng);
            }
            m.el(Kind::Ornament, "fountain");
            m.lathe(Mat::Limestone, l.x, l.y, &[(1.7, 0.0), (1.7, 0.5), (1.45, 0.5), (1.45, 0.1), (0.2, 0.1), (0.16, 1.1), (0.75, 1.3), (0.72, 1.36), (0.1, 1.28), (0.08, 1.75), (0.0, 1.8)], 40, 0.0, TAU, 1);
            m.drum(Mat::Water, l.x, l.y, 1.45, 0.12, 0.42, 40);
        }
        1 => {
            m.el(Kind::Furniture, "bench");
            m.cube(Mat::Oak, l.x - 0.9, l.y + d - 0.8, 0.4, l.x + 0.9, l.y + d - 0.35, 0.46);
            m.cube(Mat::Oak, l.x - 0.9, l.y + d - 0.36, 0.46, l.x + 0.9, l.y + d - 0.3, 0.9);
            for x in [-0.8, 0.8] {
                m.cube(Mat::DarkMetal, l.x + x - 0.04, l.y + d - 0.8, 0.0, l.x + x + 0.04, l.y + d - 0.3, 0.4);
            }
        }
        2 | 6 => {
            let gap = if sort == 2 { 4.6 } else { 3.2 };
            let (a, b) = (max(1.0, (2.0 * w / gap).floor()) as usize, max(1.0, (2.0 * d / gap).floor()) as usize);
            for i in 0..a {
                for j in 0..b {
                    let shake = if sort == 2 { 0.0 } else { 0.9 };
                    let o = p2(l.x - w + (i as f64 + 0.5) * 2.0 * w / a as f64 + rng.range(-shake, shake), l.y - d + (j as f64 + 0.5) * 2.0 * d / b as f64 + rng.range(-shake, shake));
                    m.tree(o.x, o.y, 0.0, if sort == 2 { rng.range(3.4, 4.4) } else { rng.range(7.0, 11.0) }, if sort == 6 { 1 } else { 0 }, rng);
                }
            }
        }
        3 => {
            m.el(Kind::Tree, "meadow");
            for _ in 0..170 {
                let o = at(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                m.tuft(o.x, o.y, 0.0, rng.range(0.4, 0.95), 26, [Mat::Leaf, Mat::Crop, Mat::Leaf, Mat::Blossom][rng.below(4)], rng);
            }
        }
        4 => {
            m.el(Kind::Terrain, "gravel");
            m.cube(Mat::Paving, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.03);
            let n = max(2.0, (2.0 * d / 2.2).floor()) as usize;
            for i in 0..n {
                let y = l.y - d + (i as f64 + 0.5) * 2.0 * d / n as f64;
                for (a, b) in [(-0.94, -0.36), (-0.24, 0.34)] {
                    let (x0, x1) = (l.x + a * w, l.x + b * w);
                    m.el(Kind::Furniture, "raised bed");
                    m.cube(Mat::Timber, x0, y - 0.6, 0.0, x1, y + 0.6, 0.42);
                    m.cube(Mat::Earth, x0 + 0.05, y - 0.55, 0.42, x1 - 0.05, y + 0.55, 0.44);
                    let k = ((x1 - x0) / 0.6) as usize;
                    let mat = [Mat::Leaf, Mat::Crop, Mat::Leaf][rng.below(3)];
                    for q in 0..k {
                        m.tuft(x0 + 0.3 + q as f64 * 0.6, y + rng.range(-0.2, 0.2), 0.42, rng.range(0.25, 0.8), 22, mat, rng);
                    }
                }
            }
            m.el(Kind::Wall, "greenhouse");
            let (x0, x1, y0, y1) = (l.x + w * 0.46, l.x + w * 0.96, l.y - d * 0.8, l.y + d * 0.8);
            let (e, t) = (2.1, 3.2);
            let mid = (x0 + x1) * 0.5;
            m.cube(Mat::Brick, x0, y0, 0.0, x1, y1, 0.5);
            let k = max(2.0, ((y1 - y0) / 0.9).floor()) as usize;
            for i in 0..k + 1 {
                let y = lerp(y0, y1, i as f64 / k as f64);
                for (p, q) in [(p3(x0, y, 0.5), p3(x0, y, e)), (p3(x0, y, e), p3(mid, y, t)), (p3(mid, y, t), p3(x1, y, e)), (p3(x1, y, e), p3(x1, y, 0.5))] {
                    m.bar(Mat::Whitewash, p, q, 0.05, 0.05);
                }
            }
            m.bar(Mat::Whitewash, p3(mid, y0, t), p3(mid, y1, t), 0.06, 0.06);
            for (a, b) in [(p2(x1, 0.5), p2(x1, e)), (p2(x1, e), p2(mid, t)), (p2(mid, t), p2(x0, e)), (p2(x0, e), p2(x0, 0.5))] {
                m.quad(Mat::Glass, p3(a.x, y0, a.y), p3(a.x, y1, a.y), p3(b.x, y1, b.y), p3(b.x, y0, b.y));
            }
            for y in [y0, y1] {
                m.quad(Mat::Glass, p3(x0, y, 0.5), p3(x1, y, 0.5), p3(x1, y, e), p3(x0, y, e));
                m.tri(Mat::Glass, p3(x0, y, e), p3(x1, y, e), p3(mid, y, t));
            }
        }
        _ => {
            m.el(Kind::Terrain, "raked gravel");
            m.cube(Mat::Limestone, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.04);
            for _ in 0..3 {
                let o = at(rng.range(-0.6, 0.6), rng.range(-0.6, 0.6));
                for q in 0..3 {
                    let r = rng.range(0.35, 0.95);
                    let (x, y) = (o.x + q as f64 * 0.8 - 0.8, o.y + rng.range(-0.5, 0.5));
                    m.el(Kind::Ornament, "stone");
                    m.dome(Mat::Stone, x, y, -r * 0.15, r, rng.range(0.6, 1.5), 9);
                    if q == 1 {
                        for k in 0..3 {
                            let e = 1.7 + k as f64 * 0.35;
                            m.tube(Mat::Limestone, x, y, e, e + 0.1, 0.04, 0.075, 36, 0.0, TAU);
                        }
                    }
                }
                m.shrub([o.x - 1.9, o.y - 0.5, o.x - 1.1, o.y + 0.4], 0.0, 0.7, 0.2, None, rng);
            }
            let o = at(0.6, 0.55);
            m.tree(o.x, o.y, 0.0, 3.8, 0, rng);
        }
    }
}

fn court(m: &mut Model, l: &Lot, sort: usize, rng: &mut Rng) {
    let (w, d) = (l.w, l.d);
    let up = d > w;
    // Marks are given along the long side first.
    let line = |m: &mut Model, a: V2, b: V2| {
        let f = |p: V2| if up { p2(l.x + p.y, l.y + p.x) } else { p2(l.x + p.x, l.y + p.y) };
        let (a, b) = (f(a), f(b));
        m.cube(Mat::Whitewash, min(a.x, b.x) - 0.03, min(a.y, b.y) - 0.03, 0.0, max(a.x, b.x) + 0.03, max(a.y, b.y) + 0.03, 0.062);
    };
    match sort {
        0 => {
            m.el(Kind::Terrain, "tennis court");
            let small = max(w, d) < 14.0;
            m.cube(if small { Mat::SignBlue } else { Mat::ClayTile }, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.05);
            let (a, b) = if small { (10.0, 5.0) } else { (11.885, 5.485) };
            for (p, q) in [((-a, -b), (a, -b)), ((-a, b), (a, b)), ((-a, -b), (-a, b)), ((a, -b), (a, b)), ((-6.4, 0.0), (6.4, 0.0)), ((-6.4, -b * 0.75), (-6.4, b * 0.75)), ((6.4, -b * 0.75), (6.4, b * 0.75)), ((-a, -b * 0.75), (a, -b * 0.75)), ((-a, b * 0.75), (a, b * 0.75))] {
                line(m, p2(p.0, p.1), p2(q.0, q.1));
            }
            m.el(Kind::Railing, "net");
            let (p, q) = if up { (p2(l.x - b - 0.6, l.y), p2(l.x + b + 0.6, l.y)) } else { (p2(l.x, l.y - b - 0.6), p2(l.x, l.y + b + 0.6)) };
            let net = along(p, q);
            m.block(Mat::Whitewash, &net, 0.0, net.l, -0.02, 0.02, 0.9, 0.96);
            for j in 0..(net.l / 0.16) as usize {
                m.block(Mat::DarkMetal, &net, 0.16 * j as f64, 0.16 * j as f64 + 0.012, -0.004, 0.004, 0.08, 0.9);
            }
            for j in 0..6 {
                m.block(Mat::DarkMetal, &net, 0.0, net.l, -0.004, 0.004, 0.1 + 0.15 * j as f64, 0.112 + 0.15 * j as f64);
            }
            m.el(Kind::Railing, "court fence");
            let c = [p2(l.x - w, l.y - d), p2(l.x + w, l.y - d), p2(l.x + w, l.y + d), p2(l.x - w, l.y + d)];
            for i in 0..4 {
                let s = along(c[i], c[(i + 1) % 4]);
                let n = max(1.0, (s.l / 2.5).floor()) as usize;
                for k in 0..n {
                    let (u, v) = (s.l * k as f64 / n as f64, s.l * (k + 1) as f64 / n as f64);
                    if i == 0 && k == 1 {
                        continue;
                    }
                    m.block(Mat::DarkMetal, &s, u - 0.03, u + 0.03, -0.03, 0.03, 0.0, 3.0);
                    if small {
                        m.block(Mat::Glass, &s, u, v, -0.006, 0.006, 0.05, 2.9);
                    } else {
                        for z in [0.1, 0.8, 1.5, 2.2, 2.95] {
                            m.block(Mat::DarkMetal, &s, u, v, -0.012, 0.012, z, z + 0.025);
                        }
                    }
                }
            }
        }
        1 => {
            m.el(Kind::Terrain, "boules court");
            m.cube(Mat::Limestone, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.04);
            for r in [[-w, -d, w, -d + 0.12], [-w, d - 0.12, w, d], [-w, -d, -w + 0.12, d], [w - 0.12, -d, w, d]] {
                m.cube(Mat::Oak, l.x + r[0], l.y + r[1], 0.0, l.x + r[2], l.y + r[3], 0.2);
            }
            for i in 0..6 {
                let (x, y) = (l.x + rng.range(-0.7, 0.7) * w, l.y + rng.range(-0.7, 0.7) * d);
                m.dome(Mat::Chrome, x, y, 0.07, 0.04, 1.0, 12);
                let _ = i;
            }
        }
        2 => {
            m.el(Kind::Terrain, "fire pit");
            m.drum(Mat::Granite, l.x, l.y, w, -0.1, 0.05, 48);
            m.tube(Mat::Stone, l.x, l.y, 0.62, 0.9, 0.05, 0.48, 32, 0.0, TAU);
            m.drum(Mat::Earth, l.x, l.y, 0.62, 0.05, 0.3, 24);
            for i in 0..5 {
                let a = i as f64 * 1.3;
                m.limb(Mat::DarkTimber, p3(l.x + 0.4 * cos(a), l.y + 0.4 * sin(a), 0.32), p3(l.x - 0.15 * cos(a), l.y - 0.15 * sin(a), 0.62), 0.05, 0.04, 7);
            }
            m.dome(Mat::AmberLight, l.x, l.y, 0.33, 0.24, 1.6, 10);
            m.el(Kind::Furniture, "curved bench");
            for q in [0.5, PI + 0.5] {
                m.tube(Mat::Limestone, l.x, l.y, w - 1.1, w - 0.5, 0.05, 0.42, 24, q, q + 2.2);
                m.tube(Mat::Linen, l.x, l.y, w - 1.08, w - 0.55, 0.42, 0.52, 24, q, q + 2.2);
            }
        }
        3 => {
            m.el(Kind::Terrain, "ball court");
            m.cube(Mat::ClayTile, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.05);
            let (a, b) = (max(w, d) - 0.5, min(w, d) - 0.5);
            for (p, q) in [((-a, -b), (a, -b)), ((-a, b), (a, b)), ((-a, -b), (-a, b)), ((a, -b), (a, b)), ((a - 5.8, -2.45), (a - 5.8, 2.45)), ((a - 5.8, -2.45), (a, -2.45)), ((a - 5.8, 2.45), (a, 2.45))] {
                line(m, p2(p.0, p.1), p2(q.0, q.1));
            }
            m.el(Kind::Ornament, "hoop");
            let f = |u: f64, z: f64| if up { p3(l.x, l.y + u, z) } else { p3(l.x + u, l.y, z) };
            m.limb(Mat::DarkMetal, f(a + 0.2, 0.0), f(a + 0.2, 3.4), 0.08, 0.07, 10);
            m.limb(Mat::DarkMetal, f(a + 0.2, 3.3), f(a - 0.9, 3.4), 0.05, 0.05, 8);
            let o = f(a - 0.95, 2.9);
            if up { m.cube(Mat::Whitewash, o.x - 0.9, o.y - 0.02, 2.9, o.x + 0.9, o.y + 0.02, 3.95) } else { m.cube(Mat::Whitewash, o.x - 0.02, o.y - 0.9, 2.9, o.x + 0.02, o.y + 0.9, 3.95) }
            let r = f(a - 1.3, 3.05);
            m.tube(Mat::RedPaint, r.x, r.y, 0.22, 0.25, 3.03, 3.06, 20, 0.0, TAU);
        }
        4 => {
            m.el(Kind::Wall, "sauna");
            // A barrel of staves, with a glazed end.
            let r = 1.15;
            let s = Shell::new(10, 28, true, &|u, v| p3(l.x - w * 0.8 + w * 1.05 * u, l.y + r * cos(v * TAU), 1.4 + r * sin(v * TAU)));
            s.sheet(m, Mat::Timber, 0.0);
            for u in [0, 3, 7, 10] {
                let line: Vec<V3> = (0..29).map(|j| s.off(u, j % 28, 0.01)).collect();
                pipe(m, Mat::DarkMetal, &line, &|_| 0.025, 5);
            }
            for (x, mat) in [(l.x - w * 0.8 + 0.05, Mat::Glazing), (l.x + w * 0.25 - 0.05, Mat::Timber)] {
                for j in 0..28 {
                    let (a, b) = (j as f64 / 28.0 * TAU, (j + 1) as f64 / 28.0 * TAU);
                    let (p, q, o) = (p3(x, l.y + r * cos(a), 1.4 + r * sin(a)), p3(x, l.y + r * cos(b), 1.4 + r * sin(b)), p3(x, l.y, 1.4));
                    m.tri(mat, p, q, o);
                    m.tri(mat, q, p, o);
                }
            }
            for x in [-0.6, 0.05] {
                m.cube(Mat::DarkTimber, l.x + w * x - 0.1, l.y - 0.9, 0.0, l.x + w * x + 0.1, l.y + 0.9, 0.5);
            }
            m.drum(Mat::DarkMetal, l.x + w * 0.1, l.y, 0.08, 2.4, 3.3, 12);
            m.el(Kind::Slab, "plunge tub");
            m.tube(Mat::Timber, l.x + w * 0.68, l.y, 0.7, 0.8, 0.0, 1.05, 28, 0.0, TAU);
            m.drum(Mat::Water, l.x + w * 0.68, l.y, 0.7, 0.2, 0.92, 28);
        }
        5 => {
            m.el(Kind::Terrain, "play area");
            m.cube(Mat::Earth, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.03);
            m.el(Kind::Furniture, "swing");
            let (a, b) = (p3(l.x - w * 0.8, l.y, 2.3), p3(l.x + w * 0.1, l.y, 2.3));
            m.limb(Mat::Timber, a, b, 0.06, 0.06, 8);
            for o in [a, b] {
                for e in [-0.9, 0.9] {
                    m.limb(Mat::Timber, p3(o.x, o.y + e, 0.0), o, 0.055, 0.05, 8);
                }
            }
            for t in [0.35, 0.68] {
                let x = lerp(a.x, b.x, t);
                for e in [-0.22, 0.22] {
                    m.limb(Mat::Steel, p3(x + e, l.y, 2.3), p3(x + e, l.y, 0.5), 0.008, 0.008, 4);
                }
                m.cube(Mat::DarkTimber, x - 0.25, l.y - 0.1, 0.47, x + 0.25, l.y + 0.1, 0.51);
            }
            m.el(Kind::Furniture, "play tower");
            let x = l.x + w * 0.6;
            for (u, v) in [(-0.7, -0.7), (0.7, -0.7), (0.7, 0.7), (-0.7, 0.7)] {
                m.cube(Mat::Timber, x + u - 0.05, l.y + v - 0.05, 0.0, x + u + 0.05, l.y + v + 0.05, 2.5);
            }
            m.cube(Mat::Timber, x - 0.75, l.y - 0.75, 1.2, x + 0.75, l.y + 0.75, 1.27);
            m.gable(Mat::RedPaint, Mat::Timber, x - 0.75, l.y - 0.75, x + 0.75, l.y + 0.75, 2.5, 0.8, 0.15, 0.04);
            m.hexa(Mat::RedPaint, [p3(x - 0.3, l.y - 2.9, 0.12), p3(x + 0.3, l.y - 2.9, 0.12), p3(x + 0.3, l.y - 0.75, 1.17), p3(x - 0.3, l.y - 0.75, 1.17), p3(x - 0.3, l.y - 2.9, 0.18), p3(x + 0.3, l.y - 2.9, 0.18), p3(x + 0.3, l.y - 0.75, 1.27), p3(x - 0.3, l.y - 0.75, 1.27)]);
        }
        _ => {}
    }
}

fn system(m: &mut Model, l: &Lot, sort: usize, roof: f64, rng: &mut Rng) {
    let (w, d) = (l.w, l.d);
    m.el(Kind::Furniture, "building services");
    let tilt = unit(p3(0.0, 0.82, 0.57));
    let mut area = 0.0;
    match sort {
        0 | 1 => {
            let high = if sort == 0 { 0.95 } else { 3.1 };
            let rows = if sort == 0 { max(1.0, (2.0 * d / 3.4).floor()) as usize } else { 1 };
            let deep = if sort == 0 { 2.0 } else { 2.0 * d };
            let tilt = if sort == 0 { tilt } else { unit(p3(0.0, 0.99, 0.12)) };
            for i in 0..rows {
                let y = l.y - d + (i as f64 + 0.5) * 2.0 * d / rows as f64;
                panel(m, p3(l.x, y, high), p3(1.0, 0.0, 0.0), tilt, 2.0 * w, deep);
                area += 2.0 * w * deep;
                for x in [-0.85, 0.0, 0.85] {
                    m.limb(if sort == 0 { Mat::Steel } else { Mat::Oak }, p3(l.x + x * w, y, 0.0), p3(l.x + x * w, y, high), if sort == 0 { 0.04 } else { 0.1 }, if sort == 0 { 0.04 } else { 0.1 }, 8);
                }
            }
            if sort == 1 {
                m.cube(Mat::Paving, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.035);
                for x in [-0.45, 0.45] {
                    let f = m.seat(l.x + x * w - 0.91, l.y - 2.25, 0.03, 0);
                    crate::furnish::car(m, site::paint(rng));
                    m.frame = f;
                }
                m.el(Kind::Furniture, "car charger");
                m.cube(Mat::Whitewash, l.x - 0.15, l.y + d - 0.3, 0.0, l.x + 0.15, l.y + d - 0.15, 1.4);
                m.cube(Mat::Lamp, l.x - 0.08, l.y + d - 0.31, 1.15, l.x + 0.08, l.y + d - 0.3, 1.3);
            }
        }
        2 => {
            for i in 0..3 {
                let x = l.x + (i as f64 - 1.0) * w * 0.66;
                m.drum(Mat::DarkMetal, x, l.y, min(d, w * 0.3), 0.0, 2.3, 28);
                m.dome(Mat::DarkMetal, x, l.y, 2.3, min(d, w * 0.3), 0.25, 28);
                m.limb(Mat::Steel, p3(x, l.y - min(d, w * 0.3), 0.3), p3(x, l.y - min(d, w * 0.3) - 0.2, 0.3), 0.04, 0.04, 8);
            }
        }
        3 => {
            m.cube(Mat::Stone, l.x - w, l.y - d, -0.1, l.x + w, l.y + d, 0.22);
            m.cube(Mat::Earth, l.x - w + 0.25, l.y - d + 0.25, 0.2, l.x + w - 0.25, l.y + d - 0.25, 0.24);
            for _ in 0..80 {
                m.tuft(l.x + rng.range(-0.9, 0.9) * w, l.y + rng.range(-0.88, 0.88) * d, 0.2, rng.range(1.1, 1.9), 24, Mat::Leaf, rng);
            }
        }
        4 => {
            m.drum(Mat::Concrete, l.x, l.y, 0.9, -0.1, 0.12, 20);
            m.limb(Mat::Whitewash, p3(l.x, l.y, 0.0), p3(l.x, l.y, 14.0), 0.2, 0.11, 14);
            m.limb(Mat::Whitewash, p3(l.x, l.y - 0.9, 14.1), p3(l.x, l.y + 0.7, 14.1), 0.2, 0.1, 12);
            let t = rng.range(0.0, 2.0);
            for i in 0..3 {
                let a = t + i as f64 / 3.0 * TAU;
                m.bar(Mat::Whitewash, p3(l.x, l.y - 0.9, 14.1), p3(l.x + 2.7 * cos(a), l.y - 0.9, 14.1 + 2.7 * sin(a)), 0.05, 0.2);
            }
        }
        _ => {
            m.drum(Mat::Stone, l.x - w * 0.4, l.y, 0.75, 0.0, 0.85, 24);
            m.drum(Mat::Water, l.x - w * 0.4, l.y, 0.55, 0.8, 0.86, 24);
            m.cube(Mat::Timber, l.x + w * 0.1, l.y - 0.9, 0.0, l.x + w * 0.9, l.y + 0.9, 2.0);
            m.gable(Mat::Slate, Mat::Timber, l.x + w * 0.1, l.y - 0.9, l.x + w * 0.9, l.y + 0.9, 2.0, 0.7, 0.2, 0.08);
        }
    }
    if area > 0.0 {
        // About a fifth of the thousand watts of full sun becomes power.
        m.fact("Solar panels", format!("{} m2, about {} kW at their peak", area as i64, (area * 0.2) as i64));
    }
    if sort == 2 {
        m.fact("Rain from the roof", format!("about {} m3 for each 100 mm of rain", (roof * 0.1 * 0.85) as i64));
    }
}

/// Lays out the grounds around the house that stands. `wide` is the width of
/// the plot.
pub fn lay(m: &mut Model, text: &str, st: &Style, h: &home::Home, wide: f64, sort: u8, rng: &mut Rng) -> (Site, Vec<usize>) {
    let fit = |p: &Vec<usize>| -> f64 {
        let mut s = 0.0;
        // A lodge or an arch belongs to land with some room.
        if wide < 70.0 && (p[2] == 3 || p[2] == 4 || p[4] == 5) {
            s -= 4.0;
        }
        if p[3] == 7 {
            s -= if p[4] == 3 || p[4] == 5 { 6.0 } else { 2.5 };
        }
        if p[6] == 6 {
            s -= 1.5;
        }
        if p[7] == 4 {
            s -= 2.2;
        }
        if p[1] == 5 && (p[2] == 1 || p[2] == 5) {
            s -= 2.0;
        }
        s
    };
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    let (mut x0, mut y0, mut x1, mut y1) = (1.0e9, 1.0e9, -1.0e9, -1.0e9);
    let mut foot = 0.0;
    for s in m.spaces.iter() {
        if s.storey == 0 {
            foot += s.area;
        }
        for c in s.corners.iter() {
            x0 = min(x0, c.x);
            y0 = min(y0, c.y);
            x1 = max(x1, c.x);
            y1 = max(y1, c.y);
        }
    }
    let mut front = (p2((x0 + x1) * 0.5, y0), p2(0.0, -1.0));
    let mut garage = None;
    let mut out: Vec<(V2, V2)> = Vec::new();
    for (n, a, d) in m.spots.clone().iter() {
        if *n == "door" {
            front = (*a, *d);
        } else if *n == "garage" {
            garage = Some((*a, *d));
        } else {
            out.push((*a, *d));
        }
    }
    // The house stands back from the street, a third of the way in.
    let deep = max(wide * 1.12, y1 - y0 + 40.0);
    let ahead = max(16.0, deep * 0.27);
    let slip = rng.range(-0.1, 0.1) * wide;
    let mid = (x0 + x1) * 0.5;
    let half = max(wide * 0.5, (x1 - x0) * 0.5 + 14.0);
    let s = Site { west: mid - half + slip, east: mid + half + slip, south: y0 - ahead, north: y0 - ahead + deep, street: y0 - ahead - 7.4, bend: rng.range(-4.0, 4.0) * if m.lod > 0 { 0.0 } else { 1.0 }, wave: rng.range(0.0, TAU) };
    let mut land = Land { west: s.west, east: s.east, south: s.south, north: s.north, taken: vec![Lot { x: mid, y: (y0 + y1) * 0.5, w: (x1 - x0) * 0.5 + 1.5, d: (y1 - y0) * 0.5 + 1.5 }], ways: Vec::new() };
    let line_y = |x: f64| s.road(x) + 6.35;

    // Effort of walking or driving: no way leads through a building.
    let step = max(0.8, wide / 105.0);
    let pad = 6.0;
    let (gn, gm) = (((s.east - s.west + 2.0 * pad) / step) as usize + 1, ((s.north - s.south + 2.0 * pad) / step) as usize + 1);
    let rooms: Vec<[V2; 4]> = m.spaces.iter().filter(|r| r.storey == 0).map(|r| r.corners).collect();
    let mut wall = Field { x: s.west - pad, y: s.south - pad, step, n: gn, m: gm, v: vec![1.0e9; gn * gm] };
    for j in 0..gm {
        for i in 0..gn {
            let q = wall.spot(i, j);
            for r in rooms.iter() {
                let mut all = true;
                for k in 0..4 {
                    let (a, b) = (r[k], r[(k + 1) % 4]);
                    all = all && ((b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x)) / max(dist2(a, b), 1e-9) > -0.3;
                }
                if all {
                    wall.v[j * gn + i] = 0.0;
                }
            }
        }
    }
    wall.spread();
    let effort = |lots: &Vec<Lot>, clear: f64, wild: f64, seed: u64| -> Field {
        let mut f = wall.clone();
        for j in 0..gm {
            for i in 0..gn {
                let q = f.spot(i, j);
                let mut d = wall.at(i, j);
                for l in lots.iter().skip(1) {
                    let (u, v) = (max(l.x - l.w - q.x, q.x - l.x - l.w), max(l.y - l.d - q.y, q.y - l.y - l.d));
                    d = min(d, if u > 0.0 && v > 0.0 { root(u * u + v * v) } else { max(max(u, v), 0.0) });
                }
                f.v[j * gn + i] = if d < 0.05 { 60.0 } else { 1.0 + 7.0 * max(0.0, clear - d) } + wild * noise(q.x * 0.07, q.y * 0.07, seed);
            }
        }
        f
    };
    let away = |s: (V2, V2), d: f64| p2(s.0.x + s.1.x * d, s.0.y + s.1.y * d);
    let drive_mat = [Mat::Granite, Mat::Paving, Mat::Limestone, Mat::Brick][rng.below(4)];
    let slab_ = [Mat::Limestone, Mat::Paving, Mat::Granite, Mat::Timber][rng.below(4)];
    let seed = rng.next();

    // Arrival: gate, drive, and a court before the door.
    let arrive = p[0];
    let goal = away(front, 7.5);
    let gate_x = match arrive {
        0 | 1 | 2 => limit(goal.x, s.west + 8.0, s.east - 8.0),
        5 => if goal.x > (s.west + s.east) * 0.5 { s.east - 7.0 } else { s.west + 7.0 },
        _ => limit(goal.x + (if rng.chance(0.5) { 1.0 } else { -1.0 }) * wide * rng.range(0.2, 0.3), s.west + 8.0, s.east - 8.0),
    };
    let mut gates = vec![gate_x];
    if arrive == 4 {
        gates.push(limit(2.0 * goal.x - gate_x, s.west + 8.0, s.east - 8.0));
    }
    if gates.len() > 1 && dist2(p2(gates[0], 0.0), p2(gates[1], 0.0)) < 14.0 {
        gates.truncate(1);
    }
    let wild = if arrive == 3 { 5.0 } else { 0.4 };
    let wheels = effort(&land.taken, 3.2, wild, seed);
    for g in gates.iter() {
        let mut way = site::route(&wheels, goal, p2(*g, line_y(*g) + 3.0));
        way.push(p2(*g, line_y(*g)));
        way.push(p2(*g, s.road(*g) + 2.95));
        land.ways.push((way, 2.0));
    }
    if let Some(g) = garage {
        let mut way = site::route(&wheels, away(g, 5.0), goal);
        way.insert(0, away(g, 0.1));
        land.ways.push((way, 1.9));
    }
    let drives = land.ways.len();
    m.place(0.0, 0.0, 0.0, 0.0);
    m.el(Kind::Road, "drive");
    for (i, (way, h)) in land.ways.iter().enumerate() {
        ribbon(m, drive_mat, way, *h, 0.034 + 0.003 * i as f64, false);
        // Kerbs stop where the arrival court begins.
        let edge: Vec<V2> = way.iter().filter(|q| dist2(**q, goal) > 7.2).map(|q| *q).collect();
        if i < gates.len() && edge.len() > 2 {
            for e in [-1.0, 1.0] {
                let mut line = Vec::new();
                for k in 0..edge.len() {
                    let (a, b) = (edge[if k > 0 { k - 1 } else { 0 }], edge[(k + 1).min(edge.len() - 1)]);
                    let l = max(dist2(a, b), 1.0e-6);
                    line.push(p2(edge[k].x - (b.y - a.y) / l * e * h, edge[k].y + (b.x - a.x) / l * e * h));
                }
                ribbon(m, Mat::Granite, &line, 0.07, 0.07, false);
            }
        }
    }
    let r = 5.4;
    m.el(Kind::Road, "arrival court");
    match arrive {
        1 => {
            m.drum(drive_mat, goal.x, goal.y, r + 1.2, -0.1, 0.05, 56);
            m.tube(Mat::Granite, goal.x, goal.y, 1.9, 2.1, 0.0, 0.3, 40, 0.0, TAU);
            m.drum(Mat::Grass, goal.x, goal.y, 1.9, 0.0, 0.26, 40);
            m.shrub([goal.x - 0.8, goal.y - 0.8, goal.x + 0.8, goal.y + 0.8], 0.25, 1.3, 0.15, None, rng);
        }
        2 => m.cube(drive_mat, goal.x - r - 3.0, goal.y - r, -0.1, goal.x + r + 3.0, goal.y + r * 0.9, 0.05),
        _ => m.drum(drive_mat, goal.x, goal.y, r * 0.86, -0.1, 0.05, 48),
    }
    land.taken.push(Lot { x: goal.x, y: goal.y, w: r, d: r });
    ribbon(m, slab_, &vec![away(front, 0.1), away(front, 5.0)], 1.2, 0.062, false);
    // A car waits beside the way.
    let car = if arrive == 1 { p2(goal.x + 3.6, goal.y) } else { p2(goal.x + 2.6, goal.y - 0.4) };
    let f = m.seat(car.x - 0.9, car.y - 2.2, 0.05, 0);
    crate::furnish::car(m, site::paint(rng));
    m.frame = f;

    // The seat of the garden is by the door that sees the most of it.
    let mut back = (p2(mid, y1), p2(0.0, 1.0));
    let mut most = -1.0e9;
    for (a, d) in out.iter() {
        let v = d.y * 6.0 + a.y * 0.4;
        if v > most {
            most = v;
            back = (*a, *d);
        }
    }
    let seat = away(back, 3.4);
    let mut goals: Vec<(&str, V2)> = Vec::new();
    let mut spa = None;
    let k = limit(wide / 84.0, 0.75, 1.5);
    let near = |o: V2, d: f64| move |q: V2| -> f64 { let e = dist2(q, o) - d; -(if e < 0.0 { -e * 1.5 } else { e }) };
    if p[3] != 7 {
        let (a, b) = match p[3] {
            0 => (9.0 + 2.0 * k, 1.8),
            3 => (3.4, 3.4),
            5 => (6.0 + 2.0 * k, 4.2),
            2 => (6.0, 4.0),
            _ => (5.4 + 1.4 * k, 2.4 + 0.5 * k),
        };
        // Close to the seat, on the garden side.
        let like = near(seat, a + 5.0);
        if let Some(l) = land.find(a + 2.9, b + 2.9, 1.4, true, &|q| like(q) + if q.y > y1 { 6.0 } else { 0.0 }, rng) {
            goals.push(("pool", p2(l.x, l.y - l.d)));
            spa = Some(l);
        }
    }
    let heart = match &spa {
        Some(l) => p2(l.x, l.y),
        None => away(back, 14.0),
    };
    // Guest houses come from the planner that made the villa.
    let kinds: &[usize] = [&[0usize][..], &[0, 0], &[1, 1, 1], &[3], &[0, 2], &[0, 2, 3]][p[4]];
    let mut built = 0;
    for (i, kind) in kinds.iter().enumerate() {
        if *kind == 3 {
            let like = near(heart, 11.0);
            if let Some(l) = land.find(4.2, 2.5, 1.6, false, &|q| like(q) + if q.y > heart.y { 5.0 } else { 0.0 }, rng) {
                pavilion(m, &l, st);
                goals.push(("pool house", p2(l.x, l.y - l.d)));
            }
            continue;
        }
        let extra = if *kind == 2 { vec![crate::layout::want("studio")] } else { Vec::new() };
        let beds = [2 - i.min(1), 1, 0][*kind];
        let mut g = home::preset("house", [9.5, 6.8, 9.0][*kind], beds, 1, 1, &extra, h.fabric);
        g.high = 2.95;
        let far = m.lod > 0;
        let mut plans = home::plan(&g, if far { 500 } else { 4000 }, rng);
        for turn in 0..if far { 0 } else { 4 } {
            if plans.broken == 0 {
                break;
            }
            g.width += 1.2 - 0.3 * turn as f64;
            plans = home::plan(&g, 5000, rng);
        }
        if plans.broken > 0 && !far {
            continue;
        }
        let like = near(heart, if wide < 70.0 { 15.0 } else { 21.0 });
        let row = built as f64;
        let lot = land.find(plans.w * 0.5 + 0.9, plans.d * 0.5 + 0.9, if *kind == 1 { 2.2 } else { 4.0 }, true, &|q| like(q) + if q.y > y0 { 4.0 } else { -8.0 } - 0.1 * row, rng);
        if let Some(l) = lot {
            let flat = l.w >= l.d && plans.w >= plans.d || l.w < l.d && plans.w < plans.d;
            // The front door looks towards the pool.
            let turn = if flat { if l.y > heart.y { 0.0 } else { PI } } else if l.x > heart.x { -PI * 0.5 } else { PI * 0.5 };
            let from = m.spots.len();
            cottage(m, st, &g, &plans, &l, turn, rng);
            for (n, a, d) in m.spots.clone().iter().skip(from) {
                if *n == "door" {
                    goals.push(("guest house", p2(a.x + d.x * 0.9, a.y + d.y * 0.9)));
                }
            }
            m.spots.truncate(from);
            built += 1;
        }
    }
    let quiet = |q: V2| -> f64 { dist2(q, p2(mid, (y0 + y1) * 0.5)) * 0.12 + if q.y < y0 { -9.0 } else { 0.0 } };
    if p[6] != 6 {
        let (a, b) = match p[6] {
            0 => if wide > 98.0 { (17.0, 8.2) } else { (10.3, 5.3) },
            1 => (6.5, 1.9),
            2 => (3.6, 3.6),
            3 => (7.0, 5.0),
            4 => (3.4, 1.8),
            _ => (4.2, 3.4),
        };
        if let Some(l) = land.find(a, b, 2.0, p[6] != 4 && p[6] != 5, &|q| quiet(q), rng) {
            court(m, &l, p[6], rng);
            goals.push(("court", p2(l.x - l.w * 0.5, l.y - l.d)));
        }
    }
    let gw = [7.0, 6.0, 8.5, 7.0, 6.2, 5.0, 7.5][p[5]] * k;
    if let Some(l) = land.find(gw, gw * 0.8, 1.6, true, &|q| 0.12 * quiet(q) - 0.05 * dist2(q, seat), rng) {
        m.leaves = if m.lod > 0 { 160 } else { 520 };
        garden(m, &l, p[5], rng);
        goals.push(("garden", p2(l.x, l.y - l.d)));
    }
    let (a, b) = [(6.0 * k, 3.5 * k), (2.9, 2.9), (3.4, 1.0), (4.0, 2.2), (1.2, 1.2), (2.6, 1.1)][p[7]];
    let by = if let (1, Some(g)) = (p[7], garage) { away(g, 9.0) } else { p2(s.east, s.north) };
    if let Some(l) = land.find(a, b, 1.2, false, &|q| -0.15 * dist2(q, by), rng) {
        system(m, &l, p[7], foot, rng);
        if p[7] == 1 {
            goals.push(("car port", p2(l.x, l.y + l.d)));
        }
    }

    // Terrace behind the house, and paths from it to everything.
    m.el(Kind::Terrain, "terrace");
    for (i, o) in out.iter().enumerate() {
        let c = away(*o, 2.0);
        let (u, v) = if o.1.x * o.1.x > o.1.y * o.1.y { (2.1, 3.2) } else { (3.2, 2.1) };
        m.cube(slab_, c.x - u, c.y - v, -0.1, c.x + u, c.y + v, 0.05 + 0.002 * (i % 5) as f64);
    }
    let walk = effort(&land.taken, 0.9, 1.6, seed + 4);
    let mut paths: Vec<Vec<V2>> = Vec::new();
    m.el(Kind::Road, "path");
    for (i, (name, g)) in goals.iter().enumerate() {
        // Each path starts from the nearest place already on the net.
        let mut from = seat;
        let mut whole = vec![back.0, seat];
        let mut d = dist2(seat, *g);
        for w in m.walks.iter() {
            for (k, q) in w.1.iter().enumerate().skip(1) {
                if dist2(*q, *g) < d - 2.0 {
                    d = dist2(*q, *g);
                    from = *q;
                    whole = w.1[..k + 1].to_vec();
                }
            }
        }
        let way = site::route(&walk, from, *g);
        ribbon(m, slab_, &way, 0.7, 0.036 + 0.002 * i as f64, false);
        for q in way.iter().skip(1) {
            whole.push(*q);
        }
        m.walks.push((*name, whole));
        paths.push(way);
    }
    // Round the house, from the street side to the garden.
    let side = if goal.x < mid { x1 + 3.0 } else { x0 - 3.0 };
    let mut round = site::route(&walk, away(front, 2.2), p2(side, (y0 + y1) * 0.5));
    let rest = site::route(&walk, p2(side, (y0 + y1) * 0.5), seat);
    for q in rest.iter().skip(1) {
        round.push(*q);
    }
    ribbon(m, slab_, &round, 0.65, 0.033, false);
    paths.push(round);
    // The accessible way in: no path is narrower than a wheelchair needs.
    m.check("route.width", 1.3, 0.915, false);
    let clear = |q: V2| -> bool {
        let mut ok = dist2(q, goal) > 7.6;
        for (l, h) in land.ways.iter() {
            ok = ok && site::off(l, q) > *h + 0.1;
        }
        for l in paths.iter() {
            ok = ok && site::off(l, q) > 0.8;
        }
        ok
    };
    for l in paths.iter() {
        lights(m, l, 0.7, &clear);
    }
    for (l, h) in land.ways.iter().take(gates.len()) {
        lights(m, l, *h, &clear);
    }

    // The lawn, open where the pool is.
    m.el(Kind::Terrain, "ground");
    let far = 190.0;
    let hole = match &spa {
        Some(l) => [l.x - l.w, l.y - l.d, l.x + l.w, l.y + l.d],
        None => [mid, y1, mid, y1],
    };
    for r in [[-far, -far, far, hole[1]], [-far, hole[3], far, far], [-far, hole[1], hole[0], hole[3]], [hole[2], hole[1], far, hole[3]]] {
        m.quad(Mat::Grass, p3(r[0], r[1], -0.02), p3(r[2], r[1], -0.02), p3(r[2], r[3], -0.02), p3(r[0], r[3], -0.02));
    }
    if let Some(l) = &spa {
        pool(m, l, p[3], if slab_ == Mat::Granite { Mat::Limestone } else { slab_ }, rng);
    }

    // The boundary, with the gates in it.
    let wall_mat = match p[1] { 4 => Mat::Whitewash, 1 | 3 => Mat::Limestone, _ => st.wall };
    let mut stops: Vec<(f64, f64)> = gates.iter().map(|g| (*g, 2.9)).collect();
    let person = limit(gate_x + 5.6, s.west + 3.0, s.east - 3.0);
    stops.push((person, 0.75));
    for (a, b, h) in [(p2(s.west, line_y(s.west)), p2(s.west, s.north), 1.9), (p2(s.west, s.north), p2(s.east, s.north), 1.9), (p2(s.east, s.north), p2(s.east, line_y(s.east)), 1.9)] {
        fence(m, p[1], a, b, h, rng);
    }
    let n = ((s.east - s.west) / 2.4) as usize;
    for i in 0..n {
        let (a, b) = (lerp(s.west, s.east, i as f64 / n as f64), lerp(s.west, s.east, (i + 1) as f64 / n as f64));
        // Cut around each gate rather than drop a whole bay.
        let mut parts = vec![(a, b)];
        for (g, h) in stops.iter() {
            let mut next = Vec::new();
            for (u, v) in parts.iter() {
                if g - h > *v || g + h < *u {
                    next.push((*u, *v));
                    continue;
                }
                if g - h > u + 0.1 {
                    next.push((*u, g - h));
                }
                if g + h < v - 0.1 {
                    next.push((g + h, *v));
                }
            }
            parts = next;
        }
        for (u, v) in parts.iter() {
            fence(m, p[1], p2(*u, line_y(*u)), p2(*v, line_y(*v)), 1.15, rng);
        }
    }
    for g in gates.iter() {
        gate(m, p[2], p2(*g, line_y(*g)), 2.2, wall_mat, rng);
    }
    m.el(Kind::Door, "garden gate");
    let l = along(p2(person - 0.55, line_y(person)), p2(person + 0.55, line_y(person)));
    for z in 0..7 {
        m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.02, 0.02, 0.1 + z as f64 * 0.16, 0.2 + z as f64 * 0.16);
    }
    m.fact("Clear width of the drive gate", "4.4 m".to_string());

    // Trees: an avenue, then a loose belt inside the boundary.
    m.leaves = if m.lod > 0 { 160 } else { 620 };
    let mut set: Vec<V2> = Vec::new();
    let free = |q: V2, r: f64, land: &Land, set: &Vec<V2>| -> bool {
        let mut ok = wall.get(q) > r + 1.0;
        for l in land.taken.iter().skip(1) {
            ok = ok && !((if q.x > l.x { q.x - l.x } else { l.x - q.x }) < l.w + r && (if q.y > l.y { q.y - l.y } else { l.y - q.y }) < l.d + r);
        }
        for (l, h) in land.ways.iter() {
            ok = ok && site::off(l, q) > h + 1.0;
        }
        for l in paths.iter() {
            ok = ok && site::off(l, q) > 1.5;
        }
        for t in set.iter() {
            ok = ok && dist2(*t, q) > 3.6;
        }
        ok
    };
    if arrive == 0 {
        let way = &land.ways[0].0;
        let mut left = 3.0;
        for i in 1..way.len() {
            let (a, b) = (way[i - 1], way[i]);
            let d = dist2(a, b);
            left -= d;
            if left > 0.0 || d < 1e-6 || dist2(b, goal) < 8.0 || b.y < s.south + 1.0 {
                continue;
            }
            left = 6.5;
            for e in [-1.0, 1.0] {
                let q = p2(b.x - (b.y - a.y) / d * e * 3.7, b.y + (b.x - a.x) / d * e * 3.7);
                // Slim trees, so that the house shows between them.
                m.tree(q.x, q.y, 0.0, 6.2, if sort == 2 { 2 } else { 1 }, rng);
                set.push(q);
            }
        }
    }
    let belt = (wide * 0.42) as usize;
    let mut tries = 0;
    while set.len() < belt && tries < 1500 {
        tries += 1;
        let q = p2(rng.range(s.west + 2.0, s.east - 2.0), rng.range(s.south + 2.0, s.north - 2.0));
        let e = min(min(q.x - s.west, s.east - q.x), s.north - q.y);
        let (toward, aside) = (-(0.56 * (q.x - mid) + 0.82 * q.y), 0.82 * (q.x - mid) - 0.56 * q.y);
        if e > 6.0 && !rng.chance(0.16) || toward > 2.0 && aside > -half * 0.6 && aside < half * 0.6 || !free(q, 2.0, &land, &set) {
            continue;
        }
        let kind = if sort == 1 && rng.chance(0.7) { 1 } else if sort == 2 && rng.chance(0.6) { 2 } else { 0 };
        m.tree(q.x, q.y, 0.0, rng.range(5.0, 10.5), kind, rng);
        set.push(q);
    }
    let bloom = [Mat::Blossom, Mat::Whitewash, Mat::Gold];
    // Beds along the drive, dense and low, and islands of planting in the lawn.
    let depth = rng.range(1.2, 2.6);
    let mut set_low = 0;
    for (way, h) in land.ways.iter().take(gates.len()) {
        for i in 1..way.len() {
            let (a, b) = (way[i - 1], way[i]);
            let d = dist2(a, b);
            if d < 1e-6 || b.y < s.south + 1.0 {
                continue;
            }
            for e in [-1.0, 1.0] {
                for _ in 0..2 {
                    let o = h + 0.5 + rng.range(0.0, depth);
                    let q = p2(b.x - (b.y - a.y) / d * e * o, b.y + (b.x - a.x) / d * e * o);
                    let k = noise(q.x * 0.13, q.y * 0.13, seed + 6);
                    if k < 0.36 || dist2(q, goal) < 8.4 || set_low > 170 || !free(q, 0.1, &land, &Vec::new()) && dist2(q, goal) < 12.0 {
                        continue;
                    }
                    let r = rng.range(0.28, 0.55);
                    m.shrub([q.x - r, q.y - r, q.x + r, q.y + r], 0.0, r * rng.range(0.9, 1.6), rng.range(0.3, 0.7), if k > 0.5 { Some(bloom[(k * 40.0) as usize % 3]) } else { None }, rng);
                    set_low += 1;
                }
            }
        }
    }
    let mut isles: Vec<V2> = Vec::new();
    for _ in 0..260 {
        let q = p2(rng.range(s.west + 4.0, s.east - 4.0), rng.range(s.south + 4.0, s.north - 4.0));
        let r = rng.range(1.5, 3.1);
        if isles.len() >= 7 || !free(q, r + 0.6, &land, &set) || isles.iter().any(|c| dist2(*c, q) < 11.0) {
            continue;
        }
        isles.push(q);
        m.el(Kind::Terrain, "bed");
        let (p0, p1) = (rng.range(0.0, TAU), rng.range(0.1, 0.24));
        let rim = |a: f64| -> V3 { let e = r * (1.0 + p1 * cos(2.0 * a + p0) + 0.08 * cos(3.0 * a)); p3(q.x + e * cos(a), q.y + e * sin(a), 0.03) };
        for i in 0..32 {
            m.tri(Mat::Earth, p3(q.x, q.y, 0.05), rim(i as f64 / 32.0 * TAU), rim((i + 1) as f64 / 32.0 * TAU));
        }
        let color = bloom[rng.below(3)];
        for i in 0..(r * 7.0) as usize {
            let (a, e) = (rng.range(0.0, TAU), r * 0.86 * root(rng.unit()));
            let c = p2(q.x + e * cos(a), q.y + e * sin(a));
            if i % 3 == 0 {
                m.el(Kind::Tree, "grass");
                m.tuft(c.x, c.y, 0.03, rng.range(0.5, 1.0), 40, Mat::Leaf, rng);
            } else {
                let k = rng.range(0.25, 0.5);
                m.shrub([c.x - k, c.y - k, c.x + k, c.y + k], 0.02, k * rng.range(1.2, 1.9), 0.55, if i % 3 == 1 { Some(color) } else { None }, rng);
            }
        }
        if q.y > y0 || rng.chance(0.35) {
            m.tree(q.x, q.y, 0.03, rng.range(3.2, 5.0), if sort == 2 { 2 } else { 0 }, rng);
        }
        set.push(q);
    }
    // Clipped globes in pots beside the front door.
    for e in [-1.0, 1.0] {
        let q = p2(front.0.x + front.1.x * 0.8 - front.1.y * e * 1.25, front.0.y + front.1.y * 0.8 + front.1.x * e * 1.25);
        m.el(Kind::Furniture, "planter");
        m.lathe(st.trim, q.x, q.y, &[(0.2, 0.0), (0.3, 0.5), (0.26, 0.5), (0.24, 0.42), (0.0, 0.42)], 24, 0.0, TAU, 1);
        m.shrub([q.x - 0.34, q.y - 0.34, q.x + 0.34, q.y + 0.34], 0.44, 0.7, 0.05, None, rng);
    }
    // Shrubs in drifts along the house and the walls.
    let mut count = 0;
    for _ in 0..2600 {
        let q = p2(rng.range(s.west + 1.0, s.east - 1.0), rng.range(s.south + 1.0, s.north - 1.0));
        let e = min(min(q.x - s.west, s.east - q.x), min(s.north - q.y, q.y - line_y(q.x)));
        let d = wall.get(q);
        if !(d > 0.9 && d < 2.0 || e > 0.9 && e < 2.3 + 1.6 * noise(q.x * 0.2, q.y * 0.2, seed)) || count > 230 || !free(q, 0.2, &land, &Vec::new()) && d > 2.0 {
            continue;
        }
        let mut near_out = 1.0e9;
        for o in out.iter().chain([front].iter()) {
            near_out = min(near_out, dist2(o.0, q));
        }
        if near_out < 3.2 || land.ways.iter().any(|w| site::off(&w.0, q) < w.1 + 0.6) || paths.iter().any(|w| site::off(w, q) < 1.2) {
            continue;
        }
        let r = rng.range(0.3, 0.7);
        let k = noise(q.x * 0.16 + 5.0, q.y * 0.16, seed + 1);
        m.shrub([q.x - r, q.y - r, q.x + r, q.y + r], 0.0, r * rng.range(1.1, 1.9), rng.range(0.4, 0.8), if k > 0.55 { Some(bloom[(k * 30.0) as usize % 3]) } else { None }, rng);
        count += 1;
    }
    // Quiet plant behind the house: a heat pump, on its slab.
    m.el(Kind::Furniture, "heat pump");
    let e = if side > mid { x0 - 1.4 } else { x1 + 1.4 };
    let y = y1 - 2.4;
    m.cube(Mat::Concrete, e - 0.7, y - 0.4, -0.1, e + 0.7, y + 0.4, 0.1);
    m.cube(Mat::Whitewash, e - 0.55, y - 0.22, 0.12, e + 0.55, y + 0.22, 1.2);
    m.tube(Mat::DarkMetal, e, y, 0.0, 0.3, 1.2, 1.24, 20, 0.0, TAU);

    m.check("lot.wall", min(min(x0 - s.west, s.east - x1), min(s.north - y1, y0 - s.south)), 1.524, false);
    for l in land.taken.iter().skip(1) {
        m.check("lot.wall", min(min(l.x - l.w - s.west, s.east - l.x - l.w), s.north - l.y - l.d), 1.524, false);
    }
    m.fact("Plot", format!("{} m2", ((s.east - s.west) * (s.north - s.south)) as i64));
    m.fact("Buildings", format!("{}", 1 + built + kinds.iter().filter(|k| **k == 3).count()));
    for (f, x) in GRAMMAR.families.iter().zip(p.iter()) {
        m.fact(f.0, f.1[*x].1.to_string());
    }
    let mut gaps = gates.clone();
    gaps.truncate(2);
    site::street(m, &s, 105.0, &gaps, rng);
    let _ = drives;
    // A picture shows the villa, its court and its water.
    let mut b = [min(x0, goal.x - 6.0) - 4.0, y0 - 9.0, 0.0, max(x1, goal.x + 6.0) + 4.0, y1 + 6.0, 9.0];
    if let Some(l) = &spa {
        b = [min(b[0], l.x - l.w), min(b[1], l.y - l.d), 0.0, max(b[3], l.x + l.w), max(b[4], l.y + l.d), 9.0];
    }
    m.focus = Some(b);
    (s, p)
}
