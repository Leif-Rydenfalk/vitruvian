//! The insides of a machine large enough to live in.
//!
//! Everything here is clad: a `Skin` says where a point (along, up, out) of a
//! surface lies in the room, whether that surface is straight, slanted or
//! round, and `clad` divides it again and again into plates, louvres,
//! hatches, screens and runs of pipe. The same rules therefore serve walls,
//! ceilings, columns and engines, and no two places come out the same.

use crate::kit::*;
use crate::math::*;
use crate::memory::{At, Taken};
use crate::model::*;
use crate::pieces::{self as p, at, orb, pad, pipe};
use crate::slides::abs;

pub type Skin<'a> = &'a dyn Fn(f64, f64, f64) -> V3;

/// The metals and lights one part of the ship was built with.
#[derive(Clone, Copy)]
pub struct Yard {
    pub shell: Mat,
    pub under: Mat,
    pub trim: Mat,
    pub mark: Mat,
    pub glow: Mat,
}
pub fn yard(rng: &mut Rng) -> Yard {
    let k = [0, 0, 1, 2, 3, 4][rng.below(6)];
    Yard {
        shell: [Mat::ShellWhite, Mat::Steel, Mat::DarkMetal, Mat::Ceramic, Mat::SandPaint][k],
        under: [Mat::DarkMetal, Mat::Screen, Mat::Screen, Mat::DarkMetal, Mat::DarkMetal][k],
        trim: [Mat::Steel, Mat::DarkMetal, Mat::Bronze, Mat::Bronze, Mat::Steel][k],
        mark: [Mat::Coral, Mat::Citrus, Mat::Citrus, Mat::Lagoon, Mat::RedPaint][rng.below(5)],
        glow: [Mat::BlueLight, Mat::BlueLight, Mat::AmberLight, Mat::VioletLight, Mat::Lamp][rng.below(5)],
    }
}

/// A plate with bevelled edges that stands `t` out from the skin.
pub fn plate(m: &mut Model, mat: Mat, s: Skin, u0: f64, u1: f64, v0: f64, v1: f64, d: f64, t: f64) {
    let b = min(min(t * 0.7, 0.012), min(u1 - u0, v1 - v0) * 0.3);
    // Long plates follow a round skin in several pieces.
    let n = limit(ceil((u1 - u0) / 0.5), 1.0, 60.0) as usize;
    let foot: Vec<(V3, V3)> = (0..=n).map(|i| { let u = lerp(u0, u1, i as f64 / n as f64); (s(u, v0, d), s(u, v1, d)) }).collect();
    let top: Vec<(V3, V3)> = (0..=n).map(|i| { let u = lerp(u0 + b, u1 - b, i as f64 / n as f64); (s(u, v0 + b, d + t), s(u, v1 - b, d + t)) }).collect();
    for i in 0..n {
        m.quad(mat, top[i].0, top[i + 1].0, top[i + 1].1, top[i].1);
        m.quad(mat, foot[i].0, foot[i + 1].0, top[i + 1].0, top[i].0);
        m.quad(mat, top[i].1, top[i + 1].1, foot[i + 1].1, foot[i].1);
    }
    m.quad(mat, foot[0].0, top[0].0, top[0].1, foot[0].1);
    m.quad(mat, top[n].0, foot[n].0, foot[n].1, top[n].1);
}
fn bolts(m: &mut Model, mat: Mat, s: Skin, u0: f64, u1: f64, v0: f64, v1: f64, d: f64) {
    let e = 0.028;
    for (u, v) in [(u0 + e, v0 + e), (u1 - e, v0 + e), (u1 - e, v1 - e), (u0 + e, v1 - e)] {
        m.limb(mat, s(u, v, d), s(u, v, d + 0.006), 0.0095, 0.0075, 6);
        m.limb(mat, s(u, v, d + 0.006), s(u, v, d + 0.0061), 0.0075, 0.0, 6);
    }
}

/// Lays a field of the skin out in plates. `deep` is how far it may stand out.
pub fn clad(m: &mut Model, y: &Yard, s: Skin, u0: f64, u1: f64, v0: f64, v1: f64, fine: f64, rng: &mut Rng) {
    let (w, h) = (u1 - u0, v1 - v0);
    if w < 0.03 || h < 0.03 { return; }
    let long = max(w, h);
    if long > fine * rng.range(1.0, 2.3) && long > 0.24 {
        let k = [0.5, 0.36, 0.64, 0.28, 0.72][rng.below(5)];
        if w / h > rng.range(0.7, 1.4) {
            let c = u0 + w * k;
            clad(m, y, s, u0, c, v0, v1, fine, rng);
            clad(m, y, s, c, u1, v0, v1, fine, rng);
        } else {
            let c = v0 + h * k;
            clad(m, y, s, u0, u1, v0, c, fine, rng);
            clad(m, y, s, u0, u1, c, v1, fine, rng);
        }
        return;
    }
    let g = 0.007;
    let (a, b, c, d) = (u0 + g, u1 - g, v0 + g, v1 - g);
    let old = m.tint;
    m.tint = rng.range(-26.0, 14.0) as i8;
    let calm = fine > 0.5;
    let t = [0.014, 0.022, 0.034, 0.05][rng.below(4)];
    match if min(w, h) < 0.13 { 20 } else if calm { [0, 4, 5, 9, 17, 18, 19, 17, 18, 19, 17, 18, 19, 17][rng.below(14)] } else { rng.below(20) } {
        0 | 1 => {
            // Louvres in a frame, dark behind.
            plate(m, y.trim, s, a, b, c, d, 0.0, 0.012);
            let n = max(((h - 0.06) / 0.034).floor(), 1.0) as usize;
            for i in 0..n {
                let v = c + 0.025 + i as f64 * (d - c - 0.05) / n as f64;
                m.quad(y.under, s(a + 0.025, v, 0.013), s(b - 0.025, v, 0.013), s(b - 0.025, v + 0.012, 0.014), s(a + 0.025, v + 0.012, 0.014));
                m.quad(y.shell, s(a + 0.025, v + 0.012, 0.014), s(b - 0.025, v + 0.012, 0.014), s(b - 0.025, v + 0.024, 0.036), s(a + 0.025, v + 0.024, 0.036));
            }
        }
        2 | 3 => {
            // Pipes and cables in a trench.
            m.quad(y.under, s(a, c, 0.002), s(b, c, 0.002), s(b, d, 0.002), s(a, d, 0.002));
            let flat = w > h;
            let side = if flat { h } else { w };
            let mut q = 0.035;
            while q < side - 0.03 {
                let r = [0.008, 0.013, 0.02, 0.028][rng.below(4)];
                let k = [y.trim, Mat::Bronze, Mat::Rubber, y.mark, Mat::Chrome][rng.below(5)];
                let n = limit(ceil(long / 0.3), 1.0, 20.0) as usize;
                let pt = |i: usize| { let e = i as f64 / n as f64; if flat { s(lerp(u0, u1, e), c + q, 0.032) } else { s(a + q, lerp(v0, v1, e), 0.032) } };
                for i in 0..n { m.limb(k, pt(i), pt(i + 1), r, r, 8); }
                if rng.chance(0.4) { let e = 0.2 + 0.6 * rng.unit(); let (p, o) = if flat { (s(u0 + w * e, c + q, 0.032), s(u0 + w * e + 0.03, c + q, 0.032)) } else { (s(a + q, v0 + h * e, 0.032), s(a + q, v0 + h * e + 0.03, 0.032)) }; m.limb(y.trim, p, o, r + 0.007, r + 0.007, 10); }
                q += r * 2.0 + 0.022;
            }
        }
        4 | 5 => {
            // A hatch with a sunk handle.
            plate(m, y.under, s, a, b, c, d, 0.0, 0.01);
            plate(m, y.shell, s, a + 0.018, b - 0.018, c + 0.018, d - 0.018, 0.01, 0.024);
            bolts(m, y.trim, s, a + 0.018, b - 0.018, c + 0.018, d - 0.018, 0.034);
            let (u, v) = ((a + b) / 2.0, lerp(c, d, 0.62));
            let l = min(w * 0.2, 0.09);
            plate(m, y.under, s, u - l, u + l, v - 0.022, v + 0.022, 0.034, 0.003);
            pipe(m, y.trim, &[s(u - l * 0.8, v, 0.036), s(u - l * 0.8, v, 0.056), s(u + l * 0.8, v, 0.056), s(u + l * 0.8, v, 0.036)], 0.006, 6);
            if h > 0.3 { plate(m, y.mark, s, a + 0.018, b - 0.018, c + 0.04, c + 0.062, 0.0325, 0.003); }
        }
        6 | 7 => {
            // A screen with lines of writing and a graph.
            plate(m, y.under, s, a, b, c, d, 0.0, 0.03);
            let e = min(w, h) * 0.09 + 0.008;
            let k = [Mat::BlueLight, y.glow, Mat::GreenLight][rng.below(3)];
            m.quad(Mat::Screen, s(a + e, c + e, 0.031), s(b - e, c + e, 0.031), s(b - e, d - e, 0.031), s(a + e, d - e, 0.031));
            let (x0, x1, y0, y1) = (a + e * 1.6, b - e * 1.6, c + e * 1.6, d - e * 1.6);
            let rows = max(((y1 - y0) / 0.026).floor(), 1.0) as usize;
            let graph = rng.chance(0.5) && rows > 5;
            for i in 0..rows {
                let v = y1 - 0.01 - i as f64 * 0.026;
                if graph && i > rows / 2 { break; }
                let mut u = x0;
                while u < x1 - 0.02 { let l = min(rng.range(0.012, 0.08), x1 - u); if rng.chance(0.76) { m.quad(k, s(u, v - 0.009, 0.0325), s(u + l, v - 0.009, 0.0325), s(u + l, v, 0.0325), s(u, v, 0.0325)); } u += l + 0.011; }
            }
            if graph {
                let n = max((x1 - x0) / 0.02, 3.0) as usize;
                let seed = rng.next();
                for i in 0..n { let u = lerp(x0, x1, i as f64 / n as f64); let z = (y1 - y0) * 0.42 * noise(i as f64 * 0.3, 0.5, seed); m.quad(if i % 9 == 4 { y.mark } else { k }, s(u, y0, 0.0325), s(u + 0.012, y0, 0.0325), s(u + 0.012, y0 + z, 0.0325), s(u, y0 + z, 0.0325)); }
            }
        }
        8 => {
            // Switches in rows, each with its lamp.
            plate(m, y.under, s, a, b, c, d, 0.0, 0.02);
            let (nu, nv) = (((w - 0.04) / 0.052) as usize, ((h - 0.04) / 0.06) as usize);
            for i in 0..nu { for j in 0..nv {
                let (u, v) = (a + 0.03 + i as f64 * 0.052, c + 0.03 + j as f64 * 0.06);
                let k = [y.trim, y.shell, y.mark][rng.below(3)];
                if rng.chance(0.5) { plate(m, k, s, u, u + 0.03, v, v + 0.03, 0.02, 0.012); } else { m.limb(k, s(u + 0.015, v + 0.015, 0.02), s(u + 0.015, v + 0.015, 0.04), 0.013, 0.01, 9); m.limb(k, s(u + 0.015, v + 0.015, 0.04), s(u + 0.015, v + 0.015, 0.0401), 0.01, 0.0, 9); }
                let q = [Mat::GreenLight, Mat::RedLight, Mat::AmberLight, y.under, y.under][rng.below(5)];
                m.quad(q, s(u + 0.009, v + 0.038, 0.0215), s(u + 0.021, v + 0.038, 0.0215), s(u + 0.021, v + 0.044, 0.0215), s(u + 0.009, v + 0.044, 0.0215));
            } }
        }
        9 => {
            // A slot of light.
            plate(m, y.shell, s, a, b, c, d, 0.0, t);
            let q = if w > h { [a + w * 0.1, b - w * 0.1, (c + d) / 2.0 - 0.012, (c + d) / 2.0 + 0.012] } else { [(a + b) / 2.0 - 0.012, (a + b) / 2.0 + 0.012, c + h * 0.1, d - h * 0.1] };
            plate(m, y.glow, s, q[0], q[1], q[2], q[3], t, 0.004);
        }
        10 => {
            // Slanting stripes of warning.
            plate(m, Mat::Screen, s, a, b, c, d, 0.0, t);
            let n = ((w + h) / 0.09) as usize;
            let z = min(h, 0.11);
            for i in 0..n {
                let u = a + i as f64 * 0.09;
                let f = |u: f64, v: f64| s(limit(u, a + 0.012, b - 0.012), v, t + 0.001);
                if u < b - 0.05 { m.quad(y.mark, f(u, c + 0.012), f(u + 0.045, c + 0.012), f(u + 0.045 + z * 0.6, c + z - 0.012), f(u + z * 0.6, c + z - 0.012)); }
            }
        }
        11 | 12 => {
            // Cushioned lining, buttoned down.
            let (nu, nv) = (max((w / 0.26 + 0.3).floor(), 1.0) as usize, max((h / 0.26 + 0.3).floor(), 1.0) as usize);
            let k = [Mat::Boucle, Mat::Leather, Mat::CharcoalVelvet, Mat::Linen][(m.tint as i32 + 60) as usize % 4];
            for i in 0..nu { for j in 0..nv {
                let (x0, x1) = (lerp(a, b, i as f64 / nu as f64), lerp(a, b, (i + 1) as f64 / nu as f64));
                let (z0, z1) = (lerp(c, d, j as f64 / nv as f64), lerp(c, d, (j + 1) as f64 / nv as f64));
                let g: Vec<Vec<V3>> = (0..=6).map(|q| (0..=6).map(|r| { let (e, f) = (r as f64 / 6.0, q as f64 / 6.0); s(lerp(x0, x1, e), lerp(z0, z1, f), 0.004 + 0.045 * pow(sin(e * PI) * sin(f * PI), 0.42)) }).collect()).collect();
                m.grid(k, &g, false, 1);
            } }
        }
        20 => plate(m, if rng.chance(0.2) { y.trim } else { y.shell }, s, a, b, c, d, 0.0, t),
        _ => {
            // Plain plate, sometimes with a second one riding on it.
            let k = if rng.chance(if calm { 0.0 } else { 0.05 }) { y.mark } else if rng.chance(if calm { 0.05 } else { 0.2 }) { y.trim } else { y.shell };
            plate(m, k, s, a, b, c, d, 0.0, t);
            if min(w, h) > 0.17 { bolts(m, y.trim, s, a, b, c, d, t); }
            if min(w, h) > 0.24 && rng.chance(0.6) {
                let (e, f) = (w * rng.range(0.14, 0.3), h * rng.range(0.14, 0.3));
                plate(m, if rng.chance(0.5) { y.shell } else { y.trim }, s, a + e, b - e, c + f, d - f, t, 0.012);
            }
            if h > 0.2 && w > 0.2 { for i in 0..3 + rng.below(6) { let u = a + 0.05 + i as f64 * 0.013; if u < b - 0.05 { m.quad(y.under, s(u, d - 0.05, t + 0.0008), s(u + 0.006, d - 0.05, t + 0.0008), s(u + 0.006, d - 0.035, t + 0.0008), s(u, d - 0.035, t + 0.0008)); } } }
        }
    }
    m.tint = old;
}
fn pow(x: f64, n: f64) -> f64 { if x <= 0.0 { 0.0 } else { x.powf(n) } }

