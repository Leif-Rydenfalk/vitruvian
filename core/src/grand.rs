//! The great rooms of a castle: hall, throne room and chapel.
//!
//! The rules come from Leif's reference pictures: a room has one long axis
//! and something worth looking at where it ends; tall piers keep a steady
//! beat down both sides; the vault begins above the half height, so the eye
//! is drawn up; the light is high and coloured while the lamps are low and
//! warm; the floor is polished and laid in a pattern that points down the
//! axis; and a few steps lift the far end. Four looks share those rules, and
//! which one a castle gets follows from the stone it is built of.
//!
//! The room is drawn in its own axes: x runs from the way in to the far end,
//! y across, z up from the floor. All of it is design habit ("Ours"), not a
//! structural calculation; the vault is thought of as timber and plaster,
//! as at York, and not as a load of stone on these walls.

use crate::court::chandelier;
use crate::decor;
use crate::furnish::{chair, dining, feel, Look};
use crate::gothic::{self, lancet, lancet_rise, Kit};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    /// White marble and gold under round arches.
    White,
    /// Near-black stone, coloured glass and red cloth.
    Night,
    /// Heavy stepped piers with bands of metal, as cut from a mountain.
    Mountain,
    /// Pale limestone and gold under tall pointed arches.
    Golden,
}

/// What a mood is built of.
#[derive(Clone, Copy)]
pub struct Skin {
    pub mood: Mood,
    wall: Mat,
    trim: Mat,
    web: Mat,
    metal: Mat,
    floor: Mat,
    inlay: Mat,
    cloth: Mat,
    round: bool,
}

impl Skin {
    pub fn round(&self) -> bool {
        self.round
    }
}

pub fn skin(mood: Mood) -> Skin {
    match mood {
        Mood::White => Skin { mood, wall: Mat::Whitewash, trim: Mat::Marble, web: Mat::Whitewash, metal: Mat::Gold, floor: Mat::Marble, inlay: Mat::Brick, cloth: Mat::RedPaint, round: true },
        Mood::Night => Skin { mood, wall: Mat::Granite, trim: Mat::WetStone, web: Mat::WetStone, metal: Mat::DarkMetal, floor: Mat::WetStone, inlay: Mat::Granite, cloth: Mat::RedPaint, round: false },
        Mood::Mountain => Skin { mood, wall: Mat::Stone, trim: Mat::Granite, web: Mat::Stone, metal: Mat::Gold, floor: Mat::Granite, inlay: Mat::Bronze, cloth: Mat::SignBlue, round: false },
        Mood::Golden => Skin { mood, wall: Mat::Limestone, trim: Mat::Limestone, web: Mat::Plaster, metal: Mat::Gold, floor: Mat::Limestone, inlay: Mat::Granite, cloth: Mat::RedPaint, round: false },
    }
}

/// Bays along a room, so that the walls, the windows and the piers agree.
pub fn bays(l: f64) -> usize {
    limit((l / 4.2 + 0.5).floor(), 2.0, 9.0) as usize
}

/// The window in the middle of a bay: width, sill and head above the floor.
pub fn light(bay: f64, h: f64) -> (f64, f64, f64) {
    (limit(bay * 0.44, 0.9, 2.2), h * 0.26, h * 0.8)
}

/// The window in a short wall: width, sill and head.
pub fn gable(w: f64, h: f64) -> (f64, f64, f64) {
    let nave = if w > 7.4 { w * 0.66 } else { w - 0.64 };
    (min(nave * 0.56, 3.6), h * 0.34, h * 0.88)
}

/// Every window of one outer wall: middle, width, sill and head. The builder
/// of the wall and the dresser of the room both ask here, so that the hole in
/// the wall and the tracery in front of it are one window.
pub fn windows(l: f64, other: f64, h: f64) -> Vec<(f64, f64, f64, f64)> {
    if l < other {
        let (w, sill, head) = gable(l, h);
        return vec![(l / 2.0, w, sill, head)];
    }
    let n = bays(l);
    let b = l / n as f64;
    let (w, sill, head) = light(b, h);
    (0..n).map(|i| ((i as f64 + 0.5) * b, w, sill, head)).collect()
}

/// Height of an arch of half span one and rise one, at `t` in [-1, 1].
fn arch(round: bool, t: f64) -> f64 {
    let t = limit(t, -1.0, 1.0);
    if round { root(1.0 - t * t) } else { lancet(2.0, 2.3, t) / lancet_rise(2.0, 2.3) }
}

/// A room ready to be dressed.
pub struct Great<'a> {
    pub name: &'a str,
    /// The clear floor between the faces of the walls.
    pub r: [f64; 4],
    pub z: f64,
    pub h: f64,
    /// Doors: middle and width, on the edge of the floor.
    pub doors: Vec<(V2, f64)>,
    /// Which sides look at open air: south, east, north, west.
    pub air: [bool; 4],
    pub skin: Skin,
}

struct Axes {
    l: f64,
    w: f64,
    h: f64,
    bays: usize,
    /// The line of the piers, off each side wall.
    aisle: f64,
    spring: f64,
    doors: Vec<(usize, f64, f64)>,
    air: [bool; 4],
}

impl Axes {
    fn side(&self, q: usize) -> Line {
        let c = [p2(0.0, 0.0), p2(self.l, 0.0), p2(self.l, self.w), p2(0.0, self.w)];
        along(c[q], c[(q + 1) % 4])
    }
    fn blocked(&self, q: usize, u: f64, half: f64) -> bool {
        self.doors.iter().any(|d| d.0 == q && d.1 - d.2 / 2.0 < u + half && d.1 + d.2 / 2.0 > u - half)
    }
    fn bay(&self) -> f64 {
        self.l / self.bays as f64
    }
}

