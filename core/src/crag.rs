//! A castle, a mountain villa and a curved cliff house grown into one rock.
//! The rock is a field of heights with a level place under every building.
//! The castle has real floors with rooms, lifts and two exit stairs, the
//! mountain villa is a full design of the house engine, and the cliff house
//! wraps its decks around the foot of the castle's greatest tower.

use crate::frame::{self, Grid, Plate};
use crate::court::{self, pinnacle, Coat, Range};
use crate::dwell;
use crate::furnish::{furnish, Look, Room};
use crate::grammar::{Grammar, Move};
use crate::historic::merlons;
use crate::home;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{self, deck};
use crate::shell::{bush, pipe};

const ROCKS: &[Move] = &[("sea-crag", "Island of rock in the sea", 1), ("needle-crag", "Island under a needle peak", 2), ("gorge-crag", "Rock split by a gorge", 1), ("snow-crag", "Snowy mountain above a forest", 1)];
const CASTLES: &[Move] = &[
    ("dark-castle", "Dark Gothic castle", 2), ("norman-castle", "Norman castle", 1), ("river-chateau", "Chateau of steep roofs", 1), ("red-alcazar", "Red alcazar", 1), ("peak-fortress", "Mountain fortress with swept roofs", 1),
];
const DECKS: &[Move] = &[("disc-house", "Cliff house of round decks", 1), ("ribbon-house", "Cliff house of long rounded decks", 1), ("prow-house", "Cliff house with sharp prows", 2), ("petal-house", "Cliff house of petals", 2), ("facet-house", "Cliff house of facets", 1)];
const TIPS: &[Move] = &[("witch-spires", "Steep cones", 1), ("horned-tips", "Crowns of horns", 2), ("needle-tips", "Hooked needles", 2), ("battle-tips", "Battlements", 0), ("beacon-tips", "Glass beacons", 1)];
const WATERS: &[Move] = &[("edge-pool", "Pool at the edge of the deck", 0), ("great-fall", "Waterfall through the house", 1), ("twin-falls", "Two waterfalls", 1), ("stepped-pools", "Pools down the rock", 1)];
const EXTRAS: &[Move] = &[("landing-deck", "Landing deck over the sea", 1), ("sky-lounges", "Glass lounges around the towers", 1), ("glass-hall", "Glass hall on the rock", 1), ("beacon-rock", "Beacon on a far rock", 1), ("quiet-rock", "Nothing more", 0)];
const STONES: &[Move] = &[("black-stone", "Black stone and white concrete", 0), ("grey-crag-stone", "Grey stone and pale concrete", 0), ("honey-stone", "Honey stone and bronze", 0), ("red-stone", "Red stone and white", 0), ("white-stone", "White stone and gold", 0), ("raw-stone", "Rough stone and timber", 0)];
const MEETS: &[Move] = &[("glass-courts", "Glass galleries around the ward", 1), ("glass-boxes", "Glass boxes through old walls", 1), ("glass-through", "Glass galleries and glass boxes", 1), ("old-courts", "Old stone throughout", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "crag", name: "Castle and cliff villa",
    families: &[("Rock", ROCKS), ("Castle", CASTLES), ("Cliff house", DECKS), ("Tower tops", TIPS), ("Water", WATERS), ("Extra", EXTRAS), ("Stone", STONES), ("Old and new", MEETS)],
};

fn fit(p: &Vec<usize>) -> f64 {
    let mut s = match (p[1], p[3]) {
        (0, 1) | (0, 2) | (0, 0) | (1, 3) | (2, 0) | (3, 3) | (3, 4) => 2.0,
        (4, 1) | (4, 2) | (1, 1) => -2.0,
        _ => 0.0,
    };
    s += match (p[1], p[6]) {
        (0, 0) | (0, 1) | (1, 1) | (1, 5) | (2, 4) | (2, 2) | (3, 3) | (3, 2) => 2.0,
        (0, 4) | (0, 3) => -1.5,
        _ => 0.0,
    };
    if p[5] == 4 {
        s -= 1.5;
    }
    s
}

#[derive(Clone, Copy)]
struct Cloth {
    stone: Mat,
    /// How much darker or lighter than usual the stone is.
    tint: i8,
    pale: Mat,
    metal: Mat,
    roof: Mat,
}

struct Pad {
    at: V2,
    half: V2,
    z: f64,
}

struct Land {
    seed: u64,
    sort: usize,
    pads: Vec<Pad>,
    /// Lines that water has cut into the rock.
    falls: Vec<(V2, V2)>,
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

impl Land {
    fn ridge(&self, x: f64, y: f64) -> f64 {
        let (mut s, mut k, mut f) = (0.0, 0.5, 0.012);
        for i in 0..5 {
            let n = 1.0 - size_of(2.0 * noise(x * f + 31.0 * i as f64, y * f + 17.0, self.seed + i as u64) - 1.0);
            s += k * n * n;
            k *= 0.5;
            f *= 2.1;
        }
        s
    }
    /// The height of the rock.
    fn high(&self, x: f64, y: f64) -> f64 {
        let r = self.ridge(x, y);
        // The cliff faces the open side; behind it the rock climbs.
        let wave = 15.0 * (noise(x * 0.021, 3.0, self.seed) - 0.5);
        // Pillars and clefts run down the face.
        let cleft = |f: f64, k: u64| 1.0 - size_of(2.0 * noise(x * f, y * f * 0.4, self.seed + k) - 1.0);
        let face = 9.0 * cleft(0.075, 21) + 4.0 * cleft(0.19, 22);
        let back = limit((y + 50.0 + wave - face) / 9.0, 0.0, 1.0);
        let climb = 36.0 + 34.0 * smooth(limit((y + 12.0) / 62.0, 0.0, 1.0));
        let peak = match self.sort {
            1 => 150.0,
            3 => 120.0,
            _ => 62.0,
        };
        let (dx, dy) = (x + 28.0, y - 158.0);
        let mount = peak * max(0.0, 1.0 - root(dx * dx + dy * dy) / if self.sort == 1 { 95.0 } else { 120.0 });
        let mut h = back * (climb + mount * (0.65 + 0.6 * r) + 26.0 * (r - 0.42));
        // The island ends all around, in lower rocks.
        let far = root(x * x * 0.82 + (y - 60.0) * (y - 60.0));
        let edge = 1.0 - smooth(limit((far - 128.0 - 34.0 * noise(x * 0.012, y * 0.012, self.seed + 9)) / 46.0, 0.0, 1.0));
        h *= edge;
        // Hard and soft beds of rock, tilted a little, make ledges.
        let bed = 7.5;
        let t = (h + 0.11 * x + 0.05 * y + 9.0 * r) / bed;
        let s = t - t.floor();
        h += bed * 0.62 * (smooth(limit((s - 0.35) / 0.4, 0.0, 1.0)) - s) * limit(h / 12.0, 0.0, 1.0);
        if self.sort == 2 {
            // A gorge between the houses and the castle's far side.
            let line = 78.0 + 9.0 * sin(y * 0.05);
            let g = 1.0 - smooth(limit((size_of(x - line) - 5.0) / 9.0, 0.0, 1.0));
            h *= 1.0 - 0.93 * g;
        }
        h += 9.0 * (r - 0.45) * if h > 2.0 { 1.0 } else { 0.4 };
        if self.sort == 3 {
            h = max(h, 1.6 + 5.0 * (r - 0.4)) + 2.0;
        } else {
            h -= 6.0 * (1.0 - min(1.0, max(h, 0.0) / 6.0));
        }
        for p in self.pads.iter() {
            let (u, v) = ((x - p.at.x) / p.half.x, (y - p.at.y) / p.half.y);
            let d = root(root(u * u * u * u + v * v * v * v));
            // The rock is cut steeply above a pad and falls steeply below it.
            let w = 1.0 - smooth(limit((d - 1.0) / 0.3, 0.0, 1.0));
            h = lerp(h, p.z, w);
        }
        for (a, b) in self.falls.iter() {
            let l = along(*a, *b);
            let (u, v) = ((x - a.x) * l.dx + (y - a.y) * l.dy, size_of((x - a.x) * l.dy - (y - a.y) * l.dx));
            if u > -4.0 && u < l.l && v < 9.0 {
                h = min(h, fall_bed(limit(u / l.l, 0.0, 1.0)) + 26.0 * smooth(limit((v - 3.4) / 5.6, 0.0, 1.0)));
            }
        }
        h
    }
}

/// How high the bed of a stream lies: pools, and falls between them.
fn fall_bed(u: f64) -> f64 {
    let n = 5.0;
    let k = min((u * n).floor(), n - 1.0);
    let s = smooth(limit((u * n - k - 0.72) / 0.28, 0.0, 1.0));
    72.0 - 14.4 * (k + s) - 1.0
}

/// Draws the rock, and what grows on it.
fn rock(m: &mut Model, l: &Land, c: &Cloth, rng: &mut Rng) {
    let half = 232.0;
    let n = if m.lod == 0 { 250 } else { 84 };
    let step = 2.0 * half / n as f64;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let (x, y) = (-half + i as f64 * step, 60.0 - half + j as f64 * step);
            // Off the even grid, so that the rock has no rows.
            let (a, b) = (x + step * 0.7 * (noise(x * 0.31, y * 0.31, l.seed + 40) - 0.5), y + step * 0.7 * (noise(x * 0.31, y * 0.31, l.seed + 41) - 0.5));
            let z = l.high(a, b);
            // Which way the face looks, and how steeply it falls.
            let (dx, dy) = (l.high(a + 2.4, b) - z, l.high(a, b + 2.4) - z);
            let fall = root(dx * dx + dy * dy) + 0.001;
            let steep = limit(fall / 1.6, 0.0, 1.0);
            // Strata: beds of harder rock stand out of the face, softer ones
            // weather back, and the bedding plane itself is not quite level.
            let tilt = (noise(a * 0.004, b * 0.004, l.seed + 50) - 0.5) * 0.09;
            let level = z + a * tilt + b * tilt * 0.6;
            let bed = sin(level * 0.21 + noise(a * 0.007, b * 0.007, l.seed + 51) * 6.0);
            let hard = noise(a * 0.02, b * 0.02, l.seed + 52) - 0.4;
            // Joints: the near-vertical cracks that make rock break in blocks.
            let joint = noise(a * 0.055, b * 0.055, l.seed + 53);
            let cut = if joint > 0.845 { (joint - 0.845) * 22.0 } else { 0.0 };
            // Pushed out along the downhill normal: where a bed stands proud
            // of a steep face, that is an overhang.
            let out = (bed * 2.4 * (0.4 + hard) + (noise(a * 0.09, b * 0.09, l.seed + 54) - 0.5) * 1.1 - cut) * steep;
            let (ox, oy) = (-dx / fall, -dy / fall);
            // A ledge wherever a hard bed meets a soft one above it.
            let ledge = -steep * 0.9 * max(0.0, bed) * max(0.0, hard) * 2.0;
            row.push(p3(a + ox * out, b + oy * out, z + ledge));
        }
        g.push(row);
    }
    let way = |i: usize, j: usize| -> V3 {
        let (a, b, c_, d) = (g[j][if i > 0 { i - 1 } else { 0 }], g[j][(i + 1).min(n)], g[if j > 0 { j - 1 } else { 0 }][i], g[(j + 1).min(n)][i]);
        unit(cross(sub(b, a), sub(d, c_)))
    };
    m.el(Kind::Terrain, "rock");
    let was = m.tint;
    for j in 0..n {
        for i in 0..n {
            let (a, b, d, e) = (g[j][i], g[j][i + 1], g[j + 1][i + 1], g[j + 1][i]);
            let top = max(max(a.z, b.z), max(d.z, e.z));
            if top < -3.0 {
                continue;
            }
            let (na, nb, nd, ne) = (way(i, j), way(i + 1, j), way(i + 1, j + 1), way(i, j + 1));
            let up = (na.z + nb.z + nd.z + ne.z) / 4.0;
            let mid = noise(a.x * 0.05, a.y * 0.05, l.seed + 77);
            let snow = if l.sort == 3 { 62.0 } else if l.sort == 1 { 125.0 } else { 999.0 };
            let mat = if top > snow + 24.0 * mid && up > 0.52 { Mat::Snow } else if up > 0.8 && mid > 0.34 && top > 4.0 { Mat::Grass } else { Mat::Granite };
            m.tint = if mat == Mat::Granite { limit(c.tint as f64 * 0.5 - 38.0 + 90.0 * (mid - 0.5) + 34.0 * (noise(a.x * 0.4, a.z * 0.5, l.seed + 78) - 0.5) - if top < 5.0 { 40.0 } else { 0.0 }, -125.0, 100.0) as i8 } else { (70.0 * (mid - 0.7) - if mat == Mat::Grass { 40.0 } else { 0.0 }) as i8 };
            // Bare rock breaks in flat faces; grass and snow lie soft.
            if mat == Mat::Granite {
                m.tri(mat, a, b, d);
                m.tri(mat, a, d, e);
            } else {
                m.tri_n(mat, a, b, d, na, nb, nd);
                m.tri_n(mat, a, d, e, na, nd, ne);
            }
        }
    }
    m.tint = was;
    // Talus: the rock that has already come down, heaped where a steep face
    // meets ground gentle enough to hold it.
    if m.lod == 0 {
        m.el(Kind::Terrain, "talus");
        // Its own stream of numbers, so that the buildings are laid out the
        // same whether or not the scree is drawn.
        let mut scree = Rng::new(l.seed + 601);
        let rng = &mut scree;
        for _ in 0..1400 {
            let (x, y) = (rng.range(-200.0, 200.0), rng.range(-70.0, 250.0));
            let z = l.high(x, y);
            if z < 1.0 {
                continue;
            }
            let (dx, dy) = (l.high(x + 3.0, y) - z, l.high(x, y + 3.0) - z);
            if root(dx * dx + dy * dy) > 1.1 {
                continue;
            }
            // Is there a face above this spot for the scree to have come off?
            let mut over = 0.0;
            for (ux, uy) in [(9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0), (6.4, 6.4), (-6.4, 6.4), (6.4, -6.4), (-6.4, -6.4)] {
                over = max(over, l.high(x + ux, y + uy) - z);
            }
            if over < 7.0 {
                continue;
            }
            let free = l.pads.iter().all(|p| size_of(x - p.at.x) > p.half.x * 1.2 || size_of(y - p.at.y) > p.half.y * 1.2);
            if !free {
                continue;
            }
            let r = rng.range(0.6, 1.1 + min(2.6, over * 0.08));
            m.tint = (-34.0 + 64.0 * (noise(x * 0.3, y * 0.3, l.seed + 61) - 0.5)) as i8;
            // Angular blocks, not boulders: rock breaks along its joints.
            let faces = 5 + (rng.next() % 3) as usize;
            let turn = rng.range(0.0, TAU);
            m.lathe(Mat::Granite, x, y, &[(0.0, z - r * 0.7), (r, z - r * 0.1), (r * 0.62, z + r * 0.7), (0.0, z + r * 0.95)], faces, turn, turn + TAU, 0);
        }
        m.tint = was;
    }
    m.el(Kind::Terrain, if l.sort == 3 { "ground" } else { "sea" });
    let r = 4600.0;
    if l.sort == 3 {
        let q = half - 6.0;
        for b in [[-r, -r, r, 60.0 - q], [-r, 60.0 + q, r, r], [-r, 60.0 - q, -q, 60.0 + q], [q, 60.0 - q, r, 60.0 + q]] {
            m.quad(Mat::Grass, p3(b[0], b[1], 1.6), p3(b[2], b[1], 1.6), p3(b[2], b[3], 1.6), p3(b[0], b[3], 1.6));
        }
    } else {
        m.quad(Mat::Water, p3(-r, -r, 0.0), p3(r, -r, 0.0), p3(r, r, 0.0), p3(-r, r, 0.0));
    }
    // Firs where the rock lets them stand.
    let leaves = m.leaves;
    m.leaves = if m.lod == 0 { 260 } else { 40 };
    let mut count = 0;
    for _ in 0..3000 {
        let (x, y) = (rng.range(-190.0, 190.0), rng.range(-60.0, 240.0));
        let z = l.high(x, y);
        let slope = size_of(l.high(x + 2.0, y) - z) + size_of(l.high(x, y + 2.0) - z);
        let free = l.pads.iter().all(|p| size_of(x - p.at.x) > p.half.x * 1.08 || size_of(y - p.at.y) > p.half.y * 1.08);
        if count < if m.lod == 0 { 330 } else { 40 } && free && z > 5.0 && slope < 3.0 && noise(x * 0.03, y * 0.03, l.seed + 5) > 0.4 {
            m.tree(x, y, z - 0.3, rng.range(6.0, 14.0), 1, rng);
            count += 1;
        }
    }
    if l.sort == 3 {
        for _ in 0..if m.lod == 0 { 260 } else { 20 } {
            let (x, y) = (rng.range(-400.0, 400.0), rng.range(-330.0, -190.0));
            m.tree(x, y, 1.6, rng.range(8.0, 15.0), 1, rng);
        }
    }
    m.leaves = leaves;
}

