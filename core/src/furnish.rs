//! Furniture, and the rules for where it goes. Pieces stand against walls or
//! in the middle of a room, clear of doors, with space to use them.

use crate::kit::*;
use crate::math::*;
use crate::model::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Modern,
    Classic,
    Medieval,
    Roman,
    Chinese,
    Japanese,
}

pub struct Room {
    pub r: [f64; 4],
    pub z: f64,
    pub h: f64,
    /// Outside walls: south, east, north, west.
    pub out: [bool; 4],
    solid: Vec<[f64; 4]>,
    clear: Vec<[f64; 4]>,
    /// Doors: along y, position, middle, width.
    pub ways: Vec<(bool, f64, f64, f64)>,
    pub look: Look,
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Middle,
    Corner,
    Window,
}

fn hits(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] < b[2] - 1e-6 && b[0] < a[2] - 1e-6 && a[1] < b[3] - 1e-6 && b[1] < a[3] - 1e-6
}

impl Room {
    pub fn new(r: [f64; 4], z: f64, h: f64, out: [bool; 4], ways: Vec<(bool, f64, f64, f64)>, look: Look) -> Room {
        let mut clear = Vec::new();
        for (up, pos, mid, w) in ways.iter() {
            let g = 0.95;
            let (a, b) = (mid - w / 2.0 - 0.08, mid + w / 2.0 + 0.08);
            clear.push(if *up { [pos - g, a, pos + g, b] } else { [a, pos - g, b, pos + g] });
        }
        let i = |o: bool| if o { 0.2 } else { 0.08 };
        let r = [r[0] + i(out[3]), r[1] + i(out[0]), r[2] - i(out[1]), r[3] - i(out[2])];
        Room { r, z, h, out, solid: Vec::new(), clear, ways, look }
    }

    pub fn bar_off(&mut self, r: [f64; 4]) {
        self.solid.push(r);
    }

    /// Footprint of a piece `w` wide and from `d0` to `d1` off a wall.
    fn foot(&self, q: usize, u: f64, w: f64, d0: f64, d1: f64) -> [f64; 4] {
        let r = self.r;
        match q {
            0 => [r[0] + u, r[1] + d0, r[0] + u + w, r[1] + d1],
            1 => [r[2] - d1, r[1] + u, r[2] - d0, r[1] + u + w],
            2 => [r[2] - u - w, r[3] - d1, r[2] - u, r[3] - d0],
            _ => [r[0] + d0, r[3] - u - w, r[0] + d1, r[3] - u],
        }
    }

    /// Finds a stretch of wall for a piece `w` by `d` that needs `room` in
    /// front. Tall pieces keep off outside walls.
    fn wall(&mut self, w: f64, d: f64, room: f64, tall: bool, side: Side) -> Option<(f64, f64, u8)> {
        let r = self.r;
        let mut best = 1.0e9;
        let mut at = (0, 0.0);
        for q in 0..4 {
            let l = if q % 2 == 0 { r[2] - r[0] } else { r[3] - r[1] };
            let deep = if q % 2 == 0 { r[3] - r[1] } else { r[2] - r[0] };
            if w > l + 1e-6 || d + room * 0.7 > deep {
                continue;
            }
            let steps = ceil((l - w) / 0.12) as usize;
            for i in 0..steps + 1 {
                let u = if steps == 0 { 0.0 } else { (l - w) * i as f64 / steps as f64 };
                let body = self.foot(q, u, w, 0.0, d);
                let front = self.foot(q, u, w, d, d + room);
                let mut free = true;
                for s in self.solid.iter() {
                    free = free && !hits(s, &body) && !hits(s, &front);
                }
                for s in self.clear.iter() {
                    free = free && !hits(s, &body);
                }
                if !free {
                    continue;
                }
                let off = u + w / 2.0 - l / 2.0;
                let off = if off < 0.0 { -off } else { off };
                let mut cost = match side {
                    Side::Middle => off * 2.0,
                    _ => (l - w) / 2.0 - off,
                };
                if tall && self.out[q] {
                    cost += 6.0;
                }
                if side == Side::Window {
                    cost += if self.out[q] { -4.0 } else { 0.0 };
                }
                for (up, pos, mid, _) in self.ways.iter() {
                    // Not on the wall with the door, if there is a choice.
                    let edge = [r[1], r[2], r[3], r[0]][q];
                    let same = *up == (q % 2 == 1) && pos - edge < 0.5 && edge - pos < 0.5;
                    if same {
                        cost += 1.2;
                    }
                    let _ = mid;
                }
                if cost < best {
                    best = cost;
                    at = (q, u);
                }
            }
        }
        if best > 1.0e8 {
            return None;
        }
        let (q, u) = at;
        let body = self.foot(q, u, w, 0.0, d);
        let front = self.foot(q, u, w, d, d + room);
        self.solid.push(body);
        self.clear.push(front);
        let p = match q {
            0 => (r[0] + u, r[1]),
            1 => (r[2], r[1] + u),
            2 => (r[2] - u, r[3]),
            _ => (r[0], r[3] - u),
        };
        Some((p.0, p.1, q as u8))
    }

    /// The free place nearest to the middle of the room.
    fn middle(&mut self, w: f64, d: f64, gap: f64) -> Option<(f64, f64)> {
        let r = self.r;
        let (cx, cy) = ((r[0] + r[2] - w) / 2.0, (r[1] + r[3] - d) / 2.0);
        let mut best = 1.0e9;
        let mut at = (0.0, 0.0);
        for i in 0..21 {
            for j in 0..21 {
                let x = lerp(r[0] + gap, r[2] - gap - w, i as f64 / 20.0);
                let y = lerp(r[1] + gap, r[3] - gap - d, j as f64 / 20.0);
                if r[2] - r[0] < w + 2.0 * gap || r[3] - r[1] < d + 2.0 * gap {
                    return None;
                }
                let b = [x, y, x + w, y + d];
                let wide = [x - gap * 0.8, y - gap * 0.8, x + w + gap * 0.8, y + d + gap * 0.8];
                let mut free = true;
                for s in self.solid.iter() {
                    free = free && !hits(s, &wide);
                }
                for s in self.clear.iter() {
                    free = free && !hits(s, &b);
                }
                let c = dist2(p2(x, y), p2(cx, cy));
                if free && c < best {
                    best = c;
                    at = (x, y);
                }
            }
        }
        if best > 1.0e8 {
            return None;
        }
        self.solid.push([at.0, at.1, at.0 + w, at.1 + d]);
        Some(at)
    }
}

pub fn soft(m: &mut Model, mat: Mat, a: V3, b: V3, r: f64, puff: f64) {
    let c = mul(add(a, b), 0.5);
    let h = mul(sub(b, a), 0.5);
    let r = min(r, min(h.x, min(h.y, h.z)) * 0.95);
    let cuts = |e: f64| [-e, -e + r * 0.3, -e + r, 0.0, e - r, e - r * 0.3, e];
    let shape = |p: V3| -> (V3, V3) {
        let q = p3(limit(p.x, -h.x + r, h.x - r), limit(p.y, -h.y + r, h.y - r), limit(p.z, -h.z + r, h.z - r));
        let n = unit(sub(p, q));
        let (u, v) = (p.x / h.x, p.y / h.y);
        let lift = puff * (1.0 - u * u) * (1.0 - v * v) * if p.z > 0.0 { 1.0 } else { 0.0 };
        (add(c, add(add(q, mul(n, r)), p3(0.0, 0.0, lift))), n)
    };
    for f in 0..5 {
        // Four sides and the top. Nobody looks under a cushion.
        let (gu, gv) = match f {
            0 | 1 => (cuts(h.x), cuts(h.z)),
            2 | 3 => (cuts(h.y), cuts(h.z)),
            _ => (cuts(h.x), cuts(h.y)),
        };
        let at = |i: usize, j: usize| match f {
            0 => p3(gu[i], -h.y, gv[j]),
            1 => p3(-gu[i], h.y, gv[j]),
            2 => p3(h.x, gu[i], gv[j]),
            3 => p3(-h.x, -gu[i], gv[j]),
            _ => p3(gu[i], gv[j], h.z),
        };
        for i in 0..6 {
            for j in 0..6 {
                let (p, q, s, t) = (shape(at(i, j)), shape(at(i + 1, j)), shape(at(i + 1, j + 1)), shape(at(i, j + 1)));
                m.tri_n(mat, p.0, q.0, s.0, p.1, q.1, s.1);
                m.tri_n(mat, p.0, s.0, t.0, p.1, s.1, t.1);
            }
        }
    }
}

fn legs(m: &mut Model, mat: Mat, w: f64, d: f64, h: f64, t: f64, i: f64) {
    for (x, y) in [(i, i), (w - i - t, i), (i, d - i - t), (w - i - t, d - i - t)] {
        m.cube(mat, x, y, 0.0, x + t, y + t, h);
    }
}

