//! Solves an inside for a room of any size, headless and without triangles.
//!
//! A room, its doors and one or two rows of `insides` go in. Typed parts come
//! out: solids, trim, water, lamps, and places where something may lie. Games
//! and other builders turn the parts into their own walls, so the same solver
//! serves a voxel dungeon and the viewer.
//!
//! The order of work is that of an architect: structure first (bays), then
//! levels, the stairs between them, the ways through, the roof, the walls,
//! and what stands on the floor last. Then the result is walked: from the
//! first door to every other door and every level. What stands in the way is
//! taken out again, and what cannot be reached is levelled.

use crate::form::{fitting, Cover, Form};
use crate::insides::{inside, section, Edge, Inside, Lay, Piece, Roof, Stuff, FAMILIES};
use crate::math::{ceil, root, Rng};
use crate::rules::{risers, rule};
use crate::sections::Mix;

#[path = "scene.rs"]
pub mod scene;

/// What is asked for. Lengths in metres; x and z along the floor, y up.
pub struct Site {
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    /// Floor that must stay clear and at height 0, such as in front of a door: x0, x1, z0, z1.
    pub keep: Vec<[f64; 4]>,
    pub inside: String,
    /// What the room leads to. Its book is merged in, and some of its pieces spill over.
    pub guest: Option<String>,
    /// Height of the steps that the builder can make, or 0 for true risers.
    pub step: f64,
    /// Railings where a level ends. Leaving them out is reported as a broken rule.
    pub guards: bool,
    /// Height of the highest door. No roof comes lower than this at a wall.
    pub head: f64,
    /// May the floor be cut open for sunken parts?
    pub dig: bool,
    pub seed: u64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Block,
    /// A wall with an arched opening. `p`: axis along the wall 0 x or 2 z, centre, half width, top, radius.
    Arch,
    Pillar,
    Egg,
    /// A lying drum. `p[0]`: axis 0 x or 2 z.
    Drum,
    /// A wedge. `p`: axis, and the direction in which it rises, 1 or -1.
    Ramp,
    /// A ring. `p`: axis of its hole 0, 1 or 2, and the thickness of the tube.
    Ring,
    /// A cone or pyramid. `p`: axis, direction of its point.
    Spike,
    /// Floor taken away.
    Cut,
    /// A block with a plane through it: solid where x, y and z times `p[0..3]` are more than `p[3]`.
    Slant,
    /// A block with a round or oval hole all the way through. `p`: axis of the hole 0, 1 or 2, its
    /// middle and its half widths. Along x: z then y; along y: x then z; along z: x then y.
    Bore,
    /// A block with an egg taken out of its middle. `p`: height of the middle of the egg, and its half widths in x, y and z.
    Bowl,
    /// A block under two drums that cross. `p` as for `Bowl`.
    Groin,
    /// A block that rolls on its under side. `p`: axis along which it rolls, middle height, how far
    /// up and down, metres from crest to crest, and where it begins, in turns.
    Wave,
    /// The space in front of a ladder. Whoever stands in it can climb. Nothing is built.
    Ladder,
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub shape: Shape,
    /// x0, x1, y0, y1, z0, z1.
    pub b: [f64; 6],
    pub p: [f64; 5],
    pub stuff: Stuff,
    /// Trim is seen but not walked on or bumped into.
    pub solid: bool,
    /// Structure stays; a loose piece may be taken out again to open a way.
    pub loose: usize,
}

pub struct Lamp { pub at: [f64; 3], pub half: [f64; 2], pub power: f64, pub tint: usize, pub point: bool, /** The body is among the parts; this is only its light. */ pub bare: bool }
pub struct Spot { pub at: [f64; 3], /** How hidden or hard to reach it is, from 0 to 3. */ pub worth: usize, pub back: bool }
pub struct Found { pub rule: &'static str, pub value: f64, pub ok: bool }

#[derive(Default)]
pub struct Venue {
    pub parts: Vec<Part>,
    pub lamps: Vec<Lamp>,
    pub spots: Vec<Spot>,
    /// Water that stands: x0, x1, z0, z1, and its surface.
    pub water: Vec<[f64; 5]>,
    pub checks: Vec<Found>,
    /// How the two books were merged, in words.
    pub argued: Vec<String>,
    pub levels: usize,
    /// The shape of the room itself.
    pub form: Option<Form>,
    /// How it is lit.
    pub scheme: Option<crate::light::Scheme>,
}

/// Numbers that a pair of books settles on.
struct Agreed { bay: f64, raised: f64, rise: f64, light: f64, full: f64, wet: f64 }

/// Two ranges become one value: inside both where they overlap, or else in
/// between, nearer to the host.
fn settle(name: &str, a: (f64, f64), b: Option<(f64, f64)>, out: &mut Vec<String>, rng: &mut Rng) -> f64 {
    let Some(b) = b else { return rng.range(a.0, a.1) };
    let (lo, hi) = (a.0.max(b.0), a.1.min(b.1));
    if lo <= hi {
        out.push(format!("{name}: agree"));
        return rng.range(lo, hi);
    }
    let (p, q) = if a.0 > b.1 { (a.0, b.1) } else { (a.1, b.0) };
    out.push(format!("{name}: meet"));
    p * 0.62 + q * 0.38
}

fn agree(a: &Inside, b: Option<&Inside>, out: &mut Vec<String>, rng: &mut Rng) -> Agreed {
    let (f, g) = (&FAMILIES[a.family], b.map(|b| &FAMILIES[b.family]));
    Agreed {
        bay: settle("bay", f.1, g.map(|g| g.1), out, rng),
        full: settle("full", f.3, g.map(|g| g.3), out, rng),
        raised: settle("raised", a.raised, b.map(|b| b.raised), out, rng),
        light: settle("light", a.light, b.map(|b| b.light), out, rng),
        rise: if b.is_some_and(|b| b.rise > a.rise) && rng.chance(0.3) { b.map_or(a.rise, |b| b.rise) } else { a.rise },
        // Water runs through an open door. It never stands deeper than its own room wants.
        wet: a.wet.max(b.map_or(0.0, |b| if a.lay != Lay::Pit { b.wet * 0.5 } else { 0.0 })),
    }
}

/// A place and a direction on the floor, so that a piece is written once.
#[derive(Clone, Copy)]
struct Turn { c: [f64; 2], d: [f64; 2] }
impl Turn {
    fn at(&self, u: f64, v: f64) -> [f64; 2] { [self.c[0] + self.d[0] * u - self.d[1] * v, self.c[1] + self.d[1] * u + self.d[0] * v] }
    fn span(&self, u: (f64, f64), v: (f64, f64)) -> [f64; 4] {
        let (a, b) = (self.at(u.0, v.0), self.at(u.1, v.1));
        [a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1])]
    }
    /// 0 if u runs along x, 2 if along z.
    fn axis(&self) -> f64 { if self.d[0] != 0.0 { 0.0 } else { 2.0 } }
    fn sign(&self) -> f64 { self.d[0] + self.d[1] }
}
const DIRS: [[f64; 2]; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];

struct Hand<'a> { site: &'a Site, out: Venue, rng: Rng, loose: usize, y: f64 }

impl Hand<'_> {
    fn part(&mut self, shape: Shape, solid: bool, s: [f64; 4], y: (f64, f64), p: [f64; 5], stuff: Stuff) -> bool {
        let e = 1e-6;
        let r = [s[0].max(0.0), s[1].min(self.site.width), s[2].max(0.0), s[3].min(self.site.depth)];
        let (y0, y1) = (self.y + y.0, (self.y + y.1).min(self.site.height));
        // What would be cut by a wall is left out unless it is square.
        let whole = r == s && y1 > self.y + y.1 - e;
        if r[1] - r[0] < 0.02 || r[3] - r[2] < 0.02 || y1 - y0 < 0.01 || !whole && shape != Shape::Block { return false }
        if solid && y0 < self.site.head.max(2.3) && y1 > 0.05 && self.site.keep.iter().any(|k| r[0] < k[1] - e && r[1] > k[0] + e && r[2] < k[3] - e && r[3] > k[2] + e) { return false }
        self.out.parts.push(Part { shape, b: [r[0], r[1], y0, y1, r[2], r[3]], p, stuff, solid, loose: self.loose });
        true
    }
    fn block(&mut self, t: &Turn, u: (f64, f64), y: (f64, f64), v: (f64, f64), stuff: Stuff) -> bool { self.part(Shape::Block, true, t.span(u, v), y, [0.0; 5], stuff) }
    fn trim(&mut self, t: &Turn, u: (f64, f64), y: (f64, f64), v: (f64, f64), stuff: Stuff) { self.part(Shape::Block, false, t.span(u, v), y, [0.0; 5], stuff); }
    fn form(&mut self, shape: Shape, t: &Turn, u: (f64, f64), y: (f64, f64), v: (f64, f64), p: [f64; 2], stuff: Stuff) -> bool { self.part(shape, true, t.span(u, v), y, [p[0], p[1], 0.0, 0.0, 0.0], stuff) }
    fn spot(&mut self, t: &Turn, u: f64, v: f64, y: f64, worth: usize) {
        let q = t.at(u, v);
        if q[0] > 0.3 && q[1] > 0.3 && q[0] < self.site.width - 0.3 && q[1] < self.site.depth - 0.3 { self.out.spots.push(Spot { at: [q[0], self.y + y, q[1]], worth, back: worth > 2 }) }
    }
    fn glow(&mut self, t: &Turn, u: f64, v: f64, y: f64, power: f64, tint: usize) {
        let q = t.at(u, v);
        self.out.lamps.push(Lamp { at: [q[0], (self.y + y).min(self.site.height - 0.3), q[1]], half: [7.0, 0.0], power, tint, point: true, bare: false });
    }
    fn any<T: Copy>(&mut self, from: &[T]) -> T { from[self.rng.below(from.len())] }
}

/// The floor as bays, each with a height.
struct Plan { nx: usize, nz: usize, b: [f64; 2], h: Vec<f64>, used: Vec<bool>, fixed: Vec<bool>, flights: Vec<(usize, usize, usize)> }
impl Plan {
    fn mid(&self, i: usize) -> [f64; 2] { [self.b[0] * ((i % self.nx) as f64 + 0.5), self.b[1] * ((i / self.nx) as f64 + 0.5)] }
    fn side(&self, i: usize, d: usize) -> Option<usize> {
        let (x, z) = ((i % self.nx) as i64 + [1, 0, -1, 0][d], (i / self.nx) as i64 + [0, 1, 0, -1][d]);
        if x >= 0 && z >= 0 && x < self.nx as i64 && z < self.nz as i64 { Some(x as usize + z as usize * self.nx) } else { None }
    }
    /// Bays that can be reached on foot from height 0, by flights and by going down.
    fn reached(&self, step: f64) -> Vec<bool> {
        let mut on: Vec<bool> = self.h.iter().map(|h| *h == 0.0).collect();
        let mut q: Vec<usize> = (0..on.len()).filter(|i| on[*i]).collect();
        while let Some(i) = q.pop() {
            for d in 0..4 {
                let Some(j) = self.side(i, d) else { continue };
                if !on[j] && (self.h[j] - self.h[i] <= step || self.flights.iter().any(|f| f.0 == i && f.1 == j)) { on[j] = true; q.push(j) }
            }
        }
        on
    }
}

/// Lays out the bays and their levels.
fn levels(s: &Site, lay: Lay, a: &Agreed, calm: f64, said: &mut Vec<String>, rng: &mut Rng) -> Plan {
    let count = |l: f64| ((l / a.bay).floor() as usize).max(1);
    let (nx, nz) = (count(s.width), count(s.depth));
    let n = nx * nz;
    let b = [s.width / nx as f64, s.depth / nz as f64];
    let mut p = Plan { nx, nz, b, h: vec![0.0; n], used: vec![false; n], fixed: vec![false; n], flights: vec![] };
    for i in 0..n {
        let q = p.mid(i);
        p.fixed[i] = s.keep.iter().any(|k| q[0] - b[0] * 0.5 < k[1] && q[0] + b[0] * 0.5 > k[0] && q[1] - b[1] * 0.5 < k[3] && q[1] + b[1] * 0.5 > k[2]);
        p.used[i] = p.fixed[i];
    }
    if n < 4 || nx < 2 || nz < 2 || matches!(lay, Lay::Cells | Lay::Maze | Lay::Vaults) { return p }
    let step = if s.step > 0.0 { s.step } else { 0.178 };
    let rise = (a.rise / step).round().max(1.0) * step;
    let most = s.height - rule("air.ceiling").bound.max(2.3);
    let want = (n as f64 * a.raised).round() as usize;
    let mut set = |p: &mut Plan, i: usize, h: f64| if !p.fixed[i] && h <= most { p.h[i] = h };
    // Nine of ten rooms take their shape from a section, or from two that share it; the rest from the way their kind is laid out.
    // A kind that is never raised keeps to one low level.
    let own = section(&s.inside);
    let shaped = n >= 6 && most > step && lay != Lay::Pit && calm > 0.0 && (own.is_some() || rng.chance(0.92));
    match lay {
        _ if shaped => {
            let mix = match own { Some(i) => Mix::with(i, s.height, rng), None => Mix::throw(s.height, rng) };
            let cap = if a.raised < 0.02 { 1.0 } else { (4.0 * calm).round().max(1.0) };
            // A level that people walk under is a storey; else it is a few steps.
            let storey = ((rule("room.height").bound + 0.5) / step).ceil() * step;
            let up = if s.height > 5.2 && rng.chance(0.5) { (storey / 3.0 / step).ceil() * step } else { rise };
            for i in 0..n {
                let q = p.mid(i);
                let k = mix.level(q[0] / s.width * 2.0 - 1.0, q[1] / s.depth * 2.0 - 1.0, [s.width * 0.5, s.depth * 0.5]).min(cap);
                if k > 0.0 { set(&mut p, i, k * up) }
            }
            said.push(format!("floor: {}", mix.say()));
        }
        // Up and up towards one corner, one level for each diagonal.
        Lay::Terrace => {
            let (fx, fz) = (rng.chance(0.5), rng.chance(0.5));
            let far = (nx + nz - 2) as f64;
            for i in 0..n {
                let (x, z) = (i % nx, i / nx);
                let k = ((if fx { nx - 1 - x } else { x }) + (if fz { nz - 1 - z } else { z })) as f64;
                let from = far * (1.0 - a.raised);
                if k > from { set(&mut p, i, ceil((k - from).min(4.0)) * rise) }
            }
        }
        // A gallery along the walls, with the middle left open.
        Lay::Court if want > 0 => {
            let h = if s.height > 5.6 { rise.max((2.9 / step).ceil() * step) } else { rise };
            for i in 0..n {
                let (x, z) = (i % nx, i / nx);
                if x == 0 || z == 0 || x + 1 == nx || z + 1 == nz { if rng.chance(0.85) { set(&mut p, i, h) } }
            }
        }
        _ => {
            let mut up = 0;
            for _ in 0..40 {
                if up >= want { break }
                let i = rng.below(n);
                let to = p.h[i] + rise;
                let (w, d) = (1 + rng.below(3), 1 + rng.below(3));
                for x in 0..w { for z in 0..d {
                    let (x, z) = (i % nx + x, i / nx + z);
                    if x >= nx || z >= nz { continue }
                    let j = x + z * nx;
                    let middle = lay == Lay::Axis && (if s.width >= s.depth { nz > 2 && z == nz / 2 } else { nx > 2 && x == nx / 2 });
                    if middle || p.h[j] >= to || p.h[j] < to - rise - 1e-6 { continue }
                    if p.h[j] == 0.0 { up += 1 }
                    set(&mut p, j, to);
                } }
            }
        }
    }
    // A way without a step between all the doors, straight and then round one corner.
    let door = |k: &[f64; 4]| { let at = |v: f64, b: f64, n: usize| ((v / b).max(0.0) as usize).min(n - 1); (at((k[0] + k[1]) * 0.5, b[0], nx), at((k[2] + k[3]) * 0.5, b[1], nz)) };
    if let Some(first) = s.keep.first() {
        let to = door(first);
        for k in &s.keep[1..] {
            let (mut x, mut z) = door(k);
            let turn = rng.chance(0.5);
            while (x, z) != to {
                p.h[x + z * nx] = 0.0;
                let along = if turn { x != to.0 } else { z == to.1 };
                if along { if x < to.0 { x += 1 } else { x -= 1 } } else if z < to.1 { z += 1 } else { z -= 1 }
            }
        }
    }
    p
}

