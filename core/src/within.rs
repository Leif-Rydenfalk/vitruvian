//! An inside without an outside. It starts with a hallway, and every door of
//! it leads on: into a pool room, a wood under lamps, a hall with slides from
//! gallery to gallery, a village, a stair that only goes down.
//!
//! Nothing here is a drawing of a room. A space is a field: how far a point
//! lies inside its walls, how high its floor is there and how high its
//! ceiling. Walls, floors, pools, bowls, galleries and vaults are all read
//! from those three, so a space may have any plan at all: boxes, wedges,
//! shards, bent bands, spirals, stars, cells and drops.
//!
//! The order of the rules:
//! 1. A door asks for a space. What it becomes is drawn from the kinds that
//!    are unlike the space it is asked from: after a narrow way comes a hall.
//! 2. It is set against the door and must keep half a metre of wall to every
//!    other space, over, under and beside it. If it cannot, it is made
//!    smaller, or another is tried.
//! 3. When all are placed, walls that lie close to each other get a door
//!    too, so that there are ways round and not only ways back.
//! 4. A door that leads nowhere is never built.
//! 5. Each space is lit by the lamps that hang in it and by what comes
//!    through its doors; the light is worked out at points in the air and
//!    thrown back twice by the floor, the walls and the ceiling.

use crate::complex::{house, nest, Nested};
use crate::dials::Dials;
use crate::aqua;
use crate::kit::*;
use crate::math::*;
use crate::memory;
use crate::model::*;
use crate::slides::{self, abs};
use crate::things::{self, THINGS};

/// The wall between two spaces.
const WALL: f64 = 0.5;
/// All floors lie on multiples of this, so that ways can meet again.
const STEP: f64 = 4.0;
/// Width of a gallery along the wall of a hall.
const RING: f64 = 2.6;

type C3 = [f64; 3];

// ------------------------------------------------------------------- plans

enum Bit {
    /// A convex outline, counter-clockwise.
    Hull(Vec<V2>),
    /// All that is near a line.
    Band(Vec<V2>, f64),
    /// A drop with waves in its edge.
    Drop(V2, f64, f64, f64, f64),
}

impl Bit {
    fn inside(&self, p: V2) -> f64 {
        match self {
            Bit::Hull(v) => {
                let mut d = 1.0e9;
                for i in 0..v.len() {
                    let (a, b) = (v[i], v[(i + 1) % v.len()]);
                    let l = max(dist2(a, b), 1e-9);
                    d = min(d, ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / l);
                }
                d
            }
            Bit::Band(v, w) => {
                let mut d = 1.0e9;
                for i in 1..v.len() {
                    d = min(d, off_line(p, v[i - 1], v[i]));
                }
                w - d
            }
            Bit::Drop(at, r, n, amp, phase) => {
                let (x, y) = (p.x - at.x, p.y - at.y);
                let d = root(x * x + y * y);
                let t = if d < 1e-9 { 0.0 } else { angle(y, x) };
                (r * (1.0 + amp * sin(n * t + phase)) - d) / (1.0 + 0.6 * amp * n)
            }
        }
    }
}

fn off_line(p: V2, a: V2, b: V2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = dx * dx + dy * dy;
    let t = if l < 1e-12 { 0.0 } else { limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / l, 0.0, 1.0) };
    dist2(p, p2(a.x + t * dx, a.y + t * dy))
}

struct Form {
    add: Vec<Bit>,
    cut: Vec<Bit>,
    name: &'static str,
}

impl Form {
    fn inside(&self, p: V2) -> f64 {
        let mut v = -1.0e9;
        for b in self.add.iter() {
            v = max(v, b.inside(p));
        }
        for b in self.cut.iter() {
            v = min(v, -b.inside(p));
        }
        v
    }
}

fn slab(at: V2, a: f64, b: f64, turn: f64) -> Bit {
    let (c, s) = (cos(turn), sin(turn));
    Bit::Hull([(-a, -b), (a, -b), (a, b), (-a, b)].iter().map(|q| p2(at.x + q.0 * c - q.1 * s, at.y + q.0 * s + q.1 * c)).collect())
}

/// A convex outline of `n` corners, none of them alike.
fn stone(at: V2, r: f64, n: usize, flat: f64, rng: &mut Rng) -> Bit {
    let from = rng.range(0.0, TAU);
    let mut v = Vec::new();
    for i in 0..n {
        // Points on one oval in order always give a convex outline.
        let t = from + (i as f64 + rng.range(-0.3, 0.3)) * TAU / n as f64;
        v.push(p2(at.x + r * cos(t), at.y + r * flat * sin(t)));
    }
    Bit::Hull(v)
}

pub const FORMS: [&str; 14] = [
    "box", "wings", "stone", "wedge", "bent way", "spiral", "crescent", "drop", "star", "cells", "shards", "ring", "stairway of boxes", "comb",
];

/// The plan of a space, about `r` from its middle to its end.
fn form(sort: usize, r: f64, rng: &mut Rng) -> Form {
    let mut add = Vec::new();
    let mut cut = Vec::new();
    let o = p2(0.0, 0.0);
    match sort {
        0 => add.push(slab(o, r, r * rng.range(0.35, 1.0), 0.0)),
        1 => {
            // Wings at right angles: an L, a T, a cross, a Z.
            let b = r * rng.range(0.24, 0.42);
            add.push(slab(o, r, b, 0.0));
            for _ in 0..1 + rng.below(3) {
                let (w, l) = (r * rng.range(0.2, 0.42), r * rng.range(0.5, 1.0));
                let x = [-r + w, 0.0, r - w, rng.range(-0.6, 0.6) * r][rng.below(4)];
                let y = [-1.0, 1.0, 0.0][rng.below(3)] * (l - b * 0.5);
                add.push(slab(p2(x, y), w, l, 0.0));
            }
        }
        2 => {
            let n = 4 + rng.below(5);
            let k = rng.range(0.55, 1.0);
            add.push(stone(o, r, n, k, rng));
        }
        3 => {
            let (a, b) = (rng.range(0.08, 0.3), rng.range(0.6, 1.0));
            let s = rng.range(-0.3, 0.3);
            add.push(Bit::Hull(vec![p2(-r, (-a + s) * r), p2(r, -b * r), p2(r, b * r), p2(-r, (a + s) * r)]));
        }
        4 => {
            let w = r * rng.range(0.16, 0.3);
            let mut v = vec![p2(-r, rng.range(-0.4, 0.4) * r)];
            let n = 3 + rng.below(3);
            for i in 1..=n {
                let y = if i % 2 == 0 { rng.range(-0.8, -0.1) } else { rng.range(0.1, 0.8) };
                v.push(p2(-r + 2.0 * r * i as f64 / n as f64, y * r));
            }
            add.push(Bit::Band(v, w));
        }
        5 => {
            let turns = rng.range(1.1, 1.9);
            let w = r / (turns * 2.0 + 1.2) * 0.72;
            let n = 40;
            let v = (0..=n).map(|i| {
                let t = i as f64 / n as f64;
                let q = w * 1.1 + (r - w * 2.1) * t;
                p2(q * cos(t * turns * TAU), q * sin(t * turns * TAU))
            }).collect();
            add.push(Bit::Band(v, w));
        }
        6 => {
            let w = r * rng.range(0.2, 0.34);
            let a = rng.range(2.2, 4.6);
            let k = rng.range(0.6, 1.0);
            add.push(Bit::Band((0..=24).map(|i| {
                let t = a * i as f64 / 24.0;
                p2((r - w) * cos(t), (r - w) * k * sin(t))
            }).collect(), w));
        }
        7 => add.push(Bit::Drop(o, r * 0.8, 2.0 + rng.below(4) as f64, rng.range(0.1, 0.3), rng.range(0.0, TAU))),
        8 => {
            let n = 2 + rng.below(3);
            let b = r * rng.range(0.14, 0.3);
            let t0 = rng.range(0.0, 0.5);
            for i in 0..n {
                add.push(slab(o, r * rng.range(0.7, 1.0), b, t0 + i as f64 * PI / n as f64));
            }
        }
        9 => {
            // Six-sided cells grown side by side.
            let q = r * rng.range(0.3, 0.42);
            let mut at = vec![(0i32, 0i32)];
            for _ in 0..30 {
                if at.len() >= 4 + (r / 6.0) as usize {
                    break;
                }
                let c = at[rng.below(at.len())];
                let d = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)][rng.below(6)];
                let e = (c.0 + d.0, c.1 + d.1);
                if !at.contains(&e) && (abs(e.0 as f64) + abs(e.1 as f64)) * q * 1.5 < r * 1.2 {
                    at.push(e);
                }
            }
            for c in at {
                let m = p2(q * 1.5 * c.0 as f64, q * 1.7320508 * (c.1 as f64 + c.0 as f64 / 2.0));
                add.push(Bit::Hull((0..6).map(|i| p2(m.x + q * 1.04 * cos(i as f64 * PI / 3.0), m.y + q * 1.04 * sin(i as f64 * PI / 3.0))).collect()));
            }
        }
        10 => {
            let mut at = o;
            for i in 0..3 + rng.below(3) {
                let q = r * rng.range(0.3, 0.55);
                let n = 3 + rng.below(3);
                let k = rng.range(0.5, 1.0);
                add.push(stone(at, q, n, k, rng));
                let t = rng.range(-0.8, 0.8) + if i % 2 == 0 { 0.0 } else { PI };
                at = p2(limit(at.x + q * 0.8 * cos(t), -r * 0.6, r * 0.6), limit(at.y + q * 0.8 * sin(t), -r * 0.6, r * 0.6));
            }
        }
        11 => {
            let n = 4 + rng.below(4);
            let k = rng.range(0.7, 1.0);
            let w = r * rng.range(0.36, 0.52);
            let ring: Vec<V2> = (0..=n).map(|i| p2((r - w * 0.5) * cos(i as f64 * TAU / n as f64), (r - w * 0.5) * k * sin(i as f64 * TAU / n as f64))).collect();
            add.push(Bit::Band(ring, w * 0.5));
        }
        12 => {
            let n = 3 + rng.below(3);
            let q = r / n as f64;
            for i in 0..n {
                let x = -r + q * (1.0 + 2.0 * i as f64);
                add.push(slab(p2(x, (i as f64 - (n as f64 - 1.0) / 2.0) * q * 0.9), q * 1.12, q * rng.range(0.9, 1.5), 0.0));
            }
        }
        _ => {
            let b = r * rng.range(0.16, 0.24);
            add.push(slab(p2(0.0, -r * 0.4), r, b, 0.0));
            let n = 3 + rng.below(3);
            for i in 0..n {
                let l = r * rng.range(0.35, 0.8);
                add.push(slab(p2(-r + (i as f64 + 0.5) * 2.0 * r / n as f64, -r * 0.4 + l * 0.9), r * 0.6 / n as f64, l, 0.0));
            }
        }
    }
    // Now and then a block of something stands in the middle of it all.
    if r > 13.0 && sort != 5 && sort != 11 && rng.chance(0.25) {
        let q = r * rng.range(0.1, 0.18);
        let n = 3 + rng.below(4);
        let at = p2(rng.range(-0.3, 0.3) * r, rng.range(-0.2, 0.2) * r);
        cut.push(stone(at, q, n, 0.8, rng));
    }
    Form { add, cut, name: FORMS[sort] }
}

// ------------------------------------------------------- tracing a field

pub struct Traced {
    pub tiles: Vec<Vec<V2>>,
    /// The edge, with the inside on its left.
    pub edge: Vec<(V2, V2)>,
}

fn slope_of(f: &dyn Fn(V2) -> f64, p: V2) -> V2 {
    let e = 0.02;
    let g = p2(f(p2(p.x + e, p.y)) - f(p2(p.x - e, p.y)), f(p2(p.x, p.y + e)) - f(p2(p.x, p.y - e)));
    let l = root(g.x * g.x + g.y * g.y);
    if l < 1e-9 { p2(0.0, 0.0) } else { p2(g.x / l, g.y / l) }
}

/// The area where a field is above nothing, in tiles, and its edge. Corners
/// come out as corners.
pub fn trace(b: [f64; 4], step: f64, f: &dyn Fn(V2) -> f64) -> Traced {
    let nx = (ceil((b[2] - b[0]) / step) as usize).max(1);
    let ny = (ceil((b[3] - b[1]) / step) as usize).max(1);
    let (sx, sy) = ((b[2] - b[0]) / nx as f64, (b[3] - b[1]) / ny as f64);
    let at = |i: usize, j: usize| p2(b[0] + i as f64 * sx, b[1] + j as f64 * sy);
    let mut v = vec![0.0; (nx + 1) * (ny + 1)];
    for j in 0..=ny {
        for i in 0..=nx {
            let q = f(at(i, j));
            // A corner that lies on the edge itself is counted as outside.
            v[j * (nx + 1) + i] = if abs(q) < 1e-6 { -1e-6 } else { q };
        }
    }
    let mut out = Traced { tiles: Vec::new(), edge: Vec::new() };
    for j in 0..ny {
        for i in 0..nx {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let q: Vec<f64> = c.iter().map(|c| v[c.1 * (nx + 1) + c.0]).collect();
            if q.iter().all(|v| *v > 0.0) {
                out.tiles.push(c.iter().map(|c| at(c.0, c.1)).collect());
                continue;
            }
            if q.iter().all(|v| *v <= 0.0) {
                continue;
            }
            let mut ring: Vec<(V2, u8)> = Vec::new();
            for k in 0..4 {
                let (a, d) = (at(c[k].0, c[k].1), at(c[(k + 1) % 4].0, c[(k + 1) % 4].1));
                let (u, w) = (q[k], q[(k + 1) % 4]);
                if u > 0.0 {
                    ring.push((a, 0));
                }
                if (u > 0.0) != (w > 0.0) {
                    // The crossing, found again on the field itself.
                    let (mut lo, mut hi) = (0.0, 1.0);
                    let (mut flo, mut fhi) = (u, w);
                    let mut t = 0.5;
                    for _ in 0..5 {
                        t = limit(flo / (flo - fhi), 0.02, 0.98) * (hi - lo) + lo;
                        let g = f(p2(lerp(a.x, d.x, t), lerp(a.y, d.y, t)));
                        if abs(g) < 1e-5 {
                            break;
                        }
                        if (g > 0.0) == (flo > 0.0) {
                            lo = t;
                            flo = g;
                        } else {
                            hi = t;
                            fhi = g;
                        }
                    }
                    ring.push((p2(lerp(a.x, d.x, t), lerp(a.y, d.y, t)), if u > 0.0 { 1 } else { 2 }));
                }
            }
            let mut tile = Vec::new();
            for k in 0..ring.len() {
                let (p, sort) = ring[k];
                tile.push(p);
                let (n, next) = ring[(k + 1) % ring.len()];
                if sort != 1 || next != 2 {
                    continue;
                }
                let (g, h) = (slope_of(f, p), slope_of(f, n));
                let turn = g.x * h.x + g.y * h.y;
                let det = g.x * h.y - g.y * h.x;
                if turn < 0.92 && abs(det) > 0.05 {
                    // Where the two edges meet.
                    let (e, k2) = (g.x * p.x + g.y * p.y, h.x * n.x + h.y * n.y);
                    let x = p2((e * h.y - k2 * g.y) / det, (g.x * k2 - h.x * e) / det);
                    if dist2(x, p) < 1.6 * step && dist2(x, n) < 1.6 * step {
                        tile.push(x);
                        out.edge.push((p, x));
                        out.edge.push((x, n));
                        continue;
                    }
                }
                if dist2(p, n) > 1e-6 {
                    out.edge.push((p, n));
                }
            }
            if tile.len() > 2 {
                out.tiles.push(tile);
            }
        }
    }
    out
}

/// As `lay`, but a curved surface: its light turns with its slope.
fn drape(m: &mut Model, mat: Mat, tiles: &Vec<Vec<V2>>, z: &dyn Fn(V2) -> f64, up: bool) {
    let e = 0.12;
    let n = |p: V2| {
        let v = unit(p3(-(z(p2(p.x + e, p.y)) - z(p2(p.x - e, p.y))) / (2.0 * e), -(z(p2(p.x, p.y + e)) - z(p2(p.x, p.y - e))) / (2.0 * e), 1.0));
        if up { v } else { mul(v, -1.0) }
    };
    for t in tiles.iter() {
        let c = t.iter().fold(p2(0.0, 0.0), |c, p| p2(c.x + p.x / t.len() as f64, c.y + p.y / t.len() as f64));
        let mid = p3(c.x, c.y, z(c));
        let k = n(c);
        for i in 0..t.len() {
            let (a, b) = (t[i], t[(i + 1) % t.len()]);
            let (u, v) = (p3(a.x, a.y, z(a)), p3(b.x, b.y, z(b)));
            if up { m.tri_n(mat, mid, u, v, k, n(a), n(b)) } else { m.tri_n(mat, mid, v, u, k, n(b), n(a)) }
        }
    }
}

/// Lays tiles as a floor or, looked at from below, as a ceiling.
pub fn lay(m: &mut Model, mat: Mat, tiles: &Vec<Vec<V2>>, z: &dyn Fn(V2) -> f64, up: bool) {
    for t in tiles.iter() {
        let c = t.iter().fold(p2(0.0, 0.0), |c, p| p2(c.x + p.x / t.len() as f64, c.y + p.y / t.len() as f64));
        // Four corners need no middle; a corner cut in needs one.
        let ring: Vec<V3> = t.iter().map(|p| p3(p.x, p.y, z(*p))).collect();
        if ring.len() == 4 {
            if up { m.quad(mat, ring[0], ring[1], ring[2], ring[3]) } else { m.quad(mat, ring[3], ring[2], ring[1], ring[0]) }
            continue;
        }
        let mid = p3(c.x, c.y, z(c));
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if up { m.tri(mat, mid, a, b) } else { m.tri(mat, mid, b, a) }
        }
    }
}

// ------------------------------------------------------------- the looks

/// What a surface is made of and the colour it is painted in.
type Coat = (Mat, C3);

#[derive(Clone)]
struct Skin {
    floor: Coat,
    /// Up to `rail` metres, then a stripe, then the rest.
    low: Coat,
    stripe: Coat,
    wall: Coat,
    top: Coat,
    post: Coat,
    rail: f64,
    band: f64,
    /// The colour of its lamps, and how bright it is by them.
    lamp: C3,
    bright: f64,
}

const W: C3 = [1.0, 1.0, 1.0];

fn hue(h: f64, s: f64, v: f64) -> C3 {
    let f = |n: f64| {
        let k = (n + h * 6.0) % 6.0;
        v * (1.0 - s * max(0.0, min(min(k, 4.0 - k), 1.0)))
    };
    [f(5.0), f(3.0), f(1.0)]
}

/// How a place looks: one of twelve ways to dress a room, and inside each its
/// own colours and proportions every time.
fn skin(sort: usize, d: &Dials, rng: &mut Rng) -> Skin {
    let h = rng.unit();
    let loud = d.get("colour.strong", 50.0) / 100.0;
    let soft = hue(h, rng.range(0.06, 0.3) * (0.5 + loud), rng.range(0.86, 1.0));
    let deep = hue(h + rng.range(0.3, 0.7), rng.range(0.4, 0.9) * (0.5 + 0.5 * loud), rng.range(0.4, 0.95));
    let warm = [1.0, rng.range(0.83, 0.92), rng.range(0.64, 0.8)];
    let cool = [rng.range(0.8, 0.95), rng.range(0.94, 1.0), 1.0];
    let day = [1.0, 0.98, 0.93];
    let rail = rng.range(0.9, 2.2);
    let mut s = Skin { floor: (Mat::Tile, W), low: (Mat::Tile, W), stripe: (Mat::PoolTile, W), wall: (Mat::Tile, W), top: (Mat::Whitewash, W), post: (Mat::Tile, W), rail, band: 0.16, lamp: cool, bright: 0.8 };
    match sort {
        // White tile and cold light.
        0 => {}
        // Tile in a colour, floor to ceiling.
        1 => {
            s.floor = (Mat::Tile, soft);
            s.low = (Mat::Tile, deep);
            s.stripe = (Mat::Tile, W);
            s.wall = (Mat::Tile, soft);
            s.top = (Mat::Whitewash, soft);
            s.post = (Mat::Tile, deep);
            s.lamp = day;
        }
        // Wallpaper and carpet, and lamps that hum.
        2 => {
            let y = hue(rng.range(0.1, 0.17), rng.range(0.3, 0.55), rng.range(0.8, 0.95));
            s.floor = (Mat::Rug, hue(rng.range(0.08, 0.14), 0.35, 0.8));
            s.low = (Mat::Partition, y);
            s.stripe = (Mat::Partition, [y[0] * 0.7, y[1] * 0.66, y[2] * 0.6]);
            s.wall = (Mat::Partition, y);
            s.top = (Mat::Ceiling, [0.95, 0.93, 0.85]);
            s.post = (Mat::Partition, y);
            s.lamp = [1.0, 0.95, 0.78];
            s.rail = 0.12;
            s.band = 0.04;
        }
        // A hotel at night: dark wood below, plaster above.
        3 => {
            s.floor = (Mat::Rug, deep);
            s.low = (Mat::DarkTimber, W);
            s.stripe = (Mat::Oak, W);
            s.wall = (Mat::Plaster, soft);
            s.top = (Mat::Plaster, [0.95, 0.9, 0.82]);
            s.post = (Mat::DarkTimber, W);
            s.lamp = warm;
            s.bright = 0.55;
            s.rail = rng.range(0.95, 1.3);
            s.band = 0.08;
        }
        // Raw concrete.
        4 => {
            s.floor = (Mat::Concrete, W);
            s.low = (Mat::Concrete, W);
            s.stripe = (Mat::Concrete, deep);
            s.wall = (Mat::Concrete, W);
            s.top = (Mat::Concrete, [0.9, 0.9, 0.92]);
            s.post = (Mat::Concrete, W);
            s.lamp = day;
            s.band = rng.range(0.1, 0.6);
        }
        // A palace of pale stone.
        5 => {
            s.floor = (Mat::Marble, W);
            s.low = (Mat::Limestone, W);
            s.stripe = (Mat::Gold, W);
            s.wall = (Mat::Limestone, soft);
            s.top = (Mat::Plaster, W);
            s.post = (Mat::Marble, W);
            s.lamp = warm;
            s.band = 0.06;
        }
        // Brick and iron.
        6 => {
            s.floor = (Mat::FloorStone, W);
            let b = [[0.9, 1.25, 1.35], [1.25, 2.1, 2.5], [0.75, 1.3, 1.6]][rng.below(3)];
            s.low = (Mat::Brick, b);
            s.stripe = (Mat::Limestone, W);
            s.wall = (Mat::Brick, b);
            s.top = (Mat::Plaster, [0.95, 0.9, 0.84]);
            s.post = (Mat::Limestone, W);
            s.lamp = warm;
            s.bright = 0.6;
        }
        // A school that smells of floor wax.
        7 => {
            s.floor = (Mat::FloorWood, W);
            s.low = (Mat::Whitewash, deep);
            s.stripe = (Mat::Oak, W);
            s.wall = (Mat::Whitewash, soft);
            s.top = (Mat::Ceiling, W);
            s.post = (Mat::Whitewash, deep);
            s.lamp = day;
            s.rail = rng.range(1.1, 1.5);
            s.band = 0.06;
        }
        // Colours of a toy box.
        8 => {
            s.floor = (Mat::Whitewash, hue(h, 0.42, 0.95));
            s.low = (Mat::Whitewash, hue(h + 0.33, 0.55, 0.98));
            s.stripe = (Mat::Whitewash, hue(h + 0.5, 0.65, 0.95));
            s.wall = (Mat::Whitewash, hue(h + 0.12, 0.22, 1.0));
            s.top = (Mat::Whitewash, hue(h + 0.12, 0.08, 1.0));
            s.post = (Mat::Whitewash, hue(h + 0.6, 0.6, 0.95));
            s.lamp = day;
            s.bright = 0.95;
        }
        // Rock, wet and mossy.
        9 => {
            s.floor = (Mat::WetStone, [1.3, 1.3, 1.25]);
            s.low = (Mat::Moss, W);
            s.stripe = (Mat::Granite, W);
            s.wall = (Mat::Granite, W);
            s.top = (Mat::Granite, [0.8, 0.82, 0.86]);
            s.post = (Mat::Granite, W);
            s.lamp = cool;
            s.bright = 0.45;
        }
        // Black, with one colour in it.
        10 => {
            s.floor = (Mat::Mosaic, [0.3, 0.28, 0.36]);
            s.low = (Mat::Mosaic, hue(h, 0.7, 0.4));
            s.stripe = (Mat::Mosaic, hue(h, 0.8, 1.1));
            s.wall = (Mat::Mosaic, [0.24, 0.22, 0.3]);
            s.top = (Mat::DarkMetal, W);
            s.post = (Mat::Mosaic, hue(h, 0.75, 0.6));
            s.lamp = hue(h, 0.4, 1.0);
            s.bright = 0.4;
        }
        // Plaster by hand, in the colour of clay.
        _ => {
            let c = hue(rng.range(0.02, 0.1), rng.range(0.2, 0.5), rng.range(0.85, 1.0));
            s.floor = (Mat::ClayTile, [0.85, 1.2, 1.35]);
            s.low = (Mat::Plaster, c);
            s.stripe = (Mat::GlazedTile, W);
            s.wall = (Mat::Plaster, c);
            s.top = (Mat::Plaster, [0.98, 0.94, 0.88]);
            s.post = (Mat::Plaster, c);
            s.lamp = warm;
        }
    }
    let want = d.get("light.warm", 0.0) / 100.0;
    for i in 0..3 {
        s.lamp[i] = max(0.05, s.lamp[i] * (1.0 + want * [0.15, -0.05, -0.4][i]));
    }
    s
}

