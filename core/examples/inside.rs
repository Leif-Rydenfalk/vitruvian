//! inside <from> <to> [moves] : what masonry stands inside the rooms of a
//! castle, where people should walk. Every room is crossed from side to side
//! at the height of the chest, and every wall met on the way is named.
use std::collections::BTreeMap;
use vitruvian::catalogue;
use vitruvian::model::{Kind, Model};

/// The faces of walls and columns that a level line from `a` to `b` meets, as
/// the way along it and the element.
fn met(m: &Model, tris: &[(usize, [[f64; 3]; 3])], a: [f64; 2], b: [f64; 2], z: f64) -> Vec<(f64, usize)> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let mut out = Vec::new();
    for (e, t) in tris {
        // Where the level of the eye cuts the triangle, and then the line.
        let mut p: Vec<[f64; 2]> = Vec::new();
        for i in 0..3 {
            let (q, r) = (t[i], t[(i + 1) % 3]);
            if (q[2] - z) * (r[2] - z) < 0.0 {
                let k = (z - q[2]) / (r[2] - q[2]);
                p.push([q[0] + k * (r[0] - q[0]), q[1] + k * (r[1] - q[1])]);
            }
        }
        if p.len() != 2 {
            continue;
        }
        let side = |q: [f64; 2]| (q[0] - a[0]) * d[1] - (q[1] - a[1]) * d[0];
        let (s, t) = (side(p[0]), side(p[1]));
        if s * t >= 0.0 {
            continue;
        }
        let k = s / (s - t);
        let c = [p[0][0] + k * (p[1][0] - p[0][0]), p[0][1] + k * (p[1][1] - p[0][1])];
        let u = ((c[0] - a[0]) * d[0] + (c[1] - a[1]) * d[1]) / l;
        if u > 0.0 && u < l {
            out.push((u, *e));
        }
    }
    let _ = m;
    out.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, to): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let more = a.get(3).cloned().unwrap_or_default();
    let mut all: BTreeMap<String, usize> = BTreeMap::new();
    for seed in from..to {
        let ask = format!("kind=castle-grown;seed={seed};width=140;floors=6;moves={more}");
        let Some(m) = catalogue::build(&catalogue::parse(&ask)) else { continue };
        let masonry = |k: Kind| matches!(k, Kind::Wall | Kind::Partition | Kind::Window | Kind::Beam | Kind::Column | Kind::Stair);
        for s in m.spaces.iter().filter(|s| s.name != "stair turret" && s.area > 12.0) {
            let z = s.level + 1.25;
            let c: Vec<[f64; 2]> = s.corners.iter().map(|c| [c.x, c.y]).collect();
            let lo = [c.iter().map(|c| c[0]).fold(1e9, f64::min), c.iter().map(|c| c[1]).fold(1e9, f64::min)];
            let hi = [c.iter().map(|c| c[0]).fold(-1e9, f64::max), c.iter().map(|c| c[1]).fold(-1e9, f64::max)];
            let mut tris = Vec::new();
            for (e, el) in m.elems.iter().enumerate().filter(|e| masonry(e.1.kind)) {
                for r in &el.ranges {
                    let q = &m.bufs[r.mat].pos;
                    for v in (r.start..r.start + r.count).step_by(3) {
                        let at = |i: usize| [q[(v + i) * 3] as f64, q[(v + i) * 3 + 1] as f64, q[(v + i) * 3 + 2] as f64];
                        let t = [at(0), at(1), at(2)];
                        let far = |k: usize, d: f64| t.iter().all(|p| (p[k] - d) < 0.0);
                        let past = |k: usize, d: f64| t.iter().all(|p| (p[k] - d) > 0.0);
                        if far(2, z) || past(2, z) || far(0, lo[0]) || far(1, lo[1]) || past(0, hi[0]) || past(1, hi[1]) {
                            continue;
                        }
                        tris.push((e, t));
                    }
                }
            }
            let mix = |p: [f64; 2], q: [f64; 2], t: f64| [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])];
            let size = |p: [f64; 2], q: [f64; 2]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
            if to == from + 1 && a.get(4).map_or(false, |n| n.split('/').any(|n| n == s.name)) && s.area > 30.0 {
                println!("room {} of {:.0} m2, storey {}, floor {:.2}, {:.2} m high, corners {:?}", s.name, s.area, s.storey, s.level, s.height, c.iter().map(|c| format!("{:.1} {:.1}", c[0], c[1])).collect::<Vec<_>>());
                for (u, v) in [(0.15, 0.25), (0.15, 0.75), (0.5, 0.25), (0.5, 0.75), (0.85, 0.25), (0.85, 0.75)] {
                    let q = mix(mix(c[0], c[1], u), mix(c[3], c[2], u), v);
                    let mut hits: Vec<(f64, String)> = Vec::new();
                    for el in m.elems.iter().filter(|e| e.kind != Kind::Furniture) {
                        for r in &el.ranges {
                            let b = &m.bufs[r.mat].pos;
                            for w in (r.start..r.start + r.count).step_by(3) {
                                let at = |i: usize| [b[(w + i) * 3] as f64, b[(w + i) * 3 + 1] as f64, b[(w + i) * 3 + 2] as f64];
                                let t = [at(0), at(1), at(2)];
                                let e = |p: [f64; 3], r: [f64; 3]| (r[0] - p[0]) * (q[1] - p[1]) - (r[1] - p[1]) * (q[0] - p[0]);
                                let (x, y, z) = (e(t[1], t[2]), e(t[2], t[0]), e(t[0], t[1]));
                                let sum = x + y + z;
                                if sum.abs() < 1e-9 || x * sum < 0.0 || y * sum < 0.0 || z * sum < 0.0 {
                                    continue;
                                }
                                let h = (x * t[0][2] + y * t[1][2] + z * t[2][2]) / sum - s.level;
                                if h > -1.2 && h < s.height + 1.0 {
                                    hits.push((h, format!("{:?} {} of storey {}", el.kind, el.name, el.storey)));
                                }
                            }
                        }
                    }
                    hits.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
                    println!("  down at {u} {v}: {}", hits.iter().map(|h| format!("{:.2} {}", h.0, h.1)).collect::<Vec<_>>().join(", "));
                }
            }
            // Across the short way, at five places along the long one.
            let (p, q, r, t) = if size(c[0], c[1]) > size(c[1], c[2]) { (c[0], c[1], c[3], c[2]) } else { (c[1], c[2], c[0], c[3]) };
            let mut said: BTreeMap<usize, (usize, f64, f64)> = BTreeMap::new();
            let mut wide: f64 = 0.0;
            for k in 0..5 {
                let u = 0.12 + 0.19 * k as f64;
                let (x, y) = (mix(p, q, u), mix(r, t, u));
                let l = size(x, y);
                wide = wide.max(l);
                let hits = met(&m, &tris, x, y, z);
                if to == from + 1 && s.area > 100.0 && s.name == "great hall" {
                    let say: Vec<String> = hits.iter().map(|h| format!("{:.2} {}", h.0, m.elems[h.1].name)).collect();
                    println!("across {} at {:.2} of {:.1} m: {}", s.name, u, l, say.join(", "));
                }
                for (v, e) in hits {
                    if v > 0.75 && v < l - 0.75 {
                        let g = said.entry(e).or_insert((0, 1e9, -1e9));
                        *g = (g.0 + 1, g.1.min(v), g.2.max(v));
                    }
                }
            }
            for (e, g) in said.iter().filter(|g| g.1 .0 >= 3) {
                let el = &m.elems[*e];
                *all.entry(format!("{} by {:?} {}", s.name, el.kind, el.name)).or_default() += 1;
                println!("{seed}: {} of {:.0} m2 on {} at {:.1}, {:.1} m wide: {:?} \"{}\" of storey {} stands {:.2} to {:.2} m in, met {} times", s.name, s.area, s.storey, s.level, wide, el.kind, el.name, el.storey, g.1, g.2, g.0);
            }
        }
    }
    for seed in from..to {
        let ask = format!("kind=castle-grown;seed={seed};width=140;floors=6;moves={more}");
        let Some(m) = catalogue::build(&catalogue::parse(&ask)) else { continue };
        // Two rooms in one place, counted on a grid of half metres.
        for (i, a) in m.spaces.iter().enumerate() {
            for b in m.spaces.iter().skip(i + 1) {
                let high = (a.level + a.height).min(b.level + b.height) - a.level.max(b.level);
                if high < 0.6 || a.name == "stair turret" || b.name == "stair turret" {
                    continue;
                }
                let inside = |s: &vitruvian::model::Space, x: f64, y: f64| (0..4).all(|k| {
                    let (p, q) = (s.corners[k], s.corners[(k + 1) % 4]);
                    let l = ((q.x - p.x).powi(2) + (q.y - p.y).powi(2)).sqrt().max(1e-9);
                    ((q.x - p.x) * (y - p.y) - (q.y - p.y) * (x - p.x)) / l > 0.3
                });
                let lo = |f: fn(&vitruvian::model::Space, usize) -> f64, s: &vitruvian::model::Space| (0..4).map(|k| f(s, k)).fold(1e9, f64::min);
                let hi = |f: fn(&vitruvian::model::Space, usize) -> f64, s: &vitruvian::model::Space| (0..4).map(|k| f(s, k)).fold(-1e9, f64::max);
                let (x0, x1, y0, y1) = (lo(|s, k| s.corners[k].x, a), hi(|s, k| s.corners[k].x, a), lo(|s, k| s.corners[k].y, a), hi(|s, k| s.corners[k].y, a));
                let mut n = 0;
                let mut x = x0;
                while x < x1 {
                    let mut y = y0;
                    while y < y1 {
                        if inside(a, x, y) && inside(b, x, y) {
                            n += 1;
                        }
                        y += 0.5;
                    }
                    x += 0.5;
                }
                if n >= 8 {
                    *all.entry("two rooms in one place".to_string()).or_default() += 1;
                    println!("{seed}: {} (storey {}, {:.1} to {:.1}) and {} (storey {}, {:.1} to {:.1}) share {:.0} m2", a.name, a.storey, a.level, a.level + a.height, b.name, b.storey, b.level, b.level + b.height, n as f64 / 4.0);
                }
            }
        }
    }
    println!("--- in all");
    let mut v: Vec<_> = all.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    for (k, n) in v {
        println!("{n} {k}");
    }
}