/// A flight up to every level, or the level comes down again.
fn climb(p: &mut Plan, step: f64, rng: &mut Rng) {
    let most = rule("stair.flight").bound;
    loop {
        let on = p.reached(step);
        if on.iter().all(|o| *o) { return }
        let mut can = vec![];
        for i in 0..on.len() {
            if !on[i] || p.fixed[i] || p.flights.iter().any(|f| f.0 == i || f.1 == i) { continue }
            for d in 0..4 { if let Some(j) = p.side(i, d) { if !on[j] && p.h[j] - p.h[i] <= most { can.push((i, j, d)) } } }
        }
        if can.is_empty() {
            // The nearest of what nobody can get to comes down, and then it is tried again.
            for i in 0..on.len() { if !on[i] && (0..4).any(|d| p.side(i, d).is_some_and(|j| on[j])) { p.h[i] = 0.0 } }
            let h = p.h.clone();
            p.flights.retain(|f| h[f.1] > h[f.0]);
        } else {
            let f = can[rng.below(can.len())];
            p.used[f.0] = true;
            p.flights.push(f);
        }
    }
}

/// Plinths, galleries and flights, and what the rules say of them.
fn raise(o: &mut Hand, p: &Plan, r: &Inside) {
    let (rm, tr) = (rule("stair.riser").bound, rule("stair.tread").bound);
    let whole = Turn { c: [0.0, 0.0], d: DIRS[0] };
    for i in 0..p.h.len() {
        let t = p.h[i];
        if t <= 0.0 { continue }
        let q = p.mid(i);
        let (x, z) = ((q[0] - p.b[0] * 0.5, q[0] + p.b[0] * 0.5), (q[1] - p.b[1] * 0.5, q[1] + p.b[1] * 0.5));
        let open = t - 0.5 >= rule("room.height").bound;
        o.block(&whole, x, (if open { t - 0.5 } else { -0.5 }, t), z, r.stuff[0]);
        if open {
            // Columns stand in the corners of the bay, inside its edge.
            for (cx, cz) in [(x.0 + 0.3, z.0 + 0.3), (x.1 - 0.3, z.0 + 0.3), (x.0 + 0.3, z.1 - 0.3), (x.1 - 0.3, z.1 - 0.3)] { o.block(&whole, (cx - 0.22, cx + 0.22), (0.0, t - 0.5), (cz - 0.22, cz + 0.22), r.stuff[1]); }
            o.out.checks.push(Found { rule: "room.height", value: t - 0.5, ok: true });
        }
        for d in 0..4 {
            if !p.side(i, d).is_some_and(|j| p.h[j] < t - 1e-6) { continue }
            let k = Turn { c: q, d: DIRS[d] };
            let (l, w) = if d % 2 == 0 { (p.b[0] * 0.5, p.b[1] * 0.5) } else { (p.b[1] * 0.5, p.b[0] * 0.5) };
            o.trim(&k, (l, l + 0.05), (t - 0.16, t), (-w, w), r.stuff[3]);
            let stair = p.flights.iter().any(|f| f.1 == i && p.side(i, d) == Some(f.0));
            if o.site.guards && !stair { o.block(&k, (l - 0.1, l), (t, t + rule("guard.height").bound), (-w, w), Stuff::Steel); }
        }
    }
    if p.h.iter().any(|h| *h > 0.76) { let v = if o.site.guards { rule("guard.height").bound } else { 0.0 }; o.out.checks.push(Found { rule: "guard.height", value: v, ok: o.site.guards }) }
    for (i, j, d) in p.flights.iter().copied() {
        let up = p.h[j] - p.h[i];
        if up <= 1e-6 { continue }
        let (len, wide) = if d % 2 == 0 { (p.b[0], p.b[1] * 0.36) } else { (p.b[1], p.b[0] * 0.36) };
        // The slope of a real stair, however coarse the steps that are built.
        let (n, riser) = risers(up, rm);
        let run = (n as f64 * tr).min(len - 0.3);
        let k = if o.site.step > 0.0 { (up / o.site.step).round() as usize } else { n };
        let t = Turn { c: p.mid(i), d: DIRS[d] };
        // Three ways up: a ramp where there is length for one, a ladder in a room where people work, or else a stair.
        let way = o.rng.unit();
        if way < 0.3 && up / (len - 0.4) < 0.34 {
            o.part(Shape::Ramp, true, t.span((-len * 0.5 + 0.4, len * 0.5), (-wide, wide)), (p.h[i], p.h[j]), [t.axis(), t.sign(), 0.0, 0.0, 0.0], r.stuff[0]);
            let slope = up / (len - 0.4);
            o.out.checks.push(Found { rule: "ramp.slope", value: slope, ok: slope <= rule("ramp.slope").bound });
            continue;
        }
        if up >= 1.5 && way > if matches!(FAMILIES[r.family].0, "works" | "stacks" | "water" | "play") { 0.6 } else { 0.9 } {
            let e = len * 0.5;
            for s in [-0.28, 0.24] { o.trim(&t, (e - 0.16, e - 0.11), (p.h[i], (p.h[j] + 0.95).min(o.site.height - 0.1)), (s, s + 0.04), Stuff::Steel) }
            let mut y = p.h[i] + 0.3;
            while y < p.h[j] + 0.05 { o.trim(&t, (e - 0.16, e - 0.12), (y - 0.02, y + 0.02), (-0.28, 0.28), Stuff::Steel); y += 0.3 }
            o.part(Shape::Ladder, false, t.span((e - 0.95, e), (-0.6, 0.6)), (p.h[i], p.h[j]), [t.axis(), t.sign(), 0.0, 0.0, 0.0], Stuff::Steel);
            continue;
        }
        for g in 0..k {
            let (u, y) = (len * 0.5 - run + run * g as f64 / k as f64, up / k as f64);
            o.block(&t, (u, len * 0.5), (p.h[i] + y * g as f64, p.h[i] + y * (g + 1) as f64), (-wide, wide), r.stuff[0]);
        }
        let built = if o.site.step > 0.0 { up / k as f64 } else { riser };
        o.out.checks.push(Found { rule: "stair.riser", value: built, ok: built <= rm + 1e-9 });
        o.out.checks.push(Found { rule: "stair.flight", value: up, ok: up <= rule("stair.flight").bound });
        o.out.checks.push(Found { rule: "stair.width", value: wide * 2.0, ok: wide * 2.0 >= rule("stair.width").bound });
    }
    let mut seen: Vec<i64> = p.h.iter().map(|h| (h * 100.0) as i64).collect();
    seen.sort();
    seen.dedup();
    o.out.levels = seen.len();
}

/// Partitions: rooms in a room, or a maze. Every cell is joined to the rest by a spanning tree, and by a few ways more.
fn partitions(o: &mut Hand, r: &Inside, maze: bool) {
    let g = if maze { o.rng.range(2.4, 3.2) } else { o.rng.range(3.8, 5.4) };
    let (nx, nz) = (((o.site.width / g) as usize).max(1), ((o.site.depth / g) as usize).max(1));
    let (bx, bz) = (o.site.width / nx as f64, o.site.depth / nz as f64);
    let n = nx * nz;
    let mut open = vec![[false; 2]; n]; // to the right, and down
    let mut seen = vec![false; n];
    let mut st = vec![o.rng.below(n)];
    seen[st[0]] = true;
    let mut ends = vec![];
    let mut fresh = true;
    while let Some(i) = st.last().copied() {
        let (x, z) = (i % nx, i / nx);
        let mut go = vec![];
        if x + 1 < nx && !seen[i + 1] { go.push((i + 1, i, 0)) }
        if x > 0 && !seen[i - 1] { go.push((i - 1, i - 1, 0)) }
        if z + 1 < nz && !seen[i + nx] { go.push((i + nx, i, 1)) }
        if z > 0 && !seen[i - nx] { go.push((i - nx, i - nx, 1)) }
        if go.is_empty() { if fresh { ends.push(i) } fresh = false; st.pop(); continue }
        fresh = true;
        let (j, w, k) = go[o.rng.below(go.len())];
        open[w][k] = true;
        seen[j] = true;
        st.push(j);
    }
    let high = if !maze || o.rng.chance(0.3) { o.site.height } else { (o.site.height - 0.8).clamp(2.2, 3.5) };
    // A builder with coarse steps has coarse walls as well.
    let half = if maze || o.site.step > 0.3 { 0.25 } else { 0.12 };
    let t = Turn { c: [0.0, 0.0], d: DIRS[0] };
    let door = (rule("se.door.clear").bound * 0.5 + 0.2).max(0.6);
    for i in 0..n {
        for k in 0..2 {
            let (x, z) = (i % nx, i / nx);
            if k == 0 && x + 1 == nx || k == 1 && z + 1 == nz { continue }
            let f = Turn { c: [bx * (x + 1 - k) as f64, bz * (z + k) as f64], d: DIRS[1 - k] };
            let len = if k == 0 { bz } else { bx };
            // Along the wall from its corner; the other way for a wall that runs along z.
            if open[i][k] || o.rng.chance(if maze { 0.10 } else { 0.22 }) {
                if maze || o.rng.chance(0.25) { continue }
                let c = o.rng.range(door + 0.4, len - door - 0.4);
                for v in [(0.0, c - door), (c + door, len)] { o.block(&f, v, (0.0, high), (-half, half), r.stuff[1]); }
                // Where the floor is kept free there is no lintel, and then no frame.
                if o.block(&f, (c - door, c + door), (2.3, high), (-half, half), r.stuff[1]) { for v in [(c - door, c - door + 0.07), (c + door - 0.07, c + door)] { o.trim(&f, v, (0.0, 2.3), (-half - 0.03, half + 0.03), r.stuff[3]) } }
                o.out.checks.push(Found { rule: "door.clear", value: door * 2.0, ok: true });
            } else {
                o.block(&f, (-half, len + half), (0.0, high), (-half, half), if maze && r.stuff[1] == Stuff::Green { Stuff::Green } else { r.stuff[1] });
                o.trim(&f, (0.0, len), (0.0, 0.12), (-half - 0.02, half + 0.02), r.stuff[3]);
            }
        }
    }
    for i in ends { o.spot(&t, bx * ((i % nx) as f64 + 0.5), bz * ((i / nx) as f64 + 0.5), 0.0, if maze { 3 } else { 1 }) }
}

/// Columns on the grid with arches between them, both ways.
fn vaults(o: &mut Hand, p: &Plan, r: &Inside) {
    let (w, d, h) = (o.site.width, o.site.depth, o.site.height);
    for (n, len, wide, axis, b) in [(p.nx, w, d, 2.0, p.b[1]), (p.nz, d, w, 0.0, p.b[0])] {
        for i in 1..n {
            let c = len * i as f64 / n as f64;
            let m = (wide / b).round().max(1.0) as usize;
            for j in 0..m {
                let (a, e) = (wide * j as f64 / m as f64, wide * (j + 1) as f64 / m as f64);
                let half = (e - a) * 0.5 - 0.35;
                let top = (h - 0.4).min(half * 2.6 + 0.6).max(2.4);
                let s = if axis == 2.0 { [c - 0.3, c + 0.3, a, e] } else { [a, e, c - 0.3, c + 0.3] };
                // Here the wall is crossed: the hole goes through its thin side.
                o.part(Shape::Arch, true, s, (0.0, h), [2.0 - axis, (a + e) * 0.5, half, top, half * 0.98], r.stuff[1]);
            }
        }
    }
}

/// The structure and the lamps under the roof.
fn roof(o: &mut Hand, p: &Plan, r: &Inside, a: &Agreed, form: &Form) {
    let (w, d, h) = (o.site.width, o.site.depth, o.site.height);
    let t = if w >= d { Turn { c: [w * 0.5, d * 0.5], d: DIRS[0] } } else { Turn { c: [w * 0.5, d * 0.5], d: DIRS[1] } };
    let (hu, hv) = (w.max(d) * 0.5, w.min(d) * 0.5);
    let bay = if w >= d { p.b[0] } else { p.b[1] };
    let n = (hu * 2.0 / bay).round() as usize;
    // As deep as the span asks for, if there is height for it.
    let deep = (hv * 2.0 / 14.0).clamp(0.25, 2.0).min((h - 2.6).max(0.0) * 0.5);
    if deep > 0.2 && form.cover == Cover::Flat { match r.roof {
        Roof::Truss if h > 5.0 => for i in 1..n {
            let u = -hu + i as f64 * bay;
            for y in [(h - 0.5, h - 0.25), (h - 0.5 - deep, h - 0.25 - deep)] { o.trim(&t, (u - 0.15, u + 0.15), y, (-hv, hv), Stuff::Steel) }
            let m = ((hv * 2.0 / 1.5) as usize).max(2);
            for j in 0..m {
                let (v0, dv) = (-hv + hv * 2.0 * j as f64 / m as f64, hv * 2.0 / m as f64);
                o.trim(&t, (u - 0.07, u + 0.07), (h - 0.5 - deep, h - 0.25), (v0 - 0.06, v0 + 0.06), Stuff::Steel);
                for k in 0..5 {
                    let f = (k as f64 + 0.5) / 5.0;
                    let g = if j % 2 == 0 { f } else { 1.0 - f };
                    let (y, v) = (h - 0.35 - deep + deep * g, v0 + dv * f);
                    o.trim(&t, (u - 0.05, u + 0.05), (y - deep * 0.1 - 0.03, y + deep * 0.1 + 0.03), (v - dv * 0.1, v + dv * 0.1), Stuff::Steel);
                }
            }
        },
        Roof::Truss | Roof::Beams => for i in 1..n { let u = -hu + i as f64 * bay; o.trim(&t, (u - 0.22, u + 0.22), (h - deep, h), (-hv, hv), if r.stuff[2] == Stuff::Dark { Stuff::Concrete } else { r.stuff[2] }) },
        Roof::Coffers => {
            for i in 0..=n { let u = (-hu + i as f64 * bay).clamp(-hu + 0.2, hu - 0.2); o.trim(&t, (u - 0.2, u + 0.2), (h - 0.3, h), (-hv, hv), r.stuff[3]) }
            let m = ((hv * 2.0 / bay).round() as usize).max(1);
            for i in 0..=m { let v = (-hv + hv * 2.0 * i as f64 / m as f64).clamp(-hv + 0.2, hv - 0.2); o.trim(&t, (-hu, hu), (h - 0.3, h), (v - 0.2, v + 0.2), r.stuff[3]) }
        }
        Roof::Pipes => for i in 0..3 { let v = -hv + 0.5 + i as f64 * 0.45; let q = 0.1 + 0.05 * i as f64; o.part(Shape::Drum, false, t.span((-hu, hu), (v - q, v + q)), (h - 0.35 - q * 2.0, h - 0.35), [t.axis(), 0.0, 0.0, 0.0, 0.0], [Stuff::Steel, Stuff::Rust, Stuff::Steel][i]); },
        Roof::Lamps => {}
        Roof::Hung => for _ in 0..((w * d / 30.0) as usize).max(2) {
            let (u, v) = (o.rng.range(-hu + 0.8, hu - 0.8), o.rng.range(-hv + 0.8, hv - 0.8));
            let q = o.rng.range(0.2, 0.45);
            let y = h - o.rng.range(0.2, (h * 0.4).max(0.4));
            let m = o.any(&[Stuff::Red, Stuff::Blue, Stuff::Yellow]);
            if y - q * 2.0 > 2.0 { o.trim(&t, (u - 0.02, u + 0.02), (y, h), (v - 0.02, v + 0.02), Stuff::Steel); o.form(Shape::Egg, &t, (u - q, u + q), (y - q * 2.0, y), (v - q, v + q), [0.0; 2], m); }
        },
        _ => {}
    } }
    // Light. What sort, in `light.rs`; here only what the room looks like to it.
    let flat = form.cover == Cover::Flat;
    let scheme = crate::light::choose(r, h, a.light, &mut o.rng);
    let mut rng = Rng::new(o.rng.next());
    let floor = |x: f64, z: f64| { let (i, j) = (((x / p.b[0]) as usize).min(p.nx - 1), ((z / p.b[1]) as usize).min(p.nz - 1)); p.h[i + j * p.nx].max(0.0) };
    let (parts, lamps) = crate::light::light(&crate::light::Space { width: w, depth: d, height: h, light: a.light, flat, ceiling: &|x, z| form.ceiling(x.clamp(0.0, w), z.clamp(0.0, d)).min(h), outside: &|x, z| form.outside(x, z), floor: &floor, doors: &o.site.keep, built: &o.out.parts }, &scheme, &mut rng);
    o.out.parts.extend(parts);
    o.out.lamps.extend(lamps);
    o.out.scheme = Some(scheme);
    if o.out.lamps.is_empty() {
        let (at, top) = ([w * 0.5, (h * 0.7).min(form.ceiling(w * 0.5, d * 0.5) - 0.4), d * 0.5], form.ceiling(w * 0.5, d * 0.5));
        o.out.parts.extend(fitting(at, Some(top - at[1]), None, Some(at[1]), Stuff::Steel));
        o.out.lamps.push(Lamp { at, half: [hu * 1.6, 0.0], power: 0.5 + a.light, tint: r.tint, point: true, bare: false });
    }
}