/// Draws the whole room. Returns false, having drawn nothing, where the room
/// is too small for the rules to mean anything.
pub fn dress(m: &mut Model, g: &Great, rng: &mut Rng) -> bool {
    let (rw, rd) = (g.r[2] - g.r[0], g.r[3] - g.r[1]);
    if min(rw, rd) < 4.6 || max(rw, rd) < 5.6 || g.h < 5.0 {
        return false;
    }
    // The way in is at the end nearest the doors.
    let along_x = rw >= rd;
    let mut lean = 0.0;
    for (p, _) in g.doors.iter() {
        lean += if along_x { p.x - (g.r[0] + g.r[2]) / 2.0 } else { p.y - (g.r[1] + g.r[3]) / 2.0 };
    }
    let (q, o) = match (along_x, lean <= 0.0) {
        (true, true) => (0u8, p2(g.r[0], g.r[1])),
        (true, false) => (2, p2(g.r[2], g.r[3])),
        (false, true) => (1, p2(g.r[2], g.r[1])),
        (false, false) => (3, p2(g.r[0], g.r[3])),
    };
    let (l, w) = if along_x { (rw, rd) } else { (rd, rw) };
    let to = |p: V2| -> V2 {
        let (x, y) = (p.x - o.x, p.y - o.y);
        match q {
            0 => p2(x, y),
            1 => p2(y, -x),
            2 => p2(-x, -y),
            _ => p2(-y, x),
        }
    };
    let mut doors = Vec::new();
    for (p, dw) in g.doors.iter() {
        let p = to(*p);
        let far = [p.y, l - p.x, w - p.y, p.x];
        let mut s = 0;
        for j in 1..4 {
            if far[j] < far[s] {
                s = j;
            }
        }
        doors.push((s, [p.x, p.y, l - p.x, w - p.y][s], *dw + 0.1));
    }
    let k = q as usize;
    let a = Axes {
        l, w, h: g.h, bays: bays(l),
        aisle: if w > 7.4 { w * 0.17 } else { 0.32 },
        spring: g.h * 0.54,
        doors,
        air: [g.air[k % 4], g.air[(k + 1) % 4], g.air[(k + 2) % 4], g.air[(k + 3) % 4]],
    };
    let was = (m.frame, m.tint);
    m.seat(o.x, o.y, g.z, q);
    m.tint = 0;
    let s = g.skin;
    m.check("castle.great.height", g.h / w, 0.6, false);
    floor(m, &a, &s);
    let warm = g.name == "great hall";
    let fire = if warm { hearth_bay(&a) } else { None };
    walls(m, &a, &s, fire);
    vaults(m, &a, &s);
    piers(m, &a, &s);
    let deep = dais(m, &a, &s);
    let far = a.l - deep;
    end(m, &a, &s);
    match g.name {
        "throne room" => throne(m, &a, &s, deep, rng),
        "chapel" => altar(m, &a, &s, deep, far),
        _ => tables(m, &a, &s, deep, far, rng),
    }
    if let Some((side, bay)) = fire {
        let line = a.side(side);
        let u = (bay as f64 + 0.5) * a.bay();
        let u = if side == 0 { u } else { a.l - u };
        great_fire(m, &a, &s, &line, u, rng);
    }
    lamps(m, &a, &s, far);
    m.frame = was.0;
    m.tint = was.1;
    true
}

/// The bay for the hearth: near the middle, on a side wall without a door.
fn hearth_bay(a: &Axes) -> Option<(usize, usize)> {
    let half = a.bay() / 2.0;
    let mut best = None;
    let mut score = 1.0e9;
    for side in [0usize, 2] {
        for i in 0..a.bays {
            let x = (i as f64 + 0.5) * a.bay();
            let u = if side == 0 { x } else { a.l - x };
            if a.blocked(side, u, min(half, 1.7)) {
                continue;
            }
            // A blind wall is the better place, for the windows stay whole.
            let off = max(x - a.l * 0.5, a.l * 0.5 - x) + if a.air[side] { 6.0 } else { 0.0 };
            if off < score {
                score = off;
                best = Some((side, i));
            }
        }
    }
    best
}

/// A flat ring, thin enough to walk over.
fn ring(m: &mut Model, mat: Mat, x: f64, y: f64, r0: f64, r1: f64, z: f64) {
    m.tube(mat, x, y, r0, r1, z, z + 0.004, 40, 0.0, TAU);
}

fn floor(m: &mut Model, a: &Axes, s: &Skin) {
    m.el(Kind::Slab, "patterned floor");
    let z = 0.012;
    m.cube(s.floor, 0.0, 0.0, 0.0, a.l, a.w, z);
    let (y0, y1) = (a.aisle + 0.5, a.w - a.aisle - 0.5);
    let cy = a.w / 2.0;
    // Two borders frame the nave, with a line of metal between them.
    for (d, t, mat) in [(0.0, 0.22, s.inlay), (0.3, 0.05, s.metal), (0.42, 0.1, s.inlay)] {
        for (p, k) in [(y0, 1.0), (y1, -1.0)] {
            let (u, v) = (p + k * d, p + k * (d + t));
            m.cube(mat, 0.0, min(u, v), z, a.l, max(u, v), z + 0.004);
        }
    }
    // One great figure in the middle of every bay: rings with a star in them.
    let r = min((y1 - y0) / 2.0 - 0.62, a.bay() * 0.44);
    if r > 0.5 {
        for i in 0..a.bays {
            let x = (i as f64 + 0.5) * a.bay();
            ring(m, s.inlay, x, cy, r * 0.88, r, z);
            ring(m, s.metal, x, cy, r * 0.8, r * 0.83, z);
            for j in 0..8 {
                let t = j as f64 / 8.0 * TAU;
                let long = if j % 2 == 0 { r * 0.78 } else { r * 0.5 };
                let p = |t: f64, d: f64, up: f64| p3(x + d * cos(t), cy + d * sin(t), z + up);
                m.tri(s.inlay, p(t - PI / 8.0, r * 0.2, 0.004), p(t, long, 0.004), p(t, 0.0, 0.004));
                m.tri(s.metal, p(t, 0.0, 0.004), p(t, long, 0.004), p(t + PI / 8.0, r * 0.2, 0.004));
            }
        }
    }
    // A chequer in the aisles, so that the nave reads as one long field.
    if a.aisle > 1.0 {
        let n = (a.l / 0.8).floor() as usize;
        let t = a.l / n as f64;
        for i in 0..n {
            for (j, y) in [0.1, a.aisle * 0.5 + 0.1].iter().enumerate() {
                if (i + j) % 2 == 0 {
                    let d = a.aisle * 0.5;
                    m.cube(s.inlay, i as f64 * t, *y, z, (i + 1) as f64 * t, y + d, z + 0.003);
                    m.cube(s.inlay, i as f64 * t, a.w - y - d, z, (i + 1) as f64 * t, a.w - y, z + 0.003);
                }
            }
        }
    }
}