// ---------------------------------------------------------- the kinds

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Passage,
    Stair,
    /// A tunnel that winds down: a slide on one side, steps on the other.
    Chute,
    /// Behind a door with a green sign: a stair to the street.
    Out,
    Pools,
    Flood,
    Wood,
    Columns,
    Slides,
    Memory,
    Village,
    Bowls,
    Sunken,
    Court,
    Grotto,
    Books,
    Garden,
    /// One great stair in the middle, and a star on each side.
    Arena,
}

struct Kindred {
    way: Way,
    name: &'static str,
    /// Radius, height, and how often.
    r: (f64, f64),
    h: (f64, f64),
    like: f64,
    /// Which looks it takes and which plans.
    looks: &'static [usize],
    forms: &'static [usize],
    dial: &'static str,
}

const KINDS: &[Kindred] = &[
    Kindred { way: Way::Pools, name: "pool rooms", r: (8.0, 22.0), h: (3.6, 8.0), like: 1.5, looks: &[0, 0, 1, 1, 11, 5], forms: &[0, 1, 2, 3, 4, 7, 9, 10, 12, 13, 8], dial: "like.pools" },
    Kindred { way: Way::Flood, name: "flooded hall", r: (18.0, 38.0), h: (7.0, 18.0), like: 1.0, looks: &[0, 1, 4, 5, 9, 10], forms: &[0, 1, 2, 3, 4, 6, 8, 10, 11], dial: "like.flood" },
    Kindred { way: Way::Wood, name: "wood under lamps", r: (20.0, 42.0), h: (9.0, 18.0), like: 1.0, looks: &[0, 2, 4, 7, 1], forms: &[0, 2, 3, 4, 7, 9, 10, 12], dial: "like.wood" },
    Kindred { way: Way::Columns, name: "hall of columns", r: (12.0, 30.0), h: (5.0, 14.0), like: 1.0, looks: &[0, 1, 4, 5, 6, 10, 11], forms: &[0, 1, 2, 3, 8, 9, 12, 13], dial: "like.columns" },
    Kindred { way: Way::Slides, name: "slide hall", r: (28.0, 46.0), h: (16.0, 32.0), like: 1.6, looks: &[0, 1, 1, 4, 8, 8, 9], forms: &[0, 1, 2, 3, 4, 6, 7, 10, 12], dial: "like.slides" },
    Kindred { way: Way::Slides, name: "water park", r: (40.0, 64.0), h: (22.0, 46.0), like: 1.2, looks: &[0, 1, 1, 4, 8, 8, 9], forms: &[0, 1, 2, 3, 4, 6, 7, 9, 10, 12], dial: "like.park" },
    Kindred { way: Way::Memory, name: "room from childhood", r: (6.0, 13.0), h: (3.4, 5.6), like: 1.7, looks: &[2, 3, 7, 8, 8, 11], forms: &[0], dial: "like.memory" },
    Kindred { way: Way::Village, name: "village indoors", r: (26.0, 42.0), h: (13.0, 20.0), like: 0.7, looks: &[0, 1, 4, 7, 11], forms: &[0, 2, 3, 4, 7, 10], dial: "like.village" },
    Kindred { way: Way::Bowls, name: "skate park", r: (14.0, 28.0), h: (6.0, 12.0), like: 0.8, looks: &[4, 4, 6, 8], forms: &[0, 1, 2, 3, 4, 7, 10, 12], dial: "like.bowls" },
    Kindred { way: Way::Sunken, name: "sunken hall", r: (12.0, 26.0), h: (6.0, 15.0), like: 0.9, looks: &[0, 1, 3, 4, 5, 10, 11], forms: &[0, 2, 3, 7, 8, 9, 10], dial: "like.sunken" },
    Kindred { way: Way::Court, name: "court with galleries", r: (13.0, 28.0), h: (12.0, 32.0), like: 1.3, looks: &[1, 3, 4, 5, 6, 7, 8], forms: &[0, 1, 2, 3, 6, 7, 8, 9, 10], dial: "like.court" },
    Kindred { way: Way::Grotto, name: "grotto", r: (9.0, 24.0), h: (5.0, 12.0), like: 0.7, looks: &[9], forms: &[4, 6, 7, 10, 5], dial: "like.grotto" },
    Kindred { way: Way::Books, name: "library", r: (9.0, 24.0), h: (4.4, 10.0), like: 0.7, looks: &[3, 5, 6, 7], forms: &[0, 1, 3, 5, 6, 8, 12, 13], dial: "like.books" },
    Kindred { way: Way::Arena, name: "arena", r: (20.0, 36.0), h: (13.0, 26.0), like: 0.9, looks: &[4, 5, 6, 9, 10, 3], forms: &[0, 2, 3, 7, 8, 9, 10, 12], dial: "like.arena" },
    Kindred { way: Way::Garden, name: "winter garden", r: (10.0, 24.0), h: (6.0, 14.0), like: 0.8, looks: &[0, 1, 5, 6, 11], forms: &[0, 1, 2, 3, 6, 7, 9, 10], dial: "like.garden" },
];

struct Gate {
    at: V2,
    /// Out of the space.
    n: V2,
    w: f64,
    h: f64,
    /// 0 square, 1 round, 2 pointed, 3 clipped corners.
    arch: usize,
    /// Its sill over the floor of the space.
    z: f64,
    /// How far its half of the passage goes through the wall.
    deep: f64,
    to: usize,
    mate: usize,
    /// Leads to a stair that leads out.
    out: bool,
}

struct Lamp {
    at: V3,
    /// Watts of light in three colours, over all.
    power: f64,
    tint: C3,
    /// Shines down only, or to all sides, or the way `out` points.
    sort: u8,
    out: V2,
}

struct Cell {
    way: Way,
    name: String,
    at: V2,
    c: f64,
    s: f64,
    z: f64,
    h: f64,
    form: Form,
    b: [f64; 4],
    step: f64,
    /// The deepest point and how far inside it lies.
    mid: V2,
    deep: f64,
    skin: Skin,
    gates: Vec<Gate>,
    galleries: Vec<f64>,
    /// How far down the floor goes at most, and what makes it go there.
    down: f64,
    seed: u64,
    vault: usize,
    exits: usize,
    kind: usize,
    lamps: Vec<Lamp>,
    basin: Option<Form>,
    /// How wide the dry edge is where one pool fills the whole room.
    brim: Option<f64>,
    dark: bool,
    from: usize,
    /// Where doors must be, in a space that has them only at its ends.
    ends: Vec<(V2, V2, f64)>,
    /// The middle line of a slideway.
    path: Vec<V2>,
    /// A door to the street: where it is and which way it leads.
    street: Option<(V2, V2)>,
}

/// Half the width of the slide and of the steps in a slideway, and the kerb.
const TROUGH: f64 = 0.8;

