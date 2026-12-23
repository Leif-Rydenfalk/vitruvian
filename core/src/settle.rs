//! Villages, walled towns and modern cities. Buildings here are drawn from
//! outside only, by the same code that draws them alone in full.

use crate::folk;
use crate::historic;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Region {
    English,
    Nordic,
    Mediterranean,
    Japanese,
    African,
    Trulli,
    Steppe,
    Water,
    Chinese,
}

struct Site {
    x: f64,
    y: f64,
    r: f64,
}

fn free(sites: &Vec<Site>, x: f64, y: f64, r: f64) -> bool {
    for s in sites.iter() {
        if dist2(p2(s.x, s.y), p2(x, y)) < s.r + r {
            return false;
        }
    }
    true
}

/// Gentle in the middle, and hills beyond.
fn height(x: f64, y: f64, seed: u64) -> f64 {
    let d = root(x * x + y * y);
    let near = noise(x / 60.0, y / 60.0, seed) * 2.4 - 1.2;
    let far = noise(x / 110.0, y / 110.0, seed + 9) * 46.0 + noise(x / 38.0, y / 38.0, seed + 5) * 7.0;
    near + far * smooth((d - 130.0) / 190.0)
}

fn terrain(m: &mut Model, half: f64, n: usize, mat: Mat, seed: u64) {
    m.el(Kind::Terrain, "land");
    let mut g = Vec::new();
    for i in 0..n + 1 {
        let y = lerp(-half, half, i as f64 / n as f64);
        let mut line = Vec::new();
        for j in 0..n + 1 {
            let x = lerp(-half, half, j as f64 / n as f64);
            line.push(p3(x, y, height(x, y, seed)));
        }
        g.push(line);
    }
    m.grid(mat, &g, false, 1);
}

/// A strip laid over the ground.
fn ribbon(m: &mut Model, kind: Kind, mat: Mat, path: &Vec<V2>, w: f64, seed: u64, up: f64) {
    m.el(kind, "lane");
    let mut g = Vec::new();
    let n = path.len();
    for i in 0..n {
        let a = path[if i == 0 { 0 } else { i - 1 }];
        let b = path[if i + 1 == n { i } else { i + 1 }];
        let l = along(a, b);
        let mut line = Vec::new();
        for k in 0..5 {
            let o = (k as f64 / 4.0 - 0.5) * w;
            let (x, y) = (path[i].x + l.dy * o, path[i].y - l.dx * o);
            line.push(p3(x, y, height(x, y, seed) + up));
        }
        g.push(line);
    }
    m.grid(mat, &g, false, 1);
}

fn patch(m: &mut Model, mat: Mat, cx: f64, cy: f64, w: f64, d: f64, turn: f64, seed: u64, up: f64) {
    let (c, s) = (cos(turn), sin(turn));
    let mut g = Vec::new();
    for i in 0..9 {
        let mut line = Vec::new();
        for j in 0..9 {
            let (u, v) = ((j as f64 / 8.0 - 0.5) * w, (i as f64 / 8.0 - 0.5) * d);
            let (x, y) = (cx + c * u - s * v, cy + s * u + c * v);
            line.push(p3(x, y, height(x, y, seed) + up));
        }
        g.push(line);
    }
    m.grid(mat, &g, false, 1);
}

