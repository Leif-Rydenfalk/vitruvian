//! Temples, churches, mosques, castles and other monumental types.

use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// Four walls, front first and then anticlockwise.
pub fn room(m: &mut Model, mat: Mat, r: [f64; 4], z: f64, h: f64, t: f64, o: [&[Open]; 4]) {
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    for i in 0..4 {
        m.wall(Kind::Wall, mat, c[i], c[(i + 1) % 4], z, h, t, o[i]);
    }
}

/// Openings of one kind, evenly spaced.
pub fn row(l: f64, n: usize, w: f64, sill: f64, head: f64, top: Top, fill: Fill) -> Vec<Open> {
    let mut v = Vec::new();
    for i in 0..n {
        v.push(Open { u: l * (i as f64 + 0.5) / n as f64, w, sill, head, top, fill });
    }
    v
}

fn turned(m: &mut Model, x: f64, y: f64, quarter: usize) -> Frame {
    let old = m.frame;
    let (c, s) = match quarter % 4 {
        0 => (1.0, 0.0),
        1 => (0.0, 1.0),
        2 => (-1.0, 0.0),
        _ => (0.0, -1.0),
    };
    m.frame = Frame {
        x: old.x + old.c * x - old.s * y, y: old.y + old.s * x + old.c * y, z: old.z,
        c: old.c * c - old.s * s, s: old.s * c + old.c * s,
    };
    old
}

/// Order 0 to 3, and Vitruvius's spacing: 0 pycnostyle, 1 systyle,
/// 2 eustyle, 3 diastyle.
pub fn temple(m: &mut Model, mat: Mat, front: usize, order: u8, spacing: usize, d: f64) -> f64 {
    let gap = [1.5, 2.0, 2.25, 3.0][spacing % 4] * d;
    let ratio = if order == 1 { 7.0 } else { [10.0, 9.5, 9.5, 8.5][spacing % 4] };
    let h = ratio * d;
    let n = if front < 4 { 4 } else { front };
    let side = 2 * (n - 1) + 1;
    m.check("order.flank", (side - 1) as f64 / (n - 1) as f64, 2.0, false);
    let wide = if spacing == 2 { 3.0 * d } else { gap };
    let mut xs = vec![0.0];
    for i in 1..n {
        let g = if n % 2 == 0 && i == n / 2 { wide } else { gap };
        let last = xs[i - 1];
        xs.push(last + g + d);
    }
    let w = xs[n - 1];
    let l = (side - 1) as f64 * (gap + d);
    let (x0, y0) = (-w / 2.0, -l / 2.0);
    // Three steps all round, or more in front, always an odd number.
    let steps = 3;
    m.check("order.steps", (steps % 2) as f64, 1.0, false);
    let sh = d * 0.32;
    m.el(Kind::Stair, "crepidoma");
    for i in 0..steps {
        let o = d * 0.8 + (steps - 1 - i) as f64 * d * 0.42;
        m.cube(mat, x0 - o, y0 - o, i as f64 * sh, x0 + w + o, y0 + l + o, (i + 1) as f64 * sh);
    }
    let z = steps as f64 * sh;
    for i in 0..n {
        m.column(mat, x0 + xs[i], y0, z, h, d, order);
        m.column(mat, x0 + xs[i], y0 + l, z, h, d, order);
    }
    for j in 1..side - 1 {
        let y = y0 + j as f64 * (gap + d);
        m.column(mat, x0, y, z, h, d, order);
        m.column(mat, x0 + w, y, z, h, d, order);
    }
    // The cella, with a porch between its side walls.
    let c = gap + d;
    let (cx0, cy0, cx1, cy1) = (x0 + c, y0 + 2.0 * c, x0 + w - c, y0 + l - 1.6 * c);
    let cw = cx1 - cx0;
    room(m, mat, [cx0, cy0, cx1, cy1], z, h, d * 0.7, [
        &[Open { u: cw / 2.0, w: cw * 0.3, sill: 0.0, head: h * 0.62, top: Top::Flat, fill: Fill::Door }], &[], &[], &[],
    ]);
    let eh = h * 0.23;
    let r = d * 0.45;
    let top = m.entablature(mat, x0 - r, y0 - r, x0 + w + r, y0 + l + r, z + h, eh, d * 0.9, true);
    m.el(Kind::Slab, "ceiling");
    m.cube(Mat::Timber, x0, y0, z + h + eh * 0.5, x0 + w, y0 + l, z + h + eh * 0.56);
    // A pediment one ninth of the cornice in height.
    let o = r + eh * 0.42;
    let full = w + 2.0 * o;
    let rise = full / 9.0;
    let slope = rise / (full / 2.0);
    let (a, b) = (x0 - o, x0 + w + o);
    let (f, k) = (y0 - o, y0 + l + o);
    m.el(Kind::Roof, "roof");
    let t = eh * 0.16;
    for s in [-1.0, 1.0] {
        let e = if s < 0.0 { a } else { b };
        let (p, q) = if s < 0.0 { (e, 0.0) } else { (0.0, e) };
        let (zp, zq) = if s < 0.0 { (top, top + rise) } else { (top + rise, top) };
        m.hexa(Mat::ClayTile, [
            p3(p, f, zp), p3(q, f, zq), p3(q, k, zq), p3(p, k, zp),
            p3(p, f, zp + t), p3(q, f, zq + t), p3(q, k, zq + t), p3(p, k, zp + t),
        ]);
        let ribs = side * 2;
        for i in 0..ribs {
            let y = lerp(f, k, (i as f64 + 0.5) / ribs as f64);
            m.bar(Mat::ClayTile, p3(p, y, zp + t), p3(q, y, zq + t), 0.12, 0.12);
        }
    }
    m.el(Kind::Ornament, "pediment");
    for y in [f + o * 0.7, k - o * 0.7] {
        m.tri(mat, p3(a, y, top), p3(b, y, top), p3(0.0, y, top + rise));
        for s in [-1.0, 1.0] {
            let e = if s < 0.0 { a } else { b };
            let yy = if y < 0.0 { f } else { k };
            m.bar(mat, p3(e, yy, top + t), p3(0.0, yy, top + rise + t), d * 0.4, eh * 0.22);
        }
        for i in 0..5 {
            let u = (i as f64 - 2.0) * full * 0.14;
            let tall = (rise - (if u < 0.0 { -u } else { u }) * slope) * 0.72;
            let yy = if y < 0.0 { y - 0.1 } else { y + 0.1 };
            m.lathe(mat, u, yy, &[(d * 0.2, top), (d * 0.24, top + tall * 0.5), (d * 0.12, top + tall * 0.75), (d * 0.13, top + tall * 0.9), (0.0, top + tall)], 10, 0.0, TAU, 1);
        }
        for u in [a, 0.0, b] {
            let zz = if u == 0.0 { top + rise } else { top };
            let yy = if y < 0.0 { f + 0.2 } else { k - 0.2 };
            m.lathe(mat, u, yy, &[(d * 0.25, zz + t), (d * 0.12, zz + d * 0.3), (d * 0.32, zz + d * 0.7), (0.0, zz + d * 1.2)], 8, 0.0, TAU, 0);
        }
    }
    m.fact("Columns", format!("{} by {}", n, side));
    m.fact("Lower diameter", format!("{} mm", (d * 1000.0) as i64));
    top + rise
}