/// Cloth that hangs in folds.
pub fn drape(m: &mut Model, mat: Mat, a: V3, b: V3, h: f64, folds: usize, deep: f64) {
    let d = sub(b, a);
    let side = unit(p3(d.y, -d.x, 0.0));
    let n = folds * 6;
    let mut g = Vec::new();
    for k in 0..4 {
        let t = k as f64 / 3.0;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let s = i as f64 / n as f64;
            let w = sin(s * folds as f64 * TAU) * deep * (0.7 + 0.5 * (1.0 - t)) + deep * 0.4 * sin(s * 17.0 + t);
            let p = add(add(a, mul(d, s)), mul(side, w));
            row.push(p3(p.x, p.y, a.z + h * t));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
}

// Pieces. Each stands with its back at y = 0 and looks along +y.

fn bed(m: &mut Model, w: f64, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "bed");
    let l = 2.08;
    let wood = if look == Look::Modern { Mat::Oak } else { Mat::DarkTimber };
    m.cube(wood, 0.0, 0.05, 0.14, w, l, 0.3);
    legs(m, wood, w, l, 0.14, 0.07, 0.05);
    if look == Look::Modern {
        soft(m, Mat::Fabric, p3(-0.06, 0.0, 0.12), p3(w + 0.06, 0.12, 1.12), 0.05, 0.0);
    } else {
        m.cube(wood, 0.0, 0.0, 0.0, w, 0.06, 1.15);
        m.cube(wood, 0.0, l - 0.05, 0.0, w, l, 0.62);
    }
    if look == Look::Medieval {
        for (x, y) in [(0.0, 0.0), (w - 0.08, 0.0), (0.0, l - 0.08), (w - 0.08, l - 0.08)] {
            m.cube(wood, x, y, 0.0, x + 0.08, y + 0.08, 1.95);
        }
        m.cube(Mat::Curtain, 0.0, 0.0, 1.93, w, l, 1.99);
        for x in [0.02, w - 0.02] {
            drape(m, Mat::Curtain, p3(x, 0.04, 0.3), p3(x, 0.55, 0.3), 1.62, 3, 0.035);
            drape(m, Mat::Curtain, p3(x, l - 0.5, 0.3), p3(x, l - 0.05, 0.3), 1.62, 3, 0.035);
        }
    }
    soft(m, Mat::Linen, p3(0.03, 0.1, 0.28), p3(w - 0.03, l - 0.04, 0.52), 0.07, 0.02);
    let n = if w > 1.25 { 2 } else { 1 };
    for i in 0..n {
        let u = w * (i as f64 + 0.5) / n as f64;
        soft(m, Mat::Linen, p3(u - 0.32, 0.17, 0.5), p3(u + 0.32, 0.57, 0.64), 0.07, 0.05);
        if look == Look::Modern && n == 2 {
            soft(m, Mat::Curtain, p3(u - 0.24, 0.42, 0.54), p3(u + 0.24, 0.66, 0.78), 0.07, 0.03);
        }
    }
    // The cover, with a soft surface and a turned-down edge.
    let cover = [Mat::Linen, Mat::Curtain, Mat::Fabric][rng.below(3)];
    let k = rng.range(0.0, 50.0);
    let mut g = Vec::new();
    for j in 0..15 {
        let v = lerp(0.74, l - 0.02, j as f64 / 14.0);
        let mut row = Vec::new();
        for i in 0..15 {
            let t = i as f64 / 14.0;
            let (x, z) = if t < 0.15 { (-0.035, lerp(0.24, 0.52, t / 0.15)) } else if t > 0.85 { (w + 0.035, lerp(0.52, 0.24, (t - 0.85) / 0.15)) } else { (lerp(-0.02, w + 0.02, (t - 0.15) / 0.7), 0.575) };
            let f = noise(x * 5.0 + k, v * 3.0, 3) * 0.045 + noise(x * 11.0, v * 9.0 + k, 5) * 0.015;
            row.push(p3(x, v, z + f - if j == 14 { 0.12 } else { 0.0 }));
        }
        g.push(row);
    }
    m.grid(cover, &g, false, 1);
    soft(m, if cover == Mat::Linen { Mat::Curtain } else { Mat::Linen }, p3(-0.03, 0.68, 0.5), p3(w + 0.03, 0.95, 0.64), 0.05, 0.0);
    if look == Look::Modern && w > 1.25 {
        soft(m, Mat::Rug, p3(-0.05, l - 0.65, 0.5), p3(w + 0.05, l - 0.2, 0.655), 0.03, 0.0);
    }
}

fn lamp(m: &mut Model, x: f64, y: f64, z: f64, tall: bool) {
    let h = if tall { 1.45 } else { 0.3 };
    m.el(Kind::Furniture, "lamp");
    m.lathe(Mat::DarkMetal, x, y, &[(0.0, z), (0.1, z), (0.1, z + 0.02), (0.014, z + 0.03), (0.014, z + h)], 14, 0.0, TAU, 2);
    m.lathe(Mat::Lamp, x, y, &[(0.13, z + h), (0.1, z + h + 0.2)], 18, 0.0, TAU, 1);
}

fn nightstand(m: &mut Model, look: Look) {
    m.el(Kind::Furniture, "bedside table");
    let wood = if look == Look::Modern { Mat::Oak } else { Mat::DarkTimber };
    m.cube(wood, 0.0, 0.0, 0.16, 0.45, 0.4, 0.5);
    legs(m, wood, 0.45, 0.4, 0.16, 0.04, 0.02);
    m.cube(wood, 0.02, 0.4, 0.19, 0.43, 0.415, 0.32);
    m.cube(wood, 0.02, 0.4, 0.34, 0.43, 0.415, 0.48);
    lamp(m, 0.22, 0.16, 0.5, false);
}

fn wardrobe(m: &mut Model, w: f64, h: f64, look: Look) {
    m.el(Kind::Furniture, "wardrobe");
    let mat = match look {
        Look::Modern => Mat::Ceiling,
        Look::Medieval => Mat::DarkTimber,
        _ => Mat::DoorWood,
    };
    m.cube(mat, 0.0, 0.0, 0.06, w, 0.58, h);
    m.cube(Mat::DarkMetal, 0.03, 0.02, 0.0, w - 0.03, 0.53, 0.06);
    let n = max(1.0, ceil(w / 0.62)) as usize;
    for i in 0..n {
        let (a, b) = (w * i as f64 / n as f64 + 0.004, w * (i + 1) as f64 / n as f64 - 0.004);
        m.cube(mat, a, 0.58, 0.08, b, 0.602, h - 0.01);
        let x = if i % 2 == 0 { b - 0.05 } else { a + 0.035 };
        m.cube(Mat::DarkMetal, x, 0.602, h * 0.38, x + 0.014, 0.622, h * 0.56);
    }
}

fn chair(m: &mut Model, look: Look) {
    let wood = if look == Look::Modern { Mat::Oak } else { Mat::DarkTimber };
    legs(m, wood, 0.46, 0.46, 0.43, 0.035, 0.02);
    m.cube(wood, 0.02, 0.02, 0.4, 0.44, 0.44, 0.44);
    if look == Look::Modern || look == Look::Classic {
        soft(m, Mat::Fabric, p3(0.02, 0.03, 0.43), p3(0.44, 0.45, 0.49), 0.025, 0.012);
    }
    m.cube(wood, 0.02, 0.02, 0.44, 0.055, 0.05, 0.9);
    m.cube(wood, 0.405, 0.02, 0.44, 0.44, 0.05, 0.9);
    if look == Look::Medieval {
        m.cube(wood, 0.05, 0.02, 0.5, 0.41, 0.045, 0.9);
    } else {
        soft(m, if look == Look::Modern { Mat::Fabric } else { wood }, p3(0.03, 0.01, 0.62), p3(0.43, 0.06, 0.9), 0.02, 0.0);
    }
}

fn plate(m: &mut Model, x: f64, y: f64, z: f64) {
    m.lathe(Mat::Ceramic, x, y, &[(0.0, z + 0.006), (0.08, z + 0.006), (0.13, z + 0.022), (0.128, z + 0.026)], 18, 0.0, TAU, 1);
}

fn dining(m: &mut Model, w: f64, d: f64, look: Look, laid: bool) {
    m.el(Kind::Furniture, "table");
    let wood = if look == Look::Modern { Mat::Oak } else { Mat::DarkTimber };
    m.cube(wood, 0.0, 0.0, 0.715, w, d, 0.75);
    if look == Look::Medieval {
        for x in [0.35, w - 0.45] {
            m.cube(wood, x, d * 0.42, 0.0, x + 0.1, d * 0.58, 0.72);
            m.cube(wood, x - 0.03, 0.08, 0.0, x + 0.13, d - 0.08, 0.08);
            m.cube(wood, x - 0.02, 0.1, 0.64, x + 0.12, d - 0.1, 0.715);
        }
        m.cube(wood, 0.4, d / 2.0 - 0.03, 0.3, w - 0.4, d / 2.0 + 0.03, 0.42);
        for y in [-0.42, d + 0.14] {
            m.el(Kind::Furniture, "bench");
            m.cube(wood, 0.1, y, 0.42, w - 0.1, y + 0.28, 0.47);
            for x in [0.3, w - 0.36] {
                m.cube(wood, x, y + 0.03, 0.0, x + 0.06, y + 0.25, 0.42);
            }
        }
        m.el(Kind::Furniture, "tableware");
        for i in 0..3 {
            let x = w * (i as f64 + 0.5) / 3.0;
            m.lathe(Mat::ClayTile, x, d * 0.5, &[(0.0, 0.75), (0.07, 0.75), (0.1, 0.83), (0.05, 0.92), (0.065, 0.97)], 14, 0.0, TAU, 1);
            m.lathe(Mat::Timber, x + 0.2, d * 0.28, &[(0.0, 0.76), (0.07, 0.765), (0.1, 0.8)], 14, 0.0, TAU, 1);
        }
        return;
    }
    legs(m, wood, w, d, 0.715, 0.065, 0.04);
    let n = max(1.0, (w / 0.62).floor()) as usize;
    m.el(Kind::Furniture, "chairs");
    for i in 0..n {
        let u = w * (i as f64 + 0.5) / n as f64;
        let f = m.seat(u - 0.23, -0.34, 0.0, 0);
        chair(m, look);
        m.frame = f;
        let f = m.seat(u + 0.23, d + 0.34, 0.0, 2);
        chair(m, look);
        m.frame = f;
    }
    if laid {
        m.el(Kind::Furniture, "tableware");
        for i in 0..n {
            let u = w * (i as f64 + 0.5) / n as f64;
            for y in [0.2, d - 0.2] {
                plate(m, u, y, 0.75);
                m.lathe(Mat::Glass, u + 0.18, y, &[(0.028, 0.752), (0.035, 0.86)], 10, 0.0, TAU, 1);
            }
        }
        m.lathe(Mat::Ceramic, w / 2.0, d / 2.0, &[(0.0, 0.752), (0.06, 0.755), (0.09, 0.84), (0.045, 0.95), (0.055, 0.99)], 18, 0.0, TAU, 1);
        sprig(m, w / 2.0, d / 2.0, 0.97, 0.3);
    }
}

/// A handful of leaves on stems.
fn sprig(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    for i in 0..26 {
        let a = i as f64 * 2.4;
        let t = (i as f64 + 1.0) / 26.0;
        let out = h * (0.2 + 0.5 * t);
        let top = p3(x + out * cos(a), y + out * sin(a), z + h * (1.15 - 0.6 * t));
        let foot = p3(x + 0.01 * cos(a), y + 0.01 * sin(a), z);
        let side = mul(p3(-sin(a), cos(a), 0.0), h * 0.09);
        let mid = add(mul(add(top, foot), 0.5), p3(0.0, 0.0, h * 0.12));
        m.tri(Mat::Leaf, foot, add(mid, side), top);
        m.tri(Mat::Leaf, foot, top, sub(mid, side));
    }
}

fn plant(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    m.el(Kind::Furniture, "plant");
    m.lathe(Mat::Ceramic, x, y, &[(0.0, z), (0.13, z), (0.18, z + 0.32), (0.16, z + 0.32), (0.155, z + 0.28), (0.0, z + 0.28)], 20, 0.0, TAU, 2);
    m.lathe(Mat::DarkTimber, x, y, &[(0.015, z + 0.28), (0.01, z + h * 0.6)], 6, 0.0, TAU, 1);
    sprig(m, x, y, z + 0.3, h * 0.5);
    sprig(m, x, y, z + h * 0.45, h * 0.52);
}

