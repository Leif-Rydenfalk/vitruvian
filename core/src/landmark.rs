//! Public buildings of our time: opera houses, museums, stadiums, stations and
//! housing hills. A mass gives surfaces, and the skin, the openings, the base,
//! the setting, the extras and the light work on any of them.

use crate::city;
use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;
use crate::shell::*;
use crate::site;

const MASSES: &[Move] = &[
    ("sails", "Vaulted sails", 2), ("swoosh", "Roof that rises from the ground", 2), ("dune", "Curling dunes", 2), ("crumple", "Billowing metal", 3),
    ("shifted-boxes", "Boxes that slide past each other", 1), ("platforms", "Shifted platforms in one net", 1), ("module-hill", "Hill of homes", 2), ("pebbles", "Pebbles joined by bridges", 2),
    ("crystal", "Leaning crystals", 2), ("lotus", "Lotus of shells", 2), ("great-eye", "Standing torus", 2), ("saucer", "Saucer on a stem", 1),
    ("open-works", "Hall with its works outside", 1), ("biomes", "Clustered biomes", 2), ("rose-discs", "Desert rose of discs", 3), ("bowl", "Stadium bowl", 1),
    ("dancers", "Dancing towers", 2), ("rib-crown", "Crown of curved ribs", 2), ("atom", "Spheres joined by tubes", 2), ("bent-loop", "Loop of leaning towers", 2),
    ("coin", "Standing disc with a hole", 2), ("globe", "Globe", 1), ("stacked-bars", "Long houses stacked in hexagons", 2), ("eyelid", "Eye under a ribbed lid", 2),
    ("soft-block", "Soft block", 1), ("capsule-towers", "Towers of capsules", 2), ("bridged-towers", "Towers with bridges between", 1), ("snail", "Snail shell", 2),
    ("clear-box", "One clear box", 0), ("waist", "Block with a twisted waist", 1), ("great-wave", "Breaking wave", 2), ("wings", "Ribs that open like wings", 2),
];
const COATS: &[Move] = &[
    ("chevron-tiles", "Ribs of glazed tiles", 0), ("shingles", "Shingles of thin metal", 0), ("seamless", "Smooth panels with fine joints", 0), ("nest", "Nest of crossing beams", 1),
    ("cushions", "Hexagons of air cushions", 1), ("blades", "Horizontal blades", 0), ("sequins", "Thousands of discs", 1), ("glass-ribs", "Glass with tall fins", 0),
    ("board-marks", "Cast concrete with joints", 0), ("diamonds", "Diamond net on glass", 1), ("script", "Windows like handwriting", 1), ("pipework", "Pipes, stairs and braces", 1),
    ("bands", "Bands of glass and white", 0),
];
const BODIES: &[Move] = &[
    ("pearl", "White", 0), ("titanium", "Titanium", 0), ("polished", "Mirror steel", 1), ("sandstone", "Sandstone", 0), ("bronze-skin", "Bronze", 0), ("fairface", "Fair concrete", 0),
    ("black-skin", "Black metal", 0), ("fired-clay", "Fired clay", 0), ("cedar-skin", "Cedar", 0), ("gilt", "Gold", 3), ("white-marble", "White marble", 0),
];
const BODY: [Mat; 11] = [Mat::Whitewash, Mat::Titanium, Mat::Chrome, Mat::Limestone, Mat::Bronze, Mat::Concrete, Mat::DarkMetal, Mat::ClayTile, Mat::Timber, Mat::Gold, Mat::Marble];
const HOLES: &[Move] = &[("no-cuts", "Few", 0), ("long-cuts", "Long cuts", 0), ("round-lights", "Round windows", 0), ("great-window", "Great window", 0), ("tall-slots", "Tall slots", 0), ("scattered", "Scattered windows", 0)];
const BASES: &[Move] = &[("flush", "Level with the ground", 0), ("grand-steps", "Podium with a grand stair", 0), ("grass-bank", "Grass bank", 0), ("glass-lobby", "Raised on a glass lobby", 0), ("stilts", "Raised on slanted columns", 1), ("stone-table", "Low stone table", 0)];
const PLACES: &[Move] = &[("harbour", "Harbour point", 0), ("mirror-pool", "Reflecting pool", 0), ("great-plaza", "Paved plaza", 0), ("landscape", "Park", 0), ("city-corner", "City corner", 0), ("desert-edge", "Desert", 0), ("riverside", "River bank", 0)];
const EXTRAS: &[Move] = &[
    ("quiet", "None", 0), ("sculpture", "Sculpture", 0), ("coil-ramp", "Coiled red ramp", 1), ("glass-passage", "Glass passage to a pavilion", 0), ("great-canopy", "Great canopy", 0),
    ("flags", "Row of flags", 0), ("water-jets", "Fountains", 0), ("leaning-mast", "Leaning mast", 1), ("cafe", "Cafe terrace", 0),
];
const LIGHTS: &[Move] = &[("by-day", "Daylight", 0), ("glow-lines", "Lines of light", 0), ("lantern-glow", "Lit from inside", 0), ("uplights", "Lamps in the ground", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "landmark", name: "Landmark",
    families: &[("Mass", MASSES), ("Skin", COATS), ("Material", BODIES), ("Openings", HOLES), ("Base", BASES), ("Place", PLACES), ("Extras", EXTRAS), ("Light", LIGHTS)],
};

fn fit(p: &Vec<usize>) -> f64 {
    let (mass, coat, body, hole, base, _place, extra) = (p[0], p[1], p[2], p[3], p[4], p[5], p[6]);
    let mut s = 0.0;
    // What each mass likes to wear.
    let good: &[usize] = match mass {
        0 => &[0, 2, 8, 1],
        1 | 2 => &[2, 0, 9, 1],
        3 => &[1, 0, 2],
        4 => &[5, 7, 10, 8, 2, 9],
        5 => &[9, 7, 5],
        6 => &[8, 2],
        7 => &[12, 5, 7],
        8 => &[1, 2, 9, 7],
        9 => &[2, 0, 8],
        10 => &[10, 1, 2, 9],
        11 => &[2, 8, 0],
        12 => &[11, 11, 9, 7],
        13 => &[4, 4, 9, 7],
        14 => &[2, 8, 0],
        15 => &[3, 4, 5, 9, 6],
        16 => &[7, 2, 9, 12],
        17 => &[7, 9, 4],
        18 => &[1, 2, 9, 6],
        19 => &[9, 7, 5],
        20 => &[7, 5, 1, 10, 9],
        21 => &[9, 4, 5, 10, 7],
        22 => &[12, 7, 5],
        23 => &[0, 2, 1],
        24 => &[6, 1, 2, 4, 5],
        25 => &[2, 8],
        26 => &[8, 2, 9, 10],
        27 => &[0, 2, 1],
        28 => &[4, 6, 7, 9, 5, 10, 3],
        29 => &[6, 1, 2, 9, 0],
        30 => &[0, 2, 8],
        _ => &[7, 9, 2],
    };
    s += if good.contains(&coat) { 4.0 } else { -2.0 };
    // Sheets that touch the ground stay there.
    if [0, 1, 2, 9, 13, 14, 15, 17, 18, 23, 27, 30, 31].contains(&mass) && [3, 4].contains(&base) {
        s -= 9.0;
    }
    if [6, 11, 25, 26].contains(&mass) && [3, 4].contains(&base) {
        s -= 4.0;
    }
    if [0, 8, 10].contains(&mass) && [1, 2, 5].contains(&base) {
        s += 1.0;
    }
    if body == 2 && [0, 8, 3].contains(&coat) || body == 9 && [8, 11].contains(&coat) || coat == 8 && ![5, 3, 0].contains(&body) || coat == 4 && ![0, 1].contains(&body) || coat == 1 && ![1, 2, 4, 6, 9].contains(&body) || coat == 0 && ![0, 3, 7, 10].contains(&body) {
        s -= 2.5;
    }
    if [0, 9, 14, 23, 27].contains(&mass) && hole > 0 {
        s -= 1.5;
    }
    if extra == 2 && mass != 11 {
        s -= 1.0;
    }
    s
}

struct Cx {
    r: f64,
    h: f64,
    mat: Mat,
    metal: Mat,
    hole: usize,
    lit: bool,
    /// See-through glass, for shells that are only a net.
    clear: bool,
    seed: u64,
    far: bool,
    /// The most cells on one surface.
    cap: f64,
    k: [f64; 6],
}

/// Where a mass stands: half sizes, whether it is round, and how far the
/// ground floor reaches to the front.
struct Foot {
    a: f64,
    b: f64,
    round: bool,
    front: f64,
}

type Keep<'a> = &'a dyn Fn(V3) -> bool;
fn whole(_: V3) -> bool {
    true
}
fn mag(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}
/// Pushes a circle towards a square.
fn boxy(x: f64, e: f64) -> f64 {
    let y = if x < 0.0 { -root(-x) } else { root(x) };
    lerp(x, y, e)
}

/// A point on a net at any `v`, round and round if the net is closed.
fn pt(s: &Shell, u: f64, v: f64, d: f64) -> V3 {
    s.on(u, if s.closed { ((v % 1.0) + 1.0) % 1.0 } else { v }, d)
}
fn out(s: &Shell, u: f64, v: f64) -> V3 {
    unit(sub(pt(s, u, v, 1.0), pt(s, u, v, 0.0)))
}

/// A flat beam that lies on a surface along a path in its net.
fn strap(m: &mut Model, mat: Mat, s: &Shell, n: usize, path: &dyn Fn(f64) -> (f64, f64), w: &dyn Fn(f64) -> f64, d0: f64, d1: f64, keep: Keep) {
    let mut run: Vec<[V3; 4]> = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let e = 0.5 / n as f64;
        let ((u, v), (ua, va), (ub, vb)) = (path(t), path(max(0.0, t - e)), path(min(1.0, t + e)));
        let inside = u > -0.001 && u < 1.001 && (s.closed || v > -0.001 && v < 1.001) && keep(pt(s, u, v, 0.0));
        if inside {
            let nn = out(s, u, v);
            let side = mul(unit(cross(sub(pt(s, ub, vb, 0.0), pt(s, ua, va, 0.0)), nn)), w(t) * 0.5);
            let (lo, hi) = (pt(s, u, v, d0), pt(s, u, v, d1));
            run.push([sub(lo, side), sub(hi, side), add(hi, side), add(lo, side)]);
        }
        if !inside || i == n {
            if run.len() > 1 {
                for k in 0..3 {
                    let mut g = Vec::new();
                    for r in run.iter() {
                        g.push(vec![r[k], r[k + 1]]);
                    }
                    m.grid(mat, &g, false, 1);
                }
            }
            run.clear();
        }
    }
}

const CELL: [(f64, f64); 13] = [(2.1, 2.1), (1.5, 2.8), (3.4, 4.6), (4.0, 4.0), (5.0, 5.0), (1.5, 5.0), (1.9, 3.3), (4.2, 1.9), (2.6, 3.4), (3.4, 3.4), (3.0, 3.0), (4.6, 4.6), (4.2, 3.6)];
const GLASSY: [usize; 7] = [3, 4, 5, 7, 9, 11, 12];

/// Puts a skin on a surface that is about `lu` by `lv` metres. Rows go up.
fn face(m: &mut Model, c: &Cx, k: usize, closed: bool, lu: f64, lv: f64, least: usize, keep: Keep, f: &dyn Fn(f64, f64) -> V3) -> Shell {
    let (cu, cv) = CELL[k];
    let grow = max(1.0, root(lu * lv / (cu * cv) / c.cap));
    let rows = max(least as f64, (lu / cu / grow + 0.5).floor()) as usize;
    let cols = max(if closed { 12.0 } else { least as f64 }, (lv / cv / grow + 0.5).floor()) as usize;
    let sh = Shell::new(max(rows as f64, 1.0) as usize, max(cols as f64, 1.0) as usize, closed, f);
    clad(m, c, &sh, k, lu, lv, keep);
    sh
}

fn clad(m: &mut Model, c: &Cx, s: &Shell, k: usize, lu: f64, lv: f64, keep: Keep) {
    let (rows, cols) = (s.rows(), s.cols());
    let glassy = GLASSY.contains(&k);
    let (cu, cv) = (lu / rows as f64, lv / cols as f64);
    let mid = |i: usize, j: usize| mix(s.p[i][j], s.p[i + 1][j + 1], 0.5);
    let cut = |i: i64, j: i64| -> bool {
        if i < 0 || i >= rows as i64 || !s.closed && (j < 0 || j >= cols as i64) {
            return false;
        }
        let (x, y) = (i as f64, j.rem_euclid(cols as i64) as f64);
        let (u, v) = ((x + 0.5) / rows as f64, (y + 0.5) / cols as f64);
        match c.hole {
            1 => i % 4 == 2 && noise(y * 0.16, x * 1.7, c.seed) > 0.42,
            3 => rows > 3 && cols > 4 && u > 0.2 && u < 0.78 && v > 0.36 && v < 0.66,
            4 => j % 6 == 3 && u > 0.16 && u < 0.88 && noise(y * 0.7, 3.0, c.seed) > 0.35,
            5 => noise(x * 1.9 + 7.0, y * 2.3, c.seed) > 0.70,
            _ => false,
        }
    };
    let kept = |i: usize, j: usize| keep(mid(i, j));
    m.el(if glassy { Kind::CurtainWall } else { Kind::Wall }, if glassy { "facade" } else { "cladding" });
    if k != 4 {
        for i in 0..rows {
            for j in 0..cols {
                if !kept(i, j) {
                    continue;
                }
                let holed = cut(i as i64, j as i64);
                let e = [s.p[i][j], s.p[i][j + 1], s.p[i + 1][j + 1], s.p[i + 1][j]];
                let n = [s.n[i][j], s.n[i][j + 1], s.n[i + 1][j + 1], s.n[i + 1][j]];
                if holed && !glassy {
                    let d = -0.38;
                    let b = [s.off(i, j, d), s.off(i, j + 1, d), s.off(i + 1, j + 1, d), s.off(i + 1, j, d)];
                    m.quad(Mat::Glazing, b[0], b[1], b[2], b[3]);
                    let near = [(i as i64 - 1, j as i64), (i as i64, j as i64 + 1), (i as i64 + 1, j as i64), (i as i64, j as i64 - 1)];
                    for q in 0..4 {
                        if !cut(near[q].0, near[q].1) {
                            m.quad(c.metal, e[q], e[(q + 1) % 4], b[(q + 1) % 4], b[q]);
                        }
                    }
                    continue;
                }
                let mut mat = if glassy && c.clear { Mat::Glass } else if glassy { Mat::Glazing } else { c.mat };
                if glassy && (holed || k == 11 && i % 5 == 4) {
                    mat = c.mat;
                }
                if glassy && c.lit && noise(i as f64 * 2.3, j as f64 * 3.1, c.seed + 5) > 0.63 {
                    mat = Mat::Lamp;
                }
                if k == 3 && noise(i as f64 * 0.9, j as f64 * 0.7, c.seed) > 0.4 {
                    mat = Mat::RedPaint;
                }
                if k == 6 {
                    mat = if c.mat == Mat::Titanium { Mat::Slate } else { c.metal };
                }
                let v = noise(i as f64 * 3.7, j as f64 * 5.3, c.seed) - 0.5;
                m.tint = match k { 0 => v * 46.0, 1 => v * 90.0, 2 => v * 16.0, 8 => v * 40.0, _ => 0.0 } as i8;
                if k == 1 {
                    // Each sheet laps over the one below.
                    let (a, b) = (s.off(i, j, 0.09), s.off(i, j + 1, 0.09));
                    m.tri_n(mat, a, b, e[2], n[0], n[1], n[2]);
                    m.tri_n(mat, a, e[2], e[3], n[0], n[2], n[3]);
                    m.quad(if c.mat == Mat::Titanium { Mat::Granite } else { c.metal }, e[0], e[1], b, a);
                } else {
                    m.tri_n(mat, e[0], e[1], e[2], n[0], n[1], n[2]);
                    m.tri_n(mat, e[0], e[2], e[3], n[0], n[2], n[3]);
                }
                m.tint = 0;
            }
        }
    }
    let ends = cols + if s.closed { 0 } else { 1 };
    let ok = |i: usize, j: usize| keep(mid(min(i as f64, rows as f64 - 1.0) as usize, min(j as f64, cols as f64 - 1.0) as usize)) && (glassy || !cut(i as i64, j as i64));
    if c.hole == 2 && !glassy && !c.far {
        m.el(Kind::Window, "round window");
        for i in 0..rows {
            for j in 0..cols {
                if (i + 2 * j) % 5 == 1 && i > 0 && i + 1 < rows && kept(i, j) && noise(i as f64, j as f64 * 1.3, c.seed) > 0.4 {
                    let (u, v) = ((i as f64 + 0.5) / rows as f64, (j as f64 + 0.5) / cols as f64);
                    let w = min(cu, cv) * 0.42;
                    disc(m, c.metal, s, u, v, w * 1.16, 0.12, lu, lv, 14);
                    disc(m, Mat::Glazing, s, u, v, w, 0.16, lu, lv, 14);
                }
            }
        }
    }
    if c.far {
        if k == 12 || k == 5 || k == 7 {
            for i in 1..rows + 1 {
                s.band(m, c.mat, i, 0.34, 0.4, &ok);
            }
        }
        if k == 4 {
            s.sheet(m, Mat::Felt, 0.0);
        }
        return;
    }
    m.el(Kind::Beam, "skin frame");
    match k {
        0 => {
            let line = if c.mat == Mat::ClayTile { c.metal } else { Mat::Granite };
            for j in 0..ends {
                if j % 4 == 0 {
                    s.rib(m, line, j, 0, 1, 0.16, 0.14, &ok);
                }
            }
        }
        2 | 8 => {
            // Joints are thin lines, a little darker than the panels.
            let j_ = if [Mat::Whitewash, Mat::Marble, Mat::Limestone, Mat::Concrete, Mat::Titanium].contains(&c.mat) { Mat::Granite } else if [Mat::Chrome, Mat::Gold].contains(&c.mat) { Mat::Steel } else { c.metal };
            // Joints grow with the building, or they would flicker from afar.
            let thin = 0.03 + c.r * 0.0009;
            for j in 0..ends {
                s.rib(m, j_, j, 0, 1, thin, 0.1, &ok);
            }
            for i in 1..rows {
                strap_row(m, j_, s, i, thin, &ok);
            }
            if k == 8 {
                for i in 0..rows {
                    for j in 0..cols {
                        if !ok(i, j) || (rows * cols) as f64 > c.cap * 0.7 {
                            continue;
                        }
                        for (a, b) in [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)] {
                            disc(m, Mat::DarkMetal, s, (i as f64 + a) / rows as f64, (j as f64 + b) / cols as f64, 0.055, 0.015, lu, lv, 5);
                        }
                    }
                }
            }
        }
        3 => {
            // Columns that lean in and out of each other, then a finer weave.
            let mut r = Rng::new(c.seed ^ 77);
            let area = lu * lv;
            let n = limit(area / 34.0, 16.0, 330.0) as usize;
            for i in 0..n {
                let main = i % 3 == 0;
                let v0 = r.unit();
                let lean = r.range(-0.9, 0.9) * lu / lv * if main { 0.8 } else { 1.7 };
                let (u0, u1) = if main { (0.0, 1.0) } else { (r.range(0.0, 0.5), r.range(0.55, 1.0)) };
                let bend = r.range(-0.04, 0.04);
                let w = if main { r.range(0.95, 1.35) } else { r.range(0.6, 0.95) };
                let l = root(lu * lu * (u1 - u0) * (u1 - u0) + lean * lean * lv * lv);
                strap(m, c.mat, s, max(4.0, l / 3.2) as usize, &|t| (lerp(u0, u1, t), v0 + lean * t + bend * sin(t * PI)), &|_| w, 0.05 + 0.02 * (i % 9) as f64, if main { 1.0 } else { 0.7 } + 0.023 * (i % 13) as f64, keep);
            }
        }
        4 => cushions(m, c, s, lu, lv, keep),
        5 => {
            for i in 1..rows + 1 {
                s.band(m, c.mat, i, 0.16, 0.75, &ok);
            }
            for j in 0..ends {
                if j % 2 == 0 {
                    s.rib(m, c.metal, j, 0, 1, 0.12, 0.5, &ok);
                }
            }
        }
        6 => {
            for i in 0..rows {
                for j in 0..cols {
                    if !ok(i, j) {
                        continue;
                    }
                    // Discs swell where the net is stretched.
                    let (x, y) = (len(sub(s.p[i + 1][j], s.p[i][j])), len(sub(s.p[i][j + 1], s.p[i][j])) * 0.577);
                    let w = min(0.5 * (x + y), min(x, y) * 1.16) * 0.485;
                    for (a, b) in [(0.25, 0.25), (0.75, 0.75)] {
                        disc(m, c.mat, s, (i as f64 + a) / rows as f64, (j as f64 + b) / cols as f64, w, 0.26, lu, lv, 10);
                    }
                }
            }
        }
        7 => {
            for j in 0..ends {
                s.rib(m, c.mat, j, 0, 1, 0.14, 0.95, &ok);
            }
            for i in 1..rows + 1 {
                s.band(m, c.metal, i, 0.1, 0.12, &ok);
            }
        }
        9 => {
            for j in 0..ends {
                for lean in [1, -1] {
                    if s.closed || lean > 0 && j < cols || lean < 0 && j > 0 {
                        web(m, c.mat, s, j as i64, lean, 0.34, 0.5, keep);
                    }
                }
            }
        }
        10 => {
            // Long strokes that curl, thick in the middle and thin at the ends.
            let mut r = Rng::new(c.seed ^ 991);
            let n = limit(lu * lv / 42.0, 6.0, 150.0) as usize;
            for i in 0..n {
                let (u0, v0) = (r.range(0.06, 0.94), r.unit());
                let l = r.range(9.0, 26.0);
                let (go, curl) = (r.range(-0.7, 0.7) + if i % 4 == 0 { 1.4 } else { 0.0 }, r.range(-3.4, 3.4));
                let w = r.range(0.7, 1.7);
                let path = |t: f64| {
                    // A short sum stands for the integral of a turning line.
                    let (mut x, mut y) = (0.0, 0.0);
                    for q in 0..6 {
                        let a = go + curl * t * (q as f64 + 0.5) / 6.0;
                        x += cos(a) * l * t / 6.0;
                        y += sin(a) * l * t / 6.0;
                    }
                    (u0 + y / lu, v0 + x / lv)
                };
                strap(m, Mat::Glazing, s, 14, &path, &|t| 0.12 + w * root(max(0.0, sin(t * PI))), 0.0, 0.07 + 0.004 * (i % 9) as f64, keep);
            }
        }
        11 => {
            for i in 1..rows + 1 {
                s.band(m, c.mat, i, 0.07, 2.4, &ok);
            }
            for j in 0..ends {
                if j % 2 == 0 {
                    s.rib(m, c.mat, j, 0, 1, 0.45, 2.6, &ok);
                }
                s.rib(m, c.metal, j, if j % 2 == 0 { 1 } else { -1 }, 1, 0.12, 2.5, &ok);
            }
            let mut r = Rng::new(c.seed ^ 5);
            let paint = [Mat::SignBlue, Mat::GreenLight, Mat::RedPaint, Mat::AmberLight, Mat::Whitewash];
            for i in 0..max(3.0, lv / 9.0) as usize {
                let v = (i as f64 + r.range(0.2, 0.8)) * 9.0 / lv;
                let top = r.range(0.7, 1.0);
                let q = [Mat::SignBlue, paint[r.below(5)], Mat::Whitewash][i % 3];
                let w = r.range(0.35, 0.8);
                let mut line = Vec::new();
                for t in 0..13 {
                    line.push(pt(s, top * t as f64 / 12.0, v, 3.1));
                }
                pipe(m, q, &line, &|_| w, 10);
            }
            // The stair in its glass tube climbs across the whole front.
            if lv > 50.0 && lu > 14.0 {
                let mut line = Vec::new();
                for t in 0..41 {
                    let e = t as f64 / 40.0;
                    let step = (e * 6.0).floor() / 6.0 + min(1.0, ((e * 6.0) % 1.0) * 1.35) / 6.0;
                    line.push(pt(s, 0.03 + 0.9 * step, 0.06 + 0.86 * e, 4.6));
                }
                pipe(m, Mat::Glass, &line, &|_| 1.7, 12);
                for i in 0..line.len() - 1 {
                    let d = p3(0.0, 0.0, -1.6);
                    m.bar(Mat::RedPaint, add(line[i], d), add(line[i + 1], d), 2.4, 0.35);
                }
            }
        }
        12 => {
            for i in 1..rows + 1 {
                s.band(m, c.mat, i, 0.36, 0.9, &ok);
            }
            for j in 0..ends {
                s.rib(m, c.metal, j, 0, 1, 0.07, 0.1, &ok);
            }
        }
        _ => {}
    }
}

