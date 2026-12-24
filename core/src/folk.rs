//! East Asian timber buildings and the vernacular houses of the world.

use crate::historic::{quarter, room, row};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

fn bracket(m: &mut Model, x: f64, y: f64, z: f64, s: f64) {
    m.el(Kind::Ornament, "bracket set");
    for i in 0..3 {
        let k = (i as f64 + 1.0) * 0.32 * s;
        let zz = z + i as f64 * 0.24 * s;
        m.cube(Mat::GlazedTile, x - k, y - 0.09 * s, zz, x + k, y + 0.09 * s, zz + 0.16 * s);
        m.cube(Mat::GlazedTile, x - 0.09 * s, y - k, zz, x + 0.09 * s, y + k, zz + 0.16 * s);
    }
}

/// A hall of `n` bays on a stone terrace, with one or two roofs.
pub fn hall(m: &mut Model, n: usize, double: bool, glaze: Mat) -> f64 {
    let n = if n < 3 { 3 } else { n };
    let bay = 4.6;
    let deep = if n > 6 { 4 } else { 3 };
    let (w, d) = (n as f64 * bay, deep as f64 * 4.2);
    let (x0, y0) = (-w / 2.0, -d / 2.0);
    let mut z = 0.0;
    let tiers = if double { 3 } else { 1 };
    for i in 0..tiers {
        let o = 3.0 + (tiers - 1 - i) as f64 * 3.4;
        m.el(Kind::Footing, "terrace");
        m.cube(Mat::Marble, x0 - o, y0 - o, z, -x0 + o, -y0 + o, z + 1.25);
        let c = [p2(x0 - o + 0.2, y0 - o + 0.2), p2(-x0 + o - 0.2, y0 - o + 0.2), p2(-x0 + o - 0.2, -y0 + o - 0.2), p2(x0 - o + 0.2, -y0 + o - 0.2)];
        for e in 0..4 {
            let (a, b) = (c[e], c[(e + 1) % 4]);
            if e == 0 {
                let l = along(a, b);
                m.rail(Mat::Marble, a, l.flat(l.l / 2.0 - 3.2, 0.0), z + 1.25, 1.07, 1.2);
                m.rail(Mat::Marble, l.flat(l.l / 2.0 + 3.2, 0.0), b, z + 1.25, 1.07, 1.2);
            } else {
                m.rail(Mat::Marble, a, b, z + 1.25, 1.07, 1.2);
            }
        }
        m.steps(Mat::Marble, -3.0, 3.0, y0 - o, z, 1.25, 0.32, 9);
        z += 1.25;
    }
    let h = if double { 6.4 } else { 4.6 };
    for i in 0..n + 1 {
        for j in 0..deep + 1 {
            let edge = i == 0 || i == n || j == 0 || j == deep;
            let inner = j == 1 || j == deep - 1;
            if !edge && !inner {
                continue;
            }
            let (x, y) = (x0 + i as f64 * bay, y0 + j as f64 * d / deep as f64);
            m.el(Kind::Column, "timber column");
            m.lathe(Mat::Stone, x, y, &[(0.55, z), (0.5, z + 0.18), (0.36, z + 0.2)], 16, 0.0, TAU, 2);
            m.drum(Mat::RedPaint, x, y, 0.3, z + 0.18, z + h, 16);
            if edge {
                bracket(m, x, y, z + h + 0.3, 1.0);
            }
        }
    }
    m.el(Kind::Beam, "tie beams");
    for (a, b) in [(p2(x0, y0), p2(-x0, y0)), (p2(-x0, y0), p2(-x0, -y0)), (p2(-x0, -y0), p2(x0, -y0)), (p2(x0, -y0), p2(x0, y0))] {
        let l = along(a, b);
        m.block(Mat::GlazedTile, &l, -0.4, l.l + 0.4, -0.16, 0.16, z + h - 0.5, z + h);
        m.block(Mat::RedPaint, &l, -0.4, l.l + 0.4, -0.2, 0.2, z + h, z + h + 0.3);
    }
    // Lattice doors in front, and solid walls on the other sides.
    let l = p2(x0, y0 + d / deep as f64);
    let b = p2(-x0, l.y);
    let doors = row(w, n, bay * 0.8, 0.0, h - 1.0, Top::Flat, Fill::Lattice);
    m.wall(Kind::Wall, Mat::RedPaint, l, b, z, h - 0.5, 0.2, &doors);
    m.wall(Kind::Wall, Mat::RedPaint, p2(-x0, l.y), p2(-x0, -y0), z, h - 0.5, 0.5, &[]);
    m.wall(Kind::Wall, Mat::RedPaint, p2(-x0, -y0), p2(x0, -y0), z, h - 0.5, 0.5, &[]);
    m.wall(Kind::Wall, Mat::RedPaint, p2(x0, -y0), p2(x0, l.y), z, h - 0.5, 0.5, &[]);
    let o = 2.4;
    let ze = z + h + 0.95;
    if double {
        m.song_roof(glaze, x0 - o, y0 - o, -x0 + o, -y0 + o, ze, 0.25, 1.1, 0.62);
        let k = 3.4;
        let (a, b) = (x0 + k, y0 + k * 0.8);
        let zu = ze + 2.9;
        room(m, Mat::RedPaint, [a, b, -a, -b], ze + 0.2, 4.6, 0.4, [&[], &[], &[], &[]]);
        for i in 0..n {
            let x = lerp(a, -a, (i as f64 + 0.5) / n as f64);
            bracket(m, x, b, zu + 1.0, 0.9);
            bracket(m, x, -b, zu + 1.0, 0.9);
        }
        return m.song_roof(glaze, a - o, b - o, -a + o, -b + o, zu + 1.9, 0.3333, 1.1, 0.0);
    }
    m.song_roof(glaze, x0 - o, y0 - o, -x0 + o, -y0 + o, ze, 0.3333, 1.0, 0.0)
}

