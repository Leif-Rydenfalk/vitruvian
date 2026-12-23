//! The design moves of a house, in ten families. A house takes one move from
//! each, so every combination has a number, as with towers. The roofs are
//! height fields, which lets a wave or a fold cover any outline.

use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{Cover, Style, BUILDS};
use crate::region::*;

pub const OUTLINE: usize = 0;
pub const LINE: usize = 1;
pub const ROOF: usize = 2;
pub const FINISH: usize = 3;
pub const WINDOW: usize = 4;
pub const SCREEN: usize = 5;
pub const WALL: usize = 6;
pub const SECOND: usize = 7;
pub const TRIM: usize = 8;
pub const DETAIL: usize = 9;

/// Where each family starts, and its name.
pub const FAMILIES: [(&str, usize); 10] = [("Outline", 5), ("Plan line", 4), ("Roof", 15), ("Roof finish", 6), ("Windows", 12), ("Screens", 6), ("Walls", 9), ("Second wall", 9), ("Trim", 5), ("Detail", 5)];

pub const MOVES: [(&str, &str, u8); 76] = [
    ("free", "Outline of its own", 0), ("block", "Block", 0), ("ell", "L shape", 0), ("you", "U shape", 0), ("court", "Courtyard", 0),
    ("straight", "Straight", 0), ("angled", "Angled", 0), ("curved", "Curved", 1), ("ess", "S-curve", 1),
    ("flat", "Flat roof", 0), ("eaves", "Floating slab", 0), ("gable", "Gable", 0), ("hip", "Hip", 0), ("shed", "Single slope", 1),
    ("butterfly", "Butterfly", 2), ("vault", "Barrel vault", 1), ("vaults", "Row of vaults", 2), ("wave", "Wave", 2), ("saddle", "Saddle", 2),
    ("folds", "Folded", 2), ("sawtooth", "Sawtooth", 2), ("shell", "Shell", 2), ("drape", "Draped cloth", 2), ("sweep", "Swept corner", 2),
    ("zinc", "Zinc", 0), ("black-metal", "Black metal", 0), ("copper", "Copper", 1), ("tiles", "Clay tiles", 0), ("turf", "Living turf", 1), ("slate", "Slate", 0),
    ("ribbon", "Ribbon windows", 0), ("whole-glass", "Whole walls of glass", 0), ("pairs", "Pairs", 0), ("slots", "Tall slots", 1), ("squares", "Square windows", 0),
    ("arches", "Arches", 1), ("segments", "Segment heads", 0), ("mullions", "Fine mullions", 0), ("french", "French windows", 0), ("panorama", "Panorama panes", 0),
    ("sash", "Sash windows", 0), ("workshop", "Workshop glazing", 1),
    ("bare", "No screens", 0), ("upright-fins", "Upright fins", 1), ("louvres", "Louvres", 1), ("lattice", "Lattice", 1), ("shutters", "Shutters", 0), ("hoods", "Window hoods", 0),
    ("wall-larch", "Larch", 0), ("wall-charred", "Charred timber", 0), ("wall-brick", "Brick", 0), ("wall-stone", "Rubble stone", 0), ("wall-limestone", "Limestone", 0),
    ("wall-white", "White render", 0), ("wall-plaster", "Lime plaster", 0), ("wall-concrete", "Concrete", 0), ("wall-earth", "Rammed earth", 0),
    ("with-larch", "Larch", 0), ("with-charred", "Charred timber", 0), ("with-brick", "Brick", 0), ("with-stone", "Rubble stone", 0), ("with-limestone", "Limestone", 0),
    ("with-white", "White render", 0), ("with-plaster", "Lime plaster", 0), ("with-concrete", "Concrete", 0), ("with-earth", "Rammed earth", 0),
    ("trim-black", "Black metal", 0), ("trim-white", "White", 0), ("trim-bronze", "Bronze", 0), ("trim-oak", "Oak", 0), ("trim-steel", "Steel", 0),
    ("plain", "Plain", 0), ("band", "Band course", 0), ("cornice", "Cornice", 1), ("piers", "Piers", 0), ("quoins", "Corner stones", 1),
];

