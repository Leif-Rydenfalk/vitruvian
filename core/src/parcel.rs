//! A new building on a real lot. The request carries the outline of the lot,
//! the width of the street at each side and the zoning district. The rules of
//! the New York City Zoning Resolution give the space that may be built; the
//! planner fills it with flats, and the finished walls are measured again.
//!
//! `parts=R6B~x_y_w_x_y_w_…/4~x_y_w_…`: the lot first, then its neighbours
//! with their storeys. Lengths are in metres, corners run counter-clockwise,
//! and `w` is the width of the street along the side that starts there, or 0.

use crate::furnish::{furnish, Look, Room};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::moves;
use crate::planned::{self, deck, facade, put_roof, unit_plan, way, Cover, Program, Style};
use crate::tower;

const FT: f64 = 0.3048;
const RISE: f64 = 3.05;
const SLAB: f64 = 0.28;
/// Width of a stair with its walls.
const SW: f64 = 2.66;
const PASS: f64 = 1.5;

/// What a district allows on a narrow and on a wide street, in feet.
struct District {
    id: &'static str,
    far: [f64; 2],
    /// Highest front wall, and highest roof.
    base: [f64; 2],
    top: [f64; 2],
    /// Front yard, and least side yards: both, or one of them.
    front: f64,
    side: [f64; 2],
    cover: f64,
    /// Most dwellings where only small houses are allowed, or 0.
    homes: usize,
    /// Towers without a height limit.
    tower: bool,
}

const fn high(id: &'static str, far: [f64; 2], base: [f64; 2], top: [f64; 2], tower: bool) -> District {
    District { id, far, base, top, front: 0.0, side: [0.0, 0.0], cover: 0.8, homes: 0, tower }
}

const fn low(id: &'static str, far: f64, base: f64, top: f64, front: f64, side: [f64; 2], cover: f64, homes: usize) -> District {
    District { id, far: [far, far], base: [base, base], top: [top, top], front, side, cover, homes, tower: false }
}

/// Longer names come before the shorter ones that they start with.
const DISTRICTS: &[District] = &[
    low("R1", 0.75, 25.0, 25.0, 20.0, [8.0, 8.0], 0.4, 1),
    low("R2X", 1.0, 25.0, 25.0, 15.0, [5.0, 5.0], 1.0, 1),
    low("R2", 0.75, 25.0, 25.0, 15.0, [5.0, 5.0], 0.4, 1),
    low("R3-1", 0.75, 25.0, 25.0, 15.0, [5.0, 0.0], 0.5, 2),
    low("R3-2", 0.75, 25.0, 25.0, 15.0, [0.0, 0.0], 0.5, 2),
    low("R3A", 0.75, 25.0, 25.0, 10.0, [5.0, 0.0], 1.0, 2),
    low("R3X", 0.75, 25.0, 25.0, 10.0, [5.0, 5.0], 1.0, 2),
    low("R4-1", 1.0, 25.0, 25.0, 10.0, [5.0, 0.0], 0.6, 2),
    low("R4A", 1.0, 25.0, 25.0, 10.0, [5.0, 5.0], 0.6, 2),
    low("R4B", 1.0, 25.0, 25.0, 5.0, [0.0, 0.0], 0.6, 2),
    low("R4", 1.0, 25.0, 25.0, 10.0, [0.0, 0.0], 0.6, 2),
    low("R5A", 1.5, 25.0, 25.0, 10.0, [5.0, 5.0], 0.6, 2),
    low("R5B", 1.5, 35.0, 35.0, 5.0, [0.0, 0.0], 0.8, 0),
    low("R5D", 2.0, 45.0, 45.0, 5.0, [0.0, 0.0], 0.8, 0),
    low("R5", 1.5, 35.0, 45.0, 10.0, [0.0, 0.0], 0.8, 0),
    high("R6A", [3.0, 3.0], [65.0, 65.0], [75.0, 75.0], false),
    high("R6B", [2.0, 2.0], [45.0, 45.0], [55.0, 55.0], false),
    high("R6D", [2.5, 2.5], [45.0, 45.0], [65.0, 65.0], false),
    high("R6-1", [3.0, 3.0], [65.0, 65.0], [75.0, 75.0], false),
    high("R6-2", [2.5, 2.5], [45.0, 45.0], [65.0, 65.0], false),
    high("R6", [2.2, 3.0], [45.0, 65.0], [55.0, 75.0], false),
    high("R7A", [4.0, 4.0], [75.0, 75.0], [85.0, 85.0], false),
    high("R7B", [3.0, 3.0], [65.0, 65.0], [75.0, 75.0], false),
    high("R7D", [4.66, 4.66], [85.0, 85.0], [105.0, 105.0], false),
    high("R7X", [5.0, 5.0], [95.0, 95.0], [125.0, 125.0], false),
    high("R7-3", [5.0, 5.0], [95.0, 95.0], [125.0, 125.0], false),
    high("R7", [3.44, 4.0], [65.0, 75.0], [75.0, 85.0], false),
    high("R8A", [6.02, 6.02], [95.0, 95.0], [125.0, 125.0], false),
    high("R8B", [4.0, 4.0], [65.0, 65.0], [75.0, 75.0], false),
    high("R8X", [6.02, 6.02], [95.0, 95.0], [155.0, 155.0], false),
    high("R8", [6.02, 7.2], [85.0, 95.0], [115.0, 135.0], false),
    high("R9A", [7.52, 7.52], [95.0, 105.0], [135.0, 145.0], false),
    high("R9D", [9.0, 9.0], [125.0, 125.0], [175.0, 175.0], true),
    high("R9X", [9.0, 9.0], [125.0, 125.0], [165.0, 175.0], false),
    high("R9-1", [9.0, 9.0], [125.0, 125.0], [175.0, 175.0], true),
    high("R9", [7.52, 7.52], [95.0, 105.0], [135.0, 145.0], true),
    high("R10A", [10.0, 10.0], [125.0, 155.0], [185.0, 215.0], false),
    high("R10", [10.0, 10.0], [125.0, 155.0], [185.0, 215.0], true),
    high("R11A", [12.0, 12.0], [125.0, 155.0], [185.0, 255.0], false),
    high("R11", [12.0, 12.0], [125.0, 155.0], [185.0, 255.0], true),
    high("R12", [15.0, 15.0], [125.0, 155.0], [185.0, 325.0], true),
];

/// Commercial districts take the rules of a residential one for dwellings.
const EQUALS: &[(&str, &str)] = &[
    ("C1-6A", "R7A"), ("C1-6", "R7-2"), ("C1-7A", "R8A"), ("C1-7", "R8"), ("C1-8A", "R9A"), ("C1-8X", "R9X"), ("C1-8", "R9"), ("C1-9A", "R10A"), ("C1-9", "R10"),
    ("C2-6A", "R7A"), ("C2-6", "R7-2"), ("C2-7A", "R9A"), ("C2-7X", "R9X"), ("C2-7", "R9"), ("C2-8A", "R10A"), ("C2-8", "R10"), ("C3", "R3-2"),
    ("C4-11A", "R11A"), ("C4-11", "R11"), ("C4-12", "R12"), ("C4-1", "R5"), ("C4-2A", "R6A"), ("C4-2F", "R8"), ("C4-2", "R6"), ("C4-3A", "R6A"), ("C4-3", "R6"),
    ("C4-4A", "R7A"), ("C4-4L", "R7A"), ("C4-4D", "R8A"), ("C4-4", "R7-2"), ("C4-5A", "R7A"), ("C4-5D", "R7D"), ("C4-5X", "R7X"), ("C4-5", "R7-2"),
    ("C4-6A", "R10A"), ("C4-6", "R10"), ("C4-7A", "R10A"), ("C4-7", "R10"), ("C4-8", "R8"), ("C4-9", "R9"), ("C5-1A", "R10A"), ("C5-2A", "R10A"), ("C5", "R10"),
    ("C6-11", "R11"), ("C6-12", "R12"), ("C6-1A", "R6"), ("C6-1", "R7-2"), ("C6-2A", "R8A"), ("C6-2", "R8"), ("C6-3A", "R9A"), ("C6-3D", "R9D"), ("C6-3X", "R9X"), ("C6-3", "R9"),
    ("C6-4A", "R10A"), ("C6-4X", "R10"), ("C6-4", "R10"), ("C6-5", "R10"), ("C6-6", "R10"), ("C6-7", "R10"), ("C6-8", "R10"), ("C6-9", "R10"),
];