pub fn pagoda(m: &mut Model, tiers: usize, timber: bool) -> f64 {
    let tiers = if tiers < 3 { 3 } else { tiers };
    let mut z = 1.4;
    let body = if timber { Mat::DarkTimber } else { Mat::RedPaint };
    m.el(Kind::Footing, "terrace");
    m.cube(Mat::Stone, -7.5, -7.5, 0.0, 7.5, 7.5, 1.4);
    m.steps(Mat::Stone, -1.6, 1.6, -7.5, 0.0, 1.4, 0.3, 9);
    for i in 0..tiers {
        m.storey = i as i32;
        let k = 1.0 - 0.52 * i as f64 / tiers as f64;
        let r = 4.6 * k;
        let h = 3.5 * (0.72 + 0.28 * k);
        let o = [Open { u: r, w: r * 0.55, sill: 0.0, head: h * 0.78, top: Top::Flat, fill: Fill::Lattice }];
        room(m, if timber { Mat::Whitewash } else { body }, [-r, -r, r, r], z, h, 0.25, [&o, &o, &o, &o]);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-0.36, -1.0), (0.36, -1.0), (-0.36, 1.0), (0.36, 1.0), (-1.0, -0.36), (-1.0, 0.36), (1.0, -0.36), (1.0, 0.36)] {
            m.el(Kind::Column, "timber column");
            m.drum(body, x * r * 1.02, y * r * 1.02, 0.19, z, z + h, 10);
            bracket(m, x * r * 1.05, y * r * 1.05, z + h, 0.62);
        }
        if i > 0 {
            let q = r + 0.85;
            for (a, b) in [(p2(-q, -q), p2(q, -q)), (p2(q, -q), p2(q, q)), (p2(q, q), p2(-q, q)), (p2(-q, q), p2(-q, -q))] {
                m.rail(body, a, b, z + 0.02, 1.07, 0.6);
            }
            m.el(Kind::Slab, "gallery");
            m.cube(body, -q - 0.1, -q - 0.1, z - 0.12, q + 0.1, q + 0.1, z + 0.02);
            // The frame goes down through the roof below.
            m.cube(Mat::DarkTimber, -r - 0.2, -r - 0.2, z - 1.3, r + 0.2, r + 0.2, z - 0.1);
        }
        let last = i + 1 == tiers;
        let e = r + 2.5 * (0.6 + 0.4 * k);
        let roof = if timber { Mat::Slate } else { Mat::GlazedTile };
        let t = m.song_roof(roof, -e, -e, e, e, z + h + 0.5, if last { 0.36 } else { 0.25 }, 0.75, if last { 0.0 } else { 0.5 });
        z = if last { t } else { z + h + 0.5 + e * 0.32 };
    }
    m.el(Kind::Ornament, "finial");
    m.drum(Mat::Bronze, 0.0, 0.0, 0.12, z - 0.4, z + 8.0, 8);
    for i in 0..9 {
        m.tube(Mat::Bronze, 0.0, 0.0, 0.16, 0.72 - i as f64 * 0.05, z + 1.0 + i as f64 * 0.6, z + 1.12 + i as f64 * 0.6, 20, 0.0, TAU);
    }
    m.lathe(Mat::Gold, 0.0, 0.0, &[(0.12, z + 6.8), (0.34, z + 7.4), (0.0, z + 8.4)], 12, 0.0, TAU, 1);
    z + 8.4
}

/// Rooms laid out in whole mats, with a veranda and sliding screens.
pub fn japanese_house(m: &mut Model) -> f64 {
    let k = 1.82;
    let z = 0.55;
    let h = 2.55;
    // Rooms in half-ken units: x, y, width, depth, name.
    let rooms = [
        (0.0, 0.0, 4.0, 4.0, "eight-mat room"), (4.0, 0.0, 3.0, 4.0, "six-mat room"),
        (7.0, 0.0, 3.0, 3.0, "four-and-a-half-mat room"), (0.0, 4.0, 4.0, 3.0, "six-mat room"),
        (4.0, 4.0, 3.0, 3.0, "kitchen"), (7.0, 3.0, 3.0, 4.0, "entrance hall"),
    ];
    let u = k / 2.0;
    let (w, d) = (10.0 * u, 7.0 * u);
    let (x0, y0) = (-w / 2.0, -d / 2.0);
    m.storeys.push(Storey { level: z, height: h + 0.4 });
    let mut ids = Vec::new();
    for r in rooms.iter() {
        let (a, b) = (x0 + r.0 * u, y0 + r.1 * u);
        let live = r.4 != "entrance hall" && r.4 != "kitchen";
        let id = m.space(r.4, a, b, a + r.2 * u, b + r.3 * u, h, 18.58, live);
        ids.push(id);
        m.el(Kind::Slab, "floor");
        m.cube(if live { Mat::Thatch } else { Mat::FloorWood }, a, b, z - 0.06, a + r.2 * u, b + r.3 * u, z);
        if live {
            // Black cloth edges between mats.
            m.el(Kind::Ornament, "mat edges");
            let mut y = 0.0;
            while y < r.3 - 0.01 {
                m.cube(Mat::DarkTimber, a, b + y * u - 0.02, z, a + r.2 * u, b + y * u + 0.02, z + 0.004);
                y += 1.0;
            }
            let mut x = 0.0;
            while x < r.2 - 0.01 {
                m.cube(Mat::DarkTimber, a + x * u - 0.02, b, z, a + x * u + 0.02, b + r.3 * u, z + 0.004);
                x += 2.0;
            }
        }
    }
    let shoji = |l: f64| row(l, max(1.0, (l / k + 0.4).floor()) as usize, 1.62, 0.0, 2.05, Top::Flat, Fill::Lattice);
    let mut inside = |m: &mut Model, a: V2, b: V2, i: usize, j: usize| {
        let l = dist2(a, b);
        m.wall(Kind::Partition, Mat::Plaster, a, b, z, h, 0.07, &shoji(l));
        m.check("door.clear", 0.88, 0.815, false);
        m.link(ids[i], ids[j], (a.x + b.x) / 2.0, (a.y + b.y) / 2.0, 0.88);
    };
    let q = |i: f64, j: f64| p2(x0 + i * u, y0 + j * u);
    inside(m, q(4.0, 0.0), q(4.0, 4.0), 0, 1);
    inside(m, q(7.0, 0.0), q(7.0, 3.0), 1, 2);
    inside(m, q(0.0, 4.0), q(4.0, 4.0), 0, 3);
    inside(m, q(4.0, 4.0), q(7.0, 4.0), 1, 4);
    inside(m, q(4.0, 4.0), q(4.0, 7.0), 3, 4);
    inside(m, q(7.0, 3.0), q(10.0, 3.0), 2, 5);
    inside(m, q(7.0, 4.0), q(7.0, 7.0), 4, 5);
    m.link(ids[1], ids[5], x0 + 7.0 * u, y0 + 3.5 * u, 0.88);
    room(m, Mat::Plaster, [x0, y0, -x0, -y0], z, h, 0.15, [&shoji(w), &shoji(d), &shoji(w), &shoji(d)]);
    for i in 0..4 {
        m.spaces[ids[i]].glazing = 1.62 * 2.05 * 2.0;
    }
    m.link(ids[5], OUTSIDE, x0 + 8.5 * u, -y0, 1.62);
    m.link(ids[0], OUTSIDE, x0 + 2.0 * u, y0, 1.62);
    let v = 1.25;
    m.el(Kind::Slab, "veranda");
    m.cube(Mat::Timber, x0 - v, y0 - v, z - 0.14, -x0 + v, y0, z - 0.04);
    m.cube(Mat::Timber, x0 - v, y0, z - 0.14, x0, -y0 + v, z - 0.04);
    m.cube(Mat::Timber, -x0, y0, z - 0.14, -x0 + v, -y0 + v, z - 0.04);
    m.cube(Mat::Timber, x0, -y0, z - 0.14, -x0, -y0 + v, z - 0.04);
    for i in 0..6 {
        for j in 0..5 {
            if i == 0 || i == 5 || j == 0 || j == 4 {
                m.el(Kind::Column, "post");
                let (x, y) = (lerp(x0 - v + 0.1, -x0 + v - 0.1, i as f64 / 5.0), lerp(y0 - v + 0.1, -y0 + v - 0.1, j as f64 / 4.0));
                m.cube(Mat::Stone, x - 0.18, y - 0.18, 0.0, x + 0.18, y + 0.18, 0.2);
                m.bar(Mat::Timber, p3(x, y, 0.2), p3(x, y, z + h), 0.13, 0.13);
            }
        }
    }
    let top = m.song_roof(Mat::Slate, x0 - 2.3, y0 - 2.3, -x0 + 2.3, -y0 + 2.3, z + h + 0.1, 0.27, 0.25, 0.0);
    m.el(Kind::Ornament, "garden");
    for i in 0..9 {
        let y = y0 - 3.0 - i as f64 * 0.95;
        m.drum(Mat::Granite, 1.2 + 0.5 * sin(i as f64 * 1.3), y, 0.36, 0.0, 0.08, 9);
    }
    m.lathe(Mat::Granite, -4.6, y0 - 5.0, &[(0.4, 0.0), (0.15, 0.3), (0.15, 1.0), (0.42, 1.1), (0.3, 1.2), (0.3, 1.6), (0.7, 1.7), (0.0, 2.1)], 6, 0.0, TAU, 0);
    top
}