pub fn pantheon(m: &mut Model) -> f64 {
    let r = 21.7;
    let t = 6.0;
    let wall = r;
    m.el(Kind::Wall, "rotunda");
    let gap = 0.12;
    m.tube(Mat::Brick, 0.0, 0.0, r, r + t, 0.0, wall + 2.0, 72, -PI / 2.0 + gap, PI * 1.5 - gap);
    m.el(Kind::Ornament, "string courses");
    for z in [7.5, 14.5, wall + 1.6] {
        m.tube(Mat::Marble, 0.0, 0.0, r + t, r + t + 0.5, z, z + 0.6, 72, -PI / 2.0 + gap, PI * 1.5 - gap);
    }
    m.el(Kind::Slab, "floor");
    m.drum(Mat::Marble, 0.0, 0.0, r + 0.5, -0.1, 0.05, 72);
    // The coffered inside, 28 bays and 5 rings, up to the oculus.
    m.el(Kind::Vault, "coffered dome");
    let mut g = Vec::new();
    let oc = 4.15 / r;
    let stop = 1.36;
    for i in 0..23 {
        let a = i as f64 / 22.0 * stop;
        let mut line = Vec::new();
        for k in 0..113 {
            let b = k as f64 / 112.0 * TAU;
            let deep = i > 1 && i < 18 && i % 4 != 0 && k % 4 != 0;
            let q = if deep { r * 1.035 } else { r };
            line.push(p3(q * cos(a) * cos(b), q * cos(a) * sin(b), wall + r * sin(a)));
        }
        g.push(line);
    }
    let _ = oc;
    m.grid(Mat::Concrete, &g, true, 0);
    m.el(Kind::Roof, "dome");
    let mut prof = Vec::new();
    for i in 0..6 {
        let q = r + t - 1.0 - i as f64 * 1.2;
        prof.push((q, wall + 2.0 + i as f64 * 0.9));
        prof.push((q - 1.1, wall + 2.0 + i as f64 * 0.9));
    }
    let last = prof[prof.len() - 1];
    for i in 1..13 {
        let a = i as f64 / 12.0;
        let q = lerp(last.0, 4.4, a);
        prof.push((q, last.1 + (wall + r + 1.6 - last.1) * root(1.0 - (q / last.0) * (q / last.0)) ));
    }
    prof.push((4.4, wall + r * 0.98));
    m.lathe(Mat::Bronze, 0.0, 0.0, &prof, 72, 0.0, TAU, 2);
    // Niches with columns inside.
    for i in 0..7 {
        let a = -PI / 2.0 + (i + 1) as f64 * TAU / 8.0;
        for s in [-0.09, 0.09] {
            m.column(Mat::Marble, (r - 1.2) * cos(a + s), (r - 1.2) * sin(a + s), 0.05, 10.6, 1.1, 3);
        }
    }
    m.el(Kind::Beam, "inner cornice");
    m.tube(Mat::Marble, 0.0, 0.0, r - 1.9, r, 10.65, 12.0, 72, 0.0, TAU);
    // The portico: eight across and three deep.
    let d = 1.5;
    let gap = 4.45;
    let h = 14.1;
    let y0 = -r - t - 15.0;
    let x0 = -3.5 * gap;
    m.el(Kind::Slab, "portico floor");
    m.cube(Mat::Marble, x0 - 1.8, y0 - 1.8, -0.3, -x0 + 1.8, -r, 0.05);
    for i in 0..8 {
        m.column(Mat::Granite, x0 + i as f64 * gap, y0, 0.05, h, d, 3);
    }
    for j in 1..3 {
        for i in [0, 2, 5, 7] {
            m.column(Mat::Granite, x0 + i as f64 * gap, y0 + j as f64 * gap, 0.05, h, d, 3);
        }
    }
    let ye = -r - 3.0;
    let e = d * 0.5;
    let top = m.entablature(Mat::Marble, x0 - e, y0 - e, -x0 + e, ye, h + 0.05, 3.2, 1.3, true);
    m.el(Kind::Wall, "transitional block");
    for s in [-1.0, 1.0] {
        let (a, b) = if s < 0.0 { (x0 - e, -3.2) } else { (3.2, -x0 + e) };
        m.cube(Mat::Brick, a, -r - t - 1.0, 0.0, b, -r * 0.93, top + 4.5);
    }
    m.cube(Mat::Brick, -3.2, -r - t - 1.0, 12.0, 3.2, -r * 0.93, top + 4.5);
    let f = turned(m, 0.0, 0.0, 1);
    // Along the building: the roof's ridge runs into the drum.
    m.gable(Mat::ClayTile, Mat::Marble, y0 - 1.9, x0 - 1.9, -r - 4.0, -x0 + 1.9, top, 0.44, 0.3, 0.3);
    m.frame = f;
    wall + r + 1.6
}

fn ellipse(a: f64, b: f64, i: usize, n: usize) -> V2 {
    let t = i as f64 / n as f64 * TAU;
    p2(a * cos(t), b * sin(t))
}

pub fn amphitheatre(m: &mut Model, scale: f64) -> f64 {
    let n = 80;
    let (a, b) = (94.0 * scale, 78.0 * scale);
    let hs = [10.5 * scale, 11.8 * scale, 11.6 * scale];
    let mut z = 0.0;
    for t in 0..3 {
        m.storey = t as i32;
        for i in 0..n {
            let (p, q) = (ellipse(a, b, i, n), ellipse(a, b, i + 1, n));
            let l = dist2(p, q);
            let o = Open { u: l / 2.0, w: l * 0.62, sill: if t == 0 { 0.0 } else { 0.9 * scale }, head: hs[t] * 0.72, top: Top::Round, fill: Fill::Void };
            m.wall(Kind::Wall, Mat::Limestone, p, q, z, hs[t], 2.4 * scale, &[o]);
            m.archivolt(Mat::Limestone, p, q, z, &o, 1.2 * scale, 1.35 * scale, 0.4 * scale);
            m.column(Mat::Limestone, p.x * 1.013, p.y * 1.013, z, hs[t] * 0.84, 0.95 * scale, t as u8 + 1);
            let line = along(p, q);
            m.el(Kind::Ornament, "cornice");
            m.block(Mat::Limestone, &line, -0.1, l + 0.1, 1.2 * scale, 2.0 * scale, z + hs[t] * 0.84, z + hs[t] * 0.98);
        }
        z += hs[t];
    }
    m.storey = 3;
    let ruin = 0.62;
    for i in 0..n {
        if (i as f64) < n as f64 * (1.0 - ruin) {
            continue;
        }
        let (p, q) = (ellipse(a, b, i, n), ellipse(a, b, i + 1, n));
        let l = dist2(p, q);
        let small = [void(l / 2.0, 1.6 * scale, 5.0 * scale, 7.6 * scale, Top::Flat)];
        m.wall(Kind::Wall, Mat::Limestone, p, q, z, 13.0 * scale, 2.0 * scale, if i % 2 == 0 { &small } else { &[] });
        let line = along(p, q);
        m.el(Kind::Ornament, "attic cornice");
        m.block(Mat::Limestone, &line, -0.1, l + 0.1, 1.0 * scale, 1.9 * scale, z + 12.2 * scale, z + 13.0 * scale);
    }
    m.storey = 0;
    // Seating rises from the arena wall to the outer ring.
    m.el(Kind::Slab, "seating");
    let rows = 40;
    let mut g = Vec::new();
    for i in 0..rows {
        let t = i as f64 / rows as f64;
        for s in 0..2 {
            let k = t + s as f64 / rows as f64;
            let (ea, eb) = (lerp(43.0, 90.0, k) * scale, lerp(27.0, 74.0, k) * scale);
            let zz = (3.6 + t * 27.0) * scale;
            let mut line = Vec::new();
            for j in 0..97 {
                let q = ellipse(ea, eb, j, 96);
                line.push(p3(q.x, q.y, zz));
            }
            g.push(line);
        }
    }
    m.grid(Mat::Stone, &g, true, 0);
    m.el(Kind::Wall, "arena wall");
    let mut g = Vec::new();
    for zz in [0.0, 3.6 * scale] {
        let mut line = Vec::new();
        for j in 0..97 {
            let q = ellipse(43.0 * scale, 27.0 * scale, j, 96);
            line.push(p3(q.x, q.y, zz));
        }
        g.push(line);
    }
    m.grid(Mat::Marble, &g, true, 0);
    m.el(Kind::Slab, "arena");
    let mut poly = Vec::new();
    for j in 0..64 {
        poly.push(ellipse(43.0 * scale, 27.0 * scale, j, 64));
    }
    m.prism(Mat::Earth, &poly, -0.2, 0.05);
    z + 13.0 * scale
}

pub fn aqueduct(m: &mut Model, spans: usize) -> f64 {
    let n = if spans < 4 { 4 } else { spans };
    let w = 24.0;
    let l = n as f64 * w;
    let (a, b) = (p2(-l / 2.0, 0.0), p2(l / 2.0, 0.0));
    let lower = row(l, n, 19.0, 0.0, 20.0, Top::Round, Fill::Void);
    m.wall(Kind::Bridge, Mat::Limestone, a, b, 0.0, 22.0, 6.4, &lower);
    m.wall(Kind::Bridge, Mat::Limestone, a, b, 22.0, 20.0, 4.6, &row(l, n, 19.0, 0.0, 17.8, Top::Round, Fill::Void));
    m.wall(Kind::Bridge, Mat::Limestone, a, b, 42.0, 7.4, 3.1, &row(l, n * 4, 4.6, 0.0, 6.2, Top::Round, Fill::Void));
    let line = along(a, b);
    m.el(Kind::Ornament, "courses");
    for (z, t) in [(21.4, 3.6), (41.4, 2.7), (49.0, 1.9)] {
        for s in [-1.0, 1.0] {
            let (v0, v1) = if s < 0.0 { (-t, -t + 0.6) } else { (t - 0.6, t) };
            m.block(Mat::Limestone, &line, 0.0, l, v0, v1, z, z + 0.7);
        }
    }
    m.el(Kind::Bridge, "water channel");
    m.block(Mat::Limestone, &line, 0.0, l, -1.55, -0.7, 49.4, 51.2);
    m.block(Mat::Limestone, &line, 0.0, l, 0.7, 1.55, 49.4, 51.2);
    m.block(Mat::Water, &line, 0.0, l, -0.7, 0.7, 49.4, 50.4);
    m.el(Kind::Terrain, "river");
    m.cube(Mat::Water, -l * 0.35, -60.0, -0.1, l * 0.35, 60.0, 0.03);
    51.2
}

