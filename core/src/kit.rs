//! Parts that every tradition shares: walls with openings, roofs, columns,
//! arches, stairs, lifts, rails, trees and furniture.

use crate::math::*;
use crate::model::*;
use crate::rules;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Top {
    Flat,
    Round,
    Pointed,
    Segment,
    Ogee,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fill {
    /// Panes across and up.
    Window(u8, u8),
    Door,
    Void,
    Lattice,
}

#[derive(Clone, Copy)]
pub struct Open {
    /// Centre along the wall.
    pub u: f64,
    pub w: f64,
    pub sill: f64,
    pub head: f64,
    pub top: Top,
    pub fill: Fill,
}

pub fn window(u: f64, w: f64, sill: f64, head: f64) -> Open {
    Open { u, w, sill, head, top: Top::Flat, fill: Fill::Window(2, 2) }
}
pub fn door(u: f64, w: f64, head: f64) -> Open {
    Open { u, w, sill: 0.0, head, top: Top::Flat, fill: Fill::Door }
}
pub fn void(u: f64, w: f64, sill: f64, head: f64, top: Top) -> Open {
    Open { u, w, sill, head, top, fill: Fill::Void }
}

/// How far an arch rises above its springing.
pub fn arch_rise(top: Top, w: f64) -> f64 {
    match top {
        Top::Flat => 0.0,
        Top::Round => w * 0.5,
        Top::Pointed => w * 0.8660254,
        Top::Segment => w * 0.16,
        Top::Ogee => w * 0.72,
    }
}

/// Height above the springing at `t` in [-1, 1] across the arch.
pub fn arch_at(top: Top, w: f64, t: f64) -> f64 {
    let s = if t < 0.0 { -t } else { t };
    match top {
        Top::Flat => 0.0,
        Top::Round => w * 0.5 * root(1.0 - s * s),
        Top::Pointed => {
            let x = 0.5 + s * 0.5;
            w * root(1.0 - x * x)
        }
        Top::Segment => w * 0.16 * (1.0 - s * s),
        Top::Ogee => {
            let body = 0.46 * root(1.0 - s * s);
            let tip = if s < 0.35 { (1.0 - s / 0.35) * (1.0 - s / 0.35) * 0.26 } else { 0.0 };
            w * (body + tip)
        }
    }
}

/// A wall's own axes: along, outward (right of the direction of travel), up.
#[derive(Clone, Copy)]
pub struct Line {
    pub o: V2,
    pub dx: f64,
    pub dy: f64,
    pub l: f64,
}
pub fn along(a: V2, b: V2) -> Line {
    let l = max(dist2(a, b), 1e-9);
    Line { o: a, dx: (b.x - a.x) / l, dy: (b.y - a.y) / l, l }
}
impl Line {
    pub fn at(&self, u: f64, v: f64, z: f64) -> V3 {
        p3(self.o.x + self.dx * u + self.dy * v, self.o.y + self.dy * u - self.dx * v, z)
    }
    pub fn flat(&self, u: f64, v: f64) -> V2 {
        p2(self.o.x + self.dx * u + self.dy * v, self.o.y + self.dy * u - self.dx * v)
    }
}

impl Model {
    /// A box in a wall's axes.
    pub fn block(&mut self, m: Mat, l: &Line, u0: f64, u1: f64, v0: f64, v1: f64, z0: f64, z1: f64) {
        if u1 - u0 < 1e-5 || v1 - v0 < 1e-5 || z1 - z0 < 1e-5 {
            return;
        }
        self.hexa(m, [
            l.at(u0, v1, z0), l.at(u1, v1, z0), l.at(u1, v0, z0), l.at(u0, v0, z0),
            l.at(u0, v1, z1), l.at(u1, v1, z1), l.at(u1, v0, z1), l.at(u0, v0, z1),
        ]);
    }

    /// A wall from `a` to `b` with its outside on the right. Openings are
    /// given in order along it, and do not overlap.
    pub fn wall(&mut self, kind: Kind, m: Mat, a: V2, b: V2, z0: f64, h: f64, t: f64, opens: &[Open]) {
        let l = along(a, b);
        let t = self.stouten(a, b, t);
        self.el(kind, kind_info(kind).0);
        let z1 = z0 + h;
        let (v0, v1) = (-t / 2.0, t / 2.0);
        if self.lod > 0 {
            self.block(m, &l, 0.0, l.l, v0, v1, z0, z1);
            for o in opens.iter() {
                let mat = match o.fill {
                    Fill::Door => Mat::DoorWood,
                    Fill::Void => Mat::Interior,
                    _ => Mat::Glass,
                };
                let spring = z0 + o.head - arch_rise(o.top, o.w);
                let (u0, u1) = (o.u - o.w / 2.0, o.u + o.w / 2.0);
                let v = v1 + 0.02;
                self.quad(mat, l.at(u0, v, z0 + o.sill), l.at(u1, v, z0 + o.sill), l.at(u1, v, spring), l.at(u0, v, spring));
                if o.top != Top::Flat {
                    for i in 0..4 {
                        let (t0, t1) = (i as f64 / 2.0 - 1.0, (i + 1) as f64 / 2.0 - 1.0);
                        let (c0, c1) = (o.u + t0 * o.w / 2.0, o.u + t1 * o.w / 2.0);
                        self.quad(mat, l.at(c0, v, spring), l.at(c1, v, spring),
                            l.at(c1, v, spring + arch_at(o.top, o.w, t1)), l.at(c0, v, spring + arch_at(o.top, o.w, t0)));
                    }
                }
            }
            if self.plain {
                self.veil = kind == Kind::CurtainWall || m == Mat::Glass || h < 1.9;
                let mut u = 0.0;
                for o in opens.iter() {
                    let (u0, u1) = (o.u - o.w / 2.0, o.u + o.w / 2.0);
                    self.line(0, l.flat(u, 0.0), l.flat(u0, 0.0), t);
                    self.line(if o.fill == Fill::Door { 2 } else { 1 }, l.flat(u0, 0.0), l.flat(u1, 0.0), t);
                    u = u1;
                }
                self.line(0, l.flat(u, 0.0), l.flat(l.l, 0.0), t);
                self.veil = false;
            }
            return;
        }
        self.veil = kind == Kind::CurtainWall || m == Mat::Glass || h < 1.9;
        let mut layers = vec![(m, v0, v1)];
        if let (Some(inner), Kind::Wall) = (self.lining, kind) {
            layers = vec![(m, 0.0, v1), (inner, v0, 0.0)];
        }
        let mut u = 0.0;
        for o in opens.iter() {
            let (u0, u1) = (o.u - o.w / 2.0, o.u + o.w / 2.0);
            for (m, v0, v1) in layers.iter() {
                self.block(*m, &l, u, u0, *v0, *v1, z0, z1);
            }
            self.line(0, l.flat(u, 0.0), l.flat(u0, 0.0), t);
            let code = match o.fill {
                Fill::Window(_, _) | Fill::Lattice => 1,
                Fill::Void => 4,
                _ => 2,
            };
            self.line(code, l.flat(u0, 0.0), l.flat(u1, 0.0), t);
            for (m, v0, v1) in layers.iter() {
                let (m, v0, v1) = (*m, *v0, *v1);
                self.block(m, &l, u0, u1, v0, v1, z0, z0 + o.sill);
                if o.top == Top::Flat {
                    self.block(m, &l, u0, u1, v0, v1, z0 + o.head, z1);
                } else {
                    let spring = z0 + o.head - arch_rise(o.top, o.w);
                    let n = 14;
                    for i in 0..n {
                        let t0 = i as f64 / n as f64 * 2.0 - 1.0;
                        let t1 = (i + 1) as f64 / n as f64 * 2.0 - 1.0;
                        let (c0, c1) = (o.u + t0 * o.w / 2.0, o.u + t1 * o.w / 2.0);
                        let (h0, h1) = (spring + arch_at(o.top, o.w, t0), spring + arch_at(o.top, o.w, t1));
                        self.hexa(m, [
                            l.at(c0, v1, h0), l.at(c1, v1, h1), l.at(c1, v0, h1), l.at(c0, v0, h0),
                            l.at(c0, v1, z1), l.at(c1, v1, z1), l.at(c1, v0, z1), l.at(c0, v0, z1),
                        ]);
                    }
                }
            }
            u = u1;
        }
        for (m, v0, v1) in layers.iter() {
            self.block(*m, &l, u, l.l, *v0, *v1, z0, z1);
        }
        self.line(0, l.flat(u, 0.0), l.flat(l.l, 0.0), t);
        self.veil = false;
        for o in opens.iter() {
            self.fill(&l, z0, o, t);
        }
    }

    fn fill(&mut self, l: &Line, z0: f64, o: &Open, t: f64) {
        let (u0, u1) = (o.u - o.w / 2.0, o.u + o.w / 2.0);
        let spring = z0 + o.head - arch_rise(o.top, o.w);
        let s = z0 + o.sill;
        match o.fill {
            Fill::Void => {}
            Fill::Door => {
                self.el(Kind::Door, "door");
                let f = 0.05;
                self.block(Mat::Timber, l, u0, u0 + f, -t / 2.0 - 0.01, t / 2.0 + 0.01, s, spring);
                self.block(Mat::Timber, l, u1 - f, u1, -t / 2.0 - 0.01, t / 2.0 + 0.01, s, spring);
                for v in [-t / 2.0 - 0.014, t / 2.0] {
                    self.block(Mat::Ceiling, l, u0 - 0.07, u0, v, v + 0.014, s, spring + 0.07);
                    self.block(Mat::Ceiling, l, u1, u1 + 0.07, v, v + 0.014, s, spring + 0.07);
                    if o.top == Top::Flat {
                        self.block(Mat::Ceiling, l, u0, u1, v, v + 0.014, spring, spring + 0.07);
                    }
                }
                self.block(Mat::DoorWood, l, u0 + f, u1 - f, -0.02, 0.02, s, spring - 0.01);
                if o.w < 1.3 {
                    let (a, b) = (u0 + f + 0.11, u1 - f - 0.11);
                    for (z0, z1) in [(0.2, 0.44), (0.52, 0.95)] {
                        for v in [-0.028, 0.02] {
                            self.block(Mat::DoorWood, l, a, b, v, v + 0.008, lerp(s, spring, z0), lerp(s, spring, z1));
                        }
                    }
                }
                self.block(Mat::Bronze, l, u1 - f - 0.12, u1 - f - 0.08, -0.07, 0.07, s + 1.0, s + 1.04);
                self.arch_pane(l, o, spring, Mat::DoorWood);
            }
            Fill::Window(across, up) => {
                self.el(Kind::Window, "window");
                let frame = self.sash;
                let f = 0.055;
                self.block(frame, l, u0, u0 + f, -0.05, 0.05, s, spring);
                self.block(frame, l, u1 - f, u1, -0.05, 0.05, s, spring);
                self.block(frame, l, u0, u1, -0.05, 0.05, s, s + f);
                self.block(frame, l, u0, u1, -0.05, 0.05, spring - f, spring);
                for i in 1..across as usize {
                    let u = lerp(u0, u1, i as f64 / across as f64);
                    let rise = arch_at(o.top, o.w, (u - o.u) * 2.0 / o.w);
                    self.block(frame, l, u - 0.02, u + 0.02, -0.035, 0.035, s + f, spring + rise);
                }
                for i in 1..up as usize {
                    let z = lerp(s, spring, i as f64 / up as f64);
                    self.block(frame, l, u0 + f, u1 - f, -0.035, 0.035, z - 0.02, z + 0.02);
                }
                self.quad(Mat::Glass, l.at(u0, 0.0, s), l.at(u1, 0.0, s), l.at(u1, 0.0, spring), l.at(u0, 0.0, spring));
                self.arch_pane(l, o, spring, Mat::Glass);
            }
            Fill::Lattice => {
                self.el(Kind::Window, "lattice");
                let n = max(3.0, ceil(o.w / 0.16)) as usize;
                for i in 0..n + 1 {
                    let u = lerp(u0, u1, i as f64 / n as f64);
                    let rise = arch_at(o.top, o.w, limit((u - o.u) * 2.0 / o.w, -1.0, 1.0));
                    self.block(Mat::DarkTimber, l, u - 0.018, u + 0.018, -0.02, 0.02, s, spring + rise);
                }
                let k = max(3.0, ceil((spring - s) / 0.3)) as usize;
                for i in 0..k + 1 {
                    let z = lerp(s, spring, i as f64 / k as f64);
                    self.block(Mat::DarkTimber, l, u0, u1, -0.02, 0.02, z - 0.018, z + 0.018);
                }
                self.quad(Mat::Felt, l.at(u0, -0.03, s), l.at(u1, -0.03, s), l.at(u1, -0.03, spring), l.at(u0, -0.03, spring));
            }
        }
    }

    fn arch_pane(&mut self, l: &Line, o: &Open, spring: f64, m: Mat) {
        if o.top == Top::Flat {
            return;
        }
        for i in 0..14 {
            let (t0, t1) = (i as f64 / 7.0 - 1.0, (i + 1) as f64 / 7.0 - 1.0);
            let (c0, c1) = (o.u + t0 * o.w / 2.0, o.u + t1 * o.w / 2.0);
            self.quad(m, l.at(c0, 0.0, spring), l.at(c1, 0.0, spring),
                l.at(c1, 0.0, spring + arch_at(o.top, o.w, t1)), l.at(c0, 0.0, spring + arch_at(o.top, o.w, t0)));
        }
    }

    /// A raised band that follows an opening's arch.
    pub fn archivolt(&mut self, m: Mat, a: V2, b: V2, z0: f64, o: &Open, v0: f64, v1: f64, wide: f64) {
        let l = along(a, b);
        let spring = z0 + o.head - arch_rise(o.top, o.w);
        let big = o.w + 2.0 * wide;
        let n = if self.lod > 0 { 6 } else { 16 };
        for i in 0..n {
            let t0 = i as f64 / n as f64 * 2.0 - 1.0;
            let t1 = (i + 1) as f64 / n as f64 * 2.0 - 1.0;
            let q = |t: f64, w: f64, v: f64| l.at(o.u + t * w / 2.0, v, spring + arch_at(o.top, w, t));
            self.hexa(m, [
                q(t0, o.w, v1), q(t1, o.w, v1), q(t1, o.w, v0), q(t0, o.w, v0),
                q(t0, big, v1), q(t1, big, v1), q(t1, big, v0), q(t0, big, v0),
            ]);
        }
    }

    // Roofs.

    pub fn roof_rule(&mut self, m: Mat, slope: f64) {
        match m {
            Mat::Thatch => self.check("roof.thatch", slope, 1.0, false),
            Mat::ClayTile => self.check("roof.tile", slope, 0.3333, false),
            Mat::Slate => self.check("roof.slate", slope, 0.3333, false),
            _ => {}
        }
    }

    /// Ridge along x. Returns the height of the ridge.
    pub fn gable(&mut self, m: Mat, wall: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, slope: f64, over: f64, t: f64) -> f64 {
        self.roof_rule(m, slope);
        let ym = (y0 + y1) / 2.0;
        let rise = (y1 - y0) / 2.0 * slope;
        let drop = over * slope;
        self.el(Kind::Roof, "gable roof");
        let (a, b) = (x0 - over * 0.7, x1 + over * 0.7);
        self.hexa(m, [
            p3(a, y0 - over, z - drop), p3(b, y0 - over, z - drop), p3(b, ym, z + rise), p3(a, ym, z + rise),
            p3(a, y0 - over, z - drop + t), p3(b, y0 - over, z - drop + t), p3(b, ym, z + rise + t), p3(a, ym, z + rise + t),
        ]);
        self.hexa(m, [
            p3(a, ym, z + rise), p3(b, ym, z + rise), p3(b, y1 + over, z - drop), p3(a, y1 + over, z - drop),
            p3(a, ym, z + rise + t), p3(b, ym, z + rise + t), p3(b, y1 + over, z - drop + t), p3(a, y1 + over, z - drop + t),
        ]);
        self.el(Kind::Wall, "gable end");
        for (x, d) in [(x0, 0.2), (x1, -0.2)] {
            let (p, q) = if d > 0.0 { (x, x + d) } else { (x + d, x) };
            self.hexa(wall, [
                p3(p, y0, z), p3(q, y0, z), p3(q, y1, z), p3(p, y1, z),
                p3(p, ym - 0.01, z + rise), p3(q, ym - 0.01, z + rise), p3(q, ym + 0.01, z + rise), p3(p, ym + 0.01, z + rise),
            ]);
        }
        z + rise
    }

    pub fn hip(&mut self, m: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, slope: f64, over: f64) -> f64 {
        self.roof_rule(m, slope);
        self.el(Kind::Roof, "hip roof");
        let (x0, y0, x1, y1) = (x0 - over, y0 - over, x1 + over, y1 + over);
        let half = min(x1 - x0, y1 - y0) / 2.0;
        let r = z + half * slope;
        let q = |a: f64, b: f64, c: f64| p3(a, b, c);
        self.cube(m, x0, y0, z - 0.14, x1, y1, z);
        let (a, b) = if x1 - x0 >= y1 - y0 {
            (q(x0 + half, (y0 + y1) / 2.0, r), q(x1 - half, (y0 + y1) / 2.0, r))
        } else {
            (q((x0 + x1) / 2.0, y0 + half, r), q((x0 + x1) / 2.0, y1 - half, r))
        };
        let c = [q(x0, y0, z), q(x1, y0, z), q(x1, y1, z), q(x0, y1, z)];
        if x1 - x0 >= y1 - y0 {
            self.quad(m, c[0], c[1], b, a);
            self.tri(m, c[1], c[2], b);
            self.quad(m, c[2], c[3], a, b);
            self.tri(m, c[3], c[0], a);
        } else {
            self.tri(m, c[0], c[1], a);
            self.quad(m, c[1], c[2], b, a);
            self.tri(m, c[2], c[3], b);
            self.quad(m, c[3], c[0], a, b);
        }
        r
    }

    /// Steep lower slopes, dormers, and a shallow top.
    pub fn mansard(&mut self, m: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, h: f64, bay: f64) -> f64 {
        self.el(Kind::Roof, "mansard");
        let inset = h * 0.35;
        let q = |i: f64, z: f64| vec![
            p3(x0 + i, y0 + i, z), p3(x1 - i, y0 + i, z), p3(x1 - i, y1 - i, z), p3(x0 + i, y1 - i, z), p3(x0 + i, y0 + i, z),
        ];
        let half = min(x1 - x0, y1 - y0) / 2.0 - inset;
        let g = vec![q(0.0, z), q(inset, z + h), q(inset + half * 0.98, z + h + half * 0.35)];
        self.grid(Mat::Slate, &g, false, 0);
        self.roof_rule(Mat::Slate, 0.35);
        let c = [p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)];
        for i in 0..4 {
            let l = along(c[i], c[(i + 1) % 4]);
            let n = max(1.0, (l.l / bay).floor()) as usize;
            for k in 0..n {
                let u = (k as f64 + 0.5) * l.l / n as f64;
                if u < 1.2 || u > l.l - 1.2 {
                    continue;
                }
                self.el(Kind::Window, "dormer");
                self.block(m, &l, u - 0.75, u + 0.75, -inset - 0.2, -0.1, z + 0.3, z + h * 0.82);
                self.block(Mat::Slate, &l, u - 0.85, u + 0.85, -inset - 0.2, 0.0, z + h * 0.82, z + h * 0.9);
                self.block(Mat::Glass, &l, u - 0.5, u + 0.5, -0.2, -0.07, z + 0.5, z + h * 0.74);
            }
        }
        z + h + half * 0.35
    }

    /// The Song roof: the ridge is raised by a share of the span, and each
    /// purlin below it is let down by a tenth of the raise, then half that,
    /// and so on. Corners sweep up.
    pub fn song_roof(&mut self, m: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, raise: f64, lift: f64, skip: f64) -> f64 {
        self.el(Kind::Roof, "curved roof");
        let (w, d) = (x1 - x0, y1 - y0);
        let half = min(w, d) / 2.0;
        let r = half * 2.0 * raise;
        let steps = 6;
        // Heights from the ridge down to the eave.
        let mut h = vec![r];
        let mut fall = r / 10.0;
        for i in 1..steps + 1 {
            let above = h[i - 1];
            let left = (steps - i + 1) as f64;
            let straight = above - above / left;
            h.push(if i == steps { 0.0 } else { straight - fall });
            fall /= 2.0;
        }
        let n = 14;
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..steps + 1 {
            let k = i as f64 / steps as f64;
            if k > 1.0 - skip + 1e-9 {
                break;
            }
            let inset = half * k;
            let hz = h[steps - i];
            let (a0, b0, a1, b1) = (x0 + inset, y0 + inset, x1 - inset, y1 - inset);
            let c = [p2(a0, b0), p2(a1, b0), p2(a1, b1), p2(a0, b1)];
            let mut row = Vec::new();
            for e in 0..4 {
                let (p, q) = (c[e], c[(e + 1) % 4]);
                for j in 0..n {
                    let t = j as f64 / n as f64;
                    let s = if t < 0.5 { 1.0 - 2.0 * t } else { 2.0 * t - 1.0 };
                    let up = lift * s * s * s * s * (1.0 - k) * (1.0 - k);
                    let (x, y) = (lerp(p.x, q.x, t), lerp(p.y, q.y, t));
                    let out = up * 0.45;
                    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                    let sx = if x > cx { out } else { -out };
                    let sy = if y > cy { out } else { -out };
                    row.push(p3(x + sx, y + sy, z + hz + up));
                }
            }
            row.push(row[0]);
            g.push(row);
        }
        self.grid(m, &g, false, 0);
        // The underside, and the edge between them.
        let mut under = Vec::new();
        for p in g[0].iter() {
            under.push(p3(p.x, p.y, p.z - 0.22));
        }
        let mut inner = Vec::new();
        let q = 0.72;
        for p in g[0].iter() {
            let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            inner.push(p3(cx + (p.x - cx) * q, cy + (p.y - cy) * q, z - 0.1));
        }
        let skirt = vec![inner, under, g[0].clone()];
        self.grid(Mat::DarkTimber, &skirt, false, 0);
        // Hip ridges and the main ridge.
        self.el(Kind::Ornament, "ridges");
        let last = g.len() - 1;
        for e in 0..4 {
            for i in 0..last {
                self.bar(m, add(g[i][e * n], p3(0.0, 0.0, 0.1)), add(g[i + 1][e * n], p3(0.0, 0.0, 0.1)), 0.26, 0.3);
            }
        }
        if skip < 1e-9 {
            let (a, b) = if w >= d {
                (p3(x0 + half, y0 + half, z + r), p3(x1 - half, y0 + half, z + r))
            } else {
                (p3(x0 + half, y0 + half, z + r), p3(x0 + half, y1 - half, z + r))
            };
            if len(sub(a, b)) > 0.1 {
                self.bar(m, add(a, p3(0.0, 0.0, 0.25)), add(b, p3(0.0, 0.0, 0.25)), 0.4, 0.6);
                for e in [a, b] {
                    self.cube(m, e.x - 0.25, e.y - 0.25, e.z, e.x + 0.25, e.y + 0.25, e.z + 1.1);
                }
            }
        }
        z + r
    }

    /// Radius and height of a dome. `sharp` 0 is a hemisphere and 1 an onion.
    pub fn dome(&mut self, m: Mat, cx: f64, cy: f64, z: f64, r: f64, sharp: f64, seg: usize) -> f64 {
        self.el(Kind::Vault, "dome");
        let n = 18;
        let mut prof = Vec::new();
        for i in 0..n + 1 {
            let a = i as f64 / n as f64 * PI / 2.0;
            let bulge = 1.0 + sharp * 0.24 * sin(a * 2.0);
            let tip = smooth((i as f64 / n as f64 - 0.6) / 0.4) * sharp * 0.55 * r;
            let pinch = 1.0 - sharp * 0.35 * smooth((i as f64 / n as f64 - 0.55) / 0.45) * (1.0 - i as f64 / n as f64);
            prof.push((r * cos(a) * bulge * pinch, z + r * sin(a) * (1.0 + sharp * 0.15) + tip));
        }
        self.lathe(m, cx, cy, &prof, seg, 0.0, TAU, 1);
        prof[n].1
    }

    // Classical parts.

    /// 0 Tuscan, 1 Doric, 2 Ionic, 3 Corinthian. `h` includes the capital.
    pub fn column(&mut self, m: Mat, x: f64, y: f64, z: f64, h: f64, d: f64, order: u8) {
        self.el(Kind::Column, "column");
        let r = d / 2.0;
        if self.lod > 0 {
            self.lathe(m, x, y, &[(r, z), (r * 0.84, z + h - d * 0.5), (r * 1.3, z + h - d * 0.1), (r * 1.3, z + h)], 10, 0.0, TAU, 2);
            return;
        }
        let mut foot = z;
        if order != 1 {
            self.cube(m, x - r * 1.4, y - r * 1.4, z, x + r * 1.4, y + r * 1.4, z + d * 0.18);
            self.lathe(m, x, y, &[
                (r * 1.36, z + d * 0.18), (r * 1.4, z + d * 0.25), (r * 1.34, z + d * 0.32), (r * 1.12, z + d * 0.36),
                (r * 1.12, z + d * 0.4), (r * 1.22, z + d * 0.45), (r * 1.0, z + d * 0.5),
            ], 24, 0.0, TAU, 1);
            foot = z + d * 0.5;
        }
        let cap = if order == 3 { d * 1.16 } else { d * 0.5 };
        let top = z + h - cap;
        let flutes = if order == 0 { 0 } else if order == 1 { 20 } else { 24 };
        let mut g = Vec::new();
        for i in 0..7 {
            let t = i as f64 / 6.0;
            // Entasis: full for a third of the height, and then drawn in.
            let taper = 1.0 - 0.17 * smooth(max(0.0, (t - 0.2) / 0.8));
            let mut row = Vec::new();
            let seg = if flutes == 0 { 24 } else { flutes * 2 };
            for k in 0..seg + 1 {
                let a = k as f64 / seg as f64 * TAU;
                let cut = if flutes > 0 && k % 2 == 1 { 0.925 } else { 1.0 };
                row.push(p3(x + r * taper * cut * cos(a), y + r * taper * cut * sin(a), lerp(foot, top, t)));
            }
            g.push(row);
        }
        self.grid(m, &g, true, if flutes == 0 { 1 } else { 0 });
        let n = r * 0.83;
        if order <= 1 {
            self.lathe(m, x, y, &[(n, top), (n * 1.08, top + cap * 0.1), (n * 1.03, top + cap * 0.2), (r * 1.32, top + cap * 0.55)], 24, 0.0, TAU, 1);
            self.cube(m, x - r * 1.36, y - r * 1.36, top + cap * 0.55, x + r * 1.36, y + r * 1.36, z + h);
        } else if order == 2 {
            self.lathe(m, x, y, &[(n, top), (r * 1.15, top + cap * 0.45)], 24, 0.0, TAU, 1);
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    // A volute, as a short scroll seen from the front.
                    let (cx, cz) = (x + sx * r * 1.12, top + cap * 0.34);
                    let mut disc = Vec::new();
                    for k in 0..2 {
                        let yy = y + sy * r * (0.72 + 0.36 * k as f64);
                        let mut row = Vec::new();
                        for j in 0..15 {
                            let a = j as f64 / 14.0 * TAU;
                            row.push(p3(cx + r * 0.4 * cos(a), yy, cz + r * 0.4 * sin(a)));
                        }
                        disc.push(row);
                    }
                    let yy = y + sy * r * 1.08;
                    disc.push(vec![p3(cx, yy + sy * 0.02, cz); 15]);
                    self.grid(m, &disc, true, 2);
                }
            }
            self.cube(m, x - r * 1.3, y - r * 1.08, top + cap * 0.62, x + r * 1.3, y + r * 1.08, z + h);
        } else {
            for tier in 0..3 {
                let zt = top + cap * (tier as f64 * 0.27);
                let mut g = Vec::new();
                for i in 0..5 {
                    let t = i as f64 / 4.0;
                    let flare = n * (1.0 + 0.08 * tier as f64) + r * (0.12 + 0.14 * tier as f64) * t * t * 1.6;
                    let mut row = Vec::new();
                    for k in 0..33 {
                        let a = (k as f64 + tier as f64) / 32.0 * TAU;
                        let leaf = 1.0 + 0.09 * cos(a * 8.0) * t;
                        row.push(p3(x + flare * leaf * cos(a), y + flare * leaf * sin(a), zt + t * cap * 0.36));
                    }
                    g.push(row);
                }
                self.grid(m, &g, true, 1);
            }
            self.cube(m, x - r * 1.42, y - r * 1.42, z + h - cap * 0.13, x + r * 1.42, y + r * 1.42, z + h);
        }
    }

    /// Architrave, frieze and cornice around a rectangle. Returns its top.
    pub fn entablature(&mut self, m: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, h: f64, t: f64, dentils: bool) -> f64 {
        self.el(Kind::Beam, "entablature");
        let mut ring = |md: &mut Model, out: f64, z0: f64, z1: f64| {
            md.cube(m, x0 - out, y0 - out, z0, x1 + out, y0 + t, z1);
            md.cube(m, x0 - out, y1 - t, z0, x1 + out, y1 + out, z1);
            md.cube(m, x0 - out, y0 + t, z0, x0 + t, y1 - t, z1);
            md.cube(m, x1 - t, y0 + t, z0, x1 + out, y1 - t, z1);
        };
        ring(self, 0.0, z, z + h * 0.36);
        ring(self, h * 0.05, z + h * 0.36, z + h * 0.41);
        ring(self, 0.0, z + h * 0.41, z + h * 0.74);
        ring(self, h * 0.12, z + h * 0.74, z + h * 0.8);
        ring(self, h * 0.34, z + h * 0.84, z + h * 0.95);
        ring(self, h * 0.42, z + h * 0.95, z + h);
        ring(self, h * 0.14, z + h * 0.8, z + h * 0.84);
        if dentils && self.lod == 0 {
            let c = [p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)];
            for i in 0..4 {
                let l = along(c[i], c[(i + 1) % 4]);
                let step = h * 0.4;
                let n = (l.l / step).floor() as usize;
                for k in 0..n {
                    let u = (k as f64 + 0.5) * l.l / n as f64;
                    self.block(m, &l, u - step * 0.26, u + step * 0.26, 0.0, h * 0.1, z + h * 0.43, z + h * 0.72);
                }
            }
        }
        z + h
    }

    // Movement.

    /// A dog-leg stair in a shaft that starts at (x, y) and runs along +y.
    /// Returns the depth that it takes up.
    pub fn exit_stair(&mut self, x: f64, y: f64, z: f64, rise: f64, w: f64, down: bool) -> f64 {
        let (n, r) = rules::risers(rise, 0.178);
        let tread = 0.28;
        let first = (n + 1) / 2;
        let second = n - first;
        let run = (first - 1) as f64 * tread;
        let depth = w + run + w;
        self.check("stair.riser", r, 0.178, true);
        self.check("stair.riser.min", r, 0.102, false);
        self.check("stair.tread", tread, 0.279, false);
        self.check("stair.width", w, 1.118, false);
        self.check("stair.flight", first as f64 * r, 3.658, true);
        self.check("stair.headroom", rise - 0.35, 2.032, false);
        self.check("guard.height", 1.07, 1.067, false);
        self.el(Kind::Stair, "exit stair");
        let gap = 0.16;
        for i in 0..first - 1 {
            let y0 = y + w + i as f64 * tread;
            let z1 = z + (i + 1) as f64 * r;
            self.cube(Mat::Concrete, x, y0, z1 - r - 0.12, x + w, y0 + tread, z1);
            self.line(3, p2(x, y0), p2(x + w, y0), 0.0);
        }
        let zl = z + first as f64 * r;
        self.cube(Mat::Concrete, x, y + w + run, zl - 0.18, x + 2.0 * w + gap, y + depth, zl);
        for i in 0..second {
            let y1 = y + w + run - i as f64 * tread;
            let z1 = zl + (i + 1) as f64 * r;
            if i + 1 == second {
                break;
            }
            self.cube(Mat::Concrete, x + w + gap, y1 - tread, z1 - r - 0.12, x + 2.0 * w + gap, y1, z1);
            self.line(3, p2(x + w + gap, y1), p2(x + 2.0 * w + gap, y1), 0.0);
        }
        // The landing at the floor above.
        self.cube(Mat::Concrete, x, y, z + rise - 0.18, x + 2.0 * w + gap, y + w, z + rise);
        let back = y + w + run - (second as f64 - 1.0) * tread;
        self.cube(Mat::Concrete, x + w + gap, y + w, z + rise - 0.18, x + 2.0 * w + gap, max(back, y + w + 0.01), z + rise);
        if down {
            self.cube(Mat::Concrete, x, y, z - 0.18, x + 2.0 * w + gap, y + w, z);
        }
        self.el(Kind::Railing, "stair rail");
        let a = p3(x + w + gap * 0.3, y + w, z + r + 1.0);
        let b = p3(x + w + gap * 0.3, y + w + run, zl + 1.0);
        self.bar(Mat::Steel, a, b, 0.045, 0.045);
        let c = p3(x + w + gap * 0.7, y + w + run, zl + r + 1.0);
        let e = p3(x + w + gap * 0.7, y + w, z + rise + 1.0);
        self.bar(Mat::Steel, c, e, 0.045, 0.045);
        for i in 0..5 {
            let t = i as f64 / 4.0;
            let p = add(a, mul(sub(b, a), t));
            self.bar(Mat::Steel, p3(p.x, p.y, p.z - 1.0), p, 0.03, 0.03);
            let q = add(c, mul(sub(e, c), t));
            self.bar(Mat::Steel, p3(q.x, q.y, q.z - 1.0), q, 0.03, 0.03);
        }
        depth
    }

    /// A straight stair inside a dwelling, along +y. Returns its length.
    pub fn home_stair(&mut self, x: f64, y: f64, z: f64, rise: f64, w: f64) -> f64 {
        let (n, r) = rules::risers(rise, 0.19);
        let tread = 0.255;
        self.check("home.riser", r, 0.197, true);
        self.check("home.tread", tread, 0.254, false);
        self.check("stair.headroom", 2.05, 2.032, false);
        self.el(Kind::Stair, "stair");
        for i in 0..n - 1 {
            let y0 = y + i as f64 * tread;
            let z1 = z + (i + 1) as f64 * r;
            self.cube(Mat::FloorWood, x, y0, z1 - 0.045, x + w, y0 + tread + 0.02, z1);
            self.cube(Mat::Timber, x, y0, z1 - r, x + w, y0 + 0.02, z1 - 0.045);
            self.line(3, p2(x, y0), p2(x + w, y0), 0.0);
        }
        let l = (n - 1) as f64 * tread;
        for sx in [x, x + w] {
            self.bar(Mat::Timber, p3(sx, y, z + r * 0.4), p3(sx, y + l, z + rise - r * 0.6), 0.04, 0.26);
        }
        self.el(Kind::Railing, "handrail");
        self.bar(Mat::Timber, p3(x + w, y, z + r + 0.92), p3(x + w, y + l, z + rise + 0.92), 0.05, 0.05);
        for i in 0..n - 1 {
            let y0 = y + (i as f64 + 0.5) * tread;
            let z1 = z + (i + 1) as f64 * r;
            self.cube(Mat::Timber, x + w - 0.012, y0 - 0.012, z1, x + w + 0.012, y0 + 0.012, z1 + 0.9);
        }
        l
    }

    /// A lift shaft whose doors face -y, or +y if `flip`.
    pub fn lift(&mut self, x: f64, y: f64, z: f64, h: f64, flip: bool, car: bool) {
        let (w, d) = (2.33, 1.75);
        self.check("lift.car", w - 0.3, 2.03, false);
        self.check("lift.door", 1.07, 1.065, false);
        let front = if flip { along(p2(x + w, y + d), p2(x, y + d)) } else { along(p2(x, y), p2(x + w, y)) };
        self.el(Kind::Elevator, "lift");
        let t = if self.cast { 0.15 } else { 0.1 };
        let c = w / 2.0;
        self.block(Mat::Interior, &front, 0.0, c - 0.535, -t, 0.0, z, z + h);
        self.block(Mat::Interior, &front, c + 0.535, w, -t, 0.0, z, z + h);
        self.block(Mat::Interior, &front, c - 0.535, c + 0.535, -t, 0.0, z + 2.13, z + h);
        self.block(Mat::Steel, &front, c - 0.535, c - 0.005, -t * 0.8, -t * 0.3, z, z + 2.13);
        self.block(Mat::Steel, &front, c + 0.005, c + 0.535, -t * 0.8, -t * 0.3, z, z + 2.13);
        self.block(Mat::Interior, &front, 0.0, t, -d, -t, z, z + h);
        self.block(Mat::Interior, &front, w - t, w, -d, -t, z, z + h);
        self.block(Mat::Interior, &front, 0.0, w, -d, -d + t, z, z + h);
        if car {
            self.block(Mat::Steel, &front, 0.15, w - 0.15, -d + 0.15, -0.2, z + 0.02, z + 0.1);
            self.block(Mat::Steel, &front, 0.15, w - 0.15, -d + 0.15, -0.2, z + 2.3, z + 2.36);
        }
        let q = [front.flat(0.0, 0.0), front.flat(w, 0.0), front.flat(w, -d), front.flat(0.0, -d)];
        for i in 0..4 {
            self.line(0, q[i], q[(i + 1) % 4], t);
        }
        self.line(3, q[0], q[2], 0.0);
        self.line(3, q[1], q[3], 0.0);
    }

    /// Steps along +y that climb to a platform's edge at `y`.
    pub fn steps(&mut self, m: Mat, x0: f64, x1: f64, y: f64, z: f64, rise: f64, tread: f64, n: usize) {
        self.el(Kind::Stair, "steps");
        for i in 0..n {
            let zt = z + (i + 1) as f64 * rise / n as f64;
            let yy = y - (n - i) as f64 * tread;
            self.cube(m, x0, yy, z, x1, yy + tread, zt);
        }
    }

    pub fn rail(&mut self, m: Mat, a: V2, b: V2, z: f64, h: f64, step: f64) {
        let l = along(a, b);
        self.el(Kind::Railing, "guard");
        self.check("guard.height", h, 1.067, false);
        self.block(m, &l, 0.0, l.l, -0.025, 0.025, z + h - 0.05, z + h);
        if self.lod > 0 {
            return;
        }
        let n = max(1.0, ceil(l.l / step)) as usize;
        for i in 0..n + 1 {
            let u = l.l * i as f64 / n as f64;
            self.block(m, &l, u - 0.01, u + 0.01, -0.01, 0.01, z, z + h - 0.05);
        }
    }

    // Surroundings.

    pub fn ground(&mut self, r: f64, m: Mat) {
        self.storey = 0;
        self.el(Kind::Terrain, "ground");
        self.drum(m, 0.0, 0.0, r, -0.6, -0.02, 64);
    }

    pub fn bed(&mut self, x: f64, y: f64, z: f64, w: f64) {
        self.el(Kind::Furniture, "bed");
        self.cube(Mat::Timber, x, y, z + 0.1, x + w, y + 2.0, z + 0.32);
        self.cube(Mat::Fabric, x + 0.03, y + 0.05, z + 0.32, x + w - 0.03, y + 1.98, z + 0.52);
        self.cube(Mat::Whitewash, x + 0.12, y + 1.5, z + 0.52, x + w - 0.12, y + 1.9, z + 0.62);
        self.cube(Mat::Timber, x, y + 1.98, z, x + w, y + 2.04, z + 0.95);
    }
    pub fn table(&mut self, x: f64, y: f64, z: f64, w: f64, d: f64, chairs: usize) {
        self.el(Kind::Furniture, "table");
        self.cube(Mat::FloorWood, x, y, z + 0.7, x + w, y + d, z + 0.74);
        for (a, b) in [(0.05, 0.05), (w - 0.1, 0.05), (0.05, d - 0.1), (w - 0.1, d - 0.1)] {
            self.cube(Mat::Timber, x + a, y + b, z, x + a + 0.05, y + b + 0.05, z + 0.7);
        }
        for i in 0..chairs {
            let u = x + w * ((i / 2) as f64 + 0.5) / ((chairs + 1) / 2) as f64;
            let near = i % 2 == 0;
            let v = if near { y - 0.45 } else { y + d + 0.05 };
            self.cube(Mat::DarkTimber, u - 0.21, v, z + 0.4, u + 0.21, v + 0.4, z + 0.45);
            let bv = if near { v } else { v + 0.36 };
            self.cube(Mat::DarkTimber, u - 0.21, bv, z, u + 0.21, bv + 0.04, z + 0.88);
        }
    }
    pub fn sofa(&mut self, x: f64, y: f64, z: f64, w: f64) {
        self.el(Kind::Furniture, "sofa");
        self.cube(Mat::Fabric, x, y, z + 0.08, x + w, y + 0.85, z + 0.42);
        self.cube(Mat::Fabric, x, y + 0.65, z + 0.42, x + w, y + 0.85, z + 0.8);
        self.cube(Mat::Fabric, x, y, z + 0.42, x + 0.16, y + 0.85, z + 0.6);
        self.cube(Mat::Fabric, x + w - 0.16, y, z + 0.42, x + w, y + 0.85, z + 0.6);
    }
    pub fn bath(&mut self, x: f64, y: f64, z: f64) {
        self.el(Kind::Furniture, "sanitary ware");
        self.cube(Mat::Whitewash, x, y, z, x + 0.38, y + 0.6, z + 0.4);
        self.cube(Mat::Whitewash, x, y - 0.0, z + 0.4, x + 0.38, y + 0.16, z + 0.8);
        self.cube(Mat::Whitewash, x + 0.6, y, z + 0.72, x + 1.15, y + 0.42, z + 0.86);
    }
    pub fn counter(&mut self, x: f64, y: f64, z: f64, w: f64) {
        self.el(Kind::Furniture, "kitchen");
        self.cube(Mat::Whitewash, x, y, z, x + w, y + 0.6, z + 0.86);
        self.cube(Mat::Granite, x, y, z + 0.86, x + w, y + 0.62, z + 0.9);
        self.cube(Mat::Whitewash, x, y, z + 1.45, x + w, y + 0.35, z + 2.1);
    }
}
