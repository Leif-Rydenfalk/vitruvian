//! What a castle building holds: a passage behind its door, a newel stair at
//! the end of that passage, and rooms on both sides on every floor, each with
//! a purpose, a door, and the things that purpose needs.
//!
//! The plan is drawn from the clear rectangle inside walls that `keep` has
//! already raised, on a stream of random numbers of its own, so the outside
//! of a castle does not change when its rooms do.
//!
//! Where the purposes come from:
//! - hall, buttery, pantry and kitchen beside the passage behind the door:
//!   "castle.hall" in the rule table (Wikipedia, Great hall; Great Dixter and
//!   Penshurst Place).
//! - stores at the foot of a great tower, the way in one floor up, cross
//!   walls: "castle.keep.wall" in the rule table, estimated from memory.
//! - every other list below, and the order in which ranges get their use:
//!   ours. No survey was read.
//!
//! Not covered: round towers, gatehouses, and the domed, tiered and timber
//! main buildings. They still record no rooms.

use crate::furnish::{furnish, Look, Room};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::deck;

/// What a building of the castle is for.
#[derive(Clone, Copy, PartialEq)]
pub enum Use {
    /// A great tower: stores below, the hall on the entrance floor.
    Tower,
    /// The hall range or the palace of the lord.
    Hall,
    /// A house of state of the renaissance and later.
    State,
    /// A range against the wall, which takes what the castle still lacks.
    Range,
    /// One room for worship.
    Chapel,
}

/// One floor: the openings of its south, east, north and west walls, given
/// along each wall from its left end as seen from outside.
pub struct Floor {
    pub z: f64,
    pub h: f64,
    pub lit: [Vec<Open>; 4],
}

pub struct Shell {
    /// The clear floor inside the walls.
    pub r: [f64; 4],
    /// The corners the openings are measured from: the middle of the walls.
    pub c: [f64; 4],
    pub floors: Vec<Floor>,
    pub wall: Mat,
    pub trim: Mat,
    /// The door from open air: its storey, where it stands along the south
    /// wall, and its width.
    pub door: (usize, f64, f64),
    /// The middle of a second stair along the south wall, if the house has
    /// one. The service passage behind it has its own door in the north wall.
    pub back: Option<f64>,
}

const TOWER: [&[&str]; 4] = [
    &["store", "wine cellar", "armoury", "treasury", "dungeon", "buttery"],
    &["great hall", "castle kitchen", "guard room", "medieval pantry", "buttery", "store"],
    &["solar", "chapel", "bedchamber", "study", "library", "wardrobe"],
    &["bedchamber", "dormitory", "armoury", "guard room", "bedchamber", "store"],
];
const HALL: [&[&str]; 4] = [
    &["great hall", "castle kitchen", "buttery", "medieval pantry", "store", "guard room"],
    &["solar", "bedchamber", "chapel", "study", "wardrobe", "bedchamber"],
    &["bedchamber", "library", "bedchamber", "nursery", "bedchamber", "store"],
    &["dormitory", "store", "bedchamber", "workshop", "store", "store"],
];
const STATE: [&[&str]; 4] = [
    &["reception hall", "dining room", "castle kitchen", "library", "pantry", "guard room"],
    &["drawing room", "main bedroom", "music room", "study", "chapel", "wardrobe"],
    &["main bedroom", "library", "bedroom", "study", "bedroom", "wardrobe"],
    &["dormitory", "bedroom", "store", "laundry", "bedroom", "store"],
];
/// Ranges: what stands on the ground floor, then what lies above it. The
/// first range takes the first line, and so on, so that a castle has a
/// kitchen before it has a second barrack.
const RANGES: [[&[&str]; 2]; 6] = [
    [&["castle kitchen", "medieval pantry", "buttery", "store"], &["dormitory", "chamber", "store", "chamber"]],
    [&["byre", "store", "workshop", "store"], &["store", "dormitory", "chamber", "store"]],
    [&["guard room", "armoury", "refectory", "store"], &["dormitory", "chamber", "armoury", "dormitory"]],
    [&["workshop", "store", "workshop", "laundry"], &["chamber", "workshop", "chamber", "store"]],
    [&["refectory", "infirmary", "store", "laundry"], &["bedchamber", "chamber", "scriptorium", "study"]],
    [&["store", "wine cellar", "workshop", "treasury"], &["bedchamber", "solar", "study", "wardrobe"]],
];

const PASS: f64 = 1.4;
const PART: f64 = 0.4;
const CELL: f64 = 2.8;

fn lived(name: &str) -> bool {
    !matches!(name, "store" | "wine cellar" | "armoury" | "treasury" | "dungeon" | "buttery" | "medieval pantry" | "pantry" | "wardrobe" | "byre" | "guard room" | "laundry" | "workshop")
}

