//! Cities in one building. A form gives one or more surfaces, and the skin,
//! the openings, the links, the foot and the top work on any of them.

use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;
use crate::shell::*;

const FORMS: &[Move] = &[
    ("truss-pyramid", "Open pyramid of trusses", 2), ("mountain", "Mountain", 1), ("loop", "Folded loop", 2), ("hoop", "Standing ring", 2),
    ("ring-deck", "Ring in the sky", 2), ("orb", "Sphere", 1), ("hills", "Terraced hills", 1), ("gate", "Great arch", 1),
    ("tree", "Tree with pods", 2), ("waisted", "Waisted lattice tower", 1), ("ziggurat", "Spiral ramp", 1), ("nautilus", "Spiral shell", 2),
    ("linked", "Towers linked by sky streets", 2), ("cloud", "Cloud of spheres", 2), ("wall-city", "Two long walls", 1), ("walker", "City on legs", 2),
];
const CUTS: &[Move] = &[("closed", "Closed", 0), ("portholes", "Great round openings", 1), ("slot", "Tall slot", 1), ("bites", "Eroded", 2), ("breaks", "Open garden floors", 0), ("groove", "Spiral opening", 1)];
const LINKS: &[Move] = &[
    ("alone", "Alone", 0), ("sky-streets", "Sky streets to side towers", 1), ("orbit", "Ring around it", 1), ("capsules", "Plugged-in capsules", 1),
    ("monorail", "Winding monorail", 1), ("satellites", "Satellite towers on tubes", 1), ("farms", "Farm discs", 1), ("piers", "Landing decks", 1),
];
const FEET: &[Move] = &[("square-foot", "Paved square", 0), ("lagoon", "Lagoon", 0), ("columns", "Raised on columns", 1), ("mounds", "Planted mounds", 0), ("plinth", "Stepped plinth", 0), ("sea", "On the open sea", 1)];
const TOPS: &[Move] = &[
    ("bare", "Bare", 0), ("spire", "Spire", 0), ("crown-ring", "Floating ring", 1), ("cupola", "Glass dome", 0), ("turbines", "Wind turbines", 1),
    ("roof-farm", "Roof farm", 0), ("beacons", "Cluster of masts", 0), ("petal-crown", "Open petals", 1), ("tether", "Space elevator", 2),
];
const MADE: &[Move] = &[("pale", "White", 0), ("silver", "Steel", 0), ("sand", "Pale stone", 0), ("copper", "Bronze", 0), ("raw", "Concrete", 0), ("dark", "Black metal", 0), ("clay", "Terracotta", 0), ("cedar", "Timber", 0)];
const MATS: [Mat; 8] = [Mat::Whitewash, Mat::Steel, Mat::Limestone, Mat::Bronze, Mat::Concrete, Mat::DarkMetal, Mat::ClayTile, Mat::Timber];

pub const GRAMMAR: Grammar = Grammar {
    id: "arcology", name: "Megastructure",
    families: &[("Form", FORMS), ("Skin", SKINS), ("Openings", CUTS), ("Links", LINKS), ("Foot", FEET), ("Top", TOPS), ("Material", MADE)],
};

fn fit(p: &Vec<usize>, tall: f64) -> f64 {
    let (form, skin, cut, link, foot, top) = (p[0], p[1], p[2], p[3], p[4], p[5]);
    let mut s = 0.0;
    // A tether wants one axis to stand on.
    if top == 8 && [2, 3, 4, 7, 12, 13, 14, 15].contains(&form) {
        s -= 8.0;
    }
    if [2, 3, 7, 14].contains(&form) && [2, 6].contains(&link) || form == 0 && link > 0 || [8, 12, 13, 15].contains(&form) && link > 0 && link != 3 {
        s -= 4.0;
    }
    if [0, 8, 12, 13, 15].contains(&form) && foot == 2 || form == 5 && foot != 2 && foot != 1 {
        s -= 2.0;
    }
    if [6, 10].contains(&form) && [7, 8, 0, 11].contains(&skin) || form == 9 && [2, 3, 10].contains(&skin) || form == 1 && [7, 2, 10].contains(&skin) {
        s += 2.5;
    }
    if [5, 13].contains(&form) && [2, 3, 4, 9].contains(&skin) || [2, 3, 7].contains(&form) && [2, 5, 11].contains(&skin) {
        s += 1.5;
    }
    if (skin == 3 || skin == 4 || skin == 9) && (cut == 3 || cut == 1) || top == 5 && [2, 3, 5, 9].contains(&form) {
        s -= 2.0;
    }
    if tall > 900.0 && skin == 8 {
        s -= 2.0;
    }
    s
}

struct Site {
    r: f64,
    h: f64,
    look: Look,
    seed: u64,
    pods: bool,
}

/// Rows and columns that keep cells near a size, within what is worth drawing.
fn net(long: f64, around: f64, s: &Site) -> (usize, usize) {
    let cell = max(4.0, max(long / 84.0, around / 132.0));
    let even = |x: f64| (max(2.0, ceil(x / 2.0)) as usize) * 2;
    let _ = s;
    (even(long / cell), even(around / cell / 1.15))
}

/// The way openings are cut from any surface.
fn gone(cut: usize, seed: u64, u: f64, v: f64) -> bool {
    match cut {
        1 => {
            for (a, b, r) in [(0.3, 0.12, 0.09), (0.55, 0.42, 0.12), (0.75, 0.75, 0.08), (0.42, 0.68, 0.07)] {
                let dv = (v - b + 1.5) % 1.0 - 0.5;
                if (u - a) * (u - a) + dv * dv * 1.4 < r * r {
                    return true;
                }
            }
            false
        }
        2 => u > 0.12 && u < 0.86 && v > 0.825 && v < 0.895,
        3 => noise(u * 9.0, v * 12.0, seed) > 0.72,
        4 => (u * 7.0) % 1.0 > 0.88 && u < 0.97,
        5 => (v - u * 2.2 + 3.0) % 1.0 < 0.07 && u > 0.05 && u < 0.95,
        _ => false,
    }
}