/// The section of a wall: out from the masonry and up. It leans in at the
/// foot, falls back at the height of the hands and comes over one's head.
fn section(h: f64, sort: usize) -> Vec<V2> {
    match sort % 3 {
        0 => vec![p2(0.62, 0.0), p2(0.62, 0.12), p2(0.36, 0.86), p2(0.3, 1.0), p2(0.16, 1.12), p2(0.13, h * 0.66), p2(0.62, h - 0.3), p2(1.0, h - 0.16), p2(1.0, h - 0.04)],
        1 => vec![p2(0.3, 0.0), p2(0.3, 0.2), p2(0.14, 0.34), p2(0.14, h * 0.55), p2(0.26, h * 0.72), p2(0.62, h * 0.88), p2(1.15, h - 0.1), p2(1.15, h - 0.04)],
        _ => {
            // Nearly a tube.
            let n = 11;
            (0..=n).map(|i| { let e = -0.5 + 1.92 * i as f64 / n as f64; p2(limit(0.95 - 0.86 * cos(e * 0.92), 0.06, 2.0), h * limit((sin(e * 0.86) + 0.43) / 1.4, 0.0, 0.985)) }).collect()
        }
    }
}

/// Frames, cladding and light round a whole room, with a gate where the door
/// is. Returns how far the lining stands into the room at the floor.
pub fn lining(m: &mut Model, a: &At, y: &Yard, sort: usize, rng: &mut Rng) -> f64 {
    let sec = section(a.h, sort);
    let foot = sec[0].x;
    let mut run = vec![0.0];
    for i in 1..sec.len() { run.push(run[i - 1] + dist2(sec[i], sec[i - 1])); }
    let all = run[run.len() - 1];
    let on = |v: f64, o: f64| -> V2 {
        let mut i = 1;
        while i < sec.len() - 1 && run[i] < v { i += 1; }
        let (p, q) = (sec[i - 1], sec[i]);
        let t = (v - run[i - 1]) / (run[i] - run[i - 1]);
        let l = dist2(p, q);
        p2(lerp(p.x, q.x, t) + o * (q.y - p.y) / l, lerp(p.y, q.y, t) - o * (q.x - p.x) / l)
    };
    let bay = rng.range(1.7, 2.6);
    // A ship is built of a few kinds of bay, set by turns, not of accidents.
    let kinds = [rng.next(), rng.next(), rng.next()];
    let turns: Vec<usize> = [vec![0, 1], vec![0, 0, 1], vec![0, 1, 0, 2], vec![0, 1, 2, 1]][rng.below(4)].clone();
    // Each wall: where it starts, which way it runs, which way is in.
    for (o, d, n, l, door) in [
        (p2(-a.x, a.y), p2(1.0, 0.0), p2(0.0, -1.0), 2.0 * a.x, false),
        (p2(a.x, a.y), p2(0.0, -1.0), p2(-1.0, 0.0), 2.0 * a.y, false),
        (p2(-a.x, -a.y), p2(0.0, 1.0), p2(1.0, 0.0), 2.0 * a.y, false),
        (p2(a.x, -a.y), p2(-1.0, 0.0), p2(0.0, 1.0), 2.0 * a.x, true),
    ] {
        // Corners are mitred: what stands out is shortened at both ends.
        let s = move |u: f64, v: f64, t: f64| -> V3 { let q = on(v, t); let u = limit(u, min(q.x, l / 2.0), max(l - q.x, l / 2.0)); p3(o.x + d.x * u + n.x * q.x, o.y + d.y * u + n.y * q.x, q.y) };
        let spans: Vec<(f64, f64)> = if door { vec![(0.0, l / 2.0 - 1.25), (l / 2.0 + 1.25, l)] } else { vec![(0.0, l)] };
        for (u0, u1) in spans {
            let n = max(((u1 - u0) / bay + 0.4).floor(), 1.0) as usize;
            let w = (u1 - u0) / n as f64;
            for i in 0..n {
                let (b0, b1) = (u0 + w * i as f64 + 0.09, u0 + w * (i + 1) as f64 - 0.09);
                m.el(Kind::Wall, "clad wall");
                for j in 1..sec.len() {
                    let (v0, v1) = (run[j - 1], run[j]);
                    // The dark ground everything is fixed to.
                    let k = max(ceil(w / 1.0), 1.0) as usize;
                    for q in 0..k { let (x0, x1) = (lerp(b0 - 0.09, b1 + 0.09, q as f64 / k as f64), lerp(b0 - 0.09, b1 + 0.09, (q + 1) as f64 / k as f64)); m.quad(y.under, s(x0, v0, -0.004), s(x1, v0, -0.004), s(x1, v1, -0.004), s(x0, v1, -0.004)); }
                    if v1 - v0 > 0.07 {
                        let z = (sec[j - 1].y + sec[j].y) / 2.0;
                        let fine = if z > 0.75 && z < 1.75 { 0.4 } else { 0.85 };
                        let mut own = Rng::new(kinds[turns[i % turns.len()]] ^ (j as u64 * 977));
                        clad(m, y, &s, b0, b1, v0 + 0.01, v1 - 0.01, fine, &mut own);
                    }
                }
                // Light hidden in the fold over one's head, and along the floor.
                let v = all - 0.3;
                m.el(Kind::Ornament, "line of light");
                plate(m, Mat::Lamp, &s, b0 + 0.05, b1 - 0.05, v, v + 0.035, 0.03, 0.016);
                plate(m, y.glow, &s, b0, b1, 0.03, 0.045, 0.02, 0.008);
            }
            // Ribs between the bays, thick at the foot.
            m.el(Kind::Column, "rib");
            for i in 0..=n {
                let u = limit(u0 + w * i as f64, u0 + 0.08, u1 - 0.08);
                for j in 1..sec.len() {
                    let (t0, t1) = (0.12 + 0.08 * (1.0 - run[j - 1] / all), 0.12 + 0.08 * (1.0 - run[j] / all));
                    for (e, f, t, k) in [(0.085, 0.0, 0.0, y.trim), (0.05, 0.0, 0.028, y.shell)] {
                        let q = |u: f64, v: f64, o: f64| s(u, v, o);
                        let (a0, a1) = (t0 + t - f, t1 + t - f);
                        m.quad(k, q(u - e, run[j - 1], a0), q(u + e, run[j - 1], a0), q(u + e, run[j], a1), q(u - e, run[j], a1));
                        m.quad(k, q(u - e - 0.03, run[j - 1], 0.0), q(u - e, run[j - 1], a0), q(u - e, run[j], a1), q(u - e - 0.03, run[j], 0.0));
                        m.quad(k, q(u + e, run[j - 1], a0), q(u + e + 0.03, run[j - 1], 0.0), q(u + e + 0.03, run[j], 0.0), q(u + e, run[j], a1));
                    }
                }
                let mut v = 0.25; while v < all - 0.3 { let t = 0.148 + 0.08 * (1.0 - v / all); m.limb(y.under, s(u, v, t), s(u, v, t + 0.012), 0.017, 0.014, 6); m.limb(y.under, s(u, v, t + 0.012), s(u, v, t + 0.0121), 0.014, 0.0, 6); v += 0.31; }
            }
        }
    }
    gate(m, a, y, sec[sec.len() - 2].x, rng);
    overhead(m, a, y, sec[sec.len() - 1].x, rng);
    deck(m, a, y, foot, rng);
    foot
}

/// The frame of the door: eight-sided, thick, with its own lamps.
fn gate(m: &mut Model, a: &At, y: &Yard, deep: f64, rng: &mut Rng) {
    m.el(Kind::Door, "gate");
    let h = min(a.h - 0.2, 2.75);
    let shape = |w: f64, h: f64, c: f64| vec![p2(-w, 0.0), p2(-w, h - c), p2(-w + c, h), p2(w - c, h), p2(w, h - c), p2(w, 0.0)];
    let y0 = -a.y + 0.02;
    for (k, w0, w1, c0, c1, z, d) in [(y.under, 1.28, 1.0, 0.62, 0.5, 0.0, deep * 0.55), (y.shell, 1.22, 1.06, 0.6, 0.52, 0.02, deep * 0.55 + 0.05), (y.mark, 1.1, 1.075, 0.535, 0.525, 0.0, deep * 0.55 + 0.055)] {
        let (o, i) = (shape(w0, h + (w0 - 1.0), c0), shape(w1, h - 0.24 + (w1 - 1.0), c1));
        for j in 0..5 {
            let q = |p: V2, t: f64| p3(p.x, y0 + t, p.y);
            m.quad(k, q(o[j], d), q(o[j + 1], d), q(i[j + 1], d), q(i[j], d));
            m.quad(k, q(i[j], d), q(i[j + 1], d), q(i[j + 1], z), q(i[j], z));
            m.quad(k, q(o[j], z), q(o[j + 1], z), q(o[j + 1], d), q(o[j], d));
        }
    }
    let d = y0 + deep * 0.55 + 0.06;
    for s in [-1.0, 1.0] {
        m.bar(y.glow, p3(s * 1.16, d, 0.3), p3(s * 1.16, d, h - 0.72), 0.018, 0.012);
        for i in 0..5 { let z = 0.35 + i as f64 * 0.35; m.limb(y.trim, p3(s * 1.19, d - 0.02, z), p3(s * 1.19, d + 0.012, z), 0.014, 0.012, 6); }
        // A bellows of rubber in the reveal.
        for i in 0..5 { m.bar(Mat::Rubber, p3(s * 1.0, y0 + 0.05 + i as f64 * 0.05, 0.0), p3(s * 1.0, y0 + 0.05 + i as f64 * 0.05, h - 0.78), 0.024, 0.024); }
    }
    m.cube(Mat::AmberLight, -0.22, d - 0.02, h - 0.04, 0.22, d + 0.004, h + 0.03);
    let s = |u: f64, v: f64, o: f64| p3(-u, y0 + deep * 0.55 + 0.05 + o, v);
    if a.h - h > 0.4 { clad(m, y, &s, -1.2, 1.2, h + 0.3, a.h - 0.05, 0.5, rng); }
}

/// What runs under the ceiling: beams, a duct, trays of cable and lamps.
fn overhead(m: &mut Model, a: &At, y: &Yard, in_: f64, rng: &mut Rng) {
    let (x, d) = (a.x - in_ + 0.12, a.y - in_ + 0.12);
    if x < 0.3 || d < 0.3 { return; }
    m.el(Kind::Roof, "clad ceiling");
    let s = |u: f64, v: f64, o: f64| p3(-u, v, a.h - 0.05 - o);
    m.quad(y.under, s(-x, -d, 0.0), s(x, -d, 0.0), s(x, d, 0.0), s(-x, d, 0.0));
    let n = max((2.0 * x / 2.1 + 0.4).floor(), 1.0) as usize;
    let w = 2.0 * x / n as f64;
    let mid = 0.62;
    for i in 0..n {
        let (u0, u1) = (-x + w * i as f64 + 0.1, -x + w * (i + 1) as f64 - 0.1);
        for (v0, v1) in [(-d, -mid), (mid, d)] {
            let mut v = v0;
            while v < v1 - 0.1 {
                let e = min(v + 1.9, v1);
                let e = if v1 - e < 0.6 { v1 } else { e };
                if (i & 1) == (((v * 0.6) as i64 & 1) as usize) && u1 - u0 > 0.7 && e - v > 0.7 {
                    // A lamp behind a grid.
                    plate(m, y.shell, &s, u0, u1, v + 0.02, e - 0.02, 0.0, 0.05);
                    let (p0, p1, q0, q1) = (u0 + 0.14, u1 - 0.14, v + 0.16, e - 0.16);
                    m.quad(Mat::Lamp, s(p0, q0 + (q1 - q0) * 0.32, 0.054), s(p1, q0 + (q1 - q0) * 0.32, 0.054), s(p1, q1 - (q1 - q0) * 0.32, 0.054), s(p0, q1 - (q1 - q0) * 0.32, 0.054));
                    let k = ((p1 - p0) / 0.09) as usize;
                    for j in 0..=k { let u = lerp(p0, p1, j as f64 / k as f64); m.bar(y.trim, s(u, q0, 0.07), s(u, q1, 0.07), 0.01, 0.03); }
                } else {
                    clad(m, y, &s, u0, u1, v, e, 0.7, rng);
                }
                v = e;
            }
        }
        m.el(Kind::Beam, "beam under the ceiling");
        let u = -x + w * i as f64;
        for (e, o, k) in [(0.09, 0.16, y.trim), (0.045, 0.19, y.shell)] { m.hexa(k, [s(u - e - 0.03, -d, 0.0), s(u + e + 0.03, -d, 0.0), s(u + e + 0.03, d, 0.0), s(u - e - 0.03, d, 0.0), s(u - e, -d, o), s(u + e, -d, o), s(u + e, d, o), s(u - e, d, o)]); }
        m.el(Kind::Roof, "clad ceiling");
    }
    // Along the middle: a round duct with collars, and cables in slings.
    m.el(Kind::Ornament, "ducts and cables");
    let r = 0.17;
    let z = a.h - 0.05 - 0.24;
    m.limb(y.shell, p3(-x, 0.2, z), p3(x, 0.2, z), r, r, 24);
    let mut u = -x + 0.2; while u < x { m.limb(y.trim, p3(u, 0.2, z), p3(u + 0.05, 0.2, z), r + 0.014, r + 0.014, 24); u += 0.92; }
    let k = 5 + rng.below(5);
    for i in 0..k {
        let (v, r, c) = (-0.08 - 0.055 * i as f64, rng.range(0.009, 0.022), [Mat::Rubber, y.mark, Mat::Bronze, Mat::Screen][rng.below(4)]);
        let drop = rng.range(0.03, 0.1);
        let seg = max((2.0 * x / 1.5).floor(), 1.0) as usize;
        let mut last: Option<V3> = None;
        for j in 0..seg { for e in 0..=6 { let t = e as f64 / 6.0; let q = p3(-x + 2.0 * x * (j as f64 + t) / seg as f64, v, z + 0.1 - drop * 4.0 * t * (1.0 - t)); if let Some(o) = last { m.limb(c, o, q, r, r, 6); } last = Some(q); } }
    }
}

