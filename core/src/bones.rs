//! Follows the weight of a finished building down to the ground.
//!
//! The walls and columns that were drawn are read back, not the ones that were
//! meant. Every floor and roof is laid between them, every load is passed to
//! the support that would take it, and from there to whatever stands below. For
//! each floor, wall, column and footing a buildable member is then chosen from
//! published sizes, and the building fails where none fits the space it has.
//!
//! Loads are those of New York City (2022 Building Code, chapter 16) on medium
//! dense sand. This is a first sizing for a design study. It does not replace a
//! structural engineer: joints, reinforcement, uplift, progressive collapse and
//! the real soil are not in it.

use crate::math::*;
use crate::model::*;

/// The three things that may be said about the structure of a model. Every
/// model carries one of them as the fact "Structure verdict". Nothing else in
/// the program may claim that a design meets its rules while the verdict is
/// the third one.
pub const STANDS: &str = "Calculated and stands";
pub const FAILS: &str = "Calculated and fails";
pub const PICTURE: &str = "Not calculated, therefore a picture and not a building";

/// Sets a fact, in the place of one of the same name.
fn only(m: &mut Model, key: &str, value: String) {
    for f in m.facts.iter_mut() {
        if f.0 == key {
            f.1 = value;
            return;
        }
    }
    m.fact(key, value);
}

/// Says that the structure of this model was never calculated, and why. A
/// model in that state is a picture: it may not be called a building and no
/// rule of it may be called met.
pub fn uncounted(m: &mut Model, why: &str) {
    only(m, "Structure", format!("Not calculated: {}", why));
    only(m, "Structure verdict", format!("{}: {}", PICTURE, why));
}

/// Reads the checks of the structure back and says plainly what they came to:
/// how many places were measured, and for each rule that failed, what failed,
/// in how many places, and by how much at the worst of them.
fn told(m: &mut Model) {
    let (mut tested, mut failed) = (0, 0);
    let mut bad: Vec<String> = Vec::new();
    for c in m.checks.iter() {
        if !c.rule.starts_with("struct.") {
            continue;
        }
        tested += c.tested;
        failed += c.failed;
        if c.failed == 0 {
            continue;
        }
        let r = crate::rules::rule(c.rule);
        // How far the worst place is past its limit, as a factor.
        let over = if r.low { c.worst / max(size(r.bound), 1e-9) } else { max(size(r.bound), 1e-9) / max(c.worst, 1e-9) };
        bad.push(format!("{} in {} of {} places, worst {} times its limit", c.rule.trim_start_matches("struct."), c.failed, c.tested, tidy(over)));
    }
    if tested == 0 {
        uncounted(m, "no floor, wall, column or footing of it could be measured");
        return;
    }
    if failed == 0 {
        only(m, "Structure verdict", format!("{}: {} places measured, every one inside its limit", STANDS, tested));
        return;
    }
    let place = m.facts.iter().find(|f| f.0 == "Structure unsolved").map(|f| f.1.clone());
    let mut text = format!("{}: {}", FAILS, bad.join("; "));
    if let Some(p) = place {
        text.push_str(&format!(". Where: {}", p));
    }
    only(m, "Structure verdict", text);
}

/// One member that the building needs.
pub struct Member {
    pub storey: i32,
    /// floor, roof, wall, column or footing.
    pub part: &'static str,
    pub place: String,
    pub size: String,
    /// Span or height in metres.
    pub span: f64,
    /// Load in kN per m2 for floors, in kN for the rest.
    pub load: f64,
    /// Demand as a share of what the member can take.
    pub used: f64,
}

/// What a building may be made of.
#[derive(Clone, Copy, PartialEq)]
pub enum Trade {
    /// Timber floors and studs first, then masonry, concrete and steel.
    Light,
    /// Concrete or steel throughout.
    Frame,
    /// Before steel: stone, brick and heavy timber only.
    Old,
}

// Units: metres, kN, kN per m2.
const PSF: f64 = 0.04788;
const PSI: f64 = 6.894757;
const INCH: f64 = 0.0254;
/// Hem-Fir No. 2, NDS supplement table 4A.
const WOOD_BEND: f64 = 850.0 * PSI;
const WOOD_SHEAR: f64 = 150.0 * PSI;
const WOOD_PRESS: f64 = 1300.0 * PSI;
const WOOD_E: f64 = 1.3e6 * PSI;
const STEEL_E: f64 = 29.0e6 * PSI;
const STEEL_YIELD: f64 = 50.0e3 * PSI;
/// Medium dense sand, class 3b.
const SOIL: f64 = 287.0;

/// Joists: name, width and depth.
const JOISTS: [(&str, f64, f64); 4] = [
    ("2x6", 1.5, 5.5), ("2x8", 1.5, 7.25), ("2x10", 1.5, 9.25), ("2x12", 1.5, 11.25),
];
/// Steel beams: name, depth, second moment, section modulus, in inches.
const BEAMS: [(&str, f64, f64, f64); 11] = [
    ("W8x10", 7.89, 30.8, 7.8), ("W8x18", 8.14, 61.9, 15.2), ("W10x22", 10.17, 118.0, 23.2),
    ("W12x26", 12.22, 204.0, 33.4), ("W14x30", 13.84, 291.0, 42.0), ("W16x36", 15.86, 448.0, 56.5),
    ("W18x50", 18.0, 800.0, 88.9), ("W21x62", 21.0, 1330.0, 127.0), ("W24x76", 23.9, 2100.0, 176.0),
    ("W27x94", 26.9, 3270.0, 243.0), ("W30x108", 29.8, 4470.0, 299.0),
];

/// `x` to a power that is not negative, by square roots alone.
pub fn power(x: f64, e: f64) -> f64 {
    let mut out = 1.0;
    let mut whole = e.floor();
    let mut rest = e - whole;
    while whole > 0.5 {
        out *= x;
        whole -= 1.0;
    }
    let mut s = x;
    for _ in 0..40 {
        s = root(s);
        rest *= 2.0;
        if rest >= 1.0 {
            out *= s;
            rest -= 1.0;
        }
    }
    out
}

fn tidy(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}
fn size(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// Live load of a room in kN per m2, by what it is used for.
pub fn live(name: &str, home: bool, first: bool) -> f64 {
    let has = |w: &str| name.contains(w);
    let psf = if home {
        if has("bedroom") || has("nursery") || has("cubiculum") || has("chamber") || has("solar") {
            30.0
        } else {
            40.0
        }
    } else if has("plant") {
        75.0
    } else if has("stock") || has("store") {
        125.0
    } else if has("stack") {
        150.0
    } else if has("parking") || has("garage") || has("bicycle") {
        40.0
    } else if has("bedroom") || has("guest room") || has("living") || has("bathroom") || has("en suite") || has("kitchen") || has("wardrobe") || has("ward") || has("patient") {
        40.0
    } else if has("classroom") {
        40.0
    } else if has("operating") || has("reading") || has("treatment") || has("laborator") {
        60.0
    } else if has("corridor") || has("passage") || has("landing") || has("lift") {
        if first { 100.0 } else { 80.0 }
    } else if has("office") || has("meeting") || has("study") || has("toilet") || has("washroom") || has("cloak") || has("consult") || has("reception") {
        50.0
    } else {
        // Stairs, shops, lobbies, halls and all other places of assembly.
        100.0
    };
    psf * PSF
}

/// A wall as it was drawn, from corner to corner.
struct Run {
    /// The heaviest thing that stands on it, and what that is.
    most: (f64, &'static str, V2),
    a: V2,
    b: V2,
    t: f64,
    l: f64,
    /// Length without openings, and the part of it in pieces long enough to
    /// brace the building.
    solid: f64,
    long: f64,
    gap: f64,
    /// The longest part with no support under it.
    hang: f64,
    bears: bool,
    earth: bool,
    /// Height of its foot.
    z: f64,
    /// How high the wall goes on without a break.
    rise: f64,
    /// The two posts, if this is a beam between posts.
    posts: Option<(usize, usize)>,
    /// The wall that the far end of a beam rests on, if not a post.
    rest: Option<usize>,
    dead: f64,
    live: f64,
    /// Live load that may not be reduced.
    fixed: f64,
    /// Floor area carried.
    area: f64,
}

struct Post {
    at: V2,
    /// Where it meets the floor above.
    head: V2,
    z: f64,
    /// The element it was read from.
    what: usize,
    /// It stands on the ground, not on the storey below.
    earth: bool,
    side: f64,
    other: f64,
    mat: Mat,
    stands: bool,
    dead: f64,
    live: f64,
    fixed: f64,
    area: f64,
}

/// One storey with what holds it up.
struct Level {
    storey: i32,
    z: f64,
    runs: Vec<Run>,
    posts: Vec<Post>,
    rooms: Vec<usize>,
}

/// How a point of floor is carried: by two supports, or by one and a cantilever.
struct Bay {
    span: f64,
    reach: bool,
    /// Support, place along it, and share of the load.
    to: [(usize, f64, f64); 2],
}

/// How far along `d` a run is met, backwards below zero, and where on it.
fn meet(p: V2, d: V2, r: &Run) -> Option<(f64, f64)> {
    let (ex, ey) = (r.b.x - r.a.x, r.b.y - r.a.y);
    let k = d.x * ey - d.y * ex;
    if size(k) < 0.25 * r.l {
        return None;
    }
    let (qx, qy) = (r.a.x - p.x, r.a.y - p.y);
    let along = (qx * ey - qy * ex) / k;
    let u = (qx * d.y - qy * d.x) / k;
    let slack = 0.2 / r.l;
    if u < -slack || u > 1.0 + slack {
        return None;
    }
    Some((along, limit(u, 0.0, 1.0)))
}

/// The nearest support each way along `d`.
fn between(p: V2, d: V2, runs: &[Run]) -> [Option<(usize, f64, f64)>; 2] {
    let mut out = [None, None];
    let mut best = [1.0e9, 1.0e9];
    for (i, r) in runs.iter().enumerate() {
        if !r.bears {
            continue;
        }
        if let Some((l, u)) = meet(p, d, r) {
            for (side, l) in [(0, l), (1, -l)] {
                if l >= -0.05 && max(l, 0.0) < best[side] {
                    best[side] = max(l, 0.0);
                    out[side] = Some((i, u, max(l, 0.0)));
                }
            }
        }
    }
    out
}

fn bay(p: V2, u: V2, v: V2, skew: bool, runs: &[Run]) -> Option<Bay> {
    let mut best: Option<Bay> = None;
    // In a frame the beams may also run at a slant, as they do at corners.
    let k = 0.7071067811865476;
    let all = [u, v, p2((u.x + v.x) * k, (u.y + v.y) * k), p2((u.x - v.x) * k, (u.y - v.y) * k)];
    let ways = if skew { &all[..] } else { &all[..2] };
    let mut seen = [[None; 2]; 4];
    for (i, d) in ways.iter().enumerate() {
        seen[i] = between(p, *d, runs);
        if let [Some(a), Some(b)] = seen[i] {
            let span = a.2 + b.2;
            if best.as_ref().map_or(true, |x| span < x.span) {
                let k = if span > 0.01 { b.2 / span } else { 0.5 };
                best = Some(Bay { span, reach: false, to: [(a.0, a.1, k), (b.0, b.1, 1.0 - k)] });
            }
        }
    }
    // An end that reaches out over the last support, where that is shorter.
    for d in seen {
        for s in d {
            if let Some(a) = s {
                if best.as_ref().map_or(true, |x| if x.reach { a.2 < x.span } else { x.span > 9.0 && a.2 * 2.4 < x.span }) {
                    best = Some(Bay { span: a.2, reach: true, to: [(a.0, a.1, 1.0), (a.0, a.1, 0.0)] });
                }
            }
        }
    }
    best
}

/// Whether the ground is there, at the street or on a terrace.
fn firm(m: &Model, p: V2, z: f64) -> bool {
    z < 0.7 || m.firm.iter().any(|g| size(z - g.1) < 0.7 && inside(p, &g.0))
}

fn inside(p: V2, c: &[V2; 4]) -> bool {
    let mut sign = 0.0;
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let k = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if size(k) < 1e-9 {
            continue;
        }
        if k * sign < 0.0 {
            return false;
        }
        sign = k;
    }
    true
}

fn way(a: V2, b: V2) -> V2 {
    let l = max(dist2(a, b), 1e-9);
    p2((b.x - a.x) / l, (b.y - a.y) / l)
}

/// The points of a room that stand for equal shares of its floor.
fn grid(s: &Space) -> Vec<V2> {
    let c = &s.corners;
    let n = |l: f64| limit(ceil(l / 2.2), 2.0, 40.0) as usize;
    let (nu, nv) = (n(dist2(c[0], c[1])), n(dist2(c[1], c[2])));
    let mut out = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let (u, v) = ((i as f64 + 0.5) / nu as f64, (j as f64 + 0.5) / nv as f64);
            let (px, py) = (lerp(c[0].x, c[1].x, u), lerp(c[0].y, c[1].y, u));
            let (qx, qy) = (lerp(c[3].x, c[2].x, u), lerp(c[3].y, c[2].y, u));
            out.push(p2(lerp(px, qx, v), lerp(py, qy, v)));
        }
    }
    out
}

