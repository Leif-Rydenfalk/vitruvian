//! Finds floor plans. A brief lists rooms with their needs, and the search
//! looks for an arrangement that meets all of them: size, least width,
//! daylight, a way in that crosses no bedroom, plumbing, and the reach of
//! the floor beams. Any outline works, because courts, notches and stairs
//! are pinned first and the rooms fill what is left.

use crate::math::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    /// Halls, landings and corridors.
    Pass,
    Public,
    Service,
    Private,
    Wet,
    /// Open air inside the outline.
    Void,
}

#[derive(Clone, Copy)]
pub struct Want {
    pub name: &'static str,
    pub zone: Zone,
    /// Wished area, least area and least width, in metres.
    pub area: f64,
    pub least: f64,
    pub narrow: f64,
    pub light: bool,
    /// Width of a corridor, or 0.
    pub fixed: f64,
    /// The one room that this one opens from, or `ANY`.
    pub only: usize,
}
pub const ANY: usize = 999;

macro_rules! rooms {
    ($($n:literal $z:ident $a:literal $l:literal $w:literal $d:literal;)*) => {
        /// Every room the planner knows.
        pub const ROOMS: &[Want] = &[$(Want { name: $n, zone: Zone::$z, area: $a, least: $l, narrow: $w, light: $d, fixed: 0.0, only: ANY }),*];
    };
}
rooms! {
    "hall" Pass 6.0 3.0 1.3 false;
    "corridor" Pass 7.0 2.0 1.1 false;
    "landing" Pass 8.0 3.0 1.1 false;
    "vestibule" Pass 6.0 3.0 1.4 false;
    "cross passage" Pass 10.0 5.0 1.4 false;
    "gallery" Pass 16.0 7.0 1.8 true;
    "living room" Public 24.0 14.0 3.3 true;
    "great room" Public 46.0 28.0 4.4 true;
    "family room" Public 20.0 12.0 3.2 true;
    "drawing room" Public 28.0 18.0 4.0 true;
    "dining room" Public 14.0 9.0 2.7 true;
    "kitchen" Public 13.0 7.5 2.3 true;
    "kitchen diner" Public 24.0 15.0 3.2 true;
    "breakfast room" Public 10.0 7.0 2.4 true;
    "library" Public 16.0 9.0 2.8 true;
    "music room" Public 18.0 11.0 3.0 true;
    "study" Private 9.5 6.6 2.2 true;
    "bedroom" Private 12.0 8.5 2.6 true;
    "main bedroom" Private 17.0 12.0 3.2 true;
    "single bedroom" Private 9.0 6.8 2.3 true;
    "nursery" Private 9.0 6.8 2.3 true;
    "playroom" Private 13.0 8.0 2.6 true;
    "bathroom" Wet 5.6 4.0 1.65 false;
    "en suite" Wet 5.2 3.6 1.6 false;
    "toilet" Wet 2.4 1.5 0.95 false;
    "wardrobe" Service 5.0 3.0 1.5 false;
    "utility room" Service 5.0 3.2 1.6 false;
    "pantry" Service 3.6 2.0 1.2 false;
    "store" Service 5.0 2.5 1.3 false;
    "garage" Service 20.0 16.5 3.0 false;
    "home cinema" Service 20.0 13.0 3.2 false;
    "gym" Service 20.0 12.0 3.0 true;
    "spa" Wet 18.0 11.0 2.8 false;
    "wine cellar" Service 7.0 4.0 1.7 false;
    "studio" Private 18.0 10.0 2.9 true;
    "study bedroom" Private 13.0 9.5 2.6 true;
    "shared kitchen" Public 22.0 14.0 3.0 true;
    "common room" Public 34.0 20.0 3.8 true;
    "study room" Public 26.0 15.0 3.2 true;
    "laundry" Service 11.0 6.0 2.0 false;
    "reception" Public 26.0 15.0 3.4 true;
    "great hall" Public 46.0 26.0 4.6 true;
    "solar" Private 24.0 13.0 3.2 true;
    "buttery" Service 9.0 5.0 2.0 false;
    "medieval pantry" Service 9.0 5.0 2.0 false;
    "hearth room" Public 26.0 13.0 3.2 true;
    "chamber" Private 14.0 8.0 2.5 true;
    "loft chamber" Private 14.0 7.5 2.4 true;
    "byre" Service 22.0 12.0 3.2 false;
    "shop" Public 18.0 10.0 2.8 true;
    "workshop" Service 16.0 9.0 2.6 false;
    "medieval kitchen" Public 13.0 7.0 2.4 false;
    "chapel" Public 16.0 9.0 2.8 true;
    "fauces" Pass 7.0 4.0 1.5 false;
    "tablinum" Public 18.0 10.0 2.8 false;
    "triclinium" Public 20.0 12.0 3.0 false;
    "cubiculum" Private 8.5 5.0 2.0 false;
    "taberna" Public 15.0 9.0 2.6 true;
    "culina" Service 9.0 5.0 2.0 false;
    "ancestral hall" Public 28.0 16.0 3.6 true;
    "wing room" Private 14.0 8.0 2.6 true;
    "gatehouse" Pass 8.0 4.5 1.8 false;
    "reception hall" Public 26.0 15.0 3.4 true;
    "salon" Public 22.0 12.0 2.8 true;
    "tatami room" Public 13.2 8.0 2.6 true;
    "genkan" Pass 5.0 2.8 1.5 false;
    "zashiki" Public 16.5 10.0 3.0 true;
    "court" Void 30.0 9.0 3.0 false;
    "garden" Void 30.0 6.0 2.0 false;
    "terrace" Void 14.0 5.0 2.0 false;
}

