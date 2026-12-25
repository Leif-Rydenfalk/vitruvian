//! Rooms with a character of their own: a throne room, an armoury, a dungeon,
//! a treasury, an alchemist's room, a bar, a laboratory. Each is built by the
//! same rules as any other room — a rectangle, a height, doors, a look and a
//! purse — so one can also be asked for on its own and judged alone.

use crate::decor;
use crate::furnish::*;
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// Finds a place by the wall and draws a piece there.
macro_rules! at_wall {
    ($m:ident, $room:ident, $z:ident, $w:expr, $d:expr, $front:expr, $tall:expr, $side:expr, $draw:expr) => {{
        let at = $room.wall($w, $d, $front, $tall, $side);
        if let Some((x, y, q)) = at {
            let fr = $m.seat(x, y, $z, q);
            $draw;
            $m.frame = fr;
        }
        at
    }};
}

/// A pair of iron hinges and a ring on a plank door leaf.
fn plank_door(m: &mut Model, mat: Mat, metal: Mat, w: f64, h: f64, t: f64) {
    let n = max(3.0, (w / 0.2).floor()) as usize;
    for i in 0..n {
        let (a, b) = (w * i as f64 / n as f64, w * (i + 1) as f64 / n as f64);
        let old = m.tint;
        m.tint = ((i % 3) as i8 - 1) * 10;
        m.cube(mat, a + 0.004, 0.0, 0.0, b - 0.004, t, h);
        m.tint = old;
    }
    for z in [h * 0.2, h * 0.78] {
        m.cube(metal, 0.0, t, z - 0.03, w * 0.72, t + 0.012, z + 0.03);
        m.lathe(metal, w * 0.06, t + 0.006, &[(0.05, z - 0.05), (0.05, z + 0.05)], 8, 0.0, TAU, 2);
    }
    m.lathe(metal, w * 0.82, t + 0.01, &[(0.055, h * 0.46), (0.07, h * 0.46), (0.07, h * 0.48), (0.055, h * 0.48)], 12, 0.0, TAU, 2);
}

/// A rack of weapons along a wall.
fn weapon_rack(m: &mut Model, w: f64, f: &Feel, rng: &mut Rng) {
    m.el(Kind::Furniture, "weapon rack");
    m.cube(f.wood, 0.0, 0.0, 0.05, w, 0.16, 0.22);
    m.cube(f.wood, 0.0, 0.0, 1.5, w, 0.14, 1.6);
    let n = max(3.0, (w / 0.22).floor()) as usize;
    for i in 0..n {
        let x = w * (i as f64 + 0.5) / n as f64;
        let kind = rng.below(4);
        match kind {
            0 => {
                // A spear.
                m.lathe(f.wood, x, 0.08, &[(0.022, 0.1), (0.022, 2.0)], 6, 0.0, TAU, 1);
                m.lathe(f.metal, x, 0.08, &[(0.0, 2.3), (0.035, 2.08), (0.0, 2.0)], 6, 0.0, TAU, 1);
            }
            1 => {
                // A halberd: a shaft, an axe head and a spike.
                m.lathe(f.wood, x, 0.08, &[(0.024, 0.1), (0.024, 1.95)], 6, 0.0, TAU, 1);
                m.cube(f.metal, x + 0.02, 0.055, 1.72, x + 0.17, 0.105, 1.9);
                m.tri(f.metal, p3(x + 0.17, 0.08, 1.9), p3(x + 0.17, 0.08, 1.72), p3(x + 0.26, 0.08, 1.82));
                m.lathe(f.metal, x, 0.08, &[(0.0, 2.2), (0.03, 1.98), (0.0, 1.93)], 6, 0.0, TAU, 1);
            }
            2 => {
                // A sword, point down.
                m.cube(f.metal, x - 0.022, 0.06, 0.4, x + 0.022, 0.075, 1.32);
                m.tri(f.metal, p3(x - 0.022, 0.0675, 0.4), p3(x + 0.022, 0.0675, 0.4), p3(x, 0.0675, 0.3));
                m.cube(f.metal, x - 0.085, 0.055, 1.32, x + 0.085, 0.08, 1.36);
                m.lathe(Mat::Leather, x, 0.0675, &[(0.022, 1.36), (0.026, 1.5), (0.02, 1.56)], 8, 0.0, TAU, 1);
                m.lathe(f.metal, x, 0.0675, &[(0.0, 1.6), (0.035, 1.56)], 8, 0.0, TAU, 1);
            }
            _ => {
                // A shield on the board above.
                let r = 0.24;
                m.lathe(f.wood, x, 0.1, &[(0.0, 1.62 - r), (r * 0.7, 1.62 - r * 0.7), (r, 1.62), (r * 0.7, 1.62 + r * 0.7), (0.0, 1.62 + r)], 14, 0.0, TAU, 1);
                m.lathe(f.metal, x, 0.08, &[(0.0, 1.62), (0.05, 1.62)], 10, 0.0, TAU, 2);
            }
        }
    }
}

/// A suit of plate on a stand.
fn armour(m: &mut Model, x: f64, y: f64, z: f64, metal: Mat) {
    m.el(Kind::Furniture, "armour");
    m.lathe(Mat::DarkTimber, x, y, &[(0.2, z), (0.2, z + 0.04), (0.05, z + 0.1), (0.05, z + 0.7)], 10, 0.0, TAU, 2);
    // Legs, body, arms, helm.
    for s in [-0.1, 0.1] {
        m.lathe(metal, x + s, y, &[(0.085, z + 0.08), (0.075, z + 0.4), (0.09, z + 0.5), (0.08, z + 0.82)], 8, 0.0, TAU, 1);
        m.lathe(metal, x + s * 2.6, y, &[(0.055, z + 1.0), (0.05, z + 1.22), (0.06, z + 1.3), (0.05, z + 1.46)], 8, 0.0, TAU, 1);
        m.lathe(metal, x + s * 2.6, y, &[(0.0, z + 1.5), (0.09, z + 1.44), (0.085, z + 1.36)], 10, 0.0, TAU, 1);
    }
    m.lathe(metal, x, y, &[(0.14, z + 0.8), (0.2, z + 1.0), (0.21, z + 1.3), (0.17, z + 1.5), (0.1, z + 1.54)], 14, 0.0, TAU, 1);
    m.lathe(metal, x, y, &[(0.055, z + 1.54), (0.07, z + 1.6)], 10, 0.0, TAU, 1);
    m.lathe(metal, x, y, &[(0.07, z + 1.6), (0.115, z + 1.68), (0.115, z + 1.78), (0.0, z + 1.86)], 12, 0.0, TAU, 1);
    // The visor, and a crest.
    m.cube(metal, x - 0.1, y + 0.08, z + 1.68, x + 0.1, y + 0.13, z + 1.72);
    m.cube(Mat::RedPaint, x - 0.015, y - 0.07, z + 1.84, x + 0.015, y + 0.07, z + 1.94);
}