/// A floor or roof chosen for a span.
struct Pick {
    name: String,
    depth: f64,
    dead: f64,
}

/// The shallowest usual floor that spans `span` under `top` kN per m2 of live
/// load and `extra` of finishes, in the order that the trade prefers.
fn floor_for(trade: Trade, span: f64, reach: bool, extra: f64, top: f64, roof: bool, room: f64) -> Option<Pick> {
    // A cantilever counts as twice its length (table 1604.3, note i).
    let l = if reach { span * 2.0 } else { span };
    let mut joist: Option<Pick> = None;
    let limits = if roof { (240.0, 180.0) } else { (360.0, 240.0) };
    if trade != Trade::Frame {
        for (name, b, d) in JOISTS.iter() {
            for gap in [0.406, 0.305] {
                let (b, d) = (b * INCH, d * INCH);
                let dead = extra + 0.35;
                let (w, wl) = ((dead + top) * gap, top * gap);
                let bend = w * l * l / 8.0 / (b * d * d / 6.0);
                let shear = 1.5 * w * l / 2.0 / (b * d);
                let i = b * d * d * d / 12.0;
                let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * WOOD_E * i);
                let fits = bend <= WOOD_BEND * 1.15 && shear <= WOOD_SHEAR && bow(wl) <= l / limits.0 && bow(wl + 0.5 * dead * gap) <= l / limits.1;
                if fits && joist.is_none() && d + 0.03 <= room {
                    let how = if trade == Trade::Old { "timber joists" } else { "Hem-Fir No. 2 joists" };
                    joist = Some(Pick { name: format!("{} {} at {} mm", name, how, if gap > 0.35 { 406 } else { 305 }), depth: d + 0.03, dead });
                }
            }
        }
        if joist.is_some() {
            return joist;
        }
    }
    if trade == Trade::Light {
        // Steel beams in the depth of the floor, with joists between them.
        for (name, d, i, s) in BEAMS.iter() {
            let (d, i, s) = (d * INCH, i * INCH * INCH * INCH * INCH, s * INCH * INCH * INCH);
            for gap in [3.0, 2.0, 1.2] {
                let dead = extra + 0.5;
                let (w, wl) = ((dead + top) * gap, top * gap);
                let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * STEEL_E * i);
                if w * l * l / 8.0 / s <= STEEL_YIELD / 1.67 && bow(wl) <= l / limits.0 && bow(w) <= l / limits.1 && d + 0.03 <= room {
                    return Some(Pick { name: format!("{} steel beams at {} m with joists between", name, tidy(gap)), depth: d + 0.03, dead });
                }
            }
        }
    }
    if trade == Trade::Old && l <= 9.0 {
        // Squared beams at 1.2 m with boards across.
        for (b, d) in [(0.2, 0.25), (0.25, 0.3), (0.3, 0.35), (0.3, 0.45), (0.35, 0.5)] {
            let dead = extra + 0.35 + b * d * 5.0 / 1.2;
            let (w, wl) = ((dead + top) * 1.2, top * 1.2);
            let i = b * d * d * d / 12.0;
            let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * WOOD_E * i);
            // The size factor for deep timbers: (12 in / d) to the 1/9.
            let deep = if d > 0.305 { 1.0 / power(d / 0.305, 1.0 / 9.0) } else { 1.0 };
            let fits = w * l * l / 8.0 / (b * d * d / 6.0) <= WOOD_BEND * deep && 1.5 * w * l / 2.0 / (b * d) <= WOOD_SHEAR
                && bow(wl) <= l / limits.0 && bow(wl + 0.5 * dead * 1.2) <= l / limits.1;
            if fits && d + 0.05 <= room {
                return Some(Pick { name: format!("timber beams {} x {} mm at 1.2 m", (b * 1000.0) as i64, (d * 1000.0) as i64), depth: d + 0.05, dead });
            }
        }
        if !roof {
            return None;
        }
    }
    if trade == Trade::Old {
        return if roof { truss(l, extra, top, max(l / 6.0, room)) } else { None };
    }
    // A one-way slab by the least thickness of ACI 318-19 table 7.3.1.1.
    let slab = max(if reach { span / 10.0 } else { span / 24.0 }, 0.1);
    let slab = ceil(slab * 100.0) / 100.0;
    if slab <= 0.25 && slab <= room {
        return Some(Pick { name: format!("concrete slab {} mm", (slab * 1000.0 + 0.5) as i64), depth: slab, dead: extra + slab * 23.6 });
    }
    // Steel beams at 3 m, or closer where the floor is shallow, with a slab of
    // 130 mm on steel deck.
    for gap in [3.0, 2.0, 1.5] {
    for (name, d, i, s) in BEAMS.iter() {
        let (d, i, s) = (d * INCH, i * INCH * INCH * INCH * INCH, s * INCH * INCH * INCH);
        let dead = extra + 2.6;
        let (w, wl) = ((dead + top) * gap, top * gap);
        let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * STEEL_E * i);
        if w * l * l / 8.0 / s <= STEEL_YIELD / 1.67 && bow(wl) <= l / limits.0 && bow(w) <= l / limits.1 && d + 0.13 <= room {
            return Some(Pick { name: format!("{} steel beams at {} m under a 130 mm deck slab", name, tidy(gap)), depth: d + 0.13, dead });
        }
    }
    }
    // A thicker slab, where no beam has room.
    if slab <= 0.32 && slab <= room {
        return Some(Pick { name: format!("concrete slab {} mm", (slab * 1000.0 + 0.5) as i64), depth: slab, dead: extra + slab * 23.6 });
    }
    if roof {
        return truss(l, extra, top, room);
    }
    None
}

/// Steel trusses at 3 m for a wide roof: two chords, `deep` apart, that carry
/// the bending as a pair of forces. The chords are held at every purlin.
fn truss(l: f64, extra: f64, top: f64, deep: f64) -> Option<Pick> {
    let d = deep - 0.05;
    for chord in [1000, 2000, 4000, 8000, 16000] {
        let a = chord as f64 * 1e-6;
        let dead = extra + 0.35 + 2.4 * a * 78.5 / 3.0;
        let (w, wl) = ((dead + top) * 3.0, top * 3.0);
        let i = a * d * d / 2.0;
        let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * STEEL_E * i);
        if d > 0.3 && w * l * l / 8.0 / d / a <= 0.6 * STEEL_YIELD / 1.67 && bow(wl) <= l / 240.0 && bow(w) <= l / 180.0 {
            return Some(Pick { name: format!("steel trusses at 3 m, {} mm deep, chords of {} mm2", (d * 1000.0) as i64, chord), depth: deep, dead });
        }
    }
    None
}

