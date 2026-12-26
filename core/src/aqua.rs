//! A whole water park in a hall of any outline.
//!
//! The great arched hall was once one plan, drawn once: a lagoon at one end, a
//! garden with a river in the middle, three towers. Here the same parts are
//! rules, and that hall is now one of the rooms they fill. The hall says only
//! three things: how far a point lies inside its walls, how high its ceiling is
//! there, and where its doors are.
//! What leads the plan, how many of each part there are, how large they grow
//! and what stands beside what is drawn anew every time, and each part takes
//! the shape of the room that is left for it.
//!
//! It is built as a model of its own, with the middle of the hall as nought, so
//! that a building can set it down wherever it likes.

use crate::flume::{self, Family};
use crate::harbour;
use crate::kit::*;
use crate::lagoon::{Floor, Spot, GARDEN, LAGOON, LAND, PATH, PLAY, RIVER, ROOM, WAVE};
use crate::math::*;
use crate::model::*;
use crate::slides::{self, abs, Claim, G};
use crate::things::{self, Zone, THINGS};

pub type C3 = [f64; 3];

/// The hall it is asked to fill.
pub struct Site<'a> {
    /// How far a point lies inside the walls, and how high the ceiling is.
    pub inside: &'a dyn Fn(V2) -> f64,
    pub top: &'a dyn Fn(V2) -> f64,
    pub b: [f64; 4],
    pub h: f64,
    pub deep: f64,
    /// The doors at the level of the floor, and the way in through each.
    pub gates: Vec<(V2, V2)>,
    /// How wide the galleries are and how high each lies.
    pub ring: f64,
    pub galleries: Vec<f64>,
    /// A point on the wall and the way out of it.
    pub rim: &'a dyn Fn(&mut Rng) -> Option<(V2, V2)>,
    /// Lines round the hall at one distance from its walls.
    pub around: &'a dyn Fn(f64) -> Vec<Vec<V2>>,
    /// What stands on the floor already.
    pub taken: Vec<(V2, f64)>,
}

/// How much of each part, where somebody has said so. Below nought is free.
#[derive(Clone, Copy)]
pub struct Wish {
    pub slides: f64,
    pub towers: f64,
    pub lagoons: f64,
    pub gardens: f64,
    pub plays: f64,
    pub rides: f64,
    pub rails: f64,
    pub walks: f64,
    pub decks: f64,
    pub hill: f64,
    pub thick: f64,
}

