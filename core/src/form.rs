//! The shape of a room in three directions: its plan, its roof, and the hollow
//! in its floor.
//!
//! A builder hands over a box. A form takes the box away again where the room
//! is not: corners that are round or cut off, a vault, a dome, a folded or a
//! stepped roof, a high middle between low sides. Everything else in the room
//! can ask how high the ceiling is above a point of the floor, so that lamps
//! hang from the roof that is there and nothing is left in the air.
//!
//! Which roof belongs to which kind of room is habit: a vault over water, saw
//! teeth over a workshop, a lantern over a shop hall, a dome or a cross vault
//! where people were meant to look up. Doors always win. A corner is only
//! rounded as far as the way to a door allows, and a roof springs above it.

use crate::math::{limit, root as sqrt, sin, Rng, TAU};
use crate::venue::{Part, Shape, Site};
use crate::insides::{Inside, Lay, Stuff, FAMILIES};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cover {
    Flat,
    /// One round vault from wall to wall.
    Barrel,
    /// Vaults that cross, one over every bay.
    Cross,
    Dome,
    /// Two slopes that meet in the middle.
    Gable,
    /// One slope.
    Shed,
    /// Two slopes that fall to the middle.
    Butterfly,
    /// Teeth with light in their upright side.
    Saw,
    /// Rings that step up, smaller and smaller.
    Stepped,
    /// Low all round, with a high shaft in the middle.
    Lantern,
    /// High in the middle and low at both sides.
    Nave,
    /// A roof that rolls like water.
    Wave,
    /// One wide flat fold: the edge slopes, the middle is level.
    Tray,
}
use Cover::*;
pub const COVERS: [Cover; 13] = [Flat, Barrel, Cross, Dome, Gable, Shed, Butterfly, Saw, Stepped, Lantern, Nave, Wave, Tray];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outline { Square, Round, Canted, /** Round at one end only. */ Apse, /** Every wall follows its own line: see `outline`. */ Lines }

/// Which roofs a family of rooms may have. A roof that is named twice comes twice as often.
fn habit(family: usize) -> &'static [Cover] {
    match FAMILIES[family].0 {
        "water" => &[Barrel, Barrel, Cross, Dome, Wave, Wave, Lantern, Shed, Tray],
        "mall" => &[Lantern, Lantern, Barrel, Saw, Gable, Stepped, Wave, Tray],
        "office" => &[Flat, Tray, Saw, Shed],
        "hotel" => &[Stepped, Tray, Dome, Cross, Lantern, Barrel],
        "play" => &[Gable, Wave, Wave, Butterfly, Saw, Dome],
        "station" => &[Barrel, Barrel, Nave, Saw, Cross, Butterfly],
        "care" => &[Flat, Barrel, Tray, Shed],
        "garden" => &[Gable, Saw, Barrel, Dome, Wave],
        "gallery" => &[Saw, Lantern, Shed, Barrel, Tray, Stepped],
        "sacred" => &[Cross, Cross, Dome, Nave, Barrel, Gable, Stepped],
        "works" => &[Saw, Saw, Gable, Nave, Shed],
        "stacks" => &[Barrel, Stepped, Nave, Tray],
        "condo" => &[Shed, Tray, Butterfly, Stepped, Lantern, Flat, Wave],
        _ => &[Dome, Cross, Barrel, Wave, Stepped, Lantern, Nave, Butterfly],
    }
}

/// A room once its shape is known.
#[derive(Clone, Debug)]
pub struct Form {
    pub cover: Cover,
    pub outline: Outline,
    /// Height at which the roof leaves the wall.
    pub spring: f64,
    /// Corner by corner how far the wall is set in along x and z: at 0 0, at w 0, at 0 d, at w d.
    pub corner: [[f64; 2]; 4],
    /// The four walls, where they are not straight.
    pub walls: crate::outline::Lines,
    pub rules: Vec<crate::outline::Rule>,
    /// Bays of the roof along x and z.
    pub bays: [usize; 2],
    w: f64,
    d: f64,
    h: f64,
    /// Along the wall for a rolling roof, and where it begins.
    phase: f64,
}

