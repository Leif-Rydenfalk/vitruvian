//! A lounge in a cave: one room of rock that opens in one great mouth to a
//! view, with seats sunk into the floor and low light.
//!
//! The rock is one skin. Its rows climb from the floor to the crown of the
//! roof, and wherever a row is lower than the top of the mouth it leaves out
//! exactly the width that the mouth has at that height. So there is always one
//! opening and never a second, whatever the plan is.

use crate::decor::{books, candelabra, candle};
use crate::furnish::{feel, fireplace, plant, soft, Look};
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

const CAVES: &[Move] = &[
    ("bowl-cave", "A round chamber", 0), ("deep-cave", "A long chamber", 0), ("wide-cave", "A wide chamber", 0), ("bean-cave", "A chamber that bends", 1),
];
const MOUTHS: &[Move] = &[
    ("round-mouth", "A round mouth", 1), ("arch-mouth", "A tall arch", 0), ("low-mouth", "A broad low mouth", 0), ("pillar-mouth", "A mouth with a pillar of rock", 1), ("glass-mouth", "A mouth half closed with glass", 1),
];
const SEATS: &[Move] = &[
    ("ring-seat", "A sunken ring of seats", 0), ("moon-seat", "A sunken half moon", 0), ("square-seat", "A sunken square", 0), ("fire-seat", "Seats round a sunken fire", 1), ("two-sofas", "Low sofas face to face", 0),
];
const SIDES: &[Move] = &[
    ("ledge-stair", "A stair to a ledge of books", 1), ("lit-niches", "Lit niches cut in the rock", 0), ("hearth-side", "A hearth in the rock", 0), ("picture-side", "Pictures under lamps", 0), ("bar-side", "A long bar", 0),
];
const FLOORS: &[Move] = &[
    ("red-floor", "Red plaster", 1), ("dark-slate-floor", "Dark slate", 0), ("worn-flags", "Worn flagstones", 0), ("plank-floor", "Dark planks", 0),
];
const ROOFS: &[Move] = &[
    ("whole-roof", "Unbroken rock", 0), ("eye-roof", "Rock with an eye to the sky", 1), ("stone-teeth", "Rock with hanging stone", 1), ("lamp-roof", "Rock with small lamps", 0),
];
const VIEWS: &[Move] = &[
    ("city-view", "A city across the water", 1), ("open-sea", "The sea and cliffs", 0), ("peak-view", "Mountains over a lake", 0), ("isle-view", "Islands", 0),
];
const HOURS: &[Move] = &[("dusk-cave", "Dusk", 0), ("moon-cave", "Moonlight", 0), ("day-cave", "Day", 0), ("low-sun-cave", "Low sun", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "interior-cave",
    name: "Cave lounges",
    families: &[("Cave", CAVES), ("Mouth", MOUTHS), ("Seats", SEATS), ("Side", SIDES), ("Floor", FLOORS), ("Roof", ROOFS), ("View", VIEWS), ("Light", HOURS)],
};

fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    if p[6] == 0 {
        s += [1.5, 1.5, -2.0, 0.0][p[7]];
    }
    if p[5] == 3 && p[7] == 2 {
        s -= 1.0;
    }
    if p[2] == 3 && p[3] == 2 {
        s -= 2.0;
    }
    s
}

struct Cave {
    stone: Mat,
    a: f64,
    b: f64,
    h: f64,
    /// Half width, height, and middle of the mouth, as an angle.
    w: f64,
    top: f64,
    at: f64,
    seed: u64,
    bean: bool,
}