/// A round house: wall, roof slope and material make it a yurt, a trullo,
/// a rondavel, an igloo or a tent.
pub fn round_house(m: &mut Model, sort: u8, x: f64, y: f64, r: f64, turn: f64) -> f64 {
    let gap = 0.5 / r;
    let (a0, a1) = (turn + gap, turn + TAU - gap);
    let (dx, dy) = (cos(turn), sin(turn));
    let seg = if m.lod > 0 { 18 } else { 40 };
    match sort {
        // Yurt.
        0 => {
            let h = 1.7;
            m.el(Kind::Wall, "felt wall");
            m.tube(Mat::Felt, x, y, r - 0.08, r, 0.0, h, seg, a0, a1);
            m.el(Kind::Ornament, "girths");
            for z in [0.5, 1.1, 1.6] {
                m.tube(Mat::RedPaint, x, y, r, r + 0.025, z, z + 0.07, seg, a0, a1);
            }
            m.el(Kind::Roof, "felt roof");
            m.lathe(Mat::Felt, x, y, &[(r + 0.12, h - 0.12), (r + 0.06, h + 0.05), (r * 0.55, h + r * 0.34), (0.75, h + r * 0.52)], seg, 0.0, TAU, 1);
            m.el(Kind::Ornament, "crown");
            m.tube(Mat::RedPaint, x, y, 0.66, 0.78, h + r * 0.5, h + r * 0.55, 24, 0.0, TAU);
            for i in 0..4 {
                let a = i as f64 * PI / 4.0;
                let z = h + r * 0.55;
                m.bar(Mat::RedPaint, p3(x - 0.7 * cos(a), y - 0.7 * sin(a), z), p3(x + 0.7 * cos(a), y + 0.7 * sin(a), z), 0.05, 0.05);
            }
            if m.lod == 0 {
                m.el(Kind::Beam, "roof poles");
                for i in 0..48 {
                    let a = i as f64 / 48.0 * TAU;
                    m.bar(Mat::RedPaint, p3(x + (r - 0.12) * cos(a), y + (r - 0.12) * sin(a), h - 0.05), p3(x + 0.7 * cos(a), y + 0.7 * sin(a), h + r * 0.48), 0.04, 0.04);
                }
                m.el(Kind::Partition, "lattice");
                for i in 0..60 {
                    let a = a0 + (a1 - a0) * i as f64 / 60.0;
                    for s in [-0.22, 0.22] {
                        m.bar(Mat::Timber, p3(x + (r - 0.12) * cos(a), y + (r - 0.12) * sin(a), 0.0), p3(x + (r - 0.12) * cos(a + s), y + (r - 0.12) * sin(a + s), h), 0.03, 0.02);
                    }
                }
                m.el(Kind::Furniture, "stove");
                m.drum(Mat::Steel, x, y, 0.3, 0.1, 0.7, 12);
                m.drum(Mat::Steel, x, y, 0.07, 0.7, h + r * 0.52 + 0.9, 8);
            }
            hut_door(m, x + dx * r, y + dy * r, turn, 0.95, 1.6, Mat::RedPaint);
            h + r * 0.55
        }
        // Trullo.
        1 => {
            let h = 2.4;
            m.el(Kind::Wall, "drystone wall");
            m.tube(Mat::Whitewash, x, y, r - 0.6, r, 0.0, h, seg, a0, a1);
            m.el(Kind::Roof, "corbelled cone");
            let n = 16;
            let hh = r * 1.35;
            let mut prof = Vec::new();
            for i in 0..n {
                let t = i as f64 / n as f64;
                let q = (r + 0.15) * (1.0 - t) * (1.0 + 0.16 * t) + 0.12;
                prof.push((q, h + hh * t));
                prof.push((q, h + hh * (t + 1.0 / n as f64)));
            }
            m.lathe(Mat::Slate, x, y, &prof, seg, 0.0, TAU, 2);
            m.el(Kind::Ornament, "pinnacle");
            m.lathe(Mat::Whitewash, x, y, &[(0.3, h + hh), (0.16, h + hh + 0.3), (0.26, h + hh + 0.55), (0.0, h + hh + 0.8)], 12, 0.0, TAU, 1);
            hut_door(m, x + dx * (r - 0.2), y + dy * (r - 0.2), turn, 0.95, 2.0, Mat::DoorWood);
            h + hh + 0.8
        }
        // Rondavel.
        2 => {
            let h = 2.1;
            m.el(Kind::Wall, "earth wall");
            m.tube(Mat::Mudbrick, x, y, r - 0.28, r, 0.0, h, seg, a0, a1);
            m.el(Kind::Ornament, "painted band");
            m.tube(Mat::RedPaint, x, y, r, r + 0.02, 0.15, 0.55, seg, a0, a1);
            m.el(Kind::Roof, "thatched cone");
            m.roof_rule(Mat::Thatch, 1.05);
            let e = r + 0.7;
            let zt = h - 0.55 + e * 1.05;
            m.lathe(Mat::Thatch, x, y, &[(e - 0.1, h - 0.75), (e, h - 0.55), (e * 0.5, h - 0.55 + e * 0.52), (0.1, zt)], seg, 0.0, TAU, 2);
            m.lathe(Mat::Thatch, x, y, &[(0.4, zt - 0.4), (0.3, zt + 0.1), (0.0, zt + 0.5)], 10, 0.0, TAU, 2);
            for i in 0..12 {
                let a = i as f64 / 12.0 * TAU;
                m.bar(Mat::DarkTimber, p3(x + (e - 0.3) * cos(a), y + (e - 0.3) * sin(a), 0.0), p3(x + (e - 0.3) * cos(a), y + (e - 0.3) * sin(a), h - 0.4), 0.09, 0.09);
            }
            hut_door(m, x + dx * (r - 0.12), y + dy * (r - 0.12), turn, 0.9, 1.8, Mat::DarkTimber);
            zt + 0.5
        }
        // Igloo, as a spiral of snow blocks.
        3 => {
            let courses = 9;
            m.el(Kind::Vault, "snow blocks");
            for i in 0..courses {
                let (e0, e1) = (i as f64 / courses as f64 * PI / 2.0, (i + 1) as f64 / courses as f64 * PI / 2.0);
                let n = max(5.0, (TAU * r * cos(e0) / 0.9).floor()) as usize;
                for j in 0..n {
                    let shift = i as f64 * 0.37;
                    let (b0, b1) = ((j as f64 + shift + 0.03) / n as f64 * TAU, (j as f64 + shift + 0.97) / n as f64 * TAU);
                    let mid = (b0 + b1) / 2.0;
                    let near = cos(mid - turn);
                    if i < 2 && near > cos(0.62 / r) {
                        continue;
                    }
                    let at = |q: f64, b: f64, e: f64| p3(x + q * cos(e) * cos(b), y + q * cos(e) * sin(b), q * sin(e));
                    let (p, q) = (r - 0.25, r);
                    m.hexa(Mat::Snow, [
                        at(q, b0, e0), at(q, b1, e0), at(p, b1, e0), at(p, b0, e0),
                        at(q, b0, e1 - 0.012), at(q, b1, e1 - 0.012), at(p, b1, e1 - 0.012), at(p, b0, e1 - 0.012),
                    ]);
                }
            }
            m.el(Kind::Vault, "entrance tunnel");
            for i in 0..4 {
                let u = r - 0.1 + i as f64 * 0.62;
                for j in 0..7 {
                    let (a, b) = (j as f64 / 7.0 * PI, (j + 1) as f64 / 7.0 * PI - 0.02);
                    let at = |q: f64, a: f64, u: f64| p3(x + dx * u - dy * q * cos(a), y + dy * u + dx * q * cos(a), q * 1.25 * sin(a));
                    m.hexa(Mat::Snow, [
                        at(0.85, a, u), at(0.85, a, u + 0.6), at(0.62, a, u + 0.6), at(0.62, a, u),
                        at(0.85, b, u), at(0.85, b, u + 0.6), at(0.62, b, u + 0.6), at(0.62, b, u),
                    ]);
                }
            }
            r
        }
        // Tipi.
        _ => {
            let h = r * 2.1;
            m.el(Kind::Roof, "hide cover");
            m.lathe(Mat::Felt, x, y, &[(r, 0.05), (r * 0.12, h * 0.9)], 16, a0, a1, 0);
            m.lathe(Mat::RedPaint, x, y, &[(r * 1.01, 0.05), (r * 0.9, h * 0.11)], 16, a0, a1, 0);
            m.el(Kind::Beam, "poles");
            for i in 0..14 {
                let a = i as f64 / 14.0 * TAU;
                m.bar(Mat::Timber, p3(x + r * 0.98 * cos(a), y + r * 0.98 * sin(a), 0.0), p3(x - r * 0.2 * cos(a), y - r * 0.2 * sin(a), h * 1.18), 0.07, 0.07);
            }
            h * 1.18
        }
    }
}

