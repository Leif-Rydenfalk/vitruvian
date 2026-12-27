//! Rooms after pictures that were kept for years: a lounge sunk into red
//! clay, buttoned leather on an old rug, a hall where cars stand beside the
//! sofa, and the empty places one has seen in dreams.
//!
//! Each fills any size of rectangle. The big ones are packed from zones: a
//! zone knows the least floor it needs, and the room takes as many as fit.

use crate::kit::*;
use crate::math::*;
use crate::memory::{At, Taken};
use crate::model::*;
use crate::pieces::{self as p, at};
use crate::slides::abs;

fn take(t: &mut Taken, x0: f64, y0: f64, x1: f64, y1: f64) {
    let s = max(min(x1 - x0, y1 - y0), 0.6);
    let (nx, ny) = (ceil((x1 - x0) / s) as usize, ceil((y1 - y0) / s) as usize);
    for i in 0..nx {
        for j in 0..ny {
            t.push((p2(x0 + (i as f64 + 0.5) * (x1 - x0) / nx as f64, y0 + (j as f64 + 0.5) * (y1 - y0) / ny as f64), s * 0.72));
        }
    }
}
/// True where a door or a column already has the floor.
fn busy(t: &Taken, x: f64, y: f64, r: f64) -> bool {
    t.iter().any(|q| dist2(q.0, p2(x, y)) < q.1 + r)
}
fn plants(m: &mut Model, a: &At, t: &mut Taken, n: usize, rng: &mut Rng) {
    let mut put = 0;
    for _ in 0..n * 12 {
        if put >= n { return; }
        // Along the walls, corners first.
        let (x, y) = if rng.chance(0.5) { ((a.x - 0.45) * if rng.chance(0.5) { 1.0 } else { -1.0 }, rng.range(-0.9, 0.95) * a.y) } else { (rng.range(-0.95, 0.95) * a.x, a.y - 0.45) };
        if busy(t, x, y, 0.45) { continue; }
        let (h, k, w) = (rng.range(0.9, min(2.3, a.h - 0.4)), rng.below(4), rng.range(0.0, 6.0));
        at(m, x, y, 0.0, w, |m| p::green(m, h, k, rng));
        t.push((p2(x, y), 0.45));
        put += 1;
    }
}

