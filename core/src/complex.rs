//! The complex: one huge building of many levels, where nothing of the plan
//! is drawn beforehand.
//!
//! Every step is a rule that takes what the step before it left:
//!
//! 1. An outline is grown from a few simple shapes that are joined, cut and
//!    mirrored, and each level takes it narrower, wider or turned.
//! 2. Halls are cut through some of the levels, each a shape of its own that
//!    widens upward, so that every level looks down into it. A hall under
//!    other levels is only cut as wide as a truss can carry them.
//! 3. Stairs are placed where people are far from one, until nobody has
//!    further to walk than the code allows, measured along the floor.
//! 4. Corridors find their own way between stairs and halls.
//! 5. What is left over is divided into rooms, and every room gets a door.
//! 6. Each room is given a memory: see `memory.rs`.
//! 7. Slides start from the upper galleries and bridges and look for a line
//!    down through the halls, between everything that stands there.

use crate::dials::Dials;
use crate::flume;
use crate::kit::*;
use crate::math::*;
use crate::memory::{self, KINDS};
use crate::model::*;
use crate::slides::{self, abs, Claim};
use crate::things::{self, Zone, THINGS};

// ------------------------------------------------------------- the shapes

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort {
    Block,
    Disc,
    Poly,
    Star,
    Ring,
    Pill,
}

/// One simple shape. How far a point lies inside it is all that is asked.
#[derive(Clone, Copy)]
struct Part {
    sort: Sort,
    at: V2,
    turn: f64,
    a: f64,
    b: f64,
    n: f64,
    wave: f64,
    phase: f64,
    cut: bool,
}

fn turned(p: V2, a: f64) -> V2 {
    let (c, s) = (cos(a), sin(a));
    p2(p.x * c - p.y * s, p.x * s + p.y * c)
}

impl Part {
    fn inside(&self, p: V2) -> f64 {
        let q = turned(p2(p.x - self.at.x, p.y - self.at.y), -self.turn);
        let r = root(q.x * q.x + q.y * q.y);
        // The angle from the middle of the nearest side, for shapes of n sides.
        let w = TAU / max(self.n, 1.0);
        let t = if r < 1e-9 { 0.0 } else { angle(q.y, q.x) };
        let u = t - w * (t / w + 0.5).floor();
        match self.sort {
            Sort::Block => {
                let k = self.wave * min(self.a, self.b);
                let (x, y) = (abs(q.x) - self.a + k, abs(q.y) - self.b + k);
                let (px, py) = (max(x, 0.0), max(y, 0.0));
                k - root(px * px + py * py) - min(max(x, y), 0.0)
            }
            Sort::Disc => self.a * (1.0 + self.wave * 0.16 * sin(self.n * t + self.phase)) - r,
            Sort::Poly => self.a * cos(w / 2.0) - r * cos(u),
            Sort::Star => (lerp(self.a, self.b, smooth(abs(u) / (w / 2.0))) - r) * 0.8,
            Sort::Ring => self.b - abs(r - self.a),
            Sort::Pill => {
                let x = max(abs(q.x) - self.a, 0.0);
                self.b - root(x * x + q.y * q.y)
            }
        }
    }
}

#[derive(Clone)]
struct Shape {
    parts: Vec<Part>,
    /// The same all round so many times, and each part mirrored.
    fold: usize,
    soft: f64,
    size: f64,
    at: V2,
    turn: f64,
    /// Half the sides of the land it has to stay on, whatever its form asks for.
    lot: Option<V2>,
}

impl Shape {
    fn inside(&self, p: V2) -> f64 {
        let mut q = turned(p2((p.x - self.at.x) / self.size, (p.y - self.at.y) / self.size), -self.turn);
        if self.fold > 1 {
            let r = root(q.x * q.x + q.y * q.y);
            let w = TAU / self.fold as f64;
            let t = if r < 1e-9 { 0.0 } else { angle(q.y, q.x) };
            let u = abs(t - w * (t / w + 0.5).floor());
            q = p2(r * cos(u), r * sin(u));
        }
        let mut v = -1.0e3;
        for s in self.parts.iter().filter(|s| !s.cut) {
            let d = s.inside(q);
            let h = if self.soft > 0.0 { max(self.soft - abs(v - d), 0.0) / self.soft } else { 0.0 };
            v = max(v, d) + h * h * self.soft * 0.25;
        }
        for s in self.parts.iter().filter(|s| s.cut) {
            v = min(v, -s.inside(q));
        }
        match self.lot {
            Some(l) => min(v * self.size, min(l.x - abs(p.x), l.y - abs(p.y))),
            None => v * self.size,
        }
    }
}

fn some_part(rng: &mut Rng, big: f64) -> Part {
    let sort = [Sort::Block, Sort::Block, Sort::Disc, Sort::Poly, Sort::Star, Sort::Pill, Sort::Disc, Sort::Poly][rng.below(8)];
    let n = match sort {
        Sort::Star => 4.0 + rng.below(6) as f64,
        Sort::Disc => 2.0 + rng.below(5) as f64,
        _ => 3.0 + rng.below(6) as f64,
    };
    let a = big * rng.range(0.55, 1.0);
    let b = match sort {
        Sort::Block => a * rng.range(0.42, 1.0),
        Sort::Star => a * rng.range(0.5, 0.78),
        Sort::Pill => big * rng.range(0.26, 0.5),
        _ => a,
    };
    let wave = match sort {
        Sort::Block => [0.0, 0.0, 0.3, 0.7][rng.below(4)],
        _ => rng.range(0.0, 1.0),
    };
    Part { sort, at: p2(0.0, 0.0), turn: rng.below(8) as f64 * PI / 8.0, a, b, n, wave, phase: rng.range(0.0, TAU), cut: false }
}

/// Measured on a coarse net: the whole of it, and the part that stays when a
/// strip is taken off all round, must each be one piece.
fn one_piece(s: &Shape) -> bool {
    let n = 72usize;
    let at = |i: usize| (i as f64 / n as f64 - 0.5) * 6.8;
    let mut good = true;
    for skin in [0.0, 0.17] {
        let ok: Vec<bool> = (0..n * n).map(|k| s.inside(p2(at(k % n), at(k / n))) > skin).collect();
        let total = ok.iter().filter(|v| **v).count();
        let mut seen = vec![false; n * n];
        let Some(first) = ok.iter().position(|v| *v) else {
            good = false;
            break;
        };
        let mut stack = vec![first];
        seen[first] = true;
        let mut found = 0;
        while let Some(k) = stack.pop() {
            found += 1;
            let (i, j) = (k % n, k / n);
            if i == 0 || j == 0 || i == n - 1 || j == n - 1 {
                good = false;
                continue;
            }
            for q in [k - 1, k + 1, k - n, k + n] {
                if ok[q] && !seen[q] {
                    seen[q] = true;
                    stack.push(q);
                }
            }
        }
        if found < total || total < 60 {
            good = false;
        }
    }
    good
}

/// Grows an outline. It has to hang together, with no neck thinner than a
/// building needs, or another one is grown.
fn outline(rng: &mut Rng) -> Shape {
    for _ in 0..60 {
        let fold = [1, 1, 1, 2, 2, 3, 4, 5, 6][rng.below(9)];
        let mut parts = Vec::new();
        let n = if fold > 1 { 1 + rng.below(3) } else { 1 + rng.below(5) };
        let mut last = p2(0.0, 0.0);
        for i in 0..n {
            let k = if i == 0 { 1.0 } else { rng.range(0.4, 0.9) };
            let mut s = some_part(rng, k);
            if i > 0 {
                let t = if fold > 1 { rng.range(0.0, PI / fold as f64) } else { rng.below(12) as f64 * TAU / 12.0 };
                let d = rng.range(0.6, 1.15);
                s.at = if fold > 1 { p2(d * cos(t), d * sin(t)) } else { p2(last.x + d * cos(t), last.y + d * sin(t)) };
                if fold == 1 && rng.chance(0.6) {
                    last = s.at;
                }
            }
            parts.push(s);
        }
        if rng.chance(0.22) {
            // One long body bent round an open middle.
            parts.push(Part { sort: Sort::Ring, a: rng.range(0.9, 1.3), b: rng.range(0.34, 0.5), ..parts[0] });
        }
        if rng.chance(0.3) {
            let k = rng.range(0.22, 0.36);
            let mut c = some_part(rng, k);
            let t = rng.range(0.0, TAU);
            let d = if fold > 1 || rng.chance(0.4) { 0.0 } else { rng.range(0.3, 1.2) };
            c.at = p2(d * cos(t), d * sin(t));
            c.cut = true;
            parts.push(c);
        }
        let s = Shape { parts, fold, soft: [0.0, 0.0, 0.25, 0.6][rng.below(4)], size: 1.0, at: p2(0.0, 0.0), turn: rng.range(0.0, TAU), lot: None };
        let good = one_piece(&s);
        if good {
            return s;
        }
    }
    Shape { parts: vec![Part { sort: Sort::Block, at: p2(0.0, 0.0), turn: 0.0, a: 1.0, b: 0.7, n: 4.0, wave: 0.2, phase: 0.0, cut: false }], fold: 1, soft: 0.0, size: 1.0, at: p2(0.0, 0.0), turn: 0.3, lot: None }
}

// ---------------------------------------------------------- the parts of it

/// A hall cut through the levels `b` to `t`. On `b` it has its floor.
struct Hole {
    shape: Shape,
    b: usize,
    t: usize,
    grow: f64,
    /// Depth of the trusses over it, or 0 where it has a roof of glass.
    truss: f64,
    /// The opening on its highest level, in the floor of the hall that stands
    /// on top of it. Who comes down there lands on that floor, or goes on
    /// through the opening to the next one.
    mouth: Option<Shape>,
    /// The hall that stands right under it.
    under: Option<usize>,
}

impl Hole {
    fn at(&self, k: usize, p: V2) -> f64 {
        if k < self.b || k > self.t {
            return -1.0e3;
        }
        let v = self.shape.inside(p) + self.grow * (k - self.b) as f64;
        match &self.mouth {
            Some(s) if k == self.t => min(v - 1.5, s.inside(p)),
            _ => v,
        }
    }
    /// The trusses that reach in from the edge of the hall to its opening and
    /// carry the floor of the park above: the tip of each and its root.
    fn ring(&self) -> Vec<(V2, V2)> {
        let Some(s) = &self.mouth else { return Vec::new() };
        let n = max(8.0, ceil(TAU * max(self.shape.inside(s.at), s.size + 1.0) / 6.0)) as usize;
        (0..n).map(|i| {
            let t = s.turn + i as f64 / n as f64 * TAU;
            let mut r = 0.5;
            while s.inside(p2(s.at.x + r * cos(t), s.at.y + r * sin(t))) > -1.0 && r < 90.0 {
                r += 0.1;
            }
            let p = p2(s.at.x + r * cos(t), s.at.y + r * sin(t));
            while self.shape.inside(p2(s.at.x + r * cos(t), s.at.y + r * sin(t))) + self.grow * (self.t - self.b) as f64 > -0.4 && r < 90.0 {
                r += 0.2;
            }
            (p, p2(s.at.x + r * cos(t), s.at.y + r * sin(t)))
        }).collect()
    }
}

/// A stair and a lift in one shaft. Its door is on the side of local minus y.
#[derive(Clone, Copy)]
struct Core {
    at: V2,
    turn: f64,
    /// The highest level it serves: a stair under a terrace ends there.
    top: usize,
}
const HW: f64 = 2.5;
const HD: f64 = 3.1;

impl Core {
    fn spot(&self, x: f64, y: f64) -> V2 {
        let q = turned(p2(x, y), self.turn);
        p2(self.at.x + q.x, self.at.y + q.y)
    }
    fn inside(&self, p: V2) -> f64 {
        let q = turned(p2(p.x - self.at.x, p.y - self.at.y), -self.turn);
        min(HW - abs(q.x), HD - abs(q.y))
    }
    fn door(&self) -> V2 {
        self.spot(0.0, -HD - 1.5)
    }
}

struct Level {
    z: f64,
    h: f64,
    out: Shape,
    /// Middle lines of the corridors, with their widths.
    paths: Vec<(Vec<V2>, f64)>,
    bridges: Vec<(V2, V2, f64)>,
    sites: Vec<(V2, f64)>,
    turn: f64,
    long: f64,
    ways: Vec<V2>,
}

struct Plan {
    levels: Vec<Level>,
    holes: Vec<Hole>,
    cores: Vec<Core>,
    /// Width of the gallery round a hall.
    gal: f64,
    half: f64,
}

/// One point with how far it is inside: the level, a hole, a stair, a
/// corridor and the floor of a hall.
type Spot = [f64; 7];
const OUT: usize = 2;
const HOLE: usize = 3;
const CORE: usize = 4;
const CORR: usize = 5;
const BASIN: usize = 6;

const NONE: i32 = -1;
const AIR: i32 = -2;
const WAY: i32 = -3;
const HALL: i32 = -4;
const SHAFT: i32 = -5;
const MIX: i32 = -9;

fn from_line(p: V2, a: V2, b: V2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
    dist2(p, p2(a.x + dx * t, a.y + dy * t))
}

impl Plan {
    fn hole(&self, k: usize, p: V2) -> f64 {
        let mut v = -1.0e3;
        for h in self.holes.iter() {
            if h.b < k && k <= h.t {
                v = max(v, h.at(k, p));
            }
        }
        for (a, b, w) in self.levels[k].bridges.iter() {
            v = min(v, from_line(p, *a, *b) - w / 2.0);
        }
        v
    }
    fn basin(&self, k: usize, p: V2) -> f64 {
        self.holes.iter().filter(|h| h.b == k).fold(-1.0e3, |v, h| max(v, h.at(k, p)))
    }
    fn core(&self, k: usize, p: V2) -> f64 {
        self.cores.iter().filter(|c| c.top >= k).fold(-1.0e3, |v, c| max(v, c.inside(p)))
    }
    fn corr(&self, k: usize, p: V2) -> f64 {
        let mut v = -1.0e3;
        for h in self.holes.iter() {
            v = max(v, self.gal + h.at(k, p));
        }
        for (l, w) in self.levels[k].paths.iter() {
            for i in 1..l.len() {
                v = max(v, w / 2.0 - from_line(p, l[i - 1], l[i]));
            }
        }
        for (a, b, w) in self.levels[k].bridges.iter() {
            v = max(v, w / 2.0 + 0.5 - from_line(p, *a, *b));
        }
        v
    }
    fn spot(&self, k: usize, p: V2) -> Spot {
        [p.x, p.y, self.levels[k].out.inside(p), self.hole(k, p), self.core(k, p), self.corr(k, p), self.basin(k, p)]
    }
    /// How far a site is, in the measure of this level. The difference of two
    /// of them is a straight line, so walls are straight.
    fn far(&self, k: usize, s: usize, x: f64, y: f64) -> f64 {
        let l = &self.levels[k];
        let (q, w) = l.sites[s];
        let d = turned(p2(x - q.x, y - q.y), -l.turn);
        d.x * d.x / (l.long * l.long) + d.y * d.y * l.long * l.long - w
    }
    fn site(&self, k: usize, x: f64, y: f64) -> usize {
        let mut best = (1.0e12, 0);
        for s in 0..self.levels[k].sites.len() {
            let d = self.far(k, s, x, y);
            if d < best.0 {
                best = (d, s);
            }
        }
        best.1
    }
    fn code(&self, k: usize, p: V2) -> i32 {
        let f = self.spot(k, p);
        if f[OUT] <= 0.0 {
            NONE
        } else if f[HOLE] > 0.0 {
            AIR
        } else if f[CORE] > 0.0 {
            SHAFT
        } else if f[BASIN] > 0.0 {
            HALL
        } else if f[CORR] > 0.0 || self.levels[k].sites.is_empty() {
            WAY
        } else {
            self.site(k, p.x, p.y) as i32
        }
    }
    /// The floor that lies under a point of a hall.
    fn ground(&self, h: usize, p: V2) -> f64 {
        let h = &self.holes[h];
        let mut z = self.levels[h.b].z;
        for k in h.b + 1..=h.t {
            if k == h.t && h.mouth.is_some() {
                continue;
            }
            if h.at(k, p) <= 0.0 {
                z = self.levels[k].z;
            }
        }
        z
    }
    /// How far a point is on the floor of a hall, away from its walls and
    /// from the opening to the hall below.
    fn floor_in(&self, h: usize, p: V2) -> f64 {
        let h = &self.holes[h];
        let v = h.at(h.b, p);
        match h.under.and_then(|u| self.holes[u].mouth.as_ref()) {
            Some(s) => min(v, -s.inside(p)),
            None => v,
        }
    }
    fn top(&self) -> f64 {
        let l = &self.levels[self.levels.len() - 1];
        l.z + l.h
    }
}

// ------------------------------------------------------- one level on a net

const CELL: f64 = 1.3;

/// A piece of floor, and what it belongs to.
struct Piece {
    code: i32,
    ring: Vec<V2>,
}

struct Seg {
    a: V2,
    b: V2,
    /// What lies left and right of it, as places in the plan.
    l: i32,
    r: i32,
}

struct Room {
    area: f64,
    cells: Vec<usize>,
    /// The largest rectangle found in it: middle, turn, half sizes.
    at: V2,
    turn: f64,
    half: V2,
    doors: Vec<usize>,
    kind: usize,
    /// It lies open to the corridor, as a corner of it.
    niche: bool,
    /// A corner that no corridor reaches: closed, for pipes and ducts.
    shut: bool,
}

#[derive(Clone, Copy)]
struct Door {
    at: V2,
    a: usize,
    /// The other room, or WAY.
    b: i32,
    w: f64,
}

struct Net {
    n: usize,
    /// What a whole cell belongs to, or MIX.
    whole: Vec<i32>,
    pieces: Vec<(usize, Piece)>,
    rooms: Vec<Room>,
    walls: Vec<Seg>,
    /// Walls along corridors: left is the room.
    fronts: Vec<Seg>,
    skin: Vec<Seg>,
    edges: Vec<Seg>,
    doors: Vec<Door>,
    /// Longest walk to a stair, and where it starts.
    far: (f64, V2),
    /// Cells of rooms and of corridors that no stair can be reached from.
    stuck: (usize, usize),
    lost: usize,
    way_area: f64,
    hall_area: f64,
}

fn clip(ring: &Vec<Spot>, val: &dyn Fn(&Spot) -> f64) -> Vec<Spot> {
    let mut out: Vec<Spot> = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (va, vb) = (val(&a), val(&b));
        if va >= 0.0 {
            out.push(a);
        }
        if (va >= 0.0) != (vb >= 0.0) {
            let t = va / (va - vb);
            let mut c = a;
            for j in 0..7 {
                c[j] = lerp(a[j], b[j], t);
            }
            out.push(c);
        }
    }
    if out.len() < 3 {
        out.clear();
    }
    out
}

/// The line through a triangle where a value is nought.
fn cross_line(t: &[Spot; 3], val: &dyn Fn(&Spot) -> f64) -> Option<(Spot, Spot)> {
    let mut hit: Vec<Spot> = Vec::new();
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let (va, vb) = (val(&a), val(&b));
        if (va >= 0.0) != (vb >= 0.0) {
            let u = va / (va - vb);
            let mut c = a;
            for j in 0..7 {
                c[j] = lerp(a[j], b[j], u);
            }
            hit.push(c);
        }
    }
    if hit.len() == 2 { Some((hit[0], hit[1])) } else { None }
}

fn clip_line(s: (Spot, Spot), val: &dyn Fn(&Spot) -> f64) -> Option<(Spot, Spot)> {
    let (va, vb) = (val(&s.0), val(&s.1));
    if va < 0.0 && vb < 0.0 {
        return None;
    }
    if va >= 0.0 && vb >= 0.0 {
        return Some(s);
    }
    let t = va / (va - vb);
    let mut c = s.0;
    for j in 0..7 {
        c[j] = lerp(s.0[j], s.1[j], t);
    }
    Some(if va >= 0.0 { (s.0, c) } else { (c, s.1) })
}

/// What is left of a line when a round hole is taken out of it.
fn without(a: V2, b: V2, q: V2, r: f64) -> Vec<(V2, V2)> {
    let l = dist2(a, b);
    if l < 1e-6 {
        return Vec::new();
    }
    let (dx, dy) = ((b.x - a.x) / l, (b.y - a.y) / l);
    let u = (q.x - a.x) * dx + (q.y - a.y) * dy;
    let off = dist2(q, p2(a.x + dx * u, a.y + dy * u));
    if off >= r {
        return vec![(a, b)];
    }
    let w = root(r * r - off * off);
    let at = |t: f64| p2(a.x + dx * t, a.y + dy * t);
    let mut v = Vec::new();
    if u - w > 0.02 {
        v.push((a, at(min(u - w, l))));
    }
    if u + w < l - 0.02 {
        v.push((at(max(u + w, 0.0)), b));
    }
    v
}

fn all_without(a: V2, b: V2, holes: &[(V2, f64)]) -> Vec<(V2, V2)> {
    let mut v = vec![(a, b)];
    for (q, r) in holes.iter() {
        if from_line(*q, a, b) < *r {
            v = v.iter().flat_map(|s| without(s.0, s.1, *q, *r)).collect();
        }
    }
    v
}

impl Net {
    fn cell(&self, half: f64, p: V2) -> usize {
        let at = |v: f64| limit((v + half) / CELL, 0.0, self.n as f64 - 1.0) as usize;
        at(p.y) * self.n + at(p.x)
    }
    /// The floor of every room in convex pieces, and last that of the
    /// corridors: whole cells of a row are one piece.
    fn parts(&self, pl: &Plan, of: &Vec<Vec<(i32, i32)>>) -> Vec<Vec<Vec<V2>>> {
        let mut v: Vec<Vec<Vec<V2>>> = vec![Vec::new(); self.rooms.len() + 1];
        let way = self.rooms.len();
        let id = |c: usize, code: i32| -> usize {
            if code == WAY || code == HALL {
                return way;
            }
            if code < 0 {
                return usize::MAX;
            }
            match of[c].iter().find(|f| f.0 == code).map(|f| f.1) {
                Some(r) if r >= 0 => if self.rooms[r as usize].shut { usize::MAX } else if self.rooms[r as usize].niche { way } else { r as usize },
                _ => way,
            }
        };
        let xy = |i: usize, j: usize| p2(-pl.half + i as f64 * CELL, -pl.half + j as f64 * CELL);
        for j in 0..self.n {
            let mut run = (0, usize::MAX);
            for i in 0..=self.n {
                let here = if i < self.n { id(j * self.n + i, self.whole[j * self.n + i]) } else { usize::MAX };
                if here != run.1 {
                    if run.1 != usize::MAX {
                        v[run.1].push(vec![xy(run.0, j), xy(i, j), xy(i, j + 1), xy(run.0, j + 1)]);
                    }
                    run = (i, here);
                }
            }
        }
        for (c, p) in self.pieces.iter() {
            let r = id(*c, p.code);
            if r != usize::MAX {
                v[r].push(p.ring.clone());
            }
        }
        v
    }
}

/// The part of a polygon where a value is not less than nothing.
fn halved(ring: &Vec<V2>, val: &dyn Fn(&V2) -> f64) -> Vec<V2> {
    let mut out = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (u, v) = (val(&a), val(&b));
        if u >= 0.0 {
            out.push(a);
        }
        if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) {
            let t = u / (u - v);
            out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
        }
    }
    out
}

/// The room, or the corridor, that a point lies in.
fn place(pl: &Plan, k: usize, net: &Net, of: &Vec<Vec<(i32, i32)>>, p: V2) -> i32 {
    let c = pl.code(k, p);
    if c < 0 {
        return c;
    }
    let i = net.cell(pl.half, p);
    for q in [i, i + 1, i.wrapping_sub(1), i + net.n, i.wrapping_sub(net.n)] {
        if q < of.len() {
            if let Some(f) = of[q].iter().find(|f| f.0 == c) {
                return f.1;
            }
        }
    }
    NONE
}