/// A round tower with lit windows, from the rock to its tip. Returns its top.
/// A round wall on the plan.
fn drawn_ring(m: &mut Model, x: f64, y: f64, r: f64, t: f64) {
    for i in 0..24 {
        let q = |k: usize| p2(x + r * cos(k as f64 / 24.0 * TAU), y + r * sin(k as f64 / 24.0 * TAU));
        m.line(0, q(i), q(i + 1), t);
    }
}

fn turret(m: &mut Model, c: &Cloth, x: f64, y: f64, z0: f64, z1: f64, r: f64, tip: usize, rng: &mut Rng) -> f64 {
    let was = m.tint;
    m.tint = c.tint;
    m.el(Kind::Wall, "round tower");
    let seg = if m.lod == 0 { 28 } else { 12 };
    let h = z1 - z0;
    // It narrows once, and swells under its battlements.
    m.lathe(c.stone, x, y, &[
        (r * 1.35, z0), (r * 1.08, z0 + min(9.0, h * 0.2)), (r * 1.0, z0 + h * 0.55), (r * 1.06, z0 + h * 0.555), (r * 0.92, z0 + h * 0.57), (r * 0.9, z1 - r * 0.9),
        (r * 1.24, z1), (r * 1.24, z1 + 1.3), (r * 1.1, z1 + 1.3), (r * 1.1, z1 + 0.1), (0.0, z1 + 0.1),
    ], seg, 0.0, TAU, 2);
    drawn_ring(m, x, y, r * 0.97, r * 0.2);
    let n = 12;
    m.el(Kind::Ornament, "battlement");
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64 * TAU, (i as f64 + 0.56) / n as f64 * TAU);
        m.tube(c.stone, x, y, r * 1.1, r * 1.24, z1 + 1.3, z1 + 2.3, 2, a, b);
        // Corbels under the walk.
        let a = (i as f64 + 0.28) / n as f64 * TAU;
        m.bar(c.stone, p3(x + r * 0.9 * cos(a), y + r * 0.9 * sin(a), z1 - r * 1.05), p3(x + r * 1.16 * cos(a), y + r * 1.16 * sin(a), z1 - 0.1), 0.35, 0.35);
    }
    // Slits that show light, winding up as the stair does.
    m.el(Kind::Window, "lit slits");
    let k = (h / 4.2) as usize;
    for i in 0..k {
        let a = -PI / 2.0 + 0.9 * i as f64 + x;
        let z = z0 + 5.0 + i as f64 * 4.2;
        if z > z1 - r - 1.0 {
            break;
        }
        let q = r * if z > z0 + h * 0.55 { 0.925 } else { 1.05 };
        for (e, mat, w) in [(0.02, c.stone, 0.95), (0.05, Mat::Lamp, 0.4)] {
            m.bar(mat, p3(x + (q + e) * cos(a), y + (q + e) * sin(a), z), p3(x + (q + e) * cos(a), y + (q + e) * sin(a), z + if w > 0.5 { 2.5 } else { 2.1 }), w, 0.12);
        }
    }
    m.tint = 0;
    let top = match tip {
        0 => {
            let t = r * 4.6;
            m.el(Kind::Roof, "cone roof");
            m.lathe(c.roof, x, y, &[(r * 1.42, z1 + 1.9), (r * 0.98, z1 + 4.0), (r * 0.42, z1 + t * 0.62), (0.0, z1 + t)], seg, 0.0, TAU, 2);
            m.lathe(c.metal, x, y, &[(0.14, z1 + t - 1.0), (0.3, z1 + t), (0.1, z1 + t + 0.8), (0.0, z1 + t + 3.4)], 6, 0.0, TAU, 0);
            if r > 4.5 {
                for i in 0..4 {
                    let a = (i as f64 + 0.5) / 4.0 * TAU;
                    let (u, v) = (x + r * 1.15 * cos(a), y + r * 1.15 * sin(a));
                    m.el(Kind::Wall, "corner turret");
                    m.tint = c.tint;
                    m.lathe(c.stone, u, v, &[(0.1, z1 - 5.0), (r * 0.24, z1 - 2.0), (r * 0.24, z1 + 5.0)], 12, 0.0, TAU, 2);
                    m.tint = 0;
                    m.lathe(c.roof, u, v, &[(r * 0.34, z1 + 4.8), (0.0, z1 + 4.8 + r * 1.5)], 12, 0.0, TAU, 2);
                }
            }
            z1 + t + 3.4
        }
        1 => {
            // Horns that lean out and then hook in.
            let t = r * 2.8;
            m.el(Kind::Ornament, "horns");
            m.tint = c.tint;
            for i in 0..7 {
                let a = i as f64 / 7.0 * TAU + x * 0.3;
                let tall = t * rng.range(0.8, 1.2);
                let path: Vec<V3> = (0..9).map(|k| {
                    let s = k as f64 / 8.0;
                    let q = r * (1.1 + 0.55 * sin(s * PI * 0.62) - 0.75 * s * s);
                    p3(x + q * cos(a), y + q * sin(a), z1 - 1.0 + tall * s)
                }).collect();
                pipe(m, c.stone, &path, &|s| 0.02 + r * 0.2 * (1.0 - s), 6);
            }
            m.tint = 0;
            m.el(Kind::Window, "fire in the crown");
            m.lathe(Mat::AmberLight, x, y, &[(r * 0.35, z1 + 0.4), (r * 0.5, z1 + 1.4), (r * 0.18, z1 + 3.4), (0.0, z1 + 4.6)], 9, 0.0, TAU, 1);
            z1 + t
        }
        2 => {
            let t = r * 6.0;
            m.el(Kind::Roof, "needle");
            m.lathe(c.roof, x, y, &[(r * 1.12, z1 + 1.2), (r * 0.8, z1 + t * 0.16), (r * 0.9, z1 + t * 0.165), (r * 0.34, z1 + t * 0.55), (0.0, z1 + t)], 8, PI / 8.0, TAU + PI / 8.0, 2);
            m.el(Kind::Ornament, "hooks");
            for i in 0..8 {
                let a = PI / 8.0 + i as f64 / 8.0 * TAU;
                for k in 0..if m.lod == 0 { 6 } else { 2 } {
                    let s = 0.2 + 0.11 * k as f64;
                    let q = if s < 0.55 { lerp(r * 0.9, r * 0.34, (s - 0.165) / 0.385) } else { r * 0.34 * (1.0 - (s - 0.55) / 0.45) };
                    let w = r * 0.24 * (1.0 - s * 0.6);
                    m.bar(c.metal, p3(x + q * cos(a), y + q * sin(a), z1 + t * s), p3(x + (q + w) * cos(a), y + (q + w) * sin(a), z1 + t * s + w * 1.1), 0.16, 0.16);
                }
            }
            z1 + t
        }
        3 => {
            m.el(Kind::Ornament, "flag");
            m.drum(c.metal, x, y, 0.1, z1, z1 + 9.0, 6);
            m.quad(Mat::RedPaint, p3(x, y, z1 + 6.4), p3(x + 3.4, y + 0.5, z1 + 6.1), p3(x + 3.4, y + 0.5, z1 + 8.4), p3(x, y, z1 + 8.8));
            z1 + 9.0
        }
        _ => {
            m.el(Kind::CurtainWall, "beacon");
            m.lathe(Mat::Glazing, x, y, &[(r * 0.86, z1 + 0.1), (r * 1.02, z1 + r * 1.3), (r * 0.5, z1 + r * 2.4), (0.0, z1 + r * 2.7)], 16, 0.0, TAU, 1);
            m.drum(Mat::Lamp, x, y, r * 0.25, z1 + 0.3, z1 + r * 1.9, 8);
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU;
                let e = |q: f64, z: f64| p3(x + q * cos(a), y + q * sin(a), z);
                m.bar(c.metal, e(r * 0.88, z1), e(r * 1.04, z1 + r * 1.3), 0.2, 0.2);
                m.bar(c.metal, e(r * 1.04, z1 + r * 1.3), e(r * 0.52, z1 + r * 2.4), 0.2, 0.2);
                m.bar(c.metal, e(r * 0.52, z1 + r * 2.4), e(0.0, z1 + r * 2.75), 0.2, 0.2);
            }
            m.lathe(c.metal, x, y, &[(0.2, z1 + r * 2.6), (0.0, z1 + r * 4.6)], 6, 0.0, TAU, 0);
            z1 + r * 4.6
        }
    };
    m.tint = was;
    top
}