/// The floor: plates with a tread, a grating along the walls with light under
/// it, and the way from the door marked out.
fn deck(m: &mut Model, a: &At, y: &Yard, foot: f64, rng: &mut Rng) {
    m.el(Kind::Slab, "deck");
    let (x, d) = (a.x - foot, a.y - foot);
    let g = 0.34;
    let s = |u: f64, v: f64, o: f64| p3(u, v, o);
    m.quad(y.under, p3(-a.x, -a.y, 0.002), p3(a.x, -a.y, 0.002), p3(a.x, a.y, 0.002), p3(-a.x, a.y, 0.002));
    let (nx, ny) = (max((2.0 * (x - g) / 1.25 + 0.5).floor(), 1.0) as usize, max((2.0 * (d - g) / 1.25 + 0.5).floor(), 1.0) as usize);
    let (w, l) = (2.0 * (x - g) / nx as f64, 2.0 * (d - g) / ny as f64);
    for i in 0..nx { for j in 0..ny {
        let (u, v) = (-x + g + i as f64 * w, -d + g + j as f64 * l);
        m.tint = rng.range(-40.0, 10.0) as i8;
        plate(m, if (i + j) % 5 == 0 { y.trim } else { Mat::DarkMetal }, &s, u + 0.006, u + w - 0.006, v + 0.006, v + l - 0.006, 0.002, 0.012);
        for (e, f) in [(0.05, 0.05), (w - 0.05, 0.05), (w - 0.05, l - 0.05), (0.05, l - 0.05)] { m.limb(Mat::Chrome, p3(u + e, v + f, 0.013), p3(u + e, v + f, 0.0165), 0.012, 0.009, 7); m.limb(Mat::Chrome, p3(u + e, v + f, 0.0165), p3(u + e, v + f, 0.0166), 0.009, 0.0, 7); }
        if (i + 2 * j) % 3 == 0 { let n = 9; for q in 0..n { for r in 0..n { let (e, f) = (0.12 + (w - 0.24) * q as f64 / (n - 1) as f64, 0.12 + (l - 0.24) * r as f64 / (n - 1) as f64); let t = if (q + r) % 2 == 0 { 0.024 } else { -0.024 }; m.bar(Mat::DarkMetal, p3(u + e - 0.024, v + f - t, 0.015), p3(u + e + 0.024, v + f + t, 0.015), 0.009, 0.005); } } }
    } }
    m.tint = 0;
    for (p0, q0, p1, q1) in [(-x, -d, x, -d + g), (-x, d - g, x, d), (-x, -d + g, -x + g, d - g), (x - g, -d + g, x, d - g)] {
        let flat = p1 - p0 > q1 - q0;
        let n = ((if flat { p1 - p0 } else { q1 - q0 }) / 0.045) as usize;
        for i in 0..=n { let t = i as f64 / n as f64; if flat { m.bar(y.trim, p3(lerp(p0, p1, t), q0, 0.012), p3(lerp(p0, p1, t), q1, 0.012), 0.007, 0.014); } else { m.bar(y.trim, p3(p0, lerp(q0, q1, t), 0.012), p3(p1, lerp(q0, q1, t), 0.012), 0.007, 0.014); } }
        for k in [0.02, 0.5, 0.98] { if flat { m.bar(y.trim, p3(p0, lerp(q0, q1, k), 0.012), p3(p1, lerp(q0, q1, k), 0.012), 0.014, 0.016); } else { m.bar(y.trim, p3(lerp(p0, p1, k), q0, 0.012), p3(lerp(p0, p1, k), q1, 0.012), 0.014, 0.016); } }
        let c = (g / 2.0) * 0.5; let k = 0.02;
        if flat { m.cube(y.glow, p0, q0 + c - k, 0.003, p1, q0 + c + k, 0.004); } else { m.cube(y.glow, p0 + c - k, q0, 0.003, p0 + c + k, q1, 0.004); }
    }
    for s in [-1.0, 1.0] { m.cube(y.mark, s * 0.95 - 0.03, -a.y + 0.1, 0.0145, s * 0.95 + 0.03, min(-a.y + 2.6, d), 0.016); }
}

// ------------------------------------------------------------- the things

/// A desk of instruments in an arc, `w` wide, for somebody sitting before it.
pub fn console(m: &mut Model, w: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "console");
    let bend = 0.16;
    let sk = move |z0: f64, y0: f64, z1: f64, y1: f64| move |u: f64, v: f64, o: f64| -> V3 {
        let l = root((z1 - z0) * (z1 - z0) + (y1 - y0) * (y1 - y0));
        let t = v / l;
        p3(u, lerp(y0, y1, t) - o * (z1 - z0) / l - bend * u * u, lerp(z0, z1, t) + o * (y1 - y0) / l)
    };
    for (z0, y0, z1, y1, fine) in [(0.0, 0.2, 0.62, 0.0, 0.5), (0.68, -0.14, 0.78, 0.26, 0.2), (0.78, 0.26, 1.06, 0.44, 0.26)] {
        let s = sk(z0, y0, z1, y1);
        let l = root((z1 - z0) * (z1 - z0) + (y1 - y0) * (y1 - y0));
        let n = max((w / 0.4).floor(), 1.0) as usize;
        for i in 0..n { let (a, b) = (-w / 2.0 + w * i as f64 / n as f64, -w / 2.0 + w * (i + 1) as f64 / n as f64); m.quad(y.under, s(a, 0.0, -0.002), s(b, 0.0, -0.002), s(b, l, -0.002), s(a, l, -0.002)); clad(m, y, &s, a, b, 0.0, l, fine, rng); }
    }
    let q = |u: f64, y: f64, z: f64| p3(u, y - bend * u * u, z);
    let n = 14;
    for i in 0..n {
        let (a, b) = (-w / 2.0 + w * i as f64 / n as f64, -w / 2.0 + w * (i + 1) as f64 / n as f64);
        m.quad(y.shell, q(a, 0.0, 0.62), q(b, 0.0, 0.62), q(b, -0.14, 0.64), q(a, -0.14, 0.64));
        m.quad(y.shell, q(a, -0.14, 0.64), q(b, -0.14, 0.64), q(b, -0.14, 0.68), q(a, -0.14, 0.68));
        m.quad(y.shell, q(a, 0.44, 1.06), q(b, 0.44, 1.06), q(b, 0.52, 1.06), q(a, 0.52, 1.06));
        m.quad(y.shell, q(a, 0.52, 1.06), q(b, 0.52, 1.06), q(b, 0.52, 0.0), q(a, 0.52, 0.0));
        m.limb(Mat::Leather, q(a, -0.14, 0.66), q(b, -0.14, 0.66), 0.024, 0.024, 8);
    }
    for s in [-1.0, 1.0] { let u = s * w / 2.0; let r = [q(u, 0.2, 0.0), q(u, 0.0, 0.62), q(u, -0.14, 0.64), q(u, -0.14, 0.68), q(u, 0.26, 0.78), q(u, 0.44, 1.06), q(u, 0.52, 1.06), q(u, 0.52, 0.0)]; let c = q(u, 0.28, 0.45); for i in 0..8 { m.tri(y.shell, c, r[i], r[(i + 1) % 8]); } }
    // Screens on arms above it.
    let n = max((w / 0.72).floor(), 1.0) as usize;
    for i in 0..n {
        let u = ((i as f64 + 0.5) / n as f64 - 0.5) * w;
        let f = q(u, 0.48, 1.06);
        at(m, f.x, f.y, 1.06, -2.0 * bend * u, |m| {
            pipe(m, y.trim, &[p3(0.0, 0.0, 0.0), p3(0.0, 0.03, 0.2)], 0.018, 8);
            let s = |u: f64, v: f64, o: f64| p3(u, -o + 0.03 - v * 0.1, 0.14 + v);
            pad(m, y.shell, p3(-0.32, 0.0, 0.13), p3(0.32, 0.04, 0.55), 0.015, 0.0);
            let mut y2 = *y; y2.shell = y.under;
            let k = rng.below(2);
            m.quad(Mat::Screen, s(-0.3, 0.02, 0.012), s(0.3, 0.02, 0.012), s(0.3, 0.38, 0.012), s(-0.3, 0.38, 0.012));
            for j in 0..3 { picture(m, &s, -0.29 + j as f64 * 0.197, -0.1 + j as f64 * 0.197, 0.03, 0.37, [Mat::BlueLight, y.glow][(k + j) % 2], y.mark, rng); }
        });
    }
}
/// Something to look at on a screen: a dial, a graph, a chart or writing.
fn picture(m: &mut Model, s: Skin, u0: f64, u1: f64, v0: f64, v1: f64, k: Mat, mark: Mat, rng: &mut Rng) {
    let (w, h, o) = (u1 - u0, v1 - v0, 0.0145);
    let line = |m: &mut Model, a: V2, b: V2, t: f64, k: Mat| { let l = max(dist2(a, b), 1e-6); let n = p2(-(b.y - a.y) / l * t, (b.x - a.x) / l * t); m.quad(k, s(a.x - n.x, a.y - n.y, o), s(b.x - n.x, b.y - n.y, o), s(b.x + n.x, b.y + n.y, o), s(a.x + n.x, a.y + n.y, o)); };
    let (cx, cy, r) = ((u0 + u1) / 2.0, v0 + h * 0.62, min(w, h) * 0.42);
    match rng.below(4) {
        0 => { for q in [1.0, 0.66, 0.33] { for i in 0..24 { let (a, b) = (i as f64 / 24.0 * TAU, (i as f64 + 0.8) / 24.0 * TAU); line(m, p2(cx + r * q * cos(a), cy + r * q * sin(a)), p2(cx + r * q * cos(b), cy + r * q * sin(b)), 0.0012, k); } } let a = rng.range(0.0, TAU); line(m, p2(cx, cy), p2(cx + r * cos(a), cy + r * sin(a)), 0.0016, mark); for _ in 0..5 { let (a, q) = (rng.range(0.0, TAU), r * rng.unit()); line(m, p2(cx + q * cos(a), cy + q * sin(a)), p2(cx + q * cos(a) + 0.005, cy + q * sin(a)), 0.003, mark); } }
        1 => { let e = rng.next(); for c in 0..3 { let f = |i: usize| p2(lerp(u0 + 0.01, u1 - 0.01, i as f64 / 20.0), v0 + h * (0.35 + 0.18 * c as f64 + 0.3 * (noise(i as f64 * 0.35, c as f64 * 5.0, e) - 0.5))); for i in 0..20 { line(m, f(i), f(i + 1), 0.0014, if c == 1 { mark } else { k }); } } for i in 0..7 { line(m, p2(u0 + 0.01, v0 + h * (0.2 + 0.11 * i as f64)), p2(u1 - 0.01, v0 + h * (0.2 + 0.11 * i as f64)), 0.0004, k); } }
        2 => for i in 0..9 { let v = v1 - 0.02 - i as f64 * h / 10.0; let l = w * rng.range(0.2, 0.9); line(m, p2(u0 + 0.01, v), p2(u0 + 0.01 + l, v), h * 0.028, if i % 4 == 2 { mark } else { k }); },
        _ => { let e = rng.next(); for j in 0..11 { for i in 0..14 { let f = |i: usize, j: usize| { let z = noise(i as f64 * 0.3, j as f64 * 0.3, e) * h * 0.42; p2(u0 + w * (0.08 + 0.84 * i as f64 / 14.0) + (j as f64 - 5.0) * 0.002, v0 + h * (0.08 + 0.45 * j as f64 / 11.0) + z) }; line(m, f(i, j), f(i + 1, j), 0.0007, k); } } }
    }
    line(m, p2(u0 + 0.01, v0 + 0.012), p2(u0 + w * 0.5, v0 + 0.012), 0.004, k);
}

/// A seat to be strapped into.
pub fn seat(m: &mut Model, y: &Yard, hide: Mat) {
    m.el(Kind::Furniture, "pilot's seat");
    m.lathe(y.trim, 0.0, 0.0, &[(0.0, 0.0), (0.27, 0.0), (0.27, 0.03), (0.2, 0.06), (0.09, 0.09), (0.07, 0.3), (0.12, 0.36)], 24, 0.0, TAU, 1);
    let lean = |q: V3| p3(q.x, q.y + (q.z - 0.5) * 0.24, q.z);
    p::cushion(m, y.shell, p3(-0.29, -0.28, 0.34), p3(0.29, 0.28, 0.44), 0.045, 0.0, &|q| p3(q.x, q.y, q.z + 0.07 * (q.x / 0.29) * (q.x / 0.29)));
    p::cushion(m, y.shell, p3(-0.28, 0.24, 0.42), p3(0.28, 0.33, 1.34), 0.044, 0.0, &|q| { let u = q.x / 0.28; lean(p3(q.x, q.y - 0.09 * u * u, q.z)) });
    for i in 0..3 { let z = -0.24 + i as f64 * 0.15; pad(m, hide, p3(-0.2, z, 0.43), p3(0.2, z + 0.145, 0.5), 0.03, 0.012); }
    for i in 0..4 { let z = 0.52 + i as f64 * 0.165; p::cushion(m, hide, p3(-0.19, 0.16, z), p3(0.19, 0.25, z + 0.16), 0.035, 0.014, &lean); }
    p::cushion(m, hide, p3(-0.13, 0.12, 1.19), p3(0.13, 0.22, 1.36), 0.045, 0.012, &lean);
    for s in [-1.0, 1.0] {
        pipe(m, y.trim, &[p3(s * 0.28, 0.2, 0.5), p3(s * 0.34, 0.16, 0.64), p3(s * 0.34, -0.2, 0.66)], 0.022, 8);
        pad(m, hide, p3(s * 0.34 - 0.045, -0.2, 0.66), p3(s * 0.34 + 0.045, 0.16, 0.71), 0.02, 0.0);
        m.limb(y.under, p3(s * 0.34, -0.2, 0.7), p3(s * 0.34, -0.23, 0.82), 0.018, 0.022, 9);
        orb(m, y.mark, p3(s * 0.34, -0.234, 0.835), p3(0.014, 0.014, 0.012), 8);
        // Straps over the shoulders.
        p::cushion(m, y.mark, p3(s * 0.1 - 0.02, 0.13, 0.62), p3(s * 0.1 + 0.02, 0.142, 1.16), 0.005, 0.0, &|q| lean(p3(q.x - s * 0.06 * (1.16 - q.z), q.y, q.z)));
    }
}