/// Divides one level. `posts` are the columns, which no door may stand at.
fn divide(pl: &Plan, k: usize, posts: &Vec<V2>, rng: &mut Rng) -> (Net, Vec<Vec<(i32, i32)>>) {
    let n = ceil(2.0 * pl.half / CELL) as usize;
    let xy = |i: usize, j: usize| p2(-pl.half + i as f64 * CELL, -pl.half + j as f64 * CELL);
    let mut f: Vec<Spot> = Vec::with_capacity((n + 1) * (n + 1));
    for j in 0..=n {
        for i in 0..=n {
            f.push(pl.spot(k, xy(i, j)));
        }
    }
    let mut net = Net { n, whole: vec![NONE; n * n], pieces: Vec::new(), rooms: Vec::new(), walls: Vec::new(), fronts: Vec::new(), skin: Vec::new(), edges: Vec::new(), doors: Vec::new(), far: (0.0, p2(0.0, 0.0)), stuck: (0, 0), lost: 0, way_area: 0.0, hall_area: 0.0 };
    let none = pl.levels[k].sites.is_empty();
    let mut lines: Vec<(u8, V2, V2, i32, i32)> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let c = j * n + i;
            let q = [f[j * (n + 1) + i], f[j * (n + 1) + i + 1], f[(j + 1) * (n + 1) + i + 1], f[(j + 1) * (n + 1) + i]];
            if q.iter().all(|p| p[OUT] < 0.0) {
                continue;
            }
            let same = |w: usize| q.iter().all(|p| p[w] > 0.0) || q.iter().all(|p| p[w] <= 0.0);
            if same(OUT) && same(HOLE) && same(CORE) && same(CORR) && same(BASIN) {
                let p = q[0];
                let code = if p[HOLE] > 0.0 {
                    AIR
                } else if p[CORE] > 0.0 {
                    SHAFT
                } else if p[BASIN] > 0.0 {
                    HALL
                } else if p[CORR] > 0.0 || none {
                    WAY
                } else {
                    let s: Vec<usize> = q.iter().map(|p| pl.site(k, p[0], p[1])).collect();
                    if s.iter().all(|v| *v == s[0]) { s[0] as i32 } else { MIX }
                };
                net.whole[c] = code;
                if code != MIX {
                    continue;
                }
            }
            net.whole[c] = MIX;
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let mut ring = clip(&t.to_vec(), &|p| p[OUT]);
                ring = clip(&ring, &|p| -p[HOLE]);
                ring = clip(&ring, &|p| -p[CORE]);
                let flat = |r: &Vec<Spot>| r.iter().map(|p| p2(p[0], p[1])).collect::<Vec<V2>>();
                let hall = clip(&ring, &|p| p[BASIN]);
                if !hall.is_empty() {
                    net.pieces.push((c, Piece { code: HALL, ring: flat(&hall) }));
                }
                ring = clip(&ring, &|p| -p[BASIN]);
                let way = if none { ring.clone() } else { clip(&ring, &|p| p[CORR]) };
                if !way.is_empty() {
                    net.pieces.push((c, Piece { code: WAY, ring: flat(&way) }));
                }
                ring = if none { Vec::new() } else { clip(&ring, &|p| -p[CORR]) };
                // The sites that can own a part of this triangle.
                let mut near: Vec<usize> = Vec::new();
                for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5), (0.33, 0.33)] {
                    let x = t[0][0] + (t[1][0] - t[0][0]) * u + (t[2][0] - t[0][0]) * v;
                    let y = t[0][1] + (t[1][1] - t[0][1]) * u + (t[2][1] - t[0][1]) * v;
                    if !none {
                        let s = pl.site(k, x, y);
                        if !near.contains(&s) {
                            near.push(s);
                        }
                    }
                }
                if !ring.is_empty() {
                    for s in near.iter() {
                        let mut mine = ring.clone();
                        for o in near.iter() {
                            if o != s {
                                mine = clip(&mine, &|p| pl.far(k, *o, p[0], p[1]) - pl.far(k, *s, p[0], p[1]));
                            }
                        }
                        if !mine.is_empty() {
                            net.pieces.push((c, Piece { code: *s as i32, ring: flat(&mine) }));
                        }
                    }
                }
                // The lines between them.
                let v = |s: &Spot| p2(s[0], s[1]);
                if let Some(s) = cross_line(&t, &|p| p[OUT]).and_then(|s| clip_line(s, &|p| -p[HOLE])) {
                    lines.push((0, v(&s.0), v(&s.1), 0, 0));
                }
                if let Some(s) = cross_line(&t, &|p| p[HOLE]).and_then(|s| clip_line(s, &|p| p[OUT])) {
                    lines.push((1, v(&s.0), v(&s.1), 0, 0));
                }
                if !none {
                    let clean = |s: (Spot, Spot)| clip_line(s, &|p| p[OUT]).and_then(|s| clip_line(s, &|p| -p[HOLE])).and_then(|s| clip_line(s, &|p| -p[CORE])).and_then(|s| clip_line(s, &|p| -p[BASIN]));
                    if let Some(s) = cross_line(&t, &|p| p[CORR]).and_then(clean) {
                        lines.push((2, v(&s.0), v(&s.1), 0, 0));
                    }
                    for (x, s) in near.iter().enumerate() {
                        for o in near.iter().skip(x + 1) {
                            let mut l = cross_line(&t, &|p| pl.far(k, *o, p[0], p[1]) - pl.far(k, *s, p[0], p[1])).and_then(clean).and_then(|l| clip_line(l, &|p| -p[CORR]));
                            for w in near.iter() {
                                if w != o && w != s {
                                    l = l.and_then(|l| clip_line(l, &|p| pl.far(k, *w, p[0], p[1]) - pl.far(k, *s, p[0], p[1])));
                                }
                            }
                            if let Some(l) = l {
                                lines.push((3, v(&l.0), v(&l.1), *s as i32, *o as i32));
                            }
                        }
                    }
                }
            }
        }
    }
    // A site may lie on both sides of a corridor: every part is a room.
    let mut of: Vec<Vec<(i32, i32)>> = vec![Vec::new(); n * n];
    let mut size: Vec<Vec<f64>> = vec![Vec::new(); n * n];
    let area = |r: &Vec<V2>| {
        let mut s = 0.0;
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            s += (a.x * b.y - b.x * a.y) / 2.0;
        }
        abs(s)
    };
    for c in 0..n * n {
        match net.whole[c] {
            WAY => net.way_area += CELL * CELL,
            HALL => net.hall_area += CELL * CELL,
            s if s >= 0 => {
                of[c].push((s, NONE));
                size[c].push(CELL * CELL);
            }
            _ => {}
        }
    }
    for (c, p) in net.pieces.iter() {
        let s = area(&p.ring);
        if p.code == WAY {
            net.way_area += s;
        } else if p.code == HALL {
            net.hall_area += s;
        } else if let Some(i) = of[*c].iter().position(|f| f.0 == p.code) {
            size[*c][i] += s;
        } else {
            of[*c].push((p.code, NONE));
            size[*c].push(s);
        }
    }
    for c in 0..n * n {
        for e in 0..of[c].len() {
            if of[c][e].1 != NONE || size[c][e] < 0.12 {
                continue;
            }
            let code = of[c][e].0;
            let id = net.rooms.len() as i32;
            let mut room = Room { area: 0.0, cells: Vec::new(), at: p2(0.0, 0.0), turn: 0.0, half: p2(0.0, 0.0), doors: Vec::new(), kind: 0, niche: false, shut: false };
            of[c][e].1 = id;
            let mut stack = vec![c];
            while let Some(q) = stack.pop() {
                let i = of[q].iter().position(|f| f.0 == code).unwrap();
                room.area += size[q][i];
                room.cells.push(q);
                for o in [q + 1, q.wrapping_sub(1), q + n, q.wrapping_sub(n)] {
                    if o < n * n {
                        if let Some(i) = of[o].iter().position(|f| f.0 == code && f.1 == NONE) {
                            if size[o][i] >= 0.12 {
                                of[o][i].1 = id;
                                stack.push(o);
                            }
                        }
                    }
                }
            }
            net.rooms.push(room);
        }
    }
    // Slivers that were left out belong to the same room as their neighbour.
    for _ in 0..3 {
        for c in 0..n * n {
            for e in 0..of[c].len() {
                if of[c][e].1 != NONE {
                    continue;
                }
                let code = of[c][e].0;
                let near = [c + 1, c.wrapping_sub(1), c + n, c.wrapping_sub(n), c + n + 1, c + n - 1, c.wrapping_sub(n + 1), c.wrapping_sub(n - 1)];
                if let Some(id) = near.iter().filter(|o| **o < n * n).find_map(|o| of[*o].iter().find(|f| f.0 == code && f.1 != NONE).map(|f| f.1)) {
                    of[c][e].1 = id;
                    net.rooms[id as usize].area += size[c][e];
                    net.rooms[id as usize].cells.push(c);
                }
            }
        }
    }
    // Too small for a room, or too thin: a corner of the corridor.
    for r in net.rooms.iter_mut() {
        let full = r.cells.iter().filter(|c| net.whole[**c] >= 0).count();
        r.niche = r.area < 17.0 || full < 3;
    }
    let mid = |a: V2, b: V2| p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    for (sort, a, b, s, o) in lines {
        if dist2(a, b) < 1e-4 {
            continue;
        }
        let g = along(a, b);
        let q = mid(a, b);
        let side = |v: f64| place(pl, k, &net, &of, p2(q.x + g.dy * v, q.y - g.dx * v));
        match sort {
            0 => {
                // Drawn with the inside on its left.
                let l = side(-0.12);
                let left = pl.levels[k].out.inside(p2(q.x - g.dy * 0.05, q.y + g.dx * 0.05)) > 0.0;
                net.skin.push(if left { Seg { a, b, l, r: NONE } } else { Seg { a: b, b: a, l: side(0.12), r: NONE } });
            }
            1 => {
                let left = pl.hole(k, p2(q.x - g.dy * 0.05, q.y + g.dx * 0.05)) < 0.0;
                net.edges.push(if left { Seg { a, b, l: WAY, r: AIR } } else { Seg { a: b, b: a, l: WAY, r: AIR } });
            }
            2 => {
                let left = pl.corr(k, p2(q.x - g.dy * 0.05, q.y + g.dx * 0.05)) < 0.0;
                let (l, s) = if left { (side(-0.15), (a, b)) } else { (side(0.15), (b, a)) };
                if l >= 0 && !net.rooms[l as usize].niche {
                    net.fronts.push(Seg { a: s.0, b: s.1, l, r: WAY });
                }
            }
            _ => {
                let c = net.cell(pl.half, q);
                let id = |code: i32| of[c].iter().find(|f| f.0 == code).map(|f| f.1).unwrap_or(NONE);
                let (l, r) = (id(s), id(o));
                if l < 0 || r < 0 {
                    continue;
                }
                match (net.rooms[l as usize].niche, net.rooms[r as usize].niche) {
                    (true, true) => {}
                    (true, false) => net.fronts.push(Seg { a, b, l: r, r: WAY }),
                    (false, true) => net.fronts.push(Seg { a, b, l, r: WAY }),
                    _ => net.walls.push(Seg { a, b, l, r }),
                }
            }
        }
    }
    // The short bits of one wall are joined into one long wall.
    let mut long: Vec<Seg> = Vec::new();
    let mut left: Vec<Seg> = std::mem::take(&mut net.walls);
    while let Some(first) = left.pop() {
        let (lo, hi) = (few_i(first.l, first.r), many_i(first.l, first.r));
        let g = along(first.a, first.b);
        let mut bits = vec![(0.0, g.l)];
        left.retain(|s| {
            if few_i(s.l, s.r) != lo || many_i(s.l, s.r) != hi {
                return true;
            }
            let at = |p: V2| ((p.x - g.o.x) * g.dx + (p.y - g.o.y) * g.dy, (p.x - g.o.x) * g.dy - (p.y - g.o.y) * g.dx);
            let (p, q) = (at(s.a), at(s.b));
            if abs(p.1) > 0.02 || abs(q.1) > 0.02 {
                return true;
            }
            bits.push((min(p.0, q.0), max(p.0, q.0)));
            false
        });
        bits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut run = bits[0];
        for b in bits.iter().skip(1) {
            if b.0 < run.1 + 0.03 {
                run.1 = max(run.1, b.1);
            } else {
                long.push(Seg { a: g.flat(run.0, 0.0), b: g.flat(run.1, 0.0), l: lo, r: hi });
                run = *b;
            }
        }
        long.push(Seg { a: g.flat(run.0, 0.0), b: g.flat(run.1, 0.0), l: lo, r: hi });
    }
    net.walls = long;
    // A corner that no corridor reaches is closed and left to the pipes and
    // the ducts, and nobody is given a door to it.
    let centre = |c: usize| p2(-pl.half + (c % n) as f64 * CELL + CELL / 2.0, -pl.half + (c / n) as f64 * CELL + CELL / 2.0);
    let flat: Vec<i32> = (0..n * n).map(|c| if net.whole[c] == NONE { NONE } else { place(pl, k, &net, &of, centre(c)) }).collect();
    let mut wet = vec![false; n * n];
    let mut stack: Vec<usize> = pl.cores.iter().filter(|c| c.top >= k).map(|c| net.cell(pl.half, c.door())).collect();
    for c in stack.iter() {
        wet[*c] = true;
    }
    while let Some(c) = stack.pop() {
        for o in [c + 1, c.wrapping_sub(1), c + n, c.wrapping_sub(n)] {
            if o < n * n && !wet[o] && (flat[o] == WAY || flat[o] == HALL || (flat[o] >= 0 && net.rooms[flat[o] as usize].niche)) {
                wet[o] = true;
                stack.push(o);
            }
        }
    }
    for r in 0..net.rooms.len() {
        net.rooms[r].shut = net.rooms[r].niche && !net.rooms[r].cells.iter().any(|c| wet[*c]);
    }
    for i in 0..net.fronts.len() {
        let (a, b) = (net.fronts[i].a, net.fronts[i].b);
        let g = along(a, b);
        let near = [0.9, -0.9].iter().any(|v| {
            let q = g.flat(g.l / 2.0, *v);
            let c = net.cell(pl.half, q);
            wet[c]
        });
        if !near {
            net.fronts[i].r = SHAFT;
        }
    }
    // Doors. Each room opens on the corridor where the wall is longest and
    // no corner, no stair and no column is near; a large one has two.
    let ends: Vec<Vec<V2>> = (0..net.rooms.len() as i32).map(|r| net.walls.iter().filter(|w| w.l == r || w.r == r).flat_map(|w| [w.a, w.b]).collect()).collect();
    let mut doors: Vec<Door> = Vec::new();
    let clear = |q: V2, r: usize| {
        let mut d = 9.0;
        for e in ends[r].iter() {
            d = min(d, dist2(*e, q));
        }
        for p in posts.iter() {
            d = min(d, dist2(*p, q) - 0.85);
        }
        d = min(d, abs(pl.core(k, q)) + 0.2);
        min(d, pl.levels[k].out.inside(q))
    };
    for r in 0..net.rooms.len() {
        if net.rooms[r].niche {
            continue;
        }
        let mut spots: Vec<(f64, V2)> = Vec::new();
        let run: f64 = net.fronts.iter().filter(|s| s.l == r as i32).map(|s| dist2(s.a, s.b)).sum();
        for s in net.fronts.iter().filter(|s| s.l == r as i32 && s.r != SHAFT) {
            let q = mid(s.a, s.b);
            // The corridor itself has to be there, not a closed corner.
            let g = along(s.a, s.b);
            let there = [0.6, -0.6].iter().any(|v| {
                let c = net.cell(pl.half, g.flat(g.l / 2.0, *v));
                wet[c]
            });
            let there = there && [0.45, -0.45].iter().any(|v| {
                let c = place(pl, k, &net, &of, g.flat(g.l / 2.0, *v));
                c == WAY || c == HALL || (c >= 0 && c as usize != r && net.rooms[c as usize].niche && !net.rooms[c as usize].shut)
            });
            if there {
                spots.push((clear(q, r), q));
            }
        }
        let want = if net.rooms[r].area > 90.0 { 2 } else { 1 };
        for d in 0..want {
            let before: Vec<V2> = doors.iter().filter(|e| e.a == r).map(|e| e.at).collect();
            let mut best = (0.0, p2(0.0, 0.0), 0.0);
            for (c, q) in spots.iter() {
                let apart = before.iter().fold(30.0, |v: f64, b| min(v, dist2(*b, *q)));
                if d > 0 && apart < 4.5 {
                    continue;
                }
                let score = min(*c, 3.0) + if d > 0 { apart * 0.2 } else { 0.0 } + rng.range(0.0, 0.8);
                if *c > 0.85 && score > best.0 {
                    best = (score, *q, *c);
                }
            }
            if best.0 > 0.0 {
                let wide = min(2.0 * best.2 - 0.5, min(run * 0.5, 5.0));
                let w = if d == 0 && wide > 2.4 && rng.chance(0.6) { rng.range(2.0, wide) } else { limit(wide, 1.1, 1.9) };
                doors.push(Door { at: best.1, a: r, b: WAY, w });
            }
        }
    }
    // Rooms with no corridor beside them open into a neighbour.
    let mut open: Vec<bool> = (0..net.rooms.len()).map(|r| doors.iter().any(|d| d.a == r)).collect();
    loop {
        let mut best: Option<(f64, Door)> = None;
        for w in net.walls.iter() {
            let (l, r) = (w.l as usize, w.r as usize);
            if open[l] == open[r] {
                continue;
            }
            let (shut, to) = if open[l] { (r, l) } else { (l, r) };
            let g = along(w.a, w.b);
            for i in 1..8 {
                let q = g.flat(g.l * i as f64 / 8.0, 0.0);
                let c = min(clear(q, shut), clear(q, to));
                if c > 0.75 && best.as_ref().map(|b| c > b.0).unwrap_or(true) {
                    best = Some((c, Door { at: q, a: shut, b: to as i32, w: limit(2.0 * c - 0.5, 1.0, 2.6) }));
                }
            }
        }
        let Some((_, d)) = best else { break };
        open[d.a] = true;
        doors.push(d);
    }
    net.lost = (0..net.rooms.len()).filter(|r| !net.rooms[*r].niche && !open[*r]).count();
    // A second way out of a room at the back, or just a short cut.
    for w in 0..net.walls.len() {
        let (l, r) = (net.walls[w].l as usize, net.walls[w].r as usize);
        let g = along(net.walls[w].a, net.walls[w].b);
        let q = g.flat(g.l / 2.0, 0.0);
        let alone = |r: usize| net.rooms[r].area > 90.0 && doors.iter().filter(|d| d.a == r || d.b == r as i32).count() < 2;
        if (alone(l) || alone(r)) && g.l > 2.6 && min(clear(q, l), clear(q, r)) > 0.8 && !doors.iter().any(|d| dist2(d.at, q) < 3.0) {
            doors.push(Door { at: q, a: l, b: r as i32, w: 1.1 });
        } else if g.l > 6.0 && rng.chance(0.22) && min(clear(q, l), clear(q, r)) > 1.6 && !doors.iter().any(|d| dist2(d.at, q) < 3.0) {
            doors.push(Door { at: q, a: l, b: r as i32, w: 1.6 });
        }
    }
    for (i, d) in doors.iter().enumerate() {
        net.rooms[d.a].doors.push(i);
        if d.b >= 0 {
            net.rooms[d.b as usize].doors.push(i);
        }
    }
    // How far everybody has to walk, measured over the floor itself.
    let here: Vec<i32> = (0..n * n).map(|c| {
        let r = flat[c];
        if r >= 0 && net.rooms[r as usize].shut {
            return NONE;
        }
        if r == HALL || (r >= 0 && net.rooms[r as usize].niche) { WAY } else { r }
    }).collect();
    let mut dist = vec![1.0e9; n * n];
    let mut heap: std::collections::BTreeSet<(u64, usize)> = std::collections::BTreeSet::new();
    for c in pl.cores.iter().filter(|c| c.top >= k) {
        let i = net.cell(pl.half, c.door());
        dist[i] = 1.4;
        heap.insert((1400, i));
    }
    if k == 0 {
        for q in pl.levels[0].ways.iter() {
            for c in 0..n * n {
                if here[c] == WAY && dist2(centre(c), *q) < 1.8 {
                    dist[c] = min(dist[c], 1.8);
                    heap.insert((1800, c));
                }
            }
        }
    }
    while let Some((d, c)) = heap.pop_first() {
        if d as f64 / 1000.0 > dist[c] + 0.01 {
            continue;
        }
        let (i, j) = (c % n, c / n);
        for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            let (x, y) = (i as i32 + dx, j as i32 + dy);
            if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 {
                continue;
            }
            let o = y as usize * n + x as usize;
            if here[o] == NONE || here[o] == AIR || here[o] == SHAFT {
                continue;
            }
            if here[o] != here[c] && here[c] != SHAFT {
                let q = mid(centre(c), centre(o));
                let through = doors.iter().any(|d| {
                    let (a, b) = (d.a as i32, d.b);
                    ((a == here[o] && b == here[c]) || (b == here[o] && a == here[c])) && dist2(d.at, q) < max(d.w * 0.5, CELL * 1.1)
                });
                if !through {
                    continue;
                }
            }
            let step = CELL * if dx != 0 && dy != 0 { 1.4142 } else { 1.0 };
            let v = d as f64 / 1000.0 + step;
            if v < dist[o] - 0.002 {
                dist[o] = v;
                heap.insert(((v * 1000.0) as u64, o));
            }
        }
    }
    for c in 0..n * n {
        if here[c] == WAY || here[c] >= 0 {
            if dist[c] > 1.0e8 {
                // A cell of its own at the edge of a wall is not a place.
                let alone = [c + 1, c.wrapping_sub(1), c + n, c.wrapping_sub(n)].iter().filter(|o| **o < n * n && here[**o] == here[c]).count() < 2;
                if !alone {
                    if here[c] >= 0 { net.stuck.0 += 1 } else { net.stuck.1 += 1 }
                    net.far = (max(net.far.0, 999.0), centre(c));
                }
            } else if dist[c] > net.far.0 {
                net.far = (dist[c], centre(c));
            }
        }
    }
    net.doors = doors;
    (net, of)
}

fn few_i(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}
fn many_i(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

// ---------------------------------------------------------- the plan is made

/// Finds a way over the floor of a level for a corridor.
fn route(pl: &Plan, k: usize, from: V2, to: V2, wind: f64, seed: u64) -> Option<Vec<V2>> {
    let c = 2.0;
    let n = ceil(2.0 * pl.half / c) as usize;
    let at = |i: usize| p2(-pl.half + (i % n) as f64 * c + c / 2.0, -pl.half + (i / n) as f64 * c + c / 2.0);
    let cell = |p: V2| {
        let v = |x: f64| limit((x + pl.half) / c, 0.0, n as f64 - 1.0) as usize;
        v(p.y) * n + v(p.x)
    };
    let free = |p: V2| pl.levels[k].out.inside(p) > 2.2 && pl.core(k, p) < -1.3 && pl.hole(k, p) < 0.0;
    let (s, e) = (cell(from), cell(to));
    let ok: Vec<bool> = (0..n * n).map(|i| free(at(i)) || i == s || i == e).collect();
    let mut dist = vec![1.0e9; n * n];
    let mut prev = vec![usize::MAX; n * n];
    let mut heap: std::collections::BTreeSet<(u64, usize)> = std::collections::BTreeSet::new();
    dist[s] = 0.0;
    heap.insert((0, s));
    while let Some((d, i)) = heap.pop_first() {
        if i == e {
            break;
        }
        if d as f64 / 1000.0 > dist[i] + 0.01 {
            continue;
        }
        let (x, y) = ((i % n) as i32, (i / n) as i32);
        for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            let (u, v) = (x + dx, y + dy);
            if u < 0 || v < 0 || u >= n as i32 || v >= n as i32 {
                continue;
            }
            let o = v as usize * n + u as usize;
            if !ok[o] {
                continue;
            }
            let q = at(o);
            let step = c * if dx != 0 && dy != 0 { 1.4142 } else { 1.0 } * (1.0 + wind * noise(q.x / 9.0, q.y / 9.0, seed));
            let w = dist[i] + step;
            if w < dist[o] - 0.002 {
                dist[o] = w;
                prev[o] = i;
                heap.insert(((w * 1000.0) as u64, o));
            }
        }
    }
    if dist[e] > 1.0e8 {
        return None;
    }
    let mut line = vec![to];
    let mut i = prev[e];
    while i != usize::MAX && i != s {
        line.push(at(i));
        i = prev[i];
    }
    line.push(from);
    line.reverse();
    // Pulled tight, so that it runs straight wherever it can.
    let sight = |a: V2, b: V2| {
        let m = ceil(dist2(a, b) / 0.8) as usize;
        (0..=m).all(|i| {
            let t = i as f64 / max(m as f64, 1.0);
            let p = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
            dist2(p, from) < 2.5 || dist2(p, to) < 2.5 || free(p)
        })
    };
    let mut out = vec![line[0]];
    let mut i = 0;
    let reach = if wind > 0.5 { 7 } else { 400 };
    while i < line.len() - 1 {
        let mut j = slides::few(line.len() - 1, i + reach);
        while j > i + 1 && !sight(line[i], line[j]) {
            j -= 1;
        }
        out.push(line[j]);
        i = j;
    }
    Some(out)
}

/// What a truss over a hall needs: kilonewtons a metre, the depth and the
/// area of one chord in square metres.
fn chord(span: f64, deep: f64, levels: f64, apart: f64) -> f64 {
    let w = (1.35 * 8.0 + 1.5 * 5.0) * levels * apart;
    w * span * span / 8.0 / (0.92 * deep * 355.0e3)
}

/// How far, how fast and where to the levels sway.
fn set_sway(d: &Dials, rng: &mut Rng) -> (f64, f64, f64) {
    let far = if rng.chance(0.65) { rng.range(1.5, 5.0) } else { 0.0 };
    (d.get("level.sway", far), rng.range(0.7, 2.4), rng.range(0.0, TAU))
}

fn plan(size: f64, floors: usize, d: &Dials, rng: &mut Rng) -> Plan {
    // A hall needs a level to look down from, so two are the least.
    let count = if floors > 0 { floors.max(2) } else { 3 + rng.below(8) };
    // The more levels, the less each needs to hold.
    // Never less than a hall for slides with a ring of rooms around it, and
    // not more in all than one house can bring out of its doors.
    let area = size * size * min(4600.0 * f64::powf(2.0, rng.range(0.0, 1.6)), 64000.0 / count as f64);
    let area = d.get("level.area", area);
    let measure = |b: &Shape| {
        let (mut sum, mut deep) = (0.0, 0.0);
        for j in 0..120 {
            for i in 0..120 {
                let v = b.inside(p2((i as f64 / 119.0 - 0.5) * 6.8, (j as f64 / 119.0 - 0.5) * 6.8));
                if v > 0.0 {
                    sum += 6.8 * 6.8 / (119.0 * 119.0);
                    deep = max(deep, v);
                }
            }
        }
        (sum, deep)
    };
    // Somewhere it has to be wide enough for the great hall and the rooms
    // round it, however long its arms are.
    let mut base = outline(rng);
    let mut sum = measure(&base);
    // And not so round that it is only a drum: a disc has 0.56, and what has
    // arms, bays and courts has less.
    let off = |v: (f64, f64)| {
        let q = v.1 / root(max(v.0, 0.01));
        max(0.34 - q, 0.0) + max(q - 0.46, 0.0)
    };
    for _ in 0..40 {
        if off(sum) <= 0.0 {
            break;
        }
        let b = outline(rng);
        let v = measure(&b);
        if off(v) < off(sum) {
            base = b;
            sum = v;
        }
    }
    let (sum, broad) = sum;
    base.size = root(area / max(sum, 0.2));
    // A slide needs a hall of some thirty metres, and the hall a ring of rooms.
    let broadest = if d.asked("hall.wide") { d.get("hall.wide", 0.0) / 0.74 } else if d.asked("level.area") { 0.0 } else { 22.5 * root(size) };
    base.size = max(base.size, broadest / max(broad, 0.05));
    // The land that there is: the building is grown until it fills it, and
    // cut straight where it meets the border.
    if d.asked("site.wide") || d.asked("site.deep") {
        let (w, l) = (d.get("site.wide", d.get("site.deep", 60.0)) / 2.0, d.get("site.deep", d.get("site.wide", 60.0)) / 2.0);
        base.lot = Some(p2(w, l));
        if !d.asked("level.area") {
            base.size = 1.1 * root(w * l * 4.0 / max(sum, 0.2));
        }
    }
    // How it changes on the way up.
    let way = rng.below(6);
    let slope = rng.range(0.04, 0.12);
    let less = d.get("level.less", 100.0 * match way { 1 | 2 => slope, 3 => -0.028, _ => 0.0 }) / 100.0;
    // Many levels are each a little narrower than the one below, or the top
    // ones would have no floor left.
    let less = if count > 12 && !d.asked("level.less") { 0.15 / count as f64 } else { less };
    let way = if count > 12 || d.asked("level.less") { 1 } else { way };
    // The same holds for how it turns and leans: small steps add up over sixty
    // levels until no hall could pass through them, and no column either.
    let calm = min(1.0, 10.0 / count as f64);
    let twist = if rng.chance(0.4) { rng.range(-0.13, 0.13) * calm } else { 0.0 };
    let twist = d.get("level.twist", twist * 180.0 / PI) * PI / 180.0;
    // What a tower leans by is lost from the width of its shaft on both sides.
    let lean = if count > 12 { calm * 0.3 } else { calm };
    let drift = p2(rng.range(-2.0, 2.0) * lean, rng.range(-2.0, 2.0) * lean);
    // The levels are pushed out over each other, now to one side and now to
    // the other, so that each has a roof for the next and shade from it.
    let mut sway = set_sway(d, rng);
    if count > 12 && !d.asked("level.sway") {
        sway.0 *= 0.3;
    }
    let mut levels: Vec<Level> = Vec::new();
    let mut z = 0.0;
    // One level is taller than the rest. In a low house it is the first, or no
    // slide would have the six metres that the lowest of them falls.
    let tall = if count < 4 { 0 } else { rng.below(count) };
    let common = d.get("level.height", rng.range(4.6, 6.4));
    let even = d.get("limbs.even", 12.0) / 100.0;
    // Each limb of the house has its own height, and may begin above the
    // ground, so that one walks in under it. That is what makes a tower, a
    // stair of terraces or a gate out of one and the same plan.
    let solid: Vec<usize> = (0..base.parts.len()).filter(|i| !base.parts[*i].cut).collect();
    let main = solid[rng.below(solid.len())];
    let limbs: Vec<(usize, usize)> = (0..base.parts.len()).map(|i| {
        if i == main || base.parts[i].cut && rng.chance(0.5) || rng.chance(even) {
            return (0, count);
        }
        if rng.chance(0.22) && count > 3 {
            (1 + rng.below(2), count - rng.below(count / 2))
        } else {
            (0, 1 + rng.below(count))
        }
    }).collect();
    for k in 0..count {
        let u = k as f64;
        let mut out = base.clone();
        out.parts = (0..base.parts.len()).filter(|i| limbs[*i].0 <= k && k < limbs[*i].1).map(|i| base.parts[i]).collect();
        if !one_piece(&out) {
            out.parts = base.parts.clone();
        }
        out.size *= match way {
            0 => 1.0,
            1 | 2 => limit(1.0 - less * u, 0.5, 1.6),
            3 => 1.0 + 0.028 * u,
            4 => 1.0 + 0.16 * sin(PI * u / max(count as f64 - 1.0, 1.0)) - 0.04 * u,
            _ => rng.range(0.84, 1.08),
        };
        out.turn += twist * u;
        let a = sway.2 + sway.1 * u;
        out.at = p2(sway.0 * cos(a), sway.0 * sin(a));
        if way != 0 {
            out.at = p2(out.at.x + drift.x * u * 0.5, out.at.y + drift.y * u * 0.5);
        }
        let h = if k == tall { rng.range(6.8, 9.0) } else { common * rng.range(0.9, 1.15) };
        // One flight up and one down climbs 4.6 m at the most with the longest
        // stair that fits its shaft; just above that, two turns of the stair
        // would leave too little room for the head.
        let h = if h > 4.55 && h < 5.2 { if h < 4.875 { 4.55 } else { 5.2 } } else { h };
        levels.push(Level { z, h, out, paths: Vec::new(), bridges: Vec::new(), sites: Vec::new(), turn: 0.0, long: 1.0, ways: Vec::new() });
        z += h;
    }
    // The shaft that goes through all levels of a tower is as wide as slides
    // need to turn in: where it is not, every level is made wider.
    if count > 12 && !d.asked("level.area") && !d.asked("site.wide") && !d.asked("site.deep") {
        let mut shaft: f64 = 1.0;
        let far = ceil(base.size * 1.7) as i32;
        for i in -far..=far {
            for j in -far..=far {
                let p = p2(i as f64 * 2.0, j as f64 * 2.0);
                shaft = max(shaft, levels.iter().fold(1.0e9, |v: f64, l| min(v, l.out.inside(p))));
            }
        }
        let k = limit(24.0 / shaft, 1.0, 1.35);
        for l in levels.iter_mut() {
            l.out.size *= k;
        }
        base.size *= k;
    }
    let mut half = 10.0;
    for i in 0..160 {
        let p = p2((i % 2) as f64, 0.0);
        let _ = p;
        let t = i as f64 / 160.0 * TAU;
        let mut r = base.size * 4.6;
        while r > half {
            if levels.iter().any(|l| l.out.inside(p2(r * cos(t), r * sin(t))) > -1.0) {
                half = r;
                break;
            }
            r -= 1.0;
        }
    }
    let mut pl = Plan { levels, holes: Vec::new(), cores: Vec::new(), gal: d.get("hall.gallery", rng.range(3.0, 4.6)), half: half + 2.5 };
    // A house without a hall, or with halls that leave no room for two
    // stairs, is thrown away and thought out again.
    for _ in 0..24 {
        halls(&mut pl, d, rng);
        stairs(&mut pl, 2 + (area / 1500.0) as usize, rng);
        if !pl.holes.is_empty() && pl.cores.len() >= 2 {
            break;
        }
        pl.holes.clear();
        pl.cores.clear();
        for l in pl.levels.iter_mut() {
            l.bridges.clear();
        }
    }
    pl
}

