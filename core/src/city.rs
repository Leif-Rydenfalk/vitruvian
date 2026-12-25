//! Cities grown from rules. Land is split into blocks by roads of falling
//! rank, the plan is bent by a slow wave, and each block gets a use from
//! where it lies. Junctions, crossings, signals, flyovers and bridges follow
//! from the roads; towers come from the search in `tower`.

use crate::kit::*;
use crate::math::*;
use crate::moves;
use crate::model::*;
use crate::planned::*;
use crate::site;
use crate::tower;

#[derive(Clone, Copy)]
pub struct Road {
    /// Runs along y if true.
    pub up: bool,
    pub pos: f64,
    pub lo: f64,
    pub hi: f64,
    pub w: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    Tower,
    Estate,
    Village,
    Mall,
    Park,
    Offices,
    School,
    Middle,
}

pub struct Asks {
    /// Half size of the land.
    pub x: f64,
    pub y: f64,
    /// Tallest building in storeys.
    pub high: usize,
    /// 0 to 1: share of dense old blocks between the towers.
    pub old: f64,
    pub flyover: bool,
    /// Keep a lot of this half size in the middle for a building of its own.
    pub keep: f64,
}

pub struct Plan {
    pub roads: Vec<Road>,
    pub lots: Vec<[f64; 4]>,
    wave: [f64; 6],
}

