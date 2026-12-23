//! Bridges of every kind: a line to follow, a structure to carry it, a mast,
//! a use for the deck and an edge. Any of them works with any other.

use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;
use crate::shell::*;

const LINES: &[Move] = &[
    ("straight-line", "Straight", 0), ("arc-line", "Curved in plan", 1), ("ess-line", "S-curve in plan", 1), ("hump", "Humped", 1),
    ("waves", "Rising and falling", 2), ("ring-line", "Through a ring", 2), ("crossing", "Two decks that cross", 2), ("spiral-line", "Spiral ends", 2),
];
const CARRIES: &[Move] = &[
    ("fan-stays", "Fan of stays", 1), ("harp-stays", "Harp of stays", 1), ("suspension", "Suspension cables", 1), ("through-arch", "Arch over the deck", 1),
    ("basket", "Arches that lean together", 1), ("deck-arch", "Arch under the deck", 1), ("leaf-arch", "One arch from side to side", 2), ("truss", "Box truss", 0),
    ("helix", "Double helix", 2), ("beam", "Beam on sculpted piers", 0), ("viaduct", "Masonry arches", 0), ("wings", "Ribs like wings", 2),
    ("web", "Net of rings and cables", 2), ("roots", "Living roots", 2),
];
const MASTS: &[Move] = &[
    ("mast-a", "A-shaped mast", 0), ("mast-h", "H-shaped mast", 0), ("mast-needle", "Single needle", 0), ("mast-wye", "Upturned Y", 1), ("mast-diamond", "Diamond", 1),
    ("mast-ring", "Standing ring", 2), ("mast-lean", "Leaning mast", 2), ("mast-sail", "Sail", 2), ("mast-horns", "Two horns", 2), ("mast-cross", "Crossed legs", 1),
];
const DECKS: &[Move] = &[
    ("road-deck", "Road", 0), ("foot-deck", "Footbridge", 0), ("garden-deck", "Garden", 1), ("house-deck", "Lined with houses", 2),
    ("double-deck", "Road over rail", 1), ("tube-deck", "Glazed tube", 1), ("rail-deck", "Railway", 0), ("market-deck", "Roofed market", 1),
];
const EDGES: &[Move] = &[("rails", "Rails", 0), ("glass-edge", "Glass", 0), ("fins-edge", "Waving fins", 1), ("mesh-edge", "Net", 0), ("planted-edge", "Planted", 1), ("lamps-edge", "Line of light", 0)];
const MADE: &[Move] = &[("white-steel", "White steel", 0), ("steel", "Bare steel", 0), ("red-steel", "Red steel", 0), ("concrete", "Concrete", 0), ("stone", "Pale stone", 0), ("wood", "Timber", 0), ("bronze", "Bronze", 0), ("black-steel", "Black steel", 0)];
const MATS: [Mat; 8] = [Mat::Whitewash, Mat::Steel, Mat::RedPaint, Mat::Concrete, Mat::Limestone, Mat::Timber, Mat::Bronze, Mat::DarkMetal];

pub const GRAMMAR: Grammar = Grammar {
    id: "bridge", name: "Bridge",
    families: &[("Line", LINES), ("Structure", CARRIES), ("Mast", MASTS), ("Deck", DECKS), ("Edge", EDGES), ("Material", MADE)],
};

/// What suits what.
fn fit(p: &Vec<usize>, span: f64) -> f64 {
    let (line, carry, deck, mat) = (p[0], p[1], p[3], p[5]);
    let mut s = 0.0;
    let heavy = deck == 0 || deck == 4 || deck == 6;
    // Trains and lorries do not climb waves.
    if heavy && (line == 3 || line == 4 || line == 7) {
        s -= 7.0;
    }
    // Arches of masonry stand under a line that keeps its level.
    if carry == 10 && line > 3 {
        s -= 12.0;
    }
    if line == 5 && [2, 3, 4, 5, 6].contains(&carry) || line == 6 && [2, 5, 7, 8, 12, 13].contains(&carry) {
        s -= 7.0;
    }
    if (line == 1 || line == 2 || line == 7) && (carry == 2 || carry == 5) {
        s -= 5.0;
    }
    // Stone arches are of stone, and roots of wood.
    s += match (carry, mat) {
        (10, 3) | (10, 4) => 3.0,
        (10, _) => -6.0,
        (13, 5) => 3.0,
        (13, _) => -6.0,
        (9, 3) | (5, 3) => 1.5,
        (_, 4) => -5.0,
        (_, 5) => if span > 160.0 { -5.0 } else { 0.0 },
        _ => 0.0,
    };
    if carry == 13 && deck != 1 || (carry == 8 || carry == 12) && deck != 1 && deck != 5 {
        s -= 6.0;
    }
    if deck == 5 && carry == 7 || deck == 3 && (carry == 7 || carry == 13) {
        s -= 4.0;
    }
    if line == 6 && heavy && span < 230.0 {
        s -= 6.0;
    }
    if span > 420.0 && [3, 5, 7, 8, 11, 12, 13].contains(&carry) {
        s -= 5.0;
    }
    if span < 120.0 && carry == 2 {
        s -= 2.0;
    }
    s
}

struct Site {
    span: f64,
    wide: f64,
    high: f64,
    mat: Mat,
}

