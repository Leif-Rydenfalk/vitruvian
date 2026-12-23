//! Places to live away from Earth: spun habitats, stations and settlements
//! under domes. Turning gives weight, and the engine reports how much.

use crate::arcology::craft;
use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;
use crate::shell::*;

const BODIES: &[Move] = &[
    ("torus", "Torus", 1), ("twin-torus", "Two tori", 2), ("cylinder", "Cylinder", 1), ("sphere", "Sphere", 1), ("wheel", "Double wheel", 1), ("modules", "Truss with modules", 0),
    ("dumbbell", "Two cities on a line", 2), ("open-ring", "Ring open to the sky", 2), ("coil-habitat", "Coil", 2), ("asteroid", "Hollowed asteroid", 2), ("flower", "Flower of petals", 2), ("domes", "Domed settlement", 1),
];
const HUBS: &[Move] = &[("ball-hub", "Ball", 0), ("drum-hub", "Drum", 0), ("needle-hub", "Needle", 1), ("cage-hub", "Lattice cage", 1), ("stack-hub", "Stack of rings", 1)];
const ARMS: &[Move] = &[("three-arms", "Three arms", 0), ("four-arms", "Four arms", 0), ("six-arms", "Six arms", 0), ("wire-arms", "Wire spokes", 1), ("truss-arms", "Lattice arms", 1)];
const POWERS: &[Move] = &[("wings-power", "Solar wings", 0), ("sail-power", "Solar sail", 2), ("mirror-power", "Tilted mirror", 1), ("petals-power", "Petal mirrors", 2), ("rows-power", "Rows of panels", 0), ("fins-power", "Radiator fins", 0)];
const DOCKS: &[Move] = &[("port", "One port", 0), ("yard", "Shipyard", 1), ("arms-dock", "Berths on arms", 1), ("fleet", "Ships around", 0)];
const HULLS: &[Move] = &[("plates", "Plated hull", 0), ("ribs-hull", "Ribbed hull", 1), ("windows-hull", "Rows of windows", 0), ("cells-hull", "Cells", 1), ("lattice-hull", "Lattice", 1), ("glass-hull", "Mostly glass", 1)];
const LANDS: &[Move] = &[("fields", "Fields", 0), ("townland", "Town", 0), ("forest", "Forest", 0), ("lakes", "Lakes", 0)];
const MADE: &[Move] = &[("white-hull", "White", 0), ("metal-hull", "Bare metal", 0), ("dark-hull", "Black", 0), ("gold-hull", "Gold foil", 1)];
const MATS: [Mat; 4] = [Mat::Whitewash, Mat::Steel, Mat::DarkMetal, Mat::Gold];

pub const GRAMMAR: Grammar = Grammar {
    id: "space", name: "Space habitat",
    families: &[("Body", BODIES), ("Hub", HUBS), ("Arms", ARMS), ("Power", POWERS), ("Docks", DOCKS), ("Hull", HULLS), ("Land inside", LANDS), ("Hull material", MADE)],
};

/// On the ground or in orbit; the two do not mix.
pub fn build(m: &mut Model, text: &str, wide: f64, settled: bool, rng: &mut Rng) -> f64 {
    let mut lock = GRAMMAR.read(text);
    if settled {
        lock[0] = Some(11);
    }
    let fit = |p: &Vec<usize>| -> f64 {
        let mut s = if p[7] == 0 { 1.6 } else { 0.0 };
        if (p[0] == 11) != settled {
            s -= 40.0;
        }
        if p[5] == 5 && ![0, 1, 4, 8].contains(&p[0]) || p[7] == 3 && p[5] != 0 {
            s -= 3.0;
        }
        if p[0] == 2 && p[3] != 3 || p[0] == 0 && p[3] == 2 {
            s += if p[0] == 0 { 3.0 } else { -2.0 };
        }
        s
    };
    let p = GRAMMAR.design(&lock, &fit, rng);
    let r = wide * 0.5;
    let mat = MATS[p[7]];
    let k = Look { frame: mat, metal: if mat == Mat::Steel { Mat::DarkMetal } else { Mat::Steel }, glass: Mat::Glazing, deep: max(0.5, r * 0.006), seed: rng.next() };
    let t = if p[0] == 11 { domes(m, r, &p, &k, rng) } else { orbit(m, r, &p, &k, rng) };
    GRAMMAR.describe(m, &p);
    t
}

/// The spin that gives full weight at a radius, or as much as two turns a
/// minute allow.
fn spin(m: &mut Model, r: f64) {
    let full = root(9.81 / r) * 60.0 / TAU;
    let rpm = min(full, 2.0);
    let g = (rpm * TAU / 60.0) * (rpm * TAU / 60.0) * r / 9.81;
    m.fact("Spin", format!("{} turns a minute", (rpm * 100.0) as i64 as f64 / 100.0));
    m.fact("Weight at the rim", format!("{} percent of Earth's", (g * 100.0 + 0.5) as i64));
    m.check("space.spin", rpm, 2.0, true);
}

