//! Puts anything that the engine can build into one scene. Every part is a
//! full request of its own, built by itself, cut to its lot and set down on a
//! street. A recipe names the parts; without one the seed writes the recipe.
//!
//! `estate*2,tower-twist:5,house/thatch+chalk` means two estates, a twisting
//! tower with seed 5, and a house with two moves fixed.

use crate::catalogue;
use crate::city;
use crate::math::*;
use crate::model::*;
use crate::site;

pub struct Part {
    pub model: Model,
    pub lot: [f64; 4],
}

const STREET: f64 = 3.6;
const WALK: f64 = 6.4;
const GAP: f64 = 3.2;

/// What a seed may put on a lot, and how often.
const MIX: &[(&str, usize)] = &[("estate", 4), ("luxury", 4), ("house", 7), ("farmhouse", 2), ("student-house", 1), ("apartments", 2), ("office", 1), ("hotel", 1), ("school", 1),
    ("tower", 2), ("tower-twist", 2), ("tower-organic", 2), ("tower-joined", 2), ("tower-round", 1), ("tower-taper", 1), ("arcology", 1), ("landmark", 3), ("temple-ionic", 1), ("pavilion", 1)];

/// The requests of a recipe, one for each lot.
pub fn read(text: &str, seed: u64, fits: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in text.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let mut it = item.splitn(2, '/');
        let head = it.next().unwrap_or("");
        let moves = it.next().unwrap_or("").replace("+", ",");
        let mut it = head.splitn(2, '*');
        let first = it.next().unwrap_or("");
        let count = it.next().unwrap_or("1").parse::<usize>().unwrap_or(1).min(40);
        let mut it = first.splitn(2, ':');
        let kind = it.next().unwrap_or("");
        let own = it.next().unwrap_or("").parse::<u64>().unwrap_or(0);
        for i in 0..count {
            if fits(kind) && out.len() < 60 {
                let n = if own > 0 { own + i as u64 } else { seed * 101 + out.len() as u64 * 7 + 1 };
                out.push(format!("kind={};seed={};moves={}", kind, n, moves));
            }
        }
    }
    out
}

/// Whole settlements bring streets of their own, and nothing in space has a lot.
fn fits(kind: &str) -> bool {
    match catalogue::entry(kind) {
        Some(e) => e.group != "Settlements" && e.group != "Space" && e.group != "Interiors" && e.group != "Composed" && e.group != "Boats" && e.group != "Making",
        None => false,
    }
}

/// Keeps the part of a triangle that lies on the lot.
fn clip(t: &[V3], lot: &[f64; 4]) -> Vec<V3> {
    let mut now: Vec<V3> = t.to_vec();
    for side in 0..4 {
        let depth = |p: &V3| match side {
            0 => p.x - lot[0],
            1 => p.y - lot[1],
            2 => lot[2] - p.x,
            _ => lot[3] - p.y,
        };
        let mut next = Vec::new();
        for i in 0..now.len() {
            let (a, b) = (now[i], now[(i + 1) % now.len()]);
            let (u, v) = (depth(&a), depth(&b));
            if u >= 0.0 {
                next.push(a);
            }
            if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) {
                next.push(add(a, mul(sub(b, a), u / (u - v))));
            }
        }
        now = next;
        if now.len() < 3 {
            return Vec::new();
        }
    }
    now
}