/// The outline of a deck of the cliff house.
fn outline(sort: usize, r: f64, long: f64, turn: f64, n: usize) -> Vec<V2> {
    let mut out = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        let (u, v) = (cos(a), sin(a));
        let k = match sort {
            0 => 1.0,
            1 => 1.0 / root(root(u * u * u * u + v * v * v * v)),
            2 => {
                // Three sides that meet in soft points.
                let b = a + PI / 2.0;
                let t = b - (b / (TAU / 3.0)).floor() * (TAU / 3.0) - PI / 3.0;
                min(0.68 / cos(t), 1.22)
            }
            3 => 1.0 + 0.13 * cos(5.0 * a + turn),
            _ => {
                let b = a + turn;
                let t = b - (b / (TAU / 7.0)).floor() * (TAU / 7.0) - PI / 7.0;
                0.94 / cos(t)
            }
        };
        out.push(p2(r * long * k * u, r * k * v));
    }
    out
}

fn moved(p: &Vec<V2>, at: V2, k: f64) -> Vec<V2> {
    p.iter().map(|v| p2(at.x + v.x * k, at.y + v.y * k)).collect()
}

/// A slab with a deep soft edge.
fn slab(m: &mut Model, mat: Mat, p: &Vec<V2>, at: V2, z: f64, t: f64) {
    m.el(Kind::Slab, "deck");
    let mut g = Vec::new();
    for (k, zz) in [(0.93, z - t), (0.985, z - t * 0.82), (1.0, z - t * 0.45), (0.995, z - t * 0.1), (0.985, z)] {
        let mut row: Vec<V3> = moved(p, at, k).iter().map(|v| p3(v.x, v.y, zz)).collect();
        row.push(row[0]);
        g.push(row);
    }
    m.grid(mat, &g, true, 1);
    m.cap(mat, &moved(p, at, 0.93), z - t, false);
    m.cap(mat, &moved(p, at, 0.985), z, true);
}

fn ring(m: &mut Model, mat: Mat, a: &Vec<V2>, b: &Vec<V2>, z: f64) {
    for i in 0..a.len() {
        let j = (i + 1) % a.len();
        m.quad(mat, p3(a[i].x, a[i].y, z), p3(b[i].x, b[i].y, z), p3(b[j].x, b[j].y, z), p3(a[j].x, a[j].y, z));
    }
}

/// Glass around a floor, with fins that carry the deck above.
fn glass(m: &mut Model, c: &Cloth, p: &Vec<V2>, z: f64, h: f64, solid: &dyn Fn(V2) -> bool, gone: &dyn Fn(V2) -> bool) {
    m.el(Kind::CurtainWall, "curved glass");
    let n = p.len();
    for i in 0..n {
        let l = along(p[i], p[(i + 1) % n]);
        if gone(p[i]) {
            continue;
        }
        m.line(if solid(p[i]) { 0 } else { 1 }, p[i], p[(i + 1) % n], if solid(p[i]) { 0.3 } else { 0.12 });
        if solid(p[i]) {
            m.block(c.pale, &l, 0.0, l.l, -0.3, 0.0, z, z + h);
            continue;
        }
        m.block(Mat::Glass, &l, 0.0, l.l, -0.04, 0.0, z, z + h);
        if i % 2 == 0 {
            m.block(c.metal, &l, -0.05, 0.05, -0.12, 0.1, z, z + h);
        }
    }
    m.el(Kind::CurtainWall, "glass rail");
    for i in 0..n {
        if gone(p[i]) {
            continue;
        }
        let l = along(p[i], p[(i + 1) % n]);
        m.block(c.metal, &l, 0.0, l.l, -0.1, 0.06, z, z + 0.1);
        m.block(c.metal, &l, 0.0, l.l, -0.1, 0.06, z + h - 0.12, z + h);
    }
}

struct Deck {
    at: V2,
    r: f64,
    long: f64,
    z: f64,
}

/// A room of a round floor: its name, its share of the circle, and its door:
/// 0 to the hall, 1 to the next room, 2 to the one before, 3 an open side.
type Slice = (&'static str, f64, usize);

const DAY: [&[Slice]; 3] = [
    &[("wine cellar", 30.0, 0), ("kitchen", 50.0, 3), ("dining room", 50.0, 3), ("living room", 92.0, 3), ("laboratory", 62.0, 0), ("cloakroom", 28.0, 0)],
    &[("home cinema", 44.0, 0), ("kitchen", 52.0, 3), ("living room", 94.0, 3), ("dining room", 50.0, 3), ("music room", 44.0, 0), ("cloakroom", 28.0, 0)],
    &[("cloakroom", 28.0, 0), ("gym", 52.0, 0), ("laboratory", 60.0, 0), ("living room", 92.0, 3), ("dining room", 48.0, 3), ("kitchen", 46.0, 3)],
];
const NIGHT: [&[Slice]; 2] = [
    &[("bathroom", 34.0, 1), ("bedroom", 62.0, 0), ("family room", 70.0, 3), ("bedroom", 62.0, 0), ("bathroom", 34.0, 2), ("utility room", 30.0, 0)],
    &[("utility room", 30.0, 0), ("study", 46.0, 0), ("bedroom", 60.0, 0), ("bathroom", 34.0, 2), ("family room", 66.0, 3), ("gym", 50.0, 0)],
];
const TOP: [&[Slice]; 2] = [
    &[("wardrobe", 46.0, 1), ("main bedroom", 98.0, 0), ("bathroom", 58.0, 2), ("study", 70.0, 0)],
    &[("study", 64.0, 0), ("bathroom", 54.0, 1), ("main bedroom", 98.0, 0), ("wardrobe", 48.0, 2)],
];

/// How far it is from a point inside an outline to its edge.
fn reach(p: &Vec<V2>, from: V2, a: f64) -> f64 {
    let (u, v) = (cos(a), sin(a));
    let mut far = 0.0;
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        let (e, f) = (p2(r.x - q.x, r.y - q.y), p2(q.x - from.x, q.y - from.y));
        let det = u * -e.y + v * e.x;
        if size_of(det) < 1.0e-9 {
            continue;
        }
        let t = (f.x * -e.y + f.y * e.x) / det;
        let s = (u * f.y - v * f.x) / det;
        if s > -1.0e-6 && s < 1.0 + 1.0e-6 && t > far {
            far = t;
        }
    }
    far
}

fn arctan(y: f64, x: f64) -> f64 {
    let a = angle(y, x);
    if a < 0.0 { a + TAU } else { a }
}