/// Cuts the halls through the levels.
fn halls(pl: &mut Plan, d: &Dials, rng: &mut Rng) {
    let count = pl.levels.len();
    let want = d.get("hall.count", (1 + rng.below(3) + (pl.half / 34.0) as usize) as f64) as usize;
    let step = 2.0;
    let n = ceil(2.0 * pl.half / step) as usize;
    let grid: Vec<V2> = (0..n * n).map(|i| p2(-pl.half + (i % n) as f64 * step, -pl.half + (i / n) as f64 * step)).collect();
    // The great hall is as wide as its slides ask for: the longest turn of a
    // flume has nine metres of radius, and there are the flume itself, the
    // masts and a second line beside it. In a small house it is half of it.
    // In a tower it stands where all levels are wide, not only the lowest, as
    // no truss carries dozens of floors over it.
    let tower = count > 12;
    let most = grid.iter().fold(0.0, |v: f64, p| max(v, if tower { pl.levels.iter().fold(1.0e9, |u: f64, l| min(u, l.out.inside(*p))) } else { pl.levels[0].out.inside(*p) }));
    // The further down, the wider: each gallery steps out over the one below
    // it, no further than a raking column can hold it.
    let step_in = d.get("hall.step", 0.8);
    let set_steps = if d.asked("hall.step") { [step_in; 5] } else if count > 12 { [0.0; 5] } else { [0.0, 0.0, 0.5, 0.8, 1.2] };
    // Or it leaves the middle and half of the width, so that a second hall
    // beside it is wide enough for slides as well.
    let twin = !tower && want > 1 && most > 26.0 && rng.chance(0.45);
    let great = min(d.get("hall.wide", min(25.0, if tower { 0.8 } else if twin { 0.5 } else { 0.74 } * most)), 0.8 * most);
    for go in 0..160 {
        if pl.holes.len() >= want {
            break;
        }
        let first = pl.holes.is_empty();
        let b = if first { rng.below(slides::few(2, count - 2)) } else { rng.below(count - 1) };
        let least = if first && count > 2 { 2 } else { 1 };
        if b + least > count - 1 {
            continue;
        }
        // The great hall reaches the sky more often than not.
        let mut t = if first && (tower || rng.chance(0.55)) { count - 1 } else { b + least + rng.below(count - b - least) };
        // Where the levels are shifted against each other a tall hall finds no
        // room. The longer the search, the lower it may be, and then smaller.
        if first && go > 50 && !tower {
            t = min(t as f64, (b + max(least as f64, (count as f64 * (1.4 - go as f64 / 100.0)).floor()) as usize) as f64) as usize;
        }
        let yields = if go < 90 { 1.0 - 0.3 * go as f64 / 90.0 } else { 0.7 - 0.35 * (go as f64 - 90.0) / 70.0 };
        // Where no outline fits a tower without getting too narrow for slides
        // its hall is round, in the very middle of the room there is.
        let round = first && tower && go >= 24;
        let yields = if first && tower { max(yields, 0.8) } else { yields };
        // The most room there is for it on all its levels.
        let mut best = (0.0, p2(0.0, 0.0));
        for i in 0..if round { grid.len() } else { 70 } {
            let q = if round { grid[i] } else { grid[rng.below(grid.len())] };
            let mut r = 1.0e9;
            for k in b..=t {
                r = min(r, pl.levels[k].out.inside(q) - pl.gal - 0.6);
                for h in pl.holes.iter() {
                    r = min(r, -h.at(k, q) - pl.gal - 0.5);
                }
            }
            if !first {
                r *= rng.range(if twin { 0.85 } else { 0.6 }, 1.0);
            } else if twin {
                r = min(r, great) + rng.range(0.0, 0.2);
            }
            if r > best.0 {
                best = (r, q);
            }
        }
        if best.0 < if first { great * yields } else { 6.0 } {
            continue;
        }
        let mut parts = vec![some_part(rng, 1.0)];
        parts[0].a = max(parts[0].a, 0.8);
        if rng.chance(0.45) {
            let k = rng.range(0.4, 0.75);
            let mut s = some_part(rng, k);
            let a = rng.range(0.0, TAU);
            s.at = p2(0.8 * cos(a), 0.8 * sin(a));
            parts.push(s);
        }
        let shape = Shape { parts, fold: [1, 1, 1, 2, 3][rng.below(5)], soft: [0.0, 0.3][rng.below(2)], size: best.0 * rng.range(1.3, 2.2), at: best.1, turn: rng.range(0.0, TAU), lot: None };
        let shape = if round {
            let mut a = shape.parts[0];
            (a.sort, a.a, a.b, a.at, a.wave) = (Sort::Disc, 1.0, 1.0, p2(0.0, 0.0), 0.0);
            Shape { parts: vec![a], fold: 1, soft: 0.0, size: best.0, at: best.1, turn: 0.0, lot: None }
        } else {
            shape
        };
        let mut h = Hole { shape, b, t, grow: -set_steps[rng.below(5)], truss: 0.0, mouth: None, under: None };
        let fits = |h: &Hole| {
            grid.iter().all(|p| {
                (h.b..=h.t).all(|k| {
                    let v = h.at(k, *p);
                    v <= -0.2 || (pl.levels[k].out.inside(*p) > pl.gal + 0.3 && pl.holes.iter().all(|o| o.at(k, *p) < -pl.gal - 0.4))
                })
            })
        };
        let mut tries = 0;
        while !fits(&h) && tries < 14 {
            h.shape.size *= 0.92;
            tries += 1;
        }
        let wide = |h: &Hole, k: usize| grid.iter().fold(0.0, |v: f64, p| max(v, h.at(k, *p)));
        if tries == 14 || wide(&h, b) < if first { great * (yields - 0.08) } else { 5.0 } {
            continue;
        }
        // Under other levels only as wide as steel can carry them.
        if t < count - 1 {
            let span = 2.0 * wide(&h, t) + 1.5;
            let deep = limit(span / 12.0, 0.9, 0.36 * pl.levels[t].h);
            if chord(span, deep, (count - 1 - t) as f64, 4.2) <= 0.11 {
                h.truss = deep;
            } else {
                t = count - 1;
                h.t = t;
                while !fits(&h) && tries < 14 {
                    h.shape.size *= 0.92;
                    tries += 1;
                }
                if tries == 14 {
                    continue;
                }
            }
        }
        if h.truss > 0.0 {
            // The top level of a hall is as high as its trusses need, so that
            // a slide can start under them.
            pl.levels[t].h = max(pl.levels[t].h, h.truss + 5.6);
        }
        pl.holes.push(h);
    }
    // A tall hall is more than one: every few levels a floor reaches into it,
    // with a park of its own and an opening down to the next. The further
    // down, the wider they are.
    if let Some(first) = pl.holes.first() {
        let (b, t) = (first.b, first.t);
        let r = grid.iter().fold(0.0, |v: f64, p| max(v, first.at(b, *p)));
        let every = d.get("park.every", (if tower { 5 + rng.below(6) } else { 2 + rng.below(4) }) as f64) as usize;
        let open = d.get("park.mouth", rng.range(7.5, 11.0));
        let less = d.get("park.less", rng.range(0.0, if tower { 2.0 } else { 7.0 })) / 100.0;
        if t - b >= every + 2 && r > 13.0 && (tower || rng.chance(0.75) || t - b > 5 || d.asked("park.every")) {
            // Round the opening there has to be floor for slides to end on.
            let size = min(open, if tower { 0.4 * r } else { r - 5.5 });
            let mut a = some_part(rng, 1.0);
            a.sort = [Sort::Disc, Sort::Disc, Sort::Pill, Sort::Poly, Sort::Star][rng.below(5)];
            (a.a, a.b) = match a.sort {
                Sort::Pill => (0.45, 0.8),
                Sort::Star => (1.15, 0.85),
                _ => (1.0, 1.0),
            };
            a.at = p2(0.0, 0.0);
            let mouth = Shape { parts: vec![a], fold: 1, soft: 0.0, size, at: first.shape.at, turn: rng.range(0.0, TAU), lot: None };
            let shape = first.shape.clone();
            let truss = first.truss;
            let mut at = b;
            let mut under: Option<usize> = None;
            pl.holes[0].grow = 0.0;
            let mut n = 0;
            while at < t {
                let up = if at + every + 2 > t { t } else { at + every };
                let mut s = shape.clone();
                s.size *= max(1.0 - less * n as f64, 0.7);
                let h = Hole { shape: s, b: at, t: up, grow: 0.0, truss: if up == t { truss } else { 0.0 }, mouth: if up == t { None } else { Some(mouth.clone()) }, under };
                if n == 0 {
                    pl.holes[0] = h;
                    under = Some(0);
                } else {
                    pl.holes.push(h);
                    under = Some(pl.holes.len() - 1);
                }
                at = up;
                n += 1;
            }
        }
    }
    let mut z = 0.0;
    for l in pl.levels.iter_mut() {
        l.z = z;
        z += l.h;
    }
    let often = d.get("hall.bridges", 100.0 * rng.range(0.2, 0.55)) / 100.0;
    // Bridges, high up, from one side of a hall to the other.
    for i in 0..pl.holes.len() {
        let (b, t, c) = (pl.holes[i].b, pl.holes[i].t, pl.holes[i].shape.at);
        // Parks on top of each other are all halls for slides: their bridges
        // are fewer, and high enough for a slide to end under them.
        let park = pl.holes[i].under.is_some() || pl.holes[i].mouth.is_some();
        let often = if park && !d.asked("hall.bridges") { often * 0.5 } else { often };
        for k in b + 1..=t {
            if k == t && pl.holes[i].mouth.is_some() || pl.levels[k].z - pl.levels[b].z < if park { 12.0 } else { 7.0 } || !rng.chance(if k == t { min(often * 2.0, 1.0) } else { often }) {
                continue;
            }
            let a = rng.range(0.0, PI);
            let reach = |a: f64| {
                let mut r = 0.0;
                while pl.holes[i].at(k, p2(c.x + r * cos(a), c.y + r * sin(a))) > -1.2 && r < 90.0 {
                    r += 0.4;
                }
                r
            };
            // Across the great hall a bridge keeps to one side, so that the
            // slides have the middle.
            let bend = if i == 0 || park { rng.range(1.1, 1.8) * if rng.chance(0.5) { 1.0 } else { -1.0 } } else { rng.range(-0.5, 0.5) };
            let (r0, r1) = (reach(a), reach(a + PI + bend));
            if r0 + r1 < 11.0 || r0 < 2.5 || r1 < 2.5 {
                continue;
            }
            let p = p2(c.x + r0 * cos(a), c.y + r0 * sin(a));
            let q = p2(c.x + r1 * cos(a + PI + bend), c.y + r1 * sin(a + PI + bend));
            let w = rng.range(2.6, 4.0);
            pl.levels[k].bridges.push((p, q, w));
        }
    }
}

/// Whether a stair can stand here, straight up to its highest level.
fn stands(pl: &Plan, c: &Core) -> bool {
    let mut spots = Vec::new();
    for x in [-1.0, 0.0, 1.0] {
        for y in [-1.0, 0.0, 1.0] {
            spots.push(c.spot(x * (HW + 0.6), y * (HD + 0.6)));
        }
    }
    spots.push(c.spot(-1.5, -HD - 2.8));
    spots.push(c.spot(1.5, -HD - 2.8));
    spots.iter().all(|p| {
        (0..=c.top).all(|k| pl.levels[k].out.inside(*p) > 0.7 && pl.hole(k, *p) < -0.8 && pl.basin(k, *p) < -0.8
            && pl.levels[k].bridges.iter().all(|b| from_line(*p, b.0, b.1) > b.2))
    }) && pl.cores.iter().all(|o| dist2(o.at, c.at) > 13.0)
}

/// The same stair, up to the highest level where it still finds room, but
/// never less than up to the level that asked for it.
fn as_high(pl: &Plan, mut c: Core, least: usize) -> Option<Core> {
    c.top = least;
    if !stands(pl, &c) {
        return None;
    }
    while c.top + 1 < pl.levels.len() {
        c.top += 1;
        if !stands(pl, &c) {
            c.top -= 1;
            break;
        }
    }
    Some(c)
}

fn stairs(pl: &mut Plan, want: usize, rng: &mut Rng) {
    let lean = rng.range(0.0, TAU);
    while pl.cores.len() < want {
        let mut best: Option<(f64, Core)> = None;
        for _ in 0..500 {
            let at = p2(rng.range(-pl.half, pl.half), rng.range(-pl.half, pl.half));
            let c = Core { at, turn: lean + rng.below(4) as f64 * PI / 2.0, top: pl.levels.len() - 1 };
            if pl.levels[0].out.inside(at) < 3.0 || !stands(pl, &c) {
                continue;
            }
            let far = pl.cores.iter().fold(60.0, |v: f64, o| min(v, dist2(o.at, at)));
            // Near the outer wall, where the street is not far.
            let s = far - 0.6 * pl.levels[0].out.inside(at) + rng.range(0.0, 6.0);
            if best.map(|b| s > b.0).unwrap_or(true) {
                best = Some((s, c));
            }
        }
        let Some((_, c)) = best else { break };
        pl.cores.push(c);
    }
}

/// Corridors and rooms for one level. Everything is drawn anew.
fn furnish(pl: &mut Plan, k: usize, d: &Dials, rng: &mut Rng) {
    pl.levels[k].paths.clear();
    pl.levels[k].sites.clear();
    pl.levels[k].ways.clear();
    let wide = d.get("way.wide", rng.range(2.6, 4.4));
    let wind = d.get("way.wind", [0.0, 0.0, 0.3, 2.2][rng.below(4)]);
    let seed = rng.next() % 9000;
    // What has to be joined: the stairs, the halls, and one or two places
    // in the middle where there is no hall.
    let mut nodes: Vec<V2> = pl.cores.iter().filter(|c| c.top >= k).map(|c| c.door()).collect();
    let own = nodes.len();
    for h in pl.holes.iter().filter(|h| h.b <= k && k <= h.t) {
        // The point of its gallery nearest to a stair, and one across.
        for far in [false, true] {
            let mut best = (1.0e9, h.shape.at);
            for i in 0..48 {
                let t = i as f64 / 48.0 * TAU;
                let mut r = 0.0;
                while h.at(k, p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t))) > -pl.gal * 0.5 && r < 90.0 {
                    r += 0.5;
                }
                let q = p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t));
                if pl.levels[k].out.inside(q) < 1.5 || pl.core(k, q) > -0.8 {
                    continue;
                }
                let d = pl.cores.iter().filter(|c| c.top >= k).enumerate().fold(1.0e9, |v: f64, c| if far && c.0 == 0 { v } else { min(v, dist2(c.1.door(), q)) }) + if far { rng.range(0.0, 14.0) } else { 0.0 };
                if d < best.0 {
                    best = (d, q);
                }
            }
            if best.0 < 1.0e8 {
                nodes.push(best.1);
            }
        }
    }
    if nodes.len() == own || rng.chance(0.35) {
        for _ in 0..1 + rng.below(2) {
            let mut best = (3.0, None);
            for _ in 0..60 {
                let q = p2(rng.range(-pl.half, pl.half), rng.range(-pl.half, pl.half));
                let r = min(pl.levels[k].out.inside(q), min(-pl.hole(k, q), min(-pl.basin(k, q), -pl.core(k, q)))) * rng.range(0.6, 1.0);
                if r > best.0 {
                    best = (r, Some(q));
                }
            }
            if let Some(q) = best.1 {
                nodes.push(q);
            }
        }
    }
    let mut tied = vec![0usize];
    let mut edges: Vec<(usize, usize)> = Vec::new();
    while tied.len() < nodes.len() {
        let mut best = (1.0e9, 0, 0);
        for a in tied.iter() {
            for b in 0..nodes.len() {
                if !tied.contains(&b) {
                    let d = dist2(nodes[*a], nodes[b]);
                    if d < best.0 {
                        best = (d, *a, b);
                    }
                }
            }
        }
        edges.push((best.1, best.2));
        tied.push(best.2);
    }
    for _ in 0..rng.below(4) {
        let (a, b) = (rng.below(nodes.len()), rng.below(nodes.len()));
        if a != b && !edges.contains(&(a, b)) && !edges.contains(&(b, a)) {
            edges.push((a, b));
        }
    }
    for (i, (a, b)) in edges.iter().enumerate() {
        if let Some(l) = route(pl, k, nodes[*a], nodes[*b], wind, seed) {
            let w = if i % 3 == 2 { wide * 0.8 } else { wide };
            pl.levels[k].paths.push((l, max(w, 2.0)));
        }
    }
    // The landing before each stair.
    for c in pl.cores.iter().filter(|c| c.top >= k) {
        pl.levels[k].paths.push((vec![c.spot(-1.3, -HD - 1.2), c.spot(1.3, -HD - 1.2)], 3.0));
    }
    // On the ground the stairs lead straight out to the street.
    if k == 0 {
        for i in 0..pl.cores.len() {
            let d = pl.cores[i].door();
            let mut best: Option<(f64, V2)> = None;
            for j in 0..64 {
                let t = j as f64 / 64.0 * TAU;
                let mut r = 0.0;
                let mut ok = true;
                while pl.levels[0].out.inside(p2(d.x + r * cos(t), d.y + r * sin(t))) > 0.0 {
                    let q = p2(d.x + r * cos(t), d.y + r * sin(t));
                    if pl.core(0, q) > -1.2 && r > 1.5 || pl.basin(0, q) > -0.6 {
                        ok = false;
                        break;
                    }
                    r += 0.25;
                }
                if ok && best.map(|b| r < b.0).unwrap_or(true) {
                    best = Some((r, p2(d.x + r * cos(t), d.y + r * sin(t))));
                }
            }
            if let Some((r, q)) = best {
                let e = p2(q.x + (q.x - d.x) / max(r, 0.1) * 2.0, q.y + (q.y - d.y) / max(r, 0.1) * 2.0);
                pl.levels[0].paths.push((vec![d, e], if i == 0 { 5.0 } else { 3.0 }));
                pl.levels[0].ways.push(q);
            }
        }
    }
    // The rooms: a pattern of middles, and every place belongs to the nearest.
    let mean = d.get("room.size", rng.range(90.0, 300.0));
    let gap = root(mean);
    let turn = rng.range(0.0, PI);
    let style = rng.below(5);
    let long = d.get("room.long", [1.0, 1.0, 1.25, 1.5, 0.8][rng.below(5)]);
    let mix = d.get("room.mix", 100.0 * rng.range(0.0, 0.55)) / 100.0 * mean;
    let mut sites: Vec<(V2, f64)> = Vec::new();
    let hub = pl.holes.iter().find(|h| h.b <= k && k <= h.t).map(|h| h.shape.at).unwrap_or(p2(rng.range(-9.0, 9.0), rng.range(-9.0, 9.0)));
    let m = ceil(pl.half * 1.5 / gap) as i32;
    match style {
        // In a ring round the hall, like slices.
        0 => {
            let mut r = gap * 0.9;
            while r < pl.half * 2.6 {
                let c = max(3.0, (TAU * r / gap).floor());
                let o = rng.range(0.0, TAU);
                for i in 0..c as usize {
                    let t = o + i as f64 / c * TAU;
                    sites.push((p2(hub.x + r * cos(t), hub.y + r * sin(t)), rng.range(-0.5, 0.5) * mix));
                }
                r += gap * rng.range(0.85, 1.4);
            }
        }
        // Anywhere, but not on top of one another.
        1 | 2 => {
            for _ in 0..2400 {
                let q = p2(rng.range(-pl.half, pl.half), rng.range(-pl.half, pl.half));
                if sites.iter().all(|s| dist2(s.0, q) > gap * 0.78) {
                    sites.push((q, rng.range(-0.5, 0.5) * mix));
                }
            }
        }
        // In rows, straight or like bricks.
        _ => {
            let brick = if rng.chance(0.5) { 0.5 } else { 0.0 };
            for j in -m..=m {
                for i in -m..=m {
                    let q = turned(p2((i as f64 + brick * (j & 1) as f64) * gap * long, j as f64 * gap / long), turn);
                    let w = if style == 3 { 0.0 } else { 0.12 * gap };
                    sites.push((p2(q.x + rng.range(-w, w), q.y + rng.range(-w, w)), rng.range(-0.5, 0.5) * mix));
                }
            }
        }
    }
    sites.retain(|s| pl.levels[k].out.inside(s.0) > -gap * 0.6);
    let l = &mut pl.levels[k];
    l.sites = sites;
    l.turn = turn;
    l.long = if style >= 3 { root(long) } else { 1.0 };
}

/// The largest rectangle that a rule can find in a room.
fn fit(pl: &Plan, k: usize, net: &Net, of: &Vec<Vec<(i32, i32)>>, r: usize) -> (V2, f64, V2) {
    let n = net.n;
    let room = &net.rooms[r];
    let centre = |c: usize| p2(-pl.half + (c % n) as f64 * CELL + CELL / 2.0, -pl.half + (c / n) as f64 * CELL + CELL / 2.0);
    // The cell that lies deepest in it.
    let edge: Vec<V2> = room.cells.iter().filter(|c| net.whole[**c] == MIX).map(|c| centre(*c)).collect();
    let mut deep = (-1.0, centre(room.cells[0]));
    for c in room.cells.iter() {
        let q = centre(*c);
        if net.whole[*c] == MIX && place(pl, k, net, of, q) != r as i32 {
            continue;
        }
        let d = edge.iter().fold(1.0e9, |v: f64, e| if dist2(*e, q) < 1e-6 { min(v, 0.0) } else { min(v, dist2(*e, q)) });
        if d > deep.0 {
            deep = (d, q);
        }
    }
    // The floor inside a door stays free, so the filling begins behind it.
    let gates: Vec<(V2, f64)> = if room.area < 30.0 { Vec::new() } else { room.doors.iter().map(|d| (net.doors[*d].at, net.doors[*d].w / 2.0 + 0.9)).collect() };
    let mut best = (0.0, deep.1, 0.0, p2(0.4, 0.4));
    let mut lean = vec![pl.levels[k].turn, pl.levels[k].turn + PI / 4.0];
    for w in net.walls.iter().filter(|w| w.l == r as i32 || w.r == r as i32) {
        if dist2(w.a, w.b) > 4.0 && lean.len() < 4 {
            lean.push(angle(w.b.y - w.a.y, w.b.x - w.a.x));
        }
    }
    for t in lean {
        let mut s = [0.3, 0.3, 0.3, 0.3];
        let mut stuck = [false; 4];
        while stuck.iter().any(|v| !*v) {
            for e in 0..4 {
                if stuck[e] {
                    continue;
                }
                let mut g = s;
                g[e] += 0.5;
                // The new side, looked at a little further out.
                let u = g[e] + 0.3;
                let (lo, hi) = if e < 2 { (-g[3] - 0.3, g[2] + 0.3) } else { (-g[1] - 0.3, g[0] + 0.3) };
                let m = ceil((hi - lo) / 0.6) as usize;
                let ok = (0..=m).all(|i| {
                    let v = lerp(lo, hi, i as f64 / m as f64);
                    let q = match e {
                        0 => p2(u, v),
                        1 => p2(-u, v),
                        2 => p2(v, u),
                        _ => p2(v, -u),
                    };
                    let q = turned(q, t);
                    let q = p2(deep.1.x + q.x, deep.1.y + q.y);
                    place(pl, k, net, of, q) == r as i32 && gates.iter().all(|g| dist2(g.0, q) > g.1)
                });
                if ok { s = g } else { stuck[e] = true }
            }
        }
        let a = (s[0] + s[1]) * (s[2] + s[3]);
        if a > best.0 {
            let q = turned(p2((s[0] - s[1]) / 2.0, (s[2] - s[3]) / 2.0), t);
            best = (a, p2(deep.1.x + q.x, deep.1.y + q.y), t, p2((s[0] + s[1]) / 2.0, (s[2] + s[3]) / 2.0));
        }
    }
    // The long side is always across.
    if best.3.x >= best.3.y {
        (best.1, best.2, best.3)
    } else {
        (best.1, best.2 + PI / 2.0, p2(best.3.y, best.3.x))
    }
}


// ------------------------------------------------------------- the columns

struct Post {
    at: V2,
    /// Lowest and highest level it stands on.
    k: usize,
    load: f64,
    d: f64,
    /// Outside the wall of this level: it stands in the open, under a floor
    /// that reaches further out.
    open: bool,
    /// One of the tall columns round an opening: the height it stands free,
    /// and the level where its head is.
    tall: f64,
    head: usize,
    /// Columns of the level above that stand further in over the hall: a
    /// raking column goes from the foot of this one to each of them.
    arms: Vec<(V2, f64)>,
}

const SLAB: f64 = 0.34;
/// Weight and people on one square metre of floor, with their factors.
const DEAD: f64 = 8.0;
const LIVE: f64 = 5.0;

fn floor_at(pl: &Plan, k: usize, p: V2) -> bool {
    pl.levels[k].out.inside(p) > 0.35 && pl.hole(k, p) < -0.4
}

