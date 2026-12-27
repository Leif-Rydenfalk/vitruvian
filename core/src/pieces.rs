//! Furniture and belongings, each drawn by a rule: upholstery that swells
//! and creases, rugs that are knotted cell by cell, bodies of cars that are
//! lofted through sections.
//!
//! Every piece stands with its middle at the origin and its front towards
//! minus y, on the floor at height nought, and is put in its place by `at`.
//! What may vary is taken from the stream of random numbers: size, colour,
//! cloth, the number of cushions, what lies on the table.

use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::slides::abs;

/// Draws something at a place, turned.
pub fn at<F: FnOnce(&mut Model)>(m: &mut Model, x: f64, y: f64, z: f64, turn: f64, draw: F) {
    let f = m.frame;
    let (c, s) = (cos(turn), sin(turn));
    m.frame = Frame { x: f.x + f.c * x - f.s * y, y: f.y + f.s * x + f.c * y, z: f.z + z, c: f.c * c - f.s * s, s: f.s * c + f.c * s };
    draw(m);
    m.frame = f;
}

type Bend<'a> = &'a dyn Fn(V3) -> V3;
fn as_is(p: V3) -> V3 {
    p
}

/// A cushion: a box with rounded edges whose faces swell by `crown`, bent by
/// any rule. The smoothness is worked out from the bent shape itself.
pub fn cushion(m: &mut Model, mat: Mat, a: V3, b: V3, r: f64, crown: f64, bend: Bend) {
    let c = mul(add(a, b), 0.5);
    let h = mul(sub(b, a), 0.5);
    let r = min(r, min(h.x, min(h.y, h.z)) * 0.98);
    let cuts = |e: f64| -> Vec<f64> {
        let n = limit(ceil(2.0 * (e - r) / 0.32), 2.0, 40.0) as usize;
        let mut v = vec![-e, -e + r * 0.22, -e + r * 0.6];
        for i in 0..=n {
            v.push(lerp(-e + r, e - r, i as f64 / n as f64));
        }
        v.extend([e - r * 0.6, e - r * 0.22, e]);
        v
    };
    let (cx, cy, cz) = (cuts(h.x), cuts(h.y), cuts(h.z));
    let put = |f: usize, u: f64, v: f64| -> V3 {
        let (p, n) = match f {
            0 => (p3(u, -h.y, v), p3(0.0, -1.0, 0.0)),
            1 => (p3(-u, h.y, v), p3(0.0, 1.0, 0.0)),
            2 => (p3(h.x, u, v), p3(1.0, 0.0, 0.0)),
            3 => (p3(-h.x, -u, v), p3(-1.0, 0.0, 0.0)),
            4 => (p3(u, v, h.z), p3(0.0, 0.0, 1.0)),
            _ => (p3(-u, v, -h.z), p3(0.0, 0.0, -1.0)),
        };
        let q = p3(limit(p.x, -h.x + r, h.x - r), limit(p.y, -h.y + r, h.y - r), limit(p.z, -h.z + r, h.z - r));
        let (hu, hv) = match f { 0 | 1 => (h.x, h.z), 2 | 3 => (h.y, h.z), _ => (h.x, h.y) };
        let k = max(1.0 - u * u / hu / hu, 0.0) * max(1.0 - v * v / hv / hv, 0.0);
        bend(add(c, add(add(q, mul(unit(sub(p, q)), r)), mul(n, crown * root(k)))))
    };
    let o = bend(c);
    let e0 = 0.01;
    let mirrored = dot(cross(sub(bend(add(c, p3(e0, 0.0, 0.0))), o), sub(bend(add(c, p3(0.0, e0, 0.0))), o)), sub(bend(add(c, p3(0.0, 0.0, e0))), o)) < 0.0;
    for f in 0..6 {
        let (gu, gv) = match f { 0 | 1 => (&cx, &cz), 2 | 3 => (&cy, &cz), _ => (&cx, &cy) };
        let e = r * 0.05 + 1e-4;
        let mut all: Vec<Vec<(V3, V3)>> = Vec::new();
        for v in gv.iter() {
            all.push(gu.iter().map(|u| {
                let n = cross(sub(put(f, u + e, *v), put(f, u - e, *v)), sub(put(f, *u, v + e), put(f, *u, v - e)));
                (put(f, *u, *v), unit(n))
            }).collect());
        }
        for i in 0..gv.len() - 1 {
            for j in 0..gu.len() - 1 {
                let (p, q, s, t) = (all[i][j], all[i][j + 1], all[i + 1][j + 1], all[i + 1][j]);
                if mirrored {
                    let n = |v: V3| mul(v, -1.0);
                    m.tri_n(mat, p.0, s.0, q.0, n(p.1), n(s.1), n(q.1));
                    m.tri_n(mat, p.0, t.0, s.0, n(p.1), n(t.1), n(s.1));
                } else {
                    m.tri_n(mat, p.0, q.0, s.0, p.1, q.1, s.1);
                    m.tri_n(mat, p.0, s.0, t.0, p.1, s.1, t.1);
                }
            }
        }
    }
}
pub fn pad(m: &mut Model, mat: Mat, a: V3, b: V3, r: f64, crown: f64) {
    cushion(m, mat, a, b, r, crown, &as_is);
}

/// A pipe through points, with smooth bends if the points are many.
pub fn pipe(m: &mut Model, mat: Mat, p: &[V3], r: f64, seg: usize) {
    for i in 0..p.len() - 1 {
        m.limb(mat, p[i], p[i + 1], r, r, seg);
    }
}
/// A curve through four points of control.
fn curve(a: V3, b: V3, c: V3, d: V3, n: usize) -> Vec<V3> {
    (0..=n).map(|i| {
        let t = i as f64 / n as f64;
        let s = 1.0 - t;
        add(add(mul(a, s * s * s), mul(b, 3.0 * s * s * t)), add(mul(c, 3.0 * s * t * t), mul(d, t * t * t)))
    }).collect()
}
pub fn orb(m: &mut Model, mat: Mat, c: V3, r: V3, n: usize) {
    let rows = n / 2 + 1;
    let g: Vec<Vec<V3>> = (0..=rows).map(|i| {
        let a = PI * i as f64 / rows as f64;
        (0..=n).map(|j| {
            let b = TAU * j as f64 / n as f64;
            p3(c.x + r.x * sin(a) * cos(b), c.y + r.y * sin(a) * sin(b), c.z - r.z * cos(a))
        }).collect()
    }).collect();
    m.grid(mat, &g, true, 1);
}
/// Turned about a line along x instead of upright: wheels, plates, rolls.
fn spun(m: &mut Model, mat: Mat, c: V3, prof: &[(f64, f64)], n: usize) {
    let g: Vec<Vec<V3>> = prof.iter().map(|(x, r)| (0..=n).map(|j| {
        let b = TAU * j as f64 / n as f64;
        p3(c.x + x, c.y + r * cos(b), c.z + r * sin(b))
    }).collect()).collect();
    m.grid(mat, &g, true, 2);
}
fn legs(m: &mut Model, mat: Mat, x: f64, y: f64, h: f64, t: f64, lean: f64) {
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.limb(mat, p3(a * (x + lean), b * (y + lean), 0.0), p3(a * x, b * y, h), t * 0.62, t, 10);
    }
}

// ------------------------------------------------------------- upholstery

const CLOTHS: [Mat; 7] = [Mat::CharcoalVelvet, Mat::Boucle, Mat::Leather, Mat::BlackLeather, Mat::Linen, Mat::Fabric, Mat::Olive];
pub fn cloth(rng: &mut Rng) -> Mat {
    CLOTHS[rng.below(CLOTHS.len())]
}
fn soft_cloth(rng: &mut Rng) -> Mat {
    [Mat::CharcoalVelvet, Mat::Boucle, Mat::Linen, Mat::Fabric, Mat::Olive][rng.below(5)]
}

/// A loose pillow leaning on a back.
fn pillow(m: &mut Model, mat: Mat, s: f64, bend: Bend, x: f64, y: f64, z: f64, roll: f64) {
    let (c, k) = (cos(roll), sin(roll));
    cushion(m, mat, p3(-s / 2.0, -0.045, 0.0), p3(s / 2.0, 0.045, s), 0.045, 0.055, &|p| {
        // Its corners are drawn out and its foot stands forward.
        let q = p3(p.x * c - (p.z - s / 2.0) * k, p.y, p.x * k + (p.z - s / 2.0) * c + s / 2.0);
        bend(p3(x + q.x, y + q.y + q.z * 0.34 - s * 0.2, z + q.z * 0.96))
    });
}

/// One run of a low, deep sofa, from x = 0 to `l`, its back at y = 0 and its
/// front at y = -`d`. `bend` may lay it round a circle.
fn run(m: &mut Model, mat: Mat, l: f64, d: f64, ends: (bool, bool), bend: Bend, rng: &mut Rng) {
    let (seat, back, arm) = (0.42, 0.74, 0.24);
    let plinth = [Mat::DarkTimber, Mat::DarkMetal, Mat::Walnut][rng.below(3)];
    cushion(m, plinth, p3(0.06, -d + 0.08, 0.0), p3(l - 0.06, -0.06, 0.07), 0.01, 0.0, bend);
    cushion(m, mat, p3(0.0, -d + 0.02, 0.06), p3(l, 0.0, 0.27), 0.045, 0.006, bend);
    cushion(m, mat, p3(0.0, -0.24, 0.2), p3(l, 0.0, back - 0.06), 0.075, 0.012, bend);
    let (mut x0, mut x1) = (0.0, l);
    if ends.0 {
        cushion(m, mat, p3(0.0, -d, 0.08), p3(arm, -0.03, 0.6), 0.075, 0.014, bend);
        x0 = arm;
    }
    if ends.1 {
        cushion(m, mat, p3(l - arm, -d, 0.08), p3(l, -0.03, 0.6), 0.075, 0.014, bend);
        x1 = l - arm;
    }
    let n = max((((x1 - x0) / rng.range(0.78, 0.98)) + 0.5).floor(), 1.0) as usize;
    let s = (x1 - x0) / n as f64;
    for i in 0..n {
        let x = x0 + s * i as f64;
        let give = rng.range(-0.012, 0.012);
        cushion(m, mat, p3(x + 0.006, -d - 0.03, 0.25), p3(x + s - 0.006, -0.2, seat + give), 0.07, 0.028, bend);
        // The back cushion leans, and no two sit the same.
        let (tip, fall) = (rng.range(0.1, 0.18), rng.range(-0.02, 0.03));
        cushion(m, mat, p3(x + 0.014, -0.42, seat), p3(x + s - 0.014, -0.2, seat + 0.42 + fall), 0.085, 0.04, &|p| {
            bend(p3(p.x, p.y + (p.z - seat) * tip * 1.6, p.z))
        });
    }
    // Loose pillows, in twos at the ends and here and there between.
    let other = [Mat::Boucle, Mat::CharcoalVelvet, Mat::WoolRed, Mat::Linen, Mat::Olive, Mat::WoolCream];
    for i in 0..n {
        for side in [0.26, 0.74] {
            if rng.chance(if i == 0 || i == n - 1 { 0.62 } else { 0.24 }) {
                let k = other[rng.below(6)];
                let (big, roll) = (rng.range(0.4, 0.5), rng.range(-0.16, 0.16));
                pillow(m, k, big, bend, x0 + s * (i as f64 + side), -0.5, seat + 0.03, roll);
            }
        }
    }
    if rng.chance(0.5) {
        throw(m, [Mat::WoolCream, Mat::WoolNavy, Mat::Boucle][rng.below(3)], x0 + s * (0.3 + 0.4 * rng.unit()), d, seat, back, bend, rng);
    }
}

/// A knitted throw over the back and the seat, with its fringe.
fn throw(m: &mut Model, mat: Mat, x: f64, d: f64, seat: f64, back: f64, bend: Bend, rng: &mut Rng) {
    let w = rng.range(0.42, 0.62);
    let path = [(0.03, 0.25), (0.025, back - 0.1), (-0.05, back + 0.12), (-0.3, back + 0.12), (-0.44, back - 0.02), (-0.52, seat + 0.1), (-0.62, seat + 0.05), (-d - 0.02, seat + 0.05), (-d - 0.065, seat - 0.04), (-d - 0.07, seat - 0.2)];
    let wave = rng.range(0.0, 6.0);
    let mut g = Vec::new();
    for (i, (y, z)) in path.iter().enumerate() {
        g.push((0..=10).map(|j| {
            let u = j as f64 / 10.0;
            let fold = 0.012 * sin(u * 19.0 + wave + i as f64 * 0.35);
            bend(p3(x + (u - 0.5) * w * (1.0 + 0.05 * sin(i as f64 + wave)), y + fold * if i < 2 || i > 7 { 1.0 } else { 0.0 }, z + max(fold, 0.0)))
        }).collect::<Vec<V3>>());
    }
    m.grid(mat, &g, false, 1);
    for j in 0..=20 {
        let u = (j as f64 / 20.0 - 0.5) * w;
        let p = bend(p3(x + u, -d - 0.07, seat - 0.19));
        let q = bend(p3(x + u + rng.range(-0.012, 0.012), -d - 0.075, seat - 0.27));
        m.limb(mat, p, q, 0.005, 0.003, 4);
    }
}

pub fn sofa(m: &mut Model, w: f64, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "sofa");
    let d = rng.range(0.94, 1.1);
    run(m, mat, w, d, (true, true), &|p| p3(p.x - w / 2.0, p.y + d / 2.0, p.z), rng);
}

/// A corner sofa: `w` along the back and `l` down one side.
pub fn corner_sofa(m: &mut Model, w: f64, l: f64, left: bool, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "corner sofa");
    let d = 1.04;
    let s = if left { 1.0 } else { -1.0 };
    run(m, mat, w, d, (!left, left), &|p| p3(p.x - w / 2.0, l / 2.0 + p.y, p.z), rng);
    // The side run begins at the front edge of the back run.
    let long = l - d;
    run(m, mat, long, d, (left, !left), &|p| {
        let u = if left { long - p.x } else { p.x };
        // Its back is towards the outer side.
        p3(-s * (w / 2.0 + p.y), l / 2.0 - d - if left { long - u } else { u }, p.z)
    }, rng);
}

/// A sofa bent round a circle of `r` to its back, over the angle `sweep`,
/// open towards minus y.
pub fn round_sofa(m: &mut Model, r: f64, sweep: f64, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "sofa round a circle");
    let l = r * sweep;
    let from = PI / 2.0 - sweep / 2.0;
    run(m, mat, l, 1.02, (true, true), &|p| {
        // Counted from the right, so that inside stays in front.
        let a = from + (l - p.x) / r;
        let q = r + p.y;
        p3(q * cos(a), q * sin(a), p.z)
    }, rng);
}

