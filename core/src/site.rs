//! The ground around a building, worked out from the building. Fields on a
//! grid (distance to walls, to the boundary, to paths) decide where paving,
//! beds, water, trees, fences and lights go, so any plan gets its own garden.

use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// A field of numbers on a square grid.
#[derive(Clone)]
pub struct Field {
    pub x: f64,
    pub y: f64,
    pub step: f64,
    pub n: usize,
    pub m: usize,
    pub v: Vec<f64>,
}
impl Field {
    pub fn at(&self, i: usize, j: usize) -> f64 {
        self.v[j * self.n + i]
    }
    pub fn spot(&self, i: usize, j: usize) -> V2 {
        p2(self.x + i as f64 * self.step, self.y + j as f64 * self.step)
    }
    /// The value at a point, or a large negative one off the grid.
    pub fn get(&self, p: V2) -> f64 {
        let (u, w) = ((p.x - self.x) / self.step, (p.y - self.y) / self.step);
        if u < 0.0 || w < 0.0 || u >= (self.n - 1) as f64 || w >= (self.m - 1) as f64 {
            return -1.0e6;
        }
        let (i, j) = (u as usize, w as usize);
        let (a, b) = (u - i as f64, w - j as f64);
        lerp(lerp(self.at(i, j), self.at(i + 1, j), a), lerp(self.at(i, j + 1), self.at(i + 1, j + 1), a), b)
    }
    pub fn like(&self, v: f64) -> Field {
        Field { x: self.x, y: self.y, step: self.step, n: self.n, m: self.m, v: vec![v; self.v.len()] }
    }
    /// Distance to the nodes that are 0, by two sweeps.
    pub fn spread(&mut self) {
        let (n, m) = (self.n, self.m);
        let (a, b) = (self.step, self.step * 1.41421);
        for turn in 0..2 {
            for jj in 0..m {
                for ii in 0..n {
                    let (i, j) = if turn == 0 { (ii, jj) } else { (n - 1 - ii, m - 1 - jj) };
                    let mut d = self.v[j * n + i];
                    let list: [(i64, i64, f64); 4] = if turn == 0 { [(-1, 0, a), (0, -1, a), (-1, -1, b), (1, -1, b)] } else { [(1, 0, a), (0, 1, a), (1, 1, b), (-1, 1, b)] };
                    for (dx, dy, c) in list.iter() {
                        let (u, w) = (i as i64 + dx, j as i64 + dy);
                        if u >= 0 && w >= 0 && u < n as i64 && w < m as i64 {
                            d = min(d, self.v[w as usize * n + u as usize] + c);
                        }
                    }
                    self.v[j * n + i] = d;
                }
            }
        }
    }
}

/// Fills the part of a field above 0 with a level surface, and returns its
/// outline as short stretches with the inside on the left.
pub fn fill(m: &mut Model, mat: Mat, f: &Field, z: f64) -> Vec<(V2, V2)> {
    let up = p3(0.0, 0.0, 1.0);
    let mut rim = Vec::new();
    for j in 0..f.m - 1 {
        let mut run = f.n;
        for i in 0..f.n {
            let whole = i + 1 < f.n && f.at(i, j) >= 0.0 && f.at(i + 1, j) >= 0.0 && f.at(i, j + 1) >= 0.0 && f.at(i + 1, j + 1) >= 0.0;
            if whole {
                if run == f.n {
                    run = i;
                }
                continue;
            }
            if run < f.n {
                let (a, b) = (f.spot(run, j), f.spot(i, j + 1));
                let (p, q, r, s) = (p3(a.x, a.y, z), p3(b.x, a.y, z), p3(b.x, b.y, z), p3(a.x, b.y, z));
                m.tri_n(mat, p, q, r, up, up, up);
                m.tri_n(mat, p, r, s, up, up, up);
                run = f.n;
            }
            if i + 1 >= f.n {
                continue;
            }
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let mut ring: Vec<V2> = Vec::new();
            let mut marks: Vec<usize> = Vec::new();
            for k in 0..4 {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                let (va, vb) = (f.at(a.0, a.1), f.at(b.0, b.1));
                let (pa, pb) = (f.spot(a.0, a.1), f.spot(b.0, b.1));
                if va >= 0.0 {
                    ring.push(pa);
                }
                if (va >= 0.0) != (vb >= 0.0) {
                    let t = va / (va - vb);
                    marks.push(ring.len());
                    ring.push(p2(lerp(pa.x, pb.x, t), lerp(pa.y, pb.y, t)));
                }
            }
            if ring.len() < 3 {
                continue;
            }
            for k in 2..ring.len() {
                let (a, b, d) = (ring[0], ring[k - 1], ring[k]);
                m.tri_n(mat, p3(a.x, a.y, z), p3(b.x, b.y, z), p3(d.x, d.y, z), up, up, up);
            }
            if marks.len() == 2 {
                // Going round anticlockwise, the ring leaves at one mark and
                // comes back at the other.
                let (a, b) = (marks[0], marks[1]);
                if b == a + 1 {
                    rim.push((ring[a], ring[b]));
                } else {
                    rim.push((ring[b], ring[a]));
                }
            }
        }
    }
    rim
}

/// A low wall, kerb or edging along an outline.
pub fn edging(m: &mut Model, mat: Mat, rim: &Vec<(V2, V2)>, w: f64, z0: f64, z1: f64) {
    for (a, b) in rim.iter() {
        if dist2(*a, *b) < 1e-3 {
            continue;
        }
        let l = along(*a, *b);
        m.block(mat, &l, 0.0, l.l, -w / 2.0, w / 2.0, z0, z1);
    }
}

