//! Slides that thread through one another, and the big shapes in them.
//!
//! A real park does not set its slides side by side. It lets them wind over
//! and under one another round one tall stair, because the stair is what
//! costs money and the air is free. So a line here is laid piece by piece: a
//! bend, a coil, a drop, a loop, a cone. Each piece is tried against
//! everything that already stands, measured pipe to pipe, and a piece that
//! would touch is left out for another. Several lines are carried on at once
//! and the ones that turn, dive and cross most are kept. A line that is
//! blocked costs one piece and not the whole slide.
//!
//! In the big shapes the raft is free. Its path up the side of a cone or
//! round a bowl is not drawn, it is worked out: gravity, the push of the
//! wall, friction and drag, a hundred steps a second.

use crate::flume::{column_sized, Ending, Family, Kindly, Lim, HEAVY, LIGHT};
use crate::math::*;
use crate::model::*;
use crate::slides::{abs, Claim, Look, G};

/// The marks a point of a line can carry: an ordinary flume, a loop, or, from
/// a hundred on, the big shape of that number.
pub const LOOP: usize = 99;
pub const BIG: usize = 100;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// A cone on its side: in at the wide end, out at the narrow one.
    Cone,
    /// A trough so wide that the raft swings from wall to wall.
    Pipe,
    /// One great wall, up it and back.
    Wall,
    /// A dish with a hole in the middle.
    Bowl,
}

/// A big shape: where it is and what size.
#[derive(Clone)]
pub struct Big {
    pub form: Form,
    /// The points of the line that lie in it, first and last.
    pub from: usize,
    pub to: usize,
    /// Where the axis starts, its direction, and across and up from it.
    pub at: V3,
    pub ax: V3,
    pub lat: V3,
    pub up: V3,
    pub long: f64,
    pub r0: f64,
    pub r1: f64,
    /// Which side the rider goes up first.
    pub hand: f64,
}

impl Big {
    fn rad(&self, x: f64) -> f64 {
        lerp(self.r0, self.r1, limit(x / max(self.long, 0.1), 0.0, 1.0))
    }
    /// A point of the surface: so far along, so far round from the bottom.
    pub fn skin(&self, x: f64, phi: f64, out: f64) -> V3 {
        if self.form == Form::Bowl {
            let r = x;
            let h = self.r1 * (r / self.r0) * (r / self.r0);
            return add(self.at, p3(r * cos(phi), r * sin(phi), h - out));
        }
        let r = self.rad(x) + out;
        add(add(self.at, mul(self.ax, x)), add(mul(self.lat, r * sin(phi)), mul(self.up, -r * cos(phi))))
    }
    /// From where to where the wall goes round.
    fn span(&self) -> (f64, f64) {
        match self.form {
            Form::Cone => (-PI, PI),
            Form::Pipe => (-1.95, 1.95),
            _ => if self.hand > 0.0 { (-0.75, 2.0) } else { (-2.0, 0.75) },
        }
    }
    /// Balls that fill it, to keep other slides out.
    fn balls(&self) -> Vec<(V3, f64)> {
        let mut v = Vec::new();
        if self.form == Form::Bowl {
            for i in 0..12 {
                let a = i as f64 / 12.0 * TAU;
                v.push((add(self.at, p3(self.r0 * 0.72 * cos(a), self.r0 * 0.72 * sin(a), self.r1 * 0.6)), self.r0 * 0.3 + 0.9));
            }
            v.push((add(self.at, p3(0.0, 0.0, 1.2)), self.r0 * 0.5));
            return v;
        }
        let n = ceil(self.long / 2.0) as usize;
        for i in 0..=n {
            let x = self.long * i as f64 / n as f64;
            v.push((add(self.at, mul(self.ax, x)), self.rad(x) + 0.35));
        }
        v
    }
}

/// A line so far, and the riders on it.
#[derive(Clone)]
pub struct Line {
    pub at: Vec<V3>,
    pub bank: Vec<f64>,
    pub mark: Vec<usize>,
    pub big: Vec<Big>,
    pub loops: usize,
    pub passes: usize,
    /// The slide it joins, and on which side.
    pub dock: Option<(usize, f64)>,
    a: f64,
    c: f64,
    s: f64,
    vh: f64,
    vl: f64,
    fun: f64,
    next: usize,
    hand: f64,
    under: Option<u16>,
    value: f64,
    /// The lane it keeps to along the hall, or less than none.
    lane: i32,
}

/// What does not change on the way down.
pub struct Course<'a> {
    pub k: Kindly,
    pub lim: Lim,
    pub step: f64,
    pub end_z: f64,
    /// The deck that it lands on.
    pub floor: f64,
    /// Half the width over all lanes.
    pub half: f64,
    pub open: &'a dyn Fn(V3) -> bool,
    pub claim: &'a Claim,
    pub who: u16,
    /// Why big shapes were given up: no speed, no room on the way in, thrown
    /// off, wrong way out, in something's way; and loops: not level, too
    /// small, in something's way.
    pub why: std::cell::Cell<[usize; 8]>,
    /// What stopped the lines: who, how often, and how far out in all.
    pub hits: std::cell::RefCell<Vec<(u16, usize, f64)>>,
    pub docks: &'a [Dock],
    /// Places on the floor where a slide can come out, and which way.
    /// The place, the way out, and how many metres it comes in straight.
    pub pads: &'a [(V2, f64, f64)],
    /// How far a point is inside the hall at a height, so that a line can keep
    /// to a lane along its curve; and how far in the middle of it is.
    pub field: Option<&'a dyn Fn(V2, f64) -> f64>,
    pub deep: f64,
    /// In a narrow hall the line looks ahead and bends round what it sees.
    pub tight: bool,
}

fn add_one(mut v: [usize; 8], i: usize) -> [usize; 8] {
    v[i] += 1;
    v
}

/// How far a loop sinks in each metre of its length, and the share of it in
/// which the bend comes on, and goes off again.
const LOOP_SINK: f64 = 0.20;
const LOOP_RAMP: f64 = 0.45;

/// The end of a slide that stands already, wide enough for a second and a
/// third to come in beside it.
#[derive(Clone, Copy)]
pub struct Dock {
    pub e: V3,
    pub a: f64,
    /// Half the width of the first, and of the water it lands in.
    pub half: f64,
    pub water: f64,
    pub left: bool,
    pub right: bool,
}

/// The shortest way from one pose to another with bends of one radius, as
/// its length and the bend it begins with.
fn way(p: V2, a: f64, q: V2, b: f64, r: f64) -> Option<(f64, f64)> {
    let around = |x: f64| {
        let mut v = x % TAU;
        if v < 0.0 {
            v += TAU;
        }
        // A hair short of a whole turn is no turn at all.
        if v > TAU - 0.06 { 0.0 } else { v }
    };
    let mut best: Option<(f64, f64)> = None;
    for s1 in [1.0, -1.0] {
        for s2 in [1.0, -1.0] {
            let c1 = p2(p.x - sin(a) * r * s1, p.y + cos(a) * r * s1);
            let c2 = p2(q.x - sin(b) * r * s2, q.y + cos(b) * r * s2);
            let d = dist2(c1, c2);
            let th = angle(c2.y - c1.y, c2.x - c1.x);
            let (h, straight) = if s1 == s2 {
                (th, d)
            } else {
                if d < 2.0 * r + 0.01 {
                    continue;
                }
                let l = root(d * d - 4.0 * r * r);
                (th + s1 * angle(2.0 * r, l), l)
            };
            let one = around(s1 * (h - a)) * r;
            let two = around(s2 * (b - h)) * r;
            let all = one + straight + two;
            if best.map_or(true, |v| all < v.0) {
                let bend = if one > 0.4 { s1 / r } else if straight > 0.4 { 0.0 } else { s2 / r };
                best = Some((all, bend));
            }
        }
    }
    best
}

