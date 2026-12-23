//! Builds from a merged book of rules, and from nothing else: there is no
//! castle and no villa in this file. Rooms stand in wings around a court, each
//! wing with a gallery on the court side, and the values of the merged wishes
//! decide how closed, high, thick, glazed, crowned and wet it all is.

use crate::book::{self, *};
use crate::court::{self, Coat};
use crate::furnish::{furnish, Look, Room};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, way};

const SLAB: f64 = 0.32;
/// A stair and a lift or washrooms side by side.
const TOWER: f64 = 5.2;

#[derive(Clone, Copy)]
struct Wing {
    at: V2,
    quarter: u8,
    long: f64,
    /// Stair towers at its two ends.
    ends: [bool; 2],
    /// Its ends lean against other wings.
    held: [bool; 2],
    front: bool,
}

struct Cell {
    /// Index in the list of wanted rooms, or nothing for a fill.
    room: Option<usize>,
    name: String,
    x0: f64,
    x1: f64,
    /// The upper part of a hall that starts below.
    upper: bool,
    open: bool,
}

struct Shape {
    w: f64,
    h: f64,
    /// Depth of the rooms and width of the gallery.
    deep: f64,
    pass: f64,
    wings: Vec<Wing>,
    floors: usize,
    gate: Option<(f64, f64)>,
}

fn wings(w: f64, h: f64, b: f64, n: usize) -> Vec<Wing> {
    let mut out = vec![Wing { at: p2(-w / 2.0, h / 2.0 - b), quarter: 0, long: w, ends: [true, true], held: [false, false], front: false }];
    let ahead = if n == 4 { b } else { 0.0 };
    if n >= 2 {
        out.push(Wing { at: p2(-w / 2.0 + b, -h / 2.0 + ahead), quarter: 1, long: h - b - ahead, ends: [n < 4, false], held: [n == 4, true], front: false });
    }
    if n >= 3 {
        out.push(Wing { at: p2(w / 2.0 - b, h / 2.0 - b), quarter: 3, long: h - b - ahead, ends: [false, n < 4], held: [true, n == 4], front: false });
    }
    if n >= 4 {
        out.push(Wing { at: p2(w / 2.0, -h / 2.0 + b), quarter: 2, long: w, ends: [true, true], held: [false, false], front: true });
    }
    out
}

/// The free stretches of a wing on one storey.
fn runs(g: &Shape, wing: usize, f: usize) -> Vec<(f64, f64)> {
    let q = &g.wings[wing];
    let a = if q.ends[0] { TOWER } else { 0.0 };
    let b = q.long - if q.ends[1] { TOWER } else { 0.0 };
    match g.gate {
        Some((u, v)) if q.front && f == 0 => vec![(a, u), (v, b)],
        _ => vec![(a, b)],
    }
}

fn room_for(g: &Shape) -> f64 {
    let mut s = 0.0;
    for f in 0..g.floors {
        for i in 0..g.wings.len() {
            for r in runs(g, i, f) {
                s += r.1 - r.0;
            }
        }
    }
    s
}

/// Lays the rooms in the wings: the private ones far from the way in, those
/// that want height high up, and halls of two storeys one above the other.
fn lay(g: &Shape, b: &Merged, rng: &mut Rng) -> (Vec<Vec<Vec<Cell>>>, f64) {
    // One bin for each free stretch: storey, wing, from, to.
    let mut bins: Vec<(usize, usize, f64, f64)> = Vec::new();
    for f in 0..g.floors {
        for i in 0..g.wings.len() {
            for r in runs(g, i, f) {
                bins.push((f, i, r.0, r.1));
            }
        }
    }
    let far = |bin: &(usize, usize, f64, f64)| -> f64 {
        let q = &g.wings[bin.1];
        let mid = (bin.2 + bin.3) / 2.0;
        let d = if q.front { 0.1 } else if q.quarter == 0 { 0.85 } else { 0.5 };
        limit(d + bin.0 as f64 * 0.12 + if mid > q.long * 0.6 { 0.03 } else { 0.0 }, 0.0, 1.0)
    };
    let mut best: Vec<(usize, usize)> = Vec::new();
    let mut score = 1.0e18;
    let halls: Vec<usize> = (0..b.rooms.len()).filter(|i| b.rooms[*i].tall > 1 && g.floors > 1).collect();
    let tries = 160;
    for _ in 0..tries {
        let mut left: Vec<f64> = bins.iter().map(|x| x.3 - x.2).collect();
        let mut put: Vec<(usize, usize)> = Vec::new();
        let mut cost = 0.0;
        for i in halls.iter() {
            let need = b.rooms[*i].area / g.deep;
            let mut to = (1.0e9, 0, 0);
            for (k, x) in bins.iter().enumerate() {
                if x.0 > 0 || g.wings[x.1].front {
                    continue;
                }
                let up = bins.iter().position(|y| y.0 == 1 && y.1 == x.1).unwrap_or(k);
                let c = (far(x) - b.rooms[*i].deep) * (far(x) - b.rooms[*i].deep) + if left[k] < need { 50.0 + need - left[k] } else { 0.0 } + rng.range(0.0, 0.12);
                if c < to.0 {
                    to = (c, k, up);
                }
            }
            left[to.1] -= need;
            left[to.2] -= need;
            cost += to.0;
            put.push((*i, to.1));
        }
        let mut order: Vec<(f64, usize)> = (0..b.rooms.len()).filter(|i| !halls.contains(i)).map(|i| (-b.rooms[i].area * rng.range(0.6, 1.4), i)).collect();
        order.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
        for (_, i) in order {
            let r = &b.rooms[i];
            let need = max(r.area / g.deep, 3.0);
            let mut to = (1.0e9, 0);
            for (k, x) in bins.iter().enumerate() {
                let up = if g.floors > 1 { x.0 as f64 / (g.floors - 1) as f64 } else { r.up };
                let mut c = (far(x) - r.deep) * (far(x) - r.deep) + 1.6 * (up - r.up) * (up - r.up) + rng.range(0.0, 0.2);
                if x.0 > 0 && (r.purpose == 0 || r.purpose == 7 || r.purpose == 8 || r.name.contains("spa")) {
                    c += 4.0;
                }
                // The first room stands by the gate, and cars too.
                if r.purpose == 0 && g.gate.is_some() && !g.wings[x.1].front {
                    c += 9.0;
                }
                if left[k] < need * 0.86 {
                    c += 6.0 + 2.0 * (need - left[k]);
                }
                if c < to.0 {
                    to = (c, k);
                }
            }
            left[to.1] -= need;
            cost += to.0;
            put.push((i, to.1));
        }
        for (k, l) in left.iter().enumerate() {
            let all = bins[k].3 - bins[k].2;
            cost += if *l < 0.0 { 30.0 * (l * l) / all } else { 0.6 * l / all };
        }
        if cost < score {
            score = cost;
            best = put;
        }
    }
    let mut out: Vec<Vec<Vec<Cell>>> = Vec::new();
    for _ in 0..g.floors {
        out.push((0..g.wings.len()).map(|_| Vec::new()).collect());
    }
    let mut worst = 1.0;
    for (k, x) in bins.iter().enumerate() {
        let (f, i) = (x.0, x.1);
        let mut at = x.2;
        // Halls first, at the same place on both storeys.
        for (r, bin) in best.iter() {
            if halls.contains(r) && bins[*bin].1 == i && (f == 0 || f == 1) {
                let l = min(b.rooms[*r].area / g.deep, x.3 - at);
                out[f][i].push(Cell { room: Some(*r), name: b.rooms[*r].name.clone(), x0: at, x1: at + l, upper: f == 1, open: false });
                at += l;
            }
        }
        let mut list: Vec<(Option<usize>, String, f64)> = best.iter().filter(|p| p.1 == k && !halls.contains(&p.0)).map(|p| (Some(p.0), b.rooms[p.0].name.clone(), max(b.rooms[p.0].area / g.deep, 3.0))).collect();
        // By the gate stands who receives; the garage opens to the passage.
        if g.wings[i].front && f == 0 {
            let first = x.2 < g.wings[i].long / 2.0;
            list.sort_by_key(|q| {
                let near = match q.0 { Some(r) if b.rooms[r].name.contains("garage") || b.rooms[r].purpose == 0 => 1, _ => 0 };
                if first { near } else { -near }
            });
        }
        let mut free = x.3 - at;
        let mut sum: f64 = list.iter().map(|q| q.2).sum();
        // What is left over becomes roof terrace or common rooms.
        let top = f + 1 == g.floors && f > 0;
        while free - sum > 0.16 * sum + 0.3 && free - sum > 3.4 {
            let spare = free - sum;
            let last = spare < 15.0;
            let l = if last { spare } else { 11.0 };
            let name = if top && b.value[ROOFLIFE] > 0.25 { "roof terrace" } else if f == 0 { ["lounge", "winter garden", "store"][rng.below(3)] } else { ["lounge", "study", "guest room"][rng.below(3)] };
            if name == "roof terrace" {
                list.push((None, name.to_string(), spare));
                sum += spare;
            } else {
                list.push((None, name.to_string(), l));
                sum += l;
            }
        }
        let k = if sum > 0.01 { free / sum } else { 1.0 };
        worst = min(worst, k);
        for (r, name, l) in list {
            let l = l * k;
            let open = name == "roof terrace";
            out[f][i].push(Cell { room: r, name, x0: at, x1: at + l, upper: false, open });
            at += l;
            free -= l;
        }
    }
    (out, worst)
}

