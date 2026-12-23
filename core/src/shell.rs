//! What large structures are made of: a spine that parts are swept along, and
//! a shell, which is any surface at all with a skin on it. A form gives the
//! surface as a rule, and every skin works on every surface.

use crate::math::*;
use crate::model::*;

pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    add(a, mul(sub(b, a), t))
}

/// A line in space with a side and an up at each of its points.
pub struct Spine {
    pub at: Vec<V3>,
    pub side: Vec<V3>,
    pub up: Vec<V3>,
    pub far: Vec<f64>,
}

impl Spine {
    /// `up` gives the way up at each point; it need not be square to the line.
    pub fn new(at: Vec<V3>, up: &dyn Fn(usize) -> V3) -> Spine {
        let n = at.len();
        let (mut side, mut top, mut far) = (Vec::new(), Vec::new(), Vec::new());
        let mut l = 0.0;
        for i in 0..n {
            if i > 0 {
                l += len(sub(at[i], at[i - 1]));
            }
            far.push(l);
            let (a, b) = (if i > 0 { i - 1 } else { 0 }, if i + 1 < n { i + 1 } else { n - 1 });
            // A closed line has the same way on at both ends.
            let shut = n > 3 && len(sub(at[0], at[n - 1])) < 1e-6;
            let d = if shut && (i == 0 || i == n - 1) { unit(sub(at[1], at[n - 2])) } else { unit(sub(at[b], at[a])) };
            let s = unit(cross(up(i), d));
            side.push(s);
            top.push(unit(cross(d, s)));
        }
        Spine { at, side, up: top, far }
    }
    /// A line drawn by a rule over 0 to 1, with the sky above it.
    pub fn path(n: usize, f: &dyn Fn(f64) -> V3) -> Spine {
        let mut at = Vec::new();
        for i in 0..n + 1 {
            at.push(f(i as f64 / n as f64));
        }
        Spine::new(at, &|_| p3(0.0, 0.0, 1.0))
    }
    pub fn long(&self) -> f64 {
        self.far[self.far.len() - 1]
    }
    /// The point at a distance along, `x` to the side and `z` up.
    pub fn point(&self, s: f64, x: f64, z: f64) -> V3 {
        let (o, side, up, _) = self.frame(s);
        add(o, add(mul(side, x), mul(up, z)))
    }
    /// Place, side, up and the way on, at a distance along.
    pub fn frame(&self, s: f64) -> (V3, V3, V3, V3) {
        let n = self.at.len();
        let mut i = 0;
        while i + 2 < n && self.far[i + 1] < s {
            i += 1;
        }
        let t = limit((s - self.far[i]) / max(self.far[i + 1] - self.far[i], 1e-9), 0.0, 1.0);
        let side = unit(mix(self.side[i], self.side[i + 1], t));
        let up = unit(mix(self.up[i], self.up[i + 1], t));
        (mix(self.at[i], self.at[i + 1], t), side, up, cross(side, up))
    }
}

/// Sweeps a closed section, anticlockwise in side and up, along a spine.
pub fn sweep(m: &mut Model, mat: Mat, s: &Spine, section: &dyn Fn(f64) -> Vec<(f64, f64)>, mode: u8) {
    let mut g = Vec::new();
    for i in 0..s.at.len() {
        let mut row = Vec::new();
        let mut list = section(s.far[i] / s.long());
        list.push(list[0]);
        for q in list.iter() {
            row.push(add(s.at[i], add(mul(s.side[i], q.0), mul(s.up[i], q.1))));
        }
        g.push(row);
    }
    if mode == 0 {
        // Flat faces across, smooth along: one strip for each side.
        for j in 0..g[0].len() - 1 {
            let mut strip = Vec::new();
            for r in g.iter() {
                strip.push(vec![r[j], r[j + 1]]);
            }
            m.grid(mat, &strip, false, 1);
        }
    } else {
        m.grid(mat, &g, true, mode);
    }
}