fn district(name: &str) -> Option<&'static District> {
    // A mixed district names its dwellings after the slash.
    let name = name.rsplit('|').next().unwrap_or(name);
    let mut name = name;
    for (a, b) in EQUALS.iter() {
        if name.starts_with(a) {
            name = b;
            break;
        }
    }
    for d in DISTRICTS.iter() {
        if name.starts_with(d.id) {
            // R1-2A is an R1; R10 is not.
            let next = name.as_bytes().get(d.id.len()).copied().unwrap_or(b'-');
            if next.is_ascii_digit() {
                continue;
            }
            return Some(d);
        }
    }
    None
}

struct Lot {
    name: String,
    p: Vec<V2>,
    /// Street width at the side that starts at each corner.
    w: Vec<f64>,
}

fn read(text: &str) -> Vec<Lot> {
    let mut out = Vec::new();
    for part in text.split('/') {
        let mut it = part.splitn(2, '~');
        let name = it.next().unwrap_or("").trim().to_string();
        let mut v = Vec::new();
        for n in it.next().unwrap_or("").split('_') {
            if let Ok(x) = n.trim().parse::<f64>() {
                v.push(limit(x, -2000.0, 2000.0));
            }
        }
        let n = v.len() / 3;
        if n < 3 || n > 80 {
            continue;
        }
        let p: Vec<V2> = (0..n).map(|i| p2(v[i * 3], v[i * 3 + 1])).collect();
        out.push(Lot { name, p, w: (0..n).map(|i| v[i * 3 + 2]).collect() });
        if out.len() > 60 {
            break;
        }
    }
    out
}

fn area(p: &Vec<V2>) -> f64 {
    let mut s = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s += (a.x * b.y - b.x * a.y) / 2.0;
    }
    s
}

/// Where a line at height `y` cuts the lot, around the place `x`: the nearest
/// sides to the left and to the right, and the street width at each.
fn cut(l: &Lot, x: f64, y: f64) -> Option<[f64; 4]> {
    let (mut a, mut b) = ([-1.0e9, 0.0], [1.0e9, 0.0]);
    let mut c = 0;
    for i in 0..l.p.len() {
        let (u, v) = (l.p[i], l.p[(i + 1) % l.p.len()]);
        if (u.y > y) != (v.y > y) {
            let q = u.x + (v.x - u.x) * (y - u.y) / (v.y - u.y);
            if q <= x {
                c += 1;
                if q > a[0] {
                    a = [q, l.w[i]];
                }
            } else if q < b[0] {
                b = [q, l.w[i]];
            }
        }
    }
    if c % 2 == 1 && b[0] < 1.0e8 { Some([a[0], b[0], a[1], b[1]]) } else { None }
}

/// How far the lot runs back from `y` at the place `x`, and the street width
/// at its end.
fn back(l: &Lot, x: f64, y: f64) -> (f64, f64) {
    let mut far = (1.0e9, 0.0);
    for i in 0..l.p.len() {
        let (u, v) = (l.p[i], l.p[(i + 1) % l.p.len()]);
        if (u.x > x) != (v.x > x) {
            let q = u.y + (v.y - u.y) * (x - u.x) / (v.x - u.x);
            if q > y && q < far.0 {
                far = (q, l.w[i]);
            }
        }
    }
    far
}

/// What may stand on the lot: a rectangle with its front along the street.
#[derive(Clone, Copy)]
struct Seat {
    x0: f64,
    x1: f64,
    /// Front wall, and the deepest rear wall.
    y0: f64,
    y1: f64,
    /// Streets at the left and right side.
    side: [bool; 2],
    /// Distance to the rear lot line.
    rear: f64,
    /// Open strips at the sides, 0 where it stands on the line.
    gap: [f64; 2],
    /// Sides that follow a lot line which is not square to the street. The
    /// plan is drawn at the least width and widened to the lines at the end.
    lean: [bool; 2],
}

/// The rear lot line behind a point, or nothing if a side line comes first,
/// as it does where the lot leans.
fn rear_of(l: &Lot, x: f64, y: f64) -> Option<(f64, f64)> {
    let mut far = (1.0e9, 0.0);
    let mut side = false;
    for i in 0..l.p.len() {
        let (u, v) = (l.p[i], l.p[(i + 1) % l.p.len()]);
        if (u.x > x) != (v.x > x) {
            let q = u.y + (v.y - u.y) * (x - u.x) / (v.x - u.x);
            if q > y && q < far.0 {
                far = (q, l.w[i]);
                side = size_of(v.y - u.y) > 2.0 * size_of(v.x - u.x);
            }
        }
    }
    if side || far.0 > 1.0e8 { None } else { Some(far) }
}

/// How far a building leaves its lot, and how far back it reaches.
fn reach_of(m: &mut Model, l: &Lot, at: V2) -> (f64, f64) {
    m.close();
    let (mut out, mut rear) = (0.0, -1.0e9);
    for e in m.elems.iter() {
        if e.kind != Kind::Wall && e.kind != Kind::CurtainWall && e.kind != Kind::Slab {
            continue;
        }
        for r in e.ranges.iter() {
            let b = &m.bufs[r.mat].pos;
            for v in r.start..r.start + r.count {
                let q = p2(b[v * 3] as f64 + at.x, b[v * 3 + 1] as f64 + at.y);
                out = max(out, outside(l, q));
                rear = max(rear, q.y);
            }
        }
    }
    (out, rear)
}

/// The seed, width and reach of a tower that stays on the lot and off its yard.
fn try_towers(l: &Lot, p: &Plan, at: V2, rng: &mut Rng) -> Option<(u64, f64, f64)> {
    let s = p.seat;
    let (w, deep) = (s.x1 - s.x0, s.y1 - s.y0);
    let wide = root(p.stack.area / p.stack.floors as f64);
    for t in 0..8 {
        let seed = rng.next();
        let (k, reach) = (wide * (1.0 - 0.045 * t as f64), min(w, deep) / 2.0 - 2.6 - 0.5 * t as f64);
        let mut trial = Model::new();
        trial.lod = 1;
        trial.base = Frame { x: s.x0 - at.x + w / 2.0, y: s.y0 - at.y + deep / 2.0, z: 0.0, c: 1.0, s: 0.0 };
        planned::made(&mut trial, &tower_wish(p.stack.floors, k, reach), &mut Rng::new(seed));
        let (out, rear) = reach_of(&mut trial, l, at);
        if out <= 0.2 && s.rear - max(0.0, rear - s.y1) >= 10.0 * FT {
            return Some((seed, k, reach));
        }
    }
    None
}

fn tower_wish(floors: usize, width: f64, reach: f64) -> tower::Wish {
    let mut lock = moves::OPEN;
    lock.pick[moves::JOIN] = Some(0);
    tower::Wish { floors, width, homes: true, lock, reach, podium: (0, 0.0, 0.0) }
}