fn sofa(m: &mut Model, w: f64, look: Look) {
    m.el(Kind::Furniture, "sofa");
    let mat = if look == Look::Classic { Mat::Leather } else { Mat::Fabric };
    legs(m, Mat::DarkTimber, w, 0.92, 0.12, 0.05, 0.05);
    soft(m, mat, p3(0.0, 0.02, 0.11), p3(w, 0.92, 0.32), 0.04, 0.0);
    soft(m, mat, p3(0.0, 0.0, 0.2), p3(w, 0.24, 0.82), 0.07, 0.0);
    for x in [0.0, w - 0.2] {
        soft(m, mat, p3(x, 0.02, 0.2), p3(x + 0.2, 0.92, 0.62), 0.07, 0.0);
    }
    let n = max(1.0, (w / 0.85).floor()) as usize;
    let s = (w - 0.4) / n as f64;
    for i in 0..n {
        let x = 0.2 + s * i as f64;
        soft(m, mat, p3(x + 0.006, 0.22, 0.3), p3(x + s - 0.006, 0.95, 0.47), 0.06, 0.025);
        soft(m, mat, p3(x + 0.015, 0.2, 0.45), p3(x + s - 0.015, 0.4, 0.86), 0.08, 0.0);
    }
    soft(m, Mat::Linen, p3(0.24, 0.36, 0.48), p3(0.66, 0.52, 0.84), 0.07, 0.0);
    if w > 1.6 {
        soft(m, Mat::Curtain, p3(w - 0.68, 0.36, 0.48), p3(w - 0.26, 0.52, 0.84), 0.07, 0.0);
    }
}

fn armchair(m: &mut Model, look: Look) {
    m.el(Kind::Furniture, "armchair");
    let mat = if look == Look::Classic { Mat::Leather } else { Mat::Curtain };
    legs(m, Mat::Oak, 0.8, 0.8, 0.16, 0.04, 0.05);
    soft(m, mat, p3(0.0, 0.0, 0.15), p3(0.8, 0.2, 0.92), 0.08, 0.0);
    for x in [0.0, 0.65] {
        soft(m, mat, p3(x, 0.05, 0.15), p3(x + 0.15, 0.8, 0.6), 0.06, 0.0);
    }
    soft(m, mat, p3(0.13, 0.16, 0.15), p3(0.67, 0.82, 0.46), 0.07, 0.03);
}

fn books(m: &mut Model, x0: f64, x1: f64, y: f64, z: f64, tall: f64, rng: &mut Rng) {
    let mut x = x0;
    let old = m.tint;
    let mats = [Mat::Books, Mat::RedPaint, Mat::GlazedTile, Mat::Linen, Mat::Slate, Mat::Leather, Mat::SignBlue, Mat::Curtain];
    while x < x1 {
        let w = rng.range(0.018, 0.05);
        if x + w > x1 || rng.chance(0.05) {
            break;
        }
        m.tint = rng.range(-90.0, 90.0) as i8;
        let h = tall * rng.range(0.68, 0.95);
        m.cube(mats[rng.below(8)], x, y + 0.03, z, x + w - 0.002, y + rng.range(0.19, 0.24), z + h);
        x += w;
    }
    m.tint = old;
}

fn shelves(m: &mut Model, w: f64, h: f64, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "bookcase");
    let wood = if look == Look::Modern { Mat::Oak } else { Mat::DarkTimber };
    m.cube(wood, 0.0, 0.0, 0.0, w, 0.02, h);
    let bays = max(1.0, ceil(w / 0.95)) as usize;
    for i in 0..bays + 1 {
        let x = (w - 0.025) * i as f64 / bays as f64;
        m.cube(wood, x, 0.0, 0.0, x + 0.025, 0.3, h);
    }
    let n = max(2.0, (h / 0.35).floor()) as usize;
    for k in 0..n + 1 {
        let z = 0.06 + (h - 0.09) * k as f64 / n as f64;
        m.cube(wood, 0.0, 0.0, z, w, 0.3, z + 0.025);
        if k == n {
            break;
        }
        for i in 0..bays {
            let (a, b) = (w * i as f64 / bays as f64 + 0.04, w * (i + 1) as f64 / bays as f64 - 0.03);
            if rng.chance(0.16) {
                m.lathe(Mat::Ceramic, (a + b) / 2.0, 0.15, &[(0.0, z + 0.026), (0.06, z + 0.026), (0.08, z + 0.1), (0.03, z + 0.2)], 14, 0.0, TAU, 1);
            } else {
                books(m, a, b, 0.0, z + 0.025, (h - 0.09) / n as f64 - 0.03, rng);
            }
        }
    }
}

fn television(m: &mut Model, w: f64) {
    m.el(Kind::Furniture, "media unit");
    m.cube(Mat::Oak, 0.0, 0.0, 0.18, w, 0.42, 0.5);
    for i in 0..4 {
        let (a, b) = (w * i as f64 / 4.0 + 0.004, w * (i + 1) as f64 / 4.0 - 0.004);
        m.cube(Mat::Oak, a, 0.42, 0.19, b, 0.438, 0.49);
    }
    m.el(Kind::Furniture, "television");
    let (a, b) = (w / 2.0 - 0.72, w / 2.0 + 0.72);
    m.cube(Mat::DarkMetal, a, 0.05, 0.75, b, 0.085, 1.58);
    m.cube(Mat::Screen, a + 0.01, 0.085, 0.76, b - 0.01, 0.088, 1.57);
}

fn coffee_table(m: &mut Model, w: f64, d: f64, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "coffee table");
    let (top, leg) = if look == Look::Modern { (Mat::Marble, Mat::DarkMetal) } else { (Mat::DarkTimber, Mat::DarkTimber) };
    m.cube(top, 0.0, 0.0, 0.36, w, d, 0.395);
    legs(m, leg, w, d, 0.36, 0.03, 0.03);
    books(m, w * 0.12, w * 0.13, 0.1, 0.395, 0.1, rng);
    m.cube(Mat::Books, w * 0.15, d * 0.3, 0.395, w * 0.15 + 0.3, d * 0.3 + 0.22, 0.425);
    m.cube(Mat::Linen, w * 0.15 + 0.02, d * 0.3 + 0.02, 0.425, w * 0.15 + 0.27, d * 0.3 + 0.2, 0.45);
    m.lathe(Mat::Ceramic, w * 0.7, d * 0.5, &[(0.0, 0.396), (0.05, 0.4), (0.14, 0.46), (0.135, 0.465)], 18, 0.0, TAU, 1);
}

fn desk(m: &mut Model, w: f64, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "desk");
    let wood = if look == Look::Modern { Mat::Oak } else { Mat::DarkTimber };
    m.cube(wood, 0.0, 0.0, 0.71, w, 0.68, 0.74);
    legs(m, if look == Look::Modern { Mat::DarkMetal } else { wood }, w, 0.68, 0.71, 0.04, 0.03);
    m.cube(wood, w - 0.44, 0.06, 0.4, w - 0.06, 0.6, 0.71);
    if look == Look::Modern {
        m.cube(Mat::DarkMetal, w * 0.42 - 0.1, 0.12, 0.74, w * 0.42 + 0.1, 0.3, 0.75);
        m.cube(Mat::DarkMetal, w * 0.42 - 0.02, 0.16, 0.75, w * 0.42 + 0.02, 0.18, 0.95);
        m.cube(Mat::DarkMetal, w * 0.42 - 0.31, 0.18, 0.88, w * 0.42 + 0.31, 0.2, 1.24);
        m.cube(Mat::Screen, w * 0.42 - 0.3, 0.2, 0.89, w * 0.42 + 0.3, 0.203, 1.23);
        m.cube(Mat::DarkMetal, w * 0.42 - 0.22, 0.4, 0.74, w * 0.42 + 0.22, 0.53, 0.755);
    } else {
        m.cube(Mat::Linen, w * 0.35, 0.25, 0.74, w * 0.35 + 0.21, 0.55, 0.745);
    }
    books(m, 0.06, 0.32, 0.02, 0.74, 0.26, rng);
    lamp(m, w - 0.16, 0.16, 0.74, false);
    m.el(Kind::Furniture, "chair");
    let f = m.seat(w * 0.42 + 0.23, 1.05, 0.0, 2);
    chair(m, look);
    m.frame = f;
}

/// Base units with a sink and hob, a worktop, and wall units with a hood.
fn kitchen_run(m: &mut Model, w: f64, look: Look, tall: bool) {
    m.el(Kind::Furniture, "kitchen units");
    let front = if look == Look::Modern { Mat::Ceiling } else { Mat::GlazedTile };
    m.cube(Mat::DarkMetal, 0.0, 0.0, 0.0, w, 0.52, 0.1);
    m.cube(front, 0.0, 0.0, 0.1, w, 0.57, 0.87);
    let n = max(1.0, ceil(w / 0.6)) as usize;
    let s = w / n as f64;
    let hob = if n > 3 { n - 2 } else { n - 1 };
    let sink = if n > 2 { 1 } else { 0 };
    for i in 0..n {
        let (a, b) = (s * i as f64 + 0.003, s * (i + 1) as f64 - 0.003);
        if i == hob {
            m.cube(Mat::DarkMetal, a, 0.57, 0.12, b, 0.592, 0.86);
            m.cube(Mat::Screen, a + 0.06, 0.592, 0.24, b - 0.06, 0.595, 0.6);
            m.cube(Mat::Chrome, a + 0.06, 0.592, 0.69, b - 0.06, 0.63, 0.71);
        } else if i % 3 == 2 {
            for (z0, z1) in [(0.115, 0.36), (0.366, 0.61), (0.616, 0.86)] {
                m.cube(front, a, 0.57, z0, b, 0.59, z1);
                m.cube(Mat::DarkMetal, a + s * 0.25, 0.59, z1 - 0.05, b - s * 0.25, 0.61, z1 - 0.038);
            }
        } else {
            m.cube(front, a, 0.57, 0.115, b, 0.59, 0.86);
            m.cube(Mat::DarkMetal, b - 0.06, 0.59, 0.62, b - 0.048, 0.61, 0.78);
        }
    }
    m.el(Kind::Furniture, "worktop");
    let x = s * sink as f64 + 0.05;
    let (sx0, sx1) = (x, x + s - 0.1);
    let t = Mat::Worktop;
    m.cube(t, 0.0, 0.0, 0.87, sx0, 0.61, 0.905);
    m.cube(t, sx1, 0.0, 0.87, w, 0.61, 0.905);
    m.cube(t, sx0, 0.0, 0.87, sx1, 0.13, 0.905);
    m.cube(t, sx0, 0.5, 0.87, sx1, 0.61, 0.905);
    m.el(Kind::Furniture, "sink");
    m.cube(Mat::Chrome, sx0, 0.13, 0.72, sx1, 0.5, 0.725);
    for (a, b, c, d) in [(sx0, 0.13, sx0 + 0.006, 0.5), (sx1 - 0.006, 0.13, sx1, 0.5), (sx0, 0.13, sx1, 0.136), (sx0, 0.494, sx1, 0.5)] {
        m.cube(Mat::Chrome, a, b, 0.72, c, d, 0.907);
    }
    let c = (sx0 + sx1) / 2.0;
    tap(m, c, 0.08, 0.905, 0.3);
    m.el(Kind::Furniture, "hob");
    let h0 = s * hob as f64 + 0.03;
    m.cube(Mat::Screen, h0, 0.07, 0.905, h0 + s - 0.06, 0.54, 0.912);
    m.lathe(Mat::Chrome, h0 + s * 0.3, 0.2, &[(0.0, 0.914), (0.09, 0.914), (0.09, 1.03), (0.084, 1.03), (0.084, 0.93), (0.0, 0.93)], 18, 0.0, TAU, 2);
    m.el(Kind::Partition, "splashback");
    m.cube(Mat::Tile, 0.0, 0.0, 0.905, w, 0.012, 1.45);
    if tall {
        m.el(Kind::Furniture, "wall units");
        for i in 0..n {
            let (a, b) = (s * i as f64 + 0.002, s * (i + 1) as f64 - 0.002);
            if i == hob {
                m.cube(Mat::Chrome, a, 0.0, 1.55, b, 0.45, 1.62);
                m.cube(Mat::Chrome, a + s * 0.28, 0.0, 1.62, b - s * 0.28, 0.26, 2.2);
            } else {
                m.cube(front, a, 0.0, 1.45, b, 0.33, 2.2);
                m.cube(front, a, 0.33, 1.45, b, 0.35, 2.2);
            }
        }
    }
    m.el(Kind::Furniture, "kitchenware");
    m.cube(Mat::Oak, w - 0.42, 0.08, 0.905, w - 0.1, 0.1, 1.2);
    sprig(m, 0.12, 0.2, 1.0, 0.2);
    m.lathe(Mat::ClayTile, 0.12, 0.2, &[(0.0, 0.906), (0.05, 0.906), (0.065, 1.01)], 12, 0.0, TAU, 1);
}