/// A steel beam on two supports, for an even load in kN, of which `live` kN
/// come and go, in a depth of `room`.
fn beam_for(l: f64, all: f64, live: f64, room: f64) -> (String, f64) {
    let mut best = (String::from("nothing that fits"), 9.0);
    for (name, d, i, s) in BEAMS.iter() {
        let (d, i, s) = (d * INCH, i * INCH * INCH * INCH * INCH, s * INCH * INCH * INCH);
        let bow = |w: f64| 5.0 * w * l * l * l / (384.0 * STEEL_E * i);
        let used = max(all * l / 8.0 / s / (STEEL_YIELD / 1.67), max(bow(live) / (l / 360.0), bow(all) / (l / 240.0)));
        if best.1 > 1.0 && d <= room && used < best.1 {
            best = (format!("{} steel beam", name), used);
        }
        // Two of them side by side.
        if best.1 > 1.0 && *name == "W27x94" && d <= room {
            best = (format!("two {} steel beams side by side", name), used / 2.0);
        }
    }
    // A transfer girder of concrete, by ACI 318-19: strength in bending with
    // 1.5 percent of steel (22.2), shear with stirrups (22.5.1.2), and the
    // least depth of table 9.3.1.1.
    if best.1 > 1.0 {
        for (b, d) in [(0.6, 0.9), (0.8, 1.2), (1.0, 1.4), (1.2, 1.7)] {
            if d > room || best.1 <= 1.0 {
                continue;
            }
            let e = d - 0.1;
            let strong = 1.4 * (all + b * d * 23.6 * l);
            let ratio = 0.015 * 60000.0 / 6000.0;
            let bend = 0.9 * 0.015 * 60000.0 * PSI * b * e * e * (1.0 - 0.59 * ratio);
            // Seven tenths of the load at one end, for a load that sits near it.
            let shear = 0.75 * 10.0 * root(6000.0) * PSI * b * e;
            let used = max(max(strong * l / 8.0 / bend, strong * 0.7 / shear), l / 16.0 / d);
            if used < best.1 {
                best = (format!("concrete girder {} x {} mm", (b * 1000.0 + 0.5) as i64, (d * 1000.0 + 0.5) as i64), used);
            }
        }
    }
    best
}

/// What a wall can be built as, with its use from 0 to 1, for a load in kN.
fn wall_for(trade: Trade, tall: bool, r: &Run, h: f64, work: f64, strong: f64) -> (String, f64) {
    let solid = max(r.solid, 0.05);
    let mut best = (String::from("nothing that fits"), 9.0);
    let mut offer = |name: String, used: f64| {
        if best.1 > 1.0 && used < best.1 {
            best = (name, used);
        }
    };
    if trade != Trade::Frame && r.t < 0.3 {
        for (name, d, least) in [("2x4", 3.5, 0.1), ("2x6", 5.5, 0.15)] {
            if r.t < least {
                continue;
            }
            for gap in [0.406, 0.305, 0.102] {
                let d = d * INCH;
                let slim = h / d;
                if slim > 50.0 {
                    continue;
                }
                let press = WOOD_PRESS * 1.1;
                let ratio = 0.3 * WOOD_E / (slim * slim) / press;
                let k = (1.0 + ratio) / 1.6;
                let cp = k - root(k * k - ratio / 0.8);
                let each = press * cp * 1.5 * INCH * d;
                offer(format!("{} {} at {} mm", name, if trade == Trade::Old { "timber studs" } else { "Hem-Fir No. 2 studs" }, if gap > 0.35 { 406 } else if gap > 0.2 { 305 } else { 102 }), work / (each * solid / gap));
            }
        }
    }
    if trade != Trade::Frame && r.t >= 0.15 && h / r.t <= 20.0 {
        offer(format!("solid brick {} mm", (r.t * 1000.0 + 0.5) as i64), work / (160.0 * PSI * r.t * solid));
        if trade == Trade::Old && r.t >= 0.3 {
            offer(format!("limestone ashlar {} mm", (r.t * 1000.0 + 0.5) as i64), work / (450.0 * PSI * r.t * solid));
            offer(format!("granite ashlar {} mm", (r.t * 1000.0 + 0.5) as i64), work / (720.0 * PSI * r.t * solid));
        }
    }
    if trade != Trade::Old && r.t >= 0.1 {
        for grade in if tall { [4000.0, 8000.0] } else { [4000.0, 5000.0] } {
            let k = h / (32.0 * r.t);
            if k < 1.0 {
                let hold = 0.65 * 0.55 * grade * PSI * r.t * solid * (1.0 - k * k);
                offer(format!("concrete {} mm, {} psi", (r.t * 1000.0 + 0.5) as i64, grade as i64), strong / hold);
            }
        }
    }
    best
}

fn wooden(m: Mat) -> bool {
    m == Mat::Timber || m == Mat::DarkTimber || m == Mat::Oak || m == Mat::RedPaint || m == Mat::FloorWood || m == Mat::DoorWood
}
fn metal(m: Mat) -> bool {
    m == Mat::Steel || m == Mat::DarkMetal || m == Mat::Chrome || m == Mat::Bronze || m == Mat::Titanium
}

/// The side of a square concrete column for a load in kN with its factors,
/// with a quarter to spare, in steps of 50 mm.
pub fn side_for(load: f64, tall: bool) -> f64 {
    let grade = if tall { 8000.0 } else { 5000.0 };
    let hold = 0.65 * 0.8 * (0.85 * grade * PSI * 0.98 + 60000.0 * PSI * 0.02);
    limit(ceil(root(load * 1.25 / hold) * 20.0) / 20.0, 0.4, 2.4)
}

fn post_for(trade: Trade, tall: bool, p: &Post, h: f64, work: f64, strong: f64) -> (String, f64) {
    let area = p.side * p.other;
    let mm = |x: f64| (x * 1000.0 + 0.5) as i64;
    if wooden(p.mat) {
        let slim = h / p.side;
        if slim > 50.0 {
            return (String::from("too slender for timber"), 9.0);
        }
        let ratio = 0.3 * WOOD_E / (slim * slim) / WOOD_PRESS;
        let k = (1.0 + ratio) / 1.6;
        let cp = k - root(k * k - ratio / 0.8);
        return (format!("timber post {} x {} mm", mm(p.side), mm(p.other)), work / (WOOD_PRESS * cp * area));
    }
    if metal(p.mat) && trade != Trade::Old {
        // A square tube with walls a sixteenth of its side.
        let slim = h / (0.39 * p.side);
        let press = 9.8696 * STEEL_E / (slim * slim);
        let k = STEEL_YIELD / press;
        let hold = if k <= 2.25 { STEEL_YIELD * power(0.658, k) } else { 0.877 * press };
        return (format!("steel tube {} x {} x {} mm", mm(p.side), mm(p.other), mm(p.side / 16.0)), work / (hold / 1.67 * area * 0.234));
    }
    if trade == Trade::Old {
        return (format!("stone pier {} x {} mm", mm(p.side), mm(p.other)), work / (450.0 * PSI * area));
    }
    let mut best = (String::new(), 9.0);
    for grade in if tall { [5000.0, 8000.0] } else { [4000.0, 5000.0] } {
        // Up to 6 percent of steel, where ACI 318-19 (10.6.1.1) allows 8.
        for steel in [0.02, 0.04, 0.06] {
            let hold = 0.65 * 0.8 * (0.85 * grade * PSI * (1.0 - steel) + 60000.0 * PSI * steel) * area;
            if best.1 > 1.0 {
                best = (format!("concrete column {} x {} mm, {} psi, {} percent steel", mm(p.side), mm(p.other), grade as i64, (steel * 100.0 + 0.5) as i64), strong / hold);
            }
        }
    }
    best
}

/// Reads the walls of a storey back from the plan.
fn walls(m: &Model, storey: i32) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut open = false;
    let tall = m.storeys.get(storey.max(0) as usize).map_or(3.0, |s| s.height);
    for q in m.plan.iter() {
        if q.storey != storey || q.kind == 3 || q.veil || q.t < 0.08 {
            open = false;
            continue;
        }
        let l = dist2(q.a, q.b);
        if l < 1e-3 {
            continue;
        }
        let d = way(q.a, q.b);
        let mut joined = false;
        if open {
            if let Some(r) = out.last_mut() {
                let e = way(r.a, r.b);
                if dist2(r.b, q.a) < 0.02 && size(e.x * d.y - e.y * d.x) < 0.01 && e.x * d.x + e.y * d.y > 0.0 && size(r.t - q.t) < 1e-6 {
                    r.b = q.b;
                    r.l += l;
                    joined = true;
                }
            }
        }
        if !joined {
            out.push(Run { most: (0.0, "nothing", p2(0.0, 0.0)), rise: 0.0, z: q.z, a: q.a, b: q.b, t: q.t, l, solid: 0.0, long: 0.0, gap: 0.0, hang: 0.0, bears: true, earth: false, posts: None, rest: None, dead: 0.0, live: 0.0, fixed: 0.0, area: 0.0 });
        }
        open = true;
        if let Some(r) = out.last_mut() {
            if q.kind == 0 {
                r.solid += l;
                // 48 inches for a framed wall (IBC 2308.6.3), half a storey for masonry.
                if l >= if q.t < 0.2 { 1.22 } else { tall / 2.0 } {
                    r.long += l;
                }
            } else {
                r.gap = max(r.gap, l);
            }
        }
    }
    out
}