fn size(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

impl Plan {
    /// From the straight plan to the real ground.
    pub fn at(&self, x: f64, y: f64) -> V2 {
        let k = &self.wave;
        p2(x + k[0] * (sin(y * k[1] + k[2]) - sin(k[2])), y + k[3] * (sin(x * k[4] + k[5]) - sin(k[5])))
    }
    /// How far the ground is turned at a point.
    pub fn turn(&self, x: f64, y: f64) -> f64 {
        let k = &self.wave;
        (k[3] * k[4] * cos(x * k[4] + k[5]) - k[0] * k[1] * cos(y * k[1] + k[2])) / 2.0
    }
}

/// Splits land until blocks suit their distance from the middle.
fn divide(r: [f64; 4], rank: usize, a: &Asks, p: &mut Plan, rng: &mut Rng) {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let far = root(cx * cx / (a.x * a.x) + cy * cy / (a.y * a.y));
    let want = 98.0 + 26.0 * far + rng.range(-10.0, 22.0);
    let middle = a.keep > 0.0 && r[0] < 0.0 && r[2] > 0.0 && r[1] < 0.0 && r[3] > 0.0;
    if max(w, d) < want * 1.35 || (min(w, d) < want * 0.62 && max(w, d) < want * 1.9) || (middle && max(w, d) < a.keep * 2.0 + 60.0) {
        p.lots.push(r);
        return;
    }
    let up = w > d;
    let road = [30.0, 19.0, 15.0, 11.0][rank.min(3)];
    let (lo, hi) = if up { (r[0], r[2]) } else { (r[1], r[3]) };
    let mut c = lerp(lo, hi, rng.range(0.4, 0.6));
    if middle {
        // Never through the lot in the middle.
        let e = a.keep + road / 2.0 + 4.0;
        c = if hi - e > e - lo { max(c, e) } else { min(c, -e) };
        if hi - c < 40.0 || c - lo < 40.0 {
            p.lots.push(r);
            return;
        }
    }
    let (s, t) = if up { (r[1], r[3]) } else { (r[0], r[2]) };
    p.roads.push(Road { up, pos: c, lo: s, hi: t, w: road });
    let h = road / 2.0;
    let (q, z) = if up { ([r[0], r[1], c - h, r[3]], [c + h, r[1], r[2], r[3]]) } else { ([r[0], r[1], r[2], c - h], [r[0], c + h, r[2], r[3]]) };
    // Now and then the next road runs straight across both halves.
    if rng.chance(0.45) && (t - s) > want * 1.6 && !middle {
        let c2 = lerp(s, t, rng.range(0.42, 0.58));
        let w2 = [19.0, 15.0, 11.0, 11.0][rank.min(3)];
        for k in [q, z] {
            let (k0, k1) = if up { (k[0], k[2]) } else { (k[1], k[3]) };
            p.roads.push(Road { up: !up, pos: c2, lo: k0, hi: k1, w: w2 });
            let g = w2 / 2.0;
            if up {
                divide([k[0], k[1], k[2], c2 - g], rank + 2, a, p, rng);
                divide([k[0], c2 + g, k[2], k[3]], rank + 2, a, p, rng);
            } else {
                divide([k[0], k[1], c2 - g, k[3]], rank + 2, a, p, rng);
                divide([c2 + g, k[1], k[2], k[3]], rank + 2, a, p, rng);
            }
        }
        return;
    }
    divide(q, rank + 1, a, p, rng);
    divide(z, rank + 1, a, p, rng);
}

/// Roads and lots for the land asked for.
pub fn lay(a: &Asks, rng: &mut Rng) -> Plan {
    let bend = if a.x > 200.0 { 1.0 } else { 0.35 };
    let mut p = Plan {
        roads: Vec::new(), lots: Vec::new(),
        wave: [rng.range(12.0, 26.0) * bend, TAU / rng.range(620.0, 950.0), rng.range(0.0, TAU), rng.range(10.0, 24.0) * bend, TAU / rng.range(620.0, 950.0), rng.range(0.0, TAU)],
    };
    // Two main roads cross near the middle; the rest follows from them.
    let big = 42.0;
    let (x, y) = if a.keep > 0.0 { (a.keep + big / 2.0 + 5.0, -(a.keep + big / 2.0 + 5.0)) } else { (rng.range(-0.22, 0.22) * a.x, rng.range(-0.22, 0.22) * a.y) };
    p.roads.push(Road { up: true, pos: x, lo: -a.y, hi: a.y, w: big });
    p.roads.push(Road { up: false, pos: y, lo: -a.x, hi: x - big / 2.0, w: big });
    p.roads.push(Road { up: false, pos: y, lo: x + big / 2.0, hi: a.x, w: big });
    let h = big / 2.0;
    for q in [[-a.x, -a.y, x - h, y - h], [x + h, -a.y, a.x, y - h], [-a.x, y + h, x - h, a.y], [x + h, y + h, a.x, a.y]] {
        if q[2] - q[0] > 20.0 && q[3] - q[1] > 20.0 {
            divide(q, 1, a, &mut p, rng);
        }
    }
    p
}

/// A level patch of the plan between two corners, bent with the ground.
fn patch(m: &mut Model, p: &Plan, mat: Mat, r: [f64; 4], z: f64) {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 1e-6 || d < 1e-6 {
        return;
    }
    let (n, k) = (max(1.0, ceil(w / 9.0)) as usize, max(1.0, ceil(d / 9.0)) as usize);
    for j in 0..k {
        for i in 0..n {
            let at = |u: usize, v: usize| {
                let q = p.at(r[0] + w * u as f64 / n as f64, r[1] + d * v as f64 / k as f64);
                p3(q.x, q.y, z)
            };
            m.quad(mat, at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
        }
    }
}

/// The way along a road, as a patch from `a` to `b` and `v0` to `v1` across.
fn strip(m: &mut Model, p: &Plan, r: &Road, mat: Mat, a: f64, b: f64, v0: f64, v1: f64, z: f64) {
    if r.up {
        patch(m, p, mat, [r.pos + v0, a, r.pos + v1, b], z);
    } else {
        patch(m, p, mat, [a, r.pos + v0, b, r.pos + v1], z);
    }
}

/// Where another road meets a road: the middle, half its width, and whether
/// arms leave on the low and the high side.
struct Meet {
    s: f64,
    half: f64,
    low: bool,
    high: bool,
}
fn meets(p: &Plan, i: usize) -> Vec<Meet> {
    let r = p.roads[i];
    let mut out: Vec<Meet> = Vec::new();
    for (j, q) in p.roads.iter().enumerate() {
        if i == j || q.up == r.up || q.pos < r.lo - 1.0 || q.pos > r.hi + 1.0 {
            continue;
        }
        let low = size(q.hi - (r.pos - r.w / 2.0)) < 0.5;
        let high = size(q.lo - (r.pos + r.w / 2.0)) < 0.5;
        if !low && !high {
            continue;
        }
        let mut joined = false;
        for k in out.iter_mut() {
            if size(k.s - q.pos) < (k.half + q.w / 2.0) * 0.9 {
                k.low = k.low || low;
                k.high = k.high || high;
                joined = true;
            }
        }
        if !joined {
            out.push(Meet { s: q.pos, half: q.w / 2.0, low, high });
        }
    }
    for i in 1..out.len() {
        let mut j = i;
        while j > 0 && out[j - 1].s > out[j].s {
            out.swap(j - 1, j);
            j -= 1;
        }
    }
    out
}

/// A zebra across a stretch `v0` to `v1` of a road, `s` along it.
fn zebra(m: &mut Model, p: &Plan, r: &Road, s: f64, v0: f64, v1: f64) {
    let n = ((v1 - v0) / 0.95).floor() as usize;
    for i in 0..n {
        let v = v0 + 0.25 + (v1 - v0 - 0.5) * i as f64 / n as f64;
        strip(m, p, r, Mat::Whitewash, s - 1.7, s + 1.7, v, v + 0.45, 0.012);
    }
}

/// Traffic lights: a pole at the kerb with an arm out over the lanes. `way`
/// is where the traffic they face is going.
pub fn signal(m: &mut Model, at: V2, way: V2, arm: f64, go: u8) {
    m.el(Kind::Furniture, "traffic light");
    let left = p2(-way.y, way.x);
    let h = 6.2;
    m.drum(Mat::Steel, at.x, at.y, 0.13, 0.0, h, 8);
    let tip = p3(at.x + left.x * arm, at.y + left.y * arm, h);
    m.limb(Mat::Steel, p3(at.x, at.y, h - 0.5), tip, 0.1, 0.055, 6);
    let mut heads = vec![(p3(at.x + left.x * 0.35, at.y + left.y * 0.35, 3.1), true)];
    let k = max(1.0, (arm / 3.3).floor()) as usize;
    for i in 0..k {
        let d = arm - 0.5 - i as f64 * 3.2;
        heads.push((p3(at.x + left.x * d, at.y + left.y * d, h - 0.85), true));
    }
    for (c, _) in heads.iter() {
        // The head faces back at the traffic.
        let a = p2(c.x - left.x * 0.2, c.y - left.y * 0.2);
        let b = p2(c.x + left.x * 0.2, c.y + left.y * 0.2);
        let l = along(b, a);
        let s = if (l.at(0.0, 1.0, 0.0).x - b.x) * way.x + (l.at(0.0, 1.0, 0.0).y - b.y) * way.y < 0.0 { 1.0 } else { -1.0 };
        m.block(Mat::DarkMetal, &l, 0.0, l.l, min(0.0, s * 0.18), max(0.0, s * 0.18), c.z - 0.55, c.z + 0.6);
        for i in 0..3 {
            let on = i == go as usize;
            let mat = if !on { Mat::Rubber } else { [Mat::GreenLight, Mat::AmberLight, Mat::RedLight][i] };
            let z = c.z - 0.36 + i as f64 * 0.37;
            let mid = l.at(l.l / 2.0, s * 0.19, z);
            let side = p3(left.x, left.y, 0.0);
            let n = p3(-way.x, -way.y, 0.0);
            for q in 0..10 {
                let (a0, a1) = (q as f64 / 10.0 * TAU, (q + 1) as f64 / 10.0 * TAU);
                let e = |a: f64| add(mid, add(mul(side, 0.13 * cos(a)), p3(0.0, 0.0, 0.13 * sin(a))));
                m.tri_n(mat, mid, e(a0), e(a1), n, n, n);
                m.tri_n(mat, mid, e(a1), e(a0), n, n, n);
            }
        }
    }
}

/// A car, van, taxi or bus of a few faces, heading along the local y axis.
pub fn traffic(m: &mut Model, at: V3, way: V2, rng: &mut Rng) {
    m.el(Kind::Furniture, "vehicle");
    let was = m.frame;
    m.frame = Frame { x: at.x, y: at.y, z: at.z, c: way.y, s: -way.x };
    let bus = rng.chance(0.08);
    let van = !bus && rng.chance(0.14);
    let (w, l, h) = if bus { (1.25, 11.5, 3.1) } else if van { (0.98, 5.2, 2.3) } else { (0.92, 4.6, 1.48) };
    let mat = if bus { [Mat::SignBlue, Mat::RedPaint, Mat::Leaf][rng.below(3)] } else if rng.chance(0.16) { Mat::SignBlue } else { site::paint(rng) };
    // Outline from the side: distance from the tail, height.
    let side: Vec<(f64, f64, f64)> = if bus || van {
        vec![(0.0, 0.35, h - 0.12), (0.15, 0.3, h), (l - 0.7, 0.3, h), (l, 0.35, h * 0.45)]
    } else {
        vec![(0.0, 0.4, 0.86), (0.25, 0.28, 0.98), (0.95, 0.24, h - 0.06), (1.7, 0.24, h), (2.6, 0.24, h - 0.03), (3.45, 0.24, 0.98), (4.4, 0.28, 0.76), (l, 0.42, 0.6)]
    };
    let belt = if bus { 1.25 } else if van { 1.25 } else { 0.92 };
    let y0 = -l / 2.0;
    for i in 0..side.len() - 1 {
        let (a, b) = (side[i], side[i + 1]);
        let (ya, yb) = (y0 + a.0, y0 + b.0);
        let k = |z: f64| if bus || van { w } else { w - 0.24 * max(0.0, z - belt) / (h - belt) };
        for s in [-1.0, 1.0] {
            let (ta, tb) = (min(a.2, belt), min(b.2, belt));
            let q = [p3(s * w, ya, a.1), p3(s * w, yb, b.1), p3(s * w, yb, tb), p3(s * w, ya, ta)];
            if s > 0.0 { m.quad(mat, q[0], q[1], q[2], q[3]) } else { m.quad(mat, q[1], q[0], q[3], q[2]) }
            if a.2 > belt || b.2 > belt {
                let q = [p3(s * w, ya, ta), p3(s * w, yb, tb), p3(s * k(b.2), yb, b.2), p3(s * k(a.2), ya, a.2)];
                if s > 0.0 { m.quad(Mat::Screen, q[0], q[1], q[2], q[3]) } else { m.quad(Mat::Screen, q[1], q[0], q[3], q[2]) }
            }
        }
        let steep = size(b.2 - a.2) / max(b.0 - a.0, 0.01) > 0.35 && max(a.2, b.2) > belt + 0.1;
        m.quad(if steep { Mat::Screen } else { mat }, p3(-k(a.2), ya, a.2), p3(k(a.2), ya, a.2), p3(k(b.2), yb, b.2), p3(-k(b.2), yb, b.2));
    }
    let (a, b) = (side[0], side[side.len() - 1]);
    m.quad(mat, p3(-w, y0, a.1), p3(w, y0, a.1), p3(w, y0, a.2), p3(-w, y0, a.2));
    m.quad(mat, p3(w, -y0, b.1), p3(-w, -y0, b.1), p3(-w, -y0, b.2), p3(w, -y0, b.2));
    for s in [-1.0, 1.0] {
        m.cube(Mat::Lamp, s * w * 0.78 - 0.16, -y0 - 0.02, 0.55, s * w * 0.78 + 0.16, -y0 + 0.012, 0.66);
        m.cube(Mat::RedLight, s * w * 0.8 - 0.14, y0 - 0.012, 0.72, s * w * 0.8 + 0.14, y0 + 0.02, 0.82);
        for y in [y0 + l * 0.18, -y0 - l * 0.19] {
            let r = if bus { 0.48 } else { 0.33 };
            let x = s * (w - 0.1);
            for q in 0..8 {
                let (a0, a1) = (q as f64 / 8.0 * TAU, (q + 1) as f64 / 8.0 * TAU);
                let e = |a: f64, x: f64| p3(x, y + r * cos(a), r + r * sin(a));
                let o = x + s * 0.115;
                if s > 0.0 { m.tri(Mat::Rubber, p3(o, y, r), e(a0, o), e(a1, o)) } else { m.tri(Mat::Rubber, p3(o, y, r), e(a1, o), e(a0, o)) }
                m.quad(Mat::Rubber, e(a0, x - 0.1), e(a1, x - 0.1), e(a1, o), e(a0, o));
            }
        }
    }
    m.frame = was;
}

/// A raised road along points, with parapets, markings, piers and traffic.
/// `clear` says whether a pier may stand at a point.
fn flyover(m: &mut Model, line: &Vec<V3>, w: f64, clear: &dyn Fn(V2) -> bool, rng: &mut Rng) {
    let n = line.len();
    let mut side: Vec<V2> = Vec::new();
    for i in 0..n {
        let (a, b) = (line[if i == 0 { 0 } else { i - 1 }], line[min((i + 1) as f64, (n - 1) as f64) as usize]);
        let l = max(root((b.x - a.x) * (b.x - a.x) + (b.y - a.y) * (b.y - a.y)), 1e-9);
        side.push(p2((b.y - a.y) / l, -(b.x - a.x) / l));
    }
    let at = |i: usize, v: f64, dz: f64| p3(line[i].x + side[i].x * v, line[i].y + side[i].y * v, line[i].z + dz);
    let h = w / 2.0;
    m.el(Kind::Bridge, "viaduct");
    // The box below the deck, narrower than the deck itself.
    let prof = [(h, 0.0), (h, 0.85), (h - 0.28, 0.85), (h - 0.28, 0.02), (-h + 0.28, 0.02), (-h + 0.28, 0.85), (-h, 0.85), (-h, 0.0), (-h, -0.25), (-h * 0.42, -1.5), (h * 0.42, -1.5), (h, -0.25)];
    for i in 0..n - 1 {
        for k in 0..prof.len() {
            let (p, q) = (prof[k], prof[(k + 1) % prof.len()]);
            let mat = if k == 3 { Mat::Asphalt } else { Mat::Concrete };
            m.quad(mat, at(i, p.0, p.1), at(i, q.0, q.1), at(i + 1, q.0, q.1), at(i + 1, p.0, p.1));
        }
    }
    m.el(Kind::Road, "lane lines");
    let lanes = max(1.0, (w / 3.9).floor()) as usize;
    for i in 0..n - 1 {
        for k in 0..lanes + 1 {
            let v = -h + 0.55 + (w - 1.1) * k as f64 / lanes as f64;
            let edge = k == 0 || k == lanes;
            if edge || i % 2 == 0 {
                m.quad(Mat::Whitewash, at(i, v + 0.07, 0.035), at(i, v - 0.07, 0.035), at(i + 1, v - 0.07, 0.035), at(i + 1, v + 0.07, 0.035));
            }
        }
    }
    let mut run = 12.0;
    let mut light = 0.0;
    let mut gap = 6.0;
    for i in 1..n {
        let d = dist2(p2(line[i - 1].x, line[i - 1].y), p2(line[i].x, line[i].y));
        run += d;
        light += d;
        gap -= d;
        let c = p2(line[i].x, line[i].y);
        if run > 28.0 && line[i].z > 3.6 && clear(c) {
            run = 0.0;
            m.el(Kind::Column, "pier");
            let z = line[i].z - 1.5;
            let was = m.frame;
            m.frame = Frame { x: c.x, y: c.y, z: 0.0, c: side[i].x, s: side[i].y };
            let (a, b) = (0.75 + w * 0.03, min(h * 0.62, 5.0));
            m.cube(Mat::Concrete, -a, -0.7, -0.3, a, 0.7, z - 1.6);
            m.hexa(Mat::Concrete, [p3(-a, -0.7, z - 1.6), p3(a, -0.7, z - 1.6), p3(a, 0.7, z - 1.6), p3(-a, 0.7, z - 1.6), p3(-b, -0.8, z), p3(b, -0.8, z), p3(b, 0.8, z), p3(-b, 0.8, z)]);
            m.frame = was;
        }
        if light > 34.0 {
            light = 0.0;
            for s in [-1.0, 1.0] {
                let q = at(i, s * (h - 0.14), 0.0);
                let was = m.frame;
                m.frame = Frame { x: 0.0, y: 0.0, z: line[i].z + 0.8, c: 1.0, s: 0.0 };
                site::lamp(m, p2(q.x, q.y), p2(-side[i].x * s, -side[i].y * s), 8.0);
                m.frame = was;
            }
        }
        if gap < 0.0 {
            gap = rng.range(9.0, 30.0);
            let k = rng.below(lanes);
            let v = -h + 0.55 + (w - 1.1) * (k as f64 + 0.5) / lanes as f64;
            let q = at(i, v, 0.03);
            // Traffic keeps right: the lanes on the right go forwards.
            let ahead = lanes < 3 || v > 0.0;
            let f = if ahead { 1.0 } else { -1.0 };
            traffic(m, q, p2(-side[i].y * f, side[i].x * f), rng);
        }
    }
    // Climbing plants in troughs along the parapets.
    m.el(Kind::Tree, "planted parapet");
    for i in 0..n - 1 {
        for s in [-1.0, 1.0] {
            if line[i].z > 3.0 {
                for _ in 0..5 {
                    let u = rng.unit();
                    let p = at(i, s * (h + 0.1), rng.range(0.45, 1.05));
                    let q = at(i + 1, s * (h + 0.1), 0.8);
                    let c = p3(lerp(p.x, q.x, u), lerp(p.y, q.y, u), p.z);
                    let e = 0.42;
                    m.tint = rng.range(-70.0, 60.0) as i8;
                    let up = p3(side[i].x * s * 0.6, side[i].y * s * 0.6, 0.8);
                    let mat = if rng.chance(0.42) { Mat::Blossom } else { Mat::Leaf };
                    let (f, g) = (p3(-side[i].y * e, side[i].x * e, rng.range(-0.1, 0.1)), p3(side[i].x * s * 0.2, side[i].y * s * 0.2, e * 0.8));
                    m.tri_n(mat, sub(c, f), add(c, f), add(c, g), up, up, up);
                    m.tri_n(mat, add(c, f), sub(c, f), sub(c, g), up, up, up);
                }
            }
        }
    }
    m.tint = 0;
}

/// A footbridge over a road, with a ring or a bar of deck, planted edges and
/// stairs down to both pavements.
fn footbridge(m: &mut Model, p: &Plan, r: &Road, s: f64, rng: &mut Rng) {
    let h = r.w / 2.0;
    let z = 5.6;
    let half = 2.1;
    let point = |u: f64, v: f64| if r.up { p.at(r.pos + v, s + u) } else { p.at(s + u, r.pos + v) };
    let mut line: Vec<V2> = Vec::new();
    let bow = rng.range(-9.0, 9.0);
    let reach = h + 3.2;
    for i in 0..17 {
        let t = i as f64 / 16.0;
        line.push(point(bow * sin(PI * t), lerp(-reach, reach, t)));
    }
    let roof = rng.chance(0.5);
    m.el(Kind::Bridge, "footbridge");
    for i in 0..line.len() - 1 {
        let l = along(line[i], line[i + 1]);
        m.block(Mat::Paving, &l, -0.05, l.l + 0.05, -half, half, z - 0.05, z);
        m.block(Mat::Steel, &l, -0.05, l.l + 0.05, -half - 0.1, half + 0.1, z - 0.75, z - 0.05);
        for e in [-1.0, 1.0] {
            let v = e * (half - 0.02);
            m.block(Mat::Glass, &l, 0.0, l.l, v - 0.01, v + 0.01, z, z + 1.12);
            m.block(Mat::Steel, &l, 0.0, l.l, v - 0.04, v + 0.04, z + 1.12, z + 1.18);
            m.block(Mat::Whitewash, &l, 0.0, l.l, min(v, v + e * 0.5), max(v, v + e * 0.5), z - 0.35, z + 0.25);
        }
        if roof {
            m.block(Mat::Whitewash, &l, -0.1, l.l + 0.1, -half - 0.4, half + 0.4, z + 3.0, z + 3.12);
            if i % 3 == 0 {
                for e in [-1.0, 1.0] {
                    m.block(Mat::Steel, &l, 0.0, 0.14, e * half - 0.07, e * half + 0.07, z, z + 3.0);
                }
            }
        }
    }
    for i in 0..line.len() - 1 {
        let l = along(line[i], line[i + 1]);
        for e in [-1.0, 1.0] {
            let was = m.frame;
            let c = l.flat(0.0, e * (half + 0.24));
            m.frame = Frame { x: c.x, y: c.y, z: z + 0.2, c: (l.flat(1.0, 0.0).x - l.flat(0.0, 0.0).x), s: (l.flat(1.0, 0.0).y - l.flat(0.0, 0.0).y) };
            m.shrub([0.0, -0.32, l.l, 0.32], 0.0, 0.6, 0.35, Some(Mat::Blossom), rng);
            m.frame = was;
        }
    }
    // Piers in the median and at the kerbs, then stairs along the pavement.
    m.el(Kind::Column, "pier");
    for v in [-reach + 0.4, 0.0, reach - 0.4] {
        let q = point(bow * sin(PI * (v + reach) / (2.0 * reach)), v);
        m.drum(Mat::Whitewash, q.x, q.y, 0.45, 0.0, z - 0.7, 14);
    }
    for e in [-1.0, 1.0] {
        let dir = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let n = 34;
        // The deck widens into a landing over the head of the flight. The top
        // step used to stand beside the deck with nothing over it, so the
        // flight reached no floor at its head.
        m.el(Kind::Bridge, "stair landing");
        let land = along(point(dir * (half - 0.3), e * (reach - 0.1)), point(dir * (half + 1.7), e * (reach - 0.1)));
        m.block(Mat::Paving, &land, 0.0, land.l, -1.5, 1.5, z - 0.05, z);
        m.el(Kind::Stair, "stair");
        for i in 0..n {
            let rise = z * (1.0 - (i + 1) as f64 / n as f64);
            let u = dir * (half + i as f64 * 0.31 + if i >= n / 2 { 1.4 } else { 0.0 });
            let (a, b) = (point(u, e * (reach - 1.6)), point(u, e * (reach + 1.4)));
            let l = along(a, b);
            m.block(Mat::Granite, &l, 0.0, l.l, -0.17, 0.17, rise - 0.22, rise);
        }
        // The rails are a railing and not part of the flight. They were
        // drawn in the same element as the treads, so the top of the flight
        // was read as the top of the handrail, a metre above the deck, and
        // the head of the flight reached no floor.
        m.el(Kind::Railing, "stair rail");
        for w in [reach - 1.6, reach + 1.4] {
            let (a, b) = (point(dir * half, e * w), point(dir * (half + n as f64 * 0.31 + 1.4), e * w));
            m.bar(Mat::Steel, p3(a.x, a.y, z + 1.05), p3(b.x, b.y, 1.05), 0.07, 0.07);
            m.bar(Mat::Steel, p3(a.x, a.y, z - 0.2), p3(b.x, b.y, -0.1), 0.12, 0.35);
        }
    }
}

/// Marks, crossings, signals, lamps, trees and traffic for every road.
fn furnish_roads(m: &mut Model, p: &Plan, raised: usize, rng: &mut Rng) {
    for i in 0..p.roads.len() {
        let r = p.roads[i];
        let list = meets(p, i);
        let half = r.w / 2.0;
        let median = if r.w > 35.0 { 3.0 } else { 0.0 };
        // Stretches between junctions.
        let mut cuts: Vec<(f64, f64)> = Vec::new();
        let mut from = r.lo;
        for q in list.iter() {
            cuts.push((from, q.s - q.half));
            from = q.s + q.half;
        }
        cuts.push((from, r.hi));
        let lanes = max(1.0, ((half - median - 0.6) / 3.4).floor()) as usize;
        let lane = (half - median - 0.6) / lanes as f64;
        for (a, b) in cuts.iter() {
            let (a, b) = (*a + 7.5, *b - 7.5);
            if b - a < 8.0 {
                continue;
            }
            m.el(Kind::Road, "lane lines");
            for e in [-1.0, 1.0] {
                for k in 0..lanes + 1 {
                    let v = e * (median + 0.15 + k as f64 * lane);
                    if k == 0 || k == lanes {
                        let mat = if k == 0 { Mat::AmberLight } else { Mat::Whitewash };
                        let mat = if mat == Mat::AmberLight { Mat::Gold } else { mat };
                        strip(m, p, &r, mat, a, b, v - 0.07, v + 0.07, 0.01);
                    } else {
                        let mut s = a;
                        while s + 3.0 < b {
                            strip(m, p, &r, Mat::Whitewash, s, s + 3.0, v - 0.06, v + 0.06, 0.01);
                            s += 9.0;
                        }
                    }
                }
            }
            if median > 0.0 {
                m.el(Kind::Road, "median");
                let k = median - 0.6;
                strip(m, p, &r, Mat::Granite, a - 3.0, b + 3.0, -k, k, 0.16);
                strip(m, p, &r, Mat::Grass, a - 2.7, b + 2.7, -k + 0.2, k - 0.2, 0.17);
                for e in [-1.0, 1.0] {
                    let mut s = a - 3.0;
                    while s < b + 3.0 {
                        let (u, w) = if r.up { (p.at(r.pos + e * k, s), p.at(r.pos + e * k, s + 9.0)) } else { (p.at(s, r.pos + e * k), p.at(s + 9.0, r.pos + e * k)) };
                        let l = along(u, w);
                        m.block(Mat::Granite, &l, 0.0, l.l, -0.08, 0.08, 0.0, 0.17);
                        s += 9.0;
                    }
                }
                let mut s = a;
                while s < b && i != raised {
                    let q = if r.up { p.at(r.pos, s) } else { p.at(s, r.pos) };
                    m.tree(q.x, q.y, 0.1, rng.range(5.0, 8.0), if rng.chance(0.5) { 2 } else { 0 }, rng);
                    s += rng.range(8.0, 15.0);
                }
            }
            // Vehicles, packed towards the stop lines.
            for e in [-1.0, 1.0] {
                for k in 0..lanes {
                    let v = e * (median + 0.15 + (k as f64 + 0.5) * lane);
                    let mut s = rng.range(2.0, 24.0);
                    while s < b - a - 4.0 {
                        // Traffic keeps right: on a road along y the right
                        // hand side runs up, on one along x it runs back.
                        let ahead = (e > 0.0) == r.up;
                        let at = if ahead { b - s } else { a + s };
                        let q = if r.up { p.at(r.pos + v, at) } else { p.at(at, r.pos + v) };
                        let o = if r.up { p.at(r.pos + v, at + 1.0) } else { p.at(at + 1.0, r.pos + v) };
                        let f = if ahead { 1.0 } else { -1.0 };
                        traffic(m, p3(q.x, q.y, 0.0), p2((o.x - q.x) * f, (o.y - q.y) * f), rng);
                        s += if s < 26.0 && rng.chance(0.6) { rng.range(6.6, 9.0) } else { rng.range(16.0, 60.0) };
                    }
                }
                // Lamps on the pavement.
                let mut s = a + rng.range(0.0, 10.0);
                while s < b {
                    let v = e * (half + 0.7);
                    let q = if r.up { p.at(r.pos + v, s) } else { p.at(s, r.pos + v) };
                    let c = if r.up { p.at(r.pos, s) } else { p.at(s, r.pos) };
                    let d = max(dist2(q, c), 1e-9);
                    site::lamp(m, q, p2((c.x - q.x) / d, (c.y - q.y) / d), if r.w > 25.0 { 10.0 } else { 7.5 });
                    s += if r.w > 25.0 { 36.0 } else { 28.0 };
                }
            }
        }
        // Junctions belong to the road that runs through them.
        for (qi, q) in list.iter().enumerate() {
            m.el(Kind::Road, "crossing");
            let wide = q.half;
            for s in [q.s - wide - 3.4, q.s + wide + 3.4] {
                if s > r.lo + 3.0 && s < r.hi - 3.0 {
                    zebra(m, p, &r, s, -half + 0.3, half - 0.3);
                    let e = if s < q.s { -1.0 } else { 1.0 };
                    strip(m, p, &r, Mat::Whitewash, s + e * 3.0 - 0.2, s + e * 3.0 + 0.2, if (e < 0.0) == r.up { median + 0.1 } else { -half + 0.4 }, if (e < 0.0) == r.up { half - 0.4 } else { -median - 0.1 }, 0.012);
                }
            }
            let arm = Road { up: !r.up, pos: q.s, lo: 0.0, hi: 0.0, w: q.half * 2.0 };
            for (has, e) in [(q.low, -1.0), (q.high, 1.0)] {
                if has {
                    zebra(m, p, &arm, r.pos + e * (half + 3.4), -wide + 0.3, wide - 0.3);
                }
            }
            if r.w + q.half * 2.0 < 27.0 {
                continue;
            }
            // Signals on the far side of each arm, one phase for each road.
            let phase = (qi + i) % 2 == 0;
            let spots = [
                (half + 1.0, wide + 1.0, true, 1.0, true), (-half - 1.0, -wide - 1.0, true, -1.0, true),
                (half + 1.0, -wide - 1.0, false, 1.0, q.low), (-half - 1.0, wide + 1.0, false, -1.0, q.high),
            ];
            for (v, u, through, f, has) in spots.iter() {
                if !has {
                    continue;
                }
                // `through` signals face the traffic of this road.
                let f = if r.up || !*through { *f } else { -*f };
                let v = if r.up { *v } else { -*v };
                let u = if r.up { *u } else { -*u };
                let (at, to) = if r.up { (p.at(r.pos + v, q.s + u), if *through { p2(0.0, f) } else { p2(f, 0.0) }) } else { (p.at(q.s + u, r.pos + v), if *through { p2(-f, 0.0) } else { p2(0.0, -f) }) };
                let to = if r.up { to } else if *through { p2(-u / size(u), 0.0) } else { p2(0.0, v / size(v)) };
                let to = if r.up && *through { p2(0.0, u / size(u)) } else if r.up { p2(v / size(v), 0.0) } else { to };
                let reach = if *through { half - median } else { q.half - 0.8 };
                signal(m, at, to, limit(reach, 2.5, 11.0), if phase == *through { 0 } else { 2 });
            }
        }
    }
}

/// Trees in pits along the kerb of a lot.
fn verge(m: &mut Model, p: &Plan, r: [f64; 4], rng: &mut Rng) {
    let sort = if rng.chance(0.25) { 2 } else { 0 };
    for q in 0..4 {
        let l = if q % 2 == 0 { r[2] - r[0] } else { r[3] - r[1] };
        let n = (l / 9.5).floor() as usize;
        for i in 1..n {
            let u = l * i as f64 / n as f64;
            let c = match q {
                0 => p.at(r[0] + u, r[1] + 1.7),
                1 => p.at(r[2] - 1.7, r[1] + u),
                2 => p.at(r[0] + u, r[3] - 1.7),
                _ => p.at(r[0] + 1.7, r[1] + u),
            };
            if rng.chance(0.86) {
                m.tree(c.x, c.y, 0.12, rng.range(6.0, 9.5), sort, rng);
            }
        }
    }
}

fn stand(m: &mut Model, p: &Plan, x: f64, y: f64, a: f64) {
    let c = p.at(x, y);
    m.place(c.x, c.y, 0.15, p.turn(x, y) + a);
}

/// A block of small buildings, each as high as its owner could go, with
/// lanes between them no wider than a handcart.
fn urban_village(m: &mut Model, p: &Plan, r: [f64; 4], rng: &mut Rng) {
    let (w, d) = (r[2] - r[0] - 8.0, r[3] - r[1] - 8.0);
    let mut y = r[1] + 4.0;
    while y < r[1] + 4.0 + d - 8.0 {
        let deep = min(rng.range(9.0, 12.5), r[3] - 4.0 - y);
        let mut x = r[0] + 4.0;
        while x < r[0] + 4.0 + w - 7.0 {
            let wide = min(rng.range(8.5, 13.5), r[2] - 4.0 - x);
            if wide > 6.5 && deep > 6.5 && rng.chance(0.95) {
                stand(m, p, x + wide / 2.0, y + deep / 2.0, 0.0);
                m.tint = rng.range(-100.0, 100.0) as i8;
                walk_up(m, wide, deep, 5 + rng.below(5), rng);
            }
            x += wide + rng.range(1.0, 2.2);
        }
        y += deep + if rng.chance(0.4) { rng.range(3.5, 5.0) } else { rng.range(1.2, 2.2) };
    }
    m.tint = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// A tiled house of rented rooms: shops below, grilles, air conditioners,
/// drying clothes and water tanks.
fn walk_up(m: &mut Model, w: f64, d: f64, floors: usize, rng: &mut Rng) {
    let h = 3.0;
    let mat = [Mat::Tile, Mat::Plaster, Mat::Whitewash, Mat::Brick, Mat::Concrete, Mat::Tile][rng.below(6)];
    let (x, y) = (w / 2.0, d / 2.0);
    let jut = rng.range(0.4, 0.9);
    let top = 3.6 + (floors - 1) as f64 * h;
    m.el(Kind::Wall, "walls");
    m.cube(mat, -x + jut, -y + jut, 0.0, x - jut, y - jut, 3.6);
    m.cube(mat, -x, -y, 3.4, x, y, top);
    m.el(Kind::Window, "windows");
    let c = [p2(-x, -y), p2(x, -y), p2(x, y), p2(-x, y)];
    for q in 0..4 {
        let l = along(c[q], c[(q + 1) % 4]);
        let n = max(2.0, (l.l / 3.1).floor()) as usize;
        let ww = rng.range(1.1, 1.7);
        for f in 1..floors {
            let z = 3.6 + (f - 1) as f64 * h;
            for i in 0..n {
                let u = l.l * (i as f64 + 0.5) / n as f64;
                let (u0, u1, z0, z1) = (u - ww / 2.0, u + ww / 2.0, z + 0.85, z + 2.35);
                m.quad(Mat::Screen, l.at(u0, 0.015, z0), l.at(u1, 0.015, z0), l.at(u1, 0.015, z1), l.at(u0, 0.015, z1));
                if rng.chance(0.55) {
                    for (a, b, e, g) in [(u0, u1, z0 - 0.05, z0), (u0, u1, z1, z1 + 0.05), (u0 - 0.04, u0, z0, z1), (u1, u1 + 0.04, z0, z1), ((u0 + u1) / 2.0 - 0.02, (u0 + u1) / 2.0 + 0.02, z0, z1)] {
                        m.block(Mat::Steel, &l, a, b, 0.0, 0.3, e, g);
                    }
                }
                if rng.chance(0.6) {
                    m.block(Mat::Whitewash, &l, u1 + 0.18, u1 + 0.95, 0.04, 0.36, z + 0.25, z + 0.8);
                }
                if rng.chance(0.14) {
                    let k = [Mat::RedPaint, Mat::SignBlue, Mat::Linen, Mat::Blossom][rng.below(4)];
                    m.block(k, &l, u0, u0 + rng.range(0.4, 1.0), 0.5, 0.53, z + 1.0, z + 1.9);
                }
            }
        }
        // Shop fronts and signs.
        m.el(Kind::Ornament, "shop sign");
        let k = max(1.0, (l.l / 4.0).floor()) as usize;
        for i in 0..k {
            let (u0, u1) = (jut + 0.2 + (l.l - 2.0 * jut - 0.4) * i as f64 / k as f64, jut + (l.l - 2.0 * jut - 0.4) * (i + 1) as f64 / k as f64);
            let lit = [Mat::Lamp, Mat::Screen, Mat::Steel][rng.below(3)];
            m.quad(lit, l.at(u0, -jut + 0.02, 0.1), l.at(u1, -jut + 0.02, 0.1), l.at(u1, -jut + 0.02, 2.5), l.at(u0, -jut + 0.02, 2.5));
            let s = [Mat::RedPaint, Mat::SignBlue, Mat::Gold, Mat::GlazedTile, Mat::RedLight, Mat::Whitewash][rng.below(6)];
            m.block(s, &l, u0, u1, -jut, -jut + 0.22, 2.6, 3.3);
            if rng.chance(0.25) {
                m.block(s, &l, u1 - 0.12, u1, 0.0, rng.range(0.7, 1.2), 3.8, 3.8 + rng.range(1.6, 4.5));
            }
        }
        m.el(Kind::Window, "windows");
    }
    m.el(Kind::Roof, "roof");
    for q in 0..4 {
        let l = along(c[q], c[(q + 1) % 4]);
        m.block(mat, &l, 0.0, l.l, -0.15, 0.0, top, top + 0.95);
    }
    m.cube(mat, -x + 0.6, -1.4, top, -x + 3.4, 1.4, top + 2.6);
    for _ in 0..1 + rng.below(3) {
        let (a, b) = (rng.range(-x + 4.2, max(x - 1.4, -x + 4.3)), rng.range(-y + 1.4, y - 1.4));
        m.drum(Mat::Steel, a, b, 0.7, top + 0.8, top + 2.3, 12);
        m.cube(Mat::Concrete, a - 0.6, b - 0.6, top, a + 0.6, b + 0.6, top + 0.8);
    }
}

/// Trees over a lot wherever `free` allows.
fn grove(m: &mut Model, p: &Plan, r: [f64; 4], n: usize, gap: f64, free: &dyn Fn(f64, f64) -> bool, rng: &mut Rng) {
    let mut set: Vec<V2> = Vec::new();
    for _ in 0..n * 6 {
        if set.len() >= n {
            break;
        }
        let q = p2(rng.range(r[0] + 5.0, r[2] - 5.0), rng.range(r[1] + 5.0, r[3] - 5.0));
        let mut ok = free(q.x, q.y);
        for s in set.iter() {
            ok = ok && dist2(*s, q) > gap;
        }
        if ok {
            set.push(q);
            let c = p.at(q.x, q.y);
            m.tree(c.x, c.y, 0.15, rng.range(5.0, 11.0), if rng.chance(0.2) { 2 } else { 0 }, rng);
        }
    }
}

/// Fills one lot according to its use, and returns the height reached.
fn fill_lot(m: &mut Model, p: &Plan, r: [f64; 4], u: Use, near: f64, a: &Asks, rng: &mut Rng) -> f64 {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let inner = [r[0] + 4.5, r[1] + 4.5, r[2] - 4.5, r[3] - 4.5];
    let wish = tower::Wish { floors: 30, width: 34.0, homes: false, lock: moves::OPEN, reach: 1.0e9, podium: (0, 0.0, 0.0) };
    let mut top = 0.0;
    match u {
        Use::Tower => {
            m.el(Kind::Road, "plaza");
            patch(m, p, if rng.chance(0.5) { Mat::Granite } else { Mat::Limestone }, inner, 0.17);
            let from = crate::plaza::mark(m);
            let n = if min(w, d) > 78.0 && max(w, d) > 125.0 { 2 } else { 1 };
            for i in 0..n {
                let o = if n == 1 { 0.0 } else { (i as f64 - 0.5) * 0.48 };
                let (x, y) = if w > d { (cx + o * w, cy) } else { (cx, cy + o * d) };
                let floors = max(14.0, a.high as f64 * near * rng.range(0.62, 1.0)) as usize;
                let (hx, hy) = if n == 1 { (w / 2.0 - 11.0, d / 2.0 - 11.0) } else if w > d { (w / 4.0 - 7.0, d / 2.0 - 11.0) } else { (w / 2.0 - 11.0, d / 4.0 - 7.0) };
                let width = limit(30.0 + 0.22 * floors as f64 + rng.range(-3.0, 6.0), 28.0, min(hx, hy) * 1.75);
                stand(m, p, x, y, 0.0);
                m.tint = rng.range(-70.0, 70.0) as i8;
                let t = made(m, &tower::Wish { floors, width, reach: max(hx, hy) + 4.0, podium: (2 + rng.below(4), hx, hy), ..wish }, rng);
                top = max(top, t);
            }
            m.tint = 0;
            let to = crate::plaza::mark(m);
            crate::plaza::lay(m, p, r, &from, &to, 0.6, rng);
        }
        Use::Estate => {
            m.el(Kind::Terrain, "garden");
            patch(m, p, Mat::Grass, inner, 0.17);
            // As many slabs and points as keep an hour of sun between them.
            let floors = 18 + rng.below(16);
            let gap = 40.0;
            let (nx, ny) = (max(1.0, ((w - 16.0) / gap).floor()) as usize, max(1.0, ((d - 16.0) / gap).floor()) as usize);
            let look = rng.next();
            for i in 0..nx {
                for j in 0..ny {
                    let (x, y) = (r[0] + 8.0 + (w - 16.0) * (i as f64 + 0.5) / nx as f64, r[1] + 8.0 + (d - 16.0) * (j as f64 + 0.5) / ny as f64);
                    if (i + j) % 2 == 1 && nx * ny > 3 && rng.chance(0.5) {
                        continue;
                    }
                    stand(m, p, x, y, 0.0);
                    // One design for the estate, so one seed for every tower.
                    let mut same = Rng::new(look);
                    let t = made(m, &tower::Wish { floors: floors + rng.below(4), width: 23.0, homes: true, reach: 17.5, lock: moves::read("single", moves::OPEN), ..wish }, &mut same);
                    top = max(top, t);
                }
            }
            m.place(0.0, 0.0, 0.0, 0.0);
            grove(m, p, r, (w * d / 260.0) as usize, 5.0, &|x, y| {
                let u = (x - r[0] - 8.0) / (w - 16.0) * nx as f64;
                let v = (y - r[1] - 8.0) / (d - 16.0) * ny as f64;
                size(u - u.floor() - 0.5) * (w - 16.0) / nx as f64 > 13.5 || size(v - v.floor() - 0.5) * (d - 16.0) / ny as f64 > 13.5
            }, rng);
        }
        Use::Village => {
            urban_village(m, p, r, rng);
            top = 26.0;
        }
        Use::Mall | Use::Offices | Use::Middle => {
            m.el(Kind::Road, "forecourt");
            patch(m, p, Mat::Paving, inner, 0.17);
            let from = crate::plaza::mark(m);
            if u == Use::Mall {
                stand(m, p, cx, cy, 0.0);
                top = tower::podium(m, w / 2.0 - 10.0, d / 2.0 - 10.0, 4 + rng.below(3), true, rng);
            } else {
                // Slabs along the longer sides of the lot.
                let turn = d > w;
                let (long, deep) = if turn { (d, w) } else { (w, d) };
                let two = deep > 62.0;
                for s in if two { vec![-1.0, 1.0] } else { vec![0.0] } {
                    let o = s * (deep / 2.0 - 16.0);
                    stand(m, p, if turn { cx + o } else { cx }, if turn { cy } else { cy + o }, if turn { PI / 2.0 } else { 0.0 } + if s > 0.0 { PI } else { 0.0 });
                    m.tint = rng.range(-90.0, 90.0) as i8;
                    let st = invent(None, 7.5, rng.range(0.0, 0.4), rng);
                    let st = Style { cover: if let Cover::Gable(_, _) = st.cover { Cover::Mansard } else { Cover::Flat }, frame: false, screen: 0, balcony: if st.balcony == 2 { 2 } else { 0 }, ..st };
                    let prog = if u == Use::Offices { Program::Offices } else { [Program::Homes, Program::Hotel][rng.below(2)] };
                    let f = 4 + rng.below(if u == Use::Offices { 12 } else { 6 });
                    top = max(top, slab(m, &st, prog, min(long - 18.0, 84.0), f, rng));
                }
            }
            m.tint = 0;
            let to = crate::plaza::mark(m);
            crate::plaza::lay(m, p, r, &from, &to, 0.6, rng);
        }
        Use::Park => {
            m.el(Kind::Terrain, "park");
            patch(m, p, Mat::Grass, inner, 0.17);
            let (a0, b0) = (w * rng.range(0.16, 0.26), d * rng.range(0.16, 0.26));
            let (lx, ly) = (cx + rng.range(-0.12, 0.12) * w, cy + rng.range(-0.12, 0.12) * d);
            let k = [rng.range(0.0, TAU), rng.range(0.0, TAU)];
            let edge = |t: f64, e: f64| {
                let g = 1.0 + 0.2 * sin(2.0 * t + k[0]) + 0.13 * sin(3.0 * t + k[1]);
                p.at(lx + (a0 * g + e) * cos(t), ly + (b0 * g + e) * sin(t))
            };
            m.el(Kind::Terrain, "lake");
            let c = p.at(lx, ly);
            let n = 56;
            for i in 0..n {
                let (t0, t1) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
                let (u, v) = (edge(t0, 0.0), edge(t1, 0.0));
                m.tri(Mat::Water, p3(c.x, c.y, 0.2), p3(u.x, u.y, 0.2), p3(v.x, v.y, 0.2));
                for (e0, e1, mat, z) in [(0.0, 0.7, Mat::Stone, 0.26), (3.0, 5.6, Mat::Paving, 0.2)] {
                    let (a1, b1, c1, d1) = (edge(t0, e0), edge(t0, e1), edge(t1, e1), edge(t1, e0));
                    m.quad(mat, p3(a1.x, a1.y, z), p3(b1.x, b1.y, z), p3(c1.x, c1.y, z), p3(d1.x, d1.y, z));
                }
            }
            grove(m, p, r, (w * d / 130.0) as usize, 4.5, &|x, y| {
                let (u, v) = ((x - lx) / (a0 * 1.33 + 7.0), (y - ly) / (b0 * 1.33 + 7.0));
                u * u + v * v > 1.0
            }, rng);
            top = 10.0;
        }
        Use::School => {
            m.el(Kind::Road, "yard");
            patch(m, p, Mat::Paving, inner, 0.17);
            let turn = d > w;
            let (long, deep) = if turn { (d, w) } else { (w, d) };
            let a0 = if turn { PI / 2.0 } else { 0.0 };
            // The track, then the school beside it.
            let o = -deep / 2.0 + 27.0;
            stand(m, p, if turn { cx - o } else { cx }, if turn { cy } else { cy + o }, a0);
            m.el(Kind::Terrain, "running track");
            let (hl, rr) = (min(long / 2.0 - 32.0, 42.0), 16.0);
            for (e, mat, z) in [(6.5, Mat::RedPaint, 0.06), (0.0, Mat::Grass, 0.09)] {
                let mut ring: Vec<V2> = Vec::new();
                for i in 0..33 {
                    let t = -PI / 2.0 + PI * i as f64 / 32.0;
                    ring.push(p2(hl + (rr + e) * cos(t), (rr + e) * sin(t)));
                }
                for i in 0..33 {
                    let t = PI / 2.0 + PI * i as f64 / 32.0;
                    ring.push(p2(-hl + (rr + e) * cos(t), (rr + e) * sin(t)));
                }
                m.cap(mat, &ring, z, true);
            }
            if deep > 78.0 {
                let o = deep / 2.0 - 17.0;
                stand(m, p, if turn { cx - o } else { cx }, if turn { cy } else { cy + o }, a0 + PI);
                let st = invent(Some(Mat::Whitewash), 7.5, 0.0, rng);
                top = slab(m, &Style { cover: Cover::Flat, screen: 0, ..st }, Program::School, min(long - 20.0, 80.0), 4, rng);
            }
        }
    }
    m.tint = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
    top
}

/// Builds the city around whatever stands in the middle, and returns its
/// height. Rooms and checks inside its buildings are not kept.
pub fn build(m: &mut Model, a: &Asks, rng: &mut Rng) -> (f64, Plan) {
    let p = lay(a, rng);
    let ours = crate::plaza::mark(m);
    let was = (m.lod, m.leaves);
    m.lod = 1;
    m.leaves = 44;
    let (rooms, links, checks) = (m.spaces.len(), m.doors.len(), m.checks.len());
    let (elems, storeys) = (m.elems.len(), m.storeys.len());
    m.storey = 0;
    m.el(Kind::Road, "streets");
    patch(m, &p, Mat::Asphalt, [-a.x, -a.y, a.x, a.y], 0.0);
    // Each lot: a kerb, a pavement and rounded corners.
    for r in p.lots.iter() {
        m.el(Kind::Road, "pavement");
        let c = 5.0;
        let mut ring: Vec<V2> = Vec::new();
        for (k, (x, y)) in [(r[0] + c, r[1] + c), (r[2] - c, r[1] + c), (r[2] - c, r[3] - c), (r[0] + c, r[3] - c)].iter().enumerate() {
            for i in 0..6 {
                let t = PI + k as f64 * PI / 2.0 + i as f64 / 5.0 * PI / 2.0;
                ring.push(p2(x + c * cos(t), y + c * sin(t)));
            }
        }
        let mut long: Vec<V2> = Vec::new();
        for i in 0..ring.len() {
            let (u, v) = (ring[i], ring[(i + 1) % ring.len()]);
            let n = max(1.0, ceil(dist2(u, v) / 9.0)) as usize;
            for q in 0..n {
                let t = q as f64 / n as f64;
                long.push(p.at(lerp(u.x, v.x, t), lerp(u.y, v.y, t)));
            }
        }
        m.cap(Mat::Paving, &long, 0.15, true);
        for i in 0..long.len() {
            let l = along(long[i], long[(i + 1) % long.len()]);
            m.block(Mat::Granite, &l, 0.0, l.l, -0.16, 0.0, 0.0, 0.16);
        }
    }
    let raised = if a.flyover { 0 } else { 99999 };
    furnish_roads(m, &p, raised, rng);
    let mut top = 0.0;
    let mut count = [0; 8];
    let seed = rng.next();
    for r in p.lots.iter() {
        let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        if a.keep > 0.0 && r[0] < 0.0 && r[2] > 0.0 && r[1] < 0.0 && r[3] > 0.0 {
            // Everything built so far that is not street stands on this lot.
            let paving = [Mat::Granite, Mat::Limestone, Mat::Paving, Mat::Stone][rng.below(4)];
            m.el(Kind::Road, "plaza");
            patch(m, &p, paving, [r[0] + 4.5, r[1] + 4.5, r[2] - 4.5, r[3] - 4.5], 0.17);
            crate::plaza::lay(m, &p, *r, &vec![0; ours.len()], &ours, 1.0, rng);
            verge(m, &p, *r, rng);
            continue;
        }
        let far = root(cx * cx / (a.x * a.x) + cy * cy / (a.y * a.y));
        let near = limit(1.12 - 0.85 * far + 0.35 * (noise(cx * 0.008, cy * 0.008, seed) - 0.5), 0.1, 1.0);
        let dice = rng.unit();
        let (w, d) = (r[2] - r[0], r[3] - r[1]);
        let small = min(w, d) < 52.0;
        // Nothing tall between the camera and the building in the middle.
        let (ahead, aside) = (-(0.56 * cx + 0.82 * cy), 0.82 * cx - 0.56 * cy);
        let u = if a.keep > 0.0 && ahead > 0.0 && size(aside) < 95.0 {
            if dice < 0.45 { Use::Park } else if dice < 0.6 || small { Use::Middle } else if dice < 0.8 { Use::Mall } else { Use::Village }
        } else if near > 0.62 {
            if dice < 0.1 { Use::Park } else if dice < 0.2 { Use::Mall } else if small { Use::Offices } else { Use::Tower }
        } else if dice < a.old * 0.55 {
            Use::Village
        } else if dice < a.old * 0.55 + 0.1 {
            Use::Park
        } else if dice < a.old * 0.55 + 0.17 && max(w, d) > 110.0 && min(w, d) > 60.0 {
            Use::School
        } else if small {
            Use::Middle
        } else if near > 0.4 && dice > 0.72 {
            Use::Tower
        } else if dice > 0.4 || a.old > 0.4 {
            Use::Estate
        } else {
            Use::Middle
        };
        count[u as usize] += 1;
        if u != Use::Village {
            verge(m, &p, *r, rng);
        }
        top = max(top, fill_lot(m, &p, *r, u, near, a, rng));
        // The rooms of one building are dropped before the next.
        m.spaces.truncate(rooms);
        m.doors.truncate(links);
        m.checks.truncate(checks);
    }
    if a.flyover {
        flyovers(m, &p, a, rng);
    }
    if a.keep == 0.0 {
        m.focus = Some([-a.x * 0.8, -a.y * 0.8, 0.0, a.x * 0.8, a.y * 0.8, top]);
    }
    for (i, r) in p.roads.iter().enumerate() {
        if r.w > 28.0 && r.hi - r.lo > 150.0 && !(a.flyover && i < 3) || i == 1 && r.hi - r.lo > 190.0 {
            // Halfway along the longest stretch without a junction.
            let list = meets(&p, i);
            let mut best = (0.0, 0.0);
            let mut from = r.lo;
            for s in list.iter().map(|q| q.s).chain([r.hi]) {
                if s - from > best.0 {
                    best = (s - from, (s + from) / 2.0);
                }
                from = s;
            }
            if best.0 > 70.0 {
                footbridge(m, &p, r, best.1, rng);
            }
        }
    }
    skyline(m, a, rng);
    m.spots.truncate(0);
    m.lod = was.0;
    m.leaves = was.1;
    m.storey = 0;
    // The neighbours stand on the site. Their floors are not ours.
    m.storeys.truncate(storeys);
    for i in elems..m.elems.len() {
        m.elems[i].storey = 0;
    }
    for (n, name) in [(count[0], "Tower blocks"), (count[1], "Housing estates"), (count[2], "Old village blocks"), (count[4], "Parks")] {
        if n > 0 {
            m.fact(name, format!("{}", n));
        }
    }
    m.fact("Roads", format!("{}", p.roads.len()));
    (top, p)
}

/// The rest of the city, which thins out into the haze.
pub fn skyline(m: &mut Model, a: &Asks, rng: &mut Rng) {
    m.el(Kind::Wall, "city beyond");
    let seed = rng.next();
    let far = 1700.0;
    let step = 58.0;
    let n = (far / step) as i64;
    // Streets between the quarters, and what lies on the ground of each.
    m.place(0.0, 0.0, 0.0, 0.0);
    m.el(Kind::Road, "streets beyond");
    let wide = step * 3.0;
    let k = (far / wide) as i64;
    for i in -k..k + 1 {
        for j in -k..k + 1 {
            let (x, y) = (i as f64 * wide, j as f64 * wide);
            if root(x * x + y * y) > far {
                continue;
            }
            let t = [x + 11.0, y + 11.0, x + wide - 11.0, y + wide - 11.0];
            if t[2] > -a.x && t[0] < a.x && t[3] > -a.y && t[1] < a.y {
                continue;
            }
            m.quad(Mat::Asphalt, p3(x - 11.0, y - 11.0, 0.03), p3(x + wide - 11.0, y - 11.0, 0.03), p3(x + wide - 11.0, y + 11.0, 0.03), p3(x - 11.0, y + 11.0, 0.03));
            m.quad(Mat::Asphalt, p3(x - 11.0, y + 11.0, 0.03), p3(x + 11.0, y + 11.0, 0.03), p3(x + 11.0, y + wide - 11.0, 0.03), p3(x - 11.0, y + wide - 11.0, 0.03));
            let mat = [Mat::Paving, Mat::Concrete, Mat::Paving, Mat::Grass][rng.below(4)];
            m.quad(mat, p3(t[0], t[1], 0.1), p3(t[2], t[1], 0.1), p3(t[2], t[3], 0.1), p3(t[0], t[3], 0.1));
        }
    }
    m.el(Kind::Wall, "city beyond");
    for i in -n..n + 1 {
        for j in -n..n + 1 {
            let (x, y) = (i as f64 * step + rng.range(-14.0, 14.0), j as f64 * step + rng.range(-14.0, 14.0));
            let r = root(x * x + y * y);
            if size(x) < a.x + 40.0 && size(y) < a.y + 40.0 || r > far || i % 3 == 0 || j % 3 == 0 || rng.chance(0.05 + 0.25 * r / far) {
                continue;
            }
            // Centres of height, with low quarters between them.
            let k = noise(x * 0.0028, y * 0.0028, seed);
            let tall = max(0.0, k - 0.52) * 5.2;
            let ahead = -(0.56 * x + 0.82 * y) > 0.0;
            let h = if rng.chance(min(tall, 0.8)) && !ahead { rng.range(60.0, 110.0 + 130.0 * tall) } else { rng.range(9.0, 34.0) };
            let (w, d) = if h > 50.0 { (rng.range(11.0, 18.0), rng.range(11.0, 18.0)) } else { (rng.range(12.0, 24.0), rng.range(9.0, 20.0)) };
            let q = Frame { x, y, z: 0.0, c: 1.0, s: 0.0 };
            m.frame = q;
            m.tint = rng.range(-90.0, 90.0) as i8;
            let wall = [Mat::Whitewash, Mat::Concrete, Mat::Limestone, Mat::Plaster, Mat::Steel][rng.below(5)];
            if h > 50.0 {
                crate::metro::block(m, w, d, 0.0, h, if r < 900.0 { 8.0 } else { 16.0 }, rng);
            } else {
                m.cube(wall, -w, -d, 0.0, w, d, h);
                if r < 700.0 {
                    m.cube(Mat::DarkMetal, -w - 0.05, -d - 0.05, h * 0.32, w + 0.05, d + 0.05, h * 0.46);
                    m.cube(Mat::DarkMetal, -w - 0.05, -d - 0.05, h * 0.66, w + 0.05, d + 0.05, h * 0.8);
                }
            }
        }
    }
    m.tint = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// One viaduct along each main road at its own height, ramps to the ground,
/// and curved links between the two.
fn flyovers(m: &mut Model, p: &Plan, a: &Asks, rng: &mut Rng) {
    let (v, h) = (p.roads[0], p.roads[1]);
    let clear = |q: V2| -> bool {
        // Not in the carriageway of any crossing road.
        for r in p.roads.iter() {
            for s in [-1.0, 0.0, 1.0] {
                let c = if r.up { p.at(r.pos, limit(q.y, r.lo, r.hi)) } else { p.at(limit(q.x, r.lo, r.hi), r.pos) };
                let across = if r.up { q.x - c.x } else { q.y - c.y };
                let along_ = if r.up { q.y > r.lo && q.y < r.hi } else { q.x > r.lo && q.x < r.hi };
                let _ = s;
                if along_ && size(across) < r.w / 2.0 + 1.0 && size(across) > 2.6 {
                    return false;
                }
            }
        }
        true
    };
    let any = |_: V2| -> bool { true };
    let _ = any;
    let (z1, z2) = (7.6, 14.2);
    let line = |up: bool, pos: f64, from: f64, to: f64, z: f64, slope: f64| -> Vec<V3> {
        let n = (size(to - from) / 6.0) as usize;
        let mut out = Vec::new();
        for i in 0..n + 1 {
            let s = lerp(from, to, i as f64 / n as f64);
            let e = min(size(s - from), size(s - to));
            let k = limit(e * slope / z, 0.0, 1.0);
            let q = if up { p.at(pos, s) } else { p.at(s, pos) };
            out.push(p3(q.x, q.y, max(0.05, z * smooth(k))));
        }
        out
    };
    flyover(m, &line(true, v.pos, -a.y - 160.0, a.y + 160.0, z1, 0.05), 15.0, &clear, rng);
    flyover(m, &line(false, h.pos, -a.x - 260.0, a.x + 260.0, z2, 0.05), 15.0, &clear, rng);
    // Links: quarter turns from one deck to the other, outside the crossing.
    for q in 0..4 {
        let (sx, sy) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][q];
        if q % 2 == 1 && rng.chance(0.4) {
            continue;
        }
        let r = rng.range(62.0, 84.0);
        let side = 7.5 + 3.6;
        let mut out = Vec::new();
        // Leaves the lower deck, swings round the corner and climbs.
        let n = 34;
        for i in 0..n + 1 {
            let t = i as f64 / n as f64;
            // A quadratic turn between the two tangents.
            let a0 = p2(v.pos + sx * side, h.pos + sy * (r + 60.0));
            let a1 = p2(v.pos + sx * side, h.pos + sy * side);
            let a2 = p2(v.pos + sx * (r + 60.0), h.pos + sy * side);
            let k = |u: f64, w: f64, x: f64| (1.0 - t) * (1.0 - t) * u + 2.0 * t * (1.0 - t) * w + t * t * x;
            let g = p.at(k(a0.x, a1.x, a2.x), k(a0.y, a1.y, a2.y));
            out.push(p3(g.x, g.y, lerp(z1, z2, smooth(t))));
        }
        flyover(m, &out, 7.2, &clear, rng);
    }
}
