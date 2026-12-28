//! Buildings that merge whole traditions. The host is a tower from the search
//! in `tower`, with its core, lifts, stairs and rooms on every floor. Its
//! walls change language as they rise: Roman arcades under Gothic glass under
//! pagoda eaves. A temple, a citadel or a villa may take the top storeys. Any
//! other type that the engine builds can be planted on the roof, on a deck
//! in the sky or at the foot, so that everything mixes with everything.

use crate::catalogue;
use crate::city;
use crate::compose;
use crate::dwell;
use crate::folk;
use crate::grammar::{Grammar, Move};
use crate::historic::{merlons, round_tower};
use crate::home;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::moves;
use crate::planned;
use crate::shell::bush;
use crate::tower::{self, Gene};

const FEET: &[Move] = &[
    ("colosseum-foot", "Colosseum around the foot", 2), ("castle-foot", "Castle walls, gatehouse and moat", 2), ("temple-foot", "Marble peristyle on steps", 1),
    ("villa-foot", "Terraces with pools", 1), ("ziggurat-foot", "Planted ziggurat", 1), ("cloister-foot", "Arcaded cloister", 1),
    ("glass-foot", "Glass podium", 0), ("open-foot", "Open plaza", 0),
];
const TONGUES: usize = 14;
const LOW: &[Move] = &[
    ("low-glass", "Glass below", 0), ("low-roman", "Roman arcades below", 1), ("low-greek", "Marble colonnades below", 1), ("low-castle", "Castle walls below", 1),
    ("low-gothic", "Gothic buttresses below", 1), ("low-moorish", "Moorish lattices below", 1), ("low-palazzo", "Palazzo below", 0), ("low-deco", "Art deco piers below", 0),
    ("low-timber", "Timber frame below", 1), ("low-pagoda", "Pagoda eaves below", 2), ("low-villa", "Villa terraces below", 1), ("low-brutal", "Concrete frames below", 1),
    ("low-planted", "Planted shelves below", 1), ("low-wave", "Waving fins below", 1),
];
const MID: &[Move] = &[
    ("mid-glass", "Glass in the middle", 0), ("mid-roman", "Roman arcades in the middle", 1), ("mid-greek", "Marble colonnades in the middle", 1), ("mid-castle", "Castle walls in the middle", 1),
    ("mid-gothic", "Gothic buttresses in the middle", 1), ("mid-moorish", "Moorish lattices in the middle", 1), ("mid-palazzo", "Palazzo in the middle", 0), ("mid-deco", "Art deco piers in the middle", 0),
    ("mid-timber", "Timber frame in the middle", 1), ("mid-pagoda", "Pagoda eaves in the middle", 2), ("mid-villa", "Villa terraces in the middle", 1), ("mid-brutal", "Concrete frames in the middle", 1),
    ("mid-planted", "Planted shelves in the middle", 1), ("mid-wave", "Waving fins in the middle", 1),
];
const TOP: &[Move] = &[
    ("top-glass", "Glass above", 0), ("top-roman", "Roman arcades above", 1), ("top-greek", "Marble colonnades above", 1), ("top-castle", "Castle walls above", 1),
    ("top-gothic", "Gothic buttresses above", 1), ("top-moorish", "Moorish lattices above", 1), ("top-palazzo", "Palazzo above", 0), ("top-deco", "Art deco piers above", 0),
    ("top-timber", "Timber frame above", 1), ("top-pagoda", "Pagoda eaves above", 2), ("top-villa", "Villa terraces above", 1), ("top-brutal", "Concrete frames above", 1),
    ("top-planted", "Planted shelves above", 1), ("top-wave", "Waving fins above", 1),
];
const JOINTS: &[Move] = &[
    ("plain-joint", "A cornice where they meet", 0), ("sky-stoa", "Stoa in the sky", 1), ("battlement-joint", "Battlements and turrets where they meet", 1), ("sky-pools", "Pools in the sky", 1),
    ("sky-villas", "Villas hung from the tower", 2), ("arena-joint", "Arcaded ring in the sky", 2), ("eaves-joint", "Three great eaves", 1), ("grove-joint", "Grove in the sky", 1),
];
const HEADS: &[Move] = &[
    ("own-head", "The tower's own top", 0), ("temple-head", "Greek temple on top", 2), ("citadel-head", "Citadel on top", 2), ("dome-head", "Colonnade and dome on top", 1), ("arena-head", "Arena and pool on top", 2),
    ("villa-head", "Villa with a pool on top", 1), ("pagoda-head", "Pagoda on top", 2), ("gothic-head", "Gothic spires on top", 2), ("ziggurat-head", "Planted steps on top", 1),
];
const COMPANY: &[Move] = &[
    ("no-company", "Alone", 0), ("villas-company", "Villas with pools around it", 1), ("keep-company", "Castle keeps on a viaduct", 1), ("temples-company", "Temples on both sides", 1),
    ("twin-company", "A second tower, joined", 2), ("avenue-company", "Avenue of columns and an arch", 1), ("pagodas-company", "Pagodas on both sides", 1), ("domes-company", "Pavilions under domes", 1),
];
const GROUNDS: &[Move] = &[("mirror-pool", "Long mirror pool", 0), ("cascade", "Cascade of pools", 1), ("clipped-parterre", "Parterre with clipped hedges", 0), ("cypress-walk", "Cypress walk", 0), ("lagoon-court", "Lagoon with a causeway", 1)];
const CLOTH: &[Move] = &[
    ("marble-gold", "White marble and gold", 0), ("sand-bronze", "Limestone and bronze", 0), ("granite-steel", "Granite and steel", 0), ("chalk-black", "White walls and black metal", 0),
    ("brick-copper", "Brick and bronze", 0), ("grey-stone", "Grey stone and slate", 0), ("raw-gold", "Concrete and gold", 0), ("red-gold", "Red lacquer and gold", 1),
];

pub const GRAMMAR: Grammar = Grammar {
    id: "fusion", name: "Fusion",
    families: &[("Foot", FEET), ("Lower walls", LOW), ("Middle walls", MID), ("Upper walls", TOP), ("Where they meet", JOINTS), ("Top", HEADS), ("Company", COMPANY), ("Grounds", GROUNDS), ("Cloth", CLOTH)],
};

/// What one tower wears.
#[derive(Clone, Copy)]
pub struct Wear {
    tongue: [usize; 3],
    /// The floors where the walls change, and where the top begins.
    ends: [usize; 3],
    joint: usize,
    head: usize,
    cloth: usize,
    turn: f64,
    /// Bays are wider on groups of many floors, which are seen from afar.
    step: f64,
    seed: u64,
}

struct Cloth {
    stone: Mat,
    trim: Mat,
    metal: Mat,
    roof: Mat,
}

fn cloth(i: usize) -> Cloth {
    let (stone, trim, metal, roof) = [
        (Mat::Marble, Mat::Marble, Mat::Gold, Mat::ClayTile), (Mat::Limestone, Mat::Limestone, Mat::Bronze, Mat::ClayTile),
        (Mat::Granite, Mat::Limestone, Mat::Steel, Mat::Slate), (Mat::Whitewash, Mat::Whitewash, Mat::DarkMetal, Mat::Slate),
        (Mat::Brick, Mat::Limestone, Mat::Bronze, Mat::Slate), (Mat::Stone, Mat::Limestone, Mat::DarkMetal, Mat::Slate),
        (Mat::Concrete, Mat::Whitewash, Mat::Gold, Mat::Slate), (Mat::RedPaint, Mat::Limestone, Mat::Gold, Mat::GlazedTile),
    ][i % 8];
    Cloth { stone, trim, metal, roof }
}

/// What reads well together. Everything can be asked for all the same.
fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    let mut modern = 0;
    for i in 1..4 {
        if [0, 13].contains(&p[i]) {
            modern += 1;
        }
    }
    // One stretch of plain modern wall lets the others speak.
    s += [-2.0, 3.0, 0.5, -5.0][modern];
    for (a, b) in [(1, 2), (2, 3)] {
        if p[a] == p[b] {
            s -= 1.5;
        }
    }
    // Heavy walls stand below light ones.
    if [3, 11].contains(&p[3]) && [0, 13].contains(&p[1]) {
        s -= 1.0;
    }
    s += match (p[0], p[1]) {
        (0, 1) | (0, 2) | (1, 3) | (2, 2) | (2, 6) | (3, 10) | (4, 12) | (5, 4) | (5, 5) => 1.5,
        _ => 0.0,
    };
    s += match (p[3], p[5]) {
        (3, 2) | (9, 6) | (4, 7) | (2, 1) | (2, 3) | (1, 4) | (10, 5) | (12, 8) => 1.0,
        _ => 0.0,
    };
    if p[5] == 0 {
        s -= 1.5;
    }
    if p[0] == 7 {
        s -= 1.5;
    }
    s
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

fn dice(a: usize, b: usize, seed: u64) -> f64 {
    Rng::new(seed ^ (a as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ (b as u64).wrapping_mul(0xc2b2ae3d27d4eb4f)).unit()
}

/// The points of a floor's edge that its walls stand between: every corner,
/// and even steps from one corner to the next.
fn bays(p: &Vec<V2>, step: f64) -> Vec<V2> {
    let n = p.len();
    let mut marks = Vec::new();
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let (u, v) = (along(a, b), along(b, c));
        if u.dx * v.dx + u.dy * v.dy < 0.86 && u.l > 0.02 && v.l > 0.02 {
            marks.push(i);
        }
    }
    if marks.len() < 2 {
        marks = vec![0, n / 2];
    }
    let mut out = Vec::new();
    for k in 0..marks.len() {
        let (from, to) = (marks[k], marks[(k + 1) % marks.len()]);
        let count = (to + n - from) % n;
        let count = if count == 0 { n } else { count };
        let mut long = 0.0;
        for i in 0..count {
            long += dist2(p[(from + i) % n], p[(from + i + 1) % n]);
        }
        let parts = max(1.0, (long / step + 0.5).floor()) as usize;
        let mut walked = 0.0;
        let mut at = 0;
        for q in 0..parts {
            let want = long * q as f64 / parts as f64;
            while at + 1 < count && walked + dist2(p[(from + at) % n], p[(from + at + 1) % n]) < want {
                walked += dist2(p[(from + at) % n], p[(from + at + 1) % n]);
                at += 1;
            }
            let (a, b) = (p[(from + at) % n], p[(from + at + 1) % n]);
            let t = limit((want - walked) / max(dist2(a, b), 1e-9), 0.0, 1.0);
            out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
        }
    }
    out
}

fn boxed(x: f64, y: f64) -> Vec<V2> {
    vec![p2(-x, -y), p2(x, -y), p2(x, y), p2(-x, y)]
}

/// Half size of the building on top, on its floor `c` counted from its foot.
fn head_size(g: &Gene, w: &Wear, c: usize) -> V2 {
    let least = p2(g.core.x + 1.25, g.core.y + 1.25);
    let q = tower::within(&g.plate(w.ends[2] as f64, w.ends[2], true), g.core);
    let k = match w.head {
        2 => 0.86,
        6 | 8 => 1.0 - 0.13 * c as f64,
        5 => 0.9,
        7 => 0.88,
        _ => 0.97,
    };
    p2(max(least.x, q.x * k), max(least.y, q.y * k))
}

/// The edge of a floor at a level, from the core of floor `f`. The storeys of
/// the top have an outline of their own.
pub fn plate(g: &Gene, level: f64, f: usize) -> Vec<V2> {
    if let Some(w) = &g.wear {
        let at = level as usize;
        if at >= w.ends[2] && f + 1 >= w.ends[2] && at < g.floors && w.head != 4 {
            let q = head_size(g, w, at - w.ends[2]);
            let round = max(root(g.core.x * g.core.x + g.core.y * g.core.y) + 1.0, min(q.x, q.y));
            let mut out = Vec::new();
            for a in g.angles.iter() {
                let (c, s) = (cos(*a), sin(*a));
                let r = if w.head == 3 { round } else { 1.0 / max(size_of(c) / q.x, size_of(s) / q.y) };
                out.push(p2(r * c, r * s));
            }
            return out;
        }
    }
    g.plate(level, f, false)
}

/// A flat ring that sticks out from an edge.
fn shelf(m: &mut Model, mat: Mat, p: &Vec<V2>, from: f64, to: f64, z0: f64, z1: f64) {
    let n = p.len();
    let out = tower::outward(p);
    let e = |i: usize, d: f64, z: f64| p3(p[i].x + out[i].x * d, p[i].y + out[i].y * d, z);
    for i in 0..n {
        let j = (i + 1) % n;
        m.quad(mat, e(i, to, z0), e(j, to, z0), e(j, to, z1), e(i, to, z1));
        m.quad(mat, e(i, from, z1), e(i, to, z1), e(j, to, z1), e(j, from, z1));
        m.quad(mat, e(i, to, z0), e(i, from, z0), e(j, from, z0), e(j, to, z0));
        if from > 0.05 {
            m.quad(mat, e(j, from, z0), e(i, from, z0), e(i, from, z1), e(j, from, z1));
        }
    }
}

fn spread(p: &Vec<V2>, d: f64) -> Vec<V2> {
    let out = tower::outward(p);
    let mut q = Vec::new();
    for i in 0..p.len() {
        q.push(p2(p[i].x + out[i].x * d, p[i].y + out[i].y * d));
    }
    q
}

/// A glass guard along an edge.
fn guard(m: &mut Model, p: &Vec<V2>, d: f64, z: f64) {
    m.el(Kind::Railing, "guard");
    m.check("guard.height", 1.1, 1.067, false);
    let q = spread(p, d);
    for i in 0..q.len() {
        let l = along(q[i], q[(i + 1) % q.len()]);
        m.block(Mat::Glass, &l, 0.0, l.l, -0.012, 0.012, z, z + 1.06);
        m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.03, 0.03, z + 1.06, z + 1.1);
    }
}

/// A column as detailed as its distance from the eye asks for.
fn column(m: &mut Model, mat: Mat, x: f64, y: f64, z: f64, h: f64, d: f64, order: u8, near: bool) {
    let was = m.lod;
    if !near {
        m.lod = 1;
    }
    m.column(mat, x, y, z, h, d, order);
    // It is hung on the floors, storey by storey, and carries nothing.
    m.rename("facade column");
    m.lod = was;
}