/// How far a point is from a line through points.
pub fn off(line: &Vec<V2>, p: V2) -> f64 {
    let mut best = 1.0e9;
    for i in 1..line.len() {
        let (a, b) = (line[i - 1], line[i]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = dx * dx + dy * dy;
        let t = if l < 1e-12 { 0.0 } else { limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / l, 0.0, 1.0) };
        best = min(best, dist2(p, p2(a.x + dx * t, a.y + dy * t)));
    }
    best
}

/// The easiest way over a field of effort, smoothed as feet would.
pub fn route(cost: &Field, from: V2, to: V2) -> Vec<V2> {
    let (n, m) = (cost.n, cost.m);
    let node = |p: V2| {
        let i = limit((p.x - cost.x) / cost.step + 0.5, 0.0, (n - 1) as f64) as usize;
        let j = limit((p.y - cost.y) / cost.step + 0.5, 0.0, (m - 1) as f64) as usize;
        (i, j)
    };
    let goal = node(to);
    let mut far = cost.like(1.0e9);
    far.v[goal.1 * n + goal.0] = 0.0;
    let near: [(i64, i64, f64); 16] = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.41421), (1, -1, 1.41421), (-1, 1, 1.41421), (-1, -1, 1.41421),
        (2, 1, 2.23607), (2, -1, 2.23607), (-2, 1, 2.23607), (-2, -1, 2.23607), (1, 2, 2.23607), (1, -2, 2.23607), (-1, 2, 2.23607), (-1, -2, 2.23607)];
    for turn in 0..40 {
        let mut moved = false;
        for jj in 0..m {
            for ii in 0..n {
                let i = if turn % 2 == 0 { ii } else { n - 1 - ii };
                let j = if turn % 4 < 2 { jj } else { m - 1 - jj };
                let c = cost.v[j * n + i];
                if c > 1.0e6 {
                    continue;
                }
                let mut d = far.v[j * n + i];
                for (dx, dy, l) in near.iter() {
                    let (u, w) = (i as i64 + dx, j as i64 + dy);
                    if u >= 0 && w >= 0 && u < n as i64 && w < m as i64 {
                        let k = w as usize * n + u as usize;
                        d = min(d, far.v[k] + l * (c + min(cost.v[k], 1.0e5)) / 2.0);
                    }
                }
                if d < far.v[j * n + i] - 1e-9 {
                    far.v[j * n + i] = d;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    let mut at = node(from);
    let mut raw = vec![from];
    for _ in 0..n * m {
        if at == goal {
            break;
        }
        let mut best = far.v[at.1 * n + at.0];
        let mut next = at;
        for (dx, dy, _) in near.iter() {
            let (u, w) = (at.0 as i64 + dx, at.1 as i64 + dy);
            if u >= 0 && w >= 0 && u < n as i64 && w < m as i64 && far.v[w as usize * n + u as usize] < best {
                best = far.v[w as usize * n + u as usize];
                next = (u as usize, w as usize);
            }
        }
        if next == at {
            break;
        }
        at = next;
        raw.push(cost.spot(at.0, at.1));
    }
    // Fewer points, then corners cut three times.
    let mut line = vec![from];
    let every = 5;
    let mut i = every;
    while i + 2 < raw.len() {
        line.push(raw[i]);
        i += every;
    }
    line.push(to);
    for _ in 0..3 {
        let mut next = vec![line[0]];
        for i in 1..line.len() {
            let (a, b) = (line[i - 1], line[i]);
            if i > 1 {
                next.push(p2(lerp(a.x, b.x, 0.25), lerp(a.y, b.y, 0.25)));
            }
            if i + 1 < line.len() {
                next.push(p2(lerp(a.x, b.x, 0.75), lerp(a.y, b.y, 0.75)));
            }
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    line
}

/// What the site was told and what it settled on.
pub struct Site {
    pub west: f64,
    pub east: f64,
    pub south: f64,
    pub north: f64,
    /// The street's centre line runs near this y.
    pub street: f64,
    pub bend: f64,
    pub wave: f64,
}
impl Site {
    /// Middle of the street at x.
    pub fn road(&self, x: f64) -> f64 {
        self.street + self.bend * (sin(x * 0.021 + self.wave) - sin(self.wave))
    }
}

/// A street with pavements, kerbs, markings, lamps, verge trees and cars.
pub fn street(m: &mut Model, s: &Site, half: f64, gaps: &Vec<f64>, rng: &mut Rng) {
    let (wide, walk, verge) = (2.9, 1.8, 1.3);
    let step = 2.0;
    let n = (2.0 * half / step) as usize;
    let mut band = |m: &mut Model, mat: Mat, v0: f64, v1: f64, z: f64, dash: usize| {
        for i in 0..n {
            if dash > 0 && i % dash != 0 {
                continue;
            }
            let (x0, x1) = (-half + i as f64 * step, -half + (i + 1) as f64 * step);
            let (y0, y1) = (s.road(x0), s.road(x1));
            m.quad(mat, p3(x0, y0 + v0, z), p3(x1, y1 + v0, z), p3(x1, y1 + v1, z), p3(x0, y0 + v1, z));
        }
    };
    m.el(Kind::Road, "carriageway");
    band(m, Mat::Asphalt, -wide, wide, 0.0, 0);
    m.el(Kind::Road, "centre line");
    band(m, Mat::Whitewash, -0.05, 0.05, 0.006, 3);
    m.el(Kind::Road, "pavement");
    for e in [-1.0, 1.0] {
        let (a, b) = (e * (wide + 0.15 + verge), e * (wide + 0.15 + verge + walk));
        band(m, Mat::Paving, min(a, b), max(a, b), 0.1, 0);
    }
    m.el(Kind::Road, "verge");
    for e in [-1.0, 1.0] {
        let (a, b) = (e * (wide + 0.15), e * (wide + 0.15 + verge));
        band(m, Mat::Grass, min(a, b), max(a, b), 0.09, 0);
    }
    m.el(Kind::Road, "kerb");
    for i in 0..n {
        let (x0, x1) = (-half + i as f64 * step, -half + (i + 1) as f64 * step);
        for e in [-1.0, 1.0] {
            // The kerb drops where a drive crosses it.
            let mut top = 0.115;
            for g in gaps.iter() {
                if e > 0.0 && x0 - g < 2.2 && g - x1 < 2.2 {
                    top = 0.03;
                }
            }
            let l = along(p2(x0, s.road(x0) + e * (wide + 0.075)), p2(x1, s.road(x1) + e * (wide + 0.075)));
            m.block(Mat::Granite, &l, 0.0, l.l, -0.075, 0.075, -0.1, top);
        }
    }
    // Lamps stand about four times their height apart, by turns on each side.
    let high = 6.5;
    let mut x = -half + rng.range(4.0, 14.0);
    let mut side = 1.0;
    while x < half {
        let y = s.road(x);
        lamp(m, p2(x, y + side * (wide + 0.6)), p2(0.0, -side), high);
        side = -side;
        x += high * rng.range(3.6, 4.2);
    }
    let mut x = -half + rng.range(2.0, 9.0);
    while x < half {
        let e = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let mut free = true;
        for g in gaps.iter() {
            free = free && (e < 0.0 || x - g > 4.5 || g - x > 4.5);
        }
        // The view of the house from the south-west stays open.
        if free && (x < -34.0 || x > 4.0) {
            let was = m.leaves;
            m.leaves = if m.lod > 0 { 160 } else if x > 32.0 || x < 0.0 { 800 } else { 1800 };
            m.tree(x, s.road(x) + e * (wide + 0.8), 0.05, rng.range(6.0, 9.5), 0, rng);
            m.leaves = was;
        }
        x += rng.range(9.0, 17.0);
    }
    for _ in 0..4 {
        let x = rng.range(-half * 0.8, half * 0.8);
        let mut free = true;
        for g in gaps.iter() {
            free = free && (x - g > 6.0 || g - x > 6.0);
        }
        if free {
            let e = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let f = m.seat(x + 2.25, s.road(x) + e * (wide - 1.05) - 0.91, 0.0, 1);
            crate::furnish::car(m, paint(rng));
            m.frame = f;
        }
    }
}

pub fn paint(rng: &mut Rng) -> Mat {
    [Mat::CarPaint, Mat::Whitewash, Mat::DarkMetal, Mat::Steel, Mat::RedPaint, Mat::CarPaint][rng.below(6)]
}

/// A street lamp: a tapered post that leans into an arm.
pub fn lamp(m: &mut Model, at: V2, out: V2, h: f64) {
    m.el(Kind::Furniture, "street lamp");
    let mut p = p3(at.x, at.y, 0.0);
    m.drum(Mat::DarkMetal, at.x, at.y, 0.11, 0.0, 0.9, 10);
    let pts = [(0.0, h * 0.82, 0.075), (0.12, h * 0.92, 0.055), (0.45, h * 0.98, 0.045), (1.25, h, 0.035)];
    let mut r = 0.09;
    for (o, z, k) in pts.iter() {
        let q = p3(at.x + out.x * o, at.y + out.y * o, *z);
        m.limb(Mat::DarkMetal, p, q, r, *k, 8);
        p = q;
        r = *k;
    }
    let a = p2(at.x + out.x * 1.1, at.y + out.y * 1.1);
    let b = p2(at.x + out.x * 1.75, at.y + out.y * 1.75);
    let l = along(a, b);
    m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.14, 0.14, h - 0.02, h + 0.07);
    m.block(Mat::Lamp, &l, 0.05, l.l - 0.05, -0.1, 0.1, h - 0.035, h - 0.02);
}

/// Lays out the plot of the building that stands in the model.
pub fn plot(m: &mut Model, modern: bool, rich: f64, sort: u8, rng: &mut Rng) -> Site {
    // The rooms on the ground, and those that reach out above it.
    let mut low: Vec<[V2; 4]> = Vec::new();
    let mut high: Vec<[V2; 4]> = Vec::new();
    let (mut x0, mut y0, mut x1, mut y1) = (1.0e9, 1.0e9, -1.0e9, -1.0e9);
    for s in m.spaces.iter() {
        if s.storey == 0 { low.push(s.corners) } else if s.storey == 1 { high.push(s.corners) }
        for c in s.corners.iter() {
            x0 = min(x0, c.x);
            x1 = max(x1, c.x);
            y0 = min(y0, c.y);
            y1 = max(y1, c.y);
        }
    }
    let spots = m.spots.clone();
    let mut door = (p2((x0 + x1) / 2.0, y0), p2(0.0, -1.0));
    let mut garage = None;
    let mut out: Vec<(V2, V2)> = Vec::new();
    for (n, a, d) in spots.iter() {
        if *n == "door" {
            door = (*a, *d);
        } else if *n == "garage" {
            garage = Some((*a, *d));
        } else {
            out.push((*a, *d));
        }
    }
    let front = rng.range(6.5, 9.5) + 3.0 * rich;
    let site = Site {
        west: x0 - rng.range(4.0, 7.0) - rich * rng.range(2.0, 9.0),
        east: x1 + rng.range(4.0, 7.0) + rich * rng.range(2.0, 9.0),
        south: y0 - front,
        north: y1 + rng.range(9.0, 13.0) + rich * rng.range(2.0, 9.0),
        street: y0 - front - 7.4, bend: (if modern { rng.range(-3.0, 3.0) } else { rng.range(-7.0, 7.0) }) * if m.lod > 0 { 0.0 } else { 1.0 }, wave: rng.range(0.0, TAU),
    };
    let seed = rng.next();
    let step = 0.4;
    let pad = 5.0;
    let n = ((site.east - site.west + 2.0 * pad) / step) as usize + 1;
    let k = ((site.north - site.south + 2.0 * pad) / step) as usize + 1;
    let blank = Field { x: site.west - pad, y: site.south - pad, step, n, m: k, v: vec![0.0; n * k] };
    let inside = |list: &Vec<[V2; 4]>, p: V2, e: f64| -> bool {
        for q in list.iter() {
            let mut all = true;
            for i in 0..4 {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                let l = max(dist2(a, b), 1e-9);
                all = all && ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / l > -e;
            }
            if all {
                return true;
            }
        }
        false
    };
    // Distance to the walls, and to where upper rooms give shelter.
    let mut wall = blank.like(1.0e9);
    let mut shade = blank.like(1.0e9);
    for j in 0..k {
        for i in 0..n {
            let p = blank.spot(i, j);
            if inside(&low, p, 0.22) {
                wall.v[j * n + i] = 0.0;
            } else if inside(&high, p, 0.1) {
                shade.v[j * n + i] = 0.0;
            }
        }
    }
    wall.spread();
    shade.spread();
    // Distance to the boundary, which leans a little, as plots do.
    let lean = [rng.range(-0.07, 0.07), rng.range(-0.07, 0.07), rng.range(-0.06, 0.06)];
    let edge = |p: V2| -> f64 {
        let w = p.x - site.west - lean[0] * (p.y - site.south);
        let e = site.east + lean[1] * (p.y - site.south) - p.x;
        let s = p.y - (site.road(p.x) + 7.4 - 1.05);
        let nn = site.north + lean[2] * p.x - p.y;
        min(min(w, e), min(s, nn))
    };
    // Ways: the feet to the door, the car to the garage, and round the back.
    let effort = |clear: f64, wall: &Field| -> Field {
        let mut c = wall.clone();
        for q in 0..c.v.len() {
            let d = wall.v[q];
            let p = p2(c.x + (q % n) as f64 * step, c.y + (q / n) as f64 * step);
            let e = edge(p);
            c.v[q] = if d < 0.05 { 1.0e7 } else { 1.0 + 9.0 * max(0.0, clear - d) + if e < clear && p.y > site.south + 2.0 { 12.0 } else { 0.0 } + 0.7 * noise(p.x * 0.21, p.y * 0.21, seed) };
        }
        c
    };
    let gate_x = limit(door.0.x + rng.range(-3.5, 3.5), site.west + 3.0, site.east - 3.0);
    let gate = p2(gate_x, site.road(gate_x) + 6.1);
    let away = |s: (V2, V2), d: f64| p2(s.0.x + s.1.x * d, s.0.y + s.1.y * d);
    let foot = effort(1.0, &wall);
    let mut paths: Vec<(Vec<V2>, f64)> = Vec::new();
    let mut way = route(&foot, away(door, 1.1), gate);
    way.insert(0, away(door, 0.1));
    paths.push((way, 0.65 + 0.2 * rich));
    // Every other front door has a way as well: to a gate of its own if it is
    // far from the first, and otherwise into the nearest way.
    let mut more: Vec<V2> = Vec::new();
    for s in m.spots.clone().iter().filter(|s| s.0 == "side") {
        let at = away((s.1, s.2), 1.1);
        let mut near = paths[0].0[0];
        for (l, _) in paths.iter() {
            for p in l.iter() {
                if dist2(*p, at) < dist2(near, at) {
                    near = *p;
                }
            }
        }
        let x = limit(at.x, site.west + 3.0, site.east - 3.0);
        let own = p2(x, site.road(x) + 6.1);
        let alone = dist2(near, at) > dist2(own, at) * 1.1;
        let mut l = route(&foot, at, if alone { own } else { near });
        l.insert(0, away((s.1, s.2), 0.1));
        if alone {
            more.push(own);
        }
        paths.push((l, 0.7));
    }
    let mut drive: Vec<V2> = Vec::new();
    let mut gaps = Vec::new();
    if let Some(g) = garage {
        let wheel = effort(2.2, &wall);
        // A curve that a car can follow: straight out of the garage, and square
        // on to the street. Of many, the shortest that keeps off the walls,
        // the front door and tight turns. If none does, the car finds a way.
        let mut most = 1.0e8;
        let mut gx = limit(g.0.x + rng.range(-1.0, 1.0), site.west + 3.0, site.east - 3.0);
        for i in 0..23 {
            let x = lerp(site.west + 3.0, site.east - 3.0, i as f64 / 22.0);
            if x - gate_x < 3.4 && gate_x - x < 3.4 {
                continue;
            }
            for (h0, h1) in [(4.0, 4.0), (7.0, 6.0), (11.0, 9.0), (16.0, 12.0)] {
                let end = p2(x, site.road(x) + 2.95);
                let (a, b, c, d) = (g.0, away(g, h0), p2(x, end.y + h1), end);
                let mut line: Vec<V2> = Vec::new();
                for k in 0..33 {
                    let t = k as f64 / 32.0;
                    let s = 1.0 - t;
                    let (q0, q1, q2, q3) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
                    line.push(p2(q0 * a.x + q1 * b.x + q2 * c.x + q3 * d.x, q0 * a.y + q1 * b.y + q2 * c.y + q3 * d.y));
                }
                let mut cost = 0.0;
                for k in 1..33 {
                    let l = dist2(line[k - 1], line[k]);
                    cost += l;
                    if k > 5 {
                        cost += 60.0 * max(0.0, 1.9 - wall.get(line[k]));
                    }
                    if line[k].y > site.south {
                        cost += 40.0 * max(0.0, 1.8 - edge(line[k]));
                    }
                    cost += 30.0 * max(0.0, 2.6 - dist2(line[k], door.0));
                    if k < 32 {
                        // How tight the curve is here.
                        let (u, v) = (p2(line[k].x - line[k - 1].x, line[k].y - line[k - 1].y), p2(line[k + 1].x - line[k].x, line[k + 1].y - line[k].y));
                        let bend = (u.x * v.y - u.y * v.x) / max(l * dist2(line[k], line[k + 1]), 1e-9);
                        let bend = if bend < 0.0 { -bend } else { bend } / max(l, 1e-6);
                        cost += 400.0 * l * max(0.0, bend - 1.0 / 6.4);
                    }
                }
                if cost < most {
                    most = cost;
                    drive = line;
                    gx = x;
                }
            }
        }
        if most > 160.0 {
            let x = limit(g.0.x, site.west + 3.0, site.east - 3.0);
            gx = if x - gate_x < 3.4 && gate_x - x < 3.4 { gate_x + if x < gate_x { -3.6 } else { 3.6 } } else { x };
            drive = route(&wheel, away(g, 5.4), p2(gx, site.road(gx) + 2.95));
            drive.insert(0, away(g, 0.0));
        }
        gaps.push(gx);
    }
    let mut back = p2((x0 + x1) / 2.0, y1);
    if out.is_empty() {
        out.push((back, p2(0.0, 1.0)));
    } else {
        // The garden's seat is by the door that faces the most garden.
        let mut most = -1.0e9;
        for (a, d) in out.iter() {
            let s = d.y * 6.0 + a.y * 0.4 + rng.range(0.0, 3.0);
            if s > most {
                most = s;
                back = *a;
            }
        }
    }

    // Water, tried in many places and kept where it fits best.
    let formal = modern || rng.chance(0.3);
    let mut pool: Option<(V2, f64, f64, f64, bool)> = None;
    if rich > 0.55 || rng.chance(0.3) {
        let swim = rich > 0.55;
        let mut top = 0.0;
        for _ in 0..500 {
            let p = p2(rng.range(site.west, site.east), rng.range(y0 - 2.0, site.north));
            let (a, b) = if swim { (rng.range(4.0, 6.5), rng.range(1.9, 2.6)) } else { (rng.range(1.4, 2.8), rng.range(1.0, 1.9)) };
            let d = wall.get(p);
            let e = edge(p);
            let turn = if formal { if rng.chance(0.5) { 0.0 } else { PI / 2.0 } } else { rng.range(0.0, PI) };
            let (c, s) = (cos(turn), sin(turn));
            let mut fits = d > b + 1.5 && e > b + 1.4;
            for (u, w) in [(-a, -b), (a, -b), (a, b), (-a, b), (0.0, b), (0.0, -b), (-a, 0.0), (a, 0.0)] {
                let q = p2(p.x + c * u - s * w, p.y + s * u + c * w);
                fits = fits && wall.get(q) > 1.8 && edge(q) > 1.7;
                for (l, h) in paths.iter() {
                    fits = fits && off(l, q) > h + 1.2;
                }
                fits = fits && (drive.is_empty() || off(&drive, q) > 3.4);
            }
            if !fits {
                continue;
            }
            let near = dist2(p, back);
            let score = 30.0 - (if near > a + 3.5 { near - a - 3.5 } else { a + 3.5 - near }) + if swim { a * b * 0.5 } else { 0.0 } + if p.y > y1 { 3.0 } else { 0.0 };
            if score > top {
                top = score;
                pool = Some((p, a, b, turn, swim));
            }
        }
    }
    let wob = [rng.range(0.0, TAU), rng.range(0.0, TAU)];
    let water = |p: V2| -> f64 {
        match pool {
            None => -1.0e3,
            Some((c, a, b, turn, _)) => {
                let (x, y) = (p.x - c.x, p.y - c.y);
                let (u, w) = (x * cos(turn) + y * sin(turn), y * cos(turn) - x * sin(turn));
                if formal {
                    min(a - if u < 0.0 { -u } else { u }, b - if w < 0.0 { -w } else { w })
                } else {
                    let r = root(u * u + w * w) + 1e-9;
                    // The edge in this direction, with two slow waves.
                    let (cu, su) = (u / r, w / r);
                    let e = a * b / root(b * b * cu * cu + a * a * su * su);
                    let wave = 1.0 + 0.13 * (cu * cos(wob[0]) + su * sin(wob[0])) * (2.0 * cu * cu - 1.0) * 1.6 + 0.09 * (2.0 * cu * su * cos(wob[1]) + (2.0 * cu * cu - 1.0) * sin(wob[1]));
                    e * wave - r
                }
            }
        }
    };
    if let Some((c, _, b, _, _)) = pool {
        // A way from the seat to the water.
        let l = route(&foot, p2(back.x, back.y + 1.0), p2(c.x, c.y));
        let _ = b;
        paths.push((l, 0.5));
    }
    let deep = rng.range(2.8, 4.4) + rich;
    let field = |g: &dyn Fn(V2, usize) -> f64| -> Field {
        let mut f = blank.clone();
        for q in 0..f.v.len() {
            let p = p2(f.x + (q % n) as f64 * step, f.y + (q / n) as f64 * step);
            f.v[q] = g(p, q);
        }
        f
    };
    let paved = field(&|p, q| {
        let d = wall.v[q];
        let mut near = 1.0e9;
        for (a, o) in out.iter() {
            // Reaches along the wall more than out from it.
            let (x, y) = (p.x - a.x, p.y - a.y);
            let (u, w) = (x * o.x + y * o.y, x * o.y - y * o.x);
            near = min(near, root(u * u * 1.5 + w * w * 0.55));
        }
        let soft = if formal { 0.0 } else { 0.8 * (noise(p.x * 0.4, p.y * 0.4, seed + 5) - 0.5) };
        let t = max(min(deep - d, 5.2 - near) + soft, 0.35 - shade.v[q]);
        let ring = match pool {
            Some((_, _, _, _, true)) => if water(p) < 0.0 { water(p) + 1.3 } else { -water(p) },
            _ => -9.0,
        };
        min(max(t, ring), if water(p) > -0.32 { -0.32 - water(p) } else { 9.0 })
    });
    let walks = field(&|p, q| {
        let mut t = -9.0;
        for (l, h) in paths.iter() {
            t = max(t, h - off(l, p));
        }
        min(min(t, if edge(p) > -1.3 { 9.0 } else { -1.0 }), min(-0.2 - paved.v[q], -0.05 - water(p)))
    });
    let drives = field(&|p, _| if drive.is_empty() { -9.0 } else { 1.65 + 0.5 * smooth((4.0 - dist2(p, drive[0])) / 3.0) - off(&drive, p) });
    let gates = |p: V2| -> f64 {
        let mut d = dist2(p, gate) - 0.95;
        for g in more.iter() {
            d = min(d, dist2(p, *g) - 0.95);
        }
        for g in gaps.iter() {
            d = min(d, dist2(p, p2(*g, site.road(*g) + 6.2)) - 2.1);
        }
        d
    };
    // Beds: along the walls, along the boundary, and islands in the lawn.
    let mut isles: Vec<(V2, f64)> = Vec::new();
    for _ in 0..60 {
        let p = p2(rng.range(site.west, site.east), rng.range(site.south, site.north));
        let r = rng.range(0.9, 2.3);
        if isles.len() < 3 && wall.get(p) > r + 3.0 && edge(p) > r + 2.6 && walks.get(p) < -r - 0.7 && paved.get(p) < -r - 0.7 && drives.get(p) < -r - 0.7 && water(p) < -r - 1.0 {
            isles.push((p, r));
        }
    }
    let green = 0.7 + 0.6 * rng.unit();
    let beds = field(&|p, q| {
        let w1 = noise(p.x * 0.33, p.y * 0.33, seed + 1);
        let w2 = noise(p.x * 0.17, p.y * 0.17, seed + 2);
        let mut t = green * (0.75 + 0.9 * w1) - wall.v[q];
        let e = edge(p);
        t = max(t, min(green * (0.8 + 2.4 * w2 * w2 + 0.5 * w1) - e, e - 0.05));
        for (c, r) in isles.iter() {
            t = max(t, r * (0.75 + 0.5 * w1) - dist2(p, *c));
        }
        if pool.is_some() && !formal {
            t = max(t, 1.0 + 0.8 * w1 + water(p));
        }
        min(t, min(min(-0.12 - walks.v[q], -0.12 - paved.v[q]), min(min(-0.2 - drives.v[q], -0.1 - water(p)), gates(p) + 0.2)))
    });

    // The ground itself, open where there is water.
    m.el(Kind::Terrain, "ground");
    let far = 150.0;
    let (gx, gy) = (blank.x + (n - 1) as f64 * step, blank.y + (k - 1) as f64 * step);
    for r in [[-far, -far, far, blank.y], [-far, gy, far, far], [-far, blank.y, blank.x, gy], [gx, blank.y, far, gy]] {
        m.quad(Mat::Grass, p3(r[0], r[1], -0.02), p3(r[2], r[1], -0.02), p3(r[2], r[3], -0.02), p3(r[0], r[3], -0.02));
    }
    let dry = field(&|p, _| -water(p));
    fill(m, Mat::Grass, &dry, -0.02);
    if let Some((_, _, _, _, swim)) = pool {
        m.el(Kind::Terrain, if swim { "pool" } else { "pond" });
        let f = field(&|p, _| water(p));
        let floor = if swim { -1.45 } else { -0.6 };
        let rim = fill(m, if swim { Mat::Tile } else { Mat::Earth }, &f, floor);
        for (a, b) in rim.iter() {
            // The water is on the left, so the wall faces left.
            let s = if swim { Mat::Tile } else { Mat::Stone };
            m.quad(s, p3(b.x, b.y, floor), p3(a.x, a.y, floor), p3(a.x, a.y, 0.03), p3(b.x, b.y, 0.03));
        }
        fill(m, Mat::Water, &f, -0.09);
        m.el(Kind::Terrain, "coping");
        let ring = field(&|p, _| min(water(p) + 0.36, -water(p)));
        fill(m, if swim { Mat::Limestone } else { Mat::Stone }, &ring, 0.045);
    }
    let slab = if rich > 0.5 { Mat::Limestone } else { [Mat::Paving, Mat::Brick, Mat::Stone][rng.below(3)] };
    m.el(Kind::Terrain, "terrace");
    let rim = fill(m, slab, &paved, 0.035);
    edging(m, if modern { Mat::Limestone } else { Mat::Granite }, &rim, 0.1, -0.05, 0.04);
    m.el(Kind::Road, "path");
    let rim = fill(m, if rng.chance(0.5) { slab } else { Mat::Paving }, &walks, 0.03);
    edging(m, Mat::Granite, &rim, 0.08, -0.05, 0.045);
    if !drive.is_empty() {
        m.el(Kind::Road, "drive");
        let rim = fill(m, [Mat::Paving, Mat::Granite, Mat::Concrete][rng.below(3)], &drives, 0.028);
        edging(m, Mat::Granite, &rim, 0.1, -0.05, 0.04);
        // A car on the drive, headed for the garage.
        if let Some(g) = garage {
            let p = away(g, 5.6);
            let was = m.frame;
            m.frame = Frame { x: p.x, y: p.y, z: 0.03, c: -g.1.y, s: g.1.x };
            let f = m.seat(-0.91, -2.2, 0.0, 0);
            crate::furnish::car(m, paint(rng));
            let _ = f;
            m.frame = was;
        }
    }
    m.el(Kind::Terrain, "bed");
    let rim = fill(m, Mat::Earth, &beds, 0.0);
    if modern || rng.chance(0.5) {
        edging(m, if modern { Mat::DarkMetal } else { Mat::Brick }, &rim, if modern { 0.02 } else { 0.1 }, -0.05, 0.05);
    }

    // Planting: tall at the back, in drifts of one kind.
    let kinds = 3 + rng.below(3);
    let mut sorts: Vec<(u8, f64, f64, Option<Mat>)> = Vec::new();
    for _ in 0..kinds {
        let bloom = if rng.chance(0.45) { Some([Mat::Blossom, Mat::Whitewash, Mat::Gold][rng.below(3)]) } else { None };
        sorts.push((if rng.chance(0.4) { 1 } else { 0 }, rng.range(0.3, 0.75), rng.range(0.45, 0.95), bloom));
    }
    let mut set: Vec<(V2, f64)> = Vec::new();
    for _ in 0..9000 {
        let p = p2(rng.range(blank.x, gx), rng.range(blank.y, gy));
        let b = beds.get(p);
        if b < 0.12 || set.len() > 420 {
            continue;
        }
        let e = edge(p);
        let drift = (noise(p.x * 0.28, p.y * 0.28, seed + 9) * 2.6 * kinds as f64) as usize % kinds;
        let (sort, tall, loose, bloom) = sorts[drift];
        let back_row = e < 1.1 && p.y > site.south + 3.0;
        let h = tall * if back_row { 2.1 } else { 1.0 } * rng.range(0.8, 1.15);
        let r = limit(h * 0.52, 0.2, 0.75);
        let mut free = b > r * 0.35 && wall.get(p) > r * 0.9 + 0.1;
        for (q, s) in set.iter() {
            free = free && dist2(p, *q) > (r + s) * 0.66;
        }
        if !free {
            continue;
        }
        set.push((p, r));
        if sort == 1 {
            m.el(Kind::Tree, "grass");
            m.tuft(p.x, p.y, 0.0, h * 1.15, 90, if bloom.is_some() && rng.chance(0.3) { Mat::Crop } else { Mat::Leaf }, rng);
        } else {
            m.shrub([p.x - r, p.y - r * 0.95, p.x + r, p.y + r * 0.95], 0.0, h, loose, bloom, rng);
        }
    }
    trees(m, &site, rich, sort, &|p| {
        if edge(p) < 0.9 {
            return 0.0;
        }
        let d = min(wall.get(p) - 1.2, min(-walks.get(p) + 0.6, min(-paved.get(p) + 0.8, min(-drives.get(p), -water(p) - 0.5))));
        max(d, 0.0)
    }, rng);
    fence(m, &site, lean, modern, &gates, rng);
    // Lights along the ways, at the height of a knee.
    for (l, h) in paths.iter() {
        let mut s = 1.6;
        let mut side = 1.0;
        for i in 1..l.len() {
            let d = dist2(l[i - 1], l[i]);
            s -= d;
            if s > 0.0 {
                continue;
            }
            s = 3.6;
            side = -side;
            let (dx, dy) = ((l[i].x - l[i - 1].x) / max(d, 1e-9), (l[i].y - l[i - 1].y) / max(d, 1e-9));
            let p = p2(l[i].x - dy * side * (h + 0.24), l[i].y + dx * side * (h + 0.24));
            if wall.get(p) > 0.4 && water(p) < -0.6 && drives.get(p) < -0.1 {
                m.el(Kind::Furniture, "path light");
                m.drum(Mat::DarkMetal, p.x, p.y, 0.045, 0.0, 0.52, 10);
                m.drum(Mat::Lamp, p.x, p.y, 0.04, 0.52, 0.58, 10);
                m.drum(Mat::DarkMetal, p.x, p.y, 0.055, 0.58, 0.6, 10);
            }
        }
    }
    if !drive.is_empty() {
        let mut l = 0.0;
        for k in 1..drive.len() {
            l += dist2(drive[k - 1], drive[k]);
        }
        m.fact("Drive", format!("{} m from the street to the garage door", l as i64));
    }
    m.fact("Plot", format!("{} m2", ((site.east - site.west) * (site.north - site.south)) as i64));
    street(m, &site, 95.0, &gaps, rng);
    site
}

/// Trees that keep clear of walls, paths and each other. `room` says how much
/// free ground there is around a point.
fn trees(m: &mut Model, s: &Site, rich: f64, sort: u8, room: &dyn Fn(V2) -> f64, rng: &mut Rng) {
    let want = 3 + ((s.east - s.west) * (s.north - s.south) / 170.0) as usize;
    let mut set: Vec<(V2, f64)> = Vec::new();
    for _ in 0..900 {
        if set.len() >= want.min(11) {
            break;
        }
        let p = p2(rng.range(s.west, s.east), rng.range(s.south, s.north));
        let r = room(p);
        // Low trees in front of the house keep it in view.
        let front = p.y < s.south + 8.0 || (p.x < (s.west + s.east) / 2.0 && p.y < (s.south + s.north) / 2.0);
        let (ahead, aside) = (-(0.56 * p.x + 0.82 * p.y), 0.82 * p.x - 0.56 * p.y);
        if ahead > 2.0 && aside > -11.0 && aside < 13.0 {
            continue;
        }
        let h = min(r * 2.4 + 1.2, if front { rng.range(3.2, 5.5) } else { rng.range(4.5, 11.0) });
        let mut free = h > 3.0 && (!front || rng.chance(0.3));
        for (q, k) in set.iter() {
            free = free && dist2(p, *q) > (h + k) * 0.3 + 1.0;
        }
        if free {
            set.push((p, h));
            let kind = if sort == 1 && rng.chance(0.7) { 1 } else if sort == 2 && rng.chance(0.6 + 0.3 * rich) { 2 } else { 0 };
            m.tree(p.x, p.y, -0.02, h, kind, rng);
        }
    }
}

/// The boundary: hedge, boards, stone or railings, with its gates.
fn fence(m: &mut Model, s: &Site, lean: [f64; 3], modern: bool, gates: &dyn Fn(V2) -> f64, rng: &mut Rng) {
    let sort = rng.below(if modern { 4 } else { 3 });
    let line = |q: usize, t: f64| -> V2 {
        let y = lerp(s.south, s.north, t);
        match q {
            0 => p2(s.west + lean[0] * (y - s.south), y),
            1 => p2(s.east + lean[1] * (y - s.south), y),
            2 => { let x = lerp(s.west, s.east, t); p2(x, s.north + lean[2] * x) }
            _ => { let x = lerp(s.west, s.east, t); p2(x, s.road(x) + 6.35) }
        }
    };
    for q in 0..4 {
        let long = if q < 2 { s.north - s.south } else { s.east - s.west };
        let bay = if sort == 0 { 1.6 } else { 2.0 };
        let n = max(1.0, (long / bay).floor());
        let h = if q == 3 { 0.95 } else { 1.75 };
        for i in 0..n as usize {
            let (a, b) = (line(q, i as f64 / n), line(q, (i + 1) as f64 / n));
            let mid = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            if q == 3 && (gates(mid) < 0.25 || gates(a) < -0.2 || gates(b) < -0.2) {
                continue;
            }
            let l = along(a, b);
            match sort {
                0 => {
                    let was = m.frame;
                    m.frame = Frame { x: a.x, y: a.y, z: 0.0, c: (b.x - a.x) / l.l, s: (b.y - a.y) / l.l };
                    m.shrub([-0.04, -0.33, l.l + 0.04, 0.33], 0.0, h, 0.05, None, rng);
                    m.frame = was;
                }
                1 => {
                    m.el(Kind::Wall, "garden wall");
                    m.block(if modern { Mat::Concrete } else { Mat::Stone }, &l, -0.1, l.l + 0.1, -0.13, 0.13, -0.1, h * 0.95);
                    m.block(if modern { Mat::Concrete } else { Mat::Limestone }, &l, -0.12, l.l + 0.12, -0.17, 0.17, h * 0.95, h * 0.95 + 0.06);
                }
                2 => {
                    m.el(Kind::Railing, "fence");
                    m.block(Mat::DarkTimber, &l, -0.05, 0.05, -0.05, 0.05, -0.1, h + 0.05);
                    let k = (l.l / 0.115) as usize;
                    for j in 0..k {
                        let u = 0.05 + (l.l - 0.05) * j as f64 / k as f64;
                        m.block(Mat::Timber, &l, u, u + 0.095, 0.04, 0.06, 0.05, h + 0.02 * ((j * 7) % 3) as f64);
                    }
                }
                _ => {
                    m.el(Kind::Railing, "fence");
                    m.block(Mat::DarkMetal, &l, -0.03, 0.03, -0.03, 0.03, -0.1, h);
                    for zz in [0.12, h - 0.06] {
                        m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.015, 0.015, zz, zz + 0.04);
                    }
                    let k = (l.l / 0.12) as usize;
                    for j in 0..k {
                        let u = l.l * (j as f64 + 0.5) / k as f64;
                        m.block(Mat::DarkMetal, &l, u - 0.008, u + 0.008, -0.008, 0.008, 0.12, h);
                    }
                }
            }
        }
    }
}

/// Woods and hedgerow trees beyond the plots, thicker where noise says so.
pub fn country(m: &mut Model, s: &Site, taken: &Vec<[f64; 4]>, sort: u8, rng: &mut Rng) {
    let was = m.leaves;
    m.leaves = 360;
    let seed = rng.next();
    let mut set = 0;
    for _ in 0..1600 {
        let p = p2(rng.range(-150.0, 150.0), rng.range(-150.0, 150.0));
        let near = p.x > s.west - 6.0 && p.x < s.east + 6.0 && p.y > s.south - 16.0 && p.y < s.north + 5.0;
        let y = p.y - s.road(p.x);
        let mut free = !near && (y > 11.0 || y < -11.0) && noise(p.x * 0.022, p.y * 0.022, seed) > 0.52;
        for t in taken.iter() {
            free = free && (p.x < t[0] - 5.0 || p.x > t[2] + 5.0 || p.y < t[1] - 5.0 || p.y > t[3] + 5.0);
        }
        if free && set < 120 {
            set += 1;
            let kind = if sort == 1 && rng.chance(0.75) { 1 } else if sort == 2 && rng.chance(0.4) { 2 } else { 0 };
            m.tree(p.x, p.y, -0.05, rng.range(7.0, 17.0), kind, rng);
        }
    }
    m.leaves = was;
}