/// Land on the inside of a surface, with what grows and stands there.
/// `from` and `to` are the columns that it covers.
fn inside(m: &mut Model, s: &Shell, from: usize, to: usize, kind: usize, size: f64, rng: &mut Rng) {
    let (rows, cols) = (s.rows(), s.cols());
    m.el(Kind::Terrain, "land inside");
    s.lining(m, [Mat::Crop, Mat::Grass, Mat::Grass, Mat::Grass][kind], size * 0.04, from, to);
    let seed = rng.next();
    let at = |u: f64, v: f64, z: f64| s.on(u, v, -size * 0.04 - z);
    let col = |v: f64| lerp(from as f64, to as f64, v) / cols as f64;
    m.el(Kind::Road, "paths inside");
    for v in [0.32, 0.68] {
        let mut a: Vec<V3> = Vec::new();
        let mut b: Vec<V3> = Vec::new();
        for i in 0..rows + 1 {
            let u = i as f64 / rows as f64;
            a.push(at(u, col(v - 0.012), size * 0.006));
            b.push(at(u, col(v + 0.012), size * 0.006));
        }
        for i in 0..rows {
            m.quad(Mat::Paving, b[i], a[i], a[i + 1], b[i + 1]);
        }
    }
    let n = 900;
    for i in 0..n {
        let u = (i as f64 + rng.unit()) / n as f64;
        let v = rng.range(0.06, 0.94);
        if v > 0.29 && v < 0.35 || v > 0.65 && v < 0.71 {
            continue;
        }
        let x = noise(u * 24.0, v * 3.0, seed);
        let o = at(u, col(v), 0.0);
        let up = unit(sub(at(u, col(v), 1.0), o));
        let w = size * rng.range(0.02, 0.036);
        if kind == 3 && x > 0.6 {
            m.el(Kind::Terrain, "lake");
            let on = unit(sub(at(min(u + 0.002, 1.0), col(v), 0.0), at(max(u - 0.002, 0.0), col(v), 0.0)));
            let side = cross(up, on);
            let c = add(o, mul(up, size * 0.012));
            for q in 0..10 {
                let (a, b) = (q as f64 / 10.0 * TAU, (q + 1) as f64 / 10.0 * TAU);
                let e = |a: f64| add(c, add(mul(on, w * 3.2 * cos(a)), mul(side, w * 2.0 * sin(a))));
                m.tri(Mat::Water, c, e(a), e(b));
            }
        } else if x < [0.3, 0.62, 0.22, 0.38][kind] {
            m.el(Kind::Wall, "houses inside");
            let h = w * rng.range(0.8, if kind == 1 { 3.6 } else { 1.6 });
            let on = unit(sub(at(min(u + 0.002, 1.0), col(v), 0.0), at(max(u - 0.002, 0.0), col(v), 0.0)));
            let side = cross(up, on);
            m.tint = rng.range(-90.0, 90.0) as i8;
            let c = |x: f64, y: f64, z: f64| add(o, add(mul(on, x * w), add(mul(side, y * w * 0.8), mul(up, z))));
            m.hexa([Mat::Whitewash, Mat::Limestone, Mat::Plaster, Mat::Glazing][rng.below(4)], [c(-1.0, -1.0, 0.0), c(1.0, -1.0, 0.0), c(1.0, 1.0, 0.0), c(-1.0, 1.0, 0.0), c(-1.0, -1.0, h), c(1.0, -1.0, h), c(1.0, 1.0, h), c(-1.0, 1.0, h)]);
            m.tint = 0;
        } else if x < [0.5, 0.9, 1.0, 0.8][kind] {
            // A crown that points away from the ground, wherever that is.
            m.el(Kind::Tree, "trees inside");
            m.tint = rng.range(-90.0, 60.0) as i8;
            let q = w * rng.range(0.7, 1.4);
            let a = unit(cross(up, p3(0.3, 0.5, 0.81)));
            let b = cross(up, a);
            let mid = add(o, mul(up, q));
            let e = |g: f64| add(mid, add(mul(a, q * cos(g)), mul(b, q * sin(g))));
            for i in 0..5 {
                let (g, h) = (i as f64 / 5.0 * TAU, (i + 1) as f64 / 5.0 * TAU);
                m.tri(Mat::Leaf, e(g), e(h), add(o, mul(up, q * 2.0)));
                m.tri(Mat::Leaf, e(h), e(g), o);
            }
            m.tint = 0;
        }
    }
}

/// A hull skin. Plates are drawn as panels of slightly different tint.
fn hull(m: &mut Model, s: &Shell, kind: usize, k: &Look, keep: &dyn Fn(usize, usize) -> bool) {
    if kind > 0 {
        let look = Look { frame: k.frame, metal: k.metal, glass: if kind == 5 { Mat::Glass } else { Mat::Glazing }, deep: k.deep, seed: k.seed };
        skin(m, s, [0, 5, 8, 4, 2, 1][kind], &look, keep);
        return;
    }
    m.el(Kind::Wall, "hull");
    let mut r = Rng::new(k.seed);
    for i in 0..s.rows() {
        for j in 0..s.cols() {
            if !keep(i, j) {
                continue;
            }
            m.tint = r.range(-70.0, 70.0) as i8;
            let mat = if r.chance(0.07) { k.metal } else if r.chance(0.05) { Mat::Glazing } else { k.frame };
            let (a, b, c, d) = (s.p[i][j], s.p[i][j + 1], s.p[i + 1][j + 1], s.p[i + 1][j]);
            m.tri_n(mat, a, b, c, s.n[i][j], s.n[i][j + 1], s.n[i + 1][j + 1]);
            m.tri_n(mat, a, c, d, s.n[i][j], s.n[i + 1][j + 1], s.n[i + 1][j]);
            // Some plates carry a box, a hatch or a row of lights.
            if r.chance(0.1) {
                let u = |x: f64, y: f64, z: f64| s.on((i as f64 + x) / s.rows() as f64, (j as f64 + y) / s.cols() as f64, z);
                let z = k.deep * r.range(0.3, 1.0);
                let (x0, x1, y0, y1) = (0.2, r.range(0.5, 0.85), 0.25, r.range(0.5, 0.8));
                m.hexa(if r.chance(0.4) { k.metal } else { k.frame }, [u(x0, y0, 0.0), u(x0, y1, 0.0), u(x1, y1, 0.0), u(x1, y0, 0.0), u(x0, y0, z), u(x0, y1, z), u(x1, y1, z), u(x1, y0, z)]);
            } else if r.chance(0.12) {
                let u = |x: f64, z: f64| s.on((i as f64 + 0.5) / s.rows() as f64, (j as f64 + x) / s.cols() as f64, z);
                m.bar(Mat::Lamp, u(0.2, k.deep * 0.05), u(0.8, k.deep * 0.05), k.deep * 0.25, k.deep * 0.12);
            }
        }
    }
    m.tint = 0;
}

/// Closes the end of a round shell.
fn end(m: &mut Model, mat: Mat, s: &Shell, last: bool, out: f64) {
    let i = if last { s.rows() } else { 0 };
    let mut mid = p3(0.0, 0.0, 0.0);
    for j in 0..s.cols() {
        mid = add(mid, mul(s.p[i][j], 1.0 / s.cols() as f64));
    }
    let axis = unit(sub(s.p[i][0], s.p[if last { i - 1 } else { 1 }][0]));
    let tip = add(mid, mul(axis, out));
    for j in 0..s.cols() {
        let (a, b) = (s.p[i][j], s.p[i][j + 1]);
        if last { m.tri(mat, a, b, tip) } else { m.tri(mat, b, a, tip) }
    }
}

/// A lattice beam between two points.
fn lattice(m: &mut Model, mat: Mat, a: V3, b: V3, w: f64) {
    let l = len(sub(b, a));
    let up = if (b.z - a.z) * (b.z - a.z) > 0.8 * l * l { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) };
    let s = Spine::new(vec![a, mix(a, b, 0.5), b], &|_| up);
    let n = max(1.0, ceil(l / (w * 2.2))) as usize;
    let c = [(-w, -w), (w, -w), (w, w), (-w, w)];
    for q in c.iter() {
        m.limb(mat, s.point(0.0, q.0, q.1), s.point(l, q.0, q.1), w * 0.12, w * 0.12, 5);
    }
    for i in 0..n {
        let (x, y) = (l * i as f64 / n as f64, l * (i + 1) as f64 / n as f64);
        for e in 0..4 {
            let (p, q) = (c[e], c[(e + 1) % 4]);
            m.limb(mat, s.point(x, p.0, p.1), s.point(y, q.0, q.1), w * 0.07, w * 0.07, 3);
            m.limb(mat, s.point(x, p.0, p.1), s.point(x, q.0, q.1), w * 0.07, w * 0.07, 3);
        }
    }
}

