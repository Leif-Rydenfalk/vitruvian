//! The plot round an old house: its fence, gate and path, kitchen beds,
//! flowers under the walls, fruit trees, stacked wood and long grass.

use crate::kit::*;
use crate::math::*;
use crate::model::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Bound {
    Picket,
    Stone,
    Wattle,
    Bamboo,
    Hedge,
}

/// Fills `plot` round `house`, both as x0, y0, x1, y1 with the lane to the
/// south. `land` gives the height of the ground. `door` is where the path
/// from the lane ends.
pub fn croft(m: &mut Model, bound: Bound, house: [f64; 4], plot: [f64; 4], door: f64, land: &dyn Fn(f64, f64) -> f64, rng: &mut Rng) {
    let c = [p2(plot[0], plot[1]), p2(plot[2], plot[1]), p2(plot[2], plot[3]), p2(plot[0], plot[3])];
    let near = m.lod == 0;
    let gate = limit(door, plot[0] + 1.4, plot[2] - 1.4);
    let old = m.tint;
    for i in 0..4 {
        let l = along(c[i], c[(i + 1) % 4]);
        let step = if bound == Bound::Picket && near { 0.18 } else if bound == Bound::Stone { 1.1 } else { 1.5 };
        let n = max(1.0, (l.l / step).floor()) as usize;
        let s = l.l / n as f64;
        m.el(Kind::Railing, "garden boundary");
        for j in 0..n {
            let (u0, u1) = (j as f64 * s, (j as f64 + 1.0) * s);
            let u = (u0 + u1) / 2.0;
            // The gate, on the side of the lane.
            let g = plot[0] + u - gate;
            if i == 0 && g < 0.95 && g > -0.95 {
                continue;
            }
            let (a, b) = (l.flat(u0, 0.0), l.flat(u1, 0.0));
            let (za, zb) = (land(a.x, a.y), land(b.x, b.y));
            m.tint = rng.range(-50.0, 50.0) as i8;
            match bound {
                Bound::Picket => {
                    m.block(Mat::Whitewash, &l, u0 + s * 0.28, u0 + s * 0.72, -0.02, 0.02, za - 0.1, za + 0.95);
                    m.bar(Mat::Whitewash, p3(a.x, a.y, za + 0.3), p3(b.x, b.y, zb + 0.3), 0.05, 0.08);
                    m.bar(Mat::Whitewash, p3(a.x, a.y, za + 0.74), p3(b.x, b.y, zb + 0.74), 0.05, 0.08);
                }
                Bound::Stone => {
                    let h = rng.range(0.85, 1.05);
                    m.bar(Mat::Stone, p3(a.x, a.y, za + h / 2.0 - 0.15), p3(b.x, b.y, zb + h / 2.0 - 0.15), 0.46, h + 0.3);
                    for k in 0..if near { 5 } else { 2 } {
                        let v = u0 + s * (k as f64 + 0.5) / if near { 5.0 } else { 2.0 };
                        m.block(Mat::Stone, &l, v - 0.08, v + 0.08, -0.24, 0.24, za + h - 0.05, za + h + rng.range(0.12, 0.26));
                    }
                }
                Bound::Wattle | Bound::Bamboo => {
                    let mat = if bound == Bound::Wattle { Mat::DarkTimber } else { Mat::Crop };
                    m.limb(Mat::DarkTimber, p3(a.x, a.y, za - 0.2), p3(a.x, a.y, za + 1.25), 0.05, 0.04, 6);
                    let rails = if near { 7 } else { 3 };
                    for k in 0..rails {
                        let z = 0.12 + k as f64 * 1.0 / rails as f64;
                        m.bar(mat, p3(a.x, a.y, za + z), p3(b.x, b.y, zb + z), 0.05, 0.9 / rails as f64);
                    }
                }
                Bound::Hedge => {
                    let z = min(za, zb);
                    let (x0, x1) = (min(a.x, b.x) - 0.35, max(a.x, b.x) + 0.35);
                    let (y0, y1) = (min(a.y, b.y) - 0.35, max(a.y, b.y) + 0.35);
                    m.shrub([x0, y0, x1, y1], z - 0.1, 1.3, 0.05, None, rng);
                    m.el(Kind::Railing, "garden boundary");
                }
            }
        }
    }
    m.tint = old;
    // Gate posts, a gate that stands ajar, and flags to the door.
    m.el(Kind::Door, "garden gate");
    let z = land(gate, plot[1]);
    let post = if bound == Bound::Stone { Mat::Stone } else { Mat::DarkTimber };
    for s in [-1.0, 1.0] {
        m.cube(post, gate + s * 0.95 - 0.12, plot[1] - 0.12, z - 0.2, gate + s * 0.95 + 0.12, plot[1] + 0.12, z + 1.3);
    }
    for i in 0..6 {
        let t = 0.12 + i as f64 * 0.17;
        m.cube(Mat::Timber, gate - 0.83 + t * 0.35, plot[1] + t, z + 0.1, gate - 0.79 + t * 0.35, plot[1] + t + 0.11, z + 1.0);
    }
    m.el(Kind::Road, "garden path");
    let long = house[1] - plot[1];
    let n = max(2.0, (long / 0.62).floor()) as usize;
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let (x, y) = (lerp(gate, door, smooth(t)) + rng.range(-0.05, 0.05), plot[1] + t * long);
        m.tint = rng.range(-60.0, 40.0) as i8;
        m.cube(Mat::Paving, x - rng.range(0.42, 0.55), y - 0.27, land(x, y) - 0.2, x + rng.range(0.42, 0.55), y + 0.27, land(x, y) + 0.05);
    }
    m.tint = old;
    // Flowers under the front wall, either side of the door.
    let blooms = [Mat::Blossom, Mat::RedPaint, Mat::Whitewash, Mat::Gold];
    let mut x = house[0] + 0.3;
    while x + 0.9 < house[2] {
        if x + 1.0 < door - 0.7 || x > door + 0.8 {
            let y = house[1] - 0.75;
            m.shrub([x, y - 0.3, x + 0.95, y + 0.35], land(x, y) - 0.05, rng.range(0.4, 0.85), 0.5, Some(blooms[rng.below(4)]), rng);
        }
        x += 1.1;
    }
    // Rows of vegetables at the back or beside the path.
    let room = plot[3] - house[3];
    let (b0, b1) = (house[3] + 1.3, plot[3] - 0.8);
    if room > 3.4 {
        let mid = rng.range(-0.15, 0.25) * (plot[2] - plot[0]) + (plot[0] + plot[2]) / 2.0;
        let mut row = 0;
        let mut x = plot[0] + 1.0;
        while x + 0.8 < mid {
            m.el(Kind::Terrain, "kitchen bed");
            let g = land(x, (b0 + b1) / 2.0);
            m.cube(Mat::Earth, x, b0, g - 0.4, x + 0.8, b1, g + 0.14);
            let crop = row % 3;
            let n = ((b1 - b0) / if near { 0.42 } else { 1.0 }) as usize;
            for i in 0..n {
                let y = b0 + (i as f64 + 0.5) * (b1 - b0) / n as f64;
                if crop == 2 {
                    // Beans on poles.
                    m.limb(Mat::Timber, p3(x + 0.1, y, g), p3(x + 0.4, y, g + 1.7), 0.02, 0.015, 4);
                    m.limb(Mat::Timber, p3(x + 0.7, y, g), p3(x + 0.4, y, g + 1.7), 0.02, 0.015, 4);
                    m.tuft(x + 0.4, y, g + 0.1, 1.1, 5, Mat::Leaf, rng);
                } else {
                    m.tuft(x + 0.4, y, g + 0.1, if crop == 0 { 0.32 } else { 0.55 }, 6, Mat::Leaf, rng);
                }
            }
            row += 1;
            x += 1.35;
        }
        // Fruit trees fill the other half.
        for i in 0..2 {
            let (x, y) = (rng.range(mid + 1.4, max(mid + 1.5, plot[2] - 1.6)), lerp(b0 + 1.0, b1 - 0.6, (i as f64 + 0.5) / 2.0));
            m.tree(x, y, land(x, y), rng.range(3.4, 5.2), 0, rng);
        }
    }
    // Split logs against the side wall, under a board.
    m.el(Kind::Furniture, "wood stack");
    let (x, y0) = (house[2] + 0.28, house[1] + 1.0);
    let g = land(x, y0 + 1.0);
    for i in 0..if near { 12 } else { 4 } {
        for j in 0..if near { 6 } else { 2 } {
            let (dy, r) = if near { (0.17, 0.08) } else { (0.5, 0.24) };
            let (y, z) = (y0 + (i as f64 + 0.5 * (j % 2) as f64) * dy, g + r + j as f64 * r * 1.8);
            m.tint = rng.range(-70.0, 70.0) as i8;
            m.limb(Mat::Timber, p3(x - 0.22, y, z), p3(x + 0.26, y, z), r, r, 6);
        }
    }
    m.tint = old;
    // Long grass by the fence.
    for _ in 0..if near { 260 } else { 26 } {
        let side = rng.below(4);
        let l = along(c[side], c[(side + 1) % 4]);
        let u = rng.range(0.0, l.l);
        let q = l.flat(u, -rng.range(0.2, 1.1));
        if side == 0 && q.x < gate + 1.0 && q.x > gate - 1.0 {
            continue;
        }
        m.tuft(q.x, q.y, land(q.x, q.y), rng.range(0.25, 0.6), 5, Mat::Leaf, rng);
    }
}