pub struct Made {
    pub model: Model,
    /// From which part on which colour is laid over it.
    pub tints: Vec<(usize, C3)>,
    /// Light that the park brings itself: where, how much, which colour.
    pub lamps: Vec<(V3, f64, C3)>,
    /// Gaps in the guards of the galleries: middle, half width, height.
    pub open: Vec<(V2, f64, f64)>,
    pub eyes: Vec<(&'static str, V3, V3)>,
    pub slides: usize,
    pub kinds: usize,
    pub metres: f64,
    pub long: f64,
    pub high: f64,
    pub things: usize,
    pub sorts: usize,
    pub towers: usize,
    pub water: f64,
    pub joined: usize,
    pub rides: usize,
    pub said: String,
    /// What the search for lines came to.
    pub search: String,
    pub checks: Vec<(&'static str, f64, f64, bool)>,
}

/// A shape grown of a few round lobes, its edge moved a little in and out.
#[derive(Clone)]
struct Blob {
    lobes: Vec<(V2, V2, f64)>,
    wave: f64,
    seed: u64,
    /// The middle of its largest lobe, and how far in that lies.
    at: V2,
    r: f64,
}

impl Blob {
    fn v(&self, p: V2) -> f64 {
        let mut v = -1.0e6;
        for (a, b, r) in self.lobes.iter() {
            let d = r - off(p, *a, *b);
            // A soft joint between two lobes.
            let k = 0.35 * self.r;
            let g = limit(0.5 + 0.5 * (d - v) / k, 0.0, 1.0);
            v = lerp(v, d, g) + k * g * (1.0 - g);
        }
        if v < -30.0 { v } else { v + self.wave * (noise(p.x * 0.16, p.y * 0.16, self.seed) - 0.6) }
    }
}

fn off(p: V2, a: V2, b: V2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
    dist2(p, p2(a.x + dx * t, a.y + dy * t))
}

fn most_of(all: &[Blob], p: V2) -> f64 {
    all.iter().fold(-1.0e6, |v, b| max(v, b.v(p)))
}

/// Colours that belong together, as many as are asked for.
fn harmony(rng: &mut Rng) -> Vec<C3> {
    let h0 = rng.unit();
    let (s, v) = [(0.85, 0.95), (0.7, 1.0), (0.35, 1.0), (0.95, 0.75), (0.55, 0.9)][rng.below(5)];
    let steps: &[f64] = [
        // One colour, neighbours, opposites, three corners, four, all of them,
        // and one colour with white.
        &[0.0, 0.02, 0.05][..], &[0.0, 0.07, 0.14, 0.2][..], &[0.0, 0.5, 0.04, 0.54][..], &[0.0, 0.33, 0.67][..],
        &[0.0, 0.25, 0.5, 0.75][..], &[0.0, 0.14, 0.28, 0.42, 0.57, 0.71, 0.85][..], &[0.0, -1.0, 0.03, -1.0][..],
    ][rng.below(7)];
    steps.iter().map(|d| if *d < 0.0 { [1.0, 1.0, 1.0] } else { hue(h0 + d, limit(s + rng.range(-0.1, 0.1), 0.1, 1.0), v) }).collect()
}

pub fn hue(h: f64, s: f64, v: f64) -> C3 {
    let f = |n: f64| {
        let k = (n + (h - h.floor()) * 6.0) % 6.0;
        v * (1.0 - s * max(0.0, min(min(k, 4.0 - k), 1.0)))
    };
    [f(5.0), f(3.0), f(1.0)]
}

const WHITE: C3 = [1.0, 1.0, 1.0];

/// What a slide's own colour is laid over: its shells and its great shapes.
/// The masts, the water and the steel keep theirs.
fn is_shell(name: &str) -> bool {
    matches!(name, "flume shell" | "flume flange" | "start tub" | "cone" | "wide trough" | "wave wall" | "bowl" | "pipe seam")
}

/// A railway round the hall: a coaster that rises and falls, or a train on one
/// beam that keeps its height.
struct Rail {
    line: Vec<V3>,
    feet: Vec<(V2, f64)>,
    coaster: bool,
    fast: f64,
}

/// A closed line made even: points a metre apart, and no sharp bend left.
fn eased(ring: &[V2], step: f64) -> Vec<V2> {
    let n = ring.len();
    let mut s = vec![0.0];
    for i in 0..n {
        let d = dist2(ring[i], ring[(i + 1) % n]);
        s.push(s[i] + d);
    }
    let all = s[n];
    let k = max((all / step).floor(), 8.0) as usize;
    let mut out = Vec::new();
    let mut j = 0;
    for i in 0..k {
        let u = all * i as f64 / k as f64;
        while j + 1 < n && s[j + 1] < u {
            j += 1;
        }
        let t = (u - s[j]) / max(s[j + 1] - s[j], 1e-9);
        let (a, b) = (ring[j], ring[(j + 1) % n]);
        out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
    }
    for _ in 0..90 {
        let was = out.clone();
        for i in 0..k {
            let (a, b) = (was[(i + k - 1) % k], was[(i + 1) % k]);
            out[i] = p2((a.x + b.x + 2.0 * was[i].x) / 4.0, (a.y + b.y + 2.0 * was[i].y) / 4.0);
        }
    }
    out
}

/// The tightest bend of a closed line, as a radius.
fn tightest(v: &[V2]) -> f64 {
    let n = v.len();
    let mut r = 1.0e6;
    for i in 0..n {
        let (a, b, c) = (v[(i + n - 2) % n], v[i], v[(i + 2) % n]);
        let (x, y, z) = (dist2(a, b), dist2(b, c), dist2(a, c));
        let area = abs((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / 2.0;
        r = min(r, x * y * z / max(4.0 * area, 1e-6));
    }
    r
}

fn railway(site: &Site, claim: &mut Claim, zones: &dyn Fn(V2) -> f64, coaster: bool, rng: &mut Rng) -> Option<Rail> {
    for _ in 0..14 {
        let k = rng.range(site.ring + 3.0, max(site.deep * 0.62, site.ring + 3.5));
        let mut loops = (site.around)(k);
        loops.sort_by(|a, b| b.len().cmp(&a.len()));
        let Some(ring) = loops.first() else { continue };
        if ring.len() < 12 {
            continue;
        }
        let v = eased(ring, 1.0);
        let n = v.len();
        if n < 60 || tightest(&v) < if coaster { 5.0 } else { 9.0 } {
            continue;
        }
        let low = v.iter().fold(site.h, |q, p| min(q, (site.top)(*p)));
        let turn = rng.below(n);
        let mut line = Vec::new();
        let mut fast = 0.0;
        if coaster {
            // One lift, then hills that each stay under the height that is
            // left when a fiftieth of the way is lost to friction.
            let top = min(low - 4.5, rng.range(9.0, 18.0));
            if top < 7.0 {
                return None;
            }
            let hills = max((n as f64 / rng.range(24.0, 36.0)).floor(), 2.0);
            let lift = limit(top * 2.4 / n as f64, 0.1, 0.35);
            for i in 0..n {
                let t = i as f64 / n as f64;
                let z = if t < lift {
                    lerp(3.2, top, smooth(t / lift))
                } else {
                    let u = (t - lift) / (1.0 - lift);
                    let head = lerp(top, 5.6, u) - 0.02 * u * (1.0 - lift) * n as f64 * 0.3;
                    let w = 0.5 + 0.5 * cos(u * hills * TAU);
                    3.2 + max(head - 3.2, 0.6) * w * if u > 0.999 { 0.0 } else { 1.0 } * smooth(limit((1.0 - u) * 9.0, 0.0, 1.0))
                };
                line.push(p3(0.0, 0.0, z));
            }
            // Rounded, so that nobody is thrown out of the seat.
            for _ in 0..24 {
                let was: Vec<f64> = line.iter().map(|p| p.z).collect();
                for i in 0..n {
                    line[i].z = (was[(i + n - 1) % n] + was[(i + 1) % n] + 2.0 * was[i]) / 4.0;
                }
            }
            let peak = line.iter().fold(0.0, |q, p: &V3| max(q, p.z));
            for i in 0..n {
                let s = root(max(2.0 * G * (peak + 0.4 - line[i].z), 0.0));
                fast = max(fast, s);
            }
        } else {
            let z = min(low - 4.0, rng.range(4.6, 9.0));
            if z < 4.4 {
                return None;
            }
            line = vec![p3(0.0, 0.0, z); n];
        }
        for i in 0..n {
            let q = v[(i + turn) % n];
            line[i] = p3(q.x, q.y, line[i].z);
        }
        if !line.iter().all(|p| claim.free(p3(p.x, p.y, p.z + 1.0), 1.0, 88) && (site.inside)(p2(p.x, p.y)) > site.ring + 1.8) {
            continue;
        }
        let gap = if coaster { 7 } else { 11 };
        let mut feet = Vec::new();
        for i in (0..n).step_by(gap) {
            if n - i < gap / 2 {
                break;
            }
            // A column moves along the line until it stands on open floor.
            let j = (0..gap / 2).find(|j| {
                let p = line[(i + j) % n];
                zones(p2(p.x, p.y)) > 0.6 && !site.gates.iter().any(|g| dist2(g.0, p2(p.x, p.y)) < 4.0)
            }).unwrap_or(0);
            let p = line[(i + j) % n];
            feet.push((p2(p.x, p.y), p.z));
        }
        for p in line.iter() {
            claim.block(p3(p.x - 1.4, p.y - 1.4, p.z - 0.8), p3(p.x + 1.4, p.y + 1.4, p.z + 2.6), 88);
        }
        for f in feet.iter() {
            claim.pole(f.0, 0.4, f.1, 88);
        }
        return Some(Rail { line, feet, coaster, fast });
    }
    None
}

/// Draws it: rails, ties, columns, and a train standing somewhere on it.
fn draw_rail(m: &mut Model, r: &Rail, col: &[Mat; 3], rng: &mut Rng) {
    let n = r.line.len();
    let at = |i: usize| r.line[i % n];
    // The way across, leaned into the bend by as much as the speed asks for.
    let across = |i: usize| -> (V3, V3) {
        let (a, b, c) = (at(i + n - 2), at(i), at(i + 2));
        let d = unit(sub(c, a));
        let bend = angle((b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x), (b.x - a.x) * (c.x - b.x) + (b.y - a.y) * (c.y - b.y));
        let lean = limit(bend * if r.coaster { 2.4 } else { 0.0 }, -0.7, 0.7);
        let side = unit(p3(-d.y, d.x, 0.0));
        let up = cross(d, side);
        let s = add(mul(side, cos(lean)), mul(up, sin(lean)));
        (s, cross(d, s))
    };
    let half = if r.coaster { 0.55 } else { 0.28 };
    m.el(Kind::Beam, if r.coaster { "coaster rail" } else { "beam of the train" });
    let rows: Vec<(V3, V3, V3)> = (0..n).map(|i| {
        let (s, u) = across(i);
        (at(i), s, u)
    }).collect();
    if r.coaster {
        for (o, d, w) in [(half, 0.0, 0.07), (-half, 0.0, 0.07), (0.0, -0.45, 0.14)] {
            let net: Vec<Vec<V3>> = (0..=n).map(|i| {
                let (p, s, u) = rows[i % n];
                let c = add(p, add(mul(s, o), mul(u, d)));
                (0..6).map(|j| {
                    let t = j as f64 / 6.0 * TAU;
                    add(c, add(mul(s, w * cos(t)), mul(u, w * sin(t))))
                }).collect()
            }).collect();
            m.grid(if d < 0.0 { col[1] } else { col[0] }, &net, true, 1);
        }
        m.el(Kind::Beam, "coaster tie");
        for i in 0..n {
            let (p, s, u) = rows[i];
            let low = add(p, mul(u, -0.45));
            m.limb(col[1], low, add(p, mul(s, half)), 0.04, 0.04, 5);
            m.limb(col[1], low, add(p, mul(s, -half)), 0.04, 0.04, 5);
        }
    } else {
        let net: Vec<Vec<V3>> = (0..=n).map(|i| {
            let (p, s, u) = rows[i % n];
            [(-half, 0.0), (-half, -0.8), (half, -0.8), (half, 0.0)].iter().map(|(a, b)| add(p, add(mul(s, *a), mul(u, *b)))).collect()
        }).collect();
        m.grid(Mat::ShellWhite, &net, true, 0);
    }
    m.el(Kind::Column, "column of the railway");
    for (p, z) in r.feet.iter() {
        let top = z - if r.coaster { 0.5 } else { 0.8 };
        m.limb(col[1], p3(p.x, p.y, 0.0), p3(p.x, p.y, top), 0.2, 0.16, 12);
        m.drum(Mat::Concrete, p.x, p.y, 0.42, 0.0, 0.16, 16);
        if !r.coaster {
            m.limb(col[1], p3(p.x, p.y, top - 0.9), p3(p.x, p.y, top), 0.16, 0.34, 12);
        }
    }
    // The train.
    let cars = 3 + rng.below(6);
    let long = if r.coaster { 2 } else { 4 };
    let from = rng.below(n);
    for c in 0..cars {
        let i = from + c * (long + 1);
        let (p, _, _) = rows[i % n];
        let q = at(i + long);
        let (s, u) = across(i + long / 2);
        let d = unit(sub(q, p));
        let l = len(sub(q, p)) * 0.94;
        let put = |x: f64, y: f64, z: f64| add(p, add(mul(d, x), add(mul(s, y), mul(u, z))));
        m.el(Kind::Ornament, "car of the train");
        let paint = if c % 2 == 0 { col[2] } else { col[0] };
        let (w, h, nose) = if r.coaster { (0.72, 0.85, 0.18) } else { (0.95, 2.1, 0.3) };
        // A shell that narrows to both ends, from ring to ring.
        let net: Vec<Vec<V3>> = (0..=8).map(|k| {
            let x = k as f64 / 8.0;
            let e = 1.0 - nose * (2.0 * x - 1.0) * (2.0 * x - 1.0) * (2.0 * x - 1.0) * (2.0 * x - 1.0);
            (0..12).map(|j| {
                let t = j as f64 / 12.0 * TAU;
                let (a, b) = (cos(t), sin(t));
                let (a, b) = (limit(a * 1.3, -1.0, 1.0), limit(b * 1.3, -1.0, 1.0));
                put(x * l, a * w * e, 0.2 + h * 0.5 + b * h * 0.5 * e)
            }).collect()
        }).collect();
        m.grid(paint, &net, true, 1);
        for (k, flip) in [(0usize, true), (8, false)] {
            let mid = put(k as f64 / 8.0 * l, 0.0, 0.2 + h * 0.5);
            for j in 0..12 {
                let (a, b) = (net[k][j], net[k][(j + 1) % 12]);
                if flip { m.tri(paint, mid, b, a) } else { m.tri(paint, mid, a, b) }
            }
        }
        if r.coaster {
            for x in [0.3, 0.68] {
                m.limb(Mat::Leather, put(x * l, -0.4, 0.2 + h), put(x * l, 0.4, 0.2 + h), 0.17, 0.17, 8);
                m.limb(Mat::Leather, put(x * l - 0.18, 0.0, 0.2 + h), put(x * l - 0.26, 0.0, 0.85 + h), 0.3, 0.2, 8);
                m.limb(Mat::Chrome, put(x * l + 0.3, -0.45, 0.42 + h), put(x * l + 0.3, 0.45, 0.42 + h), 0.03, 0.03, 6);
            }
        } else {
            m.el(Kind::Window, "window of the train");
            for e in [-1.0, 1.0] {
                let q = |x: f64, z: f64| put(x * l, e * (w + 0.015), z);
                if e > 0.0 {
                    m.quad(Mat::Glazing, q(0.9, 1.1), q(0.1, 1.1), q(0.1, 1.9), q(0.9, 1.9));
                } else {
                    m.quad(Mat::Glazing, q(0.1, 1.1), q(0.9, 1.1), q(0.9, 1.9), q(0.1, 1.9));
                }
            }
        }
    }
    m.close();
}

/// A storey of its own: a gallery that widens over the hall to a terrace of
/// any outline, on columns, with a guard round it and slides from its edge.
struct Deck {
    at: Blob,
    z: f64,
    feet: Vec<V2>,
    /// Its outline over the hall, without the side where the gallery is.
    edge: Vec<(V2, V2)>,
    tiles: Vec<Vec<V2>>,
}

impl Deck {
    fn v(&self, site: &Site, p: V2) -> f64 {
        min(self.at.v(p), (site.inside)(p) - site.ring + 0.03)
    }
}

fn terrace(site: &Site, claim: &mut Claim, zones: &dyn Fn(V2) -> f64, others: &[Deck], rng: &mut Rng) -> Option<Deck> {
    if site.galleries.is_empty() {
        return None;
    }
    for _ in 0..90 {
        let z = site.galleries[rng.below(site.galleries.len())];
        let Some((w, n)) = (site.rim)(rng) else { continue };
        let r = rng.range(3.5, limit(site.deep * 0.45, 4.5, 12.0));
        let on = |u: f64, s: f64| p2(w.x - n.x * u - n.y * s, w.y - n.y * u + n.x * s);
        let mid = on(site.ring + r * rng.range(0.1, 0.5), 0.0);
        let mut lobes = vec![(mid, mid, r)];
        // It reaches along the gallery, or out over the hall.
        for _ in 0..rng.below(3) {
            let q = if rng.chance(0.5) { on(site.ring + r * 0.3, r * rng.range(-2.0, 2.0)) } else { on(site.ring + r * rng.range(0.6, 1.5), r * rng.range(-0.6, 0.6)) };
            lobes.push((mid, q, r * rng.range(0.45, 0.8)));
        }
        let mut d = Deck { at: Blob { lobes, wave: rng.range(0.0, 1.0), seed: rng.next() % 90000, at: mid, r }, z, feet: Vec::new(), edge: Vec::new(), tiles: Vec::new() };
        let far = r * 3.2 + 2.0;
        let b = [mid.x - far, mid.y - far, mid.x + far, mid.y + far];
        let t = crate::within::trace(b, 0.8, &|p| d.v(site, p));
        if t.tiles.len() < 24 {
            continue;
        }
        let near = |p: V2, k: f64| dist2(mid, p) < k;
        if site.taken.iter().any(|q| d.v(site, q.0) > -q.1 - 1.2) || others.iter().any(|o| abs(o.z - z) < 1.0 && near(o.at.at, far + o.at.r * 2.0) && t.tiles.iter().any(|q| o.v(site, q[0]) > -5.0)) {
            continue;
        }
        // Clear air over it and a slab's depth under it.
        if !t.tiles.iter().all(|q| claim.free(p3(q[0].x, q[0].y, z - 0.3), 0.6, 87) && claim.free(p3(q[0].x, q[0].y, z + 1.6), 0.6, 87)
            || (site.inside)(q[0]) < site.ring + 1.7) || !t.tiles.iter().all(|q| (site.top)(q[0]) > z + 3.0) {
            continue;
        }
        // Columns no further apart than a flat slab spans.
        let gap = rng.range(5.0, 6.6);
        let turn = rng.range(0.0, TAU);
        for i in -7..=7 {
            for j in -7..=7 {
                let (u, v) = (i as f64 * gap, j as f64 * gap);
                let p = p2(mid.x + u * cos(turn) - v * sin(turn), mid.y + u * sin(turn) + v * cos(turn));
                // Moved a little to where it can stand.
                let q = (0..9).map(|k| {
                    let (a, o) = (k as f64 * 0.785, if k == 0 { 0.0 } else { 1.3 });
                    p2(p.x + o * cos(a), p.y + o * sin(a))
                }).find(|q| d.v(site, *q) > 0.7 && zones(*q) > 0.7 && site.gates.iter().all(|g| dist2(g.0, *q) > 3.6)
                    && (1..(z - 0.8) as usize).all(|k| claim.free(p3(q.x, q.y, k as f64), 0.5, 87)));
                if let Some(q) = q {
                    d.feet.push(q);
                }
            }
        }
        if !t.tiles.iter().all(|q| (site.inside)(q[0]) < site.ring + 3.2 || d.feet.iter().any(|f| dist2(*f, q[0]) < 5.6)) {
            continue;
        }
        d.edge = t.edge.into_iter().filter(|e| (site.inside)(mid_(e.0, e.1)) > site.ring + 0.12).collect();
        d.tiles = t.tiles;
        for q in d.tiles.iter() {
            claim.block(p3(q[0].x - 0.6, q[0].y - 0.6, z - 0.8), p3(q[0].x + 0.6, q[0].y + 0.6, z + 2.6), 87);
        }
        for f in d.feet.iter() {
            claim.pole(*f, 0.42, z, 87);
        }
        return Some(d);
    }
    None
}

fn draw_deck(m: &mut Model, site: &Site, d: &Deck, open: &[(V2, f64, f64)], lk: &slides::Look, kit: &[Mat; 3], floor: (Mat, C3), tints: &mut Vec<(usize, C3)>, lamps: &mut Vec<(V3, f64, C3)>, rng: &mut Rng) {
    let z = d.z;
    tints.push((m.elems.len(), floor.1));
    m.el(Kind::Slab, "terrace");
    crate::within::lay(m, floor.0, &d.tiles, &|_| z, true);
    tints.push((m.elems.len(), WHITE));
    m.el(Kind::Slab, "under the terrace");
    crate::within::lay(m, Mat::Whitewash, &d.tiles, &|_| z - 0.35, false);
    let trim = [Mat::ShellWhite, kit[0], lk.frame, Mat::Mosaic][rng.below(4)];
    let (metal, sort) = ([Mat::Chrome, Mat::DarkMetal, Mat::Timber, kit[1]][rng.below(4)], rng.below(3));
    m.check("guard.height", 1.1, 1.067, false);
    m.el(Kind::Slab, "edge of the terrace");
    for (p, q) in d.edge.iter() {
        m.quad(trim, p3(p.x, p.y, z - 0.35), p3(q.x, q.y, z - 0.35), p3(q.x, q.y, z + 0.04), p3(p.x, p.y, z + 0.04));
    }
    m.el(Kind::Railing, "guard of the terrace");
    let mut run = 0.0;
    for (p, q) in d.edge.iter() {
        let c = mid_(*p, *q);
        if open.iter().any(|o| abs(o.2 - z) < 0.5 && dist2(o.0, c) < o.1) {
            continue;
        }
        let up = |v: &V2, h: f64| p3(v.x, v.y, z + h);
        m.limb(metal, up(p, 1.1), up(q, 1.1), 0.03, 0.03, 6);
        run += dist2(*p, *q);
        if run > 1.1 {
            run = 0.0;
            m.limb(metal, up(p, 0.0), up(p, 1.1), 0.025, 0.025, 6);
        }
        match sort {
            0 => m.quad(Mat::Glass, up(p, 0.08), up(q, 0.08), up(q, 1.03), up(p, 1.03)),
            1 => m.quad(kit[2], up(p, 0.04), up(q, 0.04), up(q, 1.0), up(p, 1.0)),
            _ => {
                for j in 1..11 {
                    m.limb(Mat::Chrome, up(p, 0.1 * j as f64), up(q, 0.1 * j as f64), 0.007, 0.007, 3);
                }
            }
        }
    }
    m.el(Kind::Column, "column of the terrace");
    let flare = rng.range(0.3, 1.3);
    for f in d.feet.iter() {
        m.lathe(if trim == Mat::Mosaic { Mat::Mosaic } else { Mat::ShellWhite }, f.x, f.y, &[(0.24, 0.0), (0.24, z - 0.5 - flare), (0.24 + flare * 0.25, z - 0.4 - flare * 0.4), (0.3 + flare, z - 0.34)], 20, 0.0, TAU, 1);
    }
    m.el(Kind::Ornament, "lamp");
    for (i, q) in d.tiles.iter().enumerate() {
        if i % 29 == 7 && d.v(site, q[0]) > 0.9 && d.feet.iter().all(|f| dist2(*f, q[0]) > 0.6 + flare) {
            m.lathe(Mat::Lamp, q[0].x, q[0].y, &[(0.0, z - 0.42), (0.2, z - 0.4), (0.22, z - 0.35)], 12, 0.0, TAU, 1);
            lamps.push((p3(q[0].x, q[0].y, z - 0.6), 0.4, [1.0, 0.85, 0.65]));
        }
    }
    m.close();
}

/// A path through the air: from gallery to gallery, or down to the floor, so
/// flat that a wheelchair rolls on it, with places to stop and look.
struct Walk {
    line: Vec<V3>,
    half: Vec<f64>,
    feet: Vec<(V2, f64)>,
    /// Where it leaves a gallery, and how high that lies.
    ends: Vec<(V2, f64)>,
}

/// Places on the edge of the galleries and the way out over the hall from each.
/// They are taken from the edge itself: in a hall of many lobes the distance
/// to the wall is not even, so a step in from the wall can miss it.
fn brinks(site: &Site) -> Vec<(V2, V2)> {
    let mut out = Vec::new();
    for ring in (site.around)(site.ring) {
        let n = ring.len();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let l = dist2(a, b);
            if l < 0.05 {
                continue;
            }
            let c = mid_(a, b);
            let u = p2((b.y - a.y) / l, (a.x - b.x) / l);
            let on = |k: f64| (site.inside)(p2(c.x + u.x * k, c.y + u.y * k));
            out.push((c, if on(0.6) > on(-0.6) { u } else { p2(-u.x, -u.y) }));
        }
    }
    out
}

fn walkway(site: &Site, claim: &mut Claim, brinks: &[(V2, V2)], zones: &dyn Fn(V2) -> f64, others: &[Walk], gone: &[(V2, f64)], why: &mut [usize; 7], rng: &mut Rng) -> Option<Walk> {
    if site.galleries.is_empty() || brinks.is_empty() {
        return None;
    }
    let edge = |high: f64, rng: &mut Rng| -> Option<(V2, V2)> {
        let (e, n) = brinks[rng.below(brinks.len())];
        let free = site.taken.iter().all(|t| dist2(t.0, e) > t.1 + 2.6)
            && others.iter().all(|o| o.ends.iter().all(|q| abs(q.1 - high) > 1.0 || dist2(q.0, e) > 6.0)) && gone.iter().all(|q| abs(q.1 - high) > 1.0 || dist2(q.0, e) > 4.6);
        if free { Some((e, n)) } else { None }
    };
    for _ in 0..500 {
        let i = rng.below(site.galleries.len());
        let z0 = site.galleries[i];
        let Some((a, na)) = edge(z0, rng) else {
            why[0] += 1;
            continue;
        };
        let down = rng.chance(0.3);
        let z1 = if down { 0.0 } else { site.galleries[i.saturating_sub([0, 0, 1, 1, 2][rng.below(5)])] };
        let to = if down {
            let q = p2(rng.range(site.b[0], site.b[2]), rng.range(site.b[1], site.b[3]));
            let t = rng.range(0.0, TAU);
            if zones(q) < 2.6 || (site.inside)(q) < site.ring + 3.0 || site.gates.iter().any(|g| dist2(g.0, q) < 5.0) { None } else { Some((q, p2(cos(t), sin(t)))) }
        } else {
            edge(z1, rng)
        };
        let Some((b, nb)) = to else {
            why[0] += 1;
            continue;
        };
        let on = |p: V2, n: V2, u: f64| p2(p.x + n.x * u, p.y + n.y * u);
        let mut knots = vec![a, on(a, na, 5.0)];
        for _ in 0..rng.below(5) {
            let q = p2(rng.range(site.b[0], site.b[2]), rng.range(site.b[1], site.b[3]));
            if (site.inside)(q) > site.ring + 3.0 {
                knots.push(q);
            }
        }
        knots.extend([on(b, nb, 5.0), b]);
        // Even steps of a metre, then rounded with both ends held.
        let mut v = vec![knots[0]];
        for w in knots.windows(2) {
            let k = ceil(dist2(w[0], w[1])).max(1.0);
            for j in 1..=k as usize {
                v.push(p2(lerp(w[0].x, w[1].x, j as f64 / k), lerp(w[0].y, w[1].y, j as f64 / k)));
            }
        }
        let n = v.len();
        if n < 14 || n > 260 {
            why[1] += 1;
            continue;
        }
        for _ in 0..60 {
            let was = v.clone();
            for i in 3..n - 3 {
                v[i] = p2((was[i - 1].x + was[i + 1].x + 2.0 * was[i].x) / 4.0, (was[i - 1].y + was[i + 1].y + 2.0 * was[i].y) / 4.0);
            }
        }
        let long: f64 = v.windows(2).map(|w| dist2(w[0], w[1])).sum();
        if (z0 - z1) / (long - 6.0) > 0.049 {
            why[2] += 1;
            continue;
        }
        let mut s = 0.0;
        let mut line = vec![p3(v[0].x, v[0].y, z0 + 0.02)];
        for i in 1..n {
            s += dist2(v[i - 1], v[i]);
            line.push(p3(v[i].x, v[i].y, lerp(z0, z1, limit((s - 3.0) / (long - 6.0), 0.0, 1.0)) + 0.02));
        }
        let base = rng.range(1.0, 1.5);
        let bays: Vec<(f64, f64)> = (0..1 + rng.below(4)).map(|_| (rng.range(0.2, 0.8) * n as f64, rng.range(0.5, 1.5))).collect();
        let half: Vec<f64> = (0..n).map(|i| bays.iter().fold(base, |w, b| {
            let u = (i as f64 - b.0) / 3.5;
            max(w, base + b.1 * max(1.0 - u * u, 0.0))
        })).collect();
        let good = (0..n).all(|i| {
            let p = line[i];
            let q = p2(p.x, p.y);
            let near = i < 4 || i + 4 >= n;
            let turned = i < 2 || i + 2 >= n || {
                let (d, e) = (p2(v[i].x - v[i - 2].x, v[i].y - v[i - 2].y), p2(v[i + 2].x - v[i].x, v[i + 2].y - v[i].y));
                abs(angle(d.x * e.y - d.y * e.x, d.x * e.x + d.y * e.y)) < 0.62
            };
            if !turned {
                why[3] += 1;
                return false;
            }
            let air = near || ((site.inside)(q) > site.ring + 0.9 + half[i] && claim.free(p3(p.x, p.y, p.z + 0.4), half[i] + 0.5, 89) && claim.free(p3(p.x, p.y, p.z + 1.7), half[i] + 0.4, 89));
            if !air {
                why[4] += 1;
                return false;
            }
            (i + 9..n).all(|j| abs(line[j].z - p.z) > 3.2 || dist2(v[j], v[i]) > half[i] + half[j] + 0.8)
        });
        if !good {
            continue;
        }
        let mut feet: Vec<(V2, f64)> = Vec::new();
        let mut last = 0;
        let mut i = 4;
        while i + 3 < n {
            let p = line[i];
            let q = p2(p.x, p.y);
            let clear = zones(q) > 0.7 && site.gates.iter().all(|g| dist2(g.0, q) > 3.6) && (1..max(p.z - 1.0, 1.0) as usize).all(|z| claim.free(p3(p.x, p.y, z as f64), 0.45, 89));
            if p.z < 1.3 {
                last = i;
            } else if clear {
                feet.push((q, p.z));
                last = i;
                i += 6;
            } else if i - last > 15 {
                break;
            }
            i += 1;
        }
        if n - last > 16 {
            why[6] += 1;
            continue;
        }
        for (i, p) in line.iter().enumerate() {
            let w = half[i] + 0.2;
            claim.block(p3(p.x - w, p.y - w, p.z - 0.7), p3(p.x + w, p.y + w, p.z + 2.5), 89);
        }
        for f in feet.iter() {
            claim.pole(f.0, 0.4, f.1, 89);
        }
        let mut ends = vec![(a, z0)];
        if !down {
            ends.push((b, z1));
        }
        return Some(Walk { line, half, feet, ends });
    }
    None
}

fn draw_walk(m: &mut Model, w: &Walk, lk: &crate::slides::Look, kit: &[Mat; 3], tints: &mut Vec<(usize, C3)>, lamps: &mut Vec<(V3, f64, C3)>, rng: &mut Rng) {
    let n = w.line.len();
    let side = |i: usize| -> V3 {
        let (a, b) = (w.line[i.max(1) - 1], w.line[slides::few(i + 1, n - 1)]);
        unit(p3(a.y - b.y, b.x - a.x, 0.0))
    };
    let at = |i: usize, k: f64, z: f64| -> V3 {
        let (p, s) = (w.line[i], side(i));
        p3(p.x + s.x * w.half[i] * k, p.y + s.y * w.half[i] * k, p.z + z)
    };
    let strip = |m: &mut Model, mat: Mat, a: (f64, f64), b: (f64, f64), n0: usize, n1: usize| {
        let net: Vec<Vec<V3>> = (n0..n1).map(|i| vec![at(i, a.0, a.1), at(i, b.0, b.1)]).collect();
        m.grid(mat, &net, false, 1);
    };
    let deck = [Mat::Timber, Mat::Paving, Mat::Oak, Mat::WetDeck, Mat::Mosaic, Mat::Concrete][rng.below(6)];
    m.el(Kind::Slab, "raised path");
    strip(m, deck, (1.0, 0.0), (-1.0, 0.0), 0, n);
    m.el(Kind::Beam, "box girder of the path");
    let face = [lk.frame, Mat::ShellWhite, kit[0], Mat::Concrete][rng.below(4)];
    strip(m, face, (1.0, -0.28), (1.0, 0.03), 0, n);
    strip(m, face, (-1.0, 0.03), (-1.0, -0.28), 0, n);
    strip(m, face, (0.4, -0.62), (1.0, -0.28), 0, n);
    strip(m, face, (-1.0, -0.28), (-0.4, -0.62), 0, n);
    strip(m, face, (-0.4, -0.62), (0.4, -0.62), 0, n);
    m.el(Kind::Column, "column of the path");
    for (p, z) in w.feet.iter() {
        m.limb(face, p3(p.x, p.y, 0.0), p3(p.x, p.y, z - 1.5), 0.17, 0.17, 12);
        m.limb(face, p3(p.x, p.y, z - 1.5), p3(p.x, p.y, z - 0.6), 0.17, 0.42, 12);
        m.drum(Mat::Concrete, p.x, p.y, 0.34, 0.0, 0.12, 16);
    }
    m.check("guard.height", 1.1, 1.067, false);
    let sort = rng.below(4);
    let post = [Mat::Chrome, Mat::DarkMetal, Mat::Timber, kit[1]][rng.below(4)];
    for k in [1.0, -1.0] {
        // A path that ends on the floor needs no guard for its last steps.
        let ends = (1..n - 1).filter(|i| w.line[*i].z > 0.3).last().unwrap_or(2);
        m.el(Kind::Railing, "guard of the path");
        for i in 1..ends {
            m.limb(post, at(i, k * 0.97, 1.1), at(i + 1, k * 0.97, 1.1), 0.032, 0.032, 6);
            if i % 2 == 1 {
                m.limb(post, at(i, k * 0.97, 0.0), at(i, k * 0.97, 1.1), 0.026, 0.026, 6);
            }
            if sort == 1 || sort == 3 {
                for j in 1..11 {
                    let z = j as f64 * 0.1;
                    m.limb(if sort == 1 { Mat::Chrome } else { Mat::Fabric }, at(i, k * 0.97, z), at(i + 1, k * 0.97, z), 0.007, 0.007, 3);
                }
            }
        }
        if sort == 0 || sort == 2 {
            let (a, b) = ((k * 0.97, 0.06), (k * 0.97, if sort == 0 { 1.04 } else { 1.0 }));
            strip(m, if sort == 0 { Mat::Glass } else { kit[2] }, if k > 0.0 { a } else { b }, if k > 0.0 { b } else { a }, 1, ends + 1);
        }
    }
    // Hoops over a part of it, each a little further round the colours.
    if rng.chance(0.6) {
        let (from, long, h0, turn) = (4 + rng.below(n / 3), rng.range(0.25, 0.6) * n as f64, rng.unit(), rng.range(0.01, 0.05));
        for i in (from..slides::few(from + long as usize, n - 5)).step_by(1 + rng.below(2)) {
            tints.push((m.elems.len(), hue(h0 + i as f64 * turn, 0.75, 1.0)));
            m.el(Kind::Ornament, "hoop over the path");
            // Two straight legs and half a round between them.
            let mut line = vec![at(i, 1.0, 0.0), at(i, 1.0, 0.7), at(i, 1.0, 1.4)];
            line.extend((1..12).map(|j| at(i, cos(PI * j as f64 / 12.0), 1.4 + 1.1 * sin(PI * j as f64 / 12.0))));
            line.extend([at(i, -1.0, 1.4), at(i, -1.0, 0.7), at(i, -1.0, 0.0)]);
            for w in line.windows(2) {
                m.limb(Mat::ShellWhite, w[0], w[1], 0.045, 0.045, 6);
            }
        }
        tints.push((m.elems.len(), WHITE));
    }
    m.el(Kind::Ornament, "lamp");
    for i in (3..n - 3).step_by(7) {
        for k in [1.0, -1.0] {
            let p = at(i, k * 0.97, 1.13);
            m.cube(Mat::Lamp, p.x - 0.07, p.y - 0.07, p.z, p.x + 0.07, p.y + 0.07, p.z + 0.16);
        }
        let p = at(i, 0.0, 1.3);
        lamps.push((p, 0.3, [1.0, 0.78, 0.5]));
    }
    m.close();
}

/// Green that hangs from the edges of the galleries, and strings of lights
/// from side to side. Both go only where the air is still free.
fn dress(m: &mut Model, site: &Site, claim: &Claim, open: &[(V2, f64, f64)], tints: &mut Vec<(usize, C3)>, lamps: &mut Vec<(V3, f64, C3)>, rng: &mut Rng) -> (usize, usize) {
    let (mut green, mut strings) = (0, 0);
    if site.galleries.is_empty() {
        return (0, 0);
    }
    let share = [0.0, 0.25, 0.45, 0.7][rng.below(4)];
    let seed = rng.next() % 90000;
    let rings = (site.around)(site.ring + 0.16);
    let long = rng.range(0.6, 2.6);
    let leaf = [Mat::Leaf, Mat::Leaf, Mat::Moss, Mat::Grass][rng.below(4)];
    let flower = [Mat::Blossom, Mat::Citrus, Mat::Coral, Mat::Violet][rng.below(4)];
    for (i, g) in site.galleries.iter().enumerate() {
        for ring in rings.iter() {
            let n = ring.len();
            for k in 0..n {
                let (a, b) = (ring[k], ring[(k + 1) % n]);
                let c = mid_(a, b);
                let l = dist2(a, b);
                // In stretches, not everywhere, and never where one steps off.
                if l < 0.2 || noise(c.x * 0.09, c.y * 0.09, seed + i as u64) > share || open.iter().any(|o| abs(o.2 - g) < 0.6 && dist2(o.0, c) < o.1 + 0.6) || !claim.free(p3(c.x, c.y, g - 1.0), 0.3, 90) {
                    continue;
                }
                let d = p2((b.x - a.x) / l, (b.y - a.y) / l);
                // The way out over the hall.
                let u = if (site.inside)(p2(c.x - d.y * 0.5, c.y + d.x * 0.5)) > (site.inside)(c) { p2(-d.y, d.x) } else { p2(d.y, -d.x) };
                let at = |s: f64, o: f64, z: f64| p3(a.x + d.x * s + u.x * o, a.y + d.y * s + u.y * o, z);
                if green % 5 == 0 {
                    m.el(Kind::Tree, "hanging garden");
                }
                m.bar(Mat::Timber, at(-0.02, 0.0, g - 0.1), at(l + 0.02, 0.0, g - 0.1), 0.24, 0.24);
                let mut s = rng.range(0.0, 0.2);
                while s < l {
                    let down = long * rng.range(0.3, 1.0) * (0.5 + noise(c.x * 0.7, c.y * 0.7, seed + 7));
                    let mut z = g + 0.12;
                    let mut o = 0.13;
                    let mut j = 0;
                    while z > g - down {
                        let (w, h) = (rng.range(0.07, 0.15), rng.range(0.12, 0.24));
                        let e = s + rng.range(-0.1, 0.1);
                        let out = o + rng.range(0.03, 0.14);
                        let mat = if j % 7 == 5 && rng.chance(0.6) { flower } else { leaf };
                        m.tri(mat, at(e - w, o, z), at(e, out, z - h), at(e + w, o, z));
                        m.tri(mat, at(e - w, o, z), at(e + w, o, z), at(e, o + 0.05, z + h * 0.6));
                        z -= h * 0.62;
                        o = 0.15 + rng.range(-0.02, 0.05);
                        j += 1;
                    }
                    s += rng.range(0.16, 0.3);
                }
                green += 1;
            }
        }
    }
    let many = [0, 6, 14, 26][rng.below(4)];
    let h0 = rng.unit();
    let spread = [0.0, 0.08, 0.33, 0.6][rng.below(4)];
    let paper = rng.chance(0.4);
    for _ in 0..many * 14 {
        if strings >= many {
            break;
        }
        let g = site.galleries[rng.below(site.galleries.len())];
        let (Some((w0, n0)), Some((w1, n1))) = ((site.rim)(rng), (site.rim)(rng)) else { continue };
        let on = |w: V2, n: V2| p3(w.x - n.x * (site.ring + 0.05), w.y - n.y * (site.ring + 0.05), g - 0.2);
        let (a, b) = (on(w0, n0), on(w1, n1));
        let l = len(sub(b, a));
        if l < 9.0 || l > 46.0 {
            continue;
        }
        let sag = l * rng.range(0.05, 0.1);
        let n = (l / 0.9) as usize;
        let at = |i: usize| {
            let t = i as f64 / n as f64;
            p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), a.z - sag * 4.0 * t * (1.0 - t))
        };
        if !(3..n - 2).all(|i| (site.inside)(p2(at(i).x, at(i).y)) > site.ring + 0.3 && claim.free(at(i), 0.7, 86)) {
            continue;
        }
        m.el(Kind::Ornament, "wire of the lights");
        for i in 0..n {
            m.limb(Mat::DarkMetal, at(i), at(i + 1), 0.008, 0.008, 3);
        }
        let tone = if spread == 0.0 { [1.0, 0.82, 0.55] } else { hue(h0 + spread * strings as f64, 0.6, 1.0) };
        tints.push((m.elems.len(), tone));
        m.el(Kind::Ornament, "string of lights");
        let r = if paper { 0.16 } else { 0.055 };
        for i in 1..n {
            if paper && i % 2 == 0 {
                continue;
            }
            let p = at(i);
            m.lathe(Mat::Lamp, p.x, p.y, &[(0.0, p.z - 0.03 - 2.0 * r), (r * 0.8, p.z - 0.03 - 1.6 * r), (r, p.z - 0.03 - r), (r * 0.8, p.z - 0.03 - 0.4 * r), (0.0, p.z - 0.03)], 8, 0.0, TAU, 1);
            if i % 8 == 4 {
                lamps.push((p3(p.x, p.y, p.z - 0.4), 0.22, tone));
            }
        }
        tints.push((m.elems.len(), WHITE));
        strings += 1;
    }
    m.close();
    (green, strings)
}

/// Fills a hall. Nothing here knows what outline the hall has.
pub fn fill(site: &Site, wish: &Wish, rng: &mut Rng) -> Made {
    let mut own = Model::new();
    let m = &mut own;
    m.leaves = 260;
    m.storeys.push(Storey { level: 0.0, height: site.h });
    let inside = |p: V2| (site.inside)(p);
    let far = max(max(-site.b[0], site.b[2]), max(-site.b[1], site.b[3])) + 1.0;
    let mut tints: Vec<(usize, C3)> = vec![(0, WHITE)];
    let mut lamps: Vec<(V3, f64, C3)> = Vec::new();
    let any = |rng: &mut Rng| p2(rng.range(site.b[0], site.b[2]), rng.range(site.b[1], site.b[3]));

    // ---- how much floor there is, and what leads --------------------------
    let mut spots: Vec<V2> = Vec::new();
    let mut y = site.b[1];
    while y < site.b[3] {
        let mut x = site.b[0];
        while x < site.b[2] {
            if inside(p2(x, y)) > 0.0 {
                spots.push(p2(x, y));
            }
            x += 1.5;
        }
        y += 1.5;
    }
    let area = spots.len() as f64 * 2.25;
    // 0 a lagoon, 1 a garden with a river, 2 pools to play in, 3 towers, 4 a
    // river round all of it, 5 a fair, 6 many small things, 7 a mountain.
    let lead = rng.below(8);
    let edge = site.ring + 1.4;
    let river_w = rng.range(3.0, 4.8);
    let mut by_wall = lead == 4 || (site.deep > 26.0 && rng.chance(0.25));
    let wall_k = edge + 0.8 + rng.range(0.0, 2.5) + river_w / 2.0;
    let mut shut = if by_wall { wall_k + river_w / 2.0 + 1.6 } else { edge };

    // ---- the great parts, each where most room is left ---------------------
    let mut lagoons: Vec<Blob> = Vec::new();
    let mut gardens: Vec<Blob> = Vec::new();
    let mut plays: Vec<Blob> = Vec::new();
    let mut towers: Vec<V2> = Vec::new();
    let mut squares: Vec<V2> = Vec::new();
    let sand = if rng.chance(0.65) { rng.range(3.0, 7.5) } else { 0.0 };
    let garden_river = rng.chance(0.7) || lead == 1;
    let beyond = if garden_river { 1.4 + river_w } else { 0.6 };
    // Landing banks come before all else: a slide comes down over eight to
    // thirteen metres and runs out over nine, so each bank is a straight strip of open
    // floor. Everything else is laid round them.
    let mut banks: Vec<(V2, V2, f64)> = Vec::new();
    let n_bank = if wish.slides >= 0.0 { 1 + (wish.slides / 3.0) as usize } else { 3 + (area / 330.0) as usize }.min(32);
    for turn in 0..2 {
        // A river along the walls takes the floor that slides come out on. If
        // it leaves too little of it, the river is left out and not the slides.
        if turn == 1 {
            if !by_wall || banks.len() * 2 >= n_bank {
                break;
            }
            by_wall = false;
            shut = edge;
            banks.clear();
        }
        for i in 0..n_bank {
            let mut best: Option<(f64, (V2, V2, f64))> = None;
            for _ in 0..2600 {
                let q = p2(rng.range(site.b[0], site.b[2]), rng.range(site.b[1], site.b[3]));
                let (t, half, w) = (rng.range(0.0, TAU), rng.range(if i < 4 { 8.6 } else { 7.6 }, 13.0), rng.range(if i < 4 { 3.2 } else { 2.5 }, if i < 3 { 9.5 } else { 6.5 }));
                let on = |u: f64| p2(q.x + u * half * cos(t), q.y + u * half * sin(t));
                let clear = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|u| {
                    let p = on(*u);
                    inside(p) > shut + w && site.gates.iter().all(|g| dist2(g.0, p) > w + 3.0) && site.taken.iter().all(|k| dist2(k.0, p) > w + k.1 - 0.4)
                        && banks.iter().all(|b| off(p, b.0, b.1) > w + b.2 + 0.3)
                });
                if clear {
                    // Along the walls rather than across the middle, and wide.
                    let worth = half * 0.5 + 3.0 * w - 0.5 * max(inside(q) - shut - w, 0.0) + rng.range(0.0, 9.0);
                    if best.as_ref().map_or(true, |b| worth > b.0) {
                        best = Some((worth, (on(-1.0), on(1.0), w)));
                    }
                }
            }
            if let Some(b) = best {
                banks.push(b.1);
            }
        }
    }
    let (by_wall, shut) = (by_wall, shut);
    let said_first = ["a lagoon", "a garden with a river round it", "pools to play in", "slide towers", if by_wall { "a river round the hall" } else { "slides" }, "a fair", "many small parts", "a mountain"][lead];
    // What is left round a point, away from walls, doors and other parts.
    let room = |p: V2, l: &[Blob], g: &[Blob], q: &[Blob], t: &[V2], s: &[V2]| -> f64 {
        let mut r = inside(p) - shut;
        for d in site.gates.iter() {
            r = min(r, dist2(d.0, p) - 6.0);
        }
        for d in site.taken.iter() {
            r = min(r, dist2(d.0, p) - d.1 - 1.8);
        }
        for b in banks.iter() {
            r = min(r, off(p, b.0, b.1) - b.2);
        }
        r = min(r, min(-most_of(l, p) - sand - 2.4, min(-most_of(g, p) - beyond - 2.4, -most_of(q, p) - 3.0)));
        for d in t.iter() {
            r = min(r, dist2(*d, p) - 8.0);
        }
        for d in s.iter() {
            r = min(r, dist2(*d, p) - 6.8);
        }
        r
    };
    let spread = |least: f64, most: f64, more: f64, around: f64, free: &dyn Fn(V2) -> f64, rng: &mut Rng| -> Option<Blob> {
        let mut best: Option<(f64, f64, V2)> = None;
        for _ in 0..420 {
            let q = p2(rng.range(site.b[0], site.b[2]), rng.range(site.b[1], site.b[3]));
            let r = min(free(q) - around, most);
            if r > least {
                let worth = r + rng.range(0.0, 0.35 * most);
                if best.map_or(true, |b| worth > b.0) {
                    best = Some((worth, r, q));
                }
            }
        }
        let (_, r, at) = best?;
        let r = r * rng.range(0.82, 0.98);
        let mut lobes = vec![(at, at, r)];
        // Arms that reach on into what else is free.
        let mut from = (at, r);
        for _ in 0..(more * rng.unit() + 0.5) as usize {
            for _ in 0..24 {
                let t = rng.range(0.0, TAU);
                let l = from.1 * rng.range(0.7, 1.7);
                let q = p2(from.0.x + l * cos(t), from.0.y + l * sin(t));
                let w = min(min(free(q) - around, free(mid_(from.0, q)) - around), r) * 0.92;
                if w > least * 0.7 {
                    lobes.push((from.0, q, w));
                    from = (q, w);
                    break;
                }
            }
        }
        Some(Blob { lobes, wave: min(r * 0.12, 1.4) * rng.unit(), seed: rng.next() % 90000, at, r })
    };
    let want = |asked: f64, free: f64| if asked >= 0.0 { asked as usize } else { max(free, 0.0) as usize };
    let big = root(area);
    let n_lagoon = want(wish.lagoons, match lead { 0 => 1.0 + area / 6500.0, 3 | 5 => rng.unit() * 1.4, 7 => 1.0, _ => area / 5200.0 * rng.range(0.4, 1.3) + 0.4 });
    let n_garden = want(wish.gardens, match lead { 1 => 1.0 + area / 5200.0, 7 => 1.0, 3 | 5 => rng.unit() * 1.3, _ => area / 5600.0 * rng.range(0.4, 1.4) + 0.4 });
    let n_play = want(wish.plays, match lead { 2 => 2.0 + area / 2100.0, 6 => 2.0 + area / 2400.0, _ => 1.0 + area / 3600.0 * rng.range(0.5, 1.4) });
    let n_tower = want(wish.towers, match lead { 3 => 2.0 + area / 850.0, 5 => 1.0 + area / 2600.0, _ => 1.2 + area / 1350.0 * rng.range(0.7, 1.3) }).min(12);
    let n_ride = want(wish.rides, match lead { 5 => 3.0 + area / 700.0, 6 => 2.0 + area / 1500.0, _ => 1.0 + area / 2300.0 * rng.range(0.4, 1.4) }).min(14);
    let mut turns: Vec<usize> = Vec::new();
    for (k, n) in [(0, n_lagoon), (1, n_garden), (2, n_play), (3, n_tower), (4, n_ride)] {
        turns.extend(std::iter::repeat(k).take(n));
    }
    for i in 0..turns.len() {
        let j = i + rng.below(turns.len() - i);
        turns.swap(i, j);
    }
    // What leads comes first, and a tower or two before the rest.
    let first = [0, 1, 2, 3, 0, 4, 2, 1][lead];
    turns.sort_by_key(|k| if *k == first { 0 } else { 1 });
    let t2 = turns.iter().position(|k| *k == 3);
    if let Some(i) = t2 {
        let k = turns.remove(i);
        let j = slides::few(1, turns.len());
        turns.insert(j, k);
    }
    for k in turns.iter() {
        let free = |p: V2| room(p, &lagoons, &gardens, &plays, &towers, &squares);
        // Some of the floor stays open, for people to walk.
        let full = spots.iter().filter(|p| free(**p) < 0.0 && inside(**p) > shut).count() as f64 / max(spots.iter().filter(|p| inside(**p) > shut).count() as f64, 1.0);
        if full > 0.82 {
            break;
        }
        let led = *k == first && (match k { 0 => lagoons.len(), 1 => gardens.len(), 2 => plays.len(), _ => 1 }) == 0;
        match k {
            0 => {
                let most = big * if led { rng.range(0.2, 0.3) } else { rng.range(0.09, 0.17) };
                if let Some(b) = spread(5.0, most, 3.0, sand + 1.0, &free, rng) {
                    lagoons.push(b);
                }
            }
            1 => {
                let most = big * if led { rng.range(0.18, 0.26) } else { rng.range(0.08, 0.15) };
                if let Some(b) = spread(5.0, most, 2.4, beyond + 1.0, &free, rng) {
                    gardens.push(b);
                }
            }
            2 => {
                if let Some(b) = spread(5.2, rng.range(7.0, 15.0), 2.0, 1.0, &free, rng) {
                    plays.push(b);
                }
            }
            _ => {
                let need = if *k == 3 { 7.2 } else { 5.0 };
                let mut best = (0.0, p2(0.0, 0.0));
                for _ in 0..500 {
                    let q = p2(rng.range(site.b[0], site.b[2]), rng.range(site.b[1], site.b[3]));
                    let r = free(q);
                    // The slides of a tower need air: it stands under the
                    // high part of the ceiling, and far from the last one.
                    let apart = towers.iter().fold(40.0, |v, t| min(v, dist2(*t, q)));
                    let worth = if *k == 3 { (site.top)(q) + apart * 0.5 - max(r - 12.0, 0.0) * 0.4 } else { 10.0 - min(r, 9.0) } + rng.range(0.0, 8.0);
                    if r > need && worth > best.0 {
                        best = (worth, q);
                    }
                }
                if best.0 > 0.0 {
                    if *k == 3 { towers.push(best.1) } else { squares.push(best.1) }
                }
            }
        }
    }
    let lagoon = |p: V2| most_of(&lagoons, p);
    // Islands in the larger lagoons.
    let mut isles: Vec<(V2, f64)> = Vec::new();
    for l in lagoons.iter() {
        for _ in 0..rng.below(4) {
            let (t, u) = (rng.range(0.0, TAU), rng.range(0.0, 0.55) * l.r);
            let q = p2(l.at.x + u * cos(t), l.at.y + u * sin(t));
            let r = rng.range(1.8, max(l.r * 0.24, 1.9));
            if l.v(q) > r + 3.2 && isles.iter().all(|i| dist2(i.0, q) > i.1 + r + 2.6) {
                isles.push((q, r));
            }
        }
    }
    let wet = |p: V2| isles.iter().fold(lagoon(p), |v, i| min(v, dist2(p, i.0) - i.1));
    let garden = |p: V2| most_of(&gardens, p);
    let played = |p: V2| most_of(&plays, p);
    let river = |p: V2| -> f64 {
        let mut v = -1.0e3;
        if garden_river && !gardens.is_empty() {
            v = river_w / 2.0 - abs(garden(p) + 1.4 + river_w / 2.0);
        }
        if by_wall {
            v = max(v, river_w / 2.0 - abs(inside(p) - wall_k));
        }
        v
    };
    // The path in a garden keeps one distance from its edge, and spurs lead
    // from it over the river.
    let ways_in: Vec<Vec<(V2, V2, V2)>> = gardens.iter().map(|g| {
        let mut out: Vec<(V2, V2, V2)> = Vec::new();
        for _ in 0..60 {
            if out.len() >= 3 {
                break;
            }
            let t = rng.range(0.0, TAU);
            let on = |u: f64| p2(g.at.x + u * cos(t), g.at.y + u * sin(t));
            let at = |v: f64| {
                let mut u = 0.0;
                while u < 90.0 && g.v(on(u)) > v {
                    u += 0.25;
                }
                on(u)
            };
            let (a, b, c) = (at(g.r * 0.42), at(-0.9), at(-beyond - 1.0));
            // The river has to be crossed square, not along its length.
            if dist2(b, c) < beyond + 3.0 && inside(c) > edge && out.iter().all(|o| dist2(o.1, b) > g.r * 0.9) {
                out.push((a, b, c));
            }
        }
        out
    }).collect();
    let path = |p: V2| -> f64 {
        let mut d = 1.0e3;
        for (g, w) in gardens.iter().zip(ways_in.iter()) {
            d = min(d, abs(g.v(p) - g.r * 0.42));
            for (a, b, _) in w.iter() {
                d = min(d, off(p, *a, *b));
            }
        }
        1.15 - d
    };
    let hill = if wish.hill >= 0.0 { wish.hill } else if lead == 7 { rng.range(4.0, 8.5) } else { rng.range(0.6, 4.2) };
    let steep = max(4.0, hill * 1.35);
    let lift = |p: V2| 0.28 + hill * smooth(limit(min(garden(p), -path(p)) / steep, 0.0, 1.0));