const FINISHES: [Mat; 6] = [Mat::Steel, Mat::DarkMetal, Mat::Bronze, Mat::ClayTile, Mat::Grass, Mat::Slate];
const TRIMS: [Mat; 5] = [Mat::DarkMetal, Mat::Whitewash, Mat::Bronze, Mat::Oak, Mat::Steel];

/// Bay, share of glass, sill, head, top, panes across and up.
const WINDOWS: [(f64, f64, f64, f64, Top, u8, u8); 12] = [
    (3.4, 0.92, 0.9, 2.35, Top::Flat, 3, 1), (3.6, 0.94, 0.05, 2.75, Top::Flat, 2, 1), (2.8, 0.62, 0.45, 2.6, Top::Flat, 2, 1), (1.7, 0.4, 0.08, 2.75, Top::Flat, 1, 1),
    (2.7, 0.52, 0.8, 2.3, Top::Flat, 1, 1), (2.7, 0.58, 0.1, 2.65, Top::Round, 2, 1), (2.6, 0.5, 0.6, 2.45, Top::Segment, 2, 3), (2.9, 0.68, 0.5, 2.55, Top::Flat, 4, 3),
    (2.4, 0.5, 0.08, 2.5, Top::Flat, 2, 4), (4.2, 0.95, 0.35, 2.7, Top::Flat, 1, 1), (2.5, 0.42, 0.7, 2.45, Top::Flat, 2, 2), (3.8, 0.82, 0.7, 2.75, Top::Flat, 5, 4),
];

pub type Pick = [usize; 10];
pub type Lock = [Option<usize>; 10];

pub fn first(family: usize) -> usize {
    let mut n = 0;
    for f in 0..family {
        n += FAMILIES[f].1;
    }
    n
}

pub fn count() -> u64 {
    let mut n = 1;
    for f in FAMILIES.iter() {
        n *= f.1 as u64;
    }
    n
}

/// The number of a design, from 1.
pub fn number(p: &Pick) -> u64 {
    let mut n = 0;
    for f in 0..10 {
        n = n * FAMILIES[f].1 as u64 + p[f] as u64;
    }
    n + 1
}

pub fn from_number(n: u64) -> Pick {
    let mut n = (if n > 0 { n - 1 } else { 0 }) % count();
    let mut p = [0; 10];
    for i in 0..10 {
        let f = 9 - i;
        p[f] = (n % FAMILIES[f].1 as u64) as usize;
        n /= FAMILIES[f].1 as u64;
    }
    p
}

/// Reads move names and a design number, split by commas.
pub fn read(text: &str) -> Lock {
    let mut l = [None; 10];
    for word in text.split(',') {
        let word = word.trim();
        if let Ok(n) = word.parse::<u64>() {
            let p = from_number(n);
            for f in 0..10 {
                l[f] = Some(p[f]);
            }
        }
        for f in 0..10 {
            for i in 0..FAMILIES[f].1 {
                if MOVES[first(f) + i].0 == word {
                    l[f] = Some(i);
                }
            }
        }
    }
    l
}