fn hut_door(m: &mut Model, x: f64, y: f64, turn: f64, w: f64, h: f64, mat: Mat) {
    m.el(Kind::Door, "door");
    let (tx, ty) = (-sin(turn), cos(turn));
    let l = along(p2(x - tx * w / 2.0, y - ty * w / 2.0), p2(x + tx * w / 2.0, y + ty * w / 2.0));
    m.block(mat, &l, 0.0, w, -0.05, 0.05, 0.0, h);
    m.block(Mat::Timber, &l, -0.1, 0.0, -0.2, 0.14, 0.0, h + 0.1);
    m.block(Mat::Timber, &l, w, w + 0.1, -0.2, 0.14, 0.0, h + 0.1);
    m.block(Mat::Timber, &l, -0.1, w + 0.1, -0.2, 0.14, h, h + 0.12);
}

/// A house on posts with a steep thatched roof.
pub fn stilt_house(m: &mut Model, over_water: bool) -> f64 {
    let (w, d, z, h) = (9.0, 6.4, 2.4, 2.5);
    if over_water {
        m.el(Kind::Terrain, "water");
        m.drum(Mat::Water, 0.0, 0.0, 26.0, -0.4, 0.04, 40);
    }
    for i in 0..5 {
        for j in 0..4 {
            m.el(Kind::Column, "stilt");
            let (x, y) = (lerp(-w / 2.0 - 1.4, w / 2.0 + 1.4, i as f64 / 4.0), lerp(-d / 2.0 - 1.4, d / 2.0 + 0.2, j as f64 / 3.0));
            m.drum(Mat::DarkTimber, x, y, 0.13, -0.6, z + if j == 0 { h } else { 0.0 }, 8);
        }
    }
    m.el(Kind::Slab, "deck");
    let n = 44;
    for i in 0..n {
        let x = lerp(-w / 2.0 - 1.6, w / 2.0 + 1.6, i as f64 / n as f64);
        m.cube(Mat::Timber, x, -d / 2.0 - 1.6, z - 0.08, x + (w + 3.2) / n as f64 - 0.02, d / 2.0 + 0.4, z);
    }
    let win = row(w, 4, 1.1, 0.8, 1.9, Top::Flat, Fill::Lattice);
    let mut front = win.clone();
    front[1] = Open { sill: 0.0, w: 1.0, head: 2.05, fill: Fill::Door, ..win[1] };
    let side = row(d, 2, 1.1, 0.8, 1.9, Top::Flat, Fill::Lattice);
    room(m, Mat::Timber, [-w / 2.0, -d / 2.0, w / 2.0, d / 2.0], z, h, 0.12, [&front, &side, &win, &side]);
    m.rail(Mat::Timber, p2(-w / 2.0 - 1.5, -d / 2.0 - 1.5), p2(w / 2.0 - 1.0, -d / 2.0 - 1.5), z, 1.07, 0.3);
    let top = m.gable(Mat::Thatch, Mat::Timber, -w / 2.0, -d / 2.0 - 1.0, w / 2.0, d / 2.0 + 0.6, z + h, 1.3, 0.8, 0.35);
    m.el(Kind::Ornament, "gable horns");
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 + 0.6);
        for q in [-1.0, 1.0] {
            m.bar(Mat::DarkTimber, p3(x, -0.2 - q * 0.5, top - 0.6), p3(x + s * 0.4, -0.2 + q * 0.9, top + 1.4), 0.08, 0.16);
        }
    }
    m.steps(Mat::Timber, w / 2.0 - 0.8, w / 2.0 + 0.6, -d / 2.0 - 1.5, 0.0, z, 0.28, 14);
    top + 1.4
}

