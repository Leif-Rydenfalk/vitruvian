//! A whole city, kilometres wide. A river crosses it, centres of height grow
//! where the seed puts them, and land use follows from the distance to them.
//! Buildings here have one surface with a pattern of glass and wall on it;
//! landmarks and river bridges come from the full engines.

use crate::arcology;
use crate::bridge;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::plaza;
use crate::shell::*;

const WALLS: [Mat; 9] = [Mat::Whitewash, Mat::Concrete, Mat::Limestone, Mat::Plaster, Mat::Steel, Mat::DarkMetal, Mat::Brick, Mat::Granite, Mat::Bronze];
/// Heights of the water, the streets and the blocks.
const WATER: f64 = 1.0;
const STREET: f64 = 2.2;
const LOT: f64 = 2.7;

struct Town {
    half: f64,
    seed: u64,
    wave: [f64; 6],
    river: [f64; 5],
    /// Place, reach and strength of each centre.
    hearts: Vec<(V2, f64, f64)>,
    high: f64,
}

impl Town {
    fn at(&self, x: f64, y: f64) -> V2 {
        let k = &self.wave;
        p2(x + k[0] * sin(y * k[1] + k[2]), y + k[3] * sin(x * k[4] + k[5]))
    }
    fn turn(&self, x: f64, y: f64) -> f64 {
        let k = &self.wave;
        (k[3] * k[4] * cos(x * k[4] + k[5]) - k[0] * k[1] * cos(y * k[1] + k[2])) / 2.0
    }
    /// The middle of the river at x.
    fn bank(&self, x: f64) -> f64 {
        let r = &self.river;
        r[0] + r[1] * sin(x * r[2] + r[3])
    }
    fn wet(&self, q: V2) -> f64 {
        let d = q.y - self.bank(q.x);
        (if d < 0.0 { -d } else { d }) - self.river[4]
    }
    /// How much the city wants to be built up here, 0 to about 1.
    fn pull(&self, q: V2) -> f64 {
        let mut s = 0.0;
        for h in self.hearts.iter() {
            let d = dist2(q, h.0) / h.1;
            s = max(s, h.2 * bell(d));
        }
        let e = root(q.x * q.x + q.y * q.y) / self.half;
        s + 0.24 * noise(q.x * 0.0016 + 40.0, q.y * 0.0016 + 40.0, self.seed) + 0.16 * (1.0 - e)
    }
    fn inside(&self, q: V2) -> bool {
        let e = root(q.x * q.x + q.y * q.y) / self.half;
        e < 0.8 + 0.34 * noise(q.x * 0.0011 + 80.0, q.y * 0.0011 + 80.0, self.seed + 3)
    }
}

/// A smooth hill of height 1 that dies out at about 2.5.
fn bell(d: f64) -> f64 {
    let q = 1.0 + d * d * 0.55;
    1.0 / (q * q * q)
}

fn split(r: [f64; 4], rank: usize, lots: &mut Vec<[f64; 4]>, roads: &mut Vec<(bool, f64, f64, f64, f64)>, rng: &mut Rng) {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if max(w, d) < 165.0 || max(w, d) < 230.0 && rng.chance(0.3) {
        lots.push(r);
        return;
    }
    let up = w > d;
    let road = [44.0, 34.0, 26.0, 18.0, 14.0][rank.min(8) / 2];
    let (lo, hi) = if up { (r[0], r[2]) } else { (r[1], r[3]) };
    let c = lerp(lo, hi, rng.range(0.42, 0.58));
    roads.push(if up { (true, c, r[1], r[3], road) } else { (false, c, r[0], r[2], road) });
    let h = road * 0.5;
    if up {
        split([r[0], r[1], c - h, r[3]], rank + 1, lots, roads, rng);
        split([c + h, r[1], r[2], r[3]], rank + 1, lots, roads, rng);
    } else {
        split([r[0], r[1], r[2], c - h], rank + 1, lots, roads, rng);
        split([r[0], c + h, r[2], r[3]], rank + 1, lots, roads, rng);
    }
}