/// A stretch of wall face with openings in it, 60 mm thick. Every opening is
/// middle, width, sill, spring and rise.
fn face(m: &mut Model, s: &Skin, mat: Mat, l: &Line, u0: f64, u1: f64, z1: f64, holes: &[(f64, f64, f64, f64, f64)]) {
    let (v0, v1) = (-0.06, 0.0);
    let mut u = u0;
    let mut list: Vec<(f64, f64, f64, f64, f64)> = holes.iter().filter(|o| o.0 > u0 && o.0 < u1).cloned().collect();
    list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (c, w, sill, spring, rise) in list {
        let (p, q) = (max(c - w / 2.0, u), min(c + w / 2.0, u1));
        if q - p < 0.05 {
            continue;
        }
        m.block(mat, l, u, p, v0, v1, 0.0, z1);
        m.block(mat, l, p, q, v0, v1, 0.0, sill);
        let n = if rise > 0.05 { 10 } else { 1 };
        for i in 0..n {
            let (a, b) = (lerp(p, q, i as f64 / n as f64), lerp(p, q, (i + 1) as f64 / n as f64));
            let t = (i as f64 + 0.5) / n as f64 * 2.0 - 1.0;
            m.block(mat, l, a, b, v0, v1, spring + rise * arch(s.round, t), z1);
        }
        u = q;
    }
    m.block(mat, l, u, u1, v0, v1, 0.0, z1);
}

fn walls(m: &mut Model, a: &Axes, s: &Skin, fire: Option<(usize, usize)>) {
    let b = a.bay();
    let (w, sill, head) = light(b, a.h);
    let r = if s.round { w / 2.0 } else { w * 1.05 };
    let rise = lancet_rise(w, r);
    let spring = head - rise;
    let kit = kit_of(s);
    for side in 0..4 {
        let l = a.side(side);
        let mut holes: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
        for d in a.doors.iter().filter(|d| d.0 == side) {
            holes.push((d.1, d.2, 0.0, 2.4, 0.0));
        }
        m.el(Kind::Ornament, "wall face");
        face(m, s, s.wall, &l, 0.0, l.l, a.h, &holes);
        let inner = along(l.flat(l.l, 0.0), l.flat(0.0, 0.0));
        if side == 3 && a.air[3] && !a.blocked(3, l.l / 2.0, 1.0) {
            great_light(m, a, s, &inner, l.l / 2.0);
        }
        if side % 2 == 1 {
            continue;
        }
        for i in 0..a.bays {
            let x = (i as f64 + 0.5) * b;
            let u = if side == 0 { x } else { a.l - x };
            if fire == Some((side, i)) {
                continue;
            }
            if a.air[side] && !a.blocked(side, u, w / 2.0) {
                // A tall coloured light, high enough to clear the furniture.
                gothic::tracery_window(m, &kit, &inner, l.l - u, w, sill, spring, r, 0.08, if w > 1.5 { 3 } else { 2 }, 1, 4);
            } else {
                // No daylight on this side: a blind arch with a figure in it.
                m.el(Kind::Ornament, "niche");
                let nw = min(w, 1.5);
                let nr = if s.round { nw / 2.0 } else { nw * 1.05 };
                for t in [-1.0, 1.0] {
                    m.block(s.trim, &inner, l.l - u + t * nw / 2.0 - 0.09, l.l - u + t * nw / 2.0 + 0.09, 0.06, 0.2, sill, sill + 2.3);
                }
                gothic::rib(m, s.trim, &inner, l.l - u - nw / 2.0, l.l - u + nw / 2.0, sill + 2.3, nr, 0.14, 0.18, 12);
                m.block(s.trim, &inner, l.l - u - nw * 0.62, l.l - u + nw * 0.62, 0.06, 0.5, sill - 0.2, sill);
                m.block(s.metal, &inner, l.l - u - nw * 0.62, l.l - u + nw * 0.62, 0.06, 0.53, sill - 0.09, sill - 0.05);
                m.el(Kind::Ornament, "statue");
                gothic::statue(m, &kit, &inner, l.l - u, 0.3, sill, 2.5);
            }
        }
        // A plinth, and a carved band under the windows.
        m.el(Kind::Ornament, "carved band");
        for i in 0..a.bays {
            let x = (i as f64 + 0.5) * b;
            let u = if side == 0 { x } else { a.l - x };
            if fire == Some((side, i)) || a.blocked(side, u, b / 2.0) {
                continue;
            }
            m.block(s.trim, &l, u - b / 2.0, u + b / 2.0, -0.16, -0.06, 0.0, 0.42);
            m.block(s.trim, &l, u - b / 2.0, u + b / 2.0, -0.18, -0.06, sill - 0.5, sill - 0.34);
            m.block(s.metal, &l, u - b / 2.0, u + b / 2.0, -0.13, -0.06, sill - 0.62, sill - 0.56);
            // Panels between the plinth and the band.
            let n = 4;
            for j in 0..n {
                let c = u - b / 2.0 + b * (j as f64 + 0.5) / n as f64;
                let pw = b / n as f64 * 0.72;
                for t in [-1.0, 1.0] {
                    m.block(s.trim, &l, c + t * pw / 2.0 - 0.03, c + t * pw / 2.0 + 0.03, -0.11, -0.06, 0.55, sill - 1.1);
                }
                gothic::rib(m, s.trim, &along(l.flat(l.l, 0.0), l.flat(0.0, 0.0)), l.l - c - pw / 2.0, l.l - c + pw / 2.0, sill - 1.1, if s.round { pw / 2.0 } else { pw }, 0.09, 0.06, 6);
            }
        }
    }
}

