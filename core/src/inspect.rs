//! A second opinion on a finished model.
//!
//! The generators measure much of their own work while they draw, and report
//! it. This module trusts none of that. It reads only the finished model: the
//! triangles grouped by element, the rooms, the doors, the wall lines and the
//! storeys. Then it measures everything again. Every finding is named, has a
//! place (storey, room, coordinates) and a size, so that a person can go and
//! look at it. Nothing here writes to the model.
//!
//! Where a test cannot say anything, the report says "not applicable" or
//! "never checked", and why. A test is never dropped to make a run look
//! clean, and a tolerance is never widened without a reason written beside
//! it.

use crate::math::*;
use crate::model::*;

/// How bad a finding is.
pub const NOTE: u8 = 0;
pub const WARN: u8 = 1;
pub const FAULT: u8 = 2;

/// How a test came out on one model.
pub const NEVER: u8 = 0;
pub const PASSED: u8 = 1;
pub const FAILED: u8 = 2;
pub const SKIP: u8 = 3;

pub fn state_word(s: u8) -> &'static str {
    if s == PASSED {
        "passed"
    } else if s == FAILED {
        "failed"
    } else if s == SKIP {
        "not applicable"
    } else {
        "never checked"
    }
}

pub fn severity_word(s: u8) -> &'static str {
    if s == FAULT {
        "FAULT"
    } else if s == WARN {
        "warn"
    } else {
        "note"
    }
}

pub struct Test {
    pub id: &'static str,
    pub text: &'static str,
    pub severity: u8,
    /// What the test needs before it can say anything.
    pub needs: &'static str,
    pub source: &'static str,
}

/// The place of each test in `TESTS`, so that a check names it without
/// searching for it.
pub const T_OVERLAP: usize = 0;
pub const T_INSIDE: usize = 1;
pub const T_AREA: usize = 2;
pub const T_CLOSED: usize = 3;
pub const T_DOOR_WALL: usize = 4;
pub const T_DOOR_BETWEEN: usize = 5;
pub const T_DOOR_CLEAR: usize = 6;
pub const T_REACH: usize = 7;
pub const T_STAIR_ENDS: usize = 8;
pub const T_STAIR_HEAD: usize = 9;
pub const T_GUARD: usize = 10;
pub const T_WINDOW_WALL: usize = 11;
pub const T_WINDOW_AIR: usize = 12;
pub const T_ROOF: usize = 13;
pub const T_FURNISH_ROOM: usize = 14;
pub const T_STANDS: usize = 15;
pub const T_BEARS: usize = 16;
pub const T_FURNISH_FLOOR: usize = 17;
pub const T_FURNISH_CLASH: usize = 18;
pub const T_FLICKER: usize = 19;
pub const T_SAY_DOOR: usize = 20;
pub const T_SAY_STAIR: usize = 21;
pub const T_SAY_CORRIDOR: usize = 22;
pub const T_SAY_HEIGHT: usize = 23;

pub const TESTS: &[Test] = &[
    Test { id: "room.overlap", text: "Two rooms on one storey do not share floor", severity: FAULT, needs: "rooms", source: "Ours: two rooms cannot stand in the same place" },
    Test { id: "room.inside", text: "Every room lies within the walls of its storey", severity: FAULT, needs: "rooms and wall lines", source: "Ours: measured against the outline of the wall lines of that storey" },
    Test { id: "room.area", text: "The area recorded for a room is the area of its corners", severity: WARN, needs: "rooms", source: "Ours: the record and the shape have to agree" },
    Test { id: "wall.closed", text: "The outside walls close the storey", severity: WARN, needs: "wall lines", source: "Ours: a wall end on the outline must meet another wall end" },
    Test { id: "door.wall", text: "Every door sits in a wall opening of its storey", severity: FAULT, needs: "doors and wall lines", source: "Ours: a door is drawn as an opening in the plan, and has to be there" },
    Test { id: "door.between", text: "Every door lies between the two rooms it names", severity: FAULT, needs: "rooms and doors", source: "Ours: a door between two rooms has to touch both" },
    Test { id: "door.clear", text: "Floor is kept clear in front of a door on both sides", severity: WARN, needs: "doors and furniture", source: "furnish.door of the rule table, a design habit of this generator" },
    Test { id: "room.reach", text: "Every room can be reached from outside", severity: FAULT, needs: "rooms and doors", source: "IBC 2021 1003, 1016, as the rule exit.connected states it" },
    Test { id: "stair.ends", text: "A stair lands on real floor at both ends", severity: FAULT, needs: "stairs and surfaces", source: "Ours: a flight that starts or ends in the air cannot be walked" },
    Test { id: "stair.head", text: "Headroom over a stair is at least 2.032 m", severity: WARN, needs: "stairs and surfaces", source: "IBC 2021 1011.3, as the rule stair.headroom states it" },
    Test { id: "floor.guard", text: "A hole in a floor has a guard round it", severity: FAULT, needs: "rooms and surfaces", source: "IBC 2021 1015.2, which asks for a guard at an open side more than 30 in above the floor" },
    Test { id: "window.wall", text: "A window sits in an outside wall", severity: WARN, needs: "rooms and wall lines", source: "Ours: a window with a room on both sides gives no daylight" },
    Test { id: "window.air", text: "A window looks at open air, not at a wall within 1.5 m", severity: WARN, needs: "wall lines and walls", source: "Ours: 1.5 m is the least gap at which a window still gives light" },
    Test { id: "roof.over", text: "Every room on the top storey has a roof over it", severity: WARN, needs: "rooms and surfaces", source: "roof.covers of the rule table, a convention of this generator" },
    Test { id: "furnish.room", text: "Furniture stands inside a room", severity: WARN, needs: "rooms and furniture", source: "Ours: furniture outside every room stands in a wall or in the open" },
    Test { id: "part.stands", text: "Every solid part rests on the ground or on another part", severity: FAULT, needs: "solid parts", source: "Ours: a part that touches nothing cannot be built" },
    Test { id: "slab.bears", text: "A slab has something under its edges and its middle", severity: NOTE, needs: "solid parts", source: "Ours: reported only, because spans and sections are another lane's work" },
    Test { id: "furnish.floor", text: "Furniture that does not hang stands on a floor", severity: WARN, needs: "furniture and surfaces", source: "Ours: a chair in the air is a fault of the layout" },
    Test { id: "furnish.clash", text: "Furniture does not cut a wall or other furniture", severity: WARN, needs: "furniture", source: "furnish.route of the rule table, a convention of this generator" },
    Test { id: "face.flicker", text: "No two large faces of different parts lie in one plane and overlap", severity: NOTE, needs: "solid parts", source: "Ours: faces in one plane flicker when they are drawn" },
    Test { id: "say.door", text: "The door width recorded is the opening measured in the plan", severity: WARN, needs: "doors and wall lines", source: "Ours: the generator's own record, read back and measured" },
    Test { id: "say.stair", text: "The riser recorded is the riser measured on the treads", severity: WARN, needs: "stairs", source: "Ours: the generator's own record, read back and measured" },
    Test { id: "say.corridor", text: "The corridor width recorded is the width of the corridor rooms", severity: WARN, needs: "corridor rooms", source: "Ours: the generator's own record, read back and measured" },
    Test { id: "say.height", text: "The storey height recorded is the step between storey levels", severity: WARN, needs: "storeys", source: "Ours: the generator's own record, read back and measured" },
];

pub struct Finding {
    pub id: &'static str,
    pub severity: u8,
    pub storey: i32,
    pub place: String,
    pub at: V3,
    pub size: f64,
    pub unit: &'static str,
    pub text: String,
}

pub struct Score {
    pub id: &'static str,
    pub state: u8,
    pub tested: usize,
    pub failed: usize,
    pub worst: f64,
}

pub struct Report {
    pub scores: Vec<Score>,
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    /// Findings counted but left out of the list, to keep it short.
    pub left_out: usize,
}

/// At most this many findings of one kind are listed. The rest are counted.
const CAP: usize = 8;

struct Pad {
    scores: Vec<Score>,
    findings: Vec<Finding>,
    notes: Vec<String>,
    left_out: usize,
}

impl Pad {
    fn new() -> Pad {
        let mut scores = Vec::new();
        for t in TESTS.iter() {
            scores.push(Score { id: t.id, state: NEVER, tested: 0, failed: 0, worst: 0.0 });
        }
        Pad { scores, findings: Vec::new(), notes: Vec::new(), left_out: 0 }
    }
    fn note(&mut self, s: String) {
        self.notes.push(s);
    }
    /// One more thing looked at under this test.
    fn tried(&mut self, t: usize) {
        self.scores[t].tested += 1;
        if self.scores[t].state == NEVER {
            self.scores[t].state = PASSED;
        }
    }
    /// This test can say nothing about this model.
    fn skip(&mut self, t: usize) {
        if self.scores[t].state == NEVER {
            self.scores[t].state = SKIP;
        }
    }
    fn fault(&mut self, t: usize, storey: i32, place: String, at: V3, size: f64, unit: &'static str, text: String) {
        let s = &mut self.scores[t];
        s.state = FAILED;
        s.failed += 1;
        if size > s.worst {
            s.worst = size;
        }
        let shown = s.failed;
        if shown > CAP {
            self.left_out += 1;
            return;
        }
        self.findings.push(Finding { id: TESTS[t].id, severity: TESTS[t].severity, storey, place, at, size, unit, text });
    }
}

/// Two decimals, rounded the same way on every compiler.
pub fn n2(x: f64) -> String {
    let v = if x < 0.0 { -((-x * 100.0 + 0.5) as i64) } else { (x * 100.0 + 0.5) as i64 };
    let a = if v < 0 { -v } else { v };
    format!("{}{}.{}{}", if v < 0 { "-" } else { "" }, a / 100, a / 10 % 10, a % 10)
}

// Shapes.

fn area_of(c: &[V2; 4]) -> f64 {
    let mut a = 0.0;
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        a += p.x * q.y - q.x * p.y;
    }
    if a < 0.0 {
        -a / 2.0
    } else {
        a / 2.0
    }
}

fn mid_of(c: &[V2; 4]) -> V2 {
    let mut p = p2(0.0, 0.0);
    for q in c.iter() {
        p = p2(p.x + q.x / 4.0, p.y + q.y / 4.0);
    }
    p
}

fn box_of(c: &[V2; 4]) -> (V2, V2) {
    let (mut lo, mut hi) = (p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18));
    for q in c.iter() {
        lo = p2(min(lo.x, q.x), min(lo.y, q.y));
        hi = p2(max(hi.x, q.x), max(hi.y, q.y));
    }
    (lo, hi)
}

fn side_of(a: V2, b: V2, p: V2) -> f64 {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
}

fn seg_dist(a: V2, b: V2, p: V2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = dx * dx + dy * dy;
    let t = if l < 1e-12 { 0.0 } else { limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / l, 0.0, 1.0) };
    dist2(p, p2(a.x + dx * t, a.y + dy * t))
}

fn crossing(a: V2, b: V2, c: V2, d: V2) -> bool {
    let (s1, s2) = (side_of(a, b, c), side_of(a, b, d));
    let (s3, s4) = (side_of(c, d, a), side_of(c, d, b));
    (s1 > 0.0) != (s2 > 0.0) && (s3 > 0.0) != (s4 > 0.0)
}

/// How near a segment comes to a rectangle, and zero if it touches it.
fn seg_box(lo: V2, hi: V2, a: V2, b: V2) -> f64 {
    if (a.x >= lo.x && a.x <= hi.x && a.y >= lo.y && a.y <= hi.y) || (b.x >= lo.x && b.x <= hi.x && b.y >= lo.y && b.y <= hi.y) {
        return 0.0;
    }
    let c = [p2(lo.x, lo.y), p2(hi.x, lo.y), p2(hi.x, hi.y), p2(lo.x, hi.y)];
    let mut d = 1.0e18;
    for i in 0..4 {
        let (e, f) = (c[i], c[(i + 1) % 4]);
        if crossing(a, b, e, f) {
            return 0.0;
        }
        d = min(d, min(seg_dist(a, b, e), seg_dist(a, b, f)));
        d = min(d, min(seg_dist(e, f, a), seg_dist(e, f, b)));
    }
    d
}

/// How far a piece of furniture is from the middle of a wall, from a box
/// round its own triangles that lies along the wall.
fn beside(m: &Model, it: &Bit, a: V2, u: V2, len: f64) -> f64 {
    let (mut lo, mut hi) = (p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18));
    let e = 1e-6;
    for r in m.elems[it.elem].ranges.iter() {
        let q = &m.bufs[r.mat].pos;
        for k in 0..r.count / 3 {
            let mut c = [p2(0.0, 0.0); 3];
            let mut own = true;
            for (j, c) in c.iter_mut().enumerate() {
                let w = (r.start + k * 3 + j) * 3;
                let (x, y, z) = (q[w] as f64, q[w + 1] as f64, q[w + 2] as f64);
                own = own && x >= it.lo.x - e && x <= it.hi.x + e && y >= it.lo.y - e && y <= it.hi.y + e && z >= it.lo.z - e && z <= it.hi.z + e;
                *c = p2((x - a.x) * u.x + (y - a.y) * u.y, (y - a.y) * u.x - (x - a.x) * u.y);
            }
            if own {
                for c in c {
                    lo = p2(min(lo.x, c.x), min(lo.y, c.y));
                    hi = p2(max(hi.x, c.x), max(hi.y, c.y));
                }
            }
        }
    }
    if lo.x > hi.x {
        return 0.0;
    }
    seg_box(lo, hi, p2(0.0, 0.0), p2(len, 0.0))
}