/// A rectangle for `sweep`.
pub fn slab(x0: f64, z0: f64, x1: f64, z1: f64) -> Vec<(f64, f64)> {
    vec![(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
}

pub fn round(r: f64, n: usize) -> Vec<(f64, f64)> {
    let mut v = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        v.push((r * cos(a), r * sin(a)));
    }
    v
}

/// A pipe through points, thick `r` at each share of its length.
pub fn pipe(m: &mut Model, mat: Mat, pts: &Vec<V3>, r: &dyn Fn(f64) -> f64, seg: usize) {
    if pts.len() < 2 {
        return;
    }
    // Carry the way up along the line, so that the pipe does not wring.
    let mut ups = Vec::new();
    let first = unit(sub(pts[1], pts[0]));
    let mut u = if first.z > 0.9 || first.z < -0.9 { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) };
    for i in 0..pts.len() {
        let d = unit(sub(pts[if i + 1 < pts.len() { i + 1 } else { i }], pts[if i > 0 { i - 1 } else { 0 }]));
        let w = sub(u, mul(d, dot(u, d)));
        if len(w) > 1e-6 {
            u = unit(w);
        }
        ups.push(u);
    }
    let s = Spine::new(pts.clone(), &|i| ups[i]);
    sweep(m, mat, &s, &|t| round(r(t), seg), 1);
}

/// A thin straight cable of three faces.
pub fn cable(m: &mut Model, mat: Mat, a: V3, b: V3, r: f64) {
    m.limb(mat, a, b, r, r, 3);
}

/// A surface as a net of points, with the way out at each. Rows go along `u`
/// and columns along `v`; floors lie along the columns.
pub struct Shell {
    pub p: Vec<Vec<V3>>,
    pub n: Vec<Vec<V3>>,
    pub closed: bool,
}