fn kit_of(s: &Skin) -> Kit {
    gothic::kit(s.wall, s.trim, Mat::Slate, s.metal, Mat::Stained, 0, true)
}

/// Vaults over the nave and both aisles. Each web is the higher of the two
/// barrels that cross there, so it springs from the piers and is highest in
/// the middle, and all of them share the arches between the piers.
fn vaults(m: &mut Model, a: &Axes, s: &Skin) {
    let b = a.bay();
    let rise = a.h - 0.32 - a.spring;
    let mut strips = vec![(a.aisle, a.w - a.aisle)];
    if a.aisle > 1.0 {
        strips.push((0.0, a.aisle));
        strips.push((a.w - a.aisle, a.w));
    } else {
        strips = vec![(0.0, a.w)];
    }
    for i in 0..a.bays {
        let (x0, x1) = (i as f64 * b, (i + 1) as f64 * b);
        for (y0, y1) in strips.iter() {
            let (y0, y1) = (*y0, *y1);
            let wide = y1 - y0 > 2.4;
            let at = |u: f64, v: f64| {
                let z = a.spring + rise * max(arch(s.round, u), arch(s.round, v));
                p3(lerp(x0, x1, u * 0.5 + 0.5), lerp(y0, y1, v * 0.5 + 0.5), z)
            };
            m.el(Kind::Vault, "vault web");
            let n = if wide { 16 } else { 8 };
            // Seen from below, so the net is laid with its face down.
            let mut net = Vec::new();
            for j in 0..n + 1 {
                let v = 1.0 - j as f64 / n as f64 * 2.0;
                net.push((0..n + 1).map(|i| at(i as f64 / n as f64 * 2.0 - 1.0, v)).collect::<Vec<V3>>());
            }
            m.grid(s.web, &net, false, 1);
            m.el(Kind::Vault, "vault rib");
            let t = if wide { 0.17 } else { 0.11 };
            let mut lines = vec![(-1.0, -1.0, 1.0, 1.0), (-1.0, 1.0, 1.0, -1.0), (-1.0, -1.0, 1.0, -1.0), (-1.0, 1.0, 1.0, 1.0), (-1.0, -1.0, -1.0, 1.0)];
            if i + 1 == a.bays {
                lines.push((1.0, -1.0, 1.0, 1.0));
            }
            if wide {
                // Extra ribs that fan out from the piers to the ridges.
                for x in [-1.0, 1.0] {
                    for y in [-1.0, 1.0] {
                        lines.push((x, y, x * 0.5, 0.0));
                        lines.push((x, y, 0.0, y * 0.5));
                    }
                }
                lines.push((-1.0, 0.0, 1.0, 0.0));
                lines.push((0.0, -1.0, 0.0, 1.0));
            }
            for (u0, v0, u1, v1) in lines {
                let k = 14;
                let low = |f: f64| {
                    let mut p = at(lerp(u0, u1, f), lerp(v0, v1, f));
                    p.z -= t * 0.4;
                    p
                };
                for j in 0..k {
                    m.bar(s.trim, low(j as f64 / k as f64), low((j + 1) as f64 / k as f64), t, t * 1.3);
                }
            }
            if wide {
                m.el(Kind::Ornament, "vault boss");
                let (x, y, z) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, a.spring + rise);
                m.lathe(s.metal, x, y, &[(0.0, z - 0.42), (0.14, z - 0.36), (0.32, z - 0.2), (0.36, z - 0.08), (0.2, z)], 12, 0.0, TAU, 1);
            }
        }
    }
}