fn tap(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    m.drum(Mat::Chrome, x, y, 0.014, z, z + h, 10);
    m.bar(Mat::Chrome, p3(x, y, z + h), p3(x, y + 0.19, z + h - 0.01), 0.022, 0.022);
    m.drum(Mat::Chrome, x, y + 0.18, 0.011, z + h - 0.06, z + h, 8);
}

fn fridge(m: &mut Model) {
    m.el(Kind::Furniture, "refrigerator");
    m.cube(Mat::Steel, 0.0, 0.0, 0.03, 0.7, 0.62, 1.95);
    m.cube(Mat::Steel, 0.0, 0.625, 0.04, 0.7, 0.66, 0.72);
    m.cube(Mat::Steel, 0.0, 0.625, 0.73, 0.7, 0.66, 1.95);
    for (a, b) in [(0.45, 0.68), (0.78, 1.4)] {
        m.cube(Mat::Chrome, 0.05, 0.68, a, 0.07, 0.7, b);
    }
}

fn island(m: &mut Model, w: f64) {
    m.el(Kind::Furniture, "kitchen island");
    m.cube(Mat::Oak, 0.04, 0.04, 0.08, w - 0.04, 0.62, 0.87);
    m.cube(Mat::Marble, 0.0, 0.0, 0.87, w, 0.95, 0.92);
    m.cube(Mat::DarkMetal, 0.08, 0.08, 0.0, w - 0.08, 0.58, 0.08);
    let n = max(1.0, (w / 0.62).floor()) as usize;
    m.el(Kind::Furniture, "stools");
    for i in 0..n {
        let x = w * (i as f64 + 0.5) / n as f64;
        m.lathe(Mat::Oak, x, 1.0, &[(0.0, 0.66), (0.17, 0.655), (0.18, 0.69), (0.0, 0.7)], 16, 0.0, TAU, 1);
        for k in 0..4 {
            let a = k as f64 * PI / 2.0 + PI / 4.0;
            m.bar(Mat::DarkMetal, p3(x + 0.2 * cos(a), 1.0 + 0.2 * sin(a), 0.0), p3(x + 0.12 * cos(a), 1.0 + 0.12 * sin(a), 0.66), 0.022, 0.022);
        }
    }
    m.el(Kind::Furniture, "fruit bowl");
    m.lathe(Mat::Ceramic, w * 0.3, 0.45, &[(0.0, 0.922), (0.06, 0.925), (0.16, 1.0), (0.155, 1.005), (0.0, 0.95)], 20, 0.0, TAU, 1);
    for i in 0..5 {
        let a = i as f64 * 1.3;
        m.dome(if i % 2 == 0 { Mat::RedPaint } else { Mat::Crop }, w * 0.3 + 0.07 * cos(a), 0.45 + 0.07 * sin(a), 0.97, 0.042, 0.0, 10);
    }
}

fn toilet(m: &mut Model) {
    m.el(Kind::Furniture, "toilet");
    soft(m, Mat::Ceramic, p3(0.02, 0.0, 0.42), p3(0.4, 0.17, 0.8), 0.03, 0.0);
    m.cube(Mat::Chrome, 0.17, 0.05, 0.8, 0.25, 0.11, 0.806);
    let mut g = Vec::new();
    for (k, z) in [(0.62, 0.0), (0.66, 0.15), (0.95, 0.34), (1.0, 0.4), (0.97, 0.42), (0.0, 0.425)] {
        let mut row = Vec::new();
        for i in 0..21 {
            let a = (i % 20) as f64 / 20.0 * TAU;
            row.push(p3(0.21 + 0.19 * k * cos(a), 0.38 + 0.26 * k * sin(a), z));
        }
        g.push(row);
    }
    m.grid(Mat::Ceramic, &g, true, 1);
}

fn vanity(m: &mut Model, w: f64) {
    m.el(Kind::Furniture, "washbasin");
    m.cube(Mat::Oak, 0.0, 0.0, 0.45, w, 0.44, 0.8);
    m.cube(Mat::Oak, 0.004, 0.44, 0.46, w - 0.004, 0.455, 0.79);
    m.cube(Mat::Worktop, 0.0, 0.0, 0.8, w, 0.47, 0.83);
    let c = w / 2.0;
    m.lathe(Mat::Ceramic, c, 0.25, &[(0.0, 0.831), (0.12, 0.832), (0.19, 0.94), (0.183, 0.945), (0.1, 0.85), (0.0, 0.845)], 24, 0.0, TAU, 1);
    tap(m, c, 0.045, 0.83, 0.22);
    m.el(Kind::Furniture, "mirror");
    m.cube(Mat::DarkMetal, 0.03, 0.0, 1.1, w - 0.03, 0.02, 1.95);
    m.cube(Mat::Mirror, 0.045, 0.02, 1.115, w - 0.045, 0.023, 1.935);
    m.cube(Mat::Lamp, 0.1, 0.0, 2.0, w - 0.1, 0.05, 2.03);
}

fn tub(m: &mut Model, l: f64) {
    m.el(Kind::Furniture, "bath");
    let mut g = Vec::new();
    for (k, z) in [(0.86, 0.0), (0.97, 0.25), (1.0, 0.56), (0.97, 0.575), (0.93, 0.56), (0.84, 0.2), (0.0, 0.17)] {
        let mut row = Vec::new();
        for i in 0..33 {
            let a = (i % 32) as f64 / 32.0 * TAU;
            let (c, s) = (cos(a), sin(a));
            // Between an ellipse and a rectangle.
            let f = 1.0 / root(root(c * c * c * c + s * s * s * s));
            row.push(p3(l / 2.0 + l / 2.0 * k * c * f, 0.38 + 0.36 * k * s * f, z));
        }
        g.push(row);
    }
    m.grid(Mat::Ceramic, &g, true, 1);
    tap(m, 0.2, 0.03, 0.57, 0.18);
}

fn shower(m: &mut Model, w: f64, d: f64, h: f64) {
    m.el(Kind::Furniture, "shower");
    m.cube(Mat::Ceramic, 0.0, 0.0, 0.0, w, d, 0.04);
    m.cube(Mat::Glass, 0.0, d - 0.01, 0.04, w * 0.55, d, 2.0);
    m.cube(Mat::Glass, w - 0.01, 0.0, 0.04, w, d, 2.0);
    m.cube(Mat::Chrome, 0.0, d - 0.015, 2.0, w, d + 0.005, 2.02);
    let z = min(2.15, h - 0.15);
    m.bar(Mat::Chrome, p3(w * 0.4, 0.03, 0.95), p3(w * 0.4, 0.03, z), 0.022, 0.022);
    m.bar(Mat::Chrome, p3(w * 0.4, 0.03, z), p3(w * 0.4, 0.36, z), 0.022, 0.022);
    m.drum(Mat::Chrome, w * 0.4, 0.36, 0.12, z - 0.03, z - 0.015, 20);
}

fn washer(m: &mut Model) {
    m.el(Kind::Furniture, "washing machine");
    m.cube(Mat::Ceramic, 0.0, 0.0, 0.02, 0.6, 0.58, 0.85);
    let mut g = Vec::new();
    for (r, y) in [(0.2, 0.581), (0.2, 0.61), (0.15, 0.61), (0.0, 0.59)] {
        let mut row = Vec::new();
        for i in 0..25 {
            let a = (i % 24) as f64 / 24.0 * TAU;
            row.push(p3(0.3 + r * cos(a), y, 0.45 + r * sin(a)));
        }
        g.push(row);
    }
    m.grid(Mat::Screen, &g, true, 2);
    m.cube(Mat::DarkMetal, 0.35, 0.58, 0.74, 0.55, 0.585, 0.81);
}