fn pointed_vault(m: &mut Model, x0: f64, y0: f64, x1: f64, y1: f64, z: f64) {
    // A quadripartite vault: at each point the higher of two pointed barrels.
    m.el(Kind::Vault, "ribbed vault");
    let (w, d) = (x1 - x0, y1 - y0);
    let n = 14;
    let peak = arch_rise(Top::Pointed, w) * 0.82;
    let mut g = Vec::new();
    for i in 0..n + 1 {
        let mut line = Vec::new();
        for j in 0..n + 1 {
            let (s, t) = (j as f64 / n as f64 * 2.0 - 1.0, i as f64 / n as f64 * 2.0 - 1.0);
            let a = arch_at(Top::Pointed, 1.0, s) / 0.8660254 * peak;
            let b = arch_at(Top::Pointed, 1.0, t) / 0.8660254 * peak * 0.96;
            line.push(p3(lerp(x0, x1, (s + 1.0) / 2.0), lerp(y0, y1, (t + 1.0) / 2.0), z + max(a, b)));
        }
        g.push(line);
    }
    m.grid(Mat::Limestone, &g, false, 0);
    m.el(Kind::Beam, "ribs");
    for i in 0..n {
        for flip in [false, true] {
            let q = |k: usize| {
                let j = if flip { n - k } else { k };
                add(g[k][j], p3(0.0, 0.0, -0.06))
            };
            m.bar(Mat::Stone, q(i), q(i + 1), 0.28, 0.24);
        }
        m.bar(Mat::Stone, add(g[0][i], p3(0.0, 0.0, -0.08)), add(g[0][i + 1], p3(0.0, 0.0, -0.08)), 0.4, 0.3);
    }
    let _ = d;
}

fn spire(m: &mut Model, x: f64, y: f64, z: f64, r: f64, h: f64, mat: Mat) {
    m.el(Kind::Ornament, "spire");
    m.lathe(mat, x, y, &[(r, z), (r * 0.5, z + h * 0.48), (0.0, z + h)], 8, PI / 8.0, TAU + PI / 8.0, 0);
}

