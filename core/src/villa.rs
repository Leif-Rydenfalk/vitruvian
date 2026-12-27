//! Raises a villa on a plan from `parti.rs`. Rooms may have any four corners,
//! so nothing here is drawn from a rectangle: walls follow the edges of the
//! plan, floors and roofs follow the corners, and a roof is a height over the
//! way along an arm and across it, so that it bends where the arm bends.

use crate::furnish::{furnish, furniture, Look, Room};
use crate::home::{floor_of, garage_door, terrace_set};
use crate::kit::*;
use crate::layout::{Zone, ANY};
use crate::math::*;
use crate::model::*;
use crate::parti::{self, area, left, mag, middle, step, within, Cell, Edge, Plan, EDGE, FLIGHT, GRAMMAR, LAND, ROOF, SKIN, WALL};
use crate::planned::{deck, facade, screen, style, Cover, Style};
use crate::rules;

/// Half the thickness of an outside wall.
const HALF: f64 = 0.18;
const BASE: f64 = 0.3;
/// Ceiling, services and floor between two storeys.
const SLAB: f64 = 0.36;

/// Colours of one design: wall, second wall, edges of roofs, frames.
struct Cloth {
    wall: Mat,
    mate: Mat,
    rim: Mat,
    sash: Mat,
}

fn cloth(i: usize, rng: &mut Rng) -> Cloth {
    let c = |wall, mate, rim, sash| Cloth { wall, mate, rim, sash };
    let b = rng.chance(0.5);
    match i {
        0 => c(Mat::Whitewash, if b { Mat::Timber } else { Mat::Stone }, Mat::Whitewash, Mat::DarkMetal),
        1 => c(Mat::Concrete, if b { Mat::DarkTimber } else { Mat::Timber }, Mat::Concrete, Mat::DarkMetal),
        2 => c(Mat::Timber, if b { Mat::DarkMetal } else { Mat::Stone }, Mat::DarkMetal, Mat::DarkMetal),
        3 => c(Mat::Brick, if b { Mat::Timber } else { Mat::Concrete }, Mat::DarkMetal, Mat::DarkMetal),
        4 => c(Mat::Stone, if b { Mat::DarkMetal } else { Mat::Timber }, Mat::DarkMetal, Mat::Oak),
        5 => c(Mat::DarkMetal, if b { Mat::Timber } else { Mat::Concrete }, Mat::DarkMetal, Mat::DarkMetal),
        6 => c(Mat::Limestone, if b { Mat::Bronze } else { Mat::DarkTimber }, Mat::Limestone, Mat::Bronze),
        7 => c(Mat::Mudbrick, if b { Mat::DarkTimber } else { Mat::Concrete }, Mat::DarkTimber, Mat::Oak),
        _ => c(Mat::Bronze, if b { Mat::Concrete } else { Mat::Stone }, Mat::Bronze, Mat::DarkMetal),
    }
}

/// The openings of a wall: `open` faces the garden.
fn openings(skin: usize, open: bool, c: &Cloth, mat: Mat, high: f64) -> Style {
    let tall = high - SLAB - 0.12;
    let base = Style { wall: mat, ground: mat, trim: c.rim, accent: c.mate, up: 1, top: Top::Flat, cover: Cover::Flat, balcony: 0, screen: 0, head: 2.6, ..style("international") };
    let glass = Style { bay: 2.7, ratio: 0.93, sill: 0.05, head: min(2.75, tall), across: 1, ..base };
    match skin {
        0 | 5 => if open { glass } else { Style { bay: 3.4, ratio: 0.3, sill: 1.35, head: 2.45, across: 1, ..base } },
        1 => glass,
        2 => Style { bay: 3.5, ratio: 0.97, sill: if open { 0.45 } else { 1.0 }, head: 2.5, across: 2, ..base },
        3 => Style { bay: if open { 1.25 } else { 1.9 }, ratio: if open { 0.6 } else { 0.32 }, sill: 0.05, head: min(2.75, tall), across: 1, ..base },
        4 => Style { bay: 4.6, ratio: if open { 0.74 } else { 0.45 }, sill: if open { 0.05 } else { 0.7 }, head: 2.6, across: 1, ..base },
        _ => Style { bay: 3.2, ratio: if open { 0.62 } else { 0.26 }, sill: if open { 0.05 } else { 0.9 }, head: 2.4, across: 1, ..base },
    }
}

/// A length of an arm across its whole width, which the roof covers at once.
struct Bay {
    c: [V2; 4],
    u: [f64; 2],
    knee: i8,
    wide: f64,
    arm: usize,
    storey: usize,
    cells: Vec<usize>,
    /// Sides that lie in open air from end to end.
    out: [bool; 4],
    /// Straight lengths before it on its arm.
    turn: usize,
}

/// How far a point lies to the left of the line through two others.
fn off(a: V2, b: V2, p: V2) -> f64 {
    let l = max(dist2(a, b), 1e-9);
    ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / l
}

fn bays(cells: &Vec<Cell>, edges: &Vec<Edge>) -> Vec<Bay> {
    // The free length of every side of every room.
    let mut free: Vec<[f64; 4]> = cells.iter().map(|_| [0.0; 4]).collect();
    for e in edges.iter() {
        if e.b == ANY {
            free[e.a][e.side] += dist2(e.p, e.q);
        }
    }
    let bare = |i: usize, s: usize| free[i][s] > dist2(cells[i].c[s], cells[i].c[(s + 1) % 4]) - 0.1;
    let mut out: Vec<Bay> = Vec::new();
    for i in 0..cells.len() {
        let c = &cells[i];
        let mut found = false;
        for b in out.iter_mut() {
            if b.storey == c.storey && b.arm == c.arm && b.knee == 0 && c.knee == 0 && mag(b.u[0] - c.u[0]) < 1e-6 && mag(b.u[1] - c.u[1]) < 1e-6 {
                b.cells.push(i);
                found = true;
            }
        }
        if !found {
            out.push(Bay { c: c.c, u: c.u, knee: c.knee, wide: 1.0, arm: c.arm, storey: c.storey, cells: vec![i], out: [false; 4], turn: 0 });
        }
    }
    for b in out.iter_mut() {
        let (mut lo, mut hi) = (b.cells[0], b.cells[0]);
        for i in b.cells.iter() {
            if cells[*i].v[0] < cells[lo].v[0] {
                lo = *i;
            }
            if cells[*i].v[1] > cells[hi].v[1] {
                hi = *i;
            }
        }
        b.c = [cells[lo].c[0], cells[lo].c[1], cells[hi].c[2], cells[hi].c[3]];
        b.wide = if b.knee != 0 { dist2(b.c[3], b.c[0]) } else { off(b.c[0], b.c[1], b.c[3]) / max(cells[hi].v[1] - cells[lo].v[0], 0.1) };
        b.turn = 0;
        b.out = [bare(lo, 0), b.cells.iter().all(|i| bare(*i, 1)), bare(hi, 2), b.cells.iter().all(|i| bare(*i, 3))];
    }
    for i in 0..out.len() {
        let mut k = 0;
        for o in out.iter() {
            if o.arm == out[i].arm && o.knee == 0 && o.u[1] < out[i].u[0] + 0.01 {
                k += 1;
            }
        }
        out[i].turn = k;
    }
    out
}