/// How many storeys one order of a language spans.
fn group(tongue: usize) -> usize {
    [1, 2, 3, 1, 3, 1, 1, 1, 1, 2, 1, 1, 1, 1][tongue % TONGUES]
}

/// The walls of a floor, if they are not the tower's own.
pub fn wear(m: &mut Model, g: &Gene, lo: &Vec<V2>, hi: &Vec<V2>, z: f64, h: f64, f: usize) -> bool {
    let w = match &g.wear {
        Some(w) => *w,
        None => return false,
    };
    let c = cloth(w.cloth);
    let start = [0, w.ends[0], w.ends[1], w.ends[2]];
    let band = if f >= w.ends[2] { 3 } else if f >= w.ends[1] { 2 } else if f >= w.ends[0] { 1 } else { 0 };
    let end = if band == 3 { g.floors } else { w.ends[band] };
    let tongue = if band == 3 { [0, 2, 3, 2, 1, 10, 9, 4, 12][w.head] } else { w.tongue[band] };
    if (band == 1 || band == 2) && f - start[band] < 3 {
        joint(m, g, &w, &c, lo, z, h, f, f - start[band]);
    }
    if tongue == 0 {
        tower::skin(m, g, lo, hi, z, h, f);
        return true;
    }
    // Buildings on top have corners that the round count of the floor misses.
    let square;
    let edge = if band == 3 && w.head != 3 && w.head != 4 {
        let q = head_size(g, &w, f - w.ends[2]);
        square = boxed(q.x, q.y);
        &square
    } else {
        lo
    };
    let span = if band == 3 && w.head == 1 { 2 } else { group(tongue) };
    let q = (f - start[band]) % span;
    let first = f - q;
    let tall = min(span as f64, (end - first) as f64) as usize;
    let p = bays(edge, [4.0, 4.2, 4.6, 4.4, 4.0, 3.6, 3.8, 3.6, 3.6, 4.4, 5.6, 5.2, 4.4, 4.2][tongue] * if f < 7 { 1.0 } else { w.step });
    let near = m.lod == 0 && f < 7;
    for i in 0..p.len() {
        let l = along(p[i], p[(i + 1) % p.len()]);
        if l.l > 0.3 {
            face(m, tongue, &c, &l, z, h, i, f, q, tall, (first - start[band]) / span, near, &w);
        }
    }
    true
}

/// One bay of wall on one floor. `q` counts the floors within an order that
/// is `tall` floors high, and `row` counts the orders.
fn face(m: &mut Model, tongue: usize, c: &Cloth, l: &Line, z: f64, h: f64, i: usize, f: usize, q: usize, tall: usize, row: usize, near: bool, w: &Wear) {
    let (a, b) = (l.flat(0.0, 0.0), l.flat(l.l, 0.0));
    let n = l.l;
    let last = q + 1 == tall;
    let whole = tall as f64 * h;
    let wide = n > 2.0;
    m.el(Kind::Wall, "outside wall");
    let glass = |m: &mut Model, v: f64| {
        m.block(Mat::Glazing, l, 0.0, n, v - 0.03, v, z, z + h);
        m.block(c.metal, l, 0.0, n, v, v + 0.05, z - 0.3, z + 0.08);
        let k = max(1.0, (n / 1.5).floor()) as usize;
        for j in 1..k {
            let u = n * j as f64 / k as f64;
            m.block(c.metal, l, u - 0.03, u + 0.03, v, v + 0.07, z, z + h);
        }
    };
    match tongue {
        1 => {
            // Piers with arches, and columns that change order row by row.
            glass(m, -0.35);
            if last && wide {
                let o = Open { u: n / 2.0, w: n - 1.1, sill: 0.0, head: h - 0.75, top: Top::Round, fill: Fill::Void };
                m.wall(Kind::Wall, c.stone, a, b, z, h, 0.6, &[o]);
                if m.lod == 0 {
                    m.archivolt(c.trim, a, b, z, &o, 0.3, 0.4, 0.22);
                }
                m.el(Kind::Beam, "entablature");
                m.block(c.trim, l, -0.05, n + 0.05, 0.3, 0.72, z + h - 0.6, z + h - 0.28);
                m.block(c.trim, l, -0.1, n + 0.1, 0.3, 1.0, z + h - 0.28, z + h);
            } else {
                m.block(c.stone, l, 0.0, min(0.55, n / 3.0), -0.3, 0.3, z, z + h);
                m.block(c.stone, l, n - min(0.55, n / 3.0), n, -0.3, 0.3, z, z + h);
            }
            if q == 0 {
                let at = l.flat(0.0, 0.42);
                column(m, c.trim, at.x, at.y, z, whole - 0.6, 0.66, (row % 3) as u8 + 1, near);
            }
        }
        2 => {
            // A stoa before the glass, three floors to a column.
            glass(m, -0.12);
            if q == 0 {
                m.el(Kind::Slab, "stylobate");
                m.block(c.trim, l, -0.1, n + 0.1, 0.0, 1.5, z - 0.35, z + 0.04);
                let at = l.flat(0.0, 0.8);
                let d = min(0.95, whole / 9.0);
                column(m, c.stone, at.x, at.y, z + 0.04, whole - 1.24, d, (row % 3) as u8 + 1, near);
            }
            if last {
                m.el(Kind::Beam, "entablature");
                m.block(c.stone, l, -0.05, n + 0.05, 0.0, 1.25, z + h - 1.2, z + h - 0.75);
                m.block(c.metal, l, -0.05, n + 0.05, 0.0, 1.2, z + h - 0.75, z + h - 0.4);
                m.block(c.stone, l, -0.1, n + 0.1, 0.0, 1.75, z + h - 0.4, z + h - 0.02);
            }
        }
        3 => {
            let t = dice(i, f, w.seed);
            let o = if !wide || t < 0.22 { Vec::new() } else if t < 0.55 {
                vec![Open { u: n / 2.0, w: 0.4, sill: 0.9, head: 2.7, top: Top::Round, fill: Fill::Window(1, 1) }]
            } else if n > 3.2 {
                vec![Open { u: n * 0.36, w: 0.85, sill: 0.8, head: 2.8, top: Top::Pointed, fill: Fill::Window(1, 2) }, Open { u: n * 0.64, w: 0.85, sill: 0.8, head: 2.8, top: Top::Pointed, fill: Fill::Window(1, 2) }]
            } else {
                vec![Open { u: n / 2.0, w: 1.2, sill: 0.8, head: 2.8, top: Top::Pointed, fill: Fill::Window(2, 2) }]
            };
            m.wall(Kind::Wall, c.stone, a, b, z, h, 0.8, &o);
            if f % 5 == 0 {
                m.block(c.trim, l, -0.05, n + 0.05, 0.4, 0.62, z - 0.1, z + 0.25);
            }
            if i % 6 == 0 {
                m.block(c.stone, l, -0.7, 0.7, 0.3, 1.1, z, z + h);
            }
        }
        4 => {
            glass(m, -0.2);
            let k = max(0.55, 1.5 - 0.12 * row as f64);
            m.block(c.trim, l, -0.32, 0.32, -0.1, k, z, z + h);
            if last && wide {
                let o = Open { u: n / 2.0, w: n - 0.9, sill: 0.0, head: h - 0.35, top: Top::Pointed, fill: Fill::Void };
                if arch_rise(Top::Pointed, o.w) < h - 0.5 {
                    m.wall(Kind::Wall, c.trim, a, b, z, h, 0.4, &[o]);
                    if m.lod == 0 {
                        m.archivolt(c.stone, a, b, z, &o, 0.2, 0.36, 0.2);
                    }
                }
                m.el(Kind::Ornament, "pinnacle");
                let top = z + h + 2.6;
                let e = |u: f64, v: f64| l.at(u, v, z + h + 0.9);
                m.block(c.trim, l, -0.36, 0.36, k - 0.72, k, z + h - 0.3, z + h + 0.9);
                let tip = l.at(0.0, k - 0.36, top);
                for (s, r) in [(e(-0.36, k), e(0.36, k)), (e(0.36, k), e(0.36, k - 0.72)), (e(0.36, k - 0.72), e(-0.36, k - 0.72)), (e(-0.36, k - 0.72), e(-0.36, k))] {
                    m.tri(c.trim, s, r, tip);
                }
            }
            for u in [n / 3.0, n * 2.0 / 3.0] {
                m.block(c.trim, l, u - 0.06, u + 0.06, -0.2, 0.0, z, z + h);
            }
        }
        5 => {
            let o = if wide { vec![Open { u: n / 2.0, w: n * 0.52, sill: 0.35, head: min(h - 0.4, 3.2), top: Top::Ogee, fill: if dice(i, f, w.seed) < 0.5 { Fill::Lattice } else { Fill::Window(2, 2) } }] } else { Vec::new() };
            m.wall(Kind::Wall, if (f / 3) % 2 == 0 { c.stone } else { Mat::Whitewash }, a, b, z, h, 0.4, &o);
            m.block(Mat::GlazedTile, l, 0.0, n, 0.2, 0.26, z - 0.1, z + 0.3);
            m.block(c.metal, l, 0.0, n, 0.2, 0.3, z + h - 0.16, z + h - 0.04);
            if wide && dice(i + 71, f, w.seed) < 0.16 {
                // A bay of lattice that hangs out over the street.
                m.el(Kind::Window, "lattice bay");
                m.block(Mat::DarkTimber, l, n * 0.2, n * 0.8, 0.2, 1.0, z + 0.1, z + 0.3);
                m.block(Mat::Timber, l, n * 0.22, n * 0.78, 0.2, 0.95, z + 0.3, z + 2.9);
                m.block(Mat::DarkTimber, l, n * 0.18, n * 0.82, 0.2, 1.1, z + 2.9, z + 3.05);
            }
        }
        6 => {
            let round = row % 2 == 1;
            let o = Open { u: n / 2.0, w: min(1.5, n * 0.45), sill: 0.75, head: 2.95, top: if round { Top::Round } else { Top::Flat }, fill: Fill::Window(2, 3) };
            m.wall(Kind::Wall, c.stone, a, b, z, h, 0.5, if wide { std::slice::from_ref(&o) } else { &[] });
            m.block(c.trim, l, -0.05, n + 0.05, 0.25, 0.5, z + h - 0.22, z + h);
            if wide {
                m.block(c.trim, l, o.u - o.w / 2.0 - 0.18, o.u + o.w / 2.0 + 0.18, 0.25, 0.5, z + 0.6, z + 0.75);
                if !round {
                    m.block(c.trim, l, o.u - o.w / 2.0 - 0.2, o.u + o.w / 2.0 + 0.2, 0.25, 0.55, z + 3.05, z + 3.2);
                }
                if dice(i, f, w.seed) < 0.2 {
                    m.block(c.trim, l, n * 0.12, n * 0.88, 0.25, 1.25, z - 0.2, z);
                    m.block(c.metal, l, n * 0.12, n * 0.88, 1.18, 1.23, z, z + 1.1);
                }
            }
        }
        7 => {
            m.block(c.trim, l, -0.4, 0.4, -0.2, 0.55, z, z + h);
            m.block(c.metal, l, -0.09, 0.09, 0.55, 0.7, z, z + h);
            m.block(Mat::Glazing, l, 0.4, max(0.41, n - 0.4), -0.05, 0.0, z + 1.0, z + h);
            m.block(c.metal, l, 0.4, max(0.41, n - 0.4), -0.05, 0.12, z, z + 1.0);
            if wide && m.lod == 0 {
                for s in [-1.0, 1.0] {
                    m.bar(c.trim, l.at(n / 2.0, 0.14, z + 0.9), l.at(n / 2.0 + s * (n / 2.0 - 0.5), 0.14, z + 0.12), 0.1, 0.1);
                }
            }
        }
        8 => {
            // Each floor a hand further out than the one below, twice.
            let v = 0.35 * (f % 3) as f64;
            let o = Open { u: n / 2.0, w: n * 0.44, sill: 0.9, head: min(h - 0.5, 2.7), top: Top::Flat, fill: Fill::Window(3, 3) };
            let (a, b) = (l.flat(0.0, v), l.flat(n, v));
            m.wall(Kind::Wall, Mat::Plaster, a, b, z, h, 0.3, if wide { std::slice::from_ref(&o) } else { &[] });
            m.el(Kind::Beam, "timber frame");
            m.block(Mat::DarkTimber, l, -0.14, 0.14, v, v + 0.22, z, z + h);
            m.block(Mat::DarkTimber, l, 0.0, n, 0.0, v + 0.24, z - 0.16, z + 0.14);
            m.block(Mat::DarkTimber, l, 0.0, n, v, v + 0.2, z + 0.82, z + 0.94);
            if wide {
                let e = n * 0.24;
                m.bar(Mat::DarkTimber, l.at(0.1, v + 0.17, z + h - 0.3), l.at(e, v + 0.17, z + 0.95), 0.15, 0.08);
                m.bar(Mat::DarkTimber, l.at(n - 0.1, v + 0.17, z + h - 0.3), l.at(n - e, v + 0.17, z + 0.95), 0.15, 0.08);
            }
        }
        9 => {
            m.block(Mat::Glazing, l, 0.0, n, -0.1, -0.06, z, z + h);
            m.block(Mat::RedPaint, l, 0.0, n, -0.06, 0.06, z, z + 0.7);
            m.block(Mat::RedPaint, l, 0.0, n, -0.06, 0.1, z + h - 0.5, z + h);
            m.block(Mat::RedPaint, l, -0.18, 0.18, -0.1, 0.26, z, z + h);
            let k = max(2.0, (n / 0.8).floor()) as usize;
            for j in 1..k {
                let u = n * j as f64 / k as f64;
                m.block(Mat::DarkTimber, l, u - 0.03, u + 0.03, -0.06, 0.02, z + 0.7, z + h - 0.5);
            }
            if last {
                eaves(m, Mat::GlazedTile, l, z + h, 2.3, 1.05);
            }
        }
        10 => {
            // White slabs that slide in and out, some with a pool.
            glass(m, -0.1);
            let d = 0.9 + 3.4 * noise(i as f64 * 0.42, f as f64 * 0.55, w.seed);
            m.el(Kind::Slab, "terrace");
            m.block(Mat::Whitewash, l, -0.02, n + 0.02, 0.0, d, z - 0.32, z);
            m.el(Kind::Railing, "guard");
            m.block(Mat::Glass, l, 0.0, n, d - 0.06, d - 0.03, z, z + 1.1);
            if i % 4 == 0 {
                m.block(c.stone, l, -0.15, 0.15, 0.0, d * 0.8, z, z + h - 0.3);
            }
            if d > 2.5 && n > 3.5 && dice(i, f, w.seed) < 0.24 {
                m.el(Kind::Slab, "plunge pool");
                m.block(Mat::Whitewash, l, 0.3, n - 0.3, d - 2.1, d - 0.05, z, z + 0.5);
                m.block(Mat::Water, l, 0.5, n - 0.5, d - 1.95, d - 0.15, z + 0.5, z + 0.52);
            } else if d > 1.8 && dice(i + 13, f, w.seed) < 0.3 {
                let mut rng = Rng::new(w.seed ^ (i * 977 + f) as u64);
                bush(m, l.at(n * 0.5, d - 0.6, z), 0.55, &mut rng);
            }
        }
        11 => {
            let deep = 0.9;
            glass(m, -0.1);
            let shut = dice(i, f, w.seed) < 0.28;
            m.block(Mat::Concrete, l, 0.0, 0.3, 0.0, deep, z, z + h);
            m.block(Mat::Concrete, l, n - 0.3, n, 0.0, deep, z, z + h);
            m.block(Mat::Concrete, l, 0.3, max(0.31, n - 0.3), 0.0, deep, z - 0.05, z + 0.45);
            m.block(Mat::Concrete, l, 0.3, max(0.31, n - 0.3), 0.0, deep, z + h - 0.35, z + h - 0.05);
            if shut {
                m.block(Mat::Concrete, l, 0.3, n * 0.55, 0.0, deep * 1.5, z + 0.45, z + h - 0.35);
            }
        }
        12 => {
            glass(m, -0.1);
            m.el(Kind::Slab, "planted shelf");
            m.block(c.stone, l, -0.02, n + 0.02, 0.0, 1.6, z - 0.35, z);
            m.block(c.stone, l, -0.02, n + 0.02, 1.35, 1.6, z, z + 0.55);
            m.block(Mat::Earth, l, 0.0, n, 0.8, 1.35, z, z + 0.45);
            m.el(Kind::Railing, "guard");
            m.block(Mat::Glass, l, 0.0, n, 1.55, 1.58, z + 0.55, z + 1.1);
            m.el(Kind::Tree, "hanging planting");
            let mut rng = Rng::new(w.seed ^ (i * 977 + f * 13) as u64);
            for k in 0..3 {
                let u = n * (k as f64 + rng.range(0.2, 0.8)) / 3.0;
                let r = rng.range(0.4, 0.85);
                bush(m, l.at(u, 1.2 + 0.3 * rng.unit(), z + 0.35), r, &mut rng);
                if rng.chance(0.5) {
                    bush(m, l.at(u, 1.65, z - 0.35 - r), r * 0.7, &mut rng);
                }
            }
        }
        _ => {
            glass(m, 0.0);
            for k in 0..4 {
                let u = n * (k as f64 + 0.5) / 4.0;
                let d = |zz: f64| 0.75 + 0.6 * sin(zz * 0.09 + (i as f64 + k as f64 / 4.0) * 0.55 + w.turn);
                let (d0, d1) = (d(z), d(z + h));
                m.quad(c.metal, l.at(u, 0.0, z), l.at(u, d0, z), l.at(u, d1, z + h), l.at(u, 0.0, z + h));
                m.quad(c.metal, l.at(u + 0.09, d0, z), l.at(u + 0.09, 0.0, z), l.at(u + 0.09, 0.0, z + h), l.at(u + 0.09, d1, z + h));
                m.quad(c.metal, l.at(u, d0, z), l.at(u + 0.09, d0, z), l.at(u + 0.09, d1, z + h), l.at(u, d1, z + h));
            }
        }
    }
}