fn fireplace(m: &mut Model, look: Look, h: f64) {
    m.el(Kind::Furniture, "fireplace");
    let (stone, w) = match look {
        Look::Medieval => (Mat::Stone, 2.0),
        Look::Modern => (Mat::Plaster, 1.6),
        _ => (Mat::Marble, 1.5),
    };
    let (o0, o1, oh) = (w * 0.22, w * 0.78, if look == Look::Medieval { 1.25 } else { 0.8 });
    let d = if look == Look::Medieval { 0.7 } else { 0.35 };
    m.cube(stone, 0.0, 0.0, 0.0, o0, d, oh);
    m.cube(stone, o1, 0.0, 0.0, w, d, oh);
    m.cube(stone, 0.0, 0.0, oh, w, d, oh + 0.28);
    m.cube(Mat::Slate, o0, 0.0, 0.0, o1, 0.04, oh);
    m.cube(Mat::Slate, -0.05, 0.0, 0.0, w + 0.05, d + 0.4, 0.03);
    m.cube(if look == Look::Medieval { Mat::DarkTimber } else { stone }, -0.08, 0.0, oh + 0.28, w + 0.08, d + 0.1, oh + 0.35);
    if look == Look::Medieval {
        let z = oh + 0.35;
        m.hexa(stone, [
            p3(0.0, 0.0, z), p3(w, 0.0, z), p3(w, d, z), p3(0.0, d, z),
            p3(w * 0.25, 0.0, h), p3(w * 0.75, 0.0, h), p3(w * 0.75, d * 0.5, h), p3(w * 0.25, d * 0.5, h),
        ]);
    } else {
        m.cube(Mat::Ceiling, 0.1, 0.0, oh + 0.35, w - 0.1, 0.22, h);
    }
    m.el(Kind::Furniture, "fire");
    for i in 0..4 {
        let x = lerp(o0 + 0.12, o1 - 0.3, i as f64 / 3.0);
        m.bar(Mat::DarkTimber, p3(x, 0.12, 0.07 + 0.05 * (i % 2) as f64), p3(x + 0.22, 0.3, 0.1), 0.07, 0.07);
    }
    for i in 0..5 {
        let x = lerp(o0 + 0.15, o1 - 0.15, i as f64 / 4.0);
        m.lathe(Mat::AmberLight, x, 0.2, &[(0.0, 0.1), (0.045, 0.16), (0.02, 0.26), (0.0, 0.34 + 0.05 * (i % 2) as f64)], 8, 0.0, TAU, 1);
    }
}

fn piano(m: &mut Model) {
    m.el(Kind::Furniture, "piano");
    let k = Mat::Screen;
    m.cube(k, 0.0, 0.0, 0.0, 1.5, 0.38, 1.22);
    m.cube(k, 0.0, 0.38, 0.6, 1.5, 0.66, 0.72);
    m.cube(k, 0.0, 0.58, 0.0, 0.08, 0.66, 0.6);
    m.cube(k, 1.42, 0.58, 0.0, 1.5, 0.66, 0.6);
    m.cube(Mat::Ceramic, 0.1, 0.42, 0.72, 1.4, 0.6, 0.735);
    for i in 0..36 {
        if i % 7 != 2 && i % 7 != 6 {
            let x = 0.125 + i as f64 * 0.0355;
            m.cube(k, x, 0.42, 0.735, x + 0.013, 0.53, 0.75);
        }
    }
    m.cube(Mat::Leather, 0.45, 0.95, 0.42, 1.05, 1.28, 0.5);
    m.cube(k, 0.5, 1.0, 0.0, 1.0, 1.23, 0.42);
}

/// A picture in a frame, on the wall behind.
fn picture(m: &mut Model, w: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "picture");
    let z = 1.5;
    m.cube(if rng.chance(0.5) { Mat::DarkMetal } else { Mat::Oak }, 0.0, 0.0, z - h / 2.0, w, 0.03, z + h / 2.0);
    m.cube(Mat::Linen, 0.025, 0.03, z - h / 2.0 + 0.025, w - 0.025, 0.032, z + h / 2.0 - 0.025);
    let mats = [Mat::RedPaint, Mat::Slate, Mat::Crop, Mat::GlazedTile, Mat::ClayTile, Mat::SignBlue, Mat::Leather];
    for i in 0..3 {
        let a = rng.range(0.15, 0.45);
        let c = rng.range(0.15, 0.45);
        m.cube(mats[rng.below(7)], w * a, 0.032, z + h * (c - 0.45), w * (a + rng.range(0.2, 0.4)), 0.0335 + i as f64 * 0.001, z + h * (c - 0.45 + rng.range(0.15, 0.4)));
    }
}

fn rug(m: &mut Model, r: [f64; 4], z: f64, look: Look) {
    m.el(Kind::Furniture, "rug");
    let k = if look == Look::Modern { Mat::Rug } else { Mat::RedPaint };
    m.cube(k, r[0], r[1], z, r[2], r[3], z + 0.014);
    m.cube(Mat::Linen, r[0] + 0.12, r[1] + 0.12, z + 0.014, r[2] - 0.12, r[3] - 0.12, z + 0.0155);
    m.cube(k, r[0] + 0.15, r[1] + 0.15, z + 0.0155, r[2] - 0.15, r[3] - 0.15, z + 0.017);
}

fn pendant(m: &mut Model, x: f64, y: f64, z: f64, h: f64, look: Look) {
    m.el(Kind::Furniture, "ceiling light");
    match look {
        Look::Modern => {
            m.drum(Mat::DarkMetal, x, y, 0.006, z + h - 0.7, z + h, 6);
            m.lathe(Mat::DarkMetal, x, y, &[(0.03, z + h - 0.7), (0.2, z + h - 0.88)], 24, 0.0, TAU, 1);
            m.dome(Mat::Lamp, x, y, z + h - 0.88, 0.06, 0.0, 14);
        }
        Look::Classic => {
            let c = z + h - 0.8;
            m.drum(Mat::Gold, x, y, 0.012, c, z + h, 8);
            m.lathe(Mat::Gold, x, y, &[(0.0, c - 0.12), (0.05, c - 0.05), (0.03, c + 0.05), (0.02, c + 0.15)], 12, 0.0, TAU, 1);
            for i in 0..6 {
                let a = i as f64 / 6.0 * TAU;
                let p = p3(x + 0.32 * cos(a), y + 0.32 * sin(a), c + 0.05);
                m.bar(Mat::Gold, p3(x, y, c - 0.04), p, 0.014, 0.014);
                m.drum(Mat::Ceramic, p.x, p.y, 0.013, c + 0.05, c + 0.14, 8);
                m.lathe(Mat::Lamp, p.x, p.y, &[(0.0, c + 0.14), (0.016, c + 0.16), (0.0, c + 0.2)], 8, 0.0, TAU, 1);
            }
        }
        Look::Chinese | Look::Japanese => {
            m.drum(Mat::DarkTimber, x, y, 0.006, z + h - 0.4, z + h, 6);
            m.lathe(Mat::Lamp, x, y, &[(0.1, z + h - 0.75), (0.17, z + h - 0.66), (0.17, z + h - 0.5), (0.1, z + h - 0.4)], 18, 0.0, TAU, 1);
        }
        _ => {}
    }
}

fn chest(m: &mut Model, w: f64) {
    m.el(Kind::Furniture, "chest");
    m.cube(Mat::DarkTimber, 0.0, 0.0, 0.06, w, 0.5, 0.48);
    m.cube(Mat::DarkTimber, -0.02, -0.0, 0.48, w + 0.02, 0.52, 0.56);
    for x in [w * 0.2, w * 0.75] {
        m.cube(Mat::DarkMetal, x, -0.0, 0.05, x + 0.05, 0.53, 0.57);
    }
}

fn barrel(m: &mut Model, x: f64, y: f64, r: f64, h: f64) {
    m.el(Kind::Furniture, "barrel");
    m.lathe(Mat::Timber, x, y, &[(r * 0.8, 0.0), (r * 0.97, h * 0.3), (r, h * 0.5), (r * 0.97, h * 0.7), (r * 0.8, h)], 18, 0.0, TAU, 1);
    m.cap(Mat::Timber, &ring(x, y, r * 0.8, 18), h - 0.03, true);
    for k in [0.12, 0.3, 0.7, 0.88] {
        let q = r * (0.8 + 0.2 * sin(k * PI)) + 0.008;
        m.lathe(Mat::DarkMetal, x, y, &[(q, h * k - 0.02), (q, h * k + 0.02)], 18, 0.0, TAU, 1);
    }
}
fn ring(x: f64, y: f64, r: f64, n: usize) -> Vec<V2> {
    let mut v = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        v.push(p2(x + r * cos(a), y + r * sin(a)));
    }
    v
}

fn hearth(m: &mut Model, x: f64, y: f64) {
    m.el(Kind::Furniture, "open hearth");
    m.cube(Mat::Stone, x - 0.7, y - 0.55, 0.0, x + 0.7, y + 0.55, 0.12);
    for i in 0..6 {
        let a = i as f64 / 6.0 * TAU;
        m.bar(Mat::DarkTimber, p3(x + 0.35 * cos(a), y + 0.35 * sin(a), 0.14), p3(x, y, 0.3), 0.07, 0.07);
        m.lathe(Mat::AmberLight, x + 0.12 * cos(a), y + 0.12 * sin(a), &[(0.0, 0.14), (0.06, 0.25), (0.0, 0.5)], 8, 0.0, TAU, 1);
    }
    m.el(Kind::Furniture, "cauldron");
    for a in [0.4, 2.5, 4.6] {
        m.bar(Mat::DarkMetal, p3(x + 0.6 * cos(a), y + 0.6 * sin(a), 0.1), p3(x, y, 1.5), 0.03, 0.03);
    }
    m.lathe(Mat::DarkMetal, x, y, &[(0.0, 0.62), (0.18, 0.66), (0.24, 0.82), (0.2, 0.98), (0.22, 1.0), (0.18, 0.96)], 18, 0.0, TAU, 1);
}

