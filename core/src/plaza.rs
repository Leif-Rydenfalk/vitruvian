//! The open ground of a lot in town. The buildings that stand on it cast a
//! distance field, and one of five patterns grows around them: islands of
//! lawn, water and planting with paths between. No two lots get the same.

use crate::city::Plan;
use crate::math::*;
use crate::model::*;
use crate::site::*;

/// How many vertices each material holds, to know later what was added.
pub fn mark(m: &Model) -> Vec<usize> {
    let mut out = Vec::new();
    for b in m.bufs.iter() {
        out.push(b.pos.len());
    }
    out
}

/// From the real ground back to the straight plan.
fn back(p: &Plan, q: V2) -> V2 {
    let mut u = q;
    for _ in 0..3 {
        let a = p.at(u.x, u.y);
        u = p2(u.x + q.x - a.x, u.y + q.y - a.y);
    }
    u
}

/// Distance on the ground to whatever was built between two marks.
fn clear(m: &Model, from: &Vec<usize>, to: &Vec<usize>, f: &mut Field) {
    for v in f.v.iter_mut() {
        *v = 1.0e6;
    }
    for b in 0..m.bufs.len() {
        if b == Mat::Leaf as usize {
            continue;
        }
        let pos = &m.bufs[b].pos;
        let mut i = from[b];
        while i + 8 < to[b] {
            let at = |k: usize| p3(pos[i + 3 * k] as f64, pos[i + 3 * k + 1] as f64, pos[i + 3 * k + 2] as f64);
            let (a, c, d) = (at(0), at(1), at(2));
            i += 9;
            if min(a.z, min(c.z, d.z)) > 9.0 || max(a.z, max(c.z, d.z)) < 0.6 {
                continue;
            }
            let long = max(len(sub(c, a)), max(len(sub(d, a)), len(sub(d, c))));
            let n = limit(ceil(long / f.step), 1.0, 120.0) as usize;
            for x in 0..n + 1 {
                for y in 0..n + 1 - x {
                    let (s, t) = (x as f64 / n as f64, y as f64 / n as f64);
                    let q = add(a, add(mul(sub(c, a), s), mul(sub(d, a), t)));
                    if q.z > 9.0 {
                        continue;
                    }
                    let (u, w) = ((q.x - f.x) / f.step + 0.5, (q.y - f.y) / f.step + 0.5);
                    if u >= 0.0 && w >= 0.0 && u < f.n as f64 && w < f.m as f64 {
                        let k = w as usize * f.n + u as usize;
                        f.v[k] = 0.0;
                    }
                }
            }
        }
    }
    f.spread();
}

