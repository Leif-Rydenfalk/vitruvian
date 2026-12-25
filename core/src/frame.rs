//! The structure library. Every generator asks this BEFORE it places
//! anything, and where the answer is no, the PLAN changes: a shorter span, a
//! pier, a thicker wall, another roof. The check is never changed to suit
//! the drawing.
//!
//! Ask with one of the functions below. Each gives back either a `Build`,
//! which is a buildable assembly with real members in it, its depth, its
//! weight, the sideways push it makes and the bearing it needs, or a `Why`,
//! which says what fails, by how much, against what limit, from what source,
//! and what the plan would have to become instead.
//!
//! ```ignore
//! match frame::roof(&frame::RoofAsk { span: 9.0, pitch: 45.0, ..new }) {
//!     Ok(b) => { frame::raise(m, &b, a, c, z); wall_ask.thrust = b.thrust; }
//!     Err(w) => { // the hall is too wide: put an arcade down the middle
//!     }
//! }
//! ```
//!
//! The workshops:
//! * `sizing.rs`   what things are made of and how a piece is checked
//! * `stonework.rs` walls, openings, castle walls, round towers, arches,
//!   vaults, domes, stone stairs, chimneys, retaining walls
//! * `woodwork.rs` floors, trimmers, principal beams, roof carpentry of
//!   every span, tower roofs, glulam arches
//! * `steelwork.rs` concrete slabs, beams, columns, walls and cores, steel
//!   beams and columns, composite floors, long span trusses, cantilevers
//! * `groundwork.rs` footings, stepped footings, rafts, piles, and whether
//!   the building has a lateral system at all
//!
//! # What this library does NOT cover
//!
//! It is a first sizing for a design study. It does not replace a structural
//! engineer, and these are the things it knows nothing about:
//!
//! * fire, and anything that follows from it: cover to steel, charring of
//!   timber, the strength of anything hot
//! * the detailing of reinforcement: laps, anchorage, bar spacing, cover
//!   beyond a flat allowance, punching shear at a flat slab column head
//! * connections in steel, of any kind
//! * joints in timber, except the pegged mortice and tenon and plain bearing
//! * lateral torsional buckling of a beam whose top nothing holds
//! * second order effects: the extra moment a leaning building makes in its
//!   own columns
//! * progressive collapse, blast, impact, and what happens when one member
//!   is taken away
//! * fatigue, vibration, and whether a floor feels lively underfoot
//! * settlement, consolidation, heave, groundwater, slopes that slide
//! * any dynamic analysis of an earthquake: only the equivalent lateral
//!   force method is here, which is not enough for an irregular building
//! * creep and shrinkage beyond the flat long term factors in the codes
//! * durability, damp, frost, the weather, and time
//! * temperature, and the movement joints a long building needs
//! * the national annex of any one country
//! * buildability: whether a crane reaches, whether the piece fits on a
//!   lorry, and whether anybody still knows how to cut the joint
//!
//! Where a value is remembered rather than read from the standard, the
//! source line says so and the word "estimated" appears in it. Nothing in
//! here is invented and then given a clause number.
//!
//! The rest of this file is the older part of the library: it designs the
//! columns of a building from the roof down, so that nothing stands on
//! nothing.
//!
//! A column that stands on an upper storey goes on to the ground. Where the
//! storey below is narrower it leans in, where it meets the core it ends on
//! the wall of the core, and where two come close they join. A storey that is
//! wider than the one above gets new columns, along its edge first and then
//! wherever a floor would span too far.

pub use crate::groundwork::*;
pub use crate::sizing::*;
pub use crate::steelwork::*;
pub use crate::stonework::*;
pub use crate::woodwork::*;

use crate::math::*;
use crate::model::*;

/// One storey, as the frame sees it.
pub struct Plate {
    pub edge: Vec<V2>,
    /// Cores and walls that carry, as rectangles.
    pub hold: Vec<[f64; 4]>,
    /// Stairs and halls where no column may stand.
    pub shun: Vec<[f64; 4]>,
    /// Places where a column must stand, whatever the edge does there.
    pub must: Vec<V2>,
    pub z: f64,
    pub h: f64,
}

/// A column through one storey, with all it carries in kN.
pub struct Stick {
    pub foot: V2,
    pub head: V2,
    pub load: f64,
    /// It ends on a wall, or in the foot of its neighbour.
    ends: bool,
}