/// A tall window with the city behind it after sunset, and its curtains.
fn city(m: &mut Model, w: f64, z0: f64, z1: f64, bars: Mat, drapes: Option<Mat>, rng: &mut Rng) {
    m.el(Kind::Ornament, "window on the city");
    let (hw, h, y) = (w / 2.0, z1 - z0, -0.02);
    m.cube(Mat::Dusk, -hw, y, z0, hw, y + 0.01, z1);
    m.cube(Mat::Horizon, -hw, y - 0.002, z0 + h * 0.2, hw, y, z0 + h * 0.31);
    m.cube(Mat::WoolRed, -hw, y - 0.0015, z0 + h * 0.31, hw, y, z0 + h * 0.36);
    for far in 0..2 {
        let mut x = -hw;
        while x < hw - 0.05 {
            let b = min(rng.range(0.07, 0.3), hw - x);
            let t = h * rng.range(0.16, if far == 0 { 0.62 } else { 0.4 });
            let q = y - 0.004 - 0.004 * far as f64;
            m.cube(if far == 0 { Mat::WoolNavy } else { Mat::Screen }, x, q, z0, x + b, q + 0.002, z0 + t);
            let mut z = z0 + 0.02;
            while z < z0 + t - 0.02 { let mut u = x + 0.01; while u < x + b - 0.012 { if rng.chance(0.3) { m.quad([Mat::Horizon, Mat::AmberLight, Mat::Lamp][rng.below(3)], p3(u, q - 0.001, z), p3(u + 0.007, q - 0.001, z), p3(u + 0.007, q - 0.001, z + 0.009), p3(u, q - 0.001, z + 0.009)); } u += 0.016; } z += 0.022; }
            x += b + if far == 0 { 0.0 } else { rng.range(0.0, 0.16) };
        }
    }
    let n = max((w / 0.85).floor(), 1.0) as usize;
    for i in 0..=n { let x = lerp(-hw, hw, i as f64 / n as f64); m.cube(bars, x - 0.025, -0.1, z0, x + 0.025, 0.0, z1); }
    let k = max((h / 0.95).floor(), 1.0) as usize;
    for i in 0..=k { let z = lerp(z0, z1, i as f64 / k as f64); m.cube(bars, -hw - 0.02, -0.09, z - 0.022, hw + 0.02, 0.0, z + 0.022); }
    m.cube(bars, -hw - 0.08, -0.2, z0 - 0.05, hw + 0.08, 0.0, z0);
    if let Some(c) = drapes {
        p::pipe(m, Mat::Bronze, &[p3(-hw - 0.5, -0.2, z1 + 0.1), p3(hw + 0.5, -0.2, z1 + 0.1)], 0.016, 8);
        for s in [-1.0, 1.0] {
            let l = min(0.75, w * 0.24);
            let e = rng.range(0.0, 6.0);
            let g: Vec<Vec<V3>> = (0..=8).map(|r| { let t = r as f64 / 8.0; (0..=40).map(|i| { let u = i as f64 / 40.0; let f = sin(u * 46.0 + e) * (0.03 + 0.02 * t) + 0.012 * sin(u * 13.0 + t * 3.0); p3(s * (hw + 0.42 - l * u), -0.2 + f, lerp(z1 + 0.09, 0.02, t)) }).collect() }).collect();
            m.grid(c, &g, false, 1);
        }
    }
}
/// What a room is built with, before anything is carried in. 0: steel and
/// brick of a workshop, 1: panels and pictures.
fn shell(m: &mut Model, a: &At, t: &Taken, sort: usize, rng: &mut Rng) {
    // Each wall with its middle at the origin of its own frame, facing in.
    let sides = [(0.0, a.y, 0.0, a.x), (a.x, 0.0, -PI / 2.0, a.y), (-a.x, 0.0, PI / 2.0, a.y)];
    let wood = [Mat::Walnut, Mat::DarkTimber, Mat::Oak][rng.below(3)];
    let drape = [Mat::CharcoalVelvet, Mat::WoolRed, Mat::WoolNavy, Mat::Olive, Mat::Linen][rng.below(5)];
    let bay = rng.range(2.2, 3.1);
    for (w, (x, y, turn, half)) in sides.into_iter().enumerate() {
        at(m, x, y, 0.0, turn, |m| {
            let n = max((2.0 * half / bay).floor(), 1.0) as usize;
            let l = 2.0 * half / n as f64;
            let line = along(p2(half, 0.0), p2(-half, 0.0));
            for i in 0..n {
                let c = -half + l * (i as f64 + 0.5);
                if sort == 0 {
                    m.el(Kind::Column, "steel post");
                    let u = c - l / 2.0;
                    for (q, d) in [(0.09, 0.0), (0.09, 0.2)] { m.cube(Mat::DarkMetal, u - q, -d - 0.02, 0.0, u + q, -d, a.h); }
                    m.cube(Mat::DarkMetal, u - 0.012, -0.2, 0.0, u + 0.012, 0.0, a.h);
                    if (i + w) % 2 == 0 && a.h > 2.6 { at(m, c, 0.0, 0.0, 0.0, |m| city(m, l - 0.5, 0.95, a.h - 0.35, Mat::DarkMetal, None, rng)); }
                    else {
                        m.el(Kind::Wall, "brick between the posts");
                        let rows = ((a.h - 0.02) / 0.082) as usize;
                        for r in 0..rows { let z = r as f64 * 0.082; let mut u = -l / 2.0 + 0.1 - if r % 2 == 0 { 0.0 } else { 0.13 }; while u < l / 2.0 - 0.1 { let (p0, p1) = (max(u, -l / 2.0 + 0.1), min(u + 0.25, l / 2.0 - 0.1)); if p1 - p0 > 0.03 { m.tint = rng.range(-70.0, 50.0) as i8; let o = rng.range(0.03, 0.045); m.hexa(Mat::RedClay, [p3(c + p0, -o + 0.006, z + 0.004), p3(c + p1, -o + 0.006, z + 0.004), p3(c + p1, 0.0, z), p3(c + p0, 0.0, z), p3(c + p0, -o, z + 0.07), p3(c + p1, -o, z + 0.07), p3(c + p1, 0.0, z + 0.075), p3(c + p0, 0.0, z + 0.075)]); } u += 0.262; } }
                        m.tint = 0;
                    }
                } else {
                    m.el(Kind::Ornament, "panels");
                    let top = a.h - 0.32;
                    match (i + 2 * w) % 3 {
                        0 => { let k = ((l - 0.1) / 0.062) as usize; m.cube(Mat::Screen, c - l / 2.0, -0.012, 0.1, c + l / 2.0, 0.0, top); for q in 0..k { m.tint = rng.range(-50.0, 40.0) as i8; let u = c - l / 2.0 + 0.05 + q as f64 * 0.062; m.cube(wood, u, -0.05, 0.1, u + 0.036, -0.012, top); } m.tint = 0; }
                        1 if a.h > 2.5 => at(m, c, 0.0, 0.0, 0.0, |m| city(m, l - 1.15, 0.5, a.h - 0.55, wood, Some(drape), rng)),
                        _ => {
                            for (z0, z1) in [(0.18, 0.92), (1.04, top - 0.06)] { let (u0, u1) = (c - l / 2.0 + 0.14, c + l / 2.0 - 0.14); for (p0, q0, p1, q1) in [(u0, z0, u1, z0 + 0.035), (u0, z1 - 0.035, u1, z1), (u0, z0, u0 + 0.035, z1), (u1 - 0.035, z0, u1, z1)] { p::pad(m, wood, p3(p0, -0.035, q0), p3(p1, 0.0, q1), 0.01, 0.0); } }
                            let pw = min(l - 0.8, 1.5);
                            let k = rng.below(4) as u8;
                            m.el(Kind::Ornament, "picture");
                            crate::decor::canvas(m, &line, half - c - pw / 2.0, half - c + pw / 2.0, 1.25, min(1.25 + pw * 0.72, top - 0.2), 0.06, k, rng);
                            m.cube(Mat::Bronze, c - 0.2, -0.2, top - 0.12, c + 0.2, -0.16, top - 0.09); m.cube(Mat::Lamp, c - 0.18, -0.195, top - 0.124, c + 0.18, -0.165, top - 0.12);
                        }
                    }
                }
            }
            if sort == 1 { m.el(Kind::Ornament, "cornice and skirting"); p::pad(m, wood, p3(-half, -0.055, 0.0), p3(half, 0.0, 0.13), 0.012, 0.0); p::pad(m, Mat::Whitewash, p3(-half, -0.24, a.h - 0.24), p3(half, 0.0, a.h - 0.18), 0.012, 0.0); m.cube(Mat::Horizon, -half + 0.05, -0.2, a.h - 0.178, half - 0.05, -0.16, a.h - 0.17); }
        });
    }
    m.el(Kind::Beam, "beams of the ceiling");
    let n = max((2.0 * a.x / 2.7).floor(), 1.0) as usize;
    for i in 0..=n {
        let x = lerp(-a.x + 0.12, a.x - 0.12, i as f64 / n as f64);
        if sort == 0 {
            // Trusses of angle iron.
            let (z0, z1) = (a.h - 0.62, a.h - 0.06);
            for z in [z0, z1] { m.bar(Mat::DarkMetal, p3(x, -a.y, z), p3(x, a.y, z), 0.09, 0.07); }
            let k = max((2.0 * a.y / 0.62).floor(), 2.0) as usize;
            for j in 0..k { let (p0, p1) = (lerp(-a.y, a.y, j as f64 / k as f64), lerp(-a.y, a.y, (j + 1) as f64 / k as f64)); let (q0, q1) = if j % 2 == 0 { (z0, z1) } else { (z1, z0) }; m.bar(Mat::DarkMetal, p3(x, p0, q0), p3(x, p1, q1), 0.045, 0.045); }
        } else { p::pad(m, wood, p3(x - 0.09, -a.y, a.h - 0.22), p3(x + 0.09, a.y, a.h - 0.01), 0.012, 0.0); }
    }
    if sort == 0 { m.el(Kind::Ornament, "duct"); let (y, z) = (a.y * 0.42, a.h - 0.95); m.limb(Mat::Steel, p3(-a.x, y, z), p3(a.x, y, z), 0.21, 0.21, 26); let mut x = -a.x + 0.4; while x < a.x { m.limb(Mat::Chrome, p3(x, y, z), p3(x + 0.04, y, z), 0.225, 0.225, 26); m.limb(Mat::Screen, p3(x, y, z + 0.2), p3(x, y, a.h), 0.006, 0.006, 4); x += 1.3; } }
    let _ = t;
}
/// A cave: one smooth skin from floor to crown, with light behind a ledge.
fn cave(m: &mut Model, a: &At, rng: &mut Rng) {
    m.el(Kind::Vault, "skin of the cave");
    let skin = [Mat::RedClay, Mat::Plaster, Mat::Sand, Mat::Whitewash][rng.below(4)];
    let e = rng.next();
    let p = |i: usize, j: usize, n: usize, k: usize, o: f64| -> V3 {
        let b = i as f64 / n as f64 * TAU;
        let t = j as f64 / k as f64 * PI / 2.0;
        let (c, s) = (cos(b), sin(b));
        // Nearly the room's own outline below, a dome above.
        let q = 1.0 / (abs(c).powf(6.0) + abs(s).powf(6.0)).powf(1.0 / 6.0);
        let q = lerp(q, 1.0, smooth(j as f64 / k as f64));
        let f = cos(t).powf(0.42);
        let w = 0.24 * (noise(c * 2.6 + 9.0, s * 2.6 + t * 1.7, e) - 0.3) + o;
        p3(c * (a.x * q * f - w * f), s * (a.y * q * f - w * f), (a.h - 0.03) * sin(t).powf(0.9) - w * 0.4 * sin(t))
    };
    let (n, k) = (120usize, 26usize);
    let door = |v: V3| v.y < -a.y * 0.6 && abs(v.x) < 1.25 && v.z < 2.35;
    let g: Vec<Vec<V3>> = (0..=k).map(|j| (0..=n).map(|i| p(i, j, n, k, 0.0)).collect()).collect();
    let nr = |i: usize, j: usize| { let (l, r) = (g[j][if i == 0 { n - 1 } else { i - 1 }], g[j][if i == n { 1 } else { i + 1 }]); let (d, u) = (g[j.saturating_sub(1)][i], g[(j + 1).min(k)][i]); let v = cross(sub(u, d), sub(r, l)); if dot(v, v) < 1e-12 { p3(0.0, 0.0, -1.0) } else { unit(v) } };
    for j in 0..k { for i in 0..n {
        let (q0, q1, q2, q3) = (g[j][i], g[j][i + 1], g[j + 1][i + 1], g[j + 1][i]);
        if [q0, q1, q2, q3].iter().any(|v| door(*v)) { continue; }
        m.tri_n(skin, q0, q2, q1, nr(i, j), nr(i + 1, j + 1), nr(i + 1, j));
        m.tri_n(skin, q0, q3, q2, nr(i, j), nr(i, j + 1), nr(i + 1, j + 1));
    } }
    // A ledge runs round, and light comes up from behind it.
    m.el(Kind::Ornament, "ledge with light");
    for i in 0..n {
        let j = 9;
        let (q0, q1) = (p(i, j, n, k, 0.05), p(i + 1, j, n, k, 0.05));
        if abs(q0.x) < 1.6 && q0.y < 0.0 { continue; }
        let inn = |v: V3, d: f64| { let l = root(v.x * v.x + v.y * v.y); p3(v.x - v.x / l * d, v.y - v.y / l * d, v.z) };
        let up = |v: V3, z: f64| p3(v.x, v.y, v.z + z);
        let (r0, r1) = (inn(q0, 0.24), inn(q1, 0.24));
        m.quad(skin, q0, q1, r1, r0); m.quad(skin, r0, r1, up(r1, 0.13), up(r0, 0.13)); m.quad(skin, up(r0, 0.13), up(r1, 0.13), up(inn(q1, 0.19), 0.13), up(inn(q0, 0.19), 0.13));
        m.quad(Mat::Lamp, up(inn(q0, 0.11), 0.04), up(inn(q1, 0.11), 0.04), up(inn(q1, 0.075), 0.04), up(inn(q0, 0.075), 0.04));
    }
}
/// Something in the middle of a floor that would otherwise lie empty.
fn middle(m: &mut Model, a: &At, t: &mut Taken, cars: bool, rng: &mut Rng) {
    for _ in 0..90 {
        let (x, y) = (rng.range(-0.86, 0.86) * a.x, rng.range(-0.84, 0.84) * a.y);
        if abs(x) < 1.5 && y < 0.0 { continue; }
        let sort = rng.below(5);
        let r = [2.35, 1.9, 1.3, 1.0, 0.75][sort];
        if busy(t, x, y, r * 0.86) || abs(x) > a.x - r * 0.8 || abs(y) > a.y - r * 0.8 { continue; }
        let turn = [0.0, PI / 2.0, PI, -PI / 2.0][rng.below(4)] + rng.range(-0.12, 0.12);
        at(m, x, y, 0.0, turn, |m| match sort {
            0 if cars => { let (c, f) = (p::paint_of(rng), rng.chance(0.5)); p::car(m, c, f, rng) }
            0 | 1 => { let c = p::cloth(rng); p::persian(m, 3.0, 2.2, rng); at(m, 0.0, 0.85, 0.012, 0.0, |m| p::sofa(m, 2.2, c, rng)); let k = rng.below(4); at(m, 0.0, -0.25, 0.012, 0.0, |m| p::low_table(m, 1.1, 0.65, k, rng)); for s in [-1.0, 1.0] { at(m, s * 0.75, -1.35, 0.012, PI - s * 0.4, |m| p::lounge_chair(m, Mat::Leather, false, rng)); } }
            2 => { p::jute(m, 2.3, 2.3, true); m.el(Kind::Furniture, "round table"); m.lathe(Mat::Walnut, 0.0, 0.0, &[(0.0, 0.7), (0.62, 0.7), (0.64, 0.715), (0.64, 0.735), (0.62, 0.745), (0.0, 0.745)], 48, 0.0, TAU, 1); m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.36, 0.0), (0.36, 0.02), (0.05, 0.06), (0.04, 0.7)], 32, 0.0, TAU, 1); p::lived_in(m, 0.9, 0.9, 0.745, rng); let c = [Mat::Leather, Mat::BlackLeather, Mat::Olive][rng.below(3)]; for i in 0..4 { let e = i as f64 * PI / 2.0 + 0.3; at(m, 0.86 * cos(e), 0.86 * sin(e), 0.0, e - PI / 2.0, |m| p::shell_chair(m, c, Mat::DarkMetal)); } }
            3 => p::planter(m, 1.5, 0.8, 0.5, Mat::Concrete, rng),
            _ => { let c = [Mat::Leather, Mat::Boucle][rng.below(2)]; p::jute(m, 1.5, 1.5, true); p::lounge_chair(m, c, false, rng); at(m, 0.62, 0.2, 0.0, 0.0, |m| p::side_table(m, rng)); }
        });
        t.push((p2(x, y), r));
    }
}

// ------------------------------------------------------------------- zones

struct Zone {
    /// Half the width and depth it needs at least.
    x: f64,
    y: f64,
    draw: fn(&mut Model, f64, f64, f64, &mut Rng),
}