fn dwelling(m: &mut Model, region: Region, rng: &mut Rng) {
    m.tint = rng.range(-90.0, 90.0) as i8;
    match region {
        Region::English => {
            let st = style(["cottage", "half-timbered", "cottage", "georgian", "half-timbered"][rng.below(5)]);
            let w = rng.range(8.6, 11.5);
            let d = rng.range(7.2, 8.6);
            let f = if st.name == "cottage" { 1 + rng.below(2) } else { 2 };
            house(m, &st, w, d, f, rng);
        }
        Region::Nordic => {
            let st = style("nordic");
            let mut st = st;
            if rng.chance(0.25) {
                st.wall = Mat::Plaster;
            }
            let w = rng.range(8.8, 12.0);
            house(m, &st, w, 7.6, 1 + rng.below(2), rng);
        }
        Region::Mediterranean => {
            let st = style(["mediterranean", "provencal", "mediterranean"][rng.below(3)]);
            let w = rng.range(8.8, 12.5);
            let f = 1 + rng.below(3);
            house(m, &st, w, 8.4, f, rng);
        }
        Region::Japanese => {
            folk::japanese_house(m);
        }
        Region::Chinese => {
            let w = rng.range(9.0, 13.0);
            house(m, &style("chinese"), w, 7.6, 1, rng);
        }
        Region::African => {
            let n = 2 + rng.below(3);
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let r = rng.range(2.1, 3.1);
                folk::round_house(m, 2, 5.2 * cos(a), 5.2 * sin(a), r, a + PI);
            }
            m.el(Kind::Railing, "thorn fence");
            for i in 0..44 {
                let a = 0.3 + i as f64 / 44.0 * (TAU - 0.6) - PI / 2.0;
                let (x, y) = (9.6 * cos(a), 9.6 * sin(a));
                m.bar(Mat::DarkTimber, p3(x, y, -0.3), p3(x + 0.1, y, 1.3), 0.1, 0.1);
                let b = a + (TAU - 0.6) / 44.0;
                m.bar(Mat::Timber, p3(x, y, 0.8), p3(9.6 * cos(b), 9.6 * sin(b), 0.9), 0.07, 0.07);
            }
        }
        Region::Trulli => {
            let n = 2 + rng.below(3);
            for i in 0..n {
                let r = rng.range(2.3, 3.2);
                folk::round_house(m, 1, (i % 2) as f64 * 4.6 - 2.3, (i / 2) as f64 * 4.6 - 1.0, r, -PI / 2.0);
            }
        }
        Region::Steppe => {
            let r = rng.range(2.6, 3.8);
            folk::round_house(m, 0, 0.0, 0.0, r, -PI / 2.0);
        }
        Region::Water => {
            folk::stilt_house(m, false);
        }
    }
    m.tint = 0;
}