/// One body: skin, and gardens where the skin is open.
fn body(m: &mut Model, sh: &Shell, skin_: usize, cut: usize, s: &Site, rng: &mut Rng) {
    let (r, c) = (sh.rows() as f64, sh.cols() as f64);
    if s.pods {
        // Plugged into the surface, and square to it.
        m.el(Kind::Wall, "capsules");
        let w = max(3.0, s.r * 0.026);
        let n = limit(r * c / 22.0, 12.0, 150.0) as usize;
        for i in 0..n {
            let (u, v) = (0.05 + 0.88 * (i as f64 + 0.5) / n as f64, (i as f64 * 0.381966) % 1.0);
            let k = w * rng.range(0.8, 1.25);
            m.tint = rng.range(-90.0, 90.0) as i8;
            m.bar(s.look.frame, sh.on(u, v, -k), sh.on(u, v, k * 1.8), k * 1.5, k * 1.3);
            m.tint = 0;
            m.bar(Mat::Glazing, sh.on(u, v, k * 1.75), sh.on(u, v, k * 1.85), k * 1.2, k);
        }
    }
    skin(m, sh, skin_, &s.look, &|i, j| !gone(cut, s.seed, (i as f64 + 0.5) / r, (j as f64 + 0.5) / c));
    if cut == 0 {
        return;
    }
    // Behind an opening stands an inner wall with a garden in front.
    m.el(Kind::Wall, "sky garden");
    let back = s.look.deep * 6.0;
    for i in 0..sh.rows() {
        for j in 0..sh.cols() {
            if !gone(cut, s.seed, (i as f64 + 0.5) / r, (j as f64 + 0.5) / c) {
                continue;
            }
            let (a, b, x, y) = (sh.off(i, j, -back), sh.off(i, j + 1, -back), sh.off(i + 1, j + 1, -back), sh.off(i + 1, j, -back));
            m.quad(if (i + j) % 3 == 0 { s.look.frame } else { Mat::Glass }, a, b, x, y);
            let (p, q) = (sh.off(i, j, 0.0), sh.off(i, j + 1, 0.0));
            m.quad(Mat::Grass, p, q, b, a);
            m.quad(s.look.frame, a, b, q, p);
            if rng.chance(0.5) {
                bush(m, mix(mix(p, q, rng.unit()), a, rng.range(0.1, 0.7)), s.look.deep * rng.range(1.0, 2.2), rng);
            }
        }
    }
}

/// A round body on an upright axis.
fn turned(s: &Site, x: f64, y: f64, h: f64, r: &dyn Fn(f64, f64) -> f64) -> Shell {
    let mut wide = 0.0;
    for i in 0..9 {
        wide = max(wide, r(i as f64 / 8.0, 0.0));
    }
    let (a, b) = net(h, TAU * wide, s);
    Shell::new(a, b, true, &|u, v| {
        let k = r(u, v * TAU);
        p3(x + k * cos(v * TAU), y + k * sin(v * TAU), h * u)
    })
}

/// A flat lid for a round body.
fn lid(m: &mut Model, mat: Mat, sh: &Shell) {
    let n = sh.rows();
    let mut ring = Vec::new();
    for j in 0..sh.cols() {
        ring.push(p2(sh.p[n][j].x, sh.p[n][j].y));
    }
    m.el(Kind::Roof, "roof");
    m.cap(mat, &ring, sh.p[n][0].z, true);
}

/// A tube with floors around a line, `a` across and `b` high.
fn tube(m: &mut Model, line: &Vec<V3>, about: Option<V3>, a: f64, b: f64, box_: f64, skin_: usize, cut: usize, s: &Site, rng: &mut Rng) {
    let sp = Spine::new(line.clone(), &|i| match about {
        // A line that stands up turns its back to a middle.
        Some(c) => unit(sub(line[i], c)),
        None => p3(0.03, 0.05, 1.0),
    });
    let (rows, cols) = net(sp.long(), TAU * (a + b) * 0.55, s);
    let cols = max(8.0, cols as f64) as usize;
    let l = sp.long();
    let sh = Shell::new(rows, cols, true, &|u, v| {
        let g = v * TAU;
        let (c, d) = (cos(g), sin(g));
        // From an ellipse to nearly a box.
        let f = |x: f64| if x < 0.0 { -root(-x) } else { root(x) };
        sp.point(u * l, a * lerp(c, f(c), box_), b * lerp(d, f(d), box_))
    });
    body(m, &sh, skin_, cut, s, rng);
}

/// Walkable tube with a glass skin between two points.
fn street(m: &mut Model, a: V3, b: V3, w: f64, s: &Site) {
    m.el(Kind::Bridge, "sky street");
    let l = len(sub(b, a));
    let sag = l * 0.05;
    let sp = Spine::path(max(6.0, l / 6.0) as usize, &|t| add(mix(a, b, t), p3(0.0, 0.0, sag * 4.0 * t * (1.0 - t))));
    sweep(m, s.look.frame, &sp, &|_| slab(-w, -w * 0.16, w, 0.0), 0);
    sweep(m, Mat::Glass, &sp, &|_| slab(-w * 0.92, 0.0, w * 0.92, w * 0.75), 0);
    sweep(m, s.look.frame, &sp, &|_| slab(-w * 1.05, w * 0.75, w * 1.05, w * 0.85), 0);
    let n = (l / max(3.0, w * 0.9)) as usize;
    for i in 0..n + 1 {
        let q = l * i as f64 / max(1.0, n as f64);
        for x in [-w, w] {
            m.bar(s.look.metal, sp.point(q, x, 0.0), sp.point(q, x, w * 0.8), 0.25, 0.25);
        }
    }
}

pub fn build(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    raise(m, text, wide, high, rng, true)
}

