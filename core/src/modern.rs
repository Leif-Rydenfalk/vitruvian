//! Shells, long spans, landmarks and industrial buildings.

use crate::historic::{room, row};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// A geodesic dome: an icosahedron whose faces are split and pushed out.
pub fn geodesic(m: &mut Model, r: f64, freq: usize) -> f64 {
    let g = 1.618033988749895;
    let mut v = Vec::new();
    for (a, b) in [(-1.0, g), (1.0, g), (-1.0, -g), (1.0, -g)] {
        v.push(unit(p3(a, b, 0.0)));
    }
    for (a, b) in [(-1.0, g), (1.0, g), (-1.0, -g), (1.0, -g)] {
        v.push(unit(p3(0.0, a, b)));
    }
    for (a, b) in [(-1.0, g), (1.0, g), (-1.0, -g), (1.0, -g)] {
        v.push(unit(p3(b, 0.0, a)));
    }
    // A face is any three corners that are all one edge apart.
    let mut faces = Vec::new();
    let near = |a: V3, b: V3| len(sub(a, b)) < 1.1;
    for i in 0..12 {
        for j in i + 1..12 {
            for k in j + 1..12 {
                if near(v[i], v[j]) && near(v[j], v[k]) && near(v[i], v[k]) {
                    faces.push([i, j, k]);
                }
            }
        }
    }
    // Three quarters of a sphere.
    let sink = r * 0.42;
    let n = if freq < 2 { 2 } else { freq };
    m.el(Kind::CurtainWall, "geodesic shell");
    for f in faces.iter() {
        let (a, b, c) = (v[f[0]], v[f[1]], v[f[2]]);
        let at = |i: usize, j: usize| {
            let (s, t) = (i as f64 / n as f64, j as f64 / n as f64);
            let q = unit(add(add(mul(a, 1.0 - s - t), mul(b, s)), mul(c, t)));
            p3(q.x * r, q.y * r, q.z * r + sink)
        };
        for i in 0..n {
            for j in 0..n - i {
                let (p, q, s) = (at(i, j), at(i + 1, j), at(i, j + 1));
                let door = p.y < -r * 0.8 && p.z < 4.5 && p.x > -3.5 && p.x < 3.5;
                if p.z > -0.2 && q.z > -0.2 && s.z > -0.2 && !door {
                    m.tri(Mat::Glass, p, q, s);
                    m.bar(Mat::Steel, p, q, r * 0.012, r * 0.012);
                    m.bar(Mat::Steel, q, s, r * 0.012, r * 0.012);
                    m.bar(Mat::Steel, s, p, r * 0.012, r * 0.012);
                }
                if i + j + 2 <= n {
                    let t = at(i + 1, j + 1);
                    if q.z > -0.2 && s.z > -0.2 && t.z > -0.2 {
                        m.tri(Mat::Glass, q, t, s);
                    }
                }
            }
        }
    }
    m.el(Kind::Footing, "ring beam");
    m.tube(Mat::Concrete, 0.0, 0.0, r * 0.88, r * 0.94, -0.3, 0.35, 48, 0.0, TAU);
    m.el(Kind::Slab, "decks");
    m.drum(Mat::Concrete, 0.0, r * 0.1, r * 0.55, r * 0.36, r * 0.38, 32);
    for i in 0..8 {
        let a = i as f64 / 8.0 * TAU;
        m.drum(Mat::Concrete, r * 0.45 * cos(a), r * 0.1 + r * 0.45 * sin(a), 0.35, 0.0, r * 0.36, 12);
    }
    r + sink
}