pub fn longhouse(m: &mut Model) -> f64 {
    let (l, w) = (28.0, 6.6);
    let n = 22;
    let h = 1.9;
    // Bowed walls, and a ridge that rises in the middle.
    let half = |t: f64| w / 2.0 * (0.72 + 0.28 * sin(t * PI));
    let mut roof = Vec::new();
    m.el(Kind::Wall, "stave wall");
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        let (x0, x1) = (lerp(-l / 2.0, l / 2.0, t0), lerp(-l / 2.0, l / 2.0, t1));
        for s in [-1.0, 1.0] {
            if s < 0.0 && (i == 5 || i == 16) {
                m.bar(Mat::DoorWood, p3(x0, s * half(t0), 0.8), p3(x1, s * half(t1), 0.8), 0.1, 1.6);
                continue;
            }
            m.bar(Mat::DarkTimber, p3(x0, s * half(t0), h / 2.0), p3(x1, s * half(t1), h / 2.0), 0.2, h);
            m.bar(Mat::Timber, p3(x0, s * (half(t0) + 1.3), 0.0), p3(x0, s * (half(t0) + 0.05), h), 0.16, 0.16);
        }
    }
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let x = lerp(-l / 2.0 - 0.6, l / 2.0 + 0.6, t);
        let b = half(t) + 0.8;
        let r = h + 3.3 + 1.0 * sin(t * PI);
        let mut line = Vec::new();
        for (q, z) in [(-1.0, h - 0.5), (-0.62, h + (r - h) * 0.46), (-0.3, h + (r - h) * 0.78), (0.0, r), (0.3, h + (r - h) * 0.78), (0.62, h + (r - h) * 0.46), (1.0, h - 0.5)] {
            line.push(p3(x, q * b, z));
        }
        roof.push(line);
    }
    m.el(Kind::Roof, "turf roof");
    m.grid(Mat::Grass, &roof, false, 0);
    let mut low = Vec::new();
    for line in roof.iter() {
        let mut v = Vec::new();
        for p in line.iter() {
            v.push(p3(p.x, p.y, p.z - 0.22));
        }
        low.push(v);
    }
    m.grid(Mat::DarkTimber, &low, false, 0);
    for e in [0, n] {
        m.el(Kind::Wall, "end wall");
        let r = &roof[e];
        let x = r[0].x * 0.975;
        for i in 0..6 {
            m.quad(Mat::DarkTimber, p3(x, r[i].y * 0.96, 0.0), p3(x, r[i + 1].y * 0.96, 0.0), p3(x, r[i + 1].y * 0.96, r[i + 1].z - 0.1), p3(x, r[i].y * 0.96, r[i].z - 0.1));
        }
        m.el(Kind::Ornament, "dragon heads");
        let s = if e == 0 { -1.0 } else { 1.0 };
        for q in [-1.0, 1.0] {
            m.bar(Mat::Timber, p3(r[3].x, -q * 0.6, r[3].z - 0.7), p3(r[3].x + s * 0.5, q * 0.8, r[3].z + 1.3), 0.12, 0.26);
        }
    }
    for i in 0..9 {
        for s in [-1.0, 1.0] {
            m.el(Kind::Column, "post");
            m.drum(Mat::Timber, lerp(-l / 2.0 + 2.0, l / 2.0 - 2.0, i as f64 / 8.0), s * 1.35, 0.15, 0.0, h + 2.0, 8);
        }
    }
    m.el(Kind::Furniture, "hearth");
    m.cube(Mat::Stone, -5.0, -0.5, 0.0, 5.0, 0.5, 0.25);
    h + 4.4
}