/// How high a room should be. Palladio takes one of three means of the width and the length, or the width itself; here it
/// is measured against what the kind of place feels right at, and against `most`, what there is room for. One in four is
/// kept low on purpose, so that the next one is felt.
pub fn height(r: &Inside, width: f64, depth: f64, most: f64, rng: &mut Rng) -> f64 {
    let (lo, hi) = crate::insides::FAMILIES[r.family].2;
    let lo = lo.max(2.6).min(most);
    let (a, b) = (width.min(depth), width.max(depth));
    if rng.chance(0.25) { return rng.range(lo, (lo * 1.35).min(most).max(lo)) }
    let mean = match rng.below(4) { 0 => (a + b) * 0.5, 1 => sqrt(a * b), 2 => 2.0 * a * b / (a + b), _ => a };
    (mean * rng.range(0.55, 1.0)).min(hi.max(lo * 1.7)).min(most).max(lo)
}

impl Form {
    pub fn flat(s: &Site) -> Form { Form { cover: Flat, outline: Outline::Square, spring: s.height, corner: [[0.0; 2]; 4], walls: Default::default(), rules: vec![], bays: [1, 1], w: s.width, d: s.depth, h: s.height, phase: 0.0 } }

    /// `calm` goes from 1 to 0: how much of a shape is still tried after a room could not be walked.
    pub fn choose(s: &Site, r: &Inside, calm: f64, rng: &mut Rng) -> Form {
        let mut f = Form::flat(s);
        let (lo, hi) = (s.width.min(s.depth), s.width.max(s.depth));
        // Under 0.8 m of rise nobody sees a vault, and the doors need their height.
        let head = s.head.max(2.6);
        let most = s.height - head;
        if most > 0.8 && lo > 3.0 && calm > 0.1 && r.lay != Lay::Vaults && rng.chance(0.9) {
            let l = habit(r.family);
            f.cover = l[rng.below(l.len())];
            let want = match f.cover { Barrel | Cross => lo * 0.5, Dome => lo * 0.42, Nave | Lantern => s.height * 0.5, Stepped => s.height * 0.4, Wave => 1.6, Tray => 1.2, Saw => 2.4, _ => lo * 0.3 };
            f.spring = s.height - want.min(most).max(0.8);
            f.bays = match f.cover {
                Cross | Saw => { let b = if f.cover == Saw { 6.0 } else { lo.min(11.0) }; [((s.width / b + 0.5) as usize).max(1), ((s.depth / b + 0.5) as usize).max(1)] }
                _ => [1, 1],
            };
            if f.cover == Cross && f.bays[0] * f.bays[1] > 24 { f.cover = Barrel; f.bays = [1, 1] }
            // A low room that is very long looks wrong with one dome.
            if f.cover == Dome && hi > lo * 2.2 { f.cover = Barrel }
            f.phase = rng.unit();
        }
        // Two rooms in three have walls of their own. The more often a room could not be walked, the less of that.
        if calm > 0.3 && lo > 3.6 && !matches!(r.lay, Lay::Cells | Lay::Maze | Lay::Vaults) && rng.chance(if lo < 5.0 { 0.8 } else { 0.66 }) {
            let (l, rules) = crate::outline::lines(s.width, s.depth, &s.keep, rng);
            if l.iter().any(|q| !q.is_empty()) { f.walls = l; f.rules = rules; f.outline = Outline::Lines; return f }
        }
        // Rooms that are cut up into cells keep their corners.
        let outline = if calm < 0.5 || lo < 5.0 || matches!(r.lay, Lay::Cells | Lay::Maze | Lay::Vaults) { Outline::Square } else { [Outline::Square, Outline::Round, Outline::Round, Outline::Canted, Outline::Apse][rng.below(5)] };
        if outline != Outline::Square {
            let share = if outline == Outline::Canted { rng.range(0.35, 0.65) } else { rng.range(0.6, 1.0) };
            let end = rng.below(4);
            for k in 0..4 {
                let (right, far) = (k % 2 == 1, k / 2 == 1);
                if outline == Outline::Apse && !match end { 0 => right, 1 => !right, 2 => far, _ => !far } { continue }
                for part in [1.0, 0.75, 0.5, 0.3] {
                    let mut q = [s.width * 0.5 * share * part, s.depth * 0.5 * share * part];
                    // Not longer than wide by too much, or it is a bent wall and no corner.
                    let m = q[0].min(q[1]);
                    q = [q[0].min(m * 1.8), q[1].min(m * 1.8)];
                    if outline == Outline::Canted { q = [m.min(4.5); 2] }
                    f.corner[k] = q;
                    if s.keep.iter().all(|a| f.clear(k, outline, a)) { break }
                    f.corner[k] = [0.0; 2];
                }
            }
            if f.corner.iter().any(|c| c[0] > 0.6) { f.outline = outline }
        }
        f
    }