/// A ring of thin hyperbolic paraboloids.
pub fn shell(m: &mut Model, petals: usize, r: f64) -> f64 {
    let k = if petals < 4 { 4 } else { petals };
    m.el(Kind::Roof, "thin shell");
    let n = 14;
    let h = r * 0.42;
    for i in 0..k {
        let (a0, a1) = (i as f64 / k as f64 * TAU, (i + 1) as f64 / k as f64 * TAU);
        for side in [0.0, 0.16] {
            let mut g = Vec::new();
            for a in 0..n + 1 {
                let t = a as f64 / n as f64;
                let mut line = Vec::new();
                for b in 0..n + 1 {
                    let s = b as f64 / n as f64;
                    let e = lerp(a0, a1, s);
                    let mid = sin(s * PI);
                    let rr = r * t * (0.92 + 0.32 * mid * t);
                    // Low where petals meet and high along each crown.
                    let z = h * (0.62 - 0.6 * t * t * (1.0 - mid) + 0.55 * t * t * mid) + side;
                    line.push(p3(rr * cos(e), rr * sin(e), z));
                }
                g.push(line);
            }
            m.grid(Mat::Whitewash, &g, false, 1);
        }
        // Glass under each arch.
        m.el(Kind::CurtainWall, "arch glazing");
        for b in 0..n {
            let q = |s: f64| {
                let e = lerp(a0, a1, s);
                let mid = sin(s * PI);
                let t = 0.86;
                let rr = r * t * (0.92 + 0.32 * mid * t);
                (rr * cos(e), rr * sin(e), h * (0.62 - 0.6 * t * t * (1.0 - mid) + 0.55 * t * t * mid))
            };
            let (u, w) = (q(b as f64 / n as f64), q((b + 1) as f64 / n as f64));
            m.quad(Mat::Glass, p3(u.0, u.1, 0.0), p3(w.0, w.1, 0.0), p3(w.0, w.1, w.2), p3(u.0, u.1, u.2));
            m.bar(Mat::Steel, p3(u.0, u.1, 0.0), p3(u.0, u.1, u.2), 0.08, 0.16);
        }
        m.el(Kind::Roof, "thin shell");
    }
    m.el(Kind::Slab, "floor");
    m.drum(Mat::FloorStone, 0.0, 0.0, r * 0.98, -0.2, 0.04, 48);
    h * 1.2
}

/// Interlocking sail vaults on a stepped podium.
pub fn sails(m: &mut Model) -> f64 {
    m.el(Kind::Footing, "podium");
    for i in 0..10 {
        let k = i as f64;
        m.cube(Mat::Granite, -52.0 + k * 0.6, -62.0 + k * 1.2, k * 0.55, 52.0 - k * 0.6, 48.0, (k + 1.0) * 0.55);
    }
    let z = 5.5;
    let mut best = 0.0;
    for (cx, scale, tilt) in [(-22.0, 1.0, 1.0), (22.0, 0.86, -1.0)] {
        for (y, w, h, back) in [(-22.0, 17.0, 34.0, 1.0), (-2.0, 21.0, 52.0, 1.0), (20.0, 19.0, 40.0, 1.0), (34.0, 15.0, 24.0, -1.0)] {
            let (w, h) = (w * scale, h * scale);
            m.el(Kind::Roof, "sail");
            let n = 16;
            let long = h * 0.78;
            for s in [-1.0, 1.0] {
                for thick in [0.0, 0.5] {
                    let mut g = Vec::new();
                    for i in 0..n + 1 {
                        let t = i as f64 / n as f64;
                        let mut line = Vec::new();
                        // Each half shell is a curved triangle from its foot to the ridge.
                        for j in 0..n + 1 {
                            let u = j as f64 / n as f64;
                            let ridge_y = -long * (0.55 - 1.25 * t) * back;
                            let ridge_z = h * (1.0 - t * t);
                            let bulge = sin(u * PI / 2.0);
                            let x = s * w * (1.0 - bulge) * (1.0 - 0.0 * t) * root(1.0 - t * t * 0.98);
                            let foot_y = long * 0.12 * back;
                            let yy = lerp(foot_y + (ridge_y - foot_y) * 0.35 * t, ridge_y, bulge);
                            let zz = ridge_z * sin(u * PI / 2.0);
                            line.push(p3(cx + x + tilt * yy * 0.09, y + yy, z + zz + thick));
                        }
                        g.push(line);
                    }
                    m.grid(Mat::Whitewash, &g, false, 1);
                }
            }
            // Glass across the mouth.
            m.el(Kind::CurtainWall, "sail glazing");
            let k = 14;
            for i in 0..k {
                let q = |i: usize| {
                    let u = i as f64 / k as f64 * 2.0 - 1.0;
                    let v = if u < 0.0 { -u } else { u };
                    let ang = 1.0 - v;
                    let b = root(1.0 - (1.0 - ang) * (1.0 - ang));
                    (cx + u * w * 0.96 - tilt * long * 0.03 * back, y - long * 0.28 * back * b, z + h * 0.88 * b)
                };
                let (a, b) = (q(i), q(i + 1));
                m.quad(Mat::Glass, p3(a.0, a.1, z), p3(b.0, b.1, z), p3(b.0, b.1, b.2), p3(a.0, a.1, a.2));
                m.bar(Mat::Bronze, p3(a.0, a.1, z), p3(a.0, a.1, a.2), 0.12, 0.3);
            }
            best = max(best, z + h);
        }
    }
    m.steps(Mat::Granite, -30.0, 30.0, -62.0, 0.0, 0.55, 0.4, 3);
    best
}