/// A courtyard house: rooms look in on an arcade and a pool.
pub fn riad(m: &mut Model) -> f64 {
    let (r, c) = (11.0, 5.2);
    let h = 3.9;
    // The stair stands in the west room and rises to the room above it, so
    // the floor of that room is laid round the well it comes up through.
    let well = [-10.6, -2.7, -9.3, 2.7];
    let mut upper: Option<usize> = None;
    for f in 0..2 {
        m.storey = f;
        let z = f as f64 * h;
        m.storeys.push(Storey { level: z, height: h });
        let few = row(r * 2.0, 5, 0.7, 2.0, 3.0, Top::Pointed, Fill::Lattice);
        let mut front = few.clone();
        if f == 0 {
            front[2] = Open { u: r, w: 1.6, sill: 0.0, head: 2.9, top: Top::Pointed, fill: Fill::Door };
        }
        room(m, Mat::Plaster, [-r, -r, r, r], z, h, 0.5, [&front, &few, &few, &few]);
        m.el(Kind::Slab, "floor");
        let q = c + 1.6;
        for b in [[-r, -r, r, -q], [-r, q, r, r], [-r, -q, -q, q], [q, -q, r, q]] {
            if f == 1 && b[0] == -r && b[1] == -q {
                // The west room, with the well of the stair left out of it.
                m.cube(Mat::FloorStone, b[0], b[1], z - 0.2, well[0], b[3], z);
                m.cube(Mat::FloorStone, well[2], b[1], z - 0.2, b[2], b[3], z);
                m.cube(Mat::FloorStone, well[0], b[1], z - 0.2, well[2], well[1], z);
                m.cube(Mat::FloorStone, well[0], well[3], z - 0.2, well[2], b[3], z);
                continue;
            }
            m.cube(Mat::FloorStone, b[0], b[1], z - 0.2, b[2], b[3], z);
        }
        if f == 0 && m.lod == 0 {
            m.home_stair(well[0] + 0.05, well[1] + 0.1, z, h, well[2] - well[0] - 0.1);
        }
        let gal = m.space("arcade", -q, -q, q, -c, h - 0.3, 18.58, false);
        let gb = m.space("arcade", -q, c, q, q, h - 0.3, 18.58, false);
        // The arcade runs right round the court. The near and far sides are
        // joined by the strips east and west of it, not across the water, and
        // nothing stands where the four strips meet, so the plan records
        // those corners as open for their whole width.
        let gw = m.space("arcade", -q, -c, -c, c, h - 0.3, 18.58, false);
        let ge = m.space("arcade", c, -c, q, c, h - 0.3, 18.58, false);
        for (sd, g) in [(-1.0, gw), (1.0, ge)] {
            let x = sd * (q + c) / 2.0;
            m.link(gal, g, x, -c, q - c);
            m.link(g, gb, x, c, q - c);
            if m.lod == 0 {
                m.line(4, p2(sd * q, -c), p2(sd * c, -c), 0.0);
                m.line(4, p2(sd * q, c), p2(sd * c, c), 0.0);
            }
        }
        for (i, b) in [[-r, -r, r, -q], [-r, q, r, r], [-r, -q, -q, q], [q, -q, r, q]].iter().enumerate() {
            let name = if f == 1 { "bedroom" } else { ["entrance and salon", "reception hall", "kitchen", "library"][i] };
            let s = m.space(name, b[0], b[1], b[2], b[3], h - 0.3, 18.58, f == 1 || i != 2);
            m.spaces[s].glazing = 1.7 * 2.6 * 3.0;
            // Each room opens on to the strip of the arcade in front of it,
            // through the middle arch of the wall between them, which is the
            // one that is left open.
            let g = [gal, gb, gw, ge][i];
            let at = [(0.0, -q), (0.0, q), (-q, 0.0), (q, 0.0)][i];
            m.link(s, g, at.0, at.1, 1.7);
            m.check("door.clear", 1.6, 0.815, false);
            if i == 2 {
                // The stair in this room is the way up from the storey below.
                if let Some(low) = upper {
                    m.link(low, s, (well[0] + well[2]) / 2.0, well[3], 1.0);
                }
                upper = Some(s);
            }
            if f == 0 && i == 0 {
                m.link(s, OUTSIDE, 0.0, -r, 1.6);
            }
            if f == 1 && i == 2 {
                // The stair down is reached from the west rooms.
                m.spaces[gal].exit = true;
            }
        }
        // The walls between the long rooms and the side rooms.
        for s in [-1.0, 1.0] {
            for e in [-1.0, 1.0] {
                m.wall(Kind::Wall, Mat::Plaster, p2(s * q, e * q), p2(s * r, e * q), z, h, 0.35, &[]);
            }
        }
        for k in 0..4 {
            let old = quarter(m, 0.0, 0.0, k);
            // Turned, this side's outside faces the court.
            let l = 2.0 * q;
            let mut o = row(l, 3, 1.7, 0.0, 2.9, Top::Pointed, Fill::Lattice);
            o[1].fill = Fill::Void;
            m.wall(Kind::Wall, Mat::Plaster, p2(q, -q), p2(-q, -q), z, h, 0.35, &o);
            let l = 2.0 * c;
            m.wall(Kind::Wall, Mat::Whitewash, p2(c, -c), p2(-c, -c), z, h, 0.3, &row(l, 5, l / 5.0 * 0.82, 0.0, 3.1, Top::Ogee, Fill::Void));
            m.el(Kind::Ornament, "tile dado");
            let ln = along(p2(q, -q), p2(-q, -q));
            m.block(Mat::GlazedTile, &ln, 0.0, l, 0.18, 0.2, z, z + 0.02);
            m.el(Kind::Slab, "gallery");
            m.cube(Mat::Timber, -q, -q, z + h - 0.3, q, -c, z + h - 0.12);
            if f == 1 {
                m.rail(Mat::DarkTimber, p2(-c, -c + 0.05), p2(c, -c + 0.05), z, 1.07, 0.16);
                m.el(Kind::Roof, "eaves");
                m.hexa(Mat::GlazedTile, [
                    p3(-c, -c, z + h - 0.1), p3(c, -c, z + h - 0.1), p3(c - 0.8, -c + 0.8, z + h - 0.5), p3(-c + 0.8, -c + 0.8, z + h - 0.5),
                    p3(-c, -c, z + h + 0.1), p3(c, -c, z + h + 0.1), p3(c - 0.8, -c + 0.8, z + h - 0.35), p3(-c + 0.8, -c + 0.8, z + h - 0.35),
                ]);
            }
            m.frame = old;
        }
    }
    m.el(Kind::Roof, "terraces");
    let z = 2.0 * h;
    for b in [[-r, -r, r, -c], [-r, c, r, r], [-r, -c, -c, c], [c, -c, r, c]] {
        m.cube(Mat::Plaster, b[0], b[1], z, b[2], b[3], z + 0.25);
    }
    let q = [p2(-r, -r), p2(r, -r), p2(r, r), p2(-r, r)];
    for i in 0..4 {
        crate::historic::merlons(m, Mat::Plaster, q[i], q[(i + 1) % 4], z + 0.25, 0.25, 0.3);
    }
    m.storey = 0;
    m.el(Kind::Slab, "court");
    m.cube(Mat::Marble, -c, -c, -0.2, c, c, 0.0);
    m.cube(Mat::GlazedTile, -1.9, -1.9, 0.0, 1.9, 1.9, 0.3);
    m.cube(Mat::Water, -1.6, -1.6, 0.3, 1.6, 1.6, 0.31);
    m.lathe(Mat::Marble, 0.0, 0.0, &[(0.3, 0.3), (0.14, 0.7), (0.8, 1.1), (0.0, 1.0)], 16, 0.0, TAU, 1);
    let mut rng = Rng::new(5);
    for (x, y) in [(-3.8, -3.8), (3.8, -3.8), (3.8, 3.8), (-3.8, 3.8)] {
        m.tree(x, y, 0.0, 4.2, 0, &mut rng);
    }
    z + 2.2
}

