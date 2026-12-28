//! Great rooms that are not boxes.
//!
//! The outline is one closed curve: the radius at every bearing `f`, counted
//! from the door and to the right. The floor is a section that changes with the
//! bearing: a round pit in the middle, broad steps out of it, a way round it,
//! terraces of several heights, and stairs that climb along the wall to one
//! gallery and from that to another. The wall goes over into a dome with an eye
//! in it. Opposite the door the shell is open towards a city at dusk.
//! Four ways of building fill in the same rules: rock, ship, garden, brass.

use crate::math::*;
use crate::memory::{At, Taken};
use crate::model::*;
use crate::pieces::{self as p, at, orb, pad, pipe};
use crate::scifi::{self as sf, clad, plate, Skin, Yard};
use crate::slides::abs;

/// The rise of one step. Every height in the room is a number of these.
const ST: f64 = 0.17;

struct Hall {
    c: V2,
    ex: f64,
    s: f64,
    wob: [(f64, f64); 4],
    sides: f64,
    turn: f64,
    facet: f64,
    h: f64,
    /// Where the wall begins to lean in, the eye's radius, and the length of the dome.
    zs: f64,
    eye: f64,
    ld: f64,
    crag: f64,
    seed: u64,
    wd: f64,
}
impl Hall {
    fn shape(&self, f: f64) -> f64 {
        let mut v = 1.0;
        for (k, (a, q)) in self.wob.iter().enumerate() { v += a * cos((k + 2) as f64 * f + q); }
        if self.facet > 0.0 {
            let w = TAU / self.sides;
            let e = (f + self.turn) - w * ((f + self.turn) / w).floor() - w / 2.0;
            v *= lerp(1.0, cos(w / 2.0) / cos(e) * 1.06, self.facet);
        }
        v
    }
    fn r(&self, f: f64) -> f64 { self.s * self.shape(f) }
    fn at(&self, f: f64, r: f64, z: f64) -> V3 { p3(self.c.x + self.ex * r * sin(f), self.c.y - r * cos(f), z) }
    fn bare(&self, f: f64, v: f64) -> V3 {
        let r = self.r(f);
        if v <= self.zs { return self.at(f, r, v); }
        let a = min((v - self.zs) / self.ld, 1.0) * PI / 2.0;
        self.at(f, self.eye + (r - self.eye) * max(cos(a), 0.0).powf(0.8), self.zs + (self.h - self.zs) * sin(a))
    }
    fn rough(&self, f: f64, v: f64) -> f64 {
        if self.crag <= 0.0 { return 0.0; }
        let k = self.s * 0.3;
        let (x, y) = (cos(f) * k + v * 0.13, sin(f) * k + v * 0.09);
        // It grows smooth towards the eye, where a rim has to meet it.
        let calm = 1.0 - smooth(limit((v - self.zs - self.ld * 0.78) / (self.ld * 0.2), 0.0, 1.0));
        let n = |q: f64, e: u64| noise(x * q + 40.0, y * q + v * 0.05 * q + 40.0, self.seed ^ e);
        let ridge = |q: f64, e: u64| 1.0 - abs(2.0 * n(q, e) - 1.0);
        self.crag * (1.1 * n(0.8, 1) + 0.75 * ridge(2.1, 2) * ridge(1.3, 3) + 0.34 * ridge(5.3, 4) + 0.12 * n(13.0, 5)) * calm - self.crag * 0.35 * calm
    }
    /// A point of the shell, `o` into the room.
    fn shell(&self, f: f64, v: f64, o: f64) -> V3 {
        let e = 0.004;
        let q = self.bare(f, v);
        let n = unit(cross(sub(self.bare(f, v + 0.02), self.bare(f, v - 0.02)), sub(self.bare(f + e, v), self.bare(f - e, v))));
        add(q, mul(n, o + self.rough(f, v)))
    }
    fn pace(&self, f: f64, r: f64) -> f64 { let d = sub(self.at(f + 0.01, r, 0.0), self.at(f - 0.01, r, 0.0)); len(d) / 0.02 }
    /// The turn of something whose back is to the wall at `f`.
    fn back(&self, f: f64) -> f64 { let (a, b) = (self.bare(f - 0.05, 1.0), self.bare(f + 0.05, 1.0)); angle(b.y - a.y, b.x - a.x) - PI }
    /// The turn of something that has its back away from the middle.
    fn out(&self, f: f64) -> f64 { let q = self.at(f, 1.0, 0.0); angle(q.y - self.c.y, q.x - self.c.x) - PI / 2.0 }
}

/// One stretch of floor: out to this radius, at this height, of this stuff.
type Strip = (f64, f64, Mat);

struct Edge { cap: Mat, face: Mat, glow: Mat, yard: Yard, clad: bool }

/// Builds a floor from its section. `cuts` are the bearings where the section
/// changes; between two of them only the radii move. A floor that hangs in
/// the air has an inner edge and an underside.
fn floor(m: &mut Model, h: &Hall, cuts: &[f64], inner: &dyn Fn(f64) -> f64, sect: &dyn Fn(f64, f64) -> Vec<Strip>, under: Option<f64>, e: &Edge, rng: &mut Rng) {
    let low = under.unwrap_or(0.0);
    let height = |mid: f64, f: f64, r: f64| -> f64 { for s in sect(mid, f) { if r < s.0 { return s.1; } } low };
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        if b - a < 1e-5 { continue; }
        let mid = (a + b) / 2.0;
        let probe = sect(mid, mid);
        if probe.is_empty() { continue; }
        let n = max(ceil(h.pace(mid, h.r(mid)) * (b - a) / 0.42), 1.0) as usize;
        for i in 0..n {
            let (f0, f1) = (lerp(a, b, i as f64 / n as f64), lerp(a, b, (i + 1) as f64 / n as f64));
            let (s0, s1) = (sect(mid, f0), sect(mid, f1));
            let (mut r0, mut r1) = (inner(f0), inner(f1));
            m.el(Kind::Slab, "floor");
            for k in 0..s0.len() {
                let (q0, q1, z) = (s0[k].0, s1[k].0, s0[k].1);
                // A band of the pattern that has run out of room has no width.
                if abs(q0 - r0) < 1e-4 && abs(q1 - r1) < 1e-4 { continue; }
                if r0 < 0.02 { m.tri(s0[k].2, h.at(f0, 0.0, z), h.at(f0, q0, z), h.at(f1, q1, z)); }
                else { m.quad(s0[k].2, h.at(f0, r0, z), h.at(f0, q0, z), h.at(f1, q1, z), h.at(f1, r1, z)); }
                r0 = q0; r1 = q1;
            }
            if under.is_some() { m.quad(e.face, h.at(f1, inner(f1), low), h.at(f1, r1, low), h.at(f0, r0, low), h.at(f0, inner(f0), low)); }
        }
        // What stands up between two strips.
        let mut last = if under.is_some() { low } else { probe[0].1 };
        for k in 0..probe.len() {
            let z = probe[k].1;
            let r = |f: f64| if k == 0 { inner(f) } else { sect(mid, f)[k - 1].0 };
            if abs(z - last) > 1e-4 { riser(m, h, a, b, &r, last, z, e, rng); }
            last = z;
        }
    }
    // The sides of stairs, and wherever the section jumps.
    for i in 0..cuts.len() {
        let f = cuts[i];
        let before = if i > 0 { (cuts[i - 1] + f) / 2.0 } else { f - 1e-3 };
        let after = if i + 1 < cuts.len() { (cuts[i + 1] + f) / 2.0 } else { f + 1e-3 };
        let mut at_: Vec<f64> = sect(before, f).iter().chain(sect(after, f).iter()).map(|s| s.0).collect();
        at_.push(inner(f));
        at_.sort_by(|a, b| a.partial_cmp(b).unwrap());
        m.el(Kind::Wall, "side of the stair");
        for w in at_.windows(2) {
            if w[1] - w[0] < 1e-4 { continue; }
            let r = (w[0] + w[1]) / 2.0;
            let (za, zb) = (height(before, f, r), height(after, f, r));
            if abs(za - zb) < 1e-4 { continue; }
            let (lo, hi) = (min(za, zb), max(za, zb));
            let v = [h.at(f, w[0], lo), h.at(f, w[1], lo), h.at(f, w[1], hi), h.at(f, w[0], hi)];
            if zb > za { m.quad(e.face, v[0], v[1], v[2], v[3]); } else { m.quad(e.face, v[1], v[0], v[3], v[2]); }
            if hi - lo > 0.1 && hi - lo < 0.2 { let d = if zb > za { -0.02 } else { 0.02 }; m.bar(e.cap, h.at(f + d / max(r, 1.0), w[0], hi - 0.018), h.at(f + d / max(r, 1.0), w[1], hi - 0.018), 0.045, 0.034); }
        }
    }
}
/// A face that goes round at a radius, from one height to another, with a
/// lip over it, light under the lip, and where it is high a proper facing.
fn riser(m: &mut Model, h: &Hall, a: f64, b: f64, r: &dyn Fn(f64) -> f64, z0: f64, z1: f64, e: &Edge, rng: &mut Rng) {
    let up = z1 > z0;
    let (lo, hi) = (min(z0, z1), max(z0, z1));
    let mid = (a + b) / 2.0;
    let l = h.pace(mid, r(mid)) * (b - a);
    // Along it to the right as one looks at it, up, and out of it.
    let s = |u: f64, v: f64, o: f64| { let t = if up { b - (b - a) * u / l } else { a + (b - a) * u / l }; h.at(t, r(t) - if up { o } else { -o }, lo + v) };
    let tall = hi - lo;
    m.el(Kind::Wall, "riser");
    let n = max(ceil(l / 0.42), 1.0) as usize;
    let strip = |m: &mut Model, k: Mat, v0: f64, o0: f64, v1: f64, o1: f64| for i in 0..n { let (u0, u1) = (l * i as f64 / n as f64, l * (i + 1) as f64 / n as f64); m.quad(k, s(u0, v0, o0), s(u1, v0, o0), s(u1, v1, o1), s(u0, v1, o1)); };
    strip(m, e.face, 0.0, 0.0, tall, 0.0);
    let (lip, drop) = if tall > 0.3 { (0.07, 0.09) } else { (0.03, 0.036) };
    strip(m, e.cap, tall - drop, 0.0, tall - drop, lip);
    strip(m, e.cap, tall - drop, lip, tall + 0.004, lip);
    strip(m, e.cap, tall + 0.004, lip, tall + 0.004, -0.09);
    if tall > 0.3 || rng.chance(0.5) { strip(m, e.glow, tall - drop - 0.002, lip * 0.45, tall - drop - 0.002, lip * 0.8); }
    if tall > 0.3 && l > 0.5 {
        let k = max((l / 1.7).floor(), 1.0) as usize;
        for i in 0..k {
            let (u0, u1) = (l * i as f64 / k as f64 + 0.02, l * (i + 1) as f64 / k as f64 - 0.02);
            if e.clad { clad(m, &e.yard, &s, u0, u1, 0.03, tall - drop - 0.02, 0.8, rng); } else { stones(m, &s, e.face, u0, u1, 0.0, tall - drop, rng); }
        }
    }
}
/// Coursed stones, each its own size and a little out of line.
fn stones(m: &mut Model, s: Skin, k: Mat, u0: f64, u1: f64, v0: f64, v1: f64, rng: &mut Rng) {
    let old = m.tint;
    let mut v = v0;
    while v < v1 - 0.03 {
        let t = min(rng.range(0.16, 0.34), v1 - v);
        let mut u = u0;
        while u < u1 - 0.03 {
            let w = min(rng.range(0.22, 0.75), u1 - u);
            m.tint = rng.range(-46.0, 26.0) as i8;
            plate(m, k, s, u + 0.006, u + w - 0.006, v + 0.006, v + t - 0.006, 0.0, rng.range(0.02, 0.06));
            u += w;
        }
        v += t;
    }
    m.tint = old;
}

/// A hole in a wall, with the wall round it out to a rectangle and a reveal
/// that goes `deep` behind it. The outline is given as the reach towards a
/// direction from the middle.
fn opening(m: &mut Model, s: Skin, face: Mat, reveal: Mat, c: V2, half: V2, reach: &dyn Fn(f64, f64) -> f64, deep: f64, fine: usize) -> Vec<V2> {
    let mut t: Vec<f64> = (0..96).map(|i| i as f64 / 96.0 * TAU).collect();
    for (a, b) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] { t.push((angle(b * half.y, a * half.x) + TAU) % TAU); }
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    t.push(t[0] + TAU);
    let inn: Vec<V2> = t.iter().map(|e| { let (x, y) = (cos(*e), sin(*e)); let q = reach(x, y); p2(c.x + x * q, c.y + y * q) }).collect();
    let out: Vec<V2> = t.iter().map(|e| { let (x, y) = (cos(*e), sin(*e)); let q = min(half.x / max(abs(x), 1e-6), half.y / max(abs(y), 1e-6)); p2(c.x + x * q, c.y + y * q) }).collect();
    for i in 0..t.len() - 1 {
        for j in 0..fine {
            let (a, b) = (j as f64 / fine as f64, (j + 1) as f64 / fine as f64);
            let q = |i: usize, e: f64| s(lerp(inn[i].x, out[i].x, e), lerp(inn[i].y, out[i].y, e), 0.0);
            m.quad(face, q(i, a), q(i, b), q(i + 1, b), q(i + 1, a));
        }
        let q = |i: usize, o: f64| s(inn[i].x, inn[i].y, o);
        m.quad(reveal, q(i, 0.0), q(i + 1, 0.0), q(i + 1, -deep), q(i, -deep));
    }
    inn
}
/// The reach of an arch: straight sides below the middle, a curve above it.
fn arch(w: f64, up: f64, down: f64, n: f64) -> impl Fn(f64, f64) -> f64 {
    move |x: f64, y: f64| if y >= 0.0 { ((abs(x) / w).powf(n) + (y / up).powf(n)).powf(-1.0 / n) } else { min(w / max(abs(x), 1e-6), down / max(-y, 1e-6)) }
}
fn sheet(m: &mut Model, k: Mat, s: Skin, u0: f64, u1: f64, v0: f64, v1: f64, o: f64, step: f64, mode: u8) {
    let (a, b) = (max(ceil((u1 - u0) / step), 1.0) as usize, max(ceil((v1 - v0) / step), 1.0) as usize);
    let g: Vec<Vec<V3>> = (0..=b).map(|j| (0..=a).map(|i| s(lerp(u0, u1, i as f64 / a as f64), lerp(v0, v1, j as f64 / b as f64), o)).collect()).collect();
    m.grid(k, &g, false, mode);
}
/// A frame bent round an outline.
fn moulding(m: &mut Model, k: Mat, s: Skin, line: &[V2], c: V2, w: f64, d: f64) {
    for i in 0..line.len() - 1 {
        let q = |i: usize, g: f64, o: f64| { let v = line[i]; let l = max(dist2(v, c), 1e-6); s(v.x + (v.x - c.x) / l * g, v.y + (v.y - c.y) / l * g, o) };
        m.quad(k, q(i, 0.0, d), q(i, w, d), q(i + 1, w, d), q(i + 1, 0.0, d));
        m.quad(k, q(i, w, d), q(i, w, 0.0), q(i + 1, w, 0.0), q(i + 1, w, d));
        m.quad(k, q(i, 0.0, 0.0), q(i, 0.0, d), q(i + 1, 0.0, d), q(i + 1, 0.0, 0.0));
    }
}