fn turned(d: V3) -> f64 {
    angle(d.y, d.x)
}

impl<'a> Course<'a> {
    fn mass(&self, one: f64) -> f64 {
        one * self.k.riders + self.k.craft
    }
    fn drag(&self, one: f64) -> f64 {
        self.k.drag * max(self.k.riders, 1.0) / self.mass(one)
    }
    fn cap(&self) -> f64 {
        self.lim.speed * 0.90
    }
    /// One step on. It is the same sum the older march does: how hard the
    /// line may bend at this speed, how steep it must be for the light rider
    /// to keep moving, and how steep it may be for the heavy one.
    fn go(&self, q: &mut Line, want: f64, slope: Option<f64>, rise: f64, tail: bool) {
        let (k, lim, step) = (&self.k, &self.lim, self.step);
        // The light rider keeps a pace worth having; only a drop may use the
        // whole of the speed that is allowed.
        let floor = max(lim.stop * 1.9, 3.1);
        let cap = if slope.is_some() || k.slope_top > 0.2 { self.cap() } else { min(self.cap(), 9.0) };
        let dc = step / max(5.5 * k.rad + 2.0, 3.0) / max(k.turn, 1.0) * 2.4;
        let ds = 0.040 * step;
        let (vh2, vl2) = (q.vh * q.vh, q.vl * q.vl);
        let flat = root(max(1.0 - q.s * q.s, 0.0));
        let hold = G * flat;
        let roof = lim.force * G;
        let by_force = root(max(roof * roof - hold * hold, 0.0)) / max(flat * vh2, 1e-6);
        let by_bank = (G * sin(lim.bank) + lim.side * G * cos(lim.bank)) / max(vh2, 1e-6);
        let by_spread = lim.side * G / max(flat * abs(vh2 - vl2) * 0.5, 1e-6);
        let roll = if k.closed() { lim.bank } else { min(lim.bank, k.open - PI * 0.5 + 0.18) };
        let by_roll = sin(roll) / max(cos(roll), 0.2) * G / max((vh2 + vl2) * 0.5, 1e-6);
        let c_max = min(min(min(by_force, by_bank), min(by_spread, by_roll)), 1.0 / (k.turn + self.half)) * 0.90;
        let want = if tail { 0.0 } else { want };
        q.c = limit(limit(want, -c_max, c_max), q.c - dc, q.c + dc);
        let force_h = root(hold * hold + (q.c * flat * vh2) * (q.c * flat * vh2));
        let force_l = root(hold * hold + (q.c * flat * vl2) * (q.c * flat * vl2));
        let (drag_h, drag_l) = (self.drag(HEAVY.mass), self.drag(LIGHT.mass));
        let reach = 4.0 * step;
        let need = (floor * floor * 1.3 - vl2) / (2.0 * reach);
        let lo = (k.mu * force_l + drag_l * vl2 + limit(need, -2.2, 5.0)) / G;
        let head = (cap * cap - vh2) / (2.0 * reach);
        let hi = (k.mu * force_h + drag_h * vh2 + limit(head, -5.0, 2.4)) / G;
        // Kept near the slow side of the window: height is what a slide
        // spends, and a slide that spends it slowly is a long one.
        let mut want_s = match slope {
            Some(w) => max(w, min(lo, hi)),
            None => max(lerp(min(lo, hi), max(lo, hi), 0.36), lo),
        };
        if rise > 0.0 {
            let spare = (vl2 - floor * floor * 1.35) / (2.0 * G);
            want_s = -min(rise, max(spare, 0.0) * 0.5 / max(step, 0.1));
        }
        if tail {
            want_s = min(want_s, if matches!(k.ending, Ending::Trough) { 0.028 } else { 0.055 });
        }
        let roof_s = max(k.slope_top * 1.12, slope.unwrap_or(0.0));
        let spare_up = max(lim.force * G * 0.90 - G * flat, 0.5);
        let ds_now = min(ds, spare_up / max(vh2, 1.0) * step);
        let was = q.s;
        let want_s = lerp(q.s, want_s, 0.40);
        q.s = limit(limit(want_s, -0.16, roof_s), q.s - ds_now * 1.8, q.s + ds_now);
        let kv = (q.s - was) / step;
        let flat = root(max(1.0 - q.s * q.s, 0.0));
        let n_need = max(G * flat - kv * vh2 / max(flat, 0.3), 0.35 * G);
        let roof_f = lim.force * G * 0.92;
        let room = root(max(roof_f * roof_f - n_need * n_need, 0.0)) / max(flat * vh2, 1e-6);
        q.c = limit(q.c, -room, room);
        q.a += q.c * step;
        let p = q.at[q.at.len() - 1];
        let down = min(q.s * step, max(p.z - self.end_z, 0.0));
        if down < q.s * step - 1e-9 {
            q.s = 0.0;
        }
        q.at.push(p3(p.x + flat * cos(q.a) * step, p.y + flat * sin(q.a) * step, p.z - down));
        let vm2 = (vh2 + vl2) * 0.5;
        q.bank.push(limit(angle(q.c * flat * vm2, max(G * flat, 0.4)), -lim.bank, lim.bank));
        q.mark.push(0);
        q.vh = root(max(vh2 + 2.0 * (G * q.s - k.mu * force_h - drag_h * vh2) * step, 0.0));
        q.vl = root(max(vl2 + 2.0 * (G * q.s - k.mu * force_l - drag_l * vl2) * step, 0.0));
    }
    /// The two riders over points that were laid some other way, pressed with
    /// `press` times their weight on the whole.
    fn coast(&self, q: &mut Line, from: usize, press: f64) {
        for i in from.max(1)..q.at.len() {
            let fall = q.at[i - 1].z - q.at[i].z;
            let d = len(sub(q.at[i], q.at[i - 1]));
            for (v, one) in [(&mut q.vh, HEAVY.mass), (&mut q.vl, LIGHT.mass)] {
                let v2 = *v * *v;
                *v = root(max(v2 + 2.0 * (G * fall - (self.k.mu * G * press + self.drag(one) * v2) * d), 0.0));
            }
        }
    }
    /// Is the last point clear of the building, of other slides and of the
    /// line itself?
    fn clear(&self, q: &Line) -> bool {
        let n = q.at.len();
        let p = q.at[n - 1];
        if !(self.open)(p) {
            return false;
        }
        let gap = max(self.k.stack(), if self.half > self.k.rad + 0.2 { self.half * 2.0 } else { 0.0 }) + self.step * 0.5 + 0.05;
        let skip = self.behind(gap);
        if n > skip + 1 {
            if self.meets(&q.at[..n - 1 - skip], p, gap) {
                return false;
            }
        }
        for b in q.big.iter() {
            if n > b.to + 6 {
                for (c, r) in b.balls() {
                    if b.form != Form::Bowl && len(sub(c, p)) < r + self.k.envelope() {
                        return false;
                    }
                }
            }
        }
        true
    }
    /// Whether a line comes nearer to a point than a gap. Its points lie a
    /// step apart, so where one is far away the next ones are passed over.
    fn meets(&self, at: &[V3], p: V3, gap: f64) -> bool {
        let mut i = 0;
        while i < at.len() {
            let d = sub(at[i], p);
            let d = dot(d, d);
            if d < gap * gap {
                return true;
            }
            i += 1 + if d > 4.0 * gap * gap { ((root(d) - gap) / (1.6 * self.step)) as usize } else { 0 };
        }
        false
    }
    /// How many points right behind it a line may be near to. A bundle of many
    /// lanes is wide, so it stays near its own last metres for longer.
    fn behind(&self, gap: f64) -> usize {
        (max(3.4 * (self.k.envelope() + self.lim.clear), 1.6 * gap) / self.step) as usize + 2
    }
    /// Notes what the line passes over or under, which is half the fun of it.
    fn notice(&self, q: &mut Line) {
        let p = q.at[q.at.len() - 1];
        let now = self.claim.passing(p, self.who);
        if now.is_some() && now != q.under {
            q.passes += 1;
            q.fun += if q.passes < 9 { 7.0 } else { 2.0 };
        }
        q.under = now;
    }
    /// The bend nearest to the one wanted that keeps clear for the next
    /// twelve metres; if none does, the one that keeps clear the longest.
    fn feel(&self, q: &Line, want: f64) -> f64 {
        let most = min(1.0 / (self.k.turn + self.half), 15.0 / max(q.vh * q.vh, 1.0)) * 0.9;
        let ease = 2.4 / max(5.5 * self.k.rad + 2.0, 3.0) / max(self.k.turn, 1.0);
        let n = q.at.len();
        let p = q.at[n - 1];
        let gap = max(self.k.stack(), if self.half > self.k.rad + 0.2 { self.half * 2.0 } else { 0.0 }) + self.step * 0.5 + 0.3;
        let skip = self.behind(gap);
        let look = |bend: f64| {
            let (mut x, mut y, mut a, mut c) = (p.x, p.y, q.a, q.c);
            for i in 1..=8 {
                c = limit(bend, c - ease * 1.5, c + ease * 1.5);
                a += c * 1.5;
                x += 1.5 * cos(a);
                y += 1.5 * sin(a);
                if i % 2 == 1 {
                    continue;
                }
                let o = p3(x, y, max(p.z - max(q.s, 0.0) * 1.5 * i as f64, self.end_z));
                if !(self.open)(o) {
                    return i;
                }
                if i % 4 == 0 && n > skip && self.meets(&q.at[..n - skip], o, gap) {
                    return i;
                }
            }
            9
        };
        let first = limit(want, -most, most);
        let mut best = (look(first), 0.0, want);
        if best.0 == 9 {
            return want;
        }
        for i in -3..=3 {
            let b = most * i as f64 / 3.0;
            let (far, off) = (look(b), abs(b - first));
            if far > best.0 || (far == best.0 && far == 9 && off < best.1) {
                best = (far, off, b);
            }
        }
        best.2
    }
    fn run(&self, q: &mut Line, long: f64, bend: f64, slope: Option<f64>, rise: f64) -> bool {
        let n = max(1.0, (long / self.step).floor()) as usize;
        for _ in 0..n {
            if q.at[q.at.len() - 1].z <= self.end_z + 0.01 {
                return true;
            }
            // A drop ends in time for the line to flatten before the heavy
            // rider is too fast.
            let ease = q.s * q.s / (2.0 * 0.072) * 2.0 * G;
            if slope.is_some() && q.vh * q.vh + ease > self.cap() * self.cap() {
                return true;
            }
            let a = q.a;
            let bend = if self.tight { self.feel(q, bend) } else { bend };
            self.go(q, bend, slope, rise, false);
            q.fun += abs(q.a - a) * 1.1;
            let ok = self.clear(q);
            if !ok || q.vl < self.lim.stop * 1.15 {
                let p = q.at[q.at.len() - 1];
                let by = if ok { 999 } else { self.claim.whose(p, self.k.envelope() + self.lim.clear, self.who) };
                let out = dist2(p2(p.x, p.y), p2(q.at[0].x, q.at[0].y));
                let mut h = self.hits.borrow_mut();
                match h.iter_mut().find(|x| x.0 == by) {
                    Some(x) => { x.1 += 1; x.2 += out; }
                    None => h.push((by, 1, out)),
                }
                return false;
            }
            self.notice(q);
        }
        true
    }
    /// Keeps to one lane along the curve of the hall: so far from its edge,
    /// and always the same way round, so that many slides wind down beside
    /// each other and over each other as the threads of one screw.
    fn follow(&self, q: &mut Line, long: f64) -> bool {
        let Some(f) = self.field else { return false };
        let band = 2.3 + 3.3 * q.lane as f64;
        let hand = if q.lane % 2 == 0 { 1.0 } else { -1.0 };
        let most = 0.9 / (self.k.turn + self.half);
        for _ in 0..max(1.0, (long / self.step).floor()) as usize {
            let p = q.at[q.at.len() - 1];
            if p.z <= self.end_z + 0.01 {
                return true;
            }
            let at = |x: f64, y: f64| f(p2(p.x + x, p.y + y), p.z);
            let (gx, gy) = (at(0.5, 0.0) - at(-0.5, 0.0), at(0.0, 0.5) - at(0.0, -0.5));
            let g = root(gx * gx + gy * gy);
            let bend = if g < 0.15 {
                hand * most
            } else {
                let (gx, gy) = (gx / g, gy / g);
                let e = limit((at(0.0, 0.0) - band) * 0.22, -1.1, 1.1);
                let want = angle(gx * hand - gy * e, -gy * hand - gx * e);
                let mut off = (want - q.a) % TAU;
                if off > PI {
                    off -= TAU;
                }
                if off < -PI {
                    off += TAU;
                }
                limit(off * 0.30, -most, most)
            };
            if !self.run(q, self.step, bend, None, 0.0) {
                return false;
            }
        }
        true
    }
    /// A drop, until the riders have the speed that what comes next needs.
    fn dive(&self, q: &mut Line, want: f64, steep: f64, bend: f64) -> bool {
        for _ in 0..40 {
            if if steep > 0.6 { q.vl } else { (q.vl + q.vh) * 0.5 } >= want {
                return true;
            }
            if q.at[q.at.len() - 1].z < self.end_z + 4.0 || q.vh > self.cap() || !self.run(q, self.step, bend, Some(steep), 0.0) {
                break;
            }
        }
        self.why.set(add_one(self.why.get(), 0));
        false
    }
    /// A loop leaned over on its side, as the trade builds them: the bend
    /// comes on slowly, so the rider is pressed down and never thrown.
    fn looping(&self, q: &mut Line, rng: &mut Rng) -> bool {
        // The way in falls one in five, as the loop does all the way round.
        for i in 0..24 {
            if !self.run(q, self.step, 0.0, Some(LOOP_SINK), 0.0) {
                return false;
            }
            if i > 2 && q.s < LOOP_SINK + 0.03 && abs(q.c) < 0.02 {
                break;
            }
        }
        if q.s > LOOP_SINK + 0.05 || abs(q.c) > 0.02 {
            self.why.set(add_one(self.why.get(), 5));
            return false;
        }
        // Worked out on its own beforehand: entered at 12 m/s, leaned over
        // 30 degrees, 3.5 m in radius at the tightest and sinking 0.2 m in
        // every metre, it presses the heavy rider with 2.4 g at the most and
        // takes the light one over the top at 2.9 m/s. Another speed is the
        // same loop in another size.
        let tilt = rng.range(0.42, 0.53);
        let vm2 = (q.vh * q.vh + q.vl * q.vl) * 0.5;
        let tight = 3.5 * q.vh * q.vh / 144.0;
        if tight < 2.7 || tight > 5.2 || q.vl < q.vh * 0.82 {
            self.why.set(add_one(self.why.get(), 6));
            return false;
        }
        let long = TAU * tight / (1.0 - LOOP_RAMP);
        let hand = q.hand;
        let from = q.at.len();
        let p = q.at[from - 1];
        let d = p3(cos(q.a), sin(q.a), 0.0);
        let side = p3(-sin(q.a) * hand, cos(q.a) * hand, 0.0);
        let up = add(mul(side, cos(tilt)), p3(0.0, 0.0, sin(tilt)));
        if p.z - LOOP_SINK * long - self.end_z < 1.5 {
            self.why.set(add_one(self.why.get(), 5));
            return false;
        }
        let n = ceil(long / self.step) as usize;
        let fine = 12;
        let (mut x, mut y, mut psi) = (0.0, 0.0, 0.0);
        for i in 0..n {
            for j in 0..fine {
                let t = (i as f64 + (j as f64 + 0.5) / fine as f64) / n as f64;
                let kap = min(min(t / LOOP_RAMP, (1.0 - t) / LOOP_RAMP), 1.0) / tight * long / (n as f64 * self.step);
                let e = self.step / fine as f64;
                x += cos(psi + kap * e * 0.5) * e;
                y += sin(psi + kap * e * 0.5) * e;
                psi += kap * e;
            }
            let at = add(add(p, mul(d, x)), add(mul(up, y), p3(0.0, 0.0, -LOOP_SINK * self.step * (i as f64 + 1.0))));
            q.at.push(at);
            q.mark.push(LOOP);
            q.bank.push(0.0);
            if !self.clear(q) {
                self.why.set(add_one(self.why.get(), 7));
                return false;
            }
            self.notice(q);
        }
        // The bank that puts the whole push square into the shell.
        let m = q.at.len();
        let mut v2 = vm2;
        for i in from..m {
            let (a, b) = (q.at[i - 1], q.at[if i + 1 < m { i + 1 } else { i }]);
            v2 = max(v2 + 2.0 * (G * (a.z - q.at[i].z) - (self.k.mu * G * 1.5 + self.drag(78.0) * v2) * self.step), 4.0);
            if i + 1 >= m {
                q.bank[i] = q.bank[i - 1] * 0.5;
                break;
            }
            let along = unit(sub(b, a));
            let bend = mul(sub(unit(sub(b, q.at[i])), unit(sub(q.at[i], a))), 1.0 / self.step);
            let left = unit(cross(p3(0.0, 0.0, 1.0), along));
            let high = cross(along, left);
            let push = add(mul(bend, v2), p3(0.0, 0.0, G));
            q.bank[i] = angle(dot(push, left), dot(push, high));
        }
        self.coast(q, from, 1.7);
        if q.vl < 3.0 {
            return false;
        }
        q.a = turned(sub(q.at[m - 1], q.at[m - 2]));
        q.s = LOOP_SINK;
        q.c = 0.0;
        q.loops += 1;
        q.fun += 45.0;
        true
    }
    /// A cone, a wide trough, a wall or a bowl. The path in it is worked out
    /// from the push of gravity and of the wall, and kept if it comes out
    /// where a flume can take it on.
    fn shape(&self, q: &mut Line, form: Form, rng: &mut Rng) -> bool {
        let mut level = 0;
        while level < 5 || (level < 20 && (q.s > 0.10 || abs(q.c) > 0.01)) {
            level += 1;
            if !self.run(q, self.step, 0.0, Some(0.085), 0.0) {
                self.why.set(add_one(self.why.get(), 1));
                return false;
            }
        }
        if abs(q.c) > 0.03 {
            self.why.set(add_one(self.why.get(), 1));
            return false;
        }
        let from = q.at.len();
        let p = q.at[from - 1];
        let hand = q.hand;
        let v0 = (q.vh + q.vl) * 0.5;
        let small = limit(self.k.rad / 0.8, 0.8, 1.45);
        let mut big;
        let mut v;
        if form == Form::Bowl {
            let r = rng.range(5.6, 7.6) * small;
            // As deep as the rider's speed asks for: a rider who goes round at
            // speed v climbs no higher than v * v / 2g, so a flatter dish
            // would send him over the rim.
            let deep = v0 * v0 / (2.0 * G) * rng.range(1.02, 1.18);
            if deep > r * 0.52 || deep < r * 0.2 {
                self.why.set(add_one(self.why.get(), 2));
                return false;
            }
            let side = p3(-sin(q.a) * hand, cos(q.a) * hand, 0.0);
            let c = add(p, mul(side, r * 0.90));
            big = Big {
                form, from, to: from, at: p3(c.x, c.y, p.z - deep * 0.81), ax: p3(0.0, 0.0, 1.0),
                lat: p3(1.0, 0.0, 0.0), up: p3(0.0, 1.0, 0.0), long: r, r0: r, r1: deep, hand,
            };
            v = p3(cos(q.a) * v0, sin(q.a) * v0, 0.0);
        } else {
            let (r0, r1, long, beta) = match form {
                Form::Cone => {
                    let r = rng.range(5.4, 7.8) * small;
                    (r, self.k.rad + rng.range(0.9, 1.5), r * rng.range(1.7, 2.5), rng.range(0.75, 1.15))
                }
                Form::Pipe => {
                    let r = rng.range(2.9, 4.0) * small;
                    (r, r, 60.0, rng.range(0.6, 0.95))
                }
                _ => {
                    let r = rng.range(3.8, 5.2) * small;
                    (r, r, 60.0, rng.range(0.95, 1.22))
                }
            };
            let b = q.a - hand * beta;
            let fall = limit(max(q.s, 0.05) / cos(beta), 0.06, 0.20);
            let slack = if form == Form::Cone { (r0 - r1) / long } else { 0.0 };
            let tilt = angle(slack, 1.0) + fall;
            let ax = p3(cos(b) * cos(tilt), sin(b) * cos(tilt), -sin(tilt));
            // Across, on the side the rider heads for first.
            let lat = p3(-sin(b), cos(b), 0.0);
            let up = cross(ax, lat);
            big = Big { form, from, to: from, at: add(p, mul(up, r0)), ax, lat, up, long, r0, r1, hand };
            let d = p3(cos(q.a) * root(1.0 - q.s * q.s), sin(q.a) * root(1.0 - q.s * q.s), -q.s);
            v = mul(d, v0);
        }
        // Which way is square to the surface, towards the rider.
        let square = |g: &Big, p: V3| -> (V3, V3, f64, f64) {
            let o = sub(p, g.at);
            if g.form == Form::Bowl {
                let r = max(root(o.x * o.x + o.y * o.y), 0.05);
                let rise = 2.0 * g.r1 * r / (g.r0 * g.r0);
                let n = unit(p3(-rise * o.x / r, -rise * o.y / r, 1.0));
                return (n, p3(p.x, p.y, g.at.z + g.r1 * r * r / (g.r0 * g.r0)), r, angle(o.y, o.x));
            }
            let x = dot(o, g.ax);
            let e = unit(sub(o, mul(g.ax, x)));
            let phi = angle(dot(e, g.lat), -dot(e, g.up));
            let lean = if g.form == Form::Cone { (g.r0 - g.r1) / g.long } else { 0.0 };
            let n = unit(mul(add(e, mul(g.ax, lean)), -1.0));
            let r = if g.form == Form::Cone { lerp(g.r0, g.r1, x / g.long) } else { g.r0 };
            (n, add(add(g.at, mul(g.ax, x)), mul(e, r)), x, phi)
        };
        let dt = 0.01;
        let drag = self.drag(78.0);
        let mut at = p;
        let (mut last, mut went) = (p, 0.0);
        let (mut push, mut phi_was, mut turns, mut most) = (G, 0.0, 0usize, 0.0f64);
        let want = match form {
            Form::Pipe => 2 + rng.below(3),
            _ => 1,
        };
        let mut free = 0;
        let mut out = false;
        for i in 0..1700 {
            let speed = len(v);
            if speed < 0.7 {
                self.why.set(add_one(self.why.get(), 2));
                return false;
            }
            let slow = mul(v, -(self.k.mu * push / speed + drag * speed));
            v = add(v, mul(add(slow, p3(0.0, 0.0, -G)), dt));
            let (_, on, _, _) = square(&big, add(at, mul(v, dt)));
            let (n, _, x, phi) = square(&big, on);
            let off = dot(v, n);
            v = sub(v, mul(n, off));
            push = lerp(push, max(-off / dt, 0.0), 0.2);
            free = if off > 0.0 { free + 1 } else { 0 };
            if free > 12 || push > 2.45 * G {
                self.why.set(add_one(self.why.get(), 2));
                return false;
            }
            went += len(sub(on, last));
            at = on;
            last = on;
            if went >= self.step {
                went -= self.step;
                q.at.push(at);
                q.mark.push(BIG + q.big.len());
                let m = q.at.len();
                let along = unit(sub(q.at[m - 1], q.at[m - 2]));
                let left = unit(cross(p3(0.0, 0.0, 1.0), along));
                q.bank.push(angle(dot(n, left), dot(n, cross(along, left))));
                if !(self.open)(at) {
                    return false;
                }
            }
            if form == Form::Bowl {
                if i > 60 && x > big.r0 * 0.97 {
                    return false;
                }
                // The drain of a bowl for rafts is some four metres across: a
                // light rider who is slow by then still gets there.
                if x < max(2.0, self.k.rad * 2.4) {
                    out = true;
                    break;
                }
                continue;
            }
            most = max(most, abs(phi));
            if x < -0.4 || (form != Form::Cone && most > 1.75) {
                return false;
            }
            let swung = i > 20 && phi * phi_was < 0.0;
            if swung {
                turns += 1;
            }
            phi_was = phi;
            if form == Form::Cone {
                if x >= big.long {
                    out = abs(phi) < 0.5 && turns > 0;
                    break;
                }
            } else if swung && turns >= want {
                big.long = x;
                out = x > 2.5 && most > if form == Form::Pipe { 0.55 } else { 0.62 };
                break;
            }
        }
        if !out || q.at.len() < from + 6 {
            self.why.set(add_one(self.why.get(), 3));
            return false;
        }
        big.to = q.at.len() - 1;
        // The shape itself needs room, not only the path in it.
        for (c, r) in big.balls() {
            if !self.claim.apart(c, r + 0.3, self.who) || (form != Form::Bowl && c.z - r < 0.6) {
                self.why.set(add_one(self.why.get(), 4));
                return false;
            }
            let near = self.k.envelope() + r;
            if from > 14 && q.at[..from - 14].iter().any(|o| len(sub(*o, c)) < near) {
                return false;
            }
        }
        let (a0, a1) = if form == Form::Bowl { (-PI, PI) } else { big.span() };
        for i in 0..=5 {
            for j in 0..=14 {
                let u = i as f64 / 5.0;
                let at = big.skin(if form == Form::Bowl { big.r0 * lerp(0.35, 1.0, u) } else { big.long * u }, lerp(a0, a1, j as f64 / 14.0), 0.3);
                if at.z < 0.8 || !self.claim.free(at, 0.4, self.who) {
                    self.why.set(add_one(self.why.get(), 4));
                    return false;
                }
            }
        }
        self.coast(q, from, 1.25);
        let m = q.at.len();
        let d = unit(sub(q.at[m - 1], q.at[m - 2]));
        q.a = turned(d);
        q.s = limit(-d.z, -0.1, 0.5);
        q.c = 0.0;
        let bowl = form == Form::Bowl;
        q.big.push(big);
        q.fun += 45.0;
        if bowl {
            // Down through the hole and out under the dish.
            let need = 2.0 * self.k.rad + 1.2;
            let z = q.at[m - 1].z;
            for _ in 0..14 {
                self.go(q, 0.0, Some(0.42), 0.0, false);
                if !(self.open)(q.at[q.at.len() - 1]) {
                    return false;
                }
                if z - q.at[q.at.len() - 1].z > need {
                    break;
                }
            }
        }
        q.vl > self.lim.stop * 1.2 && q.vh < self.cap() * 1.04
    }
    /// Steers in beside a slide that stands already, runs along it for the
    /// last metres and comes out into the same water.
    fn join(&self, from: &Line, i: usize, side: f64, r: f64) -> Option<Line> {
        let d = &self.docks[i];
        let off = d.half + self.half.max(self.k.envelope()) + self.lim.clear + 0.12;
        if off + self.half > d.water - 0.3 {
            return None;
        }
        let (c, s) = (cos(d.a), sin(d.a));
        let e = p2(d.e.x - s * off * side, d.e.y + c * off * side);
        let mut q = self.into(from, e, d.a, 15.0, r)?;
        q.dock = Some((i, side));
        q.fun += 40.0;
        Some(q)
    }
    /// Steers to a place on the floor that is known to be free, and comes out
    /// there pointing the way it should.
    fn into(&self, from: &Line, e: V2, a: f64, run_in: f64, r: f64) -> Option<Line> {
        let (c, s) = (cos(a), sin(a));
        let gate = p2(e.x - c * run_in, e.y - s * run_in);
        let mut q = from.clone();
        let mut on_line = false;
        for step in 0..150 {
            let p = q.at[q.at.len() - 1];
            let (u, v) = ((p.x - e.x) * c + (p.y - e.y) * s, -(p.x - e.x) * s + (p.y - e.y) * c);
            let mut off_by = (q.a - a) % TAU;
            if off_by > PI {
                off_by -= TAU;
            }
            if off_by < -PI {
                off_by += TAU;
            }
            if !on_line && abs(v) < 1.8 && abs(off_by) < 0.35 && u > -run_in - 3.0 && u < -run_in * 0.68 {
                on_line = true;
            }
            let (left, bend) = if on_line {
                (-u, limit(-(0.10 * v + 0.62 * off_by), -1.0 / r, 1.0 / r))
            } else {
                let w = way(p2(p.x, p.y), q.a, gate, a, r)?;
                (w.0 + run_in, w.1)
            };
            if on_line && u > -self.step * 0.5 {
                if abs(v) < 0.22 && abs(off_by) < 0.05 && p.z < self.end_z + 0.02 {
                    return Some(q);
                }
                return None;
            }
            let fall = (p.z - self.end_z) / max(left - 7.0, 1.0);
            if step == 0 && (fall < 0.035 || fall > max(self.k.slope_top, 0.2) * 1.05) {
                return None;
            }
            self.go(&mut q, bend, Some(limit(fall, 0.0, 0.30)), 0.0, false);
            if q.vl < self.lim.stop * 1.15 || q.vh > self.cap() || !self.clear(&q) {
                return None;
            }
            self.notice(&mut q);
        }
        None
    }
    /// Steers for a place to come out, for so many metres or until it is near.
    fn toward(&self, q: &mut Line, e: V2, a: f64, run_in: f64, r: f64, long: f64) -> bool {
        let gate = p2(e.x - cos(a) * run_in, e.y - sin(a) * run_in);
        for _ in 0..ceil(long / self.step) as usize {
            let p = q.at[q.at.len() - 1];
            let Some(w) = way(p2(p.x, p.y), q.a, gate, a, r) else { return true };
            if w.0 < 9.0 || p.z <= self.end_z + 2.0 {
                return true;
            }
            if !self.run(q, self.step, w.1, None, 0.0) {
                return false;
            }
        }
        true
    }
    /// The bank is eased, as a shell cannot twist from piece to piece.
    fn eased(&self, mut q: Line) -> Line {
        let asked = q.bank.clone();
        for _ in 0..4 {
            let was = q.bank.clone();
            for i in 1..was.len() - 1 {
                if q.mark[i - 1] + q.mark[i] + q.mark[i + 1] == 0 {
                    q.bank[i] = (was[i - 1] + 2.0 * was[i] + was[i + 1]) / 4.0;
                }
            }
        }
        for i in 0..asked.len() {
            q.bank[i] = limit(q.bank[i], asked[i] - 0.45, asked[i] + 0.45);
            if self.k.closed() && q.mark[i] == 0 {
                q.bank[i] *= 0.80;
            }
        }
        q
    }
    /// The way home: a last bend towards open floor, down to the ground, and
    /// a straight run into the water.
    fn home(&self, q: &Line, rng: &mut Rng) -> Option<Line> {
        let mut q = q.clone();
        let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let r = (self.k.turn + self.half) * rng.range(1.1, 2.2);
        let round = rng.range(0.0, 2.8);
        if !self.run(&mut q, r * round, hand / r, None, 0.0) {
            return None;
        }
        let mut n = 0;
        while q.at[q.at.len() - 1].z > self.end_z + 0.01 {
            n += 1;
            // The last three metres are steeper: the splash at the end is
            // what people stand and watch, and it carries the light rider in.
            let low = q.at[q.at.len() - 1].z - self.end_z < 3.2 && q.vh < min(self.cap(), 9.0) * 0.8;
            if n > 70 || !self.run(&mut q, self.step, 0.0, if low { Some(0.19) } else { None }, 0.0) {
                return None;
            }
        }
        let fall = min(q.at[0].z - self.end_z, 15.0);
        let tail = match self.k.ending {
            Ending::Trough => max(1.8 * fall, 14.0),
            Ending::Freefall => 3.0,
            _ => 4.0 + 3.2 * self.k.rad,
        };
        for i in 0..ceil(tail / self.step) as usize {
            if q.vl < self.lim.stop * 1.2 && ((i + 5) as f64) * self.step < tail {
                return None;
            }
            self.go(&mut q, 0.0, None, 0.0, true);
            if !self.clear(&q) {
                return None;
            }
        }
        let e = q.at[q.at.len() - 1];
        for i in 1..5 {
            for w in [-1.0, 0.0, 1.0] {
                let (d, o) = (2.2 * i as f64, w * (self.half + 1.3));
                if !self.claim.free(p3(e.x + cos(q.a) * d - sin(q.a) * o, e.y + sin(q.a) * d + cos(q.a) * o, self.floor + 1.0), 0.9, self.who) {
                    return None;
                }
            }
        }
        Some(self.eased(q))
    }
}