pub fn want(name: &str) -> Want {
    for w in ROOMS.iter() {
        if w.name == name {
            return *w;
        }
    }
    ROOMS[0]
}
pub fn sized(name: &str, area: f64) -> Want {
    Want { area, ..want(name) }
}
pub fn corridor(width: f64) -> Want {
    Want { fixed: width, narrow: min(width, 1.1), ..want("corridor") }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flow {
    /// Rooms open from halls and public rooms, never through a bedroom.
    Hall,
    /// Rooms open into one another, as in old houses.
    Enfilade,
    /// A walkable court joins the rooms.
    Court,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cut {
    Notch,
    Bay,
    Court,
    /// Anywhere: a corner, a recess in a side or a court. The search decides.
    Free,
}

/// A hole in the outline.
#[derive(Clone, Copy)]
pub struct Hole {
    pub name: &'static str,
    pub cut: Cut,
    pub w: f64,
    pub d: f64,
}

pub struct Brief {
    pub r: [f64; 4],
    /// Sides without windows: south, east, north, west.
    pub blind: [bool; 4],
    pub wants: Vec<Want>,
    pub holes: Vec<Hole>,
    /// Going length of a straight stair in its own hall, or 0.
    pub stair: f64,
    /// Name of the room that holds the stair.
    pub stair_room: &'static str,
    /// True where a lift stands in the stair hall, which widens it.
    pub lift: bool,
    /// Set for upper storeys: the stair and holes of the storey below.
    pub pins: Option<Pins>,
    pub flow: Flow,
    /// How far floor beams reach.
    pub span: f64,
    /// True if the way in is on the south side.
    pub entry: bool,
    /// Wet rooms of the storey below.
    pub wet: Vec<[f64; 4]>,
    /// The storey draws holes of its own, over any stair below.
    pub free: bool,
    /// Open air in the storey below.
    pub under: Vec<[f64; 4]>,
    /// What a bend in the plan may leave of a width along it.
    pub squeeze: f64,
}

#[derive(Clone)]
pub struct Pins {
    pub core: Option<Core>,
    pub holes: Vec<[f64; 4]>,
}

/// The stair hall. The flight climbs in the positive direction.
#[derive(Clone, Copy)]
pub struct Core {
    pub r: [f64; 4],
    /// True if the flight runs along y.
    pub up: bool,
    /// True if the flight is on the high side of the hall.
    pub high: bool,
    pub run: f64,
}
pub const CORE_WIDE: f64 = 2.2;

/// What a lift car and its shaft add to the width of a stair hall.
pub const LIFT_WIDE: f64 = 2.53;
pub const STAIR_WIDE: f64 = 0.95;
pub const LANDING: f64 = 1.16;

#[derive(Clone, Copy)]
pub struct Placed {
    pub want: Want,
    pub r: [f64; 4],
}
impl Placed {
    pub fn area(&self) -> f64 {
        (self.r[2] - self.r[0]) * (self.r[3] - self.r[1])
    }
}

/// A door. `b` is `ANY` for a door to the street.
#[derive(Clone, Copy)]
pub struct Gate {
    pub a: usize,
    pub b: usize,
    /// The wall runs along y if true.
    pub up: bool,
    pub pos: f64,
    pub mid: f64,
    pub w: f64,
    /// A wide opening without a leaf.
    pub open: bool,
}

#[derive(Clone)]
pub struct Layout {
    pub rooms: Vec<Placed>,
    pub gates: Vec<Gate>,
    pub pins: Pins,
    /// Needs that are not met.
    pub broken: usize,
    pub cost: f64,
}

#[derive(Clone, Copy)]
pub struct Shared {
    pub up: bool,
    pub pos: f64,
    pub lo: f64,
    pub hi: f64,
}

/// The wall that two rectangles share.
pub fn shared(a: &[f64; 4], b: &[f64; 4]) -> Option<Shared> {
    let e = 1e-6;
    let near = |p: f64, q: f64| p - q < e && q - p < e;
    let (ylo, yhi) = (max(a[1], b[1]), min(a[3], b[3]));
    if yhi - ylo > 0.05 {
        if near(a[2], b[0]) {
            return Some(Shared { up: true, pos: a[2], lo: ylo, hi: yhi });
        }
        if near(a[0], b[2]) {
            return Some(Shared { up: true, pos: a[0], lo: ylo, hi: yhi });
        }
    }
    let (xlo, xhi) = (max(a[0], b[0]), min(a[2], b[2]));
    if xhi - xlo > 0.05 {
        if near(a[3], b[1]) {
            return Some(Shared { up: false, pos: a[3], lo: xlo, hi: xhi });
        }
        if near(a[1], b[3]) {
            return Some(Shared { up: false, pos: a[1], lo: xlo, hi: xhi });
        }
    }
    None
}

/// The part of a wall of the stair hall where a door does not meet the
/// flight.
fn clear_of_stair(c: &Core, s: Shared) -> Shared {
    let (side, lo) = if c.up { (if c.high { c.r[2] } else { c.r[0] }, c.r[1]) } else { (if c.high { c.r[3] } else { c.r[1] }, c.r[0]) };
    if s.up != c.up || s.pos - side > 1e-6 || side - s.pos > 1e-6 {
        return s;
    }
    let (p, q) = (lo + LANDING, lo + LANDING + c.run);
    let first = Shared { hi: min(s.hi, p), ..s };
    let second = Shared { lo: max(s.lo, q), ..s };
    if first.hi - first.lo > second.hi - second.lo { first } else { second }
}

#[derive(Clone)]
struct Gene {
    order: Vec<usize>,
    bits: [u8; 64],
    at: [f64; 12],
}

fn overlap(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] < b[2] - 1e-6 && b[0] < a[2] - 1e-6 && a[1] < b[3] - 1e-6 && b[1] < a[3] - 1e-6
}

/// Slides a length into a stretch, and leaves room for a real room or
/// nothing on each side.
fn settle(lo: f64, hi: f64, l: f64, t: f64, gap: f64) -> f64 {
    let free = hi - lo - l;
    if free < gap {
        return if t < 0.5 { lo } else { hi - l };
    }
    let mut a = t * free;
    if a < gap {
        a = if a < gap / 2.0 { 0.0 } else { gap };
    }
    if free - a < gap {
        a = if free - a < gap / 2.0 || free < 2.0 * gap { free } else { free - gap };
    }
    lo + a
}

fn pin(b: &Brief, g: &Gene) -> Pins {
    if let (Some(p), false) = (&b.pins, b.free) {
        return p.clone();
    }
    let r = b.r;
    let mut holes = Vec::new();
    for i in 0..b.holes.len() {
        let h = b.holes[i];
        let k = g.bits[60 + i % 3];
        let (w, d) = (h.w, h.d);
        holes.push(match h.cut {
            Cut::Free => {
                // The area is fixed by the rooms, and the search finds the
                // side, the place and the proportion.
                let (rw, rd) = (r[2] - r[0], r[3] - r[1]);
                let area = w * d;
                let mut x = root(area * lerp(0.35, 2.6, g.at[4 + 2 * (i % 4)]));
                x = limit(x, area / (rd * 0.72), rw * 0.72);
                x = max(1.5, (x / 0.6 + 0.5).floor() * 0.6);
                let y = min(max(1.5, (area / x / 0.6 + 0.5).floor() * 0.6), rd * 0.8);
                let t = g.at[5 + 2 * (i % 4)];
                let side = if k % 7 == 6 && min(x, y) >= 3.6 && rw - x > 7.0 && rd - y > 7.0 { 4 } else { k % 4 };
                let snap = |a: f64, o: f64| o + ((a - o) / 0.6 + 0.5).floor() * 0.6;
                let (u, v) = match side {
                    0 => (snap(settle(r[0], r[2], x, t, 3.0), r[0]), r[1]),
                    1 => (r[2] - x, snap(settle(r[1], r[3], y, t, 3.0), r[1])),
                    2 => (snap(settle(r[0], r[2], x, t, 3.0), r[0]), r[3] - y),
                    3 => (r[0], snap(settle(r[1], r[3], y, t, 3.0), r[1])),
                    _ => (settle(r[0] + 3.0, r[2] - 3.0, x, t, 0.6), settle(r[1] + 3.0, r[3] - 3.0, y, g.at[3], 0.6)),
                };
                let near = |a: f64, e: f64| if a - e < 0.9 && e - a < 0.9 { e } else { a };
                [near(u, r[0]), near(v, r[1]), near(u + x, r[2]), near(v + y, r[3])]
            }
            Cut::Notch => {
                let x = if k & 1 == 0 { r[0] } else { r[2] - w };
                let y = if k & 2 == 0 { r[1] } else { r[3] - d };
                [x, y, x + w, y + d]
            }
            Cut::Bay => {
                let x = (r[0] + r[2] - w) / 2.0;
                let y = if k & 2 == 0 { r[3] - d } else { r[1] };
                [x, y, x + w, y + d]
            }
            Cut::Court => {
                let x = settle(r[0] + 2.6, r[2] - 2.6, w, 0.35 + 0.3 * g.at[2], 0.0);
                let y = settle(r[1] + 2.6, r[3] - 2.6, d, 0.3 + 0.4 * g.at[3], 0.0);
                [x, y, x + w, y + d]
            }
        });
    }
    let mut core = None;
    if let Some(p) = &b.pins {
        core = p.core;
    } else if b.stair > 0.0 {
        let up = g.bits[58] & 1 == 0;
        let long = b.stair + 2.0 * LANDING;
        let wide = CORE_WIDE + if b.lift { LIFT_WIDE } else { 0.0 };
        let (w, d) = if up { (wide, long) } else { (long, wide) };
        let x = settle(r[0], r[2], w, g.at[0], 2.5);
        let y = settle(r[1], r[3], d, g.at[1], 2.5);
        core = Some(Core { r: [x, y, x + w, y + d], up, high: g.bits[59] & 1 == 0, run: b.stair });
    }
    Pins { core, holes }
}

/// Cuts what the pins leave into rectangles.
fn carve(r: [f64; 4], pins: &Vec<[f64; 4]>, bits: &[u8; 64], n: &mut usize, out: &mut Vec<[f64; 4]>) {
    let mut cuts: Vec<(bool, f64)> = Vec::new();
    let mut hit = false;
    for p in pins.iter() {
        if !overlap(p, &r) {
            continue;
        }
        hit = true;
        for (up, v) in [(true, p[0]), (true, p[2]), (false, p[1]), (false, p[3])] {
            let (lo, hi) = if up { (r[0], r[2]) } else { (r[1], r[3]) };
            if v < lo + 1e-6 || v > hi - 1e-6 {
                continue;
            }
            let mut fine = true;
            for q in pins.iter() {
                let (a, c) = if up { (q[0], q[2]) } else { (q[1], q[3]) };
                if overlap(q, &r) && v > a + 1e-6 && v < c - 1e-6 {
                    fine = false;
                }
            }
            if fine {
                cuts.push((up, v));
            }
        }
    }
    if !hit {
        out.push(r);
        return;
    }
    if cuts.is_empty() {
        return;
    }
    let (up, v) = cuts[bits[40 + *n % 14] as usize % cuts.len()];
    *n += 1;
    if up {
        carve([r[0], r[1], v, r[3]], pins, bits, n, out);
        carve([v, r[1], r[2], r[3]], pins, bits, n, out);
    } else {
        carve([r[0], r[1], r[2], v], pins, bits, n, out);
        carve([r[0], v, r[2], r[3]], pins, bits, n, out);
    }
}

/// The area of each room with the rooms that open only from it.
fn weights(b: &Brief) -> Vec<f64> {
    let mut all = Vec::new();
    for w in b.wants.iter() {
        all.push(w.area);
    }
    for w in b.wants.iter() {
        if w.only != ANY {
            all[w.only] += w.area;
        }
    }
    all
}

/// A room and the rooms that belong to it: those stand in a strip along one
/// of its sides, so that each has a wall in common with it.
fn suite(b: &Brief, heavy: &Vec<f64>, i: usize, r: [f64; 4], bit: usize, out: &mut Vec<Placed>) {
    let mut own: Vec<usize> = Vec::new();
    for j in 0..b.wants.len() {
        if b.wants[j].only == i {
            own.push(j);
        }
    }
    if own.is_empty() {
        out[i].r = r;
        return;
    }
    let all = heavy[i];
    let part = 1.0 - b.wants[i].area / all;
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    // The strip is as wide as its rooms need, even if the main room gives way.
    let mut narrow = 0.0;
    for j in own.iter() {
        narrow = max(narrow, b.wants[*j].narrow + 0.02);
    }
    let part = if bit % 4 < 2 { max(part, min(0.5, narrow / b.squeeze / w)) } else { max(part, min(0.5, narrow / d)) };
    let mut inner = 0.0;
    for j in own.iter() {
        inner += b.wants[*j].area;
    }
    let (main, strip) = match bit % 4 {
        0 => ([r[0], r[1], r[2] - w * part, r[3]], [r[2] - w * part, r[1], r[2], r[3]]),
        1 => ([r[0] + w * part, r[1], r[2], r[3]], [r[0], r[1], r[0] + w * part, r[3]]),
        2 => ([r[0], r[1], r[2], r[3] - d * part], [r[0], r[3] - d * part, r[2], r[3]]),
        _ => ([r[0], r[1] + d * part, r[2], r[3]], [r[0], r[1], r[2], r[1] + d * part]),
    };
    out[i].r = main;
    let mut from = 0.0;
    for j in own.iter() {
        let to = from + b.wants[*j].area / inner;
        out[*j].r = if bit % 4 < 2 {
            [strip[0], lerp(strip[1], strip[3], from), strip[2], lerp(strip[1], strip[3], to)]
        } else {
            [lerp(strip[0], strip[2], from), strip[1], lerp(strip[0], strip[2], to), strip[3]]
        };
        from = to;
    }
}

fn split(b: &Brief, heavy: &Vec<f64>, list: &[usize], r: [f64; 4], bits: &[u8; 64], n: &mut usize, out: &mut Vec<Placed>) {
    if list.len() == 1 {
        let bit = bits[(*n + list[0]) % 40] as usize;
        suite(b, heavy, list[0], r, bit >> 4, out);
        return;
    }
    let bit = bits[*n % 40] as usize;
    *n += 1;
    let k = 1 + (bit >> 2) % (list.len() - 1);
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    let mut across = w > d;
    if bit & 3 == 0 {
        across = !across;
    }
    let long = if across { w } else { d };
    let sum = |l: &[usize]| -> f64 {
        let mut s = 0.0;
        for i in l.iter() {
            s += heavy[*i];
        }
        s
    };
    let (p, q) = (sum(&list[..k]), sum(&list[k..]));
    let mut at = long * p / (p + q);
    if k == 1 && b.wants[list[0]].fixed > 0.0 {
        at = b.wants[list[0]].fixed;
    } else if k + 1 == list.len() && b.wants[list[k]].fixed > 0.0 {
        at = long - b.wants[list[k]].fixed;
    }
    at = limit(at, 0.3, max(0.3, long - 0.3));
    if across {
        split(b, heavy, &list[..k], [r[0], r[1], r[0] + at, r[3]], bits, n, out);
        split(b, heavy, &list[k..], [r[0] + at, r[1], r[2], r[3]], bits, n, out);
    } else {
        split(b, heavy, &list[..k], [r[0], r[1], r[2], r[1] + at], bits, n, out);
        split(b, heavy, &list[k..], [r[0], r[1] + at, r[2], r[3]], bits, n, out);
    }
}

fn toll(flow: Flow, z: Zone) -> f64 {
    match z {
        Zone::Pass => 1.0,
        Zone::Void => if flow == Flow::Court { 1.0 } else { 1.0e6 },
        Zone::Public => 2.6,
        Zone::Service => if flow == Flow::Enfilade { 5.0 } else { 9.0 },
        Zone::Private => if flow == Flow::Enfilade { 5.0 } else { 1.0e6 },
        Zone::Wet => 1.0e6,
    }
}

/// Draws a plan and adds up what is wrong with it. Costs only grow, so a plan
/// that has reached `most` before its doors are found is handed back as it is.
fn draw(b: &Brief, heavy: &Vec<f64>, g: &Gene, most: f64) -> Layout {
    let pins = pin(b, g);
    let mut rooms: Vec<Placed> = Vec::new();
    for w in b.wants.iter() {
        rooms.push(Placed { want: *w, r: [0.0; 4] });
    }
    let mut fixed: Vec<[f64; 4]> = Vec::new();
    let core_at = rooms.len();
    if let Some(c) = &pins.core {
        fixed.push(c.r);
    }
    for h in pins.holes.iter() {
        fixed.push(*h);
    }
    let mut cost = 0.0;
    let mut broken = 0;
    for i in 0..fixed.len() {
        for j in 0..i {
            if overlap(&fixed[i], &fixed[j]) {
                return Layout { rooms, gates: Vec::new(), pins, broken: 99, cost: 1.0e6 };
            }
        }
    }
    let mut regions = Vec::new();
    let mut n = 0;
    carve(b.r, &fixed, &g.bits, &mut n, &mut regions);
    let size = |r: &[f64; 4]| (r[2] - r[0]) * (r[3] - r[1]);
    let mut total = 0.0;
    for r in regions.iter() {
        total += size(r);
    }
    let mut asked = 0.0;
    for w in b.wants.iter() {
        asked += w.area;
    }
    let scale = total / max(asked, 1.0);
    // Rooms that open only from another go where that one goes.
    let mut order: Vec<usize> = Vec::new();
    for i in g.order.iter() {
        if b.wants[*i].only == ANY {
            order.push(*i);
        }
    }
    if regions.len() > order.len() {
        return Layout { rooms, gates: Vec::new(), pins, broken: 99, cost: 1.0e6 };
    }
    // Hand the rooms to the regions in order.
    let mut at = 0;
    let mut bit = 0;
    for j in 0..regions.len() {
        let room_for = size(&regions[j]);
        let from = at;
        let mut sum = 0.0;
        while at < order.len() {
            let left = order.len() - at;
            if j + 1 < regions.len() {
                let t = heavy[order[at]] * scale;
                if at > from && (sum + t * 0.5 > room_for || left <= regions.len() - 1 - j) {
                    break;
                }
                sum += t;
            }
            at += 1;
        }
        split(b, heavy, &order[from..at], regions[j], &g.bits, &mut bit, &mut rooms);
    }
    if let Some(c) = &pins.core {
        rooms.push(Placed { want: want(b.stair_room), r: c.r });
    }
    for i in 0..pins.holes.len() {
        let name = if i < b.holes.len() { b.holes[i].name } else { "court" };
        rooms.push(Placed { want: want(name), r: pins.holes[i] });
    }

    // Size and shape.
    let count = rooms.len();
    for i in 0..core_at {
        let w = rooms[i].want;
        let r = rooms[i].r;
        let (x, y) = (r[2] - r[0], r[3] - r[1]);
        let (short, long) = (min(x, y), max(x, y));
        let a = x * y;
        if w.fixed == 0.0 {
            if a < w.least - 1e-6 {
                broken += 1;
                cost += 50.0 + 60.0 * (1.0 - a / w.least);
            }
            let off = a / w.area - 1.0;
            cost += off * off * if off > 0.0 { 5.0 } else { 14.0 };
            let most = match w.zone {
                Zone::Wet => 2.3,
                Zone::Pass => 5.0,
                Zone::Service => 2.4,
                _ => 1.7,
            };
            if long / short > most {
                cost += (long / short - most) * 9.0;
            }
            if short > b.span {
                cost += (short - b.span) * 5.0;
            }
        } else {
            cost += max(0.0, long - 9.0) * 1.5 + a * 0.15;
        }
        let short = if w.fixed == 0.0 { min(x * b.squeeze, y) } else { short };
        if short < w.narrow - 1e-6 {
            broken += 1;
            cost += 50.0 + 60.0 * (w.narrow - short);
        }
        if w.zone == Zone::Wet && !b.wet.is_empty() {
            let mut over = false;
            for q in b.wet.iter() {
                over = over || overlap(q, &r);
            }
            if !over {
                cost += 2.0;
            }
        }
    }

    if cost >= most {
        return Layout { rooms, gates: Vec::new(), pins, broken, cost };
    }
    // Daylight, from the outline and from holes in it.
    for i in 0..core_at {
        let w = rooms[i].want;
        if !w.light {
            continue;
        }
        let r = rooms[i].r;
        let mut best = 0.0;
        let e = 1e-6;
        if !b.blind[0] && r[1] < b.r[1] + e {
            best = max(best, r[2] - r[0]);
        }
        if !b.blind[1] && r[2] > b.r[2] - e {
            best = max(best, r[3] - r[1]);
        }
        if !b.blind[2] && r[3] > b.r[3] - e {
            best = max(best, r[2] - r[0]);
        }
        if !b.blind[3] && r[0] < b.r[0] + e {
            best = max(best, r[3] - r[1]);
        }
        for h in pins.holes.iter() {
            if let Some(s) = shared(&r, h) {
                best = max(best, s.hi - s.lo);
            }
        }
        let need = max(1.5, (r[2] - r[0]) * (r[3] - r[1]) * if b.free { 0.105 } else { 0.075 });
        if best < need {
            broken += 1;
            cost += 50.0 + 12.0 * (need - best);
        }
    }

    if cost >= most {
        return Layout { rooms, gates: Vec::new(), pins, broken, cost };
    }
    // Which rooms can have a door between them.
    let wide = 0.95;
    let mut wall: Vec<Option<Shared>> = Vec::new();
    for i in 0..count {
        for j in 0..count {
            let mut s = None;
            if j < i {
                s = wall[j * count + i];
            } else if i != j {
                s = shared(&rooms[i].r, &rooms[j].r);
                if let (Some(c), Some(t)) = (&pins.core, s) {
                    if i == core_at || j == core_at {
                        s = Some(clear_of_stair(c, t));
                    }
                }
                if let Some(t) = s {
                    if t.hi - t.lo < wide + 0.16 {
                        s = None;
                    }
                }
            }
            wall.push(s);
        }
    }

    // The way in.
    let mut gates: Vec<Gate> = Vec::new();
    let mut start = ANY;
    if b.entry {
        let mut best = 1.0e9;
        for i in 0..count {
            let z = rooms[i].want.zone;
            let r = rooms[i].r;
            if r[1] > b.r[1] + 1e-6 || z == Zone::Void {
                continue;
            }
            let mut s = Shared { up: false, pos: r[1], lo: r[0], hi: r[2] };
            if let Some(c) = &pins.core {
                if i == core_at {
                    s = clear_of_stair(c, s);
                }
            }
            if s.hi - s.lo < 1.35 {
                continue;
            }
            let t = match z {
                Zone::Pass => 0.0,
                Zone::Public => if b.flow == Flow::Enfilade { 1.0 } else { 19.0 },
                Zone::Service => 25.0,
                _ => 60.0,
            };
            if t < best {
                best = t;
                start = i;
                let mid = if i == core_at && s.hi - s.lo < 2.4 { (s.lo + s.hi) / 2.0 } else if z == Zone::Public && s.hi - s.lo > 2.8 { s.lo + 1.05 } else { (s.lo + s.hi) / 2.0 };
                gates.truncate(0);
                gates.push(Gate { a: i, b: ANY, up: false, pos: r[1], mid, w: 1.05, open: false });
            }
        }
        if start == ANY || best > 20.0 {
            broken += 1;
            cost += 90.0;
        } else {
            cost += best;
        }
    } else if pins.core.is_some() {
        start = core_at;
    }
    if start == ANY {
        start = 0;
    }

    if cost >= most {
        return Layout { rooms, gates: Vec::new(), pins, broken, cost };
    }
    // Shortest ways from there, which bedrooms and bathrooms may not carry.
    let mut far: Vec<f64> = vec![1.0e9; count];
    let mut from: Vec<usize> = vec![ANY; count];
    let mut done: Vec<bool> = vec![false; count];
    far[start] = 0.0;
    for _ in 0..count {
        let mut i = ANY;
        for k in 0..count {
            if !done[k] && far[k] < 1.0e8 && (i == ANY || far[k] < far[i]) {
                i = k;
            }
        }
        if i == ANY {
            break;
        }
        done[i] = true;
        for j in 0..count {
            let owned = j < core_at && rooms[j].want.only != ANY;
            if done[j] || wall[i * count + j].is_none() || (owned && rooms[j].want.only != i) {
                continue;
            }
            // Rooms owned by another lead nowhere.
            if i < core_at && rooms[i].want.only != ANY {
                continue;
            }
            let t = if owned { 0.5 } else { toll(b.flow, rooms[i].want.zone) };
            if far[i] + t < far[j] {
                far[j] = far[i] + t;
                from[j] = i;
            }
        }
    }
    for i in 0..count {
        let z = rooms[i].want.zone;
        if i == start {
            continue;
        }
        if z == Zone::Void && b.flow != Flow::Court {
            // A garden needs a door from somewhere pleasant.
            continue;
        }
        if far[i] > 1.0e5 {
            broken += 1;
            cost += 85.0;
            continue;
        }
        cost += far[i] * 0.5;
        if let Some(s) = wall[from[i] * count + i] {
            let p = from[i];
            let (za, zb) = (rooms[p].want.zone, z);
            let social = (za == Zone::Public || za == Zone::Pass) && zb == Zone::Public && rooms[i].want.name != "library";
            let long = s.hi - s.lo;
            let open = social && b.flow != Flow::Enfilade && long > 2.2 && za == Zone::Public;
            let w = if open { min(long - 0.8, 2.4) } else { wide };
            // Doors stand near a corner, so that furniture has a wall.
            let mid = if open || long < 1.9 { (s.lo + s.hi) / 2.0 } else {
                let c = if s.up { (rooms[i].r[1] + rooms[i].r[3]) / 2.0 } else { (rooms[i].r[0] + rooms[i].r[2]) / 2.0 };
                if (s.lo + s.hi) / 2.0 < c { s.lo + w / 2.0 + 0.22 } else { s.hi - w / 2.0 - 0.22 }
            };
            gates.push(Gate { a: p, b: i, up: s.up, pos: s.pos, mid, w, open });
        }
    }

    // What stands over open air has to be carried, and what lies open over
    // rooms wants a door from a room worth leaving.
    if b.free {
        for i in 0..core_at + 1 {
            if i == core_at && pins.core.is_none() {
                continue;
            }
            let r = rooms[i].r;
            for u in b.under.iter() {
                let (x, y) = (min(r[2], u[2]) - max(r[0], u[0]), min(r[3], u[3]) - max(r[1], u[1]));
                if x > 0.0 && y > 0.0 {
                    cost += x * y * if rooms[i].want.zone == Zone::Wet { 0.5 } else { 0.06 };
                }
            }
        }
    }
    if b.free || !b.under.is_empty() {
        for v in 0..pins.holes.len() {
            let v = count - pins.holes.len() + v;
            let mut best = 0.0;
            let mut pick = ANY;
            for i in 0..core_at {
                let w = rooms[i].want;
                let k = match w.zone {
                    Zone::Public => 3.0,
                    Zone::Private => 2.0,
                    Zone::Pass => 1.0,
                    _ => 0.0,
                };
                if let (Some(s), true) = (wall[i * count + v], k > 0.0 && w.only == ANY) {
                    let t = k * min(s.hi - s.lo, 4.0);
                    if s.hi - s.lo > 1.4 && t > best {
                        best = t;
                        pick = i;
                    }
                }
            }
            if pick == ANY {
                cost += 5.0;
            } else if let Some(s) = wall[pick * count + v] {
                gates.push(Gate { a: pick, b: v, up: s.up, pos: s.pos, mid: (s.lo + s.hi) / 2.0, w: 1.0, open: false });
            }
        }
    }

    // Rooms with a place of their own in the plan.
    for i in 0..core_at {
        let r = rooms[i].r;
        let (south, north) = (r[1] < b.r[1] + 1e-6, r[3] > b.r[3] - 1e-6);
        cost += match rooms[i].want.name {
            "shop" | "taberna" | "garage" | "reception" | "gatehouse" => if south { 0.0 } else { 16.0 },
            "ancestral hall" | "tablinum" => if north { 0.0 } else { 16.0 },
            // Morning light for bedrooms, as Vitruvius asks (VI.4).
            "main bedroom" | "library" => if r[2] > b.r[2] - 1e-6 { 0.0 } else { 0.8 },
            _ => 0.0,
        };
    }
    // The storey above needs walls for its doors around the stair hall.
    if let (Some(c), None) = (&pins.core, &b.pins) {
        let mut free = 0.0;
        for q in 0..4 {
            let r = c.r;
            let (edge, l) = match q {
                0 => (r[1] < b.r[1] + 1e-6, r[2] - r[0]),
                1 => (r[2] > b.r[2] - 1e-6, r[3] - r[1]),
                2 => (r[3] > b.r[3] - 1e-6, r[2] - r[0]),
                _ => (r[0] < b.r[0] + 1e-6, r[3] - r[1]),
            };
            let flight = (q % 2 == 1) == c.up && (q == 1 || q == 2) == c.high;
            if !edge {
                free += if flight { 2.0 } else { l };
            }
        }
        if b.flow == Flow::Hall {
            cost += max(0.0, 9.9 - free) * 14.0;
        }
    }

    // Rooms that like to touch.
    for (a, c, k) in [("kitchen", "dining room", 7.0), ("living room", "dining room", 3.0), ("kitchen", "utility room", 2.0),
        ("great hall", "cross passage", 6.0), ("cross passage", "buttery", 3.0), ("cross passage", "medieval pantry", 3.0),
        ("great room", "kitchen", 5.0), ("main bedroom", "wardrobe", 3.0), ("shared kitchen", "common room", 4.0)] {
        for i in 0..core_at {
            if rooms[i].want.name != a {
                continue;
            }
            for j in 0..core_at {
                if rooms[j].want.name != c {
                    continue;
                }
                match wall[i * count + j] {
                    None => cost += k,
                    Some(s) => {
                        let mut have = false;
                        for g in gates.iter() {
                            have = have || (g.a == i && g.b == j) || (g.a == j && g.b == i);
                        }
                        if !have && rooms[i].want.zone != Zone::Private {
                            let w = if s.hi - s.lo > 2.6 && c == "dining room" { 1.7 } else { wide };
                            gates.push(Gate { a: i, b: j, up: s.up, pos: s.pos, mid: (s.lo + s.hi) / 2.0, w, open: w > 1.0 });
                        }
                    }
                }
            }
        }
    }
    Layout { rooms, gates, pins, broken, cost }
}

/// Searches for the best plan. `effort` is the number of tries.
pub fn solve(b: &Brief, effort: usize, rng: &mut Rng) -> Layout {
    let n = b.wants.len();
    let mut loose = false;
    for h in b.holes.iter() {
        loose = loose || h.cut == Cut::Free;
    }
    let heavy = weights(b);
    let mut top: Option<Layout> = None;
    let turns = 3;
    for turn in 0..turns + 2 {
        if let (Some(l), true) = (&top, turn >= turns) {
            // A brief that is far from fitting needs another outline, not more tries.
            if l.broken == 0 || l.broken > 2 {
                break;
            }
        }
        // Two searches that agree the rooms fit are enough, and one that misses
        // by far will not be saved by a second.
        if let Some(l) = &top {
            if turn == 2 && l.broken == 0 || l.broken > 3 {
                break;
            }
        }
        let mut g = Gene { order: Vec::new(), bits: [0; 64], at: [0.0; 12] };
        for i in 0..12 {
            g.at[i] = rng.unit();
        }
        for i in 0..n {
            g.order.push(i);
        }
        for i in 1..n {
            g.order.swap(i, rng.below(i + 1));
        }
        for i in 0..64 {
            g.bits[i] = rng.below(256) as u8;
        }
        let mut now = draw(b, &heavy, &g, 1.0e12);
        let tries = effort / turns;
        let mut low = now.cost;
        let mut stale = 0;
        for t in 0..tries {
            let heat = 26.0 * (1.0 - t as f64 / tries as f64);
            let mut h = g.clone();
            for _ in 0..1 + rng.below(2) {
                match rng.below(8) {
                    0 | 1 | 2 => {
                        if n > 1 {
                            h.order.swap(rng.below(n), rng.below(n));
                        }
                    }
                    3 | 4 | 5 => h.bits[rng.below(n + 2)] = rng.below(256) as u8,
                    6 => h.bits[40 + rng.below(23)] = rng.below(256) as u8,
                    _ => {
                        let i = rng.below(if loose { 4 + 2 * b.holes.len().min(4) } else { 4 });
                        // Now a leap, now a nudge.
                        h.at[i] = if rng.chance(0.5) { rng.unit() } else { limit(h.at[i] + rng.range(-0.12, 0.12), 0.0, 1.0) };
                    }
                }
            }
            // The worst cost that would still be taken. Near the end of a stale
            // search nothing is taken early, so the dice fall as they always did.
            let last = stale >= 900 && t * 2 > tries;
            let mut most = 1.0e12;
            if !last {
                most = now.cost + heat * rng.unit() * rng.unit();
            }
            let next = draw(b, &heavy, &h, most);
            stale += 1;
            if next.cost < low {
                low = next.cost;
                stale = 0;
            }
            // Once cool, a search that finds nothing new is done.
            if stale > 900 && t * 2 > tries {
                break;
            }
            if last {
                most = now.cost + heat * rng.unit() * rng.unit();
            }
            if next.cost < most {
                g = h;
                now = next;
                let better = match &top {
                    None => true,
                    Some(l) => now.cost < l.cost,
                };
                if better {
                    top = Some(now.clone());
                }
            }
        }
        if top.is_none() {
            top = Some(now);
        }
    }
    top.unwrap()
}