/// A mast, from the ground to `top`. Returns where stays hold on, from low
/// to high, for the left and the right plane.
fn mast(m: &mut Model, kind: usize, s: &Site, o: V3, side: V3, on: V3, top: f64) -> Vec<(V3, V3)> {
    m.el(Kind::Column, "mast");
    let mat = s.mat;
    let up = p3(0.0, 0.0, 1.0);
    let w = s.wide * 0.5 + 2.0 + s.span * 0.006;
    let r = max(0.5, (top - o.z) * 0.02);
    let at = |x: f64, y: f64, z: f64| add(p3(o.x, o.y, 0.0), add(mul(side, x), add(mul(on, y), mul(up, z))));
    let deck = o.z;
    let foot = -2.0;
    let leg = |m: &mut Model, pts: Vec<V3>, fat: f64| pipe(m, mat, &pts, &|t| r * fat * (1.35 - 0.75 * t), 10);
    let mut grip = Vec::new();
    let waist = deck + (top - deck) * 0.55;
    match kind {
        0 | 3 => {
            // Two legs that meet, with a stem on top for the Y.
            let meet = if kind == 0 { top } else { waist };
            for q in [-1.0, 1.0] {
                leg(m, vec![at(q * w * 1.25, 0.0, foot), at(q * w, 0.0, deck), at(q * 0.3, 0.0, meet)], 1.0);
            }
            if kind == 3 {
                leg(m, vec![at(0.0, 0.0, meet - r), at(0.0, 0.0, top)], 1.3);
            }
            pipe(m, mat, &vec![at(-w, 0.0, deck - 1.5), at(w, 0.0, deck - 1.5)], &|_| r * 0.8, 8);
            for i in 0..9 {
                let z = lerp(max(meet - (top - deck) * 0.25, deck), top, i as f64 / 8.0);
                let x = if z > meet { 0.0 } else { w * (meet - z) / (meet - deck) };
                grip.push((at(-x, 0.0, z), at(x, 0.0, z)));
            }
        }
        1 | 9 => {
            for q in [-1.0, 1.0] {
                if kind == 1 {
                    leg(m, vec![at(q * w * 1.1, 0.0, foot), at(q * w, 0.0, deck), at(q * w * 0.92, 0.0, top)], 1.0);
                } else {
                    leg(m, vec![at(q * w * 1.3, 0.0, foot), at(q * w, 0.0, deck), at(-q * w * 0.8, 0.0, top)], 1.0);
                }
            }
            for t in if kind == 1 { [-0.03, 0.5, 0.97] } else { [-0.03, 0.18, 0.97] } {
                let z = lerp(deck, top, t);
                let x = if kind == 1 { w * (1.0 - 0.08 * t) } else { w * (1.0 - 1.8 * t) };
                pipe(m, mat, &vec![at(-x, 0.0, z), at(x, 0.0, z)], &|_| r * 0.7, 8);
            }
            for i in 0..9 {
                let t = lerp(0.62, 1.0, i as f64 / 8.0);
                let x = if kind == 1 { w * (1.0 - 0.08 * t) } else { w * (1.8 * t - 1.0) };
                grip.push((at(-x, 0.0, lerp(deck, top, t)), at(x, 0.0, lerp(deck, top, t))));
            }
        }
        4 => {
            for q in [-1.0, 1.0] {
                leg(m, vec![at(q * 1.5, 0.0, foot), at(q * w, 0.0, deck), at(q * w * 0.8, 0.0, deck + (top - deck) * 0.15), at(0.0, 0.0, waist), at(0.0, 0.0, top)], 1.0);
            }
            pipe(m, mat, &vec![at(-w, 0.0, deck - 1.5), at(w, 0.0, deck - 1.5)], &|_| r * 0.9, 8);
            for i in 0..9 {
                let z = lerp(waist, top, i as f64 / 8.0);
                grip.push((at(0.0, 0.0, z), at(0.0, 0.0, z)));
            }
        }
        5 => {
            // The deck goes through a ring that stands on the water.
            let h = (top - foot) * 0.5;
            let mut ring = Vec::new();
            for i in 0..49 {
                let a = i as f64 / 48.0 * TAU;
                ring.push(at(max(w * 1.15, h * 0.72) * sin(a), 0.0, foot + h - h * cos(a)));
            }
            pipe(m, mat, &ring, &|_| r * 1.3, 12);
            for i in 0..9 {
                let k = 14 + i;
                grip.push((ring[48 - k], ring[k]));
            }
        }
        6 | 2 => {
            // A needle stands in the middle or beside the deck, and may lean.
            let lean = if kind == 6 { (top - deck) * 0.42 } else { 0.0 };
            let x = if kind == 6 { 0.0 } else { w };
            let mut pts = Vec::new();
            for i in 0..13 {
                let t = i as f64 / 12.0;
                pts.push(at(x, lean * (0.25 * t + 0.75 * t * t) - lean * 0.1, lerp(foot, top, t)));
            }
            pipe(m, mat, &pts, &|t| r * (2.2 - 1.8 * t), 12);
            if kind == 6 {
                pipe(m, mat, &vec![at(-w, 0.0, deck - 1.5), at(w, 0.0, deck - 1.5)], &|_| r, 8);
            }
            for i in 0..9 {
                let q = mix(pts[6], pts[12], i as f64 / 8.0);
                grip.push((q, q));
            }
        }
        7 => {
            // A sail: a curved leading edge with a skin of fins behind it.
            let edge = |t: f64| at(-w, -(top - deck) * 0.3 * sin(PI * t) * (1.0 - 0.4 * t), lerp(foot, top, t));
            let mut pts = Vec::new();
            for i in 0..17 {
                pts.push(edge(i as f64 / 16.0));
            }
            pipe(m, mat, &pts, &|t| r * (1.7 - 1.1 * t), 10);
            for i in 0..22 {
                let t = lerp(0.24, 0.98, i as f64 / 21.0);
                let a = edge(t);
                let b = at(-w, (top - deck) * 0.3 * (1.0 - t), a.z + (top - deck) * 0.02);
                m.bar(mat, a, b, 0.12, (top - deck) * 0.022);
            }
            pipe(m, mat, &vec![at(-w, (top - deck) * 0.3, deck - 1.0), at(-w, 0.0, top)], &|_| r * 0.5, 8);
            for i in 0..9 {
                let q = edge(lerp(0.6, 1.0, i as f64 / 8.0));
                grip.push((q, q));
            }
        }
        _ => {
            for q in [-1.0, 1.0] {
                let mut pts = Vec::new();
                for i in 0..13 {
                    let t = i as f64 / 12.0;
                    pts.push(at(q * (w + (top - deck) * 0.22 * t * t + 1.5 * (1.0 - t)), 0.0, lerp(foot, top, t)));
                }
                pipe(m, mat, &pts, &|t| r * (1.8 - 1.5 * t), 10);
                if q < 0.0 {
                    for i in 0..9 {
                        let a = mix(pts[6], pts[12], i as f64 / 8.0);
                        let b = add(a, mul(side, 2.0 * dot(sub(o, a), side)));
                        grip.push((a, b));
                    }
                }
            }
            pipe(m, mat, &vec![at(-w, 0.0, deck - 1.5), at(w, 0.0, deck - 1.5)], &|_| r * 0.9, 8);
        }
    }
    m.el(Kind::Footing, "mast foot");
    m.drum(Mat::Concrete, o.x, o.y, w * 1.45, -4.0, 1.4, 28);
    grip
}