fn z_lounge(m: &mut Model, x: f64, y: f64, _h: f64, rng: &mut Rng) {
    let (rw, rd) = (min(2.0 * x - 0.3, 4.2), min(2.0 * y - 0.5, 3.0));
    if rng.chance(0.7) { p::persian(m, rw, rd, rng) } else { p::jute(m, rw, rd, false) }
    let c = p::seat_group_cloth(rng);
    let (w, l) = (min(2.0 * x - 0.5, rng.range(2.9, 3.7)), min(2.0 * y - 0.3, rng.range(2.3, 2.9)));
    let left = rng.chance(0.5);
    let s = if left { 1.0 } else { -1.0 };
    at(m, 0.0, y - l / 2.0 - 0.1, 0.0, 0.0, |m| p::corner_sofa(m, w, l, left, c, rng));
    let k = rng.below(4);
    at(m, s * 0.45, y - 2.0, 0.0, 0.0, |m| p::low_table(m, 1.25, 0.8, k, rng));
    if 2.0 * x > 3.4 {
        let hide = [Mat::Leather, Mat::BlackLeather][rng.below(2)];
        at(m, s * min(x - 0.6, 1.75), y - 2.15, 0.0, s * 1.35, |m| p::lounge_chair(m, hide, false, rng));
        at(m, s * min(x - 0.45, 1.85), y - 1.25, 0.0, 0.0, |m| p::side_table(m, rng));
    }
    if rng.chance(0.5) { at(m, -s * 0.2, y - 2.0 - 1.05, 0.0, 2.4, |m| p::dog(m, rng)); }
}
fn z_screen(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    // The screen on the wall and the sofa before it, seen from behind.
    let w = min(min(2.0 * x - 1.6, 2.6), (h - 0.9) * 16.0 / 9.0);
    if rng.chance(0.6) {
        let wide = min(2.0 * x - 0.1, w + 1.6);
        at(m, 0.0, y, 0.0, 0.0, |m| p::stone_face(m, -wide / 2.0, wide / 2.0, -0.02, h, None, rng));
    }
    at(m, 0.0, y - 0.46, 0.0, 0.0, |m| p::screen_wall(m, w, rng));
    let c = p::cloth(rng);
    p::persian(m, min(2.0 * x - 0.4, 3.4), 2.3, rng);
    let l = min(2.0 * x - 0.4, 2.8);
    at(m, 0.0, -y + 0.75, 0.0, PI, |m| p::sofa(m, l, c, rng));
    let k = rng.below(4);
    at(m, 0.0, 0.15, 0.0, 0.0, |m| p::low_table(m, 1.2, 0.7, k, rng));
    if x > 2.2 { at(m, -x + 0.45, y - 0.45, 0.0, 0.0, |m| p::green(m, min(h - 0.5, 2.0), rng.below(3), rng)); at(m, x - 0.5, y - 0.5, 0.0, 0.0, |m| p::guitar(m, rng)); }
}
fn z_cars(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Ornament, "marks on the floor");
    let n = max((x / 1.45).floor(), 1.0) as usize;
    let first = rng.below(2);
    for i in 0..n {
        let u = (i as f64 - (n as f64 - 1.0) / 2.0) * 2.85;
        let (field, c, turn) = ((i + first) % 2 == 0 && h > 2.4, p::paint_of(rng), rng.range(-0.14, 0.14));
        at(m, u, 0.0, 0.0, turn, |m| p::car(m, c, field, rng));
    }
    let _ = y;
}
fn z_bikes(m: &mut Model, x: f64, y: f64, _h: f64, rng: &mut Rng) {
    at(m, 0.0, -0.2, 0.0, 0.0, |m| { m.el(Kind::Furniture, "mat"); m.cube(Mat::Rubber, -0.75, -1.25, 0.0, 0.75, 1.25, 0.012); });
    let c = p::paint_of(rng);
    let t = rng.range(-0.5, 0.5);
    at(m, 0.0, -0.2, 0.012, t, |m| p::motorcycle(m, c, rng));
    if x > 1.45 { let w = min(x - 0.2, 1.5); at(m, 0.0, y - 0.35, 0.0, 0.0, |m| p::clothes_rail(m, w, rng)); }
}
fn z_bar(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    at(m, 0.0, y - 0.95, 0.0, 0.0, |m| p::bar(m, min(2.0 * x - 0.3, 5.2), h, rng));
}
fn z_billiards(m: &mut Model, _x: f64, _y: f64, h: f64, rng: &mut Rng) {
    p::persian(m, 3.9, 2.6, rng);
    at(m, 0.0, 0.0, 0.0, 0.0, |m| p::billiards(m, h, rng));
}
fn z_gym(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    at(m, 0.0, y - 1.55, 0.0, 0.0, |m| p::gym(m, min(2.0 * x - 0.2, 5.6), h, rng));
}
fn z_play(m: &mut Model, x: f64, y: f64, _h: f64, rng: &mut Rng) {
    p::jute(m, min(2.0 * x - 0.3, 2.4), 1.9, true);
    at(m, 0.0, y - 0.85, 0.0, 0.0, |m| p::play_desk(m, min(2.0 * x - 0.4, 2.3), rng));
}
fn z_dining(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    let w = min(2.0 * x - 1.0, 3.8);
    if rng.chance(0.6) { p::jute(m, w + 0.7, 2.4, false) }
    let laid = rng.chance(0.55);
    p::long_table(m, w, laid, rng);
    m.el(Kind::Ornament, "lamps over the table");
    let n = max((w / 0.9).floor(), 1.0) as usize;
    for i in 0..n {
        let u = ((i as f64 + 0.5) / n as f64 - 0.5) * w;
        let z = min(h - 0.35, 1.62);
        m.limb(Mat::Screen, p3(u, 0.0, z + 0.2), p3(u, 0.0, h), 0.004, 0.004, 5);
        m.lathe(Mat::Bronze, u, 0.0, &[(0.02, z + 0.22), (0.07, z + 0.19), (0.19, z), (0.185, z), (0.065, z + 0.18)], 28, 0.0, TAU, 1);
        p::orb(m, Mat::Lamp, p3(u, 0.0, z + 0.06), p3(0.04, 0.04, 0.045), 10);
    }
    let _ = y;
}
fn z_books(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    let w = min(2.0 * x - 0.3, 3.8);
    let what = [1, 9, 2][rng.below(3)];
    at(m, 0.0, y - 0.2, 0.0, 0.0, |m| p::lit_shelves(m, w, min(h - 0.2, 2.9), what, rng));
    p::persian(m, min(w, 2.7), 1.8, rng);
    let hide = [Mat::Leather, Mat::BlackLeather, Mat::Boucle][rng.below(3)];
    at(m, -0.5, y - 1.35, 0.0, 0.25, |m| p::lounge_chair(m, hide, y > 1.6, rng));
    at(m, 0.35, y - 1.05, 0.0, 0.0, |m| p::side_table(m, rng));
    if h > 2.3 { at(m, 0.85, y - 0.6, 0.0, 0.0, |m| p::arc_lamp(m, min(h - 0.5, 2.0), 0.8)); }
}
fn z_fire(m: &mut Model, x: f64, y: f64, h: f64, rng: &mut Rng) {
    let w = min(2.0 * x - 0.2, rng.range(2.4, 3.2));
    at(m, 0.0, y - 0.02, 0.0, 0.0, |m| p::stone_hearth(m, w, h, rng));
    p::persian(m, 2.9, 2.0, rng);
    for s in [-1.0, 1.0] {
        let c = [Mat::Leather, Mat::BlackLeather][rng.below(2)];
        if x > 2.0 { at(m, s * 1.15, -0.05, 0.0, s * 1.2, |m| p::chesterfield(m, 1.12, c, rng)); }
    }
    let k = rng.below(4);
    at(m, 0.0, -0.15, 0.0, 0.0, |m| p::low_table(m, 0.8, 0.8, k, rng));
}

const LOUNGE: Zone = Zone { x: 1.9, y: 1.65, draw: z_lounge };
const SCREEN: Zone = Zone { x: 2.0, y: 1.9, draw: z_screen };
const CARS: Zone = Zone { x: 1.5, y: 2.4, draw: z_cars };
const BIKES: Zone = Zone { x: 1.1, y: 1.6, draw: z_bikes };
const BAR: Zone = Zone { x: 1.5, y: 1.55, draw: z_bar };
const BILLIARDS: Zone = Zone { x: 2.3, y: 1.6, draw: z_billiards };
const GYM: Zone = Zone { x: 2.1, y: 1.6, draw: z_gym };
const PLAY: Zone = Zone { x: 1.25, y: 1.3, draw: z_play };
const DINING: Zone = Zone { x: 1.7, y: 1.5, draw: z_dining };
const BOOKS: Zone = Zone { x: 1.45, y: 1.5, draw: z_books };
const FIRE: Zone = Zone { x: 1.7, y: 1.7, draw: z_fire };

