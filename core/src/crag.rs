//! A castle, a mountain villa and a curved cliff house grown into one rock.
//! The rock is a field of heights with a level place under every building.
//! The castle has real floors with rooms, lifts and two exit stairs, the
//! mountain villa is a full design of the house engine, and the cliff house
//! wraps its decks around the foot of the castle's greatest tower.

use crate::dwell;
use crate::grammar::{Grammar, Move};
use crate::historic::merlons;
use crate::home;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{self, Cover, Style};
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

pub const GRAMMAR: Grammar = Grammar {
    id: "crag", name: "Castle and cliff villa",
    families: &[("Rock", ROCKS), ("Castle", CASTLES), ("Cliff house", DECKS), ("Tower tops", TIPS), ("Water", WATERS), ("Extra", EXTRAS), ("Stone", STONES)],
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
            row.push(p3(a, b, l.high(a, b)));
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

fn style(castle: usize, c: &Cloth) -> Style {
    let base = planned::style("renaissance");
    let s = Style { name: "invented", wall: c.stone, trim: c.stone, ground: c.stone, balcony: 0, cornice: false, band: true, quoins: false, frame: false, hood: false, shutters: false, piers: true, accent: c.stone, screen: 0, ..base };
    match castle {
        0 => Style { bay: 2.1, ratio: 0.42, sill: 0.5, head: 2.65, top: Top::Pointed, across: 2, up: 3, cover: Cover::Gable(c.roof, 1.9), ..s },
        1 => Style { bay: 2.8, ratio: 0.36, sill: 0.9, head: 2.4, top: Top::Round, across: 1, up: 2, cover: Cover::Flat, ..s },
        2 => Style { bay: 2.6, ratio: 0.5, sill: 0.5, head: 2.55, top: Top::Segment, across: 2, up: 3, cover: Cover::Hip(c.roof, 1.5), cornice: true, trim: c.pale, ..s },
        3 => Style { bay: 2.8, ratio: 0.42, sill: 0.5, head: 2.6, top: Top::Ogee, across: 2, up: 2, cover: Cover::Flat, ..s },
        _ => Style { bay: 3.0, ratio: 0.6, sill: 0.7, head: 2.4, top: Top::Flat, across: 4, up: 4, cover: Cover::Song, ..s },
    }
}

/// One wing of the castle: a whole building with rooms, stairs and lifts.
fn wing(m: &mut Model, st: &Style, c: &Cloth, at: V3, turn: f64, w: f64, floors: usize, rng: &mut Rng) -> f64 {
    m.place(at.x, at.y, at.z, turn);
    let was = m.tint;
    m.tint = c.tint;
    let top = planned::slab(m, st, planned::Program::Hotel, w, floors, rng);
    m.tint = was;
    m.storey = 0;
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
fn glass(m: &mut Model, c: &Cloth, p: &Vec<V2>, z: f64, h: f64, solid: &dyn Fn(V2) -> bool) -> f64 {
    let mut lit = 0.0;
    m.el(Kind::CurtainWall, "curved glass");
    let n = p.len();
    for i in 0..n {
        let l = along(p[i], p[(i + 1) % n]);
        if solid(p[i]) {
            m.block(c.pale, &l, 0.0, l.l, -0.3, 0.0, z, z + h);
            continue;
        }
        lit += l.l * h;
        m.block(Mat::Glass, &l, 0.0, l.l, -0.04, 0.0, z, z + h);
        if i % 2 == 0 {
            m.block(c.metal, &l, -0.05, 0.05, -0.12, 0.1, z, z + h);
        }
    }
    m.el(Kind::CurtainWall, "glass rail");
    for i in 0..n {
        let l = along(p[i], p[(i + 1) % n]);
        m.block(c.metal, &l, 0.0, l.l, -0.1, 0.06, z, z + 0.1);
        m.block(c.metal, &l, 0.0, l.l, -0.1, 0.06, z + h - 0.12, z + h);
    }
    lit
}

struct Deck {
    at: V2,
    r: f64,
    long: f64,
    z: f64,
    rooms: [&'static str; 4],
}

/// The cliff house: decks one above another, each with rooms behind curved
/// glass, joined by a stair and by the tower's lift. Returns the roof.
fn cliff_house(m: &mut Model, l: &Land, c: &Cloth, sort: usize, water: usize, tower: V2, z0: f64, rng: &mut Rng) -> f64 {
    let h = 4.0;
    let decks = [
        Deck { at: p2(0.0, -15.0), r: 23.0, long: 1.18, z: z0, rooms: ["living room", "kitchen", "dining room", "hall"] },
        Deck { at: p2(-7.0, -10.0), r: 18.5, long: 1.15, z: z0 + h, rooms: ["bedroom", "bathroom", "study", "gallery"] },
        Deck { at: p2(6.0, -7.0), r: 15.0, long: 1.12, z: z0 + 2.0 * h, rooms: ["bedroom", "bathroom", "dressing room", "gallery"] },
    ];
    let n = if m.lod == 0 { 84 } else { 32 };
    let turn = rng.range(0.0, TAU);
    let full = m.lod == 0;
    let mut below: Option<usize> = None;
    for (f, d) in decks.iter().enumerate() {
        m.storey = f as i32;
        let p = outline(sort, d.r, d.long, turn + f as f64 * 0.6, n);
        slab(m, c.pale, &p, d.at, d.z, if f == 0 { 1.5 } else { 0.95 });
        // The walk outside the glass is wide towards the view.
        let back = p2(d.at.x, d.at.y + d.r * 0.1);
        let inner = moved(&p, back, 0.74);
        ring(m, if f == 0 { Mat::FloorStone } else { Mat::FloorWood }, &moved(&p, back, 0.02), &inner, d.z + 0.03);
        let clear = h - 0.95;
        let lit = glass(m, c, &inner, d.z, clear, &|v| v.y > d.at.y + d.r * 0.42);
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
                    for (g0, g1, z, mat) in [(&a, &b, d.z + 0.1, Mat::Water)] {
                        m.quad(mat, p3(g0[i].x, g0[i].y, z), p3(g1[i].x, g1[i].y, z), p3(g1[j].x, g1[j].y, z), p3(g0[j].x, g0[j].y, z));
                    }
                    let q = along(a[i], a[j]);
                    m.block(c.pale, &q, -0.02, q.l + 0.02, -0.25, 0.0, d.z, d.z + 0.16);
                    let q = along(b[i], b[j]);
                    m.block(c.pale, &q, -0.02, q.l + 0.02, 0.0, 0.12, d.z, d.z + 0.1);
                }
            }
        }
        // Rooms: one wide room to the view and three behind it.
        let (a, b) = (d.r * d.long * 0.74 * 0.66, d.r * 0.74 * 0.64);
        let (x0, x1) = (back.x - a, back.x + a);
        let (y0, ym, yb) = (back.y - b, back.y + b * 0.12, back.y + b * 0.86);
        let (xa, xb) = (lerp(x0, x1, 0.32), lerp(x0, x1, 0.68));
        if full {
            let front = m.space(d.rooms[0], x0, y0, x1, ym, clear, 18.58, true);
            m.spaces[front].glazing = lit * 0.5;
            let west = m.space(d.rooms[1], x0, ym, xa, yb, clear, 0.0, false);
            let hall = m.space(d.rooms[3], xa, ym, xb, yb, clear, 0.0, false);
            let east = m.space(d.rooms[2], xb, ym, x1, yb, clear, 0.0, false);
            let t = 0.16;
            let wall = |m: &mut Model, a: V2, b: V2, o: &[Open]| m.wall(Kind::Partition, Mat::Partition, a, b, d.z, clear, t, o);
            wall(m, p2(x0, ym), p2(xa, ym), &[]);
            wall(m, p2(xa, ym), p2(xb, ym), &[door((xb - xa) * 0.3, 1.1, 2.3)]);
            wall(m, p2(xb, ym), p2(x1, ym), &[]);
            wall(m, p2(xa, ym), p2(xa, yb), &[door((yb - ym) * 0.6, 0.95, 2.1)]);
            wall(m, p2(xb, ym), p2(xb, yb), &[door((yb - ym) * 0.6, 0.95, 2.1)]);
            planned::way(m, hall, front, xa + (xb - xa) * 0.3, ym, 1.1);
            planned::way(m, hall, west, xa, ym + (yb - ym) * 0.6, 0.95);
            planned::way(m, hall, east, xb, ym + (yb - ym) * 0.6, 0.95);
            // The tower's exit stair and lift open to the hall on each floor.
            let s = m.space("exit stair in the tower", tower.x - 2.0, tower.y - 3.0, tower.x + 2.0, tower.y + 3.0, clear, 0.0, false);
            m.spaces[s].exit = true;
            planned::way(m, hall, s, xb - 0.8, yb, 1.0);
            if f == 0 {
                planned::way(m, front, OUTSIDE, x0 + 3.0, y0, 1.8);
                planned::way(m, hall, OUTSIDE, xa + 0.8, yb, 1.1);
            }
            m.spaces[front].habitable = true;
            let _ = below.take();
            below = Some(hall);
            // Furniture.
            let z = d.z + 0.03;
            if f == 0 {
                m.sofa(x0 + 3.0, y0 + 2.0, z, 3.4);
                m.sofa(x0 + 9.0, y0 + 2.0, z, 3.4);
                m.table(x1 - 9.0, y0 + 2.4, z, 3.0, 1.2, 10);
                m.counter(x0 + 1.0, ym + 1.0, z, 3.6);
                m.el(Kind::Furniture, "round hearth");
                m.drum(c.stone, back.x, y0 + 3.4, 1.3, z, z + 0.45, 24);
                m.drum(Mat::AmberLight, back.x, y0 + 3.4, 0.6, z + 0.45, z + 0.6, 12);
            } else {
                m.bed(back.x - 1.0, y0 + 2.2, z, 2.0);
                m.sofa(x1 - 6.0, y0 + 2.0, z, 2.4);
                m.bath(x0 + 1.2, ym + 1.0, z);
                m.table(xb + 1.4, ym + 1.2, z, 1.8, 0.8, 2);
            }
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
    // A workshop under the house, open to the drive.
    m.storey = 0;
    m.el(Kind::Slab, "workshop floor");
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
    m.wall(Kind::Bridge, c.stone, a, b, z - 12.0, 12.0, w, &o);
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
            Pad { at: p2(0.0, 58.0), half: p2(52.0, 27.0), z: zc - 0.05 },
        ],
        falls: match p[4] {
            1 => vec![(p2(33.0, 27.0), p2(35.0, -66.0))],
            2 => vec![(p2(33.0, 27.0), p2(35.0, -66.0)), (p2(-31.0, 27.0), p2(-31.0, -66.0))],
            _ => Vec::new(),
        },
    };
    rock(m, &land, &c, rng);
    m.place(0.0, 0.0, 0.0, 0.0);

    // The castle.
    let castle = style(p[1], &c);
    let wide = 46.0;
    let castle_top = zc + wing(m, &castle, &c, p3(0.0, 70.0, zc), 0.0, wide, floors, rng);
    let mut top = castle_top;
    let low = max(3.0, (floors as f64 * 0.6).floor()) as usize;
    top = max(top, zc + wing(m, &castle, &c, p3(-39.0, 55.0, zc), -PI / 2.0, 34.0, low, rng));
    top = max(top, zc + wing(m, &castle, &c, p3(39.0, 55.0, zc), PI / 2.0, 34.0, if low > 3 { low - 1 } else { low }, rng));
    m.place(0.0, 0.0, 0.0, 0.0);
    m.storey = 0;
    let tip = p[3];
    let roofs = zc + floors as f64 * 3.1;
    let pick = |rng: &mut Rng| if rng.chance(0.72) { tip } else { [0, 2, 3, 0][rng.below(4)] };
    // Towers at the corners of the wings, the tallest at the back.
    for (x, y, r, up) in [
        (-25.0, 79.0, 4.6, 26.0), (25.0, 79.0, 4.2, 18.0), (-25.0, 60.5, 3.4, 12.0), (25.0, 60.5, 3.8, 21.0), (-48.5, 73.0, 4.4, 9.0), (48.5, 73.0, 4.0, 13.0),
        (-48.5, 36.0, 3.6, -4.0), (48.5, 36.0, 3.8, 1.0), (-30.0, 36.0, 3.0, -9.0), (30.0, 36.0, 3.0, -7.0), (8.0, 81.0, 5.6, 38.0),
    ] {
        let q = pick(rng);
        let foot_z = min(land.high(x, y), zc) - 3.0;
        let z1 = max(roofs + up + rng.range(-3.0, 4.0), zc + 13.0);
        let t = turret(m, &c, x, y, foot_z, z1, r, q, rng);
        top = max(top, t);
    }
    // The wall to the ward, with its gate.
    let was = m.tint;
    m.tint = c.tint;
    let (a, b) = (p2(-30.0, 34.0), p2(30.0, 34.0));
    m.wall(Kind::Wall, c.stone, a, b, zc - 4.0, 13.0, 2.2, &[Open { u: 30.0, w: 5.0, sill: 4.0, head: 10.4, top: Top::Pointed, fill: Fill::Void }]);
    merlons(m, c.stone, a, b, zc + 9.0, 1.05, 0.5);
    m.el(Kind::Slab, "wall walk");
    m.cube(c.stone, -30.0, 35.1, zc + 8.5, 30.0, 37.2, zc + 9.0);
    m.tint = was;
    for s in [-1.0, 1.0] {
        let t = turret(m, &c, s * 6.0, 33.0, zc - 8.0, zc + 15.0, 2.9, tip, rng);
        top = max(top, t);
    }
    // Spikes along the ridges, and covered bridges high between the towers.
    m.el(Kind::Ornament, "ridge spikes");
    if p[1] == 0 || p[1] == 2 {
        for i in 0..17 {
            let x = -20.0 + 2.5 * i as f64;
            let t = if i % 4 == 0 { 3.4 } else { 1.9 };
            m.lathe(c.metal, x, 70.0, &[(0.16, castle_top - 0.5), (0.12, castle_top + t * 0.4), (0.3, castle_top + t * 0.5), (0.08, castle_top + t * 0.6), (0.0, castle_top + t)], 6, 0.0, TAU, 0);
        }
    }
    for (a, b, up) in [(p2(-25.0, 79.0), p2(8.0, 81.0), 9.0), (p2(8.0, 81.0), p2(25.0, 79.0), 5.0), (p2(-25.0, 60.5), p2(-25.0, 79.0), 4.0), (p2(25.0, 60.5), p2(25.0, 79.0), 7.0)] {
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
    m.cube(Mat::Paving, -29.0, 36.0, zc - 0.1, 29.0, 61.5, zc + 0.03);
    m.el(Kind::Ornament, "well");
    m.tube(c.stone, 13.0, 45.0, 1.1, 1.6, zc, zc + 1.08, 20, 0.0, TAU);
    m.el(Kind::Wall, "great gable");
    let (g0, g1) = (zc, roofs + 4.0);
    m.tint = c.tint;
    let line = along(p2(-7.0, 61.0), p2(7.0, 61.0));
    let door_ = Open { u: 7.0, w: 3.0, sill: 0.0, head: 5.2, top: Top::Pointed, fill: Fill::Void };
    m.wall(Kind::Wall, c.stone, p2(-7.0, 61.0), p2(7.0, 61.0), g0, 8.0, 1.0, &[door_]);
    let mid = max(g0 + 8.0, g1 - 12.0);
    m.block(c.stone, &line, 0.0, 14.0, -0.5, 0.5, g0 + 8.0, g1);
    m.hexa(c.stone, [
        line.at(0.0, 0.5, g1), line.at(14.0, 0.5, g1), line.at(14.0, -0.5, g1), line.at(0.0, -0.5, g1),
        line.at(6.7, 0.5, g1 + 13.0), line.at(7.3, 0.5, g1 + 13.0), line.at(7.3, -0.5, g1 + 13.0), line.at(6.7, -0.5, g1 + 13.0),
    ]);
    m.tint = 0;
    m.el(Kind::Window, "rose window");
    let o = line.at(7.0, 0.62, mid + 5.0);
    let rose = |q: f64, a: f64, v: f64| p3(o.x + q * cos(a), o.y - v, o.z + q * sin(a));
    for i in 0..16 {
        let (a, b) = (i as f64 / 16.0 * TAU, (i + 1) as f64 / 16.0 * TAU);
        m.quad(if i % 2 == 0 { Mat::Lamp } else { Mat::AmberLight }, rose(0.9, a, 0.0), rose(4.6, a, 0.0), rose(4.6, b, 0.0), rose(0.9, b, 0.0));
        m.bar(c.stone, rose(0.8, a, 0.05), rose(4.7, a, 0.05), 0.22, 0.3);
        m.bar(c.stone, rose(4.7, a, 0.05), rose(4.7, b, 0.05), 0.5, 0.5);
        m.bar(c.stone, rose(2.7, a, 0.05), rose(2.7, b, 0.05), 0.18, 0.25);
    }
    for s in [-1.0, 1.0] {
        // Buttresses that fly from the gable to the towers.
        m.el(Kind::Beam, "flying buttress");
        m.tint = c.tint;
        for k in 0..2 {
            let z = lerp(g0 + 10.0, g1 - 1.0, k as f64);
            for i in 0..8 {
                let e = |t: f64| p3(s * lerp(7.0, 21.8, t), 61.0 - 0.6 * t, z + 5.0 * sin(t * PI / 2.0) - 4.0 * t);
                m.bar(c.stone, e(i as f64 / 8.0), e((i + 1) as f64 / 8.0), 0.7, 1.0);
            }
        }
        m.tint = 0;
    }

    // The cliff house around the foot of the greatest tower.
    let deck_top = cliff_house(m, &land, &c, p[2], p[4], tower, z0, rng);
    m.storey = 0;
    let great = max(z0 + tall, roofs + 24.0);
    let t = turret(m, &c, tower.x, tower.y, z0 - 5.0, great, 6.4, tip, rng);
    top = max(top, t);
    if m.lod == 0 {
        // Its stair and its lift run from the lowest deck to the ward.
        let (n, r) = (((zc - z0) / 4.0) as usize, 4.0);
        for i in 0..n {
            m.storey = i as i32;
            m.exit_stair(tower.x - 1.35, tower.y - 4.6, z0 + i as f64 * r, r, 1.2, false);
        }
        m.storey = 0;
    }
    // From the tower a bridge leads into the ward.
    viaduct(m, &land, &c, p2(3.0, 12.0), p2(3.0, 33.0), zc, 4.6);
    let _ = deck_top;

    // Glass lounges hang around the towers, as the decks do below.
    if p[5] == 1 || p[1] == 0 {
        for (x, y, r, z) in [(tower.x, tower.y, 6.4, great - 22.0), (tower.x, tower.y, 6.4, great - 34.0), (8.0, 81.0, 5.6, roofs + 20.0)] {
            if z < zc + 14.0 {
                continue;
            }
            let ring_ = outline(p[2], r + 7.0, 1.0, z, if m.lod == 0 { 48 } else { 20 });
            let at = p2(x, y - 2.4);
            slab(m, c.pale, &ring_, at, z, 1.1);
            glass(m, &c, &moved(&ring_, at, 0.9), z, 3.4, &|v| v.y > y + 4.0);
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
    viaduct(m, &land, &c, p2(52.0, 46.0), far, zc, 6.4);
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