/// The structure, with ground and a city around it if `site` is set.
pub fn raise(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng, site: bool) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &|p| fit(p, high), rng);
    let (form, skin_, cut, link, foot, top) = (p[0], p[1], p[2], p[3], p[4], p[5]);
    let mat = MATS[p[6]];
    let metal = [Mat::Steel, Mat::Whitewash, Mat::DarkMetal, Mat::Bronze][rng.below(4)];
    let seed = rng.next();
    let (r, h) = (wide * 0.5, high);
    let deep = max(1.0, max(h / 260.0, wide / 200.0));
    let s = Site { r, h, seed, look: Look { frame: mat, metal, glass: Mat::Glazing, deep, seed }, pods: link == 3 };
    let lift = if foot == 2 { h * 0.06 } else { 0.0 };
    m.place(0.0, 0.0, lift, 0.0);
    // Where the top stands, and the widest radius at a height, for the links.
    let mut peak = (p3(0.0, 0.0, h), r * 0.2);
    let mut foot_r = r;
    let mut girth: Vec<f64> = vec![r; 11];
    let k0 = rng.unit();
    let k1 = rng.unit();
    match form {
        0 => {
            // Layers of a great space frame, with towers hung inside it.
            m.el(Kind::Beam, "great truss");
            let n = 4;
            let step = wide / n as f64;
            let rise = h / n as f64;
            let fat = step * 0.028;
            let node = |i: usize, j: usize, k: usize| p3(-r + step * (i as f64 + 0.5 * k as f64), -r + step * (j as f64 + 0.5 * k as f64), rise * k as f64);
            for k in 0..n {
                let e = n - k;
                for i in 0..e + 1 {
                    for j in 0..e + 1 {
                        let o = node(i, j, k);
                        if i < e {
                            m.limb(mat, o, node(i + 1, j, k), fat, fat, 10);
                        }
                        if j < e {
                            m.limb(mat, o, node(i, j + 1, k), fat, fat, 10);
                        }
                        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            if i >= a && j >= b && i - a < e && j - b < e {
                                m.limb(mat, o, node(i - a, j - b, k + 1), fat, fat, 10);
                            }
                        }
                        m.dome(metal, o.x, o.y, o.z, fat * 2.4, 1.0, 12);
                    }
                }
                // Hung between the layers: blocks with a skin of their own.
                for i in 0..e {
                    for j in 0..e {
                        if rng.chance(0.2) {
                            continue;
                        }
                        let o = node(i, j, k);
                        let q = step * rng.range(0.13, 0.24);
                        let tall = rise * rng.range(0.55, 0.92);
                        let (x, y) = (o.x + step * 0.5, o.y + step * 0.5);
                        let sides = 4 + rng.below(3);
                        let turn = rng.range(0.0, 1.2);
                        let sh = {
                            let (a, b) = net(tall, TAU * q * 1.6, &s);
                            Shell::new(a, b, true, &|u, v| {
                                let g = v * TAU;
                                let w = q * (1.0 + 0.09 * cos(sides as f64 * (g - turn * u)));
                                p3(x + w * cos(g), y + w * sin(g), o.z + tall * u)
                            })
                        };
                        body(m, &sh, skin_, 0, &Site { r, h, seed, look: Look { frame: mat, metal, glass: Mat::Glazing, deep: 1.2, seed }, pods: false }, rng);
                        lid(m, Mat::Grass, &sh);
                    }
                }
            }
            peak = (p3(0.0, 0.0, h), fat * 3.0);
        }
        1 | 5 | 6 | 9 | 10 => {
            let lobes = 3.0 + (k0 * 4.0).floor();
            let turns = 3.0 + (k1 * 3.0).floor();
            let shape = |t: f64, a: f64| -> f64 {
                match form {
                    1 => {
                        let f = 1.0 - t;
                        r * (0.045 + 0.955 * f * root(f) * (0.55 + 0.45 * f)) * (1.0 + 0.16 * f * cos(lobes * a + 2.0 * t))
                    }
                    5 => {
                        // The ball starts a little above its south pole.
                        let z = lerp(-0.86, 0.93, t);
                        min(r, h * 0.56) * root(1.0 - z * z)
                    }
                    6 => {
                        let n = 9.0;
                        let e = (t * n).floor() / n;
                        r * (1.0 - 0.82 * e) * (0.78 + 0.24 * cos(2.0 * a + k0 * 6.0 + 1.6 * e) + 0.17 * cos(3.0 * a + k1 * 6.0 - 2.4 * e))
                    }
                    9 => {
                        let e = t - 0.62;
                        r * (0.42 + 0.85 * e * e / 0.3844 * 0.62) * (1.0 + 0.03 * cos(lobes * a + 3.0 * t))
                    }
                    _ => {
                        // The way up is one long spiral ledge.
                        let g = ((a / TAU) % 1.0 + 1.0) % 1.0;
                        let e = limit(((t * turns - g).floor() + g + 1.0) / (turns + 1.0), 0.0, 1.0);
                        r * (1.0 - 0.8 * e)
                    }
                }
            };
            let sh = turned(&s, 0.0, 0.0, if form == 5 { min(h, wide * 0.95) } else { h }, &shape);
            body(m, &sh, skin_, cut, &s, rng);
            lid(m, if top == 5 { Mat::Crop } else if form == 6 || form == 10 { Mat::Grass } else { mat }, &sh);
            let tip = sh.p[sh.rows()][0].z;
            for i in 0..11 {
                girth[i] = shape(i as f64 / 10.0, 0.4);
            }
            peak = (p3(0.0, 0.0, tip), shape(1.0, 0.0));
            foot_r = shape(0.0, 0.0);
        }
        2 => {
            // Two leaning legs, a bent foot and a bent head.
            let q = r * 0.72;
            let c = [p3(-q, -q, 0.0), p3(-q * 0.7, -q * 0.7, h * 0.5), p3(-q * 0.42, -q * 0.42, h), p3(q * 0.8, -q * 0.5, h * 0.93), p3(q * 0.42, q * 0.42, h * 0.98), p3(q * 0.7, q * 0.7, h * 0.5), p3(q, q, 0.0), p3(-q * 0.9, q * 0.95, h * 0.05), p3(-q, -q, 0.0)];
            let mut line = Vec::new();
            for i in 0..8 {
                for k in 0..10 {
                    // Rounded at each corner.
                    let t = k as f64 / 10.0;
                    let (a, b, d, e) = (c[(i + 7) % 8], c[i], c[(i + 1) % 8], c[(i + 2) % 8]);
                    let straight = mix(b, d, t);
                    let g = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                    let bent = p3(g(a.x, b.x, d.x, e.x), g(a.y, b.y, d.y, e.y), g(a.z, b.z, d.z, e.z));
                    let w = mix(straight, bent, 0.55);
                    line.push(p3(w.x, w.y, max(w.z, h * 0.07)));
                }
            }
            line.push(line[0]);
            tube(m, &line, Some(p3(0.0, 0.0, h * 0.5)), r * 0.2, r * 0.2, 0.85, skin_, cut, &s, rng);
            peak = (p3(-q * 0.42, -q * 0.42, h + r * 0.18), r * 0.1);
        }
        3 => {
            let q = min(h * 0.5, r);
            let mut line = Vec::new();
            for i in 0..97 {
                let a = i as f64 / 96.0 * TAU;
                line.push(p3(q * 0.8 * sin(a), 0.0, q - q * 0.8 * cos(a) + q * 0.02));
            }
            line[96] = line[0];
            let sp = Spine::new(line, &|i| { let a = i as f64 / 96.0 * TAU; p3(sin(a), 0.0, -cos(a)) });
            let l = sp.long();
            let (a, b) = net(l, q * 1.6, &s);
            let sh = Shell::new(a, b, true, &|u, v| sp.point(u * l, q * 0.24 * cos(v * TAU), q * 0.19 * sin(v * TAU)));
            body(m, &sh, skin_, cut, &s, rng);
            peak = (p3(0.0, 0.0, q * 1.99), q * 0.1);
        }
        4 | 12 => {
            // Towers, and what joins them up high.
            let n = if form == 4 { 4 + rng.below(3) } else { 5 + rng.below(4) };
            let mut towers: Vec<(V2, f64, f64, f64)> = Vec::new();
            for i in 0..n {
                let a = (i as f64 + rng.range(-0.12, 0.12)) / n as f64 * TAU + k0;
                let d = if form == 4 { r * 0.74 } else { r * rng.range(0.5, 0.8) };
                let tall = if form == 4 { h * rng.range(0.72, 1.0) } else { h * rng.range(0.55, 1.0) };
                towers.push((p2(d * cos(a), d * sin(a)), tall, r * rng.range(0.12, 0.17), a));
            }
            let lobes = 2.0 + (k1 * 4.0).floor();
            let twist = rng.range(-2.0, 2.0);
            let lean = rng.range(-0.12, 0.16);
            for (o, tall, w, a) in towers.iter() {
                let (a0, b0) = net(*tall, TAU * w, &s);
                let sh = Shell::new(a0, b0, true, &|u, v| {
                    let g = v * TAU;
                    let k = w * (1.12 - 0.35 * u) * (1.0 + 0.1 * cos(lobes * (g - twist * u)));
                    let e = lean * r * sin(PI * u);
                    p3(o.x - e * cos(*a) + k * cos(g), o.y - e * sin(*a) + k * sin(g), tall * u)
                });
                body(m, &sh, skin_, cut, &s, rng);
                lid(m, Mat::Grass, &sh);
            }
            if form == 4 {
                let z = h * 0.6;
                for q in 0..1 + rng.below(2) {
                    let z = z - q as f64 * h * 0.24;
                    let mut line = Vec::new();
                    for i in 0..97 {
                        let a = i as f64 / 96.0 * TAU;
                        line.push(p3(r * 0.74 * cos(a), r * 0.74 * sin(a), z + h * 0.03 * sin(2.0 * a + k1 * 6.0)));
                    }
                    line[96] = line[0];
                    tube(m, &line, None, r * 0.13, h * 0.035, 0.6, skin_, 0, &s, rng);
                }
            } else {
                for i in 0..n {
                    for f in [0.32, 0.52, 0.72] {
                        let j = (i + 1 + if rng.chance(0.25) { 1 } else { 0 }) % n;
                        let (a, b) = (&towers[i], &towers[j]);
                        let z = h * (f + rng.range(-0.05, 0.05));
                        if z > a.1 * 0.94 || z > b.1 * 0.94 {
                            continue;
                        }
                        let e = |t: &(V2, f64, f64, f64)| { let k = lean * r * sin(PI * z / t.1); p3(t.0.x - k * cos(t.3), t.0.y - k * sin(t.3), z) };
                        street(m, e(a), e(b), r * 0.035 + 2.0, &s);
                    }
                }
            }
            peak = (p3(towers[0].0.x, towers[0].0.y, towers[0].1), towers[0].2 * 0.7);
        }
        7 => {
            let mut line = Vec::new();
            let q = r * 0.78;
            for i in 0..65 {
                let t = i as f64 / 64.0;
                let c = cos(PI * t);
                // Steeper than a circle at the feet.
                let e = sin(PI * t);
                line.push(p3(-q * c * (0.86 + 0.14 * e), (k0 - 0.5) * r * 0.5 * c, h * 0.93 * root(e) * (0.94 + 0.06 * e)));
            }
            tube(m, &line, Some(p3(0.0, 0.0, h * 0.2)), r * 0.17, r * 0.12, 0.5, skin_, cut, &s, rng);
            peak = (p3(0.0, 0.0, h * 0.93 + r * 0.1), r * 0.1);
        }
        8 => {
            m.el(Kind::Column, "trunk");
            let core = Shell::new(40, 24, true, &|u, v| {
                let w = r * (0.055 + 0.13 * (1.0 - u) * (1.0 - u) * (1.0 - u)) * (1.0 + 0.12 * cos(5.0 * v * TAU + 4.0 * u));
                p3(w * cos(v * TAU), w * sin(v * TAU), h * 0.95 * u)
            });
            core.sheet(m, mat, 0.0);
            let n = 11 + rng.below(7);
            for i in 0..n {
                let t = lerp(0.3, 0.98, i as f64 / (n - 1) as f64);
                let a = i as f64 * 2.399963 + k0 * 6.0;
                let d = r * (1.05 - 0.75 * t) * rng.range(0.75, 1.0);
                let q = r * rng.range(0.13, 0.2) * (1.15 - 0.4 * t);
                let o = p3(d * cos(a), d * sin(a), h * t);
                m.el(Kind::Beam, "bough");
                let from = p3(0.0, 0.0, h * (t - 0.16));
                let mut pts = Vec::new();
                for k in 0..13 {
                    let e = k as f64 / 12.0;
                    pts.push(add(mix(from, add(o, p3(0.0, 0.0, -q * 0.5)), e), p3(0.0, 0.0, -h * 0.05 * sin(PI * e))));
                }
                pipe(m, mat, &pts, &|e| r * 0.032 * (1.3 - 0.6 * e), 10);
                let flat = rng.range(0.5, 0.9);
                let (a0, b0) = net(q * 2.4, TAU * q, &s);
                let sh = Shell::new(a0, b0, true, &|u, v| {
                    let g = PI * (0.02 + 0.93 * u);
                    p3(o.x + q * sin(g) * cos(v * TAU), o.y + q * sin(g) * sin(v * TAU), o.z - q * flat * cos(g))
                });
                body(m, &sh, skin_, 0, &s, rng);
                lid(m, Mat::Grass, &sh);
            }
            peak = (p3(0.0, 0.0, h * 0.95), r * 0.05);
            foot_r = r * 0.3;
        }
        11 => {
            // A tube that widens along a spiral, as a shell grows.
            let turns = 2.6;
            let g = 0.17;
            let grow = |t: f64| { let a = (t - 1.0) * turns * TAU; exp(g * a) };
            let mut line = Vec::new();
            for i in 0..121 {
                let t = i as f64 / 120.0;
                let a = t * turns * TAU + k0 * 6.0;
                let k = grow(t);
                line.push(p3(r * 0.66 * k * cos(a), r * 0.66 * k * sin(a), h * 0.22 * k + h * 0.75 * (1.0 - k) * (1.0 - 0.25 * k)));
            }
            let sp = Spine::path(120, &|t| line[(t * 120.0 + 0.5) as usize]);
            let l = sp.long();
            let (a, b) = net(l, r * 1.7, &s);
            let sh = Shell::new(a, b, true, &|u, v| {
                let q = r * 0.31 * grow(u * 0.97 + 0.02);
                sp.point(u * l, q * cos(v * TAU), max(q * 1.1 * sin(v * TAU), -h * 0.21))
            });
            body(m, &sh, skin_, cut, &s, rng);
            m.el(Kind::CurtainWall, "mouth");
            let n = sh.rows();
            let mut mid = p3(0.0, 0.0, 0.0);
            for j in 0..sh.cols() {
                mid = add(mid, mul(sh.p[n][j], 1.0 / sh.cols() as f64));
            }
            for j in 0..sh.cols() {
                m.tri(Mat::Glazing, mid, sh.p[n][j], sh.p[n][j + 1]);
                m.limb(mat, mid, sh.p[n][j], deep * 0.4, deep * 0.4, 5);
            }
            peak = (add(line[0], p3(0.0, 0.0, 0.0)), r * 0.03);
        }
        13 => {
            let n = 6 + rng.below(6);
            let mut balls: Vec<(V3, f64)> = Vec::new();
            for i in 0..n * 6 {
                if balls.len() >= n {
                    break;
                }
                let q = r * rng.range(0.17, 0.34);
                let a = i as f64 * 2.399963 + k0 * 6.0;
                let d = (r - q) * root(rng.unit());
                let o = p3(d * cos(a), d * sin(a), rng.range(h * 0.3, h) - q);
                let mut clear = o.z > q + h * 0.08;
                for b in balls.iter() {
                    clear = clear && len(sub(o, b.0)) > (q + b.1) * 0.98;
                }
                if clear {
                    balls.push((o, q));
                }
            }
            for i in 0..balls.len() {
                let (o, q) = balls[i];
                let (a, b) = net(PI * q, TAU * q, &s);
                let sh = Shell::new(a, b, true, &|u, v| p3(o.x + q * sin(PI * (0.01 + 0.98 * u)) * cos(v * TAU), o.y + q * sin(PI * (0.01 + 0.98 * u)) * sin(v * TAU), o.z - q * cos(PI * (0.01 + 0.98 * u))));
                body(m, &sh, skin_, cut, &s, rng);
                m.el(Kind::Column, "stem");
                let e = p3(o.x * 0.35, o.y * 0.35, -2.0);
                pipe(m, mat, &vec![e, mix(p3(e.x, e.y, o.z - q), p3(o.x, o.y, (o.z - q) * 0.5), 0.35), p3(o.x, o.y, o.z - q * 0.9)], &|t| q * (0.16 - 0.05 * t), 12);
                if i > 0 {
                    let (o2, q2) = balls[i - 1];
                    let d = unit(sub(o2, o));
                    street(m, add(o, mul(d, q * 0.95)), sub(o2, mul(d, q2 * 0.95)), 3.0 + r * 0.012, &s);
                }
            }
            let mut best = 0;
            for i in 0..balls.len() {
                if balls[i].0.z + balls[i].1 > balls[best].0.z + balls[best].1 {
                    best = i;
                }
            }
            peak = (add(balls[best].0, p3(0.0, 0.0, balls[best].1 * 0.99)), balls[best].1 * 0.2);
            foot_r = r * 0.45;
        }
        14 => {
            // Two walls with a garden valley between.
            let l = wide * 2.6;
            let thick = r * 0.12;
            for q in [-1.0, 1.0] {
                let bend = |t: f64| r * 0.35 * sin(t * TAU + k0 * 6.0);
                let (a, b) = net(h, l, &s);
                for e in [-1.0, 1.0] {
                    let sh = Shell::new(a, b, false, &|u, v| {
                        let v = if e < 0.0 { v } else { 1.0 - v };
                        p3(lerp(-l * 0.5, l * 0.5, v), q * r * 0.3 + bend(v) + e * thick * (1.0 - 0.3 * u), h * u)
                    });
                    body(m, &sh, skin_, cut, &s, rng);
                }
                m.el(Kind::Roof, "roof");
                let n = 80;
                for i in 0..n {
                    let (t, w) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                    let f = |t: f64, e: f64| p3(lerp(-l * 0.5, l * 0.5, t), q * r * 0.3 + bend(t) + e * thick * 0.7, h);
                    m.quad(Mat::Grass, f(t, -1.0), f(w, -1.0), f(w, 1.0), f(t, 1.0));
                    if i % 3 == 0 {
                        bush(m, f(t, rng.range(-0.8, 0.8)), deep * 2.0, rng);
                    }
                }
                for x in [0.0, 1.0] {
                    let c = |e: f64, u: f64| p3(lerp(-l * 0.5, l * 0.5, x), q * r * 0.3 + bend(x) + e * thick * (1.0 - 0.3 * u), h * u);
                    m.quad(mat, c(if x > 0.5 { -1.0 } else { 1.0 }, 0.0), c(if x > 0.5 { 1.0 } else { -1.0 }, 0.0), c(if x > 0.5 { 1.0 } else { -1.0 }, 1.0), c(if x > 0.5 { -1.0 } else { 1.0 }, 1.0));
                }
            }
            for i in 0..14 {
                let t = (i as f64 + 0.5) / 14.0;
                let y = r * 0.35 * sin(t * TAU + k0 * 6.0);
                let x = lerp(-l * 0.5, l * 0.5, t);
                let z = h * rng.range(0.25, 0.85);
                let e = r * 0.3 - thick * (1.0 - 0.3 * z / h);
                street(m, p3(x, y - e, z), p3(x + rng.range(-1.0, 1.0) * r * 0.1, y + e, z), 4.0 + r * 0.01, &s);
            }
            peak = (p3(0.0, 0.0, h), r * 0.05);
        }
        _ => {
            // A hull on telescopic legs.
            let z = h * 0.34;
            let (a, b) = net(h * 0.6, TAU * r * 0.6, &s);
            let sh = Shell::new(a, b, true, &|u, v| {
                let g = PI * (0.03 + 0.94 * u);
                let k = root(sin(g));
                p3(r * 0.78 * k * cos(v * TAU), r * 0.42 * k * sin(v * TAU), z + h * 0.33 * (1.0 - cos(g)))
            });
            body(m, &sh, skin_, cut, &s, rng);
            m.el(Kind::Column, "legs");
            for i in 0..8 {
                let x = r * lerp(-0.6, 0.6, (i / 2) as f64 / 3.0);
                let q = if i % 2 == 0 { 1.0 } else { -1.0 };
                let hip = p3(x, q * r * 0.33, z + h * 0.14);
                let step = rng.range(-0.12, 0.12) * r;
                let knee = p3(x + step * 0.6, q * r * 0.66, z * 1.12);
                let toe = p3(x + step, q * r * 0.78, 0.0);
                m.limb(mat, hip, knee, r * 0.055, r * 0.045, 14);
                m.limb(metal, knee, toe, r * 0.034, r * 0.03, 12);
                m.dome(metal, knee.x, knee.y, knee.z - r * 0.05, r * 0.062, 1.0, 14);
                m.drum(mat, toe.x, toe.y, r * 0.09, 0.0, h * 0.018, 20);
            }
            peak = (p3(0.0, 0.0, z + h * 0.655), r * 0.2);
            girth = vec![r * 0.6; 11];
        }
    }
    links(m, link, skin_, &s, &girth, rng);
    crown(m, top, peak.0, max(peak.1, r * 0.03), &s, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    if site {
        ground(m, foot, foot_r, lift, form == 14, &s, rng);
    }
    m.fact("Height of the structure", format!("{} m", (peak.0.z + lift) as i64));
    m.fact("Width", format!("{} m", wide as i64));
    GRAMMAR.describe(m, &p);
    let t = peak.0.z + lift;
    let w = if form == 14 { wide * 1.25 } else { r * 1.05 };
    m.focus = Some([-w, -r * 1.05, 0.0, w, r * 1.05, t * if top == 8 { 1.35 } else { 1.05 }]);
    t
}