/// How many landings are tried from one place.
fn few_docks(n: usize) -> usize {
    if n < 6 { n } else { 6 }
}

/// The big shapes a family is known by, in the order the rider meets them.
fn wants(f: Family, fall: f64, rng: &mut Rng) -> Vec<Option<Form>> {
    let mut v = match f {
        Family::Funnel => vec![Some(Form::Cone)],
        Family::Tantrum => vec![Some(Form::Cone), Some(Form::Cone)],
        Family::Bowl | Family::Dropout | Family::Saucer => vec![Some(Form::Bowl)],
        Family::Boomerang => vec![Some(Form::Wall)],
        Family::Halfpipe => vec![Some(Form::Pipe)],
        Family::Loop => vec![None],
        Family::Raft if rng.chance(0.5) => vec![Some([Form::Cone, Form::Wall, Form::Pipe][rng.below(3)])],
        Family::Tube2 if rng.chance(0.35) => vec![Some(Form::Bowl)],
        _ => vec![],
    };
    // A high start has height for a second one.
    if fall > 24.0 {
        match f {
            Family::Loop => v.push(None),
            Family::Funnel => v.push(Some([Form::Wall, Form::Pipe][rng.below(2)])),
            Family::Boomerang => v.push(Some([Form::Cone, Form::Wall][rng.below(2)])),
            Family::Halfpipe => v.push(Some(Form::Wall)),
            _ => {}
        }
    }
    v
}