/// Columns on a net, on every level where there is floor to carry, and all
/// the way down below it. Over a hall the trusses take them.
fn posts(pl: &Plan, bay: f64, lean: f64) -> Vec<Post> {
    let count = pl.levels.len();
    let m = ceil(pl.half * 1.5 / bay) as i32;
    let mut list: Vec<Post> = Vec::new();
    let q = 1.35 * DEAD + 1.5 * LIVE;
    // What stands over a wider hall leans back to a column beside it.
    let mut shed: Vec<(usize, V2, f64)> = Vec::new();
    for i in -m..=m {
        for j in -m..=m {
            let at = turned(p2(i as f64 * bay, j as f64 * bay), lean);
            let mut load = 0.0;
            // From the top down: what rests on it grows.
            for k in (0..count).rev() {
                // The column of level k carries the floor above it.
                let above = if k + 1 < count { floor_at(pl, k + 1, at) } else { pl.levels[k].out.inside(at) > 0.35 && !pl.holes.iter().any(|h| h.t == k && h.at(k, at) > -0.4) };
                if above || (k + 1 == count && pl.levels[k].out.inside(at) > 0.35) {
                    load += q * bay * bay;
                }
                if load <= 0.0 {
                    continue;
                }
                if pl.core(k, at) > -0.5 {
                    // The walls of the shaft carry it from here down.
                    break;
                }
                let hall = pl.holes.iter().any(|h| h.b <= k && k <= h.t && h.at(k, at) > -0.45);
                if hall {
                    // The truss over the hall hands it to the columns round it.
                    if load > 0.0 && pl.holes.iter().any(|h| h.b <= k && k < h.t && h.at(k, at) > -0.45) {
                        shed.push((k, at, load));
                    }
                    load = 0.0;
                    continue;
                }
                let open = pl.levels[k].out.inside(at) <= 0.35;
                list.push(Post { at, k, load, d: 0.0, open, tall: pl.levels[k].h, head: k, arms: Vec::new() });
            }
        }
    }
    for (k, at, load) in shed {
        let near = list.iter().filter(|p| p.k == k && !p.open).fold((1.0e9, at), |b, p| if dist2(p.at, at) < b.0 { (dist2(p.at, at), p.at) } else { b });
        let mut first = true;
        for o in list.iter_mut().filter(|o| o.k <= k && dist2(o.at, near.1) < 0.1) {
            o.load += load;
            if o.k == k && first {
                o.arms.push((at, load));
                first = false;
            }
        }
    }
    // The park floors in a tall hall hang on trusses that reach in from its
    // edge, so that no column stands in the way of a slide. The columns
    // beside the hall take the floor and what holds the trusses level.
    for h in pl.holes.iter().filter(|h| h.mouth.is_some()) {
        let ring = h.ring();
        for (i, (p, e)) in ring.iter().enumerate() {
            let (wide, out) = (dist2(*e, ring[(i + 1) % ring.len()].1), dist2(*p, *e) + 1.0);
            let pull = q * wide * out * (1.0 + out / 2.0 / bay);
            for k in 0..h.t {
                let near = list.iter().enumerate().filter(|p| p.1.k == k && !p.1.open).fold((1.0e9, usize::MAX), |b, p| if dist2(p.1.at, *e) < b.0 { (dist2(p.1.at, *e), p.0) } else { b });
                if near.1 != usize::MAX {
                    list[near.1].load += pull;
                }
            }
        }
    }
    // What the trusses over the halls bring to the nearest columns.
    for h in pl.holes.iter().filter(|h| h.truss > 0.0) {
        let n = (count - 1 - h.t) as f64;
        for s in lines_over(pl, h, bay / 2.0, lean) {
            let pull = q * n * dist2(s.0, s.1) * bay / 4.0;
            for e in [s.0, s.1] {
                for k in 0..=h.t {
                    let near = list.iter().enumerate().filter(|p| p.1.k == k).fold((1.0e9, usize::MAX), |b, p| if dist2(p.1.at, e) < b.0 { (dist2(p.1.at, e), p.0) } else { b });
                    if near.1 != usize::MAX {
                        list[near.1].load += pull;
                    }
                }
            }
        }
    }
    for p in list.iter_mut() {
        // Reinforced concrete C40/50 with two percent of steel, pressed at
        // no more than 24 N/mm2, and never thinner than a sixteenth of its
        // height, so that it does not buckle.
        let need = root(4.0 * p.load / 24.0e3 / PI);
        p.d = (max(max(need, p.tall / if p.head > p.k { 22.0 } else { 16.0 }), 0.35) * 20.0).ceil() / 20.0;
    }
    list
}

/// The lines of the trusses over a hall.
fn lines_over(pl: &Plan, h: &Hole, apart: f64, lean: f64) -> Vec<(V2, V2)> {
    let mut v = Vec::new();
    let m = ceil(pl.half * 1.5 / apart) as i32;
    for i in -m..=m {
        let mut from: Option<f64> = None;
        let mut u = -pl.half * 1.5;
        while u < pl.half * 1.5 {
            let p = turned(p2(u, (i as f64 + 0.5) * apart), lean);
            let inside = h.at(h.t, p) > -0.5;
            match (inside, from) {
                (true, None) => from = Some(u),
                (false, Some(a)) => {
                    if u - a > 1.5 {
                        v.push((turned(p2(a, (i as f64 + 0.5) * apart), lean), p));
                    }
                    from = None;
                }
                _ => {}
            }
            u += 0.4;
        }
    }
    v
}

// ------------------------------------------------------------- the drawing

struct Skin {
    /// 0 one window beside the other, 1 a band that rises and falls, 2 a net
    /// of cells as in a leaf, 3 pebbles.
    form: usize,
    wide: f64,
    share: f64,
    round: f64,
    lean: f64,
    egg: f64,
    wild: f64,
    mats: [Mat; 3],
    seed: u64,
    band: f64,
    /// Height of a sheet of glass, and how many are used, with their area.
    high: f64,
    used: std::cell::Cell<(usize, f64)>,
}

/// The floors that reach out over the wall, and what grows on their edge.
struct Brow {
    deep: f64,
    wave: f64,
    green: f64,
    seed: u64,
}

impl Skin {
    /// How far a place on the wall is inside a window. `s` runs along the
    /// wall, which is `all` long and closes on itself.
    fn glass(&self, s: f64, all: f64, z: f64, z0: f64, z1: f64, k: usize) -> f64 {
        let h = z1 - z0;
        let n = max(1.0, (all / self.wide + 0.5).floor());
        let w = all / n;
        let own = |i: f64, j: f64, o: u64| Rng::new((i as i64 as u64).wrapping_mul(7919) ^ (j as i64 as u64).wrapping_mul(104729) ^ (self.seed + o * 31)).unit();
        let v = match self.form {
            1 => {
                let u = s / all * TAU;
                let r = max(1.0, (all / (self.wide * 3.0)).floor());
                let mid = 0.5 + 0.22 * self.wild * sin(u * r + k as f64 * 1.7);
                let tall = self.share * (1.0 + 0.5 * self.wild * sin(u * (r + 1.0) + k as f64 * 0.9 + 2.0));
                min((z - z0) - h * (mid - tall / 2.0), h * (mid + tall / 2.0) - (z - z0))
            }
            2 => {
                // The two nearest of a loose net of middles.
                let rows = max(1.0, (h / w + 0.5).floor());
                let t = h / rows;
                let (x, y) = (s / w + self.lean * (z - z0) / w, (z - z0) / t);
                let (i, j) = (x.floor(), y.floor());
                let (mut a, mut b) = ((1.0e9, 0.0, 0.0), (1.0e9, 0.0, 0.0));
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (ci, cj) = (i + di as f64, j + dj as f64);
                        let e = (ci % n + n) % n;
                        let g = 0.2 + 0.7 * self.wild;
                        let (px, py) = ((ci + 0.5 + g * (own(e, cj + k as f64 * 9.0, 1) - 0.5)) * w, (cj + 0.5 + g * (own(e, cj + k as f64 * 9.0, 2) - 0.5)) * t);
                        let q = (dist2(p2(px, py), p2(x * w, y * t)), px, py);
                        if q.0 < a.0 {
                            b = a;
                            a = q;
                        } else if q.0 < b.0 {
                            b = q;
                        }
                    }
                }
                let edge = (b.0 * b.0 - a.0 * a.0) / 2.0 / max(dist2(p2(a.1, a.2), p2(b.1, b.2)), 0.1);
                edge - 0.5 * min(w, t) * (1.0 - root(self.share))
            }
            _ => {
                let pebbles = self.form == 3;
                let rows = if pebbles { max(1.0, (h / max(w * 0.8, 1.8)).floor()) } else { 1.0 };
                let t = h / rows;
                let j = limit(((z - z0) / t).floor(), 0.0, rows - 1.0);
                let x = s / w + if (j + k as f64) % 2.0 > 0.5 { 0.5 } else { 0.0 };
                let i = (x.floor() % n + n) % n;
                let row = j + k as f64 * 9.0;
                let full = self.round / (self.round + 0.55);
                let size = root(limit(self.share / full, 0.02, 0.94)) * (1.0 - 0.55 * self.wild * own(i, row, 3));
                let (a, b) = (w * 0.5 * min(size, 0.95), t * 0.5 * min(size * 1.08, 0.95));
                let y = ((z - z0) - (j + 0.5) * t) / b;
                let u = (x - x.floor() - 0.5) * w + (w * 0.5 - a) * self.wild * (own(i, row, 4) - 0.5) * 1.6 - self.lean * y * b * 0.6;
                let a = a * (1.0 + self.egg * limit(y, -1.0, 1.0) * 0.6);
                let r = f64::powf(f64::powf(abs(u) / a, self.round) + f64::powf(abs(y), self.round), 1.0 / self.round);
                (1.0 - r) * min(a, b)
            }
        };
        min(v, min(z - z0 - 0.09, z1 - z - 0.1))
    }
}

/// Lays the pieces of one level at a height, whole cells in long strips.
fn lay(m: &mut Model, pl: &Plan, net: &Net, z: f64, up: bool, mat: &dyn Fn(i32, usize, V2) -> Option<Mat>) {
    let n = net.n;
    let xy = |i: usize, j: usize| p2(-pl.half + i as f64 * CELL, -pl.half + j as f64 * CELL);
    let v = p3(0.0, 0.0, if up { 1.0 } else { -1.0 });
    let mut poly = |m: &mut Model, t: Mat, r: &[V2]| {
        for k in 2..r.len() {
            let (a, b, c) = (p3(r[0].x, r[0].y, z), p3(r[k - 1].x, r[k - 1].y, z), p3(r[k].x, r[k].y, z));
            if up { m.tri_n(t, a, b, c, v, v, v) } else { m.tri_n(t, c, b, a, v, v, v) }
        }
    };
    for j in 0..n {
        let mut run: Option<(usize, Mat)> = None;
        for i in 0..=n {
            let c = j * n + i;
            let here = if i < n && net.whole[c] != MIX && net.whole[c] != NONE && net.whole[c] != AIR {
                let a = xy(i, j);
                mat(net.whole[c], c, p2(a.x + CELL / 2.0, a.y + CELL / 2.0))
            } else {
                None
            };
            if let Some((s, t)) = run {
                if here != Some(t) {
                    poly(m, t, &[xy(s, j), xy(i, j), xy(i, j + 1), xy(s, j + 1)]);
                    run = None;
                }
            }
            if let (None, Some(t)) = (run, here) {
                run = Some((i, t));
            }
        }
    }
    for (c, p) in net.pieces.iter() {
        let a = xy(c % n, c / n);
        if let Some(t) = mat(p.code, *c, p2(a.x + CELL / 2.0, a.y + CELL / 2.0)) {
            poly(m, t, &p.ring);
        }
    }
}

/// Lays everything where the value is above nought, on a net of its own.
fn sheet(m: &mut Model, half: f64, cell: f64, mat: Mat, inside: &dyn Fn(V2) -> f64, z: &dyn Fn(V2) -> f64, up: bool) -> Vec<(V2, V2)> {
    let n = ceil(2.0 * half / cell) as usize;
    let xy = |i: usize, j: usize| p2(-half + i as f64 * cell, -half + j as f64 * cell);
    let val: Vec<f64> = (0..(n + 1) * (n + 1)).map(|k| inside(xy(k % (n + 1), k / (n + 1)))).collect();
    let mut rim = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| {
                let p = xy(i, j);
                [p.x, p.y, val[j * (n + 1) + i], 0.0, 0.0, 0.0, 0.0]
            });
            if q.iter().all(|p| p[2] < 0.0) {
                continue;
            }
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let ring = clip(&t.to_vec(), &|p| p[2]);
                let r: Vec<V3> = ring.iter().map(|p| p3(p[0], p[1], z(p2(p[0], p[1])))).collect();
                for k in 2..r.len() {
                    if up { m.tri(mat, r[0], r[k - 1], r[k]) } else { m.tri(mat, r[k], r[k - 1], r[0]) }
                }
                if let Some((a, b)) = cross_line(&t, &|p| p[2]) {
                    let (a, b) = (p2(a[0], a[1]), p2(b[0], b[1]));
                    let g = along(a, b);
                    let left = inside(p2((a.x + b.x) / 2.0 - g.dy * 0.05, (a.y + b.y) / 2.0 + g.dx * 0.05)) > 0.0;
                    rim.push(if left { (a, b) } else { (b, a) });
                }
            }
        }
    }
    rim
}

/// A wall with a face of its own on each side: left is `a`, right is `b`.
fn wall(m: &mut Model, p: V2, q: V2, z0: f64, z1: f64, a: (Mat, Mat), b: (Mat, Mat), dado: f64) {
    let g = along(p, q);
    let e = 0.012;
    let mid = limit(z0 + dado, z0, z1);
    for (z0, z1, low) in [(z0, mid, true), (mid, z1, false)] {
        if z1 - z0 < 0.01 {
            continue;
        }
        m.block(if low { a.1 } else { a.0 }, &g, -e, g.l + e, -0.1, 0.0, z0, z1);
        m.block(if low { b.1 } else { b.0 }, &g, -e, g.l + e, 0.0, 0.1, z0, z1);
    }
}

/// The short bits of a line that bends are put end to end and cut again into
/// panels of one length, with a joint at every sharp corner: glass and rails
/// are made that way. `apart` keeps the wall of each room by itself.
fn panels(list: &Vec<Seg>, long: f64, apart: bool) -> Vec<Seg> {
    let n = list.len();
    let next: Vec<Option<usize>> = (0..n).map(|i| {
        (0..n).filter(|j| *j != i && (!apart || (list[*j].l == list[i].l && list[*j].r == list[i].r)))
            .map(|j| (dist2(list[i].b, list[j].a), j))
            .fold(None, |b: Option<(f64, usize)>, v| if v.0 < 0.006 && b.map(|b| v.0 < b.0).unwrap_or(true) { Some(v) } else { b })
            .map(|b| b.1)
    }).collect();
    let mut led = vec![false; n];
    for j in next.iter().flatten() {
        led[*j] = true;
    }
    let mut done = vec![false; n];
    let mut out: Vec<Seg> = Vec::new();
    for go in 0..2 {
        for i in 0..n {
            if done[i] || (go == 0 && led[i]) {
                continue;
            }
            let mut run: Vec<usize> = vec![i];
            done[i] = true;
            while let Some(j) = next[run[run.len() - 1]] {
                if done[j] {
                    break;
                }
                done[j] = true;
                run.push(j);
            }
            // Where the line turns sharply, seen over half a metre.
            let mut pts: Vec<V2> = vec![list[run[0]].a];
            let mut at: Vec<f64> = vec![0.0];
            for j in run.iter() {
                let d = dist2(list[*j].a, list[*j].b);
                if d > 1e-6 {
                    pts.push(list[*j].b);
                    at.push(at[at.len() - 1] + d);
                }
            }
            let all = at[at.len() - 1];
            if all < 0.01 {
                continue;
            }
            let point = |u: f64| {
                let u = limit(u, 0.0, all);
                let mut j = 1;
                while j + 1 < at.len() && at[j] < u {
                    j += 1;
                }
                let t = limit((u - at[j - 1]) / max(at[j] - at[j - 1], 1e-9), 0.0, 1.0);
                p2(lerp(pts[j - 1].x, pts[j].x, t), lerp(pts[j - 1].y, pts[j].y, t))
            };
            let bend = |u: f64| {
                let (p, q, r) = (point(u - 0.45), point(u), point(u + 0.45));
                let (a, b) = (dist2(p, q), dist2(q, r));
                if a < 0.05 || b < 0.05 { 1.0 } else { ((q.x - p.x) * (r.x - q.x) + (q.y - p.y) * (r.y - q.y)) / a / b }
            };
            let mut cuts = vec![0.0];
            let mut j = 1;
            while j + 1 < at.len() {
                let u = at[j];
                if u > 0.6 && u < all - 0.6 && bend(u) < 0.9 {
                    // The sharpest place near here is the corner.
                    let mut best = (bend(u), u);
                    let mut o = j;
                    while o + 1 < at.len() && at[o] < u + 0.9 {
                        if bend(at[o]) < best.0 {
                            best = (bend(at[o]), at[o]);
                        }
                        o += 1;
                    }
                    if best.1 - cuts[cuts.len() - 1] > 0.5 {
                        cuts.push(best.1);
                    }
                    j = o;
                } else {
                    j += 1;
                }
            }
            cuts.push(all);
            for w in 1..cuts.len() {
                let (u0, u1) = (cuts[w - 1], cuts[w]);
                let c = max(1.0, ((u1 - u0) / long + 0.5).floor()) as usize;
                for e in 0..c {
                    let (p, q) = (lerp(u0, u1, e as f64 / c as f64), lerp(u0, u1, (e as f64 + 1.0) / c as f64));
                    let mid = (p + q) / 2.0;
                    let mut o = 1;
                    while o + 1 < at.len() && at[o] < mid {
                        o += 1;
                    }
                    let own = run[slides::few(o - 1, run.len() - 1)];
                    out.push(Seg { a: point(p), b: point(q), l: list[own].l, r: list[own].r });
                }
            }
        }
    }
    out
}

fn within(a: V2, b: V2, q: V2, r: f64) -> Option<(V2, V2)> {
    let g = along(a, b);
    let u = (q.x - a.x) * g.dx + (q.y - a.y) * g.dy;
    let off = dist2(q, g.flat(u, 0.0));
    if off >= r {
        return None;
    }
    let w = root(r * r - off * off);
    let (s, t) = (max(u - w, 0.0), min(u + w, g.l));
    if t - s < 0.02 { None } else { Some((g.flat(s, 0.0), g.flat(t, 0.0))) }
}

/// The two points that are furthest apart, and how far.
fn widest(v: &Vec<V2>, at: V2) -> (f64, V2, V2) {
    let mut wide = (0.0, at, at);
    for p in v.iter() {
        for q in v.iter() {
            if dist2(*p, *q) > wide.0 {
                wide = (dist2(*p, *q), *p, *q);
            }
        }
    }
    wide
}

fn draw_core(m: &mut Model, pl: &Plan, c: &Core, k: usize, col: Mat) {
    let l = &pl.levels[k];
    let last = k == c.top;
    let roof = k + 1 == pl.levels.len();
    m.frame = Frame { x: c.at.x, y: c.at.y, z: l.z, c: cos(c.turn), s: sin(c.turn) };
    let t = 0.2;
    let top = l.h - if roof { 0.0 } else { SLAB };
    let split = -HW + t + 2.56 + 0.06;
    m.el(Kind::Wall, "stair wall");
    let doors = [(-HW + t + 0.68, -HW + t + 0.68 + 1.2, 2.2), (split + 0.45, HW - t - 0.3, 2.15)];
    m.cube(col, -HW, HD - t, 0.0, HW, HD, top);
    m.cube(col, -HW, -HD + t, 0.0, -HW + t, HD - t, top);
    m.cube(col, HW - t, -HD + t, 0.0, HW, HD - t, top);
    m.cube(Mat::Concrete, split, -HD + t, 0.0, split + 0.15, HD - t, top);
    let mut x = -HW;
    for (a, b, h) in doors {
        m.cube(col, x, -HD, 0.0, a, -HD + t, top);
        m.cube(col, a, -HD, h, b, -HD + t, top);
        x = b;
    }
    m.cube(col, x, -HD, 0.0, HW, -HD + t, top);
    m.el(Kind::Door, "stair door");
    // It stands open against the wall of the shaft: held by a magnet.
    m.cube(Mat::GreenLight, doors[0].0, -HD - 0.03, 2.28, doors[0].1, -HD, 2.5);
    m.el(Kind::Elevator, "lift doors");
    m.cube(Mat::Chrome, doors[1].0, -HD + 0.06, 0.0, doors[1].1, -HD + 0.1, 2.15);
    m.el(Kind::Slab, "stair floor");
    if k == 0 {
        m.cap(Mat::Concrete, &[p2(-HW, -HD), p2(HW, -HD), p2(HW, HD), p2(-HW, HD)], 0.0, true);
    } else {
        m.cap(Mat::Concrete, &[p2(-HW, -HD), p2(split, -HD), p2(split, -HD + t + 0.02), p2(-HW, -HD + t + 0.02)], 0.0, true);
    }
    if !last {
        // As many turns as the height asks for.
        let n = ceil(l.h / 4.6) as usize;
        for i in 0..n {
            m.exit_stair(-HW + t + 0.02, -HD + t + 0.02, l.h * i as f64 / n as f64, l.h / n as f64, 1.2, false);
        }
    }
    m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
}

pub fn stand(m: &mut Model, name: &str, at: V3, to: V2) {
    let a = angle(at.x - to.x, to.y - at.y) * 180.0 / PI;
    m.fact(name, format!("{:.2} {:.2} {:.2} {:.1}", at.x, at.y, at.z, a));
}