/// A slanted bar that climbs one column a row, and turns back at an edge.
fn web(m: &mut Model, mat: Mat, s: &Shell, from: i64, way: i64, w: f64, d: f64, keep: Keep) {
    let n = s.cols() as i64;
    let (mut at, mut way) = (from, way);
    for i in 0..s.rows() {
        if !s.closed && (at + way < 0 || at + way > n) {
            way = -way;
        }
        let to = at + way;
        let (a, b) = if s.closed { (at.rem_euclid(n) as usize, to.rem_euclid(n) as usize) } else { (at as usize, to as usize) };
        let (p, q) = (s.p[i][a], s.p[i + 1][b]);
        if keep(mix(p, q, 0.5)) {
            let (np, nq) = (s.n[i][a], s.n[i + 1][b]);
            let go = unit(sub(q, p));
            let (sp, sq) = (mul(unit(cross(go, np)), w * 0.5), mul(unit(cross(go, nq)), w * 0.5));
            let (op, oq) = (add(p, mul(np, d)), add(q, mul(nq, d)));
            m.quad(mat, sub(op, sp), add(op, sp), add(oq, sq), sub(oq, sq));
            m.quad(mat, add(op, sp), add(p, sp), add(q, sq), add(oq, sq));
            m.quad(mat, sub(p, sp), sub(op, sp), sub(oq, sq), sub(q, sq));
        }
        at = to;
    }
}

/// A fine line along a row.
fn strap_row(m: &mut Model, mat: Mat, s: &Shell, i: usize, w: f64, ok: &dyn Fn(usize, usize) -> bool) {
    for j in 0..s.cols() {
        if !ok(i, j) || !ok(i - 1, j) {
            continue;
        }
        let up = |j: usize, k: f64| add(s.off(i, j, 0.08), mul(unit(sub(s.p[i][j], s.p[i - 1][j])), k * w));
        m.quad(mat, up(j, -0.5), up(j + 1, -0.5), up(j + 1, 0.5), up(j, 0.5));
    }
}

/// A flat disc on a surface.
fn disc(m: &mut Model, mat: Mat, s: &Shell, u: f64, v: f64, r: f64, d: f64, lu: f64, lv: f64, seg: usize) {
    let n = out(s, u, v);
    let e = 0.4;
    let mut a = sub(pt(s, u, v + e / lv, 0.0), pt(s, u, v - e / lv, 0.0));
    if len(a) < 1e-6 {
        a = p3(1.0, 0.1, 0.0);
    }
    let a = unit(a);
    let b = cross(n, a);
    let _ = lu;
    let o = pt(s, u, v, d);
    let rim = |q: usize, z: f64| {
        let t = q as f64 / seg as f64 * TAU;
        add(add(o, mul(n, z)), add(mul(a, r * cos(t)), mul(b, r * sin(t))))
    };
    for q in 0..seg {
        m.tri_n(mat, o, rim(q, 0.0), rim(q + 1, 0.0), n, n, n);
        if d > 0.1 {
            m.quad(mat, rim(q, -d), rim(q + 1, -d), rim(q + 1, 0.0), rim(q, 0.0));
        }
    }
}

/// Pillows of clear film in hexagons of steel.
fn cushions(m: &mut Model, c: &Cx, s: &Shell, lu: f64, lv: f64, keep: Keep) {
    let w = max(min(4.6, max(1.8, c.r * 0.07)), root(lu * lv / 1300.0));
    let nr = max(2.0, (lu / (1.5 * w)).floor()) as usize;
    let nc = max(if s.closed { 6.0 } else { 2.0 }, (lv / (1.732 * w) + 0.5).floor()) as usize;
    let (du, dv) = (1.0 / nr as f64, 1.0 / nc as f64);
    let film = if c.metal == Mat::DarkMetal { Mat::Felt } else { Mat::Linen };
    for i in 0..nr + 1 {
        for j in 0..nc + if s.closed { 0 } else { 1 } {
            let (u, v) = (i as f64 * du, (j as f64 + if i % 2 == 0 { 0.0 } else { 0.5 }) * dv);
            let at = |q: usize| -> (f64, f64) {
                let q = q % 6;
                let (x, y) = [(0.0, 0.6667), (0.5, 0.3333), (0.5, -0.3333), (0.0, -0.6667), (-0.5, -0.3333), (-0.5, 0.3333)][q];
                (limit(u + y * du, 0.0, 1.0), if s.closed { v + x * dv } else { limit(v + x * dv, 0.0, 1.0) })
            };
            let o = pt(s, limit(u, 0.0, 1.0), if s.closed { v } else { limit(v, 0.0, 1.0) }, 0.0);
            if !keep(o) {
                continue;
            }
            let (uu, vv) = (limit(u, 0.0, 1.0), if s.closed { v } else { limit(v, 0.0, 1.0) });
            let n = out(s, uu, vv);
            let top = add(o, mul(n, w * 0.2));
            let half = |q: usize| mix(top, pt(s, at(q).0, at(q).1, 0.0), 0.62);
            let clear = noise(i as f64 * 1.7, j as f64 * 2.9, c.seed) > if c.mat == Mat::Whitewash { 2.0 } else { 0.9 };
            let mat = if c.lit && noise(i as f64 * 3.1, j as f64, c.seed) > 0.6 { Mat::Lamp } else if clear { if s.closed { film } else { Mat::Glazing } } else if c.mat == Mat::Whitewash || !s.closed { film } else { Mat::Glazing };
            m.el(Kind::CurtainWall, "air cushion");
            for q in 0..6 {
                let (a, b) = (pt(s, at(q + 1).0, at(q + 1).1, 0.0), pt(s, at(q).0, at(q).1, 0.0));
                let (x, y) = (add(half(q + 1), mul(n, w * 0.06)), add(half(q), mul(n, w * 0.06)));
                let lean = |p: V3, k: f64| unit(add(n, mul(unit(sub(p, o)), k)));
                m.tri_n(mat, top, x, y, n, lean(x, 0.35), lean(y, 0.35));
                m.tri_n(mat, x, a, b, lean(x, 0.35), lean(a, 1.0), lean(b, 1.0));
                m.tri_n(mat, x, b, y, lean(x, 0.35), lean(b, 1.0), lean(y, 0.35));
            }
            m.el(Kind::Beam, "cushion frame");
            for q in 0..3 {
                let (a, b) = (pt(s, at(q).0, at(q).1, 0.02), pt(s, at(q + 1).0, at(q + 1).1, 0.02));
                m.limb(if c.mat == Mat::Titanium { Mat::Whitewash } else { c.mat }, a, b, w * 0.034, w * 0.034, 5);
            }
        }
    }
}

/// Closes the edge between a sheet and its lining.
fn hem(m: &mut Model, mat: Mat, s: &Shell, d: f64) {
    m.el(Kind::Roof, "roof edge");
    let (r, c) = (s.rows(), s.cols());
    for j in 0..c {
        m.quad(mat, s.off(0, j, -d), s.off(0, j + 1, -d), s.p[0][j + 1], s.p[0][j]);
        m.quad(mat, s.p[r][j], s.p[r][j + 1], s.off(r, j + 1, -d), s.off(r, j, -d));
    }
    if !s.closed {
        for i in 0..r {
            m.quad(mat, s.p[i][0], s.p[i + 1][0], s.off(i + 1, 0, -d), s.off(i, 0, -d));
            m.quad(mat, s.off(i, c, -d), s.off(i + 1, c, -d), s.p[i + 1][c], s.p[i][c]);
        }
    }
}

/// A sheet with a skin outside and a white lining within.
fn sheet(m: &mut Model, c: &Cx, k: usize, lu: f64, lv: f64, d: f64, f: &dyn Fn(f64, f64) -> V3) -> Shell {
    let sh = face(m, c, k, false, lu, lv, 12, &whole, f);
    m.el(Kind::Vault, "lining");
    sh.lining(m, if c.mat == Mat::Timber { Mat::Oak } else { Mat::Plaster }, d, 0, sh.cols());
    hem(m, c.mat, &sh, d);
    sh
}

/// Glass with mullions between a line on the ground and a line above.
fn glass(m: &mut Model, c: &Cx, n: usize, lo: &dyn Fn(f64) -> V3, hi: &dyn Fn(f64) -> V3) {
    m.el(Kind::CurtainWall, "glass wall");
    let tall = |t: f64| len(sub(hi(t), lo(t)));
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        let mat = if c.lit && i % 2 == 0 { Mat::Lamp } else { Mat::Glazing };
        if tall(a) > 0.2 || tall(b) > 0.2 {
            m.quad(mat, lo(a), lo(b), hi(b), hi(a));
        }
        if tall(a) > 0.4 && !c.far {
            m.bar(c.metal, lo(a), hi(a), 0.14, 0.3);
            let rows = (tall(a) / 3.6) as usize;
            for q in 1..rows + 1 {
                let z = q as f64 * 3.6;
                if tall(b) > z {
                    let up = p3(0.0, 0.0, z);
                    m.bar(c.metal, add(lo(a), up), add(lo(b), up), 0.1, 0.12);
                }
            }
        }
    }
}

/// Any six-sided solid, with a skin on its four sides.
fn block(m: &mut Model, c: &Cx, k: usize, lo: [V3; 4], hi: [V3; 4], keep: Keep) {
    for i in 0..4 {
        let q = (i + 1) % 4;
        let lu = 0.5 * (len(sub(hi[i], lo[i])) + len(sub(hi[q], lo[q])));
        let lv = 0.5 * (len(sub(lo[q], lo[i])) + len(sub(hi[q], hi[i])));
        if lu < 0.3 || lv < 0.3 {
            continue;
        }
        face(m, c, k, false, lu, lv, 1, keep, &|u, v| mix(mix(lo[i], lo[q], v), mix(hi[i], hi[q], v), u));
    }
    m.el(Kind::Slab, "roof");
    m.quad(if c.mat == Mat::DarkMetal { Mat::Granite } else { Mat::Concrete }, hi[0], hi[1], hi[2], hi[3]);
    m.quad(c.mat, lo[3], lo[2], lo[1], lo[0]);
    for i in 0..4 {
        m.bar(c.mat, hi[i], hi[(i + 1) % 4], 0.6, 1.3);
    }
}

fn corners(x: f64, y: f64, z: f64, w: f64, d: f64, turn: f64) -> [V3; 4] {
    let (c, s) = (cos(turn), sin(turn));
    let q = |a: f64, b: f64| p3(x + a * c - b * s, y + a * s + b * c, z);
    [q(-w, -d), q(w, -d), q(w, d), q(-w, d)]
}

/// An upright box, by half sizes.
fn boxed(m: &mut Model, c: &Cx, k: usize, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, turn: f64) {
    block(m, c, k, corners(x, y, z, w, d, turn), corners(x, y, z + h, w, d, turn), &whole);
}

/// A round body on an upright axis, with a lid if it does not close itself.
fn turned(m: &mut Model, c: &Cx, k: usize, x: f64, y: f64, z: f64, h: f64, keep: Keep, r: &dyn Fn(f64, f64) -> f64) -> Shell {
    let mut wide = 0.0;
    for i in 0..9 {
        wide = max(wide, r(i as f64 / 8.0, 0.0));
    }
    let sh = face(m, c, k, true, h * 1.15, TAU * wide * 0.92, 10, keep, &|u, v| {
        let q = r(u, v * TAU);
        p3(x + q * cos(v * TAU), y + q * sin(v * TAU), z + h * u)
    });
    if r(1.0, 0.0) > 0.4 {
        lid(m, Mat::Concrete, &sh, 0.0);
    }
    sh
}
fn lid(m: &mut Model, mat: Mat, sh: &Shell, down: f64) {
    m.el(Kind::Roof, "roof");
    let n = sh.rows();
    let mut o = p3(0.0, 0.0, 0.0);
    for j in 0..sh.cols() {
        o = add(o, mul(sh.p[n][j], 1.0 / sh.cols() as f64));
    }
    let d = p3(0.0, 0.0, -down);
    for j in 0..sh.cols() {
        m.tri(mat, add(o, d), add(sh.p[n][j], d), add(sh.p[n][j + 1], d));
    }
}

fn ball(m: &mut Model, c: &Cx, k: usize, o: V3, r: f64, low: f64, keep: Keep) -> Shell {
    // `low` cuts the ball off, from -1 at its foot to 1.
    let g0 = angle(low, root(max(0.0, 1.0 - low * low)));
    face(m, c, k, true, r * (PI * 0.5 - g0), TAU * r * 0.8, 12, keep, &|u, v| {
        let (g, a) = (lerp(g0, PI * 0.4999, u), v * TAU);
        p3(o.x + r * cos(g) * cos(a), o.y + r * cos(g) * sin(a), o.z + r * sin(g))
    })
}