/// Whether a room with this name has its own rules here. Draws it if so.
pub fn special(m: &mut Model, name: &str, room: &mut Room, f: &Feel, s: &decor::Scheme, p: &decor::Purse, rng: &mut Rng) -> bool {
    let r = room.r;
    let (z, h) = (room.z, room.h);
    let (rw, rd) = (r[2] - r[0], r[3] - r[1]);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let area = rw * rd;
    let look = room.look;
    match name {
        "great hall" if area > 34.0 => {
            // A dais across the far end, the high table on it, two long tables
            // down the hall with benches, and a screens passage by the door.
            let along_x = rw > rd;
            let deep = min(if along_x { rw } else { rd } * 0.22, 3.6);
            let wide = if along_x { rd } else { rw };
            m.el(Kind::Slab, "dais");
            for k in 0..2 {
                let t = k as f64 * 0.17;
                let o = k as f64 * 0.34;
                if along_x {
                    m.cube(f.wood, r[2] - deep + o, r[1] + o, z + t, r[2], r[3] - o, z + t + 0.17);
                } else {
                    m.cube(f.wood, r[0] + o, r[3] - deep + o, z + t, r[2] - o, r[3], z + t + 0.17);
                }
            }
            if along_x {
                room.bar_off([r[2] - deep - 0.8, r[1], r[2], r[3]]);
            } else {
                room.bar_off([r[0], r[3] - deep - 0.8, r[2], r[3]]);
            }
            // The high table, facing down the hall.
            let hw = min(wide * 0.6, 3.6);
            let (hx, hy, hq) = if along_x { (r[2] - 0.7, cy - hw / 2.0, 1u8) } else { (cx + hw / 2.0, r[3] - 0.7, 2) };
            let fr = m.seat(hx, hy, z + 0.34, hq);
            m.el(Kind::Furniture, "high table");
            slab_top(m, f.wood, f, 0.0, 0.0, hw, 0.8, 0.8, 0.06);
            for x in [hw * 0.14, hw * 0.86] {
                m.cube(f.wood, x - 0.07, 0.3, 0.0, x + 0.07, 0.5, 0.74);
                m.cube(f.wood, x - 0.14, 0.06, 0.0, x + 0.14, 0.74, 0.11);
                m.cube(f.wood, x - 0.1, 0.1, 0.65, x + 0.1, 0.7, 0.74);
            }
            m.cube(f.wood, hw * 0.14, 0.37, 0.3, hw * 0.86, 0.43, 0.42);
            // A cloth, plate and lights along it.
            let old = m.tint;
            m.tint = 26;
            m.cube(Mat::Linen, -0.06, -0.06, 0.8, hw + 0.06, 0.86, 0.806);
            m.tint = old;
            let seats = max(2.0, (hw / 0.75).floor()) as usize;
            for i in 0..seats {
                let u = hw * (i as f64 + 0.5) / seats as f64;
                m.lathe(Mat::ClayTile, u, 0.4, &[(0.0, 0.808), (0.09, 0.812), (0.105, 0.838)], 12, 0.0, TAU, 1);
                decor::vessel(m, u + 0.2, 0.4, 0.808, 0.14, (i % 6) as u8, Mat::Chrome);
                let g = m.seat(u - 0.23, -0.4, 0.0, 0);
                chair(m, f, if i == seats / 2 { 2 } else { 1 });
                m.frame = g;
            }
            decor::candelabra(m, hw * 0.3, 0.64, 0.808, 3, f.metal);
            decor::candelabra(m, hw * 0.7, 0.64, 0.808, 3, f.metal);
            decor::food(m, hw * 0.5, 0.4, 0.808, rng);
            m.frame = fr;
            // Two long tables with benches, down the length of the hall.
            let run = min(if along_x { rw - deep - 2.4 } else { rd - deep - 2.4 }, 9.0);
            if run > 2.0 {
                for sx in [-1.0, 1.0] {
                    let off = min(wide * 0.26, 1.9);
                    // The longest stretch free of doors and piers.
                    let cell = |from: f64, long: f64| if along_x {
                        [r[0] + from, cy + sx * off - 0.95, r[0] + from + long, cy + sx * off + 0.95]
                    } else {
                        [cx + sx * off - 0.95, r[1] + from, cx + sx * off + 0.95, r[1] + from + long]
                    };
                    let mut best = (0.0, 0.0);
                    for i in 0..(run / 0.2) as usize {
                        let from = 1.3 + i as f64 * 0.2;
                        let mut long = 1.3 + run - from;
                        while long > 1.9 && !room.open(cell(from, long)) {
                            long -= 0.2;
                        }
                        if long > 1.9 && long > best.1 + 1e-6 {
                            best = (from, long);
                        }
                    }
                    let (from, run) = best;
                    if run < 1.9 {
                        continue;
                    }
                    let (tx, ty, tq) = if along_x { (r[0] + from, cy + sx * off - 0.44, 0u8) } else { (cx + sx * off + 0.44, r[1] + from, 1) };
                    let fr = m.seat(tx, ty, z, tq);
                    m.el(Kind::Furniture, "long table");
                    dining(m, run, 0.88, f, Look::Medieval, true, rng);
                    m.frame = fr;
                    if along_x {
                        room.bar_off([r[0] + from - 0.3, cy + sx * off - 1.3, r[0] + from + run, cy + sx * off + 1.3]);
                    } else {
                        room.bar_off([cx + sx * off - 1.3, r[1] + from - 0.3, cx + sx * off + 1.3, r[1] + from + run]);
                    }
                }
            }
            // Rushes on the floor between the tables, and a dog by the fire.
            if p.can(m, 2) {
                m.el(Kind::Furniture, "rushes");
                for _ in 0..40 {
                    let (x, y) = (rng.range(r[0] + 0.4, r[2] - 0.4), rng.range(r[1] + 0.4, r[3] - 0.4));
                    let a = rng.range(0.0, TAU);
                    m.bar(Mat::Crop, p3(x, y, z + 0.008), p3(x + 0.26 * cos(a), y + 0.26 * sin(a), z + 0.016), 0.08, 0.01);
                }
            }
            at_wall!(m, room, z, 1.6, 0.56, 0.5, true, Side::Corner, dresser(m, 1.6, min(h - 0.4, 2.4), f, rng));
            at_wall!(m, room, z, 1.2, 0.56, 0.4, false, Side::Corner, chest(m, 1.2, f));
            at_wall!(m, room, z, 0.78, 0.78, 0.35, false, Side::Corner, barrel(m, 0.39, 0.39, 0.34, 0.95));
            true
        }
        "throne room" | "throne hall" => {
            // A dais of three steps at the far end, the throne on it, a long
            // carpet down the middle and standards along the walls.
            let deep = min(rd * 0.3, 3.4);
            let wide = min(rw * 0.7, 6.4);
            m.el(Kind::Slab, "dais");
            for k in 0..3 {
                let t = k as f64 * 0.17;
                let o = k as f64 * 0.42;
                m.cube(f.stone, cx - wide / 2.0 + o, r[3] - deep + o, z + t, cx + wide / 2.0 - o, r[3], z + t + 0.17);
            }
            room.bar_off([cx - wide / 2.0, r[3] - deep - 0.6, cx + wide / 2.0, r[3]]);
            let top = z + 0.51;
            let fr = m.seat(cx - 0.5, r[3] - 0.95, top, 0);
            m.el(Kind::Furniture, "throne");
            m.cube(f.wood, 0.0, 0.0, 0.0, 1.0, 0.85, 0.08);
            for x in [0.0, 0.92] {
                m.lathe(f.wood, x + 0.04, 0.06, &[(0.06, 0.08), (0.07, 0.3), (0.05, 0.62), (0.06, 0.7)], 8, 0.0, TAU, 1);
                m.cube(f.wood, x, 0.06, 0.62, x + 0.08, 0.8, 0.7);
                m.lathe(f.wood, x + 0.04, 0.76, &[(0.05, 0.08), (0.06, 0.4), (0.05, 0.62)], 8, 0.0, TAU, 1);
            }
            m.cube(f.wood, 0.04, 0.04, 0.44, 0.96, 0.82, 0.5);
            soft(m, Mat::RedPaint, p3(0.06, 0.06, 0.5), p3(0.94, 0.8, 0.6), 0.04, 0.02);
            // A tall carved back with tracery and a crest.
            let back = min(h - 0.8, 2.3);
            m.cube(f.wood, 0.0, 0.0, 0.5, 1.0, 0.1, back);
            tracery(m, f.wood, 0.06, 0.94, 0.1, 0.62, back - 0.24, 3, 0.03, Top::Pointed);
            m.cube(f.wood, -0.06, -0.02, back - 0.24, 1.06, 0.14, back - 0.16);
            for x in [0.1, 0.9] {
                m.lathe(Mat::Gold, x, 0.05, &[(0.0, back + 0.14), (0.045, back - 0.1), (0.03, back - 0.16)], 8, 0.0, TAU, 1);
            }
            decor::canvas(m, &along(p2(0.1, 0.09), p2(0.9, 0.09)), 0.0, 0.8, 0.66, back - 0.3, 0.0, 5, rng);
            m.frame = fr;
            if rw > 4.0 {
                for sx in [-1.0, 1.0] {
                    let fr = m.seat(cx + sx * wide * 0.34, r[3] - 0.9, top, 0);
                    chair(m, f, 2);
                    m.frame = fr;
                }
            }
            // A canopy of cloth over the throne.
            if h > 4.0 {
                m.el(Kind::Furniture, "canopy");
                let ch = min(z + h - 0.6, z + 4.2);
                m.cube(f.wood, cx - 1.1, r[3] - 1.5, ch, cx + 1.1, r[3], ch + 0.1);
                m.quad(f.cloth, p3(cx - 1.1, r[3] - 1.5, ch), p3(cx + 1.1, r[3] - 1.5, ch), p3(cx + 1.1, r[3], ch), p3(cx - 1.1, r[3], ch));
                drape(m, f.cloth, p3(cx - 1.1, r[3] - 1.5, ch - 0.4), p3(cx + 1.1, r[3] - 1.5, ch - 0.4), 0.4, 6, 0.03);
                for sx in [-1.0, 1.0] {
                    drape(m, f.cloth, p3(cx + sx * 1.1, r[3] - 1.5, top), p3(cx + sx * 1.1, r[3], top), ch - top - 0.1, 5, 0.05);
                }
            }
            if p.can(m, 1) {
                m.el(Kind::Furniture, "carpet");
                let old = m.tint;
                m.tint = -10;
                decor::rug(m, [cx - 1.3, r[1] + 0.4, cx + 1.3, r[3] - deep], z, s, rng);
                m.tint = old;
            }
            // Standards and braziers down the sides.
            let n = max(2.0, ((rd - 2.0) / 2.4).floor()) as usize;
            for i in 0..n {
                let y = lerp(r[1] + 1.2, r[3] - deep - 0.8, if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 });
                for sx in [-1.0, 1.0] {
                    let x = cx + sx * (rw / 2.0 - 0.55);
                    decor::brazier(m, x, y, z, 0.3);
                    if h > 4.5 {
                        m.el(Kind::Furniture, "standard");
                        m.lathe(f.wood, x, y + 1.1, &[(0.04, z), (0.04, z + 3.4)], 6, 0.0, TAU, 1);
                        let (bw, bh) = (0.8, min(h - 1.4, 2.4));
                        m.cube(f.metal, x - bw / 2.0, y + 1.08, z + 3.3, x + bw / 2.0, y + 1.12, z + 3.36);
                        decor::canvas(m, &along(p2(x + bw / 2.0, y + 1.1), p2(x - bw / 2.0, y + 1.1)), 0.0, bw, z + 3.3 - bh, z + 3.3, 0.0, 5, rng);
                    }
                }
            }
            true
        }
        "armoury" | "guard room" => {
            for _ in 0..3 {
                at_wall!(m, room, z, min(2.2, max(rw, rd) - 0.6), 0.2, 0.55, true, Side::Corner, weapon_rack(m, min(2.2, max(rw, rd) - 0.6), f, rng));
            }
            for _ in 0..3 {
                at_wall!(m, room, z, 0.78, 0.5, 0.5, false, Side::Corner, armour(m, 0.39, 0.25, 0.0, f.metal));
            }
            at_wall!(m, room, z, 1.8, 0.8, 0.7, false, Side::Middle, {
                m.el(Kind::Furniture, "armourer's bench");
                m.cube(Mat::Timber, 0.0, 0.0, 0.82, 1.8, 0.74, 0.9);
                stand(m, f, Mat::Timber, 1.8, 0.74, 0.82, 0.1, 0.05);
                m.el(Kind::Furniture, "anvil");
                m.cube(Mat::DarkMetal, 0.2, 0.26, 0.9, 0.52, 0.5, 0.98);
                m.cube(Mat::DarkMetal, 0.26, 0.3, 0.98, 0.46, 0.46, 1.06);
                m.cube(Mat::DarkMetal, 0.18, 0.32, 1.06, 0.58, 0.44, 1.14);
                for i in 0..4 {
                    let x = 0.9 + i as f64 * 0.13;
                    m.cube(Mat::DarkMetal, x, 0.3, 0.902, x + 0.03, 0.56, 0.93);
                    m.cube(Mat::Timber, x - 0.006, 0.18, 0.902, x + 0.036, 0.3, 0.936);
                }
            });
            if name == "guard room" {
                // The table has a bench on both long sides, so it stands off the
                // wall by one of them.
                at_wall!(m, room, z, 1.9, 1.9, 0.4, false, Side::Corner, {
                    let at = m.seat(0.0, 0.5, 0.0, 0);
                    m.el(Kind::Furniture, "trestle table");
                    dining(m, 1.9, 0.88, f, Look::Medieval, false, rng);
                    m.frame = at;
                });
                at_wall!(m, room, z, 1.9, 0.75, 0.4, false, Side::Corner, {
                    m.el(Kind::Furniture, "cot");
                    m.cube(f.wood, 0.0, 0.0, 0.1, 1.9, 0.72, 0.26);
                    stand(m, f, f.wood, 1.9, 0.72, 0.1, 0.07, 0.04);
                    soft(m, Mat::Crop, p3(0.03, 0.03, 0.26), p3(1.87, 0.69, 0.4), 0.05, 0.02);
                    soft(m, Mat::Linen, p3(0.1, 0.06, 0.38), p3(0.6, 0.4, 0.5), 0.05, 0.0);
                });
            }
            for _ in 0..2 {
                at_wall!(m, room, z, 0.74, 0.74, 0.3, false, Side::Corner, {
                    m.el(Kind::Furniture, "arrow barrel");
                    m.lathe(Mat::Timber, 0.37, 0.37, &[(0.3, 0.0), (0.33, 0.3), (0.3, 0.7)], 16, 0.0, TAU, 1);
                    for k in [0.1, 0.6] {
                        m.lathe(Mat::DarkMetal, 0.37, 0.37, &[(0.335, 0.7 * k - 0.02), (0.335, 0.7 * k + 0.02)], 16, 0.0, TAU, 1);
                    }
                    for i in 0..14 {
                        let a = i as f64 * 2.4;
                        let q = 0.18 * root((i as f64 + 1.0) / 14.0);
                        m.bar(Mat::Timber, p3(0.37 + q * cos(a), 0.37 + q * sin(a), 0.6), p3(0.37 + q * 1.5 * cos(a), 0.37 + q * 1.5 * sin(a), 1.44), 0.012, 0.012);
                    }
                });
            }
            true
        }
        "dungeon" | "cell" => {
            // A barred front, straw on the floor, a chain and a bucket.
            m.el(Kind::Partition, "bars");
            let bar_y = r[1] + 0.1;
            let n = max(4.0, (rw / 0.22).floor()) as usize;
            for i in 0..n + 1 {
                let x = lerp(r[0], r[2], i as f64 / n as f64);
                m.drum(Mat::DarkMetal, x, bar_y, 0.022, z, z + min(h, 2.4), 6);
            }
            for zz in [z + 0.1, z + min(h, 2.4) - 0.1] {
                m.cube(Mat::DarkMetal, r[0], bar_y - 0.03, zz - 0.03, r[2], bar_y + 0.03, zz + 0.03);
            }
            room.bar_off([r[0], r[1], r[2], r[1] + 0.5]);
            m.el(Kind::Furniture, "straw");
            for i in 0..26 {
                let (x, y) = (rng.range(r[0] + 0.3, r[2] - 0.3), rng.range(r[1] + 0.7, r[3] - 0.3));
                let a = rng.range(0.0, TAU);
                m.bar(Mat::Crop, p3(x, y, z + 0.01), p3(x + 0.3 * cos(a), y + 0.3 * sin(a), z + 0.02), 0.09, 0.012);
            }
            // The bucket has its corner.
            room.bar_off([r[2] - 0.6, r[3] - 0.6, r[2], r[3]]);
            at_wall!(m, room, z, 0.5, 0.4, 0.3, false, Side::Corner, {
                m.el(Kind::Furniture, "pallet");
                m.cube(Mat::Timber, 0.0, 0.0, 0.0, 0.5, 0.38, 0.1);
                soft(m, Mat::Crop, p3(0.02, 0.02, 0.1), p3(0.48, 0.36, 0.2), 0.04, 0.02);
            });
            m.el(Kind::Furniture, "chains");
            for sx in [-1.0, 1.0] {
                let x = cx + sx * min(rw * 0.3, 0.9);
                m.lathe(Mat::DarkMetal, x, r[3] - 0.08, &[(0.045, z + 1.5), (0.045, z + 1.54)], 8, 0.0, TAU, 2);
                let mut y = z + 1.5;
                for k in 0..9 {
                    let d = 0.06 - 0.004 * k as f64;
                    m.lathe(Mat::DarkMetal, x + sx * k as f64 * 0.012, r[3] - 0.1, &[(d, y - 0.055), (d, y - 0.045)], 6, 0.0, TAU, 2);
                    y -= 0.05;
                }
            }
            m.el(Kind::Furniture, "bucket");
            m.lathe(Mat::Timber, r[2] - 0.4, r[3] - 0.4, &[(0.0, z), (0.12, z + 0.01), (0.15, z + 0.3)], 12, 0.0, TAU, 1);
            true
        }
        "treasury" | "strongroom" => {
            for _ in 0..4 {
                at_wall!(m, room, z, 1.0, 0.6, 0.45, false, Side::Corner, {
                    m.el(Kind::Furniture, "strongbox");
                    m.cube(f.dark, 0.0, 0.0, 0.0, 1.0, 0.58, 0.6);
                    for x in [0.1, 0.46, 0.82] {
                        m.cube(f.metal, x, -0.006, 0.0, x + 0.08, 0.586, 0.63);
                    }
                    m.cube(f.metal, -0.01, 0.0, 0.58, 1.01, 0.59, 0.66);
                    m.cube(f.metal, 0.44, 0.578, 0.26, 0.56, 0.6, 0.42);
                    // Coins spilling from the lid.
                    for i in 0..12 {
                        let (x, y) = (rng.range(0.1, 0.9), rng.range(0.08, 0.5));
                        m.lathe(Mat::Gold, x, y, &[(0.022, 0.66), (0.022, 0.672)], 8, 0.0, TAU, 2);
                    }
                });
            }
            for _ in 0..2 {
                at_wall!(m, room, z, 1.2, 0.4, 0.5, true, Side::Corner, {
                    m.el(Kind::Furniture, "plate shelves");
                    for k in 0..4 {
                        let zz = 0.5 + k as f64 * 0.45;
                        m.cube(f.wood, 0.0, 0.0, zz, 1.2, 0.38, zz + 0.03);
                        for i in 0..3 {
                            let x = 0.2 + i as f64 * 0.4;
                            decor::vessel(m, x, 0.19, zz + 0.03, 0.3, ((i + k) % 6) as u8, if (i + k) % 3 == 0 { Mat::Gold } else { Mat::Chrome });
                        }
                    }
                });
            }
            if area > 9.0 {
                if let Some((x, y)) = room.middle(1.2, 0.8, 0.8) {
                    m.el(Kind::Furniture, "counting table");
                    let fr = m.seat(x, y, z, 0);
                    slab_top(m, f.wood, f, 0.0, 0.0, 1.2, 0.8, 0.78, 0.04);
                    stand(m, f, f.wood, 1.2, 0.8, 0.74, 0.07, 0.04);
                    for i in 0..5 {
                        let (ax, ay) = (0.2 + rng.range(0.0, 0.8), 0.15 + rng.range(0.0, 0.5));
                        for k in 0..3 + rng.below(5) {
                            m.lathe(Mat::Gold, ax, ay, &[(0.024, 0.78 + k as f64 * 0.006), (0.024, 0.784 + k as f64 * 0.006)], 8, 0.0, TAU, 2);
                        }
                        let _ = i;
                    }
                    decor::papers(m, 0.9, 0.5, 0.78, rng);
                    m.frame = fr;
                }
            }
            true
        }
        "alchemist" | "alchemist's room" | "apothecary" => {
            at_wall!(m, room, z, min(2.2, max(rw, rd) - 0.6), 0.5, 0.7, true, Side::Corner, {
                let w = min(2.2, max(rw, rd) - 0.6);
                m.el(Kind::Furniture, "work bench");
                m.cube(Mat::Timber, 0.0, 0.0, 0.84, w, 0.48, 0.92);
                stand(m, f, Mat::Timber, w, 0.48, 0.84, 0.09, 0.04);
                // Glass vessels, a retort and a burner.
                for i in 0..6 {
                    let x = w * (i as f64 + 0.5) / 6.0;
                    decor::vessel(m, x, 0.22, 0.92, 0.16 + 0.05 * (i % 3) as f64, (i % 6) as u8, Mat::Glass);
                }
                m.el(Kind::Furniture, "retort");
                m.lathe(Mat::Glass, w * 0.5, 0.3, &[(0.0, 1.0), (0.1, 1.06), (0.1, 1.16), (0.03, 1.22), (0.03, 1.3)], 14, 0.0, TAU, 1);
                for k in 0..5 {
                    let a = k as f64 / 5.0 * PI;
                    m.bar(Mat::Glass, p3(w * 0.5 + 0.03 + 0.1 * (1.0 - cos(a)), 0.3, 1.3), p3(w * 0.5 + 0.03 + 0.1 * (1.0 - cos(a + 0.6)), 0.3, 1.3 - 0.06 * sin(a)), 0.02, 0.02);
                }
                m.lathe(Mat::DarkMetal, w * 0.5, 0.3, &[(0.07, 0.92), (0.07, 0.96)], 8, 0.0, TAU, 2);
                m.lathe(Mat::AmberLight, w * 0.5, 0.3, &[(0.0, 1.0), (0.035, 0.97), (0.0, 0.96)], 8, 0.0, TAU, 1);
                // Shelves of jars above.
                for k in 0..3 {
                    let zz = 1.42 + k as f64 * 0.38;
                    m.cube(Mat::Timber, 0.0, 0.0, zz, w, 0.3, zz + 0.026);
                    let n = max(3.0, (w / 0.19).floor()) as usize;
                    for i in 0..n {
                        let x = w * (i as f64 + 0.5) / n as f64;
                        decor::vessel(m, x, 0.15, zz + 0.026, 0.2, ((i * 3 + k) % 6) as u8, if (i + k) % 3 == 0 { Mat::ClayTile } else { Mat::Glass });
                    }
                }
            });
            at_wall!(m, room, z, 1.5, 0.35, 0.55, true, Side::Corner, shelves(m, 1.5, min(h - 0.3, 2.2), f, look, rng));
            at_wall!(m, room, z, 0.6, 0.6, 0.4, false, Side::Corner, {
                m.el(Kind::Furniture, "athanor");
                m.lathe(Mat::Brick, 0.3, 0.3, &[(0.3, 0.0), (0.3, 0.7), (0.22, 0.8), (0.22, 1.2), (0.14, 1.3), (0.14, 1.7), (0.0, 1.72)], 14, 0.0, TAU, 1);
                m.cube(Mat::Screen, 0.16, 0.56, 0.2, 0.44, 0.62, 0.48);
                m.lathe(Mat::AmberLight, 0.3, 0.3, &[(0.0, 0.2), (0.12, 0.4), (0.0, 0.6)], 8, 0.0, TAU, 1);
            });
            if area > 11.0 {
                if let Some((x, y)) = room.middle(1.3, 0.85, 0.72) {
                    let fr = m.seat(x, y, z, 0);
                    m.el(Kind::Furniture, "table");
                    slab_top(m, Mat::Timber, f, 0.0, 0.0, 1.3, 0.85, 0.76, 0.04);
                    stand(m, f, Mat::Timber, 1.3, 0.85, 0.72, 0.07, 0.04);
                    decor::books(m, 0.1, 0.5, 0.2, 0.76, 0.1, rng);
                    decor::papers(m, 0.75, 0.42, 0.76, rng);
                    decor::candle(m, 1.15, 0.2, 0.76, 0.22, Mat::Linen);
                    // A skull on the far corner.
                    m.el(Kind::Furniture, "skull");
                    m.dome(Mat::Ceramic, 1.1, 0.65, 0.84, 0.075, 0.0, 10);
                    m.cube(Mat::Ceramic, 1.06, 0.58, 0.77, 1.14, 0.66, 0.84);
                    m.frame = fr;
                }
            }
            true
        }
        "bar" | "tavern" => {
            let bw = min(max(rw, rd) * 0.7, 4.4);
            at_wall!(m, room, z, bw, 1.3, 1.0, true, Side::Middle, {
                m.el(Kind::Furniture, "bar counter");
                // The counter, a footrail, and the back fitting with bottles.
                m.cube(f.wood, 0.0, 0.62, 0.0, bw, 1.24, 1.06);
                m.cube(if s.rich > 0.5 { Mat::Marble } else { f.wood }, -0.05, 0.56, 1.06, bw + 0.05, 1.3, 1.12);
                let n = max(2.0, (bw / 0.6).floor()) as usize;
                for i in 0..n {
                    let (a, b) = (bw * i as f64 / n as f64 + 0.02, bw * (i + 1) as f64 / n as f64 - 0.02);
                    m.cube(f.wood, a, 1.24, 0.1, b, 1.26, 1.0);
                    if s.rich > 0.4 {
                        m.cube(f.wood, a + 0.05, 1.26, 0.16, b - 0.05, 1.285, 0.94);
                    }
                }
                m.bar(f.metal, p3(0.1, 1.42, 0.16), p3(bw - 0.1, 1.42, 0.16), 0.035, 0.035);
                m.el(Kind::Furniture, "back bar");
                m.cube(f.wood, 0.0, 0.0, 0.0, bw, 0.4, 0.95);
                m.cube(if s.rich > 0.5 { Mat::Marble } else { f.wood }, -0.03, 0.0, 0.95, bw + 0.03, 0.44, 1.0);
                m.cube(Mat::Mirror, 0.1, 0.02, 1.1, bw - 0.1, 0.03, min(h - 0.5, 2.1));
                for k in 0..3 {
                    let zz = 1.14 + k as f64 * 0.3;
                    if zz + 0.3 > min(h - 0.5, 2.1) {
                        break;
                    }
                    m.cube(f.wood, 0.1, 0.03, zz, bw - 0.1, 0.22, zz + 0.026);
                    let q = max(3.0, (bw / 0.14).floor()) as usize;
                    for i in 0..q {
                        let x = lerp(0.16, bw - 0.16, i as f64 / (q - 1) as f64);
                        let hh = 0.2 + 0.07 * ((i % 3) as f64);
                        m.lathe(
                            if i % 3 == 0 { Mat::Glass } else { Mat::GlazedTile },
                            x,
                            0.12,
                            &[(0.0, zz + 0.026), (0.036, zz + 0.03), (0.036, zz + hh * 0.6), (0.014, zz + hh * 0.8), (0.014, zz + hh)],
                            8,
                            0.0,
                            TAU,
                            1,
                        );
                    }
                }
                m.el(Kind::Furniture, "taps");
                for i in 0..3 {
                    let x = bw * 0.5 + (i as f64 - 1.0) * 0.1;
                    m.drum(Mat::Chrome, x, 0.95, 0.018, 1.0, 1.26, 8);
                    m.bar(Mat::Chrome, p3(x, 0.95, 1.26), p3(x, 1.08, 1.22), 0.03, 0.03);
                }
                m.el(Kind::Furniture, "bar stools");
                let st = max(1.0, (bw / 0.65).floor()) as usize;
                for i in 0..st {
                    let x = bw * (i as f64 + 0.5) / st as f64;
                    m.lathe(if s.rich > 0.4 { Mat::Leather } else { f.wood }, x, 1.72, &[(0.0, 0.72), (0.16, 0.715), (0.17, 0.76), (0.0, 0.775)], 14, 0.0, TAU, 1);
                    for k in 0..4 {
                        let a = k as f64 * PI / 2.0 + PI / 4.0;
                        m.bar(f.metal, p3(x + 0.19 * cos(a), 1.72 + 0.19 * sin(a), 0.0), p3(x + 0.11 * cos(a), 1.72 + 0.11 * sin(a), 0.72), 0.022, 0.022);
                    }
                    m.lathe(f.metal, x, 1.72, &[(0.165, 0.26), (0.165, 0.282)], 12, 0.0, TAU, 2);
                }
            });
            // Tables away from the counter.
            let n = limit((area / 7.0).floor(), 1.0, 5.0) as usize;
            for _ in 0..n {
                if let Some((x, y)) = room.middle(0.8, 0.8, 0.72) {
                    let fr = m.seat(x, y, z, 0);
                    m.el(Kind::Furniture, "table");
                    m.lathe(if s.rich > 0.4 { Mat::Marble } else { f.wood }, 0.4, 0.4, &[(0.3, 0.72), (0.3, 0.755), (0.0, 0.755)], 20, 0.0, TAU, 1);
                    m.lathe(f.metal, 0.4, 0.4, &[(0.25, 0.0), (0.25, 0.03), (0.055, 0.1), (0.055, 0.72), (0.2, 0.72)], 14, 0.0, TAU, 1);
                    for (ox, oy, q) in [(-0.1, -0.52, 0u8), (0.9, 1.32, 2)] {
                        let g = m.seat(0.4 + ox, 0.4 + oy, 0.0, q);
                        chair(m, f, if olden(look) { 1 } else { 0 });
                        m.frame = g;
                    }
                    decor::vessel(m, 0.4, 0.4, 0.755, 0.14, 2, Mat::Glass);
                    decor::candle(m, 0.52, 0.3, 0.755, 0.14, Mat::Linen);
                    m.frame = fr;
                }
            }
            if olden(look) {
                for _ in 0..2 {
                    at_wall!(m, room, z, 0.74, 0.74, 0.3, false, Side::Corner, {
                        m.el(Kind::Furniture, "barrel");
                        m.lathe(Mat::Timber, 0.37, 0.37, &[(0.27, 0.0), (0.33, 0.3), (0.34, 0.5), (0.33, 0.7), (0.27, 0.95)], 16, 0.0, TAU, 1);
                        for k in [0.12, 0.3, 0.7, 0.88] {
                            m.lathe(Mat::DarkMetal, 0.37, 0.37, &[(0.342, 0.95 * k - 0.02), (0.342, 0.95 * k + 0.02)], 16, 0.0, TAU, 1);
                        }
                    });
                }
            }
            true
        }
        "laboratory" | "clean room" => {
            let w = min(max(rw, rd) - 0.8, 3.6);
            for _ in 0..2 {
                at_wall!(m, room, z, w, 0.8, 0.95, true, Side::Corner, {
                    m.el(Kind::Furniture, "laboratory bench");
                    m.cube(Mat::Steel, 0.05, 0.08, 0.1, w - 0.05, 0.72, 0.88);
                    m.cube(Mat::Worktop, 0.0, 0.0, 0.88, w, 0.78, 0.93);
                    let n = max(2.0, (w / 0.7).floor()) as usize;
                    for i in 0..n {
                        let (a, b) = (w * i as f64 / n as f64 + 0.06, w * (i + 1) as f64 / n as f64 - 0.06);
                        for k in 0..2 {
                            let zz = 0.18 + k as f64 * 0.34;
                            m.cube(Mat::Steel, a, 0.72, zz, b, 0.74, zz + 0.3);
                            m.cube(Mat::Chrome, (a + b) / 2.0 - 0.07, 0.74, zz + 0.25, (a + b) / 2.0 + 0.07, 0.756, zz + 0.265);
                        }
                    }
                    // A gas tap, a sink and glassware.
                    m.drum(Mat::Chrome, w * 0.5, 0.18, 0.016, 0.93, 1.1, 8);
                    m.bar(Mat::Chrome, p3(w * 0.5, 0.18, 1.1), p3(w * 0.5, 0.28, 1.08), 0.026, 0.026);
                    m.cube(Mat::Chrome, 0.12, 0.2, 0.8, 0.52, 0.6, 0.806);
                    for i in 0..5 {
                        let x = w * 0.62 + i as f64 * 0.13;
                        decor::vessel(m, x, 0.4, 0.93, 0.16 + 0.04 * (i % 3) as f64, (i % 6) as u8, Mat::Glass);
                    }
                    // A shelf of reagents and a wall of cupboards above.
                    m.cube(Mat::Steel, 0.0, 0.0, 1.5, w, 0.35, 2.1);
                    for i in 0..n {
                        let (a, b) = (w * i as f64 / n as f64 + 0.01, w * (i + 1) as f64 / n as f64 - 0.01);
                        m.cube(Mat::Glass, a, 0.35, 1.54, b, 0.36, 2.06);
                        for k in 0..2 {
                            let zz = 1.58 + k as f64 * 0.26;
                            m.cube(Mat::Steel, a, 0.04, zz, b, 0.34, zz + 0.02);
                            for q in 0..4 {
                                let x = lerp(a + 0.06, b - 0.06, q as f64 / 3.0);
                                decor::vessel(m, x, 0.19, zz + 0.02, 0.2, ((q + k) % 6) as u8, Mat::Glass);
                            }
                        }
                    }
                });
            }
            if let Some((x, y)) = room.middle(min(rw - 2.4, 2.4), min(rd - 2.4, 1.1), 0.95) {
                let fr = m.seat(x, y, z, 0);
                let (w2, d2) = (min(rw - 2.4, 2.4), min(rd - 2.4, 1.1));
                m.el(Kind::Furniture, "island bench");
                m.cube(Mat::Steel, 0.06, 0.06, 0.1, w2 - 0.06, d2 - 0.06, 0.88);
                m.cube(Mat::Worktop, 0.0, 0.0, 0.88, w2, d2, 0.93);
                m.el(Kind::Furniture, "microscope");
                m.cube(Mat::DarkMetal, w2 * 0.3, d2 * 0.4, 0.93, w2 * 0.3 + 0.2, d2 * 0.4 + 0.3, 0.97);
                m.bar(Mat::DarkMetal, p3(w2 * 0.3 + 0.16, d2 * 0.4 + 0.24, 0.97), p3(w2 * 0.3 + 0.16, d2 * 0.4 + 0.24, 1.3), 0.05, 0.05);
                m.bar(Mat::DarkMetal, p3(w2 * 0.3 + 0.16, d2 * 0.4 + 0.24, 1.3), p3(w2 * 0.3 + 0.1, d2 * 0.4 + 0.1, 1.24), 0.045, 0.045);
                m.lathe(Mat::DarkMetal, w2 * 0.3 + 0.1, d2 * 0.4 + 0.1, &[(0.03, 1.2), (0.02, 1.02)], 8, 0.0, TAU, 1);
                for i in 0..4 {
                    decor::vessel(m, w2 * 0.6 + i as f64 * 0.12, d2 * 0.5, 0.93, 0.18, (i % 6) as u8, Mat::Glass);
                }
                m.frame = fr;
            }
            for _ in 0..2 {
                at_wall!(m, room, z, 0.72, 0.78, 0.7, true, Side::Corner, {
                    m.el(Kind::Furniture, "cabinet");
                    m.cube(Mat::Steel, 0.0, 0.0, 0.05, 0.72, 0.74, 2.0);
                    m.cube(Mat::Glass, 0.03, 0.74, 0.1, 0.69, 0.75, 1.95);
                    for k in 0..4 {
                        let zz = 0.3 + k as f64 * 0.42;
                        m.cube(Mat::Steel, 0.02, 0.04, zz, 0.7, 0.72, zz + 0.02);
                        for i in 0..3 {
                            decor::vessel(m, 0.14 + i as f64 * 0.22, 0.36, zz + 0.02, 0.22, ((i + k) % 6) as u8, Mat::Glass);
                        }
                    }
                    m.cube(Mat::Chrome, 0.62, 0.75, 0.9, 0.646, 0.77, 1.2);
                });
            }
            at_wall!(m, room, z, 0.6, 0.6, 0.45, false, Side::Corner, {
                m.el(Kind::Furniture, "stool");
                m.lathe(Mat::Rubber, 0.3, 0.3, &[(0.0, 0.62), (0.17, 0.615), (0.17, 0.655), (0.0, 0.66)], 16, 0.0, TAU, 1);
                m.drum(Mat::Chrome, 0.3, 0.3, 0.025, 0.1, 0.62, 8);
                for k in 0..5 {
                    let a = k as f64 / 5.0 * TAU;
                    m.bar(Mat::Chrome, p3(0.3, 0.3, 0.12), p3(0.3 + 0.24 * cos(a), 0.3 + 0.24 * sin(a), 0.04), 0.022, 0.022);
                }
            });
            let _ = p;
            true
        }
        "vaulted pool" | "pool" => {
            let (pw, pd) = (max(2.0, rw - 2.6), max(3.0, rd - 3.0));
            m.el(Kind::Slab, "pool");
            let (x0, y0) = (cx - pw / 2.0, cy - pd / 2.0);
            // The tank, its coping and the water.
            for (a, b, c, d) in [(x0 - 0.3, y0 - 0.3, x0, y0 + pd + 0.3), (x0 + pw, y0 - 0.3, x0 + pw + 0.3, y0 + pd + 0.3), (x0, y0 - 0.3, x0 + pw, y0), (x0, y0 + pd, x0 + pw, y0 + pd + 0.3)] {
                m.cube(f.stone, a, b, z - 1.5, c, d, z + 0.1);
            }
            m.cube(Mat::Tile, x0, y0, z - 1.5, x0 + pw, y0 + pd, z - 1.42);
            for (a, b, c, d) in [(x0, y0, x0 + 0.06, y0 + pd), (x0 + pw - 0.06, y0, x0 + pw, y0 + pd), (x0, y0, x0 + pw, y0 + 0.06), (x0, y0 + pd - 0.06, x0 + pw, y0 + pd)] {
                m.cube(Mat::Tile, a, b, z - 1.5, c, d, z + 0.02);
            }
            m.quad(Mat::Water, p3(x0, y0, z - 0.2), p3(x0 + pw, y0, z - 0.2), p3(x0 + pw, y0 + pd, z - 0.2), p3(x0, y0 + pd, z - 0.2));
            room.bar_off([x0 - 0.4, y0 - 0.4, x0 + pw + 0.4, y0 + pd + 0.4]);
            // Steps down at one end.
            for k in 0..4 {
                let t = k as f64;
                m.cube(Mat::Tile, cx - 0.9, y0 + 0.06 + t * 0.3, z - 0.3 - t * 0.3, cx + 0.9, y0 + 0.36 + t * 0.3, z + 0.02);
            }
            for _ in 0..4 {
                at_wall!(m, room, z, 0.78, 1.95, 0.4, false, Side::Corner, {
                    m.el(Kind::Furniture, "lounger");
                    m.cube(f.wood, 0.04, 0.1, 0.3, 0.74, 1.85, 0.36);
                    stand(m, f, f.wood, 0.78, 1.95, 0.3, 0.05, 0.05);
                    soft(m, Mat::Linen, p3(0.06, 0.12, 0.34), p3(0.72, 1.35, 0.44), 0.04, 0.02);
                    let g = m.seat(0.06, 1.35, 0.3, 0);
                    soft(m, Mat::Linen, p3(0.0, 0.0, 0.0), p3(0.66, 0.52, 0.38), 0.04, 0.0);
                    m.frame = g;
                });
            }
            for _ in 0..3 {
                at_wall!(m, room, z, 0.6, 0.6, 0.3, false, Side::Corner, plant(m, f, 0.3, 0.3, 0.0, 1.9, rng.below(4) as u8));
            }
            true
        }
        _ => false,
    }
}