fn piers(m: &mut Model, a: &Axes, s: &Skin) {
    let kit = kit_of(s);
    let r = limit(a.h * 0.034, 0.22, 0.36);
    for i in 0..a.bays + 1 {
        let x = limit(i as f64 * a.bay(), r * 1.3, a.l - r * 1.3);
        let mut rows = vec![a.aisle, a.w - a.aisle];
        if a.aisle > 1.0 {
            // Half as heavy where the aisle vaults meet the wall.
            rows.push(0.1);
            rows.push(a.w - 0.1);
        }
        for (j, y) in rows.iter().enumerate() {
            let y = *y;
            if j > 1 {
                let side = if j == 2 { 0 } else { 2 };
                let u = if side == 0 { x } else { a.l - x };
                if a.blocked(side, u, 0.2) {
                    continue;
                }
                m.el(Kind::Ornament, "wall shaft");
                m.lathe(s.trim, x, y, &[(0.2, 0.0), (0.2, 0.3), (0.12, 0.42), (0.12, a.spring - 0.4), (0.2, a.spring - 0.2), (0.24, a.spring)], 10, 0.0, TAU, 1);
                continue;
            }
            // A pier never stands in a doorway.
            if a.doors.iter().any(|d| {
                let p = a.side(d.0).flat(d.1, 0.0);
                max(p.x - x, x - p.x) < d.2 / 2.0 + r && max(p.y - y, y - p.y) < d.2 / 2.0 + r + 0.3
            }) {
                continue;
            }
            match s.mood {
                Mood::White => {
                    m.el(Kind::Column, "fluted column");
                    m.cube(s.trim, x - r * 1.5, y - r * 1.5, 0.0, x + r * 1.5, y + r * 1.5, 0.5);
                    m.lathe(s.metal, x, y, &[(r * 1.45, 0.5), (r * 1.5, 0.58), (r * 1.3, 0.68), (r * 1.34, 0.76), (r, 0.84)], 18, 0.0, TAU, 1);
                    // Flutes: the radius steps in and out round the shaft.
                    let n = 32;
                    let mut net = Vec::new();
                    for (k, z) in [(1.0, 0.84), (1.02, a.spring * 0.4), (0.88, a.spring - 0.85)] {
                        net.push((0..n + 1).map(|q| {
                            let t = q as f64 / n as f64 * TAU;
                            let d = r * k * if q % 2 == 0 { 1.0 } else { 0.87 };
                            p3(x + d * cos(t), y + d * sin(t), z)
                        }).collect::<Vec<V3>>());
                    }
                    m.grid(s.trim, &net, true, 0);
                    m.lathe(s.metal, x, y, &[(r * 0.9, a.spring - 0.85), (r * 0.95, a.spring - 0.75), (r * 1.2, a.spring - 0.4), (r * 1.55, a.spring - 0.2)], 16, 0.0, TAU, 1);
                    for q in 0..8 {
                        let t = q as f64 / 8.0 * TAU;
                        m.bar(s.metal, p3(x + r * 0.95 * cos(t), y + r * 0.95 * sin(t), a.spring - 0.75), p3(x + r * 1.6 * cos(t), y + r * 1.6 * sin(t), a.spring - 0.28), 0.1, 0.05);
                    }
                    m.cube(s.trim, x - r * 1.6, y - r * 1.6, a.spring - 0.2, x + r * 1.6, y + r * 1.6, a.spring);
                }
                Mood::Mountain => {
                    m.el(Kind::Column, "stepped pier");
                    for (k, z0, z1) in [(1.7, 0.0, 0.45), (1.45, 0.45, 0.9), (1.15, 0.9, a.spring - 1.1), (1.4, a.spring - 1.1, a.spring - 0.7), (1.7, a.spring - 0.7, a.spring)] {
                        m.cube(s.trim, x - r * k, y - r * k, z0, x + r * k, y + r * k, z1);
                    }
                    m.el(Kind::Ornament, "metal bands");
                    for z in [0.92, a.spring * 0.45, a.spring - 1.2] {
                        m.cube(s.metal, x - r * 1.19, y - r * 1.19, z, x + r * 1.19, y + r * 1.19, z + 0.07);
                    }
                    // A chevron up each face.
                    for q in 0..4 {
                        let (c, d) = (cos(q as f64 * PI / 2.0), sin(q as f64 * PI / 2.0));
                        let p = |u: f64, z: f64| p3(x + c * r * 1.17 - d * u, y + d * r * 1.17 + c * u, z);
                        let mut z = a.spring * 0.45 + 0.35;
                        while z < a.spring - 1.8 {
                            m.bar(s.metal, p(-r * 0.8, z), p(0.0, z + r * 0.9), 0.04, 0.04);
                            m.bar(s.metal, p(0.0, z + r * 0.9), p(r * 0.8, z), 0.04, 0.04);
                            z += r * 1.1;
                        }
                    }
                }
                _ => gothic::cluster(m, &kit, x, y, 0.0, a.spring, r, 8),
            }
            // A banner on the nave side of every pier but the last pair.
            if i > 0 && i < a.bays {
                let t = if y < a.w / 2.0 { 1.0 } else { -1.0 };
                banner(m, s, x, y + t * (r * 1.75 + 0.05), t, min(a.bay() * 0.3, 1.0), a.spring - 0.55, a.h * 0.24);
            }
        }
    }
}

/// A long cloth hung from a pole that stands off the pier. `t` is the side of
/// it that faces the nave.
fn banner(m: &mut Model, s: &Skin, x: f64, y: f64, t: f64, w: f64, top: f64, drop: f64) {
    m.el(Kind::Ornament, "banner");
    m.bar(s.metal, p3(x - w * 0.6, y, top), p3(x + w * 0.6, y, top), 0.05, 0.05);
    m.bar(s.metal, p3(x, y - t * 0.3, top), p3(x, y, top), 0.05, 0.05);
    let was = m.tint;
    m.tint = -14;
    let n = 8;
    let fold = |i: usize| y + t * 0.035 * (1.0 + sin(i as f64 * 1.9));
    let foot = |u: f64| top - drop - w * 0.42 * (1.0 - max(u, -u) * 2.0);
    for i in 0..n {
        let (u0, u1) = (i as f64 / n as f64 - 0.5, (i + 1) as f64 / n as f64 - 0.5);
        let q = [p3(x + u0 * w, fold(i), foot(u0)), p3(x + u1 * w, fold(i + 1), foot(u1)), p3(x + u1 * w, y, top), p3(x + u0 * w, y, top)];
        m.quad(s.cloth, q[0], q[1], q[2], q[3]);
        m.quad(s.cloth, q[3], q[2], q[1], q[0]);
    }
    m.tint = was;
    // A border and a device in metal thread.
    let f = y + t * 0.085;
    for u in [-0.44, 0.44] {
        m.bar(Mat::Gold, p3(x + u * w, f, top - 0.08), p3(x + u * w, f, top - drop), 0.03, 0.012);
    }
    let z = top - drop * 0.42;
    let q = w * 0.26;
    for k in 0..4 {
        let (c, d) = (k as f64 * PI / 2.0, (k + 1) as f64 * PI / 2.0);
        m.bar(Mat::Gold, p3(x + q * cos(c), f, z + q * 1.3 * sin(c)), p3(x + q * cos(d), f, z + q * 1.3 * sin(d)), 0.035, 0.015);
    }
    m.bar(Mat::Gold, p3(x, f, z - q * 1.2), p3(x, f, z + q * 1.2), 0.05, 0.015);
    m.bar(Mat::Gold, p3(x - q * 0.6, f, z + q * 0.25), p3(x + q * 0.6, f, z + q * 0.25), 0.05, 0.015);
}