/// Sets a part down. `turn` is -1 for a lot that faces the other way.
pub fn set(m: &mut Model, p: &Part, to: V3, turn: f64) {
    let mid = p2((p.lot[0] + p.lot[2]) / 2.0, (p.lot[1] + p.lot[3]) / 2.0);
    let wide = [p.lot[0] - 0.8, p.lot[1] - 0.8, p.lot[2] + 0.8, p.lot[3] + 0.8];
    for e in p.model.elems.iter() {
        let flat = e.kind == Kind::Terrain || e.kind == Kind::Road;
        if !flat {
            // What stands beyond the lot is somebody else's.
            let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
            for r in e.ranges.iter() {
                let pos = &p.model.bufs[r.mat].pos;
                let mut v = r.start;
                while v < r.start + r.count {
                    x += pos[v * 3] as f64;
                    y += pos[v * 3 + 1] as f64;
                    n += 1.0;
                    v += 3;
                }
            }
            let (x, y) = (x / max(n, 1.0), y / max(n, 1.0));
            if x < wide[0] || x > wide[2] || y < wide[1] || y > wide[3] {
                continue;
            }
        }
        m.el(e.kind, &e.name);
        for r in e.ranges.iter() {
            let from = &p.model.bufs[r.mat];
            let mut v = r.start;
            while v < r.start + r.count {
                let q = |i: usize| p3(from.pos[(v + i) * 3] as f64, from.pos[(v + i) * 3 + 1] as f64, from.pos[(v + i) * 3 + 2] as f64);
                let t = [q(0), q(1), q(2)];
                let whole = !flat || t.iter().all(|p_| p_.x >= p.lot[0] && p_.x <= p.lot[2] && p_.y >= p.lot[1] && p_.y <= p.lot[3]);
                let shape = if whole { t.to_vec() } else { clip(&t, &p.lot) };
                for i in 2..shape.len() {
                    for (k, c) in [(0, shape[0]), (i - 1, shape[i - 1]), (i, shape[i])] {
                        let b = &mut m.bufs[r.mat];
                        b.pos.push((to.x + turn * (c.x - mid.x)) as f32);
                        b.pos.push((to.y + turn * (c.y - mid.y)) as f32);
                        b.pos.push((to.z + c.z) as f32);
                        let n = (v + if whole { k } else { 0 }) * 4;
                        b.nrm.push((from.nrm[n] as f64 * turn) as i8);
                        b.nrm.push((from.nrm[n + 1] as f64 * turn) as i8);
                        b.nrm.push(from.nrm[n + 2]);
                        b.nrm.push(from.nrm[n + 3]);
                    }
                }
                v += 3;
            }
        }
    }
    m.close();
    for c in p.model.checks.iter() {
        let mut at = m.checks.len();
        for i in 0..m.checks.len() {
            if m.checks[i].rule == c.rule {
                at = i;
            }
        }
        if at == m.checks.len() {
            m.checks.push(Check { rule: c.rule, tested: c.tested, failed: c.failed, worst: c.worst });
        } else {
            let low = crate::rules::rule(c.rule).low;
            let k = &mut m.checks[at];
            k.tested += c.tested;
            k.failed += c.failed;
            k.worst = if low { max(k.worst, c.worst) } else { min(k.worst, c.worst) };
        }
    }
}

fn lawn(m: &mut Model, r: [f64; 4], rng: &mut Rng) {
    if r[2] - r[0] < 0.05 || r[3] - r[1] < 0.05 {
        return;
    }
    m.el(Kind::Terrain, "ground");
    m.quad(Mat::Grass, p3(r[0], r[1], -0.02), p3(r[2], r[1], -0.02), p3(r[2], r[3], -0.02), p3(r[0], r[3], -0.02));
    let n = ((r[2] - r[0]) * (r[3] - r[1]) / 190.0) as usize;
    for _ in 0..n.min(26) {
        let (x, y) = (rng.range(r[0], r[2]), rng.range(r[1], r[3]));
        if x - r[0] > 2.6 && r[2] - x > 2.6 && y - r[1] > 2.6 && r[3] - y > 2.6 {
            m.tree(x, y, 0.0, rng.range(6.0, 11.0), if rng.chance(0.25) { 1 } else { 0 }, rng);
        }
    }
}