/// A buttoned sofa whose arms are as high as its back and roll outward.
pub fn chesterfield(m: &mut Model, w: f64, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "chesterfield");
    let d = 0.94;
    let (hw, hd, r) = (w / 2.0 - 0.2, d / 2.0 - 0.2, 0.14);
    // The inner edge in plan: up the left arm, round the back, down the right.
    let mut plan: Vec<(V2, V2)> = Vec::new();
    let straight = |plan: &mut Vec<(V2, V2)>, a: V2, b: V2, n: V2| {
        let k = ceil(dist2(a, b) / 0.028) as usize;
        for i in 0..k {
            let t = i as f64 / k as f64;
            plan.push((p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)), n));
        }
    };
    straight(&mut plan, p2(-hw, -d / 2.0 + 0.03), p2(-hw, hd - r), p2(-1.0, 0.0));
    for i in 0..8 {
        let a = PI - i as f64 / 8.0 * PI / 2.0;
        plan.push((p2(-hw + r + r * cos(a), hd - r + r * sin(a)), p2(cos(a), sin(a))));
    }
    straight(&mut plan, p2(-hw + r, hd), p2(hw - r, hd), p2(0.0, 1.0));
    for i in 0..8 {
        let a = PI / 2.0 - i as f64 / 8.0 * PI / 2.0;
        plan.push((p2(hw - r + r * cos(a), hd - r + r * sin(a)), p2(cos(a), sin(a))));
    }
    straight(&mut plan, p2(hw, hd - r), p2(hw, -d / 2.0 + 0.03), p2(1.0, 0.0));
    plan.push((p2(hw, -d / 2.0 + 0.03), p2(1.0, 0.0)));
    // The section: outward, up, and how much of the buttoning it takes.
    let mut sect: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
    for i in 0..10 {
        let t = i as f64 / 9.0;
        sect.push((0.03 * t, lerp(0.34, 0.6, t), -1.0, 0.1, 1.0));
    }
    let c = (0.13, 0.62, 0.1);
    for i in 1..14 {
        let a = PI - i as f64 / 13.0 * PI * 1.28;
        sect.push((c.0 + c.2 * cos(a), c.1 + c.2 * sin(a), cos(a), sin(a), limit(1.0 - (i as f64 - 6.0) / 3.0, 0.0, 1.0)));
    }
    sect.extend([(0.17, 0.46, 1.0, 0.0, 0.0), (0.16, 0.12, 1.0, 0.0, 0.0), (0.03, 0.12, 0.0, -1.0, 0.0)]);
    let mut run = vec![0.0];
    for i in 1..plan.len() {
        run.push(run[i - 1] + dist2(plan[i].0, plan[i - 1].0));
    }
    let total = run[run.len() - 1];
    let step = total / (total / 0.17 + 0.5).floor();
    let mut up = vec![0.0];
    for i in 1..sect.len() {
        up.push(up[i - 1] + root((sect[i].0 - sect[i - 1].0) * (sect[i].0 - sect[i - 1].0) + (sect[i].1 - sect[i - 1].1) * (sect[i].1 - sect[i - 1].1)));
    }
    // Deep at the buttons, and creased from each button to the next.
    let tuft = |s: f64, t: f64| -> f64 {
        let (a, b) = (s / step + t / 0.13, s / step - t / 0.13);
        let near = |v: f64| abs(v - (v + 0.5).floor());
        let (p, q) = (near(a / 1.0 * 0.5) * 2.0, near(b * 0.5) * 2.0);
        let crease = max(1.0 - p / 0.2, 0.0) + max(1.0 - q / 0.2, 0.0);
        0.02 * min(p, q) / 1.0 - 0.007 * crease - 0.016 * max(1.0 - (p + q) / 0.34, 0.0)
    };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for (i, k) in sect.iter().enumerate() {
        g.push(plan.iter().enumerate().map(|(j, (p, n))| {
            let q = tuft(run[j], up[i]) * k.4;
            let o = k.0 + k.2 * q;
            p3(p.x + n.x * o, p.y + n.y * o, k.1 + k.3 * q)
        }).collect());
    }
    m.grid(mat, &g, false, 1);
    // The faces of the arms, with a line of brass nails round them.
    for s in [-1.0, 1.0] {
        let y = -d / 2.0 + 0.03;
        let ring: Vec<V3> = sect.iter().map(|k| p3(s * (hw + k.0), y, k.1)).collect();
        let mid = p3(s * (hw + 0.1), y - 0.012, 0.5);
        for i in 0..ring.len() {
            m.tri(mat, mid, ring[i], ring[(i + 1) % ring.len()]);
        }
        for i in 9..sect.len() - 2 {
            let p = add(mul(ring[i], 0.88), mul(mid, 0.12));
            orb(m, Mat::Bronze, p3(p.x, y - 0.006, p.z), p3(0.008, 0.006, 0.008), 6);
        }
    }
    pad(m, mat, p3(-hw - 0.12, -d / 2.0 + 0.02, 0.1), p3(hw + 0.12, hd + 0.1, 0.32), 0.03, 0.008);
    let n = max(((2.0 * hw) / 0.66 + 0.4).floor(), 1.0) as usize;
    let s = 2.0 * hw / n as f64;
    for i in 0..n {
        let x = -hw + s * i as f64;
        pad(m, mat, p3(x + 0.004, -d / 2.0 - 0.015, 0.29), p3(x + s - 0.004, hd - 0.01, 0.45 + rng.range(-0.008, 0.008)), 0.05, 0.03);
    }
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.lathe(Mat::DarkTimber, x * (hw + 0.06), y * (d / 2.0 - 0.09), &[(0.0, 0.0), (0.03, 0.0), (0.05, 0.035), (0.045, 0.07), (0.028, 0.09), (0.045, 0.12)], 14, 0.0, TAU, 1);
    }
}

/// A shell of bent wood with cushions of leather on a star of metal, and the
/// stool that belongs to it.
pub fn lounge_chair(m: &mut Model, mat: Mat, stool: bool, rng: &mut Rng) {
    m.el(Kind::Furniture, "lounge chair");
    let wood = [Mat::Walnut, Mat::Oak, Mat::DarkTimber][rng.below(3)];
    let star = |m: &mut Model, h: f64| {
        for i in 0..5 {
            let a = i as f64 / 5.0 * TAU + 0.3;
            m.limb(Mat::Chrome, p3(0.0, 0.0, 0.1), p3(0.32 * cos(a), 0.32 * sin(a), 0.03), 0.02, 0.012, 8);
            m.drum(Mat::Rubber, 0.32 * cos(a), 0.32 * sin(a), 0.018, 0.0, 0.03, 8);
        }
        m.limb(Mat::DarkMetal, p3(0.0, 0.0, 0.08), p3(0.0, 0.0, h), 0.03, 0.03, 10);
    };
    star(m, 0.34);
    // Shell and cushion are the same curve, one behind the other.
    let part = |m: &mut Model, w: f64, l: f64, base: V3, lean: f64| {
        let (c, s) = (cos(lean), sin(lean));
        for (mat, t0, t1, k, r) in [(wood, -0.022, 0.0, 1.0, 0.01), (mat, 0.0, 0.1, 0.94, 0.045)] {
            let (w, l0, l1) = (w * k, l * (1.0 - k) / 2.0, l * (1.0 + k) / 2.0);
            cushion(m, mat, p3(-w / 2.0, l0, t0), p3(w / 2.0, l1, t1), r, if t1 > 0.05 { 0.025 } else { 0.0 }, &|p| {
                // Curled up at the sides and along its length.
                let u = p.x / (w / 2.0);
                let v = (p.y / l - 0.5) * 2.0;
                let z = p.z + 0.07 * u * u + 0.035 * v * v;
                p3(base.x + p.x * (1.0 - 0.05 * u * u), base.y + p.y * c - z * s, base.z + p.y * s + z * c)
            });
        }
    };
    part(m, 0.72, 0.6, p3(0.0, -0.34, 0.36), -0.2);
    part(m, 0.72, 0.42, p3(0.0, 0.26, 0.3), 1.22);
    part(m, 0.7, 0.36, p3(0.0, 0.41, 0.7), 1.3);
    for s in [-1.0, 1.0] {
        pad(m, mat, p3(s * 0.4 - 0.05, -0.2, 0.52), p3(s * 0.4 + 0.05, 0.24, 0.58), 0.028, 0.008);
        pipe(m, Mat::DarkMetal, &[p3(s * 0.38, 0.0, 0.52), p3(s * 0.36, 0.05, 0.36)], 0.012, 6);
    }
    if stool {
        at(m, 0.1, -0.86, 0.0, 0.15, |m| {
            star(m, 0.28);
            part(m, 0.62, 0.5, p3(0.0, -0.25, 0.32), 0.0);
        });
    }
}

/// A chair at a table: a bent shell of hide on a frame of steel or wood.
pub fn shell_chair(m: &mut Model, mat: Mat, frame: Mat) {
    m.el(Kind::Furniture, "chair");
    legs(m, frame, 0.19, 0.18, 0.44, 0.014, 0.05);
    pad(m, mat, p3(-0.24, -0.25, 0.42), p3(0.24, 0.2, 0.49), 0.03, 0.015);
    cushion(m, mat, p3(-0.42, -0.028, 0.46), p3(0.42, 0.028, 0.82), 0.026, 0.01, &|p| {
        // The back runs round the sitter and falls towards the arms.
        let a = p.x / 0.27;
        let r = 0.255 + p.y + (p.z - 0.46) * 0.16;
        p3(r * sin(a), r * cos(a) - 0.03, 0.46 + (p.z - 0.46) * (1.0 - 0.32 * a * a / 2.4))
    });
}

pub fn bar_stool(m: &mut Model, mat: Mat, metal: Mat) {
    m.el(Kind::Furniture, "bar stool");
    legs(m, metal, 0.13, 0.13, 0.7, 0.013, 0.07);
    let ring: Vec<V3> = (0..=16).map(|i| p3(0.225 * cos(i as f64 / 16.0 * TAU), 0.225 * sin(i as f64 / 16.0 * TAU), 0.27)).collect();
    pipe(m, metal, &ring, 0.009, 6);
    m.lathe(mat, 0.0, 0.0, &[(0.0, 0.69), (0.17, 0.69), (0.2, 0.715), (0.2, 0.75), (0.17, 0.775), (0.0, 0.785)], 24, 0.0, TAU, 1);
    cushion(m, mat, p3(-0.3, -0.02, 0.76), p3(0.3, 0.02, 1.02), 0.019, 0.008, &|p| {
        let a = p.x / 0.21;
        let r = 0.2 + p.y + (p.z - 0.76) * 0.12;
        p3(r * sin(a), r * cos(a), 0.76 + (p.z - 0.76) * (1.0 - 0.3 * a * a / 2.0))
    });
}

pub fn game_chair(m: &mut Model, trim: Mat) {
    m.el(Kind::Furniture, "racing chair");
    for i in 0..5 {
        let a = i as f64 / 5.0 * TAU + 0.31;
        m.limb(Mat::DarkMetal, p3(0.0, 0.0, 0.11), p3(0.31 * cos(a), 0.31 * sin(a), 0.07), 0.028, 0.016, 8);
        spun(m, Mat::Rubber, p3(0.31 * cos(a) - 0.02, 0.31 * sin(a), 0.03), &[(0.0, 0.0), (0.0, 0.03), (0.04, 0.03), (0.04, 0.0)], 12);
    }
    m.limb(Mat::Chrome, p3(0.0, 0.0, 0.1), p3(0.0, 0.0, 0.42), 0.022, 0.022, 10);
    let k = Mat::BlackLeather;
    pad(m, k, p3(-0.2, -0.27, 0.42), p3(0.2, 0.22, 0.52), 0.04, 0.02);
    for s in [-1.0, 1.0] {
        pad(m, trim, p3(s * 0.23 - 0.05, -0.27, 0.42), p3(s * 0.23 + 0.05, 0.2, 0.57), 0.04, 0.01);
        pipe(m, Mat::DarkMetal, &[p3(s * 0.3, 0.02, 0.44), p3(s * 0.33, 0.02, 0.62)], 0.018, 8);
        pad(m, k, p3(s * 0.33 - 0.045, -0.16, 0.62), p3(s * 0.33 + 0.045, 0.1, 0.65), 0.014, 0.004);
    }
    let lean = |p: V3| p3(p.x, p.y + (p.z - 0.5) * 0.2, p.z);
    cushion(m, k, p3(-0.18, 0.16, 0.5), p3(0.18, 0.26, 1.26), 0.045, 0.02, &lean);
    for s in [-1.0, 1.0] {
        cushion(m, trim, p3(s * 0.2 - 0.045, 0.1, 0.56), p3(s * 0.2 + 0.045, 0.26, 0.92), 0.04, 0.01, &lean);
        cushion(m, trim, p3(s * 0.2 - 0.04, 0.12, 0.96), p3(s * 0.2 + 0.04, 0.26, 1.18), 0.035, 0.01, &lean);
    }
    cushion(m, trim, p3(-0.13, 0.1, 1.06), p3(0.13, 0.18, 1.2), 0.035, 0.015, &lean);
}

// ------------------------------------------------------------------- rugs

/// A knotted rug with borders, corners and a medallion. The pattern is the
/// same in all four quarters, as on a loom, and new for every seed.
pub fn persian(m: &mut Model, w: f64, d: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "knotted rug");
    let k = max(0.022, max(w, d) / 170.0);
    let (nx, ny) = ((w / k / 2.0) as i64, (d / k / 2.0) as i64);
    let grounds = [(Mat::WoolRed, Mat::WoolNavy, Mat::WoolCream), (Mat::WoolNavy, Mat::WoolRed, Mat::WoolCream), (Mat::WoolCream, Mat::WoolRed, Mat::WoolNavy), (Mat::WoolRed, Mat::Olive, Mat::WoolCream)];
    let (ground, second, light) = grounds[rng.below(4)];
    let (seed, lobes, rings) = (rng.next(), 4.0 * (1 + rng.below(3)) as f64, rng.range(3.0, 6.0));
    let band = 7 + 2 * rng.below(4) as i64;
    let (lat, kind) = (9 + 2 * rng.below(3) as i64, rng.below(3));
    let pick = |i: i64, j: i64| -> Mat {
        let (i, j) = (if i < 0 { -1 - i } else { i }, if j < 0 { -1 - j } else { j });
        let e = (nx - 1 - i).min(ny - 1 - j);
        let along = if nx - 1 - i < ny - 1 - j { j } else { i };
        if e < 1 { return Mat::WoolNavy; }
        if e < 3 { return if (along / 2) % 2 == 0 { light } else { ground }; }
        let main = 3 + band;
        if e < main + 1 {
            // A flower and a leaf by turns along the broad border.
            let c = band / 2 + 3;
            let (u, v) = ((along % (band * 2)) - band, e - c);
            let r = u.abs() + v.abs();
            let leaf = ((along + band) % (band * 2)) - band;
            return if r == 0 { light } else if r <= band / 3 + 1 { ground } else if r == band / 3 + 2 { light } else if leaf.abs() + v.abs() <= 1 { light } else { second };
        }
        if e < main + 2 { return light; }
        if e < main + 4 { return if (along + e) % 3 == 0 { light } else { ground }; }
        if e < main + 5 { return second; }
        // The field: a medallion with lobes, corners that answer it, and
        // small flowers strewn between.
        let (fx, fy) = ((nx - main - 5) as f64, (ny - main - 5) as f64);
        let (u, v) = ((i as f64 + 0.5) / fx, (j as f64 + 0.5) / fy);
        let shape = |u: f64, v: f64| root(u * u + v * v) * (1.0 + 0.09 * cos(lobes * angle(v, u)));
        let r = shape(u, v);
        let q = shape(1.02 - u, 1.02 - v);
        // Flowers stand in rows, every other row moved half a step.
        let row = j / lat;
        let (p, q0) = ((i + (row % 2) * (lat / 2)) % lat - lat / 2, j % lat - lat / 2);
        let (o, s) = (p.abs().max(q0.abs()), p.abs() + q0.abs());
        let bloom = |a: Mat, b: Mat, c: Mat| match kind {
            0 => if s == 0 { b } else if s <= 2 { a } else if s == 4 && p != 0 && q0 != 0 { b } else { c },
            1 => if o == 0 { a } else if o == 1 { b } else if o == 2 && p.abs() != q0.abs() { a } else { c },
            _ => if s <= 1 { a } else if o <= 3 && p.abs() == q0.abs() { b } else if s == 3 && (p == 0 || q0 == 0) { a } else { c },
        };
        if r < 0.52 {
            let t = r / 0.52 * rings;
            return if t > rings - 0.36 { light } else if t.floor() as i64 % 2 == 0 { bloom(light, ground, second) } else { bloom(second, light, ground) };
        }
        if q < 0.44 {
            return if q > 0.4 { light } else { bloom(light, ground, second) };
        }
        bloom(light, second, ground)
    };
    let old = m.tint;
    for j in -ny..ny {
        let (y0, y1) = (j as f64 * k, (j + 1) as f64 * k);
        // Wool of another dyeing now and then, as on real ones.
        m.tint = (30.0 * (noise(j as f64 * 0.21, 1.5, seed) - 0.5)) as i8;
        let mut i = -nx;
        while i < nx {
            let c = pick(i, j);
            let mut n = i + 1;
            while n < nx && pick(n, j) == c && n - i < 24 {
                n += 1;
            }
            let (a, b) = (i as f64 * k, n as f64 * k);
            m.quad(c, p3(a, y0, 0.014), p3(b, y0, 0.014), p3(b, y1, 0.014), p3(a, y1, 0.014));
            i = n;
        }
    }
    m.tint = old;
    let (x, y) = (nx as f64 * k, ny as f64 * k);
    for (a, b) in [(p2(-x, -y), p2(x, -y)), (p2(x, -y), p2(x, y)), (p2(x, y), p2(-x, y)), (p2(-x, y), p2(-x, -y))] {
        m.quad(Mat::WoolNavy, p3(a.x, a.y, 0.0), p3(b.x, b.y, 0.0), p3(b.x, b.y, 0.014), p3(a.x, a.y, 0.014));
    }
    // Fringes at the two short ends.
    let (l, s) = if w > d { (y, x) } else { (x, y) };
    let n = (l * 2.0 / 0.035) as usize;
    for i in 0..n {
        let u = -l + (i as f64 + 0.5) * 0.035;
        for e in [-1.0, 1.0] {
            let (g, t) = (rng.range(-0.012, 0.012), rng.range(0.06, 0.09));
            let q = |a: f64, b: f64, z: f64| if w > d { p3(b, a, z) } else { p3(a, b, z) };
            m.tri(Mat::WoolCream, q(u - 0.008, e * s, 0.008), q(u + 0.008, e * s, 0.008), q(u + g, e * (s + t), 0.003));
        }
    }
}