fn seat(l: &Lot, d: &District, front: f64, rear: f64, deep: f64) -> Option<Seat> {
    let mid = l.p[0].x + dist2(l.p[0], l.p[1]) / 2.0;
    let y0 = l.p[0].y + front;
    let mut most = [0.0, 0.0, 0.0, 0.0];
    let (mut lo, mut hi) = ([1.0e9, -1.0e9], [1.0e9, -1.0e9]);
    let mut n = 0;
    let mut thin = 1.0e9;
    let mut calm = [true, true];
    let mut was = [0.0, 0.0];
    for i in 0..25 {
        let y = y0 + 0.03 + (deep - 0.06) * i as f64 / 24.0;
        let c = cut(l, mid, y)?;
        lo = [min(lo[0], c[0]), max(lo[1], c[0])];
        hi = [min(hi[0], c[1]), max(hi[1], c[1])];
        most = [most[0] + c[2], most[1] + c[3], 0.0, 0.0];
        thin = min(thin, c[1] - c[0]);
        for k in 0..2 {
            // A line may lean by a third; a step in it is a corner.
            if i > 0 && size_of(c[k] - was[k]) > 0.33 * deep / 24.0 {
                calm[k] = false;
            }
            was[k] = c[k];
        }
        n += 1;
    }
    let street = [most[0] / n as f64 > 12.0, most[1] / n as f64 > 12.0];
    // The wider yard goes where the lot line is not straight.
    let left = if d.side[1] > 0.0 || (d.side[0] > 0.0 && (lo[1] - lo[0] >= hi[1] - hi[0])) { d.side[0] * FT } else { 0.0 };
    let right = if d.side[1] > 0.0 || (d.side[0] > 0.0 && left == 0.0) { d.side[0] * FT } else { 0.0 };
    // A wall stands on the line, or leaves at least 5 feet open.
    let inset = |need: f64, wander: f64, street: bool, calm: bool| {
        if need > 0.0 { max(need, 5.0 * FT) } else if wander > 0.16 && !street && !calm { 5.0 * FT } else { 0.0 }
    };
    let (a, b) = (inset(left, lo[1] - lo[0], street[0], calm[0]), inset(right, hi[1] - hi[0], street[1], calm[1]));
    let mut lean = [calm[0] && lo[1] - lo[0] > 0.02, calm[1] && hi[1] - hi[0] > 0.02];
    let (mut x0, mut x1) = (lo[1] + a, hi[0] - b);
    if lean[0] || lean[1] {
        // The least width between the lines, wherever it is.
        let w = if lean[0] && lean[1] { thin - a - b } else { x1 - x0 };
        x1 = x0 + w;
        if (hi[1] - lo[0] - a - b) > w * 1.5 {
            return None;
        }
    }
    let mut gap = [a, b];
    if x1 - x0 > 58.0 {
        let spare = x1 - x0 - 58.0;
        if spare > 5.0 * FT {
            x1 -= spare;
            gap[1] += spare;
            lean[1] = false;
        }
    }
    if x1 - x0 < 5.0 {
        return None;
    }
    // The rear yard holds behind the whole width.
    let mut least = 1.0e9;
    for i in 0..13 {
        // Behind the back wall, wherever the lot lines have led it.
        let c = cut(l, mid, y0 + deep - 0.03)?;
        let from = if lean[0] { c[0] + a } else { x0 };
        let to = if lean[1] { c[1] - b } else { from + x1 - x0 };
        let x = lerp(from + 0.05, to - 0.05, i as f64 / 12.0);
        let (y, w) = match rear_of(l, x, y0 + deep - 0.03) {
            Some(v) => v,
            None => continue,
        };
        // A lot that runs through to a second street needs no rear yard there.
        least = min(least, if w > 12.0 { y - 0.05 - y0 - deep + rear } else { y - y0 - deep });
    }
    if least < rear - 1.0e-6 {
        return None;
    }
    x0 += 0.001;
    Some(Seat { x0, x1, y0, y1: y0 + deep, side: street, rear: least, gap, lean })
}

/// The same seat with a building that is less wide than the lot.
fn narrow(l: &Lot, s: Seat, w: f64) -> Seat {
    if w > s.x1 - s.x0 - 0.01 {
        return s;
    }
    let mut n = Seat { x1: s.x0 + w, lean: [s.lean[0], false], ..s };
    let mut open = 1.0e9;
    for i in 0..13 {
        let y = lerp(s.y0 + 0.03, s.y1 - 0.03, i as f64 / 12.0);
        let left = sides(l, &n, y).0;
        if let Some(c) = cut(l, left + w / 2.0, y) {
            open = min(open, c[1] - left - w);
        }
    }
    n.gap[1] = open;
    n
}

/// Where the left wall stands at the depth `y`, and how wide the building is.
fn sides(l: &Lot, s: &Seat, y: f64) -> (f64, f64) {
    let y = limit(y, s.y0 + 0.03, s.y1 - 0.03);
    let w = s.x1 - s.x0;
    if !s.lean[0] && !s.lean[1] {
        return (s.x0, w);
    }
    match cut(l, (s.x0 + s.x1) / 2.0, y) {
        Some(c) => {
            let x = if s.lean[0] { c[0] + s.gap[0] } else { s.x0 };
            (x, if s.lean[1] { max(w, c[1] - s.gap[1] - x) } else { w })
        }
        None => (s.x0, w),
    }
}

/// Widens what was drawn from the plan's least width to the lot lines.
fn follow(m: &mut Model, l: &Lot, s: &Seat, at: V2, upto: usize) {
    if !s.lean[0] && !s.lean[1] {
        return;
    }
    m.close();
    // The lines are read once, at a hundred depths.
    let row: Vec<(f64, f64)> = (0..101).map(|i| sides(l, s, lerp(s.y0, s.y1, i as f64 / 100.0))).collect();
    let w = s.x1 - s.x0;
    let to = |x: f64, y: f64| {
        let t = limit((y + at.y - s.y0) / (s.y1 - s.y0) * 100.0, 0.0, 99.999);
        let i = t.floor() as usize;
        let k = t - i as f64;
        let (a, b) = (row[i], row[i + 1]);
        lerp(a.0, b.0, k) + (x + at.x - s.x0) / w * lerp(a.1, b.1, k) - at.x
    };
    for i in upto..m.elems.len() {
        for r in 0..m.elems[i].ranges.len() {
            let (mat, start, count) = (m.elems[i].ranges[r].mat, m.elems[i].ranges[r].start, m.elems[i].ranges[r].count);
            for v in start..start + count {
                let (x, y) = (m.bufs[mat].pos[v * 3] as f64, m.bufs[mat].pos[v * 3 + 1] as f64);
                m.bufs[mat].pos[v * 3] = to(x, y) as f32;
            }
        }
    }
    for s in m.spaces.iter_mut() {
        let was = turned(&s.corners);
        for c in s.corners.iter_mut() {
            c.x = to(c.x, c.y);
        }
        let k = max(1.0, turned(&s.corners) / max(was, 0.01));
        s.area *= k;
    }
    for d in m.doors.iter_mut() {
        d.at.x = to(d.at.x, d.at.y);
    }
    for q in m.plan.iter_mut() {
        q.a.x = to(q.a.x, q.a.y);
        q.b.x = to(q.b.x, q.b.y);
    }
}

fn turned(c: &[V2; 4]) -> f64 {
    let mut s = 0.0;
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        s += (a.x * b.y - b.x * a.y) / 2.0;
    }
    size_of(s)
}

/// How the storeys go: number, how many stand at the front, and the setback.
#[derive(Clone, Copy)]
struct Stack {
    floors: usize,
    base: usize,
    step: f64,
    area: f64,
}

/// Stacks storeys until floor area, height or `most` stop them.
fn stack(w: f64, deep: f64, may: f64, base: f64, top: f64, step: f64, most: usize, can_step: bool) -> Stack {
    let mut s = Stack { floors: 0, base: 0, step, area: 0.0 };
    for f in 0..most {
        let z = 0.05 + (f + 1) as f64 * RISE + 0.3;
        let full = z <= base;
        let a = w * if full { deep } else { deep - step };
        if z > top || s.area + a > may || (!full && !can_step) {
            break;
        }
        s.area += a;
        s.floors += 1;
        if full {
            s.base += 1;
        }
    }
    s
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// A house for one family.
    House,
    /// One flat on each storey, around one stair.
    Through,
    /// Flats on both sides of a corridor between two stairs.
    Corridor,
    Tower,
}

struct Plan {
    way: Way,
    /// Width of a flat along a corridor.
    unit: f64,
    seat: Seat,
    stack: Stack,
    lift: bool,
}