/// How a frame is laid out.
pub struct Grid {
    /// Between columns along the edge.
    pub step: f64,
    /// From any point of the floor to a support.
    pub reach: f64,
    /// From the edge of the floor to a column.
    pub inset: f64,
    /// Load of a floor in kN per m2, with its factors.
    pub load: f64,
    /// Load of one storey of the outside wall in kN per m, if it stands on
    /// the floors and steps back with them.
    pub skin: f64,
}

fn size_of(v: f64) -> f64 {
    if v < 0.0 {
        -v
    } else {
        v
    }
}

fn inside(e: &Vec<V2>, p: V2) -> bool {
    let mut odd = false;
    let n = e.len();
    for i in 0..n {
        let (a, b) = (e[i], e[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

/// From a point to the nearest edge.
fn margin(e: &Vec<V2>, p: V2) -> f64 {
    let mut best = 1.0e9;
    let n = e.len();
    for i in 0..n {
        let (a, b) = (e[i], e[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
        best = min(best, dist2(p, p2(a.x + dx * t, a.y + dy * t)));
    }
    best
}

fn within(r: &[f64; 4], p: V2, more: f64) -> bool {
    p.x > r[0] - more && p.x < r[2] + more && p.y > r[1] - more && p.y < r[3] + more
}

/// The nearest point on the outline of a rectangle, moved out by `more`.
fn rim(r: &[f64; 4], p: V2, more: f64) -> V2 {
    let r = [r[0] - more, r[1] - more, r[2] + more, r[3] + more];
    let q = p2(limit(p.x, r[0], r[2]), limit(p.y, r[1], r[3]));
    let gaps = [q.x - r[0], q.y - r[1], r[2] - q.x, r[3] - q.y];
    let mut k = 0;
    for i in 1..4 {
        if gaps[i] < gaps[k] {
            k = i;
        }
    }
    match k {
        0 => p2(r[0], q.y),
        1 => p2(q.x, r[1]),
        2 => p2(r[2], q.y),
        _ => p2(q.x, r[3]),
    }
}

fn away(r: &[f64; 4], p: V2) -> f64 {
    dist2(p, p2(limit(p.x, r[0], r[2]), limit(p.y, r[1], r[3])))
}

fn mid(e: &Plate) -> V2 {
    if let Some(r) = e.hold.first() {
        return p2((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    }
    let mut c = p2(0.0, 0.0);
    for p in e.edge.iter() {
        c = p2(c.x + p.x / e.edge.len() as f64, c.y + p.y / e.edge.len() as f64);
    }
    c
}

/// Whether a column may stand at `p` on storey `f`: clear of the edge there,
/// and near enough to the storeys below to reach them with half a metre of
/// lean for each metre of height.
fn fits(floors: &Vec<Plate>, f: usize, p: V2, inset: f64) -> bool {
    let mut give = 0.0;
    for j in 0..9 {
        if j > f {
            break;
        }
        let e = &floors[f - j];
        if j > 0 {
            give += 0.5 * e.h;
        }
        let d = margin(&e.edge, p);
        let d = if inside(&e.edge, p) { d } else { -d };
        if d + give < inset - 0.01 {
            return false;
        }
    }
    true
}

/// The nearest point where a column may stand.
fn drawn(floors: &Vec<Plate>, f: usize, p: V2, inset: f64) -> V2 {
    if fits(floors, f, p, inset) {
        return p;
    }
    let c = mid(&floors[f]);
    let from = angle(c.y - p.y, c.x - p.x);
    for i in 1..70 {
        let r = 0.3 * i as f64;
        // Towards the middle first, and then to both sides of that way.
        for k in 0..12 {
            let a = from + TAU / 12.0 * (if k % 2 == 0 { k / 2 } else { 11 - k / 2 }) as f64;
            let q = p2(p.x + r * cos(a), p.y + r * sin(a));
            if fits(floors, f, q, inset) {
                return q;
            }
        }
    }
    c
}

/// Points along the edge, a step apart. A plan with few corners is walked side
/// by side, so its columns answer to its sides.
fn walk(e: &Vec<V2>, step: f64) -> Vec<V2> {
    let n = e.len();
    let mut out = Vec::new();
    if n <= 12 {
        for i in 0..n {
            let (a, b) = (e[i], e[(i + 1) % n]);
            let k = max(1.0, ceil(dist2(a, b) / step - 0.2)) as usize;
            for q in 0..k {
                let t = (q as f64 + 0.5) / k as f64;
                out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
            }
        }
        return out;
    }
    let mut around = 0.0;
    for i in 0..n {
        around += dist2(e[i], e[(i + 1) % n]);
    }
    let gap = around / max(3.0, ceil(around / step));
    let mut left = gap / 2.0;
    for i in 0..n {
        let (a, b) = (e[i], e[(i + 1) % n]);
        let l = dist2(a, b);
        while left < l {
            let t = left / l;
            out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
            left += gap;
        }
        left -= l;
    }
    out
}

fn area(e: &Vec<V2>) -> f64 {
    let mut a = 0.0;
    for i in 0..e.len() {
        let (p, q) = (e[i], e[(i + 1) % e.len()]);
        a += (p.x * q.y - q.x * p.y) / 2.0;
    }
    if a < 0.0 {
        -a
    } else {
        a
    }
}

/// The columns of every storey, for storeys given from the ground up.
pub fn frame(floors: &Vec<Plate>, g: &Grid) -> Vec<Vec<Stick>> {
    let mut all: Vec<Vec<Stick>> = Vec::new();
    let mut down: Vec<(V2, f64)> = Vec::new();
    // What the core carries by itself, with its own walls.
    let mut core = 0.0;
    let mut skin = 0.0;
    for f in (0..floors.len()).rev() {
        let e = &floors[f];
        let mut row: Vec<Stick> = Vec::new();
        // Where the core moves over, columns pass beside the old one and the
        // new one, because no wall runs on through the floor.
        let mut past: Vec<[f64; 4]> = Vec::new();
        // They begin to lean storeys above, so that they need not lean far.
        let mut ease = 0.0;
        for g in (1..f + 1).rev() {
            for (i, r) in floors[g].hold.iter().enumerate() {
                if let Some(o) = floors[g - 1].hold.get(i) {
                    if max(size_of(o[0] - r[0]), size_of(o[1] - r[1])) > 0.25 {
                        let q = [min(o[0], r[0]) + ease, min(o[1], r[1]) + ease, max(o[2], r[2]) - ease, max(o[3], r[3]) - ease];
                        if q[2] > q[0] && q[3] > q[1] {
                            past.push(q);
                        }
                    }
                }
            }
            ease += 0.45 * floors[g].h;
            if f - g > 8 {
                break;
            }
        }
        // An outside wall that steps back comes down on the columns behind it.
        if g.skin > 0.0 && f + 1 < floors.len() {
            let o = &floors[f + 1].edge;
            if area(o) < 0.98 * area(&e.edge) {
                let mut around = 0.0;
                for i in 0..o.len() {
                    around += dist2(o[i], o[(i + 1) % o.len()]);
                }
                let near: Vec<usize> = (0..down.len()).filter(|i| margin(o, down[*i].0) < g.inset + 0.4).collect();
                for i in near.iter() {
                    down[*i].1 += skin * around / near.len() as f64 * 1.4;
                }
                skin = 0.0;
            }
        }
        skin += g.skin;
        for (head, load) in down.iter() {
            let mut foot = drawn(floors, f, *head, g.inset);
            let mut ends = false;
            for r in e.shun.iter() {
                if within(r, foot, 0.5) {
                    foot = rim(r, foot, 0.55);
                }
            }
            for r in past.iter() {
                if within(r, foot, 0.5) {
                    foot = rim(r, foot, 0.6);
                }
            }
            for r in e.hold.iter() {
                if within(r, foot, 0.5) {
                    foot = rim(r, foot, 0.0);
                    ends = true;
                }
            }
            if !ends {
                for q in row.iter_mut() {
                    if !ends && !q.ends && dist2(q.foot, foot) < 2.6 {
                        q.load += *load;
                        foot = q.foot;
                        ends = true;
                    }
                }
            }
            row.push(Stick { foot, head: *head, load: *load, ends });
        }
        let mut want: Vec<(V2, f64, f64)> = Vec::new();
        // A core that has moved since the storey below stands on columns.
        if f + 1 < floors.len() {
            for r in floors[f + 1].hold.iter() {
                let around = 2.0 * (r[2] - r[0] + r[3] - r[1]);
                let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
                for i in 0..4 {
                    let (a, b) = (c[i], c[(i + 1) % 4]);
                    let k = max(1.0, ceil(dist2(a, b) / 4.5)) as usize;
                    for q in 0..k {
                        let t = q as f64 / k as f64;
                        want.push((p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)), 0.6, core * 1.3 * dist2(a, b) / k as f64 / around));
                    }
                }
            }
        }
        for p in e.must.iter() {
            if !row.iter().any(|q| dist2(q.foot, *p) < 2.6) && !e.shun.iter().any(|r| within(r, *p, 0.5)) {
                row.push(Stick { foot: *p, head: *p, load: 0.0, ends: false });
            }
        }
        // Sharp corners reach out furthest.
        let n = e.edge.len();
        for i in 0..n {
            let (a, b, c) = (e.edge[(i + n - 1) % n], e.edge[i], e.edge[(i + 1) % n]);
            let turn = ((b.x - a.x) * (c.x - b.x) + (b.y - a.y) * (c.y - b.y)) / max(dist2(a, b) * dist2(b, c), 1e-9);
            if turn < 0.64 {
                want.push((drawn(floors, f, b, g.inset), 2.4, 0.0));
            }
        }
        for p in walk(&e.edge, g.step) {
            want.push((drawn(floors, f, p, g.inset), g.step * 0.62, 0.0));
        }
        for (p, gap, load) in want {
            // Behind a heavy wall that steps back, columns stand near the core too.
            let clear = if g.skin > 0.0 { min(gap, 2.0) } else { gap };
            // One that carries a core stands right under its wall.
            let free = (load > 0.0 || !past.iter().any(|r| within(r, p, 0.5))) && !e.hold.iter().any(|r| away(r, p) < clear) && !e.shun.iter().any(|r| within(r, p, 0.5)) && inside(&e.edge, p);
            if free && !row.iter().any(|q| dist2(q.foot, p) < gap) {
                row.push(Stick { foot: p, head: p, load, ends: false });
            }
        }
        // Then the points that are still too far from any support.
        let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
        for p in e.edge.iter() {
            b = [min(b[0], p.x), min(b[1], p.y), max(b[2], p.x), max(b[3], p.y)];
        }
        let mut far: Vec<(V2, f64)> = Vec::new();
        let (nx, ny) = (ceil((b[2] - b[0]) / 1.8) as usize, ceil((b[3] - b[1]) / 1.8) as usize);
        for i in 0..nx {
            for j in 0..ny {
                let p = p2(b[0] + 1.8 * (i as f64 + 0.5), b[1] + 1.8 * (j as f64 + 0.5));
                if e.hold.iter().any(|r| within(r, p, 0.6)) || past.iter().any(|r| within(r, p, 0.6)) || e.shun.iter().any(|r| within(r, p, 0.6)) {
                    continue;
                }
                if !fits(floors, f, p, g.inset) {
                    continue;
                }
                let mut k = 1.0e9;
                for r in e.hold.iter() {
                    k = min(k, away(r, p));
                }
                for q in row.iter() {
                    k = min(k, dist2(q.foot, p));
                }
                far.push((p, k));
            }
        }
        for _ in 0..500 {
            let mut best = (0, g.reach);
            for (i, q) in far.iter().enumerate() {
                if q.1 > best.1 {
                    best = (i, q.1);
                }
            }
            if best.1 <= g.reach {
                break;
            }
            let p = far[best.0].0;
            row.push(Stick { foot: p, head: p, load: 0.0, ends: false });
            for q in far.iter_mut() {
                q.1 = min(q.1, dist2(q.0, p));
            }
        }
        // Every column takes an even share, and the core what is near to it.
        let mut floor = area(&e.edge);
        let mut takers = row.len() as f64;
        let mut walls = 0.0;
        for r in e.hold.iter() {
            floor -= (r[2] - r[0]) * (r[3] - r[1]);
            walls += (r[2] - r[0] + r[3] - r[1]) * 2.0;
            takers += (r[2] - r[0] + r[3] - r[1]) * 2.0 / g.step;
        }
        let each = max(floor, 0.0) / max(takers, 1.0) * g.load * 1.4;
        core += each * walls / g.step + walls * e.h * 0.4 * 29.0 * 1.5;
        down.clear();
        for q in row.iter_mut() {
            q.load += each;
            if q.ends {
                core += q.load;
            } else {
                down.push((q.foot, q.load));
            }
        }
        all.push(row);
    }
    all.reverse();
    all
}

/// Builds the columns of one storey. `slab` is the depth they stop short of
/// the floor above.
pub fn raise(m: &mut Model, mat: Mat, row: &Vec<Stick>, z: f64, h: f64, slab: f64, tall: bool) {
    if row.is_empty() {
        return;
    }
    let t = (h - slab) / h;
    for q in row.iter() {
        // Each is an element of its own, so that a model for engineers has it.
        m.el(Kind::Column, "column");
        let mut side = crate::bones::side_for(q.load, tall);
        let at = m.world(q.foot);
        for k in m.thick.iter() {
            if k.0 == m.storey && dist2(k.1, at) < 0.5 {
                side = max(side, k.2);
            }
        }
        m.bar(mat, p3(q.foot.x, q.foot.y, z), p3(lerp(q.foot.x, q.head.x, t), lerp(q.foot.y, q.head.y, t), z + h - slab), side, side);
    }
}