/// Openings in a wall of `l` by `h` that make up a share of glass, and their area.
fn glaze(l: f64, h: f64, share: f64, pane: f64, arch: f64, ground: bool) -> (Vec<Open>, f64) {
    let mut out = Vec::new();
    if l < 0.9 || share < 0.004 {
        return (out, 0.0);
    }
    if share >= 0.42 {
        // Glass from floor to beam, with piers that take the rest.
        let (sill, head) = (0.1, h - 0.34);
        let n = max(1.0, (l / max(pane, 1.0) + 0.5).floor());
        let bay = l / n;
        let w = limit(share * h * bay / (head - sill), 0.5, bay - 0.14);
        let top = if arch > 0.55 && w < 3.4 { Top::Round } else { Top::Flat };
        for i in 0..n as usize {
            out.push(Open { u: (i as f64 + 0.5) * bay, w, sill, head, top, fill: Fill::Window(if w > 2.6 { 2 } else { 1 }, 1) });
        }
        return (out, n * (w * (head - sill) - if top == Top::Round { w * w * 0.11 } else { 0.0 }));
    }
    let slit = ground && share < 0.06;
    let w = if slit { 0.34 } else { limit(pane, 0.5, 2.0) };
    let sill = if slit { 1.5 } else { 0.85 };
    let head = if slit { min(h - 0.5, 3.1) } else { min(h - 0.45, 3.0) };
    let n = limit(ceil(share * l * h / (w * (head - sill)) - 0.2), 1.0, (l / (w + 0.45)).floor());
    if n < 1.0 {
        return (out, 0.0);
    }
    let top = if arch < 0.4 { Top::Flat } else if w < 1.3 && arch < 0.8 { Top::Pointed } else { Top::Round };
    for i in 0..n as usize {
        out.push(Open { u: (i as f64 + 0.5) * l / n, w, sill, head, top, fill: Fill::Window(if w > 1.1 { 2 } else { 1 }, 2) });
    }
    (out, n * (w * (head - sill) - w * arch_rise(top, w) * 0.24))
}

/// Tables, beds and seats in rows, for rooms that many people share.
fn rows(m: &mut Model, sort: &str, r: [f64; 4], z: f64) {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    match sort {
        "beds" => {
            let n = max(1.0, (w / 2.5).floor()) as usize;
            for i in 0..n {
                let x = r[0] + w * (i as f64 + 0.5) / n as f64;
                m.bed(x - 0.48, r[3] - 2.2, z, 0.95);
                m.el(Kind::Furniture, "bedside table");
                m.cube(Mat::Whitewash, x + 0.62, r[3] - 0.6, z, x + 1.02, r[3] - 0.15, z + 0.7);
            }
        }
        "desks" => {
            let (n, k) = (((w - 1.6) / 1.7) as usize, ((d - 2.2) / 1.5) as usize);
            for i in 0..n {
                for j in 0..k {
                    m.table(r[0] + 2.2 + i as f64 * 1.7, r[1] + 1.5 + j as f64 * 1.5, z, 0.65, 1.2, 0);
                    let x = r[0] + 2.98 + i as f64 * 1.7;
                    for e in [0.1, 0.7] {
                        let y = r[1] + 1.5 + j as f64 * 1.5 + e;
                        m.cube(Mat::Oak, x, y, z + 0.4, x + 0.4, y + 0.4, z + 0.44);
                        m.cube(Mat::Oak, x + 0.37, y, z, x + 0.41, y + 0.4, z + 0.8);
                    }
                }
            }
            m.el(Kind::Furniture, "board");
            m.cube(Mat::Screen, r[0] + 0.02, r[1] + d * 0.25, z + 0.8, r[0] + 0.07, r[3] - d * 0.2, z + 2.1);
        }
        "seats" => {
            let (n, k) = (((w - 4.4) / 0.95) as usize, ((d - 2.4) / 0.58) as usize);
            m.el(Kind::Furniture, "rows of chairs");
            for i in 0..n {
                for j in 0..k {
                    let (x, y) = (r[0] + 3.8 + i as f64 * 0.95, r[1] + 1.4 + j as f64 * 0.58);
                    m.cube(Mat::Oak, x, y, z + 0.41, x + 0.42, y + 0.46, z + 0.45);
                    m.cube(Mat::Oak, x + 0.39, y, z, x + 0.43, y + 0.46, z + 0.84);
                }
            }
            m.el(Kind::Slab, "stage");
            m.cube(Mat::Oak, r[0], r[1] + 0.9, z, r[0] + 2.4, r[3], z + 0.17);
        }
        _ => {
            let n = max(1.0, ((w - 1.2) / 2.9).floor()) as usize;
            for i in 0..n {
                let x = r[0] + w * (i as f64 + 0.5) / n as f64 - 0.42;
                m.el(Kind::Furniture, "long table");
                let (a, b) = (r[1] + 1.5, r[3] - 0.9);
                m.cube(Mat::Oak, x, a, z + 0.71, x + 0.84, b, z + 0.77);
                for y in [a + 0.3, b - 0.4] {
                    m.cube(Mat::DarkTimber, x + 0.1, y, z, x + 0.74, y + 0.08, z + 0.71);
                }
                for e in [-0.52, 0.98] {
                    m.cube(Mat::Oak, x + e, a, z + 0.42, x + e + 0.36, b, z + 0.47);
                    for y in [a + 0.3, (a + b) / 2.0, b - 0.4] {
                        m.cube(Mat::DarkTimber, x + e + 0.05, y, z, x + e + 0.31, y + 0.06, z + 0.42);
                    }
                }
            }
        }
    }
}

/// Puts into a room what its names ask for, side by side if there are many.
fn fill(m: &mut Model, coat: &Coat, name: &str, r: [f64; 4], z: f64, h: f64, doors: &[(f64, f64)], look: Look, tall: bool, rng: &mut Rng) {
    let names: Vec<&str> = name.split(" and ").collect();
    let n = names.len();
    let w = r[2] - r[0];
    let n = if w / (n as f64) < 3.2 { max(1.0, (w / 3.2).floor()) as usize } else { n };
    for (i, one) in names.iter().take(n).enumerate() {
        let q = [r[0] + w * i as f64 / n as f64, r[1], r[0] + w * (i as f64 + 1.0) / n as f64, r[3]];
        let mine: Vec<f64> = doors.iter().filter(|d| d.0 > q[0] && d.0 < q[2]).map(|d| d.0).collect();
        let big = q[2] - q[0];
        let great = match *one {
            "great hall" if tall && big > 11.5 => "great hall",
            "chapel" | "church" | "quiet room" if big > 6.0 => "chapel",
            "throne room" if big > 6.0 => "throne room",
            "armoury" => "armoury",
            _ => "",
        };
        if !great.is_empty() {
            let bays = max(2.0, (big / 4.2 + 0.5).floor()) as usize;
            if court::dress(m, coat, great, [q[0] + 0.12, q[1] + 0.12, q[2] - 0.12, q[3] - 0.12], bays, z, h, &mine, rng) {
                continue;
            }
        }
        let sort = match *one {
            "classroom" | "scriptorium" => "desks",
            "assembly hall" | "chapter house" | "church" | "quiet room" => "seats",
            "canteen" | "refectory" | "great hall" => "tables",
            "ward" | "treatment room" => "beds",
            _ => "",
        };
        if !sort.is_empty() {
            rows(m, sort, [q[0] + 0.15, q[1] + 0.15, q[2] - 0.15, q[3] - 0.15], z);
            continue;
        }
        let as_name = match *one {
            "salon" | "living room" | "lounge" | "staff room" | "guard room" | "nurses' room" | "throne room" | "winter garden" => "living room",
            "suite" | "chamber" | "guest room" => "main bedroom",
            "cell" => "study bedroom",
            "castle kitchen" => if look == Look::Medieval { "medieval kitchen" } else { "kitchen" },
            "show kitchen" | "school kitchen" | "kitchen" => "kitchen",
            "library" | "study" => "library",
            "gatehouse" | "entrance hall" | "reception" | "porter's lodge" | "hall" => "hall",
            "cellar" => "wine cellar",
            other => other,
        };
        let ways = doors.iter().filter(|d| d.0 > q[0] && d.0 < q[2]).map(|d| (false, q[1], d.0, d.1)).collect();
        let mut room = Room::new(q, z, h, [false, false, true, false], ways, look);
        furnish(m, as_name, &mut room, rng);
    }
}