/// The surface that people and trains use, with what stands on it.
fn deck(m: &mut Model, d: &Spine, use_: usize, edge: usize, s: &Site, rng: &mut Rng) {
    let w = s.wide * 0.5;
    let l = d.long();
    let thick = max(0.6, s.span * 0.006 + w * 0.07);
    m.el(Kind::Slab, "deck");
    let body = if s.mat == Mat::Timber || s.mat == Mat::Limestone { s.mat } else if use_ == 1 { Mat::Steel } else { Mat::Concrete };
    sweep(m, body, d, &|_| vec![(-w, -0.25), (-w * 0.55, -thick), (w * 0.55, -thick), (w, -0.25), (w, 0.0), (-w, 0.0)], 0);
    let strip = |m: &mut Model, mat: Mat, a: f64, b: f64, z: f64| sweep(m, mat, d, &|_| slab(a, z - 0.12, b, z), 0);
    m.el(Kind::Road, "surface");
    match use_ {
        0 | 4 => {
            strip(m, Mat::Asphalt, -w + 2.6, w - 2.6, 0.06);
            strip(m, Mat::Paving, -w + 0.2, -w + 2.6, 0.2);
            strip(m, Mat::Paving, w - 2.6, w - 0.2, 0.2);
            let mut q = 4.0;
            while q < l - 6.0 {
                for x in [-w * 0.38, 0.0, w * 0.38] {
                    let (a, b) = (d.point(q, x, 0.075), d.point(q + 3.0, x, 0.075));
                    m.bar(Mat::Whitewash, a, b, 0.16, 0.01);
                }
                q += 9.0;
            }
        }
        6 => {
            strip(m, Mat::Stone, -w + 0.6, w - 0.6, 0.1);
            for c in [-w * 0.45, w * 0.45] {
                for r in [-0.72, 0.72] {
                    strip(m, Mat::Steel, c + r - 0.05, c + r + 0.05, 0.42);
                }
                let mut q = 1.0;
                while q < l {
                    m.bar(Mat::Concrete, d.point(q, c - 1.3, 0.17), d.point(q, c + 1.3, 0.17), 0.26, 0.16);
                    q += 1.4;
                }
            }
        }
        2 => {
            strip(m, Mat::Grass, -w + 0.3, w - 0.3, 0.12);
            // Paths wind through beds and trees.
            for k in [0.0, PI] {
                let path = Spine::path(120, &|t| d.point(t * l, (w - 2.6) * 0.7 * sin(t * l / 26.0 + k), 0.16));
                sweep(m, Mat::Paving, &path, &|_| slab(-1.4, -0.06, 1.4, 0.0), 0);
            }
        }
        _ => strip(m, if use_ == 1 && s.mat != Mat::Limestone { Mat::Timber } else { Mat::Paving }, -w + 0.15, w - 0.15, 0.06),
    }
    if use_ == 4 {
        // Trains run in a truss below the road.
        m.el(Kind::Beam, "lower deck");
        let h = 7.0;
        sweep(m, Mat::Concrete, d, &|_| slab(-w * 0.8, -h - 0.5, w * 0.8, -h), 0);
        let n = max(4.0, ceil(l / 9.0)) as usize;
        for i in 0..n {
            let (a, b) = (l * i as f64 / n as f64, l * (i + 1) as f64 / n as f64);
            for x in [-w * 0.8, w * 0.8] {
                m.bar(s.mat, d.point(a, x, -h), d.point((a + b) * 0.5, x, -thick), 0.4, 0.4);
                m.bar(s.mat, d.point((a + b) * 0.5, x, -thick), d.point(b, x, -h), 0.4, 0.4);
            }
        }
        for x in [-w * 0.8, w * 0.8] {
            sweep(m, s.mat, d, &|_| slab(x - 0.3, -h - 0.7, x + 0.3, -h + 0.1), 0);
        }
    }
    // What stands on it.
    if use_ == 0 || use_ == 4 {
        let mut q = rng.range(5.0, 20.0);
        while q < l - 8.0 {
            for (x, way) in [(-w * 0.55, -1.0), (-w * 0.19, -1.0), (w * 0.19, 1.0), (w * 0.55, 1.0)] {
                if rng.chance(0.5) {
                    let (o, _, _, on) = d.frame(q + rng.range(0.0, 8.0));
                    let (_, side, _, _) = d.frame(q);
                    // Traffic keeps to the right.
                    let at = add(o, add(mul(side, x), p3(0.0, 0.0, 0.08)));
                    crate::city::traffic(m, at, p2(-on.x * way, -on.y * way), rng);
                }
            }
            q += 24.0;
        }
    }
    if use_ == 2 {
        m.el(Kind::Tree, "bridge garden");
        let mut q = 6.0;
        while q < l - 6.0 {
            let x = -(w - 2.0) * sin(q / 26.0) * if rng.chance(0.5) { 0.9 } else { -0.35 };
            let o = d.point(q, x, 0.1);
            if rng.chance(0.55) {
                m.tree(o.x, o.y, o.z, rng.range(4.0, 8.0), 0, rng);
            } else {
                bush(m, o, rng.range(0.6, 1.4), rng);
            }
            q += 5.5;
        }
    }
    if use_ == 3 {
        // Houses on both sides leave a street between them.
        m.el(Kind::Wall, "bridge houses");
        let deep = w * 0.56;
        let mut q = 5.0;
        while q < l - 9.0 {
            let long = rng.range(6.0, 10.0);
            for sgn in [-1.0, 1.0] {
                if q > l * 0.47 && q < l * 0.53 {
                    continue;
                }
                let h = rng.range(6.0, 12.5);
                let wall = [Mat::Plaster, Mat::Whitewash, Mat::Limestone, Mat::ClayTile, Mat::Brick][rng.below(5)];
                m.tint = rng.range(-90.0, 90.0) as i8;
                let c = |u: f64, x: f64, z: f64| d.point(q + u, sgn * x, z);
                let (x0, x1) = (w - deep, w + 0.9);
                m.hexa(wall, order([c(0.0, x0, 0.0), c(long, x0, 0.0), c(long, x1, 0.0), c(0.0, x1, 0.0), c(0.0, x0, h), c(long, x0, h), c(long, x1, h), c(0.0, x1, h)], sgn > 0.0));
                m.tint = 0;
                let ridge = h + deep * 0.36;
                let (xm, o) = ((x0 + x1) * 0.5, 0.45);
                for (e, f) in [(x0 - o, xm), (x1 + o, xm)] {
                    let (a, b, g, k) = (c(-0.1, e, h - 0.15), c(long + 0.1, e, h - 0.15), c(long + 0.1, f, ridge), c(-0.1, f, ridge));
                    m.quad(Mat::ClayTile, a, b, g, k);
                    m.quad(Mat::ClayTile, b, a, k, g);
                }
                for u in [0.0, long] {
                    m.tri(wall, c(u, x0, h), c(u, x1, h), c(u, xm, ridge));
                    m.tri(wall, c(u, x1, h), c(u, x0, h), c(u, xm, ridge));
                }
                let n = (long / 2.6) as usize;
                for f in 0..(h / 3.0) as usize {
                    for i in 0..n {
                        let u = long * (i as f64 + 0.5) / n as f64;
                        for (x, e) in [(x0, -0.05), (x1, 0.05)] {
                            let z = f as f64 * 3.0 + 0.9;
                            m.bar(if (i + f) % 5 == 0 { Mat::Lamp } else { Mat::Glazing }, c(u - 0.5, x + e, z + 0.75), c(u + 0.5, x + e, z + 0.75), 0.08, 1.4);
                        }
                    }
                }
            }
            q += long + 0.15;
        }
    }
    if use_ == 5 {
        // A glazed tube around the way.
        let r = w * 1.05;
        let n = max(8.0, l / 3.0) as usize;
        let sh = Shell::new(n, 18, true, &|u, v| d.point(u * l, r * cos(v * TAU), r * 0.82 + r * sin(-v * TAU)));
        skin(m, &sh, [0, 1, 2, 5][rng.below(4)], &Look { frame: s.mat, metal: Mat::Steel, glass: Mat::Glass, deep: 0.3, seed: rng.next() }, &all);
    }
    if use_ == 7 {
        m.el(Kind::Roof, "market roof");
        let k = rng.range(0.08, 0.16);
        let n = max(8.0, l / 2.5) as usize;
        let roof = |u: f64, v: f64, e: f64| d.point(u * l, lerp(-w - 1.2, w + 1.2, v), 6.5 + e + 1.4 * sin(u * l * k) + 1.6 * sin(PI * v));
        for (a, b, e) in [(0.0, 1.0, 0.25), (1.0, 0.0, 0.0)] {
            m.grid(if e > 0.0 { Mat::GlazedTile } else { Mat::Oak }, &grid_of(n, 10, &|u, v| roof(u, lerp(b, a, v), e)), false, 1);
        }
        let n = max(2.0, l / 8.0) as usize;
        for i in 0..n + 1 {
            for x in [-w + 0.8, w - 0.8] {
                let q = l * i as f64 / n as f64;
                m.limb(Mat::Oak, d.point(q, x, 0.0), add(roof(i as f64 / n as f64, if x < 0.0 { 0.1 } else { 0.9 }, 0.0), p3(0.0, 0.0, 0.1)), 0.2, 0.16, 7);
            }
            if i < n {
                for x in [-w * 0.55, w * 0.55] {
                    let q = l * (i as f64 + 0.5) / n as f64;
                    m.tint = rng.range(-90.0, 90.0) as i8;
                    m.bar([Mat::Fabric, Mat::ClayTile, Mat::Felt, Mat::SignBlue][rng.below(4)], d.point(q - 2.2, x, 2.7), d.point(q + 2.2, x, 2.7), 2.6, 0.12);
                    m.bar(Mat::Timber, d.point(q - 2.0, x, 0.5), d.point(q + 2.0, x, 0.5), 1.4, 0.9);
                    m.tint = 0;
                }
            }
        }
    }
    // The edge, which is a guard everywhere.
    if use_ == 5 {
        return;
    }
    m.el(Kind::Railing, "guard");
    m.check("guard.height", 1.15, 1.067, false);
    for x in [-w + 0.12, w - 0.12] {
        let rail = |m: &mut Model, mat: Mat, z: f64, t: f64| sweep(m, mat, d, &|_| slab(x - t, z - t, x + t, z + t), 0);
        rail(m, if edge == 5 { Mat::Lamp } else { s.mat }, 1.15, 0.05);
        let step = [1.6, 2.4, 0.9, 1.6, 2.4, 1.6][edge] * max(1.0, l / 420.0);
        let n = (l / step) as usize;
        match edge {
            0 | 3 | 5 => {
                for z in [0.3, 0.58, 0.86] {
                    rail(m, Mat::Steel, z, 0.018);
                }
            }
            1 => sweep(m, Mat::Glass, d, &|_| slab(x - 0.012, 0.1, x + 0.012, 1.1), 0),
            4 => sweep(m, Mat::Concrete, d, &|_| slab(x - 0.35, 0.0, x + 0.35, 0.55), 0),
            _ => {}
        }
        for i in 0..n {
            let q = (i as f64 + 0.5) * l / n as f64;
            if edge == 2 {
                let h = 1.15 + 1.1 * (1.0 + sin(q * 0.11 + x)) * 0.5;
                m.bar(s.mat, d.point(q, x, -0.2), d.point(q, x * 1.0 + if x > 0.0 { 0.3 } else { -0.3 }, h), 0.05, 0.3);
            } else if edge == 3 {
                m.bar(Mat::Steel, d.point(q - 0.8, x, 0.1), d.point(q + 0.8, x, 1.15), 0.02, 0.02);
                m.bar(Mat::Steel, d.point(q - 0.8, x, 1.15), d.point(q + 0.8, x, 0.1), 0.02, 0.02);
            } else {
                m.bar(s.mat, d.point(q, x, 0.0), d.point(q, x, 1.15), 0.05, 0.05);
            }
            if edge == 4 && i % 2 == 0 {
                bush(m, d.point(q, x, 0.5), rng.range(0.4, 0.75), rng);
            }
        }
    }
    if use_ != 5 && use_ != 7 {
        m.el(Kind::Furniture, "lamps");
        let n = max(1.0, l / 32.0) as usize;
        let h = if use_ == 1 || use_ == 2 { 4.2 } else { 9.0 };
        for i in 0..n {
            let q = (i as f64 + 0.5) * l / n as f64;
            let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = sgn * (w - 0.5);
            m.limb(Mat::DarkMetal, d.point(q, x, 0.0), d.point(q, x, h), 0.1, 0.06, 6);
            m.bar(Mat::DarkMetal, d.point(q, x, h), d.point(q, x - sgn * h * 0.2, h + 0.1), 0.1, 0.1);
            m.bar(Mat::Lamp, d.point(q, x - sgn * h * 0.14, h - 0.02), d.point(q, x - sgn * h * 0.22, h), 0.25, 0.08);
        }
    }
}