impl Shell {
    pub fn new(rows: usize, cols: usize, closed: bool, f: &dyn Fn(f64, f64) -> V3) -> Shell {
        let mut p = Vec::new();
        for i in 0..rows + 1 {
            let mut row = Vec::new();
            for j in 0..cols + 1 {
                row.push(f(i as f64 / rows as f64, if closed && j == cols { 0.0 } else { j as f64 / cols as f64 }));
            }
            p.push(row);
        }
        let mut n = Vec::new();
        for i in 0..rows + 1 {
            let mut row = Vec::new();
            for j in 0..cols + 1 {
                let (a, b) = (if i > 0 { i - 1 } else { 0 }, if i < rows { i + 1 } else { rows });
                let (c, d) = if closed { ((j + cols - 1) % cols, (j + 1) % cols) } else { (if j > 0 { j - 1 } else { 0 }, if j < cols { j + 1 } else { cols }) };
                let mut q = cross(sub(p[i][d], p[i][c]), sub(p[b][j], p[a][j]));
                if len(q) < 1e-9 {
                    // At a pole the next row knows the way.
                    let k = if i == 0 { 1 } else { i - 1 };
                    let mut mid = p3(0.0, 0.0, 0.0);
                    for w in p[k].iter() {
                        mid = add(mid, mul(*w, 1.0 / (cols + 1) as f64));
                    }
                    q = sub(p[i][j], mid);
                }
                row.push(unit(q));
            }
            n.push(row);
        }
        Shell { p, n, closed }
    }
    pub fn rows(&self) -> usize {
        self.p.len() - 1
    }
    pub fn cols(&self) -> usize {
        self.p[0].len() - 1
    }
    pub fn off(&self, i: usize, j: usize, d: f64) -> V3 {
        add(self.p[i][j], mul(self.n[i][j], d))
    }
    /// A point between the lines of the net.
    pub fn on(&self, u: f64, v: f64, d: f64) -> V3 {
        let (r, c) = (self.rows() as f64, self.cols() as f64);
        let (x, y) = (limit(u, 0.0, 1.0) * r, limit(v, 0.0, 1.0) * c);
        let (i, j) = (min(x.floor(), r - 1.0), min(y.floor(), c - 1.0));
        let (s, t, i, j) = (x - i, y - j, i as usize, j as usize);
        mix(mix(self.off(i, j, d), self.off(i, j + 1, d), t), mix(self.off(i + 1, j, d), self.off(i + 1, j + 1, d), t), s)
    }
    pub fn sheet(&self, m: &mut Model, mat: Mat, d: f64) {
        let mut g = Vec::new();
        for i in 0..self.p.len() {
            let mut row = Vec::new();
            for j in 0..self.p[0].len() {
                row.push(self.off(i, j, d));
            }
            g.push(row);
        }
        m.grid(mat, &g, self.closed, 1);
    }
    /// The same seen from within.
    pub fn lining(&self, m: &mut Model, mat: Mat, d: f64, from: usize, to: usize) {
        let mut g = Vec::new();
        for i in 0..self.p.len() {
            let mut row = Vec::new();
            for j in from..to + 1 {
                row.push(self.off(i, from + to - j, -d));
            }
            g.push(row);
        }
        m.grid(mat, &g, self.closed && from == 0 && to == self.cols(), 1);
    }
    /// A slab edge along a row, from `share` below to the row, `d` proud.
    pub fn band(&self, m: &mut Model, mat: Mat, i: usize, share: f64, d: f64, keep: &dyn Fn(usize, usize) -> bool) {
        let c = self.cols();
        for j in 0..c {
            if !keep(i - 1, j) {
                continue;
            }
            let lo = |j: usize, e: f64| add(mix(self.p[i][j], self.p[i - 1][j], share), mul(self.n[i][j], e));
            let (a, b, x, y) = (lo(j, d), lo(j + 1, d), self.off(i, j + 1, d), self.off(i, j, d));
            m.quad(mat, a, b, x, y);
            m.quad(mat, y, x, self.p[i][j + 1], self.p[i][j]);
            m.quad(mat, lo(j, 0.0), lo(j + 1, 0.0), b, a);
        }
    }
    /// A standing rib along a column, or a slanted one that moves `lean`
    /// columns with each row.
    pub fn rib(&self, m: &mut Model, mat: Mat, j: usize, lean: i64, step: usize, w: f64, d: f64, keep: &dyn Fn(usize, usize) -> bool) {
        let c = self.cols() as i64;
        let mut at = j as i64;
        let mut i = 0;
        while i + step <= self.rows() {
            let to = at + lean;
            if !self.closed && (to < 0 || to > c) {
                break;
            }
            let (a, b) = (at.rem_euclid(c.max(1)) as usize, to.rem_euclid(c.max(1)) as usize);
            let (a, b) = if self.closed { (a, b) } else { (at as usize, to as usize) };
            if keep(i, min(a as f64, c as f64 - 1.0) as usize) {
                let (p, q) = (self.off(i, a, d * 0.5), self.off(i + step, b, d * 0.5));
                let (np, nq) = (self.n[i][a], self.n[i + step][b]);
                let go = unit(sub(q, p));
                let (sp, sq) = (mul(unit(cross(go, np)), w * 0.5), mul(unit(cross(go, nq)), w * 0.5));
                let (op, oq) = (mul(np, d * 0.5), mul(nq, d * 0.5));
                m.quad(mat, sub(add(p, op), sp), add(add(p, op), sp), add(add(q, oq), sq), sub(add(q, oq), sq));
                m.quad(mat, add(add(p, op), sp), add(sub(p, op), sp), add(sub(q, oq), sq), add(add(q, oq), sq));
                m.quad(mat, sub(sub(p, op), sp), sub(add(p, op), sp), sub(add(q, oq), sq), sub(sub(q, oq), sq));
            }
            at = to;
            i += step;
        }
    }
}

pub const SKINS: &[crate::grammar::Move] = &[
    ("floors", "Glass between floor edges", 0), ("curtain", "Glass grid", 0), ("lattice", "Diagonal lattice", 1), ("hex", "Honeycomb frame", 2),
    ("cellular", "Irregular cells", 2), ("ribbed", "Deep ribs", 1), ("tiles", "Glass and solid panels", 1), ("terraced", "Planted terraces", 1),
    ("windows", "Solid wall with windows", 0), ("fish", "Raised scales", 2), ("giant", "Giant bracing", 1), ("louvres", "Sun louvres", 0),
];