/// A field of solar cells on a frame, in the plane of two directions.
fn panel(m: &mut Model, o: V3, x: V3, y: V3, w: f64, h: f64) {
    let (nx, ny) = (max(1.0, min(12.0, ceil(w / max(h, w) * 12.0))) as usize, max(1.0, min(12.0, ceil(h / max(h, w) * 12.0))) as usize);
    let n = unit(cross(x, y));
    let at = |i: f64, j: f64, z: f64| add(o, add(mul(x, w * (i - 0.5)), add(mul(y, h * (j - 0.5)), mul(n, z))));
    let t = max(w, h) * 0.004;
    for i in 0..nx {
        for j in 0..ny {
            let (a, b, c, d) = (i as f64 / nx as f64 + 0.008, j as f64 / ny as f64 + 0.008, (i + 1) as f64 / nx as f64 - 0.008, (j + 1) as f64 / ny as f64 - 0.008);
            m.quad(Mat::SignBlue, at(a, b, t), at(c, b, t), at(c, d, t), at(a, d, t));
        }
    }
    m.hexa(Mat::Steel, [at(0.0, 0.0, -t), at(1.0, 0.0, -t), at(1.0, 1.0, -t), at(0.0, 1.0, -t), at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0), at(1.0, 1.0, 0.0), at(0.0, 1.0, 0.0)]);
}

/// A ring of round section with land on its floor and glass above it.
fn torus(m: &mut Model, r: f64, a: f64, z: f64, p: &Vec<usize>, k: &Look, rng: &mut Rng) {
    let cell = max(3.0, r * 0.028);
    let rows = min(200.0, ceil(TAU * r / cell)) as usize / 4 * 4;
    let cols = 24;
    let s = Shell::new(rows, cols, true, &|u, v| {
        let g = v * TAU;
        let q = r + a * cos(g);
        let u = if u >= 1.0 { 0.0 } else { u };
        // Along the ring, then around the tube.
        p3(q * cos(u * TAU), q * sin(u * TAU), z - a * sin(g))
    });
    // The side that faces the axis is glazed: columns 8 to 16 of 24.
    let roof = |j: usize| j >= 8 && j < 16;
    hull(m, &s, p[5], k, &|_, j| !roof(j));
    m.el(Kind::Window, "sky lights");
    for i in 0..s.rows() {
        for j in 8..16 {
            m.tri_n(Mat::Glass, s.p[i][j], s.p[i][j + 1], s.p[i + 1][j + 1], s.n[i][j], s.n[i][j + 1], s.n[i + 1][j + 1]);
            m.tri_n(Mat::Glass, s.p[i][j], s.p[i + 1][j + 1], s.p[i + 1][j], s.n[i][j], s.n[i + 1][j + 1], s.n[i + 1][j]);
        }
        if i % 2 == 0 {
            let mut line = Vec::new();
            for j in 8..17 {
                line.push(s.off(i, j, a * 0.01));
            }
            pipe(m, k.frame, &line, &|_| a * 0.022, 5);
        }
    }
    for j in [8, 12, 16] {
        let mut line = Vec::new();
        for i in 0..s.rows() + 1 {
            line.push(s.off(i, j, a * 0.01));
        }
        pipe(m, k.frame, &line, &|_| a * 0.03, 5);
    }
    // Shift the seam so that the floor is one stretch of columns.
    let f = Shell::new(rows, cols, true, &|u, v| {
        let g = v * TAU + PI;
        let q = r + a * cos(g);
        let u = if u >= 1.0 { 0.0 } else { u };
        p3(q * cos(u * TAU), q * sin(u * TAU), z - a * sin(g))
    });
    inside(m, &f, 8, 16, p[6], a, rng);
}

fn hub(m: &mut Model, kind: usize, r: f64, h: f64, k: &Look) {
    let turned = |a: f64, b: f64, w: f64, f: &dyn Fn(f64) -> f64| Shell::new(22, 32, true, &|u, v| { let q = w * f(u); p3(q * cos(v * TAU), q * sin(v * TAU), lerp(a, b, u)) });
    match kind {
        0 => hull(m, &turned(-r, r, r, &|u| sin(PI * (0.03 + 0.94 * u))), 0, k, &all),
        1 => {
            let s = turned(-h, h, r, &|_| 1.0);
            hull(m, &s, 2, k, &all);
            end(m, k.frame, &s, true, r * 0.3);
            end(m, k.frame, &s, false, r * 0.3);
        }
        2 => hull(m, &turned(-h * 2.2, h * 2.2, r, &|u| 0.06 + 0.94 * sin(PI * u) * sin(PI * u)), 1, k, &all),
        3 => {
            let s = turned(-h * 1.3, h * 1.3, r * 1.25, &|u| root(max(0.02, 1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0))));
            for i in 0..11 {
                for j in 0..16 {
                    m.limb(k.frame, s.p[i * 2][j * 2], s.p[i * 2 + 2][(j * 2 + 2) % 32], r * 0.03, r * 0.03, 5);
                    m.limb(k.frame, s.p[i * 2][j * 2], s.p[i * 2 + 2][(j * 2 + 30) % 32], r * 0.03, r * 0.03, 5);
                }
            }
            hull(m, &turned(-h, h, r * 0.62, &|_| 1.0), 2, k, &all);
        }
        _ => {
            for i in 0..5 {
                let z = h * 0.75 * (i as f64 - 2.0);
                let w = r * [0.7, 0.95, 1.15, 0.95, 0.7][i];
                m.el(Kind::Wall, "hub ring");
                m.lathe(if i % 2 == 0 { k.frame } else { k.metal }, 0.0, 0.0, &[(w * 0.6, z - h * 0.3), (w, z - h * 0.2), (w, z + h * 0.2), (w * 0.6, z + h * 0.3)], 40, 0.0, TAU, 0);
                m.tube(Mat::Lamp, 0.0, 0.0, w * 0.99, w * 1.01, z - h * 0.03, z + h * 0.03, 40, 0.0, TAU);
            }
            m.drum(k.metal, 0.0, 0.0, r * 0.55, -h * 1.9, h * 1.9, 32);
        }
    }
}

fn arms(m: &mut Model, kind: usize, from: f64, to: f64, z: f64, w: f64, k: &Look) {
    m.el(Kind::Beam, "arms");
    let n = [3, 4, 6, 36, 4][kind];
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        let (c, s) = (cos(a), sin(a));
        let (x, y) = (p3(from * c, from * s, if kind == 3 { z + from * if i % 2 == 0 { 1.4 } else { -1.4 } } else { z }), p3(to * c, to * s, z));
        match kind {
            3 => m.limb(k.metal, x, y, w * 0.07, w * 0.07, 4),
            4 => lattice(m, k.frame, x, y, w * 0.8),
            _ => {
                m.limb(k.frame, x, y, w, w, 18);
                for q in 1..12 {
                    let t = q as f64 / 12.0;
                    let o = mix(x, y, t);
                    m.limb(k.metal, sub(o, p3(c * w * 0.25, s * w * 0.25, 0.0)), add(o, p3(c * w * 0.25, s * w * 0.25, 0.0)), w * 1.14, w * 1.14, 18);
                }
            }
        }
    }
}