/// What the walls carry, in a rhythm that skips the doors.
fn walls(o: &mut Hand, r: &Inside) {
    let (w, d, h) = (o.site.width, o.site.depth, o.site.height);
    for s in 0..4 {
        let n = DIRS[s];
        // u along the wall, v into the room.
        let c = [w * 0.5 - n[0] * w * 0.5, d * 0.5 - n[1] * d * 0.5];
        let t = Turn { c, d: [n[1], -n[0]] };
        let half = if s % 2 == 0 { d * 0.5 } else { w * 0.5 };
        let clear = |o: &Hand, u: (f64, f64)| { let q = t.span(u, (0.0, 0.5)); !o.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) };
        let (a, bb) = (r.stuff[1], r.stuff[3]);
        let pitch = match r.edge { Edge::Plain => 0.0, Edge::Windows => 2.2, Edge::Shutters => 4.4, Edge::Doors => 3.0, Edge::Drawers => 0.95, Edge::Lockers => 0.5, Edge::Shelves => 1.4, Edge::Frames => 3.0, Edge::Niches => 3.2, Edge::Rail => 2.0, Edge::Posters => 3.4, Edge::Hills => 1.8, Edge::Glazed => 1.6 };
        if pitch == 0.0 { continue }
        let m = ((half * 2.0 - 0.6) / pitch) as usize;
        for i in 0..m {
            let u = (i as f64 - (m as f64 - 1.0) * 0.5) * pitch;
            let e = pitch * 0.5;
            if !clear(o, (u - e, u + e)) { continue }
            match r.edge {
                // Windows into nothing, storey above storey. Now and then somebody is home.
                Edge::Windows => { let mut y = 1.0; while y + 1.6 < h { let lit = o.rng.chance(0.06); o.trim(&t, (u - 0.62, u + 0.62), (y - 0.06, y + 1.16), (0.0, 0.05), bb); o.trim(&t, (u - 0.55, u + 0.55), (y, y + 1.1), (0.05, 0.08), if lit { Stuff::Lamp } else { Stuff::Pane }); if lit { o.glow(&t, u, 0.9, y + 0.5, 0.8, 0) } y += 3.0 } }
                Edge::Shutters => { let y = (h - 0.3).min(3.0); o.trim(&t, (u - e + 0.15, u - e + 0.4), (0.0, y), (0.0, 0.22), a); o.trim(&t, (u - e + 0.4, u + e - 0.05), (y - 0.55, y), (0.0, 0.2), bb); let mut k = 0.0; while k < y - 0.6 { o.trim(&t, (u - e + 0.4, u + e - 0.05), (k, k + 0.09), (0.0, 0.07), Stuff::Steel); k += 0.14 } }
                Edge::Doors => { let mut y = 0.0; while y + 2.5 < h { for q in [(u - 0.62, u - 0.5), (u + 0.5, u + 0.62)] { o.trim(&t, q, (y, y + 2.22), (0.0, 0.1), Stuff::White) } o.trim(&t, (u - 0.62, u + 0.62), (y + 2.1, y + 2.22), (0.0, 0.1), Stuff::White); o.trim(&t, (u - 0.5, u + 0.5), (y, y + 2.1), (0.0, 0.04), Stuff::Wood); for q in [(0.25, 0.9), (1.1, 1.95)] { o.trim(&t, (u - 0.36, u + 0.36), (y + q.0, y + q.1), (0.04, 0.06), Stuff::Dark) } o.trim(&t, (u + 0.36, u + 0.43), (y + 1.0, y + 1.05), (0.04, 0.12), Stuff::Gold); y += 3.2 } }
                Edge::Drawers => { let mut y = 0.1; while y + 0.8 < h.min(9.0) { o.trim(&t, (u - 0.42, u + 0.42), (y, y + 0.68), (0.0, 0.05), a); o.trim(&t, (u + 0.2, u + 0.3), (y + 0.25, y + 0.42), (0.05, 0.1), Stuff::Steel); if y < 2.0 && o.rng.chance(0.07) { o.block(&t, (u - 0.38, u + 0.38), (y + 0.1, y + 0.2), (0.05, 1.5), Stuff::Rust); o.spot(&t, u, 1.0, y + 0.2, 2) } y += 0.78 } }
                Edge::Lockers => { let q = if o.rng.chance(0.06) { 0.45 } else { 0.38 }; o.block(&t, (u - 0.23, u + 0.23), (0.05, 1.95), (0.0, q), if i % 7 == 3 { a } else { bb }); o.trim(&t, (u + 0.12, u + 0.16), (0.95, 1.1), (q, q + 0.03), Stuff::Steel) }
                Edge::Shelves => { let y = (h - 0.3).min(5.4); o.block(&t, (u - e, u - e + 0.06), (0.0, y), (0.0, 0.4), Stuff::Wood); let mut k = 0.1; while k + 0.4 < y { o.trim(&t, (u - e, u + e), (k, k + 0.04), (0.0, 0.4), Stuff::Wood); if o.rng.chance(0.85) { let l = o.rng.range(0.3, 1.0); o.trim(&t, (u - e + 0.08, u - e + 0.08 + (pitch - 0.16) * l), (k + 0.04, k + 0.33), (0.05, 0.3), if bb == Stuff::Wood { Stuff::Books } else { bb }) } k += 0.42 } }
                // The middle of a picture hangs at the height of the eye.
                Edge::Frames => { let y = rule("gallery.eye").bound; let (p, q) = (o.rng.range(0.4, 1.15), o.rng.range(0.35, 0.85)); let m = o.any(&[Stuff::Dark, Stuff::Red, Stuff::Triangles, Stuff::Sick, Stuff::Blue, Stuff::Pane]); if y + q + 0.1 < h { o.trim(&t, (u - p, u + p), (y - q, y + q), (0.0, 0.06), bb); o.trim(&t, (u - p + 0.08, u + p - 0.08), (y - q + 0.08, y + q - 0.08), (0.06, 0.075), m); o.glow(&t, u, 0.9, y + q + 0.5, 0.45, 0) } }
                Edge::Niches => { for q in [(u - 0.95, u - 0.7), (u + 0.7, u + 0.95)] { o.trim(&t, q, (0.0, (h - 0.2).min(3.4)), (0.0, 0.25), a) } o.trim(&t, (u - 1.05, u + 1.05), ((h - 0.4).min(3.2), (h - 0.2).min(3.4)), (0.0, 0.32), bb); if o.rng.chance(0.3) { o.spot(&t, u, 0.5, 0.0, 1) } }
                Edge::Rail => o.trim(&t, (u - e, u + e), (0.9, 0.96), (0.05, 0.11), Stuff::Steel),
                Edge::Posters => { let m = o.any(&[Stuff::Blue, Stuff::Red, Stuff::Yellow, Stuff::Pane, Stuff::Triangles]); o.trim(&t, (u - 0.6, u + 0.6), (0.95, 2.35f64.min(h - 0.1)), (0.0, 0.06), Stuff::Steel); o.trim(&t, (u - 0.54, u + 0.54), (1.01, 2.29f64.min(h - 0.15)), (0.06, 0.08), m) }
                Edge::Hills => { let q = o.rng.range(0.5, 1.3); o.trim(&t, (u - e, u + e), (0.0, q * 0.5), (0.0, 0.05), Stuff::Green); o.trim(&t, (u - e * 0.7, u + e * 0.7), (q * 0.5, q * 0.8), (0.0, 0.05), Stuff::Green); if o.rng.chance(0.5) { let m = o.any(&[Stuff::Red, Stuff::Yellow, Stuff::Blue]); o.trim(&t, (u - 0.3, u + 0.3), (q + 0.4, q + 1.0), (0.0, 0.06), m) } }
                // Glass from the floor up, and a town on the other side of it where somebody left the light on.
                Edge::Glazed => {
                    let y = (h - 0.25).min(6.0);
                    o.trim(&t, (u - e, u + e), (0.12, y), (0.0, 0.03), Stuff::Pane);
                    for q in [(u - e, u - e + 0.06), (u + e - 0.06, u + e)] { o.trim(&t, q, (0.0, y), (0.0, 0.12), Stuff::Dark) }
                    for q in [(0.0, 0.12), (y - 0.08, y), (y * 0.42, y * 0.42 + 0.05)] { o.trim(&t, (u - e, u + e), q, (0.0, 0.1), Stuff::Dark) }
                    for _ in 0..3 { if o.rng.chance(0.3) { let (a, b) = (o.rng.range(-0.6, 0.6), o.rng.range(0.4, y - 0.4)); o.trim(&t, (u + a - 0.05, u + a + 0.05), (b, b + 0.07), (0.03, 0.036), Stuff::Lamp) } }
                }
                Edge::Plain => {}
            }
        }
        if matches!(r.edge, Edge::Doors | Edge::Posters | Edge::Frames) && h > 2.4 { let mut u = -half; while u < half { if clear(o, (u, u + 1.0)) { o.trim(&t, (u, (u + 1.0).min(half)), (0.92, 0.99), (0.0, 0.035), bb) } u += 1.0 } }
    }
}

fn seat(o: &mut Hand, t: &Turn, u: f64, v: f64, back: f64, m: Stuff) {
    o.trim(t, (u - 0.21, u + 0.21), (0.42, 0.47), (v - 0.21, v + 0.21), m);
    let b = v + 0.19 * back;
    o.trim(t, (u - 0.21, u + 0.21), (0.47, 0.9), (b - 0.02, b + 0.02), m);
    for i in [-0.18, 0.18] { o.trim(t, (u + i - 0.015, u + i + 0.015), (0.0, 0.42), (v - 0.18, v + 0.18), Stuff::Steel) }
}