/// A street along x, with walks, trees, lamps and cars.
fn street(m: &mut Model, x0: f64, x1: f64, y: f64, rng: &mut Rng) {
    m.el(Kind::Road, "street");
    m.cube(Mat::Asphalt, x0, y - STREET, -0.12, x1, y + STREET, 0.0);
    for e in [-1.0, 1.0] {
        let (a, b) = (y + e * STREET, y + e * WALK);
        m.cube(Mat::Paving, x0, min(a, b), -0.12, x1, max(a, b), 0.12);
        m.cube(Mat::Granite, x0, min(a, a + e * 0.18), -0.12, x1, max(a, a + e * 0.18), 0.13);
    }
    let n = ((x1 - x0) / 6.0) as usize;
    for i in 0..n {
        let x = x0 + (i as f64 + 0.5) * 6.0;
        m.quad(Mat::Whitewash, p3(x - 1.2, y - 0.06, 0.006), p3(x + 1.2, y - 0.06, 0.006), p3(x + 1.2, y + 0.06, 0.006), p3(x - 1.2, y + 0.06, 0.006));
    }
    let n = ((x1 - x0) / 11.0) as usize;
    for i in 0..n {
        let x = x0 + (i as f64 + 0.5) * 11.0;
        for e in [-1.0, 1.0] {
            let at = p2(x + e * 1.7, y + e * (STREET + 0.85));
            if (i + if e > 0.0 { 1 } else { 0 }) % 3 == 0 {
                site::lamp(m, at, p2(0.0, -e), 7.4);
            } else {
                m.tree(at.x, at.y, 0.12, rng.range(5.5, 7.5), 0, rng);
            }
        }
        if rng.chance(0.3) {
            let e = if rng.chance(0.5) { 1.0 } else { -1.0 };
            city::traffic(m, p3(x, y - e * 1.75, 0.0), p2(e, 0.0), rng);
        }
    }
}

/// Builds one request from outside, with the land that it needs. Where that is
/// more than `most` to each side, its smallest size is tried.
pub fn part(ask: &str, most: f64) -> Option<Part> {
    for turn in 0..2 {
        let mut spec = catalogue::parse(ask);
        spec.far = true;
        if turn == 1 {
            spec.floors = 1;
            spec.width = 1;
        }
        let model = catalogue::build(&spec)?;
        let lot = match (model.lot, model.focus) {
            (Some(l), _) => l,
            (None, Some(f)) => [f[0] - 7.0, f[1] - 9.0, f[3] + 7.0, f[4] + 7.0],
            _ => {
                // The buildings themselves say how much land they need.
                let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
                for e in model.elems.iter() {
                    if e.kind == Kind::Terrain || e.kind == Kind::Road || e.kind == Kind::Tree {
                        continue;
                    }
                    for r in e.ranges.iter() {
                        for v in r.start..r.start + r.count {
                            let (x, y) = (model.bufs[r.mat].pos[v * 3] as f64, model.bufs[r.mat].pos[v * 3 + 1] as f64);
                            b = [min(b[0], x), min(b[1], y), max(b[2], x), max(b[3], y)];
                        }
                    }
                }
                [b[0] - 6.0, b[1] - 8.0, b[2] + 6.0, b[3] + 6.0]
            }
        };
        let (w, d) = (lot[2] - lot[0], lot[3] - lot[1]);
        if w <= 0.0 || d <= 0.0 {
            return None;
        }
        if max(w, d) <= 2.0 * most && (model.triangles() < 700_000 || most > 1.0e5) || turn == 1 {
            return if max(w, d) < 600.0 || most > 1.0e5 { Some(Part { model, lot }) } else { None };
        }
    }
    None
}