const ROOMS: &[Move] = &[
    ("in-great-hall", "Great hall", 1), ("in-throne", "Throne room", 2), ("in-chapel", "Chapel", 1), ("in-library", "Library", 1),
    ("in-castle-kitchen", "Castle kitchen", 1), ("in-armoury", "Armoury", 1), ("in-cellar", "Wine cellar", 1), ("in-solar", "Solar", 0),
    ("in-bedchamber", "Bedchamber", 1), ("in-garderobe", "Garderobe", 0), ("in-study", "Study", 0), ("in-dungeon", "Dungeon", 2),
    ("in-treasury", "Treasury", 2), ("in-alchemist", "Alchemist's room", 2), ("in-dining", "Dining room", 0), ("in-living", "Living room", 0),
    ("in-bedroom", "Bedroom", 0), ("in-kitchen", "Kitchen", 0), ("in-bathroom", "Bathroom", 0), ("in-spa", "Spa", 1),
    ("in-garage", "Garage", 0), ("in-workshop", "Workshop", 0), ("in-cinema", "Home cinema", 1), ("in-bar", "Bar", 1),
    ("in-laboratory", "Laboratory", 1), ("in-gym", "Gym", 0), ("in-nursery", "Nursery", 0), ("in-playroom", "Playroom", 0),
    ("in-utility", "Utility room", 0), ("in-dressing", "Dressing room", 0), ("in-hall", "Entrance hall", 0), ("in-reception", "Reception", 0),
    ("in-music", "Music room", 1), ("in-pool", "Vaulted pool", 2), ("in-guard", "Guard room", 1), ("in-pantry", "Pantry", 0),
];
pub const LOOKS: &[Move] = &[
    ("as-gothic", "Dark Gothic", 2), ("as-medieval", "Medieval", 1), ("as-renaissance", "Renaissance", 1), ("as-baroque", "Baroque", 2),
    ("as-victorian", "Victorian", 1), ("as-deco", "Art deco", 1), ("as-midcentury", "Mid-century", 0), ("as-minimal", "Minimal", 0),
    ("as-japanese", "Japanese", 1), ("as-nordic", "Nordic", 0), ("as-industrial", "Industrial", 1), ("as-villa", "Luxury villa", 1),
    ("as-hightech", "High tech", 1), ("as-modern", "Modern", 0), ("as-classic", "Classical", 0), ("as-roman", "Roman", 1),
    ("as-chinese", "Chinese", 1),
];
const MEANS: &[Move] = &[("poor-room", "Plain and poor", 0), ("plain-room", "Ordinary", 0), ("rich-room", "Rich", 1), ("palatial-room", "Palatial", 2)];
const DAYLIGHT: &[Move] = &[
    ("one-window", "One window", 0), ("two-windows", "Two windows", 0), ("window-bay", "A bay of windows", 1),
    ("tall-lights", "Tall lights to the floor", 1), ("no-windows", "No window", 1),
];
const SHAPES: &[Move] = &[("square-room", "Square", 0), ("long-room", "Long", 0), ("wide-room", "Wide", 0), ("low-room", "Low", 0), ("lofty-room", "Lofty", 1)];