/// A skirt of tiled roof along a wall.
fn eaves(m: &mut Model, mat: Mat, l: &Line, z: f64, out: f64, drop: f64) {
    m.el(Kind::Roof, "eaves");
    let n = l.l;
    // The skirt widens with its distance from the wall, so corners close.
    let e = |u: f64, v: f64, zz: f64| l.at(u + if u > n / 2.0 { v * 0.16 } else { -v * 0.16 }, v, zz);
    let steps = 3;
    for k in 0..steps {
        let (t0, t1) = (k as f64 / steps as f64, (k + 1) as f64 / steps as f64);
        let fall = |t: f64| z - drop * (1.0 - (1.0 - t) * (1.0 - t));
        let (a, b, c, d) = (e(0.0, out * t0, fall(t0)), e(n, out * t0, fall(t0)), e(n, out * t1, fall(t1)), e(0.0, out * t1, fall(t1)));
        m.quad(mat, d, c, b, a);
        let low = |p: V3| p3(p.x, p.y, p.z - 0.16);
        m.quad(Mat::DarkTimber, low(a), low(b), low(c), low(d));
        if k + 1 == steps {
            m.quad(Mat::Gold, low(d), low(c), c, d);
        }
    }
    if m.lod == 0 {
        let k = max(2.0, (n / 0.7).floor()) as usize;
        for j in 0..k {
            let u = n * (j as f64 + 0.5) / k as f64;
            m.bar(mat, l.at(u, 0.05, z), l.at(u, out, z - drop + 0.05), 0.16, 0.12);
        }
    }
}

/// The zone of the present floor that a direction points at.
fn zone(m: &Model, f: usize, way: V2) -> Option<usize> {
    let mut at = None;
    for (i, s) in m.spaces.iter().enumerate() {
        if s.storey == f as i32 && s.name == "exit stair A" {
            at = Some(i);
        }
    }
    let i = at?;
    if i < 5 {
        return None;
    }
    Some(i - 5 + if size_of(way.y) >= size_of(way.x) { if way.y > 0.0 { 0 } else { 1 } } else if way.x > 0.0 { 2 } else { 3 })
}

/// A terrace all around a floor, with a door on each side.
fn terrace(m: &mut Model, g: &Gene, f: usize, name: &str, p: &Vec<V2>, out: f64) {
    if m.lod > 0 {
        return;
    }
    // Planting closes the corners, which lie too far from the exits.
    let q = tower::within(p, g.core);
    let q = p2(min(q.x, 17.0), min(q.y, 17.0));
    // It begins at the wall, straight out from the core on each side.
    let q = p2(min(q.x, 6.0), min(q.y, 6.0));
    let mut far = [0.0, 0.0, 0.0, 0.0];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a.x > 0.0) != (b.x > 0.0) {
            let y = lerp(a.y, b.y, a.x / (a.x - b.x));
            far = [max(far[0], y), max(far[1], -y), far[2], far[3]];
        }
        if (a.y > 0.0) != (b.y > 0.0) {
            let x = lerp(a.x, b.x, a.y / (a.y - b.y));
            far = [far[0], far[1], max(far[2], x), max(far[3], -x)];
        }
    }
    let [n, s, e, w] = far;
    for (way, r) in [(p2(0.0, 1.0), [-q.x, n, q.x, n + out]), (p2(0.0, -1.0), [-q.x, -s - out, q.x, -s]), (p2(1.0, 0.0), [e, -q.y, e + out, q.y]), (p2(-1.0, 0.0), [-w - out, -q.y, -w, q.y])] {
        if let Some(z) = zone(m, f, way) {
            let t = m.space(name, r[0], r[1], r[2], r[3], 3.0, 0.0, false);
            planned::way(m, z, t, way.x * q.x, way.y * q.y, 1.8);
        }
    }
}

/// What happens where two languages meet, over the first three floors of the
/// upper one.
fn joint(m: &mut Model, g: &Gene, w: &Wear, c: &Cloth, p: &Vec<V2>, z: f64, h: f64, f: usize, q: usize) {
    let mut rng = Rng::new(w.seed ^ (f as u64 * 7 + 3));
    let rng = &mut rng;
    if q == 0 && ![4, 6].contains(&w.joint) {
        m.el(Kind::Ornament, "cornice");
        shelf(m, c.trim, p, 0.0, 1.1, z - 0.5, z - 0.02);
        shelf(m, c.trim, p, 0.0, 0.7, z - 0.95, z - 0.5);
    }
    match w.joint {
        1 if q == 0 => {
            let out = 4.6;
            m.el(Kind::Slab, "sky stoa");
            shelf(m, c.trim, p, 0.0, out, z - 0.6, z);
            let tall = 2.0 * h;
            let ring = bays(&spread(p, out - 0.7), 4.4);
            for v in ring.iter() {
                column(m, c.stone, v.x, v.y, z, tall - 1.3, 0.85, 3, false);
            }
            m.el(Kind::Beam, "entablature");
            shelf(m, c.stone, p, 0.0, out - 0.1, z + tall - 1.3, z + tall - 0.7);
            shelf(m, c.metal, p, out - 0.6, out + 0.05, z + tall - 0.7, z + tall - 0.4);
            shelf(m, c.stone, p, 0.0, out + 0.6, z + tall - 0.4, z + tall);
            guard(m, p, out - 0.15, z);
            brackets(m, c, p, out, z - 0.6, 3.4);
            terrace(m, g, f, "sky stoa", p, out);
        }
        2 if q == 0 => {
            let out = 1.9;
            m.el(Kind::Slab, "battlement walk");
            shelf(m, c.stone, p, 0.0, out, z - 0.7, z);
            brackets(m, c, p, out, z - 0.7, 1.6);
            let edge = bays(&spread(p, out), 4.6);
            for i in 0..edge.len() {
                merlons(m, c.stone, edge[i], edge[(i + 1) % edge.len()], z, 0.0, 0.45);
            }
            m.check("guard.height", 1.9, 1.067, false);
            let n = edge.len();
            let k = max(4.0, (n as f64 / 5.0).floor()) as usize;
            for i in 0..k {
                let v = edge[i * n / k];
                let was = m.seat(v.x, v.y, z - 7.0, 0);
                m.el(Kind::Wall, "bartizan");
                m.lathe(c.stone, 0.0, 0.0, &[(0.05, -3.4), (1.7, 0.0), (1.7, 11.0), (2.0, 11.6), (2.0, 12.6)], 14, 0.0, TAU, 2);
                m.el(Kind::Roof, "cone roof");
                m.lathe(c.roof, 0.0, 0.0, &[(2.35, 12.4), (0.0, 18.0)], 14, 0.0, TAU, 2);
                m.lathe(c.metal, 0.0, 0.0, &[(0.12, 17.8), (0.2, 18.4), (0.0, 19.6)], 6, 0.0, TAU, 0);
                m.frame = was;
            }
            terrace(m, g, f, "battlement walk", p, out);
        }
        3 if q == 0 => {
            // A deck that widens to one side, with water at its edge.
            let out = tower::outward(p);
            let reach = |i: usize| 2.2 + 6.4 * max(0.0, cos(g.angles[i % g.angles.len()] - w.turn));
            let e = |i: usize, k: f64, zz: f64| p3(p[i].x + out[i].x * reach(i) * k, p[i].y + out[i].y * reach(i) * k, zz);
            let n = p.len();
            m.el(Kind::Slab, "pool deck");
            for i in 0..n {
                let j = (i + 1) % n;
                let wet = min(reach(i), reach(j)) > 4.2;
                m.quad(Mat::Whitewash, e(i, 1.0, z - 1.5), e(j, 1.0, z - 1.5), e(j, 1.0, z + 0.05), e(i, 1.0, z + 0.05));
                m.quad(Mat::Whitewash, e(j, 0.0, z - 2.6), e(j, 1.0, z - 1.5), e(i, 1.0, z - 1.5), e(i, 0.0, z - 2.6));
                let k = if wet { 0.42 } else { 1.0 };
                m.quad(Mat::Paving, e(i, 0.0, z + 0.03), e(i, k, z + 0.03), e(j, k, z + 0.03), e(j, 0.0, z + 0.03));
                if wet {
                    m.quad(Mat::Water, e(i, 0.42, z + 0.01), e(i, 0.97, z + 0.01), e(j, 0.97, z + 0.01), e(j, 0.42, z + 0.01));
                    m.quad(Mat::Whitewash, e(i, 0.97, z + 0.05), e(i, 1.0, z + 0.05), e(j, 1.0, z + 0.05), e(j, 0.97, z + 0.05));
                }
                m.quad(Mat::Glass, e(i, 0.99, z), e(j, 0.99, z), e(j, 0.99, z + 1.1), e(i, 0.99, z + 1.1));
            }
            m.check("guard.height", 1.1, 1.067, false);
            terrace(m, g, f, "pool deck", p, 2.2);
        }
        4 => {
            for k in 0..6 {
                if k % 3 != q {
                    continue;
                }
                let a = w.turn + k as f64 / 6.0 * TAU + 0.35 * q as f64;
                hung(m, g, c, p, a, z, h, f, k);
            }
        }
        5 if q == 0 => {
            let out = 6.0;
            m.el(Kind::Slab, "arcaded ring");
            shelf(m, c.stone, p, 0.0, out, z - 0.8, z);
            brackets(m, c, p, out, z - 0.8, 4.4);
            let edge = bays(&spread(p, out - 0.4), 4.2);
            for t in 0..2 {
                let zt = z + t as f64 * h * 1.05;
                for i in 0..edge.len() {
                    let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
                    let n = dist2(a, b);
                    if n < 1.6 {
                        continue;
                    }
                    let o = Open { u: n / 2.0, w: n * 0.66, sill: if t == 0 { 0.0 } else { 0.0 }, head: h * 0.86, top: Top::Round, fill: Fill::Void };
                    m.wall(Kind::Wall, c.stone, a, b, zt, h * 1.05, 0.6, &[o]);
                    let l = along(a, b);
                    let at = l.flat(0.0, 0.42);
                    column(m, c.trim, at.x, at.y, zt, h * 0.98, 0.5, t as u8 + 1, false);
                    m.el(Kind::Ornament, "cornice");
                    m.block(c.trim, &l, -0.1, n + 0.1, 0.3, 0.8, zt + h * 0.98, zt + h * 1.05);
                }
                m.el(Kind::Slab, "ring floor");
                shelf(m, c.stone, p, 0.0, out - 0.2, zt + h * 1.05 - 0.3, zt + h * 1.05);
            }
            guard(m, &spread(p, out - 0.5), 0.0, z);
            guard(m, &spread(p, out - 0.4), 0.0, z + h * 2.1);
            terrace(m, g, f, "arcade", p, out);
        }
        6 => {
            let edge = bays(p, 4.4);
            let out = [4.6, 3.7, 2.9][q];
            for i in 0..edge.len() {
                let l = along(edge[i], edge[(i + 1) % edge.len()]);
                eaves(m, if w.cloth == 7 || w.cloth == 0 { Mat::GlazedTile } else { c.roof }, &l, z + h * 0.42, out, out * 0.42);
            }
        }
        7 if q == 0 => {
            let out = 5.0;
            m.el(Kind::Slab, "sky garden");
            shelf(m, c.trim, p, 0.0, out, z - 1.2, z);
            brackets(m, c, p, out, z - 1.2, 3.4);
            m.el(Kind::Terrain, "lawn");
            shelf(m, Mat::Grass, p, 1.8, out - 0.3, z, z + 0.3);
            guard(m, p, out - 0.12, z + 0.1);
            let ring = bays(&spread(p, 3.4), 5.4);
            let was = m.leaves;
            m.leaves = if m.lod == 0 { 420 } else { 60 };
            for v in ring.iter() {
                if rng.chance(0.75) {
                    m.tree(v.x, v.y, z + 0.3, rng.range(4.0, 7.0), 0, rng);
                } else {
                    bush(m, p3(v.x, v.y, z + 0.3), 1.0, rng);
                }
            }
            m.leaves = was;
            terrace(m, g, f, "sky garden", p, out);
        }
        _ => {}
    }
}