/// The power of e, by halving and squaring.
pub fn exp(x: f64) -> f64 {
    let y = x / 64.0;
    let mut v = 1.0 + y * (1.0 + y / 2.0 * (1.0 + y / 3.0 * (1.0 + y / 4.0)));
    for _ in 0..6 {
        v *= v;
    }
    v
}

fn links(m: &mut Model, kind: usize, skin_: usize, s: &Site, girth: &Vec<f64>, rng: &mut Rng) {
    let (r, h) = (s.r, s.h);
    let g = |t: f64| girth[(limit(t, 0.0, 1.0) * 10.0) as usize];
    let phase = rng.range(0.0, TAU);
    match kind {
        1 | 5 => {
            let n = 3 + rng.below(3);
            for i in 0..n {
                let a = phase + i as f64 / n as f64 * TAU;
                let tall = h * rng.range(0.3, 0.62);
                let w = r * rng.range(0.1, 0.16);
                let d = r * 1.3 + w;
                let (x, y) = (d * cos(a), d * sin(a));
                let k = rng.range(-1.6, 1.6);
                let (p, q) = net(tall, TAU * w, s);
                let sh = Shell::new(p, q, true, &|u, v| {
                    let e = w * (1.0 - 0.3 * u) * (1.0 + 0.12 * cos(3.0 * (v * TAU - k * u)));
                    p3(x + e * cos(v * TAU), y + e * sin(v * TAU), tall * u)
                });
                body(m, &sh, skin_, 0, s, rng);
                lid(m, Mat::Grass, &sh);
                for f in if kind == 1 { vec![0.45, 0.8] } else { vec![0.7] } {
                    let z = tall * f;
                    let e = g(z / h) * 0.85;
                    if kind == 1 {
                        street(m, p3((d - w * 0.7) * cos(a), (d - w * 0.7) * sin(a), z), p3(e * cos(a), e * sin(a), z * 1.04), 3.0 + r * 0.018, s);
                    } else {
                        m.el(Kind::Bridge, "tube");
                        let mut pts = Vec::new();
                        for t in 0..17 {
                            let t = t as f64 / 16.0;
                            let q = lerp(d - w * 0.7, e, t);
                            pts.push(p3(q * cos(a + 0.12 * sin(PI * t)), q * sin(a + 0.12 * sin(PI * t)), z + h * 0.12 * sin(PI * t * 0.5)));
                        }
                        pipe(m, Mat::Glazing, &pts, &|_| 3.0 + r * 0.018, 12);
                        for (i, p) in pts.iter().enumerate() {
                            if i % 2 == 1 {
                                continue;
                            }
                            m.dome(s.look.frame, p.x, p.y, p.z - 0.5, 3.3 + r * 0.02, 0.3, 12);
                        }
                    }
                }
            }
        }
        2 => {
            for f in if rng.chance(0.5) { vec![0.45] } else { vec![0.34, 0.6] } {
                let q = g(f) * 1.28 + r * 0.1;
                let tilt = rng.range(-0.1, 0.1);
                let mut line = Vec::new();
                for i in 0..97 {
                    let a = i as f64 / 96.0 * TAU;
                    line.push(p3(q * cos(a), q * sin(a), h * f + q * tilt * cos(a - phase)));
                }
                line[96] = line[0];
                tube(m, &line, None, r * 0.07, r * 0.035, 0.3, skin_, 0, s, rng);
                for i in 0..6 {
                    let k = i * 16;
                    let o = line[k];
                    street(m, mul3(o, 0.94), p3(o.x * g(f) * 0.9 / q, o.y * g(f) * 0.9 / q, h * f), 2.0 + r * 0.012, s);
                }
            }
        }
        4 => {
            m.el(Kind::Bridge, "monorail");
            let turns = 2.0 + rng.below(3) as f64;
            let mut pts = Vec::new();
            for i in 0..161 {
                let t = i as f64 / 160.0;
                let a = phase + t * turns * TAU;
                let q = g(t * 0.8) * 1.16 + r * 0.06;
                pts.push(p3(q * cos(a), q * sin(a), h * (0.03 + 0.77 * t)));
            }
            let w = 1.6 + r * 0.01;
            let sp = Spine::new(pts.clone(), &|_| p3(0.0, 0.0, 1.0));
            sweep(m, s.look.frame, &sp, &|_| slab(-w * 0.4, -w * 0.9, w * 0.4, 0.0), 0);
            for i in 0..41 {
                let o = pts[i * 4];
                let k = g(0.8 * i as f64 / 40.0) * 0.9;
                let q = root(o.x * o.x + o.y * o.y);
                m.limb(s.look.metal, add(o, p3(0.0, 0.0, -w * 0.5)), p3(o.x * k / q, o.y * k / q, max(o.z - h * 0.03, 0.0)), w * 0.25, w * 0.2, 6);
            }
            let l = sp.long();
            for i in 0..5 {
                let f = l * (0.08 + 0.19 * i as f64);
                for c in 0..5 {
                    let q = f + c as f64 * w * 7.2;
                    m.bar(Mat::Whitewash, sp.point(q, 0.0, w * 0.9), sp.point(q + w * 6.6, 0.0, w * 0.9), w * 1.7, w * 1.7);
                    m.bar(Mat::Screen, sp.point(q + 0.3, 0.0, w * 1.15), sp.point(q + w * 6.4, 0.0, w * 1.15), w * 1.75, w * 0.55);
                }
            }
        }
        6 | 7 => {
            let n = if kind == 6 { 7 } else { 9 };
            for i in 0..n {
                let t = lerp(0.18, 0.86, i as f64 / (n - 1) as f64);
                let a = phase + i as f64 * 2.399963;
                let w = r * if kind == 6 { 0.17 } else { 0.1 } * (1.2 - 0.5 * t);
                let q = g(t) + w * 0.9;
                let o = p3(q * cos(a), q * sin(a), h * t);
                m.el(Kind::Slab, if kind == 6 { "farm disc" } else { "landing deck" });
                m.lathe(s.look.frame, o.x, o.y, &[(0.0, o.z - w * 0.22), (w * 0.3, o.z - w * 0.2), (w, o.z - w * 0.03), (w, o.z), (0.0, o.z)], 36, 0.0, TAU, 2);
                let from = p3(g(t) * 0.8 * cos(a), g(t) * 0.8 * sin(a), h * t - w * 0.9);
                m.limb(s.look.metal, from, add(o, p3(0.0, 0.0, -w * 0.12)), w * 0.1, w * 0.06, 10);
                if kind == 6 {
                    m.drum([Mat::Crop, Mat::Grass, Mat::Leaf][rng.below(3)], o.x, o.y, w * 0.94, o.z, o.z + 0.3, 36);
                    for _ in 0..9 {
                        let (b, e) = (rng.range(0.0, TAU), w * 0.85 * root(rng.unit()));
                        bush(m, add(o, p3(e * cos(b), e * sin(b), 0.2)), w * 0.06, rng);
                    }
                } else {
                    m.tube(Mat::AmberLight, o.x, o.y, w * 0.66, w * 0.72, o.z, o.z + 0.12, 32, 0.0, TAU);
                    m.cube(Mat::Whitewash, o.x - w * 0.3, o.y - w * 0.05, o.z, o.x + w * 0.3, o.y + w * 0.05, o.z + 0.12);
                    if rng.chance(0.6) {
                        craft(m, add(o, p3(0.0, 0.0, w * 0.12)), w * 0.4, b_of(rng));
                    }
                }
            }
        }
        _ => {}
    }
}

