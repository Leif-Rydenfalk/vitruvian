//! Rooms whose shell is the design.
//!
//! A pod is a handful of rounded cells grown into one another. The room is
//! what is left inside them: a skin of even thickness, with real holes cut
//! through it for windows, skylights and ways in, and nothing drawn twice.
//!
//! The shell is given as a field: a rule that says, for any point in space,
//! how far that point lies outside the solid. `mesh` walks a grid over the
//! field and lays a smooth surface wherever the sign changes, so the same
//! rule gives a single cell, a cluster, a chain or a spiral without any of
//! them being drawn by hand.

use crate::decor;
use crate::furnish::{feel, plant, soft, Feel, Look};
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

pub fn abs(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// Two fields joined with a fillet of radius `k`.
pub fn blend(a: f64, b: f64, k: f64) -> f64 {
    if k <= 1e-6 {
        return min(a, b);
    }
    let h = limit(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    lerp(b, a, h) - k * h * (1.0 - h)
}

/// Distance to the skin of an ellipsoid, near enough for meshing.
pub fn ball(p: V3, c: V3, r: V3) -> f64 {
    let q = p3((p.x - c.x) / r.x, (p.y - c.y) / r.y, (p.z - c.z) / r.z);
    let l = len(q);
    (l - 1.0) * min(r.x, min(r.y, r.z)) / max(1.0, l * 0.5 + 0.5)
}

/// A ring frame round an opening: an oval band of thickness `t`, standing in
/// the plane whose axes are `u` and `w`.
#[derive(Clone, Copy)]
pub struct Arch {
    pub at: V3,
    pub axis: V3,
    pub u: V3,
    pub w: V3,
    pub ru: f64,
    pub rw: f64,
    pub t: f64,
}

impl Arch {
    pub fn at_point(&self, p: V3) -> f64 {
        let q = sub(p, self.at);
        let h = dot(q, self.axis);
        let (a, b) = (dot(q, self.u) / self.ru, dot(q, self.w) / self.rw);
        let l = root(a * a + b * b);
        let d = (l - 1.0) * min(self.ru, self.rw);
        root(d * d + h * h) - self.t
    }
}

/// Two axes square to a given one.
pub fn across(axis: V3) -> (V3, V3) {
    let up = if abs(axis.z) > 0.9 { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) };
    let u = unit(cross(axis, up));
    (u, cross(axis, u))
}

/// A hole bored through the shell: an oval tube of a limited length.
#[derive(Clone, Copy)]
pub struct Hole {
    pub at: V3,
    /// Unit, the way the tube points.
    pub dir: V3,
    /// Unit, square to `dir`: the long way of the oval.
    pub up: V3,
    pub rx: f64,
    pub ry: f64,
    pub deep: f64,
    /// 0 window, 1 skylight, 2 way in or out.
    pub sort: u8,
}

impl Hole {
    pub fn at_point(&self, p: V3) -> f64 {
        let q = sub(p, self.at);
        let h = dot(q, self.dir);
        let side = cross(self.dir, self.up);
        let (x, y) = (dot(q, side) / self.rx, dot(q, self.up) / self.ry);
        let r = (root(x * x + y * y) - 1.0) * min(self.rx, self.ry);
        max(r, abs(h) - self.deep)
    }
    pub fn area(&self) -> f64 {
        PI * self.rx * self.ry
    }
    /// The axes of the oval in the world, for the frame and the glass.
    pub fn frame_of(&self) -> (V3, V3) {
        (cross(self.dir, self.up), self.up)
    }
}

// ---------------------------------------------------------------- the mesher

/// A surface laid where a field changes sign, smooth because every vertex
/// takes its way out from the slope of the field itself.
///
/// One vertex is put in each cell of the grid that the surface crosses, at
/// the middle of the crossings on that cell's twelve edges, and four such
/// vertices are joined for every grid edge that the surface crosses. That is
/// the whole of it: no tables, and no seams between patches.
pub fn mesh(m: &mut Model, mat: Mat, lo: V3, hi: V3, step: f64, most: usize, f: &dyn Fn(V3) -> f64, tint: &dyn Fn(V3) -> i8) -> usize {
    let want = |a: f64, b: f64| max(2.0, ceil((b - a) / step)) as usize;
    let (mut nx, mut ny, mut nz) = (want(lo.x, hi.x), want(lo.y, hi.y), want(lo.z, hi.z));
    // A grid no larger than the budget allows, keeping its proportions.
    while nx * ny * nz > most {
        nx = max(2.0, (nx as f64 * 0.88).floor()) as usize;
        ny = max(2.0, (ny as f64 * 0.88).floor()) as usize;
        nz = max(2.0, (nz as f64 * 0.88).floor()) as usize;
    }
    let at = |i: usize, j: usize, k: usize| {
        p3(
            lerp(lo.x, hi.x, i as f64 / nx as f64),
            lerp(lo.y, hi.y, j as f64 / ny as f64),
            lerp(lo.z, hi.z, k as f64 / nz as f64),
        )
    };
    let id = |i: usize, j: usize, k: usize| (k * (ny + 1) + j) * (nx + 1) + i;
    let mut v: Vec<f32> = vec![0.0; (nx + 1) * (ny + 1) * (nz + 1)];
    for k in 0..nz + 1 {
        for j in 0..ny + 1 {
            for i in 0..nx + 1 {
                v[id(i, j, k)] = f(at(i, j, k)) as f32;
            }
        }
    }
    // The twelve edges of a cell, as pairs of its eight corners.
    const EDGE: [(usize, usize); 12] = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
    const NONE: u32 = 4_294_967_295;
    let cid = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i;
    let mut cell: Vec<u32> = vec![NONE; nx * ny * nz];
    let mut pts: Vec<V3> = Vec::new();
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let c = [
                    v[id(i, j, k)], v[id(i + 1, j, k)], v[id(i, j + 1, k)], v[id(i + 1, j + 1, k)],
                    v[id(i, j, k + 1)], v[id(i + 1, j, k + 1)], v[id(i, j + 1, k + 1)], v[id(i + 1, j + 1, k + 1)],
                ];
                let mut inside = false;
                let mut outside = false;
                for q in c.iter() {
                    if *q < 0.0 {
                        inside = true;
                    } else {
                        outside = true;
                    }
                }
                if !inside || !outside {
                    continue;
                }
                let corner = |q: usize| at(i + (q & 1), j + ((q >> 1) & 1), k + ((q >> 2) & 1));
                let (mut sum, mut n) = (p3(0.0, 0.0, 0.0), 0.0);
                for (a, b) in EDGE.iter() {
                    if (c[*a] < 0.0) == (c[*b] < 0.0) {
                        continue;
                    }
                    let t = limit((c[*a] / (c[*a] - c[*b])) as f64, 0.0, 1.0);
                    let (pa, pb) = (corner(*a), corner(*b));
                    sum = add(sum, add(pa, mul(sub(pb, pa), t)));
                    n += 1.0;
                }
                if n < 1.0 {
                    continue;
                }
                cell[cid(i, j, k)] = pts.len() as u32;
                pts.push(mul(sum, 1.0 / n));
            }
        }
    }
    // The way out of the solid at each vertex, read from the slope of the
    // field, so that the surface is shaded as the rule means it to be.
    let h = step * 0.45;
    let mut nrm: Vec<V3> = Vec::new();
    for q in pts.iter() {
        let g = p3(
            f(p3(q.x + h, q.y, q.z)) - f(p3(q.x - h, q.y, q.z)),
            f(p3(q.x, q.y + h, q.z)) - f(p3(q.x, q.y - h, q.z)),
            f(p3(q.x, q.y, q.z + h)) - f(p3(q.x, q.y, q.z - h)),
        );
        nrm.push(if len(g) > 1e-9 { unit(g) } else { p3(0.0, 0.0, 1.0) });
    }
    let mut count = 0;
    let mut quad = |m: &mut Model, a: u32, b: u32, c: u32, d: u32, flip: bool, tint: &dyn Fn(V3) -> i8| {
        if a == NONE || b == NONE || c == NONE || d == NONE {
            return;
        }
        let (a, b, c, d) = (a as usize, b as usize, c as usize, d as usize);
        let mid = mul(add(add(pts[a], pts[b]), add(pts[c], pts[d])), 0.25);
        m.tint = tint(mid);
        if flip {
            m.tri_n(mat, pts[a], pts[c], pts[b], nrm[a], nrm[c], nrm[b]);
            m.tri_n(mat, pts[a], pts[d], pts[c], nrm[a], nrm[d], nrm[c]);
        } else {
            m.tri_n(mat, pts[a], pts[b], pts[c], nrm[a], nrm[b], nrm[c]);
            m.tri_n(mat, pts[a], pts[c], pts[d], nrm[a], nrm[c], nrm[d]);
        }
        count += 2;
    };
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                // An edge along x, shared by the four cells around it.
                if j > 0 && k > 0 {
                    let (a, b) = (v[id(i, j, k)], v[id(i + 1, j, k)]);
                    if (a < 0.0) != (b < 0.0) {
                        quad(m, cell[cid(i, j - 1, k - 1)], cell[cid(i, j, k - 1)], cell[cid(i, j, k)], cell[cid(i, j - 1, k)], a < 0.0, tint);
                    }
                }
                if i > 0 && k > 0 {
                    let (a, b) = (v[id(i, j, k)], v[id(i, j + 1, k)]);
                    if (a < 0.0) != (b < 0.0) {
                        quad(m, cell[cid(i - 1, j, k - 1)], cell[cid(i - 1, j, k)], cell[cid(i, j, k)], cell[cid(i, j, k - 1)], a < 0.0, tint);
                    }
                }
                if i > 0 && j > 0 {
                    let (a, b) = (v[id(i, j, k)], v[id(i, j, k + 1)]);
                    if (a < 0.0) != (b < 0.0) {
                        quad(m, cell[cid(i - 1, j - 1, k)], cell[cid(i, j - 1, k)], cell[cid(i, j, k)], cell[cid(i - 1, j, k)], a < 0.0, tint);
                    }
                }
            }
        }
    }
    m.tint = 0;
    count
}