/// A plaited rug of jute, square or round.
pub fn jute(m: &mut Model, w: f64, d: f64, round: bool) {
    m.el(Kind::Furniture, "plaited rug");
    if round {
        let r = min(w, d) / 2.0;
        let n = (r / 0.05) as usize;
        for i in 0..n {
            let (a, b) = (r * i as f64 / n as f64, r * (i + 1) as f64 / n as f64);
            m.lathe(Mat::Jute, 0.0, 0.0, &[(a, 0.006), ((a + b) / 2.0, 0.02), (b, 0.006)], 48, 0.0, TAU, 1);
        }
        return;
    }
    let n = (d / 0.06) as usize;
    let g: Vec<Vec<V3>> = (0..=n * 2).map(|i| {
        let y = -d / 2.0 + d * i as f64 / (n * 2) as f64;
        vec![p3(-w / 2.0, y, if i % 2 == 0 { 0.006 } else { 0.02 }), p3(w / 2.0, y, if i % 2 == 0 { 0.006 } else { 0.02 })]
    }).collect();
    m.grid(Mat::Jute, &g, false, 1);
    m.cube(Mat::Jute, -w / 2.0, -d / 2.0, 0.0, w / 2.0, d / 2.0, 0.006);
}

// ---------------------------------------------------- small things, tables

pub fn bottle(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    let h = rng.range(0.22, 0.34);
    let (r, neck) = (rng.range(0.032, 0.046), rng.range(0.55, 0.72));
    let mat = [Mat::BottleGreen, Mat::Amber, Mat::Amber, Mat::Screen, Mat::BottleGreen, Mat::Ceramic][rng.below(6)];
    let label = [Mat::Linen, Mat::Gold, Mat::RedPaint, Mat::Screen][rng.below(4)];
    m.lathe(mat, x, y, &[(0.0, z), (r, z + 0.004), (r, z + h * (neck - 0.1)), (r * 0.62, z + h * (neck + 0.02)), (0.013, z + h * (neck + 0.1)), (0.013, z + h * 0.94)], 12, 0.0, TAU, 1);
    m.lathe(label, x, y, &[(r + 0.001, z + h * 0.14), (r + 0.001, z + h * (neck - 0.2))], 12, 0.0, TAU, 2);
    m.lathe([Mat::Gold, Mat::Screen, Mat::DarkTimber][rng.below(3)], x, y, &[(0.0155, z + h * 0.9), (0.0155, z + h), (0.0, z + h)], 10, 0.0, TAU, 2);
}
pub fn glass(m: &mut Model, x: f64, y: f64, z: f64, stem: bool) {
    if stem {
        m.lathe(Mat::Glass, x, y, &[(0.0, z), (0.034, z + 0.002), (0.005, z + 0.01), (0.004, z + 0.09), (0.034, z + 0.13), (0.03, z + 0.2)], 14, 0.0, TAU, 1);
    } else {
        m.lathe(Mat::Glass, x, y, &[(0.0, z), (0.034, z + 0.002), (0.038, z + 0.09)], 12, 0.0, TAU, 1);
        m.lathe(Mat::Amber, x, y, &[(0.033, z + 0.004), (0.035, z + 0.035), (0.0, z + 0.035)], 12, 0.0, TAU, 2);
    }
}
/// A candle, burnt down as far as it happens to be.
pub fn candle(m: &mut Model, x: f64, y: f64, z: f64, h: f64, r: f64) {
    m.lathe(Mat::Ceramic, x, y, &[(r, z), (r, z + h), (r * 0.8, z + h * 0.97), (0.0, z + h * 0.95)], 14, 0.0, TAU, 1);
    m.lathe(Mat::AmberLight, x, y, &[(0.0, z + h + 0.002), (0.0085, z + h + 0.016), (0.005, z + h + 0.034), (0.0, z + h + 0.052)], 8, 0.0, TAU, 1);
}
pub fn candles(m: &mut Model, x: f64, y: f64, z: f64, n: usize, rng: &mut Rng) {
    m.el(Kind::Ornament, "candles");
    for i in 0..n {
        let (a, r) = (i as f64 * 2.4, 0.05 * root(i as f64) * 1.7);
        let h = rng.range(0.06, 0.24);
        candle(m, x + r * cos(a), y + r * sin(a), z, h, rng.range(0.022, 0.04));
    }
}
/// A box of black iron and glass with a candle in it.
pub fn lantern(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    m.el(Kind::Ornament, "lantern");
    let w = h * 0.24;
    for (a, b) in [(-w, -w), (w, -w), (w, w), (-w, w)] {
        m.bar(Mat::DarkMetal, p3(x + a, y + b, z), p3(x + a, y + b, z + h * 0.7), 0.012, 0.012);
    }
    m.cube(Mat::DarkMetal, x - w - 0.01, y - w - 0.01, z, x + w + 0.01, y + w + 0.01, z + 0.02);
    m.lathe(Mat::DarkMetal, x, y, &[(w * 1.5, z + h * 0.7), (w * 1.4, z + h * 0.73), (w * 0.4, z + h * 0.88), (w * 0.4, z + h * 0.92), (0.0, z + h * 0.92)], 4, PI / 4.0, TAU + PI / 4.0, 2);
    candle(m, x, y, z + 0.02, h * 0.3, h * 0.08);
}
pub fn books_flat(m: &mut Model, x: f64, y: f64, z: f64, n: usize, rng: &mut Rng) -> f64 {
    let mut h = z;
    for _ in 0..n {
        let (t, w, d, a) = (rng.range(0.018, 0.045), rng.range(0.1, 0.13), rng.range(0.13, 0.17), rng.range(-0.3, 0.3));
        let k = [Mat::WoolRed, Mat::Screen, Mat::Boucle, Mat::Olive, Mat::WoolNavy, Mat::Leather][rng.below(6)];
        at(m, x, y, h, a, |m| {
            m.cube(k, -w, -d, 0.0, w, d, 0.003);
            m.cube(Mat::Linen, -w + 0.004, -d + 0.004, 0.003, w - 0.004, d - 0.004, t - 0.003);
            m.cube(k, -w, -d, t - 0.003, w, d, t);
            m.cube(k, -w - 0.002, -d, 0.0, -w, d, t);
        });
        h += t;
    }
    h
}
fn tray(m: &mut Model, x: f64, y: f64, z: f64, w: f64, d: f64, rng: &mut Rng) {
    m.cube(Mat::Walnut, x - w, y - d, z, x + w, y + d, z + 0.012);
    for (a, b, c, e) in [(-w, -d, w, -d + 0.012), (-w, d - 0.012, w, d), (-w, -d, -w + 0.012, d), (w - 0.012, -d, w, d)] {
        m.cube(Mat::Walnut, x + a, y + b, z, x + c, y + e, z + 0.045);
    }
    for i in 0..3 {
        let u = x + (i as f64 - 1.0) * w * 0.6;
        if rng.chance(0.5) { bottle(m, u, y + d * 0.35, z + 0.012, rng) } else { glass(m, u, y, z + 0.012, false) }
    }
}
/// What lies about on a table where people live.
pub fn lived_in(m: &mut Model, w: f64, d: f64, z: f64, rng: &mut Rng) {
    let n = max(w * d * 7.0, 2.0) as usize;
    let mut used: Vec<V2> = Vec::new();
    for _ in 0..n * 6 {
        if used.len() >= n { break; }
        let p = p2(rng.range(-0.8, 0.8) * w / 2.0, rng.range(-0.76, 0.76) * d / 2.0);
        if used.iter().any(|q| dist2(*q, p) < 0.3) { continue; }
        used.push(p);
        match rng.below(7) {
            0 => { books_flat(m, p.x, p.y, z, 1 + rng.below(3), rng); }
            1 => candles(m, p.x, p.y, z, 1 + rng.below(4), rng),
            2 => if w > 1.1 { tray(m, p.x, p.y, z, 0.2, 0.13, rng) } else { glass(m, p.x, p.y, z, false) },
            3 => {
                m.lathe([Mat::Ceramic, Mat::DarkMetal, Mat::Bronze][rng.below(3)], p.x, p.y, &[(0.0, z), (0.05, z), (0.13, z + 0.05), (0.125, z + 0.055), (0.0, z + 0.02)], 22, 0.0, TAU, 1);
                for i in 0..5 {
                    let a = i as f64 * 1.26;
                    orb(m, [Mat::Lime, Mat::WoolRed, Mat::Amber][i % 3], p3(p.x + 0.055 * cos(a), p.y + 0.055 * sin(a), z + 0.065), p3(0.035, 0.035, 0.033), 10);
                }
            }
            4 => { glass(m, p.x, p.y, z, false); glass(m, p.x + 0.1, p.y + 0.05, z, false); }
            5 => {
                m.lathe([Mat::Ceramic, Mat::DarkMetal, Mat::BottleGreen][rng.below(3)], p.x, p.y, &[(0.0, z), (0.05, z), (0.075, z + 0.08), (0.03, z + 0.17), (0.04, z + 0.21)], 18, 0.0, TAU, 1);
                twigs(m, p3(p.x, p.y, z + 0.19), 0.34, 9, rng);
            }
            _ => { m.lathe(Mat::Ceramic, p.x, p.y, &[(0.0, z + 0.003), (0.03, z + 0.003), (0.042, z + 0.08), (0.038, z + 0.08), (0.028, z + 0.012), (0.0, z + 0.012)], 16, 0.0, TAU, 1); }
        }
    }
}

/// Low tables: a block of black marble, blocks of end grain in a square, a
/// round plate of hammered iron, or planks on a sledge.
pub fn low_table(m: &mut Model, w: f64, d: f64, sort: usize, rng: &mut Rng) {
    m.el(Kind::Furniture, "low table");
    let top = match sort % 4 {
        0 => {
            m.cube(Mat::DarkMetal, -w / 2.0 + 0.05, -d / 2.0 + 0.05, 0.0, w / 2.0 - 0.05, d / 2.0 - 0.05, 0.05);
            pad(m, Mat::BlackMarble, p3(-w / 2.0, -d / 2.0, 0.05), p3(w / 2.0, d / 2.0, 0.36), 0.006, 0.0);
            0.36
        }
        1 => {
            let s = 0.3;
            let (nx, ny) = (max((w / s + 0.5).floor(), 1.0) as usize, max((d / s + 0.5).floor(), 1.0) as usize);
            for i in 0..nx {
                for j in 0..ny {
                    let (x, y) = ((i as f64 - nx as f64 / 2.0) * s, (j as f64 - ny as f64 / 2.0) * s);
                    m.tint = rng.range(-70.0, 70.0) as i8;
                    let h = 0.35 + rng.range(-0.006, 0.006);
                    pad(m, [Mat::Walnut, Mat::Timber, Mat::DarkTimber][rng.below(3)], p3(x + 0.003, y + 0.003, 0.03), p3(x + s - 0.003, y + s - 0.003, h), 0.014, 0.0);
                }
            }
            m.tint = 0;
            0.358
        }
        2 => {
            let r = min(w, d) / 2.0;
            m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.0, 0.34), (r - 0.02, 0.34), (r, 0.35), (r, 0.385), (r - 0.012, 0.395), (r - 0.04, 0.38), (0.0, 0.38)], 56, 0.0, TAU, 1);
            m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(r * 0.5, 0.0), (r * 0.52, 0.02), (r * 0.34, 0.14), (r * 0.4, 0.34)], 40, 0.0, TAU, 1);
            0.38
        }
        _ => {
            let n = (d / 0.16 + 0.5).floor() as usize;
            let s = d / n as f64;
            for i in 0..n {
                m.tint = rng.range(-50.0, 50.0) as i8;
                let e = rng.range(-0.02, 0.02);
                pad(m, Mat::Walnut, p3(-w / 2.0 + e, -d / 2.0 + s * i as f64 + 0.002, 0.31), p3(w / 2.0 + e, -d / 2.0 + s * (i + 1) as f64 - 0.002, 0.365), 0.007, 0.0);
            }
            m.tint = 0;
            for x in [-1.0, 1.0] {
                let q = x * (w / 2.0 - 0.18);
                pipe(m, Mat::DarkMetal, &[p3(q, -d / 2.0 + 0.08, 0.31), p3(q, -d / 2.0 + 0.08, 0.02), p3(q, d / 2.0 - 0.08, 0.02), p3(q, d / 2.0 - 0.08, 0.31)], 0.016, 4);
            }
            0.365
        }
    };
    lived_in(m, if sort % 4 == 2 { min(w, d) * 0.7 } else { w }, if sort % 4 == 2 { min(w, d) * 0.7 } else { d }, top, rng);
}
pub fn side_table(m: &mut Model, rng: &mut Rng) {
    m.el(Kind::Furniture, "side table");
    let r = rng.range(0.19, 0.27);
    let top = [Mat::Walnut, Mat::BlackMarble, Mat::Marble, Mat::Bronze][rng.below(4)];
    m.lathe(top, 0.0, 0.0, &[(0.0, 0.5), (r - 0.008, 0.5), (r, 0.508), (r, 0.522), (r - 0.008, 0.53), (0.0, 0.53)], 30, 0.0, TAU, 1);
    for i in 0..3 {
        let a = i as f64 / 3.0 * TAU;
        m.limb(Mat::DarkMetal, p3(r * 0.95 * cos(a), r * 0.95 * sin(a), 0.0), p3(r * 0.5 * cos(a), r * 0.5 * sin(a), 0.5), 0.008, 0.011, 7);
    }
    if rng.chance(0.5) { shade_lamp(m, 0.0, 0.0, 0.53, rng.range(0.42, 0.56)) } else { candles(m, 0.0, 0.03, 0.53, 3, rng); glass(m, r * 0.5, -r * 0.4, 0.53, false) }
}
pub fn shade_lamp(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    m.el(Kind::Ornament, "table lamp");
    m.lathe(Mat::DarkMetal, x, y, &[(0.0, z), (h * 0.18, z), (h * 0.18, z + 0.015), (0.014, z + 0.03), (0.01, z + h * 0.7)], 20, 0.0, TAU, 1);
    m.lathe(Mat::Boucle, x, y, &[(h * 0.34, z + h * 0.56), (h * 0.24, z + h)], 28, 0.0, TAU, 1);
    orb(m, Mat::Lamp, p3(x, y, z + h * 0.74), p3(0.032, 0.032, 0.045), 10);
}
pub fn arc_lamp(m: &mut Model, h: f64, out: f64) {
    m.el(Kind::Ornament, "arched lamp");
    m.lathe(Mat::BlackMarble, 0.0, 0.0, &[(0.0, 0.0), (0.17, 0.0), (0.17, 0.05), (0.0, 0.055)], 28, 0.0, TAU, 2);
    let p = curve(p3(0.0, 0.0, 0.05), p3(0.0, 0.0, h * 1.25), p3(0.0, -out * 0.9, h * 1.25), p3(0.0, -out, h * 0.86), 22);
    pipe(m, Mat::Bronze, &p, 0.012, 8);
    m.lathe(Mat::Bronze, 0.0, -out, &[(0.02, h * 0.86), (0.1, h * 0.83), (0.17, h * 0.75), (0.165, h * 0.75), (0.09, h * 0.815)], 26, 0.0, TAU, 1);
    orb(m, Mat::Lamp, p3(0.0, -out, h * 0.77), p3(0.045, 0.045, 0.045), 10);
}

// ----------------------------------------------------------------- plants