pub fn car(m: &mut Model, mat: Mat) {
    m.el(Kind::Furniture, "car");
    let (w, l) = (1.82, 4.5);
    // Sections along the length: y, half width low, half width high, z low, belt, roof.
    let prof = [
        (0.0, 0.62, 0.55, 0.38, 0.62, 0.62), (0.1, 0.84, 0.74, 0.26, 0.72, 0.72), (0.9, 0.91, 0.78, 0.22, 0.84, 0.86),
        (1.35, 0.91, 0.76, 0.22, 0.9, 1.0), (2.05, 0.91, 0.64, 0.22, 0.94, 1.42), (2.9, 0.91, 0.64, 0.22, 0.95, 1.46),
        (3.8, 0.91, 0.66, 0.24, 0.96, 1.2), (4.38, 0.86, 0.74, 0.3, 0.94, 1.0), (4.5, 0.74, 0.7, 0.42, 0.86, 0.88),
    ];
    let row = |p: (f64, f64, f64, f64, f64, f64)| -> Vec<V3> {
        let c = w / 2.0;
        let (y, a, b, z0, z1, z2) = p;
        vec![p3(c - a, y, z0), p3(c - a, y, z1), p3(c - b, y, z2), p3(c + b, y, z2), p3(c + a, y, z1), p3(c + a, y, z0)]
    };
    for i in 0..prof.len() - 1 {
        let (a, b) = (row(prof[i]), row(prof[i + 1]));
        for k in 0..5 {
            let cabin = prof[i].5 - prof[i].4 > 0.2 || prof[i + 1].5 - prof[i + 1].4 > 0.2;
            let glass = cabin && (k == 1 || k == 3 || (k == 2 && (prof[i].5 < 1.3 || prof[i + 1].5 < 1.3)));
            m.quad(if glass { Mat::Screen } else { mat }, a[k], b[k], b[k + 1], a[k + 1]);
        }
    }
    let (a, b) = (row(prof[0]), row(prof[8]));
    m.quad(mat, a[0], a[1], a[4], a[5]);
    m.quad(mat, b[5], b[4], b[1], b[0]);
    for x in [0.16, w - 0.5] {
        m.cube(Mat::Lamp, x, -0.01, 0.56, x + 0.34, 0.06, 0.66);
        m.cube(Mat::RedLight, x, l - 0.05, 0.74, x + 0.34, l + 0.01, 0.84);
    }
    for y in [0.85, 3.6] {
        for (x0, x1) in [(0.0, 0.22), (w - 0.22, w)] {
            let mut g = Vec::new();
            for (r, x) in [(0.0, x0), (0.2, x0), (0.33, x0), (0.33, x1), (0.2, x1), (0.0, x1)] {
                let mut row = Vec::new();
                for i in 0..19 {
                    let a = (i % 18) as f64 / 18.0 * TAU;
                    row.push(p3(x, y + r * cos(a), 0.33 + r * sin(a)));
                }
                g.push(row);
            }
            m.grid(Mat::Rubber, &g, true, 2);
        }
        for x in [-0.004, w - 0.016] {
            let v = ring(y, 0.33, 0.2, 16);
            for i in 0..16 {
                let (a, b) = (v[i], v[(i + 1) % 16]);
                let x = x + if x > 0.0 { 0.02 } else { 0.0 };
                m.tri(Mat::Chrome, p3(x, y, 0.33), p3(x, a.x, a.y), p3(x, b.x, b.y));
            }
        }
    }
}