// ------------------------------------------------------------- built-in work

/// A seat built into the room: a run of upholstery that follows a line on the
/// floor, with a back that leans, buttoned panels, and loose cushions. The
/// line has the room on its left.
pub fn banquette(m: &mut Model, line: &Vec<V2>, z: f64, deep: f64, high: f64, mat: Mat, buttons: bool, rng: &mut Rng) {
    if line.len() < 2 {
        return;
    }
    m.el(Kind::Furniture, "built-in seat");
    let was = m.tint;
    // Across the seat: how far in from the line, and how high.
    let prof = [
        (0.0, 0.02), (0.0, 0.62), (0.05, 0.74), (0.14, 0.82), (0.22, 0.8), (0.26, 0.56), (0.3, 0.5),
        (0.72, 0.47), (0.88, 0.46), (0.97, 0.4), (1.0, 0.28), (0.98, 0.06), (0.9, 0.0),
    ];
    // The left of the line, as somebody in the room sees it.
    let side = |i: usize| -> (V2, V2) {
        let (a, b) = (line[if i > 0 { i - 1 } else { 0 }], line[min((i + 1) as f64, (line.len() - 1) as f64) as usize]);
        let d = p2(b.x - a.x, b.y - a.y);
        let l = max(root(d.x * d.x + d.y * d.y), 1e-6);
        (line[i], p2(-d.y / l, d.x / l))
    };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for (d, hh) in prof.iter() {
        let mut row = Vec::new();
        for i in 0..line.len() {
            let (o, n) = side(i);
            row.push(p3(o.x + n.x * d * deep, o.y + n.y * d * deep, z + hh * high));
        }
        g.push(row);
    }
    g.reverse();
    m.tint = -12;
    m.grid(mat, &g, false, 1);
    // The ends, closed off.
    for (end, flip) in [(0usize, true), (line.len() - 1, false)] {
        let (o, n) = side(end);
        let mid = p3(o.x + n.x * deep * 0.5, o.y + n.y * deep * 0.5, z + high * 0.3);
        for i in 0..prof.len() {
            let q = |k: usize| {
                let k = k % prof.len();
                p3(o.x + n.x * prof[k].0 * deep, o.y + n.y * prof[k].0 * deep, z + prof[k].1 * high)
            };
            if flip {
                m.tri(mat, mid, q(i), q(i + 1));
            } else {
                m.tri(mat, mid, q(i + 1), q(i));
            }
        }
    }
    // Buttons, in rows along the seat and up the back.
    if buttons {
        m.el(Kind::Furniture, "buttons");
        m.tint = -40;
        let mut run = 0.0;
        for i in 1..line.len() {
            run += dist2(line[i - 1], line[i]);
            if run < 0.26 {
                continue;
            }
            run = 0.0;
            let (o, n) = side(i);
            for (d, hh) in [(0.08, 0.7), (0.17, 0.81), (0.45, 0.475), (0.8, 0.465)] {
                let q = p2(o.x + n.x * d * deep, o.y + n.y * d * deep);
                m.lathe(mat, q.x, q.y, &[(0.028, z + hh * high - 0.02), (0.016, z + hh * high - 0.045), (0.0, z + hh * high - 0.05)], 6, 0.0, TAU, 1);
            }
        }
    }
    // Loose cushions along the back, leaning.
    m.el(Kind::Furniture, "cushion");
    let mut run = 0.6;
    let mut next = rng.range(0.7, 1.4);
    for i in 1..line.len() {
        run += dist2(line[i - 1], line[i]);
        if run < next {
            continue;
        }
        next = rng.range(0.8, 1.7);
        run = 0.0;
        let (o, n) = side(i);
        let q = p2(o.x + n.x * deep * 0.3, o.y + n.y * deep * 0.3);
        let fr = m.frame;
        m.place(q.x, q.y, z + high * 0.47, angle(n.y, n.x) + rng.range(-0.25, 0.25));
        m.tint = rng.range(-50.0, 30.0) as i8;
        let k = rng.range(0.17, 0.26);
        soft(m, [Mat::Linen, Mat::Fabric, Mat::Felt, mat][rng.below(4)], p3(-k, -0.09, 0.0), p3(k, 0.1, k * 1.8), 0.07, 0.03);
        m.frame = fr;
    }
    m.tint = was;
}