pub fn build(m: &mut Model, recipe: &str, lots: usize, seed: u64, rng: &mut Rng) -> f64 {
    let mut text = recipe.to_string();
    if read(&text, seed, &fits).is_empty() {
        let mut sum = 0;
        for x in MIX.iter() {
            sum += x.1;
        }
        text = String::new();
        let mut giant = 0;
        for i in 0..lots {
            let mut k = rng.below(sum);
            let mut pick = "house";
            for x in MIX.iter() {
                if k < x.1 {
                    pick = x.0;
                    break;
                }
                k -= x.1;
            }
            // One giant to a quarter.
            if pick == "arcology" {
                giant += 1;
                if giant > 1 {
                    pick = "house";
                }
            }
            if i > 0 {
                text.push(',');
            }
            text.push_str(pick);
        }
    }
    let mut parts: Vec<Part> = Vec::new();
    for ask in read(&text, seed, &fits).iter() {
        if let Some(p) = part(ask, 1.0e6) {
            parts.push(p);
        }
    }
    // Rows of about equal length, each along one side of a street.
    let mut area = 0.0;
    for p in parts.iter() {
        area += (p.lot[2] - p.lot[0] + GAP) * (p.lot[3] - p.lot[1] + 8.0);
    }
    let mut goal = root(area * 1.45);
    for p in parts.iter() {
        goal = max(goal, p.lot[2] - p.lot[0]);
    }
    let mut rows: Vec<(Vec<usize>, f64, f64)> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        let (w, d) = (p.lot[2] - p.lot[0], p.lot[3] - p.lot[1]);
        let mut new = true;
        // The first row with room for it keeps rows full.
        for r in rows.iter_mut() {
            if new && r.1 + GAP + w <= goal * 1.04 {
                r.0.push(i);
                r.1 += GAP + w;
                r.2 = max(r.2, d);
                new = false;
            }
        }
        if new {
            rows.push((vec![i], w, d));
        }
    }
    let mut whole = 0.0;
    for r in rows.iter() {
        whole = max(whole, r.1);
    }
    let half = whole / 2.0 + 4.0;
    // Rows stand back to back between streets: down, street, up, down, ...
    let mut height = 0.0;
    for (i, r) in rows.iter().enumerate() {
        height += r.2 + if i % 2 == 0 { 2.0 * WALK } else { GAP };
    }
    let mut y = -height / 2.0;
    let low = y;
    m.leaves = 420;
    let mut top = 0.0;
    for (i, r) in rows.iter().enumerate() {
        let below = i % 2 == 0;
        // An even row faces the street to its north, and an odd one the same
        // street, to its south.
        let (y0, y1) = (y, y + r.2);
        let mut x = -r.1 / 2.0;
        lawn(m, [-half, y0, x, y1], rng);
        for (k, id) in r.0.iter().enumerate() {
            let p = &parts[*id];
            let (w, d) = (p.lot[2] - p.lot[0], p.lot[3] - p.lot[1]);
            let at = p2(x + w / 2.0, if below { y1 - d / 2.0 } else { y0 + d / 2.0 });
            set(m, p, p3(at.x, at.y, 0.0), if below { -1.0 } else { 1.0 });
            top = max(top, p.model.focus.map_or(10.0, |f| f[5]));
            m.leaves = 420;
            if below {
                lawn(m, [x, y0, x + w, y1 - d], rng);
            } else {
                lawn(m, [x, y0 + d, x + w, y1], rng);
            }
            x += w;
            let end = if k + 1 < r.0.len() { x + GAP } else { half };
            lawn(m, [x, y0, end, y1], rng);
            x += GAP;
        }
        y = y1;
        if below {
            street(m, -half, half, y + WALK, rng);
            y += 2.0 * WALK;
        } else {
            lawn(m, [-half, y, half, y + GAP], rng);
            y += GAP;
        }
    }
    let high = y;
    // The country around, with its woods.
    m.el(Kind::Terrain, "ground");
    let far = max(half, height / 2.0) + 260.0;
    for r in [[-far, -far, far, low], [-far, high, far, far], [-far, low, -half, high], [half, low, far, high]] {
        m.quad(Mat::Grass, p3(r[0], r[1], -0.025), p3(r[2], r[1], -0.025), p3(r[2], r[3], -0.025), p3(r[0], r[3], -0.025));
    }
    m.leaves = 200;
    let mut n = 0;
    for _ in 0..1500 {
        let p = p2(rng.range(-far, far), rng.range(low - 240.0, high + 240.0));
        let clear = max(max(-half - p.x, p.x - half), max(low - p.y, p.y - high));
        if clear > 6.0 && n < 260 && noise(p.x * 0.012, p.y * 0.012, seed) > 0.5 {
            m.tree(p.x, p.y, 0.0, rng.range(6.0, 13.0), if rng.chance(0.3) { 1 } else { 0 }, rng);
            n += 1;
        }
    }
    m.close();
    m.focus = Some([-half, low, 0.0, half, high, top]);
    m.fact("Recipe", text);
    m.fact("Lots", format!("{}", parts.len()));
    m.fact("Land", format!("{} m2", (2.0 * half * (high - low)) as i64));
    m.fact("Level of detail", "Outsides only; open a part by itself for its rooms".to_string());
    top
}