/// Packs zones in rows: one along the back wall, facing the door, and in a
/// deep room another along the front, facing back, that leaves the door
/// free. Every zone is asked for once before any comes a second time.
fn pack(m: &mut Model, a: &At, t: &mut Taken, first: &[Zone], more: &[Zone], rng: &mut Rng) {
    let two = a.y > 3.7;
    let rows: Vec<(f64, f64, f64)> = if two {
        let d = (a.y - 0.65) / 2.0;
        vec![(a.y - d, d, 0.0), (-a.y + d, d, PI)]
    } else {
        vec![(min(a.y - 1.0, 0.35 * a.y), min(a.y * 0.65, 2.7), 0.0)]
    };
    let list: Vec<&Zone> = first.iter().chain(more.iter()).collect();
    let mut count = vec![0usize; list.len()];
    for (y, hy, turn) in rows {
        // Where the door is, a passage of two metres stays open.
        let mut free: Vec<(f64, f64)> = vec![(-a.x, a.x)];
        if turn > 1.0 { free = vec![(-a.x, -1.1), (1.1, a.x)]; }
        for q in t.clone().iter() {
            if abs(q.0.y - y) > hy + q.1 { continue; }
            // A column splits the row, a small one only near its middle.
            free = free.iter().flat_map(|f| {
                let (l, r) = (q.0.x - q.1 * 0.8, q.0.x + q.1 * 0.8);
                if r <= f.0 || l >= f.1 { vec![*f] } else { vec![(f.0, l), (r, f.1)] }
            }).filter(|f| f.1 - f.0 > 2.0).collect();
        }
        for (x0, x1) in free {
            // As many as fit, then the spare width is shared out.
            let mut got: Vec<usize> = Vec::new();
            let mut used = 0.0;
            loop {
                let mut best: Option<(f64, usize)> = None;
                for (i, z) in list.iter().enumerate() {
                    if z.y > hy + 0.05 || used + 2.0 * z.x > x1 - x0 || got.last() == Some(&i) { continue; }
                    let v = count[i] as f64 * 3.0 + if i < first.len() { 0.0 } else { 0.8 } + rng.unit();
                    if best.map_or(true, |b| v < b.0) { best = Some((v, i)); }
                }
                let Some((_, i)) = best else { break };
                count[i] += 1;
                used += 2.0 * list[i].x;
                got.push(i);
            }
            if got.is_empty() { continue; }
            let k = min((x1 - x0) / used, 1.45);
            let mut x = (x0 + x1) / 2.0 - used * k / 2.0;
            for i in got {
                let w = list[i].x * k;
                at(m, x + w, y, 0.0, turn, |m| (list[i].draw)(m, w, hy, a.h, rng));
                take(t, x + 0.2, y - hy, x + 2.0 * w - 0.2, y + hy);
                x += 2.0 * w;
            }
        }
    }
    plants(m, a, t, (a.x * a.y / 7.0) as usize + 1, rng);
}

pub fn loft(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    shell(m, a, t, 0, rng);
    pack(m, a, t, &[CARS, SCREEN, BAR, BIKES, LOUNGE], &[BILLIARDS, GYM, PLAY, DINING, BOOKS, FIRE], rng);
    middle(m, a, t, true, rng);
}
pub fn taproom(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    shell(m, a, t, 1, rng);
    pack(m, a, t, &[BAR, BILLIARDS], &[LOUNGE, FIRE, BOOKS, PLAY], rng);
    middle(m, a, t, false, rng);
}
pub fn den(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    shell(m, a, t, 1, rng);
    pack(m, a, t, &[SCREEN, PLAY], &[LOUNGE, GYM, BOOKS, BILLIARDS], rng);
    middle(m, a, t, false, rng);
}
pub fn fireside(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    shell(m, a, t, 1, rng);
    pack(m, a, t, &[FIRE, DINING, BOOKS], &[LOUNGE, BAR], rng);
    middle(m, a, t, false, rng);
}

// ------------------------------------------------------------- whole rooms

/// A ring of steps round a floor of red clay, and a sofa bent along it.
pub fn sunken(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    cave(m, a, rng);
    let r = limit(min(a.x, a.y) - 0.9, 1.9, 4.6);
    let c = p2(0.0, 0.0);
    // The way in is towards the door; the ring closes round the rest.
    let half = rng.range(1.75, 2.2);
    let (a0, a1) = (PI / 2.0 - half, PI / 2.0 + half);
    m.el(Kind::Slab, "floor of red clay");
    m.lathe(Mat::RedClay, c.x, c.y, &[(0.0, 0.008), (r + 0.9, 0.008)], 72, 0.0, TAU, 1);
    m.el(Kind::Stair, "ring of steps");
    let stone = [Mat::WetStone, Mat::BlackMarble, Mat::Slate][rng.below(3)];
    for (r0, r1, h) in [(r, r + 0.42, 0.46), (r + 0.42, r + 0.8, 0.3), (r + 0.8, r + 1.16, 0.15)] {
        m.tube(stone, c.x, c.y, r0, r1, 0.0, h, 64, a0, a1);
        for e in [a0, a1] { let q = |r: f64, z: f64| p3(r * cos(e), r * sin(e), z); m.quad(stone, q(r0, 0.0), q(r1, 0.0), q(r1, h), q(r0, h)); }
    }
    let k = p::seat_group_cloth(rng);
    let k = if rng.chance(0.4) { Mat::Olive } else { k };
    p::round_sofa(m, r - 0.03, half * 2.0 - rng.range(0.15, 0.7), k, rng);
    // Rugs lie over each other, as they were bought.
    let w = min(r * 1.35, 3.6);
    at(m, 0.1, -0.15, 0.008, rng.range(-0.3, 0.3), |m| p::persian(m, w, w * 0.68, rng));
    if r > 2.6 { at(m, -0.7, -r * 0.62, 0.012, rng.range(0.3, 0.9), |m| p::persian(m, 2.0, 1.3, rng)); }
    let d = limit(r * 0.62, 0.95, 1.7);
    at(m, 0.0, 0.05, 0.02, 0.0, |m| p::low_table(m, d, d, 2, rng));
    let hide = [Mat::Leather, Mat::BlackLeather][rng.below(2)];
    if r > 2.4 { for s in [-1.0, 1.0] { if rng.chance(0.75) { at(m, s * r * 0.55, -r * 0.66, 0.01, PI - s * 0.7, |m| p::lounge_chair(m, hide, false, rng)); } } }
    // On the ledge behind: candles, lanterns, books, bowls and green.
    let n = ((a1 - a0) * r / 0.62) as usize;
    for i in 0..n {
        let e = lerp(a0 + 0.08, a1 - 0.08, (i as f64 + rng.unit() * 0.6) / n as f64);
        let (x, y) = ((r + 0.22) * cos(e), (r + 0.22) * sin(e));
        match rng.below(6) {
            0 | 1 => p::candles(m, x, y, 0.46, 2 + rng.below(4), rng),
            2 => p::lantern(m, x, y, 0.46, rng.range(0.3, 0.46)),
            3 => { m.el(Kind::Ornament, "books"); p::books_flat(m, x, y, 0.46, 2 + rng.below(4), rng); }
            4 => at(m, x, y, 0.46, 0.0, |m| p::green(m, rng.range(0.4, 0.75), 3, rng)),
            _ => {}
        }
    }
    take(t, -r - 1.0, -r * 0.8, r + 1.0, r + 1.0);
    // At the wall: a hearth of rough stone, shelves, and a telescope.
    if a.y - r > 1.5 || a.x > r + 2.4 {
        let x = if a.x > r + 2.4 { a.x - 1.4 } else { 0.0 };
        if !busy(t, x, a.y - 0.3, 0.2) || a.y - r > 1.5 { at(m, x, a.y - 0.02, 0.0, 0.0, |m| p::stone_hearth(m, 2.2, a.h, rng)); take(t, x - 1.2, a.y - 1.0, x + 1.2, a.y); }
        if a.x > r + 2.4 { at(m, -a.x + 1.3, a.y - 0.2, 0.0, 0.0, |m| p::lit_shelves(m, 2.2, min(a.h - 0.3, 2.8), 9, rng)); take(t, -a.x + 0.1, a.y - 0.6, -a.x + 2.5, a.y); at(m, -a.x + 1.2, -a.y + 1.4, 0.0, 0.6, |m| p::telescope(m)); t.push((p2(-a.x + 1.2, -a.y + 1.4), 0.6)); }
    }
    plants(m, a, t, (a.x * a.y / 5.0) as usize + 2, rng);
}

/// Buttoned leather round a block of black marble, on one great rug.
pub fn leather(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    shell(m, a, t, 1, rng);
    let k = [Mat::BlackLeather, Mat::Leather, Mat::BlackLeather, Mat::Olive][rng.below(4)];
    let n = max((a.x / 2.75).floor(), 1.0) as usize;
    for i in 0..n {
        let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 2.0 * a.x / n as f64;
        if busy(t, x, 0.0, 0.7) { continue; }
        at(m, x, 0.0, 0.0, 0.0, |m| {
            let w = min(2.0 * a.x / n as f64 - 0.5, 4.6);
            let d = min(2.0 * a.y - 1.4, 3.6);
            p::persian(m, w, d, rng);
            let (hx, hy) = (min(w / 2.0 - 0.45, 1.65), min(d / 2.0 - 0.4, 1.4));
            at(m, 0.0, hy, 0.012, 0.0, |m| p::chesterfield(m, rng.range(1.9, 2.4), k, rng));
            if hy > 1.0 { for s in [-1.0, 1.0] { at(m, s * 0.68, -hy, 0.012, PI + s * 0.12, |m| p::chesterfield(m, 1.12, k, rng)); } }
            if hx > 1.3 { at(m, hx, 0.0, 0.012, -PI / 2.0, |m| p::chesterfield(m, 1.75, k, rng)); }
            let q = rng.below(2) * 2;
            at(m, -0.1, 0.0, 0.012, 0.0, |m| p::low_table(m, 1.2, 0.9, q, rng));
            at(m, hx, hy, 0.012, 0.0, |m| p::side_table(m, rng));
            if a.h > 2.3 { at(m, -hx, hy + 0.15, 0.0, 0.6, |m| p::arc_lamp(m, min(a.h - 0.5, 2.1), 1.0)); }
        });
        take(t, x - 2.2, -1.8, x + 2.2, 1.8);
    }
    if a.y > 3.4 { for i in 0..(a.x / 1.6) as usize { let x = -a.x + 1.5 + i as f64 * 3.2; if x < a.x - 1.4 && !busy(t, x, a.y - 0.25, 0.3) { let (w, k) = (2.4, [1, 9, 0][rng.below(3)]); at(m, x, a.y - 0.2, 0.0, 0.0, |m| p::lit_shelves(m, w, min(a.h - 0.3, 2.6), k, rng)); take(t, x - 1.2, a.y - 0.6, x + 1.2, a.y); } } }
    plants(m, a, t, (a.x * a.y / 4.0) as usize + 2, rng);
}

