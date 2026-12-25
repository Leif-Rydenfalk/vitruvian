//! Draws the house that plain.rs decided.
//!
//! Nothing here chooses anything. Every size comes from the Works: the wall
//! is the layers it was given, the window sits where the opening was put and
//! as deep in the reveal as it was recorded, the rafter is the rafter that
//! was sized, the stair has exactly the risers that were counted. If the
//! drawing and the record ever disagree, the rule cut.stair.records and its
//! neighbours catch it, because they measure the record that this file obeys.

use crate::math::*;
use crate::model::*;
use crate::works::*;

/// What a layer is drawn in.
fn mat_of(s: Stuff) -> Mat {
    match s {
        Stuff::Brick => Mat::Brick,
        Stuff::Block => Mat::Concrete,
        Stuff::Stone => Mat::Stone,
        Stuff::Concrete => Mat::Concrete,
        Stuff::Timber => Mat::Timber,
        Stuff::Board => Mat::Timber,
        Stuff::Wool => Mat::Felt,
        Stuff::Foam => Mat::Felt,
        Stuff::Render => Mat::Whitewash,
        Stuff::Plaster => Mat::Partition,
        Stuff::Screed => Mat::FloorStone,
        Stuff::Felt => Mat::Felt,
        Stuff::Membrane => Mat::Felt,
        Stuff::Air => Mat::Felt,
        Stuff::ClayTile => Mat::ClayTile,
        Stuff::Slate => Mat::Slate,
        Stuff::Steel => Mat::Steel,
        Stuff::Glass => Mat::Glass,
        Stuff::Zinc => Mat::Steel,
        Stuff::Gravel => Mat::Paving,
        Stuff::Earth => Mat::Earth,
    }
}

fn floor_mat(job: Job) -> Mat {
    match job {
        Job::Bath | Job::Wc | Job::Utility | Job::Plant => Mat::Tile,
        Job::Hall | Job::Corridor | Job::Landing => Mat::FloorStone,
        Job::Kitchen => Mat::Tile,
        Job::Garage => Mat::Concrete,
        _ => Mat::FloorWood,
    }
}

/// A box between two corners, in any order.
fn box_of(m: &mut Model, mat: Mat, a: V3, b: V3) {
    m.cube(mat, min(a.x, b.x), min(a.y, b.y), min(a.z, b.z), max(a.x, b.x), max(a.y, b.y), max(a.z, b.z));
}

/// Where a point of a wall is: `s` along it, `c` in from its weather face.
fn at(wall: &Wall, s: f64, c: f64) -> V2 {
    let d = wall.dir();
    let n = p2(d.y, -d.x);
    let t = wall.t();
    p2(wall.a.x + d.x * s + n.x * (t / 2.0 - c), wall.a.y + d.y * s + n.y * (t / 2.0 - c))
}

/// One band of one layer of a wall.
fn band(m: &mut Model, mat: Mat, wall: &Wall, s0: f64, s1: f64, c0: f64, c1: f64, z0: f64, z1: f64) {
    if s1 - s0 < 1e-4 || z1 - z0 < 1e-4 || c1 - c0 < 1e-5 {
        return;
    }
    let a = at(wall, s0, c0);
    let b = at(wall, s1, c1);
    box_of(m, mat, p3(a.x, a.y, z0), p3(b.x, b.y, z1));
}

/// A wall of one storey, with its layers and its openings.
fn wall_of(m: &mut Model, w: &Works, i: usize, z: f64) {
    let wall = &w.walls[i];
    let len = wall.len();
    let z1 = z + wall.high;
    // The openings along it, in order.
    let mut hs: Vec<usize> = w.holes_in(i);
    hs.sort_by(|a, b| w.holes[*a].s.partial_cmp(&w.holes[*b].s).unwrap_or(core::cmp::Ordering::Equal));
    let mut c = 0.0;
    for l in wall.make.layers.iter() {
        let mat = mat_of(l.stuff);
        let (c0, c1) = (c, c + l.t);
        c = c1;
        if l.stuff == Stuff::Air {
            continue;
        }
        // Full height between the openings.
        let mut s = 0.0;
        for h in hs.iter() {
            let hole = &w.holes[*h];
            let (a, b) = (hole.s - hole.w / 2.0, hole.s + hole.w / 2.0);
            band(m, mat, wall, s, a, c0, c1, z, z1);
            // Under the sill and over the head.
            band(m, mat, wall, a, b, c0, c1, z, z + hole.sill);
            band(m, mat, wall, a, b, c0, c1, z + hole.head + hole.lintel, z1);
            s = b;
        }
        band(m, mat, wall, s, len, c0, c1, z, z1);
    }
    // The lintel itself, over every opening, bearing each end.
    for h in hs.iter() {
        let hole = &w.holes[*h];
        if hole.lintel <= 0.0 {
            continue;
        }
        let mat = if wall.outer { Mat::Concrete } else { Mat::Timber };
        band(
            m,
            mat,
            wall,
            hole.s - hole.w / 2.0 - hole.bear,
            hole.s + hole.w / 2.0 + hole.bear,
            0.0,
            wall.t(),
            z + hole.head,
            z + hole.head + hole.lintel,
        );
    }
}

