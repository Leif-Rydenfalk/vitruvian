//! Tall buildings designed by search. A design is one move from each family
//! in `moves`; free numbers set its proportions. Hundreds are drawn and
//! measured against daylight, structure, wind, floor area and how well their
//! moves go together, and the best is built. Joined towers share a design
//! and travel along paths that meet.

use crate::fuse;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::moves;
use crate::moves::*;

/// Limits set from outside. Anything not locked is up to the search.
#[derive(Clone, Copy)]
pub struct Wish {
    pub floors: usize,
    /// Side of a square with the wanted floor area.
    pub width: f64,
    pub homes: bool,
    pub lock: Lock,
    /// Longest reach from the middle, or a large number.
    pub reach: f64,
    /// Storeys of a wide base, and half its size.
    pub podium: (usize, f64, f64),
}

/// One tower of a group.
#[derive(Clone)]
pub struct Gene {
    pub design: Design,
    pub k: [f64; 12],
    seed: u64,
    pub floors: usize,
    /// Half size of the core.
    pub core: V2,
    pub width: f64,
    /// Where it stands in the group.
    pub home: V2,
    pub scale: f64,
    pub angles: Vec<f64>,
    unit: Vec<f64>,
    /// Sideways travel out and back, late, and even.
    pull: [V2; 3],
    /// Distance from the axis of a braid, phase and turns.
    orbit: [f64; 3],
    /// Storeys served by one run of the core before it moves over, or 0.
    pub zone: usize,
    pub podium: (usize, f64, f64),
    pub skin: Skin,
    capped: bool,
    /// Walls and a top of other traditions, or its own.
    pub wear: Option<fuse::Wear>,
    /// A shape after the rules of art, which takes the place of the outline.
    pub art: Option<crate::art::Field>,
}

pub struct Group {
    pub genes: Vec<Gene>,
    pub design: Design,
    pub podium: (usize, f64, f64),
}

/// What the wall between two floors is made of.
#[derive(Clone, Copy)]
pub struct Skin {
    /// The move, from the skin family.
    pub sort: usize,
    pub fin: f64,
    pub shade: f64,
    /// Solid share of the height, from the floor up.
    pub solid: f64,
    /// Chance that a panel is closed, at the foot and at the top.
    pub shut: (f64, f64),
    pub balcony: f64,
    pub wavy: (f64, f64),
    pub mat: Mat,
    pub fin_mat: Mat,
    pub panel: f64,
    pub belt: usize,
    pub line: bool,
    pub seed: u64,
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// The share by which a point lies outside the core and its corridor.
fn beyond(core: V2, q: V2) -> f64 {
    max(size_of(q.x) / (core.x + 2.2), size_of(q.y) / (core.y + 2.2))
}

impl Gene {
    fn has(&self, family: usize) -> usize {
        self.design.pick[family]
    }
    /// The middle of the floor, from where the tower stands.
    pub fn centre(&self, level: f64) -> V2 {
        let t = level / self.floors as f64;
        let r = self.scale;
        if let Some(f) = &self.art {
            let c = f.centre(t);
            return p2(c.x * r, c.y * r);
        }
        let c = travel(self.has(MOTION), t, level, &self.k);
        let [a, b, e] = self.pull;
        let s = sin(PI * t);
        let mut p = p2(c.x * r + a.x * s + b.x * t * t + e.x * t, c.y * r + a.y * s + b.y * t * t + e.y * t);
        let [far, phase, turns] = self.orbit;
        if far > 0.0 {
            let w = phase + turns * TAU * t;
            p = p2(p.x + far * (cos(w) - cos(phase)), p.y + far * (sin(w) - sin(phase)));
        }
        p
    }
    /// Where the core stands on a floor. It moves over at transfer floors.
    pub fn shift(&self, floor: usize) -> V2 {
        if self.zone == 0 {
            return p2(0.0, 0.0);
        }
        let z = floor / self.zone;
        self.centre(min((z as f64 + 0.5) * self.zone as f64, self.floors as f64))
    }
    fn radius(&self, i: usize, level: f64, whole: bool) -> f64 {
        let t = level / self.floors as f64;
        let a = self.angles[i];
        if let Some(f) = &self.art {
            return self.scale * f.r(a, t);
        }
        let base = if self.has(PLAN) == 17 { outline(17, a, t, &self.k) } else { self.unit[i] };
        let c = if whole { 1.0 } else { cut(self.has(CUT), a, t, level, self.floors as f64, &self.k, self.seed) };
        self.scale * base * rise(self.has(RISE), t, &self.k) * ridges(self.has(MOTION), a, t, &self.k) * c
    }
    /// The edge of the floor plate at a level, anticlockwise, from the core
    /// of the floor `f`. `whole` leaves out the cuts.
    pub fn plate(&self, level: f64, f: usize, whole: bool) -> Vec<V2> {
        let level = min(level, self.floors as f64 - 0.01);
        let (o, c) = (self.shift(f), self.centre(level));
        let turn = turned(self.has(MOTION), level / self.floors as f64, level, self.floors as f64, &self.k);
        let mut out = Vec::new();
        for i in 0..self.angles.len() {
            let a = self.angles[i] + turn;
            let r = self.radius(i, level, whole);
            let mut q = p2(c.x - o.x + r * cos(a), c.y - o.y + r * sin(a));
            if r < 0.01 {
                q = p2(cos(a), sin(a));
            }
            let k = beyond(self.core, q);
            if k < 1.0 {
                q = p2(q.x / k, q.y / k);
            }
            out.push(q);
        }
        out
    }
    /// Takes on a shape after the rules of art. The core moves over every
    /// `zone` floors, or never.
    pub fn dress_as(&mut self, art: crate::art::Field, zone: usize) {
        self.art = Some(art);
        self.zone = zone;
        let n = 88;
        self.angles = (0..n).map(|i| i as f64 / n as f64 * TAU).collect();
        self.unit = vec![1.0; n];
    }
    /// The skin at an angle and a level, moved outwards, from where the tower
    /// stands. It never comes closer to the core than a corridor.
    pub fn on(&self, a: f64, level: f64, out: f64) -> V2 {
        let level = limit(level, 0.0, self.floors as f64 - 0.01);
        let (o, c) = (self.shift(level as usize), self.centre(level));
        let r = if let Some(f) = &self.art { self.scale * f.r(a, level / self.floors as f64) } else { self.scale };
        let mut q = p2(c.x - o.x + r * cos(a), c.y - o.y + r * sin(a));
        let k = beyond(self.core, q);
        if k < 1.0 {
            q = p2(q.x / k, q.y / k);
        }
        p2(o.x + q.x + out * cos(a), o.y + q.y + out * sin(a))
    }
    /// The same edge from where the tower stands.
    pub fn edge(&self, level: f64, whole: bool) -> Vec<V2> {
        let f = min(max(level, 0.0), self.floors as f64 - 1.0) as usize;
        let o = self.shift(f);
        let mut p = self.plate(level, f, whole);
        for q in p.iter_mut() {
            *q = p2(q.x + o.x, q.y + o.y);
        }
        p
    }
    /// How far the tower reaches along a direction at a level.
    fn reach(&self, level: f64, way: V2) -> f64 {
        let mut far = 0.0;
        for q in self.edge(level, true).iter() {
            far = max(far, q.x * way.x + q.y * way.y);
        }
        far
    }
}

fn area(p: &Vec<V2>) -> f64 {
    let mut s = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s += a.x * b.y - b.x * a.y;
    }
    s / 2.0
}