pub fn cathedral(m: &mut Model, bays: usize) -> f64 {
    let stone = Mat::Limestone;
    let bays = if bays < 4 { 4 } else { bays };
    let nw = 13.0;
    let aw = 7.0;
    let bay = 7.2;
    let vault = nw * 3.0;
    let spring = vault - arch_rise(Top::Pointed, nw) * 0.82;
    let aisle = 17.0;
    let ly = bays as f64 * bay;
    let half = nw / 2.0;
    let out = half + aw;
    let tb = 2;
    let choir = 3;
    let total = ly + tb as f64 * bay + choir as f64 * bay;
    let y0 = -total / 2.0;
    let all = bays + tb + choir;
    m.fact("Nave", format!("{} m wide, {} m high", nw, vault));
    m.el(Kind::Slab, "floor");
    m.cube(Mat::FloorStone, -out - 1.0, y0 - 2.0, -0.3, out + 1.0, y0 + total + half, 0.0);
    for i in 0..all {
        let (a, b) = (y0 + i as f64 * bay, y0 + (i + 1) as f64 * bay);
        let crossing = i >= bays && i < bays + tb;
        pointed_vault(m, -half, a, half, b, spring);
        for s in [-1.0, 1.0] {
            // The nave wall: arcade, triforium and clerestory.
            let x = s * half;
            let (p, q) = if s > 0.0 { (p2(x, a), p2(x, b)) } else { (p2(x, b), p2(x, a)) };
            if !crossing {
                let mut arcade = [Open { u: bay / 2.0, w: bay * 0.74, sill: 0.0, head: 14.5, top: Top::Pointed, fill: Fill::Void }];
                m.wall(Kind::Wall, stone, p, q, 0.0, 17.5, 1.3, &arcade);
                arcade[0].w = bay * 0.74;
                m.archivolt(Mat::Stone, p, q, 0.0, &arcade[0], -0.75, 0.75, 0.3);
                m.wall(Kind::Wall, stone, p, q, 17.5, 4.5, 0.9, &row(bay, 4, 1.05, 0.5, 3.7, Top::Pointed, Fill::Void));
                m.wall(Kind::Wall, stone, p, q, 22.0, vault - 22.0 + 1.0, 0.8, &[Open {
                    u: bay / 2.0, w: bay * 0.62, sill: 0.8, head: vault - 23.0, top: Top::Pointed, fill: Fill::Window(4, 5),
                }]);
                // The aisle and its window.
                let xo = s * out;
                let (p, q) = if s > 0.0 { (p2(xo, a), p2(xo, b)) } else { (p2(xo, b), p2(xo, a)) };
                m.wall(Kind::Wall, stone, p, q, 0.0, aisle, 1.0, &[Open {
                    u: bay / 2.0, w: bay * 0.52, sill: 3.0, head: 13.5, top: Top::Pointed, fill: Fill::Window(4, 4),
                }]);
                let (v0, v1) = if s > 0.0 { (half, out) } else { (-out, -half) };
                pointed_vault(m, v0, a, v1, b, 9.6);
                m.el(Kind::Roof, "aisle roof");
                m.quad(Mat::Slate, p3(xo * 1.03, a, aisle), p3(xo * 1.03, b, aisle), p3(x, b, 21.6), p3(x, a, 21.6));
            }
            // Clustered pier.
            m.el(Kind::Column, "pier");
            m.drum(stone, x, a, 0.95, 0.0, 9.0, 16);
            for k in 0..4 {
                let e = k as f64 * PI / 2.0;
                m.drum(Mat::Stone, x + 0.95 * cos(e), a + 0.95 * sin(e), 0.24, 0.0, if k == if s > 0.0 { 2 } else { 0 } { spring } else { 9.0 }, 8);
            }
            m.drum(Mat::Stone, x, a, 1.3, 8.6, 9.4, 16);
            // Buttress, flyer and pinnacle.
            let far = s * (out + if crossing { 6.5 } else { 2.6 });
            if !crossing || i == bays {
                m.el(Kind::Column, "buttress");
                let bx = s * (out + 2.2);
                m.cube(stone, min(s * out, bx + s * 1.0), a - 0.8, 0.0, max(s * out, bx + s * 1.0), a + 0.8, 12.0);
                m.cube(stone, bx - 1.0, a - 0.7, 12.0, bx + 1.0, a + 0.7, 27.0);
                spire(m, bx, a, 27.0, 1.0, 7.5, stone);
                m.el(Kind::Beam, "flying buttress");
                for lift in [0.0, 7.0] {
                    let n = 8;
                    for k in 0..n {
                        let at = |t: f64| {
                            let u = 1.0 - (1.0 - t) * (1.0 - t);
                            p3(lerp(bx, x, t), a, lerp(18.0, 26.5, u * 0.55 + t * 0.45) + lift)
                        };
                        m.bar(stone, at(k as f64 / n as f64), at((k + 1) as f64 / n as f64), 0.7, 0.9);
                    }
                    m.bar(stone, p3(bx, a, 21.0 + lift), p3(x, a, 28.8 + lift), 0.6, 0.5);
                }
            }
            let _ = far;
        }
    }
    // High roof.
    let f = turned(m, 0.0, 0.0, 1);
    let mut top = m.gable(Mat::Slate, stone, y0 + 1.0, -half - 0.4, y0 + total, half + 0.4, vault + 1.0, 1.65, 0.4, 0.3);
    m.frame = f;
    // Transept.
    let ty = y0 + ly;
    let td = tb as f64 * bay;
    let tx = out + 9.0;
    for s in [-1.0, 1.0] {
        let (p, q) = if s > 0.0 { (p2(half, ty), p2(tx, ty)) } else { (p2(-tx, ty), p2(-half, ty)) };
        let tl = tx - half;
        let lancets = row(tl, 2, 3.2, 20.0, 36.0, Top::Pointed, Fill::Window(3, 5));
        m.wall(Kind::Wall, stone, p, q, 0.0, vault + 1.0, 1.1, &lancets);
        let (p, q) = if s > 0.0 { (p2(tx, ty + td), p2(half, ty + td)) } else { (p2(-half, ty + td), p2(-tx, ty + td)) };
        m.wall(Kind::Wall, stone, p, q, 0.0, vault + 1.0, 1.1, &lancets);
        let (p, q) = if s > 0.0 { (p2(tx, ty), p2(tx, ty + td)) } else { (p2(-tx, ty + td), p2(-tx, ty)) };
        m.wall(Kind::Wall, stone, p, q, 0.0, 20.0, 1.2, &[Open { u: td / 2.0, w: 5.0, sill: 0.0, head: 10.5, top: Top::Pointed, fill: Fill::Door }]);
        rose(m, p, q, 20.0, vault + 1.0 - 20.0, td, 5.8, stone);
        pointed_vault(m, min(s * half, s * tx), ty, max(s * half, s * tx), ty + td, spring);
        for yy in [ty, ty + td] {
            m.el(Kind::Column, "corner buttress");
            m.cube(stone, s * tx - 1.4, yy - 1.4, 0.0, s * tx + 1.4, yy + 1.4, vault + 2.0);
            spire(m, s * tx, yy, vault + 2.0, 1.7, 12.0, stone);
        }
    }
    top = max(top, m.gable(Mat::Slate, stone, -tx, ty, tx, ty + td, vault + 1.0, 1.5, 0.4, 0.3));
    // The fleche over the crossing.
    m.el(Kind::Ornament, "fleche");
    m.lathe(Mat::Slate, 0.0, ty + td / 2.0, &[(2.0, top - 3.0), (1.6, top + 6.0), (2.0, top + 6.5), (0.0, top + 30.0)], 8, 0.0, TAU, 0);
    // The apse, with radiating windows.
    let ay = y0 + total;
    let k = 7;
    for ring in 0..2 {
        let (r, h, sill, head) = if ring == 0 { (half, vault + 1.0, 23.0, vault - 1.0) } else { (out, aisle, 3.0, 13.5) };
        for i in 0..k {
            let (a, b) = (i as f64 / k as f64 * PI, (i + 1) as f64 / k as f64 * PI);
            let (p, q) = (p2(r * cos(a), ay + r * sin(a)), p2(r * cos(b), ay + r * sin(b)));
            let l = dist2(p, q);
            let mut o = vec![Open { u: l / 2.0, w: l * 0.56, sill, head, top: Top::Pointed, fill: Fill::Window(2, 4) }];
            if ring == 0 {
                o[0].w = l * 0.6;
            }
            m.wall(Kind::Wall, stone, p, q, if ring == 0 { 16.0 } else { 0.0 }, if ring == 0 { h - 16.0 } else { h }, 0.9,
                &[Open { sill: if ring == 0 { sill - 16.0 } else { sill }, head: if ring == 0 { head - 16.0 } else { head }, ..o[0] }]);
            if ring == 0 {
                m.el(Kind::Column, "apse column");
                m.drum(stone, p.x, p.y, 0.7, 0.0, 16.0, 14);
            } else {
                m.el(Kind::Column, "buttress");
                m.bar(stone, p3(p.x * 1.08, ay + (p.y - ay) * 1.08, 0.0), p3(p.x * 1.08, ay + (p.y - ay) * 1.08, 25.0), 1.3, 1.8);
                spire(m, p.x * 1.08, ay + (p.y - ay) * 1.08, 25.0, 0.95, 6.5, stone);
                m.el(Kind::Beam, "flying buttress");
                m.bar(stone, p3(p.x * 1.05, ay + (p.y - ay) * 1.05, 21.0), p3(p.x * 0.5, ay + (p.y - ay) * 0.5, 30.0), 0.6, 0.9);
            }
        }
    }
    m.el(Kind::Roof, "apse roof");
    m.lathe(Mat::Slate, 0.0, ay, &[(half + 0.8, vault + 1.0), (0.0, vault + 1.0 + (half + 0.4) * 1.65)], k, 0.0, PI, 0);
    m.lathe(Mat::Slate, 0.0, ay, &[(out + 0.6, aisle), (half, 21.6)], k, 0.0, PI, 0);
    // West front: two towers, three doors and a rose.
    let tw = aw + 2.6;
    for s in [-1.0, 1.0] {
        let cx = s * (half + tw / 2.0 - 0.8);
        let r = [cx - tw / 2.0, y0 - tw * 0.75, cx + tw / 2.0, y0 + tw * 0.25];
        let mut z = 0.0;
        for (i, h) in [17.5, 14.5, 12.0, 15.0].iter().enumerate() {
            m.storey = i as i32;
            let two = row(tw, 2, 2.2, 1.6, h - 1.6, Top::Pointed, Fill::Window(2, 5));
            let one = [Open { u: tw / 2.0, w: 4.4, sill: 0.0, head: 9.6, top: Top::Pointed, fill: Fill::Door }];
            room(m, stone, r, z, *h, 1.3, [if i == 0 { &one } else { &two }, &two, &[], &two]);
            if i == 0 {
                for q in 0..4 {
                    let e = Open { w: 4.4 + q as f64 * 0.7, head: 9.6 + q as f64 * 0.6, ..one[0] };
                    m.archivolt(Mat::Stone, p2(r[0], r[1]), p2(r[2], r[1]), 0.0, &e, 0.6 + q as f64 * 0.22, 0.95 + q as f64 * 0.22, 0.32);
                }
            }
            m.el(Kind::Ornament, "string course");
            m.cube(Mat::Stone, r[0] - 0.7, r[1] - 0.7, z + h - 0.5, r[2] + 0.7, r[3] + 0.7, z + h);
            z += h;
        }
        m.storey = 0;
        for (x, y) in [(r[0], r[1]), (r[2], r[1]), (r[0], r[3]), (r[2], r[3])] {
            m.el(Kind::Column, "tower buttress");
            m.cube(stone, x - 1.0, y - 1.0, 0.0, x + 1.0, y + 1.0, z + 1.0);
            spire(m, x, y, z + 1.0, 1.2, 9.0, stone);
        }
        spire(m, cx, (r[1] + r[3]) / 2.0, z, tw * 0.46, 34.0, Mat::Slate);
        top = max(top, z + 34.0);
    }
    let (p, q) = (p2(-half, y0 - 3.4), p2(half, y0 - 3.4));
    let main = Open { u: half, w: 6.0, sill: 0.0, head: 13.0, top: Top::Pointed, fill: Fill::Door };
    m.wall(Kind::Wall, stone, p, q, 0.0, 18.0, 1.4, &[main]);
    for k in 0..5 {
        let e = Open { w: 6.0 + k as f64 * 0.8, head: 13.0 + k as f64 * 0.7, ..main };
        m.archivolt(Mat::Stone, p, q, 0.0, &e, 0.6 + k as f64 * 0.25, 1.0 + k as f64 * 0.25, 0.36);
    }
    rose(m, p, q, 18.0, vault - 13.0, nw, 5.2, stone);
    m.wall(Kind::Wall, stone, p, q, vault + 5.0, 4.0, 1.0, &row(nw, 7, 1.1, 0.4, 3.4, Top::Pointed, Fill::Void));
    m.steps(Mat::Stone, -half - tw, half + tw, y0 - 9.0, -0.9, 0.9, 0.4, 5);
    top
}