/// Rows of cubicles the evening after somebody's party.
pub fn office(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (w, d) = (2.0, 2.0);
    let (nx, ny) = (((2.0 * a.x - 0.4) / w).floor() as usize, ((2.0 * a.y - 1.8) / (2.0 * d + 1.3)).floor().max(1.0) as usize);
    let cloth = [Mat::Fabric, Mat::Olive, Mat::WoolNavy][rng.below(3)];
    for j in 0..ny {
        let y = a.y - 0.2 - d - j as f64 * (2.0 * d + 1.3);
        for i in 0..nx {
            let x = (i as f64 - (nx as f64 - 1.0) / 2.0) * w;
            for s in [1.0, -1.0] {
                if s * d / 2.0 + y < -a.y + 0.8 || busy(t, x, y + s * d / 2.0, 0.35) { continue; }
                at(m, x, y, 0.0, if s > 0.0 { PI } else { 0.0 }, |m| cubicle(m, w, d, cloth, i + 1 == nx, rng));
                take(t, x - w / 2.0, y - if s > 0.0 { 0.0 } else { d }, x + w / 2.0, y + if s > 0.0 { d } else { 0.0 });
            }
        }
    }
    for _ in 0..(a.x * a.y * 1.3) as usize {
        let (x, y) = (rng.range(-0.95, 0.95) * a.x, rng.range(-0.95, 0.95) * a.y);
        let fallen = rng.chance(0.14);
        let z = if fallen { 0.17 } else { a.h - rng.range(0.24, 0.6) };
        m.el(Kind::Ornament, "balloon");
        let c = [Mat::Citrus, Mat::Lagoon, Mat::Blossom, Mat::Coral, Mat::Aqua, Mat::Violet][rng.below(6)];
        m.lathe(c, x, y, &(0..=14).map(|i| { let e = PI * i as f64 / 14.0; (0.152 * sin(e) * (1.0 - 0.16 * cos(e)), z + 0.18 - 0.185 * (1.0 + cos(e)) * (1.0 + 0.0 * e)) }).collect::<Vec<_>>(), 24, 0.0, TAU, 1);
        if !fallen { let (e, l) = (rng.range(-0.1, 0.1), rng.range(0.6, 1.1)); m.limb(Mat::Linen, p3(x, y, z - 0.19), p3(x + e, y, z - 0.19 - l), 0.0016, 0.0016, 3); }
    }
}
fn cubicle(m: &mut Model, w: f64, d: f64, cloth: Mat, last: bool, rng: &mut Rng) {
    m.el(Kind::Furniture, "cubicle");
    let h = 1.42;
    let mut wall = |x0: f64, y0: f64, x1: f64, y1: f64| {
        p::pad(m, cloth, p3(x0, y0, 0.1), p3(x1, y1, h - 0.03), 0.01, 0.0);
        m.cube(Mat::Chrome, x0 - 0.004, y0 - 0.004, h - 0.03, x1 + 0.004, y1 + 0.004, h);
        m.cube(Mat::DarkMetal, x0, y0, 0.0, x1, y1, 0.1);
    };
    wall(-w / 2.0, -0.03, w / 2.0, 0.03);
    wall(-w / 2.0 - 0.03, -d + 0.5, -w / 2.0 + 0.03, 0.0);
    if last { wall(w / 2.0 - 0.03, -d + 0.5, w / 2.0 + 0.03, 0.0); }
    m.el(Kind::Furniture, "desk");
    p::pad(m, Mat::Ceiling, p3(-w / 2.0 + 0.04, -0.72, 0.7), p3(w / 2.0 - 0.04, -0.04, 0.735), 0.008, 0.0);
    p::pad(m, Mat::Steel, p3(w / 2.0 - 0.48, -0.66, 0.02), p3(w / 2.0 - 0.06, -0.1, 0.7), 0.008, 0.0);
    for i in 0..3 { m.cube(Mat::DarkMetal, w / 2.0 - 0.36, -0.675, 0.6 - i as f64 * 0.22, w / 2.0 - 0.18, -0.66, 0.615 - i as f64 * 0.22); }
    if rng.chance(0.8) {
        // A deep old screen, a few still on.
        at(m, -0.1, -0.34, 0.735, rng.range(-0.25, 0.25), |m| {
            m.el(Kind::Furniture, "old computer");
            p::cushion(m, Mat::Boucle, p3(-0.2, -0.16, 0.05), p3(0.2, 0.2, 0.4), 0.025, 0.0, &|p| p3(p.x * (1.0 - 0.6 * max(p.y, 0.0)), p.y, p.z));
            p::pad(m, if rng.chance(0.3) { Mat::BlueLight } else { Mat::Screen }, p3(-0.16, -0.172, 0.09), p3(0.16, -0.15, 0.35), 0.01, 0.006);
            m.lathe(Mat::Boucle, 0.0, 0.0, &[(0.0, 0.0), (0.13, 0.0), (0.12, 0.02), (0.05, 0.05)], 18, 0.0, TAU, 1);
            p::pad(m, Mat::Boucle, p3(-0.22, -0.4, 0.0), p3(0.22, -0.25, 0.025), 0.008, 0.0);
            for r in 0..4 { for i in 0..13 { m.cube(Mat::Linen, -0.2 + i as f64 * 0.031, -0.39 + r as f64 * 0.033, 0.024, -0.174 + i as f64 * 0.031, -0.364 + r as f64 * 0.033, 0.034); } }
        });
    }
    m.el(Kind::Ornament, "papers");
    for _ in 0..2 + rng.below(4) {
        let (x, y, k) = (rng.range(-0.8, 0.4), rng.range(-0.6, -0.15), rng.range(-0.4, 0.4));
        at(m, x, y, 0.736, k, |m| { let n = 1 + rng.below(20); m.cube(Mat::Linen, -0.105, -0.148, 0.0, 0.105, 0.148, 0.002 * n as f64); });
    }
    for _ in 0..rng.below(5) { let (x, z) = (rng.range(-0.85, 0.7), rng.range(0.95, 1.25)); m.cube([Mat::Citrus, Mat::Linen, Mat::Blossom][rng.below(3)], x, -0.036, z, x + 0.1, -0.034, z + 0.1); }
    m.lathe(Mat::Ceramic, 0.5, -0.42, &[(0.0, 0.738), (0.036, 0.738), (0.04, 0.83), (0.036, 0.83), (0.033, 0.745), (0.0, 0.745)], 14, 0.0, TAU, 1);
    let (x, y, k) = (rng.range(-0.4, 0.3), rng.range(-1.35, -1.0), rng.range(2.2, 4.0));
    at(m, x, y, 0.0, k, |m| {
        m.el(Kind::Furniture, "office chair");
        for i in 0..5 { let a = i as f64 / 5.0 * TAU; m.limb(Mat::DarkMetal, p3(0.0, 0.0, 0.1), p3(0.28 * cos(a), 0.28 * sin(a), 0.06), 0.022, 0.014, 7); p::orb(m, Mat::Rubber, p3(0.28 * cos(a), 0.28 * sin(a), 0.028), p3(0.028, 0.028, 0.028), 8); }
        m.limb(Mat::Chrome, p3(0.0, 0.0, 0.1), p3(0.0, 0.0, 0.43), 0.02, 0.02, 9);
        p::pad(m, cloth, p3(-0.23, -0.23, 0.42), p3(0.23, 0.22, 0.5), 0.035, 0.018);
        p::cushion(m, cloth, p3(-0.21, 0.22, 0.6), p3(0.21, 0.28, 1.0), 0.028, 0.01, &|p| p3(p.x, p.y - 0.5 * p.x * p.x + 0.12 * (p.z - 0.6), p.z));
        m.limb(Mat::DarkMetal, p3(0.0, 0.1, 0.42), p3(0.0, 0.29, 0.72), 0.018, 0.018, 7);
    });
}

/// Broad waves side by side, one step up to them, and soft hills to land by.
pub fn waves(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let h = limit(a.h - 2.1, 1.0, 3.4);
    let run = min(2.0 * a.y - 3.2, h * rng.range(2.3, 3.0));
    let n = limit(((2.0 * a.x - 1.8) / 1.12).floor(), 2.0, 9.0) as usize;
    let hues = [Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Coral, Mat::Lagoon];
    let c0 = rng.below(5);
    let (x0, top) = (-(n as f64) * 0.56, a.y - 1.3);
    let humps = rng.range(1.6, 2.6);
    for i in 0..n {
        m.el(Kind::Furniture, "wave slide");
        let c = hues[(c0 + i % 2 + if i % 5 == 4 { 2 } else { 0 }) % 5];
        let g: Vec<Vec<V3>> = (0..=48).map(|k| {
            let s = k as f64 / 48.0;
            // Falls evenly, swells on the way, and runs out level.
            let e = smooth(min(s / 0.9, 1.0));
            let z = h * (1.0 - e) + 0.13 * sin(s * PI * humps * 2.0) * sin(min(s / 0.9, 1.0) * PI) + 0.12;
            let y = top - s * run;
            [(-0.52, 0.2), (-0.5, 0.22), (-0.46, 0.2), (-0.42, 0.05), (-0.3, 0.0), (0.0, -0.012), (0.3, 0.0), (0.42, 0.05), (0.46, 0.2), (0.5, 0.22), (0.52, 0.2), (0.52, -0.06)].iter().map(|q| p3(x0 + 0.56 + i as f64 * 1.12 + q.0, y, z + q.1)).collect()
        }).collect();
        m.grid(c, &g, false, 1);
        let foot: Vec<Vec<V3>> = g.iter().map(|r| vec![p3(r[0].x, r[0].y, r[0].z), p3(r[0].x, r[0].y, 0.0)]).collect();
        if i == 0 { m.grid(Mat::ShellWhite, &foot, false, 1); }
        let foot: Vec<Vec<V3>> = g.iter().map(|r| vec![p3(r[11].x + 0.004, r[11].y, r[11].z), p3(r[11].x + 0.004, r[11].y, 0.0)]).collect();
        m.grid(if i + 1 == n { Mat::ShellWhite } else { c }, &foot, false, 1);
    }
    m.el(Kind::Stair, "way up to the slides");
    let w = n as f64 * 1.12;
    p::pad(m, Mat::Rubber, p3(x0, top, h - 0.06), p3(x0 + w, a.y, h + 0.1), 0.02, 0.0);
    m.cube(Mat::ShellWhite, x0, top + 0.02, 0.0, x0 + w, a.y, h - 0.06);
    let k = ceil((h + 0.1) / 0.19) as usize;
    let rise = (h + 0.1) / k as f64;
    let side = if x0 + w + k as f64 * 0.27 < a.x { 1.0 } else { -1.0 };
    for i in 0..k {
        let u = i as f64 * 0.27;
        let (p0, p1) = if side > 0.0 { (x0 + w + u, x0 + w + u + 0.27) } else { (x0 - u - 0.27, x0 - u) };
        p::pad(m, hues[(c0 + i) % 5], p3(p0, a.y - 1.25, 0.0), p3(p1, a.y, h + 0.1 - rise * (i + 1) as f64 + rise * 0.0 + 0.0001), 0.012, 0.0);
    }
    take(t, -a.x, top - run - 1.0, a.x, a.y);
    // Soft things on the floor below.
    for _ in 0..(a.x * 1.2) as usize {
        let (x, y, r) = (rng.range(-0.9, 0.9) * a.x, -a.y + rng.range(0.7, 1.6), rng.range(0.28, 0.6));
        if busy(t, x, y, r) { continue; }
        m.el(Kind::Furniture, "soft hill");
        let c = hues[rng.below(5)];
        m.lathe(c, x, y, &[(r, 0.0), (r * 1.03, 0.05), (r * 0.92, r * 0.42), (r * 0.6, r * 0.7), (0.0, r * 0.82)], 30, 0.0, TAU, 1);
        t.push((p2(x, y), r + 0.1));
    }
}