/// Builds the whole of it. `floors` is 0 where the dice may choose.
pub fn build(m: &mut Model, size: f64, floors: usize, set: &Dials, rng: &mut Rng) -> f64 {
    let mut pl = plan(size, floors, set, rng);
    let bay = set.get("post.apart", rng.range(7.0, 9.6));
    let lean = if rng.chance(0.5) && !pl.cores.is_empty() { pl.cores[0].turn } else { rng.range(0.0, PI / 2.0) };
    // Each level is divided until everybody is near enough to a stair. Where
    // no plan will do it, there is one stair more and all is done again.
    let mut nets: Vec<(Net, Vec<Vec<(i32, i32)>>)> = Vec::new();
    let (mut rounds, mut again) = (0, 0);
    let mut tried = 0;
    let reach = 66.0;
    let mut frame;
    loop {
        rounds += 1;
        nets.clear();
        frame = posts(&pl, bay, lean);
        let mut need: Option<(V2, usize)> = None;
        for k in 0..pl.levels.len() {
            let feet: Vec<V2> = frame.iter().filter(|p| p.k == k && !p.open).map(|p| p.at).collect();
            let mut best: Option<(f64, (Net, Vec<Vec<(i32, i32)>>), Vec<(Vec<V2>, f64)>, Vec<(V2, f64)>, f64, f64, Vec<V2>)> = None;
            for _ in 0..5 {
                tried += 1;
                furnish(&mut pl, k, set, rng);
                let net = divide(&pl, k, &feet, rng);
                let l = &pl.levels[k];
                let bad = net.0.far.0 + 40.0 * net.0.lost as f64;
                let good = bad < reach;
                if best.as_ref().map(|b| bad < b.0).unwrap_or(true) {
                    best = Some((bad, net, l.paths.clone(), l.sites.clone(), l.turn, l.long, l.ways.clone()));
                }
                if good {
                    break;
                }
            }
            let (bad, net, paths, sites, turn, long, ways) = best.unwrap();
            let l = &mut pl.levels[k];
            l.paths = paths;
            l.sites = sites;
            l.turn = turn;
            l.long = long;
            l.ways = ways;
            if bad >= reach && need.is_none() {
                need = Some((net.0.far.1, k));
            }
            nets.push(net);
            if need.is_some() && rounds < 16 {
                break;
            }
        }
        let Some((q, low)) = need else { break };
        if rounds >= 16 {
            // No stair more would help: another building is drawn.
            again += 1;
            if again > 5 {
                break;
            }
            pl = plan(size, floors, set, rng);
            rounds = 0;
            continue;
        }
        // The new stair stands as near as it can to whoever has furthest to go.
        let mut best: Option<(f64, Core)> = None;
        for _ in 0..1200 {
            let r = 26.0 * root(rng.unit());
            let t = rng.range(0.0, TAU);
            let c = Core { at: p2(q.x + r * cos(t), q.y + r * sin(t)), turn: lean + rng.below(4) as f64 * PI / 2.0, top: 0 };
            if best.map(|b| r < b.0).unwrap_or(true) {
                if let Some(c) = as_high(&pl, c, slides::many(low, 1)) {
                    best = Some((r, c));
                }
            }
        }
        if let Some((_, c)) = best {
            pl.cores.push(c);
        }
    }
    let count = pl.levels.len();
    let lk0 = slides::look(rng);
    let strong = [Mat::Coral, Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Violet, Mat::Lagoon, Mat::RedPaint, Mat::Blossom];
    let c0 = rng.below(8);
    let kit = [strong[c0], strong[(c0 + 1 + rng.below(3)) % 8], strong[(c0 + 4 + rng.below(3)) % 8]];
    let mut lk = lk0;
    let white = [Mat::Whitewash, Mat::Whitewash, Mat::Plaster, Mat::Limestone, Mat::Concrete][rng.below(5)];

    // ---- slides, before anything else is put into the halls ---------------
    let mut claim = Claim::new(pl.half + 1.0, -2.0, pl.top() + 2.0, 1.0);
    claim.exact = true;
    let mut x = -pl.half;
    while x < pl.half {
        let mut y = -pl.half;
        while y < pl.half {
            let p = p2(x, y);
            for k in 0..count {
                let l = &pl.levels[k];
                let hall = pl.holes.iter().find(|h| h.b <= k && k <= h.t && h.at(k, p) > 0.75);
                match hall {
                    Some(h) => {
                        let bridge = l.bridges.iter().any(|b| from_line(p, b.0, b.1) < b.2 / 2.0 + 0.5) && k > h.b;
                        if bridge {
                            claim.block(p3(x, y, l.z - 2.6), p3(x, y, l.z + 2.6), 90);
                        }
                        if k == h.b && h.under.is_some() {
                            // The floor of a park with another one below.
                            claim.block(p3(x, y, l.z - 2.9), p3(x, y, l.z - 1.05), 90);
                        }
                        if k == h.t {
                            if h.mouth.is_some() {
                                // Open to the hall above.
                            } else if h.truss > 0.0 {
                                claim.block(p3(x, y, l.z + l.h - h.truss - 0.6), p3(x, y, l.z + l.h), 90);
                            } else {
                                claim.block(p3(x, y, l.z + l.h + 0.8), p3(x, y, l.z + l.h + 2.0), 90);
                            }
                        }
                    }
                    // Over a floor that steps further out than the one above
                    // it there is air: only the people there need their height.
                    // Right under the floor of a hall it ends a little lower, so
                    // that the air over that floor counts as free.
                    None if pl.holes.iter().any(|h| h.b == k + 1 && h.at(k + 1, p) > 0.0) => claim.block(p3(x, y, l.z - 0.6), p3(x, y, l.z + l.h - 1.2), 90),
                    None => {
                        let bare = k + 1 < count && pl.holes.iter().any(|h| h.b <= k && k < h.t && h.at(k + 1, p) > 0.5);
                        claim.block(p3(x, y, l.z - 0.6), p3(x, y, l.z + if bare { 2.6 } else { l.h }), 90);
                    }
                }
            }
            y += 1.0;
        }
        x += 1.0;
    }
    use flume::Family::*;
    let kinds = [
        Funnel, Loop, Raft, Tube, Boomerang, Bowl, Racer, Halfpipe, Snake, Tantrum, Tube2, Body,
        Coaster, Dropout, Lightline, Speed, Spiral, Zerog, Saucer, Constrictor, Wide, Capsule,
    ];
    let mut had = vec![0usize; kinds.len()];
    // What did not fit here is tried less often.
    let mut bad = vec![0usize; kinds.len()];
    let mut starts: Vec<(usize, V2, f64)> = Vec::new();
    let mut said: Vec<String> = Vec::new();
    let mut all: Vec<flume::Ride> = Vec::new();
    let mut exits: Vec<flume::Exit> = Vec::new();
    let mut feet: Vec<(V2, f64, f64)> = Vec::new();
    let mut unheld = 0;
    let mut misses = [0usize; 3];
    let mut notes: Vec<String> = Vec::new();
    let mut gap: f64 = 99.0;
    let mut props = 0;
    let mut peak: (f64, V2, V2, f64) = (0.0, p2(0.0, 0.0), p2(0.0, 0.0), 0.0);
    let turn = rng.below(7);
    let fine = m.lod;
    m.lod = 1;
    for p in frame.iter().filter(|p| p.head > p.k || pl.holes.iter().any(|h| h.mouth.is_some() && p.head + 1 == h.t && h.at(h.b, p.at) > 0.0)) {
        let l = &pl.levels[p.k];
        claim.pole(p.at, p.d / 2.0 + 0.1, l.z + l.h, 90);
    }
    // The floor of each hall that water keeps away from.
    let mut keep: Vec<Vec<(V2, f64)>> = vec![Vec::new(); pl.holes.len()];
    // From each hall to its own floor, and before that, while there is room,
    // from each hall through the opening to the one below, and the next.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..pl.holes.len() {
        let mut j = pl.holes[i].under;
        for _ in 0..2 {
            if let Some(u) = j {
                runs.push((i, u));
                j = pl.holes[u].under;
            }
        }
    }
    runs.extend((0..pl.holes.len()).map(|i| (i, i)));
    // While there are fewer slides than halls every hall is gone through
    // twice more, with other starts and other lines.
    let once = runs.len();
    for _ in 0..2 {
        runs.extend((0..pl.holes.len()).map(|i| (i, i)));
    }
    let mut out_on: Vec<usize> = Vec::new();
    let mut ended = vec![0usize; pl.holes.len()];
    let home_halls = set.get("hall.homes", if pl.holes.len() > 2 { rng.below(2) as f64 } else { 0.0 }) as usize;
    for (turn_of, (from_hall, i)) in runs.iter().map(|r| (r.0, r.1)).enumerate() {
        if i > 0 && i + home_halls >= pl.holes.len() || turn_of >= once && all.len() >= pl.holes.len() {
            continue;
        }
        let h = &pl.holes[from_hall];
        let through = from_hall != i;
        let base = pl.levels[pl.holes[i].b].z;
        let mut chain = vec![from_hall];
        while chain[chain.len() - 1] != i {
            chain.push(pl.holes[chain[chain.len() - 1]].under.unwrap());
        }
        let field = |p: V2, z: f64| {
            let mut v = -1.0e3;
            for c in chain.iter() {
                let c = &pl.holes[*c];
                for k in c.b..=c.t {
                    let l = &pl.levels[k];
                    if z >= l.z - 0.01 && z < l.z + l.h {
                        v = max(v, c.at(k, p));
                    }
                }
            }
            for c in chain.iter().skip(1) {
                let c = &pl.holes[*c];
                let deck = pl.levels[c.t].z;
                if let Some(s) = &c.mouth {
                    if z > deck - 2.5 && z < deck + 6.0 {
                        v = min(v, s.inside(p));
                    }
                }
            }
            v
        };
        let deep = {
            let mut v: f64 = 0.0;
            let mut u = -pl.half;
            while u < pl.half {
                let mut w = -pl.half;
                while w < pl.half {
                    v = max(v, pl.holes[i].at(pl.holes[i].b, p2(u, w)));
                    w += 2.0;
                }
                u += 2.0;
            }
            v
        };
        // Everywhere along the rim of the hall, on every gallery high enough.
        let mut from: Vec<(usize, V2, f64)> = Vec::new();
        for k in h.b + 1..=h.t {
            if pl.levels[k].z - base < 4.4 {
                continue;
            }
            for _ in 0..70 {
                let t = rng.range(0.0, TAU);
                let c = h.shape.at;
                let mut r = 0.0;
                while h.at(k, p2(c.x + r * cos(t), c.y + r * sin(t))) > 0.0 && r < 90.0 {
                    r += 0.1;
                }
                let p = p2(c.x + r * cos(t), c.y + r * sin(t));
                let e = 0.4;
                let (dx, dy) = (h.at(k, p2(p.x + e, p.y)) - h.at(k, p2(p.x - e, p.y)), h.at(k, p2(p.x, p.y + e)) - h.at(k, p2(p.x, p.y - e)));
                let g = root(dx * dx + dy * dy);
                if g < 0.2 || r < 1.0 {
                    continue;
                }
                let head = angle(dy, dx);
                let back = p2(p.x - 2.2 * dx / g, p.y - 2.2 * dy / g);
                let near_post = frame.iter().any(|q| q.k == k && dist2(q.at, back) < 1.7);
                let near_bridge = pl.levels[k].bridges.iter().any(|b| from_line(p, b.0, b.1) < b.2 / 2.0 + 3.0);
                if near_post || near_bridge || starts.iter().any(|q| q.0 == k && dist2(q.1, p) < 5.6) || pl.core(k, back) > -1.2 || from.iter().any(|q| q.0 == k && dist2(q.1, p) < 5.6) {
                    continue;
                }
                from.push((k, p, head));
            }
        }
        // From the top down at first. When a hall is gone through again it is
        // from the lowest start up, as a short slide needs less room to turn
        // in than one that falls the whole height of a narrow hall.
        from.sort_by(|a, b| if turn_of >= once { a.0.cmp(&b.0) } else { b.0.cmp(&a.0) });
        // In a tower the first are those that fall about as far as the hall
        // is wide, and the great drops come after them.
        if turn_of < once && pl.levels.len() > 12 {
            let off = |q: &(usize, V2, f64)| abs(pl.levels[q.0].z - base - 1.8 * deep);
            from.sort_by(|a, b| off(a).partial_cmp(&off(b)).unwrap());
        }
        let mut masts = flume::Masts::new();
        masts.reach = 6.0;
        masts.slab = pl.holes[i].b > 0;
        let mut rides: Vec<flume::Ride> = Vec::new();
        let ground = |x: f64, y: f64| pl.ground(i, p2(x, y));
        let mut known = 0;
        let mut tall: Vec<f64> = Vec::new();
        let mut searched = 0;
        let mut docks: Vec<crate::weave::Dock> = Vec::new();
        let mut used = vec![false; from.len()];
        let land = |p: V2, r: f64| pl.floor_in(i, p) > 1.3 + r;
        let most = if through { set.get("slide.through", 3.0) as usize } else if set.asked("slide.most") { set.get("slide.most", 0.0) as usize } else { set.get("slide.most", slides::few(4 + (deep * deep / 34.0) as usize, 20) as f64); slides::few(4 + (deep * deep / 34.0) as usize, 20) };
        // Where a slide could come out: a straight run in, and floor before it.
        let places = |claim: &Claim, rng: &mut Rng| {
            let mut v: Vec<(V2, f64, f64)> = Vec::new();
            for t in 0..6000 {
                if v.len() >= 24 {
                    break;
                }
                let e = p2(rng.range(-pl.half, pl.half), rng.range(-pl.half, pl.half));
                if !land(e, 2.4) {
                    continue;
                }
                let a = rng.range(0.0, TAU);
                let on = |d: f64, o: f64, z: f64| p3(e.x + d * cos(a) - o * sin(a), e.y + d * sin(a) + o * cos(a), base + z);
                let run_in = [13.0, 10.0, 7.5][t % 3];
                let back = (0..=ceil(run_in / 1.9) as usize).all(|i| claim.free(on(-1.9 * i as f64, 0.0, 1.3 + 0.05 * i as f64), 1.9, 1));
                if back && (1..=5).all(|i| [-1.9, 0.0, 1.9].iter().all(|o| {
                    let q = on(1.8 * i as f64, *o, 1.0);
                    land(p2(q.x, q.y), 0.0) && claim.free(q, 0.9, 1)
                })) {
                    v.push((e, a, run_in));
                }
            }
            v
        };
        let mut pads = places(&claim, rng);
        // A hall without one slide is looked through for longer, and the
        // first as long as there are fewer slides than halls. So is every
        // hall that is gone through again: one with room takes more of them.
        let few = if (i == 0 || turn_of >= once) && !through { slides::many(pl.holes.len(), all.len() + 1) - all.len() } else { 1 };
        for (n, (k, rim, head)) in (0..9).flat_map(|_| from.iter().enumerate()) {
            if used[n] || rides.len() >= most || searched > if rides.len() < few { 500 } else if through { 90 } else { slides::many(260 / (1 + pl.holes.iter().filter(|h| h.under.is_some()).count()), 90) } {
                continue;
            }
            let z = pl.levels[*k].z;
            let drop = z - base;
            // The lip of the start stands out over the hall, with the deck of
            // the start tub behind it on the gallery.
            // Most start along the rail rather than straight out from it, as
            // a line that leaves sideways needs half the room for its first
            // turn.
            // Where it leans to is where the air is free the longest.
            let ahead = |a: f64| {
                let mut u = 1.5;
                while u < 16.0 {
                    let q = p3(rim.x + (2.7 + u) * cos(a), rim.y + (2.7 + u) * sin(a), z + 0.2 - u * 0.1);
                    if !claim.free(q, 1.5, 1) {
                        break;
                    }
                    u += 1.0;
                }
                u
            };
            let mut lean = 0.0;
            let mut far = 0.0;
            for _ in 0..9 {
                let a = rng.range(-1.05, 1.05);
                let u = ahead(*head + a) + rng.range(0.0, 3.0);
                if u > far {
                    far = u;
                    lean = a;
                }
            }
            if ahead(*head + lean) < 7.0 {
                continue;
            }
            let head = &(*head + lean);
            let p = p3(rim.x + 2.7 * cos(*head), rim.y + 2.7 * sin(*head), z + 0.22);
            let mut can: Vec<(f64, usize)> = Vec::new();
            for (q, f) in kinds.iter().enumerate() {
                let y = flume::kindly(*f);
                if drop - 0.9 >= y.fall.0 * 0.85 && drop - 0.9 <= y.fall.1 * if y.slope_top > 0.25 { 1.6 } else { 3.6 } {
                    let great = matches!(*f, Funnel | Loop | Boomerang | Bowl | Halfpipe | Tantrum | Dropout);
                    let like = set.get(match *f {
                        Tube | Snake | Lightline | Constrictor | Spiral => "slide.tube",
                        Raft | Tube2 | Wide | Coaster | Zerog => "slide.raft",
                        Funnel | Bowl | Halfpipe | Boomerang | Tantrum | Saucer => "slide.great",
                        Loop | Dropout | Capsule | Speed => "slide.loop",
                        _ => "slide.open",
                    }, 0.0);
                    can.push((had[q] as f64 * 9.0 + bad[q] as f64 * 2.5 - like * 4.0 - if great { 3.0 } else { 0.0 } + rng.range(0.0, 7.0), q));
                }
            }
            can.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for (_, q) in can.iter().take(5) {
                searched += 1;
                let mut aim = h.shape.at;
                for _ in 0..30 {
                    let r = rng.range(0.0, 1.6) * h.shape.size;
                    let t = rng.range(0.0, TAU);
                    aim = p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t));
                    if land(aim, 3.0) {
                        break;
                    }
                }
                let dry = |q: V2| land(q, -0.6);
                let ask = flume::Ask {
                    family: kinds[*q], from: p, head: *head, ground: base, room: 900.0, hold: 3.4,
                    walls: Some((pl.half, pl.half)), aim: Some(aim), lanes: 0, docks: docks.clone(), land: Some(&dry), pads: pads.clone(), field: Some(&field), deep, tight: true,
                };
                let who = 100 + (turn_of * 200 + n) as u16;
                let (got, lost) = flume::design(&ask, &claim, who, rng, 60);
                let Some(r) = got else {
                    misses[0] += 1;
                    bad[*q] += 1;
                    if notes.len() < 40 && matches!(kinds[*q], Tube | Body | Tube2 | Bowl | Saucer | Constrictor) {
                        let line: Vec<String> = (0..8).map(|i| {
                            let u = i as f64 * 2.0;
                            let q = p3(p.x + u * cos(*head), p.y + u * sin(*head), p.z);
                            format!("{:.1}:{}{}{}", h.at(*k, p2(q.x, q.y)), claim.whose(q, 0.5, who), claim.whose(q, 1.5, who), claim.whose(q, 2.5, who))
                        }).collect();
                        notes.push(format!("{} {} [{}] head {:.2} level {} of {}..{} grow {}", lost.words.join(" "), lost.losses(), line.join(" "), head, k, h.b, h.t, h.grow));
                    }
                    continue;
                };
                rides.push(r);
                if flume::clearances(&rides, &masts) < 0.60 {
                    rides.pop();
                    misses[1] += 1;
                    continue;
                }
                let r = rides.pop().unwrap();
                let c = strong[(turn + all.len() + rides.len()) % 7];
                lk.shell = match rng.below(4) {
                    0 => vec![c, Mat::ShellWhite],
                    1 => vec![c, strong[(turn + all.len() + rides.len() + 2) % 6]],
                    _ => vec![c],
                };
                let mut held = None;
                for _ in 0..5 {
                    let start = *rng;
                    let mut paper = Model::new();
                    paper.lod = 1;
                    let (mut some, mut kept) = (masts.clone(), claim.clone());
                    kept.wade = true;
                    let w = flume::build(&mut paper, &r, &lk, &ground, &mut some, &mut kept, who, rng);
                    if w.unheld > 0 {
                        continue;
                    }
                    some.size();
                    rides.push(r.clone());
                    let g = flume::clearances(&rides, &some);
                    rides.pop();
                    if g >= 0.60 {
                        held = Some(start);
                        break;
                    }
                }
                let Some(mut same) = held else {
                    misses[2] += 1;
                    continue;
                };
                used[n] = true;
                claim.wade = true;
                m.storey = *k as i32;
                let w = flume::build(m, &r, &lk, &ground, &mut masts, &mut claim, who, &mut same);
                claim.wade = false;
                unheld += w.unheld;
                if let Some((d, side)) = r.dock {
                    if side > 0.0 { docks[d].left = false } else { docks[d].right = false }
                } else {
                    r.take_landing(&mut claim, base);
                    let y = flume::kindly(r.kind);
                    if r.lanes == 1 && !matches!(y.ending, flume::Ending::Trough | flume::Ending::Freefall) {
                        docks.push(crate::weave::Dock { e: r.end(), a: r.out(), half: y.envelope(), water: y.wide() * 1.6 + 2.3, left: true, right: true });
                    }
                }
                masts.size();
                for (j, q) in masts.list.iter().enumerate() {
                    if j >= known || q.top() > tall[j] + 0.05 {
                        claim.pole(q.at, max(q.dia * 0.5 + 0.02, 0.36), q.top(), who);
                        if let Some(t) = q.twin {
                            claim.pole(t, max(q.dia * 0.5 + 0.02, 0.36), q.top(), who);
                        }
                    }
                }
                tall = masts.list.iter().map(|q| q.top()).collect();
                known = masts.list.len();
                starts.push((*k, *rim, (r.gauge * 0.5 + 1.95) / cos(lean)));
                if p.z > peak.0 {
                    peak = (p.z, *rim, h.shape.at, base);
                }
                exits.push(w.exit);
                out_on.push(pl.holes[i].b);
                ended[i] += 1;
                rides.push(r);
                pads = places(&claim, rng);
                had[*q] += 1;
                break;
            }
        }
        if !rides.is_empty() {
            gap = min(gap, flume::clearances(&rides, &masts));
        }
        let (a, _, _, _) = masts.draw(m, &lk, &mut claim, 60, rng);
        props += a;
        for q in starts.iter() {
            if let Some(o) = (0..pl.holes.len()).find(|o| pl.holes[*o].b == q.0) {
                keep[o].push((q.1, 4.5));
            }
        }
        for q in masts.list.iter() {
            keep[i].push((q.at, q.dia + 1.3));
            if let Some(t) = q.twin {
                keep[i].push((t, q.dia + 1.3));
            }
        }
        for q in rides.iter() {
            for o in q.at.iter().filter(|o| o.z < base + 3.0) {
                keep[i].push((p2(o.x, o.y), q.gauge * 0.5 + 2.4));
            }
            let (e, a) = (q.end(), q.out());
            for d in 0..6 {
                keep[i].push((p2(e.x + d as f64 * 1.3 * cos(a), e.y + d as f64 * 1.3 * sin(a)), q.gauge * 0.5 + 2.4));
            }
        }
        feet.extend(masts.list.iter().map(|q| (q.at, q.foot, q.dia)));
        said.push(format!("hall {}{} over {} levels, {:.0} m high, {:.0} m wide: {} slides from {} places", from_hall + 1, if through { format!(" through to hall {}", i + 1) } else { String::new() }, h.t - h.b + 1, pl.levels[h.t].z + pl.levels[h.t].h - base, deep * 2.0, rides.len(), from.len()));
        all.extend(rides);
    }
    m.lod = fine;
    // The pools at the foot of each hall take the floor that the slides leave:
    // not where one comes out, stands on its masts or passes low.
    struct Water {
        hole: usize,
        shape: Shape,
        deep: f64,
    }
    let mut pools: Vec<Water> = Vec::new();
    for (i, h) in pl.holes.iter().enumerate() {
        let hall: f64 = {
            let mut s = 0.0;
            let mut u = -pl.half;
            while u < pl.half {
                let mut v = -pl.half;
                while v < pl.half {
                    if h.at(h.b, p2(u, v)) > 0.0 {
                        s += 4.0;
                    }
                    v += 2.0;
                }
                u += 2.0;
            }
            s
        };
        if ended[i] == 0 {
            continue;
        }
        let share = set.get("water.share", 100.0 * rng.range(0.16, 0.36)) / 100.0;
        let mut wet = 0.0;
        for _ in 0..40 {
            if wet > share * hall {
                break;
            }
            let mut best = (0.0, p2(0.0, 0.0));
            for _ in 0..60 {
                let r0 = rng.unit() * pl.half * 1.2;
                let t = rng.range(0.0, TAU);
                let q = p2(h.shape.at.x + r0 * cos(t), h.shape.at.y + r0 * sin(t));
                let mut r = min(h.at(h.b, q) - 1.9, pl.floor_in(i, q) - 3.0 + if h.under.is_none() { 1.1 } else { 0.0 });
                for o in pools.iter().filter(|o| o.hole == i) {
                    r = min(r, -o.shape.inside(q) - 2.6);
                }
                for o in keep[i].iter() {
                    r = min(r, dist2(o.0, q) - o.1);
                }
                let r = min(r, root(hall) * 0.26) * rng.range(0.5, 1.0);
                if r > best.0 {
                    best = (r, q);
                }
            }
            if best.0 < 1.7 {
                continue;
            }
            let mut a = some_part(rng, 1.0);
            a.sort = [Sort::Disc, Sort::Disc, Sort::Pill, Sort::Poly, Sort::Star][rng.below(5)];
            a.a = if a.sort == Sort::Pill { 0.5 } else { 1.0 };
            a.b = if a.sort == Sort::Star { 0.7 } else { 0.5 };
            a.wave = set.get("water.round", rng.range(0.3, 1.0));
            let deep = if h.b == 0 || pl.levels[h.b - 1].h > 5.4 { set.get("water.deep", [0.4, 0.45, 0.9, 1.2][rng.below(4)]) } else { min(set.get("water.deep", 0.4), 0.45) };
            pools.push(Water { hole: i, shape: Shape { parts: vec![a], fold: 1, soft: 0.0, size: best.0, at: best.1, turn: rng.range(0.0, TAU), lot: None }, deep });
            wet += PI * best.0 * best.0 * 0.75;
        }
    }
    // What a hall is for. Those where slides end are parks. The others are
    // villages, farms, playgrounds and market halls, as high and wide as
    // they need to be.
    let uses: Vec<usize> = (0..pl.holes.len()).map(|i| {
        let u = 1 + rng.below(4);
        if ended[i] > 0 {
            return 0;
        }
        let h = &pl.holes[i];
        if home_halls > 0 && pl.levels[h.t].z - pl.levels[h.b].z > 5.0 && u != 4 { 1 + u % 2 } else { u }
    }).collect();
    let mut plots: Vec<(usize, V2, V2, f64)> = Vec::new();
    for (i, h) in pl.holes.iter().enumerate().filter(|h| uses[h.0] > 0) {
        let z = pl.levels[h.b].z;
        for go in 0..9 {
            // The widest free place, and a plot in it, turned to the middle.
            let mut best = (0.0, h.shape.at);
            for _ in 0..500 {
                let r = root(rng.unit()) * pl.half * 1.1;
                let t = rng.range(0.0, TAU);
                let q = p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t));
                let mut v = pl.floor_in(i, q) - 1.4;
                for o in plots.iter().filter(|o| o.0 == i) {
                    v = min(v, dist2(o.1, q) - root(o.2.x * o.2.x + o.2.y * o.2.y) - 1.5);
                }
                for p in frame.iter().filter(|p| p.k == h.b) {
                    v = min(v, dist2(p.at, q) - p.d / 2.0 - 0.4);
                }
                if v > best.0 {
                    best = (v, q);
                }
            }
            let r = min(best.0, 13.5) * if go > 0 { rng.range(0.7, 1.0) } else { 1.0 };
            if r < 2.4 {
                break;
            }
            let lean = angle(h.shape.at.y - best.1.y, h.shape.at.x - best.1.x + 1e-6) + PI / 2.0;
            let a = rng.range(0.55, 0.9);
            plots.push((i, best.1, p2(r * cos(a), r * sin(a)), lean));
            keep[i].push((best.1, r + 1.0));
            let _ = z;
        }
    }
    let water = |i: usize, p: V2| pools.iter().filter(|o| o.hole == i).fold(-1.0e3, |v: f64, o| max(v, o.shape.inside(p)));

    // ---- which memory each room is given ----------------------------------
    let mut times = vec![0usize; KINDS.len()];
    let mut merged: Vec<Vec<usize>> = Vec::new();
    for k in 0..count {
        let h = pl.levels[k].h - SLAB - 0.05;
        let ids: Vec<usize> = (0..nets[k].0.rooms.len()).filter(|r| !nets[k].0.rooms[*r].niche).collect();
        for r in ids.iter() {
            let (at, turn, half) = fit(&pl, k, &nets[k].0, &nets[k].1, *r);
            let room = &mut nets[k].0.rooms[*r];
            room.at = at;
            room.turn = turn;
            room.half = half;
        }
        let net = &mut nets[k].0;
        let mut order = ids.clone();
        // The largest choose first, but the smallest that will do is for
        // changing and toilets: every level needs them.
        order.sort_by(|a, b| net.rooms[*b].area.partial_cmp(&net.rooms[*a].area).unwrap());
        let plain = order.iter().rev().find(|r| net.rooms[**r].half.x * net.rooms[**r].half.y * 4.0 > 14.0).copied();
        let mut skins = vec![0usize; net.rooms.len()];
        for r in order {
            let room = &net.rooms[r];
            let f = 4.0 * room.half.x * room.half.y;
            let mut best = (1.0e9, KINDS.len() - 1);
            for (i, q) in KINDS.iter().enumerate() {
                if i == 0 && Some(r) != plain {
                    continue;
                }
                let short = max(q.least / f, max(q.side / (2.0 * room.half.y), q.high / h));
                let s = times[i] as f64 * 8.0 + rng.range(0.0, 6.0) + if short > 1.0 { 100.0 * short } else { 0.0 } + max(f / q.most - 1.0, 0.0) * 9.0
                    - if q.least > 90.0 && f > 150.0 { 2.5 } else { 0.0 };
                let s = if i == 0 { -1.0e3 } else { s };
                if s < best.0 {
                    best = (s, i);
                }
            }
            times[best.1] += 1;
            net.rooms[r].kind = best.1;
            // Now and then it is dressed as another memory.
            skins[r] = if best.1 > 0 && rng.chance(0.28) { 1 + rng.below(KINDS.len() - 1) } else { best.1 };
        }
        merged.push(skins);
    }

    // ---- floors, walls and what is in the rooms ----------------------------
    let look = Skin {
        form: set.get("window.form", rng.below(4) as f64) as usize,
        wide: set.get("window.wide", rng.range(3.4, 12.0)),
        share: set.get("window.share", rng.range(42.0, 86.0)) / 100.0,
        round: set.get("window.round", rng.range(1.5, 3.6)),
        lean: set.get("window.lean", if rng.chance(0.5) { rng.range(-45.0, 45.0) } else { 0.0 }) / 100.0,
        egg: set.get("window.egg", rng.range(-0.45, 0.45)),
        wild: set.get("window.wild", rng.range(0.0, 60.0)) / 100.0,
        mats: {
            // One material for the whole, a second that goes with it, and only
            // now and then a colour, on few places.
            let (a, b) = [(white, white), (white, Mat::Oak), (Mat::Limestone, Mat::ClayTile), (Mat::Titanium, white), (Mat::ClayTile, Mat::Limestone), (Mat::Oak, white), (Mat::Concrete, Mat::Bronze), (white, Mat::Limestone), (Mat::Plaster, Mat::Oak)][rng.below(9)];
            [a, b, if rng.chance(0.3) { kit[0] } else { a }]
        },
        seed: rng.next() % 9000,
        band: rng.range(5.0, 16.0),
        high: set.get("glass.high", 3.2),
        used: std::cell::Cell::new((0, 0.0)),
    };
    // Where only so many sheets of glass are at hand, the windows are made
    // small enough for them.
    let mut look = look;
    if set.asked("glass.count") {
        let wall: f64 = nets.iter().zip(pl.levels.iter()).map(|(n, l)| n.0.skin.iter().map(|s| dist2(s.a, s.b)).sum::<f64>() * l.h).sum();
        let have = set.get("glass.count", 0.0) * set.get("glass.panel", 1.5) * look.high;
        look.share = min(look.share, 0.62 * have / max(wall, 1.0));
    }
    let brow = Brow {
        deep: set.get("brow.deep", if rng.chance(0.85) { rng.range(0.9, 2.4) } else { 0.0 }),
        wave: set.get("brow.wave", rng.range(0.0, 90.0)) / 100.0,
        green: set.get("brow.green", rng.range(0.0, 70.0)) / 100.0,
        seed: rng.next() % 9000,
    };
    let loud = rng.chance(0.25);
    let glass_wide = set.get("glass.panel", 1.5);
    let canopy = set.get("exit.canopy", rng.range(1.4, 3.2));
    let on_roof = set.get("tree.roof", rng.range(30.0, 90.0)) / 100.0;
    let tree_high = set.get("tree.high", rng.range(5.0, 10.0));
    let tree_sort = [0u8, 0, 1, 2][rng.below(4)];
    let mut on_top = 0;
    let mut machines: Vec<V2> = Vec::new();
    let air_flow = set.get("air.flow", 5.0);
    let duct_mat = [Mat::Chrome, Mat::Titanium, white, kit[2]][rng.below(4)];
    let mut aired = (0usize, 0usize, 0.0);
    let leaves = m.leaves;
    let way_mat = [Mat::Limestone, Mat::Tile, Mat::FloorStone, Mat::Rubber, Mat::Rug, Mat::FloorWood, Mat::ClayTile][rng.below(7)];
    let hall_mat = [Mat::WetDeck, Mat::Limestone, Mat::ClayTile, Mat::PoolTile, Mat::Mosaic][rng.below(5)];
    let rail = rng.below(3);
    let mut people = 0.0;
    let mut whole_area = 0.0;
    let mut longest: f64 = 0.0;
    let mut lost = 0;
    let mut words: Vec<String> = Vec::new();
    let mut loose = 0usize;
    let mut eyes: Vec<(String, V3, V2)> = Vec::new();
    for k in 0..count {
        let (z, h) = (pl.levels[k].z, pl.levels[k].h);
        let (net, of) = &mut nets[k];
        m.storey = k as i32;
        m.storeys.push(Storey { level: z, height: h });
        let (panes, rails, fronts) = (panels(&net.skin, glass_wide, false), panels(&net.edges, 1.25, false), panels(&net.fronts, 1.3, true));
        let id = |c: usize, s: i32| of[c].iter().find(|f| f.0 == s).map(|f| f.1).unwrap_or(NONE);
        // What each floor is made of.
        m.el(Kind::Slab, "floor");
        let island = rng.next() % 9000;
        lay(m, &pl, net, z, true, &|code, c, p| {
            if code == HALL || code == SHAFT {
                return None;
            }
            let r = if code >= 0 { id(c, code) } else { WAY };
            if r < 0 || net.rooms[r as usize].niche {
                return Some(way_mat);
            }
            let (a, b, f) = KINDS[merged[k][r as usize]].floor;
            let o = net.rooms[r as usize].at;
            let q = turned(p2(p.x - o.x, p.y - o.y), -net.rooms[r as usize].turn);
            let (i, j) = ((q.x / 1.3 + 100.0).floor() as i64, (q.y / 1.3 + 100.0).floor() as i64);
            let other = match f {
                memory::Floor::Plain => false,
                memory::Floor::Check => (i + j) % 2 == 0,
                memory::Floor::Stripe => i % 2 == 0,
                memory::Floor::Rings => (root(q.x * q.x + q.y * q.y) / 1.6).floor() as i64 % 2 == 0,
                memory::Floor::Islands => noise(p.x / 3.2, p.y / 3.2, island) > 0.56,
                memory::Floor::Diamond => (i + j) % 4 == 0 || (i - j) % 4 == 0,
                memory::Floor::Dots => i % 3 == 0 && j % 3 == 0,
            };
            Some(if other { b } else { a })
        });
        // The screed under the floor of the halls reaches to the corridor.
        lay(m, &pl, net, z - 0.012, true, &|code, _, p| {
            let i = pl.holes.iter().position(|h| h.b == k && h.at(k, p) > -1.0)?;
            if code == HALL && water(i, p) < -1.6 && exits.iter().zip(out_on.iter()).all(|e| *e.1 != k || e.0.inside(p.x, p.y) < -1.6) { Some(hall_mat) } else { None }
        });
        // The floor of the halls on this level, in two stones, with its pools.
        for (i, hole) in pl.holes.iter().enumerate().filter(|h| h.1.b == k) {
            let wave = rng.range(4.0, 9.0);
            let style = rng.below(4);
            let seed = rng.next() % 9000;
            let c = hole.shape.at;
            let g = move |p: V2| match style {
                0 => sin(dist2(p, c) * PI / wave) * wave / PI,
                1 => (noise(p.x / wave, p.y / wave, seed) - 0.5) * wave,
                2 => sin((p.x + 1.6 * sin(p.y * 0.5)) * PI / wave) * wave / PI,
                _ => sin(12.0 * angle(p.y - c.y, p.x - c.x + 1e-6)) * max(dist2(p, c), 1.0) / 12.0,
            };
            let dry = |p: V2| {
                let mut v = min(hole.at(k, p) + 0.02, -water(i, p));
                for (e, _) in exits.iter().zip(out_on.iter()).filter(|e| *e.1 == k) {
                    v = min(v, -e.inside(p.x, p.y));
                }
                v
            };
            // Exits of other levels do not cut this floor.
            let on = |p: V2| if hole.at(k, p) > -0.5 { min(dry(p), pl.floor_in(i, p) + 0.02) } else { -1.0 };
            m.el(Kind::Slab, "hall floor finish");
            let green = uses[i] == 1 || uses[i] == 2;
            // Grass, with a paved way round every plot.
            let g = |p: V2| if green {
                plots.iter().filter(|o| o.0 == i).fold(-1.0e3, |v: f64, o| {
                    let q = turned(p2(p.x - o.1.x, p.y - o.1.y), -o.3);
                    let d = max(abs(q.x) - o.2.x, abs(q.y) - o.2.y);
                    max(v, 0.9 - abs(d - 0.7))
                }).max(1.7 - pl.floor_in(i, p))
            } else { g(p) };
            sheet(m, pl.half, 0.9, if green { Mat::Paving } else { hall_mat }, &|p| min(on(p), g(p)), &|_| z, true);
            sheet(m, pl.half, 0.9, if green { Mat::Grass } else if hall_mat == Mat::Limestone { Mat::ClayTile } else { Mat::Limestone }, &|p| min(on(p), -g(p)), &|_| z, true);
            for o in pools.iter().filter(|o| o.hole == i) {
                m.el(Kind::Slab, "pool floor");
                // Over a corridor of the level below its floor is of glass.
                let below = |p: V2| if k > 0 { min(pl.corr(k - 1, p), pl.levels[k - 1].out.inside(p)) } else { -1.0 };
                let rim = sheet(m, pl.half, 0.9, Mat::PoolTile, &|p| min(o.shape.inside(p), -below(p)), &|_| z - o.deep, true);
                let _ = rim;
                if k > 0 {
                    sheet(m, pl.half, 0.9, Mat::Glass, &|p| min(o.shape.inside(p), below(p)), &|_| z - o.deep, true);
                    m.el(Kind::Slab, "pool tank from below");
                    sheet(m, pl.half, 0.9, Mat::Aqua, &|p| min(o.shape.inside(p), -below(p)), &|_| z - o.deep - 0.2, false);
                }
                m.el(Kind::Slab, "pool water");
                let rim = sheet(m, pl.half, 0.9, Mat::Pool, &|p| o.shape.inside(p), &|_| z - 0.06, true);
                m.el(Kind::Slab, "pool wall");
                for (a, b) in rim {
                    m.quad(Mat::PoolTile, p3(a.x, a.y, z - o.deep), p3(b.x, b.y, z - o.deep), p3(b.x, b.y, z), p3(a.x, a.y, z));
                    let l = along(a, b);
                    m.block(Mat::Limestone, &l, 0.0, l.l, -0.02, 0.28, z - 0.02, z + 0.035);
                    if k > 0 {
                        m.quad(Mat::Aqua, p3(b.x, b.y, z - o.deep - 0.2), p3(a.x, a.y, z - o.deep - 0.2), p3(a.x, a.y, z - SLAB), p3(b.x, b.y, z - SLAB));
                    }
                }
            }
        }
        // The underside, which is the ceiling of the level below.
        if k > 0 {
            m.el(Kind::Slab, "underside of the floor");
            lay(m, &pl, net, z - SLAB, false, &|code, _, _| if code == HALL || code == SHAFT { None } else { Some(Mat::Whitewash) });
            for (i, hole) in pl.holes.iter().enumerate().filter(|h| h.1.b == k) {
                sheet(m, pl.half, 0.9, Mat::Whitewash, &|p| if hole.at(k, p) > -0.5 { min(pl.floor_in(i, p) + 0.02, -water(i, p)) } else { -1.0 }, &|_| z - SLAB, false);
            }
        }
        m.el(Kind::Slab, "edge of the floor");
        for s in net.skin.iter().chain(net.edges.iter()) {
            m.quad(if s.r == AIR { kit[k % 3] } else { white }, p3(s.a.x, s.a.y, z - SLAB), p3(s.b.x, s.b.y, z - SLAB), p3(s.b.x, s.b.y, z), p3(s.a.x, s.a.y, z));
        }

        // The rooms are recorded, so that their doors and ways can be judged.
        let cap = pl.cores.iter().filter(|c| c.top >= k).count() as f64 * 235.0;
        let area: f64 = net.rooms.iter().map(|r| r.area).sum::<f64>() + net.way_area + net.hall_area;
        whole_area += area;
        // Nobody is let in for whom the stairs are too narrow.
        let load = max(area / cap, 4.65);
        people += area / load;
        longest = max(longest, net.far.0);
        lost += net.lost;
        let flat = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
        let d = pl.cores.iter().find(|c| c.top >= k).map(|c| c.door()).unwrap_or(p2(0.0, 0.0));
        let way = m.space("corridor and gallery", d.x - 1.0, d.y - 1.0, d.x + 1.0, d.y + 1.0, h - SLAB, load, false);
        let mut parts = net.parts(&pl, &of);
        // What the coarse net left of a room inside a shaft is cut off along
        // the four sides of it.
        for c in pl.cores.iter().filter(|c| c.top >= k) {
            for room in parts.iter_mut() {
                let mut out: Vec<Vec<V2>> = Vec::new();
                for ring in room.iter() {
                    if ring.iter().all(|p| dist2(*p, c.at) > 7.0) {
                        out.push(ring.clone());
                        continue;
                    }
                    let mut rest = ring.clone();
                    for (nx, ny, d) in [(1.0, 0.0, HW), (-1.0, 0.0, HW), (0.0, 1.0, HD), (0.0, -1.0, HD)] {
                        let far = |p: &V2| {
                            let q = turned(p2(p.x - c.at.x, p.y - c.at.y), -c.turn);
                            q.x * nx + q.y * ny - d
                        };
                        let beyond = halved(&rest, &far);
                        if beyond.len() > 2 {
                            out.push(beyond);
                        }
                        rest = halved(&rest, &|p| -far(p));
                    }
                }
                *room = out;
            }
        }
        m.spaces[way].parts = parts[net.rooms.len()].clone();
        m.spaces[way].area = net.way_area + net.hall_area + net.rooms.iter().filter(|r| r.niche && !r.shut).map(|r| r.area).sum::<f64>();
        let mut ids = vec![way; net.rooms.len()];
        for (i, r) in net.rooms.iter().enumerate().filter(|r| !r.1.niche) {
            m.frame = Frame { x: r.at.x, y: r.at.y, z: 0.0, c: cos(r.turn), s: sin(r.turn) };
            ids[i] = m.space(KINDS[r.kind].name, -r.half.x, -r.half.y, r.half.x, r.half.y, h - SLAB, load, false);
            // What is left of the floor after the stair shafts are cut out.
            let left: f64 = parts[i].iter().map(|t| (0..t.len()).map(|j| {
                let (p, q) = (t[j], t[(j + 1) % t.len()]);
                (p.x * q.y - q.x * p.y) / 2.0
            }).sum::<f64>().abs()).sum();
            m.spaces[ids[i]].area = if left > 0.0 { left } else { r.area };
            m.spaces[ids[i]].parts = parts[i].clone();
            m.frame = flat;
        }
        for c in pl.cores.iter().filter(|c| c.top >= k) {
            m.frame = Frame { x: c.at.x, y: c.at.y, z: 0.0, c: cos(c.turn), s: sin(c.turn) };
            let s = m.space("exit stair", -HW + 0.2, -HD + 0.2, 0.2, HD - 0.2, h - SLAB, 0.0, false);
            m.spaces[s].exit = true;
            let x = -HW + 0.2 + 0.68 + 0.6;
            m.link(way, s, x, -HD + 0.1, 1.2);
            m.line(2, p2(x - 0.6, -HD + 0.1), p2(x + 0.6, -HD + 0.1), 0.2);
            for (a, b) in [(p2(-HW, HD - 0.1), p2(HW, HD - 0.1)), (p2(-HW + 0.1, -HD), p2(-HW + 0.1, HD)), (p2(HW - 0.1, -HD), p2(HW - 0.1, HD)), (p2(-HW, -HD + 0.1), p2(x - 0.6, -HD + 0.1)), (p2(x + 0.6, -HD + 0.1), p2(HW, -HD + 0.1)), (p2(0.3, -HD), p2(0.3, HD))] {
                m.line(0, a, b, 0.2);
            }
            m.frame = flat;
        }
        // The walls between rooms run on until they meet the wall of the
        // corridor or the outer wall.
        for i in 0..net.walls.len() {
            for end in 0..2 {
                let p = if end == 0 { net.walls[i].a } else { net.walls[i].b };
                let mut best = (0.45, p);
                for s in panes.iter().chain(fronts.iter()) {
                    let g = along(s.a, s.b);
                    let u = limit((p.x - s.a.x) * g.dx + (p.y - s.a.y) * g.dy, 0.0, g.l);
                    let q = g.flat(u, 0.0);
                    if dist2(p, q) < best.0 {
                        best = (dist2(p, q), q);
                    }
                }
                if end == 0 { net.walls[i].a = best.1 } else { net.walls[i].b = best.1 }
            }
        }
        let (net, of) = (&*net, &*of);
        let mut opens: Vec<Vec<V2>> = vec![Vec::new(); net.doors.len()];
        for s in net.walls.iter().chain(fronts.iter()) {
            for (i, d) in net.doors.iter().enumerate() {
                if let Some((p, q)) = within(s.a, s.b, d.at, d.w / 2.0) {
                    opens[i].extend([p, q]);
                }
            }
        }
        for (i, d) in net.doors.iter().enumerate() {
            // The opening from the one end to the other, as it was cut.
            let wide = widest(&opens[i], d.at);
            m.line(2, wide.1, wide.2, 0.2);
            let d = Door { at: p2((wide.1.x + wide.2.x) / 2.0, (wide.1.y + wide.2.y) / 2.0), a: d.a, b: d.b, w: wide.0 };
            m.link(ids[d.a], if d.b >= 0 { ids[d.b as usize] } else { way }, d.at.x, d.at.y, d.w);
        }

        // Walls. Each room has its own colours on its own side.
        let top = z + h - SLAB;
        let dado = rng.range(0.9, 1.5);
        let way_wall = (white, [white, kit[2], kit[0]][rng.below(3)]);
        let holes: Vec<(V2, f64)> = net.doors.iter().map(|d| (d.at, d.w / 2.0)).collect();
        let face = |r: i32| if r >= 0 && !net.rooms[r as usize].niche { KINDS[merged[k][r as usize]].wall } else { way_wall };
        for (s, front) in net.walls.iter().map(|s| (s, false)).chain(fronts.iter().map(|s| (s, true))) {
            let g = along(s.a, s.b);
            let (mut a, mut b) = (face(s.l), face(s.r));
            if !front {
                let q = g.flat(g.l / 2.0, -0.2);
                if place(&pl, k, net, of, q) == s.r {
                    std::mem::swap(&mut a, &mut b);
                }
            }
            let glass = if front && s.l >= 0 && s.r != SHAFT { KINDS[net.rooms[s.l as usize].kind].open } else { 0.0 };
            for (p, q) in all_without(s.a, s.b, &holes) {
                m.line(0, p, q, 0.2);
                if glass > 0.0 && noise(p.x * 0.35, p.y * 0.35, look.seed) < glass * 0.9 {
                    m.el(Kind::Partition, "glass front");
                    let l = along(p, q);
                    let sill = if glass > 0.9 { 0.12 } else { 0.5 };
                    m.block(a.1, &l, 0.0, l.l, -0.1, 0.1, z, z + sill);
                    m.block(Mat::Glass, &l, 0.0, l.l, -0.015, 0.015, z + sill, z + 2.7);
                    m.block(Mat::DarkMetal, &l, -0.02, 0.03, -0.05, 0.05, z + sill, z + 2.7);
                    m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.06, 0.06, z + 2.7, z + 2.8);
                    if top - z > 2.85 {
                        wall(m, p, q, z + 2.8, top, a, b, 0.0);
                    }
                } else {
                    m.el(Kind::Wall, "wall between rooms");
                    wall(m, p, q, z, top, a, b, dado);
                }
            }
            for (q, r) in holes.iter() {
                if let Some((p, q)) = within(s.a, s.b, *q, *r) {
                    let high = if *r > 1.1 { min(3.2, top - z - 0.1) } else { 2.3 };
                    m.el(Kind::Wall, "wall over the opening");
                    wall(m, p, q, z + high, top, a, b, 0.0);
                    m.el(Kind::Ornament, "frame of the opening");
                    m.block(kit[k % 3], &along(p, q), -0.02, dist2(p, q) + 0.02, -0.14, 0.14, z + high - 0.08, z + high);
                }
            }
        }
        // The outer wall, and the ways out to the street.
        // Where along the wall each panel begins, and how long the whole is.
        let mut runs: Vec<(f64, f64)> = Vec::new();
        for (i, s) in panes.iter().enumerate() {
            let on = i > 0 && dist2(panes[i - 1].b, s.a) < 0.006;
            runs.push((if on { runs[i - 1].0 + dist2(panes[i - 1].a, panes[i - 1].b) } else { 0.0 }, 0.0));
        }
        for i in (0..panes.len()).rev() {
            let end = i + 1 == panes.len() || runs[i + 1].0 == 0.0;
            runs[i].1 = if end { runs[i].0 + dist2(panes[i].a, panes[i].b) } else { runs[i + 1].1 };
        }
        for (s, run) in panes.iter().zip(runs.iter()) {
            let ways: Vec<(V2, f64)> = pl.levels[k].ways.iter().map(|q| (*q, 1.05)).collect();
            for (p, q) in all_without(s.a, s.b, &ways) {
                let glass = facade(m, &look, p, q, (run.0 + dist2(s.a, p), run.1), z, z + h - if k + 1 < count { SLAB } else { 0.0 }, k);
                // The line is cut where a wall between two rooms meets it.
                let g = along(p, q);
                let mut cuts = vec![0.0, g.l];
                for w in net.walls.iter() {
                    for e in [w.a, w.b] {
                        let u = (e.x - p.x) * g.dx + (e.y - p.y) * g.dy;
                        if u > 0.02 && u < g.l - 0.02 && dist2(g.flat(u, 0.0), e) < 0.05 {
                            cuts.push(u);
                        }
                    }
                }
                cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
                for i in 1..cuts.len() {
                    m.line(if glass { 1 } else { 0 }, g.flat(cuts[i - 1], 0.0), g.flat(cuts[i], 0.0), 0.2);
                }
            }
            for (w, r) in ways.iter() {
                if let Some((p, q)) = within(s.a, s.b, *w, *r) {
                    facade(m, &look, p, q, (run.0 + dist2(s.a, p), run.1), z + 2.5, z + h - if k + 1 < count { SLAB } else { 0.0 }, k);
                    m.el(Kind::Ornament, "canopy over the way out");
                    m.block(kit[1], &along(p, q), -0.05, dist2(p, q) + 0.05, 0.0, canopy, z + 2.5, z + 2.62);
                }
            }
        }
        brows(m, &pl, &panes, &brow, k, look.mats[0], if loud { kit[0] } else { look.mats[0] }, rng);
        for w in pl.levels[k].ways.iter() {
            let mut ends = Vec::new();
            for s in panes.iter() {
                if let Some((p, q)) = within(s.a, s.b, *w, 1.05) {
                    ends.extend([p, q]);
                }
            }
            let (l, p, q) = widest(&ends, *w);
            m.line(2, p, q, 0.2);
            m.link(way, OUTSIDE, (p.x + q.x) / 2.0, (p.y + q.y) / 2.0, l);
        }
        // Guards along every edge, open only where a slide begins.
        let gates: Vec<(V2, f64)> = starts.iter().filter(|s| s.0 == k).map(|s| (s.1, s.2)).collect();
        m.el(Kind::Railing, "guard");
        m.check("guard.height", 1.12, 1.067, false);
        for s in rails.iter() {
            for (p, q) in all_without(s.a, s.b, &gates) {
                let l = along(p, q);
                match rail {
                    0 => m.block(Mat::Glass, &l, 0.0, l.l, -0.08, -0.066, z + 0.05, z + 1.05),
                    1 => {
                        let n = ceil(l.l / 0.12) as usize;
                        for i in 0..n {
                            let u = l.l * (i as f64 + 0.5) / n as f64;
                            m.block(kit[k % 3], &l, u - 0.008, u + 0.008, -0.085, -0.065, z + 0.04, z + 1.07);
                        }
                    }
                    _ => m.block(white, &l, -0.01, l.l + 0.01, -0.16, -0.04, z, z + 1.05),
                }
                m.block(if rail == 2 { Mat::Oak } else { Mat::Chrome }, &l, -0.01, l.l + 0.01, -0.15, -0.05, z + 1.07, z + 1.12);
                m.block(Mat::Chrome, &l, -0.02, 0.02, -0.1, -0.06, z, z + 1.07);
                m.line(5, p, q, 0.05);
            }
        }
        // Bridges hang between two trusses under their edges.
        for (a, b, w) in pl.levels[k].bridges.iter() {
            let l = along(*a, *b);
            let deep = limit(l.l / 18.0, 0.5, 1.9);
            let need = (1.35 * DEAD + 1.5 * LIVE) * w / 2.0 * l.l * l.l / 8.0 / (0.92 * deep * 355.0e3);
            let t = max(root(need / 0.24), 0.1);
            m.check("struct.beam", need / (0.24 * t * t), 1.0, true);
            truss_line(m, &l, -w / 2.0 + 0.2, z - SLAB, deep, t, lk.frame);
            truss_line(m, &l, w / 2.0 - 0.2, z - SLAB, deep, t, lk.frame);
        }

        if k == 0 || !m.bare {
            let a = ducts(m, &pl, net, &frame, k, air_flow, duct_mat);
            aired = (aired.0 + a.0, aired.1 + a.1, aired.2 + a.2);
        }
        // Every room is filled by its own rule. In a very high house each level
        // gets its share of detail, so that the whole can still be drawn.
        let begun = m.triangles();
        let budget = if count > 9 { 1_900_000 / count } else { usize::MAX };
        let full = m.bare;
        let clear = h - SLAB - 0.05;
        let mut list: Vec<String> = Vec::new();
        for (i, r) in net.rooms.iter().enumerate() {
            if r.niche {
                continue;
            }
            let kind = &KINDS[r.kind];
            let dress = &KINDS[merged[k][i]];
            list.push(if r.kind == merged[k][i] { format!("{} {:.0} m2", kind.name, r.area) } else { format!("{} dressed as {} {:.0} m2", kind.name, dress.name, r.area) });
            let col = {
                let n = rng.below(8);
                [strong[n], strong[(n + 2 + rng.below(2)) % 8], strong[(n + 5) % 8]]
            };
            // The door side is always in front.
            let mut turn = r.turn;
            let main = r.doors.first().map(|d| net.doors[*d].at);
            if let Some(d) = main {
                if turned(p2(d.x - r.at.x, d.y - r.at.y), -turn).y > 0.0 {
                    turn += PI;
                }
            }
            let (c, s) = (cos(turn), sin(turn));
            m.frame = Frame { x: r.at.x, y: r.at.y, z, c, s };
            let at = memory::At { x: r.half.x - 0.15, y: r.half.y - 0.15, h: min(clear, 9.0), col };
            let mut taken: memory::Taken = Vec::new();
            for d in r.doors.iter() {
                let q = turned(p2(net.doors[*d].at.x - r.at.x, net.doors[*d].at.y - r.at.y), -turn);
                taken.push((q, net.doors[*d].w / 2.0 + 1.2));
            }
            for p in frame.iter().filter(|p| p.k == k) {
                let q = turned(p2(p.at.x - r.at.x, p.at.y - r.at.y), -turn);
                if abs(q.x) < r.half.x + 9.0 && abs(q.y) < r.half.y + 9.0 {
                    taken.push((q, p.d / 2.0 + 0.3));
                }
            }
            // What is too small for its kind stays an empty niche to sit in.
            let spare = m.triangles() - begun > budget;
            m.bare = full || spare;
            if !m.bare && 2.0 * r.half.y > kind.side * 0.7 && 4.0 * r.half.x * r.half.y > kind.least * 0.55 {
                (kind.draw)(m, &at, &mut taken, rng);
            }
            m.frame = flat;
            // Loose things on the floor that is left.
            let want = (kind.thick * r.area / 100.0 + 0.5) as usize;
            let mut put = 0;
            for _ in 0..if m.bare || kind.fill.is_empty() { 0 } else { 160 } {
                if put >= want {
                    break;
                }
                let name = kind.fill[rng.below(kind.fill.len())];
                let Some(th) = THINGS.iter().find(|t| t.name == name) else { continue };
                if th.high > clear {
                    continue;
                }
                let cell = r.cells[rng.below(r.cells.len())];
                let q = p2(-pl.half + ((cell % net.n) as f64 + rng.unit()) * CELL, -pl.half + ((cell / net.n) as f64 + rng.unit()) * CELL);
                let o = turned(p2(q.x - r.at.x, q.y - r.at.y), -turn);
                let far = th.r + 0.25;
                if taken.iter().any(|t| dist2(t.0, o) < t.1 + th.r) || !(0..10).all(|j| {
                    let a = j as f64 / 10.0 * TAU;
                    place(&pl, k, net, of, p2(q.x + far * cos(a), q.y + far * sin(a))) == i as i32
                }) {
                    continue;
                }
                things::put(m, th, p3(q.x, q.y, z), rng.range(0.0, TAU), &col, rng);
                taken.push((o, th.r));
                put += 1;
                loose += 1;
            }
            // Light.
            lights(m, r, dress.light, z + clear, clear, turn, &col, &|p| place(&pl, k, net, of, p) == i as i32, rng);
            if let Some(d) = main {
                let l = max(dist2(d, r.at), 0.1);
                let e = p2(d.x + (r.at.x - d.x) / l * 1.2, d.y + (r.at.y - d.y) / l * 1.2);
                eyes.push((kind.name.to_string(), p3(e.x, e.y, z + 1.6), r.at));
            }
        }
        m.bare = full;
        words.push(format!("level {}: {}", k + 1, list.join(", ")));
        // Lamps along the corridors.
        m.el(Kind::Ornament, "corridor lamp");
        for (l, _) in pl.levels[k].paths.iter() {
            for i in 1..l.len() {
                let g = along(l[i - 1], l[i]);
                let n = (g.l / 4.0) as usize;
                for j in 0..n {
                    let q = g.flat((j as f64 + 0.5) * 4.0, 0.0);
                    if pl.code(k, q) == WAY && pl.levels[k].out.inside(q) > 0.6 {
                        m.lathe(Mat::Lamp, q.x, q.y, &[(0.0, top - 0.09), (0.24, top - 0.07), (0.26, top)], 14, 0.0, TAU, 1);
                    }
                }
            }
        }
        for c in pl.cores.iter().filter(|c| c.top >= k) {
            draw_core(m, &pl, c, k, kit[1]);
        }
        // Columns, with a head that spreads the load into the floor above.
        m.el(Kind::Column, "column");
        for p in frame.iter().filter(|p| p.k == k) {
            m.check("struct.column", p.load / (24.0e3 * PI * p.d * p.d / 4.0), 1.0, true);
            let r = p.d / 2.0;
            let foot = if p.open { if k == 0 { -0.3 } else { z - SLAB } } else { z };
            let up = z + h - if k + 1 < count { SLAB } else { 0.05 };
            if pl.levels[k].out.inside(p.at) > -0.25 && p.open {
                // It would stand in the wall: it is a part of the wall there.
                continue;
            }
            m.lathe(if p.open { white } else { Mat::Concrete }, p.at.x, p.at.y, &[(r, foot), (r, up - 0.9)], 18, 0.0, TAU, 1);
            for (to, load) in p.arms.iter() {
                let (a, b) = (p3(p.at.x, p.at.y, foot), p3(to.x, to.y, z + h - 0.1));
                let l = len(sub(b, a));
                // Steel tube filled with concrete, pressed at 60 N/mm2 at the most.
                let w = max(root(load * l / h / 60.0e3 / PI), l / 60.0);
                m.el(Kind::Column, "raking column");
                m.limb(lk.frame, a, b, w, w, 16);
            }
            if p.head > k {
                m.lathe(if p.open { white } else { Mat::Concrete }, p.at.x, p.at.y, &[(r, up - 0.9), (r, up + SLAB)], 18, 0.0, TAU, 1);
                continue;
            }
            m.el(Kind::Column, "head of a column");
            m.lathe(if p.open { white } else { Mat::Concrete }, p.at.x, p.at.y, &[(r, up - 0.9), (r + 0.7, up)], 18, 0.0, TAU, 1);
            m.el(Kind::Column, "column");
            m.drum(kit[(k + 1) % 3], p.at.x, p.at.y, r + 0.02, foot + 0.02, foot + if p.open { 0.1 } else { 1.1 }, 18);
        }
        m.check("struct.slab", bay / (SLAB - 0.04) / 36.0, 1.0, true);

        // Where the level above is smaller, this one has a roof to sit on.
        let next = |p: V2| if k + 1 < count { pl.levels[k + 1].out.inside(p) } else { -50.0 };
        let light = |p: V2| pl.holes.iter().filter(|h| h.t == k && h.truss == 0.0 && h.mouth.is_none()).fold(-1.0e3, |v: f64, h| max(v, h.at(k, p)));
        let on = |p: V2| min(pl.levels[k].out.inside(p), min(-next(p), -light(p)));
        let zr = z + h;
        let any = if k + 1 < count { (0..net.n * net.n).any(|c| net.whole[c] != NONE && next(p2(-pl.half + (c % net.n) as f64 * CELL, -pl.half + (c / net.n) as f64 * CELL)) < -0.8) } else { true };
        if any {
            m.el(Kind::Roof, "roof garden");
            let seed = rng.next() % 9000;
            let green = |p: V2| (noise(p.x / 7.0, p.y / 7.0, seed) - 0.42) * 7.0;
            sheet(m, pl.half, 1.3, Mat::Grass, &|p| min(on(p), green(p)), &|_| zr, true);
            sheet(m, pl.half, 1.3, Mat::Paving, &|p| min(on(p), -green(p)), &|_| zr, true);
            let rim = sheet(m, pl.half, 1.3, Mat::Whitewash, &|p| on(p), &|_| zr - SLAB, false);
            m.el(Kind::Railing, "parapet");
            for (a, b) in rim {
                let q = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let l = along(a, b);
                if abs(next(q)) > 0.4 || k + 1 == count {
                    m.block(white, &l, -0.01, l.l + 0.01, 0.0, 0.18, zr - SLAB, zr + if light(q) > -0.4 { 0.3 } else { 1.1 });
                }
            }
        }
        // The machines that clean, warm and cool the air stand on the roof
        // beside the stairs, over columns, away from the edge.
        if k + 1 == count && !m.bare {
            for c in pl.cores.iter().filter(|c| c.top >= k) {
                let Some(p) = frame.iter().filter(|p| p.k == k && on(p.at) > 3.4 && pl.core(k, p.at) < -2.6).min_by(|a, b| dist2(a.at, c.at).partial_cmp(&dist2(b.at, c.at)).unwrap()) else { continue };
                if machines.iter().any(|q: &V2| dist2(*q, p.at) < 7.0) {
                    continue;
                }
                machines.push(p.at);
                m.frame = Frame { x: p.at.x, y: p.at.y, z: zr, c: cos(c.turn), s: sin(c.turn) };
                m.el(Kind::Duct, "air handling unit");
                m.cube(Mat::DarkMetal, -2.5, -1.0, 0.0, 2.5, 1.0, 0.2);
                m.cube(Mat::ShellWhite, -2.6, -1.1, 0.2, 2.6, 1.1, 2.2);
                for i in 0..4 {
                    m.cube(Mat::DarkMetal, -2.5 + 1.3 * i as f64, -1.13, 0.35, -1.4 + 1.3 * i as f64, -1.1, 2.05);
                }
                for x in [-1.3, 1.3] {
                    m.tube(Mat::DarkMetal, x, 0.0, 0.72, 0.8, 2.2, 2.55, 24, 0.0, TAU);
                    m.drum(Mat::Chrome, x, 0.0, 0.16, 2.3, 2.42, 12);
                    for b in 0..5 {
                        let t = b as f64 / 5.0 * TAU;
                        m.bar(Mat::Chrome, p3(x, 0.0, 2.36), p3(x + 0.7 * cos(t), 0.7 * sin(t), 2.36), 0.16, 0.03);
                    }
                }
                m.limb(duct_mat, p3(2.5, 0.0, 1.2), p3(3.3, 0.0, 1.2), 0.45, 0.45, 14);
                m.limb(duct_mat, p3(3.0, 0.0, 1.4), p3(3.0, 0.0, -0.05), 0.45, 0.45, 14);
                m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
            }
        }
        // Trees stand where a column stands under them, in a tub that spreads
        // over its head: no other place on a roof carries so much earth.
        for p in frame.iter().filter(|p| p.k == k && !p.open) {
            if m.bare || on_top > 40 || !rng.chance(on_roof) || on(p.at) < 1.9 || pl.core(k, p.at) > -1.6 || machines.iter().any(|q| dist2(*q, p.at) < 5.0) {
                continue;
            }
            on_top += 1;
            let r = rng.range(1.0, 1.5);
            m.el(Kind::Tree, "tub over a column");
            m.lathe(white, p.at.x, p.at.y, &[(r * 0.7, zr), (r, zr + 0.75), (r - 0.1, zr + 0.75)], 24, 0.0, TAU, 1);
            m.drum(Mat::Earth, p.at.x, p.at.y, r - 0.1, zr, zr + 0.68, 20);
            m.leaves = slides::few(leaves, 900);
            m.tree(p.at.x, p.at.y, zr + 0.66, min(tree_high, 7.0) * rng.range(0.6, 1.0), tree_sort, rng);
            m.leaves = leaves;
        }
        for h in pl.holes.iter().filter(|h| h.t == k) {
            if h.mouth.is_some() {
                // The floor of the park above: trusses that reach in from the
                // edge, held level by a shorter one back under the gallery,
                // and a beam all round the opening that ties their tips.
                let ring = h.ring();
                let n = ring.len();
                for (i, (p, e)) in ring.iter().enumerate() {
                    let l = along(*p, *e);
                    let wide = dist2(*e, ring[(i + 1) % n].1);
                    let out = l.l + 1.0;
                    let deep = limit(out / 4.5, 1.2, 2.6);
                    let need = (1.35 * DEAD + 1.5 * LIVE) * wide * out * out / 2.0 / (0.92 * deep * 355.0e3);
                    let t = limit(root(need / 0.24), 0.12, 0.5);
                    m.check("struct.beam", need / (0.24 * t * t), 1.0, true);
                    truss_line(m, &l, 0.0, z - SLAB, deep, t, lk.frame);
                    let back = along(*e, p2(e.x + (e.x - p.x) / l.l * 2.6, e.y + (e.y - p.y) / l.l * 2.6));
                    truss_line(m, &back, 0.0, z - SLAB, min(deep, 1.3), t, lk.frame);
                    let l = along(*p, ring[(i + 1) % n].0);
                    m.el(Kind::Beam, "beam round the opening");
                    m.block(Mat::Concrete, &l, 0.0, l.l, -0.25, 0.25, z - SLAB - 0.7, z - SLAB);
                }
            } else if h.truss > 0.0 {
                let n = (count - 1 - h.t) as f64;
                for (a, b) in lines_over(&pl, h, bay / 2.0, lean) {
                    let l = along(a, b);
                    let need = chord(l.l, h.truss, n, bay / 2.0);
                    let t = limit(root(need / 0.24), 0.14, 0.8);
                    m.check("struct.beam", need / (0.24 * t * t), 1.0, true);
                    truss_line(m, &l, 0.0, zr - SLAB, h.truss, t, lk.frame);
                }
            } else {
                glass_roof(m, &pl, h, zr, lk.frame, set, rng);
            }
        }
    }

    let (mut lived, mut farmed) = (0, 0.0);
    // ---- the halls are filled ------------------------------------------------
    let landing = |p: V2, z: f64| exits.iter().zip(all.iter()).fold(-1.0e3, |v: f64, (e, r)| if abs(r.end().z - z) < 5.0 { max(v, e.inside(p.x, p.y)) } else { v });
    for (i, h) in pl.holes.iter().enumerate() {
        let z = pl.levels[h.b].z;
        // The plots of a village, a farm, a playground or a market hall.
        let clear_high = pl.levels[h.t].z + pl.levels[h.t].h - h.truss - z;
        let mut homes: Vec<Nested> = Vec::new();
        let bare = m.bare;
        for (n, plot) in plots.iter().filter(|o| o.0 == i && !bare).enumerate() {
            let (at, half, turn) = (plot.1, plot.2, plot.3);
            let use_ = uses[i];
            if use_ == 1 && half.x > 4.0 && half.y > 3.4 {
                // A real house by its own rules, the smallest that fits. The
                // first is complete, with its rooms, and can be lived in.
                let mut found = homes.iter().position(|q| q.half.x + 0.9 < half.x && q.half.y + 0.9 < half.y);
                for _ in 0..if homes.len() < 3 { 3 } else { 0 } {
                    let ask = format!("kind={};floors={};width={};seed={}", ["house", "farmhouse", "house"][rng.below(3)], 1 + rng.below(2), limit(half.x * 1.7, 7.0, 14.0) as i32, 1 + rng.next() % 9000);
                    if let Some(q) = house(&ask, homes.is_empty()) {
                        if q.half.x + 0.7 < half.x && q.half.y + 0.7 < half.y && q.high < clear_high - 1.0 {
                            homes.push(q);
                            found = Some(homes.len() - 1);
                            break;
                        }
                    }
                }
                if let Some(q) = found {
                    nest(m, &homes[q], p3(at.x, at.y, z + 0.06), turn);
                    claim.block(p3(at.x - half.y, at.y - half.y, z), p3(at.x + half.y, at.y + half.y, z + homes[q].high), 87);
                    lived += 1;
                    continue;
                }
            }
            let col = [kit[n % 3], kit[(n + 1) % 3], kit[(n + 2) % 3]];
            let a = memory::At { x: half.x, y: half.y, h: min(clear_high, 9.0), col };
            m.frame = Frame { x: at.x, y: at.y, z: z + 0.01, c: cos(turn), s: sin(turn) };
            if use_ <= 2 {
                farm(m, &a, rng);
                farmed += 4.0 * half.x * half.y;
            } else {
                let like: &[&str] = if use_ == 3 {
                    &["climbing hall", "trampoline hall", "little town", "climbing cubes", "small golf", "skate park", "building blocks", "dunes", "ball pit", "railway room"]
                } else {
                    &["cafe", "sweet shop", "games arcade", "fairground", "cafe", "library of towers", "dodgems", "birthday room"]
                };
                let area = 4.0 * half.x * half.y;
                let fits: Vec<&memory::Memory> = KINDS.iter().filter(|q| like.contains(&q.name) && q.least < area && q.side < 2.0 * half.y).collect();
                if !fits.is_empty() {
                    let q = fits[(n + rng.below(2)) % fits.len()];
                    let mut had: memory::Taken = Vec::new();
                    (q.draw)(m, &a, &mut had, rng);
                }
            }
            m.frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
        }
        let mut taken: Vec<(V2, f64)> = feet.iter().filter(|f| abs(f.1 - z) < 0.1).map(|f| (f.0, f.2 / 2.0 + 0.2)).collect();
        for o in plots.iter().filter(|o| o.0 == i) {
            let r = min(o.2.x, o.2.y);
            let far = max(o.2.x, o.2.y) - r;
            for t in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let q = turned(if o.2.x > o.2.y { p2(far * t, 0.0) } else { p2(0.0, far * t) }, o.3);
                taken.push((p2(o.1.x + q.x, o.1.y + q.y), r * 1.25));
            }
        }
        let room = h.shape.size;
        let mut count_of = vec![0usize; THINGS.len()];
        let goes = if m.bare { 0 } else { (room * room * 7.0) as usize + 500 };
        let mut palms = 0;
        for go in 0..slides::few(goes, 6000) {
            let r = root(rng.unit()) * room * 2.0;
            let t = rng.range(0.0, TAU);
            let q = p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t));
            let inside = pl.floor_in(i, q);
            if inside < 0.4 {
                continue;
            }
            let wet = water(i, q);
            // The great pieces first, then smaller and smaller.
            let size = if go < 500 { 9.0 } else if go < 1300 { 3.2 } else { 1.9 };
            let zone = if wet > 0.0 {
                let deep = pools.iter().find(|o| o.hole == i && o.shape.inside(q) > 0.0).map(|o| o.deep).unwrap_or(0.4);
                if deep > 0.6 { Zone::Float } else { Zone::Splash }
            } else if rng.chance(0.3) { Zone::Green } else { Zone::Deck };
            let j = rng.below(THINGS.len());
            let th = &THINGS[j];
            if th.zone != zone || th.r > size || count_of[j] >= 1 + th.most / 2 {
                continue;
            }
            let fits = if wet > 0.0 { wet > th.r * 0.92 } else { inside > th.r + 1.4 && wet < -th.r - 0.7 };
            if !fits || landing(q, z) > -th.r - 1.2 || taken.iter().any(|o| dist2(o.0, q) < o.1 + th.r + if wet > 0.0 { 0.3 } else { 1.1 }) {
                continue;
            }
            // Nothing may reach up into a slide.
            let n = ceil(th.high / 0.9) as usize;
            let free = (0..=n).all(|u| {
                let zz = z + 0.9 + u as f64 * th.high / max(n as f64, 1.0);
                (0..7).all(|a| {
                    let (c, s) = if a == 6 { (0.0, 0.0) } else { (cos(a as f64 * PI / 3.0), sin(a as f64 * PI / 3.0)) };
                    claim.free(p3(q.x + c * th.r * 0.8, q.y + s * th.r * 0.8, zz), 0.5, 80)
                })
            });
            if !free {
                continue;
            }
            things::put(m, th, p3(q.x, q.y, z - if wet > 0.0 { 0.05 } else { 0.0 }), rng.range(0.0, TAU), &kit, rng);
            claim.block(p3(q.x - th.r * 0.7, q.y - th.r * 0.7, z), p3(q.x + th.r * 0.7, q.y + th.r * 0.7, z + th.high), 88);
            taken.push((q, th.r));
            count_of[j] += 1;
            loose += 1;
        }
        // Palms and beds of green where a tall slide leaves the air free.
        for _ in 0..if m.bare { 0 } else { 900 } {
            let r = root(rng.unit()) * room * 2.0;
            let t = rng.range(0.0, TAU);
            let q = p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t));
            if palms > 26 || pl.floor_in(i, q) < 1.2 || water(i, q) > -1.3 || landing(q, z) > -2.0 || taken.iter().any(|o| dist2(o.0, q) < o.1 + 1.3) {
                continue;
            }
            let mut high = 0.0;
            while high < 11.0 && claim.free(p3(q.x, q.y, z + 1.0 + high), 1.3, 80) {
                high += 0.7;
            }
            if high < 4.0 {
                continue;
            }
            m.el(Kind::Tree, "palm in a round bed");
            m.tube(kit[palms % 3], q.x, q.y, 0.7, 0.85, z, z + 0.45, 20, 0.0, TAU);
            m.drum(Mat::Earth, q.x, q.y, 0.7, z, z + 0.38, 16);
            slides::palm(m, q.x, q.y, z + 0.36, min(high - 0.8, rng.range(4.0, 9.0)), rng);
            taken.push((q, 0.9));
            palms += 1;
        }
        // And what hangs in the air.
        let roof = if h.mouth.is_some() { pl.levels[h.t].z - SLAB } else { pl.levels[h.t].z + pl.levels[h.t].h - h.truss };
        for _ in 0..if m.bare { 0 } else { 500 } {
            let j = rng.below(THINGS.len());
            let th = &THINGS[j];
            if th.zone != Zone::Air || count_of[j] >= 2 || roof - z < th.high + 7.5 {
                continue;
            }
            let r = root(rng.unit()) * room * 1.6;
            let t = rng.range(0.0, TAU);
            let q = p2(h.shape.at.x + r * cos(t), h.shape.at.y + r * sin(t));
            let zz = rng.range(z + 5.0, roof - th.high - 1.5);
            if pl.floor_in(i, q) < th.r + 1.5 || !(0..5).all(|a| (0..4).all(|u| {
                let (c, s) = if a == 4 { (0.0, 0.0) } else { (cos(a as f64 * PI / 2.0), sin(a as f64 * PI / 2.0)) };
                claim.free(p3(q.x + c * th.r * 0.8, q.y + s * th.r * 0.8, zz + th.high * u as f64 / 3.0), 0.9, 80)
            })) {
                continue;
            }
            things::put(m, th, p3(q.x, q.y, zz), rng.range(0.0, TAU), &kit, rng);
            m.limb(Mat::Chrome, p3(q.x, q.y, zz + th.high), p3(q.x, q.y, roof), 0.012, 0.012, 4);
            claim.block(p3(q.x - th.r, q.y - th.r, zz), p3(q.x + th.r, q.y + th.r, zz + th.high), 87);
            count_of[j] += 1;
            loose += 1;
        }
    }

    // ---- the ground round it -------------------------------------------------
    m.storey = 0;
    m.el(Kind::Terrain, "ground");
    let half = pl.half;
    let out = |p: V2| -pl.levels[0].out.inside(p);
    let seed = rng.next() % 9000;
    // A path runs from every door to the edge of the land, and the ground is
    // flat round the house and along it. Further out the hills begin: never
    // steeper than one to two, so that the earth stays where it is.
    let far = half + 90.0;
    let path_wide = set.get("exit.path", rng.range(2.6, 5.0));
    let roads: Vec<(V2, V2)> = pl.levels[0].ways.iter().map(|w| {
        let g = |x: f64, y: f64| out(p2(w.x + x, w.y + y));
        let (gx, gy) = (g(0.5, 0.0) - g(-0.5, 0.0), g(0.0, 0.5) - g(0.0, -0.5));
        let l = max(root(gx * gx + gy * gy), 0.01);
        (*w, p2(w.x + gx / l * 200.0, w.y + gy / l * 200.0))
    }).collect();
    let path = |p: V2| {
        // The further from the door, the more the path winds.
        let w = min(max(out(p) - 6.0, 0.0) * 0.4, 13.0);
        let p = p2(p.x + w * 2.0 * (noise(p.x / 24.0, p.y / 24.0, seed + 6) - 0.5), p.y + w * 2.0 * (noise(p.x / 24.0, p.y / 24.0, seed + 7) - 0.5));
        roads.iter().fold(4.5 + 5.0 * (noise(p.x / 13.0, p.y / 13.0, seed) - 0.4) - out(p), |v, r| max(v, path_wide / 2.0 - from_line(p, r.0, r.1)))
    };
    let (high, wide) = (set.get("hill.high", if rng.chance(0.75) { rng.range(3.0, 18.0) } else { 0.0 }), set.get("hill.wide", rng.range(22.0, 48.0)));
    let high = min(high, wide * 0.55);
    let land = |p: V2| {
        let v = -path(p) - 3.0;
        if v <= 0.0 {
            return -0.02;
        }
        let edge = min(far - 4.0 - abs(p.x), far - 4.0 - abs(p.y));
        let up = min(smooth(limit(v / (wide * 0.9), 0.0, 1.0)), smooth(limit(edge / 26.0, 0.0, 1.0)));
        let n = 0.72 * noise(p.x / wide, p.y / wide, seed + 1) + 0.28 * noise(p.x / wide * 2.3, p.y / wide * 2.3, seed + 2);
        -0.02 + high * up * smooth(limit((n - 0.28) * 2.1, 0.0, 1.0))
    };
    let rock = |p: V2| if high > 9.0 { (land(p) - high * 0.84 + 2.0 * (noise(p.x / 5.0, p.y / 5.0, seed + 3) - 0.5)) * 0.8 } else { -1.0 };
    sheet(m, far, 2.6, Mat::Paving, &|p| min(out(p), path(p)), &|_| -0.02, true);
    sheet(m, far, 2.6, Mat::Grass, &|p| min(out(p), min(-path(p), -rock(p))), &land, true);
    if high > 9.0 {
        sheet(m, far, 2.6, Mat::Granite, &|p| min(out(p), min(-path(p), rock(p))), &land, true);
    }
    let count_of_trees = set.get("tree.count", rng.range(40.0, 120.0)) as usize;
    let mut stood: Vec<V2> = Vec::new();
    m.leaves = slides::few(leaves, 520);
    for _ in 0..if m.bare { 0 } else { count_of_trees * 30 } {
        if stood.len() >= count_of_trees {
            break;
        }
        let q = p2(rng.range(-far, far) * 0.92, rng.range(-far, far) * 0.92);
        // In groves, and clear of the wall by half a crown.
        if out(q) < 6.0 || path(q) > -2.0 || noise(q.x / 21.0, q.y / 21.0, seed + 4) < 0.45 || rock(q) > -0.6 || stood.iter().any(|o| dist2(*o, q) < 4.5) {
            continue;
        }
        m.tree(q.x, q.y, land(q), tree_high * rng.range(0.7, 1.4), if tree_sort == 2 && rng.chance(0.5) { 0 } else { tree_sort }, rng);
        stood.push(q);
    }
    m.leaves = leaves;

    // ---- what it came to -----------------------------------------------------
    m.paced = true;
    m.cast = true;
    m.check("exit.travel", longest, 76.2, true);
    // A house without a hall has none, and does not pass by that.
    m.check("slide.built", if all.len() >= slides::many(pl.holes.len(), 1) { 1.0 } else { 0.0 }, 1.0, false);
    m.fact("Slides for halls", format!("{} slides for {} halls, by hall {:?}", all.len(), pl.holes.len(), ended));
    if !all.is_empty() {
        m.check("slide.clear", gap, 0.6, false);
        m.check("slide.held", unheld as f64, 0.0, true);
        flume::say_rides(m, &all, &exits);
    }
    m.check("exit.connected", if lost == 0 { 1.0 } else { 0.0 }, 1.0, false);
    let kindsof = times.iter().filter(|t| **t > 0).count();
    let rooms: usize = nets.iter().map(|n| n.0.rooms.iter().filter(|r| !r.niche).count()).sum();
    m.fact("Set by the rules", set.say());
    m.fact("What the halls are for", (0..uses.len()).map(|i| format!("{} {}", i + 1, ["park with slides", "village", "farm", "playground", "market hall"][uses[i]])).collect::<Vec<String>>().join(", "));
    let used = look.used.get();
    m.fact("Glass", format!("{} sheets of at most {:.1} by {:.1} m, {:.0} m2 of it in the openings", used.0, glass_wide, look.high, used.1));
    m.fact("Homes and food", format!("{} houses inside, {:.0} m2 of beds and shelves for vegetables", lived, farmed));
    m.fact("Air", format!("{:.1} litres a second for each m2, {:.0} m3/s in all, through {:.0} m of ducts at 7 m/s; {} branches into rooms, {} room controls, {} air handling units on the roof. Not calculated: pressure, noise and the heat of the pools", air_flow, air_flow * whole_area / 1000.0, aired.2, aired.0, aired.1, machines.len()));
    m.fact("Complex", format!("{} levels, {:.0} m high, {:.0} m2 of floor, {} rooms of {} kinds, {} halls through several levels, {} slides on {} masts, {} bridges, {} stairs, {} loose things", count, pl.top(), whole_area, rooms, kindsof, pl.holes.len(), all.len(), props, pl.levels.iter().map(|l| l.bridges.len()).sum::<usize>(), pl.cores.len(), loose));
    m.fact("Halls", said.join("; "));
    m.fact("Rooms", format!("{}", words.join(". ").chars().take(700).collect::<String>()));
    m.fact("Structure", format!("Calculated here: round columns of concrete on a net of {:.1} m, up to {:.2} m thick; trusses over the halls that have levels on top of them, by the moment in the middle of the span; trusses that reach in under the floor of a park on top of another, by the moment at the edge; bridges on two trusses. Not calculated: how far those trusses bend and sway under people, wind on the whole building, shaking, the shell of the glass roofs, and the fire cover that the steel trusses need", bay, frame.iter().fold(0.0, |v: f64, p| max(v, p.d))));
    m.fact("People", format!("{:.0} at the most, because that is what the {} stairs can bring out: 235 each for every level (1.2 m wide at 5.1 mm for a person, IBC 1005.3.1 for a sprinklered building)", people, pl.cores.len()));
    m.fact("Longest walk to a stair", format!("{:.0} m, measured over the floor and through the doors", longest));
    let stuck = nets.iter().fold((0, 0), |v, n| (v.0 + n.0.stuck.0, v.1 + n.0.stuck.1));
    m.fact("Search", format!("{} plans of a level tried, {} rounds, {} cells of rooms and {} of corridors without a way; slides: {} not found, {} too near, {} not held; {}", tried, rounds, stuck.0, stuck.1, misses[0], misses[1], misses[2], notes.join(" / ")));
    m.fact("Daylight", "0.8".to_string());
    // The plan as letters, for comparing one design with another.
    for k in 0..count {
        let n = 40;
        let mut s = String::new();
        for j in 0..n {
            for i in 0..n {
                let p = p2(((i as f64 + 0.5) / n as f64 - 0.5) * 2.0 * half, ((j as f64 + 0.5) / n as f64 - 0.5) * 2.0 * half);
                s.push(match pl.code(k, p) {
                    NONE => '.',
                    AIR => 'o',
                    WAY => '-',
                    HALL => 'H',
                    SHAFT => 'x',
                    _ => 'r',
                });
            }
            s.push('/');
        }
        m.fact(&format!("Letters {}", k + 1), s);
    }
    if peak.0 > 0.0 {
        let (z, rim, c, base) = peak;
        let l = max(dist2(rim, c), 0.1);
        let e = p2(rim.x + (rim.x - c.x) / l * 0.4 + (c.y - rim.y) / l * 3.6, rim.y + (rim.y - c.y) / l * 0.4 + (rim.x - c.x) / l * 3.6);
        m.fact("Lookout", format!("{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}", e.x, e.y, z + 1.6, c.x, c.y, lerp(base, z, 0.3)));
        stand(m, "Slide deck", p3(e.x, e.y, z + 1.5), c);
    }
    for (i, h) in pl.holes.iter().enumerate() {
        // From the gallery round its floor.
        let t = rng.range(0.0, TAU);
        let c = h.shape.at;
        let mut r = 0.0;
        while r < 2.0 || pl.holes[i].at(h.b, p2(c.x + r * cos(t), c.y + r * sin(t))) > 0.6 && r < 90.0 {
            r += 0.2;
        }
        // And from its highest gallery.
        let mut r2 = 0.0;
        while (r2 < 2.0 || pl.holes[i].at(h.t, p2(c.x + r2 * cos(t), c.y + r2 * sin(t))) > -0.7) && r2 < 90.0 {
            r2 += 0.2;
        }
        stand(m, &format!("Above hall {}", i + 1), p3(c.x + r2 * cos(t), c.y + r2 * sin(t), pl.levels[h.t].z + 1.7), c);
        if uses[i] > 0 {
            stand(m, ["", "Among the houses", "At the farm", "At the playground", "At the market"][uses[i]], p3(c.x + r * cos(t), c.y + r * sin(t), pl.levels[h.b].z + 1.7), c);
        }
        stand(m, &format!("Hall {}", i + 1), p3(c.x + r * cos(t), c.y + r * sin(t), pl.levels[h.b].z + 1.7), c);
    }
    let mut told: Vec<String> = Vec::new();
    for (name, at, to) in eyes {
        if !told.contains(&name) {
            stand(m, &format!("In the {}", name), at, to);
            told.push(name);
        }
    }
    m.focus = Some([-half, -half, 0.0, half, half, pl.top()]);
    pl.top()
}