fn b_of(rng: &mut Rng) -> f64 {
    rng.range(0.0, TAU)
}

fn mul3(o: V3, k: f64) -> V3 {
    p3(o.x * k, o.y * k, o.z)
}

/// A small flying craft, for scale.
pub fn craft(m: &mut Model, o: V3, l: f64, a: f64) {
    m.el(Kind::Furniture, "craft");
    let d = p3(cos(a), sin(a), 0.0);
    let e = p3(-sin(a), cos(a), 0.0);
    let pts = vec![sub(o, mul(d, l * 0.5)), sub(o, mul(d, l * 0.25)), add(o, mul(d, l * 0.15)), add(o, mul(d, l * 0.5))];
    pipe(m, Mat::Whitewash, &pts, &|t| l * (0.02 + 0.13 * sin(PI * limit(t * 0.9 + 0.08, 0.0, 1.0))), 10);
    for q in [-1.0, 1.0] {
        let tip = add(sub(o, mul(d, l * 0.3)), mul(e, q * l * 0.45));
        m.quad(Mat::Steel, add(o, mul(d, l * 0.1)), sub(o, mul(d, l * 0.35)), sub(tip, mul(d, l * 0.06)), tip);
        m.quad(Mat::Steel, tip, sub(tip, mul(d, l * 0.06)), sub(o, mul(d, l * 0.35)), add(o, mul(d, l * 0.1)));
        m.limb(Mat::DarkMetal, tip, sub(tip, mul(d, l * 0.16)), l * 0.05, l * 0.06, 8);
    }
}