/// Reads the columns back from the triangles, cut a little above each floor.
fn posts(m: &Model, names: &[i32], cuts: &[(f64, f64)], out: &mut Vec<Vec<Post>>) {
    for _ in cuts.iter() {
        out.push(Vec::new());
    }
    for (what, e) in m.elems.iter().enumerate() {
        // A pergola on a terrace and a column on a facade carry only themselves.
        // A vaulting shaft is bonded into the wall behind it, which carries.
        if e.kind != Kind::Column || e.name == "pergola" || e.name == "facade column" || e.name == "vaulting shaft" {
            continue;
        }
        for r in e.ranges.iter() {
            let q = &m.bufs[r.mat].pos;
            let mat = MATS[r.mat].0;
            let at = |v: usize| p3(q[v * 3] as f64, q[v * 3 + 1] as f64, q[v * 3 + 2] as f64);
            // Triangles of one solid follow each other, so a solid ends where
            // the next triangle does not touch the box so far. Two that turn
            // out to touch after all, as opposite faces do, are one.
            let mut solids: Vec<(usize, usize, [f64; 6])> = Vec::new();
            let touch = |a: &[f64; 6], b: &[f64; 6]| (0..3).all(|k| a[k] <= b[k + 3] + 0.02 && a[k + 3] >= b[k] - 0.02);
            let join = |a: &[f64; 6], b: &[f64; 6]| [min(a[0], b[0]), min(a[1], b[1]), min(a[2], b[2]), max(a[3], b[3]), max(a[4], b[4]), max(a[5], b[5])];
            let mut v = r.start;
            while v + 3 <= r.start + r.count {
                let mut t = [1.0e9, 1.0e9, 1.0e9, -1.0e9, -1.0e9, -1.0e9];
                for k in 0..3 {
                    let p = at(v + k);
                    t = [min(t[0], p.x), min(t[1], p.y), min(t[2], p.z), max(t[3], p.x), max(t[4], p.y), max(t[5], p.z)];
                }
                v += 3;
                solids.push((v - 3, v, t));
                // One bar is one solid, however it leans.
                while solids.len() > 1 {
                    let k = solids.len();
                    if !touch(&solids[k - 1].2, &solids[k - 2].2) {
                        break;
                    }
                    let b = join(&solids[k - 1].2, &solids[k - 2].2);
                    let small = r.count == 36 || b[3] - b[0] < 3.0 && b[4] - b[1] < 3.0;
                    if solids[k - 1].1 - solids[k - 1].0 > 3 && !small {
                        break;
                    }
                    solids.pop();
                    solids[k - 2].1 = v;
                    solids[k - 2].2 = b;
                }
            }
            for (from, v, b) in solids.iter() {
                let (from, v) = (*from, *v);
                if b[5] - b[2] <= 1.4 {
                    continue;
                }
                for (i, z) in cuts.iter().enumerate() {
                    // A column of one storey is cut where it stands,
                    // because parts on a slope have storeys of their own.
                    let short = b[5] - b[2] < 1.4 * (z.1 - z.0 + 1.2);
                    let own = (lerp(b[2], b[5], 0.46), lerp(b[2], b[5], 0.55));
                    let z = if short { &own } else { z };
                    if if short { names[i] == e.storey } else { z.0 > b[2] && z.0 < b[5] } {
                        if let Some(p) = slice(&at, from, v, z.0) {
                            let top = if z.1 < b[5] { slice(&at, from, v, z.1) } else { None };
                            // Carried on to the floor below and the floor above.
                            let t = top.map_or(p2(p[0], p[1]), |t| p2(t[0], t[1]));
                            let k = if short { 5.3 } else { 0.6 / max(z.1 - z.0, 0.1) };
                            let (dx, dy) = ((t.x - p[0]) * k, (t.y - p[1]) * k);
                            stack([p[0] - dx, p[1] - dy, p[2], p[3]], p2(t.x + dx, t.y + dy), if short || z.0 - b[2] < 1.5 { b[2] } else { 1.0e9 }, what, mat, &mut out[i]);
                        }
                    }
                }
            }
        }
    }
}

/// The section of one solid at height `z`: its middle and its two sides.
fn slice(at: &dyn Fn(usize) -> V3, from: usize, to: usize, z: f64) -> Option<[f64; 4]> {
    let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    let mut v = from;
    while v + 3 <= to {
        for k in 0..3 {
            let (p, q) = (at(v + k), at(v + (k + 1) % 3));
            if (p.z <= z) != (q.z <= z) {
                let t = (z - p.z) / (q.z - p.z);
                let (x, y) = (lerp(p.x, q.x, t), lerp(p.y, q.y, t));
                b = [min(b[0], x), min(b[1], y), max(b[2], x), max(b[3], y)];
            }
        }
        v += 3;
    }
    let (w, d) = (b[2] - b[0], b[3] - b[1]);
    if w < 0.05 || d < 0.05 || w > 8.0 || d > 8.0 {
        return None;
    }
    Some([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, w, d])
}

fn stack(q: [f64; 4], head: V2, z: f64, what: usize, mat: Mat, out: &mut Vec<Post>) {
    let (p, w, d) = (p2(q[0], q[1]), q[2], q[3]);
    // Shafts and cores drawn as several solids count once, at the widest.
    for o in out.iter_mut() {
        if dist2(o.at, p) < 0.3 && dist2(o.head, head) < 0.4 {
            if min(w, d) > o.side {
                o.side = min(w, d);
                o.other = max(w, d);
            }
            return;
        }
    }
    out.push(Post { at: p, head, z, what, earth: false, side: min(w, d), other: max(w, d), mat, stands: true, dead: 0.0, live: 0.0, fixed: 0.0, area: 0.0 });
}

/// Beams between neighbouring posts, where no third post stands in the way.
fn beams(l: &mut Level) {
    let n = l.posts.len();
    if n > 1200 {
        return;
    }
    let mut near: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        let mut v = Vec::new();
        for j in 0..n {
            if j != i && l.posts[i].stands && l.posts[j].stands && dist2(l.posts[i].head, l.posts[j].head) < 13.0 {
                v.push(j);
            }
        }
        near.push(v);
    }
    let walls = l.runs.len();
    for i in 0..n {
        if !l.posts[i].stands {
            continue;
        }
        let a = l.posts[i].head;
        for j in near[i].iter() {
            let b = l.posts[*j].head;
            let d = dist2(a, b);
            if *j > i || d < 0.8 {
                continue;
            }
            let c = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            if near[i].iter().any(|k| k != j && dist2(l.posts[*k].head, c) < d / 2.0 - 0.05) {
                continue;
            }
            l.runs.push(Run { posts: Some((i, *j)), ..blank(a, b, 0.3) });
        }
        // And one to the nearest wall on each of its four sides.
        let mut best = [(13.0, 0, a); 4];
        for (k, r) in l.runs[..walls].iter().enumerate() {
            if !r.bears || r.l < 0.6 {
                continue;
            }
            let d = way(r.a, r.b);
            let u = limit((a.x - r.a.x) * d.x + (a.y - r.a.y) * d.y, 0.0, r.l);
            let q = p2(r.a.x + d.x * u, r.a.y + d.y * u);
            let (x, y) = (q.x - a.x, q.y - a.y);
            let side = if size(x) > size(y) { if x > 0.0 { 0 } else { 1 } } else if y > 0.0 { 2 } else { 3 };
            if dist2(a, q) < best[side].0 {
                best[side] = (dist2(a, q), k, q);
            }
        }
        for b in best {
            if b.0 > 0.8 && b.0 < 13.0 {
                let c = p2((a.x + b.2.x) / 2.0, (a.y + b.2.y) / 2.0);
                if !near[i].iter().any(|k| dist2(l.posts[*k].head, c) < b.0 / 2.0 - 0.05) {
                    l.runs.push(Run { posts: Some((i, i)), rest: Some(b.1), ..blank(a, b.2, 0.3) });
                }
            }
        }
    }
}

/// Distance from a point to a run.
fn off(p: V2, r: &Run) -> f64 {
    let d = way(r.a, r.b);
    let u = limit((p.x - r.a.x) * d.x + (p.y - r.a.y) * d.y, 0.0, r.l);
    dist2(p, p2(r.a.x + d.x * u, r.a.y + d.y * u))
}

/// At most the distance from a point to a run, found from its box alone, to
/// pass over those that are far.
fn apart(p: V2, r: &Run) -> f64 {
    let x = max(min(r.a.x, r.b.x) - p.x, p.x - max(r.a.x, r.b.x));
    let y = max(min(r.a.y, r.b.y) - p.y, p.y - max(r.a.y, r.b.y));
    max(max(x, y) - 0.01, 0.0)
}

/// Whether a point is closer to a run than `d`.
fn near(p: V2, r: &Run, d: f64) -> bool {
    apart(p, r) < d && off(p, r) < d
}

/// A line of support with nothing on it yet.
fn blank(a: V2, b: V2, t: f64) -> Run {
    Run { most: (0.0, "nothing", p2(0.0, 0.0)), rise: 0.0, z: 1.0e9, a, b, t, l: dist2(a, b), solid: 0.0, long: 0.0, gap: 0.0, hang: 0.0, bears: true, earth: false, posts: None, rest: None, dead: 0.0, live: 0.0, fixed: 0.0, area: 0.0 }
}

/// Whether two walls meet or cross.
fn crosses(a: &Run, b: &Run) -> bool {
    let reach = (a.t + b.t) / 2.0 + 0.2;
    if near(a.a, b, reach) || near(a.b, b, reach) || near(b.a, a, reach) || near(b.b, a, reach) {
        return true;
    }
    let side = |p: V2, r: &Run| (r.b.x - r.a.x) * (p.y - r.a.y) - (r.b.y - r.a.y) * (p.x - r.a.x) > 0.0;
    side(a.a, b) != side(a.b, b) && side(b.a, a) != side(b.b, a)
}

fn give(l: &mut Level, to: (usize, f64, f64), dead: f64, live: f64, fixed: f64, area: f64) {
    let (i, u, k) = to;
    if let Some((a, b)) = l.runs[i].posts {
        // The beam keeps count of its own load, to be sized for it.
        let r = &mut l.runs[i];
        r.dead += dead * k;
        r.live += live * k;
        r.fixed += fixed * k;
        r.area += area * k;
        let far = if let Some(w) = r.rest {
            let q = &mut l.runs[w];
            q.dead += dead * k * u;
            q.live += live * k * u;
            q.fixed += fixed * k * u;
            q.area += area * k * u;
            0.0
        } else {
            u
        };
        for (p, s) in [(a, 1.0 - u), (b, far)] {
            l.posts[p].dead += dead * k * s;
            l.posts[p].live += live * k * s;
            l.posts[p].fixed += fixed * k * s;
            l.posts[p].area += area * k * s;
        }
    } else {
        let r = &mut l.runs[i];
        r.dead += dead * k;
        r.live += live * k;
        r.fixed += fixed * k;
        r.area += area * k;
    }
}

/// Concrete walls that touch are cast as one, as in a core, and squeeze
/// together: each takes load by its own section.
fn share(runs: &mut Vec<Run>) {
    let n = runs.len();
    let mut set: Vec<usize> = (0..n).collect();
    let solid = |r: &Run| r.posts.is_none() && r.bears;
    for i in 0..n {
        for j in 0..i {
            if !solid(&runs[i]) || !solid(&runs[j]) || set[i] == set[j] {
                continue;
            }
            let reach = (runs[i].t + runs[j].t) / 2.0 + 0.1;
            let (a, b) = (&runs[i], &runs[j]);
            if near(a.a, b, reach) || near(a.b, b, reach) || near(b.a, a, reach) || near(b.b, a, reach) {
                let (from, to) = (set[i], set[j]);
                for k in set.iter_mut() {
                    if *k == from {
                        *k = to;
                    }
                }
            }
        }
    }
    for k in 0..n {
        let mut sum = [0.0; 5];
        for i in 0..n {
            if set[i] == k && solid(&runs[i]) {
                let r = &runs[i];
                let s = r.t * max(r.solid, 0.05);
                sum = [sum[0] + r.dead, sum[1] + r.live, sum[2] + r.fixed, sum[3] + r.area, sum[4] + s];
            }
        }
        if sum[4] <= 0.0 {
            continue;
        }
        for i in 0..n {
            if set[i] == k && solid(&runs[i]) {
                let s = runs[i].t * max(runs[i].solid, 0.05) / sum[4];
                let r = &mut runs[i];
                r.dead = sum[0] * s;
                r.live = sum[1] * s;
                r.fixed = sum[2] * s;
                r.area = sum[3] * s;
            }
        }
    }
}