/// The corners of a box, turned the right way out.
fn order(p: [V3; 8], flip: bool) -> [V3; 8] {
    if flip { [p[1], p[0], p[3], p[2], p[5], p[4], p[7], p[6]] } else { p }
}

fn grid_of(rows: usize, cols: usize, f: &dyn Fn(f64, f64) -> V3) -> Vec<Vec<V3>> {
    let mut g = Vec::new();
    for i in 0..rows + 1 {
        let mut row = Vec::new();
        for j in 0..cols + 1 {
            row.push(f(i as f64 / rows as f64, j as f64 / cols as f64));
        }
        g.push(row);
    }
    g
}

/// A pier from the ground to the deck.
fn pier(m: &mut Model, s: &Site, d: &Spine, q: f64, sort: usize) {
    let (o, side, _, on) = d.frame(q);
    let top = o.z - max(0.6, s.span * 0.006 + s.wide * 0.035);
    if top < 1.0 {
        return;
    }
    m.el(Kind::Column, "pier");
    let mat = if s.mat == Mat::RedPaint || s.mat == Mat::Bronze || s.mat == Mat::Timber { Mat::Concrete } else { s.mat };
    let w = s.wide * 0.5;
    let at = |x: f64, y: f64, z: f64| add(p3(o.x, o.y, z), add(mul(side, x), mul(on, y)));
    let r = max(0.35, w * 0.12);
    match sort % 4 {
        0 => {
            for x in [-1.0, 1.0] {
                pipe(m, mat, &vec![at(0.0, 0.0, -3.0), at(x * w * 0.12, 0.0, top * 0.45), at(x * w * 0.6, 0.0, top)], &|t| r * (1.5 - 0.6 * t), 10);
            }
        }
        1 => {
            // A trunk that opens like a tree.
            pipe(m, mat, &vec![at(0.0, 0.0, -3.0), at(0.0, 0.0, top * 0.6)], &|t| r * (1.8 - 0.4 * t), 12);
            for (x, y) in [(-0.7, -0.5), (0.7, -0.5), (-0.7, 0.5), (0.7, 0.5)] {
                pipe(m, mat, &vec![at(0.0, 0.0, top * 0.55), at(x * w * 0.4, y * w * 0.4, top * 0.82), at(x * w, y * w, top)], &|t| r * (1.1 - 0.6 * t), 8);
            }
        }
        2 => sweep(m, mat, &Spine::new(vec![at(0.0, 0.0, -3.0), at(0.0, 0.0, top * 0.5), at(0.0, 0.0, top * 0.85), at(0.0, 0.0, top)], &|_| on), &|t| {
            let k = w * (0.34 + 0.46 * t * t * t);
            vec![(-k, -r), (k, -r), (k, r), (-k, r)]
        }, 0),
        _ => {
            for y in [-1.0, 1.0] {
                for x in [-0.45, 0.45] {
                    pipe(m, mat, &vec![at(x * w, y * r * 0.4, -3.0), at(x * w, y * top * 0.24, top)], &|_| r * 0.7, 10);
                }
            }
        }
    }
}