fn choose(l: &Lot, d: &District, wide: usize, land: f64, tall: bool) -> Result<Plan, &'static str> {
    let front = d.front * FT;
    let long = dist2(l.p[0], l.p[1]);
    let depth = land / max(long, 1.0) / FT;
    let through = back(l, l.p[0].x + long / 2.0, l.p[0].y + 0.05).1 > 12.0;
    // Rear yard: 30 feet, 20 for detached houses, less on shallow lots.
    let alone = d.side[1] > 0.0;
    let yard = if through { 0.0 } else {
        let y = if alone || (long / FT >= 40.0 && d.top[wide] <= 75.0) { 20.0 } else { 30.0 };
        max(10.0, y - max(0.0, 95.0 - depth) * 0.5)
    } * FT;
    let (base, top, may) = (d.base[wide] * FT, d.top[wide] * FT, d.far[wide] * land);
    let step = if d.top[wide] > d.base[wide] { if wide == 1 { 10.0 } else { 15.0 } } else { 0.0 } * FT;
    let step = max(0.0, step - if d.front > 0.0 { min(front, step - 7.0 * FT) } else { 0.0 });
    let mut best: Option<Plan> = None;
    let mut keep = |p: Plan| {
        let better = match &best {
            Some(b) => p.stack.area > b.stack.area * 1.02,
            None => p.stack.floors > 0,
        };
        if better {
            best = Some(p);
        }
    };
    let cover = d.cover * land;
    let mut fits = false;
    let mut q = 28.0;
    while q >= 7.4 {
        let deep = q;
        q -= 0.4;
        let s = match seat(l, d, front, yard, deep) {
            Some(s) => s,
            None => continue,
        };
        fits = true;
        let w = s.x1 - s.x0;
        if w * deep > cover {
            continue;
        }
        if d.homes == 1 {
            if w >= 8.9 && deep >= 7.4 && deep <= 13.0 {
                let w = min(w, 17.0);
                let s = narrow(l, s, w);
                keep(Plan { way: Way::House, unit: 0.0, seat: s, stack: stack(w, deep, may, base, top, 0.0, 2, false), lift: false });
            }
            continue;
        }
        if deep > 18.6 {
            continue;
        }
        // One stair: up to six storeys of 2,000 square feet.
        if deep >= 11.4 {
            let w = min(w, 12.6);
            if w * deep <= 185.8 {
                let s = narrow(l, s, w);
                if s.gap[1] == 0.0 || s.gap[1] >= 5.0 * FT {
                    let lift = deep >= 15.0;
                    let most = if d.homes > 0 { d.homes } else if lift { 6 } else { 4 };
                    let room = deep - if lift { 8.1 } else { 4.75 } - 2.9;
                    let can = room - step >= max(3.0, 11.3 / w);
                    if !lift && room < 11.3 / (w - 1.5) {
                        continue;
                    }
                    let most = min(most as f64, allowed(d, wide, land)) as usize;
                    let k = stack(w, deep, may, base, top, step, most, can);
                    keep(Plan { way: Way::Through, unit: 0.0, seat: s, stack: k, lift: lift && k.floors > 3 });
                }
            }
        }
        if d.homes == 0 && w >= 10.4 && deep >= 13.4 {
            let can = deep - 6.7 - PASS - step >= 5.3;
            let k = stack(w, deep, may, base, top, step, 60, can);
            // Wider flats where the district allows fewer homes.
            let mut unit = 6.6;
            let rear = w - 2.0 * SW - lift_count(w, k.area) as f64 * 2.33 - 0.1;
            let count = |unit: f64| {
                let n = |v: f64| if v < 5.1 { 0.0 } else { max(1.0, (v / unit + 0.3).floor()) };
                (n(w) + n(rear)) * k.floors as f64 - 1.0
            };
            while unit < 16.0 && count(unit) > allowed(d, wide, land) {
                unit += 0.4;
            }
            if count(unit) <= allowed(d, wide, land) {
                keep(Plan { way: Way::Corridor, unit, seat: s, stack: k, lift: true });
            }
        }
    }
    if tall && d.tower && land >= 1500.0 {
        let mut q = 54.0;
        while q >= 30.0 {
            if let Some(s) = seat(l, d, 0.0, yard, q) {
                let w = min(s.x1 - s.x0, q);
                // Towers cover at most half of the lot above 300 feet.
                let wide = min(root(0.46 * land), w * 0.86);
                if w >= 30.0 && wide >= 27.0 {
                    let floors = limit(may / (wide * wide) * 0.94, 0.0, 95.0) as usize;
                    if floors >= 12 {
                        keep(Plan { way: Way::Tower, unit: 0.0, seat: s, stack: Stack { floors, base: 0, step: 0.0, area: wide * wide * floors as f64 }, lift: true });
                        break;
                    }
                }
            }
            q -= 1.0;
        }
    }
    match best {
        Some(p) => Ok(p),
        None => Err(if fits { "The floor area or coverage allowed is too small for a plan that meets the rules" } else { "The yards leave no strip that is wide and deep enough for a dwelling" }),
    }
}

fn lift_count(w: f64, gross: f64) -> usize {
    limit(ceil(gross / 4181.0), 1.0, if w > 24.0 { 3.0 } else if w > 15.0 { 2.0 } else { 1.0 }) as usize
}

/// Homes that the district allows on this land.
fn allowed(d: &District, wide: usize, land: f64) -> f64 {
    let n = d.far[wide] * land / (680.0 * FT * FT);
    let n = max(1.0, if n - n.floor() >= 0.75 { ceil(n) } else { n.floor() });
    if d.homes > 0 { min(n, d.homes as f64) } else { n }
}

/// How deep the rooms at the front are, on one-stair plans.
fn front_of(p: &Plan) -> f64 {
    let (w, d) = (p.seat.x1 - p.seat.x0, p.seat.y1 - p.seat.y0);
    let spare = d - if p.lift { 8.1 } else { 4.75 } - 2.9;
    let step = if p.stack.floors > p.stack.base { p.stack.step } else { 0.0 };
    // The living room on the ground floor lies beside the way in.
    let need = if p.lift { 3.0 } else { max(3.0, 11.3 / (w - 1.5)) };
    let need = max(need, max(3.0, 11.3 / w) + step);
    min(spare, max(need, min(spare * 0.62, 5.6 + step)))
}

/// A partition.
fn part(m: &mut Model, a: V2, b: V2, z: f64, h: f64, opens: &[Open]) {
    m.wall(Kind::Partition, Mat::Partition, a, b, z, h, 0.14, opens);
}

fn dress(m: &mut Model, name: &str, r: [f64; 4], z: f64, h: f64, out: [bool; 4], ways: &[(bool, f64, f64, f64)], rng: &mut Rng) {
    if m.lod > 0 || r[2] - r[0] < 1.0 || r[3] - r[1] < 1.0 {
        return;
    }
    let mut room = Room::new(r, z, h, out, ways.to_vec(), Look::Modern);
    furnish(m, name, &mut room, rng);
}