pub fn village(m: &mut Model, region: Region, size: usize, seed: u64, rng: &mut Rng) -> f64 {
    m.lod = 1;
    let n = if size < 8 { 8 } else { size };
    let dry = region == Region::African || region == Region::Steppe;
    let wet = region == Region::Water;
    let land = if dry { Mat::Earth } else { Mat::Grass };
    terrain(m, 420.0, 90, if region == Region::Steppe { Mat::Grass } else { land }, seed);
    if wet {
        m.el(Kind::Terrain, "lagoon");
        m.drum(Mat::Water, 0.0, 0.0, 150.0, 0.5, 1.35, 64);
    }
    let mut sites: Vec<Site> = Vec::new();
    // A main lane that bends, and side lanes off it.
    let (p, q) = (rng.range(0.0, 6.0), rng.range(16.0, 30.0));
    let bend = |t: f64| q * sin(t / 62.0 + p) + 7.0 * sin(t / 23.0) - q * sin(p);
    let mut lanes: Vec<Vec<V2>> = Vec::new();
    let mut main = Vec::new();
    for i in 0..81 {
        let t = -240.0 + i as f64 * 6.0;
        main.push(p2(t, bend(t)));
    }
    lanes.push(main);
    for (t0, side) in [(-46.0, 1.0), (34.0, -1.0), (78.0, 1.0), (-92.0, -1.0)] {
        let mut v = Vec::new();
        let lean = rng.range(-0.35, 0.35);
        for i in 0..19 {
            let s = i as f64 * 6.0;
            v.push(p2(t0 + s * lean + 5.0 * sin(s / 26.0), bend(t0) + side * s));
        }
        lanes.push(v);
    }
    let spread = region == Region::Steppe || region == Region::African;
    if !spread && !wet {
        for (i, l) in lanes.iter().enumerate() {
            ribbon(m, Kind::Road, if region == Region::English || region == Region::Mediterranean { Mat::Paving } else { Mat::Earth }, l, if i == 0 { 5.6 } else { 3.8 }, seed, 0.14);
        }
    } else {
        ribbon(m, Kind::Road, Mat::Earth, &lanes[0], 3.0, seed, if wet { -5.0 } else { 0.12 });
    }
    // The landmark, on a green by the lane.
    let (gx, gy) = (-6.0, bend(-6.0) + 34.0);
    let gz = height(gx, gy, seed);
    m.place(gx, gy, gz, 0.0);
    match region {
        Region::English => {
            historic::church(m, Mat::Stone, Mat::Slate, 9.0, 22.0, true);
        }
        Region::Nordic => {
            folk::stave_church(m);
        }
        Region::Mediterranean => {
            historic::church(m, Mat::Whitewash, Mat::ClayTile, 9.0, 19.0, false);
        }
        Region::Japanese | Region::Chinese => {
            folk::pagoda(m, 5, region == Region::Japanese);
        }
        Region::Trulli => {
            historic::church(m, Mat::Whitewash, Mat::Slate, 8.0, 16.0, false);
        }
        Region::African => {
            m.tree(0.0, 0.0, 0.0, 17.0, 0, rng);
        }
        Region::Steppe => {
            folk::round_house(m, 0, 0.0, 0.0, 6.2, -PI / 2.0);
        }
        Region::Water => {
            m.place(gx, gy, 1.2, 0.0);
            folk::stilt_house(m, false);
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    sites.push(Site { x: gx, y: gy, r: 19.0 });
    if region == Region::English {
        m.el(Kind::Terrain, "pond");
        let (px, py) = (gx + 34.0, gy - 6.0);
        m.drum(Mat::Water, px, py, 7.0, height(px, py, seed) - 0.6, height(px, py, seed) + 0.32, 24);
        sites.push(Site { x: px, y: py, r: 8.0 });
    }
    let mut built = 0;
    let gap = if region == Region::African { 25.0 } else if region == Region::Water { 17.0 } else { 14.5 };
    let set = if region == Region::African { 15.0 } else { 11.5 };
    // Houses front the lanes, nearest the middle first.
    for ring in 0..14 {
        for (li, l) in lanes.iter().enumerate() {
            for end in [-1.0, 1.0] {
                for side in [-1.0, 1.0] {
                    if built >= n {
                        continue;
                    }
                    let along_l = (ring as f64 + 0.6) * gap + rng.range(-2.0, 2.0);
                    let idx = if li == 0 { 40.0 + end * along_l / 6.0 } else if end > 0.0 { along_l / 6.0 + 2.0 } else { -1.0 };
                    if idx < 0.0 || idx as usize + 1 >= l.len() {
                        continue;
                    }
                    let (a, b) = (l[idx as usize], l[idx as usize + 1]);
                    let ln = along(a, b);
                    let off = set + rng.range(-0.8, 2.4);
                    let c = ln.flat(0.0, side * off);
                    let r = if region == Region::African { 10.4 } else { 6.9 };
                    if !free(&sites, c.x, c.y, r) {
                        continue;
                    }
                    // The front is local -y, and has to look at the lane.
                    let face = p2(-ln.dy * side, ln.dx * side);
                    let ang = turn_to(face);
                    let z = if wet { 1.2 } else { height(c.x, c.y, seed) };
                    m.place(c.x, c.y, z, ang);
                    if !wet && region != Region::African && region != Region::Steppe {
                        m.el(Kind::Footing, "foundation");
                        m.cube(Mat::Stone, -5.2, -3.7, -1.6, 5.2, 3.7, 0.1);
                    }
                    dwelling(m, region, rng);
                    m.place(0.0, 0.0, 0.0, 0.0);
                    sites.push(Site { x: c.x, y: c.y, r });
                    built += 1;
                    if !dry && !wet && rng.chance(0.5) {
                        // A garden or an orchard behind the house.
                        let g = ln.flat(0.0, side * (off + 13.0));
                        if free(&sites, g.x, g.y, 5.5) {
                            m.el(Kind::Terrain, "garden");
                            patch(m, if rng.chance(0.5) { Mat::Crop } else { Mat::Earth }, g.x, g.y, 9.0, 8.0, ang, seed, 0.16);
                            sites.push(Site { x: g.x, y: g.y, r: 5.5 });
                        }
                    }
                }
            }
        }
    }
    m.fact("Dwellings", format!("{}", built));
    if !wet {
        // Strip fields beyond the houses.
        for i in 0..26 {
            let a = i as f64 / 26.0 * TAU + rng.range(-0.08, 0.08);
            let d = rng.range(150.0, 215.0);
            let (x, y) = (d * cos(a), d * sin(a) * 0.86);
            if y - bend(x) < 32.0 && y - bend(x) > -32.0 {
                continue;
            }
            let mats = if dry { [Mat::Crop, Mat::Earth, Mat::Grass] } else { [Mat::Crop, Mat::Grass, Mat::Earth] };
            if region == Region::Steppe {
                continue;
            }
            m.el(Kind::Terrain, "field");
            m.tint = rng.range(-70.0, 70.0) as i8;
            patch(m, mats[rng.below(3)], x, y, 34.0, 44.0, a, seed, 0.35);
            m.tint = 0;
        }
        if region == Region::English || region == Region::Nordic {
            for (x, side) in [(-118.0, 1.0), (126.0, -1.0), (150.0, 1.0)] {
                let y = bend(x) + side * 22.0;
                if free(&sites, x, y, 10.0) {
                    m.place(x, y, height(x, y, seed), if side > 0.0 { 0.0 } else { PI });
                    folk::barn(m, 9.0, 16.0);
                    m.place(0.0, 0.0, 0.0, 0.0);
                    sites.push(Site { x, y, r: 10.0 });
                }
            }
        }
        if region == Region::English {
            let (x, y) = (-150.0, bend(-150.0) - 62.0);
            m.place(x, y, height(x, y, seed), 0.5);
            folk::windmill(m);
            m.place(0.0, 0.0, 0.0, 0.0);
            sites.push(Site { x, y, r: 12.0 });
        }
    }
    let trees = if region == Region::Steppe { 16 } else if region == Region::African { 70 } else if wet { 60 } else { 230 };
    let mut done = 0;
    let mut tries = 0;
    while done < trees && tries < trees * 6 {
        tries += 1;
        let a = rng.range(0.0, TAU);
        let d = 24.0 + 330.0 * root(rng.unit());
        let (x, y) = (d * cos(a), d * sin(a));
        let mut road = false;
        for l in lanes.iter() {
            for q in l.iter() {
                if dist2(*q, p2(x, y)) < 6.5 {
                    road = true;
                }
            }
        }
        if road || !free(&sites, x, y, 2.6) || (wet && d < 165.0) {
            continue;
        }
        if d > 120.0 && d < 235.0 && rng.chance(0.75) {
            continue;
        }
        let sort = if region == Region::Nordic || (region == Region::Japanese && rng.chance(0.4)) { 1 } else { 0 };
        let h = rng.range(5.0, 12.0) * if region == Region::African { 0.8 } else { 1.0 };
        m.tree(x, y, height(x, y, seed) - 0.1, h, sort, rng);
        done += 1;
    }
    if wet {
        // Boardwalks tie the houses together.
        m.el(Kind::Road, "boardwalk");
        for l in lanes.iter() {
            for i in 0..l.len() - 1 {
                if dist2(l[i], p2(0.0, 0.0)) < 148.0 && dist2(l[i + 1], p2(0.0, 0.0)) < 148.0 {
                    m.bar(Mat::Timber, p3(l[i].x, l[i].y, 3.4), p3(l[i + 1].x, l[i + 1].y, 3.4), 2.4, 0.16);
                    m.bar(Mat::DarkTimber, p3(l[i].x, l[i].y, -1.0), p3(l[i].x, l[i].y, 3.4), 0.2, 0.2);
                }
            }
        }
    }
    46.0
}

/// The angle that turns local -y toward a direction, to a sixteenth of a
/// degree.
fn turn_to(d: V2) -> f64 {
    let (mut lo, mut best, mut step) = (0.0, -2.0, TAU / 16.0);
    let mut at = 0.0;
    for round in 0..5 {
        let n = if round == 0 { 16 } else { 9 };
        for i in 0..n {
            let a = lo + i as f64 * step;
            let dot = sin(a) * d.x - cos(a) * d.y;
            if dot > best {
                best = dot;
                at = a;
            }
        }
        lo = at - step;
        step /= 4.0;
    }
    at
}

/// A walled town with a market place, a church and a keep.
pub fn walled_town(m: &mut Model, rings: usize, rng: &mut Rng) -> f64 {
    m.lod = 1;
    let rings = if rings < 3 { 3 } else if rings > 7 { 7 } else { rings };
    let r = 40.0 + rings as f64 * 24.0;
    m.ground(r * 2.3, Mat::Grass);
    m.el(Kind::Road, "streets");
    m.drum(Mat::Paving, 0.0, 0.0, r, -0.4, 0.03, 64);
    // The wall, with towers and four gates.
    let n = 28;
    let at = |i: usize, q: f64| {
        let a = i as f64 / n as f64 * TAU;
        p2(q * cos(a), q * sin(a))
    };
    for i in 0..n {
        let (a, b) = (at(i, r + 5.0), at(i + 1, r + 5.0));
        let gate = i % 7 == 3;
        let l = dist2(a, b);
        let o = [Open { u: l / 2.0, w: 5.0, sill: 0.0, head: 6.4, top: Top::Pointed, fill: Fill::Void }];
        if gate {
            m.lod = 0;
        }
        m.wall(Kind::Wall, Mat::Stone, a, b, 0.0, 9.0, 2.0, if gate { &o } else { &[] });
        m.lod = 1;
        historic::merlons(m, Mat::Stone, a, b, 9.0, 1.0, 0.5);
        historic::round_tower(m, Mat::Stone, a.x, a.y, 3.4, if gate || i % 7 == 4 { 16.0 } else { 12.5 }, i % 2 == 0 || gate);
        if gate {
            let c = along(a, b);
            m.el(Kind::Road, "road out");
            m.block(Mat::Paving, &c, l / 2.0 - 3.0, l / 2.0 + 3.0, -8.0, r * 1.1, -0.1, 0.05);
        }
    }
    m.plan.clear();
    // Rings of narrow houses, with lanes between and radial streets.
    let mut count = 0;
    for k in 0..rings {
        for face in 0..2 {
            let q = 47.0 + k as f64 * 24.0 + face as f64 * 9.0;
            if q > r - 7.0 {
                continue;
            }
            let fit = (TAU * q / 9.9).floor() as usize;
            for i in 0..fit {
                let a = (i as f64 + 0.5) / fit as f64 * TAU;
                // Streets to the gates, and minor ones between.
                let g = a / TAU * 4.0 - 0.5;
                let near = (g - (g + 0.5).floor()) * TAU / 4.0 * q;
                let g2 = a / TAU * 8.0 - 0.0;
                let near2 = (g2 - (g2 + 0.5).floor()) * TAU / 8.0 * q;
                if (near < 8.0 && near > -8.0) || (near2 < 6.6 && near2 > -6.6) {
                    continue;
                }
                // The inner row looks in, and the outer row out.
                let ang = if face == 0 { a - PI / 2.0 } else { a + PI / 2.0 };
                m.place(q * cos(a), q * sin(a), 0.0, ang);
                m.tint = rng.range(-100.0, 100.0) as i8;
                let mut st = style(if rng.chance(0.8) { "half-timbered" } else { "provencal" });
                if rng.chance(0.3) {
                    st.cover = Cover::Gable(Mat::Slate, 1.3);
                }
                let f = 2 + rng.below(if k < 2 { 3 } else { 2 });
                house(m, &st, 8.8, 7.2, f, rng);
                m.tint = 0;
                count += 1;
            }
        }
    }
    m.place(0.0, 6.0, 0.0, 0.0);
    historic::church(m, Mat::Limestone, Mat::Slate, 14.0, 34.0, true);
    m.place(0.0, 0.0, 0.0, 0.0);
    for i in 0..14 {
        let a = PI + 0.25 + i as f64 / 14.0 * (PI - 0.5);
        let (x, y) = (rng.range(26.0, 33.0) * cos(a), rng.range(22.0, 32.0) * sin(a));
        m.el(Kind::Furniture, "market stall");
        for (dx, dy) in [(-1.2, -0.9), (1.2, -0.9), (1.2, 0.9), (-1.2, 0.9)] {
            m.cube(Mat::Timber, x + dx - 0.05, y + dy - 0.05, 0.0, x + dx + 0.05, y + dy + 0.05, 2.2);
        }
        let mat = [Mat::RedPaint, Mat::Fabric, Mat::Crop, Mat::GlazedTile][i % 4];
        m.quad(mat, p3(x - 1.5, y - 1.2, 2.0), p3(x + 1.5, y - 1.2, 2.0), p3(x + 1.5, y, 2.7), p3(x - 1.5, y, 2.7));
        m.quad(mat, p3(x - 1.5, y, 2.7), p3(x + 1.5, y, 2.7), p3(x + 1.5, y + 1.2, 2.0), p3(x - 1.5, y + 1.2, 2.0));
        m.cube(Mat::Timber, x - 1.2, y - 0.6, 0.8, x + 1.2, y + 0.6, 0.9);
    }
    for _ in 0..150 {
        let a = rng.range(0.0, TAU);
        let q = rng.range(r * 1.16, r * 2.2);
        let h = rng.range(6.0, 13.0);
        m.tree(q * cos(a), q * sin(a), 0.0, h, 0, rng);
    }
    m.fact("Houses", format!("{}", count));
    52.0
}

/// A grid of blocks under the 1916 height rule: tall in the middle, and
/// houses at the edge.
pub fn city(m: &mut Model, blocks: usize, rng: &mut Rng) -> f64 {
    m.lod = 1;
    let n = if blocks < 3 { 3 } else if blocks > 9 { 9 } else { blocks };
    let (bw, bd) = (96.0, 84.0);
    let (sx, sy) = (24.0, 20.0);
    let (tw, td) = (n as f64 * (bw + sx) + sx, n as f64 * (bd + sy) + sy);
    m.ground(max(tw, td) * 0.95, Mat::Grass);
    m.el(Kind::Road, "streets");
    m.cube(Mat::Asphalt, -tw / 2.0, -td / 2.0, -0.3, tw / 2.0, td / 2.0, 0.02);
    m.el(Kind::Road, "lane lines");
    for i in 0..n + 1 {
        let x = -tw / 2.0 + sx / 2.0 + i as f64 * (bw + sx);
        let y = -td / 2.0 + sy / 2.0 + i as f64 * (bd + sy);
        let k = (td / 9.0) as usize;
        for j in 0..k {
            let v = -td / 2.0 + (j as f64 + 0.5) * 9.0;
            m.cube(Mat::Whitewash, x - 0.1, v - 1.6, 0.02, x + 0.1, v + 1.6, 0.04);
        }
        let k = (tw / 9.0) as usize;
        for j in 0..k {
            let u = -tw / 2.0 + (j as f64 + 0.5) * 9.0;
            m.cube(Mat::Whitewash, u - 1.6, y - 0.1, 0.02, u + 1.6, y + 0.1, 0.04);
        }
    }
    let mid = (n as f64 - 1.0) / 2.0;
    let park = (rng.below(n), rng.below(n));
    let mut best = 0.0;
    let mut count = 0;
    for i in 0..n {
        for j in 0..n {
            let cx = (i as f64 - mid) * (bw + sx);
            let cy = (j as f64 - mid) * (bd + sy);
            m.place(cx, cy, 0.0, 0.0);
            m.tint = 0;
            m.el(Kind::Road, "pavement");
            m.cube(Mat::Paving, -bw / 2.0, -bd / 2.0, -0.1, bw / 2.0, bd / 2.0, 0.16);
            for k in 0..7 {
                let u = -bw / 2.0 + 6.0 + k as f64 * 14.0;
                for s in [-1.0, 1.0] {
                    let h = rng.range(5.0, 8.5);
                    m.tree(u, s * (bd / 2.0 - 1.8), 0.1, h, 0, rng);
                }
            }
            if (i, j) == park {
                m.el(Kind::Terrain, "park");
                m.cube(Mat::Grass, -bw / 2.0 + 5.0, -bd / 2.0 + 5.0, 0.0, bw / 2.0 - 5.0, bd / 2.0 - 5.0, 0.25);
                m.drum(Mat::Water, 9.0, 4.0, 13.0, 0.0, 0.3, 32);
                for _ in 0..46 {
                    let (x, y) = (rng.range(-40.0, 40.0), rng.range(-34.0, 34.0));
                    if dist2(p2(x, y), p2(9.0, 4.0)) > 16.0 {
                        let h = rng.range(7.0, 14.0);
                        m.tree(x, y, 0.2, h, 0, rng);
                    }
                }
                continue;
            }
            let (di, dj) = (i as f64 - mid, j as f64 - mid);
            let d = root(di * di + dj * dj) / (mid + 0.4);
            m.tint = rng.range(-80.0, 80.0) as i8;
            if d < 0.55 {
                let forms = [Form::Setback, Form::Box, Form::Twist, Form::Setback, Form::Taper, Form::Diagrid, Form::Setback, Form::Organic];
                let form = forms[(i * 3 + j * 5 + rng.below(3)) % 8];
                let f = (lerp(66.0, 26.0, d / 0.55) * rng.range(0.7, 1.15)) as usize;
                let f = if form == Form::Setback { min(f as f64, 46.0) as usize } else { f };
                let st = style("art-deco");
                best = max(best, tower(m, &st, form, f, 40.0, false, rng));
                count += 1;
            } else if d < 0.92 {
                for (x, y, a) in [(0.0, -28.0, 0.0), (0.0, 28.0, PI)] {
                    m.place(cx + x, cy + y, 0.1, a);
                    m.tint = rng.range(-90.0, 90.0) as i8;
                    let names = ["haussmann", "international", "brutalist", "industrial", "bauhaus", "art-deco", "victorian", "contemporary", "georgian"];
                    let mut st = style(names[rng.below(9)]);
                    if let Cover::Gable(_, _) = st.cover {
                        st.cover = Cover::Mansard;
                    }
                    let prog = [Program::Homes, Program::Offices, Program::Hotel][rng.below(3)];
                    let f = 5 + rng.below(6);
                    let w = rng.range(62.0, 78.0);
                    best = max(best, slab(m, &st, prog, w, f, rng));
                    count += 1;
                }
            } else {
                for k in 0..6 {
                    for s in [-1.0, 1.0] {
                        m.place(cx - bw / 2.0 + 10.0 + k as f64 * 15.2, cy + s * 27.0, 0.1, if s > 0.0 { PI } else { 0.0 });
                        m.tint = rng.range(-90.0, 90.0) as i8;
                        let st = style(["victorian", "georgian", "bauhaus", "colonial", "contemporary", "mediterranean"][rng.below(6)]);
                        house(m, &st, 10.6, 8.4, 2 + rng.below(2), rng);
                        count += 1;
                    }
                    let h = rng.range(5.0, 9.0);
                    m.place(cx, cy, 0.0, 0.0);
                    m.tree(-bw / 2.0 + 10.0 + k as f64 * 15.2, 0.0, 0.1, h, 0, rng);
                }
            }
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    m.tint = 0;
    m.fact("Buildings", format!("{}", count));
    best
}