/// An arch between two distances along the deck. `lean` moves its middle to
/// the side, and `from` and `to` are its feet beside the deck.
fn arch(m: &mut Model, s: &Site, d: &Spine, q: [f64; 2], from: f64, to: f64, lean: f64, rise: f64, below: f64) -> Vec<V3> {
    let (a, b) = (d.point(q[0], from, -below), d.point(q[1], to, -below));
    let (_, side, _, _) = d.frame((q[0] + q[1]) * 0.5);
    let mut pts = Vec::new();
    for i in 0..41 {
        let t = i as f64 / 40.0;
        let k = 4.0 * t * (1.0 - t);
        pts.push(add(mix(a, b, t), add(mul(side, lean * k), p3(0.0, 0.0, rise * k))));
    }
    m.el(Kind::Beam, "arch");
    let r = max(0.35, (q[1] - q[0]) * 0.008);
    pipe(m, s.mat, &pts, &|t| r * (1.5 - 0.6 * sin(PI * t)), 12);
    pts
}

pub fn build(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    span(m, text, wide, high, rng, true)
}

/// The bridge, with water and banks if `site` is set.
pub fn span(m: &mut Model, text: &str, span: f64, high: f64, rng: &mut Rng, site: bool) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &|p| fit(p, span), rng);
    let (line, carry, tower, use_, edge) = (p[0], p[1], p[2], p[3], p[4]);
    let wide = match use_ {
        0 => 21.0,
        1 => limit(span * 0.022, 3.6, 9.0),
        2 => limit(span * 0.07, 12.0, 26.0),
        3 => 24.0,
        4 => 23.0,
        5 => limit(span * 0.02, 4.4, 8.0),
        6 => 11.5,
        _ => 17.0,
    };
    let s = Site { span, wide, high, mat: MATS[p[5]] };
    let l = span * 1.5;
    let half = l * 0.5;
    let bend = span * rng.range(0.14, 0.24);
    let mut decks: Vec<Spine> = Vec::new();
    let steps = max(48.0, min(220.0, l / 4.0)) as usize;
    let climb = |t: f64, k: f64| high + k * 4.0 * t * (1.0 - t);
    let ring = max(span * 0.2, wide * 1.6);
    match line {
        1 => decks.push(Spine::path(steps, &|t| p3(lerp(-half, half, t), bend * (4.0 * t * (1.0 - t) - 0.5), climb(t, 0.0)))),
        2 => decks.push(Spine::path(steps, &|t| p3(lerp(-half, half, t), bend * 0.6 * sin(TAU * t), climb(t, 0.0)))),
        3 => decks.push(Spine::path(steps, &|t| p3(lerp(-half, half, t), 0.0, climb(t, l * 0.0125)))),
        4 => {
            // Never steeper than a ramp may be.
            let n = max(1.0, ceil(l / 160.0));
            let a = 0.07 * l / (TAU * n);
            decks.push(Spine::path(steps, &|t| p3(lerp(-half, half, t), 0.0, high + a * (1.0 - cos(TAU * n * t)))));
        }
        5 => {
            decks.push(Spine::path(steps / 2, &|t| p3(lerp(-half, -ring + wide * 0.3, t), 0.0, high)));
            decks.push(Spine::path(96, &|t| if t >= 1.0 { p3(ring, 0.0, high) } else { p3(ring * cos(TAU * t), ring * sin(TAU * t), high) }));
            decks.push(Spine::path(steps / 2, &|t| p3(lerp(ring - wide * 0.3, half, t), 0.0, high)));
        }
        6 => {
            for q in [1.0, -1.0] {
                // One passes over the other in the middle.
                let over = (q + 1.0) * 0.5 * min(max(7.5, high * 0.2), l * 0.022);
                decks.push(Spine::path(steps, &|t| p3(lerp(-half, half, t), q * (wide * 1.4 + bend * 0.5) * cos(PI * t), high + over * sin(PI * t) * sin(PI * t))));
            }
        }
        7 => {
            // The way winds up one turn at each end.
            let r = max(wide * 1.4, high * 2.1);
            let turn = |t: f64, e: f64| p3(e * (half * 0.62 + r * sin(TAU * t)), r - r * cos(TAU * t), lerp(high, 0.6, t));
            decks.push(Spine::path(steps + 160, &|t| {
                if t < 0.3 { turn(1.0 - t / 0.3, -1.0) } else if t > 0.7 { turn((t - 0.7) / 0.3, 1.0) } else { p3(lerp(-half * 0.62, half * 0.62, (t - 0.3) / 0.4), 0.0, high) }
            }));
        }
        _ => decks.push(Spine::path(steps, &|t| p3(lerp(-half, half, t), 0.0, high))),
    }
    let mut slope = 0.0;
    for d in decks.iter() {
        for i in 1..d.at.len() {
            let (a, b) = (d.at[i - 1], d.at[i]);
            slope = max(slope, (if b.z > a.z { b.z - a.z } else { a.z - b.z }) / max(dist2(p2(a.x, a.y), p2(b.x, b.y)), 1e-6));
        }
        deck(m, d, use_, edge, &s, rng);
    }
    if slope > 0.05 {
        m.check("ramp.slope", slope, 0.08334, true);
    }
    let sort = rng.below(4);
    let piers = |m: &mut Model, d: &Spine, a: f64, b: f64, gap: f64| {
        let n = max(1.0, ceil((b - a) / gap)) as usize;
        for i in 1..n {
            pier(m, &s, d, a + (b - a) * i as f64 / n as f64, sort);
        }
    };
    let steel = Mat::Steel;
    let thin = max(0.05, span * 0.00028);
    // Where each main span begins and ends.
    let count = decks.len();
    for (n, d) in decks.iter().enumerate() {
        let len_ = d.long();
        let around = line == 5 && n == 1;
        let approach = line == 5 && n != 1;
        let (a, b) = if line == 7 { (len_ * 0.33, len_ * 0.67) } else { (len_ * (1.0 / 6.0), len_ * (5.0 / 6.0)) };
        if approach || line == 7 {
            piers(m, d, if n == 0 { 0.0 } else { wide }, if line == 7 { a } else { len_ - if n == 0 { wide } else { 0.0 } }, max(18.0, high * 1.6));
            if line == 7 {
                piers(m, d, b, len_, max(18.0, high * 1.6));
            } else {
                continue;
            }
        }
        match carry {
            0 | 1 => {
                let top = high + max(14.0, span * if tower == 6 { 0.42 } else { 0.27 });
                let places: Vec<f64> = if around { vec![] } else if span < 190.0 || tower == 6 { vec![0.42] } else { vec![a / len_ + 0.04, b / len_ - 0.04] };
                if around {
                    // One mast in the middle holds the whole ring.
                    let grip = mast(m, 2, &Site { span, wide: -4.0 - span * 0.012, high, mat: s.mat }, p3(0.0, 0.0, high), p3(1.0, 0.0, 0.0), p3(0.0, 1.0, 0.0), high + span * 0.34);
                    m.el(Kind::Beam, "stays");
                    for i in 0..60 {
                        let g = grip[(i * 5) % 9].0;
                        cable(m, steel, g, d.point(len_ * i as f64 / 60.0, wide * 0.5, 0.0), thin);
                    }
                }
                for (k, t) in places.iter().enumerate() {
                    let (o, side, _, on) = d.frame(t * len_);
                    let grip = mast(m, tower, &s, o, side, if k == 0 { on } else { mul(on, -1.0) }, top);
                    m.el(Kind::Beam, "stays");
                    let reach = if places.len() > 1 { len_ * (0.5 - places[0]) * 0.97 } else { len_ * 0.4 };
                    let each = max(9.0, min(22.0, reach / 9.0)) as usize;
                    for i in 1..each + 1 {
                        let e = i as f64 / each as f64;
                        let h = if carry == 0 { 0.45 + 0.55 * e } else { e } * 8.0;
                        let g = min(h.floor(), 7.0) as usize;
                        let hold = (mix(grip[g].0, grip[g + 1].0, h - g as f64), mix(grip[g].1, grip[g + 1].1, h - g as f64));
                        for way in [-1.0, 1.0] {
                            let q = t * len_ + way * (6.0 + (reach - 6.0) * e);
                            if q < 0.0 || q > len_ {
                                continue;
                            }
                            cable(m, steel, hold.0, d.point(q, -wide * 0.5, 0.0), thin);
                            cable(m, steel, hold.1, d.point(q, wide * 0.5, 0.0), thin);
                        }
                    }
                }
                m.fact("Mast above deck", format!("{} m", (top - high) as i64));
            }
            2 => {
                let top = high + span * 0.11 + 8.0;
                let mut hold = Vec::new();
                let kind = if [2, 6, 7].contains(&tower) { 1 } else { tower };
                for t in [a, b] {
                    let (o, side, _, on) = d.frame(t);
                    hold.push(mast(m, kind, &s, o, side, on, top)[8]);
                }
                m.el(Kind::Beam, "main cables and hangers");
                let r = max(0.12, span * 0.0011);
                for e in 0..2 {
                    let x = if e == 0 { -wide * 0.5 } else { wide * 0.5 };
                    let g = |k: usize| if e == 0 { hold[k].0 } else { hold[k].1 };
                    let steps = 72;
                    let mut pts = Vec::new();
                    for i in 0..steps + 1 {
                        let q = len_ * i as f64 / steps as f64;
                        let (from, to, sag, t) = if q < a {
                            (d.point(0.0, x, 0.0), g(0), 0.03 * a, q / a)
                        } else if q > b {
                            (g(1), d.point(len_, x, 0.0), 0.03 * a, (q - b) / (len_ - b))
                        } else {
                            (g(0), g(1), top - high - 3.0, (q - a) / (b - a))
                        };
                        pts.push(add(mix(from, to, t), p3(0.0, 0.0, -4.0 * sag * t * (1.0 - t))));
                        if i % 2 == 0 && i > 0 && i < steps {
                            cable(m, steel, pts[i], d.point(q, x, 0.0), thin);
                        }
                    }
                    pipe(m, if s.mat == Mat::Concrete { steel } else { s.mat }, &pts, &|_| r, 8);
                }
                m.fact("Sag of the main cables", format!("1:{}", ((b - a) / (top - high - 3.0)) as i64));
            }
            3 | 4 => {
                let rise = (b - a) * rng.range(0.17, 0.23);
                let mut both = Vec::new();
                for x in [-1.0, 1.0] {
                    let w = x * (wide * 0.5 + 0.8);
                    let pts = arch(m, &s, d, [a, b], w, w, if carry == 4 { -w * 0.82 } else { 0.0 }, rise, 0.0);
                    m.el(Kind::Beam, "hangers");
                    for i in 2..39 {
                        cable(m, steel, pts[i], d.point(lerp(a, b, i as f64 / 40.0), x * wide * 0.5, 0.0), thin);
                        if carry == 4 && i % 2 == 0 {
                            cable(m, steel, pts[i], d.point(lerp(a, b, (i as f64 + 3.0) / 40.0), x * wide * 0.5, 0.0), thin);
                        }
                    }
                    both.push(pts);
                }
                m.el(Kind::Beam, "cross braces");
                for i in 0..9 {
                    let k = 8 + i * 3;
                    m.limb(s.mat, both[0][k], both[1][k], wide * 0.012 + 0.12, wide * 0.012 + 0.12, 8);
                }
                for q in [a, b] {
                    pier(m, &s, d, q, 2);
                }
                piers(m, d, 0.0, a, 40.0);
                piers(m, d, b, len_, 40.0);
            }
            5 => {
                let rise = min(high * 0.9, (b - a) * 0.24);
                let below = high * 0.98;
                let mut both = Vec::new();
                for x in [-1.0, 1.0] {
                    both.push(arch(m, &s, d, [a, b], x * wide * 0.5, x * wide * 0.5, -x * wide * 0.12, below + 0.0 - (high - rise) * 0.05 - s.span * 0.008, below));
                }
                m.el(Kind::Column, "spandrel columns");
                for i in 1..20 {
                    let k = i * 2;
                    for e in 0..2 {
                        let x = if e == 0 { -1.0 } else { 1.0 };
                        let q = d.point(lerp(a, b, k as f64 / 40.0), x * wide * 0.4, -0.5);
                        if q.z - both[e][k].z > 1.0 {
                            m.limb(s.mat, both[e][k], q, wide * 0.018 + 0.15, wide * 0.018 + 0.15, 8);
                        }
                    }
                    m.limb(s.mat, both[0][k], both[1][k], wide * 0.015 + 0.1, wide * 0.015 + 0.1, 8);
                }
                piers(m, d, 0.0, a, 24.0);
                piers(m, d, b, len_, 24.0);
            }
            6 => {
                // From one side of the deck to the other, over the middle.
                let rise = (b - a) * 0.3;
                let w = wide * 0.5 + 1.5;
                let pts = arch(m, &s, d, [a, b], -w, w, 0.0, rise + high, high);
                m.el(Kind::Beam, "hangers");
                for i in 5..36 {
                    for x in [-0.5, 0.5] {
                        if pts[i].z > high + 2.0 {
                            cable(m, steel, pts[i], d.point(lerp(a, b, i as f64 / 40.0), x * wide, 0.0), thin);
                        }
                    }
                }
                piers(m, d, 0.0, a, 40.0);
                piers(m, d, b, len_, 40.0);
            }
            7 => {
                m.el(Kind::Beam, "truss");
                let h = max(5.2, wide * 0.4);
                let w = wide * 0.5 + 0.5;
                let n = max(6.0, ceil(len_ / (h * 1.1))) as usize;
                let t = max(0.22, h * 0.045);
                // Deeper over the piers.
                let depth = |q: f64| h * (1.0 + 0.45 * cos((q - a) / (b - a) * TAU));
                for x in [-w, w] {
                    let mut top = Vec::new();
                    for i in 0..n + 1 {
                        let q = len_ * i as f64 / n as f64;
                        top.push(d.point(q, x, depth(q)));
                        m.bar(s.mat, d.point(q, x, -0.4), top[i], t * 0.8, t * 0.8);
                        if i > 0 {
                            let o = len_ * (i - 1) as f64 / n as f64;
                            m.bar(s.mat, top[i - 1], top[i], t * 1.3, t * 1.3);
                            m.bar(s.mat, d.point(o, x, -0.4), d.point(q, x, -0.4), t * 1.3, t * 1.3);
                            if i % 2 == 0 { m.bar(s.mat, d.point(o, x, -0.4), top[i], t, t) } else { m.bar(s.mat, top[i - 1], d.point(q, x, -0.4), t, t) }
                        }
                    }
                }
                for i in 0..n + 1 {
                    let q = len_ * i as f64 / n as f64;
                    m.bar(s.mat, d.point(q, -w, depth(q)), d.point(q, w, depth(q)), t * 0.7, t * 0.7);
                }
                pier(m, &s, d, a, 2);
                pier(m, &s, d, b, 2);
            }
            8 => {
                // Two helices turn against each other around the way.
                m.el(Kind::Beam, "helix");
                let r = max(wide * 0.72, 3.4);
                let turns = max(2.0, (len_ / (r * 5.0)).floor());
                let c = r * 0.55;
                let steps = (turns * 20.0) as usize;
                for (way, k) in [(1.0, 0.0), (1.0, 0.33), (1.0, 0.67), (-1.0, 0.0), (-1.0, 0.5)] {
                    let mut pts = Vec::new();
                    let e = if way > 0.0 { r } else { r * 0.86 };
                    for i in 0..steps + 1 {
                        let t = i as f64 / steps as f64;
                        let g = way * t * turns * TAU + k * TAU;
                        pts.push(d.point(t * len_, e * cos(g), c + e * sin(g)));
                    }
                    pipe(m, if way > 0.0 { s.mat } else { Mat::Chrome }, &pts, &|_| max(0.09, r * 0.024), 7);
                }
                let n = (len_ / 3.0) as usize;
                for i in 0..n + 1 {
                    let q = len_ * i as f64 / n as f64;
                    let mut hoop = Vec::new();
                    for k in 0..17 {
                        let g = k as f64 / 16.0 * TAU;
                        hoop.push(d.point(q, r * 0.93 * cos(g), c + r * 0.93 * sin(g)));
                    }
                    pipe(m, steel, &hoop, &|_| 0.045, 4);
                }
                piers(m, d, 0.0, len_, max(26.0, high * 2.4));
            }
            10 => {
                // Tall piers with round arches between, in courses.
                let gap = max(12.0, min(26.0, high * 0.75));
                let n = ceil(len_ / gap) as usize;
                let gap = len_ / n as f64;
                let thick = gap * 0.2;
                let r = (gap - thick) * 0.5;
                let x = wide * 0.44;
                let top = high - 1.0;
                m.el(Kind::Column, "piers");
                for i in 0..n + 1 {
                    let c = gap * i as f64;
                    let z = |q: f64, x: f64, z: f64| { let (o, sd, _, on) = d.frame(c); add(p3(o.x, o.y, z), add(mul(sd, x), mul(on, q))) };
                    let k = thick * 0.5;
                    let f = 1.0 + high * 0.004;
                    m.hexa(s.mat, [z(-k * f, x * f, -3.0), z(-k * f, -x * f, -3.0), z(k * f, -x * f, -3.0), z(k * f, x * f, -3.0), z(-k, x, top - r), z(-k, -x, top - r), z(k, -x, top - r), z(k, x, top - r)]);
                    let e = top - r;
                    m.hexa(s.mat, [z(-k * 1.25, x * 1.06, e - 0.7), z(-k * 1.25, -x * 1.06, e - 0.7), z(k * 1.25, -x * 1.06, e - 0.7), z(k * 1.25, x * 1.06, e - 0.7), z(-k * 1.25, x * 1.06, e), z(-k * 1.25, -x * 1.06, e), z(k * 1.25, -x * 1.06, e), z(k * 1.25, x * 1.06, e)]);
                }
                m.el(Kind::Vault, "arches");
                for i in 0..n {
                    let c = gap * (i as f64 + 0.5);
                    for k in 0..16 {
                        let (g, h) = (PI * k as f64 / 16.0, PI * (k + 1) as f64 / 16.0);
                        let at = |g: f64, x: f64, up: bool| {
                            let q = c - (r + if up { thick * 0.5 } else { 0.0 }) * cos(g);
                            let q = if up { c - (gap * 0.5) * (1.0 - g / PI * 2.0) } else { q };
                            let o = d.point(q, x, 0.0);
                            p3(o.x, o.y, if up { o.z - 0.3 } else { top - r + r * sin(g) })
                        };
                        m.quad(s.mat, at(g, -x, false), at(h, -x, false), at(h, x, false), at(g, x, false));
                        m.quad(s.mat, at(g, x, false), at(h, x, false), at(h, x, true), at(g, x, true));
                        m.quad(s.mat, at(h, -x, false), at(g, -x, false), at(g, -x, true), at(h, -x, true));
                    }
                }
            }
            11 => {
                // Pairs of ribs that open and close along the way.
                m.el(Kind::Beam, "ribs");
                let n = (len_ / max(2.4, len_ / 90.0)) as usize;
                let w = wide * 0.5;
                let beat = 1.0 + rng.below(3) as f64;
                for i in 0..n + 1 {
                    let t = i as f64 / n as f64;
                    let k = 0.25 + 0.75 * sin(PI * beat * t) * sin(PI * beat * t);
                    for x in [-1.0, 1.0] {
                        let h = (4.0 + span * 0.075) * k;
                        let o = w + h * 0.75 * k;
                        let mut pts = Vec::new();
                        for j in 0..9 {
                            let e = j as f64 / 8.0;
                            pts.push(d.point(t * len_, x * (lerp(w * 0.4, o, e) + h * 0.16 * sin(PI * e)), -1.0 + (h + 1.0) * e * e));
                        }
                        pipe(m, s.mat, &pts, &|e| (0.1 + span * 0.0011) * (1.4 - e), 6);
                    }
                }
                piers(m, d, 0.0, len_, max(30.0, high * 2.4));
            }
            12 => {
                m.el(Kind::Beam, "rings and net");
                let r = |t: f64| max(3.6, wide * 0.85) * (1.0 + 0.4 * cos(TAU * t * 2.0));
                let n = (len_ / 5.0) as usize;
                let k = 14;
                let at = |i: usize, j: usize| { let t = i as f64 / n as f64; let g = (j % k) as f64 / k as f64 * TAU; d.point(t * len_, r(t) * cos(g), r(t) * 0.55 + r(t) * sin(g)) };
                for i in 0..n + 1 {
                    let mut hoop = Vec::new();
                    for j in 0..k + 1 {
                        hoop.push(at(i, j));
                    }
                    pipe(m, s.mat, &hoop, &|_| 0.11, 6);
                    if i < n {
                        for j in 0..k {
                            cable(m, steel, at(i, j), at(i + 1, j + 1), 0.03);
                            cable(m, steel, at(i, j + 1), at(i + 1, j), 0.03);
                        }
                    }
                }
                piers(m, d, 0.0, len_, max(30.0, high * 2.6));
            }
            13 => {
                // Aerial roots grown together from two trees.
                m.el(Kind::Beam, "roots");
                let w = wide * 0.5;
                for i in 0..70 {
                    let (from, to) = (rng.range(0.0, 0.25) * len_, rng.range(0.6, 1.0) * len_);
                    let (g, turns, r) = (rng.range(0.0, TAU), rng.range(1.0, 5.0), rng.range(0.05, 0.22));
                    let rail = i % 3 == 0;
                    let x = if rng.chance(0.5) { w } else { -w };
                    let mut pts = Vec::new();
                    for j in 0..61 {
                        let t = j as f64 / 60.0;
                        let q = if i % 2 == 0 { lerp(from, to, t) } else { len_ - lerp(from, to, t) };
                        let a = g + turns * TAU * t;
                        pts.push(if rail { d.point(q, x + 0.3 * cos(a), 1.15 + 0.35 * sin(a) + 0.4 * sin(a * 0.37)) } else { d.point(q, w * 0.95 * cos(a * 0.5), -0.45 + 0.4 * sin(a)) });
                    }
                    pipe(m, Mat::DarkTimber, &pts, &|t| r * (1.3 - 0.9 * t), 6);
                }
                for e in [0.02, 0.98] {
                    for x in [-1.0, 1.0] {
                        let o = d.point(len_ * e, x * (w + 2.0), -high);
                        m.leaves = 900;
                        m.tree(o.x, o.y, max(0.0, o.z), high + 16.0, 0, rng);
                    }
                }
            }
            _ => piers(m, d, 0.0, len_, max(22.0, min(high * 2.2, 70.0))),
        }
        let _ = count;
    }
    if site {
        land(m, &decks, line == 7, half, &s, rng);
    }
    m.fact("Length", format!("{} m", l as i64));
    m.fact("Main span", format!("{} m", span as i64));
    m.fact("Clearance", format!("{} m", high as i64));
    GRAMMAR.describe(m, &p);
    high
}