const STEP: f64 = 0.16;

/// Steps across the nave, and the platform they reach. Returns its depth.
fn dais(m: &mut Model, a: &Axes, s: &Skin) -> f64 {
    m.el(Kind::Slab, "dais");
    let deep = limit(a.l * 0.24, min(3.3, a.l * 0.45), 4.6);
    let (y0, y1) = (a.aisle + 0.4, a.w - a.aisle - 0.4);
    for k in 0..3 {
        let o = k as f64 * 0.36;
        let (z0, z1) = (0.012 + k as f64 * STEP, 0.012 + (k + 1) as f64 * STEP);
        m.cube(s.trim, a.l - deep + o, y0, z0, a.l - 0.06, y1, z1);
        m.cube(s.metal, a.l - deep + o - 0.012, y0, z1 - 0.045, a.l - deep + o, y1, z1 - 0.015);
    }
    // The carpet runs from the door, up the steps, to the end.
    m.el(Kind::Furniture, "carpet");
    let (cy, w) = (a.w / 2.0, 0.85);
    let was = m.tint;
    m.tint = -16;
    let strip = |m: &mut Model, x0: f64, x1: f64, z: f64| {
        m.cube(s.cloth, x0, cy - w, z, x1, cy + w, z + 0.014);
        for t in [-1.0, 1.0] {
            let y = cy + t * w * 0.86;
            m.cube(Mat::Gold, x0, y - 0.035, z + 0.014, x1, y + 0.035, z + 0.018);
        }
    };
    strip(m, 0.7, a.l - deep, 0.017);
    for k in 0..3 {
        let x = a.l - deep + k as f64 * 0.36;
        let z = 0.012 + (k + 1) as f64 * STEP;
        strip(m, x - 0.014, if k < 2 { x + 0.36 } else { a.l - 1.6 }, z);
        m.cube(s.cloth, x - 0.016, cy - w, z - STEP, x, cy + w, z);
    }
    m.tint = was;
    deep
}

fn great_light(m: &mut Model, a: &Axes, s: &Skin, inner: &Line, c: f64) {
    let (w, sill, head) = gable(a.w, a.h);
    let r = if s.round { w / 2.0 } else { w * 1.05 };
    gothic::tracery_window(m, &kit_of(s), inner, c, w, sill, head - lancet_rise(w, r), r, 0.1, 4, 2, 6);
}

/// The wall that ends the view.
fn end(m: &mut Model, a: &Axes, s: &Skin) {
    let l = a.side(1);
    let inner = along(l.flat(l.l, 0.0), l.flat(0.0, 0.0));
    let kit = kit_of(s);
    let c = a.w / 2.0;
    let wide = a.w - 2.0 * a.aisle;
    if a.air[1] && !a.blocked(1, c, 1.0) {
        great_light(m, a, s, &inner, c);
    } else {
        // A wall with a room behind it: a great wheel of glass and gold.
        let r = min(wide * 0.27, a.h * 0.17);
        gothic::rose(m, &kit, &inner, c, a.h * 0.68, r, 0.12, 12, 2);
    }
    // Two standing figures on plinths, one each side.
    m.el(Kind::Ornament, "guardian");
    for t in [-1.0, 1.0] {
        let y = c + t * (wide / 2.0 - 0.55);
        if a.blocked(1, y, 0.5) {
            continue;
        }
        let x = a.l - 0.62;
        m.cube(s.trim, x - 0.38, y - 0.38, 0.4, x + 0.38, y + 0.38, 1.3);
        m.cube(s.metal, x - 0.41, y - 0.41, 1.22, x + 0.41, y + 0.41, 1.28);
        gothic::statue(m, &kit, &inner, l.l - y, 0.62, 1.3, min(a.h * 0.3, 2.9));
    }
}

/// A throne of steps, posts and a tall crowned back, under a canopy.
fn throne(m: &mut Model, a: &Axes, s: &Skin, deep: f64, rng: &mut Rng) {
    let c = a.w / 2.0;
    let z = 0.012 + 3.0 * STEP;
    let x = a.l - 0.7;
    m.el(Kind::Slab, "throne steps");
    for k in 0..2 {
        let o = 1.35 - k as f64 * 0.32;
        m.cube(s.trim, x - o - 0.35, c - o, z + k as f64 * STEP, a.l - 0.06, c + o, z + (k + 1) as f64 * STEP);
    }
    let z = z + 2.0 * STEP;
    m.el(Kind::Furniture, "throne");
    let body = if s.mood == Mood::Night { Mat::DarkMetal } else { Mat::Gold };
    m.cube(s.trim, x - 0.75, c - 0.55, z, x + 0.2, c + 0.55, z + 0.4);
    m.cube(Mat::RedPaint, x - 0.7, c - 0.44, z + 0.4, x + 0.05, c + 0.44, z + 0.52);
    for t in [-1.0, 1.0] {
        let y = c + t * 0.52;
        m.cube(body, x - 0.72, y - 0.07, z + 0.4, x + 0.05, y + 0.07, z + 0.76);
        m.lathe(body, x - 0.7, y, &[(0.09, z), (0.07, z + 0.5), (0.1, z + 0.78), (0.0, z + 0.96)], 10, 0.0, TAU, 1);
    }
    m.cube(Mat::RedPaint, x + 0.0, c - 0.42, z + 0.5, x + 0.08, c + 0.42, z + 1.9);
    // The back rises in blades, the tallest in the middle.
    for k in 0..9 {
        let t = k as f64 / 8.0 * 2.0 - 1.0;
        let high = 3.1 - 1.3 * max(t, -t);
        let y = c + t * 0.62;
        m.bar(body, p3(x + 0.14, y, z), p3(x + 0.14, y + t * 0.22, z + high * 0.8), 0.13, 0.1);
        m.bar(body, p3(x + 0.14, y + t * 0.22, z + high * 0.8), p3(x + 0.14, y + t * 0.34, z + high), 0.05, 0.05);
    }
    m.lathe(Mat::Gold, x + 0.05, c, &[(0.0, z + 1.98), (0.14, z + 2.06), (0.14, z + 2.2), (0.0, z + 2.28)], 12, 0.0, TAU, 1);
    for t in [-1.0, 1.0] {
        decor::brazier(m, a.l - deep + 1.2, c + t * min((a.w - 2.0 * a.aisle) * 0.34, 2.1), 0.012 + 3.0 * STEP, 0.34);
    }
    let _ = rng;
}

