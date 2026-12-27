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
        Mood::White => Skin { mood, wall: Mat::Whitewash, trim: Mat::Marble, web: Mat::Whitewash, metal: Mat::Gold, floor: Mat::Marble, inlay: Mat::WetStone, cloth: Mat::Velvet, round: true },
        Mood::Night => Skin { mood, wall: Mat::Granite, trim: Mat::WetStone, web: Mat::WetStone, metal: Mat::DarkMetal, floor: Mat::WetStone, inlay: Mat::Granite, cloth: Mat::Velvet, round: false },
        Mood::Mountain => Skin { mood, wall: Mat::Stone, trim: Mat::Granite, web: Mat::Stone, metal: Mat::Gold, floor: Mat::WetStone, inlay: Mat::Bronze, cloth: Mat::SignBlue, round: false },
        Mood::Golden => Skin { mood, wall: Mat::Limestone, trim: Mat::Limestone, web: Mat::Plaster, metal: Mat::Gold, floor: Mat::WetStone, inlay: Mat::Limestone, cloth: Mat::Velvet, round: false },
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
    /// Piers that come down through this room from the rooms above it.
    pub posts: Vec<V2>,
    /// Windows: middle, width and sill above the floor.
    pub panes: Vec<(V2, f64, f64)>,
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
    posts: Vec<V2>,
    /// Side, middle, width and sill of every window.
    panes: Vec<(usize, f64, f64, f64)>,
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

/// The room in its own axes, with its far end on side `q + 1`.
fn axes(g: &Great, q: u8, o: V2) -> Axes {
    let (rw, rd) = (g.r[2] - g.r[0], g.r[3] - g.r[1]);
    let (l, w) = if q % 2 == 0 { (rw, rd) } else { (rd, rw) };
    let to = |p: V2| -> V2 {
        let (x, y) = (p.x - o.x, p.y - o.y);
        match q {
            0 => p2(x, y),
            1 => p2(y, -x),
            2 => p2(-x, -y),
            _ => p2(-y, x),
        }
    };
    // The side a place in the wall belongs to, and how far along it lies.
    let on = |p: V2| -> (usize, f64) {
        let p = to(p);
        let far = [p.y, l - p.x, w - p.y, p.x];
        let mut s = 0;
        for j in 1..4 {
            if far[j] < far[s] {
                s = j;
            }
        }
        (s, [p.x, p.y, l - p.x, w - p.y][s])
    };
    let doors = g.doors.iter().map(|(p, dw)| (on(*p).0, on(*p).1, *dw + 0.1)).collect();
    let k = q as usize;
    Axes {
        l, w, h: g.h, bays: bays(l),
        aisle: if w > 7.4 { (w - nave(w)) / 2.0 } else { 0.32 },
        spring: g.h * 0.54,
        doors,
        posts: g.posts.iter().map(|p| to(*p)).collect(),
        panes: g.panes.iter().map(|q| (on(q.0).0, on(q.0).1, q.1, q.2)).collect(),
        air: [g.air[k % 4], g.air[(k + 1) % 4], g.air[(k + 2) % 4], g.air[(k + 3) % 4]],
    }
}

/// Which way the room looks, and the corner its own axes start from.
fn turned(g: &Great) -> (u8, V2) {
    let (rw, rd) = (g.r[2] - g.r[0], g.r[3] - g.r[1]);
    // The way in is at the end nearest the doors.
    let along_x = rw >= rd;
    let mut lean = 0.0;
    for (p, _) in g.doors.iter() {
        lean += if along_x { p.x - (g.r[0] + g.r[2]) / 2.0 } else { p.y - (g.r[1] + g.r[3]) / 2.0 };
    }
    match (along_x, lean <= 0.0) {
        (true, true) => (0u8, p2(g.r[0], g.r[1])),
        (true, false) => (2, p2(g.r[2], g.r[3])),
        (false, true) => (1, p2(g.r[2], g.r[1])),
        (false, false) => (3, p2(g.r[0], g.r[3])),
    }
}

/// The clear width between the two rows of piers. A nave wider than a floor
/// can span gets its piers closer together and wider aisles.
pub fn nave(w: f64) -> f64 {
    min(w * 0.66, 7.6)
}

/// The half width of a pier in a room this high.
fn stout(h: f64) -> f64 {
    limit(h * 0.034, 0.22, 0.36)
}

/// Where the piers of a great room come down, in the axes the room is given
/// in, so that the rooms under it can carry them to the ground.
pub fn feet(g: &Great) -> (Vec<V2>, f64) {
    let (q, o) = turned(g);
    let a = axes(g, q, o);
    let r = stout(a.h);
    let mut out = Vec::new();
    if a.aisle > 1.0 {
        for i in 0..a.bays + 1 {
            let x = limit(i as f64 * a.bay(), r * 1.3, a.l - r * 1.3);
            for y in [a.aisle, a.w - a.aisle] {
                out.push(match q {
                    0 => p2(o.x + x, o.y + y),
                    1 => p2(o.x - y, o.y + x),
                    2 => p2(o.x - x, o.y - y),
                    _ => p2(o.x + y, o.y - x),
                });
            }
        }
    }
    (out, r)
}