fn power(m: &mut Model, kind: usize, r: f64, z: f64, k: &Look, rng: &mut Rng) {
    m.el(Kind::Ornament, "power");
    let x = p3(1.0, 0.0, 0.0);
    let y = p3(0.0, 1.0, 0.0);
    let up = p3(0.0, 0.0, 1.0);
    match kind {
        0 | 4 => {
            // On a mast along the axis, so that they need not turn.
            let top = z + r * if kind == 0 { 0.62 } else { 0.95 };
            lattice(m, k.metal, p3(0.0, 0.0, z * 0.6), p3(0.0, 0.0, top), r * 0.022);
            let rows = if kind == 0 { 1 } else { 4 };
            let tilt = unit(p3(0.0, 0.7, 0.72));
            for i in 0..rows {
                let e = top - r * 0.2 * i as f64;
                for q in [-1.0, 1.0] {
                    for c in 0..if kind == 0 { 4 } else { 3 } {
                        let w = r * if kind == 0 { 0.2 } else { 0.16 };
                        panel(m, p3(q * (r * 0.09 + w * (0.55 + 1.08 * c as f64)), 0.0, e), x, tilt, w, r * if kind == 0 { 0.36 } else { 0.13 });
                    }
                    m.limb(k.metal, p3(0.0, 0.0, e), p3(q * r * 0.85 * if kind == 0 { 1.1 } else { 0.7 }, 0.0, e), r * 0.009, r * 0.006, 6);
                }
            }
        }
        1 => {
            let w = r * 1.15;
            let o = p3(0.0, 0.0, z + r * 0.75);
            let c = [p3(-w, 0.0, o.z), p3(0.0, -w, o.z), p3(w, 0.0, o.z), p3(0.0, w, o.z)];
            for i in 0..4 {
                let sh = Shell::new(10, 10, false, &|u, v| {
                    let e = mix(mix(o, c[i], u), mix(o, c[(i + 1) % 4], u), v);
                    add(e, mul(up, r * 0.09 * sin(PI * u) * sin(PI * v)))
                });
                sh.sheet(m, Mat::Gold, 0.0);
                sh.lining(m, Mat::Chrome, 0.05, 0, 10);
                m.limb(k.metal, o, c[i], r * 0.008, r * 0.004, 6);
            }
            lattice(m, k.metal, p3(0.0, 0.0, z * 0.6), o, r * 0.02);
        }
        2 => {
            // One flat mirror that sends sunlight to the ring.
            let o = p3(0.0, 0.0, z + r * 0.85);
            let n = unit(p3(0.45, 0.0, 1.0));
            let a = unit(cross(y, n));
            let w = r * 0.72;
            for i in 0..48 {
                let (g, h) = (i as f64 / 48.0 * TAU, (i + 1) as f64 / 48.0 * TAU);
                let e = |g: f64| add(o, add(mul(a, w * cos(g)), mul(y, w * sin(g))));
                m.tri(Mat::Mirror, e(h), e(g), o);
                m.tri(Mat::Steel, e(g), e(h), add(o, mul(n, r * 0.01)));
                if i % 8 == 0 {
                    m.limb(k.metal, e(g), p3(0.0, 0.0, z * 0.7), r * 0.006, r * 0.006, 5);
                }
            }
        }
        3 => {
            let n = 3 + rng.below(4);
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + 0.5;
                let d = p3(cos(a), sin(a), 0.0);
                let e = p3(-sin(a), cos(a), 0.0);
                let l = r * 1.05;
                let sh = Shell::new(14, 6, false, &|u, v| {
                    let w = r * 0.24 * root(sin(PI * (0.06 + 0.88 * u)));
                    add(p3(0.0, 0.0, z * 0.9), add(mul(d, r * 0.1 + l * u * (0.45 + 0.4 * u)), add(mul(e, w * (2.0 * v - 1.0)), mul(up, l * u * (1.0 - 0.35 * u) + w * 0.25 * (2.0 * v - 1.0) * (2.0 * v - 1.0)))))
                });
                sh.sheet(m, Mat::Chrome, 0.0);
                sh.lining(m, Mat::SignBlue, 0.05, 0, 6);
                for j in [0, 3, 6] {
                    let mut line = Vec::new();
                    for u in 0..15 {
                        line.push(sh.p[u][j]);
                    }
                    pipe(m, k.metal, &line, &|_| r * 0.006, 5);
                }
            }
        }
        _ => {
            lattice(m, k.metal, p3(0.0, 0.0, z * 0.6), p3(0.0, 0.0, z + r * 0.8), r * 0.022);
            for i in 0..4 {
                let a = i as f64 * PI * 0.5;
                let d = p3(cos(a), sin(a), 0.0);
                for q in 0..5 {
                    let o = add(p3(0.0, 0.0, z + r * (0.22 + 0.13 * q as f64)), mul(d, r * 0.17));
                    m.hexa(if q % 2 == 0 { Mat::Whitewash } else { Mat::RedPaint }, fin(o, d, up, r * 0.13, r * 0.055, r * 0.003));
                }
            }
        }
    }
}

fn fin(o: V3, d: V3, up: V3, a: f64, b: f64, t: f64) -> [V3; 8] {
    let n = cross(d, up);
    let c = |x: f64, y: f64, z: f64| add(o, add(mul(d, x * a), add(mul(up, y * b), mul(n, z * t))));
    [c(-1.0, -1.0, 1.0), c(1.0, -1.0, 1.0), c(1.0, -1.0, -1.0), c(-1.0, -1.0, -1.0), c(-1.0, 1.0, 1.0), c(1.0, 1.0, 1.0), c(1.0, 1.0, -1.0), c(-1.0, 1.0, -1.0)]
}