fn dress(d: &Design, homes: bool, floors: usize, k: &[f64; 12], seed: u64) -> Skin {
    let sort = d.pick[SKIN];
    let (mat, metal) = (FRAMES[d.frame], METALS[d.metal]);
    let wavy = ((2.0 + (k[2] * 4.99).floor()), -8.0 + 16.0 * k[3]);
    let mut s = Skin {
        sort, fin: 0.0, shade: 0.0, solid: 0.08, shut: (0.0, 0.0), balcony: 0.0, wavy: (0.0, 0.0), mat, fin_mat: metal,
        panel: 1.35 + 0.45 * k[4], belt: if floors > 34 && k[4] < 0.6 { 14 + (k[3] * 12.0) as usize } else { 999 }, line: k[2] < 0.5, seed,
    };
    match sort {
        1 => s.fin = 0.35 + 0.3 * k[4],
        2 => {
            s.fin = 0.85;
            s.wavy = wavy;
        }
        3 => s.shade = 0.45 + 0.4 * k[4],
        4 => {
            s.shade = 1.2 + 0.6 * k[4];
            s.wavy = wavy;
        }
        5 | 7 => s.balcony = 1.5 + 0.7 * k[4],
        6 => {
            s.balcony = 2.4 + 1.2 * k[4];
            s.wavy = wavy;
        }
        13 => s.shut = (0.5, 0.5),
        14 => s.shut = (0.15 + 0.6 * k[3], 0.7 * k[4]),
        15 => {
            s.solid = 0.3;
            s.fin = 0.45;
            s.fin_mat = mat;
        }
        _ => {}
    }
    if homes && s.balcony == 0.0 && sort < 5 {
        s.solid = max(s.solid, 0.2);
    }
    s
}