/// A round table over which a land of light hangs.
pub fn holo_table(m: &mut Model, r: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "table of light");
    let s = move |u: f64, v: f64, o: f64| { let q = r * (0.72 + 0.16 * v / 0.7) + o; p3(q * cos(u / r), q * sin(u / r), 0.06 + v) };
    m.lathe(y.under, 0.0, 0.0, &[(r * 0.86, 0.0), (r * 0.86, 0.05), (r * 0.715, 0.06), (r * 0.875, 0.76)], 48, 0.0, TAU, 2);
    for i in 0..10 { clad(m, y, &s, TAU * r * i as f64 / 10.0 + 0.03, TAU * r * (i + 1) as f64 / 10.0 - 0.03, 0.03, 0.67, 0.34, rng); }
    m.lathe(y.shell, 0.0, 0.0, &[(r * 0.86, 0.74), (r, 0.79), (r, 0.84), (r * 0.985, 0.86), (r * 0.82, 0.86), (r * 0.8, 0.83), (0.0, 0.83)], 64, 0.0, TAU, 2);
    m.lathe(y.glow, 0.0, 0.0, &[(r * 0.8, 0.848), (r * 0.775, 0.848)], 64, 0.0, TAU, 0);
    m.lathe(Mat::Screen, 0.0, 0.0, &[(r * 0.77, 0.835), (0.0, 0.836)], 48, 0.0, TAU, 0);
    m.el(Kind::Ornament, "land of light");
    let e = rng.next();
    let n = 26;
    let f = |i: usize, j: usize| -> Option<V3> { let (u, v) = (i as f64 / n as f64 * 2.0 - 1.0, j as f64 / n as f64 * 2.0 - 1.0); let q = root(u * u + v * v); if q > 1.0 { return None; } let z = 0.55 * pow(noise(u * 2.2 + 9.0, v * 2.2 + 4.0, e), 2.0) * (1.0 - q * q) * 1.7 + 0.05 * noise(u * 9.0, v * 9.0, e ^ 3); Some(p3(u * r * 0.74, v * r * 0.74, 0.93 + z)) };
    for i in 0..n { for j in 0..n { if let Some(a) = f(i, j) { for b in [f(i + 1, j), f(i, j + 1)].into_iter().flatten() { m.limb(y.glow, a, b, 0.0016, 0.0016, 3); } if noise(i as f64 * 0.7, j as f64 * 0.7, e ^ 9) > 0.78 { m.limb(y.mark, a, add(a, p3(0.0, 0.0, 0.04 + 0.12 * rng.unit())), 0.004, 0.004, 4); } } } }
    for k in 0..3 { let z = 0.93 + 0.2 * k as f64; let q = r * (0.78 - 0.09 * k as f64); for i in 0..40 { if (i + k * 3) % 5 == 0 { continue; } let (a, b) = (i as f64 / 40.0 * TAU, (i + 1) as f64 / 40.0 * TAU); m.limb(y.glow, p3(q * cos(a), q * sin(a), z), p3(q * cos(b), q * sin(b), z), 0.0018, 0.0018, 3); } }
}

/// Beds one over the other in the wall, each a small bright cave.
pub fn capsules(m: &mut Model, n: usize, high: usize, y: &Yard, rng: &mut Rng) {
    let (w, h, d) = (2.16, 1.12, 1.02);
    for i in 0..n { for k in 0..high {
        let (x, z) = ((i as f64 - (n as f64 - 1.0) / 2.0) * w, 0.22 + k as f64 * h);
        m.el(Kind::Furniture, "sleeping capsule");
        // The mouth: a rounded rectangle, seen as frame and funnel.
        let ring = |a: f64, b: f64, r: f64, yy: f64| -> Vec<V3> { let mut v = Vec::new(); for (sx, sz, q) in [(1.0, 1.0, 0.0), (-1.0, 1.0, 1.0), (-1.0, -1.0, 2.0), (1.0, -1.0, 3.0)] { for j in 0..=6 { let e = (q + j as f64 / 6.0) * PI / 2.0; v.push(p3(x + sx * (a - r) + r * cos(e), yy, z + h / 2.0 + sz * (b - r) + r * sin(e))); } } v.push(v[0]); v };
        let hw = w / 2.0;
        let square = |yy: f64| -> Vec<V3> { let mut v = Vec::new(); for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] { for _ in 0..=6 { v.push(p3(x + sx * (hw - 0.012), yy, z + h / 2.0 + sz * (h / 2.0 - 0.012))); } } v.push(v[0]); v };
        m.grid(y.shell, &vec![square(-d / 2.0), ring(hw - 0.12, h / 2.0 - 0.12, 0.24, -d / 2.0 - 0.03)], false, 0);
        m.grid(y.glow, &vec![ring(hw - 0.12, h / 2.0 - 0.12, 0.24, -d / 2.0 - 0.03), ring(hw - 0.135, h / 2.0 - 0.135, 0.23, -d / 2.0 - 0.022)], false, 0);
        m.grid(Mat::Boucle, &vec![ring(hw - 0.135, h / 2.0 - 0.135, 0.23, -d / 2.0 - 0.02), ring(hw - 0.16, h / 2.0 - 0.16, 0.2, -d / 2.0 + 0.1), ring(hw - 0.16, h / 2.0 - 0.16, 0.2, d / 2.0 - 0.1), ring(0.05, 0.05, 0.04, d / 2.0 - 0.06)], false, 1);
        m.cube(Mat::Lamp, x - hw * 0.6, d / 2.0 - 0.3, z + h - 0.19, x + hw * 0.6, d / 2.0 - 0.26, z + h - 0.175);
        // Bedding, as it was left.
        let b = z + 0.17;
        pad(m, Mat::Linen, p3(x - hw + 0.2, -d / 2.0 + 0.04, b), p3(x + hw - 0.2, d / 2.0 - 0.14, b + 0.14), 0.05, 0.012);
        let c = [Mat::WoolNavy, Mat::Olive, Mat::WoolCream, Mat::WoolRed, Mat::CharcoalVelvet][rng.below(5)];
        let (e, wave) = (rng.next(), rng.range(0.0, 6.0));
        let from = rng.range(0.25, 0.45);
        let g: Vec<Vec<V3>> = (0..=22).map(|q| { let u = lerp(x + hw * from, x - hw + 0.24, q as f64 / 22.0); (0..=12).map(|r| { let v = r as f64 / 12.0; let s = abs(v - 0.5) * 2.0; p3(u, lerp(-d / 2.0 + 0.0, d / 2.0 - 0.16, v), b + 0.15 + 0.05 * noise(u * 4.0, v * 4.0, e) + 0.018 * sin(v * 17.0 + u * 5.0 + wave) - 0.12 * pow(s, 9.0)) }).collect() }).collect();
        m.grid(c, &g, false, 1);
        pad(m, Mat::Linen, p3(x + hw - 0.62, -d / 2.0 + 0.16, b + 0.13), p3(x + hw - 0.24, d / 2.0 - 0.24, b + 0.23), 0.045, 0.035);
        let s = |u: f64, v: f64, o: f64| p3(u, d / 2.0 - 0.12 - o, v);
        plate(m, y.under, &s, x - 0.32, x + 0.12, z + 0.5, z + 0.8, 0.0, 0.02);
        picture(m, &|u, v, o| s(u, v, o + 0.008), x - 0.31, x + 0.11, z + 0.51, z + 0.79, Mat::BlueLight, y.mark, rng);
        if rng.chance(0.6) { p::books_flat(m, x + hw - 0.34, -0.05, b + 0.24, 1 + rng.below(3), rng); }
        // A blind, half down on some.
        if rng.chance(0.3) { for q in 0..12 { let zz = z + h - 0.15 - q as f64 * 0.036; m.bar(y.shell, p3(x - hw + 0.15, -d / 2.0 + 0.01, zz), p3(x + hw - 0.15, -d / 2.0 + 0.01, zz), 0.01, 0.034); } }
    }
        // The ladder, and what stands before the lowest bed.
        let x = (i as f64 - (n as f64 - 1.0) / 2.0) * w + w / 2.0 - 0.06;
        m.el(Kind::Stair, "rungs");
        for s in [-0.17, 0.17] { pipe(m, y.trim, &[p3(x + s, -d / 2.0 - 0.13, 0.02), p3(x + s, -d / 2.0 - 0.13, 0.22 + high as f64 * h)], 0.014, 8); }
        for q in 0..(high as f64 * h / 0.28) as usize { pipe(m, y.trim, &[p3(x - 0.17, -d / 2.0 - 0.13, 0.3 + q as f64 * 0.28), p3(x + 0.17, -d / 2.0 - 0.13, 0.3 + q as f64 * 0.28)], 0.012, 7); }
        let bx = (i as f64 - (n as f64 - 1.0) / 2.0) * w;
        let s = move |u: f64, v: f64, o: f64| p3(bx + u, -d / 2.0 - o, v);
        clad(m, y, &s, -w / 2.0, w / 2.0, 0.0, 0.23, 0.4, rng);
        for q in 0..2 { if rng.chance(0.7) { let u = bx - 0.6 + q as f64 * 0.13; pad(m, [Mat::Leather, Mat::Screen][i % 2], p3(u - 0.045, -d / 2.0 - 0.42, 0.02), p3(u + 0.045, -d / 2.0 - 0.14, 0.11), 0.035, 0.0); } }
    }
}

/// Shelves of growing things under violet light, with their pipes.
pub fn growing_rack(m: &mut Model, w: f64, h: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "rack of growing plants");
    let d = 0.62;
    let n = max((h / 0.62).floor(), 1.0) as usize;
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { pad(m, y.trim, p3(a * w / 2.0 - 0.025, b * d / 2.0 - 0.025, 0.0), p3(a * w / 2.0 + 0.025, b * d / 2.0 + 0.025, h), 0.006, 0.0); }
    for k in 0..n {
        let z = 0.22 + k as f64 * (h - 0.2) / n as f64;
        pad(m, y.shell, p3(-w / 2.0, -d / 2.0, z), p3(w / 2.0, d / 2.0, z + 0.11), 0.015, 0.0);
        m.cube(Mat::Earth, -w / 2.0 + 0.03, -d / 2.0 + 0.03, z + 0.1, w / 2.0 - 0.03, d / 2.0 - 0.03, z + 0.113);
        let top = z + (h - 0.2) / n as f64 - 0.05;
        for s in [-0.15, 0.15] { m.cube(y.trim, -w / 2.0 + 0.05, s - 0.035, top, w / 2.0 - 0.05, s + 0.035, top + 0.03); m.cube(if k % 2 == 0 { Mat::VioletLight } else { Mat::Lamp }, -w / 2.0 + 0.08, s - 0.02, top - 0.006, w / 2.0 - 0.08, s + 0.02, top); }
        let sort = rng.below(4);
        let q = (w / 0.17) as usize;
        for i in 0..q { for j in 0..3 {
            let c = p3(-w / 2.0 + 0.1 + (w - 0.2) * (i as f64 + rng.unit() * 0.5) / q as f64, -0.2 + j as f64 * 0.2 + rng.range(-0.03, 0.03), z + 0.11);
            let s = rng.range(0.7, 1.15) * min(top - z - 0.14, 0.34);
            match sort {
                0 => for e in 0..9 { let a = e as f64 * 2.4; p::blade(m, c, unit(p3(cos(a), sin(a), 0.5 + 0.1 * e as f64)), s * 0.5, s * 0.17, 0.5); },
                1 => { m.limb(Mat::PlantLeaf, c, p3(c.x, c.y, c.z + s), 0.005, 0.003, 5); for e in 0..10 { let a = e as f64 * 2.4; p::blade(m, p3(c.x, c.y, c.z + s * (0.25 + 0.07 * e as f64)), unit(p3(cos(a), sin(a), 0.3)), s * 0.32, s * 0.1, 0.6); } for e in 0..3 { let a = e as f64 * 2.1 + i as f64; orb(m, [Mat::RedPaint, Mat::Citrus, Mat::Coral][k % 3], p3(c.x + 0.05 * cos(a), c.y + 0.05 * sin(a), c.z + s * (0.4 + 0.15 * e as f64)), p3(0.02, 0.02, 0.021), 9); } }
                2 => for _ in 0..14 { let a = rng.range(0.0, TAU); p::blade(m, c, unit(p3(cos(a) * 0.35, sin(a) * 0.35, 1.0)), s * rng.range(0.6, 1.0), 0.006, 0.12); },
                _ => for e in 0..12 { let a = e as f64 * 2.4; let q = p3(c.x + 0.045 * cos(a), c.y + 0.045 * sin(a), c.z + s * 0.3 * rng.range(0.6, 1.2)); m.limb(Mat::PlantLeaf, c, q, 0.002, 0.002, 3); p::blade(m, q, unit(p3(cos(a), sin(a), 0.8)), 0.05, 0.022, 0.3); },
            }
        } }
    }
    for i in 0..3 { let v = d / 2.0 + 0.03 + 0.03 * i as f64; pipe(m, [y.mark, Mat::Chrome, Mat::Rubber][i], &[p3(-w / 2.0 + 0.1 + 0.05 * i as f64, v, 0.03), p3(-w / 2.0 + 0.1 + 0.05 * i as f64, v, h)], 0.012, 8); }
}