fn docks(m: &mut Model, kind: usize, r: f64, z: f64, k: &Look, rng: &mut Rng) {
    m.el(Kind::Ornament, "dock");
    let w = r * 0.05;
    m.lathe(k.metal, 0.0, 0.0, &[(w * 0.6, z - w * 3.4), (w, z - w * 3.0), (w, z), (0.0, z)], 28, 0.0, TAU, 2);
    m.tube(Mat::AmberLight, 0.0, 0.0, w * 0.6, w * 0.75, z - w * 3.5, z - w * 3.38, 28, 0.0, TAU);
    match kind {
        1 => {
            // An open frame with a ship in it.
            let (a, b, e) = (r * 0.13, r * 0.42, z - w * 5.0);
            lattice(m, k.metal, p3(0.0, 0.0, z), p3(0.0, 0.0, e - a), w * 0.35);
            for x in [-a, a] {
                for q in [e, e - a * 2.0] {
                    lattice(m, k.frame, p3(x, -b, q), p3(x, b, q), w * 0.2);
                }
            }
            for i in 0..7 {
                let y = lerp(-b, b, i as f64 / 6.0);
                for (p, q) in [((-a, e), (a, e)), ((a, e), (a, e - a * 2.0)), ((a, e - a * 2.0), (-a, e - a * 2.0)), ((-a, e - a * 2.0), (-a, e))] {
                    m.limb(k.frame, p3(p.0, y, p.1), p3(q.0, y, q.1), w * 0.1, w * 0.1, 5);
                }
            }
            craft(m, p3(0.0, 0.0, e - a), b * 1.3, PI * 0.5);
        }
        2 => {
            for i in 0..5 {
                let a = i as f64 / 5.0 * TAU;
                let o = p3(r * 0.24 * cos(a), r * 0.24 * sin(a), z - w * 2.6);
                lattice(m, k.metal, p3(w * cos(a), w * sin(a), z - w * 2.0), o, w * 0.16);
                if rng.chance(0.8) {
                    craft(m, add(o, p3(w * 1.2 * cos(a), w * 1.2 * sin(a), -w * 0.4)), r * 0.12, a);
                }
            }
        }
        _ => {}
    }
    for _ in 0..if kind == 3 { 9 } else { 2 } {
        let (a, d) = (rng.range(0.0, TAU), r * rng.range(0.5, 1.3));
        craft(m, p3(d * cos(a), d * sin(a), z - r * rng.range(0.1, 0.5)), r * rng.range(0.04, 0.09), rng.range(0.0, TAU));
    }
}