/// One storey with one flat, or the ground floor with the way in. Returns the
/// rooms behind the front and the rear wall.
fn through(m: &mut Model, p: &Plan, f: usize, z: f64, y0: f64, rng: &mut Rng) -> [Vec<(f64, f64, usize)>; 2] {
    let (w, d) = (p.seat.x1 - p.seat.x0, p.seat.y1 - p.seat.y0);
    let h = RISE - SLAB;
    let mid = if p.lift { 8.1 } else { 4.75 };
    // The rooms at the front take what the setback above will take.
    let a = front_of(p);
    let b = a + mid;
    let land = if p.lift { a + 1.85 } else { a };
    let yl = land + 0.72;
    let load = 18.58;
    let last = f + 1 == p.stack.floors;
    let shaft = m.space("exit stair", 0.1, if p.lift { land + 1.5 } else { a }, SW, b, h, 0.0, false);
    m.spaces[shaft].exit = true;
    let mut lobby = shaft;
    if p.lift {
        lobby = m.space("lift lobby", 0.1, land, SW, land + 1.5, h, 0.0, false);
        way(m, lobby, shaft, 0.75, land + 1.5, 1.0);
        m.lift(0.16, a + 0.05, z - if f > 0 { SLAB } else { 0.0 }, RISE, true, f == 0);
        part(m, p2(0.1, land + 1.5), p2(SW, land + 1.5), z, h, &[door(0.65, 1.0, 2.1)]);
    }
    if !last {
        m.exit_stair(0.14, land + if p.lift { 1.6 } else { 0.12 }, z, RISE, 1.12, false);
    }
    part(m, p2(0.1, b), p2(SW, b), z, h, &[]);
    let x1 = SW + 1.15;
    let ground = f == 0;
    // Where the private part of the storey starts.
    let start = if ground && p.lift { land + 1.5 } else { a };
    let mut fronts = Vec::new();
    let mut outside = NOWHERE;
    if ground {
        if p.lift {
            let e = SW + 1.4;
            let pass = m.space("entrance", SW, 0.0, e, start, h, 0.0, false);
            way(m, pass, OUTSIDE, SW + 0.7, 0.0, 1.05);
            way(m, pass, lobby, SW, yl, 1.0);
            let bikes = m.space("bicycle room", 0.0, 0.0, SW, a, h, 0.0, false);
            way(m, pass, bikes, SW, 1.2, 1.0);
            part(m, p2(SW, 0.0), p2(SW, start), z, h, &[door(1.2, 1.0, 2.1), door(yl, 1.0, 2.1)]);
            part(m, p2(0.1, a), p2(SW, a), z, h, &[]);
            fronts.push((0.0, SW, bikes));
            fronts.push((SW, e, pass));
            if w - e > 1.6 {
                let laundry = m.space("laundry", e, 0.0, w, start, h, 0.0, false);
                way(m, pass, laundry, e, 2.4, 1.0);
                part(m, p2(e, 0.0), p2(e, start), z, h, &[door(2.4, 1.0, 2.1)]);
                fronts.push((e, w, laundry));
            }
            part(m, p2(SW, start), p2(w, start), z, h, &[door(0.62, 1.0, 2.1)]);
            outside = pass;
        } else {
            let e = 1.5;
            let pass = m.space("entrance", 0.0, 0.0, e, a, h, 0.0, false);
            way(m, pass, OUTSIDE, e / 2.0, 0.0, 1.05);
            way(m, pass, shaft, e / 2.0, a, 1.0);
            part(m, p2(e, 0.0), p2(e, a), z, h, &[]);
            part(m, p2(0.1, a), p2(e, a), z, h, &[door(0.65, 1.0, 2.1)]);
            fronts.push((0.0, e, pass));
        }
    }
    // The flat: a hall along the stair, rooms at both ends.
    let hall = m.space("hall", SW, start, x1, b, h, load, false);
    if outside < NOWHERE {
        way(m, outside, hall, SW + 0.62, start, 1.0);
        part(m, p2(SW, start), p2(SW, b), z, h, &[]);
    } else {
        way(m, lobby, hall, SW, yl, 1.0);
        part(m, p2(SW, a), p2(SW, b), z, h, &[door(yl - a, 1.0, 2.1)]);
    }
    m.check("home.hall", 1.15 - 0.14, 0.914, false);
    let ym = min(start + 2.35, b - 0.4);
    let bath = m.space("bathroom", x1, start, w, ym, h, load, false);
    way(m, hall, bath, x1, start + 1.5, 0.95);
    let mut doors = vec![door(1.5, 0.95, 2.05)];
    let deep = b - ym;
    if deep > 1.7 {
        let store = if deep > 2.4 && w - x1 > 1.9 { "kitchen" } else { "store" };
        let k = m.space(store, x1, ym, w, b, h, load, false);
        way(m, hall, k, x1, ym + deep / 2.0, 0.95);
        doors.push(door(ym + deep / 2.0 - start, 0.95, 2.05));
        part(m, p2(x1, ym), p2(w, ym), z, h, &[]);
        dress(m, store, [x1, ym, w, b], z, h, [false; 4], &[(true, x1, ym + deep / 2.0, 0.95)], rng);
    }
    part(m, p2(x1, start), p2(x1, b), z, h, &doors);
    dress(m, "bathroom", [x1, start, w, ym], z, h, [false; 4], &[(true, x1, start + 1.5, 0.95)], rng);
    let dx = SW + 0.58;
    if !(ground && p.lift) {
        let x = if ground { 1.5 } else { 0.0 };
        let live = m.space("living room", x, y0, w, a, h, load, true);
        m.check("home.living", (w - x) * (a - y0), 11.15, false);
        way(m, hall, live, dx, a, 1.0);
        part(m, p2(if ground { 1.5 } else { 0.1 }, a), p2(w, a), z, h, &[door(dx - if ground { 1.5 } else { 0.1 }, 1.0, 2.1)]);
        dress(m, "living room", [x, y0, w, a], z, h, [true, false, false, false], &[(false, a, dx, 1.0)], rng);
        fronts.push((x, w, live));
    }
    // Bedrooms at the back, joined by a passage where there is more than one.
    let mut rears = Vec::new();
    let n = max(1.0, (w / 2.75).floor()) as usize;
    let n = if d - b < 4.1 { 1 } else if n > 4 { 4 } else { n };
    let mut y = b;
    let mut from = hall;
    if n > 1 {
        y = b + 1.1;
        from = m.space("passage", 0.0, b, w, y, h, load, false);
        m.link(hall, from, dx, b, 0.95);
        part(m, p2(SW, b), p2(w, b), z, h, &[void(dx - SW, 1.0, 0.0, 2.3, Top::Flat)]);
    } else {
        part(m, p2(SW, b), p2(w, b), z, h, &[door(dx - SW, 0.95, 2.05)]);
    }
    let mut opens = Vec::new();
    for i in 0..n {
        let (u, v) = (w * i as f64 / n as f64, w * (i + 1) as f64 / n as f64);
        let name = if ground && p.lift && i == 0 { "living room" } else if i + 1 == n { "main bedroom" } else { "bedroom" };
        let r = m.space(name, u, y, v, d, h, load, true);
        let at = if n == 1 { dx } else { u + 0.75 };
        way(m, from, r, at, y, 0.95);
        opens.push(door(at, 0.95, 2.05));
        if i > 0 {
            part(m, p2(u, y), p2(u, d), z, h, &[]);
        }
        dress(m, name, [u, y, v, d], z, h, [false, false, true, false], &[(false, y, at, 0.95)], rng);
        rears.push((u, v, r));
    }
    if n > 1 {
        part(m, p2(0.0, y), p2(w, y), z, h, &opens);
    }
    [fronts, rears]
}

const NOWHERE: usize = 999_999_998;

/// One storey with flats on both sides of a corridor. Also returns the place
/// of the way in.
fn corridor(m: &mut Model, p: &Plan, f: usize, z: f64, y0: f64, lifts: usize, rng: &mut Rng) -> ([Vec<(f64, f64, usize)>; 2], f64) {
    let (w, d) = (p.seat.x1 - p.seat.x0, p.seat.y1 - p.seat.y0);
    let h = RISE - SLAB;
    let load = 18.58;
    let c1 = d - 6.7;
    let c0 = c1 - PASS;
    let hall = m.space("corridor", 0.0, c0, w, c1, h, load, false);
    let last = f + 1 == p.stack.floors;
    let mut rears = Vec::new();
    let mut north = Vec::new();
    let mut south = Vec::new();
    for (i, x) in [0.0, w - SW].iter().enumerate() {
        let s = m.space(["exit stair A", "exit stair B"][i], *x, c1, x + SW, d, h, 0.0, false);
        m.spaces[s].exit = true;
        way(m, hall, s, x + 0.8, c1, 1.0);
        if !last {
            m.exit_stair(x + 0.14, c1 + 0.12, z, RISE, 1.12, false);
        }
    }
    let (sa, sb) = (m.spaces.len() - 2, m.spaces.len() - 1);
    // The two doors along the corridor.
    let diag = root(w * w + (d - y0) * (d - y0));
    m.check("exit.apart", (w - SW) / diag, 1.0 / 3.0, false);
    rears.push((0.0, SW, sa));
    north.push(door(0.8, 1.0, 2.1));
    let from = SW + lifts as f64 * 2.33 + 0.1;
    part(m, p2(SW, c1), p2(SW, d), z, h, &[]);
    part(m, p2(w - SW, c1), p2(w - SW, d), z, h, &[]);
    for k in 0..lifts {
        m.lift(SW + 0.05 + k as f64 * 2.33, c1, z - if f > 0 { SLAB } else { 0.0 }, RISE, false, f == 0);
    }
    let split = |a: f64, b: f64| {
        let n = max(1.0, ((b - a) / p.unit + 0.3).floor()) as usize;
        (0..n).map(|i| (lerp(a, b, i as f64 / n as f64), lerp(a, b, (i + 1) as f64 / n as f64))).collect::<Vec<_>>()
    };
    let span = w - SW - from;
    if span >= 5.1 {
        for (a, b) in split(from, w - SW) {
            let (r, dx) = unit_plan(m, Program::Homes, a, b, true, c0, c1, y0, d, z, h, load, hall, rng);
            north.push(door(dx, 1.0, 2.1));
            if a > from + 0.1 {
                part(m, p2(a, c1), p2(a, d), z, h, &[]);
            }
            for q in r {
                rears.push(q);
            }
        }
    } else if span > 1.6 {
        let name = if f == 0 { "laundry" } else { "store" };
        let s = m.space(name, from, c1, w - SW, d, h, load, false);
        way(m, hall, s, from + span / 2.0, c1, 1.0);
        north.push(door(from + span / 2.0, 1.0, 2.1));
        rears.push((from, w - SW, s));
    }
    part(m, p2(from, c1), p2(from, d), z, h, &[]);
    rears.push((w - SW, w, sb));
    north.push(door(w - SW + 0.8, 1.0, 2.1));
    let bays = split(0.0, w);
    let mut fronts = Vec::new();
    let mut entry = -1.0;
    for (i, (a, b)) in bays.iter().enumerate() {
        let (a, b) = (*a, *b);
        if i > 0 {
            part(m, p2(a, y0), p2(a, c0), z, h, &[]);
        }
        if f == 0 && i == bays.len() / 2 {
            let s = m.space("lobby", a, y0, b, c0, h, load, false);
            entry = (a + b) / 2.0;
            m.link(s, hall, entry, c0, 1.8);
            way(m, s, OUTSIDE, entry, y0, 1.5);
            south.push(void(entry, 1.8, 0.0, 2.3, Top::Flat));
            fronts.push((a, b, s));
            if m.lod == 0 {
                m.sofa(a + 0.6, y0 + 2.4, z, 2.0);
                m.el(Kind::Furniture, "letter boxes");
                m.cube(Mat::Bronze, b - 0.35, y0 + 2.0, z + 0.4, b - 0.1, c0 - 0.8, z + 1.7);
            }
            continue;
        }
        let (r, dx) = unit_plan(m, Program::Homes, a, b, false, c0, c1, y0, d, z, h, load, hall, rng);
        south.push(door(dx, 1.0, 2.1));
        for q in r {
            fronts.push(q);
        }
    }
    part(m, p2(0.0, c0), p2(w, c0), z, h, &south);
    // The lifts stand in the wall, so it stops beside them.
    let (mut lw, mut rw) = (Vec::new(), Vec::new());
    for o in north {
        if o.u < SW { lw.push(o) } else { rw.push(Open { u: o.u - from, ..o }) }
    }
    part(m, p2(0.0, c1), p2(SW + 0.05, c1), z, h, &lw);
    part(m, p2(from, c1), p2(w, c1), z, h, &rw);
    ([fronts, rears], entry)
}