/// A floor of carpet that falls and rises in steps, with nothing on it but
/// a few planters and columns papered to match.
pub fn terraces(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (s1, s2) = (rng.next(), rng.next());
    let k = 0.5;
    let (nx, ny) = ((2.0 * a.x / k) as i64, (2.0 * a.y / k) as i64);
    let step = 0.17;
    let most = limit((a.h - 2.3) / step, 2.0, 7.0);
    // The terraces turn at right angles, but follow a slow wandering line.
    let high = |i: i64, j: i64| -> i64 {
        let (x, y) = (-a.x + (i as f64 + 0.5) * k, -a.y + (j as f64 + 0.5) * k);
        if t.iter().any(|q| q.0.y < -a.y + 1.6 && dist2(q.0, p2(x, y)) < q.1 + 0.6) { return 0; }
        let (u, v) = ((x / 1.5).floor() * 1.5, (y / 1.0).floor() * 1.0);
        let q = 0.72 * noise(u * 0.17 + 3.0, v * 0.17, s1) + 0.28 * noise(u * 0.4, v * 0.4 + 7.0, s2);
        limit((limit((q - 0.28) * 1.9, 0.0, 1.0) * most + 0.3).floor(), 0.0, (y + a.y) / 0.45) as i64
    };
    m.el(Kind::Slab, "terraces of carpet");
    let mut g = vec![vec![0i64; nx as usize]; ny as usize];
    for j in 0..ny { for i in 0..nx { g[j as usize][i as usize] = high(i, j); } }
    // No step is higher than one can take.
    for _ in 0..12 { for j in 0..ny as usize { for i in 0..nx as usize {
        let mut l = g[j][i];
        for (u, v) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] { let (p, q) = (i as i64 + u, j as i64 + v); if p >= 0 && q >= 0 && p < nx && q < ny { l = l.min(g[q as usize][p as usize] + 2); } }
        g[j][i] = l;
    } } }
    let get = |i: i64, j: i64| if i < 0 || j < 0 || i >= nx || j >= ny { 0 } else { g[j as usize][i as usize] };
    for j in 0..ny { for i in 0..nx {
        let h = get(i, j);
        if h == 0 { continue; }
        let (x, y, z) = (-a.x + i as f64 * k, -a.y + j as f64 * k, h as f64 * step);
        m.quad(Mat::WovenCarpet, p3(x, y, z), p3(x + k, y, z), p3(x + k, y + k, z), p3(x, y + k, z));
        for (u, v, p, q) in [(0, -1, p2(x, y), p2(x + k, y)), (1, 0, p2(x + k, y), p2(x + k, y + k)), (0, 1, p2(x + k, y + k), p2(x, y + k)), (-1, 0, p2(x, y + k), p2(x, y))] {
            let o = get(i + u, j + v);
            if o < h {
                let (n, zo) = (0.018, o as f64 * step);
                m.quad(Mat::WovenCarpet, p3(p.x, p.y, zo), p3(q.x, q.y, zo), p3(q.x, q.y, z - 0.03), p3(p.x, p.y, z - 0.03));
                m.limb(Mat::WovenCarpet, p3(p.x + n * u as f64 * 0.4, p.y + n * v as f64 * 0.4, z - 0.016), p3(q.x + n * u as f64 * 0.4, q.y + n * v as f64 * 0.4, z - 0.016), 0.016, 0.016, 8);
            }
        }
    } }
    for _ in 0..(a.x * a.y / 9.0) as usize + 1 {
        let (i, j) = (rng.below(nx as usize) as i64, rng.below(ny as usize) as i64);
        let (x, y) = (-a.x + (i as f64 + 1.0) * k, -a.y + (j as f64 + 1.0) * k);
        if busy(t, x, y, 0.8) || [(0, 0), (1, 0), (0, 1), (1, 1)].iter().any(|q| get(i + q.0, j + q.1) != get(i, j)) { continue; }
        let z = get(i, j) as f64 * step;
        if rng.chance(0.5) { at(m, x, y, z, 0.0, |m| p::planter(m, 0.9, 0.9, 0.5, Mat::WovenCarpet, rng)); } else { at(m, x, y, z, 0.0, |m| p::green(m, rng.range(1.0, 1.7), rng.below(3), rng)); }
        t.push((p2(x, y), 0.8));
    }
    take(t, -a.x, -a.y + 2.0, a.x, a.y);
}