fn orbit(m: &mut Model, r: f64, p: &Vec<usize>, k: &Look, rng: &mut Rng) -> f64 {
    m.fact("Setting", "orbit".to_string());
    let body = p[0];
    let lift = r * 1.4;
    m.place(0.0, 0.0, lift, 0.0);
    let w = r * 0.035;
    // Half height of the hub, which power and docks start from.
    let mut axis = r * 0.12;
    match body {
        0 | 1 | 4 => {
            // Section as thick as 65 to 830 in the study of 1975, or more on
            // a small ring, where people still have to stand up.
            let a = max(r * if body == 4 { 0.055 } else { 0.1 }, 4.0);
            let far = r - a;
            let sets = if body == 0 { vec![0.0] } else { vec![-r * 0.2, r * 0.2] };
            for z in sets.iter() {
                torus(m, far, a, *z, p, k, rng);
                arms(m, p[2], r * 0.08, far - a * 0.8, *z, w * if body == 4 { 0.6 } else { 0.8 }, k);
            }
            if body != 0 {
                m.el(Kind::Beam, "axle");
                m.drum(k.metal, 0.0, 0.0, r * 0.045, -r * 0.3, r * 0.3, 24);
                axis = r * 0.3;
            }
            hub(m, p[1], r * 0.11, axis * 0.8, k);
            spin(m, far + a * 0.5);
            m.fact("Radius of the ring", format!("{} m", far as i64));
        }
        2 => {
            // Three valleys and three windows between them, lying on a side.
            let (l, q) = (r * 2.0, r * 0.36);
            let cols = 48;
            let s = Shell::new(72, cols, true, &|u, v| {
                let t = 2.0 * u - 1.0;
                let e = root(max(0.0, 1.0 - max(0.0, (if t < 0.0 { -t } else { t }) - 0.86) / 0.14 * max(0.0, (if t < 0.0 { -t } else { t }) - 0.86) / 0.14));
                p3(l * t * 0.5, q * max(e, 0.05) * cos(v * TAU), q * max(e, 0.05) * sin(v * TAU))
            });
            let glass = |i: usize, j: usize| (j / 8) % 2 == 1 && i > 5 && i < 66;
            hull(m, &s, p[5], k, &|i, j| !glass(i, j));
            m.el(Kind::Window, "long windows");
            for i in 6..66 {
                for j in 0..cols {
                    if glass(i, j) {
                        m.tri_n(Mat::Glass, s.p[i][j], s.p[i][j + 1], s.p[i + 1][j + 1], s.n[i][j], s.n[i][j + 1], s.n[i + 1][j + 1]);
                        m.tri_n(Mat::Glass, s.p[i][j], s.p[i + 1][j + 1], s.p[i + 1][j], s.n[i][j], s.n[i + 1][j + 1], s.n[i + 1][j]);
                        if i % 4 == 0 {
                            m.limb(k.frame, s.off(i, j, 0.5), s.off(i, j + 1, 0.5), r * 0.004, r * 0.004, 4);
                        }
                    }
                }
            }
            for v in 0..3 {
                inside(m, &s, v * 16, v * 16 + 8, p[6], q * 0.5, rng);
                // A long mirror stands open beside each window.
                m.el(Kind::Ornament, "mirror");
                let a = ((v * 16 + 12) as f64 / 48.0) * TAU;
                let (d, e) = (p3(0.0, cos(a), sin(a)), p3(0.0, -sin(a), cos(a)));
                let f = |t: f64, x: f64| add(add(p3(l * 0.43 - l * 0.8 * t, 0.0, 0.0), mul(d, q * 1.03 + l * 0.3 * t)), mul(e, q * 0.45 * x));
                for i in 0..12 {
                    let (t, u) = (i as f64 / 12.0, (i + 1) as f64 / 12.0);
                    m.quad(Mat::Mirror, f(t, -1.0), f(u, -1.0), f(u, 1.0), f(t, 1.0));
                    m.quad(Mat::Steel, f(t, 1.0), f(u, 1.0), f(u, -1.0), f(t, -1.0));
                    m.limb(k.metal, f(t, -1.0), f(t, 1.0), r * 0.004, r * 0.004, 4);
                }
            }
            m.el(Kind::Ornament, "farm ring");
            m.fact("Radius of the cylinder", format!("{} m", q as i64));
            spin(m, q);
            let n = 26;
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let o = p3(l * 0.56, q * 1.35 * cos(a), q * 1.35 * sin(a));
                m.limb(k.frame, sub(o, p3(r * 0.05, 0.0, 0.0)), add(o, p3(r * 0.05, 0.0, 0.0)), r * 0.036, r * 0.036, 16);
                m.limb(k.metal, o, p3(l * 0.5, 0.0, 0.0), r * 0.004, r * 0.004, 4);
            }
            axis = q;
        }
        3 => {
            let q = r * 0.52;
            let s = Shell::new(48, 64, true, &|u, v| {
                let g = PI * (0.04 + 0.92 * u);
                p3(q * sin(g) * cos(v * TAU), q * sin(g) * sin(v * TAU), -q * cos(g))
            });
            let glass = |i: usize| (i > 5 && i < 12) || (i > 35 && i < 42);
            hull(m, &s, p[5], k, &|i, _| !glass(i));
            m.el(Kind::Window, "polar windows");
            for i in 6..42 {
                if !glass(i) {
                    continue;
                }
                for j in 0..64 {
                    m.tri_n(Mat::Glass, s.p[i][j], s.p[i][j + 1], s.p[i + 1][j + 1], s.n[i][j], s.n[i][j + 1], s.n[i + 1][j + 1]);
                    m.tri_n(Mat::Glass, s.p[i][j], s.p[i + 1][j + 1], s.p[i + 1][j], s.n[i][j], s.n[i + 1][j + 1], s.n[i + 1][j]);
                }
            }
            // Farms in stacked rings at both ends.
            for e in [-1.0, 1.0] {
                for i in 0..5 {
                    m.el(Kind::Slab, "farm ring");
                    let z = e * (q * 1.15 + i as f64 * r * 0.075);
                    m.lathe(k.frame, 0.0, 0.0, &[(r * 0.2, z - r * 0.03), (r * 0.27, z - r * 0.03), (r * 0.27, z + r * 0.03), (r * 0.2, z + r * 0.03), (r * 0.2, z - r * 0.03)], 48, 0.0, TAU, 2);
                    m.tube(Mat::Glazing, 0.0, 0.0, r * 0.265, r * 0.274, z - r * 0.018, z + r * 0.018, 48, 0.0, TAU);
                }
            }
            m.el(Kind::Beam, "axle");
            m.drum(k.metal, 0.0, 0.0, r * 0.05, -q - r * 0.42, q + r * 0.42, 28);
            axis = q + r * 0.42;
            spin(m, q);
            m.fact("Radius of the sphere", format!("{} m", q as i64));
        }
        5 => {
            let l = r * 1.9;
            lattice(m, k.metal, p3(-l * 0.5, 0.0, 0.0), p3(l * 0.5, 0.0, 0.0), r * 0.035);
            for i in 0..9 {
                let x = lerp(-0.3, 0.3, i as f64 / 8.0) * l;
                let a = (i % 4) as f64 * PI * 0.5 + 0.4;
                let q = r * rng.range(0.045, 0.075);
                let long = r * rng.range(0.22, 0.4);
                let d = if i % 3 == 2 { p3(1.0, 0.0, 0.0) } else { p3(0.0, cos(a), sin(a)) };
                let o = p3(x, r * 0.09 * cos(a), r * 0.09 * sin(a));
                let u = unit(cross(d, p3(0.21, 0.35, 0.9)));
                let v = cross(d, u);
                let s = Shell::new(14, 20, true, &|t, g| {
                    let e = if t < 0.1 { root(max(0.05, 1.0 - (1.0 - t / 0.1) * (1.0 - t / 0.1))) } else if t > 0.9 { root(max(0.05, 1.0 - (1.0 - (1.0 - t) / 0.1) * (1.0 - (1.0 - t) / 0.1))) } else { 1.0 };
                    add(add(o, mul(d, long * t)), add(mul(u, q * e * cos(g * TAU)), mul(v, q * e * sin(g * TAU))))
                });
                hull(m, &s, if i % 2 == 0 { 0 } else { p[5] }, k, &all);
            }
            for x in [-0.46, -0.36, 0.36, 0.46] {
                for q in [-1.0, 1.0] {
                    panel(m, p3(x * l, q * r * 0.42, 0.0), p3(0.0, 1.0, 0.0), unit(p3(0.8, 0.0, 0.6)), r * 0.7, r * 0.15);
                    m.limb(k.metal, p3(x * l, 0.0, 0.0), p3(x * l, q * r * 0.78, 0.0), r * 0.007, r * 0.005, 6);
                }
            }
            axis = r * 0.12;
        }
        6 => {
            lattice(m, k.metal, p3(-r * 0.75, 0.0, 0.0), p3(r * 0.75, 0.0, 0.0), r * 0.03);
            for e in [-1.0, 1.0] {
                let q = r * 0.2;
                let s = Shell::new(26, 40, true, &|u, v| {
                    // A drum whose floor is away from the axle.
                    let f = root(max(0.03, 1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0) * (2.0 * u - 1.0) * (2.0 * u - 1.0)));
                    p3(e * (r * 0.72 + r * 0.26 * u), q * f * cos(v * TAU), e * q * f * sin(v * TAU))
                });
                hull(m, &s, p[5], k, &all);
                for i in 0..6 {
                    let a = i as f64 / 6.0 * TAU;
                    m.limb(k.metal, p3(e * r * 0.1, 0.0, 0.0), p3(e * r * 0.8, q * cos(a), q * sin(a)), r * 0.005, r * 0.005, 4);
                }
            }
            hub(m, p[1], r * 0.1, r * 0.1, k);
            spin(m, r * 0.95);
        }
        7 => {
            // Land on the inner face of a ring, held in by walls only.
            let h = r * 0.2;
            let rows = 160;
            let s = Shell::new(rows, 16, false, &|u, v| {
                let u = if u >= 1.0 { 0.0 } else { u };
                // A floor with raised rims.
                let t = 2.0 * v - 1.0;
                let q = r - r * 0.13 * t * t * t * t * t * t;
                p3(q * cos(u * TAU), q * sin(u * TAU), -h * t)
            });
            hull(m, &s, p[5], k, &all);
            inside(m, &s, 1, 15, p[6], r * 0.13, rng);
            m.el(Kind::Railing, "rim");
            for j in [0, 16] {
                let mut line = Vec::new();
                for i in 0..rows + 1 {
                    line.push(s.p[i][j]);
                }
                pipe(m, k.frame, &line, &|_| r * 0.012, 8);
            }
            arms(m, p[2], r * 0.1, r * 0.99, 0.0, w * 0.55, k);
            hub(m, p[1], r * 0.12, r * 0.11, k);
            spin(m, r);
        }
        8 => {
            let turns = 3.0;
            let a = r * 0.1;
            let at = |t: f64| { let g = t * turns * TAU; p3(r * 0.82 * cos(g), r * 0.82 * sin(g), r * 1.3 * (t - 0.5)) };
            let sp = Spine::path(220, &at);
            let l = sp.long();
            let s = Shell::new(220, 20, true, &|u, v| {
                let e = root(sin(PI * limit(u * 0.96 + 0.02, 0.0, 1.0)));
                sp.point(u * l, a * min(1.0, e * 1.6) * cos(v * TAU), a * min(1.0, e * 1.6) * sin(v * TAU))
            });
            hull(m, &s, p[5], k, &all);
            m.el(Kind::Beam, "axle");
            m.drum(k.metal, 0.0, 0.0, r * 0.05, -r * 0.7, r * 0.7, 24);
            for i in 0..25 {
                let o = at(i as f64 / 24.0);
                m.limb(k.frame, p3(0.0, 0.0, o.z), o, w * 0.5, w * 0.4, 8);
            }
            hub(m, p[1], r * 0.1, r * 0.14, k);
            axis = r * 0.7;
            spin(m, r * 0.82);
        }
        9 => {
            let seed = k.seed;
            let rock = |u: f64, v: f64, inner: f64| {
                let g = PI * (0.01 + 0.98 * u);
                let (x, y, z) = (sin(g) * cos(v * TAU), sin(g) * sin(v * TAU), -cos(g));
                let n = noise(x * 2.1 + 9.0, y * 2.1 + z * 1.3 + 9.0, seed) * 0.5 + noise(x * 5.0 + 20.0, z * 5.0 + y * 2.0 + 20.0, seed) * 0.24 + noise(x * 13.0 + 40.0, y * 13.0 + z * 9.0 + 40.0, seed) * 0.08;
                let q = r * (0.36 + 0.5 * n) * inner;
                p3(q * x * 1.35, q * y, q * z * 0.86)
            };
            let s = Shell::new(70, 110, true, &|u, v| rock(u, v, 1.0));
            m.el(Kind::Terrain, "rock");
            s.sheet(m, Mat::Stone, 0.0);
            // Windows, domes and towers grow out of it.
            for i in 0..34 {
                let (u, v) = (rng.range(0.16, 0.84), rng.unit());
                let o = s.on(u, v, -r * 0.01);
                let up = unit(sub(s.on(u, v, r * 0.1), o));
                let q = r * rng.range(0.015, 0.05);
                if i % 3 == 0 {
                    m.el(Kind::Window, "dome in the rock");
                    ball(m, Mat::Glazing, o, q * 1.5, 14);
                    let a = unit(cross(up, p3(0.2, 0.4, 0.9)));
                    let b = cross(up, a);
                    let mut ring = Vec::new();
                    for g in 0..25 {
                        let g = g as f64 / 24.0 * TAU;
                        ring.push(add(o, add(mul(up, r * 0.014), add(mul(a, q * 1.5 * cos(g)), mul(b, q * 1.5 * sin(g))))));
                    }
                    pipe(m, k.frame, &ring, &|_| q * 0.12, 6);
                } else {
                    m.el(Kind::Wall, "tower on the rock");
                    let h = q * rng.range(2.0, 7.0);
                    m.limb(k.frame, o, add(o, mul(up, h)), q * 0.7, q * 0.45, 10);
                    for f in 1..6 {
                        let c = add(o, mul(up, h * f as f64 / 6.0));
                        m.limb(Mat::Glazing, c, add(c, mul(up, h * 0.05)), q * 0.74, q * 0.72, 10);
                    }
                    m.limb(k.metal, add(o, mul(up, h)), add(o, mul(up, h * 1.4)), q * 0.06, q * 0.02, 5);
                }
            }
            m.place(r * 0.62, 0.0, lift, 0.0);
            torus(m, r * 0.33, r * 0.045, 0.0, p, k, rng);
            m.place(0.0, 0.0, lift, 0.0);
            axis = r * 0.42;
        }
        _ => {
            let n = 5 + rng.below(4);
            for ring in 0..2 {
                for i in 0..n {
                    let a = (i as f64 + 0.5 * ring as f64) / n as f64 * TAU;
                    let (d, e) = (p3(cos(a), sin(a), 0.0), p3(-sin(a), cos(a), 0.0));
                    let l = r * if ring == 0 { 0.92 } else { 0.62 };
                    let rise = r * if ring == 0 { 0.12 } else { 0.42 };
                    let s = Shell::new(26, 20, true, &|u, v| {
                        let g = v * TAU;
                        let q = r * 0.2 * root(sin(PI * (0.03 + 0.94 * u))) * (0.55 + 0.6 * u);
                        add(add(mul(d, r * 0.06 + l * u), p3(0.0, 0.0, rise * u * u)), add(mul(e, q * cos(g)), p3(0.0, 0.0, -q * 0.38 * sin(g))))
                    });
                    hull(m, &s, p[5], k, &all);
                }
            }
            hub(m, p[1], r * 0.13, r * 0.14, k);
            axis = r * 0.2;
            spin(m, r * 0.9);
        }
    }
    // The long axis of a cylinder lies flat, so its wings stand beside it.
    if body != 2 && body != 5 {
        power(m, p[3], r, axis, k, rng);
    }
    docks(m, p[4], r, -axis, k, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    m.fact("Span", format!("{} m", (r * 2.0) as i64));
    lift + r
}