/// Which line of `RANGES` this range takes.
fn turn_for(m: &Model, own: &mut Rng) -> usize {
    for (i, r) in RANGES.iter().enumerate() {
        let lead = r[0][0];
        if !m.spaces.iter().any(|s| s.name == lead) {
            return i;
        }
    }
    own.below(RANGES.len())
}

/// Where a wall across the building meets the fewest windows, near `want`.
fn between(s: &Shell, want: f64, slack: f64) -> f64 {
    let mut best = (1.0e18, want);
    let n = (slack / 0.1) as i32;
    for i in -n..n + 1 {
        let x = want + i as f64 * 0.1;
        let mut cost = max(x - want, want - x);
        for f in s.floors.iter() {
            for o in f.lit[0].iter().map(|o| (s.c[0] + o.u, o.w)).chain(f.lit[2].iter().map(|o| (s.c[2] - o.u, o.w))) {
                let into = o.1 / 2.0 + PART / 2.0 - max(x - o.0, o.0 - x);
                if into > 0.0 {
                    cost += 10.0 * into;
                }
            }
        }
        if cost < best.0 {
            best = (cost, x);
        }
    }
    best.1
}

struct Cell {
    r: [f64; 4],
    f: usize,
    name: &'static str,
    id: usize,
    ways: Vec<(bool, f64, f64, f64)>,
    /// The column counted from the passage, the side, and the row.
    at: (usize, usize, usize),
}

/// Windows that open into a room, as `Room::glazed` takes them, and the
/// glass they let light through.
fn lights(s: &Shell, f: &Floor, r: &[f64; 4]) -> (Vec<(bool, f64, f64, f64, f64, f64)>, f64) {
    let mut out = Vec::new();
    let mut glass = 0.0;
    for side in 0..4 {
        let up = side == 1 || side == 3;
        let edge = [s.r[1], s.r[2], s.r[3], s.r[0]][side];
        let mine = [r[1], r[2], r[3], r[0]][side];
        if max(edge - mine, mine - edge) > 0.01 {
            continue;
        }
        for o in f.lit[side].iter() {
            if o.fill == Fill::Door {
                continue;
            }
            let mid = match side { 0 => s.c[0] + o.u, 1 => s.c[1] + o.u, 2 => s.c[2] - o.u, _ => s.c[3] - o.u };
            let (a, b) = if up { (r[1], r[3]) } else { (r[0], r[2]) };
            let w = min(b, mid + o.w / 2.0) - max(a, mid - o.w / 2.0);
            if w < 0.05 {
                continue;
            }
            glass += w * (o.head - o.sill);
            if mid > a && mid < b {
                out.push((up, edge, mid, w, o.sill, o.head));
            }
        }
    }
    (out, glass)
}

/// Lays out and furnishes the inside. Returns the hole that the stair needs
/// in every floor above the first, for whoever draws the floors.
pub fn stair_hole(r: &[f64; 4], door: f64, floors: usize) -> Vec<[f64; 4]> {
    if floors < 2 {
        return Vec::new();
    }
    let x = if wide(r, door) { door } else { r[2] - CELL / 2.0 };
    vec![[x - 1.27, r[3] - CELL / 2.0 - 1.27, x + 1.27, r[3] - CELL / 2.0 + 1.27]]
}

/// Where a great house has its second stair: between two rooms of its smaller
/// side, clear of towers on the corners. A floor for more than 49 people needs
/// two ways out, and the first stair ends in the hall, so this one leads
/// through a passage of its own to a door in the north wall.
pub fn service(s: &Shell, use_: Use) -> Option<f64> {
    let (r, dx) = (s.r, s.door.1);
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    // A hall this large holds more than 49 people above the ground.
    let least = match use_ { Use::State => 700.0, Use::Hall => 850.0, _ => return None };
    if s.floors.len() < 3 || !wide(&r, dx) || w * d < least {
        return None;
    }
    let half = CELL / 2.0 + PART;
    // The tall palace has a stair tower against its back, west of the middle.
    let east = if use_ == Use::Hall { r[2] - dx > dx - r[0] - 0.01 } else { dx - r[0] > r[2] - dx };
    let side = if east { 1.0 } else { -1.0 };
    // A tower on the corner takes up to a third of the half width.
    let far = w * 0.32 - half;
    let near = PASS + PART + 3.0 + half;
    if far < near {
        return None;
    }
    let want = dx + side * (near + far) / 2.0;
    let x = between(s, want - half + PART / 2.0, min(1.0, (far - near) / 2.0));
    Some(x + half - PART / 2.0)
}