/// A wall with a round traceried window in the middle.
fn rose(m: &mut Model, a: V2, b: V2, z: f64, h: f64, l: f64, r: f64, mat: Mat) {
    let line = along(a, b);
    m.el(Kind::Wall, "rose wall");
    let c = z + h * 0.5;
    let n = 24;
    let t = 0.55;
    m.block(mat, &line, 0.0, l / 2.0 - r, -t, t, z, z + h);
    m.block(mat, &line, l / 2.0 + r, l, -t, t, z, z + h);
    for i in 0..n {
        let (s0, s1) = (i as f64 / n as f64 * 2.0 - 1.0, (i + 1) as f64 / n as f64 * 2.0 - 1.0);
        let (u0, u1) = (l / 2.0 + s0 * r, l / 2.0 + s1 * r);
        let (e0, e1) = (r * root(1.0 - s0 * s0), r * root(1.0 - s1 * s1));
        m.hexa(mat, [
            line.at(u0, t, c + e0), line.at(u1, t, c + e1), line.at(u1, -t, c + e1), line.at(u0, -t, c + e0),
            line.at(u0, t, z + h), line.at(u1, t, z + h), line.at(u1, -t, z + h), line.at(u0, -t, z + h),
        ]);
        m.hexa(mat, [
            line.at(u0, t, z), line.at(u1, t, z), line.at(u1, -t, z), line.at(u0, -t, z),
            line.at(u0, t, c - e0), line.at(u1, t, c - e1), line.at(u1, -t, c - e1), line.at(u0, -t, c - e0),
        ]);
    }
    m.el(Kind::Window, "rose window");
    let at = |a: f64, q: f64, v: f64| line.at(l / 2.0 + q * cos(a), v, c + q * sin(a));
    for i in 0..24 {
        let (e, f) = (i as f64 / 24.0 * TAU, (i + 1) as f64 / 24.0 * TAU);
        m.tri(Mat::Glass, at(0.0, 0.0, 0.0), at(e, r, 0.0), at(f, r, 0.0));
        for q in [r * 0.98, r * 0.62, r * 0.24] {
            m.bar(Mat::Stone, at(e, q, 0.1), at(f, q, 0.1), 0.22, 0.22);
        }
        if i % 2 == 0 {
            m.bar(Mat::Stone, at(e, r * 0.24, 0.1), at(e, r, 0.1), 0.17, 0.17);
        } else {
            m.bar(Mat::Stone, at(e, r * 0.62, 0.1), at(e, r, 0.1), 0.12, 0.12);
        }
    }
}

/// A small basilica with an apse and a bell tower.
pub fn church(m: &mut Model, mat: Mat, roof: Mat, w: f64, l: f64, pointed: bool) -> f64 {
    let top = if pointed { Top::Pointed } else { Top::Round };
    let h = w * 0.85;
    let (y0, y1) = (-l / 2.0, l / 2.0);
    let n = max(2.0, (l / 4.0).floor()) as usize;
    let side = row(l, n, 1.1, h * 0.35, h * 0.35 + 3.0, top, Fill::Window(2, 3));
    let west = [Open { u: w / 2.0, w: 1.9, sill: 0.0, head: 3.6, top, fill: Fill::Door }];
    room(m, mat, [-w / 2.0, y0, w / 2.0, y1], 0.0, h, 0.7, [&west, &side, &[], &side]);
    m.archivolt(Mat::Stone, p2(-w / 2.0, y0), p2(w / 2.0, y0), 0.0, &west[0], 0.35, 0.55, 0.35);
    let f = turned(m, 0.0, 0.0, 1);
    m.gable(roof, mat, y0, -w / 2.0, y1, w / 2.0, h, 1.05, 0.4, 0.22);
    m.frame = f;
    m.el(Kind::Wall, "apse");
    m.tube(mat, 0.0, y1, w * 0.32, w * 0.36, 0.0, h * 0.72, 16, 0.0, PI);
    m.el(Kind::Roof, "apse roof");
    m.lathe(roof, 0.0, y1, &[(w * 0.4, h * 0.7), (0.0, h * 0.72 + w * 0.3)], 16, 0.0, PI, 2);
    let tw = w * 0.52;
    let cx = w / 2.0 + tw * 0.42;
    let th = h * 2.0;
    let r = [cx - tw / 2.0, y0 + 0.5, cx + tw / 2.0, y0 + 0.5 + tw];
    let bell = row(tw, 2, tw * 0.24, th * 0.78, th * 0.93, top, Fill::Void);
    room(m, mat, r, 0.0, th, 0.6, [&bell, &bell, &bell, &bell]);
    m.el(Kind::Ornament, "string course");
    for k in [0.36, 0.72, 0.985] {
        m.cube(Mat::Stone, r[0] - 0.42, r[1] - 0.42, th * k, r[2] + 0.42, r[3] + 0.42, th * k + 0.25);
    }
    let zt = m.hip(roof, r[0], r[1], r[2], r[3], th + 0.25, if pointed { 3.4 } else { 1.1 }, 0.35);
    m.el(Kind::Ornament, "cross");
    let cy = (r[1] + r[3]) / 2.0;
    m.cube(Mat::Gold, cx - 0.05, cy - 0.05, zt - 0.2, cx + 0.05, cy + 0.05, zt + 1.5);
    m.cube(Mat::Gold, cx - 0.45, cy - 0.05, zt + 0.9, cx + 0.45, cy + 0.05, zt + 1.0);
    m.el(Kind::Slab, "floor");
    m.cube(Mat::FloorStone, -w / 2.0, y0, -0.2, w / 2.0, y1, 0.02);
    zt + 1.5
}

/// A dome over a square on half domes. With minarets it is an imperial mosque.
pub fn domed(m: &mut Model, minarets: usize) -> f64 {
    let mosque = minarets > 0;
    let mat = if mosque { Mat::Limestone } else { Mat::Brick };
    let lead = if mosque { Mat::Slate } else { Mat::ClayTile };
    let r = 13.0;
    let half = 26.0;
    let h = 17.0;
    let top = if mosque { Top::Pointed } else { Top::Round };
    let lower = row(half * 2.0, 9, 2.2, 2.0, 7.5, top, Fill::Window(2, 3));
    let mut south = row(half * 2.0, 9, 2.2, 2.0, 7.5, top, Fill::Window(2, 3));
    south[4] = Open { u: half, w: 4.0, sill: 0.0, head: 8.5, top, fill: Fill::Door };
    room(m, mat, [-half, -half, half, half], 0.0, 9.5, 1.4, [&south, &lower, &lower, &lower]);
    let upper = row(half * 2.0 - 6.0, 9, 1.7, 1.2, 5.4, top, Fill::Window(2, 2));
    room(m, mat, [-half + 3.0, -half + 3.0, half - 3.0, half - 3.0], 9.5, h - 9.5, 1.2, [&upper, &upper, &upper, &upper]);
    m.el(Kind::Roof, "terrace");
    m.cube(lead, -half - 0.4, -half - 0.4, 9.2, half + 0.4, half + 0.4, 9.7);
    m.cube(lead, -half + 2.7, -half + 2.7, h, half - 2.7, half - 2.7, h + 0.4);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.el(Kind::Column, "great pier");
        m.drum(Mat::Marble, x * r * 1.02, y * r * 1.02, 2.3, 0.0, h, 20);
        m.drum(mat, x * r * 1.05, y * r * 1.05, 2.6, h, h + 9.5, 8);
        m.dome(lead, x * r * 1.05, y * r * 1.05, h + 9.5, 2.7, 0.0, 16);
        m.dome(lead, x * (half - 8.0), y * (half - 8.0), h + 0.3, 4.6, 0.0, 24);
    }
    // Half domes on the four sides, and the main drum.
    for k in 0..4 {
        let a = k as f64 * PI / 2.0;
        m.el(Kind::Vault, "half dome");
        let mut prof = Vec::new();
        for i in 0..11 {
            let e = i as f64 / 10.0 * PI / 2.0;
            prof.push((r * 0.92 * cos(e), h + 0.4 + r * 0.72 * sin(e)));
        }
        m.lathe(lead, r * 0.98 * cos(a), r * 0.98 * sin(a), &prof, 24, a - PI / 2.0, a + PI / 2.0, 1);
    }
    let zd = h + 9.5;
    let n = 24;
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
        let (p, q) = (p2((r + 0.6) * cos(a), (r + 0.6) * sin(a)), p2((r + 0.6) * cos(b), (r + 0.6) * sin(b)));
        let l = dist2(p, q);
        m.wall(Kind::Wall, mat, p, q, zd, 5.0, 0.9, &[Open { u: l / 2.0, w: l * 0.5, sill: 0.9, head: 4.2, top: Top::Round, fill: Fill::Window(2, 2) }]);
        m.el(Kind::Ornament, "drum buttress");
        m.bar(mat, p3(p.x * 1.05, p.y * 1.05, zd), p3(p.x * 1.05, p.y * 1.05, zd + 5.3), 0.8, 1.0);
    }
    m.el(Kind::Vault, "square to round");
    m.cube(mat, -r - 0.8, -r - 0.8, h + 0.4, r + 0.8, r + 0.8, h + 0.9);
    m.lathe(mat, 0.0, 0.0, &[(r * 1.38, h + 0.4), (r * 1.1, zd)], 8, PI / 8.0, TAU + PI / 8.0, 0);
    let zt = m.dome(lead, 0.0, 0.0, zd + 5.0, r + 0.9, if mosque { 0.12 } else { 0.0 }, 48);
    m.el(Kind::Ornament, "finial");
    m.lathe(Mat::Gold, 0.0, 0.0, &[(0.4, zt - 0.3), (0.7, zt + 0.6), (0.2, zt + 1.2), (0.45, zt + 1.8), (0.0, zt + 3.6)], 12, 0.0, TAU, 1);
    let mut best = zt + 3.6;
    for i in 0..minarets {
        let (x, y) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
        let (x, y) = (x * (half + 3.0), y * (half + 3.0));
        m.el(Kind::Column, "minaret");
        let t = 58.0;
        m.cube(Mat::Limestone, x - 2.4, y - 2.4, 0.0, x + 2.4, y + 2.4, 10.0);
        m.lathe(Mat::Limestone, x, y, &[(2.4, 10.0), (1.7, 13.0), (1.6, t * 0.55), (1.35, t * 0.56), (1.3, t * 0.75), (1.05, t * 0.76), (1.0, t * 0.88)], 16, 0.0, TAU, 2);
        for z in [t * 0.4, t * 0.55, t * 0.75] {
            m.lathe(Mat::Marble, x, y, &[(1.6, z - 1.6), (2.8, z), (2.8, z + 1.07), (2.65, z + 1.07), (2.65, z)], 16, 0.0, TAU, 2);
        }
        m.lathe(Mat::Slate, x, y, &[(1.25, t * 0.88), (0.0, t * 1.08)], 16, 0.0, TAU, 2);
        m.lathe(Mat::Gold, x, y, &[(0.15, t * 1.07), (0.3, t * 1.09), (0.0, t * 1.13)], 8, 0.0, TAU, 1);
        best = max(best, t * 1.13);
    }
    if mosque {
        // The forecourt, with a domed arcade on three sides and a fountain.
        let (cw, cd) = (half, 40.0);
        let yb = -half - cd;
        for (a, b) in [(p2(-cw, yb), p2(cw, yb)), (p2(cw, yb), p2(cw, -half)), (p2(-cw, -half), p2(-cw, yb))] {
            let l = dist2(a, b);
            let mut o = row(l, (l / 5.2) as usize, 1.6, 1.4, 5.0, top, Fill::Window(2, 3));
            if a.y == yb && b.y == yb {
                let mid = o.len() / 2;
                o[mid] = Open { u: o[mid].u, w: 3.4, sill: 0.0, head: 7.0, top, fill: Fill::Door };
            }
            m.wall(Kind::Wall, mat, a, b, 0.0, 9.0, 1.0, &o);
            let ln = along(a, b);
            let k = (l / 5.2) as usize;
            let inner = (ln.flat(0.0, -5.2), ln.flat(l, -5.2));
            m.wall(Kind::Wall, Mat::Marble, inner.0, inner.1, 0.0, 8.6, 0.6, &row(l, k, l / k as f64 * 0.8, 0.0, 7.2, top, Fill::Void));
            m.el(Kind::Slab, "arcade roof");
            m.block(lead, &ln, 0.0, l, -5.4, 0.3, 8.6, 9.0);
            for i in 0..k {
                let c = ln.flat((i as f64 + 0.5) * l / k as f64, -2.6);
                m.dome(lead, c.x, c.y, 9.0, 2.2, 0.0, 16);
            }
        }
        m.el(Kind::Slab, "court");
        m.cube(Mat::Marble, -cw, yb, -0.2, cw, -half, 0.04);
        let fy = -half - cd / 2.0;
        m.el(Kind::Ornament, "fountain");
        m.lathe(Mat::Marble, 0.0, fy, &[(3.0, 0.0), (3.0, 1.1), (2.7, 1.1), (2.7, 0.8), (0.0, 0.8)], 8, 0.0, TAU, 0);
        for i in 0..8 {
            let a = i as f64 / 8.0 * TAU;
            m.column(Mat::Marble, 3.8 * cos(a), fy + 3.8 * sin(a), 0.0, 4.2, 0.36, 0);
        }
        m.dome(lead, 0.0, fy, 4.3, 4.4, 0.1, 24);
    }
    m.el(Kind::Slab, "floor");
    m.cube(Mat::FloorStone, -half, -half, -0.25, half, half, 0.03);
    best
}