/// Tables of the inside: floors seen through glass.
fn floors(m: &mut Model, a: f64, b: f64, round_: bool, z0: f64, h: f64, step: f64) {
    m.el(Kind::Slab, "floor");
    let mut z = z0;
    while z < z0 + h - 2.0 {
        if round_ {
            let mut ring = Vec::new();
            for i in 0..40 {
                let t = i as f64 / 40.0 * TAU;
                ring.push(p2(a * cos(t), b * sin(t)));
            }
            m.prism(Mat::Interior, &ring, z, z + 0.4);
        } else {
            m.cube(Mat::Interior, -a, -b, z, a, b, z + 0.4);
        }
        z += step;
    }
}

fn mass(m: &mut Model, c: &Cx, kind: usize, k: usize, rng: &mut Rng) -> Foot {
    let (r, h) = (c.r, c.h);
    let foot = |a: f64, b: f64, round: bool, front: f64| Foot { a, b, round, front };
    match kind {
        0 => {
            // Each half of a sail fans out from its own foot to the ridge.
            let sail = |m: &mut Model, x: f64, y: f64, w: f64, l: f64, h: f64, way: f64| {
                let ridge = |v: f64| p3(x, y - way * lerp(-0.62 * l, 0.62 * l, v), h * (0.12 + 0.88 * root(root(v) * (0.25 + 0.75 * v))));
                let half = |s: f64, u: f64, v: f64| -> V3 {
                    let a = p3(x + s * w, y + way * l * 0.06, 0.0);
                    let b = ridge(v);
                    let bulge = sin(u * PI) * 0.2 * len(sub(b, a));
                    let o = unit(p3(s * 0.8, -way * (v - 0.45) * 0.9, 0.75));
                    add(mix(a, b, u), mul(o, bulge))
                };
                for s in [-1.0, 1.0] {
                    // Seen from outside, columns run anticlockwise.
                    let turn = s * way > 0.0;
                    sheet(m, c, k, h * 1.1, l * 1.15, 0.6, &|u, v| half(s, u, if turn { 1.0 - v } else { v }));
                    m.el(Kind::Footing, "sail foot");
                    m.dome(Mat::Concrete, x + s * w, y + way * l * 0.06, -0.2, w * 0.13, 0.9, 16);
                }
                // The mouth is closed by glass that hangs inside the first rib.
                m.el(Kind::CurtainWall, "mouth");
                let mut g = Vec::new();
                for i in 0..13 {
                    let u = i as f64 / 12.0;
                    let (a, b) = (half(-1.0, u, 0.86), half(1.0, u, 0.86));
                    let mut row = Vec::new();
                    for j in 0..9 {
                        let t = j as f64 / 8.0;
                        let p = mix(a, b, t);
                        row.push(add(p, p3(0.0, -way * 0.14 * l * sin(t * PI) * (1.0 - u), 0.0)));
                    }
                    g.push(row);
                }
                m.grid(if c.lit { Mat::Lamp } else { Mat::Glazing }, &g, false, 1);
                for j in 0..9 {
                    for i in 0..12 {
                        m.bar(c.metal, g[i][j], g[i + 1][j], 0.16, 0.34);
                    }
                }
                for i in 1..12 {
                    for j in 0..8 {
                        m.bar(c.metal, g[i][j], g[i][j + 1], 0.1, 0.12);
                    }
                }
            };
            let turn = 0.10 + 0.08 * c.k[0];
            for (x, s, lean) in [(-0.36, 1.0, -turn), (0.4, 0.84, turn)] {
                m.place(x * r, 0.0, m.frame.z, lean);
                let (w, l) = (r * 0.34 * s, r * 0.72 * s);
                sail(m, 0.0, -r * 0.5 * s, w * 0.8, l * 0.9, h * 0.62 * s, 1.0);
                sail(m, 0.0, -r * 0.02 * s, w, l * 1.1, h * s, 1.0);
                sail(m, 0.0, r * 0.5 * s, w * 0.86, l * 0.8, h * 0.7 * s, 1.0);
                sail(m, 0.0, r * 0.82 * s, w * 0.72, l * 0.7, h * 0.46 * s, -1.0);
                let z = m.frame.z;
                m.place(0.0, 0.0, z, 0.0);
            }
            let z = m.frame.z;
            m.place(-r * 0.98, -r * 0.62, z, -0.5);
            sail(m, 0.0, 0.0, r * 0.12, r * 0.24, h * 0.26, 1.0);
            sail(m, 0.0, r * 0.2, r * 0.1, r * 0.2, h * 0.2, -1.0);
            m.place(0.0, 0.0, z, 0.0);
            foot(r * 1.02, r * 1.06, false, r * 0.75)
        }
        1 => {
            let d = r * 0.62;
            let (a, b) = (-0.34 - 0.12 * c.k[0], 0.42 + 0.12 * c.k[1]);
            let bell = |t: f64| 1.0 / (1.0 + t * t * t * t);
            let line = |x: f64| -> f64 {
                let e = 1.0 - x * x;
                let q = max(0.0, e);
                max(0.02, h * smooth(min(1.0, q * 2.6)) * (0.95 * bell((x - a) / 0.3) + (0.46 + 0.2 * c.k[2]) * bell((x - b) / 0.26) + 0.05))
            };
            let front = |x: f64| -d * (0.74 + 0.26 * cos(x * 3.0 + 0.8 * c.k[3])) - d * 0.12;
            let roof = |u: f64, v: f64| -> V3 {
                let x = 2.0 * v - 1.0;
                // From the front edge back, then down to the plaza.
                let s = u;
                let fall = if s < 0.18 { 1.0 - 0.0 * s } else { let t = (s - 0.18) / 0.82; let q = 1.0 - smooth(t); q * q * 0.35 + q * 0.65 };
                let y = lerp(front(x), d * (0.95 + 0.25 * cos(x * 2.0)), s);
                let lip = if s < 0.06 { 0.94 } else { 1.0 };
                p3(x * r * (1.0 + 0.10 * s) + r * 0.12 * s * fall, y, line(x) * fall * lip + 0.03)
            };
            sheet(m, c, k, d * 2.4, r * 2.5, 0.7, &roof);
            // A second fold peels off the first and runs to the ground.
            let wing = |u: f64, v: f64| -> V3 {
                let x = lerp(-1.18, -0.2, v);
                let t = (v - 0.12) / 0.88;
                let z = h * 0.52 * smooth(limit(t * 1.7, 0.0, 1.0)) * (1.0 - 0.55 * smooth(limit((t - 0.45) * 2.0, 0.0, 1.0)));
                let y = lerp(front(-0.2) - d * (0.42 - 0.24 * v), front(x) + d * 0.32, u);
                p3(x * r, y, 0.03 + z * (1.0 - 0.35 * u * u))
            };
            sheet(m, c, k, d * 0.7, r * 1.15, 0.6, &wing);
            glass(m, c, 44, &|t| { let x = lerp(-0.93, 0.93, t); p3(x * r, front(x) + 4.6, 0.0) }, &|t| { let x = lerp(-0.93, 0.93, t); p3(x * r + r * 0.006, front(x) + 4.6, max(0.0, line(x) - 0.9)) });
            for z in [5.5, 11.0, 16.5] {
                m.el(Kind::Slab, "gallery");
                let mut last: Option<V3> = None;
                for i in 0..45 {
                    let x = lerp(-0.9, 0.9, i as f64 / 44.0);
                    if line(x) > z + 3.0 {
                        let p = p3(x * r, front(x) + 13.0, z);
                        if let Some(q) = last {
                            m.bar(Mat::Whitewash, q, p, 9.0, 0.5);
                        }
                        last = Some(p);
                    } else {
                        last = None;
                    }
                }
            }
            foot(r * 1.12, d * 1.22, false, -front(a * 0.5) - 3.0)
        }
        2 => {
            // Tent-like hills of glass. Broad white bands rise from the ground,
            // wind around each hill and lift off it, so that light falls in.
            let hill = |m: &mut Model, x: f64, y: f64, w: f64, h: f64, bands: &[(f64, f64, f64, f64)]| {
                let at = |u: f64, g: f64| {
                    let e = 1.0 - u;
                    let q = w * (0.34 * e + 0.66 * e * e) * (1.0 + 0.2 * cos(g - 0.4) + 0.08 * cos(3.0 * g));
                    p3(x + q * cos(g) + w * 0.12 * u, y + q * 0.78 * sin(g), h * u)
                };
                m.el(Kind::CurtainWall, "glass hill");
                let mut g = Vec::new();
                for i in 0..19 {
                    let mut row = Vec::new();
                    for j in 0..61 {
                        row.push(at(i as f64 / 18.0 * 0.985, j as f64 / 60.0 * TAU));
                    }
                    g.push(row);
                }
                m.grid(if c.lit { Mat::Lamp } else { Mat::Glazing }, &g, true, 1);
                if !c.far {
                    for i in 0..18 {
                        for j in 0..60 {
                            m.bar(c.metal, g[i][j], g[i + 1][j], 0.12, 0.22);
                            if i % 2 == 1 {
                                m.bar(c.metal, g[i][j], g[i][j + 1], 0.1, 0.16);
                            }
                        }
                    }
                }
                for &(from, turn, top, fat) in bands {
                    let on = |u: f64, v: f64| {
                        let v = if turn > 0.0 { v } else { 1.0 - v };
                        let mid = -0.12 + (top + 0.12) * smooth(v) ;
                        let wide = fat * (0.45 + 0.9 * sin(limit(v * 1.05, 0.0, 1.0) * PI)) + 0.05;
                        let t = mid + (u - 0.5) * wide;
                        let g = from + turn * v;
                        let k = limit(t, 0.0, 0.985);
                        let p = at(k, g);
                        // The band runs out over the plaza where it meets the ground.
                        let over = max(0.0, -t) * w * 0.9;
                        let off = w * 0.03 + w * 0.09 * (1.0 - u) * sin(v * PI) + over;
                        p3(p.x + off * cos(g), p.y + off * sin(g), p.z + w * 0.012 + w * 0.02 * u * sin(v * PI))
                    };
                    sheet(m, c, k, w * fat * 1.1, w * mag(turn) * 0.75, 0.45, &on);
                }
            };
            let j = 0.5 * c.k[0];
            hill(m, -r * 0.26, 0.0, r * 0.66, h, &[(2.5 + j, 3.7, 0.86, 0.42), (5.6 + j, 3.4, 0.92, 0.36), (4.4 + j, -2.6, 0.5, 0.26)]);
            hill(m, r * 0.52, r * 0.04, r * 0.5, h * (0.55 + 0.2 * c.k[1]), &[(0.4 + j, -3.5, 0.84, 0.44), (3.4 + j, -3.2, 0.9, 0.4)]);
            foot(r * 1.12, r * 0.86, true, r * 0.7)
        }
        3 => {
            let n = 12 + (c.k[0] * 5.0) as usize;
            let billow = |m: &mut Model, x: f64, y: f64, w: f64, d: f64, tall: f64, turn: f64, seed: f64| {
                let sh = face(m, c, k, true, tall * 1.1, (w + d) * 4.2, 12, &whole, &|u, v| {
                    let g = v * TAU;
                    let e = 1.0 + 0.34 * u * u + 0.09 * sin(u * 5.0 + seed);
                    let (px, py) = (w * e * boxy(cos(g), 0.75), d * (1.0 + 0.2 * u) * boxy(sin(g), 0.6) * (1.0 + 0.16 * sin(g * 2.0 + seed + u * 2.0)));
                    let t = turn + 0.55 * u * sin(seed * 2.0);
                    let cx = w * 0.55 * sin(u * 2.2 + seed) - w * 0.55 * sin(seed);
                    let cy = d * 0.5 * sin(u * 1.8 + seed * 1.7) - d * 0.5 * sin(seed * 1.7);
                    let top = tall * (1.0 + 0.16 * cos(g + seed) * u);
                    p3(x + cx + px * cos(t) - py * sin(t), y + cy + px * sin(t) + py * cos(t), top * u)
                });
                lid(m, c.mat, &sh, 0.8);
            };
            // The tall flower in the middle, then petals that spread out.
            for i in 0..5 {
                let a = i as f64 / 5.0 * TAU + 0.4;
                billow(m, r * 0.17 * cos(a), r * 0.15 * sin(a), r * 0.13, r * 0.11, h * (0.78 + 0.22 * rng.unit()), a, rng.range(0.0, 6.0));
            }
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + rng.range(-0.12, 0.12);
                let e = rng.range(0.4, 0.72);
                billow(m, r * e * cos(a) * 1.12, r * e * sin(a) * 0.72, r * rng.range(0.13, 0.24), r * rng.range(0.07, 0.12), h * rng.range(0.3, 0.66), a + rng.range(-0.5, 0.5), rng.range(0.0, 6.0));
            }
            // Stone halls hold the metal together.
            let stone = Cx { mat: Mat::Limestone, metal: Mat::Granite, hole: 5, cap: 700.0, k: c.k, ..*c };
            boxed(m, &stone, 8, r * 0.52, -r * 0.1, 0.0, r * 0.3, r * 0.17, h * 0.3, 0.12);
            boxed(m, &stone, 8, -r * 0.55, r * 0.12, 0.0, r * 0.27, r * 0.2, h * 0.26, -0.2);
            boxed(m, &stone, 8, 0.0, r * 0.34, 0.0, r * 0.4, r * 0.2, h * 0.34, 0.0);
            glass(m, c, 16, &|t| p3(lerp(-r * 0.3, r * 0.3, t), -r * 0.46 - r * 0.08 * sin(t * PI), 0.0), &|t| p3(lerp(-r * 0.24, r * 0.24, t), -r * 0.2, h * (0.42 + 0.14 * sin(t * PI))));
            // Long curling strips throw their shade over the doors.
            for i in 0..3 {
                let s = i as f64 - 1.0;
                sheet(m, c, k, r * 0.28, r * 0.85, 0.35, &|u, v| p3(s * r * 0.55 + (v - 0.5) * r * 0.75, -r * 0.5 - r * 0.2 * u + r * 0.12 * sin(v * 4.0 + s), h * (0.24 + 0.1 * u + 0.07 * sin(v * 5.0 + s * 2.0) + 0.04 * i as f64)));
            }
            foot(r * 1.05, r * 0.74, true, r * 0.52)
        }
        4 => {
            let n = 4 + (c.k[0] * 3.99) as usize;
            let mut z = 0.0;
            for i in 0..n {
                let t = i as f64 / n as f64;
                let tall = h / n as f64 * (0.8 + 0.4 * ((c.k[(i % 5) + 1] + 0.37 * i as f64) % 1.0));
                let tall = if i + 1 == n { h - z } else { min(tall, h - z - 4.0 * (n - 1 - i) as f64) };
                let (w, d) = (r * (0.66 - 0.2 * t) * (0.85 + 0.35 * c.k[(i + 2) % 6]), r * (0.5 - 0.12 * t) * (0.85 + 0.3 * c.k[(i + 4) % 6]));
                let (x, y) = if i == 0 { (0.0, 0.0) } else { (r * 0.52 * (c.k[(i + 1) % 6] - 0.5), r * 0.46 * (c.k[(i + 3) % 6] - 0.5)) };
                boxed(m, c, k, x, y, z, w, d, tall - 0.5, 0.0);
                if i > 0 {
                    m.el(Kind::CurtainWall, "shadow gap");
                    m.cube(Mat::Glazing, x - w * 0.7, y - d * 0.7, z - 0.6, x + w * 0.7, y + d * 0.7, z + 0.1);
                }
                z += tall;
            }
            foot(r * 0.8, r * 0.62, false, r * 0.5 * (0.85 + 0.3 * c.k[4]))
        }
        5 => {
            // Five decks stay straight, and the net leans from one to the next.
            let n = 5;
            let (w, d) = (r * 0.62, r * 0.5);
            let mut lo = corners(0.0, 0.0, 0.0, w * 0.92, d * 0.92, 0.0);
            let mut z = 0.0;
            for i in 0..n {
                let e = |q: usize| c.k[(q + i) % 6] - 0.5;
                let (x, y) = (r * 0.62 * e(0), r * 0.56 * e(1));
                let s = 0.72 + 0.36 * c.k[(i * 2 + 1) % 6];
                let gap = h * 0.11;
                let deck = h / n as f64 - gap;
                let bottom = corners(x, y, z + gap, w * s, d * s, 0.0);
                let top = corners(x, y, z + gap + deck, w * s, d * s, 0.0);
                block(m, c, k, lo, bottom, &whole);
                block(m, c, k, bottom, top, &whole);
                lo = top;
                z += gap + deck;
            }
            foot(r * 0.72, r * 0.6, false, d * 0.92)
        }
        6 => {
            // Houses of one size lean on each other like a hill town.
            let u = 5.2;
            let nx = limit(r * 2.0 / (u * 2.2), 6.0, 15.0) as i64;
            let n = limit(h / 3.4, 4.0, 14.0) as i64;
            let cell = u * 2.2;
            let mut taken: Vec<(i64, i64, i64)> = Vec::new();
            for z in 0..n {
                for x in 0..nx {
                    for y in 0..5 {
                        // Three crests, stepped back towards the rear.
                        let e = x as f64 / nx as f64 * 3.0;
                        let crest = 0.45 + 0.55 * mag(sin(e * PI));
                        let lim = n as f64 * crest * (0.4 + 0.18 * y as f64) * (0.82 + 0.3 * noise(x as f64 * 1.3, y as f64 * 2.1, c.seed));
                        let under = z == 0 || taken.contains(&(x, y, z - 1)) || taken.contains(&(x + 1, y, z - 1)) || taken.contains(&(x, y + 1, z - 1));
                        if (z as f64) < lim && under && (z < 2 || noise(x as f64 * 5.1 + z as f64 * 3.3, y as f64 * 4.7, c.seed + 9) > 0.4) {
                            taken.push((x, y, z));
                        }
                    }
                }
            }
            for q in 0..taken.len() {
                let (x, y, z) = taken[q];
                let jig = noise(x as f64 * 7.0 + z as f64, y as f64 * 5.0, c.seed) - 0.5;
                let (ox, oy) = ((x as f64 - (nx - 1) as f64 / 2.0) * cell + jig * 3.2 + if z % 2 == 0 { 0.0 } else { 2.0 }, (y as f64 - 2.0) * cell * 0.95 + jig * 2.6 + z as f64 * 0.5);
                let zz = z as f64 * 3.4;
                let long = (x + y + z) % 2 == 0;
                let (w, d) = if long { (cell * 0.62, cell * 0.36) } else { (cell * 0.38, cell * 0.6) };
                m.el(Kind::Wall, "home module");
                m.tint = (jig * 40.0) as i8;
                m.cube(c.mat, ox - w, oy - d, zz, ox + w, oy + d, zz + 3.3);
                m.tint = 0;
                if c.far {
                    continue;
                }
                let open = |dx: i64, dy: i64| !taken.contains(&(x + dx, y + dy, z));
                m.el(Kind::Window, "module window");
                for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                    if !open(dx, dy) {
                        continue;
                    }
                    let (fx, fy) = (dx as f64, dy as f64);
                    let half = if dx == 0 { w } else { d };
                    let wide = half * if (x + z) % 3 == 0 { 0.34 } else { 0.62 };
                    let o = p3(ox + fx * w, oy + fy * d, zz);
                    let a = |t: f64, e: f64, z: f64| p3(o.x + fx * e + mag(fy) * t, o.y + fy * e + mag(fx) * t, zz + z);
                    let (p, q) = (a(-wide, 0.0, 0.5), a(wide, 0.09, 2.7));
                    m.cube(Mat::DarkMetal, min(p.x, q.x), min(p.y, q.y), p.z, max(p.x, q.x), max(p.y, q.y), q.z);
                    let (p, q) = (a(-wide + 0.12, 0.05, 0.62), a(wide - 0.12, 0.12, 2.58));
                    m.cube(Mat::Glazing, min(p.x, q.x), min(p.y, q.y), p.z, max(p.x, q.x), max(p.y, q.y), q.z);
                }
                if !taken.contains(&(x, y, z + 1)) {
                    // The roof is the garden of a neighbour.
                    let t = zz + 3.3;
                    m.el(Kind::Railing, "roof garden");
                    for (ax, ay, bx, by) in [(-w, -d, w, -d), (w, -d, w, d), (w, d, -w, d), (-w, d, -w, -d)] {
                        m.bar(c.mat, p3(ox + ax, oy + ay, t + 0.45), p3(ox + bx, oy + by, t + 0.45), 0.22, 0.95);
                    }
                    if jig > -0.1 {
                        m.cube(Mat::Grass, ox - w + 0.3, oy - d + 0.3, t, ox + w * 0.2, oy + d - 0.3, t + 0.12);
                        for _ in 0..3 {
                            let p = p3(ox + rng.range(-w * 0.8, 0.0), oy + rng.range(-d * 0.7, d * 0.7), t + 0.1);
                            bush(m, p, rng.range(0.4, 0.8), rng);
                        }
                    }
                }
            }
            // Lift towers with walks in the air tie the hill together.
            for i in 0..3 {
                let x = (i as f64 - 1.0) * nx as f64 * cell * 0.33;
                boxed(m, &Cx { hole: 4, cap: 300.0, ..*c }, 8, x + cell * 0.5, cell * 2.75, 0.0, 3.0, 3.0, min(h, n as f64 * 3.4) + 5.0, 0.0);
                m.el(Kind::Bridge, "street in the air");
                let z = 3.4 * (n as f64 * 0.4).floor();
                m.cube(Mat::Concrete, x - cell * 1.6, cell * 2.45, z - 0.4, x + cell * 1.6, cell * 2.45 + 2.6, z);
                m.rail(Mat::DarkMetal, p2(x - cell * 1.6, cell * 2.45 + 2.55), p2(x + cell * 1.6, cell * 2.45 + 2.55), z, 1.1, 0.4);
                for q in [-1.45, 0.0, 1.45] {
                    m.cube(Mat::Concrete, x + cell * q - 0.4, cell * 2.45 + 0.9, 0.0, x + cell * q + 0.4, cell * 2.45 + 1.7, z - 0.4);
                }
            }
            foot(nx as f64 * cell * 0.5 + 6.0, cell * 3.4, false, cell * 2.5)
        }
        7 => {
            let spots = [(-0.5, -0.24, 0.44, 0.86), (0.36, -0.36, 0.42, 0.72), (0.54, 0.34, 0.38, 1.0), (-0.32, 0.46, 0.36, 0.78)];
            let shape = |i: usize, t: f64, a: f64| -> f64 {
                let q = 1.0 - t;
                let dome = if q > 0.0 { root(1.0 - t * t * t) } else { 0.0 };
                r * spots[i].2 * max(0.05, dome) * (0.93 + 0.14 * min(1.0, t * 5.0)) * (1.0 + 0.09 * cos(2.0 * a + 6.0 * c.k[i] + t) + 0.05 * cos(3.0 * a + i as f64))
            };
            for i in 0..4 {
                let (x, y, _, e) = spots[i];
                let (x, y) = (x * r, y * r);
                turned(m, c, k, x, y, 0.0, h * e, &whole, &|t, a| shape(i, t, a));
            }
            for (a, b, z) in [(0, 1, 0.32), (1, 2, 0.45), (2, 3, 0.38), (3, 0, 0.5), (0, 1, 0.55)] {
                let z = (h * z / 4.2).floor() * 4.2;
                let (p, q) = (p3(spots[a].0 * r, spots[a].1 * r, z), p3(spots[b].0 * r, spots[b].1 * r, z));
                let way = unit(sub(q, p));
                let side = p3(-way.y, way.x, 0.0);
                let sp = Spine::path(18, &|t| add(mix(p, q, 0.14 + 0.72 * t), mul(side, r * 0.09 * sin(t * PI))));
                m.el(Kind::Bridge, "bridge between pebbles");
                let w = 4.2;
                for (z0, z1, e) in [(-0.7, 0.7, 1.0), (3.4, 4.7, 1.0)] {
                    sweep(m, c.mat, &sp, &|_| slab(-w * e, z0, w * e, z1), 0);
                }
                sweep(m, Mat::Glazing, &sp, &|_| slab(-w * 0.92, 0.7, w * 0.92, 3.4), 0);
            }
            foot(r * 1.0, r * 0.92, true, r * 0.72)
        }
        8 => {
            let n = 5;
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + c.k[0] * 2.0;
                let (x, y) = (r * 0.3 * cos(a) * 1.3, r * 0.24 * sin(a));
                let turn = a + rng.range(-0.4, 0.4);
                let (w, d) = (r * rng.range(0.24, 0.42), r * rng.range(0.16, 0.26));
                let lo = corners(x, y, 0.0, w, d, turn);
                let go = p3(cos(a) * r * rng.range(0.12, 0.3), sin(a) * r * rng.range(0.1, 0.26), 0.0);
                let mut hi = corners(x + go.x, y + go.y, 0.0, w * rng.range(0.8, 1.2), d * rng.range(0.7, 1.4), turn + rng.range(-0.25, 0.25));
                let tall = h * rng.range(0.62, 0.9);
                for q in 0..4 {
                    hi[q].z = tall * if q == i % 4 { 1.12 } else if q == (i + 2) % 4 { rng.range(0.34, 0.6) } else { rng.range(0.6, 0.98) };
                }
                block(m, c, k, lo, hi, &whole);
                // Slashes of glass cross each face of the crystal.
                m.el(Kind::Window, "slash window");
                for q in 0..4 {
                    let e = (q + 1) % 4;
                    let f = |u: f64, v: f64| mix(mix(lo[q], lo[e], v), mix(hi[q], hi[e], v), u);
                    let nn = unit(cross(sub(f(0.5, 1.0), f(0.5, 0.0)), sub(f(1.0, 0.5), f(0.0, 0.5))));
                    let up = mul(nn, 0.55);
                    for s in 0..2 {
                        let (u0, u1, w0) = (0.12 + 0.36 * s as f64, 0.5 + 0.36 * s as f64, rng.range(0.07, 0.13));
                        let (v0, v1) = if rng.chance(0.5) { (0.08, 0.92) } else { (0.92, 0.08) };
                        let p = [f(u0, v0), f(u1, v1), f(u1 + w0, v1), f(u0 + w0, v0)];
                        let g = [add(p[0], up), add(p[1], up), add(p[2], up), add(p[3], up)];
                        m.quad(if c.lit { Mat::Lamp } else { Mat::Glazing }, g[0], g[1], g[2], g[3]);
                        for t in 0..4 {
                            m.quad(c.metal, p[t], p[(t + 1) % 4], g[(t + 1) % 4], g[t]);
                        }
                    }
                }
            }
            foot(r * 0.92, r * 0.78, true, r * 0.42)
        }
        9 => {
            let n = 9;
            // Rings of nine: over the doors, around the hall, and closed on top.
            for (ring, r0, top, lean, wide, half) in [(0, 0.86, 0.42, 0.34, 0.40, 0.5), (1, 0.7, 0.72, 0.10, 0.36, 0.0), (2, 0.5, 1.0, -0.42, 0.30, 0.5)] {
                for i in 0..n {
                    let a = (i as f64 + half) / n as f64 * TAU + PI / 2.0;
                    let (cx, cy) = (cos(a), sin(a));
                    let tall = h * top;
                    let sh = sheet(m, &Cx { cap: 380.0, ..*c }, k, tall * 1.15, r * wide * 1.6, 0.45, &|u, v| {
                        let s = 2.0 * v - 1.0;
                        let leaf = lerp(root(1.0 - u), 1.0 - u * u, 0.45) * (0.82 + 0.42 * sin(u * PI * 0.8));
                        // A keel runs up the middle of each leaf.
                        let q = r * (r0 + 0.12 * sin(u * PI) + lean * u * u) - r * (0.10 * s * s + 0.05 * mag(s)) * leaf;
                        let t = r * wide * leaf * s;
                        p3(q * cx - t * cy, q * cy + t * cx, tall * u)
                    });
                    let _ = sh;
                    if ring == 0 {
                        // Steel ribs of the pool terraces spread between petals.
                        m.el(Kind::Slab, "pool");
                        let q = r * 1.16;
                        m.lathe(Mat::Water, q * cx, q * cy, &[(r * 0.17, 0.16), (0.0, 0.16)], 24, 0.0, TAU, 0);
                        m.tube(Mat::Marble, q * cx, q * cy, r * 0.17, r * 0.185, 0.0, 0.4, 24, 0.0, TAU);
                    }
                }
            }
            m.el(Kind::CurtainWall, "hall glass");
            m.lathe(Mat::Glazing, 0.0, 0.0, &[(r * 0.72, 0.0), (r * 0.66, h * 0.3)], 54, 0.0, TAU, 0);
            m.lathe(Mat::Glazing, 0.0, 0.0, &[(r * 0.4, h * 0.6), (r * 0.12, h * 0.9), (0.0, h * 0.93)], 36, 0.0, TAU, 0);
            foot(r * 1.36, r * 1.36, true, r * 0.72)
        }
        10 => {
            // The hole sits off centre, so the ring is thin on one side.
            let (a, b) = (r * 0.56, h * 0.33);
            let zc = h * 0.5;
            face(m, c, k, true, TAU * (a + b) * 0.5, r * 1.5, 48, &whole, &|u, v| {
                let (g, f) = (u * TAU, v * TAU);
                let thick = 1.0 + 0.42 * cos(g - 2.4);
                let (tx, ty) = (r * 0.27 * thick, r * 0.36);
                let e = tx * cos(f);
                p3((a + e) * cos(g), ty * sin(f), zc + (b + e * h * 0.6 / r) * sin(g))
            });
            foot(r * 0.86, r * 0.4, true, r * 0.34)
        }
        11 => {
            let low = h * 0.34;
            // Stem, underside, a band of windows, and the parapet.
            turned(m, c, k, 0.0, 0.0, 0.0, low, &whole, &|t, _| r * (0.2 + 0.12 * (1.0 - t) * (1.0 - t) + 0.05 * t * t));
            let under = |t: f64| r * lerp(0.25, 0.94, root(t) * (1.0 - 0.12 * t) + 0.12 * t);
            turned(m, &Cx { hole: 0, ..*c }, k, 0.0, 0.0, low, h * 0.3, &whole, &|t, _| under(t));
            turned(m, c, 7, 0.0, 0.0, low + h * 0.3, h * 0.15, &whole, &|t, _| r * (0.92 + 0.05 * t));
            m.el(Kind::Slab, "rim");
            m.lathe(c.mat, 0.0, 0.0, &[(r * 0.94, low + h * 0.285), (r * 0.98, low + h * 0.29), (r * 0.985, low + h * 0.315), (r * 0.9, low + h * 0.315)], 96, 0.0, TAU, 2);
            turned(m, &Cx { hole: 0, ..*c }, k, 0.0, 0.0, low + h * 0.45, h * 0.12, &whole, &|t, _| r * (1.0 - 0.06 * t));
            m.el(Kind::Roof, "roof");
            m.lathe(c.mat, 0.0, 0.0, &[(r * 0.94, h * 0.91), (r * 0.9, h * 0.91), (r * 0.88, h * 0.86), (r * 0.3, h * 0.9), (r * 0.26, h), (0.0, h)], 72, 0.0, TAU, 2);
            // The ramp winds up from the plaza to the gallery.
            let sp = Spine::path(70, &|t| {
                let a = -2.2 + t * 4.3;
                let q = r * (0.98 - 0.62 * t * t * t) + r * 0.16 * sin(t * PI);
                p3(q * cos(a), q * sin(a), 0.2 + (low + h * 0.06) * smooth(t))
            });
            m.el(Kind::Stair, "ramp");
            sweep(m, Mat::RedPaint, &sp, &|_| slab(-1.9, -0.5, 1.9, 0.0), 0);
            for s in [-1.9, 1.9] {
                sweep(m, c.mat, &sp, &|_| slab(s - 0.12, -0.5, s + 0.12, 1.1), 0);
            }
            for i in 1..6 {
                let p = sp.point(sp.long() * i as f64 / 6.0, 0.0, 0.0);
                if p.z > 2.0 {
                    m.el(Kind::Column, "ramp column");
                    m.limb(c.mat, p3(p.x, p.y, 0.0), p3(p.x, p.y, p.z - 0.5), 0.3, 0.3, 12);
                }
            }
            foot(r * 0.42, r * 0.42, true, r * 0.3)
        }
        12 => {
            let (w, d) = (r * 0.96, r * 0.42);
            floors(m, w - 1.0, d - 1.0, false, 0.0, h * 0.9, 6.8);
            boxed(m, &Cx { cap: 5000.0, ..*c }, k, 0.0, 0.0, 0.0, w, d, h * 0.86, 0.0);
            // Plant on the roof, painted like the pipes.
            let z = h * 0.86;
            for i in 0..14 {
                let (x, y) = (rng.range(-w * 0.9, w * 0.9), rng.range(-d * 0.7, d * 0.7));
                m.el(Kind::Ornament, "roof plant");
                let t = h * rng.range(0.05, 0.14);
                if i % 2 == 0 {
                    m.cube(if i % 4 == 0 { Mat::SignBlue } else { Mat::Whitewash }, x - 2.6, y - 1.8, z, x + 2.6, y + 1.8, z + t);
                } else {
                    // A cowl that bends towards the street.
                    let q = rng.range(0.7, 1.3);
                    let line = vec![p3(x, y, z), p3(x, y, z + t), p3(x, y - q * 0.4, z + t + q), p3(x, y - q * 1.3, z + t + q * 1.7), p3(x, y - q * 2.6, z + t + q * 1.9)];
                    pipe(m, if i % 4 == 1 { Mat::Whitewash } else { Mat::SignBlue }, &line, &|e| q * (1.0 + 0.5 * e * e), 14);
                }
            }
            for x in [-0.6, 0.62] {
                m.el(Kind::Elevator, "outside lift");
                m.cube(Mat::RedPaint, w * x - 2.0, -d - 8.2, 0.0, w * x + 2.0, -d - 5.2, h * 0.94);
                m.cube(Mat::Glazing, w * x - 1.6, -d - 8.4, h * 0.42, w * x + 1.6, -d - 8.1, h * 0.5);
                m.cube(c.mat, w * x - 2.0, -d - 5.2, h * 0.84, w * x + 2.0, -d + 0.2, h * 0.86);
            }
            foot(w + 4.0, d + 7.0, false, d)
        }
        13 => {
            // Balls in two rows. Where they meet, each stops at the next.
            let mut all: Vec<(V3, f64)> = Vec::new();
            for g in 0..2 {
                let n = 4;
                for i in 0..n {
                    let t = i as f64 / (n - 1) as f64;
                    let e = if g == 0 { 0.36 + 0.24 * sin(t * PI) } else { 0.26 + 0.14 * sin(t * PI + 0.6) };
                    let q = min(r * e * 0.86, h * 1.05);
                    let (x, y) = if g == 0 { (lerp(-0.86, 0.22, t) * r, 0.26 * r + r * 0.13 * sin(t * PI)) } else { (lerp(0.05, 0.9, t) * r, -0.34 * r + r * 0.12 * sin(t * PI)) };
                    all.push((p3(x, y, (if g == 0 { h } else { h * 0.72 } * (0.7 + 0.3 * sin(t * PI)) - q)), q));
                }
            }
            for i in 0..all.len() {
                let (o, q) = all[i];
                let low = limit(-o.z / q, -0.9, 0.6);
                let list = &all;
                ball(m, &Cx { cap: 1300.0, ..*c }, k, o, q, low, &|p| {
                    for j in 0..list.len() {
                        if j != i && len(sub(p, list[j].0)) < list[j].1 * 0.995 {
                            return false;
                        }
                    }
                    true
                });
                if i > 0 && i != 4 {
                    // A great arch stands in the crease between two balls.
                    let (o2, q2) = all[i - 1];
                    let d = sub(o, o2);
                    let l = len(d);
                    let e = (l * l + q2 * q2 - q * q) / (2.0 * l);
                    let rr = q2 * q2 - e * e;
                    if rr > 1.0 {
                        let mid = add(o2, mul(d, e / l));
                        let side = unit(cross(d, p3(0.0, 0.0, 1.0)));
                        let up = unit(cross(side, d));
                        let mut line = Vec::new();
                        for s in 0..41 {
                            let g = s as f64 / 40.0 * PI * 1.4 - PI * 0.2;
                            let p = add(mid, add(mul(side, root(rr) * cos(g)), mul(up, root(rr) * sin(g))));
                            if p.z > -0.2 {
                                line.push(p);
                            }
                        }
                        m.el(Kind::Beam, "arch");
                        pipe(m, c.mat, &line, &|_| 0.55, 8);
                    }
                }
                // Jungle inside.
                m.leaves = 120;
                for _ in 0..if c.far { 0 } else { 7 } {
                    let a = rng.range(0.0, TAU);
                    let e = q * rng.range(0.1, 0.55);
                    m.tree(o.x + e * cos(a), o.y + e * sin(a), 0.0, min(o.z + q, q) * rng.range(0.25, 0.5), if rng.chance(0.4) { 2 } else { 0 }, rng);
                }
            }
            foot(r * 1.2, r * 0.95, true, r * 0.66)
        }
        14 => {
            let lens = |m: &mut Model, o: V3, nn: V3, q: f64, t: f64| {
                let a = unit(cross(nn, if mag(nn.z) > 0.9 { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) }));
                let b = cross(nn, a);
                for s in [1.0, -1.0] {
                    face(m, &Cx { cap: 330.0, hole: 0, ..*c }, k, true, q, TAU * q * 0.7, 5, &|p| p.z > -0.6, &|u, v| {
                        let e = q * (1.0 - u);
                        let g = v * TAU * s;
                        let d = t * (0.1 + 0.9 * (1.0 - (1.0 - u) * (1.0 - u))) * s;
                        add(o, add(mul(nn, d), add(mul(a, e * cos(g)), mul(b, e * sin(g)))))
                    });
                }
                m.el(Kind::Roof, "disc edge");
                for i in 0..48 {
                    let p = |i: usize, s: f64| {
                        let g = i as f64 / 48.0 * TAU;
                        add(o, add(mul(nn, t * 0.1 * s), add(mul(a, q * cos(g)), mul(b, q * sin(g)))))
                    };
                    if p(i, 0.0).z > -0.6 {
                        m.quad(c.mat, p(i, -1.0), p(i + 1, -1.0), p(i + 1, 1.0), p(i, 1.0));
                    }
                }
            };
            // Halls under the discs follow a loose ring.
            let n = 13;
            let arc = |t: f64| p3(r * 0.74 * cos(PI * (0.98 + 1.32 * t)), r * 0.6 * sin(PI * (0.98 + 1.32 * t)) + r * 0.12, 0.0);
            for i in 0..n {
                let o = arc(i as f64 / (n - 1) as f64);
                let q = r * rng.range(0.13, 0.2);
                m.el(Kind::CurtainWall, "gallery glass");
                m.lathe(Mat::Glazing, o.x, o.y, &[(q, 0.0), (q, h * 0.46), (0.0, h * 0.46)], 28, 0.0, TAU, 2);
                for j in 0..14 {
                    let a = j as f64 / 14.0 * TAU;
                    m.bar(c.metal, p3(o.x + q * cos(a), o.y + q * sin(a), 0.0), p3(o.x + q * cos(a), o.y + q * sin(a), h * 0.46), 0.2, 0.2);
                }
            }
            for i in 0..34 {
                let t = (i as f64 + 0.5) / 34.0;
                let o = arc(t);
                let q = r * rng.range(0.12, 0.26);
                let flat = i % 3 == 0;
                let tilt = if flat { rng.range(0.03, 0.22) } else { rng.range(0.5, 1.45) };
                let a = rng.range(0.0, TAU);
                let nn = p3(sin(tilt) * cos(a), sin(tilt) * sin(a), cos(tilt));
                let z = if flat { h * rng.range(0.42, 0.78) } else { min(q * sin(tilt) * 0.86, h - q * sin(tilt)) + if i % 3 == 1 { h * 0.16 } else { 0.0 } };
                let e = r * 0.12;
                lens(m, p3(o.x + rng.range(-e, e), o.y + rng.range(-e, e), max(z, q * 0.12)), nn, q, q * 0.075);
            }
            foot(r * 1.05, r * 0.95, true, r * 0.74)
        }
        15 => {
            let (a, b) = (r * 0.98, r * 0.86);
            let rim = |g: f64| h * (0.8 + 0.2 * cos(2.0 * g) * if c.k[0] > 0.3 { 1.0 } else { 0.35 });
            let wall = |u: f64, g: f64| {
                let e = 0.84 + 0.16 * sin(u * PI * 0.5);
                p3(a * e * cos(g), b * e * sin(g), rim(g) * u)
            };
            face(m, c, k, true, h, TAU * r * 0.9, 6, &whole, &|u, v| wall(u, v * TAU));
            // Over the shoulder and in towards the opening.
            face(m, &Cx { hole: 0, ..*c }, k, true, r * 0.42, TAU * r * 0.72, 5, &whole, &|u, v| {
                let g = v * TAU;
                let e = 1.0 - 0.44 * u;
                p3(a * e * cos(g), b * e * sin(g), rim(g) + h * 0.05 * sin(u * PI) - h * 0.07 * u)
            });
            m.el(Kind::Beam, "ring beam");
            let sp = Spine::path(96, &|t| p3(a * 0.56 * cos(t * TAU), b * 0.56 * sin(t * TAU), rim(t * TAU) - h * 0.07));
            sweep(m, c.mat, &sp, &|_| slab(-0.6, -1.6, 0.6, 0.6), 0);
            // Three tiers of seats around the pitch.
            for (r0, r1, z0, z1, mat) in [(0.42, 0.58, 1.2, h * 0.2, Mat::RedPaint), (0.6, 0.73, h * 0.27, h * 0.45, Mat::RedPaint), (0.72, 0.85, h * 0.5, h * 0.72, Mat::Whitewash)] {
                m.el(Kind::Stair, "seating");
                let n = if c.far { 4 } else { 14 };
                let mut g = Vec::new();
                for i in 0..n * 2 + 1 {
                    let (s, z) = ((i / 2 + i % 2) as f64 / n as f64, (i / 2) as f64 / n as f64);
                    let mut row = Vec::new();
                    for j in 0..73 {
                        let t = j as f64 / 72.0 * TAU;
                        let e = lerp(r0, r1, s);
                        row.push(p3(a * e * cos(t), b * e * sin(t), lerp(z0, z1, z)));
                    }
                    g.push(row);
                }
                m.grid(mat, &g, true, 0);
                m.el(Kind::Slab, "tier");
                let under = [(r0, z0), (r1, z1), (r1, z1 - 1.0), (r0, z0 - 1.0), (r0, z0)];
                let mut g = Vec::new();
                for (e, z) in under {
                    let mut row = Vec::new();
                    for j in 0..73 {
                        let t = j as f64 / 72.0 * TAU;
                        row.push(p3(a * e * cos(t), b * e * sin(t), z - 0.05));
                    }
                    g.push(row);
                }
                m.grid(Mat::Concrete, &g, true, 0);
            }
            m.el(Kind::Terrain, "running track");
            let oval = |e: f64| {
                let mut v = Vec::new();
                for j in 0..64 {
                    let t = j as f64 / 64.0 * TAU;
                    v.push(p2(a * e * boxy(cos(t), 0.4), b * e * boxy(sin(t), 0.4)));
                }
                v
            };
            m.prism(Mat::ClayTile, &oval(0.385), 0.0, 0.1);
            m.prism(Mat::Grass, &oval(0.29), 0.0, 0.16);
            foot(a * 1.04, b * 1.04, true, b * 0.86)
        }
        16 => {
            let q = r * 0.36;
            // One stands firm, and the other bends towards it.
            let still = Cx { hole: 0, ..*c };
            turned(m, &still, if GLASSY.contains(&k) { 2 } else { k }, r * 0.34, 0.0, 0.0, h * 0.94, &whole, &|t, a| q * (0.86 + 0.26 * t) * (1.0 + 0.015 * sin(t * 30.0 + a)));
            m.el(Kind::Window, "stepping windows");
            let n = max(4.0, h / 3.8) as usize;
            for f in 0..n {
                for i in 0..11 {
                    let a = PI * 0.62 + i as f64 / 11.0 * PI * 1.35;
                    let z = (f as f64 + 0.32) * h * 0.92 / n as f64 + 0.9 * sin(a * 3.0 + f as f64 * 0.4);
                    let e = q * (0.86 + 0.26 * z / (h * 0.94));
                    let o = |d: f64, s: f64, up: f64| p3(r * 0.34 + (e + d) * cos(a) - s * sin(a), (e + d) * sin(a) + s * cos(a), z + up);
                    for (d, s, t0, t1, mat) in [(0.28, 0.95, 0.0, 2.0, c.metal), (0.34, 0.75, 0.16, 1.84, Mat::Glazing)] {
                        m.hexa(mat, [o(-0.8, -s, t0), o(d, -s, t0), o(d, s, t0), o(-0.8, s, t0), o(-0.8, -s, t1), o(d, -s, t1), o(d, s, t1), o(-0.8, s, t1)]);
                    }
                }
            }
            let sway = |t: f64| r * 0.16 * sin(t * PI * 1.15);
            face(m, c, 7, true, h * 1.02, TAU * q * 0.9, 22, &whole, &|u, v| {
                let g = v * TAU + u * 1.3;
                let e = q * (1.02 - 0.42 * sin(min(1.0, u * 1.08) * PI) + 0.1 * u);
                p3(-r * 0.34 + sway(u) + e * cos(g), -r * 0.04 + e * sin(g), h * 0.9 * u)
            });
            m.el(Kind::Slab, "roof");
            m.drum(c.metal, -r * 0.34 + sway(1.0), -r * 0.04, q * 1.14, h * 0.9, h * 0.92, 40);
            m.el(Kind::Column, "legs of the dancer");
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU;
                m.limb(c.mat, p3(-r * 0.34 + q * 1.35 * cos(a), -r * 0.04 + q * 1.35 * sin(a), 0.0), p3(-r * 0.34 + q * 0.9 * cos(a), -r * 0.04 + q * 0.9 * sin(a), h * 0.14), 0.5, 0.34, 12);
            }
            // The street front behind them waves along.
            let back = Cx { hole: 5, ..*c };
            boxed(m, &back, if GLASSY.contains(&k) { 2 } else { k }, 0.0, r * 0.42, 0.0, r * 0.76, r * 0.24, h * 0.82, 0.0);
            // A nest of wire crowns the still one.
            m.el(Kind::Ornament, "wire crown");
            for i in 0..26 {
                let (a, b) = (i as f64 * 0.7, i as f64 * 0.7 + 1.9 + 0.4 * (i % 3) as f64);
                let e = q * 0.95;
                m.limb(c.metal, p3(r * 0.34 + e * cos(a), e * sin(a), h * 0.94 + (i % 5) as f64 * h * 0.02), p3(r * 0.34 + e * cos(b), e * sin(b), h * (0.96 + 0.02 * (i % 4) as f64)), 0.16, 0.16, 6);
            }
            foot(r * 0.86, r * 0.7, false, r * 0.42)
        }
        17 => {
            let n = 16;
            let at = |t: f64| -> (f64, f64) {
                // In to a waist, then out like open hands.
                let q = if t < 0.72 { let e = 1.0 - t / 0.72; 0.24 + 0.76 * e * root(e) } else { let e = (t - 0.72) / 0.28; 0.24 + 0.3 * e * e };
                (r * q, h * t)
            };
            for i in 0..n {
                let a = (i as f64 + 0.5) / n as f64 * TAU;
                m.el(Kind::Column, "curved rib");
                let mut line = Vec::new();
                for s in 0..25 {
                    let (q, z) = at(s as f64 / 24.0);
                    line.push(p3(q * cos(a), q * sin(a), z));
                }
                let sp = Spine::new(line.clone(), &|_| p3(cos(a), sin(a), 0.4));
                let w = r * 0.045;
                sweep(m, if [Mat::Titanium, Mat::Chrome, Mat::DarkMetal].contains(&c.mat) { Mat::Whitewash } else { c.mat }, &sp, &|t| {
                    let e = 0.3 + 0.9 * sin(limit(0.08 + t * 0.9, 0.0, 1.0) * PI);
                    vec![(-w * 0.5, -w * e), (w * 0.5, -w * e), (w * 0.12, w * e * 1.2), (-w * 0.12, w * e * 1.2)]
                }, 0);
            }
            face(m, &Cx { hole: 0, ..*c }, if k == 3 || k == 11 || !GLASSY.contains(&k) { 9 } else { k }, true, r * 0.9, TAU * r * 0.55, 14, &whole, &|u, v| {
                let (q, z) = at(u * 0.72);
                p3(q * 0.97 * cos(v * TAU), q * 0.97 * sin(v * TAU), z)
            });
            m.el(Kind::Roof, "crown ring");
            let (q, z) = at(0.72);
            m.lathe(c.metal, 0.0, 0.0, &[(q * 0.98, z), (q * 0.6, z + 0.8), (0.0, z + 1.0)], 48, 0.0, TAU, 1);
            m.el(Kind::Ornament, "finial");
            m.limb(c.metal, p3(0.0, 0.0, z), p3(0.0, 0.0, h * 1.12), 0.24, 0.1, 8);
            // Low bell tower and dish-shaped font beside it.
            m.el(Kind::Column, "bell frame");
            for x in [-1.0, 1.0] {
                m.limb(c.mat, p3(-r * 1.15 + x * r * 0.09, -r * 0.5, 0.0), p3(-r * 1.15 + x * r * 0.16, -r * 0.5, h * 0.55), 0.7, 0.45, 12);
            }
            m.bar(c.mat, p3(-r * 1.33, -r * 0.5, h * 0.55), p3(-r * 0.97, -r * 0.5, h * 0.55), 0.9, 0.8);
            for i in 0..4 {
                let x = -r * 1.25 + i as f64 * r * 0.066;
                m.lathe(Mat::Bronze, x, -r * 0.5, &[(r * 0.026, h * 0.44), (r * 0.014, h * 0.5), (0.0, h * 0.53)], 16, 0.0, TAU, 1);
            }
            foot(r * 1.08, r * 1.08, true, r * 0.96)
        }
        18 => {
            // A cube stood on one corner: nine balls and the tubes between.
            let q = min(r * 0.24, h * 0.1);
            let l = h - 2.0 * q;
            let e = l * 0.4714;
            let mut o = vec![p3(0.0, 0.0, q)];
            for i in 0..3 {
                let a = -PI / 2.0 + i as f64 / 3.0 * TAU;
                o.push(p3(e * cos(a), e * sin(a), q + l / 3.0));
            }
            for i in 0..3 {
                let a = PI / 2.0 + i as f64 / 3.0 * TAU;
                o.push(p3(e * cos(a), e * sin(a), q + l * 2.0 / 3.0));
            }
            o.push(p3(0.0, 0.0, q + l));
            o.push(p3(0.0, 0.0, q + l * 0.5));
            for i in 0..9 {
                ball(m, &Cx { cap: 900.0, ..*c }, k, o[i], q, -0.985, &whole);
                m.el(Kind::Window, "belt of windows");
                m.lathe(Mat::Glazing, o[i].x, o[i].y, &[(q * 0.995, o[i].z - q * 0.09), (q * 1.012, o[i].z - q * 0.08), (q * 1.012, o[i].z + q * 0.08), (q * 0.995, o[i].z + q * 0.09)], 48, 0.0, TAU, 2);
            }
            m.el(Kind::Bridge, "tube");
            let side = len(sub(o[0], o[1]));
            for i in 0..9 {
                for j in 0..i {
                    let d = len(sub(o[i], o[j]));
                    if mag(d - side) < side * 0.04 || i == 8 {
                        pipe(m, if c.mat == Mat::Whitewash { Mat::Whitewash } else { Mat::Titanium }, &vec![o[i], mix(o[i], o[j], 0.5), o[j]], &|_| q * 0.17, 14);
                    }
                }
            }
            m.el(Kind::Column, "leg");
            for i in 1..4 {
                let p = o[i];
                for s in [-0.12, 0.12] {
                    let a = angle(p.y, p.x) + s;
                    m.limb(c.mat, p3(e * 1.12 * cos(a), e * 1.12 * sin(a), 0.0), p3(p.x, p.y, p.z - q * 0.8), q * 0.09, q * 0.06, 12);
                }
            }
            m.el(Kind::Slab, "entrance ring");
            m.lathe(c.metal, 0.0, 0.0, &[(q * 1.7, 0.0), (q * 1.7, 4.2), (q * 1.9, 4.4), (q * 1.9, 4.9), (0.0, 5.2)], 48, 0.0, TAU, 2);
            foot(e * 1.3, e * 1.3, true, q * 1.6)
        }
        19 => {
            // Two towers lean in, and an elbow joins them high and low.
            let s = r * 0.27;
            let t = r * 0.62;
            let lean = r * 0.16;
            let at = |x: f64, y: f64, z: f64, w: f64, d: f64| corners(-x, y, z, w, d, 0.0);
            let top = h * 0.77;
            let slope = |mut p: [V3; 4], z0: f64| {
                for q in 0..4 {
                    p[q].z = z0 + (p[q].y - p[q].x) * 0.05 * h / r;
                }
                p
            };
            block(m, c, k, at(-t, -t, 0.0, s, s), at(-t + lean, -t + lean, top, s * 0.92, s * 0.92), &whole);
            block(m, c, k, at(t, t, 0.0, s, s), at(t - lean, t - lean, top, s * 0.92, s * 0.92), &whole);
            // The overhang turns a corner in the air, towards the street.
            let o = t - lean;
            let e = s * 0.92;
            block(m, c, k, at(0.0, -o, top - 0.0, o + e, e), slope(at(0.0, -o, 0.0, o + e, e), h * 0.95), &whole);
            block(m, c, k, at(o, 0.0, top - 0.0, e, o + e - 0.02), slope(at(o, 0.0, 0.0, e, o + e - 0.02), h * 0.95), &|p| p.y > -o + e - 0.01);
            block(m, c, k, at(-t, 0.0, 0.0, s, t + s), at(-t, 0.0, h * 0.17, s * 0.97, t + s), &whole);
            block(m, c, k, at(0.0, t, 0.0, t + s, s), at(0.0, t, h * 0.14, t + s, s * 0.97), &whole);
            foot(t + s, t + s, false, t + s)
        }
        20 => {
            let q = h * 0.5;
            let d = min(r * 0.3, h * 0.16);
            let hole = q * (0.27 + 0.1 * c.k[0]);
            for s in [-1.0, 1.0] {
                face(m, c, k, true, q - hole, TAU * q * 0.7, 6, &whole, &|u, v| {
                    let e = lerp(q, hole, u);
                    let g = -s * v * TAU;
                    p3(e * cos(g) * s * s, s * d * (1.0 - 0.16 * mag(u - 0.4)), q + e * sin(g))
                });
            }
            face(m, &Cx { hole: 0, ..*c }, 12, true, d * 2.0, TAU * q, 3, &whole, &|u, v| {
                let g = v * TAU;
                p3(q * cos(g), lerp(d, -d, u) * 0.936, q + q * sin(g))
            });
            face(m, &Cx { hole: 0, ..*c }, 2, true, d * 2.0, TAU * hole, 3, &whole, &|u, v| {
                let g = v * TAU;
                p3(hole * cos(g), lerp(-d, d, u) * 0.904, q + hole * sin(g))
            });
            // It rests in a low building that holds the lobby.
            boxed(m, &Cx { hole: 0, ..*c }, 7, 0.0, 0.0, 0.0, q * 0.72, d * 1.9, h * 0.1, 0.0);
            foot(q * 0.8, d * 2.1, false, d * 1.9)
        }
        21 => {
            let q = min(h * 0.54, r * 0.86);
            let low = -(h - q) / q;
            let low = limit(low, -0.88, 0.0);
            ball(m, c, k, p3(0.0, 0.0, h - q), q, low, &whole);
            if GLASSY.contains(&k) {
                // Decks inside, joined by escalators.
                for i in 0..4 {
                    let z = h * (0.12 + 0.17 * i as f64);
                    let e = root(max(0.0, q * q - (z - h + q) * (z - h + q))) * [0.62, 0.5, 0.56, 0.36][i];
                    let x = q * 0.12 * [1.0, -1.0, 0.6, -0.5][i];
                    m.el(Kind::Slab, "deck");
                    m.drum(Mat::Whitewash, x, 0.0, e, z, z + 0.8, 40);
                    m.drum(Mat::Interior, x, e * 0.2, e * 0.4, z + 0.8, z + h * 0.08, 24);
                    m.el(Kind::Column, "deck column");
                    for s in 0..5 {
                        let a = s as f64 / 5.0 * TAU;
                        m.limb(Mat::Whitewash, p3(x + e * 0.7 * cos(a), e * 0.7 * sin(a), 0.0), p3(x + e * 0.7 * cos(a), e * 0.7 * sin(a), z), 0.5, 0.4, 10);
                    }
                }
            }
            let e = q * root(1.0 - low * low);
            m.el(Kind::Footing, "ring footing");
            m.tube(c.mat, 0.0, 0.0, e * 0.97, e * 1.06, 0.0, 1.4, 72, 0.0, TAU);
            foot(e * 1.12, e * 1.12, true, e)
        }
        22 => {
            // Each bar rests on the ends of bars below, at sixty degrees.
            let long = r * 0.33;
            let (w, tall) = (min(9.5, long * 0.26), min(h / 4.0, 21.0));
            let levels = max(2.0, (h / tall + 0.3).floor()) as usize;
            let step = long * 1.42;
            for f in 0..levels {
                for i in 0..4i64 {
                    for j in 0..4i64 {
                        if f >= 2 && noise(i as f64 * 3.0 + f as f64, j as f64 * 5.0, c.seed) > 0.64 {
                            continue;
                        }
                        let (x, y) = ((i as f64 - 1.5) * step + (j as f64 - 1.5) * step * 0.5, (j as f64 - 1.5) * step * 0.866);
                        let a = ((f + (i + 2 * j) as usize) % 3) as f64 * PI / 3.0;
                        let e = long * 0.5;
                        let (x, y) = (x + e * cos(a), y + e * sin(a));
                        boxed(m, &Cx { cap: 500.0, ..*c }, k, x, y, f as f64 * tall, long, w, tall - 0.8, a);
                        let z = (f + 1) as f64 * tall - 0.2;
                        m.el(Kind::Slab, "roof garden");
                        let g = corners(x, y, z, long * 0.95, w * 0.86, a);
                        m.quad(Mat::Grass, g[0], g[1], g[2], g[3]);
                        for _ in 0..if c.far { 2 } else { 12 } {
                            let (s, t) = (rng.range(-0.9, 0.9) * long, rng.range(-0.7, 0.7) * w);
                            bush(m, p3(x + s * cos(a) - t * sin(a), y + s * sin(a) + t * cos(a), z), rng.range(0.9, 2.0), rng);
                        }
                        // Ends without a bar below stand on a core.
                        if f > 0 {
                            m.el(Kind::Column, "core");
                            for s in [-0.72, 0.72] {
                                let g = corners(x + s * long * cos(a), y + s * long * sin(a), 0.0, 3.2, 3.2, a);
                                let p = [p2(g[0].x, g[0].y), p2(g[1].x, g[1].y), p2(g[2].x, g[2].y), p2(g[3].x, g[3].y)];
                                m.prism(Mat::Concrete, &p, 0.0, f as f64 * tall);
                            }
                        }
                    }
                }
            }
            foot(r * 1.4, r * 1.0, false, r * 0.7)
        }
        23 => {
            // Ribs run between two tips, and the lid opens over the globe.
            let (a, b, z) = (r * 0.98, r * 0.56, h);
            let n = 25;
            let on = |g: f64, t: f64, e: f64| {
                let x = lerp(-1.0, 1.0, t);
                let q = root(max(0.0, 1.0 - x * x));
                let q = q * (0.55 + 0.45 * q);
                p3(a * x * (1.0 + 0.0 * e), -b * e * q * cos(g), z * e * q * sin(g))
            };
            sheet(m, c, k, b * 2.0, a * 2.4, 0.7, &|u, v| on(lerp(PI * 0.36, PI, u), v, 1.0));
            m.el(Kind::Beam, "ribs");
            for i in 0..n {
                let t = (i as f64 + 1.0) / (n + 1) as f64;
                let mut line = Vec::new();
                for s in 0..15 {
                    line.push(on(PI * 0.36 * s as f64 / 14.0, t, 1.0));
                }
                pipe(m, c.mat, &line, &|e| 0.32 + 0.2 * sin(e * PI), 8);
            }
            for g in [0.02, 0.36] {
                let mut line = Vec::new();
                for s in 0..61 {
                    line.push(on(PI * g, s as f64 / 60.0, 1.0));
                }
                pipe(m, c.mat, &line, &|_| 0.55, 8);
            }
            m.el(Kind::CurtainWall, "lid glass");
            let mut g = Vec::new();
            for i in 0..11 {
                let mut row = Vec::new();
                for j in 0..41 {
                    row.push(on(PI * (0.02 + 0.34 * i as f64 / 10.0), j as f64 / 40.0, 0.965));
                }
                g.push(row);
            }
            m.grid(Mat::Glass, &g, false, 1);
            let q = min(z * 0.56, b * 0.7);
            m.el(Kind::Roof, "hall in the eye");
            m.dome(Mat::Whitewash, 0.0, 0.0, 0.0, q, 1.0, 48);
            foot(a * 1.04, b * 1.1, true, b * 0.98)
        }
        24 => {
            let e = 0.12 + 0.12 * c.k[0];
            let plan = |t: f64, g: f64| {
                let f = 1.0 + e * cos(3.0 * g + 5.0 * c.k[1]) + 0.07 * cos(5.0 * g + 4.0 * c.k[2]) + 0.05 * sin(t * PI * 2.0 + 2.0 * g);
                // The shoulders are as soft as the plan.
                let s = if t > 0.7 { let q = (t - 0.7) / 0.3; root(max(0.0, 1.0 - q * q)) * 0.45 + 0.55 } else { 0.97 + 0.03 * sin(t * PI) };
                r * 0.78 * f * s
            };
            let sh = face(m, c, k, true, h * 1.2, TAU * r * 0.8, 14, &whole, &|u, v| {
                let g = v * TAU;
                let q = plan(u, g);
                p3(q * cos(g), q * 0.72 * sin(g), h * (0.86 + 0.14 * cos(2.0 * g + 6.0 * c.k[3])) * u)
            });
            lid(m, c.mat, &sh, 0.0);
            m.el(Kind::Window, "street window");
            for i in 0..5 {
                let v = 0.62 + 0.06 * i as f64;
                strap(m, if c.lit { Mat::Lamp } else { Mat::Glazing }, &sh, 8, &|t| (0.09 + 0.02 * sin(t * PI), v + 0.045 * t), &|t| 3.0 * root(max(0.05, sin(t * PI))), 0.0, 0.5, &whole);
            }
            foot(r * 0.92, r * 0.7, true, r * 0.55)
        }
        25 => {
            let q = 1.9;
            for (n, (x, y, tall)) in [(-0.3, 0.05, 1.0), (0.32, -0.08, 0.84), (0.05, 0.42, 0.68)].iter().enumerate() {
                let (x, y, tall) = (x * r, y * r, tall * h);
                m.el(Kind::Elevator, "core");
                m.cube(Mat::Concrete, x - 3.0, y - 3.0, 0.0, x + 3.0, y + 3.0, tall);
                m.hexa(c.metal, [p3(x - 3.2, y - 3.2, tall), p3(x + 3.2, y - 3.2, tall), p3(x + 3.2, y + 3.2, tall), p3(x - 3.2, y + 3.2, tall), p3(x - 3.2, y - 3.2, tall + 1.0), p3(x + 3.2, y - 3.2, tall + 1.0), p3(x + 3.2, y + 3.2, tall + 7.0), p3(x - 3.2, y + 3.2, tall + 7.0)]);
                let floors = ((tall - 6.0) / 2.6) as usize;
                for f in 0..floors {
                    for i in 0..12 {
                        let (sd, along) = (i / 3, (i % 3) as f64 - 1.0);
                        let lift = 6.0 + (f as f64 + 0.5 * ((i + n) % 2) as f64) * 2.6;
                        let e = 3.05 + rng.range(0.0, 0.9);
                        let (dx, dy) = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][sd];
                        let (sx, sy) = (-dy, dx);
                        let at = |o: f64, s: f64| (x + dx * o + sx * (along * 2.75 + s), y + dy * o + sy * (along * 2.75 + s));
                        if lift + 2.4 > tall || i % 3 != 1 && noise(f as f64 * 2.7, i as f64 * 3.1 + n as f64, c.seed) > 0.8 {
                            continue;
                        }
                        let ((x0, y0), (x1, y1)) = (at(e, -1.22), at(e + 2.0 * q, 1.22));
                        m.el(Kind::Wall, "capsule");
                        m.tint = rng.range(-26.0, 18.0) as i8;
                        m.cube(c.mat, min(x0, x1), min(y0, y1), lift, max(x0, x1), max(y0, y1), lift + 2.4);
                        m.tint = 0;
                        m.cube(c.metal, x + dx * (e - 0.5) - 0.5, y + dy * (e - 0.5) - 0.5, lift + 0.7, x + dx * (e - 0.5) + 0.5, y + dy * (e - 0.5) + 0.5, lift + 1.7);
                        // One round window looks out of the end.
                        let o = at(e + 2.0 * q, 0.0);
                        let ring = |a: f64, w: f64, d: f64| p3(o.0 + dx * d + sx * w * cos(a), o.1 + dy * d + sy * w * cos(a), lift + 1.2 + w * sin(a));
                        m.el(Kind::Window, "porthole");
                        for s in 0..if c.far { 8 } else { 18 } {
                            let k_ = if c.far { 8.0 } else { 18.0 };
                            let (a, b) = (s as f64 / k_ * TAU, (s + 1) as f64 / k_ * TAU);
                            m.quad(c.metal, ring(a, 0.76, 0.02), ring(b, 0.76, 0.02), ring(b, 0.62, 0.1), ring(a, 0.62, 0.1));
                            m.tri(Mat::Glazing, ring(a, 0.0, 0.05), ring(a, 0.62, 0.05), ring(b, 0.62, 0.05));
                        }
                    }
                }
            }
            boxed(m, &Cx { hole: 0, ..*c }, 7, 0.0, r * 0.1, 0.0, r * 0.62, r * 0.55, 5.6, 0.0);
            foot(r * 0.7, r * 0.72, false, r * 0.45)
        }
        26 => {
            let n = 8;
            let wall = if GLASSY.contains(&k) || k == 6 { 8 } else { k };
            let e = |i: usize| -> (f64, f64, f64, f64) {
                let a = (i as f64 + 0.4) / n as f64 * TAU;
                (r * 0.72 * cos(a), r * 0.62 * sin(a), h * (0.72 + 0.28 * c.k[i % 6]), a * 0.25)
            };
            for i in 0..n {
                let (x, y, tall, _) = e(i);
                let q = r * (0.13 + 0.03 * c.k[(i + 3) % 6]);
                let one = Cx { hole: 0, cap: 1800.0, ..*c };
                boxed(m, &one, wall, x, y, 0.0, q, q * 0.8, tall, 0.0);
                // A square window grid, with colour in the reveals.
                m.el(Kind::Window, "window grid");
                let fl = (tall / 3.4) as usize;
                for (dx, dy, half) in [(0.0, -1.0, q), (0.0, 1.0, q), (1.0, 0.0, q * 0.8), (-1.0, 0.0, q * 0.8)] {
                    let nn = (half * 2.0 / 3.0) as usize;
                    for f in 0..if c.far { 0 } else { fl } {
                        for s in 0..nn {
                            let t = (s as f64 + 0.5) / nn as f64 * 2.0 - 1.0;
                            let (cx, cy) = (x + dx * q + mag(dy) * t * half, y + dy * q * 0.8 + mag(dx) * t * half);
                            let z = f as f64 * 3.4 + 0.75;
                            let paint = [Mat::RedPaint, Mat::Gold, Mat::SignBlue, Mat::Glazing, Mat::Glazing, Mat::Glazing][(noise(f as f64 * 3.0, s as f64 * 2.0 + i as f64, c.seed) * 5.99) as usize];
                            let paint = if (f * 7 + s * 5 + i) % 4 == 0 { paint } else { c.metal };
                            let (ax, ay) = (mag(dy) * 0.95 + mag(dx) * 0.05, mag(dx) * 0.95 + mag(dy) * 0.05);
                            m.cube(paint, cx - ax, cy - ay, z, cx + ax, cy + ay, z + 2.0);
                            let (gx, gy) = (cx + dx * 0.04, cy + dy * 0.04);
                            m.cube(Mat::Glazing, gx - ax * 0.86, gy - ay * 0.86, z + 0.16, gx + ax * 0.86, gy + ay * 0.86, z + 1.84);
                        }
                    }
                }
            }
            for i in 0..n {
                let ((x0, y0, t0, _), (x1, y1, t1, _)) = (e(i), e((i + 1) % n));
                if i == 6 {
                    continue;
                }
                let z = min(t0, t1) * (0.6 + 0.22 * c.k[i % 6]);
                let (p, q) = (p3(x0, y0, z), p3(x1, y1, z + 1.5));
                let sp = Spine::path(8, &|t| mix(p, q, t));
                m.el(Kind::Bridge, "sky street");
                sweep(m, c.mat, &sp, &|_| slab(-4.0, -0.7, 4.0, 0.0), 0);
                sweep(m, Mat::Glazing, &sp, &|_| slab(-3.7, 0.0, 3.7, 5.2), 0);
                sweep(m, c.mat, &sp, &|_| slab(-4.0, 5.2, 4.0, 5.8), 0);
                let l = sp.long();
                for s in 0..(l / 5.0) as usize {
                    let (a, b) = (s as f64 * 5.0, (s + 1) as f64 * 5.0);
                    for x in [-3.85, 3.85] {
                        m.bar(c.metal, sp.point(a, x, 0.0), sp.point(b, x, 5.2), 0.24, 0.24);
                        m.bar(c.metal, sp.point(a, x, 0.0), sp.point(a, x, 5.2), 0.24, 0.24);
                    }
                }
            }
            m.el(Kind::Roof, "cinema");
            boxed(m, &Cx { hole: 0, cap: 400.0, ..*c }, 7, r * 0.04, r * 0.04, 0.0, r * 0.2, r * 0.13, h * 0.17, 0.3);
            foot(r * 0.9, r * 0.8, false, r * 0.5)
        }
        28 => {
            let d = r * (0.62 + 0.3 * c.k[0]);
            boxed(m, &Cx { cap: 5200.0, ..*c }, k, 0.0, 0.0, 0.0, r * 0.94, d, h, 0.0);
            foot(r * 0.98, d + 2.0, false, d)
        }
        29 => {
            // The plan turns as it climbs, thin at the middle, wide at the top.
            let sh = face(m, c, k, true, h * 1.15, TAU * r * 0.7, 16, &whole, &|u, v| {
                let g = v * TAU;
                let w = 0.60 + 0.34 * (2.0 * u - 0.86) * (2.0 * u - 0.86);
                let four = 1.0 + 0.16 * cos(4.0 * (g - 0.5 - 0.9 * u)) * (0.4 + 0.6 * mag(2.0 * u - 1.0));
                let q = r * w * four;
                p3(q * cos(g) + r * 0.14 * sin(u * PI), q * 0.86 * sin(g) - r * 0.1 * u * u, h * u * (1.0 + 0.05 * cos(g - 1.0)))
            });
            lid(m, c.mat, &sh, 0.0);
            foot(r * 0.98, r * 0.9, true, r * 0.72)
        }
        30 => {
            // The wave starts behind the hall, climbs over it and ends in a tip.
            let line = |t: f64| p3(0.0, r * (0.72 - 1.55 * t), h * (0.03 + 0.97 * sin(min(1.0, t * 1.55) * PI * 0.5)) * (1.0 - 0.34 * smooth(limit((t - 0.62) / 0.38, 0.0, 1.0))));
            let top = |u: f64, v: f64, e: f64| {
                let s = 2.0 * u - 1.0;
                let w = r * (0.34 * (1.0 - v) + 0.03) * (1.0 + 0.5 * sin(v * PI));
                let p = line(v);
                p3(p.x + w * s, p.y, p.z - e - 0.35 * w * s * s)
            };
            let up = face(m, c, k, false, r * 0.8, r * 2.4, 10, &whole, &|u, v| top(u, v, 0.0));
            m.el(Kind::Vault, "wave");
            up.lining(m, c.mat, r * 0.035, 0, up.cols());
            hem(m, c.mat, &up, r * 0.035);
            // Two sails lean on the hall from the sides.
            for s in [-1.0, 1.0] {
                sheet(m, c, k, h * 0.9, r * 1.3, 0.6, &|u, v| {
                    let v = if s > 0.0 { 1.0 - v } else { v };
                    let g = lerp(-2.7, 0.35, v);
                    let q = r * (0.72 - 0.34 * u * u) * (1.0 - 0.1 * v);
                    p3(s * -q * cos(g + 1.1) * 0.95, q * sin(g + 1.1) * 0.8 + r * 0.08, h * 0.7 * u * sin(limit(v * 1.12, 0.0, 1.0) * PI) + 0.02)
                });
            }
            let hall = |g: f64, u: f64| { let q = r * 0.44 * root(max(0.0, 1.0 - u * u)); p3(q * cos(g), q * sin(g) + r * 0.05, h * 0.62 * u) };
            face(m, c, k, true, h * 0.9, r * 2.4, 12, &whole, &|u, v| hall(v * TAU, u * 0.999));
            foot(r * 0.9, r * 0.86, true, r * 0.5)
        }
        31 => {
            // One spine of glass. Ribs rise on both sides and run on as wings.
            let (a, b) = (r * 0.92, r * 0.36);
            let n = 34;
            for s in [-1.0, 1.0] {
                for i in 0..n {
                    let x = lerp(-0.96, 0.96, i as f64 / (n - 1) as f64);
                    let q = root(max(0.0, 1.0 - x * x));
                    let (y0, zt) = (-s * b * q, h * (0.26 + 0.34 * q));
                    let reach_ = r * (0.10 + 0.52 * q * q);
                    let mut line = Vec::new();
                    for t in 0..15 {
                        let e = t as f64 / 14.0;
                        if e < 0.5 {
                            let u = e * 2.0;
                            line.push(p3(a * x, y0 * (1.0 - 0.86 * u * u), zt * sin(u * PI * 0.5)));
                        } else {
                            let u = (e - 0.5) * 2.0;
                            line.push(p3(a * x * (1.0 + 0.06 * u), y0 * 0.14 + s * reach_ * u, zt + (h - zt) * u * (0.55 + 0.45 * u) * (0.45 + 0.55 * q)));
                        }
                    }
                    let sp = Spine::new(line, &|_| p3(1.0, 0.0, 0.05));
                    m.el(Kind::Beam, "wing rib");
                    let w = r * 0.011;
                    sweep(m, if c.mat == Mat::DarkMetal { Mat::DarkMetal } else { Mat::Whitewash }, &sp, &|t| { let e = w * (2.6 - 2.1 * t); vec![(-e, -w * 0.5), (e, -w * 0.5), (e, w * 0.5), (-e, w * 0.5)] }, 0);
                }
                m.el(Kind::CurtainWall, "glass between ribs");
                let mut g = Vec::new();
                for i in 0..13 {
                    let u = i as f64 / 12.0;
                    let mut row = Vec::new();
                    for j in 0..n {
                        let x = lerp(-0.96, 0.96, j as f64 / (n - 1) as f64);
                        let q = root(max(0.0, 1.0 - x * x));
                        row.push(p3(a * x, -s * b * q * (1.0 - 0.86 * u * u) * 0.985, h * (0.26 + 0.34 * q) * sin(u * PI * 0.5) * 0.99));
                    }
                    g.push(row);
                }
                m.grid(if c.lit { Mat::Lamp } else { Mat::Glazing }, &g, false, 1);
            }
            // The slot along the ridge opens to the sky.
            m.el(Kind::Roof, "skylight");
            let mut g = Vec::new();
            for s in [-1.0, 1.0] {
                let mut row = Vec::new();
                for j in 0..n {
                    let x = lerp(-0.96, 0.96, j as f64 / (n - 1) as f64);
                    let q = root(max(0.0, 1.0 - x * x));
                    row.push(p3(a * x, s * b * q * 0.14, h * (0.26 + 0.34 * q)));
                }
                g.push(row);
            }
            m.grid(Mat::Glazing, &g, false, 1);
            m.el(Kind::Slab, "kerb");
            let sp = Spine::path(72, &|t| p3(a * cos(t * TAU), b * 1.03 * sin(t * TAU), 0.0));
            sweep(m, Mat::Granite, &sp, &|_| slab(-0.7, 0.0, 0.7, 0.9), 0);
            foot(a * 1.04, r * 0.62, true, b)
        }
        _ => {
            // A tube that grows as it winds, like the shell of a nautilus.
            let turns = 1.75;
            let grow = |t: f64| 0.1 + 0.9 * t * t * (0.4 + 0.6 * t);
            let line = |t: f64| {
                let g = grow(t);
                let a = -3.35 - (1.0 - t) * turns * TAU;
                p3(r * 0.52 * g * cos(a), r * 0.52 * g * sin(a) + r * 0.08, h * (0.36 + 0.40 * (1.0 - t) * (1.0 - t)))
            };
            let mut pts = Vec::new();
            for i in 0..91 {
                pts.push(line(i as f64 / 90.0));
            }
            let sp = Spine::path(90, &line);
            let l = sp.long();
            let fat = |t: f64| (r * 0.4 * grow(t), h * (0.16 + 0.32 * grow(t)));
            let sh = face(m, c, k, true, l, r * 1.9, 60, &|p| p.z > -0.8, &|u, v| {
                let (a, b) = fat(u);
                let g = v * TAU;
                sp.point(u * l, -a * cos(g), max(b * sin(g) * 1.05, -h * 0.4))
            });
            // The mouth: rings of coloured glass set in the end of the tube.
            let n = sh.rows();
            let mut o = p3(0.0, 0.0, 0.0);
            for j in 0..sh.cols() {
                o = add(o, mul(sh.p[n][j], 1.0 / sh.cols() as f64));
            }
            m.el(Kind::Window, "coloured window");
            let paint = [Mat::SignBlue, Mat::Glazing, Mat::Gold, Mat::RedPaint, Mat::Glazing, Mat::GreenLight];
            for q in 0..5 {
                for j in 0..sh.cols() {
                    let (a, b) = (1.0 - q as f64 * 0.2, 1.0 - (q + 1) as f64 * 0.2);
                    let p = |j: usize, e: f64| mix(o, sh.p[n][j], e);
                    m.quad(paint[(noise(q as f64 * 3.1, j as f64 * 1.9, c.seed) * 5.99) as usize], p(j, b), p(j + 1, b), p(j + 1, a), p(j, a));
                }
            }
            let mut ring = Vec::new();
            for j in 0..sh.cols() + 1 {
                ring.push(sh.p[n][j]);
            }
            pipe(m, c.mat, &ring, &|_| 0.6, 8);
            foot(r * 0.98, r * 0.86, true, r * 0.72)
        }
    }
}