/// The walls, floors, roofs and terraces of a stack of storeys.
fn raise(m: &mut Model, st: &Style, p: &Plan, rng: &mut Rng) -> (f64, usize) {
    let (w, d) = (p.seat.x1 - p.seat.x0, p.seat.y1 - p.seat.y0);
    let n = p.stack.floors;
    let gross = p.stack.area;
    let lifts = if p.way == Way::Corridor { lift_count(w, gross) } else { p.lift as usize };
    m.el(Kind::Footing, "foundation");
    m.cube(Mat::Concrete, 0.0, 0.0, -0.9, w, d, -0.01);
    let mut z = 0.03;
    let mut homes = 0;
    for f in 0..n {
        m.storey = f as i32;
        m.stand_on(z);
        if m.lod == 0 {
            m.storeys.push(Storey { level: z, height: RISE });
        }
        let y0 = if f < p.stack.base { 0.0 } else { p.stack.step };
        let mut holes: Vec<[f64; 4]> = Vec::new();
        if f > 0 {
            if p.way == Way::Corridor {
                let c = d - 6.7;
                holes.push([0.15, c + 1.25, SW - 0.12, c + 4.65]);
                holes.push([w - SW + 0.15, c + 1.25, w - 0.12, c + 4.65]);
                holes.push([SW + 0.05, c + 0.05, SW + 0.05 + 2.33 * lifts as f64, c + 1.8]);
            } else {
                let a = front_of(p);
                let s = a + if p.lift { 3.45 } else { 0.12 };
                holes.push([0.16, s + 1.14, SW - 0.14, s + 4.5]);
                if p.lift {
                    holes.push([0.16, a + 0.05, 2.49, a + 1.8]);
                }
            }
        }
        m.el(Kind::Slab, "floor slab");
        if m.lod == 0 {
            deck(m, Mat::Concrete, [0.0, y0, w, d], z - SLAB, z - 0.02, &holes);
            deck(m, Mat::FloorWood, [0.0, y0, w, d], z - 0.02, z, &holes);
        }
        let (rooms, entry) = if p.way == Way::Corridor {
            corridor(m, p, f, z, y0, lifts, rng)
        } else {
            let r = through(m, p, f, z, y0, rng);
            (r, if f > 0 { -1.0 } else if p.lift { SW + 0.7 } else { 0.75 })
        };
        for s in m.spaces.iter() {
            if s.storey == f as i32 && s.name == "bathroom" {
                homes += 1;
            }
        }
        let last = f + 1 == n;
        facade(m, st, p2(0.0, y0), p2(w, y0), z, RISE, &rooms[0], entry, f, last, false);
        let mut rear = Vec::new();
        for s in rooms[1].iter().rev() {
            rear.push((w - s.1, w - s.0, s.2));
        }
        facade(m, st, p2(w, d), p2(0.0, d), z, RISE, &rear, -1.0, f, last, false);
        // Sides on a lot line have no windows; those on a street have some.
        for (i, street) in p.seat.side.iter().enumerate() {
            let (a, b) = if i == 0 { (p2(0.0, d), p2(0.0, y0)) } else { (p2(w, y0), p2(w, d)) };
            let k = if i == 0 { 0 } else { rooms[0].len() - 1 };
            let room = rooms[0][k].2;
            let deep = m.spaces[room].corners[2].y - m.spaces[room].corners[0].y;
            let deep = if deep < 0.0 { -deep } else { deep };
            let t = d - y0;
            if *street && m.spaces[room].habitable && deep > 2.4 {
                let seg = if i == 0 { (t - deep + 0.1, t - 0.3, room) } else { (0.3, deep - 0.1, room) };
                facade(m, st, a, b, z, RISE, &[seg], -1.0, f, last, false);
            } else {
                m.wall(Kind::Wall, st.wall, a, b, z - if f > 0 { SLAB } else { 0.0 }, RISE, 0.25, &[]);
            }
        }
        z += RISE;
        // The roof in front of a setback is a planted terrace with a guard.
        if f + 1 == p.stack.base && n > p.stack.base && p.stack.step > 0.0 {
            let s = p.stack.step;
            m.el(Kind::Slab, "terrace");
            m.cube(Mat::Concrete, 0.0, 0.0, z - SLAB, w, s + 0.2, z - 0.05);
            m.cube(Mat::Paving, 0.0, 0.0, z - 0.05, w, s, z);
            m.wall(Kind::Wall, st.trim, p2(0.0, s), p2(0.0, 0.0), z, 1.07, 0.2, &[]);
            m.wall(Kind::Wall, st.trim, p2(0.0, 0.0), p2(w, 0.0), z, 1.07, 0.2, &[]);
            m.wall(Kind::Wall, st.trim, p2(w, 0.0), p2(w, s), z, 1.07, 0.2, &[]);
            m.check("guard.height", 1.07, 1.067, false);
            m.el(Kind::Tree, "terrace planting");
            let k = (w / 2.6) as usize;
            for i in 0..k {
                let x = w * (i as f64 + 0.5) / k as f64;
                m.shrub([x - 0.9, 0.3, x + 0.9, 0.95], z, rng.range(0.5, 0.95), 0.5, None, rng);
            }
        }
    }
    let y0 = if n > p.stack.base { p.stack.step } else { 0.0 };
    let top = z + 0.3;
    put_roof(m, st, 0.18, y0 + 0.18, w - 0.18, d - 0.18, z);
    m.el(Kind::Roof, "stair bulkhead");
    let c = if p.way == Way::Corridor { d - 6.7 } else { d - 2.9 - 4.75 - 0.4 };
    m.cube(st.trim, 0.4, c, z + 0.3, SW + 0.2, c + 4.7, z + 2.9);
    if p.lift {
        m.cube(Mat::Steel, SW + 0.2, c + 0.2, z + 0.3, SW + 2.4, c + 2.3, z + 2.2);
    }
    (top, homes)
}