/// Where a slide goes through the wall: its bearing, the point on the wall at
/// the floor (or in the middle of the hole), and the way out of the room.
struct Gate { sort: u8, f: f64, o: V3, d: V2 }
/// An alcove with a slide in it, or a round hole high in the wall.
fn portal(m: &mut Model, h: &Hall, w: &Way, s: Skin, f: f64, l: f64, v0: f64, v1: f64, sort: u8) -> Gate {
    let t = v1 - v0;
    let c = p2(l / 2.0, v0 + t / 2.0);
    let half = p2(l / 2.0, t / 2.0);
    let (a, b) = (h.at(f, 1.0, 0.0), h.at(f, 2.0, 0.0));
    let k = dist2(p2(a.x, a.y), p2(b.x, b.y));
    let d = p2((b.x - a.x) / k, (b.y - a.y) / k);
    m.el(Kind::Wall, "way through the wall");
    if sort == 2 {
        let r = min(min(l / 2.0 - 0.2, t / 2.0 - 0.15), 1.05);
        let line = opening(m, s, w.wall, w.face, c, half, &|_, _| r, 0.9, if w.rock { 6 } else { 2 });
        moulding(m, w.trim, s, &line, c, 0.14, 0.1);
        let o = s(c.x, c.y, 0.0);
        // A collar fills what is left between the hole and the tube.
        for (q, e, k) in [(0.68, 0.72, w.glow), (0.72, 1.6, w.yard.under)] { ringed(m, k, p3(o.x + d.x * 0.35, o.y + d.y * 0.35, o.z), d, q, e); }
        return Gate { sort, f, o, d };
    }
    let (hw, up) = (min(l / 2.0 - 0.22, 1.2), min(t / 2.0 - 0.25, 1.5));
    let line = opening(m, s, w.wall, w.face, c, half, &arch(hw, up, t / 2.0 - 0.04, 2.2), 0.0, if w.rock { 6 } else { 2 });
    // Its sides and its vault go back behind the wall at the end; it has a floor of its own.
    let deep = if sort == 1 { 3.6 } else { 2.4 };
    for i in 0..line.len() - 1 { let (a, b) = (line[i], line[i + 1]); if max(a.y, b.y) < v0 + 0.06 { continue; } let k = 5; for j in 0..k { let (p, q) = (-deep * j as f64 / k as f64, -deep * (j + 1) as f64 / k as f64); m.quad(w.face, s(a.x, a.y, p), s(b.x, b.y, p), s(b.x, b.y, q), s(a.x, a.y, q)); } }
    moulding(m, w.trim, s, &line, c, 0.1, 0.06);
    for i in 0..line.len() - 1 { let q = |i: usize, g: f64, o: f64| { let v = line[i]; s(c.x + (v.x - c.x) * g, c.y + (v.y - c.y) * g, o) }; m.quad(w.glow, q(i, 0.985, -0.25), q(i + 1, 0.985, -0.25), q(i + 1, 0.955, -0.31), q(i, 0.955, -0.31)); }
    let o = s(c.x, v0 + 0.05, 0.0);
    let e = p2(-d.y, d.x);
    let at_ = |u: f64, q: f64, z: f64| p3(o.x + e.x * u + d.x * q, o.y + e.y * u + d.y * q, o.z + z);
    // The floor stops where the slide sinks through it, with a kerb round the gap.
    let back = if sort == 1 { 2.5 } else { 1.5 };
    let mut slab = |u0: f64, u1: f64, d0: f64, d1: f64| { m.quad(w.deck, at_(u0, d0, -0.006), at_(u1, d0, -0.006), at_(u1, d1, -0.006), at_(u0, d1, -0.006)); m.quad(w.deck, at_(u1, d0, -0.006), at_(u0, d0, -0.006), at_(u0, d1, -0.006), at_(u1, d1, -0.006)); };
    if sort == 1 {
        slab(-1.5, 1.5, -1.0, 0.5);
        for e in [-1.0, 1.0] { slab(min(e * 0.8, e * 1.5), max(e * 0.8, e * 1.5), 0.5, back + 0.1); }
        for (p, q) in [((-0.8, 0.5), (0.8, 0.5)), ((0.8, 0.5), (0.8, back)), ((-0.8, 0.5), (-0.8, back))] { m.bar(w.trim, at_(p.0, p.1, 0.0), at_(q.0, q.1, 0.0), 0.05, 0.03); for (x, y) in [(p, q), (q, p)] { m.quad(w.yard.under, at_(x.0, x.1, 0.0), at_(y.0, y.1, 0.0), at_(y.0, y.1, -0.9), at_(x.0, x.1, -0.9)); } }
        for e in [1.0, -1.0] { m.quad(w.yard.under, at_(-0.8 * e, 0.5, -0.9), at_(0.8 * e, 0.5, -0.9), at_(0.8 * e, back, -0.9), at_(-0.8 * e, back, -0.9)); }
    } else { slab(-1.5, 1.5, -1.0, 1.6); }
    // The back of it, with the tube going through.
    let mid = if sort == 1 { 0.62 - 0.4 } else { 0.62 + 0.24 };
    for (q, g, k) in [(0.635, 0.74, w.glow), (0.74, 3.0, w.wall)] { ringed(m, k, at_(0.0, back, mid), d, q, g); }
    Gate { sort, f, o, d }
}
/// A flat ring that stands upright, seen from both sides.
fn ringed(m: &mut Model, k: Mat, o: V3, d: V2, r0: f64, r1: f64) {
    let q = |a: f64, r: f64| p3(o.x - d.y * r * cos(a), o.y + d.x * r * cos(a), o.z + r * sin(a));
    for i in 0..48 { let (a, b) = (i as f64 / 48.0 * TAU, (i + 1) as f64 / 48.0 * TAU); m.quad(k, q(a, r0), q(a, r1), q(b, r1), q(b, r0)); m.quad(k, q(b, r0), q(b, r1), q(a, r1), q(a, r0)); }
}

/// How one of these rooms is built and what it is for.
struct Way { rock: bool, wall: Mat, rib: Mat, trim: Mat, step: Mat, face: Mat, pit: Mat, ring: Mat, deck: Mat, glow: Mat, yard: Yard, bays: Vec<usize>, day: bool }
fn way(sort: usize, rng: &mut Rng) -> Way {
    let y = |shell, under, trim, mark, glow| Yard { shell, under, trim, mark, glow };
    match sort {
        0 => Way { rock: true, wall: Mat::RoughStone, rib: Mat::DarkTimber, trim: Mat::Bronze, step: Mat::Slate, face: Mat::RoughStone, pit: [Mat::RedClay, Mat::WoolRed, Mat::Walnut][rng.below(3)], ring: Mat::Slate, deck: [Mat::Walnut, Mat::Slate, Mat::DarkTimber][rng.below(3)], glow: Mat::AmberLight, yard: y(Mat::DarkTimber, Mat::DarkMetal, Mat::Bronze, Mat::RedPaint, Mat::AmberLight), bays: vec![1, 5, 4, 5, 1, 2], day: false },
        1 => { let glow = [Mat::BlueLight, Mat::VioletLight, Mat::AmberLight][rng.below(3)]; let shell = [Mat::ShellWhite, Mat::Steel, Mat::SandPaint][rng.below(3)]; Way { rock: false, wall: shell, rib: shell, trim: Mat::DarkMetal, step: Mat::DarkMetal, face: Mat::Steel, pit: [Mat::WovenCarpet, Mat::WoolNavy, Mat::Olive][rng.below(3)], ring: Mat::DarkMetal, deck: [Mat::Oak, Mat::DarkMetal, Mat::Walnut][rng.below(3)], glow, yard: y(shell, Mat::DarkMetal, Mat::Steel, [Mat::Coral, Mat::Citrus][rng.below(2)], glow), bays: vec![0, 6, 0, 1, 4], day: false } }
        2 => Way { rock: false, wall: [Mat::Plaster, Mat::Limestone, Mat::Concrete][rng.below(3)], rib: Mat::ShellWhite, trim: Mat::Oak, step: Mat::Limestone, face: Mat::Limestone, pit: Mat::Mosaic, ring: Mat::Limestone, deck: Mat::Oak, glow: Mat::Lamp, yard: y(Mat::ShellWhite, Mat::Concrete, Mat::Oak, Mat::Lagoon, Mat::Lamp), bays: vec![4, 3, 1, 6, 3], day: true },
        _ => Way { rock: false, wall: [Mat::WinePaint, Mat::BottlePaint, Mat::DarkTimber][rng.below(3)], rib: Mat::Bronze, trim: Mat::Gold, step: Mat::Walnut, face: Mat::DarkTimber, pit: Mat::WoolRed, ring: Mat::BlackMarble, deck: Mat::Walnut, glow: Mat::AmberLight, yard: y(Mat::DarkTimber, Mat::DarkMetal, Mat::Bronze, Mat::Gold, Mat::Bronze), bays: vec![1, 2, 3, 1, 6, 2], day: false },
    }
}