/// A closed plan of the footprint, pushed out by `g`.
fn plan(f: &Foot, g: f64) -> Vec<V2> {
    let (a, b) = (f.a + g, f.b + g);
    if !f.round {
        return vec![p2(-a, -b), p2(a, -b), p2(a, b), p2(-a, b)];
    }
    let mut v = Vec::new();
    for i in 0..64 {
        let t = i as f64 / 64.0 * TAU;
        v.push(p2(a * cos(t), b * sin(t)));
    }
    v
}

const LIFT: [f64; 6] = [0.12, 3.6, 3.2, 7.4, 6.2, 1.05];

/// What the mass stands on. Returns how far steps reach out to the front.
fn stand(m: &mut Model, c: &Cx, base: usize, f: &Foot, lit: usize) -> f64 {
    let z = LIFT[base];
    let stone = if c.mat == Mat::Limestone || c.mat == Mat::ClayTile { Mat::Limestone } else { Mat::Granite };
    let mut reach = f.b;
    match base {
        0 => {
            m.el(Kind::Slab, "threshold");
            m.prism(Mat::Paving, &plan(f, 1.5), -0.3, z);
            reach += 1.5;
        }
        1 | 5 => {
            let g = if base == 1 { 7.0 } else { 3.0 };
            m.el(Kind::Slab, "podium");
            m.prism(stone, &plan(f, g), -0.5, z - 0.12);
            m.prism(Mat::Paving, &plan(f, g - 0.25), z - 0.12, z);
            let n = (z / 0.15 + 0.5) as usize;
            let w = min(f.a * 0.7, 34.0);
            m.steps(stone, -w, w, -(f.b + g) + if f.round { 0.18 * f.b * w / f.a } else { 0.0 }, 0.0, z, 0.38, n);
            m.steps(stone, -f.a * 0.25, f.a * 0.25, -(f.b + g), 0.0, z, 0.38, n);
            for x in [-w - 0.5, w + 0.5] {
                m.cube(stone, x - 0.5, -(f.b + g) - n as f64 * 0.38, -0.3, x + 0.5, -(f.b + g) + g, z * 0.5);
            }
            reach += g + n as f64 * 0.38;
            if base == 5 {
                m.el(Kind::Slab, "channel of water");
                let (p, q) = (plan(f, g + 4.6), plan(f, g + 0.6));
                for i in 0..p.len() {
                    let e = (i + 1) % p.len();
                    m.quad(Mat::Water, p3(q[i].x, q[i].y, 0.1), p3(p[i].x, p[i].y, 0.1), p3(p[e].x, p[e].y, 0.1), p3(q[e].x, q[e].y, 0.1));
                }
            }
        }
        2 => {
            // A bank of grass that people may sit on, cut by one path.
            m.el(Kind::Terrain, "bank");
            let (lo, hi) = (plan(f, 16.0), plan(f, 3.0));
            for i in 0..lo.len() {
                let e = (i + 1) % lo.len();
                m.quad(Mat::Grass, p3(lo[i].x, lo[i].y, -0.1), p3(lo[e].x, lo[e].y, -0.1), p3(hi[e].x, hi[e].y, z), p3(hi[i].x, hi[i].y, z));
            }
            m.cap(Mat::Paving, &hi, z, true);
            let n = (z / 0.15 + 0.5) as usize;
            let w = min(f.a * 0.3, 12.0);
            m.steps(Mat::Paving, -w, w, -(f.b + 8.0), 0.0, z, 0.36, n);
            m.cube(Mat::Paving, -w, -(f.b + 8.0), 0.0, w, -(f.b), z + 0.02);
            reach += 17.0;
        }
        _ => {
            m.el(Kind::Slab, "raised floor");
            m.prism(c.mat, &plan(f, 0.4), z - 1.3, z);
            m.prism(Mat::Paving, &plan(f, 4.0), -0.3, 0.12);
            let p = plan(f, if base == 3 { -f.a * 0.12 } else { -f.a * 0.06 });
            let l: f64 = (0..p.len()).map(|i| dist2(p[i], p[(i + 1) % p.len()])).sum();
            let n = max(8.0, l / if base == 3 { 7.0 } else { 11.0 }) as usize;
            let at = |t: f64| -> V2 {
                let mut s = ((t % 1.0) + 1.0) % 1.0 * l;
                for i in 0..p.len() {
                    let q = p[(i + 1) % p.len()];
                    let d = dist2(p[i], q);
                    if s <= d {
                        return p2(lerp(p[i].x, q.x, s / d), lerp(p[i].y, q.y, s / d));
                    }
                    s -= d;
                }
                p[0]
            };
            if base == 3 {
                glass(m, c, n * 3, &|t| { let q = at(t); p3(q.x, q.y, 0.1) }, &|t| { let q = at(t); p3(q.x, q.y, z - 1.3) });
            }
            m.el(Kind::Column, "columns");
            for i in 0..n {
                let (a, b, d) = (at((i as f64 + 0.5) / n as f64), at(i as f64 / n as f64), at((i + 1) as f64 / n as f64));
                let k = if base == 3 { 0.9 } else { 1.0 };
                if base == 4 {
                    for e in [b, d] {
                        m.limb(c.mat, p3(a.x, a.y, 0.0), p3(e.x, e.y, z - 1.2), 0.36, 0.46, 10);
                    }
                } else {
                    m.limb(Mat::Concrete, p3(a.x * k, a.y * k, 0.0), p3(a.x * k, a.y * k, z - 1.2), 0.42, 0.42, 14);
                }
            }
            if base == 4 {
                m.el(Kind::Elevator, "core");
                for x in [-0.4, 0.4] {
                    m.cube(Mat::Concrete, f.a * x - 3.5, -3.0, 0.0, f.a * x + 3.5, 3.0, z - 1.2);
                }
            }
            reach += 4.0;
        }
    }
    if lit == 1 || lit == 3 {
        let p = plan(f, if base == 1 { 7.03 } else if base == 5 { 3.03 } else { 1.0 });
        m.el(Kind::Furniture, if lit == 1 { "line of light" } else { "ground lamp" });
        let zz = if base == 1 || base == 5 { z - 0.4 } else { 0.2 };
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            if lit == 1 {
                m.bar(Mat::Lamp, p3(a.x, a.y, zz), p3(b.x, b.y, zz), 0.12, 0.16);
            } else {
                let n = max(1.0, dist2(a, b) / 7.0) as usize;
                for q in 0..n {
                    let t = (q as f64 + 0.5) / n as f64;
                    m.drum(Mat::Lamp, lerp(a.x, b.x, t) * 1.02, lerp(a.y, b.y, t) * 1.02, 0.24, 0.0, z * if base == 0 { 1.0 } else { 0.0 } + 0.2, 10);
                }
            }
        }
    }
    reach
}