/// A flowing envelope of ribs: a gallery with no straight wall.
pub fn freeform(m: &mut Model, seed: u64) -> f64 {
    let (nu, nv) = (72, 40);
    let mut g = Vec::new();
    let mut rng = Rng::new(seed);
    let (a, b, c) = (rng.range(0.0, 6.0), rng.range(0.7, 1.3), rng.range(0.0, 6.0));
    let spine = |t: f64| (sin(t * 4.2 * b + a) * 11.0, lerp(-46.0, 46.0, t));
    for i in 0..nu + 1 {
        let t = i as f64 / nu as f64;
        let (cx, cy) = spine(t);
        // The ends open wide, and the middle swells.
        let mouth = (2.0 * t - 1.0) * (2.0 * t - 1.0);
        let w = 17.0 + 5.0 * sin(t * 7.0 + c) + 6.0 * mouth * mouth;
        let h = 13.0 + 5.5 * sin(t * 5.5 * b + c + 1.0) + 8.0 * mouth * mouth;
        let mut line = Vec::new();
        for j in 0..nv + 1 {
            let e = j as f64 / nv as f64 * PI;
            let lean = 0.35 * sin(t * 6.0 + a);
            let wave = 1.0 + 0.07 * sin(e * 5.0 + t * 14.0);
            let x = cx + w * cos(e) * wave * (1.0 - 0.22 * sin(e) * sin(e)) + lean * h * sin(e);
            line.push(p3(x, cy + 5.0 * sin(e) * sin(t * 9.0), h * sin(e) * wave));
        }
        g.push(line);
    }
    let mut z = 0.0;
    m.el(Kind::Roof, "envelope");
    // Ribbons of glass run the whole length.
    for (j0, j1, mat) in [(0, 9, Mat::Whitewash), (9, 12, Mat::Glass), (12, 24, Mat::Whitewash), (24, 26, Mat::Glass), (26, 32, Mat::Whitewash), (32, 34, Mat::Glass), (34, 40, Mat::Whitewash)] {
        let mut band = Vec::new();
        for i in 0..nu + 1 {
            band.push(g[i][j0..j1 + 1].to_vec());
        }
        m.grid(mat, &band, false, 1);
    }
    for i in 0..nu + 1 {
        for j in 0..nv + 1 {
            z = max(z, g[i][j].z);
        }
    }
    m.el(Kind::Beam, "ribs");
    for i in 0..nu + 1 {
        if i % 6 != 0 {
            continue;
        }
        for (j0, j1) in [(9, 12), (24, 26), (32, 34)] {
            for j in j0..j1 {
                m.bar(Mat::Steel, g[i][j], g[i][j + 1], 0.2, 0.3);
            }
        }
    }
    m.el(Kind::CurtainWall, "end glazing");
    for i in [0, nu] {
        for j in 0..nv {
            let (p, q) = (g[i][j], g[i][j + 1]);
            m.quad(Mat::Glass, p3(p.x, p.y, 0.0), p3(q.x, q.y, 0.0), q, p);
            if j % 4 == 0 {
                m.bar(Mat::Steel, p3(p.x, p.y, 0.0), p, 0.14, 0.2);
            }
        }
    }
    m.el(Kind::Slab, "floor");
    let mut left = Vec::new();
    for i in 0..nu + 1 {
        left.push(vec![p3(g[i][0].x, g[i][0].y, 0.03), p3(g[i][nv].x, g[i][nv].y, 0.03)]);
    }
    m.grid(Mat::FloorStone, &left, false, 0);
    m.el(Kind::Slab, "gallery");
    let mut up = Vec::new();
    for i in 6..nu - 5 {
        let (cx, cy) = spine(i as f64 / nu as f64);
        up.push(vec![p3(cx - 5.0, cy, 4.6), p3(cx + 5.0, cy, 4.6)]);
    }
    m.grid(Mat::FloorStone, &up, false, 0);
    z + 0.5
}