/// How well the parts go together, and with the climate and the material.
fn harmony(p: &Pick, snow: f64) -> f64 {
    let mut loud = 0;
    for f in 0..10 {
        loud += MOVES[first(f) + p[f]].2 as usize;
    }
    let mut s = [0.0, 2.0, 3.2, 3.2, 1.0, -2.0, -5.0, -8.0, -11.0, -14.0, -17.0, -20.0][loud];
    let b = &BUILDS[p[WALL]];
    let w = &WINDOWS[p[WINDOW]];
    let (roof, finish) = (p[ROOF], p[FINISH]);
    // Snow slides from steep roofs and lies on flat ones.
    let steep = roof == 2 || roof == 3 || roof == 10;
    if steep {
        s += 5.0 * (snow - 0.35);
    } else if [0, 1, 5, 9, 12, 13].contains(&roof) {
        s -= 9.0 * max(0.0, snow - 0.5);
    }
    // What the wall can lose, and what it can span.
    s -= 9.0 * max(0.0, w.1 - b.open);
    if w.4 != Top::Flat && !b.arch {
        s -= 6.0;
    }
    // Small panes, shutters and corner stones belong to old roofs.
    let old = roof == 2 || roof == 3;
    let small = [6, 8, 10].contains(&p[WINDOW]);
    if !old && (p[DETAIL] == 2 || p[DETAIL] == 4 || p[SCREEN] >= 4) || small && !old && roof > 0 {
        s -= 4.5;
    }
    if old && w.1 > 0.9 {
        s -= 1.0;
    }
    if p[SCREEN] == 4 && w.1 > 0.6 {
        s -= 5.0;
    }
    // Tiles and slates want a slope that is straight.
    let straight = [2, 3, 4].contains(&roof);
    if (finish == 3 || finish == 5) && !straight {
        s -= 6.0;
    }
    if finish == 4 {
        s += if steep { -4.0 } else if [0, 13, 14].contains(&roof) { 1.0 } else { 0.0 };
    }
    // Two walls that differ, and that builders have paired before.
    if p[WALL] == p[SECOND] {
        s -= 1.0;
    } else if b.mates.contains(&BUILDS[p[SECOND]].wall) {
        s += 1.6;
    }
    if [4, 5, 6, 12].contains(&p[WINDOW]) && p[SCREEN] == 3 {
        s -= 1.0;
    }
    s
}

/// Designs a house within a lock, a climate and what beams can reach.
pub fn design(l: &Lock, snow: f64, rng: &mut Rng) -> Pick {
    let mut best = [0; 10];
    let mut top = -1.0e9;
    for _ in 0..28 {
        let mut p = [0; 10];
        for f in 0..10 {
            p[f] = l[f].unwrap_or(rng.below(FAMILIES[f].1));
        }
        // Rooms know best how to stand, so most outlines are free.
        if l[OUTLINE].is_none() && rng.chance(0.75) {
            p[OUTLINE] = 0;
        }
        if l[LINE].is_none() && rng.chance(0.3) {
            p[LINE] = 0;
        }
        let s = harmony(&p, snow) + rng.range(0.0, 1.5);
        if s > top {
            top = s;
            best = p;
        }
    }
    best
}

/// What the design says about walls, windows and the roof.
pub fn style(p: &Pick, span: f64) -> Style {
    let b = &BUILDS[p[WALL]];
    let mate = BUILDS[p[SECOND]].wall;
    let w = &WINDOWS[p[WINDOW]];
    let ratio = min(w.1, max(b.open, 0.34));
    let bay = limit(min(w.0, min(b.span / ratio, span * 0.72)), 1.5, 4.2);
    let finish = FINISHES[p[FINISH]];
    let cover = match p[ROOF] {
        0 => Cover::Shell(0, finish),
        1 => Cover::Eaves,
        2 => Cover::Gable(finish, 0.85),
        3 => Cover::Hip(finish, 0.55),
        k => Cover::Shell(k as u8, finish),
    };
    Style {
        name: "invented", wall: b.wall, trim: TRIMS[p[TRIM]], ground: if (p[TRIM] + p[SECOND]) % 3 == 0 { mate } else { b.wall }, accent: mate,
        bay, ratio, sill: w.2, head: w.3, top: if b.arch { w.4 } else { Top::Flat }, across: w.5, up: w.6, cover,
        balcony: if ratio > 0.55 { 2 } else { 0 }, cornice: p[DETAIL] == 2, piers: p[DETAIL] == 3, band: p[DETAIL] == 1, quoins: p[DETAIL] == 4,
        frame: false, hood: p[SCREEN] == 5, shutters: p[SCREEN] == 4, screen: if p[SCREEN] < 4 { p[SCREEN] as u8 } else { 0 },
    }
}

/// Writes the design down.
pub fn describe(m: &mut Model, p: &Pick) {
    m.fact("Design number", format!("{} of {}", number(p), count()));
    let mut s = String::new();
    for f in 0..10 {
        if f > 0 {
            s.push_str(", ");
        }
        s.push_str(MOVES[first(f) + p[f]].1);
    }
    m.fact("Moves", s);
}