/// Glass doors in a frame that reaches out of the wall, under a thin roof.
fn doors(m: &mut Model, c: &Cx, y: f64, z: f64) {
    let w = limit(c.r * 0.12, 2.6, 6.4);
    let (d, t) = (w * 0.5, limit(c.h * 0.16, 2.9, 4.0));
    let n = (w * 1.25 + 0.5) as usize;
    m.el(Kind::CurtainWall, "entrance");
    for x in [-w, w] {
        m.cube(Mat::Glazing, x - 0.06, -y - d, z, x + 0.06, -y + 4.0, z + t);
    }
    m.el(Kind::Door, "glass doors");
    for i in 0..n {
        let e = w / n as f64;
        let x = -w + (i as f64 + 0.5) * 2.0 * e;
        m.cube(Mat::Glazing, x - e + 0.07, -y - d, z + 0.05, x + e - 0.07, -y - d + 0.06, z + 2.6);
        m.cube(c.metal, x - e, -y - d - 0.03, z, x - e + 0.1, -y - d + 0.1, z + t);
        m.cube(Mat::Chrome, x + e - 0.26, -y - d - 0.1, z + 0.8, x + e - 0.2, -y - d - 0.04, z + 1.9);
    }
    m.cube(Mat::Glazing, -w, -y - d, z + 2.7, w, -y - d + 0.05, z + t);
    m.cube(c.metal, -w, -y - d - 0.04, z + 2.58, w, -y - d + 0.1, z + 2.72);
    let sort = c.seed % 3;
    if sort == 1 {
        // A half round hood.
        m.el(Kind::Vault, "entrance hood");
        let sp = Spine::path(2, &|e| p3(0.0, lerp(-y - d - 2.4, -y + 4.0, e), z));
        let arch = |q: f64| { let mut v = Vec::new(); for i in 0..25 { let a = i as f64 / 24.0 * PI; v.push(((w + q) * boxy(cos(a), 0.6), (t + 0.5 + q) * root(root(max(0.0, sin(a)))))); } v };
        sweep(m, c.mat, &sp, &|_| { let mut v = arch(0.45); let mut b = arch(0.05); b.reverse(); v.append(&mut b); v }, 0);
        return;
    }
    if sort == 2 {
        // A frame that leans out over the steps.
        m.el(Kind::Roof, "entrance portal");
        let (y0, y1) = (-y + 4.0, -y - d - 3.4);
        for s in [-1.0, 1.0] {
            let (a, b, e) = (s * w, s * (w + 1.0), 0.5 * s);
            let q = [p3(a, y1 + 1.6, z), p3(a + e, y1 + 1.6, z), p3(a + e, y0, z), p3(a, y0, z), p3(b, y1, z + t + 0.9), p3(b + e, y1, z + t + 0.9), p3(b + e, y0, z + t + 0.5), p3(b, y0, z + t + 0.5)];
            if s > 0.0 { m.hexa(c.mat, q); } else { m.hexa(c.mat, [q[1], q[0], q[3], q[2], q[5], q[4], q[7], q[6]]); }
        }
        let g = w + 1.5;
        m.hexa(c.mat, [p3(-g, y1, z + t + 0.4), p3(g, y1, z + t + 0.4), p3(g, y0, z + t), p3(-g, y0, z + t), p3(-g, y1, z + t + 0.95), p3(g, y1, z + t + 0.95), p3(g, y0, z + t + 0.5), p3(-g, y0, z + t + 0.5)]);
        return;
    }
    m.el(Kind::Roof, "entrance roof");
    m.cube(c.mat, -w - 1.2, -y - d - 2.6, z + t, w + 1.2, -y + 4.0, z + t + 0.35);
    m.cube(Mat::Lamp, -w, -y - d - 1.4, z + t - 0.04, w, -y - d - 1.2, z + t);
}