/// One bay of the wall between two ribs.
fn bay(m: &mut Model, w: &Way, s: Skin, l: f64, v0: f64, v1: f64, kind: usize, rng: &mut Rng) {
    let t = v1 - v0;
    if t < 0.15 || l < 0.2 { return; }
    let kind = if t < 1.7 || l < 1.5 { if w.rock { 5 } else if kind == 0 { 0 } else { 3 } } else { kind };
    m.el(Kind::Wall, "bay of the wall");
    let c = p2(l / 2.0, v0 + t * 0.52);
    let half = p2(l / 2.0, t * 0.48);
    match kind {
        1 | 4 => {
            // A niche under an arch, lit from within.
            let (hw, dn) = (min(l / 2.0 - 0.28, 1.25), t * 0.52 - 0.12);
            let up = min(t * 0.48 - 0.22, 1.7);
            let c = p2(l / 2.0, v0 + t * 0.52);
            // Below its middle the wall reaches a little further than above.
            let reach = arch(hw, up, dn, 2.2);
            let low = p2(half.x, t * 0.52);
            let line = opening(m, s, w.wall, w.face, c, p2(low.x, t * 0.48), &|x, y| reach(x, y).min(t * 0.479 / max(-y, 1e-6)), 0.62, if w.rock { 6 } else { 2 });
            sheet(m, w.wall, s, 0.0, l, v0, v0 + t * 0.04 + 0.002, 0.0, 0.5, 0);
            moulding(m, w.trim, s, &line, c, 0.09, 0.05);
            m.el(Kind::Furniture, "niche");
            let deep = 0.6;
            sheet(m, w.wall, s, l / 2.0 - hw, l / 2.0 + hw, c.y - dn, c.y + up, -deep, 0.6, 0);
            for i in 0..line.len() - 1 { let q = |i: usize, g: f64, o: f64| { let v = line[i]; s(c.x + (v.x - c.x) * g, c.y + (v.y - c.y) * g, o) }; m.quad(w.glow, q(i, 0.985, -0.1), q(i + 1, 0.985, -0.1), q(i + 1, 0.965, -0.13), q(i, 0.965, -0.13)); }
            let floor = c.y - t * 0.479;
            if kind == 1 {
                let n = ((c.y + up * 0.72 - floor) / 0.4).floor() as usize;
                for i in 0..n {
                    let v = floor + 0.04 + i as f64 * 0.4;
                    let hw = if v > c.y { hw * (1.0 - ((v - c.y) / up).powf(2.2)).max(0.0).powf(0.45) } else { hw };
                    plate(m, w.deckwood(), s, l / 2.0 - hw, l / 2.0 + hw, v, v + 0.03, -deep, deep - 0.14);
                    plate(m, Mat::Lamp, s, l / 2.0 - hw + 0.05, l / 2.0 + hw - 0.05, v - 0.012, v - 0.002, -deep + 0.03, 0.02);
                    row(m, s, l / 2.0 - hw + 0.06, l / 2.0 + hw - 0.06, v + 0.03, -deep + 0.1, rng);
                }
            } else {
                let q = s(l / 2.0, floor, -deep * 0.45);
                match rng.below(3) { 0 => { let k = rng.below(4); let h = min(t * 0.62, 1.9); at(m, q.x, q.y, q.z, rng.range(0.0, 6.0), |m| p::green(m, h, k, rng)) } 1 => urn(m, q, min(t * 0.4, 1.0), w.trim), _ => { urn(m, q, min(t * 0.24, 0.5), Mat::Marble); let r = min(hw * 0.42, 0.34); orb(m, w.glow, p3(q.x, q.y, q.z + min(t * 0.24, 0.5) + r), p3(r, r, r), 20); } }
            }
        }
        6 => {
            // A round window with the lights of somewhere else in it.
            let r = min(l / 2.0 - 0.25, t * 0.48 - 0.2);
            let line = opening(m, s, w.wall, w.rib, c, half, &|_, _| r, 0.55, 2);
            sheet(m, w.wall, s, 0.0, l, v0, v0 + t * 0.04 + 0.002, 0.0, 0.5, 0);
            moulding(m, w.trim, s, &line, c, 0.13, 0.09);
            for i in 0..16 { let e = i as f64 / 16.0 * TAU; let (u, v) = (c.x + (r + 0.065) * cos(e), c.y + (r + 0.065) * sin(e)); m.limb(Mat::Chrome, s(u, v, 0.09), s(u, v, 0.105), 0.018, 0.014, 6); }
            let sky = |x: f64, y: f64| s(c.x + x * r, c.y + y * r, -0.54);
            m.tint = -78;
            for i in 0..40 { let (e, f) = (i as f64 / 40.0 * TAU, (i + 1) as f64 / 40.0 * TAU); m.tri(Mat::Dusk, sky(0.0, 0.0), sky(cos(e), sin(e)), sky(cos(f), sin(f))); }
            m.tint = 0;
            let n = 26;
            for i in 0..n {
                let x = -0.92 + 1.84 * i as f64 / n as f64;
                let base = -root(1.0 - x * x) * 0.98;
                let top = min(-0.35 + 0.75 * rng.unit() * rng.unit(), root(1.0 - x * x) * 0.9);
                let q = |x: f64, y: f64| s(c.x + x * r, c.y + y * r, -0.52);
                m.quad(Mat::Screen, q(x, base), q(x + 0.075, base), q(x + 0.075, top), q(x, top));
                let mut y = base + 0.05;
                while y < top - 0.05 { for k in 0..2 { if rng.chance(0.45) { let a = x + 0.012 + 0.034 * k as f64; let q = |x: f64, y: f64| s(c.x + x * r, c.y + y * r, -0.515); m.quad([Mat::AmberLight, Mat::Horizon, Mat::Lamp][rng.below(3)], q(a, y), q(a + 0.018, y), q(a + 0.018, y + 0.022), q(a, y + 0.022)); } } y += 0.05; }
            }
            for e in 0..3 { let a = e as f64 * PI / 3.0 + PI / 6.0; m.bar(w.trim, s(c.x - r * cos(a), c.y - r * sin(a), -0.2), s(c.x + r * cos(a), c.y + r * sin(a), -0.2), 0.035, 0.05); }
        }
        2 => {
            sheet(m, w.wall, s, 0.0, l, v0, v1, 0.0, 0.4, 0);
            // A picture in a heavy frame, with its own lamp.
            let (pw, ph) = (min(l - 0.9, 1.6) / 2.0, min(t - 1.0, 1.9) / 2.0);
            let base = if w.rock { 0.12 } else { 0.0 };
            plate(m, Mat::DarkTimber, s, c.x - pw - 0.14, c.x + pw + 0.14, c.y - ph - 0.14, c.y + ph + 0.14, base, 0.07);
            plate(m, w.trim, s, c.x - pw - 0.05, c.x + pw + 0.05, c.y - ph - 0.05, c.y + ph + 0.05, base + 0.07, 0.03);
            painting(m, &|u, v, o| s(c.x + u * pw, c.y + v * ph, base + 0.102 + o), rng);
            pipe(m, w.trim, &[s(c.x, c.y + ph + 0.12, base + 0.05), s(c.x, c.y + ph + 0.26, base + 0.16), s(c.x, c.y + ph + 0.22, base + 0.28)], 0.01, 6);
            let (a, b) = (s(c.x - 0.22, c.y + ph + 0.2, base + 0.29), s(c.x + 0.22, c.y + ph + 0.2, base + 0.29));
            m.limb(w.trim, a, b, 0.03, 0.03, 10);
            plate(m, Mat::Lamp, s, c.x - 0.2, c.x + 0.2, c.y + ph + 0.165, c.y + ph + 0.172, base + 0.27, 0.03);
        }
        3 => {
            // Slats that swell and sink across the bay.
            sheet(m, w.yard.under, s, 0.0, l, v0, v1, -0.01, 0.8, 0);
            let n = max((l / 0.075).floor(), 1.0) as usize;
            let (a, b) = (rng.range(0.0, 6.0), rng.range(1.5, 4.0));
            let old = m.tint;
            for i in 0..n {
                m.tint = rng.range(-34.0, 26.0) as i8;
                let u = l * (i as f64 + 0.5) / n as f64;
                let k = max(ceil(t / 0.6), 1.0) as usize;
                for j in 0..k { let (z0, z1) = (lerp(v0, v1, j as f64 / k as f64), lerp(v0, v1, (j + 1) as f64 / k as f64)); let d = |z: f64| 0.07 + 0.05 * sin(u * b + z * 1.3 + a); let q = |u: f64, z: f64, o: f64| s(u, z, o); let e = 0.021; m.quad(w.deckwood(), q(u - e, z0, d(z0)), q(u + e, z0, d(z0)), q(u + e, z1, d(z1)), q(u - e, z1, d(z1))); m.quad(w.deckwood(), q(u - e, z0, 0.0), q(u - e, z0, d(z0)), q(u - e, z1, d(z1)), q(u - e, z1, 0.0)); m.quad(w.deckwood(), q(u + e, z0, d(z0)), q(u + e, z0, 0.0), q(u + e, z1, 0.0), q(u + e, z1, d(z1))); }
            }
            m.tint = old;
            plate(m, w.glow, s, 0.05, l - 0.05, v0 + 0.03, v0 + 0.05, 0.0, 0.14);
        }
        0 => { sheet(m, w.yard.under, s, 0.0, l, v0, v1, -0.004, 0.8, 0); let mut v = v0; while v < v1 - 0.05 { let e = if v1 - v < 2.0 { v1 } else { v + rng.range(0.7, 1.5) }; let fine = if v - v0 > 0.7 && v - v0 < 1.6 { 0.38 } else { 0.95 }; clad(m, &w.yard, s, 0.02, l - 0.02, v + 0.01, e - 0.01, fine, rng); v = e; } }
        _ => if w.rock { sheet(m, w.wall, s, 0.0, l, v0, v1, 0.0, 0.26, 0); } else { sheet(m, w.wall, s, 0.0, l, v0, v1, 0.0, 0.8, 1); },
    }
}
impl Way { fn deckwood(&self) -> Mat { if self.deck == Mat::Slate || self.deck == Mat::DarkMetal { Mat::Walnut } else { self.deck } } }
/// Things in a row on a shelf: books that lean, bottles, boxes, small plants.
fn row(m: &mut Model, s: Skin, u0: f64, u1: f64, v: f64, o: f64, rng: &mut Rng) {
    let mut u = u0;
    let old = m.tint;
    while u < u1 - 0.05 {
        if rng.chance(0.72) {
            for _ in 0..4 + rng.below(9) {
                let (w, h, d) = (rng.range(0.018, 0.05), rng.range(0.19, 0.31), rng.range(0.13, 0.19));
                if u + w > u1 { break; }
                m.tint = rng.range(-60.0, 40.0) as i8;
                plate(m, [Mat::WoolRed, Mat::Leather, Mat::WoolNavy, Mat::Olive, Mat::Linen, Mat::BottlePaint, Mat::WinePaint, Mat::Walnut][rng.below(8)], s, u, u + w - 0.002, v, v + h, o, d);
                if rng.chance(0.5) { plate(m, Mat::Gold, s, u + 0.004, u + w - 0.006, v + h * 0.72, v + h * 0.76, o + d, 0.001); }
                u += w;
            }
            m.tint = 0;
        } else {
            let q = s(u + 0.09, v, o + 0.1);
            match rng.below(4) { 0 => for i in 0..2 { let q = s(u + 0.05 + 0.09 * i as f64, v, o + 0.1); p::bottle(m, q.x, q.y, q.z, rng); }, 1 => urn(m, q, 0.24, [Mat::Bronze, Mat::Ceramic, Mat::BlackMarble][rng.below(3)]), 2 => p::candles(m, q.x, q.y, q.z, 2, rng), _ => orb(m, [Mat::Marble, Mat::Bronze, Mat::Glass][rng.below(3)], p3(q.x, q.y, q.z + 0.09), p3(0.09, 0.09, 0.09), 14) }
            u += 0.2;
        }
        u += rng.range(0.02, 0.08);
    }
    m.tint = old;
}
fn urn(m: &mut Model, q: V3, h: f64, k: Mat) { m.lathe(k, q.x, q.y, &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.03), (0.09, 0.08), (0.1, 0.12), (0.27, 0.36), (0.33, 0.6), (0.27, 0.8), (0.14, 0.9), (0.13, 0.95), (0.19, 1.0), (0.15, 0.99), (0.1, 0.9)].map(|(r, z)| (r * h, q.z + z * h)), 28, 0.0, TAU, 1); }
/// A canvas of its own: far ridges, a low sun, something that stands alone.
fn painting(m: &mut Model, s: Skin, rng: &mut Rng) {
    let e = rng.next();
    let sky = [Mat::Leather, Mat::WoolNavy, Mat::Sand, Mat::Olive][rng.below(4)];
    let old = m.tint;
    for i in 0..10 { m.tint = (-60.0 + 12.0 * i as f64) as i8; let (a, b) = (1.0 - 0.2 * i as f64, 0.8 - 0.2 * i as f64); m.quad(sky, s(-1.0, b, 0.0), s(1.0, b, 0.0), s(1.0, a, 0.0), s(-1.0, a, 0.0)); }
    let (x, y, r) = (rng.range(-0.6, 0.6), rng.range(0.1, 0.6), rng.range(0.1, 0.24));
    m.tint = 30;
    for i in 0..24 { let (a, b) = (i as f64 / 24.0 * TAU, (i + 1) as f64 / 24.0 * TAU); m.tri([Mat::Citrus, Mat::Linen][rng.below(2)], s(x, y, 0.002), s(x + r * cos(a), y + r * sin(a), 0.002), s(x + r * cos(b), y + r * sin(b), 0.002)); }
    for k in 0..5 { m.tint = (20 - 26 * k as i32).max(-110) as i8; let c = [Mat::Slate, Mat::WoolNavy, Mat::DarkTimber, Mat::Olive, Mat::Screen][k]; let top = |x: f64| 0.25 - 0.24 * k as f64 + 0.55 * (noise(x * (1.5 + k as f64) + 9.0, k as f64 * 3.0, e) - 0.4); for i in 0..30 { let (a, b) = (-1.0 + i as f64 / 15.0, -1.0 + (i + 1) as f64 / 15.0); let o = 0.003 + 0.001 * k as f64; m.quad(c, s(a, -1.0, o), s(b, -1.0, o), s(b, limit(top(b), -1.0, 1.0), o), s(a, limit(top(a), -1.0, 1.0), o)); } }
    m.tint = old;
}

/// A rail along an edge: posts, rods or glass, a broad handrail with light.
fn rail(m: &mut Model, line: &[V3], sort: usize, w: &Way) {
    m.el(Kind::Railing, "rail");
    let up = |v: V3, z: f64| p3(v.x, v.y, v.z + z);
    for i in 0..line.len() - 1 {
        let (a, b) = (line[i], line[i + 1]);
        m.limb(if sort == 1 { w.trim } else { w.deckwood() }, up(a, 1.02), up(b, 1.02), 0.034, 0.034, 9);
        if sort == 1 { m.quad(Mat::Glass, up(a, 0.06), up(b, 0.06), up(b, 0.96), up(a, 0.96)); m.limb(w.trim, up(a, 0.05), up(b, 0.05), 0.03, 0.03, 6); }
        else { for k in 1..6 { m.limb(w.trim, up(a, 0.16 * k as f64), up(b, 0.16 * k as f64), 0.007, 0.007, 5); } }
        if i % 3 == 0 { m.limb(w.trim, a, up(a, 1.02), 0.022, 0.016, 8); m.limb(w.trim, a, up(a, 0.03), 0.05, 0.04, 10); }
    }
}
/// Something that hangs over an edge and grows.
fn hang(m: &mut Model, q: V3, l: f64, rng: &mut Rng) {
    m.el(Kind::Tree, "hanging plant");
    for _ in 0..3 {
        let (a, w) = (rng.range(0.0, TAU), rng.range(0.02, 0.16));
        let l = l * rng.range(0.5, 1.0);
        let n = max((l / 0.09).floor(), 2.0) as usize;
        let at_ = |i: usize| { let t = i as f64 / n as f64; p3(q.x + w * cos(a) + 0.05 * sin(t * 9.0 + a), q.y + w * sin(a) + 0.05 * cos(t * 7.0 + a), q.z + 0.05 - l * t) };
        for i in 0..n { m.limb(Mat::PlantLeaf, at_(i), at_(i + 1), 0.005, 0.004, 3); let b = i as f64 * 2.4 + a; m.tint = rng.range(-30.0, 40.0) as i8; p::blade(m, at_(i), unit(p3(cos(b), sin(b), -0.1)), rng.range(0.07, 0.13), 0.045, 0.7); }
        m.tint = 0;
    }
}