pub fn build(m: &mut Model, text: &str, rng: &mut Rng) -> f64 {
    let mut b = book::merge(text, rng);
    let v = b.value;
    m.title = b.title.clone();
    // The form that the wishes ask for.
    let n = if v[CLOSED] > 0.8 { 4 } else if v[CLOSED] > 0.5 { 3 } else if v[CLOSED] > 0.25 { 2 } else { 1 };
    let mut floors = limit((v[FLOORS] + 0.5).floor(), 1.0, 6.0) as usize;
    let widest = b.rooms.iter().map(|r| r.area).fold(0.0, max);
    let deep = limit(root(widest / 2.0), 6.9, 9.4);
    let pass = v[PASSAGE] + 0.35;
    let body = deep + pass;
    let mut need: f64 = b.rooms.iter().map(|r| max(r.area / deep, 3.0) * if r.tall > 1 && floors > 1 { 2.0 } else { 1.0 }).sum();
    need *= 1.04;
    let ratio = rng.range(0.92, 1.28);
    let make = |s: f64, floors: usize| {
        let (w, h) = match n {
            4 | 3 => (2.0 * body + s * ratio, 2.0 * body + s / ratio),
            2 => (body + s * ratio, body + s),
            _ => (2.0 * TOWER + s, body),
        };
        let w = max(w, 2.0 * TOWER + 9.0);
        let gate = if n == 4 { Some((w / 2.0 - 2.4, w / 2.0 + 2.4)) } else { None };
        Shape { w, h, deep, pass, wings: wings(w, h, body, n), floors, gate }
    };
    let least = if n >= 3 { 11.0 } else { 9.0 };
    while floors > 1 && room_for(&make(least, floors)) > need * 1.45 {
        floors -= 1;
        need = b.rooms.iter().map(|r| max(r.area / deep, 3.0) * if r.tall > 1 && floors > 1 { 2.0 } else { 1.0 }).sum();
    }
    let mut s = least;
    let longest = b.rooms.iter().filter(|r| r.tall > 1).map(|r| r.area / deep).fold(0.0, max);
    while s < 120.0 && (room_for(&make(s, floors)) < need || s < longest * 0.55) {
        s += 0.5;
    }
    let mut g = make(s, floors);
    let (mut cells, mut worst) = lay(&g, &b, rng);
    let mut round = 0;
    while worst < 0.86 && round < 24 {
        s += 1.5;
        round += 1;
        g = make(s, floors);
        (cells, worst) = lay(&g, &b, rng);
    }
    let g = g;
    let rise = v[STOREY];
    let zg = v[RAISED];
    let top_z = zg + floors as f64 * rise;
    let flat = v[SLOPE] < 0.14;
    let over = if floors > 1 && v[OVER] > 0.3 { v[OVER] } else { 0.0 };
    let wet = v[WATER];
    let towers = (v[TOWERS] + 0.5).floor() as usize;
    let look = if b.fresh > 0.42 { Look::Modern } else if b.fresh < 0.2 { Look::Medieval } else { Look::Classic };
    let [low, high, cover, trim] = b.mats;
    let metal = if b.fresh > 0.4 { Mat::DarkMetal } else { Mat::Bronze };
    m.sash = if b.fresh > 0.35 { Mat::DarkMetal } else { Mat::DarkTimber };
    m.lining = Some(if b.fresh > 0.3 { Mat::Whitewash } else { Mat::Plaster });
    let coat = Coat { stone: low, trim, metal, roof: cover, tint: 0, arch: if v[ARCH] > 0.5 { 0 } else { 4 }, modern: 3, flat };
    let floor_mat = if b.fresh > 0.5 { Mat::Oak } else { Mat::FloorStone };
    let wide = pass - 0.35;
    let mut fixed = 0;
    let (mut lit, mut open_low, mut wall_low, mut open_high, mut wall_high, mut open_court, mut wall_court) = (0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut gates: Vec<usize> = Vec::new();
    let mut halls: Vec<(usize, usize)> = Vec::new();
    let mut top = top_z + 1.4;

    m.ground(max(g.w, g.h) * 0.5 + wet + 46.0, Mat::Grass);
    m.look(&g, wet, top_z + v[RISE]);
    for f in 0..floors {
        m.storey = f as i32;
        let z = zg + f as f64 * rise;
        m.place(0.0, 0.0, 0.0, 0.0);
        m.stand_on(z);
        if m.lod == 0 {
            m.storeys.push(Storey { level: z, height: rise });
        }
        let last = f + 1 == floors;
        let out = if last { over } else { 0.0 };
        let mat = if last && floors > 1 { high } else { low };
        let thick = if last && floors > 1 { limit(v[THICK] * 0.45, 0.3, 0.7) } else { v[THICK] };
        let h = rise - SLAB;
        let share = if f == 0 { v[GLASS_LOW] } else { v[GLASS_HIGH] };
        let mut paths: Vec<Vec<usize>> = Vec::new();
        for (i, q) in g.wings.iter().enumerate() {
            m.place(0.0, 0.0, 0.0, 0.0);
            m.seat(q.at.x, q.at.y, 0.0, q.quarter);
            let list = &cells[f][i];
            // Floors, with holes for stairs, lifts and halls.
            let mut holes: Vec<[f64; 4]> = Vec::new();
            let run = ((crate::rules::risers(rise, 0.178).0 + 1) / 2 - 1) as f64 * 0.28;
            for e in 0..2 {
                if q.ends[e] && f > 0 {
                    let x = if e == 0 { 0.12 } else { q.long - 2.52 };
                    holes.push([x, pass + 1.24, x + 2.4, pass + 0.12 + 2.24 + run]);
                    let x = if e == 0 { 2.7 } else { q.long - TOWER + 0.1 };
                    if e == 0 && i == 0 {
                        holes.push([x, pass + 0.03, x + 2.33, pass + 1.78]);
                    }
                }
            }
            for c in list.iter() {
                if c.upper {
                    holes.push([c.x0 + 0.08, pass + 0.08, c.x1 - 0.08, body - 0.02]);
                }
            }
            m.el(Kind::Slab, "floor slab");
            if f == 0 {
                m.cube(Mat::Concrete, 0.0, 0.0, -0.6, q.long, body, z - 0.03);
                deck(m, floor_mat, [0.0, 0.0, q.long, body], z - 0.03, z, &[]);
            } else {
                deck(m, Mat::Concrete, [0.0, 0.0, q.long, body], z - SLAB, z - 0.03, &holes);
                deck(m, floor_mat, [0.0, 0.0, q.long, body], z - 0.03, z, &holes);
            }
            let (ra, rb) = (if q.ends[0] { TOWER } else { 0.0 }, q.long - if q.ends[1] { TOWER } else { 0.0 });
            if m.lod == 0 {
                // A white ceiling, open where a hall goes up or a stair passes.
                let mut gaps: Vec<[f64; 4]> = Vec::new();
                for e in 0..2 {
                    if q.ends[e] {
                        let x = if e == 0 { 0.0 } else { q.long - TOWER };
                        gaps.push([x, pass, x + TOWER, body]);
                    }
                }
                for c in list.iter() {
                    let tall = c.room.map(|r| b.rooms[r].tall > 1 && floors > 1).unwrap_or(false);
                    if c.open || (tall && !c.upper) {
                        gaps.push([c.x0, pass, c.x1, body + out]);
                    }
                }
                m.el(Kind::Slab, "ceiling");
                if let Some((x, y)) = g.gate {
                    if q.front && f == 0 {
                        gaps.push([x, 0.0, y, body]);
                    }
                }
                deck(m, Mat::Ceiling, [0.0, 0.0, q.long, body], z + h - 0.03, z + h - 0.005, &gaps);
                if out > 0.0 {
                    let open: Vec<[f64; 4]> = gaps.iter().filter(|x| x[3] > body + 0.01).copied().collect();
                    deck(m, Mat::Ceiling, [ra, body, rb, body + out - 0.1], z + h - 0.03, z + h - 0.005, &open);
                }
                // Lamps along the gallery.
                m.el(Kind::Furniture, "gallery lights");
                let k = max(1.0, (q.long / 4.5).floor()) as usize;
                for j in 0..k {
                    let x = q.long * (j as f64 + 0.5) / k as f64;
                    if gaps.iter().any(|o| x > o[0] && x < o[2] && o[1] < 0.1) {
                        continue;
                    }
                    m.cube(Mat::Lamp, x - 0.5, pass / 2.0 - 0.04, z + h - 0.09, x + 0.5, pass / 2.0 + 0.04, z + h - 0.03);
                }
            }
            if out > 0.0 {
                m.el(Kind::Slab, "cantilevered floor");
                m.cube(Mat::Concrete, ra, body, z - SLAB, rb, body + out, z - 0.03);
                m.cube(floor_mat, ra, body, z - 0.03, rb, body + out - 0.1, z);
                m.cube(metal, ra - 0.02, body + out - 0.05, z - SLAB - 0.05, rb + 0.02, body + out + 0.06, z + 0.06);
                // What carries it: corbels where it reaches a little, fins where it reaches far.
                let step = if over < 1.3 { 1.5 } else { 3.6 };
                let k = max(1.0, ((rb - ra) / step + 0.5).floor()) as usize;
                m.el(Kind::Beam, "brackets");
                for j in 0..k + 1 {
                    let x = lerp(ra + 0.2, rb - 0.2, j as f64 / k as f64);
                    let drop = min(over * 1.1, rise * 0.62);
                    let w = if over < 1.3 { 0.24 } else { 0.09 };
                    let y = body - 0.05;
                    m.hexa(if over < 1.3 { trim } else { metal }, [
                        p3(x - w, y, z - SLAB - drop), p3(x + w, y, z - SLAB - drop), p3(x + w, y + 0.12, z - SLAB - drop), p3(x - w, y + 0.12, z - SLAB - drop),
                        p3(x - w, y, z - SLAB), p3(x + w, y, z - SLAB), p3(x + w, y + over * 0.92, z - SLAB), p3(x - w, y + over * 0.92, z - SLAB),
                    ]);
                }
            }
            // The gallery, cut in two by the gate.
            let mut mine: Vec<usize> = Vec::new();
            let spans: Vec<(f64, f64)> = match g.gate {
                Some((a, b)) if q.front && f == 0 => vec![(0.0, a), (b, q.long)],
                _ => vec![(0.0, q.long)],
            };
            for (a, b) in spans.iter() {
                mine.push(m.space("gallery", *a, 0.0, *b, pass, h, 0.0, false));
            }
            m.check("corridor.width", wide, 1.118, false);
            let hall_at = |x: f64| if spans.len() > 1 && x > spans[1].0 { mine[1] } else { mine[0] };
            // Stairs, with a lift beside the first and washrooms by the others.
            let mut doors: Vec<Open> = Vec::new();
            for e in 0..2 {
                if !q.ends[e] {
                    continue;
                }
                let x = if e == 0 { 0.12 } else { q.long - 2.52 };
                let gal = hall_at(if e == 0 { 0.1 } else { q.long - 0.1 });
                let a = if e == 0 { 0.0 } else { q.long - 2.6 };
                let sid = m.space("exit stair", a, pass, a + 2.6, body, h, 0.0, false);
                m.spaces[sid].exit = true;
                way(m, gal, sid, x + 0.7, pass, 1.1);
                doors.push(door(x + 0.7, 1.1, 2.15));
                if !last {
                    m.exit_stair(x, pass + 0.12, z, rise, 1.12, f == 0);
                } else if flat && v[ROOFLIFE] > 0.25 {
                    m.exit_stair(x, pass + 0.12, z, rise, 1.12, false);
                }
                if f == 0 {
                    m.link(sid, OUTSIDE, if e == 0 { 0.0 } else { q.long }, pass + 0.7, 1.1);
                }
                let side = if e == 0 { 2.6 } else { q.long - 2.6 };
                m.wall(Kind::Partition, Mat::Partition, p2(side, pass), p2(side, body), z, h, 0.16, &[]);
                // The wall to the first room beside it.
                let x = if e == 0 { TOWER } else { q.long - TOWER };
                m.wall(Kind::Partition, Mat::Partition, p2(x, pass), p2(x, body), z, h, 0.18, &[]);
                let (a, b) = if e == 0 { (2.6, TOWER) } else { (q.long - TOWER, q.long - 2.6) };
                if i == 0 && e == 0 {
                    m.lift(a + 0.1, pass + 0.03, z - if f > 0 { SLAB } else { 0.0 }, rise, false, f == 0);
                } else {
                    let sid = m.space("washroom", a, pass, b, body - v[THICK], h, 0.0, false);
                    way(m, gal, sid, (a + b) / 2.0, pass, 1.0);
                    doors.push(door((a + b) / 2.0, 1.0, 2.15));
                    if m.lod == 0 {
                        let mut r = Room::new([a, pass, b, body - v[THICK]], z, h, [false; 4], vec![(false, pass, (a + b) / 2.0, 1.0)], look);
                        furnish(m, "bathroom", &mut r, rng);
                    }
                }
            }
            // The rooms.
            for (k, c) in list.iter().enumerate() {
                let mid = (c.x0 + c.x1) / 2.0;
                let l = c.x1 - c.x0;
                let edge = if c.open { body + out } else { body + out - thick };
                let gal = hall_at(mid);
                let id = if c.upper {
                    halls.iter().find(|x| Some(x.0) == c.room).map(|x| x.1).unwrap_or(0)
                } else {
                    let (load, light, tall) = match c.room {
                        Some(r) => (b.rooms[r].load, b.rooms[r].light, b.rooms[r].tall > 1 && floors > 1),
                        None => (18.58, c.name != "store", false),
                    };
                    let id = m.space(&c.name, c.x0, pass, c.x1, edge, if tall { h + rise } else { h }, load, light && !c.open);
                    if tall {
                        if let Some(r) = c.room {
                            halls.push((r, id));
                        }
                    }
                    id
                };
                if !c.upper {
                    // Large rooms have two ways out.
                    let many = m.spaces[id].load > 0.0 && m.spaces[id].area / m.spaces[id].load > 49.0 || l > 14.0;
                    let w = if l > 7.0 { 1.8 } else { 1.0 };
                    let at = if many { vec![c.x0 + max(1.3, l * 0.16), c.x1 - max(1.3, l * 0.16)] } else { vec![c.x0 + min(l * 0.5, max(1.0, w * 0.5 + 0.5))] };
                    let mut ways = Vec::new();
                    for x in at {
                        way(m, gal, id, x, pass, w);
                        doors.push(if c.open { Open { fill: Fill::Window(2, 1), ..door(x, w, 2.3) } } else { door(x, w, 2.25) });
                        ways.push((x, w));
                    }
                    if m.lod == 0 && !c.open {
                        let hh = m.spaces[id].height;
                        fill(m, &coat, &c.name, [c.x0, pass, c.x1, edge], z, hh, &ways, look, hh > rise + 1.0, rng);
                    }
                } else {
                    // People in the gallery look down into the hall.
                    let k = max(1.0, (l / 3.4).floor()) as usize;
                    for j in 0..k {
                        doors.push(Open { u: c.x0 + l * (j as f64 + 0.5) / k as f64, w: min(2.6, l / k as f64 - 0.5), sill: 1.08, head: h - 0.5, top: if v[ARCH] > 0.3 { Top::Segment } else { Top::Flat }, fill: Fill::Window(2, 1) });
                    }
                }
                if k > 0 || !q.ends[0] {
                    if !(k == 0 && q.held[0]) {
                        m.wall(if k == 0 { Kind::Wall } else { Kind::Partition }, if k == 0 { mat } else { Mat::Partition }, p2(c.x0, pass), p2(c.x0, edge), z, h, 0.18, &[]);
                    }
                }
                // The outside wall and its light.
                let area = m.spaces[id].area;
                if c.open {
                    m.el(Kind::Slab, "terrace");
                    m.cube(Mat::Paving, c.x0, pass + 0.1, z, c.x1, body + out - 0.1, z + 0.03);
                    m.rail(metal, p2(c.x1, body + out - 0.12), p2(c.x0, body + out - 0.12), z, 1.1, 1.2);
                    if m.lod == 0 {
                        for y in [body + out - 1.1] {
                            let s = (l / 2.6) as usize;
                            for j in 0..s {
                                let x = c.x0 + l * (j as f64 + 0.5) / s as f64;
                                m.shrub([x - 0.9, y, x + 0.9, y + 0.7], z, rng.range(0.6, 1.0), 0.5, None, rng);
                            }
                        }
                        m.sofa(mid - 1.1, pass + 1.8, z, 2.2);
                    }
                    continue;
                }
                let (mut opens, mut glass) = glaze(l - 0.5, rise, share, v[PANE], v[ARCH], f == 0);
                for o in opens.iter_mut() {
                    o.u += 0.25;
                }
                let needs = m.spaces[id].habitable;
                let done = m.spaces[id].glazing + glass;
                let will = c.upper || (m.spaces[id].height > rise + 1.0);
                // Halls get their light above; other rooms must have it here.
                if needs && done < area * 0.085 && !(will && !c.upper) {
                    // The law wants light; the low wall gives it above reach.
                    let more = area * 0.092 - m.spaces[id].glazing;
                    let w = l - 0.7;
                    let hh = limit(more / w, 0.35, rise * 0.62);
                    let head = h - 0.22;
                    let k = max(1.0, (w / 3.0 + 0.5).floor());
                    opens.clear();
                    for j in 0..k as usize {
                        opens.push(Open { u: 0.35 + (j as f64 + 0.5) * w / k, w: w / k - 0.1, sill: head - hh, head, top: Top::Flat, fill: Fill::Window(1, 1) });
                    }
                    glass = (w - 0.1 * k) * hh;
                    fixed += 1;
                }
                if needs {
                    lit += 1;
                }
                m.spaces[id].glazing += glass;
                if f == 0 {
                    open_low += glass;
                    wall_low += l * rise;
                } else {
                    open_high += glass;
                    wall_high += l * rise;
                }
                let y = body + out - thick / 2.0;
                m.wall(Kind::Wall, mat, p2(c.x1, y), p2(c.x0, y), z - if f > 0 && out == 0.0 { SLAB } else { 0.0 }, rise, thick, &opens);
            }
            if !q.held[1] && !q.ends[1] {
                m.wall(Kind::Wall, mat, p2(q.long - 0.09, pass), p2(q.long - 0.09, body), z, h, 0.18, &[]);
            }
            // The ends of a floor that reaches out.
            if out > 0.0 {
                for x in [ra, rb] {
                    m.wall(Kind::Wall, mat, p2(x, body - 0.1), p2(x, body + out), z, rise, 0.24, &[]);
                }
            }
            // The wall between gallery and rooms, in stretches beside the gate.
            for (a, e) in spans.iter() {
                let here: Vec<Open> = doors.iter().filter(|d| d.u > *a && d.u < *e).map(|d| Open { u: d.u - a, ..*d }).collect();
                m.wall(Kind::Partition, Mat::Partition, p2(*a, pass), p2(*e, pass), z, h, 0.16, &here);
            }
            // Towards the court: glass, or an arcade of it.
            let a = if g.wings.len() > 1 && i == 0 || q.front { body } else { 0.0 };
            let (ca, cb) = match (i, g.wings.len()) {
                (0, 1) => (0.0, q.long),
                (0, 2) => (a, q.long),
                _ if i == 0 || q.front => (a, q.long - a),
                _ => (0.0, q.long),
            };
            let t = if f == 0 { min(v[THICK], 0.8) } else { 0.3 };
            let stretch: Vec<(f64, f64)> = match g.gate {
                Some((x, y)) if q.front && f == 0 => vec![(ca, x), (y, cb)],
                _ => vec![(ca, cb)],
            };
            for (a, e) in stretch {
                let (mut opens, glass) = glaze(e - a, rise, max(v[GLASS_COURT], 0.12), min(v[PANE], 4.2), v[ARCH], false);
                open_court += glass;
                wall_court += (e - a) * rise;
                // A door to the court from every wing.
                if f == 0 && !opens.is_empty() {
                    let k = opens.len() / 2;
                    let w = min(opens[k].w, 1.9);
                    opens[k] = Open { w: max(w, 1.0), sill: 0.0, head: 2.4, top: Top::Flat, fill: Fill::Window(2, 1), ..opens[k] };
                    let x = a + opens[k].u;
                    way(m, hall_at(x), OUTSIDE, x, 0.0, max(w, 1.0));
                }
                m.wall(Kind::Wall, if f == 0 { low } else { high }, p2(a, t / 2.0), p2(e, t / 2.0), z - if f > 0 { SLAB } else { 0.0 }, rise, t, &opens);
            }
            // The free ends of galleries.
            for e in 0..2 {
                if !q.held[e] {
                    let x = if e == 0 { 0.15 } else { q.long - 0.15 };
                    let o = [Open { u: pass / 2.0, w: min(pass - 0.7, 1.6), sill: 0.5, head: h - 0.6, top: Top::Flat, fill: Fill::Window(1, 1) }];
                    let (p, r) = if e == 0 { (p2(x, pass), p2(x, 0.0)) } else { (p2(x, 0.0), p2(x, pass)) };
                    m.wall(Kind::Wall, mat, p, r, z - if f > 0 { SLAB } else { 0.0 }, rise, 0.3, &o);
                }
            }
            // The gate passage.
            if let Some((x, y)) = g.gate {
                if q.front && f == 0 {
                    let head = min(rise - 0.75, 4.2);
                    let arch = if v[ARCH] > 0.6 { Top::Pointed } else if v[ARCH] > 0.18 { Top::Segment } else { Top::Flat };
                    let o = [Open { u: (y - x) / 2.0, w: 4.0, sill: 0.0, head, top: arch, fill: Fill::Void }];
                    m.wall(Kind::Wall, low, p2(y, body - v[THICK] / 2.0), p2(x, body - v[THICK] / 2.0), z, rise, v[THICK], &o);
                    m.wall(Kind::Wall, low, p2(x, 0.3), p2(y, 0.3), z, rise, 0.6, &o);
                    for (k, e) in [x, y].iter().enumerate() {
                        let car = cells[0][i].iter().any(|c| c.name.contains("garage") && size_of(if k == 0 { c.x1 - x } else { c.x0 - y }) < 0.1);
                        let mut o = vec![Open { fill: Fill::Window(2, 1), ..door(pass / 2.0, 1.4, 2.4) }];
                        if car {
                            o.push(Open { fill: Fill::Void, ..door(pass + deep * 0.45, 3.0, 2.5) });
                        }
                        m.wall(Kind::Wall, low, p2(*e, 0.0), p2(*e, body), z, h, 0.3, &o);
                        way(m, mine[k], OUTSIDE, *e, pass / 2.0, 1.4);
                    }
                    m.el(Kind::Road, "gate passage");
                    m.cube(Mat::Paving, x, 0.0, z, y, body, z + 0.02);
                    // The gate itself, drawn up under the arch.
                    m.el(Kind::Ornament, "raised gate");
                    for j in 0..9 {
                        let u = lerp(x + 0.55, y - 0.55, j as f64 / 8.0);
                        m.cube(metal, u - 0.04, body - v[THICK] - 0.2, z + head - 0.6, u + 0.04, body - v[THICK] - 0.1, z + h);
                    }
                    gates.push(mine[0]);
                }
            }
            // The sloped foot of the walls.
            if f == 0 && v[BATTER] > 0.1 {
                m.el(Kind::Wall, "sloped foot");
                let list = match g.gate {
                    Some((x, y)) if q.front => vec![(ra, x - 0.4), (y + 0.4, rb)],
                    _ => vec![(ra, rb)],
                };
                for (a, e) in list {
                    let (k, t) = (v[BATTER], zg + 1.1 + v[BATTER]);
                    m.hexa(low, [p3(a, body - 0.1, -0.6), p3(e, body - 0.1, -0.6), p3(e, body + k, -0.6), p3(a, body + k, -0.6), p3(a, body - 0.1, t), p3(e, body - 0.1, t), p3(e, body + 0.03, t), p3(a, body + 0.03, t)]);
                }
            }
            paths.push(mine);
        }
        // Galleries meet at the corners.
        m.place(0.0, 0.0, 0.0, 0.0);
        let side = p2(g.w / 2.0 - body + pass / 2.0, g.h / 2.0 - body);
        let n = g.wings.len();
        if n > 1 {
            m.link(paths[0][0], paths[1][0], -side.x, side.y, wide);
        }
        if n > 2 {
            m.link(paths[0][0], paths[2][0], side.x, side.y, wide);
        }
        if n > 3 {
            let k = paths[3].len() - 1;
            m.link(paths[3][0], paths[2][0], side.x, -side.y, wide);
            m.link(paths[3][k], paths[1][0], -side.x, -side.y, wide);
        }
    }
    top = max(top, crown(m, &g, &b, &cells, top_z, zg, over, flat, towers, rng));
    grounds(m, &g, &b, zg, wet, rng);
    m.place(0.0, 0.0, 0.0, 0.0);

    // What the building became, measured on the building.
    let near = |id: usize, v: f64| book::show(id, v, v);
    let mut got: Vec<(usize, f64)> = vec![(CLOSED, g.wings.len() as f64 / 4.0), (THICK, v[THICK]), (STOREY, rise), (FLOORS, floors as f64), (PASSAGE, wide), (RAISED, zg)];
    if wall_low > 0.0 {
        got.push((GLASS_LOW, open_low / wall_low));
    }
    if wall_high > 0.0 {
        got.push((GLASS_HIGH, open_high / wall_high));
    }
    if wall_court > 0.0 {
        got.push((GLASS_COURT, open_court / wall_court));
    }
    for (id, x) in got {
        for d in b.verdicts.iter_mut() {
            if d.rule == WISHES[id].0 && d.kind != "law" {
                d.built = near(id, x);
            }
        }
    }
    if fixed > 0 {
        b.verdicts.push(Verdict {
            rule: "Daylight".to_string(), kind: "law", sides: vec![("Building code".to_string(), "8% of the floor".to_string(), "rooms where people live need glass (IRC R303.1)".to_string())],
            result: format!("{} of {} rooms had too little, and got a band of glass above reach", fixed, lit), built: String::new(),
        });
    }
    if v[WAYS] < 2.0 && !gates.is_empty() {
        b.verdicts.push(Verdict {
            rule: "Ways in".to_string(), kind: "law", sides: vec![("Building code".to_string(), "two ways out".to_string(), "every storey needs two stairs that lead outside (IBC table 1006.3.3)".to_string())],
            result: "One gate leads in; the stair towers have doors that only open outwards".to_string(), built: String::new(),
        });
    }
    m.fact("Merged from", b.title.clone());
    let mut n = [0; 5];
    for d in b.verdicts.iter() {
        for (i, k) in ["agree", "add", "move", "meet", "law"].iter().enumerate() {
            if d.kind == *k || (*k == "agree" && d.kind == "one room") {
                n[i] += 1;
            }
        }
    }
    m.fact("Rules merged", format!("{} agree, {} added, {} moved elsewhere, {} met in between, {} set by the code", n[0], n[1], n[2], n[3], n[4]));
    m.merged = b.verdicts;
    top
}

impl Model {
    fn look(&mut self, g: &Shape, wet: f64, top: f64) {
        let e = wet * 0.6 + 3.0;
        self.focus = Some([-g.w / 2.0 - e, -g.h / 2.0 - e, 0.0, g.w / 2.0 + e, g.h / 2.0 + e, top]);
    }
}

/// Roofs, parapets, gardens and the towers above them.
fn crown(m: &mut Model, g: &Shape, b: &Merged, cells: &[Vec<Vec<Cell>>], z: f64, zg: f64, over: f64, flat: bool, towers: usize, rng: &mut Rng) -> f64 {
    let v = &b.value;
    let [low, high, cover, trim] = b.mats;
    let metal = if b.fresh > 0.4 { Mat::DarkMetal } else { Mat::Bronze };
    let body = g.deep + g.pass;
    let last = g.floors - 1;
    m.storey = last as i32;
    let mut top = z;
    for (i, q) in g.wings.iter().enumerate() {
        m.place(0.0, 0.0, 0.0, 0.0);
        m.seat(q.at.x, q.at.y, 0.0, q.quarter);
        let (ra, rb) = (if q.ends[0] { TOWER } else { 0.0 }, q.long - if q.ends[1] { TOWER } else { 0.0 });
        let open: Vec<[f64; 4]> = cells[last][i].iter().filter(|c| c.open).map(|c| [c.x0, g.pass + 0.1, c.x1, body + over]).collect();
        if flat {
            m.el(Kind::Roof, "flat roof");
            let mut holes = open.clone();
            let run = ((crate::rules::risers(v[STOREY], 0.178).0 + 1) / 2 - 1) as f64 * 0.28;
            for e in 0..2 {
                if q.ends[e] && v[ROOFLIFE] > 0.25 {
                    let x = if e == 0 { 0.12 } else { q.long - 2.52 };
                    holes.push([x, g.pass + 1.24, x + 2.4, g.pass + 2.36 + run]);
                }
            }
            deck(m, Mat::Concrete, [0.0, 0.0, q.long, body], z - 0.32, z - 0.02, &holes);
            deck(m, Mat::Paving, [0.0, 0.0, q.long, body], z - 0.02, z, &holes);
            if over > 0.0 {
                deck(m, Mat::Concrete, [ra, body, rb, body + over + 0.25], z - 0.32, z, &open);
            }
            // The roof edge: solid and gap by the merged share.
            let mut edges = vec![(p2(rb, body + over), p2(ra, body + over), true)];
            let (ca, cb) = if q.quarter % 2 == 0 && g.wings.len() > 1 { (body, if g.wings.len() == 2 { q.long } else { q.long - body }) } else { (0.0, q.long) };
            edges.push((p2(ca, 0.1), p2(cb, 0.1), false));
            for (a, e, outer) in edges {
                let l = along(a, e);
                m.el(Kind::Ornament, if v[CROWN] > 0.2 && outer { "battlement" } else { "parapet" });
                // Not in front of a roof terrace.
                let skip = |u: f64| outer && open.iter().any(|o| { let x = a.x - u; x > o[0] - 0.4 && x < o[2] + 0.4 });
                let n = max(1.0, (l.l / 2.2 + 0.5).floor()) as usize;
                for j in 0..n {
                    let (u0, u1) = (l.l * j as f64 / n as f64, l.l * (j as f64 + 1.0) / n as f64);
                    if skip((u0 + u1) / 2.0) {
                        continue;
                    }
                    m.block(if outer { high } else { trim }, &l, u0, u1, -0.17, 0.17, z, z + 1.07);
                    if v[CROWN] > 0.2 && outer {
                        let w = (u1 - u0) * v[CROWN];
                        m.block(high, &l, (u0 + u1 - w) / 2.0, (u0 + u1 + w) / 2.0, -0.17, 0.17, z + 1.07, z + 1.95);
                    }
                    m.block(metal, &l, u0, u1, -0.2, 0.2, z + 1.07, z + 1.1);
                }
                m.check("guard.height", 1.07, 1.067, false);
            }
            // Gardens on as much of it as was wished for.
            if m.lod == 0 && v[ROOFLIFE] > 0.2 {
                let l = rb - ra;
                let n = max(1.0, (l / 6.0).floor()) as usize;
                for j in 0..n {
                    let (a, e) = (ra + l * j as f64 / n as f64 + 0.7, ra + l * (j as f64 + 1.0) / n as f64 - 0.7);
                    if rng.unit() > v[ROOFLIFE] + 0.15 || open.iter().any(|o| a < o[2] && e > o[0]) {
                        continue;
                    }
                    m.el(Kind::Slab, "roof garden");
                    let (y0, y1) = (g.pass + 0.4, body + over - 2.4);
                    m.cube(metal, a, y0, z, e, y1, z + 0.42);
                    m.cube(Mat::Grass, a + 0.08, y0 + 0.08, z + 0.42, e - 0.08, y1 - 0.08, z + 0.45);
                    m.el(Kind::Tree, "roof planting");
                    for _ in 0..2 {
                        let (x, y) = (rng.range(a + 1.0, e - 1.0), rng.range(y0 + 0.7, y1 - 0.7));
                        m.shrub([x - 0.9, y - 0.5, x + 0.9, y + 0.5], z + 0.45, rng.range(0.5, 1.1), 0.6, None, rng);
                    }
                    if rng.chance(0.3) {
                        m.tree((a + e) / 2.0, (y0 + y1) / 2.0, z + 0.45, rng.range(3.0, 4.2), 0, rng);
                    }
                }
            }
            top = max(top, z + 1.95);
        } else {
            m.el(Kind::Slab, "ceiling slab");
            deck(m, Mat::Concrete, [0.0, 0.0, q.long, body], z - 0.32, z - 0.02, &[]);
            let s = min(v[SLOPE], 1.3);
            let t = if q.quarter % 2 == 0 {
                m.hip(cover, 0.0, 0.0, q.long, body + over, z, s, 0.35)
            } else {
                // Side roofs run into those at the ends.
                m.gable(cover, high, -body * 0.4, 0.0, q.long + body * 0.4, body + over, z, s, 0.35, 0.2)
            };
            top = max(top, t);
        }
    }
    // Towers over the stairs. The first ones belong to the wish for towers,
    // and one more shelters the stair to the roof.
    let mut spots: Vec<(usize, usize)> = Vec::new();
    for (i, q) in g.wings.iter().enumerate() {
        for e in 0..2 {
            if q.ends[e] {
                spots.push((i, e));
            }
        }
    }
    let used = flat && v[ROOFLIFE] > 0.25;
    for (k, (i, e)) in spots.iter().enumerate() {
        let q = g.wings[*i];
        m.place(0.0, 0.0, 0.0, 0.0);
        m.seat(q.at.x, q.at.y, 0.0, q.quarter);
        let up = if k < towers { v[RISE] * [1.0, 0.5, 0.42, 0.68][k % 4] } else if used { 3.0 } else { 0.0 };
        let j = if towers > 0 || v[THICK] > 0.8 { 0.85 } else { 0.0 };
        let (x0, x1) = if *e == 0 { (-j, TOWER) } else { (q.long - TOWER, q.long + j) };
        let (y0, y1) = (g.pass, body + j);
        let t = min(v[THICK], 1.0);
        let c = [p2(x0 + t / 2.0, y0 + 0.02), p2(x1 - 0.1, y0 + 0.02), p2(x1 - 0.1, y1 - t / 2.0), p2(x0 + t / 2.0, y1 - t / 2.0)];
        let c = if *e == 0 { c } else { [p2(x0 + 0.1, y0 + 0.02), p2(x1 - t / 2.0, y0 + 0.02), p2(x1 - t / 2.0, y1 - t / 2.0), p2(x0 + 0.1, y1 - t / 2.0)] };
        // Below the roof only the outer faces are new. Slits follow the stair.
        for f in 0..g.floors {
            m.storey = f as i32;
            let zf = zg + f as f64 * v[STOREY];
            let (a, z0) = if f == 0 { (0.0, zg) } else { (0.32, zf - 0.32) };
            let l = c[2].x - c[3].x;
            let slits: Vec<Open> = [0.3, 0.72].iter().map(|s| Open { u: l * s, w: 0.36, sill: 1.1 + a + s * 1.0, head: 2.6 + a + s * 1.0, top: Top::Flat, fill: Fill::Window(1, 1) }).collect();
            m.wall(Kind::Wall, low, c[2], c[3], z0, v[STOREY], t, &slits);
            // The end face, with a way out at the bottom.
            let (p, r) = if *e == 0 { (c[3], c[0]) } else { (c[1], c[2]) };
            let l = dist2(p, r);
            let at = g.pass + 0.7;
            let u = if *e == 0 { p.y - at } else { at - p.y };
            let o = if f == 0 { vec![Open { u: limit(u, 0.62, l - 0.62), ..door(0.0, 1.05, 2.15) }] } else { vec![Open { u: l * 0.5, w: 0.36, sill: 1.4, head: 2.9, top: Top::Flat, fill: Fill::Window(1, 1) }] };
            m.wall(Kind::Wall, low, p, r, z0, v[STOREY], t, &o);
        }
        m.storey = last as i32;
        if v[BATTER] > 0.1 {
            m.el(Kind::Wall, "sloped foot");
            let (s, h) = (v[BATTER], zg + 1.1 + v[BATTER]);
            m.hexa(low, [p3(x0, y1 - 0.2, -0.6), p3(x1, y1 - 0.2, -0.6), p3(x1, y1 + s, -0.6), p3(x0, y1 + s, -0.6), p3(x0, y1 - 0.2, h), p3(x1, y1 - 0.2, h), p3(x1, y1 + 0.03, h), p3(x0, y1 + 0.03, h)]);
        }
        if up < 0.5 {
            continue;
        }
        // The shaft above the roofs, and the room at its top: as much glass as
        // the upper storeys have.
        let glassy = v[GLASS_HIGH] > 0.4;
        let room = if k < towers { min(3.4, up * 0.45) } else { 0.0 };
        let zt = z + up;
        for f in 0..4 {
            let (p, r) = (c[f], c[(f + 1) % 4]);
            let l = dist2(p, r);
            let mut o = Vec::new();
            if used && f == 0 {
                let x = if *e == 0 { 0.82 } else { q.long - 1.82 };
                o.push(door(limit(x - p.x, 0.7, l - 0.7), 1.05, 2.15));
            }
            if up > 5.0 {
                o.push(Open { u: l * 0.5, w: 0.36, sill: 2.6, head: 4.1, top: Top::Flat, fill: Fill::Window(1, 1) });
            }
            m.wall(Kind::Wall, low, p, r, z - 0.32, up - room + 0.32, if f == 1 && *e == 0 || f == 3 && *e == 1 || f == 0 { 0.3 } else { t }, &o);
        }
        let (a0, a1, b0, b1) = (x0, x1, y0, y1);
        if room > 0.0 {
            let zr = zt - room;
            m.el(Kind::Slab, "tower floor");
            m.cube(Mat::Concrete, a0, b0, zr - 0.25, a1, b1, zr);
            let w = if glassy { 0.55 } else { 0.0 };
            let f = [p2(a0 - w, b0 - w), p2(a1 + w, b0 - w), p2(a1 + w, b1 + w), p2(a0 - w, b1 + w)];
            if w > 0.0 {
                m.cube(metal, a0 - w, b0 - w, zr - 0.12, a1 + w, b1 + w, zr + 0.02);
            }
            for s in 0..4 {
                let l = dist2(f[s], f[(s + 1) % 4]);
                let (o, _) = glaze(l, room, if glassy { max(v[GLASS_HIGH], 0.7) } else { 0.2 }, min(v[PANE], 2.6), v[ARCH], false);
                m.wall(Kind::Wall, if glassy { metal } else { low }, f[s], f[(s + 1) % 4], zr, room, 0.22, &o);
            }
            m.el(Kind::Furniture, "lantern light");
            m.cube(Mat::Lamp, (a0 + a1) / 2.0 - 0.6, (b0 + b1) / 2.0 - 0.6, zt - 0.5, (a0 + a1) / 2.0 + 0.6, (b0 + b1) / 2.0 + 0.6, zt - 0.4);
        }
        let w = if room > 0.0 && glassy { 0.75 } else { 0.2 };
        if k < towers && v[TIP] > 0.4 {
            // A pyramid of the merged slope, with a thin edge.
            m.el(Kind::Roof, "tower roof");
            m.cube(metal, a0 - w, b0 - w, zt, a1 + w, b1 + w, zt + 0.12);
            let h = v[TIP] * (a1 - a0 + 2.0 * w) / 2.0;
            let p = p3((a0 + a1) / 2.0, (b0 + b1) / 2.0, zt + 0.12 + h);
            let r = 0.14;
            let f = [p3(a0 - w, b0 - w, zt + 0.12), p3(a1 + w, b0 - w, zt + 0.12), p3(a1 + w, b1 + w, zt + 0.12), p3(a0 - w, b1 + w, zt + 0.12)];
            // The ridge keeps the slopes equal on a plan that is not square.
            let e = max(0.0, (b1 - b0 - (a1 - a0)) / 2.0);
            let (s, n) = (p3(p.x, p.y - e, p.z), p3(p.x, p.y + e, p.z));
            m.tri(cover, f[0], f[1], s);
            m.tri(cover, f[2], f[3], n);
            m.quad(cover, f[1], f[2], n, s);
            m.quad(cover, f[3], f[0], s, n);
            m.bar(metal, p3(s.x, s.y - 0.2, s.z), p3(n.x, n.y + 0.2, n.z), 0.16, 0.16);
            m.bar(metal, n, add(n, p3(0.0, 0.0, 2.2)), r, r);
            top = max(top, p.z + 2.2);
        } else {
            m.el(Kind::Roof, "tower top");
            m.cube(metal, a0 - w, b0 - w, zt, a1 + w, b1 + w, zt + 0.25);
            top = max(top, zt + 0.25);
        }
    }
    top
}

/// Water, bridges, the court and trees.
fn grounds(m: &mut Model, g: &Shape, b: &Merged, zg: f64, wet: f64, rng: &mut Rng) {
    let v = &b.value;
    let trim = b.mats[3];
    let metal = if b.fresh > 0.4 { Mat::DarkMetal } else { Mat::Bronze };
    let body = g.deep + g.pass;
    m.place(0.0, 0.0, 0.0, 0.0);
    m.storey = 0;
    let (hw, hh) = (g.w / 2.0, g.h / 2.0);
    let ring = g.wings.len() == 4 && wet > 1.0;
    let mut away = 2.0;
    if ring {
        // All around: it defends, and it mirrors.
        away = wet + 1.2;
        m.el(Kind::Terrain, "water");
        let o = 0.9;
        for r in [[-hw - wet, -hh - wet, hw + wet, -hh + o], [-hw - wet, hh - o, hw + wet, hh + wet], [-hw - wet, -hh + o, -hw + o, hh - o], [hw - o, -hh + o, hw + wet, hh - o]] {
            m.cube(Mat::Water, r[0], r[1], -0.4, r[2], r[3], 0.04);
        }
        m.el(Kind::Slab, "water edge");
        let e = [p2(-hw - wet, -hh - wet), p2(hw + wet, -hh - wet), p2(hw + wet, hh + wet), p2(-hw - wet, hh + wet)];
        for i in 0..4 {
            let l = along(e[i], e[(i + 1) % 4]);
            m.block(trim, &l, -0.4, l.l + 0.4, -0.4, 0.4, -0.3, 0.16);
        }
    } else if wet > 1.0 {
        m.el(Kind::Terrain, "pool");
        let y = -hh + if g.wings.len() > 2 { 5.0 } else { -4.0 - wet };
        let l = min(hw * 0.8, 9.0);
        m.cube(trim, -l - 0.5, y - 0.5, -0.4, l + 0.5, y + wet + 0.5, 0.05);
        m.cube(Mat::Water, -l, y, -0.3, l, y + wet, 0.07);
    }
    // The way in, no steeper than 1 to 12. It is the bridge as well.
    let run = max(away + 0.6, zg / 0.083 + 0.2);
    let road = |m: &mut Model, x: f64, y: f64, w: f64, l: f64, turn: f64, main: bool| {
        m.place(x, y, 0.0, turn);
        m.el(Kind::Bridge, if ring { "bridge" } else { "ramp" });
        let n = if main { l } else { min(l, away + 0.6) };
        let z1 = if main { 0.05 } else { zg };
        m.hexa(Mat::Concrete, [p3(-w / 2.0, -n, z1 - 0.3), p3(w / 2.0, -n, z1 - 0.3), p3(w / 2.0, 0.3, zg - 0.4), p3(-w / 2.0, 0.3, zg - 0.4), p3(-w / 2.0, -n, z1), p3(w / 2.0, -n, z1), p3(w / 2.0, 0.3, zg), p3(-w / 2.0, 0.3, zg)]);
        for s in [-1.0, 1.0] {
            let x = s * (w / 2.0 - 0.06);
            m.el(Kind::Railing, "guard");
            m.bar(metal, p3(x, -n, z1 + 1.07), p3(x, 0.0, zg + 1.07), 0.06, 0.06);
            let k = (n / 1.2) as usize + 1;
            for i in 0..k + 1 {
                let t = i as f64 / k as f64;
                let z = lerp(z1, zg, t);
                m.bar(metal, p3(x, -n * (1.0 - t), z), p3(x, -n * (1.0 - t), z + 1.07), 0.03, 0.03);
            }
        }
        if main && zg > 0.02 {
            m.check("ramp.slope", (zg - 0.05) / n, 0.08334, true);
            m.check("ramp.rise", zg, 0.76, true);
        } else if zg > 0.25 {
            // Steps down on the far side.
            let k = ceil(zg / 0.17) as usize;
            m.el(Kind::Stair, "steps");
            for i in 0..k {
                m.cube(Mat::Concrete, -w / 2.0, -n - (i as f64 + 1.0) * 0.3, -0.3, w / 2.0, -n - i as f64 * 0.3, zg - (i as f64 + 1.0) * zg / k as f64);
            }
        }
    };
    let j = if v[TOWERS] > 0.5 || v[THICK] > 0.8 { 0.85 } else { 0.0 };
    if g.wings.len() == 4 {
        road(m, 0.0, -hh, 4.2, run, 0.0, true);
    }
    // From every stair straight out.
    let u = g.pass + 0.7;
    for q in g.wings.iter() {
        for e in 0..2 {
            if q.ends[e] {
                m.place(0.0, 0.0, 0.0, 0.0);
                m.seat(q.at.x, q.at.y, 0.0, q.quarter);
                let p = m.world(p2(if e == 0 { -j } else { q.long + j }, u));
                m.place(0.0, 0.0, 0.0, 0.0);
                let turn = q.quarter as f64 * PI / 2.0 + if e == 0 { -PI / 2.0 } else { PI / 2.0 };
                road(m, p.x, p.y, 1.4, away, turn, false);
            }
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    // The court.
    if g.wings.len() > 1 {
        let c = [-hw + body, if g.wings.len() == 4 { -hh + body } else { -hh }, if g.wings.len() > 2 { hw - body } else { hw }, hh - body];
        m.el(Kind::Slab, "court");
        m.cube(Mat::Paving, c[0], c[1], -0.5, c[2], c[3], zg - 0.01);
        let (cx, cy) = ((c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0);
        let (a, d) = ((c[2] - c[0]) * 0.27, (c[3] - c[1]) * 0.27);
        if !(wet > 1.0 && !ring) {
            m.el(Kind::Terrain, "lawn");
            m.cube(trim, cx - a - 0.25, cy - d - 0.25, zg - 0.1, cx + a + 0.25, cy + d + 0.25, zg + 0.38);
            m.cube(Mat::Grass, cx - a, cy - d, zg, cx + a, cy + d, zg + 0.4);
            m.tree(cx + a * 0.3, cy, zg + 0.4, limit((c[2] - c[0]) * 0.55, 5.0, 11.0), 0, rng);
            if m.lod == 0 {
                m.el(Kind::Tree, "court planting");
                for i in 0..4 {
                    let x = cx + a * (i as f64 / 1.5 - 1.0) * 0.8;
                    m.shrub([x - 0.8, cy - d + 0.2, x + 0.8, cy - d + 1.1], zg + 0.4, rng.range(0.4, 0.9), 0.5, None, rng);
                }
            }
        }
        if m.lod == 0 {
            for (x, y) in [(c[0] + 1.4, c[1] + 1.4), (c[2] - 1.4, c[1] + 1.4), (c[2] - 1.4, c[3] - 1.4), (c[0] + 1.4, c[3] - 1.4)] {
                m.el(Kind::Ornament, "court light");
                m.cube(metal, x - 0.1, y - 0.1, zg, x + 0.1, y + 0.1, zg + 0.9);
                m.cube(Mat::Lamp, x - 0.08, y - 0.08, zg + 0.72, x + 0.08, y + 0.08, zg + 0.86);
            }
        }
    }
    // The road, and trees where they do not hide the front.
    m.el(Kind::Road, "drive");
    let far = -hh - run;
    m.cube(Mat::Paving, -2.1, far - 34.0, -0.5, 2.1, far, 0.03);
    for i in 0..22 {
        let a = lerp(-0.18, 1.18, i as f64 / 21.0) * PI;
        let r = rng.range(1.0, 1.28);
        let (x, y) = ((hw + away + 12.0) * r * cos(a), (hh + away + 11.0) * r * sin(a));
        m.tree(x, y, 0.0, rng.range(8.0, 15.0), [0, 0, 1][rng.below(3)], rng);
    }
    if m.lod == 0 {
        for i in 0..4 {
            for s in [-1.0, 1.0] {
                let y = far - 3.0 - i as f64 * 7.0;
                m.tree(s * 5.4, y, 0.0, 6.5, 1, rng);
            }
        }
    }
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}