/// The court of a mall after closing: planters, benches, shutters, and an
/// escalator that stands still and still leads up to a gallery.
pub fn court(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    // Shops along the back, closed.
    let deep = 0.25;
    let n = max((2.0 * a.x / 3.4).floor(), 1.0) as usize;
    let w = 2.0 * a.x / n as f64;
    let up = a.h > 5.2;
    let hs = if up { 2.75 } else { min(a.h - 0.1, 2.9) };
    for i in 0..n {
        let x = -a.x + (i as f64 + 0.5) * w;
        m.el(Kind::Ornament, "closed shop");
        for s in [-1.0, 1.0] { p::pad(m, Mat::Tile, p3(x + s * w / 2.0 - 0.16, a.y - deep - 0.1, 0.0), p3(x + s * w / 2.0 + 0.16, a.y, hs), 0.012, 0.0); }
        let glow = [Mat::BlueLight, Mat::VioletLight, Mat::Lamp, Mat::Blossom][rng.below(4)];
        p::pad(m, Mat::DarkMetal, p3(x - w / 2.0 + 0.16, a.y - deep - 0.14, hs - 0.5), p3(x + w / 2.0 - 0.16, a.y, hs - 0.06), 0.02, 0.0);
        // A sign of bent tube: letters nobody can read.
        let mut u = x - w * 0.24;
        while u < x + w * 0.24 {
            let q: Vec<V3> = (0..4).map(|_| p3(u + rng.range(0.0, 0.13), a.y - deep - 0.17, hs - 0.28 + rng.range(-0.1, 0.1))).collect();
            p::pipe(m, glow, &q, 0.008, 6);
            u += 0.2;
        }
        let g: Vec<Vec<V3>> = (0..=((hs - 0.5) / 0.045) as usize).map(|k| { let (z, y) = (k as f64 * 0.045, a.y - deep + if k % 2 == 0 { 0.0 } else { 0.022 }); vec![p3(x - w / 2.0 + 0.16, y, z), p3(x + w / 2.0 - 0.16, y, z)] }).collect();
        m.grid(Mat::Steel, &g, false, 0);
    }
    take(t, -a.x, a.y - 0.5, a.x, a.y);
    if up {
        // The gallery over the shops, and the way up to it.
        let (z, front) = (3.0, a.y - 2.2);
        m.el(Kind::Slab, "gallery");
        m.cube(Mat::Tile, -a.x, front, z - 0.22, a.x, a.y, z);
        m.cube(Mat::Chrome, -a.x, front - 0.02, z - 0.26, a.x, front, z + 0.02);
        let run = z / 0.577;
        let left = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let x = left * (a.x * 0.45);
        if front - run - 1.0 > -a.y + 0.4 {
            escalator(m, x, front, z, run);
            take(t, x - 0.9, front - run - 1.6, x + 0.9, front);
        }
        for (p, q) in [(-a.x, x - 0.75), (x + 0.75, a.x)] {
            m.el(Kind::Railing, "glass edge");
            m.cube(Mat::Glass, p, front + 0.04, z, q, front + 0.052, z + 0.92);
            p::pipe(m, Mat::Chrome, &[p3(p, front + 0.046, z + 0.94), p3(q, front + 0.046, z + 0.94)], 0.022, 10);
        }
    }
    let tile = [Mat::Tile, Mat::Mosaic, Mat::RedClay, Mat::BlackMarble][rng.below(4)];
    let g = 3.4;
    for i in 0..(2.0 * a.x / g) as i64 { for j in 0..((2.0 * a.y - 2.6) / g) as i64 {
        let (x, y) = (-a.x + g * (i as f64 + 0.5) + rng.range(-0.3, 0.3), -a.y + 1.3 + g * (j as f64 + 0.5));
        if busy(t, x, y, 1.1) { continue; }
        let (w, d) = (rng.range(1.5, 2.4), rng.range(1.1, 1.7));
        match rng.below(4) {
            0 | 1 => at(m, x, y, 0.0, 0.0, |m| p::planter(m, w, d, 0.52, tile, rng)),
            2 => at(m, x, y, 0.0, rng.below(2) as f64 * PI / 2.0, |m| {
                m.el(Kind::Furniture, "bench");
                for s in [-0.75, 0.75] { p::pipe(m, Mat::DarkMetal, &[p3(s, -0.25, 0.02), p3(s, -0.2, 0.42), p3(s, 0.2, 0.42), p3(s, 0.34, 0.84)], 0.02, 8); p::pipe(m, Mat::DarkMetal, &[p3(s, 0.2, 0.42), p3(s, 0.28, 0.02)], 0.02, 8); }
                for k in 0..5 { let y = -0.22 + k as f64 * 0.095; p::pad(m, Mat::Oak, p3(-0.95, y, 0.43), p3(0.95, y + 0.075, 0.46), 0.01, 0.0); }
                for k in 0..3 { let z = 0.56 + k as f64 * 0.1; p::pad(m, Mat::Oak, p3(-0.95, 0.22 + k as f64 * 0.035, z), p3(0.95, 0.25 + k as f64 * 0.035, z + 0.075), 0.01, 0.0); }
            }),
            _ => for k in 0..3 { let e = k as f64 * 2.1; let h = rng.range(0.8, 1.6); at(m, x + 0.5 * cos(e), y + 0.5 * sin(e), 0.0, 0.0, |m| p::green(m, h, k, rng)); },
        }
        t.push((p2(x, y), 1.2));
    } }
}
fn escalator(m: &mut Model, x: f64, y1: f64, z: f64, run: f64) {
    m.el(Kind::Stair, "escalator that stands still");
    let w = 0.5;
    let n = ceil(z / 0.2) as usize;
    let (r, d) = (z / n as f64, run / n as f64);
    let y0 = y1 - run;
    m.cube(Mat::Steel, x - w, y0 - 1.0, 0.0, x + w, y0, 0.012);
    for i in 0..n {
        let (y, h) = (y0 + i as f64 * d, (i + 1) as f64 * r);
        m.cube(Mat::DarkMetal, x - w, y, h - r - 0.12, x + w, y + d, h - 0.012);
        for k in 0..26 { let u = x - w + 0.01 + k as f64 * 0.038; m.cube(Mat::Steel, u, y, h - r, u + 0.02, y + d, h); }
        m.cube(Mat::Citrus, x - w, y - 0.002, h - 0.03, x + w, y + 0.03, h + 0.001);
    }
    for s in [-1.0, 1.0] {
        let q = |y: f64, o: f64| { let u = limit((y - y0) / run, 0.0, 1.0); p3(x + s * (w + 0.06), y, u * z + o) };
        let ys: Vec<f64> = vec![y0 - 0.9, y0, y1, y1 + 0.7];
        let g: Vec<Vec<V3>> = ys.iter().map(|y| vec![q(*y, 0.16), q(*y, 0.9)]).collect();
        m.grid(Mat::Glass, &g, false, 0);
        let g: Vec<Vec<V3>> = ys.iter().map(|y| { let (a, b) = (q(*y, -0.35), q(*y, 0.16)); vec![p3(a.x + s * 0.16, a.y, max(a.z, 0.0)), p3(b.x + s * 0.16, b.y, b.z), b, p3(b.x - s * 0.05, b.y, b.z - 0.1), p3(b.x - s * 0.05, b.y, max(a.z, 0.0))] }).collect();
        m.grid(Mat::Steel, &g, false, 0);
        let mut rail: Vec<V3> = (0..=8).map(|i| { let e = -PI / 2.0 - PI * i as f64 / 8.0; p3(x + s * (w + 0.06), y0 - 0.9 + 0.37 * cos(e), 0.53 + 0.37 * sin(e)) }).collect();
        rail.extend([q(y0, 0.9), q(y1, 0.9)]);
        rail.extend((0..=8).map(|i| { let e = PI / 2.0 - PI * i as f64 / 8.0; p3(x + s * (w + 0.06), y1 + 0.7 + 0.37 * cos(e), z + 0.53 + 0.37 * sin(e)) }));
        p::pipe(m, Mat::Rubber, &rail, 0.034, 10);
    }
}

/// A filling station that somebody built indoors, with its lights on.
pub fn station(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let (w, d, z) = (min(a.x * 1.5, 11.0), min(a.y * 1.15, 6.5), min(a.h - 0.75, 4.2));
    let c = p2(0.0, 0.1 * a.y);
    let hue = [Mat::Coral, Mat::Aqua, Mat::Citrus, Mat::Lime][rng.below(4)];
    m.el(Kind::Roof, "canopy");
    p::pad(m, Mat::ShellWhite, p3(c.x - w / 2.0, c.y - d / 2.0, z), p3(c.x + w / 2.0, c.y + d / 2.0, z + 0.55), 0.05, 0.0);
    for (x0, y0, x1, y1) in [(-w / 2.0 - 0.02, -d / 2.0 - 0.02, w / 2.0 + 0.02, -d / 2.0), (-w / 2.0 - 0.02, d / 2.0, w / 2.0 + 0.02, d / 2.0 + 0.02), (-w / 2.0 - 0.02, -d / 2.0, -w / 2.0, d / 2.0), (w / 2.0, -d / 2.0, w / 2.0 + 0.02, d / 2.0)] {
        m.cube(hue, c.x + x0, c.y + y0, z + 0.18, c.x + x1, c.y + y1, z + 0.4);
        m.cube(Mat::RedLight, c.x + x0, c.y + y0, z + 0.1, c.x + x1, c.y + y1, z + 0.13);
    }
    for i in 0..(w / 2.0) as usize { for j in 0..(d / 2.2) as usize {
        let (x, y) = (c.x - w / 2.0 + 1.0 + i as f64 * 2.0, c.y - d / 2.0 + 1.1 + j as f64 * 2.2);
        m.cube(Mat::Lamp, x - 0.22, y - 0.22, z - 0.03, x + 0.22, y + 0.22, z - 0.004);
        m.cube(Mat::Chrome, x - 0.27, y - 0.27, z - 0.026, x + 0.27, y + 0.27, z);
    } }
    let n = max((w / 4.2).floor(), 1.0) as usize;
    for i in 0..n {
        let x = c.x + (i as f64 - (n as f64 - 1.0) / 2.0) * w / n as f64;
        if busy(t, x, c.y, 0.3) { continue; }
        m.el(Kind::Slab, "island of the pumps");
        p::pad(m, Mat::Concrete, p3(x - 0.55, c.y - 1.7, 0.0), p3(x + 0.55, c.y + 1.7, 0.16), 0.05, 0.0);
        m.el(Kind::Column, "column");
        p::pad(m, Mat::ShellWhite, p3(x - 0.16, c.y - 0.16, 0.16), p3(x + 0.16, c.y + 0.16, z), 0.03, 0.0);
        for s in [-1.0, 1.0] { at(m, x, c.y + s * 0.85, 0.16, PI / 2.0, |m| pump(m, hue, rng)); }
        for s in [-1.0, 1.0] { let hoop: Vec<V3> = (0..=12).map(|k| { let e = PI * k as f64 / 12.0; p3(x + 0.42 * cos(e), c.y + s * 1.95, 0.45 + 0.4 * sin(e)) }).collect(); p::pipe(m, Mat::Citrus, &[&[p3(x + 0.42, c.y + s * 1.95, 0.0)][..], &hoop, &[p3(x - 0.42, c.y + s * 1.95, 0.0)]].concat(), 0.045, 12); }
        take(t, x - 0.8, c.y - 2.1, x + 0.8, c.y + 2.1);
        if rng.chance(0.6) && w / n as f64 > 3.6 { let (k, f) = (p::paint_of(rng), rng.chance(0.4)); at(m, x + 1.75, c.y + rng.range(-0.5, 0.5), 0.0, 0.0, |m| p::car(m, k, f, rng)); take(t, x + 0.8, c.y - 2.3, x + 2.7, c.y + 2.3); }
    }
    if a.y - c.y - d / 2.0 > 0.2 { let l = min(a.x * 1.2, 5.0); at(m, 0.0, a.y - 0.2, 0.0, 0.0, |m| p::lit_shelves(m, l, 2.1, 9, rng)); take(t, -l / 2.0, a.y - 0.5, l / 2.0, a.y); }
}
fn pump(m: &mut Model, hue: Mat, rng: &mut Rng) {
    m.el(Kind::Furniture, "petrol pump");
    p::pad(m, Mat::ShellWhite, p3(-0.36, -0.24, 0.0), p3(0.36, 0.24, 1.5), 0.03, 0.0);
    p::pad(m, hue, p3(-0.4, -0.27, 1.5), p3(0.4, 0.27, 1.78), 0.03, 0.0);
    for s in [-1.0, 1.0] {
        m.cube(Mat::Screen, -0.28, s * 0.243 - 0.003, 1.02, 0.28, s * 0.243 + 0.003, 1.4);
        for r in 0..3 { for k in 0..4 + rng.below(2) { let x = 0.2 - k as f64 * 0.075; m.cube(Mat::GreenLight, x - 0.022, s * 0.247 - 0.002, 1.3 - r as f64 * 0.11, x + 0.022, s * 0.247 + 0.002, 1.365 - r as f64 * 0.11); } }
        m.cube(hue, -0.36, s * 0.241 - 0.003, 0.1, 0.36, s * 0.241 + 0.003, 0.16);
        for (i, c) in [Mat::Screen, Mat::Lime, Mat::RedPaint].into_iter().enumerate() {
            let x = -0.24 + i as f64 * 0.24;
            let y = s * 0.27;
            p::pad(m, c, p3(x - 0.035, y - 0.035, 0.7), p3(x + 0.035, y + 0.035, 0.95), 0.015, 0.0);
            m.limb(Mat::Chrome, p3(x, y, 0.72), p3(x, y + s * 0.03, 0.58), 0.012, 0.01, 8);
            let hose: Vec<V3> = (0..=12).map(|k| { let u = k as f64 / 12.0; p3(x + 0.03 * sin(u * 3.0), y + s * 0.12 * sin(u * PI), 0.95 + 0.5 * u - 1.05 * sin(u * PI) * (1.0 - u * 0.3)) }).collect();
            p::pipe(m, Mat::Rubber, &hose, 0.012, 7);
        }
    }
}