/// A tower as one surface: a section, a profile and a turn, with one of five
/// patterns of glass and wall. `cell` is the height of a row.
pub fn block(m: &mut Model, w: f64, d: f64, z0: f64, h: f64, cell: f64, rng: &mut Rng) {
    let round = [0.0, 0.0, 0.0, 0.25, 0.6, 1.0][rng.below(6)];
    let sort = if h > 120.0 { rng.below(7) } else { 6 };
    let twist = if round > 0.1 && h > 110.0 && rng.chance(0.45) { rng.range(-1.7, 1.7) } else { 0.0 };
    let lobes = if round > 0.5 && rng.chance(0.4) { 3.0 } else { 0.0 };
    let n = max(2.0, min(48.0, h / cell)) as usize;
    let sides = if h / cell > 14.0 { 20 } else { 12 };
    let steps = 2.0 + rng.below(3) as f64;
    let shape = |t: f64| -> f64 {
        match sort {
            1 => 1.0 - 0.42 * t,
            2 => 0.82 + 0.3 * sin(PI * (0.12 + 0.78 * t)) - 0.3 * t * t,
            3 => 1.0 - 0.42 * (t * steps).floor() / steps,
            4 => 1.0 - 0.28 * sin(PI * t),
            _ => 1.0,
        }
    };
    let at = |i: usize, j: usize| -> V3 {
        let t = i as f64 / n as f64;
        let q = j as f64 / sides as f64 * 4.0;
        let (e, f) = (q.floor(), q - q.floor());
        let (x, y) = if e < 1.0 { (1.0, 2.0 * f - 1.0) } else if e < 2.0 { (1.0 - 2.0 * f, 1.0) } else if e < 3.0 { (-1.0, 1.0 - 2.0 * f) } else { (2.0 * f - 1.0, -1.0) };
        let l = root(x * x + y * y);
        let k = shape(t) * lerp(1.0, 1.12 / l, round) * if lobes > 0.0 { 1.0 + 0.1 * cos(lobes * j as f64 / sides as f64 * TAU) } else { 1.0 };
        let (c, s) = (cos(twist * t), sin(twist * t));
        let (x, y) = (x * k * w, y * k * d);
        p3(x * c - y * s, x * s + y * c, z0 + h * t)
    };
    let wall = WALLS[rng.below(9)];
    let glass = if rng.chance(0.75) { Mat::Glazing } else { Mat::DarkMetal };
    let pattern = rng.below(5);
    let mut under: Vec<V3> = (0..sides + 1).map(|j| at(0, j % sides)).collect();
    for i in 0..n {
        let over: Vec<V3> = (0..sides + 1).map(|j| at(i + 1, j % sides)).collect();
        for j in 0..sides {
            let (a, b, c, e) = (under[j], under[j + 1], over[j + 1], over[j]);
            let solid = match pattern {
                0 => 0.34,
                1 => 0.18,
                2 => if j % 2 == 0 { 1.0 } else { 0.0 },
                3 => if (i + j) % 4 == 0 || (i + sides - j) % 4 == 0 { 0.6 } else { 0.0 },
                _ => if i % 6 == 0 { 0.7 } else { 0.08 },
            };
            if solid >= 1.0 || solid <= 0.0 {
                m.quad(if solid > 0.0 { wall } else { glass }, a, b, c, e);
            } else {
                let (p, q) = (mix(a, e, solid), mix(b, c, solid));
                m.quad(wall, a, b, q, p);
                m.quad(glass, p, q, c, e);
            }
        }
        under = over;
    }
    let top = z0 + h;
    let ring: Vec<V2> = (0..sides).map(|j| p2(under[j].x, under[j].y)).collect();
    m.cap(if rng.chance(0.3) { Mat::Grass } else { Mat::Concrete }, &ring, top, true);
    let k = shape(1.0) * 0.5;
    if h > 60.0 {
        m.cube(wall, -w * k, -d * k, top, w * k, d * k, top + max(4.0, h * 0.03));
    }
    if h > 230.0 && rng.chance(0.6) {
        m.limb(Mat::Steel, p3(0.0, 0.0, top), p3(0.0, 0.0, top + h * rng.range(0.1, 0.26)), h * 0.006, h * 0.001, 6);
    }
}