    // ---- the air that is taken before a slide may choose its line ----------
    let mut claim = Claim::new(far, -2.0, site.h + 2.0, 1.0);
    claim.exact = true;
    let mut x = -far;
    while x < far {
        let mut y = -far;
        while y < far {
            let p = p2(x, y);
            let v = inside(p);
            if v < 0.75 {
                claim.block(p3(x, y, -1.0), p3(x, y, site.h + 1.0), 90);
            } else {
                claim.block(p3(x, y, (site.top)(p) - 0.7), p3(x, y, site.h + 1.0), 90);
                if v < site.ring + 0.6 {
                    for g in site.galleries.iter() {
                        claim.block(p3(x, y, g - 0.6), p3(x, y, g + 2.4), 90);
                    }
                }
                if lagoon(p) > -sand - 1.0 || river(p) > -1.0 {
                    claim.block(p3(x, y, -1.0), p3(x, y, 3.0), 91);
                }
                if garden(p) > 0.0 {
                    claim.block(p3(x, y, -1.0), p3(x, y, lift(p) + 2.6), 91);
                }
                if played(p) > -1.0 {
                    claim.block(p3(x, y, -1.0), p3(x, y, 4.6), slides::POOL);
                }
            }
            y += 1.0;
        }
        x += 1.0;
    }
    for t in site.taken.iter() {
        claim.block(p3(t.0.x - t.1, t.0.y - t.1, 0.0), p3(t.0.x + t.1, t.0.y + t.1, site.h), 90);
    }
    for q in squares.iter() {
        claim.block(p3(q.x - 4.6, q.y - 4.6, -1.0), p3(q.x + 4.6, q.y + 4.6, 8.0), 93);
    }
    // The largest thing in each pool stands in the middle of it.
    let keeps: Vec<V2> = plays.iter().map(|b| b.at).collect();
    for b in plays.iter() {
        let r = min(b.r * 0.72, 8.8);
        claim.block(p3(b.at.x - r, b.at.y - r, -1.0), p3(b.at.x + r, b.at.y + r, if b.r > 9.5 { 10.0 } else { 7.0 }), 93);
    }