pub fn stadium(m: &mut Model) -> f64 {
    let n = 72;
    // Rounded rectangle around a pitch.
    let at = |i: usize, off: f64| {
        let a = i as f64 / n as f64 * TAU;
        let (c, s) = (cos(a), sin(a));
        let p = |v: f64| if v < 0.0 { -root(-v) } else { root(v) };
        p2((60.0 + off) * p(c) * 0.98, (42.0 + off) * p(s) * 0.98)
    };
    m.el(Kind::Terrain, "pitch");
    m.cube(Mat::Grass, -58.0, -38.0, -0.1, 58.0, 38.0, 0.05);
    m.el(Kind::Ornament, "pitch lines");
    let w = Mat::Whitewash;
    for (x0, y0, x1, y1) in [(-52.5, -34.0, 52.5, -33.88), (-52.5, 33.88, 52.5, 34.0), (-52.5, -34.0, -52.38, 34.0), (52.38, -34.0, 52.5, 34.0), (-0.06, -34.0, 0.06, 34.0)] {
        m.cube(w, x0, y0, 0.05, x1, y1, 0.07);
    }
    m.tube(w, 0.0, 0.0, 9.03, 9.15, 0.05, 0.07, 40, 0.0, TAU);
    for (k, z0, off0, rows) in [(0, 1.2, 3.0, 22), (1, 13.5, 21.0, 26)] {
        m.storey = k;
        m.el(Kind::Slab, "seating bowl");
        let mut g = Vec::new();
        for r in 0..rows {
            let rise = if k == 0 { 0.42 } else { 0.58 };
            for s in 0..2 {
                let off = off0 + (r + s) as f64 * 0.8;
                let mut line = Vec::new();
                for i in 0..n + 1 {
                    let q = at(i % n, off);
                    line.push(p3(q.x, q.y, z0 + (r + 1) as f64 * rise));
                }
                g.push(line);
            }
        }
        for i in 0..g.len() - 1 {
            let band = vec![g[i].clone(), g[i + 1].clone()];
            m.grid(if i % 2 == 0 { Mat::Concrete } else if k == 0 { Mat::RedPaint } else { Mat::Steel }, &band, true, 0);
        }
    }
    m.storey = 0;
    let (inner, outer) = (12.0, 46.0);
    m.el(Kind::Roof, "ring roof");
    let mut g = Vec::new();
    for (off, z) in [(inner, 36.0), (28.0, 38.5), (outer, 34.0), (outer + 4.0, 26.0), (outer + 1.0, 6.0)] {
        let mut line = Vec::new();
        for i in 0..n + 1 {
            let q = at(i % n, off);
            let wave = 2.4 * cos(i as f64 / n as f64 * TAU * 2.0);
            line.push(p3(q.x, q.y, z + if z > 20.0 { wave } else { 0.0 }));
        }
        g.push(line);
    }
    m.grid(Mat::Whitewash, &g, true, 0);
    m.el(Kind::Beam, "roof trusses");
    for i in 0..n {
        if i % 2 == 0 {
            for k in 0..4 {
                m.bar(Mat::Steel, add(g[k][i], p3(0.0, 0.0, 0.4)), add(g[k + 1][i], p3(0.0, 0.0, 0.4)), 0.5, 0.7);
            }
            let q = at(i, 40.0);
            m.el(Kind::Column, "column");
            m.bar(Mat::Concrete, p3(q.x, q.y, 0.0), p3(q.x, q.y, 33.0), 0.9, 0.9);
        }
    }
    m.el(Kind::Slab, "concourse");
    let mut ring = Vec::new();
    for off in [20.0, 45.0] {
        let mut line = Vec::new();
        for i in 0..n + 1 {
            let q = at(i % n, off);
            line.push(p3(q.x, q.y, 11.5));
        }
        ring.push(line);
    }
    m.grid(Mat::Concrete, &ring, true, 0);
    41.0
}