/// A truss along a line, `v` to the side of it, hanging under a height.
fn truss_line(m: &mut Model, l: &Line, v: f64, z: f64, deep: f64, t: f64, mat: Mat) {
    m.el(Kind::Beam, "truss");
    m.bar(mat, l.at(0.0, v, z - t / 2.0), l.at(l.l, v, z - t / 2.0), t, t);
    m.bar(mat, l.at(0.0, v, z - deep + t / 2.0), l.at(l.l, v, z - deep + t / 2.0), t, t);
    let n = max(2.0, (l.l / (deep * 1.15)).floor()) as usize;
    let s = t * 0.55;
    for i in 0..n {
        let (a, b) = (l.l * i as f64 / n as f64, l.l * (i as f64 + 1.0) / n as f64);
        let c = (a + b) / 2.0;
        m.bar(mat, l.at(a, v, z - t), l.at(c, v, z - deep + t), s, s);
        m.bar(mat, l.at(c, v, z - deep + t), l.at(b, v, z - t), s, s);
    }
}

/// A roof of glass that follows the shape of the hall under it.
fn glass_roof(m: &mut Model, pl: &Plan, h: &Hole, z: f64, frame: Mat, d: &Dials, rng: &mut Rng) {
    let mut deep: f64 = 0.0;
    let step = 2.4;
    let n = ceil(2.0 * pl.half / step) as usize;
    let xy = |i: usize, j: usize| p2(-pl.half + i as f64 * step, -pl.half + j as f64 * step);
    for k in 0..(n + 1) * (n + 1) {
        deep = max(deep, h.at(h.t, xy(k % (n + 1), k / (n + 1))));
    }
    let deep = max(deep, 1.0);
    let rise = 2.0 * deep * d.get("roof.rise", 100.0 * rng.range(0.16, 0.34)) / 100.0;
    // The shape of a skin that is blown up over the rim: it is found by
    // letting every point settle between its neighbours. A net of steel in
    // that shape is pressed and hardly bent.
    let q = 1.2;
    let w = ceil(2.0 * pl.half / q) as usize + 1;
    let inside: Vec<bool> = (0..w * w).map(|c| h.at(h.t, p2(-pl.half + (c % w) as f64 * q, -pl.half + (c / w) as f64 * q)) > 0.0).collect();
    let mut up = vec![0.0; w * w];
    for _ in 0..420 {
        for j in 1..w - 1 {
            for i in 1..w - 1 {
                let c = j * w + i;
                if inside[c] {
                    let v = (up[c - 1] + up[c + 1] + up[c - w] + up[c + w]) / 4.0 + q * q / 4.0;
                    up[c] += 1.7 * (v - up[c]);
                }
            }
        }
    }
    let most = max(up.iter().fold(0.0, |v: f64, u| max(v, *u)), 0.1);
    let form = rng.below(4);
    let phase = rng.range(0.0, TAU);
    let power = if form == 0 { 0.55 } else { 0.8 };
    let high = |p: V2| {
        let (x, y) = (limit((p.x + pl.half) / q, 0.0, w as f64 - 1.01), limit((p.y + pl.half) / q, 0.0, w as f64 - 1.01));
        let (i, j) = (x.floor() as usize, y.floor() as usize);
        let (u, v) = (x - i as f64, y - j as f64);
        let t = lerp(lerp(up[j * w + i], up[j * w + i + 1], u), lerp(up[(j + 1) * w + i], up[(j + 1) * w + i + 1], u), v) / most;
        let u = p.x * cos(phase) + p.y * sin(phase);
        z + 0.3 + rise * f64::powf(max(t, 0.0), power) * match form {
            // Shallow waves, which stiffen it.
            2 => 0.86 + 0.14 * sin(u * PI / 6.0),
            3 => 0.75 + 0.25 * sin(u * PI / 15.0),
            _ => 1.0,
        }
    };
    m.el(Kind::Roof, "glass roof");
    sheet(m, pl.half, step / 2.0, Mat::Glass, &|p| h.at(h.t, p), &high, true);
    m.el(Kind::Beam, "net of steel under the glass");
    let at = |p: V2| p3(p.x, p.y, high(p) - 0.09);
    for j in 0..=n {
        for i in 0..=n {
            let p = xy(i, j);
            let v = h.at(h.t, p);
            for (a, b) in [(1, 0), (0, 1), (1, 1)] {
                if i + a > n || j + b > n {
                    continue;
                }
                let q = xy(i + a, j + b);
                let w = h.at(h.t, q);
                if v <= 0.0 && w <= 0.0 {
                    continue;
                }
                let t = if (v > 0.0) == (w > 0.0) { None } else { Some(v / (v - w)) };
                let c = t.map(|t| p2(lerp(p.x, q.x, t), lerp(p.y, q.y, t)));
                let (s, e) = match c {
                    None => (p, q),
                    Some(c) => if v > 0.0 { (p, c) } else { (c, q) },
                };
                let r = if a + b == 2 { 0.07 } else { 0.11 };
                m.bar(frame, at(s), at(e), r, r);
            }
        }
    }
}