    // ---- railways -----------------------------------------------------------
    let zones = |p: V2| -> f64 {
        let mut r = min(-garden(p) - 0.2, min(-river(p), -played(p)));
        for t in towers.iter() {
            r = min(r, dist2(*t, p) - 7.0);
        }
        // No foot of anything stands where slides come out.
        for b in banks.iter() {
            r = min(r, off(p, b.0, b.1) - b.2);
        }
        r
    };
    // No railway goes through the place of a tower.
    for t in towers.iter() {
        claim.block(p3(t.x - 6.0, t.y - 6.0, 0.0), p3(t.x + 6.0, t.y + 6.0, site.h), 94);
    }
    let mut rails: Vec<Rail> = Vec::new();
    let many = want(wish.rails, if lead == 5 { 1.6 + rng.unit() } else { rng.unit() * 2.2 });
    for i in 0..many {
        let coaster = (i + rng.below(2)) % 2 == 0 && site.h > 12.0;
        if let Some(r) = railway(site, &mut claim, &zones, coaster, rng) {
            rails.push(r);
        }
    }
    let mut decks: Vec<Deck> = Vec::new();
    let many = want(wish.decks, if site.galleries.is_empty() { 0.0 } else { area / 1100.0 * rng.range(0.4, 1.6) + 1.0 });
    for _ in 0..many.min(16) {
        if let Some(d) = terrace(site, &mut claim, &zones, &decks, rng) {
            decks.push(d);
        }
    }
    let mut why_walk = [0usize; 7];
    let brinks = brinks(site);
    let mut walks: Vec<Walk> = Vec::new();
    let many_walks = want(wish.walks, if site.galleries.is_empty() { 0.0 } else { area / 1500.0 * rng.range(0.6, 1.5) + 0.7 });
    // One raised path goes first, to leave from; the others are threaded
    // between the slides when those have their lines.
    for _ in 0..many_walks.min(1) {
        if let Some(w) = walkway(site, &mut claim, &brinks, &zones, &walks, &[], &mut why_walk, rng) {
            walks.push(w);
        }
    }
    claim.release(94);

