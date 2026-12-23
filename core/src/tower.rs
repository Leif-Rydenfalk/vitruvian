//! Tall buildings designed by search. A gene says how the floor plate is
//! made up, how it swells, turns, steps and opens on the way up, and what
//! the skin does. Hundreds are drawn, measured against daylight, structure,
//! wind and the floor area asked for, and the best one is built.

use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// Limits set from outside. Anything left at `None` is up to the search.
#[derive(Clone, Copy)]
pub struct Wish {
    pub floors: usize,
    /// Side of a square with the wanted floor area.
    pub width: f64,
    /// Half size of the core.
    pub core: V2,
    pub homes: bool,
    pub sides: Option<usize>,
    pub twist: Option<f64>,
    pub taper: Option<f64>,
    pub wave: Option<f64>,
    pub grid: bool,
    /// Longest reach from the middle, or a large number.
    pub reach: f64,
    /// Storeys of a wide base, and half its size.
    pub podium: (usize, f64, f64),
}

#[derive(Clone)]
struct Tube {
    x: f64,
    y: f64,
    w: f64,
    d: f64,
    turn: f64,
    /// Doublings of the exponent: 1 an ellipse, 5 nearly a rectangle.
    square: u32,
    sides: usize,
    top: f64,
}

#[derive(Clone)]
struct Slot {
    a: f64,
    half: f64,
    t0: f64,
    t1: f64,
    deep: f64,
}

#[derive(Clone)]
pub struct Gene {
    tubes: Vec<Tube>,
    slots: Vec<Slot>,
    size: [f64; 6],
    twist: f64,
    ease: bool,
    waves: Vec<(f64, f64, f64, f64)>,
    lean: V2,
    /// Storeys to a step, or 0 for a smooth rise.
    tier: usize,
    scale: f64,
    core: V2,
    pub floors: usize,
    angles: Vec<f64>,
    base: Vec<Vec<f64>>,
    pub skin: Skin,
    pub crown: f64,
    pub slant: f64,
    pub mast: f64,
    way: f64,
}