/// A cable-suspended bridge with two towers.
pub fn suspension_bridge(m: &mut Model, span: f64) -> f64 {
    let side = span * 0.36;
    let deck = 28.0;
    let sag = span / 10.0;
    let th = deck + sag + 8.0;
    let l = span / 2.0 + side;
    m.el(Kind::Terrain, "water");
    m.cube(Mat::Water, -l * 0.92, -span * 0.35, -0.5, l * 0.92, span * 0.35, 0.03);
    m.el(Kind::Slab, "deck");
    m.cube(Mat::Steel, -l, -12.0, deck - 2.2, l, 12.0, deck - 0.3);
    m.cube(Mat::Asphalt, -l, -10.0, deck - 0.3, l, 10.0, deck);
    m.el(Kind::Beam, "stiffening truss");
    let n = (l / 6.0) as usize * 2;
    for i in 0..n {
        let (a, b) = (lerp(-l, l, i as f64 / n as f64), lerp(-l, l, (i + 1) as f64 / n as f64));
        for y in [-12.0, 12.0] {
            let (p, q) = if i % 2 == 0 { (deck - 5.6, deck) } else { (deck, deck - 5.6) };
            m.bar(Mat::RedPaint, p3(a, y, p), p3(b, y, q), 0.35, 0.35);
        }
    }
    for y in [-12.0, 12.0] {
        m.bar(Mat::RedPaint, p3(-l, y, deck), p3(l, y, deck), 0.6, 0.7);
        m.bar(Mat::RedPaint, p3(-l, y, deck - 5.6), p3(l, y, deck - 5.6), 0.6, 0.7);
    }
    for s in [-1.0, 1.0] {
        let x = s * span / 2.0;
        m.el(Kind::Footing, "pier");
        m.cube(Mat::Concrete, x - 9.0, -19.0, -4.0, x + 9.0, 19.0, 6.0);
        m.el(Kind::Column, "tower");
        for y in [-13.0, 13.0] {
            for (i, k) in [1.0, 0.86, 0.72, 0.6].iter().enumerate() {
                let (z0, z1) = (6.0 + (th - 6.0) * i as f64 / 4.0, 6.0 + (th - 6.0) * (i + 1) as f64 / 4.0);
                m.cube(Mat::RedPaint, x - 4.0 * k, y - 2.6 * k, z0, x + 4.0 * k, y + 2.6 * k, z1);
            }
        }
        for t in [0.2, 0.55, 0.78, 0.97] {
            let z = 6.0 + (th - 6.0) * t;
            m.cube(Mat::RedPaint, x - 1.8, -13.0, z - 2.4, x + 1.8, 13.0, z + 1.2);
        }
    }
    m.el(Kind::Beam, "main cables and hangers");
    let k = 80;
    let z_at = |x: f64| {
        let q = if x < 0.0 { -x } else { x };
        if q <= span / 2.0 {
            deck + 4.0 + (th - deck - 4.0) * (q / (span / 2.0)) * (q / (span / 2.0))
        } else {
            let t = (q - span / 2.0) / side;
            lerp(th, deck, t) - 6.0 * t * (1.0 - t)
        }
    };
    for i in 0..k {
        let (a, b) = (lerp(-l, l, i as f64 / k as f64), lerp(-l, l, (i + 1) as f64 / k as f64));
        for y in [-13.0, 13.0] {
            m.bar(Mat::RedPaint, p3(a, y, z_at(a)), p3(b, y, z_at(b)), 0.9, 0.9);
            m.bar(Mat::Steel, p3(a, y, deck), p3(a, y, z_at(a)), 0.16, 0.16);
        }
    }
    th
}