    // ---- the towers and the slides ------------------------------------------
    let mut lk = slides::look(rng);
    lk.frame = [Mat::Titanium, Mat::ShellWhite, Mat::Aqua, Mat::Steel, Mat::Lime, Mat::Coral, Mat::DarkMetal, Mat::Citrus, Mat::Timber][rng.below(9)];
    lk.deck = [Mat::Limestone, Mat::FloorStone, Mat::Paving, Mat::Timber, Mat::Tile, Mat::Mosaic][rng.below(6)];
    let tones = harmony(rng);
    let mut masts = flume::Masts::new();
    masts.reach = 6.0;
    masts.slab = true;
    let mut rides: Vec<flume::Ride> = Vec::new();
    let mut exits: Vec<flume::Exit> = Vec::new();
    // Start: where, which way, how far it holds the air, and the gallery it
    // leaves from, if any.
    let mut from: Vec<(V3, f64, f64, Option<(V2, f64)>)> = Vec::new();
    let mut eyes: Vec<(&'static str, V3, V3)> = Vec::new();
    let mut peak = (0.0, p2(0.0, 0.0), 0.0);
    let mean = spots.iter().fold(p2(0.0, 0.0), |a, p| p2(a.x + p.x / spots.len() as f64, a.y + p.y / spots.len() as f64));
    let rise = rng.range(3.0, 3.35);
    let mut stand: Vec<V2> = Vec::new();
    for (i, at) in towers.iter().enumerate() {
        let clear = (0..8).fold(1.0e3, |v, k| {
            let t = k as f64 / 8.0 * TAU;
            min(v, (site.top)(p2(at.x + 5.0 * cos(t), at.y + 5.0 * sin(t))))
        }) - 4.8;
        let most = (clear / rise).floor();
        // One goes up as far as it may; the others are lower, each its own.
        let levels = if i == 0 { most } else { max((most * rng.range(0.45, 1.0)).floor(), min(most, 3.0)) };
        if levels < 2.0 {
            continue;
        }
        let out = (0..16).map(|k| {
            let t = k as f64 / 16.0 * TAU;
            let mut u = 6.0;
            while u < 60.0 && inside(p2(at.x + u * cos(t), at.y + u * sin(t))) > 3.0 {
                u += 1.5;
            }
            (u + rng.range(0.0, 8.0), t)
        }).fold((0.0, 0.0), |a: (f64, f64), b| if b.0 > a.0 { b } else { a }).1;
        let (tw, starts) = flume::tower(m, *at, out, levels as usize, rise, rng.range(1.4, 1.9), i == 0 && rng.chance(0.6), &lk, &mut claim, 5 + i as u16, rng);
        stand.push(*at);
        if tw.top > peak.0 {
            peak = (tw.top, *at, tw.w);
        }
        for (p, head) in starts.into_iter().chain(tw.sides.iter().copied()) {
            from.push((p, head, len(p3(tw.w, tw.d, 0.0)) * 0.5 + 1.5, None));
        }
    }
    // The edge of every terrace is a place to start from.
    for d in decks.iter() {
        let mut had: Vec<V2> = Vec::new();
        for _ in 0..60 {
            if d.edge.is_empty() || had.len() >= 5 || d.z < 3.9 {
                break;
            }
            let (a, b) = d.edge[rng.below(d.edge.len())];
            let e = mid_(a, b);
            let f = |x: f64, y: f64| d.v(site, p2(e.x + x, e.y + y));
            let (gx, gy) = (f(0.5, 0.0) - f(-0.5, 0.0), f(0.0, 0.5) - f(0.0, -0.5));
            let head = angle(-gy, -gx) + rng.range(-0.1, 0.1);
            let p = p3(e.x + 2.7 * cos(head), e.y + 2.7 * sin(head), d.z + 0.22);
            if (site.inside)(e) < site.ring + 1.5 || had.iter().any(|q| dist2(*q, e) < 4.5) || !claim.free(p3(p.x + 3.0 * cos(head), p.y + 3.0 * sin(head), d.z), 1.5, 1) {
                continue;
            }
            had.push(e);
            from.push((p, head, 3.4, Some((e, d.z))));
        }
    }
    // The galleries are places to start from as well.
    let mut lips: Vec<(V2, f64)> = walks.iter().flat_map(|w| w.ends.iter().copied()).collect();
    let had_lips = lips.len();
    for _ in 0..900 {
        if site.galleries.is_empty() || brinks.is_empty() || lips.len() >= had_lips + 10 + (area / 400.0) as usize {
            break;
        }
        let high = site.galleries[rng.below(site.galleries.len())];
        let (e, n) = brinks[rng.below(brinks.len())];
        if high < 3.9 || lips.iter().any(|s| abs(s.1 - high) < 1.0 && dist2(s.0, e) < 7.0) || site.taken.iter().any(|t| dist2(t.0, e) < t.1 + 3.0) {
            continue;
        }
        let head = angle(n.y, n.x) + rng.range(-0.2, 0.2);
        let p = p3(e.x + 2.7 * cos(head), e.y + 2.7 * sin(head), high + 0.22);
        if !claim.free(p3(p.x + 3.0 * cos(head), p.y + 3.0 * sin(head), high), 1.5, 1) {
            continue;
        }
        lips.push((e, high));
        from.push((p, head, 3.4, Some((e, high))));
    }
    from.sort_by(|a, b| b.0.z.partial_cmp(&a.0.z).unwrap());
    // The widest shapes come before all others, while the air is empty.
    let mut early = 0;
    for _ in 0..80 {
        if from.is_empty() {
            break;
        }
        let i = rng.below(from.len());
        if early < 6 && i >= early && from[i].0.z > 9.0 && from[i].0.z < 25.0 {
            let one = from.remove(i);
            from.insert(0, one);
            early += 1;
        }
    }
    use Family::*;
    let kinds = [
        Funnel, Loop, Raft, Tube, Boomerang, Bowl, Racer, Halfpipe, Snake, Tantrum, Tube2, Body,
        Coaster, Dropout, Lightline, Speed, Spiral, Zerog, Saucer, Constrictor, Wide, Capsule, Toddler,
    ];
    // Every park has favourites, so that one is full of racers and the next
    // of cones.
    let love: Vec<f64> = kinds.iter().map(|_| 11.0 * rng.unit() * rng.unit()).collect();
    let mut count = vec![0usize; kinds.len()];
    // A kind that found no way here is asked for less often, or the widest
    // shapes would be tried for ever and nothing else ever.
    let mut tired = vec![0.0; kinds.len()];
    let field = |p: V2, z: f64| {
        let v = inside(p);
        if site.galleries.iter().any(|g| z > g - 1.6 && z < g + 2.6) { v - site.ring } else { v }
    };
    let land = |p: V2, r: f64| -> bool {
        inside(p) > 1.5 + r && garden(p) < -beyond - 1.2 - r && river(p) < -1.2 - r && played(p) < -1.2 - r && lagoon(p) < -sand - 1.0 - r
            && stand.iter().all(|q| dist2(p, *q) > r + 5.5) && squares.iter().all(|q| dist2(p, *q) > r + 6.0) && site.gates.iter().all(|g| dist2(p, g.0) > r + 4.2)
            && rails.iter().flat_map(|k| k.feet.iter()).chain(walks.iter().flat_map(|w| w.feet.iter())).all(|f| dist2(p, f.0) > r + 1.0)
            && decks.iter().flat_map(|d| d.feet.iter()).all(|f| dist2(p, *f) > r + 1.0)
    };
    let most = if wish.slides >= 0.0 { wish.slides as usize } else { slides::few(8 + (area / 210.0) as usize, 44) };
    let mut used = vec![false; from.len()];
    let mut docks: Vec<crate::weave::Dock> = Vec::new();
    let (mut searched, mut unheld, mut joined, mut known) = (0, 0, 0, 0);
    let mut tall: Vec<f64> = Vec::new();
    let mut open: Vec<(V2, f64, f64)> = walks.iter().flat_map(|w| w.ends.iter().map(|e| (e.0, w.half[0] + 0.1, e.1))).collect();
    // The gallery has no guard where a terrace joins it.
    if !decks.is_empty() {
        for p in (site.around)(site.ring).into_iter().flatten() {
            for d in decks.iter().filter(|d| d.at.v(p) > 0.25) {
                open.push((p, 0.8, d.z));
            }
        }
    }
    let fine = m.lod;
    m.lod = 1;
    let limit_of = slides::few(240 + (area / 25.0) as usize, 440);
    let mut turnn = 0;
    // Why slides were given up: no place to come out, no line, a landing in
    // the way, too near another, no hold for its masts.
    let mut why = [0usize; 6];
    let mut search: Vec<String> = Vec::new();
    let rounds = 10;
    for (n, (p, head, hold, lip)) in (0..rounds).flat_map(|_| from.iter().enumerate()) {
        turnn += 1;
        if rides.len() >= most || searched > limit_of || (turnn > from.len() * 2 && rides.len() * 5 >= most * 4) {
            break;
        }
        let first = turnn <= early;
        if used[n] {
            continue;
        }
        // Two platforms at one height need room beside each other.
        if lip.is_some() && rides.iter().any(|r| abs(r.at[0].z - p.z) < 1.2 && dist2(p2(r.at[0].x, r.at[0].y), p2(p.x, p.y)) < 5.4) {
            continue;
        }
        // The way out into the most open air, as it is now.
        let who = 100 + n as u16;
        let mut far_most = (0.0, *p, *head);
        for _ in 0..13 {
            let a = *head + if lip.is_some() { rng.range(-0.95, 0.95) } else { rng.range(-0.5, 0.5) };
            let q = lip.map_or(*p, |l: (V2, f64)| p3(l.0.x + 2.7 * cos(a), l.0.y + 2.7 * sin(a), p.z));
            let mut u = *hold + 1.2;
            while u < 27.0 && claim.free(p3(q.x + u * cos(a), q.y + u * sin(a), q.z + 0.4 - u * 0.12), 2.0, who) {
                u += 1.5;
            }
            let v = u + rng.range(0.0, 4.0);
            if v > far_most.0 {
                far_most = (v, q, a);
            }
        }
        if far_most.0 < 13.0 {
            why[5] += 1;
            continue;
        }
        let (p, head) = (&far_most.1, &far_most.2);
        let mut can: Vec<(f64, usize)> = Vec::new();
        for (i, k) in kinds.iter().enumerate() {
            let q = flume::kindly(*k);
            let fall = p.z - 1.15;
            if (!first || matches!(*k, Bowl | Dropout | Saucer | Funnel | Boomerang)) && fall >= q.fall.0 * 0.85 && fall <= q.fall.1 * if q.slope_top > 0.25 { 1.6 } else { 3.6 } {
                let great = matches!(*k, Funnel | Loop | Boomerang | Bowl | Halfpipe | Tantrum | Dropout);
                can.push((count[i] as f64 * 5.0 + tired[i] - love[i] - if great { 3.0 } else { 0.0 } + rng.range(0.0, 5.0), i));
            }
        }
        can.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        // Places where it could come out, found before it is drawn.
        let mut pads: Vec<(V2, f64, f64)> = Vec::new();
        for t in 0..2400 {
            if pads.len() >= 22 {
                break;
            }
            // Mostly on a bank and along it, so that slides come out side by
            // side.
            let bank = if !banks.is_empty() && rng.chance(0.8) { Some(banks[rng.below(banks.len())]) } else { None };
            let e = match bank {
                Some((a, b, w)) => {
                    let (l, u, v) = (max(dist2(a, b), 0.1), rng.range(-0.2, 1.2), rng.range(-0.8, 0.8) * w);
                    p2(lerp(a.x, b.x, u) - (b.y - a.y) / l * v, lerp(a.y, b.y, u) + (b.x - a.x) / l * v)
                }
                None => any(rng),
            };
            if !land(e, 2.4) || dist2(e, p2(p.x, p.y)) < 9.0 {
                continue;
            }
            let a = match bank {
                Some((a, b, _)) => angle(b.y - a.y, b.x - a.x) + if rng.chance(0.5) { PI } else { 0.0 } + rng.range(-0.12, 0.12),
                None => rng.range(0.0, TAU),
            };
            let on = |u: f64, o: f64, z: f64| p3(e.x + u * cos(a) - o * sin(a), e.y + u * sin(a) + o * cos(a), z);
            // The last bend may lie nearer where the floor is short.
            let run_in = [13.0, 10.0, 7.5][t % 3];
            if (0..=ceil(run_in / 1.9) as usize).all(|i| claim.free(on(-1.9 * i as f64, 0.0, 1.3 + 0.05 * i as f64), 1.9, 1)) && (1..=5).all(|i| [-1.9, 0.0, 1.9].iter().all(|o| {
                let q = on(1.8 * i as f64, *o, 1.0);
                land(p2(q.x, q.y), 0.0) && claim.free(q, 0.9, 1)
            })) {
                pads.push((e, a, run_in));
            }
        }
        if pads.is_empty() {
            why[0] += 1;
        }
        // With no floor to come out on and no slide to run into, there is
        // nothing to look for.
        let ways_down = pads.len() + if p.z < 34.0 { docks.len() } else { 0 };
        if ways_down == 0 {
            continue;
        }
        // Two of the wide shapes and two plain lines, so that a start in tight
        // air gets one as well.
        let wide = |i: usize| matches!(kinds[i], Funnel | Loop | Boomerang | Bowl | Halfpipe | Tantrum | Dropout | Saucer | Zerog | Constrictor);
        let mut pick: Vec<(f64, usize)> = can.iter().filter(|c| wide(c.1)).take(2).copied().collect();
        pick.extend(can.iter().filter(|c| !wide(c.1)).take(2).copied());
        for (_, i) in pick.iter().take(if pads.is_empty() { 1 } else { 4 }) {
            searched += 1;
            let mut aim = mean;
            for _ in 0..30 {
                aim = if banks.is_empty() { any(rng) } else { let b = banks[rng.below(banks.len())]; mid_(b.0, b.1) };
                if land(aim, 4.0) && dist2(aim, p2(p.x, p.y)) > 14.0 {
                    break;
                }
            }
            let dry = |q: V2| land(q, -0.3);
            // Some keep to a lane along the walls, others go where they like.
            let free_line = rng.chance(0.5);
            let ask = flume::Ask {
                family: kinds[*i], from: *p, head: *head, ground: 0.0, room: 900.0, hold: *hold,
                walls: Some((far, far)), aim: Some(aim), lanes: 0, docks: docks.clone(), land: Some(&dry), pads: pads.clone(), field: if free_line { None } else { Some(&field) }, deep: site.deep, tight: true,
            };
            let (got, tally) = flume::design(&ask, &claim, who, rng, 60);
            let Some(r) = got else {
                if why[1] % 40 < 2 {
                    search.push(format!("{:?} from {:.0} m with {} ways out: {} {}", kinds[*i], p.z, pads.len(), tally.losses(), tally.words.join(" ")));
                }
                why[1] += 1;
                tired[*i] += 3.0;
                continue;
            };
            // What its landing needs, square to the way it comes out.
            let kin = flume::kindly(r.kind);
            let (e, a) = (r.end(), r.out());
            let long = if matches!(kin.ending, flume::Ending::Trough) { 4.0 } else { kin.splash().1 + 3.0 };
            let side = max(r.gauge * 0.5, kin.wide() * 0.8) + 1.3;
            let by = |u: f64, o: f64| p2(e.x + u * cos(a) - o * sin(a), e.y + u * sin(a) + o * cos(a));
            let corners = [by(0.0, -side), by(long, -side), by(long, side), by(0.0, side)];
            if r.dock.is_none() && !corners.iter().all(|c| land(*c, -0.3)) {
                why[2] += 1;
                continue;
            }
            rides.push(r);
            let near = flume::clearances(&rides, &masts) < 0.60;
            let r = rides.pop().unwrap();
            if near {
                why[3] += 1;
                continue;
            }
            // White shells take the colour that is laid over them; a second
            // shell of another tone makes the stripes.
            lk.shell = match rng.below(4) {
                0 => vec![Mat::ShellWhite, Mat::Titanium],
                1 => vec![Mat::ShellWhite, [Mat::Lagoon, Mat::Citrus, Mat::Blossom, Mat::Aqua][rng.below(4)]],
                _ => vec![Mat::ShellWhite],
            };
            let mut held = None;
            for _ in 0..5 {
                let start = *rng;
                let mut paper = Model::new();
                paper.lod = 1;
                let (mut some, mut kept) = (masts.clone(), claim.clone());
                kept.wade = true;
                let q = flume::build(&mut paper, &r, &lk, &|_, _| 0.0, &mut some, &mut kept, who, rng);
                if q.unheld > 0 {
                    continue;
                }
                some.size();
                rides.push(r.clone());
                let gap = flume::clearances(&rides, &some);
                rides.pop();
                if gap >= 0.60 {
                    held = Some(start);
                    break;
                }
            }
            let Some(mut same) = held else {
                why[4] += 1;
                continue;
            };
            used[n] = true;
            claim.wade = true;
            let begun = m.elems.len();
            let q = flume::build(m, &r, &lk, &|_, _| 0.0, &mut masts, &mut claim, who, &mut same);
            claim.wade = false;
            let tone = tones[rides.len() % tones.len()];
            m.close();
            for e in begun..m.elems.len() {
                tints.push((e, if is_shell(&m.elems[e].name) { tone } else { WHITE }));
            }
            tints.push((m.elems.len(), WHITE));
            if let Some((i, side)) = r.dock {
                joined += 1;
                if side > 0.0 { docks[i].left = false } else { docks[i].right = false }
            } else {
                r.take_landing(&mut claim, 0.0);
                let k = flume::kindly(r.kind);
                if r.lanes == 1 && !matches!(k.ending, flume::Ending::Trough | flume::Ending::Freefall) {
                    docks.push(crate::weave::Dock { e: r.end(), a: r.out(), half: k.envelope(), water: k.wide() * 1.6 + 2.3, left: true, right: true });
                }
            }
            if let Some((e, high)) = lip {
                open.push((*e, r.gauge * 0.5 + 1.3, *high));
            }
            unheld += q.unheld;
            masts.size();
            for (j, k) in masts.list.iter().enumerate() {
                if j >= known || k.top() > tall[j] + 0.05 {
                    for t in [Some(k.at), k.twin].into_iter().flatten() {
                        claim.pole(t, max(k.dia * 0.5 + 0.02, 0.36), k.top(), who);
                    }
                }
            }
            tall = masts.list.iter().map(|k| k.top()).collect();
            known = masts.list.len();
            exits.push(q.exit);
            rides.push(r);
            count[*i] += 1;
            break;
        }
    }
    masts.draw(m, &lk, &mut claim, 60, rng);
    m.lod = fine;
    let mut later: Vec<Walk> = Vec::new();
    let gone: Vec<(V2, f64)> = open.iter().map(|o| (o.0, o.2)).chain(walks.iter().flat_map(|w| w.ends.iter().copied())).collect();
    for _ in 1..many_walks {
        if let Some(w) = walkway(site, &mut claim, &brinks, &zones, &later, &gone, &mut why_walk, rng) {
            open.extend(w.ends.iter().map(|e| (e.0, w.half[0] + 0.1, e.1)));
            later.push(w);
        }
    }
    let walks: Vec<Walk> = walks.into_iter().chain(later).collect();
    claim.release(slides::POOL);
    claim.release(93);
    let landing = |p: V2| exits.iter().fold(-1.0e6, |v: f64, e| max(v, e.inside(p.x, p.y)));
    let mut feet: Vec<V2> = Vec::new();
    for p in masts.list.iter() {
        feet.push(p.at);
        feet.extend(p.twin);
    }

    // ---- the floor -----------------------------------------------------------
    let play_at = |p: V2| feet.iter().fold(played(p), |v, f| min(v, dist2(*f, p) - 1.15));
    let cell = limit(root(area) / 105.0, 0.55, 0.95);
    let (style, wide_wave, turnw, seedw) = (rng.below(7), rng.range(3.0, 9.5), rng.range(0.0, TAU), rng.next() % 9000);
    let heart = if lagoons.is_empty() { mean } else { lagoons[0].at };
    let pattern = |p: V2| -> f64 {
        let (u, v) = (p.x * cos(turnw) + p.y * sin(turnw), p.y * cos(turnw) - p.x * sin(turnw));
        let k = TAU / (wide_wave * 2.0);
        match style {
            0 => sin(k * (u + 1.9 * sin(v * TAU / 17.0))) / k,
            1 => sin(k * dist2(p, heart)) / k,
            2 => (noise(p.x / wide_wave, p.y / wide_wave, seedw) - 0.5) * wide_wave * 0.9,
            3 => sin(k * (u + 0.9 * abs(sin(v * TAU / 24.0)) * wide_wave * 0.5)) / k,
            4 => {
                let d = p2(p.x - heart.x, p.y - heart.y);
                let r = max(root(d.x * d.x + d.y * d.y), 1.0);
                sin(16.0 * angle(d.y, d.x) + r * 0.05) * r / 16.0
            }
            // Bands that keep step with the walls, and squares.
            5 => sin(k * inside(p)) / k,
            _ => sin(k * u) * sin(k * v) / k,
        }
    };
    let mut net: Vec<Vec<Spot>> = Vec::new();
    let (nx, ny) = (ceil((site.b[2] - site.b[0] + 1.6) / cell) as usize, ceil((site.b[3] - site.b[1] + 1.6) / cell) as usize);
    for j in 0..=ny {
        net.push((0..=nx).map(|i| {
            let p = p2(site.b[0] - 0.8 + i as f64 * cell, site.b[1] - 0.8 + j as f64 * cell);
            let g = garden(p);
            // Under the walls the floor goes on, but not under a door.
            let more = if site.gates.iter().any(|g| dist2(g.0, p) < 3.0) { 0.0 } else { 0.3 };
            let mut s: Spot = [0.0; 10];
            s[0] = p.x;
            s[1] = p.y;
            s[LAGOON] = wet(p);
            s[GARDEN] = g;
            s[PATH] = if g > -2.0 { path(p) } else { -9.0 };
            s[RIVER] = river(p);
            s[PLAY] = play_at(p);
            s[LAND] = landing(p);
            s[ROOM] = inside(p) + more;
            s[WAVE] = pattern(p);
            s
        }).collect());
    }
    let mut water = 0.0;
    for r in net.iter() {
        for p in r.iter() {
            if p[ROOM] > 0.3 && (p[LAGOON] > 0.0 || p[RIVER] > 0.0 || p[PLAY] > 0.0) {
                water += cell * cell;
            }
        }
    }
    let fl = Floor { net };
    let hall = (ROOM, 0.0, true);
    let zero = |_: &Spot| 0.0;
    let stones = [Mat::Limestone, Mat::FloorStone, Mat::Paving, Mat::Timber, Mat::Tile, Mat::Sand, Mat::WetDeck, Mat::Mosaic, Mat::Aqua, Mat::Whitewash];
    let mut other = |not: &[Mat], rng: &mut Rng| loop {
        let q = stones[rng.below(stones.len())];
        if !not.contains(&q) {
            return q;
        }
    };
    let second = other(&[lk.deck], rng);
    let prom = other(&[lk.deck, second], rng);
    let line = [Mat::Mosaic, Mat::Aqua, Mat::Coral, Mat::Lagoon, Mat::ShellWhite, Mat::Citrus][rng.below(6)];
    let floor_tone = if rng.chance(0.5) { WHITE } else { hue(rng.unit(), rng.range(0.05, 0.4), 1.0) };
    let walk = rng.range(2.0, 5.4);
    let all = (-1.0e9, 1.0e9);
    let rings = sand;
    tints.push((m.elems.len(), floor_tone));
    for (name, mat, near, away, wave) in [("promenade deck finish", prom, -0.3, -walk, all), ("deck finish line", line, -walk, -walk - 0.4, all),
        ("deck finish", lk.deck, -walk - 0.4, -1.0e9, (0.14, 1.0e9)), ("deck pattern finish", second, -walk - 0.4, -1.0e9, (-1.0e9, -0.14)), ("deck pattern line", line, -walk - 0.4, -1.0e9, (-0.14, 0.14))] {
        let mut keep = vec![hall, (LAGOON, -rings, false), (RIVER, near, false), (GARDEN, -0.3, false), (PLAY, -1.9, false), (LAND, -1.2, false)];
        if away > -1.0e8 {
            keep.push((RIVER, away, true));
        }
        if wave.0 > -1.0e8 {
            keep.push((WAVE, wave.0, true));
        }
        if wave.1 < 1.0e8 {
            keep.push((WAVE, wave.1, false));
        }
        fl.lay(m, Kind::Slab, name, mat, &keep, &zero, true);
    }
    tints.push((m.elems.len(), WHITE));
    let wet_tile = [Mat::PoolTile, Mat::Mosaic, Mat::WetDeck, Mat::PoolTile][rng.below(4)];
    let dry = [hall, (LAGOON, -rings, false), (RIVER, -0.3, false), (GARDEN, -0.3, false)];
    let mut ring = dry.to_vec();
    ring.extend([(PLAY, -1.9, true), (PLAY, -0.45, false), (LAND, 0.0, false)]);
    fl.lay(m, Kind::Slab, "wet deck finish", wet_tile, &ring, &zero, true);
    let mut ring = dry.to_vec();
    ring.extend([(PLAY, -1.9, false), (LAND, -1.2, true), (LAND, 0.0, false)]);
    fl.lay(m, Kind::Slab, "wet deck finish", wet_tile, &ring, &zero, true);
    if !lagoons.is_empty() {
        if sand > 0.0 {
            fl.lay(m, Kind::Slab, "sand", Mat::Sand, &[hall, (LAGOON, 0.0, false), (LAGOON, -sand, true)], &|p| -0.08 * smooth(limit((p[LAGOON] + sand) / 1.5, 0.0, 1.0)), true);
        }
        let low = if sand > 0.0 { -0.08 } else { 0.0 };
        let dark = rng.chance(0.3);
        fl.lay(m, Kind::Slab, "lagoon floor", if dark { Mat::WetStone } else { [Mat::WetDeck, Mat::PoolTile, Mat::Aqua, Mat::Mosaic][rng.below(4)] }, &[hall, (LAGOON, 0.0, true)], &|p| low - limit(p[LAGOON] / 13.0, 0.0, 1.35), true);
        // One lake may be blue, the next green, and a hot one milky.
        let tone = [WHITE, WHITE, hue(0.45, 0.35, 1.0), hue(0.55, 0.5, 1.0), hue(0.3, 0.4, 0.9), hue(0.9, 0.3, 1.0)][rng.below(6)];
        tints.push((m.elems.len(), tone));
        fl.lay(m, Kind::Slab, "lagoon water", Mat::Pool, &[hall, (LAGOON, 0.45, true)], &|_| low - 0.035, true);
        tints.push((m.elems.len(), WHITE));
        for l in lagoons.iter() {
            let n = max(2.0, l.r * l.r / 60.0) as usize;
            for k in 0..n {
                let t = k as f64 * 2.4;
                let u = l.r * 0.8 * root((k as f64 + 0.5) / n as f64);
                lamps.push((p3(l.at.x + u * cos(t), l.at.y + u * sin(t), 0.15), 1.4, [0.4 * tone[0], 0.85 * tone[1], tone[2]]));
            }
        }
    }
    if by_wall || (garden_river && !gardens.is_empty()) {
        fl.lay(m, Kind::Slab, "river edge finish", [Mat::Limestone, Mat::ShellWhite, Mat::Mosaic, Mat::ClayTile][rng.below(4)], &[hall, (RIVER, -0.3, true), (RIVER, 0.0, false)], &|_| 0.02, true);
        fl.lay(m, Kind::Slab, "river floor", Mat::PoolTile, &[hall, (RIVER, 0.0, true)], &|_| -1.0, true);
        fl.lay(m, Kind::Slab, "river water", Mat::Pool, &[hall, (RIVER, 0.0, true)], &|_| -0.12, true);
        fl.face(m, Kind::Wall, "river wall", Mat::PoolTile, RIVER, 0.0, &[hall], -1.0, 0.02);
    }
    if !gardens.is_empty() {
        fl.lay(m, Kind::Slab, "river bank finish", lk.deck, &[hall, (GARDEN, 0.0, false), (GARDEN, if garden_river { -1.4 } else { -0.3 }, true), (RIVER, -0.3, false)], &zero, true);
        let grow = |p: &Spot| 0.28 + hill * smooth(limit(min(p[GARDEN], -p[PATH]) / steep, 0.0, 1.0));
        fl.lay(m, Kind::Slab, "garden", [Mat::Grass, Mat::Grass, Mat::Moss][rng.below(3)], &[(GARDEN, 0.0, true), (PATH, 0.0, false)], &grow, false);
        fl.lay(m, Kind::Slab, "garden path", [Mat::Paving, Mat::Sand, Mat::Timber, Mat::ClayTile][rng.below(4)], &[(GARDEN, 0.0, true), (PATH, 0.0, true)], &zero, true);
        fl.face(m, Kind::Wall, "garden kerb", Mat::Stone, PATH, 0.0, &[(GARDEN, 0.0, true)], 0.0, 0.3);
        fl.face(m, Kind::Wall, "garden kerb", Mat::Stone, GARDEN, 0.0, &[(PATH, 0.0, false)], 0.0, 0.3);
    }
    if !plays.is_empty() {
        fl.lay(m, Kind::Slab, "overflow grate", Mat::ShellWhite, &[hall, (PLAY, -0.45, true), (PLAY, -0.15, false)], &zero, true);
        fl.lay(m, Kind::Slab, "dark edge line", Mat::Lagoon, &[hall, (PLAY, -0.15, true), (PLAY, 0.0, false)], &zero, true);
        fl.lay(m, Kind::Slab, "play pool floor", [Mat::Aqua, Mat::PoolTile, Mat::Lagoon, Mat::Mosaic, Mat::Citrus][rng.below(5)], &[(PLAY, 0.0, true)], &|p| -limit(p[PLAY] / 14.0, 0.0, 0.45), true);
        fl.lay(m, Kind::Slab, "play pool water", Mat::Pool, &[(PLAY, 0.35, true)], &|_| -0.03, true);
        for b in plays.iter() {
            lamps.push((p3(b.at.x, b.at.y, 0.2), 1.6, [0.45, 0.9, 1.0]));
        }
    }
    m.close();

    // ---- what stands on it ------------------------------------------------------
    let mut busy: Vec<(V2, f64)> = site.gates.iter().map(|g| (g.0, 4.0)).collect();
    busy.extend(site.taken.iter().copied());
    busy.extend(rails.iter().flat_map(|r| r.feet.iter().map(|f| (f.0, 0.7))));
    let kit3 = [Mat::Coral, Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Violet, Mat::Lagoon, Mat::RedPaint, Mat::Blossom];
    let turn = rng.below(8);
    let kit = [kit3[turn], kit3[(turn + 2) % 8], kit3[(turn + 5) % 8]];
    busy.extend(walks.iter().flat_map(|w| w.feet.iter().map(|f| (f.0, 0.7))));
    busy.extend(decks.iter().flat_map(|d| d.feet.iter().map(|f| (*f, 0.7))));
    for d in decks.iter() {
        let floor = (stones[rng.below(stones.len())], if rng.chance(0.6) { WHITE } else { hue(rng.unit(), rng.range(0.1, 0.45), 1.0) });
        draw_deck(m, site, d, &open, &lk, &kit, floor, &mut tints, &mut lamps, rng);
        // What stands on it: green, tables, beds, and small things to do.
        let mut set: Vec<(V2, f64)> = open.iter().filter(|o| abs(o.2 - d.z) < 0.5).map(|o| (o.0, o.1 + 1.0)).collect();
        for k in 0..260 {
            let q = d.tiles[rng.below(d.tiles.len())][0];
            let r = rng.range(0.9, 2.6);
            if d.at.v(q) < r + 0.5 || (site.inside)(q) < site.ring + r + 0.2 || set.iter().any(|b| dist2(b.0, q) < b.1 + r + 0.8) {
                continue;
            }
            set.push((q, r));
            match k % 4 {
                0 if r > 1.5 => slides::oasis(m, q, r, d.z, 2.2, rng),
                1 => {
                    let f = m.seat(0.0, 0.0, d.z, 0);
                    things::cafe_table(m, q, &kit, rng);
                    m.frame = f;
                }
                2 if r > 1.4 => {
                    slides::sun_bed(m, q.x - 0.9, q.y - 0.9, d.z, 0.0, rng);
                    slides::sun_bed(m, q.x + 0.2, q.y - 0.9, d.z, 0.0, rng);
                }
                _ => {
                    let can: Vec<&things::Thing> = THINGS.iter().filter(|t| t.zone == Zone::Deck && t.r <= r && t.high < 2.4).collect();
                    if !can.is_empty() {
                        things::put(m, can[rng.below(can.len())], p3(q.x, q.y, d.z), rng.range(0.0, TAU), &kit, rng);
                    }
                }
            }
        }
        if let Some((a, b)) = d.edge.get(d.edge.len() / 2) {
            let e = mid_(*a, *b);
            let q = p2(lerp(e.x, d.at.at.x, 0.3), lerp(e.y, d.at.at.y, 0.3));
            eyes.push(("from a terrace", p3(q.x, q.y, d.z + 1.62), p3(e.x, e.y, d.z)));
        }
    }
    for w in walks.iter() {
        draw_walk(m, w, &lk, &kit, &mut tints, &mut lamps, rng);
        // Where it comes down, the floor stays free, and low parts of it are
        // in the way of what stands there.
        for p in w.line.iter().filter(|p| p.z < 3.0) {
            busy.push((p2(p.x, p.y), 1.9));
        }
        let i = w.line.len() * 2 / 5;
        let (p, q) = (w.line[i], w.line[slides::few(i + 6, w.line.len() - 1)]);
        eyes.push(("from a raised path", p3(p.x, p.y, p.z + 1.62), p3(lerp(q.x, mean.x, 0.4), lerp(q.y, mean.y, 0.4), p.z)));
    }
    for r in rails.iter() {
        draw_rail(m, r, &kit, rng);
    }
    for w in ways_in.iter().flatten() {
        if garden_river {
            slides::bridge(m, w.1, w.2, 0.1, 2.0, &lk, rng);
        }
        busy.push((w.2, 2.2));
        busy.push((w.1, 1.8));
    }
    if by_wall {
        // Every door gets its bridge over the river, straight ahead of it.
        for (at, into) in site.gates.iter() {
            let on = |u: f64| p2(at.x + into.x * u, at.y + into.y * u);
            let (mut a, mut b) = (None, 0.0);
            let mut u = 0.0;
            while u < wall_k + river_w + 9.0 {
                if river(on(u)) > -0.3 {
                    if a.is_none() {
                        a = Some(u);
                    }
                    b = u;
                } else if a.is_some() {
                    break;
                }
                u += 0.2;
            }
            if let Some(a) = a {
                slides::bridge(m, on(a - 0.7), on(b + 0.9), 0.1, 2.6, &lk, rng);
                busy.push((on(b + 1.6), 2.4));
            }
        }
    }
    for (q, r) in isles.iter() {
        let t = angle(q.y - heart.y, q.x - heart.x) + rng.range(-0.6, 0.6);
        let on = |u: f64| p2(q.x + u * cos(t), q.y + u * sin(t));
        let mut u = *r;
        while u < 40.0 && lagoon(on(u)) > -0.6 {
            u += 0.3;
        }
        if u < 22.0 && isles.iter().all(|i| i.0.x == q.x || off(i.0, on(*r), on(u)) > i.1 + 1.4) {
            slides::bridge(m, on(r - 0.7), on(u + 0.6), 0.02, 1.8, &lk, rng);
            busy.push((on(u + 1.0), 2.2));
        }
        m.el(Kind::Slab, "island");
        let ring = |k: f64, z: f64| -> Vec<V3> { (0..28).map(|j| p3(q.x + r * k * cos(j as f64 / 28.0 * TAU), q.y + r * k * sin(j as f64 / 28.0 * TAU), z)).collect() };
        m.grid(Mat::Sand, &vec![ring(1.12, -0.7), ring(1.0, -0.02), ring(0.6, 0.12), ring(0.02, 0.16)], true, 1);
    }
    let mut had = vec![0usize; THINGS.len()];
    let more = limit(area / 2600.0, 0.8, 5.0) * if wish.thick >= 0.0 { wish.thick / 100.0 } else { 1.0 };
    let love_thing: Vec<f64> = THINGS.iter().map(|_| rng.unit()).collect();
    // Each park knows only some of the things, so that no two show the same.
    let share = rng.range(0.45, 0.85);
    let most_things = |i: usize| -> usize {
        if love_thing[i] > share && THINGS[i].zone != Zone::Splash {
            0
        } else if THINGS[i].most > 1 && THINGS[i].r < 2.45 && THINGS[i].zone != Zone::Air {
            (THINGS[i].most as f64 * more * (1.6 - love_thing[i])).ceil() as usize
        } else {
            THINGS[i].most
        }
    };
    let pick = |zone: Zone, had: &Vec<usize>, k: usize, all: usize, rng: &mut Rng| -> Option<usize> {
        let mut can: Vec<usize> = (0..THINGS.len()).filter(|i| THINGS[*i].zone == zone && had[*i] < most_things(*i)).collect();
        if can.is_empty() {
            return None;
        }
        can.sort_by(|a, b| (THINGS[*b].r - 4.0 * had[*b] as f64).partial_cmp(&(THINGS[*a].r - 4.0 * had[*a] as f64)).unwrap());
        // As the tries run on, the choice moves from the big to the small.
        let n = can.len();
        Some(can[slides::few(k * n / slides::many(all, 1) + rng.below(6), n - 1)])
    };
    let air_for = |q: V2, z: f64, r: f64, high: f64, c: &Claim, who: u16| {
        let mut h = min(r, 0.8) + 0.2;
        while h < high {
            if !c.free(p3(q.x, q.y, z + h), r + 0.25, who) {
                return false;
            }
            h += 1.2;
        }
        z + high < (site.top)(q) - 0.3
    };
    // Deck that is open: how far a point is from all that is not.
    let bare = |q: V2| -> f64 {
        let v = min(min(-garden(q) - beyond, -lagoon(q) - rings), min(inside(q) - site.ring - 0.4, min(-landing(q), min(-river(q) - 0.5, -played(q) - 0.6))));
        min(v, stand.iter().fold(1.0e3, |v, t| min(v, dist2(*t, q) - 6.6)))
    };

    // The gardens: what stands between the plants, then the plants.
    let mut plants = 0;
    if !gardens.is_empty() {
        let green = gardens.iter().map(|g| g.r * g.r * 4.5).sum::<f64>();
        let near = |rng: &mut Rng| {
            let g = &gardens[rng.below(gardens.len())];
            let l = g.lobes[rng.below(g.lobes.len())];
            let (t, r) = (rng.range(0.0, TAU), l.2 * 1.1 * root(rng.unit()));
            let k = rng.unit();
            p2(lerp(l.0.x, l.1.x, k) + r * cos(t), lerp(l.0.y, l.1.y, k) + r * sin(t))
        };
        for k in 0..900 {
            let Some(i) = pick(Zone::Green, &had, k, 900, rng) else { break };
            let th = &THINGS[i];
            let q = near(rng);
            if garden(q) < th.r + 0.5 || -path(q) < th.r + 0.3 || busy.iter().any(|b| dist2(b.0, q) < b.1 + th.r) {
                continue;
            }
            let e = th.r * 0.7;
            let (mut lo, mut hi) = (lift(q), lift(q));
            for (u, v) in [(e, 0.0), (-e, 0.0), (0.0, e), (0.0, -e)] {
                let z = lift(p2(q.x + u, q.y + v));
                lo = min(lo, z);
                hi = max(hi, z);
            }
            if hi - lo > if th.r > 2.2 { 1.6 } else { 0.8 } || !air_for(q, lo, th.r * 0.8, th.high, &claim, 91) {
                continue;
            }
            let flat = hi - lo > 0.4 && th.r > 1.2;
            let z = lerp(lo, hi, if flat { 0.75 } else { 0.4 });
            if flat {
                m.el(Kind::Slab, "terrace in the garden");
                m.drum(Mat::Stone, q.x, q.y, th.r * 0.92, lo - 0.6, z, 22);
                m.drum(Mat::Grass, q.x, q.y, th.r * 0.86, z, z + 0.02, 22);
            }
            things::put(m, th, p3(q.x, q.y, z), rng.range(0.0, TAU), &kit, rng);
            claim.block(p3(q.x - e, q.y - e, lo), p3(q.x + e, q.y + e, lo + th.high), 86);
            busy.push((q, th.r + 0.3));
            had[i] += 1;
        }
        let sort = rng.below(4);
        for _ in 0..(green * 0.75) as usize + 60 {
            let q = near(rng);
            let deep = min(garden(q), -path(q));
            if deep < 0.8 || busy.iter().any(|b| dist2(b.0, q) < b.1 + 0.2) {
                continue;
            }
            let z = lift(q);
            let kind = rng.below(10);
            let h = min((site.top)(q) - z - 1.0, rng.range(4.5, 11.0));
            if kind < 4 && deep > 1.3 && h > 3.5 && air_for(q, z, 1.2, h, &claim, 91) {
                if sort < 2 || (sort == 2 && rng.chance(0.5)) {
                    slides::palm(m, q.x, q.y, z - 0.1, h, rng);
                } else {
                    m.tree(q.x, q.y, z - 0.1, h, rng.below(2) as u8, rng);
                }
                claim.block(p3(q.x - 0.9, q.y - 0.9, z), p3(q.x + 0.9, q.y + 0.9, z + h), 80);
                busy.push((q, 0.7));
            } else if kind < 6 && deep > 2.0 {
                slides::rock(m, q.x, q.y, z - 0.4, rng.range(0.8, 2.4), rng.range(0.8, 1.6 + hill * 0.4), rng);
                busy.push((q, 0.8));
            } else if rng.chance(0.75) {
                slides::fern(m, q.x, q.y, z - 0.05, rng.range(0.7, 2.2), rng);
            } else {
                let r = rng.range(0.5, 1.0);
                m.shrub([q.x - r, q.y - r, q.x + r, q.y + r], z - 0.05, rng.range(0.6, 1.4), 0.4, if rng.chance(0.4) { Some(Mat::Blossom) } else { None }, rng);
            }
            plants += 1;
        }
    }
    for (q, r) in isles.iter() {
        for k in 0..4 + (r * 1.5) as usize {
            let (t, u) = (rng.range(0.0, TAU), r * rng.range(0.1, 0.75));
            let p = p2(q.x + u * cos(t), q.y + u * sin(t));
            let h = min((site.top)(p) - 1.0, rng.range(4.0, 8.0));
            if k % 3 == 0 {
                slides::rock(m, p.x, p.y, -0.2, rng.range(0.5, 1.2), rng.range(0.6, 1.8), rng);
            } else if air_for(p, 0.1, 0.8, h, &claim, 91) {
                slides::palm(m, p.x, p.y, 0.0, h, rng);
                plants += 1;
            }
        }
    }
    // The pools to play in: a fort or a ship, then all that sprays.
    let mut parts: Vec<String> = Vec::new();
    for (b, keep) in plays.iter().zip(keeps.iter()) {
        let mut set: Vec<(V2, f64)> = feet.iter().map(|p| (*p, 0.7)).collect();
        let mut great = false;
        for i in 0..THINGS.len() {
            let th = &THINGS[i];
            if !great && (th.name.starts_with("fort") || th.name.starts_with("smaller fort")) && had[i] < 2 && b.v(*keep) > th.r + 0.2 && (site.top)(*keep) > th.high + 0.8 && rng.chance(0.8) {
                things::put(m, th, p3(keep.x, keep.y, -0.03), rng.range(0.0, TAU), &kit, rng);
                set.push((*keep, th.r));
                had[i] += 1;
                great = true;
            }
        }
        let depth = |q: V2| limit(play_at(q) / 14.0 + 0.02, 0.0, 0.45);
        if !great && b.r > 5.0 && (site.top)(*keep) > 9.0 {
            let long = min(b.r * 1.5, 13.0);
            harbour::ship(m, *keep, rng.range(0.0, TAU), depth(*keep), long, [Mat::DarkTimber, Mat::RedPaint, Mat::Timber][rng.below(3)], kit[1], rng);
            set.push((*keep, long * 0.5 + 0.2));
            parts.push(format!("a ship {long:.0} m long"));
        }
        let put = |r: f64, set: &mut Vec<(V2, f64)>, claim: &Claim, rng: &mut Rng| -> Option<V2> {
            for _ in 0..260 {
                let l = b.lobes[rng.below(b.lobes.len())];
                let (t, u, k) = (rng.range(0.0, TAU), l.2 * root(rng.unit()), rng.unit());
                let q = p2(lerp(l.0.x, l.1.x, k) + u * cos(t), lerp(l.0.y, l.1.y, k) + u * sin(t));
                if b.v(q) > r + 0.2 && set.iter().all(|o| dist2(o.0, q) > o.1 + r + 0.3) && claim.free(p3(q.x, q.y, 2.0), r, 82) {
                    set.push((q, r + 0.4));
                    return Some(q);
                }
            }
            None
        };
        if let Some(q) = put(2.6, &mut set, &claim, rng) {
            harbour::wave(m, q, rng.range(0.0, TAU), depth(q), rng);
        }
        for i in 0..2 + rng.below(8) {
            if let Some(q) = put(0.7, &mut set, &claim, rng) {
                harbour::jet(m, q, rng.range(0.0, TAU), depth(q), kit3[(turn + i) % 8], rng);
            }
        }
        for k in 0..700 {
            let Some(i) = pick(Zone::Splash, &had, k, 700, rng) else { break };
            let th = &THINGS[i];
            if th.r > 6.0 {
                continue;
            }
            let l = b.lobes[rng.below(b.lobes.len())];
            let (t, u, w) = (rng.range(0.0, TAU), l.2 * root(rng.unit()), rng.unit());
            let q = p2(lerp(l.0.x, l.1.x, w) + u * cos(t), lerp(l.0.y, l.1.y, w) + u * sin(t));
            if b.v(q) < th.r + 0.5 || set.iter().any(|o| dist2(o.0, q) < o.1 + th.r + 0.4) || !air_for(q, 0.0, th.r, th.high, &claim, 80) {
                continue;
            }
            things::put(m, th, p3(q.x, q.y, -0.03), rng.range(0.0, TAU), &kit, rng);
            set.push((q, th.r));
            had[i] += 1;
        }
    }
    // The great rides on their squares.
    let mut great: Vec<usize> = (0..THINGS.len()).filter(|i| THINGS[*i].zone == Zone::Deck && THINGS[*i].r > 2.95 && THINGS[*i].r < 5.3).collect();
    for i in 0..great.len() {
        let j = rng.below(great.len());
        great.swap(i, j);
    }
    let mut placed = 0;
    for (k, q) in squares.iter().enumerate() {
        let i = great[k % great.len()];
        let th = &THINGS[i];
        if bare(*q) > th.r - 0.4 && (site.top)(*q) > th.high + 0.5 && busy.iter().all(|b| dist2(b.0, *q) > b.1 + th.r) && feet.iter().all(|f| dist2(*f, *q) > th.r + 0.5) {
            things::put(m, th, p3(q.x, q.y, 0.0), angle(mean.y - q.y, mean.x - q.x) + PI * 0.5, &kit, rng);
            busy.push((*q, th.r + 0.4));
            had[i] += 1;
            placed += 1;
            lamps.push((p3(q.x, q.y, th.high * 0.7), 0.9, [1.0, 0.8, 0.55]));
        }
    }
    // Watch over the water, from the shore and from the side of the pools.
    let mut unseen: Vec<V2> = spots.iter().filter(|p| wet(**p) > 0.0 || played(**p) > 0.0).copied().collect();
    let all = unseen.len();
    let mut chairs = 0;
    for _ in 0..30 {
        let mut best: Option<(usize, V2)> = None;
        for _ in 0..220 {
            if unseen.is_empty() {
                break;
            }
            let u = unseen[rng.below(unseen.len())];
            let q = p2(u.x + rng.range(-16.0, 16.0), u.y + rng.range(-16.0, 16.0));
            let shore = (lagoon(q) < -0.9 && lagoon(q) > -2.6) || (played(q) < -1.0 && played(q) > -2.4);
            if !shore || inside(q) < 2.8 || river(q) > -1.2 || landing(q) > -1.0 || garden(q) > -1.2 || busy.iter().any(|b| dist2(b.0, q) < b.1 + 0.9) || !claim.free(p3(q.x, q.y, 1.6), 0.9, 91) {
                continue;
            }
            let n = unseen.iter().filter(|u| dist2(**u, q) < 17.5).count();
            if best.map_or(true, |b| n > b.0) {
                best = Some((n, q));
            }
        }
        let Some((_, q)) = best else { break };
        let to = unseen.iter().filter(|u| dist2(**u, q) < 17.5).fold(q, |a, p| p2(a.x + (p.x - q.x) * 0.01, a.y + (p.y - q.y) * 0.01));
        let f = m.seat(0.0, 0.0, 0.0, 0);
        slides::guard_chair(m, q, angle(to.y - q.y, to.x - q.x) - PI / 2.0, &lk, rng);
        m.frame = f;
        busy.push((q, 1.6));
        unseen.retain(|u| dist2(*u, q) >= 17.5);
        chairs += 1;
    }
    // Water that nobody sees yet is taken place by place, and every spot
    // round it is looked at: any dry floor first, then an island of its own
    // in the lagoon, as wide water has.
    let mut blind: Vec<V2> = Vec::new();
    while let Some(u) = unseen.first().copied() {
        let mut best: Option<(f64, V2, bool)> = None;
        let near: Vec<V2> = unseen.iter().filter(|o| dist2(**o, u) < 34.5).copied().collect();
        for i in -17..18 {
            for j in -17..18 {
                let q = p2(u.x + i as f64, u.y + j as f64);
                if dist2(q, u) > 17.0 || inside(q) < 1.8 || played(q) > -0.8 || river(q) > -0.8 || landing(q) > -0.8 || garden(q) > -0.8 {
                    continue;
                }
                let afloat = wet(q) > 1.7;
                if !afloat && wet(q) > -0.8 || busy.iter().any(|b| dist2(b.0, q) < b.1 + 0.8) || !claim.free(p3(q.x, q.y, 1.6), 0.8, 91) {
                    continue;
                }
                let n = near.iter().filter(|u| dist2(**u, q) < 17.5).count() as f64 - if afloat { 1.0e4 } else { 0.0 };
                if best.map_or(true, |b| n > b.0) {
                    best = Some((n, q, afloat));
                }
            }
        }
        let Some((_, q, afloat)) = best else {
            blind.push(unseen.remove(0));
            continue;
        };
        if afloat {
            m.el(Kind::Slab, "lifeguard island");
            m.drum(lk.deck, q.x, q.y, 1.25, -1.6, 0.0, 24);
        }
        let f = m.seat(0.0, 0.0, 0.0, 0);
        slides::guard_chair(m, q, angle(u.y - q.y, u.x - q.x) - PI / 2.0, &lk, rng);
        m.frame = f;
        busy.push((q, 1.6));
        unseen.retain(|u| dist2(*u, q) >= 17.5);
        chairs += 1;
    }
    let unseen = blind;
    // On the sand and afloat.
    if !lagoons.is_empty() {
        let near = |out: f64, rng: &mut Rng| {
            let l = &lagoons[rng.below(lagoons.len())];
            let o = l.lobes[rng.below(l.lobes.len())];
            let (t, r, k) = (rng.range(0.0, TAU), (o.2 + out) * root(rng.unit()), rng.unit());
            p2(lerp(o.0.x, o.1.x, k) + r * cos(t), lerp(o.0.y, o.1.y, k) + r * sin(t))
        };
        for k in 0..if sand > 0.0 { 900 } else { 0 } {
            let Some(i) = pick(Zone::Beach, &had, k, 900, rng) else { break };
            let th = &THINGS[i];
            let q = near(sand, rng);
            let l = lagoon(q);
            if l > -th.r - 0.2 || l < -sand + th.r || inside(q) < 1.0 + th.r || busy.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 0.4) || !air_for(q, 0.0, th.r, th.high, &claim, 91) {
                continue;
            }
            things::put(m, th, p3(q.x, q.y, -0.08), rng.range(0.0, TAU), &kit, rng);
            busy.push((q, th.r + 0.6));
            had[i] += 1;
        }
        let mut afloat: Vec<(V2, f64)> = busy.clone();
        for l in lagoons.iter().filter(|l| l.r > 9.0) {
            for _ in 0..40 {
                let (t, u) = (rng.range(0.0, TAU), rng.unit() * l.r * 0.5);
                let q = p2(l.at.x + u * cos(t), l.at.y + u * sin(t));
                if wet(q) > 6.0 && (site.top)(q) > 13.0 && air_for(q, 0.0, 3.0, 10.0, &claim, 91) && rng.chance(0.7) {
                    harbour::ship(m, q, rng.range(0.0, TAU), limit(wet(q) / 13.0, 0.0, 1.35) + 0.05, rng.range(10.0, 14.0), [Mat::RedPaint, Mat::DarkTimber, Mat::Timber][rng.below(3)], kit[0], rng);
                    afloat.push((q, 7.0));
                    parts.push("a ship in the lagoon".to_string());
                    break;
                }
            }
        }
        for k in 0..900 {
            let Some(i) = pick(Zone::Float, &had, k, 900, rng) else { break };
            let th = &THINGS[i];
            let q = near(0.0, rng);
            if wet(q) < th.r + 1.0 || afloat.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 1.0) || !air_for(q, 0.0, th.r, th.high, &claim, 91) || feet.iter().any(|f| dist2(*f, q) < th.r + 0.6) {
                continue;
            }
            things::put(m, th, p3(q.x, q.y, -0.13), rng.range(0.0, TAU), &kit, rng);
            afloat.push((q, th.r));
            had[i] += 1;
        }
    }
    // What hangs from the ceiling.
    let mut hung: Vec<(V3, f64)> = Vec::new();
    for k in 0..700 {
        let Some(i) = pick(Zone::Air, &had, k, 700, rng) else { break };
        let th = &THINGS[i];
        let q = any(rng);
        let roof = (site.top)(q);
        if inside(q) < site.ring + th.r + 1.5 || roof < th.high + 9.0 {
            continue;
        }
        let z = rng.range(6.0, roof - th.high - 2.0);
        let c = p3(q.x, q.y, z + th.high * 0.5);
        if hung.iter().any(|h| len(sub(h.0, c)) < h.1 + th.r + 5.0) || !air_for(q, z - 1.0, th.r, th.high + 1.0, &claim, 80) {
            continue;
        }
        let mut line = z + th.high;
        let mut clear = true;
        while line < roof - 1.8 && clear {
            clear = claim.free(p3(q.x, q.y, line), 0.5, 80);
            line += 1.0;
        }
        if !clear {
            continue;
        }
        things::put(m, th, p3(q.x, q.y, z), rng.range(0.0, TAU), &kit, rng);
        for (u, v) in [(0.5, 0.0), (-0.25, 0.43), (-0.25, -0.43)] {
            m.limb(Mat::Chrome, p3(q.x + u * th.r, q.y + v * th.r, z + th.high * 0.6), p3(q.x, q.y, z + th.high + 1.0), 0.012, 0.012, 4);
        }
        m.limb(Mat::Chrome, p3(q.x, q.y, z + th.high + 1.0), p3(q.x, q.y, roof), 0.014, 0.014, 4);
        claim.block(p3(q.x - th.r, q.y - th.r, z), p3(q.x + th.r, q.y + th.r, z + th.high), 87);
        hung.push((c, th.r));
        had[i] += 1;
    }
    let (hanging, strings) = dress(m, site, &claim, &open, &mut tints, &mut lamps, rng);
    // Beds along the shore, and round the masts where these stand close.
    let mut beds = 0;
    for l in lagoons.iter().filter(|_| sand > 2.9) {
        let back = sand - 2.4;
        let mut t = 0.0;
        while t < TAU {
            let on = |u: f64| p2(l.at.x + u * cos(t), l.at.y + u * sin(t));
            let mut u = l.r * 0.4;
            while u < 70.0 && lagoon(on(u)) > -back {
                u += 0.2;
            }
            let q = on(u);
            if inside(q) > 3.4 && (t * u / 12.0).fract() < 0.8 && busy.iter().all(|b| dist2(b.0, q) > b.1 + 1.0) && landing(q) < -2.6 && claim.apart(p3(q.x, q.y, 1.0), 1.0, 91) {
                slides::sun_bed(m, q.x, q.y, -0.08, t - PI / 2.0, rng);
                beds += 1;
                if beds % 5 == 0 {
                    slides::shade(m, on(u + 0.9).x, on(u + 0.9).y, -0.08, rng);
                }
            }
            t += 1.25 / max(u, 2.0);
        }
    }
    let kerb = rng.below(4);
    let mut lone: Vec<V2> = feet.iter().filter(|p| played(**p) < -1.0 && lagoon(**p) < -rings && garden(**p) < -beyond && landing(**p) < -0.5).copied().collect();
    for _ in 0..30 + (area / 60.0) as usize {
        if lone.is_empty() {
            break;
        }
        let mut best = (0.0, 0.0, p2(0.0, 0.0));
        for _ in 0..160 {
            let f = lone[rng.below(lone.len())];
            let r = rng.range(1.4, 4.8);
            let q = p2(f.x + rng.range(-0.6, 0.6) * r, f.y + rng.range(-0.6, 0.6) * r);
            if bare(q) - 1.6 < r || busy.iter().any(|b| dist2(b.0, q) < b.1 + r + 1.4) {
                continue;
            }
            let mut n = 0.0;
            for p in feet.iter() {
                let d = dist2(*p, q);
                if d < r * 0.84 - 0.75 {
                    n += 1.0;
                } else if d < r + 0.7 {
                    n = -1.0e6;
                }
            }
            let worth = n - 0.045 * r * r;
            if n > 0.5 && worth > best.0 && claim.free(p3(q.x, q.y, 1.1), 0.5, 60) {
                best = (worth, r, q);
            }
        }
        let (_, r, q) = best;
        if r <= 0.0 {
            continue;
        }
        let near: Vec<V2> = feet.iter().filter(|p| dist2(**p, q) < r).copied().collect();
        let air = |p: V2, wide: f64, high: f64| {
            let mut z = 0.9;
            while z < high {
                if !claim.free(p3(p.x, p.y, z), min(wide, 0.5 + z * 0.3), 80) {
                    return false;
                }
                z += 0.8;
            }
            claim.free(p3(p.x, p.y, high), wide, 80) && high < (site.top)(p) - 0.5
        };
        things::bed(m, q, r, kerb, &near, &kit, &air, rng);
        busy.push((q, r));
        lone.retain(|p| dist2(*p, q) > r);
    }
    m.el(Kind::Ornament, "soft sleeve on a mast");
    for p in masts.list.iter() {
        if lone.iter().any(|f| dist2(*f, p.at) < 0.01) || played(p.at) > 0.0 {
            let (w, z0) = (p.dia * 0.5 + 0.05, max(p.foot, 0.0));
            for k in 0..5 {
                let z = z0 + 0.06 + 0.42 * k as f64;
                m.drum(if k % 2 == 0 { kit[0] } else { Mat::ShellWhite }, p.at.x, p.at.y, w, z, z + 0.42, 16);
            }
        }
    }
    // The open deck: green, tables, beds in rings, huts, and between them all
    // that a day at the water needs, with room left to walk past each.
    let mut set = busy.clone();
    set.extend(feet.iter().map(|f| (*f, 0.4)));
    let (mut huts, mut green, mut rest) = (0, 0, 0);
    let taste = [rng.unit(), rng.unit(), rng.unit()];
    for k in 0..3600 {
        let q = any(rng);
        let r = rng.range(1.7, 4.4);
        if bare(q) - 1.2 < r || set.iter().any(|b| dist2(b.0, q) < b.1 + r + 1.5) || !air_for(q, 0.0, r + 0.3, 4.4, &claim, 85) {
            continue;
        }
        let mut air = 4.5;
        while air < 11.0 && claim.free(p3(q.x, q.y, air + 1.0), r + 0.5, 85) && (site.top)(q) > air + 2.0 {
            air += 1.0;
        }
        set.push((q, r));
        let roll = rng.unit();
        if huts < 6 && k % 4 == 0 && air > 6.5 && r > 2.6 {
            slides::hut(m, q, 2.5, 0.0, rng);
            huts += 1;
        } else if roll < 0.2 + taste[0] * 0.4 && r > 2.6 {
            slides::shade(m, q.x, q.y, 0.0, rng);
            let n = min(((r - 0.2) * 2.3).floor(), (PI / angle(0.50, r - 2.14)).floor()) as usize;
            for i in 0..n {
                let t = (i as f64 + 0.5) / n as f64 * TAU + turnw;
                let (o, e) = (p2(cos(t), sin(t)), p2(-sin(t), cos(t)));
                let at = p2(q.x + o.x * (r - 0.1) - e.x * 0.36, q.y + o.y * (r - 0.1) - e.y * 0.36);
                slides::sun_bed(m, at.x, at.y, 0.0, t + PI * 0.5, rng);
            }
            rest += 1;
        } else if roll < 0.55 + taste[1] * 0.3 && air > 5.0 {
            slides::oasis(m, q, r, 0.0, min(air - 1.6, 8.5), rng);
            green += 1;
        } else {
            let d = r - 1.1;
            let n = if d < 1.25 { 1 } else { (PI / angle(1.25, root(max(d * d - 1.5625, 0.01)))).floor() as usize };
            for i in 0..n {
                let t = i as f64 / n as f64 * TAU + turnw;
                let d = if n == 1 { 0.0 } else { d };
                things::cafe_table(m, p2(q.x + d * cos(t), q.y + d * sin(t)), &kit, rng);
            }
        }
    }
    for k in 0..6000 {
        let Some(i) = pick(Zone::Deck, &had, k, 6000, rng) else { break };
        let th = &THINGS[i];
        let q = any(rng);
        if th.r > 2.95 || bare(q) - 0.8 < th.r || set.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 1.4) || !air_for(q, 0.0, th.r + 0.2, max(th.high, 2.4), &claim, 85) {
            continue;
        }
        things::put(m, th, p3(q.x, q.y, 0.0), rng.range(0.0, TAU), &kit, rng);
        set.push((q, th.r));
        had[i] += 1;
    }
    // Dots in the colour of each slide lead back to where it starts.
    for (i, (r, e)) in rides.iter().zip(exits.iter()).enumerate() {
        let a = p2(r.at[0].x, r.at[0].y);
        let home = stand.iter().fold(a, |b, t| if dist2(*t, a) < 8.0 { *t } else { b });
        let d = dist2(home, e.step_out);
        let (ux, uy) = ((home.x - e.step_out.x) / max(d, 1e-6), (home.y - e.step_out.y) / max(d, 1e-6));
        let bow = rng.range(-0.16, 0.16) * d;
        tints.push((m.elems.len(), tones[i % tones.len()]));
        m.el(Kind::Ornament, "painted way back to the stair");
        for k in 1..(d / 0.8) as usize {
            let t = k as f64 * 0.8 / d;
            let w = bow * sin(PI * t);
            let q = p2(e.step_out.x + ux * d * t - uy * w, e.step_out.y + uy * d * t + ux * w);
            if d - d * t > 5.5 && bare(q) > 0.3 && !set.iter().any(|b| dist2(b.0, q) < b.1 + 0.2) {
                m.drum(Mat::ShellWhite, q.x, q.y, 0.17, -0.01, 0.014, 10);
            }
        }
    }
    tints.push((m.elems.len(), WHITE));
    let mut pictures = 0;
    for _ in 0..900 {
        if pictures >= 6 + (area / 300.0) as usize {
            break;
        }
        let r = rng.range(1.4, 3.4);
        let q = any(rng);
        if bare(q) < r + 0.4 || set.iter().any(|b| dist2(b.0, q) < b.1 + r + 0.3) {
            continue;
        }
        set.push((q, r));
        m.el(Kind::Ornament, "mosaic in the deck");
        let (one, two, three) = (kit3[rng.below(8)], kit3[rng.below(8)], [Mat::ShellWhite, Mat::Aqua, Mat::Citrus][rng.below(3)]);
        m.drum(one, q.x, q.y, r, -0.01, 0.010, 40);
        m.drum(Mat::ShellWhite, q.x, q.y, r * 0.92, -0.01, 0.014, 40);
        let arms = [5, 6, 8, 12, 16][rng.below(5)];
        let (deep, twist, turn0) = (rng.range(0.28, 0.62), rng.range(-0.5, 0.5), rng.range(0.0, TAU));
        let at = |t: f64, d: f64, z: f64| p3(q.x + d * cos(t), q.y + d * sin(t), z);
        for (k, mat, z, shift) in [(0.86, two, 0.018, 0.0), (0.56, three, 0.022, 0.5), (0.30, one, 0.026, 0.0)] {
            for j in 0..arms {
                let t = turn0 + (j as f64 + shift) / arms as f64 * TAU;
                let h = PI / arms as f64;
                let tip = at(t + twist * h, r * k, z);
                m.tri(mat, at(0.0, 0.0, z), at(t - h, r * k * deep, z), tip);
                m.tri(mat, at(0.0, 0.0, z), tip, at(t + h, r * k * deep, z));
            }
        }
        pictures += 1;
    }
    m.close();

    // ---- the numbers, and where to look from ------------------------------------
    let (mut fast, mut hard) = (0.0, 0.0);
    for r in rides.iter() {
        fast = max(fast, r.heavy.top);
        hard = max(hard, r.heavy.peak);
    }
    let mut checks = vec![("slide.held", unheld as f64, 0.0, true), ("pool.watch", if unseen.is_empty() { 17.5 } else { 30.0 }, 18.0, true)];
    if !rides.is_empty() {
        checks.extend([("slide.speed", fast, 18.0, true), ("slide.force", hard, 2.6, true), ("slide.clear", flume::clearances(&rides, &masts), 0.60, false)]);
    }
    if let Some(l) = plays.first().or(lagoons.first()) {
        checks.push(("pool.slope", 1.0 / 13.0, 0.0833, true));
        // From open deck beside it, with nothing in the way.
        let mut best: Option<(f64, V2)> = None;
        for _ in 0..500 {
            let t = rng.range(0.0, TAU);
            let u = l.r + rng.range(1.5, 9.0);
            let q = p2(l.at.x + u * cos(t), l.at.y + u * sin(t));
            let clear = set.iter().fold(bare(q), |v, b| min(v, dist2(b.0, q) - b.1));
            if clear < 0.6 {
                continue;
            }
            // With open air before the eyes, and not a mast or a wall.
            let mut open = 0.0;
            while open < 24.0 && claim.free(p3(q.x - open * cos(t), q.y - open * sin(t), 1.9 + open * 0.1), 0.5, 85) {
                open += 1.0;
            }
            let worth = min(clear, 2.5) + 0.35 * open;
            if best.map_or(true, |b| worth > b.0) {
                best = Some((worth, q));
            }
        }
        if let Some((_, q)) = best {
            eyes.push(("by the water", p3(q.x, q.y, 1.62), p3(l.at.x, l.at.y, 2.4)));
        }
    }
    if peak.0 > 0.0 {
        let to = if dist2(mean, peak.1) > 6.0 { mean } else { p2(peak.1.x + 10.0, peak.1.y) };
        let t = angle(to.y - peak.1.y, to.x - peak.1.x);
        eyes.push(("from the highest tower", p3(peak.1.x + (peak.2 / 2.0 + 0.3) * cos(t), peak.1.y + (peak.2 / 2.0 + 0.3) * sin(t), peak.0 + 1.9), p3(to.x, to.y, 2.0)));
    }
    // From the open floor where most of the hall can be seen.
    let mut best = (0.0, mean, mean);
    for _ in 0..400 {
        let q = any(rng);
        if bare(q) < 0.8 || set.iter().any(|b| dist2(b.0, q) < b.1 + 0.7) {
            continue;
        }
        let t = angle(mean.y - q.y, mean.x - q.x);
        let mut u = 1.0;
        while u < 70.0 && inside(p2(q.x + u * cos(t), q.y + u * sin(t))) > 0.5 && claim.free(p3(q.x + u * cos(t), q.y + u * sin(t), 2.0 + u * 0.12), 0.5, 85) {
            u += 1.0;
        }
        if u > best.0 {
            best = (u, q, p2(q.x + 20.0 * cos(t), q.y + 20.0 * sin(t)));
        }
    }
    // A hall without a tower is seen from its highest gallery, and one
    // without a path or a lagoon from other places that show the same.
    let has = |eyes: &Vec<(&'static str, V3, V3)>, n: &str| eyes.iter().any(|e| e.0 == n);
    if !has(&eyes, "from the highest tower") && !brinks.is_empty() {
        let g = site.galleries.iter().fold(0.0, |v: f64, g| max(v, *g));
        let far = brinks.iter().fold((0.0, brinks[0]), |b: (f64, (V2, V2)), q| if dist2(q.0, mean) > b.0 { (dist2(q.0, mean), *q) } else { b }).1;
        eyes.push(("from the highest tower", p3(far.0.x - far.1.x * 0.3, far.0.y - far.1.y * 0.3, g + 1.75), p3(mean.x, mean.y, 2.0)));
    }
    if !has(&eyes, "from a raised path") && !brinks.is_empty() && !site.galleries.is_empty() {
        let g = site.galleries[site.galleries.len() / 2];
        let q = brinks[rng.below(brinks.len())];
        eyes.push(("from a raised path", p3(q.0.x - q.1.x * 0.3, q.0.y - q.1.y * 0.3, g + 1.75), p3(mean.x, mean.y, 2.0)));
    }
    if !has(&eyes, "by the water") {
        eyes.push(("by the water", p3(best.2.x * 0.5 + best.1.x * 0.5, best.2.y * 0.5 + best.1.y * 0.5, 1.62), p3(best.1.x, best.1.y, 5.0)));
    }
    eyes.push(("from the floor", p3(best.1.x, best.1.y, 1.62), p3(best.2.x, best.2.y, 5.0)));
    let metres = rides.iter().fold(0.0, |v, r| v + r.long());
    if hanging + strings > 0 {
        parts.push(format!("{hanging} m of hanging gardens and {strings} strings of lights"));
    }
    if !decks.is_empty() {
        parts.push(format!("{} terraces at {} heights", decks.len(), {
            let mut z: Vec<i64> = decks.iter().map(|d| d.z as i64).collect();
            z.sort();
            z.dedup();
            z.len()
        }));
    }
    if !walks.is_empty() {
        parts.push(format!("{} raised paths, {} m long together", walks.len(), walks.iter().map(|w| w.line.len()).sum::<usize>()));
    }
    for r in rails.iter() {
        parts.push(if r.coaster { format!("a coaster {} m round, up to {:.0} km/h", r.line.len(), r.fast * 3.6) } else { format!("a train on a beam {} m round", r.line.len()) });
    }
    search.insert(0, format!("slides were looked for {searched} times from {} places over {} landing banks and given up for want of air {}, a way out {}, a line {}, a landing {}, distance {}, hold {}; paths for want of an edge {}, length {}, fall {}, bend {}, air {}, feet {}", from.len(), banks.len(), why[5], why[0], why[1], why[2], why[3], why[4], why_walk[0], why_walk[1], why_walk[2], why_walk[3], why_walk[4], why_walk[6]));
    let search = search.join("; ");
    let said = format!(
        "led by {said_first}: {} lagoons with {} islands, {} gardens up to {:.0} m high{}, {} pools to play in, {} towers, {} great rides, {} plants, {} huts, {} green beds, {} rings of sun beds, {} lifeguards who see {:.0} percent of the water{}{}",
        lagoons.len(), isles.len(), gardens.len(), if gardens.is_empty() { 0.0 } else { hill }, if by_wall { ", a river round the hall" } else if garden_river && !gardens.is_empty() { ", a river round the garden" } else { "" },
        plays.len(), stand.len(), placed, plants, huts, green, rest, chairs, 100.0 * (1.0 - unseen.len() as f64 / max(all as f64, 1.0)), if parts.is_empty() { "" } else { ", " }, parts.join(", "));
    Made {
        tints, lamps, open, eyes, slides: rides.len(), kinds: count.iter().filter(|c| **c > 0).count(), metres, long: rides.iter().fold(0.0, |v, r| max(v, r.long())),
        high: rides.iter().fold(0.0, |v, r| max(v, r.at[0].z)), things: had.iter().sum(), sorts: had.iter().filter(|h| **h > 0).count(), towers: stand.len(), water, joined,
        rides: placed + rails.len(), said, search, checks, model: own,
    }
}