/// The city one sees from here: a bay with its lights, towers in the middle,
/// hills, and the last light of the day behind them. It lies between `y0`
/// and `y1` and is built small, as on a stage.
fn city(m: &mut Model, x: f64, y0: f64, y1: f64, z0: f64, top: f64, cx: f64, rng: &mut Rng) {
    m.el(Kind::Terrain, "city at dusk");
    let e = rng.next();
    let deep = y1 - y0;
    let ground = |d: f64| lerp(0.06, z0 - 0.35, d.powf(0.7));
    let old = m.tint;
    let n = 24;
    for i in 0..n { for j in 0..10 { let (a, b) = (-x + 2.0 * x * i as f64 / n as f64, -x + 2.0 * x * (i + 1) as f64 / n as f64); let (c, d) = (j as f64 / 10.0, (j + 1) as f64 / 10.0); m.quad(Mat::Screen, p3(a, y0 + deep * c, ground(c)), p3(b, y0 + deep * c, ground(c)), p3(b, y0 + deep * d, ground(d)), p3(a, y0 + deep * d, ground(d))); } }
    // The sky goes up behind it and comes over.
    let sky = |u: f64, t: f64| { let a = t * PI / 2.0; let q = y1 - 0.15 - 0.25 * deep * (u / x) * (u / x); p3(u, q - deep * 0.55 * (1.0 - cos(a)), ground(1.0) - 0.3 + (top - ground(1.0) + 0.1) * sin(a)) };
    // How high a strip of it is stands in the tint, nought at the horizon;
    // whoever draws it paints glow, clouds and stars by that.
    let (n, k) = (40, 110);
    for j in 0..k {
        let (t0, t1) = (j as f64 / k as f64, (j + 1) as f64 / k as f64);
        m.tint = (-126.0 + 252.0 * t0) as i8;
        for i in 0..n { let (a, b) = (-x + 2.0 * x * i as f64 / n as f64, -x + 2.0 * x * (i + 1) as f64 / n as f64); m.quad(Mat::Dusk, sky(a, t0), sky(b, t0), sky(b, t1), sky(a, t1)); }
    }
    m.tint = -80;
    for l in 0..3 { let d = 0.97 - 0.07 * l as f64; for i in 0..60 { let (a, b) = (-x + x * i as f64 / 30.0, -x + x * (i + 1) as f64 / 30.0); let f = |u: f64| ground(d) + (0.3 + 1.2 * noise(u * 0.22 + 5.0 * l as f64, 3.0, e ^ l)) * (0.35 + 0.65 * smooth(limit((abs(u - cx) - 2.0) / 8.0, 0.0, 1.0))); let q = |u: f64| y0 + deep * d - 0.25 * deep * (u / x) * (u / x); m.quad([Mat::WoolNavy, Mat::Slate, Mat::Screen][l as usize], p3(a, q(a), ground(d) - 0.2), p3(b, q(b), ground(d) - 0.2), p3(b, q(b), f(b)), p3(a, q(a), f(a))); } }
    m.tint = old;
    let lamp = |rng: &mut Rng| [Mat::AmberLight, Mat::Horizon, Mat::Horizon, Mat::Lamp, Mat::RedLight][rng.below(5)];
    let dry = |u: f64, d: f64| noise(u * 0.17 + 30.0, d * 3.2, e ^ 5) + 0.25 * noise(u * 0.7, d * 9.0, e ^ 6) > 0.56;
    for _ in 0..15000 {
        let (u, d) = (rng.range(-0.97, 0.97) * x, rng.unit().powf(0.6) * 0.93);
        if !dry(u, d) { continue; }
        // Streets: lights prefer lines.
        let u = if rng.chance(0.4) { (u / 0.7).floor() * 0.7 + 0.12 * sin(d * 30.0) } else { u };
        let d = if rng.chance(0.45) { (d * 26.0).floor() / 26.0 + 0.012 * sin(u * 1.3) } else { d };
        if d < 0.0 { continue; }
        let r = lerp(0.028, 0.011, d) * rng.range(0.7, 1.5);
        let q = p3(u, y0 + deep * d - 0.25 * deep * (u / x) * (u / x) * d, ground(d) + r + 0.02);
        m.quad(lamp(rng), p3(q.x - r, q.y, q.z - r), p3(q.x + r, q.y, q.z - r), p3(q.x + r, q.y, q.z + r), p3(q.x - r, q.y, q.z + r));
    }
    for i in 0..230 {
        let far = i as f64 / 230.0;
        let d = lerp(0.9, 0.34, far);
        let u = cx + (rng.unit() + rng.unit() + rng.unit() - 1.5) * x * 0.62;
        if abs(u) > x * 0.94 || !dry(u, d) && rng.chance(0.8) { continue; }
        let near = 1.0 - min(abs(u - cx) / (x * 0.5), 1.0);
        let h = rng.range(0.25, 0.8) + 3.4 * near * near * rng.unit() * rng.unit() + if rng.chance(0.06) { 2.0 * near } else { 0.0 };
        let w = rng.range(0.1, 0.26);
        let y = y0 + deep * d - 0.25 * deep * (u / x) * (u / x);
        let z = ground(d);
        let mut b = z;
        for q in 0..3 { let f = 1.0 - 0.24 * q as f64; let t = z + h * [0.55, 0.85, 1.0][q]; m.cube(Mat::Screen, u - w * f, y - w * f, b, u + w * f, y + w * f, t); let mut v = b + 0.03; while v < t - 0.03 { let mut a = u - w * f + 0.018; while a < u + w * f - 0.02 { if rng.chance(0.42) { m.quad(lamp(rng), p3(a, y - w * f - 0.003, v), p3(a + 0.014, y - w * f - 0.003, v), p3(a + 0.014, y - w * f - 0.003, v + 0.02), p3(a, y - w * f - 0.003, v + 0.02)); } a += 0.032; } v += 0.05; } b = t; }
        if near > 0.5 { m.limb(Mat::Screen, p3(u, y, z + h), p3(u, y, z + h * 1.18), 0.012, 0.003, 4); orb(m, Mat::RedLight, p3(u, y, z + h * 1.18), p3(0.014, 0.014, 0.014), 5); }
    }
}