    /// Does this part of the floor stay out of corner `k`?
    fn clear(&self, k: usize, outline: Outline, a: &[f64; 4]) -> bool {
        [(a[0], a[2]), (a[0], a[3]), (a[1], a[2]), (a[1], a[3])].into_iter().all(|(x, z)| !self.cut(k, outline, x, z))
            // A long strip can lie over a corner with its ends outside it.
            && (0..9).all(|i| { let t = i as f64 / 8.0; let (x, z) = (a[0] + (a[1] - a[0]) * t, a[2] + (a[3] - a[2]) * t); !self.cut(k, outline, x, a[2]) && !self.cut(k, outline, x, a[3]) && !self.cut(k, outline, a[0], z) && !self.cut(k, outline, a[1], z) })
    }

    fn cut(&self, k: usize, outline: Outline, x: f64, z: f64) -> bool {
        let c = self.corner[k];
        if c[0] < 0.1 { return false }
        let (u, v) = (if k % 2 == 1 { self.w - x } else { x }, if k / 2 == 1 { self.d - z } else { z });
        if u >= c[0] || v >= c[1] { return false }
        let (p, q) = (1.0 - u / c[0], 1.0 - v / c[1]);
        if outline == Outline::Canted { u / c[0] + v / c[1] < 1.0 } else { p * p + q * q > 1.0 }
    }

    /// Is this point of the plan outside the walls?
    pub fn outside(&self, x: f64, z: f64) -> bool { x < 0.0 || z < 0.0 || x > self.w || z > self.d || (0..4).any(|k| self.cut(k, self.outline, x, z)) || crate::outline::outside(&self.walls, self.w, self.d, x, z) }

    /// Is any wall not where the box has it?
    pub fn shaped(&self) -> bool { self.corner.iter().any(|c| c[0] > 0.1) || self.walls.iter().any(|l| !l.is_empty()) }

    /// How high the ceiling is over a point of the floor.
    pub fn ceiling(&self, x: f64, z: f64) -> f64 {
        let (s, up) = (self.spring, self.h - self.spring);
        let long = self.w >= self.d;
        // From -1 to 1, across the room and along it.
        let (px, pz) = (x / self.w * 2.0 - 1.0, z / self.d * 2.0 - 1.0);
        let (v, u) = if long { (pz, px) } else { (px, pz) };
        let round = |t: f64| sqrt((1.0 - t * t).max(0.0));
        let a = if v < 0.0 { -v } else { v };
        let edge = (if px < 0.0 { -px } else { px }).max(if pz < 0.0 { -pz } else { pz });
        match self.cover {
            Flat => self.h,
            Barrel => s + up * round(v),
            Cross => {
                let f = |p: f64, n: usize| { let q = (p + 1.0) * 0.5 * n as f64; (q - q.floor()) * 2.0 - 1.0 };
                s + up * round(f(px, self.bays[0])).max(round(f(pz, self.bays[1])))
            }
            Dome => s + up * sqrt((1.0 - px * px - pz * pz).max(0.0)),
            Gable => s + up * (1.0 - a),
            Shed => s + up * (v + 1.0) * 0.5,
            Butterfly => s + up * a,
            Saw => { let q = (u + 1.0) * 0.5 * if long { self.bays[0] } else { self.bays[1] } as f64; s + up * (1.0 - (q - q.floor())) }
            Stepped => s + up * limit((((1.0 - edge) * 5.0).floor() - 1.0) / 3.0, 0.0, 1.0),
            Lantern => if edge > 0.5 { s } else { self.h },
            Nave => if a > 0.5 { s } else { s + up * (0.6 + 0.4 * round(a * 2.0)) },
            Wave => { let l = if long { self.w } else { self.d }; s + up * 0.5 + up * 0.5 * sin(((u + 1.0) * 0.5 * l / self.long() + self.phase) * TAU) }
            Tray => s + up * limit((1.0 - edge) * 4.0, 0.0, 1.0),
        }
    }
    /// From crest to crest of a rolling roof.
    fn long(&self) -> f64 { let l = self.w.max(self.d); l / ((l / 9.0 + 0.5) as usize).max(1) as f64 }