/// A cube with a temple front on each side and a dome in the middle.
pub fn palladian(m: &mut Model) -> f64 {
    let w = 24.0;
    let base = 3.2;
    let (h1, h2) = (6.4, 4.0);
    let r = [-w / 2.0, -w / 2.0, w / 2.0, w / 2.0];
    m.el(Kind::Footing, "basement");
    m.cube(Mat::Stone, r[0] - 0.3, r[1] - 0.3, 0.0, r[2] + 0.3, r[3] + 0.3, base);
    let mut o = row(w, 5, 1.25, 1.0, 3.6, Top::Flat, Fill::Window(2, 3));
    o[2] = Open { u: w / 2.0, w: 1.9, sill: 0.0, head: 3.9, top: Top::Flat, fill: Fill::Door };
    room(m, Mat::Plaster, r, base, h1, 0.7, [&o, &o, &o, &o]);
    m.storey = 1;
    let u = row(w, 5, 1.1, 1.2, 2.5, Top::Flat, Fill::Window(2, 2));
    room(m, Mat::Plaster, r, base + h1, h2, 0.6, [&u, &u, &u, &u]);
    let z = base + h1 + h2;
    m.el(Kind::Ornament, "cornice");
    m.cube(Mat::Limestone, r[0] - 0.9, r[1] - 0.9, z - 0.1, r[2] + 0.9, r[3] + 0.9, z + 0.35);
    m.hip(Mat::ClayTile, r[0], r[1], r[2], r[3], z + 0.35, 0.42, 0.9);
    let rd = 5.6;
    m.el(Kind::Wall, "drum");
    m.lathe(Mat::Plaster, 0.0, 0.0, &[(rd + 0.3, z), (rd + 0.3, z + 4.6), (rd + 0.7, z + 4.7), (rd + 0.7, z + 5.1)], 40, 0.0, TAU, 2);
    m.el(Kind::Roof, "dome");
    let zt = z + 5.1;
    m.lathe(Mat::ClayTile, 0.0, 0.0, &[(rd + 0.7, zt), (rd, zt + 0.6), (rd, zt + 0.61), (rd * 0.82, zt + 1.7), (rd * 0.5, zt + 2.6), (0.9, zt + 3.1)], 40, 0.0, TAU, 2);
    m.lathe(Mat::Limestone, 0.0, 0.0, &[(0.9, zt + 3.1), (0.8, zt + 4.0), (0.0, zt + 5.0)], 16, 0.0, TAU, 2);
    m.storey = 0;
    m.el(Kind::Wall, "round hall");
    for k in 0..4 {
        let a = k as f64 * PI / 2.0 + 0.2;
        m.tube(Mat::Partition, 0.0, 0.0, rd, rd + 0.4, base, z, 12, a, a + PI / 2.0 - 0.4);
    }
    for k in 0..4 {
        let f = turned(m, 0.0, 0.0, k);
        let (d, hc) = (0.72, 6.4);
        let y = -w / 2.0 - 4.2;
        let x0 = -5.6;
        m.el(Kind::Slab, "loggia");
        m.cube(Mat::Stone, x0 - 0.9, y - 0.7, 0.0, -x0 + 0.9, -w / 2.0 - 0.3, base);
        for i in 0..6 {
            m.column(Mat::Limestone, x0 + i as f64 * 2.24, y, base, hc, d, 2);
        }
        let top = m.entablature(Mat::Limestone, x0 - 0.4, y - 0.4, -x0 + 0.4, -w / 2.0 - 0.3, base + hc, 1.5, 0.7, true);
        let g = turned(m, 0.0, 0.0, 1);
        m.gable(Mat::ClayTile, Mat::Limestone, y - 0.9, x0 - 0.9, -w / 2.0 + 3.0, -x0 + 0.9, top, 0.42, 0.2, 0.2);
        m.frame = g;
        m.steps(Mat::Stone, -4.4, 4.4, y - 0.7, 0.0, base, 0.34, 19);
        for s in [-1.0, 1.0] {
            m.el(Kind::Wall, "stair wing");
            m.cube(Mat::Stone, s * 5.1 - 0.6, y - 0.7 - 6.4, 0.0, s * 5.1 + 0.6, y - 0.7, base);
        }
        m.frame = f;
    }
    zt + 5.0
}