/// The heart of the place: a core between two crowns, held by struts, with
/// coils round it and its pipes going off through floor and ceiling.
pub fn reactor(m: &mut Model, r: f64, h: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "reactor");
    let (z0, z1) = (0.95, h - 0.95);
    let turned_ = |m: &mut Model, k: Mat, v: &[(f64, f64)]| m.lathe(k, 0.0, 0.0, v, 64, 0.0, TAU, 2);
    turned_(m, y.under, &[(r * 1.12, 0.0), (r * 1.12, 0.12), (r, 0.16), (r, z0 - 0.3), (r * 0.8, z0 - 0.05), (r * 0.5, z0)]);
    turned_(m, y.under, &[(r * 0.5, z1), (r * 0.8, z1 + 0.05), (r, z1 + 0.3), (r, h)]);
    let s = move |u: f64, v: f64, o: f64| p3((r + o) * cos(u / r), (r + o) * sin(u / r), 0.16 + v);
    let s2 = move |u: f64, v: f64, o: f64| p3((r + o) * cos(u / r), (r + o) * sin(u / r), z1 + 0.3 + v);
    let k = 12;
    for i in 0..k { let (a, b) = (TAU * r * i as f64 / k as f64 + 0.02, TAU * r * (i + 1) as f64 / k as f64 - 0.02); clad(m, y, &s, a, b, 0.0, z0 - 0.46, 0.3, rng); clad(m, y, &s2, a, b, 0.0, 0.62, 0.34, rng); }
    let n = 9;
    let mid = |t: f64| r * (0.34 + 0.16 * sin(t * PI));
    m.lathe(y.glow, 0.0, 0.0, &(0..=n).map(|i| { let t = i as f64 / n as f64; (mid(t) * 0.62, lerp(z0, z1, t)) }).collect::<Vec<_>>(), 32, 0.0, TAU, 1);
    m.lathe(Mat::Glass, 0.0, 0.0, &(0..=n).map(|i| { let t = i as f64 / n as f64; (mid(t) * 1.05, lerp(z0, z1, t)) }).collect::<Vec<_>>(), 40, 0.0, TAU, 1);
    let rings = max(((z1 - z0) / 0.3).floor(), 2.0) as usize;
    for i in 0..rings {
        let t = (i as f64 + 0.5) / rings as f64;
        let (q, z) = (mid(t) * 1.28, lerp(z0, z1, t));
        m.lathe(if i % 2 == 0 { Mat::Bronze } else { y.shell }, 0.0, 0.0, &(0..=8).map(|j| { let a = j as f64 / 8.0 * TAU; (q + 0.05 * cos(a), z + 0.05 * sin(a)) }).collect::<Vec<_>>(), 48, 0.0, TAU, 1);
        for j in 0..24 { let a = (j as f64 + 0.5) / 24.0 * TAU; m.limb(y.under, p3((q + 0.02) * cos(a), (q + 0.02) * sin(a), z - 0.053), p3((q + 0.02) * cos(a), (q + 0.02) * sin(a), z + 0.053), 0.012, 0.012, 5); }
    }
    for i in 0..6 {
        let a = i as f64 / 6.0 * TAU + 0.2;
        let q = |r: f64, z: f64, e: f64| p3(r * cos(a + e), r * sin(a + e), z);
        for e in [-0.05, 0.05] { pipe(m, y.shell, &[q(r * 0.96, z0 - 0.3, e), q(r * 0.86, lerp(z0, z1, 0.3), e), q(r * 0.86, lerp(z0, z1, 0.7), e), q(r * 0.96, z1 + 0.32, e)], 0.03, 10); }
        for j in 0..7 { let t = 0.12 + 0.76 * j as f64 / 7.0; m.limb(y.trim, q(r * 0.87, lerp(z0, z1, t), if j % 2 == 0 { -0.05 } else { 0.05 }), q(r * 0.87, lerp(z0, z1, t + 0.1), if j % 2 == 0 { 0.05 } else { -0.05 }), 0.012, 0.012, 6); }
        // Thick pipes leave along the floor.
        let b = a + PI / 6.0;
        let f = |r: f64, z: f64| p3(r * cos(b), r * sin(b), z);
        let c = [y.mark, Mat::Chrome, y.shell][i % 3];
        pipe(m, c, &[f(r * 0.98, 0.42), f(r * 1.16, 0.42), f(r * 1.26, 0.36), f(r * 1.3, 0.24), f(r * 1.3, 0.0)], 0.065, 14);
        for (q, z) in [(1.05, 0.42), (1.3, 0.16)] { let w = if z > 0.3 { sub(f(r * q + 0.04, z), f(r * q, z)) } else { p3(0.0, 0.0, 0.04) }; m.limb(y.trim, f(r * q, z), add(f(r * q, z), w), 0.092, 0.092, 16); }
    }
    m.lathe(y.mark, 0.0, 0.0, &[(r * 1.5, 0.018), (r * 1.55, 0.018)], 64, 0.0, TAU, 0);
}

/// A cabinet of machines that think, all lamps and cables.
pub fn thinking_rack(m: &mut Model, n: usize, h: f64, y: &Yard, rng: &mut Rng) {
    for i in 0..n {
        let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 0.64;
        m.el(Kind::Furniture, "rack of machines");
        pad(m, y.under, p3(x - 0.315, -0.42, 0.0), p3(x + 0.315, 0.42, h), 0.008, 0.0);
        let mut z = 0.1;
        while z < h - 0.1 {
            let k = [0.045, 0.09, 0.09, 0.18][rng.below(4)];
            let s = |u: f64, v: f64, o: f64| p3(x + u, -0.42 - o, v);
            m.tint = rng.range(-50.0, 10.0) as i8;
            plate(m, if rng.chance(0.25) { y.trim } else { Mat::DarkMetal }, &s, -0.27, 0.27, z + 0.002, z + k - 0.002, 0.0, 0.018);
            m.tint = 0;
            match rng.below(3) {
                0 => for q in 0..12 { let u = -0.24 + q as f64 * 0.034; plate(m, y.under, &s, u, u + 0.026, z + 0.01, z + k - 0.01, 0.018, 0.008); if rng.chance(0.8) { m.quad([Mat::GreenLight, Mat::BlueLight, Mat::AmberLight][rng.below(3)], s(u + 0.004, z + 0.014, 0.0265), s(u + 0.009, z + 0.014, 0.0265), s(u + 0.009, z + 0.02, 0.0265), s(u + 0.004, z + 0.02, 0.0265)); } },
                1 => for q in 0..3 { for r in 0..(k / 0.022) as usize { let u = -0.24 + q as f64 * 0.11; m.quad(y.under, s(u, z + 0.008 + r as f64 * 0.022, 0.0185), s(u + 0.095, z + 0.008 + r as f64 * 0.022, 0.0185), s(u + 0.095, z + 0.02 + r as f64 * 0.022, 0.0185), s(u, z + 0.02 + r as f64 * 0.022, 0.0185)); } },
                _ => for q in 0..8 { let u = -0.23 + q as f64 * 0.04; let c = [y.mark, Mat::Lagoon, Mat::Rubber, Mat::Citrus][rng.below(4)]; let e = u + rng.range(-0.05, 0.05); let v = z - rng.range(0.03, 0.2); m.limb(c, s(u, z + k / 2.0, 0.018), s(u, z + k / 2.0, 0.04), 0.008, 0.006, 6); pipe(m, c, &[s(u, z + k / 2.0, 0.04), s((u + e) / 2.0, z - 0.01, 0.075), s(e, max(v, 0.05), 0.03)], 0.0035, 4); },
            }
            z += k + 0.004;
        }
        for s in [-1.0, 1.0] { m.bar(y.shell, p3(x + s * 0.295, -0.44, 0.02), p3(x + s * 0.295, -0.44, h), 0.028, 0.03); }
        m.cube(y.glow, x - 0.28, -0.432, h - 0.05, x + 0.28, -0.425, h - 0.04);
    }
}

fn crate_(m: &mut Model, w: f64, d: f64, h: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "freight box");
    let k = [y.shell, y.mark, Mat::Olive, Mat::DarkMetal][rng.below(4)];
    pad(m, y.under, p3(-w / 2.0 + 0.02, -d / 2.0 + 0.02, 0.0), p3(w / 2.0 - 0.02, d / 2.0 - 0.02, h), 0.01, 0.0);
    for i in 0..4 {
        let (l, o) = if i % 2 == 0 { (w, d) } else { (d, w) };
        at(m, 0.0, 0.0, 0.0, i as f64 * PI / 2.0, |m| {
            let s = |u: f64, v: f64, t: f64| p3(u, -o / 2.0 + 0.02 - t, v);
            plate(m, k, &s, -l / 2.0 + 0.09, l / 2.0 - 0.09, 0.07, h - 0.07, 0.0, 0.012);
            let n = (l / 0.14) as usize;
            for j in 0..n { let u = -l / 2.0 + 0.13 + j as f64 * 0.14; if u < l / 2.0 - 0.16 { plate(m, k, &s, u, u + 0.05, 0.1, h - 0.1, 0.012, 0.012); } }
            for e in [-1.0, 1.0] { plate(m, y.trim, &s, e * (l / 2.0 - 0.05) - 0.05, e * (l / 2.0 - 0.05) + 0.05, 0.0, h, 0.0, 0.026); plate(m, y.trim, &s, e * l * 0.22 - 0.03, e * l * 0.22 + 0.03, h - 0.14, h - 0.04, 0.012, 0.02); }
        });
    }
    pad(m, k, p3(-w / 2.0 + 0.01, -d / 2.0 + 0.01, h - 0.03), p3(w / 2.0 - 0.01, d / 2.0 - 0.01, h + 0.015), 0.012, 0.0);
}
pub fn freight(m: &mut Model, y: &Yard, rng: &mut Rng) {
    let (w, d) = (rng.range(0.8, 1.2), rng.range(0.6, 0.8));
    let h = rng.range(0.45, 0.7);
    crate_(m, w, d, h, y, rng);
    if rng.chance(0.7) { let t = rng.range(-0.3, 0.3); at(m, 0.08, 0.0, h + 0.015, t, |m| crate_(m, w * 0.62, d * 0.7, h * 0.7, y, rng)); }
    if rng.chance(0.6) { let x = w / 2.0 + 0.34; m.lathe(y.mark, x, 0.0, &[(0.0, 0.0), (0.26, 0.0), (0.27, 0.02), (0.27, 0.27), (0.285, 0.29), (0.27, 0.31), (0.27, 0.57), (0.285, 0.59), (0.27, 0.61), (0.27, 0.86), (0.25, 0.88), (0.0, 0.87)], 30, 0.0, TAU, 2); }
}

/// An arm that builds, with joints, hoses and a claw, on its plinth.
pub fn robot_arm(m: &mut Model, h: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "robot arm");
    m.lathe(y.under, 0.0, 0.0, &[(0.0, 0.0), (0.32, 0.0), (0.32, 0.06), (0.24, 0.1), (0.24, 0.3), (0.2, 0.34), (0.0, 0.34)], 36, 0.0, TAU, 2);
    for i in 0..10 { let a = i as f64 / 10.0 * TAU; m.limb(Mat::Chrome, p3(0.28 * cos(a), 0.28 * sin(a), 0.06), p3(0.28 * cos(a), 0.28 * sin(a), 0.085), 0.014, 0.014, 6); }
    let (a, b) = (rng.range(0.2, 0.7), rng.range(-1.3, -0.7));
    let j0 = p3(0.0, 0.0, 0.5);
    let j1 = add(j0, p3(0.0, -h * 0.5 * sin(a) * -0.6, h * 0.5 * cos(a)));
    let j2 = add(j1, p3(0.0, h * 0.5 * sin(b), h * 0.5 * cos(b) * 0.25));
    let j3 = add(j2, p3(0.0, -0.06, -0.26));
    pad(m, y.mark, p3(-0.16, -0.14, 0.32), p3(0.16, 0.14, 0.5), 0.05, 0.0);
    for (p0, p1, r) in [(j0, j1, 0.095), (j1, j2, 0.07), (j2, j3, 0.045)] {
        let d = unit(sub(p1, p0));
        m.limb(y.mark, add(p0, mul(d, 0.02)), sub(p1, mul(d, 0.02)), r, r * 0.8, 20);
        m.limb(y.shell, add(p0, mul(d, 0.16)), add(p0, mul(d, 0.21)), r * 1.12, r * 1.12, 20);
        m.limb(y.under, p3(p0.x - r * 1.7, p0.y, p0.z), p3(p0.x + r * 1.7, p0.y, p0.z), r * 1.25, r * 1.25, 24);
        for s in [-1.0, 1.0] { m.limb(Mat::Chrome, p3(p0.x + s * r * 1.7, p0.y, p0.z), p3(p0.x + s * r * 1.78, p0.y, p0.z), r * 0.8, r * 0.6, 20); m.limb(y.trim, p3(p0.x + s * r * 1.78, p0.y, p0.z), p3(p0.x + s * r * 1.781, p0.y, p0.z), r * 0.6, 0.0, 20); }
        let k = mul(add(p0, p1), 0.5);
        pipe(m, Mat::Rubber, &(0..=10).map(|i| { let t = i as f64 / 10.0; let q = add(mul(p0, 1.0 - t), mul(p1, t)); p3(q.x + r * 1.3, q.y, q.z + r * 0.9 + 0.1 * sin(t * PI)) }).collect::<Vec<_>>(), 0.012, 6);
        let _ = k;
    }
    for i in 0..3 { let e = i as f64 / 3.0 * TAU; let k = |r: f64, z: f64| p3(j3.x + r * cos(e), j3.y + r * sin(e), j3.z - z); pipe(m, y.trim, &[k(0.03, 0.0), k(0.085, 0.07), k(0.075, 0.15), k(0.03, 0.2)], 0.013, 7); }
}