/// Houses joined along a street, with a pitched or a flat roof.
fn terrace(m: &mut Model, x0: f64, y0: f64, x1: f64, y1: f64, h: f64, pitched: bool, rng: &mut Rng) {
    let wall = [Mat::Brick, Mat::Plaster, Mat::Limestone, Mat::Whitewash, Mat::Concrete, Mat::Plaster][rng.below(6)];
    m.tint = rng.range(-90.0, 90.0) as i8;
    m.cube(wall, x0, y0, LOT - 0.4, x1, y1, LOT + h);
    let floors = max(1.0, h / 3.6) as usize;
    for f in 0..floors {
        let z = LOT + 0.9 + 3.6 * f as f64;
        m.cube(Mat::Glazing, x0 - 0.07, y0 - 0.07, z, x1 + 0.07, y1 + 0.07, z + 1.55);
    }
    let z = LOT + h;
    if pitched {
        let roof = if rng.chance(0.7) { Mat::ClayTile } else { Mat::Slate };
        let (w, d) = (x1 - x0, y1 - y0);
        let k = min(w, d) * 0.5;
        let up = k * 0.7;
        let (a, b, c, e) = (p3(x0 - 0.4, y0 - 0.4, z), p3(x1 + 0.4, y0 - 0.4, z), p3(x1 + 0.4, y1 + 0.4, z), p3(x0 - 0.4, y1 + 0.4, z));
        let (p, q) = if w > d { (p3(x0 + k, (y0 + y1) * 0.5, z + up), p3(x1 - k, (y0 + y1) * 0.5, z + up)) } else { (p3((x0 + x1) * 0.5, y0 + k, z + up), p3((x0 + x1) * 0.5, y1 - k, z + up)) };
        if w > d {
            m.quad(roof, a, b, q, p);
            m.quad(roof, c, e, p, q);
            m.tri(roof, b, c, q);
            m.tri(roof, e, a, p);
        } else {
            m.quad(roof, b, c, q, p);
            m.quad(roof, e, a, p, q);
            m.tri(roof, a, b, p);
            m.tri(roof, c, e, q);
        }
    }
}

fn green(m: &mut Model, x: f64, y: f64, r: f64, rng: &mut Rng) {
    bush(m, p3(x, y, LOT - 0.3 + r * 0.3), r, rng);
}

/// Turns and moves everything built since a mark.
fn carry(m: &mut Model, from: &Vec<usize>, angle: f64, to: V3) {
    let (c, s) = (cos(angle), sin(angle));
    for b in 0..m.bufs.len() {
        let buf = &mut m.bufs[b];
        let mut i = from[b];
        while i + 2 < buf.pos.len() {
            let (x, y) = (buf.pos[i] as f64, buf.pos[i + 1] as f64);
            buf.pos[i] = (x * c - y * s + to.x) as f32;
            buf.pos[i + 1] = (x * s + y * c + to.y) as f32;
            buf.pos[i + 2] = (buf.pos[i + 2] as f64 + to.z) as f32;
            let k = i / 3 * 4;
            let (x, y) = (buf.nrm[k] as f64, buf.nrm[k + 1] as f64);
            buf.nrm[k] = limit(x * c - y * s, -127.0, 127.0) as i8;
            buf.nrm[k + 1] = limit(x * s + y * c, -127.0, 127.0) as i8;
            i += 3;
        }
    }
}