/// A place to build the suits: benches, tubes of glass and rings of light.
fn laboratory(m: &mut Model, r: [f64; 4], h: f64) {
    let (w, cx) = (r[2] - r[0], (r[0] + r[2]) / 2.0);
    m.el(Kind::Furniture, "suits in glass tubes");
    let n = max(2.0, (w / 1.7).floor()) as usize;
    for i in 0..n {
        let x = lerp(r[0] + 0.7, r[2] - 0.7, i as f64 / (n - 1) as f64);
        let y = r[3] - 1.2;
        m.drum(Mat::DarkMetal, x, y, 0.62, 0.0, 0.18, 20);
        m.tube(Mat::Lamp, x, y, 0.5, 0.56, 0.18, 0.21, 20, 0.0, TAU);
        m.tube(Mat::Glass, x, y, 0.55, 0.57, 0.18, 2.45, 20, 0.0, TAU);
        m.drum(Mat::DarkMetal, x, y, 0.62, 2.45, 2.6, 20);
        let mat = [Mat::RedPaint, Mat::Chrome, Mat::Gold][i % 3];
        for s in [-1.0, 1.0] {
            m.lathe(mat, x + s * 0.12, y, &[(0.0, 0.2), (0.1, 0.22), (0.07, 0.6), (0.1, 1.0), (0.0, 1.05)], 10, 0.0, TAU, 1);
            m.lathe(mat, x + s * 0.29, y, &[(0.0, 0.85), (0.06, 0.9), (0.05, 1.2), (0.1, 1.48), (0.0, 1.58)], 10, 0.0, TAU, 1);
        }
        m.lathe(mat, x, y, &[(0.0, 0.95), (0.15, 1.0), (0.14, 1.15), (0.22, 1.42), (0.12, 1.55), (0.0, 1.58)], 12, 0.0, TAU, 1);
        m.lathe(Mat::Gold, x, y, &[(0.0, 1.55), (0.1, 1.62), (0.11, 1.75), (0.0, 1.87)], 12, 0.0, TAU, 1);
        m.drum(Mat::Lamp, x, y - 0.2, 0.04, 1.3, 1.36, 8);
    }
    m.el(Kind::Furniture, "workbench");
    let y = (r[1] + r[3]) / 2.0 - 0.6;
    let k = min(w * 0.36, 2.2);
    m.cube(Mat::DarkMetal, cx - k, y - 0.45, 0.82, cx + k, y + 0.45, 0.9);
    for s in [-1.0, 1.0] {
        m.cube(Mat::DarkMetal, cx + s * k * 0.8 - 0.2, y - 0.35, 0.0, cx + s * k * 0.8 + 0.2, y + 0.35, 0.82);
        m.cube(Mat::Screen, cx + s * k * 0.5 - 0.42, y + 0.2, 1.05, cx + s * k * 0.5 + 0.42, y + 0.23, 1.6);
        m.cube(Mat::Lamp, cx + s * k * 0.5 - 0.38, y + 0.18, 1.1, cx + s * k * 0.5 + 0.38, y + 0.2, 1.13);
    }
    m.tube(Mat::Gold, cx, y, 0.14, 0.2, 0.9, 1.0, 20, 0.0, TAU);
    m.tube(Mat::Lamp, cx, y, 0.06, 0.12, 0.9, 1.0, 16, 0.0, TAU);
    m.el(Kind::Furniture, "rings of light");
    for q in [0.7, 1.25] {
        m.tube(Mat::Lamp, cx, y, q, q + 0.05, h - 0.35, h - 0.3, 32, 0.0, TAU);
    }
}