/// One tower from a design, at the origin, with the floor area of a square.
fn grow(d: &Design, floors: usize, width: f64, core: V2, homes: bool, fine: usize, k: &[f64; 12], seed: u64) -> Gene {
    let mut angles: Vec<f64> = Vec::new();
    for i in 0..fine {
        angles.push(i as f64 / fine as f64 * TAU);
    }
    // The nearest regular angle gives way to each corner of the outline.
    for a in corners(d.pick[PLAN], k) {
        let a = a - (a / TAU).floor() * TAU;
        let i = (a / TAU * fine as f64 + 0.5) as usize % fine;
        angles[i] = if i == 0 && a > PI { a - TAU } else { a };
    }
    for i in 1..fine {
        let mut j = i;
        while j > 0 && angles[j - 1] > angles[j] {
            angles.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut unit = Vec::new();
    for a in angles.iter() {
        unit.push(outline(d.pick[PLAN], *a, 0.0, k));
    }
    let mut g = Gene {
        design: *d, k: *k, seed, floors, core: p2(-2.2, -2.2), width, home: p2(0.0, 0.0), scale: 1.0, angles, unit,
        pull: [p2(0.0, 0.0); 3], orbit: [0.0; 3], zone: 0, podium: (0, 0.0, 0.0), skin: dress(d, homes, floors, k, seed), capped: true, wear: None, art: None,
    };
    // Scale to the floor area asked for.
    let mut sum = 0.0;
    for q in 0..8 {
        sum += area(&g.plate(floors as f64 * (q as f64 + 0.5) / 8.0, 0, true));
    }
    g.scale = width * root(0.92 * 8.0 / max(sum, 0.01));
    g.core = core;
    g.zone = match d.pick[MOTION] {
        6 | 7 | 8 | 9 | 10 => 9,
        12 => 8 + (k[7] * 6.0) as usize,
        _ => 0,
    };
    g
}

/// Sets out the towers of a design so that they join.
fn gather(d: &Design, w: &Wish, sizes: &dyn Fn(f64, usize) -> (f64, V2), fine: usize, rng: &mut Rng) -> Group {
    let join = d.pick[JOIN];
    let n = [1, 2, 2, 2, 2, 2, 3, 3, 4, 2, 1, 2][join];
    let mut k = [0.0; 12];
    for q in k.iter_mut() {
        *q = rng.unit();
    }
    let seed = rng.next();
    let share = [1.0, 0.74, 0.64, 0.56][n - 1];
    let mut genes = Vec::new();
    for i in 0..n {
        let floors = if join == 8 { max(8.0, w.floors as f64 * [1.0, 0.76, 0.58, 0.4][i]) as usize } else { w.floors };
        let (width, core) = sizes(w.width * share, floors);
        genes.push(grow(d, floors, width, core, w.homes, fine, &k, seed));
    }
    let mut group = Group { genes, design: *d, podium: (0, 0.0, 0.0) };
    let low = d.pick[CUT] == 9 || d.pick[CUT] == 10;
    if n == 1 {
        if !low {
            group.genes[0].podium = w.podium;
        }
        return group;
    }
    // The widest reach of one tower along the line that joins them.
    let (mut e, mut top) = (0.0, 0.0);
    for q in 0..9 {
        let level = w.floors as f64 * q as f64 / 8.0;
        for way in [p2(1.0, 0.0), p2(-1.0, 0.0), p2(0.0, 1.0), p2(0.0, -1.0)] {
            let r = group.genes[0].reach(level, way);
            if way.y == 0.0 || n > 2 {
                e = max(e, r);
            }
            if q == 8 {
                top = max(top, r);
            }
        }
    }
    let mut wide = 0.0;
    for i in 0..n {
        let g = &mut group.genes[i];
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let ring = i as f64 / n as f64 * TAU;
        match join {
            1 | 2 | 11 => g.home = p2(s * (e + 4.0 + 5.0 * k[11]), 0.0),
            3 => {
                g.home = p2(s * e * 1.4, 0.0);
                // Far enough that the middles meet.
                let half = w.floors as f64 / 2.0;
                let near = max(g.reach(half, p2(1.0, 0.0)), g.reach(half, p2(-1.0, 0.0)));
                g.pull[0] = p2(-s * (e * 1.4 - near * 0.97), 0.0);
            }
            4 => {
                g.home = p2(s * e * 1.75, 0.0);
                g.pull[1] = p2(-s * e * 0.35, 0.0);
                g.capped = false;
            }
            5 | 6 => {
                let far = e * if n == 2 { 0.98 } else { 1.14 };
                g.home = p2(far * cos(ring), far * sin(ring));
                g.orbit = [far, ring, (0.42 + 0.35 * k[11]) * if k[6] < 0.5 { -1.0 } else { 1.0 }];
            }
            7 => {
                g.home = p2((i as f64 - 1.0) * e * 2.5, 0.0);
                g.pull[1] = p2(0.0, (i as f64 - 1.0) * e * 0.25);
                g.capped = false;
            }
            8 => g.home = p2([-1.0, 1.0, 1.0, -1.0][i] * e * 1.02, [1.0, 1.0, -1.0, -1.0][i] * e * 1.02),
            _ => {
                g.home = p2(s * e * 0.9, 0.0);
                g.pull[1] = p2(s * e * 0.95, 0.0);
            }
        }
        if [3, 4, 5, 6, 7, 9].contains(&join) {
            g.zone = 8;
        }
        wide = max(wide, size_of(g.home.x) + e);
    }
    let _ = top;
    if w.podium.0 > 0 && !low {
        group.podium = (3, min(w.reach + 3.0, wide + 9.0), min(w.reach + 3.0, if join == 8 || join == 6 { wide + 9.0 } else { e + 11.0 }));
    }
    group
}

/// How well a group does: high is good.
fn judge(group: &Group, w: &Wish) -> f64 {
    let g = &group.genes[0];
    let mut score = harmony(&group.design);
    let high = g.floors as f64 * if w.homes { 3.5 } else { 4.0 };
    let n = 12;
    let mut sum = 0.0;
    let mut last: Vec<V2> = Vec::new();
    let mut wide = 1.0e9;
    for q in 0..n + 1 {
        let level = g.floors as f64 * q as f64 / n as f64 * 0.999;
        let p = g.edge(level, true);
        let o = g.shift(level as usize);
        let mut worst = 0.0;
        for (i, v) in p.iter().enumerate() {
            let l = p2(v.x - o.x, v.y - o.y);
            let r = root(l.x * l.x + l.y * l.y);
            // Desks and rooms sit within reach of daylight.
            let deep = r * (1.0 - 1.0 / max(1.0, beyond(g.core, l)));
            let far = if w.homes { 12.0 } else { 18.0 };
            let each = 56.0 / p.len() as f64;
            score -= (max(0.0, deep - far) * 0.015 + max(0.0, 3.2 - deep) * 0.05) * each;
            if !last.is_empty() {
                worst = max(worst, dist2(*v, last[i]));
            }
            if q < 2 {
                wide = min(wide, 2.0 * r);
            }
        }
        // Floors that shift too fast hang their columns in the air.
        let step = worst / max(1.0, g.floors as f64 / n as f64);
        score -= max(0.0, step - 1.0) * 1.2;
        sum += area(&p);
        last = p;
    }
    let want = g.width * g.width * 0.92;
    score -= size_of(sum / (n + 1) as f64 / want - 1.0) * 10.0;
    for g in group.genes.iter() {
        for q in 0..5 {
            for v in g.edge(g.floors as f64 * q as f64 / 4.0, true).iter() {
                let (x, y) = (v.x + g.home.x, v.y + g.home.y);
                score -= max(0.0, max(size_of(x), size_of(y)) - w.reach) * 0.4;
            }
        }
    }
    // Two towers cost more than one, so they have to earn it.
    if group.genes.len() > 1 && w.lock.pick[JOIN].is_none() {
        score -= 2.0;
    }
    // Slender towers need a shape that confuses the wind, or a partner.
    let slim = high / wide;
    let k = if group.genes.len() > 1 { 13.0 } else { 9.5 };
    score -= max(0.0, slim - k) * 0.8;
    if slim > 6.0 && g.has(RISE) == 0 && g.has(MOTION) == 0 && group.genes.len() == 1 {
        score -= 2.0;
    }
    score
}

/// Designs a tower or a group of them. `sizes` gives the width and the core
/// that a width and a number of floors need.
pub fn design(w: &Wish, sizes: &dyn Fn(f64, usize) -> (f64, V2), fine: usize, tries: usize, rng: &mut Rng) -> Group {
    // The cores are the same for every design with as many towers.
    let mut best: Option<(f64, Group)> = None;
    for _ in 0..tries {
        let d = moves::draw(&w.lock, w.homes, rng);
        if harmony(&d) < 1.0 && best.is_some() && w.lock.pick.iter().any(|p| p.is_none()) {
            continue;
        }
        let g = gather(&d, w, sizes, fine, rng);
        let s = judge(&g, w) + 3.5 * rng.unit();
        let better = match &best {
            None => true,
            Some(b) => s > b.0,
        };
        if better {
            best = Some((s, g));
        }
    }
    best.unwrap().1
}

/// The number of a design and its moves, for the list of facts.
pub fn describe(m: &mut Model, d: &Design) {
    m.fact("Design number", format!("{} of {}", number(d), count()));
    let mut names = String::new();
    for f in 0..7 {
        if f > 0 {
            names.push_str(", ");
        }
        names.push_str(MOVES[first(f) + d.pick[f]].name);
    }
    m.fact("Moves", names);
    m.fact("Materials", format!("{} and {}", mat_name(FRAMES[d.frame]), mat_name(METALS[d.metal])));
}

fn dice(a: usize, b: usize, seed: u64) -> f64 {
    let mut r = Rng::new(seed ^ (a as u64 * 7919 + b as u64 * 104729 + 17));
    r.unit()
}

/// Bars over the whole height, across cuts and balconies alike: braces, a
/// diagonal grid, honeycomb, irregular cells or ribs.
pub fn net(m: &mut Model, g: &Gene, z: f64, h: f64, from: usize) {
    let sort = g.skin.sort;
    if sort < 8 || sort > 12 {
        return;
    }
    m.el(Kind::Beam, "outer frame");
    let mut plates = Vec::new();
    for f in 0..g.floors + 1 {
        plates.push(g.edge(f as f64, true));
    }
    let n = g.angles.len();
    let far = g.scale;
    let around = TAU * far;
    let end = g.floors as f64;
    let start = from as f64;
    let at = |u: f64, level: f64| -> V3 {
        let level = limit(level, start, end);
        let f = min(level.floor(), end - 1.0) as usize;
        let t = level - f as f64;
        let u = (u - u.floor()) * n as f64;
        let i = u.floor() as usize % n;
        let j = (i + 1) % n;
        let s = u - u.floor();
        // Between floors that jump, stay with the lower one.
        let mix = |p: &Vec<V2>| p2(lerp(p[i].x, p[j].x, s), lerp(p[i].y, p[j].y, s));
        let (a, b) = (mix(&plates[f]), mix(&plates[f + 1]));
        let b = if dist2(a, b) > 1.6 { a } else { b };
        let q = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
        let c = g.centre(level);
        let l = max(dist2(q, c), 1e-9);
        p3(q.x + (q.x - c.x) / l * 0.35, q.y + (q.y - c.y) / l * 0.35, z + level * h)
    };
    let mat = g.skin.mat;
    match sort {
        8 | 9 => {
            let (cell, thick) = if sort == 8 { (26.0, 0.85) } else { (8.5, 0.42) };
            let bays = max(6.0, (around / cell).floor()) as usize;
            let k = max(2.0, (around / bays as f64 / h * 0.95).floor());
            let rows = ((end - start) / k).floor() as usize;
            for r in 0..rows {
                for b in 0..bays {
                    let o = 0.5 * (r % 2) as f64;
                    let (l0, l1) = (start + r as f64 * k, start + (r + 1) as f64 * k);
                    for s in [-1.0, 1.0] {
                        // In steps, so that a bar follows a curved front.
                        let parts = if m.lod == 0 { if sort == 8 { 6 } else { 2 } } else { if sort == 8 { 2 } else { 1 } };
                        for q in 0..parts {
                            let (t0, t1) = (q as f64 / parts as f64, (q + 1) as f64 / parts as f64);
                            let p = at((b as f64 + o + s * 0.5 * t0) / bays as f64, lerp(l0, l1, t0));
                            let e = at((b as f64 + o + s * 0.5 * t1) / bays as f64, lerp(l0, l1, t1));
                            m.bar(mat, p, e, thick, thick);
                        }
                    }
                }
            }
        }
        10 | 11 => {
            let half = max(7.0, (around / 11.0).floor()) as usize;
            let bays = half * 2;
            let tall = around / bays as f64 * 1.75 / h;
            let rows = ((end - start) / tall).floor() as usize;
            let loose = if sort == 11 { 1.0 } else { 0.0 };
            let point = |c: usize, r: usize| -> V3 {
                let c = c % bays;
                let up = if (c + r) % 2 == 0 { 0.17 } else { -0.17 };
                let (jx, jy) = (dice(c, r, g.seed) - 0.5, dice(c + 500, r, g.seed) - 0.5);
                at((c as f64 + jx * 0.95 * loose) / bays as f64, start + (r as f64 + 0.17 + up + jy * 0.62 * loose) * tall)
            };
            for r in 0..rows + 1 {
                for c in 0..bays {
                    let p = point(c, r);
                    m.bar(mat, p, point(c + 1, r), 0.4, 0.4);
                    if (c + r) % 2 == 0 && r < rows {
                        m.bar(mat, p, point(c, r + 1), 0.4, 0.4);
                    }
                }
            }
        }
        _ => {
            let lines = max(9.0, (around / 5.2).floor()) as usize;
            let hand = if g.k[6] < 0.5 { -1.0 } else { 1.0 };
            let step = if m.lod == 0 { 2.0 } else { 6.0 };
            for q in 0..lines {
                let mut level = start;
                while level < end - 0.5 {
                    let next = min(level + step, end);
                    let u = |l: f64| (q as f64 / lines as f64) + hand * (0.3 + 0.4 * g.k[3]) * l / end;
                    m.bar(mat, at(u(level), level), at(u(next), next), 0.35, 0.7);
                    level = next;
                }
            }
        }
    }
}

/// Columns down to the ground where the foot of a tower is cut away.
pub fn stilts(m: &mut Model, g: &Gene, z: f64, h: f64) {
    let c = g.has(CUT);
    if c != 9 && c != 10 {
        return;
    }
    let n = g.angles.len();
    let every = if m.lod == 0 { 4 } else { 3 };
    for i in 0..n {
        if i % every != 0 {
            continue;
        }
        let mut f = 0;
        while f < 14 && f + 1 < g.floors && g.radius(i, f as f64, false) < g.radius(i, f as f64, true) * 0.9 {
            f += 1;
        }
        if f > 0 {
            let p = g.edge(f as f64, false)[i];
            let j = (i + every) % n;
            let q = g.edge(f as f64, false)[j];
            let foot = p2(lerp(p.x, q.x, 0.5) * 0.93, lerp(p.y, q.y, 0.5) * 0.93);
            // Raked pairs that meet at the ground.
            for t in [p, q] {
                m.el(Kind::Column, "column");
                m.bar(Mat::Concrete, p3(foot.x, foot.y, z - 0.5), p3(t.x * 0.95, t.y * 0.95, z + f as f64 * h), 0.8, 0.8);
            }
        }
    }
}

/// A glazed tube along a path. `side` is the level direction across it at
/// each station, and `span` its half width and half height there.
fn tube(m: &mut Model, path: &Vec<V3>, side: &Vec<V3>, span: &dyn Fn(f64) -> V2, frame: Mat, solid: bool, closed: bool) {
    let n = path.len();
    let seg = 16;
    let mut rows: Vec<Vec<V3>> = Vec::new();
    for i in 0..n {
        let (a, b) = if closed { (path[(i + n - 1) % n], path[(i + 1) % n]) } else { (path[if i == 0 { 0 } else { i - 1 }], path[if i + 1 < n { i + 1 } else { i }]) };
        let along_ = unit(sub(b, a));
        let up = unit(cross(side[i], along_));
        let r = span(i as f64 / (n - 1) as f64);
        let mut row = Vec::new();
        for q in 0..seg {
            let t = q as f64 / seg as f64 * TAU;
            let (c, s) = (cos(t), sin(t));
            // A soft rectangle.
            let k = 1.0 / root(root(c * c * c * c + s * s * s * s));
            row.push(add(path[i], add(mul(side[i], r.x * c * k), mul(up, r.y * s * k))));
        }
        rows.push(row);
    }
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        let j = (i + 1) % n;
        for q in 0..seg {
            let p = (q + 1) % seg;
            let under = q > 8 && q < 15;
            let mat = if solid || under { frame } else { Mat::Glazing };
            m.quad(mat, rows[i][q], rows[i][p], rows[j][p], rows[j][q]);
            m.quad(mat, rows[i][q], rows[j][q], rows[j][p], rows[i][p]);
            if !solid && (q % 4 == 2 || m.lod == 0 && q % 2 == 0) {
                m.bar(frame, rows[i][q], rows[j][q], 0.16, 0.16);
            }
        }
    }
    if !solid {
        for row in rows.iter() {
            for q in 0..seg {
                m.bar(frame, row[q], row[(q + 1) % seg], 0.22, 0.3);
            }
        }
        // A floor to walk on, where the path is not too steep.
        for i in 0..last {
            let j = (i + 1) % n;
            let (a, b) = (rows[i][0], rows[i][8]);
            let (c, d) = (rows[j][8], rows[j][0]);
            let rise = size_of(path[j].z - path[i].z) / max(dist2(p2(path[i].x, path[i].y), p2(path[j].x, path[j].y)), 0.01);
            if rise < 0.6 {
                m.quad(Mat::FloorWood, a, d, c, b);
                m.quad(Mat::FloorWood, a, b, c, d);
            }
        }
    }
}

/// A bridge between two towers at a level, `bow` metres above straight.
fn span(m: &mut Model, a: &Gene, b: &Gene, la: f64, lb: f64, z: f64, h: f64, half: V2, bow: f64, out: f64) {
    let (ca, cb) = (a.centre(la), b.centre(lb));
    let (pa, pb) = (p2(a.home.x + ca.x, a.home.y + ca.y), p2(b.home.x + cb.x, b.home.y + cb.y));
    let l = max(dist2(pa, pb), 0.01);
    let way = p2((pb.x - pa.x) / l, (pb.y - pa.y) / l);
    let ra = a.reach(la, way) - (ca.x * way.x + ca.y * way.y) - 2.0;
    let rb = b.reach(lb, p2(-way.x, -way.y)) + (cb.x * way.x + cb.y * way.y) - 2.0;
    let (sa, sb) = (min(ra, l * 0.45), max(l - rb, l * 0.55));
    let n = max(4.0, ((sb - sa) / if m.lod == 0 { 2.2 } else { 5.0 }).floor()) as usize;
    let side = p3(-way.y, way.x, 0.0);
    let (mut path, mut sides) = (Vec::new(), Vec::new());
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let s = lerp(sa, sb, t);
        let e = out * sin(PI * t);
        path.push(p3(pa.x + way.x * s + side.x * e, pa.y + way.y * s + side.y * e, z + lerp(la, lb, t) * h + half.y + bow * sin(PI * t)));
        sides.push(side);
    }
    tube(m, &path, &sides, &|_| half, a.skin.fin_mat, false, false);
}

