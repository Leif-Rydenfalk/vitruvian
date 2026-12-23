//! Outlines made of rectangles: what a storey covers, what stands over what,
//! where the edges run, and which wings a roof can follow.

use crate::math::*;

pub type R = [f64; 4];

/// A plane cut into cells, each with a small label. Label 0 is open air.
pub struct Map {
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    pub v: Vec<u8>,
}

/// An edge between two labels. `q` is the way it faces: 0 south, 1 east,
/// 2 north, 3 west.
#[derive(Clone, Copy)]
pub struct Edge {
    pub q: usize,
    pub pos: f64,
    pub lo: f64,
    pub hi: f64,
}
impl Edge {
    /// Its ends, with the outside on the right hand.
    pub fn ends(&self) -> (V2, V2) {
        match self.q {
            0 => (p2(self.lo, self.pos), p2(self.hi, self.pos)),
            1 => (p2(self.pos, self.lo), p2(self.pos, self.hi)),
            2 => (p2(self.hi, self.pos), p2(self.lo, self.pos)),
            _ => (p2(self.pos, self.hi), p2(self.pos, self.lo)),
        }
    }
}

fn tidy(v: &mut Vec<f64>) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v[j - 1] > v[j] {
            v.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut out: Vec<f64> = Vec::new();
    for x in v.iter() {
        let near = match out.last() {
            Some(l) => *x - *l < 1e-4,
            None => false,
        };
        if !near {
            out.push(*x);
        }
    }
    *v = out;
}

impl Map {
    /// Paints rectangles in order, later ones over earlier ones.
    pub fn new(paint: &[(R, u8)]) -> Map {
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for (r, _) in paint.iter() {
            xs.push(r[0]);
            xs.push(r[2]);
            ys.push(r[1]);
            ys.push(r[3]);
        }
        tidy(&mut xs);
        tidy(&mut ys);
        let (n, m) = (xs.len().max(1) - 1, ys.len().max(1) - 1);
        let mut v = vec![0; n * m];
        for (r, l) in paint.iter() {
            for j in 0..m {
                for i in 0..n {
                    let (x, y) = ((xs[i] + xs[i + 1]) / 2.0, (ys[j] + ys[j + 1]) / 2.0);
                    if x > r[0] && x < r[2] && y > r[1] && y < r[3] {
                        v[j * n + i] = *l;
                    }
                }
            }
        }
        Map { xs, ys, v }
    }

    fn wide(&self) -> usize {
        self.xs.len().max(1) - 1
    }
    fn tall(&self) -> usize {
        self.ys.len().max(1) - 1
    }
    fn has(&self, i: i64, j: i64, mask: u32) -> bool {
        let (n, m) = (self.wide() as i64, self.tall() as i64);
        let l = if i < 0 || j < 0 || i >= n || j >= m { 0 } else { self.v[(j * n + i) as usize] };
        mask & (1 << l) != 0
    }

    /// The part with one of these labels, as few rectangles.
    pub fn tiles(&self, mask: u32) -> Vec<R> {
        let (n, m) = (self.wide(), self.tall());
        let mut used = vec![false; n * m];
        let mut out = Vec::new();
        for j in 0..m {
            for i in 0..n {
                if used[j * n + i] || !self.has(i as i64, j as i64, mask) {
                    continue;
                }
                let mut a = i + 1;
                while a < n && !used[j * n + a] && self.has(a as i64, j as i64, mask) {
                    a += 1;
                }
                let mut b = j + 1;
                loop {
                    if b >= m {
                        break;
                    }
                    let mut whole = true;
                    for k in i..a {
                        whole = whole && !used[b * n + k] && self.has(k as i64, b as i64, mask);
                    }
                    if !whole {
                        break;
                    }
                    b += 1;
                }
                for y in j..b {
                    for x in i..a {
                        used[y * n + x] = true;
                    }
                }
                out.push([self.xs[i], self.ys[j], self.xs[a], self.ys[b]]);
            }
        }
        out
    }

    /// Edges where a label in `a` meets one in `b`, joined into long runs.
    pub fn edges(&self, a: u32, b: u32) -> Vec<Edge> {
        let (n, m) = (self.wide() as i64, self.tall() as i64);
        let mut out: Vec<Edge> = Vec::new();
        for q in 0..4 {
            let (lines, along) = if q % 2 == 0 { (m, n) } else { (n, m) };
            for l in 0..lines {
                let mut open = false;
                for k in 0..along {
                    let (i, j) = if q % 2 == 0 { (k, l) } else { (l, k) };
                    let (oi, oj) = match q {
                        0 => (i, j - 1),
                        1 => (i + 1, j),
                        2 => (i, j + 1),
                        _ => (i - 1, j),
                    };
                    if !self.has(i, j, a) || !self.has(oi, oj, b) {
                        open = false;
                        continue;
                    }
                    let k = k as usize;
                    let l = l as usize;
                    let (lo, hi) = if q % 2 == 0 { (self.xs[k], self.xs[k + 1]) } else { (self.ys[k], self.ys[k + 1]) };
                    let pos = match q {
                        0 => self.ys[l],
                        1 => self.xs[l + 1],
                        2 => self.ys[l + 1],
                        _ => self.xs[l],
                    };
                    if open {
                        let at = out.len() - 1;
                        out[at].hi = hi;
                    } else {
                        out.push(Edge { q, pos, lo, hi });
                        open = true;
                    }
                }
            }
        }
        out
    }