/// The window or door in an opening: frame, glass, sill and the board inside.
fn fill_hole(m: &mut Model, w: &Works, h: usize, z: f64) {
    let hole = &w.holes[h];
    let wall = &w.walls[hole.wall];
    let t = wall.t();
    let (a, b) = (hole.s - hole.w / 2.0, hole.s + hole.w / 2.0);
    let (z0, z1) = (z + hole.sill, z + hole.head);
    let r = if wall.outer { hole.reveal } else { 0.0 };
    if hole.glazed {
        m.el(Kind::Window, "window");
        // The frame, set back in the reveal.
        let f = 0.055;
        let leaf = hole.w * hole.frame / 2.0;
        // Sides, head and bottom rail.
        band(m, m_sash(m), wall, a, a + leaf, r, r + f, z0, z1);
        band(m, m_sash(m), wall, b - leaf, b, r, r + f, z0, z1);
        band(m, m_sash(m), wall, a, b, r, r + f, z1 - leaf, z1);
        band(m, m_sash(m), wall, a, b, r, r + f, z0, z0 + leaf);
        // A glazing bar down the middle of a wide light.
        if hole.w > 1.0 {
            let c = (a + b) / 2.0;
            band(m, m_sash(m), wall, c - 0.03, c + 0.03, r, r + f, z0, z1);
        }
        // The glass.
        band(m, Mat::Glass, wall, a + leaf, b - leaf, r + 0.02, r + 0.025, z0 + leaf, z1 - leaf);
        // The sill: it stands out of the face and falls away from the glass.
        if wall.outer {
            m.el(Kind::Ornament, "sill");
            band(m, Mat::Limestone, wall, a - 0.1, b + 0.1, -hole.sill_out, r + 0.06, z0 - 0.055, z0);
            // The board inside.
            band(m, Mat::Timber, wall, a - 0.06, b + 0.06, t - w.trim.board, t, z0 - 0.03, z0);
            // The head outside, so the opening is not a hole in a card.
            m.el(Kind::Ornament, "head");
            band(m, Mat::Limestone, wall, a - 0.1, b + 0.1, -0.02, 0.12, z1 + hole.lintel, z1 + hole.lintel + 0.09);
        }
    } else {
        m.el(Kind::Door, "door");
        let leaf = 0.045;
        // The frame.
        band(m, Mat::Timber, wall, a, a + 0.06, r, r + 0.09, z0, z1);
        band(m, Mat::Timber, wall, b - 0.06, b, r, r + 0.09, z0, z1);
        band(m, Mat::Timber, wall, a, b, r, r + 0.09, z1 - 0.06, z1);
        // The leaf, hung open a little so that one can see it is a door.
        band(m, Mat::DoorWood, wall, a + 0.06, b - 0.06, r + 0.02, r + 0.02 + leaf, z0, z1 - 0.06);
        // Panels, cut in as a thinner band.
        let (pa, pb) = (a + 0.17, b - 0.17);
        for k in 0..2 {
            let lo = z0 + 0.18 + (z1 - z0 - 0.5) * (k as f64) / 2.0;
            let hi = lo + (z1 - z0 - 0.5) / 2.0 - 0.12;
            band(m, Mat::DarkTimber, wall, pa, pb, r + 0.02 + leaf, r + 0.02 + leaf + 0.008, lo, hi);
        }
        // The handle.
        let hs = if hole.swing >= 0 { b - 0.14 } else { a + 0.14 };
        band(m, Mat::Bronze, wall, hs - 0.02, hs + 0.02, r + 0.02 + leaf, r + 0.09 + leaf, z + w.trim.handle - 0.02, z + w.trim.handle + 0.02);
        // The trim round it.
        if !wall.outer {
            let tr = w.trim.architrave;
            for c in [0.0, wall.t() - 0.012] {
                band(m, Mat::Timber, wall, a - tr, a, c, c + 0.012, z0, z1 + tr);
                band(m, Mat::Timber, wall, b, b + tr, c, c + 0.012, z0, z1 + tr);
                band(m, Mat::Timber, wall, a - tr, b + tr, c, c + 0.012, z1, z1 + tr);
            }
        } else {
            m.el(Kind::Ornament, "threshold");
            band(m, Mat::Limestone, wall, a - 0.08, b + 0.08, -0.05, wall.t(), z0 - 0.04, z0);
        }
    }
}

fn m_sash(m: &Model) -> Mat {
    m.sash
}

/// The floor of one storey: its joists, its deck and the ceiling under it.
fn deck(m: &mut Model, w: &Works, s: usize) {
    let l = &w.levels[s];
    let z = l.z;
    let sh = w.shell;
    m.el(Kind::Slab, "floor");
    if s == 0 {
        // The ground floor: hardcore, insulation, slab and screed.
        let mut c = -w.base.make.t();
        for layer in w.base.make.layers.iter() {
            let mat = mat_of(layer.stuff);
            m.cube(mat, sh[0] - 0.1, sh[1] - 0.1, z + c, sh[2] + 0.1, sh[3] + 0.1, z + c + layer.t);
            c += layer.t;
        }
        return;
    }
    // An upper floor: joists spanning the short way of each rank, between the
    // outside wall and the spine, with boards over and a ceiling under.
    let spine = spine_y(w);
    let runs = [(sh[1], spine), (spine, sh[3])];
    for (y0, y1) in runs.iter() {
        let mut x = sh[0] + l.gap / 2.0;
        while x < sh[2] {
            m.bar(Mat::Timber, p3(x, *y0, z - 0.02 - l.joist / 2.0), p3(x, *y1, z - 0.02 - l.joist / 2.0), 0.047, l.joist);
            x += l.gap;
        }
    }
    // The boards and the ceiling, with the stairwell left open.
    let well = w.stair.r;
    let strips = [
        [sh[0], sh[1], sh[2], well[1]],
        [sh[0], well[3], sh[2], sh[3]],
        [sh[0], well[1], well[0], well[3]],
        [well[2], well[1], sh[2], well[3]],
    ];
    for r in strips.iter() {
        if r[2] - r[0] < 0.02 || r[3] - r[1] < 0.02 {
            continue;
        }
        m.cube(Mat::FloorWood, r[0], r[1], z - 0.022, r[2], r[3], z);
        m.cube(Mat::Ceiling, r[0], r[1], z - 0.022 - l.joist - 0.015, r[2], r[3], z - 0.022 - l.joist);
    }
}

fn spine_y(w: &Works) -> f64 {
    for wall in w.walls.iter() {
        if wall.outer || wall.storey != 0 {
            continue;
        }
        let d = wall.dir();
        if (if d.x < 0.0 { -d.x } else { d.x }) > 0.5 {
            return wall.a.y;
        }
    }
    (w.shell[1] + w.shell[3]) / 2.0
}