/// Draws the whole room. `sort`: 0 rock, 1 ship, 2 garden, 3 brass.
fn grand(m: &mut Model, a: &At, t: &mut Taken, sort: usize, rng: &mut Rng) {
    let w = way(sort, rng);
    let y = w.yard;
    let e = Edge { cap: w.step, face: w.face, glow: w.glow, yard: Yard { glow: y.trim, ..y }, clad: sort == 1 || sort == 3 };
    // How large it may be between the door's passage and the view.
    let view = max(2.0 * a.y * 0.3, 7.0);
    let (hx, hy) = (a.x - 0.9, a.y - 0.6 - view / 2.0);
    let mut h = Hall {
        c: p2(0.0, -a.y + 1.1 + hy), ex: limit(hx / hy, 0.8, 1.42), s: 1.0,
        wob: [(rng.range(-0.06, 0.06), rng.range(0.0, TAU)), (rng.range(0.02, 0.085), rng.range(0.0, TAU)), (rng.range(0.0, 0.05), rng.range(0.0, TAU)), (rng.range(0.0, 0.035), rng.range(0.0, TAU))],
        sides: (6 + rng.below(5)) as f64, turn: rng.range(0.0, 1.0), facet: if sort == 1 || sort == 3 { rng.range(0.5, 1.0) } else { 0.0 },
        h: a.h - 0.35, zs: 0.0, eye: 0.0, ld: 1.0, crag: if w.rock { rng.range(0.7, 1.05) } else { 0.0 }, seed: rng.next(), wd: 0.1,
    };
    let mut s = 1.0e3;
    for i in 0..200 { let f = i as f64 / 200.0 * TAU; let q = h.shape(f); s = min(s, min(hx / max(abs(h.ex * q * sin(f)), 1e-3), hy / max(abs(q * cos(f)), 1e-3))); }
    h.s = s;
    let rm = h.s;
    h.eye = rm * rng.range(0.2, 0.32);
    let (ring, z1, z2) = (6.0 * ST, 28.0 * ST, 48.0 * ST);
    h.zs = z2 + 0.5;
    h.ld = 0.8 * (h.h - h.zs + rm * 1.1 - h.eye);
    h.wd = 1.45 / (h.ex * h.r(0.0));
    let h = h;
    // The bearings of everything.
    let arc = |f: f64, d: f64| d / h.pace(f, h.r(f) - 0.8);
    let ww = rng.range(0.6, 0.86);
    let mid = PI + rng.range(-0.22, 0.22);
    let (we, wv) = (mid - ww, mid + ww);
    let steps = |z: f64| ((z1 - z) / ST + 0.5).floor() as usize - 1;
    let (ze, zn, zw) = ((8 + rng.below(4)) as f64 * ST, (9 + rng.below(4)) as f64 * ST, (8 + rng.below(4)) as f64 * ST);
    let (ne, nw) = (steps(ze), steps(zw));
    let tread = 0.31;
    let se = arc(we, tread * ne as f64);
    let ge = we - se - rng.range(0.12, 0.3);
    let sw = arc(-TAU + wv, tread * nw as f64);
    let gw = wv - TAU + sw + rng.range(0.12, 0.3);
    let (wide, wide2) = (rng.range(2.9, 3.5), 2.0);
    let sd = 1.55;
    // The second gallery hangs over the door; its stair stands on the first.
    let n2 = 19usize;
    let s2 = arc(gw * 0.5, tread * n2 as f64);
    let left = rng.chance(0.5);
    let (u0, u1) = if left { (max(gw * 0.42, gw + s2 + 0.15), ge * rng.range(0.5, 0.85)) } else { (gw * rng.range(0.5, 0.85), min(ge * 0.42, ge - s2 - 0.15)) };

    let tp = rng.range(0.0, TAU);
    let pit = |f: f64| rm * (0.37 + 0.02 * cos(2.0 * f + tp) + 0.014 * cos(3.0 * f - tp));
    let lip = move |f: f64| h_lip(f, tp);
    let edge = |f: f64| h.r(f) * lip(f);
    let side = |f: f64| -> usize { let f = norm(f, h.wd); if f < we { 0 } else if f < wv { 1 } else { 2 } };
    let zt = [ze, zn, zw];
    let broad = |f: f64| abs(norm(f, h.wd) - mid) > 1.25;
    // Flights up to the terraces.
    let fl: Vec<(f64, f64)> = [(h.wd + we) / 2.0 + rng.range(-0.1, 0.25), mid + rng.range(-0.15, 0.15), (wv + TAU - h.wd) / 2.0 + rng.range(-0.25, 0.1)].iter().map(|f| { let d = 1.35 / h.pace(*f, edge(*f)); (f - d, f + d) }).collect();
    let mut cuts = vec![-h.wd, h.wd, we, wv, TAU - h.wd, mid - 1.25, mid + 1.25];
    for (q, r) in &fl { cuts.push(*q); cuts.push(*r); }
    for i in 0..=ne { cuts.push(we - se * i as f64 / ne as f64); }
    for i in 0..=nw { cuts.push(wv + sw * i as f64 / nw as f64); }
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let fl2 = fl.clone();
    let ground = |md: f64, f: f64| -> Vec<Strip> {
        let md = norm(md, h.wd);
        let r = h.r(f);
        if abs(md) < h.wd { return vec![(pit(f), 0.012, w.pit), (r, 0.012, w.ring)]; }
        let mut v = vec![(pit(f), 0.012, w.pit)];
        let k = side(md);
        let z = zt[k];
        if broad(md) { for j in 1..6 { v.push((pit(f) + 0.36 * j as f64, ST * j as f64, w.step)); } }
        let n = ((z - ring) / ST + 0.5).floor() as usize;
        let ed = edge(f);
        if fl2.iter().any(|q| md > q.0 && md < q.1) { for j in 0..n { v.push((ed - 0.32 * (n - 1 - j) as f64, ring + ST * j as f64, if j == 0 { w.ring } else { w.step })); } } else { let p = pit(f) + if broad(md) { 1.8 } else { 0.0 }; let g = limit((ed - p - 0.5) / 0.6, 0.0, 1.0); for (o, k) in [(0.22, w.ring), (0.27, w.trim), (0.33, w.ring), (0.35, w.trim)] { v.push((p + o * g, ring, k)); } v.push((ed - 0.4 * g, ring, w.ring)); v.push((ed - 0.34 * g, ring, w.trim)); v.push((ed, ring, w.ring)); }
        let climb = if md > we - se && md < we { Some(((we - md) / se * ne as f64).floor()) } else if md > wv && md < wv + sw { Some(((md - wv) / sw * nw as f64).floor()) } else { None };
        match climb { Some(i) => { v.push((r - sd, z, w.deck)); v.push((r + 0.3, z + ST * (i + 1.0), w.step)); } None => v.push((r + 0.3, z, w.deck)) }
        v
    };
    let zero = |_: f64| 0.0;
    floor(m, &h, &cuts, &zero, &ground, None, &e, rng);
    let under = |f: f64, r: f64| -> f64 { for s in ground(f, f) { if r < s.0 { return s.1; } } 0.0 };
    // The first gallery, with the stair to the second upon it.
    let c0 = if left { u0 - s2 } else { u1 };
    let mut cuts = vec![gw, ge, u0, u1];
    for i in 0..=n2 { cuts.push(c0 + s2 * i as f64 / n2 as f64); }
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q1 = |f: f64| h.r(f) - wide - 0.25 * cos(5.0 * f + tp);
    let first = |md: f64, f: f64| -> Vec<Strip> {
        if md < gw || md > ge { return vec![]; }
        let r = h.r(f);
        if md > c0 && md < c0 + s2 { let i = ((md - c0) / s2 * n2 as f64).floor(); let i = if left { i } else { n2 as f64 - 1.0 - i }; return vec![(r - 1.15, z1, w.deck), (r + 0.3, z1 + ST * (i + 1.0), w.step)]; }
        vec![(r + 0.3, z1, w.deck)]
    };
    floor(m, &h, &cuts, &q1, &first, Some(z1 - 0.36), &e, rng);
    let q2 = |f: f64| h.r(f) - wide2 - 0.2 * cos(4.0 * f);
    let second = |md: f64, f: f64| -> Vec<Strip> { if md < u0 || md > u1 { vec![] } else { vec![(h.r(f) + 0.3, z2, w.deck)] } };
    floor(m, &h, &[u0, u1], &q2, &second, Some(z2 - 0.36), &e, rng);

    // ------------------------------------------------------------ the wall
    let bays = |a: f64, b: f64| -> usize { max((h.pace((a + b) / 2.0, h.r((a + b) / 2.0)) * (b - a) / 2.9 + 0.4).floor(), 1.0) as usize };
    let mut ribs: Vec<(f64, f64)> = Vec::new();
    let mut all: Vec<(f64, f64, f64)> = Vec::new();
    let door = (-h.wd, h.wd);
    let mut parts = vec![(h.wd, we - se), (we - se, we), (wv, wv + sw), (wv + sw, TAU - h.wd)];
    parts.retain(|q| q.1 - q.0 > 0.03);
    let mut turn = rng.below(w.bays.len());
    // The ways on: a slide that leaves through the wall on each side of the
    // door, and one that comes in high over a stair, or in the garden, where
    // the air belongs to its own slide, at the foot of the wall.
    let mut ways: Vec<Gate> = Vec::new();
    for (q, (a, b)) in parts.iter().enumerate() {
        let n = bays(*a, *b);
        let gate = |i: usize| -> u8 { if q == 1 { if i == n / 2 && sort != 2 { 2 } else { 0 } } else if q == 2 { 0 } else if sort == 2 && q == 0 && n > 2 && i == n - 1 { 3 } else if i == n / 2 { 1 } else { 0 } };
        for i in 0..n {
            let (f0, f1) = (lerp(*a, *b, i as f64 / n as f64), lerp(*a, *b, (i + 1) as f64 / n as f64));
            let mf = (f0 + f1) / 2.0;
            let l = h.pace(mf, h.r(mf)) * (f1 - f0);
            let s = |u: f64, v: f64, o: f64| h.shell(f1 - (f1 - f0) * u / l, v, o);
            let zf = zt[side(mf)] - 0.05;
            let g = norm2(mf);
            let has1 = g > gw && g < ge;
            let has2 = g > u0 && g < u1;
            turn += 1;
            let kind = w.bays[turn % w.bays.len()];
            let climbing = q == 1 || q == 2;
            let way = gate(i);
            if way == 1 || way == 3 { ways.push(portal(m, &h, &w, &s, mf, l, zf, z1 - 0.36, way)); } else { bay(m, &w, &s, l, zf, z1 - 0.36, if climbing { if w.rock { 5 } else { 0 } } else { kind }, rng); }
            sheet(m, w.wall, &s, 0.0, l, z1 - 0.36, z1, 0.0, 0.5, 0);
            let k2 = w.bays[(turn * 2 + 1) % w.bays.len()];
            let k2 = if climbing { [2, 6, 4][turn % 3] } else if g > c0 && g < c0 + s2 { 2 } else { k2 };
            if way == 2 { ways.push(portal(m, &h, &w, &s, mf, l, z1, z2 - 0.36, 2)); } else { bay(m, &w, &s, l, z1, z2 - 0.36, k2, rng); }
            let _ = (has1, has2);
            bay(m, &w, &s, l, z2 - 0.36, h.zs, 5, rng);
            all.push((f0, f1, l));
            ribs.push((f0, zf));
            if i + 1 == n { ribs.push((f1, zf)); }
        }
    }
    {
        // Over the door.
        let l = h.pace(0.0, h.r(0.0)) * 2.0 * h.wd;
        let s = |u: f64, v: f64, o: f64| h.shell(door.1 - 2.0 * h.wd * u / l, v, o);
        bay(m, &w, &s, l, 2.9, z1 - 0.36, 5, rng);
        sheet(m, w.wall, &s, 0.0, l, z1 - 0.36, z1, 0.0, 0.5, 0);
        bay(m, &w, &s, l, z1, z2 - 0.36, 1, rng);
        bay(m, &w, &s, l, z2 - 0.36, h.zs, 5, rng);
        all.push((door.0, door.1, l));
        // The passage: a throat of ribs from the door into the room.
        m.el(Kind::Vault, "passage");
        let (y0, y1) = (-a.y - 0.02, h.at(0.0, h.r(0.0), 0.0).y + 0.35);
        let n = max(ceil((y1 - y0) / 0.4), 2.0) as usize;
        let prof = |q: f64| -> Vec<V2> { let mut v = vec![p2(-1.42 + q, 0.0)]; for i in 0..=14 { let e = PI - PI * i as f64 / 14.0; v.push(p2((1.42 - q) * cos(e) * if abs(cos(e)) > 0.99 { 1.0 } else { 1.0 }, 1.5 + (1.4 - q) * sin(e))); } v.push(p2(1.42 - q, 0.0)); v };
        let g: Vec<Vec<V3>> = (0..=n).map(|i| prof(0.0).iter().map(|v| p3(v.x, lerp(y0, y1, i as f64 / n as f64), v.y)).collect()).collect();
        m.grid(w.wall, &g, false, 0);
        m.quad(w.ring, p3(-1.45, y0, 0.016), p3(1.45, y0, 0.016), p3(1.45, y1 + 0.6, 0.016), p3(-1.45, y1 + 0.6, 0.016));
        for i in 0..=n { let v = lerp(y0 + 0.06, y1, i as f64 / n as f64); for (k, q, d) in [(w.rib, 0.09, 0.07), (w.glow, 0.1, 0.012)] { let c = prof(q); for j in 0..c.len() - 1 { m.bar(k, p3(c[j].x, v, c[j].y), p3(c[j + 1].x, v, c[j + 1].y), d, if q > 0.095 { 0.012 } else { 0.1 }); } } }
    }
    // Swing both decorated leaves inward around their outside jambs.
    m.el(Kind::Door, "door of the great room");
    {
        let y = -a.y + 0.1;
        for s in [-1.0, 1.0] {
            let saved = m.seat(s * (1.42 - y), y + 1.42, 0.0, if s < 0.0 { 1 } else { 3 });
            let (x0, x1) = if s < 0.0 { (-1.42, -0.006) } else { (0.006, 1.42) };
            m.cube(if w.rock || sort == 3 { Mat::DarkTimber } else { w.rib }, x0, y - 0.07, 0.0, x1, y, 3.0);
            for (z0, z1) in [(0.25, 1.0), (1.15, 1.9), (2.05, 2.7)] { pad(m, w.trim, p3(x0 + 0.16, y - 0.01, z0), p3(x1 - 0.16, y + 0.035, z1), 0.02, 0.0); pad(m, if w.rock || sort == 3 { Mat::Walnut } else { w.yard.under }, p3(x0 + 0.21, y - 0.01, z0 + 0.05), p3(x1 - 0.21, y + 0.045, z1 - 0.05), 0.02, 0.0); }
            pipe(m, Mat::Gold, &[p3(s * 0.1, y, 0.85), p3(s * 0.1, y + 0.09, 0.88), p3(s * 0.1, y + 0.09, 1.42), p3(s * 0.1, y, 1.45)], 0.016, 10);
            m.frame = saved;
        }
    }
    // The great opening.
    {
        let l = h.pace(mid, h.r(mid)) * (wv - we);
        let s = |u: f64, v: f64, o: f64| h.shell(wv - (wv - we) * u / l, v, o);
        let (v0, v1) = (zn - 0.05, h.zs);
        let c = p2(l / 2.0, lerp(v0, v1, 0.42));
        let up = v1 - c.y;
        let n = [2.6, 5.0, 2.0, 2.3][sort];
        let hw = l / 2.0 - if w.rock { 0.9 } else { 0.35 };
        let dn = c.y - v0;
        let reach = arch(hw, up - 0.45, dn - 0.03, n);
        m.el(Kind::Wall, "great opening");
        let line = opening(m, &s, w.wall, if w.rock { w.wall } else { w.rib }, c, p2(l / 2.0, up), &|x, y| reach(x, y), if w.rock { 1.5 } else { 0.8 }, if w.rock { 9 } else { 3 });
        // `opening` closes a field that is as high below its middle as above; what is too much lies under the floor.
        if !w.rock {
            moulding(m, w.rib, &s, &line, c, 0.3, 0.22);
            moulding(m, w.trim, &s, &line, c, 0.1, 0.3);
            m.el(Kind::Window, "bars of the great window");
            let k = max((2.0 * hw / 2.1).floor(), 3.0) as usize;
            for i in 1..k { let x = -hw + 2.0 * hw * i as f64 / k as f64; let q = (up - 0.45) * (1.0 - (abs(x) / hw).powf(n)).max(0.0).powf(1.0 / n); let mut v = v0; while v < c.y + q - 0.02 { let e = min(v + 0.7, c.y + q); m.bar(w.trim, s(c.x + x, v, -0.35), s(c.x + x, e, -0.35), 0.075, 0.16); v = e; } }
            let mut v = v0 + 1.25;
            while v < c.y + up - 0.7 { let q = if v > c.y { hw * (1.0 - ((v - c.y) / (up - 0.45)).powf(n)).max(0.0).powf(1.0 / n) } else { hw }; let k = 16; for i in 0..k { m.bar(w.trim, s(c.x - q + 2.0 * q * i as f64 / k as f64, v, -0.35), s(c.x - q + 2.0 * q * (i + 1) as f64 / k as f64, v, -0.35), 0.05, 0.11); } v += 1.55; }
        } else {
            // A pier of rock left standing in it.
            let f = mid + ww * rng.range(0.2, 0.42) * if rng.chance(0.5) { 1.0 } else { -1.0 };
            crag(m, &h, f, h.r(f) + 0.2, zn - 0.2, h.zs + 0.9, w.wall, rng);
        }
        let pts: Vec<V3> = (0..=40).map(|i| { let f = lerp(we + 0.03, wv - 0.03, i as f64 / 40.0); h.at(f, h.r(f) - 0.16, zn) }).collect();
        rail(m, &pts, if sort == 0 || sort == 3 { 0 } else { 1 }, &w);
        all.push((we, wv, l));
        ribs.push((we, zn)); ribs.push((wv, zn));
        let yy = h.at(mid, h.r(mid), 0.0).y;
        city(m, a.x - 0.05, yy - h.r(mid) * 0.32, a.y - 0.03, zn + 1.5, a.h - 0.12, h.at(mid, h.r(mid) * rng.range(0.7, 1.2), 0.0).x + rng.range(-2.0, 2.0), rng);
    }
    // ----------------------------------------------------------- the dome
    m.el(Kind::Vault, "dome");
    let top = h.zs + h.ld;
    for (f0, f1, l) in &all {
        let n = max((l / 3.2 + 0.3).floor(), 1.0) as usize;
        for q in 0..n {
            let (f0, f1) = (lerp(*f0, *f1, q as f64 / n as f64), lerp(*f0, *f1, (q + 1) as f64 / n as f64));
            let l = l / n as f64;
            let s = |u: f64, v: f64, o: f64| h.shell(f1 - (f1 - f0) * u / l, v, o);
            // Behind the seam between wall and vault lies more rock, so no light comes through it.
            if w.rock { sheet(m, w.wall, &s, -0.3, l + 0.3, h.zs - 0.4, h.zs + 0.5, -0.16, 0.3, 0); sheet(m, w.wall, &s, 0.0, l, h.zs, top, 0.0, 0.3, 0); continue; }
            if q > 0 { ribs.push((f0, h.zs)); }
            let rows = 4;
            for j in 0..rows {
                let (v0, v1) = (lerp(h.zs, top, j as f64 / rows as f64), lerp(h.zs, top, (j + 1) as f64 / rows as f64));
                coffer(m, &s, 0.0, l, v0, v1, &w, j % 2 == 0, rng);
            }
        }
    }
    // Ribs from the floor over into the eye.
    m.el(Kind::Column, "rib");
    if !w.rock {
        for (f, z) in &ribs {
            let n = 34;
            let lw = |v: f64| lerp(0.17, 0.09, limit((v - z) / (top - z), 0.0, 1.0)) / h.pace(*f, h.r(*f));
            let d = |v: f64| 0.2 + 0.26 * smooth(limit((v - h.zs + 2.5) / 2.5, 0.0, 1.0)) * (1.0 - 0.6 * smooth(limit((v - h.zs) / h.ld, 0.0, 1.0)));
            for i in 0..n {
                let (v0, v1) = (lerp(*z, top, i as f64 / n as f64), lerp(*z, top, (i + 1) as f64 / n as f64));
                for (k, a, b, g) in [(w.rib, 1.0, 1.0, 0.0), (w.trim, 0.42, 0.42, 0.03)] {
                    let q = |e: f64, v: f64, o: f64| h.shell(f - e * lw(v), v, o);
                    let (o0, o1) = (d(v0) + g, d(v1) + g);
                    m.quad(k, q(-a, v0, o0), q(b, v0, o0), q(b, v1, o1), q(-a, v1, o1));
                    m.quad(k, q(-a * 1.25, v0, 0.0), q(-a, v0, o0), q(-a, v1, o1), q(-a * 1.25, v1, 0.0));
                    m.quad(k, q(b, v0, o0), q(b * 1.25, v0, 0.0), q(b * 1.25, v1, 0.0), q(b, v1, o1));
                }
                if i % 3 == 1 { let q = h.shell(*f, v0, d(v0) + 0.03); let q1 = h.shell(*f, v0, d(v0) + 0.05); m.limb(Mat::Chrome, q, q1, 0.03, 0.024, 8); }
            }
        }
        // A ledge at the springing, with light lying in it.
        m.el(Kind::Ornament, "ledge of light");
        let n = 150;
        for i in 0..n {
            let (f0, f1) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
            for (k, v0, o0, v1, o1) in [(w.rib, -0.12, 0.0, -0.05, 0.42), (w.rib, -0.05, 0.42, 0.1, 0.42), (w.rib, 0.1, 0.42, 0.1, 0.36), (if w.day { Mat::Daylight } else { w.glow }, 0.0, 0.32, 0.0, 0.1)] { m.quad(k, h.shell(f1, h.zs + v0, o0), h.shell(f0, h.zs + v0, o0), h.shell(f0, h.zs + v1, o1), h.shell(f1, h.zs + v1, o1)); }
        }
    }
    // Lamps on the piers that wash the wall upwards and downwards.
    m.el(Kind::Ornament, "wall lamp");
    for (f, z) in &ribs {
        if *z > zn + 0.5 { continue; }
        for z in [z + 2.05, z1 + 2.0] {
            let q = h.shell(*f, z, if w.rock { 0.16 } else { 0.42 });
            let b = h.shell(*f, z, 0.0);
            m.bar(w.trim, b, q, 0.06, 0.06);
            m.lathe(w.trim, q.x, q.y, &[(0.06, z - 0.2), (0.085, z - 0.2), (0.085, z + 0.2), (0.06, z + 0.2)], 18, 0.0, TAU, 2);
            for (a, s) in [(z - 0.17, 0.08), (z + 0.17, 0.08)] { m.lathe(Mat::Lamp, q.x, q.y, &[(0.0, a), (s, a)], 14, 0.0, TAU, 0); }
        }
    }
    // By night light lies along the foot of the wall and climbs it.
    if !w.day {
        m.el(Kind::Ornament, "light at the foot of the wall");
        let n = 160;
        for i in 0..n {
            let (f0, f1) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
            let g = norm(f0, h.wd);
            if g < h.wd + 0.03 || g > we - se - 0.03 && g < wv + sw + 0.03 { continue; }
            for z in [zt[side(g)], z1] {
                if z == z1 && !(norm2(g) > gw && norm2(g) < ge) || z == z1 && norm2(g) > c0 && norm2(g) < c0 + s2 { continue; }
                let o = if w.rock { 0.5 } else { 0.2 };
                let k = if sort == 1 { w.glow } else { Mat::AmberLight };
                m.quad(k, h.shell(f0, z + 0.05, o + 0.03), h.shell(f1, z + 0.05, o + 0.03), h.shell(f1, z + 0.05, o), h.shell(f0, z + 0.05, o));
                m.quad(w.trim, h.shell(f1, z, o + 0.045), h.shell(f0, z, o + 0.045), h.shell(f0, z + 0.075, o + 0.045), h.shell(f1, z + 0.075, o + 0.045));
            }
        }
    }
    the_eye(m, &h, &w, sort, rng);
    // --------------------------------------------------- under the galleries
    for (c0, c1, zb, q, gap) in [(gw, ge, z1 - 0.36, &q1 as &dyn Fn(f64) -> f64, 3.6), (u0, u1, z2 - 0.36, &q2 as &dyn Fn(f64) -> f64, 4.4)] {
        let n = max((h.pace(0.0, h.r(0.0)) * (c1 - c0) / gap).floor(), 2.0) as usize;
        for i in 0..=n {
            let f = lerp(c0 + 0.02, c1 - 0.02, i as f64 / n as f64);
            if abs(f) < h.wd + 0.06 { continue; }
            let r = q(f) + 0.3;
            let foot = if zb < z1 { under(norm(f, h.wd), r) } else { z1 };
            let v = h.at(f, r, foot);
            post(m, v, zb - foot, sort, &w);
            m.el(Kind::Beam, "bracket");
            for k in 0..8 { let (e0, e1) = (k as f64 / 8.0, (k + 1) as f64 / 8.0); let g = |e: f64| h.at(f, lerp(q(f) + 0.05, h.r(f), e), zb - 0.05 - 0.2 * (1.0 - smooth(min(e * 2.0, 1.0)))); m.bar(w.rib, g(e0), g(e1), 0.12, 0.14); }
        }
        m.el(Kind::Ornament, "lamps under the gallery");
        let n = n * 2;
        for i in 0..n { let f = lerp(c0, c1, (i as f64 + 0.5) / n as f64); for k in [0.35, 0.72] { let v = h.at(f, lerp(q(f), h.r(f), k), zb); m.lathe(w.trim, v.x, v.y, &[(0.07, zb), (0.085, zb - 0.03), (0.055, zb - 0.03)], 14, 0.0, TAU, 2); m.lathe(Mat::Lamp, v.x, v.y, &[(0.0, zb - 0.022), (0.055, zb - 0.022)], 14, 0.0, TAU, 0); } }
        // Rails and what hangs over them.
        let n = max(ceil(h.pace(0.0, h.r(0.0)) * (c1 - c0) / 0.5), 3.0) as usize;
        let pts: Vec<V3> = (0..=n).map(|i| { let f = lerp(c0, c1, i as f64 / n as f64); h.at(f, q(f) + 0.09, zb + 0.36) }).collect();
        // Where a slide begins there is no rail.
        let gap = if sort == 2 && zb > z1 { let e = 1.0 / h.pace(0.0, h.r(0.0)); Some((((u0 + 0.16 - e - c0) / (c1 - c0) * n as f64).max(0.0) as usize, ((u0 + 0.16 + e - c0) / (c1 - c0) * n as f64).ceil() as usize)) } else { None };
        let k = if sort == 1 || sort == 2 { 1 } else { 0 };
        match gap { Some((a, b)) => { if a > 0 { rail(m, &pts[..=a], k, &w); } if b < n { rail(m, &pts[b..], k, &w); } } None => rail(m, &pts, k, &w) }
        for i in 0..n { if rng.chance(if sort == 2 { 0.5 } else { 0.16 }) { let l = rng.range(0.6, 2.2); hang(m, p3(pts[i].x, pts[i].y, pts[i].z + 0.02), l, rng); } }
    }
    // Outer strings of the stairs along the wall get a rail as well.
    for (a, b, za, zb, q, on) in [(we, we - se, ze, z1, sd, true), (wv, wv + sw, zw, z1, sd, true), (if left { c0 } else { c0 + s2 }, if left { c0 + s2 } else { c0 }, z1, z2, 1.15, false)] {
        let _ = on;
        let pts: Vec<V3> = (0..=22).map(|i| { let e = i as f64 / 22.0; let f = lerp(a, b, e); h.at(f, h.r(f) - q + 0.05, lerp(za, zb, e) + 0.08) }).collect();
        rail(m, &pts, if sort == 1 || sort == 2 { 1 } else { 0 }, &w);
    }
    let hue = [Mat::Lagoon, Mat::Coral, Mat::Citrus, Mat::Violet, Mat::Lime][rng.below(5)];
    let below = |x: f64, y: f64| { let (dx, dy) = ((x - h.c.x) / h.ex, y - h.c.y); let f = angle(dx, -dy); under(norm(f, h.wd), root(dx * dx + dy * dy)) };
    let mut keep: Vec<(V2, f64)> = Vec::new();
    let mut n_out = 0;
    for g in &ways {
        let at_ = |d: f64, z: f64| p3(g.o.x + g.d.x * d, g.o.y + g.d.y * d, z);
        let z = g.o.z;
        let pts: Vec<V3> = match g.sort {
            // Down and away: a funnel in the alcove, then a tube into the dark.
            1 => vec![at_(0.45, z + 0.05), at_(1.0, z + 0.02), at_(2.0, z - 0.22), at_(3.2, z - 0.68), at_(4.6, z - 1.3), at_(6.0, z - 1.92), at_(7.4, z - 2.54)],
            3 => vec![at_(7.0, z + 2.5), at_(5.6, z + 1.85), at_(4.2, z + 1.2), at_(2.8, z + 0.6), at_(1.4, z + 0.22), at_(0.0, z + 0.08), at_(-1.6, z + 0.05)],
            _ => {
                let zc = z - 0.62;
                let mut v = vec![at_(7.0, zc + 1.9), at_(5.2, zc + 1.4), at_(3.4, zc + 0.9), at_(1.6, zc + 0.42), at_(0.0, zc + 0.04)];
                let bend = 2.4;
                let ra = h.r(g.f) * 0.6 + bend;
                let mut f1 = g.f;
                for i in 0..=5 { let e = i as f64 / 5.0 * PI / 2.0; let r = ra - bend * sin(e); f1 = g.f + bend * (1.0 - cos(e)) / h.pace(g.f, r); v.push(h.at(f1, r, zc - 0.22 - 0.16 * i as f64)); }
                let end = max(fl[2].0 - 0.3, f1 + 1.0);
                let n = max(((end - f1) / 0.3).floor(), 4.0) as usize;
                for i in 1..=n { let e = i as f64 / n as f64; let f = lerp(f1, end, e); v.push(h.at(f, h.r(f) * 0.6, lerp(zc - 1.02, ring + 0.06, 0.45 * e + 0.55 * e * (2.0 - e)))); }
                let l = v[v.len() - 1];
                for e in [0.0, 0.1, 0.22] { let q = h.at(end + e, h.r(end + e) * 0.6, 0.0); keep.push((p2(q.x, q.y), 1.0)); }
                let _ = l;
                v
            }
        };
        if g.sort != 2 { for d in [-0.4, -1.7, -2.8] { let q = at_(d, 0.0); keep.push((p2(q.x, q.y), 1.0)); } }
        let line = sf::wire(&pts, 14);
        let deep = g.sort == 1;
        sf::flume(m, &line, 0.62, hue, &|e| if deep { e > 1.0 } else if g.sort == 3 { true } else { e < 9.0 || (e / 8.0) as i64 % 3 == 2 }, &below, if deep { (true, false) } else { (false, true) });
        let mut t = String::new();
        for v in line.iter().step_by(4).chain(line.last()) { let q = m.world(p2(v.x, v.y)); t.push_str(&format!("{:.3},{:.3},{:.3};", q.x, q.y, v.z + m.frame.z)); }
        n_out += deep as usize;
        m.fact(&if deep { format!("slide down {n_out}") } else { "slide in".to_string() }, t);
    }
    let shown: Vec<(u8, V3, V2)> = ways.iter().map(|g| (g.sort, g.o, g.d)).collect();
    let gates: Vec<f64> = ways.iter().filter(|g| g.sort != 2).map(|g| g.f).collect();
    furnish(m, &h, &w, sort, Plan { keep: &keep, gates: &gates, pit: &pit, edge: &edge, zt, ring, z1, z2, mid, we, wv, se, sw, gw, ge, u0, u1, c0, s2, q1: &q1, q2: &q2, fl: &fl, under: &under }, rng);
    t.push((p2(0.0, 0.0), root(a.x * a.x + a.y * a.y)));
    // Where one should stand to see it.
    let mut look = |m: &mut Model, n: &str, f: f64, r: f64, z: f64, to: V3| { let v = h.at(f, r, z); let (p, q) = (m.world(p2(v.x, v.y)), m.world(p2(to.x, to.y))); let z = v.z + m.frame.z; crate::complex::stand(m, n, p3(p.x, p.y, z), q); };
    let name = NAMES[sort];
    let far = h.at(mid, h.r(mid), 0.0);
    for (sort, o, d) in &shown { let (b, u, z) = if *sort == 2 { (9.0, 0.6, 1.75) } else { (2.5, 0.7, o.z + 1.6) }; let eye = p3(o.x - d.x * b - d.y * u, o.y - d.y * b + d.x * u, z); let (p, q) = (m.world(p2(eye.x, eye.y)), m.world(p2(o.x, o.y))); let z = eye.z + m.frame.z; crate::complex::stand(m, if *sort == 1 { "Way-down" } else { "Way-in" }, p3(p.x, p.y, z), q); }
    look(m, &format!("Gallery of the {name}"), if left || sort == 2 { u1 * 0.8 } else { u0 * 0.8 }, q2(0.0) + 0.16, z2 + 1.75, h.at(mid, h.r(mid) * 0.4, 0.0));
    look(m, &format!("Pit of the {name}"), 0.05, pit(0.0) + 1.4, 1.65, far);
    look(m, &format!("Terrace of the {name}"), wv - 0.25, h.r(wv) - 1.3, zn + 1.75, h.at(ge * 0.6, h.r(0.3) * 0.8, 0.0));
    look(m, &format!("Corner of the {name}"), we - se - 0.1, edge(we - se) + 0.3, ze + 1.7, h.at(-0.9, h.r(0.3) * 0.9, 0.0));
}
const NAMES: [&str; 4] = ["cave home", "star house", "garden hall", "brass house"];
fn norm(f: f64, wd: f64) -> f64 { f - TAU * ((f + wd) / TAU).floor() }
fn norm2(f: f64) -> f64 { f - TAU * ((f + PI) / TAU).floor() }
fn h_lip(f: f64, tp: f64) -> f64 { 0.69 + 0.028 * cos(3.0 * f + tp) + 0.02 * cos(5.0 * f - tp) }