/// What joins the towers of a group. Returns the height reached.
pub fn join(m: &mut Model, group: &Group, z: f64, h: f64, rng: &mut Rng) -> f64 {
    let g = &group.genes;
    let sort = group.design.pick[JOIN];
    let floors = g[0].floors as f64;
    let top = z + floors * h;
    let steel = g[0].skin.fin_mat;
    m.storey = 0;
    m.el(Kind::Bridge, "sky bridge");
    let mut count = 0;
    match sort {
        1 => {
            let l = (floors * rng.range(0.45, 0.7)).floor();
            span(m, &g[0], &g[1], l, l, z, h, p2(4.2, h * 0.95), 0.0, 0.0);
            count = 1;
        }
        2 => {
            count = 4 + rng.below(3);
            for i in 0..count {
                let l = (floors * (0.16 + 0.78 * i as f64 / count as f64)).floor();
                span(m, &g[0], &g[1], l, l, z, h, p2(2.6, h * 0.48), if i % 2 == 0 { 1.2 } else { -1.2 }, 0.0);
            }
        }
        3 => {
            for l in [0.42, 0.5, 0.58] {
                let l = (floors * l).floor();
                span(m, &g[0], &g[1], l, l, z, h, p2(5.0, h * 0.95), 0.0, 0.0);
            }
            count = 3;
        }
        4 => {
            // The tops run over into each other.
            let e = floors - 0.01;
            let (ca, cb) = (g[0].centre(e), g[1].centre(e));
            let (xa, xb) = (g[0].home.x + ca.x, g[1].home.x + cb.x);
            let mid = (xa + xb) / 2.0;
            let far = (xb - xa) / 2.0;
            let hold = g[0].reach(e, p2(1.0, 0.0)) - ca.x;
            let (deep, tall) = (g[0].reach(e, p2(0.0, 1.0)) - ca.y, hold);
            let up = max(far * 1.05, tall + 6.0);
            let n = if m.lod == 0 { 48 } else { 20 };
            let (mut path, mut sides) = (Vec::new(), Vec::new());
            for i in 0..n + 1 {
                let t = PI * i as f64 / n as f64;
                path.push(p3(mid - far * cos(t), ca.y, top + up * sin(t) - 0.1));
                sides.push(p3(0.0, 1.0, 0.0));
            }
            tube(m, &path, &sides, &|t| {
                let k = 1.0 - 0.45 * sin(PI * t);
                p2(deep * (0.55 + 0.45 * k), tall * k)
            }, g[0].skin.mat, false, false);
            m.fact("Joined at the top", "a hall in the arch".to_string());
            return top + up + tall;
        }
        5 | 6 => {
            for i in 0..4 {
                let l = (floors * (0.2 + 0.2 * i as f64)).floor();
                for q in 0..if g.len() == 2 { 1 } else { 3 } {
                    span(m, &g[q], &g[(q + 1) % g.len()], l, l, z, h, p2(3.2, h * 0.48), 0.0, 0.0);
                    count += 1;
                }
            }
        }
        7 => {
            // A garden the length of all three, longer than they need.
            let c = g[0].centre(floors);
            let e = g[0].reach(floors, p2(0.0, 1.0)) - c.y;
            let far = g[2].home.x + e * 1.2;
            let n = 40;
            let half = |t: f64| max(0.4, (e * 1.08 + 3.0) * root(max(0.0, 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0) * (2.0 * t - 1.0) * (2.0 * t - 1.0))));
            let line = |t: f64| lerp(-far, far + e * 1.1, t);
            let bend = |x: f64| x / g[2].home.x * (g[2].centre(floors).y);
            m.el(Kind::Slab, "sky deck");
            let mut rows = Vec::new();
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let (x, w) = (line(t), half(t));
                let mut row = Vec::new();
                for q in 0..11 {
                    let u = q as f64 / 10.0 * PI;
                    row.push(p3(x, bend(x) - w * cos(u), top + 6.5 - (5.0 * root(w / (e + 4.0))) * sin(u)));
                }
                rows.push(row);
            }
            for i in 0..n {
                for q in 0..10 {
                    m.quad(Mat::Whitewash, rows[i][q], rows[i][q + 1], rows[i + 1][q + 1], rows[i + 1][q]);
                    m.quad(Mat::Whitewash, rows[i][q], rows[i + 1][q], rows[i + 1][q + 1], rows[i][q + 1]);
                }
                let (a, b, c, d) = (rows[i][0], rows[i + 1][0], rows[i + 1][10], rows[i][10]);
                m.quad(Mat::Paving, a, b, c, d);
                for (p, q) in [(a, b), (d, c)] {
                    let hi = p3(0.0, 0.0, 1.2);
                    m.quad(Mat::Glass, p, q, add(q, hi), add(p, hi));
                    m.bar(steel, add(p, hi), add(q, hi), 0.08, 0.08);
                }
            }
            // A long pool on one side, and a grove on the other.
            for i in 8..n - 6 {
                let (x0, x1) = (line(i as f64 / n as f64), line((i + 1) as f64 / n as f64));
                let (w0, w1) = (half(i as f64 / n as f64), half((i + 1) as f64 / n as f64));
                m.quad(Mat::Water, p3(x0, bend(x0) - w0 * 0.86, top + 6.56), p3(x1, bend(x1) - w1 * 0.86, top + 6.56), p3(x1, bend(x1) - w1 * 0.45, top + 6.56), p3(x0, bend(x0) - w0 * 0.45, top + 6.56));
            }
            let was = m.leaves;
            m.leaves = if m.lod == 0 { 500 } else { 50 };
            for _ in 0..34 {
                let t = rng.range(0.08, 0.92);
                let x = line(t);
                m.tree(x, bend(x) + half(t) * rng.range(-0.1, 0.8), top + 6.5, rng.range(4.0, 7.0), if rng.chance(0.4) { 2 } else { 0 }, rng);
            }
            m.leaves = was;
            m.fact("Joined at the top", "a garden deck on three towers".to_string());
            return top + 14.0;
        }
        8 => {
            for q in 0..3 {
                let l = (g[q + 1].floors as f64 * 0.7).floor();
                span(m, &g[q], &g[q + 1], l, l, z, h, p2(3.4, h * 0.48), 0.0, 0.0);
            }
            count = 3;
        }
        9 => {
            for l in [0.55, 0.8] {
                let l = (floors * l).floor();
                span(m, &g[0], &g[1], l, l, z, h, p2(3.4, h * 0.95), 0.0, 0.0);
            }
            count = 2;
        }
        10 => {
            // A ring that the tower passes through, tilted a little.
            let level = floors * rng.range(0.42, 0.66);
            let c = g[0].centre(level);
            let mut far = 0.0;
            for d in [-3.0, 0.0, 3.0] {
                for q in g[0].edge(level + d, true).iter() {
                    far = max(far, dist2(*q, g[0].centre(level + d)));
                }
            }
            let (r, tilt) = (far + 9.0, rng.range(0.05, 0.22));
            let n = if m.lod == 0 { 72 } else { 30 };
            let (mut path, mut sides) = (Vec::new(), Vec::new());
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                path.push(p3(c.x + r * cos(a), c.y + r * sin(a), z + level * h + tilt * r * cos(a)));
                sides.push(unit(p3(cos(a), sin(a), tilt * cos(a))));
            }
            tube(m, &path, &sides, &|_| p2(5.0, 3.4), g[0].skin.mat, false, true);
            for i in 0..12 {
                let q = path[i * n / 12];
                let a = i as f64 / 12.0 * TAU;
                let near = p3(c.x + (r - 11.0) * cos(a), c.y + (r - 11.0) * sin(a), q.z);
                for e in [-6.0, 6.0] {
                    m.bar(steel, add(q, mul(sides[i * n / 12], -4.6)), add(near, p3(0.0, 0.0, e)), 0.45, 0.45);
                }
            }
            m.fact("Joined to", "a ring of gardens around the tower".to_string());
        }
        11 => {
            count = 4 + rng.below(3);
            for i in 0..count {
                let a = floors * rng.range(0.1, 0.9);
                let b = limit(a + floors * rng.range(-0.22, 0.22), 3.0, floors - 3.0);
                let half = rng.range(1.9, 3.0);
                span(m, &g[0], &g[1], a, b, z, h, p2(half, half), rng.range(-4.0, 6.0), if i % 2 == 0 { rng.range(3.0, 9.0) } else { -rng.range(3.0, 9.0) });
            }
        }
        _ => {}
    }
    if count > 0 {
        m.fact("Sky bridges", format!("{}", count));
    }
    top
}