/// Turns and moves the lots so that the main street side of the first runs
/// from the origin along +x.
fn settle(lots: &mut Vec<Lot>) -> bool {
    let l = &mut lots[0];
    if area(&l.p) < 0.0 {
        return false;
    }
    let n = l.p.len();
    let mut best = (0.0, 0);
    for i in 0..n {
        if l.w[i] > 0.0 {
            // A wide street counts for more than a long side.
            let s = dist2(l.p[i], l.p[(i + 1) % n]) * if l.w[i] >= 22.8 { 1.4 } else { 1.0 };
            if s > best.0 {
                best = (s, i);
            }
        }
    }
    if best.0 < 4.0 {
        return false;
    }
    let k = best.1;
    l.p.rotate_left(k);
    l.w.rotate_left(k);
    let (o, e) = (l.p[0], along(l.p[0], l.p[1]));
    let q = e.flat(1.0, 0.0);
    let (c, s) = (q.x - o.x, q.y - o.y);
    for l in lots.iter_mut() {
        for p in l.p.iter_mut() {
            let (x, y) = (p.x - o.x, p.y - o.y);
            *p = p2(c * x + s * y, c * y - s * x);
        }
    }
    true
}

/// Streets with pavements along the sides of the lot, and the neighbours.
fn block(m: &mut Model, lots: &Vec<Lot>, at: V2, rng: &mut Rng) {
    let to = |p: V2| p2(p.x - at.x, p.y - at.y);
    m.el(Kind::Terrain, "city ground");
    m.cube(Mat::Paving, -130.0, -130.0, -0.6, 130.0, 130.0, -0.16);
    for (n, l) in lots.iter().enumerate() {
        for i in 0..l.p.len() {
            let (a, b) = (to(l.p[i]), to(l.p[(i + 1) % l.p.len()]));
            let w = l.w[i];
            let long = dist2(a, b);
            if w < 9.0 || long < 3.0 || max(size_of(a.x), size_of(a.y)) > 120.0 {
                continue;
            }
            let e = along(a, b);
            let walk = min(4.5, w * 0.24);
            m.el(Kind::Road, "pavement");
            m.block(Mat::Paving, &e, -0.02, long + 0.02, 0.0, walk, -0.3, 0.0);
            m.el(Kind::Road, "street");
            m.block(Mat::Asphalt, &e, -0.02, long + 0.02, walk, w / 2.0, -0.3, -0.13);
            if n == 0 {
                let k = max(1.0, (long / 9.0).floor()) as usize;
                for j in 0..k {
                    let q = e.flat(long * (j as f64 + 0.25) / k as f64, walk - 1.0);
                    m.tree(q.x, q.y, 0.0, rng.range(6.0, 9.0), 0, rng);
                }
            }
        }
    }
    let me = to(p2((lots[0].p[0].x + lots[0].p[1].x) / 2.0, lots[0].p[0].y));
    for l in lots.iter().skip(1) {
        let floors = limit(l.name.split('*').next().unwrap_or("").parse::<f64>().unwrap_or(0.0), 0.0, 90.0);
        let part = limit(l.name.split('*').nth(1).unwrap_or("").parse::<f64>().unwrap_or(0.6), 0.2, 1.0);
        let n = l.p.len();
        if floors < 1.0 || area(&l.p) < 12.0 || n > 40 {
            continue;
        }
        // It keeps to its street and leaves the yard behind it.
        let mut o = to(l.p[0]);
        let mut long = 0.0;
        for i in 0..n {
            let (a, b) = (to(l.p[i]), to(l.p[(i + 1) % n]));
            if l.w[i] > 0.0 && dist2(a, b) > long {
                long = dist2(a, b);
                let e = along(a, b);
                let u = limit((me.x - a.x) * (b.x - a.x) / long + (me.y - a.y) * (b.y - a.y) / long, 0.0, long);
                o = e.flat(u, 0.0);
            }
        }
        let k = if part > 0.9 || long == 0.0 { 1.0 } else { root(part) };
        let p: Vec<V2> = l.p.iter().map(|q| {
            let q = to(*q);
            p2(o.x + (q.x - o.x) * k, o.y + (q.y - o.y) * k)
        }).collect();
        if max(size_of(p[0].x), size_of(p[0].y)) > 125.0 {
            continue;
        }
        let h = floors * 3.3 + 0.8;
        m.tint = rng.range(-90.0, 90.0) as i8;
        m.el(Kind::Wall, "neighbour");
        let mat = [Mat::Brick, Mat::Brick, Mat::Limestone, Mat::Plaster, Mat::Concrete][rng.below(5)];
        m.prism(mat, &p, -0.2, h);
        m.tint = 0;
        m.el(Kind::Window, "neighbour windows");
        for i in 0..n {
            let e = along(p[i], p[(i + 1) % n]);
            if l.w[i] <= 0.0 || e.l < 2.4 {
                continue;
            }
            let c = max(1.0, (e.l / 2.7).floor()) as usize;
            for f in 0..floors as usize {
                for j in 0..c {
                    let u = e.l * (j as f64 + 0.5) / c as f64;
                    let z = 3.3 * f as f64 + 0.9;
                    m.quad(Mat::Glazing, e.at(u - 0.6, 0.04, z), e.at(u + 0.6, 0.04, z), e.at(u + 0.6, 0.04, z + 1.7), e.at(u - 0.6, 0.04, z + 1.7));
                }
            }
        }
    }
}

fn two(v: f64) -> f64 {
    (v * 100.0 + 0.5) as i64 as f64 / 100.0
}

fn size_of(v: f64) -> f64 {
    if v < 0.0 { -v } else { v }
}

/// Distance by which a point lies outside the lot, or 0.
fn outside(l: &Lot, q: V2) -> f64 {
    let mut c = false;
    let mut near = 1.0e9;
    let n = l.p.len();
    for i in 0..n {
        let (a, b) = (l.p[i], l.p[(i + 1) % n]);
        if (a.y > q.y) != (b.y > q.y) && q.x < a.x + (b.x - a.x) * (q.y - a.y) / (b.y - a.y) {
            c = !c;
        }
        let long = max(dist2(a, b), 1.0e-9);
        let t = limit(((q.x - a.x) * (b.x - a.x) + (q.y - a.y) * (b.y - a.y)) / (long * long), 0.0, 1.0);
        near = min(near, dist2(q, p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t))));
    }
    if c { 0.0 } else { near }
}

/// Measures the finished walls against the lot and the district.
fn measure(m: &mut Model, l: &Lot, d: &District, wide: usize, p: &Plan, at: V2, upto: usize, top: f64, homes: usize, land: f64) {
    m.close();
    let base = d.base[wide] * FT;
    let (mut out, mut front, mut step, mut rear) = (0.0, 1.0e9, 1.0e9, -1.0e9);
    let mut foot = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    for e in m.elems[upto..].iter() {
        if e.kind != Kind::Wall && e.kind != Kind::CurtainWall && e.kind != Kind::Slab {
            continue;
        }
        for r in e.ranges.iter() {
            let b = &m.bufs[r.mat].pos;
            for v in r.start..r.start + r.count {
                let q = p2(b[v * 3] as f64 + at.x, b[v * 3 + 1] as f64 + at.y);
                let z = b[v * 3 + 2] as f64;
                out = max(out, outside(l, q));
                front = min(front, q.y);
                rear = max(rear, q.y);
                foot = [min(foot[0], q.x), min(foot[1], q.y), max(foot[2], q.x), max(foot[3], q.y)];
                // A guard may stand 4 feet above the highest front wall.
                if z > base + 4.0 * FT {
                    step = min(step, q.y);
                }
            }
        }
    }
    // Trims and sills may reach 0.2 m past the walls.
    m.check("zone.lot", out, 0.25, true);
    m.check("zone.far", p.stack.area / land, d.far[wide], true);
    let front = max(0.0, front + 0.2);
    if d.front > 0.0 {
        m.check("zone.front", front, d.front * FT - 0.05, false);
    }
    if p.way != Way::Tower {
        m.check("zone.height", top, d.top[wide] * FT, true);
        if step < 1.0e8 {
            m.check("zone.setback", step + 0.2, p.stack.step + p.seat.y0 - 0.05, false);
        }
        if d.homes == 0 && d.front == 0.0 {
            m.check("zone.wall", front, if wide == 1 { 8.0 } else { 10.0 } * FT, true);
        }
        m.check("zone.cover", (p.seat.x1 - p.seat.x0) * (p.seat.y1 - p.seat.y0) / land, d.cover, true);
    } else {
        m.check("zone.cover", (foot[2] - foot[0]) * (foot[3] - foot[1]) / land, 0.8, true);
    }
    m.check("zone.rear", p.seat.rear - max(0.0, rear - p.seat.y1 - 0.2), 10.0 * FT, false);
    for i in 0..2 {
        if p.seat.gap[i] > 0.0 {
            m.check("zone.side", p.seat.gap[i], 5.0 * FT, false);
        }
    }
    if homes > 0 {
        m.check("zone.homes", homes as f64, allowed(d, wide, land), true);
    }
    if p.way == Way::Through && d.homes == 0 {
        m.check("exit.one", (p.seat.x1 - p.seat.x0) * (p.seat.y1 - p.seat.y0), 185.8, true);
        m.check("exit.one.storeys", p.stack.floors as f64, 6.0, true);
    }
    m.fact("Lot", format!("{} m2 in {}", land as i64, l.name.replace('|', "/")));
    m.fact("Rules of", format!("{} on a {} street", d.id, ["narrow", "wide"][wide]));
    m.fact("Floor area ratio", format!("{} of {}", two(p.stack.area / land), two(d.far[wide])));
    m.fact("New building", format!("{}, {} storeys", ["House", "Flats around one stair", "Flats along a corridor", "Tower"][match p.way { Way::House => 0, Way::Through => 1, Way::Corridor => 2, Way::Tower => 3 }], p.stack.floors));
    if homes > 0 {
        m.fact("Homes", format!("{}", homes));
    }
}