pub const GRAMMAR: Grammar = Grammar {
    id: "room",
    name: "Furnished room",
    families: &[("Room", ROOMS), ("Look", LOOKS), ("Means", MEANS), ("Daylight", DAYLIGHT), ("Shape", SHAPES)],
};

/// Looks that suit a room, so that a Gothic kitchen is not asked for by
/// accident when nothing was said.
fn fit(p: &Vec<usize>) -> f64 {
    let old = [0usize, 1, 2, 3, 4, 5, 6, 11, 12, 13, 33, 34, 35].contains(&p[0]);
    let new = [18, 19, 20, 22, 24, 25, 26, 27, 28, 29, 31].contains(&p[0]);
    let olden_look = [0, 1, 2, 15].contains(&p[1]);
    let modern_look = [5, 6, 7, 10, 12, 13].contains(&p[1]);
    let mut s = 0.0;
    if old && olden_look {
        s += 2.0;
    }
    if old && modern_look {
        s -= 2.0;
    }
    if new && modern_look {
        s += 1.5;
    }
    if new && olden_look {
        s -= 1.5;
    }
    // A dungeon or a treasury is never palatial; a throne room never poor.
    if [11, 12].contains(&p[0]) && p[2] == 3 {
        s -= 2.0;
    }
    if p[0] == 1 && p[2] < 2 {
        s -= 2.0;
    }
    s
}