/// Inside a convex shape, by the sign of the turn at every edge.
fn in_poly(poly: &Vec<V2>, p: V2) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let (mut pos, mut neg) = (0, 0);
    for i in 0..n {
        let d = side_of(poly[i], poly[(i + 1) % n], p);
        if d > 1e-9 {
            pos += 1;
        } else if d < -1e-9 {
            neg += 1;
        }
    }
    pos == 0 || neg == 0
}

fn out_dist(poly: &Vec<V2>, p: V2) -> f64 {
    if in_poly(poly, p) {
        return 0.0;
    }
    let n = poly.len();
    let mut d = 1.0e18;
    for i in 0..n {
        d = min(d, seg_dist(poly[i], poly[(i + 1) % n], p));
    }
    if d > 1.0e17 {
        0.0
    } else {
        d
    }
}

fn as_poly(c: &[V2; 4]) -> Vec<V2> {
    let mut poly = Vec::new();
    for q in c.iter() {
        poly.push(*q);
    }
    poly
}

fn in_quad(c: &[V2; 4], p: V2) -> bool {
    in_poly(&as_poly(c), p)
}

/// How far a point lies from the floor of a room.
fn space_dist(s: &crate::model::Space, p: V2) -> f64 {
    if s.parts.is_empty() {
        return quad_dist(&s.corners, p);
    }
    s.parts.iter().fold(1.0e18, |v: f64, r| min(v, out_dist(r, p)))
}

/// The floor of a room, from its pieces or its corners.
fn real_area(s: &crate::model::Space) -> f64 {
    if s.parts.is_empty() {
        return area_of(&s.corners);
    }
    s.parts.iter().map(|r| poly_area(r)).sum()
}

/// The floor that two rooms share, where one of them at least is in pieces.
fn shared_parts(s: &crate::model::Space, t: &crate::model::Space) -> (f64, V2) {
    let list = |s: &crate::model::Space| if s.parts.is_empty() { vec![as_poly(&s.corners)] } else { s.parts.clone() };
    let (a, b) = (list(s), list(t));
    let mut all = 0.0;
    let mut at = p2(0.0, 0.0);
    let ends = |r: &Vec<V2>| r.iter().fold((p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18)), |v, q| (p2(min(v.0.x, q.x), min(v.0.y, q.y)), p2(max(v.1.x, q.x), max(v.1.y, q.y))));
    let boxes: Vec<(V2, V2)> = b.iter().map(|r| ends(r)).collect();
    for p in a.iter() {
        let (lo, hi) = ends(p);
        for (j, q) in b.iter().enumerate() {
            if boxes[j].0.x > hi.x || boxes[j].1.x < lo.x || boxes[j].0.y > hi.y || boxes[j].1.y < lo.y {
                continue;
            }
            let mut r = p.clone();
            for i in 0..q.len() {
                r = clip(&r, q[i], q[(i + 1) % q.len()]);
            }
            let g = poly_area(&r);
            if g > 1.0e-6 {
                all += g;
                at = r[0];
            }
        }
    }
    (all, at)
}

fn quad_dist(c: &[V2; 4], p: V2) -> f64 {
    out_dist(&as_poly(c), p)
}

/// The part of `poly` on the left of the line a to b.
fn clip(poly: &Vec<V2>, a: V2, b: V2) -> Vec<V2> {
    let mut out: Vec<V2> = Vec::new();
    let n = poly.len();
    if n < 3 {
        return out;
    }
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let sp = side_of(a, b, p);
        let sq = side_of(a, b, q);
        if sp >= 0.0 {
            out.push(p);
        }
        if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
            let t = sp / (sp - sq);
            out.push(p2(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t));
        }
    }
    out
}

fn poly_area(poly: &Vec<V2>) -> f64 {
    let n = poly.len();
    if n < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        a += p.x * q.y - q.x * p.y;
    }
    if a < 0.0 {
        -a / 2.0
    } else {
        a / 2.0
    }
}

/// Anticlockwise, so that clipping keeps the inside.
fn turned(c: &[V2; 4]) -> Vec<V2> {
    let mut a = 0.0;
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        a += p.x * q.y - q.x * p.y;
    }
    let mut out = Vec::new();
    for i in 0..4 {
        out.push(if a < 0.0 { c[3 - i] } else { c[i] });
    }
    out
}

/// The floor that two rooms share, in square metres, and the middle of it.
fn shared(a: &[V2; 4], b: &[V2; 4]) -> (f64, V2) {
    let mut poly = turned(a);
    let edge = turned(b);
    for i in 0..4 {
        poly = clip(&poly, edge[i], edge[(i + 1) % 4]);
        if poly.len() < 3 {
            return (0.0, p2(0.0, 0.0));
        }
    }
    let mut mid = p2(0.0, 0.0);
    for q in poly.iter() {
        mid = p2(mid.x + q.x / poly.len() as f64, mid.y + q.y / poly.len() as f64);
    }
    (poly_area(&poly), mid)
}

/// The outline of a cloud of points, by gift wrapping, which needs no sort.
fn hull(pts: &Vec<V2>) -> Vec<V2> {
    // One point per place. The walk below cannot step away from a point that
    // lies on top of the one it stands on, and a tower draws thousands of
    // lines whose ends share a few hundred places, so they are thinned to a
    // millimetre first.
    let mut pure: Vec<V2> = Vec::new();
    let mut bins: Vec<Vec<usize>> = Vec::new();
    for _ in 0..1021 {
        bins.push(Vec::new());
    }
    for q in pts.iter() {
        let (kx, ky) = ((q.x * 1000.0) as i64, (q.y * 1000.0) as i64);
        let b = ((kx % 1021 + 1021) % 1021 * 31 + (ky % 1021 + 1021) % 1021) as usize % 1021;
        let mut seen = false;
        for i in bins[b].iter() {
            seen = seen || dist2(pure[*i], *q) < 1.0e-6;
        }
        if !seen {
            bins[b].push(pure.len());
            pure.push(*q);
        }
    }
    let pts = &pure;
    let n = pts.len();
    let mut out: Vec<V2> = Vec::new();
    if n < 3 {
        for p in pts.iter() {
            out.push(*p);
        }
        return out;
    }
    let mut start = 0;
    for i in 1..n {
        if pts[i].x < pts[start].x || (pts[i].x == pts[start].x && pts[i].y < pts[start].y) {
            start = i;
        }
    }
    let mut at = start;
    let mut guard = 0;
    let mut shut = false;
    loop {
        out.push(pts[at]);
        let mut next = if at + 1 < n { at + 1 } else { 0 };
        for i in 0..n {
            if i == at {
                continue;
            }
            let d = side_of(pts[at], pts[next], pts[i]);
            if d < -1e-12 || (d < 1e-12 && dist2(pts[at], pts[i]) > dist2(pts[at], pts[next])) {
                next = i;
            }
        }
        at = next;
        guard += 1;
        if at == start {
            shut = true;
        }
        if shut || guard > n + 4 {
            break;
        }
    }
    // A walk that does not come back to where it started has not drawn an
    // outline, and a broken chain would call rooms inside the building
    // outside it. The box of the points is used instead, which can only say
    // that a room lies outside everything that was drawn.
    if !shut {
        let (mut lo, mut hi) = (p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18));
        for q in pts.iter() {
            lo = p2(min(lo.x, q.x), min(lo.y, q.y));
            hi = p2(max(hi.x, q.x), max(hi.y, q.y));
        }
        out = vec![lo, p2(hi.x, lo.y), hi, p2(lo.x, hi.y)];
    }
    out
}

fn near_edge(edge: &Vec<V2>, p: V2, within: f64) -> bool {
    let n = edge.len();
    for i in 0..n {
        if seg_dist(edge[i], edge[(i + 1) % n], p) <= within {
            return true;
        }
    }
    false
}

/// Points spread over a room, at most `cap` of them.
fn spread(c: &[V2; 4], step: f64, cap: usize) -> Vec<V2> {
    let sx = max(dist2(c[0], c[1]), 0.1);
    let sy = max(dist2(c[1], c[2]), 0.1);
    let mut nu = (sx / step) as usize + 1;
    let mut nv = (sy / step) as usize + 1;
    while nu * nv > cap {
        if nu >= nv && nu > 1 {
            nu -= 1;
        } else if nv > 1 {
            nv -= 1;
        } else {
            break;
        }
    }
    let mut out = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let u = (i as f64 + 0.5) / nu as f64;
            let v = (j as f64 + 0.5) / nv as f64;
            let a = p2(lerp(c[0].x, c[1].x, u), lerp(c[0].y, c[1].y, u));
            let b = p2(lerp(c[3].x, c[2].x, u), lerp(c[3].y, c[2].y, u));
            out.push(p2(lerp(a.x, b.x, v), lerp(a.y, b.y, v)));
        }
    }
    out
}

// Parts.

fn solid(k: Kind) -> bool {
    k != Kind::Terrain && k != Kind::Road && k != Kind::Tree
}

/// Parts whose weight has to reach the ground. Ornaments and furniture have
/// tests of their own.
fn carries(k: Kind) -> bool {
    k == Kind::Wall || k == Kind::Slab || k == Kind::Column || k == Kind::Beam || k == Kind::Roof
        || k == Kind::Stair || k == Kind::Elevator || k == Kind::Vault || k == Kind::Partition
        || k == Kind::CurtainWall || k == Kind::Bridge || k == Kind::Footing || k == Kind::Railing
}

/// Surfaces that a person or a part can stand on.
fn floorish(k: Kind) -> bool {
    k == Kind::Slab || k == Kind::Stair || k == Kind::Terrain || k == Kind::Bridge || k == Kind::Roof
        || k == Kind::Footing || k == Kind::Road || k == Kind::Beam || k == Kind::Vault
}

/// Furniture meant to hang, which is not asked to stand on a floor.
fn hangs(name: &str) -> bool {
    name.contains("lamp") || name.contains("light") || name.contains("chandelier") || name.contains("lantern")
        || name.contains("sign") || name.contains("shield") || name.contains("curtain") || name.contains("banner")
        || name.contains("wall") || name.contains("shelf") || name.contains("mirror") || name.contains("picture")
        || name.contains("clock") || name.contains("bell") || name.contains("net") || name.contains("rig")
        || name.contains("screen") || name.contains("pipe") || name.contains("organ")
        || name.contains("craft") || name.contains("boat") || name.contains("chain") || name.contains("cable")
        || name.contains("wire") || name.contains("flag") || name.contains("vine") || name.contains("car ")
}

pub struct Lump {
    pub kind: Kind,
    pub elem: usize,
    pub lo: V3,
    pub hi: V3,
    pub tris: usize,
}

fn lumps(m: &Model) -> Vec<Lump> {
    let mut out = Vec::new();
    for i in 0..m.elems.len() {
        let e = &m.elems[i];
        let mut lo = p3(1.0e18, 1.0e18, 1.0e18);
        let mut hi = p3(-1.0e18, -1.0e18, -1.0e18);
        let mut n = 0;
        for r in e.ranges.iter() {
            let q = &m.bufs[r.mat].pos;
            for v in r.start..r.start + r.count {
                let (x, y, z) = (q[v * 3] as f64, q[v * 3 + 1] as f64, q[v * 3 + 2] as f64);
                lo = p3(min(lo.x, x), min(lo.y, y), min(lo.z, z));
                hi = p3(max(hi.x, x), max(hi.y, y), max(hi.z, z));
            }
            n += r.count / 3;
        }
        if n == 0 {
            continue;
        }
        out.push(Lump { kind: e.kind, elem: i, lo, hi, tris: n });
    }
    out
}

// A coarse grid over the plan, to find what lies near a box.

struct Net {
    cell: f64,
    x0: f64,
    y0: f64,
    cols: usize,
    rows: usize,
    bins: Vec<Vec<usize>>,
    wide: Vec<usize>,
    mark: Vec<u32>,
    stamp: u32,
}