/// How high a shell roof stands over the walls. `s` runs along the longer
/// side and `c` across it, both from 0 to 1; `long` and `wide` are metres.
fn rise(sort: u8, s: f64, c: f64, long: f64, wide: f64, k: f64) -> f64 {
    let h = limit(wide * 0.22, 1.1, 2.2);
    let hump = |x: f64| 1.0 - (2.0 * x - 1.0) * (2.0 * x - 1.0);
    match sort {
        0 => 0.05,
        4 => 0.1 + h * if k < 0.5 { c } else { 1.0 - c },
        5 => {
            let d = c - (0.36 + 0.28 * k);
            0.12 + 1.6 * h * if d < 0.0 { -d } else { d }
        }
        6 => 0.1 + h * root(max(0.0, hump(c))),
        7 => {
            let n = max(2.0, (long / 4.6).floor());
            let u = s * n - (s * n).floor();
            0.12 + 1.25 * root(max(0.0, hump(u)))
        }
        8 => 0.2 + h * (0.5 + 0.5 * sin(TAU * (1.15 * s + k))) * (0.7 + 0.3 * c),
        9 => 0.2 + h * (0.25 + 2.6 * (s - 0.5) * (s - 0.5) - 1.0 * (c - 0.5) * (c - 0.5)),
        10 => {
            let n = max(2.0, (long / 4.2).floor());
            let u = s * n - (s * n).floor();
            0.1 + 1.7 * if u < 0.5 { 2.0 * u } else { 2.0 - 2.0 * u }
        }
        11 => {
            let n = max(2.0, (long / 4.8).floor());
            let u = s * n - (s * n).floor();
            0.1 + 1.5 * if u < 0.88 { u / 0.88 } else { (1.0 - u) / 0.12 }
        }
        12 => 0.12 + 1.15 * h * root(max(0.0, 1.0 - 0.5 * ((2.0 * s - 1.0) * (2.0 * s - 1.0) + (2.0 * c - 1.0) * (2.0 * c - 1.0)))) * 0.9,
        13 => 0.15 + 1.25 * h * smooth(noise(s * long * 0.13 + 40.0 * k, c * wide * 0.13 + 7.0, 11) * 1.3 - 0.15),
        _ => {
            let (u, v) = (if k < 0.5 { s } else { 1.0 - s }, if (k * 4.0) as usize % 2 == 0 { c } else { 1.0 - c });
            0.12 + 1.5 * h * u * root(u) * (0.25 + 0.75 * v)
        }
    }
}