/// The name, look, size and height that a set of moves asks for.
fn read(p: &Vec<usize>, wide: f64) -> (&'static str, Look, f64, f64, f64, f64) {
    let name = [
        "great hall", "throne room", "chapel", "library", "castle kitchen", "armoury", "wine cellar", "solar", "bedchamber", "garderobe",
        "study", "dungeon", "treasury", "alchemist", "dining room", "living room", "bedroom", "kitchen", "bathroom", "spa",
        "garage", "workshop", "home cinema", "bar", "laboratory", "gym", "nursery", "playroom", "utility room", "wardrobe",
        "hall", "reception", "music room", "vaulted pool", "guard room", "pantry",
    ][p[0]];
    let look = [
        Look::Gothic, Look::Medieval, Look::Renaissance, Look::Baroque, Look::Victorian, Look::Deco, Look::MidCentury, Look::Minimal,
        Look::Japanese, Look::Nordic, Look::Industrial, Look::Villa, Look::HighTech, Look::Modern, Look::Classic, Look::Roman, Look::Chinese,
    ][p[1]];
    // This type exists to be looked at: a room shown alone is always a
    // finished room, so even its plainest grade is a grade people pay for.
    let rich = [0.55, 0.72, 0.88, 1.0][p[2]];
    // The shape of the plan, and the height of the room.
    let (a, b) = match p[4] {
        1 => (0.72, 1.5),
        2 => (1.4, 0.76),
        _ => (1.0, 1.0),
    };
    let base = match name {
        "great hall" | "throne room" | "chapel" | "vaulted pool" => 6.0,
        "garderobe" | "utility room" | "pantry" | "wardrobe" => 2.6,
        "library" | "reception" | "bar" | "armoury" => 4.0,
        _ => 3.0,
    };
    let tall = match p[4] {
        3 => 0.72,
        4 => 1.45,
        _ => 1.0,
    };
    let h = limit(base * tall * (0.9 + 0.2 * rich), 2.3, 9.5);
    (name, look, wide * a, wide * b, rich, h)
}