/// The foot of the great tower: a lobby with a lift and an exit stair on each
/// floor of the cliff house, and both of them on up to the ward.
fn tower_foot(m: &mut Model, c: &Cloth, t: V2, z0: f64, zc: f64) {
    m.place(t.x, t.y, 0.0, 0.0);
    m.tint = c.tint;
    m.el(Kind::Wall, "tower foot");
    m.tube(c.stone, 0.0, 0.0, 5.9, 6.9, z0 - 5.0, z0, 32, 0.0, TAU);
    // The door is a gap in the wall, turned to the lobby.
    let mid = -PI / 2.0 + 0.41;
    let g = 0.13;
    for f in 0..3 {
        let z = z0 + 4.0 * f as f64;
        m.tube(c.stone, 0.0, 0.0, 5.9, 6.9, z, z + 4.0, 32, mid + g, mid + TAU - g);
        m.tube(c.stone, 0.0, 0.0, 5.9, 6.9, z + 2.4, z + 4.0, 2, mid - g, mid + g);
        m.storey = f;
        for i in 0..24 {
            let q = |k: usize| {
                let a = lerp(mid + g, mid + TAU - g, k as f64 / 24.0);
                p2(6.4 * cos(a), 6.4 * sin(a))
            };
            m.line(0, q(i), q(i + 1), 1.0);
        }
    }
    m.tint = 0;
    if m.lod == 0 {
        let n = ((zc - z0) / 4.0) as usize;
        for f in 0..n + 1 {
            let z = z0 + 4.0 * f as f64;
            m.storey = f as i32;
            m.el(Kind::Slab, "floor slab");
            let mut holes = vec![[1.45, -2.2, 3.9, -0.4]];
            if f > 0 {
                holes.push([-1.35, -3.4, 1.25, 1.0]);
            }
            deck(m, Mat::Concrete, [-4.1, -4.1, 4.1, 4.1], z - 0.3, z, &holes);
            if f == n {
                break;
            }
            m.exit_stair(-1.35, -4.6, z, 4.0, 1.2, false);
            m.lift(1.5, -2.2, z - if f > 0 { 0.3 } else { 0.0 }, 4.0, false, f == 0);
            m.wall(Kind::Partition, Mat::Interior, p2(1.38, -5.7), p2(1.38, 1.1), z, 3.7, 0.2, &[door(1.75, 0.95, 2.1)]);
            m.wall(Kind::Partition, Mat::Interior, p2(-1.45, -5.6), p2(-1.45, 1.1), z, 3.7, 0.2, &[]);
        }
    }
    m.storey = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// Plans a round floor. A hall in the middle opens to the tower; the rooms
/// fan out from it, each with its own share of the view.
fn fan_plan(m: &mut Model, c: &Cloth, inner: &Vec<V2>, back: V2, z: f64, clear: f64, rooms: &[Slice], tower: V2, ground: bool, solid: &dyn Fn(V2) -> bool, rng: &mut Rng) -> Vec<(f64, f64)> {
    let n = inner.len();
    let mut least = 1.0e9;
    for i in 0..24 {
        least = min(least, reach(inner, back, i as f64 / 24.0 * TAU));
    }
    let hub = limit(least * 0.34, 3.0, 5.4);
    // The side of the tower belongs to the hall.
    let gate = p2(tower.x + 2.6, tower.y - 6.0);
    let (dx, dy) = (tower.x - back.x, tower.y - back.y);
    let far = root(dx * dx + dy * dy);
    let s = min(7.1 / far, 0.95);
    let half = angle(s, root(1.0 - s * s));
    let mid = arctan(dy, dx);
    let gate_at = arctan(gate.y - back.y, gate.x - back.x);
    let gate_far = dist2(gate, back);
    let a0 = min(mid - half, gate_at - 1.5 / gate_far) - 0.02;
    let a1 = max(mid + half, gate_at + 1.5 / gate_far) + 0.02;
    let mut list: Vec<Slice> = rooms.to_vec();
    if rng.chance(0.5) {
        list.reverse();
        for r in list.iter_mut() {
            r.2 = [0, 2, 1, 3][r.2];
        }
    }
    let mut sum = 0.0;
    for r in list.iter_mut() {
        r.1 *= rng.range(0.9, 1.1);
        sum += r.1;
    }
    let share = (TAU - (a1 - a0)) / sum;
    let mut turn = vec![a1];
    for r in list.iter() {
        turn.push(turn[turn.len() - 1] + r.1 * share);
    }
    let at = |a: f64, q: f64| p2(back.x + q * cos(a), back.y + q * sin(a));
    let area = |q: &[V2]| {
        let mut s = 0.0;
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            s += (a.x * b.y - b.x * a.y) / 2.0;
        }
        size_of(s)
    };
    let shape = |m: &mut Model, name: &str, q: [V2; 4], size: f64, load: f64, live: bool| {
        let s = m.space(name, 0.0, 0.0, 1.0, 1.0, clear, load, live);
        m.spaces[s].corners = q;
        m.spaces[s].level = z;
        m.spaces[s].area = size;
        s
    };
    let gate_in = min(gate_far, reach(inner, back, gate_at));
    let hall = {
        let q = [at(a0, hub), at(a1, hub), at(a1 + 2.0, hub), at(a1 + 4.0, hub)];
        let mut ring_ = Vec::new();
        for a in turn.iter() {
            ring_.push(at(*a, hub));
        }
        let size = area(&ring_) + max(0.0, gate_in - hub) * 3.0;
        shape(m, "hall", q, size, 18.58, false)
    };
    m.check("corridor.width", 2.4, 1.118, false);
    let mut ids = Vec::new();
    let mut lit = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    let mut bright = Vec::new();
    for i in 0..list.len() {
        let (a, b) = (turn[i], turn[i + 1]);
        let mut edge = vec![at(b, hub), at(a, hub)];
        for k in 0..13 {
            let t = lerp(a, b, k as f64 / 12.0);
            edge.push(at(t, reach(inner, back, t)));
        }
        let name = list[i].0;
        let live = matches!(name, "living room" | "dining room" | "kitchen" | "bedroom" | "main bedroom" | "study" | "music room" | "family room");
        if live {
            bright.push((a, b));
        }
        let mut glass_ = 0.0;
        for k in 0..n {
            let (q, r) = (inner[k], inner[(k + 1) % n]);
            let w = arctan((q.y + r.y) / 2.0 - back.y, (q.x + r.x) / 2.0 - back.x);
            let w = if w < a { w + TAU } else { w };
            if w < b && (live || !solid(q)) {
                glass_ += dist2(q, r) * (clear - 0.2);
            }
        }
        let load = if live || name == "laboratory" || name == "gym" || name == "home cinema" { 18.58 } else { 0.0 };
        let (ra, rb) = (reach(inner, back, a), reach(inner, back, b));
        let size = area(&edge);
        // A room where people stay needs daylight. Where the rock leaves the
        // wall behind a slice solid, the plan puts a store there instead.
        let (name, live, load) = if live && glass_ < 0.085 * size { ("store", false, 0.0) } else { (name, live, load) };
        names.push(name);
        let s = shape(m, name, [at(a, hub), at(a, ra), at(b, rb), at(b, hub)], size, load, live);
        m.spaces[s].glazing = glass_;
        ids.push(s);
        lit.push(glass_);
    }
    for i in 0..list.len() {
        let (a, b) = (turn[i], turn[i + 1]);
        let (_, _, how) = list[i];
        let name = names[i];
        let (p, q) = (at(a, hub), at(b, hub));
        // The wall to the hall is of the castle's stone.
        let l = dist2(p, q);
        let c_ = p2((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
        let mut o = Vec::new();
        if how == 0 {
            o.push(door(l / 2.0, 1.0, 2.2));
            planned::way(m, hall, ids[i], c_.x, c_.y, 1.0);
        }
        if how == 3 {
            let w = limit(l - 0.9, 1.2, 4.2);
            o.push(void(l / 2.0, w, 0.0, 2.6, Top::Flat));
            m.link(hall, ids[i], c_.x, c_.y, w);
        }
        m.tint = c.tint / 2;
        m.wall(Kind::Partition, c.stone, p, q, z, clear, 0.35, &o);
        m.tint = 0;
        // The wall towards the next room.
        if i + 1 < list.len() {
            let far = reach(inner, back, b) - 0.06;
            let e = at(b, far);
            let u = min(hub * 0.0 + (far - hub) * 0.42, 3.4);
            let open = how == 3 && list[i + 1].2 == 3;
            let mut o = Vec::new();
            if how == 1 || list[i + 1].2 == 2 {
                o.push(door(u, 0.95, 2.1));
                let d = at(b, hub + u);
                planned::way(m, ids[i], ids[i + 1], d.x, d.y, 0.95);
            }
            if open {
                // Rooms for the day run into each other behind the glass.
                let w = max(1.4, (far - hub) * 0.55);
                o.push(void(far - hub - w / 2.0 - 0.5, w, 0.0, 2.7, Top::Flat));
                let d = at(b, far - w / 2.0 - 0.5);
                m.link(ids[i], ids[i + 1], d.x, d.y, w);
            }
            m.wall(Kind::Partition, Mat::Partition, at(b, hub), e, z, clear, 0.18, &o);
        }
        // The best rectangle in the slice takes the furniture.
        let (mid, f) = ((a + b) / 2.0, (b - a) / 2.0);
        let near = hub * cos(f) + 0.25;
        let slope = sin(f) / cos(f);
        let mut best = (0.0, [0.0, 0.0, 0.0, 0.0]);
        for k in 0..24 {
            let far = reach(inner, back, mid);
            let y0 = lerp(near, far, k as f64 / 24.0);
            let w = min(y0 * slope - 0.12, 6.5);
            if w < 0.6 {
                continue;
            }
            let mut y1 = far;
            for j in 0..7 {
                let x = w * (j as f64 / 3.0 - 1.0);
                for _ in 0..12 {
                    if reach(inner, back, mid - angle(x, y1)) < root(x * x + y1 * y1) + 0.12 {
                        y1 -= 0.35;
                    }
                }
            }
            let size = min(2.0 * w, y1 - y0) * root(max(0.0, 2.0 * w * (y1 - y0)));
            if y1 > y0 && size > best.0 {
                best = (size, [-w, y0, w, y1]);
            }
        }
        let r = best.1;
        if best.0 <= 0.0 {
            continue;
        }
        m.place(back.x, back.y, z + 0.03, mid - PI / 2.0);
        let glazed = lit[i] > 1.0;
        let mut ways = vec![(false, near - 0.25, 0.0, if how == 3 { 2.4 } else { 1.0 })];
        if how == 1 || i > 0 && list[i - 1].2 == 1 || how == 2 || i + 1 < list.len() && list[i + 1].2 == 2 {
            let at_ = hub + 2.6;
            for (yes, s) in [(how == 1 || i + 1 < list.len() && list[i + 1].2 == 2, -1.0), (how == 2 || i > 0 && list[i - 1].2 == 1, 1.0)] {
                if yes {
                    ways.push((true, s * r[2], limit(at_ * cos(f), r[1] + 0.6, r[3] - 0.6), 1.0));
                }
            }
        }
        if name == "laboratory" {
            laboratory(m, r, clear);
            // The set pieces stand where they stand; the rest of the room is
            // furnished and finished by the shared rules.
            let mut room = Room::new(r, 0.0, clear, [false, false, glazed, false], ways, Look::HighTech);
            room.bar_off([r[0], r[3] - 2.1, r[2], r[3]]);
            let (lx, ly) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0 - 0.6);
            let lk = min((r[2] - r[0]) * 0.36, 2.2) + 0.45;
            room.bar_off([lx - lk, ly - 1.0, lx + lk, ly + 0.9]);
            furnish(m, "laboratory", &mut room, rng);
        } else {
            let mut room = Room::new(r, 0.0, clear, [false, false, glazed, false], ways, Look::Modern);
            furnish(m, if name == "cloakroom" { "toilet" } else { name }, &mut room, rng);
        }
        m.place(0.0, 0.0, 0.0, 0.0);
    }
    // The walls of the hall towards the tower.
    for a in [a0, a1] {
        let far = reach(inner, back, a) - 0.06;
        if far > hub + 0.3 {
            m.wall(Kind::Partition, Mat::Partition, at(a, hub), at(a, far), z, clear, 0.18, &[]);
        }
    }
    m.stand_on(z);
    let lobby = m.space("tower lobby", tower.x + 1.4, tower.y - 5.6, tower.x + 4.0, tower.y - 2.2, clear, 0.0, false);
    let stair = m.space("exit stair in the tower", tower.x - 1.4, tower.y - 4.7, tower.x + 1.3, tower.y + 1.0, clear, 0.0, false);
    m.spaces[stair].exit = true;
    planned::way(m, hall, lobby, gate.x, gate.y, 1.2);
    planned::way(m, lobby, stair, tower.x + 1.38, tower.y - 3.95, 0.95);
    if gate_far > gate_in + 0.2 {
        // A glass link closes the gap to the tower.
        let l = along(at(gate_at, gate_in - 0.4), gate);
        m.el(Kind::CurtainWall, "glass link");
        m.block(c.pale, &l, 0.0, l.l, -1.5, 1.5, z - 0.4, z + 0.03);
        m.block(c.pale, &l, 0.0, l.l, -1.5, 1.5, z + clear - 0.1, z + clear + 0.2);
        for v in [-1.45, 1.41] {
            m.block(Mat::Glass, &l, 0.0, l.l, v, v + 0.04, z, z + clear);
        }
    }
    if ground {
        for i in 0..list.len() {
            if list[i].0 == "living room" {
                let a = (turn[i] + turn[i + 1]) / 2.0 + 0.2;
                let q = at(a, reach(inner, back, a));
                planned::way(m, ids[i], OUTSIDE, q.x, q.y, 1.8);
            }
        }
    }
    // Something to walk around in the hall.
    m.el(Kind::Furniture, "sculpture in the hall");
    m.drum(c.stone, back.x, back.y, 0.75, z + 0.03, z + 0.5, 24);
    for i in 0..18 {
        let s = |k: usize| {
            let t = k as f64 / 18.0 * TAU;
            p3(back.x + 0.5 * cos(t), back.y + 0.5 * sin(t) * cos(t * 0.5), z + 1.35 + 0.7 * sin(t))
        };
        m.bar(Mat::Gold, s(i), s((i + 1) % 18), 0.09, 0.09);
    }
    m.el(Kind::Furniture, "ring lamp");
    m.tube(Mat::Lamp, back.x, back.y, hub * 0.5, hub * 0.5 + 0.09, z + clear - 0.4, z + clear - 0.34, 40, 0.0, TAU);
    bright
}

/// The cliff house: decks one above another, each a hall with rooms that fan
/// out behind curved glass, joined by the tower's stair and lift. Returns
/// the roof.
fn cliff_house(m: &mut Model, l: &Land, c: &Cloth, sort: usize, water: usize, tower: V2, z0: f64, rng: &mut Rng) -> f64 {
    let h = 4.0;
    let decks = [
        Deck { at: p2(0.0, -15.0), r: 23.0, long: 1.18, z: z0 },
        Deck { at: p2(-7.0, -10.0), r: 18.5, long: 1.15, z: z0 + h },
        Deck { at: p2(1.5, -8.0), r: 15.5, long: 1.12, z: z0 + 2.0 * h },
    ];
    let n = if m.lod == 0 { 84 } else { 32 };
    let turn = rng.range(0.0, TAU);
    let full = m.lod == 0;
    let plans: [&[Slice]; 3] = [DAY[rng.below(3)], NIGHT[rng.below(2)], TOP[rng.below(2)]];
    for (f, d) in decks.iter().enumerate() {
        m.storey = f as i32;
        let p = outline(sort, d.r, d.long, turn + f as f64 * 0.6, n);
        slab(m, c.pale, &p, d.at, d.z, if f == 0 { 1.5 } else { 0.95 });
        // The walk outside the glass is wide towards the view.
        let back = p2(d.at.x, d.at.y + d.r * 0.1);
        let inner = moved(&p, back, 0.76);
        ring(m, if f == 0 { Mat::FloorStone } else { Mat::FloorWood }, &moved(&p, back, 0.02), &inner, d.z + 0.03);
        let clear = h - 0.95;
        let shut = |v: V2| v.y > d.at.y + d.r * 0.42;
        // Rooms to live in have glass even on the side of the rock.
        let bright = if full { fan_plan(m, c, &inner, back, d.z, clear, plans[f], tower, f == 0, &shut, rng) } else { Vec::new() };
        let shut = |v: V2| {
            let a = arctan(v.y - back.y, v.x - back.x);
            shut(v) && !bright.iter().any(|r| (a > r.0 && a < r.1) || (a + TAU > r.0 && a + TAU < r.1))
        };
        glass(m, c, &inner, d.z, clear, &shut, &|v| dist2(v, tower) < 6.5 || dist2(v, p2(tower.x + 2.6, tower.y - 6.0)) < 1.5);
        if f < 2 {
            // Its roof reaches past the deck above and is planted.
            slab(m, c.pale, &moved(&p, p2(0.0, 0.0), 0.82), back, d.z + h - 0.02, 0.93);
            m.el(Kind::Terrain, "planted roof");
            m.cap(Mat::Grass, &moved(&p, back, 0.75), d.z + h - 0.005, true);
        }
        let e = moved(&p, d.at, 0.965);
        m.el(Kind::Railing, "guard");
        m.check("guard.height", 1.25, 1.067, false);
        for i in 0..n {
            let q = along(e[i], e[(i + 1) % n]);
            m.block(Mat::Glass, &q, 0.0, q.l, -0.015, 0.015, d.z, d.z + 1.22);
            m.block(c.metal, &q, 0.0, q.l, -0.03, 0.03, d.z + 1.22, d.z + 1.25);
        }
        if f == 0 || water == 3 {
            // Water up to the edge, on the side of the sea.
            m.el(Kind::Slab, "edge pool");
            m.check("pool.barrier", 1.25, 1.219, false);
            let (a, b) = (moved(&p, d.at, 0.86), moved(&p, d.at, 0.952));
            for i in 0..n {
                let j = (i + 1) % n;
                let s = (i as f64 + 0.5) / n as f64;
                if s > 0.57 && s < 0.9 {
                    let z = d.z + 0.1;
                    m.quad(Mat::Water, p3(a[i].x, a[i].y, z), p3(b[i].x, b[i].y, z), p3(b[j].x, b[j].y, z), p3(a[j].x, a[j].y, z));
                    let q = along(a[i], a[j]);
                    m.block(c.pale, &q, -0.02, q.l + 0.02, -0.25, 0.0, d.z, d.z + 0.16);
                    let q = along(b[i], b[j]);
                    m.block(c.pale, &q, -0.02, q.l + 0.02, 0.0, 0.12, d.z, d.z + 0.1);
                }
            }
        }
    }
    if full {
        // Slender columns inside the glass carry the decks.
        let mut floors = Vec::new();
        for (f, d) in decks.iter().enumerate() {
            let p = outline(sort, d.r, d.long, turn + f as f64 * 0.6, 48);
            let edge: Vec<V2> = moved(&p, p2(d.at.x, d.at.y + d.r * 0.1), 0.86);
            floors.push(Plate { edge, hold: vec![[tower.x - 4.6, tower.y - 4.6, tower.x + 4.6, tower.y + 4.6]], shun: Vec::new(), must: Vec::new(), z: d.z, h });
        }
        let grid = Grid { step: 7.0, reach: 5.4, inset: 0.8, load: 16.0, skin: 0.0 };
        for (f, row) in frame::frame(&floors, &grid).iter().enumerate() {
            m.storey = f as i32;
            frame::raise(m, Mat::Concrete, row, floors[f].z, h, 0.95, false);
        }
    }
    // Ribs of concrete lean out of the cliff under the lowest deck.
    m.storey = 0;
    let d = &decks[0];
    let p = outline(sort, d.r, d.long, turn, 28);
    m.el(Kind::Beam, "ribs under the deck");
    for v in moved(&p, d.at, 0.9).iter() {
        let e = p3(v.x, v.y, d.z - 1.3);
        if l.high(v.x, v.y) > d.z - 3.0 {
            continue;
        }
        let k = p2(lerp(v.x, 0.0, 0.42), min(v.y + 24.0, -14.0));
        let foot_z = l.high(k.x, k.y);
        let foot_z = min(foot_z, d.z - 9.0) - 1.0;
        let path: Vec<V3> = (0..9).map(|i| {
            let s = i as f64 / 8.0;
            p3(lerp(k.x, e.x, s), lerp(k.y, e.y, s), lerp(foot_z, e.z, 1.0 - (1.0 - s) * (1.0 - s)))
        }).collect();
        pipe(m, c.pale, &path, &|s| 1.15 - 0.55 * s, 8);
    }
    // The roof is a deck as well, planted, with a skylight.
    let d = &decks[2];
    let z = d.z + h;
    m.storey = 3;
    let p = outline(sort, d.r * 0.98, d.long, turn + 1.8, n);
    slab(m, c.pale, &p, d.at, z, 0.95);
    m.el(Kind::Terrain, "roof garden");
    m.cap(Mat::Grass, &moved(&p, d.at, 0.78), z + 0.12, true);
    m.el(Kind::Railing, "guard");
    m.check("guard.height", 1.25, 1.067, false);
    let e = moved(&p, d.at, 0.94);
    for i in 0..n {
        let q = along(e[i], e[(i + 1) % n]);
        m.block(Mat::Glass, &q, 0.0, q.l, -0.015, 0.015, z, z + 1.25);
    }
    for _ in 0..26 {
        let a = rng.range(0.0, TAU);
        let k = d.r * rng.range(0.4, 0.74);
        bush(m, p3(d.at.x + k * cos(a), d.at.y + k * sin(a), z + 0.1), rng.range(0.5, 1.0), rng);
    }
    z
}

/// Water that runs down its bed, in strands that break on the ledges.
fn fall(m: &mut Model, l: &Land, from: V2, to: V2, w: f64, rng: &mut Rng) {
    m.el(Kind::Terrain, "waterfall");
    let n = 170;
    let line = along(from, to);
    let at = |u: f64, v: f64, z: f64| { let q = line.flat(u, v); p3(q.x, q.y, z) };
    let mut z = Vec::new();
    let mut last = 1.0e9;
    for i in 0..n + 1 {
        let u = line.l * i as f64 / n as f64;
        let q = line.flat(u, 0.0);
        last = min(last, max(l.high(q.x, q.y) + 0.7, 0.12));
        z.push(last);
    }
    for i in 0..n {
        let (u0, u1) = (line.l * i as f64 / n as f64, line.l * (i + 1) as f64 / n as f64);
        let steep = z[i] - z[i + 1] > 0.5;
        m.quad(if steep { Mat::Snow } else { Mat::Water }, at(u0, -w, z[i]), at(u0, w, z[i]), at(u1, w, z[i + 1]), at(u1, -w, z[i + 1]));
        if steep {
            for _ in 0..3 {
                let v = rng.range(-w, w);
                let (o, t) = (rng.range(0.15, 0.7), rng.range(0.15, 0.5));
                m.quad(Mat::Snow, at(u0 + o, v - t, z[i] + 0.1), at(u0 + o, v + t, z[i] + 0.1), at(u1 + o, v + t, z[i + 1]), at(u1 + o, v - t, z[i + 1]));
            }
        } else if i > 0 && z[i - 1] - z[i] > 0.5 {
            // Foam where it lands.
            for _ in 0..7 {
                let q = at(u0 + rng.range(-0.5, 1.2), rng.range(-w, w), z[i] - 0.25);
                m.lathe(Mat::Snow, q.x, q.y, &[(rng.range(0.5, 1.1), q.z), (0.4, q.z + 0.45), (0.0, q.z + 0.6)], 7, 0.0, TAU, 1);
            }
        }
    }
}

/// A bridge on tall arches between two points on a level.
fn viaduct(m: &mut Model, l: &Land, c: &Cloth, a: V2, b: V2, z: f64, w: f64) {
    let line = along(a, b);
    let n = max(2.0, (line.l / 13.0 + 0.5).floor()) as usize;
    let span = line.l / n as f64;
    let was = m.tint;
    m.tint = c.tint;
    let o: Vec<Open> = (0..n).map(|i| Open { u: (i as f64 + 0.5) * span, w: span - 2.6, sill: 0.0, head: 10.6, top: Top::Pointed, fill: Fill::Void }).collect();
    let drawn = m.plan.len();
    m.wall(Kind::Bridge, c.stone, a, b, z - 12.0, 12.0, w, &o);
    m.plan.truncate(drawn);
    for i in 0..n + 1 {
        let q = line.flat(i as f64 * span, 0.0);
        let low = min(l.high(q.x, q.y), z - 12.0) - 2.0;
        m.el(Kind::Column, "pier");
        m.block(c.stone, &line, i as f64 * span - 1.3, i as f64 * span + 1.3, -w / 2.0 - 0.3, w / 2.0 + 0.3, max(low, -4.0), z - 12.0);
        for s in [-1.0, 1.0] {
            m.block(c.stone, &line, i as f64 * span - 0.8, i as f64 * span + 0.8, s * w / 2.0 - 0.6, s * w / 2.0 + 0.6, z - 14.0, z + 2.6);
        }
    }
    for s in [-1.0, 1.0] {
        let (p, q) = (line.flat(0.0, s * w / 2.0), line.flat(line.l, s * w / 2.0));
        merlons(m, c.stone, p, q, z, 0.2, 0.4);
    }
    m.check("guard.height", 1.9, 1.067, false);
    m.tint = was;
}

pub fn build(m: &mut Model, words: &str, tall: f64, floors: usize, rng: &mut Rng) -> f64 {
    // One number names both the whole and the villa in it, which counts fastest.
    let (mut text, mut own) = (String::new(), String::new());
    for w in words.split(',') {
        let w = w.trim();
        if let Ok(n) = w.parse::<u64>() {
            let n = if n > 0 { n - 1 } else { 0 };
            text = format!("{},{}", text, n / dwell::count() + 1);
            own = format!("{},{}", own, n % dwell::count() + 1);
        } else {
            text = format!("{},{}", text, w);
            own = format!("{},{}", own, w);
        }
    }
    let p = GRAMMAR.design(&GRAMMAR.read(&text), &fit, rng);
    let (stone, tint, pale, metal, roof) = [
        (Mat::Granite, -112, Mat::Whitewash, Mat::DarkMetal, Mat::Slate), (Mat::Stone, -30, Mat::Concrete, Mat::DarkMetal, Mat::Slate), (Mat::Limestone, -10, Mat::Whitewash, Mat::Bronze, Mat::Slate),
        (Mat::Mudbrick, -10, Mat::Whitewash, Mat::Bronze, Mat::ClayTile), (Mat::Limestone, 60, Mat::Whitewash, Mat::Gold, Mat::Slate), (Mat::Stone, 10, Mat::Concrete, Mat::Steel, Mat::DarkTimber),
    ][p[6]];
    let c = Cloth { stone, tint, pale, metal, roof };
    let (z0, zv, zc) = (46.0, 50.0, 74.0);
    // The villa is planned first, for the ground must fit it.
    let snow = if p[0] == 3 { 0.9 } else { 0.35 };
    let mut lock = dwell::read(&own);
    // Warm walls and wide roofs suit a mountain, unless others are asked for.
    if lock[dwell::LINE].is_none() {
        lock[dwell::LINE] = Some(0);
    }
    let picks = dwell::design(&lock, snow, rng);
    let mut h = home::preset("luxury", 23.0, 5, 4, 2, &Vec::new(), home::fabric(""));
    h.shape = if picks[dwell::OUTLINE] == 1 { home::Shape::Block } else { home::Shape::Ell };
    let st = dwell::style(&picks, h.fabric.span);
    let mut plan = home::plan(&h, if m.lod == 0 { 9000 } else { 900 }, rng);
    if plan.broken > 0 && m.lod == 0 {
        h.shape = home::Shape::Block;
        let other = home::plan(&h, 9000, rng);
        if other.broken < plan.broken {
            plan = other;
        }
    }
    let yard = p2(plan.w / 2.0 + 9.0, plan.d / 2.0 + 11.0);
    let villa = p2(-34.0 - yard.x, 4.0);
    let tower = p2(3.0, 7.0);
    let land = Land {
        seed: rng.next(), sort: p[0], pads: vec![
            Pad { at: p2(0.0, 2.0), half: p2(27.0, 17.0), z: z0 - 0.3 },
            Pad { at: villa, half: yard, z: zv - 0.05 },
            Pad { at: p2(0.0, 57.0), half: p2(52.0, 29.5), z: zc - 0.05 },
        ],
        falls: match p[4] {
            1 => vec![(p2(33.0, 27.0), p2(35.0, -66.0))],
            2 => vec![(p2(33.0, 27.0), p2(35.0, -66.0)), (p2(-31.0, 27.0), p2(-31.0, -66.0))],
            _ => Vec::new(),
        },
    };
    rock(m, &land, &c, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    for (i, q) in land.pads.iter().enumerate() {
        m.bedrock(q.at.x - q.half.x, q.at.y - q.half.y, q.at.x + q.half.x, q.at.y + q.half.y, q.z, [0, 2, 1][i]);
    }

    // The castle: a range at the back, one on each side, and a pavilion at
    // both corners whose halls join their galleries.
    let trim = [Mat::Granite, Mat::Limestone, Mat::Marble, Mat::Limestone, Mat::Marble, Mat::Limestone][p[6]];
    let coat = Coat { stone, trim, metal, roof, tint, arch: p[1], modern: [1, 2, 3, 0][p[7]], flat: p[1] == 1 || p[1] == 3 };
    let low = max(3.0, (floors as f64 * 0.6).floor()) as usize;
    let side = if low > 3 { low - 1 } else { low };
    let mut used = Vec::new();
    let north = Range { at: p3(0.0, 64.7, zc), turn: 0.0, long: 56.0, floors, joined: [true, true], entry: true, coat };
    let (mut top, back) = court::range(m, &north, &mut used, rng);
    let west = Range { at: p3(-36.1, 46.0, zc), turn: PI / 2.0, long: 28.0, floors: low, joined: [false, true], entry: true, coat };
    let (t, left) = court::range(m, &west, &mut used, rng);
    top = max(top, t);
    let east = Range { at: p3(36.1, 46.0, zc), turn: -PI / 2.0, long: 28.0, floors: side, joined: [true, false], entry: true, coat };
    let (t, right) = court::range(m, &east, &mut used, rng);
    top = max(top, t);
    let half = p2(8.85, 7.15);
    let t = court::corner(m, &coat, p3(-36.85, 67.15, zc), half, floors + 1, &[(0, 11.15, &left), (1, 3.15, &back)]);
    top = max(top, t);
    let t = court::corner(m, &coat, p3(36.85, 67.15, zc), half, floors + 1, &[(0, 6.55, &right), (3, 11.15, &back)]);
    top = max(top, t);
    m.place(0.0, 0.0, 0.0, 0.0);
    m.storey = 0;
    let tip = p[3];
    let roofs = zc + floors as f64 * court::RISE;
    let pick = |rng: &mut Rng| if rng.chance(0.72) { tip } else { [0, 2, 3, 0][rng.below(4)] };
    // Towers outside the corners, the tallest at the back.
    for (x, y, r, up) in [
        (-47.9, 76.5, 4.4, 21.0), (47.7, 76.3, 4.1, 17.0), (-28.0, 77.6, 3.9, 17.0), (28.0, 77.4, 3.7, 25.0), (8.0, 79.4, 5.6, 32.0),
        (-47.6, 30.4, 3.6, -5.0), (-39.6, 29.8, 2.8, -11.0), (48.6, 37.0, 3.6, -2.0),
    ] {
        let q = pick(rng);
        let foot_z = min(land.high(x, y), zc) - 3.0;
        let z1 = max(roofs + up + rng.range(-2.0, 3.0), zc + 15.0);
        let t = turret(m, &c, x, y, foot_z, z1, r, q, rng);
        top = max(top, t);
    }
    // The wall to the ward, with its gate.
    let was = m.tint;
    m.tint = c.tint;
    let (a, b) = (p2(-33.0, 34.0), p2(33.0, 34.0));
    m.wall(Kind::Wall, c.stone, a, b, zc - 4.0, 13.0, 2.2, &[Open { u: 33.0, w: 5.0, sill: 4.0, head: 10.4, top: Top::Pointed, fill: Fill::Void }]);
    merlons(m, c.stone, a, b, zc + 9.0, 1.05, 0.5);
    m.el(Kind::Slab, "wall walk");
    m.cube(c.stone, -33.0, 35.1, zc + 8.5, 33.0, 37.2, zc + 9.0);
    m.tint = was;
    for s in [-1.0, 1.0] {
        let t = turret(m, &c, s * 6.0, 33.0, zc - 8.0, zc + 15.0, 2.9, tip, rng);
        top = max(top, t);
    }
    // Covered bridges high between the towers.
    for (a, b, up) in [(p2(-28.0, 77.6), p2(8.0, 79.4), 12.5), (p2(8.0, 79.4), p2(28.0, 77.4), 11.0), (p2(-47.9, 76.5), p2(-28.0, 77.6), 8.0)] {
        let z = roofs + up;
        let l = along(a, b);
        m.tint = c.tint;
        m.el(Kind::Bridge, "covered bridge");
        let (s, e) = (3.4, l.l - 3.8);
        m.block(c.stone, &l, s, e, -1.3, 1.3, z - 0.8, z);
        for v in [-1.3, 1.0] {
            m.block(c.stone, &l, s, e, v, v + 0.3, z, z + 1.15);
            let k = max(2.0, ((e - s) / 2.2).floor()) as usize;
            for j in 0..k + 1 {
                m.block(c.stone, &l, lerp(s, e, j as f64 / k as f64) - 0.16, lerp(s, e, j as f64 / k as f64) + 0.16, v, v + 0.3, z + 1.15, z + 2.9);
            }
        }
        // Two half arches carry it.
        for i in 0..10 {
            let q = |t: f64| l.at(lerp(s, e, t), 0.0, z - 0.7 - 4.6 * (2.0 * t - 1.0) * (2.0 * t - 1.0));
            m.bar(c.stone, q(i as f64 / 10.0), q((i + 1) as f64 / 10.0), 1.5, 0.8);
        }
        m.tint = 0;
        m.el(Kind::Roof, "bridge roof");
        for v in [-1.0, 1.0] {
            let (a, b, d, e) = (l.at(s, 1.75 * v, z + 2.8), l.at(e, 1.75 * v, z + 2.8), l.at(e, 0.0, z + 5.0), l.at(s, 0.0, z + 5.0));
            m.quad(c.roof, a, b, d, e);
            m.quad(c.roof, b, a, e, d);
        }
    }
    // The ward: paving, a well, and a rose of light over the main door.
    m.el(Kind::Road, "ward");
    m.cube(Mat::Paving, -33.0, 35.1, zc - 0.1, 33.0, 61.4, zc + 0.03);
    m.cube(Mat::Paving, -3.0, 27.6, zc - 0.1, 51.0, 32.9, zc + 0.03);
    m.el(Kind::Ornament, "well");
    m.tube(c.stone, 13.0, 45.0, 1.1, 1.6, zc, zc + 1.08, 20, 0.0, TAU);
    // The great front: a deep door, a window as high as the hall, and a rose.
    m.el(Kind::Wall, "great front");
    let (g0, g1) = (zc, roofs);
    let arch = [Top::Pointed, Top::Round, Top::Segment, Top::Ogee, Top::Flat][p[1]];
    m.tint = c.tint;
    let (a, b) = (p2(-7.0, 61.0), p2(7.0, 61.0));
    let line = along(a, b);
    let entry = Open { u: 7.0, w: 3.4, sill: 0.0, head: 5.8, top: arch, fill: Fill::Void };
    m.wall(Kind::Wall, c.stone, a, b, g0, 8.0, 1.2, &[entry]);
    for i in 0..4 {
        // The arch steps back, order by order.
        let o = Open { u: 7.0, w: 3.4 + 0.75 * i as f64, sill: 0.0, head: 5.8 + 0.5 * i as f64, top: arch, fill: Fill::Void };
        if arch != Top::Flat {
            m.archivolt(coat.trim, a, b, g0, &o, 0.45, 0.75 + 0.3 * i as f64, 0.38);
        }
        for s in [-1.0, 1.0] {
            let q = line.flat(7.0 + s * (o.w / 2.0 + 0.19), 0.6 + 0.3 * i as f64);
            m.drum(coat.trim, q.x, q.y, 0.16, g0, g0 + 5.8 - arch_rise(arch, 3.4), 10);
        }
    }
    let high = g1 - g0 - 8.0;
    let great = Open { u: 7.0, w: 7.6, sill: 0.9, head: high - 0.9, top: arch, fill: Fill::Window(6, 7) };
    m.wall(Kind::Wall, c.stone, a, b, g0 + 8.0, high, 1.2, &[great]);
    if arch != Top::Flat {
        m.archivolt(coat.trim, a, b, g0 + 8.0, &great, 0.5, 1.0, 0.45);
    }
    m.block(coat.trim, &line, -0.1, 14.1, 0.5, 0.95, g0 + 7.7, g0 + 8.1);
    m.block(coat.trim, &line, -0.1, 14.1, 0.5, 0.95, g1 - 0.3, g1 + 0.2);
    m.hexa(c.stone, [
        line.at(0.0, 0.6, g1), line.at(14.0, 0.6, g1), line.at(14.0, -0.6, g1), line.at(0.0, -0.6, g1),
        line.at(6.9, 0.6, g1 + 9.2), line.at(7.1, 0.6, g1 + 9.2), line.at(7.1, -0.6, g1 + 9.2), line.at(6.9, -0.6, g1 + 9.2),
    ]);
    // Crockets climb the gable.
    m.el(Kind::Ornament, "crockets");
    for s in [-1.0, 1.0] {
        m.bar(coat.trim, line.at(7.0 + s * 7.1, 0.2, g1), line.at(7.0, 0.2, g1 + 9.4), 1.3, 0.35);
        for i in 0..9 {
            let t = (i as f64 + 0.5) / 9.0;
            let q = line.at(7.0 + s * 7.2 * (1.0 - t), 0.4, g1 + 9.4 * t);
            m.lathe(coat.trim, q.x, q.y, &[(0.1, q.z), (0.24, q.z + 0.35), (0.0, q.z + 0.8)], 6, 0.0, TAU, 1);
        }
    }
    let q = line.at(7.0, 0.2, g1 + 9.2);
    pinnacle(m, &coat, q, 0.4, 4.6);
    for u in [-0.5, 14.5] {
        m.el(Kind::Wall, "great pier");
        for (za, zb, v) in [(g0, g0 + 9.0, 2.6), (g0 + 9.0, lerp(g0 + 9.0, g1, 0.55), 2.0), (lerp(g0 + 9.0, g1, 0.55), g1 + 1.4, 1.4)] {
            m.block(c.stone, &line, u - 0.95, u + 0.95, -0.6, v, za, zb);
            m.block(coat.trim, &line, u - 1.08, u + 1.08, -0.6, v + 0.13, zb - 0.3, zb);
            m.block(coat.trim, &line, u - 0.45, u + 0.45, v, v + 0.1, za + 1.0, zb - 1.2);
        }
        pinnacle(m, &coat, line.at(u, 0.4, g1 + 2.0), 0.95, 7.0);
    }
    if !coat.flat {
        m.tint = 0;
        m.el(Kind::Roof, "cross roof");
        for s in [-1.0, 1.0] {
            let (a, b, d, e) = (p3(s * 6.9, 61.2, g1), p3(s * 6.9, 62.5, g1), p3(0.0, 68.0, g1 + 9.1), p3(0.0, 61.2, g1 + 9.1));
            m.quad(c.roof, a, b, d, e);
            m.quad(c.roof, b, a, e, d);
        }
        m.tint = c.tint;
    }
    m.el(Kind::Window, "rose window");
    let o = line.at(7.0, 0.62, g1 + 3.4);
    let rose = |q: f64, a: f64, v: f64| p3(o.x + q * cos(a), o.y - v, o.z + q * sin(a));
    let glass_ = [Mat::Lamp, Mat::SignBlue, Mat::AmberLight, Mat::RedPaint];
    for i in 0..24 {
        let (a, b) = (i as f64 / 24.0 * TAU, (i + 1) as f64 / 24.0 * TAU);
        for (k, (r0, r1)) in [(0.0, 0.7), (0.7, 1.7), (1.7, 2.7)].iter().enumerate() {
            m.quad(glass_[(i / 2 * (k + 1) + k) % 4], rose(*r0, a, 0.0), rose(*r1, a, 0.0), rose(*r1, b, 0.0), rose(*r0, b, 0.0));
        }
        for r in [0.7, 2.78] {
            m.bar(coat.trim, rose(r, a, 0.08), rose(r, b, 0.08), if r > 2.0 { 0.34 } else { 0.12 }, 0.3);
        }
        if i % 2 == 0 {
            // Petals: two bars that lean together over each light.
            let d = (a + b) / 2.0 + 0.13;
            m.bar(coat.trim, rose(0.7, a, 0.08), rose(2.0, a, 0.08), 0.1, 0.2);
            m.bar(coat.trim, rose(2.0, a, 0.08), rose(2.66, d, 0.08), 0.1, 0.2);
            m.bar(coat.trim, rose(2.0, a + TAU / 12.0, 0.08), rose(2.66, d, 0.08), 0.1, 0.2);
        }
    }
    m.tint = 0;

    // The cliff house around the foot of the greatest tower.
    cliff_house(m, &land, &c, p[2], p[4], tower, z0, rng);
    m.storey = 0;
    let great = max(z0 + tall, roofs + 38.0);
    m.storey = 3;
    let t = turret(m, &c, tower.x, tower.y, z0 + 11.5, great, 6.4, tip, rng);
    top = max(top, t);
    tower_foot(m, &c, tower, z0, zc);
    // From the tower a bridge leads into the ward.
    viaduct(m, &land, &c, p2(3.0, 12.0), p2(3.0, 33.0), zc, 4.6);

    // Glass lounges hang around the towers, as the decks do below.
    if p[5] == 1 || p[1] == 0 {
        for (x, y, r, z) in [(tower.x, tower.y, 6.4, great - 22.0), (tower.x, tower.y, 6.4, great - 34.0), (8.0, 79.4, 5.6, roofs + 21.0)] {
            if z < zc + 14.0 {
                continue;
            }
            let ring_ = outline(p[2], r + 7.0, 1.0, z, if m.lod == 0 { 48 } else { 20 });
            let at = p2(x, y - 2.4);
            slab(m, c.pale, &ring_, at, z, 1.1);
            glass(m, &c, &moved(&ring_, at, 0.9), z, 3.4, &|v| v.y > y + 4.0, &|_| false);
            slab(m, c.pale, &ring_, at, z + 4.3, 0.9);
            m.el(Kind::Ornament, "light in the lounge");
            m.tube(Mat::Lamp, x, y - 2.4, r + 2.0, r + 2.4, z + 3.25, z + 3.32, 24, 0.0, TAU);
            m.el(Kind::Beam, "lounge ribs");
            for i in 0..10 {
                let a = i as f64 / 10.0 * TAU;
                m.bar(c.metal, p3(x + r * 0.95 * cos(a), y + r * 0.95 * sin(a), z - 8.0), p3(at.x + (r + 5.2) * cos(a), at.y + (r + 5.2) * sin(a), z - 0.9), 0.45, 0.45);
            }
        }
    }

    // The mountain villa, a whole house with its own rooms and garden.
    let floor_z = m.storeys.len();
    m.base = Frame { x: villa.x, y: villa.y, z: zv, c: 1.0, s: 0.0 };
    m.place(0.0, 0.0, 0.0, 0.0);
    if m.lod == 0 {
        m.leaves = 1200;
    }
    let t = home::raise(m, &st, &h, &plan, rng);
    m.storeys.truncate(floor_z);
    m.storey = 0;
    let (hx, hy) = (yard.x - 1.0, yard.y - 1.0);
    m.el(Kind::Slab, "villa terrace");
    m.cube(Mat::Paving, -hx, -hy, -0.5, hx, -plan.d / 2.0 - 0.3, 0.06);
    m.el(Kind::Slab, "villa pool");
    m.cube(c.pale, -hx + 1.5, -hy + 0.6, 0.0, 0.0, -hy + 6.0, 0.5);
    m.cube(Mat::Water, -hx + 1.9, -hy + 0.9, 0.5, -0.4, -hy + 5.6, 0.53);
    m.check("pool.barrier", 1.25, 1.219, false);
    m.el(Kind::Railing, "guard");
    m.check("guard.height", 1.25, 1.067, false);
    for (a, b) in [(p2(-hx, -hy), p2(hx, -hy)), (p2(-hx, hy), p2(-hx, -hy))] {
        let l = along(a, b);
        m.block(Mat::Glass, &l, 0.0, l.l, -0.02, 0.02, 0.0, 1.25);
    }
    // Castle walls close the garden, and carry it over the cliff.
    m.tint = c.tint;
    for (a, b) in [(p2(-hx - 0.8, -hy - 0.8), p2(hx + 0.8, -hy - 0.8)), (p2(-hx - 0.8, hy + 0.8), p2(-hx - 0.8, -hy - 0.8))] {
        m.wall(Kind::Wall, c.stone, a, b, -14.0, 13.9, 1.6, &[]);
        let l = along(a, b);
        let k = (l.l / 6.5) as usize;
        for i in 0..k + 1 {
            m.block(c.stone, &l, l.l * i as f64 / k as f64 - 0.7, l.l * i as f64 / k as f64 + 0.7, 0.4, 2.6, -16.0, -2.4);
        }
    }
    m.tint = 0;
    m.base = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
    m.place(0.0, 0.0, 0.0, 0.0);
    for (x, y) in [(villa.x - yard.x, villa.y - yard.y), (villa.x - yard.x, villa.y + yard.y)] {
        let t = turret(m, &c, x, y, min(land.high(x, y), zv) - 14.0, zv + 9.0, 3.4, tip, rng);
        top = max(top, t);
    }
    // A level glass bridge joins the villa to the cliff house.
    m.el(Kind::Bridge, "glass bridge");
    let l = along(p2(villa.x + yard.x - 1.5, 0.0), p2(-26.0, 0.0));
    m.check("ramp.slope", 0.0, 0.08334, true);
    m.block(c.pale, &l, 0.0, l.l, -1.6, 1.6, zv - 0.5, zv);
    for v in [-1.6, 1.56] {
        m.block(Mat::Glass, &l, 0.0, l.l, v, v + 0.04, zv, zv + 2.7);
    }
    m.block(c.metal, &l, 0.0, l.l, -1.7, 1.7, zv + 2.7, zv + 2.85);

    // The road comes over a viaduct from a rock of its own.
    let far = p2(122.0, 46.0);
    viaduct(m, &land, &c, p2(50.0, 30.2), far, zc, 6.4);
    m.el(Kind::Wall, "gate rock");
    m.tint = c.tint;
    m.lathe(Mat::Granite, far.x + 7.0, far.y, &[(19.0, -5.0), (15.0, 14.0), (11.5, 40.0), (12.5, 62.0), (11.0, zc - 0.2), (0.0, zc - 0.2)], 15, 0.0, TAU, 0);
    m.tint = 0;
    for s in [-1.0, 1.0] {
        let t = turret(m, &c, far.x + 5.0, far.y + s * 6.4, zc - 6.0, zc + 19.0, 3.0, tip, rng);
        top = max(top, t);
    }

    match p[5] {
        0 => {
            // A round landing deck held out over the sea.
            let at = p2(48.0, -30.0);
            let ring_ = outline(p[2], 13.0, 1.0, 0.3, 48);
            slab(m, c.pale, &ring_, at, z0, 1.3);
            m.el(Kind::Road, "landing marks");
            m.tube(Mat::Whitewash, at.x, at.y, 7.6, 8.1, z0, z0 + 0.03, 40, 0.0, TAU);
            for (x0, x1, y0, y1) in [(-2.4, -1.7, -3.0, 3.0), (1.7, 2.4, -3.0, 3.0), (-1.7, 1.7, -0.35, 0.35)] {
                m.cube(Mat::DarkMetal, at.x + x0, at.y + y0, z0, at.x + x1, at.y + y1, z0 + 0.03);
            }
            for i in 0..20 {
                let a = i as f64 / 20.0 * TAU;
                m.drum(if i % 2 == 0 { Mat::Lamp } else { Mat::RedLight }, at.x + 11.4 * cos(a), at.y + 11.4 * sin(a), 0.14, z0, z0 + 0.25, 8);
            }
            m.el(Kind::Bridge, "way to the landing deck");
            let l = along(p2(24.0, -14.0), p2(38.0, -24.0));
            m.block(c.pale, &l, 0.0, l.l, -1.8, 1.8, z0 - 0.7, z0);
            for v in [-1.8, 1.76] {
                m.block(Mat::Glass, &l, 0.0, l.l, v, v + 0.04, z0, z0 + 1.25);
            }
            m.el(Kind::Beam, "ribs under the landing deck");
            for i in 0..5 {
                let a = PI * (0.9 + 0.3 * i as f64);
                pipe(m, c.pale, &vec![p3(32.0, -8.0, z0 - 24.0), p3(40.0, -20.0, z0 - 12.0), p3(at.x + 10.0 * cos(a), at.y + 10.0 * sin(a), z0 - 1.1)], &|s| 1.2 - 0.6 * s, 8);
            }
        }
        2 => {
            let (x, y) = (62.0, 4.0);
            let z = land.high(x, y);
            m.el(Kind::CurtainWall, "glass hall");
            let ribs = 11;
            let e = |i: usize, t: f64| p3(x - 14.0 + 28.0 * i as f64 / ribs as f64, y - 9.0 * cos(t), z - 1.0 + 13.0 * sin(t) * (1.0 + 0.35 * sin(t)));
            for i in 0..ribs + 1 {
                for k in 0..12 {
                    let (t0, t1) = (k as f64 / 12.0 * PI, (k + 1) as f64 / 12.0 * PI);
                    m.bar(c.metal, e(i, t0), e(i, t1), 0.35, 0.35);
                    if i < ribs {
                        m.quad(Mat::Glazing, e(i, t0), e(i + 1, t0), e(i + 1, t1), e(i, t1));
                    }
                }
            }
        }
        3 => {
            m.el(Kind::Terrain, "far rock");
            m.tint = c.tint;
            m.lathe(Mat::Granite, -128.0, -62.0, &[(22.0, -5.0), (15.0, 8.0), (9.0, 22.0), (6.0, 30.0), (0.0, 30.0)], 13, 0.0, TAU, 0);
            m.tint = 0;
            top = max(top, turret(m, &c, -128.0, -62.0, 24.0, 58.0, 4.4, 4, rng));
        }
        _ => {}
    }
    match p[4] {
        1 | 2 => {
            for (i, (a, b)) in land.falls.iter().enumerate() {
                fall(m, &land, *a, *b, if i == 0 { 2.9 } else { 2.2 }, rng);
            }
        }
        3 => {
            for i in 0..4 {
                let (x, y) = (32.0 + 4.0 * i as f64, 22.0 - 12.0 * i as f64);
                let z = land.high(x, y);
                m.el(Kind::Slab, "rock pool");
                m.drum(c.pale, x, y, 5.6, z - 3.0, z + 0.9, 28);
                m.drum(Mat::Water, x, y, 5.1, z + 0.9, z + 0.93, 28);
                m.el(Kind::Railing, "guard");
                m.tube(Mat::Glass, x, y, 5.5, 5.53, z + 0.9, z + 2.15, 28, 0.0, TAU);
            }
            m.check("pool.barrier", 1.25, 1.219, false);
        }
        _ => {}
    }
    GRAMMAR.describe(m, &p);
    dwell::describe(m, &picks);
    let mut seen = 0;
    m.facts.retain(|f| {
        seen += if f.0 == "Design number" { 1 } else { 0 };
        f.0 != "Design number" || seen < 2
    });
    for f in m.facts.iter_mut() {
        if f.0 == "Design number" {
            f.1 = format!("{} of {}", (GRAMMAR.number(&p) - 1) * dwell::count() + dwell::number(&picks), GRAMMAR.count() * dwell::count());
        }
    }
    m.fact("Unmet needs", format!("{}", plan.broken));
    m.fact("Structure", "Decks and towers are shaped by habit. A study, not a calculation".to_string());
    m.lot = Some([-150.0, -70.0, 150.0, 170.0]);
    let _ = t;
    m.focus = Some([villa.x - yard.x, -44.0, 0.0, 88.0, 84.0, top]);
    top
}