/// The footings and the ground under them.
fn footings(m: &mut Model, w: &Works) {
    m.el(Kind::Footing, "footing");
    let z = -w.site.plinth;
    for wall in w.walls.iter() {
        if wall.storey != 0 || !wall.bears {
            continue;
        }
        let d = wall.dir();
        let n = p2(d.y, -d.x);
        let half = w.base.wide / 2.0;
        let a = p2(wall.a.x - n.x * half, wall.a.y - n.y * half);
        let b = p2(wall.b.x + n.x * half, wall.b.y + n.y * half);
        box_of(m, Mat::Concrete, p3(a.x, a.y, z - w.base.deep), p3(b.x, b.y, z - w.base.deep + w.base.make.t()));
        // The wall below ground, up to the damp course.
        let ha = p2(wall.a.x - n.x * wall.t() / 2.0, wall.a.y - n.y * wall.t() / 2.0);
        let hb = p2(wall.b.x + n.x * wall.t() / 2.0, wall.b.y + n.y * wall.t() / 2.0);
        box_of(m, Mat::Concrete, p3(ha.x, ha.y, z - w.base.deep + w.base.make.t()), p3(hb.x, hb.y, -w.base.damp));
        box_of(m, Mat::Felt, p3(ha.x, ha.y, -w.base.damp), p3(hb.x, hb.y, -w.base.damp + 0.004));
    }
}