/// One leaf that hangs from its stalk and folds along its rib.
pub fn blade(m: &mut Model, a: V3, out: V3, l: f64, w: f64, droop: f64) {
    let side = unit(cross(out, p3(0.0, 0.0, 1.0)));
    let q = |t: f64| add(a, add(mul(out, l * t), p3(0.0, 0.0, -droop * l * t * t)));
    let n = if l > 0.18 { 7 } else { 3 };
    let half = |t: f64| w * (0.05 + sin(PI * root(t)) * 0.95) * if t > 0.999 { 0.0 } else { 1.0 };
    let edge = |t: f64, s: f64| { let k = half(t); add(q(t), add(mul(side, s * k), p3(0.0, 0.0, k * 0.32 + 0.05 * w * sin(t * 14.0 + s)))) };
    let up = |t: f64, s: f64| { let d = sub(q(min(t + 0.05, 1.0)), q(max(t - 0.05, 0.0))); let a = unit(cross(add(mul(side, 1.0), p3(0.0, 0.0, 0.32 * s)), d)); if a.z < 0.0 { mul(a, -1.0) } else { a } };
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        for s in [-1.0, 1.0] {
            let (a, b, c, d) = (q(t0), edge(t0, s), edge(t1, s), q(t1));
            let (na, nb) = (up(t0, s), up(t1, s));
            // Seen from above, both halves turn the same way.
            if s > 0.0 {
                m.tri_n(Mat::PlantLeaf, a, c, b, na, nb, na);
                m.tri_n(Mat::PlantLeaf, a, d, c, na, nb, nb);
            } else {
                m.tri_n(Mat::PlantLeaf, a, b, c, na, na, nb);
                m.tri_n(Mat::PlantLeaf, a, c, d, na, nb, nb);
            }
        }
    }
}
fn twigs(m: &mut Model, a: V3, l: f64, n: usize, rng: &mut Rng) {
    for i in 0..n {
        let (t, e) = (i as f64 * 2.4 + rng.unit(), rng.range(0.3, 1.1));
        let tip = add(a, p3(l * 0.55 * sin(e) * cos(t), l * 0.55 * sin(e) * sin(t), l * cos(e)));
        m.limb(Mat::DarkTimber, a, tip, 0.0028, 0.0016, 4);
        for k in 1..4 {
            let p = add(a, mul(sub(tip, a), k as f64 / 3.2));
            let b = t + k as f64 * 2.0;
            blade(m, p, unit(p3(cos(b), sin(b), 0.5)), l * 0.24, l * 0.055, 0.4);
        }
    }
}
fn pot(m: &mut Model, r: f64, rng: &mut Rng) -> f64 {
    let mat = [Mat::Ceramic, Mat::DarkMetal, Mat::RedClay, Mat::Concrete, Mat::BlackMarble][rng.below(5)];
    let h = r * rng.range(1.5, 2.1);
    let belly = rng.range(0.92, 1.18);
    m.lathe(mat, 0.0, 0.0, &[(0.0, 0.0), (r * 0.66, 0.0), (r * 0.72, h * 0.04), (r * belly, h * 0.55), (r, h * 0.94), (r * 1.04, h), (r * 0.93, h), (r * 0.9, h * 0.9), (0.0, h * 0.9)], 28, 0.0, TAU, 1);
    m.lathe(Mat::Earth, 0.0, 0.0, &[(r * 0.92, h * 0.91), (r * 0.5, h * 0.95), (0.0, h * 0.94)], 16, 0.0, TAU, 1);
    h * 0.93
}
/// A plant in its pot: a fig with broad leaves, a palm, a banana, or a bush
/// of small leaves.
pub fn green(m: &mut Model, h: f64, sort: usize, rng: &mut Rng) {
    m.el(Kind::Furniture, "plant in a pot");
    let z = pot(m, limit(h * 0.14, 0.09, 0.3), rng);
    let c = p3(0.0, 0.0, z);
    match sort % 4 {
        0 => {
            for k in 0..2 + rng.below(3) {
                let a = k as f64 * 2.3 + rng.unit();
                let top = p3(h * 0.2 * cos(a), h * 0.2 * sin(a), z + (h - z) * rng.range(0.72, 1.0));
                let stem = curve(c, p3(0.0, 0.0, lerp(z, top.z, 0.4)), p3(top.x, top.y, lerp(z, top.z, 0.6)), top, 8);
                pipe(m, Mat::DarkTimber, &stem, 0.012, 6);
                for i in 3..=16 {
                    let p = stem[(i / 2).min(8)];
                    let b = i as f64 * 2.4 + a;
                    blade(m, add(p, p3(0.0, 0.0, 0.03 * (i % 2) as f64)), unit(p3(cos(b), sin(b), rng.range(0.1, 0.9))), rng.range(0.2, 0.32), rng.range(0.07, 0.1), rng.range(0.2, 0.6));
                }
            }
        }
        1 => {
            let n = 11 + rng.below(6);
            for i in 0..n {
                let a = i as f64 * 2.4;
                let (up, out) = (rng.range(0.55, 1.0), rng.range(0.35, 0.62));
                let tip = p3(h * out * cos(a), h * out * sin(a), z + (h - z) * up * 0.62);
                let rib = curve(c, p3(h * 0.05 * cos(a), h * 0.05 * sin(a), z + (h - z) * up * 0.7), p3(h * out * 0.6 * cos(a), h * out * 0.6 * sin(a), z + (h - z) * up * 1.12), tip, 12);
                pipe(m, Mat::PlantLeaf, &rib, 0.0045, 4);
                for k in 3..12 {
                    let d = unit(sub(rib[k + 1], rib[k]));
                    let s = unit(cross(d, p3(0.0, 0.0, 1.0)));
                    let l = h * 0.17 * sin(PI * (k as f64 - 1.5) / 11.5);
                    for e in [-1.0, 1.0] {
                        let o = unit(add(mul(s, e), add(mul(d, 0.55), p3(0.0, 0.0, -0.28))));
                        let w = mul(d, 0.013);
                        let t = add(rib[k], mul(o, l));
                        m.tri(Mat::PlantLeaf, sub(rib[k], w), add(rib[k], w), t);
                        let mid = add(rib[k], mul(d, h * 0.022));
                        m.tri(Mat::PlantLeaf, sub(mid, w), add(mid, w), add(mid, mul(o, l * 0.97)));
                    }
                }
            }
        }
        2 => {
            for i in 0..7 + rng.below(4) {
                let a = i as f64 * 2.4;
                let up = rng.range(0.5, 0.86);
                let p = p3(h * 0.13 * cos(a), h * 0.13 * sin(a), z + (h - z) * up * 0.6);
                m.limb(Mat::PlantLeaf, c, p, 0.014, 0.007, 6);
                blade(m, p, unit(p3(cos(a), sin(a), 1.5)), h * 0.42, h * 0.075, 0.5);
            }
        }
        _ => {
            for i in 0..46 {
                let (a, e) = (i as f64 * 2.4, rng.range(0.15, 1.35));
                let r = h * rng.range(0.16, 0.36);
                let p = add(c, p3(r * sin(e) * cos(a), r * sin(e) * sin(a), (h - z) * 0.2 + r * 1.5 * cos(e)));
                m.limb(Mat::DarkTimber, c, p, 0.004, 0.002, 4);
                for k in 0..5 {
                    let b = a + k as f64 * 1.26;
                    blade(m, p, unit(p3(cos(b), sin(b), rng.range(-0.2, 0.8))), h * 0.075, h * 0.022, 0.3);
                }
            }
        }
    }
}
/// A long trough with plants of several kinds.
pub fn planter(m: &mut Model, w: f64, d: f64, h: f64, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "planter");
    for (a, b, c, e) in [(-w, -d, w, -d + 0.14), (-w, d - 0.14, w, d), (-w, -d + 0.14, -w + 0.14, d - 0.14), (w - 0.14, -d + 0.14, w, d - 0.14)] {
        m.cube(mat, a / 2.0, b / 2.0, 0.0, c / 2.0, e / 2.0, h);
    }
    m.cube(Mat::DarkTimber, -w / 2.0 - 0.04, -d / 2.0 - 0.04, h, w / 2.0 + 0.04, -d / 2.0 + 0.24, h + 0.05);
    m.cube(Mat::DarkTimber, -w / 2.0 - 0.04, d / 2.0 - 0.24, h, w / 2.0 + 0.04, d / 2.0 + 0.04, h + 0.05);
    m.cube(Mat::Earth, -w / 2.0 + 0.06, -d / 2.0 + 0.06, 0.0, w / 2.0 - 0.06, d / 2.0 - 0.06, h - 0.06);
    let n = max((w * d * 1.6).floor(), 2.0) as usize;
    for i in 0..n {
        let x = (i as f64 + 0.5) / n as f64 * (w - 0.5) - (w - 0.5) / 2.0;
        let (y, tall, k, t) = (rng.range(-0.25, 0.25) * d, rng.range(0.7, 1.7), rng.below(4), rng.range(0.0, 6.0));
        at(m, x, y, h - 0.36, t, |m| green(m, tall, k, rng));
    }
}

// ----------------------------------------------------------- walls of life