impl Cave {
    /// The line of the wall on the floor.
    fn plan(&self, t: f64) -> f64 {
        let (c, s) = (cos(t), sin(t));
        let e = 1.0 / root(c * c / (self.a * self.a) + s * s / (self.b * self.b));
        let n = noise(c * 1.6 + 7.0, s * 1.6 + 7.0, self.seed) - 0.5;
        let bend = if self.bean { 0.24 * cos(t * 2.0 + 0.9) } else { 0.0 };
        e * (1.0 + 0.24 * n + bend)
    }
    /// Half of the mouth's width at a height, as an angle.
    fn gap(&self, z: f64) -> f64 {
        if z >= self.top {
            return 0.0;
        }
        let t = z / self.top;
        let n = 0.72 + 0.56 * noise(z * 0.55, 3.0, self.seed + 9);
        // Round heads, and sides that lean in at the foot.
        self.w * root(1.0 - t * t) * (0.86 + 0.24 * sin(t * 2.4)) * lerp(1.0, n, min(1.0, (1.0 - t) * 3.0))
    }
    /// A point of the rock: `t` round it, `s` 0 at the floor, 1 at the crown.
    fn rock(&self, t: f64, s: f64) -> V3 {
        let q = s * PI / 2.0;
        let k = (1.0 + 0.1 * sin(s * PI)) * cos(q).max(0.0).powf(0.62);
        let z = self.h * sin(q).powf(0.86);
        let r = self.plan(t) * k;
        let (x, y) = (r * cos(t), r * sin(t));
        // Large bulges, ledges along the beds, and small breaks.
        let big = noise(x * 0.24 + z * 0.13 + 20.0, y * 0.24 - z * 0.17 + 20.0, self.seed + 1) - 0.5;
        let bed = sin(z * 3.1 + 5.0 * noise(x * 0.2 + 9.0, y * 0.2 + 9.0, self.seed + 2));
        let ridge = 1.0 - size_of(2.0 * noise(x * 0.7 + z * 0.55 + 30.0, y * 0.7 - z * 0.45 + 30.0, self.seed + 3) - 1.0);
        let small = noise(x * 2.3 + z * 1.7 + 50.0, y * 2.3 - z * 1.9 + 50.0, self.seed + 4) - 0.5;
        // Near the floor and the head of the mouth the rock keeps its line.
        let calm = smooth(limit(z / 1.2, 0.0, 1.0));
        // The rock is kept up over people.
        let big = if z > 2.0 { max(big, -0.1) } else { big };
        let d = (1.5 * big + 0.13 * bed - 0.75 * ridge * ridge + 0.34 * small) * lerp(0.25, 1.0, calm) * min(1.0, self.a / 7.0);
        let n = unit(p3(cos(t) * cos(q), sin(t) * cos(q), sin(q) * 0.9 + 0.05));
        let (x, y, z) = (x + n.x * d, y + n.y * d, max(z + n.z * d, 0.0));
        // Law: over the seats and the way round them no rock is in reach of a
        // head.
        let near = 0.54 * min(self.a, self.b) + 1.3;
        p3(x, y, if s > 0.1 && x * x + y * y < near * near { max(z, 2.42) } else { z })
    }
    /// The wall as an axis at a place round the cave: its inside is on the left.
    fn face(&self, t: f64, wide: f64, inn: f64) -> Line {
        let r = self.plan(t) * 0.98 - inn;
        let (c, s) = (cos(t), sin(t));
        let o = p2(r * c, r * s);
        // Left to right as somebody in the room sees it.
        along(p2(o.x - s * wide / 2.0, o.y + c * wide / 2.0), p2(o.x + s * wide / 2.0, o.y - c * wide / 2.0))
    }
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

fn shell(m: &mut Model, c: &Cave, eye: bool) {
    let (rows, cols) = if m.lod == 0 { (84, 210) } else { (24, 60) };
    m.el(Kind::Wall, "rock");
    let was = m.tint;
    let last = if eye { 0.955 } else { 1.0 };
    // Rows stand closer together just under the head of the mouth.
    let mut g: Vec<Vec<V3>> = Vec::new();
    let mut lip = 0;
    for i in 0..rows + 1 {
        let s = i as f64 / rows as f64 * last;
        let z = c.h * sin(s * PI / 2.0).powf(0.86);
        let w = c.gap(z);
        if w > 0.0 {
            lip = i;
        }
        g.push((0..cols + 1).map(|j| c.rock(c.at + w + j as f64 / cols as f64 * (TAU - 2.0 * w), s)).collect());
    }
    for i in 0..rows {
        for j in 0..cols {
            let (a, b, d, e) = (g[i][j], g[i][j + 1], g[i + 1][j + 1], g[i + 1][j]);
            m.tint = (-34.0 + 60.0 * (noise(a.x * 0.6 + a.z, a.y * 0.6 + a.z * 0.4 + 40.0, c.seed + 6) - 0.5)) as i8;
            m.tri(c.stone, b, a, e);
            m.tri(c.stone, b, e, d);
        }
    }
    // The thickness of the rock round the mouth.
    let mut edge: Vec<V3> = Vec::new();
    for i in 0..lip + 1 {
        edge.push(g[i][0]);
    }
    for i in (0..lip + 1).rev() {
        edge.push(g[i][cols]);
    }
    let (ox, oy) = (cos(c.at), sin(c.at));
    let mut mid = p3(0.0, 0.0, c.top * 0.35);
    for q in edge.iter() {
        mid.x += q.x / edge.len() as f64;
        mid.y += q.y / edge.len() as f64;
    }
    let mut lips: Vec<Vec<V3>> = Vec::new();
    for k in 0..9 {
        let u = k as f64 * 0.62;
        lips.push(edge.iter().enumerate().map(|(j, q)| {
            let v = unit(sub(*q, mid));
            let n = noise(j as f64 * 0.33, u * 0.8 + 3.0, c.seed + 8) - 0.42;
            let out = 0.05 * u * u + n * 1.5 * min(1.0, k as f64 / 2.0);
            p3(q.x + ox * u + v.x * out, q.y + oy * u + v.y * out, max(q.z + v.z * out, -0.4 * u))
        }).collect());
    }
    for k in 0..8 {
        for j in 0..edge.len() - 1 {
            m.tint = (-30.0 + 60.0 * (noise(j as f64 * 0.4, k as f64 * 0.7, c.seed + 7) - 0.5)) as i8;
            let (a, b, d, e) = (lips[k][j], lips[k][j + 1], lips[k + 1][j + 1], lips[k + 1][j]);
            m.quad(c.stone, a, b, d, e);
        }
    }
    // The mountain that the cave is in, seen from outside.
    m.el(Kind::Terrain, "mountain");
    m.tint = -20;
    let (rows, cols) = (22, 64);
    let mut o: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        let s = i as f64 / rows as f64 * last;
        let w = c.gap(c.h * sin(s * PI / 2.0).powf(0.86)) * 0.9;
        o.push((0..cols + 1).map(|j| {
            let q = c.rock(c.at + w + j as f64 / cols as f64 * (TAU - 2.0 * w), s);
            let n = unit(p3(q.x, q.y, q.z * 0.8));
            p3(q.x + n.x * 3.4, q.y + n.y * 3.4, if i == 0 { -30.0 } else { q.z + n.z * 3.4 })
        }).collect());
    }
    m.grid(c.stone, &o, true, 0);
    if eye {
        // The eye: a short shaft up to the sky.
        m.el(Kind::Wall, "eye of the roof");
        m.tint = -10;
        let n = g[0].len();
        let r = &g[g.len() - 1];
        for j in 0..n - 1 {
            let up = |q: V3| p3(q.x * 1.1, q.y * 1.1, q.z + 2.2);
            m.quad(c.stone, r[j + 1], r[j], up(r[j]), up(r[j + 1]));
        }
    }
    m.tint = was;
}

/// The floor with a hole for the pit, whose line is given.
fn ground(m: &mut Model, c: &Cave, mat: Mat, pit: &Vec<V2>, deep: f64) {
    let n = pit.len();
    m.el(Kind::Slab, "floor");
    let out: Vec<V2> = pit.iter().map(|q| {
        let t = angle(q.y, q.x);
        // Under the wall, and out through the mouth to a terrace.
        let mut d = t - c.at;
        while d > PI {
            d -= TAU;
        }
        while d < -PI {
            d += TAU;
        }
        let r = c.plan(t) * 1.12 + if size_of(d) < c.gap(0.0) * 1.1 { 1.5 } else { 0.0 };
        p2(r * cos(t), r * sin(t))
    }).collect();
    for i in 0..n {
        let j = (i + 1) % n;
        for k in 0..6 {
            let f = |i: usize, k: usize| { let t = k as f64 / 6.0; p3(lerp(pit[i].x, out[i].x, t), lerp(pit[i].y, out[i].y, t), 0.0) };
            m.quad(mat, f(i, k), f(i, k + 1), f(j, k + 1), f(j, k));
        }
        if deep > 0.0 {
            m.quad(mat, p3(pit[i].x, pit[i].y, -deep), p3(pit[j].x, pit[j].y, -deep), p3(pit[j].x, pit[j].y, 0.0), p3(pit[i].x, pit[i].y, 0.0));
        }
    }
    let mid = pit.iter().fold(p2(0.0, 0.0), |a, q| p2(a.x + q.x / n as f64, a.y + q.y / n as f64));
    for i in 0..n {
        let j = (i + 1) % n;
        m.tri(mat, p3(mid.x, mid.y, -deep), p3(pit[i].x, pit[i].y, -deep), p3(pit[j].x, pit[j].y, -deep));
    }
}