/// Tiled arches one behind the other, standing in dark, shallow water.
pub fn vaults(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let bay = rng.range(2.9, 3.8);
    let (nx, ny) = (max((2.0 * a.x / bay).floor(), 1.0) as usize, max((2.0 * a.y / bay).floor(), 1.0) as usize);
    let (bx, by) = (2.0 * a.x / nx as f64, 2.0 * a.y / ny as f64);
    let top = a.h - 0.03;
    let half = 0.21;
    let rise = min(min(bx, by) / 2.0 - half, top - 1.6);
    let spring = top - rise - 0.04;
    let tile = [Mat::Tile, Mat::PoolTile, Mat::Tile][rng.below(3)];
    // Each point of a bay hangs from the higher of two round barrels.
    m.el(Kind::Vault, "tiled vault");
    let k = 12usize;
    for i in 0..nx { for j in 0..ny {
        let (x0, y0) = (-a.x + i as f64 * bx, -a.y + j as f64 * by);
        let z = |u: f64, v: f64| -> f64 {
            let f = |t: f64, b: f64| { let e = limit((abs(t - 0.5) * b) / (b / 2.0 - half), 0.0, 1.0); root(1.0 - e * e) };
            spring + rise * max(f(u, bx), f(v, by))
        };
        let c = |i: usize, b: f64| -> f64 { let e = i as f64 / k as f64; let s = 0.5 - 0.5 * cos(e * PI); lerp(half / b, 1.0 - half / b, s) };
        let g: Vec<Vec<V3>> = (0..=k).map(|q| (0..=k).map(|p| { let (u, v) = (c(p, bx), c(q, by)); p3(x0 + u * bx, y0 + v * by, z(u, v)) }).collect()).collect();
        // Creases stay sharp along the groins, so every facet has its own face.
        m.grid(tile, &g, false, 0);
    } }
    // Between the bays, the arches themselves.
    for i in 0..=nx { for j in 0..ny {
        let (x, y0) = (-a.x + i as f64 * bx, -a.y + j as f64 * by);
        let (l, r) = (if i == 0 { 0.0 } else { half }, if i == nx { 0.0 } else { half });
        let g: Vec<Vec<V3>> = (0..=16).map(|q| { let e = PI * q as f64 / 16.0; let (y, z) = (y0 + by / 2.0 - (by / 2.0 - half) * cos(e), spring + rise * sin(e)); vec![p3(x - l, y, z), p3(x + r, y, z)] }).collect();
        m.grid(tile, &g, false, 1);
    } }
    for j in 0..=ny { for i in 0..nx {
        let (y, x0) = (-a.y + j as f64 * by, -a.x + i as f64 * bx);
        let (l, r) = (if j == 0 { 0.0 } else { half }, if j == ny { 0.0 } else { half });
        let g: Vec<Vec<V3>> = (0..=16).map(|q| { let e = PI * q as f64 / 16.0; let (x, z) = (x0 + bx / 2.0 - (bx / 2.0 - half) * cos(e), spring + rise * sin(e)); vec![p3(x, y - l, z), p3(x, y + r, z)] }).collect();
        m.grid(tile, &g, false, 1);
    } }
    m.el(Kind::Column, "tiled pier");
    for i in 0..=nx { for j in 0..=ny {
        let (x, y) = (-a.x + i as f64 * bx, -a.y + j as f64 * by);
        // Nothing stands in a doorway: there the arch hangs free.
        if j == 0 && busy(t, x, y, 0.0) { continue; }
        m.cube(tile, max(x - half, -a.x), max(y - half, -a.y), 0.0, min(x + half, a.x), min(y + half, a.y), spring);
        m.cube(Mat::PoolTile, max(x - half - 0.01, -a.x), max(y - half - 0.01, -a.y), 0.0, min(x + half + 0.01, a.x), min(y + half + 0.01, a.y), 0.34);
    } }
    m.el(Kind::Slab, "dark water");
    m.quad(Mat::Pool, p3(-a.x, -a.y + 0.9, 0.14), p3(a.x, -a.y + 0.9, 0.14), p3(a.x, a.y, 0.14), p3(-a.x, a.y, 0.14));
    m.cube(tile, -a.x, -a.y + 0.72, 0.0, a.x, -a.y + 0.9, 0.17);
    for i in 0..nx { for j in 0..ny { if rng.chance(0.3) {
        // Light comes from under the water, here and there.
        let (x, y) = (-a.x + (i as f64 + 0.5) * bx, -a.y + (j as f64 + 0.5) * by);
        if y > -a.y + 1.2 { m.el(Kind::Ornament, "lamp under water"); m.drum(Mat::Chrome, x, y, 0.17, 0.0, 0.03, 22); m.drum(if rng.chance(0.7) { Mat::Lamp } else { Mat::BlueLight }, x, y, 0.14, 0.03, 0.036, 22); }
    } } }
    take(t, -a.x, -a.y + 0.9, a.x, a.y);
}

/// Soft steps in patchwork, up to a pool of balls with a slide in its midst.
pub fn patchwork(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let hues = [Mat::Citrus, Mat::Coral, Mat::Lagoon, Mat::Lime, Mat::Violet, Mat::ShellWhite];
    let tiers = limit(((2.0 * a.y - 3.6) / 0.62).floor(), 2.0, 4.0) as usize;
    let (step, front) = (0.24, a.y - min(a.y * 1.15, 4.6));
    let s = rng.next();
    for i in 0..tiers {
        m.el(Kind::Stair, "soft step");
        let y = front - (tiers - i) as f64 * 0.62;
        let n = (2.0 * a.x / 0.62) as usize;
        for k in 0..n {
            let x = -a.x + k as f64 * 2.0 * a.x / n as f64;
            let c = hues[(noise(k as f64 * 3.1, i as f64 * 5.3 + 0.4, s) * 5.99) as usize];
            p::pad(m, c, p3(x + 0.004, y, 0.0), p3(x + 2.0 * a.x / n as f64 - 0.004, y + 0.63, (i + 1) as f64 * step), 0.05, 0.012);
        }
    }
    let z = tiers as f64 * step;
    m.el(Kind::Furniture, "pool of balls");
    for k in 0..(2.0 * a.x / 0.45) as usize {
        let x = -a.x + k as f64 * 0.45;
        p::pad(m, hues[(k + 2) % 6], p3(x + 0.004, front, 0.0), p3(min(x + 0.446, a.x), front + 0.36, z + 0.34), 0.08, 0.012);
    }
    let y0 = front + 0.36;
    // The slide in the middle: a pyramid with steps on one side.
    let (cy, r, h) = ((y0 + a.y) / 2.0, min((a.y - y0) / 2.0 - 0.3, 1.7), min(a.h - 1.9, 2.3));
    let k = Mat::Coral;
    for i in 0..4 {
        let e = PI / 4.0 + i as f64 * PI / 2.0;
        let q = |a0: f64, r: f64, z: f64| p3(r * cos(a0) * 1.414, cy + r * sin(a0) * 1.414, z);
        m.quad(k, q(e, r, 0.0), q(e + PI / 2.0, r, 0.0), q(e + PI / 2.0, 0.34, h), q(e, 0.34, h));
    }
    p::pad(m, Mat::Citrus, p3(-0.36, cy - 0.36, h - 0.02), p3(0.36, cy + 0.36, h + 0.06), 0.03, 0.0);
    for i in 0..(h / 0.24) as usize {
        let u = i as f64 * 0.24 / h;
        let x = -lerp(r, 0.34, u);
        p::pad(m, Mat::Citrus, p3(x - 0.1, cy - 0.3, i as f64 * 0.24), p3(x + 0.2, cy + 0.3, i as f64 * 0.24 + 0.2), 0.03, 0.0);
    }
    let area = 2.0 * a.x * (a.y - y0);
    let n = limit(area * 58.0, 60.0, 2600.0) as usize;
    let side = root(area / n as f64);
    let (ix, iy) = ((2.0 * a.x / side) as usize, ((a.y - y0) / side) as usize);
    m.cube(Mat::Lagoon, -a.x, y0, 0.0, a.x, a.y, z + 0.02);
    for i in 0..ix { for j in 0..iy {
        let (x, y) = (-a.x + (i as f64 + 0.5 + rng.range(-0.3, 0.3)) * side, y0 + (j as f64 + 0.5 + rng.range(-0.3, 0.3)) * side);
        if max(abs(x), abs(y - cy)) < lerp(r, 0.34, z / h) - 0.05 { continue; }
        p::orb(m, hues[rng.below(6)], p3(x, y, z + 0.05 + rng.unit() * 0.07), p3(0.062, 0.062, 0.062), 7);
    } }
    // Rings on the wall behind.
    for _ in 0..(a.x * 4.0) as usize {
        let (x, q, r) = (rng.range(-0.95, 0.95) * a.x, z + rng.range(0.7, max(a.h - z - 0.6, 0.8)), rng.range(0.16, 0.42));
        m.el(Kind::Ornament, "ring on the wall");
        let g: Vec<Vec<V3>> = [r * 0.66, r].iter().map(|r| (0..=30).map(|i| { let e = i as f64 / 30.0 * TAU; p3(x + r * cos(e), a.y - 0.012 - rng_step(x), q + r * sin(e)) }).collect()).collect();
        m.grid(hues[rng.below(6)], &g, true, 1);
    }
    take(t, -a.x, front - tiers as f64 * 0.62, a.x, a.y);
}
fn rng_step(x: f64) -> f64 {
    0.02 * noise(x * 9.0, 0.5, 3)
}