/// The holes for both stairs.
pub fn holes(r: &[f64; 4], door: f64, floors: usize, back: Option<f64>) -> Vec<[f64; 4]> {
    let mut out = stair_hole(r, door, floors);
    if let Some(x) = back {
        let y = r[1] + CELL / 2.0;
        out.push([x - 1.27, y - 1.27, x + 1.27, y + 1.27]);
    }
    out
}

/// True where there is room for a passage with rooms on both sides.
fn wide(r: &[f64; 4], door: f64) -> bool {
    door - r[0] > PASS + PART + 2.4 && r[2] - door > PASS + PART + 2.4 && r[3] - r[1] > CELL + PART + 1.5
}

/// The same shell, held back where a building that stands already has rooms in
/// it. Wings run into the main building; its wall is the end of their rooms.
/// Only the sides without a door or a stair give way.
fn clear_of(m: &Model, s: &Shell) -> Shell {
    let mut r = s.r;
    let mut floors: Vec<Floor> = s.floors.iter().map(|f| Floor { z: f.z, h: f.h, lit: f.lit.clone() }).collect();
    let up = m.base.z + m.frame.z;
    let (o, a, b) = (m.world(p2(0.0, 0.0)), m.world(p2(1.0, 0.0)), m.world(p2(0.0, 1.0)));
    let (a, b) = (p2(a.x - o.x, a.y - o.y), p2(b.x - o.x, b.y - o.y));
    for q in m.spaces.iter() {
        if !floors.iter().any(|f| up + f.z < q.level + q.height - 0.1 && q.level < up + f.z + f.h - 0.1) {
            continue;
        }
        let mut t = [1.0e18f64, 1.0e18, -1.0e18, -1.0e18];
        for c in q.corners.iter() {
            let c = p2(c.x - o.x, c.y - o.y);
            let (x, y) = (c.x * a.x + c.y * a.y, c.x * b.x + c.y * b.y);
            t = [min(t[0], x), min(t[1], y), max(t[2], x), max(t[3], y)];
        }
        if t[3] < r[1] + 0.05 || t[1] > r[3] - 0.05 {
            continue;
        }
        // 0.9 m is the thickness of the wall between, and against it stands
        // one of our own, since the other building may be the shorter one.
        let (west, east) = (t[2] - r[0], r[2] - t[0]);
        if west > 0.01 && west < 2.5 && west < east {
            r[0] = t[2] + 0.9 + PART;
            floors.iter_mut().for_each(|f| f.lit[3].clear());
        } else if east > 0.01 && east < 2.5 && east < west && wide(&s.r, s.door.1) {
            r[2] = t[0] - 0.9 - PART;
            floors.iter_mut().for_each(|f| f.lit[1].clear());
        }
    }
    // The second stair keeps its place if there is still a room beside it.
    let half = CELL / 2.0 + PART + 2.0;
    let kept = s.back.map_or(true, |x| (r[0] <= s.r[0] || x - half >= r[0]) && (r[2] >= s.r[2] || x + half <= r[2]));
    if !kept || (wide(&s.r, s.door.1) && !wide(&r, s.door.1)) {
        // The stair would have to move, and the holes for it are cut.
        return Shell { r: s.r, c: s.c, floors: s.floors.iter().map(|f| Floor { z: f.z, h: f.h, lit: f.lit.clone() }).collect(), wall: s.wall, trim: s.trim, door: s.door, back: s.back };
    }
    Shell { r, c: s.c, floors, wall: s.wall, trim: s.trim, door: s.door, back: s.back }
}

/// How far in from the face of the room the front door hangs, in a wall so
/// deep: towards the outside, but never too far from the room it opens.
fn doorway(deep: f64) -> f64 {
    limit(max(deep / 2.0, deep - 0.45), 0.1, 0.88)
}