/// Live load after reduction for the area it comes from (1607.11.1).
fn eased(live: f64, fixed: f64, k: f64, area: f64) -> f64 {
    let ka = k * area;
    let f = if ka >= 37.16 { max(0.4, 0.25 + 4.57 / root(ka)) } else { 1.0 };
    live * min(f, 1.0) + fixed
}

/// Wind on one side of a building: shear at the ground in kN, moment in kNm.
pub fn wind(high: f64, wide: f64) -> (f64, f64) {
    // 117 mph for risk category II in exposure B.
    let v = 117.0 * 0.44704;
    let press = |z: f64| 0.613 * 2.01 * power(max(z, 4.6) / 365.76, 2.0 / 7.0) * 0.85 * v * v / 1000.0;
    let lee = press(high) * 0.85 * 0.5;
    let (mut shear, mut moment) = (0.0, 0.0);
    let n = 24;
    for i in 0..n {
        let z = (i as f64 + 0.5) / n as f64 * high;
        let p = max(press(z) * 0.85 * 0.8 + lee, 16.0 * PSF);
        let f = p * wide * high / n as f64;
        shear += f;
        moment += f * z;
    }
    (shear, moment)
}

/// The terrace that a point belongs to, counted from 1, or 0 for the rest.
fn site(m: &Model, p: V2, z: f64) -> usize {
    let mut best = (0, -1.0e9);
    for (i, g) in m.firm.iter().enumerate() {
        if g.2 > 0 && z > g.1 - 0.7 && g.1 > best.1 && inside(p, &g.0) {
            best = (i + 1, g.1);
        }
    }
    best.0
}

fn centre(s: &Space) -> V2 {
    p2((s.corners[0].x + s.corners[2].x) / 2.0, (s.corners[0].y + s.corners[2].y) / 2.0)
}

/// Asks for a column at `p` on storey `f` and on down to something that
/// carries. It keeps clear of doors and of stairs on the way.
fn prop(m: &mut Model, levels: &[Level], f: usize, p: V2, load: f64) {
    if m.propped.len() > 160 {
        return;
    }
    for ring in 0..7 {
        for k in 0..if ring == 0 { 1 } else { 8 } {
            let a = k as f64 / 8.0 * TAU;
            let r = 0.5 * ring as f64;
            let q = p2(p.x + r * cos(a), p.y + r * sin(a));
            let mut list: Vec<(i32, V2, f64, f64)> = Vec::new();
            let mut free = true;
            for g in (0..f + 1).rev() {
                let l = &levels[g];
                if g < f && (l.runs.iter().any(|w| w.bears && w.posts.is_none() && near(q, w, 0.3)) || l.posts.iter().any(|w| w.stands && dist2(w.head, q) < 0.7)) {
                    break;
                }
                let wild = l.rooms.iter().any(|i| {
                    let s = &m.spaces[*i];
                    (s.name.contains("stair") || s.name == "lift" || s.name.contains("shaft")) && inside(q, &s.corners)
                });
                let door = m.doors.iter().any(|d| dist2(d.at, q) < d.width / 2.0 + 0.7 && l.rooms.iter().any(|i| *i == d.a || *i == d.b));
                if wild || door || g == f && l.posts.iter().any(|w| w.stands && dist2(w.at, q) < 0.8) {
                    free = false;
                    break;
                }
                let high = if g + 1 < levels.len() { levels[g + 1].z - l.z } else { 3.0 };
                list.push((l.storey, q, l.z, high));
            }
            if free && !list.is_empty() {
                if !m.propped.iter().any(|w| w.0 == list[0].0 && dist2(w.1, q) < 2.5) {
                    if load > 0.0 {
                        // Thick enough from the start.
                        for w in list.iter() {
                            m.thicker.push((w.0, w.1, side_for(load * 1.5, levels.len() >= 9)));
                        }
                    }
                    m.propped.extend(list);
                }
                return;
            }
        }
    }
}

/// What the structure of one building came to.
struct Report {
    kinds: Vec<(String, usize)>,
    ground: String,
    weight: f64,
    faults: Vec<String>,
}

/// Sizes the structure of a finished building and checks it. Buildings on
/// terraces of their own are taken one by one.
pub fn stand(m: &mut Model, trade: Trade, home: bool, alone: bool) {
    if m.spaces.is_empty() || m.plan.is_empty() {
        uncounted(m, if m.spaces.is_empty() { "it has no rooms to load" } else { "it has no walls or columns in its plan" });
        return;
    }
    let mut sites: Vec<usize> = Vec::new();
    for s in m.spaces.iter() {
        let k = site(m, centre(s), s.level);
        if !sites.contains(&k) {
            sites.push(k);
        }
    }
    let one = sites.len() == 1;
    let mut all = Report { kinds: Vec::new(), ground: String::new(), weight: 0.0, faults: Vec::new() };
    for k in sites {
        let r = match single(m, trade, home, alone && one, if one { None } else { Some(k) }) {
            Some(r) => r,
            None => continue,
        };
        for q in r.kinds {
            match all.kinds.iter().position(|x| x.0 == q.0) {
                Some(i) => all.kinds[i].1 += q.1,
                None => all.kinds.push(q),
            }
        }
        if !all.ground.is_empty() {
            all.ground.push_str("; ");
        }
        all.ground.push_str(&r.ground);
        all.weight += r.weight;
        all.faults.extend(r.faults);
    }
    if all.ground.is_empty() {
        uncounted(m, "no wall and no column of it reaches the ground");
        return;
    }
    let mut text = String::new();
    for (k, c) in all.kinds.iter() {
        if !text.is_empty() {
            text.push_str(", ");
        }
        text.push_str(&format!("{} {}", c, k));
    }
    if text.is_empty() {
        text = "one storey on its walls and columns".to_string();
    }
    m.fact("Structure", text);
    m.fact("Foundation", all.ground);
    m.fact("Weight", format!("{} tonnes", (all.weight / 9.81) as i64));
    if !all.faults.is_empty() {
        m.fact("Structure unsolved", all.faults.join("; "));
    }
    told(m);
}