fn facade(m: &mut Model, s: &Skin, a: V2, b: V2, run: (f64, f64), z0: f64, z1: f64, k: usize) -> bool {
    let l = along(a, b);
    if l.l < 0.02 || z1 - z0 < 0.05 {
        return false;
    }
    let q = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let g = noise(q.x / s.band, q.y / s.band + k as f64 * 0.8, s.seed);
    let mat = if g > 0.7 { s.mats[1] } else if g < 0.13 { s.mats[2] } else { s.mats[0] };
    let (h, e, t) = (z1 - z0, 0.012, 0.12);
    let (nu, nz) = (ceil(l.l / 0.42) as usize, ceil(h / 0.42) as usize);
    let at = |i: usize, j: usize| (l.l * i as f64 / nu as f64, z0 + h * j as f64 / nz as f64);
    let field = |u: f64, z: f64| s.glass(run.0 + u, max(run.1, 0.1), z, z0, z1, k);
    let val: Vec<f64> = (0..(nu + 1) * (nz + 1)).map(|c| {
        let (u, z) = at(c % (nu + 1), c / (nu + 1));
        field(u, z)
    }).collect();
    let open = val.iter().filter(|v| **v > 0.0).count() as f64 / val.len() as f64;
    if open == 0.0 {
        m.el(Kind::Wall, "outer wall");
        m.block(mat, &l, -e, l.l + e, -t, t, z0, z1);
        return false;
    }
    // Both faces of the wall, cut out along the edge of the glass.
    let mut cuts: Vec<((f64, f64), (f64, f64))> = Vec::new();
    m.el(Kind::Wall, "outer wall");
    let end = |u: f64| if u < 1e-6 { -e } else if u > l.l - 1e-6 { l.l + e } else { u };
    for j in 0..nz {
        let mut from: Option<usize> = None;
        for i in 0..=nu {
            let q = if i < nu { [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| (at(i, j), val[j * (nu + 1) + i])) } else { [((0.0, 0.0), 1.0); 4] };
            let solid = i < nu && q.iter().all(|c| c.1 <= 0.0);
            if solid {
                from = from.or(Some(i));
                continue;
            }
            if let Some(f) = from.take() {
                let (u0, u1, v0, v1) = (end(at(f, 0).0), end(at(i, 0).0), at(0, j).1, at(0, j + 1).1);
                m.quad(mat, l.at(u0, t, v0), l.at(u1, t, v0), l.at(u1, t, v1), l.at(u0, t, v1));
                m.quad(mat, l.at(u1, -t, v0), l.at(u0, -t, v0), l.at(u0, -t, v1), l.at(u1, -t, v1));
            }
            if i == nu || q.iter().all(|c| c.1 > 0.0) {
                continue;
            }
            for w in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let tri = w.map(|c| [c.0 .0, c.0 .1, c.1, 0.0, 0.0, 0.0, 0.0]);
                let ring = clip(&tri.to_vec(), &|p| -p[2]);
                for c in 2..ring.len() {
                    let p = [ring[0], ring[c - 1], ring[c]];
                    m.tri(mat, l.at(end(p[0][0]), t, p[0][1]), l.at(end(p[1][0]), t, p[1][1]), l.at(end(p[2][0]), t, p[2][1]));
                    m.tri(mat, l.at(end(p[2][0]), -t, p[2][1]), l.at(end(p[1][0]), -t, p[1][1]), l.at(end(p[0][0]), -t, p[0][1]));
                }
                if let Some((a, b)) = cross_line(&tri, &|p| p[2]) {
                    let (a, b) = ((a[0], a[1]), (b[0], b[1]));
                    // The glass on the left of it.
                    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
                    let r = max(root(dx * dx + dz * dz), 1e-6);
                    let left = field((a.0 + b.0) / 2.0 - dz / r * 0.06, (a.1 + b.1) / 2.0 + dx / r * 0.06) > 0.0;
                    cuts.push(if left { (a, b) } else { (b, a) });
                }
            }
        }
    }
    m.el(Kind::Window, "frame of a window");
    for (a, b) in cuts.iter() {
        m.quad(Mat::DarkMetal, l.at(a.0, -t, a.1), l.at(b.0, -t, b.1), l.at(b.0, t, b.1), l.at(a.0, t, a.1));
    }
    // One sheet of glass behind the opening, held at the joints.
    let rows: Vec<usize> = (0..=nz).filter(|j| (0..=nu).any(|i| val[j * (nu + 1) + i] > 0.0)).collect();
    let (lo, hi) = (at(0, slides::many(rows[0], 1) - 1).1, at(0, slides::few(rows[rows.len() - 1] + 1, nz)).1);
    m.el(Kind::CurtainWall, "outer glass");
    m.block(Mat::Glazing, &l, 0.0, l.l, -0.015, 0.015, lo, hi);
    let sheets = max(1.0, ceil((hi - lo) / s.high));
    let had = s.used.get();
    s.used.set((had.0 + sheets as usize, had.1 + open * l.l * h));
    // A rail where one sheet stands on the next.
    for n in 1..sheets as usize {
        let z = lerp(lo, hi, n as f64 / sheets);
        let j = slides::few(((z - z0) / h * nz as f64 + 0.5) as usize, nz);
        for i in 0..nu {
            if val[j * (nu + 1) + i] > 0.0 && val[j * (nu + 1) + i + 1] > 0.0 {
                m.block(Mat::DarkMetal, &l, at(i, 0).0, at(i + 1, 0).0, -0.06, 0.06, at(0, j).1 - 0.025, at(0, j).1 + 0.025);
            }
        }
    }
    let mut from: Option<f64> = None;
    for j in 0..=nz {
        let on = j < nz && val[j * (nu + 1)] > 0.0 && val[(j + 1) * (nu + 1)] > 0.0;
        let z = at(0, j).1;
        match (on, from) {
            (true, None) => from = Some(z),
            (false, Some(f)) => {
                m.block(Mat::DarkMetal, &l, -0.025, 0.025, -0.07, 0.07, f - 0.2, z + 0.2);
                from = None;
            }
            _ => {}
        }
    }
    open > 0.12
}