/// A small ball, smooth.
fn ball(m: &mut Model, mat: Mat, o: V3, r: f64, n: usize) {
    let s = Shell::new(n / 2 + 1, n, true, &|u, v| {
        let g = PI * (0.001 + 0.998 * u);
        p3(o.x + r * sin(g) * cos(v * TAU), o.y + r * sin(g) * sin(v * TAU), o.z - r * cos(g))
    });
    s.sheet(m, mat, 0.0);
}

/// Domes, tubes between them, and what a settlement needs outside.
fn domes(m: &mut Model, r: f64, p: &Vec<usize>, k: &Look, rng: &mut Rng) -> f64 {
    let red = rng.chance(0.6);
    m.fact("Setting", if red { "Mars" } else { "Moon" }.to_string());
    let seed = k.seed;
    let mut list: Vec<(V2, f64)> = vec![(p2(0.0, 0.0), r * 0.3)];
    for i in 0..60 {
        if list.len() > 8 {
            break;
        }
        let q = r * rng.range(0.1, 0.21);
        let a = i as f64 * 2.399963;
        let d = r * rng.range(0.4, 0.85);
        let o = p2(d * cos(a), d * sin(a));
        let mut clear = true;
        for b in list.iter() {
            clear = clear && dist2(o, b.0) > (q + b.1) * 1.12;
        }
        if clear {
            list.push((o, q));
        }
    }
    m.el(Kind::Terrain, "regolith");
    let dust = if red { Mat::Earth } else { Mat::Concrete };
    let craters: Vec<(V2, f64)> = (0..40).map(|_| { let a = rng.range(0.0, TAU); let d = r * rng.range(1.3, 6.0); (p2(d * cos(a), d * sin(a)), r * rng.range(0.05, 0.5)) }).collect();
    let high = |x: f64, y: f64| -> f64 {
        let d = root(x * x + y * y) / r;
        let far = smooth(limit((d - 1.1) / 1.2, 0.0, 1.0));
        let mut z = far * r * (0.06 * noise(x / r * 3.0 + 50.0, y / r * 3.0 + 50.0, seed) + 0.02 * noise(x / r * 11.0 + 50.0, y / r * 11.0 + 50.0, seed));
        z += smooth(limit((d - 2.6) / 3.5, 0.0, 1.0)) * r * 1.5 * noise(x / r * 0.8 + 50.0, y / r * 0.8 + 50.0, seed) * noise(x / r * 2.0 + 90.0, y / r * 2.0 + 90.0, seed);
        for c in craters.iter() {
            let e = dist2(p2(x, y), c.0) / c.1;
            if e < 1.6 {
                z += far * c.1 * if e < 1.0 { 0.22 * e * e - 0.16 } else { 0.06 * (1.6 - e) / 0.6 };
            }
        }
        z
    };
    let reach = min(4200.0, r * 6.5);
    let ground = Shell::new(110, 160, true, &|u, v| {
        let d = reach * (1.0 - u) * (0.12 + 0.88 * (1.0 - u)) + 0.5;
        let (x, y) = (d * cos(v * TAU), d * sin(v * TAU));
        p3(x, y, high(x, y) - 0.05)
    });
    let mut g = Vec::new();
    for row in ground.p.iter() {
        g.push(row.clone());
    }
    m.grid(dust, &g, true, 1);
    for (n, (o, q)) in list.iter().enumerate() {
        let (o, q) = (*o, *q);
        let flat = rng.range(0.62, 0.95);
        let at = |g: f64, a: f64, e: f64| p3(o.x + (q + e) * cos(g) * cos(a), o.y + (q + e) * cos(g) * sin(a), 1.2 + (q + e) * flat * sin(g));
        let s = Shell::new(12, 28, true, &|u, v| at(u * PI * 0.498, v * TAU, 0.0));
        m.el(Kind::Window, "dome");
        s.sheet(m, Mat::Glass, 0.0);
        let look = Look { frame: k.frame, metal: k.metal, glass: Mat::Glass, deep: max(0.5, q * 0.03), seed };
        // The frame alone, since the glass is there already.
        skin(m, &s, [2, 3, 1, 4, 2, 10][p[5]], &look, &|_, _| true);
        m.el(Kind::Footing, "ring wall");
        m.tube(k.frame, o.x, o.y, q * 0.99, q * 1.06, 0.0, 2.6, 48, 0.0, TAU);
        m.el(Kind::Terrain, "garden");
        m.drum(if p[6] == 0 { Mat::Crop } else { Mat::Grass }, o.x, o.y, q * 0.985, 0.0, 1.0, 48);
        if p[6] == 3 || n == 0 {
            m.drum(Mat::Water, o.x + q * 0.35, o.y - q * 0.3, q * 0.26, 1.0, 1.12, 32);
        }
        // A town of round terraces under the largest, trees under all.
        let houses = if n == 0 { 26 } else { 9 };
        for i in 0..houses {
            let a = i as f64 * 2.399963;
            let d = q * 0.8 * root((i as f64 + 0.6) / houses as f64);
            let (x, y) = (o.x + d * cos(a), o.y + d * sin(a));
            let room = root(max(0.0, 1.0 - d * d / (q * q))) * q * flat;
            let h = min(room * 0.75, q * rng.range(0.1, 0.55));
            let w = q * rng.range(0.05, 0.085);
            m.el(Kind::Wall, "housing");
            let floors = max(1.0, h / 4.0) as usize;
            for f in 0..floors {
                let e = w * (1.0 - 0.4 * f as f64 / floors as f64);
                let z = 1.0 + 4.0 * f as f64;
                m.drum(Mat::Glazing, x, y, e * 0.92, z, z + 3.4, 16);
                m.drum(k.frame, x, y, e * 1.06, z + 3.4, z + 4.0, 16);
            }
        }
        m.el(Kind::Tree, "garden trees");
        for _ in 0..if p[6] == 2 { 90 } else { 34 } {
            let (a, d) = (rng.range(0.0, TAU), q * 0.92 * root(rng.unit()));
            bush(m, p3(o.x + d * cos(a), o.y + d * sin(a), 1.0), rng.range(1.6, 3.6), rng);
        }
        if n > 0 {
            // A pressed tunnel to the nearest dome already there.
            let mut near = 0;
            for j in 0..n {
                if dist2(o, list[j].0) - list[j].1 < dist2(o, list[near].0) - list[near].1 {
                    near = j;
                }
            }
            let b = list[near];
            let l = dist2(o, b.0);
            let d = p3((b.0.x - o.x) / l, (b.0.y - o.y) / l, 0.0);
            m.el(Kind::Bridge, "tunnel");
            let (a, e) = (add(p3(o.x, o.y, 1.6), mul(d, q * 0.98)), add(p3(b.0.x, b.0.y, 1.6), mul(d, -b.1 * 0.98)));
            let c = max(3.4, r * 0.012);
            m.limb(k.frame, a, e, c, c, 18);
            let n = max(2.0, len(sub(e, a)) / (c * 1.5)) as usize;
            for i in 0..n + 1 {
                let o = mix(a, e, i as f64 / n as f64);
                m.limb(k.metal, sub(o, mul(d, c * 0.12)), add(o, mul(d, c * 0.12)), c * 1.09, c * 1.09, 18);
            }
        }
    }
    // Solar field, landing pads with ships, and tanks.
    m.el(Kind::Ornament, "solar field");
    for i in 0..9 {
        for j in 0..5 {
            panel(m, p3(-r * 1.35 + r * 0.11 * i as f64, r * (1.12 + 0.1 * j as f64), r * 0.03 + 1.5), p3(1.0, 0.0, 0.0), unit(p3(0.0, -0.8, -0.55)), r * 0.09, r * 0.05);
        }
    }
    for i in 0..3 {
        let (x, y) = (r * (1.15 + 0.12 * i as f64), r * (-0.55 + 0.45 * i as f64));
        m.el(Kind::Slab, "landing pad");
        let w = r * 0.13;
        m.drum(Mat::Concrete, x, y, w, 0.0, 0.8, 40);
        m.tube(Mat::AmberLight, x, y, w * 0.8, w * 0.85, 0.8, 0.95, 40, 0.0, TAU);
        if i < 2 {
            m.el(Kind::Furniture, "ship");
            let q = w * 0.24;
            let h = w * 2.6;
            m.lathe(if red { Mat::Chrome } else { Mat::Whitewash }, x, y, &[(q, 0.8 + h * 0.03), (q, 0.8 + h * 0.62), (q * 0.86, 0.8 + h * 0.78), (q * 0.55, 0.8 + h * 0.91), (0.0, 0.8 + h)], 28, 0.0, TAU, 1);
            for a in [0.6, 0.6 + PI] {
                m.hexa(Mat::DarkMetal, fin(p3(x + q * 1.35 * cos(a), y + q * 1.35 * sin(a), 0.8 + h * 0.12), p3(cos(a), sin(a), 0.0), p3(0.0, 0.0, 1.0), q * 0.5, h * 0.08, q * 0.05));
            }
        }
    }
    m.el(Kind::Ornament, "tanks");
    for i in 0..6 {
        let (x, y) = (r * (-1.15 + 0.1 * (i % 3) as f64), r * (-0.75 - 0.1 * (i / 3) as f64));
        ball(m, Mat::Whitewash, p3(x, y, r * 0.045), r * 0.035, 20);
        m.drum(k.metal, x, y, r * 0.02, 0.0, r * 0.02, 12);
    }
    m.fact("Domes", format!("{}", list.len()));
    m.focus = Some([-r * 1.05, -r * 1.05, 0.0, r * 1.25, r * 1.1, r * 0.3]);
    r * 0.3
}