impl Net {
    fn new(lo: V2, hi: V2, across: usize, count: usize) -> Net {
        let span = max(max(hi.x - lo.x, hi.y - lo.y), 1.0);
        let cell = max(span / across as f64, 0.5);
        let cols = ((hi.x - lo.x) / cell) as usize + 2;
        let rows = ((hi.y - lo.y) / cell) as usize + 2;
        let mut bins = Vec::new();
        for _ in 0..cols * rows {
            bins.push(Vec::new());
        }
        let mut mark = Vec::new();
        for _ in 0..count {
            mark.push(0);
        }
        Net { cell, x0: lo.x, y0: lo.y, cols, rows, bins, wide: Vec::new(), mark, stamp: 0 }
    }
    /// The same, but safe when the bounds are empty.
    fn over(lo: V2, hi: V2, across: usize, count: usize) -> Net {
        if hi.x < lo.x || hi.y < lo.y {
            return Net::new(p2(0.0, 0.0), p2(1.0, 1.0), 1, count);
        }
        Net::new(lo, hi, across, count)
    }
    fn span(&self, lo: V2, hi: V2) -> (usize, usize, usize, usize) {
        let i0 = limit((lo.x - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let i1 = limit((hi.x - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let j0 = limit((lo.y - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        let j1 = limit((hi.y - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        (i0, j0, i1, j1)
    }
    fn put(&mut self, i: usize, lo: V2, hi: V2) {
        let (i0, j0, i1, j1) = self.span(lo, hi);
        if (i1 - i0 + 1) * (j1 - j0 + 1) > 1024 {
            self.wide.push(i);
            return;
        }
        for j in j0..j1 + 1 {
            for k in i0..i1 + 1 {
                self.bins[j * self.cols + k].push(i);
            }
        }
    }
    fn near(&mut self, lo: V2, hi: V2, out: &mut Vec<usize>) {
        out.clear();
        self.stamp += 1;
        let s = self.stamp;
        let (i0, j0, i1, j1) = self.span(lo, hi);
        for j in j0..j1 + 1 {
            for k in i0..i1 + 1 {
                let b = j * self.cols + k;
                for x in 0..self.bins[b].len() {
                    let v = self.bins[b][x];
                    if self.mark[v] != s {
                        self.mark[v] = s;
                        out.push(v);
                    }
                }
            }
        }
        for x in 0..self.wide.len() {
            let v = self.wide[x];
            if self.mark[v] != s {
                self.mark[v] = s;
                out.push(v);
            }
        }
    }
}

// The height of the ground, read from the terrain and the roads.

struct Land {
    on: bool,
    cell: f64,
    x0: f64,
    y0: f64,
    cols: usize,
    rows: usize,
    z: Vec<f64>,
    deep: f64,
}

impl Land {
    fn new(m: &Model, lo: V2, hi: V2, deep: f64) -> Land {
        // The cell grows with the model, so that a city costs no more than a
        // house. A coarse cell holds the highest ground in it, which makes the
        // ground too high rather than too low: more parts then count as
        // standing on it, so the test under-reports and never invents a fault.
        let span = max(max(hi.x - lo.x, hi.y - lo.y), 1.0);
        let cell = limit(span / 256.0, 0.5, 8.0);
        let cols = ((hi.x - lo.x) / cell) as usize + 2;
        let rows = ((hi.y - lo.y) / cell) as usize + 2;
        let mut z = Vec::new();
        for _ in 0..cols * rows {
            z.push(deep);
        }
        let mut land = Land { on: false, cell, x0: lo.x, y0: lo.y, cols, rows, z, deep };
        for e in m.elems.iter() {
            if e.kind != Kind::Terrain && e.kind != Kind::Road && e.kind != Kind::Footing {
                continue;
            }
            for r in e.ranges.iter() {
                let q = &m.bufs[r.mat].pos;
                let t = r.count / 3;
                for k in 0..t {
                    let v = r.start + k * 3;
                    let (mut ax, mut ay, mut az) = (1.0e18, 1.0e18, -1.0e18);
                    let (mut bx, mut by) = (-1.0e18, -1.0e18);
                    for c in 0..3 {
                        let w = (v + c) * 3;
                        ax = min(ax, q[w] as f64);
                        bx = max(bx, q[w] as f64);
                        ay = min(ay, q[w + 1] as f64);
                        by = max(by, q[w + 1] as f64);
                        az = max(az, q[w + 2] as f64);
                    }
                    land.on = true;
                    land.raise(ax, ay, bx, by, az);
                }
            }
        }
        land
    }
    fn raise(&mut self, ax: f64, ay: f64, bx: f64, by: f64, z: f64) {
        let i0 = limit((ax - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let i1 = limit((bx - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let j0 = limit((ay - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        let j1 = limit((by - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        for j in j0..j1 + 1 {
            for i in i0..i1 + 1 {
                let b = j * self.cols + i;
                if z > self.z[b] {
                    self.z[b] = z;
                }
            }
        }
    }
    fn top(&self, x: f64, y: f64) -> f64 {
        if !self.on {
            return self.deep;
        }
        let i = limit((x - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let j = limit((y - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        self.z[j * self.cols + i]
    }
}

// Surfaces, for the tests that ask what lies above or below a point.

/// Faces flatter than this count as floor or as ceiling. A tread, a slab and
/// a shallow ramp are in; a wall and the string of a stair are out.
const FLAT: f64 = 0.5;

struct Deck {
    on: bool,
    cell: f64,
    x0: f64,
    y0: f64,
    cols: usize,
    rows: usize,
    tri: Vec<[V3; 3]>,
    up: Vec<bool>,
    /// 0 a built floor, 1 a stair, 2 the ground.
    sort: Vec<u8>,
    /// The element each surface belongs to, so that a finding can name what
    /// it found, and so that a part is not measured against itself.
    elem: Vec<usize>,
    bins: Vec<Vec<usize>>,
    wide: Vec<usize>,
}

/// Stands for "any element" where a query may skip one.
const ANY: usize = usize::MAX;

impl Deck {
    fn new(m: &Model, lo: V2, hi: V2) -> Deck {
        let span = max(max(hi.x - lo.x, hi.y - lo.y), 1.0);
        let cell = limit(span / 200.0, 0.8, 8.0);
        let cols = ((hi.x - lo.x) / cell) as usize + 2;
        let rows = ((hi.y - lo.y) / cell) as usize + 2;
        let mut bins = Vec::new();
        for _ in 0..cols * rows {
            bins.push(Vec::new());
        }
        let mut d = Deck { on: true, cell, x0: lo.x, y0: lo.y, cols, rows, tri: Vec::new(), up: Vec::new(), sort: Vec::new(), elem: Vec::new(), bins, wide: Vec::new() };
        let mut seen = 0;
        for e in m.elems.iter() {
            if !floorish(e.kind) {
                continue;
            }
            for r in e.ranges.iter() {
                seen += r.count / 3;
            }
        }
        // Beyond this a sweep spends more time on the surfaces than the
        // findings are worth. The report then says "never checked".
        if seen > 500_000 {
            d.on = false;
            return d;
        }
        for n in 0..m.elems.len() {
            let e = &m.elems[n];
            if !floorish(e.kind) {
                continue;
            }
            let sort = if e.kind == Kind::Stair {
                1
            } else if e.kind == Kind::Terrain || e.kind == Kind::Road {
                2
            } else {
                0
            };
            for r in e.ranges.iter() {
                let q = &m.bufs[r.mat].pos;
                let nq = &m.bufs[r.mat].nrm;
                let t = r.count / 3;
                for k in 0..t {
                    let v = r.start + k * 3;
                    let nz = nq[v * 4 + 2] as f64 / 127.0;
                    if nz < FLAT && nz > -FLAT {
                        continue;
                    }
                    let mut c = [p3(0.0, 0.0, 0.0); 3];
                    for i in 0..3 {
                        let w = (v + i) * 3;
                        c[i] = p3(q[w] as f64, q[w + 1] as f64, q[w + 2] as f64);
                    }
                    d.add(c, nz > 0.0, sort, n);
                }
            }
        }
        d
    }
    fn add(&mut self, c: [V3; 3], up: bool, sort: u8, elem: usize) {
        let id = self.tri.len();
        let (mut ax, mut ay, mut bx, mut by) = (1.0e18, 1.0e18, -1.0e18, -1.0e18);
        for q in c.iter() {
            ax = min(ax, q.x);
            bx = max(bx, q.x);
            ay = min(ay, q.y);
            by = max(by, q.y);
        }
        self.tri.push(c);
        self.up.push(up);
        self.sort.push(sort);
        self.elem.push(elem);
        let i0 = limit((ax - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let i1 = limit((bx - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let j0 = limit((ay - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        let j1 = limit((by - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        if (i1 - i0 + 1) * (j1 - j0 + 1) > 4096 {
            self.wide.push(id);
            return;
        }
        for j in j0..j1 + 1 {
            for i in i0..i1 + 1 {
                self.bins[j * self.cols + i].push(id);
            }
        }
    }
    fn cell_at(&self, x: f64, y: f64) -> usize {
        let i = limit((x - self.x0) / self.cell, 0.0, (self.cols - 1) as f64) as usize;
        let j = limit((y - self.y0) / self.cell, 0.0, (self.rows - 1) as f64) as usize;
        j * self.cols + i
    }
    fn height(&self, id: usize, p: V2) -> Option<f64> {
        let c = &self.tri[id];
        let (a, b, e) = (p2(c[0].x, c[0].y), p2(c[1].x, c[1].y), p2(c[2].x, c[2].y));
        let d1 = side_of(a, b, p);
        let d2 = side_of(b, e, p);
        let d3 = side_of(e, a, p);
        let ok = (d1 >= -1e-9 && d2 >= -1e-9 && d3 >= -1e-9) || (d1 <= 1e-9 && d2 <= 1e-9 && d3 <= 1e-9);
        if !ok {
            return None;
        }
        let w = d1 + d2 + d3;
        if w < 1e-12 && w > -1e-12 {
            return Some(c[0].z);
        }
        Some((c[2].z * d1 + c[0].z * d2 + c[1].z * d3) / w)
    }
    /// The highest floor within `band` of `z`, and the element it belongs to.
    /// `skip` leaves one element out, so that a part is not measured against
    /// its own surfaces.
    fn floor_near(&self, x: f64, y: f64, z: f64, band: f64, ground: bool, skip: usize) -> Option<(f64, usize)> {
        if !self.on {
            return None;
        }
        let p = p2(x, y);
        let b = self.cell_at(x, y);
        let mut best: Option<(f64, usize)> = None;
        for pass in 0..2 {
            let list = if pass == 0 { &self.bins[b] } else { &self.wide };
            for i in 0..list.len() {
                let id = list[i];
                if !self.up[id] || (!ground && self.sort[id] == 2) || self.elem[id] == skip {
                    continue;
                }
                if let Some(h) = self.height(id, p) {
                    if h <= z + band && h >= z - band {
                        let take = match best {
                            Some((w, _)) => h > w,
                            None => true,
                        };
                        if take {
                            best = Some((h, self.elem[id]));
                        }
                    }
                }
            }
        }
        best
    }
    /// The highest surface of one element at this point, within `band` of
    /// `z`. Used to stand on the treads of a flight and nothing else.
    fn own(&self, x: f64, y: f64, z: f64, band: f64, elem: usize) -> Option<f64> {
        if !self.on {
            return None;
        }
        let p = p2(x, y);
        let b = self.cell_at(x, y);
        let mut best: Option<f64> = None;
        for pass in 0..2 {
            let list = if pass == 0 { &self.bins[b] } else { &self.wide };
            for i in 0..list.len() {
                let id = list[i];
                if !self.up[id] || self.elem[id] != elem {
                    continue;
                }
                if let Some(h) = self.height(id, p) {
                    if h <= z + band && h >= z - band {
                        best = Some(match best {
                            Some(w) => max(w, h),
                            None => h,
                        });
                    }
                }
            }
        }
        best
    }
    /// The lowest surface above `z`, within `reach`.
    fn above(&self, x: f64, y: f64, z: f64, least: f64, reach: f64, skip: usize) -> Option<(f64, usize)> {
        if !self.on {
            return None;
        }
        let p = p2(x, y);
        let b = self.cell_at(x, y);
        let mut best: Option<(f64, usize)> = None;
        for pass in 0..2 {
            let list = if pass == 0 { &self.bins[b] } else { &self.wide };
            for i in 0..list.len() {
                let id = list[i];
                if self.sort[id] == 2 || self.elem[id] == skip {
                    continue;
                }
                if let Some(h) = self.height(id, p) {
                    if h > z + least && h < z + reach {
                        let take = match best {
                            Some((w, _)) => h < w,
                            None => true,
                        };
                        if take {
                            best = Some((h, self.elem[id]));
                        }
                    }
                }
            }
        }
        best
    }
}

/// One piece of a part: a box round a group of triangles that touch. A
/// generator draws all the chairs of a room as one element, so the box of
/// the element says nothing. The pieces say where the chairs are.
struct Bit {
    lump: usize,
    elem: usize,
    lo: V3,
    hi: V3,
    /// How far it reaches along slanted directions as well, so that a
    /// thing that stands askew is not taken for the square box round it.
    way: [(f64, f64); 22],
}

const ALL: [(f64, f64); 22] = [(-1.0e9, 1.0e9); 22];

/// The cosine and sine of every seven and a half degrees, without the two
/// that the box itself has.
const WAY: [(f64, f64); 22] = [
    (0.991445, 0.130526), (0.965926, 0.258819), (0.923880, 0.382683), (0.866025, 0.500000),
    (0.793353, 0.608761), (0.707107, 0.707107), (0.608761, 0.793353), (0.500000, 0.866025),
    (0.382683, 0.923880), (0.258819, 0.965926), (0.130526, 0.991445), (-0.130526, 0.991445),
    (-0.258819, 0.965926), (-0.382683, 0.923880), (-0.500000, 0.866025), (-0.608761, 0.793353),
    (-0.707107, 0.707107), (-0.793353, 0.608761), (-0.866025, 0.500000), (-0.923880, 0.382683),
    (-0.965926, 0.258819), (-0.991445, 0.130526),
];

fn slant(k: usize, x: f64, y: f64) -> f64 {
    let d = WAY[k];
    x * d.0 + y * d.1
}

/// The pieces of the furniture and the columns, and where each part's pieces
/// begin and end in the list.
fn chunks(m: &Model, ls: &Vec<Lump>) -> (Vec<Bit>, Vec<(usize, usize, usize)>) {
    let mut bits: Vec<Bit> = Vec::new();
    let mut runs: Vec<(usize, usize, usize)> = Vec::new();
    for i in 0..ls.len() {
        let l = &ls[i];
        if l.kind != Kind::Furniture && l.kind != Kind::Column {
            continue;
        }
        let start = bits.len();
        // A part drawn with more triangles than this is left as one box, and
        // the box is all the test can say about it.
        if l.tris > 4000 {
            bits.push(Bit { lump: i, elem: l.elem, lo: l.lo, hi: l.hi, way: ALL });
            runs.push((i, start, bits.len()));
            continue;
        }
        let e = &m.elems[l.elem];
        for r in e.ranges.iter() {
            let q = &m.bufs[r.mat].pos;
            let t = r.count / 3;
            for k in 0..t {
                let v = r.start + k * 3;
                let (mut lo, mut hi) = (p3(1.0e18, 1.0e18, 1.0e18), p3(-1.0e18, -1.0e18, -1.0e18));
                let mut way = [(1.0e18, -1.0e18); 22];
                for c in 0..3 {
                    let w = (v + c) * 3;
                    let (x, y, z) = (q[w] as f64, q[w + 1] as f64, q[w + 2] as f64);
                    lo = p3(min(lo.x, x), min(lo.y, y), min(lo.z, z));
                    hi = p3(max(hi.x, x), max(hi.y, y), max(hi.z, z));
                    for g in 0..22 {
                        let u = slant(g, x, y);
                        way[g] = (min(way[g].0, u), max(way[g].1, u));
                    }
                }
                // Grown into the first piece it touches, or kept as a new
                // one. Beyond 48 pieces the nearest one takes it, so that a
                // part with many triangles still costs little.
                let mut into = bits.len();
                for b in start..bits.len() {
                    let o = &bits[b];
                    if lo.x <= o.hi.x + 0.06 && hi.x >= o.lo.x - 0.06 && lo.y <= o.hi.y + 0.06 && hi.y >= o.lo.y - 0.06 && lo.z <= o.hi.z + 0.06 && hi.z >= o.lo.z - 0.06 {
                        into = b;
                        break;
                    }
                }
                if into == bits.len() && bits.len() - start >= 48 {
                    into = start;
                }
                if into < bits.len() {
                    let o = &mut bits[into];
                    o.lo = p3(min(o.lo.x, lo.x), min(o.lo.y, lo.y), min(o.lo.z, lo.z));
                    o.hi = p3(max(o.hi.x, hi.x), max(o.hi.y, hi.y), max(o.hi.z, hi.z));
                    for g in 0..22 {
                        o.way[g] = (min(o.way[g].0, way[g].0), max(o.way[g].1, way[g].1));
                    }
                } else {
                    bits.push(Bit { lump: i, elem: l.elem, lo, hi, way });
                }
            }
        }
        if bits.len() == start {
            bits.push(Bit { lump: i, elem: l.elem, lo: l.lo, hi: l.hi, way: ALL });
        }
        runs.push((i, start, bits.len()));
    }
    (bits, runs)
}

/// A large level face, for the test that looks for flicker.
struct Face {
    z: i64,
    lo: V2,
    hi: V2,
    elem: usize,
    tri: [V2; 3],
}

/// How much two level triangles cover of each other, by cutting the first
/// along the three sides of the second.
fn covered(a: &[V2; 3], b: &[V2; 3]) -> f64 {
    let turn = |p: V2, q: V2, r: V2| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let way = if turn(b[0], b[1], b[2]) < 0.0 { -1.0 } else { 1.0 };
    let mut left: Vec<V2> = a.to_vec();
    for i in 0..3 {
        let (p, q) = (b[i], b[(i + 1) % 3]);
        let mut next = Vec::new();
        for k in 0..left.len() {
            let (u, v) = (left[k], left[(k + 1) % left.len()]);
            let (du, dv) = (turn(p, q, u) * way, turn(p, q, v) * way);
            if du >= 0.0 {
                next.push(u);
            }
            if (du > 0.0 && dv < 0.0) || (du < 0.0 && dv > 0.0) {
                let t = du / (du - dv);
                next.push(p2(lerp(u.x, v.x, t), lerp(u.y, v.y, t)));
            }
        }
        left = next;
        if left.len() < 3 {
            return 0.0;
        }
    }
    let mut sum = 0.0;
    for k in 0..left.len() {
        let (u, v) = (left[k], left[(k + 1) % left.len()]);
        sum += u.x * v.y - v.x * u.y;
    }
    (if sum < 0.0 { -sum } else { sum }) * 0.5
}

// The whole inspection.

pub fn inspect(m: &Model) -> Report {
    let ls = lumps(m);
    let mut lo = p2(1.0e18, 1.0e18);
    let mut hi = p2(-1.0e18, -1.0e18);
    let mut deep = 0.0;
    for l in ls.iter() {
        lo = p2(min(lo.x, l.lo.x), min(lo.y, l.lo.y));
        hi = p2(max(hi.x, l.hi.x), max(hi.y, l.hi.y));
        deep = min(deep, l.lo.z);
    }
    for s in m.spaces.iter() {
        for c in s.corners.iter() {
            lo = p2(min(lo.x, c.x), min(lo.y, c.y));
            hi = p2(max(hi.x, c.x), max(hi.y, c.y));
        }
    }
    let mut p = Pad::new();
    if ls.is_empty() {
        p.note("the model holds no elements".to_string());
        for t in 0..TESTS.len() {
            p.skip(t);
        }
        return Report { scores: p.scores, findings: p.findings, notes: p.notes, left_out: p.left_out };
    }
    let land = Land::new(m, lo, hi, deep - 1000.0);
    let deck = Deck::new(m, lo, hi);
    if !deck.on {
        p.note("too many surfaces to measure, so the tests that ask what lies above or below a point were not run".to_string());
    }
    if m.spaces.is_empty() {
        p.note("the model has no rooms, so only the tests of the solid apply".to_string());
    }
    if m.plan.is_empty() {
        p.note("the model has no wall lines".to_string());
    }
    if m.doors.is_empty() {
        p.note("the model has no doors".to_string());
    }

    let (bits, runs) = chunks(m, &ls);
    let mut net = Net::over(lo, hi, 96, bits.len());
    for i in 0..bits.len() {
        net.put(i, p2(bits[i].lo.x, bits[i].lo.y), p2(bits[i].hi.x, bits[i].hi.y));
    }
    rooms(m, &mut p);
    wall_ends(m, &mut p);
    doors(m, &bits, &mut net, &mut p);
    reach(m, &ls, &mut p);
    stairs(m, &ls, &deck, &mut p);
    holes(m, &ls, &deck, &mut p);
    windows(m, &ls, lo, hi, &mut p);
    roofs(m, &ls, lo, hi, &mut p);
    stands(m, &ls, &land, deep, lo, hi, &mut p);
    furniture(m, &ls, &bits, &runs, &mut net, &deck, lo, hi, &mut p);
    flicker(m, &ls, &mut p);
    agree(m, &ls, &mut p);

    for t in 0..TESTS.len() {
        p.skip(t);
    }
    Report { scores: p.scores, findings: p.findings, notes: p.notes, left_out: p.left_out }
}

/// The highest storey that holds rooms.
fn top_storey(m: &Model) -> i32 {
    let mut top = -1_000_000;
    for s in m.spaces.iter() {
        if s.storey > top {
            top = s.storey;
        }
    }
    top
}

fn storey_list(m: &Model) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for s in m.spaces.iter() {
        let mut got = false;
        for f in out.iter() {
            if *f == s.storey {
                got = true;
            }
        }
        if !got {
            out.push(s.storey);
        }
    }
    out
}

fn rooms(m: &Model, p: &mut Pad) {
    let n = m.spaces.len();
    if n == 0 {
        return;
    }
    // The area recorded against the area between the corners.
    for i in 0..n {
        let s = &m.spaces[i];
        let real = real_area(s);
        p.tried(T_AREA);
        // Two parts in a hundred, or a twentieth of a square metre, covers
        // corners written as 32-bit numbers.
        let slack = max(0.05, real * 0.02);
        let off = if s.area > real { s.area - real } else { real - s.area };
        if off > slack {
            let c = mid_of(&s.corners);
            p.fault(T_AREA, s.storey, s.name.clone(), p3(c.x, c.y, s.level), off, "m2",
                format!("{} m2 recorded, {} m2 between the corners", n2(s.area), n2(real)));
        }
    }
    // Two rooms in one place. Rooms are only compared when they are on the
    // same storey and their heights overlap by more than a step, so that
    // split levels and galleries are not called a fault.
    let (mut blo, mut bhi) = (p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18));
    for s in m.spaces.iter() {
        let (a, b) = box_of(&s.corners);
        blo = p2(min(blo.x, a.x), min(blo.y, a.y));
        bhi = p2(max(bhi.x, b.x), max(bhi.y, b.y));
    }
    let mut net = Net::over(blo, bhi, 64, n);
    for i in 0..n {
        let (a, b) = box_of(&m.spaces[i].corners);
        net.put(i, a, b);
    }
    let mut got: Vec<usize> = Vec::new();
    for i in 0..n {
        let s = &m.spaces[i];
        let (a, b) = box_of(&s.corners);
        p.tried(T_OVERLAP);
        net.near(a, b, &mut got);
        for x in 0..got.len() {
            let j = got[x];
            if j <= i {
                continue;
            }
            let t = &m.spaces[j];
            if t.storey != s.storey {
                continue;
            }
            let up = min(s.level + s.height, t.level + t.height) - max(s.level, t.level);
            if up < 0.3 {
                continue;
            }
            // A quarter of a square metre: smaller than any room, and larger
            // than the rounding of corners.
            let (over, c) = if s.parts.is_empty() && t.parts.is_empty() {
                shared(&s.corners, &t.corners)
            } else {
                shared_parts(s, t)
            };
            if over > 0.25 {
                // The place is the middle of the shared floor itself, with
                // the two rooms behind it, so that the fault can be found.
                let (sa, sb) = box_of(&s.corners);
                let (ta, tb) = box_of(&t.corners);
                p.fault(T_OVERLAP, s.storey, format!("{} and {}", s.name, t.name), p3(c.x, c.y, s.level), over, "m2",
                    format!("{} m2 of floor lies in both rooms, {} from {} {} to {} {} and {} from {} {} to {} {}", n2(over),
                        s.name, n2(sa.x), n2(sa.y), n2(sb.x), n2(sb.y), t.name, n2(ta.x), n2(ta.y), n2(tb.x), n2(tb.y)));
            }
        }
    }
    // Within the walls of the storey. The outline is the hull of the wall
    // lines of that storey: wide for an L-shaped plan, but it catches a room
    // put outside the building.
    let floors = storey_list(m);
    for f in floors.iter() {
        let mut pts: Vec<V2> = Vec::new();
        let mut thick: f64 = 0.0;
        for l in m.plan.iter() {
            if l.storey != *f || l.kind == 3 {
                continue;
            }
            pts.push(l.a);
            pts.push(l.b);
            thick = max(thick, l.t);
        }
        if pts.len() < 6 {
            continue;
        }
        let edge = hull(&pts);
        // The outline has to describe the storey before a room can be
        // measured against it. Some generators draw a few lines only, for a
        // lift shaft or a stair, and the outline is then far smaller than the
        // rooms themselves. Measuring against it would call every room of the
        // storey wrong, so the test says nothing instead.
        let mut floor_area = 0.0;
        let mut rooms_here = 0;
        for i in 0..n {
            if m.spaces[i].storey == *f {
                floor_area += real_area(&m.spaces[i]);
                rooms_here += 1;
            }
        }
        if rooms_here == 0 {
            continue;
        }
        if poly_area(&edge) < floor_area * 0.5 {
            p.note(format!("the plan of storey {} covers {} m2, less than half the {} m2 of its rooms, so the rooms cannot be measured against it", f, n2(poly_area(&edge)), n2(floor_area)));
            continue;
        }
        // Half a wall, and half a metre more for an eaves line or a bay.
        let room = thick / 2.0 + 0.6;
        for i in 0..n {
            let s = &m.spaces[i];
            if s.storey != *f {
                continue;
            }
            p.tried(T_INSIDE);
            let mut worst = 0.0;
            // A room in pieces is measured by its pieces: the box round a
            // bent or slanted one reaches past its walls.
            if s.parts.is_empty() {
                for c in s.corners.iter() {
                    worst = max(worst, out_dist(&edge, *c));
                }
            }
            for c in s.parts.iter().flatten() {
                worst = max(worst, out_dist(&edge, *c));
            }
            if worst > room {
                let c = mid_of(&s.corners);
                // The room and the outline are named by their boxes, so that
                // the two can be compared where they disagree.
                let (sa, sb) = box_of(&s.corners);
                let (mut ea, mut eb) = (p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18));
                for q in edge.iter() {
                    ea = p2(min(ea.x, q.x), min(ea.y, q.y));
                    eb = p2(max(eb.x, q.x), max(eb.y, q.y));
                }
                p.fault(T_INSIDE, s.storey, s.name.clone(), p3(c.x, c.y, s.level), worst - room, "m",
                    format!("a corner lies {} m outside the walls of the storey, the room from {} {} to {} {} and the walls from {} {} to {} {}",
                        n2(worst), n2(sa.x), n2(sa.y), n2(sb.x), n2(sb.y), n2(ea.x), n2(ea.y), n2(eb.x), n2(eb.y)));
            }
        }
    }
}

/// A loose end in the outside walls of a storey.
fn wall_ends(m: &Model, p: &mut Pad) {
    if m.plan.is_empty() {
        return;
    }
    let mut floors: Vec<i32> = Vec::new();
    for l in m.plan.iter() {
        if l.kind == 3 {
            continue;
        }
        let mut got = false;
        for f in floors.iter() {
            if *f == l.storey {
                got = true;
            }
        }
        if !got {
            floors.push(l.storey);
        }
    }
    for f in floors.iter() {
        let mut seg: Vec<usize> = Vec::new();
        let mut ends: Vec<V2> = Vec::new();
        for i in 0..m.plan.len() {
            let l = &m.plan[i];
            // A line with no thickness is not a wall. A generator draws one
            // to record a boundary that is open for its whole width, as
            // between two zones of one floor plate, and nothing is built
            // there, so it neither closes a storey nor leaves a gap in it.
            // This is the same cut that bones.rs makes before it asks a wall
            // to carry anything.
            if l.storey == *f && l.kind != 3 && l.t >= 0.05 {
                seg.push(i);
                ends.push(l.a);
                ends.push(l.b);
            }
        }
        if seg.len() < 4 || seg.len() > 10_000 {
            continue;
        }
        let edge = hull(&ends);
        let (mut blo, mut bhi) = (p2(1.0e18, 1.0e18), p2(-1.0e18, -1.0e18));
        for q in ends.iter() {
            blo = p2(min(blo.x, q.x), min(blo.y, q.y));
            bhi = p2(max(bhi.x, q.x), max(bhi.y, q.y));
        }
        let mut net = Net::over(blo, bhi, 64, seg.len());
        for i in 0..seg.len() {
            let l = &m.plan[seg[i]];
            net.put(i, p2(min(l.a.x, l.b.x), min(l.a.y, l.b.y)), p2(max(l.a.x, l.b.x), max(l.a.y, l.b.y)));
        }
        let mut got: Vec<usize> = Vec::new();
        for i in 0..seg.len() {
            for end in 0..2 {
                let q = if end == 0 { m.plan[seg[i]].a } else { m.plan[seg[i]].b };
                // Only the ends that lie on the outline of the storey,
                // because an open plan inside is no fault.
                if !near_edge(&edge, q, 0.5) {
                    continue;
                }
                p.tried(T_CLOSED);
                // Three metres, so that the finding can say how wide the gap
                // really is instead of only that one was found.
                net.near(p2(q.x - 3.0, q.y - 3.0), p2(q.x + 3.0, q.y + 3.0), &mut got);
                let mut best = 1.0e18;
                for x in 0..got.len() {
                    let j = got[x];
                    if j == i {
                        continue;
                    }
                    // Another wall anywhere along its length, because an
                    // inside wall meets an outside one between its ends.
                    let o = &m.plan[seg[j]];
                    best = min(best, seg_dist(o.a, o.b, q));
                }
                // Walls that meet share a point to the millimetre, so 0.05 m
                // is already a gap and not a rounding.
                if best > 0.05 {
                    let (gap, how) = if best > 1.0e17 {
                        (3.0, "no other wall stands within 3 m".to_string())
                    } else {
                        (best, format!("the nearest other wall is {} m away", n2(best)))
                    };
                    p.fault(T_CLOSED, *f, "wall end".to_string(), p3(q.x, q.y, 0.0), gap, "m",
                        format!("a wall ends at {} {} and {}", n2(q.x), n2(q.y), how));
                }
            }
        }
    }
}

/// Doors: in a wall, between the rooms they name, and not blocked.
fn abs1(x: f64) -> f64 {
    max(x, -x)
}

fn doors(m: &Model, bits: &Vec<Bit>, net: &mut Net, p: &mut Pad) {
    if m.doors.is_empty() {
        return;
    }
    let n = m.spaces.len();
    // Openings have to be drawn in the plan before a door can be measured
    // against one. Several generators record their doors and draw no
    // openings. That is a gap in what they report, and the test then says
    // nothing rather than failing every door of the building.
    let mut holes = 0;
    for l in m.plan.iter() {
        if l.kind == 2 || l.kind == 4 {
            holes += 1;
        }
    }
    if holes == 0 {
        p.note("no opening is drawn in the plan, so the doors cannot be measured against one".to_string());
    }
    let mut got: Vec<usize> = Vec::new();
    for d in m.doors.iter() {
        if d.a >= n {
            continue;
        }
        let sa = &m.spaces[d.a];
        // A link between two storeys is a stair or a lift, not an opening in
        // a wall, and the tests of the stairs look at it.
        let up = d.b < n && m.spaces[d.b].storey != sa.storey;
        let mut hold: Option<(V2, V2, f64)> = None;
        // An open side between two parts of one floor is no door: nothing
        // swings there and nobody is stopped by a table that stands on it.
        let mut bare = false;
        if holes > 0 && !up {
            p.tried(T_DOOR_WALL);
            let mut best = 1.0e18;
            for l in m.plan.iter() {
                if l.kind != 2 && l.kind != 4 {
                    continue;
                }
                let mine = l.storey == sa.storey || (d.b < n && l.storey == m.spaces[d.b].storey);
                if !mine {
                    continue;
                }
                let away = seg_dist(l.a, l.b, d.at);
                if away < best {
                    best = away;
                    hold = Some((l.a, l.b, dist2(l.a, l.b)));
                    bare = l.kind == 4 && l.t < 0.05 && dist2(l.a, l.b) > 6.0;
                }
            }
            // A door is recorded at the middle of its opening, so it should
            // sit on the line. Half a metre allows a leaf set in a reveal.
            if best > 0.5 {
                let gap = if best > 1.0e17 { 0.0 } else { best };
                p.fault(T_DOOR_WALL, sa.storey, format!("door from {}", sa.name), p3(d.at.x, d.at.y, sa.level), gap, "m",
                    format!("the nearest opening in the plan is {} m away", n2(gap)));
                hold = None;
            }
        }
        // Between the rooms it names.
        p.tried(T_DOOR_BETWEEN);
        let da = space_dist(sa, d.at);
        let db = if d.b < n { space_dist(&m.spaces[d.b], d.at) } else { 0.0 };
        let far = max(da, db);
        // A door stands in the wall between the rooms, so it lies outside
        // both by about half a wall. Nine tenths of a metre covers the
        // thickest wall that this generator builds.
        if far > 0.9 {
            let name = if d.b < n { m.spaces[d.b].name.clone() } else { "outside".to_string() };
            p.fault(T_DOOR_BETWEEN, sa.storey, format!("door {} to {}", sa.name, name), p3(d.at.x, d.at.y, sa.level), far, "m",
                format!("{} m from {} and {} m from {}", n2(da), sa.name, n2(db), name));
        }
        // The opening measured against the width recorded.
        if let Some((_, _, long)) = hold {
            p.tried(T_SAY_DOOR);
            let off = if long > d.width { long - d.width } else { d.width - long };
            // Eight centimetres: a frame takes a little of the opening.
            if off > 0.08 {
                p.fault(T_SAY_DOOR, sa.storey, format!("door from {}", sa.name), p3(d.at.x, d.at.y, sa.level), off, "m",
                    format!("{} m recorded, {} m measured in the plan", n2(d.width), n2(long)));
            }
        }
        // Clear floor on both sides.
        if !bits.is_empty() && !up && !bare {
            p.tried(T_DOOR_CLEAR);
            let mut wall = p2(0.0, 1.0);
            if let Some((a, b, long)) = hold {
                if long > 1e-6 {
                    wall = p2((b.x - a.x) / long, (b.y - a.y) / long);
                }
            }
            let out = p2(-wall.y, wall.x);
            let mut worst = 0.0;
            let mut place = p3(d.at.x, d.at.y, sa.level);
            let mut what = 0;
            for side in 0..2 {
                let k = if side == 0 { 1.0 } else { -1.0 };
                // As wide as the door and as deep, but no deeper than a
                // metre and a half: a front ten metres wide does not need
                // ten metres clear before it.
                let half = max(d.width, 0.8) / 2.0;
                let deep = min(half, 0.75);
                let c = p2(d.at.x + out.x * k * deep, d.at.y + out.y * k * deep);
                let hx = min(half, abs1(wall.x) * half + abs1(out.x) * deep);
                let hy = min(half, abs1(wall.y) * half + abs1(out.y) * deep);
                net.near(p2(c.x - hx, c.y - hy), p2(c.x + hx, c.y + hy), &mut got);
                for x in 0..got.len() {
                    let b = &bits[got[x]];
                    if b.hi.z < sa.level + 0.1 || b.lo.z > sa.level + 2.1 {
                        continue;
                    }
                    let over = min(b.hi.x, c.x + hx) - max(b.lo.x, c.x - hx);
                    let deep = min(b.hi.y, c.y + hy) - max(b.lo.y, c.y - hy);
                    let mut bite = min(over, deep);
                    // A door in a slanted wall has a slanted floor before it,
                    // and a thing that stands askew is measured askew.
                    for (g, w) in WAY.iter().enumerate() {
                        let half = min(half, 1.0e6);
                        let reach = half * abs1(wall.x * w.0 + wall.y * w.1) + min(half, 0.75) * abs1(out.x * w.0 + out.y * w.1);
                        let at = c.x * w.0 + c.y * w.1;
                        bite = min(bite, min(b.way[g].1, at + reach) - max(b.way[g].0, at - reach));
                    }
                    if bite > worst {
                        worst = bite;
                        what = got[x];
                        place = p3((max(b.lo.x, c.x - hx) + min(b.hi.x, c.x + hx)) / 2.0, (max(b.lo.y, c.y - hy) + min(b.hi.y, c.y + hy)) / 2.0, sa.level);
                    }
                }
            }
            // A tenth of a metre: a skirting or a frame may reach that far.
            if worst > 0.1 {
                let name = m.elems[bits[what].elem].name.clone();
                p.fault(T_DOOR_CLEAR, sa.storey, format!("door from {}", sa.name), place, worst, "m",
                    format!("{} stands {} m into the floor kept clear at this door", name, n2(worst)));
            }
        }
    }
}

/// Every room from outside, through doors, stairs and lifts.
fn reach(m: &Model, ls: &Vec<Lump>, p: &mut Pad) {
    let n = m.spaces.len();
    if n == 0 || m.doors.is_empty() {
        return;
    }
    let mut next: Vec<Vec<usize>> = Vec::new();
    let mut seen: Vec<bool> = Vec::new();
    for _ in 0..n {
        next.push(Vec::new());
        seen.push(false);
    }
    let mut queue: Vec<usize> = Vec::new();
    for d in m.doors.iter() {
        if d.a < n && d.b < n {
            next[d.a].push(d.b);
            next[d.b].push(d.a);
        } else if d.a < n && d.b == OUTSIDE && !seen[d.a] {
            seen[d.a] = true;
            queue.push(d.a);
        }
    }
    // A stair or a lift joins the rooms it stands in, on every level it
    // reaches.
    for l in ls.iter() {
        if l.kind != Kind::Stair && l.kind != Kind::Elevator {
            continue;
        }
        let mut met: Vec<usize> = Vec::new();
        for i in 0..n {
            let s = &m.spaces[i];
            let (a, b) = box_of(&s.corners);
            if a.x > l.hi.x || b.x < l.lo.x || a.y > l.hi.y || b.y < l.lo.y {
                continue;
            }
            if s.level + s.height < l.lo.z - 0.5 || s.level > l.hi.z + 0.5 {
                continue;
            }
            met.push(i);
        }
        for x in 0..met.len() {
            for y in 0..met.len() {
                if x != y {
                    next[met[x]].push(met[y]);
                }
            }
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let at = queue[head];
        head += 1;
        for x in 0..next[at].len() {
            let to = next[at][x];
            if !seen[to] {
                seen[to] = true;
                queue.push(to);
            }
        }
    }
    for i in 0..n {
        let s = &m.spaces[i];
        if s.area < 1.0 {
            continue;
        }
        p.tried(T_REACH);
        if !seen[i] {
            let c = mid_of(&s.corners);
            p.fault(T_REACH, s.storey, s.name.clone(), p3(c.x, c.y, s.level), s.area, "m2",
                "no way leads here from open air".to_string());
        }
    }
}

/// Stairs: real floor at both ends, and headroom over the flight.
fn stairs(m: &Model, ls: &Vec<Lump>, deck: &Deck, p: &mut Pad) {
    if !deck.on {
        return;
    }
    let mut many = 0;
    for l in ls.iter() {
        if l.kind != Kind::Stair {
            continue;
        }
        many += 1;
        // A sweep does not need every stair of a whole city.
        if many > 60 {
            break;
        }
        if l.hi.z - l.lo.z < 0.2 {
            continue;
        }
        let name = m.elems[l.elem].name.clone();
        let storey = m.elems[l.elem].storey;
        let mid = p2((l.lo.x + l.hi.x) / 2.0, (l.lo.y + l.hi.y) / 2.0);
        let wide = max(l.hi.x - l.lo.x, 0.4);
        let deep = max(l.hi.y - l.lo.y, 0.4);
        p.tried(T_STAIR_ENDS);
        let mut lost = 0;
        let mut place = p3(mid.x, mid.y, l.lo.z);
        let mut word = String::new();
        // The floor is looked for over the footprint of the flight and a
        // little beyond it, and the surfaces of the flight itself are left
        // out, so that a tread is not taken for the floor it should reach.
        // A step of 0.4 m finds a landing 0.8 m across.
        let reach = 1.2;
        let step = max(max(wide, deep) / 10.0, 0.4);
        for end in 0..2 {
            let z = if end == 0 { l.lo.z } else { l.hi.z };
            let mut found = false;
            let mut x = l.lo.x - reach;
            while x <= l.hi.x + reach && !found {
                let mut y = l.lo.y - reach;
                while y <= l.hi.y + reach {
                    // Under the flight itself only another part counts, so
                    // that a tread is not taken for the floor it should
                    // reach. Beyond the flight any part counts, including the
                    // flight's own landing where it is drawn in one element.
                    let own = x >= l.lo.x && x <= l.hi.x && y >= l.lo.y && y <= l.hi.y;
                    let skip = if own { l.elem } else { ANY };
                    // Half a metre: a landing may lie a step below or above
                    // the last tread, and a slab is up to 0.3 m thick.
                    if deck.floor_near(x, y, z, 0.5, true, skip).is_some() {
                        found = true;
                        break;
                    }
                    y += step;
                }
                x += step;
            }
            if !found {
                // Or the flight ends in a landing of its own. A stepped
                // plinth, like the crepidoma of a temple, is drawn as one
                // part whose top step is the floor it leads to. Ours: a
                // level surface of 1.2 m2 at the end of a flight is a
                // landing and not a tread, since a tread is 0.3 m deep and
                // no flight this generator draws is four metres wide.
                let mut flat = 0.0;
                let mut x = l.lo.x;
                while x <= l.hi.x {
                    let mut y = l.lo.y;
                    while y <= l.hi.y {
                        if let Some(h) = deck.own(x, y, z, 0.1, l.elem) {
                            if h <= z + 0.1 && h >= z - 0.1 {
                                flat += step * step;
                            }
                        }
                        y += step;
                    }
                    x += step;
                }
                if flat >= 1.2 {
                    continue;
                }
                lost += 1;
                place = p3(mid.x, mid.y, z);
                if !word.is_empty() {
                    word.push_str(" and ");
                }
                word.push_str(if end == 0 { "the foot" } else { "the head" });
            }
        }
        if lost > 0 {
            p.fault(T_STAIR_ENDS, storey, name.clone(), place, lost as f64, "ends",
                format!("{} of this flight reaches no floor", word));
        }
        // Headroom: the lowest thing above the treads.
        p.tried(T_STAIR_HEAD);
        let mut least = 1.0e18;
        let mut worst = p3(mid.x, mid.y, l.lo.z);
        let mut over_what = String::new();
        let fine = max(max(wide, deep) / 8.0, 0.3);
        let band = (l.hi.z - l.lo.z) / 2.0 + 0.2;
        let seat = (l.lo.z + l.hi.z) / 2.0;
        let mut x = l.lo.x + fine / 2.0;
        while x < l.hi.x {
            let mut y = l.lo.y + fine / 2.0;
            while y < l.hi.y {
                // The tread is read on the flight itself, not on whatever
                // floor happens to pass over or under this point.
                if let Some(tread) = deck.own(x, y, seat, band, l.elem) {
                    // Half a metre: below that the surface over a tread is
                    // the landing or the slab that the flight runs into, not
                    // a ceiling over it, and no one walks under it. Whether
                    // that joint is sound is for stair.ends and part.stands.
                    if let Some((over, who)) = deck.above(x, y, tread, 0.5, 6.0, ANY) {
                        let clear = over - tread;
                        if clear < least {
                            least = clear;
                            worst = p3(x, y, tread);
                            over_what = m.elems[who].name.clone();
                        }
                    }
                }
                y += fine;
            }
            x += fine;
        }
        if least < 1.0e17 && least < 2.032 {
            p.fault(T_STAIR_HEAD, storey, name, worst, 2.032 - least, "m",
                format!("{} m of headroom under the {} over the treads, and 2.032 m is asked for", n2(least), over_what));
        }
    }
}

/// A room with no floor is a hole, and a hole needs a guard.
fn holes(m: &Model, ls: &Vec<Lump>, deck: &Deck, p: &mut Pad) {
    if !deck.on || m.spaces.is_empty() {
        return;
    }
    let mut guard: Vec<usize> = Vec::new();
    for i in 0..ls.len() {
        if ls[i].kind == Kind::Railing {
            guard.push(i);
        }
    }
    let ground = lowest_level(m);
    for i in 0..m.spaces.len() {
        let s = &m.spaces[i];
        if s.area < 1.5 || s.level <= ground + 0.3 {
            continue;
        }
        let (slo, shi) = box_of(&s.corners);
        // A shaft is not an unguarded hole. A flight or a lift standing in
        // the room is what the room is for, and the doors of a lift and the
        // sides of a flight hold a person back, which stair.ends and the
        // guards of the flight itself are the tests for.
        let mut shaft = false;
        for g in ls.iter() {
            if g.kind != Kind::Stair && g.kind != Kind::Elevator {
                continue;
            }
            if g.hi.x < slo.x || g.lo.x > shi.x || g.hi.y < slo.y || g.lo.y > shi.y {
                continue;
            }
            if g.hi.z < s.level - 0.2 || g.lo.z > s.level + s.height {
                continue;
            }
            shaft = true;
            break;
        }
        if shaft {
            continue;
        }
        let mut pts = spread(&s.corners, 1.0, 36);
        if !s.parts.is_empty() {
            // Only where the room really is.
            pts.retain(|q| space_dist(s, *q) <= 0.01);
        }
        if pts.is_empty() {
            continue;
        }
        let mut open = 0;
        for q in pts.iter() {
            // A third of a metre: a floor finish or a slab may sit that far
            // from the level recorded for the room.
            // Ground or water that near is no fall either, and a floor that
            // rises from this level, as a hill does, is not a hole in it.
            if deck.floor_near(q.x, q.y, s.level + 1.6, 1.95, true, ANY).is_none() {
                open += 1;
            }
        }
        p.tried(T_GUARD);
        if open * 2 <= pts.len() {
            continue;
        }
        // Nobody can fall into a void that nobody can walk up to. A floor at
        // the same level just outside the room is what makes the edge
        // reachable, and without one there is nothing to guard.
        let mut beside = false;
        for k in 0..16 {
            let a = k as f64 / 16.0 * TAU;
            let r = max(shi.x - slo.x, shi.y - slo.y) / 2.0 + 0.7;
            let c = mid_of(&s.corners);
            if deck.floor_near(c.x + r * cos(a), c.y + r * sin(a), s.level, 0.35, false, ANY).is_some() {
                beside = true;
                break;
            }
        }
        if !beside {
            continue;
        }
        // The floor is missing over most of the room, so it is a void, and a
        // guard has to stand along its edge.
        let (a, b) = box_of(&s.corners);
        let mut has = false;
        for x in 0..guard.len() {
            let g = &ls[guard[x]];
            if g.hi.x < a.x - 1.0 || g.lo.x > b.x + 1.0 || g.hi.y < a.y - 1.0 || g.lo.y > b.y + 1.0 {
                continue;
            }
            if g.hi.z < s.level - 0.2 || g.lo.z > s.level + 1.6 {
                continue;
            }
            has = true;
            break;
        }
        if !has {
            let c = mid_of(&s.corners);
            p.fault(T_GUARD, s.storey, s.name.clone(), p3(c.x, c.y, s.level), s.area, "m2",
                "the floor is open here and no guard stands at the edge".to_string());
        }
    }
}

fn lowest_level(m: &Model) -> f64 {
    let mut z = 1.0e18;
    for s in m.spaces.iter() {
        z = min(z, s.level);
    }
    if z > 1.0e17 {
        0.0
    } else {
        z
    }
}

/// Windows in outside walls, looking at open air.
fn windows(m: &Model, ls: &Vec<Lump>, lo: V2, hi: V2, p: &mut Pad) {
    if m.plan.is_empty() {
        return;
    }
    let mut face: Vec<usize> = Vec::new();
    for i in 0..ls.len() {
        let k = ls[i].kind;
        if k == Kind::Wall || k == Kind::CurtainWall || k == Kind::Partition {
            face.push(i);
        }
    }
    let mut net = Net::over(lo, hi, 96, face.len());
    for i in 0..face.len() {
        let l = &ls[face[i]];
        net.put(i, p2(l.lo.x, l.lo.y), p2(l.hi.x, l.hi.y));
    }
    let mut got: Vec<usize> = Vec::new();
    let mut many = 0;
    for li in 0..m.plan.len() {
        let l = &m.plan[li];
        if l.kind != 1 {
            continue;
        }
        many += 1;
        if many > 400 {
            break;
        }
        let long = dist2(l.a, l.b);
        if long < 1e-6 {
            continue;
        }
        let dir = p2((l.b.x - l.a.x) / long, (l.b.y - l.a.y) / long);
        let out = p2(-dir.y, dir.x);
        let mid = p2((l.a.x + l.b.x) / 2.0, (l.a.y + l.b.y) / 2.0);
        // Half a wall and a step further, which is inside the room if there
        // is a room on that side.
        let step = l.t / 2.0 + 0.45;
        let mut level = 0.0;
        let mut rooms = 0;
        let mut both = 0;
        for s in m.spaces.iter() {
            if s.storey == l.storey {
                rooms += 1;
            }
        }
        for side in 0..2 {
            let k = if side == 0 { 1.0 } else { -1.0 };
            let q = p2(mid.x + out.x * k * step, mid.y + out.y * k * step);
            for s in m.spaces.iter() {
                if s.storey != l.storey {
                    continue;
                }
                if in_quad(&s.corners, q) {
                    both += 1;
                    level = s.level;
                    break;
                }
            }
        }
        if rooms > 0 {
            p.tried(T_WINDOW_WALL);
            if both > 1 {
                p.fault(T_WINDOW_WALL, l.storey, "window".to_string(), p3(mid.x, mid.y, level), 1.0, "window",
                    "this window has a room on both sides".to_string());
            }
        }
        // What the window looks at: a wall within 1.5 m on the open side.
        if both == 1 && !face.is_empty() {
            p.tried(T_WINDOW_AIR);
            let look = 1.5;
            let mut blind = 0.0;
            for side in 0..2 {
                let k = if side == 0 { 1.0 } else { -1.0 };
                let q = p2(mid.x + out.x * k * step, mid.y + out.y * k * step);
                let mut inside = false;
                for s in m.spaces.iter() {
                    if s.storey == l.storey && in_quad(&s.corners, q) {
                        inside = true;
                        break;
                    }
                }
                if inside {
                    continue;
                }
                let far = p2(mid.x + out.x * k * (step + look), mid.y + out.y * k * (step + look));
                net.near(p2(min(q.x, far.x), min(q.y, far.y)), p2(max(q.x, far.x), max(q.y, far.y)), &mut got);
                for x in 0..got.len() {
                    let w = &ls[face[got[x]]];
                    if w.hi.z < level + 0.8 || w.lo.z > level + 2.4 {
                        continue;
                    }
                    // A part whose box holds the window itself is the wall
                    // the window sits in, or the envelope it belongs to. The
                    // box of a round or folded wall covers its own floor, so
                    // without this every window of a tower would be reported
                    // as looking at its own building.
                    if mid.x >= w.lo.x && mid.x <= w.hi.x && mid.y >= w.lo.y && mid.y <= w.hi.y {
                        continue;
                    }
                    for t in 1..6 {
                        let r = t as f64 / 5.0 * look;
                        let q2 = p2(mid.x + out.x * k * (step + r), mid.y + out.y * k * (step + r));
                        if q2.x >= w.lo.x && q2.x <= w.hi.x && q2.y >= w.lo.y && q2.y <= w.hi.y {
                            let gap = look - r;
                            if gap > blind {
                                blind = gap;
                            }
                            break;
                        }
                    }
                }
            }
            if blind > 0.0 {
                p.fault(T_WINDOW_AIR, l.storey, "window".to_string(), p3(mid.x, mid.y, level), blind, "m",
                    format!("a wall stands about {} m in front of this window", n2(look - blind)));
            }
        }
    }
}

/// A roof over the rooms of the top storey.
///
/// Measured on the boxes of the parts and not on their surfaces, because a
/// vault or a dome is often drawn inside the element of the wall it springs
/// from, and the surfaces of a wall are not in the floor index. A box covers
/// more than the part itself, so this errs towards saying a room is covered.
fn roofs(m: &Model, ls: &Vec<Lump>, lo: V2, hi: V2, p: &mut Pad) {
    if m.spaces.is_empty() {
        return;
    }
    let n = ls.len();
    let mut net = Net::over(lo, hi, 96, n);
    for i in 0..n {
        if !solid(ls[i].kind) || ls[i].kind == Kind::Furniture || ls[i].kind == Kind::Ornament {
            continue;
        }
        net.put(i, p2(ls[i].lo.x, ls[i].lo.y), p2(ls[i].hi.x, ls[i].hi.y));
    }
    let mut got: Vec<usize> = Vec::new();
    let top = top_storey(m);
    for s in m.spaces.iter() {
        if s.storey != top || s.area < 1.5 || !s.habitable {
            continue;
        }
        let pts = spread(&s.corners, 1.5, 16);
        if pts.is_empty() {
            continue;
        }
        p.tried(T_ROOF);
        let mut bare = 0;
        for q in pts.iter() {
            net.near(p2(q.x - 0.01, q.y - 0.01), p2(q.x + 0.01, q.y + 0.01), &mut got);
            let mut cover = false;
            for x in 0..got.len() {
                let w = &ls[got[x]];
                // Over the head of a person standing in the room, and no
                // higher than a tower: a part 60 m up is a different storey.
                if w.hi.z > s.level + 1.9 && w.lo.z < s.level + 60.0 && q.x >= w.lo.x && q.x <= w.hi.x && q.y >= w.lo.y && q.y <= w.hi.y {
                    cover = true;
                    break;
                }
            }
            if !cover {
                bare += 1;
            }
        }
        if bare * 2 > pts.len() {
            let c = mid_of(&s.corners);
            p.fault(T_ROOF, s.storey, s.name.clone(), p3(c.x, c.y, s.level), s.area, "m2",
                format!("{} of {} places in this room have open sky above", bare, pts.len()));
        }
    }
}

/// Nothing floats: every part reaches the ground through a chain of parts.
fn stands(m: &Model, ls: &Vec<Lump>, land: &Land, base: f64, lo: V2, hi: V2, p: &mut Pad) {
    let n = ls.len();
    let mut net = Net::over(lo, hi, 96, n);
    for i in 0..n {
        if !solid(ls[i].kind) {
            continue;
        }
        net.put(i, p2(ls[i].lo.x, ls[i].lo.y), p2(ls[i].hi.x, ls[i].hi.y));
    }
    // A part stands on the ground when its foot is no higher than this above
    // it. Floors are laid a few centimetres clear of the ground, and the
    // ground itself is read on a coarse grid.
    let sit = 0.2;
    let mut seen: Vec<bool> = Vec::new();
    for i in 0..n {
        let l = &ls[i];
        let mut on = false;
        if solid(l.kind) {
            let c = [p2(l.lo.x, l.lo.y), p2(l.hi.x, l.lo.y), p2(l.lo.x, l.hi.y), p2(l.hi.x, l.hi.y), p2((l.lo.x + l.hi.x) / 2.0, (l.lo.y + l.hi.y) / 2.0)];
            for q in c.iter() {
                if l.lo.z <= land.top(q.x, q.y) + sit {
                    on = true;
                }
            }
            // With no terrain at all, the lowest level of the model is the
            // ground: a bridge or a habitat stands on its own lowest part.
            if l.lo.z <= base + sit {
                on = true;
            }
        }
        seen.push(on);
    }
    let mut queue: Vec<usize> = Vec::new();
    for i in 0..n {
        if seen[i] {
            queue.push(i);
        }
    }
    let mut got: Vec<usize> = Vec::new();
    let mut head = 0;
    while head < queue.len() {
        let at = queue[head];
        head += 1;
        let l = &ls[at];
        net.near(p2(l.lo.x - sit, l.lo.y - sit), p2(l.hi.x + sit, l.hi.y + sit), &mut got);
        for x in 0..got.len() {
            let j = got[x];
            if seen[j] {
                continue;
            }
            let o = &ls[j];
            if o.lo.z > l.hi.z + sit || o.hi.z < l.lo.z - sit {
                continue;
            }
            if o.lo.x > l.hi.x + sit || o.hi.x < l.lo.x - sit || o.lo.y > l.hi.y + sit || o.hi.y < l.lo.y - sit {
                continue;
            }
            seen[j] = true;
            queue.push(j);
        }
    }
    for i in 0..n {
        let l = &ls[i];
        if !carries(l.kind) {
            continue;
        }
        p.tried(T_STANDS);
        if seen[i] {
            continue;
        }
        let mid = p2((l.lo.x + l.hi.x) / 2.0, (l.lo.y + l.hi.y) / 2.0);
        let mut under = land.top(mid.x, mid.y);
        net.near(p2(l.lo.x, l.lo.y), p2(l.hi.x, l.hi.y), &mut got);
        for x in 0..got.len() {
            let o = &ls[got[x]];
            if got[x] != i && o.hi.z < l.lo.z && o.hi.z > under {
                under = o.hi.z;
            }
        }
        let drop = l.lo.z - under;
        p.fault(T_STANDS, m.elems[l.elem].storey, m.elems[l.elem].name.clone(), p3(mid.x, mid.y, l.lo.z), drop, "m",
            format!("this part floats {} m above anything under it", n2(drop)));
    }
    // Slabs: something under the edges and the middle. Reported only.
    for i in 0..n {
        let l = &ls[i];
        if l.kind != Kind::Slab || l.hi.x - l.lo.x < 1.0 || l.hi.y - l.lo.y < 1.0 {
            continue;
        }
        p.tried(T_BEARS);
        let five = [
            p2((l.lo.x + l.hi.x) / 2.0, l.lo.y + 0.2),
            p2((l.lo.x + l.hi.x) / 2.0, l.hi.y - 0.2),
            p2(l.lo.x + 0.2, (l.lo.y + l.hi.y) / 2.0),
            p2(l.hi.x - 0.2, (l.lo.y + l.hi.y) / 2.0),
            p2((l.lo.x + l.hi.x) / 2.0, (l.lo.y + l.hi.y) / 2.0),
        ];
        let mut bare = 0;
        let mut place = p3(five[4].x, five[4].y, l.lo.z);
        for q in five.iter() {
            let mut held = l.lo.z <= land.top(q.x, q.y) + sit || l.lo.z <= base + sit;
            net.near(p2(q.x - 0.3, q.y - 0.3), p2(q.x + 0.3, q.y + 0.3), &mut got);
            for x in 0..got.len() {
                let j = got[x];
                if j == i || !carries(ls[j].kind) {
                    continue;
                }
                let o = &ls[j];
                if q.x < o.lo.x - 0.3 || q.x > o.hi.x + 0.3 || q.y < o.lo.y - 0.3 || q.y > o.hi.y + 0.3 {
                    continue;
                }
                // Its top reaches the underside of the slab and it begins
                // below the slab, so it is a support and not something that
                // rests on top.
                if o.hi.z >= l.lo.z - 0.35 && o.lo.z < l.lo.z + 0.05 {
                    held = true;
                    break;
                }
            }
            if !held {
                bare += 1;
                place = p3(q.x, q.y, l.lo.z);
            }
        }
        if bare > 2 {
            p.fault(T_BEARS, m.elems[l.elem].storey, m.elems[l.elem].name.clone(), place, bare as f64, "places",
                format!("{} of five places under this slab have nothing beneath them", bare));
        }
    }
}

/// Furniture: on a floor, inside its room, clear of walls and of itself.
fn furniture(m: &Model, ls: &Vec<Lump>, bits: &Vec<Bit>, runs: &Vec<(usize, usize, usize)>, net: &mut Net, deck: &Deck, lo: V2, hi: V2, p: &mut Pad) {
    if bits.is_empty() {
        return;
    }
    let mut lines: Vec<usize> = Vec::new();
    for i in 0..m.plan.len() {
        if m.plan[i].kind == 0 && m.plan[i].t > 1e-6 {
            lines.push(i);
        }
    }
    let mut wallnet = Net::over(lo, hi, 96, lines.len());
    for i in 0..lines.len() {
        let l = &m.plan[lines[i]];
        wallnet.put(i, p2(min(l.a.x, l.b.x), min(l.a.y, l.b.y)), p2(max(l.a.x, l.b.x), max(l.a.y, l.b.y)));
    }
    // The outline of the building, from all its wall lines. Anything well
    // outside it stands in the open air, not in a room.
    let mut pts: Vec<V2> = Vec::new();
    for i in 0..m.plan.len() {
        if m.plan[i].kind != 3 {
            pts.push(m.plan[i].a);
            pts.push(m.plan[i].b);
        }
        if pts.len() > 20_000 {
            break;
        }
    }
    let shell = if pts.len() >= 6 { hull(&pts) } else { Vec::new() };
    let mut got: Vec<usize> = Vec::new();
    let mut hit: Vec<usize> = Vec::new();
    for r in 0..runs.len() {
        let (li, start, end) = runs[r];
        let l = &ls[li];
        if l.kind != Kind::Furniture {
            continue;
        }
        let name = m.elems[l.elem].name.clone();
        let storey = m.elems[l.elem].storey;
        // A part is measured piece by piece. All the chairs of a room are
        // often one element, and the box round all of them says nothing
        // about where any one chair stands.
        if deck.on && !hangs(&name) {
            p.tried(T_FURNISH_FLOOR);
            let mut stood = 0;
            let mut worst = 0.0;
            let mut place = p3(l.lo.x, l.lo.y, l.lo.z);
            for b in start..end {
                let it = &bits[b];
                let mid = p2((it.lo.x + it.hi.x) / 2.0, (it.lo.y + it.hi.y) / 2.0);
                // A quarter of a metre: a rug, a plinth or a thick carpet.
                if deck.floor_near(mid.x, mid.y, it.lo.z, 0.25, true, ANY).is_some() {
                    stood += 1;
                    continue;
                }
                // Or on another piece of furniture: a plate stands on a
                // table, a worktop on its cupboards, a pot on a shelf.
                net.near(p2(it.lo.x, it.lo.y), p2(it.hi.x, it.hi.y), &mut got);
                let mut held = false;
                for x in 0..got.len() {
                    let o = &bits[got[x]];
                    if o.lump == li {
                        continue;
                    }
                    if o.hi.z <= it.lo.z + 0.05 && o.hi.z >= it.lo.z - 0.25 {
                        held = true;
                        break;
                    }
                }
                if held {
                    stood += 1;
                    continue;
                }
                // Six metres down, so that the finding can say how far the
                // nearest floor is and not only that there is none near.
                let drop = match deck.floor_near(mid.x, mid.y, it.lo.z - 6.0, 6.0, true, ANY) {
                    Some((z, _)) => it.lo.z - z,
                    None => 0.0,
                };
                if drop >= worst {
                    worst = drop;
                    place = p3(mid.x, mid.y, it.lo.z);
                }
            }
            // Reported only when no piece of the part stands on a floor. One
            // piece of many may be a shelf or a sconce drawn in the same
            // element, and the test would then be guessing.
            if stood == 0 {
                let how = if worst > 0.0 {
                    format!("no piece of this stands on a floor, and the nearest floor below is {} m down", n2(worst))
                } else {
                    "no piece of this stands on a floor, and there is none within 6 m below either".to_string()
                };
                p.fault(T_FURNISH_FLOOR, storey, name.clone(), place, worst, "m", how);
            }
        }
        if !m.spaces.is_empty() {
            p.tried(T_FURNISH_ROOM);
            let mut best = 1.0e18;
            let mut place = p3(l.lo.x, l.lo.y, l.lo.z);
            for b in start..end {
                let it = &bits[b];
                let mid = p2((it.lo.x + it.hi.x) / 2.0, (it.lo.y + it.hi.y) / 2.0);
                // A bench, a lamp or a tree in the garden stands outside the
                // building on purpose, and no room holds it. A metre of slack
                // keeps a seat in a window reveal inside.
                if !shell.is_empty() && out_dist(&shell, mid) > 1.0 {
                    continue;
                }
                let mut near = 1.0e18;
                for s in m.spaces.iter() {
                    if it.lo.z < s.level - 0.6 || it.lo.z > s.level + s.height + 0.2 {
                        continue;
                    }
                    near = min(near, space_dist(s, mid));
                    if near <= 0.0 {
                        break;
                    }
                }
                if near < best {
                    best = near;
                    place = p3(mid.x, mid.y, it.lo.z);
                }
            }
            // A third of a metre: a bed head or a worktop may be set into a
            // reveal and reach past the corners recorded for the room. The
            // nearest piece counts, for the same reason as above.
            if best > 0.35 && best < 1.0e17 {
                p.fault(T_FURNISH_ROOM, storey, name.clone(), place, best, "m",
                    format!("this stands {} m outside the nearest room", n2(best)));
            }
        }
        p.tried(T_FURNISH_CLASH);
        let mut worst = 0.0;
        let mut what = String::new();
        let mut place = p3(l.lo.x, l.lo.y, l.lo.z);
        for b in start..end {
            let it = &bits[b];
            net.near(p2(it.lo.x, it.lo.y), p2(it.hi.x, it.hi.y), &mut got);
            for x in 0..got.len() {
                let o = &bits[got[x]];
                // Pieces of one part are drawn to touch, so only other parts
                // count, and each pair is looked at once.
                if o.lump <= li || ls[o.lump].kind != Kind::Furniture {
                    continue;
                }
                let dx = min(it.hi.x, o.hi.x) - max(it.lo.x, o.lo.x);
                let dy = min(it.hi.y, o.hi.y) - max(it.lo.y, o.lo.y);
                let dz = min(it.hi.z, o.hi.z) - max(it.lo.z, o.lo.z);
                // A tenth of a metre in all three ways: less is a touch and
                // not a clash, and a box is wider than the thing inside it.
                let mut bite = min(min(dx, dy), dz);
                for g in 0..22 {
                    bite = min(bite, min(it.way[g].1, o.way[g].1) - max(it.way[g].0, o.way[g].0));
                }
                if bite > 0.1 && bite > worst {
                    worst = bite;
                    what = m.elems[o.elem].name.clone();
                    place = p3((max(it.lo.x, o.lo.x) + min(it.hi.x, o.hi.x)) / 2.0, (max(it.lo.y, o.lo.y) + min(it.hi.y, o.hi.y)) / 2.0, (max(it.lo.z, o.lo.z) + min(it.hi.z, o.hi.z)) / 2.0);
                }
            }
            wallnet.near(p2(it.lo.x, it.lo.y), p2(it.hi.x, it.hi.y), &mut hit);
            for x in 0..hit.len() {
                let line = &m.plan[lines[hit[x]]];
                if line.storey != storey {
                    continue;
                }
                // Storeys of different buildings share a number. A wall whose
                // floor is above the piece, or a tall building below it, is
                // not the wall beside it.
                if line.z > it.hi.z || line.z < it.lo.z - 25.0 {
                    continue;
                }
                let half = line.t / 2.0;
                let mut away = seg_box(p2(it.lo.x, it.lo.y), p2(it.hi.x, it.hi.y), line.a, line.b);
                if away >= half {
                    continue;
                }
                // The box lies along the axes of the model. Beside a wall that
                // does not, it is wider than the piece, so the piece is
                // measured again in a box that lies along the wall.
                let (dx, dy) = (line.b.x - line.a.x, line.b.y - line.a.y);
                let len = root(dx * dx + dy * dy);
                if half - away > 0.1 && len > 1e-6 && min(max(dx, -dx), max(dy, -dy)) > 0.01 * len {
                    away = max(away, beside(m, it, line.a, p2(dx / len, dy / len), len));
                }
                if away >= half {
                    continue;
                }
                let bite = half - away;
                if bite > 0.1 && bite > worst {
                    worst = bite;
                    what = "a wall".to_string();
                    place = p3((it.lo.x + it.hi.x) / 2.0, (it.lo.y + it.hi.y) / 2.0, it.lo.z);
                }
            }
        }
        if worst > 0.1 {
            let into = if what.is_empty() { "something".to_string() } else { what };
            p.fault(T_FURNISH_CLASH, storey, name, place, worst, "m",
                format!("this cuts {} m into {}", n2(worst), into));
        }
    }
}

/// Large faces of different parts in one plane, which flicker when drawn.
fn flicker(m: &Model, ls: &Vec<Lump>, p: &mut Pad) {
    let mut faces: Vec<Face> = Vec::new();
    for l in ls.iter() {
        if !solid(l.kind) || l.kind == Kind::Ornament {
            continue;
        }
        if faces.len() > 12_000 {
            break;
        }
        let e = &m.elems[l.elem];
        for r in e.ranges.iter() {
            let q = &m.bufs[r.mat].pos;
            let nq = &m.bufs[r.mat].nrm;
            let t = r.count / 3;
            for k in 0..t {
                let v = r.start + k * 3;
                // Level and facing up: those are the faces a person sees
                // flicker, and the cheapest to compare.
                if (nq[v * 4 + 2] as f64) < 120.0 {
                    continue;
                }
                let (mut ax, mut ay, mut bx, mut by, mut z) = (1.0e18, 1.0e18, -1.0e18, -1.0e18, 0.0);
                for i in 0..3 {
                    let w = (v + i) * 3;
                    ax = min(ax, q[w] as f64);
                    bx = max(bx, q[w] as f64);
                    ay = min(ay, q[w + 1] as f64);
                    by = max(by, q[w + 1] as f64);
                    z += q[w + 2] as f64 / 3.0;
                }
                // Only faces of a square metre and more.
                if (bx - ax) * (by - ay) < 1.0 {
                    continue;
                }
                faces.push(Face { z: (z * 1000.0) as i64, lo: p2(ax, ay), hi: p2(bx, by), elem: l.elem, tri: [0, 1, 2].map(|i| p2(q[(v + i) * 3] as f64, q[(v + i) * 3 + 1] as f64)) });
                if faces.len() > 12_000 {
                    break;
                }
            }
            if faces.len() > 12_000 {
                break;
            }
        }
    }
    if faces.len() < 2 {
        return;
    }
    for _ in 0..faces.len() {
        p.tried(T_FLICKER);
    }
    faces.sort_by(|a, b| a.z.cmp(&b.z));
    let n = faces.len();
    for i in 0..n {
        for j in i + 1..n {
            // Within a millimetre in height. A sorted list ends the search as
            // soon as the next face is higher.
            if faces[j].z - faces[i].z > 1 {
                break;
            }
            if faces[i].elem == faces[j].elem {
                continue;
            }
            let dx = min(faces[i].hi.x, faces[j].hi.x) - max(faces[i].lo.x, faces[j].lo.x);
            let dy = min(faces[i].hi.y, faces[j].hi.y) - max(faces[i].lo.y, faces[j].lo.y);
            // Half a metre each way and a square metre in all. Two walls that
            // meet at a corner share the corner itself, which is as wide as
            // the walls are thick, and that overlap is how the generator
            // builds a corner, not a fault. Above a square metre the two
            // faces are a floor over a floor, or a roof over a roof, and a
            // person sees them fight.
            // The boxes round two slanting faces may cross where the faces do
            // not, so what counts is what the triangles themselves share. Half
            // a square metre of a triangle is a whole one of the pair.
            let over = if dx > 0.5 && dy > 0.5 && dx * dy > 1.0 { covered(&faces[i].tri, &faces[j].tri) } else { 0.0 };
            if over > 0.5 {
                let cx = (max(faces[i].lo.x, faces[j].lo.x) + min(faces[i].hi.x, faces[j].hi.x)) / 2.0;
                let cy = (max(faces[i].lo.y, faces[j].lo.y) + min(faces[i].hi.y, faces[j].hi.y)) / 2.0;
                let z = faces[i].z as f64 / 1000.0;
                p.fault(T_FLICKER, m.elems[faces[i].elem].storey,
                    format!("{} and {}", m.elems[faces[i].elem].name, m.elems[faces[j].elem].name),
                    p3(cx, cy, z), over, "m2",
                    format!("two faces lie at one height, {} m2 of them over each other", n2(over)));
                if p.scores[T_FLICKER].failed > 400 {
                    return;
                }
            }
        }
    }
}

/// What the generator said about itself, measured again.
fn agree(m: &Model, ls: &Vec<Lump>, p: &mut Pad) {
    // Storey heights against the steps between storey levels.
    if m.storeys.len() > 1 {
        for f in 0..m.storeys.len() - 1 {
            let step = m.storeys[f + 1].level - m.storeys[f].level;
            let said = m.storeys[f].height;
            p.tried(T_SAY_HEIGHT);
            let off = if step > said { step - said } else { said - step };
            // Five centimetres: the level and the height of a storey are set
            // from the same number, so a larger gap is a real disagreement.
            if off > 0.05 {
                p.fault(T_SAY_HEIGHT, f as i32, format!("storey {}", f), p3(0.0, 0.0, m.storeys[f].level), off, "m",
                    format!("{} m recorded, {} m up to the storey above", n2(said), n2(step)));
            }
        }
    }
    // Risers against the treads.
    let mut said_riser = 0.0;
    for c in m.checks.iter() {
        if c.rule == "stair.riser" || c.rule == "home.riser" {
            said_riser = max(said_riser, c.worst);
        }
    }
    if said_riser > 0.0 {
        let mut most = 0.0;
        let mut place = p3(0.0, 0.0, 0.0);
        let mut name = String::new();
        let mut many = 0;
        for l in ls.iter() {
            if l.kind != Kind::Stair {
                continue;
            }
            many += 1;
            if many > 40 {
                break;
            }
            let mut tops: Vec<f64> = Vec::new();
            let e = &m.elems[l.elem];
            for r in e.ranges.iter() {
                let q = &m.bufs[r.mat].pos;
                let nq = &m.bufs[r.mat].nrm;
                let t = r.count / 3;
                for k in 0..t {
                    let v = r.start + k * 3;
                    // Level faces only: a tread is level, a string is not.
                    if (nq[v * 4 + 2] as f64) < 120.0 {
                        continue;
                    }
                    let z = q[v * 3 + 2] as f64;
                    let mut got = false;
                    for w in tops.iter() {
                        if *w > z - 0.004 && *w < z + 0.004 {
                            got = true;
                            break;
                        }
                    }
                    if !got && tops.len() < 400 {
                        tops.push(z);
                    }
                }
            }
            // Sorted by hand, because the dialect sorts no floats.
            for a in 1..tops.len() {
                let mut b = a;
                while b > 0 && tops[b - 1] > tops[b] {
                    tops.swap(b - 1, b);
                    b -= 1;
                }
            }
            for a in 1..tops.len() {
                let step = tops[a] - tops[a - 1];
                // Between a low step and a high one. Anything else is a
                // landing, a nosing or another flight.
                if step > 0.08 && step < 0.35 && step > most {
                    most = step;
                    place = p3((l.lo.x + l.hi.x) / 2.0, (l.lo.y + l.hi.y) / 2.0, tops[a]);
                    name = e.name.clone();
                }
            }
        }
        if most > 0.0 {
            p.tried(T_SAY_STAIR);
            let off = if most > said_riser { most - said_riser } else { said_riser - most };
            // Eight millimetres: the treads are written as 32-bit numbers,
            // and a nosing is a few millimetres thick.
            if off > 0.008 {
                p.fault(T_SAY_STAIR, 0, name, place, off, "m",
                    format!("{} m of riser recorded, {} m measured on the treads", n2(said_riser), n2(most)));
            }
        }
    }
    // Corridor widths.
    let mut said = 0.0;
    for c in m.checks.iter() {
        if c.rule == "corridor.width" || c.rule == "corridor.school" || c.rule == "corridor.hospital" {
            if said == 0.0 || c.worst < said {
                said = c.worst;
            }
        }
    }
    if said > 0.0 && !m.spaces.is_empty() {
        let mut least = 1.0e18;
        let mut place = p3(0.0, 0.0, 0.0);
        let mut name = String::new();
        let mut storey = 0;
        for s in m.spaces.iter() {
            let is = s.name.contains("corridor") || s.name.contains("passage") || s.name.contains("hallway") || s.name.contains("landing");
            if !is {
                continue;
            }
            let side = min(dist2(s.corners[0], s.corners[1]), dist2(s.corners[1], s.corners[2]));
            if side < least {
                least = side;
                let c = mid_of(&s.corners);
                place = p3(c.x, c.y, s.level);
                name = s.name.clone();
                storey = s.storey;
            }
        }
        if least < 1.0e17 {
            p.tried(T_SAY_CORRIDOR);
            let off = if least > said { least - said } else { said - least };
            // A quarter of a metre: the width recorded is the clear way and
            // the width measured is between the corners of the room.
            if off > 0.25 {
                p.fault(T_SAY_CORRIDOR, storey, name, place, off, "m",
                    format!("{} m of corridor recorded, {} m measured between the corners", n2(said), n2(least)));
            }
        }
    }
}

// What the report looks like.

impl Report {
    pub fn state(&self, id: &str) -> u8 {
        for s in self.scores.iter() {
            if s.id == id {
                return s.state;
            }
        }
        NEVER
    }
    /// How many findings belong to a test that names a fault.
    pub fn faults(&self) -> usize {
        let mut n = 0;
        for i in 0..TESTS.len() {
            if self.scores[i].state == FAILED && TESTS[i].severity == FAULT {
                n += self.scores[i].failed;
            }
        }
        n
    }
    pub fn failed(&self) -> usize {
        let mut n = 0;
        for s in self.scores.iter() {
            if s.state == FAILED {
                n += 1;
            }
        }
        n
    }
    pub fn text(&self) -> String {
        let mut o = String::new();
        let (mut pass, mut fail, mut skip, mut never) = (0, 0, 0, 0);
        for s in self.scores.iter() {
            if s.state == PASSED {
                pass += 1;
            } else if s.state == FAILED {
                fail += 1;
            } else if s.state == SKIP {
                skip += 1;
            } else {
                never += 1;
            }
        }
        o.push_str(&format!("{} tests: {} passed, {} failed, {} not applicable, {} never checked\n", TESTS.len(), pass, fail, skip, never));
        for n in self.notes.iter() {
            o.push_str(&format!("note: {}\n", n));
        }
        for i in 0..TESTS.len() {
            let s = &self.scores[i];
            o.push_str(&format!("{:16} {:16} {:6} of {:6} looked at   {}\n", s.id, state_word(s.state), s.failed, s.tested, TESTS[i].text));
        }
        for f in self.findings.iter() {
            o.push_str(&format!("{} {} storey {} {} at {} {} {}: {} ({} {})\n",
                severity_word(f.severity), f.id, f.storey, f.place,
                n2(f.at.x), n2(f.at.y), n2(f.at.z), f.text, n2(f.size), f.unit));
        }
        if self.left_out > 0 {
            o.push_str(&format!("{} further findings were counted but not listed\n", self.left_out));
        }
        o
    }
    pub fn json(&self) -> String {
        let mut o = String::from("{\"tests\":[");
        for i in 0..TESTS.len() {
            let s = &self.scores[i];
            if i > 0 {
                o.push(',');
            }
            o.push_str(&format!("{{\"id\":\"{}\",\"state\":\"{}\",\"tested\":{},\"failed\":{},\"worst\":{},\"severity\":{},\"needs\":\"{}\",\"text\":\"{}\"}}",
                s.id, state_word(s.state), s.tested, s.failed, n2(s.worst), TESTS[i].severity, TESTS[i].needs, TESTS[i].text));
        }
        o.push_str("],\"findings\":[");
        for i in 0..self.findings.len() {
            let f = &self.findings[i];
            if i > 0 {
                o.push(',');
            }
            o.push_str(&format!("{{\"id\":\"{}\",\"severity\":{},\"storey\":{},\"place\":\"{}\",\"at\":[{},{},{}],\"size\":{},\"unit\":\"{}\",\"text\":\"{}\"}}",
                f.id, f.severity, f.storey, f.place, n2(f.at.x), n2(f.at.y), n2(f.at.z), n2(f.size), f.unit, f.text));
        }
        o.push_str("],\"notes\":[");
        for i in 0..self.notes.len() {
            if i > 0 {
                o.push(',');
            }
            o.push_str(&format!("\"{}\"", self.notes[i]));
        }
        o.push_str(&format!("],\"left_out\":{}}}", self.left_out));
        o
    }
}