/// What a skin is made of, and the size of its parts in metres.
pub struct Look {
    pub frame: Mat,
    pub metal: Mat,
    pub glass: Mat,
    /// How far floor edges and ribs stand out.
    pub deep: f64,
    pub seed: u64,
}

/// Puts skin number `kind` on a shell. `keep` says which cells of the net it
/// covers; the rest stay open.
pub fn skin(m: &mut Model, s: &Shell, kind: usize, k: &Look, keep: &dyn Fn(usize, usize) -> bool) {
    let (rows, cols) = (s.rows(), s.cols());
    m.el(Kind::CurtainWall, "skin");
    let solid = kind == 8;
    let base = if solid { k.frame } else { k.glass };
    // The wall itself, cell by cell, smooth across cells.
    for i in 0..rows {
        for j in 0..cols {
            if !keep(i, j) {
                continue;
            }
            let mut mat = base;
            if kind == 6 && noise(i as f64 * 0.37, j as f64 * 0.61, k.seed) * 0.6 + noise(i as f64 * 3.7, j as f64 * 5.3, k.seed) * 0.4 > 0.53 {
                mat = k.frame;
            }
            let (a, b, c, d) = (s.p[i][j], s.p[i][j + 1], s.p[i + 1][j + 1], s.p[i + 1][j]);
            let (na, nb, nc, nd) = (s.n[i][j], s.n[i][j + 1], s.n[i + 1][j + 1], s.n[i + 1][j]);
            if kind == 9 {
                // Each pane tips outwards at its foot.
                let (e, f) = (s.off(i, j, k.deep * 0.9), s.off(i, j + 1, k.deep * 0.9));
                let t = if (i + j) % 7 == 3 { k.metal } else { base };
                m.quad(t, e, f, c, d);
                m.quad(k.frame, a, b, f, e);
                m.tri(t, a, e, d);
                m.tri(t, f, b, c);
                continue;
            }
            m.tri_n(mat, a, b, c, na, nb, nc);
            m.tri_n(mat, a, c, d, na, nc, nd);
            if solid {
                // One window in each cell.
                let q = |u: f64, v: f64, o: f64| mix(mix(s.off(i, j, o), s.off(i, j + 1, o), v), mix(s.off(i + 1, j, o), s.off(i + 1, j + 1, o), v), u);
                let o = 0.06;
                m.quad(k.glass, q(0.24, 0.18, o), q(0.24, 0.82, o), q(0.8, 0.82, o), q(0.8, 0.18, o));
                m.quad(k.metal, q(0.17, 0.12, o * 4.0), q(0.17, 0.88, o * 4.0), q(0.24, 0.88, o), q(0.24, 0.12, o));
            }
        }
    }
    m.el(Kind::Beam, "skin frame");
    match kind {
        0 | 11 => {
            for i in 1..rows + 1 {
                s.band(m, k.frame, i, if kind == 0 { 0.2 } else { 0.08 }, k.deep * if kind == 0 { 0.7 } else { 1.5 }, keep);
            }
        }
        1 => {
            for i in 1..rows + 1 {
                s.band(m, k.metal, i, 0.1, k.deep * 0.35, keep);
            }
            for j in 0..cols + if s.closed { 0 } else { 1 } {
                s.rib(m, k.metal, j, 0, 1, k.deep * 0.3, k.deep * 0.5, keep);
            }
        }
        2 | 10 => {
            let (step, gap) = if kind == 2 { (2, 2) } else { (6, 6) };
            let w = k.deep * if kind == 2 { 0.7 } else { 1.9 };
            let mut j = 0;
            while j < cols + if s.closed { 0 } else { 1 } {
                s.rib(m, k.frame, j, gap as i64, step, w, w * 0.8, keep);
                s.rib(m, k.frame, j, -(gap as i64), step, w, w * 0.8, keep);
                j += gap;
            }
            for i in 1..rows + 1 {
                if kind == 10 || i % step == 0 {
                    s.band(m, k.metal, i, if kind == 10 { 0.12 } else { 0.1 }, k.deep * 0.35, keep);
                }
            }
        }
        3 | 4 => {
            // The net of a honeycomb: each cell takes two rows and two columns.
            let lift = k.deep * 0.5;
            let jog = |i: usize, j: usize| -> V3 {
                let (mut u, mut v) = (i as f64 / rows as f64, j as f64 / cols as f64);
                if kind == 4 {
                    let key = |a: usize, b: usize| noise(a as f64 * 7.31, (b % cols) as f64 * 3.17, k.seed) - 0.5;
                    u += key(i, j) * 1.5 / rows as f64;
                    v += key(j % cols + 91, i) * 1.5 / cols as f64;
                }
                s.on(u, if s.closed { (v + 1.0) % 1.0 } else { v }, lift)
            };
            let w = k.deep * 0.45;
            for i in 0..rows {
                for j in 0..cols {
                    if !keep(i, j) {
                        continue;
                    }
                    let odd = (i / 2 + j) % 2 == 0;
                    // Uprights on every other line, and slanted links between.
                    if i % 2 == 0 && odd {
                        m.limb(k.frame, jog(i, j), jog(i + 1, j), w, w, 4);
                    }
                    if i % 2 == 1 && i + 1 <= rows {
                        let up = if odd { (i, i + 1) } else { (i + 1, i) };
                        m.limb(k.frame, jog(up.0, j), jog(up.1, (j + 1) % if s.closed { cols } else { cols + 1 }), w, w, 4);
                    }
                }
            }
            for i in 1..rows + 1 {
                s.band(m, k.metal, i, 0.07, k.deep * 0.2, keep);
            }
        }
        5 => {
            for j in 0..cols + if s.closed { 0 } else { 1 } {
                s.rib(m, k.frame, j, 0, 1, k.deep * 0.45, k.deep * 1.7, keep);
            }
            for i in 1..rows + 1 {
                s.band(m, k.metal, i, 0.12, k.deep * 0.4, keep);
            }
        }
        6 => {
            for i in 1..rows + 1 {
                s.band(m, k.metal, i, 0.07, k.deep * 0.25, keep);
            }
        }
        7 => {
            for i in 1..rows + 1 {
                s.band(m, k.frame, i, 0.24, k.deep * 1.6, keep);
            }
            m.el(Kind::Tree, "terrace planting");
            let mut r = Rng::new(k.seed);
            for i in 1..rows + 1 {
                for j in 0..cols {
                    if !keep(i - 1, j) || r.chance(0.35) {
                        continue;
                    }
                    let o = mix(s.off(i, j, k.deep), s.off(i, j + 1, k.deep), r.unit());
                    bush(m, o, max(1.0, k.deep) * r.range(0.6, 1.3), &mut r);
                }
            }
        }
        _ => {}
    }
}

/// A clump of leaves of a few faces, for planting seen from afar.
pub fn bush(m: &mut Model, at: V3, r: f64, rng: &mut Rng) {
    let was = m.tint;
    m.tint = rng.range(-90.0, 70.0) as i8;
    let turn = rng.range(0.0, TAU);
    let ring = |k: usize, z: f64, w: f64| {
        let a = turn + k as f64 / 5.0 * TAU;
        add(at, p3(w * cos(a), w * sin(a), z))
    };
    let mid = add(at, p3(0.0, 0.0, r * 0.4));
    for k in 0..5 {
        let (a, b) = (ring(k, 0.0, r * 0.7), ring(k + 1, 0.0, r * 0.7));
        let (c, d) = (ring(k, r * 0.8, r), ring(k + 1, r * 0.8, r));
        let t = add(at, p3(0.0, 0.0, r * 1.5));
        for q in [[a, b, d], [a, d, c], [c, d, t]].iter() {
            m.tri_n(Mat::Leaf, q[0], q[1], q[2], unit(sub(q[0], mid)), unit(sub(q[1], mid)), unit(sub(q[2], mid)));
        }
    }
    m.tint = was;
}

/// Everything is covered.
pub fn all(_: usize, _: usize) -> bool {
    true
}