/// A sunk field of the dome: two steps back, light round it, and in the
/// middle a boss, a lamp or a grille.
fn coffer(m: &mut Model, s: Skin, u0: f64, u1: f64, v0: f64, v1: f64, w: &Way, lit: bool, rng: &mut Rng) {
    m.el(Kind::Vault, "coffer");
    let (a, b) = (min((u1 - u0) * 0.13, 0.34), min((v1 - v0) * 0.13, 0.3));
    let ring = |m: &mut Model, k: Mat, q0: f64, o0: f64, q1: f64, o1: f64| {
        let c = |q: f64| [(u0 + a * q, v0 + b * q), (u1 - a * q, v0 + b * q), (u1 - a * q, v1 - b * q), (u0 + a * q, v1 - b * q)];
        let (x, y) = (c(q0), c(q1));
        for i in 0..4 { let j = (i + 1) % 4; let n = 5; for e in 0..n { let (t0, t1) = (e as f64 / n as f64, (e + 1) as f64 / n as f64); let g = |c: &[(f64, f64); 4], t: f64, o: f64| s(lerp(c[i].0, c[j].0, t), lerp(c[i].1, c[j].1, t), o); m.quad(k, g(&x, t0, o0), g(&x, t1, o0), g(&y, t1, o1), g(&y, t0, o1)); } }
    };
    ring(m, w.wall, 0.0, 0.0, 1.0, 0.0);
    ring(m, w.trim, 0.92, 0.0, 0.92, 0.05); ring(m, w.trim, 0.92, 0.05, 1.12, 0.03);
    ring(m, w.wall, 1.0, 0.0, 1.0, -0.2);
    ring(m, if lit { w.glow } else { w.trim }, 1.0, -0.2, 1.22, -0.2);
    ring(m, w.wall, 1.22, -0.2, 1.7, -0.2);
    ring(m, w.wall, 1.7, -0.2, 1.7, -0.38);
    let (p0, p1, r0, r1) = (u0 + a * 1.7, u1 - a * 1.7, v0 + b * 1.7, v1 - b * 1.7);
    let deep = |u: f64, v: f64, o: f64| s(u, v, o - 0.38);
    sheet(m, w.yard.under, &deep, p0, p1, r0, r1, 0.0, 0.5, 0);
    if e_clad(w) && p1 - p0 > 0.5 { clad(m, &w.yard, &deep, p0, p1, r0, r1, 0.9, rng); } else { let n = max(((p1 - p0) / 0.09).floor(), 2.0) as usize; for i in 0..n { let u = lerp(p0, p1, (i as f64 + 0.5) / n as f64); plate(m, w.deckwood(), &deep, u - 0.025, u + 0.025, r0, r1, 0.0, 0.05); } }
}
fn e_clad(w: &Way) -> bool { w.yard.shell == w.wall || w.deck == Mat::Walnut }