struct Lot {
    x: f64,
    south: f64,
    north: f64,
}

fn ring_of(m: &mut Model, mat: Mat, r: [f64; 4], w: f64, z0: f64, z1: f64) {
    m.cube(mat, r[0] - w, r[1] - w, z0, r[2] + w, r[1], z1);
    m.cube(mat, r[0] - w, r[3], z0, r[2] + w, r[3] + w, z1);
    m.cube(mat, r[0] - w, r[1], z0, r[0], r[3], z1);
    m.cube(mat, r[2], r[1], z0, r[2] + w, r[3], z1);
}

fn bench(m: &mut Model, x: f64, y: f64) {
    m.el(Kind::Furniture, "bench");
    m.cube(Mat::Concrete, x - 1.4, y - 0.25, 0.0, x - 1.1, y + 0.25, 0.4);
    m.cube(Mat::Concrete, x + 1.1, y - 0.25, 0.0, x + 1.4, y + 0.25, 0.4);
    m.cube(Mat::Oak, x - 1.6, y - 0.3, 0.4, x + 1.6, y + 0.3, 0.48);
}

fn place(m: &mut Model, c: &Cx, kind: usize, l: &Lot, reach: f64, rng: &mut Rng) {
    let (a, s, n) = (l.x, l.south, l.north);
    let far = 1500.0;
    let quay = kind == 0 || kind == 6;
    m.el(Kind::Terrain, "ground");
    let green = kind == 3;
    if quay {
        m.fact("Foot", "On the open sea".to_string());
        m.el(Kind::Terrain, "water");
        m.quad(Mat::Water, p3(-4400.0, -4400.0, -2.0), p3(4400.0, -4400.0, -2.0), p3(4400.0, 4400.0, -2.0), p3(-4400.0, 4400.0, -2.0));
        m.el(Kind::Terrain, "land");
        let west = if kind == 0 { a } else { far };
        m.cube(Mat::Granite, -west - 0.6, -s - 0.6, -4.0, west + 0.6, n + 0.6, -0.06);
        m.cube(Mat::Grass, -far, n + 0.6, -4.0, far, far, -0.06);
        if kind == 6 {
            m.quad(Mat::Grass, p3(-far, -s, -0.05), p3(-a, -s, -0.05), p3(-a, n, -0.05), p3(-far, n, -0.05));
            m.quad(Mat::Grass, p3(a, -s, -0.05), p3(far, -s, -0.05), p3(far, n, -0.05), p3(a, n, -0.05));
            m.cube(Mat::Grass, -far, -s - 900.0, -4.0, far, -s - 170.0, -0.3);
        }
        m.el(Kind::Railing, "quay rail");
        for y in [-s] {
            m.rail(Mat::DarkMetal, p2(-a, y), p2(a, y), 0.0, 1.1, 2.4);
        }
        m.el(Kind::Ornament, "sail boat");
        for _ in 0..if c.far { 0 } else { 14 } {
            let (x, y) = (rng.range(-a * 2.4, a * 2.4), -s - rng.range(24.0, 150.0));
            let t = rng.range(0.7, 1.4);
            m.hexa(Mat::Whitewash, [p3(x - 4.0 * t, y - 0.4, -2.1), p3(x + 4.0 * t, y - 0.1, -2.1), p3(x + 4.0 * t, y + 0.1, -2.1), p3(x - 4.0 * t, y + 0.4, -2.1), p3(x - 4.4 * t, y - 1.2 * t, -0.9), p3(x + 5.4 * t, y - 0.1, -0.7), p3(x + 5.4 * t, y + 0.1, -0.7), p3(x - 4.4 * t, y + 1.2 * t, -0.9)]);
            m.limb(Mat::Steel, p3(x + 0.6 * t, y, -0.9), p3(x + 0.6 * t, y, 11.0 * t), 0.08, 0.05, 6);
            m.tri(Mat::Linen, p3(x + 0.4 * t, y, 0.4), p3(x + 0.5 * t, y, 10.6 * t), p3(x - 4.0 * t, y + 0.5, 0.5));
            m.tri(Mat::Linen, p3(x + 0.8 * t, y, 9.4 * t), p3(x + 1.2 * t, y, 0.3), p3(x + 5.0 * t, y - 0.3, 0.2));
        }
    } else if kind == 5 {
        m.drum(Mat::Mudbrick, 0.0, 0.0, if c.far { max(a, s) } else { far }, -0.5, -0.02, 64);
    } else if !c.far {
        m.quad(Mat::Grass, p3(-400.0, -400.0, -0.03), p3(400.0, -400.0, -0.03), p3(400.0, 400.0, -0.03), p3(-400.0, 400.0, -0.03));
    }
    // The lot itself.
    m.el(Kind::Terrain, if green { "lawn" } else { "plaza" });
    let floor = if green { Mat::Grass } else if kind == 5 { Mat::Limestone } else { Mat::Paving };
    m.quad(floor, p3(-a, -s, 0.0), p3(a, -s, 0.0), p3(a, n, 0.0), p3(-a, n, 0.0));
    if !green {
        m.el(Kind::Road, "paving bands");
        let step = max(8.0, a / 9.0);
        let mut x = step;
        while x < a {
            for e in [-x, x] {
                m.cube(Mat::Granite, e - 0.3, -s, 0.0, e + 0.3, n, 0.012);
            }
            x += step;
        }
    }
    if kind == 1 {
        // Two sheets of water, with the way in between.
        let (y0, y1) = (-s + 5.0, -reach - 5.0);
        if y1 - y0 > 6.0 {
            for e in [-1.0, 1.0] {
                let (x0, x1) = (if e < 0.0 { -a * 0.88 } else { 7.0 }, if e < 0.0 { -7.0 } else { a * 0.88 });
                m.el(Kind::Terrain, "reflecting pool");
                m.cube(Mat::DarkMetal, x0, y0, 0.0, x1, y1, 0.03);
                m.quad(Mat::Water, p3(x0, y0, 0.14), p3(x1, y0, 0.14), p3(x1, y1, 0.14), p3(x0, y1, 0.14));
                ring_of(m, Mat::Granite, [x0, y0, x1, y1], 0.6, 0.0, 0.22);
            }
        }
    }
    if green || kind == 5 {
        let to = -s;
        m.el(Kind::Road, "path");
        for (x0, k) in [(0.0, 0.0), (-a * 0.75, 0.0), (a * 0.75, 0.0)] {
            let mut last: Option<(V3, V3)> = None;
            for i in 0..21 {
                let t = i as f64 / 20.0;
                let x = x0 * t * t + k * a * sin(t * PI);
                let (p, q) = (p3(x - 3.2, lerp(-reach, to, t), 0.03), p3(x + 3.2, lerp(-reach, to, t), 0.03));
                if let Some((b, d)) = last {
                    m.quad(if green { Mat::Paving } else { Mat::Granite }, p, q, d, b);
                }
                last = Some((p, q));
            }
        }
    }
    if kind == 4 && !c.far {
        // Streets on all sides, and plain blocks across them.
        for (y, e) in [(-s - 7.0, -1.0), (n + 7.0, 1.0)] {
            m.el(Kind::Road, "street");
            m.cube(Mat::Asphalt, -260.0, y - 5.0, -0.02, 260.0, y + 5.0, 0.0);
            m.cube(Mat::Paving, -260.0, y + e * 7.0 - 2.0, -0.02, 260.0, y + e * 7.0 + 2.0, 0.12);
            for i in 0..40 {
                let x = -254.0 + i as f64 * 13.0;
                m.quad(Mat::Whitewash, p3(x, y - 0.08, 0.008), p3(x + 5.0, y - 0.08, 0.008), p3(x + 5.0, y + 0.08, 0.008), p3(x, y + 0.08, 0.008));
                if rng.chance(0.3) {
                    let w = if rng.chance(0.5) { 1.0 } else { -1.0 };
                    city::traffic(m, p3(x, y - w * 2.4, 0.0), p2(w, 0.0), rng);
                }
            }
        }
        for x in [-a - 7.0, a + 7.0] {
            m.el(Kind::Road, "street");
            m.cube(Mat::Asphalt, x - 5.0, -s - 2.0, -0.02, x + 5.0, n + 2.0, 0.0);
        }
        let old = Cx { hole: 5, lit: false, cap: 160.0, far: true, mat: Mat::Limestone, metal: Mat::DarkMetal, ..*c };
        for i in 0..18 {
            let t = i as f64;
            let (x, y) = if i < 9 { ((t - 4.0) * 46.0, n + 38.0) } else if i < 13 { (-a - 36.0, -s + 20.0 + (t - 9.0) * 44.0) } else if i < 17 { (a + 36.0, -s + 20.0 + (t - 13.0) * 44.0) } else { (0.0, n + 90.0) };
            if y > n + 20.0 && i > 8 && i < 17 {
                continue;
            }
            let b = Cx { mat: [Mat::Limestone, Mat::Brick, Mat::Plaster, Mat::Concrete, Mat::Glazing][rng.below(5)], ..old };
            boxed(m, &b, if rng.chance(0.4) { 12 } else { 8 }, x, y, 0.0, 19.0, 17.0, rng.range(14.0, 42.0), 0.0);
        }
    }
    if c.far {
        return;
    }
    // Planting in rows on stone, and in clumps on grass.
    m.leaves = 900;
    let palms = kind == 5;
    if green {
        let mut n_ = 0;
        for _ in 0..900 {
            let (x, y) = (rng.range(-a * 1.9, a * 1.9), rng.range(-s * 1.2, n * 1.9));
            let clear = x < -a * 0.86 || x > a * 0.86 || y > n * 0.9 || y < -reach - 6.0 && (x > 16.0 || x < -16.0) && noise(x * 0.03, y * 0.03, c.seed) > 0.62;
            // Nothing stands between the camera and the front.
            if clear && n_ < 90 && !(y < 0.0 && x < 0.0 && x > -a * 1.5) {
                m.tree(x, y, 0.0, rng.range(6.0, 13.0), if rng.chance(0.2) { 1 } else { 0 }, rng);
                n_ += 1;
            }
        }
    } else {
        let step = 9.0;
        let n_ = ((n + s) / step) as usize;
        for i in 0..n_ {
            let y = -s + 4.0 + i as f64 * step;
            for x in [-a + 4.0, a - 4.0] {
                if x < 0.0 && y < -reach * 0.2 && kind != 2 {
                    continue;
                }
                m.el(Kind::Terrain, "tree pit");
                m.cube(Mat::Earth, x - 1.0, y - 1.0, 0.0, x + 1.0, y + 1.0, 0.03);
                m.tree(x, y, 0.0, rng.range(5.5, 8.0), if palms { 2 } else { 0 }, rng);
            }
        }
        if kind != 4 {
            for _ in 0..70 {
                let (x, y) = (rng.range(-a * 3.0, a * 3.0), n + rng.range(8.0, a * 1.6));
                m.tree(x, y, -0.05, rng.range(7.0, 13.0), if palms { 2 } else { 0 }, rng);
            }
        }
    }
    // A belt of woods closes the view.
    if kind != 4 {
        m.leaves = 160;
        for _ in 0..260 {
            let (t, q) = (rng.range(-0.35, PI + 0.35), a * rng.range(1.7, 4.6) + 40.0);
            let (x, y) = (q * cos(t), n * 0.6 + q * 0.8 * sin(t));
            if (kind != 0 || y > n + 6.0) && (kind != 6 || y > -s + 8.0) && noise(x * 0.012, y * 0.012, c.seed) > 0.42 {
                m.tree(x, y, -0.05, rng.range(8.0, 16.0), if palms { 2 } else if rng.chance(0.15) { 1 } else { 0 }, rng);
            }
        }
    }
    let n_ = max(2.0, a / 11.0) as usize;
    for i in 0..n_ {
        let x = 10.0 + i as f64 * 11.0;
        if x < a - 6.0 {
            for e in [-x, x] {
                site::lamp(m, p2(e, -s + 3.0), p2(0.0, 1.0), 5.2);
                bench(m, e + 4.0, -s + 2.6);
            }
        }
    }
}