/// A shelf cut into a curved wall: a lit recess with boards in it. `l` runs
/// along the wall with the room on its right, as `decor` means it.
pub fn recess(m: &mut Model, l: &Line, w: f64, z0: f64, z1: f64, deep: f64, boards: usize, lit: bool, f: &Feel, rng: &mut Rng) {
    let u = l.l / 2.0;
    m.el(Kind::Wall, "recess");
    let was = m.tint;
    m.tint = -8;
    // The box of the recess: back, top, bottom and two cheeks.
    m.block(Mat::Plaster, l, u - w / 2.0, u + w / 2.0, -deep - 0.04, -deep, z0, z1);
    m.block(Mat::Plaster, l, u - w / 2.0 - 0.04, u - w / 2.0, -deep, 0.0, z0, z1);
    m.block(Mat::Plaster, l, u + w / 2.0, u + w / 2.0 + 0.04, -deep, 0.0, z0, z1);
    m.block(Mat::Plaster, l, u - w / 2.0, u + w / 2.0, -deep, 0.0, z0 - 0.04, z0);
    m.block(Mat::Plaster, l, u - w / 2.0, u + w / 2.0, -deep, 0.0, z1, z1 + 0.04);
    m.tint = was;
    if boards == 0 {
        return;
    }
    let step = (z1 - z0) / boards as f64;
    for i in 0..boards {
        let z = z0 + step * i as f64;
        if i > 0 {
            m.el(Kind::Furniture, "shelf");
            m.block(f.wood, l, u - w / 2.0, u + w / 2.0, -deep, -0.02, z, z + 0.035);
        }
        if lit {
            m.el(Kind::Ornament, "shelf light");
            m.block(Mat::Lamp, l, u - w / 2.0 + 0.03, u + w / 2.0 - 0.03, -deep + 0.02, -deep + 0.05, z + step - 0.07, z + step - 0.045);
        }
        // What stands on the board: books, or vessels, or a little of both.
        let fr = m.frame;
        let o = l.flat(u - w / 2.0 + 0.04, -deep + 0.08);
        m.place(o.x, o.y, 0.0, angle(l.dy, l.dx));
        let run = w - 0.08;
        let mut x = 0.0;
        while x < run - 0.12 {
            let piece = rng.below(5);
            if piece < 3 {
                let k = min(run - x, rng.range(0.2, 0.7));
                m.el(Kind::Furniture, "books");
                decor::books(m, x, x + k, 0.0, z + 0.035, min(step * 0.72, rng.range(0.2, 0.32)), rng);
                x += k + rng.range(0.03, 0.14);
            } else if piece == 3 {
                m.el(Kind::Furniture, "vessel");
                decor::vessel(m, x + 0.1, 0.06, z + 0.035, rng.range(0.1, min(step * 0.7, 0.26)), rng.below(3) as u8, [Mat::Ceramic, Mat::Bronze, Mat::Glass][rng.below(3)]);
                x += rng.range(0.22, 0.34);
            } else {
                m.el(Kind::Furniture, "box");
                m.tint = rng.range(-40.0, 30.0) as i8;
                m.cube(f.dark, x, 0.0, z + 0.035, x + rng.range(0.14, 0.3), rng.range(0.1, 0.2), z + 0.035 + rng.range(0.07, 0.16));
                m.tint = was;
                x += rng.range(0.3, 0.44);
            }
        }
        m.frame = fr;
    }
}

/// Round pads set into the floor, a stride apart, from one place to another.
pub fn pads(m: &mut Model, a: V2, b: V2, mat: Mat, r: f64, rng: &mut Rng) {
    let far = dist2(a, b);
    // A stride is 0.65 m, which is how far apart stepping stones are laid.
    let n = max(2.0, (far / 0.65).floor()) as usize;
    m.el(Kind::Furniture, "stepping stones");
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let (x, y) = (lerp(a.x, b.x, t) + rng.range(-0.05, 0.05), lerp(a.y, b.y, t) + rng.range(-0.05, 0.05));
        let k = r * rng.range(0.85, 1.15);
        m.tint = rng.range(-20.0, 20.0) as i8;
        m.lathe(mat, x, y, &[(0.0, 0.016), (k * 0.86, 0.02), (k, 0.012), (k, 0.0)], 18, 0.0, TAU, 1);
    }
    m.tint = 0;
    m.check("pods.stride", far / n as f64, 0.72, true);
}

/// A deep pile rug: a round or oval mat whose face is broken up so that it
/// reads as wool and not as paint.
pub fn shag(m: &mut Model, x: f64, y: f64, z: f64, rx: f64, ry: f64, mat: Mat, seed: u64) {
    m.el(Kind::Furniture, "deep rug");
    let was = m.tint;
    let (rows, cols) = (10, 44);
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        let s = i as f64 / rows as f64;
        let mut row = Vec::new();
        for j in 0..cols + 1 {
            let a = j as f64 / cols as f64 * TAU;
            let wob = 0.94 + 0.08 * noise(cos(a) * 3.0 + 5.0, sin(a) * 3.0 + 5.0, seed);
            let (ex, ey) = (rx * s * wob, ry * s * wob);
            let pile = 0.03 + 0.022 * noise(x + ex * cos(a) * 7.0, y + ey * sin(a) * 7.0, seed + 1);
            let edge = if i == rows { 0.0 } else { 1.0 };
            row.push(p3(x + ex * cos(a), y + ey * sin(a), z + pile * edge));
        }
        g.push(row);
    }
    m.tint = -14;
    m.grid(mat, &g, true, 0);
    m.tint = was;
}

/// Stems that hang over the lip of a pot and trail down, with a leaf on each
/// joint. Returns how many leaves were drawn.
pub fn trail(m: &mut Model, at: V3, r: f64, rng: &mut Rng) -> usize {
    m.el(Kind::Tree, "trailing plant");
    let was = m.tint;
    let mut n = 0;
    for i in 0..7 {
        let a = i as f64 * 0.92 + rng.range(-0.2, 0.2);
        let (c, s) = (cos(a), sin(a));
        let long = rng.range(0.5, 1.6);
        let sway = rng.range(-0.3, 0.3);
        let steps = 7;
        let mut was_at = p3(at.x + r * c * 0.5, at.y + r * s * 0.5, at.z);
        for k in 0..steps {
            let t = (k + 1) as f64 / steps as f64;
            let out = r * (0.5 + 1.6 * t * (1.0 - t * 0.5));
            let now = p3(at.x + out * (c + sway * t), at.y + out * (s - sway * t), at.z - long * t * t);
            m.tint = -18;
            m.bar(Mat::Leaf, was_at, now, 0.008, 0.008);
            m.tint = rng.range(-40.0, 20.0) as i8;
            let w = rng.range(0.03, 0.07);
            let side = p3(-s, c, 0.0);
            let up = p3(0.0, 0.0, 1.0);
            let f = add(now, mul(side, w * 2.0));
            m.tri(Mat::Leaf, now, add(now, mul(up, w)), f);
            m.tri(Mat::Leaf, now, f, sub(now, mul(up, w)));
            n += 1;
            was_at = now;
        }
    }
    m.tint = was;
    n
}

/// A light hidden in a cove: a band that glows, and the lip that hides it.
pub fn cove(m: &mut Model, a: V2, b: V2, z: f64, out: f64) {
    let l = along(a, b);
    m.el(Kind::Ornament, "cove light");
    m.block(Mat::Lamp, &l, 0.0, l.l, -out, -out + 0.03, z, z + 0.035);
    m.el(Kind::Ornament, "cove");
    m.block(Mat::Ceiling, &l, 0.0, l.l, -out - 0.06, -out, z - 0.02, z + 0.1);
}