/// The roof: rafters, ties, covering, eaves, verge, gutters and downpipes.
fn roof(m: &mut Model, w: &Works) {
    let l = w.levels.len() - 1;
    let plate = w.levels[l].z + w.levels[l].clear;
    let ridge_z = w.levels[l].z + w.roof.ridge;
    let sh = w.shell;
    let ot = w.walls.iter().find(|x| x.outer).map(|x| x.t()).unwrap_or(0.35);
    let (ex0, ey0, ex1, ey1) = (sh[0] - ot, sh[1] - ot, sh[2] + ot, sh[3] + ot);
    let mid = (ey0 + ey1) / 2.0;
    let e = w.roof.eaves;
    let v = w.roof.verge;
    let pitch = w.roof.pitch;
    // The line of the top of the rafters: level with the plate at the inside
    // face of the wall, rising to the ridge.
    let height = |y: f64| {
        let d = if y < mid { mid - y } else { y - mid };
        ridge_z - d * pitch
    };
    let hip = w.roof.form == RoofForm::Hip;
    let (rx0, rx1) = if hip { (ex0, ex1) } else { (ex0 - v, ex1 + v) };
    let (ry0, ry1) = (ey0 - e, ey1 + e);

    // The ceiling joists, which tie the feet of the rafters together.
    m.el(Kind::Beam, "ceiling tie");
    let mut x = ex0 + w.roof.gap / 2.0;
    while x < ex1 {
        m.bar(Mat::Timber, p3(x, ey0, plate - 0.06), p3(x, ey1, plate - 0.06), 0.047, 0.12);
        x += w.roof.gap;
    }
    // The rafters.
    m.el(Kind::Beam, "rafter");
    let mut x = rx0 + w.roof.gap / 2.0;
    while x < rx1 {
        for side in 0..2 {
            let y_e = if side == 0 { ry0 } else { ry1 };
            m.bar(
                Mat::Timber,
                p3(x, y_e, height(y_e) - w.roof.rafter / 2.0),
                p3(x, mid, ridge_z - w.roof.rafter / 2.0),
                0.047,
                w.roof.rafter,
            );
        }
        x += w.roof.gap;
    }
    // The ridge board and a purlin where the rafter is long.
    m.el(Kind::Beam, "ridge");
    m.bar(Mat::Timber, p3(rx0, mid, ridge_z - 0.12), p3(rx1, mid, ridge_z - 0.12), 0.047, 0.22);
    if w.roof.purlin {
        m.el(Kind::Beam, "purlin");
        for side in 0..2 {
            let y = if side == 0 { (ry0 + mid) / 2.0 } else { (ry1 + mid) / 2.0 };
            m.bar(Mat::Timber, p3(rx0, y, height(y) - w.roof.rafter - 0.09), p3(rx1, y, height(y) - w.roof.rafter - 0.09), 0.1, 0.18);
        }
    }
    // The covering: a slab on the rafters, laid in courses so that it reads
    // as tile and not as a sheet of card.
    m.el(Kind::Roof, "covering");
    let cover = mat_of(w.roof.cover);
    let courses = max(6.0, ceil((mid - ry0) / 0.3)) as usize;
    for side in 0..2 {
        let y_e = if side == 0 { ry0 } else { ry1 };
        for k in 0..courses {
            let t0 = k as f64 / courses as f64;
            let t1 = (k as f64 + 1.0) / courses as f64;
            let ya = lerp(y_e, mid, t0);
            let yb = lerp(y_e, mid, t1);
            let za = height(ya);
            let zb = height(yb);
            // Each course laps the one above it, so the edges throw a shadow.
            let lip = 0.012;
            m.hexa(cover, [
                p3(rx0, ya, za),
                p3(rx1, ya, za),
                p3(rx1, yb, zb),
                p3(rx0, yb, zb),
                p3(rx0, ya, za + 0.02 + lip),
                p3(rx1, ya, za + 0.02 + lip),
                p3(rx1, yb, zb + 0.02),
                p3(rx0, yb, zb + 0.02),
            ]);
        }
    }
    // The ridge tiles.
    m.el(Kind::Roof, "ridge tile");
    m.cube(cover, rx0, mid - 0.11, ridge_z + 0.015, rx1, mid + 0.11, ridge_z + 0.075);
    // The eaves: a fascia, a soffit and the gutter on it.
    m.el(Kind::Ornament, "eaves");
    for side in 0..2 {
        let y_e = if side == 0 { ry0 } else { ry1 };
        let y_w = if side == 0 { ey0 } else { ey1 };
        let z_e = height(y_e);
        let out = if side == 0 { -1.0 } else { 1.0 };
        // Fascia.
        box_of(m, Mat::Timber, p3(rx0, y_e, z_e - w.roof.rafter - 0.04), p3(rx1, y_e + out * 0.025, z_e));
        // Soffit, from the wall face out to the fascia.
        box_of(m, Mat::Timber, p3(rx0, y_w, z_e - w.roof.rafter - 0.04), p3(rx1, y_e, z_e - w.roof.rafter - 0.022));
        // Gutter: a trough of three thin faces.
        m.el(Kind::Ornament, "gutter");
        let g = w.roof.gutter;
        let gz = z_e - w.roof.rafter - 0.06;
        let gy = y_e + out * (0.03 + g / 2.0);
        box_of(m, Mat::DarkMetal, p3(rx0, gy - g / 2.0, gz - g * 0.55), p3(rx1, gy - g / 2.0 + 0.008, gz));
        box_of(m, Mat::DarkMetal, p3(rx0, gy + g / 2.0 - 0.008, gz - g * 0.55), p3(rx1, gy + g / 2.0, gz));
        box_of(m, Mat::DarkMetal, p3(rx0, gy - g / 2.0, gz - g * 0.55), p3(rx1, gy + g / 2.0, gz - g * 0.55 + 0.008));
    }
    // The gable walls, in courses, and the barge board over them.
    if !hip {
        m.el(Kind::Wall, "gable");
        let outer = w.walls.iter().find(|x| x.outer).map(|x| x.make.clone());
        let slices = 16;
        for side in 0..2 {
            let x_in = if side == 0 { ex0 } else { ex1 - ot };
            for k in 0..slices {
                let z0 = plate + (ridge_z - plate) * k as f64 / slices as f64;
                let z1 = plate + (ridge_z - plate) * (k as f64 + 1.0) / slices as f64;
                // How far the slope has closed in by this height.
                let half = (ridge_z - z1) / max(pitch, 1e-6);
                if half <= 0.02 {
                    continue;
                }
                let (y0, y1) = (max(mid - half, ey0), min(mid + half, ey1));
                if let Some(b) = &outer {
                    let mut c = 0.0;
                    for layer in b.layers.iter() {
                        let (c0, c1) = (c, c + layer.t);
                        c = c1;
                        if layer.stuff == Stuff::Air {
                            continue;
                        }
                        let (a0, a1) = if side == 0 { (x_in + c0, x_in + c1) } else { (x_in + ot - c1, x_in + ot - c0) };
                        m.cube(mat_of(layer.stuff), a0, y0, z0, a1, y1, z1);
                    }
                }
            }
            // The barge board under the verge.
            m.el(Kind::Ornament, "barge board");
            let x_b = if side == 0 { ex0 - v } else { ex1 + v - 0.03 };
            for leg in 0..2 {
                let y_e = if leg == 0 { ry0 } else { ry1 };
                m.bar(
                    Mat::Timber,
                    p3(x_b + 0.015, y_e, height(y_e) - 0.1),
                    p3(x_b + 0.015, mid, ridge_z - 0.1),
                    0.03,
                    0.2,
                );
            }
        }
    } else {
        // A hip: the covering above is drawn square, so the two ends are cut
        // back by sloping walls of covering from the eaves to the ridge ends.
        m.el(Kind::Roof, "hip");
        let reach = (ridge_z - height(ry0)) / max(pitch, 1e-6);
        for side in 0..2 {
            let x_e = if side == 0 { ex0 - e } else { ex1 + e };
            let x_r = if side == 0 { ex0 - e + reach } else { ex1 + e - reach };
            m.tri(cover, p3(x_e, ry0, height(ry0)), p3(x_e, ry1, height(ry0)), p3(x_r, mid, ridge_z));
        }
    }
    // The downpipes.
    m.el(Kind::Ornament, "downpipe");
    for q in w.roof.pipes.iter() {
        let x = limit(q.x, ex0, ex1);
        let near_y = if q.y < mid { ey0 - 0.09 } else { ey1 + 0.09 };
        let top = height(if q.y < mid { ry0 } else { ry1 }) - w.roof.rafter - 0.1;
        m.bar(Mat::DarkMetal, p3(x, near_y, -w.site.plinth + 0.1), p3(x, near_y, top), 0.07, 0.07);
        for k in 0..3 {
            let z = -w.site.plinth + 0.4 + (top + w.site.plinth - 0.6) * k as f64 / 3.0;
            m.cube(Mat::DarkMetal, x - 0.055, near_y - 0.055, z, x + 0.055, near_y + 0.055, z + 0.03);
        }
    }
    // A chimney, where one was asked for.
    if w.roof.chimney > 0.0 {
        m.el(Kind::Wall, "chimney");
        let x = lerp(ex0, ex1, 0.3);
        m.cube(Mat::Brick, x - 0.4, mid - 0.3, plate - 2.0, x + 0.4, mid + 0.3, ridge_z + w.roof.chimney);
        m.cube(Mat::Limestone, x - 0.46, mid - 0.36, ridge_z + w.roof.chimney, x + 0.46, mid + 0.36, ridge_z + w.roof.chimney + 0.1);
    }
}