/// Where a point lies along the arm and across it.
fn place_in(b: &Bay, low: f64, p: V2) -> (f64, f64) {
    let c = &b.c;
    if b.knee > 0 {
        let (d0, d1) = (max(off(c[3], c[0], p), 0.0), max(off(c[2], c[3], p), 0.0));
        (lerp(b.u[0], b.u[1], d0 / max(d0 + d1, 1e-6)), min(off(c[0], c[1], p), off(c[1], c[2], p)))
    } else if b.knee < 0 {
        let (d0, d1) = (max(off(c[3], c[0], p), 0.0), max(off(c[0], c[1], p), 0.0));
        (lerp(b.u[0], b.u[1], d0 / max(d0 + d1, 1e-6)), b.wide - min(off(c[1], c[2], p), off(c[2], c[3], p)))
    } else {
        let (d0, d1) = (off(c[3], c[0], p), off(c[1], c[2], p));
        (lerp(b.u[0], b.u[1], d0 / max(d0 + d1, 1e-6)), low * b.wide + off(c[0], c[1], p))
    }
}

/// The form of a roof over the arms.
#[derive(Clone, Copy)]
struct Form {
    kind: usize,
    /// Which side is high, or where a wave starts.
    hand: f64,
    phase: f64,
}

fn flat(kind: usize) -> bool {
    kind == 0 || kind == 1 || kind == 2 || kind == 9
}

/// Low and high corners of a folded roof.
const CREASE: (f64, f64) = (0.12, 1.55);

/// Teeth of a saw-tooth roof on one bay.
fn teeth(b: &Bay) -> f64 {
    max(1.0, ((b.u[1] - b.u[0]) / 3.4 + 0.5).floor())
}

/// How high the underside of the roof stands above the top of the wall.
fn lift(f: &Form, b: &Bay, low: f64, p: V2) -> f64 {
    if flat(f.kind) {
        return 0.0;
    }
    if b.arm == 99 {
        return 0.95;
    }
    let (u, a) = place_in(b, low, p);
    let w = b.wide;
    let a = if f.hand < 0.0 { w - a } else { a };
    let side = mag(a - w / 2.0);
    match f.kind {
        3 => 0.12 + 0.21 * a,
        4 => {
            if b.knee != 0 {
                return 0.15;
            }
            let t = limit((u - b.u[0]) / max(b.u[1] - b.u[0], 1e-6), 0.0, 0.99999) * teeth(b);
            let k = t - t.floor();
            0.12 + 1.15 * if f.hand < 0.0 { 1.0 - k } else { k }
        }
        5 => 0.1 + 0.27 * side,
        6 => 0.56 * (w / 2.0 - side) + 0.05,
        7 => 0.75 + 0.62 * sin(u * 0.62 + a * 0.3 + f.phase),
        8 => 0.05 + 0.3 * w * root(max(0.0, 1.0 - 4.0 * side * side / (w * w))),
        10 => {
            let mid = middle(&b.c);
            let mut k = 1.0e9;
            for i in 0..4 {
                let (q, r) = (b.c[i], b.c[(i + 1) % 4]);
                k = min(k, off(q, r, p) / max(off(q, r, mid), 0.1));
            }
            0.05 + min(2.1, 0.6 * w / 2.0 + 0.3) * k
        }
        _ => {
            // Each length is folded along a diagonal, and the next one along
            // the other, so that the folds zigzag down the arm.
            let (s, t) = (limit((u - b.u[0]) / max(b.u[1] - b.u[0], 1e-6), 0.0, 1.0), limit(a / w, 0.0, 1.0));
            let (x, y) = if b.turn % 2 == 0 { (CREASE.0, CREASE.1) } else { (CREASE.1, CREASE.0) };
            if b.knee != 0 {
                return lerp(x, y, t);
            }
            // Corners: x at the start and y over it, then the other way.
            let low = min(x, y);
            let up = max(x, y) - low;
            if x < y { low + up * if s + t < 1.0 { s + t } else { 2.0 - s - t } } else { low + up * if s > t { 1.0 - s + t } else { 1.0 - t + s } }
        }
    }
}

/// Moves the sides of a room out, each by its own distance.
fn spread(c: &[V2; 4], by: [f64; 4]) -> [V2; 4] {
    let mut out = *c;
    for i in 0..4 {
        // The corner between side i - 1 and side i.
        let h = (i + 3) % 4;
        let line = |k: usize| {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let l = max(dist2(a, b), 1e-9);
            let d = p2((b.x - a.x) / l, (b.y - a.y) / l);
            (step(a, left(d), -by[k]), d)
        };
        let ((p, d), (q, e)) = (line(h), line(i));
        let k = d.x * e.y - d.y * e.x;
        if mag(k) > 1e-4 {
            let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) / k;
            out[i] = step(p, d, t);
        }
    }
    out
}

fn blend(c: &[V2; 4], s: f64, t: f64) -> V2 {
    p2(lerp(lerp(c[0].x, c[1].x, s), lerp(c[3].x, c[2].x, s), t), lerp(lerp(c[0].y, c[1].y, s), lerp(c[3].y, c[2].y, s), t))
}

fn at(p: V2, z: f64) -> V3 {
    p3(p.x, p.y, z)
}