/// Ribs that carry a deck back to the wall below it.
fn brackets(m: &mut Model, c: &Cloth, p: &Vec<V2>, out: f64, z: f64, deep: f64) {
    m.el(Kind::Beam, "bracket");
    let e = bays(p, 4.4);
    for i in 0..e.len() {
        let l = along(e[i], e[(i + 1) % e.len()]);
        if l.l < 1.0 {
            continue;
        }
        let q = |u: f64, v: f64, zz: f64| l.at(u, v, zz);
        let (a, b, d) = (q(0.2, 0.0, z - deep), q(0.2, out * 0.94, z), q(0.2, 0.0, z));
        let (a1, b1, d1) = (q(0.6, 0.0, z - deep), q(0.6, out * 0.94, z), q(0.6, 0.0, z));
        m.tri(c.trim, a, b, d);
        m.tri(c.trim, a1, d1, b1);
        m.quad(c.trim, a, a1, b1, b);
    }
}

/// A villa of one large room with its own pool, hung from a floor.
fn hung(m: &mut Model, g: &Gene, c: &Cloth, p: &Vec<V2>, a: f64, z: f64, h: f64, f: usize, k: usize) {
    let way = p2(cos(a), sin(a));
    // Where the way out crosses the edge.
    let mut best = (0.0, 0);
    for (i, v) in p.iter().enumerate() {
        let l = max(root(v.x * v.x + v.y * v.y), 0.01);
        let t = (v.x * way.x + v.y * way.y) / l;
        if t > best.0 {
            best = (t, i);
        }
    }
    let i = best.1;
    let out = tower::outward(p)[i];
    let was = m.frame;
    let at = p[i];
    let (co, si) = (out.y, -out.x);
    m.frame = Frame {
        x: was.x + was.c * at.x - was.s * at.y, y: was.y + was.s * at.x + was.c * at.y, z: was.z + z,
        c: was.c * co - was.s * si, s: was.s * co + was.c * si,
    };
    let (w, d) = (10.0, 8.5);
    m.el(Kind::Slab, "villa slab");
    m.cube(Mat::Whitewash, -w / 2.0, -1.5, -0.45, w / 2.0 + 4.6, d + 0.6, 0.02);
    m.cube(Mat::Whitewash, -w / 2.0 - 0.3, -1.0, h - 0.45, w / 2.0 + 1.2, d + 1.0, h - 0.05);
    m.el(Kind::Wall, "villa wall");
    m.cube(if k % 2 == 0 { Mat::Timber } else { c.stone }, -w / 2.0, 0.0, 0.0, -w / 2.0 + 0.3, d, h - 0.45);
    m.el(Kind::CurtainWall, "villa glass");
    m.cube(Mat::Glass, -w / 2.0 + 0.3, d - 0.04, 0.0, w / 2.0, d, h - 0.45);
    m.cube(Mat::Glass, w / 2.0 - 0.04, 1.2, 0.0, w / 2.0, d, h - 0.45);
    for x in [-1.6, 1.8, w / 2.0] {
        m.cube(Mat::DarkMetal, x - 0.04, d - 0.07, 0.0, x + 0.04, d + 0.03, h - 0.45);
    }
    m.el(Kind::Slab, "villa pool");
    m.cube(Mat::Whitewash, w / 2.0 + 0.9, 1.4, 0.0, w / 2.0 + 4.6, d + 0.6, 0.5);
    m.cube(Mat::Water, w / 2.0 + 1.1, 1.6, 0.5, w / 2.0 + 4.45, d + 0.45, 0.53);
    m.el(Kind::Railing, "guard");
    m.check("guard.height", 1.62, 1.067, false);
    m.cube(Mat::Glass, w / 2.0 + 4.5, -1.4, 0.0, w / 2.0 + 4.54, d + 0.6, 1.62);
    m.cube(Mat::Glass, w / 2.0, d + 0.52, 0.0, w / 2.0 + 4.6, d + 0.56, 1.62);
    m.el(Kind::Beam, "villa struts");
    for x in [-w / 2.0 + 1.0, w / 2.0 + 2.6] {
        m.bar(c.metal, p3(x, -0.3, -h * 1.7), p3(x, d * 0.8, -0.4), 0.4, 0.4);
    }
    if m.lod == 0 {
        m.sofa(-3.0, 4.6, 0.02, 2.4);
        m.table(0.2, 2.0, 0.02, 1.8, 0.9, 6);
        m.bed(-4.2, 0.8, 0.02, 1.8);
        m.stand_on(0.0);
        let s = m.space("sky villa", -w / 2.0 + 0.3, 0.3, w / 2.0, d, h - 0.45, 18.58, true);
        m.spaces[s].glazing = 1.6 * d + 2.0 * w;
        if let Some(q) = zone(m, f, way) {
            planned::way(m, q, s, 2.4, 0.0, 1.0);
        }
        let deck = m.space("pool terrace", w / 2.0, 0.0, w / 2.0 + 4.6, d, 3.0, 0.0, false);
        planned::way(m, s, deck, w / 2.0, 3.0, 1.0);
    }
    let _ = g;
    m.frame = was;
}

/// The roof above the last floor.
pub fn roof(m: &mut Model, g: &Gene, z: f64, rng: &mut Rng) -> f64 {
    let w = match &g.wear {
        Some(w) => *w,
        None => return z,
    };
    if w.head == 0 {
        return tower::crown(m, g, z, rng);
    }
    let c = cloth(w.cloth);
    let home = m.frame;
    let o = g.shift(g.floors - 1);
    m.frame = Frame { x: home.x + home.c * o.x - home.s * o.y, y: home.y + home.s * o.x + home.c * o.y, ..home };
    let p = if w.head == 4 || w.head == 3 { plate(g, g.floors as f64 - 1.0, g.floors - 1) } else {
        let q = head_size(g, &w, g.floors - 1 - w.ends[2]);
        boxed(q.x, q.y)
    };
    let q = head_size(g, &w, g.floors - 1 - w.ends[2]);
    let (x, y) = (q.x, q.y);
    m.el(Kind::Roof, "roof slab");
    m.prism(c.trim, &p, z - 0.05, z + 0.3);
    let z = z + 0.3;
    let top = match w.head {
        1 => {
            // The ridge runs along the longer side.
            let was = m.frame;
            let (a, b) = if x >= y { (x, y) } else {
                m.seat(0.0, 0.0, 0.0, 1);
                (y, x)
            };
            m.el(Kind::Slab, "cornice");
            m.cube(c.stone, -a - 2.0, -b - 2.0, z - 0.3, a + 2.0, b + 2.0, z + 0.25);
            let t = m.gable(c.roof, c.stone, -a - 1.3, -b - 1.7, a + 1.3, b + 1.7, z + 0.25, 0.36, 0.45, 0.35);
            m.el(Kind::Ornament, "acroteria");
            for sx in [-1.0, 1.0] {
                for (yy, zz) in [(-b - 1.6, z + 0.6), (0.0, t + 0.3), (b + 1.6, z + 0.6)] {
                    m.lathe(c.metal, sx * (a + 1.3), yy, &[(0.5, zz), (0.22, zz + 0.5), (0.6, zz + 1.2), (0.3, zz + 1.9), (0.0, zz + 2.4)], 8, 0.0, TAU, 0);
                }
                // Figures in the pediment.
                for k in 0..7 {
                    let v = (k as f64 - 3.0) * b * 0.24;
                    let tall = ((b + 1.7) - size_of(v)) * 0.36 * 0.7;
                    m.lathe(c.metal, sx * (a + 1.4), v, &[(0.35, z + 0.3), (0.42, z + 0.3 + tall * 0.5), (0.2, z + 0.3 + tall * 0.8), (0.0, z + 0.3 + tall)], 8, 0.0, TAU, 1);
                }
            }
            m.frame = was;
            t + 3.0
        }
        2 => {
            let e = boxed(x, y);
            for i in 0..4 {
                merlons(m, c.stone, e[i], e[(i + 1) % 4], z, 0.75, 0.5);
            }
            m.check("guard.height", 1.9, 1.067, false);
            for (i, v) in e.iter().enumerate() {
                let was = m.seat(v.x, v.y, z - 9.0, 0);
                round_tower(m, c.stone, 0.0, 0.0, 2.6, 15.0 + (i % 2) as f64 * 3.0, true);
                m.frame = was;
            }
            let (a, b) = (g.core.x + 0.6, g.core.y + 0.6);
            m.el(Kind::Wall, "keep");
            m.cube(c.stone, -a, -b, z, a, b, z + 9.0);
            let e = boxed(a, b);
            for i in 0..4 {
                merlons(m, c.stone, e[i], e[(i + 1) % 4], z + 9.0, 0.35, 0.45);
                let l = along(e[i], e[(i + 1) % 4]);
                for k in 0..3 {
                    m.block(Mat::Glass, &l, l.l * (0.2 + 0.3 * k as f64) - 0.4, l.l * (0.2 + 0.3 * k as f64) + 0.4, 0.0, 0.05, z + 3.0, z + 6.4);
                }
            }
            m.el(Kind::Ornament, "flag");
            m.drum(c.metal, 0.0, 0.0, 0.14, z + 9.0, z + 22.0, 8);
            m.quad(Mat::RedPaint, p3(0.1, 0.0, z + 18.4), p3(5.0, 0.4, z + 18.0), p3(5.0, 0.4, z + 21.0), p3(0.1, 0.0, z + 21.6));
            z + 22.0
        }
        3 => {
            let r = max(6.0, dist2(p[0], p2(0.0, 0.0)));
            m.el(Kind::Wall, "drum");
            let d = r * 0.86;
            m.lathe(c.stone, 0.0, 0.0, &[(r + 1.6, z - 0.3), (r + 1.6, z + 0.2), (d, z + 0.2), (d, z + 4.6), (d + 0.7, z + 4.6), (d + 0.7, z + 5.2), (d, z + 5.2)], 48, 0.0, TAU, 2);
            for k in 0..20 {
                let a = (k as f64 + 0.5) / 20.0 * TAU;
                column(m, c.stone, (d + 0.4) * cos(a), (d + 0.4) * sin(a), z + 0.2, 4.4, 0.55, 3, false);
                let a = k as f64 / 20.0 * TAU;
                m.el(Kind::Window, "drum window");
                m.bar(Mat::Glazing, p3(d * 1.004 * cos(a), d * 1.004 * sin(a), z + 1.0), p3(d * 1.004 * cos(a), d * 1.004 * sin(a), z + 3.8), 0.9, 0.9);
            }
            let t = m.dome(if w.cloth == 3 || w.cloth == 2 { Mat::Glazing } else { c.metal }, 0.0, 0.0, z + 5.2, d, 0.15, 48);
            m.el(Kind::Ornament, "ribs");
            for k in 0..24 {
                let a = k as f64 / 24.0 * TAU;
                let e = |b: f64| p3((d + 0.12) * cos(b) * (1.0 + 0.036 * sin(b * 2.0)) * cos(a), (d + 0.12) * cos(b) * (1.0 + 0.036 * sin(b * 2.0)) * sin(a), z + 5.2 + (d + 0.12) * 1.0225 * sin(b));
                for i in 0..8 {
                    m.bar(c.trim, e(i as f64 * 0.18), e((i + 1) as f64 * 0.18), 0.22, 0.22);
                }
            }
            m.el(Kind::Ornament, "lantern");
            for k in 0..8 {
                let a = k as f64 / 8.0 * TAU;
                column(m, c.stone, 1.5 * cos(a), 1.5 * sin(a), t - 0.3, 3.0, 0.3, 1, false);
            }
            m.lathe(c.metal, 0.0, 0.0, &[(2.0, t + 2.6), (1.8, t + 3.0), (0.9, t + 4.6), (0.2, t + 5.4), (0.4, t + 6.2), (0.0, t + 8.4)], 16, 0.0, TAU, 1);
            t + 8.4
        }
        4 => {
            // The sand becomes water, with seats around it.
            guard(m, &p, -0.3, z);
            let e = |k: f64| -> Vec<V2> { p.iter().map(|v| p2(v.x * k, v.y * k)).collect() };
            m.el(Kind::Slab, "seats");
            for i in 0..4 {
                m.prism(c.stone, &e(0.95 - 0.04 * i as f64), z, z + 1.3 - 0.4 * i as f64);
            }
            m.prism(Mat::Water, &e(0.79), z, z + 0.14);
            m.el(Kind::Wall, "stair head");
            m.cube(c.stone, -g.core.x, -g.core.y, z, g.core.x, g.core.y, z + 3.2);
            let b = boxed(g.core.x, g.core.y);
            for i in 0..4 {
                let l = along(b[i], b[(i + 1) % 4]);
                let k = max(2.0, (l.l / 3.0).floor()) as usize;
                for j in 0..k {
                    let v = l.flat(l.l * (j as f64 + 0.5) / k as f64, 0.5);
                    column(m, c.trim, v.x, v.y, z, 3.2, 0.42, 2, false);
                }
            }
            m.cube(c.trim, -g.core.x - 1.1, -g.core.y - 1.1, z + 3.2, g.core.x + 1.1, g.core.y + 1.1, z + 3.8);
            m.cube(Mat::Grass, -g.core.x - 0.7, -g.core.y - 0.7, z + 3.8, g.core.x + 0.7, g.core.y + 0.7, z + 3.95);
            z + 4.0
        }
        5 => {
            guard(m, &boxed(x + 1.0, y + 1.0), 0.0, z);
            m.el(Kind::Slab, "roof terrace");
            m.cube(Mat::Whitewash, -x - 1.2, -y - 1.2, z - 0.3, x + 1.2, y + 1.2, z + 0.02);
            m.cube(Mat::Whitewash, -x, -y, z, x * 0.1, -g.core.y - 1.6, z + 0.5);
            m.cube(Mat::Water, -x + 0.3, -y + 0.3, z + 0.5, x * 0.1 - 0.3, -g.core.y - 1.9, z + 0.53);
            m.el(Kind::Wall, "roof pavilion");
            let (a, b) = (g.core.x + 0.4, g.core.y + 0.4);
            m.cube(Mat::Timber, -a, -b, z, a, b, z + 3.4);
            m.cube(Mat::Whitewash, -a - 1.2, -b - 2.4, z + 3.4, min(x + 2.6, a + 7.0), b + 0.8, z + 3.85);
            for v in [min(x + 2.2, a + 6.6)] {
                m.drum(c.metal, v - 0.6, -b - 1.9, 0.09, z, z + 3.4, 8);
                m.drum(c.metal, v - 0.6, b + 0.3, 0.09, z, z + 3.4, 8);
            }
            let was = m.leaves;
            m.leaves = if m.lod == 0 { 900 } else { 60 };
            for k in 0..5 {
                m.tree(x * (0.3 + 0.13 * k as f64), -y + 1.4, z, rng.range(2.6, 4.2), 2, rng);
                m.tree(-x + 1.4, -y + 2.0 * y * (0.45 + 0.1 * k as f64), z, rng.range(2.6, 4.0), 0, rng);
            }
            m.leaves = was;
            z + 3.85
        }
        6 => {
            let e = 3.0;
            let t = m.song_roof(Mat::GlazedTile, -x - e, -y - e, x + e, y + e, z, 0.42, 1.3, 0.0);
            m.el(Kind::Ornament, "finial");
            m.drum(Mat::Gold, 0.0, 0.0, 0.2, t - 1.0, t + 12.0, 8);
            for i in 0..9 {
                m.tube(Mat::Gold, 0.0, 0.0, 0.2, 1.3 - i as f64 * 0.1, t + 1.0 + i as f64, t + 1.2 + i as f64, 16, 0.0, TAU);
            }
            t + 12.0
        }
        7 => {
            let tall = max(26.0, 0.16 * z);
            let spire = |m: &mut Model, sx: f64, sy: f64, r: f64, z: f64, h: f64| {
                m.el(Kind::Roof, "spire");
                m.lathe(c.trim, sx, sy, &[(r, z), (r, z + h * 0.18), (r * 1.2, z + h * 0.19), (r * 0.92, z + h * 0.21), (0.0, z + h)], 8, PI / 8.0, TAU + PI / 8.0, 2);
                for k in 0..8 {
                    let a = PI / 8.0 + k as f64 / 8.0 * TAU;
                    if m.lod == 0 {
                        for j in 0..7 {
                            // Crockets climb the edges.
                            let t = 0.24 + 0.1 * j as f64;
                            let q = r * 0.92 * (1.0 - (t - 0.21) / 0.79) + 0.15;
                            m.bar(c.metal, p3(sx + q * cos(a), sy + q * sin(a), z + h * t), p3(sx + (q + 0.3) * cos(a), sy + (q + 0.3) * sin(a), z + h * t + 0.5), 0.2, 0.2);
                        }
                    }
                }
                m.lathe(c.metal, sx, sy, &[(0.16, z + h - 0.6), (0.3, z + h), (0.0, z + h + 1.8)], 6, 0.0, TAU, 0);
            };
            let r = max(g.core.x, g.core.y) * 0.72;
            spire(m, 0.0, 0.0, r, z, tall);
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                spire(m, sx * (x - 1.2), sy * (y - 1.2), 1.7, z, tall * 0.55);
                m.el(Kind::Beam, "flying buttress");
                for k in 0..6 {
                    let e = |t: f64| p3(lerp(sx * (x - 2.0), sx * r * 0.6, t), lerp(sy * (y - 2.0), sy * r * 0.6, t), z + tall * 0.12 + tall * 0.16 * sin(t * PI / 2.0));
                    m.bar(c.trim, e(k as f64 / 6.0), e((k + 1) as f64 / 6.0), 0.5, 0.7);
                }
            }
            z + tall + 1.8
        }
        _ => {
            let (a, b) = (g.core.x + 0.6, g.core.y + 0.6);
            guard(m, &boxed(x, y), 0.6, z);
            m.el(Kind::Wall, "shrine");
            m.cube(c.stone, -a, -b, z, a, b, z + 5.0);
            m.cube(c.metal, -a - 0.5, -b - 0.5, z + 5.0, a + 0.5, b + 0.5, z + 5.8);
            m.cube(c.stone, -a * 0.7, -b * 0.7, z + 5.8, a * 0.7, b * 0.7, z + 8.6);
            m.cube(c.metal, -a * 0.7 - 0.4, -b * 0.7 - 0.4, z + 8.6, a * 0.7 + 0.4, b * 0.7 + 0.4, z + 9.2);
            for k in 0..14 {
                let l = boxed(x - 0.8, y - 0.8);
                let i = k % 4;
                let t = rng.unit();
                bush(m, p3(lerp(l[i].x, l[(i + 1) % 4].x, t), lerp(l[i].y, l[(i + 1) % 4].y, t), z), rng.range(0.6, 1.2), rng);
            }
            z + 9.2
        }
    };
    m.frame = home;
    top
}