fn altar(m: &mut Model, a: &Axes, s: &Skin, deep: f64, far: f64) {
    let c = a.w / 2.0;
    let z = 0.012 + 3.0 * STEP;
    let kit = kit_of(s);
    m.el(Kind::Furniture, "altar");
    let half = min((a.w - 2.0 * a.aisle) * 0.26, 1.3);
    let x = a.l - 1.5;
    m.cube(s.trim, x, c - half, z, x + 0.8, c + half, z + 0.9);
    m.cube(s.metal, x - 0.02, c - half, z + 0.78, x, c + half, z + 0.84);
    m.cube(Mat::Linen, x - 0.05, c - half - 0.05, z + 0.9, x + 0.85, c + half + 0.05, z + 0.93);
    m.cube(s.cloth, x - 0.03, c - half * 0.4, z + 0.12, x - 0.005, c + half * 0.4, z + 0.93);
    for t in [-0.75, -0.4, 0.4, 0.75] {
        decor::candle(m, x + 0.5, c + t * half, z + 0.93, 0.34, Mat::Gold);
    }
    m.bar(Mat::Gold, p3(x + 0.55, c, z + 0.93), p3(x + 0.55, c, z + 1.75), 0.06, 0.05);
    m.bar(Mat::Gold, p3(x + 0.55, c - 0.24, z + 1.48), p3(x + 0.55, c + 0.24, z + 1.48), 0.06, 0.05);
    for t in [-1.0, 1.0] {
        gothic::candles(m, &kit, a.l - deep + 1.1, c + t * (half + 0.55), z, 9, 0.24);
    }
    // Benches in two files with the way to the altar between them.
    let (y0, y1) = (a.aisle + 0.55, a.w - a.aisle - 0.55);
    let mut x = 1.9;
    while x < far - 1.3 {
        for (p, q) in [(y0, c - 1.0), (c + 1.0, y1)] {
            if q - p < 0.8 {
                continue;
            }
            m.el(Kind::Furniture, "pew");
            m.cube(Mat::DarkTimber, x + 0.05, p, 0.43, x + 0.42, q, 0.48);
            m.cube(Mat::DarkTimber, x, p, 0.014, x + 0.05, q, 0.9);
            for y in [p, q - 0.06] {
                m.cube(Mat::DarkTimber, x, y, 0.014, x + 0.46, y + 0.06, 0.96);
                m.lathe(Mat::DarkTimber, x + 0.05, y + 0.03, &[(0.05, 0.96), (0.08, 1.04), (0.0, 1.16)], 8, 0.0, TAU, 1);
            }
        }
        x += 0.95;
    }
}

/// The high table across the end, and long tables down both sides.
fn tables(m: &mut Model, a: &Axes, s: &Skin, deep: f64, far: f64, rng: &mut Rng) {
    let c = a.w / 2.0;
    let f = feel(Look::Medieval);
    let z = 0.012 + 3.0 * STEP;
    let wide = a.w - 2.0 * a.aisle;
    let hw = limit(wide * 0.62, 2.2, 4.6);
    let fr = m.seat(a.l - deep + 0.98, c + hw / 2.0, z, 3);
    m.el(Kind::Furniture, "high table");
    m.cube(Mat::DarkTimber, 0.0, 0.0, 0.7, hw, 0.85, 0.78);
    m.cube(Mat::Linen, -0.02, 0.1, 0.78, hw + 0.02, 0.75, 0.79);
    m.cube(s.cloth, hw * 0.36, -0.02, 0.1, hw * 0.64, 0.87, 0.795);
    for t in [0.08, 0.5, 0.92] {
        m.cube(Mat::DarkTimber, hw * t - 0.09, 0.12, 0.0, hw * t + 0.09, 0.73, 0.7);
    }
    let n = max(3.0, (hw / 0.72).floor()) as usize;
    for i in 0..n {
        let u = hw * (i as f64 + 0.5) / n as f64;
        m.lathe(Mat::Gold, u, 0.56, &[(0.0, 0.797), (0.11, 0.8), (0.13, 0.825)], 14, 0.0, TAU, 1);
        decor::vessel(m, u + 0.22, 0.42, 0.795, 0.16, (i % 6) as u8, Mat::Gold);
        let g = m.seat(u + 0.23, 1.4, 0.0, 2);
        chair(m, &f, 2);
        m.frame = g;
    }
    decor::candelabra(m, hw * 0.25, 0.3, 0.795, 3, Mat::Gold);
    decor::candelabra(m, hw * 0.75, 0.3, 0.795, 3, Mat::Gold);
    m.frame = fr;
    // The long tables stand between the carpet and the piers, in lengths a
    // carpenter can make, with a gap to walk through at every bay.
    let off = a.aisle + 0.45;
    let room = c - 0.95 - off;
    if room > 1.5 {
        let long = min(a.bay() - 0.7, 4.0);
        for i in 0..a.bays {
            let x = (i as f64 + 0.5) * a.bay() - long / 2.0;
            if x < 1.2 || x + long > far - 0.8 {
                continue;
            }
            for y in [off + room / 2.0, a.w - off - room / 2.0] {
                let fr = m.seat(x, y - 0.4, 0.014, 0);
                m.el(Kind::Furniture, "long table");
                dining(m, long, 0.8, &f, Look::Medieval, true, rng);
                m.frame = fr;
            }
        }
    }
}