pub fn build(m: &mut Model, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    let half = wide * 0.5;
    let mut t = Town {
        half, high, seed: rng.next(),
        wave: [rng.range(50.0, 95.0), TAU / rng.range(2300.0, 3400.0), rng.range(0.0, TAU), rng.range(50.0, 95.0), TAU / rng.range(2300.0, 3400.0), rng.range(0.0, TAU)],
        river: [rng.range(-0.3, -0.05) * half, rng.range(0.09, 0.17) * half, TAU / (half * rng.range(1.3, 2.1)), rng.range(0.0, TAU), 85.0 + half * 0.02],
        hearts: Vec::new(),
    };
    let n = 3 + rng.below(3);
    for i in 0..n {
        let a = i as f64 * 2.399963 + rng.range(0.0, 1.2);
        let d = if i == 0 { 0.12 } else { rng.range(0.34, 0.6) } * half;
        t.hearts.push((p2(d * cos(a), d * sin(a) + if i == 0 { 0.16 * half } else { 0.0 }), half * rng.range(0.13, 0.2) * if i == 0 { 1.3 } else { 1.0 }, if i == 0 { 1.0 } else { rng.range(0.45, 0.8) }));
    }
    let (checks, facts) = (m.checks.len(), m.facts.len());
    let cell = 8.0 * max(1.0, wide / 4200.0);
    let mut lots = Vec::new();
    let mut roads = Vec::new();
    split([-half, -half, half, half], 0, &mut lots, &mut roads, rng);
    // The river, with a wall along each bank.
    m.place(0.0, 0.0, 0.0, 0.0);
    m.el(Kind::Terrain, "river");
    let k = (wide / 40.0) as usize;
    for i in 0..k {
        let (a, b) = (lerp(-half * 1.12, half * 1.12, i as f64 / k as f64), lerp(-half * 1.12, half * 1.12, (i + 1) as f64 / k as f64));
        let (p, q, r) = (t.bank(a), t.bank(b), t.river[4]);
        m.quad(Mat::Water, p3(a, p - r - 9.0, WATER), p3(b, q - r - 9.0, WATER), p3(b, q + r + 9.0, WATER), p3(a, p + r + 9.0, WATER));
        for e in [-1.0, 1.0] {
            m.bar(Mat::Limestone, p3(a, p + e * (r + 7.0), 1.6), p3(b, q + e * (r + 7.0), 1.6), 5.0, 3.2);
            // The walk beside it.
            let (y0, y1) = (p + e * (r + 24.0), q + e * (r + 24.0));
            m.bar(Mat::Paving, p3(a, y0, 1.4), p3(b, y1, 1.4), 32.0, 2.4);
            for s in 0..3 {
                let v = (s as f64 + 0.5) / 3.0;
                green(m, lerp(a, b, v), lerp(y0, y1, v) + e * 9.0, 4.6, rng);
            }
        }
    }
    // Two landmarks near the first and second heart, each on its own ground.
    let mut keep: Vec<(V2, f64)> = Vec::new();
    for i in 0..2 {
        let o = t.hearts[i].0;
        let r = half * 0.075;
        let q = p2(o.x + r * if i == 0 { -1.2 } else { 0.4 }, max(o.y, t.bank(o.x) + t.river[4] + r * 1.5));
        keep.push((q, r * 1.25));
    }
    let mut count = [0usize; 6];
    let mut top = 0.0;
    for r in lots.iter() {
        let mid = p2((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
        let c = t.at(mid.x, mid.y);
        let (w, d) = ((r[2] - r[0]) * 0.5, (r[3] - r[1]) * 0.5);
        let wet = t.wet(c);
        if wet < d + 34.0 || keep.iter().any(|k| dist2(k.0, c) < k.1 + max(w, d)) {
            continue;
        }
        let edge = !t.inside(c);
        let turn = t.turn(mid.x, mid.y);
        let ring = |out: f64| -> Vec<V2> {
            let c = [(r[0] - out, r[1] - out), (r[2] + out, r[1] - out), (r[2] + out, r[3] + out), (r[0] - out, r[3] + out)];
            let mut v = Vec::new();
            for i in 0..4 {
                for q in 0..3 {
                    let f = q as f64 / 3.0;
                    v.push(t.at(lerp(c[i].0, c[(i + 1) % 4].0, f), lerp(c[i].1, c[(i + 1) % 4].1, f)));
                }
            }
            v
        };
        m.place(0.0, 0.0, 0.0, 0.0);
        m.tint = 0;
        if edge {
            // Farmland, and woods.
            m.el(Kind::Terrain, "fields");
            m.tint = rng.range(-90.0, 90.0) as i8;
            m.cap([Mat::Crop, Mat::Grass, Mat::Grass][rng.below(3)], &ring(5.0), STREET - 0.6, true);
            m.place(c.x, c.y, -1.0, turn);
            if rng.chance(0.4) {
                for _ in 0..26 {
                    green(m, rng.range(-w, w), rng.range(-d, d), rng.range(3.0, 6.5), rng);
                }
            }
            continue;
        }
        m.el(Kind::Road, "streets");
        m.cap(Mat::Asphalt, &ring(23.0), STREET, true);
        let pull = t.pull(c);
        let dice = rng.unit();
        // Woods and water where the land dips, and a park here and there.
        let park = dice < 0.05 || noise(c.x * 0.0022 + 9.0, c.y * 0.0022 + 9.0, t.seed + 7) > 0.79;
        m.el(Kind::Road, "pavement");
        m.cap(if park || pull < 0.16 { Mat::Grass } else { Mat::Paving }, &ring(0.0), LOT, true);
        m.place(c.x, c.y, 0.0, turn);
        let (w, d) = (w - 5.0, d - 5.0);
        if park {
            count[0] += 1;
            m.el(Kind::Tree, "park");
            if rng.chance(0.4) {
                let q = min(w, d) * 0.5;
                m.drum(Mat::Water, rng.range(-0.2, 0.2) * w, 0.0, q, LOT - 0.2, LOT + 0.4, 24);
            }
            for i in 0..46 {
                let (x, y) = (rng.range(-w, w), rng.range(-d, d));
                if x * x / (w * w) + y * y / (d * d) > 0.34 || i % 5 == 0 {
                    green(m, x, y, rng.range(3.2, 6.4), rng);
                }
            }
            continue;
        }
        for i in 0..9 {
            // Trees along the kerb.
            let f = (i as f64 + 0.5) / 9.0 * 2.0 - 1.0;
            green(m, f * w, -d - 1.0, 3.0, rng);
            green(m, f * w, d + 1.0, 3.0, rng);
        }
        if pull > 0.48 {
            count[1] += 1;
            m.el(Kind::Wall, "towers");
            let n = if max(w, d) > 70.0 && rng.chance(0.7) { 2 } else { 1 };
            m.tint = rng.range(-90.0, 90.0) as i8;
            let deck = rng.range(12.0, 26.0);
            terrace(m, -w * 0.93, -d * 0.93, w * 0.93, d * 0.93, deck, false, rng);
            m.cube(Mat::Grass, -w * 0.86, -d * 0.86, LOT + deck - 0.2, w * 0.86, d * 0.86, LOT + deck + 0.4);
            for _ in 0..12 {
                bush(m, p3(rng.range(-0.8, 0.8) * w, rng.range(-0.8, 0.8) * d, LOT + deck + 0.4), rng.range(2.2, 4.2), rng);
            }
            for i in 0..n {
                let e = if n == 1 { 0.0 } else { i as f64 * 2.0 - 1.0 };
                let (x, y) = if w > d { (e * w * 0.45, 0.0) } else { (0.0, e * d * 0.45) };
                let h = max(70.0, t.high * limit(pull * pull * 1.15, 0.0, 1.05) * rng.range(0.42, 1.0));
                let q = min(rng.range(17.0, 27.0) * (1.0 + h / 900.0), min(w, d) * 0.6);
                let o = p2(c.x + x * cos(turn) - y * sin(turn), c.y + x * sin(turn) + y * cos(turn));
                m.place(o.x, o.y, 0.0, turn + if rng.chance(0.2) { PI * 0.25 } else { 0.0 });
                m.tint = rng.range(-90.0, 90.0) as i8;
                block(m, q, q * rng.range(0.7, 1.0), LOT + deck * 0.9, h, cell, rng);
                top = max(top, h + deck);
            }
        } else if pull > 0.33 {
            count[2] += 1;
            m.el(Kind::Wall, "apartment towers");
            let (a, b) = (max(1.0, w / 36.0) as usize, max(1.0, d / 40.0) as usize);
            let h = rng.range(34.0, 62.0) + 60.0 * (pull - 0.33);
            let twin = rng.next();
            for i in 0..a {
                for j in 0..b {
                    let (x, y) = (((i as f64 + 0.5) / a as f64 * 2.0 - 1.0) * w, ((j as f64 + 0.5) / b as f64 * 2.0 - 1.0) * d);
                    m.place(c.x + x * cos(turn) - y * sin(turn), c.y + x * sin(turn) + y * cos(turn), 0.0, turn);
                    // One estate is of one design.
                    block(m, min(20.0, w / a as f64 * 0.7), 8.0, LOT - 0.5, h, cell * 0.8, &mut Rng::new(twin));
                }
            }
            m.place(c.x, c.y, 0.0, turn);
        } else if pull > 0.16 {
            count[3] += 1;
            m.el(Kind::Wall, "street blocks");
            let pitched = noise(c.x * 0.001, c.y * 0.001, t.seed + 9) > 0.45;
            let e = 12.0;
            let gap = if rng.chance(0.3) { 9.0 } else { 0.0 };
            for q in [-1.0, 1.0] {
                let mut x = -w;
                while x < w - 12.0 {
                    let l = min(rng.range(20.0, 42.0), w - x);
                    let (a, b) = if q < 0.0 { (-d, -d + e) } else { (d - e, d) };
                    terrace(m, x, a, x + l, b, rng.range(13.0, 25.0), pitched, rng);
                    x += l;
                }
                let (a, b) = if q < 0.0 { (-w, -w + e) } else { (w - e, w) };
                terrace(m, a, -d + e + gap, b, d - e - gap, rng.range(13.0, 24.0), pitched, rng);
            }
            m.tint = 0;
            m.cube(Mat::Grass, -w + e + 1.0, -d + e + 1.0, LOT - 0.2, w - e - 1.0, d - e - 1.0, LOT + 0.35);
            for _ in 0..7 {
                green(m, rng.range(-0.55, 0.55) * w, rng.range(-0.55, 0.55) * d, rng.range(2.4, 4.6), rng);
            }
        } else {
            count[4] += 1;
            m.el(Kind::Wall, "houses");
            let a = max(1.0, w / 11.5) as usize;
            for q in [-1.0, 1.0] {
                for i in 0..a {
                    let x = ((i as f64 + 0.5) / a as f64 * 2.0 - 1.0) * w;
                    let y = q * (d - 11.0 + rng.range(-2.0, 2.0));
                    let (u, v) = (rng.range(4.2, 6.6), rng.range(3.6, 5.2));
                    terrace(m, x - u, y - v, x + u, y + v, rng.range(3.4, 6.6), rng.chance(0.85), rng);
                    if rng.chance(0.7) {
                        green(m, x + rng.range(-6.0, 6.0), q * rng.range(0.1, 0.7) * d, rng.range(2.0, 4.4), rng);
                    }
                }
            }
        }
        m.tint = 0;
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    // Cars on the wide roads.
    m.el(Kind::Furniture, "traffic");
    for r in roads.iter() {
        if r.4 < 26.0 {
            continue;
        }
        let mut s = r.2;
        while s < r.3 {
            s += rng.range(20.0, 90.0);
            let lane = [-0.3, -0.18, 0.18, 0.3][rng.below(4)] * r.4;
            let u = |s: f64| if r.0 { t.at(r.1 + lane, s) } else { t.at(s, r.1 + lane) };
            let (a, b) = (u(s), u(s + if rng.chance(0.12) { 11.0 } else { 4.4 }));
            if t.wet(a) < 40.0 || !t.inside(a) || s + 11.0 > r.3 {
                continue;
            }
            let mat = [Mat::Whitewash, Mat::DarkMetal, Mat::Steel, Mat::RedPaint, Mat::SignBlue][rng.below(5)];
            m.bar(mat, p3(a.x, a.y, STREET + 0.75), p3(b.x, b.y, STREET + 0.75), 1.9, 1.0);
            let (p, q) = (p2(lerp(a.x, b.x, 0.2), lerp(a.y, b.y, 0.2)), p2(lerp(a.x, b.x, 0.8), lerp(a.y, b.y, 0.8)));
            m.bar(Mat::Screen, p3(p.x, p.y, STREET + 1.5), p3(q.x, q.y, STREET + 1.5), 1.6, 0.7);
        }
    }
    // An elevated ring road.
    m.el(Kind::Bridge, "ring road");
    let q = half * 0.56;
    let at = |a: f64| p3(q * (1.0 + 0.07 * cos(3.0 * a + t.wave[2])) * cos(a), q * (1.0 + 0.07 * cos(3.0 * a + t.wave[2])) * sin(a), LOT + 13.0);
    let line = Spine::path(220, &|u| if u >= 1.0 { at(0.0) } else { at(u * TAU) });
    sweep(m, Mat::Concrete, &line, &|_| slab(-12.0, -1.8, 12.0, 0.0), 0);
    sweep(m, Mat::Asphalt, &line, &|_| slab(-11.0, 0.0, 11.0, 0.12), 0);
    let l = line.long();
    for i in 0..(l / 45.0) as usize {
        let a = line.point(i as f64 * 45.0, 0.0, -1.6);
        m.limb(Mat::Concrete, p3(a.x, a.y, 0.0), a, 1.6, 1.6, 6);
        let s = i as f64 * 45.0 + rng.range(0.0, 30.0);
        let v = if i % 2 == 0 { -5.0 } else { 5.0 };
        m.bar([Mat::Whitewash, Mat::RedPaint, Mat::DarkMetal, Mat::Steel][rng.below(4)], line.point(s, v, 0.9), line.point(min(s + 5.0, l), v, 0.9), 1.9, 1.4);
    }
    // Bridges from the full engine, each of its own design.
    let mut spans = 0;
    for f in [-0.72, -0.4, -0.08, 0.26, 0.62] {
        let x = (f + rng.range(-0.05, 0.05)) * half;
        let y = t.bank(x);
        let slope = t.river[1] * t.river[2] * cos(x * t.river[2] + t.river[3]);
        // Square to the bank.
        let turn = PI * 0.5 + slope / root(1.0 + slope * slope);
        let from = plaza::mark(m);
        let mut own = Rng::new(rng.next());
        bridge::span(m, "straight-line,road-deck", t.river[4] * 1.75, 13.0, &mut own, false);
        carry(m, &from, turn, p3(x, y, 0.8));
        spans += 1;
    }
    for (i, k) in keep.iter().enumerate() {
        let from = plaza::mark(m);
        let mut own = Rng::new(rng.next());
        let h = min(high * if i == 0 { 1.15 } else { 0.8 }, 900.0);
        let form = [["waisted", "mountain", "linked", "ziggurat"], ["hoop", "gate", "orb", "ring-deck"]][i][rng.below(4)];
        m.el(Kind::Road, "landmark ground");
        m.drum(Mat::Grass, 0.0, 0.0, k.1 * 1.12, 0.0, LOT, 64);
        m.drum(Mat::Paving, 0.0, 0.0, k.1 * 0.86, 0.0, LOT + 0.4, 64);
        for _ in 0..90 {
            let (a, d) = (own.range(0.0, TAU), k.1 * own.range(0.9, 1.08));
            green(m, d * cos(a), d * sin(a), own.range(3.0, 6.0), &mut own);
        }
        top = max(top, arcology::raise(m, &format!("{},closed,square-foot", form), k.1 * 1.25, h, &mut own, false));
        carry(m, &from, own.range(0.0, TAU), p3(k.0.x, k.0.y, 0.0));
    }
    m.checks.truncate(checks);
    m.facts.truncate(facts);
    m.tint = 0;
    m.fact("Size", format!("{} km across", (wide / 100.0) as i64 as f64 / 10.0));
    for (n, name) in [(count[1], "Blocks of towers"), (count[2], "Housing estates"), (count[3], "Street blocks"), (count[4], "Blocks of houses"), (count[0], "Parks"), (spans, "River bridges")] {
        m.fact(name, format!("{}", n));
    }
    m.fact("Streets", format!("{}", roads.len()));
    m.focus = Some([-half * 0.8, -half * 0.8, 0.0, half * 0.8, half * 0.8, top]);
    top
}