pub fn lodge(m: &mut Model, s: &Shell, use_: Use, look: Look, worth: f64) {
    if m.bare || m.lod > 0 || s.floors.is_empty() {
        return;
    }
    let full = s.r;
    let s = &clear_of(m, s);
    let r = s.r;
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 3.0 || d < 3.0 {
        return;
    }
    let was = m.storey;
    let spot = m.world(p2(r[0], r[1]));
    let own = &mut Rng::new(((spot.x * 64.0) as i64 as u64) ^ (((spot.y * 64.0) as i64 as u64) << 20) ^ 0x10D6E);
    let line = turn_for(m, own);
    let n = s.floors.len();
    if m.storeys.is_empty() && use_ != Use::Range && use_ != Use::Chapel {
        // The main building gives the castle its storeys.
        let up = m.base.z + m.frame.z;
        for f in 0..n {
            let next = if f + 1 < n { s.floors[f + 1].z - s.floors[f].z } else { s.floors[f].h };
            m.storeys.push(Storey { level: up + s.floors[f].z, height: next });
        }
    }
    for (side, x) in [(0, r[0] - PART / 2.0), (2, r[2] + PART / 2.0)] {
        if r[side] != full[side] {
            for (f, fl) in s.floors.iter().enumerate() {
                m.storey = f as i32;
                m.stand_on(fl.z);
                m.wall(Kind::Partition, s.wall, p2(x, r[1]), p2(x, r[3]), fl.z, fl.h - 0.02, PART, &[]);
            }
        }
    }
    let (at, dx, dw) = s.door;
    let split = use_ != Use::Chapel && wide(&r, dx);
    let mut cells: Vec<Cell> = Vec::new();
    let mut stairs: Vec<usize> = Vec::new();
    let mut backs: Vec<usize> = Vec::new();
    // Columns on each side of the passage and rows from front to back.
    let rows = if split { max(1.0, ceil(d / 9.5)) as usize } else { 1 };
    let mut cols: [Vec<(f64, f64)>; 2] = [Vec::new(), Vec::new()];
    let big = match s.back {
        Some(x) => if x > dx { 0 } else { 1 },
        None => if dx - r[0] > r[2] - dx { 0 } else { 1 },
    };
    // Between which two columns of the smaller side the second stair stands.
    let mut gap = 0;
    if split {
        let fill = |a: f64, b: f64| -> Vec<(f64, f64)> {
            // No wider than a floor of joists reaches; a house of state has the
            // money for wider rooms.
            let k = max(1.0, ceil((b - a + PART) / if use_ == Use::State { 7.0 } else { 5.4 })) as usize;
            let mut cuts = vec![a - PART / 2.0];
            for i in 1..k {
                cuts.push(between(s, lerp(a, b, i as f64 / k as f64), 0.5));
            }
            cuts.push(b + PART / 2.0);
            (0..k).map(|i| (cuts[i] + PART / 2.0, cuts[i + 1] - PART / 2.0)).collect()
        };
        for side in 0..2 {
            let (a, b) = if side == 0 { (r[0], dx - PASS - PART) } else { (dx + PASS + PART, r[2]) };
            let mut parts = match s.back {
                Some(x) if side != big => vec![fill(a, x - CELL / 2.0 - PART), fill(x + CELL / 2.0 + PART, b)],
                _ => vec![fill(a, b)],
            };
            if side == 0 {
                parts.reverse();
                for p in parts.iter_mut() {
                    p.reverse();
                }
            }
            if parts.len() > 1 {
                gap = parts[0].len();
            }
            for p in parts.iter() {
                cols[side].extend(p.iter().cloned());
            }
        }
    }
    let row = |j: usize| -> (f64, f64) {
        let step = (d + PART) / rows as f64;
        (r[1] + j as f64 * step, r[1] + (j + 1) as f64 * step - PART)
    };
    // The hall takes the whole of the larger side of its floor. The walls of
    // the rooms above it are timber, since no stone wall stands below them.
    let span = {
        let c = &cols[big];
        if c.is_empty() { (r[0], r[2]) } else { (min(c[0].0, c[c.len() - 1].0), max(c[0].1, c[c.len() - 1].1)) }
    };
    // Where the ground floor has slits only, the hall goes up to the first
    // floor with daylight enough for it, over an undercroft of stores, as in
    // a first-floor hall. Where no floor has enough it stays, and the rule
    // for daylight says so.
    let usual = match use_ { Use::Tower => 1, Use::Hall | Use::State => 0, _ => 99 };
    let mut open_from: usize = usual;
    for f in usual..n {
        // The attic is no place for the hall unless it is all there is.
        if f > usual && f + 1 == n && n > 2 {
            break;
        }
        let q = if (span.1 - span.0) * d < 260.0 { [span.0, r[1], span.1, r[3]] } else {
            // Too large a side for one room: the best of its rooms counts.
            let mut best = [span.0, r[1], span.1, r[3]];
            let mut most = -1.0;
            for c in cols[big].iter() {
                for j in 0..rows {
                    let y = row(j);
                    let t = [c.0, y.0, c.1, y.1];
                    let share = lights(s, &s.floors[f], &t).1 / ((t[2] - t[0]) * (t[3] - t[1]));
                    if share > most {
                        most = share;
                        best = t;
                    }
                }
            }
            best
        };
        if lights(s, &s.floors[f], &q).1 > (q[2] - q[0]) * (q[3] - q[1]) * 0.081 {
            open_from = f;
            break;
        }
    }
    let up = if usual < 99 { open_from - usual } else { 0 };
    let whole = |f: usize, side: usize| -> bool {
        let c = &cols[side];
        if c.is_empty() || side != big || f != open_from {
            return false;
        }
        let across = max(c[0].1, c[c.len() - 1].1) - min(c[0].0, c[c.len() - 1].0);
        across * d < 260.0
    };
    for f in 0..n {
        let fl = &s.floors[f];
        m.storey = f as i32;
        m.stand_on(fl.z);
        let first = cells.len();
        if split {
            for side in 0..2 {
                if whole(f, side) {
                    let c = &cols[side];
                    let (a, b) = (min(c[0].0, c[c.len() - 1].0), max(c[0].1, c[c.len() - 1].1));
                    cells.push(Cell { r: [a, r[1], b, r[3]], f, name: "", id: 0, ways: Vec::new(), at: (0, side, 0) });
                    continue;
                }
                for (i, c) in cols[side].iter().enumerate() {
                    for j in 0..rows {
                        let y = row(j);
                        cells.push(Cell { r: [c.0, y.0, c.1, y.1], f, name: "", id: 0, ways: Vec::new(), at: (i, side, j) });
                    }
                }
            }
        } else {
            cells.push(Cell { r, f, name: "", id: 0, ways: Vec::new(), at: (0, 0, 0) });
        }
        // The first purpose of the floor goes to the largest room with enough
        // daylight, and to none where the walls let in too little. After
        // that the rooms take the list by size, and what people live in is
        // passed over where the wall lets in too little light: a store or a
        // pantry goes there, as in any house with thick walls.
        let list: &[&str] = match use_ {
            Use::Tower | Use::Hall | Use::State if f < open_from => TOWER[0],
            Use::Tower => TOWER[if f + 1 == n && f - up > 1 { 3 } else { min((f - up) as f64, 2.0) as usize }],
            Use::Hall => HALL[min((f - up) as f64, 3.0) as usize],
            Use::State => STATE[min((f - up) as f64, 3.0) as usize],
            Use::Range => RANGES[line][min(f as f64, 1.0) as usize],
            Use::Chapel => &["chapel"],
        };
        let size = |c: &Cell| (c.r[2] - c.r[0]) * (c.r[3] - c.r[1]);
        let fit = |c: &Cell| {
            let side = min(c.r[2] - c.r[0], c.r[3] - c.r[1]);
            side > 2.14 && size(c) > 6.6 && lights(s, fl, &c.r).1 > size(c) * 0.081
        };
        let mut order: Vec<usize> = (first..cells.len()).collect();
        // Sorted by hand, because the dialect sorts no floats.
        for a in 1..order.len() {
            let mut b = a;
            while b > 0 && size(&cells[order[b]]) > size(&cells[order[b - 1]]) + 1e-6 {
                order.swap(b - 1, b);
                b -= 1;
            }
        }
        let mut lead = 0;
        for (x, i) in order.iter().enumerate() {
            if fit(&cells[*i]) {
                lead = x;
                break;
            }
        }
        let i = order.remove(lead);
        order.insert(0, i);
        let mut used = vec![0usize; list.len()];
        for (x, i) in order.iter().enumerate() {
            let light = x == 0 && use_ == Use::Chapel || fit(&cells[*i]);
            // The purpose used least so far, the earliest on the list first.
            let mut best = (usize::MAX, 0);
            for (y, name) in list.iter().enumerate() {
                if (light || !lived(name)) && used[y] < best.0 {
                    best = (used[y], y);
                }
            }
            cells[*i].name = if best.0 == usize::MAX { "store" } else { list[best.1] };
            if best.0 < usize::MAX {
                used[best.1] += 1;
            }
        }
        for c in cells[first..].iter_mut() {
            let q = c.r;
            c.id = m.space(c.name, q[0], q[1], q[2], q[3], fl.h, if lived(c.name) { 18.58 } else { 27.9 }, lived(c.name));
        }
        if !split {
            let id = cells[first].id;
            if f > 0 {
                let low = cells[first - 1].id;
                m.link(low, id, r[2] - CELL / 2.0, r[3] - CELL / 2.0, 0.9);
            }
            if f == at {
                m.link(id, OUTSIDE, dx, r[1] - doorway(r[1] - s.c[1]), dw);
                cells[first].ways.push((false, r[1], dx, dw));
            }
            continue;
        }
        // The passage and the stair at its end.
        let back = if n > 1 { r[3] - CELL - PART } else { r[3] };
        let pass = m.space(if use_ == Use::Hall && f == at { "screens passage" } else if f == at { "hall" } else { "landing" }, dx - PASS, r[1], dx + PASS, back, fl.h, 0.0, false);
        m.spaces[pass].glazing = lights(s, fl, &[dx - PASS, r[1], dx + PASS, back]).1;
        if f == at {
            let deep = r[1] - s.c[1];
            m.link(pass, OUTSIDE, dx, r[1] - doorway(deep), dw);
        }
        let high = fl.h - 0.02;
        if n > 1 {
            // Walled in stone with a door on every floor, and its foot a few
            // steps from the front door, it is a way out of the upper floors.
            // Ours: the building code lets some of the stairs end in a
            // lobby (IBC 1028.2, from memory and not looked up).
            let st = m.space("newel stair", dx - PASS, back + PART, dx + PASS, r[3], fl.h, 0.0, false);
            m.spaces[st].exit = true;
            let y = back + PART / 2.0;
            m.wall(Kind::Partition, s.wall, p2(dx - PASS, y), p2(dx + PASS, y), fl.z, high, PART, &[door(PASS, 0.95, 2.1)]);
            m.link(pass, st, dx, y, 0.95);
            if let Some(low) = stairs.last() {
                m.link(*low, st, dx, r[3] - CELL / 2.0, 0.95);
            }
            stairs.push(st);
        }
        for side in 0..2 {
            let one = whole(f, side);
            // The wall along the passage, with a door into every row.
            let x = if side == 0 { dx - PASS - PART / 2.0 } else { dx + PASS + PART / 2.0 };
            let mut o = Vec::new();
            for j in 0..if one { 1 } else { rows } {
                let y = if one { (r[1], r[3]) } else { row(j) };
                let top = min(y.1, back) - 0.65;
                if top < y.0 + 0.65 {
                    continue;
                }
                let v = limit((y.0 + y.1) / 2.0, y.0 + 0.65, top);
                let dw = if one { 1.4 } else { 1.0 };
                o.push(door(v - r[1], dw, 2.15));
                for c in cells[first..].iter_mut() {
                    if c.at == (0, side, j) {
                        m.link(pass, c.id, x, v, dw);
                        c.ways.push((true, if side == 0 { c.r[2] } else { c.r[0] }, v, dw));
                    }
                }
            }
            m.wall(Kind::Partition, s.wall, p2(x, r[1]), p2(x, r[3]), fl.z, high, PART, &o);
            if one {
                continue;
            }
            let (stuff, thick) = if side == big && f > open_from { (Mat::DarkTimber, 0.2) } else { (s.wall, PART) };
            // Walls across, with a door in every row from room to room.
            for i in 1..cols[side].len() {
                let (a, b) = (cols[side][i - 1], cols[side][i]);
                if let (Some(mid), true) = (s.back, side != big && i == gap) {
                    // The second stair to the south and its passage north of
                    // it, with a door from every room on either side.
                    let (x0, x1, y0) = (mid - CELL / 2.0, mid + CELL / 2.0, r[1] + CELL);
                    let way = m.space("service passage", x0, y0 + PART, x1, r[3], fl.h, 0.0, false);
                    m.spaces[way].glazing = lights(s, fl, &[x0, y0 + PART, x1, r[3]]).1;
                    let st = m.space("service stair", x0, r[1], x1, y0, fl.h, 0.0, false);
                    m.spaces[st].exit = true;
                    m.wall(Kind::Partition, s.wall, p2(x0, y0 + PART / 2.0), p2(x1, y0 + PART / 2.0), fl.z, high, PART, &[door(CELL / 2.0, 0.95, 2.1)]);
                    m.link(way, st, mid, y0 + PART / 2.0, 0.95);
                    if let Some(low) = backs.last() {
                        m.link(*low, st, mid, r[1] + CELL / 2.0, 0.95);
                    }
                    backs.push(st);
                    if f == 0 {
                        m.link(way, OUTSIDE, mid, r[3] + 0.45, 1.1);
                    }
                    for (x, near) in [(x0 - PART / 2.0, side == 1), (x1 + PART / 2.0, side == 0)] {
                        let col = if near { i - 1 } else { i };
                        let mut o = Vec::new();
                        for j in 0..rows {
                            let y = row(j);
                            let v = max(lerp(y.0, y.1, 0.3), y0 + PART + 0.65);
                            if v > y.1 - 0.65 {
                                continue;
                            }
                            o.push(door(v - r[1], 0.95, 2.1));
                            for c in cells[first..].iter_mut() {
                                if c.at == (col, side, j) {
                                    m.link(way, c.id, x, v, 0.95);
                                    let edge = if max(c.r[0] - x, x - c.r[0]) < PART { c.r[0] } else { c.r[2] };
                                    c.ways.push((true, edge, v, 0.95));
                                }
                            }
                        }
                        m.wall(Kind::Partition, s.wall, p2(x, r[1]), p2(x, r[3]), fl.z, high, PART, &o);
                    }
                    continue;
                }
                let x = if side == 0 { (a.0 + b.1) / 2.0 } else { (a.1 + b.0) / 2.0 };
                let mut o = Vec::new();
                for j in 0..rows {
                    let y = row(j);
                    let v = lerp(y.0, y.1, 0.3);
                    o.push(door(v - r[1], 0.95, 2.1));
                    let near = cells[first..].iter().find(|c| c.at == (i - 1, side, j)).map(|c| c.id);
                    let far = cells[first..].iter().find(|c| c.at == (i, side, j)).map(|c| c.id);
                    if let (Some(p), Some(q)) = (near, far) {
                        m.link(p, q, x, v, 0.95);
                    }
                    for c in cells[first..].iter_mut() {
                        if c.at == (i - 1, side, j) || c.at == (i, side, j) {
                            let edge = if max(c.r[0] - x, x - c.r[0]) < PART { c.r[0] } else { c.r[2] };
                            c.ways.push((true, edge, v, 0.95));
                        }
                    }
                }
                m.wall(Kind::Partition, stuff, p2(x, r[1]), p2(x, r[3]), fl.z, high, thick, &o);
            }
            // Spine walls between the rows.
            for j in 1..rows {
                let y = row(j).0 - PART / 2.0;
                for c in cols[side].iter() {
                    m.wall(Kind::Partition, stuff, p2(c.0, y), p2(c.1, y), fl.z, high, thick, &[]);
                }
            }
        }
    }
    // A floor of joists goes the short way over a room.
    for c in cells.iter() {
        if c.f + 1 < n {
            // The bound is the one the rule table gives; the piers halve it.
            m.check("castle.joist.span", min(c.r[2] - c.r[0], c.r[3] - c.r[1]) / (aisles(&c.r) + 1) as f64, 8.0, true);
        }
    }
    if n > 1 {
        let x = if split { dx } else { r[2] - CELL / 2.0 };
        climb(m, s, p2(x, r[3] - CELL / 2.0), -PI / 2.0);
        if let (Some(x), true) = (s.back, split) {
            climb(m, s, p2(x, r[1] + CELL / 2.0), PI / 2.0);
        }
    }
    for c in cells.iter() {
        let fl = &s.floors[c.f];
        m.storey = c.f as i32;
        m.stand_on(fl.z);
        let e = 0.01;
        let q = c.r;
        let out = [q[1] < r[1] + e, q[2] > r[2] - e, q[3] > r[3] - e, q[0] < r[0] + e];
        let (wins, glass) = lights(s, fl, &q);
        m.spaces[c.id].glazing = glass;
        let mut room = Room::new(q, fl.z, fl.h - 0.015, out, c.ways.clone(), look).worth(worth).glazed(wins);
        if !split && n > 1 {
            room.bar_off([r[2] - CELL - 0.2, r[3] - CELL - 0.7, r[2], r[3]]);
        }
        // A wide door needs more floor before it than the room keeps free.
        for (up, pos, mid, w) in c.ways.iter() {
            if *w > 1.0 {
                let (g, e) = (0.45 + w / 2.0, w / 2.0 + 0.05);
                room.bar_off(if *up { [pos - g, mid - e, pos + g, mid + e] } else { [mid - e, pos - g, mid + e, pos + g] });
            }
        }
        if c.f + 1 < n {
            // Under the walls of the floor above, where the hall takes a side.
            let mut under = Vec::new();
            if split && whole(c.f, c.at.1) {
                let v = &cols[c.at.1];
                for i in 1..v.len() {
                    under.push(if c.at.1 == 0 { (v[i].1 + v[i - 1].0) / 2.0 } else { (v[i - 1].1 + v[i].0) / 2.0 });
                }
            }
            arcade(m, s, &mut room, &q, &under, fl.z, fl.h);
        }
        // Columns that the last calculation added stand here too.
        let (o, u, v) = (m.world(p2(0.0, 0.0)), m.world(p2(1.0, 0.0)), m.world(p2(0.0, 1.0)));
        for p in m.props.clone() {
            let (x, y) = (p.1.x - o.x, p.1.y - o.y);
            let at = p2(x * (u.x - o.x) + y * (u.y - o.y), x * (v.x - o.x) + y * (v.y - o.y));
            if p.0 == c.f as i32 && at.x > q[0] && at.x < q[2] && at.y > q[1] && at.y < q[3] {
                room.pier([at.x - 0.36, at.y - 0.36, at.x + 0.36, at.y + 0.36]);
            }
        }
        room.drapes = use_ == Use::State || matches!(c.name, "solar" | "bedchamber" | "chamber");
        furnish(m, c.name, &mut room, own);
    }
    m.storey = was;
}