/// The top of a tower. Returns the height reached.
pub fn crown(m: &mut Model, g: &Gene, z: f64, rng: &mut Rng) -> f64 {
    let end = g.floors as f64 - 0.01;
    let p = g.edge(end, false);
    let n = p.len();
    let c = g.centre(end);
    let o = g.shift(g.floors - 1);
    let sort = if g.capped { g.has(CROWN) } else { 99 };
    let s = &g.skin;
    m.el(Kind::Roof, "roof");
    m.prism(Mat::Concrete, &p, z - 0.05, z + 0.3);
    if sort == 99 {
        return z;
    }
    let mut far = 1.0;
    for q in p.iter() {
        far = max(far, dist2(*q, c));
    }
    let tall = 5.0 + 0.1 * (z - 0.3) + 0.12 * far;
    let turn = g.k[2] * TAU;
    // The height of the screen around the roof, and how far it leans out.
    let up = |i: usize| -> f64 {
        let a = g.angles[i];
        match sort {
            1 => tall * (0.55 + 0.45 * cos(a - turn)),
            2 => tall,
            6 => {
                let k = cos(a - turn);
                1.4 + tall * 1.5 * k * k * k * k
            }
            7 => 1.4 + tall * size_of(sin(a * 2.5)),
            10 => {
                let u = (a - turn) / TAU;
                1.4 + tall * 1.25 * (u - u.floor())
            }
            5 | 11 | 4 => 0.6,
            0 | 9 => 1.3,
            _ => 3.2,
        }
    };
    let lean = if sort == 7 { 0.22 } else if sort == 6 { -0.12 } else { 0.0 };
    m.el(Kind::CurtainWall, "crown");
    let tip = |i: usize, k: f64| -> V3 {
        let e = 1.0 + lean * k * up(i) / tall;
        p3(c.x + (p[i].x - c.x) * e, c.y + (p[i].y - c.y) * e, z + up(i) * k)
    };
    let fold = sort == 10;
    for i in 0..n {
        let j = (i + 1) % n;
        let steep = fold && size_of(up(i) - up(j)) > tall * 0.6;
        let parts = if sort == 7 { 4 } else { 1 };
        for q in 0..parts {
            let (k0, k1) = (q as f64 / parts as f64, (q + 1) as f64 / parts as f64);
            let (a, b, d, e) = (tip(i, k0), tip(j, k0), tip(j, k1), tip(i, k1));
            if steep {
                continue;
            }
            m.quad(Mat::Glazing, a, b, d, e);
            m.bar(s.fin_mat, a, e, 0.16, 0.24);
        }
        m.bar(if s.line || sort == 2 { Mat::Lamp } else { s.fin_mat }, tip(i, 1.0), tip(j, 1.0), 0.2, 0.24);
        let mut y = 1.8;
        while y < min(up(i), up(j)) && m.lod == 0 {
            m.bar(s.fin_mat, tip(i, y / up(i)), tip(j, y / up(j)), 0.06, 0.1);
            y += 1.8;
        }
    }
    let mut top = z;
    for i in 0..n {
        top = max(top, z + up(i));
    }
    // A plate shrunk towards the middle.
    let ring = |k: f64| -> Vec<V2> {
        let mut out = Vec::new();
        for q in p.iter() {
            out.push(p2(lerp(c.x, q.x, k), lerp(c.y, q.y, k)));
        }
        out
    };
    match sort {
        0 => {
            m.cap(Mat::Grass, &ring(0.95), z + 0.45, true);
            let was = m.leaves;
            m.leaves = if m.lod == 0 { 600 } else { 60 };
            for i in 0..n {
                if rng.chance(if m.lod == 0 { 0.5 } else { 0.3 }) {
                    let k = rng.range(0.6, 0.86);
                    m.tree(lerp(c.x, p[i].x, k), lerp(c.y, p[i].y, k), z + 0.4, rng.range(3.5, 6.0), 0, rng);
                }
            }
            m.leaves = was;
        }
        4 => {
            m.el(Kind::CurtainWall, "stepped tip");
            let mut y = z;
            for q in 0..4 {
                let (a, high) = (ring(0.78 - 0.19 * q as f64), tall * (0.5 - 0.06 * q as f64));
                m.prism(Mat::Glazing, &a, y, y + high);
                for i in 0..n {
                    m.bar(s.fin_mat, p3(a[i].x, a[i].y, y), p3(a[i].x, a[i].y, y + high), 0.18, 0.18);
                }
                m.prism(s.mat, &ring(0.8 - 0.19 * q as f64), y + high, y + high + 0.5);
                y += high + 0.5;
            }
            top = y;
        }
        5 | 11 => {
            m.el(Kind::Roof, if sort == 5 { "dome" } else { "pointed roof" });
            let rows = if sort == 5 { 8 } else { 5 };
            let high = if sort == 5 { far * 0.75 } else { far * 0.9 + tall * 0.8 };
            let mut net: Vec<Vec<V3>> = Vec::new();
            for r in 0..rows + 1 {
                let t = r as f64 / rows as f64;
                let (k, y) = if sort == 5 { (cos(t * PI / 2.0), sin(t * PI / 2.0)) } else { (1.0 - t, t) };
                let mut row = Vec::new();
                for q in ring(max(k, 0.004)).iter() {
                    row.push(p3(q.x, q.y, z + 0.6 + high * y));
                }
                net.push(row);
            }
            for r in 0..rows {
                for i in 0..n {
                    let j = (i + 1) % n;
                    m.quad(if sort == 11 && i % 2 == 0 { s.mat } else { Mat::Glazing }, net[r][i], net[r][j], net[r + 1][j], net[r + 1][i]);
                    if i % 2 == 0 {
                        m.bar(s.fin_mat, net[r][i], net[r + 1][i], 0.2, 0.2);
                    }
                    if m.lod == 0 {
                        m.bar(s.fin_mat, net[r][i], net[r][j], 0.14, 0.14);
                    }
                }
            }
            top = z + 0.6 + high;
        }
        8 => {
            m.el(Kind::Ornament, "halo");
            let y = z + tall * 1.1;
            let (mut path, mut sides) = (Vec::new(), Vec::new());
            for i in 0..48 {
                let a = i as f64 / 48.0 * TAU;
                path.push(p3(c.x + far * 1.12 * cos(a), c.y + far * 1.12 * sin(a), y + 0.18 * far * cos(a - turn)));
                sides.push(p3(cos(a), sin(a), 0.0));
            }
            tube(m, &path, &sides, &|_| p2(1.5, 0.9), s.mat, true, true);
            for i in 0..12 {
                let q = path[i * 4];
                m.bar(s.fin_mat, p3(lerp(c.x, q.x, 0.62), lerp(c.y, q.y, 0.62), z), q, 0.3, 0.3);
            }
            top = y + 0.2 * far + 1.0;
        }
        9 => {
            m.el(Kind::Ornament, "pergola");
            let y = z + 5.0;
            let a = ring(0.96);
            for i in 0..n {
                let j = (i + 1) % n;
                if i % 2 == 0 {
                    m.bar(s.mat, p3(a[i].x, a[i].y, z), p3(a[i].x, a[i].y, y), 0.35, 0.35);
                    m.bar(s.mat, p3(a[i].x, a[i].y, y), p3(lerp(c.x, a[i].x, 0.35), lerp(c.y, a[i].y, 0.35), y), 0.25, 0.4);
                }
                m.bar(s.mat, p3(a[i].x, a[i].y, y), p3(a[j].x, a[j].y, y), 0.4, 0.5);
            }
            top = y + 0.3;
        }
        _ => {}
    }
    if ![0, 4, 5, 11].contains(&sort) {
        m.el(Kind::Roof, "plant room");
        let low = 4.2;
        m.cube(Mat::Steel, o.x - g.core.x * 0.8, o.y - g.core.y * 0.8, z + 0.3, o.x + g.core.x * 0.8, o.y + g.core.y * 0.8, z + low);
        if sort == 3 {
            m.el(Kind::Ornament, "mast");
            let (b, l) = (z + low, 8.0 + 0.16 * (z - 0.3));
            m.lathe(Mat::Steel, o.x, o.y, &[(0.9, b), (0.55, b + l * 0.4), (0.25, b + l * 0.7), (0.0, b + l)], 10, 0.0, TAU, 2);
            m.drum(Mat::RedLight, o.x, o.y, 0.3, b + l * 0.7, b + l * 0.7 + 0.5, 8);
            top = b + l;
        }
    }
    top
}