/// A seat along part of the pit's wall, with a back, loose cushions and a
/// softer edge than a box has.
fn couch(m: &mut Model, line: &Vec<V2>, mid: V2, z: f64, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "sunken sofa");
    let was = m.tint;
    m.tint = -58;
    let inn = |q: V2, d: f64| -> V2 {
        let l = max(dist2(q, mid), 1e-6);
        p2(q.x + (mid.x - q.x) / l * d, q.y + (mid.y - q.y) / l * d)
    };
    let prof = [(0.0, 0.02), (0.0, 0.76), (0.06, 0.82), (0.2, 0.82), (0.27, 0.74), (0.3, 0.48), (0.36, 0.45), (0.92, 0.46), (0.99, 0.4), (1.0, 0.3), (0.96, 0.1), (0.96, 0.0)];
    let mut g: Vec<Vec<V3>> = Vec::new();
    for (d, h) in prof {
        g.push(line.iter().map(|q| { let p = inn(*q, d); p3(p.x, p.y, z + h) }).collect());
    }
    g.reverse();
    m.grid(mat, &g, false, 1);
    for (end, flip) in [(0, true), (line.len() - 1, false)] {
        for i in 0..prof.len() {
            let f = |k: usize| { let k = k % prof.len(); let p = inn(line[end], prof[k].0); p3(p.x, p.y, z + prof[k].1) };
            let b = inn(line[end], 0.5);
            let o = p3(b.x, b.y, z + 0.2);
            if flip { m.tri(mat, o, f(i), f(i + 1)) } else { m.tri(mat, o, f(i + 1), f(i)) }
        }
    }
    // Cushions leaning on the back.
    m.tint = 0;
    let mut run = 0.0;
    let mut next = 0.4;
    for i in 1..line.len() {
        run += dist2(line[i - 1], line[i]);
        if run > next {
            next = run + rng.range(0.5, 1.1);
            let q = inn(line[i], 0.44);
            let f = m.frame;
            m.place(q.x, q.y, z + 0.44, angle(mid.y - q.y, mid.x - q.x) + PI / 2.0 + rng.range(-0.3, 0.3));
            m.tint = rng.range(-60.0, 40.0) as i8;
            m.el(Kind::Furniture, "cushion");
            let k = rng.range(0.19, 0.27);
            soft(m, [Mat::Fabric, Mat::Leather, Mat::Rug, mat][rng.below(4)], p3(-k, -0.08, 0.0), p3(k, 0.1, k * 1.7), 0.07, 0.03);
            m.frame = f;
        }
    }
    m.tint = was;
}

/// A round or square carpet of bands and small figures.
fn carpet(m: &mut Model, x: f64, y: f64, z: f64, w: f64, d: f64, turn: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "carpet");
    let f = m.frame;
    let was = m.tint;
    m.place(x, y, z, turn);
    m.tint = -46;
    m.cube(Mat::RedPaint, -w / 2.0, -d / 2.0, 0.0, w / 2.0, d / 2.0, 0.012);
    for (k, mat, t) in [(0.07, Mat::Linen, -70), (0.11, Mat::Curtain, -60), (0.3, Mat::Leather, -10), (0.34, Mat::RedPaint, -20)] {
        m.tint = t;
        m.cube(mat, -w / 2.0 + k, -d / 2.0 + k, 0.012, w / 2.0 - k, d / 2.0 - k, 0.013 + k * 0.008);
    }
    let (nx, ny) = ((w / 0.42) as usize, (d / 0.42) as usize);
    for i in 0..nx {
        for j in 0..ny {
            let (u, v) = ((i as f64 + 0.5) / nx as f64 * (w - 0.9) - (w - 0.9) / 2.0, (j as f64 + 0.5) / ny as f64 * (d - 0.9) - (d - 0.9) / 2.0);
            let s = 0.12;
            m.tint = -50 + ((i + j) % 3) as i8 * 26;
            let mat = [Mat::Linen, Mat::Gold, Mat::Curtain][(i + 2 * j) % 3];
            m.quad(mat, p3(u - s, v, 0.018), p3(u, v - s, 0.018), p3(u + s, v, 0.018), p3(u, v + s, 0.018));
        }
    }
    let _ = rng;
    m.tint = was;
    m.frame = f;
}

fn lantern(m: &mut Model, x: f64, y: f64, z: f64, s: f64) {
    m.el(Kind::Furniture, "lantern");
    m.drum(Mat::DarkMetal, x, y, 0.09 * s, z, z + 0.02 * s, 10);
    m.lathe(Mat::AmberLight, x, y, &[(0.0, z + 0.03 * s), (0.05 * s, z + 0.05 * s), (0.055 * s, z + 0.18 * s), (0.0, z + 0.22 * s)], 10, 0.0, TAU, 1);
    for i in 0..4 {
        let a = i as f64 * PI / 2.0;
        m.drum(Mat::DarkMetal, x + 0.08 * s * cos(a), y + 0.08 * s * sin(a), 0.006 * s, z, z + 0.28 * s, 4);
    }
    m.lathe(Mat::DarkMetal, x, y, &[(0.1 * s, z + 0.28 * s), (0.03 * s, z + 0.36 * s), (0.0, z + 0.38 * s)], 10, 0.0, TAU, 1);
}