/// The stair, with exactly the risers that were counted.
fn stair(m: &mut Model, w: &Works) {
    let s = &w.stair;
    m.el(Kind::Stair, "stair");
    let x0 = s.r[0];
    let x1 = s.r[0] + s.width;
    let mut y = s.r[1];
    let mut z = 0.0;
    let turn = if s.landing > 0.0 { s.first } else { s.risers };
    for k in 0..s.risers {
        let riser = s.riser;
        if k == turn {
            // The landing, and the second flight turning back on itself.
            m.cube(Mat::FloorWood, x0, y, z - 0.04, x1 + s.width, y + s.landing, z);
            y += s.landing;
        }
        let back = k >= turn;
        let step = if back { -s.going } else { s.going };
        let (sx0, sx1) = if back { (x0 + s.width, x1 + s.width) } else { (x0, x1) };
        // The riser and then the tread that sits on it, with its nosing.
        m.cube(Mat::Timber, sx0, y, z, sx1, y + 0.02, z + riser);
        let (ta, tb) = if back { (y - s.going, y) } else { (y, y + s.going) };
        m.cube(Mat::FloorWood, sx0, min(ta, tb) - w.trim.nosing, z + riser - 0.04, sx1, max(ta, tb), z + riser);
        z += riser;
        y += step;
    }
    // The strings, the newels, the balusters and the rail.
    m.el(Kind::Railing, "balustrade");
    let run = s.run();
    let top = s.rise;
    for side in 0..2 {
        let x = if side == 0 { x0 - 0.03 } else { x1 + 0.03 };
        m.bar(Mat::Timber, p3(x, s.r[1], 0.0), p3(x, s.r[1] + run, top), 0.05, 0.28);
    }
    let n = max(ceil(run / 0.1), 2.0) as usize;
    for k in 0..n {
        let t = (k as f64 + 0.5) / n as f64;
        let y = s.r[1] + run * t;
        let zb = top * t;
        m.bar(Mat::Timber, p3(x1 + 0.03, y, zb), p3(x1 + 0.03, y, zb + w.trim.grip + s.rail), 0.028, 0.028);
    }
    m.bar(
        Mat::Oak,
        p3(x1 + 0.03, s.r[1], s.rail),
        p3(x1 + 0.03, s.r[1] + run, s.rail + top),
        w.trim.grip,
        w.trim.grip,
    );
    m.bar(Mat::Oak, p3(x1 + 0.03, s.r[1] - 0.05, 0.0), p3(x1 + 0.03, s.r[1] - 0.05, s.rail + 0.1), 0.09, 0.09);
}

/// Skirtings, so that the wall does not run into the floor like a drawing.
fn skirting(m: &mut Model, w: &Works, s: usize) {
    let z = w.levels[s].z;
    m.el(Kind::Ornament, "skirting");
    for i in 0..w.rooms.len() {
        let r = &w.rooms[i];
        if r.storey != s || !r.job.inside() {
            continue;
        }
        let t = w.trim.skirting;
        let d = 0.016;
        m.cube(Mat::Timber, r.r[0], r.r[1], z, r.r[2], r.r[1] + d, z + t);
        m.cube(Mat::Timber, r.r[0], r.r[3] - d, z, r.r[2], r.r[3], z + t);
        m.cube(Mat::Timber, r.r[0], r.r[1], z, r.r[0] + d, r.r[3], z + t);
        m.cube(Mat::Timber, r.r[2] - d, r.r[1], z, r.r[2], r.r[3], z + t);
    }
}