/// A satellite being mended, wrapped in gold, on a trolley.
pub fn satellite(m: &mut Model, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "satellite on its stand");
    pad(m, Mat::Steel, p3(-0.75, -0.6, 0.62), p3(0.75, 0.6, 0.68), 0.01, 0.0);
    for (a, b) in [(-0.68, -0.53), (0.68, -0.53), (0.68, 0.53), (-0.68, 0.53)] { m.bar(Mat::Chrome, p3(a, b, 0.05), p3(a, b, 0.62), 0.045, 0.045); orb(m, Mat::Rubber, p3(a, b, 0.045), p3(0.045, 0.045, 0.045), 10); }
    pad(m, Mat::Steel, p3(-0.66, -0.5, 0.2), p3(0.66, 0.5, 0.23), 0.006, 0.0);
    m.lathe(Mat::RedPaint, 0.0, 0.0, &[(0.36, 0.68), (0.36, 0.7), (0.3, 0.73), (0.3, 0.82), (0.36, 0.85), (0.36, 0.88)], 36, 0.0, TAU, 2);
    let (r, z, h) = (0.42, 0.88, 0.95);
    pad(m, y.under, p3(-r, -r, z), p3(r, r, z + h), 0.01, 0.0);
    let e = rng.next();
    // Foil, crumpled, on two sides and the top.
    for i in 0..3 {
        let g: Vec<Vec<V3>> = (0..=26).map(|a| (0..=26).map(|b| { let (u, v) = (a as f64 / 26.0 * 2.0 - 1.0, b as f64 / 26.0); let c = 0.02 + 0.07 * abs(noise(a as f64 * 0.31, b as f64 * 0.23, e ^ i) - 0.5) + 0.05 * abs(noise(a as f64 * 0.63, b as f64 * 0.71, e ^ 7) - 0.5); match i { 0 => p3(u * r, -r - c, z + v * h), 1 => p3(r + c, u * r, z + v * h), _ => p3(u * r, (v * 2.0 - 1.0) * r, z + h + c) } }).collect()).collect();
        m.grid(Mat::Gold, &g, false, 0);
    }
    // Cells to catch the sun on the others.
    for (i, turn) in [(0, PI), (1, -PI / 2.0)] {
        at(m, 0.0, 0.0, 0.0, turn, |m| { let s = |u: f64, v: f64, o: f64| p3(u, -r - o, z + v); plate(m, Mat::Bronze, &s, -r + 0.02, r - 0.02, 0.02, h - 0.02, 0.0, 0.02); for a in 0..5 { for b in 0..8 { let (u, v) = (-r + 0.05 + a as f64 * 0.151, 0.05 + b as f64 * 0.109); plate(m, if (a * 3 + b + i) % 13 == 0 { y.mark } else { Mat::Screen }, &s, u, u + 0.138, v, v + 0.097, 0.02, 0.006); } } });
    }
    for (u, v) in [(-0.2, 0.25), (0.16, 0.62)] { m.cube(Mat::ShellWhite, u - 0.12, -r - 0.1, z + v - 0.1, u + 0.12, -r - 0.075, z + v + 0.1); for q in [-0.05, 0.05] { m.cube(Mat::Leather, u + q - 0.025, -r - 0.104, z + v - 0.03, u + q + 0.025, -r - 0.1, z + v + 0.03); } }
    m.lathe(Mat::ShellWhite, 0.05, 0.05, &(0..=8).map(|i| { let t = i as f64 / 8.0; (0.36 * t, z + h + 0.22 + 0.16 * t * t) }).collect::<Vec<_>>(), 36, 0.0, TAU, 1);
    m.limb(Mat::Chrome, p3(0.05, 0.05, z + h), p3(0.05, 0.05, z + h + 0.42), 0.012, 0.008, 8);
    for i in 0..5 { let a = rng.range(-0.3, 0.3); pipe(m, [Mat::Citrus, Mat::Rubber, Mat::Coral][i % 3], &[p3(-r - 0.02, a, z + 0.7), p3(-r - 0.12, a, z + 0.4), p3(-r - 0.05, a * 0.5, 0.72), p3(-0.68, a, 0.69)], 0.007, 6); }
}
/// A bench with tools on the wall over it.
pub fn work_bench(m: &mut Model, w: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Furniture, "work bench");
    pad(m, Mat::Oak, p3(-w / 2.0, -0.38, 0.86), p3(w / 2.0, 0.36, 0.92), 0.008, 0.0);
    let n = max((w / 0.62).floor(), 1.0) as usize;
    for i in 0..n { let u = -w / 2.0 + 0.03 + i as f64 * (w - 0.06) / n as f64; let l = (w - 0.06) / n as f64; if i % 3 == 1 { continue; } pad(m, y.under, p3(u, -0.32, 0.06), p3(u + l, 0.34, 0.86), 0.006, 0.0); for k in 0..4 { let z = 0.1 + k as f64 * 0.19; let s = |a: f64, v: f64, o: f64| p3(a, -0.32 - o, v); plate(m, if i % 2 == 0 { y.mark } else { y.shell }, &s, u + 0.02, u + l - 0.02, z, z + 0.175, 0.0, 0.016); pipe(m, Mat::Chrome, &[p3(u + l * 0.3, -0.338, z + 0.12), p3(u + l * 0.3, -0.36, z + 0.12), p3(u + l * 0.7, -0.36, z + 0.12), p3(u + l * 0.7, -0.338, z + 0.12)], 0.007, 6); } }
    let s = |u: f64, v: f64, o: f64| p3(u, 0.34 - o, v);
    plate(m, y.trim, &s, -w / 2.0, w / 2.0, 1.02, 1.82, 0.0, 0.02);
    let mut u = -w / 2.0 + 0.08;
    while u < w / 2.0 - 0.08 {
        let (z, l) = (rng.range(1.5, 1.74), rng.range(0.16, 0.36));
        match rng.below(4) {
            0 => { m.limb(Mat::Chrome, s(u, z, 0.04), s(u, z - l * 0.55, 0.04), 0.006, 0.006, 6); m.limb([Mat::RedPaint, Mat::Citrus, Mat::Lagoon][rng.below(3)], s(u, z - l * 0.55, 0.04), s(u, z - l, 0.04), 0.014, 0.017, 10); }
            1 => { m.bar(Mat::Chrome, s(u, z, 0.035), s(u, z - l, 0.035), 0.018, 0.008); for v in [z, z - l] { m.lathe(Mat::Chrome, s(u, v, 0.035).x, s(u, v, 0.035).y, &[(0.022, v - 0.006), (0.022, v + 0.006)], 12, 0.0, TAU, 2); } }
            2 => { m.limb(Mat::Timber, s(u, z, 0.04), s(u, z - l, 0.04), 0.011, 0.014, 9); m.limb(Mat::DarkMetal, s(u - 0.055, z, 0.04), s(u + 0.055, z, 0.04), 0.019, 0.019, 10); }
            _ => for e in 0..10 { let (a, b) = (e as f64 / 10.0 * TAU, (e + 1) as f64 / 10.0 * TAU); for q in 0..3 { let r = 0.06 + 0.008 * q as f64; m.limb(Mat::Rubber, s(u + r * cos(a), z - 0.08 + r * sin(a), 0.03 + 0.012 * q as f64), s(u + r * cos(b), z - 0.08 + r * sin(b), 0.03 + 0.012 * q as f64), 0.006, 0.006, 5); } },
        }
        u += rng.range(0.09, 0.17);
    }
    m.cube(Mat::Lamp, -w / 2.0 + 0.1, 0.1, 1.9, w / 2.0 - 0.1, 0.16, 1.91);
    pad(m, y.shell, p3(-w / 2.0, 0.06, 1.91), p3(w / 2.0, 0.34, 1.96), 0.01, 0.0);
    m.el(Kind::Ornament, "work in hand");
    for i in 0..(w / 0.3) as usize {
        let x = -w / 2.0 + 0.18 + i as f64 * 0.3 + rng.range(-0.05, 0.05);
        let v = rng.range(-0.22, 0.12);
        match rng.below(5) {
            0 => pad(m, y.under, p3(x - 0.1, v - 0.07, 0.92), p3(x + 0.1, v + 0.07, 1.0), 0.008, 0.0),
            1 => { m.cube(Mat::Olive, x - 0.08, v - 0.06, 0.92, x + 0.08, v + 0.06, 0.924); for _ in 0..14 { let (a, b, h) = (rng.range(-0.07, 0.06), rng.range(-0.05, 0.04), rng.range(0.004, 0.022)); m.cube([Mat::Screen, Mat::Chrome, Mat::Bronze][rng.below(3)], x + a, v + b, 0.924, x + a + rng.range(0.005, 0.022), v + b + 0.012, 0.924 + h); } }
            2 => m.lathe(Mat::Chrome, x, v, &[(0.0, 0.92), (0.05, 0.92), (0.05, 0.98), (0.02, 1.0), (0.02, 1.08), (0.0, 1.08)], 20, 0.0, TAU, 2),
            3 => { p::books_flat(m, x, v, 0.92, 2, rng); }
            _ => for _ in 0..7 { let (a, b) = (x + rng.range(-0.08, 0.08), v + rng.range(-0.06, 0.06)); m.lathe(Mat::Chrome, a, b, &[(0.006, 0.92), (0.013, 0.92), (0.013, 0.93), (0.006, 0.93)], 6, 0.0, TAU, 2); },
        }
    }
}

// -------------------------------------------------------------- the rooms

fn take(t: &mut Taken, x0: f64, y0: f64, x1: f64, y1: f64) {
    let s = max(min(x1 - x0, y1 - y0), 0.5);
    let (nx, ny) = (ceil((x1 - x0) / s) as usize, ceil((y1 - y0) / s) as usize);
    for i in 0..nx { for j in 0..ny { t.push((p2(x0 + (i as f64 + 0.5) * (x1 - x0) / nx as f64, y0 + (j as f64 + 0.5) * (y1 - y0) / ny as f64), s * 0.72)); } }
}
fn free(t: &Taken, x: f64, y: f64, r: f64) -> bool { !t.iter().any(|q| dist2(q.0, p2(x, y)) < q.1 + r) }
fn hide(rng: &mut Rng) -> Mat { [Mat::Leather, Mat::BlackLeather, Mat::Boucle, Mat::Olive][rng.below(4)] }
fn stores(m: &mut Model, a: &At, t: &mut Taken, y: &Yard, foot: f64, n: usize, rng: &mut Rng) {
    for _ in 0..n * 8 { let (x, d) = (rng.range(-1.0, 1.0) * (a.x - foot - 1.0), rng.range(-1.0, 1.0) * (a.y - foot - 0.8)); if (abs(x) > a.x - foot - 1.7 || d > a.y - foot - 1.4) && free(t, x, d, 0.9) { let k = rng.range(-0.2, 0.2); at(m, x, d, 0.016, k, |m| freight(m, y, rng)); t.push((p2(x, d), 1.0)); } }
}