    /// The rectangles that cannot grow, largest first, until they cover all.
    /// These are the wings that roofs follow.
    pub fn wings(&self, mask: u32) -> Vec<R> {
        let (n, m) = (self.wide(), self.tall());
        let mut all: Vec<(f64, [usize; 4])> = Vec::new();
        for j0 in 0..m {
            for i0 in 0..n {
                let mut most = n;
                for j1 in j0..m {
                    let mut i = i0;
                    while i < most && self.has(i as i64, j1 as i64, mask) {
                        i += 1;
                    }
                    most = i;
                    if most == i0 {
                        break;
                    }
                    let a = (self.xs[most] - self.xs[i0]) * (self.ys[j1 + 1] - self.ys[j0]);
                    all.push((a, [i0, j0, most, j1 + 1]));
                }
            }
        }
        for i in 1..all.len() {
            let mut j = i;
            while j > 0 && all[j - 1].0 < all[j].0 {
                all.swap(j - 1, j);
                j -= 1;
            }
        }
        let mut done = vec![false; n * m];
        let mut out = Vec::new();
        for (_, c) in all.iter() {
            let mut new = false;
            for j in c[1]..c[3] {
                for i in c[0]..c[2] {
                    new = new || !done[j * n + i];
                }
            }
            if !new {
                continue;
            }
            for j in c[1]..c[3] {
                for i in c[0]..c[2] {
                    done[j * n + i] = true;
                }
            }
            out.push([self.xs[c[0]], self.ys[c[1]], self.xs[c[2]], self.ys[c[3]]]);
        }
        out
    }
}

/// The outline of some rectangles, moved out by `d`.
pub fn grown(tiles: &Vec<R>, d: f64) -> Map {
    let mut paint = Vec::new();
    for t in tiles.iter() {
        paint.push(([t[0] - d, t[1] - d, t[2] + d, t[3] + d], 1u8));
    }
    Map::new(&paint)
}

/// How far a point is from a rectangle.
pub fn gap(r: &R, x: f64, y: f64) -> f64 {
    let dx = max(max(r[0] - x, x - r[2]), 0.0);
    let dy = max(max(r[1] - y, y - r[3]), 0.0);
    root(dx * dx + dy * dy)
}

/// One stretch of a building's axis: straight if `k` is 0, else an arc.
#[derive(Clone, Copy)]
pub struct Arc {
    pub s: f64,
    pub x: f64,
    pub y: f64,
    pub a: f64,
    pub k: f64,
}

/// An axis from stretches of (length, turn in radians), with the plan's
/// middle at the origin. Plans are drawn straight and laid along it.
pub fn axis(from: f64, parts: &[(f64, f64)]) -> Vec<Arc> {
    let mut out = vec![Arc { s: from, x: 0.0, y: 0.0, a: 0.0, k: 0.0 }];
    let mut at = Arc { s: from, x: 0.0, y: 0.0, a: 0.0, k: 0.0 };
    for (l, turn) in parts.iter() {
        at.k = if *l > 1e-6 { *turn / *l } else { 0.0 };
        out.push(at);
        let (p, a) = walk(&at, *l, 0.0);
        at = Arc { s: at.s + *l, x: p.x, y: p.y, a, k: 0.0 };
    }
    out.push(at);
    let (o, a) = follow(&out, 0.0, 0.0);
    let (c, s) = (cos(-a), sin(-a));
    for q in out.iter_mut() {
        let (x, y) = (q.x - o.x, q.y - o.y);
        q.x = c * x - s * y;
        q.y = s * x + c * y;
        q.a -= a;
    }
    out
}
fn walk(q: &Arc, d: f64, v: f64) -> (V2, f64) {
    let h = q.a + q.k * d;
    let (x, y) = if q.k < 1e-9 && q.k > -1e-9 {
        (q.x + d * cos(q.a), q.y + d * sin(q.a))
    } else {
        (q.x + (sin(h) - sin(q.a)) / q.k, q.y - (cos(h) - cos(q.a)) / q.k)
    };
    (p2(x - v * sin(h), y + v * cos(h)), h)
}
/// Where the plan's point (u, v) lies, and the way the axis runs there.
pub fn follow(axis: &Vec<Arc>, u: f64, v: f64) -> (V2, f64) {
    let mut i = 0;
    while i + 1 < axis.len() && u >= axis[i + 1].s {
        i += 1;
    }
    walk(&axis[i], u - axis[i].s, v)
}