/// The furniture, where the plan put it.
fn things(m: &mut Model, w: &Works) {
    for t in w.things.iter() {
        let r = &w.rooms[t.room];
        let z = r.level;
        m.storey = r.storey as i32;
        let (x0, y0, x1, y1) = (t.r[0], t.r[1], t.r[2], t.r[3]);
        m.el(Kind::Furniture, t.what);
        match t.what {
            "sofa" => {
                m.cube(Mat::Linen, x0, y0, z + 0.1, x1, y1, z + 0.38);
                m.cube(Mat::Linen, x0, y1 - 0.22, z + 0.38, x1, y1, z + 0.78);
                m.cube(Mat::Linen, x0, y0, z + 0.38, x0 + 0.17, y1, z + 0.62);
                m.cube(Mat::Linen, x1 - 0.17, y0, z + 0.38, x1, y1, z + 0.62);
                for k in 0..3 {
                    let a = lerp(x0 + 0.2, x1 - 0.2, k as f64 / 3.0);
                    let b = lerp(x0 + 0.2, x1 - 0.2, (k as f64 + 1.0) / 3.0);
                    m.cube(Mat::Fabric, a + 0.02, y0 + 0.06, z + 0.38, b - 0.02, y1 - 0.22, z + 0.48);
                }
                for (a, b) in [(x0 + 0.08, y0 + 0.08), (x1 - 0.12, y0 + 0.08), (x0 + 0.08, y1 - 0.14), (x1 - 0.12, y1 - 0.14)] {
                    m.cube(Mat::DarkTimber, a, b, z, a + 0.05, b + 0.05, z + 0.1);
                }
            }
            "armchair" => {
                m.cube(Mat::Linen, x0, y0, z + 0.12, x1, y1, z + 0.42);
                m.cube(Mat::Linen, x0, y1 - 0.18, z + 0.42, x1, y1, z + 0.8);
                for (a, b) in [(x0 + 0.05, y0 + 0.05), (x1 - 0.09, y0 + 0.05), (x0 + 0.05, y1 - 0.1), (x1 - 0.09, y1 - 0.1)] {
                    m.cube(Mat::DarkTimber, a, b, z, a + 0.04, b + 0.04, z + 0.12);
                }
            }
            "double bed" | "single bed" => {
                m.cube(Mat::DarkTimber, x0, y0, z + 0.08, x1, y0 + 0.06, z + 0.95);
                m.cube(Mat::Timber, x0, y0, z + 0.2, x1, y1, z + 0.28);
                m.cube(Mat::Linen, x0 + 0.01, y0 + 0.06, z + 0.28, x1 - 0.01, y1, z + 0.46);
                m.cube(Mat::Fabric, x0 + 0.01, y0 + 0.45, z + 0.44, x1 - 0.01, y1 - 0.02, z + 0.52);
                let pw = (x1 - x0) / 2.2;
                for k in 0..if x1 - x0 > 1.2 { 2 } else { 1 } {
                    let a = x0 + 0.06 + k as f64 * (pw + 0.08);
                    m.cube(Mat::Linen, a, y0 + 0.1, z + 0.46, a + pw, y0 + 0.5, z + 0.58);
                }
                for (a, b) in [(x0, y0), (x1 - 0.07, y0), (x0, y1 - 0.07), (x1 - 0.07, y1 - 0.07)] {
                    m.cube(Mat::DarkTimber, a, b, z, a + 0.07, b + 0.07, z + 0.2);
                }
            }
            "table" => {
                m.cube(Mat::Oak, x0 - 0.05, y0 - 0.05, z + t.high - 0.04, x1 + 0.05, y1 + 0.05, z + t.high);
                for (a, b) in [(x0 + 0.04, y0 + 0.04), (x1 - 0.1, y0 + 0.04), (x0 + 0.04, y1 - 0.1), (x1 - 0.1, y1 - 0.1)] {
                    m.cube(Mat::Oak, a, b, z, a + 0.06, b + 0.06, z + t.high - 0.04);
                }
                // Chairs round it, pulled in.
                for k in 0..4 {
                    let (cx, cy, face) = match k {
                        0 => ((x0 + x1) / 2.0 - 0.3, y0 - 0.33, 0),
                        1 => ((x0 + x1) / 2.0 + 0.3, y0 - 0.33, 0),
                        2 => ((x0 + x1) / 2.0 - 0.3, y1 + 0.33, 1),
                        _ => ((x0 + x1) / 2.0 + 0.3, y1 + 0.33, 1),
                    };
                    m.cube(Mat::Oak, cx - 0.21, cy - 0.21, z + 0.43, cx + 0.21, cy + 0.21, z + 0.47);
                    let by = if face == 0 { cy - 0.21 } else { cy + 0.17 };
                    m.cube(Mat::Oak, cx - 0.21, by, z + 0.47, cx + 0.21, by + 0.04, z + 0.9);
                    for (a, b) in [(cx - 0.2, cy - 0.2), (cx + 0.16, cy - 0.2), (cx - 0.2, cy + 0.16), (cx + 0.16, cy + 0.16)] {
                        m.cube(Mat::Oak, a, b, z, a + 0.04, b + 0.04, z + 0.43);
                    }
                }
            }
            "worktop" => {
                m.cube(Mat::Worktop, x0, y0, z + t.high - 0.04, x1, y1, z + t.high);
                m.cube(Mat::Partition, x0 + 0.02, y0 + 0.05, z + 0.12, x1 - 0.02, y1 - 0.02, z + t.high - 0.04);
                m.cube(Mat::DarkTimber, x0 + 0.02, y0 + 0.08, z, x1 - 0.02, y1 - 0.02, z + 0.12);
                let n = max(ceil((x1 - x0) / 0.6), 1.0) as usize;
                for k in 0..n {
                    let a = lerp(x0 + 0.03, x1 - 0.03, k as f64 / n as f64);
                    let b = lerp(x0 + 0.03, x1 - 0.03, (k as f64 + 1.0) / n as f64);
                    let face = if t.face.y > 0.0 { y1 } else { y0 };
                    let o = if t.face.y > 0.0 { 0.012 } else { -0.012 };
                    m.cube(Mat::Partition, a + 0.008, face - 0.004 + o * 0.0, z + 0.14, b - 0.008, face + 0.004 + o, z + t.high - 0.06);
                    m.cube(Mat::Chrome, (a + b) / 2.0 - 0.06, face + o * 1.4, z + t.high - 0.16, (a + b) / 2.0 + 0.06, face + o * 2.2, z + t.high - 0.13);
                }
            }
            "sink" => {
                m.cube(Mat::Chrome, x0, y0, z + t.high - 0.05, x1, y1, z + t.high - 0.01);
                m.cube(Mat::Chrome, (x0 + x1) / 2.0 - 0.02, y0 + 0.04, z + t.high, (x0 + x1) / 2.0 + 0.02, y0 + 0.08, z + t.high + 0.26);
            }
            "cooker" => {
                m.cube(Mat::DarkMetal, x0, y0, z + t.high - 0.03, x1, y1, z + t.high);
                for k in 0..4 {
                    let a = lerp(x0 + 0.08, x1 - 0.08, (k % 2) as f64 / 1.0);
                    let b = lerp(y0 + 0.1, y1 - 0.1, (k / 2) as f64 / 1.0);
                    m.cube(Mat::Chrome, a - 0.06, b - 0.06, z + t.high, a + 0.06, b + 0.06, z + t.high + 0.01);
                }
            }
            "fridge" => {
                m.cube(Mat::Chrome, x0, y0, z, x1, y1, z + t.high);
                m.cube(Mat::DarkMetal, x0 + 0.02, y1 - 0.02, z + t.high * 0.45, x0 + 0.06, y1 + 0.01, z + t.high * 0.8);
            }
            "wardrobe" | "cupboard" => {
                m.cube(Mat::Oak, x0, y0, z + 0.08, x1, y1, z + t.high);
                m.cube(Mat::DarkTimber, x0, y0, z, x1, y1, z + 0.08);
                let n = max(ceil((x1 - x0) / 0.55), 1.0) as usize;
                let face = if t.face.y > 0.0 { y1 } else { y0 };
                let o = if t.face.y > 0.0 { 0.012 } else { -0.012 };
                for k in 0..n {
                    let a = lerp(x0 + 0.02, x1 - 0.02, k as f64 / n as f64);
                    let b = lerp(x0 + 0.02, x1 - 0.02, (k as f64 + 1.0) / n as f64);
                    m.cube(Mat::Partition, a + 0.008, min(face, face + o), z + 0.12, b - 0.008, max(face, face + o), z + t.high - 0.05);
                    m.cube(Mat::Bronze, (a + b) / 2.0 - 0.015, face + o * 1.6, z + t.high * 0.55, (a + b) / 2.0 + 0.015, face + o * 2.4, z + t.high * 0.6);
                }
            }
            "screen" => {
                m.cube(Mat::DarkMetal, x0, y0, z + 0.55, x1, y1, z + 0.55 + (x1 - x0) * 0.56);
                m.cube(Mat::Screen, x0 + 0.02, y0 - 0.006, z + 0.57, x1 - 0.02, y0 - 0.002, z + 0.53 + (x1 - x0) * 0.56);
            }
            "rug" => {
                m.cube(Mat::Rug, x0, y0, z + 0.001, x1, y1, z + 0.012);
            }
            "desk" => {
                m.cube(Mat::Oak, x0, y0, z + t.high - 0.03, x1, y1, z + t.high);
                for (a, b) in [(x0 + 0.03, y0 + 0.03), (x1 - 0.09, y0 + 0.03), (x0 + 0.03, y1 - 0.09), (x1 - 0.09, y1 - 0.09)] {
                    m.cube(Mat::DarkMetal, a, b, z, a + 0.05, b + 0.05, z + t.high - 0.03);
                }
            }
            "bath" => {
                m.cube(Mat::Ceramic, x0, y0, z, x1, y1, z + t.high);
                m.cube(Mat::Interior, x0 + 0.06, y0 + 0.06, z + 0.12, x1 - 0.06, y1 - 0.06, z + t.high);
                m.cube(Mat::Chrome, (x0 + x1) / 2.0 - 0.02, y0 + 0.06, z + t.high, (x0 + x1) / 2.0 + 0.02, y0 + 0.1, z + t.high + 0.18);
            }
            "basin" => {
                m.cube(Mat::Ceramic, x0, y0, z + t.high - 0.14, x1, y1, z + t.high);
                m.cube(Mat::Ceramic, (x0 + x1) / 2.0 - 0.04, (y0 + y1) / 2.0 - 0.04, z + 0.3, (x0 + x1) / 2.0 + 0.04, (y0 + y1) / 2.0 + 0.04, z + t.high - 0.14);
                m.cube(Mat::Chrome, (x0 + x1) / 2.0 - 0.02, y0 + 0.04, z + t.high, (x0 + x1) / 2.0 + 0.02, y0 + 0.08, z + t.high + 0.16);
            }
            "wc" => {
                m.cube(Mat::Ceramic, x0 + 0.08, y0 + 0.06, z, x1 - 0.08, y1 - 0.06, z + t.high - 0.05);
                m.cube(Mat::Ceramic, x0, y0, z + t.high - 0.05, x1, y1 - 0.08, z + t.high);
                m.cube(Mat::Ceramic, x0, y1 - 0.2, z + t.high - 0.05, x1, y1, z + t.high + 0.4);
            }
            _ => {
                m.cube(Mat::Oak, x0, y0, z, x1, y1, z + t.high);
            }
        }
    }
}