impl Cell {
    /// How far along the line of a slideway a point lies, and how far to the
    /// left of it.
    fn along(&self, p: V2) -> (f64, f64) {
        let mut best = (1.0e9, 0.0, 0.0);
        let mut s = 0.0;
        for i in 1..self.path.len() {
            let (a, b) = (self.path[i - 1], self.path[i]);
            let l = dist2(a, b);
            let t = limit(((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (l * l), 0.0, 1.0);
            let q = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
            let d = dist2(p, q);
            if d < best.0 {
                let side = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                best = (d, s + t * l, if side > 0.0 { d } else { -d });
            }
            s += l;
        }
        (best.1, best.2)
    }
    fn long(&self) -> f64 {
        self.path.windows(2).map(|w| dist2(w[0], w[1])).sum()
    }
    /// How high a slideway is after `s` metres: level where one gets on and
    /// where one stops, and between them an even fall.
    fn fall(&self, s: f64) -> f64 {
        let l = self.long();
        -self.down * limit((s - 2.2) / (l - 7.7), 0.0, 1.0)
    }
    /// What the walls and the ceiling follow.
    fn base(&self, p: V2) -> f64 {
        match self.way {
            Way::Stair => self.floor(p),
            Way::Chute => self.fall(self.along(p).0),
            _ => 0.0,
        }
    }
    fn local(&self, p: V2) -> V2 {
        let (x, y) = (p.x - self.at.x, p.y - self.at.y);
        p2(x * self.c + y * self.s, -x * self.s + y * self.c)
    }
    fn world(&self, p: V2) -> V2 {
        p2(self.at.x + p.x * self.c - p.y * self.s, self.at.y + p.x * self.s + p.y * self.c)
    }
    fn turn(&self, d: V2) -> V2 {
        p2(d.x * self.c - d.y * self.s, d.x * self.s + d.y * self.c)
    }
    fn frame(&self) -> Frame {
        Frame { x: self.at.x, y: self.at.y, z: self.z, c: self.c, s: self.s }
    }
    fn inside(&self, p: V2) -> f64 {
        self.form.inside(p)
    }
    /// How far a point is from the ways between the doors.
    fn off_way(&self, p: V2) -> f64 {
        let mut d = 1.0e9;
        for g in self.gates.iter().filter(|g| g.z < 0.1) {
            // Bent a little, as a trodden way is.
            let a = p2(g.at.x - g.n.x * 3.0, g.at.y - g.n.y * 3.0);
            d = min(d, min(off_line(p, g.at, a), off_line(p, a, self.mid)));
        }
        d
    }
    /// Positive in a pool, by how far.
    fn pool(&self, p: V2) -> f64 {
        match self.way {
            Way::Flood => {
                let w = 1.3 + 0.5 * noise(p.x * 0.2, p.y * 0.2, self.seed);
                self.off_way(p) - w
            }
            Way::Slides | Way::Pools | Way::Garden | Way::Grotto | Way::Wood | Way::Arena => {
                if let Some(w) = self.brim {
                    return min(self.inside(p) - w, self.off_way(p) - 0.95);
                }
                let Some(b) = &self.basin else { return -1.0e3 };
                min(min(b.inside(p), self.inside(p) - 1.5), self.off_way(p) - 1.5)
            }
            _ => -1.0e3,
        }
    }
    /// The floor, before pools are dug in it.
    fn floor(&self, p: V2) -> f64 {
        match self.way {
            Way::Stair => {
                // Level at both ends; the steps lie between.
                let l = self.b[2] - 1.5;
                -self.down * limit((p.x + l) / (2.0 * l), 0.0, 1.0)
            }
            Way::Chute => self.fall(self.along(p).0),
            Way::Wood | Way::Grotto => {
                let near = smooth(limit(min(self.inside(p) / 6.0, (self.off_way(p) - 1.6) / 5.0), 0.0, 1.0));
                let k = if self.way == Way::Wood { 3.2 } else { 1.3 };
                let q = noise(p.x * 0.09, p.y * 0.09, self.seed) + 0.4 * noise(p.x * 0.23, p.y * 0.23, self.seed + 5);
                near * k * max(q + 0.35, -0.15)
            }
            Way::Bowls => {
                let Some(b) = &self.basin else { return 0.0 };
                let q = min(min(b.inside(p), self.inside(p) - 2.2), self.off_way(p) - 1.6);
                let r = self.down;
                if q <= 0.0 { 0.0 } else { -root(max(r * r - (r - min(q, r)) * (r - min(q, r)), 0.0)) }
            }
            Way::Sunken => {
                let q = self.dip(p);
                if q <= 0.0 { 0.0 } else { -min(ceil(q / 0.42), self.steps()) * 0.16 }
            }
            _ => 0.0,
        }
    }
    /// How deep a point lies in the steps of a sunken hall.
    fn dip(&self, p: V2) -> f64 {
        min(self.inside(p) - 2.4, 1.0e3)
    }
    fn steps(&self) -> f64 {
        (self.down / 0.16 + 0.5).floor()
    }
    /// The ceiling over a point.
    fn top(&self, p: V2) -> f64 {
        let h = self.h;
        if matches!(self.way, Way::Stair | Way::Chute) {
            return h + self.base(p);
        }
        let v = max(self.inside(p), 0.0);
        let t = min(v / max(self.deep, 1.0), 1.0);
        let rise = self.rise();
        h - rise + match self.vault {
            // Flat, or flat between the beams.
            0 | 1 => rise,
            // Coved: round where it meets the wall.
            2 => rise * root(max(1.0 - (1.0 - min(v / max(rise, 0.5), 1.0)) * (1.0 - min(v / max(rise, 0.5), 1.0)), 0.0)),
            // One great vault or tent over all of it.
            3 => rise * root(max(1.0 - (1.0 - t) * (1.0 - t), 0.0)),
            4 => rise * t,
            // Waves.
            5 => rise * (0.5 + 0.5 * sin(p.x * 0.35 + self.seed as f64 % 7.0) * cos(p.y * 0.28)) * min(v / 2.0, 1.0),
            // Rock.
            _ => rise * smooth(min(v / 4.0, 1.0)) * limit(0.6 + 0.6 * noise(p.x * 0.14, p.y * 0.14, self.seed + 9), 0.0, 1.0),
        }
    }
    /// The foot of the great stair of an arena, from its middle.
    fn great(&self) -> f64 {
        limit(self.deep * 0.36, 3.4, 9.5)
    }
    fn rise(&self) -> f64 {
        // Over the highest gallery one must still stand upright at the wall.
        let most = self.galleries.last().map(|g| max(self.h - g - 2.9, 0.0)).unwrap_or(1.0e3);
        min(most, match self.vault {
            0 | 1 => 0.0,
            2 => min(self.h * 0.3, 3.0),
            3 | 4 => min(self.h * 0.5, self.deep * 0.8),
            5 => min(self.h * 0.2, 1.6),
            _ => self.h * 0.5,
        })
    }
    /// Lowest and highest height it takes in the building.
    fn reach(&self) -> (f64, f64) {
        let dig = match self.way {
            Way::Flood | Way::Pools | Way::Slides | Way::Garden | Way::Grotto | Way::Wood | Way::Arena => 1.6,
            _ => 0.0,
        };
        (self.z - self.down - dig - 0.45, self.z + self.h + 0.45)
    }
    /// Where the ray out of a door crosses the wall, `u` along the wall.
    fn meets(&self, at: V2, n: V2, u: f64) -> Option<f64> {
        let o = p2(at.x - n.y * u, at.y + n.x * u);
        let f = |v: f64| self.inside(p2(o.x + n.x * v, o.y + n.y * v));
        let (mut a, mut b) = (-0.9, 0.9);
        if f(a) <= 0.0 || f(b) > 0.0 {
            return None;
        }
        for _ in 0..18 {
            let c = (a + b) / 2.0;
            if f(c) > 0.0 { a = c } else { b = c }
        }
        Some((a + b) / 2.0)
    }
    /// Whether a door of a width can be cut there: the wall is straight
    /// enough, there is floor before it, and no other door is near.
    fn takes(&self, at: V2, n: V2, w: f64, z: f64) -> bool {
        let e = w / 2.0 + 0.25;
        let (Some(a), Some(b), Some(c)) = (self.meets(at, n, -e), self.meets(at, n, e), self.meets(at, n, 0.0)) else { return false };
        if max(abs(a), max(abs(b), abs(c))) > 0.35 {
            return false;
        }
        if self.street.map(|q| dist2(q.0, at) < w / 2.0 + 2.2).unwrap_or(false) {
            return false;
        }
        let before = [-e, 0.0, e].iter().all(|u| self.inside(p2(at.x - n.y * u - n.x * 1.3, at.y + n.x * u - n.y * 1.3)) > 0.35);
        before && self.gates.iter().all(|g| dist2(g.at, at) > (g.w + w) / 2.0 + 0.9 || abs(g.z - z) > 3.6)
    }
}

/// A point on the wall of a plan and the way out of it.
fn rim(f: &Form, b: [f64; 4], rng: &mut Rng) -> Option<(V2, V2)> {
    let from = p2(rng.range(b[0], b[2]), rng.range(b[1], b[3]));
    if f.inside(from) <= 0.3 {
        return None;
    }
    let t = rng.range(0.0, TAU);
    let d = p2(cos(t), sin(t));
    let mut u = 0.0;
    while f.inside(p2(from.x + d.x * u, from.y + d.y * u)) > 0.0 {
        u += 0.4;
        if u > 200.0 {
            return None;
        }
    }
    let (mut a, mut e) = (u - 0.4, u);
    for _ in 0..16 {
        let c = (a + e) / 2.0;
        if f.inside(p2(from.x + d.x * c, from.y + d.y * c)) > 0.0 { a = c } else { e = c }
    }
    let p = p2(from.x + d.x * a, from.y + d.y * a);
    let g = slope_of(&|q| f.inside(q), p);
    if g.x == 0.0 && g.y == 0.0 { None } else { Some((p, p2(-g.x, -g.y))) }
}

fn bounds(f: &Form, r: f64) -> ([f64; 4], V2, f64) {
    let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    let mut best = (0.0, p2(0.0, 0.0));
    let n = 70;
    let far = r * 1.9;
    for i in 0..=n {
        for j in 0..=n {
            let p = p2(-far + 2.0 * far * i as f64 / n as f64, -far + 2.0 * far * j as f64 / n as f64);
            let v = f.inside(p);
            let e = 2.0 * far / n as f64;
            if v > -e {
                b = [min(b[0], p.x), min(b[1], p.y), max(b[2], p.x), max(b[3], p.y)];
            }
            if v > best.0 {
                best = (v, p);
            }
        }
    }
    // Close to the walls, not to the net that found them.
    let mut t = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    for (p, _) in trace(b, max(far / n as f64, 0.4), &|p| f.inside(p)).edge.iter() {
        t = [min(t[0], p.x), min(t[1], p.y), max(t[2], p.x), max(t[3], p.y)];
    }
    if t[0] > t[2] {
        t = b;
    }
    ([t[0] - 0.06, t[1] - 0.06, t[2] + 0.06, t[3] + 0.06], best.1, best.0)
}

// -------------------------------------------------------------- growing

fn passage(d: &Dials, rng: &mut Rng) -> (Form, f64, f64) {
    let l = d.get("way.long", rng.range(10.0, 34.0)) / 2.0;
    let w = d.get("way.wide", [1.1, 1.3, 1.6, 2.2, 3.0][rng.below(5)] * 2.0) / 2.0;
    let add = match rng.below(6) {
        0 | 1 | 2 => vec![slab(p2(0.0, 0.0), l, w, 0.0)],
        3 => vec![slab(p2(0.0, 0.0), l, w, 0.0), slab(p2(l - w, l * 0.4), w, l * 0.4 + w, 0.0)],
        // One that bends for as long as it is.
        4 => {
            let k = rng.range(0.6, 1.9);
            let r = l * 2.0 / k;
            vec![Bit::Band((0..=20).map(|i| {
                let t = k * (i as f64 / 20.0 - 0.5);
                p2(r * sin(t), r * (cos(t) - 1.0) + r * 0.1)
            }).collect(), w)]
        }
        _ => {
            let a = rng.range(0.15, 0.4) * l;
            vec![Bit::Band((0..=24).map(|i| {
                let t = i as f64 / 24.0;
                p2(-l + 2.0 * l * t, a * sin(t * TAU))
            }).collect(), w)]
        }
    };
    // A bent way ends in a straight wall, so that a door fits there too.
    let mut cut = Vec::new();
    if let Bit::Band(v, w) = &add[0] {
        let n = v.len() - 1;
        for (e, o) in [(v[0], v[1]), (v[n], v[n - 1])] {
            let q = dist2(e, o);
            let out = p2((e.x - o.x) / q, (e.y - o.y) / q);
            cut.push(slab(p2(e.x + out.x * 2.5, e.y + out.y * 2.5), 2.5, w + 0.3, angle(out.y, out.x)));
        }
    }
    (Form { add, cut, name: "way" }, l + w + 2.0, w)
}

/// A new space, not yet set anywhere. `near` is the kind it opens from.
fn space(near: Way, shrink: f64, must: Option<&str>, d: &Dials, rng: &mut Rng) -> Cell {
    let great = matches!(near, Way::Passage | Way::Stair | Way::Chute | Way::Memory);
    // After a hall a narrow way, and after a narrow way something else.
    let way_out = rng.chance(if great { 0.16 } else { 0.62 }) && must.is_none();
    let steps = rng.chance(d.get("place.down", 30.0) / 100.0);
    let mut c = Cell {
        way: Way::Passage, name: String::new(), at: p2(0.0, 0.0), c: 1.0, s: 0.0, z: 0.0, h: 3.0, form: Form { add: Vec::new(), cut: Vec::new(), name: "way" },
        b: [0.0; 4], step: 0.8, mid: p2(0.0, 0.0), deep: 1.0, skin: skin(0, d, rng), gates: Vec::new(), galleries: Vec::new(), down: 0.0,
        seed: rng.next() % 100000, vault: 0, exits: 0, kind: 0, lamps: Vec::new(), basin: None, brim: None, dark: rng.chance(d.get("light.dark", 14.0) / 100.0), from: 0, ends: Vec::new(), path: Vec::new(), street: None,
    };
    let mut r;
    if way_out && steps && rng.chance(d.get("slide.ways", 45.0) / 100.0) {
        // A slideway: never steeper than one in five, so that its steps can
        // be walked and its slide needs no braking.
        c.way = Way::Chute;
        c.down = STEP * (1 + rng.below(3)) as f64;
        let long = c.down / rng.range(0.13, 0.2) + 7.7;
        let half = 1.7 + rng.range(0.0, 0.5);
        for _ in 0..30 {
            let mut v = vec![p2(0.0, 0.0)];
            let mut t = 0.0;
            let mut k = 0.0;
            let n = ceil(long) as usize;
            for i in 0..n {
                if i % 9 == 2 {
                    k = rng.range(-1.0, 1.0) / 6.5;
                }
                if i < 2 || i + 4 > n {
                    k = 0.0;
                }
                t += k * long / n as f64;
                let o = v[i];
                v.push(p2(o.x + cos(t) * long / n as f64, o.y + sin(t) * long / n as f64));
            }
            let clear = (0..v.len()).all(|i| (i + 12..v.len()).all(|j| dist2(v[i], v[j]) > 2.0 * half + 1.4));
            if clear {
                c.path = v;
                break;
            }
        }
        if c.path.is_empty() {
            c.path = (0..=long as usize).map(|i| p2(i as f64, 0.0)).collect();
        }
        let lo = c.path.iter().fold(p2(1e9, 1e9), |a, p| p2(min(a.x, p.x), min(a.y, p.y)));
        let hi = c.path.iter().fold(p2(-1e9, -1e9), |a, p| p2(max(a.x, p.x), max(a.y, p.y)));
        for q in c.path.iter_mut() {
            *q = p2(q.x - (lo.x + hi.x) / 2.0, q.y - (lo.y + hi.y) / 2.0);
        }
        r = max(hi.x - lo.x, hi.y - lo.y) / 2.0 + half + 0.5;
        let v = c.path.clone();
        c.form = Form { add: vec![Bit::Band(v.clone(), half)], cut: Vec::new(), name: "slideway" };
        // Its ends are cut straight, for a door.
        let n = v.len() - 1;
        for (e, o, z) in [(v[0], v[1], 0.0), (v[n], v[n - 1], -c.down)] {
            let l = dist2(e, o);
            let out = p2((e.x - o.x) / l, (e.y - o.y) / l);
            c.form.cut.push(slab(p2(e.x + out.x * 2.0, e.y + out.y * 2.0), 2.0, half + 0.4, angle(out.y, out.x)));
            // The door stands on the side of the steps.
            c.ends.push((e, out, z));
        }
        c.h = rng.range(2.7, 4.6);
        c.skin = skin([0, 0, 1, 1, 4, 8, 8, 9, 10][rng.below(9)], d, rng);
        c.exits = 2;
        c.name = "slideway".to_string();
    } else if way_out && steps {
        // A stair: one or two storeys, with a landing every four metres.
        let n = 1 + rng.below(3);
        c.way = Way::Stair;
        c.down = STEP * n as f64;
        let run = n as f64 * (25.0 * 0.29 + 1.4) + 3.0;
        let w = rng.range(0.75, 2.4);
        c.form = Form { add: vec![slab(p2(0.0, 0.0), run / 2.0, w, 0.0)], cut: Vec::new(), name: "stair" };
        r = run / 2.0 + w;
        c.h = rng.range(2.9, 6.5);
        c.skin = skin([0, 1, 2, 3, 4, 5, 6, 10][rng.below(8)], d, rng);
        c.ends = vec![(p2(-run / 2.0, 0.0), p2(-1.0, 0.0), 0.0), (p2(run / 2.0, 0.0), p2(1.0, 0.0), -c.down)];
        c.exits = 2;
        c.name = "stair".to_string();
    } else if way_out {
        let (f, far, w) = passage(d, rng);
        c.form = f;
        r = far;
        c.h = max(2.6, min(rng.range(2.6, 5.4), 2.4 + w * 2.0));
        c.skin = skin([0, 1, 2, 2, 3, 3, 4, 6, 7, 8, 10][rng.below(11)], d, rng);
        c.vault = [0, 0, 1, 3, 3, 2][rng.below(6)];
        c.exits = 3 + rng.below(4);
        c.name = "hallway".to_string();
    } else {
        let mut best = (-1.0, 0);
        for (i, k) in KINDS.iter().enumerate() {
            let v = d.get(k.dial, k.like) * rng.unit();
            let v = if must == Some(k.name) { 1.0e3 } else { v };
            if (k.way != near || v > 900.0) && v > best.0 {
                best = (v, i);
            }
        }
        let k = &KINDS[best.1];
        c.way = k.way;
        c.kind = best.1;
        c.name = k.name.to_string();
        r = rng.range(k.r.0, k.r.1) * shrink * d.get("place.size", 100.0) / 100.0;
        r = max(r, k.r.0 * 0.7);
        c.h = rng.range(k.h.0, k.h.1) * d.get("place.high", 100.0) / 100.0;
        c.form = form(k.forms[rng.below(k.forms.len())], r, rng);
        if k.way == Way::Slides {
            // The turn of a flume has nine metres of radius and its landing
            // needs as much again: a plan that never opens so far is drawn
            // anew, and grown if it has to be.
            for i in 0..12 {
                if bounds(&c.form, r).2 >= 13.5 {
                    break;
                }
                r = max(r, 22.0) * if i > 5 { 1.12 } else { 1.0 };
                c.form = form(k.forms[rng.below(k.forms.len())], r, rng);
            }
        }
        if k.name == "water park" {
            // Halls that run into each other along a winding way, so that
            // what lies in the last of them cannot be seen from the first.
            let more = d.get("park.halls", [1.0, 2.0, 2.0, 3.0, 3.0, 4.0][rng.below(6)]) as usize;
            let mut t = rng.range(0.0, TAU);
            let mut at = p2(0.0, 0.0);
            let mut far = r;
            for _ in 1..more {
                let q = r * rng.range(0.5, 0.95);
                t += rng.range(-1.1, 1.1);
                let go = (r + q) * rng.range(0.62, 0.86);
                let to = p2(at.x + go * cos(t), at.y + go * sin(t));
                let f = form(k.forms[rng.below(k.forms.len())], q, rng);
                let turn = rng.range(0.0, TAU);
                c.form.add.extend(f.add.into_iter().map(|b| moved(b, to, turn)));
                c.form.add.push(Bit::Band(vec![at, to], min(q, r) * rng.range(0.5, 0.8)));
                at = to;
                far = max(far, dist2(p2(0.0, 0.0), at) + q);
            }
            r = far;
        }
        c.skin = skin(k.looks[rng.below(k.looks.len())], d, rng);
        if k.way == Way::Slides {
            // EN 12464-1:2021 recommends that a ceiling gives back 0.7 to 0.9
            // of its light, a wall 0.5 to 0.8 and a floor 0.2 to 0.6. Stone
            // and concrete are washed with lime until they do, or nearly.
            c.skin.top.1 = washed(c.skin.top, 0.7);
            c.skin.wall.1 = washed(c.skin.wall, 0.5);
            c.skin.low.1 = washed(c.skin.low, 0.3);
            c.skin.floor.1 = washed(c.skin.floor, 0.2);
            // Beams and columns are seen against the ceiling, and are washed
            // like the walls.
            c.skin.post.1 = washed(c.skin.post, 0.5);
        }
        if k.way == Way::Arena {
            c.skin.bright *= 0.7;
            c.dark = false;
        }
        c.vault = [0, 1, 1, 2, 3, 4, 5][rng.below(7)];
        c.exits = 2 + (r / 7.0) as usize + rng.below(2);
        match k.way {
            Way::Slides | Way::Court => {
                let n = ((c.h - 3.6) / STEP).floor();
                c.h = n * STEP + rng.range(3.8, 4.6);
                let some = d.get("gallery.most", 9.0);
                for i in 1..=n as usize {
                    if (i as f64) <= some && (k.way == Way::Court || i % 2 == 0 || i == n as usize || rng.chance(0.5)) {
                        c.galleries.push(i as f64 * STEP);
                    }
                }
                c.exits += c.galleries.len();
                c.vault = [0, 1, 1, 2, 4][rng.below(5)];
            }
            Way::Grotto => c.vault = 6,
            Way::Memory => {
                c.form = Form { add: vec![slab(p2(0.0, 0.0), r, r * rng.range(0.6, 0.95), 0.0)], cut: Vec::new(), name: "box" };
                c.vault = 0;
                c.exits = 1 + rng.below(2);
            }
            Way::Bowls => c.down = rng.range(1.2, 2.2),
            Way::Village => c.vault = [0, 0, 5][rng.below(3)],
            Way::Wood => c.vault = 0,
            _ => {}
        }
    }
    let (b, mid, deep) = bounds(&c.form, r);
    c.b = b;
    c.mid = if c.path.is_empty() { mid } else { c.path[c.path.len() / 2] };
    c.deep = if c.path.is_empty() { deep } else { 1.7 };
    if c.way == Way::Sunken {
        c.down = 0.16 * max(3.0, min((deep - 4.4) / 0.42, 15.0)).floor();
    }
    if (c.vault == 3 || c.vault == 4) && c.way != Way::Passage && c.galleries.is_empty() {
        // The walls keep a height that a door fits under.
        c.h = max(c.h, 3.4 + c.rise());
    }
    if c.way == Way::Passage && c.vault > 1 {
        c.h = max(c.h, 2.5 + c.rise());
    }
    let want = d.get("water.share", rng.range(25.0, 80.0)) / 100.0;
    if matches!(c.way, Way::Pools | Way::Garden | Way::Grotto | Way::Wood | Way::Bowls) && want > 0.02 {
        // Several pools of any outline, side by side or run together.
        let mut f = Form { add: Vec::new(), cut: Vec::new(), name: "pool" };
        for _ in 0..1 + rng.below(4) {
            let q = r * root(want) * rng.range(0.45, 0.85);
            let g = form([0, 1, 2, 4, 6, 7, 7, 9, 10][rng.below(9)], max(q, 2.0), rng);
            let (at, t) = (p2(rng.range(b[0], b[2]) * 0.6, rng.range(b[1], b[3]) * 0.6), rng.range(0.0, TAU));
            for bit in g.add {
                f.add.push(moved(bit, at, t));
            }
        }
        c.basin = Some(f);
    }
    if c.way == Way::Arena && deep > 9.0 && rng.chance(0.7) {
        // Water round the stair in the middle, with a bridge from each door.
        let a = c.great() + 1.1;
        let w = min(rng.range(1.6, 3.6), deep - a - 2.6);
        if w > 1.0 {
            c.basin = Some(Form { add: vec![Bit::Drop(mid, a + w, 1.0, 0.0, 0.0)], cut: vec![Bit::Drop(mid, a, 1.0, 0.0, 0.0)], name: "moat" });
        }
    }
    if c.way == Way::Pools && rng.chance(0.62) {
        c.brim = Some(rng.range(0.7, 1.9));
    }
    c.step = limit(max(b[2] - b[0], b[3] - b[1]) / 56.0, 0.55, 1.25);
    c
}

fn moved(b: Bit, at: V2, t: f64) -> Bit {
    let (c, s) = (cos(t), sin(t));
    let go = |p: V2| p2(at.x + p.x * c - p.y * s, at.y + p.x * s + p.y * c);
    match b {
        Bit::Hull(v) => Bit::Hull(v.into_iter().map(go).collect()),
        Bit::Band(v, w) => Bit::Band(v.into_iter().map(go).collect(), w),
        Bit::Drop(p, r, n, a, f) => Bit::Drop(go(p), r, n, a, f - n * t),
    }
}

/// Whether a space keeps its distance to all the others.
fn free(cells: &Vec<Cell>, c: &Cell, half: f64, low: f64) -> bool {
    let (lo, hi) = c.reach();
    if lo < low {
        return false;
    }
    let near: Vec<&Cell> = cells.iter().filter(|o| {
        let r = o.reach();
        let far = |c: &Cell| max(max(-c.b[0], c.b[2]), max(-c.b[1], c.b[3])) * 1.42;
        r.0 < hi && r.1 > lo && dist2(o.at, c.at) < far(o) + far(c)
    }).collect();
    let n = limit(max(c.b[2] - c.b[0], c.b[3] - c.b[1]) / 0.6, 12.0, 110.0) as usize;
    for i in 0..=n {
        for j in 0..=n {
            let p = p2(lerp(c.b[0], c.b[2], i as f64 / n as f64), lerp(c.b[1], c.b[3], j as f64 / n as f64));
            if c.inside(p) < -(WALL - 0.12) {
                continue;
            }
            let w = c.world(p);
            if abs(w.x) > half || abs(w.y) > half || near.iter().any(|o| o.inside(o.local(w)) > -0.02) {
                return false;
            }
        }
    }
    true
}

struct Grown {
    cells: Vec<Cell>,
    tried: usize,
    loops: usize,
    /// Spaces that nobody gets out of soon enough.
    trapped: usize,
}

fn grow(want: usize, half: f64, low: f64, d: &Dials, rng: &mut Rng) -> Grown {
    // The first hallway.
    let mut first = space(Way::Slides, 1.0, None, d, rng);
    let (l, w) = (rng.range(8.0, 13.0), rng.range(1.2, 1.8));
    first.way = Way::Passage;
    first.name = "first hallway".to_string();
    first.form = Form { add: vec![slab(p2(0.0, 0.0), l, w, 0.0)], cut: Vec::new(), name: "way" };
    first.b = [-l - 0.5, -w - 0.5, l + 0.5, w + 0.5];
    first.mid = p2(0.0, 0.0);
    first.deep = w;
    first.h = rng.range(2.7, 3.4);
    first.vault = 0;
    first.down = 0.0;
    first.galleries.clear();
    first.basin = None;
    first.dark = false;
    first.skin = skin([2, 2, 0, 3][rng.below(4)], d, rng);
    first.exits = 6;
    first.step = 0.55;
    first.ends.clear();
    first.path.clear();
    // Where one came in from the street.
    first.street = Some((p2(-l, 0.0), p2(-1.0, 0.0)));
    let t = rng.range(0.0, TAU);
    first.c = cos(t);
    first.s = sin(t);
    let mut cells = vec![first];
    let mut tried = 0;
    while cells.len() < want && tried < want * 90 {
        tried += 1;
        let i = if rng.chance(0.55) { cells.len() - 1 - rng.below(cells.len().min(7)) } else { rng.below(cells.len()) };
        if cells[i].gates.len() >= cells[i].exits {
            continue;
        }
        // Where the door is.
        let place = if cells[i].ends.is_empty() {
            rim(&cells[i].form, cells[i].b, rng).map(|p| (p.0, p.1, 0.0))
        } else {
            Some(cells[i].ends[rng.below(cells[i].ends.len())])
        };
        let Some((at, n, mut z)) = place else { continue };
        if !cells[i].galleries.is_empty() && rng.chance(0.7) {
            z = cells[i].galleries[rng.below(cells[i].galleries.len())];
        }
        let shrink = 1.0 - if cells.iter().any(|c| c.name == "water park") { 0.45 } else { 0.25 } * (tried % 5) as f64 / 5.0;
        // A few spaces in, the first park; and no more than the count of them.
        let parks = cells.iter().filter(|c| c.name == "water park").count();
        let most = d.get("park.count", 1.0 + (want / 32) as f64) as usize;
        let must = if parks == 0 && most > 0 && cells.len() >= 3 { Some("water park") } else { None };
        let mut c = space(cells[i].way, shrink, must, d, rng);
        if c.name == "water park" && parks >= most {
            continue;
        }
        let small = min(c.h, cells[i].h) - 0.35;
        let wide = matches!(c.way, Way::Memory) || matches!(cells[i].way, Way::Memory);
        let w = if wide || rng.chance(0.6) { rng.range(1.1, 1.9) } else { rng.range(1.9, 3.6) };
        let w = min(w, 2.0 * min(c.deep, cells[i].deep) - 0.7);
        if w < 1.0 || !cells[i].takes(at, n, w, z) {
            continue;
        }
        // The door of the new space that is set against it.
        let mut found = None;
        for _ in 0..12 {
            // At a stair from its top, and so down, rather than from below.
            let place = if c.ends.is_empty() { rim(&c.form, c.b, rng).map(|p| (p.0, p.1, 0.0)) } else { Some(c.ends[if rng.chance(0.85) { 0 } else { 1 }]) };
            let Some((e, o, mut sill)) = place else { continue };
            if !c.galleries.is_empty() && rng.chance(0.75) {
                sill = c.galleries[rng.below(c.galleries.len())];
            }
            if c.takes(e, o, w, sill) {
                found = Some((e, o, sill));
                break;
            }
        }
        let Some((e, o, sill)) = found else { continue };
        let p = &cells[i];
        let out = p.turn(n);
        let door = p.world(at);
        // Turned so that the two doors look at each other.
        let a = angle(-out.y, -out.x) - angle(o.y, o.x);
        c.c = cos(a);
        c.s = sin(a);
        let q = c.turn(e);
        c.at = p2(door.x + out.x * WALL - q.x, door.y + out.y * WALL - q.y);
        c.z = p.z + z - sill;
        if !free(&cells, &c, half, low) {
            continue;
        }
        let tall = min(min(small, rng.range(2.15, 4.6)), if z > 0.0 || sill > 0.0 { 3.3 } else { 9.0 });
        let arch = [0, 0, 1, 1, 2, 3][rng.below(6)];
        let h = max(tall, 2.1);
        let me = cells.len();
        let mate = cells[i].gates.len();
        c.from = i;
        c.gates.push(Gate { at: e, n: o, w, h, arch, z: sill, deep: WALL / 2.0, to: i, mate, out: false });
        cells[i].gates.push(Gate { at, n, w, h, arch, z, deep: WALL / 2.0, to: me, mate: 0, out: false });
        cells.push(c);
    }
    let loops = meet_again(&mut cells, d, rng);
    let trapped = ways_out(&mut cells, half, rng);
    Grown { cells, tried, loops, trapped }
}

/// Walking distance along the axes, as the audit measures it.
fn paces(a: V2, b: V2) -> f64 {
    abs(a.x - b.x) + abs(a.y - b.y)
}

/// Places along the walls of a space, where its floor is farthest from doors.
fn edges(c: &Cell) -> Vec<V2> {
    let mut out = Vec::new();
    let step = limit(max(c.b[2] - c.b[0], c.b[3] - c.b[1]) / 60.0, 0.5, 2.0);
    let mut y = c.b[1];
    while y <= c.b[3] {
        let mut x = c.b[0];
        while x <= c.b[2] {
            let v = c.inside(p2(x, y));
            if v > 0.0 && v < step * 1.5 {
                out.push(c.world(p2(x, y)));
            }
            x += step;
        }
        y += step;
    }
    if out.is_empty() {
        out.push(c.at);
    }
    out
}

/// How far each space is from a way out, from its worst corner, and where
/// that corner is.
fn escape(cells: &Vec<Cell>, spots: &mut Vec<Vec<V2>>) -> Vec<(f64, V2)> {
    for c in cells.iter().skip(spots.len()) {
        spots.push(edges(c));
    }
    let mut best: Vec<Vec<f64>> = cells.iter().map(|c| c.gates.iter().map(|g| if cells[g.to].way == Way::Out { 0.0 } else { 1.0e9 }).collect()).collect();
    let at: Vec<Vec<V2>> = cells.iter().map(|c| c.gates.iter().map(|g| c.world(g.at)).collect()).collect();
    for _ in 0..cells.len() {
        let mut moved = false;
        for (i, c) in cells.iter().enumerate() {
            let street = c.street.map(|q| c.world(q.0));
            for x in 0..c.gates.len() {
                let mut v = best[i][x];
                if let Some(q) = street {
                    v = min(v, paces(at[i][x], q));
                }
                for y in 0..c.gates.len() {
                    v = min(v, best[i][y] + paces(at[i][x], at[i][y]));
                }
                let g = &c.gates[x];
                let there = best[g.to][g.mate] + 2.0 * g.deep;
                v = min(v, there);
                if v < best[i][x] - 0.01 {
                    best[i][x] = v;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    cells.iter().enumerate().map(|(i, c)| {
        let mut worst = (0.0, c.at);
        for w in spots[i].iter() {
            let w = *w;
            let mut v = c.street.map(|q| paces(w, c.world(q.0))).unwrap_or(1.0e9);
            for x in 0..c.gates.len() {
                v = min(v, best[i][x] + paces(w, at[i][x]));
            }
            if v > worst.0 {
                worst = (v, w);
            }
        }
        worst
    }).collect()
}

/// Half the length and half the width of a stair to the street.
const OUT: (f64, f64) = (2.95, 1.3);

/// The storey that a space is counted on.
fn storey_of(z: f64) -> i64 {
    (z * 100.0).round() as i64
}

/// The largest space on a storey that has fewer ways out than its people need.
fn crowded(cells: &Vec<Cell>, tired: &Vec<usize>) -> Option<usize> {
    let mut size: Vec<f64> = Vec::new();
    for c in cells.iter() {
        let mut a = 0.0;
        if !matches!(c.way, Way::Passage | Way::Stair | Way::Chute | Way::Out) {
            let mut y = c.b[1];
            while y < c.b[3] {
                let mut x = c.b[0];
                while x < c.b[2] {
                    if c.inside(p2(x, y)) > 0.0 {
                        a += 1.0;
                    }
                    x += 1.0;
                }
                y += 1.0;
            }
        }
        size.push(a);
    }
    let mut best: Option<(f64, usize)> = None;
    for i in 0..cells.len() {
        let on = storey_of(cells[i].z);
        let all = (0..cells.len()).filter(|j| storey_of(cells[*j].z) == on);
        let (mut people, mut outs) = (0.0, 0);
        for j in all {
            people += ceil(size[j] / 4.65);
            outs += (cells[j].way == Way::Out || cells[j].street.is_some()) as usize;
        }
        if people > 0.0 && outs < crate::audit::exits_needed(people * 1.03) && tired.iter().filter(|t| **t == i).count() < 3 && best.map_or(true, |b| size[i] > b.0) {
            best = Some((size[i], i));
        }
    }
    best.map(|b| b.1)
}

/// Stairs to the street, set where the way out is longest, until nobody is
/// farther from one than the code allows. Each has its shaft free all the
/// way up.
/// Says how many spaces are still too far from one, or on a floor with too
/// few.
fn ways_out(cells: &mut Vec<Cell>, half: f64, rng: &mut Rng) -> usize {
    let mut tired: Vec<usize> = Vec::new();
    let mut spots: Vec<Vec<V2>> = Vec::new();
    for _ in 0..140 + 3 * cells.len() {
        let far = escape(cells, &mut spots);
        let mut worst = (0.0, 0);
        for i in 0..cells.len() {
            if far[i].0 > worst.0 && tired.iter().filter(|t| **t == i).count() < 3 && cells[i].way != Way::Out {
                worst = (far[i].0, i);
            }
        }
        // 76.2 m, less the thickness of a few walls. When nobody is too far
        // away there may still be too few ways out for all who are on a floor.
        let short = if worst.0 < 71.5 { crowded(cells, &tired) } else { None };
        if worst.0 < 71.5 && short.is_none() {
            break;
        }
        let i = short.unwrap_or(worst.1);
        let corner = if short.is_some() { cells[i].world(cells[i].mid) } else { far[i].1 };
        let mut can: Vec<(f64, V2, V2, f64)> = Vec::new();
        if cells[i].ends.is_empty() {
            for _ in 0..260 {
                let Some((at, n)) = rim(&cells[i].form, cells[i].b, rng) else { continue };
                let z = if short.is_some() || cells[i].galleries.is_empty() || rng.chance(0.5) { 0.0 } else { cells[i].galleries[rng.below(cells[i].galleries.len())] };
                if cells[i].takes(at, n, 1.1, z) {
                    can.push((paces(cells[i].world(at), corner), at, n, z));
                }
            }
        }
        can.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut done = false;
        for (_, at, n, z) in can {
            let mut c = space(Way::Slides, 0.5, None, &Dials::read(crate::dials::WITHIN, ""), rng);
            c.way = Way::Out;
            c.name = "exit stair".to_string();
            c.form = Form { add: vec![slab(p2(0.0, 0.0), OUT.0, OUT.1, 0.0)], cut: Vec::new(), name: "stair" };
            c.b = [-OUT.0 - 0.05, -OUT.1 - 0.05, OUT.0 + 0.05, OUT.1 + 0.05];
            c.mid = p2(0.0, 0.0);
            c.deep = OUT.1;
            c.galleries.clear();
            c.gates.clear();
            c.ends = vec![(p2(-OUT.0, 0.0), p2(-1.0, 0.0), 0.0)];
            c.path.clear();
            c.basin = None;
            c.brim = None;
            c.vault = 0;
            c.exits = 1;
            c.dark = false;
            c.step = 0.55;
            c.skin = Skin { floor: (Mat::Concrete, W), low: (Mat::Whitewash, [0.5, 0.62, 0.56]), stripe: (Mat::Concrete, W), wall: (Mat::Whitewash, W), top: (Mat::Concrete, W), post: (Mat::Concrete, W), rail: 1.3, band: 0.05, lamp: [0.95, 1.0, 0.96], bright: 0.75 };
            let p = &cells[i];
            c.z = p.z + z;
            // From here to the street, which lies at the height of the first
            // hallway, and a storey over it to stand in.
            c.down = max(c.z, 0.0);
            c.h = max(-c.z, 0.0) + 2.9;
            let out = p.turn(n);
            let door = p.world(at);
            let a = angle(-out.y, -out.x) - PI;
            c.c = cos(a);
            c.s = sin(a);
            let q = c.turn(p2(-OUT.0, 0.0));
            c.at = p2(door.x + out.x * WALL - q.x, door.y + out.y * WALL - q.y);
            if !free(cells, &c, half + 20.0, -1.0e3) {
                continue;
            }
            let (me, mate) = (cells.len(), cells[i].gates.len());
            c.from = i;
            c.gates.push(Gate { at: p2(-OUT.0, 0.0), n: p2(-1.0, 0.0), w: 1.1, h: 2.15, arch: 0, z: 0.0, deep: WALL / 2.0, to: i, mate, out: false });
            cells[i].gates.push(Gate { at, n, w: 1.1, h: 2.15, arch: 0, z, deep: WALL / 2.0, to: me, mate: 0, out: true });
            cells.push(c);
            done = true;
            break;
        }
        if !done {
            tired.push(i);
        }
    }
    let far = escape(cells, &mut spots).iter().zip(cells.iter()).filter(|(f, c)| f.0 > 74.0 && c.way != Way::Out).count();
    far + crowded(cells, &Vec::new()).is_some() as usize
}

/// Doors between spaces that came to lie beside each other.
fn meet_again(cells: &mut Vec<Cell>, d: &Dials, rng: &mut Rng) -> usize {
    let most = d.get("place.loops", 60.0) / 100.0 * cells.len() as f64;
    let far = 6.0;
    let mut n = 0;
    for _ in 0..cells.len() * 260 {
        if n as f64 >= most {
            break;
        }
        let i = rng.below(cells.len());
        if !cells[i].ends.is_empty() || cells[i].gates.len() > cells[i].exits + 2 {
            continue;
        }
        let Some((at, o)) = rim(&cells[i].form, cells[i].b, rng) else { continue };
        let z = if cells[i].galleries.is_empty() || rng.chance(0.4) { 0.0 } else { cells[i].galleries[rng.below(cells[i].galleries.len())] };
        let w = rng.range(1.1, 1.9);
        if !cells[i].takes(at, o, w, z) {
            continue;
        }
        let (door, out, level) = (cells[i].world(at), cells[i].turn(o), cells[i].z + z);
        // Straight on until another space is met.
        let mut u = 0.2;
        let mut hit = None;
        'way: while u < far {
            for side in [-w / 2.0 - 0.35, 0.0, w / 2.0 + 0.35] {
                let p = p2(door.x + out.x * u - out.y * side, door.y + out.y * u + out.x * side);
                for (k, c) in cells.iter().enumerate() {
                    let (lo, hi) = c.reach();
                    if k != i && lo < level + 3.0 && hi > level - 0.4 && c.inside(c.local(p)) > -0.05 {
                        hit = Some(k);
                        break 'way;
                    }
                    if k == i && u > 0.6 && c.inside(c.local(p)) > -0.05 {
                        break 'way;
                    }
                }
            }
            u += 0.12;
        }
        let Some(k) = hit else { continue };
        let c = &cells[k];
        let sill = level - c.z;
        let level_there = abs(sill) < 0.01 || c.galleries.iter().any(|g| abs(g - sill) < 0.01);
        if !c.ends.is_empty() || !level_there || cells[i].gates.iter().any(|g| g.to == k) {
            continue;
        }
        // The wall over there, met squarely.
        let inn = p2(-(out.x * c.c + out.y * c.s), -(-out.x * c.s + out.y * c.c));
        let mut v = max(u - 0.8, 0.0);
        while v < u + 1.6 && c.inside(c.local(p2(door.x + out.x * v, door.y + out.y * v))) <= 0.0 {
            v += 0.02;
        }
        let e = c.local(p2(door.x + out.x * v, door.y + out.y * v));
        let g = slope_of(&|q| c.inside(q), e);
        if v > far + 0.6 || g.x * -inn.x + g.y * -inn.y < 0.94 || !c.takes(e, inn, w, sill) {
            continue;
        }
        let h = max(2.1, min(min(cells[i].h - z, c.h - sill) - 0.35, rng.range(2.15, 3.2)));
        let arch = [0, 1, 2, 3][rng.below(4)];
        let (a, b) = (cells[i].gates.len(), cells[k].gates.len());
        cells[i].gates.push(Gate { at, n: o, w, h, arch, z, deep: v / 2.0, to: k, mate: b, out: false });
        cells[k].gates.push(Gate { at: e, n: inn, w, h, arch, z: sill, deep: v / 2.0, to: i, mate: a, out: false });
        n += 1;
    }
    n
}

// ------------------------------------------------------------ building

/// Where each part begins, whose light falls on it, and its paint.
struct Paints {
    list: Vec<(usize, usize, C3)>,
}

impl Paints {
    fn el(&mut self, m: &mut Model, kind: Kind, name: &str, cell: usize, paint: C3) {
        m.el(kind, name);
        self.list.push((m.elems.len() - 1, cell, paint));
    }
    /// All that follows is drawn in its own colours.
    fn plain(&mut self, m: &Model, cell: usize) {
        self.list.push((m.elems.len(), cell, W));
    }
}

/// The height of the opening of a door, `u` from its middle.
fn crown(g: &Gate, u: f64) -> f64 {
    let r = g.w / 2.0;
    let u = min(abs(u), r);
    match g.arch {
        1 => {
            let k = min(r, g.h - 1.9);
            g.h - k + k * root(max(1.0 - u * u / (r * r), 0.0))
        }
        2 => {
            let k = min(r * 1.5, g.h - 1.9);
            g.h - k * smooth(u / r) * 0.5 - k * 0.5 * u / r
        }
        3 => {
            let k = min(r * 0.45, g.h - 1.95);
            g.h - max(0.0, u - (r - k))
        }
        _ => g.h,
    }
}

fn wall_piece(m: &mut Model, paint: &mut Paints, me: usize, c: &Cell, strips: &Vec<(V2, V2, f64, f64)>) {
    // Three passes, one for each coat, so that each part is of one colour.
    let s = &c.skin;
    let coats = [(s.low, -1.0e3, s.rail), (s.stripe, s.rail, s.rail + s.band), (s.wall, s.rail + s.band, 1.0e3)];
    let rock = c.way == Way::Grotto;
    let row = limit(c.h / 9.0, 1.1, 2.6);
    for (coat, z0, z1) in coats {
        paint.el(m, Kind::Wall, "wall", me, coat.1);
        for (a, b, lo, hi) in strips.iter() {
            // The courses follow the floor on a stair.
            let (fa, fb) = (c.base(*a), c.base(*b));
            let (ta, tb) = if *hi > 0.9e3 { (c.top(*a), c.top(*b)) } else { (*hi, *hi) };
            let (la, lb) = (max(*lo, z0 + fa), max(*lo, z0 + fb));
            let (ha, hb) = (min(ta, z1 + fa), min(tb, z1 + fb));
            let tall = max(ha - la, hb - lb);
            if tall < 0.004 {
                continue;
            }
            let n = ceil(tall / row).max(1.0) as usize;
            for i in 0..n {
                let (t, u) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
                let at = |p: &V2, z: f64| {
                    if rock && z > 0.3 {
                        // Rock leans and bulges.
                        let k = 0.35 * noise(p.x * 0.5 + z * 0.4, p.y * 0.5 - z * 0.3, c.seed);
                        let g = slope_of(&|q| c.inside(q), *p);
                        return p3(p.x + g.x * k * min(z - 0.3, 1.0), p.y + g.y * k * min(z - 0.3, 1.0), z);
                    }
                    p3(p.x, p.y, z)
                };
                m.quad(coat.0, at(a, lerp(la, max(ha, la), t)), at(b, lerp(lb, max(hb, lb), t)), at(b, lerp(lb, max(hb, lb), u)), at(a, lerp(la, max(ha, la), u)));
            }
        }
    }
}

/// A rail along an edge: a guard of 1.1 m with glass or bars in it.
fn rail(m: &mut Model, a: V2, b: V2, z: f64, sort: usize, mat: Mat) {
    let l = along(a, b);
    if l.l < 0.02 {
        return;
    }
    m.block(mat, &l, 0.0, l.l, -0.03, 0.03, z + 1.04, z + 1.1);
    match sort {
        0 => m.block(Mat::Glass, &l, 0.0, l.l, -0.008, 0.008, z + 0.06, z + 1.02),
        1 => m.block(Mat::Whitewash, &l, 0.0, l.l, -0.06, 0.06, z, z + 1.04),
        _ => {
            let n = ceil(l.l / 0.11) as usize;
            for i in 0..n {
                let u = l.l * i as f64 / n as f64;
                m.block(mat, &l, u, min(u + 0.018, l.l), -0.009, 0.009, z + 0.05, z + 1.04);
            }
        }
    }
}

/// One flight along the edge of a gallery, from `z1` down to `z0`.
struct Flight {
    a: V2,
    t: V2,
    z0: f64,
    z1: f64,
    w: f64,
    long: f64,
}

fn flight(m: &mut Model, f: &Flight, mat: Mat, trim: Mat) {
    let l = Line { o: f.a, dx: f.t.x, dy: f.t.y, l: f.long };
    let n = ((f.z1 - f.z0) / 0.16 + 0.5) as usize;
    let rise = (f.z1 - f.z0) / n as f64;
    m.el(Kind::Stair, "gallery stair");
    m.check("stair.riser", rise, 0.178, true);
    m.check("stair.tread", 0.29, 0.279, false);
    let half = n / 2;
    let top = 1.3;
    m.block(mat, &l, 0.0, top, 0.0, f.w, f.z1 - 0.24, f.z1);
    let mut bars: Vec<(V3, V3, f64)> = Vec::new();
    let mut u = top;
    let mut z = f.z1;
    for i in 1..n {
        z -= rise;
        let go = if i == half { 1.2 } else { 0.29 };
        m.block(mat, &l, u, u + go, 0.0, f.w, max(z - 0.3, f.z0), z);
        for v in [0.025, f.w - 0.025] {
            if i % 3 == 0 || i == half {
                bars.push((l.at(u + 0.12, v, z), l.at(u + 0.12, v, z + 0.95), 0.045));
            }
            bars.push((l.at(u, v, z + 0.95), l.at(u + go, v, z + 0.95 - if i == half { 0.0 } else { rise }), 0.05));
        }
        u += go;
    }
    m.el(Kind::Railing, "stair rail");
    for (a, b, t) in bars {
        m.bar(trim, a, b, t, t);
    }
    // The end of the landing has a guard.
    rail(m, l.flat(0.0, 0.0), l.flat(0.0, f.w), f.z1, 2, trim);
    rail(m, l.flat(0.0, f.w), l.flat(top, f.w), f.z1, 2, trim);
}

/// Lamps in a pattern over the ceiling.
fn hang(m: &mut Model, paint: &mut Paints, me: usize, c: &mut Cell, d: &Dials, rng: &mut Rng) {
    let s = c.skin.clone();
    if c.way == Way::Out {
        // One on the wall at every landing.
        paint.el(m, Kind::Ornament, "lamp", me, s.lamp);
        let n = ((c.h + c.down - 2.9) / 2.0 + 0.5) as usize;
        for i in 0..=n {
            let x = if i % 2 == 0 { -1.0 } else { 1.0 };
            let z = i as f64 * 2.0 - c.down + 1.9;
            m.cube(Mat::Lamp, x * 2.2 - 0.35, OUT.1 - 0.07, z, x * 2.2 + 0.35, OUT.1, z + 0.12);
            c.lamps.push(Lamp { at: p3(x * 2.2, OUT.1 - 0.3, z), power: 0.4, tint: s.lamp, sort: 1, out: p2(0.0, -1.0) });
        }
        return;
    }
    let big = c.deep > 7.0;
    let gap = d.get("light.apart", if big { rng.range(3.0, 5.2) } else { rng.range(1.9, 3.4) });
    let missing = d.get("light.missing", [0.0, 0.0, 0.1, 0.35][rng.below(4)] * 100.0) / 100.0;
    let sort = match c.way {
        // Only the bowls, the stars and a few lamps along the wall.
        Way::Arena => 4,
        Way::Grotto => 3,
        Way::Wood | Way::Village => 0,
        Way::Passage | Way::Stair | Way::Chute => [0, 1, 1, 2, 4][rng.below(5)],
        _ => [0, 0, 1, 1, 2, 3][rng.below(6)],
    };
    let (a, b) = match sort {
        0 => (0.6, 0.6),
        1 => (min(gap * 0.4, 1.5), 0.13),
        _ => (0.2, 0.2),
    };
    let (a, b) = if big && sort == 0 { (a * 1.7, b * 1.7) } else { (a, b) };
    let mut lamps: Vec<Lamp> = Vec::new();
    paint.el(m, Kind::Ornament, "lamp", me, s.lamp);
    let n = ceil((c.b[2] - c.b[0]) / gap) as i32 + 1;
    let k = ceil((c.b[3] - c.b[1]) / gap) as i32 + 1;
    let narrow = c.deep < 2.2;
    for i in -n / 2..=n / 2 {
        for j in -k / 2..=k / 2 {
            let stagger = if sort == 3 { rng.range(-0.4, 0.4) } else { 0.0 };
            let mut p = p2((c.b[0] + c.b[2]) / 2.0 + (i as f64 + stagger) * gap, (c.b[1] + c.b[3]) / 2.0 + (j as f64 + stagger) * gap);
            if narrow {
                // In a narrow way they follow its middle.
                for _ in 0..4 {
                    let g = slope_of(&|q| c.inside(q), p);
                    let v = c.inside(p);
                    p = p2(p.x + g.x * (c.deep - v) * 0.6, p.y + g.y * (c.deep - v) * 0.6);
                }
                if lamps.iter().any(|l| dist2(p2(l.at.x, l.at.y), p) < gap * 0.8) {
                    continue;
                }
            }
            if c.way == Way::Arena || c.inside(p) < max(a, b) + 0.25 || rng.chance(missing) {
                continue;
            }
            let z = c.top(p);
            let mut o = Lamp { at: p3(p.x, p.y, z - 0.1), power: a * b * 4.0, tint: s.lamp, sort: 0, out: p2(0.0, 0.0) };
            // EN 12464-1 asks for light on the ceiling too. In a hall of
            // slides flat lamps hang on wires and shine up as well as down.
            let hang = 1.1;
            if c.way == Way::Slides && sort < 3 && z - hang > max(c.floor(p), 0.0) + 4.5 {
                let y = z - hang;
                let (a, b) = if sort == 2 { (0.22, 0.22) } else { (a, b) };
                for u in [-0.8, 0.8] {
                    m.bar(Mat::DarkMetal, p3(p.x + u * a, p.y, y + 0.05), p3(p.x + u * a, p.y, c.top(p2(p.x + u * a, p.y))), 0.012, 0.012);
                }
                if sort == 2 {
                    m.lathe(Mat::Lamp, p.x, p.y, &[(0.0, y - 0.05), (0.2, y - 0.04), (0.22, y), (0.2, y + 0.04), (0.0, y + 0.05)], 14, 0.0, TAU, 1);
                } else {
                    m.cube(Mat::Lamp, p.x - a, p.y - b, y - 0.04, p.x + a, p.y + b, y + 0.05);
                }
                o.at.z = y;
                o.sort = 1;
                lamps.push(o);
                continue;
            }
            match sort {
                0 | 1 => {
                    let e = |x: f64, y: f64| {
                        let q = p2(p.x + x * a, p.y + y * b);
                        p3(q.x, q.y, c.top(q) - 0.035)
                    };
                    m.quad(Mat::Lamp, e(-1.0, 1.0), e(1.0, 1.0), e(1.0, -1.0), e(-1.0, -1.0));
                }
                2 => m.lathe(Mat::Lamp, p.x, p.y, &[(0.0, z - 0.09), (0.2, z - 0.07), (0.22, z)], 14, 0.0, TAU, 1),
                _ => {
                    // Globes on wires, at any height above the heads.
                    let low = max(c.floor(p), 0.0) + 2.5;
                    if low + 0.5 > z {
                        continue;
                    }
                    let q = if c.galleries.is_empty() { rng.range(low, max(low + 0.1, z - 0.5)) } else { z - 0.8 };
                    let r = if big { rng.range(0.16, 0.42) } else { rng.range(0.09, 0.18) };
                    m.bar(Mat::DarkMetal, p3(p.x, p.y, q + r), p3(p.x, p.y, z), 0.015, 0.015);
                    m.lathe(Mat::Lamp, p.x, p.y, &[(0.0, q - r), (r * 0.7, q - r * 0.7), (r, q), (r * 0.7, q + r * 0.7), (0.0, q + r)], 12, 0.0, TAU, 1);
                    o.at.z = q;
                    o.sort = 1;
                    o.power = r * r * 6.0;
                }
            }
            lamps.push(o);
        }
    }
    // Under every gallery its own row.
    if !c.galleries.is_empty() {
        let line = trace(c.b, 1.2, &|p| c.inside(p) - RING * 0.5);
        let gap = rng.range(3.4, 5.5);
        let mut at: Vec<V2> = Vec::new();
        for (p, q) in line.edge.iter() {
            let e = mid_of(*p, *q);
            if abs(c.inside(e) - RING * 0.5) < 0.2 && !at.iter().any(|o| dist2(*o, e) < gap) {
                at.push(e);
            }
        }
        for g in c.galleries.iter() {
            for e in at.iter() {
                let z = g - 0.33;
                m.lathe(Mat::Lamp, e.x, e.y, &[(0.0, z - 0.06), (0.17, z - 0.05), (0.19, z)], 12, 0.0, TAU, 1);
                lamps.push(Lamp { at: p3(e.x, e.y, z - 0.08), power: 0.3, tint: s.lamp, sort: 0, out: p2(0.0, 0.0) });
            }
        }
    }
    // Light from the walls, where the ceiling is far away or there is none.
    if lamps.len() < 2 || (c.h > 9.0 && rng.chance(0.4)) || sort == 4 {
        let around = trace(c.b, 1.4, &|p| c.inside(p) - 0.12);
        let mut last: Vec<V2> = Vec::new();
        for (p, q) in around.edge.iter() {
            let e = mid_of(*p, *q);
            if last.iter().any(|o| dist2(*o, e) < 4.2) || c.gates.iter().any(|g| dist2(g.at, e) < g.w * 0.5 + 0.7) {
                continue;
            }
            last.push(e);
            let z = c.floor(e) + 2.1;
            let g = slope_of(&|q| c.inside(q), e);
            m.lathe(Mat::Lamp, e.x, e.y, &[(0.0, z - 0.17), (0.08, z - 0.12), (0.1, z), (0.08, z + 0.12), (0.0, z + 0.17)], 10, 0.0, TAU, 1);
            lamps.push(Lamp { at: p3(e.x + g.x * 0.25, e.y + g.y * 0.25, z), power: 0.35, tint: s.lamp, sort: 1, out: g });
        }
    }
    c.lamps.extend(lamps);
}

fn mid_of(a: V2, b: V2) -> V2 {
    p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
}

/// What a wall has on it: a wall longer than a few metres is never left bare.
fn relief(m: &mut Model, paint: &mut Paints, me: usize, c: &Cell, wet: bool, rng: &mut Rng) {
    if matches!(c.way, Way::Grotto | Way::Stair | Way::Chute | Way::Out | Way::Memory) || c.h < 2.9 {
        return;
    }
    let sort = match c.way {
        Way::Passage => [0, 1, 4, 4][rng.below(4)],
        Way::Court | Way::Slides => [1, 2, 2, 3, 3][rng.below(5)],
        Way::Village => 2,
        _ => [0, 1, 1, 2, 3, 3, 4][rng.below(7)],
    };
    if sort == 0 {
        return;
    }
    let gap = rng.range(2.6, 5.2);
    let wide = match sort {
        1 => rng.range(0.35, 0.8),
        4 => gap * 0.8,
        _ => gap * rng.range(0.4, 0.68),
    };
    let around = trace(c.b, 0.5, &|p| c.inside(p));
    let mut at: Vec<(V2, V2)> = Vec::new();
    for (p, q) in around.edge.iter() {
        let e = mid_of(*p, *q);
        if at.iter().any(|o| dist2(o.0, e) < gap) {
            continue;
        }
        let g = slope_of(&|q| c.inside(q), e);
        let n = p2(-g.x, -g.y);
        let flat = [-0.55, -0.3, 0.0, 0.3, 0.55].iter().all(|u| c.meets(e, n, u * wide).map(|v| abs(v) < 0.05).unwrap_or(false));
        if flat {
            at.push((e, n));
        }
    }
    // One row on every floor there is; without galleries one, or rows.
    let base = if wet { 0.0 } else { 0.0 };
    let top = c.h - c.rise();
    let mut rows: Vec<(f64, f64)> = Vec::new();
    if c.galleries.is_empty() {
        let n = if top > 7.5 && sort != 1 { (top / rng.range(3.6, 5.0)).floor().max(1.0) } else { 1.0 };
        for i in 0..n as usize {
            rows.push((base + top * i as f64 / n, base + top * (i as f64 + 1.0) / n));
        }
    } else {
        let mut z = 0.0;
        for g in c.galleries.iter() {
            rows.push((z, g - 0.34));
            z = *g;
        }
        rows.push((z, top));
    }
    let arch = [0, 1, 1, 2, 3][rng.below(5)];
    let glow = [[1.0, 0.8, 0.5], [0.75, 0.92, 1.0], [1.0, 0.94, 0.8], [1.0, 0.62, 0.6]][rng.below(4)];
    let some = rng.range(0.45, 1.0);
    let (post, trim) = (c.skin.post, c.skin.stripe);
    let trim = if trim.0 == Mat::PoolTile { c.skin.post } else { trim };
    for (z0, z1) in rows {
        for (e, n) in at.iter() {
            if c.gates.iter().any(|g| dist2(g.at, *e) < (g.w + wide) / 2.0 + 0.3 && g.z < z1 && g.z + g.h + 0.2 > z0) {
                continue;
            }
            // `u` along the wall, `v` into the room.
            let l = Line { o: *e, dx: -n.y, dy: n.x, l: wide };
            let tall = z1 - z0;
            let h = wide / 2.0;
            match sort {
                1 => {
                    paint.el(m, Kind::Ornament, "pilaster", me, post.1);
                    let d = wide * 0.35;
                    let (a, b) = (min(d, 0.0), max(d, 0.0));
                    // `block` counts to the right, which here is outward.
                    m.block(post.0, &l, -h, h, -b, -a, z0, z1);
                    m.block(post.0, &l, -h - 0.08, h + 0.08, -b - 0.08, 0.0, z0, z0 + 0.3);
                    m.block(post.0, &l, -h - 0.08, h + 0.08, -b - 0.08, 0.0, z1 - 0.28, z1);
                }
                4 => {
                    // Panels in frames.
                    paint.el(m, Kind::Ornament, "panel", me, trim.1);
                    let (lo, hi) = (z0 + c.skin.rail + c.skin.band + 0.25, z1 - 0.35);
                    if hi - lo > 0.6 {
                        for (a, b, p, q) in [(-h, h, lo, lo + 0.06), (-h, h, hi - 0.06, hi), (-h, -h + 0.06, lo, hi), (h - 0.06, h, lo, hi)] {
                            m.block(trim.0, &l, a, b, -0.035, 0.0, p, q);
                        }
                    }
                }
                _ => {
                    // A window onto a lit place behind, or an arch in the wall.
                    let sill = if sort == 2 { min(0.9, tall * 0.25) } else { 0.0 };
                    let g = Gate { at: *e, n: *n, w: wide, h: min(tall - sill - 0.35, max(wide * 1.9, 2.05)), arch, z: z0 + sill, deep: 0.0, to: 0, mate: 0, out: false };
                    if g.h < 1.2 || (arch > 0 && g.h < 2.0) {
                        continue;
                    }
                    let lit = sort == 2 && rng.chance(some);
                    let tone = if lit { glow } else if sort == 2 { [0.12, 0.15, 0.19] } else { [c.skin.low.1[0] * 0.8, c.skin.low.1[1] * 0.8, c.skin.low.1[2] * 0.8] };
                    paint.el(m, Kind::Window, if lit { "lit window" } else { "blind arch" }, me, tone);
                    let pane = if sort == 2 { Mat::Whitewash } else { c.skin.low.0 };
                    let us: Vec<f64> = (0..=10).map(|i| wide * (i as f64 / 10.0 - 0.5)).collect();
                    for i in 0..10 {
                        let (a, b) = (us[i], us[i + 1]);
                        m.quad(pane, l.at(b, -0.012, g.z), l.at(a, -0.012, g.z), l.at(a, -0.012, g.z + crown(&g, a)), l.at(b, -0.012, g.z + crown(&g, b)));
                    }
                    paint.el(m, Kind::Ornament, "frame", me, trim.1);
                    let mut rim: Vec<V3> = vec![l.at(us[0], -0.04, g.z)];
                    rim.extend(us.iter().map(|u| l.at(*u, -0.04, g.z + crown(&g, *u))));
                    rim.push(l.at(us[10], -0.04, g.z));
                    if sill > 0.0 {
                        rim.push(rim[0]);
                    }
                    for i in 1..rim.len() {
                        m.bar(trim.0, rim[i - 1], rim[i], 0.12, 0.1);
                    }
                    if sort == 2 {
                        m.bar(trim.0, l.at(0.0, -0.03, g.z), l.at(0.0, -0.03, g.z + crown(&g, 0.0)), 0.05, 0.05);
                        for k in 1..3 {
                            let z = g.z + (g.h - if arch > 0 { min(wide * 0.5, 0.8) } else { 0.0 }) * k as f64 / 3.0;
                            m.bar(trim.0, l.at(-h, -0.03, z), l.at(h, -0.03, z), 0.05, 0.05);
                        }
                    }
                }
            }
        }
    }
}

/// Columns on a net, of the shape that this space has drew.
fn columns(m: &mut Model, paint: &mut Paints, me: usize, c: &Cell, gap: f64, r: f64, taken: &mut Vec<(V2, f64)>, rng: &mut Rng) -> usize {
    let sort = rng.below(5);
    let turn = if rng.chance(0.6) { 0.0 } else { rng.range(0.0, 1.5) };
    let n = ceil(max(c.b[2] - c.b[0], c.b[3] - c.b[1]) / gap) as i32;
    let mut count = 0;
    let mid = c.mid;
    let mat = c.skin.post.0;
    for i in -n..=n {
        for j in -n..=n {
            let p = p2(mid.x + (i as f64 + 0.5) * gap * cos(turn) - (j as f64 + 0.5) * gap * sin(turn), mid.y + (i as f64 + 0.5) * gap * sin(turn) + (j as f64 + 0.5) * gap * cos(turn));
            let edge = if c.galleries.is_empty() { r + 0.9 } else { RING + r + 0.6 };
            if c.inside(p) < edge || c.gates.iter().any(|g| dist2(g.at, p) < g.w / 2.0 + r + 1.6) || c.off_way(p) < r + 0.9 || abs(c.pool(p)) < r + 0.15 {
                continue;
            }
            paint.el(m, Kind::Column, "column", me, c.skin.post.1);
            let base = if c.pool(p) > 0.0 { -1.3 } else { c.floor(p) - 0.05 };
            let z = c.top(p) + 0.02;
            match sort {
                0 => m.cube(mat, p.x - r, p.y - r, base, p.x + r, p.y + r, z),
                1 => {
                    let e = min(r * 3.2, gap * 0.45);
                    m.lathe(mat, p.x, p.y, &[(r, base), (r, max(z - e, base + 2.0)), (r * 1.25, z - e * 0.5), (r * 1.9, z - e * 0.18), (e + r * 0.4, z)], 20, 0.0, TAU, 1);
                }
                2 => {
                    m.lathe(mat, p.x, p.y, &[(r * 1.5, base), (r * 1.5, base + 0.25), (r * 1.15, base + 0.45), (r, base + 0.6), (r * 0.86, z - 0.6), (r * 1.1, z - 0.45), (r * 1.6, z - 0.2), (r * 1.6, z)], 18, 0.0, TAU, 1);
                }
                3 => {
                    // Twisted, as if wrung out.
                    let rows = ceil((z - base) / 0.5) as usize;
                    let g: Vec<Vec<V3>> = (0..=rows).map(|k| {
                        let h = lerp(base, z, k as f64 / rows as f64);
                        (0..12).map(|q| {
                            let t = q as f64 / 12.0 * TAU;
                            let w = r * (1.0 + 0.22 * cos(4.0 * t + h * 1.1));
                            p3(p.x + w * cos(t), p.y + w * sin(t), h)
                        }).collect()
                    }).collect();
                    m.grid(mat, &g, true, 1);
                }
                _ => m.lathe(mat, p.x, p.y, &[(r, base), (r, z)], 20, 0.0, TAU, 1),
            }
            taken.push((p, r + 0.3));
            count += 1;
        }
    }
    count
}

/// Gates along the ways between the doors: one after the other, as in a
/// dream where each is the same.
fn portals(m: &mut Model, paint: &mut Paints, me: usize, c: &Cell, rng: &mut Rng) {
    let sort = rng.below(4);
    let h = rng.range(3.0, min(5.5, c.h - 0.8));
    let w = rng.range(1.5, 1.9);
    let gap = rng.range(3.2, 6.0);
    let coat = if rng.chance(0.5) { (Mat::Whitewash, hue(rng.unit(), 0.7, 0.6)) } else { c.skin.post };
    paint.el(m, Kind::Ornament, "gate over the way", me, coat.1);
    for g in c.gates.iter().filter(|g| g.z < 0.1) {
        let l = along(p2(g.at.x - g.n.x * 3.0, g.at.y - g.n.y * 3.0), c.mid);
        let mut u = 0.4;
        while u < l.l - 1.5 {
            let feet = [l.flat(u, -w), l.flat(u, w)];
            if feet.iter().all(|p| c.inside(*p) > 0.6 && c.top(*p) > h + 0.4) {
                for v in [-w, w] {
                    match sort {
                        0 => m.block(coat.0, &l, u - 0.16, u + 0.16, v - 0.16, v + 0.16, -1.3, h),
                        1 => m.block(coat.0, &l, u - 0.3, u + 0.3, v - 0.12, v + 0.12, -1.3, h),
                        _ => m.block(coat.0, &l, u - 0.09, u + 0.09, v - 0.09, v + 0.09, -1.3, h),
                    }
                }
                match sort {
                    0 => {
                        m.block(coat.0, &l, u - 0.13, u + 0.13, -w - 0.7, w + 0.7, h, h + 0.32);
                        m.block(coat.0, &l, u - 0.08, u + 0.08, -w - 0.3, w + 0.3, h - 0.75, h - 0.55);
                    }
                    1 => m.block(coat.0, &l, u - 0.3, u + 0.3, -w - 0.12, w + 0.12, h, h + 0.3),
                    _ => {
                        // A hoop.
                        let ring: Vec<V3> = (0..=14).map(|i| {
                            let t = PI * i as f64 / 14.0;
                            l.at(u, -w * cos(t), h + w * 0.8 * sin(t))
                        }).collect();
                        for i in 1..ring.len() {
                            m.bar(coat.0, ring[i - 1], ring[i], 0.18, 0.18);
                        }
                    }
                }
            }
            u += gap;
        }
    }
}

/// The largest rectangle round a point, long side along x or y.
fn largest(c: &Cell, p: V2) -> (f64, f64) {
    let mut best = (0.0, 0.0);
    for k in [0.4, 0.55, 0.75, 1.0, 1.35, 1.8, 2.5] {
        let mut a = 0.5;
        while a < 40.0 {
            let b = a * k;
            let ok = (0..=40).all(|i| {
                let t = i as f64 / 20.0 - 1.0;
                [p2(p.x + a * t, p.y - b), p2(p.x + a * t, p.y + b), p2(p.x - a, p.y + b * t), p2(p.x + a, p.y + b * t)].iter().all(|q| c.inside(*q) > 0.12 && c.gates.iter().all(|g| dist2(g.at, *q) > g.w / 2.0 + 0.95))
            });
            if !ok {
                break;
            }
            a += 0.25;
        }
        a -= 0.25;
        if a * a * k > best.0 * best.1 {
            best = (a, a * k);
        }
    }
    best
}

struct Told {
    rides: usize,
    long: f64,
    high: f64,
    houses: usize,
    loose: usize,
    eyes: Vec<(String, V3, V2)>,
    parks: Vec<String>,
    search: Vec<String>,
}

/// The edges of a tracing, put end to end.
fn loops(edge: &Vec<(V2, V2)>) -> Vec<Vec<V2>> {
    let key = |p: &V2| ((p.x * 200.0).round() as i64, (p.y * 200.0).round() as i64);
    let mut from: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
    for (i, e) in edge.iter().enumerate() {
        from.entry(key(&e.0)).or_default().push(i);
    }
    let mut used = vec![false; edge.len()];
    let mut out = Vec::new();
    for i in 0..edge.len() {
        let mut at = i;
        let mut line = Vec::new();
        while !used[at] {
            used[at] = true;
            line.push(edge[at].0);
            let Some(n) = from.get(&key(&edge[at].1)).and_then(|v| v.iter().find(|n| !used[**n])) else { break };
            at = *n;
        }
        if line.len() > 7 {
            out.push(line);
        }
    }
    out
}

/// The lines along which `f` is nought within a box, each a ring of points.
pub fn rings(b: [f64; 4], f: &dyn Fn(V2) -> f64) -> Vec<Vec<V2>> {
    loops(&trace(b, 1.0, f).edge)
}

/// Fills a slide hall with a water park: the rules of it stand in `aqua`.
fn rides(m: &mut Model, paint: &mut Paints, me: usize, c: &mut Cell, open: &mut Vec<(V2, f64, f64)>, taken: &mut Vec<(V2, f64)>, d: &Dials, told: &mut Told, rng: &mut Rng) {
    let made = {
        let c = &*c;
        let site = aqua::Site {
            inside: &|p| c.inside(p), top: &|p| c.top(p), b: c.b, h: c.h, deep: c.deep, ring: RING, galleries: c.galleries.clone(),
            gates: c.gates.iter().filter(|g| g.z < 0.1).map(|g| (g.at, p2(-g.n.x, -g.n.y))).collect(),
            rim: &|rng| rim(&c.form, c.b, rng),
            around: &|k| loops(&trace(c.b, 1.0, &|p| c.inside(p) - k).edge),
            taken: taken.clone(),
        };
        let ask = |id: &str| if d.asked(id) { d.get(id, 0.0) } else { -1.0 };
        let wish = aqua::Wish {
            slides: ask("slide.most"), towers: ask("park.towers"), lagoons: ask("park.lagoons"), gardens: ask("park.gardens"), plays: ask("park.pools"), rides: ask("park.rides"),
            rails: ask("park.rails"), decks: ask("park.decks"), walks: ask("park.walks"), hill: ask("park.hill"), thick: ask("park.thick"),
        };
        aqua::fill(&site, &wish, rng)
    };
    m.close();
    m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
    for (e, tint) in aqua::set_down(m, &made, p3(c.at.x, c.at.y, c.z), c.c, c.s) {
        paint.list.push((e, me, tint));
    }
    paint.plain(m, me);
    m.frame = c.frame();
    for q in made.checks.iter() {
        m.check(q.0, q.1, q.2, q.3);
    }
    for (at, power, tint) in made.lamps.iter() {
        c.lamps.push(Lamp { at: *at, power: *power, tint: *tint, sort: 1, out: p2(0.0, 0.0) });
    }
    open.extend(made.open.iter().copied());
    told.rides += made.slides;
    told.long = max(told.long, made.long);
    told.high = max(told.high, made.high);
    told.loose += made.things;
    let n = told.parks.len() + 1;
    for (name, at, to) in made.eyes.iter() {
        let (p, q) = (c.world(p2(at.x, at.y)), c.world(p2(to.x, to.y)));
        told.eyes.push((format!("Park {n} {name}"), p3(p.x, p.y, c.z + at.z), q));
    }
    told.search.push(made.search.clone());
    told.parks.push(format!(
        "{}, {:.0} by {:.0} m and {:.0} m high, {} floors of galleries: {} slides of {} kinds, {:.0} m of them, {} run together, from up to {:.0} m; {} things of {} sorts; {:.0} m2 of water; {}",
        c.name, c.b[2] - c.b[0], c.b[3] - c.b[1], c.h, c.galleries.len(), made.slides, made.kinds, made.metres, made.joined, made.high, made.things, made.sorts, made.water, made.said));
}

fn draw(m: &mut Model, paint: &mut Paints, me: usize, c: &mut Cell, homes: &Vec<Nested>, d: &Dials, told: &mut Told, rng: &mut Rng) {
    m.frame = c.frame();
    let was = m.frame;
    let b = c.b;
    let step = c.step;
    let mut taken: Vec<(V2, f64)> = Vec::new();
    let mut open: Vec<(V2, f64, f64)> = Vec::new();

    // ---- stairs between the galleries ---------------------------------
    let mut flights: Vec<Flight> = Vec::new();
    let mut under = 0.0;
    let levels = c.galleries.clone();
    for z1 in levels.iter() {
        let n = ((z1 - under) / 0.16 + 0.5).floor();
        let long = 1.3 + (n - 2.0) * 0.29 + 1.2;
        let w = 1.35;
        for _ in 0..900 {
            let Some((p, o)) = rim(&c.form, c.b, rng) else { continue };
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            // Along the edge, with the width of the stair out over the hall.
            let t = p2(-o.y * side, o.x * side);
            let a = p2(p.x - o.x * (RING + 0.02), p.y - o.y * (RING + 0.02));
            // `flat` counts its width to the right of the way it goes.
            let right = p2(t.y, -t.x);
            let inward = right.x * -o.x + right.y * -o.y > 0.0;
            if !inward {
                continue;
            }
            let l = Line { o: a, dx: t.x, dy: t.y, l: long };
            let ok = abs(c.inside(a) - RING) < 0.12 && abs(c.inside(l.flat(1.3, 0.0)) - RING) < 0.12 && (0..=26).all(|i| {
                let u = (long + 1.4) * i as f64 / 26.0;
                c.inside(l.flat(u, 0.0)) > RING - 0.05 && c.inside(l.flat(u, w)) > RING + 0.7
            }) && flights.iter().all(|f| {
                let e = p2(f.a.x + f.t.x * f.long, f.a.y + f.t.y * f.long);
                let q = p2(a.x + t.x * long, a.y + t.y * long);
                off_line(a, f.a, e) > 3.2 && off_line(q, f.a, e) > 3.2 && off_line(e, a, q) > 3.2 && off_line(f.a, a, q) > 3.2
            });
            if ok {
                open.push((l.flat(0.65, 0.0), 0.62, *z1));
                if under > 0.0 {
                    open.push((l.flat(long + 0.1, 0.0), 0.75, under));
                }
                for i in 0..=8 {
                    taken.push((l.flat((long + 1.0) * i as f64 / 8.0, w / 2.0), 1.3));
                }
                flights.push(Flight { a, t, z0: under, z1: *z1, w, long });
                break;
            }
        }
        under = *z1;
    }

    // ---- slides, before anything else takes the floor -----------------
    if c.way == Way::Slides {
        rides(m, paint, me, c, &mut open, &mut taken, d, told, rng);
        m.frame = was;
    }

    // ---- floors -------------------------------------------------------
    let wet = if c.basin.is_some() || c.way == Way::Flood { c.way != Way::Bowls } else { false };
    let mut hot: Vec<Lamp> = Vec::new();
    let deep = if wet { [0.4, 0.8, 1.1, 1.3][rng.below(4)] } else { 0.0 };
    let green = matches!(c.way, Way::Wood) || (c.way == Way::Garden && rng.chance(0.6)) || (c.way == Way::Village && rng.chance(0.7));
    {
        let c = &*c;
        let land = |p: V2| if wet { min(c.inside(p), -c.pool(p)) } else { c.inside(p) };
        match c.way {
            // The park has laid its own.
            Way::Slides => {}
            Way::Stair => {
                paint.el(m, Kind::Stair, "stair", me, c.skin.floor.1);
                let w = b[3] - 0.0;
                let n = (c.down / 0.16 + 0.5).floor() as usize;
                let rise = c.down / n as f64;
                m.check("stair.riser", rise, 0.178, true);
                m.check("stair.tread", 0.29, 0.279, false);
                m.check("stair.headroom", c.h, 2.032, false);
                let w = largest_half(c, w);
                let e = c.b[2] - 0.0;
                let e = edge_x(c, e);
                m.quad(c.skin.floor.0, p3(-e, -w, 0.0), p3(-e + 1.5, -w, 0.0), p3(-e + 1.5, w, 0.0), p3(-e, w, 0.0));
                let mut x = -e + 1.5;
                for i in 1..=n {
                    let z = -rise * i as f64;
                    let go = if i == n { e - x } else if i % 25 == 0 { 1.4 } else { 0.29 };
                    m.quad(c.skin.stripe.0, p3(x, -w, z), p3(x, w, z), p3(x, w, z + rise), p3(x, -w, z + rise));
                    m.quad(c.skin.floor.0, p3(x, -w, z), p3(x + go, -w, z), p3(x + go, w, z), p3(x, w, z));
                    x += go;
                }
                paint.el(m, Kind::Railing, "handrail", me, W);
                for v in [-w + 0.09, w - 0.09] {
                    m.bar(Mat::Chrome, p3(-e + 1.3, v, 0.95), p3(e - 1.6, v, 0.95 - c.down), 0.045, 0.045);
                }
            }
            Way::Out => {
                let (x, y) = OUT;
                paint.el(m, Kind::Slab, "floor", me, W);
                m.quad(Mat::Concrete, p3(-x, -y, -c.down), p3(x, -y, -c.down), p3(x, y, -c.down), p3(-x, y, -c.down));
                let floors = (max(c.h - 2.9, c.down) / STEP + 0.5).floor() as usize;
                let (rise, tread) = (STEP / 24.0, 0.29);
                m.check("stair.width", y - 0.06, 0.914, false);
                for k in 0..floors {
                    let z = k as f64 * STEP - c.down;
                    m.check("stair.riser", rise, 0.178, true);
                    m.check("stair.tread", tread, 0.279, false);
                    for (side, s, z) in [(-1.0, 1.0, z), (1.0, -1.0, z + STEP / 2.0)] {
                        // Up along one side, and back along the other.
                        paint.el(m, Kind::Stair, "exit flight", me, W);
                        let (y0, y1) = if side < 0.0 { (-y, -0.06) } else { (0.06, y) };
                        let u0 = -s * 11.0 * tread / 2.0;
                        for i in 1..12 {
                            let (a, b) = (u0 + s * (i as f64 - 1.0) * tread, u0 + s * i as f64 * tread);
                            let top = z + i as f64 * rise;
                            m.cube(Mat::Concrete, min(a, b), y0, max(top - 0.32, z), max(a, b), y1, top);
                        }
                        // The landing at its head.
                        let top = z + STEP / 2.0;
                        let (a, b) = (-u0, s * x);
                        m.cube(Mat::Concrete, min(a, b), if s > 0.0 { -y } else { 0.06 }, top - 0.2, max(a, b), y, top);
                        if s < 0.0 {
                            m.cube(Mat::Concrete, -x, -y, top - 0.2, u0.abs() * -1.0, 0.06, top);
                        }
                        paint.el(m, Kind::Railing, "handrail", me, W);
                        let v = if side < 0.0 { -0.09 } else { 0.09 };
                        m.bar(Mat::Chrome, p3(u0, v, z + 0.95), p3(-u0, v, z + STEP / 2.0 + 0.95), 0.045, 0.045);
                        for i in 0..5 {
                            let t = i as f64 / 4.0;
                            let q = p3(lerp(u0, -u0, t), v, lerp(z, top, t));
                            m.bar(Mat::Chrome, q, p3(q.x, v, q.z + 0.95), 0.035, 0.035);
                        }
                    }
                }
                // The door to the street, at the end of the last landing.
                paint.el(m, Kind::Door, "door to the street", me, W);
                let z = if c.down > 0.0 { -c.down } else { c.h - 2.9 };
                let e = if floors == 0 { 1.0 } else { -1.0 };
                m.cube(Mat::DoorWood, min(e * x, e * (x - 0.07)), -0.55, z, max(e * x, e * (x - 0.07)), 0.55, z + 2.1);
                m.cube(Mat::GreenLight, min(e * x, e * (x - 0.05)), -0.3, z + 2.25, max(e * x, e * (x - 0.05)), 0.3, z + 2.45);
            }
            Way::Chute => {
                let long = c.long();
                // A point `s` along and `o` to the left, on the slide's fall.
                let at = |s: f64, o: f64, z: f64| {
                    let mut u = limit(s, 0.0, long);
                    let mut i = 1;
                    while i + 1 < c.path.len() && u > dist2(c.path[i - 1], c.path[i]) {
                        u -= dist2(c.path[i - 1], c.path[i]);
                        i += 1;
                    }
                    let (a, b) = (c.path[i - 1], c.path[i]);
                    let l = dist2(a, b);
                    // The way it goes turns evenly from piece to piece.
                    let way = |k: usize| {
                        let (p, q) = (c.path[k.max(1) - 1], c.path[slides::few(k + 1, c.path.len() - 1)]);
                        let l = max(dist2(p, q), 1e-9);
                        p2((q.x - p.x) / l, (q.y - p.y) / l)
                    };
                    let (v, w) = (way(i - 1), way(i));
                    let t = limit(u / l, 0.0, 1.0);
                    let d = p2(lerp(v.x, w.x, t), lerp(v.y, w.y, t));
                    p3(lerp(a.x, b.x, t) - d.y * o, lerp(a.y, b.y, t) + d.x * o, z)
                };
                let half = if let Bit::Band(_, w) = &c.form.add[0] { *w } else { 1.7 };
                // The steps, on the left, from the kerb to the wall.
                let (kerb, wall) = (2.0 * TROUGH + 0.24 - half, half + 0.05);
                let n = (c.down / 0.16 + 0.5).floor() as usize;
                let rise = c.down / n as f64;
                let run = long - 7.7;
                m.check("stair.riser", rise, 0.178, true);
                m.check("stair.tread", run / n as f64, 0.279, false);
                m.check("stair.headroom", c.h, 2.032, false);
                m.check("stair.width", wall - kerb - 0.1, 0.914, false);
                paint.el(m, Kind::Stair, "steps beside the slide", me, c.skin.floor.1);
                let cut = |a: f64, b: f64| -> Vec<(f64, f64)> {
                    let k = ceil((b - a) / 0.8).max(1.0) as usize;
                    (0..k).map(|i| (lerp(a, b, i as f64 / k as f64), lerp(a, b, (i as f64 + 1.0) / k as f64))).collect()
                };
                for i in 0..=n {
                    let z = -rise * i as f64;
                    let s0 = if i == 0 { 0.0 } else { 2.2 + run * (i as f64 - 0.5) / n as f64 };
                    let s1 = if i == n { long } else { 2.2 + run * (i as f64 + 0.5) / n as f64 };
                    for (a, b) in cut(s0, s1) {
                        m.quad(c.skin.floor.0, at(a, kerb, z), at(b, kerb, z), at(b, wall, z), at(a, wall, z));
                    }
                    if i > 0 {
                        m.quad(c.skin.stripe.0, at(s0, kerb, z), at(s0, wall, z), at(s0, wall, z + rise), at(s0, kerb, z + rise));
                    }
                }
                // The slide itself: a trough that grows out of the floor and
                // ends in it.
                let colour = hue(rng.unit(), rng.range(0.55, 0.85), 0.95);
                paint.el(m, Kind::Slab, "slideway", me, colour);
                let mid = TROUGH + 0.05 - half;
                let rows = ceil(long / 0.45) as usize;
                let deep = |s: f64| 0.34 * smooth(limit((s - 1.2) / 1.5, 0.0, 1.0)) * smooth(limit((long - 1.5 - s) / 3.0, 0.0, 1.0));
                let net: Vec<Vec<V3>> = (0..=rows).map(|i| {
                    let s = long * i as f64 / rows as f64;
                    (0..=12).map(|j| {
                        let o = 1.0 - 2.0 * j as f64 / 12.0;
                        at(s, mid + o * (TROUGH + 0.05), c.fall(s) - deep(s) * (1.0 - o * o * o * o))
                    }).collect()
                }).collect();
                m.grid(Mat::ShellWhite, &net, false, 1);
                paint.el(m, Kind::Terrain, "running water", me, W);
                let film: Vec<Vec<V3>> = (0..=rows).filter(|i| deep(long * *i as f64 / rows as f64) > 0.1).map(|i| {
                    let s = long * i as f64 / rows as f64;
                    [0.42, -0.42].iter().map(|o| at(s, mid + o * TROUGH, c.fall(s) - deep(s) + 0.035)).collect()
                }).collect();
                m.grid(Mat::Pool, &film, false, 1);
                // The kerb between them, with a rail to hold.
                paint.el(m, Kind::Railing, "kerb", me, colour);
                for i in 1..=rows {
                    let (a, b) = (long * (i as f64 - 1.0) / rows as f64, long * i as f64 / rows as f64);
                    if a < 1.8 || b > long - 3.0 {
                        continue;
                    }
                    let (p, q) = (at(a, kerb - 0.07, c.fall(a) + 0.12), at(b, kerb - 0.07, c.fall(b) + 0.12));
                    m.bar(Mat::ShellWhite, p, q, 0.14, 0.36);
                    let up = |v: V3| p3(v.x, v.y, v.z + 0.85);
                    m.bar(Mat::Chrome, up(p), up(q), 0.045, 0.045);
                    if i % 4 == 0 {
                        m.bar(Mat::Chrome, p, up(p), 0.04, 0.04);
                    }
                }
            }
            Way::Sunken => {
                let n = c.steps() as usize;
                for i in 0..=n {
                    paint.el(m, Kind::Slab, "step", me, if i % 2 == 0 || i == n { c.skin.floor.1 } else { [c.skin.floor.1[0] * 0.92, c.skin.floor.1[1] * 0.92, c.skin.floor.1[2] * 0.92] });
                    let z = -0.16 * i as f64;
                    let (lo, hi) = (0.42 * (i as f64 - 1.0), 0.42 * i as f64);
                    let ring = trace(b, 0.3, &|p| {
                        let q = c.dip(p);
                        if i == 0 { min(c.inside(p), -q) } else if i == n { q - lo } else { min(q - lo, hi - q) }
                    });
                    lay(m, c.skin.floor.0, &ring.tiles, &|_| z, true);
                    if i > 0 {
                        let edge = trace(b, 0.3, &|p| c.dip(p) - lo);
                        for (p, q) in edge.edge.iter() {
                            m.quad(c.skin.stripe.0, p3(p.x, p.y, z), p3(q.x, q.y, z), p3(q.x, q.y, z + 0.16), p3(p.x, p.y, z + 0.16));
                        }
                    }
                }
            }
            _ => {
                let fine = if c.way == Way::Bowls { min(step, 0.5) } else { step };
                let t = trace(b, fine, &land);
                if green || c.way == Way::Village {
                    // Grass, and a way worn through it.
                    let worn = 1.15 + 0.4 * rng.unit();
                    let path = |p: V2| worn + 0.5 * noise(p.x * 0.3, p.y * 0.3, c.seed + 3) - c.off_way(p);
                    let a = trace(b, fine, &|p| min(land(p), path(p)));
                    let g = trace(b, fine, &|p| min(land(p), -path(p)));
                    paint.el(m, Kind::Slab, "way", me, W);
                    drape(m, [Mat::Earth, Mat::Paving, Mat::Earth, Mat::Sand][rng.below(4)], &a.tiles, &|p| c.floor(p), true);
                    paint.el(m, Kind::Slab, "grass", me, W);
                    drape(m, Mat::Grass, &g.tiles, &|p| c.floor(p), true);
                } else {
                    paint.el(m, Kind::Slab, "floor", me, c.skin.floor.1);
                    if matches!(c.way, Way::Bowls | Way::Grotto) {
                        drape(m, c.skin.floor.0, &t.tiles, &|p| c.floor(p), true);
                    } else {
                        lay(m, c.skin.floor.0, &t.tiles, &|p| c.floor(p), true);
                    }
                }
            }
        }
        if wet {
            let t = trace(b, step, &|p| min(c.inside(p), c.pool(p)));
            paint.el(m, Kind::Slab, "pool floor", me, c.skin.stripe.1);
            let tank = if c.way == Way::Wood || c.way == Way::Grotto { Mat::WetStone } else { Mat::PoolTile };
            lay(m, tank, &t.tiles, &|_| -deep - 0.12, true);
            paint.el(m, Kind::Wall, "pool wall", me, W);
            for (p, q) in t.edge.iter() {
                if c.inside(mid_of(*p, *q)) < 0.05 {
                    continue;
                }
                let (zp, zq) = (c.floor(*p), c.floor(*q));
                m.quad(tank, p3(p.x, p.y, -deep - 0.12), p3(q.x, q.y, -deep - 0.12), p3(q.x, q.y, zq), p3(p.x, p.y, zp));
            }
            paint.el(m, Kind::Terrain, "water", me, W);
            // In an arena it may be lit from below, red as lava.
            let red = c.way == Way::Arena && c.seed % 100 < d.get("light.lava", 45.0) as u64;
            lay(m, if red { Mat::Lava } else { Mat::Pool }, &t.tiles, &|_| -0.12, true);
            if red {
                let a = c.great() + 2.2;
                for i in 0..12 {
                    let t = i as f64 / 12.0 * TAU;
                    hot.push(Lamp { at: p3(c.mid.x + a * cos(t), c.mid.y + a * sin(t), 0.1), power: 1.6, tint: [1.0, 0.36, 0.1], sort: 1, out: p2(0.0, 0.0) });
                }
            }
        }
    }

    // ---- walls, cut open at the doors ---------------------------------
    {
        let c = &*c;
        let all = trace(b, step, &|p| c.inside(p));
        let mut strips: Vec<(V2, V2, f64, f64)> = Vec::new();
        let low = |p: V2| if wet && c.pool(p) > -0.05 { -deep - 0.12 } else { min(c.floor(p), 0.0) - match c.way { Way::Stair => 0.2, Way::Chute => 0.5, Way::Out => c.down + 0.02, _ => 0.02 } };
        for (p, q) in all.edge.iter() {
            // Pieces of the wall line, and the door that each lies in.
            let l = along(*p, *q);
            let mut cuts = vec![0.0, l.l];
            for g in c.gates.iter() {
                if dist2(mid_of(*p, *q), g.at) > g.w + 2.0 {
                    continue;
                }
                for i in 0..=8 {
                    let u = g.w * (i as f64 / 8.0 - 0.5);
                    // Along the wall is to the left of the way out.
                    let t = p2(-g.n.y, g.n.x);
                    let (a, e) = ((p.x - g.at.x) * t.x + (p.y - g.at.y) * t.y, (q.x - g.at.x) * t.x + (q.y - g.at.y) * t.y);
                    if (a - u) * (e - u) < 0.0 {
                        cuts.push(l.l * (u - a) / (e - a));
                    }
                }
            }
            cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for i in 1..cuts.len() {
                if cuts[i] - cuts[i - 1] < 1e-4 {
                    continue;
                }
                let (a, e) = (l.flat(cuts[i - 1], 0.0), l.flat(cuts[i], 0.0));
                let at = mid_of(a, e);
                let mut holes: Vec<(f64, f64)> = Vec::new();
                for g in c.gates.iter() {
                    let u = (at.x - g.at.x) * -g.n.y + (at.y - g.at.y) * g.n.x;
                    let v = (at.x - g.at.x) * g.n.x + (at.y - g.at.y) * g.n.y;
                    if abs(u) < g.w / 2.0 && abs(v) < 0.8 {
                        holes.push((g.z, g.z + crown(g, u)));
                    }
                }
                holes.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                let mut z = low(at);
                for h in holes {
                    if h.0 > z + 0.01 {
                        strips.push((a, e, z, h.0));
                    }
                    z = h.1;
                }
                strips.push((a, e, z, 1.0e3));
            }
        }
        wall_piece(m, paint, me, c, &strips);
        if !matches!(c.way, Way::Stair | Way::Chute | Way::Out | Way::Grotto | Way::Wood | Way::Bowls) {
            paint.el(m, Kind::Ornament, "skirting", me, c.skin.stripe.1);
            for (p, q, lo, _) in strips.iter() {
                if abs(*lo + 0.02) < 0.01 {
                    m.block(c.skin.stripe.0, &along(*p, *q), 0.0, dist2(*p, *q), -0.03, 0.0, 0.0, 0.13);
                }
            }
        }
        relief(m, paint, me, c, wet, rng);
        // The passage through the wall.
        for g in c.gates.iter() {
            m.check("door.clear", g.w, 0.813, false);
            let o = |u: f64, v: f64, z: f64| p3(g.at.x - g.n.y * u + g.n.x * v, g.at.y + g.n.x * u + g.n.y * v, g.z + z);
            let us: Vec<f64> = (0..=8).map(|i| g.w * (i as f64 / 8.0 - 0.5)).collect();
            let vs: Vec<f64> = us.iter().map(|u| c.meets(g.at, g.n, *u * 0.999).unwrap_or(0.0)).collect();
            paint.el(m, Kind::Slab, "threshold", me, c.skin.stripe.1);
            let floor = if matches!(c.skin.stripe.0, Mat::Gold | Mat::PoolTile) { c.skin.floor.0 } else { c.skin.stripe.0 };
            for i in 0..8 {
                m.quad(floor, o(us[i], vs[i], 0.0), o(us[i], g.deep, 0.0), o(us[i + 1], g.deep, 0.0), o(us[i + 1], vs[i + 1], 0.0));
            }
            paint.el(m, Kind::Wall, "door reveal", me, c.skin.post.1);
            let mat = c.skin.post.0;
            for i in 0..8 {
                let (a, e) = (crown(g, us[i]), crown(g, us[i + 1]));
                m.quad(mat, o(us[i], vs[i], a), o(us[i + 1], vs[i + 1], e), o(us[i + 1], g.deep, e), o(us[i], g.deep, a));
            }
            for (i, s) in [(0, 1.0), (8, -1.0)] {
                let z = crown(g, us[i]);
                let q = [o(us[i], vs[i], 0.0), o(us[i], vs[i], z), o(us[i], g.deep, z), o(us[i], g.deep, 0.0)];
                if s > 0.0 { m.quad(mat, q[0], q[1], q[2], q[3]) } else { m.quad(mat, q[3], q[2], q[1], q[0]) }
            }
            if g.out {
                paint.el(m, Kind::Ornament, "exit sign", me, W);
                let z = crown(g, 0.0) + 0.16;
                m.bar(Mat::GreenLight, o(-0.32, vs[4] - 0.05, z + 0.12), o(0.32, vs[4] - 0.05, z + 0.12), 0.08, 0.22);
            }
            // An architrave round it hides the joint.
            paint.el(m, Kind::Wall, "architrave", me, c.skin.stripe.1);
            let trim = if c.skin.stripe.0 == Mat::PoolTile { Mat::Tile } else { c.skin.stripe.0 };
            let e = 0.11;
            let rim: Vec<(f64, f64, f64)> = std::iter::once((us[0], vs[0], 0.0)).chain((0..=8).map(|i| (us[i], vs[i], crown(g, us[i])))).chain(std::iter::once((us[8], vs[8], 0.0))).collect();
            for i in 1..rim.len() {
                let (p, q) = (rim[i - 1], rim[i]);
                if abs(p.0 - q.0) + abs(p.2 - q.2) < 1e-4 {
                    continue;
                }
                m.bar(trim, o(p.0, p.1 - 0.02, p.2), o(q.0, q.1 - 0.02, q.2), e, 0.09);
            }
        }

        if let Some((q, n)) = c.street {
            let l = Line { o: q, dx: -n.y, dy: n.x, l: 2.0 };
            paint.el(m, Kind::Door, "door to the street", me, W);
            m.block(Mat::DoorWood, &l, -0.8, -0.01, -0.06, 0.0, 0.01, 2.15);
            m.block(Mat::DoorWood, &l, 0.01, 0.8, -0.06, 0.0, 0.01, 2.15);
            for u in [-0.12, 0.12] {
                m.bar(Mat::Chrome, l.at(u, -0.11, 0.9), l.at(u, -0.11, 1.3), 0.03, 0.03);
            }
            paint.el(m, Kind::Ornament, "exit sign", me, W);
            m.block(Mat::GreenLight, &l, -0.32, 0.32, -0.08, 0.0, 2.27, 2.47);
        }

        // ---- the ceiling ----------------------------------------------
        paint.el(m, Kind::Slab, "ceiling", me, c.skin.top.1);
        if c.vault > 1 {
            let fine = trace(b, step * 0.6, &|p| c.inside(p));
            drape(m, c.skin.top.0, &fine.tiles, &|p| c.top(p), false);
        } else {
            lay(m, c.skin.top.0, &all.tiles, &|p| c.top(p), false);
        }
        if c.vault == 1 && c.deep > 2.4 {
            // Beams, one way or both.
            paint.el(m, Kind::Beam, "beam", me, c.skin.post.1);
            let gap = rng.range(2.4, 4.8);
            let (hi, wide) = (limit(c.deep / 14.0, 0.3, 1.3), rng.range(0.16, 0.42));
            let both = rng.chance(0.5);
            for way in 0..if both { 2 } else { 1 } {
                let n = ceil(max(b[2] - b[0], b[3] - b[1]) / gap) as i32;
                for i in -n..=n {
                    let at = |u: f64| if way == 0 { p2(u, (i as f64 + 0.5) * gap) } else { p2((i as f64 + 0.5) * gap, u) };
                    let far = max(max(-b[0], b[2]), max(-b[1], b[3]));
                    let mut from: Option<f64> = None;
                    let mut u = -far - 0.5;
                    while u <= far + 0.5 {
                        let on = c.inside(at(u)) > 0.0;
                        match (on, from) {
                            (true, None) => from = Some(u),
                            (false, Some(a)) => {
                                if u - a > 0.8 {
                                    let l = along(at(a), at(u - 0.1));
                                    m.block(c.skin.post.0, &l, 0.0, l.l, -wide / 2.0, wide / 2.0, c.h - hi, c.h + 0.02);
                                }
                                from = None;
                            }
                            _ => {}
                        }
                        u += 0.1;
                    }
                }
            }
        }

        // ---- galleries ------------------------------------------------
        let sort = rng.below(3);
        let metal = [Mat::DarkMetal, Mat::Steel, Mat::Whitewash, Mat::Bronze, Mat::Oak][rng.below(5)];
        for z in c.galleries.iter() {
            let ring = trace(b, min(step, 0.9), &|p| min(c.inside(p), RING - c.inside(p)));
            paint.el(m, Kind::Slab, "gallery", me, c.skin.floor.1);
            lay(m, c.skin.floor.0, &ring.tiles, &|_| *z, true);
            paint.el(m, Kind::Slab, "under the gallery", me, c.skin.top.1);
            lay(m, c.skin.top.0, &ring.tiles, &|_| *z - 0.32, false);
            paint.el(m, Kind::Slab, "gallery edge", me, c.skin.stripe.1);
            let inner: Vec<(V2, V2)> = ring.edge.iter().filter(|e| c.inside(mid_of(e.0, e.1)) > RING * 0.5).cloned().collect();
            for (p, q) in inner.iter() {
                m.quad(c.skin.stripe.0, p3(p.x, p.y, *z - 0.32), p3(q.x, q.y, *z - 0.32), p3(q.x, q.y, *z + 0.02), p3(p.x, p.y, *z + 0.02));
            }
            paint.el(m, Kind::Railing, "guard", me, W);
            m.check("guard.height", 1.1, 1.067, false);
            for (p, q) in inner.iter() {
                if !open.iter().any(|o| abs(o.2 - z) < 0.5 && off_line(o.0, *p, *q) < 0.7 && dist2(o.0, mid_of(*p, *q)) < o.1) {
                    rail(m, *p, *q, *z, sort, metal);
                }
            }
        }
        paint.plain(m, me);
        for f in flights.iter() {
            flight(m, f, Mat::Concrete, metal);
        }
    }

    c.lamps.extend(hot);
    if c.way != Way::Slides {
        furnish(m, paint, me, c, homes, green, &mut taken, d, told, rng);
    }
    m.frame = was;
    hang(m, paint, me, c, d, rng);
    m.close();
}

fn edge_x(c: &Cell, far: f64) -> f64 {
    let mut x = 0.0;
    while x < far + 1.0 && c.inside(p2(x, 0.0)) > 0.0 {
        x += 0.01;
    }
    x
}
fn largest_half(c: &Cell, far: f64) -> f64 {
    let mut y = 0.0;
    while y < far + 1.0 && c.inside(p2(0.0, y)) > 0.0 {
        y += 0.01;
    }
    y
}

/// The middle of an arena: a stair that rises on all sides to one place to
/// stand, bowls of light on its corners, and two stars that face each other.
fn arena(m: &mut Model, paint: &mut Paints, me: usize, c: &mut Cell, taken: &mut Vec<(V2, f64)>, rng: &mut Rng) {
    let r = c.great();
    let sides = [4, 4, 6, 8, 32][rng.below(5)];
    let turn = rng.range(0.0, TAU);
    // Three tenths deep where it is walked, whatever the corners need.
    let tread = 0.3 / cos(PI / sides as f64);
    let n = min(((r - 1.7) / tread).floor(), 22.0) as usize;
    let rise = 0.165;
    let mid = c.mid;
    // Every step a coat of its own: the walls of the room, turn by turn.
    let coats = [c.skin.floor, c.skin.stripe, c.skin.post];
    m.check("stair.riser", rise, 0.178, true);
    m.check("stair.tread", tread * cos(PI / sides as f64), 0.279, false);
    for part in 0..2 {
        paint.el(m, Kind::Stair, "great stair", me, coats[part].1);
        for i in 0..n {
            let (a, z) = (r - tread * i as f64, rise * i as f64);
            let line = if part == 0 { vec![(a, z + rise), (if i + 1 == n { 0.0 } else { a - tread }, z + rise)] } else { vec![(a, z), (a, z + rise)] };
            m.lathe(coats[part].0, mid.x, mid.y, &line, sides, turn, turn + TAU, 0);
        }
    }
    taken.push((mid, r + 0.6));
    // Bowls of light where its corners are.
    let bowls = if sides > 8 { 6 } else { sides };
    paint.el(m, Kind::Ornament, "bowl of light", me, c.skin.post.1);
    for i in 0..bowls {
        let t = turn + i as f64 * TAU / bowls as f64;
        let p = p2(mid.x + (r + 0.45) * cos(t), mid.y + (r + 0.45) * sin(t));
        if c.off_way(p) < 1.5 || c.inside(p) < 1.0 {
            continue;
        }
        m.lathe(c.skin.post.0, p.x, p.y, &[(0.3, 0.0), (0.16, 0.25), (0.12, 1.2), (0.34, 1.5), (0.42, 1.62), (0.36, 1.62)], 14, 0.0, TAU, 1);
        m.lathe(Mat::Lamp, p.x, p.y, &[(0.36, 1.58), (0.2, 1.78), (0.0, 1.95)], 12, 0.0, TAU, 1);
        c.lamps.push(Lamp { at: p3(p.x, p.y, 1.9), power: 1.3, tint: [1.0, 0.72, 0.42], sort: 1, out: p2(0.0, 0.0) });
    }
    // The stars, on opposite sides, as far out as the room lets them.
    let glow = hue(rng.unit(), rng.range(0.3, 0.8), 1.0);
    for k in 0..24 {
        let a = turn + k as f64 * PI / 24.0;
        let reach = |s: f64| {
            let mut u = r + 2.0;
            while c.inside(p2(mid.x + s * (u + 1.0) * cos(a), mid.y + s * (u + 1.0) * sin(a))) > 2.2 {
                u += 0.5;
            }
            u
        };
        let (u, v) = (reach(1.0), -reach(-1.0));
        let at = [p2(mid.x + u * cos(a), mid.y + u * sin(a)), p2(mid.x + v * cos(a), mid.y + v * sin(a))];
        if min(u, -v) < r + 4.0 || at.iter().any(|p| c.off_way(*p) < 2.6 || c.pool(*p) > -1.4) {
            continue;
        }
        for p in at {
            let q = min(1.5, c.h * 0.1);
            let foot = 1.2;
            paint.el(m, Kind::Ornament, "plinth", me, c.skin.stripe.1);
            m.lathe(c.skin.stripe.0, p.x, p.y, &[(1.3, 0.0), (1.3, 0.3), (1.0, 0.3), (0.8, foot - 0.2), (1.0, foot), (0.0, foot)], 5, a, a + TAU, 0);
            paint.el(m, Kind::Ornament, "lit star", me, glow);
            // It looks towards the stair.
            let side = p2(-sin(a), cos(a));
            let z = foot + q * 0.86;
            let ring: Vec<V3> = (0..10).map(|i| {
                let t = PI / 2.0 + i as f64 * PI / 5.0;
                let w = if i % 2 == 0 { q } else { q * 0.46 };
                p3(p.x + side.x * w * cos(t), p.y + side.y * w * cos(t), z + w * sin(t))
            }).collect();
            let (f, b) = (p3(p.x + 0.34 * cos(a), p.y + 0.34 * sin(a), z), p3(p.x - 0.34 * cos(a), p.y - 0.34 * sin(a), z));
            for i in 0..10 {
                let (g, h) = (ring[i], ring[(i + 1) % 10]);
                m.tri(Mat::Whitewash, f, g, h);
                m.tri(Mat::Whitewash, b, h, g);
            }
            c.lamps.push(Lamp { at: p3(p.x - 0.6 * (p.x - mid.x) / max(u, 1.0), p.y - 0.6 * (p.y - mid.y) / max(u, 1.0), z), power: 5.0, tint: glow, sort: 1, out: p2(0.0, 0.0) });
            taken.push((p, 2.2));
        }
        break;
    }
}

fn furnish(m: &mut Model, paint: &mut Paints, me: usize, c: &mut Cell, homes: &Vec<Nested>, green: bool, taken: &mut Vec<(V2, f64)>, d: &Dials, told: &mut Told, rng: &mut Rng) {
    let was = m.frame;
    if c.way == Way::Arena {
        arena(m, paint, me, c, taken, rng);
    }
    let c = &*c;
    match c.way {
        Way::Pools => {
            if rng.chance(0.75) {
                let (gap, r) = (rng.range(3.4, 6.5), rng.range(0.25, 0.7));
                columns(m, paint, me, c, gap, r, taken, rng);
            }
        }
        Way::Columns => {
            let r = rng.range(0.3, 1.0);
            let gap = r * 2.0 + rng.range(2.8, 5.5);
            columns(m, paint, me, c, gap, r, taken, rng);
        }
        Way::Flood => {
            if rng.chance(0.65) {
                portals(m, paint, me, c, rng);
            } else {
                let (gap, r) = (rng.range(6.0, 11.0), rng.range(0.5, 1.3));
                columns(m, paint, me, c, gap, r, taken, rng);
            }
        }
        Way::Passage => {
            // Ribs across the way, arch after arch.
            if c.deep > 1.0 && rng.chance(0.55) && c.form.add.len() == 1 {
                if let Bit::Hull(v) = &c.form.add[0] {
                    let l = v[1].x;
                    let w = c.deep;
                    let gap = rng.range(2.4, 5.0);
                    let g = Gate { at: p2(0.0, 0.0), n: p2(1.0, 0.0), w: 2.0 * w - rng.range(0.5, 0.9), h: c.h - c.rise() - rng.range(0.1, 0.4), arch: [1, 1, 2, 3, 0][rng.below(5)], z: 0.0, deep: 0.0, to: 0, mate: 0, out: false };
                    if g.w > 1.2 && g.h > 2.1 {
                        paint.el(m, Kind::Wall, "arch across", me, c.skin.post.1);
                        let n = (2.0 * l / gap).floor() as i32;
                        for i in 1..n {
                            let x = -l + 2.0 * l * i as f64 / n as f64;
                            if c.gates.iter().any(|q| abs(q.at.y) > w * 0.8 && abs(q.at.x - x) < q.w / 2.0 + 0.45) {
                                continue;
                            }
                            for s in [-1.0, 1.0] {
                                let (y0, y1) = (g.w / 2.0, w);
                                let (lo, hi) = if s > 0.0 { (y0, y1) } else { (-y1, -y0) };
                                m.cube(c.skin.post.0, x - 0.2, lo, 0.0, x + 0.2, hi, c.top(p2(x, 0.0)));
                            }
                            for k in 0..12 {
                                let (u, v) = (g.w * (k as f64 / 12.0 - 0.5), g.w * ((k as f64 + 1.0) / 12.0 - 0.5));
                                let top = c.top(p2(x, 0.0));
                                let (a, e) = (crown(&g, u), crown(&g, v));
                                let q = |x: f64, y: f64, z: f64| p3(x, y, z);
                                m.quad(c.skin.post.0, q(x - 0.2, u, a), q(x + 0.2, u, a), q(x + 0.2, v, e), q(x - 0.2, v, e));
                                m.quad(c.skin.post.0, q(x + 0.2, u, a), q(x + 0.2, v, e), q(x + 0.2, v, top), q(x + 0.2, u, top));
                                m.quad(c.skin.post.0, q(x - 0.2, v, e), q(x - 0.2, u, a), q(x - 0.2, u, top), q(x - 0.2, v, top));
                            }
                        }
                    }
                }
            }
        }
        Way::Memory => {
            // One of the rooms of the complex, in the size that this one has.
            let (a, e) = largest(c, c.mid);
            let (x, y, t) = if a >= e { (a, e, 0.0) } else { (e, a, PI / 2.0) };
            let can: Vec<usize> = (0..memory::KINDS.len()).filter(|k| {
                let k = &memory::KINDS[*k];
                4.0 * x * y >= k.least * 0.6 && 4.0 * x * y <= k.most * 1.2 && 2.0 * y > k.side * 0.8 && c.h > k.high && k.name != "toilets and changing"
            }).collect();
            if !can.is_empty() {
                let k = &memory::KINDS[can[rng.below(can.len())]];
                let strong = [Mat::Coral, Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Violet, Mat::Lagoon, Mat::Blossom];
                let i = rng.below(7);
                let at = memory::At { x: x - 0.1, y: y - 0.1, h: c.h - 0.2, col: [strong[i], strong[(i + 2) % 7], strong[(i + 4) % 7]] };
                m.frame = Frame { x: was.x + was.c * c.mid.x - was.s * c.mid.y, y: was.y + was.s * c.mid.x + was.c * c.mid.y, z: was.z + 0.01, c: was.c * cos(t) - was.s * sin(t), s: was.s * cos(t) + was.c * sin(t) };
                paint.plain(m, me);
                let mut circles = Vec::new();
                (k.draw)(m, &at, &mut circles, rng);
                m.frame = was;
                taken.push((c.mid, 99.0));
            }
        }
        Way::Village => {
            for h in homes.iter() {
                let far = root(h.half.x * h.half.x + h.half.y * h.half.y);
                for _ in 0..300 {
                    let p = p2(rng.range(c.b[0], c.b[2]), rng.range(c.b[1], c.b[3]));
                    if c.inside(p) < far + 0.8 || c.top(p) < h.high + 0.8 || c.off_way(p) < far + 0.4 || taken.iter().any(|t| dist2(t.0, p) < t.1 + far) {
                        continue;
                    }
                    paint.plain(m, me);
                    let w = c.world(p);
                    // Its door towards the way.
                    let to = c.world(c.mid);
                    nest(m, h, p3(w.x, w.y, c.z + 0.02), angle(to.y - w.y, to.x - w.x) + PI / 2.0);
                    taken.push((p, far));
                    told.houses += 1;
                    break;
                }
            }
        }
        Way::Books => {
            // Shelves as high as the room allows, in rows that turn with it.
            let gap = rng.range(2.3, 3.4);
            let t = [0.0, 0.0, 0.4, 0.8][rng.below(4)];
            let n = ceil(max(c.b[2] - c.b[0], c.b[3] - c.b[1]) / gap) as i32;
            paint.el(m, Kind::Furniture, "book shelves", me, W);
            for i in -n..=n {
                let long = rng.range(1.6, 3.4);
                for j in -n..=n {
                    let q = p2(i as f64 * gap, j as f64 * (long + 1.5));
                    let p = p2(c.mid.x + q.x * cos(t) - q.y * sin(t), c.mid.y + q.x * sin(t) + q.y * cos(t));
                    if c.inside(p) < long / 2.0 + 0.6 || c.off_way(p) < long / 2.0 + 0.7 {
                        continue;
                    }
                    paint.el(m, Kind::Furniture, "book shelves", me, W);
                    let h = min(c.h - c.rise() - 0.5, rng.range(2.0, 5.0));
                    let l = Line { o: p, dx: -sin(t), dy: cos(t), l: long };
                    let e = long / 2.0;
                    for v in [-e, e - 0.05] {
                        m.block(Mat::DarkTimber, &l, v, v + 0.05, -0.3, 0.3, 0.0, h);
                    }
                    let rows = (h / 0.36) as usize;
                    for k in 0..rows {
                        let z = 0.08 + k as f64 * 0.36;
                        m.block(Mat::DarkTimber, &l, -e, e, -0.3, 0.3, z, z + 0.03);
                        for s in [-0.27, 0.03] {
                            let (a, z2) = (rng.range(0.0, 0.3), rng.range(0.2, 0.28));
                            m.block(Mat::Books, &l, -e + 0.06, e - 0.08 - a, s, s + 0.23, z + 0.03, z + z2);
                        }
                    }
                    taken.push((p, long / 2.0 + 0.4));
                }
            }
        }
        _ => {}
    }
    m.frame = was;
    // Trees where there is ground for them.
    if green || c.way == Way::Garden || c.way == Way::Grotto {
        paint.plain(m, me);
        let sort = rng.below(3);
        let autumn = rng.chance(0.3);
        let area = (c.b[2] - c.b[0]) * (c.b[3] - c.b[1]);
        let most = d.get("tree.count", slides::few((area / if green { 46.0 } else { 90.0 }) as usize, 40) as f64) as usize;
        let mut n = 0;
        let keep = m.leaves;
        m.leaves = slides::few(9000 / (most + 1), 420);
        for _ in 0..most * 14 {
            if n >= most {
                break;
            }
            let p = p2(rng.range(c.b[0], c.b[2]), rng.range(c.b[1], c.b[3]));
            let edge = if c.galleries.is_empty() { 1.8 } else { RING + 1.6 };
            if c.inside(p) < edge || c.off_way(p) < 2.0 || c.pool(p) > -0.8 || taken.iter().any(|t| dist2(t.0, p) < t.1 + 1.1) {
                continue;
            }
            let z = c.floor(p);
            let room = c.top(p) - z - 0.9;
            let h = min(room, rng.range(3.2, 10.0));
            if h < 2.6 {
                continue;
            }
            if !green {
                // On a hard floor it stands in a tub that one can sit on.
                m.el(Kind::Furniture, "tree tub");
                m.lathe(c.skin.stripe.0, p.x, p.y, &[(0.85, z), (0.85, z + 0.45), (0.65, z + 0.45), (0.65, z + 0.36)], 20, 0.0, TAU, 0);
                m.lathe(Mat::Earth, p.x, p.y, &[(0.66, z + 0.36), (0.0, z + 0.38)], 20, 0.0, TAU, 0);
            }
            if sort == 2 && !autumn {
                slides::palm(m, p.x, p.y, z + if green { 0.0 } else { 0.36 }, min(h, 9.0), rng);
            } else {
                m.tree(p.x, p.y, z + if green { 0.0 } else { 0.36 }, h, sort as u8 % 2, rng);
            }
            m.frame = was;
            taken.push((p, 1.2));
            n += 1;
        }
        m.leaves = keep;
    }
    // Loose things, each somewhere it does not belong.
    let thick = d.get("thing.thick", match c.way { Way::Memory | Way::Stair | Way::Chute | Way::Out => 0.0, Way::Passage => 0.5, Way::Wood | Way::Flood => 0.35, _ => 1.2 });
    let area = (c.b[2] - c.b[0]) * (c.b[3] - c.b[1]) * 0.6;
    let most = slides::few((area * thick / 100.0 + rng.unit()) as usize, 26);
    let strong = [Mat::Coral, Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Violet, Mat::Lagoon, Mat::Blossom];
    let mut n = 0;
    paint.plain(m, me);
    for _ in 0..most * 24 {
        if n >= most {
            break;
        }
        let th = &THINGS[rng.below(THINGS.len())];
        // What sprays or hangs needs more than a floor.
        if matches!(th.zone, things::Zone::Splash) || th.name.contains("balloon") || th.name.contains("gulls") || th.name.contains("kites") || th.name.contains("life ring") {
            continue;
        }
        let p = p2(rng.range(c.b[0], c.b[2]), rng.range(c.b[1], c.b[3]));
        let edge = if c.galleries.is_empty() { th.r + 0.3 } else { RING + th.r + 0.3 };
        if c.inside(p) < edge || c.off_way(p) < th.r + 0.8 || c.pool(p) > -th.r - 0.2 || abs(c.floor(p)) > 0.05 || c.top(p) < th.high + 0.4 || taken.iter().any(|t| dist2(t.0, p) < t.1 + th.r + 0.35) || c.gates.iter().any(|g| dist2(g.at, p) < g.w / 2.0 + th.r + 1.0) {
            continue;
        }
        let w = c.world(p);
        let i = rng.below(7);
        things::put(m, th, p3(w.x, w.y, c.z + 0.01), rng.range(0.0, TAU), &[strong[i], strong[(i + 2) % 7], strong[(i + 5) % 7]], rng);
        m.frame = was;
        taken.push((p, th.r + 0.4));
        n += 1;
        told.loose += 1;
    }
}

// --------------------------------------------------------------- light

/// The light in the air of one space: at each point of a net, what falls on
/// a surface that looks each of six ways.
struct Glow {
    o: V3,
    g: V3,
    n: [usize; 3],
    v: Vec<[C3; 6]>,
    ok: Vec<bool>,
    mean: C3,
}

const SIX: [V3; 6] = [V3 { x: 1.0, y: 0.0, z: 0.0 }, V3 { x: -1.0, y: 0.0, z: 0.0 }, V3 { x: 0.0, y: 1.0, z: 0.0 }, V3 { x: 0.0, y: -1.0, z: 0.0 }, V3 { x: 0.0, y: 0.0, z: 1.0 }, V3 { x: 0.0, y: 0.0, z: -1.0 }];

impl Glow {
    fn new(c: &Cell) -> Glow {
        let low = -c.down - if c.basin.is_some() || c.way == Way::Flood { 1.0 } else { 0.0 };
        let wide = max(c.b[2] - c.b[0], c.b[3] - c.b[1]);
        let g = max(1.1, min(wide / 26.0, max(c.deep * 0.8, 1.3)));
        let nz = limit(ceil((c.h - low) / 1.5) + 1.0, 3.0, 11.0) as usize;
        let n = [ceil((c.b[2] - c.b[0]) / g) as usize + 1, ceil((c.b[3] - c.b[1]) / g) as usize + 1, nz];
        let gz = (c.h - low - 0.3) / (nz - 1) as f64;
        let count = n[0] * n[1] * n[2];
        let mut s = Glow { o: p3(c.b[0], c.b[1], low + 0.15), g: p3(g, g, gz), n, v: vec![[[0.0; 3]; 6]; count], ok: vec![false; count], mean: [0.0; 3] };
        for i in 0..count {
            let p = s.at(i);
            let q = p2(p.x, p.y);
            s.ok[i] = c.inside(q) > 0.12 && p.z < c.top(q) - 0.05 && (p.z > c.floor(q) || c.pool(q) > 0.0);
        }
        s
    }
    fn at(&self, i: usize) -> V3 {
        p3(self.o.x + (i % self.n[0]) as f64 * self.g.x, self.o.y + (i / self.n[0] % self.n[1]) as f64 * self.g.y, self.o.z + (i / self.n[0] / self.n[1]) as f64 * self.g.z)
    }
    /// The light on a surface at a point, by the points of the net round it.
    fn on(&self, p: V3, n: V3) -> C3 {
        let f = |v: f64, o: f64, g: f64, n: usize| limit((v - o) / g, 0.0, n as f64 - 1.001);
        let (x, y, z) = (f(p.x, self.o.x, self.g.x, self.n[0]), f(p.y, self.o.y, self.g.y, self.n[1]), f(p.z, self.o.z, self.g.z, self.n[2]));
        let (i, j, k) = (x as usize, y as usize, z as usize);
        let w = [n.x * n.x, n.y * n.y, n.z * n.z];
        let side = [if n.x > 0.0 { 0 } else { 1 }, if n.y > 0.0 { 2 } else { 3 }, if n.z > 0.0 { 4 } else { 5 }];
        let mut sum = [0.0; 3];
        let mut all = 1e-9;
        for q in 0..8 {
            let (a, b, c) = (q & 1, q >> 1 & 1, q >> 2);
            let t = (if a == 1 { x - i as f64 } else { 1.0 - x + i as f64 }) * (if b == 1 { y - j as f64 } else { 1.0 - y + j as f64 }) * (if c == 1 { z - k as f64 } else { 1.0 - z + k as f64 });
            let at = slides::few(i + a, self.n[0] - 1) + self.n[0] * (slides::few(j + b, self.n[1] - 1) + self.n[1] * slides::few(k + c, self.n[2] - 1));
            let t = if self.ok[at] { t } else { t * 0.02 };
            all += t;
            for e in 0..3 {
                for h in 0..3 {
                    sum[h] += t * w[e] * self.v[at][side[e]][h];
                }
            }
        }
        [sum[0] / all, sum[1] / all, sum[2] / all]
    }
    /// Points in a wall take over what the points beside them have.
    fn spread(&mut self) {
        let mut known = self.ok.clone();
        for _ in 0..3 {
            let was = known.clone();
            for i in 0..self.v.len() {
                if was[i] {
                    continue;
                }
                let (x, y, z) = (i % self.n[0], i / self.n[0] % self.n[1], i / self.n[0] / self.n[1]);
                let mut n = 0.0;
                let mut sum = [[0.0; 3]; 6];
                for d in SIX.iter() {
                    let (a, b, c) = (x as i64 + d.x as i64, y as i64 + d.y as i64, z as i64 + d.z as i64);
                    if a < 0 || b < 0 || c < 0 || a >= self.n[0] as i64 || b >= self.n[1] as i64 || c >= self.n[2] as i64 {
                        continue;
                    }
                    let j = a as usize + self.n[0] * (b as usize + self.n[1] * c as usize);
                    if was[j] {
                        n += 1.0;
                        for s in 0..6 {
                            for h in 0..3 {
                                sum[s][h] += self.v[j][s][h];
                            }
                        }
                    }
                }
                if n > 0.0 {
                    for s in 0..6 {
                        for h in 0..3 {
                            self.v[i][s][h] = sum[s][h] / n;
                        }
                    }
                    known[i] = true;
                }
            }
        }
    }
    fn average(&mut self) {
        let mut n = 1e-9;
        let mut s = [0.0; 3];
        for i in 0..self.v.len() {
            if self.ok[i] {
                n += 6.0;
                for e in 0..6 {
                    for h in 0..3 {
                        s[h] += self.v[i][e][h];
                    }
                }
            }
        }
        self.mean = [s[0] / n, s[1] / n, s[2] / n];
    }
    /// Adds what the lamps of the list give straight.
    fn shine(&mut self, c: &Cell, lamps: &[Lamp]) {
        // Very many lamps are gathered to fewer, each as strong as those it
        // stands for, so that the light stays even.
        let mut gap = 1.5;
        let mut near: Vec<Lamp> = Vec::new();
        if lamps.len() > 110 {
            loop {
                near.clear();
                for l in lamps.iter() {
                    match near.iter_mut().find(|o| o.sort == l.sort && len(sub(o.at, l.at)) < gap) {
                        Some(o) => {
                            let t = l.power / (o.power + l.power);
                            o.at = p3(lerp(o.at.x, l.at.x, t), lerp(o.at.y, l.at.y, t), o.at.z);
                            o.power += l.power;
                        }
                        None => near.push(Lamp { at: l.at, power: l.power, tint: l.tint, sort: l.sort, out: l.out }),
                    }
                }
                if near.len() <= 110 {
                    break;
                }
                gap *= 1.3;
            }
        }
        let lamps: &[Lamp] = if near.is_empty() { lamps } else { &near };
        let simple = c.form.add.len() == 1 && c.form.cut.is_empty() && matches!(c.form.add[0], Bit::Hull(_));
        for i in 0..self.v.len() {
            if !self.ok[i] {
                continue;
            }
            let p = self.at(i);
            for l in lamps.iter() {
                let e = sub(l.at, p);
                let q = dot(e, e) + 0.35 * self.g.x * self.g.x;
                let d = root(q);
                let u = mul(e, 1.0 / d);
                let k = match l.sort {
                    0 => max(u.z, 0.0),
                    1 => 0.5,
                    _ => max(-(u.x * l.out.x + u.y * l.out.y), 0.0),
                } * l.power / q;
                if k < 1e-5 {
                    continue;
                }
                if !simple || !c.galleries.is_empty() {
                    let n = limit(d / 1.0, 1.0, 26.0) as usize;
                    let seen = (1..=n).all(|s| {
                        let o = add(p, mul(e, (s as f64 - 0.5) / n as f64));
                        let v = c.inside(p2(o.x, o.y));
                        v > -0.05 && !(v < RING && !c.galleries.is_empty() && c.galleries.iter().any(|g| (p.z - g + 0.16) * (l.at.z - g + 0.16) < 0.0 && abs(o.z - g + 0.16) < abs(e.z) / n as f64 * 0.5 + 0.01))
                    });
                    if !seen {
                        continue;
                    }
                }
                for (s, a) in SIX.iter().enumerate() {
                    let f = k * max(dot(u, *a), 0.0);
                    for h in 0..3 {
                        self.v[i][s][h] += f * l.tint[h];
                    }
                }
            }
        }
    }
    /// Once round the room: every surface throws back some of what it gets.
    fn bounce(&self, c: &Cell, from: &Vec<[C3; 6]>) -> Vec<[C3; 6]> {
        let mut dirs: Vec<V3> = SIX.to_vec();
        for i in 0..8 {
            let q = |b: usize| if i >> b & 1 == 1 { 0.57735 } else { -0.57735 };
            dirs.push(p3(q(0), q(1), q(2)));
        }
        let colour = |co: &Coat| {
            let rgb = MATS.iter().find(|q| q.0 == co.0).map(|q| q.2).unwrap_or(0xcccccc);
            let f = |s: u32, h: usize| {
                let v = (rgb >> s & 255) as f64 / 255.0;
                limit(v * v * co.1[h], 0.02, 0.85)
            };
            [f(16, 0), f(8, 1), f(0, 2)]
        };
        let (floor, wall, top) = (if matches!(c.way, Way::Wood) { [0.16, 0.24, 0.07] } else { colour(&c.skin.floor) }, colour(&c.skin.wall), colour(&c.skin.top));
        let mut out = vec![[[0.0; 3]; 6]; from.len()];
        let step = max(self.g.x, 1.2);
        for i in 0..from.len() {
            if !self.ok[i] {
                continue;
            }
            let p = self.at(i);
            for d in dirs.iter() {
                let mut last = p;
                let mut what = 1;
                for s in 1..40 {
                    let q = add(p, mul(*d, s as f64 * step));
                    let v = p2(q.x, q.y);
                    if c.inside(v) <= 0.05 {
                        break;
                    }
                    if q.z > c.top(v) {
                        what = 2;
                        break;
                    }
                    if q.z < c.floor(v) - 0.05 {
                        what = 0;
                        break;
                    }
                    last = q;
                }
                let x = ((last.x - self.o.x) / self.g.x + 0.5) as usize;
                let y = ((last.y - self.o.y) / self.g.y + 0.5) as usize;
                let z = max((last.z - self.o.z) / self.g.z + 0.5, 0.0) as usize;
                let j = slides::few(x, self.n[0] - 1) + self.n[0] * (slides::few(y, self.n[1] - 1) + self.n[1] * slides::few(z, self.n[2] - 1));
                if !self.ok[j] {
                    continue;
                }
                let (side, alb) = match what {
                    0 => (4, floor),
                    2 => (5, top),
                    _ => (if abs(d.x) > abs(d.y) { if d.x > 0.0 { 1 } else { 0 } } else if d.y > 0.0 { 3 } else { 2 }, wall),
                };
                for (s, a) in SIX.iter().enumerate() {
                    let f = max(dot(*d, *a), 0.0) * 4.0 / 14.0;
                    if f > 0.0 {
                        for h in 0..3 {
                            out[i][s][h] += f * alb[h] * from[j][side][h];
                        }
                    }
                }
            }
        }
        out
    }
}

/// How much of the light that falls on it a place gives back, from 0 to 1.
fn pale(s: &Skin) -> f64 {
    max((gives(s.floor) + gives(s.wall) + gives(s.top)) / 3.0, 0.02)
}

/// The same for one surface: its material under its paint.
fn gives(q: (Mat, C3)) -> f64 {
    let c = MATS.iter().find(|m| m.0 == q.0).map(|m| m.2).unwrap_or(0xcccccc);
    let part = |k: u32| {
        let v = (c >> k & 255) as f64 / 255.0;
        v * v
    };
    (part(16) * q.1[0] + part(8) * q.1[1] + part(0) * q.1[2]) / 3.0
}

/// Its paint, made paler until the surface gives back so much. Never more
/// than four times: past that a stone would no longer look like stone.
fn washed(q: (Mat, C3), least: f64) -> C3 {
    let k = limit(least / max(gives(q), 0.01), 1.0, 4.0);
    [q.1[0] * k, q.1[1] * k, q.1[2] * k]
}

/// Lights every space, and writes to each corner of every triangle what
/// falls on it times its paint.
fn bake(m: &mut Model, cells: &Vec<Cell>, paint: &Paints, d: &Dials) {
    let mut glows: Vec<Glow> = Vec::new();
    for c in cells.iter() {
        let mut g = Glow::new(c);
        g.shine(c, &c.lamps);
        g.average();
        // Its lamps are as strong as the place wants to be bright.
        let is = (g.mean[0] + g.mean[1] + g.mean[2]) / 3.0;
        // Rock and concrete give back less light than tiles do, so they are
        // lit more: nearly all of the difference in a hall of slides, which
        // has to be bright, and a part of it where the dark is the mood.
        let park = c.way == Way::Slides;
        let lift = root(root(limit(0.70 / pale(&c.skin), 1.0, 5.0)));
        let lift = if park { lift * lift * lift } else { lift };
        let bright = if park { max(c.skin.bright, 0.75) } else { c.skin.bright };
        let want = bright * lift * d.get("light.bright", 100.0) / 100.0 * if c.dark { 0.26 } else { 1.0 };
        let k = if is > 1e-9 { want * 0.42 / is } else { 0.0 };
        for v in g.v.iter_mut() {
            for s in v.iter_mut() {
                for h in 0..3 {
                    s[h] *= k;
                }
            }
        }
        g.average();
        glows.push(g);
    }
    // Every door is a lamp to the room behind it.
    let means: Vec<C3> = glows.iter().map(|g| g.mean).collect();
    for (i, c) in cells.iter().enumerate() {
        let doors: Vec<Lamp> = c.gates.iter().map(|g| Lamp {
            at: p3(g.at.x - g.n.x * 0.1, g.at.y - g.n.y * 0.1, g.z + g.h * 0.55), power: g.w * g.h * 0.32, tint: means[g.to], sort: 2, out: p2(-g.n.x, -g.n.y),
        }).collect();
        let g = &mut glows[i];
        g.shine(c, &doors);
        let first = g.bounce(c, &g.v);
        let second = g.bounce(c, &first);
        for q in 0..g.v.len() {
            for s in 0..6 {
                for h in 0..3 {
                    // The second stands for all that follow it: more of them
                    // where the walls are pale.
                    g.v[q][s][h] += first[q][s][h] + if c.way == Way::Slides { 2.4 } else { 1.5 } * second[q][s][h] + 0.006;
                }
            }
        }
        g.spread();
    }
    let mut lit: Vec<Vec<u8>> = m.bufs.iter().map(|b| vec![0u8; b.pos.len()]).collect();
    let mut at = 0;
    for (e, el) in m.elems.iter().enumerate() {
        while at + 1 < paint.list.len() && paint.list[at + 1].0 <= e {
            at += 1;
        }
        let (_, cell, tint) = paint.list[at];
        let (c, g) = (&cells[cell], &glows[cell]);
        for r in el.ranges.iter() {
            let b = &m.bufs[r.mat];
            for v in r.start..r.start + r.count {
                let q = c.local(p2(b.pos[v * 3] as f64, b.pos[v * 3 + 1] as f64));
                let (nx, ny, nz) = (b.nrm[v * 4] as f64 / 127.0, b.nrm[v * 4 + 1] as f64 / 127.0, b.nrm[v * 4 + 2] as f64 / 127.0);
                let n = unit(p3(nx * c.c + ny * c.s, -nx * c.s + ny * c.c, nz));
                let p = p3(q.x + n.x * 0.3, q.y + n.y * 0.3, b.pos[v * 3 + 2] as f64 - c.z + n.z * 0.3);
                let l = if r.mat == Mat::Lamp as usize { [2.6, 2.6, 2.6] } else if el.name == "lit window" { [1.5, 1.5, 1.5] } else if el.name == "lit star" { [2.4, 2.4, 2.4] } else { g.on(p, n) };
                for h in 0..3 {
                    // Kept as its root, so that the dark has its steps too.
                    lit[r.mat][v * 3 + h] = (root(limit(l[h] * tint[h] / 4.0, 0.0, 1.0)) * 255.0) as u8;
                }
            }
        }
    }
    m.lit = lit;
}

// ------------------------------------------------------------ the whole

fn stand(m: &mut Model, name: &str, at: V3, to: V2) {
    let a = angle(at.x - to.x, to.y - at.y) * 180.0 / PI;
    m.fact(name, format!("{:.2} {:.2} {:.2} {:.1}", at.x, at.y, at.z, a));
}

/// Builds the whole of it. Returns the height of its highest ceiling.
pub fn build(m: &mut Model, floors: usize, size: f64, d: &Dials, rng: &mut Rng) -> f64 {
    let want = d.get("place.count", if floors > 0 { floors as f64 } else { 36.0 + rng.below(34) as f64 }) as usize;
    let half = 120.0 * size + want as f64;
    // A plan that people cannot leave soon enough is thrown away and drawn
    // again, which costs little before anything is built.
    let mut g = grow(want.max(2), half, -d.get("place.deep", 60.0), d, rng);
    for _ in 0..24 {
        if g.trapped == 0 {
            break;
        }
        let other = grow(want.max(2), half, -d.get("place.deep", 60.0), d, rng);
        if other.trapped < g.trapped {
            g = other;
        }
    }
    let mut cells = g.cells;
    m.lod = 0;
    // Every height at which a floor lies is a storey of its own.
    let mut levels: Vec<i64> = cells.iter().flat_map(|c| std::iter::once(c.z).chain(c.gates.iter().map(|g| c.z + g.z))).map(|z| (z * 100.0).round() as i64).collect();
    levels.sort();
    levels.dedup();
    for (i, l) in levels.iter().enumerate() {
        let next = if i + 1 < levels.len() { (levels[i + 1] - l) as f64 / 100.0 } else { STEP };
        m.storeys.push(Storey { level: *l as f64 / 100.0, height: next });
    }
    let level = |z: f64| levels.iter().position(|l| *l == (z * 100.0).round() as i64).unwrap_or(0) as i32;
    let on = |c: &Cell| level(c.z);

    // The houses of the villages: three that are built once and stand often.
    let mut homes: Vec<Nested> = Vec::new();
    if cells.iter().any(|c| c.way == Way::Village) {
        for i in 0..4 {
            let kind = ["house", "farmhouse", "house", "modern-villa"][rng.below(4)];
            if let Some(h) = house(&format!("kind={kind};floors={};width={};seed={}", 1 + rng.below(2), 8 + rng.below(6), 1 + rng.below(9000)), i == 0) {
                if h.high < 11.0 && max(h.half.x, h.half.y) < 11.0 {
                    homes.push(h);
                }
            }
        }
    }
    let mut paint = Paints { list: vec![(0, 0, W)] };
    let mut told = Told { rides: 0, long: 0.0, high: 0.0, houses: 0, loose: 0, eyes: Vec::new(), parks: Vec::new(), search: Vec::new() };
    let budget = 3_600_000 / cells.len().max(1);
    for i in 0..cells.len() {
        let mut one = Rng::new(rng.next());
        let begun = m.triangles();
        m.storey = on(&cells[i]);
        // Taken out while it is drawn, so that it may be changed.
        draw(m, &mut paint, i, &mut cells[i], &homes, d, &mut told, &mut one);
        if m.triangles() - begun > budget * 4 {
            m.leaves = m.leaves.min(200);
        }
    }
    m.close();
    m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };

    // What the plan says: rooms, and doors between them.
    let mut names: Vec<usize> = Vec::new();
    for c in cells.iter() {
        m.storey = on(c);
        let (a, b) = (c.world(p2(c.b[0], c.b[1])), c.world(p2(c.b[2], c.b[3])));
        let mid = mid_of(a, b);
        m.frame = Frame { x: mid.x, y: mid.y, z: 0.0, c: c.c, s: c.s };
        let (hx, hy) = ((c.b[2] - c.b[0]) / 2.0, (c.b[3] - c.b[1]) / 2.0);
        let s = m.space(&c.name, -hx, -hy, hx, hy, c.h, if matches!(c.way, Way::Passage | Way::Stair | Way::Chute | Way::Out) { 0.0 } else { 4.65 }, false);
        m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
        let t = trace(c.b, 1.6, &|p| c.inside(p));
        m.spaces[s].parts = t.tiles.iter().map(|t| t.iter().map(|p| c.world(*p)).collect()).collect();
        m.spaces[s].area = t.tiles.iter().map(|t| {
            let mut a = 0.0;
            for i in 0..t.len() {
                let (p, q) = (t[i], t[(i + 1) % t.len()]);
                a += (p.x * q.y - q.x * p.y) / 2.0;
            }
            a
        }).sum();
        m.spaces[s].exit = c.way == Way::Out;
        if let Some((q, n)) = c.street {
            let p = c.world(q);
            m.link(s, OUTSIDE, p.x, p.y, 1.6);
            let o = |u: f64| c.world(p2(q.x - n.y * u, q.y + n.x * u));
            m.line(2, o(-0.8), o(0.8), 0.2);
        }
        names.push(s);
        for (p, q) in t.edge.iter() {
            // The wall, without what the doors take out of it.
            let l = along(*p, *q);
            let mut left = vec![(0.0, l.l)];
            for g in c.gates.iter() {
                let t = p2(-g.n.y, g.n.x);
                let (a, e) = ((p.x - g.at.x) * t.x + (p.y - g.at.y) * t.y, (q.x - g.at.x) * t.x + (q.y - g.at.y) * t.y);
                let off = (mid_of(*p, *q).x - g.at.x) * g.n.x + (mid_of(*p, *q).y - g.at.y) * g.n.y;
                if abs(off) > 0.8 || abs(a - e) < 1e-6 {
                    continue;
                }
                let (u, v) = ((-g.w / 2.0 - a) / (e - a) * l.l, (g.w / 2.0 - a) / (e - a) * l.l);
                let (u, v) = (min(u, v), max(u, v));
                left = left.iter().flat_map(|k: &(f64, f64)| [(k.0, min(k.1, u)), (max(k.0, v), k.1)]).filter(|k| k.1 - k.0 > 0.02).collect();
            }
            for k in left {
                m.line(0, c.world(l.flat(k.0, 0.0)), c.world(l.flat(k.1, 0.0)), 0.2);
            }
        }
    }
    for (i, c) in cells.iter().enumerate() {
        for g in c.gates.iter() {
            m.storey = on(c);
            let o = |u: f64, v: f64| c.world(p2(g.at.x - g.n.y * u + g.n.x * v, g.at.y + g.n.x * u + g.n.y * v));
            let side = |u: f64| c.meets(g.at, g.n, u * 0.999).unwrap_or(0.0);
            let (e0, e1) = (o(-g.w / 2.0, side(-g.w / 2.0)), o(g.w / 2.0, side(g.w / 2.0)));
            m.line(4, e0, e1, 0.2);
            if g.to < i {
                continue;
            }
            if g.deep < 0.42 {
                let p = o(0.0, g.deep);
                m.link(names[i], names[g.to], p.x, p.y, g.w);
                continue;
            }
            // A longer way through is a small room of its own, on the storey
            // that its floor lies at.
            let there = &cells[g.to];
            let h = &there.gates[g.mate];
            m.storey = level(c.z + g.z);
            let mid = o(0.0, g.deep);
            let across = c.turn(p2(-g.n.y, g.n.x));
            m.frame = Frame { x: mid.x, y: mid.y, z: 0.0, c: across.x, s: across.y };
            let s = m.space("passage", -g.w / 2.0, -g.deep + 0.1, g.w / 2.0, g.deep - 0.1, g.h, 0.0, false);
            m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
            for u in [-g.w / 2.0, g.w / 2.0] {
                m.line(0, o(u, 0.0), o(u, 2.0 * g.deep), 0.2);
            }
            m.line(4, o(-g.w / 2.0, 0.0), o(g.w / 2.0, 0.0), 0.2);
            m.line(4, o(-g.w / 2.0, 2.0 * g.deep), o(g.w / 2.0, 2.0 * g.deep), 0.2);
            let p = o(0.0, 0.02);
            let q = there.world(p2(h.at.x + h.n.x * 0.02, h.at.y + h.n.y * 0.02));
            m.link(names[i], s, p.x, p.y, g.w);
            m.link(s, names[g.to], q.x, q.y, g.w);
        }
    }
    bake(m, &cells, &paint, d);

    // ---- what it says about itself --------------------------------------
    let mut kinds: Vec<(String, usize)> = Vec::new();
    let mut outs = 0;
    let mut plans: Vec<(&str, usize)> = Vec::new();
    for c in cells.iter() {
        if c.way == Way::Out {
            outs += 1;
            continue;
        }
        match kinds.iter_mut().find(|k| k.0 == c.name) {
            Some(k) => k.1 += 1,
            None => kinds.push((c.name.clone(), 1)),
        }
        match plans.iter_mut().find(|k| k.0 == c.form.name) {
            Some(k) => k.1 += 1,
            None => plans.push((c.form.name, 1)),
        }
    }
    kinds.sort_by(|a, b| b.1.cmp(&a.1));
    plans.sort_by(|a, b| b.1.cmp(&a.1));
    let low = cells.iter().fold(0.0, |v: f64, c| min(v, c.z - c.down));
    let top = cells.iter().fold(0.0, |v: f64, c| max(v, c.z + c.h));
    let area: f64 = names.iter().map(|s| m.spaces[*s].area).sum();
    m.fact("Lit from within", "1".to_string());
    m.fact("Within", format!("{} spaces, {:.0} m2 of floor, {:.0} m from the lowest floor to the highest ceiling, {} doors, {} of them on ways round; {} places tried", cells.len(), area, top - low, cells.iter().map(|c| c.gates.len()).sum::<usize>() / 2, g.loops, g.tried));
    m.fact("Places", kinds.iter().map(|k| format!("{} {}", k.1, k.0)).collect::<Vec<String>>().join(", "));
    m.fact("Plans", plans.iter().map(|k| format!("{} {}", k.1, k.0)).collect::<Vec<String>>().join(", "));
    m.fact("Slides", format!("{} slides, the longest {:.0} m, from up to {:.0} m", told.rides, told.long, told.high));
    for (i, p) in told.parks.iter().enumerate() {
        m.fact(&format!("Park {}", i + 1), p.clone());
        m.fact(&format!("Park {} search", i + 1), told.search[i].clone());
    }
    for (name, at, to) in told.eyes.iter() {
        stand(m, name, *at, *to);
    }
    if g.trapped > 0 {
        m.fact("Too far from a way out", format!("{} spaces, after 25 plans", g.trapped));
    }
    m.fact("Ways out", format!("{outs} stairs to the street, and the door of the first hallway"));
    m.fact("In them", format!("{} houses and {} loose things", told.houses, told.loose));
    m.fact("Set by the rules", d.say());

    // Places to stand: the first hallway, then one in each kind.
    let c = &cells[0];
    let l = c.b[2] - 1.6;
    let (p, q) = (c.world(p2(-l, 0.0)), c.world(p2(l, 0.0)));
    stand(m, "The first hallway", p3(p.x, p.y, c.z + 1.62), q);
    m.fact("View", format!("{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},76", p.x, p.y, c.z + 1.62, q.x, q.y, c.z + 1.5));
    let mut order: Vec<usize> = (1..cells.len()).collect();
    order.sort_by(|a, b| m.spaces[names[*b]].area.partial_cmp(&m.spaces[names[*a]].area).unwrap());
    let mut seen: Vec<String> = Vec::new();
    let mut n = 0;
    for c in order.iter().map(|i| &cells[*i]) {
        if seen.contains(&c.name) {
            continue;
        }
        seen.push(c.name.clone());
        // In the door one comes in by, looking at the middle of it.
        let g = &c.gates[0];
        // Where a wall bends away from its door, on until one is inside.
        let mut on = 1.1;
        while on < 14.0 && c.inside(p2(g.at.x - g.n.x * on, g.at.y - g.n.y * on)) < 0.6 {
            on += 0.4;
        }
        let into = p2(g.at.x - g.n.x * on, g.at.y - g.n.y * on);
        let far = match c.way {
            Way::Stair => p2(-g.at.x, 0.0),
            Way::Chute => c.path[if dist2(g.at, c.path[0]) < 1.0 { 9 } else { c.path.len() - 10 }],
            _ => c.mid,
        };
        let (p, q) = (c.world(into), c.world(far));
        stand(m, &format!("In the {}", c.name), p3(p.x, p.y, c.z + g.z + 1.62), q);
        if !matches!(c.way, Way::Passage | Way::Stair | Way::Chute | Way::Out) {
            n += 1;
            stand(m, &format!("Place {n}"), p3(p.x, p.y, c.z + g.z + 1.62), q);
        }
    }
    top
}