/// Shelves of dark wood with a line of light under each board.
pub fn lit_shelves(m: &mut Model, w: f64, h: f64, what: usize, rng: &mut Rng) {
    m.el(Kind::Furniture, "lit shelves");
    let d = 0.32;
    let wood = [Mat::Walnut, Mat::DarkTimber][rng.below(2)];
    let bays = max((w / 0.95 + 0.4).floor(), 1.0) as usize;
    let s = w / bays as f64;
    m.cube(Mat::DarkMetal, -w / 2.0, d / 2.0 - 0.015, 0.0, w / 2.0, d / 2.0, h);
    for i in 0..=bays {
        let x = -w / 2.0 + s * i as f64;
        m.cube(wood, x - 0.015, -d / 2.0, 0.0, x + 0.015, d / 2.0, h);
    }
    let rows = max((h / 0.4).floor(), 2.0) as usize;
    for r in 0..=rows {
        let z = lerp(0.08, h - 0.03, r as f64 / rows as f64);
        m.cube(wood, -w / 2.0, -d / 2.0, z, w / 2.0, d / 2.0, z + 0.028);
        if r == rows { break; }
        let room = (h - 0.11) / rows as f64 - 0.06;
        for i in 0..bays {
            let (x0, x1) = (-w / 2.0 + s * i as f64 + 0.03, -w / 2.0 + s * (i + 1) as f64 - 0.03);
            if r + 1 < rows { m.cube(Mat::Lamp, x0 + 0.02, d / 2.0 - 0.035, z + room + 0.052, x1 - 0.02, d / 2.0 - 0.025, z + room + 0.058); }
            let z = z + 0.028;
            match if what == 9 { rng.below(5) } else { what } {
                0 => { let mut x = x0 + 0.06; while x < x1 - 0.04 { bottle(m, x, rng.range(-0.05, 0.06), z, rng); x += rng.range(0.095, 0.13); } }
                1 => at(m, 0.0, d / 2.0, 0.0, 0.0, |m| { let f = m.frame; m.frame = Frame { x: f.x, y: f.y, z: f.z, c: -f.c, s: -f.s }; crate::decor::books(m, -x1, -x0, 0.02, z, min(room, 0.32), rng); m.frame = f; }),
                2 => {
                    // Wine, lying, in a lattice.
                    let (nx, nz) = (((x1 - x0) / 0.105) as usize, (room / 0.105) as usize);
                    for a in 0..nx { for b in 0..nz {
                        if rng.chance(0.16) { continue; }
                        let (x, q) = (x0 + 0.055 + a as f64 * 0.105, z + 0.05 + b as f64 * 0.105);
                        m.limb(Mat::BottleGreen, p3(x, 0.12, q), p3(x, -0.08, q), 0.038, 0.038, 9);
                        m.limb([Mat::Gold, Mat::WoolRed, Mat::Screen][rng.below(3)], p3(x, -0.08, q), p3(x, -0.17, q), 0.017, 0.015, 8);
                    } }
                }
                3 => { let mut x = x0 + 0.14; while x < x1 - 0.12 { helmet(m, x, 0.0, z, rng); x += 0.31; } }
                _ => {
                    let x = (x0 + x1) / 2.0;
                    match rng.below(4) {
                        0 => { let mut a = x0 + 0.05; while a < x1 - 0.04 { m.cube([Mat::WoolRed, Mat::Screen, Mat::Boucle, Mat::Olive][rng.below(4)], a, -0.1, z, a + 0.006, 0.14, z + 0.3f64.min(room)); a += 0.011; } }
                        1 => { books_flat(m, x - 0.18, 0.0, z, 4, rng); candles(m, x + 0.2, 0.0, z, 3, rng); }
                        2 => m.lathe([Mat::Ceramic, Mat::Bronze, Mat::RedClay][rng.below(3)], x, 0.0, &[(0.0, z), (0.06, z), (0.1, z + 0.12), (0.045, z + 0.22), (0.055, z + 0.27)], 22, 0.0, TAU, 1),
                        _ => at(m, x, 0.0, z, 0.0, |m| green(m, min(room, 0.32), 3, rng)),
                    }
                }
            }
        }
    }
}
fn helmet(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    let k = [Mat::CarPaint, Mat::Screen, Mat::ShellWhite, Mat::Coral, Mat::Olive][rng.below(5)];
    orb(m, k, p3(x, y, z + 0.135), p3(0.115, 0.14, 0.135), 18);
    let g: Vec<Vec<V3>> = (0..=3).map(|i| (0..=10).map(|j| {
        let (a, b) = (lerp(-0.12, 0.42, i as f64 / 3.0), lerp(-PI * 0.82, -PI * 0.18, j as f64 / 10.0));
        p3(x + 0.118 * cos(a) * cos(b), y + 0.143 * cos(a) * sin(b), z + 0.135 + 0.138 * sin(a))
    }).collect()).collect();
    m.grid(Mat::Mirror, &g, false, 1);
}
/// Stones laid dry, each its own size, as a wall or a chimney breast.
pub fn stone_face(m: &mut Model, x0: f64, x1: f64, y: f64, z1: f64, hole: Option<[f64; 4]>, rng: &mut Rng) {
    m.el(Kind::Ornament, "wall of rough stone");
    m.cube(Mat::DarkMetal, x0 + 0.02, y, 0.0, x1 - 0.02, y + 0.02, z1);
    let mut z = 0.0;
    while z < z1 - 0.05 {
        let h = min(rng.range(0.13, 0.3), z1 - z);
        let mut x = x0;
        while x < x1 - 0.02 {
            let mut w = rng.range(0.18, 0.55);
            if x1 - x - w < 0.16 { w = x1 - x; }
            if let Some(o) = hole {
                if x + w > o[0] && x < o[2] && z + h > o[1] && z < o[3] {
                    if x < o[0] - 0.06 { w = o[0] - x; } else { x = max(x + 0.02, o[2]); continue; }
                }
            }
            m.tint = rng.range(-80.0, 60.0) as i8;
            let out = rng.range(0.05, 0.15);
            let e: Vec<f64> = (0..8).map(|_| rng.range(0.004, 0.035)).collect();
            let (a, b, c, d) = (x + e[0], x + w - e[1], z + e[2], z + h - e[3]);
            m.hexa(Mat::RoughStone, [
                p3(a, y - out * 0.9, c + e[4]), p3(b, y - out, c), p3(x + w - 0.004, y, z + 0.004), p3(x + 0.004, y, z + 0.004),
                p3(a, y - out, d - e[5]), p3(b - e[6], y - out * 0.94, d), p3(x + w - 0.004, y, z + h - 0.004), p3(x + 0.004, y, z + h - 0.004),
            ]);
            x += w;
        }
        z += h;
    }
    m.tint = 0;
}
fn flames(m: &mut Model, w: f64, z: f64, rng: &mut Rng) {
    for i in 0..5 {
        let x = (i as f64 / 4.0 - 0.5) * w * 0.7;
        m.limb(Mat::DarkTimber, p3(x - 0.12, rng.range(-0.08, 0.02), z + 0.04), p3(x + 0.12, rng.range(0.0, 0.1), z + rng.range(0.06, 0.12)), 0.035, 0.03, 8);
    }
    for i in 0..9 {
        let (x, y, h) = ((i as f64 / 8.0 - 0.5) * w * 0.72, rng.range(-0.06, 0.08), rng.range(0.14, 0.36));
        let s = rng.range(-0.03, 0.03);
        cushion(m, Mat::AmberLight, p3(-0.03, -0.022, 0.0), p3(0.03, 0.022, h), 0.02, 0.0, &|p| {
            let t = p.z / h;
            let k = (1.0 - t) * (0.6 + 1.6 * t);
            p3(x + p.x * k + s * sin(t * 5.0), y + p.y * k, z + 0.07 + p.z)
        });
    }
}
/// A hearth in a breast of rough stone.
pub fn stone_hearth(m: &mut Model, w: f64, h: f64, rng: &mut Rng) {
    let o = [-w * 0.27, 0.36, w * 0.27, 1.05];
    stone_face(m, -w / 2.0, w / 2.0, 0.0, h, Some(o), rng);
    m.el(Kind::Furniture, "hearth");
    pad(m, Mat::BlackMarble, p3(-w / 2.0 - 0.06, -0.5, 0.0), p3(w / 2.0 + 0.06, 0.0, 0.34), 0.012, 0.0);
    pad(m, Mat::DarkTimber, p3(-w * 0.42, -0.3, 1.16), p3(w * 0.42, 0.0, 1.3), 0.015, 0.0);
    m.cube(Mat::Screen, o[0], -0.01, o[1], o[2], -0.004, o[3]);
    at(m, 0.0, -0.16, 0.34, 0.0, |m| flames(m, w * 0.44, 0.0, rng));
    candles(m, -w * 0.3, -0.16, 1.3, 4, rng);
    books_flat(m, w * 0.3, -0.15, 1.3, 3, rng);
    logs(m, w / 2.0 - 0.32, -0.26, 0.34, rng);
}
fn logs(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    for r in 0..3 {
        for i in 0..4 - r {
            let q = x + (i as f64 - (3 - r) as f64 / 2.0) * 0.105;
            let (a, b) = (p3(q, y - 0.17, z + 0.05 + r as f64 * 0.09), p3(q, y + 0.17, z + 0.05 + r as f64 * 0.09));
            m.limb(Mat::Timber, a, b, 0.05, 0.05 - rng.unit() * 0.008, 9);
            m.limb(Mat::Oak, a, p3(a.x, a.y - 0.002, a.z), 0.048, 0.0, 9);
        }
    }
}
/// A stove of cast iron with its pipe up to the ceiling.
pub fn iron_stove(m: &mut Model, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "iron stove");
    pad(m, Mat::BlackMarble, p3(-0.45, -0.45, 0.0), p3(0.45, 0.4, 0.03), 0.008, 0.0);
    legs(m, Mat::DarkMetal, 0.2, 0.16, 0.2, 0.02, 0.03);
    pad(m, Mat::DarkMetal, p3(-0.29, -0.22, 0.2), p3(0.29, 0.22, 0.3), 0.02, 0.0);
    pad(m, Mat::DarkMetal, p3(-0.29, -0.22, 0.78), p3(0.29, 0.22, 0.88), 0.03, 0.0);
    m.cube(Mat::DarkMetal, -0.28, 0.18, 0.28, 0.28, 0.21, 0.8);
    for s in [-1.0, 1.0] {
        m.cube(Mat::DarkMetal, s * 0.27 - 0.015, -0.2, 0.28, s * 0.27 + 0.015, 0.2, 0.8);
        m.cube(Mat::DarkMetal, s * 0.24 - 0.025, -0.23, 0.3, s * 0.24 + 0.025, -0.2, 0.78);
    }
    m.cube(Mat::Glass, -0.22, -0.215, 0.32, 0.22, -0.21, 0.76);
    flames(m, 0.44, 0.3, rng);
    m.lathe(Mat::DarkMetal, 0.0, 0.05, &[(0.09, 0.88), (0.075, 0.92), (0.075, h)], 20, 0.0, TAU, 2);
    logs(m, 0.62, 0.05, 0.0, rng);
}
/// A picture that gives light: mountains one behind the other under a sky.
fn view(m: &mut Model, x0: f64, x1: f64, y: f64, z0: f64, z1: f64, rng: &mut Rng) {
    let (seed, w, h) = (rng.next(), x1 - x0, z1 - z0);
    m.cube(Mat::BlueLight, x0, y, z0, x1, y + 0.002, z1);
    for (k, mat) in [(0usize, Mat::WoolCream), (1, Mat::Slate), (2, Mat::PlantLeaf), (3, Mat::Screen)] {
        let top = |i: usize| z0 + h * (0.74 - 0.19 * k as f64) * (0.55 + 0.62 * noise(i as f64 * (0.21 + 0.12 * k as f64), k as f64 * 7.0 + 0.5, seed));
        for i in 0..36 {
            let (a, b) = (x0 + w * i as f64 / 36.0, x0 + w * (i + 1) as f64 / 36.0);
            let q = y - 0.001 * (k + 1) as f64;
            m.quad(mat, p3(a, q, z0), p3(b, q, z0), p3(b, q, min(top(i + 1), z1)), p3(a, q, min(top(i), z1)));
        }
    }
}
/// A great screen on a low cabinet, with loudspeakers.
pub fn screen_wall(m: &mut Model, w: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "media cabinet");
    let wood = [Mat::Walnut, Mat::DarkTimber, Mat::Oak][rng.below(3)];
    let c = w + 0.7;
    pad(m, wood, p3(-c / 2.0, -0.24, 0.12), p3(c / 2.0, 0.22, 0.5), 0.008, 0.0);
    m.cube(Mat::DarkMetal, -c / 2.0 + 0.1, -0.18, 0.0, c / 2.0 - 0.1, 0.2, 0.12);
    let n = (c / 0.022) as usize;
    for i in 0..n {
        if i % 28 == 0 { continue; }
        let x = -c / 2.0 + 0.012 + i as f64 * 0.022;
        m.cube(wood, x, -0.252, 0.14, x + 0.012, -0.24, 0.48);
    }
    m.cube(Mat::Lamp, -c / 2.0 + 0.05, 0.21, 0.5, c / 2.0 - 0.05, 0.215, 0.505);
    m.el(Kind::Furniture, "screen");
    let (h, z) = (w * 9.0 / 16.0, 0.66);
    m.cube(Mat::Screen, -w / 2.0, 0.17, z, w / 2.0, 0.2, z + h);
    view(m, -w / 2.0 + 0.012, w / 2.0 - 0.012, 0.166, z + 0.012, z + h - 0.012, rng);
    m.cube(Mat::DarkMetal, -w * 0.3, -0.06, 0.5, w * 0.3, 0.06, 0.58);
    for s in [-1.0, 1.0] {
        speaker(m, s * (c / 2.0 + 0.22), 0.0, rng.range(0.95, 1.2));
    }
    pad(m, Mat::Screen, p3(c * 0.34 - 0.14, -0.12, 0.5), p3(c * 0.34 + 0.14, 0.12, 0.56), 0.01, 0.0);
}
fn speaker(m: &mut Model, x: f64, y: f64, h: f64) {
    m.el(Kind::Furniture, "loudspeaker");
    pad(m, Mat::DarkTimber, p3(x - 0.13, y - 0.17, 0.0), p3(x + 0.13, y + 0.17, h), 0.014, 0.0);
    for (z, r) in [(h * 0.3, 0.095), (h * 0.58, 0.095), (h * 0.84, 0.04)] {
        for (r0, r1, o0, o1, k) in [(r, r * 0.86, 0.0, -0.012, Mat::Chrome), (r * 0.86, r * 0.3, -0.008, 0.02, Mat::Rubber), (r * 0.3, 0.0, 0.004, -0.012, Mat::DarkMetal)] {
            let g: Vec<Vec<V3>> = [(r0, o0), (r1, o1)].iter().map(|(q, o)| (0..=22).map(|j| {
                let a = j as f64 / 22.0 * TAU;
                p3(x + q * cos(a), y - 0.172 + o, z + q * sin(a))
            }).collect()).collect();
            m.grid(k, &g, true, 1);
        }
    }
}
pub fn guitar(m: &mut Model, rng: &mut Rng) {
    m.el(Kind::Ornament, "guitar on a stand");
    let k = [Mat::Amber, Mat::WoolRed, Mat::Screen, Mat::Walnut][rng.below(4)];
    let lean = |p: V3| p3(p.x, p.y + (p.z - 0.1) * 0.16, p.z);
    let out: Vec<V2> = (0..40).map(|i| {
        let t = i as f64 / 40.0 * TAU;
        // Two bouts and a waist.
        let z = 0.34 - 0.25 * cos(t);
        let w = sin(t) * (0.185 - 0.05 * sin((z - 0.09) / 0.5 * PI) * 1.05 - 0.04 * (z - 0.09) / 0.5 + 0.02);
        p2(w, z)
    }).collect();
    for (y, mat) in [(-0.045, k), (0.045, Mat::DarkTimber)] {
        for i in 0..40 {
            let (a, b) = (out[i], out[(i + 1) % 40]);
            m.tri(mat, lean(p3(0.0, y, 0.34)), lean(p3(a.x, y, a.y)), lean(p3(b.x, y, b.y)));
        }
    }
    for i in 0..40 {
        let (a, b) = (out[i], out[(i + 1) % 40]);
        m.quad(Mat::DarkTimber, lean(p3(a.x, -0.045, a.y)), lean(p3(b.x, -0.045, b.y)), lean(p3(b.x, 0.045, b.y)), lean(p3(a.x, 0.045, a.y)));
    }
    let ring: Vec<V3> = (0..=20).map(|j| lean(p3(0.045 * cos(j as f64 / 20.0 * TAU), -0.047, 0.42 + 0.045 * sin(j as f64 / 20.0 * TAU)))).collect();
    for j in 0..20 { m.tri(Mat::Screen, lean(p3(0.0, -0.047, 0.42)), ring[j], ring[j + 1]); }
    cushion(m, Mat::DarkTimber, p3(-0.026, -0.06, 0.46), p3(0.026, -0.035, 0.98), 0.006, 0.0, &lean);
    cushion(m, k, p3(-0.036, -0.05, 0.98), p3(0.036, -0.032, 1.13), 0.006, 0.0, &lean);
    for i in 0..6 {
        let x = -0.018 + i as f64 * 0.0072;
        m.limb(Mat::Chrome, lean(p3(x, -0.064, 0.24)), lean(p3(x, -0.064, 1.0)), 0.0009, 0.0009, 3);
    }
    m.cube(Mat::DarkTimber, -0.05, -0.05, 0.235, 0.05, -0.02, 0.25);
    pipe(m, Mat::DarkMetal, &[p3(-0.17, -0.12, 0.01), p3(0.0, 0.06, 0.32), p3(0.17, -0.12, 0.01)], 0.009, 6);
    pipe(m, Mat::DarkMetal, &[p3(0.0, 0.06, 0.32), p3(0.0, 0.3, 0.01)], 0.009, 6);
}
pub fn telescope(m: &mut Model) {
    m.el(Kind::Ornament, "telescope");
    let c = p3(0.0, 0.0, 1.22);
    for i in 0..3 {
        let a = i as f64 / 3.0 * TAU + 0.5;
        m.limb(Mat::Walnut, p3(0.42 * cos(a), 0.42 * sin(a), 0.0), p3(0.05 * cos(a), 0.05 * sin(a), 1.14), 0.016, 0.022, 8);
    }
    m.limb(Mat::Bronze, p3(0.0, 0.0, 1.1), c, 0.035, 0.03, 12);
    let d = unit(p3(0.0, 1.0, 0.42));
    let q = |t: f64| add(c, mul(d, t));
    m.limb(Mat::Bronze, q(-0.35), q(0.55), 0.045, 0.052, 18);
    m.limb(Mat::Gold, q(0.53), q(0.62), 0.062, 0.062, 18);
    m.limb(Mat::Gold, q(-0.52), q(-0.35), 0.024, 0.03, 14);
    m.limb(Mat::Screen, q(0.6), q(0.625), 0.055, 0.0, 18);
}
pub fn clothes_rail(m: &mut Model, w: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "rail of jackets");
    for s in [-1.0, 1.0] {
        pipe(m, Mat::DarkMetal, &[p3(s * w / 2.0, -0.26, 0.02), p3(s * w / 2.0, 0.26, 0.02)], 0.014, 8);
        pipe(m, Mat::DarkMetal, &[p3(s * w / 2.0, 0.0, 0.02), p3(s * w / 2.0, 0.0, 1.7)], 0.014, 8);
    }
    pipe(m, Mat::DarkMetal, &[p3(-w / 2.0, 0.0, 1.7), p3(w / 2.0, 0.0, 1.7)], 0.014, 8);
    m.cube(Mat::Walnut, -w / 2.0, -0.18, 0.2, w / 2.0, 0.18, 0.23);
    let n = ((w - 0.2) / 0.11) as usize;
    for i in 0..n {
        let x = -w / 2.0 + 0.15 + i as f64 * 0.11;
        let k = [Mat::BlackLeather, Mat::Leather, Mat::Olive, Mat::WoolNavy, Mat::CharcoalVelvet, Mat::Boucle][rng.below(6)];
        let l = rng.range(0.62, 0.95);
        pipe(m, Mat::Chrome, &[p3(x, 0.0, 1.71), p3(x, 0.02, 1.64), p3(x, 0.0, 1.6)], 0.004, 5);
        cushion(m, k, p3(x - 0.04, -0.23, 1.6 - l), p3(x + 0.04, 0.23, 1.6), 0.035, 0.012, &|p| {
            let t = limit((p.z - (1.6 - l)) / l, 0.0, 1.0);
            p3(p.x + 0.012 * sin(p.y * 30.0) * (1.0 - t), p.y * (1.0 - 0.25 * max(t - 0.8, 0.0) * 5.0 * abs(p.y) / 0.23), p.z - 0.09 * abs(p.y) / 0.23 * smooth(max(t - 0.6, 0.0) * 2.5))
        });
    }
    for i in 0..(w / 0.34) as usize {
        for s in [-0.05, 0.06] {
            let x = -w / 2.0 + 0.2 + i as f64 * 0.34 + s;
            pad(m, [Mat::Leather, Mat::Screen, Mat::Boucle][i % 3], p3(x - 0.042, -0.15, 0.25), p3(x + 0.042, 0.12, 0.32), 0.03, 0.008);
            m.cube(Mat::Rubber, x - 0.044, -0.155, 0.23, x + 0.044, 0.125, 0.252);
        }
    }
}
/// A dog asleep on its side of the rug.
pub fn dog(m: &mut Model, rng: &mut Rng) {
    m.el(Kind::Ornament, "sleeping dog");
    let k = [Mat::Amber, Mat::Boucle, Mat::DarkTimber][rng.below(2)];
    let curl = |p: V3| { let a = p.x / 0.62; p3(0.62 * sin(a), p.y + 0.62 * (1.0 - cos(a)), p.z) };
    cushion(m, k, p3(-0.4, -0.13, 0.0), p3(0.32, 0.13, 0.23), 0.11, 0.02, &curl);
    orb(m, k, curl(p3(-0.34, 0.02, 0.12)), p3(0.17, 0.16, 0.135), 16);
    orb(m, k, curl(p3(0.5, -0.02, 0.1)), p3(0.105, 0.095, 0.09), 14);
    cushion(m, k, p3(0.55, -0.05, 0.02), p3(0.7, 0.04, 0.1), 0.035, 0.0, &curl);
    orb(m, Mat::Screen, curl(p3(0.71, 0.0, 0.075)), p3(0.018, 0.02, 0.015), 8);
    for s in [-1.0, 1.0] {
        cushion(m, Mat::DarkTimber, p3(0.42, s * 0.085 - 0.02, 0.04), p3(0.5, s * 0.085 + 0.02, 0.17), 0.018, 0.0, &curl);
        m.limb(k, curl(p3(0.26, s * 0.1, 0.05)), curl(p3(0.52, s * 0.15, 0.03)), 0.045, 0.03, 10);
        m.limb(k, curl(p3(-0.3, -0.12, 0.05)), curl(p3(-0.06 + s * 0.05, -0.26, 0.03)), 0.05, 0.03, 10);
    }
    let t: Vec<V3> = (0..9).map(|i| { let a = i as f64 * 0.24; curl(p3(-0.42 - 0.2 * sin(a), 0.04 - 0.24 * (1.0 - cos(a)), 0.045)) }).collect();
    for i in 0..8 { m.limb(k, t[i], t[i + 1], 0.036 - 0.003 * i as f64, 0.033 - 0.003 * i as f64, 8); }
}

// ------------------------------------------------------ rooms within rooms

/// A bar: a slab of dark marble on a slatted front, stools, a cold cabinet
/// and a wall of bottles behind.
pub fn bar(m: &mut Model, w: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "bar");
    let (front, slab) = ([Mat::Walnut, Mat::DarkTimber, Mat::DarkMetal][rng.below(3)], [Mat::BlackMarble, Mat::Marble, Mat::Walnut][rng.below(3)]);
    let y = -0.5;
    m.cube(Mat::DarkMetal, -w / 2.0 + 0.06, y - 0.2, 0.0, w / 2.0 - 0.06, y + 0.26, 1.04);
    let n = ((w - 0.1) / 0.05) as usize;
    for i in 0..n {
        let x = -w / 2.0 + 0.07 + i as f64 * 0.05;
        m.lathe(front, x + 0.018, y - 0.2, &[(0.02, 0.1), (0.02, 1.03)], 8, PI, TAU, 2);
    }
    m.cube(Mat::Lamp, -w / 2.0 + 0.1, y - 0.23, 1.018, w / 2.0 - 0.1, y - 0.222, 1.026);
    pad(m, slab, p3(-w / 2.0, y - 0.38, 1.04), p3(w / 2.0, y + 0.3, 1.1), 0.008, 0.0);
    for s in [-1.0, 1.0] { pad(m, slab, p3(s * (w / 2.0 - 0.03) - 0.03, y - 0.38, 0.0), p3(s * (w / 2.0 - 0.03) + 0.03, y + 0.3, 1.04), 0.008, 0.0); }
    pipe(m, Mat::Bronze, &[p3(-w / 2.0 + 0.08, y - 0.34, 0.2), p3(w / 2.0 - 0.08, y - 0.34, 0.2)], 0.02, 12);
    let seat = [Mat::Leather, Mat::BlackLeather, Mat::CharcoalVelvet][rng.below(3)];
    let k = max((w / 0.72).floor(), 1.0) as usize;
    for i in 0..k {
        let t = PI + rng.range(-0.5, 0.5);
        at(m, (i as f64 - (k as f64 - 1.0) / 2.0) * w / k as f64, y - 0.72, 0.0, t, |m| bar_stool(m, seat, Mat::DarkMetal));
    }
    m.el(Kind::Ornament, "on the bar");
    for i in 0..(w / 0.34) as usize {
        let x = -w / 2.0 + 0.2 + i as f64 * 0.34;
        match rng.below(5) {
            0 | 1 => bottle(m, x, y + 0.14, 1.1, rng),
            2 => { glass(m, x, y - 0.1, 1.1, true); glass(m, x + 0.09, y - 0.04, 1.1, true); }
            3 => glass(m, x, y - 0.14, 1.1, false),
            _ => candles(m, x, y, 1.1, 2, rng),
        }
    }
    // Lamps of metal, hung low.
    m.el(Kind::Ornament, "hanging lamp");
    let k = max((w / 0.95).floor(), 2.0) as usize;
    for i in 0..k {
        let x = ((i as f64 + 0.5) / k as f64 - 0.5) * w * 0.86;
        let z = min(h - 0.4, 1.95);
        m.limb(Mat::Screen, p3(x, y - 0.05, z + 0.2), p3(x, y - 0.05, h), 0.004, 0.004, 5);
        m.lathe(Mat::Bronze, x, y - 0.05, &[(0.02, z + 0.2), (0.05, z + 0.17), (0.13, z), (0.125, z), (0.045, z + 0.16)], 24, 0.0, TAU, 1);
        orb(m, Mat::Lamp, p3(x, y - 0.05, z + 0.05), p3(0.035, 0.035, 0.04), 10);
    }
    at(m, 0.0, 0.62, 0.0, 0.0, |m| {
        // The cabinet below and the bottles above it.
        m.el(Kind::Furniture, "back of the bar");
        pad(m, front, p3(-w / 2.0, -0.2, 0.0), p3(w / 2.0, 0.24, 0.88), 0.006, 0.0);
        pad(m, slab, p3(-w / 2.0, -0.23, 0.88), p3(w / 2.0, 0.24, 0.92), 0.006, 0.0);
        let c = -w / 2.0 + 0.42;
        m.cube(Mat::BlueLight, c - 0.28, -0.206, 0.1, c + 0.28, -0.202, 0.8);
        for r in 0..2 { for i in 0..6 { bottle(m, c - 0.23 + i as f64 * 0.09, -0.26, 0.12 + r as f64 * 0.34, rng); } }
        at(m, 0.0, 0.08, 1.02, 0.0, |m| lit_shelves(m, w, min(h - 1.15, 1.5), 0, rng));
    });
}