fn mid_(a: V2, b: V2) -> V2 {
    p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
}

/// Copies it into a building, turned and set where its hall stands. Returns
/// how many parts there were before it, so that its colours can be found.
pub fn set_down(m: &mut Model, made: &Made, at: V3, c: f64, s: f64) -> Vec<(usize, C3)> {
    let from = &made.model;
    let mut out = Vec::new();
    let mut k = 0;
    for (i, e) in from.elems.iter().enumerate() {
        while k + 1 < made.tints.len() && made.tints[k + 1].0 <= i {
            k += 1;
        }
        if e.ranges.iter().all(|r| r.count == 0) {
            continue;
        }
        m.el(e.kind, &e.name);
        out.push((m.elems.len() - 1, made.tints[k].1));
        for r in e.ranges.iter() {
            let b = &from.bufs[r.mat];
            let o = &mut m.bufs[r.mat];
            for i in r.start..r.start + r.count {
                let (x, y) = (b.pos[i * 3] as f64, b.pos[i * 3 + 1] as f64);
                let (nx, ny) = (b.nrm[i * 4] as f64, b.nrm[i * 4 + 1] as f64);
                o.pos.extend([(at.x + x * c - y * s) as f32, (at.y + x * s + y * c) as f32, at.z as f32 + b.pos[i * 3 + 2]]);
                o.nrm.extend([limit(nx * c - ny * s, -127.0, 127.0) as i8, limit(nx * s + ny * c, -127.0, 127.0) as i8, b.nrm[i * 4 + 2], b.nrm[i * 4 + 3]]);
            }
        }
    }
    m.close();
    // What was measured while it was built counts for the building too.
    for q in from.checks.iter() {
        match m.checks.iter_mut().find(|o| o.rule == q.rule) {
            Some(o) => {
                o.tested += q.tested;
                if q.failed > o.failed {
                    o.worst = q.worst;
                }
                o.failed += q.failed;
            }
            None => m.checks.push(Check { rule: q.rule, tested: q.tested, failed: q.failed, worst: q.worst }),
        }
    }
    out
}