/// The eye of the dome and what hangs from it.
fn the_eye(m: &mut Model, h: &Hall, w: &Way, sort: usize, rng: &mut Rng) {
    let z = h.h;
    let n = 72;
    let g = |f: f64, r: f64, z: f64| h.at(f, h.eye * r, z);
    m.el(Kind::Window, "eye of the dome");
    let top = z + 0.24;
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
        for (k, r0, z0, r1, z1) in [(w.rib, 1.12, z - 0.2, 0.92, z - 0.26), (w.rib, 0.92, z - 0.26, 0.92, z + 0.02), (w.glow, 0.92, z + 0.02, 0.9, z + 0.1), (w.rib, 0.9, z + 0.1, 0.9, top)] { m.quad(k, g(b, r0, z0), g(a, r0, z0), g(a, r1, z1), g(b, r1, z1)); }
        m.tint = if w.day { 0 } else { 70 }; m.tri(if w.day { Mat::Daylight } else { Mat::Dusk }, g(0.0, 0.0, top), g(b, 0.9, top), g(a, 0.9, top)); m.tint = 0;
    }
    for i in 0..12 { let f = i as f64 / 12.0 * TAU; m.bar(w.trim, g(f, 0.3, z), g(f, 0.92, z - 0.05), 0.06, 0.1); }
    for r in [0.3, 0.62] { for i in 0..n { m.bar(w.trim, g(i as f64 / n as f64 * TAU, r, z), g((i + 1) as f64 / n as f64 * TAU, r, z), 0.06, 0.1); } }
    m.el(Kind::Furniture, "great lamp");
    let hoop = |m: &mut Model, r: f64, z: f64, t: f64, e: f64, k: Mat| {
        let q = |f: f64, r: f64, dz: f64| { let v = p3(r * cos(f), r * sin(f), r * t * sin(f + e) + dz); p3(h.c.x + v.x, h.c.y + v.y, z + v.z) };
        let n = 80;
        for i in 0..n { let (a, b) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU); let c = [(r - 0.07, 0.0), (r + 0.07, 0.0), (r + 0.07, 0.12), (r - 0.07, 0.12)]; for j in 0..4 { let (p, s) = (c[j], c[(j + 1) % 4]); m.quad(k, q(a, p.0, p.1), q(b, p.0, p.1), q(b, s.0, s.1), q(a, s.0, s.1)); } m.quad(Mat::Lamp, q(b, r - 0.05, -0.004), q(b, r + 0.05, -0.004), q(a, r + 0.05, -0.004), q(a, r - 0.05, -0.004)); }
        for i in 0..4 { let f = i as f64 * PI / 2.0 + 0.4; m.limb(Mat::DarkMetal, q(f, r, 0.1), p3(h.c.x + 0.25 * r * cos(f), h.c.y + 0.25 * r * sin(f), h.h - 0.05), 0.008, 0.008, 4); }
    };
    match sort {
        1 => for (i, r) in [2.6, 1.9, 1.2].iter().enumerate() { hoop(m, *r, 7.0 + 0.9 * i as f64, rng.range(0.03, 0.14), rng.range(0.0, 6.0), w.rib); },
        2 => {}
        _ => for i in 0..26 { let (f, r) = (i as f64 * 2.4, 0.28 * root(i as f64) + 0.15); let q = h.at(f, r, 5.4 + 0.11 * i as f64 + rng.range(-0.4, 0.4)); m.limb(Mat::DarkMetal, q, p3(q.x, q.y, h.h), 0.006, 0.006, 4); let r = rng.range(0.09, 0.17); m.lathe(w.trim, q.x, q.y, &[(0.02, q.z + 0.16), (r * 0.5, q.z + 0.1), (r, q.z - 0.06), (r * 0.94, q.z - 0.06), (r * 0.42, q.z + 0.09)], 16, 0.0, TAU, 1); orb(m, Mat::Lamp, p3(q.x, q.y, q.z - 0.03), p3(0.12, 0.12, 0.13), 14); },
    }
}
/// What carries a gallery.
fn post(m: &mut Model, v: V3, h: f64, sort: usize, w: &Way) {
    m.el(Kind::Column, "post of the gallery");
    let z = v.z;
    match sort {
        0 => { let k = 11; let n = 14; let g: Vec<Vec<V3>> = (0..=k).map(|j| { let t = j as f64 / k as f64; let r = 0.24 + 0.3 * pow4(1.0 - t) + 0.42 * pow4(t); (0..n).map(|i| { let a = i as f64 / n as f64 * TAU; let q = r * (0.8 + 0.45 * noise(cos(a) * 1.7 + v.x + 50.0, sin(a) * 1.7 + t * 4.0 + 50.0, 7)); p3(v.x + q * cos(a), v.y + q * sin(a), z + h * t) }).collect() }).collect(); m.grid(w.wall, &g, true, 0); }
        1 => { for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { m.limb(w.rib, p3(v.x + a * 0.13, v.y + b * 0.13, z), p3(v.x + a * 0.13, v.y + b * 0.13, z + h), 0.045, 0.045, 12); } for i in 0..5 { let q = z + h * (0.06 + 0.22 * i as f64); m.drum(w.trim, v.x, v.y, 0.23, q, q + 0.06, 24); } m.limb(w.glow, p3(v.x, v.y, z + 0.1), p3(v.x, v.y, z + h - 0.1), 0.035, 0.035, 10); }
        2 => m.lathe(w.rib, v.x, v.y, &(0..=16).map(|i| { let t = i as f64 / 16.0; (0.13 + 0.16 * pow4(1.0 - t) + 0.75 * pow4(t) * t, z + h * t) }).collect::<Vec<_>>(), 32, 0.0, TAU, 1),
        _ => { m.lathe(w.trim, v.x, v.y, &[(0.26, 0.0), (0.26, 0.05), (0.2, 0.07), (0.2, 0.12), (0.13, 0.16), (0.12, 0.8), (0.15, 0.82), (0.15, 0.84), (0.12, 0.86), (0.16, 0.93), (0.3, 1.0)].map(|(r, t)| (r, z + h * t)), 28, 0.0, TAU, 2); for i in 0..12 { let a = i as f64 / 12.0 * TAU; m.limb(w.rib, p3(v.x + 0.125 * cos(a), v.y + 0.125 * sin(a), z + h * 0.17), p3(v.x + 0.12 * cos(a), v.y + 0.12 * sin(a), z + h * 0.79), 0.018, 0.018, 6); } }
    }
}
fn pow4(t: f64) -> f64 { t * t * t * t }
/// A pier of living rock from floor to roof, narrowest at its waist.
fn crag(m: &mut Model, h: &Hall, f: f64, r: f64, z0: f64, z1: f64, k: Mat, rng: &mut Rng) {
    m.el(Kind::Column, "pier of rock");
    let q = h.at(f, r, 0.0);
    let e = rng.next();
    let (n, j) = (54, 46);
    let g: Vec<Vec<V3>> = (0..=j).map(|j_| { let t = j_ as f64 / j as f64; let b = 0.75 + 1.3 * (1.0 - t).powf(3.0) + 1.9 * t.powf(3.5); (0..n).map(|i| { let a = i as f64 / n as f64 * TAU; let (c, s) = (cos(a), sin(a)); let u = |k: f64, x: u64| noise(c * k + t * 1.3 * k + 30.0, s * k + t * 0.5 * k + 30.0, e ^ x); let r = b * (0.72 + 0.5 * u(1.2, 1) + 0.3 * (1.0 - abs(2.0 * u(3.4, 2) - 1.0)) + 0.1 * u(9.0, 3)); p3(q.x + 0.5 * sin(t * 2.4) + r * c * 1.15, q.y + r * s, lerp(z0, z1, t)) }).collect() }).collect();
    m.grid(k, &g, true, 0);
}

struct Plan<'a> { keep: &'a [(V2, f64)], gates: &'a [f64], pit: &'a dyn Fn(f64) -> f64, edge: &'a dyn Fn(f64) -> f64, zt: [f64; 3], ring: f64, z1: f64, z2: f64, mid: f64, we: f64, wv: f64, se: f64, sw: f64, gw: f64, ge: f64, u0: f64, u1: f64, c0: f64, s2: f64, q1: &'a dyn Fn(f64) -> f64, q2: &'a dyn Fn(f64) -> f64, fl: &'a [(f64, f64)], under: &'a dyn Fn(f64, f64) -> f64 }