pub fn factory(m: &mut Model, bays: usize) -> f64 {
    let n = if bays < 3 { 3 } else { bays };
    let (bw, d, h) = (8.0, 36.0, 6.5);
    let w = n as f64 * bw;
    let win = row(w, n, 5.6, 1.2, 5.2, Top::Segment, Fill::Window(6, 4));
    let mut front = win.clone();
    front[n / 2] = Open { u: win[n / 2].u, w: 4.0, sill: 0.0, head: 4.6, top: Top::Flat, fill: Fill::Door };
    let side = row(d, 6, 4.2, 1.2, 5.2, Top::Segment, Fill::Window(5, 4));
    room(m, Mat::Brick, [-w / 2.0, -d / 2.0, w / 2.0, d / 2.0], 0.0, h, 0.5, [&front, &side, &win, &side]);
    let (y0, y1) = (-d / 2.0 - 0.25, d / 2.0 + 0.25);
    for i in 0..n {
        let (a, b) = (-w / 2.0 + i as f64 * bw, -w / 2.0 + (i + 1) as f64 * bw);
        let r = h + 3.6;
        m.el(Kind::Window, "north light");
        m.quad(Mat::Glass, p3(a + 0.1, y0, h), p3(a + 0.1, y1, h), p3(a + 0.1, y1, r), p3(a + 0.1, y0, r));
        for k in 0..19 {
            let y = lerp(y0, y1, k as f64 / 18.0);
            m.bar(Mat::Steel, p3(a + 0.1, y, h), p3(a + 0.1, y, r), 0.08, 0.08);
        }
        m.el(Kind::Roof, "sawtooth");
        m.hexa(Mat::Slate, [p3(a, y0, r), p3(b, y0, h), p3(b, y1, h), p3(a, y1, r), p3(a, y0, r + 0.2), p3(b, y0, h + 0.2), p3(b, y1, h + 0.2), p3(a, y1, r + 0.2)]);
        m.el(Kind::Wall, "tooth ends");
        for y in [y0 + 0.1, y1 - 0.1] {
            m.tri(Mat::Brick, p3(a, y, h), p3(b, y, h), p3(a, y, r));
        }
        for k in 0..5 {
            m.el(Kind::Column, "iron column");
            m.drum(Mat::Steel, a + 0.1, lerp(y0 + 4.0, y1 - 4.0, k as f64 / 4.0), 0.14, 0.0, h, 10);
        }
    }
    m.el(Kind::Ornament, "chimney stack");
    m.lathe(Mat::Brick, w / 2.0 + 6.0, 6.0, &[(2.4, 0.0), (2.2, 5.0), (1.3, 34.0), (1.7, 34.6), (1.7, 36.0), (1.1, 36.0)], 20, 0.0, TAU, 2);
    m.el(Kind::Slab, "floor");
    m.cube(Mat::Concrete, -w / 2.0, y0, -0.2, w / 2.0, y1, 0.03);
    36.0
}