pub fn castle(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    let n = 7;
    let mut p = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU - PI / 2.0 - PI / n as f64;
        let r = size * rng.range(0.86, 1.1);
        p.push(p2(r * cos(a), r * sin(a) * 0.86));
    }
    let h = 10.0;
    let mat = Mat::Stone;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let gate = i == 0;
        let l = dist2(a, b);
        let mut o = Vec::new();
        if gate {
            o.push(Open { u: l / 2.0, w: 3.6, sill: 0.0, head: 5.4, top: Top::Pointed, fill: Fill::Void });
        }
        m.wall(Kind::Wall, mat, a, b, 0.0, h, 2.2, &o);
        merlons(m, mat, a, b, h, 1.05, 0.5);
        if gate {
            let c = along(a, b);
            for s in [-1.0, 1.0] {
                let q = c.flat(l / 2.0 + s * 4.6, 1.2);
                round_tower(m, mat, q.x, q.y, 2.7, h + 4.5, false);
            }
            m.el(Kind::Door, "portcullis");
            for k in 0..9 {
                let u = l / 2.0 - 1.7 + k as f64 * 0.425;
                m.block(Mat::Steel, &c, u - 0.04, u + 0.04, 0.5, 0.58, 2.6, 5.4);
            }
            m.el(Kind::Wall, "gatehouse");
            m.block(mat, &c, l / 2.0 - 3.6, l / 2.0 + 3.6, -3.2, 1.5, h, h + 3.2);
            m.el(Kind::Bridge, "drawbridge");
            m.block(Mat::DarkTimber, &c, l / 2.0 - 1.9, l / 2.0 + 1.9, 1.2, 13.0, -0.05, 0.16);
        }
        round_tower(m, mat, a.x, a.y, 4.0, h + 6.0, i % 2 == 1);
    }
    // The keep.
    let k = size * 0.2;
    let kh = 25.0;
    let (kx, ky) = (0.0, size * 0.3);
    let r = [kx - k, ky - k * 0.85, kx + k, ky + k * 0.85];
    for f in 0..4 {
        m.storey = f as i32;
        let z = f as f64 * kh / 4.0;
        let win = row(k * 2.0, 3, 0.9, 2.2, 4.6, Top::Round, Fill::Window(2, 2));
        let mut front = win.clone();
        if f == 0 {
            front[1] = Open { u: k, w: 1.7, sill: 0.0, head: 3.2, top: Top::Round, fill: Fill::Door };
        }
        room(m, Mat::Limestone, r, z, kh / 4.0, 2.0, [&front, &win, &win, &win]);
        m.el(Kind::Slab, "floor");
        m.cube(Mat::Timber, r[0], r[1], z - 0.3, r[2], r[3], z);
    }
    m.el(Kind::Roof, "keep roof");
    m.cube(mat, r[0] - 1.2, r[1] - 1.2, kh - 0.3, r[2] + 1.2, r[3] + 1.2, kh + 0.2);
    let c = [p2(r[0] - 1.0, r[1] - 1.0), p2(r[2] + 1.0, r[1] - 1.0), p2(r[2] + 1.0, r[3] + 1.0), p2(r[0] - 1.0, r[3] + 1.0)];
    for i in 0..4 {
        merlons(m, mat, c[i], c[(i + 1) % 4], kh + 0.2, 0.2, 0.45);
        round_tower(m, mat, c[i].x, c[i].y, 1.9, kh + 5.0, i == 0 || i == 2);
    }
    m.storey = 0;
    // The hall and stables in the ward.
    let hall = [-size * 0.62, -size * 0.18, -size * 0.36, size * 0.3];
    let win = row(hall[3] - hall[1], 5, 1.2, 1.6, 4.6, Top::Pointed, Fill::Window(2, 3));
    room(m, mat, hall, 0.0, 6.0, 0.9, [&[], &win, &[], &win]);
    let f = turned(m, 0.0, 0.0, 1);
    m.gable(Mat::Slate, mat, hall[1], -hall[2], hall[3], -hall[0], 6.0, 1.2, 0.4, 0.2);
    m.frame = f;
    m.el(Kind::Ornament, "well");
    m.tube(mat, size * 0.25, -size * 0.2, 0.9, 1.3, 0.0, 1.07, 16, 0.0, TAU);
    // The moat.
    m.el(Kind::Terrain, "moat");
    m.tube(Mat::Water, 0.0, 0.0, size * 1.22, size * 1.45, -0.4, 0.02, 48, 0.0, TAU);
    kh + 5.0
}

pub fn merlons(m: &mut Model, mat: Mat, a: V2, b: V2, z: f64, out: f64, t: f64) {
    let l = along(a, b);
    m.el(Kind::Ornament, "battlement");
    m.block(mat, &l, 0.0, l.l, out - t, out, z, z + 0.9);
    let n = (l.l / 2.1) as usize;
    for i in 0..n {
        let u = (i as f64 + 0.5) * l.l / n as f64;
        m.block(mat, &l, u - 0.6, u + 0.6, out - t, out, z + 0.9, z + 1.9);
    }
}

pub fn round_tower(m: &mut Model, mat: Mat, x: f64, y: f64, r: f64, h: f64, cone: bool) {
    m.el(Kind::Wall, "round tower");
    m.lathe(mat, x, y, &[(r * 1.18, 0.0), (r, 2.4), (r, h), (r * 1.16, h + 0.7), (r * 1.16, h + 1.5), (0.0, h + 1.5)], 24, 0.0, TAU, 2);
    for i in 0..12 {
        let (a, b) = (i as f64 / 12.0 * TAU, (i as f64 + 0.58) / 12.0 * TAU);
        m.tube(mat, x, y, r * 1.02, r * 1.16, h + 1.5, h + 2.6, 2, a, b);
    }
    for k in 0..3 {
        let a = k as f64 * 2.1 + x;
        let z = h * (0.3 + 0.22 * k as f64);
        m.bar(Mat::Interior, p3(x + r * 1.01 * cos(a), y + r * 1.01 * sin(a), z), p3(x + r * 1.01 * cos(a), y + r * 1.01 * sin(a), z + 1.5), 0.16, 0.16);
    }
    if cone {
        m.el(Kind::Roof, "cone roof");
        m.lathe(Mat::Slate, x, y, &[(r * 1.32, h + 2.4), (0.0, h + 2.4 + r * 2.5)], 24, 0.0, TAU, 2);
    }
}

/// 0 Egyptian, 1 step pyramid, 2 ziggurat.
pub fn pyramid(m: &mut Model, sort: u8, half: f64) -> f64 {
    if sort == 0 {
        let h = half * 14.0 / 11.0;
        let n = 60;
        m.el(Kind::Wall, "courses");
        for i in 0..n {
            let k = 1.0 - i as f64 / n as f64;
            let (z0, z1) = (h * i as f64 / n as f64, h * (i + 1) as f64 / n as f64);
            let q = half * k;
            let mat = if i > n * 5 / 6 { Mat::Marble } else { Mat::Limestone };
            m.cube(mat, -q, -q, z0, q, q, z1);
        }
        for i in 0..3 {
            let x = -half * 0.7 + i as f64 * half * 0.24;
            m.el(Kind::Wall, "queen's pyramid");
            let q = half * 0.1;
            for j in 0..14 {
                let k = 1.0 - j as f64 / 14.0;
                m.cube(Mat::Limestone, x - q * k, -half * 1.45 - q * k, q * 1.27 * j as f64 / 14.0, x + q * k, -half * 1.45 + q * k, q * 1.27 * (j + 1) as f64 / 14.0);
            }
        }
        return h;
    }
    let tiers = if sort == 1 { 9 } else { 3 };
    let th = if sort == 1 { half * 0.09 } else { half * 0.24 };
    let mat = if sort == 1 { Mat::Limestone } else { Mat::Mudbrick };
    let mut z = 0.0;
    for i in 0..tiers {
        let k = 1.0 - i as f64 * if sort == 1 { 0.083 } else { 0.24 };
        let (a, b) = (half * k, half * k - th * 0.22);
        let sx = if sort == 2 { 0.72 } else { 1.0 };
        m.el(Kind::Wall, "tier");
        m.hexa(mat, [
            p3(-a, -a * sx, z), p3(a, -a * sx, z), p3(a, a * sx, z), p3(-a, a * sx, z),
            p3(-b, -b * sx, z + th), p3(b, -b * sx, z + th), p3(b, b * sx, z + th), p3(-b, b * sx, z + th),
        ]);
        if sort == 1 {
            m.cube(mat, -b - 0.25, -b - 0.25, z + th * 0.86, b + 0.25, b + 0.25, z + th);
        } else {
            let n = 14;
            for j in 0..n {
                let u = lerp(-a, a, (j as f64 + 0.5) / n as f64);
                for s in [-1.0, 1.0] {
                    let y = s * (a * sx - th * 0.08);
                    m.cube(mat, u - 0.7, min(y, y + s * 0.5), z, u + 0.7, max(y, y + s * 0.5), z + th * 0.94);
                }
            }
        }
        z += th;
    }
    // Stairs up the middle, on four sides or one.
    let sides = if sort == 1 { 4 } else { 1 };
    let top_half = half * (1.0 - (tiers as f64 - 1.0) * if sort == 1 { 0.083 } else { 0.24 }) * if sort == 2 { 0.72 } else { 1.0 };
    let foot = half * if sort == 2 { 0.72 } else { 1.0 };
    for k in 0..sides {
        let f = turned(m, 0.0, 0.0, k);
        m.el(Kind::Stair, "great stair");
        let n = (z / 0.28) as usize;
        let sw = half * if sort == 1 { 0.17 } else { 0.1 };
        let start = foot + if sort == 1 { half * 0.16 } else { half * 0.5 };
        for i in 0..n {
            let (y0, y1) = (lerp(-start, -top_half + 0.5, i as f64 / n as f64), -top_half + 1.0);
            let _ = y1;
            let depth = (start - top_half) / n as f64;
            m.cube(mat, -sw, y0, max(0.0, z * i as f64 / n as f64 - 1.6), sw, y0 + depth * 1.05, z * (i + 1) as f64 / n as f64);
        }
        for s in [-1.0, 1.0] {
            m.bar(mat, p3(s * (sw + 0.6), -start, 0.0), p3(s * (sw + 0.6), -top_half + 0.5, z), 1.2, 1.8);
        }
        m.frame = f;
    }
    let t = top_half * 0.72;
    let hh = half * 0.2;
    let o = row(t * 2.0, 3, t * 0.36, 0.0, hh * 0.6, Top::Flat, Fill::Void);
    let mid = [void(t, t * 0.4, 0.0, hh * 0.6, Top::Flat)];
    room(m, mat, [-t, -t, t, t], z, hh, 1.0, [if sort == 1 { &o } else { &mid }, &mid, &mid, &mid]);
    m.el(Kind::Roof, "shrine roof");
    m.cube(mat, -t - 0.6, -t - 0.6, z + hh, t + 0.6, t + 0.6, z + hh + 0.8);
    if sort == 1 {
        m.cube(mat, -t * 0.8, -0.6, z + hh + 0.8, t * 0.8, 0.6, z + hh + 3.6);
    }
    z + hh + 0.8
}