fn extra(m: &mut Model, c: &Cx, kind: usize, f: &Foot, l: &Lot, reach: f64, rng: &mut Rng) {
    let (x, y) = (l.x * 0.6, -lerp(reach, l.south, 0.5));
    match kind {
        1 => {
            // A closed ribbon of polished steel that crosses itself.
            m.el(Kind::Ornament, "sculpture");
            m.cube(Mat::Granite, x - 3.0, y - 3.0, 0.0, x + 3.0, y + 3.0, 0.5);
            let q = 3.4;
            let sp = Spine::path(90, &|t| {
                let a = t * TAU;
                p3(x + q * (0.6 * sin(a) + 0.5 * sin(2.0 * a)), y + q * 0.5 * sin(3.0 * a), 0.5 + q * 1.15 + q * (0.62 * cos(a) - 0.5 * cos(2.0 * a)))
            });
            sweep(m, Mat::Chrome, &sp, &|_| round(0.46, 12), 1);
        }
        2 => {
            m.el(Kind::Stair, "coiled ramp");
            let sp = Spine::path(80, &|t| {
                let a = t * TAU * 1.7;
                p3(x + 9.0 * cos(a), y + 9.0 * sin(a), 0.1 + 7.0 * t)
            });
            sweep(m, Mat::RedPaint, &sp, &|_| slab(-1.5, -0.35, 1.5, 0.0), 0);
            for s in [-1.45, 1.45] {
                sweep(m, Mat::RedPaint, &sp, &|_| slab(s - 0.06, 0.0, s + 0.06, 1.1), 0);
            }
            m.drum(c.mat, x, y, 1.1, 0.0, 8.6, 24);
            for i in 1..9 {
                let p = sp.point(sp.long() * i as f64 / 9.0, 0.0, -0.3);
                m.limb(c.mat, p3(x, y, max(0.3, p.z - 1.6)), p, 0.22, 0.14, 8);
            }
            m.drum(Mat::RedPaint, x, y, 3.2, 6.9, 7.1, 32);
        }
        3 => {
            // The pavilion stands clear at the side and is reached under glass.
            let (px, py) = (l.x - 14.0, -f.b * 0.3);
            m.el(Kind::Bridge, "glass passage");
            let (x0, x1) = (f.a * 0.86, px - 7.0);
            if x1 > x0 + 1.0 {
                m.cube(Mat::Glazing, x0, py - 2.0, 0.1, x1, py + 2.0, 3.6);
                m.cube(c.mat, x0, py - 2.3, 3.6, x1, py + 2.3, 3.9);
                for i in 0..((x1 - x0) / 3.0) as usize + 1 {
                    let e = x0 + i as f64 * 3.0;
                    ring_x(m, c.metal, e, py - 2.05, py + 2.05, 0.0, 3.62);
                }
            }
            m.el(Kind::CurtainWall, "pavilion");
            m.lathe(Mat::Glazing, px, py, &[(7.6, 0.1), (7.6, 4.4)], 36, 0.0, TAU, 0);
            for i in 0..18 {
                let a = i as f64 / 18.0 * TAU;
                m.limb(c.metal, p3(px + 7.9 * cos(a), py + 7.9 * sin(a), 0.0), p3(px + 7.9 * cos(a), py + 7.9 * sin(a), 4.5), 0.09, 0.09, 8);
            }
            m.lathe(c.mat, px, py, &[(0.0, 4.4), (9.6, 4.4), (9.8, 4.7), (3.0, 5.3), (0.0, 5.3)], 48, 0.0, TAU, 2);
        }
        4 => {
            // One blade on thin legs, wide enough for a queue in the rain.
            let w = min(f.a * 0.5, 26.0);
            let (y0, y1) = (-reach - 1.0, -reach - 15.0);
            m.el(Kind::Roof, "great canopy");
            let mut g = Vec::new();
            for i in 0..9 {
                let t = i as f64 / 8.0;
                let mut row = Vec::new();
                for j in 0..17 {
                    let s = j as f64 / 8.0 - 1.0;
                    row.push(p3(s * w * (1.0 - 0.35 * t), lerp(y0, y1, t), 6.4 + 2.2 * t * t + 0.9 * s * s));
                }
                g.push(row);
            }
            m.grid(c.mat, &g, false, 1);
            for r in g.iter_mut() {
                for p in r.iter_mut() {
                    p.z -= 0.35;
                }
            }
            m.grid(Mat::Ceiling, &g, false, 1);
            m.el(Kind::Column, "canopy leg");
            for s in [-0.62, -0.22, 0.22, 0.62] {
                m.limb(Mat::Steel, p3(s * w, lerp(y0, y1, 0.42), 0.0), p3(s * w * 0.95, lerp(y0, y1, 0.42), 6.45 + 0.6 * s * s), 0.16, 0.12, 12);
            }
        }
        5 => {
            for i in 0..9 {
                let e = (i as f64 - 4.0) * 3.4 + x * 0.4;
                m.el(Kind::Ornament, "flag");
                m.limb(Mat::Steel, p3(e, -l.south + 8.0, 0.0), p3(e, -l.south + 8.0, 11.0), 0.09, 0.05, 8);
                let mut g = Vec::new();
                for t in 0..7 {
                    let q = t as f64 / 6.0;
                    let o = 0.28 * sin(q * 7.0 + i as f64) * q;
                    g.push(vec![p3(e + 2.4 * q, -l.south + 8.0 + o, 8.9), p3(e + 2.4 * q, -l.south + 8.0 + o, 10.7)]);
                }
                m.grid([Mat::SignBlue, Mat::Whitewash, Mat::RedPaint, Mat::Gold][i % 4], &g, false, 1);
            }
        }
        6 => {
            m.el(Kind::Terrain, "fountain");
            m.drum(Mat::Granite, x, y, 8.0, 0.0, 0.35, 48);
            m.drum(Mat::Water, x, y, 7.4, 0.35, 0.42, 48);
            for i in 0..19 {
                let (a, q) = (i as f64 * 2.4, 1.5 * root(i as f64));
                let t = rng.range(2.0, 4.6);
                m.lathe(Mat::Glass, x + q * cos(a), y + q * sin(a), &[(0.07, 0.4), (0.09, t * 0.7), (0.26, t), (0.1, t + 0.1), (0.0, t + 0.1)], 8, 0.0, TAU, 1);
            }
        }
        7 => {
            let t = max(30.0, c.h * 1.1);
            let (px, py) = (-l.x * 0.86, l.north * 0.4);
            m.el(Kind::Column, "leaning mast");
            m.limb(c.mat, p3(px, py, 0.0), p3(px + t * 0.28, py, t), t * 0.022, t * 0.006, 20);
            m.el(Kind::Footing, "mast foot");
            m.drum(Mat::Concrete, px, py, t * 0.04, 0.0, 0.9, 24);
            for i in 0..9 {
                let e = 0.35 + 0.07 * i as f64;
                cable(m, Mat::Steel, p3(px + t * 0.28 * e, py, t * e), p3(px - 5.0 - i as f64 * 1.3, py, 0.1), 0.05);
            }
            m.cube(Mat::Concrete, px - 17.0, py - 0.8, 0.0, px - 4.0, py + 0.8, 0.5);
        }
        8 => {
            for i in 0..14 {
                let (px, py) = (x - 14.0 + (i % 5) as f64 * 5.4 + rng.range(-0.6, 0.6), y - 5.0 + (i / 5) as f64 * 5.0);
                m.table(px, py, 0.0, 1.0, 1.0, 4);
                m.el(Kind::Furniture, "parasol");
                m.limb(Mat::Steel, p3(px, py, 0.7), p3(px, py, 2.7), 0.03, 0.03, 6);
                m.lathe(if i % 3 == 0 { Mat::RedPaint } else { Mat::Linen }, px, py, &[(1.6, 2.25), (0.0, 2.85)], 8, 0.0, TAU, 0);
            }
        }
        _ => {}
    }
}
fn ring_x(m: &mut Model, mat: Mat, x: f64, y0: f64, y1: f64, z0: f64, z1: f64) {
    m.cube(mat, x - 0.07, y0 - 0.07, z0, x + 0.07, y0 + 0.07, z1);
    m.cube(mat, x - 0.07, y1 - 0.07, z0, x + 0.07, y1 + 0.07, z1);
}