    /// Everything that has to be filled in to make the box into the room.
    pub fn parts(&self, r: &Inside) -> Vec<Part> {
        let mut out = vec![];
        let (w, d, h, s) = (self.w, self.d, self.h, self.spring);
        let up = h - s;
        let long = w >= d;
        let (wall, roof) = (r.stuff[1], if r.stuff[2] == Stuff::Lamp { Stuff::White } else { r.stuff[2] });
        let mut add = |shape: Shape, b: [f64; 6], p: [f64; 5], stuff: Stuff| if b[1] - b[0] > 0.014 && b[3] - b[2] > 0.02 && b[5] - b[4] > 0.014 { out.push(Part { shape, b, p, stuff, solid: true, loose: 0 }) };
        for k in 0..4 {
            let c = self.corner[k];
            if c[0] < 0.1 { continue }
            let (right, far) = (k % 2 == 1, k / 2 == 1);
            let (x, z) = (if right { (w - c[0], w) } else { (0.0, c[0]) }, if far { (d - c[1], d) } else { (0.0, c[1]) });
            let b = [x.0, x.1, 0.0, h, z.0, z.1];
            if self.outline == Outline::Canted {
                let (nx, nz) = (if right { 1.0 } else { -1.0 }, if far { 1.0 } else { -1.0 });
                let l = sqrt(1.0 / (c[0] * c[0]) + 1.0 / (c[1] * c[1]));
                let n = [nx / c[0] / l, 0.0, nz / c[1] / l];
                // Through both ends of the cut.
                let (ex, ez) = (if right { w } else { 0.0 }, if far { d - c[1] } else { c[1] });
                add(Shape::Slant, b, [n[0], 0.0, n[2], n[0] * ex + n[2] * ez, 0.0], wall);
            } else {
                add(Shape::Bore, b, [1.0, if right { x.0 } else { x.1 }, if far { z.0 } else { z.1 }, c[0], c[1]], wall);
            }
        }
        for q in crate::outline::parts(&self.walls, w, d, h, wall) { add(q.shape, q.b, q.p, q.stuff) }
        let all = [0.0, w, s, h, 0.0, d];
        // Across and along: a part between two places across the room.
        let strip = |v: (f64, f64), y: (f64, f64)| { let l = if long { d } else { w }; if long { [0.0, w, y.0, y.1, v.0 * l, v.1 * l] } else { [v.0 * l, v.1 * l, y.0, y.1, 0.0, d] } };
        // A slope that is solid above a line from `y0` at `a` to `y1` at `b`, across the room or along it.
        let slope = |across: bool, a: f64, b: f64, y0: f64, y1: f64| { let on_z = across == long; let m = (y1 - y0) / (b - a); let l = sqrt(1.0 + m * m); let n = -m / l; [if on_z { 0.0 } else { n }, 1.0 / l, if on_z { n } else { 0.0 }, y0 / l + n * a, 0.0] };
        let wide = if long { d } else { w };
        match self.cover {
            Flat => {}
            Barrel => add(Shape::Bore, all, [if long { 0.0 } else { 2.0 }, wide * 0.5, s, wide * 0.5, up], roof),
            Cross => {
                let (bx, bz) = (w / self.bays[0] as f64, d / self.bays[1] as f64);
                for i in 0..self.bays[0] { for j in 0..self.bays[1] { add(Shape::Groin, [bx * i as f64, bx * (i + 1) as f64, s, h, bz * j as f64, bz * (j + 1) as f64], [s, bx * 0.5, up, bz * 0.5, 0.0], roof) } }
            }
            Dome => add(Shape::Bowl, all, [s, w * 0.5, up, d * 0.5, 0.0], roof),
            Gable => { add(Shape::Slant, strip((0.0, 0.5), (s, h)), slope(true, 0.0, wide * 0.5, s, h), roof); add(Shape::Slant, strip((0.5, 1.0), (s, h)), slope(true, wide * 0.5, wide, h, s), roof) }
            Shed => add(Shape::Slant, all, slope(true, 0.0, wide, s, h), roof),
            Butterfly => { add(Shape::Slant, strip((0.0, 0.5), (s, h)), slope(true, 0.0, wide * 0.5, h, s), roof); add(Shape::Slant, strip((0.5, 1.0), (s, h)), slope(true, wide * 0.5, wide, s, h), roof) }
            Saw => {
                let (l, n) = if long { (w, self.bays[0]) } else { (d, self.bays[1]) };
                for i in 0..n {
                    let (a, b) = (l * i as f64 / n as f64, l * (i + 1) as f64 / n as f64);
                    let q = if long { [a, b, s, h, 0.0, d] } else { [0.0, w, s, h, a, b] };
                    add(Shape::Slant, q, slope(false, a, b, h, s), roof);
                }
            }
            Stepped => for i in 0..3 {
                // Ring by ring, each one shorter and further in.
                let (a, b) = (0.1 * i as f64 + if i == 0 { 0.0 } else { 0.1 }, 0.1 * (i + 2) as f64);
                let y = s + up * i as f64 / 3.0;
                for q in ring(w, d, a, b) { add(Shape::Block, [q[0], q[1], y, h, q[2], q[3]], [0.0; 5], if i == 1 { r.stuff[3] } else { roof }) }
            },
            Lantern => for q in ring(w, d, 0.0, 0.25) { add(Shape::Block, [q[0], q[1], s, h, q[2], q[3]], [0.0; 5], roof) },
            Nave => {
                add(Shape::Block, strip((0.0, 0.25), (s, h)), [0.0; 5], roof);
                add(Shape::Block, strip((0.75, 1.0), (s, h)), [0.0; 5], roof);
                add(Shape::Bore, strip((0.25, 0.75), (s + up * 0.6, h)), [if long { 0.0 } else { 2.0 }, wide * 0.5, s + up * 0.6, wide * 0.25, up * 0.4], roof);
            }
            Wave => add(Shape::Wave, all, [if long { 0.0 } else { 2.0 }, s + up * 0.5, up * 0.5, self.long(), self.phase], roof),
            Tray => {
                let (a, b) = (w * 0.125, d * 0.125);
                let q = sqrt(up * up + a * a);
                add(Shape::Slant, [0.0, a, s, h, 0.0, d], [-up / q, a / q, 0.0, s * a / q, 0.0], roof);
                add(Shape::Slant, [w - a, w, s, h, 0.0, d], [up / q, a / q, 0.0, (up * w + s * a) / q, 0.0], roof);
                let q = sqrt(up * up + b * b);
                add(Shape::Slant, [0.0, w, s, h, 0.0, b], [0.0, b / q, -up / q, s * b / q, 0.0], roof);
                add(Shape::Slant, [0.0, w, s, h, d - b, d], [0.0, b / q, up / q, (up * d + s * b) / q, 0.0], roof);
            }
        }
        out
    }