/// Lamps, switches and sockets, small but there.
fn gear(m: &mut Model, w: &Works) {
    m.el(Kind::Ornament, "fittings");
    for q in w.gear.points.iter() {
        if q.room >= w.rooms.len() {
            continue;
        }
        let z = w.rooms[q.room].level + q.z;
        match q.what {
            "lamp" => {
                m.cube(Mat::Partition, q.at.x - 0.02, q.at.y - 0.02, z - 0.28, q.at.x + 0.02, q.at.y + 0.02, z);
                m.cube(Mat::Lamp, q.at.x - 0.13, q.at.y - 0.13, z - 0.42, q.at.x + 0.13, q.at.y + 0.13, z - 0.26);
            }
            "switch" => {
                m.cube(Mat::Partition, q.at.x - 0.04, q.at.y - 0.04, z - 0.04, q.at.x + 0.04, q.at.y + 0.04, z + 0.04);
            }
            "socket" => {
                m.cube(Mat::Partition, q.at.x - 0.07, q.at.y - 0.02, z - 0.04, q.at.x + 0.07, q.at.y + 0.02, z + 0.04);
            }
            "outside light" => {
                m.cube(Mat::Lamp, q.at.x - 0.06, q.at.y - 0.06, z, q.at.x + 0.06, q.at.y + 0.06, z + 0.18);
            }
            _ => {}
        }
    }
}

/// The ground, the drive, the path, the terrace and what grows.
fn ground(m: &mut Model, w: &Works, rng: &mut Rng) {
    let l = w.site.lot;
    let z = -w.site.plinth;
    m.el(Kind::Terrain, "ground");
    m.cube(Mat::Grass, l[0] - 40.0, l[1] - 40.0, z - 0.6, l[2] + 40.0, l[3] + 40.0, z);
    m.el(Kind::Road, "street");
    let k = w.kerb();
    let half = w.site.street_wide / 2.0;
    match w.site.street_side {
        0 | 2 => {
            let y = if w.site.street_side == 0 { k.y - half } else { k.y + half };
            m.cube(Mat::Asphalt, l[0] - 30.0, min(k.y, y), z - 0.02, l[2] + 30.0, max(k.y, y), z + 0.005);
        }
        _ => {
            let x = if w.site.street_side == 3 { k.x - half } else { k.x + half };
            m.cube(Mat::Asphalt, min(k.x, x), l[1] - 30.0, z - 0.02, max(k.x, x), l[3] + 30.0, z + 0.005);
        }
    }
    // The drive and the path, straight from the kerb to the door.
    m.el(Kind::Road, "drive");
    let door = w.front_door().map(|d| d.0).unwrap_or(w.mid());
    let to = w.to_street();
    let dw = w.plot.drive_wide / 2.0;
    let across = p2(-to.y, to.x);
    let a = p2(k.x, k.y);
    let b = p2(door.x - to.x * 1.2 + across.x * 3.2, door.y - to.y * 1.2 + across.y * 3.2);
    box_of(m, Mat::Asphalt, p3(min(a.x, b.x) - dw * across.x.max_abs(), min(a.y, b.y) - dw * across.y.max_abs(), z), p3(max(a.x, b.x) + dw * across.x.max_abs(), max(a.y, b.y) + dw * across.y.max_abs(), z + 0.012));
    m.el(Kind::Road, "path");
    let pw = w.plot.path_wide / 2.0;
    box_of(
        m,
        Mat::Paving,
        p3(min(a.x, door.x) - pw * across.x.max_abs(), min(a.y, door.y) - pw * across.y.max_abs(), z),
        p3(max(a.x, door.x) + pw * across.x.max_abs(), max(a.y, door.y) + pw * across.y.max_abs(), z + 0.02),
    );
    // The step up to the door.
    m.el(Kind::Ornament, "doorstep");
    m.cube(Mat::Limestone, door.x - 0.8, door.y - 0.7, z, door.x + 0.8, door.y + 0.7, z + w.site.plinth * 0.55);
    // The terrace.
    let t = w.plot.terrace;
    if t[2] > t[0] {
        m.el(Kind::Road, "terrace");
        m.cube(Mat::Paving, t[0], t[1], z, t[2], t[3], z + 0.025);
    }
    // Trees and a hedge along the boundary.
    m.el(Kind::Tree, "trees");
    for (p, wide) in w.plot.trees.iter() {
        m.tree(p.x, p.y, z, wide * 1.4, (rng.below(3)) as u8, rng);
    }
    if w.plot.hedge {
        m.el(Kind::Tree, "hedge");
        for side in 0..4 {
            let r = match side {
                0 => [l[0], l[1], l[2], l[1] + 0.55],
                1 => [l[2] - 0.55, l[1], l[2], l[3]],
                2 => [l[0], l[3] - 0.55, l[2], l[3]],
                _ => [l[0], l[1], l[0] + 0.55, l[3]],
            };
            if side == w.site.street_side {
                continue;
            }
            m.shrub(r, z, 1.5, 0.35, None, rng);
        }
    }
}