/// Two banks and the water between them.
fn land(m: &mut Model, decks: &Vec<Spine>, low: bool, half: f64, s: &Site, rng: &mut Rng) {
    m.el(Kind::Terrain, "water");
    let far = max(half * 5.0, 900.0);
    m.quad(Mat::Water, p3(-far, -far, 0.0), p3(far, -far, 0.0), p3(far, far, 0.0), p3(-far, far, 0.0));
    m.el(Kind::Terrain, "banks");
    let seed = rng.next();
    let top = if low { 0.55 } else { s.high };
    let ends = [decks[0].at[0], decks[decks.len() - 1].at[decks[decks.len() - 1].at.len() - 1]];
    let shore = if low { half * 0.4 } else { half * 0.8 };
    let ground = |x: f64, y: f64| -> f64 {
        let e = if x < 0.0 { ends[0] } else { ends[1] };
        let out = (if x < 0.0 { -x } else { x }) - shore - 0.12 * half * (noise(y * 0.012 / (1.0 + half * 0.002), if x < 0.0 { 3.3 } else { 9.1 }, seed) - 0.5);
        let k = smooth(limit(out / (half * 0.2), 0.0, 1.0));
        let hill = noise(x * 0.006, y * 0.006, seed) * 34.0 * smooth(limit((out - half * 0.3) / (half * 1.2), 0.0, 1.0));
        // Level where the deck lands.
        let near = smooth(limit(1.6 - (if y > e.y { y - e.y } else { e.y - y }) / (s.wide * 1.5), 0.0, 1.0));
        let wild = top * (0.72 + 0.4 * noise(x * 0.013, y * 0.013, seed + 5)) + hill;
        -4.0 + (4.0 + lerp(wild, top - 0.12 + hill * 0.2 * (1.0 - near), near)) * k
    };
    for e in [-1.0, 1.0] {
        let g = grid_of(44, 90, &|u, v| {
            let x = shore * 0.8 + (half * 3.4 - shore * 0.8) * u * u;
            let q = 2.0 * v - 1.0;
            let y = e * half * 3.0 * q * (0.25 + 0.75 * q * q);
            let x = e * x;
            p3(x, y, ground(x, y))
        });
        m.grid(Mat::Grass, &g, false, 1);
    }
    m.el(Kind::Tree, "bank trees");
    m.leaves = 60;
    let sort = [0, 0, 1, 2][rng.below(4)];
    for _ in 0..150 {
        let x = (if rng.chance(0.5) { 1.0 } else { -1.0 }) * rng.range(shore * 1.12, half * 2.2);
        let y = rng.range(-half * 1.3, half * 1.3);
        let z = ground(x, y);
        let e = if x < 0.0 { ends[0] } else { ends[1] };
        if z < 1.0 || (y - e.y) * (y - e.y) < (s.wide + 7.0) * (s.wide + 7.0) || low && x * x < (half * 1.25) * (half * 1.25) && y > -s.wide * 2.0 && y < half {
            continue;
        }
        m.tree(x, y, z - 0.2, rng.range(7.0, 15.0), sort, rng);
    }
    // The way goes on past both ends.
    if !low {
        m.el(Kind::Road, "approach");
        for (k, e) in ends.iter().enumerate() {
            let x = if k == 0 { -1.0 } else { 1.0 };
            let line = Spine::path(24, &|t| { let q = e.x + x * t * half * 1.6; p3(q, e.y, max(ground(q, e.y), s.high - 0.3) + 0.25) });
            sweep(m, if s.wide > 10.0 { Mat::Asphalt } else { Mat::Paving }, &line, &|_| slab(-s.wide * 0.4, -0.5, s.wide * 0.4, 0.0), 0);
        }
    }
}