/// The way out of the plate at each point of its edge.
pub fn outward(p: &Vec<V2>) -> Vec<V2> {
    let n = p.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (p[(i + n - 1) % n], p[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = max(root(dx * dx + dy * dy), 1e-9);
        out.push(p2(dy / l, -dx / l));
    }
    out
}

/// The wall of one storey, from the plate at its foot to that at its head.
pub fn skin(m: &mut Model, g: &Gene, lo: &Vec<V2>, hi: &Vec<V2>, z: f64, h: f64, f: usize) {
    let s = &g.skin;
    let n = lo.len();
    let t = f as f64 / g.floors as f64;
    let full = m.lod == 0;
    let tint = m.tint;
    let belt = f % s.belt == s.belt - 1;
    m.el(Kind::CurtainWall, if belt { "plant floor" } else { "curtain wall" });
    let (na, nb) = (outward(lo), outward(hi));
    let sp = if belt { 1.0 } else { s.solid };
    for i in 0..n {
        let j = (i + 1) % n;
        let l = dist2(lo[i], lo[j]);
        if l < 0.02 {
            continue;
        }
        let k = if full { max(1.0, (l / s.panel + 0.5).floor()) as usize } else { 1 };
        let at = |t: f64, u: f64, out: f64| -> V3 {
            let (a, b) = (p2(lerp(lo[i].x, lo[j].x, t), lerp(lo[i].y, lo[j].y, t)), p2(lerp(hi[i].x, hi[j].x, t), lerp(hi[i].y, hi[j].y, t)));
            let (p, q) = (p2(lerp(na[i].x, na[j].x, t), lerp(na[i].y, na[j].y, t)), p2(lerp(nb[i].x, nb[j].x, t), lerp(nb[i].y, nb[j].y, t)));
            p3(lerp(a.x + p.x * out, b.x + q.x * out, u), lerp(a.y + p.y * out, b.y + q.y * out, u), z + h * u)
        };
        for q in 0..k {
            let (t0, t1) = (q as f64 / k as f64, (q + 1) as f64 / k as f64);
            let shut = !belt && f > 0 && if s.sort == 13 { (i * k + q + f / 2) % 2 == 0 } else { dice(i * 8 + q, f, s.seed) < lerp(s.shut.0, s.shut.1, t) };
            let foot = if shut || belt { 1.0 } else if f == 0 { 0.02 } else { sp };
            m.quad(if belt && s.line { Mat::DarkMetal } else { s.mat }, at(t0, 0.0, 0.03), at(t1, 0.0, 0.03), at(t1, foot, 0.03), at(t0, foot, 0.03));
            if foot < 1.0 {
                if s.sort == 16 && f > 0 {
                    // Folded: every panel comes to an edge in its middle.
                    let mid = (t0 + t1) / 2.0;
                    m.quad(Mat::Glazing, at(t0, foot, 0.0), at(mid, foot, 0.7), at(mid, 1.0, 0.7), at(t0, 1.0, 0.0));
                    m.quad(Mat::Glazing, at(mid, foot, 0.7), at(t1, foot, 0.0), at(t1, 1.0, 0.0), at(mid, 1.0, 0.7));
                    m.bar(s.fin_mat, at(mid, 0.0, 0.7), at(mid, 1.0, 0.7), 0.07, 0.07);
                } else if s.sort == 17 && f > 0 {
                    // Tilted, so that each floor hangs over the one below.
                    m.quad(Mat::Glazing, at(t0, foot, 0.02), at(t1, foot, 0.02), at(t1, 1.0, 0.5), at(t0, 1.0, 0.5));
                    m.quad(s.fin_mat, at(t0, 1.0, 0.5), at(t1, 1.0, 0.5), at(t1, 1.0, 0.0), at(t0, 1.0, 0.0));
                } else {
                    m.quad(Mat::Glazing, at(t0, foot, 0.0), at(t1, foot, 0.0), at(t1, 1.0, 0.0), at(t0, 1.0, 0.0));
                }
            }
            if full && f > 0 {
                m.bar(Mat::DarkMetal, at(t0, foot, 0.02), at(t0, 1.0, 0.02), 0.06, 0.1);
            }
            if s.fin > 0.0 && f > 0 && !belt {
                // Fins that swell and fade along the front.
                let a = g.angles[i] * s.wavy.0 + t * s.wavy.1;
                let d = s.fin * if s.wavy.0 > 0.0 { 0.55 + 0.45 * sin(a) } else { 1.0 };
                if full {
                    let e = min(0.05 / l, 0.2 / k as f64);
                    let (p0, p1, p2_, p3_) = (at(t0 - e, 0.0, d), at(t0 + e, 0.0, d), at(t0 + e, 1.0, d), at(t0 - e, 1.0, d));
                    let (q0, q1, q2, q3) = (at(t0 - e, 0.0, 0.03), at(t0 + e, 0.0, 0.03), at(t0 + e, 1.0, 0.03), at(t0 - e, 1.0, 0.03));
                    m.quad(s.fin_mat, p0, p1, p2_, p3_);
                    m.quad(s.fin_mat, q0, p0, p3_, q3);
                    m.quad(s.fin_mat, p1, q1, q2, p2_);
                } else {
                    m.quad(s.fin_mat, at(t0, 0.0, 0.0), at(t0, 0.0, d), at(t0, 1.0, d), at(t0, 1.0, 0.0));
                    m.quad(s.fin_mat, at(t0, 0.0, d), at(t0, 0.0, 0.0), at(t0, 1.0, 0.0), at(t0, 1.0, d));
                }
            }
        }
        if belt && full {
            for q in 0..7 {
                let u = 0.06 + 0.13 * q as f64;
                m.quad(Mat::Steel, at(0.0, u, 0.22), at(1.0, u, 0.22), at(1.0, u + 0.05, 0.06), at(0.0, u + 0.05, 0.06));
            }
        }
        if f == 0 {
            continue;
        }
        // Floors that show: a band, a shelf against the sun, or a balcony.
        let reach = |q: usize| -> f64 {
            let a = g.angles[q] * s.wavy.0 + t * s.wavy.1;
            let k = if s.wavy.0 > 0.0 { max(0.0, 0.3 + 0.7 * sin(a)) } else { 1.0 };
            max(0.1, max(s.shade, s.balcony) * k)
        };
        let (r0, r1) = (reach(i), reach(j));
        let e = |q: usize, r: f64, zz: f64| p3(lo[q].x + na[q].x * r, lo[q].y + na[q].y * r, zz);
        let (z0, z1) = (z - if s.balcony > 0.0 { 0.2 } else { 0.3 }, z + if s.balcony > 0.0 { 0.02 } else { 0.06 });
        let slab = if s.balcony > 0.0 { Mat::Whitewash } else { s.fin_mat };
        m.quad(slab, e(i, r0, z0), e(j, r1, z0), e(j, r1, z1), e(i, r0, z1));
        m.quad(slab, e(i, 0.0, z1), e(i, r0, z1), e(j, r1, z1), e(j, 0.0, z1));
        m.quad(slab, e(i, r0, z0), e(i, 0.0, z0), e(j, 0.0, z0), e(j, r1, z0));
        if s.sort == 7 && dice(i, f, s.seed ^ 77) < 0.55 {
            // Shrubs and hanging plants along the edge.
            m.el(Kind::Tree, "balcony plants");
            for q in 0..if full { 9 } else { 2 } {
                let u = dice(i * 16 + q, f, s.seed ^ 5);
                let v = dice(i * 16 + q, f, s.seed ^ 9);
                let (a, b) = (e(i, r0 - 0.15, z1), e(j, r1 - 0.15, z1));
                let c = p3(lerp(a.x, b.x, u), lerp(a.y, b.y, u), z1 + 0.1 + 1.1 * v);
                let w = if full { 0.32 } else { 0.8 };
                let (d, up) = (p3(-na[i].y * w, na[i].x * w, w * (v - 0.5)), p3(na[i].x * w * 0.4, na[i].y * w * 0.4, w));
                let to = unit(p3(na[i].x, na[i].y, 0.7));
                m.tint = (110.0 * u - 70.0) as i8;
                m.tri_n(Mat::Leaf, sub(c, d), add(c, d), add(c, up), to, to, to);
                m.tri_n(Mat::Leaf, add(c, d), sub(c, d), sub(c, up), to, to, to);
            }
            m.tint = tint;
            m.el(Kind::CurtainWall, "curtain wall");
        }
        if s.balcony > 0.0 && max(r0, r1) > 0.45 {
            m.quad(Mat::Glass, e(i, r0 - 0.06, z1), e(j, r1 - 0.06, z1), e(j, r1 - 0.06, z1 + 1.08), e(i, r0 - 0.06, z1 + 1.08));
            if full {
                m.bar(Mat::DarkMetal, e(i, r0 - 0.06, z1 + 1.1), e(j, r1 - 0.06, z1 + 1.1), 0.05, 0.04);
            }
        }
    }
}

/// A roof where the plate above draws back, with a guard and planting.
pub fn step_back(m: &mut Model, lo: &Vec<V2>, up: &Vec<V2>, z: f64, rng: &mut Rng) {
    let n = lo.len();
    m.el(Kind::Slab, "roof terrace");
    let mut most = 0.0;
    for i in 0..n {
        most = max(most, dist2(lo[i], up[i]));
        let j = (i + 1) % n;
        m.quad(Mat::Paving, p3(lo[i].x, lo[i].y, z + 0.03), p3(lo[j].x, lo[j].y, z + 0.03), p3(up[j].x, up[j].y, z + 0.03), p3(up[i].x, up[i].y, z + 0.03));
        if dist2(lo[i], up[i]) > 0.5 || dist2(lo[j], up[j]) > 0.5 {
            let e = 0.985;
            m.quad(Mat::Glass, p3(lo[i].x * e, lo[i].y * e, z), p3(lo[j].x * e, lo[j].y * e, z), p3(lo[j].x * e, lo[j].y * e, z + 1.15), p3(lo[i].x * e, lo[i].y * e, z + 1.15));
        }
    }
    if most < 3.0 {
        return;
    }
    let was = m.leaves;
    m.leaves = if m.lod == 0 { 300 } else { 60 };
    for i in 0..n {
        if dist2(lo[i], up[i]) > 3.0 && rng.chance(if m.lod == 0 { 0.6 } else { 0.25 }) {
            let k = rng.range(0.35, 0.7);
            m.tree(lerp(lo[i].x, up[i].x, k), lerp(lo[i].y, up[i].y, k), z, rng.range(3.0, 5.0), 0, rng);
        }
    }
    m.leaves = was;
}

/// A soft rectangle of the base, by the angles of the tower above.
pub fn foot(g: &Gene, x: f64, y: f64) -> Vec<V2> {
    let mut out = Vec::new();
    for a in g.angles.iter() {
        let a = *a;
        let (mut u, mut v) = (cos(a) / x, sin(a) / y);
        // An exponent of eight, by squaring and square roots.
        for _ in 0..3 {
            u = u * u;
            v = v * v;
        }
        let r = 1.0 / root(root(root(u + v)));
        out.push(p2(r * cos(a), r * sin(a)));
    }
    out
}

/// A wide low building on its own: shops around a hall lit from above.
/// `hall` leaves out the glass roof where towers stand on it.
pub fn podium(m: &mut Model, x: f64, y: f64, floors: usize, hall: bool, rng: &mut Rng) -> f64 {
    let mut k = [0.0; 12];
    for q in k.iter_mut() {
        *q = rng.unit();
    }
    let mut d = moves::draw(&with(with(with(OPEN, "circle"), "prism"), "coil"), false, rng);
    d.pick[SKIN] = [3, 4, 14, 14, 6][rng.below(5)];
    d.pick[CUT] = 0;
    let mut g = grow(&d, floors, 20.0, p2(2.0, 2.0), false, if m.lod == 0 { 96 } else { 40 }, &k, rng.next());
    g.skin.balcony = rng.range(1.0, 3.2);
    let (waves, amp, phase) = ((2 + rng.below(4)) as f64, rng.range(0.05, 0.14), rng.range(0.0, TAU));
    let h = 5.4;
    let plate = |f: f64| -> Vec<V2> {
        let mut p = foot(&g, x, y);
        for (i, q) in p.iter_mut().enumerate() {
            let k = 1.0 + amp * (sin(waves * g.angles[i] + phase + 0.5 * f) - 1.0);
            q.x *= k;
            q.y *= k;
        }
        p
    };
    for f in 0..floors {
        let z = f as f64 * h;
        m.storey = f as i32;
        let (lo, hi) = (plate(f as f64), plate(f as f64 + 1.0));
        m.el(Kind::Slab, "floor slab");
        m.prism(Mat::Partition, &lo, z - 0.3, z);
        skin(m, &g, &lo, &hi, z, h, f);
    }
    let top = floors as f64 * h;
    let p = plate(floors as f64);
    m.el(Kind::Roof, "roof");
    m.cap(Mat::Grass, &p, top + 0.1, true);
    for i in 0..p.len() {
        let l = along(p[i], p[(i + 1) % p.len()]);
        m.block(Mat::Whitewash, &l, 0.0, l.l, -0.5, 0.1, top - 0.3, top + 0.9);
    }
    if !hall {
        return top;
    }
    // A glass vault over the hall.
    let (a, b) = (x * 0.42, y * 0.42);
    let mut rows = Vec::new();
    for j in 0..7 {
        let t = j as f64 / 6.0 * PI / 2.0;
        let mut row = Vec::new();
        for i in 0..29 {
            let s = i as f64 / 28.0 * TAU;
            row.push(p3(a * cos(t) * cos(s), b * cos(t) * sin(s), top + 0.2 + 5.0 * sin(t)));
        }
        rows.push(row);
    }
    m.el(Kind::CurtainWall, "hall roof");
    m.grid(Mat::Glazing, &rows, true, 0);
    for j in 0..6 {
        for i in 0..28 {
            m.bar(Mat::Whitewash, rows[j][i], rows[j + 1][i], 0.14, 0.14);
            m.bar(Mat::Whitewash, rows[j][i], rows[j][i + 1], 0.1, 0.1);
        }
    }
    let was = m.leaves;
    for _ in 0..26 {
        let t = rng.range(0.0, TAU);
        let k = rng.range(0.6, 0.82);
        m.tree(x * k * cos(t), y * k * sin(t), top + 0.1, rng.range(3.0, 5.5), 0, rng);
    }
    m.leaves = was;
    top + 5.2
}

/// The largest upright rectangle of the core's proportions, give or take,
/// that fits a plate.
pub fn within(p: &Vec<V2>, core: V2) -> V2 {
    let mut best = p2(core.x + 1.0, core.y + 1.0);
    let mut most = 0.0;
    for i in 0..14 {
        for j in 0..14 {
            let (x, y) = (core.x + 1.0 + i as f64 * 1.4, core.y + 1.0 + j as f64 * 1.4);
            if x * y <= most {
                continue;
            }
            // Each corner of the rectangle must stand inside the plate and
            // a little clear of its edge. The corners decide it: an edge of
            // the plate can cut a rectangle that holds no corner of the
            // plate, which a test on the plate's corners alone would miss.
            let mut fits = true;
            for k in 0..4 {
                let c = p2(if k < 2 { -x } else { x }, if k % 2 == 0 { -y } else { y });
                fits = fits && held(p, c, 0.3);
            }
            for q in p.iter() {
                fits = fits && !(size_of(q.x) < x + 0.3 && size_of(q.y) < y + 0.3);
            }
            if fits {
                most = x * y;
                best = p2(x, y);
            }
        }
    }
    best
}

/// Does this point stand inside the outline, and `edge` clear of every side
/// of it?
fn held(p: &Vec<V2>, q: V2, edge: f64) -> bool {
    let n = p.len();
    if n < 3 {
        return false;
    }
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let long = dx * dx + dy * dy;
        let t = if long < 1.0e-9 { 0.0 } else { limit(((q.x - a.x) * dx + (q.y - a.y) * dy) / long, 0.0, 1.0) };
        let (ax, ay) = (a.x + dx * t - q.x, a.y + dy * t - q.y);
        if ax * ax + ay * ay < edge * edge {
            return false;
        }
    }
    odd
}