/// Lots of common sizes, for a request without one.
fn sample(rng: &mut Rng) -> String {
    let id = ["R6B", "R7A", "R8B", "R5B", "R3-2", "R2", "R10", "R8", "R4", "R6A", "R7X", "R9A"][rng.below(12)];
    let w = [7.62, 7.62, 12.2, 15.24, 22.86, 30.48, 45.0][if id.len() == 2 && id != "R8" { 2 + rng.below(3) } else { rng.below(7) }];
    let s = [18.3, 30.5][rng.below(2)];
    let mut t = format!("{}~0_0_{}_{}_0_0_{}_30.48_0_0_30.48_0", id, s, w, w);
    for k in [-4, -3, -2, -1, 1, 2, 3, 4] {
        let x = if k < 0 { k as f64 * 7.62 } else { w + (k - 1) as f64 * 7.62 };
        t.push_str(&format!("/{}*0.55~{}_0_{}_{}_0_0_{}_30.48_0_{}_30.48_0", 2 + rng.below(4), x, s, x + 7.62, x + 7.62, x));
    }
    t
}

pub fn build(m: &mut Model, parts: &str, rng: &mut Rng) -> f64 {
    let mut lots = read(parts);
    if lots.is_empty() {
        lots = read(&sample(rng));
    }
    let good = settle(&mut lots);
    let land = area(&lots[0].p);
    let (mut lo, mut hi) = (p2(1.0e9, 1.0e9), p2(-1.0e9, -1.0e9));
    for q in lots[0].p.iter() {
        lo = p2(min(lo.x, q.x), min(lo.y, q.y));
        hi = p2(max(hi.x, q.x), max(hi.y, q.y));
    }
    let at = p2((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
    m.place(0.0, 0.0, 0.0, 0.0);
    if m.lod == 0 {
        m.leaves = 420;
    }
    let l = &lots[0];
    let mut fit: Option<(u64, f64, f64)> = None;
    let plan = if !good {
        Err("No side of the lot faces a street")
    } else {
        match district(&l.name) {
            None => Err("Dwellings are not allowed in this district, or its rules are not in the engine"),
            Some(d) => {
                let wide = if l.w[0] >= 22.8 { 1 } else { 0 };
                // A tower that never fits gives way to a lower building.
                let mut p = choose(l, d, wide, land, true);
                let is_tower = match &p { Ok(q) => q.way == Way::Tower, Err(_) => false };
                if is_tower {
                    if let Ok(q) = &p {
                        fit = try_towers(l, q, at, rng);
                    }
                    if fit.is_none() {
                        p = choose(l, d, wide, land, false);
                    }
                }
                p.map(|p| (p, d, wide))
            }
        }
    };
    m.close();
    let upto = m.elems.len();
    let mut top = 0.0;
    match &plan {
        Ok((p, d, wide)) => {
            let s = p.seat;
            m.base = Frame { x: s.x0 - at.x, y: s.y0 - at.y, z: 0.0, c: 1.0, s: 0.0 };
            let mut homes = 0;
            let (w, deep) = (s.x1 - s.x0, s.y1 - s.y0);
            m.tint = rng.range(-60.0, 60.0) as i8;
            if p.way == Way::Tower {
                m.base.x += w / 2.0;
                m.base.y += deep / 2.0;
                let (seed, k, reach) = fit.unwrap_or((1, 30.0, 14.0));
                top = planned::made(m, &tower_wish(p.stack.floors, k, reach), &mut Rng::new(seed));
            } else if p.way == Way::House {
                m.base.x += w / 2.0;
                m.base.y += deep / 2.0;
                let mut st = planned::invent(None, 4.9, 0.0, rng);
                st.cover = Cover::Flat;
                st.balcony = 0;
                st.frame = false;
                planned::house(m, &st, w - 0.5, deep - 0.5, p.stack.floors, rng);
                top = 0.35 + 2.95 * p.stack.floors as f64 + 0.3;
                homes = 1;
            } else {
                let mut st = planned::invent(None, 7.5, 0.0, rng);
                st.cover = Cover::Flat;
                st.balcony = 0;
                st.frame = false;
                st.ratio = max(st.ratio, 0.58);
                st.sill = min(st.sill, 0.55);
                st.head = max(st.head, 2.4);
                let r = raise(m, &st, p, rng);
                top = r.0;
                homes = r.1;
            }
            m.tint = 0;
            m.storey = 0;
            m.base = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 };
            m.place(0.0, 0.0, 0.0, 0.0);
            if p.way == Way::Through || p.way == Way::Corridor {
                follow(m, l, &s, at, upto);
            }
            measure(m, l, d, *wide, p, at, upto, top, homes, land);
            // Gardens in front and behind, with a tree for each 60 square metres.
            m.el(Kind::Terrain, "garden");
            let (x0, x1) = (s.x0 - at.x, s.x1 - at.x);
            let yard = [x0 + 0.1, s.y1 - at.y + 0.1, x1 - 0.1, s.y1 - at.y + s.rear - 0.15];
            if yard[3] - yard[1] > 1.0 {
                m.cube(Mat::Grass, yard[0], yard[1], -0.15, yard[2], yard[3], 0.02);
                m.cube(Mat::Paving, yard[0], yard[1], -0.15, yard[2], min(yard[1] + 2.4, yard[3]), 0.04);
                let k = limit((yard[2] - yard[0]) * (yard[3] - yard[1]) / 60.0 + 0.7, 1.0, 9.0) as usize;
                for i in 0..k {
                    let x = lerp(yard[0], yard[2], (i as f64 + 0.5) / k as f64);
                    m.tree(x, lerp(yard[1], yard[3], 0.68), 0.0, rng.range(4.5, 7.5), 0, rng);
                }
                m.el(Kind::Railing, "garden fence");
                m.cube(Mat::Timber, yard[0], yard[3], 0.0, yard[2], yard[3] + 0.08, 1.8);
            }
            if s.y0 > 1.0 {
                m.el(Kind::Terrain, "front garden");
                m.cube(Mat::Grass, x0, 0.05 - at.y, -0.15, x1, s.y0 - at.y - 0.3, 0.01);
                m.cube(Mat::Paving, x0 + 0.2, 0.0 - at.y, -0.15, x0 + 1.5, s.y0 - at.y, 0.03);
                m.shrub([x0 + 2.0, 0.3 - at.y, x1 - 0.3, 0.9 - at.y], 0.0, 0.8, 0.4, None, rng);
            }
        }
        Err(why) => {
            m.fact("Lot", format!("{} m2 in {}", land as i64, l.name.replace('|', "/")));
            m.fact("Not built", why.to_string());
            m.el(Kind::Terrain, "open lot");
            m.cube(Mat::Grass, -3.0, -3.0, -0.15, 3.0, 3.0, 0.01);
            for _ in 0..3 {
                m.tree(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), 0.0, rng.range(5.0, 8.0), 0, rng);
            }
        }
    }
    block(m, &lots, at, rng);
    let r = max(hi.x - lo.x, hi.y - lo.y) / 2.0;
    m.focus = Some([-r - 4.0, -r - 9.0, 0.0, r + 4.0, r + 4.0, max(top, 9.0)]);
    m.fact("Source of the rules", "New York City Zoning Resolution, 2024 text; special districts, parking, shops, bonuses and structure are left out".to_string());
    top
}