/// A Nagara temple: a curved tower over the shrine, with halls in front.
pub fn shikhara(m: &mut Model) -> f64 {
    let mat = Mat::Stone;
    m.el(Kind::Footing, "platform");
    m.cube(mat, -13.0, -26.0, 0.0, 13.0, 13.0, 2.2);
    m.steps(mat, -3.0, 3.0, -26.0, 0.0, 2.2, 0.32, 13);
    let mut best = 0.0;
    for (cy, r, h) in [(2.0, 7.0, 31.0), (-8.5, 5.4, 15.0), (-16.5, 4.2, 10.5)] {
        m.el(Kind::Wall, "shrine wall");
        let base = h * 0.26;
        // A stepped plan, repeated up the tower.
        let ring = |k: f64, z: f64| {
            let mut v = Vec::new();
            for q in 0..4 {
                let a = q as f64 * PI / 2.0;
                let (c, s) = (cos(a), sin(a));
                for (u, w) in [(1.0, -0.36), (1.0, 0.36), (0.86, 0.36), (0.86, 0.62), (0.68, 0.62), (0.68, 0.68)] {
                    let (x, y) = (r * k * u, r * k * w);
                    v.push(p3(c * x - s * y, cy + s * x + c * y, z));
                }
            }
            let first = v[0];
            v.push(first);
            v
        };
        let mut g = Vec::new();
        for (k, z) in [(1.1, 0.0), (1.1, 0.12), (1.0, 0.16), (1.06, 0.3), (1.0, 0.36), (1.0, 0.8), (1.1, 0.9), (1.08, 1.0)] {
            g.push(ring(k, 2.2 + base * z));
        }
        let n = 22;
        for i in 0..n {
            let t = i as f64 / n as f64;
            let k = (1.0 - 0.72 * t * t) * 0.97;
            let z = 2.2 + base + (h - base) * t;
            g.push(ring(k, z));
            g.push(ring(k * 0.94, z + (h - base) / n as f64 * 0.55));
        }
        m.grid(mat, &g, true, 0);
        let zt = 2.2 + h;
        m.el(Kind::Ornament, "amalaka");
        m.lathe(mat, 0.0, cy, &[(r * 0.2, zt - 0.4), (r * 0.34, zt), (r * 0.36, zt + r * 0.1), (r * 0.2, zt + r * 0.2), (r * 0.1, zt + r * 0.22), (r * 0.12, zt + r * 0.4), (0.0, zt + r * 0.6)], 24, 0.0, TAU, 1);
        best = max(best, zt + r * 0.6);
        if h > 20.0 {
            for q in 0..4 {
                let a = q as f64 * PI / 2.0;
                m.el(Kind::Ornament, "miniature tower");
                let (x, y) = (r * 0.92 * cos(a), cy + r * 0.92 * sin(a));
                let mut prof = Vec::new();
                for i in 0..9 {
                    let t = i as f64 / 8.0;
                    prof.push((r * 0.36 * (1.0 - 0.8 * t * t), 2.2 + base + h * 0.4 * t));
                }
                prof.push((0.0, 2.2 + base + h * 0.44));
                m.lathe(mat, x, y, &prof, 8, PI / 8.0, TAU + PI / 8.0, 0);
            }
        }
    }
    for s in [-1.0, 1.0] {
        for i in 0..3 {
            m.column(mat, s * 3.2, -24.5 + i as f64 * 2.6, 2.2, 3.6, 0.55, 0);
        }
    }
    m.el(Kind::Roof, "porch roof");
    m.cube(mat, -4.2, -25.4, 5.8, 4.2, -18.0, 6.5);
    best
}

pub fn triumphal_arch(m: &mut Model) -> f64 {
    let (w, t) = (25.0, 7.4);
    let (a, b) = (p2(-w / 2.0, 0.0), p2(w / 2.0, 0.0));
    let o = [
        void(4.4, 3.4, 0.0, 7.4, Top::Round),
        void(w / 2.0, 6.6, 0.0, 11.6, Top::Round),
        void(w - 4.4, 3.4, 0.0, 7.4, Top::Round),
    ];
    m.wall(Kind::Wall, Mat::Marble, a, b, 0.0, 14.2, t, &o);
    for q in o.iter() {
        m.archivolt(Mat::Marble, a, b, 0.0, q, -t / 2.0 - 0.2, t / 2.0 + 0.2, 0.5);
    }
    for s in [-1.0, 1.0] {
        for x in [-w / 2.0 + 0.8, -w / 2.0 + 7.6, w / 2.0 - 7.6, w / 2.0 - 0.8] {
            let y = s * (t / 2.0 + 0.95);
            m.el(Kind::Footing, "pedestal");
            m.cube(Mat::Marble, x - 0.9, y - 0.9, 0.0, x + 0.9, y + 0.9, 3.4);
            m.column(Mat::Marble, x, y, 3.4, 9.4, 0.95, 3);
            m.el(Kind::Beam, "entablature block");
            m.cube(Mat::Marble, x - 0.7, y - 0.8, 12.8, x + 0.7, y + 0.8, 14.8);
            m.el(Kind::Ornament, "statue");
            m.lathe(Mat::Limestone, x, y, &[(0.45, 14.8), (0.5, 16.0), (0.3, 17.0), (0.2, 17.2), (0.26, 17.5), (0.0, 17.8)], 10, 0.0, TAU, 1);
        }
    }
    m.el(Kind::Beam, "cornice");
    m.cube(Mat::Marble, -w / 2.0 - 0.6, -t / 2.0 - 0.6, 14.2, w / 2.0 + 0.6, t / 2.0 + 0.6, 14.9);
    m.el(Kind::Wall, "attic");
    m.cube(Mat::Marble, -w / 2.0, -t / 2.0, 14.9, w / 2.0, t / 2.0, 20.0);
    m.cube(Mat::Limestone, -5.0, -t / 2.0 - 0.12, 15.7, 5.0, t / 2.0 + 0.12, 19.0);
    m.cube(Mat::Marble, -w / 2.0 - 0.4, -t / 2.0 - 0.4, 20.0, w / 2.0 + 0.4, t / 2.0 + 0.4, 20.8);
    20.8
}

pub fn quarter(m: &mut Model, x: f64, y: f64, q: usize) -> Frame {
    turned(m, x, y, q)
}