    /// Where a high middle or a line of vaults comes down to the floor: x, z.
    pub fn posts(&self) -> Vec<[f64; 2]> {
        let long = self.w >= self.d;
        let (l, b) = if long { (self.w, self.d) } else { (self.d, self.w) };
        let mut out = vec![];
        let mut put = |u: f64, v: f64| out.push(if long { [u, v] } else { [v, u] });
        match self.cover {
            Nave | Lantern | Butterfly => {
                let n = ((l / 5.5) as usize).max(2);
                for i in 1..n { let u = l * i as f64 / n as f64; if self.cover == Lantern && (u < l * 0.22 || u > l * 0.78) { continue } if self.cover == Butterfly { put(u, b * 0.5) } else { put(u, b * 0.25 - 0.3); put(u, b * 0.75 + 0.3) } }
            }
            Cross => { for i in 1..self.bays[0] { for j in 0..=self.bays[1] { let (x, z) = (self.w * i as f64 / self.bays[0] as f64, (self.d * j as f64 / self.bays[1] as f64).clamp(0.35, self.d - 0.35)); out.push([x, z]) } } for j in 1..self.bays[1] { for i in [0, self.bays[0]] { out.push([(self.w * i as f64 / self.bays[0] as f64).clamp(0.35, self.w - 0.35), self.d * j as f64 / self.bays[1] as f64]) } } }
            _ => {}
        }
        out
    }
}

/// Four strips that lie round the middle, between two shares of the way in. No two of them overlap.
fn ring(w: f64, d: f64, a: f64, b: f64) -> [[f64; 4]; 4] {
    let (x, z) = ([w * a, w * b, w * (1.0 - b), w * (1.0 - a)], [d * a, d * b, d * (1.0 - b), d * (1.0 - a)]);
    [[x[0], x[3], z[0], z[1]], [x[0], x[3], z[2], z[3]], [x[0], x[1], z[1], z[2]], [x[2], x[3], z[1], z[2]]]
}