/// A basin above the ground, with water almost to its rim.
fn basin(m: &mut Model, mat: Mat, r: [f64; 4], z: f64) {
    m.el(Kind::Terrain, "basin");
    m.cube(mat, r[0], r[1], -0.1, r[2], r[3], z);
    m.quad(Mat::Water, p3(r[0] + 0.4, r[1] + 0.4, z + 0.015), p3(r[2] - 0.4, r[1] + 0.4, z + 0.015), p3(r[2] - 0.4, r[3] - 0.4, z + 0.015), p3(r[0] + 0.4, r[3] - 0.4, z + 0.015));
}

fn cypress(m: &mut Model, x: f64, y: f64, h: f64) {
    m.el(Kind::Tree, "cypress");
    m.lathe(Mat::Leaf, x, y, &[(0.15, 0.0), (0.5, 0.7), (0.85, h * 0.25), (0.75, h * 0.55), (0.35, h * 0.85), (0.0, h)], 9, 0.0, TAU, 1);
}

fn oval(a: f64, b: f64, n: usize) -> Vec<V2> {
    (0..n).map(|i| p2(a * cos(i as f64 / n as f64 * TAU), b * sin(i as f64 / n as f64 * TAU))).collect()
}

/// What stands around the foot of the tower. Returns how far it reaches.
fn foot(m: &mut Model, sort: usize, c: &Cloth, r: V2, h: f64, rng: &mut Rng) -> V2 {
    m.storey = 0;
    match sort {
        0 => {
            // Three rows of arches around a court, with seats on the inside.
            let n = 64;
            let tier = 7.2;
            let (ia, ib) = (r.x + 11.0, r.y + 11.0);
            let (oa, ob) = (ia + 15.0, ib + 15.0);
            let p = oval(oa, ob, n);
            for t in 0..3 {
                m.storey = t as i32;
                for i in 0..n {
                    let (a, b) = (p[i], p[(i + 1) % n]);
                    let l = along(a, b);
                    let o = Open { u: l.l / 2.0, w: l.l * 0.62, sill: 0.0, head: tier * 0.74, top: Top::Round, fill: Fill::Void };
                    let zt = t as f64 * tier;
                    m.wall(Kind::Wall, c.stone, a, b, zt, tier, 1.4, &[o]);
                    m.archivolt(c.trim, a, b, zt, &o, 0.7, 0.85, 0.32);
                    let at = l.flat(0.0, 0.95);
                    column(m, c.trim, at.x, at.y, zt, tier * 0.86, 0.85, t as u8 + 1, t == 0);
                    m.el(Kind::Ornament, "cornice");
                    m.block(c.trim, &l, -0.1, l.l + 0.1, 0.7, 1.5, zt + tier * 0.86, zt + tier * 0.98);
                    if t > 0 {
                        m.block(c.trim, &l, l.l * 0.19, l.l * 0.81, -0.1, 0.1, zt, zt + 1.1);
                    }
                }
                m.el(Kind::Slab, "gallery");
                shelf(m, c.stone, &spread(&p, -5.0), 0.0, 5.0, (t + 1) as f64 * tier - 0.4, (t + 1) as f64 * tier);
            }
            m.storey = 0;
            m.check("guard.height", 1.1, 1.067, false);
            m.el(Kind::Slab, "seats");
            let rows = 18;
            let mut net = Vec::new();
            for i in 0..rows {
                let zt = 1.2 + (3.0 * tier - 1.2) * (i as f64 + 1.0) / rows as f64;
                for s in 0..2 {
                    let k = (i + s) as f64 / rows as f64;
                    let mut line = Vec::new();
                    for j in 0..n + 1 {
                        let a = j as f64 / n as f64 * TAU;
                        line.push(p3(lerp(ia, oa - 4.6, k) * cos(a), lerp(ib, ob - 4.6, k) * sin(a), zt));
                    }
                    net.push(line);
                }
            }
            m.grid(c.trim, &net, true, 0);
            m.el(Kind::Wall, "court wall");
            let low = oval(ia, ib, n);
            for i in 0..n {
                // The court opens to the four sides.
                if i % (n / 4) < 2 || i % (n / 4) > n / 4 - 3 {
                    continue;
                }
                let l = along(low[i], low[(i + 1) % n]);
                m.block(c.stone, &l, 0.0, l.l, -0.3, 0.3, 0.0, 1.3);
            }
            guard(m, &spread(&p, -0.6), 0.0, 3.0 * tier);
            for (x0, y0, x1, y1) in [(-3.0, -ob, 3.0, -r.y), (-3.0, r.y, 3.0, ob), (-oa, -2.0, -r.x, 2.0), (r.x, -2.0, oa, 2.0)] {
                m.el(Kind::Bridge, "bridge to the galleries");
                m.cube(c.trim, x0, y0, 2.0 * tier - 0.5, x1, y1, 2.0 * tier);
            }
            p2(oa + 2.0, ob + 2.0)
        }
        1 => {
            let far = max(r.x, r.y) + 26.0;
            let n = 8;
            let mut p = Vec::new();
            for i in 0..n {
                let a = -PI / 2.0 - PI / n as f64 + i as f64 / n as f64 * TAU;
                let k = far * rng.range(0.96, 1.08);
                p.push(p2(k * cos(a), k * sin(a)));
            }
            let high = 11.0;
            for i in 0..n {
                let (a, b) = (p[i], p[(i + 1) % n]);
                let l = along(a, b);
                let gate = i % 4 == 0;
                let mut o = Vec::new();
                if gate {
                    o.push(Open { u: l.l / 2.0, w: 5.0, sill: 0.0, head: 6.8, top: Top::Pointed, fill: Fill::Void });
                }
                m.wall(Kind::Wall, c.stone, a, b, 0.0, high, 2.4, &o);
                m.el(Kind::Slab, "wall walk");
                m.block(c.stone, &l, 0.0, l.l, -3.4, -1.2, high - 0.5, high);
                merlons(m, c.stone, a, b, high, 1.15, 0.5);
                if gate {
                    for s in [-1.0, 1.0] {
                        let q = l.flat(l.l / 2.0 + s * 5.6, 1.2);
                        round_tower(m, c.stone, q.x, q.y, 3.2, high + 6.0, true);
                    }
                    m.el(Kind::Wall, "gatehouse");
                    m.block(c.stone, &l, l.l / 2.0 - 4.6, l.l / 2.0 + 4.6, -4.0, 1.5, high, high + 4.2);
                    m.el(Kind::Bridge, "bridge over the moat");
                    m.block(Mat::DarkTimber, &l, l.l / 2.0 - 2.4, l.l / 2.0 + 2.4, 1.2, 14.0, 0.62, 0.86);
                }
                round_tower(m, c.stone, a.x, a.y, 4.4, high + 7.0, i % 2 == 0);
            }
            m.el(Kind::Terrain, "moat");
            let (a, b) = (far * 1.14, far * 1.14 + 9.0);
            m.tube(c.stone, 0.0, 0.0, a - 0.6, a, -0.2, 0.7, 72, 0.0, TAU);
            m.tube(Mat::Water, 0.0, 0.0, a, b, -0.2, 0.63, 72, 0.0, TAU);
            m.tube(c.stone, 0.0, 0.0, b, b + 0.6, -0.2, 0.7, 72, 0.0, TAU);
            // Halls against the wall, inside.
            for i in [1, 3, 5, 7] {
                let l = along(p[i], p[(i + 1) % n]);
                m.el(Kind::Wall, "hall");
                let (u0, u1) = (l.l * 0.22, l.l * 0.78);
                m.block(Mat::Plaster, &l, u0, u1, -9.0, -1.2, 0.0, 5.4);
                m.el(Kind::Roof, "hall roof");
                m.quad(c.roof, l.at(u0 - 0.4, -9.8, 4.9), l.at(u0 - 0.4, -1.2, 9.4), l.at(u1 + 0.4, -1.2, 9.4), l.at(u1 + 0.4, -9.8, 4.9));
                m.quad(c.roof, l.at(u0 - 0.4, -9.8, 4.8), l.at(u1 + 0.4, -9.8, 4.8), l.at(u1 + 0.4, -1.2, 9.3), l.at(u0 - 0.4, -1.2, 9.3));
                for k in 0..5 {
                    let u = lerp(u0, u1, (k as f64 + 0.5) / 5.0);
                    m.block(Mat::Glass, &l, u - 0.5, u + 0.5, -9.05, -9.0, 1.4, 3.8);
                }
            }
            p2(b + 1.0, b + 1.0)
        }
        2 => {
            let (x, y) = (r.x + 11.0, r.y + 11.0);
            let tall = 3.0 * h;
            let steps = 5;
            m.el(Kind::Stair, "crepidoma");
            m.check("order.steps", (steps % 2) as f64, 1.0, false);
            for i in 0..steps {
                let o = 4.4 - 0.75 * i as f64;
                let k = i as f64 * 0.17;
                for (x0, y0, x1, y1) in [(-x - o, -y - o, x + o, -r.y - 0.5), (-x - o, r.y + 0.5, x + o, y + o), (-x - o, -r.y - 0.5, -r.x - 0.5, r.y + 0.5), (r.x + 0.5, -r.y - 0.5, x + o, r.y + 0.5)] {
                    m.cube(c.stone, x0, y0, k, x1, y1, k + 0.17);
                }
            }
            let z = steps as f64 * 0.17;
            for (d, near) in [(0.0, true), (5.0, false)] {
                let e = boxed(x - d, y - d);
                for i in 0..4 {
                    let l = along(e[i], e[(i + 1) % 4]);
                    let k = max(4.0, (l.l / 4.8 + 0.5).floor()) as usize;
                    for j in 0..k {
                        let v = l.flat(l.l * j as f64 / k as f64, 0.0);
                        column(m, c.stone, v.x, v.y, z, tall - 2.4 - z, 1.25, if d > 0.0 { 2 } else { 3 }, near);
                    }
                }
            }
            m.entablature(c.stone, -x - 0.6, -y - 0.6, x + 0.6, y + 0.6, tall - 2.4, 2.4, 1.3, true);
            m.el(Kind::Slab, "roof of the stoa");
            for (x0, y0, x1, y1) in [(-x, -y, x, -r.y - 0.4), (-x, r.y + 0.4, x, y), (-x, -r.y - 0.4, -r.x - 0.4, r.y + 0.4), (r.x + 0.4, -r.y - 0.4, x, r.y + 0.4)] {
                m.cube(c.trim, x0, y0, tall - 0.6, x1, y1, tall);
                m.cube(Mat::Grass, x0 + 1.2, y0 + 1.2, tall, x1 - 1.2, y1 - 1.2, tall + 0.2);
            }
            guard(m, &boxed(x + 0.6, y + 0.6), 0.0, tall);
            p2(x + 5.0, y + 5.0)
        }
        3 | 4 => {
            // Terraces that step down on all sides, as white slabs with pools
            // or as planted steps.
            let villa = sort == 3;
            let tiers = if villa { 3 } else { 5 };
            let step = if villa { 8.5 } else { 5.0 };
            for t in 0..tiers {
                m.storey = t as i32;
                let out = step * (tiers - t) as f64;
                let (dx, dy) = if villa { (rng.range(-2.5, 2.5), rng.range(-2.5, 2.5)) } else { (0.0, 0.0) };
                let (x0, y0, x1, y1) = (-r.x - out + dx, -r.y - out + dy, r.x + out + dx, r.y + out + dy);
                let (z0, z1) = (t as f64 * h, (t + 1) as f64 * h);
                let e = vec![p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)];
                if villa {
                    m.el(Kind::CurtainWall, "terrace house");
                    let q = spread(&e, -2.4);
                    for i in 0..4 {
                        let l = along(q[i], q[(i + 1) % 4]);
                        m.block(Mat::Glazing, &l, 0.0, l.l, -0.06, 0.0, z0, z1 - 0.4);
                        let k = (l.l / 5.0) as usize;
                        for j in 0..k + 1 {
                            let u = l.l * j as f64 / k as f64;
                            m.block(if j % 3 == 0 { c.stone } else { c.metal }, &l, u - 0.12, u + 0.12, 0.0, if j % 3 == 0 { 1.4 } else { 0.1 }, z0, z1 - 0.4);
                        }
                    }
                } else {
                    m.el(Kind::Wall, "step");
                    for i in 0..4 {
                        let l = along(e[i], e[(i + 1) % 4]);
                        let k = max(3.0, (l.l / 5.0).floor()) as usize;
                        let open: Vec<Open> = (0..k).map(|j| Open { u: l.l * (j as f64 + 0.5) / k as f64, w: 2.6, sill: 0.4, head: h - 0.9, top: Top::Round, fill: Fill::Window(2, 2) }).collect();
                        m.wall(Kind::Wall, c.stone, e[i], e[(i + 1) % 4], z0, h, 0.7, &open);
                    }
                }
                m.el(Kind::Slab, "terrace");
                let mat = if villa { Mat::Whitewash } else { c.trim };
                m.cube(mat, x0 - 0.3, y0 - 0.3, z1 - 0.4, x1 + 0.3, y1 + 0.3, z1);
                guard(m, &e, 0.1, z1);
                if villa {
                    for s in 0..4 {
                        if rng.chance(0.7) {
                            let l = along(e[s], e[(s + 1) % 4]);
                            let u = rng.range(0.1, 0.5) * l.l;
                            let w = l.l * rng.range(0.24, 0.42);
                            m.el(Kind::Slab, "pool");
                            m.block(Mat::Whitewash, &l, u, u + w, -5.4, -0.2, z1, z1 + 0.45);
                            m.block(Mat::Water, &l, u + 0.3, u + w - 0.3, -5.1, -0.45, z1 + 0.45, z1 + 0.48);
                        }
                    }
                }
                m.el(Kind::Tree, "terrace planting");
                for i in 0..4 {
                    let l = along(e[i], e[(i + 1) % 4]);
                    let k = (l.l / if villa { 11.0 } else { 2.2 }) as usize;
                    for j in 0..k {
                        let q = l.at(l.l * (j as f64 + rng.unit()) / k as f64, -rng.range(1.0, 1.9), z1);
                        bush(m, q, rng.range(0.6, 1.2), rng);
                    }
                }
            }
            m.storey = 0;
            let out = step * tiers as f64 + 3.0;
            if !villa {
                // The great stair, in flights with landings.
                m.el(Kind::Stair, "great stair");
                let n = 24 * tiers;
                let rise = tiers as f64 * h / n as f64;
                let run = out / n as f64 * 1.5;
                for i in 0..n {
                    let y0 = -r.y - 1.5 * out + i as f64 * run;
                    m.cube(c.trim, -4.0, y0, 0.0, 4.0, -r.y - step, (i + 1) as f64 * rise);
                }
            }
            p2(r.x + out, r.y + if villa { out } else { out * 1.55 })
        }
        5 => {
            let (x, y) = (r.x + 18.0, r.y + 18.0);
            let deep = 7.0;
            for i in 0..4 {
                let (o, e) = (boxed(x, y), boxed(x - deep, y - deep));
                let l = along(o[i], o[(i + 1) % 4]);
                let k = max(4.0, (l.l / 6.5).floor()) as usize;
                let win: Vec<Open> = (0..k).map(|j| if j == k / 2 { Open { u: l.l * (j as f64 + 0.5) / k as f64, w: 3.4, sill: 0.0, head: 5.2, top: Top::Pointed, fill: Fill::Void } } else { Open { u: l.l * (j as f64 + 0.5) / k as f64, w: 1.6, sill: 1.6, head: 5.2, top: Top::Pointed, fill: Fill::Window(2, 3) } }).collect();
                m.wall(Kind::Wall, c.stone, o[i], o[(i + 1) % 4], 0.0, 7.0, 0.9, &win);
                // The arcade walks around the court, and the walk is open.
                let q = along(e[(i + 1) % 4], e[i]);
                let k = max(4.0, (q.l / 4.2).floor()) as usize;
                let arch: Vec<Open> = (0..k).map(|j| Open { u: q.l * (j as f64 + 0.5) / k as f64, w: q.l / k as f64 - 0.8, sill: 0.0, head: 5.0, top: Top::Round, fill: Fill::Void }).collect();
                m.wall(Kind::Wall, c.trim, e[(i + 1) % 4], e[i], 0.0, 6.4, 0.7, &arch);
                m.el(Kind::Roof, "cloister roof");
                let p = |u: V2, z: f64| p3(u.x, u.y, z);
                let big = boxed(x + 0.8, y + 0.8);
                let mid = boxed(x - deep / 2.0, y - deep / 2.0);
                let sm = boxed(x - deep - 0.8, y - deep - 0.8);
                let j = (i + 1) % 4;
                m.quad(c.roof, p(big[i], 6.7), p(big[j], 6.7), p(mid[j], 9.2), p(mid[i], 9.2));
                m.quad(c.roof, p(mid[i], 9.2), p(mid[j], 9.2), p(sm[j], 6.2), p(sm[i], 6.2));
                m.quad(Mat::Timber, p(big[j], 6.6), p(big[i], 6.6), p(sm[i], 6.1), p(sm[j], 6.1));
                m.roof_rule(c.roof, 0.58);
                let v = o[i];
                m.el(Kind::Wall, "corner tower");
                m.cube(c.stone, v.x - 3.4, v.y - 3.4, 0.0, v.x + 3.4, v.y + 3.4, 15.0);
                m.hip(c.roof, v.x - 3.4, v.y - 3.4, v.x + 3.4, v.y + 3.4, 15.0, 1.4, 0.6);
            }
            p2(x + 4.5, y + 4.5)
        }
        _ => r,
    }
}