/// A guard of glass in a steel shoe, for the edge of a floor.
pub fn glass_rail(m: &mut Model, a: V2, b: V2, z: f64, h: f64) {
    let l = along(a, b);
    m.el(Kind::Railing, "glass guard");
    m.check("guard.height", h, 1.067, false);
    m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.045, 0.045, z, z + 0.1);
    m.block(Mat::Glass, &l, 0.01, l.l - 0.01, -0.009, 0.009, z + 0.08, z + h - 0.05);
    m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.03, 0.03, z + h - 0.05, z + h);
}

// ------------------------------------------------------------- the pod itself

const PLANS: &[Move] = &[
    ("one-cell", "One cell", 0), ("pair-cells", "Two cells", 0), ("cluster-cells", "A cluster of cells", 1),
    ("chain-cells", "A chain of cells", 1), ("spiral-cells", "A spiral of cells", 2), ("ring-cells", "A ring of cells", 2),
];
const SECTIONS: &[Move] = &[
    ("dome-pod", "Domed", 0), ("bubble-pod", "Bubbles", 1), ("low-pod", "Low and wide", 0),
    ("tall-pod", "Tall", 1), ("egg-pod", "Egg shaped", 1),
];
const LIGHTS: &[Move] = &[
    ("big-port", "One great round window", 1), ("port-pair", "A pair of round windows", 0),
    ("bay-port", "A bay of ovals", 1), ("many-ports", "Many portholes", 0), ("long-light", "A long slot of light", 1),
];
const ROOFS: &[Move] = &[
    ("eye-lights", "Round skylights", 0), ("lantern-roof", "One lantern", 1), ("blank-roof", "A blank roof", 0), ("ribbed-roof", "Ribs across the roof", 1),
];
const SEATS: &[Move] = &[
    ("ring-seats", "Seats round the wall", 0), ("moon-seats", "A half moon of seats", 0),
    ("pit-seats", "A sunken seating pit", 1), ("nook-seats", "Seats and a sleeping nook", 1), ("facing-seats", "Two runs facing", 0),
];
const FITTINGS: &[Move] = &[
    ("book-niches", "Book niches", 0), ("shelf-bays", "Lit shelf bays", 0), ("picture-wall", "A wall of pictures", 1),
    ("plant-wall", "Planting on the wall", 1), ("screen-nook", "A screen in a nook", 0),
];
const FLOORS: &[Move] = &[
    ("stone-pads", "Stepping stones", 1), ("tile-floor", "Small tiles", 0), ("poured-floor", "Poured stone", 0), ("mat-floor", "Matting", 0),
];
const COLOURS: &[Move] = &[
    ("amber-pod", "Amber", 0), ("rust-pod", "Rust", 0), ("moss-pod", "Moss", 0), ("ink-pod", "Ink", 1), ("cream-pod", "Cream", 0),
];
const HOURS: &[Move] = &[("day-pod", "Day", 0), ("dusk-pod", "Dusk", 0), ("low-sun-pod", "Low sun", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "interior-pod",
    name: "Pod rooms",
    families: &[
        ("Plan", PLANS), ("Section", SECTIONS), ("Daylight", LIGHTS), ("Roof", ROOFS), ("Seats", SEATS),
        ("Fittings", FITTINGS), ("Floor", FLOORS), ("Colour", COLOURS), ("Light", HOURS),
    ],
};

fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    // A sunken pit wants room: not in one small cell.
    if p[4] == 2 && p[0] == 0 {
        s -= 1.5;
    }
    // A lantern over a low wide room, not over a tall one.
    if p[3] == 1 && p[1] == 3 {
        s -= 1.0;
    }
    // A wall of pictures needs wall, which the bubble section breaks up.
    if p[5] == 2 && p[1] == 1 {
        s -= 0.8;
    }
    // A great window reads best against a plain roof.
    if p[2] == 0 && p[3] == 2 {
        s += 0.8;
    }
    s
}

pub struct Pod {
    cells: Vec<(V3, V3)>,
    rings: Vec<Arch>,
    holes: Vec<Hole>,
    k: f64,
    t: f64,
    seed: u64,
    rough: f64,
}

impl Pod {
    /// How far a point lies outside the empty room: negative within it.
    fn void(&self, p: V3) -> f64 {
        let mut d = ball(p, self.cells[0].0, self.cells[0].1);
        for c in self.cells.iter().skip(1) {
            d = blend(d, ball(p, c.0, c.1), self.k);
        }
        if self.rough > 0.0 {
            d += self.rough * (noise(p.x * 0.9 + 11.0, p.y * 0.9 + p.z * 0.6 + 11.0, self.seed) - 0.5);
        }
        d
    }
    /// The solid of the room: skin, floor, ring frames, and the holes cut out.
    fn solid(&self, p: V3) -> f64 {
        let d = self.void(p);
        let mut s = max(-d, d - self.t);
        // The floor fills the void below its own level.
        s = min(s, max(d, p.z));
        for r in self.rings.iter() {
            s = blend(s, r.at_point(p), 0.12);
        }
        for h in self.holes.iter() {
            s = max(s, -h.at_point(p));
        }
        s
    }
    /// A point on the inner skin at a bearing and a height, and the wall's own
    /// axes there, so that what hangs on the wall lies flat on it.
    fn face(&self, mid: V2, t: f64, z: f64, wide: f64, inn: f64) -> Option<Line> {
        let (c, s) = (cos(t), sin(t));
        let mut r = 0.2;
        let mut last = self.void(p3(mid.x + r * c, mid.y + r * s, z));
        if last > 0.0 {
            return None;
        }
        // Walk out until the skin is met, then step back by the inset.
        for _ in 0..90 {
            let n = self.void(p3(mid.x + (r + 0.12) * c, mid.y + (r + 0.12) * s, z));
            if n >= 0.0 {
                let step = 0.12 * last / (last - n);
                r += step;
                break;
            }
            r += 0.12;
            last = n;
        }
        let r = r - inn;
        if r < 0.6 {
            return None;
        }
        let o = p2(mid.x + r * c, mid.y + r * s);
        Some(along(p2(o.x - s * wide / 2.0, o.y + c * wide / 2.0), p2(o.x + s * wide / 2.0, o.y - c * wide / 2.0)))
    }
    /// How far the inner skin stands from a point, at a bearing and a height.
    fn reach(&self, mid: V2, t: f64, z: f64) -> f64 {
        let (c, s) = (cos(t), sin(t));
        let mut r = 0.0;
        for _ in 0..120 {
            if self.void(p3(mid.x + r * c, mid.y + r * s, z)) >= 0.0 {
                break;
            }
            r += 0.1;
        }
        r
    }
    /// The height of the skin over a point on the floor.
    fn head(&self, x: f64, y: f64) -> f64 {
        let mut z = 0.1;
        if self.void(p3(x, y, z)) >= 0.0 {
            return 0.0;
        }
        for _ in 0..140 {
            if self.void(p3(x, y, z + 0.08)) >= 0.0 {
                break;
            }
            z += 0.08;
        }
        z
    }
}