pub fn windmill(m: &mut Model) -> f64 {
    let h = 13.0;
    m.el(Kind::Wall, "mill body");
    m.lathe(Mat::Brick, 0.0, 0.0, &[(4.6, 0.0), (4.3, 4.0)], 8, 0.0, TAU, 0);
    m.lathe(Mat::Thatch, 0.0, 0.0, &[(4.7, 3.9), (3.4, 8.0), (2.5, h)], 8, 0.0, TAU, 0);
    m.el(Kind::Slab, "stage");
    m.tube(Mat::Timber, 0.0, 0.0, 4.2, 6.4, 3.9, 4.05, 24, 0.0, TAU);
    for i in 0..24 {
        let a = i as f64 / 24.0 * TAU;
        m.bar(Mat::Whitewash, p3(6.3 * cos(a), 6.3 * sin(a), 4.05), p3(6.3 * cos(a), 6.3 * sin(a), 5.12), 0.07, 0.07);
        if i % 2 == 0 {
            m.bar(Mat::DarkTimber, p3(4.5 * cos(a), 4.5 * sin(a), 2.0), p3(6.1 * cos(a), 6.1 * sin(a), 3.9), 0.12, 0.16);
        }
    }
    m.tube(Mat::Whitewash, 0.0, 0.0, 6.25, 6.35, 5.05, 5.14, 24, 0.0, TAU);
    m.el(Kind::Roof, "cap");
    let mut prof = Vec::new();
    for i in 0..8 {
        let e = i as f64 / 7.0 * PI / 2.0;
        prof.push((2.75 * cos(e), h + 2.6 * sin(e)));
    }
    m.lathe(Mat::Thatch, 0.0, 0.0, &prof, 16, 0.0, TAU, 1);
    let hub = p3(0.0, -3.6, h + 1.0);
    m.el(Kind::Ornament, "sails");
    m.bar(Mat::DarkTimber, p3(0.0, 0.0, h + 1.1), hub, 0.5, 0.5);
    for k in 0..4 {
        let a = 0.42 + k as f64 * PI / 2.0;
        let at = |u: f64, v: f64| p3(hub.x + u * cos(a) - v * sin(a), hub.y - 0.1 + v * 0.12, hub.z + u * sin(a) + v * cos(a));
        m.bar(Mat::DarkTimber, at(0.0, 0.0), at(11.0, 0.0), 0.24, 0.24);
        for v in [0.9, 1.9] {
            m.bar(Mat::Timber, at(1.8, v), at(10.8, v), 0.06, 0.06);
        }
        for i in 0..14 {
            let u = 1.8 + i as f64 * 0.69;
            m.bar(Mat::Timber, at(u, -0.3), at(u, 1.9), 0.05, 0.05);
        }
        m.quad(Mat::Fabric, at(2.0, 0.1), at(10.6, 0.1), at(10.6, 1.85), at(2.0, 1.85));
    }
    hut_door(m, 0.0, -4.3, -PI / 2.0, 1.3, 2.3, Mat::DoorWood);
    for i in 0..6 {
        let a = i as f64 / 6.0 * TAU + 0.4;
        m.el(Kind::Window, "window");
        let q = if i % 2 == 0 { 3.75 } else { 3.05 };
        let z = if i % 2 == 0 { 6.5 } else { 9.8 };
        m.bar(Mat::Whitewash, p3(q * cos(a), q * sin(a), z), p3(q * cos(a), q * sin(a), z + 1.1), 0.7, 0.7);
    }
    h + 11.0
}