/// Lays lines from a start to the ground and gives back the ones that got
/// there, the best first.
pub fn thread(c: &Course, f: Family, from: V3, head: f64, lost: &mut Vec<String>, rng: &mut Rng) -> Vec<Line> {
    let mut seen: Vec<f64> = Vec::new();
    let list = wants(f, from.z - c.end_z, rng);
    let first = Line {
        at: vec![from], bank: vec![0.0], mark: vec![0], big: Vec::new(), loops: 0, passes: 0, dock: None,
        a: head, c: 0.0, s: max(c.k.slope * 0.8, c.k.mu * 1.7), vh: 1.6, vl: 1.6, fun: 0.0, next: 0, hand: 1.0, under: None, value: 0.0, lane: -1,
    };
    let mut beam = vec![first];
    let mut done: Vec<Line> = Vec::new();
    let steep = c.k.slope_top > 0.2 || matches!(f, Family::Zerog | Family::Coaster);
    let gap = c.k.stack() + c.step * 0.5;
    for round in 0..44 {
        if beam.is_empty() || done.len() >= 9 {
            break;
        }
        seen.push(beam.iter().fold(1.0e6, |a: f64, q| min(a, q.at[q.at.len() - 1].z)));
        let mut young: Vec<Line> = Vec::new();
        for q in beam.iter() {
            let left = q.at[q.at.len() - 1].z - c.end_z;
            if left < 14.0 && !c.docks.is_empty() && !matches!(c.k.ending, Ending::Trough | Ending::Freefall) {
                c.claim.dock.set(true);
                let i = rng.below(c.docks.len());
                for j in 0..few_docks(c.docks.len()) {
                    let n = (i + j) % c.docks.len();
                    for (side, open) in [(1.0, c.docks[n].left), (-1.0, c.docks[n].right)] {
                        if open {
                            if let Some(h) = c.join(q, n, side, (c.k.turn + c.half) * rng.range(1.08, 1.5)) {
                                done.push(c.eased(h));
                            }
                        }
                    }
                }
                c.claim.dock.set(false);
            }
            if left < 15.0 && !c.pads.is_empty() && !matches!(c.k.ending, Ending::Trough | Ending::Freefall) {
                // Every place it could come out is tried: most are ruled out by
                // the first step, for they lie too near or too far for the fall.
                let i = rng.below(c.pads.len());
                for j in 0..c.pads.len() {
                    let p = c.pads[(i + j) % c.pads.len()];
                    if let Some(h) = c.into(q, p.0, p.1, p.2, (c.k.turn + c.half) * rng.range(1.08, 1.5)) {
                        done.push(c.eased(h));
                        break;
                    }
                }
            }
            if left < 7.0 {
                // Where the ways out are known a blind try is seldom better.
                for _ in 0..if c.pads.is_empty() { 5 } else { 2 } {
                    if let Some(h) = c.home(q, rng) {
                        done.push(h);
                        break;
                    }
                }
            }
            if left < 1.6 {
                continue;
            }
            let mut born = 0;
            for _ in 0..if round < 6 { 22 } else { 11 } {
                if born >= 3 {
                    break;
                }
                let mut n = q.clone();
                if rng.chance(0.55) {
                    n.hand = -n.hand;
                }
                let r = max((c.k.turn + c.half) * (1.12 + 2.0 * rng.unit() * rng.unit()), 0.0);
                let due = q.next < list.len() && round > 0 && left > if list[q.next].is_some() { 7.0 } else { 10.0 };
                // Straight down, or down in a bend round what is in the way.
                let veer = [0.0, 0.35, 0.6][rng.below(3)] * n.hand / r;
                // Close to the tower the air is full, so half of the lines first
                // get away from it by other moves.
                let good = if due && rng.chance(if round < 4 { 0.45 } else { 0.7 }) {
                    let ok = match list[q.next] {
                        Some(form) => {
                            // A wall is only climbed by who comes fast.
                            let want = match form {
                                Form::Wall => rng.range(7.6, 9.2),
                                Form::Pipe => rng.range(6.8, 8.4),
                                Form::Bowl => rng.range(5.9, 7.2),
                                _ => rng.range(4.6, 6.4),
                            };
                            c.dive(&mut n, want, if form == Form::Wall { rng.range(0.42, 0.6) } else { rng.range(0.32, 0.58) }, veer) && c.shape(&mut n, form, rng)
                        }
                        None => c.dive(&mut n, rng.range(9.8, 11.4), rng.range(0.62, 0.80), veer) && c.looping(&mut n, rng),
                    };
                    n.next += 1;
                    ok
                } else if !c.pads.is_empty() && left < 26.0 && rng.chance(0.35) {
                    let p = c.pads[rng.below(c.pads.len())];
                    c.toward(&mut n, p.0, p.1, p.2, r, rng.range(6.0, 26.0))
                } else if c.field.is_some() && rng.chance(0.62) {
                    let lanes = max((c.deep - 2.3 - c.k.turn * 1.1 - c.half) / 3.3, 0.0) as usize + 1;
                    if n.lane < 0 || rng.chance(0.3) {
                        n.lane = rng.below(lanes) as i32;
                    }
                    c.follow(&mut n, rng.range(9.0, 34.0))
                } else {
                    match rng.below(if round == 0 { 3 } else { 12 }) {
                        0 | 1 => {
                            let l = rng.range(4.0, 11.0);
                            c.run(&mut n, l, 0.0, None, 0.0)
                        }
                        2 | 3 | 4 => {
                            let t = rng.range(0.5, 2.4);
                            let bend = n.hand / r;
                            c.run(&mut n, t * r, bend, None, 0.0)
                        }
                        5 | 6 | 7 => {
                            // One way and then the other.
                            let (t, u) = (rng.range(0.6, 1.9), rng.range(0.6, 1.9));
                            let bend = n.hand / r;
                            n.hand = -n.hand;
                            c.run(&mut n, t * r, bend, None, 0.0) && c.run(&mut n, u * r, -bend, None, 0.0)
                        }
                        8 | 9 => {
                            // A coil, wide enough that a rider's head passes
                            // under the turn above.
                            let r = max(r, gap / 0.50);
                            let t = rng.range(1.0, 2.6) * TAU;
                            let bend = n.hand / r;
                            c.run(&mut n, t * r, bend, None, 0.0)
                        }
                        10 => {
                            let s = if steep { rng.range(0.3, 0.6) } else { rng.range(0.18, 0.30) };
                            n.fun += 5.0;
                            c.run(&mut n, rng.range(6.0, 18.0), 0.0, Some(s), 0.0)
                        }
                        _ => {
                            // Down and up again.
                            n.fun += 7.0;
                            c.run(&mut n, 14.0, 0.0, Some(0.30), 0.0) && c.run(&mut n, rng.range(6.0, 12.0), 0.0, None, 0.12) && c.run(&mut n, 5.0, 0.0, None, 0.0)
                        }
                    }
                };
                if good {
                    let p = n.at[n.at.len() - 1];
                    n.value = n.fun + 1.3 * p.z + rng.range(0.0, 9.0);
                    young.push(n);
                    born += 1;
                }
            }
        }
        young.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());
        young.truncate(12);
        beam = young;
    }
    if done.is_empty() || (!list.is_empty() && done.iter().all(|q| q.big.len() + q.loops == 0)) {
        let low = seen.iter().fold(from.z, |a: f64, b| min(a, *b));
        let mut h = c.hits.borrow().clone();
        h.sort_by(|a, b| b.1.cmp(&a.1));
        let by: Vec<String> = h.iter().take(3).map(|x| format!("{} x{} at {:.0} m", x.0, x.1, x.2 / x.1 as f64)).collect();
        lost.push(format!("{:?} from {:.0} m: {} rounds, down to {:.0} m, shapes {:?}, stopped by {}", f, from.z, seen.len(), low, c.why.get(), by.join(" and ")));
    }
    let worth = |q: &Line| q.fun - 40.0 * (list.len() as f64 - (q.big.len() + q.loops) as f64);
    done.sort_by(|a, b| worth(b).partial_cmp(&worth(a)).unwrap());
    done
}