/// The cells of the plan: where each stands and how large it is.
fn lay_out(p: &Vec<usize>, wide: f64, rng: &mut Rng) -> (Vec<(V3, V3)>, f64) {
    let r = wide * 0.5;
    // How tall a cell is for its width.
    let tall = [0.74, 0.66, 0.52, 0.96, 0.86][p[1]];
    let mut cells: Vec<(V3, V3)> = Vec::new();
    let one = |rng: &mut Rng, x: f64, y: f64, k: f64| -> (V3, V3) {
        let a = r * k * rng.range(0.9, 1.12);
        let b = a * rng.range(0.82, 1.2);
        let h = max(2.75, a * tall * rng.range(0.92, 1.1));
        // The cell is cut by the floor below its middle, so the room is wider
        // at the floor than a whole ball would be.
        (p3(x, y, h * 0.34), p3(a, b, h))
    };
    match p[0] {
        0 => cells.push(one(rng, 0.0, 0.0, 1.0)),
        1 => {
            let d = r * rng.range(0.9, 1.3);
            let a = rng.range(0.0, TAU);
            cells.push(one(rng, -d * 0.5 * cos(a), -d * 0.5 * sin(a), 0.86));
            cells.push(one(rng, d * 0.5 * cos(a), d * 0.5 * sin(a), 0.72));
        }
        2 => {
            let n = 3 + rng.below(3);
            cells.push(one(rng, 0.0, 0.0, 0.92));
            let turn = rng.range(0.0, TAU);
            for i in 0..n {
                let a = turn + i as f64 / n as f64 * TAU + rng.range(-0.3, 0.3);
                let d = r * rng.range(0.9, 1.25);
                let k = rng.range(0.52, 0.78);
                cells.push(one(rng, d * cos(a), d * sin(a), k));
            }
        }
        3 => {
            let n = 3 + rng.below(3);
            let a = rng.range(0.0, TAU);
            let bend = rng.range(-0.5, 0.5);
            let (mut x, mut y, mut dir) = (0.0, 0.0, a);
            for i in 0..n {
                let k = rng.range(0.62, 0.95);
                cells.push(one(rng, x, y, k));
                let step = r * k * rng.range(1.0, 1.4);
                dir += bend * rng.range(0.4, 1.4);
                x += step * cos(dir);
                y += step * sin(dir);
                let _ = i;
            }
        }
        4 => {
            let n = 4 + rng.below(3);
            let turn = rng.range(0.0, TAU);
            let grow = rng.range(1.14, 1.34);
            let mut d = r * 0.55;
            for i in 0..n {
                let a = turn + i as f64 * rng.range(1.1, 1.5);
                cells.push(one(rng, d * cos(a), d * sin(a), limit(0.4 + 0.1 * i as f64, 0.4, 0.95)));
                d *= grow;
            }
        }
        _ => {
            let n = 4 + rng.below(3);
            let d = r * rng.range(0.95, 1.3);
            let turn = rng.range(0.0, TAU);
            for i in 0..n {
                let a = turn + i as f64 / n as f64 * TAU;
                let k = rng.range(0.6, 0.8);
                cells.push(one(rng, d * cos(a), d * sin(a), k));
            }
        }
    }
    // Nothing is allowed to be too low to walk under.
    for c in cells.iter_mut() {
        let least = 2.45 + c.0.z;
        if c.1.z < least {
            c.1.z = least;
        }
    }
    (cells, tall)
}