/// A whole villa with rooms, and its pool, on a lot in the grounds.
fn villa(m: &mut Model, st: &planned::Style, h: &home::Home, p: &home::Plans, x: f64, y: f64, turn: f64, rng: &mut Rng) {
    let was = m.base;
    m.base = Frame { x, y, z: 0.0, c: cos(turn), s: sin(turn) };
    m.place(0.0, 0.0, 0.0, 0.0);
    let n = m.storeys.len();
    home::raise(m, st, h, p, rng);
    m.storeys.truncate(n);
    m.storey = 0;
    basin(m, Mat::Limestone, [-6.0, p.d / 2.0 + 5.0, 6.0, p.d / 2.0 + 10.0], 0.64);
    m.el(Kind::Slab, "pool terrace");
    m.cube(Mat::Limestone, -8.0, p.d / 2.0 + 0.3, 0.0, 8.0, p.d / 2.0 + 4.6, 0.14);
    m.el(Kind::Column, "pergola");
    for i in 0..5 {
        let u = -8.0 + 4.0 * i as f64;
        column(m, Mat::Marble, u, p.d / 2.0 + 11.2, 0.0, 3.0, 0.36, 2, false);
        m.cube(Mat::Timber, u - 0.1, p.d / 2.0 + 10.4, 3.0, u + 0.1, p.d / 2.0 + 14.0, 3.2);
        column(m, Mat::Marble, u, p.d / 2.0 + 13.4, 0.0, 3.0, 0.36, 2, false);
    }
    m.base = was;
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// Types that can be planted on or beside a host.
pub fn grafts(kind: &str) -> bool {
    match catalogue::entry(kind) {
        Some(e) => e.group != "Interiors" && ![ "fusion", "composed", "city", "shenzhen", "metropolis", "space-station", "space-elevator", "sky-city", "arcology", "town", "dream-city", "real-city" ].contains(&e.id),
        None => false,
    }
}

/// What a seed plants, and where it likes to go: 0 roof, 1 sky, 2 ground.
const PLANTS: &[(&str, usize)] = &[
    ("temple-doric", 0), ("temple-ionic", 0), ("temple-corinthian", 0), ("pantheon", 1), ("castle", 1), ("cathedral", 1), ("villa", 0), ("luxury", 0), ("estate", 1), ("amphitheatre", 1),
    ("glasshouse", 0), ("geodesic", 0), ("shell", 1), ("sails", 1), ("riad", 0), ("lighthouse", 0), ("windmill", 0), ("village-trulli", 1), ("village-japanese", 1), ("village-mediterranean", 1),
    ("house", 0), ("farmhouse", 1), ("domus", 1), ("arch", 2), ("aqueduct", 2), ("freeform", 1), ("stave-church", 0), ("pavilion", 1), ("camp-steppe", 1), ("ziggurat", 2),
    ("stadium", 2), ("church", 1), ("hotel", 1), ("minka", 0), ("longhouse", 0), ("step-pyramid", 2),
];

struct Graft {
    part: compose::Part,
    kind: String,
    place: usize,
}

/// Reads `castle@sky,house*2@ground,temple-ionic:4@roof/marble`.
fn read(text: &str, seed: u64) -> Vec<Graft> {
    let mut out = Vec::new();
    let mut much = 0;
    for word in text.split(',') {
        let (mut ask, mut place) = (String::new(), 9);
        for (i, bit) in word.trim().split('@').enumerate() {
            if i == 0 {
                ask = bit.to_string();
                continue;
            }
            for (n, name) in ["roof", "sky", "ground"].iter().enumerate() {
                if bit.starts_with(name) {
                    place = n;
                    ask.push_str(&bit[name.len()..]);
                }
            }
        }
        for one in compose::read(&ask, seed + out.len() as u64 * 13, &grafts) {
            if out.len() >= 8 {
                break;
            }
            let spec = catalogue::parse(&one);
            let kind = spec.kind;
            // A host carries only so much detail.
            if let Some(mut part) = compose::part(&one, 58.0) {
                // Compact castles can lose a whole wing to the stairs. For a
                // generated seed only, try another complete castle within the
                // same platform and triangle limits. Keep explicit designs.
                if kind == "castle-grown" && !ask.split('/').next().unwrap_or("").contains(':')
                    && part.model.checks.iter().any(|c| c.rule == "castle.household" && c.failed > 0) {
                    let limit = match place { 0 => 60.0, 1 => 64.0, _ => 58.0 };
                    for turn in 1..=4u64 {
                        let next = spec.seed.wrapping_add(turn * 1_000_003);
                        let retry = format!("kind={kind};seed={next};moves={}", spec.moves);
                        if let Some(other) = compose::part(&retry, 58.0) {
                            let q = size(&other);
                            if max(q.x, q.y) <= limit && much + other.model.triangles() <= 620_000
                                && other.model.checks.iter().any(|c| c.rule == "castle.household" && c.tested > 0)
                                && other.model.checks.iter().all(|c| c.failed == 0) {
                                part = other;
                                break;
                            }
                        }
                    }
                }
                much += part.model.triangles();
                if much > 620_000 {
                    much -= part.model.triangles();
                    continue;
                }
                out.push(Graft { part, kind, place });
            }
        }
    }
    out
}

fn size(p: &compose::Part) -> V2 {
    p2((p.lot[2] - p.lot[0]) / 2.0, (p.lot[3] - p.lot[1]) / 2.0)
}

/// A platform with a planted rim, for a part to stand on.
fn deck(m: &mut Model, c: &Cloth, at: V2, q: V2, z: f64) {
    m.el(Kind::Slab, "sky deck");
    let e = |k: f64, zz: f64| -> [V3; 4] { [p3(at.x - q.x - k, at.y - q.y - k, zz), p3(at.x + q.x + k, at.y - q.y - k, zz), p3(at.x + q.x + k, at.y + q.y + k, zz), p3(at.x - q.x - k, at.y + q.y + k, zz)] };
    // A hull that is deep in the middle and thin at the rim.
    let (a, b, d) = (e(3.0, z), e(3.0, z - 1.0), e(-min(q.x, q.y) * 0.45, z - 5.0));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(c.trim, b[i], b[j], a[j], a[i]);
        m.quad(c.metal, d[i], d[j], b[j], b[i]);
    }
    m.quad(c.metal, d[3], d[2], d[1], d[0]);
    m.quad(Mat::Paving, a[0], a[1], a[2], a[3]);
    let rim: Vec<V2> = vec![p2(at.x - q.x, at.y - q.y), p2(at.x + q.x, at.y - q.y), p2(at.x + q.x, at.y + q.y), p2(at.x - q.x, at.y + q.y)];
    guard(m, &rim, 2.0, z);
    let mut rng = Rng::new((q.x * 100.0) as u64 + 5);
    m.el(Kind::Tree, "rim planting");
    for i in 0..4 {
        let l = along(rim[i], rim[(i + 1) % 4]);
        let k = (l.l / 3.0) as usize;
        for j in 0..k {
            bush(m, l.at(l.l * (j as f64 + 0.5) / k as f64, 1.0, z), rng.range(0.6, 1.1), &mut rng);
        }
    }
}