fn single(m: &mut Model, trade: Trade, home: bool, alone: bool, part: Option<usize>) -> Option<Report> {
    // A house beside a tower or a castle is built as houses are.
    let house = part.map_or(false, |k| k > 0 && m.firm[k - 1].2 == 2);
    let (trade, home) = if house { (Trade::Light, true) } else { (trade, home) };
    let mine = |p: V2, z: f64| part.map_or(true, |k| site(m, p, z) == k);
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for s in m.spaces.iter() {
        if !mine(centre(s), s.level) {
            continue;
        }
        lo = lo.min(s.storey);
        hi = hi.max(s.storey);
    }
    let tall = hi - lo >= 9;
    let mut levels: Vec<Level> = Vec::new();
    for f in lo..hi + 1 {
        let mut z = 1.0e9;
        let mut list = Vec::new();
        for (i, s) in m.spaces.iter().enumerate() {
            if s.storey == f && mine(centre(s), s.level) {
                z = min(z, s.level);
                list.push(i);
            }
        }
        if !list.is_empty() {
            let mut runs = walls(m, f);
            runs.retain(|r| mine(p2((r.a.x + r.b.x) / 2.0, (r.a.y + r.b.y) / 2.0), r.z + 0.1));
            levels.push(Level { storey: f, z, runs, posts: Vec::new(), rooms: list });
        }
    }
    let mut cuts = Vec::new();
    for (i, l) in levels.iter().enumerate() {
        let high = if i + 1 < levels.len() { levels[i + 1].z - l.z } else { 3.0 };
        cuts.push((l.z + 0.6, l.z + max(high - 0.6, 0.7)));
    }
    let mut found = Vec::new();
    let names: Vec<i32> = levels.iter().map(|l| l.storey).collect();
    posts(m, &names, &cuts, &mut found);
    // Columns of neighbours and of the grounds carry nothing here.
    let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    for l in levels.iter() {
        for i in l.rooms.iter() {
            for c in m.spaces[*i].corners.iter() {
                b = [min(b[0], c.x), min(b[1], c.y), max(b[2], c.x), max(b[3], c.y)];
            }
        }
    }
    for (l, p) in levels.iter_mut().zip(found) {
        let out = max(3.0, 0.4 * max(b[2] - b[0], b[3] - b[1]));
        l.posts = p.into_iter().filter(|p| p.at.x > b[0] - out && p.at.y > b[1] - out && p.at.x < b[2] + out && p.at.y < b[3] + out && mine(p.at, p.z + 0.1)).collect();
        // A fin on the face is not a column.
        // Nor does the thin timber of a house beside a tower carry the tower.
        l.posts.retain(|p| trade != Trade::Frame || metal(p.mat) || p.side >= if wooden(p.mat) { 0.2 } else { 0.12 });
        // Which walls may carry: a thin one in a frame building is a partition.
        for r in l.runs.iter_mut() {
            // And one that is all openings is a screen.
            r.bears = r.solid > 0.12 * r.l && r.t >= if trade == Trade::Light { 0.1 } else if trade == Trade::Frame { 0.15 } else { 0.11 };
        }
    }
    for r in levels[0].runs.iter_mut() {
        r.earth = true;
    }
    for p in levels[0].posts.iter_mut() {
        p.earth = true;
    }
    if levels[0].runs.is_empty() && levels[0].posts.is_empty() {
        return None;
    }
    let n = levels.len();
    let mut out: Vec<Member> = Vec::new();
    let mut checks: Vec<(&'static str, f64, f64, bool)> = Vec::new();
    let mut faults: Vec<String> = Vec::new();
    // How far each wall goes on upwards, for walls that act as deep beams.
    for f in (0..n).rev() {
        let (low, over) = levels.split_at_mut(f + 1);
        let high = cuts[f].1 - cuts[f].0 + 1.2;
        for r in low[f].runs.iter_mut() {
            let mut more = 0.0;
            if let Some(o) = over.first() {
                for q in o.runs.iter() {
                    if q.bears && near(r.a, q, 0.3) && near(r.b, q, 0.3) {
                        more = max(more, q.rise);
                    }
                }
            }
            r.rise = high + more;
        }
    }
    // Where a column more would help.
    let mut wants: Vec<(usize, V2)> = Vec::new();
    let mut heavy: Vec<(V2, f64)> = Vec::new();
    // From the ground up: only what stands on something can carry.
    beams(&mut levels[0]);
    for f in 1..n {
        let (under, here) = levels.split_at_mut(f);
        let (b, l) = (&under[f - 1], &mut here[0]);
        let ground = l.z < 0.7;
        let mut lost: Vec<usize> = Vec::new();
        for (which, r) in l.runs.iter_mut().enumerate() {
            if !r.bears {
                continue;
            }
            let deep = 4.0 * (r.rise - 0.4);
            let k = limit(ceil(r.l / 0.8), 3.0, 40.0) as usize;
            let mut held = 0;
            let mut on = vec![false; k];
            for i in 0..k {
                let u = (i as f64 + 0.5) / k as f64;
                let p = p2(lerp(r.a.x, r.b.x, u), lerp(r.a.y, r.b.y, u));
                if b.runs.iter().any(|q| q.bears && near(p, q, (q.t + r.t) / 2.0 + 0.1)) || b.posts.iter().any(|q| q.stands && dist2(p, q.head) < 0.9 + q.side / 2.0) {
                    held += 1;
                    on[i] = true;
                }
            }
            // A concrete wall as high as a storey is a beam, and spans between
            // supports not further apart than four times its height (ACI 318-19,
            // 9.9.1.1). Other
            // walls get a steel beam there, in the depth of the floor.
            let mut gap = 0;
            let mut most = 0;
            let mut first = false;
            for i in 0..k {
                if on[i] {
                    first = true;
                    gap = 0;
                } else {
                    gap += 1;
                    most = if gap > most { gap } else { most };
                }
            }
            // An end that reaches out counts twice, as for beams.
            if trade == Trade::Frame && first {
                let lead = on.iter().position(|x| *x).unwrap_or(0);
                most = [most, 2 * lead, 2 * gap].into_iter().max().unwrap_or(most);
            }
            let ends = first && (trade == Trade::Frame || on[0] || on[1]) && (trade == Trade::Frame || on[k - 1] || on[k - 2]);
            let hang = most as f64 * r.l / k as f64;
            let spans = ends && hang <= if trade == Trade::Frame { deep } else { 5.0 };
            r.bears = held * 10 >= k * 7 || spans;
            r.hang = if hang > 0.9 { hang } else { 0.0 };
            if !r.bears && (ground || firm(m, r.a, r.z) && firm(m, r.b, r.z)) {
                r.bears = true;
                r.earth = true;
            }
            if !r.bears && trade == Trade::Frame && r.t >= 0.2 && r.l <= deep {
                lost.push(which);
            }
        }
        // A wall cast between two others hangs on them.
        for _ in 0..2 {
            for i in lost.iter() {
                let r = &l.runs[*i];
                if r.bears {
                    continue;
                }
                let on = |p: V2| l.runs.iter().enumerate().any(|(j, q)| j != *i && q.bears && q.t >= 0.2 && near(p, q, (q.t + r.t) / 2.0 + 0.1));
                if on(r.a) && on(r.b) {
                    let r = &mut l.runs[*i];
                    r.bears = true;
                    r.hang = r.l;
                }
            }
        }
        for p in l.posts.iter_mut() {
            p.stands = b.posts.iter().any(|q| q.stands && dist2(p.at, q.head) < 0.5 + q.side / 2.0)
                || b.runs.iter().any(|q| q.bears && near(p.at, q, (q.t + p.side) / 2.0 + 0.15));
            if !p.stands && (ground || firm(m, p.at, p.z)) {
                p.stands = true;
                p.earth = true;
            }
            if !p.stands {
                wants.push((f - 1, p.at));
            }
            if !p.stands && faults.len() < 6 {
                let near = b.posts.iter().map(|q| dist2(p.at, q.head)).fold(99.0, min);
                let foot = b.posts.iter().map(|q| dist2(p.at, q.at)).fold(99.0, min);
                let wall = b.runs.iter().map(|q| off(p.at, q)).fold(99.0, min);
                faults.push(format!("a column ({}) on storey {} at {}, {} of {} mm has nothing below it, {} columns and {} walls there: the next column is {} m away at its head and {} m at its foot, and the next wall {} m", m.elems[p.what].name, l.storey, tidy(p.at.x), tidy(p.at.y), (p.side * 1000.0) as i64, b.posts.len(), b.runs.len(), tidy(near), tidy(foot), tidy(wall)));
            }
            checks.push(("struct.path", if p.stands { 1.0 } else { 0.0 }, 1.0, false));
        }
        beams(l);
    }
    // From the top down.
    let mut weight = 0.0;
    for f in (0..n).rev() {
        let high = if f + 1 < n { levels[f + 1].z - levels[f].z } else { m.storeys.last().map_or(3.0, |s| s.height) };
        // The floor above, and the roof over rooms with nothing above them.
        let mut jobs: Vec<(usize, bool)> = Vec::new();
        if f + 1 < n {
            for r in levels[f + 1].rooms.iter() {
                jobs.push((*r, false));
            }
        }
        for r in levels[f].rooms.iter() {
            jobs.push((*r, true));
        }
        for (id, roof) in jobs {
            let s = &m.spaces[id];
            let c = s.corners;
            let (u, v) = (way(c[0], c[1]), way(c[1], c[2]));
            let points = grid(s);
            let share = s.area / points.len() as f64;
            let mut worst: Option<Bay> = None;
            let (mut there, mut bare) = (p2(0.0, 0.0), p2(0.0, 0.0));
            let mut zone = if roof { 1.2 } else { 1.0 };
            let mut lay: Vec<Bay> = Vec::new();
            let mut lost = 0;
            for p in points.iter() {
                if !roof && m.voids.iter().any(|v| v.0 == s.storey && inside(*p, &v.1)) {
                    continue;
                }
                if !roof && firm(m, *p, s.level) && !levels[f].rooms.iter().any(|q| inside(*p, &m.spaces[*q].corners)) {
                    // A slab on the ground.
                    continue;
                }
                if roof {
                    if f + 1 < n && levels[f + 1].rooms.iter().any(|q| inside(*p, &m.spaces[*q].corners)) {
                        continue;
                    }
                } else if let Some(q) = levels[f].rooms.iter().find(|q| inside(*p, &m.spaces[**q].corners)) {
                    let q = &m.spaces[*q];
                    let left = s.level - q.level - q.height;
                    if left < -0.05 {
                        // Open to the room below: no floor here.
                        continue;
                    }
                    zone = min(zone, left);
                }
                match bay(*p, u, v, trade == Trade::Frame, &levels[f].runs) {
                    Some(b) => {
                        let hard = |b: &Bay| if b.reach { b.span * 2.4 } else { b.span };
                        if worst.as_ref().map_or(true, |w| hard(&b) > hard(w)) {
                            worst = Some(Bay { span: b.span, reach: b.reach, to: b.to });
                            there = *p;
                        }
                        lay.push(b);
                    }
                    None => {
                        lost += 1;
                        bare = *p;
                    }
                }
            }
            if lay.is_empty() && lost == 0 {
                continue;
            }
            checks.push(("struct.path", if lost == 0 { 1.0 } else { 0.0 }, 1.0, false));
            if lost > 0 {
                wants.push((f, bare));
            }
            if lost > 0 && faults.len() < 6 {
                let bear = levels[f].runs.iter().filter(|r| r.bears && r.posts.is_none()).count();
                faults.push(format!("{} over storey {}: no support within reach, where {} of {} walls bear", s.name, levels[f].storey, bear, levels[f].runs.iter().filter(|r| r.posts.is_none()).count()));
            }
            let w = match worst {
                Some(w) => w,
                None => continue,
            };
            let first = levels[f].storey < 0;
            let on = if roof { 20.0 * PSF } else { live(&s.name, home, first) };
            // Finishes, services and light partitions (15 psf, 1607.5).
            let extra = if roof { 0.7 } else if on >= 80.0 * PSF { 0.5 } else { 0.5 + 15.0 * PSF };
            let pick = floor_for(trade, w.span, w.reach, extra, on, roof, max(zone, 0.0));
            let part = if roof { "roof" } else { "floor" };
            let (name, dead, used) = match &pick {
                Some(p) => {
                    // The trusses of an old roof stand in its slope, not under it.
                    let deep = if roof && trade == Trade::Old { max(zone, w.span / 5.5) } else { zone };
                    (p.name.clone(), p.dead, p.depth / max(deep, 0.01))
                }
                None => {
                    // What it would take with no limit on depth.
                    let need = floor_for(trade, w.span, w.reach, extra, on, roof, 9.0);
                    let deep = need.as_ref().map_or(9.0, |p| p.depth);
                    if faults.len() < 6 {
                        faults.push(format!("{} over storey {} at {}, {}: spans {} m{} with {} m for the {}", s.name, levels[f].storey, tidy(there.x), tidy(there.y), tidy(w.span), if w.reach { " from one side" } else { "" }, tidy(zone), part));
                    }
                    (need.map_or("nothing that fits".to_string(), |p| p.name), extra + 3.0, min(deep / max(zone, 0.05), 9.0))
                }
            };
            if used > 1.0 && pick.is_some() && faults.len() < 6 {
                faults.push(format!("{} over storey {} at {}, {}: spans {} m{} and has {} m for {}", s.name, levels[f].storey, tidy(there.x), tidy(there.y), tidy(w.span), if w.reach { " from one side" } else { "" }, tidy(zone), name));
            }
            if used > 1.0 {
                let at = |t: &(usize, f64, f64)| {
                    let r = &levels[f].runs[t.0];
                    p2(lerp(r.a.x, r.b.x, t.1), lerp(r.a.y, r.b.y, t.1))
                };
                let (a, b) = (at(&w.to[0]), at(&w.to[1]));
                wants.push((f, if w.reach { there } else { p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0) }));
            }
            checks.push((if roof { "struct.roof" } else { "struct.floor" }, used, 1.0, true));
            out.push(Member { storey: levels[f].storey, part, place: s.name.clone(), size: name, span: w.span, load: dead + on, used });
            // Partitions are in the finishes, so each point carries its share.
            for b in lay.iter() {
                let (l, x) = if on >= 100.0 * PSF - 1e-6 { (0.0, on * share) } else { (on * share, 0.0) };
                for t in b.to.iter() {
                    if t.2 > 0.0 {
                        give(&mut levels[f], *t, dead * share, l, x, if roof { 0.0 } else { share });
                    }
                }
                weight += dead * share;
            }
        }
        let storey = levels[f].storey;
        if trade == Trade::Frame {
            share(&mut levels[f].runs);
        }
        // Each support, with its own weight.
        let mut pass: Vec<(V2, f64, f64, f64, f64, Option<Run>, bool)> = Vec::new();
        for i in 0..levels[f].runs.len() {
            let r = &mut levels[f].runs[i];
            if r.posts.is_some() {
                if r.dead <= 0.0 {
                    continue;
                }
                // A beam may show under the ceiling, if 2.3 m stay clear.
                let on = eased(r.live, r.fixed, 2.0, r.area);
                let (l, d) = (r.l, r.dead);
                let (name, used) = beam_for(l, d + on, on, max(high - 2.3, 0.3));
                let place = format!("{}, {} to {}, {}", tidy(r.a.x), tidy(r.a.y), tidy(r.b.x), tidy(r.b.y));
                checks.push(("struct.beam", used, 1.0, true));
                if used > 1.0 {
                    // Under the heaviest thing on it, if one thing does it.
                    wants.push((f, if r.most.0 > 0.4 * (d + on) { r.most.2 } else { p2((r.a.x + r.b.x) / 2.0, (r.a.y + r.b.y) / 2.0) }));
                    if r.most.0 > 0.4 * (d + on) {
                        heavy.push((r.most.2, r.most.0));
                    }
                }
                if used > 1.0 && faults.len() < 6 {
                    faults.push(format!("beam of {} m on storey {} at {} carries {} kN, of which {} kN from {}", tidy(l), storey, place, (d + on) as i64, r.most.0 as i64, r.most.1));
                }
                out.push(Member { storey, part: "beam", place, size: name, span: l, load: d + on, used });
                continue;
            }
            if !r.bears {
                continue;
            }
            let heavy = if trade == Trade::Light && r.t < 0.2 { 0.6 / r.t } else if trade == Trade::Frame { 23.6 } else { 19.0 };
            let own = heavy * r.t * high * (r.solid + (r.l - r.solid) * 0.35);
            r.dead += own;
            weight += own;
            if r.area <= 0.0 && r.dead <= own {
                // A wall that carries only itself.
                continue;
            }
            let on = eased(r.live, r.fixed, 1.0, r.area);
            let strong = max(1.2 * r.dead + 1.6 * on, 1.4 * r.dead);
            let (name, used) = wall_for(trade, tall, r, high, r.dead + on, strong);
            let place = format!("{}, {} to {}, {}", tidy(r.a.x), tidy(r.a.y), tidy(r.b.x), tidy(r.b.y));
            checks.push(("struct.wall", used, 1.0, true));
            if used > 1.0 {
                // Drawn again, it is as thick as its load asks for.
                m.stouter.push((storey, r.a, r.b, min(ceil(r.t * limit(used * 1.1, 1.15, 1.8) * 20.0) / 20.0, max(r.t, 3.2))));
            }
            if used > 1.0 && faults.len() < 6 {
                faults.push(format!("wall of {} mm on storey {} at {} carries {} kN on {} m", (r.t * 1000.0) as i64, storey, place, (r.dead + on) as i64, tidy(r.solid)));
            }
            if r.hang > 0.0 && trade == Trade::Frame {
                // The shear that a deep beam may take (ACI 318-19, 9.9.2.1), in
                // the strongest usual concrete for walls. A wall that goes on
                // for storeys is as deep as its span, and no deeper counts.
                let v = strong / r.l * r.hang / 2.0;
                let k = 0.75 * 10.0 * root(8000.0) * PSI * r.t * 0.9 * max(high - 0.4, min(r.rise, r.hang)) * max(r.solid / r.l, 0.1);
                checks.push(("struct.beam", v / k, 1.0, true));
                if v > k {
                    m.stouter.push((storey, r.a, r.b, min(ceil(r.t * limit(v / k * 1.1, 1.15, 2.0) * 20.0) / 20.0, max(r.t, 3.2))));
                }
                if v > k && faults.len() < 6 {
                    faults.push(format!("a wall of {} mm on storey {} at {} spans {} m as a deep beam with {} kN of shear", (r.t * 1000.0) as i64, storey, place, tidy(r.hang), v as i64));
                }
                out.push(Member { storey, part: "beam", place: place.clone(), size: format!("concrete deep beam {} mm", (r.t * 1000.0) as i64), span: r.hang, load: v, used: v / k });
            }
            if r.hang > 0.0 && trade != Trade::Frame {
                let l = r.hang;
                let w = (r.dead + on) / r.l;
                // A thick old wall stands on an arch: half a circle at least,
                // with a ring an eighth of the span deep, or up to a quarter.
                let found = if trade == Trade::Old && r.t >= 0.5 {
                    {
                        let used = 0.56 * w * l / (r.t * l / 8.0) / (450.0 * PSI);
                        let (stone, used) = if used > 1.0 { ("granite", used * 450.0 / 720.0) } else { ("limestone", used) };
                        let more = limit(used, 1.0, 2.0);
                        (format!("{} arch, ring {} mm", stone, (l * 125.0 * more) as i64), used / more)
                    }
                } else {
                    beam_for(l, w * l, on / r.l * l, 0.38)
                };
                checks.push(("struct.beam", found.1, 1.0, true));
                if found.1 > 1.0 {
                    wants.push((f - 1, p2((r.a.x + r.b.x) / 2.0, (r.a.y + r.b.y) / 2.0)));
                }
                if found.1 > 1.0 && faults.len() < 6 {
                    faults.push(format!("a wall on storey {} at {} hangs over {} m with {} kN per m", storey, place, tidy(l), w as i64));
                }
                out.push(Member { storey, part: "beam", place: place.clone(), size: found.0, span: l, load: w, used: found.1 });
            }
            out.push(Member { storey, part: "wall", place, size: name, span: high, load: r.dead + on, used });
        }
        for i in 0..levels[f].posts.len() {
            let p = &mut levels[f].posts[i];
            let own = p.side * p.other * high * if wooden(p.mat) { 5.0 } else { 23.6 };
            p.dead += own;
            weight += own;
            if p.area <= 0.0 && p.dead <= own {
                continue;
            }
            let on = eased(p.live, p.fixed, 4.0, p.area);
            let strong = max(1.2 * p.dead + 1.6 * on, 1.4 * p.dead);
            let (name, used) = post_for(trade, tall, p, high, p.dead + on, strong);
            let place = format!("{}, {}", tidy(p.at.x), tidy(p.at.y));
            if used > 1.0 {
                // Drawn again, it is as thick as its load asks for.
                m.thicker.push((storey, p.at, ceil(p.side * root(min(used, 12.0) * 1.15) * 20.0) / 20.0));
            }
            checks.push(("struct.column", used, 1.0, true));
            if used > 1.0 && faults.len() < 6 {
                faults.push(format!("{} ({}, {}, leaning {} m) on storey {} at {} carries {} kN", name, m.elems[p.what].name, p.mat as usize, tidy(dist2(p.at, p.head)), storey, place, (p.dead + on) as i64));
            }
            out.push(Member { storey, part: "column", place, size: name, span: high, load: p.dead + on, used });
        }
        if f == 0 {
            break;
        }
        // Down to the storey below.
        for r in levels[f].runs.iter() {
            if r.posts.is_some() || !r.bears || r.earth {
                continue;
            }
            let k = limit(ceil(r.l / 1.2), 1.0, 40.0) as usize;
            let line = || if r.hang > 0.0 && trade == Trade::Frame { Some(blank(r.a, r.b, r.t)) } else { None };
            for i in 0..k {
                let u = (i as f64 + 0.5) / k as f64;
                let q = k as f64;
                pass.push((p2(lerp(r.a.x, r.b.x, u), lerp(r.a.y, r.b.y, u)), r.dead / q, r.live / q, r.fixed / q, r.area / q, line(), true));
            }
        }
        for p in levels[f].posts.iter() {
            if p.earth {
                continue;
            }
            pass.push((p.at, p.dead, p.live, p.fixed, p.area, None, false));
        }
        let b = &mut levels[f - 1];
        for (p, d, l, x, a, deep, wall) in pass {
            // A wall that spans rests on the columns and walls at its ends.

            let mut best = (1.0e9, None, None);
            for (i, q) in b.posts.iter().enumerate() {
                let k = dist2(q.head, p) + deep.as_ref().map_or(0.0, |w| if near(q.head, w, 0.95 + q.side / 2.0) { 0.0 } else { 8.0 });
                let near = if deep.is_some() { 50.0 } else { max(0.9, 0.5 + q.side / 2.0) };
                if q.stands && k < best.0 && k < near {
                    best = (k, Some(i), None);
                }
            }
            for (i, q) in b.runs.iter().enumerate() {
                if !q.bears || apart(p, q) >= if best.1.is_none() { max(best.0, 0.2) } else { 0.2 } {
                    continue;
                }
                // A beam takes what no wall or column is near enough to take.
                let k = off(p, q) + if q.posts.is_some() {
                    if deep.is_some() { 60.0 } else { 3.0 }
                } else {
                    deep.as_ref().map_or(0.0, |w| if crosses(w, q) { 0.0 } else { 8.0 })
                };
                if k < best.0 && best.1.is_none() || k < 0.2 {
                    best = (k, None, Some(i));
                }
            }
            if let Some(i) = best.1 {
                b.posts[i].dead += d;
                b.posts[i].live += l;
                b.posts[i].fixed += x;
                b.posts[i].area += a;
            } else if let Some(i) = best.2 {
                if d + l + x > b.runs[i].most.0 {
                    b.runs[i].most = (d + l + x, if deep.is_some() { "a wall that spans" } else if wall { "a wall" } else { "a column" }, p);
                }
                let q = &b.runs[i];
                let w = way(q.a, q.b);
                let u = limit(((p.x - q.a.x) * w.x + (p.y - q.a.y) * w.y) / max(q.l, 1e-6), 0.0, 1.0);
                give(b, (i, u, 1.0), d, l, x, a);
            }
        }
    }
    for (f, p) in wants {
        let load = heavy.iter().filter(|h| dist2(h.0, p) < 0.1).map(|h| h.1).fold(0.0, max);
        prop(m, &levels, f, p, load);
    }
    // What the ground takes.
    let g = &levels[0];
    let mut feet = 0.0;
    let mut total = 0.0;
    let mut marks: Vec<Member> = Vec::new();
    let mut plot = 0.0;
    for r in g.rooms.iter() {
        plot += m.spaces[*r].area;
    }
    let long = 0.4572;
    for (r, storey) in levels.iter().flat_map(|l| l.runs.iter().map(move |r| (r, l.storey))) {
        if r.posts.is_some() || !r.earth || !r.bears {
            continue;
        }
        let load = r.dead + eased(r.live, r.fixed, 1.0, r.area);
        let wide = max(max(load / r.l / SOIL, long), r.t + 0.1);
        let wide = ceil(wide * 20.0) / 20.0;
        feet += wide * r.l;
        total += load;
        plot += r.t * r.l;
        marks.push(Member {
            storey, part: "footing", place: format!("{}, {} to {}, {}", tidy(r.a.x), tidy(r.a.y), tidy(r.b.x), tidy(r.b.y)),
            size: format!("strip {} mm wide, 1220 mm below ground", (wide * 1000.0 + 0.5) as i64), span: r.l, load, used: load / r.l / wide / SOIL,
        });
    }
    for (p, storey) in levels.iter().flat_map(|l| l.posts.iter().map(move |p| (p, l.storey))) {
        if !p.earth {
            continue;
        }
        let load = p.dead + eased(p.live, p.fixed, 4.0, p.area);
        let side = ceil(max(max(root(load / SOIL), long), p.other + 0.1) * 20.0) / 20.0;
        feet += side * side;
        total += load;
        marks.push(Member {
            storey, part: "footing", place: format!("{}, {}", tidy(p.at.x), tidy(p.at.y)),
            size: format!("pad {} x {} mm, 1220 mm below ground", (side * 1000.0 + 0.5) as i64, (side * 1000.0 + 0.5) as i64), span: side, load, used: load / side / side / SOIL,
        });
    }
    let press = total / max(plot, 1.0);
    let ground = if press > SOIL {
        marks.clear();
        marks.push(Member { storey: g.storey, part: "footing", place: "whole plan".to_string(), size: "piles or caissons to rock under a mat".to_string(), span: 0.0, load: total, used: 1.0 });
        format!("piles or caissons to rock: {} kN per m2 is more than sand takes", press as i64)
    } else if feet > plot * 0.5 {
        marks.clear();
        marks.push(Member { storey: g.storey, part: "footing", place: "whole plan".to_string(), size: "mat under the whole building".to_string(), span: 0.0, load: total, used: press / SOIL });
        format!("a mat under the whole building, {} kN per m2 on the soil", press as i64)
    } else {
        format!("strips and pads, {} m2 on medium dense sand, 1.22 m below ground", feet as i64)
    };
    // Wind and earthquake, for a building that stands by itself.
    if alone {
        let c = m.spaces[levels[0].rooms[0]].corners;
        let (u, v) = (way(c[0], c[1]), way(c[1], c[2]));
        let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
        for i in levels[0].rooms.iter() {
            for p in m.spaces[*i].corners.iter() {
                let (x, y) = (p.x * u.x + p.y * u.y, p.x * v.x + p.y * v.y);
                b = [min(b[0], x), min(b[1], y), max(b[2], x), max(b[3], y)];
            }
        }
        let skin = levels[0].runs.iter().map(|r| r.t).fold(0.1, max);
        let (w, d) = (b[2] - b[0] + 2.0 * skin, b[3] - b[1] + 2.0 * skin);
        let high = levels[n - 1].z + m.storeys.last().map_or(3.0, |s| s.height) - levels[0].z;
        let (sx, mx) = wind(high, d);
        let (sy, my) = wind(high, w);
        // Overturning by 0.6 dead and 0.6 wind (equation 16-19).
        let safe = min(weight * w / 2.0 / max(mx, 1.0), weight * d / 2.0 / max(my, 1.0));
        checks.push(("struct.overturn", safe, 1.0, false));
        // Earthquake: New York's map values on site class D.
        let sds = 2.0 / 3.0 * 1.57 * 0.296;
        let sd1 = 2.0 / 3.0 * 2.40 * 0.061;
        let r = match trade {
            Trade::Light => 6.5,
            Trade::Frame => 4.0,
            Trade::Old => 1.5,
        };
        let beat = 0.016 * power(high / 0.3048, 0.9);
        let cs = max(min(sds / r, sd1 / (beat * r)), max(0.044 * sds, 0.01));
        let quake = cs * weight;
        m.fact("Wind and earthquake", format!("wind {} kN on the long side, earthquake {} kN: {} governs", max(sx, sy) as i64, quake as i64, if max(sx, sy) >= quake { "wind" } else { "earthquake" }));
        if !tall && trade != Trade::Frame {
            // Bracing walls each way, on every storey.
            let need = 0.4 * max(w, d);
            for l in levels.iter() {
                let mut sum = [0.0, 0.0];
                for r in l.runs.iter() {
                    if r.posts.is_some() || !r.bears || r.t < 0.1 {
                        continue;
                    }
                    let e = way(r.a, r.b);
                    let along = size(e.x * u.x + e.y * u.y);
                    sum[if along > 0.7 { 0 } else { 1 }] += r.long;
                }
                for (k, s) in sum.iter().enumerate() {
                    let s = *s;
                    // Where glass takes the place of walls, steel portals carry
                    // the whole push of the storeys above, with pinned feet.
                    let up = levels[levels.len() - 1].z + 3.0 - l.z;
                    let push = max(0.6 * if k == 0 { sx } else { sy }, 0.7 * quake) * min(up / max(high, 1.0), 1.0);
                    let tall = 3.2;
                    let mut portal = None;
                    if s < need && trade == Trade::Light {
                        for count in [2, 3, 4] {
                            for (name, _, i, sm) in BEAMS.iter() {
                                let (i, sm) = (i * INCH * INCH * INCH * INCH, sm * INCH * INCH * INCH);
                                let v = push / (2 * count) as f64;
                                let used = max(v * tall / sm / (STEEL_YIELD / 1.67), v * tall * tall * tall / (3.0 * STEEL_E * i) / (tall / 400.0));
                                if used <= 1.0 && portal.is_none() {
                                    portal = Some((format!("{} steel portals of {}", count, name), used));
                                }
                            }
                        }
                    }
                    if let Some((name, used)) = portal {
                        checks.push(("struct.brace", 1.0 / max(used, 0.1), 1.0, false));
                        out.push(Member { storey: l.storey, part: "bracing", place: if k == 0 { "the long way".to_string() } else { "across".to_string() }, size: name, span: tall, load: push, used });
                        continue;
                    }
                    checks.push(("struct.brace", s / need, 1.0, false));
                    if s < need && faults.len() < 6 {
                        faults.push(format!("storey {} has {} m of bracing wall one way and needs {} m", l.storey, tidy(s), tidy(need)));
                    }
                }
            }
        }
        if tall {
            // Sway of the walls and columns together, as one cantilever.
            let mut sway: f64 = 0.0;
            for (axis, base) in [(u, mx), (v, my)] {
                let (mut a, mut first) = (0.0, 0.0);
                let mut parts = Vec::new();
                for r in levels[0].runs.iter() {
                    if r.posts.is_none() && r.bears {
                        let c = p2((r.a.x + r.b.x) / 2.0, (r.a.y + r.b.y) / 2.0);
                        let e = way(r.a, r.b);
                        let along = (e.x * axis.x + e.y * axis.y) * r.l;
                        parts.push((c.x * axis.x + c.y * axis.y, r.t * r.solid, r.t * r.solid * along * along / 12.0));
                    }
                }
                for p in levels[0].posts.iter() {
                    parts.push((p.at.x * axis.x + p.at.y * axis.y, p.side * p.other, 0.0));
                }
                for p in parts.iter() {
                    a += p.1;
                    first += p.0 * p.1;
                }
                let mid = first / max(a, 1e-6);
                let mut i = 0.0;
                for p in parts.iter() {
                    i += p.2 + p.1 * (p.0 - mid) * (p.0 - mid);
                }
                // Cracked concrete keeps 0.7 of its stiffness, and service wind
                // is 0.42 of the strength wind.
                let e = 57000.0 * root(8000.0) * PSI * 0.7;
                let even = base * 0.42 * 2.0 / (high * high);
                sway = max(sway, even * high * high * high * high / (8.0 * e * max(i, 1e-6)) / high);
            }
            checks.push(("struct.drift", sway, 0.0025, true));
        }
    }
    let mut kinds: Vec<(String, usize)> = Vec::new();
    for p in out.iter() {
        if p.part == "floor" || p.part == "wall" {
            let word = if p.size.contains("steel beam") { "steel beams" } else if p.size.contains("concrete slab") { "concrete slabs" } else if p.size.contains("joist") { "timber joists" }
                else if p.size.contains("timber beam") { "timber beams" } else if p.size.contains("stud") { "stud walls" } else if p.size.contains("brick") { "brick walls" }
                else if p.size.contains("ashlar") { "stone walls" } else if p.size.contains("concrete") { "concrete walls" } else { "unsolved parts" };
            match kinds.iter().position(|k| k.0 == word) {
                Some(i) => kinds[i].1 += 1,
                None => kinds.push((word.to_string(), 1)),
            }
        }
    }
    for (rule, value, bound, low) in checks {
        m.check(rule, value, bound, low);
    }
    out.append(&mut marks);
    m.bones.append(&mut out);
    Some(Report { kinds, ground, weight, faults })
}