fn crown(m: &mut Model, kind: usize, o: V3, w: f64, s: &Site, rng: &mut Rng) {
    let (h, frame, metal) = (s.h, s.look.frame, s.look.metal);
    m.el(Kind::Ornament, "crown");
    match kind {
        1 => {
            let k = h * 0.16;
            pipe(m, metal, &vec![o, add(o, p3(0.0, 0.0, k * 0.4)), add(o, p3(0.0, 0.0, k))], &|t| max(0.4, min(w * 0.35, h * 0.014)) * (1.0 - 0.92 * t), 12);
        }
        2 => {
            let q = max(w * 1.6, s.r * 0.12);
            let z = o.z + q * 0.55;
            m.tube(metal, o.x, o.y, q * 0.86, q, z, z + q * 0.14, 64, 0.0, TAU);
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU;
                m.limb(metal, p3(o.x + w * 0.7 * cos(a), o.y + w * 0.7 * sin(a), o.z), p3(o.x + q * 0.92 * cos(a + 0.4), o.y + q * 0.92 * sin(a + 0.4), z), q * 0.018, q * 0.014, 6);
            }
        }
        3 => {
            let sh = Shell::new(10, 24, true, &|u, v| p3(o.x + w * cos(u * PI * 0.49) * cos(v * TAU), o.y + w * cos(u * PI * 0.49) * sin(v * TAU), o.z + w * 0.8 * sin(u * PI * 0.49)));
            skin(m, &sh, 2, &Look { frame, metal, glass: Mat::Glass, deep: max(0.4, w * 0.05), seed: 1 }, &all);
        }
        4 => {
            for i in 0..5 {
                let a = i as f64 / 5.0 * TAU;
                let q = if i == 0 { 0.0 } else { w * 0.7 };
                let k = h * 0.05 * rng.range(0.8, 1.2);
                let e = p3(o.x + q * cos(a), o.y + q * sin(a), o.z);
                m.limb(Mat::Whitewash, e, add(e, p3(0.0, 0.0, k)), k * 0.03, k * 0.02, 8);
                let t = rng.range(0.0, TAU);
                for b in 0..3 {
                    let g = t + b as f64 / 3.0 * TAU;
                    let c = add(e, p3(0.0, -k * 0.05, k));
                    m.bar(Mat::Whitewash, c, add(c, p3(k * 0.62 * cos(g), 0.0, k * 0.62 * sin(g))), k * 0.02, k * 0.055);
                }
            }
        }
        5 => {
            m.drum(Mat::Crop, o.x, o.y, w * 0.95, o.z, o.z + 0.6, 40);
            for i in 0..26 {
                let (a, q) = (i as f64 * 2.4, w * 0.88 * root(rng.unit()));
                bush(m, p3(o.x + q * cos(a), o.y + q * sin(a), o.z + 0.4), max(1.0, w * 0.05), rng);
            }
        }
        6 => {
            for i in 0..7 {
                let (a, q) = (i as f64 * 2.4, w * 0.6 * root(i as f64 / 7.0));
                let k = h * rng.range(0.05, 0.13);
                let e = p3(o.x + q * cos(a), o.y + q * sin(a), o.z - 1.0);
                m.limb(metal, e, add(e, p3(0.0, 0.0, k)), k * 0.02, k * 0.004, 7);
                m.dome(Mat::RedLight, e.x, e.y, e.z + k, k * 0.012, 1.0, 8);
            }
        }
        7 => {
            let n = 7;
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let sh = Shell::new(10, 8, false, &|u, v| {
                    let g = a + (v - 0.5) * TAU / n as f64 * 1.15 * root(max(0.0, 1.0 - u * u));
                    let q = w * (0.8 + 0.75 * u * u);
                    p3(o.x + q * cos(g), o.y + q * sin(g), o.z + w * 1.9 * u)
                });
                sh.sheet(m, Mat::Glazing, 0.0);
                sh.lining(m, frame, 0.05, 0, 8);
                for j in [0, 4, 8] {
                    let mut line = Vec::new();
                    for u in 0..11 {
                        line.push(sh.p[u][j]);
                    }
                    pipe(m, frame, &line, &|t| w * 0.035 * (1.2 - t), 6);
                }
            }
        }
        8 => {
            // A ribbon to orbit, with cars on it. It runs on past the picture.
            let up = 4700.0 - o.z;
            m.fact("Tether", "the lowest part of about 96,000 km in the best-known design".to_string());
            m.el(Kind::Elevator, "tether");
            let q = max(2.0, w * 0.16);
            for i in 0..6 {
                let a = i as f64 / 6.0 * TAU;
                m.limb(metal, p3(o.x + q * cos(a), o.y + q * sin(a), o.z), p3(o.x + q * 0.5 * cos(a), o.y + q * 0.5 * sin(a), o.z + up), 0.25 + q * 0.04, 0.2, 4);
            }
            for i in 0..9 {
                let z = o.z + h * (0.1 + 0.24 * i as f64 * (1.0 + 0.1 * i as f64));
                if z > 4500.0 {
                    break;
                }
                let k = q * 1.9;
                m.el(Kind::Elevator, "climber");
                m.lathe(Mat::Whitewash, o.x, o.y, &[(q, z - k * 1.4), (k * 1.2, z - k * 0.6), (k * 1.25, z + k * 0.6), (q, z + k * 1.4)], 24, 0.0, TAU, 1);
                m.tube(Mat::Glazing, o.x, o.y, k * 1.1, k * 1.29, z - k * 0.3, z + k * 0.3, 24, 0.0, TAU);
                for a in [0.0, PI * 0.5, PI, PI * 1.5] {
                    m.bar(Mat::SignBlue, p3(o.x + k * 1.2 * cos(a), o.y + k * 1.2 * sin(a), z), p3(o.x + k * 3.6 * cos(a), o.y + k * 3.6 * sin(a), z), 0.15, k * 1.1);
                }
            }
            // Guide mast around the first stretch.
            m.el(Kind::Ornament, "guide mast");
            let g = Shell::new(24, 12, true, &|u, v| { let e = q * lerp(3.4, 1.7, root(u)); p3(o.x + e * cos(v * TAU), o.y + e * sin(v * TAU), o.z + h * 0.3 * u) });
            for j in 0..12 {
                for i in 0..12 {
                    m.limb(frame, g.p[i * 2][j], g.p[i * 2 + 2][(j + 1) % 12], q * 0.07, q * 0.07, 5);
                    m.limb(frame, g.p[i * 2][j], g.p[i * 2 + 2][(j + 11) % 12], q * 0.07, q * 0.07, 5);
                }
            }
        }
        _ => {}
    }
}