/// One piece in a bay: `e` metres to each side of `t`, and `h` metres of air.
fn piece(o: &mut Hand, what: Piece, t: &Turn, e: f64, h: f64, r: &Inside) {
    use Piece::*;
    use Shape::{Drum, Egg, Pillar as Post, Ramp, Ring as Hoop, Spike};
    use Stuff::*;
    let (ax, sg) = (t.axis(), t.sign());
    let col = [Red, Blue, Yellow, Green];
    let z = [0.0; 2];
    match what {
        Tower => { // posts, a deck, a pointed roof, a slide, and steps so that it can be climbed
            let (g, p): (f64, f64) = ((e * 0.5).min(1.2), 1.5);
            if h < 3.3 { return piece(o, Blocks, t, e, h, r) }
            for (i, j) in [(-g, -g), (g, -g), (-g, g), (g, g)] { o.form(Post, t, (i - 0.12, i + 0.12), (0.0, (p + 2.0).min(h)), (j - 0.12, j + 0.12), z, Blue); }
            o.block(t, (-g, g), (p - 0.25, p), (-g, g), Steel);
            let m = o.any(&col);
            if h > p + 3.3 { o.form(Spike, t, (-g - 0.6, g + 0.6), (p + 1.9, p + 3.2), (-g - 0.6, g + 0.6), [1.0, 1.0], m); }
            o.form(Ramp, t, (g, e), (0.0, p), (-0.45, 0.45), [ax, -sg], Red);
            for i in 0..3 { o.block(t, (-e + (e - g) * i as f64 / 3.0, -g), (0.5 * i as f64, 0.5 * (i + 1) as f64), (-0.5, 0.5), Yellow); }
            o.form(Hoop, t, (-0.7, 0.7), (p + 0.05, p + 1.45), (g - 0.16, g + 0.16), [2.0 - ax, 0.15], Yellow);
            o.spot(t, 0.0, 0.0, p, 2);
        }
        Balls => {
            for v in [-e, e - 0.3] { o.block(t, (-e, e), (0.0, 0.5), (v, v + 0.3), Blue); }
            for u in [-e, e - 0.3] { o.block(t, (u, u + 0.3), (0.0, 0.5), (-e + 0.3, e - 0.3), Yellow); }
            for _ in 0..((e * e * 14.0) as usize).min(70) { let (u, v, g, y) = (o.rng.range(-e + 0.5, e - 0.5), o.rng.range(-e + 0.5, e - 0.5), o.rng.range(0.1, 0.15), o.rng.range(0.0, 0.22)); let m = o.any(&col); o.part(Egg, false, t.span((u - g, u + g), (v - g, v + g)), (y, y + g * 2.0), [0.0; 5], m); }
            o.spot(t, e * 0.3, -e * 0.2, 0.0, 2);
        }
        Hoops => for i in 0..3 { let u = (i as f64 - 1.0) * e * 0.7; o.form(Hoop, t, (u - 0.9, u + 0.9), (-0.3, 1.5), (-0.9, 0.9), [ax, 0.13], col[i]); },
        Springs => for i in 0..3 { let (u, v) = ((i as f64 - 1.0) * e * 0.6, o.rng.range(-0.6, 0.6)); o.form(Post, t, (u - 0.07, u + 0.07), (0.0, 0.5), (v - 0.07, v + 0.07), z, Steel); o.form(Egg, t, (u - 0.4, u + 0.4), (0.42, 0.95), (v - 0.24, v + 0.24), z, col[i]); o.form(Egg, t, (u + 0.15, u + 0.55), (0.8, 1.25), (v - 0.18, v + 0.18), z, col[i]); },
        Turner => { let m = o.any(&[Red, Yellow]); o.form(Post, t, (-1.3, 1.3), (-0.5, 0.25), (-1.3, 1.3), z, m); o.form(Post, t, (-0.08, 0.08), (0.0, 1.1), (-0.08, 0.08), z, Steel); o.form(Hoop, t, (-0.6, 0.6), (0.5, 1.7), (-0.6, 0.6), [1.0, 0.06], Blue); }
        Blocks => for i in 0..2 + o.rng.below(3) { let (u, v, g) = (o.rng.range(-e, e) * 0.6, o.rng.range(-e, e) * 0.6, o.rng.range(0.25, 0.55)); let m = col[i % 4]; if o.rng.chance(0.3) { o.form(Ramp, t, (u - g, u + g), (0.0, g * 1.4), (v - g, v + g), [ax, sg], m); } else { o.block(t, (u - g, u + g), (0.0, g * 1.6), (v - g, v + g), m); } },
        Slides => { let y = ((h - 1.8).min(2.0) * 2.0).floor().max(1.0) * 0.5; for i in 0..3 { let v = (i as f64 - 1.0) * 0.95; o.form(Ramp, t, (-e + 1.4, e * 0.6), (0.0, y), (v - 0.42, v + 0.42), [ax, -sg], [Yellow, Green, Yellow][i]); } o.block(t, (-e + 0.4, -e + 1.4), (0.0, y), (-1.5, 1.5), r.stuff[1]); let n = (y / 0.5) as usize; for i in 0..n.saturating_sub(1) { let q = (n - 1 - i) as f64; o.block(t, (-e + 0.4, -e + 1.4), (0.0, 0.5 * q), (1.5 + 0.45 * i as f64, 1.95 + 0.45 * i as f64), r.stuff[0]); } o.spot(t, -e + 0.9, 0.0, y, 2) }
        Carousel => { let g = (e * 0.85).min(2.4); o.form(Post, t, (-g, g), (-0.5, 0.3), (-g, g), z, Wood); o.form(Post, t, (-0.25, 0.25), (0.0, h.min(3.2)), (-0.25, 0.25), z, Gold); if h > 4.2 { o.form(Spike, t, (-g, g), (2.9, 4.1), (-g, g), [1.0, 1.0], Red); } for i in 0..5 { let a = i as f64 * 1.2566; let (u, v) = (crate::math::cos(a) * g * 0.7, crate::math::sin(a) * g * 0.7); o.trim(t, (u - 0.03, u + 0.03), (0.3, 2.9f64.min(h)), (v - 0.03, v + 0.03), Gold); o.form(Egg, t, (u - 0.4, u + 0.4), (0.8, 1.35), (v - 0.2, v + 0.2), z, [White, Red, Yellow, Blue, White][i]); } }
        Arcade => for i in 0..3 { let v = (i as f64 - 1.0) * 0.95; let m = col[i]; o.block(t, (-0.4, 0.4), (0.0, 1.0), (v - 0.38, v + 0.38), m); o.block(t, (-0.4, 0.1), (1.0, 1.95), (v - 0.38, v + 0.38), Dark); { let c = if o.rng.chance(0.5) { Lamp } else { Pane }; o.trim(t, (0.1, 0.13), (1.1, 1.6), (v - 0.3, v + 0.3), c); }; },
        // A carriage standing on its wheels: frame, skirt, a side of steel with a band of windows, two doors one of which is open, a rounded roof.
        Train => {
            let (l, q, top) = (e - 0.1, 1.2, (h - 0.25).min(3.15));
            if top < 2.7 { return }
            let paint = o.any(&[Blue, Green, Red, White]);
            for x in [-l * 0.62, l * 0.62] { o.trim(t, (x - 0.75, x + 0.75), (0.28, 0.52), (-0.8, 0.8), Dark); for u in [x - 0.45, x + 0.45] { for v in [-0.72, 0.72] { o.part(Drum, false, t.span((u - 0.3, u + 0.3), (v - 0.06, v + 0.06)), (0.0, 0.6), [2.0 - ax, 0.0, 0.0, 0.0, 0.0], Steel); } } }
            o.block(t, (-l, l), (0.60, 0.78), (-q, q), Dark);
            // Doors stand at a third of the length, on both sides.
            let door = [-l * 0.42, l * 0.42]; let open = o.rng.below(2);
            for s in [-1.0, 1.0] {
                let v = if s > 0.0 { (q - 0.08, q) } else { (-q, -q + 0.08) };
                let f = if s > 0.0 { (q, q + 0.015) } else { (-q - 0.015, -q) };
                let mut u = -l;
                for d in [door[0], door[1], l + 0.6] { let to = (d - 0.6).min(l); if to - u > 0.1 {
                    o.block(t, (u, to), (0.78, 1.55), v, paint); o.block(t, (u, to), (2.3, top - 0.35), v, paint);
                    o.trim(t, (u, to), (1.0, 1.1), f, White); o.trim(t, (u, to), (1.55, 2.3), v, Pane);
                    let k = ((to - u) / 1.1).round().max(1.0); for n in 0..=k as usize { let x = u + (to - u) * n as f64 / k; o.trim(t, ((x - 0.05).max(u), (x + 0.05).min(to)), (1.55, 2.3), v, paint); }
                } u = d + 0.6; }
                for (n, d) in door.into_iter().enumerate() { o.trim(t, (d - 0.6, d + 0.6), (2.68, top - 0.35), v, paint); if n == open { for a in [(d - 0.6, d - 0.48), (d + 0.48, d + 0.6)] { o.trim(t, a, (0.78, 2.68), v, Steel) } } else { o.block(t, (d - 0.58, d - 0.01), (0.80, 2.68), v, Steel); o.block(t, (d + 0.01, d + 0.58), (0.80, 2.68), v, Steel); for x in [d - 0.3, d + 0.3] { o.trim(t, (x - 0.17, x + 0.17), (1.55, 2.4), f, Pane) } } }
            }
            // Its ends, with a window for the driver and two lamps.
            for s in [-1.0, 1.0] { let u = if s > 0.0 { (l - 0.08, l) } else { (-l, -l + 0.08) }; let f = if s > 0.0 { (l, l + 0.02) } else { (-l - 0.02, -l) }; o.block(t, u, (0.78, top - 0.35), (-q + 0.08, q - 0.08), paint); o.trim(t, f, (1.5, 2.35), (-0.95, 0.95), Pane); for v in [-0.8, 0.8] { o.trim(t, f, (0.95, 1.13), (v - 0.09, v + 0.09), if s > 0.0 { Lamp } else { Red }) } o.trim(t, (f.0 - 0.1, f.1 + 0.1), (0.55, 0.75), (-0.2, 0.2), Steel) }
            // A roof of three planks, each narrower than the one below.
            for (y, k) in [(top - 0.35, 0.0), (top - 0.23, 0.14), (top - 0.12, 0.42)] { o.block(t, (-l, l), (y, y + 0.12), (-q + k, q - k), Steel); }
            for x in [-l * 0.5, l * 0.5] { o.trim(t, (x - 0.5, x + 0.5), (top, top + 0.12), (-0.4, 0.4), Dark) }
            // Benches along the sides and a rail to hold on to.
            let mid = l * 0.42 - 0.75; if mid > 0.4 { for v in [(-q + 0.08, -q + 0.5), (q - 0.5, q - 0.08)] { o.block(t, (-mid, mid), (1.12, 1.2), v, Wood); } }
            for v in [-0.45, 0.45] { o.part(Drum, false, t.span((-l + 0.2, l - 0.2), (v - 0.018, v + 0.018)), (2.55, 2.586), [ax, 0.0, 0.0, 0.0, 0.0], Chrome); }
            o.spot(t, 0.0, 0.0, 0.78, 2);
        }
        Tables => { let n = if e > 1.9 { 2 } else { 1 }; for i in 0..n { let v = (i as f64 - (n - 1) as f64 * 0.5) * 2.0; o.trim(t, (-e * 0.72, e * 0.72), (0.70, 0.76), (v - 0.36, v + 0.36), White); o.block(t, (-e * 0.55, e * 0.55), (0.0, 0.7), (v - 0.06, v + 0.06), Steel); for s in [-1.0, 1.0] { let mut u = -e * 0.6; while u < e * 0.65 { if o.rng.chance(0.85) { let w = o.rng.range(-0.08, 0.08); seat(o, t, u + w, v + 0.7 * s, s, if r.stuff[3] == Dark { Wood } else { r.stuff[3] }) } u += 0.75 } } if o.rng.chance(0.5) { let u = o.rng.range(-e * 0.4, e * 0.4); o.trim(t, (u - 0.2, u + 0.2), (0.76, 0.79), (v - 0.14, v + 0.14), Blue); o.part(Egg, false, t.span((u - 0.09, u + 0.09), (v - 0.09, v + 0.09)), (0.79, 0.95), [0.0; 5], Red); } } }
        Vending => { for i in 0..2 { let v = (i as f64 - 0.5) * 1.0; o.block(t, (-0.4, 0.4), (0.0, 1.9f64.min(h)), (v - 0.45, v + 0.45), [Blue, Red][i]); o.trim(t, (0.4, 0.43), (0.7, 1.7), (v - 0.36, v + 0.1), Lamp) } o.glow(t, 1.1, 0.0, 1.3, 1.0, 1); o.spot(t, 1.0, 0.0, 0.0, 1) }
        Counter => { o.block(t, (-e * 0.85, e * 0.85), (0.0, 1.0), (-0.35, 0.35), if r.family == 6 { White } else { r.stuff[1] }); o.trim(t, (-e * 0.9, e * 0.9), (1.0, 1.05), (-0.45, 0.45), Steel); for i in 0..3 { let u = (i as f64 - 1.0) * e * 0.5; o.part(Post, false, t.span((u - 0.16, u + 0.16), (-0.16, 0.16)), (1.05, 1.35), [0.0; 5], [Steel, r.stuff[3], White][i]); } }
        Kiosk => { let g = e.min(1.3); o.block(t, (-g, g), (0.0, 1.05), (-g, -g + 0.35), r.stuff[3]); for u in [-g, g - 0.35] { o.block(t, (u, u + 0.35), (0.0, 1.05), (-g + 0.35, g), r.stuff[3]); } if h > 2.8 { for (u, v) in [(-g, -g), (g - 0.1, -g), (-g, g - 0.1), (g - 0.1, g - 0.1)] { o.trim(t, (u, u + 0.1), (1.05, 2.4), (v, v + 0.1), Steel) } o.trim(t, (-g - 0.15, g + 0.15), (2.4, 2.7), (-g - 0.15, g + 0.15), if r.stuff[3] == Dark { White } else { r.stuff[3] }) } o.spot(t, 0.0, 0.0, 0.0, 2) }
        Sofa => { let m = o.any(&[Red, Green, Wood, Blue]); for s in [-1.0, 1.0] { let v = s * 1.05; o.block(t, (-0.95, 0.95), (0.0, 0.45), (v - 0.38, v + 0.38), m); let b = v + s * 0.3; o.block(t, (-0.95, 0.95), (0.45, 0.9), (b - 0.12, b + 0.12), m); for u in [-0.9, 0.9] { o.trim(t, (u - 0.1, u + 0.1), (0.45, 0.65), (v - 0.38, v + 0.38), m) } } o.trim(t, (-0.5, 0.5), (0.36, 0.41), (-0.3, 0.3), Wood); o.trim(t, (-0.03, 0.03), (0.0, 0.36), (-0.03, 0.03), Wood) }
        Piano => { o.block(t, (-0.75, 0.75), (0.65, 1.0), (-0.9, 0.5), Dark); for (u, v) in [(-0.6, -0.7), (0.6, -0.7), (0.0, 0.35)] { o.trim(t, (u - 0.06, u + 0.06), (0.0, 0.65), (v - 0.06, v + 0.06), Dark) } o.trim(t, (-0.65, 0.65), (0.72, 0.76), (0.5, 0.7), White); o.trim(t, (-0.35, 0.35), (0.44, 0.5), (0.95, 1.25), Dark) }
        Bed => { let n = if e > 1.9 { 2 } else { 1 }; for i in 0..n { let v = (i as f64 - (n - 1) as f64 * 0.5) * 2.1; o.block(t, (-1.0, 1.0), (0.25, 0.5), (v - 0.45, v + 0.45), White); o.trim(t, (-0.3, 1.0), (0.5, 0.54), (v - 0.47, v + 0.47), if r.stuff[3] == Steel { Blue } else { r.stuff[3] }); o.trim(t, (-0.95, -0.55), (0.5, 0.62), (v - 0.32, v + 0.32), White); for u in [-1.03, 1.0] { o.trim(t, (u, u + 0.03), (0.0, 0.95), (v - 0.45, v + 0.45), Steel) } } o.spot(t, 0.0, 0.0, 0.0, 1) }
        Trolley => { let u = o.rng.range(-0.5, 0.5); o.block(t, (u - 0.9, u + 0.9), (0.7, 0.8), (-0.3, 0.3), Steel); for i in [-0.75, 0.75] { for j in [-0.24, 0.24] { o.trim(t, (u + i - 0.02, u + i + 0.02), (0.0, 0.7), (j - 0.02, j + 0.02), Steel) } } if o.rng.chance(0.4) { o.trim(t, (u - 0.85, u + 0.85), (0.8, 0.84), (-0.36, 0.36), White) } }
        Curtain => if h > 2.3 { for v in [-1.0, 1.0] { let mut u = -1.2; while u < 1.2 { let q = v + if ((u * 5.0) as i64) % 2 == 0 { 0.03 } else { -0.03 }; o.trim(t, (u, u + 0.2), (0.35, 2.1), (q - 0.02, q + 0.02), Green); u += 0.2 } o.trim(t, (-1.3, 1.3), (2.1, 2.14), (v - 0.02, v + 0.02), Steel) } },
        Slab => { o.block(t, (-1.05, 1.05), (0.8, 0.9), (-0.4, 0.4), if r.family == 9 { Stone } else { Steel }); o.block(t, (-0.6, 0.6), (0.0, 0.8), (-0.2, 0.2), if r.family == 9 { Stone } else { White }); if h > 2.5 { o.trim(t, (-0.5, 0.5), (2.2, 2.28), (-0.12, 0.12), Lamp); o.trim(t, (-0.02, 0.02), (2.28, h), (-0.02, 0.02), Steel); o.glow(t, 0.0, 0.0, 2.0, 1.3, 4) } }
        Crops => {
            let kind = o.rng.below(4);
            let n = (e * 2.0) as usize;
            for i in 0..n {
                let v = -e + 0.5 + i as f64;
                o.trim(t, (-e, e), (0.0, 0.16), (v - 0.32, v + 0.32), Soil);
                let mut u = -e + 0.3;
                while u < e - 0.2 {
                    if o.rng.chance(0.8) {
                        let (g, y) = (o.rng.range(0.12, 0.26), [0.5, 1.5, 0.35, 2.0][kind] * o.rng.range(0.7, 1.15));
                        let m = if o.rng.chance(0.12) { Hay } else { Green };
                        if kind % 2 == 1 { o.trim(t, (u - 0.03, u + 0.03), (0.1, y), (v - 0.03, v + 0.03), m); o.trim(t, (u - g, u + g), (y * 0.55, y * 0.6), (v - 0.05, v + 0.05), m); o.trim(t, (u - 0.05, u + 0.05), (y * 0.8, y * 0.85), (v - g, v + g), m) }
                        else { o.trim(t, (u - g, u + g), (0.12, y * 0.7), (v - g, v + g), m); if o.rng.chance(0.3) { let m = o.any(&[Red, Yellow]); o.trim(t, (u - 0.1, u + 0.1), (y * 0.7, y * 0.7 + 0.15), (v - 0.1, v + 0.1), m) } }
                    }
                    u += 0.55;
                }
            }
            if h > 3.0 { let y = (h - 0.4).min(3.2); o.trim(t, (-e * 0.9, e * 0.9), (y, y + 0.06), (-0.12, 0.12), Lamp); o.glow(t, 0.0, 0.0, y - 0.2, 1.2, 3) }
        }
        Bales => { for i in 0..3 { let (u, v) = ([-0.9, 0.9, 0.0][i], [0.0, 0.1, 0.05][i]); let y = if i == 2 { 1.0 } else { 0.0 }; o.form(Drum, t, (u - 0.7, u + 0.7), (y, y + 1.1), (v - 0.55, v + 0.55), [ax, 0.0], Hay); } o.spot(t, 0.0, 1.0, 0.0, 2) }
        Silo => { let g = (e * 0.6).min(2.0); let y = (h - 0.8).min(7.0); if y > g * 1.6 + 1.0 { o.form(Post, t, (-g, g), (0.0, y - g * 0.6), (-g, g), z, Steel); o.form(Egg, t, (-g, g), (y - g * 1.4, y), (-g, g), z, Red); } }
        Cow => { o.form(Egg, t, (-0.8, 0.7), (0.55, 1.45), (-0.4, 0.4), z, White); o.form(Egg, t, (0.6, 1.1), (1.05, 1.6), (-0.2, 0.2), z, Dark); for (u, v) in [(-0.5, -0.22), (0.4, -0.22), (-0.5, 0.22), (0.4, 0.22)] { o.trim(t, (u - 0.06, u + 0.06), (0.0, 0.75), (v - 0.06, v + 0.06), Dark) } }
        Tree => { let y = (h - 0.4).min(o.rng.range(2.6, 5.5)); let g = (y * 0.26).min(e); o.form(Post, t, (-0.12, 0.12), (0.0, y * 0.3), (-0.12, 0.12), z, Wood); o.form(Spike, t, (-g, g), (y * 0.16, y), (-g, g), [1.0, 1.0], Green); }
        House => {
            let g = e * 0.8; let y = (h - 0.3).min(3.0);
            o.block(t, (-g * 0.5, g), (0.0, y), (-g, g), White);
            let k = (h - y - 0.2).min(g * 0.8);
            if k > 0.5 { for s in [-1.0, 1.0] { let v = if s < 0.0 { (-g - 0.2, 0.0) } else { (0.0, g + 0.2) }; let across = 2.0 - ax; let up = -s * if ax == 0.0 { sg } else { -sg }; o.form(Ramp, t, (-g * 0.5 - 0.3, g + 0.1), (y, y + k), v, [across, up], Dark); } }
            let f = -g * 0.5;
            o.trim(t, (f - 0.04, f), (0.5, 2.5f64.min(y)), (-0.45, 0.45), Wood);
            for v in [-g * 0.65, g * 0.65] { { let c = if o.rng.chance(0.25) { Lamp } else { Pane }; o.trim(t, (f - 0.05, f), (1.1, 2.2f64.min(y)), (v - 0.45, v + 0.45), c); } }
            o.block(t, (f - 0.8, f), (0.0, 0.5), (-0.7, 0.7), Concrete);
        }
        Lamppost => { let y = (h - 0.3).min(4.2); o.form(Post, t, (-0.07, 0.07), (0.0, y), (-0.07, 0.07), z, Dark); o.trim(t, (-0.07, 0.9), (y - 0.1, y), (-0.05, 0.05), Dark); o.trim(t, (0.5, 0.9), (y - 0.18, y - 0.1), (-0.12, 0.12), Lamp); o.glow(t, 0.7, 0.0, y - 0.4, 1.8, 0) }
        Barn => { let g = e * 0.85; let y = (h * 0.5).min(3.0); for v in [(-g, -g + 0.25), (g - 0.25, g)] { o.block(t, (-g, g), (0.0, y), v, Red); } o.block(t, (g - 0.25, g), (0.0, y), (-g + 0.25, g - 0.25), Red); for v in [(-g + 0.25, -0.8), (0.8, g - 0.25)] { o.block(t, (-g, -g + 0.25), (0.0, y), v, Red); } let k = (h - y - 0.2).min(g * 0.8); if k > 0.4 { for s in [-1.0, 1.0] { let v = if s < 0.0 { (-g, 0.0) } else { (0.0, g) }; let up = -s * if ax == 0.0 { sg } else { -sg }; o.form(Ramp, t, (-g, g), (y, y + k), v, [2.0 - ax, up], Dark); } } o.spot(t, g * 0.4, 0.0, 0.0, 3) }
        Pots => for i in 0..3 { let (u, v) = ((i as f64 - 1.0) * 0.95, o.rng.range(-0.4, 0.4)); o.form(Post, t, (u - 0.3, u + 0.3), (0.0, 0.5), (v - 0.3, v + 0.3), z, Brick); if o.rng.chance(0.7) { let y = o.rng.range(0.9, 1.6); o.trim(t, (u - 0.02, u + 0.02), (0.5, y), (v - 0.02, v + 0.02), Wood); o.part(Egg, false, t.span((u - 0.32, u + 0.32), (v - 0.32, v + 0.32)), (y - 0.35, y + 0.25), [0.0; 5], Green); } },
        Planter => { let g = (e * 0.7).min(1.6); for v in [-g, g - 0.25] { o.block(t, (-g, g), (0.0, 0.75), (v, v + 0.25), Check); } for u in [-g, g - 0.25] { o.block(t, (u, u + 0.25), (0.0, 0.75), (-g + 0.25, g - 0.25), Check); } o.block(t, (-g + 0.25, g - 0.25), (0.0, 0.5), (-g + 0.25, g - 0.25), Soil); for _ in 0..4 { let (u, v, y) = (o.rng.range(-g, g) * 0.6, o.rng.range(-g, g) * 0.6, o.rng.range(0.7, 1.5)); if o.rng.chance(0.6) { o.trim(t, (u - 0.02, u + 0.02), (0.5, y), (v - 0.02, v + 0.02), Green); o.trim(t, (u - 0.25, u + 0.25), (y - 0.05, y), (v - 0.05, v + 0.05), Green) } } o.spot(t, 0.0, 0.0, 0.5, 2) }
        Bench => { let m = if matches!(r.stuff[3], Yellow | Red | Blue) { r.stuff[3] } else { Wood }; for s in [-1.0, 1.0] { let v = s * 0.3; o.trim(t, (-e * 0.7, e * 0.7), (0.42, 0.48), (v - 0.22, v + 0.22), m); o.trim(t, (-e * 0.7, e * 0.7), (0.55, 0.92), (s * 0.05 - 0.02, s * 0.05 + 0.02), m) } for u in [-e * 0.55, e * 0.55] { o.block(t, (u - 0.05, u + 0.05), (0.0, 0.42), (-0.45, 0.45), Steel); } if o.rng.chance(0.3) { o.spot(t, 0.0, 0.3, 0.48, 1) } }
        Canopy => if h > 4.4 { o.form(Post, t, (-0.2, 0.2), (0.0, 3.4), (-0.2, 0.2), z, Steel); for s in [-1.0, 1.0] { let u = if s < 0.0 { (-e, 0.0) } else { (0.0, e) }; o.form(Ramp, t, u, (3.2, 4.1), (-e, e), [ax, s * sg], Dark); } } else { piece(o, Bench, t, e, h, r) },
        Clock => { let y = (h - 0.3).min(3.4); o.form(Post, t, (-0.09, 0.09), (0.0, y), (-0.09, 0.09), z, Dark); o.form(Drum, t, (-0.12, 0.12), (y - 0.9, y), (-0.45, 0.45), [ax, 0.0], White); for s in [-0.15, 0.13] { o.trim(t, (s, s + 0.02), (y - 0.47, y - 0.43), (0.0, 0.32), Dark); o.trim(t, (s, s + 0.02), (y - 0.45, y - 0.2), (-0.02, 0.02), Dark) } }
        Luggage => for i in 0..2 + o.rng.below(3) { let (u, v, g) = (o.rng.range(-0.9, 0.9), o.rng.range(-0.9, 0.9), o.rng.range(0.25, 0.45)); let m = o.any(&[Wood, Blue, Red, Dark, Green]); o.block(t, (u - g, u + g), (0.0, g * 1.3), (v - 0.16, v + 0.16), m); if i == 0 { o.spot(t, u, v + 0.8, 0.0, 1) } },
        Escalator => { // stairs that stopped. They go up to a landing with something on it
            let y = ((h - 2.3).min(3.0) * 2.0).floor().max(2.0) * 0.5;
            let n = (y / 0.5) as usize; let (a, b) = (-e, e - 1.2);
            for i in 0..n { let u = a + (b - a) * i as f64 / n as f64; o.block(t, (u, b), (0.5 * i as f64, 0.5 * (i + 1) as f64), (-0.6, 0.6), Steel); for v in [(-0.8, -0.6), (0.6, 0.8)] { o.trim(t, (u, u + (b - a) / n as f64), (0.0, 0.5 * (i + 1) as f64 + 0.85), v, Chrome) } }
            o.block(t, (b, e), (y - 0.5, y), (-1.0, 1.0), r.stuff[1]); o.block(t, (e - 0.3, e), (0.0, y - 0.5), (-1.0, 1.0), r.stuff[1]);
            o.spot(t, e - 0.6, 0.0, y, 3);
        }
        Barrier => for i in 0..3 { let v = (i as f64 - 1.0) * 1.35; o.block(t, (-0.7, 0.7), (0.0, 0.95), (v - 0.13, v + 0.13), Steel); o.trim(t, (-0.05, 0.05), (0.7, 0.75), (v + 0.13, v + 0.6), Chrome); o.trim(t, (0.55, 0.65), (0.95, 0.99), (v - 0.08, v + 0.08), Lamp) },
        Tub => { let g = (e * 0.85).min(2.4); let y = 1.0; let m = r.stuff[0]; for v in [-g, g - 0.4] { o.block(t, (-g, g), (0.0, y), (v, v + 0.4), m); } for u in [-g, g - 0.4] { o.block(t, (u, u + 0.4), (0.0, y), (-g + 0.4, g - 0.4), m); } o.block(t, (-g - 0.45, -g), (0.0, 0.5), (-0.7, 0.7), m); let q = t.span((-g + 0.4, g - 0.4), (-g + 0.4, g - 0.4)); let yy = o.y + y - 0.15; if q[0] > 0.0 && q[2] > 0.0 && q[1] < o.site.width && q[3] < o.site.depth { o.out.water.push([q[0], q[1], q[2], q[3], yy]) } o.spot(t, 0.0, 0.0, 0.0, 2) }
        KidSlide => { let y = ((h - 2.2).min(2.0) * 2.0).floor().max(2.0) * 0.5; o.form(Ramp, t, (-e * 0.1, e), (0.0, y), (-0.6, 0.6), [ax, -sg], White); o.block(t, (-e * 0.1 - 1.0, -e * 0.1), (0.0, y), (-0.6, 0.6), r.stuff[0]); let n = (y / 0.5) as usize - 1; for i in 0..n { o.block(t, (-e * 0.1 - 1.0 - 0.4 * (n - i) as f64, -e * 0.1 - 1.0), (0.5 * i as f64, 0.5 * (i + 1) as f64), (-0.6, 0.6), r.stuff[0]); } o.spot(t, -e * 0.1 - 0.5, 0.0, y, 2) }
        Ring => { // a moon gate: a wall across the way with a round hole to walk through
            let g = (e * 0.8).min(h * 0.42);
            let top = (g * 2.0 + 0.3).min(h);
            o.part(Shape::Bore, true, t.span((-e, e), (-0.28, 0.28)), (0.0, top), [2.0 - ax, t.c[1 - (ax == 0.0) as usize], o.y + g - 0.12, g, g], if r.stuff[1] == Dark { Concrete } else { r.stuff[1] });
            o.trim(t, (-e, e), (top, top + 0.12), (-0.36, 0.36), r.stuff[3]);
        }
        Pillar => { let g = (h * 0.055).clamp(0.22, 0.75); o.form(Post, t, (-g, g), (0.0, h), (-g, g), z, r.stuff[1]); o.trim(t, (-g - 0.12, g + 0.12), (0.0, 0.3), (-g - 0.12, g + 0.12), r.stuff[3]); o.trim(t, (-g - 0.12, g + 0.12), (h - 0.3, h), (-g - 0.12, g + 0.12), r.stuff[1]) }
        Cubicle => { let g = e * 0.92; o.block(t, (-g, g), (0.0, 1.45), (-0.05, 0.05), Paper); o.block(t, (-0.05, 0.05), (0.0, 1.45), (-g, -0.05), Paper); o.block(t, (-0.05, 0.05), (0.0, 1.45), (0.05, g), Paper); for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { let (u, v) = (i * g * 0.55, j * 0.4); o.trim(t, (u - g * 0.4, u + g * 0.4), (0.70, 0.74), (v - 0.3, v + 0.3), Wood); o.trim(t, (u - 0.22, u + 0.22), (0.8, 1.15), (v - j * 0.02 - 0.03, v - j * 0.02 + 0.03), Dark); if o.rng.chance(0.2) { o.trim(t, (u - 0.19, u + 0.19), (0.83, 1.12), (v + j * 0.02, v + j * 0.02 + 0.03), Lamp) } if o.rng.chance(0.75) { let w = o.rng.range(-0.2, 0.2); seat(o, t, u + w, j * 0.95, j, Dark) } } if o.rng.chance(0.3) { o.spot(t, g * 0.5, 0.9, 0.0, 1) } }
        // They have gone up to the ceiling, and their strings hang down.
        Balloons => for _ in 0..5 { let (u, v) = (o.rng.range(-e, e) * 0.8, o.rng.range(-e, e) * 0.8); let y = h - 0.24; let m = o.any(&[Red, Blue, Yellow]); o.part(Egg, false, t.span((u - 0.17, u + 0.17), (v - 0.17, v + 0.17)), (y - 0.2, y + 0.24), [0.0; 5], m); let l = o.rng.range(0.7, 1.3); o.trim(t, (u - 0.006, u + 0.006), (y - 0.2 - l, y - 0.2), (v - 0.006, v + 0.006), White) },
        Desk => for i in 0..2 { let v = (i as f64 - 0.5) * 1.9; o.trim(t, (-0.75, 0.75), (0.7, 0.75), (v - 0.36, v + 0.36), Wood); o.block(t, (0.4, 0.72), (0.0, 0.7), (v - 0.32, v + 0.32), Wood); o.trim(t, (-0.72, -0.67), (0.0, 0.7), (v - 0.32, v + 0.32), Wood); seat(o, t, -0.1, v + 0.6, 1.0, r.stuff[3]); if o.rng.chance(0.5) { o.trim(t, (-0.4, -0.05), (0.75, 1.05), (v - 0.2, v + 0.1), Dark) } },
        Shelf => { let y = (h - 0.4).min(if r.family == 11 { 4.6 } else { 2.0 }); o.block(t, (-e, e), (0.0, y), (-0.04, 0.04), Wood); for u in [-e, 0.0, e - 0.05] { o.trim(t, (u, u + 0.05), (0.0, y), (-0.4, 0.4), Wood) } let mut k = 0.08; while k + 0.35 < y { o.trim(t, (-e, e), (k, k + 0.04), (-0.4, 0.4), Wood); for s in [(-0.36, -0.06), (0.06, 0.36)] { if o.rng.chance(0.85) { let l = o.rng.range(0.3, 1.0); let m = if r.family == 11 { Books } else { o.any(&col) }; o.trim(t, (-e + 0.08, -e + 0.08 + (e * 2.0 - 0.2) * l), (k + 0.04, k + 0.3), s, m) } } k += 0.42 } o.spot(t, 0.0, 0.9, 0.0, 0) }
        Rack => { let y = (h - 0.4).min(if r.family == 2 { 2.1 } else { 4.4 }); for u in [-e * 0.95, -0.04, e * 0.95 - 0.08] { for v in [-0.55, 0.47] { o.block(t, (u, u + 0.08), (0.0, y), (v, v + 0.08), if r.family == 2 { Dark } else { Blue }); } } let mut k = 0.12; while k < y { o.trim(t, (-e * 0.95, e * 0.95), (k, k + 0.08), (-0.55, 0.55), if r.family == 2 { Dark } else { Yellow }); if r.family == 2 { let mut u = -e * 0.85; while u < e * 0.85 { if o.rng.chance(0.5) { o.trim(t, (u, u + 0.05), (k + 0.2, k + 0.24), (-0.57, -0.55), Lamp) } u += 0.22 } o.trim(t, (-e * 0.92, e * 0.92), (k + 0.1, k + 0.8), (-0.5, 0.5), Dark) } else { for i in 0..3 { if o.rng.chance(0.6) { let u = -e * 0.9 + i as f64 * e * 0.62; let g = o.rng.range(0.4, 0.8); let m = o.any(&[Wood, Wood, White, Steel]); o.trim(t, (u, u + e * 0.5), (k + 0.08, k + 0.08 + g), (-0.45, 0.45), m) } } } k += if r.family == 2 { 0.95 } else { 1.35 } } o.block(t, (-e * 0.9, e * 0.9), (0.0, y), (-0.04, 0.04), Dark); o.spot(t, 0.0, 1.0, 0.0, 1) }
        Files => { let n = ((e * 1.8) / 0.55) as usize; for i in 0..n { let u = -e * 0.9 + i as f64 * 0.55; o.block(t, (u, u + 0.5), (0.0, 1.35), (-0.3, 0.3), Steel); for k in 0..4 { { let c = if o.rng.chance(0.1) { Rust } else { Steel }; o.trim(t, (u + 0.03, u + 0.47), (0.04 + 0.33 * k as f64, 0.33 + 0.33 * k as f64), (0.3, 0.32), c); }; o.trim(t, (u + 0.2, u + 0.3), (0.18 + 0.33 * k as f64, 0.2 + 0.33 * k as f64), (0.32, 0.35), Dark) } } }
        Seats => { let n = ((e * 2.0) / 1.1) as usize; for i in 0..n { let v = -e + 0.6 + i as f64 * 1.1; let mut u = -e * 0.9; while u < e * 0.9 { if o.rng.chance(0.93) { seat(o, t, u, v, 1.0, if matches!(r.stuff[3], Gold | Yellow) { Red } else { r.stuff[3] }) } u += 0.55 } } }
        Pews => { let n = ((e * 2.0) / 1.2) as usize; for i in 0..n { let u = -e + 0.6 + i as f64 * 1.2; o.block(t, (u - 0.2, u + 0.2), (0.0, 0.45), (-e * 0.85, e * 0.85), Wood); o.block(t, (u + 0.2, u + 0.28), (0.0, 0.95), (-e * 0.85, e * 0.85), Wood); } }
        Altar => { let g = e.min(1.8); o.block(t, (-g, g), (0.0, 0.5), (-g, g), r.stuff[0]); o.block(t, (-0.45, 0.45), (0.5, 1.4), (-1.0, 1.0), Stone); o.trim(t, (-0.5, 0.5), (1.4, 1.46), (-1.1, 1.1), Gold); for v in [-0.8, 0.8] { o.trim(t, (-0.04, 0.04), (1.46, 1.85), (v - 0.04, v + 0.04), White); o.trim(t, (-0.03, 0.03), (1.85, 1.95), (v - 0.03, v + 0.03), Lamp) } o.glow(t, 0.9, 0.0, 2.2, 1.6, 0); o.spot(t, 0.0, 0.0, 1.46, 3) }
// Nobody can say what it is of, but it was made with care: a column without an end, rings that hold each other, or a stone that should fall.
        Statue => {
            let s = ((h - 1.2) / 2.6).clamp(0.6, 2.2).min(e * 0.8); let m = o.any(&[Stone, Dark, White, r.stuff[3]]); let y = 0.62;
            for (k, a, b) in [(0.62, 0.0, 0.10), (0.55, 0.10, y - 0.07), (0.60, y - 0.07, y)] { o.block(t, (-k * s, k * s), (a, b), (-k * s, k * s), Stone); }
            let high = (h - y - 0.35).min(2.6 * s);
            match o.rng.below(3) {
                0 => { let n = (high / (0.62 * s)).round().max(2.0); let k = high / n; for i in 0..n as usize { let a = y + k * i as f64; o.form(Spike, t, (-0.26 * s, 0.26 * s), (a, a + k * 0.5), (-0.26 * s, 0.26 * s), [1.0, -1.0], m); o.form(Spike, t, (-0.26 * s, 0.26 * s), (a + k * 0.5, a + k), (-0.26 * s, 0.26 * s), [1.0, 1.0], m); } }
                1 => { let q = (high * 0.36).min(0.95 * s); for (a, y, w) in [(ax, y + q, 0.11), (2.0 - ax, y + q * 1.75, 0.09)] { let (u, v) = if a == ax { (0.12 * s, q) } else { (q, 0.12 * s) }; o.form(Hoop, t, (-u, u), (y - q, y + q), (-v, v), [a, w * s], m); } }
                _ => { let q = 0.42 * s; o.form(Spike, t, (-0.36 * s, 0.36 * s), (y, y + high * 0.62), (-0.36 * s, 0.36 * s), [1.0, 1.0], Stone); o.form(Egg, t, (-q, q), (y + high * 0.6, (y + high * 0.6 + q * 1.5).min(h - 0.1)), (-q, q), z, m); }
            }
            o.glow(t, 1.1 * s, 0.3, y + 1.3 * s, 0.9, r.tint)
        }
        Plinth => { let y = rule("gallery.plinth").bound; o.block(t, (-0.32, 0.32), (0.0, y), (-0.32, 0.32), if r.stuff[1] == Dark { Dark } else { White }); let m = o.any(&[Gold, Stone, Red, Chrome, Blue]); let s = o.any(&[Egg, Spike, Post]); o.form(s, t, (-0.22, 0.22), (y, y + 0.55), (-0.22, 0.22), if s == Spike { [1.0, 1.0] } else { z }, m); o.glow(t, 0.7, 0.0, (h - 0.4).min(3.0), 1.1, 4); o.spot(t, 0.9, 0.0, 0.0, 1) }
        HangWall => { let y = (h - 0.6).min(3.4); o.block(t, (-e * 0.8, e * 0.8), (0.0, y), (-0.12, 0.12), r.stuff[1]); let eye = rule("gallery.eye").bound; for s in [-1.0, 1.0] { let (p, q) = (o.rng.range(0.4, e * 0.55), o.rng.range(0.35, 0.9)); let m = o.any(&[Dark, Red, Triangles, Blue, Sick, Gold]); let f = |a: f64, b: f64| if s > 0.0 { (0.12 + a, 0.12 + b) } else { (-0.12 - b, -0.12 - a) }; o.trim(t, (-p, p), (eye - q, eye + q), f(0.0, 0.04), Wood); o.trim(t, (-p + 0.07, p - 0.07), (eye - q + 0.07, eye + q - 0.07), f(0.04, 0.055), m); o.glow(t, 0.0, s * 1.1, y, 0.8, 4) } }
        Rope => { for u in [-1.0, 0.0, 1.0] { o.form(Post, t, (u - 0.05, u + 0.05), (0.0, 0.95), (-0.05, 0.05), z, Gold); } for u in [-1.0, 0.0] { for i in 0..5 { let f = (i as f64 + 0.5) / 5.0; let y = 0.85 - 0.25 * 4.0 * f * (1.0 - f); o.trim(t, (u + f - 0.1, u + f + 0.1), (y - 0.025, y + 0.025), (-0.025, 0.025), Red) } } }
        Tank => { let g = (e * 0.55).min(1.5); let y = (h - 0.5).min(4.5); if r.family == 8 { o.block(t, (-e * 0.85, e * 0.85), (0.0, 0.7), (-g, g), Dark); o.block(t, (-e * 0.85, e * 0.85), (0.7, y.min(2.8)), (-g, g), Pane); o.glow(t, 0.0, g + 0.7, 1.7, 1.5, 1) } else { o.form(Post, t, (-g, g), (0.3, y), (-g, g), z, if r.stuff[3] == Rust { Rust } else { Steel }); for k in [0.25, 0.6, 0.9] { o.form(Hoop, t, (-g - 0.08, g + 0.08), (y * k - g - 0.08, y * k + g + 0.08), (-g - 0.08, g + 0.08), [1.0, 0.08], Dark); } o.form(Drum, t, (g, e), (0.6, 0.9), (-0.15, 0.15), [ax, 0.0], Rust); } }
        Machine => { let g = e * 0.75; o.block(t, (-g, g), (0.0, 0.6), (-0.9, 0.9), Dark); o.form(Drum, t, (-g * 0.8, g * 0.3), (0.5, 2.1f64.min(h)), (-0.8, 0.8), [ax, 0.0], r.stuff[3]); o.block(t, (g * 0.35, g * 0.95), (0.6, 1.9f64.min(h)), (-0.6, 0.6), Steel); o.form(Hoop, t, (g * 0.3, g * 0.36 + 0.1), (0.3, 1.9), (-0.8, 0.8), [ax, 0.05], Yellow); for i in 0..3 { let v = -0.35 + 0.35 * i as f64; o.trim(t, (g * 0.95, g * 0.95 + 0.03), (1.3, 1.4), (v - 0.06, v + 0.06), [Red, Yellow, Lamp][i]) } }
        Barrels => { for i in 0..5 { let (u, v) = ([-0.7, 0.0, 0.7, -0.35, 0.4][i], [-0.35, -0.4, -0.3, 0.35, 0.4][i]); let m = o.any(&[Rust, Blue, Steel, Yellow]); o.form(Post, t, (u - 0.3, u + 0.3), (0.0, 0.92), (v - 0.3, v + 0.3), z, m); } o.spot(t, 0.0, 1.1, 0.0, 1) }
        Washers => { let n = ((e * 1.9) / 0.75) as usize; for i in 0..n { let u = -e * 0.95 + i as f64 * 0.75; o.block(t, (u, u + 0.7), (0.0, 1.0), (-0.35, 0.35), White); o.form(Hoop, t, (u + 0.1, u + 0.6), (0.25, 0.75), (0.32, 0.42), [2.0 - ax, 0.05], Steel); o.trim(t, (u + 0.18, u + 0.52), (0.33, 0.67), (0.35, 0.36), Pane) } }
        Basins => { let n = ((e * 1.8) / 0.9) as usize; for i in 0..n { let u = -e * 0.9 + i as f64 * 0.9; o.block(t, (u, u + 0.6), (0.6, 0.85), (-0.25, 0.25), White); o.trim(t, (u + 0.27, u + 0.33), (0.0, 0.6), (-0.05, 0.05), Steel); o.trim(t, (u + 0.27, u + 0.33), (0.85, 1.1), (-0.2, -0.15), Chrome); } o.block(t, (-e * 0.9, e * 0.9), (0.0, 1.9f64.min(h)), (-0.32, -0.25), r.stuff[1]); }
        Crates => { for _ in 0..3 { let (u, v) = (o.rng.range(-e, e) * 0.55, o.rng.range(-e, e) * 0.55); o.block(t, (u - 0.5, u + 0.5), (0.0, 1.0), (v - 0.5, v + 0.5), Wood); for y in [0.0, 0.88] { o.trim(t, (u - 0.53, u + 0.53), (y, y + 0.12), (v - 0.53, v + 0.53), Hay) } } o.spot(t, 0.0, 0.0, 0.0, 2) }
        // The floor sinks away in steps, and something lies at the bottom.
        // A column for something that is not a person: base, shaft with ribs, and a head that carries the roof.
        Colossus => {
            let g = (h * 0.075).clamp(0.4, 1.7).min(e * 0.7);
            o.block(t, (-g * 1.35, g * 1.35), (0.0, 0.5), (-g * 1.35, g * 1.35), r.stuff[0]);
            o.form(Post, t, (-g, g), (0.5, h), (-g, g), z, r.stuff[1]);
            for i in 0..8 { let a = i as f64 * 0.785398; let (u, v) = (crate::math::cos(a) * g, crate::math::sin(a) * g); o.form(Post, t, (u - g * 0.13, u + g * 0.13), (0.5, h - g), (v - g * 0.13, v + g * 0.13), z, r.stuff[1]); }
            for (k, m) in [(1.15, r.stuff[1]), (1.3, r.stuff[3]), (1.45, r.stuff[1])].into_iter().enumerate().map(|(i, q)| (i as f64, q)) { o.trim(t, (-g * m.0, g * m.0), (h - g * (0.9 - 0.3 * k), h - g * (0.6 - 0.3 * k)), (-g * m.0, g * m.0), m.1) }
        }
        // A tower house: storeys that step in, lit windows, a point on top.
        Spire => {
            let mut g = (e * 0.8).min(2.6);
            let n = (((h - 2.0) / 3.4) as usize).clamp(1, 6);
            let mut y = 0.0;
            for i in 0..n {
                let top = y + (h - 1.5 - g).max(1.0) / n as f64;
                let round = i > 0 && r.stuff[1] == White;
                if round { o.form(Post, t, (-g, g), (y, top), (-g, g), z, r.stuff[1]); } else { o.block(t, (-g, g), (y, top), (-g, g), r.stuff[1]); }
                o.trim(t, (-g - 0.12, g + 0.12), (top - 0.2, top), (-g - 0.12, g + 0.12), r.stuff[3]);
                for (u, v, a, b) in [(g, 0.0, 0.05, 0.22), (-g, 0.0, 0.05, 0.22), (0.0, g, 0.22, 0.05), (0.0, -g, 0.22, 0.05)] { let lit = if o.rng.chance(0.4) { Lamp } else { Pane }; if top - y > 1.8 { o.trim(t, (u - a, u + a), (y + 0.7, y + 1.7), (v - b, v + b), lit) } }
                y = top;
                g *= 0.76;
            }
            let point = (g * 2.6).min(h - y);
            if point > 0.4 { o.form(Shape::Spike, t, (-g * 1.25, g * 1.25), (y, y + point), (-g * 1.25, g * 1.25), [1.0, 1.0], r.stuff[3]); }
            o.glow(t, g + 1.6, 0.0, 2.0, 0.9, 0);
        }
        Dome => {
            let g = (e * 0.8).min(h * 0.3).min(2.8);
            for i in 0..8 { let a = i as f64 * 0.785398; let (u, v) = (crate::math::cos(a) * g, crate::math::sin(a) * g); o.form(Post, t, (u - 0.16, u + 0.16), (0.0, g * 1.2), (v - 0.16, v + 0.16), z, r.stuff[1]); }
            o.form(Post, t, (-g * 1.12, g * 1.12), (g * 1.2, g * 1.2 + 0.35), (-g * 1.12, g * 1.12), z, r.stuff[1]);
            o.form(Egg, t, (-g, g), (g * 0.75, g * 2.3), (-g, g), z, r.stuff[1]);
            o.form(Shape::Spike, t, (-0.15, 0.15), (g * 2.25, g * 2.25 + 0.9), (-0.15, 0.15), [1.0, 1.0], Gold);
            o.glow(t, 0.0, 0.0, 1.6, 1.2, 0);
            o.spot(t, 0.0, 0.0, 0.0, 1);
        }
        // A door far too high for anybody, in a wall that belongs to nothing. Light comes through the crack.
        Gate => {
            let (g, y) = ((e * 0.9).min(3.0), (h - 0.8).min(9.0));
            for k in 0..3 { let q = g - 0.28 * k as f64; let (a, b) = (0.75 - 0.2 * k as f64, y - 0.4 * k as f64); for s in [-1.0, 1.0] { let v = if s < 0.0 { (-q, -q + 0.3) } else { (q - 0.3, q) }; o.block(t, (-a, a), (0.0, b), v, r.stuff[1]); } o.trim(t, (-a, a), (b - 0.4, b), (-q, q), r.stuff[1]); }
            let q = g - 0.86;
            let top = y - 1.2;
            for s in [-1.0, 1.0] { let v = if s < 0.0 { (-q, -0.06) } else { (0.06, q) }; o.block(t, (-0.12, 0.12), (0.0, top), v, r.stuff[3]); for k in 0..(top / 1.4) as usize { o.trim(t, (-0.18, 0.18), (0.3 + k as f64 * 1.4, 0.42 + k as f64 * 1.4), v, Dark) } }
            o.trim(t, (-0.05, 0.05), (0.0, top), (-0.06, 0.06), Lamp);
            o.glow(t, 1.6, 0.0, 1.8, 1.5, 0);
        }
        // A room of light that something holds out into the dark.
        GlassBox => {
            let mut y = 2.8;
            let n = (((h - 3.0) / 3.6) as usize).clamp(0, 5);
            o.form(Post, t, (-0.35, 0.35), (0.0, h), (-0.35, 0.35), z, Concrete);
            for _ in 0..n {
                let (u, v) = (o.rng.range(-0.5, 0.5) * e, o.rng.range(-0.3, 0.3) * e);
                let (a, b) = (e * 0.75, e * 0.45);
                let (u, v) = (u.clamp(-e + a, e - a), v.clamp(-e + b, e - b));
                o.block(t, (u - a, u + a), (y, y + 0.18), (v - b, v + b), Dark);
                o.trim(t, (u.min(0.0) - 0.2, u.max(0.0) + 0.2), (y - 0.3, y), (v.min(0.0) - 0.2, v.max(0.0) + 0.2), Concrete);
                o.block(t, (u - a, u + a), (y + 2.2, y + 2.4), (v - b, v + b), Dark);
                o.trim(t, (u - a * 0.9, u + a * 0.9), (y + 2.12, y + 2.2), (v - b * 0.8, v + b * 0.8), Lamp);
                for (p, q) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] { o.trim(t, (u + p * (a - 0.05) - 0.05, u + p * (a - 0.05) + 0.05), (y + 0.18, y + 2.2), (v + q * (b - 0.05) - 0.05, v + q * (b - 0.05) + 0.05), Steel) }
                o.glow(t, u, v, y + 1.3, 1.3, 0);
                y += 3.6;
            }
        }
        Garden => {
            let g = (e * 0.85).min(2.4);
            o.block(t, (-g, g), (0.0, 0.5), (-g, g), r.stuff[1]);
            o.trim(t, (-g + 0.15, g - 0.15), (0.5, 0.56), (-g + 0.15, g - 0.15), Grass);
            for _ in 0..7 { let (u, v, q) = (o.rng.range(-0.75, 0.75) * g, o.rng.range(-0.75, 0.75) * g, o.rng.range(0.25, 0.6)); o.part(Egg, false, t.span((u - q, u + q), (v - q, v + q)), (0.4, 0.5 + q * 1.4), [0.0; 5], Green); }
            for v in [-g - 0.04, g] { for i in 0..5 { let u = -g + g * 0.4 * i as f64 + 0.2; let y = o.rng.range(0.1, 0.4); o.trim(t, (u, u + 0.25), (y, 0.56), (v, v + 0.04), Green) } }
        }
        Pump => {
            for v in [-0.9, 0.9] { o.block(t, (-0.35, 0.35), (0.0, 1.75), (v - 0.28, v + 0.28), [Red, White][(v > 0.0) as usize]); for s in [-1.0, 1.0] { o.trim(t, (s * 0.36 - 0.02, s * 0.36 + 0.02), (1.15, 1.55), (v - 0.2, v + 0.2), Lamp) } o.form(Post, t, (-0.05, 0.05), (0.4, 1.2), (v + 0.3, v + 0.4), z, Dark); }
            o.block(t, (-0.7, 0.7), (0.0, 0.16), (-1.5, 1.5), Concrete);
            if h > 4.2 { o.form(Post, t, (-0.15, 0.15), (0.0, 3.4), (-0.15, 0.15), z, Steel); o.block(t, (-e, e), (3.4, 3.75), (-e, e), White); for s in [-1.0, 1.0] { o.trim(t, (s * (e - 0.03) - 0.03, s * (e - 0.03) + 0.03), (3.45, 3.7), (-e, e), Red) } for (u, v) in [(-0.6, -0.6), (0.6, 0.6), (-0.6, 0.6), (0.6, -0.6)] { o.trim(t, (u * e - 0.2, u * e + 0.2), (3.36, 3.4), (v * e - 0.2, v * e + 0.2), Lamp) } }
            o.glow(t, 0.8, 0.0, 2.8, 1.6, 1);
        }
        // Water that falls from the roof into a basin.
        Falls => {
            let g = (e * 0.6).min(1.6);
            for v in [-g, g - 0.3] { o.block(t, (-g, g), (0.0, 0.6), (v, v + 0.3), r.stuff[0]); }
            for u in [-g, g - 0.3] { o.block(t, (u, u + 0.3), (0.0, 0.6), (-g, g), r.stuff[0]); }
            o.trim(t, (-g + 0.3, g - 0.3), (0.3, 0.42), (-g + 0.3, g - 0.3), Chrome);
            for i in 0..5 { let v = (i as f64 - 2.0) * g * 0.24; let q = o.rng.range(0.03, 0.08); o.trim(t, (-q, q), (0.4, h), (v - g * 0.1, v + g * 0.1), Chrome) }
            o.glow(t, g + 0.8, 0.0, 1.5, 0.9, 1);
        }
        // A stair that broke. What is left of it stands on its own piers, and the next step is a jump away.
        Shards => { let n = 4; for i in 0..n {
            let q = (e / n as f64 * 0.8).min(0.7);
            let u = -e + e * 2.0 * (i as f64 + 0.5) / n as f64;
            let v = o.rng.range(-0.35, 0.35) * e;
            let y = ((i + 1) as f64 * 0.5).min(h - 2.0);
            if y > 0.3 { o.block(t, (u - q * 0.6, u + q * 0.6), (0.0, y - 0.2), (v - q * 0.6, v + q * 0.6), r.stuff[1]); o.block(t, (u - q, u + q), (y - 0.2, y), (v - q, v + q), r.stuff[0]); }
            if i + 1 == n { o.spot(t, u, v, y, 2) }
        } }
        // A stair that turns round a post. It ends at a landing with something on it.
        TurnStair => {
            let g = (e * 0.95).min(1.9);
            let top = ((h - 2.0).min(4.0) * 2.0).floor() * 0.5;
            o.form(Post, t, (-0.2, 0.2), (0.0, top + 1.0), (-0.2, 0.2), z, r.stuff[3]);
            let n = (top / 0.5) as usize;
            for i in 0..n { let a = i as f64 * 0.62; let (u, v) = (crate::math::cos(a) * g * 0.6, crate::math::sin(a) * g * 0.6); let y = (i + 1) as f64 * 0.5; o.block(t, (u - 0.5, u + 0.5), (y - 0.2, y), (v - 0.5, v + 0.5), r.stuff[0]); if i + 1 == n { o.spot(t, u, v, y, 2) } }
            o.glow(t, 0.9, 0.0, top + 0.6, 0.9, r.tint);
        }
        // Homes for people who had money.
        Lounge => { let m = o.any(&[White, Dark, Carpet, Green]); let g = (e * 0.95).min(1.9); o.trim(t, (-g, g), (0.0, 0.02), (-g, g), Carpet); o.block(t, (-g, g), (0.12, 0.42), (g - 0.9, g), m); o.block(t, (-g, g), (0.42, 0.78), (g - 0.25, g), m); o.block(t, (-g, -g + 0.9), (0.12, 0.42), (-g * 0.3, g - 0.9), m); o.block(t, (-g, -g + 0.25), (0.42, 0.78), (-g * 0.3, g - 0.25), m); for i in 0..3 { let u = -g * 0.5 + i as f64 * g * 0.6; o.trim(t, (u - 0.2, u + 0.2), (0.42, 0.74), (g - 0.4, g - 0.24), if i == 1 { Gold } else { r.stuff[3] }) } o.block(t, (-0.1, g * 0.75), (0.0, 0.3), (-0.45, 0.35), Stone); o.trim(t, (-0.15, g * 0.75 + 0.05), (0.3, 0.34), (-0.5, 0.4), Dark); o.spot(t, g * 0.4, -g * 0.8, 0.0, 1) }
        Island => { let g = (e * 0.9).min(1.7); o.block(t, (-g, g), (0.0, 0.86), (-0.42, 0.38), r.stuff[3]); o.trim(t, (-g - 0.06, g + 0.06), (0.86, 0.93), (-0.5, 0.62), Stone); o.trim(t, (-g * 0.6, -g * 0.2), (0.925, 0.935), (-0.25, 0.2), Steel); o.trim(t, (g * 0.3, g * 0.34), (0.93, 1.25), (-0.3, -0.26), Chrome); o.trim(t, (g * 0.3, g * 0.34), (1.21, 1.25), (-0.3, -0.05), Chrome); for i in 0..3 { let u = g * (i as f64 - 1.0) * 0.6; o.form(Post, t, (u - 0.03, u + 0.03), (0.0, 0.62), (0.87, 0.93), z, Steel); o.form(Post, t, (u - 0.19, u + 0.19), (0.62, 0.68), (0.71, 1.09), z, Dark); if h > 2.5 && h < 9.0 { let y = 1.95; o.trim(t, (u - 0.01, u + 0.01), (y + 0.2, h), (-0.01, 0.01), Dark); o.part(Spike, false, t.span((u - 0.15, u + 0.15), (-0.15, 0.15)), (y, y + 0.22), [1.0, 1.0, 0.0, 0.0, 0.0], Gold); o.trim(t, (u - 0.05, u + 0.05), (y - 0.04, y + 0.03), (-0.05, 0.05), Lamp) } } o.glow(t, 0.0, 0.0, 1.8, 1.1, 0) }
        Kitchen => { let y = (h - 0.1).min(2.4); o.block(t, (-e, e), (0.0, 0.88), (-0.32, 0.3), r.stuff[3]); o.trim(t, (-e, e), (0.88, 0.94), (-0.32, 0.34), Stone); o.trim(t, (-e, e), (0.94, 1.5), (-0.32, -0.28), Stone); o.block(t, (-e, e), (1.5, y), (-0.32, 0.05), r.stuff[3]); o.trim(t, (-e, e), (1.47, 1.5), (-0.1, 0.0), Lamp); o.block(t, (e - 0.8, e), (0.94, y), (-0.32, 0.32), Steel); let n = (e * 2.0 / 0.6) as usize; for i in 1..n { let u = -e + i as f64 * e * 2.0 / n as f64; o.trim(t, (u - 0.006, u + 0.006), (0.1, 0.84), (0.3, 0.31), Dark) } o.glow(t, 0.0, 0.8, 1.6, 0.8, 0) }
        Hearth => { let y = (h - 0.05).min(6.0); o.block(t, (-0.45, 0.45), (0.0, 0.45), (-e * 0.8, e * 0.8), Stone); o.block(t, (-0.4, 0.4), (1.15, y), (-e * 0.55, e * 0.55), r.stuff[1]); for s in [-1.0, 1.0] { let v = s * (e * 0.55 - 0.15); o.block(t, (-0.4, 0.4), (0.45, 1.15), (v - 0.15, v + 0.15), r.stuff[1]); } o.trim(t, (-0.12, 0.12), (0.47, 0.56), (-e * 0.35, e * 0.35), Dark); for i in 0..5 { let v = (i as f64 - 2.0) * e * 0.14; let q = o.rng.range(0.1, 0.3); o.part(Spike, false, t.span((-0.06, 0.06), (v - 0.06, v + 0.06)), (0.54, 0.6 + q), [1.0, 1.0, 0.0, 0.0, 0.0], Lamp); } o.glow(t, 0.9, 0.0, 0.8, 1.6, 0) }
        Suite => { let g = (e * 0.8).min(1.1); o.trim(t, (-e * 0.9, e * 0.9), (0.0, 0.02), (-e * 0.9, e * 0.9), Carpet); o.block(t, (-1.05, 1.05), (0.12, 0.34), (-g, g), Wood); o.block(t, (-1.0, 1.0), (0.34, 0.6), (-g + 0.05, g - 0.05), White); o.trim(t, (-1.02, 0.35), (0.58, 0.66), (-g, g), r.stuff[3]); o.block(t, (1.05, 1.15), (0.0, 1.35), (-e * 0.95, e * 0.95), r.stuff[3]); for v in [-g * 0.5, g * 0.5] { o.trim(t, (0.55, 0.95), (0.6, 0.76), (v - 0.33, v + 0.33), White) } for s in [-1.0, 1.0] { let v = s * (g + 0.35); if g + 0.6 < e { o.block(t, (0.6, 1.05), (0.0, 0.5), (v - 0.24, v + 0.24), Wood); o.trim(t, (0.8, 0.84), (0.5, 0.72), (v - 0.02, v + 0.02), Gold); o.part(Post, false, t.span((0.7, 0.94), (v - 0.12, v + 0.12)), (0.72, 0.94), [0.0; 5], Lamp); } } o.glow(t, 0.4, 0.0, 1.5, 0.9, 0); o.spot(t, -e * 0.8, 0.0, 0.0, 1) }
        Wardrobe => { let y = (h - 0.05).min(2.6); let n = ((e * 2.0) / 0.9) as usize; o.block(t, (-e, e), (0.0, y), (-0.35, -0.3), Wood); for i in 0..=n { let u = (-e + i as f64 * e * 2.0 / n as f64).min(e - 0.05); o.block(t, (u, u + 0.05), (0.0, y), (-0.35, 0.3), Wood); if i == n { continue } o.trim(t, (u, u + e * 2.0 / n as f64), (y - 0.45, y - 0.4), (-0.3, 0.3), Wood); o.trim(t, (u + 0.05, u + e * 2.0 / n as f64), (y - 0.6, y - 0.57), (-0.02, 0.01), Chrome); let mut a = u + 0.12; while a < u + e * 2.0 / n as f64 - 0.1 { if o.rng.chance(0.75) { let l = o.rng.range(0.7, 1.4); let m = o.any(&[White, Dark, Dark, Carpet, Red, Blue]); o.trim(t, (a, a + 0.045), (y - 0.62 - l, y - 0.62), (-0.24, 0.22), m) } a += 0.08 } } o.trim(t, (-e, e), (y - 0.4, y - 0.38), (0.24, 0.28), Lamp); o.glow(t, 0.0, 0.9, y - 0.4, 0.8, 0); o.spot(t, 0.0, 0.8, 0.0, 2) }
        Vanity => { let g = e * 0.85; o.block(t, (-g, g), (0.45, 0.85), (-0.3, 0.28), r.stuff[3]); o.trim(t, (-g - 0.03, g + 0.03), (0.85, 0.9), (-0.3, 0.32), Stone); for u in [-g * 0.5, g * 0.5] { o.part(Post, false, t.span((u - 0.22, u + 0.22), (-0.2, 0.22)), (0.9, 1.04), [0.0; 5], White); o.trim(t, (u - 0.015, u + 0.015), (0.9, 1.2), (-0.26, -0.23), Gold); o.trim(t, (u - 0.015, u + 0.015), (1.17, 1.2), (-0.26, -0.08), Gold) } o.block(t, (-g, g), (0.0, (h - 0.05).min(2.5)), (-0.38, -0.3), Stone); o.trim(t, (-g * 0.94, g * 0.94), (1.25, 2.1f64.min(h - 0.2)), (-0.3, -0.285), Chrome); o.trim(t, (-g * 0.94, g * 0.94), (2.12f64.min(h - 0.18), 2.16f64.min(h - 0.14)), (-0.3, -0.22), Lamp); o.glow(t, 0.0, 0.6, 1.9, 1.0, 4) }
        Hole => if o.site.dig && o.y == 0.0 { let g = (e * 0.9).min(2.4); for i in 0..3 { let q = g - 0.55 * i as f64; if q > 0.5 { o.part(Shape::Cut, true, t.span((-q, q), (-q, q)), (-0.5 * (i + 1) as f64, 0.3), [0.0; 5], r.stuff[0]); } } o.spot(t, 0.0, 0.0, -1.5, 2) } else { piece(o, Pillar, t, e, h, r) },
    }
}