/// A hearth as tall as a man, with a hood that runs up the wall.
fn great_fire(m: &mut Model, a: &Axes, s: &Skin, l: &Line, u: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "great hearth");
    let (w, d) = (min(a.bay() * 0.36, 1.45), min(a.aisle * 0.6, 0.9));
    let d = max(d, 0.55);
    m.block(Mat::Slate, l, u - w, u + w, -0.12, -0.06, 0.0, 1.9);
    m.block(s.trim, l, u - w - 0.35, u + w + 0.35, -d - 0.25, -0.06, 0.012, 0.13);
    for t in [-1.0, 1.0] {
        let c = u + t * (w + 0.12);
        m.block(s.trim, l, c - 0.18, c + 0.18, -d, -0.06, 0.13, 1.9);
        m.block(s.metal, l, c - 0.2, c + 0.2, -d - 0.02, -0.06, 1.72, 1.78);
    }
    m.block(s.trim, l, u - w - 0.4, u + w + 0.4, -d - 0.12, -0.06, 1.9, 2.3);
    m.block(s.metal, l, u - w - 0.4, u + w + 0.4, -d - 0.14, -d - 0.12, 2.06, 2.14);
    let top = a.spring - 0.1;
    let q = |x: f64, v: f64, z: f64| l.at(u + x, v, z);
    m.hexa(s.wall, [
        q(-w - 0.25, -0.06, 2.3), q(w + 0.25, -0.06, 2.3), q(w + 0.25, -d, 2.3), q(-w - 0.25, -d, 2.3),
        q(-w * 0.45, -0.06, top), q(w * 0.45, -0.06, top), q(w * 0.45, -0.3, top), q(-w * 0.45, -0.3, top),
    ]);
    // The arms of the house on the hood.
    let p = l.flat(u, -d * 0.72 - 0.06);
    m.lathe(s.cloth, p.x, p.y, &[(0.0, 2.75), (0.34, 3.05), (0.38, 3.4), (0.0, 3.55)], 10, 0.0, TAU, 1);
    // Logs, and flames of different heights.
    for i in 0..5 {
        let x = lerp(-w * 0.6, w * 0.6, i as f64 / 4.0);
        m.bar(Mat::DarkTimber, q(x - 0.3, -d * 0.45, 0.2), q(x + 0.3, -d * 0.6, 0.3), 0.14, 0.14);
    }
    for i in 0..9 {
        let x = lerp(-w * 0.62, w * 0.62, i as f64 / 8.0);
        let high = rng.range(0.4, 0.95);
        let p = l.flat(u + x, -d * 0.5);
        m.lathe(Mat::AmberLight, p.x, p.y, &[(0.0, 0.26), (0.1, 0.4), (0.06, 0.3 + high * 0.6), (0.0, 0.3 + high)], 7, 0.0, TAU, 1);
    }
}

/// Light: rings of candles down the axis, torches at the walls.
fn lamps(m: &mut Model, a: &Axes, s: &Skin, far: f64) {
    let r = limit((a.w - 2.0 * a.aisle) * 0.2, 0.7, 1.3);
    for i in 0..a.bays {
        let x = (i as f64 + 0.5) * a.bay();
        if a.bays > 3 && i % 2 == 1 || x > far {
            continue;
        }
        chandelier(m, x, a.w / 2.0, a.h * 0.42, a.h - 0.4, r);
    }
    for side in [0usize, 2] {
        let l = a.side(side);
        for i in 0..a.bays {
            let u = i as f64 * a.bay() + a.bay() * 0.13;
            if a.blocked(side, u, 0.35) {
                continue;
            }
            let fr = m.frame;
            decor::torch(m, &l, u, 2.0);
            m.frame = fr;
        }
    }
    if s.mood == Mood::Mountain || s.mood == Mood::Night {
        for i in 1..a.bays {
            let x = i as f64 * a.bay();
            if x > far - 0.5 {
                continue;
            }
            for t in [-1.0, 1.0] {
                decor::brazier(m, x + 0.75, a.w / 2.0 + t * (a.w / 2.0 - a.aisle - 0.05), 0.014, 0.24);
            }
        }
    } else if s.mood == Mood::White {
        // Bay trees in stone pots between the columns.
        for i in 1..a.bays {
            let x = i as f64 * a.bay() + 0.85;
            if x > far - 0.5 {
                continue;
            }
            for t in [-1.0, 1.0] {
                let y = a.w / 2.0 + t * (a.w / 2.0 - a.aisle);
                m.el(Kind::Furniture, "bay tree");
                m.lathe(s.trim, x, y, &[(0.14, 0.014), (0.2, 0.1), (0.27, 0.42), (0.29, 0.46), (0.22, 0.46)], 12, 0.0, TAU, 1);
                m.drum(Mat::DarkTimber, x, y, 0.025, 0.4, 1.2, 6);
                for (dx, dy, z, q) in [(0.0, 0.0, 1.45, 0.34), (0.14, 0.08, 1.2, 0.24), (-0.13, 0.1, 1.24, 0.23), (0.02, -0.15, 1.2, 0.24)] {
                    m.lathe(Mat::Leaf, x + dx, y + dy, &[(0.0, z - q), (q * 0.8, z - q * 0.6), (q, z), (q * 0.7, z + q * 0.7), (0.0, z + q)], 9, 0.0, TAU, 0);
                }
            }
        }
    }
}