pub fn lighthouse(m: &mut Model) -> f64 {
    m.el(Kind::Terrain, "rock");
    let mut g = Vec::new();
    for i in 0..7 {
        let t = i as f64 / 6.0;
        let mut line = Vec::new();
        for k in 0..25 {
            let a = (k % 24) as f64 / 24.0 * TAU;
            let q = lerp(17.0, 7.0, t) * (0.8 + 0.4 * noise(cos(a) * 3.0 + 9.0, sin(a) * 3.0 + t * 4.0, 3));
            line.push(p3(q * cos(a), q * sin(a), -1.0 + 5.0 * t));
        }
        g.push(line);
    }
    m.grid(Mat::Granite, &g, true, 0);
    m.drum(Mat::Granite, 0.0, 0.0, 8.0, 3.0, 4.05, 24);
    m.el(Kind::Terrain, "sea");
    m.drum(Mat::Water, 0.0, 0.0, 70.0, -0.8, 0.03, 48);
    let (b, h) = (4.0, 30.0);
    let n = 6;
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        let q = |t: f64| 4.3 - 1.9 * t + 0.5 * (1.0 - t) * (1.0 - t) * (1.0 - t);
        m.el(Kind::Wall, "tower");
        m.lathe(if i % 2 == 0 { Mat::Whitewash } else { Mat::RedPaint }, 0.0, 0.0, &[(q(t0), b + h * t0), (q((t0 + t1) / 2.0), b + h * (t0 + t1) / 2.0), (q(t1), b + h * t1)], 32, 0.0, TAU, 1);
    }
    let z = b + h;
    m.el(Kind::Slab, "gallery");
    m.lathe(Mat::Steel, 0.0, 0.0, &[(2.4, z - 0.6), (3.7, z), (3.7, z + 0.15), (0.0, z + 0.15)], 32, 0.0, TAU, 2);
    m.el(Kind::Railing, "guard");
    m.check("guard.height", 1.07, 1.067, false);
    m.tube(Mat::Steel, 0.0, 0.0, 3.55, 3.62, z + 1.15, z + 1.22, 32, 0.0, TAU);
    for i in 0..24 {
        let a = i as f64 / 24.0 * TAU;
        m.bar(Mat::Steel, p3(3.58 * cos(a), 3.58 * sin(a), z + 0.15), p3(3.58 * cos(a), 3.58 * sin(a), z + 1.2), 0.04, 0.04);
    }
    m.el(Kind::Window, "lantern");
    m.lathe(Mat::Glass, 0.0, 0.0, &[(1.9, z + 0.8), (1.9, z + 3.4)], 12, 0.0, TAU, 0);
    m.lathe(Mat::Gold, 0.0, 0.0, &[(0.3, z + 0.8), (0.85, z + 1.6), (0.85, z + 2.4), (0.3, z + 3.2)], 16, 0.0, TAU, 1);
    m.lathe(Mat::Steel, 0.0, 0.0, &[(1.95, z + 0.15), (1.95, z + 0.8)], 12, 0.0, TAU, 0);
    m.el(Kind::Roof, "lantern roof");
    m.lathe(Mat::RedPaint, 0.0, 0.0, &[(2.2, z + 3.4), (1.2, z + 4.5), (0.2, z + 5.1), (0.3, z + 5.4), (0.0, z + 6.6)], 24, 0.0, TAU, 2);
    hut_door(m, 0.0, -4.7, -PI / 2.0, 1.1, 2.2, Mat::DoorWood);
    z + 6.6
}

/// A Norwegian church of upright timbers, with roofs in tiers.
pub fn stave_church(m: &mut Model) -> f64 {
    let mat = Mat::DarkTimber;
    m.el(Kind::Footing, "stone sill");
    m.cube(Mat::Stone, -7.0, -10.0, -0.2, 7.0, 11.0, 0.4);
    let mut top = 0.0;
    // Half width, half length, base, wall height, slope.
    for (i, t) in [(6.0, 9.0, 0.4, 2.4, 0.9), (4.4, 7.2, 4.0, 2.6, 0.9), (2.9, 5.7, 8.0, 2.6, 1.7)].iter().enumerate() {
        let (hw, hl, z, h, s) = *t;
        let few = row(hl * 2.0, 5, 0.5, h * 0.4, h * 0.8, Top::Round, Fill::Void);
        let one = [Open { u: hw, w: 1.3, sill: 0.0, head: 2.1, top: Top::Round, fill: Fill::Door }];
        room(m, mat, [-hw, -hl, hw, hl], z, h, 0.22, [if i == 0 { &one } else { &[] }, &few, &[], &few]);
        let old = quarter(m, 0.0, 0.0, 1);
        top = m.gable(mat, mat, -hl, -hw, hl, hw, z + h, s, 0.6, 0.16);
        m.el(Kind::Ornament, "shingle courses");
        for k in 0..7 {
            for q in [-1.0, 1.0] {
                let u = k as f64 / 7.0;
                let y = q * lerp(hw + 0.6, 0.0, u);
                let zz = z + h - 0.6 * s + (hw + 0.6) * s * u + 0.2;
                m.bar(mat, p3(-hl - 0.4, y, zz), p3(hl + 0.4, y, zz), 0.12, 0.08);
            }
        }
        m.el(Kind::Ornament, "dragon heads");
        for q in [-1.0, 1.0] {
            let a = p3(q * (hl + 0.3), 0.0, top + 0.1);
            let b = add(a, p3(q * 0.9, 0.0, 1.0));
            m.bar(mat, a, b, 0.14, 0.3);
            m.bar(mat, b, add(b, p3(q * 0.7, 0.0, 0.1)), 0.14, 0.24);
        }
        m.frame = old;
    }
    let z = top - 1.6;
    m.el(Kind::Ornament, "turret");
    for (r, a, b) in [(1.1, 0.0, 2.6), (0.75, 3.6, 5.4)] {
        m.cube(mat, -r, -r, z + a, r, r, z + b);
        m.lathe(mat, 0.0, 0.0, &[(r * 1.9, z + b), (r * 0.5, z + b + 1.9 * r + 0.3)], 4, PI / 4.0, TAU + PI / 4.0, 0);
    }
    m.lathe(mat, 0.0, 0.0, &[(0.5, z + 6.8), (0.0, z + 11.0)], 4, PI / 4.0, TAU + PI / 4.0, 0);
    m.el(Kind::Wall, "apse");
    m.lathe(mat, 0.0, 9.0, &[(2.4, 0.4), (2.4, 3.2)], 14, 0.0, PI, 0);
    m.lathe(mat, 0.0, 9.0, &[(3.0, 3.0), (0.9, 5.2), (0.9, 6.0), (1.3, 6.0), (0.0, 8.8)], 14, 0.0, PI, 0);
    z + 11.0
}

pub fn barn(m: &mut Model, w: f64, l: f64) -> f64 {
    let h = 3.6;
    let big = [Open { u: l / 2.0, w: 3.2, sill: 0.0, head: 3.2, top: Top::Flat, fill: Fill::Door }];
    room(m, Mat::RedPaint, [-l / 2.0, -w / 2.0, l / 2.0, w / 2.0], 0.0, h, 0.2, [&big, &[], &[], &[]]);
    m.gable(Mat::Slate, Mat::RedPaint, -l / 2.0, -w / 2.0, l / 2.0, w / 2.0, h, 0.9, 0.5, 0.16)
}