/// Draws the whole room. Returns false, having drawn nothing, where the room
/// is too small for the rules to mean anything.
pub fn dress(m: &mut Model, g: &Great, rng: &mut Rng) -> bool {
    let (rw, rd) = (g.r[2] - g.r[0], g.r[3] - g.r[1]);
    if min(rw, rd) < 4.6 || max(rw, rd) < 5.6 || g.h < 5.0 {
        return false;
    }
    let (q, o) = turned(g);
    let a = axes(g, q, o);
    let was = (m.frame, m.tint);
    m.seat(o.x, o.y, g.z, q);
    m.tint = 0;
    let s = g.skin;
    m.check("castle.great.height", g.h / a.w, 0.6, false);
    floor(m, &a, &s);
    let warm = g.name == "great hall";
    let fire = if warm { hearth_bay(&a) } else { None };
    walls(m, &a, &s, fire);
    vaults(m, &a, &s);
    piers(m, &a, &s);
    let deep = dais(m, &a, &s);
    let far = a.l - deep;
    end(m, &a, &s);
    gallery(m, &a, &s);
    match g.name {
        "throne room" => throne(m, &a, &s, deep, rng),
        "chapel" => altar(m, &a, &s, deep, far),
        _ => {
            tables(m, &a, &s, deep, far, rng);
            circle(m, &a, &s, far, rng);
        }
    }
    pier_feet(m, &a, &s, far, rng);
    if let Some((side, bay)) = fire {
        let line = a.side(side);
        let u = (bay as f64 + 0.5) * a.bay();
        let u = if side == 0 { u } else { a.l - u };
        great_fire(m, &a, &s, &line, u, rng);
    }
    lamps(m, &a, &s, far);
    life(m, &a, &s, far, fire, rng);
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
            } else if (i + side / 2) % 2 == 0 && b > 2.0 {
                // No daylight on this side: a great painting in a gilt frame.
                painting(m, s, &inner, l.l - u, min(b * 0.62, 3.4), sill - 0.15, min(head, sill + 3.4), i + side * 5);
            } else {
                // Or a blind arch with a figure in it.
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

/// A landscape in a moulded frame: a sky that pales towards the hills, and
/// ridge behind ridge, each darker than the one behind it.
fn painting(m: &mut Model, s: &Skin, l: &Line, c: f64, w: f64, z0: f64, z1: f64, seed: usize) {
    let was = m.tint;
    let (u0, u1) = (c - w / 2.0, c + w / 2.0);
    let k = seed as f64 * 1.7;
    m.el(Kind::Ornament, "painting");
    m.block(Mat::DarkTimber, l, u0 - 0.16, u1 + 0.16, 0.06, 0.1, z0 - 0.16, z1 + 0.16);
    let bands = 7;
    for i in 0..bands {
        let (a, b) = (i as f64 / bands as f64, (i + 1) as f64 / bands as f64);
        m.tint = 30 - i as i8 * 9;
        m.block(if i < 2 { Mat::Crop } else { Mat::SignBlue }, l, u0, u1, 0.1, 0.105, lerp(z0, z1, 0.4 + 0.6 * a), lerp(z0, z1, 0.4 + 0.6 * b));
    }
    for (row, (mat, tint, base, high)) in [(Mat::Slate, 26, 0.56, 0.2), (Mat::Slate, -6, 0.42, 0.14), (Mat::DarkTimber, -20, 0.24, 0.1)].iter().enumerate() {
        m.tint = *tint;
        let v = 0.108 + row as f64 * 0.004;
        let n = 36;
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64;
            let up = base + high * (0.6 * sin(t * 5.0 + k + row as f64 * 2.1) + 0.3 * sin(t * 13.0 + k * 2.0) + 0.12 * sin(t * 31.0 + k));
            m.block(*mat, l, lerp(u0, u1, i as f64 / n as f64), lerp(u0, u1, (i + 1) as f64 / n as f64), v, v + 0.004, z0, lerp(z0, z1, limit(up, 0.03, 0.97)));
        }
    }
    m.tint = was;
    m.el(Kind::Ornament, "picture frame");
    for (d, e, v) in [(0.0, 0.05, 0.16), (0.05, 0.12, 0.2), (0.12, 0.17, 0.15)] {
        m.block(s.metal, l, u0 - e, u0 - d, 0.06, v, z0 - e, z1 + e);
        m.block(s.metal, l, u1 + d, u1 + e, 0.06, v, z0 - e, z1 + e);
        m.block(s.metal, l, u0 - d, u1 + d, 0.06, v, z0 - e, z0 - d);
        m.block(s.metal, l, u0 - d, u1 + d, 0.06, v, z1 + d, z1 + e);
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
    let r = stout(a.h);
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
        m.cube(Mat::Carpet, x0, cy - w, z, x1, cy + w, z + 0.014);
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

/// Over the way in, where no window lights that wall: a gallery for the
/// musicians on carved brackets, with an arcade of banners behind it.
fn gallery(m: &mut Model, a: &Axes, s: &Skin) {
    if a.air[3] && !a.blocked(3, a.w / 2.0, 1.0) || a.h < 6.4 || a.l < 8.0 {
        return;
    }
    let l = a.side(3);
    let inner = along(l.flat(l.l, 0.0), l.flat(0.0, 0.0));
    let (z, deep) = (3.38, 1.15);
    let (y0, y1) = (0.12, a.w - 0.12);
    m.el(Kind::Ornament, "gallery");
    m.cube(Mat::DarkTimber, 0.06, y0, z - 0.16, deep, y1, z);
    m.cube(Mat::DarkTimber, deep - 0.12, y0, z - 0.34, deep + 0.05, y1, z - 0.02);
    m.cube(s.metal, deep + 0.05, y0, z - 0.2, deep + 0.065, y1, z - 0.14);
    // Brackets, but none over a door.
    let n = max(2.0, ((y1 - y0) / 1.5).floor()) as usize;
    for i in 0..n + 1 {
        let y = lerp(y0 + 0.1, y1 - 0.1, i as f64 / n as f64);
        if a.blocked(3, l.l - y, 0.12) {
            continue;
        }
        m.bar(Mat::DarkTimber, p3(0.14, y, z - 0.86), p3(deep - 0.12, y, z - 0.2), 0.14, 0.14);
        m.cube(Mat::DarkTimber, 0.06, y - 0.08, z - 1.05, 0.2, y + 0.08, z - 0.16);
    }
    // Turned balusters, a rail, and a candle on every post.
    m.cube(Mat::DarkTimber, deep - 0.1, y0, z + 0.94, deep + 0.04, y1, z + 1.02);
    m.cube(s.metal, deep - 0.11, y0, z + 0.915, deep + 0.05, y1, z + 0.94);
    let k = max(4.0, ((y1 - y0) / 0.24).floor()) as usize;
    for i in 0..k + 1 {
        let y = lerp(y0 + 0.06, y1 - 0.06, i as f64 / k as f64);
        if i % 8 == 0 {
            m.cube(Mat::DarkTimber, deep - 0.1, y - 0.07, z, deep + 0.04, y + 0.07, z + 1.1);
            decor::candle(m, deep - 0.03, y, z + 1.1, 0.24, s.metal);
            m.el(Kind::Ornament, "gallery");
        } else {
            m.lathe(Mat::DarkTimber, deep - 0.03, y, &[(0.04, z), (0.022, z + 0.16), (0.045, z + 0.42), (0.02, z + 0.7), (0.035, z + 0.92)], 6, 0.0, TAU, 1);
        }
    }
    // The wall behind: blind arches, with cloth in every second one.
    let top = a.spring + a.h * 0.06;
    let count = 2 * max(1.0, (a.w / 4.4).floor()) as usize + 1;
    let bay = (y1 - y0) / count as f64;
    let w = bay - 0.36;
    let r = if s.round { w / 2.0 } else { w * 0.95 };
    let spring = top - lancet_rise(w, r);
    for i in 0..count + 1 {
        let u = limit(y0 + bay * i as f64, 0.2, l.l - 0.2);
        m.el(Kind::Ornament, "wall shaft");
        m.block(s.trim, &inner, u - 0.11, u + 0.11, 0.06, 0.2, z, max(spring, z + 0.4));
        m.block(s.metal, &inner, u - 0.15, u + 0.15, 0.06, 0.25, max(spring, z + 0.4), max(spring, z + 0.4) + 0.06);
    }
    if spring < z + 1.0 {
        return;
    }
    for i in 0..count {
        let c = y0 + bay * (i as f64 + 0.5);
        m.el(Kind::Ornament, "blind arch");
        gothic::rib(m, s.trim, &inner, c - w / 2.0, c + w / 2.0, spring, r, 0.18, 0.16, 12);
        let half = w * 0.36;
        let (foot, up) = (z + 0.35, spring + 0.05);
        if i % 2 == 0 {
            m.el(Kind::Ornament, "tapestry");
            m.bar(s.metal, inner.at(c - half - 0.1, 0.14, up), inner.at(c + half + 0.1, 0.14, up), 0.05, 0.05);
            m.tint = -16;
            m.block(s.cloth, &inner, c - half, c + half, 0.08, 0.1, foot, up);
            m.tint = 0;
            for t in [-1.0, 1.0] {
                m.block(Mat::Gold, &inner, c + t * half * 0.86 - 0.02, c + t * half * 0.86 + 0.02, 0.1, 0.105, foot, up);
            }
            // A lozenge, the arms of the house.
            let (mid, d) = ((foot + up) / 2.0, half * 0.55);
            let at = |x: f64, y: f64| inner.at(c + x, 0.112, mid + y);
            for (p, q) in [((0.0, d * 1.5), (d, 0.0)), ((d, 0.0), (0.0, -d * 1.5)), ((0.0, -d * 1.5), (-d, 0.0)), ((-d, 0.0), (0.0, d * 1.5))] {
                m.bar(Mat::Gold, at(p.0, p.1), at(q.0, q.1), 0.05, 0.015);
            }
        } else {
            gothic::statue(m, &kit_of(s), &inner, c, 0.34, z + 0.02, min(up - z - 0.3, 2.3));
        }
    }
}

/// A dressed shaft round a plain column that carries: eight sides on a
/// moulded base, two bands of metal and a cap that spreads under the floor.
pub fn casing(m: &mut Model, s: &Skin, at: V2, side: f64, z0: f64, z1: f64) {
    let r = side * 0.78;
    let h = z1 - z0;
    if h < 1.6 {
        return;
    }
    let cap = min(0.7, h * 0.18);
    m.el(Kind::Ornament, "dressed shaft");
    m.lathe(s.trim, at.x, at.y, &[(r * 1.4, z0), (r * 1.4, z0 + 0.24), (r * 1.2, z0 + 0.32), (r * 1.25, z0 + 0.4), (r, z0 + 0.5), (r, z1 - cap), (r * 1.12, z1 - cap * 0.85), (r * 1.2, z1 - cap * 0.5), (r * 1.5, z1 - cap * 0.2), (r * 1.5, z1)], 8, 0.0, TAU, 0);
    for z in [z0 + 0.54, z1 - cap - 0.1] {
        m.lathe(s.metal, at.x, at.y, &[(r, z), (r * 1.06, z + 0.01), (r * 1.06, z + 0.07), (r, z + 0.08)], 8, 0.0, TAU, 0);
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
    m.cube(Mat::Velvet, x - 0.7, c - 0.44, z + 0.4, x + 0.05, c + 0.44, z + 0.52);
    for t in [-1.0, 1.0] {
        let y = c + t * 0.52;
        m.cube(body, x - 0.72, y - 0.07, z + 0.4, x + 0.05, y + 0.07, z + 0.76);
        m.lathe(body, x - 0.7, y, &[(0.09, z), (0.07, z + 0.5), (0.1, z + 0.78), (0.0, z + 0.96)], 10, 0.0, TAU, 1);
    }
    m.cube(Mat::Velvet, x + 0.0, c - 0.42, z + 0.5, x + 0.08, c + 0.42, z + 1.9);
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
            if x < 1.2 || x + long > far - 0.8 || a.posts.iter().any(|p| p.x > x - 0.5 && p.x < x + long + 0.5 && p.y > a.aisle && p.y < a.w - a.aisle) || circle_bay(a, far).map_or(false, |c| c.0 == i) {
                continue;
            }
            for y in [off + room / 2.0, a.w - off - room / 2.0] {
                let fr = m.seat(x, y - 0.4, 0.014, 0);
                m.el(Kind::Furniture, "long table");
                dining(m, long, 0.8, &f, Look::Medieval, true, rng);
                decor::candelabra(m, long * 0.3, 0.4, 0.78, 3, s.metal);
                decor::food(m, long * 0.62, 0.4, 0.78, rng);
                decor::vessel(m, long * 0.48, 0.36, 0.78, 0.27, 2, Mat::Bronze);
                m.frame = fr;
            }
        }
    }
}

/// Tables down the length of a smaller hall, from the door to `far`.
fn long_tables(m: &mut Model, a: &Axes, s: &Skin, far: f64, rng: &mut Rng) {
    let f = feel(Look::Medieval);
    let rows: Vec<f64> = if a.w > 7.6 { vec![a.w * 0.3, a.w * 0.7] } else { vec![a.w / 2.0] };
    let n = max(0.0, ((far - 1.3) / 4.2).ceil()) as usize;
    if far < 3.6 {
        return;
    }
    let long = min((far - 1.3) / n as f64 - 0.7, 4.0);
    for i in 0..n {
        let x = 1.3 + (far - 1.3) * i as f64 / n as f64;
        for y in rows.iter() {
            let taken = |p: &V2| p.x > x - 0.5 && p.x < x + long + 0.5 && max(p.y - y, y - p.y) < 1.4;
            if a.posts.iter().any(taken) || a.doors.iter().any(|d| taken(&a.side(d.0).flat(d.1, 0.0))) {
                continue;
            }
            let fr = m.seat(x, y - 0.4, 0.014, 0);
            m.el(Kind::Furniture, "long table");
            dining(m, long, 0.8, &f, Look::Medieval, true, rng);
            decor::candelabra(m, long * 0.3, 0.4, 0.78, 3, s.metal);
            decor::food(m, long * 0.62, 0.4, 0.78, rng);
            decor::vessel(m, long * 0.48, 0.36, 0.78, 0.27, 2, Mat::Bronze);
            m.frame = fr;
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
        if a.bays > 3 && i % 2 == 0 || a.bays == 3 && i != 1 || x > far {
            continue;
        }
        chandelier(m, x, a.w / 2.0, a.h * 0.5, a.h - 0.4, r);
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

/// The rooms a household lives in: library, solar, bedchamber and kitchen.
/// They share one rule: a room is arranged round one warm place against the
/// quietest wall, the seats face it, the walls beside it are filled to the
/// ceiling, and a great rug holds it together. Returns false, having drawn
/// nothing, for a room of another kind or one too small.
pub fn state(m: &mut Model, g: &Great, rng: &mut Rng) -> bool {
    let (rw, rd) = (g.r[2] - g.r[0], g.r[3] - g.r[1]);
    let sort = match g.name {
        "library" | "study" => 0,
        "solar" | "great chamber" => 1,
        "bedchamber" => 2,
        "castle kitchen" => 3,
        "great hall" => 4,
        "long gallery" => 5,
        _ => return false,
    };
    // A long hall may be too narrow for a circle of seats, and is dressed all
    // the same.
    let narrow = min(rw, rd) < 4.3;
    if min(rw, rd) < [3.5, 3.3, 3.3, 4.3, 2.7, 2.7][sort] || g.h < 2.7 {
        return false;
    }
    // The quiet wall: no doors in it, no windows, and rather a short one.
    let on = |p: V2, s: usize| match s {
        0 => p.y < g.r[1] + 0.6,
        1 => p.x > g.r[2] - 0.6,
        2 => p.y > g.r[3] - 0.6,
        _ => p.x < g.r[0] + 0.6,
    };
    let mut best = (1.0e9, 1usize);
    for s in 0..4 {
        let long = if s % 2 == 0 { rw } else { rd };
        // A hall and a gallery are looked down from end to end.
        if sort >= 4 && long > min(rw, rd) + 0.01 {
            continue;
        }
        let c = [p2((g.r[0] + g.r[2]) / 2.0, g.r[1]), p2(g.r[2], (g.r[1] + g.r[3]) / 2.0), p2((g.r[0] + g.r[2]) / 2.0, g.r[3]), p2(g.r[0], (g.r[1] + g.r[3]) / 2.0)][s];
        let mut score = long * 0.3 + if g.air[s] { 5.0 } else { 0.0 };
        for (p, w) in g.doors.iter().filter(|d| on(d.0, s)) {
            // A door beside the hearth is worse the nearer it is.
            score += 4.0 + if dist2(*p, c) < 1.5 + w / 2.0 { 20.0 } else { 0.0 };
        }
        if score < best.0 {
            best = (score, s);
        }
    }
    // Without a quiet wall there is no hearth. A hall is furnished all the
    // same; the other rooms are built round theirs.
    let quiet = best.0 <= 19.0;
    if !quiet && sort > 0 && sort < 4 {
        return false;
    }
    let q = ((best.1 + 3) % 4) as u8;
    let o = [p2(g.r[0], g.r[1]), p2(g.r[2], g.r[1]), p2(g.r[2], g.r[3]), p2(g.r[0], g.r[3])][q as usize];
    let a = axes(g, q, o);
    // Piers that stand where people would sit leave no room for a circle.
    let (lx, ly, lr) = lounge_at(&a);
    let crowded = a.posts.iter().any(|p| dist2(*p, p2(lx, ly)) < lr + 0.6);
    if sort == 1 && crowded {
        return false;
    }
    let round = quiet && !narrow && !crowded;
    let was = (m.frame, m.tint);
    m.seat(o.x, o.y, g.z, q);
    m.tint = 0;
    let s = g.skin;
    cosy_floor(m, &a, &s, if narrow || sort == 4 && !round { 0 } else { sort });
    ceiling(m, &a, &s);
    panels(m, &a, &s, sort, rng);
    high_walls(m, &a, &s);
    let end = a.side(1);
    let c = a.w / 2.0;
    match sort {
        0 => {
            if quiet {
                hearth(m, &a, &s, &end, c, false, rng);
            }
            reading(m, &a, quiet, rng);
        }
        1 => {
            hearth(m, &a, &s, &end, c, false, rng);
            lounge(m, &a, &s, rng);
        }
        2 => bed_of_state(m, &a, &s),
        5 => {
            if quiet {
                hearth(m, &a, &s, &end, c, false, rng);
            }
            benches(m, &a, &s);
        }
        4 => {
            if quiet {
                hearth(m, &a, &s, &end, c, false, rng);
            }
            if round {
                lounge(m, &a, &s, rng);
            }
            long_tables(m, &a, &s, if round { lx - lr - 1.0 } else { a.l - 2.4 }, rng);
        }
        _ => {
            hearth(m, &a, &s, &end, c, true, rng);
            kitchen(m, &a, rng);
        }
    }
    // What people leave about: books by the seats, candles on the floor,
    // something green in a corner nobody walks through.
    let mut n = 0;
    for (u, v) in [(a.l - 0.5, 0.5), (a.l - 0.5, a.w - 0.5), (0.5, 0.5), (0.5, a.w - 0.5)] {
        // The corners beside a bed or a wall of books are taken.
        if sort == 2 && u > 1.0 || (sort == 0 || sort % 3 == 1) && u > 1.0 || a.doors.iter().any(|d| dist2(a.side(d.0).flat(d.1, 0.0), p2(u, v)) < 1.3) {
            continue;
        }
        n += 1;
        if n % 2 == 1 {
            m.el(Kind::Furniture, "plant");
            crate::furnish::plant(m, &feel(Look::Medieval), u, v, 0.014, rng.range(1.3, 1.9), rng.below(4) as u8);
        } else {
            books(m, u, v, 0.014, 7, rng);
            decor::candle(m, u + if u < 1.0 { 0.34 } else { -0.34 }, v, 0.014, 0.3, s.metal);
        }
    }
    // Rings of candles down the middle, above everybody's head.
    if a.h > 2.95 {
        let r = limit(min(a.l, a.w) * 0.1, 0.4, 0.62);
        let n = max(1.0, (a.l / max(a.w, 5.0) + 0.3).floor()) as usize;
        for i in 0..n {
            ring_light(m, a.l * (i as f64 + 0.5) / n as f64, c, limit(a.h - 0.95, 2.25, 3.6), a.h, r);
        }
    }
    m.frame = was.0;
    m.tint = was.1;
    true
}

/// A heap of books that somebody means to put back.
fn books(m: &mut Model, x: f64, y: f64, z: f64, n: usize, rng: &mut Rng) {
    m.el(Kind::Furniture, "books");
    let was = m.tint;
    let mut z = z;
    for _ in 0..n {
        let (w, d, h) = (rng.range(0.11, 0.17), rng.range(0.08, 0.12), rng.range(0.03, 0.06));
        let t = rng.range(-0.5, 0.5);
        let q = |u: f64, v: f64| p2(x + u * cos(t) - v * sin(t), y + u * sin(t) + v * cos(t));
        m.tint = -(8 + rng.below(30) as i8);
        let mat = [Mat::Leather, Mat::RedPaint, Mat::SignBlue, Mat::GlazedTile, Mat::Leather][rng.below(5)];
        m.prism(mat, &vec![q(-w, -d), q(w, -d), q(w, d), q(-w, d)], z, z + h);
        m.tint = 20;
        m.prism(Mat::Linen, &vec![q(-w + 0.01, -d - 0.002), q(w - 0.01, -d - 0.002), q(w - 0.01, d - 0.02), q(-w + 0.01, d - 0.02)], z + 0.006, z + h - 0.006);
        z += h;
    }
    m.tint = was;
}

/// A cushion that leans or lies, plump in the middle.
fn cushion(m: &mut Model, mat: Mat, x: f64, y: f64, z: f64, r: f64) {
    m.lathe(mat, x, y, &[(0.0, z), (r * 0.8, z + r * 0.14), (r, z + r * 0.42), (r * 0.78, z + r * 0.76), (0.0, z + r * 0.9)], 9, 0.0, TAU, 1);
}

/// What fills the sides of a great room: every bay has a place of its own
/// against the wall, and no two that stand side by side are the same kind.
fn life(m: &mut Model, a: &Axes, s: &Skin, far: f64, fire: Option<(usize, usize)>, rng: &mut Rng) {
    let f = feel(Look::Medieval);
    let deep = if a.aisle > 1.1 { min(a.aisle - 0.35, 1.1) } else { 0.5 };
    let mut kind = rng.below(6);
    for side in [0usize, 2] {
        let l = a.side(side);
        for i in 0..a.bays {
            let x = (i as f64 + 0.5) * a.bay();
            let u = if side == 0 { x } else { a.l - x };
            if x > far - 0.6 || a.blocked(side, u, 1.2) {
                continue;
            }
            if fire == Some((side, i)) {
                // Two deep seats and a stool before the fire, on a rug.
                let c = l.flat(u, -a.aisle - 0.2);
                if a.aisle > 1.5 {
                    m.el(Kind::Furniture, "rug");
                    m.tint = -20;
                    m.block(Mat::Carpet, &l, u - 1.3, u + 1.3, -a.aisle - 0.3, -1.05, 0.017, 0.028);
                    m.tint = 0;
                    m.block(Mat::Gold, &l, u - 1.2, u + 1.2, -a.aisle - 0.22, -a.aisle - 0.18, 0.028, 0.03);
                    m.block(Mat::Gold, &l, u - 1.2, u + 1.2, -1.16, -1.12, 0.028, 0.03);
                    m.lathe(Mat::Leather, c.x, c.y, &[(0.0, 0.03), (0.24, 0.05), (0.28, 0.26), (0.2, 0.4), (0.0, 0.42)], 12, 0.0, TAU, 1);
                }
                for t in [-1.0, 1.0] {
                    let p = l.flat(u + t * min(a.bay() * 0.44, 1.75), -0.42);
                    books(m, p.x, p.y, 0.014, 5, rng);
                }
                continue;
            }
            kind = (kind + 1 + rng.below(4)) % 6;
            let p = |x: f64, v: f64| l.flat(u + x, -v);
            let half = min(a.bay() * 0.3, 1.05);
            match kind {
                0 | 1 => {
                    // A bench with cushions, a throw and something to read.
                    m.el(Kind::Furniture, "cushioned bench");
                    m.block(Mat::DarkTimber, &l, u - half, u + half, -0.6, -0.2, 0.36, 0.42);
                    for t in [-0.9, 0.0, 0.9] {
                        m.block(Mat::DarkTimber, &l, u + t * half - 0.05, u + t * half + 0.05, -0.58, -0.22, 0.012, 0.36);
                    }
                    m.tint = -20;
                    m.block(if kind == 0 { s.cloth } else { Mat::Leather }, &l, u - half + 0.02, u + half - 0.02, -0.59, -0.21, 0.42, 0.51);
                    let n = 3 + rng.below(3);
                    for j in 0..n {
                        let c = p(lerp(-half + 0.2, half - 0.2, j as f64 / (n - 1) as f64), 0.33);
                        m.tint = -(4 + rng.below(20) as i8);
                        cushion(m, [s.cloth, Mat::Gold, Mat::SignBlue, Mat::Linen, Mat::Leather][rng.below(5)], c.x, c.y, 0.51, rng.range(0.15, 0.21));
                    }
                    m.tint = 0;
                    let c = p(half + 0.22, 0.42);
                    books(m, c.x, c.y, 0.014, 6, rng);
                    decor::candle(m, c.x, c.y, 0.3, 0.16, s.metal);
                }
                2 => {
                    // A chest under a candlestick, with the plate on it.
                    let c = p(0.0, 0.5);
                    let d = l.flat(u + 1.0, 0.0);
                    let o = l.flat(u, 0.0);
                    let along_x = max(d.x - o.x, o.x - d.x) > 0.5;
                    let (hx, hy) = if along_x { (0.62, 0.27) } else { (0.27, 0.62) };
                    m.el(Kind::Furniture, "chest");
                    m.cube(Mat::DarkTimber, c.x - hx, c.y - hy, 0.03, c.x + hx, c.y + hy, 0.56);
                    m.cube(Mat::Oak, c.x - hx - 0.02, c.y - hy - 0.02, 0.56, c.x + hx + 0.02, c.y + hy + 0.02, 0.62);
                    for t in [-0.7, 0.0, 0.7] {
                        let (bx, by) = if along_x { (c.x + t * hx, c.y) } else { (c.x, c.y + t * hy) };
                        let (wx, wy) = if along_x { (0.03, hy + 0.03) } else { (hx + 0.03, 0.03) };
                        m.cube(s.metal, bx - wx, by - wy, 0.04, bx + wx, by + wy, 0.63);
                    }
                    decor::candelabra(m, c.x, c.y, 0.63, 5, s.metal);
                    for j in 0..4 {
                        let q = p(-0.48 + 0.32 * j as f64, 0.42);
                        decor::vessel(m, q.x, q.y, 0.63, rng.range(0.14, 0.28), rng.below(6) as u8, if j % 2 == 0 { Mat::Gold } else { Mat::GlazedTile });
                    }
                }
                3 => {
                    // Something green, with smaller pots round it.
                    m.el(Kind::Furniture, "plants");
                    let c = p(0.0, 0.5);
                    crate::furnish::plant(m, &f, c.x, c.y, 0.014, rng.range(1.7, 2.3), rng.below(4) as u8);
                    for t in [-0.62, 0.58] {
                        let c = p(t, 0.42);
                        crate::furnish::plant(m, &f, c.x, c.y, 0.014, rng.range(0.6, 1.0), rng.below(4) as u8);
                    }
                    let c = p(0.3, 0.88);
                    decor::candle(m, c.x, c.y, 0.014, 0.24, s.metal);
                }
                4 => {
                    // An open cabinet of glasses, jugs and bottles.
                    m.el(Kind::Furniture, "bottle cabinet");
                    let high = 2.15;
                    m.block(Mat::DarkTimber, &l, u - half, u + half, -0.24, -0.2, 0.012, high);
                    for t in [-1.0, 0.0, 1.0] {
                        m.block(Mat::DarkTimber, &l, u + t * (half - 0.03) - 0.03, u + t * (half - 0.03) + 0.03, -0.58, -0.2, 0.012, high);
                    }
                    m.block(Mat::DarkTimber, &l, u - half - 0.05, u + half + 0.05, -0.63, -0.19, high, high + 0.09);
                    m.block(s.metal, &l, u - half - 0.05, u + half + 0.05, -0.64, -0.63, high + 0.02, high + 0.05);
                    for j in 0..5 {
                        let z = 0.12 + j as f64 * 0.4;
                        m.block(Mat::Oak, &l, u - half + 0.02, u + half - 0.02, -0.57, -0.24, z, z + 0.03);
                        let n = (half * 2.0 / 0.17) as usize;
                        for t in 0..n {
                            if rng.chance(0.16) {
                                continue;
                            }
                            let q = p(lerp(-half + 0.12, half - 0.12, t as f64 / (n - 1) as f64), rng.range(0.34, 0.46));
                            m.tint = -(rng.below(34) as i8);
                            decor::vessel(m, q.x, q.y, z + 0.03, rng.range(0.16, 0.29), [2, 2, 3, 0, 4][rng.below(5)], [Mat::GlazedTile, Mat::Bronze, Mat::SignBlue, Mat::Ceramic, Mat::Gold][rng.below(5)]);
                        }
                    }
                    m.tint = 0;
                    let q = p(0.0, 0.4);
                    decor::candle(m, q.x, q.y, high + 0.09, 0.2, s.metal);
                }
                _ => {
                    // A suit of armour on its stand.
                    if deep < 0.6 && a.aisle < 0.9 {
                        continue;
                    }
                    m.el(Kind::Furniture, "armour");
                    let c = p(0.0, 0.52);
                    m.lathe(Mat::DarkTimber, c.x, c.y, &[(0.34, 0.012), (0.34, 0.1), (0.28, 0.14), (0.0, 0.14)], 8, 0.0, TAU, 1);
                    for t in [-0.12, 0.12] {
                        let q = p(t, 0.52);
                        m.lathe(Mat::Steel, q.x, q.y, &[(0.07, 0.14), (0.055, 0.3), (0.075, 0.55), (0.09, 0.64), (0.075, 0.7), (0.1, 0.98)], 10, 0.0, TAU, 1);
                    }
                    m.lathe(Mat::Steel, c.x, c.y, &[(0.24, 0.92), (0.17, 1.12), (0.23, 1.38), (0.2, 1.54), (0.07, 1.6), (0.07, 1.64)], 14, 0.0, TAU, 1);
                    m.lathe(Mat::Steel, c.x, c.y, &[(0.09, 1.62), (0.125, 1.72), (0.115, 1.86), (0.05, 1.95), (0.0, 1.98)], 12, 0.0, TAU, 1);
                    m.lathe(s.cloth, c.x, c.y, &[(0.02, 1.95), (0.06, 2.08), (0.0, 2.24)], 8, 0.0, TAU, 1);
                    for t in [-1.0, 1.0] {
                        let q = p(t * 0.27, 0.52);
                        m.dome(Mat::Steel, q.x, q.y, 1.4, 0.12, 0.0, 10);
                        let (h, g) = (l.at(u + t * 0.29, -0.52, 1.42), l.at(u + t * 0.31, -0.62, 0.98));
                        m.bar(Mat::Steel, h, g, 0.1, 0.1);
                    }
                    m.bar(Mat::DarkTimber, l.at(u + 0.42, -0.66, 0.014), l.at(u + 0.42, -0.62, 2.5), 0.035, 0.035);
                    m.bar(Mat::Steel, l.at(u + 0.42, -0.62, 2.45), l.at(u + 0.42, -0.62, 2.78), 0.07, 0.02);
                }
            }
        }
    }
}

/// A ring of candles that hangs close under a low ceiling.
fn ring_light(m: &mut Model, x: f64, y: f64, z: f64, top: f64, r: f64) {
    m.el(Kind::Furniture, "chandelier");
    m.tube(Mat::DarkMetal, x, y, r - 0.05, r, z, z + 0.07, 20, 0.0, TAU);
    for i in 0..8 {
        let t = i as f64 / 8.0 * TAU;
        let (u, v) = (x + (r - 0.025) * cos(t), y + (r - 0.025) * sin(t));
        decor::candle(m, u, v, z + 0.07, 0.16, Mat::DarkMetal);
        if i % 2 == 0 {
            m.bar(Mat::DarkMetal, p3(u, v, z + 0.07), p3(x, y, top - 0.2), 0.018, 0.018);
        }
    }
    m.drum(Mat::DarkMetal, x, y, 0.018, top - 0.22, top, 6);
}

/// Boards or flags, a border, and the rug that holds the room together.
fn cosy_floor(m: &mut Model, a: &Axes, s: &Skin, sort: usize) {
    m.el(Kind::Slab, "laid floor");
    if sort == 3 {
        m.cube(Mat::FloorStone, 0.0, 0.0, 0.0, a.l, a.w, 0.012);
        return;
    }
    m.cube(Mat::FloorWood, 0.0, 0.0, 0.0, a.l, a.w, 0.012);
    for (d, t, mat) in [(0.28, 0.1, Mat::DarkTimber), (0.42, 0.025, s.metal)] {
        m.cube(mat, d, d, 0.012, a.l - d, d + t, 0.015);
        m.cube(mat, d, a.w - d - t, 0.012, a.l - d, a.w - d, 0.015);
        m.cube(mat, d, d, 0.012, d + t, a.w - d, 0.015);
        m.cube(mat, a.l - d - t, d, 0.012, a.l - d, a.w - d, 0.015);
    }
    m.el(Kind::Furniture, "rug");
    let was = m.tint;
    let z = 0.016;
    if sort % 3 == 1 {
        // A round one, ring in ring, for a room that sits in a circle.
        let (x, y, r) = lounge_at(a);
        round_rug(m, s, x, y, r, z);
    } else {
        let (x0, x1) = (a.l * 0.16, a.l * 0.84);
        let (y0, y1) = (a.w * 0.2, a.w * 0.8);
        for (d, mat, tint, up) in [(0.0, s.cloth, -10, 0.0), (0.1, Mat::Gold, 0, 0.012), (0.12, Mat::Carpet, 0, 0.014)] {
            m.tint = tint;
            m.cube(mat, x0 + d, y0 + d, z + up, x1 - d, y1 - d, z + up + if d < 0.01 { 0.012 } else { 0.002 });
        }
    }
    m.tint = was;
}

/// Deep moulded beams both ways, with a gilded boss where they cross.
fn ceiling(m: &mut Model, a: &Axes, s: &Skin) {
    m.el(Kind::Beam, "coffered ceiling");
    let (n, k) = (max(2.0, (a.l / 1.5 + 0.5).floor()) as usize, max(2.0, (a.w / 1.5 + 0.5).floor()) as usize);
    let (z, top) = (a.h - 0.24, a.h);
    for i in 0..n + 1 {
        let x = limit(a.l * i as f64 / n as f64, 0.1, a.l - 0.1);
        m.cube(Mat::DarkTimber, x - 0.1, 0.0, z, x + 0.1, a.w, top);
        m.cube(Mat::DarkTimber, x - 0.055, 0.0, z - 0.05, x + 0.055, a.w, z);
    }
    for j in 0..k + 1 {
        let y = limit(a.w * j as f64 / k as f64, 0.1, a.w - 0.1);
        m.cube(Mat::DarkTimber, 0.0, y - 0.09, z + 0.03, a.l, y + 0.09, top);
    }
    for i in 1..n {
        for j in 1..k {
            let (x, y) = (a.l * i as f64 / n as f64, a.w * j as f64 / k as f64);
            m.lathe(s.metal, x, y, &[(0.0, z - 0.16), (0.07, z - 0.12), (0.12, z - 0.05), (0.1, z)], 8, 0.0, TAU, 1);
        }
    }
}

/// Every wall, between its doors and windows: books to the ceiling in a
/// library and beside the fire of a solar, panels and hangings elsewhere.
fn panels(m: &mut Model, a: &Axes, s: &Skin, sort: usize, rng: &mut Rng) {
    for side in 0..4 {
        let l = a.side(side);
        // Free lengths between the doors, the corners and the hearth.
        let mut cuts: Vec<(f64, f64)> = a.doors.iter().filter(|d| d.0 == side).map(|d| (d.1 - d.2 / 2.0 - 0.25, d.1 + d.2 / 2.0 + 0.25)).collect();
        if side == 1 {
            let half = if sort == 2 { 1.6 } else { 1.75 };
            cuts.push((l.l / 2.0 - half, l.l / 2.0 + half));
        }
        for q in a.panes.iter().filter(|q| q.0 == side) {
            let (u0, u1) = (q.1 - q.2 / 2.0, q.1 + q.2 / 2.0);
            cuts.push((u0 - 0.12, u1 + 0.12));
            // Panels under the sill, where there is wall enough for them.
            if q.3 > 0.6 && sort != 3 && !a.blocked(side, q.1, q.2 / 2.0) {
                dado(m, &l, max(u0 - 0.12, 0.05), min(u1 + 0.12, l.l - 0.05), min(q.3 - 0.08, 1.25));
            }
        }
        cuts.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
        let margin = if side % 2 == 1 { 0.05 } else { 0.5 };
        let mut u = margin;
        let mut free = Vec::new();
        for (p, q) in cuts {
            if p - u > 0.7 {
                free.push((u, p));
            }
            u = max(u, q);
        }
        if l.l - margin - u > 0.7 {
            free.push((u, l.l - margin));
        }
        for (u0, u1) in free {
            match sort {
                0 => bookcase(m, a, s, &l, u0, u1, rng),
                1 if side == 1 => bookcase(m, a, s, &l, u0, u1, rng),
                3 => larder(m, a, &l, u0, u1, rng),
                _ => wainscot(m, a, s, &l, u0, u1, rng),
            }
        }
    }
}

/// Shelves the height of the wall, in arched bays between small columns.
fn bookcase(m: &mut Model, a: &Axes, s: &Skin, l: &Line, u0: f64, u1: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "bookcase");
    let high = a.h - 0.32;
    let n = max(1.0, ((u1 - u0) / 1.15 + 0.4).floor()) as usize;
    let w = (u1 - u0) / n as f64;
    let d = 0.38;
    let wood = Mat::DarkTimber;
    m.block(wood, l, u0, u1, -0.03, -0.005, 0.012, high);
    m.block(wood, l, u0, u1, -d - 0.05, -0.005, 0.012, 0.14);
    m.block(wood, l, u0, u1, -d - 0.05, -0.005, high - 0.08, high + 0.06);
    m.block(s.metal, l, u0, u1, -d - 0.06, -d - 0.05, high - 0.03, high);
    for i in 0..n + 1 {
        let u = limit(u0 + w * i as f64, u0 + 0.035, u1 - 0.035);
        m.block(wood, l, u - 0.035, u + 0.035, -d, -0.03, 0.14, high - 0.08);
        let p = l.flat(u, -d - 0.005);
        m.lathe(wood, p.x, p.y, &[(0.055, 0.14), (0.055, 0.24), (0.034, 0.3), (0.034, high - 0.4), (0.06, high - 0.3), (0.06, high - 0.2)], 8, 0.0, TAU, 1);
    }
    let shelf = 0.36;
    let rows = max(3.0, ((high - 0.55) / shelf).floor()) as usize;
    let back = along(l.flat(l.l, 0.0), l.flat(0.0, 0.0));
    for i in 0..n {
        let (p, q) = (u0 + w * i as f64 + 0.05, u0 + w * (i + 1) as f64 - 0.05);
        gothic::rib(m, wood, &back, l.l - q, l.l - p, high - 0.42, if s.round { (q - p) / 2.0 } else { (q - p) * 0.9 }, d - 0.02, 0.05, 8);
        for k in 0..rows {
            let z = 0.14 + k as f64 * shelf;
            m.block(wood, l, p, q, -d + 0.02, -0.03, z, z + 0.025);
            if rng.chance(0.14) {
                // A curiosity instead of books.
                let c = l.flat((p + q) / 2.0, -0.2);
                decor::vessel(m, c.x, c.y, z + 0.025, 0.24, rng.below(6) as u8, if rng.chance(0.5) { s.metal } else { Mat::GlazedTile });
                continue;
            }
            let mut u = p + 0.01;
            let stop = q - if rng.chance(0.3) { rng.range(0.15, 0.4) } else { 0.02 };
            while u < stop {
                let t = rng.range(0.035, 0.085);
                let high = rng.range(0.2, 0.31);
                let mat = [Mat::Books, Mat::Leather, Mat::RedPaint, Mat::SignBlue, Mat::GlazedTile, Mat::Books][rng.below(6)];
                m.tint = -(10 + rng.below(28) as i8);
                m.block(mat, l, u, min(u + t - 0.004, stop), -d + 0.07 + rng.range(0.0, 0.03), -0.06, z + 0.025, z + 0.025 + high);
                u += t;
            }
            m.tint = 0;
        }
    }
    // A ladder on a rail, where the wall is long enough to need one.
    if n > 2 {
        let u = lerp(u0, u1, 0.62);
        let at = |x: f64, t: f64| l.at(u + x, lerp(-d - 0.62, -d - 0.08, t), lerp(0.02, high - 0.35, t));
        for x in [-0.22, 0.22] {
            m.bar(Mat::Oak, at(x, 0.0), at(x, 1.0), 0.04, 0.06);
        }
        let k = ((high - 0.4) / 0.3) as usize;
        for i in 1..k {
            m.bar(Mat::Oak, at(-0.22, i as f64 / k as f64), at(0.22, i as f64 / k as f64), 0.035, 0.035);
        }
        m.bar(s.metal, l.at(u0, -d - 0.08, high - 0.33), l.at(u1, -d - 0.08, high - 0.33), 0.03, 0.03);
    }
}

/// Oak panels along the foot of a wall.
fn dado(m: &mut Model, l: &Line, u0: f64, u1: f64, high: f64) {
    m.el(Kind::Ornament, "wainscot");
    m.block(Mat::DarkTimber, l, u0, u1, -0.04, -0.005, 0.012, high);
    m.block(Mat::DarkTimber, l, u0, u1, -0.1, -0.005, high, high + 0.05);
    let n = max(1.0, ((u1 - u0) / 0.55).floor()) as usize;
    let w = (u1 - u0) / n as f64;
    for i in 0..n {
        let (p, q) = (u0 + w * i as f64, u0 + w * (i + 1) as f64);
        for (x0, x1, z0, z1) in [(p, p + 0.05, 0.012, high), (q - 0.05, q, 0.012, high), (p, q, 0.012, 0.18), (p, q, high - 0.1, high)] {
            m.block(Mat::DarkTimber, l, x0, x1, -0.07, -0.04, z0, z1);
        }
        if high > 1.0 {
            m.block(Mat::DarkTimber, l, p, q, -0.07, -0.04, 0.72, 0.79);
        }
    }
}

/// Oak panels to shoulder height, and a woven hanging over them.
fn wainscot(m: &mut Model, a: &Axes, s: &Skin, l: &Line, u0: f64, u1: f64, rng: &mut Rng) {
    let high = 1.25;
    dado(m, l, u0, u1, high);
    // A hanging in every bay of a long wall, and a painting between two.
    let count = max(1.0, ((u1 - u0) / 3.6 + 0.3).floor()) as usize;
    for bay in 0..count {
        let p0 = lerp(u0, u1, bay as f64 / count as f64);
        let p1 = lerp(u0, u1, (bay + 1) as f64 / count as f64);
        decor::torch(m, l, p0 + 0.22, 1.55);
        let long = p1 - p0;
        if bay % 2 == 1 {
            let top = min(a.h - 0.5, 3.4);
            if top - high > 1.0 {
                let inner = along(l.flat(l.l, 0.0), l.flat(0.0, 0.0));
                painting(m, s, &inner, l.l - (p0 + p1) / 2.0, min(long * 0.6, 2.4), high + 0.3, top, rng.below(40));
            }
            continue;
        }
        let (z0, z1) = (high + 0.22, min(a.h - 0.5, 4.4));
        if long > 1.6 && z1 - z0 > 0.7 {
            let half = min(long * 0.36, 1.5);
            let c = (p0 + p1) / 2.0;
            m.el(Kind::Ornament, "tapestry");
            m.bar(s.metal, l.at(c - half - 0.12, -0.07, z1 + 0.04), l.at(c + half + 0.12, -0.07, z1 + 0.04), 0.03, 0.03);
            m.tint = -20;
            m.block(s.cloth, l, c - half, c + half, -0.05, -0.03, z0, z1);
            m.tint = 0;
            for (d, t) in [(0.07, 0.025), (0.14, 0.012)] {
                for (x0, x1, y0, y1) in [(c - half + d, c + half - d, z0 + d, z0 + d + t), (c - half + d, c + half - d, z1 - d - t, z1 - d), (c - half + d, c - half + d + t, z0 + d, z1 - d), (c + half - d - t, c + half - d, z0 + d, z1 - d)] {
                    m.block(Mat::Gold, l, x0, x1, -0.055, -0.05, y0, y1);
                }
            }
            // A tree with gold leaves, which no two rooms grow alike.
            let foot = z0 + 0.24;
            let tall = z1 - z0 - 0.5;
            let p = |x: f64, z: f64| l.at(c + x, -0.058, foot + z);
            m.bar(Mat::Gold, p(0.0, 0.0), p(0.0, tall * 0.85), 0.035, 0.012);
            for k in 0..7 {
                let z = tall * (0.25 + 0.1 * k as f64);
                let t = if k % 2 == 0 { 1.0 } else { -1.0 };
                let reach = t * rng.range(0.35, 0.8) * (half - 0.25);
                let up = rng.range(0.08, 0.2) * tall;
                m.bar(Mat::Gold, p(0.0, z), p(reach, min(z + up, tall)), 0.022, 0.01);
                for j in 1..4 {
                    let f = j as f64 / 3.0;
                    let (x, y) = (reach * f, min(z + up * f, tall));
                    m.bar(if (j + k) % 2 == 0 { Mat::Gold } else { Mat::Leaf }, p(x - 0.05, y + 0.03), p(x + 0.05, y + 0.09), 0.07, 0.01);
                }
            }
        }
    }
}

/// The walls of a small room that is tall: a moulded band over the hangings,
/// and above it an arcade of blind arches with a banner in every second one.
fn high_walls(m: &mut Model, a: &Axes, s: &Skin) {
    let z = 4.75;
    if a.h < z + 2.2 {
        return;
    }
    let top = a.h - 0.55;
    for side in 0..4 {
        // Windows have the walls that look at open air, the hood has its own.
        if a.air[side] || side == 1 {
            continue;
        }
        let l = a.side(side);
        let inner = along(l.flat(l.l, 0.0), l.flat(0.0, 0.0));
        m.el(Kind::Ornament, "string course");
        m.block(s.trim, &inner, 0.0, l.l, 0.0, 0.14, z, z + 0.16);
        m.block(s.trim, &inner, 0.0, l.l, 0.0, 0.09, z - 0.08, z);
        m.block(s.metal, &inner, 0.0, l.l, 0.0, 0.15, z + 0.05, z + 0.08);
        let n = max(1.0, (l.l / 2.4 + 0.4).floor()) as usize;
        let b = l.l / n as f64;
        let w = b - 0.42;
        let r = if s.round { w / 2.0 } else { w * 0.9 };
        let spring = top - lancet_rise(w, r) - 0.1;
        if spring < z + 0.7 {
            continue;
        }
        for i in 0..n + 1 {
            let u = limit(i as f64 * b, 0.13, l.l - 0.13);
            m.el(Kind::Ornament, "wall shaft");
            m.block(s.trim, &inner, u - 0.13, u + 0.13, 0.0, 0.12, z + 0.16, spring);
            m.block(s.metal, &inner, u - 0.17, u + 0.17, 0.0, 0.17, spring, spring + 0.05);
            m.block(s.trim, &inner, u - 0.2, u + 0.2, 0.0, 0.2, spring + 0.05, spring + 0.2);
            // A bracket carries it, over the heads of the people.
            m.block(s.trim, &inner, u - 0.13, u + 0.13, 0.0, 0.2, z - 0.3, z - 0.08);
            m.block(s.trim, &inner, u - 0.09, u + 0.09, 0.0, 0.12, z - 0.5, z - 0.3);
        }
        for i in 0..n {
            let c = (i as f64 + 0.5) * b;
            m.el(Kind::Ornament, "blind arch");
            gothic::rib(m, s.trim, &inner, c - w / 2.0, c + w / 2.0, spring + 0.1, r, 0.14, 0.16, 12);
            if i % 2 == 1 {
                continue;
            }
            m.el(Kind::Ornament, "banner");
            let (h, up) = (w * 0.34, spring - 0.05);
            let foot = max(z + 0.5, up - 3.0);
            m.bar(s.metal, inner.at(c - h - 0.1, 0.12, up), inner.at(c + h + 0.1, 0.12, up), 0.04, 0.04);
            m.tint = -14;
            m.block(s.cloth, &inner, c - h, c + h, 0.06, 0.08, foot, up);
            m.tint = 0;
            for t in [-1.0, 1.0] {
                m.block(Mat::Gold, &inner, c + t * h * 0.86 - 0.015, c + t * h * 0.86 + 0.015, 0.08, 0.085, foot, up);
            }
            let (q, mid) = (h * 0.55, (foot + up) / 2.0);
            for k in 0..4 {
                let (d, e) = (k as f64 * PI / 2.0, (k + 1) as f64 * PI / 2.0);
                m.bar(Mat::Gold, inner.at(c + q * cos(d), 0.09, mid + q * 1.3 * sin(d)), inner.at(c + q * cos(e), 0.09, mid + q * 1.3 * sin(e)), 0.035, 0.012);
            }
        }
    }
}

/// Shelves of crocks over a stone bench with barrels under it.
fn larder(m: &mut Model, a: &Axes, l: &Line, u0: f64, u1: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "kitchen dresser");
    let d = 0.56;
    m.block(Mat::Oak, l, u0, u1, -d - 0.04, -0.01, 0.86, 0.93);
    let n = max(1.0, ((u1 - u0) / 0.9).floor()) as usize;
    let w = (u1 - u0) / n as f64;
    for i in 0..n + 1 {
        let u = limit(u0 + w * i as f64, u0 + 0.05, u1 - 0.05);
        m.block(Mat::DarkTimber, l, u - 0.05, u + 0.05, -d, -0.01, 0.012, 0.86);
        m.block(Mat::DarkTimber, l, u - 0.04, u + 0.04, -0.26, -0.01, 0.93, min(a.h - 0.5, 2.25));
    }
    for z in [1.35, 1.72, 2.08] {
        if z > a.h - 0.5 {
            continue;
        }
        m.block(Mat::DarkTimber, l, u0, u1, -0.28, -0.01, z, z + 0.03);
        let k = ((u1 - u0) / 0.24) as usize;
        for i in 0..k {
            if rng.chance(0.2) {
                continue;
            }
            let p = l.flat(u0 + (i as f64 + 0.5) * (u1 - u0) / k as f64, -0.15);
            decor::vessel(m, p.x, p.y, z + 0.03, rng.range(0.12, 0.25), rng.below(6) as u8, [Mat::ClayTile, Mat::Bronze, Mat::GlazedTile, Mat::Ceramic][rng.below(4)]);
        }
    }
    for i in 0..n {
        let u = u0 + w * (i as f64 + 0.5);
        let p = l.flat(u, -0.3);
        if i % 2 == 0 {
            m.lathe(Mat::Oak, p.x, p.y, &[(0.2, 0.012), (0.26, 0.38), (0.2, 0.74)], 14, 0.0, TAU, 1);
            for z in [0.16, 0.56] {
                m.lathe(Mat::DarkMetal, p.x, p.y, &[(0.25, z), (0.258, z + 0.05)], 14, 0.0, TAU, 1);
            }
        } else {
            for (x, r) in [(-0.13, 0.17), (0.15, 0.15)] {
                let c = l.flat(u + x, -0.3);
                m.lathe(Mat::Linen, c.x, c.y, &[(r * 0.8, 0.012), (r * 1.15, 0.2), (r * 0.9, 0.42), (r * 0.3, 0.52), (r * 0.6, 0.6)], 10, 0.0, TAU, 1);
            }
        }
        decor::food(m, l.flat(u, -0.34).x, l.flat(u, -0.34).y, 0.93, rng);
    }
}

/// The warm place: a carved stone hearth, wide enough to cook in a kitchen.
fn hearth(m: &mut Model, a: &Axes, s: &Skin, l: &Line, u: f64, cook: bool, rng: &mut Rng) {
    m.el(Kind::Furniture, "fireplace");
    let (w, d, high) = if cook { (1.2, 0.8, 1.6) } else { (0.85, 0.5, 1.25) };
    m.block(Mat::Slate, l, u - w, u + w, -0.06, -0.005, 0.012, high);
    m.block(s.trim, l, u - w - 0.4, u + w + 0.4, -d - 0.35, -0.005, 0.012, 0.07);
    for t in [-1.0, 1.0] {
        let c = u + t * (w + 0.14);
        m.block(s.trim, l, c - 0.16, c + 0.16, -d, -0.005, 0.07, high);
        let p = l.flat(c, -d - 0.02);
        m.lathe(s.trim, p.x, p.y, &[(0.12, 0.07), (0.12, 0.17), (0.075, 0.25), (0.07, high - 0.25), (0.12, high - 0.12), (0.13, high)], 12, 0.0, TAU, 1);
    }
    m.block(s.trim, l, u - w - 0.36, u + w + 0.36, -d - 0.1, -0.005, high, high + 0.24);
    m.block(s.metal, l, u - w - 0.36, u + w + 0.36, -d - 0.112, -d - 0.1, high + 0.09, high + 0.13);
    m.block(s.trim, l, u - w - 0.44, u + w + 0.44, -d - 0.18, -0.005, high + 0.24, high + 0.32);
    let q = |x: f64, v: f64, z: f64| l.at(u + x, v, z);
    let z = high + 0.32;
    m.hexa(s.wall, [
        q(-w - 0.2, -0.005, z), q(w + 0.2, -0.005, z), q(w + 0.2, -d, z), q(-w - 0.2, -d, z),
        q(-w * 0.62, -0.005, a.h - 0.02), q(w * 0.62, -0.005, a.h - 0.02), q(w * 0.62, -d * 0.6, a.h - 0.02), q(-w * 0.62, -d * 0.6, a.h - 0.02),
    ]);
    for i in 0..4 {
        let x = lerp(-w * 0.5, w * 0.5, i as f64 / 3.0);
        m.bar(Mat::DarkTimber, q(x - 0.24, -d * 0.4, 0.15), q(x + 0.24, -d * 0.55, 0.22), 0.11, 0.11);
    }
    for i in 0..7 {
        let p = l.flat(u + lerp(-w * 0.55, w * 0.55, i as f64 / 6.0), -d * 0.48);
        let f = rng.range(0.25, if cook { 0.45 } else { 0.6 });
        m.lathe(Mat::AmberLight, p.x, p.y, &[(0.0, 0.2), (0.08, 0.3), (0.045, 0.22 + f * 0.6), (0.0, 0.22 + f)], 7, 0.0, TAU, 1);
    }
    if cook {
        // A crane with two cauldrons over the fire.
        m.el(Kind::Furniture, "cauldron");
        m.bar(Mat::DarkMetal, q(-w + 0.1, -d * 0.5, 1.42), q(w - 0.1, -d * 0.5, 1.42), 0.05, 0.05);
        for x in [-0.45, 0.45] {
            let p = l.flat(u + x, -d * 0.5);
            m.bar(Mat::DarkMetal, q(x, -d * 0.5, 1.12), q(x, -d * 0.5, 1.42), 0.02, 0.02);
            m.lathe(Mat::DarkMetal, p.x, p.y, &[(0.0, 0.76), (0.18, 0.8), (0.25, 0.94), (0.21, 1.1), (0.24, 1.12)], 14, 0.0, TAU, 1);
        }
    } else {
        for x in [-0.8, -0.35, 0.35, 0.8] {
            let p = l.flat(u + x * w, -d * 0.6);
            decor::candle(m, p.x, p.y, high + 0.32, 0.2, s.metal);
        }
    }
}

fn reading(m: &mut Model, a: &Axes, fire: bool, rng: &mut Rng) {
    let f = feel(Look::Medieval);
    let c = a.w / 2.0;
    // Two chairs by the fire, and the long table behind them.
    if fire {
        for t in [-1.0, 1.0] {
            big_chair(m, a.l - 2.1, c + t * 1.0, 0.03);
        }
    }
    let long = min(a.l * 0.42, 3.2);
    // One table in a small room, and a row of them down a long one.
    let far = a.l - if fire { 3.0 } else { 1.1 };
    let count = max(1.0, ((far - 1.1 + 1.6) / (long + 1.6)).floor()) as usize;
    for i in 0..count {
        if a.l <= 5.4 {
            break;
        }
        let x = if count == 1 { max(1.1, a.l * 0.4 - long / 2.0) } else { 1.1 + (far - 1.1 - long) * i as f64 / (count - 1) as f64 };
        let taken = |p: &V2| p.x > x - 0.5 && p.x < x + long + 0.5 && max(p.y - c, c - p.y) < 1.5;
        if a.posts.iter().any(taken) {
            continue;
        }
        m.el(Kind::Furniture, "reading table");
        m.cube(Mat::DarkTimber, x, c - 0.5, 0.72, x + long, c + 0.5, 0.8);
        m.cube(Mat::Leather, x + 0.1, c - 0.4, 0.8, x + long - 0.1, c + 0.4, 0.806);
        for u in [x + 0.3, x + long - 0.3] {
            m.cube(Mat::DarkTimber, u - 0.06, c - 0.36, 0.03, u + 0.06, c + 0.36, 0.72);
        }
        m.cube(Mat::DarkTimber, x + 0.3, c - 0.04, 0.2, x + long - 0.3, c + 0.04, 0.3);
        decor::candelabra(m, x + long * 0.5, c, 0.806, 3, Mat::Gold);
        for k in 0..4 {
            let u = x + long * (0.14 + 0.24 * k as f64);
            decor::papers(m, u, c + if k % 2 == 0 { 0.2 } else { -0.2 }, 0.806, rng);
        }
        let n = max(1.0, (long / 0.95).floor()) as usize;
        for i in 0..n {
            let u = x + long * (i as f64 + 0.5) / n as f64;
            for (y, q, dx) in [(c - 1.0, 0u8, -0.23), (c + 1.0, 2, 0.23)] {
                let fr = m.seat(u + dx, y, 0.03, q);
                chair(m, &f, 2);
                m.frame = fr;
            }
        }
    }
}

/// A deep leather chair that faces the far end of the room.
fn big_chair(m: &mut Model, x: f64, y: f64, z: f64) {
    m.el(Kind::Furniture, "armchair");
    let was = m.tint;
    m.tint = -14;
    let skin = Mat::Leather;
    let soft = |m: &mut Model, a: V3, b: V3| crate::furnish::soft(m, skin, a, b, 0.07, 0.03);
    soft(m, p3(x - 0.42, y - 0.32, z + 0.12), p3(x + 0.42, y + 0.32, z + 0.46));
    soft(m, p3(x - 0.55, y - 0.44, z + 0.12), p3(x - 0.33, y + 0.44, z + 1.08));
    for t in [-1.0, 1.0] {
        soft(m, p3(x - 0.45, y + t * 0.38 - 0.1, z + 0.12), p3(x + 0.4, y + t * 0.38 + 0.1, z + 0.66));
    }
    m.tint = was;
    for (u, v) in [(-0.42, -0.36), (0.32, -0.36), (-0.42, 0.36), (0.32, 0.36)] {
        m.cube(Mat::DarkTimber, x + u - 0.03, y + v - 0.03, z, x + u + 0.03, y + v + 0.03, z + 0.13);
    }
}

/// Where the circle of a solar lies, and how wide it is.
fn lounge_at(a: &Axes) -> (f64, f64, f64) {
    let r = limit(min(a.w * 0.42, (a.l - 1.6) * 0.48), 1.3, 2.7);
    (a.l - 1.25 - r, a.w / 2.0, r)
}

/// Benches with cushions down a long gallery, on one side and then the other,
/// and something green between them.
fn benches(m: &mut Model, a: &Axes, s: &Skin) {
    let n = (a.l / 4.2) as usize;
    for i in 0..n {
        let x = (i as f64 + 0.5) * a.l / n as f64;
        let side = if i % 2 == 0 { 0 } else { 2 };
        let l = a.side(side);
        let u = if side == 0 { x } else { a.l - x };
        let foot = l.flat(u, -0.4);
        if a.blocked(side, u, 1.3) || x > a.l - 2.4 || a.posts.iter().any(|q| dist2(*q, foot) < 1.4) {
            continue;
        }
        m.el(Kind::Furniture, "bench");
        m.block(Mat::DarkTimber, &l, u - 0.85, u + 0.85, -0.62, -0.16, 0.38, 0.43);
        for t in [-0.78, 0.7] {
            m.block(Mat::DarkTimber, &l, u + t, u + t + 0.08, -0.6, -0.18, 0.012, 0.38);
        }
        m.block(s.cloth, &l, u - 0.82, u + 0.82, -0.6, -0.18, 0.43, 0.5);
        m.block(s.metal, &l, u - 0.85, u + 0.85, -0.63, -0.62, 0.39, 0.42);
        for t in [-1.3, 1.3] {
            let p = l.flat(u + t, -0.4);
            if t > 0.0 {
                m.el(Kind::Furniture, "plant");
                crate::furnish::plant(m, &feel(Look::Medieval), p.x, p.y, 0.014, 1.3, (i % 4) as u8);
            } else {
                gothic::candles(m, &kit_of(s), p.x, p.y, 0.014, 5, 0.18);
            }
        }
    }
}

/// One long curved seat round a low table, open towards the fire.
fn lounge(m: &mut Model, a: &Axes, s: &Skin, rng: &mut Rng) {
    let (x, y, r) = lounge_at(a);
    curved_seat(m, s, x, y, r, PI * 0.36, PI * 1.64, rng);
    low_table(m, s, x, y, r, rng);
    // Candles on the floor and green in the corners the circle leaves.
    let f = feel(Look::Medieval);
    for (u, v) in [(0.55, 0.55), (0.55, a.w - 0.55)] {
        if a.doors.iter().all(|d| dist2(a.side(d.0).flat(d.1, 0.0), p2(u, v)) > 1.2) {
            m.el(Kind::Furniture, "plant");
            crate::furnish::plant(m, &f, u, v, 0.03, 1.5, 0);
        }
    }
    for t in [-1.0, 1.0] {
        let kit = kit_of(s);
        gothic::candles(m, &kit, a.l - 0.7, a.w / 2.0 + t * 1.55, 0.03, 7, 0.2);
    }
}

/// A deep seat that follows a circle, with a cushion here and there.
fn curved_seat(m: &mut Model, s: &Skin, x: f64, y: f64, r: f64, from: f64, to: f64, rng: &mut Rng) {
    let n = 26;
    let z = 0.03;
    m.el(Kind::Furniture, "round seat");
    m.tube(Mat::DarkTimber, x, y, r * 0.98 - 0.72, r * 0.98, z, z + 0.14, n, from, to);
    // Cushions: each its own, so that the curve reads as made by hand.
    let many = max(3.0, (r * (to - from) / 0.8).floor()) as usize;
    let was = m.tint;
    for i in 0..many {
        let (t0, t1) = (lerp(from, to, i as f64 / many as f64) + 0.012, lerp(from, to, (i + 1) as f64 / many as f64) - 0.012);
        let arc = |m: &mut Model, mat: Mat, r0: f64, r1: f64, z0: f64, z1: f64| {
            let e = 0.05;
            m.lathe(mat, x, y, &[(r0, z0), (r1, z0), (r1, z1 - e), (r1 - e, z1), (r0 + e, z1), (r0, z1 - e), (r0, z0)], 5, t0, t1, 1);
            // The two ends, which a turned shape leaves open.
            for (t, k) in [(t0, 1.0), (t1, -1.0)] {
                let p = |q: f64, z: f64| p3(x + q * cos(t), y + q * sin(t), z);
                if k > 0.0 {
                    m.quad(mat, p(r0, z0), p(r1, z0), p(r1, z1 - e), p(r0, z1 - e));
                } else {
                    m.quad(mat, p(r1, z0), p(r0, z0), p(r0, z1 - e), p(r1, z1 - e));
                }
            }
        };
        m.tint = -24 + (i % 3) as i8 * 4;
        arc(m, Mat::Leather, r * 0.98 - 0.76, r * 0.98 - 0.16, z + 0.14, z + 0.44);
        arc(m, Mat::Leather, r * 0.98 - 0.24, r * 0.98, z + 0.14, z + 0.84);
        if rng.chance(0.6) {
            let t = (t0 + t1) / 2.0;
            let q = r * 0.98 - 0.36;
            m.tint = -8;
            let c = p2(x + q * cos(t), y + q * sin(t));
            let mat = [s.cloth, Mat::Gold, Mat::SignBlue, Mat::Linen][rng.below(4)];
            m.lathe(mat, c.x, c.y, &[(0.0, z + 0.44), (0.17, z + 0.49), (0.21, z + 0.6), (0.15, z + 0.74), (0.0, z + 0.78)], 8, 0.0, TAU, 1);
        }
    }
    m.tint = was;
}

/// The round table in the middle of it.
fn low_table(m: &mut Model, s: &Skin, x: f64, y: f64, r: f64, rng: &mut Rng) {
    let z = 0.03;
    m.el(Kind::Furniture, "low table");
    let q = r * 0.3;
    m.lathe(Mat::DarkTimber, x, y, &[(q * 0.6, z), (q * 0.45, z + 0.1), (q * 0.4, z + 0.3), (q, z + 0.36), (q, z + 0.42), (0.0, z + 0.42)], 28, 0.0, TAU, 2);
    m.lathe(s.metal, x, y, &[(q * 1.0, z + 0.37), (q * 1.02, z + 0.39), (q * 1.0, z + 0.41)], 28, 0.0, TAU, 1);
    decor::candelabra(m, x, y, z + 0.42, 3, Mat::Gold);
    decor::food(m, x + q * 0.55, y, z + 0.42, rng);
    decor::vessel(m, x - q * 0.4, y + q * 0.4, z + 0.42, 0.2, 2, Mat::Gold);
}

/// A round rug, ring in ring, with a wreath of woven flowers.
fn round_rug(m: &mut Model, s: &Skin, x: f64, y: f64, r: f64, z: f64) {
    m.el(Kind::Furniture, "rug");
    let was = m.tint;
    for (q0, q1, mat, tint) in [(0.0, 1.0, Mat::Carpet, 0), (0.93, 1.0, s.cloth, -8), (0.91, 0.93, Mat::Gold, 0)] {
        m.tint = tint;
        let up = if q0 < 0.01 { 0.0 } else { 0.012 };
        m.tube(mat, x, y, r * q0, r * q1, z + up, z + up + if q0 < 0.01 { 0.012 } else { 0.003 }, 40, 0.0, TAU);
    }
    m.tint = was;
}

/// The bay of a hall where people sit together instead of at the tables.
fn circle_bay(a: &Axes, far: f64) -> Option<(usize, f64)> {
    let r = min((a.w - 2.0 * a.aisle) / 2.0 - 0.45, 2.6);
    if a.bays < 2 || r < 1.75 {
        return None;
    }
    // The second bay from the door if there are many, or the next that is
    // free of the piers that come down from above.
    (0..a.bays).map(|i| (i + if a.bays > 3 { 1 } else { 0 }) % a.bays).find(|i| {
        let x = (*i as f64 + 0.5) * a.bay();
        x + r < far - 0.5 && x - r > 0.6 && a.posts.iter().all(|p| dist2(*p, p2(x, a.w / 2.0)) > r + 0.6)
    }).map(|i| (i, r))
}

/// Two curved seats that face each other over a round rug, with the way to
/// the high table open between them, and lights and books on the floor.
fn circle(m: &mut Model, a: &Axes, s: &Skin, far: f64, rng: &mut Rng) {
    let (i, r) = match circle_bay(a, far) {
        Some(c) => c,
        None => return,
    };
    let (x, y) = ((i as f64 + 0.5) * a.bay(), a.w / 2.0);
    round_rug(m, s, x, y, r - 0.1, 0.037);
    for from in [PI * 0.19, PI * 1.19] {
        curved_seat(m, s, x, y, r, from, from + PI * 0.62, rng);
    }
    low_table(m, s, x, y, r * 0.8, rng);
    for (k, t) in [0.12, 0.88, 1.12, 1.88].iter().enumerate() {
        let (u, v) = (x + r * 0.95 * cos(PI * t), y + r * 0.95 * sin(PI * t));
        if k % 2 == 0 {
            books(m, u, v, 0.014, 6, rng);
            decor::candle(m, u, v, 0.3, 0.18, s.metal);
        } else {
            candle_group(m, s, u, v, 4, rng);
        }
    }
}

/// Candles of different heights that stand together on the floor.
fn candle_group(m: &mut Model, s: &Skin, x: f64, y: f64, n: usize, rng: &mut Rng) {
    for i in 0..n {
        let t = i as f64 * 2.4 + rng.range(0.0, 0.5);
        let d = 0.07 + 0.05 * i as f64;
        decor::candle(m, x + d * cos(t), y + d * sin(t), 0.014, rng.range(0.14, 0.5), s.metal);
    }
}

/// What stands at the foot of every pier, on the side people walk past.
fn pier_feet(m: &mut Model, a: &Axes, s: &Skin, far: f64, rng: &mut Rng) {
    if a.aisle < 1.0 {
        return;
    }
    let f = feel(Look::Medieval);
    let r = stout(a.h);
    for i in 1..a.bays {
        let x = i as f64 * a.bay();
        if x > far - 0.8 {
            continue;
        }
        for (k, t) in [-1.0, 1.0].iter().enumerate() {
            let y = a.w / 2.0 + t * (a.w / 2.0 - a.aisle);
            let e = r * 1.75 + 0.2;
            if a.doors.iter().any(|d| dist2(a.side(d.0).flat(d.1, 0.0), p2(x, y)) < d.2 / 2.0 + e + 0.4) {
                continue;
            }
            candle_group(m, s, x - e, y - t * 0.1, 5, rng);
            if (i + k) % 2 == 0 {
                m.el(Kind::Furniture, "plants");
                crate::furnish::plant(m, &f, x, y + t * (e + 0.2), 0.014, rng.range(1.2, 1.7), rng.below(4) as u8);
            } else {
                books(m, x, y + t * (e + 0.12), 0.014, 8, rng);
            }
        }
    }
}

/// A bed on a step under a canopy, with its curtains drawn back.
fn bed_of_state(m: &mut Model, a: &Axes, s: &Skin) {
    let c = a.w / 2.0;
    let (x0, x1) = (a.l - 2.35, a.l - 0.12);
    let half = 1.0;
    let z = 0.17;
    m.el(Kind::Slab, "bed step");
    m.cube(Mat::DarkTimber, x0 - 0.45, c - half - 0.45, 0.012, a.l - 0.01, c + half + 0.45, z);
    m.el(Kind::Furniture, "bed");
    m.cube(Mat::DarkTimber, x0, c - half, z, x1, c + half, z + 0.32);
    crate::furnish::soft(m, Mat::Linen, p3(x0 + 0.05, c - half + 0.04, z + 0.32), p3(x1 - 0.06, c + half - 0.04, z + 0.6), 0.09, 0.04);
    let was = m.tint;
    m.tint = -18;
    crate::furnish::soft(m, s.cloth, p3(x0 + 0.02, c - half - 0.02, z + 0.36), p3(x1 - 0.75, c + half + 0.02, z + 0.66), 0.08, 0.05);
    m.tint = was;
    m.cube(Mat::Gold, x1 - 0.86, c - half - 0.022, z + 0.62, x1 - 0.8, c + half + 0.022, z + 0.672);
    for t in [-0.5, 0.5] {
        crate::furnish::soft(m, Mat::Linen, p3(x1 - 0.58, c + t - 0.38, z + 0.6), p3(x1 - 0.12, c + t + 0.38, z + 0.84), 0.09, 0.05);
    }
    // Headboard, posts and tester.
    let top = min(a.h - 0.32, 2.75);
    m.cube(Mat::DarkTimber, x1 - 0.05, c - half, z, x1 + 0.03, c + half, top);
    for k in 0..5 {
        let y = c + (k as f64 - 2.0) * 0.36;
        gothic::rib(m, Mat::Gold, &along(p2(x1 - 0.06, a.w), p2(x1 - 0.06, 0.0)), a.w - y - 0.15, a.w - y + 0.15, z + 1.45, if s.round { 0.15 } else { 0.3 }, 0.0, 0.025, 6);
    }
    for (x, y) in [(x0, c - half), (x0, c + half), (x1 - 0.06, c - half), (x1 - 0.06, c + half)] {
        m.lathe(Mat::DarkTimber, x, y, &[(0.08, z), (0.08, z + 0.5), (0.045, z + 0.62), (0.07, z + 0.95), (0.04, z + 1.3), (0.06, top - 0.2), (0.07, top)], 10, 0.0, TAU, 1);
    }
    m.el(Kind::Furniture, "bed canopy");
    m.cube(Mat::DarkTimber, x0 - 0.1, c - half - 0.1, top, x1 + 0.02, c + half + 0.1, top + 0.1);
    m.cube(Mat::Gold, x0 - 0.115, c - half - 0.115, top + 0.03, x1 + 0.02, c + half + 0.115, top + 0.06);
    m.tint = -18;
    for (p, q) in [
        (p3(x0 - 0.06, c + half + 0.06, top - 0.32), p3(x0 - 0.06, c - half - 0.06, top - 0.32)),
        (p3(x0 - 0.06, c - half - 0.06, top - 0.32), p3(x1, c - half - 0.06, top - 0.32)),
        (p3(x1, c + half + 0.06, top - 0.32), p3(x0 - 0.06, c + half + 0.06, top - 0.32)),
    ] {
        crate::furnish::drape(m, s.cloth, p, q, 0.32, 8, 0.03);
    }
    for (x, y) in [(x0, c - half - 0.05), (x0, c + half + 0.05), (x1 - 0.35, c - half - 0.05), (x1 - 0.35, c + half + 0.05)] {
        crate::furnish::drape(m, s.cloth, p3(x, y, z + 0.02), p3(x + 0.34, y, z + 0.02), top - 0.3 - z, 4, 0.05);
    }
    m.tint = was;
    let f = feel(Look::Medieval);
    let fr = m.seat(x0 - 0.62, c + 0.65, 0.03, 3);
    crate::furnish::chest(m, 1.3, &f);
    m.frame = fr;
    for t in [-1.0, 1.0] {
        let y = c + t * (half + 0.8);
        if y > 0.35 && y < a.w - 0.35 && !a.blocked(1, y, 0.4) {
            m.el(Kind::Furniture, "nightstand");
            m.lathe(Mat::DarkTimber, a.l - 0.42, y, &[(0.22, 0.012), (0.08, 0.1), (0.06, 0.5), (0.26, 0.58), (0.26, 0.64), (0.0, 0.64)], 14, 0.0, TAU, 2);
            decor::candelabra(m, a.l - 0.42, y, 0.64, 3, Mat::Gold);
        }
    }
}

/// The great table in the middle, and copper over it.
fn kitchen(m: &mut Model, a: &Axes, rng: &mut Rng) {
    let c = a.w / 2.0;
    let x = max(1.2, (a.l - 1.6) * 0.5 - 1.2);
    let long = min(2.6, a.l - 2.6 - x + 0.4);
    if long < 1.2 {
        return;
    }
    m.el(Kind::Furniture, "kitchen table");
    m.cube(Mat::Oak, x, c - 0.55, 0.78, x + long, c + 0.55, 0.9);
    for (u, v) in [(x + 0.12, c - 0.43), (x + long - 0.12, c - 0.43), (x + 0.12, c + 0.43), (x + long - 0.12, c + 0.43)] {
        m.cube(Mat::DarkTimber, u - 0.07, v - 0.07, 0.012, u + 0.07, v + 0.07, 0.78);
    }
    m.cube(Mat::DarkTimber, x + 0.1, c - 0.42, 0.24, x + long - 0.1, c + 0.42, 0.29);
    for k in 0..5 {
        let u = x + long * (k as f64 + 0.5) / 5.0;
        decor::food(m, u, c + if k % 2 == 0 { 0.24 } else { -0.22 }, 0.9, rng);
        decor::vessel(m, u + 0.12, c - if k % 2 == 0 { 0.25 } else { -0.25 }, 0.9, 0.2, (k % 6) as u8, Mat::Bronze);
        m.lathe(Mat::ClayTile, u, c, &[(0.14, 0.29), (0.2, 0.42), (0.13, 0.58)], 12, 0.0, TAU, 1);
    }
    let f = feel(Look::Medieval);
    if a.h > 3.0 {
        crate::furnish::pot_rack(m, x + long / 2.0, c, a.h - 0.26, min(long, 1.8), &f, rng);
    }
}