/// One furnished room, built by itself: a floor, four walls with a door and
/// windows, a ceiling, and everything the room's own rules put inside.
pub fn build(m: &mut Model, text: &str, wide: f64, rng: &mut Rng) -> f64 {
    one(m, text, Vec::new(), wide, rng)
}

/// The same room under the rules of two to four looks at once.
pub fn merged(m: &mut Model, parts: &str, text: &str, wide: f64, rng: &mut Rng) -> f64 {
    let mates = crate::looks::read(parts, rng);
    let i = crate::looks::ORDER.iter().position(|l| *l == mates[0].0).unwrap_or(0);
    let mut words = format!("{},{}", text, LOOKS[i].0);
    // What was not said is chosen so that both books can be seen at once: a
    // rich room, about as wide as it is deep, with daylight.
    for (family, usual) in [(MEANS, "palatial-room"), (SHAPES, "square-room"), (DAYLIGHT, "window-bay")] {
        if !text.split(',').any(|w| family.iter().any(|f| f.0 == w.trim())) {
            words.push(',');
            words.push_str(usual);
        }
    }
    one(m, &words, mates, wide, rng)
}

fn one(m: &mut Model, text: &str, mates: Vec<(Look, f64)>, wide: f64, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    GRAMMAR.describe(m, &p);
    let (name, look, w, d, rich, h) = read(&p, wide);
    let (w, d) = (limit(w, 1.4, 30.0), limit(d, 1.4, 30.0));
    let t = if olden(look) { 0.7 } else { 0.3 };
    let s = decor::scheme(look, name, w * d, h, rich, rng);
    m.fact("Room", format!("{} by {} m, {} m high", (w * 10.0).round() / 10.0, (d * 10.0).round() / 10.0, (h * 10.0).round() / 10.0));
    // One room shown by itself: its door opens straight to the outside, so it
    // is its own way out. The dwelling rules on area, light and escape are
    // measured on whole buildings, not on a room cut out of one.
    let sp = m.space(name, 0.0, 0.0, w, d, h, 2.0, false);
    m.spaces[sp].exit = true;
    // The slab, the walls and the ceiling.
    m.el(Kind::Slab, "floor");
    m.cube(s.stone, -t, -t, -0.3, w + t, d + t, 0.0);
    let dw = min(1.05, w * 0.4);
    let du = w / 2.0 - dw / 2.0;
    // The walls stand outside the room: their inner faces are where `Room`
    // believes them to be, so what hangs on a wall hangs on its surface.
    let (side, far) = (t / 2.0 - 0.07, t / 2.0 - 0.19);
    let corners = [p2(-side, -side), p2(w + side, -side), p2(w + side, d + far), p2(-side, d + far)];
    // Windows: on the far wall, and on the sides when asked for.
    let (sill, head) = (limit(h * 0.22, 0.4, 1.1), limit(h * 0.78, 1.6, 3.2));
    let (sill, head) = if p[3] == 3 { (0.06, limit(h * 0.86, 1.8, 3.6)) } else { (sill, head) };
    let mut wins: Vec<(bool, f64, f64, f64, f64, f64)> = Vec::new();
    let glass = p[3] != 4;
    let bays = match p[3] {
        0 => 1,
        1 => 2,
        2 => max(2.0, (w / 1.3).floor()) as usize,
        3 => max(1.0, (w / 2.0).floor()) as usize,
        _ => 0,
    };
    for q in 0..4 {
        let (a, b) = (corners[q], corners[(q + 1) % 4]);
        let l = along(a, b);
        let run = if q % 2 == 0 { w } else { d };
        let mut opens: Vec<Open> = Vec::new();
        if q == 0 {
            opens.push(door(du + side, dw, limit(h * 0.72, 2.05, 3.2)));
        }
        if q == 2 && glass {
            let ww = min(run / (bays as f64 + 0.8), 1.5);
            for i in 0..bays {
                let u = lerp(run * 0.5 - (bays as f64 - 1.0) * ww * 0.9, run * 0.5 + (bays as f64 - 1.0) * ww * 0.9, if bays == 1 { 0.5 } else { i as f64 / (bays - 1) as f64 });
                opens.push(if olden(look) {
                    void(u + side - ww / 2.0, ww, sill, head, if look == Look::Gothic { Top::Pointed } else { Top::Round })
                } else {
                    window(u + side - ww / 2.0, ww, sill, head)
                });
                wins.push((false, d, run - u, ww, sill, head));
                m.spaces[sp].glazing += ww * (head - sill);
            }
        }
        m.el(Kind::Wall, "wall");
        m.wall(Kind::Wall, s.wall, a, b, 0.0, h, t, &opens);
        // The reveals, so that the wall shows its thickness.
        let _ = l;
    }
    m.el(Kind::Slab, "ceiling");
    m.cube(Mat::Ceiling, -t, -t, h, w + t, d + t, h + 0.3);
    // The door leaf, held open against the wall.
    m.el(Kind::Door, "door");
    let fr = m.seat(du + 0.05, 0.02, 0.0, 0);
    if olden(look) {
        plank_door(m, s.wood, s.metal, dw - 0.1, limit(h * 0.72, 2.05, 3.2) - 0.06, 0.055);
    } else {
        let dh = limit(h * 0.72, 2.05, 3.2) - 0.06;
        m.cube(s.wood, 0.0, 0.0, 0.0, dw - 0.1, 0.04, dh);
        for k in 0..2 {
            let (a, b) = (lerp(0.12, dh - 0.12, k as f64 * 0.52), lerp(0.12, dh - 0.12, 0.44 + k as f64 * 0.56));
            m.cube(s.wood, 0.1, 0.04, a, dw - 0.2, 0.052, b);
            m.cube(s.wood, 0.14, -0.008, a + 0.04, dw - 0.24, 0.0, b - 0.04);
        }
        m.lathe(s.metal, dw - 0.2, 0.06, &[(0.0, 1.02), (0.02, 1.04), (0.02, 1.08), (0.0, 1.1)], 8, 0.0, TAU, 1);
    }
    m.frame = fr;
    let ways = vec![(false, 0.0, du + dw / 2.0, dw)];
    let mut room = Room::new([0.0, 0.0, w, d], 0.0, h, [false, false, true, false], ways, look).glazed(wins).worth(rich);
    if mates.len() > 1 {
        room.fill = text.split(',').any(|w| w.trim() == "fill");
        let names: Vec<String> = mates.iter().map(|l| LOOKS[crate::looks::ORDER.iter().position(|x| *x == l.0).unwrap_or(0)].1.to_string()).collect();
        m.fact("Merged from", names.join(" + "));
        m.fact("Way of merging", crate::looks::WAYS[if room.fill { 1 } else { 0 }].1.to_string());
        room.mates = mates;
    }
    furnish(m, name, &mut room, rng);
    if room.mates.len() > 1 {
        let count = |k: &str| m.merged.iter().filter(|v| v.kind == k).count();
        let line = format!("{} agree, {} went to one of them, {} met in between", count("agree"), count("move"), count("meet"));
        m.fact("Rules merged", line);
    }
    m.check("furnish.route", room.least, 0.3, false);
    // One room has no outside worth looking at, so the visitor starts inside
    // it: just within the door, at eye height, looking the length of the room.
    // A person coming through the door looks a little down and a little to
    // one side, which is where the furniture is; aimed level and central, a
    // room shows nothing but its far wall.
    let eye = min(1.6, h * 0.58);
    m.fact("View", format!("{},{},{},{},{},{},{}",
        du + dw / 2.0 - w * 0.16, 0.78, eye,
        w * 0.62, d * 0.88, eye * 0.78, 76.0));
    max(w, d)
}