fn furnish(m: &mut Model, h: &Hall, w: &Way, sort: usize, q: Plan, rng: &mut Rng) {
    let mut t: Taken = q.keep.to_vec();
    // Nothing stands where one stops to look.
    for (f, r) in [(q.wv - 0.25, h.r(q.wv) - 1.3), (q.we - q.se - 0.1, (q.edge)(q.we - q.se) + 0.3), (0.05, (q.pit)(0.0) + 1.4)] { let v = h.at(f, r, 0.0); t.push((p2(v.x, v.y), 1.5)); }
    let free = |t: &Taken, v: V3, r: f64| !t.iter().any(|q| dist2(q.0, p2(v.x, v.y)) < q.1 + r);
    let cloth = p::cloth(rng);
    // ---- the pit
    let c = h.at(q.mid, 0.0, 0.0);
    if sort == 2 {
        // Water under a tree, inside a rim one can sit on, and a slide into it.
        m.el(Kind::Furniture, "basin");
        let r = |f: f64| (q.pit)(f) * 0.82;
        let n = 96;
        for i in 0..n { let (a, b) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU); for (k, r0, z0, r1, z1) in [(w.step, 0.0, 0.0, 0.0, 0.42), (w.step, 0.05, 0.42, 0.05, 0.48), (w.step, 0.05, 0.48, -0.4, 0.48), (Mat::Mosaic, -0.4, 0.48, -0.4, 0.02)] { m.quad(k, h.at(b, r(b) + r0, z0), h.at(a, r(a) + r0, z0), h.at(a, r(a) + r1, z1), h.at(b, r(b) + r1, z1)); } m.quad(w.glow, h.at(b, r(b) + 0.045, 0.415), h.at(a, r(a) + 0.045, 0.415), h.at(a, r(a) + 0.01, 0.415), h.at(b, r(b) + 0.01, 0.415)); m.tri(Mat::Pool, h.at(0.0, 0.0, 0.38), h.at(a, r(a) - 0.4, 0.38), h.at(b, r(b) - 0.4, 0.38)); }
        let v = h.at(q.mid, 0.9, 0.0);
        m.el(Kind::Terrain, "island");
        orb(m, Mat::Moss, p3(v.x, v.y, 0.3), p3(1.3, 1.1, 0.42), 26);
        let crowd = m.leaves;
        m.leaves = 5200;
        m.tree(v.x, v.y, 0.6, 6.2, 0, rng);
        m.leaves = crowd;
        let f0 = q.u0 + 0.16;
        let r0 = (q.q2)(f0);
        let mut pts = vec![h.at(f0, r0 + 0.45, q.z2 + 0.05), h.at(f0, r0 - 0.1, q.z2 + 0.02)];
        // Straight out over the edge, then a quarter turn, then round the tree.
        let (bend, mut f1) = (2.5, f0);
        for i in 0..=5 { let e = i as f64 / 5.0 * PI / 2.0; let r = r0 - 0.7 - bend * sin(e); f1 = f0 - bend * (1.0 - cos(e)) / h.pace(f0, r); pts.push(h.at(f1, r, q.z2 - 0.06 - 0.16 * i as f64)); }
        let r1 = r0 - 0.7 - bend;
        let turns = 12;
        for i in 1..=turns { let e = i as f64 / turns as f64; pts.push(h.at(f1 - e * 8.4, lerp(r1, (q.pit)(0.0) * 0.6, smooth(e)), lerp(q.z2 - 0.86, 0.42, e))); }
        let line = sf::wire(&pts, 16);
        sf::flume(m, &line, 0.62, [Mat::Lagoon, Mat::Coral, Mat::Citrus][rng.below(3)], &|s| (s / 9.0) as i64 % 3 == 1, &|x, y| { let (dx, dy) = ((x - h.c.x) / h.ex, y - h.c.y); let f = angle(dx, -dy); (q.under)(norm(f, h.wd), root(dx * dx + dy * dy)) }, (true, true));
        let mut s = String::new();
        for v in line.iter().step_by(4).chain(line.last()) { let q = m.world(p2(v.x, v.y)); s.push_str(&format!("{:.3},{:.3},{:.3};", q.x, q.y, v.z + m.frame.z)); }
        m.fact("slide here", s);
    } else {
        let r = limit((q.pit)(q.mid) - 0.85, 1.9, 3.3);
        let turn = h.out(q.mid);
        for (k, x, y) in [(1.0, 0.0, 0.5), (0.72, -r * 0.95, -r * 0.65), (0.62, r * 0.95, -r * 0.75)] { let (dx, dy) = (cos(turn) * x - sin(turn) * y, sin(turn) * x + cos(turn) * y); let e = turn + if k < 1.0 { rng.range(-0.35, 0.35) } else { 0.0 }; let z = 0.004 + 0.004 * k; at(m, c.x + dx, c.y + dy, z, e, |m| p::persian(m, r * 1.35 * k, r * 0.95 * k, rng)); }
        at(m, c.x, c.y, 0.01, turn, |m| {
            p::round_sofa(m, r, 3.05, cloth, rng);
            m.el(Kind::Furniture, "round table");
            let top = [Mat::Walnut, Mat::BlackMarble, Mat::DarkTimber][rng.below(3)];
            m.lathe(top, 0.0, 0.0, &[(0.0, 0.36), (0.86, 0.36), (0.9, 0.38), (0.9, 0.42), (0.88, 0.44), (0.0, 0.44)], 56, 0.0, TAU, 2);
            for i in 0..5 { let a = i as f64 / 5.0 * TAU; pipe(m, w.trim, &[p3(0.72 * cos(a), 0.72 * sin(a), 0.0), p3(0.5 * cos(a), 0.5 * sin(a), 0.36)], 0.02, 7); }
            p::lived_in(m, 1.2, 1.2, 0.44, rng);
            for i in 0..3 { let (a, k) = (PI * (1.2 + 0.3 * i as f64) + rng.range(-0.12, 0.12), p::cloth(rng)); let (x, y) = (r * 0.6 * cos(a), r * 0.6 * sin(a)); m.el(Kind::Furniture, "floor cushion"); orb(m, k, p3(x, y, 0.19), p3(0.33, 0.33, 0.19), 20); }
            let k = 2 + rng.below(3); p::candles(m, 0.1, 0.2, 0.44, k, rng);
            for s in [-1.0, 1.0] { at(m, s * r * 0.62, -r * 0.8, 0.0, PI - s * 0.7, |m| p::lounge_chair(m, Mat::Leather, s > 0.0, rng)); at(m, s * r * 0.98, -r * 0.35, 0.0, 0.0, |m| p::side_table(m, rng)); }
        });
    }
    // ---- on the broad ring about the pit: places to sit, each its own
    let hide = [Mat::Leather, Mat::BlackLeather, Mat::Boucle][rng.below(3)];
    let mut f = h.wd + 0.3;
    let mut n = rng.below(6);
    while f < TAU - h.wd - 0.25 {
        let foot = (q.pit)(f) + if abs(f - q.mid) > 1.25 { 1.85 } else { 0.1 };
        let wide = (q.edge)(f) - foot;
        let r = foot + wide * 0.56;
        let step = 1.0 / h.pace(f, r);
        if wide < 1.7 || q.fl.iter().any(|a| f > a.0 - step * 1.1 && f < a.1 + step * 1.1) { f += step * 0.4; continue; }
        let v = h.at(f, r, q.ring + 0.004);
        if !free(&t, v, 0.9) { f += step * 0.4; continue; }
        let turn = h.out(f) + rng.range(-0.2, 0.2);
        let c = p::cloth(rng);
        let kind = n % 6;
        n += 1;
        at(m, v.x, v.y, v.z, turn, |m| match kind {
            0 => { p::persian(m, 3.0, min(wide - 0.5, 2.0), rng); for s in [-1.0, 1.0] { at(m, s * 0.95, 0.1, 0.012, PI + s * 0.5, |m| p::lounge_chair(m, hide, false, rng)); } at(m, 0.0, 0.2, 0.012, 0.0, |m| p::side_table(m, rng)); }
            1 => { for (x, y, g) in [(-0.55, 0.2, 2.5), (0.35, 0.35, 1.7), (0.1, -0.35, 0.9)] { let k = rng.below(4); at(m, x, y, 0.0, 0.0, |m| p::green(m, g, k, rng)); } p::lantern(m, 0.85, -0.3, 0.0, 0.55); }
            2 => { p::jute(m, 2.5, 1.6, false); p::chesterfield(m, 1.7, c, rng); let k = rng.below(4); at(m, 0.0, -1.0, 0.012, 0.0, |m| p::low_table(m, 1.0, 0.45, k, rng)); }
            3 => { p::jute(m, 2.4, 1.3, false); let k = p::paint_of(rng); if sort == 2 { let k = [Mat::Limestone, Mat::BlackMarble][rng.below(2)]; p::planter(m, 2.0, 0.6, 0.45, k, rng) } else { p::motorcycle(m, k, rng) } }
            4 => { let k = [Mat::Walnut, Mat::DarkTimber][rng.below(2)]; p::pad(m, k, p3(-1.1, -0.2, 0.34), p3(1.1, 0.2, 0.42), 0.01, 0.0); for x in [-0.95, 0.95] { m.cube(Mat::DarkMetal, x - 0.02, -0.17, 0.0, x + 0.02, 0.17, 0.34); } for x in [-0.8, -0.35] { let k = 3 + rng.below(4); p::books_flat(m, x, 0.0, 0.42, k, rng); } p::shade_lamp(m, 0.15, 0.0, 0.42, 0.5); let k = 3; p::candles(m, 0.7, 0.0, 0.42, k, rng); }
            _ => { p::persian(m, 2.2, 1.5, rng); at(m, -0.2, 0.1, 0.012, PI + 0.3, |m| p::lounge_chair(m, hide, true, rng)); p::arc_lamp_at(m, 0.8, 0.45, 1.9); }
        });
        t.push((p2(v.x, v.y), 1.3));
        f += step * [4.2, 3.0, 3.4, 3.4, 3.3, 3.2][kind];
    }
    // Lanterns and pots at the foot and the head of the steps.
    for i in 0..26 {
        let f = i as f64 / 26.0 * TAU + rng.range(-0.05, 0.05);
        if abs(norm2(f)) < h.wd + 0.1 { continue; }
        let r = (q.pit)(f) + 2.1;
        let v = h.at(f, r, q.ring);
        if q.fl.iter().any(|a| f > a.0 - 0.06 && f < a.1 + 0.06) || r > (q.edge)(f) - 0.6 || !free(&t, v, 0.2) { continue; }
        if rng.chance(0.55) { p::lantern(m, v.x, v.y, v.z, rng.range(0.3, 0.55)); } else if rng.chance(0.6) { let k = 2 + rng.below(4); p::candles(m, v.x, v.y, v.z, k, rng); }
    }
    // ---- along the edge of the terraces
    let mut f = h.wd + 0.12;
    while f < TAU - h.wd - 0.1 {
        let step = 1.9 / h.pace(f, (q.edge)(f));
        let clear = !q.fl.iter().any(|a| f + step * 0.5 > a.0 - 0.03 && f - step * 0.5 < a.1 + 0.03);
        if clear && rng.chance(0.62) {
            let z = q.zt[if f < q.we { 0 } else if f < q.wv { 1 } else { 2 }];
            let v = h.at(f, (q.edge)(f) + 0.34, z);
            let turn = h.out(f);
            match rng.below(3) { 0 => { let k = [w.step, w.face, Mat::BlackMarble][rng.below(3)]; at(m, v.x, v.y, v.z, turn, |m| p::planter(m, 1.5, 0.46, 0.42, k, rng)) } 1 => { let (g, k) = (rng.range(0.8, 1.7), rng.below(4)); at(m, v.x, v.y, v.z, f, |m| p::green(m, g, k, rng)) } _ => { p::lantern(m, v.x, v.y, v.z, 0.5); let g = rng.range(0.5, 0.9); let v = h.at(f + step * 0.3, (q.edge)(f) + 0.34, z); let k = rng.below(4); at(m, v.x, v.y, v.z, f, |m| p::green(m, g, k, rng)); } }
            t.push((p2(v.x, v.y), 0.6));
        }
        f += step;
    }
    // ---- against the walls, on every level
    let bag: Vec<usize> = [vec![0, 8, 7, 0, 5, 12, 11], vec![1, 2, 4, 1, 10, 5, 6, 3], vec![10, 12, 5, 0, 10, 11], vec![0, 5, 3, 8, 12, 9, 7]][sort].clone();
    let mut k = rng.below(bag.len());
    let hide = [Mat::Leather, Mat::BlackLeather, Mat::Boucle][rng.below(3)];
    for (a, b, z, head, over) in [(h.wd + 0.1, q.we - q.se - 0.05, q.zt[0], q.z1 - 0.36 - q.zt[0], 0.0), (q.wv + q.sw + 0.05, TAU - h.wd - 0.1, q.zt[2], q.z1 - 0.36 - q.zt[2], 0.0), (q.gw + 0.05, q.ge - 0.05, q.z1, 2.9, 1.0), (q.u0 + 0.05, q.u1 - 0.05, q.z2, 2.2, 2.0)] {
        let mut f = a;
        while f < b {
            let kind = bag[k % bag.len()];
            k += 1;
            let (l, d) = [(2.5, 0.2), (2.0, 0.62), (2.7, 0.5), (2.8, 0.42), (4.5, 0.42), (3.3, 0.95), (3.4, 0.5), (2.1, 0.8), (2.5, 0.12), (4.4, 1.55), (2.0, 0.42), (1.7, 0.4), (2.3, 1.1)][kind];
            let room = l / h.pace(f, h.r(f));
            if over > 0.0 && l > 3.0 || over > 1.0 && d > 0.6 { f += 0.02; if k % 7 == 0 { f += 0.1; } continue; }
            if f + room > b { break; }
            let g = f + room / 2.0;
            f += room + 0.35 / h.pace(f, h.r(f));
            // Where a slide begins the floor is clear.
            if sort == 2 && over == 2.0 && abs(g - q.u0 - 0.16) * h.pace(g, h.r(g)) < l / 2.0 + 1.3 { continue; }
            if over == 0.0 && q.gates.iter().any(|e| abs(norm(g, h.wd) - norm(*e, h.wd)) * h.pace(g, h.r(g)) < l / 2.0 + 1.25) { continue; }
            // The stair on the first gallery is not furniture's.
            if over == 1.0 && g + room > q.c0 && g - room < q.c0 + q.s2 { continue; }
            let sag = l * l / (8.0 * h.r(g)) * 0.8 + if w.rock { 0.75 } else { 0.24 };
            let v = h.at(g, h.r(g) - d - sag, z);
            let turn = h.back(g);
            t.push((p2(v.x, v.y), l * 0.42));
            let (th, whatever) = (min(head - 0.12, 2.6), rng.below(10));
            at(m, v.x, v.y, z + 0.004, turn, |m| match kind {
                0 => p::lit_shelves(m, l - 0.1, th, whatever, rng),
                1 => { sf::console(m, 1.8, &w.yard, rng); at(m, 0.0, -0.75, 0.0, PI + rng.range(-0.4, 0.4), |m| sf::seat(m, &w.yard, hide)) }
                2 => sf::thinking_rack(m, 4, min(th, 2.2), &w.yard, rng),
                3 => sf::work_bench(m, l - 0.1, &w.yard, rng),
                4 => sf::capsules(m, 2, ((th - 0.25) / 1.12).floor().max(1.0) as usize, &w.yard, rng),
                5 => p::bar(m, l - 0.2, th, rng),
                6 => { p::screen_wall(m, 2.6, rng); let c = p::cloth(rng); p::persian_at(m, 0.0, -1.7, rng); at(m, 0.0, -2.35, 0.01, PI, |m| p::sofa(m, 2.3, c, rng)) }
                7 => p::play_desk(m, 1.9, rng),
                8 => { p::stone_hearth(m, 2.3, th, rng); for s in [-1.0, 1.0] { at(m, s * 0.85, -1.75, 0.0, PI - s * 0.5, |m| p::lounge_chair(m, hide, false, rng)); } }
                9 => p::gym(m, l - 0.2, th, rng),
                10 => sf::growing_rack(m, 1.9, min(th, 2.2), &w.yard, rng),
                11 => { p::guitar(m, rng); at(m, 0.7, -0.1, 0.0, 0.0, |m| p::green(m, min(th, 1.8), 1, rng)) }
                _ => { p::jute(m, 2.0, 2.0, true); p::lounge_chair(m, hide, true, rng); p::arc_lamp_at(m, 0.85, 0.5, min(th - 0.1, 2.0)); at(m, -0.75, 0.15, 0.0, 0.0, |m| p::side_table(m, rng)) }
            });
        }
    }
    // ---- free on the terraces
    let list: Vec<usize> = [vec![5, 1, 6, 0, 4, 6], vec![2, 3, 6, 1, 7, 5], vec![1, 6, 5, 1, 6], vec![0, 1, 5, 7, 6, 4]][sort].clone();
    for (i, kind) in list.iter().chain(list.iter()).enumerate() {
        let r = [1.75, 1.75, 1.3, 1.25, 1.2, 0.8, 1.35, 2.2][*kind];
        for _ in 0..60 {
            let f = if *kind == 5 || i % 3 == 1 { rng.range(q.we + 0.1, q.wv - 0.1) } else { rng.range(h.wd + 0.1, TAU - h.wd - 0.1) };
            if (f > q.we - q.se && f < q.we) || (f > q.wv && f < q.wv + q.sw) { continue; }
            let (a, b) = ((q.edge)(f) + r * 0.7 + 0.2, h.r(f) - r * 0.75 - if w.rock { 0.8 } else { 0.3 });
            if a > b { continue; }
            let v = h.at(f, rng.range(a, b), q.zt[if f < q.we { 0 } else if f < q.wv { 1 } else { 2 }]);
            if !free(&t, v, r * 0.85) || q.fl.iter().any(|a| f > a.0 - 0.1 && f < a.1 + 0.1) { continue; }
            t.push((p2(v.x, v.y), r));
            let turn = h.out(f) + rng.range(-0.15, 0.15);
            at(m, v.x, v.y, v.z + 0.004, turn, |m| match kind {
                0 => p::billiards(m, 2.5, rng),
                1 => p::long_table(m, 2.4, true, rng),
                2 => sf::holo_table(m, 0.95, &w.yard, rng),
                3 => sf::satellite(m, &w.yard, rng),
                4 => { let c = p::paint_of(rng); p::motorcycle(m, c, rng) }
                5 => { p::telescope(m); }
                6 => { p::jute(m, 2.3, 2.0, false); for s in [-1.0, 1.0] { at(m, s * 0.72, -0.1, 0.01, PI + s * 0.35, |m| p::lounge_chair(m, hide, false, rng)); } at(m, 0.0, 0.35, 0.01, 0.0, |m| p::side_table(m, rng)); }
                _ => { let (c, f) = (p::paint_of(rng), rng.chance(0.4)); at(m, 0.0, 0.0, 0.0, PI / 2.0, |m| p::car(m, c, f, rng)) }
            });
            break;
        }
    }
    // ---- plants wherever nothing stands
    for _ in 0..if sort == 2 { 90 } else { 40 } {
        let f = rng.range(h.wd + 0.1, TAU - h.wd - 0.1);
        if (f > q.we - q.se - 0.05 && f < q.we) || (f > q.wv && f < q.wv + q.sw + 0.05) { continue; }
        let r = h.r(f) - if w.rock { 1.35 } else { 0.75 };
        let v = h.at(f, r, (q.under)(f, r));
        if !free(&t, v, 0.35) { continue; }
        t.push((p2(v.x, v.y), 0.5));
        let (g, k) = (rng.range(0.9, 2.3), rng.below(4));
        at(m, v.x, v.y, v.z, f, |m| p::green(m, g, k, rng));
    }
    // ---- and small things on the galleries
    for i in 0..14 {
        let f = lerp(q.gw + 0.1, q.ge - 0.1, i as f64 / 13.0);
        let v = h.at(f, (q.q1)(f) + 0.55, q.z1);
        if rng.chance(0.5) { let (g, k) = (rng.range(0.6, 1.4), rng.below(4)); at(m, v.x, v.y, v.z, f, |m| p::green(m, g, k, rng)); }
    }
}

pub fn cave_home(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) { grand(m, a, t, 0, rng) }
pub fn star_house(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) { grand(m, a, t, 1, rng) }
pub fn garden_hall(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) { grand(m, a, t, 2, rng) }
pub fn brass_house(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) { grand(m, a, t, 3, rng) }