/// An arched recess lined with cut stone, with shelves and a hidden light.
fn niche(m: &mut Model, l: &Line, w: f64, h: f64, shelves: usize, rng: &mut Rng) {
    let u = l.l / 2.0;
    let top = Top::Round;
    let spring = h - w / 2.0;
    m.el(Kind::Wall, "niche");
    let was = m.tint;
    m.tint = -24;
    // The line runs with the room on its right.
    m.block(Mat::Stone, l, u - w / 2.0 - 0.28, u - w / 2.0, -0.9, 0.12, 0.0, spring);
    m.block(Mat::Stone, l, u + w / 2.0, u + w / 2.0 + 0.28, -0.9, 0.12, 0.0, spring);
    let n = 16;
    for i in 0..n {
        let f = |i: usize, r: f64, v: f64| { let a = PI - i as f64 / n as f64 * PI; l.at(u + r * cos(a), v, spring + r * sin(a)) };
        let (r0, r1) = (w / 2.0, w / 2.0 + 0.28);
        m.hexa(Mat::Stone, [f(i, r0, 0.12), f(i + 1, r0, 0.12), f(i + 1, r0, -0.9), f(i, r0, -0.9), f(i, r1, 0.12), f(i + 1, r1, 0.12), f(i + 1, r1, -0.9), f(i, r1, -0.9)]);
        // The back of it, lit from below the shelves.
        m.tint = 10;
        m.tri(Mat::Stone, l.at(u, -0.62, spring), f(i + 1, r0, -0.62), f(i, r0, -0.62));
        m.tint = -24;
    }
    m.tint = 10;
    m.quad(Mat::Stone, l.at(u - w / 2.0, -0.62, 0.0), l.at(u + w / 2.0, -0.62, 0.0), l.at(u + w / 2.0, -0.62, spring), l.at(u - w / 2.0, -0.62, spring));
    let _ = top;
    m.tint = was;
    for s in 0..shelves {
        let z = 0.55 + (h - 0.75) * s as f64 / shelves as f64;
        // A shelf is as long as the arch is wide at its height.
        let up = max(0.0, z + 0.3 - spring);
        let k = root(max(w * w / 4.0 - up * up, 0.04)) - 0.02;
        m.el(Kind::Furniture, "shelf");
        m.block(Mat::DarkTimber, l, u - k, u + k, -0.6, -0.24, z, z + 0.04);
        m.block(Mat::Lamp, l, u - k * 0.92, u + k * 0.92, -0.59, -0.57, z - 0.03, z - 0.005);
        if s % 2 == 0 || rng.chance(0.4) {
            let f = m.frame;
            let o = l.flat(u - k * 0.92, -0.62);
            m.place(o.x, o.y, z + 0.04, angle(l.dy, l.dx) + PI);
            // Books stand with their backs to the room.
            m.frame = f;
            let q = l.flat(u + k * 0.92, -0.6);
            m.place(q.x, q.y, 0.0, angle(l.dy, l.dx) + PI);
            m.el(Kind::Furniture, "books");
            books(m, 0.0, k * rng.range(1.0, 1.8), 0.0, z + 0.04, 0.27, rng);
            m.frame = f;
        } else {
            for q in 0..3 {
                let p = l.flat(u + (q as f64 - 1.0) * k * 0.55, -0.42);
                m.el(Kind::Furniture, "vessel");
                let r = rng.range(0.05, 0.1);
                m.lathe([Mat::Bronze, Mat::Ceramic, Mat::Glass][rng.below(3)], p.x, p.y, &[(r * 0.6, z + 0.04), (r, z + 0.1), (r * 0.8, z + 0.17), (r * 0.35, z + 0.22), (r * 0.45, z + 0.27)], 12, 0.0, TAU, 1);
            }
        }
    }
}