/// The floor walked in cells of a quarter metre of plan and any height.
/// Returns the doors that the first one leads to, and the bays that were reached.
fn walk(s: &Site, parts: &[Part], p: &Plan) -> (Vec<bool>, Vec<bool>) {
    let g = 0.5;
    let (nx, nz) = ((s.width / g) as usize, (s.depth / g) as usize);
    let step = if s.step > 0.0 { s.step } else { 0.2 } + 0.03;
    let mut cols: Vec<Vec<(f64, f64)>> = vec![vec![]; nx * nz];
    let mut low = vec![0.0f64; nx * nz];
    for q in parts.iter().filter(|q| q.solid) {
        for x in (q.b[0] / g) as usize..(ceil(q.b[1] / g) as usize).min(nx) { for z in (q.b[4] / g) as usize..(ceil(q.b[5] / g) as usize).min(nz) {
            let (cx, cz) = ((x as f64 + 0.5) * g, (z as f64 + 0.5) * g);
            if cx < q.b[0] - 1e-6 || cx > q.b[1] + 1e-6 || cz < q.b[4] - 1e-6 || cz > q.b[5] + 1e-6 { continue }
            match q.shape {
                Shape::Cut => low[x + z * nx] = low[x + z * nx].min(q.b[2]),
                Shape::Arch => { let u = if q.p[0] == 0.0 { cz } else { cx }; if (u - q.p[1]).abs() > q.p[2] * 0.75 { cols[x + z * nx].push((q.b[2], q.b[3])) } }
                Shape::Ramp => { let f = if q.p[0] == 0.0 { (cx - q.b[0]) / (q.b[1] - q.b[0]) } else { (cz - q.b[4]) / (q.b[5] - q.b[4]) }; cols[x + z * nx].push((q.b[2], q.b[2] + (q.b[3] - q.b[2]) * if q.p[1] > 0.0 { f } else { 1.0 - f })) }
                Shape::Ring => cols[x + z * nx].push((q.b[2], q.b[2] + q.p[1] * 2.0)),
                Shape::Slant if q.p[1] == 0.0 => if cx * q.p[0] + cz * q.p[2] > q.p[3] - 0.2 { cols[x + z * nx].push((q.b[2], q.b[3])) },
                Shape::Slant => { let y = (q.p[3] - cx * q.p[0] - cz * q.p[2]) / q.p[1]; cols[x + z * nx].push((y.clamp(q.b[2], q.b[3]), q.b[3])) }
                Shape::Bore if q.p[0] == 1.0 => { let (u, v) = ((cx - q.p[1]) / q.p[3], (cz - q.p[2]) / q.p[4]); if u * u + v * v > 0.94 { cols[x + z * nx].push((q.b[2], q.b[3])) } }
                Shape::Bore => { let u = ((if q.p[0] == 0.0 { cz } else { cx }) - q.p[1]) / q.p[3]; let e = root(1.0 - u * u) * q.p[4]; if q.p[2] + e < q.b[3] { cols[x + z * nx].push(((q.p[2] + e).max(q.b[2]), q.b[3])) } if q.p[2] - e > q.b[2] { cols[x + z * nx].push((q.b[2], (q.p[2] - e).min(q.b[3]))) } }
                // Roofs that begin over everybody's head.
                Shape::Bowl | Shape::Groin | Shape::Wave => if q.b[2] > 0.0 { cols[x + z * nx].push((q.b[3] - 0.1, q.b[3])) },
                _ => cols[x + z * nx].push((q.b[2], q.b[3])),
            }
        } }
    }
    // Where a person can stand in a column, from the ground up.
    let stand: Vec<Vec<f64>> = (0..nx * nz).map(|i| {
        let mut at = vec![low[i]];
        for c in cols[i].iter() { at.push(c.1) }
        at.retain(|y| *y < s.height - 1.7 && !cols[i].iter().any(|c| c.0 < y + 1.7 && c.1 > y + 0.02));
        at
    }).collect();
    let mut on: Vec<Vec<bool>> = stand.iter().map(|c| vec![false; c.len()]).collect();
    let cell = |k: &[f64; 4]| { let x = (((k[0] + k[1]) * 0.5 / g).max(0.0) as usize).min(nx - 1); let z = (((k[2] + k[3]) * 0.5 / g).max(0.0) as usize).min(nz - 1); x + z * nx };
    let mut q = vec![];
    if let Some(k) = s.keep.first() { let i = cell(k); if let Some(j) = stand[i].iter().position(|y| y.abs() < 0.02) { on[i][j] = true; q.push((i, j)) } }
    let ladders: Vec<&Part> = parts.iter().filter(|q| q.shape == Shape::Ladder).collect();
    while let Some((i, j)) = q.pop() {
        let y = stand[i][j];
        // Up a ladder, and off at the top.
        let (cx, cz) = (((i % nx) as f64 + 0.5) * g, ((i / nx) as f64 + 0.5) * g);
        for l in ladders.iter().filter(|l| cx > l.b[0] && cx < l.b[1] && cz > l.b[4] && cz < l.b[5] && y >= l.b[2] - 0.05 && y < l.b[3]) {
            let (dx, dz) = if l.p[0] == 0.0 { (l.p[1], 0.0) } else { (0.0, l.p[1]) };
            for far in [0.5, 1.0, 1.5] {
                let (x, z) = ((cx + dx * far) / g, (cz + dz * far) / g);
                if x < 0.0 || z < 0.0 || x as usize >= nx || z as usize >= nz { continue }
                let k = x as usize + z as usize * nx;
                for m in 0..stand[k].len() { if !on[k][m] && (stand[k][m] - l.b[3]).abs() < 0.05 { on[k][m] = true; q.push((k, m)) } }
            }
        }
        for (dx, dz) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (x, z) = ((i % nx) as i64 + dx, (i / nx) as i64 + dz);
            if x < 0 || z < 0 || x >= nx as i64 || z >= nz as i64 { continue }
            let k = x as usize + z as usize * nx;
            for m in 0..stand[k].len() {
                // Up by a step at most, down by any drop that a person survives.
                if !on[k][m] && stand[k][m] <= y + step && stand[k][m] > y - 6.0 && !cols[k].iter().any(|c| c.0 < y + 1.7 && c.1 > y.max(stand[k][m]) + 0.02) { on[k][m] = true; q.push((k, m)) }
            }
        }
    }
    let doors = s.keep.iter().map(|k| { let i = cell(k); stand[i].iter().zip(&on[i]).any(|(y, o)| y.abs() < 0.02 && *o) }).collect();
    let bays = (0..p.h.len()).map(|b| (0..nx * nz).any(|i| ((i % nx) as f64 + 0.5) * g / p.b[0] >= (b % p.nx) as f64 && ((i % nx) as f64 + 0.5) * g / p.b[0] < (b % p.nx + 1) as f64 && ((i / nx) as f64 + 0.5) * g / p.b[1] >= (b / p.nx) as f64 && ((i / nx) as f64 + 0.5) * g / p.b[1] < (b / p.nx + 1) as f64 && stand[i].iter().zip(&on[i]).any(|(y, o)| *o && ((y - p.h[b]).abs() < 0.02 || *y < 0.0 && p.h[b] == 0.0)))).collect();
    (doors, bays)
}