/// How many rows of piers carry the floor above a room: a bay of joists is
/// about 5 m.
fn aisles(r: &[f64; 4]) -> usize {
    max(0.0, ceil((min(r[2] - r[0], r[3] - r[1]) - 0.3) / 5.2) - 1.0) as usize
}

/// Rows of stone piers down the length of a wide room, each under a beam, as
/// in an aisled hall. An odd number of bays leaves the middle free.
///
/// `under` holds the walls of the floor above that cross the room from front
/// to back, by their place along the front. The rows stand below them.
fn arcade(m: &mut Model, s: &Shell, room: &mut Room, r: &[f64; 4], under: &Vec<f64>, z: f64, h: f64) {
    let rows = if under.is_empty() { aisles(r) } else { under.len() };
    let along_x = under.is_empty() && r[2] - r[0] >= r[3] - r[1];
    let (long, wide) = if along_x { (r[2] - r[0], r[3] - r[1]) } else { (r[3] - r[1], r[2] - r[0]) };
    let at = |u: f64, v: f64| if along_x { p2(r[0] + u, r[1] + v) } else { p2(r[0] + v, r[1] + u) };
    let bays = 2 * max(1.0, (long / 9.0 + 0.2).floor()) as usize + 1;
    for i in 1..rows + 1 {
        let v = if under.is_empty() { wide * i as f64 / (rows + 1) as f64 } else { under[i - 1] - r[0] };
        m.el(Kind::Beam, "arcade beam");
        let (a, b) = (at(0.0, v - 0.16), at(long, v + 0.16));
        m.cube(Mat::DarkTimber, a.x, a.y, z + h - 0.36, b.x, b.y, z + h);
        for j in 1..bays {
            let p = at(long * j as f64 / bays as f64, v);
            m.el(Kind::Column, "arcade pier");
            m.bar(s.trim, p3(p.x, p.y, z), p3(p.x, p.y, z + h - 0.36), 0.5, 0.5);
            m.el(Kind::Ornament, "pier base and cap");
            for (a, b) in [(z, z + 0.24), (z + h - 0.6, z + h - 0.36)] {
                m.cube(s.trim, p.x - 0.34, p.y - 0.34, a, p.x + 0.34, p.y + 0.34, b);
            }
            room.pier([p.x - 0.36, p.y - 0.36, p.x + 0.36, p.y + 0.36]);
        }
    }
}

