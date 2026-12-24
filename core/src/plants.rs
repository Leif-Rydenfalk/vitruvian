//! Trees, hedges and beds. Leaves are real little faces, with normals that
//! lean out of the crown, so that light falls through them.

use crate::math::*;
use crate::model::*;

fn away(rng: &mut Rng) -> V3 {
    loop {
        let v = p3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        let l = len(v);
        if l < 1.0 && l > 0.05 {
            return v;
        }
    }
}

impl Model {
    /// A tapering branch between two points.
    pub fn limb(&mut self, m: Mat, a: V3, b: V3, ra: f64, rb: f64, seg: usize) {
        let d = unit(sub(b, a));
        let u = unit(cross(d, if d.z > 0.9 || d.z < -0.9 { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) }));
        let v = cross(d, u);
        let ring = |i: usize| -> V3 {
            let t = i as f64 / seg as f64 * TAU;
            add(mul(u, cos(t)), mul(v, sin(t)))
        };
        for i in 0..seg {
            let (p, q) = (ring(i), ring(i + 1));
            let (a0, a1) = (add(a, mul(p, ra)), add(a, mul(q, ra)));
            let (b0, b1) = (add(b, mul(p, rb)), add(b, mul(q, rb)));
            self.tri_n(m, a0, a1, b1, p, q, q);
            self.tri_n(m, a0, b1, b0, p, q, p);
        }
    }

    /// One leaf, or a spray of them seen from far away.
    pub fn leaf(&mut self, m: Mat, at: V3, out: V3, size: f64, rng: &mut Rng) {
        let along = unit(add(away(rng), mul(out, 0.5)));
        let side = unit(cross(along, away(rng)));
        let n = unit(add(out, mul(unit(cross(along, side)), 0.55)));
        let (a, c) = (sub(at, mul(along, size * 0.5)), add(at, mul(along, size * 0.5)));
        let (b, d) = (add(at, mul(side, size * 0.3)), sub(at, mul(side, size * 0.3)));
        self.tint = rng.range(-95.0, 80.0) as i8;
        self.tri_n(m, a, b, c, n, n, n);
        self.tri_n(m, a, c, d, n, n, n);
    }

    fn branch(&mut self, from: V3, way: V3, l: f64, r: f64, left: usize, tips: &mut Vec<V3>, rng: &mut Rng) {
        let mid = add(from, add(mul(way, l * 0.55), mul(away(rng), l * 0.07)));
        let end = add(mid, mul(unit(add(way, add(mul(away(rng), 0.35), p3(0.0, 0.0, 0.18)))), l * 0.5));
        let seg = if left > 1 { 8 } else { 5 };
        self.limb(Mat::DarkTimber, from, mid, r, r * 0.8, seg);
        self.limb(Mat::DarkTimber, mid, end, r * 0.8, r * 0.58, seg);
        if left == 0 {
            tips.push(mid);
            tips.push(end);
            return;
        }
        if left == 1 {
            tips.push(end);
        }
        let n = if left > 1 { 3 } else { 3 + rng.below(2) };
        let turn = rng.range(0.0, TAU);
        for i in 0..n {
            let a = turn + i as f64 * TAU / n as f64 + rng.range(-0.35, 0.35);
            let lean = rng.range(0.55, 1.0);
            let u = unit(cross(way, p3(0.31, 0.87, 0.12)));
            let v = cross(way, u);
            let go = unit(add(way, mul(add(mul(u, cos(a)), mul(v, sin(a))), lean)));
            self.branch(if i == 0 { end } else { add(mid, mul(sub(end, mid), rng.range(0.3, 1.0))) }, go, l * rng.range(0.62, 0.8), r * 0.55, left - 1, tips, rng);
        }
    }

    /// `sort` 0 is broad, 1 is a conifer, 2 a palm.
    pub fn tree(&mut self, x: f64, y: f64, z: f64, h: f64, sort: u8, rng: &mut Rng) {
        self.el(Kind::Tree, "tree");
        let old = self.tint;
        let near = self.leaves > 1000;
        let foot = p3(x, y, z - 0.3);
        if sort == 2 {
            let mut p = foot;
            for i in 0..7 {
                let q = add(p, p3(rng.range(-0.04, 0.04) * h * 0.3, 0.02 * h * 0.3, h * 0.92 / 7.0));
                self.limb(Mat::DarkTimber, p, q, 0.2 - 0.012 * i as f64, 0.18 - 0.012 * i as f64, 8);
                p = q;
            }
            let fronds = if near { 18 } else { 9 };
            for i in 0..fronds {
                let a = i as f64 * 2.399;
                let rise = 0.75 - 1.1 * i as f64 / fronds as f64;
                let l = 0.26 * h + 0.9;
                let mut q = p;
                let steps = if near { 9 } else { 3 };
                for k in 0..steps {
                    let t = k as f64 / steps as f64;
                    let e = add(q, mul(unit(p3(cos(a), sin(a), rise - 1.7 * t)), l / steps as f64));
                    self.limb(Mat::Leaf, q, e, 0.02, 0.015, 3);
                    let wide = l * 0.2 * (1.05 - t) + 0.08;
                    for s in [-1.0, 1.0] {
                        for j in 0..(if near { 3 } else { 1 }) {
                            let o = add(q, mul(sub(e, q), j as f64 / 3.0));
                            let tip = add(o, p3(-s * sin(a) * wide + cos(a) * 0.12, s * cos(a) * wide + sin(a) * 0.12, -0.3 * wide));
                            self.tint = rng.range(-60.0, 60.0) as i8;
                            let far = add(o, mul(sub(e, q), if near { 0.3 } else { 0.9 }));
                            self.tri(Mat::Leaf, o, tip, far);
                        }
                    }
                    q = e;
                }
            }
            self.tint = old;
            return;
        }
        let r = h * 0.016 + 0.05;
        if sort == 1 {
            self.limb(Mat::DarkTimber, foot, p3(x, y, z + h * 0.97), r * 1.2, 0.02, 7);
            let rows = if near { 26 } else { 8 };
            for i in 0..rows {
                let t = i as f64 / rows as f64;
                let base = z + h * (0.1 + 0.87 * t);
                let l = h * 0.2 * (1.03 - t) * rng.range(0.85, 1.1);
                let arms = if near { 9 } else { 6 };
                for j in 0..arms {
                    let a = (j as f64 + 0.5 * (i % 2) as f64) / arms as f64 * TAU + rng.range(-0.15, 0.15);
                    let way = unit(p3(cos(a), sin(a), 0.15 - 0.5 * (1.0 - t)));
                    let sprays = if near { 9 } else { 1 };
                    for k in 0..sprays {
                        let q = add(p3(x, y, base), mul(way, l * (k as f64 + 0.7) / sprays as f64));
                        let wide = if near { 0.16 + 0.05 * h * 0.2 } else { l * 0.45 };
                        let side = p3(-sin(a), cos(a), 0.0);
                        let long = l / sprays as f64 * 1.6;
                        for s in [-1.0, 1.0] {
                            self.tint = rng.range(-110.0, 20.0) as i8;
                            let n = unit(p3(cos(a) * 0.7, sin(a) * 0.7, 0.75));
                            let tip = add(add(q, mul(side, s * wide)), add(mul(way, long * 0.6), p3(0.0, 0.0, -wide * 0.5)));
                            self.tri_n(Mat::Leaf, q, tip, add(q, mul(way, long)), n, n, n);
                        }
                    }
                }
            }
            self.tint = old;
            return;
        }
        let mut tips: Vec<V3> = Vec::new();
        if near {
            let top = add(foot, p3(rng.range(-0.03, 0.03) * h, rng.range(-0.03, 0.03) * h, h * rng.range(0.27, 0.33)));
            self.limb(Mat::DarkTimber, foot, add(foot, p3(0.0, 0.0, 0.45)), r * 1.9, r * 1.2, 10);
            self.limb(Mat::DarkTimber, add(foot, p3(0.0, 0.0, 0.45)), top, r * 1.2, r, 10);
            self.branch(top, p3(0.0, 0.0, 1.0), h * 0.24, r * 0.9, 3, &mut tips, rng);
            let turn = rng.range(0.0, TAU);
            for i in 0..4 {
                let a = turn + i as f64 * 1.571 + rng.range(-0.3, 0.3);
                self.branch(top, unit(p3(cos(a), sin(a), rng.range(0.5, 0.95))), h * 0.22, r * 0.62, 2, &mut tips, rng);
            }
        } else {
            let top = p3(x, y, z + h * 0.5);
            self.limb(Mat::DarkTimber, foot, top, r * 1.2, r * 0.6, 5);
            for _ in 0..16 {
                let v = away(rng);
                tips.push(p3(x + v.x * h * 0.27, y + v.y * h * 0.27, z + h * 0.67 + v.z * h * 0.24));
            }
        }
        let heart = p3(x, y, z + h * 0.6);
        let n = if self.leaves > 0 { self.leaves } else { 84 };
        // A crowded scene has fewer and larger leaves on each new tree.
        let crowd = self.bufs[Mat::Leaf as usize].pos.len() / 9 + self.spared_leaves;
        let n = if n > 120 && crowd > 1_200_000 { n / 12 } else if n > 120 && crowd > 900_000 { n / 4 } else if n > 120 && crowd > 500_000 { n / 2 } else { n };
        let size = if near { (0.15 + 0.004 * h) * min(1.5, root(4500.0 / n as f64)) } else { h * 0.13 * root(84.0 / n as f64) };
        let spread = if near { h * 0.055 + 0.1 } else { h * 0.09 };
        for i in 0..n {
            let t = tips[i % tips.len()];
            let at = add(t, mul(away(rng), spread * 1.5));
            let out = unit(add(sub(at, heart), p3(0.0, 0.0, h * 0.08)));
            self.leaf(Mat::Leaf, at, out, size * rng.range(0.75, 1.3), rng);
        }
        self.tint = old;
    }

    /// A clump of grass or strap leaves that arch outwards.
    pub fn tuft(&mut self, x: f64, y: f64, z: f64, h: f64, n: usize, mat: Mat, rng: &mut Rng) {
        let up = p3(0.0, 0.0, 1.0);
        for _ in 0..n {
            let a = rng.range(0.0, TAU);
            let (c, s) = (cos(a), sin(a));
            let lean = rng.range(0.15, 0.75) * h;
            let k = h * rng.range(0.7, 1.05);
            let w = 0.006 + 0.008 * h;
            let r = rng.range(0.0, 0.1) * h;
            let mut old = p3(x + r * c, y + r * s, z);
            for i in 1..4 {
                let t = i as f64 / 3.0;
                let now = p3(x + (r + lean * t * t) * c, y + (r + lean * t * t) * s, z + k * (t - 0.28 * t * t * lean / h));
                let (p, q) = (w * (1.0 - (t - 0.333) * 0.7), if i == 3 { 0.0 } else { w * (1.0 - t * 0.7) });
                let side = p3(-s, c, 0.0);
                let nn = unit(add(up, p3(c * 0.5, s * 0.5, 0.0)));
                let (a0, a1) = (add(old, mul(side, -p)), add(old, mul(side, p)));
                let (b0, b1) = (add(now, mul(side, -q)), add(now, mul(side, q)));
                self.tri_n(mat, a0, a1, b1, nn, nn, nn);
                if i < 3 {
                    self.tri_n(mat, a0, b1, b0, nn, nn, nn);
                }
                old = now;
            }
        }
    }

    /// A clipped hedge or a loose shrub, as leaves over a dark core.
    pub fn shrub(&mut self, r: [f64; 4], z: f64, h: f64, loose: f64, flower: Option<Mat>, rng: &mut Rng) {
        self.el(Kind::Tree, "shrub");
        let old = self.tint;
        let (w, d) = (r[2] - r[0], r[3] - r[1]);
        let c = p3((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0, z + h * 0.45);
        self.tint = -120;
        let k = 0.12 + loose * 0.2;
        self.cube(Mat::Leaf, r[0] + w * k, r[1] + d * k, z - 0.05, r[2] - w * k, r[3] - d * k, z + h * (1.0 - k));
        let skin = 2.0 * (w + d) * h + w * d;
        let n = if self.leaves > 1000 { min(skin * 330.0, 9000.0) } else { min(skin * 14.0, 300.0) } as usize;
        let size = if self.leaves > 1000 { 0.075 } else { 0.4 };
        for _ in 0..n {
            // A point on the skin of a box, drawn in towards a ball if loose.
            let v = p3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
            let pick = rng.unit() * skin;
            let q = if pick < w * d { p3(v.x, v.y, 1.0) } else if pick < w * d + 2.0 * w * h { p3(v.x, if v.y > 0.0 { 1.0 } else { -1.0 }, v.z) } else { p3(if v.x > 0.0 { 1.0 } else { -1.0 }, v.y, v.z) };
            let ball = unit(q);
            let e = add(mul(q, 1.0 - loose), mul(ball, loose * rng.range(0.85, 1.1)));
            let at = p3(c.x + e.x * w / 2.0, c.y + e.y * d / 2.0, z + h * 0.5 + e.z * h * 0.5);
            let bloom = flower.is_some() && e.z > -0.1 && rng.chance(0.16);
            let m = if bloom { flower.unwrap_or(Mat::Leaf) } else { Mat::Leaf };
            self.leaf(m, at, unit(add(ball, p3(0.0, 0.0, 0.3))), size * rng.range(0.7, 1.3), rng);
        }
        self.tint = old;
    }
}