/// What lies outside: water far below, and land or a city beyond it.
fn view(m: &mut Model, c: &Cave, sort: usize, night: bool, rng: &mut Rng) {
    let low = -46.0;
    m.el(Kind::Terrain, "water");
    m.tint = if night { -70 } else { 10 };
    m.quad(Mat::Slate, p3(-4600.0, -4600.0, low), p3(4600.0, -4600.0, low), p3(4600.0, 4600.0, low), p3(-4600.0, 4600.0, low));
    m.tint = 0;
    let (ox, oy) = (cos(c.at), sin(c.at));
    let at = |d: f64, s: f64| p2(ox * d - oy * s, oy * d + ox * s);
    let hill = |m: &mut Model, d0: f64, d1: f64, half: f64, high: f64, k: u64, gap: f64| {
        let (rows, cols) = (26, 150);
        let was = m.tint;
        let f = |i: usize, j: usize| -> V3 {
            let (t, s) = (i as f64 / rows as f64, j as f64 / cols as f64 * 2.0 - 1.0);
            let q = at(lerp(d0, d1, t), s * half);
            let (mut h, mut a, mut w) = (0.0, 0.5, 3.4 / half);
            for o in 0..6 {
                let n = 1.0 - size_of(2.0 * noise(q.x * w + 60.0 + o as f64 * 9.0, q.y * w + 60.0, c.seed + k + o) - 1.0);
                h += a * n * n;
                a *= 0.5;
                w *= 2.1;
            }
            let side = lerp(1.0, smooth(limit((size_of(s) - 0.1) / 0.5, 0.0, 1.0)), gap);
            p3(q.x, q.y, low - 6.0 + high * sin(t * PI) * side * (h * 1.7 - 0.2))
        };
        for i in 0..rows {
            for j in 0..cols {
                let (a, b, d, e) = (f(i, j), f(i, j + 1), f(i + 1, j + 1), f(i + 1, j));
                let n = unit(cross(sub(e, a), sub(b, a)));
                let snow = !night && a.z > high * 0.5 && high > 300.0;
                let mat = if snow { Mat::Snow } else if size_of(n.z) > 0.75 { Mat::Grass } else { Mat::Granite };
                m.tint = if night { -100 } else if mat == Mat::Grass { -60 } else { 0 };
                m.tri(mat, a, e, d);
                m.tri(mat, a, d, b);
            }
        }
        m.tint = was;
    };
    m.el(Kind::Terrain, "far land");
    match sort {
        0 => {
            hill(m, 2300.0, 4200.0, 3600.0, 420.0, 60, 0.0);
            m.el(Kind::Wall, "city");
            m.tint = if night { -100 } else { 0 };
            // Lower at the edges, a cluster of towers in the middle.
            for _ in 0..900 {
                let s = (rng.unit() + rng.unit() + rng.unit() - 1.5) / 1.5;
                let q = at(rng.range(900.0, 2100.0), s * 1700.0);
                let tall = 9.0 + 420.0 * rng.unit() * rng.unit() * rng.unit() * rng.unit() * (1.0 - size_of(s)) + 34.0 * rng.unit() * (1.0 - size_of(s));
                let w = rng.range(9.0, 24.0);
                m.cube(Mat::Slate, q.x - w, q.y - w, low, q.x + w, q.y + w, low + tall);
                let n = (tall / 9.0) as usize + 1;
                for f in 0..n {
                    if night && rng.chance(0.55) {
                        let (z, u) = (low + 4.0 + f as f64 * 9.0, rng.range(-0.8, 0.3) * w);
                        let l = along(p2(q.x + w * oy - ox * w * 1.02, q.y - w * ox - oy * w * 1.02), p2(q.x - w * oy - ox * w * 1.02, q.y + w * ox - oy * w * 1.02));
                        let _ = u;
                        let a = rng.range(0.1, 0.5) * l.l;
                        let b = a + rng.range(0.15, 0.45) * l.l;
                        let mat = if rng.chance(0.3) { Mat::Lamp } else { Mat::AmberLight };
                        for v in [-1.5, 1.5] {
                            m.quad(mat, l.at(a, v, z), l.at(b, v, z), l.at(b, v, z + 3.0), l.at(a, v, z + 3.0));
                            m.quad(mat, l.at(b, v, z), l.at(a, v, z), l.at(a, v, z + 3.0), l.at(b, v, z + 3.0));
                        }
                    }
                }
            }
        }
        1 => {
            // Cliffs that come down to the sea on one side.
            for s in [-1.0, 1.0] {
                let mut g: Vec<Vec<V3>> = Vec::new();
                for i in 0..34 {
                    let t = i as f64 / 33.0;
                    g.push((0..90).map(|j| {
                        let d = 14.0 + j as f64 * 6.5;
                        let n = noise(d * 0.021, 4.0 + s, c.seed + 70);
                        let o = noise(d * 0.09, t * 5.0 + 9.0, c.seed + 71) - 0.5;
                        let q = at(d, s * (24.0 + 60.0 * n + d * if s > 0.0 { 0.16 } else { 0.42 } + 46.0 * t * t + 13.0 * o));
                        p3(q.x, q.y, low - 2.0 + (70.0 + 50.0 * n) * t + 5.0 * o)
                    }).collect());
                }
                if s < 0.0 {
                    g.reverse();
                }
                m.grid(Mat::Granite, &g, false, 0);
            }
        }
        2 => {
            hill(m, 1300.0, 3800.0, 3400.0, 1150.0, 80, 0.7);
            hill(m, 500.0, 1200.0, 1900.0, 210.0, 90, 1.0);
        }
        _ => {
            for (i, d) in [420.0, 760.0, 1300.0].iter().enumerate() {
                hill(m, *d, d * 1.5, d * 1.1, 60.0 + d * 0.16, 100 + 7 * i as u64, 0.6);
            }
        }
    }
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: f64, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    let a = wide / 2.0;
    let b = a * [1.02, 1.45, 0.82, 1.12][p[0]] * rng.range(0.95, 1.06);
    let h = max(3.6, a * rng.range(0.62, 0.8)) + 0.8 * (floors - 1.0);
    let at = PI / 2.0 + rng.range(-0.16, 0.16);
    let (w, top) = match p[1] { 0 => (0.72, 0.92), 1 => (0.56, 0.96), 2 => (0.98, 0.72), 3 => (0.96, 0.88), _ => (0.84, 0.92) };
    let c = Cave { stone: if p[7] == 2 { Mat::Granite } else { Mat::Mudbrick }, a, b, h, w: w * rng.range(0.92, 1.08) * if p[0] == 1 { 1.05 } else { 1.0 }, top: h * top, at, seed: rng.next() % 100000, bean: p[0] == 3 };
    let night = p[7] < 2;
    match p[7] {
        0 => m.fact("Mood", "dusk".to_string()),
        1 => m.fact("Mood", "moonlight".to_string()),
        3 => m.fact("Hour", "7.6".to_string()),
        _ => {}
    }
    m.fact("Open water", "yes".to_string());
    m.place(0.0, 0.0, 0.0, 0.0);
    m.storeys.push(Storey { level: 0.0, height: h });
    m.storey = 0;
    let room = m.space("Living space", -a, -b, a, b, h, 1.92, false);
    m.spaces[room].area = PI * a * b;

    // ------------------------------------------------------------- the ways in
    let floor = [Mat::RedPaint, Mat::Slate, Mat::FloorStone, Mat::DarkTimber][p[4]];
    let was = m.tint;
    let mut doors = vec![PI * 1.5 + rng.range(-0.12, 0.12), PI * if p[3] == 0 { 0.08 } else { 1.12 }];
    if PI * a * b > 380.0 {
        // More people than two ways out may serve.
        doors.push(PI * 1.76);
    }
    // Whether a place on the wall is clear of every door.
    let wall = |t: f64, half: f64| doors.iter().all(|d| {
        let mut e = t - d;
        while e > PI {
            e -= TAU;
        }
        while e < -PI {
            e += TAU;
        }
        size_of(e) * c.plan(t) > half + 0.95
    });
    for t in doors.iter() {
        let t = *t;
        let l = c.face(t, 1.5, 0.35);
        let q = l.flat(0.75, 0.0);
        m.link(room, OUTSIDE, q.x, q.y, 1.0);
        m.el(Kind::Door, "door");
        m.tint = -30;
        m.block(c.stone, &l, 0.0, 0.2, -1.6, 0.2, 0.0, 2.35);
        m.block(c.stone, &l, 1.3, 1.5, -1.6, 0.2, 0.0, 2.35);
        m.block(c.stone, &l, 0.0, 1.5, -1.6, 0.2, 2.15, 2.4);
        m.tint = -20;
        m.block(Mat::DoorWood, &l, 0.2, 1.3, -0.12, -0.06, 0.02, 2.15);
        m.block(Mat::Bronze, &l, 1.16, 1.2, -0.06, 0.0, 0.92, 1.12);
        m.tint = was;
    }

    // ------------------------------------------------------- the pit and seats
    let deep = if p[2] == 4 { 0.0 } else { 0.6 };
    let size = min(a, b) * if p[2] == 4 { 0.42 } else { rng.range(0.46, 0.54) };
    let size = min(size, 5.2);
    // Where the rock comes in, the pit gives way.
    let tight = (0..72).fold(1.0e9, |k, i| min(k, c.plan(i as f64 / 72.0 * TAU)));
    let size = max(1.7, min(size, tight - 1.9));
    let mid = p2(0.0, b * if p[0] == 1 { 0.05 } else { 0.0 });
    let n = 96;
    let line: Vec<V2> = (0..n).map(|i| {
        let t = i as f64 / n as f64 * TAU;
        let k = if p[2] == 2 { min(1.0 / max(size_of(cos(t)), size_of(sin(t))), 1.32) * 0.88 } else { 1.0 };
        p2(mid.x + size * k * cos(t), mid.y + size * k * sin(t))
    }).collect();
    m.tint = [50, -30, -30, 0][p[4]];
    ground(m, &c, floor, &line, deep);
    m.tint = was;
    let cloth = [Mat::Leather, Mat::Fabric, Mat::Slate, Mat::Rug][rng.below(4)];
    // The steps down are on the side of the way in, clear of the seats.
    let steps = if p[2] == 1 { 1.5 } else { 1.68 } * PI;
    if deep > 0.0 {
        m.el(Kind::Stair, "steps to the seats");
        let half = 0.8;
        let (cs, sn) = (cos(steps), sin(steps));
        let edge = {
            let k = (steps / TAU * n as f64) as usize % n;
            dist2(line[k], mid)
        };
        for i in 0..3 {
            let r1 = edge + 0.05;
            let r0 = edge - 0.32 * (i as f64 + 1.0);
            let f = |r: f64, s: f64| p2(mid.x + r * cs - s * sn, mid.y + r * sn + s * cs);
            let l = along(f(r0, half), f(r0, -half));
            let _ = l;
            let (z0, z1) = (-deep, -0.15 * (i as f64 + 1.0));
            let q = [f(r0, half), f(r0, -half), f(r1, -half), f(r1, half)];
            m.tint = -10;
            m.hexa(c.stone, [p3(q[0].x, q[0].y, z0), p3(q[1].x, q[1].y, z0), p3(q[2].x, q[2].y, z0), p3(q[3].x, q[3].y, z0), p3(q[0].x, q[0].y, z1), p3(q[1].x, q[1].y, z1), p3(q[2].x, q[2].y, z1), p3(q[3].x, q[3].y, z1)]);
        }
        m.tint = was;
        m.check("stair.riser", 0.15, 0.178, true);
        m.check("stair.riser.min", 0.15, 0.102, false);
        m.check("stair.tread", 0.32, 0.279, false);
        m.check("stair.width", 2.0 * half, 1.118, false);
        // Seats fill the rest of the ring, or the half that faces the view.
        let clear = (half + 0.2) / (edge * 0.8);
        let (t0, t1) = if p[2] == 1 { (steps - PI * 0.62, steps + PI * 0.62) } else { (steps - PI, steps + PI) };
        for (s0, s1) in [(t0, steps - clear), (steps + clear, t1 - if p[2] == 1 { 0.0 } else { 0.001 })] {
            let k = max(4.0, ceil((s1 - s0) / 0.065)) as usize;
            let part: Vec<V2> = (0..k + 1).map(|i| {
                let t = lerp(s0, s1, i as f64 / k as f64);
                let k = if p[2] == 2 { min(1.0 / max(size_of(cos(t)), size_of(sin(t))), 1.32) * 0.88 } else { 1.0 };
                p2(mid.x + (size * k - 0.03) * cos(t), mid.y + (size * k - 0.03) * sin(t))
            }).collect();
            couch(m, &part, mid, -deep, cloth, rng);
        }
    } else {
        m.tint = -30;
        for s in [-1.0, 1.0] {
            let l: Vec<V2> = (0..14).map(|i| p2(mid.x + s * 2.2, mid.y + s * (i as f64 / 13.0 * 3.0 - 1.5))).collect();
            // A straight seat has its middle far off, so that it stays straight.
            couch(m, &l, p2(mid.x - s * 60.0, mid.y), 0.0, cloth, rng);
        }
        m.tint = was;
    }
    let inner = size - if deep > 0.0 { 1.35 } else { 0.0 };
    carpet(m, mid.x, mid.y, -deep, min(inner * 1.5, 5.4), min(inner * 1.24, 4.2), rng.range(-0.12, 0.12), rng);
    let tr = limit(inner * 0.34, 0.55, 1.25);
    if p[2] == 3 {
        m.el(Kind::Furniture, "fire bowl");
        m.lathe(Mat::DarkMetal, mid.x, mid.y, &[(tr * 0.4, -deep), (tr * 0.3, -deep + 0.14), (tr, -deep + 0.36), (tr, -deep + 0.42), (tr * 0.9, -deep + 0.42), (0.0, -deep + 0.3)], 28, 0.0, TAU, 2);
        for i in 0..16 {
            let (t, k) = (i as f64 * 2.4, tr * 0.68 * root(i as f64 / 16.0));
            let hh = 0.5 * (1.0 - k / tr) + 0.14;
            m.lathe(Mat::AmberLight, mid.x + k * cos(t), mid.y + k * sin(t), &[(0.0, -deep + 0.3), (0.09, -deep + 0.4), (0.05, -deep + 0.32 + hh * 0.6), (0.0, -deep + 0.32 + hh)], 6, 0.0, TAU, 1);
        }
    } else {
        m.el(Kind::Furniture, "low table");
        m.lathe(Mat::DarkTimber, mid.x, mid.y, &[(tr * 0.62, -deep), (tr * 0.56, -deep + 0.06), (tr * 0.5, -deep + 0.28), (tr, -deep + 0.33), (tr, -deep + 0.385), (tr * 0.98, -deep + 0.4), (0.0, -deep + 0.4)], 40, 0.0, TAU, 2);
        for i in 0..5 {
            let (t, k) = (i as f64 * 1.3 + 0.4, tr * 0.55);
            candle(m, mid.x + k * cos(t), mid.y + k * sin(t), -deep + 0.4, rng.range(0.05, 0.16), Mat::Bronze);
        }
        let f = m.frame;
        m.place(mid.x, mid.y, 0.0, rng.range(0.0, 3.0));
        books(m, -0.2, 0.16, -0.12, -deep + 0.4, 0.2, rng);
        m.frame = f;
    }

    // ----------------------------------------------------------------- the rock
    shell(m, &c, p[5] == 1);
    let light = |m: &mut Model, x: f64, y: f64, z: f64| {
        m.el(Kind::Ornament, "roof lamp");
        m.lathe(Mat::DarkMetal, x, y, &[(0.07, z - 0.12), (0.07, z + 0.4)], 10, 0.0, TAU, 1);
        m.lathe(Mat::AmberLight, x, y, &[(0.0, z - 0.125), (0.055, z - 0.12)], 10, 0.0, TAU, 1);
    };
    if p[5] != 1 {
        for i in 0..if p[5] == 3 { 26 } else { 8 } {
            let t = i as f64 * 2.4;
            let q = c.rock(t, 0.62 + 0.36 * ((i * 7) % 10) as f64 / 10.0);
            light(m, q.x * 0.98, q.y * 0.98, q.z - 0.06);
        }
    }
    if p[5] == 2 {
        m.el(Kind::Ornament, "hanging stone");
        m.tint = -36;
        for i in 0..70 {
            let t = i as f64 * 2.4;
            let q = c.rock(t, rng.range(0.55, 0.99));
            if noise(q.x * 0.6 + 80.0, q.y * 0.6 + 80.0, c.seed) < 0.45 {
                continue;
            }
            let l = rng.range(0.4, 1.0) * min(2.4, h * 0.3);
            // Law: nothing hangs where a head could meet it.
            if q.z - l < 2.5 {
                continue;
            }
            m.lathe(c.stone, q.x, q.y, &[(0.0, q.z - l), (0.03, q.z - l * 0.8), (0.09, q.z - l * 0.4), (0.16, q.z - l * 0.1), (0.34, q.z + 0.4)], 7, 0.0, TAU, 0);
        }
        m.tint = was;
    }
    let (ox, oy) = (cos(at), sin(at));
    let r = c.plan(at);
    if p[1] == 3 {
        // A pillar the sea left standing, to one side of the middle.
        m.el(Kind::Column, "pillar of rock");
        m.tint = -34;
        let s = if rng.chance(0.5) { 1.0 } else { -1.0 } * r * c.w * 0.4;
        let q = p2(ox * r * 0.94 - oy * s, oy * r * 0.94 + ox * s);
        let k = limit(a * 0.075, 0.45, 1.3);
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..27 {
            let t = i as f64 / 26.0;
            let z = t * c.top * 1.12;
            let w = k * (0.8 + 2.6 * (t - 0.42) * (t - 0.42) * if t > 0.42 { 2.6 } else { 1.7 });
            g.push((0..29).map(|j| {
                let v = (j % 28) as f64 / 28.0 * TAU;
                let e = w * (0.78 + 0.5 * noise(cos(v) * 1.4 + 4.0, sin(v) * 1.4 + z * 0.8, c.seed + 20) + 0.16 * noise(v * 3.0, z * 3.0, c.seed + 21));
                p3(q.x + e * cos(v), q.y + e * sin(v), z)
            }).collect());
        }
        m.grid(c.stone, &g, true, 0);
        m.tint = was;
    }
    // A guard across the whole of the mouth: there is a drop outside.
    let half = c.gap(0.0) + 0.12;
    let bow: Vec<V2> = (0..17).map(|i| { let t = at - half + 2.0 * half * i as f64 / 16.0; let q = c.plan(t) + 0.7; p2(q * cos(t), q * sin(t)) }).collect();
    if p[1] == 4 {
        // Glass from the floor to the rock over half of it.
        for i in 0..8 {
            let l = along(bow[i], bow[i + 1]);
            m.el(Kind::Window, "tall glass");
            m.block(Mat::Glass, &l, 0.03, l.l - 0.03, -0.012, 0.012, 0.05, c.top + 0.6);
            m.el(Kind::Window, "glazing bars");
            m.block(Mat::DarkMetal, &l, -0.03, 0.03, -0.06, 0.06, 0.0, c.top + 0.8);
            for z in [0.03, c.top * 0.36, c.top * 0.72] {
                m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.04, 0.04, z - 0.03, z + 0.03);
            }
        }
    }
    let first = if p[1] == 4 { 8 } else { 0 };
    for i in first..16 {
        m.rail(Mat::DarkMetal, bow[i], bow[i + 1], 0.0, 1.1, 0.11);
    }

    // ------------------------------------------------------------------ the side
    let f = feel(Look::Industrial);
    match p[3] {
        0 => {
            // A stair that climbs along the rock to a ledge of books.
            let up = limit(h * 0.42, 2.2, 3.0);
            let n = ceil(up / 0.17) as usize;
            let rise = up / n as f64;
            let run = c.plan(PI) * 0.8;
            let t0 = PI * 1.3;
            let step = 0.3 / run;
            let in_ = |t: f64, d: f64, z: f64| -> V3 { let q = c.plan(t) - d; p3(q * cos(t), q * sin(t), z) };
            let (d0, d1) = (0.0, 1.75);
            m.el(Kind::Stair, "stair in the rock");
            m.check("stair.riser", rise, 0.178, true);
            m.check("stair.riser.min", rise, 0.102, false);
            m.check("stair.tread", 0.3, 0.279, false);
            m.check("stair.width", 1.2, 1.118, false);
            m.check("stair.flight", up, 3.658, true);
            m.tint = -24;
            for i in 0..n {
                let (a0, a1) = (t0 - i as f64 * step, t0 - (i + 1) as f64 * step);
                let z = (i + 1) as f64 * rise;
                m.hexa(Mat::Stone, [in_(a1, d1, 0.0), in_(a0, d1, 0.0), in_(a0, d0, 0.0), in_(a1, d0, 0.0), in_(a1, d1, z), in_(a0, d1, z), in_(a0, d0, z), in_(a1, d0, z)]);
            }
            let t1 = t0 - n as f64 * step;
            let t2 = max(at + c.gap(up) + 0.25, t1 - 1.1);
            let cuts = 12;
            m.el(Kind::Slab, "ledge");
            for i in 0..cuts {
                let (a0, a1) = (lerp(t1, t2, i as f64 / cuts as f64), lerp(t1, t2, (i + 1) as f64 / cuts as f64));
                m.hexa(Mat::Stone, [in_(a1, d1, up - 0.3), in_(a0, d1, up - 0.3), in_(a0, d0, up - 0.3), in_(a1, d0, up - 0.3), in_(a1, d1, up), in_(a0, d1, up), in_(a0, d0, up), in_(a1, d0, up)]);
            }
            m.tint = was;
            // Guards on the open side of the flight, the ledge and its end.
            m.el(Kind::Railing, "stair guard");
            m.check("guard.height", 1.1, 1.067, false);
            for i in 0..n {
                let t = t0 - (i as f64 + 0.5) * step;
                let z = (i + 1) as f64 * rise;
                m.bar(Mat::DarkMetal, in_(t, d1 - 0.05, z), in_(t, d1 - 0.05, z + 1.1), 0.014, 0.014);
                m.bar(Mat::DarkMetal, in_(t + step / 2.0, d1 - 0.05, z + 1.1 - rise / 2.0), in_(t - step / 2.0, d1 - 0.05, z + 1.1 + rise / 2.0), 0.045, 0.045);
            }
            for i in 0..cuts {
                let q = |i: usize| { let v = in_(lerp(t1, t2, i as f64 / cuts as f64), d1 - 0.05, up); p2(v.x, v.y) };
                m.rail(Mat::DarkMetal, q(i), q(i + 1), up, 1.1, 0.11);
            }
            let (e0, e1) = (in_(t2, d1 - 0.05, up), in_(t2, 0.1, up));
            m.rail(Mat::DarkMetal, p2(e0.x, e0.y), p2(e1.x, e1.y), up, 1.1, 0.11);
            for i in 0..4 {
                let l = c.face(lerp(t1, t2, (i as f64 + 0.6) / 4.2), 1.5, 0.05);
                let z = m.frame;
                m.place(0.0, 0.0, up, 0.0);
                niche(m, &l, 1.1, min(2.0, h * 0.8 - up), 4, rng);
                m.frame = z;
                let q = in_(lerp(t1, t2, (i as f64 + 0.2) / 4.2), d1 - 0.35, up);
                lantern(m, q.x, q.y, up, 1.1);
            }
            for i in 0..3 {
                let t = PI * (-0.05 - 0.09 * i as f64);
                if wall(t, 0.95) {
                    let l = c.face(t, 1.9, 0.3);
                    niche(m, &l, 1.35, min(2.5, h * 0.55), 4, rng);
                }
            }
        }
        1 => {
            for i in 0..4 {
                for t in [PI * (0.12 - 0.12 * i as f64), PI * (0.9 + 0.12 * i as f64)] {
                    if wall(t, 1.1) {
                        let l = c.face(t, 2.0, 0.3);
                        niche(m, &l, rng.range(1.2, 1.7), min(rng.range(2.2, 2.9), h * 0.6), 4, rng);
                    }
                }
            }
        }
        2 => {
            let t = PI * 0.03;
            let l = c.face(t, 2.4, 1.0);
            let z = m.frame;
            let q = l.flat(1.2, 0.0);
            m.place(q.x, q.y, 0.0, t - PI / 2.0 + PI);
            fireplace(m, &feel(Look::Medieval), Look::Medieval, min(3.0, h * 0.6), 0.4, rng);
            m.frame = z;
            for t in [-PI * 0.13, PI * 0.18, PI * 0.93, PI * 1.24] {
                if wall(t, 1.0) {
                    let l = c.face(t, 2.0, 0.3);
                    niche(m, &l, 1.3, min(2.4, h * 0.56), 4, rng);
                }
            }
        }
        3 => {
            for i in 0..5 {
                for t in [PI * (0.13 - 0.1 * i as f64), PI * (0.87 + 0.1 * i as f64)] {
                    if !wall(t, 1.1) {
                        continue;
                    }
                    let (w, k) = (rng.range(1.1, 1.9), rng.range(1.1, 1.7));
                    let l = c.face(t, w + 0.4, 0.75);
                    m.el(Kind::Ornament, "picture");
                    let z = 1.0;
                    m.block(Mat::Bronze, &l, 0.14, l.l - 0.14, -0.06, 0.0, z - 0.06, z + k + 0.06);
                    crate::decor::canvas(m, &l, 0.2, l.l - 0.2, z, z + k, 0.015, rng.below(4) as u8, rng);
                    m.el(Kind::Ornament, "picture lamp");
                    m.block(Mat::Bronze, &l, l.l / 2.0 - 0.3, l.l / 2.0 + 0.3, 0.12, 0.18, z + k + 0.16, z + k + 0.2);
                    m.block(Mat::Lamp, &l, l.l / 2.0 - 0.28, l.l / 2.0 + 0.28, 0.13, 0.17, z + k + 0.145, z + k + 0.16);
                }
            }
        }
        _ => {
            let k = 12;
            m.el(Kind::Furniture, "bar");
            for i in 0..k {
                let f = |i: usize, d: f64| { let t = PI * (0.12 - 0.026 * i as f64); let q = c.plan(t) - d; p2(q * cos(t), q * sin(t)) };
                let l = along(f(i, 2.1), f(i + 1, 2.1));
                m.block(Mat::DarkTimber, &l, 0.0, l.l + 0.02, -0.5, 0.0, 0.0, 1.0);
                m.block(Mat::Granite, &l, 0.0, l.l + 0.04, -0.56, 0.1, 1.0, 1.05);
                m.block(Mat::Lamp, &l, 0.0, l.l, 0.0, 0.03, 0.96, 0.985);
                if i % 2 == 1 {
                    let q = l.flat(0.0, 0.5);
                    m.lathe(Mat::DarkMetal, q.x, q.y, &[(0.2, 0.0), (0.2, 0.02), (0.03, 0.04), (0.03, 0.68)], 12, 0.0, TAU, 2);
                    m.lathe(Mat::Leather, q.x, q.y, &[(0.19, 0.68), (0.2, 0.74), (0.16, 0.77), (0.0, 0.77)], 16, 0.0, TAU, 1);
                }
            }
            for i in 0..3 {
                let t = PI * (0.08 - 0.11 * i as f64);
                if wall(t, 1.1) {
                    let l = c.face(t, 2.0, 0.3);
                    niche(m, &l, 1.6, min(2.6, h * 0.58), 5, rng);
                }
            }
        }
    }

    // ------------------------------------------------- plants and small lights
    let kind = feel(Look::Medieval);
    for s in [-1.0, 1.0] {
        for i in 0..3 {
            let t = at + s * (c.gap(0.0) + 0.05 + 0.17 * i as f64);
            let q = c.plan(t) - 0.95;
            plant(m, &kind, q * cos(t), q * sin(t), 0.0, rng.range(0.9, 2.0), [1, 2, 1][i]);
        }
    }
    for i in 0..18 {
        let t = i as f64 / 18.0 * TAU + rng.range(-0.1, 0.1);
        let q = size + rng.range(0.25, 0.6);
        // The head of the steps is kept clear.
        let mut d = t - steps;
        while d < -PI {
            d += TAU;
        }
        if deep > 0.0 && size_of(d) > 0.4 && i % 2 == 0 && p[2] != 2 {
            if i % 4 == 0 { lantern(m, mid.x + q * cos(t), mid.y + q * sin(t), 0.0, 1.3) } else { m.el(Kind::Furniture, "candle"); candle(m, mid.x + q * cos(t), mid.y + q * sin(t), 0.0, 0.18, Mat::Bronze) }
        }
    }
    for t in [at + c.gap(0.0) + 0.5, at - c.gap(0.0) - 0.42] {
        let q = c.plan(t) - 1.5;
        if p[3] != 0 {
            candelabra(m, q * cos(t), q * sin(t), 0.0, 5, Mat::DarkMetal);
        }
    }
    let _ = f;
    view(m, &c, p[6], night, rng);

    // --------------------------------------------------------- what is measured
    let share = 2.0 * c.gap(0.0) / TAU;
    // The rock over the seats and the way round them, measured on the skin.
    let mut low = h;
    for i in 0..60 {
        for j in 0..40 {
            let q = c.rock(i as f64 / 60.0 * TAU, j as f64 / 40.0);
            if q.z > 1.2 && dist2(p2(q.x, q.y), mid) < size + 1.0 {
                low = min(low, q.z);
            }
        }
    }
    m.check("cave.roof", low, 2.29, false);
    m.fact("Mouth", format!("{} % of the wall is open", (share * 100.0) as i64));
    // Seen from beside the way in, over the seats, to the mouth.
    let e = c.plan(PI * 1.46) * if p[0] == 1 { 0.52 } else { 0.72 };
    m.fact("View", format!("{},{},{},{},{},{},{}", e * cos(PI * 1.42), e * sin(PI * 1.46), if deep > 0.0 { 1.75 } else { 1.7 }, ox * r * 0.6, oy * r * 0.6, h * 0.34, 78.0));
    GRAMMAR.describe(m, &p);
    m.fact("Size", format!("{} by {} m, {} m high", (2.0 * a) as i64, (2.0 * b) as i64, h as i64));
    h
}