/// One newel stair from the first floor to the last. Every floor is a whole
/// number of turns above the one below, so each landing faces the door.
/// `face` is the way to the doors at its head and foot.
fn climb(m: &mut Model, s: &Shell, at: V2, face: f64) {
    let r = 1.25;
    m.storey = 0;
    m.check("castle.newel", 2.0 * r, 2.6, true);
    m.el(Kind::Stair, "newel stair of the house");
    let last = s.floors.len() - 1;
    m.drum(s.trim, at.x, at.y, 0.13, s.floors[0].z, s.floors[last].z, 8);
    for f in 0..last {
        let (z0, z1) = (s.floors[f].z, s.floors[f + 1].z);
        let (n, rise) = crate::rules::risers(z1 - z0, 0.2);
        let turns = max(1.0, (n as f64 / 15.0 + 0.5).floor());
        let step = turns * TAU / n as f64;
        // The step at the level of each floor faces the door.
        for i in 1..n + 1 {
            let a = face - i as f64 * step;
            let z = z0 + i as f64 * rise;
            let (p, q) = (a - step * 0.55, a + step * 0.55);
            let c = [p2(at.x + 0.1 * cos(p), at.y + 0.1 * sin(p)), p2(at.x + r * cos(p), at.y + r * sin(p)), p2(at.x + r * cos(q), at.y + r * sin(q)), p2(at.x + 0.1 * cos(q), at.y + 0.1 * sin(q))];
            let lo = max(z0, z - rise - 0.03);
            m.hexa(s.trim, [p3(c[0].x, c[0].y, lo), p3(c[1].x, c[1].y, lo), p3(c[2].x, c[2].y, lo), p3(c[3].x, c[3].y, lo),
                p3(c[0].x, c[0].y, z), p3(c[1].x, c[1].y, z), p3(c[2].x, c[2].y, z), p3(c[3].x, c[3].y, z)]);
        }
    }
}

/// The floors of a building, with the hole its stair goes through.
pub fn floor(m: &mut Model, mat: Mat, r: [f64; 4], z0: f64, z1: f64, hole: &[[f64; 4]]) {
    deck(m, mat, r, z0, z1, hole);
}