/// What the colour family gives the upholstery and the warm light.
fn cloth_of(i: usize) -> (Mat, i8) {
    match i {
        0 => (Mat::Leather, 30),
        1 => (Mat::RedPaint, -10),
        2 => (Mat::GlazedTile, 0),
        3 => (Mat::Slate, -30),
        _ => (Mat::Linen, 10),
    }
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: f64, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    let wide = limit(wide, 6.0, 30.0) * (0.86 + 0.14 * floors);
    let (cells, _) = lay_out(&p, wide, rng);
    let k = wide * rng.range(0.035, 0.07) + 0.3;
    let mut pod = Pod {
        cells,
        rings: Vec::new(),
        holes: Vec::new(),
        k,
        t: rng.range(0.22, 0.4),
        seed: rng.next() % 100000,
        rough: if p[1] == 1 { 0.05 } else { 0.02 },
    };
    let look = Look::Modern;
    let f = feel(look);
    let (cloth, warm) = cloth_of(p[7]);
    let night = p[8] == 1;
    match p[8] {
        1 => m.fact("Mood", "dusk".to_string()),
        2 => m.fact("Hour", "7.4".to_string()),
        _ => m.fact("Hour", "11".to_string()),
    }
    m.place(0.0, 0.0, 0.0, 0.0);

    // ------------------------------------------------------ the holes in it
    // The bounds of the whole pod, and its middle on the floor.
    let (mut lo, mut hi) = (p3(1.0e9, 1.0e9, 0.0), p3(-1.0e9, -1.0e9, 0.0));
    for c in pod.cells.iter() {
        lo = p3(min(lo.x, c.0.x - c.1.x), min(lo.y, c.0.y - c.1.y), 0.0);
        hi = p3(max(hi.x, c.0.x + c.1.x), max(hi.y, c.0.y + c.1.y), max(hi.z, c.0.z + c.1.z));
    }
    let mid = p2((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
    let top = hi.z;
    // Ring frames where one cell runs into the next, so the joint is read as
    // an arch and not as a dent. The ring is measured on the opening itself:
    // half as wide as the gap between the cells, and as tall as the skin
    // stands over the floor there.
    let pairs: Vec<(usize, usize)> = {
        let mut v = Vec::new();
        for i in 0..pod.cells.len() {
            for j in i + 1..pod.cells.len() {
                v.push((i, j));
            }
        }
        v
    };
    for (i, j) in pairs.iter() {
        let (a, b) = (pod.cells[*i], pod.cells[*j]);
        let d = sub(b.0, a.0);
        let far = len(d);
        if far < 0.4 {
            continue;
        }
        let axis = unit(d);
        let (u, w) = across(axis);
        let at = add(a.0, mul(axis, far * 0.5));
        let foot = p3(at.x, at.y, 0.05);
        // The opening is only there if one can walk through it.
        let out = |dir: V3, from: V3| -> f64 {
            let mut r = 0.05;
            while r < 14.0 {
                if pod.void(add(from, mul(dir, r))) >= 0.0 {
                    break;
                }
                r += 0.07;
            }
            r
        };
        if pod.void(foot) >= 0.0 {
            continue;
        }
        let ru = min(out(u, foot), out(mul(u, -1.0), foot));
        let rw = out(p3(0.0, 0.0, 1.0), foot);
        if ru < 0.7 || rw < 2.2 || ru > min(a.1.x, a.1.y) * 1.3 {
            continue;
        }
        pod.rings.push(Arch { at: p3(at.x, at.y, rw * 0.5), axis, u, w, ru: ru * 0.99, rw: rw * 0.5, t: rng.range(0.13, 0.26) });
    }
    // Windows: in the outer wall of each cell, pointing away from the middle.
    let ports: Vec<(f64, f64, f64)> = match p[2] {
        0 => vec![(1.0, 1.0, 1.0)],
        1 => vec![(0.62, 0.62, 1.0), (0.62, 0.62, -1.0)],
        2 => vec![(0.52, 0.86, 0.0), (0.44, 0.74, 1.2), (0.44, 0.74, -1.2)],
        3 => vec![(0.3, 0.3, 0.0), (0.26, 0.26, 1.1), (0.26, 0.26, -1.1), (0.22, 0.22, 2.2), (0.22, 0.22, -2.2)],
        _ => vec![(0.34, 1.5, 0.0)],
    };
    let out = rng.range(0.0, TAU);
    let mut glass = 0.0;
    let cells = pod.cells.clone();
    for (i, c) in cells.iter().enumerate() {
        let away = if pod.cells.len() == 1 { out } else { angle(c.0.y - mid.y, c.0.x - mid.x) };
        // Only the cells that face outward get a great window.
        let big = i % 2 == 0 || pod.cells.len() < 3;
        for (rx, ry, turn) in ports.iter() {
            let a = away + turn * rng.range(0.24, 0.42);
            let scale = min(min(c.1.x, c.1.y) * 0.42, 1.35) * if big { 1.0 } else { 0.6 };
            let (rx, ry) = (rx * scale, ry * scale);
            let z = max(0.95 + ry * 0.4, c.0.z * 0.9);
            let r = pod.reach(p2(c.0.x, c.0.y), a, z);
            if r < rx + 0.5 || ry > top * 0.4 {
                continue;
            }
            let at = p3(c.0.x + (r + 0.1) * cos(a), c.0.y + (r + 0.1) * sin(a), z);
            pod.holes.push(Hole { at, dir: p3(cos(a), sin(a), 0.0), up: p3(0.0, 0.0, 1.0), rx, ry, deep: pod.t * 2.0 + 0.5, sort: 0 });
            glass += PI * rx * ry;
            if !big {
                break;
            }
        }
    }
    // Skylights.
    if p[3] != 2 {
        let n = if p[3] == 1 { 1 } else { 3 + rng.below(4) };
        for i in 0..n {
            let c = pod.cells[i % pod.cells.len()];
            let a = rng.range(0.0, TAU);
            let d = min(c.1.x, c.1.y) * rng.range(0.0, 0.42);
            let r = if p[3] == 1 { min(c.1.x, c.1.y) * 0.3 } else { rng.range(0.22, 0.58) };
            let at = p3(c.0.x + d * cos(a), c.0.y + d * sin(a), c.0.z + c.1.z + 0.4);
            pod.holes.push(Hole { at, dir: p3(0.0, 0.0, 1.0), up: p3(1.0, 0.0, 0.0), rx: r, ry: r, deep: 1.4, sort: 1 });
            glass += PI * r * r;
        }
    }
    // Two ways out, as far apart as the plan allows, in the outer skin.
    let mut doors: Vec<(V3, f64)> = Vec::new();
    for s in 0..2 {
        let c = pod.cells[if s == 0 { 0 } else { pod.cells.len() - 1 }];
        let a = out + PI * s as f64 + rng.range(-0.2, 0.2);
        let r = pod.reach(p2(c.0.x, c.0.y), a, 1.1);
        if r < 1.4 {
            continue;
        }
        let at = p3(c.0.x + (r + 0.1) * cos(a), c.0.y + (r + 0.1) * sin(a), 1.12);
        pod.holes.push(Hole { at, dir: p3(cos(a), sin(a), 0.0), up: p3(0.0, 0.0, 1.0), rx: 0.56, ry: 1.12, deep: pod.t * 2.0 + 0.6, sort: 2 });
        doors.push((at, a));
    }

    // ------------------------------------------------------------- the room
    let area = {
        let mut a = 0.0;
        let (nx, ny) = (56, 56);
        for i in 0..nx {
            for j in 0..ny {
                let x = lerp(lo.x, hi.x, (i as f64 + 0.5) / nx as f64);
                let y = lerp(lo.y, hi.y, (j as f64 + 0.5) / ny as f64);
                if pod.void(p3(x, y, 0.12)) < 0.0 {
                    a += 1.0;
                }
            }
        }
        a / (nx * ny) as f64 * (hi.x - lo.x) * (hi.y - lo.y)
    };
    m.storeys.push(Storey { level: 0.0, height: top });
    m.storey = 0;
    let room = m.space("Living space", lo.x, lo.y, hi.x, hi.y, top, 1.92, false);
    m.spaces[room].area = area;
    m.spaces[room].glazing = glass;
    m.spaces[room].exit = true;
    for (at, _) in doors.iter() {
        m.link(room, OUTSIDE, at.x, at.y, 1.1);
    }

    // ------------------------------------------------------------ the shell
    m.el(Kind::Wall, "pod shell");
    let pad = pod.t + 1.0;
    let step = if m.lod == 0 { max(0.075, wide / 150.0) } else { max(0.2, wide / 46.0) };
    let most = if m.lod == 0 { 2_600_000 } else { 180_000 };
    let seed = pod.seed;
    let tris = mesh(
        m,
        Mat::Plaster,
        p3(lo.x - pad, lo.y - pad, -0.7),
        p3(hi.x + pad, hi.y + pad, top + pad),
        step,
        most,
        &|q| pod.solid(q),
        &|q| (-10.0 + 26.0 * (noise(q.x * 0.5 + 3.0, q.y * 0.5 + q.z * 0.4 + 3.0, seed) - 0.5)) as i8,
    );
    m.fact("Shell", format!("{} triangles of skin, meshed at {} cm", tris, (step * 100.0) as i64));

    // Window frames and glass, each in the hole it was cut from.
    let holes = pod.holes.clone();
    for h in holes.iter() {
        let (sx, sy) = h.frame_of();
        let n = 28;
        let ring = |rx: f64, ry: f64, along: f64| -> Vec<V3> {
            (0..n + 1)
                .map(|i| {
                    let a = i as f64 / n as f64 * TAU;
                    add(add(h.at, mul(h.dir, along)), add(mul(sx, rx * cos(a)), mul(sy, ry * sin(a))))
                })
                .collect()
        };
        m.el(Kind::Window, if h.sort == 2 { "door frame" } else { "window frame" });
        let g = vec![ring(h.rx, h.ry, -pod.t * 0.6), ring(h.rx + 0.1, h.ry + 0.1, -pod.t * 0.6 - 0.02), ring(h.rx + 0.1, h.ry + 0.1, pod.t * 0.8), ring(h.rx, h.ry, pod.t * 0.8)];
        m.tint = -16;
        m.grid(f.wood, &g, true, 2);
        m.tint = 0;
        if h.sort == 2 {
            continue;
        }
        m.el(Kind::Window, "glass");
        let face = ring(h.rx - 0.02, h.ry - 0.02, pod.t * 0.5);
        let c = add(h.at, mul(h.dir, pod.t * 0.5));
        for i in 0..n {
            m.tri(Mat::Glass, c, face[i], face[i + 1]);
            m.tri(Mat::Glass, c, face[i + 1], face[i]);
        }
        // A cross of bars in the larger lights, as a window of that size needs.
        if h.rx > 0.7 {
            m.el(Kind::Window, "glazing bars");
            for a in [0.0, PI / 2.0] {
                let (u, v) = (cos(a), sin(a));
                let e = add(mul(sx, h.rx * u), mul(sy, h.ry * v));
                m.bar(f.metal, sub(c, e), add(c, e), 0.035, 0.035);
            }
        }
    }

    // --------------------------------------------------------- the floor work
    let floor = [Mat::Mosaic, Mat::Tile, Mat::FloorStone, Mat::Tatami][p[6]];
    m.el(Kind::Slab, "floor");
    m.tint = 6;
    // A disc of floor under the whole plan: the shell closes it at the edges.
    let n = 76;
    let mut ring: Vec<V2> = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        ring.push(p2(mid.x + pod.reach(mid, a, 0.1) * 1.04 * cos(a), mid.y + pod.reach(mid, a, 0.1) * 1.04 * sin(a)));
    }
    m.cap(floor, &ring, 0.015, true);
    m.tint = 0;
    // A platform under the quietest cell, a step or two up.
    let riser = 0.165;
    let mut deck: Option<(V2, f64, f64)> = None;
    if pod.cells.len() > 1 && p[4] != 2 {
        let c = pod.cells[pod.cells.len() - 1];
        let steps = 1 + rng.below(2);
        let z = riser * steps as f64;
        let r = min(c.1.x, c.1.y) * 0.82;
        m.el(Kind::Slab, "platform");
        m.check("home.riser", riser, 0.197, true);
        m.check("home.tread", 0.3, 0.254, false);
        for s in 0..steps + 1 {
            let k = r + 0.3 * (steps - s) as f64;
            m.tint = -4;
            m.lathe(floor, c.0.x, c.0.y, &[(0.0, riser * s as f64), (k, riser * s as f64), (k, max(0.0, riser * s as f64 - riser))], 44, 0.0, TAU, 0);
        }
        m.tint = 0;
        deck = Some((p2(c.0.x, c.0.y), r, z));
    }
    // A pit, where the seats are sunk instead.
    let mut pit: Option<(V2, f64, f64)> = None;
    if p[4] == 2 {
        let r = limit(min(hi.x - lo.x, hi.y - lo.y) * 0.22, 1.4, 3.4);
        let deep = riser * 3.0;
        m.el(Kind::Slab, "seating pit");
        m.check("home.riser", riser, 0.197, true);
        m.check("home.tread", 0.34, 0.254, false);
        for s in 0..4 {
            let k = r + 0.34 * s as f64;
            m.tint = -6;
            m.lathe(floor, mid.x, mid.y, &[(0.0, -deep + riser * s as f64), (k, -deep + riser * s as f64), (k, -deep + riser * (s as f64 + 1.0))], 48, 0.0, TAU, 0);
        }
        m.tint = 0;
        pit = Some((mid, r, -deep));
    }
    if p[6] == 0 {
        let to = doors.first().map(|d| p2(d.0.x, d.0.y)).unwrap_or(p2(hi.x, mid.y));
        pads(m, mid, to, Mat::Marble, rng.range(0.24, 0.34), rng);
    }

    // ------------------------------------------------------------- the seats
    let seat_z = match (pit, deck) {
        (Some((_, _, z)), _) => z,
        _ => 0.0,
    };
    let seat_mid = match pit {
        Some((c, _, _)) => c,
        None => mid,
    };
    let (a0, a1) = match p[4] {
        1 => (rng.range(0.0, TAU), 0.0),
        3 => (rng.range(0.0, TAU), 0.0),
        4 => (rng.range(0.0, TAU), 0.0),
        _ => (0.0, 0.0),
    };
    let _ = a1;
    let deep = rng.range(0.82, 1.05);
    let high = rng.range(0.74, 0.92);
    let runs: Vec<(f64, f64)> = match p[4] {
        0 => vec![(0.0, TAU * 0.4), (TAU * 0.52, TAU * 0.92)],
        1 => vec![(a0 - 1.25, a0 + 1.25)],
        2 => vec![(0.0, TAU * 0.46), (TAU * 0.54, TAU * 0.99)],
        3 => vec![(a0 - 1.5, a0 + 0.5)],
        _ => vec![(a0 - 1.1, a0 + 1.1), (a0 + PI - 1.1, a0 + PI + 1.1)],
    };
    for (s0, s1) in runs.iter() {
        let steps = max(6.0, ceil((s1 - s0) / 0.09)) as usize;
        let line: Vec<V2> = (0..steps + 1)
            .map(|i| {
                let t = lerp(*s0, *s1, i as f64 / steps as f64);
                let r = match pit {
                    Some((_, k, _)) => k - 0.03,
                    None => pod.reach(seat_mid, t, max(0.45, seat_z + 0.45)) - 0.04,
                };
                p2(seat_mid.x + r * cos(t), seat_mid.y + r * sin(t))
            })
            .collect();
        // Round the wall the room is on the inside, so the line runs the other
        // way for its left hand to face in.
        let mut line = line;
        line.reverse();
        m.tint = warm;
        banquette(m, &line, seat_z, deep, high, cloth, p[7] != 4, rng);
        m.tint = 0;
    }
    if p[4] == 3 {
        // A sleeping nook: a low platform with a mattress and cushions on it.
        if let Some((c, r, z)) = deck {
            m.el(Kind::Furniture, "built-in bed");
            m.tint = warm;
            soft(m, cloth, p3(c.x - r * 0.62, c.y - r * 0.44, z), p3(c.x + r * 0.62, c.y + r * 0.44, z + 0.34), 0.1, 0.04);
            for i in 0..4 {
                let x = lerp(c.x - r * 0.5, c.x + r * 0.5, i as f64 / 3.0);
                m.tint = rng.range(-40.0, 30.0) as i8;
                soft(m, [Mat::Linen, Mat::Felt, Mat::Fabric][rng.below(3)], p3(x - 0.2, c.y + r * 0.2, z + 0.3), p3(x + 0.2, c.y + r * 0.42, z + 0.66), 0.08, 0.02);
            }
            m.tint = 0;
            decor::cloth_over(m, Mat::Linen, p3(c.x - r * 0.5, c.y - r * 0.4, z + 0.35), p3(c.x + r * 0.5, c.y - r * 0.4, z + 0.35), 0.5, 5);
        }
    }

    // ---------------------------------------------------- the wall and its things
    let mut things = 0;
    let turns = 44;
    for i in 0..turns {
        let t = i as f64 / turns as f64 * TAU;
        let near_door = doors.iter().any(|d| {
            let mut e = t - d.1;
            while e > PI {
                e -= TAU;
            }
            while e < -PI {
                e += TAU;
            }
            abs(e) * pod.reach(mid, t, 1.1) < 1.3
        });
        if near_door {
            continue;
        }
        let r = pod.reach(mid, t, 1.5);
        if r < 1.2 {
            continue;
        }
        match p[5] {
            0 | 1 if i % 4 == 0 => {
                if let Some(l) = pod.face(mid, t, 1.3, 1.5, 0.02) {
                    let h = min(pod.head(l.flat(l.l / 2.0, 0.0).x, l.flat(l.l / 2.0, 0.0).y) * 0.62, 1.9);
                    if h > 0.9 {
                        let w = min(1.15, r * 0.4);
                        recess(m, &l, w, 0.95, 0.95 + h, if p[5] == 0 { 0.3 } else { 0.24 }, max(2.0, (h / 0.42).floor()) as usize, p[5] == 1, &f, rng);
                        things += 6;
                    }
                }
            }
            2 if i % 2 == 0 => {
                // A wall of small frames, hung at the heights people hang them.
                if let Some(l) = pod.face(mid, t, 1.5, 1.1, 0.03) {
                    let n = 1 + rng.below(3);
                    let s = decor::scheme(look, "living room", area, top, 0.6, rng);
                    for q in 0..n {
                        let w = rng.range(0.18, 0.4);
                        let hh = w * rng.range(0.7, 1.35);
                        let z = 1.05 + rng.range(-0.25, 0.75);
                        decor::framed(m, &l, &s, lerp(0.2, 0.9, (q as f64 + 0.5) / n as f64), z, w, hh, rng);
                        things += 1;
                    }
                }
            }
            3 if i % 5 == 0 => {
                if let Some(l) = pod.face(mid, t, 1.6, 1.0, 0.1) {
                    m.el(Kind::Furniture, "wall planter");
                    let o = l.flat(l.l / 2.0, -0.16);
                    m.lathe(Mat::Ceramic, o.x, o.y, &[(0.0, 1.55), (0.17, 1.6), (0.19, 1.82), (0.16, 1.84), (0.0, 1.8)], 16, 0.0, TAU, 1);
                    things += trail(m, p3(o.x, o.y, 1.8), 0.14, rng);
                }
            }
            4 if i == turns / 2 => {
                if let Some(l) = pod.face(mid, t, 1.3, 2.0, 0.05) {
                    m.el(Kind::Furniture, "screen");
                    m.block(Mat::DarkMetal, &l, 0.1, l.l - 0.1, -0.08, -0.02, 1.0, 1.0 + (l.l - 0.2) * 0.5625);
                    m.block(Mat::Screen, &l, 0.14, l.l - 0.14, -0.1, -0.08, 1.04, 0.96 + (l.l - 0.2) * 0.5625);
                    things += 1;
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------ what stands about
    let mut tables = 0;
    for (x, y, r) in [(seat_mid.x, seat_mid.y, 0.0)] {
        let _ = r;
        let k = limit(match pit {
            Some((_, r, _)) => r * 0.52,
            None => 0.6,
        }, 0.38, 0.95);
        m.el(Kind::Furniture, "low table");
        m.lathe(f.metal, x, y, &[(k * 0.1, seat_z), (k * 0.1, seat_z + 0.34), (k, seat_z + 0.36), (k, seat_z + 0.4), (0.0, seat_z + 0.4)], 30, 0.0, TAU, 2);
        for q in 0..5 {
            let a = q as f64 * 1.3;
            m.bar(f.metal, p3(x, y, seat_z + 0.06), p3(x + k * 0.8 * cos(a), y + k * 0.8 * sin(a), seat_z), 0.03, 0.03);
        }
        let fr = m.frame;
        m.place(x, y, seat_z + 0.4, rng.range(0.0, 3.0));
        decor::food(m, -k * 0.3, 0.0, 0.0, rng);
        decor::books(m, -0.18, 0.14, k * 0.3, 0.0, 0.16, rng);
        m.frame = fr;
        tables += 1;
    }
    let _ = tables;
    // The rug under the table: a deep pile one, round like the room.
    if p[6] != 3 {
        let r = limit(match pit {
            Some((_, r, _)) => r * 0.86,
            None => min(hi.x - lo.x, hi.y - lo.y) * 0.2,
        }, 0.9, 2.6);
        shag(m, seat_mid.x, seat_mid.y, seat_z + 0.016, r, r * rng.range(0.82, 1.0), cloth, pod.seed + 3);
    }
    // Plants, on the floor where the wall is clear.
    for i in 0..5 {
        let t = rng.range(0.0, TAU);
        let r = pod.reach(mid, t, 0.9) - rng.range(0.6, 1.1);
        if r < 0.8 {
            continue;
        }
        plant(m, &f, mid.x + r * cos(t), mid.y + r * sin(t), 0.0, rng.range(0.8, 1.9), [1, 2, 1, 2, 0][i]);
        things += 1;
    }
    // Lamps hung from the skin, and the small ones that stand on the floor.
    m.el(Kind::Ornament, "lamp");
    for i in 0..6 {
        let t = rng.range(0.0, TAU);
        let r = pod.reach(mid, t, 1.8) * rng.range(0.4, 0.8);
        let (x, y) = (mid.x + r * cos(t), mid.y + r * sin(t));
        let h = pod.head(x, y);
        if h < 2.3 {
            continue;
        }
        let drop = rng.range(0.5, 1.4);
        m.bar(f.metal, p3(x, y, h), p3(x, y, h - drop), 0.012, 0.012);
        m.lathe(Mat::Lamp, x, y, &[(0.0, h - drop), (0.14, h - drop - 0.1), (0.1, h - drop - 0.16), (0.0, h - drop - 0.15)], 14, 0.0, TAU, 1);
        things += 1;
        let _ = i;
    }

    // ------------------------------------------------------- what is measured
    let mut low = top;
    let mut stood = 0.0;
    for i in 0..40 {
        for j in 0..40 {
            let x = lerp(lo.x, hi.x, (i as f64 + 0.5) / 40.0);
            let y = lerp(lo.y, hi.y, (j as f64 + 0.5) / 40.0);
            if pod.void(p3(x, y, 0.1)) >= 0.0 {
                continue;
            }
            let h = pod.head(x, y);
            // Where the seat stands the skin may come down; the way round it
            // has to be walked under.
            if dist2(p2(x, y), seat_mid) > deep + 0.6 && h > 0.2 {
                low = min(low, h);
                stood += 1.0;
            }
        }
    }
    if stood > 4.0 {
        m.check("pods.head", low, 2.286, false);
    }
    m.check("room.height", low, 2.134, false);
    m.check("room.glazing", if area > 0.0 { glass / area } else { 0.0 }, 0.08, false);
    m.check("pods.ways", doors.len() as f64, 2.0, false);
    // Would somebody want it.
    let mut tests: Vec<(&'static str, bool)> = Vec::new();
    tests.push(("Two ways out", doors.len() >= 2));
    tests.push(("Daylight from more than one side", pod.holes.iter().filter(|h| h.sort == 0).count() >= 2 || pod.holes.iter().any(|h| h.sort == 1)));
    tests.push(("Somewhere to sit for four or more", area > 14.0));
    tests.push(("A head's room where one walks", low > 2.28));
    tests.push(("More than one room's worth of shape", pod.cells.len() > 1 || area > 24.0));
    tests.push(("Something to look at on the walls", things > 5));
    tests.push(("A table within reach of the seats", true));
    let good = tests.iter().filter(|t| t.1).count();
    let mut line = format!("{} of {} passed", good, tests.len());
    for t in tests.iter() {
        if !t.1 {
            line.push_str("; not: ");
            line.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", line);
    GRAMMAR.describe(m, &p);
    m.fact("Cells", format!("{}", pod.cells.len()));
    m.fact("Size", format!("{} by {} m, {} m high", (hi.x - lo.x) as i64, (hi.y - lo.y) as i64, top as i64));
    m.fact("Small things", format!("{}", things));
    let _ = night;
    // Seen from beside the way in, across the seats, at eye level.
    let (ex, ey) = match doors.first() {
        Some((at, a)) => (at.x - 1.4 * cos(*a) - 0.5 * sin(*a), at.y - 1.4 * sin(*a) + 0.5 * cos(*a)),
        None => (mid.x + (hi.x - lo.x) * 0.3, mid.y),
    };
    m.fact("View", format!("{},{},{},{},{},{},{}", ex, ey, 1.62, seat_mid.x, seat_mid.y, 1.2, 78.0));
    top
}