/// Lays out what the buildings leave of a lot.
pub fn lay(m: &mut Model, p: &Plan, r: [f64; 4], from: &Vec<usize>, to: &Vec<usize>, green: f64, rng: &mut Rng) {
    let (mut x0, mut y0, mut x1, mut y1) = (1.0e9, 1.0e9, -1.0e9, -1.0e9);
    for i in 0..9 {
        let t = i as f64 / 8.0;
        for q in [p.at(lerp(r[0], r[2], t), r[1]), p.at(lerp(r[0], r[2], t), r[3]), p.at(r[0], lerp(r[1], r[3], t)), p.at(r[2], lerp(r[1], r[3], t))] {
            x0 = min(x0, q.x);
            y0 = min(y0, q.y);
            x1 = max(x1, q.x);
            y1 = max(y1, q.y);
        }
    }
    // A park that fills a district is seen from afar, so its net is coarser.
    let big = root((x1 - x0) * (y1 - y0)) / 230.0;
    let step = 1.4 * limit(big, 1.0, 3.0);
    let green = green / limit(big, 1.0, 2.1);
    let (n, k) = (((x1 - x0) / step) as usize + 2, ((y1 - y0) / step) as usize + 2);
    let mut near = Field { x: x0, y: y0, step, n, m: k, v: vec![0.0; n * k] };
    clear(m, from, to, &mut near);
    m.place(0.0, 0.0, 0.0, 0.0);

    let seed = rng.next();
    let sort = rng.below(5);
    let (turn, bend, phase) = (rng.range(0.0, PI), rng.range(3.0, 9.0), rng.range(0.0, TAU));
    let spokes = (5 + rng.below(4)) as f64;
    let swirl = rng.range(-0.02, 0.02);
    let pitch = rng.range(11.0, 16.0);
    let mid = p.at((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let dice = |i: f64, j: f64| -> f64 { Rng::new(seed ^ (((i + 5000.0) as u64) * 7919 + ((j + 5000.0) as u64) * 104729)).unit() };
    // The pattern: how deep inside an island a point is, and which island.
    let island = |q: V2, wall: f64| -> (f64, f64) {
        let (dx, dy) = (q.x - mid.x, q.y - mid.y);
        let (u, v) = (dx * cos(turn) + dy * sin(turn), dy * cos(turn) - dx * sin(turn));
        let band = |s: f64, wide: f64, gap: f64| -> (f64, f64) {
            let c = (s / wide).floor();
            let o = s - (c + 0.5) * wide;
            (wide / 2.0 - gap / 2.0 - if o < 0.0 { -o } else { o }, c)
        };
        match sort {
            0 => {
                // Waves that spread from the walls, cut by paths that turn.
                let (a, i) = band(wall + 7.0 * (noise(q.x * 0.035, q.y * 0.035, seed) - 0.5), pitch, 3.6);
                let l = root(dx * dx + dy * dy) + 1.0;
                let w = (angle(dy, dx) + swirl * l) / TAU * spokes + phase;
                let e = w - w.floor() - 0.5;
                let g = (0.5 - if e < 0.0 { -e } else { e }) * TAU * l / spokes - 2.0;
                (min(a, g), dice(i, w.floor()))
            }
            1 => {
                // Long leaves of planting that lean together.
                let s = u + bend * sin(v * 0.07 + phase);
                let (a, i) = band(s, pitch, 3.4);
                let (b, j) = band(v + dice(i, 9.0) * 30.0, 30.0 + 14.0 * dice(i, 3.0), 3.0);
                (min(a, b * 0.45), dice(i, j))
            }
            2 => {
                // Pebbles: the room between scattered points.
                let g = pitch * 1.25;
                let (ci, cj) = ((u / g).floor(), (v / g).floor());
                let (mut d1, mut d2, mut id) = (1.0e9, 1.0e9, 0.0);
                for a in 0..5 {
                    for b in 0..5 {
                        let (i, j) = (ci + a as f64 - 2.0, cj + b as f64 - 2.0);
                        let c = p2((i + 0.15 + 0.7 * dice(i, j)) * g, (j + 0.15 + 0.7 * dice(j + 77.0, i)) * g);
                        let d = dist2(c, p2(u, v));
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            id = dice(i + 31.0, j);
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
                (min((d2 - d1) / 2.0 - 1.6, g * 0.56 - d1), id)
            }
            3 => {
                // A grid of tree squares.
                let (a, i) = band(u, 9.0, 4.6);
                let (b, j) = band(v, 9.0, 4.6);
                (min(a, b), 0.35 + 0.6 * dice(i, j))
            }
            _ => {
                // Soft hills of green in a field of paving.
                (9.0 * (noise(q.x * 0.045, q.y * 0.045, seed) - 0.5) + 3.0 * (noise(q.x * 0.13, q.y * 0.13, seed ^ 5) - 0.5), noise(q.x * 0.012, q.y * 0.012, seed ^ 9))
            }
        }
    };
    let mut soft = near.like(-1.0);
    let mut pool = near.like(-1.0);
    let mut name = near.like(0.0);
    for j in 0..k {
        for i in 0..n {
            let q = near.spot(i, j);
            let u = back(p, q);
            let edge = min(min(u.x - r[0], r[2] - u.x), min(u.y - r[1], r[3] - u.y)) - 6.2;
            let wall = near.at(i, j);
            let (g, id) = island(q, wall);
            let all = min(min(g, edge), wall - 4.2);
            let wet = id < 0.17;
            let at = j * n + i;
            soft.v[at] = if wet { min(all, -0.5) } else { all };
            pool.v[at] = if wet { all } else { min(all, -0.5) };
            name.v[at] = id;
        }
    }
    m.el(Kind::Terrain, "planting");
    let rim = fill(m, Mat::Grass, &soft, 0.36);
    m.el(Kind::Terrain, "seat wall");
    edging(m, Mat::Granite, &rim, 0.34, 0.1, 0.46);
    m.el(Kind::Terrain, "pool");
    let rim = fill(m, Mat::Water, &pool, 0.3);
    edging(m, Mat::Granite, &rim, 0.5, 0.1, 0.4);

    // Trees stand well inside the islands, shrubs near their edges.
    let mut set: Vec<V2> = Vec::new();
    let gap = if sort == 3 { 7.0 } else { 5.6 };
    let want = ((x1 - x0) * (y1 - y0) / 70.0 * green) as usize;
    let kind = if rng.chance(0.2) { 2 } else { 0 };
    for _ in 0..want * 5 {
        if set.len() >= want {
            break;
        }
        let q = p2(rng.range(x0, x1), rng.range(y0, y1));
        if soft.get(q) < 1.3 || near.get(q) < 7.0 || name.get(q) > 0.86 {
            continue;
        }
        let mut ok = true;
        for s in set.iter() {
            ok = ok && dist2(*s, q) > gap;
        }
        if ok {
            set.push(q);
            m.tree(q.x, q.y, 0.34, rng.range(5.5, 10.5), kind, rng);
        }
    }
    let flower = [None, Some(Mat::Blossom)][rng.below(2)];
    for _ in 0..(want as f64 * 1.2) as usize {
        let q = p2(rng.range(x0, x1), rng.range(y0, y1));
        let s = soft.get(q);
        if s > 0.9 && s < 2.4 {
            let (w, h) = (rng.range(0.5, 1.0), rng.range(0.5, 1.1));
            m.shrub([q.x - w, q.y - w, q.x + w, q.y + w], 0.36, h, 0.8, flower, rng);
        }
    }
    let mut posts: Vec<V2> = Vec::new();
    for _ in 0..want * 3 {
        let q = p2(rng.range(x0, x1), rng.range(y0, y1));
        let s = max(soft.get(q), pool.get(q));
        let u = back(p, q);
        let edge = min(min(u.x - r[0], r[2] - u.x), min(u.y - r[1], r[3] - u.y));
        let mut ok = s < -0.45 && s > -1.2 && edge > 7.0 && near.get(q) > 3.0 && posts.len() < 26;
        for o in posts.iter() {
            ok = ok && dist2(*o, q) > 17.0;
        }
        if ok {
            posts.push(q);
            let a = rng.range(0.0, TAU);
            lamp(m, q, p2(cos(a), sin(a)), 5.2);
        }
    }
}