/// A leg of four posts with braces, from the ground to a deck.
fn leg(m: &mut Model, mat: Mat, x: f64, y: f64, z: f64, w: f64) {
    m.el(Kind::Column, "mega column");
    let e = [(-w, -w), (w, -w), (w, w), (-w, w)];
    for (a, b) in e.iter() {
        m.bar(mat, p3(x + a, y + b, 0.0), p3(x + a, y + b, z), 0.9, 0.9);
    }
    let n = max(1.0, (z / (w * 4.0)).floor()) as usize;
    for k in 0..n {
        let (z0, z1) = (z * k as f64 / n as f64, z * (k + 1) as f64 / n as f64);
        for i in 0..4 {
            let (a, b) = (e[i], e[(i + 1) % 4]);
            m.bar(mat, p3(x + a.0, y + a.1, z0), p3(x + b.0, y + b.1, z1), 0.4, 0.4);
            m.bar(mat, p3(x + b.0, y + b.1, z0), p3(x + a.0, y + a.1, z1), 0.4, 0.4);
            m.bar(mat, p3(x + a.0, y + a.1, z1), p3(x + b.0, y + b.1, z1), 0.4, 0.4);
        }
    }
}

pub fn build(m: &mut Model, words: &str, parts: &str, wide: f64, floors: usize, seed: u64, rng: &mut Rng) -> f64 {
    // One number names the whole design: the tower counts fastest.
    let (mut text, mut own) = (String::new(), String::new());
    for w in words.split(',') {
        let w = w.trim();
        if let Ok(n) = w.parse::<u64>() {
            let n = if n > 0 { n - 1 } else { 0 };
            text = format!("{},{}", text, n / moves::count() + 1);
            own = format!("{},{}", own, n % moves::count() + 1);
        } else {
            text = format!("{},{}", text, w);
            own = format!("{},{}", own, w);
        }
    }
    let p = GRAMMAR.design(&GRAMMAR.read(&text), &fit, rng);
    let mut lock = moves::read(&own, moves::OPEN);
    let set = |l: &mut moves::Lock, family: usize, i: usize| {
        if l.pick[family].is_none() {
            l.pick[family] = Some(i);
        }
    };
    let k = rng.unit();
    set(&mut lock, moves::JOIN, if p[6] == 4 { [1, 1, 2, 3][rng.below(4)] } else { 0 });
    // Skins that are nets around the whole tower would hide the walls.
    set(&mut lock, moves::SKIN, [0, 1, 2, 3, 4, 5, 7, 13, 14, 16, 17][rng.below(11)]);
    set(&mut lock, moves::CUT, if k < 0.7 { 0 } else { 6 });
    set(&mut lock, moves::MOTION, [0, 0, 1, 1, 3, 4, 2, 7, 9, 5][rng.below(10)]);
    set(&mut lock, moves::RISE, [0, 0, 1, 4, 6, 6, 11, 13, 5, 8][rng.below(10)]);
    set(&mut lock, moves::PLAN, [0, 0, 2, 3, 4, 7, 8, 8, 10, 12, 1][rng.below(11)]);
    let c = cloth(p[8]);
    let homes = rng.chance(0.35);
    let h = if homes { 3.5 } else { 4.0 };
    let wish = tower::Wish { floors, width: wide, homes, lock, reach: wide * 1.35 + 12.0, podium: (if p[0] == 6 { 3 } else { 0 }, wide * 0.5 + 15.0, wide * 0.5 + 13.0) };
    // What a recipe plants, or what the seed does.
    let mut wants = parts.to_string();
    if read_none(parts) && rng.chance(0.45) {
        let (a, b) = (PLANTS[rng.below(PLANTS.len())], PLANTS[rng.below(PLANTS.len())]);
        wants = format!("{}@{}", a.0, ["roof", "sky", "ground"][a.1]);
        if rng.chance(0.4) && a.1 != b.1 {
            wants = format!("{},{}@{}", wants, b.0, ["roof", "sky", "ground"][b.1]);
        }
    }
    let mut list = read(&wants, seed);
    let mut next = 0;
    let (mut on_roof, mut in_sky) = (0, 0);
    for g in list.iter_mut() {
        if g.place == 9 {
            g.place = next % 3;
            next += 1;
        }
        let q = size(&g.part);
        if g.place == 0 && (on_roof > 0 || max(q.x, q.y) > 60.0) {
            g.place = 1;
        }
        if g.place == 1 && (in_sky > 1 || max(q.x, q.y) > 64.0) {
            g.place = 2;
        }
        on_roof += if g.place == 0 { 1 } else { 0 };
        in_sky += if g.place == 1 { 1 } else { 0 };
    }
    let turn = rng.range(0.0, TAU);
    let mixed = rng.next();
    m.place(0.0, 0.0, 0.0, 0.0);
    let mut top = planned::dressed(m, &wish, rng, &mut |genes: &mut Vec<Gene>| {
        let mut much = 0.0;
        for g in genes.iter() {
            much += g.floors as f64 * g.width;
        }
        let step = limit(root(much / 4200.0), 1.0, 1.9);
        for (i, g) in genes.iter_mut().enumerate() {
            let n = g.floors as f64;
            let head = if on_roof > 0 && i == 0 { 0 } else { p[5] };
            let high = [0, 2, 2, 2, 2, 3, 4, 3, 4][head];
            let e2 = g.floors - if g.floors > 11 { high } else { 1 };
            let e0 = max(2.0, (n * (0.2 + 0.14 * dice(1, 2, mixed))).floor()) as usize;
            let e1 = max(e0 as f64 + 2.0, (n * (0.52 + 0.16 * dice(3, 4, mixed))).floor()) as usize;
            // A second tower wears the same walls in another order.
            let t = [p[1], p[2], p[3]];
            g.wear = Some(Wear {
                tongue: [t[i % 3], t[(i + 1) % 3], t[(i + 2) % 3]], ends: [e0, min(e1 as f64, e2 as f64 - 1.0) as usize, e2],
                joint: p[4], head, cloth: p[8], turn, step, seed: mixed ^ i as u64 * 991,
            });
        }
    });
    let (genes, tops) = (top.1, top.0);
    let mut high = tops;
    m.storey = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
    // How much ground the towers take.
    let mut r = p2(8.0, 8.0);
    let mut wide_all = p2(8.0, 8.0);
    for g in genes.iter() {
        for lv in 0..10 {
            for v in g.edge(lv as f64 / 9.0 * (g.floors as f64 - 0.1), true).iter() {
                let q = p2(size_of(v.x + g.home.x), size_of(v.y + g.home.y));
                wide_all = p2(max(wide_all.x, q.x), max(wide_all.y, q.y));
                if lv < 3 {
                    r = p2(max(r.x, q.x), max(r.y, q.y));
                }
            }
        }
        if g.podium.0 > 0 {
            r = p2(max(r.x, g.podium.1 + size_of(g.home.x)), max(r.y, g.podium.2 + size_of(g.home.y)));
        }
    }
    let r = p2(r.x + 2.6, r.y + 2.6);
    m.storey = 0;
    let far = foot(m, p[0], &c, r, h, rng);
    m.storey = 0;
    // The next free ground to the east, west and north.
    let mut free = [far.x + 6.0, far.x + 6.0, far.y + 6.0];
    // Decks in the sky stand behind the tower on two legs.
    let g0 = genes[0].clone();
    let mut skies = 0;
    for g in list.iter() {
        let q = size(&g.part);
        if g.place == 0 {
            let z = tops + 3.0 + 0.22 * max(q.x, q.y);
            let end = g0.edge(g0.floors as f64 - 0.01, true);
            let at = g0.centre(g0.floors as f64 - 0.01);
            let at = p2(at.x + g0.home.x, at.y + g0.home.y);
            m.el(Kind::Beam, "flare under the deck");
            let foot_z = tops - 0.2;
            for i in 0..end.len() {
                let j = (i + 1) % end.len();
                let up = |v: V2| {
                    let (dx, dy) = (v.x + g0.home.x - at.x, v.y + g0.home.y - at.y);
                    let k = 0.9 / max(max(size_of(dx) / q.x, size_of(dy) / q.y), 1e-6);
                    p3(at.x + dx * k, at.y + dy * k, z - 1.2)
                };
                let lo = |v: V2| p3(v.x + g0.home.x, v.y + g0.home.y, foot_z);
                if i % 2 == 0 {
                    m.bar(c.trim, lo(end[i]), up(end[i]), 0.7, 0.7);
                }
                m.quad(Mat::Glazing, lo(end[i]), lo(end[j]), up(end[j]), up(end[i]));
            }
            deck(m, &c, at, q, z);
            compose::set(m, &g.part, p3(at.x, at.y, z + 0.05), 1.0);
            high = max(high, z + g.part.model.focus.map_or(12.0, |b| b[5]));
        } else if g.place == 1 {
            let level = (g0.floors as f64 * [0.42, 0.7][skies % 2]).floor();
            let z = 0.3 + level * h;
            let mut reach = 0.0;
            for v in g0.edge(level, true).iter() {
                reach = max(reach, if skies == 0 { v.y } else { size_of(v.x) });
            }
            // Clear of the tower, and of everything around its foot.
            let (at, legs) = if skies == 0 {
                let y = reach + g0.home.y + q.y + 7.0;
                (p2(g0.home.x, y), vec![p2(g0.home.x - q.x * 0.8, max(y + q.y * 0.8, far.y + 5.0)), p2(g0.home.x + q.x * 0.8, max(y + q.y * 0.8, far.y + 5.0))])
            } else {
                let x = -(wide_all.x + q.x + 7.0);
                (p2(x, 0.0), vec![p2(min(x - q.x * 0.8, -far.x - 5.0), -q.y * 0.8), p2(min(x - q.x * 0.8, -far.x - 5.0), q.y * 0.8)])
            };
            let bridge = |m: &mut Model, a: V2, b: V2| {
                m.el(Kind::Bridge, "way to the sky deck");
                let l = along(a, b);
                m.block(c.trim, &l, 0.0, l.l, -3.0, 3.0, z - 0.8, z);
                m.block(Mat::Glass, &l, 0.0, l.l, -3.0, -2.96, z, z + 1.1);
                m.block(Mat::Glass, &l, 0.0, l.l, 2.96, 3.0, z, z + 1.1);
            };
            if skies == 0 {
                bridge(m, p2(g0.home.x, g0.home.y + g0.centre(level).y + 4.0), p2(at.x, at.y - q.y));
            } else {
                bridge(m, p2(g0.home.x + g0.centre(level).x - 4.0, 0.0), p2(at.x + q.x, 0.0));
            }
            m.check("guard.height", 1.1, 1.067, false);
            deck(m, &c, at, q, z);
            for v in legs.iter() {
                let foot_out = p2(limit(v.x, at.x - q.x, at.x + q.x), limit(v.y, at.y - q.y, at.y + q.y));
                if dist2(*v, foot_out) > 1.0 {
                    m.el(Kind::Beam, "outrigger");
                    m.bar(c.metal, p3(v.x, v.y, z - 5.0), p3(foot_out.x, foot_out.y, z - 2.0), 1.6, 2.4);
                }
                leg(m, c.metal, v.x, v.y, z - 4.0, 2.2);
                if skies == 0 {
                    free[2] = max(free[2], v.y + 8.0);
                } else {
                    free[1] = max(free[1], -v.x + 8.0);
                }
            }
            // Rakers from the tower share the load.
            m.el(Kind::Beam, "raker");
            for s in [-1.0, 1.0] {
                let low = z - max(q.x, q.y) * 0.9;
                if low > 12.0 {
                    let (a, b) = if skies == 0 { (p3(g0.home.x + s * 5.0, g0.home.y + g0.centre(level).y + reach * 0.6, low), p3(at.x + s * q.x * 0.6, at.y, z - 4.0)) } else { (p3(-reach * 0.6 + g0.home.x, s * 5.0, low), p3(at.x, s * q.y * 0.6, z - 4.0)) };
                    m.bar(c.metal, a, b, 1.3, 1.3);
                }
            }
            compose::set(m, &g.part, p3(at.x, at.y, z + 0.05), 1.0);
            high = max(high, z + g.part.model.focus.map_or(12.0, |b| b[5]));
            skies += 1;
        }
    }
    let mut front = far.y + 6.0;
    // Company on both sides.
    match p[6] {
        1 => {
            let mut hm = home::preset("luxury", 17.0, 4, 3, 2, &Vec::new(), home::fabric(""));
            let st = dwell::style(&dwell::design(&{ let mut l = dwell::read(""); l[dwell::LINE] = Some(0); l }, 0.1, rng), hm.fabric.span);
            hm.shape = home::Shape::Block;
            let effort = if m.lod == 0 { 4000 } else { 400 };
            let mut plan = home::plan(&hm, effort, rng);
            for _ in 0..3 {
                if plan.broken > 0 && m.lod == 0 {
                    let other = home::plan(&hm, effort, rng);
                    if other.broken < plan.broken {
                        plan = other;
                    }
                }
            }
            let half = max(plan.w, plan.d) / 2.0 + 16.0;
            for (sx, sy) in [(-1.0, -0.55), (1.0, -0.55), (-1.0, 0.55), (1.0, 0.55)] {
                let x = free[if sx > 0.0 { 0 } else { 1 }] + plan.w / 2.0 + 4.0;
                villa(m, &st, &hm, &plan, sx * x, sy * 2.0 * half, 0.0, rng);
            }
            free[0] += plan.w + 12.0;
            free[1] += plan.w + 12.0;
        }
        2 => {
            for (i, s) in [1.0, -1.0].iter().enumerate() {
                let x = free[i] + 34.0;
                let (a, b) = (p2(s * (far.x - 2.0), 0.0), p2(s * x, 0.0));
                let l = dist2(a, b);
                let n = max(2.0, (l / 8.0).floor()) as usize;
                let o: Vec<Open> = (0..n).map(|j| Open { u: l * (j as f64 + 0.5) / n as f64, w: l / n as f64 - 1.8, sill: 0.0, head: 12.6, top: Top::Round, fill: Fill::Void }).collect();
                m.wall(Kind::Bridge, c.stone, a, b, 0.0, 14.0, 4.4, &o);
                for side in [-2.2, 2.2] {
                    merlons(m, c.stone, p2(a.x, side), p2(b.x, side), 14.0, 0.2, 0.4);
                }
                let k = 9.0;
                m.el(Kind::Wall, "keep");
                let e = boxed(k, k);
                let was = m.seat(s * (x + k), 0.0, 0.0, 0);
                for t in 0..5 {
                    for j in 0..4 {
                        let win: Vec<Open> = (0..3).map(|q| Open { u: k * 2.0 * (q as f64 + 0.5) / 3.0, w: if t == 0 { 0.3 } else { 1.1 }, sill: 1.8, head: 4.2, top: Top::Round, fill: Fill::Window(2, 2) }).collect();
                        m.wall(Kind::Wall, c.stone, e[j], e[(j + 1) % 4], t as f64 * 6.0, 6.0, 1.6, &win);
                    }
                }
                m.el(Kind::Slab, "keep roof");
                m.cube(c.stone, -k - 1.0, -k - 1.0, 29.6, k + 1.0, k + 1.0, 30.2);
                let w = boxed(k + 1.0, k + 1.0);
                for j in 0..4 {
                    merlons(m, c.stone, w[j], w[(j + 1) % 4], 30.2, 0.0, 0.5);
                    round_tower(m, c.stone, w[j].x, w[j].y, 2.6, 34.0, true);
                }
                m.frame = was;
                free[i] = x + 2.0 * k + 8.0;
            }
        }
        3 | 6 | 7 => {
            for (i, s) in [1.0, -1.0].iter().enumerate() {
                let ask = match p[6] {
                    3 => format!("kind=temple-ionic;seed={};floors=6", i + 1),
                    7 => format!("kind=pantheon;seed={}", i + 1),
                    _ => String::new(),
                };
                if p[6] == 6 {
                    let was = m.seat(s * (free[i] + 9.0), 0.0, 0.0, 0);
                    folk::pagoda(m, 7, i == 1);
                    m.storey = 0;
                    m.frame = was;
                    free[i] += 22.0;
                } else if let Some(part) = compose::part(&ask, 60.0) {
                    let q = size(&part);
                    plinth(m, &c, p2(s * (free[i] + q.x), 0.0), q);
                    compose::set(m, &part, p3(s * (free[i] + q.x), 0.0, 0.7), 1.0);
                    free[i] += 2.0 * q.x + 6.0;
                }
            }
        }
        5 => {
            let y0 = -front - 6.0;
            for i in 0..9 {
                for s in [-1.0, 1.0] {
                    column(m, c.stone, s * 11.0, y0 - i as f64 * 6.0, 0.0, 9.0, 1.05, 3, i < 3);
                    if i < 8 {
                        m.el(Kind::Beam, "entablature");
                        m.cube(c.stone, s * 11.0 - 0.6, y0 - i as f64 * 6.0 - 6.0, 9.0, s * 11.0 + 0.6, y0 - i as f64 * 6.0, 10.3);
                    }
                }
            }
            if let Some(part) = compose::part("kind=arch;seed=1", 40.0) {
                compose::set(m, &part, p3(0.0, y0 - 62.0, 0.0), 1.0);
            }
            front += 74.0;
        }
        _ => {}
    }
    grounds(m, p[7], &c, front, far, rng);
    front += 46.0;
    for g in list.iter() {
        if g.place != 2 {
            continue;
        }
        let q = size(&g.part);
        let mut s = 0;
        for i in 1..3 {
            if free[i] < free[s] {
                s = i;
            }
        }
        let at = match s {
            0 => p2(free[0] + q.x + 2.0, 0.0),
            1 => p2(-free[1] - q.x - 2.0, 0.0),
            _ => p2(0.0, free[2] + q.y + 2.0),
        };
        free[s] += 2.0 * if s == 2 { q.y } else { q.x } + 8.0;
        plinth(m, &c, at, q);
        compose::set(m, &g.part, p3(at.x, at.y, 0.7), 1.0);
    }
    GRAMMAR.describe(m, &p);
    let own = moves::number(&g0.design);
    for f in m.facts.iter_mut() {
        if f.0 == "Design number" {
            f.1 = format!("{} of {}", (GRAMMAR.number(&p) - 1) * moves::count() + own, GRAMMAR.count() as u128 * moves::count() as u128);
        }
    }
    let mut seen = 0;
    m.facts.retain(|f| {
        seen += if f.0 == "Design number" { 1 } else { 0 };
        f.0 != "Design number" || seen < 2
    });
    if !list.is_empty() {
        let names: Vec<String> = list.iter().map(|g| format!("{}@{}", g.kind, ["roof", "sky", "ground"][g.place])).collect();
        m.fact("Planted", names.join(", "));
    }
    m.fact("Structure", "Concrete core and frame; old walls hang on it floor by floor. A study, not a calculation".to_string());
    top.0 = high;
    let keep = max(max(free[0], free[1]), max(free[2], front)) + 6.0;
    m.lot = Some([-max(free[1], far.x), -front, max(free[0], far.x), free[2]]);
    let b = max(far.x, wide_all.x) + 6.0;
    let mut show = [-b, -far.y - 24.0, 0.0, b, far.y + 6.0, high];
    for g in list.iter() {
        if g.place > 0 {
            show[0] = min(show[0], -free[1] * 0.8);
            show[3] = max(show[3], free[0] * 0.8);
        }
    }
    m.focus = Some(show);
    if m.lod == 0 {
        // A model that is already rich gets fewer streets around it.
        let much = m.triangles();
        let more = if much > 3_200_000 { 45.0 } else if much > 1_800_000 { 75.0 } else { 130.0 };
        let _ = city::build(m, &city::Asks { x: keep + more, y: keep + more, high: floors * 2 / 3, old: 0.15, flyover: false, keep }, rng);
        m.focus = Some(show);
    } else {
        m.ground(keep * 1.3, Mat::Grass);
    }
    high
}