fn ground(m: &mut Model, foot: usize, w: f64, lift: f64, long: bool, s: &Site, rng: &mut Rng) {
    let r = s.r;
    let reach = if long { r * 3.0 } else { r * 1.75 };
    let sea = foot == 5;
    m.el(Kind::Terrain, if sea { "sea" } else { "park" });
    if sea {
        m.quad(Mat::Water, p3(-4500.0, -4500.0, -0.05), p3(4500.0, -4500.0, -0.05), p3(4500.0, 4500.0, -0.05), p3(-4500.0, 4500.0, -0.05));
        m.el(Kind::Slab, "floating platform");
        let q = max(w, r * 0.9) * 1.18;
        m.lathe(Mat::Concrete, 0.0, 0.0, &[(q * 0.94, -6.0), (q, 3.0), (q, 5.0), (q * 0.985, 5.0), (q * 0.985, 0.4), (0.0, 0.4)], 96, 0.0, TAU, 2);
        for i in 0..8 {
            let a = i as f64 / 8.0 * TAU + 0.2;
            m.el(Kind::Slab, "quay");
            let (x, y) = (q * 1.22 * cos(a), q * 1.22 * sin(a));
            m.drum(Mat::Concrete, x, y, q * 0.1, -6.0, 3.0, 32);
            m.drum(if i % 2 == 0 { Mat::Grass } else { Mat::Paving }, x, y, q * 0.09, 3.0, 3.1, 32);
            m.bar(Mat::Concrete, p3(q * 0.98 * cos(a), q * 0.98 * sin(a), 2.0), p3(q * 1.16 * cos(a), q * 1.16 * sin(a), 2.0), q * 0.03, 1.6);
        }
    } else {
        m.drum(Mat::Grass, 0.0, 0.0, reach, -0.5, 0.02, 96);
    }
    match foot {
        0 => m.drum(Mat::Paving, 0.0, 0.0, w * 1.22, 0.0, 0.14, 72),
        1 => {
            m.drum(Mat::Water, 0.0, 0.0, max(w, r) * 1.42, 0.0, 0.1, 96);
            m.tube(Mat::Paving, 0.0, 0.0, max(w, r) * 1.42, max(w, r) * 1.47, 0.0, 0.3, 96, 0.0, TAU);
            m.drum(Mat::Paving, 0.0, 0.0, w * 1.08, 0.0, 0.35, 72);
            for i in 0..4 {
                let a = i as f64 * PI * 0.5 + 0.35;
                m.bar(Mat::Paving, p3(w * cos(a), w * sin(a), 0.4), p3(max(w, r) * 1.5 * cos(a), max(w, r) * 1.5 * sin(a), 0.4), r * 0.06, 0.4);
            }
        }
        2 => {
            m.drum(Mat::Paving, 0.0, 0.0, w * 1.15, 0.0, 0.14, 72);
            m.el(Kind::Column, "columns");
            for ring in [0.45, 0.85] {
                let n = if ring > 0.6 { 18 } else { 9 };
                for i in 0..n {
                    let a = (i as f64 + ring) / n as f64 * TAU;
                    for t in [-0.5, 0.5] {
                        let b = a + t * TAU / n as f64;
                        m.limb(s.look.frame, p3(w * ring * cos(a), w * ring * sin(a), 0.0), p3(w * ring * cos(b), w * ring * sin(b), lift + 0.5), w * 0.02, w * 0.016, 8);
                    }
                }
            }
            m.el(Kind::Slab, "underside");
            m.drum(s.look.frame, 0.0, 0.0, w * 1.0, lift - s.h * 0.006, lift + 0.2, 72);
        }
        3 => {
            for i in 0..12 {
                let a = (i as f64 + rng.range(-0.3, 0.3)) / 12.0 * TAU;
                let q = r * rng.range(0.14, 0.26);
                let d = max(w, r * 0.6) * 1.12 + q * 0.6;
                let e = rng.range(0.16, 0.34);
                m.el(Kind::Terrain, "mound");
                m.dome(Mat::Grass, d * cos(a), d * sin(a), -q * 0.02, q, e, 24);
            }
        }
        4 => {
            for i in 0..5 {
                let q = w * (1.32 - 0.05 * i as f64);
                m.el(Kind::Slab, "plinth");
                m.drum(if i == 4 { Mat::Paving } else { s.look.frame }, 0.0, 0.0, q, 0.0, 0.9 * (i + 1) as f64, 80);
            }
        }
        _ => {}
    }
    if sea {
        return;
    }
    // Trees and winding paths out to the edge of the park.
    m.el(Kind::Tree, "park trees");
    m.leaves = 40;
    let n = 260;
    let inner = if foot == 1 { max(w, r) * 1.5 } else { max(w, r * 0.5) * 1.3 };
    for _ in 0..n {
        let a = rng.range(0.0, TAU);
        let q = root(rng.range(inner * inner, max(reach * reach, inner * inner * 1.1))) * 0.98;
        let (x, y) = (q * cos(a), q * sin(a));
        if long && y < r && y > -r {
            continue;
        }
        m.tree(x, y, 0.0, rng.range(9.0, 18.0), 0, rng);
    }
    for i in 0..7 {
        let a = i as f64 / 7.0 * TAU + rng.range(0.0, 0.5);
        m.el(Kind::Road, "park path");
        let k = rng.range(-0.5, 0.5);
        let line = Spine::path(30, &|t| { let q = lerp(inner * 0.85, reach, t); let b = a + k * t * t + 0.05 * sin(t * 9.0); p3(q * cos(b), q * sin(b), 0.1) });
        sweep(m, Mat::Paving, &line, &|_| slab(-2.6, -0.2, 2.6, 0.0), 0);
    }
    let half = if long { r * 3.0 } else { reach };
    crate::city::skyline(m, &crate::city::Asks { x: half, y: half, high: 30, old: 0.0, flyover: false, keep: 0.0 }, rng);
}