pub fn build(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    let (kind, coat, base, set, more, lit) = (p[0], p[1], p[4], p[5], p[6], p[7]);
    let seed = rng.next();
    let far = m.lod > 0;
    let mat = BODY[p[2]];
    let metal = match mat {
        Mat::DarkMetal | Mat::Bronze => Mat::Steel,
        Mat::Whitewash | Mat::Marble | Mat::Limestone => [Mat::Steel, Mat::DarkMetal][rng.below(2)],
        _ => Mat::DarkMetal,
    };
    let mut k = [0.0; 6];
    for x in k.iter_mut() {
        *x = rng.unit();
    }
    let c = Cx { r: wide * 0.5, h: high, mat, metal, hole: p[3], lit: lit == 2, clear: [21, 23].contains(&kind) && [4, 9].contains(&coat), seed, far, cap: if far { 240.0 } else { 6000.0 }, k };
    // Some masses are only themselves when they are tall enough.
    let slim = match kind {
        4 => 1.1,
        10 => 0.85,
        16 => 0.6,
        19 => 0.7,
        25 => 0.6,
        _ => 9.0,
    };
    let c = Cx { r: min(c.r, high * slim), ..c };
    m.place(0.0, 0.0, LIFT[base], 0.0);
    let f = mass(m, &c, kind, coat, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    let reach = stand(m, &c, base, &f, lit);
    if !far {
        doors(m, &c, if base > 2 && base < 5 { f.b * 0.86 } else { f.front }, if base > 2 && base < 5 { 0.12 } else { LIFT[base] });
    }
    let (wide_, deep_) = (max(f.a, c.r * 0.92), max(f.b, c.r * 0.4));
    let l = Lot { x: wide_ + max(18.0, f.a * 0.24), south: reach + max(22.0, f.b * 0.34), north: f.b + 20.0 };
    place(m, &c, set, &l, reach, rng);
    if !far {
        extra(m, &c, more, &f, &l, reach, rng);
    }
    m.close();
    m.lot = Some([-l.x, -l.south, l.x, l.north]);
    m.focus = Some([-wide_ * 0.9, -deep_ * 0.8, 0.0, wide_ * 0.9, deep_ * 0.8, high + LIFT[base]]);
    m.fact("Width", format!("{} m", (wide_ * 2.0) as i64));
    GRAMMAR.describe(m, &p);
    high + LIFT[base]
}