/// One piece by itself, for a builder that lays out its own floor. The site
/// gives the bay: its size and height.
pub fn single(site: &Site, what: Piece) -> Venue {
    let r = inside(&site.inside);
    let mut o = Hand { site, out: Venue::default(), rng: Rng::new(site.seed), loose: 1, y: 0.0 };
    let e = site.width.min(site.depth) * 0.5 - 0.15;
    let t = Turn { c: [site.width * 0.5, site.depth * 0.5], d: o.any(&DIRS) };
    piece(&mut o, what, &t, e, site.height, r);
    o.out
}

/// Solves the room. A room that cannot be walked is thrown away and tried again
/// with less raised floor, and the last time with none.
pub fn solve(site: &Site) -> Venue {
    let mut best: Option<(f64, Venue)> = None;
    for n in 0..14 {
        let v = attempt(site, n);
        let bad = v.checks.iter().filter(|c| !c.ok).map(|c| match c.rule { "inside.doors" => c.value * 1000.0, "inside.levels" => c.value, _ => 0.0 }).sum::<f64>();
        if bad == 0.0 { return v }
        if best.as_ref().is_none_or(|b| bad < b.0) { best = Some((bad, v)) }
    }
    best.unwrap().1
}

fn attempt(site: &Site, n: u64) -> Venue {
    let r = inside(&site.inside);
    let guest = site.guest.as_ref().map(|g| inside(g)).filter(|g| g.id != r.id);
    let mut rng = Rng::new(site.seed.wrapping_add(n.wrapping_mul(0x9E37_79B9)));
    let mut argued = vec![];
    let mut a = agree(r, guest, &mut argued, &mut rng);
    // Some insides are one place and are drawn as one, three times in four. What does not fit the room goes on below.
    if n < 6 && scene::of(r.id).is_some() && (n > 0 || rng.chance(0.75)) { if let Some(v) = scene::compose(site, &a, &mut rng) { return v } }
    a.raised *= 1.0 - n.min(5) as f64 * 0.2;
    let mut p = levels(site, r.lay, &a, 1.0 - n.min(5) as f64 * 0.2, &mut argued, &mut rng);
    let step = if site.step > 0.0 { site.step } else { 0.178 };
    climb(&mut p, step + 1e-6, &mut rng);
    let form = Form::choose(site, r, 1.0 - n.min(5) as f64 * 0.2, &mut rng);
    // Nothing stands where the wall has moved in, and no floor is raised into the roof.
    for i in 0..p.h.len() {
        let q = p.mid(i);
        if form.outside(q[0], q[1]) { p.used[i] = true }
        let e = [p.b[0] * 0.5 - 0.1, p.b[1] * 0.5 - 0.1];
        let low = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 0.0)].into_iter().map(|c: (f64, f64)| form.ceiling(q[0] + e[0] * c.0, q[1] + e[1] * c.1)).fold(site.height, f64::min);
        while p.h[i] > 0.0 && p.h[i] + 2.3 > low { p.h[i] = ((p.h[i] - step.max(0.1)) / step).round().max(0.0) * step }
    }
    climb(&mut p, step + 1e-6, &mut rng);
    let mut o = Hand { site, out: Venue { argued, ..Default::default() }, rng, loose: 0, y: 0.0 };
    o.out.parts.extend(form.parts(r));
    raise(&mut o, &p, r);
    let flat = p.h.iter().all(|h| *h == 0.0);
    // What carries a roof that comes down inside the room.
    if form.cover != Cover::Flat { for q in form.posts() {
        if form.outside(q[0], q[1]) { continue }
        let i = ((q[0] / p.b[0]) as usize).min(p.nx - 1) + ((q[1] / p.b[1]) as usize).min(p.nz - 1) * p.nx;
        if p.flights.iter().any(|f| f.0 == i || f.1 == i) { continue }
        let g = if site.height > 7.0 { 0.32 } else { 0.22 };
        o.part(Shape::Pillar, true, [q[0] - g, q[0] + g, q[1] - g, q[1] + g], (0.0, form.ceiling(q[0], q[1]).min(site.height)), [0.0; 5], r.stuff[1]);
    } }
    let small = site.width.min(site.depth) < 4.6;
    match r.lay {
        Lay::Cells | Lay::Maze if !small => partitions(&mut o, r, r.lay == Lay::Maze),
        Lay::Vaults if !small && site.height > 3.2 => vaults(&mut o, &p, r),
        // A basin in the middle, with a way round it and steps out of it.
        Lay::Pit if site.dig && !small && flat => {
            let k = 2.4;
            let (w, d) = (site.width, site.depth);
            let n = if w.min(d) > 9.0 { 3 } else { 2 };
            // A round basin that gets deeper to its middle, or a square one with steps.
            if w.min(d) > 7.0 && o.rng.chance(0.55) {
                o.part(Shape::Cut, true, [k, w - k, k, d - k], (-1.5, 0.3), [0.0; 5], r.stuff[0]);
                o.part(Shape::Bowl, true, [k, w - k, k, d - k], (-1.5, 0.0), [0.0, w * 0.5 - k, 1.45, d * 0.5 - k, 0.0], r.stuff[0]);
            } else { for i in 0..n { let q = k + 0.6 * i as f64; o.part(Shape::Cut, true, [q, w - q, q, d - q], (-0.5 * (i + 1) as f64, 0.3), [0.0; 5], r.stuff[0]); } }
            if r.family == 0 || r.id == "water-works" { o.out.water.push([k, w - k, k, d - k, -0.15]) } else { o.out.spots.push(Spot { at: [w * 0.5, -0.5 * n as f64, d * 0.5], worth: 2, back: true }) }
            for i in 0..p.used.len() { let q = p.mid(i); let e = p.b[0].min(p.b[1]) * 0.5; if q[0] + e > k && q[0] - e < w - k && q[1] + e > k && q[1] - e < d - k { p.used[i] = true } }
        }
        _ => {}
    }
    roof(&mut o, &p, r, &a, &form);
    walls(&mut o, r);
    // A wide way through the middle, and columns beside it.
    let along = site.width >= site.depth;
    if r.lay == Lay::Axis {
        for i in 0..p.h.len() {
            let (k, n) = if along { (i / p.nx, p.nz) } else { (i % p.nx, p.nx) };
            if p.h[i] == 0.0 && (n > 2 && k == n / 2 || n == 2 && k == 0 && o.rng.chance(0.5)) { p.used[i] = true }
        }
        let c = Turn { c: [site.width * 0.5, site.depth * 0.5], d: if along { DIRS[0] } else { DIRS[1] } };
        let (hu, b, w) = if along { (site.width * 0.5, p.b[0], p.b[1]) } else { (site.depth * 0.5, p.b[1], p.b[0]) };
        if site.width.min(site.depth) > 8.0 { for v in [-w * 0.55, w * 0.55] {
            if matches!(r.family, 1 | 5 | 9 | 10) { let mut u = -hu + b; while u < hu - 1.0 { let g = if site.height > 7.0 { 0.35 } else { 0.22 }; o.loose = 0; o.form(Shape::Pillar, &c, (u - g, u + g), (0.0, site.height), (v - g, v + g), [0.0; 2], r.stuff[1]); u += b } }
            else if matches!(r.family, 4 | 7) { let mut u = -hu + 2.4; while u < hu - 2.4 { let q = c.span((u, u + 0.24), (v, v)); if !site.keep.iter().any(|k| q[0] < k[1] + 0.3 && q[1] > k[0] - 0.3 && q[2] < k[3] + 0.3 && q[3] > k[2] - 0.3) { let y = 0.92 + 0.06 * crate::math::sin(u * 3.7); let m = if r.family == 4 { Stuff::Blue } else { Stuff::White }; o.trim(&c, (u, u + 0.24), (0.0, y), (v - 0.04, v + 0.04), m); o.trim(&c, (u + 0.05, u + 0.19), (y, y + 0.07), (v - 0.04, v + 0.04), m) } u += 0.31 } }
        } }
    }
    if r.lay == Lay::Court { for i in 0..p.h.len() { let (x, z) = (i % p.nx, i / p.nx); if x > 0 && z > 0 && x + 1 < p.nx && z + 1 < p.nz && o.rng.chance(0.6) { p.used[i] = true } } }
    // What stands in the bays. In rows everything faces one way, and a lane stays open beside each row.
    let face = o.rng.below(4);
    let lone = if o.rng.chance(0.3) && !r.kit.is_empty() { Some(r.kit[o.rng.below(r.kit.len())]) } else { None };
    if !matches!(r.lay, Lay::Vaults | Lay::Maze) { for i in 0..p.h.len() {
        if p.used[i] || !o.rng.chance(a.full) { continue }
        let book = match guest { Some(g) if o.rng.chance(0.2) && !g.kit.is_empty() => g, _ => r };
        if book.kit.is_empty() { continue }
        let what = if let (Some(k), true) = (lone, book.id == r.id && r.lay == Lay::Rows) { k } else { book.kit[o.rng.below(book.kit.len())] };
        let d = if r.lay == Lay::Rows { DIRS[face] } else { DIRS[o.rng.below(4)] };
        let e = p.b[0].min(p.b[1]) * 0.5 - rule("route.width").bound * 0.5;
        o.loose = i + 1;
        o.y = p.h[i];
        if site.height - p.h[i] > 2.2 { piece(&mut o, what, &Turn { c: p.mid(i), d }, e, site.height - p.h[i], book) }
        if p.h[i] > 0.9 && o.rng.chance(0.3) { let q = p.mid(i); o.out.spots.push(Spot { at: [q[0] + e, p.h[i], q[1] + e], worth: 2, back: o.rng.chance(0.4) }) }
    } }
    o.loose = 0;
    o.y = 0.0;
    if a.wet > 0.05 && !(r.lay == Lay::Pit) { o.out.water.push([0.0, site.width, 0.0, site.depth, a.wet]) }
    // What the shape of the room leaves no place for goes: trim and furniture that would end up in a vault or a round wall.
    let gone = |q: &Part| {
        let c = [(q.b[0], q.b[4]), (q.b[1], q.b[4]), (q.b[0], q.b[5]), (q.b[1], q.b[5]), ((q.b[0] + q.b[1]) * 0.5, (q.b[4] + q.b[5]) * 0.5)];
        c.into_iter().filter(|c| { let (x, z) = (c.0.clamp(0.01, site.width - 0.01), c.1.clamp(0.01, site.depth - 0.01)); form.outside(x, z) || form.ceiling(x, z) < q.b[3] - 0.12 }).count() > if q.solid { 1 } else { 0 }
    };
    if form.cover != Cover::Flat || form.shaped() {
        let lost: Vec<usize> = o.out.parts.iter().filter(|q| q.loose > 0 && q.solid && gone(q)).map(|q| q.loose).collect();
        // A piece goes as a whole, or half a cupboard would hang on the wall.
        o.out.parts.retain(|q| if q.loose > 0 { !lost.contains(&q.loose) && (q.solid || !gone(q)) } else { q.solid || q.shape == Shape::Ladder || !gone(q) });
        o.out.lamps.retain(|l| !form.outside(l.at[0], l.at[2]) && l.at[1] < form.ceiling(l.at[0], l.at[2]) + 0.05);
        o.out.spots.retain(|l| !form.outside(l.at[0], l.at[2]));
        if o.out.lamps.is_empty() { let (x, z) = (site.width * 0.5, site.depth * 0.5); let top = form.ceiling(x, z); let at = [x, top * 0.7, z]; o.out.parts.extend(fitting(at, Some(top * 0.3), None, Some(at[1]), Stuff::Steel)); o.out.lamps.push(Lamp { at, half: [site.width.max(site.depth) * 0.8, 0.0], power: 0.5 + a.light, tint: r.tint, point: true, bare: false }) }
    }
    // Walk it. Loose pieces that close a way go out one bay after another; then nothing is left but what was planned.
    let mut out = o.out;
    out.form = Some(form.clone());
    let open = |parts: &[Part]| { let (d, b) = walk(site, parts, &p); (d.iter().filter(|x| !**x).count(), b.iter().filter(|x| !**x).count()) };
    let bare: Vec<Part> = out.parts.iter().filter(|q| q.loose == 0).copied().collect();
    let best = open(&bare);
    if open(&out.parts) > best {
        let mut bays: Vec<usize> = out.parts.iter().filter(|q| q.solid && q.loose > 0).map(|q| q.loose).collect();
        bays.sort();
        bays.dedup();
        for b in bays {
            let now = open(&out.parts);
            if now <= best { break }
            let less: Vec<Part> = out.parts.iter().filter(|q| q.loose != b).copied().collect();
            if open(&less) < now { out.parts = less }
        }
        if open(&out.parts) > best { out.parts = bare }
    }
    let (doors, bays) = open(&out.parts);
    out.checks.push(Found { rule: "inside.doors", value: doors as f64, ok: doors == 0 });
    out.checks.push(Found { rule: "inside.levels", value: bays as f64, ok: bays == 0 });
    out
}