/// A bent plate over a quad: its top, its underside and its open edges.
fn sheet(m: &mut Model, mats: (Mat, Mat, Mat), q: &[V2; 4], n: (usize, usize), t: f64, open: [bool; 4], smooth: bool, h: &dyn Fn(V2) -> f64) {
    let (top, under, rim) = mats;
    let pt = |i: usize, j: usize| blend(q, i as f64 / n.0 as f64, j as f64 / n.1 as f64);
    for i in 0..n.0 {
        for j in 0..n.1 {
            let p = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
            let z = [h(p[0]), h(p[1]), h(p[2]), h(p[3])];
            if smooth {
                let up = |q: V2| {
                    let e = 0.05;
                    unit(p3((h(p2(q.x - e, q.y)) - h(p2(q.x + e, q.y))) / (2.0 * e), (h(p2(q.x, q.y - e)) - h(p2(q.x, q.y + e))) / (2.0 * e), 1.0))
                };
                let g = [up(p[0]), up(p[1]), up(p[2]), up(p[3])];
                m.tri_n(top, at(p[0], z[0] + t), at(p[1], z[1] + t), at(p[2], z[2] + t), g[0], g[1], g[2]);
                m.tri_n(top, at(p[0], z[0] + t), at(p[2], z[2] + t), at(p[3], z[3] + t), g[0], g[2], g[3]);
            } else {
                m.quad(top, at(p[0], z[0] + t), at(p[1], z[1] + t), at(p[2], z[2] + t), at(p[3], z[3] + t));
            }
            m.quad(under, at(p[3], z[3]), at(p[2], z[2]), at(p[1], z[1]), at(p[0], z[0]));
        }
    }
    for s in 0..4 {
        if !open[s] {
            continue;
        }
        let k = if s % 2 == 0 { n.0 } else { n.1 };
        for i in 0..k {
            let (a, b) = match s {
                0 => (pt(i, 0), pt(i + 1, 0)),
                1 => (pt(n.0, i), pt(n.0, i + 1)),
                2 => (pt(n.0 - i, n.1), pt(n.0 - i - 1, n.1)),
                _ => (pt(0, n.1 - i), pt(0, n.1 - i - 1)),
            };
            let (za, zb) = (h(a), h(b));
            m.quad(rim, at(a, za - 0.03), at(b, zb - 0.03), at(b, zb + t + 0.03), at(a, za + t + 0.03));
        }
    }
}

/// A wall between two heights whose top follows the roof.
fn gable_wall(m: &mut Model, mat: Mat, a: V2, b: V2, z: f64, v: (f64, f64), h: &dyn Fn(V2) -> f64, glass: Option<Mat>) {
    let l = along(a, b);
    let n = max(1.0, ceil(l.l / 0.6)) as usize;
    for i in 0..n {
        let (u0, u1) = (l.l * i as f64 / n as f64, l.l * (i + 1) as f64 / n as f64);
        let (h0, h1) = (h(l.flat(min(u0 + 0.01, l.l), 0.0)), h(l.flat(max(u1 - 0.01, 0.0), 0.0)));
        if h0 < z + 0.01 && h1 < z + 0.01 {
            continue;
        }
        let (h0, h1) = (max(h0, z), max(h1, z));
        if let (Some(bar), true) = (glass, min(h0, h1) > z + 0.32) {
            m.quad(Mat::Glass, l.at(u0, 0.0, z), l.at(u1, 0.0, z), l.at(u1, 0.0, h1), l.at(u0, 0.0, h0));
            m.block(bar, &l, u0, u1, -0.06, 0.08, z, z + 0.07);
            if i % 2 == 0 {
                m.block(bar, &l, u0, u0 + 0.05, -0.05, 0.05, z + 0.07, h0);
            }
            continue;
        }
        m.hexa(mat, [
            l.at(u0, v.1, z), l.at(u1, v.1, z), l.at(u1, v.0, z), l.at(u0, v.0, z),
            l.at(u0, v.1, h0), l.at(u1, v.1, h1), l.at(u1, v.0, h1), l.at(u0, v.0, h0),
        ]);
    }
}

fn plate(m: &mut Model, mat: Mat, c: &[V2; 4], z0: f64, z1: f64) {
    m.prism(mat, c, z0, z1);
}

/// The axes of a room: x along its first side, y into it.
fn stand(m: &mut Model, a: V2, b: V2) -> Frame {
    let l = max(dist2(a, b), 1e-9);
    let keep = m.frame;
    m.frame = Frame { x: a.x, y: a.y, z: 0.0, c: (b.x - a.x) / l, s: (b.y - a.y) / l };
    keep
}

fn outward(e: &Edge) -> V2 {
    let l = max(dist2(e.p, e.q), 1e-9);
    p2((e.q.y - e.p.y) / l, -(e.q.x - e.p.x) / l)
}

fn half_way(e: &Edge) -> V2 {
    p2((e.p.x + e.q.x) / 2.0, (e.p.y + e.q.y) / 2.0)
}

/// Rooms that look out through glass by right.
fn sunny(name: &str) -> bool {
    ["living room", "great room", "family room", "dining room", "kitchen", "kitchen diner", "library", "music room", "gallery", "studio", "main bedroom", "gym"].contains(&name)
}