/// Lays a roof over an outline made of tiles, from its field of heights.
/// Returns the top.
pub fn shell(m: &mut Model, st: &Style, sort: u8, mat: Mat, tiles: &Vec<R>, z: f64) -> f64 {
    let map = grown(tiles, 0.0);
    let (x0, y0, x1, y1) = (map.xs[0], map.ys[0], map.xs[map.xs.len() - 1], map.ys[map.ys.len() - 1]);
    let along_x = x1 - x0 >= y1 - y0;
    let (long, wide) = if along_x { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
    // The house itself draws the free number.
    let k = (long * 7.31 + wide * 3.17) - (long * 7.31 + wide * 3.17).floor();
    let high = |x: f64, y: f64| -> f64 {
        let (s, c) = ((x - x0) / (x1 - x0), (y - y0) / (y1 - y0));
        let (s, c) = if along_x { (s, c) } else { (c, s) };
        max(0.05, rise(sort, limit(s, 0.0, 1.0), limit(c, 0.0, 1.0), long, wide, k))
    };
    let far = if sort == 0 { 0.22 } else { 0.75 };
    let thick = if mat == Mat::Grass { 0.34 } else { 0.2 };
    let sharp = sort == 10 || sort == 11 || sort == 5;
    let normal = |x: f64, y: f64| -> V3 {
        let e = 0.05;
        unit(p3((high(x - e, y) - high(x + e, y)) / (2.0 * e), (high(x, y - e) - high(x, y + e)) / (2.0 * e), 1.0))
    };
    let out = grown(tiles, far);
    let step = 0.45;
    let mut top = z;
    m.el(Kind::Roof, "roof");
    for t in out.tiles(2).iter() {
        let (n, q) = (max(1.0, ceil((t[2] - t[0]) / step)) as usize, max(1.0, ceil((t[3] - t[1]) / step)) as usize);
        for j in 0..q {
            for i in 0..n {
                let at = |a: usize, b: usize| p2(lerp(t[0], t[2], a as f64 / n as f64), lerp(t[1], t[3], b as f64 / q as f64));
                let c = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let mut p = [p3(0.0, 0.0, 0.0); 4];
                let mut e = [p3(0.0, 0.0, 1.0); 4];
                for a in 0..4 {
                    p[a] = p3(c[a].x, c[a].y, z + high(c[a].x, c[a].y));
                    top = max(top, p[a].z + thick);
                    e[a] = normal(c[a].x, c[a].y);
                }
                if sharp {
                    let flat = unit(cross(sub(p[1], p[0]), sub(p[3], p[0])));
                    e = [flat; 4];
                }
                let up = p3(0.0, 0.0, thick);
                for (a, b, d) in [(0, 1, 2), (0, 2, 3)] {
                    m.tri_n(mat, add(p[a], up), add(p[b], up), add(p[d], up), e[a], e[b], e[d]);
                    m.tri_n(Mat::Timber, p[a], p[d], p[b], mul(e[a], -1.0), mul(e[d], -1.0), mul(e[b], -1.0));
                }
            }
        }
    }
    m.el(Kind::Roof, "fascia");
    let face = if mat == Mat::Grass { Mat::DarkMetal } else { st.trim };
    for g in out.edges(2, 1).iter() {
        let (a, b) = g.ends();
        let n = max(1.0, ceil(dist2(a, b) / step)) as usize;
        for i in 0..n {
            let at = |i: usize| p2(lerp(a.x, b.x, i as f64 / n as f64), lerp(a.y, b.y, i as f64 / n as f64));
            let (c, d) = (at(i), at(i + 1));
            let (u, v) = (z + high(c.x, c.y), z + high(d.x, d.y));
            m.quad(face, p3(c.x, c.y, u - 0.02), p3(d.x, d.y, v - 0.02), p3(d.x, d.y, v + thick + 0.03), p3(c.x, c.y, u + thick + 0.03));
        }
    }
    if sort == 0 {
        return top;
    }
    // The walls go up to meet the roof: glass where there is room for it.
    for g in grown(tiles, 0.0).edges(2, 1).iter() {
        let (a, b) = g.ends();
        let l = along(a, b);
        let glazed = st.ratio > 0.55;
        let n = max(1.0, ceil(l.l / step)) as usize;
        for i in 0..n {
            let (u0, u1) = (l.l * i as f64 / n as f64, l.l * (i + 1) as f64 / n as f64);
            let (c, d) = (l.flat(u0, 0.0), l.flat(u1, 0.0));
            let (h0, h1) = (high(c.x, c.y), high(d.x, d.y));
            let glass = glazed && min(h0, h1) > 0.4;
            m.el(if glass { Kind::Window } else { Kind::Wall }, if glass { "clerestory" } else { "upper wall" });
            let mat = if glass { Mat::Glass } else { st.wall };
            for (v, turn) in if glass { [(0.02, false), (0.0, true)] } else { [(0.18, false), (-0.18, true)] } {
                let (p, q) = (l.flat(u0, v), l.flat(u1, v));
                let (e, f, g, h) = (p3(p.x, p.y, z), p3(q.x, q.y, z), p3(q.x, q.y, z + h1), p3(p.x, p.y, z + h0));
                if turn {
                    m.quad(if glass { mat } else { Mat::Partition }, f, e, h, g);
                } else {
                    m.quad(mat, e, f, g, h);
                }
            }
            if glass && i % 3 == 0 {
                m.block(st.trim, &l, max(0.0, u0 - 0.03), u0 + 0.03, -0.05, 0.07, z, z + h0);
            }
        }
    }
    top
}