/// What the wall between two floors is made of.
#[derive(Clone, Copy)]
pub struct Skin {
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
    pub grid: usize,
    pub belt: usize,
    pub line: bool,
    pub seed: u64,
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

impl Tube {
    /// Below 1 inside, above 1 outside.
    fn value(&self, p: V2) -> f64 {
        let (x, y) = (p.x - self.x, p.y - self.y);
        let (c, s) = (cos(self.turn), sin(self.turn));
        let (u, v) = (c * x + s * y, c * y - s * x);
        if self.sides > 2 && self.sides != 4 {
            // A polygon with softened corners.
            let mut sum = 0.0;
            for i in 0..self.sides {
                let a = (i as f64 + 0.5) / self.sides as f64 * TAU;
                let k = max(0.0, (u * cos(a) + v * sin(a)) / (self.w * cos(PI / self.sides as f64)));
                let mut q = k;
                for _ in 0..4 {
                    q = q * q;
                }
                sum += q;
            }
            return sum;
        }
        let (mut a, mut b) = (u / self.w, v / self.d);
        for _ in 0..self.square {
            a = a * a;
            b = b * b;
        }
        a + b
    }
    fn radius(&self, a: f64, far: f64) -> f64 {
        let (c, s) = (cos(a), sin(a));
        let n = 60;
        let mut hi = 0.0;
        for i in 0..n {
            let r = far * (1.0 - i as f64 / n as f64);
            if self.value(p2(r * c, r * s)) <= 1.0 {
                hi = r;
                break;
            }
        }
        if hi == 0.0 {
            return 0.0;
        }
        let (mut a0, mut a1) = (hi, hi + far / n as f64);
        for _ in 0..18 {
            let mid = (a0 + a1) / 2.0;
            if self.value(p2(mid * c, mid * s)) <= 1.0 { a0 = mid } else { a1 = mid }
        }
        a0
    }
}

/// The distance from the middle to the edge of the core along an angle.
fn to_core(core: V2, a: f64) -> f64 {
    let (c, s) = (size_of(cos(a)), size_of(sin(a)));
    min(if c > 1e-6 { core.x / c } else { 1.0e9 }, if s > 1e-6 { core.y / s } else { 1.0e9 })
}

impl Gene {
    fn turn(&self, t: f64) -> f64 {
        self.way + self.twist * if self.ease { smooth(t) } else { t }
    }
    fn swell(&self, t: f64) -> f64 {
        let x = limit(t, 0.0, 1.0) * 5.0;
        let i = min(x.floor(), 4.0) as usize;
        lerp(self.size[i], self.size[i + 1], smooth(x - i as f64))
    }
    fn share(&self, level: f64) -> f64 {
        let f = if self.tier > 0 { (level / self.tier as f64).floor() * self.tier as f64 } else { level };
        f / self.floors as f64
    }
    /// The edge of the floor plate at a level, anticlockwise.
    pub fn plate(&self, level: f64) -> Vec<V2> {
        let t = self.share(level);
        let real = level / self.floors as f64;
        let (k, turn) = (self.swell(t) * self.scale, self.turn(t));
        let mut out = Vec::new();
        for i in 0..self.angles.len() {
            let a = self.angles[i];
            let mut r = 0.0;
            for j in 0..self.tubes.len() {
                if j == 0 || real < self.tubes[j].top {
                    r = max(r, self.base[j][i]);
                }
            }
            let mut wave = 1.0;
            for (n, amp, phase, rise) in self.waves.iter() {
                wave += amp * sin(n * a + phase + rise * t);
            }
            r *= k * wave;
            let world = a + turn;
            let inner = to_core(self.core, world);
            for s in self.slots.iter() {
                let mut d = a - s.a;
                while d > PI {
                    d -= TAU;
                }
                while d < -PI {
                    d += TAU;
                }
                if size_of(d) < s.half && real >= s.t0 && real < s.t1 {
                    r = max(r * (1.0 - s.deep), inner + 2.6);
                }
            }
            r = max(r, inner + 2.2);
            out.push(p2(self.lean.x * t * t + r * cos(world), self.lean.y * t * t + r * sin(world)));
        }
        out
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

fn draw(w: &Wish, fine: usize, rng: &mut Rng) -> Gene {
    let core = w.core;
    let tall = w.floors as f64;
    let mut tubes: Vec<Tube> = Vec::new();
    let sides = w.sides.unwrap_or([4, 4, 4, 0, 0, 3, 5, 6, 8][rng.below(9)]);
    let long = if w.sides.is_some() { 1.0 } else { rng.range(1.0, 1.55) };
    let half = w.width / 2.0;
    let square = if sides == 0 { 1 + rng.below(2) as u32 } else { 2 + rng.below(4) as u32 };
    tubes.push(Tube { x: 0.0, y: 0.0, w: if sides > 4 || sides == 3 { half * 1.12 } else { half * root(long) }, d: half / root(long), turn: 0.0, square, sides, top: 1.0 });
    // More volumes around the first, each with a height of its own.
    if w.sides.is_none() && rng.chance(0.5) {
        let n = 1 + rng.below(4);
        let turn = if rng.chance(0.7) { 0.0 } else { rng.range(-0.5, 0.5) };
        for i in 0..n {
            let a = i as f64 / n as f64 * TAU + rng.range(-0.4, 0.4) + 0.4;
            let o = half * rng.range(0.35, 0.8);
            tubes.push(Tube {
                x: o * cos(a), y: o * sin(a), w: half * rng.range(0.42, 0.8), d: half * rng.range(0.42, 0.8), turn,
                square: if rng.chance(0.7) { square } else { 1 + rng.below(4) as u32 }, sides: 4, top: rng.range(0.12, 0.96),
            });
        }
        tubes[0].w *= 0.8;
        tubes[0].d *= 0.85;
    }
    let mut size = [1.0; 6];
    let fall = w.taper.unwrap_or(if rng.chance(0.6) { rng.range(0.1, 0.55) } else { rng.range(-0.06, 0.08) });
    let belly = if rng.chance(0.4) { rng.range(-0.1, 0.16) } else { 0.0 };
    for i in 0..6 {
        let t = i as f64 / 5.0;
        size[i] = 1.0 - fall * t + belly * sin(PI * t) + if rng.chance(0.25) { rng.range(-0.06, 0.06) } else { 0.0 };
    }
    let twist = w.twist.unwrap_or(if rng.chance(0.35) { rng.range(-1.9, 1.9) } else { 0.0 });
    let mut waves = Vec::new();
    let amp = w.wave.unwrap_or(if rng.chance(0.3) { rng.range(0.03, 0.13) } else { 0.0 });
    if amp > 0.0 {
        waves.push(((2 + rng.below(4)) as f64, amp, rng.range(0.0, TAU), rng.range(-5.0, 5.0)));
        if rng.chance(0.5) {
            waves.push(((2 + rng.below(3)) as f64, amp * 0.5, rng.range(0.0, TAU), rng.range(-7.0, 7.0)));
        }
    }
    let mut slots = Vec::new();
    if rng.chance(0.45) && twist == 0.0 || rng.chance(0.15) {
        let n = 1 + rng.below(4);
        let spin = rng.chance(0.5);
        let mut a = rng.range(0.0, TAU);
        for i in 0..n {
            let t0 = if spin { 0.12 + 0.75 * i as f64 / n as f64 } else { rng.range(0.1, 0.8) };
            slots.push(Slot { a, half: rng.range(0.16, 0.5), t0, t1: t0 + rng.range(0.05, 0.22), deep: rng.range(0.14, 0.34) });
            a += if spin { TAU / 4.0 } else { rng.range(0.8, 2.4) };
        }
    }
    let mut angles: Vec<f64> = Vec::new();
    for i in 0..fine {
        angles.push(i as f64 / fine as f64 * TAU);
    }
    let corner = |list: &mut Vec<f64>, a: f64| {
        let a = a - (a / TAU).floor() * TAU;
        // The nearest regular angle gives way to the corner.
        let i = (a / TAU * fine as f64 + 0.5) as usize % fine;
        list[i] = if i == 0 && a > PI { a - TAU } else { a };
    };
    for t in tubes.iter() {
        if t.sides == 4 && t.square > 2 {
            for (u, v) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let k = 1.0 - 0.7 / (1 << t.square) as f64;
                let (x, y) = (u * t.w * k, v * t.d * k);
                let (x, y) = (t.x + cos(t.turn) * x - sin(t.turn) * y, t.y + sin(t.turn) * x + cos(t.turn) * y);
                corner(&mut angles, turn_of(x, y));
            }
        } else if t.sides > 2 && t.sides != 4 {
            for i in 0..t.sides {
                corner(&mut angles, i as f64 / t.sides as f64 * TAU);
            }
        }
    }
    let mut base = Vec::new();
    for t in tubes.iter() {
        let mut row = Vec::new();
        for a in angles.iter() {
            row.push(t.radius(*a, half * 3.0));
        }
        base.push(row);
    }
    let stone = [Mat::Limestone, Mat::Whitewash, Mat::Steel, Mat::DarkMetal, Mat::Granite, Mat::Bronze, Mat::Concrete][rng.below(7)];
    let kind = rng.below(6);
    let skin = Skin {
        fin: if kind == 0 || kind == 3 { rng.range(0.2, 0.75) } else { 0.0 },
        shade: if kind == 1 { rng.range(0.25, 0.8) } else { 0.0 },
        solid: if kind == 2 || kind == 3 { rng.range(0.12, 0.42) } else { 0.08 },
        shut: if kind == 4 { (rng.range(0.1, 0.65), rng.range(0.0, 0.5)) } else { (0.0, 0.0) },
        balcony: if w.homes { rng.range(1.2, 2.4) } else if kind == 5 { rng.range(0.5, 1.4) } else { 0.0 },
        wavy: if rng.chance(0.6) { ((2 + rng.below(5)) as f64, rng.range(-9.0, 9.0)) } else { (0.0, 0.0) },
        mat: stone, fin_mat: [stone, Mat::Steel, Mat::Whitewash, Mat::Bronze][rng.below(4)],
        panel: rng.range(1.35, 1.8),
        grid: if w.grid || (tall > 30.0 && rng.chance(0.22)) { 3 + rng.below(6) } else { 0 },
        belt: if tall > 34.0 && rng.chance(0.7) { 14 + rng.below(12) } else { 999 },
        line: rng.chance(0.5), seed: rng.next(),
    };
    Gene {
        tubes, slots, size, twist, ease: rng.chance(0.5), waves,
        lean: if rng.chance(0.12) { p2(rng.range(-5.0, 5.0), rng.range(-5.0, 5.0)) } else { p2(0.0, 0.0) },
        tier: if w.twist.is_none() && rng.chance(0.3) { 4 + rng.below(10) } else { 0 },
        scale: 1.0, core, floors: w.floors, angles, base, skin,
        crown: if rng.chance(0.7) { rng.range(3.0, 6.0) + tall * rng.range(0.0, 0.22) } else { 1.4 },
        slant: if rng.chance(0.4) { rng.range(0.3, 0.95) } else { 0.0 },
        mast: if rng.chance(0.3) { tall * rng.range(0.4, 0.9) } else { 0.0 },
        way: 0.0,
    }
}

fn turn_of(x: f64, y: f64) -> f64 {
    // The angle by halving, as there is no inverse tangent here.
    let l = max(root(x * x + y * y), 1e-9);
    let (mut a, mut b) = (0.0, PI);
    for _ in 0..40 {
        let mid = (a + b) / 2.0;
        if cos(mid) > x / l { a = mid } else { b = mid }
    }
    if y < 0.0 { TAU - a } else { a }
}

/// How well a tower does: high is good.
fn judge(g: &Gene, w: &Wish) -> f64 {
    let mut score = 0.0;
    let high = w.floors as f64 * if w.homes { 3.3 } else { 4.0 };
    let n = 12;
    let mut sum = 0.0;
    let mut change = 0.0;
    let mut last: Vec<V2> = Vec::new();
    let mut wide = 1.0e9;
    for q in 0..n + 1 {
        let p = g.plate(g.floors as f64 * q as f64 / n as f64 * 0.999);
        let mut worst = 0.0;
        for (i, v) in p.iter().enumerate() {
            let r = root(v.x * v.x + v.y * v.y);
            let c = to_core(w.core, turn_of(v.x, v.y));
            // Desks and rooms sit within reach of daylight.
            let deep = r - c;
            let far = if w.homes { 11.0 } else { 14.0 };
            score -= max(0.0, deep - far) * 0.12 + max(0.0, 5.0 - deep) * 0.16;
            score -= max(0.0, r - w.reach) * 3.0;
            if !last.is_empty() {
                let d = dist2(*v, last[i]);
                worst = max(worst, d);
            }
            if q < 2 {
                wide = min(wide, 2.0 * r);
            }
        }
        // Floors that shift too fast hang their columns in the air.
        let each = worst / max(1.0, g.floors as f64 / n as f64);
        score -= max(0.0, each - 0.75) * 2.0;
        change += min(worst, 9.0);
        sum += area(&p);
        last = p;
    }
    let want = w.width * w.width * 0.92;
    let got = sum / (n + 1) as f64;
    score -= size_of(got / want - 1.0) * 14.0;
    // Slender towers need a shape that confuses the wind.
    let slim = high / wide;
    score -= max(0.0, slim - 9.0) * 1.5;
    let calm = g.size[5] / g.size[0];
    score += min(slim, 9.0) * (1.0 - calm) * 1.1;
    // Character: change on the way up, but in few moves.
    score += min(change * 0.17, 9.0);
    let mut moves = 0.0;
    for b in [g.tubes.len() > 1, !g.slots.is_empty(), g.twist != 0.0, !g.waves.is_empty(), g.tier > 0, g.skin.grid > 0, g.slant > 0.0] {
        moves += if b { 1.0 } else { 0.0 };
    }
    score += [0.0, 3.2, 4.4, 4.0, 1.5, -2.0, -6.0, -9.0][moves as usize];
    score
}

/// Designs a tower for the wish.
pub fn design(w: &Wish, fine: usize, tries: usize, rng: &mut Rng) -> Gene {
    let mut best: Option<(f64, Gene)> = None;
    for _ in 0..tries {
        let mut g = draw(w, fine, rng);
        // Scale to the floor area, keeping room around the core.
        let mut sum = 0.0;
        for q in 0..6 {
            sum += area(&g.plate(g.floors as f64 * q as f64 / 6.0));
        }
        g.scale = limit(root(w.width * w.width * 0.92 * 6.0 / max(sum, 1.0)), 0.6, 1.7);
        let s = judge(&g, w) + 2.2 * rng.unit();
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

fn dice(a: usize, b: usize, seed: u64) -> f64 {
    let mut r = Rng::new(seed ^ (a as u64 * 7919 + b as u64 * 104729 + 17));
    r.unit()
}

/// The way out of the plate at each point of its edge.
fn outward(p: &Vec<V2>) -> Vec<V2> {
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
            let shut = !belt && f > 0 && dice(i * 8 + q, f, s.seed) < lerp(s.shut.0, s.shut.1, t);
            let foot = if shut || belt { 1.0 } else if f == 0 { 0.02 } else { sp };
            m.quad(if belt && s.line { Mat::DarkMetal } else { s.mat }, at(t0, 0.0, 0.03), at(t1, 0.0, 0.03), at(t1, foot, 0.03), at(t0, foot, 0.03));
            if foot < 1.0 {
                m.quad(Mat::Glass, at(t0, foot, 0.0), at(t1, foot, 0.0), at(t1, 1.0, 0.0), at(t0, 1.0, 0.0));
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

/// Braces that run over many storeys, once round the tower.
pub fn braces(m: &mut Model, g: &Gene, z: f64, h: f64) {
    let k = g.skin.grid;
    if k == 0 {
        return;
    }
    m.el(Kind::Beam, "bracing");
    let n = g.angles.len();
    let bays = 12;
    let rows = g.floors / k;
    let at = |bay: f64, row: usize| -> V3 {
        let level = min((row * k) as f64, g.floors as f64 - 0.01);
        let p = g.plate(level);
        let x = bay / bays as f64 * n as f64;
        let i = x.floor();
        let (a, b) = (p[i as usize % n], p[(i as usize + 1) % n]);
        let q = p2(lerp(a.x, b.x, x - i), lerp(a.y, b.y, x - i));
        let l = max(root(q.x * q.x + q.y * q.y), 1e-9);
        p3(q.x * (1.0 + 0.3 / l), q.y * (1.0 + 0.3 / l), z + level * h)
    };
    let mat = if g.skin.mat == Mat::DarkMetal { Mat::Steel } else { Mat::Whitewash };
    for r in 0..rows {
        for b in 0..bays {
            let o = 0.5 * (r % 2) as f64;
            let (p, q, s) = (at(b as f64 + o, r), at(b as f64 + 0.5 + o, r + 1), at((b + bays) as f64 - 0.5 + o, r + 1));
            m.bar(mat, p, q, 0.45, 0.45);
            m.bar(mat, p, s, 0.45, 0.45);
        }
    }
}

/// The top: a screen that may be cut at a slant, plant and a mast.
pub fn crown(m: &mut Model, g: &Gene, z: f64) -> f64 {
    let p = g.plate(g.floors as f64 - 0.01);
    let n = p.len();
    m.el(Kind::Roof, "roof");
    m.prism(Mat::Concrete, &p, z - 0.05, z + 0.3);
    let mut far = 1.0;
    for q in p.iter() {
        far = max(far, root(q.x * q.x + q.y * q.y));
    }
    let a = g.angles[(g.skin.seed % n as u64) as usize];
    let rise = |q: V2| g.crown * (1.0 + g.slant * (q.x * cos(a) + q.y * sin(a)) / far);
    m.el(Kind::CurtainWall, "crown");
    for i in 0..n {
        let j = (i + 1) % n;
        let (u, v) = (p[i], p[j]);
        let (hu, hv) = (rise(u), rise(v));
        let k = 0.985;
        m.quad(Mat::Glass, p3(u.x, u.y, z), p3(v.x, v.y, z), p3(v.x, v.y, z + hv), p3(u.x, u.y, z + hu));
        let _ = k;
        m.bar(g.skin.fin_mat, p3(u.x, u.y, z), p3(u.x, u.y, z + hu), 0.16, 0.22);
        m.bar(if g.skin.line { Mat::Lamp } else { g.skin.fin_mat }, p3(u.x, u.y, z + hu), p3(v.x, v.y, z + hv), 0.2, 0.24);
        let mut y = 1.8;
        while y < min(hu, hv) && m.lod == 0 {
            m.bar(g.skin.fin_mat, p3(u.x, u.y, z + y), p3(v.x, v.y, z + y), 0.06, 0.1);
            y += 1.8;
        }
    }
    m.el(Kind::Roof, "plant room");
    let c = g.core;
    let q = g.lean;
    let low = max(3.0, g.crown * (1.0 - g.slant) * 0.8);
    m.cube(Mat::Steel, q.x - c.x * 0.8, q.y - c.y * 0.8, z + 0.3, q.x + c.x * 0.8, q.y + c.y * 0.8, z + min(low, 7.0));
    let mut top = z + g.crown * (1.0 + g.slant);
    if g.mast > 0.0 {
        m.el(Kind::Ornament, "mast");
        let b = z + min(low, 7.0);
        m.lathe(Mat::Steel, q.x, q.y, &[(0.9, b), (0.55, b + g.mast * 0.4), (0.25, b + g.mast * 0.7), (0.0, b + g.mast)], 10, 0.0, TAU, 2);
        m.drum(Mat::RedLight, q.x, q.y, 0.3, b + g.mast * 0.7, b + g.mast * 0.7 + 0.5, 8);
        top = max(top, b + g.mast);
    }
    top
}

/// A soft rectangle of the base, by the angles of the tower above.
pub fn foot(g: &Gene, x: f64, y: f64) -> Vec<V2> {
    let mut out = Vec::new();
    for a in g.angles.iter() {
        let a = a + g.turn(0.0);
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
pub fn podium(m: &mut Model, x: f64, y: f64, floors: usize, rng: &mut Rng) -> f64 {
    let half = min(x, y);
    let w = Wish { floors, width: half * 1.6, core: p2(2.0, 2.0), homes: false, sides: Some(0), twist: Some(0.0), taper: Some(0.0), wave: Some(rng.range(0.05, 0.14)), grid: false, reach: 1.0e9, podium: (0, 0.0, 0.0) };
    let mut g = draw(&w, if m.lod == 0 { 96 } else { 40 }, rng);
    g.tubes.truncate(1);
    g.slots.truncate(0);
    g.skin.balcony = rng.range(1.0, 3.2);
    g.skin.shut = (rng.range(0.2, 0.6), rng.range(0.2, 0.6));
    let h = 5.4;
    let plate = |f: f64| -> Vec<V2> {
        let mut p = foot(&g, x, y);
        for (i, q) in p.iter_mut().enumerate() {
            let mut k = 1.0;
            for (n, amp, phase, rise) in g.waves.iter() {
                k += amp * (sin(n * g.angles[i] + phase + rise * 0.16 * f) - 1.0);
            }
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
    m.grid(Mat::Glass, &rows, true, 0);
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
            let mut fits = true;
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