pub fn build(m: &mut Model, words: &str, beds: usize, size: f64, rng: &mut Rng) -> f64 {
    let high = rng.range(3.05, 3.5);
    let mut lock = GRAMMAR.read(words);
    let mut beds = beds;
    let mut found = parti::solve(&lock, beds, size, high, rng);
    while found.is_none() {
        // Moves that cannot go together give way one by one, and when none is
        // left, the house asks for a bedroom less.
        let mut gone = false;
        for l in lock.iter_mut() {
            if !gone && l.is_some() {
                *l = None;
                gone = true;
            }
        }
        if !gone && beds > 1 {
            beds -= 1;
        }
        found = parti::solve(&lock, beds, size, high, rng);
    }
    let p = found.unwrap();
    GRAMMAR.describe(m, &p.pick);
    m.fact("Plans tried", format!("{}, of which {} broke a law of the plan", p.tried, p.lost.iter().sum::<usize>()));
    let good = p.tests.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, p.tests.len());
    for t in p.tests.iter() {
        if !t.1 {
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
    raise(m, &p, high, rng)
}

fn raise(m: &mut Model, p: &Plan, hh: f64, rng: &mut Rng) -> f64 {
    let c = cloth(p.pick[WALL], rng);
    let (skin, n) = (p.pick[SKIN], p.floors);
    let full = m.lod == 0;
    let clear = hh - SLAB;
    let level = |f: usize| BASE + f as f64 * hh;
    let split = rng.below(4);
    let count = p.cells.iter().map(|k| if k.arm == 99 { 0 } else { k.arm }).max().unwrap_or(0) + 1;
    let odd = rng.below(count);
    m.cast = true;
    m.sash = c.sash;
    m.leaves = if full { 4500 } else { 260 };
    m.lining = Some(Mat::Partition);
    // What a wall is made of: whole volumes change, never single walls.
    let coat = |i: usize| -> Mat {
        let k = &p.cells[i];
        match split {
            1 if k.storey > 0 => c.mate,
            2 if k.arm == odd => c.mate,
            3 if k.arm == 99 => c.mate,
            _ => c.wall,
        }
    };
    let bays = bays(&p.cells, &p.edges);
    let over = |f: usize, q: V2, slack: f64| p.cells.iter().any(|k| k.storey == f + 1 && within(&k.c, q) > slack);
    // An arm takes the roof form of the design if nothing stands on it or
    // looks out right above it. Others end in a terrace.
    let mut capped: Vec<bool> = vec![true; count];
    for b in bays.iter() {
        if b.arm == 99 || b.storey + 1 == n {
            continue;
        }
        for k in 0..25 {
            let q = blend(&b.c, (k % 5) as f64 / 4.0, (k / 5) as f64 / 4.0);
            capped[b.arm] = capped[b.arm] && !over(b.storey, q, if flat(p.pick[ROOF]) { -2.2 } else { -3.6 });
        }
    }
    let form: Vec<Form> = (0..count).map(|_| Form { kind: p.pick[ROOF], hand: if rng.chance(0.5) { 1.0 } else { -1.0 }, phase: rng.range(0.0, TAU) }).collect();
    let roofed = |b: &Bay| if b.arm == 99 { b.storey + 1 == n } else { capped[b.arm] };
    let hub_form = Form { kind: p.pick[ROOF], hand: 1.0, phase: 0.0 };
    let form_of = |b: &Bay| if b.arm == 99 { hub_form } else { form[b.arm] };
    let bay_of = |i: usize| bays.iter().position(|b| b.cells.contains(&i)).unwrap();
    let low_of = |b: &Bay| {
        let mut v = 1.0e9;
        for i in b.cells.iter() {
            v = min(v, p.cells[*i].v[0]);
        }
        v
    };
    // Rooms to live in reach up to the roof.
    let vaulted = |i: usize| {
        let b = &bays[bay_of(i)];
        roofed(b) && !flat(p.pick[ROOF]) && b.cells.len() == 1 && (p.cells[i].want.zone == Zone::Public || p.cells[i].want.name == "studio")
    };
    let run = (rules::risers(hh, 0.19).0 - 1) as f64 * 0.255;
    let (corner, xdir, hw, hd) = p.hub;
    let flight = [hw / 2.0 - FLIGHT / 2.0, LAND, hw / 2.0 + FLIGHT / 2.0, LAND + run];
    let hub_end = step(corner, xdir, 1.0);
    let mut ids: Vec<usize> = Vec::new();

    // The ground.
    m.storey = 0;
    m.el(Kind::Footing, "plinth");
    for b in bays.iter() {
        if b.storey == 0 {
            let mut by = [0.0; 4];
            for s in 0..4 {
                by[s] = if b.out[s] { 0.24 } else { 0.0 };
            }
            plate(m, if c.wall == Mat::Stone { Mat::Stone } else { Mat::Concrete }, &spread(&b.c, by), -0.35, BASE - 0.02);
        }
    }

    // Rooms, floors and ceilings.
    for f in 0..n {
        m.storey = f as i32;
        let z = level(f);
        m.stand_on(z);
        if full {
            m.storeys.push(Storey { level: z, height: hh });
        }
        for (i, k) in p.cells.iter().enumerate() {
            if k.storey != f {
                continue;
            }
            let mut c4 = k.c;
            for q in c4.iter_mut() {
                *q = m.world(*q);
            }
            let up = vaulted(i);
            m.spaces.push(Space {
                name: k.want.name.to_string(), storey: f as i32, level: m.base.z + z, corners: c4, parts: Vec::new(), area: area(&k.c), height: clear, glazing: 0.0,
                habitable: k.want.light && k.want.zone != Zone::Pass, load: 18.58, exit: false,
            });
            ids.push(m.spaces.len() - 1);
            let hub = k.arm == 99;
            let floor = floor_of(k.want.name, k.want.zone, Look::Modern);
            if hub {
                let keep = stand(m, corner, hub_end);
                let r = [0.0, 0.0, hw, hd];
                let none: [[f64; 4]; 0] = [];
                let hole = [flight];
                let below: &[[f64; 4]] = if f > 0 { &hole } else { &none };
                let above: &[[f64; 4]] = if f + 1 < n { &hole } else { &none };
                if f > 0 {
                    m.el(Kind::Slab, "floor");
                    deck(m, Mat::Concrete, r, z - 0.2, z - 0.02, below);
                }
                m.el(Kind::Slab, "floor finish");
                deck(m, floor, r, z - 0.02, z, below);
                m.el(if f + 1 < n { Kind::Slab } else { Kind::Roof }, "ceiling");
                deck(m, Mat::Ceiling, r, z + clear - 0.015, z + clear, above);
                deck(m, Mat::Concrete, r, z + clear, z + hh - 0.2, above);
                m.frame = keep;
                continue;
            }
            if f > 0 {
                m.el(Kind::Slab, "floor");
                plate(m, Mat::Concrete, &k.c, z - 0.2, z - 0.02);
                plate(m, if c.wall == Mat::Concrete { Mat::Concrete } else { Mat::Timber }, &k.c, z - SLAB + 0.01, z - 0.2);
            }
            m.el(Kind::Slab, "floor finish");
            plate(m, floor, &k.c, z - 0.02, z);
            if !up {
                m.el(if roofed(&bays[bay_of(i)]) { Kind::Roof } else { Kind::Slab }, "ceiling");
                plate(m, Mat::Ceiling, &k.c, z + clear - 0.015, z + clear);
                plate(m, Mat::Concrete, &k.c, z + clear, z + hh - 0.2);
            }
        }
    }

    // Doors to the garden: from the rooms where one sits, and the first bed.
    let mut garden: Vec<usize> = Vec::new();
    for name in ["living room", "great room", "kitchen diner", "dining room", "family room", "main bedroom", "studio"] {
        for (i, k) in p.cells.iter().enumerate() {
            if k.storey > 0 || k.want.name != name || garden.len() > 3 {
                continue;
            }
            let mut best = (0.0, ANY);
            for (j, e) in p.edges.iter().enumerate() {
                let l = dist2(e.p, e.q);
                if e.a == i && e.b == ANY && l > 2.6 && min(l, 6.0) + 2.5 * outward(e).y > best.0 {
                    best = (min(l, 6.0) + 2.5 * outward(e).y, j);
                }
            }
            if best.1 != ANY {
                garden.push(best.1);
            }
        }
    }
    let mut garage = (0.0, ANY);
    for (j, e) in p.edges.iter().enumerate() {
        let l = dist2(e.p, e.q);
        if e.b == ANY && p.cells[e.a].want.name == "garage" && l > 3.3 {
            let s = min(l, 5.8) * 0.8 - 3.0 * outward(e).y + 4.0;
            if s > garage.0 {
                garage = (s, j);
            }
        }
    }

    // Walls.
    for f in 0..n {
        m.storey = f as i32;
        let z = level(f);
        m.stand_on(z);
        for (j, e) in p.edges.iter().enumerate() {
            let k = &p.cells[e.a];
            if k.storey != f {
                continue;
            }
            let l = dist2(e.p, e.q);
            let line = along(e.p, e.q);
            if e.b != ANY {
                let mut opens: Vec<Open> = Vec::new();
                for g in p.gates.iter() {
                    if g.edge == j {
                        opens.push(if g.open { void(l / 2.0, g.w, 0.0, clear - 0.2, Top::Flat) } else { door(l / 2.0, g.w, 2.05) });
                        m.check("door.clear", g.w - 0.1, 0.815, false);
                        let q = half_way(e);
                        m.link(ids[e.a], ids[e.b], q.x, q.y, g.w);
                    }
                }
                if full {
                    m.wall(Kind::Partition, Mat::Partition, e.p, e.q, z, clear, 0.15, &opens);
                }
                continue;
            }
            let out = outward(e);
            let open = out.y > -0.45 || k.storey > 0 && out.y > -0.8;
            let mat = coat(e.a);
            let mut st = openings(skin, open, &c, mat, hh);
            if j == p.entry {
                let q = half_way(e);
                m.check("door.clear", 0.95, 0.815, false);
                m.link(ids[e.a], OUTSIDE, q.x, q.y, 1.05);
                m.spot("door", q, out);
                facade(m, &st, e.p, e.q, z, hh, &[(0.0, l, ids[e.a])], l / 2.0, f, f + 1 == n, false);
                continue;
            }
            if j == garage.1 {
                garage_door(m, &st, e.p, e.q, z, hh);
                m.spot("garage", half_way(e), out);
                continue;
            }
            if k.want.name == "gallery" || k.arm == 99 && f > 0 {
                // A way of glass between the parts of the house.
                if l > 0.9 {
                    let head = clear - 0.1;
                    let o = window(l / 2.0, l - 0.3, 0.05, head);
                    m.wall(Kind::Wall, mat, e.p, e.q, z, hh, 2.0 * HALF, &[Open { fill: Fill::Window(max(1.0, (l / 1.7).floor()) as u8, 1), ..o }]);
                    m.spaces[ids[e.a]].glazing += (l - 0.3) * (head - 0.05);
                } else {
                    m.wall(Kind::Wall, mat, e.p, e.q, z, hh, 2.0 * HALF, &[]);
                }
                continue;
            }
            let walk = garden.contains(&j);
            if walk || open && sunny(k.want.name) && st.sill > 0.3 && skin != 2 {
                st = Style { sill: 0.05, ratio: max(st.ratio, 0.6), bay: min(st.bay, 2.9), ..st };
            }
            if walk {
                st.sill = 0.05;
                // The glass slides: the door is one of the panes.
                let usable = l - 0.5;
                let many = max(1.0, (usable / st.bay + 0.25).floor());
                let u = 0.25 + ((many / 2.0).floor() + if many > 1.0 { 0.5 } else { 0.5 }) * usable / many;
                let u = if many < 2.0 { l / 2.0 } else { u };
                let q = line.flat(u, 0.0);
                m.link(ids[e.a], OUTSIDE, q.x, q.y, 1.0);
                m.spot("garden", q, out);
                // One pane of the glass slides, and the plan shows it as a door.
                m.line(2, line.flat(u - 0.5, 0.0), line.flat(u + 0.5, 0.0), 2.0 * HALF);
            }
            if full && skin == 5 && l > 2.2 && k.want.zone == Zone::Private {
                let u = l * rng.range(0.0, 0.35);
                screen(m, if c.sash == Mat::Bronze { Mat::Bronze } else { Mat::Timber }, 1 + (k.arm % 2) as u8, line.flat(u, 0.0), line.flat(u + l * 0.6, 0.0), z, hh);
            }
            facade(m, &st, e.p, e.q, z, hh, &[(0.0, l, ids[e.a])], -1.0, f, f + 1 == n, false);
        }
        // Corners that turn outwards are closed.
        m.el(Kind::Wall, "corner");
        for e in p.edges.iter() {
            if e.b != ANY || p.cells[e.a].storey != f {
                continue;
            }
            for g in p.edges.iter() {
                if g.b != ANY || p.cells[g.a].storey != f || dist2(e.q, g.p) > 0.03 {
                    continue;
                }
                let (a, b) = (outward(e), outward(g));
                let (sharp, dot) = (a.x * b.y - a.y * b.x, a.x * b.x + a.y * b.y);
                if sharp < 0.02 {
                    continue;
                }
                let k = HALF / max(1.0 + dot, 0.35);
                let q = e.q;
                let mut top = z + hh;
                let bay = &bays[bay_of(e.a)];
                if roofed(bay) {
                    top += max(0.0, lift(&form_of(bay), bay, low_of(bay), q));
                }
                m.prism(coat(e.a), &[q, step(q, a, HALF), p2(q.x + (a.x + b.x) * k, q.y + (a.y + b.y) * k), step(q, b, HALF)], z, top);
            }
        }
    }

    // What lies on top of each storey.
    let mut peak = level(n);
    for f in 0..n {
        m.storey = f as i32;
        let z = level(f + 1);
        for b in bays.iter() {
            if b.storey != f {
                continue;
            }
            let form = form_of(b);
            let low = low_of(b);
            if !roofed(b) {
                if b.arm != 99 {
                    terrace(m, p, b, &c, f, z, full, rng);
                }
                continue;
            }
            m.el(Kind::Roof, "roof");
            peak = max(peak, roof(m, &form, b, low, &c, z, full, rng));
            if b.arm != 99 && b.cells.len() == 1 && vaulted(b.cells[0]) && full {
                // The walls to the next rooms go up to the roof.
                m.el(Kind::Partition, "wall under the roof");
                for s in 0..4 {
                    if !b.out[s] {
                        gable_wall(m, Mat::Partition, b.c[s], b.c[(s + 1) % 4], z - SLAB, (-0.075, 0.075), &|q| z + lift(&form, b, low, q), None);
                    }
                }
            }
        }
        if flat(p.pick[ROOF]) {
            continue;
        }
        // Outside walls go up to it.
        m.el(Kind::Wall, "wall under the roof");
        for e in p.edges.iter() {
            if e.b != ANY || p.cells[e.a].storey != f {
                continue;
            }
            let b = &bays[bay_of(e.a)];
            if !roofed(b) {
                continue;
            }
            let (form, low) = (form_of(b), low_of(b));
            let light = b.arm == 99 || (skin == 0 || skin == 1 || skin == 5) && vaulted(e.a);
            gable_wall(m, coat(e.a), e.p, e.q, z, (-HALF, HALF), &|q| z + lift(&form, b, low, q), if light { Some(c.sash) } else { None });
        }
        if p.cells.iter().any(|k| k.storey == f) && f + 1 == n {
            // The hall stands above its wings, so its sides show there too.
            for b in bays.iter() {
                if b.arm == 99 && b.storey == f {
                    for s in 0..4 {
                        if !b.out[s] {
                            gable_wall(m, c.wall, b.c[s], b.c[(s + 1) % 4], z, (-0.08, 0.08), &|_| z + 0.95, Some(c.sash));
                        }
                    }
                }
            }
        }
    }
    m.lining = None;

    // Edges of floors that reach out, and what holds them.
    for f in 1..n {
        m.storey = f as i32;
        let z = level(f);
        m.el(Kind::Slab, "edge of the floor");
        for e in p.edges.iter() {
            if e.b == ANY && p.cells[e.a].storey == f {
                m.block(coat(e.a), &along(e.p, e.q), -0.0, dist2(e.p, e.q), -HALF + 0.01, HALF - 0.01, z - SLAB, z);
            }
        }
    }
    for (f, q) in p.posts.iter() {
        let mut k = *f - 1;
        let mut foot = -0.35;
        while k > 0 {
            if p.cells.iter().any(|o| o.storey + 1 == k && within(&o.c, *q) > 0.0) {
                foot = level(k) - 0.06;
                break;
            }
            k -= 1;
        }
        m.storey = *f as i32 - 1;
        m.el(Kind::Column, "post");
        let mut side: f64 = if c.wall == Mat::Concrete || c.wall == Mat::Stone { 0.32 } else { 0.24 };
        for t in m.thick.iter() {
            if dist2(t.1, m.world(*q)) < 0.4 {
                side = max(side, t.2);
            }
        }
        let mat = if side > 0.25 { Mat::Concrete } else { Mat::DarkMetal };
        m.bar(mat, at(*q, foot), at(*q, level(*f) - SLAB), side, side);
    }

    // The stair, free in the hall, with a guard on both sides.
    for f in 0..n {
        let z = level(f);
        m.storey = f as i32;
        m.stand_on(z);
        let hub = p.cells.iter().position(|k| k.storey == f && k.arm == 99).unwrap();
        let keep = stand(m, corner, hub_end);
        let (x0, x1, y0, y1) = (flight[0], flight[2], flight[1], flight[3]);
        if f + 1 < n {
            if full {
                m.home_stair(x0, y0, z, hh, FLIGHT);
                m.bar(Mat::Timber, p3(x0, y0, z + 1.09), p3(x0, y1, z + hh + 0.92), 0.05, 0.05);
                let steps = rules::risers(hh, 0.19).0 - 1;
                for i in 0..steps {
                    let y = y0 + (i as f64 + 0.5) * 0.255;
                    let s = z + (i + 1) as f64 * hh / (steps + 1) as f64;
                    m.cube(Mat::Timber, x0 - 0.012, y - 0.012, s, x0 + 0.012, y + 0.012, s + 0.9);
                }
            }
        }
        if f > 0 {
            if full {
                m.rail(Mat::Timber, p2(x0, y0), p2(x0, y1), z, 1.07, 0.11);
                m.rail(Mat::Timber, p2(x1, y0), p2(x1, y1), z, 1.07, 0.11);
                if f + 1 == n {
                    m.rail(Mat::Timber, p2(x0, y0), p2(x1, y0), z, 1.07, 0.11);
                }
            }
            let below = p.cells.iter().position(|k| k.storey + 1 == f && k.arm == 99).unwrap();
            m.link(ids[hub], ids[below], hw / 2.0, hd / 2.0, FLIGHT);
        }
        m.frame = keep;
    }

    // The front steps.
    let e = &p.edges[p.entry];
    m.storey = 0;
    let keep = stand(m, half_way(e), e.q);
    m.steps(Mat::Stone, -1.1, 1.1, -0.2, 0.0, BASE, 0.32, 2);
    if full && !flat(p.pick[ROOF]) || p.pick[ROOF] < 3 && full {
        m.el(Kind::Roof, "canopy");
        m.cube(c.rim, -1.4, -1.6, BASE + 2.62, 1.4, -0.17, BASE + 2.76);
        m.cube(Mat::Lamp, -0.09, -0.8, BASE + 2.6, 0.09, -0.62, BASE + 2.62);
    }
    m.frame = keep;

    measure(m, p);
    if full {
        for (i, k) in p.cells.iter().enumerate() {
            m.storey = k.storey as i32;
            m.stand_on(level(k.storey));
            fit_out(m, p, i, level(k.storey), clear, vaulted(i), &garden, if k.arm == 99 { Some(flight) } else { None }, k.storey > 0 || n > 1, rng);
        }
    }
    peak
}

/// The roof of one bay. Gives back its highest point.
fn roof(m: &mut Model, f: &Form, b: &Bay, low: f64, c: &Cloth, z: f64, full: bool, rng: &mut Rng) -> f64 {
    let hub = b.arm == 99;
    let reach = if hub && !flat(f.kind) { 0.45 } else { [1.05, 0.0, 0.3, 0.6, 0.35, 0.7, 0.45, 0.8, 0.25, 1.75, 0.5, 0.7][f.kind] };
    let mut by = [0.0; 4];
    for s in 0..4 {
        by[s] = if b.out[s] || hub && !flat(f.kind) { max(reach, HALF) } else { 0.0 };
    }
    let q = spread(&b.c, by);
    let open = [by[0] > 0.0, by[1] > 0.0, by[2] > 0.0, by[3] > 0.0];
    let h = |p: V2| z + lift(f, b, low, p);
    let long = b.u[1] - b.u[0];
    let under = if f.kind == 1 || f.kind == 2 { Mat::Ceiling } else if c.wall == Mat::Concrete { Mat::Concrete } else { Mat::Timber };
    let metal = match f.kind { 6 | 10 if c.wall == Mat::Brick => Mat::ClayTile, 6 | 10 => Mat::Slate, 8 | 11 if c.wall == Mat::Concrete || c.wall == Mat::Whitewash => c.wall, 7 | 5 if c.wall == Mat::Whitewash || c.wall == Mat::Limestone => Mat::Titanium, 3 | 7 | 11 if c.wall == Mat::Mudbrick || c.wall == Mat::Stone || c.wall == Mat::Bronze => Mat::Bronze, _ => Mat::DarkMetal };
    let mut top = z;
    for k in 0..25 {
        top = max(top, h(blend(&b.c, (k % 5) as f64 / 4.0, (k / 5) as f64 / 4.0)));
    }
    if hub || flat(f.kind) {
        let t = match f.kind { 0 => 0.24, 1 => 0.1, 2 => 0.34, 9 => 0.2, _ => 0.2 };
        let skin = match f.kind { 1 => Mat::Paving, 2 => Mat::Grass, _ => match c.wall { Mat::Whitewash => Mat::Whitewash, Mat::Limestone | Mat::Concrete => Mat::Concrete, Mat::Mudbrick | Mat::Stone => Mat::Paving, _ => Mat::DarkMetal } };
        sheet(m, (skin, under, c.rim), &q, (1, 1), t, open, false, &h);
        if f.kind == 1 || f.kind == 2 {
            for s in 0..4 {
                if b.out[s] {
                    let (a, e) = (q[s], q[(s + 1) % 4]);
                    let l = along(a, e);
                    let up = if f.kind == 1 { 0.62 } else { 0.4 };
                    m.block(c.rim, &l, 0.0, l.l, -0.2, 0.0, z, z + up);
                }
            }
        }
        if f.kind == 2 && full && !hub {
            let many = (area(&b.c) / 1.6) as usize;
            for _ in 0..if many > 26 { 26 } else { many } {
                let g = blend(&b.c, rng.range(0.06, 0.94), rng.range(0.06, 0.94));
                m.tuft(g.x, g.y, z + 0.33, rng.range(0.22, 0.5), 26, Mat::Grass, rng);
            }
        }
        return top + t;
    }
    let t = 0.2;
    if f.kind == 10 {
        // Four slopes that meet over the middle.
        let mid = middle(&b.c);
        for i in 0..4 {
            let (a, e) = (q[i], q[(i + 1) % 4]);
            m.tri(metal, at(a, h(a) + t), at(e, h(e) + t), at(mid, h(mid) + t));
            m.tri(under, at(e, h(e)), at(a, h(a)), at(mid, h(mid)));
            m.quad(c.rim, at(a, h(a) - 0.02), at(e, h(e) - 0.02), at(e, h(e) + t + 0.02), at(a, h(a) + t + 0.02));
        }
        return top + t;
    }
    if f.kind == 11 && b.knee == 0 {
        // The fold runs between the two high corners.
        let first = h(b.c[1]) > h(b.c[0]);
        let i = if first { 1 } else { 0 };
        let v = [q[i], q[(i + 1) % 4], q[(i + 2) % 4], q[(i + 3) % 4]];
        let z4 = [h(b.c[i]), h(b.c[(i + 1) % 4]), h(b.c[(i + 2) % 4]), h(b.c[(i + 3) % 4])];
        for (x, y, w) in [(0, 1, 2), (0, 2, 3)] {
            m.tri(metal, at(v[x], z4[x] + t), at(v[y], z4[y] + t), at(v[w], z4[w] + t));
            m.tri(under, at(v[w], z4[w]), at(v[y], z4[y]), at(v[x], z4[x]));
        }
        for j in 0..4 {
            let k = (j + 1) % 4;
            if open[(j + i) % 4] {
                m.quad(c.rim, at(v[j], z4[j] - 0.03), at(v[k], z4[k] - 0.03), at(v[k], z4[k] + t + 0.03), at(v[j], z4[j] + t + 0.03));
            }
        }
        return top + t;
    }
    if f.kind == 4 && b.knee == 0 {
        let k = teeth(b) as usize;
        for i in 0..k {
            let (s0, s1) = (i as f64 / k as f64, (i + 1) as f64 / k as f64);
            // The overhang of the ends belongs to the first and the last.
            let part = [blend(&q, s0, 0.0), blend(&q, s1, 0.0), blend(&q, s1, 1.0), blend(&q, s0, 1.0)];
            let rise = |p: V2| {
                let (d0, d1) = (off(part[3], part[0], p), off(part[1], part[2], p));
                let r = d0 / max(d0 + d1, 1e-6);
                z + 0.12 + 1.15 * if f.hand < 0.0 { 1.0 - r } else { r }
            };
            sheet(m, (metal, Mat::Ceiling, c.rim), &part, (1, 1), 0.12, [true, true, true, true], false, &rise);
            let (a, e) = if f.hand < 0.0 { (part[3], part[0]) } else { (part[1], part[2]) };
            if (f.hand < 0.0 && i > 0) || (f.hand > 0.0 && i + 1 < k) {
                let l = along(a, e);
                m.quad(Mat::Glass, l.at(0.0, 0.0, z + 0.24), l.at(l.l, 0.0, z + 0.24), l.at(l.l, 0.0, z + 1.27), l.at(0.0, 0.0, z + 1.27));
                let bars = max(2.0, ceil(l.l / 1.1)) as usize;
                for j in 0..bars + 1 {
                    let u = l.l * j as f64 / bars as f64;
                    m.block(c.sash, &l, u - 0.025, u + 0.025, -0.03, 0.03, z + 0.24, z + 1.27);
                }
            }
        }
        return z + 1.4;
    }
    let along_ = |s: f64| max(1.0, ceil(long / s)) as usize;
    let n = match f.kind {
        3 | 4 => if b.knee != 0 { (6, 6) } else { (1, 1) },
        5 | 6 => if b.knee != 0 { (12, 12) } else { (1, 2) },
        7 => (along_(0.55), 6),
        8 => if b.knee != 0 { (14, 14) } else { (1, 16) },
        _ => (6, 6),
    };
    let n = if full { n } else { (min(n.0 as f64, 6.0) as usize, min(n.1 as f64, 6.0) as usize) };
    sheet(m, (metal, under, c.rim), &q, n, t, open, f.kind == 7, &h);
    top + t
}

/// A flat roof that people can walk on, with a guard where it ends.
fn terrace(m: &mut Model, p: &Plan, b: &Bay, c: &Cloth, f: usize, z: f64, full: bool, rng: &mut Rng) {
    let above = |q: V2, slack: f64| p.cells.iter().any(|k| k.storey == f + 1 && within(&k.c, q) > slack);
    let mut bare = 0;
    for k in 0..49 {
        let q = blend(&b.c, ((k % 7) as f64 + 0.5) / 7.0, ((k / 7) as f64 + 0.5) / 7.0);
        if !above(q, 0.0) {
            bare += 1;
        }
    }
    if bare == 0 {
        return;
    }
    m.el(Kind::Roof, "terrace");
    let wood = p.pick[EDGE] % 2 == 0;
    plate(m, Mat::Concrete, &b.c, z - 0.2, z - 0.09);
    plate(m, if wood { Mat::Timber } else { Mat::Paving }, &b.c, z - 0.09, z - 0.04);
    for e in p.edges.iter() {
        if e.b != ANY || !b.cells.contains(&e.a) {
            continue;
        }
        let l = along(e.p, e.q);
        let n = max(1.0, ceil(l.l / 0.4)) as usize;
        let free = |i: usize| !above(l.flat(l.l * (i as f64 + 0.5) / n as f64, -0.05), -0.12);
        let mut i = 0;
        while i < n {
            if !free(i) {
                i += 1;
                continue;
            }
            let from = i;
            while i < n && free(i) {
                i += 1;
            }
            let (u0, u1) = (l.l * from as f64 / n as f64, l.l * i as f64 / n as f64);
            m.el(Kind::Railing, "guard");
            m.check("guard.height", 1.09, 1.067, false);
            m.block(c.rim, &l, u0, u1, -0.17, 0.185, z - 0.02, z + 0.06);
            m.block(Mat::Glass, &l, u0, u1, 0.06, 0.08, z + 0.06, z + 1.05);
            m.block(Mat::DarkMetal, &l, u0, u1, 0.05, 0.09, z + 1.05, z + 1.09);
        }
    }
    if full && bare > 40 {
        let (mut w, mut d) = (0.0, 0.0);
        let keep = stand(m, b.c[0], b.c[1]);
        if let Some(r) = square(&b.c) {
            w = r[2] - r[0];
            d = r[3] - r[1];
            if w > 3.0 && d > 3.0 {
                terrace_set(m, [r[0] + 0.3, r[1] + 0.3, r[2] - 0.3, r[3] - 0.3], z - 0.04, rng);
            }
        }
        let _ = (w, d);
        m.frame = keep;
    }
}

/// The largest upright rectangle, in the axes of its first side, that fits
/// a room.
fn square(c: &[V2; 4]) -> Option<[f64; 4]> {
    let l = max(dist2(c[0], c[1]), 1e-9);
    let d = p2((c[1].x - c[0].x) / l, (c[1].y - c[0].y) / l);
    let to = |p: V2| p2((p.x - c[0].x) * d.x + (p.y - c[0].y) * d.y, (p.y - c[0].y) * d.x - (p.x - c[0].x) * d.y);
    let q = [to(c[0]), to(c[1]), to(c[2]), to(c[3])];
    let mut best: Option<[f64; 4]> = None;
    let mut most = 0.0;
    // The top edge comes down until the sides fit.
    let high = max(q[2].y, q[3].y);
    for k in 0..12 {
        let y = high * (1.0 - k as f64 * 0.06);
        for j in 0..5 {
            let y0 = high * j as f64 * 0.06;
            if y - y0 < 0.5 {
                continue;
            }
            // The room's left and right at both heights.
            let (mut lo, mut hi) = (-1.0e9, 1.0e9);
            for h in [y0 + 1e-6, y - 1e-6] {
                let (mut a, mut b) = (1.0e9, -1.0e9);
                for i in 0..4 {
                    let (p, r) = (q[i], q[(i + 1) % 4]);
                    if (p.y - h) * (r.y - h) <= 0.0 && mag(r.y - p.y) > 1e-9 {
                        let x = p.x + (r.x - p.x) * (h - p.y) / (r.y - p.y);
                        a = min(a, x);
                        b = max(b, x);
                    }
                }
                lo = max(lo, a);
                hi = min(hi, b);
            }
            if hi > lo && hi - lo < 1.0e8 && (hi - lo) * (y - y0) > most + 1e-6 {
                most = (hi - lo) * (y - y0);
                best = Some([lo, y0, hi, y]);
            }
        }
    }
    best
}

/// Measures the plan against the rules for homes that need its doors.
fn measure(m: &mut Model, p: &Plan) {
    let shut = |z: Zone| z == Zone::Private || z == Zone::Wet;
    for g in p.gates.iter() {
        let e = &p.edges[g.edge];
        let (a, b) = (&p.cells[e.a], &p.cells[e.b]);
        let owned = a.owner == e.b || b.owner == e.a;
        // Bad if a bedroom or a bathroom is the way to a room of others.
        let bad = !owned && (shut(a.want.zone) && b.want.zone != Zone::Pass && b.want.zone != Zone::Public || shut(b.want.zone) && a.want.zone != Zone::Pass && a.want.zone != Zone::Public);
        m.check("home.through", if bad { 0.0 } else { 1.0 }, 1.0, false);
    }
    for (i, k) in p.cells.iter().enumerate() {
        if k.want.zone == Zone::Pass && k.knee == 0 {
            let w = min(mag(off(k.c[0], k.c[1], k.c[3])), mag(off(k.c[1], k.c[2], k.c[0])));
            m.check("home.hall", w - 0.15, 0.914, false);
        }
        if k.want.name == "living room" || k.want.name == "great room" {
            m.check("home.living", area(&k.c), 11.15, false);
        }
        if k.want.zone == Zone::Private && k.want.name.contains("bedroom") {
            let near = p.cells.iter().any(|o| o.want.zone == Zone::Wet && (o.owner == i || o.want.name == "bathroom" && o.storey <= k.storey + 1 && k.storey <= o.storey + 1));
            m.check("home.wc", if near { 1.0 } else { 0.0 }, 1.0, false);
        }
    }
}

/// Furniture, in the largest rectangle that the room holds.
fn fit_out(m: &mut Model, p: &Plan, i: usize, z: f64, clear: f64, vaulted: bool, garden: &Vec<usize>, flight: Option<[f64; 4]>, stair: bool, rng: &mut Rng) {
    let k = &p.cells[i];
    let r = match square(&k.c) {
        Some(r) => r,
        None => return,
    };
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 0.9 || d < 0.9 {
        return;
    }
    let keep = stand(m, k.c[0], k.c[1]);
    let l = max(dist2(k.c[0], k.c[1]), 1e-9);
    let dir = p2((k.c[1].x - k.c[0].x) / l, (k.c[1].y - k.c[0].y) / l);
    let to = |q: V2| p2((q.x - k.c[0].x) * dir.x + (q.y - k.c[0].y) * dir.y, (q.y - k.c[0].y) * dir.x - (q.x - k.c[0].x) * dir.y);
    let mut out = [false; 4];
    let mut ways: Vec<(bool, f64, f64, f64)> = Vec::new();
    let mut add = |q: V2, wide: f64| {
        // The side of the rectangle that the door is nearest to.
        let far = [mag(q.y - r[1]), mag(q.x - r[2]), mag(q.y - r[3]), mag(q.x - r[0])];
        let mut s = 0;
        for j in 1..4 {
            if far[j] < far[s] {
                s = j;
            }
        }
        ways.push(match s {
            0 => (false, r[1], q.x, wide),
            1 => (true, r[2], q.y, wide),
            2 => (false, r[3], q.x, wide),
            _ => (true, r[0], q.y, wide),
        });
    };
    for g in p.gates.iter() {
        let e = &p.edges[g.edge];
        if e.a == i || e.b == i {
            add(to(half_way(e)), g.w);
        }
    }
    for (j, e) in p.edges.iter().enumerate() {
        if e.a == i && e.b == ANY {
            if dist2(e.p, e.q) > 0.5 * dist2(k.c[e.side], k.c[(e.side + 1) % 4]) {
                out[e.side] = true;
            }
            if j == p.entry || garden.contains(&j) {
                add(to(half_way(e)), 1.5);
            }
        }
    }
    let mut room = Room::new(r, z, clear - 0.015, out, ways, Look::Modern);
    if let (Some(f), true) = (flight, stair) {
        room.bar_off([f[0] - 0.05, f[1] - 0.5, f[2] + 0.05, f[3] + 0.5]);
    }
    let mut worst = 0.0;
    for j in 0..4 {
        let q = to(k.c[j]);
        let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])][j];
        worst = max(worst, dist2(q, c));
    }
    if vaulted {
        room = room.open_above();
    }
    if worst < 0.05 {
        furnish(m, k.want.name, &mut room, rng);
    } else {
        furniture(m, k.want.name, &mut room, rng);
    }
    m.frame = keep;
}