/// A table for billiards under its long lamp, with a game begun.
pub fn billiards(m: &mut Model, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "billiard table");
    let (l, w) = (1.27, 0.635);
    let cloth = [Mat::Baize, Mat::WoolNavy, Mat::WoolRed][rng.below(3)];
    let wood = [Mat::DarkTimber, Mat::Walnut][rng.below(2)];
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.lathe(wood, x * (l - 0.1), y * (w - 0.06), &[(0.0, 0.0), (0.075, 0.0), (0.085, 0.05), (0.05, 0.1), (0.06, 0.16), (0.095, 0.3), (0.1, 0.42), (0.07, 0.5), (0.095, 0.54), (0.095, 0.6)], 22, 0.0, TAU, 1);
    }
    pad(m, wood, p3(-l - 0.04, -w - 0.04, 0.56), p3(l + 0.04, w + 0.04, 0.74), 0.02, 0.0);
    m.cube(cloth, -l, -w, 0.74, l, w, 0.775);
    // Six cushions between six pockets.
    let c = 0.075;
    for s in [-1.0, 1.0] {
        for (a, b) in [(-l + c, -c * 0.8), (c * 0.8, l - c)] {
            m.hexa(cloth, [p3(a, s * w - s * 0.0, 0.76), p3(b, s * w, 0.76), p3(b - 0.03, s * (w - 0.045), 0.79), p3(a + 0.03, s * (w - 0.045), 0.79), p3(a, s * w, 0.815), p3(b, s * w, 0.815), p3(b - 0.03, s * (w - 0.045), 0.81), p3(a + 0.03, s * (w - 0.045), 0.81)]);
            pad(m, wood, p3(a, min(s * w, s * (w + 0.13)), 0.74), p3(b, max(s * w, s * (w + 0.13)), 0.822), 0.015, 0.0);
        }
        m.hexa(cloth, [p3(s * l, -w + c, 0.76), p3(s * l, w - c, 0.76), p3(s * (l - 0.045), w - c - 0.03, 0.79), p3(s * (l - 0.045), -w + c + 0.03, 0.79), p3(s * l, -w + c, 0.815), p3(s * l, w - c, 0.815), p3(s * (l - 0.045), w - c - 0.03, 0.81), p3(s * (l - 0.045), -w + c + 0.03, 0.81)]);
        pad(m, wood, p3(min(s * l, s * (l + 0.13)), -w + c, 0.74), p3(max(s * l, s * (l + 0.13)), w - c, 0.822), 0.015, 0.0);
    }
    for (x, y) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0)] {
        let (px, py) = (x * (l + 0.02), y * (w + if x == 0.0 { 0.045 } else { 0.02 }));
        m.lathe(Mat::Screen, px, py, &[(0.0, 0.778), (0.062, 0.779)], 18, 0.0, TAU, 1);
        m.lathe(Mat::Bronze, px, py, &[(0.066, 0.8), (0.09, 0.83), (0.075, 0.838), (0.06, 0.815)], 20, 0.0, TAU, 1);
        m.lathe(Mat::BlackLeather, px, py, &[(0.085, 0.8), (0.08, 0.68), (0.0, 0.6)], 14, 0.0, TAU, 1);
    }
    m.el(Kind::Ornament, "billiard balls");
    let hues = [Mat::Citrus, Mat::Lagoon, Mat::WoolRed, Mat::Violet, Mat::Coral, Mat::Lime, Mat::Leather, Mat::Screen];
    let mut used: Vec<V2> = Vec::new();
    let racked = rng.chance(0.4);
    let (mut r, mut i) = (0, 0);
    for k in 0..15 {
        let p = if racked { p2(0.55 + r as f64 * 0.05, (i as f64 - r as f64 / 2.0) * 0.058) } else { p2(rng.range(-1.1, 1.1), rng.range(-0.5, 0.5)) };
        i += 1;
        if i > r { r += 1; i = 0; }
        if !racked && used.iter().any(|q| dist2(*q, p) < 0.07) { continue; }
        used.push(p);
        orb(m, hues[k % 8], p3(p.x, p.y, 0.804), p3(0.0286, 0.0286, 0.0286), 14);
    }
    orb(m, Mat::ShellWhite, p3(-0.7, 0.08, 0.804), p3(0.0286, 0.0286, 0.0286), 14);
    m.limb(Mat::Oak, p3(-0.76, 0.1, 0.81), p3(-1.9, 0.52, 0.93), 0.006, 0.014, 9);
    m.el(Kind::Ornament, "lamp over the table");
    let z = min(h - 0.3, 1.72);
    pad(m, Mat::DarkMetal, p3(-0.8, -0.12, z), p3(0.8, 0.12, z + 0.05), 0.01, 0.0);
    m.cube(Mat::Lamp, -0.76, -0.06, z - 0.004, 0.76, 0.06, z);
    for s in [-0.6, 0.6] { m.limb(Mat::Screen, p3(s, 0.0, z + 0.05), p3(s, 0.0, h), 0.004, 0.004, 5); }
}

/// Iron to lift: a cage with a bar, a bench, a rack of dumbbells and a bag.
pub fn gym(m: &mut Model, w: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "mat of rubber");
    m.cube(Mat::Rubber, -w / 2.0, -1.5, 0.0, w / 2.0, 1.5, 0.015);
    let plate = |m: &mut Model, x: f64, y: f64, z: f64, r: f64, k: Mat| {
        spun(m, k, p3(x, y, z), &[(-0.02, 0.0), (-0.02, r * 0.35), (-0.01, r * 0.4), (-0.01, r * 0.82), (-0.022, r * 0.88), (-0.022, r), (0.022, r), (0.022, r * 0.88), (0.01, r * 0.82), (0.01, r * 0.4), (0.02, r * 0.35), (0.02, 0.0)], 30);
        spun(m, Mat::Chrome, p3(x, y, z), &[(-0.023, 0.0), (-0.023, 0.035), (0.023, 0.035), (0.023, 0.0)], 14);
    };
    let top = min(h - 0.15, 2.3);
    at(m, -w / 2.0 + 1.25, 0.45, 0.0, 0.0, |m| {
        m.el(Kind::Furniture, "cage for weights");
        for (x, y) in [(-0.58, -0.5), (0.58, -0.5), (0.58, 0.6), (-0.58, 0.6)] {
            pad(m, Mat::DarkMetal, p3(x - 0.035, y - 0.035, 0.0), p3(x + 0.035, y + 0.035, top), 0.008, 0.0);
            for i in 0..18 { m.cube(Mat::Screen, x - 0.012, y - 0.037, 0.4 + i as f64 * 0.09, x + 0.012, y - 0.0355, 0.425 + i as f64 * 0.09); }
        }
        for (a, b) in [(p2(-0.58, -0.5), p2(0.58, -0.5)), (p2(-0.58, 0.6), p2(0.58, 0.6)), (p2(-0.58, -0.5), p2(-0.58, 0.6)), (p2(0.58, -0.5), p2(0.58, 0.6))] {
            m.bar(Mat::DarkMetal, p3(a.x, a.y, top - 0.035), p3(b.x, b.y, top - 0.035), 0.07, 0.07);
            if a.x == b.x { m.bar(Mat::DarkMetal, p3(a.x, a.y, 0.035), p3(b.x, b.y, 0.035), 0.07, 0.07); }
        }
        let z = 1.32;
        m.limb(Mat::Chrome, p3(-1.1, -0.56, z), p3(1.1, -0.56, z), 0.0145, 0.0145, 12);
        for s in [-1.0, 1.0] {
            m.cube(Mat::RedPaint, s * 0.58 - 0.04, -0.62, z - 0.05, s * 0.58 + 0.04, -0.52, z - 0.018);
            for i in 0..1 + rng.below(3) { plate(m, s * (0.72 + i as f64 * 0.05), -0.56, z, 0.225, [Mat::Rubber, Mat::WoolRed, Mat::WoolNavy][i]); }
            for i in 0..3 { plate(m, s * 0.66, 0.6, 0.3 + i as f64 * 0.5, 0.2 - 0.03 * i as f64, Mat::Rubber); }
        }
    });
    at(m, -w / 2.0 + 1.25, -0.6, 0.0, 0.0, |m| {
        m.el(Kind::Furniture, "bench");
        pad(m, Mat::BlackLeather, p3(-0.15, -0.1, 0.4), p3(0.15, 0.26, 0.47), 0.025, 0.008);
        cushion(m, Mat::BlackLeather, p3(-0.15, -0.78, 0.4), p3(0.15, -0.12, 0.47), 0.025, 0.008, &as_is);
        m.bar(Mat::DarkMetal, p3(0.0, -0.75, 0.36), p3(0.0, 0.24, 0.36), 0.06, 0.06);
        for y in [-0.66, 0.16] {
            m.bar(Mat::DarkMetal, p3(0.0, y, 0.36), p3(0.0, y, 0.03), 0.06, 0.06);
            m.bar(Mat::DarkMetal, p3(-0.26, y, 0.03), p3(0.26, y, 0.03), 0.06, 0.06);
        }
    });
    let bell = |m: &mut Model, x: f64, y: f64, z: f64, r: f64| {
        m.limb(Mat::Chrome, p3(x, y - 0.08, z), p3(x, y + 0.08, z), 0.014, 0.014, 8);
        for s in [-1.0, 1.0] { m.limb(Mat::Rubber, p3(x, y + s * 0.07, z), p3(x, y + s * (0.09 + r), z), r, r, 6); m.limb(Mat::DarkMetal, p3(x, y + s * (0.09 + r), z), p3(x, y + s * (0.091 + r), z), r, 0.0, 6); m.limb(Mat::DarkMetal, p3(x, y + s * 0.07, z), p3(x, y + s * 0.069, z), r, 0.0, 6); }
    };
    let long = w - 3.0;
    if long > 0.9 {
        at(m, w / 2.0 - long / 2.0 - 0.1, 1.05, 0.0, 0.0, |m| {
            m.el(Kind::Furniture, "rack of dumbbells");
            for s in [-1.0, 1.0] { m.bar(Mat::DarkMetal, p3(s * long / 2.0, 0.2, 0.0), p3(s * long / 2.0, 0.05, 0.95), 0.06, 0.05); m.bar(Mat::DarkMetal, p3(s * long / 2.0, -0.28, 0.03), p3(s * long / 2.0, 0.24, 0.03), 0.06, 0.05); }
            for r in 0..3 {
                let (z, y) = (0.26 + r as f64 * 0.32, 0.02 - r as f64 * 0.02);
                for q in [-0.09, 0.09] { m.bar(Mat::DarkMetal, p3(-long / 2.0, y + q, z), p3(long / 2.0, y + q, z), 0.03, 0.03); }
                let n = (long / 0.17) as usize;
                for i in 0..n { bell(m, -long / 2.0 + 0.1 + i as f64 * 0.17, y, z + 0.06, 0.066 - 0.012 * r as f64); }
            }
        });
    }
    at(m, w / 2.0 - 0.7, -0.55, 0.0, 0.0, |m| {
        m.el(Kind::Furniture, "boxing bag");
        let (z0, z1) = (0.62, min(h - 0.7, 1.95));
        m.lathe(Mat::BlackLeather, 0.0, 0.0, &[(0.0, z0), (0.14, z0 + 0.01), (0.175, z0 + 0.05), (0.18, (z0 + z1) / 2.0), (0.175, z1 - 0.03), (0.165, z1), (0.0, z1)], 28, 0.0, TAU, 1);
        for z in [z0 + 0.3, z1 - 0.2] { m.lathe(Mat::Leather, 0.0, 0.0, &[(0.182, z), (0.184, z + 0.03), (0.182, z + 0.06)], 28, 0.0, TAU, 1); }
        for i in 0..4 { let a = i as f64 / 4.0 * TAU; m.limb(Mat::Chrome, p3(0.16 * cos(a), 0.16 * sin(a), z1), p3(0.0, 0.0, z1 + 0.34), 0.006, 0.006, 5); }
        m.limb(Mat::Chrome, p3(0.0, 0.0, z1 + 0.34), p3(0.0, 0.0, h), 0.009, 0.009, 6);
        for i in 0..3 {
            let (x, r) = (-0.5 - 0.0 * i as f64, 0.075 + 0.018 * i as f64);
            let y = -0.6 + i as f64 * 0.32;
            m.lathe(Mat::DarkMetal, x, y, &[(0.0, 0.015), (r * 0.7, 0.015), (r, 0.015 + r * 0.8), (r * 0.72, 0.015 + r * 1.7), (0.0, 0.015 + r * 1.9)], 18, 0.0, TAU, 1);
            let hoop: Vec<V3> = (0..=10).map(|j| { let a = j as f64 / 10.0 * PI; p3(x + r * 0.75 * cos(a), y, 0.015 + r * 1.5 + r * 1.1 * sin(a)) }).collect();
            pipe(m, Mat::DarkMetal, &hoop, 0.014, 8);
        }
    });
}