/// Fills a room by its name.
pub fn furnish(m: &mut Model, name: &str, room: &mut Room, rng: &mut Rng) {
    let look = room.look;
    let r = room.r;
    let (z, h) = (room.z, room.h);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let (rw, rd) = (r[2] - r[0], r[3] - r[1]);
    let area = rw * rd;
    // Runs a drawing at a spot by the wall.
    macro_rules! by_wall {
        ($w:expr, $d:expr, $room:expr, $tall:expr, $side:expr, $draw:expr) => {{
            let at = room.wall($w, $d, $room, $tall, $side);
            if let Some((x, y, q)) = at {
                let f = m.seat(x, y, z, q);
                $draw;
                m.frame = f;
            }
            at
        }};
    }
    match name {
        "bedroom" | "main bedroom" | "single bedroom" | "chamber" | "loft chamber" | "solar" | "wing room" | "nursery" | "study bedroom" | "studio" | "cubiculum" | "guest room" => {
            let w = match name {
                "main bedroom" | "guest room" => 1.8,
                "single bedroom" | "nursery" | "study bedroom" | "cubiculum" => 1.0,
                "bedroom" => if area > 11.0 { 1.6 } else { 1.4 },
                _ => 1.4,
            };
            let tables = if w > 1.2 { 1.0 } else { 0.5 };
            let mut spot = None;
            for side in [tables, 0.0] {
                if spot.is_none() {
                    spot = room.wall(w + side, 2.1, 0.6, false, if w > 1.2 { Side::Middle } else { Side::Corner });
                    if let Some((x, y, q)) = spot {
                        let f = m.seat(x, y, z, q);
                        let g = m.seat(if w > 1.2 { side / 2.0 } else { side }, 0.0, 0.0, 0);
                        bed(m, w, look, rng);
                        m.frame = g;
                        if side > 0.0 && look != Look::Medieval {
                            let g = m.seat(0.02, 0.0, 0.0, 0);
                            nightstand(m, look);
                            m.frame = g;
                            if w > 1.2 {
                                let g = m.seat(w + side - 0.47, 0.0, 0.0, 0);
                                nightstand(m, look);
                                m.frame = g;
                            }
                        }
                        if rw > 2.8 && rd > 2.8 && look != Look::Medieval {
                            let e = (w + side) / 2.0;
                            rug(m, [e - w * 0.75, 0.9, e + w * 0.75, 2.6], 0.0, look);
                        }
                        m.frame = f;
                    }
                }
            }
            if look == Look::Medieval || look == Look::Roman {
                by_wall!(1.1, 0.52, 0.5, false, Side::Corner, chest(m, 1.1));
                by_wall!(0.5, 0.5, 0.3, false, Side::Corner, { m.el(Kind::Furniture, "stool"); chair(m, look) });
            } else {
                let lw = limit(area * 0.13, 0.9, 2.6);
                if by_wall!(lw, 0.62, 0.7, true, Side::Corner, wardrobe(m, lw, min(h - 0.12, 2.35), look)).is_none() {
                    by_wall!(0.9, 0.62, 0.5, true, Side::Corner, wardrobe(m, 0.9, min(h - 0.12, 2.2), look));
                }
                if name == "study bedroom" || name == "studio" || area > 13.0 {
                    by_wall!(1.3, 0.7, 0.75, false, Side::Window, desk(m, 1.3, look, rng));
                }
                if area > 15.0 {
                    by_wall!(0.82, 0.84, 0.4, false, Side::Corner, armchair(m, look));
                }
            }
            if name == "solar" {
                by_wall!(2.0, 0.8, 0.9, true, Side::Middle, fireplace(m, look, h));
            }
            by_wall!(0.7, 0.06, 0.0, true, Side::Middle, picture(m, 0.7, 0.5, rng));
            if area > 9.0 {
                by_wall!(0.45, 0.45, 0.0, false, Side::Corner, plant(m, 0.22, 0.22, 0.0, 1.0));
            }
            pendant(m, cx, cy, z, h, look);
        }
        "living room" | "great room" | "family room" | "drawing room" | "common room" | "reception" | "salon" | "reception hall" if look == Look::Modern || look == Look::Classic => {
            let w = limit(max(rw, rd) * 0.42, 1.7, 2.7);
            // The sofa, its rug and table are one group.
            let deep = min(rw, rd);
            let reach = if deep > 3.7 { 2.9 } else { 2.3 };
            let mut placed = room.wall(w, reach, 0.3, false, Side::Middle);
            if placed.is_none() {
                placed = room.wall(1.7, 2.1, 0.2, false, Side::Corner);
            }
            if let Some((x, y, q)) = placed {
                let f = m.seat(x, y, z, q);
                sofa(m, w, look);
                rug(m, [-0.15, 0.55, w + 0.15, 2.35], 0.0, look);
                let g = m.seat(w / 2.0 - 0.55, 1.25, 0.0, 0);
                coffee_table(m, 1.1, 0.6, look, rng);
                m.frame = g;
                if reach > 2.5 && w > 1.9 {
                    let g = m.seat(w * 0.32 + 0.4, 2.95, 0.0, 2);
                    armchair(m, look);
                    m.frame = g;
                }
                m.frame = f;
            }
            if look == Look::Classic || area > 34.0 {
                by_wall!(1.6, 0.4, 0.8, true, Side::Middle, fireplace(m, look, h));
            }
            if look == Look::Modern && name != "reception" {
                by_wall!(2.0, 0.45, 0.6, true, Side::Middle, television(m, 2.0));
            }
            if name == "reception" {
                by_wall!(2.6, 1.6, 0.6, false, Side::Middle, {
                    m.el(Kind::Furniture, "reception desk");
                    m.cube(Mat::Oak, 0.0, 0.9, 0.0, 2.6, 1.5, 1.08);
                    m.cube(Mat::Marble, -0.03, 0.85, 1.08, 2.63, 1.55, 1.13);
                    let g = m.seat(1.0, 0.25, 0.0, 0);
                    chair(m, look);
                    m.frame = g;
                });
            }
            if area > 30.0 {
                let s = limit(area / 14.0, 1.4, 3.0);
                if name == "great room" || name == "common room" {
                    if let Some((x, y)) = room.middle(s, 1.0, 0.75) {
                        let f = m.seat(x, y, z, 0);
                        dining(m, s, 1.0, look, true);
                        m.frame = f;
                        pendant(m, x + s / 2.0, y + 0.5, z, h, look);
                    }
                }
                if by_wall!(w, 1.0, 0.8, false, Side::Middle, sofa(m, w, look)).is_some() && name == "common room" {
                    by_wall!(0.82, 0.84, 0.4, false, Side::Corner, armchair(m, look));
                }
            }
            by_wall!(1.4, 0.32, 0.5, true, Side::Corner, shelves(m, 1.4, min(h - 0.3, 2.1), look, rng));
            by_wall!(0.45, 0.45, 0.0, false, Side::Corner, plant(m, 0.22, 0.22, 0.0, 1.5));
            by_wall!(0.35, 0.35, 0.0, false, Side::Corner, lamp(m, 0.17, 0.17, 0.0, true));
            by_wall!(1.0, 0.06, 0.0, true, Side::Middle, picture(m, 1.0, 0.7, rng));
            by_wall!(0.45, 0.45, 0.0, false, Side::Corner, plant(m, 0.22, 0.22, 0.0, 1.1));
            pendant(m, cx, cy, z, h, look);
        }
        "dining room" | "breakfast room" | "kitchen diner" => {
            if name == "kitchen diner" {
                let l = limit(max(rw, rd) - 1.4, 2.4, 4.2);
                by_wall!(l, 0.65, 0.9, true, Side::Corner, kitchen_run(m, l, look, true));
                by_wall!(0.72, 0.72, 0.8, true, Side::Corner, fridge(m));
            }
            let l = limit(max(rw, rd) - 2.2, 1.2, 2.6);
            let turn = rd > rw;
            let (a, b) = if turn { (0.95, l) } else { (l, 0.95) };
            let mut spot = room.middle(a, b, 0.72);
            if spot.is_none() {
                spot = room.middle(a, b, 0.5);
            }
            if let Some((x, y)) = spot {
                let f = m.seat(if turn { x + 0.95 } else { x }, y, z, if turn { 1 } else { 0 });
                dining(m, l, 0.95, look, true);
                m.frame = f;
                pendant(m, x + a / 2.0, y + b / 2.0, z, h, look);
            }
            by_wall!(1.4, 0.45, 0.3, false, Side::Middle, {
                m.el(Kind::Furniture, "sideboard");
                m.cube(Mat::Oak, 0.0, 0.0, 0.15, 1.4, 0.44, 0.82);
                for i in 0..3 {
                    m.cube(Mat::Oak, i as f64 * 0.467 + 0.004, 0.44, 0.17, i as f64 * 0.467 + 0.462, 0.455, 0.8);
                }
                lamp(m, 0.2, 0.2, 0.82, false);
            });
            by_wall!(0.9, 0.06, 0.0, true, Side::Middle, picture(m, 0.9, 0.6, rng));
        }
        "kitchen" | "shared kitchen" => {
            let l = limit(max(rw, rd) - 0.8, 1.8, 4.8);
            let mut ok = false;
            for k in [l, l * 0.8, l * 0.62, 1.8] {
                if !ok {
                    ok = by_wall!(k, 0.65, 0.95, true, Side::Corner, kitchen_run(m, k, look, true)).is_some();
                }
            }
            by_wall!(0.72, 0.72, 0.7, true, Side::Corner, fridge(m));
            if name == "shared kitchen" {
                by_wall!(2.4, 0.65, 0.95, true, Side::Corner, kitchen_run(m, 2.4, look, true));
            }
            let w = limit(max(rw, rd) * 0.45, 1.3, 2.6);
            let turn = rd > rw;
            let (a, b) = if turn { (1.2, w) } else { (w, 1.2) };
            if area > 11.0 {
                if let Some((x, y)) = room.middle(a, b, 0.62) {
                    let f = m.seat(if turn { x + 1.2 } else { x }, y, z, if turn { 1 } else { 0 });
                    island(m, w);
                    m.frame = f;
                    pendant(m, x + a / 2.0, y + b / 2.0, z, h, look);
                }
            } else {
                by_wall!(0.8, 0.9, 0.3, false, Side::Corner, {
                    m.el(Kind::Furniture, "small table");
                    m.cube(Mat::Oak, 0.0, 0.0, 0.72, 0.8, 0.6, 0.75);
                    legs(m, Mat::Oak, 0.8, 0.6, 0.72, 0.045, 0.03);
                });
            }
        }
        "bathroom" | "en suite" | "toilet" | "spa" => {
            m.el(Kind::Partition, "wall tiles");
            tiles(m, room, if h > 2.2 { 2.1 } else { h });
            by_wall!(0.42, 0.68, 0.45, false, Side::Corner, toilet(m));
            let mut w = limit(max(rw, rd) * 0.45, 0.5, 1.5);
            if name == "toilet" {
                w = 0.45;
            }
            if by_wall!(w, 0.48, 0.5, true, Side::Middle, vanity(m, w)).is_none() {
                by_wall!(0.45, 0.48, 0.3, false, Side::Corner, vanity(m, 0.45));
            }
            let mut have = false;
            if name == "bathroom" || name == "spa" || area > 6.5 {
                have = by_wall!(1.68, 0.76, 0.45, false, Side::Corner, tub(m, 1.68)).is_some();
            }
            if name != "toilet" && (!have || area > 6.0) {
                by_wall!(0.92, 0.92, 0.4, true, Side::Corner, shower(m, 0.92, 0.92, h));
            }
            m.el(Kind::Furniture, "ceiling light");
            m.drum(Mat::Lamp, cx, cy, 0.14, z + h - 0.04, z + h - 0.005, 20);
        }
        "study" | "library" | "music room" | "study room" | "tablinum" => {
            if name == "music room" {
                by_wall!(1.5, 0.7, 0.7, true, Side::Middle, piano(m));
                by_wall!(1.9, 0.95, 0.7, false, Side::Middle, sofa(m, 1.9, look));
            } else if name == "study room" {
                let n = limit((area / 9.0).floor(), 1.0, 4.0) as usize;
                for _ in 0..n {
                    if let Some((x, y)) = room.middle(1.9, 0.95, 0.68) {
                        let f = m.seat(x, y, z, 0);
                        dining(m, 1.9, 0.95, look, false);
                        m.frame = f;
                    }
                }
            } else {
                by_wall!(1.5, 0.7, 0.8, false, Side::Window, desk(m, 1.5, look, rng));
            }
            let l = limit(max(rw, rd) - 1.6, 0.9, 3.8);
            for k in [l, l * 0.6, 0.9] {
                by_wall!(k, 0.32, 0.55, true, Side::Corner, shelves(m, k, min(h - 0.25, 2.4), look, rng));
            }
            by_wall!(0.82, 0.84, 0.4, false, Side::Corner, armchair(m, look));
            pendant(m, cx, cy, z, h, look);
        }
        "hall" | "landing" | "vestibule" | "genkan" | "gatehouse" | "fauces" | "gallery" => {
            if look == Look::Modern || look == Look::Classic {
                by_wall!(0.95, 0.34, 0.75, false, Side::Middle, {
                    m.el(Kind::Furniture, "console");
                    m.cube(Mat::Oak, 0.0, 0.0, 0.76, 0.95, 0.32, 0.8);
                    legs(m, Mat::DarkMetal, 0.95, 0.32, 0.76, 0.025, 0.02);
                    m.cube(Mat::Mirror, 0.15, 0.01, 1.05, 0.8, 0.02, 1.85);
                    m.lathe(Mat::Ceramic, 0.2, 0.16, &[(0.0, 0.8), (0.05, 0.8), (0.08, 0.92), (0.03, 1.05)], 16, 0.0, TAU, 1);
                });
                by_wall!(0.7, 0.05, 0.6, true, Side::Middle, picture(m, 0.7, 0.5, rng));
            }
            m.el(Kind::Furniture, "ceiling light");
            if look == Look::Modern || look == Look::Classic {
                m.drum(Mat::Lamp, cx, cy, 0.15, z + h - 0.05, z + h - 0.005, 20);
            }
        }
        "utility room" | "laundry" => {
            let n = limit(area / 3.5, 1.0, 6.0) as usize;
            for _ in 0..n {
                by_wall!(0.62, 0.62, 0.6, false, Side::Corner, washer(m));
            }
            by_wall!(1.2, 0.65, 0.6, true, Side::Corner, kitchen_run(m, 1.2, look, false));
        }
        "pantry" | "store" | "wine cellar" | "buttery" | "medieval pantry" => {
            if name == "buttery" || name == "wine cellar" {
                for _ in 0..4 {
                    by_wall!(0.72, 0.72, 0.3, false, Side::Corner, barrel(m, 0.36, 0.36, 0.33, 0.95));
                }
            }
            for _ in 0..2 {
                by_wall!(min(1.3, max(rw, rd) - 0.3), 0.42, 0.5, true, Side::Corner, {
                    m.el(Kind::Furniture, "shelving");
                    let w = min(1.3, max(rw, rd) - 0.3);
                    for k in 0..5 {
                        let z = 0.25 + k as f64 * 0.42;
                        m.cube(Mat::Timber, 0.0, 0.0, z, w, 0.38, z + 0.03);
                        for i in 0..5 {
                            let x = w * (i as f64 + 0.5) / 5.0;
                            m.lathe(if (i + k) % 2 == 0 { Mat::Ceramic } else { Mat::ClayTile }, x, 0.2, &[(0.0, z + 0.03), (0.07, z + 0.03), (0.09, z + 0.13), (0.05, z + 0.22)], 12, 0.0, TAU, 1);
                        }
                    }
                    for x in [0.0, w - 0.04] {
                        m.cube(Mat::Timber, x, 0.0, 0.0, x + 0.04, 0.38, 2.0);
                    }
                });
            }
        }
        "wardrobe" => {
            for _ in 0..2 {
                let l = max(0.9, max(rw, rd) - 0.4);
                by_wall!(l, 0.62, 0.6, true, Side::Corner, wardrobe(m, l, min(h - 0.12, 2.35), look));
            }
        }
        "garage" => {
            if let Some((x, y)) = room.middle(1.9, 4.55, 0.3) {
                let f = m.seat(x + 0.04, y, z, 0);
                car(m, Mat::CarPaint);
                m.frame = f;
            } else if let Some((x, y)) = room.middle(4.55, 1.9, 0.3) {
                let f = m.seat(x + 4.55, y + 0.04, z, 1);
                car(m, Mat::CarPaint);
                m.frame = f;
            }
        }
        "home cinema" => {
            by_wall!(2.4, 0.45, 0.6, true, Side::Middle, television(m, 2.4));
            for _ in 0..2 {
                if let Some((x, y)) = room.middle(2.5, 0.98, 0.4) {
                    let f = m.seat(x, y, z, 0);
                    sofa(m, 2.5, Look::Classic);
                    m.frame = f;
                }
            }
        }
        "gym" => {
            for _ in 0..3 {
                by_wall!(0.9, 1.9, 0.4, false, Side::Window, {
                    m.el(Kind::Furniture, "treadmill");
                    m.cube(Mat::DarkMetal, 0.05, 0.2, 0.06, 0.85, 1.85, 0.2);
                    m.cube(Mat::Rubber, 0.17, 0.25, 0.2, 0.73, 1.83, 0.21);
                    m.bar(Mat::DarkMetal, p3(0.1, 0.3, 0.2), p3(0.1, 0.1, 1.3), 0.05, 0.05);
                    m.bar(Mat::DarkMetal, p3(0.8, 0.3, 0.2), p3(0.8, 0.1, 1.3), 0.05, 0.05);
                    m.cube(Mat::Screen, 0.1, 0.05, 1.25, 0.8, 0.12, 1.55);
                });
            }
            by_wall!(1.8, 0.4, 0.8, true, Side::Middle, {
                m.el(Kind::Furniture, "weights");
                for k in 0..3 {
                    let z = 0.3 + k as f64 * 0.35;
                    m.cube(Mat::DarkMetal, 0.0, 0.0, z, 1.8, 0.35, z + 0.04);
                    for i in 0..7 {
                        let x = 0.15 + i as f64 * 0.25;
                        soft(m, Mat::Rubber, p3(x - 0.05, 0.03, z + 0.05), p3(x + 0.05, 0.12, z + 0.17), 0.02, 0.0);
                        soft(m, Mat::Rubber, p3(x - 0.05, 0.24, z + 0.05), p3(x + 0.05, 0.33, z + 0.17), 0.02, 0.0);
                        m.bar(Mat::Chrome, p3(x, 0.1, z + 0.11), p3(x, 0.26, z + 0.11), 0.028, 0.028);
                    }
                }
            });
        }
        "playroom" => {
            by_wall!(1.4, 0.32, 0.5, true, Side::Corner, shelves(m, 1.4, 1.1, look, rng));
            rug(m, [cx - 1.0, cy - 0.7, cx + 1.0, cy + 0.7], z, look);
            m.el(Kind::Furniture, "toys");
            for i in 0..9 {
                let (x, y) = (cx + rng.range(-0.8, 0.8), cy + rng.range(-0.5, 0.5));
                let k = [Mat::RedPaint, Mat::Crop, Mat::GlazedTile, Mat::SignBlue][i % 4];
                m.cube(k, x, y, z + 0.018, x + 0.12, y + 0.12, z + 0.138);
            }
            pendant(m, cx, cy, z, h, look);
        }
        "great hall" | "hearth room" | "living room" | "great room" if look == Look::Medieval => {
            let l = limit(max(rw, rd) * 0.45, 1.6, 4.4);
            let turn = rd > rw;
            if name == "great hall" {
                by_wall!(2.0, 0.8, 1.1, true, Side::Middle, fireplace(m, look, h));
            } else if let Some((x, y)) = room.middle(1.4, 1.1, 0.7) {
                let f = m.seat(x + 0.7, y + 0.55, z, 0);
                hearth(m, 0.0, 0.0);
                m.frame = f;
            }
            let (a, b) = if turn { (1.7, l) } else { (l, 1.7) };
            if let Some((x, y)) = room.middle(a, b, 0.45) {
                let f = m.seat(if turn { x + 1.28 } else { x }, if turn { y } else { y + 0.42 }, z, if turn { 1 } else { 0 });
                dining(m, l, 0.85, look, true);
                m.frame = f;
            }
            by_wall!(1.1, 0.52, 0.4, false, Side::Corner, chest(m, 1.1));
            by_wall!(1.1, 0.52, 0.4, false, Side::Corner, chest(m, 1.1));
            by_wall!(0.7, 0.7, 0.2, false, Side::Corner, barrel(m, 0.35, 0.35, 0.3, 0.85));
        }
        "medieval kitchen" | "culina" => {
            by_wall!(2.0, 0.8, 1.0, true, Side::Middle, fireplace(m, Look::Medieval, h));
            if let Some((x, y)) = room.middle(1.5, 0.75, 0.55) {
                let f = m.seat(x, y, z, 0);
                m.el(Kind::Furniture, "kitchen table");
                m.cube(Mat::Timber, 0.0, 0.0, 0.76, 1.5, 0.75, 0.82);
                legs(m, Mat::Timber, 1.5, 0.75, 0.76, 0.09, 0.05);
                m.lathe(Mat::Bronze, 0.4, 0.4, &[(0.0, 0.83), (0.1, 0.83), (0.15, 0.95)], 14, 0.0, TAU, 1);
                m.frame = f;
            }
            by_wall!(0.7, 0.7, 0.2, false, Side::Corner, barrel(m, 0.35, 0.35, 0.3, 0.85));
            by_wall!(0.7, 0.7, 0.2, false, Side::Corner, barrel(m, 0.35, 0.35, 0.3, 0.85));
        }
        "shop" | "workshop" | "taberna" => {
            by_wall!(1.9, 1.3, 0.6, false, Side::Window, {
                m.el(Kind::Furniture, "counter");
                m.cube(Mat::DarkTimber, 0.0, 0.7, 0.0, 1.9, 1.25, 0.88);
                m.cube(Mat::Timber, -0.04, 0.65, 0.88, 1.94, 1.3, 0.93);
                for i in 0..5 {
                    m.lathe(Mat::ClayTile, 0.25 + i as f64 * 0.34, 0.95, &[(0.0, 0.94), (0.08, 0.94), (0.11, 1.03), (0.05, 1.14)], 12, 0.0, TAU, 1);
                }
            });
            by_wall!(1.4, 0.35, 0.5, true, Side::Corner, shelves(m, 1.4, 1.9, Look::Medieval, rng));
            for _ in 0..2 {
                by_wall!(0.7, 0.7, 0.2, false, Side::Corner, barrel(m, 0.35, 0.35, 0.3, 0.85));
            }
        }
        "byre" => {
            let n = (max(rw, rd) / 1.5) as usize;
            for _ in 0..n {
                by_wall!(1.3, 1.9, 0.2, false, Side::Corner, {
                    m.el(Kind::Furniture, "stall");
                    m.cube(Mat::Timber, 0.0, 0.0, 0.0, 0.07, 1.8, 1.2);
                    m.cube(Mat::Timber, 0.07, 0.0, 0.35, 1.3, 0.4, 0.7);
                    m.cube(Mat::Crop, 0.1, 0.04, 0.6, 1.27, 0.36, 0.78);
                    m.cube(Mat::Crop, 0.1, 0.45, 0.0, 1.25, 1.75, 0.06);
                });
            }
        }
        "triclinium" => {
            // Three couches around a table.
            m.el(Kind::Furniture, "dining couches");
            let s = min(2.0, min(rw, rd) * 0.5);
            for (dx, dy, q) in [(-s / 2.0, -s / 2.0 - 0.75, 0u8), (s / 2.0 + 0.75, -s / 2.0, 1), (-s / 2.0 - 0.75, s / 2.0, 3)] {
                let f = m.seat(cx + dx, cy + dy, z, q);
                m.cube(Mat::DarkTimber, 0.0, 0.0, 0.0, s, 0.75, 0.32);
                soft(m, Mat::RedPaint, p3(0.0, 0.0, 0.3), p3(s, 0.75, 0.5), 0.06, 0.02);
                m.frame = f;
            }
            m.lathe(Mat::Marble, cx, cy, &[(0.0, z), (0.25, z), (0.06, z + 0.1), (0.06, z + 0.5), (0.42, z + 0.52), (0.42, z + 0.56), (0.0, z + 0.56)], 24, 0.0, TAU, 2);
        }
        "ancestral hall" | "reception hall" | "living room" | "great room" if look == Look::Chinese => {
            by_wall!(2.2, 0.55, 1.6, true, Side::Middle, {
                m.el(Kind::Furniture, "altar table");
                m.cube(Mat::DoorWood, -0.1, 0.05, 1.0, 2.3, 0.5, 1.06);
                legs(m, Mat::DoorWood, 2.2, 0.5, 1.0, 0.07, 0.05);
                m.cube(Mat::RedPaint, 0.55, 0.0, 1.25, 1.65, 0.02, 2.4);
                m.cube(Mat::Linen, 0.62, 0.02, 1.32, 1.58, 0.024, 2.33);
                for x in [0.2, 2.0] {
                    m.lathe(Mat::Ceramic, x, 0.27, &[(0.0, 1.06), (0.05, 1.06), (0.1, 1.2), (0.03, 1.33), (0.05, 1.4)], 16, 0.0, TAU, 1);
                }
                m.el(Kind::Furniture, "armchairs");
                for x in [0.25, 1.35] {
                    let g = m.seat(x, 0.75, 0.0, 0);
                    chair(m, Look::Classic);
                    m.frame = g;
                }
            });
            for _ in 0..2 {
                by_wall!(1.7, 0.6, 0.6, false, Side::Middle, {
                    m.el(Kind::Furniture, "chairs and tea table");
                    for x in [0.0, 1.2] {
                        let g = m.seat(x, 0.05, 0.0, 0);
                        chair(m, Look::Classic);
                        m.frame = g;
                    }
                    m.cube(Mat::DoorWood, 0.58, 0.08, 0.66, 1.1, 0.48, 0.7);
                    let g = m.seat(0.58, 0.08, 0.0, 0);
                    legs(m, Mat::DoorWood, 0.52, 0.4, 0.66, 0.035, 0.02);
                    m.frame = g;
                });
            }
            pendant(m, cx, cy, z, h, look);
        }
        "zashiki" | "tatami room" | "living room" | "great room" if look == Look::Japanese => {
            m.el(Kind::Furniture, "low table");
            let f = m.seat(cx - 0.6, cy - 0.4, z, 0);
            m.cube(Mat::DarkTimber, 0.0, 0.0, 0.32, 1.2, 0.8, 0.36);
            legs(m, Mat::DarkTimber, 1.2, 0.8, 0.32, 0.06, 0.03);
            for (x, y) in [(0.35, -0.45), (0.35, 1.25), (-0.5, 0.4), (1.7, 0.4)] {
                soft(m, Mat::SignBlue, p3(x - 0.27, y - 0.27, 0.0), p3(x + 0.27, y + 0.27, 0.07), 0.03, 0.01);
            }
            m.lathe(Mat::ClayTile, 0.6, 0.4, &[(0.0, 0.36), (0.05, 0.36), (0.08, 0.42), (0.04, 0.48)], 14, 0.0, TAU, 1);
            m.frame = f;
            pendant(m, cx, cy, z, h, look);
        }
        "chapel" => {
            by_wall!(1.6, 0.7, 1.2, false, Side::Window, {
                m.el(Kind::Furniture, "altar");
                m.cube(Mat::Stone, 0.0, 0.0, 0.0, 1.6, 0.65, 0.95);
                m.cube(Mat::Linen, -0.03, -0.0, 0.95, 1.63, 0.68, 0.98);
                m.cube(Mat::Gold, 0.77, 0.1, 0.98, 0.83, 0.14, 1.6);
                m.cube(Mat::Gold, 0.62, 0.1, 1.33, 0.98, 0.14, 1.39);
            });
        }
        _ => {}
    }
}