pub fn glasshouse(m: &mut Model) -> f64 {
    // A palm house: a high vault between two lower wings.
    let ribs = |m: &mut Model, x0: f64, x1: f64, r: f64, base: f64| {
        let n = max(3.0, ((x1 - x0) / 1.6).floor()) as usize;
        let k = 16;
        let pt = |x: f64, j: usize| {
            let e = j as f64 / k as f64 * PI;
            p3(x, r * cos(e), base + r * 1.05 * sin(e))
        };
        for i in 0..n + 1 {
            let x = lerp(x0, x1, i as f64 / n as f64);
            m.el(Kind::Beam, "iron rib");
            for j in 0..k {
                m.bar(Mat::Whitewash, pt(x, j), pt(x, j + 1), 0.09, 0.16);
            }
            for s in [-1.0, 1.0] {
                m.bar(Mat::Whitewash, p3(x, s * r, 0.0), p3(x, s * r, base), 0.09, 0.16);
            }
            if i < n {
                let x2 = lerp(x0, x1, (i + 1) as f64 / n as f64);
                m.el(Kind::Window, "glazing");
                for j in 0..k {
                    m.quad(Mat::Glass, pt(x, j), pt(x2, j), pt(x2, j + 1), pt(x, j + 1));
                    m.bar(Mat::Whitewash, pt(x, j), pt(x2, j), 0.04, 0.05);
                }
                for s in [-1.0, 1.0] {
                    m.quad(Mat::Glass, p3(x, s * r, 0.9), p3(x2, s * r, 0.9), p3(x2, s * r, base), p3(x, s * r, base));
                    m.cube(Mat::Brick, x, s * r - 0.15, 0.0, x2, s * r + 0.15, 0.9);
                }
            }
        }
        for x in [x0, x1] {
            m.el(Kind::Window, "end glazing");
            for j in 0..k / 2 {
                let (a, b) = (pt(x, j), pt(x, j + 1));
                m.quad(Mat::Glass, p3(x, a.y, a.z), p3(x, b.y, b.z), p3(x, -b.y, b.z), p3(x, -a.y, a.z));
            }
            for j in 1..k {
                let a = pt(x, j);
                m.bar(Mat::Whitewash, p3(x, a.y, 0.0), a, 0.05, 0.07);
            }
        }
    };
    ribs(m, -30.0, -9.0, 6.5, 3.4);
    ribs(m, 9.0, 30.0, 6.5, 3.4);
    ribs(m, -9.0, 9.0, 10.5, 8.5);
    let mut rng = Rng::new(11);
    for i in 0..14 {
        let x = -27.0 + i as f64 * 4.1;
        m.tree(x, if i % 2 == 0 { -2.6 } else { 2.6 }, 0.0, if x > -8.0 && x < 8.0 { 11.0 } else { 5.5 }, 0, &mut rng);
    }
    m.el(Kind::Slab, "floor");
    m.cube(Mat::Paving, -30.0, -6.5, -0.2, 30.0, 6.5, 0.03);
    m.cube(Mat::Paving, -9.0, -10.5, -0.2, 9.0, 10.5, 0.03);
    m.el(Kind::Ornament, "lantern");
    m.lathe(Mat::Whitewash, 0.0, 0.0, &[(1.6, 19.3), (1.6, 21.3), (1.9, 21.4), (0.0, 23.6)], 12, 0.0, TAU, 0);
    23.6
}

/// Slabs that slide past each other over a stream.
pub fn pavilion(m: &mut Model, rng: &mut Rng) -> f64 {
    let mut z = 0.5;
    m.el(Kind::Terrain, "stream");
    m.cube(Mat::Water, -30.0, -9.0, -0.3, 30.0, -4.0, 0.02);
    m.el(Kind::Footing, "rock base");
    m.cube(Mat::Stone, -8.0, -4.0, -0.4, 9.0, 8.0, 0.5);
    let h = 2.95;
    for f in 0..3 {
        m.storey = f;
        m.storeys.push(Storey { level: z, height: h });
        let (ox, oy) = (rng.range(-3.0, 3.0), -2.5 * f as f64 + rng.range(-0.6, 0.6));
        let (w, d) = (17.0 - f as f64 * 3.0, 9.0 - f as f64 * 1.0);
        let r = [ox - w / 2.0, oy - d / 2.0 + 2.0, ox + w / 2.0, oy + d / 2.0 + 2.0];
        m.el(Kind::Slab, "cantilevered terrace");
        m.cube(Mat::Plaster, r[0] - 3.0, r[1] - 3.2, z - 0.35, r[2] + 1.2, r[3], z);
        m.el(Kind::Railing, "parapet");
        m.check("guard.height", 1.07, 1.067, false);
        m.cube(Mat::Plaster, r[0] - 3.0, r[1] - 3.2, z, r[2] + 1.2, r[1] - 3.0, z + 1.07);
        m.cube(Mat::Plaster, r[0] - 3.0, r[1] - 3.2, z, r[0] - 2.8, r[1], z + 1.07);
        let glass = row(w, 5, w / 5.0 * 0.94, 0.05, h - 0.35, Top::Flat, Fill::Window(2, 1));
        let side = row(d, 2, d / 2.0 * 0.8, 0.05, h - 0.35, Top::Flat, Fill::Window(2, 1));
        room(m, Mat::Stone, r, z, h, 0.35, [&glass, &side, &[], &[]]);
        z += h;
        m.el(Kind::Roof, "roof slab");
        m.cube(Mat::Plaster, r[0] - 1.4, r[1] - 1.6, z - 0.05, r[2] + 1.4, r[3] + 0.6, z + 0.25);
    }
    m.el(Kind::Wall, "chimney mass");
    m.cube(Mat::Stone, 3.0, 3.0, 0.0, 6.2, 7.2, z + 2.0);
    z + 2.0
}