/// What holds a lamp, so that light never comes out of the air. `up` is the
/// way to the ceiling and `down` the way to the floor. `side` is the nearest
/// wall: its direction and how far it is. Nothing comes back when there is
/// nothing to hold on to, and then the light has no lamp to show.
pub fn fitting(at: [f64; 3], up: Option<f64>, side: Option<([f64; 2], f64)>, down: Option<f64>, metal: Stuff) -> Vec<Part> {
    let mut out = vec![];
    let [x, y, z] = at;
    let mut add = |shape: Shape, r: f64, y0: f64, y1: f64, p: [f64; 5], stuff: Stuff| out.push(Part { shape, b: [x - r, x + r, y0, y1, z - r, z + r], p, stuff, solid: false, loose: 0 });
    let wall = side.filter(|s| s.1 < 1.6);
    if let (None, Some(u)) = (wall, up.filter(|u| *u < 14.0)) {
        // A cord from a rose on the ceiling, a shade, and the bulb that looks out under it.
        add(Shape::Pillar, 0.09, y + u - 0.05, y + u, [0.0; 5], metal);
        if u > 0.3 { add(Shape::Block, 0.012, y + 0.2, y + u, [0.0; 5], Stuff::Dark) }
        add(Shape::Spike, 0.3, y + 0.02, y + 0.26, [1.0, 1.0, 0.0, 0.0, 0.0], metal);
        add(Shape::Egg, 0.1, y - 0.1, y + 0.1, [0.0; 5], Stuff::Lamp);
    } else if let Some((n, l)) = wall {
        // An arm out of the wall.
        add(Shape::Egg, 0.12, y - 0.16, y + 0.12, [0.0; 5], Stuff::Lamp);
        add(Shape::Pillar, 0.16, y + 0.12, y + 0.17, [0.0; 5], metal);
        add(Shape::Pillar, 0.05, y - 0.26, y - 0.14, [0.0; 5], metal);
        let (a, b) = (x + n[0] * l, z + n[1] * l);
        let e = 0.025;
        out.push(Part { shape: Shape::Block, b: [x.min(a) - e, x.max(a) + e, y - 0.24, y - 0.19, z.min(b) - e, z.max(b) + e], p: [0.0; 5], stuff: metal, solid: false, loose: 0 });
        out.push(Part { shape: Shape::Block, b: [a - 0.1, a + 0.1, y - 0.36, y - 0.06, b - 0.1, b + 0.1], p: [0.0; 5], stuff: metal, solid: false, loose: 0 });
    } else if let Some(l) = down.filter(|l| *l > 0.6 && *l < 6.0) {
        // A lamp on a post.
        add(Shape::Pillar, 0.05, y - l + 0.08, y - 0.12, [0.0; 5], metal);
        add(Shape::Pillar, 0.24, y - l, y - l + 0.08, [0.0; 5], metal);
        add(Shape::Egg, 0.14, y - 0.14, y + 0.14, [0.0; 5], Stuff::Lamp);
        add(Shape::Spike, 0.24, y + 0.1, y + 0.3, [1.0, 1.0, 0.0, 0.0, 0.0], metal);
    }
    out
}

/// A window in a wall that is cut open: x along the wall, y up, z through it.
/// Nobody fits between its bars, so it lets people look and never pass.
pub fn window(wide: f64, high: f64, deep: f64, metal: Stuff, rng: &mut Rng) -> Vec<Part> {
    let mut out = vec![];
    let m = deep * 0.5;
    let mut add = |x: (f64, f64), y: (f64, f64), t: f64, stuff: Stuff, solid: bool| out.push(Part { shape: Shape::Block, b: [x.0, x.1, y.0, y.1, m - t, m + t], p: [0.0; 5], stuff, solid, loose: 0 });
    let e = 0.09;
    for x in [(0.0, e), (wide - e, wide)] { add(x, (0.0, high), 0.12, metal, true) }
    for y in [(0.0, e), (high - e, high)] { add((0.0, wide), y, 0.12, metal, true) }
    let n = ((wide / 0.6) as usize + 1).max(2);
    for i in 1..n { let x = wide * i as f64 / n as f64; add((x - 0.035, x + 0.035), (e, high - e), 0.06, metal, true) }
    let k = [0usize, 1, 2, 4][rng.below(4)];
    for i in 1..=k { let y = high * i as f64 / (k + 1) as f64; add((e, wide - e), (y - 0.03, y + 0.03), 0.05, metal, false) }
    out
}