trait Abs {
    fn max_abs(self) -> f64;
}
impl Abs for f64 {
    fn max_abs(self) -> f64 {
        if self < 0.0 {
            -self
        } else {
            self
        }
    }
}

/// Raises the whole house and returns the height of its ridge.
pub fn raise(m: &mut Model, w: &Works, rng: &mut Rng) -> f64 {
    m.title = w.title.clone();
    m.occ = Occ::House;
    m.stage = Stage::New;
    m.sash = Mat::Timber;
    m.lining = Some(Mat::Partition);
    m.place(0.0, 0.0, 0.0, 0.0);
    m.leaves = if m.lod == 0 { 2600 } else { 260 };
    ground(m, w, rng);
    footings(m, w);
    for s in 0..w.levels.len() {
        let l = &w.levels[s];
        m.storey = s as i32;
        let high = if s + 1 < w.levels.len() { w.levels[s + 1].z - l.z } else { l.clear };
        m.storeys.push(Storey { level: l.z, height: high });
        m.stand_on(l.z);
        deck(m, w, s);
        // The rooms, so that the inspector and the pictures know them.
        for i in 0..w.rooms.len() {
            let r = &w.rooms[i];
            if r.storey != s || !r.job.inside() {
                continue;
            }
            let k = m.space(&r.tag, r.r[0], r.r[1], r.r[2], r.r[3], r.clear, 18.58, r.job.habitable());
            let g: f64 = w.light_of(i).iter().map(|h| w.holes[*h].glass()).sum();
            m.spaces[k].glazing = g;
            m.spaces[k].exit = i == w.entry;
            // The floor of the room.
            m.el(Kind::Slab, "floor finish");
            m.cube(floor_mat(r.job), r.r[0], r.r[1], l.z - 0.004, r.r[2], r.r[3], l.z + 0.004);
        }
        for i in 0..w.walls.len() {
            if w.walls[i].storey != s {
                continue;
            }
            m.el(if w.walls[i].bears { Kind::Wall } else { Kind::Partition }, if w.walls[i].outer { "outside wall" } else { "wall" });
            wall_of(m, w, i, l.z);
            m.line(0, w.walls[i].a, w.walls[i].b, w.walls[i].t());
        }
        for h in 0..w.holes.len() {
            if w.walls[w.holes[h].wall].storey != s {
                continue;
            }
            fill_hole(m, w, h, l.z);
            let wall = &w.walls[w.holes[h].wall];
            let hole = &w.holes[h];
            let a = wall.at(hole.s - hole.w / 2.0);
            let b = wall.at(hole.s + hole.w / 2.0);
            m.line(if hole.door { 2 } else { 1 }, a, b, wall.t());
        }
        skirting(m, w, s);
    }
    // The doors, as the model records them.
    for d in w.doors.iter() {
        let b = if d.1 == OUT { OUTSIDE } else { d.1 };
        let a = if d.0 == OUT { OUTSIDE } else { d.0 };
        m.link(a, b, d.2.x, d.2.y, d.3);
    }
    m.storey = 0;
    stair(m, w);
    things(m, w);
    gear(m, w);
    m.storey = (w.levels.len() - 1) as i32;
    roof(m, w);
    if let Some((at, _)) = w.front_door() {
        let to = w.to_street();
        m.spot("door", at, to);
    }
    // What the rule book found, rule by rule, so that the status of this
    // model is the status of the design and not a hope about it.
    let mut most = 0;
    let mut bad = 0;
    for line in crate::canon::run(w) {
        if line.found.tested == 0 {
            continue;
        }
        most += 1;
        if line.found.failed > 0 {
            bad += 1;
        }
        m.checks.push(Check { rule: line.id, tested: line.found.tested, failed: line.found.failed, worst: line.found.worst });
    }
    m.fact("Rule book", format!("{} of {} rules measured on this house are met", most - bad, most));
    // What was calculated, and by what.
    m.fact(
        "Structure",
        format!(
            "floor joists {}, roof {}, foundation {} wide at {} deep, all sized before the plan was drawn",
            w.frame_of.first().map(|s| s.as_str()).unwrap_or("not asked"),
            w.frame_of.get(1).map(|s| s.as_str()).unwrap_or("not asked"),
            fmt(w.base.wide),
            fmt(w.base.deep)
        ),
    );
    let top = w.levels[w.levels.len() - 1].z + w.roof.ridge + 0.1;
    m.top = top;
    top
}

fn fmt(v: f64) -> String {
    format!("{:.2} m", v)
}
