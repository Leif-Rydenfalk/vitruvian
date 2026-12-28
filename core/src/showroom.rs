//! Rooms of the complex on their own, side by side, so that one can look at
//! what a rule makes without the building round it.

use crate::kit::*;
use crate::math::*;
use crate::memory::{self, KINDS};
use crate::model::*;

/// Builds the rooms that are named, or all that are after pictures, each in
/// a box of its own with a door towards minus y. `size` is their floor in
/// square metres, or nought to take what each is made for.
pub fn build(m: &mut Model, names: &str, size: f64, rng: &mut Rng) -> f64 {
    let names = names.replace('_', " ");
    let ask: Vec<&str> = names.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    let list: Vec<&memory::Memory> = if ask.is_empty() { KINDS[memory::PICTURES..KINDS.len() - 1].iter().collect() } else { ask.iter().filter_map(|n| KINDS.iter().find(|k| k.name == *n)).collect() };
    let mut x = 0.0;
    let mut top = 0.0;
    m.leaves = 0;
    for k in list {
        let area = if size > 1.0 { limit(size, k.least, k.most) } else { min(lerp(k.least, k.most, 0.4), 130.0) };
        let shape = rng.range(1.1, 1.75);
        let hy = max(root(area / shape) / 2.0, k.side / 2.0);
        let hx = area / hy / 4.0;
        // The themed halls have their own shell and scenery. Give visitors
        // a clear perimeter route around that exhibit to the rear exit.
        let gallery = k.least >= 700.0 && k.least < 1500.0;
        let aisle = if gallery { 1.6 } else { 0.0 };
        let (hx, hy) = (hx + aisle, hy + aisle);
        let h = max(k.high, 3.0) + rng.range(0.0, 1.2);
        top = max(top, h);
        x += hx + 0.4;
        m.place(x, 0.0, 0.0, 0.0);
        let room = m.space(k.name, -hx, -hy, hx, hy, h, 3.0, false);
        // The two front wall runs leave this two-metre opening to open air.
        m.link(room, OUTSIDE, 0.0, -hy, 2.0);
        m.el(Kind::Slab, "floor");
        let (fa, fb, sort) = k.floor;
        let g = 0.9;
        for i in 0..ceil(2.0 * hx / g) as i64 {
            for j in 0..ceil(2.0 * hy / g) as i64 {
                let on = match sort { memory::Floor::Plain => false, memory::Floor::Stripe => i % 2 == 0, memory::Floor::Dots => i % 3 == 0 && j % 3 == 0, memory::Floor::Diamond => (i + j) % 4 == 0 || (i - j) % 4 == 0, _ => (i + j) % 2 == 0 };
                let (a, b) = (-hx + i as f64 * g, -hy + j as f64 * g);
                m.cube(if on { fb } else { fa }, a, b, -0.2, min(a + g, hx), min(b + g, hy), 0.0);
            }
        }
        let t = 0.12;
        let mut walls = vec![(p2(hx, -hy), p2(hx, hy)), (p2(-hx, hy), p2(-hx, -hy))];
        let mut taken: memory::Taken = vec![(p2(0.0, -hy), 1.8)];
        if hx + 2.0 * hy > 76.2 {
            // In a deep hall the central front opening alone is too far.
            // Use the same positions for wall gaps, route links and clearances.
            for y in [-hy, hy] {
                for x in [-hx / 2.0, hx / 2.0] {
                    m.link(room, OUTSIDE, x, y, 2.0);
                    taken.push((p2(x, y), 1.8));
                }
            }
            let d = hx / 2.0;
            for (a, b) in [(-hx, -d - 1.0), (-d + 1.0, -1.0), (1.0, d - 1.0), (d + 1.0, hx)] {
                walls.push((p2(a, -hy), p2(b, -hy)));
            }
            for (a, b) in [(hx, d + 1.0), (d - 1.0, -d + 1.0), (-d - 1.0, -hx)] {
                walls.push((p2(a, hy), p2(b, hy)));
            }
        } else {
            if hx + 2.0 * hy > crate::services::common_path(Occ::Assembly) {
                m.link(room, OUTSIDE, 0.0, hy, 2.0);
                taken.push((p2(0.0, hy), 1.8));
                walls.push((p2(hx, hy), p2(1.0, hy)));
                walls.push((p2(-1.0, hy), p2(-hx, hy)));
            } else {
                walls.push((p2(hx, hy), p2(-hx, hy)));
            }
            walls.push((p2(-hx, -hy), p2(-1.0, -hy)));
            walls.push((p2(1.0, -hy), p2(hx, -hy)));
        }
        for (a, b) in walls {
            m.el(Kind::Wall, "wall");
            let l = along(a, b);
            m.block(k.wall.1, &l, 0.0, l.l, -t, 0.0, 0.0, 1.05);
            m.block(k.wall.0, &l, 0.0, l.l, -t, 0.0, 1.05, h);
        }
        m.el(Kind::Slab, "ceiling");
        m.cube(Mat::Ceiling, -hx, -hy, h, hx, hy, h + 0.15);
        let n = |a: usize| [Mat::Citrus, Mat::Coral, Mat::Lagoon, Mat::Lime, Mat::Aqua, Mat::Violet][a % 6];
        let c = rng.below(6);
        let at = memory::At { x: hx - aisle - 0.05, y: hy - aisle - 0.05, h, col: [n(c), n(c + 2), n(c + 3)] };
        (k.draw)(m, &at, &mut taken, rng);
        m.el(Kind::Ornament, "ceiling lamp");
        // A room that brings its own roof brings its own lamps.
        if gallery { m.place(0.0, 0.0, 0.0, 0.0); x += hx + 0.4; continue; }
        let s = if k.light == memory::Light::Stars { 1.7 } else { 2.6 };
        for i in 0..ceil(2.0 * hx / s) as i64 {
            for j in 0..ceil(2.0 * hy / s) as i64 {
                let (a, b) = (-hx + (i as f64 + 0.5) * 2.0 * hx / ceil(2.0 * hx / s), -hy + (j as f64 + 0.5) * 2.0 * hy / ceil(2.0 * hy / s));
                match k.light {
                    memory::Light::Stars => m.lathe(Mat::Lamp, a, b, &[(0.0, h - 0.02), (0.045, h - 0.016), (0.05, h)], 12, 0.0, TAU, 1),
                    memory::Light::Strips => m.cube(Mat::Lamp, a - 0.6, b - 0.05, h - 0.05, a + 0.6, b + 0.05, h - 0.01),
                    _ => m.lathe(Mat::Lamp, a, b, &[(0.0, h - 0.08), (0.2, h - 0.06), (0.22, h)], 16, 0.0, TAU, 1),
                }
            }
        }
        m.place(0.0, 0.0, 0.0, 0.0);
let eye = if h > 12.0 { 7.5 } else { min(h - 0.5, 2.15) };
        crate::complex::stand(m, &format!("In the {}", k.name), p3(x - hx * 0.86, -hy + 0.45, eye), p2(x + hx * 0.3, hy * 0.45));
        crate::complex::stand(m, &format!("Back in the {}", k.name), p3(x + hx * 0.88, hy - 0.5, eye), p2(x - hx * 0.3, -hy * 0.4));
        x += hx + 0.4;
    }
    // Independent washrooms at the end of the row. Each has a toilet and
    // basin and its own outside entrance. Service space adds no visitor load.
    let demand = crate::services::water(m, Occ::Assembly);
    for i in 0..max(demand.wc, demand.lav) as usize {
        let a = x + 0.4 + i as f64 * 2.6;
        let room = m.space("washroom", a, 0.0, a + 2.4, 2.6, 3.0, 0.0, false);
        m.link(room, OUTSIDE, a + 1.2, 0.0, 1.0);
        m.el(Kind::Slab, "washroom floor and roof");
        m.cube(Mat::Ceramic, a, 0.0, -0.2, a + 2.4, 2.6, 0.0);
        m.cube(Mat::Ceiling, a, 0.0, 3.0, a + 2.4, 2.6, 3.15);
        m.el(Kind::Wall, "washroom walls");
        m.cube(Mat::Partition, a, 0.0, 0.0, a + 0.1, 2.6, 3.0);
        m.cube(Mat::Partition, a + 2.3, 0.0, 0.0, a + 2.4, 2.6, 3.0);
        m.cube(Mat::Partition, a + 0.1, 2.5, 0.0, a + 2.3, 2.6, 3.0);
        m.cube(Mat::Partition, a + 0.1, 0.0, 0.0, a + 0.7, 0.1, 3.0);
        m.cube(Mat::Partition, a + 1.7, 0.0, 0.0, a + 2.3, 0.1, 3.0);
        m.cube(Mat::Partition, a + 0.7, 0.0, 2.2, a + 1.7, 0.1, 3.0);
        // Park the leaf against the left jamb. Walkers collide with the
        // exported mesh, so the recorded one-metre opening must be clear.
        m.el(Kind::Door, "washroom door");
        m.cube(Mat::Whitewash, a + 0.65, 0.1, 0.0, a + 0.7, 1.1, 2.2);
        m.bath(a + 0.5, 1.8, 0.0);
        top = max(top, 3.15);
    }
    m.look_at_rooms(top);
    top
}