/// Glazed tiles on the walls of a wet room, up to a height.
fn tiles(m: &mut Model, room: &Room, h: f64) {
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    for q in 0..4 {
        if room.out[q] {
            // Windows are here, so the tiles stop below the sill.
            line_board(m, room, q, c[q], c[(q + 1) % 4], Mat::Tile, 0.008, 0.95);
        } else {
            line_board(m, room, q, c[q], c[(q + 1) % 4], Mat::Tile, 0.008, h);
        }
    }
}

/// A thin board along one wall of the room, broken at its doors.
fn line_board(m: &mut Model, room: &Room, q: usize, a: V2, b: V2, mat: Mat, t: f64, h: f64) {
    let l = along(a, b);
    let mut cuts: Vec<(f64, f64)> = Vec::new();
    for (up, pos, mid, w) in room.ways.iter() {
        let edge = if q % 2 == 0 { a.y } else { a.x };
        if *up == (q % 2 == 1) && pos - edge < 0.4 && edge - pos < 0.4 {
            let u = match q {
                0 => mid - a.x,
                1 => mid - a.y,
                2 => a.x - mid,
                _ => a.y - mid,
            };
            cuts.push((u - w / 2.0 - 0.07, u + w / 2.0 + 0.07));
        }
    }
    for i in 1..cuts.len() {
        let mut j = i;
        while j > 0 && cuts[j - 1].0 > cuts[j].0 {
            cuts.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut u = 0.0;
    for c in cuts.iter() {
        m.block(mat, &l, u, max(u, c.0), -t, 0.012, room.z, room.z + h);
        u = max(u, c.1);
    }
    m.block(mat, &l, u, l.l, -t, 0.012, room.z, room.z + h);
}

pub fn skirting(m: &mut Model, room: &Room, mat: Mat, h: f64) {
    m.el(Kind::Ornament, "skirting board");
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    for q in 0..4 {
        line_board(m, room, q, c[q], c[(q + 1) % 4], mat, 0.004, h);
    }
}