/// Where the ship is steered from: rows of consoles before one long table.
pub fn bridge(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = yard(rng);
    let f = lining(m, a, &y, rng.below(3), rng);
    let h = hide(rng);
    let r = limit(min(a.x, a.y) * 0.3, 0.75, 1.5);
    let c = p2(0.0, 0.1 * a.y);
    if free(t, c.x, c.y, r) { at(m, c.x, c.y, 0.016, 0.0, |m| holo_table(m, r, &y, rng)); t.push((c, r + 0.5)); }
    // Consoles stand round the walls, their seats turned to them.
    for (o, turn, l) in [(p2(0.0, a.y - f - 0.62), 0.0, 2.0 * (a.x - f) - 0.8), (p2(a.x - f - 0.62, 0.1 * a.y), -PI / 2.0, 2.0 * (a.y - f) - 2.6), (p2(-a.x + f + 0.62, 0.1 * a.y), PI / 2.0, 2.0 * (a.y - f) - 2.6)] {
        let n = max((l / 2.15).floor(), 0.0) as usize;
        for i in 0..n {
            let u = (i as f64 - (n as f64 - 1.0) / 2.0) * l / n as f64;
            let (x, d) = (o.x + u * cos(turn), o.y + u * sin(turn));
            if !free(t, x, d, 0.55) { continue; }
            at(m, x, d, 0.016, turn, |m| { console(m, 1.75, &y, rng); let k = PI + rng.range(-0.35, 0.35); at(m, rng.range(-0.15, 0.15), -0.72, 0.0, k, |m| seat(m, &y, h)); });
            t.push((p2(x, d), 1.25));
        }
    }
}
/// Where the crew sits when nothing is wrong.
pub fn mess(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = yard(rng);
    let sort = rng.below(3);
    let f = lining(m, a, &y, sort, rng);
    let r = limit(min(a.x, a.y) - f - 0.7, 1.7, 3.0);
    let c = p2(if a.x > 2.0 * r + 1.0 { -a.x + f + r + 0.5 } else { 0.0 }, a.y - f - r - 0.2);
    let k = p::cloth(rng);
    at(m, c.x, c.y, 0.016, 0.0, |m| {
        p::persian(m, r * 1.5, r * 1.1, rng);
        p::round_sofa(m, r, 3.7, k, rng);
        let q = rng.below(4);
        p::low_table(m, r * 0.62, r * 0.56, q, rng);
        if a.h > 2.7 { m.el(Kind::Ornament, "ring of light"); m.lathe(Mat::Lamp, 0.0, 0.0, &[(r * 0.52, a.h - 0.62), (r * 0.56, a.h - 0.62)], 64, 0.0, TAU, 0); m.lathe(y.shell, 0.0, 0.0, &[(r * 0.5, a.h - 0.6), (r * 0.5, a.h - 0.5), (r * 0.58, a.h - 0.5), (r * 0.58, a.h - 0.6), (r * 0.5, a.h - 0.6)], 64, 0.0, TAU, 2); for i in 0..4 { let e = i as f64 * PI / 2.0; m.limb(y.trim, p3(r * 0.54 * cos(e), r * 0.54 * sin(e), a.h - 0.5), p3(r * 0.2 * cos(e), r * 0.2 * sin(e), a.h - 0.1), 0.006, 0.006, 5); } }
    });
    take(t, c.x - r, c.y - r * 0.4, c.x + r, c.y + r);
    let x = c.x + r + 2.0;
    if x + 1.5 < a.x - f { at(m, x, a.y - f - 0.95, 0.016, 0.0, |m| p::bar(m, min(2.0 * (a.x - f - x), 3.6), a.h - 0.3, rng)); take(t, x - 1.5, a.y - f - 2.0, x + 1.8, a.y); if a.y > 3.0 && free(t, x, -a.y + f + 1.4, 1.2) { at(m, x, -a.y + f + 1.4, 0.016, 0.0, |m| p::long_table(m, 2.4, true, rng)); take(t, x - 1.4, -a.y + f, x + 1.4, -a.y + f + 2.6); } }
    for _ in 0..30 { let (x, d) = (rng.range(-1.0, 1.0) * (a.x - f - 0.45), rng.range(-1.0, 1.0) * (a.y - f - 0.45)); if (abs(x) > a.x - f - 0.8 || abs(d) > a.y - f - 0.8) && free(t, x, d, 0.4) { let (h, k) = (rng.range(0.9, 1.8), rng.below(4)); at(m, x, d, 0.016, x, |m| p::green(m, h, k, rng)); t.push((p2(x, d), 0.5)); } }
}
pub fn sleepers(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = yard(rng);
    let f = lining(m, a, &y, 1, rng);
    let high = max(((a.h - 0.6) / 1.12).floor(), 1.0) as usize;
    let n = ((2.0 * (a.x - f) - 0.2) / 2.16).floor() as usize;
    if n > 0 { at(m, 0.0, a.y - f - 0.42, 0.016, 0.0, |m| capsules(m, n, high, &y, rng)); take(t, -a.x, a.y - f - 1.2, a.x, a.y); }
    let k = ((2.0 * (a.y - f) - 3.2) / 2.16).floor() as i32;
    if k > 0 { for s in [-1.0, 1.0] { let o = s * (a.x - f - 0.42); at(m, o, -0.55, 0.016, -s * PI / 2.0, |m| capsules(m, k as usize, high, &y, rng)); take(t, o - 0.7, -0.55 - k as f64 * 1.1, o + 0.7, -0.55 + k as f64 * 1.1); } }
    if a.x > 3.4 { at(m, 0.0, 0.0, 0.016, 0.0, |m| { p::jute(m, 2.6, 1.7, false); p::low_table(m, 1.1, 0.7, 3, rng); }); t.push((p2(0.0, 0.0), 1.0)); for s in [-1.0, 1.0] { at(m, s * 1.25, 0.1, 0.016, -s * 1.4, |m| p::lounge_chair(m, Mat::Leather, false, rng)); t.push((p2(s * 1.25, 0.1), 0.6)); } }
}
pub fn growing(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let mut y = yard(rng);
    y.glow = Mat::VioletLight;
    let f = lining(m, a, &y, rng.below(3), rng);
    let rows = max(((2.0 * (a.x - f) - 0.9) / 1.55).floor(), 1.0) as usize;
    let l = 2.0 * (a.y - f) - 2.4;
    let k = max((l / 1.9).floor(), 1.0) as usize;
    for i in 0..rows { let x = (i as f64 - (rows as f64 - 1.0) / 2.0) * 1.55; for j in 0..k { let d = a.y - f - 0.95 - j as f64 * 1.9; if !free(t, x, d, 0.55) { continue; } let h = min(a.h - 0.7, rng.range(1.7, 2.5)); at(m, x, d, 0.016, if i % 2 == 0 { PI / 2.0 } else { -PI / 2.0 }, |m| growing_rack(m, 1.75, h, &y, rng)); t.push((p2(x, d), 0.8)); } }
}
pub fn engine(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = yard(rng);
    let f = lining(m, a, &y, rng.below(2), rng);
    let r = limit(min(a.x, a.y) * 0.3, 0.8, 2.2);
    let n = max((a.x / (r * 2.6)).floor(), 1.0) as usize;
    for i in 0..n { let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 2.0 * a.x / n as f64; if free(t, x, 0.15 * a.y, r) { at(m, x, 0.15 * a.y, 0.016, 0.0, |m| reactor(m, r, a.h - 0.08, &y, rng)); t.push((p2(x, 0.15 * a.y), r * 1.55)); } }
    for s in [-1.0, 1.0] { let (x, d) = (s * (a.x - f - 1.4), -a.y + f + 0.7); if free(t, x, d, 0.8) { at(m, x, d, 0.016, PI, |m| console(m, 1.6, &y, rng)); t.push((p2(x, d), 1.1)); } }
    stores(m, a, t, &y, f, (a.x * a.y / 9.0) as usize, rng);
}
pub fn mending(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = yard(rng);
    let f = lining(m, a, &y, 1, rng);
    let w = min(2.0 * (a.x - f) - 0.8, 6.0);
    at(m, 0.0, a.y - f - 0.42, 0.016, 0.0, |m| work_bench(m, w, &y, rng));
    take(t, -w / 2.0, a.y - f - 1.0, w / 2.0, a.y);
    let n = max((a.x / 2.6).floor(), 1.0) as usize;
    for i in 0..n { let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 2.0 * a.x / n as f64; if !free(t, x, 0.0, 0.9) { continue; } if i % 2 == 0 { at(m, x, 0.0, 0.016, rng.range(-0.5, 0.5), |m| satellite(m, &y, rng)); at(m, x + 1.3, 0.2, 0.016, PI / 2.0, |m| robot_arm(m, 1.7, &y, rng)); t.push((p2(x + 1.3, 0.2), 0.5)); } else { let c = p::paint_of(rng); at(m, x, 0.0, 0.016, 0.4, |m| p::motorcycle(m, c, rng)); } t.push((p2(x, 0.0), 1.1)); }
    stores(m, a, t, &y, f, (a.x * a.y / 7.0) as usize, rng);
}
pub fn thinking(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = yard(rng);
    let f = lining(m, a, &y, rng.below(3), rng);
    let l = 2.0 * (a.x - f) - 1.0;
    let rows = max(((2.0 * (a.y - f) - 2.0) / 1.9).floor(), 1.0) as usize;
    let h = min(a.h - 0.65, 2.25);
    for j in 0..rows { let d = a.y - f - 0.6 - j as f64 * 1.9; let half = ((l / 2.0 - 0.65) / 0.64).floor() as usize; for s in [-1.0, 1.0] { let x = s * (0.65 + half as f64 * 0.32); if half == 0 || !free(t, x, d, 0.4) { continue; } at(m, x, d, 0.016, if j % 2 == 0 { 0.0 } else { PI }, |m| thinking_rack(m, half, h, &y, rng)); take(t, x - half as f64 * 0.32, d - 0.45, x + half as f64 * 0.32, d + 0.45); } }
}

// ------------------------------------------------------------- vast places