/// A desk to play at: curved screens, a tower of glass with lit fans, keys.
pub fn play_desk(m: &mut Model, w: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "desk with screens");
    let glow = [Mat::VioletLight, Mat::BlueLight][rng.below(2)];
    let y = 0.35;
    pad(m, [Mat::Walnut, Mat::Screen, Mat::BlackMarble][rng.below(3)], p3(-w / 2.0, y - 0.4, 0.7), p3(w / 2.0, y + 0.4, 0.74), 0.008, 0.0);
    m.cube(glow, -w / 2.0 + 0.03, y + 0.385, 0.692, w / 2.0 - 0.03, y + 0.395, 0.699);
    for s in [-1.0, 1.0] { pipe(m, Mat::DarkMetal, &[p3(s * (w / 2.0 - 0.1), y - 0.34, 0.02), p3(s * (w / 2.0 - 0.1), y - 0.34, 0.7)], 0.024, 4); pipe(m, Mat::DarkMetal, &[p3(s * (w / 2.0 - 0.1), y + 0.34, 0.02), p3(s * (w / 2.0 - 0.1), y + 0.34, 0.7)], 0.024, 4); pipe(m, Mat::DarkMetal, &[p3(s * (w / 2.0 - 0.1), y - 0.36, 0.02), p3(s * (w / 2.0 - 0.1), y + 0.36, 0.02)], 0.024, 4); }
    let n = if w > 1.9 { 2 + rng.below(2) } else { 1 };
    for i in 0..n {
        let u = i as f64 - (n as f64 - 1.0) / 2.0;
        at(m, u * 0.63, y + 0.16 - 0.09 * abs(u), 0.74, -u * 0.4, |m| {
            m.el(Kind::Furniture, "monitor");
            m.lathe(Mat::DarkMetal, 0.0, 0.08, &[(0.0, 0.0), (0.13, 0.0), (0.12, 0.012), (0.018, 0.02), (0.018, 0.24)], 20, 0.0, TAU, 1);
            let bow = |p: V3| p3(p.x, p.y - 0.32 * p.x * p.x, p.z);
            cushion(m, Mat::Screen, p3(-0.31, 0.03, 0.14), p3(0.31, 0.06, 0.5), 0.008, 0.0, &bow);
            let g: Vec<Vec<V3>> = [0.152, 0.488].iter().map(|z| (0..=8).map(|j| bow(p3(-0.298 + 0.0745 * j as f64, 0.0285, *z))).collect()).collect();
            m.grid(if i == n / 2 { Mat::BlueLight } else { glow }, &g, false, 1);
            for k in 0..9 {
                let (z, l) = (0.46 - k as f64 * 0.032, rng.range(0.08, 0.42));
                let a = -0.27 + rng.below(3) as f64 * 0.03;
                m.quad(Mat::Screen, bow(p3(a, 0.027, z)), bow(p3(a + l, 0.027, z)), bow(p3(a + l, 0.027, z + 0.011)), bow(p3(a, 0.027, z + 0.011)));
            }
        });
    }
    m.el(Kind::Ornament, "keys and mouse");
    pad(m, Mat::CharcoalVelvet, p3(-0.45, y - 0.36, 0.74), p3(0.45, y - 0.02, 0.744), 0.0018, 0.0);
    pad(m, Mat::DarkMetal, p3(-0.32, y - 0.27, 0.744), p3(0.12, y - 0.12, 0.76), 0.006, 0.0);
    m.cube(glow, -0.315, y - 0.265, 0.76, 0.115, y - 0.125, 0.7615);
    for r in 0..5 { for k in 0..15 {
        let (x, q) = (-0.312 + k as f64 * 0.0284, y - 0.262 + r as f64 * 0.0272);
        m.hexa(Mat::Screen, [p3(x, q, 0.761), p3(x + 0.025, q, 0.761), p3(x + 0.025, q + 0.024, 0.761), p3(x, q + 0.024, 0.761), p3(x + 0.004, q + 0.003, 0.77), p3(x + 0.021, q + 0.003, 0.77), p3(x + 0.021, q + 0.02, 0.77), p3(x + 0.004, q + 0.02, 0.77)]);
    } }
    pad(m, Mat::Screen, p3(0.24, y - 0.25, 0.744), p3(0.3, y - 0.14, 0.778), 0.024, 0.0);
    // The machine itself.
    let x = w / 2.0 - 0.24;
    m.el(Kind::Furniture, "computer");
    for (a, b, c, d, e, f) in [(-0.11, -0.22, 0.0, 0.11, 0.22, 0.02), (-0.11, -0.22, 0.44, 0.11, 0.22, 0.46), (-0.11, 0.2, 0.02, 0.11, 0.22, 0.44), (0.1, -0.22, 0.02, 0.11, 0.2, 0.44)] { m.cube(Mat::DarkMetal, x + a, y + b, 0.74 + c, x + d, y + e, 0.74 + f); }
    m.cube(Mat::Glass, x - 0.11, y - 0.22, 0.76, x - 0.106, y + 0.2, 1.18);
    m.cube(Mat::Screen, x + 0.07, y - 0.18, 0.78, x + 0.09, y + 0.18, 1.14);
    m.cube(glow, x - 0.06, y - 0.12, 0.92, x + 0.07, y + 0.14, 0.935);
    for i in 0..3 {
        let z = 0.83 + i as f64 * 0.135;
        let ring: Vec<V3> = (0..=20).map(|j| p3(x + 0.055 * cos(j as f64 / 20.0 * TAU), y - 0.224, z + 0.055 * sin(j as f64 / 20.0 * TAU))).collect();
        pipe(m, glow, &ring, 0.005, 5);
        for k in 0..7 { let a = k as f64 / 7.0 * TAU; m.tri(Mat::Rubber, p3(x, y - 0.222, z), p3(x + 0.05 * cos(a), y - 0.222, z + 0.05 * sin(a)), p3(x + 0.05 * cos(a + 0.5), y - 0.216, z + 0.05 * sin(a + 0.5))); }
    }
    let t = PI + rng.range(-0.5, 0.5);
    at(m, 0.0, -0.45, 0.0, t, |m| game_chair(m, [Mat::BlackLeather, Mat::WoolRed, Mat::Boucle][rng.below(3)]));
}

/// A long table of planks with its bark left on, and chairs round it.
pub fn long_table(m: &mut Model, w: f64, laid: bool, rng: &mut Rng) {
    m.el(Kind::Furniture, "long table");
    let d = 0.98;
    let (s0, wood) = (rng.next(), [Mat::Walnut, Mat::Timber, Mat::Oak][rng.below(3)]);
    let edge = |x: f64, k: f64| d / 2.0 + 0.05 * (noise(x * 2.3 + 9.0 * k, k + 0.5, s0) - 0.5) + 0.012 * sin(x * 17.0 + k);
    let n = (w / 0.09) as usize;
    let mut g: Vec<Vec<V3>> = vec![Vec::new(); 6];
    for i in 0..=n {
        let x = -w / 2.0 + w * i as f64 / n as f64;
        let (a, b) = (edge(x, 1.0), edge(x, 2.0));
        for (k, p) in [p3(x, -a + 0.03, 0.68), p3(x, -a, 0.71), p3(x, -a + 0.018, 0.745), p3(x, b - 0.018, 0.745), p3(x, b, 0.71), p3(x, b - 0.03, 0.68)].into_iter().enumerate() { g[k].push(p); }
    }
    for k in 0..5 { m.grid(if k == 2 { wood } else { Mat::DarkTimber }, &vec![g[k].clone(), g[k + 1].clone()], false, 1); }
    for s in [0usize, n] { let v: Vec<V3> = g.iter().map(|r| r[s]).collect(); for i in 1..5 { m.tri(wood, v[0], v[i], v[i + 1]); } }
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.34);
        for (a, b) in [(-0.4, 0.4), (0.4, -0.4)] { m.bar(Mat::DarkMetal, p3(x, a, 0.0), p3(x, b * 0.75, 0.69), 0.07, 0.03); }
        m.bar(Mat::DarkMetal, p3(x, -0.38, 0.675), p3(x, 0.38, 0.675), 0.07, 0.02);
    }
    let hide = [Mat::Leather, Mat::BlackLeather, Mat::Olive][rng.below(3)];
    let k = max(((w - 0.3) / 0.66).floor(), 1.0) as usize;
    for i in 0..k {
        let x = ((i as f64 + 0.5) / k as f64 - 0.5) * (w - 0.3);
        for s in [-1.0, 1.0] {
            let (a, o) = (rng.range(-0.16, 0.16), rng.range(0.0, 0.14));
            at(m, x, s * (d / 2.0 + 0.16 + o), 0.0, if s > 0.0 { a } else { PI + a }, |m| shell_chair(m, hide, Mat::DarkMetal));
            if laid {
                m.el(Kind::Ornament, "place at table");
                m.lathe(Mat::Ceramic, x, s * 0.31, &[(0.0, 0.748), (0.09, 0.749), (0.135, 0.762), (0.13, 0.764), (0.085, 0.754), (0.0, 0.754)], 26, 0.0, TAU, 1);
                glass(m, x + 0.17, s * 0.2, 0.745, true);
                for q in [-0.17, -0.19, 0.17] { m.cube(Mat::Chrome, x + q - 0.006, s * 0.31 - 0.1, 0.746, x + q + 0.006, s * 0.31 + 0.1, 0.749); }
            }
        }
    }
    if laid {
        for i in 0..(w / 0.6) as usize { candles(m, -w / 2.0 + 0.5 + i as f64 * 0.6, 0.0, 0.745, 3, rng); }
    } else {
        board_game(m, 0.745, rng);
    }
}
/// A map in patches, with armies on it.
fn board_game(m: &mut Model, z: f64, rng: &mut Rng) {
    m.el(Kind::Ornament, "board game");
    let s = rng.next();
    pad(m, Mat::Walnut, p3(-0.52, -0.36, z), p3(0.52, 0.36, z + 0.012), 0.004, 0.0);
    for i in 0..32 { for j in 0..22 {
        let v = noise(i as f64 * 0.17, j as f64 * 0.17, s);
        let k = if v < 0.42 { Mat::GlazedTile } else if v < 0.55 { Mat::Sand } else if v < 0.72 { Mat::PlantLeaf } else { Mat::Leather };
        let (x, y) = (-0.5 + i as f64 / 32.0, -0.34 + j as f64 * 0.68 / 22.0);
        m.quad(k, p3(x, y, z + 0.0125), p3(x + 0.03125, y, z + 0.0125), p3(x + 0.03125, y + 0.0309, z + 0.0125), p3(x, y + 0.0309, z + 0.0125));
        if v > 0.44 && rng.chance(0.09) {
            let c = [Mat::WoolRed, Mat::WoolNavy, Mat::Citrus, Mat::ShellWhite][(noise(i as f64 * 0.1, j as f64 * 0.1, s ^ 5) * 7.9) as usize % 4];
            m.lathe(c, x + 0.015, y + 0.015, &[(0.009, z + 0.013), (0.009, z + 0.017), (0.004, z + 0.022), (0.003, z + 0.036), (0.006, z + 0.041), (0.0, z + 0.047)], 10, 0.0, TAU, 1);
        }
    } }
    for k in 0..4 {
        let (x, y) = (if k % 2 == 0 { -0.7 } else { 0.7 }, if k < 2 { -0.2 } else { 0.2 });
        for i in 0..5 { m.cube(Mat::Linen, x - 0.03 + i as f64 * 0.012, y - 0.045 + i as f64 * 0.006, z + 0.001 * i as f64, x + 0.03 + i as f64 * 0.012, y + 0.045 + i as f64 * 0.006, z + 0.001 * i as f64 + 0.001); }
    }
}

// ---------------------------------------------------------------- vehicles

fn wheel(m: &mut Model, x: f64, y: f64, r: f64, w: f64, spokes: usize, out: f64) {
    let rim = r * 0.68;
    spun(m, Mat::Rubber, p3(x, y, r), &[(-w / 2.0, rim), (-w / 2.0 - 0.006, r * 0.8), (-w / 2.0 + 0.012, r * 0.97), (-w * 0.3, r), (w * 0.3, r), (w / 2.0 - 0.012, r * 0.97), (w / 2.0 + 0.006, r * 0.8), (w / 2.0, rim)], 40);
    spun(m, Mat::DarkMetal, p3(x, y, r), &[(-w * 0.44, rim), (w * 0.44, rim)], 32);
    let f = x + out * w * 0.44;
    spun(m, Mat::Chrome, p3(f, y, r), &[(-0.012, rim * 0.9), (0.012, rim * 0.92), (0.012, rim * 1.02), (-0.012, rim * 1.02)], 40);
    spun(m, Mat::DarkMetal, p3(x, y, r), &[(-0.012, 0.0), (-0.012, rim * 0.72), (0.012, rim * 0.72), (0.012, 0.0)], 28);
    let c = p3(f - out * 0.02, y, r);
    for i in 0..spokes {
        let a = i as f64 / spokes as f64 * TAU;
        let (p, q) = (p3(c.x, y + rim * 0.12 * cos(a), r + rim * 0.12 * sin(a)), p3(f, y + rim * 0.95 * cos(a), r + rim * 0.95 * sin(a)));
        m.limb(Mat::Chrome, p, q, rim * 0.1, rim * 0.065, 6);
    }
    orb(m, Mat::Chrome, c, p3(0.02, rim * 0.2, rim * 0.2), 14);
}