/// The floor above reaches out over the wall as a brow, which keeps the high
/// sun of summer and the rain off the glass. It swells and shrinks along the
/// wall, and parts of its edge are planted.
fn brows(m: &mut Model, pl: &Plan, panes: &Vec<Seg>, b: &Brow, k: usize, mat: Mat, edge: Mat, rng: &mut Rng) {
    if b.deep < 0.1 {
        return;
    }
    let out = &pl.levels[k].out;
    let z = pl.levels[k].z + pl.levels[k].h - 0.05;
    // A slab reaches out seven times its thickness and no more.
    let (root_t, tip_t) = (max(b.deep / 7.0, 0.18), 0.1);
    let tip = |p: V2| {
        let (gx, gy) = (out.inside(p2(p.x + 0.3, p.y)) - out.inside(p2(p.x - 0.3, p.y)), out.inside(p2(p.x, p.y + 0.3)) - out.inside(p2(p.x, p.y - 0.3)));
        let g = max(root(gx * gx + gy * gy), 1e-6);
        let (nx, ny) = (-gx / g, -gy / g);
        let mut deep = b.deep * (1.0 - b.wave * limit(1.5 * noise(p.x / 8.0 + k as f64 * 3.1, p.y / 8.0, b.seed) - 0.25, 0.0, 1.0));
        if k + 1 < pl.levels.len() {
            // Not where the level above reaches further out by itself.
            let over = pl.levels[k + 1].out.inside(p2(p.x + nx * 0.3, p.y + ny * 0.3));
            deep *= 1.0 - smooth(limit((over + 0.1) / 0.5, 0.0, 1.0));
        }
        (p2(p.x + nx * (0.12 + deep), p.y + ny * (0.12 + deep)), deep)
    };
    for s in panes.iter() {
        let ((p, dp), (q, dq)) = (tip(s.a), tip(s.b));
        if dp + dq < 0.1 {
            continue;
        }
        let v = |p: V2, z: f64| p3(p.x, p.y, z);
        m.el(Kind::Slab, "brow over the windows");
        m.quad(mat, v(s.a, z), v(p, z), v(q, z), v(s.b, z));
        m.quad(mat, v(s.b, z - root_t), v(q, z - tip_t), v(p, z - tip_t), v(s.a, z - root_t));
        m.quad(edge, v(p, z - tip_t), v(q, z - tip_t), v(q, z), v(p, z));
        let c = p2((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
        if !m.bare && min(dp, dq) > 0.5 && noise(c.x / 6.0, c.y / 6.0 + k as f64 * 2.3, b.seed + 5) < b.green {
            let i = p2(lerp(c.x, (s.a.x + s.b.x) / 2.0, 0.25), lerp(c.y, (s.a.y + s.b.y) / 2.0, 0.25));
            crate::shell::bush(m, p3(i.x, i.y, z + 0.18), rng.range(0.3, 0.55), rng);
            m.el(Kind::Tree, "hanging green");
            for _ in 0..3 {
                let t = rng.unit();
                let w = p2(lerp(p.x, q.x, t), lerp(p.y, q.y, t));
                m.limb(Mat::Leaf, p3(w.x, w.y, z + 0.06), p3(w.x, w.y, z - rng.range(0.4, 1.7)), 0.09, 0.02, 5);
            }
        }
    }
}

fn lights(m: &mut Model, r: &Room, sort: memory::Light, top: f64, h: f64, turn: f64, col: &[Mat; 3], inside: &dyn Fn(V2) -> bool, rng: &mut Rng) {
    m.el(Kind::Ornament, "lamp");
    let gap = match sort {
        memory::Light::Stars => 1.7,
        memory::Light::Strips => 2.8,
        _ => 3.4,
    };
    let reach = root(r.area) * 1.1 + 4.0;
    let n = ceil(reach / gap) as i32;
    for i in -n..=n {
        for j in -n..=n {
            let w = if sort == memory::Light::Stars { 0.8 } else { 0.0 };
            let q = turned(p2(i as f64 * gap + rng.range(-w, w), j as f64 * gap + rng.range(-w, w)), turn);
            let p = p2(r.at.x + q.x, r.at.y + q.y);
            if !inside(p) || !inside(p2(p.x + 0.5, p.y)) || !inside(p2(p.x, p.y + 0.5)) || !inside(p2(p.x - 0.5, p.y)) || !inside(p2(p.x, p.y - 0.5)) {
                continue;
            }
            match sort {
                memory::Light::Lamps => m.lathe(Mat::Lamp, p.x, p.y, &[(0.0, top - 0.08), (0.3, top - 0.06), (0.32, top)], 16, 0.0, TAU, 1),
                memory::Light::Stars => {
                    let s = rng.range(0.03, 0.09);
                    m.bar(Mat::Lamp, p3(p.x, p.y, top - 0.03), p3(p.x, p.y, top + 0.01), s, s);
                }
                memory::Light::Strips => {
                    let d = turned(p2(0.7, 0.0), turn);
                    m.bar(Mat::Lamp, p3(p.x - d.x, p.y - d.y, top - 0.06), p3(p.x + d.x, p.y + d.y, top - 0.06), 0.09, 0.07);
                }
                memory::Light::Globes => {
                    let z = top - min(rng.range(0.4, 1.4), max(h - 2.6, 0.2));
                    let c = [Mat::Lamp, Mat::Lamp, col[0], col[1]][rng.below(4)];
                    m.bar(Mat::DarkMetal, p3(p.x, p.y, z), p3(p.x, p.y, top), 0.012, 0.012);
                    m.lathe(c, p.x, p.y, &[(0.0, z - 0.2), (0.14, z - 0.15), (0.2, z), (0.14, z + 0.15), (0.0, z + 0.2)], 12, 0.0, TAU, 1);
                }
            }
        }
    }
}

/// A whole building that stands inside this one: its middle, half its sizes,
/// and its height. Its own land stays outside.
pub(crate) struct Nested {
    part: crate::compose::Part,
    mid: V2,
    pub(crate) half: V2,
    pub(crate) high: f64,
}

pub(crate) fn house(ask: &str, inside: bool) -> Option<Nested> {
    let mut spec = crate::catalogue::parse(ask);
    spec.far = !inside;
    let model = crate::catalogue::build(&spec)?;
    let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9, 0.0];
    for e in model.elems.iter() {
        if !matches!(e.kind, Kind::Wall | Kind::CurtainWall | Kind::Roof | Kind::Column) {
            continue;
        }
        for r in e.ranges.iter() {
            for v in r.start..r.start + r.count {
                let q = &model.bufs[r.mat].pos;
                let (x, y, z) = (q[v * 3] as f64, q[v * 3 + 1] as f64, q[v * 3 + 2] as f64);
                b = [min(b[0], x), min(b[1], y), max(b[2], x), max(b[3], y), max(b[4], z)];
            }
        }
    }
    if b[2] <= b[0] {
        return None;
    }
    Some(Nested { mid: p2((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0), half: p2((b[2] - b[0]) / 2.0, (b[3] - b[1]) / 2.0), high: b[4], part: crate::compose::Part { model, lot: [b[0], b[1], b[2], b[3]] } })
}

/// Sets it down on a floor, turned as the plot is. Its garden, its road and
/// everything beyond a step from its walls stay behind.
pub(crate) fn nest(m: &mut Model, h: &Nested, at: V3, turn: f64) {
    let from = &h.part.model;
    let (c, s) = (cos(turn), sin(turn));
    for e in from.elems.iter() {
        if matches!(e.kind, Kind::Terrain | Kind::Road) {
            continue;
        }
        let mut open = false;
        for r in e.ranges.iter() {
            let b = &from.bufs[r.mat];
            let mut v = r.start;
            while v < r.start + r.count {
                let ok = (0..3).all(|i| {
                    let (x, y, z) = (b.pos[(v + i) * 3] as f64, b.pos[(v + i) * 3 + 1] as f64, b.pos[(v + i) * 3 + 2] as f64);
                    abs(x - h.mid.x) < h.half.x + 1.2 && abs(y - h.mid.y) < h.half.y + 1.2 && z > -0.3
                });
                if ok {
                    if !open {
                        m.el(e.kind, &e.name);
                        open = true;
                    }
                    for i in v..v + 3 {
                        let (x, y) = (b.pos[i * 3] as f64 - h.mid.x, b.pos[i * 3 + 1] as f64 - h.mid.y);
                        let (nx, ny) = (b.nrm[i * 4] as f64, b.nrm[i * 4 + 1] as f64);
                        let o = &mut m.bufs[r.mat];
                        o.pos.extend([(at.x + x * c - y * s) as f32, (at.y + x * s + y * c) as f32, at.z as f32 + b.pos[i * 3 + 2]]);
                        o.nrm.extend([limit(nx * c - ny * s, -127.0, 127.0) as i8, limit(nx * s + ny * c, -127.0, 127.0) as i8, b.nrm[i * 4 + 2], b.nrm[i * 4 + 3]]);
                    }
                }
                v += 3;
            }
        }
    }
    m.close();
}

/// Beds of vegetables on the floor, and shelves of them under lamps.
fn farm(m: &mut Model, a: &memory::At, rng: &mut Rng) {
    let high = rng.chance(0.5);
    let gap = if high { 2.6 } else { 2.1 };
    let n = max(1.0, (2.0 * a.x / gap).floor()) as usize;
    let l = a.y - 0.9;
    for i in 0..n {
        let x = (i as f64 - (n as f64 - 1.0) / 2.0) * gap;
        let what = [Mat::Crop, Mat::Leaf, Mat::Crop, Mat::Moss, Mat::Blossom][rng.below(5)];
        let tiers = if high { max(2.0, ((min(a.h, 3.4) - 0.6) / 0.8).floor()) as usize } else { 1 };
        for t in 0..tiers {
            let z = if high { 0.35 + 0.8 * t as f64 } else { 0.0 };
            let w = if high { 0.55 } else { 0.62 };
            m.el(Kind::Furniture, if high { "shelf of vegetables" } else { "raised bed" });
            m.cube(if high { Mat::ShellWhite } else { Mat::Timber }, x - w, -l, z, x + w, l, z + if high { 0.16 } else { 0.42 });
            let top = z + if high { 0.16 } else { 0.42 };
            let c = ceil(2.0 * l / 0.45) as usize;
            for j in 0..c {
                let y = -l + (j as f64 + 0.5) / c as f64 * 2.0 * l;
                for q in [-0.28, 0.28] {
                    let h = rng.range(0.14, 0.34);
                    m.lathe(what, x + q, y, &[(0.06, top), (0.2, top + h * 0.6), (0.02, top + h)], 6, rng.range(0.0, 1.0), TAU, 1);
                }
            }
            if high {
                m.el(Kind::Furniture, "lamp over the shelf");
                m.cube(Mat::Lamp, x - 0.05, -l, z + 0.72, x + 0.05, l, z + 0.75);
            }
        }
        if high {
            m.el(Kind::Furniture, "shelf of vegetables");
            for y in [-l, 0.0, l] {
                for q in [-0.57, 0.57] {
                    m.cube(Mat::Chrome, x + q - 0.025, y - 0.025, 0.0, x + q + 0.025, y + 0.025, 0.35 + 0.8 * tiers as f64);
                }
            }
        }
    }
}

/// The air of a level. One round duct hangs along each corridor, as thick as
/// its share of the air asks for at seven metres a second. A branch goes
/// through the wall over every door, and beside the door is the panel that
/// the people in the room set their light, warmth and air with.
fn ducts(m: &mut Model, pl: &Plan, net: &Net, posts: &Vec<Post>, k: usize, flow: f64, col: Mat) -> (usize, usize, f64) {
    let l = &pl.levels[k];
    let area: f64 = net.rooms.iter().map(|r| r.area).sum::<f64>() + net.way_area;
    let share = area * flow / 1000.0 / max(l.paths.len() as f64, 1.0);
    let r = limit(root(share / 7.0 / PI), 0.12, 0.42);
    let z = l.z + l.h - SLAB - r - 0.14;
    let ok = |p: V2| l.out.inside(p) > r + 0.4 && pl.hole(k, p) < -r - 0.3 && pl.core(k, p) < -r - 0.1 && pl.basin(k, p) < -r - 0.3
        && (k + 1 >= pl.levels.len() || pl.hole(k + 1, p) < -r - 0.2) && pl.holes.iter().all(|h| h.t != k || h.at(k, p) < -r - 0.4);
    let mut long = 0.0;
    let mut lines: Vec<(V2, V2)> = Vec::new();
    for (path, w) in l.paths.iter() {
        // Beside the middle, on the side with fewer columns in the way.
        let mut best = (1.0e9, 0.0);
        for o in [0.0, 0.25, -0.25] {
            let mut hits = 0.0;
            for i in 1..path.len() {
                let g = along(path[i - 1], path[i]);
                let (a, b) = (g.flat(0.0, o * w), g.flat(g.l, o * w));
                hits += posts.iter().filter(|p| p.k == k && from_line(p.at, a, b) < p.d / 2.0 + r + 0.05).count() as f64;
            }
            if hits < best.0 {
                best = (hits, o * w);
            }
        }
        for i in 1..path.len() {
            let g = along(path[i - 1], path[i]);
            if g.l < 0.05 {
                continue;
            }
            let n = ceil(g.l / 0.4) as usize;
            let mut from: Option<f64> = None;
            for j in 0..=n + 1 {
                let u = g.l * j as f64 / n as f64;
                let on = j <= n && ok(g.flat(u, best.1));
                match (on, from) {
                    (true, None) => from = Some(u),
                    (false, Some(f)) => {
                        let e = g.l * (j as f64 - 1.0) / n as f64;
                        if e - f > 0.05 {
                            let (a, b) = (g.flat(f - r * 0.3, best.1), g.flat(e + r * 0.3, best.1));
                            m.el(Kind::Duct, "air duct");
                            m.limb(col, p3(a.x, a.y, z), p3(b.x, b.y, z), r, r, 14);
                            let c = max(1.0, ((e - f) / 2.4).floor()) as usize;
                            for q in 0..c {
                                let p = g.flat(lerp(f, e, (q as f64 + 0.5) / c as f64), best.1);
                                let d = p2(g.dx * 0.03, g.dy * 0.03);
                                m.limb(Mat::Chrome, p3(p.x - d.x, p.y - d.y, z), p3(p.x + d.x, p.y + d.y, z), r + 0.02, r + 0.02, 14);
                                m.limb(Mat::Chrome, p3(p.x, p.y, z + r), p3(p.x, p.y, z + r + 0.14), 0.012, 0.012, 4);
                            }
                            long += e - f;
                            lines.push((g.flat(f, best.1), g.flat(e, best.1)));
                        }
                        from = None;
                    }
                    _ => {}
                }
            }
        }
    }
    let (mut vents, mut panels) = (0, 0);
    for d in net.doors.iter().filter(|d| d.b == WAY) {
        let Some(s) = net.fronts.iter().min_by(|a, b| from_line(d.at, a.a, a.b).partial_cmp(&from_line(d.at, b.a, b.b)).unwrap()) else { continue };
        let g = along(s.a, s.b);
        if g.l < 0.3 {
            continue;
        }
        // The room lies on the left of the wall.
        let q = |u: f64, v: f64| p2(d.at.x + g.dx * u - g.dy * v, d.at.y + g.dy * u + g.dx * v);
        m.el(Kind::Furniture, "room control: light, warmth and air");
        let (a, b) = (q(d.w / 2.0 + 0.34, 0.12), q(d.w / 2.0 + 0.48, 0.12));
        let w = along(a, b);
        if dist2(s.a, s.b) > 0.5 && l.out.inside(b) > 0.3 {
            m.block(Mat::ShellWhite, &w, 0.0, w.l, -0.02, 0.0, l.z + 1.1, l.z + 1.28);
            m.block(Mat::Screen, &w, 0.015, w.l - 0.015, -0.026, -0.02, l.z + 1.15, l.z + 1.265);
            panels += 1;
        }
        // From the nearest duct straight into the room.
        let mut best: Option<(f64, V2)> = None;
        for (a, b) in lines.iter() {
            let c = along(*a, *b);
            let t = limit((d.at.x - a.x) * c.dx + (d.at.y - a.y) * c.dy, 0.0, c.l);
            let p = c.flat(t, 0.0);
            if best.map(|x| dist2(p, d.at) < x.0).unwrap_or(true) {
                best = Some((dist2(p, d.at), p));
            }
        }
        let inner = q(0.0, 1.3);
        if let Some((far, p)) = best {
            if far < 6.0 && ok(inner) && ok(p2((p.x + inner.x) / 2.0, (p.y + inner.y) / 2.0)) {
                m.el(Kind::Duct, "branch of the air duct");
                m.limb(col, p3(p.x, p.y, z), p3(inner.x, inner.y, z), 0.13, 0.13, 10);
                m.el(Kind::Duct, "air outlet");
                m.lathe(Mat::ShellWhite, inner.x, inner.y, &[(0.13, z + 0.1), (0.13, z - 0.14), (0.3, z - 0.24), (0.3, z - 0.26), (0.02, z - 0.2)], 16, 0.0, TAU, 1);
                vents += 1;
            }
        }
    }
    (vents, panels, long)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every loose thing that a room asks for is in the table of things.
    #[test]
    fn rooms_ask_for_things_that_exist() {
        for k in KINDS {
            for f in k.fill {
                assert!(THINGS.iter().any(|t| t.name == *f), "{f} in {}", k.name);
            }
        }
    }

    /// The far of a point from a shape is what one measures by hand.
    #[test]
    fn shapes_measure_their_inside() {
        let s = Part { sort: Sort::Block, at: p2(0.0, 0.0), turn: 0.0, a: 4.0, b: 2.0, n: 4.0, wave: 0.0, phase: 0.0, cut: false };
        assert!(abs(s.inside(p2(0.0, 0.0)) - 2.0) < 1e-9);
        assert!(abs(s.inside(p2(7.0, 6.0)) + 5.0) < 1e-9);
        let d = Part { sort: Sort::Disc, wave: 0.0, ..s };
        assert!(abs(d.inside(p2(3.0, 0.0)) - 1.0) < 1e-9);
    }

    /// A round hole leaves two ends of a wall and takes its width out.
    #[test]
    fn a_door_is_as_wide_as_it_says() {
        let v = without(p2(0.0, 0.0), p2(10.0, 0.0), p2(4.0, 0.0), 0.6);
        assert_eq!(v.len(), 2);
        assert!(abs(v[0].1.x - 3.4) < 1e-9 && abs(v[1].0.x - 4.6) < 1e-9);
    }
}