/// A smooth line through points, `n` pieces from each to the next.
pub fn wire(p: &[V3], n: usize) -> Vec<V3> {
    let g = |i: i64| p[i.clamp(0, p.len() as i64 - 1) as usize];
    let mut v = Vec::new();
    for i in 0..p.len() as i64 - 1 {
        let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        for k in 0..n {
            let t = k as f64 / n as f64;
            let f = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            v.push(p3(f(a.x, b.x, c.x, d.x), f(a.y, b.y, c.y, d.y), f(a.z, b.z, c.z, d.z)));
        }
    }
    v.push(p[p.len() - 1]);
    v
}
/// A slide along a line: a deep trough that leans into its bends, closed to a
/// tube where `shut` says so, with collars at its joints. `open` tells which
/// ends one can get in and out at; the others go on as a tube.
pub fn flume(m: &mut Model, line: &[V3], r: f64, hue: Mat, shut: &dyn Fn(f64) -> bool, ground: &dyn Fn(f64, f64) -> f64, open: (bool, bool)) {
    m.el(Kind::Furniture, "slide");
    let n = line.len();
    let mut at_: Vec<(V3, V3, V3)> = Vec::new();
    for i in 0..n {
        let (a, b, c) = (line[i.saturating_sub(4)], line[i], line[(i + 4).min(n - 1)]);
        let d = unit(sub(c, a));
        let side = unit(cross(d, p3(0.0, 0.0, 1.0)));
        // How sharp the bend is, and to which side.
        let turn = dot(sub(add(a, c), mul(b, 2.0)), side) / max(dot(sub(c, a), sub(c, a)), 0.01) * 8.0;
        // The trough tips towards the middle of the bend, so that its outer wall is high.
        let lean = limit(-turn * 2.2, -0.75, 0.75);
        let up = unit(cross(side, d));
        at_.push((b, add(mul(side, cos(lean)), mul(up, sin(lean))), sub(mul(up, cos(lean)), mul(side, sin(lean)))));
    }
    // How far along each point is, and how closed the trough is there: it closes
    // over a metre and a half, and is open where one sits down and where one lands.
    let mut along = vec![0.0; n];
    for i in 1..n { along[i] = along[i - 1] + dist3(line[i], line[i - 1]); }
    let long = along[n - 1];
    let mut lid: Vec<f64> = along.iter().map(|s| if (*s > 4.5 || *s > 1.9 && !open.1) && (*s < long - 4.0 || !open.1) && shut(*s) || !open.0 && *s < 2.0 || !open.1 && *s > long - 2.0 { 1.0 } else { 0.0 }).collect();
    for i in 1..n { lid[i] = max(lid[i], lid[i - 1] - (along[i] - along[i - 1]) / 1.6); }
    for i in (0..n - 1).rev() { lid[i] = max(lid[i], lid[i + 1] - (along[i + 1] - along[i]) / 1.6); }
    let ease = |t: f64| { let t = limit(t, 0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    // The mouth is a funnel with low sides, wide enough to walk into.
    let ends = open;
    let ring = |i: usize, q: f64| -> Vec<V3> {
        let (o, s, u) = at_[i];
        let mouth = if ends.0 { 1.0 - ease(along[i] / 1.7) } else { 0.0 };
        let foot = if ends.1 { 1.0 - ease((long - along[i]) / 1.8) } else { 0.0 };
        let w = lerp(lerp(lerp(1.95, PI, ease(lid[i])), 1.1, mouth), 1.45, foot);
        let r = r * (1.0 + 0.5 * mouth + 0.12 * foot);
        (0..=24).map(|k| { let e = -PI / 2.0 - w + 2.0 * w * k as f64 / 24.0; add(o, add(mul(s, (r + q) * cos(e)), mul(u, (r + q) * sin(e) + r))) }).collect()
    };
    for (q, mat) in [(0.0, Mat::Slick), (0.04, hue)] { let g: Vec<Vec<V3>> = (0..n).map(|j| ring(j, q)).collect(); m.grid(mat, &g, false, 1); }
    for i in 0..n - 1 { if min(lid[i], lid[i + 1]) < 0.97 { let (a, b) = (ring(i, 0.02), ring(i + 1, 0.02)); for k in [0usize, 24] { m.limb(Mat::ShellWhite, a[k], b[k], 0.034, 0.034, 8); } } }
    // A bolted joint every few metres, and a rounded lip at both ends.
    let mut next = 0.0;
    for i in 0..n {
        let end = i == 0 || i == n - 1;
        if !end && along[i] < next { continue; }
        next = along[i] + 4.2;
        if end { let g = ring(i, 0.02); for k in 0..24 { m.limb(Mat::ShellWhite, g[k], g[k + 1], 0.034, 0.034, 8); } continue; }
        let d = unit(sub(line[(i + 1).min(n - 1)], line[i - 1]));
        let (a, b) = (ring(i, 0.03), ring(i, 0.085));
        let by = |g: &Vec<V3>, e: f64| -> Vec<V3> { g.iter().map(|v| add(*v, mul(d, e))).collect() };
        let g = vec![by(&a, -0.035), by(&b, -0.035), by(&b, 0.035), by(&a, 0.035)];
        m.grid(hue, &g, false, 0);
        for k in (1..24).step_by(3) { m.limb(Mat::Chrome, by(&b, -0.05)[k], by(&b, 0.05)[k], 0.014, 0.014, 6); }
    }
    let mut since = 3.0;
    for i in 1..n {
        since += dist3(line[i], line[i - 1]);
        if since < 7.5 { continue; }
        let (o, s, _) = at_[i];
        let g = ground(o.x, o.y);
        if o.z - g < 0.6 { continue; }
        since = 0.0;
        m.el(Kind::Column, "stand of the slide");
        for e in [-1.0, 1.0] { let q = add(o, mul(s, e * (r + 0.12))); let f = p3(q.x + s.x * e * 0.35, q.y + s.y * e * 0.35, g); m.limb(Mat::Steel, f, q, 0.075, 0.06, 12); m.limb(Mat::Steel, q, add(o, p3(0.0, 0.0, -0.05)), 0.05, 0.05, 10); m.drum(Mat::Concrete, f.x, f.y, 0.24, g - 0.3, g + 0.1, 16); }
        m.el(Kind::Furniture, "slide");
    }
}
fn dist3(a: V3, b: V3) -> f64 { let d = sub(a, b); root(dot(d, d)) }

/// A wall of dwellings, hundreds of lit niches one over the other.
fn dwellings(m: &mut Model, s: Skin, w: f64, z0: f64, z1: f64, y: &Yard, rng: &mut Rng) {
    m.el(Kind::Wall, "wall of dwellings");
    let mut v = z0;
    while v < z1 - 2.6 {
        let h = 2.7;
        let mut u = 0.4;
        plate(m, y.shell, s, 0.0, w, v - 0.16, v + 0.08, 0.0, 0.42);
        while u < w - 1.6 {
            let l = min(rng.range(1.3, 3.6), w - 0.3 - u);
            let on = rng.chance(0.62);
            let k = if on { [Mat::AmberLight, Mat::Horizon, Mat::Horizon, Mat::Lamp][rng.below(4)] } else { Mat::Screen };
            // A room behind glass: its back wall, its floor and somebody's things.
            m.quad(if on && k != Mat::Lamp { k } else { Mat::Screen }, s(u + 0.1, v + 0.25, 0.01), s(u + l - 0.1, v + 0.25, 0.01), s(u + l - 0.1, v + h - 0.45, 0.01), s(u + 0.1, v + h - 0.45, 0.01));
            for q in 0..(l / 0.55) as usize { let a = u + 0.16 + q as f64 * 0.55; let t = rng.range(0.3, 1.5); if rng.chance(0.6) { plate(m, Mat::Screen, s, a, a + rng.range(0.1, 0.4), v + 0.25, v + 0.25 + t, 0.01, 0.03); } }
            for (a, b, c, d) in [(u, u + 0.1, v + 0.08, v + h - 0.16), (u + l - 0.1, u + l, v + 0.08, v + h - 0.16), (u, u + l, v + h - 0.45, v + h - 0.16), (u, u + l, v + 0.08, v + 0.25)] { plate(m, y.shell, s, a, b, c, d, 0.0, 0.3); }
            let n = (l / 0.8) as usize; for q in 1..=n { let a = u + l * q as f64 / (n + 1) as f64; plate(m, y.under, s, a - 0.02, a + 0.02, v + 0.25, v + h - 0.45, 0.05, 0.05); }
            if rng.chance(0.35) { let q = s(u + l / 2.0, v + 0.12, 0.62); for e in 0..5 { let o = add(q, sub(s(u + l / 2.0 + 0.3 * (e as f64 - 2.0), v + 0.12, 0.62), q)); let d = sub(s(u, v, 1.0), s(u, v, 0.0)); for c in 0..4 { let a = c as f64 * 1.7 + e as f64; p::blade(m, o, unit(add(d, p3(0.6 * cos(a), 0.6 * sin(a), 0.3))), 0.4, 0.09, 1.2); } } }
            u += l + 0.12;
        }
        v += h;
    }
}

/// A hall one cannot see the end of: columns like towers under a roof with
/// openings of light, and on its floor a meadow with a stream, and slides
/// that come down from the galleries.
pub fn expanse(m: &mut Model, a: &At, t: &mut Taken, rng: &mut Rng) {
    let y = Yard { shell: [Mat::Concrete, Mat::ShellWhite, Mat::Whitewash][rng.below(3)], under: Mat::DarkMetal, trim: Mat::Steel, mark: [Mat::Coral, Mat::Citrus, Mat::Lagoon][rng.below(3)], glow: Mat::BlueLight };
    let (e0, e1) = (rng.next(), rng.next());
    let bank = |x: f64| 7.0 * (noise(x * 0.045, 0.5, e1) - 0.5) * 2.0 - 0.1 * a.y;
    // Snapshot perimeter approaches before columns add their own reservations.
    let mut approaches = vec![p2(0.0, -a.y)];
    for (p, _) in t.iter() {
        if abs(abs(p.x) - a.x) < 0.3 || abs(abs(p.y) - a.y) < 0.3 {
            approaches.push(*p);
        }
    }
    let nearest = |x: f64, d: f64| {
        let mut distance = f64::MAX;
        for p in &approaches {
            distance = min(distance, dist2(*p, p2(x, d)));
        }
        distance
    };
    let land = |x: f64, d: f64| -> f64 {
        let s = abs(d - bank(x));
        let door = smooth(limit((nearest(x, d) - 3.0) / 7.0, 0.0, 1.0));
        door * (2.1 * noise(x * 0.055, d * 0.055, e0) + 0.5 * noise(x * 0.17, d * 0.17, e0 ^ 1)) * smooth(limit((s - 1.2) / 7.0, 0.0, 1.0)) + 0.02
    };
    m.el(Kind::Terrain, "meadow");
    let k = 0.8;
    let (nx, ny) = (ceil(2.0 * a.x / k) as usize, ceil(2.0 * a.y / k) as usize);
    let g: Vec<Vec<V3>> = (0..=ny).map(|j| (0..=nx).map(|i| { let (x, d) = (-a.x + 2.0 * a.x * i as f64 / nx as f64, -a.y + 2.0 * a.y * j as f64 / ny as f64); p3(x, d, land(x, d)) }).collect()).collect();
    m.grid(Mat::Grass, &g, false, 1);
    m.el(Kind::Terrain, "stream");
    let n = nx / 2;
    let g: Vec<Vec<V3>> = [-1.9, 0.0, 1.9].iter().map(|o| (0..=n).map(|i| { let x = -a.x + 2.0 * a.x * i as f64 / n as f64; p3(x, bank(x) + o * (1.0 + 0.3 * sin(x * 0.3)), 0.07) }).collect()).collect();
    m.grid(Mat::Pool, &g, false, 1);
    for _ in 0..(a.x * 5.0) as usize { let x = rng.range(-1.0, 1.0) * a.x; let d = bank(x) + rng.range(1.5, 2.6) * if rng.chance(0.5) { 1.0 } else { -1.0 }; let r = rng.range(0.1, 0.42); orb(m, Mat::Slate, p3(x, d, land(x, d)), p3(r, r * rng.range(0.6, 1.0), r * 0.6), 9); }
    // The columns.
    let px = rng.range(13.0, 17.0);
    let (cx, cy) = (max((2.0 * a.x / px).floor(), 2.0) as usize, max((2.0 * a.y / px).floor(), 2.0) as usize);
    let (bx, by) = (2.0 * a.x / cx as f64, 2.0 * a.y / cy as f64);
    let r = rng.range(1.3, 1.9);
    let top = a.h - 2.2;
    let mut posts = Vec::new();
    let kinds = [rng.next(), rng.next()];
    for i in 0..=cx { for j in 0..=cy {
        let (x, d) = (-a.x + bx * i as f64, -a.y + by * j as f64);
        if nearest(x, d) < r * 1.6 + 1.6 { continue; }
        posts.push(p2(x, d));
        t.push((p2(x, d), r * 1.6));
        m.el(Kind::Column, "column like a tower");
        for q in 0..4 {
            let e = q as f64 * PI / 2.0;
            let (c, s_) = (cos(e), sin(e));
            let s = move |u: f64, v: f64, o: f64| { let f = 1.0 + 0.35 * pow(max(v - (top - 4.0), 0.0) / 4.0, 2.0) + 0.16 * pow(max(2.4 - v, 0.0) / 2.4, 2.0); let (a, b) = (u * f, -(r * f + o)); p3(x + a * c - b * s_, d + a * s_ + b * c, v) };
            let mut v = -0.3;
            let mut level = 0;
            while v < top {
                let h = min([3.0, 4.5, 2.2][(level + i) % 3], top - v);
                m.quad(y.under, s(-r, v, -0.02), s(r, v, -0.02), s(r, v + h, -0.02), s(-r, v + h, -0.02));
                let mut own = Rng::new(kinds[(level + q) % 2] ^ level as u64);
                for (u0, u1) in [(-r, -r * 0.42), (-r * 0.34, r * 0.34), (r * 0.42, r)] { clad(m, &y, &s, u0 + 0.02, u1 - 0.02, v + 0.04, v + h - 0.04, 1.5, &mut own); }
                for u in [-r * 0.38, r * 0.38] { plate(m, if level % 3 == 1 { y.glow } else { y.under }, &s, u - 0.035, u + 0.035, v + 0.1, v + h - 0.1, -0.02, 0.02); }
                v += h; level += 1;
            }
        }
    } }
    // The roof: beams both ways, and between them shafts up to the day.
    m.el(Kind::Beam, "great beam");
    let b = r * 1.35;
    for i in 0..=cx { let x = -a.x + bx * i as f64; m.cube(y.shell, x - b, -a.y, top, x + b, a.y, a.h - 0.02); m.cube(y.trim, x - b * 0.6, -a.y, top - 0.12, x + b * 0.6, a.y, top); }
    for j in 0..=cy { let d = -a.y + by * j as f64; m.cube(y.shell, -a.x, d - b, top + 0.05, a.x, d + b, a.h - 0.02); m.cube(y.trim, -a.x, d - b * 0.6, top - 0.07, a.x, d + b * 0.6, top + 0.05); }
    for i in 0..cx { for j in 0..cy {
        let (x0, x1, d0, d1) = (-a.x + bx * i as f64 + b, -a.x + bx * (i + 1) as f64 - b, -a.y + by * j as f64 + b, -a.y + by * (j + 1) as f64 - b);
        m.el(Kind::Roof, "opening to the day");
        let e = 0.9;
        for q in 0..3 { let (f, z) = (e * q as f64 / 3.0, top + 0.5 + 0.55 * q as f64); for (p0, p1) in [(p2(x0, d0), p2(x1, d0 + f + 0.32)), (p2(x0, d1 - f - 0.32), p2(x1, d1)), (p2(x0, d0), p2(x0 + f + 0.32, d1)), (p2(x1 - f - 0.32, d0), p2(x1, d1))] { m.cube(if q == 1 { y.trim } else { y.shell }, p0.x, p0.y, z, p1.x, p1.y, z + 0.5); } }
        m.cube(Mat::Daylight, x0 + e, d0 + e, a.h - 0.12, x1 - e, d1 - e, a.h - 0.08);
        for q in 1..4 { let u = lerp(x0 + e, x1 - e, q as f64 / 4.0); m.bar(y.trim, p3(u, d0 + e, a.h - 0.3), p3(u, d1 - e, a.h - 0.3), 0.09, 0.3); let v = lerp(d0 + e, d1 - e, q as f64 / 4.0); m.bar(y.trim, p3(x0 + e, v, a.h - 0.3), p3(x1 - e, v, a.h - 0.3), 0.07, 0.24); }
    } }
    // People live in the walls.
    let z0 = 5.4;
    for (o, d, n, l) in [(p2(-a.x, a.y), p2(1.0, 0.0), p2(0.0, -1.0), 2.0 * a.x), (p2(a.x, a.y), p2(0.0, -1.0), p2(-1.0, 0.0), 2.0 * a.y), (p2(-a.x, -a.y), p2(0.0, 1.0), p2(1.0, 0.0), 2.0 * a.y), (p2(a.x, -a.y), p2(-1.0, 0.0), p2(0.0, 1.0), 2.0 * a.x)] {
        let s = move |u: f64, v: f64, t: f64| p3(o.x + d.x * u + n.x * (t + 0.02), o.y + d.y * u + n.y * (t + 0.02), v);
        dwellings(m, &s, l, z0, top - 0.2, &y, rng);
        // A gallery runs under them.
        m.el(Kind::Slab, "gallery");
        plate(m, y.shell, &s, 0.0, l, z0 - 0.75, z0 - 0.35, 0.0, 2.6);
        plate(m, Mat::Lamp, &s, 0.3, l - 0.3, z0 - 0.77, z0 - 0.76, 1.2, 0.05);
        let k = max(1.0, l / 6.0) as usize;
        for i in 0..=k { let u = l * i as f64 / k as f64; m.limb(y.trim, s(u, z0 - 2.4, 0.0), s(u, z0 - 0.75, 2.2), 0.13, 0.1, 10); }
        let k = (l / 3.4) as usize;
        for i in 0..k { let u = l * (i as f64 + 0.5) / k as f64; let q = s(u, 0.0, 0.0); if nearest(q.x, q.y) < 3.0 { continue; } clad(m, &y, &s, u - 1.6, u + 1.6, 0.0, z0 - 0.8, 1.5, &mut Rng::new(kinds[i % 2])); }
    }
    // Trees, bushes, grass that stands, and flowers.
    let clear = |x: f64, d: f64, q: f64| posts.iter().all(|p| dist2(*p, p2(x, d)) > r * 1.5 + q) && abs(d - bank(x)) > 2.0 + q && (abs(x) > 2.5 || d > -a.y + 9.0) && nearest(x, d) > 3.0 + q;
    for _ in 0..(a.x * a.y / 26.0) as usize { let (x, d) = (rng.range(-0.93, 0.93) * a.x, rng.range(-0.93, 0.93) * a.y); if clear(x, d, 1.0) && noise(x * 0.07, d * 0.07, e1 ^ 4) > 0.45 { let (h, k) = (rng.range(3.0, 7.5), rng.below(3) as u8); m.tree(x, d, land(x, d) - 0.05, h, k, rng); } }
    m.el(Kind::Tree, "tall grass");
    for _ in 0..(a.x * a.y * 3.2) as usize { let (x, d) = (rng.range(-0.97, 0.97) * a.x, rng.range(-0.97, 0.97) * a.y); let q = noise(x * 0.11, d * 0.11, e0 ^ 8); if clear(x, d, 0.0) && q > 0.3 { m.tuft(x, d, land(x, d) - 0.02, 0.14 + 0.5 * q * rng.unit(), 6, Mat::Grass, rng); if q > 0.62 && rng.chance(0.4) { let z = land(x, d) + rng.range(0.2, 0.42); m.limb(Mat::PlantLeaf, p3(x, d, z - 0.4), p3(x, d, z), 0.004, 0.003, 3); orb(m, [Mat::ShellWhite, Mat::Citrus, Mat::Blossom, Mat::Violet][(q * 40.0) as usize % 4], p3(x, d, z), p3(0.035, 0.035, 0.018), 6); } } }
    // Slides from the galleries down to the stream, winding round the columns.
    let hues = [Mat::Coral, Mat::Citrus, Mat::Lagoon, Mat::Aqua, Mat::Lime];
    let first = rng.below(5);
    for q in 0..3 {
        let side = if q % 2 == 0 { 1.0 } else { -1.0 };
        let z1 = [top * 0.72, top * 0.55, z0][q];
        let mut v = vec![p3(side * (a.x - 2.6), a.y * (0.55 - 0.5 * q as f64), z1 + 0.4)];
        let legs = 7 + rng.below(4);
        let mut row = (q + 1) as f64;
        for i in 1..=legs {
            let t = i as f64 / legs as f64;
            // Always through the middle of a bay, so that no column is hit.
            let c = ((cx as f64 - 0.5) * (1.0 - t * 0.7) - 0.0).floor().max(0.0);
            let x = side * (-a.x + bx * (if i % 2 == 0 { c } else { (c - 1.0).max(0.0) } + 0.5)) * if i % 3 == 0 { 0.8 } else { 1.0 };
            row = limit(row + if i % 2 == 0 { 1.0 } else { -1.0 } * if rng.chance(0.7) { 1.0 } else { 0.0 }, 0.0, cy as f64 - 1.0);
            let d = -a.y + by * (row + 0.5);
            v.push(p3(x, d, lerp(z1, 0.7, pow(t, 0.9))));
        }
        let l = v[v.len() - 1];
        v.push(p3(l.x - side * 3.0, bank(l.x) + 3.0, 0.45)); v.push(p3(l.x - side * 6.0, bank(l.x - side * 6.0), 0.16));
        let line = wire(&v, 22);
        let p0 = rng.range(0.0, 40.0);
        flume(m, &line, [0.62, 0.75, 0.9][q], hues[(first + q) % 5], &|s: f64| ((s + p0) / 26.0) as i64 % 3 == 1, &|x, d| land(limit(x, -a.x, a.x), limit(d, -a.y, a.y)), (true, true));
    }
}