/// A car, lofted from sections along its length. `field` makes it upright
/// and square, for the field; otherwise it is low, with a falling back.
pub fn car(m: &mut Model, paint: Mat, field: bool, rng: &mut Rng) {
    m.el(Kind::Furniture, if field { "car for the field" } else { "sports car" });
    let (l, hw, r, low, ax) = if field { (4.4, 0.92, 0.42, 0.42, [-1.32, 1.3]) } else { (4.3, 0.87, 0.325, 0.19, [-1.3, 1.02]) };
    let grow = rng.range(0.98, 1.03);
    let l = l * grow;
    // Heights along the length: the belt of the body, and its half width.
    let along = |t: &[(f64, f64)], y: f64| -> f64 {
        for i in 1..t.len() {
            if y <= t[i].0 { let k = limit((y - t[i - 1].0) / (t[i].0 - t[i - 1].0), 0.0, 1.0); return lerp(t[i - 1].1, t[i].1, smooth(k)); }
        }
        t[t.len() - 1].1
    };
    let h = l / 2.0;
    let belt: Vec<(f64, f64)> = if field { vec![(-h, 0.98), (-h + 0.1, 1.08), (-0.75, 1.14), (h - 0.05, 1.14), (h, 1.1)] } else { vec![(-h, 0.5), (-h + 0.28, 0.68), (-1.2, 0.79), (-0.5, 0.83), (0.4, 0.86), (1.1, 0.86), (h - 0.35, 0.74), (h, 0.56)] };
    let wide: Vec<(f64, f64)> = if field { vec![(-h, 0.9), (-h + 0.12, 1.0), (h - 0.05, 1.0), (h, 0.97)] } else { vec![(-h, 0.66), (-h + 0.35, 0.87), (-1.2, 0.95), (-0.4, 0.93), (1.05, 1.02), (h - 0.35, 0.92), (h, 0.7)] };
    let power = if field { 9.0 } else { 3.2 };
    let hug = |v: f64, n: f64| -> f64 { let s = if v < 0.0 { -1.0 } else { 1.0 }; s * pow(abs(v), 2.0 / n) };
    let arch = r * 1.17;
    let shell = |y: f64, t: f64| -> V3 {
        // t runs from one sill over the bonnet to the other.
        let a = PI * t;
        let (top, w) = (along(&belt, y), hw * along(&wide, y));
        let tuck = if field { 0.0 } else { 0.07 };
        let (cx, sz) = (hug(cos(a), power), hug(sin(a), power * if field { 1.0 } else { 0.72 }));
        p3(-w * cx * (1.0 - tuck * (1.0 - min(sz * 2.4, 1.0))), y, low + (top - low) * sz)
    };
    let (nu, nv) = (96usize, 34usize);
    let mut g: Vec<Vec<V3>> = (0..=nu).map(|i| { let y = -h + l * i as f64 / nu as f64; (0..=nv).map(|j| shell(y, j as f64 / nv as f64)).collect() }).collect();
    // Points near a wheel are drawn to the edge of its arch.
    let mut cut = vec![vec![false; nv + 1]; nu + 1];
    for i in 0..=nu { for j in 0..=nv { for a in ax {
        let p = g[i][j];
        let (dy, dz) = (p.y - a, p.z - r);
        let q = root(dy * dy + dz * dz);
        if q < arch * 0.86 { cut[i][j] = true; }
        if q >= arch * 0.86 && q < arch * 1.1 && abs(p.x) > hw * 0.5 { let k = arch / q; g[i][j] = p3(p.x, a + dy * k, r + dz * k); }
    } } }
    for i in 0..nu { for j in 0..nv {
        if [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].iter().any(|k| cut[k.0][k.1]) { continue; }
        let n = |i: usize, j: usize| -> V3 { let (a, b, c, d) = (g[i.saturating_sub(1)][j], g[(i + 1).min(nu)][j], g[i][j.saturating_sub(1)], g[i][(j + 1).min(nv)]); unit(cross(sub(d, c), sub(b, a))) };
        let (a, b, c, d) = (g[i][j], g[i][j + 1], g[i + 1][j + 1], g[i + 1][j]);
        let (na, nb, nc, nd) = (n(i, j), n(i, j + 1), n(i + 1, j + 1), n(i + 1, j));
        m.tri_n(paint, a, b, c, na, nb, nc);
        m.tri_n(paint, a, c, d, na, nc, nd);
    } }
    for (i, s) in [(0usize, 1.0), (nu, -1.0)] { let mid = p3(0.0, g[i][0].y - s * 0.03, 0.5); for j in 0..nv { m.tri(paint, mid, g[i][j], g[i][j + 1]); } }
    m.cube(Mat::Rubber, -hw * 0.8, -h + 0.2, low - 0.02, hw * 0.8, h - 0.2, low + 0.05);
    for s in [-1.0, 1.0] {
        for a in ax {
            // A dark housing, the lip of the arch, and the wheel.
            let g: Vec<Vec<V3>> = [hw * 0.5, hw * 0.97].iter().map(|x| (0..=18).map(|j| { let b = -0.25 + (PI + 0.5) * j as f64 / 18.0; p3(s * x, a + arch * 0.99 * cos(b), r + arch * 0.99 * sin(b)) }).collect()).collect();
            m.grid(Mat::Rubber, &g, false, 1);
            let lip: Vec<V3> = (0..=22).map(|j| {
                let b = -0.18 + (PI + 0.36) * j as f64 / 22.0;
                let (y, z) = (a + arch * cos(b), r + arch * sin(b));
                let (top, w) = (along(&belt, y), hw * along(&wide, y));
                let sz = limit((z - low) / (top - low), 0.0, 0.999);
                let e = power * if field { 1.0 } else { 0.72 };
                let c = root(max(1.0 - pow(sz, e), 0.0));
                p3(s * (w * pow(c, 2.0 / power) * (1.0 - if field { 0.0 } else { 0.07 } * (1.0 - min(sz * 2.4, 1.0)))), y, z)
            }).collect();
            pipe(m, if field { Mat::Rubber } else { paint }, &lip, if field { 0.035 } else { 0.016 }, 8);
            wheel(m, s * (hw - 0.12), a, r, if field { 0.24 } else { 0.21 }, if field { 8 } else { 5 + rng.below(2) * 5 }, s);
        }
    }
    // The cabin: glass, with pillars and a roof of the same paint.
    let roof: Vec<(f64, f64)> = if field { vec![(-0.72, 1.12), (-0.5, 1.86), (h - 0.1, 1.9), (h - 0.02, 1.12)] } else { vec![(-0.72, 0.8), (-0.08, 1.24), (0.35, 1.29), (0.9, 1.17), (1.75, 0.76)] };
    let (y0, y1) = (roof[0].0, roof[roof.len() - 1].0);
    let cabin = |y: f64, t: f64, off: f64| -> V3 {
        let a = PI * t;
        let base = along(&belt, y) - 0.04;
        let top = max(if field { let mut z = 0.0; for i in 1..roof.len() { if y <= roof[i].0 + 1e-9 { z = lerp(roof[i - 1].1, roof[i].1, limit((y - roof[i - 1].0) / (roof[i].0 - roof[i - 1].0), 0.0, 1.0)); break; } } z } else { along(&roof, y) }, base + 0.01);
        let e = if field { 11.0 } else { 3.6 };
        let sz = hug(sin(a), e);
        let w = hw * along(&wide, y) * if field { 0.97 } else { 0.86 } * (1.0 - sz * if field { 0.07 } else { 0.2 });
        p3(-(w + off) * hug(cos(a), e), y, base + (top - base + off) * sz)
    };
    let n = 44usize;
    let posts: Vec<f64> = if field { vec![-0.5, 0.36, 1.18, h - 0.1] } else { vec![-0.12, 0.78, 1.3] };
    let mut rows: Vec<f64> = (0..=n).map(|i| lerp(y0, y1, i as f64 / n as f64)).collect();
    for p in posts.iter() { rows.push(*p - 0.035); rows.push(*p + 0.035); }
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for i in 0..rows.len() - 1 {
        let (a, b) = (rows[i], rows[i + 1]);
        if b - a < 1e-4 { continue; }
        let mid = (a + b) / 2.0;
        for j in 0..30 {
            let (t0, t1) = (j as f64 / 30.0, (j + 1) as f64 / 30.0);
            let z = cabin(mid, (t0 + t1) / 2.0, 0.0);
            let rel = (z.z - along(&belt, mid)) / max(cabin(mid, 0.5, 0.0).z - along(&belt, mid), 0.05);
            let side = rel < 0.86;
            let pillar = posts.iter().any(|p| abs(mid - p) < 0.036);
            let screen = if field { mid < -0.52 && abs(z.x) < hw * 0.8 } else { (mid < -0.13 && mid > y0 + 0.08 || mid > 0.86 && mid < 1.5) && abs(z.x) < hw * 0.6 };
            let glass = screen || side && !pillar && rel > 0.06 && mid > posts[0] && mid < posts[posts.len() - 1];
            let o = if glass { -0.006 } else { 0.0 };
            let (p, q, s, t) = (cabin(a, t0, o), cabin(a, t1, o), cabin(b, t1, o), cabin(b, t0, o));
            let nrm = |y: f64, t: f64| unit(cross(sub(cabin(y, min(t + 0.01, 1.0), 0.0), cabin(y, max(t - 0.01, 0.0), 0.0)), sub(cabin(min(y + 0.01, y1), t, 0.0), cabin(max(y - 0.01, y0), t, 0.0))));
            let k = if glass { Mat::TintedGlass } else { paint };
            if field && !glass { m.quad(k, p, q, s, t); } else { let (a0, a1, a2, a3) = (nrm(a, t0), nrm(a, t1), nrm(b, t1), nrm(b, t0)); m.tri_n(k, p, q, s, a0, a1, a2); m.tri_n(k, p, s, t, a0, a2, a3); }
        }
    }
    let on = |y: f64, z: f64, s: f64| -> V3 { let mut best = shell(y, 0.0); for j in 0..=60 { let p = shell(y, j as f64 / 120.0); if abs(p.z - z) < abs(best.z - z) { best = p; } } p3(s * (abs(best.x) + 0.003), y, z) };
    for s in [-1.0, 1.0] {
        // Seams of the doors, handles, mirrors.
        for y in if field { vec![-0.5, 0.36, 1.2] } else { vec![-0.42, 0.78] } {
            for i in 0..10 { let (a, b) = (lerp(low + 0.12, along(&belt, y) - 0.05, i as f64 / 10.0), lerp(low + 0.12, along(&belt, y) - 0.05, (i + 1) as f64 / 10.0)); m.limb(Mat::Screen, on(y, a, s), on(y, b, s), 0.004, 0.004, 4); }
        }
        let p = on(if field { 0.22 } else { 0.62 }, along(&belt, 0.5) - 0.14, s);
        m.limb(Mat::Chrome, p3(p.x + s * 0.02, p.y - 0.08, p.z), p3(p.x + s * 0.02, p.y + 0.08, p.z), 0.01, 0.01, 7);
        let q = on(-0.52, along(&belt, -0.52) - 0.02, s);
        m.limb(Mat::DarkMetal, q, p3(s * (hw + 0.1), -0.5, q.z + 0.1), 0.012, 0.012, 6);
        pad(m, paint, p3(s * (hw + 0.12) - 0.07, -0.54, q.z + 0.05), p3(s * (hw + 0.12) + 0.07, -0.48, q.z + if field { 0.24 } else { 0.15 }), 0.025, 0.0);
        // Round eyes in front, small lights behind.
        let (x, z) = (s * hw * 0.68, if field { 0.86 } else { 0.62 });
        let y = -h + if field { -0.01 } else { 0.13 };
        let lens = |m: &mut Model, x: f64, y: f64, z: f64, r: f64, k: Mat, tip: f64| {
            let g: Vec<Vec<V3>> = [(0.0, -0.035), (0.6, -0.028), (0.9, -0.01), (1.0, 0.01)].iter().map(|(q, o)| (0..=20).map(|j| { let a = j as f64 / 20.0 * TAU; p3(x + r * q * cos(a), y + tip * o + (r * q * sin(a)) * if tip > 0.0 && !field { 0.4 } else { 0.0 }, z + r * q * sin(a)) }).collect()).collect();
            m.grid(k, &g, true, 1);
            let ring: Vec<V3> = g[3].clone();
            pipe(m, Mat::Chrome, &ring, 0.009, 6);
        };
        lens(m, x, y, z, 0.095, Mat::Headlight, 1.0);
        lens(m, x, h + if field { 0.0 } else { -0.05 }, z + 0.02, if field { 0.045 } else { 0.05 }, Mat::Taillight, -1.0);
    }
    if field {
        m.cube(Mat::DarkMetal, -0.5, -h - 0.012, 0.66, 0.5, -h, 1.0);
        for i in 0..7 { m.cube(paint, -0.42, -h - 0.02, 0.69 + i as f64 * 0.043, 0.42, -h - 0.01, 0.706 + i as f64 * 0.043); }
        pad(m, Mat::DarkMetal, p3(-hw, -h - 0.13, 0.48), p3(hw, -h, 0.62), 0.02, 0.0);
        pad(m, Mat::DarkMetal, p3(-hw, h, 0.48), p3(hw, h + 0.12, 0.6), 0.02, 0.0);
        at(m, 0.0, h + 0.12, 0.95 - r, PI / 2.0, |m| wheel(m, 0.0, 0.0, r, 0.22, 8, 1.0));
        // The rack on the roof, with what one takes along.
        let z = 2.02;
        for y in [-0.4, 0.25, 0.9, 1.55, h - 0.2] { pipe(m, Mat::DarkMetal, &[p3(-0.72, y, z), p3(0.72, y, z)], 0.014, 7); }
        for s in [-0.72, 0.0, 0.72] { pipe(m, Mat::DarkMetal, &[p3(s, -0.4, z), p3(s, h - 0.2, z)], 0.014, 7); }
        for s in [-0.72, 0.72] { pipe(m, Mat::DarkMetal, &[p3(s, -0.4, z), p3(s, -0.4, z + 0.12), p3(s, h - 0.2, z + 0.12), p3(s, h - 0.2, z)], 0.014, 7); for y in [-0.3, 0.9, h - 0.3] { pipe(m, Mat::DarkMetal, &[p3(s, y, z), p3(s, y, 1.86)], 0.012, 6); } }
        pad(m, Mat::Olive, p3(-0.6, 0.0, z + 0.015), p3(0.1, 0.8, z + 0.27), 0.06, 0.02);
        pad(m, Mat::DarkMetal, p3(0.2, 0.1, z + 0.015), p3(0.6, 0.6, z + 0.22), 0.02, 0.0);
    } else {
        for (y, z) in [(-h - 0.02, 0.4), (h + 0.0, 0.42)] { cushion(m, Mat::Chrome, p3(-hw * 0.66, y - 0.03, z - 0.045), p3(hw * 0.66, y + 0.03, z + 0.045), 0.028, 0.0, &|p| p3(p.x, p.y + (if y < 0.0 { 0.16 } else { -0.16 }) * p.x * p.x, p.z)); }
        for s in [-0.3, 0.3] { m.limb(Mat::Chrome, p3(s, h - 0.2, 0.24), p3(s, h + 0.03, 0.24), 0.032, 0.032, 14); m.limb(Mat::Screen, p3(s, h + 0.02, 0.24), p3(s, h + 0.031, 0.24), 0.026, 0.0, 14); }
        for i in 0..9 { let y = 1.58 + i as f64 * 0.026; let z = along(&belt, y); m.limb(Mat::Screen, p3(-0.3, y, z + 0.004), p3(0.3, y, z + 0.004), 0.005, 0.005, 4); }
    }
}
fn pow(x: f64, n: f64) -> f64 {
    if x <= 0.0 { 0.0 } else { x.powf(n) }
}

pub fn motorcycle(m: &mut Model, paint: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "motorcycle");
    let (r, a, b) = (0.33, -0.72, 0.7);
    at(m, 0.0, 0.0, 0.0, 0.0, |m| {
        for y in [a, b] {
            spun(m, Mat::Rubber, p3(0.0, y, r), &[(-0.045, r * 0.78), (-0.062, r * 0.86), (-0.05, r * 0.96), (0.0, r), (0.05, r * 0.96), (0.062, r * 0.86), (0.045, r * 0.78)], 40);
            spun(m, Mat::Chrome, p3(0.0, y, r), &[(-0.045, r * 0.78), (-0.02, r * 0.74), (0.02, r * 0.74), (0.045, r * 0.78)], 40);
            m.limb(Mat::Chrome, p3(-0.06, y, r), p3(0.06, y, r), 0.045, 0.045, 14);
            for i in 0..28 { let t = i as f64 / 28.0 * TAU; let s = if i % 2 == 0 { 1.0 } else { -1.0 }; m.limb(Mat::Chrome, p3(s * 0.045, y + 0.04 * cos(t), r + 0.04 * sin(t)), p3(0.0, y + r * 0.75 * cos(t + 0.35 * s), r + r * 0.75 * sin(t + 0.35 * s)), 0.0022, 0.0022, 4); }
            spun(m, Mat::Steel, p3(0.075, y, r), &[(-0.002, 0.06), (-0.002, 0.14), (0.002, 0.14), (0.002, 0.06)], 28);
            let fender: Vec<Vec<V3>> = [-0.07, -0.05, 0.0, 0.05, 0.07].iter().map(|x| (0..=12).map(|j| { let t = lerp(0.35, 2.5, j as f64 / 12.0) + if y < 0.0 { 0.25 } else { -0.05 }; let q = r * 1.1 - x * x * 3.0; p3(*x, y + q * cos(t), r + q * sin(t)) }).collect()).collect();
            m.grid(paint, &fender, false, 1);
        }
        for s in [-1.0, 1.0] {
            m.limb(Mat::Chrome, p3(s * 0.095, a, r), p3(s * 0.095, a + 0.22, 0.72), 0.026, 0.026, 12);
            m.limb(Mat::DarkMetal, p3(s * 0.095, a + 0.2, 0.69), p3(s * 0.095, a + 0.33, 0.98), 0.02, 0.02, 12);
            pipe(m, Mat::DarkMetal, &[p3(s * 0.09, b, r), p3(s * 0.1, 0.12, 0.36)], 0.02, 8);
            m.limb(Mat::Chrome, p3(s * 0.11, b - 0.04, r + 0.02), p3(s * 0.1, b - 0.2, 0.7), 0.022, 0.022, 10);
            pipe(m, Mat::DarkMetal, &[p3(s * 0.05, a + 0.34, 0.86), p3(s * 0.11, 0.0, 0.78), p3(s * 0.1, b + 0.08, 0.76)], 0.016, 8);
            pipe(m, Mat::DarkMetal, &[p3(s * 0.05, a + 0.32, 0.8), p3(s * 0.1, -0.22, 0.3), p3(s * 0.1, 0.2, 0.28), p3(s * 0.11, 0.24, 0.76)], 0.016, 8);
            pipe(m, Mat::Chrome, &curve(p3(s * 0.05, a + 0.34, 1.02), p3(s * 0.2, a + 0.2, 1.1), p3(s * 0.3, a + 0.3, 1.1), p3(s * 0.4, a + 0.46, 1.05), 8), 0.012, 8);
            m.limb(Mat::Rubber, p3(s * 0.29, a + 0.38, 1.082), p3(s * 0.4, a + 0.46, 1.05), 0.018, 0.018, 10);
            // Exhaust: from the cylinder, down and back.
            pipe(m, Mat::Chrome, &curve(p3(s * 0.09, -0.2, 0.6), p3(s * 0.12, -0.42, 0.55), p3(s * 0.14, -0.36, 0.25), p3(s * 0.15, 0.1, 0.25), 12), 0.021, 10);
            m.limb(Mat::Chrome, p3(s * 0.15, 0.1, 0.25), p3(s * 0.17, 0.78, 0.33), 0.036, 0.042, 14);
            m.limb(Mat::Screen, p3(s * 0.17, 0.775, 0.33), p3(s * 0.17, 0.782, 0.33), 0.034, 0.0, 14);
            m.limb(Mat::Rubber, p3(s * 0.1, 0.14, 0.32), p3(s * 0.24, 0.14, 0.32), 0.016, 0.016, 8);
        }
        cushion(m, paint, p3(-0.135, -0.42, 0.79), p3(0.135, 0.06, 1.0), 0.1, 0.012, &|p| { let t = (p.y + 0.42) / 0.48; p3(p.x * (1.0 - 0.45 * t * t), p.y, p.z - 0.07 * t) });
        m.lathe(Mat::Chrome, 0.0, -0.28, &[(0.032, 0.99), (0.032, 1.02), (0.0, 1.022)], 14, 0.0, TAU, 2);
        cushion(m, Mat::Leather, p3(-0.13, 0.04, 0.79), p3(0.13, 0.76, 0.88), 0.042, 0.01, &|p| p3(p.x, p.y, p.z + 0.05 * (p.y - 0.4) * (p.y - 0.4) * 3.0));
        pad(m, Mat::DarkMetal, p3(-0.13, -0.24, 0.26), p3(0.13, 0.22, 0.48), 0.05, 0.01);
        for s in [-1.0, 1.0] { m.limb(Mat::Chrome, p3(s * 0.12, -0.02, 0.38), p3(s * 0.165, -0.02, 0.38), 0.095, 0.085, 20); m.limb(Mat::Chrome, p3(s * 0.165, -0.02, 0.38), p3(s * 0.168, -0.02, 0.38), 0.085, 0.0, 20); }
        for i in 0..8 { let z = 0.48 + i as f64 * 0.032; pad(m, if i % 2 == 0 { Mat::Steel } else { Mat::DarkMetal }, p3(-0.11, -0.2, z), p3(0.11, 0.06, z + if i % 2 == 0 { 0.012 } else { 0.03 }), 0.004, 0.0); }
        orb(m, Mat::Screen, p3(0.0, a + 0.16, 0.92), p3(0.095, 0.1, 0.095), 18);
        orb(m, Mat::Headlight, p3(0.0, a + 0.1, 0.92), p3(0.085, 0.065, 0.085), 18);
        for s in [-0.055, 0.055] { m.limb(Mat::Chrome, p3(s, a + 0.3, 1.02), p3(s, a + 0.24, 1.09), 0.036, 0.036, 14); }
        orb(m, Mat::Taillight, p3(0.0, b + 0.22, 0.72), p3(0.045, 0.03, 0.035), 12);
        pipe(m, Mat::DarkMetal, &[p3(-0.1, 0.1, 0.3), p3(-0.24, 0.14, 0.01)], 0.012, 6);
    });
    let _ = rng;
}
pub fn paint_of(rng: &mut Rng) -> Mat {
    [Mat::BottlePaint, Mat::Screen, Mat::SandPaint, Mat::CarPaint, Mat::WinePaint][rng.below(5)]
}
pub fn seat_group_cloth(rng: &mut Rng) -> Mat {
    soft_cloth(rng)
}

/// A rug with its middle somewhere else.
pub fn persian_at(m: &mut Model, x: f64, y: f64, rng: &mut Rng) { at(m, x, y, 0.0, 0.0, |m| persian(m, 2.6, 1.9, rng)); }
/// A bent lamp whose foot is beside a chair and whose shade hangs over it.
pub fn arc_lamp_at(m: &mut Model, x: f64, y: f64, h: f64) { at(m, x, y, 0.0, PI * 0.8, |m| arc_lamp(m, h, 0.9)); }