fn read_none(parts: &str) -> bool {
    for w in parts.split(',') {
        let w = w.trim();
        let end = w.find(|c: char| [':', '*', '/', '@'].contains(&c)).unwrap_or(w.len());
        if grafts(&w[..end]) {
            return false;
        }
    }
    true
}

/// A low stone base with steps, so that a part keeps its own ground.
fn plinth(m: &mut Model, c: &Cloth, at: V2, q: V2) {
    m.el(Kind::Footing, "plinth");
    m.cube(c.trim, at.x - q.x, at.y - q.y, -0.1, at.x + q.x, at.y + q.y, 0.66);
    m.el(Kind::Stair, "steps");
    for i in 0..4 {
        m.cube(c.trim, at.x - 4.0, at.y - q.y - 1.4 + 0.35 * i as f64, -0.1, at.x + 4.0, at.y - q.y, 0.165 * (i + 1) as f64);
    }
}

/// Water, planting and paths before the building.
fn grounds(m: &mut Model, sort: usize, c: &Cloth, front: f64, far: V2, rng: &mut Rng) {
    let (y0, y1) = (-front - 42.0, -front - 2.0);
    match sort {
        0 => {
            basin(m, c.trim, [-5.0, y0, 5.0, y1], 0.64);
            for i in 0..7 {
                for s in [-1.0, 1.0] {
                    cypress(m, s * 8.6, lerp(y0, y1, (i as f64 + 0.5) / 7.0), rng.range(6.0, 9.0));
                }
            }
        }
        1 => {
            for i in 0..5 {
                let (a, b) = (lerp(y1, y0, i as f64 / 5.0), lerp(y1, y0, (i as f64 + 0.92) / 5.0));
                let z = 3.0 - 0.58 * i as f64;
                basin(m, c.trim, [-6.0 - i as f64 * 1.2, b, 6.0 + i as f64 * 1.2, a], z);
                m.quad(Mat::Water, p3(-4.0, b - 0.02, max(0.64, z - 0.56)), p3(4.0, b - 0.02, max(0.64, z - 0.56)), p3(4.0, b - 0.02, z + 0.01), p3(-4.0, b - 0.02, z + 0.01));
            }
        }
        2 => {
            for i in 0..4 {
                for s in [-1.0, 1.0] {
                    let y = lerp(y0, y1, (i as f64 + 0.5) / 4.0);
                    let x = s * 12.0;
                    m.el(Kind::Terrain, "parterre");
                    m.cube(c.trim, x - 8.0, y - 4.0, -0.1, x + 8.0, y + 4.0, 0.6);
                    m.cube(Mat::Grass, x - 7.7, y - 3.7, 0.6, x + 7.7, y + 3.7, 0.64);
                    m.el(Kind::Tree, "clipped hedge");
                    for (a, b, d, e) in [(-7.4, -3.4, 7.4, -2.9), (-7.4, 2.9, 7.4, 3.4), (-7.4, -2.9, -6.9, 2.9), (6.9, -2.9, 7.4, 2.9), (-4.0, -0.25, 4.0, 0.25), (-0.25, -2.0, 0.25, 2.0)] {
                        m.cube(Mat::Leaf, x + a, y + b, 0.64, x + d, y + e, 1.3);
                    }
                    cypress(m, x - 5.4, y, 4.0);
                    cypress(m, x + 5.4, y, 4.0);
                }
            }
        }
        3 => {
            for i in 0..9 {
                for s in [-1.0, 1.0] {
                    cypress(m, s * 6.0, lerp(y0, y1, (i as f64 + 0.5) / 9.0), rng.range(8.0, 12.0));
                    if i % 2 == 0 {
                        m.el(Kind::Ornament, "statue");
                        let y = lerp(y0, y1, (i as f64 + 1.0) / 9.0);
                        m.cube(c.trim, s * 3.6 - 0.6, y - 0.6, 0.0, s * 3.6 + 0.6, y + 0.6, 1.5);
                        m.lathe(c.stone, s * 3.6, y, &[(0.4, 1.5), (0.5, 2.3), (0.34, 3.0), (0.16, 3.2), (0.2, 3.5), (0.0, 3.7)], 10, 0.0, TAU, 1);
                    }
                }
            }
        }
        _ => {
            for s in [-1.0, 1.0] {
                let (a, b) = (4.0, max(24.0, far.x * 0.9));
                basin(m, c.trim, [if s > 0.0 { a } else { -b }, y0, if s > 0.0 { b } else { -a }, y1], 0.64);
                for i in 0..3 {
                    // Islands, each with a tree.
                    let (x, y) = (s * lerp(a + 5.0, b - 5.0, (i as f64 + 0.5) / 3.0), lerp(y0, y1, 0.25 + 0.25 * i as f64));
                    m.el(Kind::Terrain, "island");
                    m.drum(Mat::Grass, x, y, 2.6, 0.5, 0.95, 20);
                    let was = m.leaves;
                    m.leaves = if m.lod == 0 { 900 } else { 60 };
                    m.tree(x, y, 0.95, rng.range(4.5, 7.0), 0, rng);
                    m.leaves = was;
                }
            }
        }
    }
}