// ------------------------------------------------------- the big shapes, built

/// Draws a big shape: panels in two colours, a flange round every ring, and
/// the steel that carries it. Gives back how many of its rings found no place
/// to stand.
pub fn build(m: &mut Model, b: &Big, line: &Vec<V3>, rad: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> usize {
    let main = lk.shell[0];
    let other = if lk.shell.len() > 1 { lk.shell[1] } else { Mat::ShellWhite };
    let name = match b.form {
        Form::Cone => "cone",
        Form::Pipe => "wide trough",
        Form::Wall => "wave wall",
        Form::Bowl => "bowl",
    };
    let ring = |m: &mut Model, x: f64, a0: f64, a1: f64, n: usize, r: f64| {
        for j in 0..n {
            let (p, q) = (lerp(a0, a1, j as f64 / n as f64), lerp(a0, a1, (j as f64 + 1.0) / n as f64));
            m.limb(Mat::ShellWhite, b.skin(x, p, 0.13), b.skin(x, q, 0.13), r, r, 5);
        }
    };
    let mut unheld: usize = 0;
    let mut rings: Vec<f64> = Vec::new();
    let (a0, a1) = if b.form == Form::Bowl { (-PI, PI) } else { b.span() };
    let area;
    if b.form == Form::Bowl {
        // The dish, left open where the flume comes in and where it goes out.
        let (nr, na) = (11, 56);
        area = PI * b.r0 * b.r0 * 1.15;
        let hole = max(1.7, rad * 2.1);
        let taken = |p: V3| line.iter().enumerate().any(|(i, q)| {
            (i + 12 > b.from && i < b.from || i > b.to && i < b.to + 14) && dist2(p2(q.x, q.y), p2(p.x, p.y)) < rad + 0.35 && p.z > q.z - 0.1 && p.z < q.z + 2.0 * rad + 0.5
        });
        m.el(Kind::Bridge, name);
        for i in 0..nr {
            let (r0, r1) = (lerp(hole, b.r0, i as f64 / nr as f64), lerp(hole, b.r0, (i as f64 + 1.0) / nr as f64));
            for j in 0..na {
                let (p, q) = (j as f64 / na as f64 * TAU, (j as f64 + 1.0) / na as f64 * TAU);
                if taken(b.skin((r0 + r1) * 0.5, (p + q) * 0.5, 0.0)) {
                    continue;
                }
                let mat = if (j / 7) % 2 == 0 { main } else { other };
                m.quad(mat, b.skin(r0, p, 0.0), b.skin(r1, p, 0.0), b.skin(r1, q, 0.0), b.skin(r0, q, 0.0));
                m.quad(Mat::ShellWhite, b.skin(r0, q, 0.09), b.skin(r1, q, 0.09), b.skin(r1, p, 0.09), b.skin(r0, p, 0.09));
            }
        }
        // The upright lip that keeps the raft in.
        for j in 0..na {
            let (p, q) = (j as f64 / na as f64 * TAU, (j as f64 + 1.0) / na as f64 * TAU);
            let (u, v) = (b.skin(b.r0, p, 0.0), b.skin(b.r0, q, 0.0));
            if taken(add(u, p3(0.0, 0.0, 0.3))) || taken(add(v, p3(0.0, 0.0, 0.3))) {
                continue;
            }
            let h = p3(0.0, 0.0, 0.85);
            m.quad(main, u, v, add(v, h), add(u, h));
            m.limb(Mat::ShellWhite, add(u, h), add(v, h), 0.06, 0.06, 5);
        }
        m.el(Kind::Beam, "bowl rib");
        for j in 0..14 {
            let a = j as f64 / 14.0 * TAU;
            m.limb(lk.frame, b.skin(hole + 0.6, a, 0.24), b.skin(b.r0, a, 0.24), 0.07, 0.07, 6);
        }
    } else {
        let nx = max(4.0, ceil(b.long / 1.1)) as usize;
        let pan = max(6.0, ceil((a1 - a0) * b.r0 / 2.6)) as usize;
        area = (a1 - a0) * (b.r0 + b.r1) * 0.5 * b.long;
        m.el(Kind::Bridge, name);
        for k in 0..pan {
            for (o, mat) in [(0.0, if k % 2 == 0 { main } else { other }), (0.09, main)] {
                let mut g = Vec::new();
                for i in 0..=nx {
                    let x = b.long * i as f64 / nx as f64;
                    let mut row = Vec::new();
                    for j in 0..=4 {
                        let u = (k as f64 + j as f64 / 4.0) / pan as f64;
                        row.push(b.skin(x, lerp(a0, a1, if o > 0.0 { 1.0 - u } else { u }), o));
                    }
                    g.push(row);
                }
                m.grid(mat, &g, false, 1);
            }
        }
        m.el(Kind::Bridge, "water down the wall");
        let mut g = Vec::new();
        for i in 0..=nx {
            let x = b.long * i as f64 / nx as f64;
            g.push((0..9).map(|j| b.skin(x, lerp(-0.42, 0.42, j as f64 / 8.0), -0.05)).collect::<Vec<V3>>());
        }
        m.grid(Mat::Water, &g, false, 1);
        m.el(Kind::Beam, "cone flange");
        let nf = max(2.0, ceil(b.long / 2.6)) as usize;
        for i in 0..=nf {
            let x = b.long * i as f64 / nf as f64;
            ring(m, x, a0, a1, pan * 3, if i == 0 { 0.11 } else { 0.07 });
            if i % 2 == 0 || i == nf {
                rings.push(x);
            }
        }
        for a in [a0, a1] {
            if b.form != Form::Cone {
                m.limb(Mat::ShellWhite, b.skin(0.0, a, 0.05), b.skin(b.long, a, 0.05), 0.09, 0.09, 6);
            }
        }
    }
    // The steel. Every carried ring stands on two legs, one each side, and
    // the legs are sized for their share of shell, water and riders and for
    // the push of a raft going up the wall.
    let mut feet: Vec<(V3, V2)> = Vec::new();
    if b.form == Form::Bowl {
        for j in 0..9 {
            let a = (j as f64 + rng.range(-0.2, 0.2)) / 9.0 * TAU;
            let p = b.skin(b.r0 * 0.84, a, 0.28);
            let mut foot = p2(p.x + 0.25 * cos(a), p.y + 0.25 * sin(a));
            for _ in 0..30 {
                if foot_free(claim, p, foot, who) && !line.iter().any(|q| q.z < p.z && dist2(p2(q.x, q.y), foot) < rad + 0.7) {
                    break;
                }
                let (t, far) = (a + rng.range(-1.2, 1.2), min(p.z * 0.5, 5.0) * rng.range(0.1, 1.0));
                foot = p2(p.x + far * cos(t), p.y + far * sin(t));
            }
            feet.push((p, foot));
        }
    } else {
        for x in rings.iter() {
            for side in [-1.0, 1.0] {
                let mut best = None;
                // Upright first; then a leg that rakes out to where there is
                // ground for it, never flatter than two up to one out.
                for turn in 0..48 {
                    let f = [1.15, 0.95, 1.35, 0.7, 0.45, 1.6][turn % 6];
                    let phi = limit(side * f, a0 + 0.1, a1 - 0.1);
                    let p = b.skin(*x, phi, 0.15);
                    let out = side * rng.range(0.4, 1.0);
                    let mut foot = p2(p.x + b.lat.x * out, p.y + b.lat.y * out);
                    if turn >= 6 {
                        let (a, far) = (rng.range(0.0, TAU), min(p.z * 0.5, 6.0) * rng.range(0.15, 1.0));
                        foot = p2(p.x + cos(a) * far, p.y + sin(a) * far);
                    }
                    let mut ok = foot_free(claim, p, foot, who);
                    for (i, q) in line.iter().enumerate() {
                        if (i + 1 < b.from || i > b.to + 1) && q.z < p.z + 0.5 && dist2(p2(q.x, q.y), foot) < rad + 0.75 {
                            ok = false;
                        }
                    }
                    if ok {
                        best = Some((p, foot));
                        break;
                    }
                }
                match best {
                    Some(b) => feet.push(b),
                    None => unheld += 1,
                }
            }
        }
    }
    let share = (area * 0.95 + 14.0) / max(feet.len() as f64, 1.0);
    for (p, foot) in feet.iter() {
        if b.form == Form::Bowl && (!foot_free(claim, *p, *foot, who)
            || line.iter().any(|q| q.z < p.z && dist2(p2(q.x, q.y), *foot) < rad + 0.7)) {
            unheld += 1;
            continue;
        }
        let (d, _) = column_sized(share * 1.5, max(p.z, 0.5), 1.8 + share * 0.05);
        m.el(Kind::Column, "leg of a big shape");
        m.limb(lk.frame, p3(foot.x, foot.y, 0.0), *p, d * 0.5, d * 0.5, 12);
        m.el(Kind::Footing, "pad");
        m.cube(Mat::Concrete, foot.x - d - 0.4, foot.y - d - 0.4, -0.6, foot.x + d + 0.4, foot.y + d + 0.4, -0.05);
        claim.pole(*foot, d * 0.5 + 0.05, p.z, who);
    }
    // A bowl on nine legs may lose two of them and still stand on seven.
    if b.form == Form::Bowl {
        unheld = unheld.saturating_sub(2);
    }
    for (c, r) in b.balls() {
        claim.pipe(c, r, who);
    }
    unheld
}

/// Is the air clear from a point down to its foot?
fn foot_free(claim: &Claim, p: V3, foot: V2, who: u16) -> bool {
    let n = max(2.0, ceil(p.z / 0.8)) as usize;
    for i in 1..n {
        let t = i as f64 / n as f64;
        if !claim.free(p3(lerp(foot.x, p.x, t), lerp(foot.y, p.y, t), p.z * t), 0.5, who) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flume::{kindly, loosen};

    /// In an empty hall every family finds a way down, and the ones that are
    /// known by a big shape have it.
    #[test]
    fn every_family_threads_down() {
        let mut bad = Vec::new();
        for f in [Family::Tube, Family::Body, Family::Raft, Family::Funnel, Family::Bowl, Family::Boomerang, Family::Halfpipe, Family::Loop, Family::Tube2, Family::Snake] {
            let mut claim = Claim::new(120.0, -2.0, 60.0, 1.0);
            claim.exact = true;
            let mut k = kindly(f);
            k.turn = min(k.turn, 9.0);
            k.slope_top = max(k.slope_top, 0.18);
            let lim = loosen(&k);
            let open = |_: V3| true;
            let step = if k.rad > 1.0 { 1.3 } else { 1.0 };
            let c = Course { half: k.wide() * 0.5, lim, step, end_z: 1.15, floor: 0.0, open: &open, claim: &claim, who: 3, k, why: std::cell::Cell::new([0; 8]), hits: std::cell::RefCell::new(Vec::new()), docks: &[], pads: &[], field: None, deep: 0.0, tight: false };
            let mut rng = Rng::new(5);
            let mut lost = Vec::new();
            let got = thread(&c, f, p3(0.0, 0.0, 26.0), 0.4, &mut lost, &mut rng);
            // Asked only of a family that is known by a shape on every seed.
            let need = (1..30).map(|i| wants(f, 25.0, &mut Rng::new(i)).len()).min().unwrap_or(0);
            if got.is_empty() || (need > 0 && got.iter().all(|q| q.big.len() + q.loops == 0)) {
                bad.push(format!("{:?}: {} lines, {:?}, {:?} shapes", f, got.len(), lost, got.iter().map(|q| q.big.len() + q.loops).collect::<Vec<_>>()));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("; "));
    }
}
