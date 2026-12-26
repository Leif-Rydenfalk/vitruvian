//! Castles, palaces, monasteries, mosques and temple compounds. A design is
//! one move from each of nine families: how it is laid out, the ground it
//! stands on, its main building, its towers, what crowns them, its gate, its
//! stone, its period and what fills the ward. Every part takes every other:
//! towers rise from the ground they find, walls step with it, and a road
//! climbs from the plain to the gate.

use crate::grammar::{Grammar, Move};
use crate::furnish::Look as Fit;
use crate::kit::*;
use crate::lodge::{self, Use};
use crate::math::*;
use crate::model::*;
use crate::shell::{pipe, slab, sweep, Spine};

const PLANS: &[Move] = &[
    ("concentric", "Two rings of walls", 1), ("hill-ward", "Ward that follows the hill", 1), ("ridge-castle", "Castle strung along a ridge", 1),
    ("four-square", "Four-square castle", 0), ("star-fort", "Star fort with bastions", 1), ("walled-town", "Walled town with its castle", 1),
    ("grand-chateau", "Symmetrical chateau", 1), ("river-gallery", "Palace with a gallery over the river", 1), ("court-palace", "Palace round courts", 0),
    ("garden-tomb", "Tomb in a four-part garden", 1), ("hypostyle", "Hall of columns with a court", 0), ("domed-precinct", "Domed precinct", 1),
    ("mount-abbey", "Abbey on a mount", 2), ("stone-bases", "Castle on stepped stone bases", 1), ("hill-palace", "Palace that covers a hillside", 2),
    ("chapel-cluster", "Cluster of chapels", 1),
];
const SITES: &[Move] = &[
    ("level-park", "Level park", 0), ("rock-crag", "Rock crag", 1), ("wet-moat", "Wet moat", 0), ("lake-isle", "Island in a lake", 1),
    ("stepped-hill", "Hill in stepped terraces", 0), ("sea-cliff", "Sea cliff", 1), ("river-bank", "River bank", 0), ("snow-peaks", "Spur below snow peaks", 1),
    ("dry-plain", "Mound on a dry plain", 0),
];
const MAINS: &[Move] = &[
    ("great-keep", "Great square keep", 0), ("drum-keep", "Drum keep", 0), ("hall-chapel", "Great hall and chapel", 0), ("gabled-palas", "Tall gabled palace", 1),
    ("iwan-tomb", "Domed hall with great iwans", 1), ("half-domes", "Great dome on half domes", 1), ("tenshu", "Tiered timber keep", 1),
    ("chateau-block", "Chateau with a lantern", 1), ("tent-spire", "Tent spire among chapels", 1), ("white-palace", "White and red palace", 1), ("minster", "Minster with a spire", 1), ("open-ward", "Low hall in an open ward", 0),
];
const TOWERS: &[Move] = &[
    ("round-towers", "Round towers", 0), ("square-towers", "Square towers", 0), ("d-towers", "D-shaped towers", 0), ("beaked-towers", "Beaked towers", 0),
    ("eight-sided", "Eight-sided towers", 0), ("bartizans", "Square towers with bartizans", 1), ("minarets", "Minarets", 1), ("belfries", "Belfry towers", 0),
];
const CROWNS: &[Move] = &[
    ("crenels", "Battlements with arrow slits", 0), ("machicolated", "Machicolations on corbels", 1), ("cone-roofs", "Tall cone roofs", 1), ("hoardings", "Timber hoardings", 0),
    ("onion-tops", "Onion domes", 1), ("swept-tiles", "Swept tile roofs", 1), ("steeples", "Steeples with pinnacles", 1), ("chhatris", "Pillared kiosks", 0),
    ("balustraded", "Balustraded terraces", 0),
];
const GATES: &[Move] = &[
    ("twin-gate", "Twin-tower gatehouse", 0), ("barbican", "Gatehouse with a barbican", 1), ("drawbridge", "Drawbridge", 0), ("iwan-gate", "Iwan portal", 1),
    ("tower-gate", "Gate tower", 0), ("timber-gate", "Timber hall over the gate", 0),
];
const STONES: &[Move] = &[
    ("grey-ashlar", "Grey stone and slate", 0), ("honey-ashlar", "Honey limestone and clay tile", 0), ("white-render", "White walls and slate", 0),
    ("red-masonry", "Red masonry", 0), ("white-marble", "White marble", 1), ("dark-granite", "Granite and slate", 0), ("ochre-earth", "Ochre walls and clay tile", 0),
    ("white-plaster", "White plaster and grey tile", 0), ("many-colours", "Red brick and coloured domes", 1), ("white-oxblood", "White and oxblood with gold", 1),
    ("black-boards", "Black boards and grey tile", 0), ("white-claytile", "White walls and clay tile", 0), ("pale-tufa", "Pale limestone and slate", 0),
];
const PERIODS: &[Move] = &[
    ("romanesque", "Romanesque", 0), ("gothic", "Gothic", 0), ("renaissance", "Renaissance", 0), ("baroque", "Baroque", 0), ("mughal", "Mughal", 0),
    ("moorish", "Moorish", 0), ("sengoku", "Sengoku", 0), ("byzantine", "Byzantine", 0), ("tibetan", "Tibetan", 0),
];
const WARDS: &[Move] = &[
    ("well-stables", "Well and stables", 0), ("court-gardens", "Clipped gardens", 0), ("ward-village", "Village in the ward", 0), ("water-channels", "Water channels", 0),
    ("ward-orchard", "Orchard", 0), ("bare-ward", "Paved ward", 0),
];
pub const GRAMMAR: Grammar = Grammar {
    id: "keep",
    name: "Castles and palaces",
    families: &[
        ("Layout", PLANS), ("Ground", SITES), ("Main building", MAINS), ("Towers", TOWERS), ("Crowns", CROWNS), ("Gate", GATES), ("Stone and colour", STONES),
        ("Period", PERIODS), ("Ward", WARDS),
    ],
};

/// What suits each layout, for the families that nobody has chosen: ground,
/// main building, towers, crowns, gate, stone, period and ward.
const TASTE: [[&[usize]; 8]; 16] = [
    [&[1, 8, 4], &[0, 1, 2], &[0, 1, 2], &[0, 1, 3], &[0, 1], &[0, 1, 6], &[0, 1], &[0, 5]],
    [&[1, 7, 5, 4], &[0, 1, 2, 3], &[0, 1, 2, 3, 5], &[0, 1, 2, 3], &[0, 1, 2, 4], &[0, 1, 11, 5], &[0, 1], &[0, 2, 4]],
    [&[1, 7, 5, 3], &[3, 2, 0, 10], &[0, 4, 5, 1], &[2, 1, 6, 0], &[0, 4, 2], &[0, 1, 2, 5, 11], &[0, 1, 2], &[5, 1]],
    [&[2, 3, 0], &[2, 0, 3, 7, 11], &[0, 4, 1], &[1, 0, 2], &[2, 0], &[0, 1, 5], &[1, 0], &[0, 1]],
    [&[2, 0], &[2, 7, 10, 0], &[1, 7, 0], &[8, 6, 0, 2], &[4, 2], &[3, 0, 1], &[2, 3], &[2, 4]],
    [&[4, 0, 8, 6], &[0, 2, 10, 3], &[0, 2, 1], &[2, 0, 1, 3], &[0, 1], &[0, 1, 6], &[0, 1], &[2, 2, 0]],
    [&[0, 2, 6], &[7, 3], &[0, 4], &[2, 8], &[4], &[12, 2, 1], &[2, 3], &[1, 3]],
    [&[6], &[7, 3], &[0, 4], &[2], &[4, 2], &[12, 2], &[2], &[1]],
    [&[1, 4, 8, 0], &[0, 4, 2, 7], &[1, 4], &[0, 8, 7], &[3, 4], &[6, 1, 3], &[5, 4], &[3, 1]],
    [&[0, 6, 4], &[4, 4, 5], &[6, 4], &[7, 4], &[3], &[4, 3, 4], &[4], &[3, 1]],
    [&[8, 0, 4], &[4, 5, 2], &[1, 6, 4], &[7, 0, 4], &[3, 4], &[6, 1, 3], &[5, 4, 7], &[4, 3]],
    [&[0, 8, 5], &[5, 4], &[6], &[2, 7, 4], &[3, 4], &[3, 1, 4, 6], &[7, 4], &[4, 3]],
    [&[5, 3, 1], &[10, 2], &[0, 2], &[2, 1, 0], &[0, 1], &[0, 5, 1], &[1, 0], &[2]],
    [&[2, 4, 1], &[6], &[1], &[5], &[5], &[7, 10, 7], &[6], &[4, 0]],
    [&[7, 1, 8], &[9], &[1, 0], &[8, 5], &[5, 4], &[9, 6], &[8], &[5, 2]],
    [&[0, 4, 2], &[8], &[7, 4, 1], &[4, 6], &[4, 3], &[8, 2, 1], &[7, 3], &[5, 4]],
];

/// The parts of a design that every piece of it needs.
struct Look {
    stone: Mat,
    trim: Mat,
    cover: Mat,
    metal: Mat,
    period: usize,
    tower: usize,
    crown: usize,
    gate: usize,
    ward: usize,
    near: bool,
    colours: bool,
}

fn look(p: &Vec<usize>, near: bool) -> Look {
    let (stone, trim, cover, metal) = match p[6] {
        0 => (Mat::Stone, Mat::Limestone, Mat::Slate, Mat::Bronze),
        1 => (Mat::Limestone, Mat::Limestone, Mat::ClayTile, Mat::Bronze),
        2 => (Mat::Whitewash, Mat::Limestone, Mat::Slate, Mat::Bronze),
        3 => (Mat::Brick, Mat::Limestone, Mat::ClayTile, Mat::Gold),
        4 => (Mat::Marble, Mat::Limestone, Mat::Marble, Mat::Gold),
        5 => (Mat::Granite, Mat::Stone, Mat::Slate, Mat::Bronze),
        6 => (Mat::Mudbrick, Mat::Plaster, Mat::ClayTile, Mat::Bronze),
        7 => (Mat::Whitewash, Mat::DarkTimber, Mat::Slate, Mat::Gold),
        8 => (Mat::Brick, Mat::Whitewash, Mat::GlazedTile, Mat::Gold),
        9 => (Mat::Whitewash, Mat::RedPaint, Mat::Gold, Mat::Gold),
        10 => (Mat::DarkTimber, Mat::Whitewash, Mat::Slate, Mat::Gold),
        12 => (Mat::Limestone, Mat::Limestone, Mat::Slate, Mat::Bronze),
        _ => (Mat::Whitewash, Mat::Limestone, Mat::ClayTile, Mat::Bronze),
    };
    Look { stone, trim, cover, metal, period: p[7], tower: p[3], crown: p[4], gate: p[5], ward: p[8], near, colours: p[6] == 8 }
}

// ---------------------------------------------------------------- the ground

/// The ground, as a height at every point. It is measured from the outline
/// of the walls, so cliffs, moats and terraces follow the plan.
struct Land {
    site: usize,
    base: f64,
    /// How far the outline is from the middle, all the way round.
    rho: Vec<f64>,
    /// How much higher the middle is, and how much higher the back.
    rise: f64,
    tilt: f64,
    deep: f64,
    road: Vec<V3>,
    seed: u64,
    /// Doors that may need steps down to the ground.
    steps: std::cell::RefCell<Vec<Steps>>,
}

impl Land {
    fn rim(&self, x: f64, y: f64) -> f64 {
        let n = self.rho.len();
        let a = angle(y, x) / TAU;
        let f = (if a < 0.0 { a + 1.0 } else { a }) * n as f64;
        let i = f as usize % n;
        lerp(self.rho[i], self.rho[(i + 1) % n], f - f.floor())
    }
    /// How far a point lies outside the walls.
    fn past(&self, x: f64, y: f64) -> f64 {
        root(x * x + y * y) - self.rim(x, y)
    }
    fn inner(&self, x: f64, y: f64) -> f64 {
        let r = root(x * x + y * y);
        let q = self.rim(x, y);
        let k = if r > q { q / r } else { 1.0 };
        let (x, y, r) = (x * k, y * k, r * k);
        let back = self.rim(0.0, 1.0);
        self.base + self.rise * smooth((1.0 - r / q) * 1.35) + self.tilt * smooth((y / back + 0.75) / 1.6)
    }
    fn wild(&self, x: f64, y: f64) -> f64 {
        let e = self.past(x, y);
        let top = self.inner(x, y);
        if e <= 1.5 {
            return top;
        }
        let e = e - 1.5;
        let w = self.deep;
        match self.site {
            1 | 5 | 7 => {
                let front = if self.site == 5 { smooth((0.35 - y / max(root(x * x + y * y), 1.0)) / 0.5) } else { 1.0 };
                let w = lerp(w * 2.4, w, front);
                let low = if self.site == 5 { lerp(0.0, -5.0, front) } else { 0.0 };
                let n = noise(x / 19.0, y / 19.0, self.seed) - 0.5;
                let f = noise(x / 6.0, y / 6.0, self.seed ^ 5) - 0.5;
                let t = limit(e / w + n * 0.16 * smooth(e / 6.0), 0.0, 1.0);
                // Ledges, where harder beds of rock stand out.
                let t = limit(t + 0.02 * sin(t * 34.0 + n * 9.0), 0.0, 1.0);
                let fall = (1.0 - t) * (1.0 - t) * (1.0 + 0.7 * t);
                let bulk = sin(PI * limit(e / w, 0.0, 1.0));
                let mut z = lerp(low, top, fall) + bulk * (top - low) * (n * 0.2 + f * 0.09);
                if self.site == 7 && y > -40.0 {
                    let s = limit((e - w * 0.8) / 190.0, 0.0, 1.0);
                    let lift = smooth(s * 2.6) * smooth((1.0 - s) * 3.0) * smooth((y + 40.0) / 110.0);
                    let r = noise(x / 62.0, y / 62.0, self.seed ^ 9);
                    let ridge = 1.0 - (if r > 0.5 { r - 0.5 } else { 0.5 - r }) * 2.0;
                    z += lift * (ridge * ridge * 105.0 + noise(x / 26.0, y / 26.0, self.seed ^ 2) * 34.0 + noise(x / 9.0, y / 9.0, self.seed ^ 3) * 15.0 + noise(x / 4.0, y / 4.0, self.seed ^ 4) * 5.0);
                }
                z
            }
            2 | 3 => {
                if self.site == 2 {
                    let a = smooth((e - 2.0) / 3.0);
                    let b = smooth((e - 2.0 - w) / 4.0);
                    return lerp(lerp(top, -3.2, a), 0.05, b);
                }
                // An island with a ragged shore, and hills behind the lake.
                let n = noise(x / 13.0, y / 13.0, self.seed) - 0.5;
                let f = noise(x / 4.0, y / 4.0, self.seed ^ 5) - 0.5;
                let a = smooth((e + n * 9.0 + f * 3.0) / 13.0);
                let b = smooth((e - w) / 9.0);
                let s = limit((e - w - 4.0) / 170.0, 0.0, 1.0);
                let lift = smooth(s * 1.9) * smooth((1.0 - s) * 2.6) * smooth((y + 10.0) / 120.0);
                let hill = noise(x / 80.0, y / 80.0, self.seed ^ 9) * 78.0 + noise(x / 27.0, y / 27.0, self.seed ^ 2) * 17.0 + noise(x / 8.0, y / 8.0, self.seed ^ 4) * 3.0;
                lerp(lerp(top, -3.2, a) + f * 1.6 * sin(PI * a), 0.4, b) + lift * hill
            }
            4 => {
                let n = 4.0;
                let t = e / (w / n);
                let k = t.floor();
                let done = min(1.0, (k + smooth((t - k - 0.94) / 0.06)) / n);
                top * (1.0 - done)
            }
            6 => {
                let bank = -y - self.rim(0.0, -1.0) - 7.0;
                let flat = lerp(top, 0.45, smooth(e / 22.0));
                if bank < 0.0 {
                    return flat;
                }
                lerp(lerp(flat, -3.5, smooth(bank / 4.0)), 0.4, smooth((bank - w) / 5.0))
            }
            _ => top * (1.0 - smooth(e / w)),
        }
    }
    fn at(&self, x: f64, y: f64) -> f64 {
        let z = self.wild(x, y);
        let mut best = 1.0e9;
        let mut level = z;
        for i in 1..self.road.len() {
            let (a, b) = (self.road[i - 1], self.road[i]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let t = limit(((x - a.x) * dx + (y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
            let (px, py) = (x - a.x - dx * t, y - a.y - dy * t);
            let d = px * px + py * py;
            if d < best {
                best = d;
                level = lerp(a.z, b.z, t);
            }
        }
        if best > 81.0 {
            return z;
        }
        lerp(level, z, smooth((root(best) - 3.6) / 5.0))
    }
    /// The floor of a building set here, and how far down its walls go.
    fn stand(&self, x: f64, y: f64, a: f64, hw: f64, hd: f64) -> (f64, f64) {
        let (mut hi, mut lo) = (-1.0e9, 1.0e9);
        for i in 0..5 {
            for j in 0..5 {
                let (u, v) = ((i as f64 / 2.0 - 1.0) * hw, (j as f64 / 2.0 - 1.0) * hd);
                let z = self.at(x + u * cos(a) - v * sin(a), y + u * sin(a) + v * cos(a));
                hi = max(hi, z);
                lo = min(lo, z);
            }
        }
        (if hi - lo > 3.0 { lo + (hi - lo) * 0.7 } else { hi }, lo - 1.2)
    }
    /// The same for a building with rooms: its floor clears the highest ground
    /// under it, so that the hill does not come up through the rooms.
    fn seat(&self, x: f64, y: f64, a: f64, hw: f64, hd: f64) -> (f64, f64) {
        let (mut hi, mut lo) = (-1.0e9, 1.0e9);
        for i in 0..13 {
            for j in 0..13 {
                let (u, v) = ((i as f64 / 6.0 - 1.0) * hw, (j as f64 / 6.0 - 1.0) * hd);
                let z = self.at(x + u * cos(a) - v * sin(a), y + u * sin(a) + v * cos(a));
                hi = max(hi, z);
                lo = min(lo, z);
            }
        }
        (hi + 0.12, lo - 1.2)
    }
}

fn land(site: usize, pts: &Vec<V2>, wide: f64, seed: u64, margin: f64) -> Land {
    let grown = grow(pts, margin);
    let n = 480;
    let mut rho = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        let (c, s) = (cos(a), sin(a));
        let mut r = 1.0;
        for j in 0..grown.len() {
            let (p, q) = (grown[j], grown[(j + 1) % grown.len()]);
            let (ex, ey) = (q.x - p.x, q.y - p.y);
            let det = ex * s - ey * c;
            if det < 1e-9 && det > -1e-9 {
                continue;
            }
            // The ray meets the side at `u` along it.
            let t = (ex * p.y - ey * p.x) / det;
            let u = (c * p.y - s * p.x) / det;
            if t > 0.0 && u > -1e-6 && u < 1.0 + 1e-6 {
                r = max(r, t);
            }
        }
        rho.push(r);
    }
    let (base, deep) = match site {
        1 => (limit(wide * 0.3, 16.0, 46.0), limit(wide * 0.26, 14.0, 40.0)),
        2 => (0.9, limit(wide * 0.14, 11.0, 22.0)),
        3 => (limit(wide * 0.05, 3.2, 7.0), limit(wide * 0.9, 80.0, 130.0)),
        4 => (limit(wide * 0.12, 8.0, 18.0), limit(wide * 0.3, 24.0, 46.0)),
        5 => (limit(wide * 0.24, 14.0, 38.0), limit(wide * 0.2, 12.0, 30.0)),
        6 => (2.2, 44.0),
        7 => (limit(wide * 0.36, 22.0, 60.0), limit(wide * 0.34, 20.0, 54.0)),
        8 => (6.0, 40.0),
        _ => (0.35, 26.0),
    };
    Land { site, base, rho, rise: 0.0, tilt: 0.0, deep, road: Vec::new(), seed, steps: std::cell::RefCell::new(Vec::new()) }
}

/// Lays a road from the gate down to the plain, no steeper than one in seven
/// where there is room for it, round the side of the hill.
fn road(l: &mut Land, gate: V2, out: V2, hand: f64) {
    let start = p2(gate.x + out.x * 9.0, gate.y + out.y * 9.0);
    let z = l.inner(start.x, start.y);
    let drop = z - 0.12;
    let mut at = vec![p3(gate.x - out.x * 2.0, gate.y - out.y * 2.0, l.inner(gate.x, gate.y)), p3(start.x, start.y, z - 0.1)];
    let sheer = l.site == 1 || l.site == 7 || l.site == 5;
    if !sheer || drop < 5.0 {
        for i in 1..16 {
            let k = i as f64 * 7.0;
            let q = p2(start.x + out.x * k, start.y + out.y * k);
            at.push(p3(q.x, q.y, z - drop * smooth(k / max(drop * 6.0, 24.0))));
        }
        l.road = at;
        return;
    }
    let mut a = angle(start.y, start.x);
    let need = drop * 7.0;
    let mut gone = 0.0;
    let mut last = start;
    for _ in 0..90 {
        let t = limit(gone / need, 0.0, 1.0);
        let r = l.rim(cos(a), sin(a)) + 8.0 + l.deep * 0.95 * t;
        a += hand * 6.0 / r;
        let q = p2(r * cos(a), r * sin(a));
        gone += dist2(last, q);
        last = q;
        at.push(p3(q.x, q.y, z - drop * limit(gone / need, 0.0, 1.0)));
        if gone > need + 26.0 {
            break;
        }
    }
    l.road = at;
}

fn wet(l: &Land) -> bool {
    l.site == 2 || l.site == 3 || l.site == 5 || l.site == 6
}

/// The mesh of the ground, its water, its road and its trees.
fn ground(m: &mut Model, k: &Look, l: &Land, reach: f64, rng: &mut Rng) {
    let sheer = l.site == 1 || l.site == 5 || l.site == 7;
    let n = if !k.near { 96 } else if sheer { 480 } else { 240 };
    let every = l.rho.len() / n;
    // Rings: shares of the way out to the walls, then metres past them.
    let mut rings: Vec<(f64, f64, f64)> = Vec::new();
    let inside = if l.rise > 0.0 || l.tilt > 0.0 { 16 } else { 5 };
    for i in 0..inside {
        rings.push((i as f64 / inside as f64, 0.0, 0.0));
    }
    let steps = if !k.near { 11 } else if sheer { 54 } else { 26 };
    let span = if l.site == 5 { l.deep * 2.4 } else if l.site == 6 { 26.0 } else { l.deep + 8.0 };
    if l.site == 4 {
        // Rings lie on the edges of the terraces, so that their walls are true.
        let w = l.deep / 4.0;
        rings.push((1.0, 0.1, 0.0));
        for i in 0..4 {
            for q in [0.3, 0.62, 0.94, 1.0] {
                rings.push((1.0, 1.5 + (i as f64 + q) * w, 0.0));
            }
        }
        rings.push((1.0, span + 0.1, 0.0));
    } else {
        for i in 0..steps + 1 {
            rings.push((1.0, i as f64 / steps as f64 * span + 0.1, 0.0));
        }
    }
    let more = if !k.near { 3 } else if l.site == 7 || l.site == 3 { 44 } else if l.site == 6 { 26 } else { 9 };
    for i in 1..more + 1 {
        let t = i as f64 / more as f64;
        rings.push((1.0, span + 0.1, if l.site == 7 || l.site == 6 || l.site == 3 { t } else { t * t }));
    }
    let mut most = 0.0;
    for v in l.rho.iter() {
        most = max(most, *v);
    }
    let mut g: Vec<Vec<V3>> = Vec::new();
    for q in rings.iter() {
        let mut row = Vec::new();
        for j in 0..n + 1 {
            if j == n {
                let first: V3 = row[0];
                row.push(first);
                continue;
            }
            let i = j * every;
            let a = i as f64 / l.rho.len() as f64 * TAU;
            let r = lerp(l.rho[i] * q.0 + q.1, reach, q.2);
            let (x, y) = (r * cos(a), r * sin(a));
            let z = l.at(x, y);
            if !sheer || q.1 < 1.6 || !k.near {
                row.push(p3(x, y, z));
                continue;
            }
            // Rock juts and recedes in beds, most where it is steep.
            let slope = l.wild(x * (1.0 - 0.8 / r), y * (1.0 - 0.8 / r)) - l.wild(x * (1.0 + 0.8 / r), y * (1.0 + 0.8 / r));
            let mut open = smooth(slope / 2.6) * smooth((q.1 - 1.5) / 4.0);
            for p in l.road.iter() {
                open *= smooth((dist2(p2(x, y), p2(p.x, p.y)) - 4.5) / 5.0);
            }
            let s = a * most;
            let jut = 4.6 * (noise(s / 9.0, z / 7.0, l.seed ^ 21) - 0.5) + 2.6 * (noise(s / 24.0, z / 1.7, l.seed ^ 22) - 0.5) + 1.5 * (noise(s / 2.6, z / 2.1, l.seed ^ 23) - 0.5);
            let e = r + jut * open;
            row.push(p3(e * cos(a), e * sin(a), z));
        }
        g.push(row);
    }
    let rows = g.len();
    let up = |i: usize, j: usize| -> V3 {
        let (a, b) = (g[if i > 0 { i - 1 } else { 0 }][j], g[if i + 1 < rows { i + 1 } else { i }][j]);
        let (c, d) = (g[i][if j > 0 { j - 1 } else { n - 1 }], g[i][if j < n { j + 1 } else { 1 }]);
        let v = cross(sub(b, a), sub(d, c));
        if i < 2 || len(v) < 1e-9 { p3(0.0, 0.0, 1.0) } else { unit(v) }
    };
    m.el(Kind::Terrain, "ground");
    let turf = if l.site == 8 { Mat::Earth } else { Mat::Grass };
    let rock = if l.site == 4 { if matches!(k.stone, Mat::Whitewash | Mat::DarkTimber | Mat::Marble) { Mat::Stone } else { k.stone } } else if l.site == 8 { Mat::Mudbrick } else { Mat::Granite };
    let ward = match k.ward {
        1 | 4 => turf,
        5 | 3 => Mat::Paving,
        _ => Mat::Earth,
    };
    let old = m.tint;
    for i in 0..rows - 1 {
        for j in 0..n {
            let (a, b, c, d) = (g[i][j], g[i + 1][j], g[i + 1][j + 1], g[i][j + 1]);
            let v = cross(sub(c, a), sub(d, b));
            if len(v) < 1e-9 {
                continue;
            }
            let v = unit(v);
            let mid = mul(add(a, c), 0.5);
            let bite = noise(mid.x / 5.0, mid.y / 5.0, l.seed ^ 77);
            let within = rings[i + 1].1 < 1.2 && rings[i + 1].2 == 0.0;
            let mat = if v.z < 0.66 + 0.22 * bite {
                rock
            } else if within {
                ward
            } else if l.site == 7 && mid.z > 62.0 + 26.0 * bite {
                Mat::Snow
            } else {
                turf
            };
            if mat == rock && !within {
                // Beds of rock differ in shade, and so does every face.
                let bed = noise(mid.x / 40.0, mid.z / 1.9, l.seed ^ 31) * 90.0;
                for t in [[a, b, c], [a, c, d]] {
                    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                    let flat = len(n) > 1e-9 && unit(n).z > 0.8 + 0.12 * bite && l.site != 4;
                    m.tint = if flat { 0 } else { (bite * 45.0 + bed * 0.75 - 118.0) as i8 };
                    m.tri(if flat { turf } else { rock }, t[0], t[1], t[2]);
                }
                m.tint = old;
            } else {
                let (na, nb, nc, nd) = (up(i, j), up(i + 1, j), up(i + 1, j + 1), up(i, j + 1));
                m.tri_n(mat, a, b, c, na, nb, nc);
                m.tri_n(mat, a, c, d, na, nc, nd);
            }
        }
    }
    m.tint = old;
    // Water.
    if wet(l) {
        m.el(Kind::Terrain, "water");
        let sea = if k.near { 2400.0 } else { reach };
        if l.site == 2 || l.site == 3 {
            let mut band = vec![Vec::new(), Vec::new()];
            for j in 0..n + 1 {
                let i = (j * every) % l.rho.len();
                let a = i as f64 / l.rho.len() as f64 * TAU;
                for (s, e) in [if l.site == 3 { -1.0 } else { 2.6 }, l.deep + 8.0].iter().enumerate() {
                    let r = l.rho[i] + e;
                    band[s].push(p3(r * cos(a), r * sin(a), if l.site == 3 { 0.03 } else { -0.55 }));
                }
            }
            for j in 0..n {
                m.quad(Mat::Water, band[0][j], band[1][j], band[1][j + 1], band[0][j + 1]);
            }
        } else if l.site == 5 {
            for j in 0..48 {
                let (a, b) = (-PI * 1.08 + j as f64 / 48.0 * PI * 1.16, -PI * 1.08 + (j + 1) as f64 / 48.0 * PI * 1.16);
                m.tri(Mat::Water, p3(0.0, 0.0, 0.02), p3(sea * cos(a), sea * sin(a), 0.02), p3(sea * cos(b), sea * sin(b), 0.02));
            }
        } else {
            let y = -l.rim(0.0, -1.0) - 9.0;
            m.quad(Mat::Water, p3(-sea, y - l.deep, 0.03), p3(sea, y - l.deep, 0.03), p3(sea, y, 0.03), p3(-sea, y, 0.03));
        }
    }
    if l.road.len() > 2 {
        m.el(Kind::Road, "road");
        let mut at = Vec::new();
        for p in l.road.iter() {
            if root(p.x * p.x + p.y * p.y) < reach {
                at.push(p3(p.x, p.y, p.z + 0.1));
            }
        }
        let last = at.len();
        let s = Spine::new(at.clone(), &|_| p3(0.0, 0.0, 1.0));
        sweep(m, Mat::Paving, &s, &|_| slab(-2.0, -0.6, 2.0, 0.0), 0);
        if l.site == 1 || l.site == 5 || l.site == 7 {
            for e in [-2.25, 2.25] {
                m.el(Kind::Wall, "road wall");
                let part = Spine::new(at[1..last].to_vec(), &|_| p3(0.0, 0.0, 1.0));
                sweep(m, k.stone, &part, &|_| slab(e - 0.22, -2.4, e + 0.22, 0.75), 0);
            }
        }
        // A bridge where the road meets water.
        if l.site == 2 || l.site == 3 || l.site == 6 {
            let (a, d) = (at[1], unit(sub(at[last - 1], at[1])));
            let long = if l.site == 3 { l.deep + 6.0 } else { l.deep + 6.0 };
            let z = l.base;
            let c = p2(a.x - d.x * 3.0, a.y - d.y * 3.0);
            let f = p2(c.x + d.x * long, c.y + d.y * long);
            if l.site != 6 || d.y < -0.7 {
                let w = along(c, f);
                m.el(Kind::Bridge, "bridge");
                m.block(Mat::Paving, &w, 0.0, w.l, -2.1, 2.1, z - 0.3, z + 0.16);
                let bays = max(2.0, (w.l / 7.0).floor()) as usize;
                for side in [-1.0, 1.0] {
                    let mut o = Vec::new();
                    for i in 0..bays {
                        o.push(void((i as f64 + 0.5) * w.l / bays as f64, w.l / bays as f64 - 1.5, 0.0, z + 2.1, Top::Round));
                    }
                    let (p, q) = (w.flat(0.0, side * 2.0), w.flat(w.l, side * 2.0));
                    m.wall(Kind::Bridge, k.stone, p, q, -2.6, z + 3.5, 0.5, &o);
                }
                for i in 1..bays {
                    m.block(k.stone, &w, i as f64 * w.l / bays as f64 - 0.7, i as f64 * w.l / bays as f64 + 0.7, -2.6, 2.6, -3.4, z - 0.9);
                }
            }
        }
    }
    if sheer && k.near {
        for _ in 0..170 {
            let (i, j) = (inside + 3 + rng.below(steps - 4), rng.below(n));
            let (p, q) = (g[i][j], g[i + 1][j]);
            let mut clear = 1.0e9;
            for v in l.road.iter() {
                clear = min(clear, dist2(p2(p.x, p.y), p2(v.x, v.y)));
            }
            if clear < 5.0 || p.z < 1.0 || p.z - q.z > 1.7 {
                continue;
            }
            let s = rng.range(0.6, 1.7);
            m.shrub([p.x - s, p.y - s, p.x + s, p.y + s], p.z - 0.4, s * 1.5, 0.9, None, rng);
        }
    }
    // Trees keep off the road, the water and the walls.
    let tall = matches!(l.site, 1 | 7);
    let few = if !k.near { 14 } else if l.site == 8 { 30 } else if tall { 640 } else { 170 };
    let edge = if k.near { min(reach, if l.site == 3 { 330.0 } else { 210.0 }) } else { reach - 5.0 };
    let was = m.leaves;
    m.leaves = if !k.near { 40 } else if tall { 210 } else { 240 };
    for _ in 0..few {
        let a = rng.range(0.0, TAU);
        let r = lerp(l.rim(cos(a), sin(a)) + 9.0, edge, if tall { rng.unit() } else { root(rng.unit()) });
        let (x, y) = (r * cos(a), r * sin(a));
        let z = l.at(x, y);
        let lean = max(l.at(x + 2.0, y) - z, l.at(x, y + 2.0) - z);
        let mut clear = 1.0e9;
        for p in l.road.iter() {
            clear = min(clear, dist2(p2(x, y), p2(p.x, p.y)));
        }
        // The view up to the front stays open.
        let front = -y > r * 0.8 && !tall;
        if clear < if tall { 5.0 } else { 9.0 } || lean > if tall { 4.2 } else { 1.9 } || z < 0.0 && wet(l) || z > 70.0 || front || l.past(x, y) < 8.0 {
            continue;
        }
        let sort = if l.site == 8 { 2 } else if tall && rng.chance(0.72) { 1 } else { 0 };
        let h = if sort == 1 { rng.range(11.0, 21.0) } else { rng.range(7.0, 14.0) };
        m.tree(x, y, z - lean * 0.3, h, sort, rng);
    }
    m.leaves = was;
}

// ------------------------------------------------------------------- rings

/// Offsets an anticlockwise outline outwards.
fn grow(p: &Vec<V2>, d: f64) -> Vec<V2> {
    let n = p.len();
    let mut v = Vec::new();
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let (q, r) = (along(a, b), along(b, c));
        let (nx, ny) = (q.dy + r.dy, -q.dx - r.dx);
        let k = d / max(1.0 + q.dx * r.dx + q.dy * r.dy, 0.35);
        v.push(p2(b.x + nx * k, b.y + ny * k));
    }
    v
}

/// The outline of a tower. Round ones have no corners listed.
struct Ring {
    x: f64,
    y: f64,
    r: f64,
    p: Vec<V2>,
}

fn ring(sort: usize, x: f64, y: f64, r: f64, out: f64) -> Ring {
    let mut p = Vec::new();
    let mut put = |a: f64, k: f64| p.push(p2(x + r * k * cos(out + a), y + r * k * sin(out + a)));
    match sort {
        1 | 5 | 7 => {
            for i in 0..4 {
                put(PI / 4.0 + i as f64 * PI / 2.0, 1.3);
            }
        }
        2 => {
            for i in 0..11 {
                put((i as f64 / 10.0 - 0.5) * PI, 1.0);
            }
            put(PI * 0.75, 1.35);
            put(-PI * 0.75, 1.35);
        }
        3 => {
            put(0.0, 1.5);
            for i in 0..12 {
                put((48.0 + 24.0 * i as f64) / 180.0 * PI, 1.0);
            }
        }
        4 | 6 => {
            for i in 0..8 {
                put((i as f64 + 0.5) * PI / 4.0, 1.06);
            }
        }
        _ => {}
    }
    Ring { x, y, r, p }
}
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<V2> {
    vec![p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)]
}
fn yard(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
    Ring { x: (x0 + x1) / 2.0, y: (y0 + y1) / 2.0, r: min(x1 - x0, y1 - y0) / 2.0, p: rect(x0, y0, x1, y1) }
}

impl Ring {
    fn round(&self) -> bool {
        self.p.is_empty()
    }
    fn edge(&self, g: f64) -> Vec<V2> {
        if !self.round() {
            return grow(&self.p, g);
        }
        let mut v = Vec::new();
        for i in 0..28 {
            let a = i as f64 / 28.0 * TAU;
            v.push(p2(self.x + (self.r + g) * cos(a), self.y + (self.r + g) * sin(a)));
        }
        v
    }
    /// The side that a direction meets, and how far along it.
    fn hit(&self, a: f64) -> (usize, f64) {
        let (c, s) = (cos(a), sin(a));
        let n = self.p.len();
        let mut best = (0, 0.5);
        let mut far = -1.0;
        for i in 0..n {
            let (p, q) = (self.p[i], self.p[(i + 1) % n]);
            let (px, py) = (p.x - self.x, p.y - self.y);
            let (ex, ey) = (q.x - p.x, q.y - p.y);
            let det = ex * s - ey * c;
            if det < 1e-9 && det > -1e-9 {
                continue;
            }
            let (t, u) = ((ex * py - ey * px) / det, (c * py - s * px) / det);
            if t > 0.0 && u >= -1e-6 && u <= 1.0 + 1e-6 && t > far {
                far = t;
                best = (i, u);
            }
        }
        best
    }
    /// The face seen in a direction: `u` runs along it from its middle.
    fn face(&self, a: f64, g: f64) -> Line {
        if self.round() {
            let (c, s) = (cos(a), sin(a));
            return Line { o: p2(self.x + (self.r + g) * c, self.y + (self.r + g) * s), dx: -s, dy: c, l: 1.0 };
        }
        let (i, u) = self.hit(a);
        let l = along(self.p[i], self.p[(i + 1) % self.p.len()]);
        Line { o: l.flat(u * l.l, g), dx: l.dx, dy: l.dy, l: 1.0 }
    }
    /// Rows of the outline: an offset, a share of the size, and a height.
    fn loft(&self, m: &mut Model, mat: Mat, rows: &[(f64, f64, f64)]) {
        let mut g = Vec::new();
        for q in rows.iter() {
            let mut row = Vec::new();
            for p in self.edge(q.0).iter() {
                row.push(p3(self.x + (p.x - self.x) * q.1, self.y + (p.y - self.y) * q.1, q.2));
            }
            row.push(row[0]);
            g.push(row);
        }
        m.grid(mat, &g, true, if self.round() { 2 } else { 0 });
    }
    /// A band of wall between two offsets, with gaps at angles, each so wide.
    fn band(&self, m: &mut Model, mat: Mat, g0: f64, g1: f64, z0: f64, z1: f64, gaps: &Vec<(f64, f64)>) {
        if z1 - z0 < 1e-4 {
            return;
        }
        if self.round() {
            let (r0, r1) = (self.r + g0, self.r + g1);
            if gaps.is_empty() {
                m.tube(mat, self.x, self.y, r0, r1, z0, z1, 28, 0.0, TAU);
                return;
            }
            let mut list: Vec<(f64, f64)> = Vec::new();
            for q in gaps.iter() {
                let a = q.0 - (q.0 / TAU).floor() * TAU;
                list.push((a, q.1 / 2.0 / self.r));
            }
            order(&mut list);
            let n = list.len();
            for i in 0..n {
                let a = list[i].0 + list[i].1;
                let b = if i + 1 < n { list[i + 1].0 - list[i + 1].1 } else { list[0].0 + TAU - list[0].1 };
                if b - a > 1e-3 {
                    m.tube(mat, self.x, self.y, r0, r1, z0, z1, max(1.0, ceil((b - a) / TAU * 28.0)) as usize, a, b);
                }
            }
            return;
        }
        let (o, q) = (self.edge(g1), self.edge(g0));
        let n = o.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let l = dist2(self.p[i], self.p[j]);
            let mut cuts: Vec<(f64, f64)> = Vec::new();
            for v in gaps.iter() {
                let (side, u) = self.hit(v.0);
                if side == i {
                    cuts.push((u, v.1 / 2.0 / l));
                }
            }
            order(&mut cuts);
            cuts.push((1.0, 0.0));
            let mut u = 0.0;
            for c in cuts.iter() {
                let e = min(1.0, c.0 - c.1);
                if e - u > 1e-4 {
                    let at = |p: &Vec<V2>, t: f64, z: f64| p3(lerp(p[i].x, p[j].x, t), lerp(p[i].y, p[j].y, t), z);
                    m.hexa(mat, [at(&o, u, z0), at(&o, e, z0), at(&q, e, z0), at(&q, u, z0), at(&o, u, z1), at(&o, e, z1), at(&q, e, z1), at(&q, u, z1)]);
                }
                u = max(u, c.0 + c.1);
            }
        }
    }
}

fn order(v: &mut Vec<(f64, f64)>) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v[j].0 < v[j - 1].0 {
            let t = v[j];
            v[j] = v[j - 1];
            v[j - 1] = t;
            j -= 1;
        }
    }
}

// ------------------------------------------------------------- stone detail

/// One merlon: square with a slit and a cap, pointed, or swallow-tailed.
fn merlon(m: &mut Model, k: &Look, l: &Line, u: f64, w: f64, v0: f64, v1: f64, z: f64, h: f64) {
    let mat = k.stone;
    let (a, b) = (u - w / 2.0, u + w / 2.0);
    if k.period == 4 || k.period == 5 || k.period == 7 {
        m.block(mat, l, a, b, v0, v1, z, z + h * 0.55);
        let tip = if k.period == 5 { w * 0.1 } else { 0.03 };
        let (p, q) = (z + h * 0.55, z + h * 1.15);
        m.hexa(mat, [l.at(a, v1, p), l.at(b, v1, p), l.at(b, v0, p), l.at(a, v0, p),
            l.at(u - tip, v1, q), l.at(u + tip, v1, q), l.at(u + tip, v0, q), l.at(u - tip, v0, q)]);
        return;
    }
    if k.near && w > 0.9 {
        // Two halves, so that the slit is a real gap.
        m.block(mat, l, a, u - 0.06, v0, v1, z, z + h);
        m.block(mat, l, u + 0.06, b, v0, v1, z, z + h);
        m.block(mat, l, u - 0.06, u + 0.06, v0, v1, z + h * 0.82, z + h);
    } else {
        m.block(mat, l, a, b, v0, v1, z, z + h);
    }
    // The cap sheds water both ways.
    let (e, zc) = (0.07, z + h);
    let mid = (v0 + v1) / 2.0;
    m.hexa(k.trim, [l.at(a - e, v1 + e, zc), l.at(b + e, v1 + e, zc), l.at(b + e, v0 - e, zc), l.at(a - e, v0 - e, zc),
        l.at(a - e, mid + 0.02, zc + 0.2), l.at(b + e, mid + 0.02, zc + 0.2), l.at(b + e, mid - 0.02, zc + 0.2), l.at(a - e, mid - 0.02, zc + 0.2)]);
}

/// Stones that stand a little proud of a wall, each of its own shade.
fn grain(m: &mut Model, k: &Look, l: &Line, long: f64, v: f64, z0: f64, z1: f64, rng: &mut Rng) {
    if !k.near || k.stone == Mat::Whitewash || k.stone == Mat::DarkTimber || z1 - z0 < 1.0 {
        return;
    }
    let n = min(long * (z1 - z0) * 0.22, 90.0) as usize;
    let old = m.tint;
    m.el(Kind::Ornament, "facing stones");
    for _ in 0..n {
        let (w, h) = (rng.range(0.35, 0.95), rng.range(0.22, 0.38));
        let u = rng.range(0.1, max(0.11, long - w - 0.1));
        let z = z0 + ((rng.unit() * (z1 - z0 - h)) / 0.3).floor() * 0.3;
        m.tint = rng.range(-70.0, 60.0) as i8;
        m.block(k.stone, l, u, u + w, v - 0.05, v + rng.range(0.012, 0.045), z, z + h);
    }
    m.tint = old;
}

/// Long and short corner stones. `sx` and `sy` point out of the corner.
fn quoins(m: &mut Model, k: &Look, x: f64, y: f64, sx: f64, sy: f64, z0: f64, z1: f64) {
    if !k.near || k.period == 6 || k.period == 8 {
        return;
    }
    let n = ((z1 - z0) / 0.46) as usize;
    let h = (z1 - z0) / max(n as f64, 1.0);
    for i in 0..n {
        let (a, b) = if i % 2 == 0 { (0.85, 0.45) } else { (0.45, 0.85) };
        let (x0, x1) = (x - sx * a, x + sx * 0.05);
        let (y0, y1) = (y - sy * b, y + sy * 0.05);
        let z = z0 + i as f64 * h;
        m.cube(k.trim, min(x0, x1), min(y0, y1), z + 0.012, max(x0, x1), max(y0, y1), z + h - 0.012);
    }
}

/// The arch that a period draws.
fn arch(k: &Look) -> Top {
    match k.period {
        0 | 5 | 7 => Top::Round,
        1 => Top::Pointed,
        3 => Top::Segment,
        4 => Top::Ogee,
        _ => Top::Flat,
    }
}

/// The openings of one wall of a storey, along its length.
fn openings(k: &Look, long: f64, h: f64, sort: u8, gate: bool) -> Vec<Open> {
    let bay = match sort { 1 => 3.5, 2 => 3.1, 3 => 3.4, 4 => 4.6, _ => 4.8 };
    let n = if sort == 0 { 0 } else { ((long - 1.6) / bay) as usize };
    let mut o = Vec::new();
    let top = arch(k);
    let fill = match k.period {
        4 | 5 | 6 => Fill::Lattice,
        _ => Fill::Window(if sort == 1 { 1 } else { 2 }, if sort == 5 { 5 } else if sort == 2 { 3 } else { 2 }),
    };
    let n = if gate && n % 2 == 0 && n > 0 { n - 1 } else { n };
    for i in 0..n {
        let u = (i as f64 + 0.5) * (long - 1.6) / n as f64 + 0.8;
        if gate && i == n / 2 {
            o.push(Open { u, w: 1.7, sill: 0.0, head: min(h - 0.5, 3.1), top, fill: Fill::Door });
            continue;
        }
        o.push(match sort {
            1 => Open { u, w: 0.85, sill: h * 0.32, head: min(h - 0.5, h * 0.32 + 1.6), top, fill },
            2 => Open { u, w: 1.35, sill: 0.85, head: min(h - 0.5, 3.5), top, fill },
            3 => void(u, bay - 0.9, 0.0, h - 0.6, top),
            4 => void(u, 0.15, 1.2, 2.7, Top::Flat),
            _ => Open { u, w: 2.0, sill: min(2.0, h * 0.3), head: h - 0.8, top, fill },
        });
    }
    if gate && n == 0 {
        o.push(Open { u: long / 2.0, w: min(1.6, long * 0.5), sill: 0.0, head: min(h - 0.4, 2.8), top, fill: Fill::Door });
    }
    o
}

/// The same with a door of its own at `at`, in place of what stood there.
fn pierced(mut o: Vec<Open>, at: f64, w: f64, head: f64, top: Top) -> Vec<Open> {
    o.retain(|q| max(q.u - at, at - q.u) > (q.w + w) / 2.0 + 0.4);
    let mut i = 0;
    while i < o.len() && o[i].u < at {
        i += 1;
    }
    o.insert(i, Open { u: at, w, sill: 0.0, head, top, fill: Fill::Door });
    o
}

/// The furniture that goes with a period.
fn fit(k: &Look) -> Fit {
    match k.period {
        2 => Fit::Renaissance,
        3 => Fit::Baroque,
        6 => Fit::Japanese,
        7 => Fit::Roman,
        _ => Fit::Medieval,
    }
}

/// One storey of a wall. `sort` 0 is blind, 1 has small windows, 2 large
/// ones, 3 an open arcade, 4 arrow slits, 5 tall traceried windows.
fn storey(m: &mut Model, k: &Look, a: V2, b: V2, z: f64, h: f64, t: f64, sort: u8, gate: bool) {
    let o = openings(k, along(a, b).l, h, sort, gate);
    storey_of(m, k, a, b, z, h, t, sort, &o);
}

/// A storey's wall with openings that are given.
fn storey_of(m: &mut Model, k: &Look, a: V2, b: V2, z: f64, h: f64, t: f64, sort: u8, o: &Vec<Open>) {
    let l = along(a, b);
    m.wall(Kind::Wall, k.stone, a, b, z, h, t, o);
    if !k.near || sort == 4 {
        return;
    }
    m.el(Kind::Ornament, "surrounds");
    let v = t / 2.0;
    for q in o.iter() {
        let (u0, u1) = (q.u - q.w / 2.0, q.u + q.w / 2.0);
        let spring = z + q.head - arch_rise(q.top, q.w);
        let e = if sort == 3 { 0.22 } else { 0.2 };
        if k.period == 8 {
            // Black frames that widen downwards, with a small hood.
            for s in [-1.0, 1.0] {
                let u = q.u + s * q.w / 2.0;
                m.hexa(Mat::Rubber, [l.at(min(u, u + s * 0.42), v + 0.04, z + q.sill - 0.3), l.at(max(u, u + s * 0.42), v + 0.04, z + q.sill - 0.3), l.at(max(u, u + s * 0.42), v, z + q.sill - 0.3), l.at(min(u, u + s * 0.42), v, z + q.sill - 0.3),
                    l.at(min(u, u + s * 0.2), v + 0.04, z + q.head), l.at(max(u, u + s * 0.2), v + 0.04, z + q.head), l.at(max(u, u + s * 0.2), v, z + q.head), l.at(min(u, u + s * 0.2), v, z + q.head)]);
            }
            m.block(k.trim, &l, u0 - 0.35, u1 + 0.35, v, v + 0.45, z + q.head, z + q.head + 0.2);
            continue;
        }
        if q.top != Top::Flat {
            m.archivolt(k.trim, a, b, z, q, v - 0.02, v + 0.09, e);
        } else {
            m.block(k.trim, &l, u0 - e, u1 + e, v - 0.02, v + 0.09, z + q.head, z + q.head + 0.26);
        }
        if sort != 3 {
            for s in [(u0 - e, u0), (u1, u1 + e)] {
                m.block(k.trim, &l, s.0, s.1, v - 0.02, v + 0.07, z + q.sill, spring);
            }
        }
        if q.sill > 0.1 {
            m.block(k.trim, &l, u0 - 0.3, u1 + 0.3, v - 0.02, v + 0.16, z + q.sill - 0.16, z + q.sill);
        }
        if (k.period == 2 || k.period == 3) && sort == 2 {
            // A pediment on brackets.
            let p = z + q.head + 0.3;
            m.block(k.trim, &l, u0 - 0.3, u1 + 0.3, v, v + 0.24, p, p + 0.12);
            m.hexa(k.trim, [l.at(u0 - 0.3, v + 0.2, p + 0.12), l.at(u1 + 0.3, v + 0.2, p + 0.12), l.at(u1 + 0.3, v, p + 0.12), l.at(u0 - 0.3, v, p + 0.12),
                l.at(q.u - 0.03, v + 0.2, p + 0.55), l.at(q.u + 0.03, v + 0.2, p + 0.55), l.at(q.u + 0.03, v, p + 0.55), l.at(q.u - 0.03, v, p + 0.55)]);
        }
        if k.period == 1 && sort == 5 {
            // Tracery: two lights and a ring above them.
            let c = l.at(q.u, 0.02, z + q.head - q.w * 0.42);
            for i in 0..10 {
                let (p, r) = (i as f64 / 10.0 * TAU, (i + 1) as f64 / 10.0 * TAU);
                let at = |g: f64| p3(c.x + l.dx * cos(g) * q.w * 0.2, c.y + l.dy * cos(g) * q.w * 0.2, c.z + sin(g) * q.w * 0.2);
                m.bar(k.trim, at(p), at(r), 0.1, 0.12);
            }
        }
        if k.period == 5 && sort == 2 {
            // The square frame round a Moorish arch.
            for s in [(u0 - 0.42, u0 - 0.32), (u1 + 0.32, u1 + 0.42)] {
                m.block(k.trim, &l, s.0, s.1, v, v + 0.06, z + q.sill, z + q.head + 0.4);
            }
            m.block(k.trim, &l, u0 - 0.42, u1 + 0.42, v, v + 0.06, z + q.head + 0.4, z + q.head + 0.5);
        }
    }
}

/// A row of slim columns that carries arches, from `a` to `b`.
fn arcade(m: &mut Model, k: &Look, a: V2, b: V2, z: f64, h: f64) {
    let l = along(a, b);
    let n = max(1.0, (l.l / 2.9).floor()) as usize;
    let bay = l.l / n as f64;
    let col = h * 0.5;
    let mut o = Vec::new();
    for i in 0..n {
        o.push(void((i as f64 + 0.5) * bay, bay - 0.5, 0.0, h - col - 0.45, if k.period == 6 || k.period == 8 || k.period == 2 { Top::Segment } else { arch(k) }));
    }
    m.wall(Kind::Wall, k.stone, a, b, z + col, h - col, 0.5, &o);
    for q in o.iter() {
        if k.near && q.top != Top::Flat {
            m.archivolt(k.trim, a, b, z + col, q, 0.24, 0.31, 0.16);
        }
    }
    for i in 0..n + 1 {
        let p = l.flat(limit(i as f64 * bay, 0.25, l.l - 0.25), 0.0);
        m.el(Kind::Column, "column");
        if k.near {
            m.lathe(k.trim, p.x, p.y, &[(0.24, z), (0.24, z + 0.16), (0.15, z + 0.26), (0.13, z + col - 0.45), (0.17, z + col - 0.4), (0.15, z + col - 0.34), (0.29, z + col - 0.06), (0.29, z + col)], 12, 0.0, TAU, 2);
        } else {
            m.drum(k.trim, p.x, p.y, 0.15, z, z + col, 6);
        }
    }
}

// ------------------------------------------------------------------ towers

fn finial(m: &mut Model, k: &Look, x: f64, y: f64, z: f64, s: f64) {
    m.el(Kind::Ornament, "finial");
    m.lathe(k.metal, x, y, &[(0.12 * s, z - 0.3 * s), (0.08 * s, z), (0.24 * s, z + 0.25 * s), (0.05 * s, z + 0.5 * s), (0.14 * s, z + 0.7 * s), (0.03 * s, z + 0.9 * s), (0.0, z + 1.9 * s)], if k.near { 10 } else { 5 }, 0.0, TAU, 1);
}

fn flag(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    m.el(Kind::Ornament, "flag");
    m.drum(Mat::Timber, x, y, 0.05, z, z + 4.2, 6);
    let cloth = [Mat::RedPaint, Mat::SignBlue, Mat::Gold][rng.below(3)];
    let mut rows = vec![Vec::new(), Vec::new()];
    for i in 0..8 {
        let u = i as f64 * 0.3;
        let w = 0.16 * sin(u * 3.0);
        rows[0].push(p3(x + u, y + w, z + 2.9 + u * 0.1));
        rows[1].push(p3(x + u, y + w * 0.7, z + 4.1 - u * 0.12));
    }
    m.grid(cloth, &rows, false, 1);
    rows.reverse();
    m.grid(cloth, &rows, false, 1);
}

/// What finishes a tower. Works on any outline.
fn crown(m: &mut Model, k: &Look, sort: usize, q: &Ring, z: f64, rng: &mut Rng) -> f64 {
    let r = q.r;
    let walk = |m: &mut Model, g: f64, z: f64| {
        // Merlons stand along each side, or one by one round a drum.
        m.el(Kind::Ornament, "battlement");
        let w = if r < 2.6 { 0.8 } else { 1.15 };
        if q.round() {
            let n = max(5.0, (TAU * (r + g) / (w * 1.75)).floor()) as usize;
            for i in 0..n {
                let l = q.face(i as f64 / n as f64 * TAU, g);
                merlon(m, k, &l, 0.0, w, -0.42, 0.0, z, 0.95);
            }
        } else {
            let e = q.edge(g);
            for i in 0..e.len() {
                let l = along(e[i], e[(i + 1) % e.len()]);
                let n = max(1.0, (l.l / (w * 1.8)).floor()) as usize;
                for j in 0..n {
                    merlon(m, k, &l, (j as f64 + 0.5) * l.l / n as f64, min(w, l.l * 0.6), -0.42, 0.0, z, 0.95);
                }
            }
        }
    };
    let none = Vec::new();
    match sort {
        0 | 1 => {
            let g = if sort == 1 { min(0.8, r * 0.22) } else { 0.16 };
            if sort == 1 {
                m.el(Kind::Ornament, "machicolation");
                let around = if k.near { 1.05 } else { 2.2 };
                let list: Vec<Line> = if q.round() {
                    let n = max(8.0, (TAU * r / around).floor()) as usize;
                    (0..n).map(|i| q.face(i as f64 / n as f64 * TAU, 0.0)).collect()
                } else {
                    let mut v = Vec::new();
                    for i in 0..q.p.len() {
                        let l = along(q.p[i], q.p[(i + 1) % q.p.len()]);
                        let n = max(1.0, (l.l / around).floor()) as usize;
                        for j in 0..n {
                            v.push(Line { o: l.flat((j as f64 + 0.5) * l.l / n as f64, 0.0), dx: l.dx, dy: l.dy, l: 1.0 });
                        }
                    }
                    v
                };
                for l in list.iter() {
                    for i in 0..3 {
                        m.block(k.trim, l, -0.18, 0.18, -0.1, g * (i as f64 + 1.0) / 3.0, z - 1.35 + i as f64 * 0.42, z - 0.93 + i as f64 * 0.44);
                    }
                }
                m.el(Kind::Wall, "parapet");
                q.band(m, k.stone, g - 0.42, g, z - 0.12, z + 1.0, &none);
            } else {
                m.el(Kind::Ornament, "string course");
                q.loft(m, k.trim, &[(0.0, 1.0, z - 0.42), (g + 0.12, 1.0, z - 0.22), (g + 0.12, 1.0, z - 0.06), (0.0, 1.0, z)]);
                m.el(Kind::Wall, "parapet");
                q.band(m, k.stone, g - 0.42, g, z - 0.06, z + 1.0, &none);
            }
            m.el(Kind::Slab, "deck");
            q.loft(m, Mat::FloorStone, &[(-0.2, 1.0, z - 0.25), (-0.2, 1.0, z), (0.0, 0.0, z + 0.1)]);
            walk(m, g, z + 1.0);
            if rng.chance(0.2) {
                flag(m, q.x, q.y, z, rng);
            }
            z + 2.0
        }
        2 | 6 => {
            m.el(Kind::Ornament, "cornice");
            q.loft(m, k.trim, &[(0.0, 1.0, z - 0.6), (0.18, 1.0, z - 0.4), (0.2, 1.0, z - 0.2), (0.42, 1.0, z), (0.42, 1.0, z + 0.14)]);
            m.el(Kind::Roof, "spire");
            let h = r * if sort == 6 { 4.6 } else { 2.5 } + 0.8;
            let cover = if k.cover == Mat::Gold || k.cover == Mat::Marble { Mat::Slate } else { k.cover };
            let broad = sort == 2 && r > 5.5;
            q.loft(m, cover, &[(0.3, 1.0, z + 0.1), (0.62, 1.0, z + 0.02), (0.62, 1.0, z + 0.12), (0.16, 1.0, z + 0.55), (0.0, 0.5, z + 0.35 + h * 0.5), (0.0, if broad { 0.17 } else { 0.012 }, z + if broad { h * 0.78 } else { h })]);
            if broad {
                let (c, b) = (r * 0.17, z + h * 0.78);
                m.el(Kind::Ornament, "tower lantern");
                m.lathe(k.trim, q.x, q.y, &[(c * 1.3, b - 0.1), (c * 1.3, b + 0.3), (c * 0.6, b + 0.3)], 12, 0.0, TAU, 0);
                for i in 0..8 {
                    let a = i as f64 / 8.0 * TAU;
                    m.drum(k.trim, q.x + c * cos(a), q.y + c * sin(a), c * 0.13, b + 0.3, b + 0.3 + c * 2.0, 8);
                }
                m.lathe(k.trim, q.x, q.y, &[(c * 0.5, b + c * 1.9), (c * 1.35, b + 0.3 + c * 2.0), (c * 1.35, b + 0.5 + c * 2.0), (c, b + 0.5 + c * 2.1), (c * 0.7, b + 0.5 + c * 2.8), (0.0, b + 0.5 + c * 3.4)], 12, 0.0, TAU, 1);
                finial(m, k, q.x, q.y, b + 0.4 + c * 3.4, 1.0);
                return b + c * 3.4 + 2.4;
            }
            if k.near {
                // Lucarnes, with their own small roofs.
                for i in 0..if r > 2.2 { 4 } else { 0 } {
                    let l = q.face(i as f64 * PI / 2.0 + 0.3, 0.0);
                    let (v, b) = (-r * 0.2, z + h * 0.17);
                    m.block(k.trim, &l, -0.4, 0.4, v - 1.0, v + 0.1, b, b + 1.0);
                    m.block(Mat::Rubber, &l, -0.24, 0.24, v, v + 0.12, b + 0.2, b + 0.9);
                    m.hexa(cover, [l.at(-0.55, v + 0.25, b + 1.0), l.at(0.55, v + 0.25, b + 1.0), l.at(0.55, v - 1.3, b + 1.0), l.at(-0.55, v - 1.3, b + 1.0),
                        l.at(-0.02, v + 0.25, b + 1.9), l.at(0.02, v + 0.25, b + 1.9), l.at(0.02, v - 1.3, b + 1.9), l.at(-0.02, v - 1.3, b + 1.9)]);
                }
            }
            if sort == 6 {
                for i in 0..4 {
                    let l = q.face(PI / 4.0 + i as f64 * PI / 2.0 + 0.001, 0.0);
                    let p = p2(lerp(q.x, l.o.x, 0.88), lerp(q.y, l.o.y, 0.88));
                    m.el(Kind::Ornament, "pinnacle");
                    m.lathe(k.trim, p.x, p.y, &[(0.36, z), (0.36, z + 1.5), (0.5, z + 1.6), (0.0, z + 3.6)], 4, 0.78, 0.78 + TAU, 0);
                }
            }
            finial(m, k, q.x, q.y, z + h, 1.0);
            z + h + 1.9
        }
        3 => {
            m.el(Kind::Wall, "hoarding");
            let g = min(1.3, r * 0.4);
            q.band(m, Mat::DarkTimber, -0.1, g, z - 0.3, z, &none);
            q.band(m, Mat::Timber, g - 0.12, g, z, z + 1.1, &none);
            q.band(m, Mat::Timber, g - 0.12, g, z + 1.6, z + 2.3, &none);
            let n = max(6.0, (TAU * r / 1.5).floor()) as usize;
            for i in 0..n {
                let l = q.face(i as f64 / n as f64 * TAU + 0.05, 0.0);
                m.block(Mat::DarkTimber, &l, -0.1, 0.1, g - 0.18, g + 0.03, z - 0.1, z + 2.3);
                if k.near {
                    m.bar(Mat::DarkTimber, l.at(0.0, 0.0, z - 1.5), l.at(0.0, g - 0.1, z - 0.25), 0.16, 0.18);
                }
            }
            m.el(Kind::Roof, "shingle roof");
            q.loft(m, if matches!(k.cover, Mat::Slate | Mat::ClayTile) { k.cover } else { Mat::DarkTimber }, &[(g, 1.0, z + 2.25), (g + 0.4, 1.0, z + 2.1), (g + 0.4, 1.0, z + 2.22), (0.0, 0.02, z + 2.4 + r * 1.25)]);
            z + 2.4 + r * 1.25
        }
        4 => {
            m.el(Kind::Ornament, "cornice");
            q.loft(m, k.trim, &[(0.0, 1.0, z - 0.5), (0.3, 1.0, z - 0.1), (0.3, 1.0, z + 0.1), (-0.3, 0.7, z + 0.5)]);
            let c = r * 0.72;
            m.el(Kind::Wall, "drum");
            m.drum(k.stone, q.x, q.y, c, z, z + r * 0.9, 24);
            for i in 0..8 {
                let (a, w) = (i as f64 / 8.0 * TAU, c * 0.2);
                let l = Line { o: p2(q.x + c * cos(a), q.y + c * sin(a)), dx: -sin(a), dy: cos(a), l: 1.0 };
                m.block(Mat::Rubber, &l, -w * 0.5, w * 0.5, -0.05, 0.02, z + r * 0.25, z + r * 0.75);
            }
            onion(m, k, q.x, q.y, z + r * 0.9, c, rng)
        }
        5 => {
            m.el(Kind::Roof, "swept roof");
            let h = r * 0.95;
            let f = m.frame;
            if q.p.len() == 4 {
                let e = along(q.p[0], q.p[1]);
                let d = dist2(q.p[1], q.p[2]);
                m.frame = turned(f, q.x, q.y, 0.0, e.dx, e.dy);
                let (hx, hy) = (e.l / 2.0 + r * 0.35, d / 2.0 + r * 0.35);
                let t = m.song_roof(if k.cover == Mat::Marble { Mat::Slate } else { k.cover }, -hx, -hy, hx, hy, z, 0.34, r * 0.14, 0.0);
                m.frame = f;
                return t;
            }
            q.loft(m, if k.cover == Mat::Marble { Mat::Slate } else { k.cover }, &[(0.0, 0.9, z - 0.1), (r * 0.42, 1.0, z + 0.12), (r * 0.42, 1.0, z + 0.3), (r * 0.12, 1.0, z + h * 0.22), (0.0, 0.7, z + h * 0.5), (0.0, 0.32, z + h * 0.85), (0.0, 0.02, z + h * 1.2)]);
            finial(m, k, q.x, q.y, z + h * 1.2, 0.8);
            z + h * 1.2
        }
        7 => {
            m.el(Kind::Slab, "eave");
            q.loft(m, k.trim, &[(0.0, 1.0, z - 0.5), (0.55, 1.0, z - 0.1), (0.55, 1.0, z), (0.0, 0.0, z + 0.05)]);
            kiosk(m, k, q.x, q.y, z, r * 0.8, rng)
        }
        _ => {
            m.el(Kind::Ornament, "balustrade");
            q.loft(m, k.trim, &[(0.0, 1.0, z - 0.5), (0.3, 1.0, z - 0.15), (0.3, 1.0, z), (0.0, 0.0, z + 0.06)]);
            q.band(m, k.trim, -0.2, 0.12, z + 0.9, z + 1.1, &none);
            let n = max(8.0, (TAU * r / if k.near { 0.45 } else { 1.6 }).floor()) as usize;
            for i in 0..n {
                let l = q.face(i as f64 / n as f64 * TAU + 0.03, -0.04);
                m.lathe(k.trim, l.o.x, l.o.y, &[(0.07, z), (0.11, z + 0.3), (0.05, z + 0.62), (0.08, z + 0.9)], 6, 0.0, TAU, 2);
            }
            z + 1.1
        }
    }
}

/// The axes of `f` moved to a point and turned to a direction.
fn turned(f: Frame, x: f64, y: f64, z: f64, dx: f64, dy: f64) -> Frame {
    Frame { x: f.x + f.c * x - f.s * y, y: f.y + f.s * x + f.c * y, z: f.z + z, c: f.c * dx - f.s * dy, s: f.s * dx + f.c * dy }
}

fn onion(m: &mut Model, k: &Look, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> f64 {
    m.el(Kind::Vault, "onion dome");
    // Ribs, twists, scales or plain, in one or two colours.
    let style = if k.colours { 1 + rng.below(3) } else { 0 };
    let hues = [Mat::GlazedTile, Mat::RedPaint, Mat::Whitewash, Mat::Gold, Mat::SignBlue];
    let one = if k.colours { hues[rng.below(5)] } else if k.cover == Mat::Slate { Mat::Slate } else { k.metal };
    let two = if k.colours { hues[rng.below(5)] } else { one };
    let seg = if k.near { 48 } else { 14 };
    let rows = if k.near { 22 } else { 9 };
    let ribs = 12.0;
    let mut g = Vec::new();
    for i in 0..rows + 1 {
        let t = i as f64 / rows as f64;
        // Out from a neck, round, and drawn up to a point.
        let w = if t < 0.36 { lerp(0.84, 1.2, sin(t / 0.36 * PI / 2.0)) } else { 1.2 * cos((t - 0.36) / 0.64 * PI / 2.0) * (1.0 - 0.38 * sin((t - 0.36) / 0.64 * PI)) };
        let mut row = Vec::new();
        for j in 0..seg + 1 {
            let a = j as f64 / seg as f64 * TAU;
            let turn = if style == 2 { t * 2.4 } else { 0.0 };
            let b = if style == 1 || style == 2 { 1.0 + 0.055 * cos((a + turn) * ribs) } else { 1.0 };
            row.push(p3(x + r * w * b * cos(a), y + r * w * b * sin(a), z + r * 2.35 * t));
        }
        g.push(row);
    }
    if style == 0 {
        m.grid(one, &g, true, 1);
    } else {
        for i in 0..rows {
            for j in 0..seg {
                let a = (j as f64 + 0.5) / seg as f64 * TAU + if style == 2 { (i as f64 + 0.5) / rows as f64 * 2.4 } else { 0.0 };
                let lit = if style == 3 { (i + j / 2) % 2 == 0 } else { cos(a * ribs / 2.0) * sin(a * ribs / 2.0) > 0.0 };
                m.quad(if lit { one } else { two }, g[i][j], g[i][j + 1], g[i + 1][j + 1], g[i + 1][j]);
            }
        }
    }
    finial(m, k, x, y, z + r * 2.33, max(0.8, r * 0.5));
    z + r * 2.35 + 1.5
}

/// Eight slim columns, a deep eave and a dome.
fn kiosk(m: &mut Model, k: &Look, x: f64, y: f64, z: f64, r: f64, _: &mut Rng) -> f64 {
    m.el(Kind::Column, "kiosk");
    let h = r * 1.5;
    for i in 0..8 {
        let a = (i as f64 + 0.5) / 8.0 * TAU;
        m.drum(k.stone, x + r * 0.84 * cos(a), y + r * 0.84 * sin(a), r * 0.07, z, z + h, if k.near { 10 } else { 5 });
    }
    m.lathe(k.stone, x, y, &[(r * 0.7, z + h), (r * 1.35, z + h - r * 0.08), (r * 1.35, z + h), (r * 0.9, z + h + r * 0.2), (r * 0.8, z + h + r * 0.4)], 24, 0.0, TAU, 2);
    let t = m.dome(if k.cover == Mat::ClayTile { k.trim } else { k.cover }, x, y, z + h + r * 0.38, r * 0.8, 0.7, if k.near { 28 } else { 12 });
    finial(m, k, x, y, t, r * 0.4);
    t + r * 0.7
}

/// A tower from the ground up: footing, splayed base, floors, slits,
/// windows, doors to the wall walks, a stair and a crown.
fn tower(m: &mut Model, k: &Look, sort: usize, crown_: usize, x: f64, y: f64, r: f64, z0: f64, floor: f64, top: f64, out: f64, doors: &Vec<(f64, f64)>, rng: &mut Rng) -> f64 {
    if sort == 6 && top - floor > 9.0 {
        return minaret(m, k, x, y, r, z0, floor, top, rng);
    }
    let q = ring(sort, x, y, r, out);
    m.el(Kind::Wall, "tower");
    let none = Vec::new();
    let old = m.tint;
    m.tint = rng.range(-22.0, 22.0) as i8;
    q.loft(m, k.stone, &[(0.95, 1.0, z0), (0.42, 1.0, floor + 1.2), (0.0, 1.0, floor + 2.6)]);
    if !k.near {
        q.loft(m, k.stone, &[(0.0, 1.0, floor + 2.6), (0.0, 1.0, top)]);
        for j in 0..((top - floor) / 5.0) as usize {
            let l = q.face(out + 0.5 - (j % 2) as f64, 0.0);
            m.block(Mat::Rubber, &l, -0.25, 0.25, -0.1, 0.02, floor + 3.4 + j as f64 * 5.0, floor + 4.9 + j as f64 * 5.0);
        }
    } else {
        let t = min(1.5, r * 0.34);
        let base = floor + 2.6;
        // Openings: an angle, a width, and from where to where.
        let mut o: Vec<(f64, f64, f64, f64, u8)> = Vec::new();
        for d in doors.iter() {
            o.push((d.0, 0.95, d.1, d.1 + 2.1, 2));
        }
        let floors = max(1.0, ((top - base) / 4.4).floor()) as usize;
        let sh = (top - base) / floors as f64;
        for f in 0..floors {
            let z = base + f as f64 * sh;
            let last = f + 1 == floors;
            let palace = crown_ == 2 && matches!(k.period, 2 | 3) && r > 3.4;
            if palace {
                for i in 0..5 {
                    o.push((out + (i as f64 - 2.0) * 0.72, 1.15, z + 0.9, min(z + 3.2, top - 0.7), 1));
                }
                continue;
            }
            let n = if sort == 7 && last { 4 } else { 3 };
            for i in 0..n {
                let a = if n == 4 { out + i as f64 * PI / 2.0 } else { out + (i as f64 - 1.0) * 1.15 + (f % 2) as f64 * 0.42 - 0.2 };
                if n == 4 {
                    o.push((a, r * 0.9, z + 0.9, min(z + 3.4, top - 0.7), 3));
                } else if last || (f > 0 && crown_ != 0 && crown_ != 1 && crown_ != 3) {
                    o.push((a, 0.75, z + 1.1, min(z + 2.8, top - 0.7), 1));
                } else {
                    o.push((a, 0.17, z + 0.9, z + 2.4, 0));
                }
            }
        }
        let mut cuts: Vec<(f64, f64)> = vec![(base, 0.0), (top, 0.0)];
        for v in o.iter() {
            for z in [v.2, v.3] {
                if z > base && z < top {
                    cuts.push((z, 0.0));
                }
            }
        }
        order(&mut cuts);
        q.band(m, k.stone, -t, 0.0, floor, base, &none);
        for i in 1..cuts.len() {
            let (a, b) = (cuts[i - 1].0, cuts[i].0);
            let mut gaps = Vec::new();
            for v in o.iter() {
                if v.2 < b - 1e-6 && v.3 > a + 1e-6 {
                    gaps.push((v.0, v.1));
                }
            }
            q.band(m, k.stone, -t, 0.0, a, b, &gaps);
        }
        for v in o.iter() {
            let l = q.face(v.0, 0.0);
            let h = v.1 / 2.0;
            m.el(if v.4 == 2 { Kind::Door } else { Kind::Window }, if v.4 == 2 { "walk door" } else if v.4 == 0 { "arrow slit" } else { "tower window" });
            let e = if v.4 == 0 { 0.12 } else { 0.2 };
            m.block(k.trim, &l, -h - e, -h, -0.1, 0.05, v.2, v.3);
            m.block(k.trim, &l, h, h + e, -0.1, 0.05, v.2, v.3);
            m.block(k.trim, &l, -h - e, h + e, -0.1, 0.06, v.3, v.3 + 0.24);
            if v.4 != 2 {
                m.block(k.trim, &l, -h - e, h + e, -0.1, 0.09, v.2 - 0.14, v.2);
            }
            if v.4 == 1 {
                m.block(Mat::Glass, &l, -h, h, -0.32, -0.29, v.2, v.3);
                m.block(Mat::DarkMetal, &l, -0.02, 0.02, -0.3, -0.26, v.2, v.3);
                m.block(Mat::DarkMetal, &l, -h, h, -0.3, -0.26, (v.2 + v.3) / 2.0, (v.2 + v.3) / 2.0 + 0.04);
                if q.round() || k.period < 2 {
                    let z = v.3 - v.2;
                    let (a, b) = (l.flat(-2.0, 0.0), l.flat(2.0, 0.0));
                    let top = if k.period == 1 { Top::Pointed } else { Top::Round };
                    let arc = Open { u: 2.0, w: v.1 + 0.1, sill: 0.0, head: z + 0.24 + arch_rise(top, v.1 + 0.1), top, fill: Fill::Void };
                    m.archivolt(k.trim, a, b, v.2, &arc, -0.05, 0.1, 0.16);
                }
            } else if v.4 == 2 {
                // The leaf stands open against the inner face.
                m.block(Mat::DoorWood, &l, -h - 0.02, -h + 0.05, -t - 0.7, -t + 0.15, v.2, v.3 - 0.05);
            } else if v.4 == 3 {
                m.el(Kind::Ornament, "bell");
                m.lathe(Mat::Bronze, x, y, &[(r * 0.3, v.2 + 0.4), (r * 0.2, v.2 + 1.1), (0.05, v.2 + 1.5)], 12, 0.0, TAU, 1);
            }
        }
        m.el(Kind::Ornament, "string course");
        for f in 1..floors {
            if f % 2 == 1 || r < 3.0 {
                let z = base + f as f64 * sh;
                q.loft(m, k.trim, &[(0.0, 1.0, z - 0.12), (0.12, 1.0, z - 0.04), (0.12, 1.0, z + 0.06), (0.0, 1.0, z + 0.16)]);
            }
        }
        q.loft(m, k.trim, &[(0.0, 1.0, base - 0.1), (0.14, 1.0, base), (0.14, 1.0, base + 0.12), (0.0, 1.0, base + 0.24)]);
        // Proud stones, a few to every face.
        if k.stone != Mat::Whitewash && k.stone != Mat::DarkTimber {
            m.el(Kind::Ornament, "facing stones");
            for _ in 0..min((top - base) * r * 0.9, 110.0) as usize {
                let l = q.face(rng.range(0.0, TAU), 0.0);
                let w = rng.range(0.15, 0.36) * if q.round() { min(1.0, r / 4.0) } else { 1.0 };
                let z = base + (rng.unit() * (top - base - 0.7) / 0.32).floor() * 0.32;
                m.tint = rng.range(-70.0, 60.0) as i8;
                m.block(k.stone, &l, -w, w, -0.08, 0.035, z, z + 0.3);
            }
        }
        // Floors with a newel stair through the middle.
        let clear = r - t;
        if clear > 1.0 && r < 9.0 {
            let s = min(1.15, clear - 0.05);
            m.el(Kind::Stair, "newel stair");
            m.drum(k.trim, x, y, 0.13, floor, top + 0.05, 8);
            let n = ((top - floor) / 0.2) as usize;
            for i in 0..n {
                let (a, z) = (i as f64 * 0.42, floor + i as f64 * 0.2);
                let c = [p2(x + 0.1 * cos(a), y + 0.1 * sin(a)), p2(x + s * cos(a), y + s * sin(a)), p2(x + s * cos(a + 0.46), y + s * sin(a + 0.46)), p2(x + 0.1 * cos(a + 0.46), y + 0.1 * sin(a + 0.46))];
                m.hexa(k.trim, [p3(c[0].x, c[0].y, z), p3(c[1].x, c[1].y, z), p3(c[2].x, c[2].y, z), p3(c[3].x, c[3].y, z),
                    p3(c[0].x, c[0].y, z + 0.2), p3(c[1].x, c[1].y, z + 0.2), p3(c[2].x, c[2].y, z + 0.2), p3(c[3].x, c[3].y, z + 0.2)]);
            }
            if clear > s + 0.4 {
                m.el(Kind::Slab, "tower floor");
                for d in doors.iter() {
                    m.tube(Mat::FloorWood, x, y, s + 0.04, clear + 0.05, d.1 - 0.2, d.1, 20, 0.0, TAU);
                }
                // The top of the flight opens onto a landing, which is the
                // floor of whatever crowns the tower. Without it the last
                // tread stands in the air.
                let zt = floor + n as f64 * 0.2;
                let mut landed = false;
                for d in doors.iter() {
                    landed = landed || (d.1 - zt < 0.55 && zt - d.1 < 0.55);
                }
                if !landed {
                    m.el(Kind::Slab, "stair landing");
                    m.tube(Mat::FloorWood, x, y, s + 0.04, clear + 0.05, zt - 0.2, zt, 20, 0.0, TAU);
                }
            }
        }
    }
    if sort == 5 && r > 1.6 {
        // Corbelled turrets hang from the corners.
        for i in 0..4 {
            let c = q.p[i];
            let s = r * 0.36;
            let b = Ring { x: c.x, y: c.y, r: s, p: Vec::new() };
            let z = top - min(4.0, (top - floor) * 0.3);
            m.el(Kind::Wall, "bartizan");
            b.loft(m, k.trim, &[(0.0, 0.05, z - s * 2.2), (0.0, 0.5, z - s * 1.2), (0.05, 0.62, z - s * 1.1), (0.0, 0.8, z - s * 0.5), (0.05, 0.9, z - s * 0.4), (0.0, 1.0, z)]);
            b.loft(m, k.stone, &[(0.0, 1.0, z), (0.0, 1.0, top + 1.6)]);
            for j in 0..3 {
                let l = b.face(angle(c.y - y, c.x - x) + (j as f64 - 1.0) * 1.1, 0.0);
                m.block(Mat::Rubber, &l, -0.09, 0.09, -0.05, 0.015, top - 1.2, top + 0.2);
            }
            crown(m, k, if crown_ < 2 || crown_ == 8 { 2 } else { crown_ }, &b, top + 1.6, rng);
        }
    }
    m.tint = old;
    crown(m, k, crown_, &q, top, rng)
}

fn minaret(m: &mut Model, k: &Look, x: f64, y: f64, r: f64, z0: f64, floor: f64, top: f64, rng: &mut Rng) -> f64 {
    let r = min(r, 3.2);
    let h = (top - floor) * 1.35;
    let seg = if k.near { 24 } else { 10 };
    m.el(Kind::Wall, "minaret");
    let q = ring(4, x, y, r * 1.12, 0.0);
    q.loft(m, k.stone, &[(0.5, 1.0, z0), (0.3, 1.0, floor + 0.8), (0.0, 1.0, floor + 1.0), (0.0, 1.0, floor + h * 0.16), (0.2, 1.0, floor + h * 0.165), (0.2, 1.0, floor + h * 0.175), (0.0, 0.86, floor + h * 0.2)]);
    let at = |t: f64| lerp(r * 0.93, r * 0.62, t);
    let mut prof = Vec::new();
    for i in 0..9 {
        let t = i as f64 / 8.0;
        prof.push((at(t), floor + h * (0.18 + 0.72 * t)));
    }
    m.lathe(k.stone, x, y, &prof, seg, 0.0, TAU, 1);
    for i in 0..3 {
        let t = (i as f64 + 1.0) / 3.0;
        let (z, w) = (floor + h * (0.18 + 0.72 * t), at(t));
        m.el(Kind::Slab, "balcony");
        m.lathe(k.trim, x, y, &[(w, z - w * 1.0), (w * 1.12, z - w * 0.75), (w * 1.12, z - w * 0.65), (w * 1.32, z - w * 0.38), (w * 1.32, z - w * 0.28), (w * 1.6, z - 0.05), (w * 1.6, z + 0.1), (w * 0.9, z + 0.1)], seg, 0.0, TAU, 2);
        m.tube(k.trim, x, y, w * 1.5, w * 1.58, z + 0.95, z + 1.1, seg, 0.0, TAU);
        for j in 0..if k.near { 20 } else { 0 } {
            let a = j as f64 / 20.0 * TAU;
            m.bar(k.trim, p3(x + w * 1.54 * cos(a), y + w * 1.54 * sin(a), z + 0.1), p3(x + w * 1.54 * cos(a), y + w * 1.54 * sin(a), z + 0.95), 0.09, 0.09);
        }
        if k.near {
            m.el(Kind::Window, "stair light");
            let l = Line { o: p2(x, y - at(t - 0.16) - 0.01), dx: 1.0, dy: 0.0, l: 1.0 };
            m.block(Mat::Rubber, &l, -0.12, 0.12, -0.1, 0.02, z - h * 0.12, z - h * 0.12 + 1.2);
        }
    }
    let z = floor + h * 0.9;
    if k.crown == 2 || k.crown == 6 {
        m.lathe(k.stone, x, y, &[(r * 0.5, z), (r * 0.5, z + h * 0.08)], seg, 0.0, TAU, 2);
        m.el(Kind::Roof, "cap");
        m.lathe(Mat::Slate, x, y, &[(r * 0.66, z + h * 0.08), (r * 0.6, z + h * 0.1), (0.0, z + h * 0.1 + r * 3.6)], seg, 0.0, TAU, 2);
        finial(m, k, x, y, z + h * 0.1 + r * 3.55, 1.0);
        return z + h * 0.1 + r * 3.6 + 1.5;
    }
    kiosk(m, k, x, y, z + 0.1, r * 0.72, rng)
}

// ------------------------------------------------------------ walls and gate

/// A curtain wall with its outside on the right. It has a splayed foot,
/// loops, a paved walk, a parapet and steps down to the ward.
fn curtain(m: &mut Model, k: &Look, a: V2, b: V2, foot: f64, floor: f64, walk: f64, t: f64, stairs: bool, rng: &mut Rng) {
    let l = along(a, b);
    if l.l < 0.6 {
        return;
    }
    let v = t / 2.0;
    let old = m.tint;
    m.tint = rng.range(-22.0, 22.0) as i8;
    let mut o = Vec::new();
    let n = if walk - floor > 5.0 { ((l.l - 3.0) / 5.5) as usize } else { 0 };
    for i in 0..n {
        o.push(void((i as f64 + 0.5) * (l.l - 3.0) / n as f64 + 1.5, 0.17, floor - foot + 1.5, floor - foot + 3.1, Top::Flat));
    }
    m.wall(Kind::Wall, k.stone, a, b, foot, walk - foot, t, &o);
    m.el(Kind::Wall, "splayed foot");
    let s = floor + 1.1;
    m.hexa(k.stone, [l.at(0.0, v + 1.0, foot), l.at(l.l, v + 1.0, foot), l.at(l.l, v - 0.1, foot), l.at(0.0, v - 0.1, foot),
        l.at(0.0, v + 0.03, s), l.at(l.l, v + 0.03, s), l.at(l.l, v - 0.1, s), l.at(0.0, v - 0.1, s)]);
    m.el(Kind::Ornament, "string course");
    m.block(k.trim, &l, 0.0, l.l, v, v + 0.1, walk - 0.5, walk - 0.3);
    m.el(Kind::Slab, "wall walk");
    m.block(Mat::FloorStone, &l, 0.0, l.l, -v - 0.12, v - 0.1, walk, walk + 0.08);
    if k.near {
        // Buttresses, and patches of odd stones.
        m.el(Kind::Wall, "buttress");
        let n = (l.l / 13.0) as usize;
        for i in 1..n {
            let u = i as f64 * l.l / n as f64;
            m.hexa(k.stone, [l.at(u - 0.8, v + 1.2, foot), l.at(u + 0.8, v + 1.2, foot), l.at(u + 0.8, v, foot), l.at(u - 0.8, v, foot),
                l.at(u - 0.65, v + 0.75, walk - 2.2), l.at(u + 0.65, v + 0.75, walk - 2.2), l.at(u + 0.65, v, walk - 1.2), l.at(u - 0.65, v, walk - 1.2)]);
        }
        grain(m, k, &l, l.l, v, floor + 1.3, walk - 0.6, rng);
    }
    m.tint = old;
    let g = if k.crown == 1 { 0.65 } else { 0.0 };
    m.el(Kind::Ornament, "parapet");
    match k.crown {
        5 => {
            // A plastered wall under its own ridge of tiles.
            m.block(Mat::Whitewash, &l, 0.0, l.l, v - 0.6, v - 0.25, walk, walk + 1.9);
            let e = v - 0.42;
            m.hexa(Mat::Slate, [l.at(-0.1, e + 0.6, walk + 1.85), l.at(l.l + 0.1, e + 0.6, walk + 1.85), l.at(l.l + 0.1, e - 0.6, walk + 1.85), l.at(-0.1, e - 0.6, walk + 1.85),
                l.at(-0.1, e + 0.1, walk + 2.3), l.at(l.l + 0.1, e + 0.1, walk + 2.3), l.at(l.l + 0.1, e - 0.1, walk + 2.3), l.at(-0.1, e - 0.1, walk + 2.3)]);
            for i in 0..(l.l / 2.2) as usize {
                m.block(Mat::Rubber, &l, i as f64 * 2.2 + 1.0, i as f64 * 2.2 + 1.2, v - 0.27, v - 0.24, walk + 0.8, walk + 1.2);
            }
            return;
        }
        8 => {
            m.block(k.trim, &l, 0.0, l.l, v - 0.4, v - 0.05, walk, walk + 0.2);
            m.block(k.trim, &l, 0.0, l.l, v - 0.42, v - 0.03, walk + 0.95, walk + 1.12);
            for i in 0..(l.l / if k.near { 0.5 } else { 2.0 }) as usize {
                let p = l.flat((i as f64 + 0.5) * if k.near { 0.5 } else { 2.0 }, v - 0.22);
                m.lathe(k.trim, p.x, p.y, &[(0.07, walk + 0.2), (0.11, walk + 0.4), (0.05, walk + 0.7), (0.08, walk + 0.95)], 6, 0.0, TAU, 2);
            }
            return;
        }
        1 => {
            let n = (l.l / if k.near { 1.1 } else { 2.4 }) as usize;
            for i in 0..n {
                let u = (i as f64 + 0.5) * l.l / n as f64;
                for j in 0..3 {
                    m.block(k.trim, &l, u - 0.17, u + 0.17, v - 0.1, v + g * (j as f64 + 1.0) / 3.0, walk - 1.35 + j as f64 * 0.42, walk - 0.93 + j as f64 * 0.42);
                }
            }
        }
        _ => {}
    }
    m.block(k.stone, &l, 0.0, l.l, v + g - 0.45, v + g + 0.02, walk - 0.08, walk + 0.95);
    let n = max(1.0, (l.l / 2.15).floor()) as usize;
    for i in 0..n {
        merlon(m, k, &l, (i as f64 + 0.5) * l.l / n as f64, 1.25, v + g - 0.45, v + g + 0.02, walk + 0.95, 0.95);
    }
    m.block(k.stone, &l, 0.0, l.l, -v, -v + 0.25, walk, walk + 0.45);
    if stairs && k.near {
        let rise = walk - floor;
        let n = ceil(rise / 0.2) as usize;
        let run = n as f64 * 0.29;
        if run < l.l - 8.0 {
            m.el(Kind::Stair, "wall stair");
            for i in 0..n {
                // The first step is bedded into the ward, 0.3 m, which is a
                // bed of stone. It used to reach a metre down, and then the
                // foot of the flight stood a metre under the floor it rises
                // from.
                m.block(k.trim, &l, 4.0 + i as f64 * 0.29, 4.0 + run, -v - 1.3, -v, floor + i as f64 * 0.2 - if i == 0 { 0.3 } else { 0.0 }, floor + (i as f64 + 1.0) * rise / n as f64);
            }
        }
    }
}

/// A gatehouse across the opening from `a` to `b`, seen from the right.
fn gatehouse(m: &mut Model, k: &Look, l: &Land, a: V2, b: V2, walk: f64, rng: &mut Rng) {
    let c = along(a, b);
    let mid = c.flat(c.l / 2.0, 0.0);
    let out = angle(-c.dx, c.dy);
    let (floor, foot) = l.stand(mid.x, mid.y, out + PI / 2.0, c.l / 2.0, 4.0);
    let f = m.frame;
    m.frame = turned(f, mid.x, mid.y, floor, c.dx, c.dy);
    let (foot, walk) = (foot - floor, max(walk - floor, 6.5));
    let half = c.l / 2.0;
    let w = 3.6;
    let top = arch(k);
    let top = if top == Top::Flat { Top::Segment } else { top };
    let passage = |m: &mut Model, x0: f64, x1: f64, y0: f64, y1: f64, h: f64| {
        let o = [Open { u: -x0, w, sill: -foot, head: 5.0 - foot, top, fill: Fill::Void }];
        let r = [Open { u: x1, w, sill: -foot, head: 5.0 - foot, top, fill: Fill::Void }];
        m.wall(Kind::Wall, k.stone, p2(x0, y0), p2(x1, y0), foot, h - foot, 1.6, &o);
        m.wall(Kind::Wall, k.stone, p2(x1, y1), p2(x0, y1), foot, h - foot, 1.6, &r);
        for x in [x0 + 0.5, x1 - 0.5] {
            m.cube(k.stone, x - 0.5, y0, foot, x + 0.5, y1, h);
        }
        for x in [-w / 2.0 - 0.3, w / 2.0 + 0.3] {
            m.cube(k.stone, x - 0.3, y0, foot, x + 0.3, y1, 5.2);
        }
        m.el(Kind::Slab, "gate vault");
        m.cube(k.stone, x0, y0, 5.2, x1, y1, 5.6);
        m.cube(Mat::Paving, -w / 2.0, y0 - 1.4, foot, w / 2.0, y1 + 1.4, 0.1);
        if k.near {
            m.archivolt(k.trim, p2(x0, y0), p2(x1, y0), foot, &o[0], 0.78, 1.0, 0.55);
            m.el(Kind::Window, "gate windows");
            for x in [-1.5, 1.5] {
                let p = Line { o: p2(x, y0 - 0.8), dx: 1.0, dy: 0.0, l: 1.0 };
                m.block(Mat::Rubber, &p, -0.4, 0.4, -0.02, 0.02, 6.4, 7.9);
                m.block(k.trim, &p, -0.6, 0.6, 0.0, 0.16, 6.2, 6.4);
                m.block(k.trim, &p, -0.6, 0.6, 0.0, 0.14, 7.9, 8.15);
            }
        }
        // The portcullis, half raised, and the leaves behind it.
        m.el(Kind::Door, "portcullis");
        let y = y0 + 1.15;
        for i in 0..11 {
            let x = -w / 2.0 + 0.1 + i as f64 * (w - 0.2) / 10.0;
            m.cube(Mat::DarkMetal, x - 0.035, y - 0.035, 2.9, x + 0.035, y + 0.035, 5.2);
        }
        for i in 0..5 {
            m.cube(Mat::DarkMetal, -w / 2.0, y - 0.03, 3.1 + i as f64 * 0.42, w / 2.0, y + 0.03, 3.16 + i as f64 * 0.42);
        }
        for s in [-1.0, 1.0] {
            m.cube(Mat::DoorWood, s * (w / 2.0 - 0.1) - 0.06, y1 - 2.6, 0.12, s * (w / 2.0 - 0.1) + 0.06, y1 - 0.9, 4.2);
        }
    };
    match k.gate {
        3 => {
            let h = max(walk + 5.0, half * 2.2);
            iwan(m, k, half, 4.0, h, foot, rng);
        }
        4 => {
            let h = walk + 6.0;
            passage(m, -half, half, -4.0, 4.0, h);
            crown(m, k, k.crown, &yard(-half, -4.8, half, 4.8), h, rng);
        }
        5 => {
            // Two stone bases carry a timber hall.
            let h = 5.6;
            for s in [-1.0, 1.0] {
                let q = yard(min(s * (w / 2.0 + 0.4), s * half), -4.0, max(s * (w / 2.0 + 0.4), s * half), 4.0);
                m.el(Kind::Footing, "stone base");
                q.loft(m, if k.stone == Mat::Whitewash || k.stone == Mat::DarkTimber { Mat::Stone } else { k.stone }, &[(1.0, 1.0, foot), (0.5, 1.0, h * 0.4), (0.0, 1.0, h), (0.0, 0.0, h)]);
            }
            m.el(Kind::Door, "gate leaves");
            for s in [-1.0, 1.0] {
                m.cube(Mat::DarkTimber, s * (w / 2.0) - 0.3, -3.2, foot, s * (w / 2.0) + 0.3, -2.6, h);
                m.cube(Mat::DoorWood, s * (w / 2.0 - 0.3) - 0.07, -2.6, 0.1, s * (w / 2.0 - 0.3) + 0.07, -0.9, h - 0.6);
            }
            m.cube(Mat::Paving, -w / 2.0, -5.0, foot, w / 2.0, 5.0, 0.1);
            m.el(Kind::Slab, "gate floor");
            m.cube(Mat::DarkTimber, -half - 0.5, -4.4, h, half + 0.5, 4.4, h + 0.4);
            let q = rect(-half + 0.2, -3.8, half - 0.2, 3.8);
            for i in 0..4 {
                storey(m, &Look { ward: 0, ..*k }, q[i], q[(i + 1) % 4], h + 0.4, 3.4, 0.4, 2, false);
            }
            m.song_roof(if k.cover == Mat::Marble || k.cover == Mat::Gold { Mat::Slate } else { k.cover }, -half - 1.4, -5.4, half + 1.4, 5.4, h + 3.8, 0.32, 0.7, 0.0);
        }
        _ => {
            let r = max(2.4, (half - w / 2.0 - 0.3) / 2.0 + 0.5);
            let h = walk + 5.5;
            let x = w / 2.0 + 0.5 + r;
            passage(m, -w / 2.0 - 1.6, w / 2.0 + 1.6, -2.6, 5.0, h - 1.6);
            m.el(Kind::Ornament, "gate parapet");
            crown(m, k, if k.crown == 8 { 8 } else { k.crown % 2 }, &yard(-w / 2.0 - 1.4, -3.4, w / 2.0 + 1.4, 5.8), h - 1.6, rng);
            for s in [-1.0, 1.0] {
                let sort = if k.tower == 6 { 0 } else { k.tower };
                tower(m, k, sort, k.crown, s * x, -1.2, r, foot, 0.0, h, -PI / 2.0, &vec![(if s > 0.0 { 0.35 } else { PI - 0.35 }, walk)], rng);
            }
            if k.gate == 1 && l.past(mid.x, mid.y) > -30.0 && l.deep > 8.0 {
                // The barbican: two walls forward and a smaller gate.
                let y = -13.0;
                let low = Look { gate: 4, ..*k };
                for s in [-1.0, 1.0] {
                    let (p, q) = (p2(s * 4.4, y), p2(s * 4.4, -r - 1.0));
                    let (p, q) = if s > 0.0 { (p, q) } else { (q, p) };
                    curtain(m, &low, p, q, foot - 3.0, 0.0, 5.4, 1.2, false, rng);
                    tower(m, &low, if k.tower == 6 { 0 } else { k.tower }, k.crown, s * 4.6, y, 1.9, foot - 3.0, 0.0, 7.6, -PI / 2.0, &Vec::new(), rng);
                }
                m.wall(Kind::Wall, k.stone, p2(-4.2, y), p2(4.2, y), 0.0, 5.6, 1.0, &[void(4.2, 3.2, 0.0, 4.0, top)]);
                m.el(Kind::Ornament, "battlement");
                let e = along(p2(-4.2, y), p2(4.2, y));
                for i in 0..4 {
                    merlon(m, k, &e, 1.0 + i as f64 * 2.1, 1.1, -0.2, 0.25, 5.6, 0.95);
                }
            }
            if k.gate == 2 {
                m.el(Kind::Bridge, "drawbridge");
                m.cube(Mat::DarkTimber, -1.8, -12.0, 0.05, 1.8, -3.4, 0.28);
                for i in 0..if k.near { 22 } else { 0 } {
                    m.cube(Mat::Timber, -1.85, -11.9 + i as f64 * 0.38, 0.28, 1.85, -11.6 + i as f64 * 0.38, 0.33);
                }
                for x in [-1.6, 1.6] {
                    m.bar(Mat::DarkMetal, p3(x, -11.4, 0.4), p3(x, -3.45, 6.3), 0.07, 0.07);
                }
            }
        }
    }
    m.frame = f;
}

/// A closed ring of curtain walls with a tower at every corner. `gate` is the
/// side that has the gatehouse, or a number past the last for none.
fn enclosure(m: &mut Model, k: &Look, l: &Land, pts: &Vec<V2>, hw: f64, r: f64, up: f64, gate: usize, rng: &mut Rng) {
    let n = pts.len();
    // Each side is cut into lengths that step with the ground, and each
    // length has a level walk.
    let mut sides: Vec<Vec<f64>> = Vec::new();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let high = |t0: f64, t1: f64| {
            let (mut z, mut low) = (-1.0e9, 1.0e9);
            for j in 0..5 {
                let t = lerp(t0, t1, j as f64 / 4.0);
                let g = l.at(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
                z = max(z, g);
                low = min(low, g);
            }
            (z, low)
        };
        let (z, low) = high(0.0, 1.0);
        let parts = if i == gate { 1 } else { limit(ceil((z - low) / 3.2), 1.0, 9.0) as usize };
        let mut list = Vec::new();
        for j in 0..parts {
            list.push(high(j as f64 / parts as f64, (j as f64 + 1.0) / parts as f64).0 + hw);
        }
        sides.push(list);
    }
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let c = along(a, b);
        let bare = |p: V2, q: V2, walk: f64, m: &mut Model, rng: &mut Rng| {
            let mid = p2((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
            let (floor, foot) = l.stand(mid.x, mid.y, angle(c.dy, c.dx), dist2(p, q) / 2.0, 1.6);
            curtain(m, k, p, q, foot - 0.8, min(floor, walk - 3.0), walk, if hw > 9.0 { 2.6 } else { 2.0 }, i % 2 == 1, rng);
        };
        let parts = sides[i].len();
        if i == gate && c.l > 14.0 {
            let half = if k.gate < 3 { 3.6 + r } else if k.gate == 4 { 4.6 } else { 6.4 };
            let (p, q) = (c.flat(c.l / 2.0 - half, 0.0), c.flat(c.l / 2.0 + half, 0.0));
            bare(a, p, sides[i][0], m, rng);
            bare(q, b, sides[i][0], m, rng);
            gatehouse(m, k, l, p, q, sides[i][0], rng);
        } else {
            for j in 0..parts {
                bare(c.flat(j as f64 * c.l / parts as f64, 0.0), c.flat((j as f64 + 1.0) * c.l / parts as f64, 0.0), sides[i][j], m, rng);
            }
        }
        let j = (i + n - 1) % n;
        let z = pts[j];
        let (on, back) = (sides[i][0], sides[j][sides[j].len() - 1]);
        let (p, q) = (along(z, a), along(a, b));
        let out = angle(-p.dx - q.dx, p.dy + q.dy);
        let (floor, foot) = l.stand(a.x, a.y, out, r, r);
        let top = max(on, back) + up * rng.range(0.85, 1.25);
        let doors = vec![(angle(b.y - a.y, b.x - a.x), on + 0.08), (angle(z.y - a.y, z.x - a.x), back + 0.08)];
        tower(m, k, k.tower, k.crown, a.x, a.y, r * rng.range(0.9, 1.12), foot - 0.8, min(floor, top - 6.0), top, out, &doors, rng);
    }
}

// --------------------------------------------------------------- buildings

/// The roof of a rectangular building, after its period.
fn roof(m: &mut Model, k: &Look, w: f64, d: f64, z: f64, rng: &mut Rng) -> f64 {
    if d > w {
        // Ridges run along the longer side.
        let f = m.frame;
        m.frame = turned(f, 0.0, 0.0, 0.0, 0.0, 1.0);
        let t = roof(m, k, d, w, z, rng);
        m.frame = f;
        return t;
    }
    let (x, y) = (w / 2.0, d / 2.0);
    let cover = if k.cover == Mat::Marble || k.cover == Mat::Gold { Mat::Slate } else { k.cover };
    match k.period {
        0 | 1 => {
            let slope = if k.period == 1 { 1.5 } else { 1.05 };
            let t = m.gable(cover, k.stone, -x + 0.5, -y, x - 0.5, y, z, slope, 0.45, 0.22);
            // Crow steps on both gables.
            m.el(Kind::Ornament, "crow steps");
            let n = max(4.0, (y / 0.9).floor()) as usize;
            for s in [-1.0, 1.0] {
                let l = Line { o: p2(s * (x - 0.3), 0.0), dx: 0.0, dy: 1.0, l: 1.0 };
                for i in 0..n {
                    let (a, b) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
                    let h = z + (1.0 - a) * y * slope + 0.55;
                    for e in [-1.0, 1.0] {
                        let (u0, u1) = (min(e * a * y, e * b * y), max(e * a * y, e * b * y));
                        m.block(k.stone, &l, u0, u1, -0.4, 0.4, z + (1.0 - b) * y * slope - 0.4, h);
                        m.block(k.trim, &l, u0 - 0.04, u1 + 0.04, -0.46, 0.46, h, h + 0.12);
                    }
                }
                if k.near && y > 2.5 {
                    let o = Line { o: p2(s * (x + 0.12), 0.0), dx: 0.0, dy: s, l: 1.0 };
                    m.block(Mat::Rubber, &o, -0.35, 0.35, -0.05, 0.02, z + 0.9, z + 2.5);
                    m.block(k.trim, &o, -0.55, 0.55, 0.0, 0.1, z + 2.5, z + 2.75);
                }
            }
            dormers(m, k, cover, x, y, z, slope);
            stacks(m, k, x, z + y * slope, rng);
            t
        }
        2 | 3 => {
            let slope = if k.period == 2 { 1.7 } else { 1.1 };
            let t = m.hip(cover, -x, -y, x, y, z, slope, 0.35);
            dormers(m, k, cover, x, y, z, slope);
            if x - y > 0.8 {
                m.el(Kind::Ornament, "ridge cresting");
                m.cube(Mat::DarkMetal, -x + y, -0.12, t - 0.05, x - y, 0.12, t + 0.14);
                for i in 0..if k.near { ((x - y) / 0.35) as usize } else { 0 } {
                    m.lathe(k.metal, -x + y + 0.2 + i as f64 * 0.7, 0.0, &[(0.05, t + 0.1), (0.12, t + 0.35), (0.0, t + 0.75)], 5, 0.0, TAU, 0);
                }
                for s in [-1.0, 1.0] {
                    finial(m, k, s * (x - y), 0.0, t, 1.1);
                }
            }
            stacks(m, k, max(1.5, (x - y) / 0.72), z + y * slope, rng);
            t
        }
        5 | 7 => {
            m.el(Kind::Beam, "bracketed eave");
            for i in 0..if k.near { (w / 0.7) as usize } else { 0 } {
                let u = -x + 0.35 + i as f64 * 0.7;
                m.cube(Mat::DarkTimber, u - 0.07, -y - 0.75, z - 0.34, u + 0.07, y + 0.75, z - 0.14);
            }
            m.hip(cover, -x, -y, x, y, z, 0.42, 0.85)
        }
        6 => m.song_roof(cover, -x - 1.3, -y - 1.3, x + 1.3, y + 1.3, z, 0.32, 0.6, 0.0),
        8 => {
            let none = Vec::new();
            let q = yard(-x, -y, x, y);
            m.el(Kind::Ornament, "frieze");
            q.band(m, Mat::RedPaint, -0.5, 0.05, z, z + 1.1, &none);
            q.band(m, k.trim, -0.5, 0.35, z - 0.2, z, &none);
            q.band(m, Mat::Whitewash, -0.5, 0.25, z + 1.1, z + 1.3, &none);
            for p in [p2(-x, -y), p2(x, -y), p2(x, y), p2(-x, y)] {
                m.lathe(Mat::Gold, p.x * 0.97, p.y * 0.97, &[(0.3, z + 1.3), (0.34, z + 2.1), (0.12, z + 2.3), (0.0, z + 2.9)], 10, 0.0, TAU, 1);
            }
            m.el(Kind::Slab, "roof deck");
            m.cube(Mat::Mudbrick, -x + 0.3, -y + 0.3, z - 0.3, x - 0.3, y - 0.3, z + 0.05);
            z + 1.3
        }
        _ => crown(m, k, 0, &yard(-x, -y, x, y), z, rng),
    }
}

fn dormers(m: &mut Model, k: &Look, cover: Mat, x: f64, y: f64, z: f64, slope: f64) {
    if y < 2.6 || y * slope < 3.6 {
        return;
    }
    let n = (x * 2.0 / 4.6) as usize;
    for s in [-1.0, 1.0] {
        let l = Line { o: p2(-s * x, s * y), dx: s, dy: 0.0, l: x * 2.0 };
        let l = Line { o: l.o, dx: -s, dy: 0.0, l: l.l };
        let l = if s < 0.0 { l } else { Line { o: p2(x, y), dx: -1.0, dy: 0.0, l: x * 2.0 } };
        for i in 0..n {
            let u = (i as f64 + 0.5) * x * 2.0 / n as f64;
            if u < y * 0.6 || u > x * 2.0 - y * 0.6 {
                continue;
            }
            m.el(Kind::Window, "dormer");
            let (h, b) = (2.1, z + 0.1);
            m.block(k.trim, &l, u - 0.75, u + 0.75, -0.3 - h / slope, 0.02, b, b + h);
            m.block(Mat::Glass, &l, u - 0.45, u + 0.45, 0.0, 0.05, b + 0.4, b + h - 0.25);
            if k.near {
                m.block(Mat::DarkMetal, &l, u - 0.03, u + 0.03, 0.05, 0.08, b + 0.4, b + h - 0.25);
                m.block(Mat::DarkMetal, &l, u - 0.45, u + 0.45, 0.05, 0.08, b + 1.1, b + 1.16);
                m.block(k.trim, &l, u - 0.95, u + 0.95, -0.2, 0.16, b + h - 0.06, b + h + 0.08);
            }
            let back = -0.3 - (h + 1.5) / slope;
            m.hexa(cover, [l.at(u - 0.95, 0.15, b + h), l.at(u + 0.95, 0.15, b + h), l.at(u + 0.95, back, b + h), l.at(u - 0.95, back, b + h),
                l.at(u - 0.02, 0.15, b + h + 1.5), l.at(u + 0.02, 0.15, b + h + 1.5), l.at(u + 0.02, back, b + h + 1.5), l.at(u - 0.02, back, b + h + 1.5)]);
            m.tri(k.trim, l.at(u - 0.85, 0.17, b + h + 0.05), l.at(u + 0.85, 0.17, b + h + 0.05), l.at(u, 0.17, b + h + 1.4));
        }
    }
}

fn stacks(m: &mut Model, k: &Look, x: f64, z: f64, rng: &mut Rng) {
    let n = 1 + (x / 5.0) as usize;
    for i in 0..n {
        let u = lerp(-x * 0.72, x * 0.72, if n > 1 { i as f64 / (n - 1) as f64 } else { rng.unit() });
        let y = if i % 2 == 0 { 1.3 } else { -1.3 };
        m.el(Kind::Ornament, "chimney");
        m.cube(k.stone, u - 0.7, y - 0.42, z - 4.0, u + 0.7, y + 0.42, z + 1.5);
        m.cube(k.trim, u - 0.82, y - 0.54, z + 1.5, u + 0.82, y + 0.54, z + 1.72);
        for j in 0..3 {
            m.drum(Mat::ClayTile, u - 0.42 + j as f64 * 0.42, y, 0.13, z + 1.72, z + 2.2, 8);
        }
    }
}

/// A rectangular building round the origin with its front to the south.
/// `foot` is how far below its floor the walls go. `sorts` gives the kind of
/// window for the first, the middle and the last storey.
fn hall(m: &mut Model, k: &Look, use_: Use, w: f64, d: f64, foot: f64, n: usize, sh: f64, sorts: [u8; 3], rng: &mut Rng) -> f64 {
    let h = block(m, k, use_, w, d, foot, n, sh, sorts, rng);
    roof(m, k, w, d, h, rng)
}

/// The same without its roof. Returns the top of the walls.
fn block(m: &mut Model, k: &Look, use_: Use, w: f64, d: f64, foot: f64, n: usize, sh: f64, sorts: [u8; 3], rng: &mut Rng) -> f64 {
    let t = 0.9;
    let (x, y) = (w / 2.0 - t / 2.0, d / 2.0 - t / 2.0);
    let c = rect(-x, -y, x, y);
    let q = yard(-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
    let old = m.tint;
    m.tint = rng.range(-25.0, 25.0) as i8;
    let clear = [-w / 2.0 + t, -d / 2.0 + t, w / 2.0 - t, d / 2.0 - t];
    // The openings come first, since the walls inside keep clear of them.
    let mut floors = Vec::new();
    for f in 0..n {
        let sort = if f == 0 { sorts[0] } else if f + 1 == n { sorts[2] } else { sorts[1] };
        let mut lit = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        for i in 0..4 {
            lit[i] = openings(k, along(c[i], c[(i + 1) % 4]).l, sh, sort, i == 0 && f == 0);
        }
        floors.push(lodge::Floor { z: f as f64 * sh + 0.02, h: sh - if f + 1 == n { 0.42 } else if use_ == Use::State { 0.36 } else { 0.27 }, lit });   // the wide rooms of state need deeper joists
    }
    let gate = floors[0].lit[0].iter().find(|o| o.fill == Fill::Door).map(|o| o.w).unwrap_or(1.6);
    let mut inner = lodge::Shell { r: clear, c: [-x, -y, x, y], floors, wall: k.stone, trim: k.trim, door: (0, 0.0, gate), back: None };
    inner.back = lodge::service(&inner, use_);
    if let Some(at) = inner.back {
        // The second stair's own door to the open, in the north wall.
        let old = std::mem::take(&mut inner.floors[0].lit[2]);
        inner.floors[0].lit[2] = pierced(old, x - at, 1.1, min(sh - 0.6, 2.5), arch(k));
    }
    let hole = lodge::holes(&clear, 0.0, n, inner.back);
    m.el(Kind::Footing, "plinth");
    q.loft(m, if k.stone == Mat::Whitewash { Mat::Stone } else { k.stone }, &[(0.35, 1.0, foot), (0.12, 1.0, 0.45), (0.0, 1.0, 0.6)]);
    for f in 0..n {
        let z = f as f64 * sh;
        let sort = if f == 0 { sorts[0] } else if f + 1 == n { sorts[2] } else { sorts[1] };
        m.storey = f as i32;
        m.stand_on(z);
        for i in 0..4 {
            storey_of(m, k, c[i], c[(i + 1) % 4], z, sh, t, sort, &inner.floors[f].lit[i]);
        }
        if k.near || m.lod == 0 {
            m.el(Kind::Slab, "floor");
            lodge::floor(m, if f == 0 { Mat::FloorStone } else { Mat::FloorWood }, [-x, -y, x, y], z - 0.25, z + 0.02, if f == 0 { &[][..] } else { &hole[..] });
        }
        if f > 0 {
            m.el(Kind::Ornament, "string course");
            q.loft(m, k.trim, &[(0.0, 1.0, z - 0.16), (0.12, 1.0, z - 0.1), (0.12, 1.0, z + 0.04), (0.0, 1.0, z + 0.1)]);
        }
        if k.period == 2 && k.near && w > 12.0 {
            // Flat pilasters between the bays.
            m.el(Kind::Ornament, "pilasters");
            for i in 0..4 {
                let l = along(c[i], c[(i + 1) % 4]);
                let bays = max(1.0, ((l.l - 1.6) / 6.2).floor()) as usize;
                for j in 0..bays + 1 {
                    let u = 0.8 + j as f64 * (l.l - 1.6) / bays as f64;
                    m.block(k.trim, &l, u - 0.24, u + 0.24, t / 2.0, t / 2.0 + 0.1, z + 0.1, z + sh - 0.5);
                    m.block(k.trim, &l, u - 0.34, u + 0.34, t / 2.0, t / 2.0 + 0.16, z + sh - 0.5, z + sh - 0.2);
                }
            }
        }
    }
    m.storey = 0;
    let h = n as f64 * sh;
    for i in 0..4 {
        let l = along(c[i], c[(i + 1) % 4]);
        grain(m, k, &l, l.l, t / 2.0, 0.7, h - 0.5, rng);
    }
    m.el(Kind::Ornament, "quoins");
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        quoins(m, k, sx * w / 2.0, sy * d / 2.0, sx, sy, 0.6, h - 0.4);
    }
    m.el(Kind::Ornament, "cornice");
    q.loft(m, k.trim, &[(0.0, 1.0, h - 0.4), (0.1, 1.0, h - 0.3), (0.12, 1.0, h - 0.15), (0.32, 1.0, h), (0.32, 1.0, h + 0.1), (-0.6, 1.0, h + 0.12)]);
    m.tint = old;
    let worth = match use_ { Use::State => 1.0, Use::Hall => 0.7, _ => 0.35 };
    lodge::lodge(m, &inner, use_, fit(k), worth);
    h
}

/// Steps from a door down to the ground, where the ground lies lower. They are
/// noted while the buildings go up and drawn when every wall stands, so that
/// they can keep clear of all of them.
struct Steps {
    /// The frame of the building, whose floor is at zero.
    frame: Frame,
    /// Where the building was set on the land.
    at: (f64, f64, f64, f64),
    /// The middle of the edge they start from, and the way they go.
    from: V2,
    way: (f64, f64),
    /// The wall lines of the building they belong to.
    own: (usize, usize),
}

const STEP_RISE: f64 = 0.17;
const STEP_TREAD: f64 = 0.32;
const STEP_HALF: f64 = 1.0;
/// Eighteen risers are 3.06 m; IBC 2021 1011.8 allows 3.66 m to a flight.
const STEP_FLIGHT: usize = 18;

/// One way down: landings and treads as boxes with their tops, whether it
/// comes to the ground, and whether it keeps clear of the walls.
fn descent(m: &Model, l: &Land, s: &Steps, turn: f64) -> (Vec<([f64; 4], f64, f64)>, bool, bool) {
    let (x, y, a, floor) = s.at;
    let ground = |p: V2| l.at(x + p.x * cos(a) - p.y * sin(a), y + p.x * sin(a) + p.y * cos(a)) - floor;
    let mut out = Vec::new();
    let mut p = s.from;
    let mut h = s.way;
    let mut top = 0.0;
    let mut clear = true;
    let mut ends = false;
    let mut own_too = false;
    let mut add = |p: V2, h: (f64, f64), len: f64, top: f64, own_too: bool| -> (V2, f64) {
        let q = p2(p.x + h.0 * len, p.y + h.1 * len);
        let (ex, ey) = (max(h.1, -h.1) * STEP_HALF, max(h.0, -h.0) * STEP_HALF);
        let r = [min(p.x, q.x) - ex, min(p.y, q.y) - ey, max(p.x, q.x) + ex, max(p.y, q.y) + ey];
        let mid = p2((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
        let mut g = ground(mid);
        for c in [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])] {
            g = min(g, ground(c));
        }
        let w = m.world(mid);
        for (i, k) in m.plan.iter().enumerate() {
            if k.kind == 3 || i >= s.own.0 && i < s.own.1 && !own_too || k.z > floor + 3.0 || k.z < floor - 9.0 {
                continue;
            }
            let (dx, dy) = (k.b.x - k.a.x, k.b.y - k.a.y);
            let n = dx * dx + dy * dy;
            let t = if n < 1e-9 { 0.0 } else { limit(((w.x - k.a.x) * dx + (w.y - k.a.y) * dy) / n, 0.0, 1.0) };
            if dist2(w, p2(k.a.x + dx * t, k.a.y + dy * t)) < STEP_HALF + k.t / 2.0 {
                clear = false;
            }
        }
        out.push((r, min(g - 0.4, top - 0.3), top));
        (q, ground(q))
    };
    // A landing before the door, on which a turn can be made.
    let (q, g) = add(p, h, if turn == 0.0 { 1.3 } else { 2.0 * STEP_HALF + 0.2 }, 0.0, false);
    p = q;
    if g > -STEP_RISE {
        ends = true;
    }
    if turn != 0.0 {
        p = p2(p.x - h.0 * STEP_HALF, p.y - h.1 * STEP_HALF);
        h = (-h.1 * turn, h.0 * turn);
        p = p2(p.x + h.0 * STEP_HALF, p.y + h.1 * STEP_HALF);
        own_too = true;
    }
    let mut n = 0;
    while !ends && n < 72 {
        if n > 0 && n % STEP_FLIGHT == 0 {
            p = add(p, h, 1.2, top, own_too).0;
        }
        top -= STEP_RISE;
        n += 1;
        let (q, g) = add(p, h, STEP_TREAD, top, own_too);
        p = q;
        ends = g > top - STEP_RISE;
    }
    (out, ends, clear)
}

/// Draws the steps that were noted. Straight out where that is free, else
/// along the front to one side. A door for which no way is free gets none,
/// and the model says so.
fn steps(m: &mut Model, k: &Look, l: &Land) {
    let was = m.frame;
    let mut lost = 0;
    for s in l.steps.borrow().iter() {
        m.frame = s.frame;
        let (x, y, a, floor) = s.at;
        let e = p2(s.from.x + s.way.0 * 0.6, s.from.y + s.way.1 * 0.6);
        if l.at(x + e.x * cos(a) - e.y * sin(a), y + e.x * sin(a) + e.y * cos(a)) - floor > -0.25 {
            continue;
        }
        let mut best: Option<Vec<([f64; 4], f64, f64)>> = None;
        for turn in [0.0, 1.0, -1.0] {
            let (v, ends, clear) = descent(m, l, s, turn);
            if ends && clear && best.as_ref().map_or(true, |b| v.len() < b.len()) {
                best = Some(v);
            }
        }
        match best {
            Some(v) => {
                m.el(Kind::Stair, "door steps");
                let mut last = 0.0;
                for (r, low, top) in v.iter() {
                    m.cube(k.trim, r[0], r[1], *low, r[2], r[3], *top);
                    last = *top;
                }
                m.check("stair.riser", STEP_RISE, 0.178, true);
                m.check("stair.tread", STEP_TREAD, 0.279, false);
                m.check("stair.width", 2.0 * STEP_HALF, 1.118, false);
                m.check("stair.flight", min(-last, STEP_FLIGHT as f64 * STEP_RISE), 3.658, true);
            }
            None => lost += 1,
        }
    }
    m.frame = was;
    if lost > 0 {
        m.fact("Doors above the ground", format!("{} doors stand above the ground with no free way for steps", lost));
    }
}

/// The stair up to the door of a great tower, one floor up: two flights and
/// a landing half way.
struct Fore {
    /// Where the door stands along the front.
    enter: f64,
    /// Treads and landings of each flight, with their tops.
    flights: [Vec<([f64; 4], f64)>; 2],
    /// Where the lower flight starts, and the way that leads off it.
    foot: V2,
    way: (f64, f64),
}

/// `s` is half the front, which stands at `front`, and `turret` the radius of
/// the towers on its corners. Along the front in one line where it is long
/// enough; else folded back along the front; else folded, straight out.
fn forestair(s: f64, front: f64, turret: f64, sh: f64) -> Fore {
    let half = sh / 2.0;
    let (each, rise) = crate::rules::risers(half, 0.178);
    let (run, w) = (each as f64 * STEP_TREAD, 2.4);
    let (left, last) = (-s + turret + 0.2, s - turret - 1.5);
    let mut up = Vec::new();
    let mut low = Vec::new();
    let step = |i: usize| (i as f64 * STEP_TREAD, (i as f64 + 1.0) * STEP_TREAD, (i as f64 + 1.0) * rise);
    if left + 2.0 * run + 2.8 <= last || left + w + run + 1.3 <= last {
        let line = left + 2.0 * run + 2.8 <= last;
        let enter = max(left + if line { 2.0 * run + 2.8 } else { w + run + 1.3 }, min(last, 0.0));
        let turn = enter - 1.3 - run;
        for i in 0..each {
            let (a, b, z) = step(i);
            up.push(([turn + a, front - w, turn + b, front], half + z));
            low.push((if line { [turn - 1.5 - run + a, front - w, turn - 1.5 - run + b, front] } else { [turn + run - b, front - 2.0 * w, turn + run - a, front - w] }, z));
        }
        up.push(([enter - 1.3, front - w, enter + 1.3, front], sh));
        low.push((if line { [turn - 1.5, front - w, turn, front] } else { [turn - w, front - 2.0 * w, turn, front] }, half));
        let foot = if line { p2(turn - 1.5 - run, front - w / 2.0) } else { p2(turn + run, front - 1.5 * w) };
        return Fore { enter, flights: [up, low], foot, way: (if line { -1.0 } else { 1.0 }, 0.0) };
    }
    // Out from the door, a landing, and back beside it as far as is needed.
    let far = front - w - run;
    for i in 0..each {
        let (a, b, z) = step(i);
        up.push(([-w / 2.0, far + a, w / 2.0, far + b], half + z));
        low.push(([w / 2.0, far + run - b, 1.5 * w, far + run - a], z));
    }
    up.push(([-w / 2.0, front - w, w / 2.0, front], sh));
    low.push(([-w / 2.0, far - w, 1.5 * w, far], half));
    Fore { enter: 0.0, flights: [up, low], foot: p2(1.5 * w - 0.2, front - w / 2.0), way: (1.0, 0.0) }
}

/// A building set on the ground, turned so its front faces `a` less a
/// quarter turn. Returns its top.
fn wing(m: &mut Model, k: &Look, l: &Land, x: f64, y: f64, a: f64, w: f64, d: f64, n: usize, sorts: [u8; 3], rng: &mut Rng) -> f64 {
    let (floor, foot) = l.seat(x, y, a, w / 2.0, d / 2.0);
    let f = m.frame;
    m.frame = turned(f, x, y, floor, cos(a), sin(a));
    let from = m.plan.len();
    let t = hall(m, k, Use::Range, w, d, foot - floor, n, 4.2, sorts, rng);
    l.steps.borrow_mut().push(Steps { frame: m.frame, at: (x, y, a, floor), from: p2(0.0, -d / 2.0), way: (0.0, -1.0), own: (from, m.plan.len()) });
    m.frame = f;
    floor + t
}

/// A tall framed portal with a vaulted recess: the iwan.
fn iwan(m: &mut Model, k: &Look, half: f64, deep: f64, h: f64, foot: f64, _: &mut Rng) {
    let w = half * 1.18;
    let o = Open { u: half, w, sill: -foot, head: h * 0.8 - foot, top: Top::Ogee, fill: Fill::Void };
    let (a, b) = (p2(-half, 0.0), p2(half, 0.0));
    m.wall(Kind::Wall, k.stone, a, b, foot, h - foot, 1.0, &[o]);
    m.archivolt(k.trim, a, b, foot, &o, 0.48, 0.62, half * 0.05);
    let l = along(a, b);
    m.el(Kind::Ornament, "inscription band");
    let e = half * 0.13;
    for u in [half * 0.1, half * 1.9 - e] {
        m.block(k.trim, &l, u, u + e, 0.5, 0.6, 0.3, h * 0.93);
        m.block(Mat::Mosaic, &l, u + e * 0.25, u + e * 0.75, 0.6, 0.63, 0.6, h * 0.9);
    }
    m.block(k.trim, &l, half * 0.1, half * 1.9, 0.5, 0.6, h * 0.86, h * 0.93);
    m.block(Mat::Mosaic, &l, half * 0.16, half * 1.84, 0.6, 0.63, h * 0.875, h * 0.915);
    // The recess: jambs, a back wall with a door, and a vault that closes in.
    m.el(Kind::Wall, "iwan recess");
    for s in [-1.0, 1.0] {
        m.cube(k.stone, min(s * w / 2.0, s * (w / 2.0 + 0.6)), 0.0, foot, max(s * w / 2.0, s * (w / 2.0 + 0.6)), deep, h * 0.8);
    }
    let spring = h * 0.8 - arch_rise(Top::Ogee, w);
    let door = Open { u: w / 2.0, w: min(2.4, w * 0.4), sill: 0.0, head: min(4.4, spring * 0.7), top: Top::Ogee, fill: Fill::Door };
    m.wall(Kind::Wall, k.stone, p2(-w / 2.0, deep), p2(w / 2.0, deep), 0.0, h * 0.8, 0.6, &[door]);
    if k.near {
        m.archivolt(k.trim, p2(-w / 2.0, deep), p2(w / 2.0, deep), 0.0, &door, 0.28, 0.4, 0.3);
        if h > 11.0 {
            m.el(Kind::Window, "screen");
            m.cube(k.trim, -w * 0.17, deep - 0.42, spring * 0.82, w * 0.17, deep - 0.3, spring * 0.82 + w * 0.4);
            m.cube(Mat::Rubber, -w * 0.14, deep - 0.45, spring * 0.84, w * 0.14, deep - 0.4, spring * 0.8 + w * 0.4);
        }
    }
    let n = 16;
    let mut g = Vec::new();
    for i in 0..7 {
        let t = i as f64 / 6.0;
        let s = 1.0 - 0.85 * t * t;
        let mut row = Vec::new();
        for j in 0..n + 1 {
            let u = j as f64 / n as f64 * 2.0 - 1.0;
            row.push(p3(u * w / 2.0 * s, deep * t * 0.96 + 0.3, spring + arch_at(Top::Ogee, w, u) * (0.98 - 0.12 * t)));
        }
        g.push(row);
    }
    m.el(Kind::Vault, "iwan vault");
    m.grid(k.stone, &g, false, 1);
    m.el(Kind::Slab, "threshold");
    m.cube(Mat::FloorStone, -w / 2.0, -1.2, foot, w / 2.0, deep, 0.06);
    m.el(Kind::Ornament, "merlons");
    let n = max(4.0, (half * 2.0 / 1.1).floor()) as usize;
    let sharp = Look { period: 4, ..*k };
    for i in 0..n {
        merlon(m, &sharp, &l, (i as f64 + 0.5) * half * 2.0 / n as f64, 0.8, 0.05, 0.4, h, 0.8);
    }
    for s in [-1.0, 1.0] {
        let x = s * (half + 0.2);
        m.el(Kind::Ornament, "corner shaft");
        m.lathe(k.trim, x, -0.35, &[(0.5, foot), (0.3, 1.0), (0.3, h + 1.6), (0.42, h + 1.8), (0.34, h + 2.3), (0.0, h + 3.2)], 10, 0.0, TAU, 2);
    }
}

/// The main building round the origin. `s` is half its width and `n` its
/// storeys. Returns its top.
fn main(m: &mut Model, k: &Look, sort: usize, s: f64, n: usize, foot: f64, rng: &mut Rng) -> f64 {
    let low = foot;
    match sort {
        0 => {
            let sh = 5.0;
            let h = n as f64 * sh;
            let d = s * 0.86;
            let flat = Look { period: if k.period == 6 || k.period == 8 { k.period } else { 4 }, ..*k };
            let keep = Look { period: k.period, crown: k.crown, ..flat };
            let q = yard(-s, -d, s, d);
            let c = rect(-s + 1.2, -d + 1.2, s - 1.2, d - 1.2);
            m.el(Kind::Footing, "plinth");
            q.loft(m, k.stone, &[(1.5, 1.0, low), (1.0, 1.0, 0.6), (0.0, 1.0, 2.2)]);
            // The way in is one floor up, at the head of the forebuilding.
            let way_in = if n > 1 { 1 } else { 0 };
            let fore = forestair(s, -d, max(2.1, s * 0.22), sh);
            let enter = if n > 1 { fore.enter } else { 0.0 };
            let clear = [-s + 2.4, -d + 2.4, s - 2.4, d - 2.4];
            let hole = lodge::stair_hole(&clear, enter, n);
            let mut floors = Vec::new();
            for f in 0..n {
                let z = f as f64 * sh;
                let sort = if f == 0 { 4 } else if f + 1 == n { 2 } else { 1 };
                let mut lit = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
                m.storey = f as i32;
                m.stand_on(z);
                for i in 0..4 {
                    lit[i] = openings(&keep, along(c[i], c[(i + 1) % 4]).l, sh, sort, false);
                    if i == 0 && f == way_in {
                        lit[i] = pierced(lit[i].clone(), enter + s - 1.2, 1.4, 2.6, arch(&keep));
                    }
                    storey_of(m, &keep, c[i], c[(i + 1) % 4], z, sh, 2.4, sort, &lit[i]);
                    let l = along(c[i], c[(i + 1) % 4]);
                    grain(m, k, &l, l.l, 1.2, z + 0.4, z + sh, rng);
                }
                m.el(Kind::Slab, "floor");
                lodge::floor(m, if f == 0 { Mat::FloorStone } else { Mat::FloorWood }, [-s + 2.0, -d + 2.0, s - 2.0, d - 2.0], z - 0.3, z + 0.02, if f == 0 { &[][..] } else { &hole[..] });
                floors.push(lodge::Floor { z: z + 0.02, h: sh - if f + 1 == n { 0.42 } else { 0.32 }, lit });
                if f == 1 || f + 1 == n {
                    m.el(Kind::Ornament, "string course");
                    q.loft(m, k.trim, &[(0.0, 1.0, z - 0.2), (0.14, 1.0, z - 0.1), (0.14, 1.0, z + 0.05), (0.0, 1.0, z + 0.15)]);
                }
            }
            m.storey = 0;
            // Pilaster buttresses.
            m.el(Kind::Wall, "buttress");
            for i in 0..4 {
                let l = along(c[i], c[(i + 1) % 4]);
                let bays = max(2.0, (l.l / 7.0).floor()) as usize;
                for j in 1..bays {
                    let u = j as f64 * l.l / bays as f64;
                    m.block(k.stone, &l, u - 0.7, u + 0.7, 1.1, 1.65, low, h - 1.6);
                    m.hexa(k.trim, [l.at(u - 0.75, 1.72, h - 1.6), l.at(u + 0.75, 1.72, h - 1.6), l.at(u + 0.75, 1.1, h - 1.6), l.at(u - 0.75, 1.1, h - 1.6),
                        l.at(u - 0.7, 1.2, h - 0.8), l.at(u + 0.7, 1.2, h - 0.8), l.at(u + 0.7, 1.1, h - 0.8), l.at(u - 0.7, 1.1, h - 0.8)]);
                }
            }
            // The forebuilding: a stair along the front to a first-floor door.
            if n > 1 {
                for f in fore.flights.iter() {
                    m.el(Kind::Stair, "forebuilding stair");
                    for (r, z) in f.iter() {
                        m.cube(k.trim, r[0], r[1], low, r[2], r[3], *z);
                    }
                }
                let (each, rise) = crate::rules::risers(sh / 2.0, 0.178);
                m.check("stair.riser", rise, 0.178, true);
                m.check("stair.tread", STEP_TREAD, 0.279, false);
                m.check("stair.width", 2.4, 1.118, false);
                m.check("stair.flight", each as f64 * rise, 3.658, true);
            }
            m.el(Kind::Door, "keep door");
            let x = enter;
            let l = Line { o: p2(x, -d), dx: 1.0, dy: 0.0, l: 1.0 };
            for e in [-1.0, 0.75] {
                m.block(k.trim, &l, e, e + 0.25, 0.0, 0.3, way_in as f64 * sh, way_in as f64 * sh + 3.1);
            }
            m.block(k.trim, &l, -1.0, 1.0, 0.0, 0.3, way_in as f64 * sh + 2.7, way_in as f64 * sh + 3.1);
            lodge::lodge(m, &lodge::Shell { r: clear, c: [-s + 1.2, -d + 1.2, s - 1.2, d - 1.2], floors, wall: k.stone, trim: k.trim, door: (way_in, enter, 1.4), back: None }, Use::Tower, fit(k), 0.6);
            let t = crown(m, &keep, k.crown % 2, &q, h, rng);
            let roof_ = roof_over(m, k, s * 1.3, d * 1.3, h + 0.4, rng);
            let mut best = max(t, roof_);
            for (i, p) in [p2(-s, -d), p2(s, -d), p2(s, d), p2(-s, d)].iter().enumerate() {
                let up = h + 4.5 + if i == 2 { 3.0 } else { 0.0 };
                let top = tower(m, k, if k.tower == 6 { 4 } else { k.tower }, k.crown, p.x, p.y, max(2.1, s * 0.22), low, 0.0, up, angle(p.y, p.x), &Vec::new(), rng);
                best = max(best, top);
            }
            best
        }
        1 => {
            let h = n as f64 * 5.4 + 4.0;
            let sort = if k.tower == 6 { 0 } else { k.tower };
            m.el(Kind::Footing, "talus");
            ring(sort, 0.0, 0.0, s * 0.8, -PI / 2.0).loft(m, k.stone, &[(4.0, 1.0, low), (3.2, 1.0, 0.8), (0.0, 1.0, 5.5)]);
            let t = tower(m, k, sort, k.crown, 0.0, 0.0, s * 0.8, low, 2.0, h, -PI / 2.0, &Vec::new(), rng);
            let u = tower(m, k, sort, k.crown, s * 0.72, s * 0.5, max(1.8, s * 0.22), low, 0.0, h + 4.0, 0.6, &Vec::new(), rng);
            max(t, u)
        }
        2 => {
            // The hall lies across, and the chapel ends in an apse.
            let sorts = if k.period == 1 || k.period == 0 { [1, 5, 5] } else { [1, 2, 2] };
            let f = m.frame;
            m.frame = turned(f, -s * 0.35, 0.0, 0.0, 1.0, 0.0);
            let a = hall(m, k, Use::Hall, s * 1.5, s * 0.95, low, max(2.0, n as f64 * 0.6) as usize, 5.6, sorts, rng);
            m.frame = turned(f, s * 0.75, -s * 0.1, 0.0, 1.0, 0.0);
            let b = chapel(m, k, s * 0.62, s * 1.7, low, 9.0 + n as f64, rng);
            m.frame = f;
            let t = tower(m, k, if k.tower == 6 { 4 } else { k.tower }, k.crown, s * 0.42, s * 0.62, max(2.2, s * 0.2), low, 0.0, max(a, b) + 2.0, PI / 2.0, &Vec::new(), rng);
            max(t, max(a, b))
        }
        3 => {
            // Tall and narrow, with a stair tower, turrets and an oriel.
            let n = max(4.0, n as f64) as usize;
            let (w, d) = (s * 2.1, s * 0.98);
            let t = hall(m, k, Use::Hall, w, d, low, n, 4.3, [4, 2, 2], rng);
            let h = n as f64 * 4.3;
            for x in [-w / 2.0, w / 2.0] {
                for y in [-d / 2.0, d / 2.0] {
                    let q = Ring { x, y, r: max(1.2, s * 0.13), p: Vec::new() };
                    let z = h * 0.6;
                    m.el(Kind::Wall, "corner turret");
                    q.loft(m, k.trim, &[(0.0, 0.05, z - 2.4), (0.0, 0.55, z - 1.3), (0.0, 1.0, z)]);
                    q.loft(m, k.stone, &[(0.0, 1.0, z), (0.0, 1.0, h + 3.2)]);
                    for j in 0..3 {
                        for a in [0.0, 1.57, 3.14, 4.71] {
                            let l = q.face(a, 0.0);
                            m.block(Mat::Rubber, &l, -0.2, 0.2, -0.05, 0.02, z + 1.2 + j as f64 * 3.6, z + 2.6 + j as f64 * 3.6);
                        }
                    }
                    crown(m, k, if k.crown < 2 || k.crown == 8 { 2 } else { k.crown }, &q, h + 3.2, rng);
                }
            }
            let f = m.frame;
            m.frame = turned(f, w * 0.2, -d / 2.0 - 0.7, h - 4.3 * 2.0, 1.0, 0.0);
            m.el(Kind::Window, "oriel");
            let q = yard(-1.9, -0.9, 1.9, 0.9);
            q.loft(m, k.trim, &[(0.0, 0.1, -2.6), (0.0, 0.7, -1.0), (0.0, 1.0, 0.0)]);
            let c = rect(-1.8, -0.8, 1.8, 0.8);
            for j in 0..2 {
                for i in [0usize, 1, 3] {
                    let o = if i == 0 { vec![Open { u: 1.0, w: 1.1, sill: 0.8, head: 3.2, top: arch(k), fill: Fill::Window(2, 3) }, Open { u: 2.6, w: 1.1, sill: 0.8, head: 3.2, top: arch(k), fill: Fill::Window(2, 3) }] } else { vec![Open { u: 0.8, w: 0.8, sill: 0.8, head: 3.2, top: arch(k), fill: Fill::Window(1, 3) }] };
                    m.wall(Kind::Wall, k.trim, c[i], c[(i + 1) % 4], j as f64 * 3.8, 3.8, 0.25, &o);
                }
            }
            crown(m, k, 2, &q, 7.6, rng);
            m.frame = f;
            let u = tower(m, k, if k.tower == 6 { 4 } else { k.tower }, k.crown, -w * 0.18, d / 2.0 + s * 0.12, s * 0.27, low, 0.0, h + 16.0, PI / 2.0, &Vec::new(), rng);
            max(t, u)
        }
        4 => {
            // A chamfered cube with an iwan on each face and two tiers of
            // niches beside it, a drum, and a pointed dome among kiosks.
            let h = s * 1.12;
            let c = s * 0.24;
            let i = s * 0.42;
            for q in 0..4 {
                let f = m.seat(0.0, 0.0, 0.0, q as u8);
                m.frame.x += 0.0;
                let g = m.frame;
                m.frame = turned(g, 0.0, -s, 0.0, 1.0, 0.0);
                iwan(m, k, i, s * 0.3, h * 1.16, low, rng);
                m.frame = g;
                for e in [-1.0, 1.0] {
                    let (a, b) = if e < 0.0 { (p2(-s + c, -s + 0.4), p2(-i - 0.1, -s + 0.4)) } else { (p2(i + 0.1, -s + 0.4), p2(s - c, -s + 0.4)) };
                    niches(m, k, a, b, low, h, s * 0.12);
                }
                niches(m, k, p2(s - c, -s + 0.4), p2(s - 0.4, -s + c), low, h, s * 0.1);
                m.frame = f;
            }
            m.el(Kind::Slab, "roof");
            let q = Ring { x: 0.0, y: 0.0, r: s, p: vec![p2(-s + c, -s + 0.3), p2(s - c, -s + 0.3), p2(s - 0.3, -s + c), p2(s - 0.3, s - c), p2(s - c, s - 0.3), p2(-s + c, s - 0.3), p2(-s + 0.3, s - c), p2(-s + 0.3, -s + c)] };
            q.loft(m, k.stone, &[(0.0, 1.0, h - 0.4), (0.25, 1.0, h - 0.2), (0.25, 1.0, h), (0.0, 0.0, h + 0.1)]);
            let r = s * 0.46;
            let seg = if k.near { 48 } else { 16 };
            m.el(Kind::Wall, "drum");
            m.lathe(k.stone, 0.0, 0.0, &[(r * 1.05, h), (r * 1.05, h + r * 0.1), (r * 0.97, h + r * 0.14), (r * 0.97, h + r * 0.62), (r * 1.06, h + r * 0.68), (r * 1.06, h + r * 0.76), (r * 0.98, h + r * 0.8)], seg, 0.0, TAU, 2);
            m.lathe(Mat::Mosaic, 0.0, 0.0, &[(r * 0.985, h + r * 0.44), (r * 0.985, h + r * 0.56)], seg, 0.0, TAU, 2);
            let z = h + r * 0.78;
            let top = bulb(m, k, z, r, seg);
            m.lathe(k.trim, 0.0, 0.0, &[(r * 0.3, top - r * 0.2), (r * 0.16, top - r * 0.06), (0.0, top)], seg, 0.0, TAU, 1);
            finial(m, k, 0.0, 0.0, top - 0.1, r * 0.32);
            for a in [-1.0, 1.0] {
                for b in [-1.0, 1.0] {
                    kiosk(m, k, a * s * 0.62, b * s * 0.62, h + 0.1, s * 0.17, rng);
                }
            }
            top + r * 0.6
        }
        5 => {
            // A square core, half domes to front and back, quarter domes,
            // great buttresses and a ring of windows under the dome.
            let r = s * 0.56;
            let h = s * 0.95;
            let seg = if k.near { 56 } else { 18 };
            let cap = if matches!(k.cover, Mat::ClayTile | Mat::GlazedTile) { Mat::Concrete } else { k.cover };
            let plain = Look { period: 7, crown: 0, ..*k };
            let f = m.frame;
            let body = |m: &mut Model, x: f64, y: f64, w: f64, d: f64, h: f64, rng: &mut Rng| {
                m.frame = turned(f, x, y, 0.0, 1.0, 0.0);
                let c = rect(-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
                let floors = max(1.0, (h / 5.0).floor()) as usize;
                for i in 0..4 {
                    for j in 0..floors {
                        storey(m, &plain, c[i], c[(i + 1) % 4], j as f64 * h / floors as f64 + if j == 0 { low } else { 0.0 }, h / floors as f64 - if j == 0 { low } else { 0.0 }, 1.0, if j == 0 { 0 } else { 2 }, false);
                    }
                    let l = along(c[i], c[(i + 1) % 4]);
                    grain(m, k, &l, l.l, 0.5, 0.5, h - 0.5, rng);
                }
                m.el(Kind::Roof, "lead roof");
                yard(-w / 2.0, -d / 2.0, w / 2.0, d / 2.0).loft(m, cap, &[(0.5, 1.0, h), (0.9, 1.0, h), (0.9, 1.0, h + 0.25), (0.0, 0.0, h + 0.9)]);
                m.frame = f;
            };
            body(m, 0.0, 0.0, s * 2.0, s * 2.0, h * 0.62, rng);
            body(m, 0.0, 0.0, s * 1.3, s * 1.3, h * 1.12, rng);
            for e in [-1.0, 1.0] {
                // The half domes along the axis.
                m.el(Kind::Vault, "half dome");
                let (a0, a1) = if e < 0.0 { (-PI, 0.0) } else { (0.0, PI) };
                let rows: Vec<(f64, f64)> = (0..9).map(|i| (r * cos(i as f64 / 8.0 * PI / 2.0), h * 0.8 + r * 0.82 * sin(i as f64 / 8.0 * PI / 2.0))).collect();
                m.lathe(cap, 0.0, e * s * 0.62, &rows, seg / 2, a0, a1, 1);
                m.lathe(k.stone, 0.0, e * s * 0.62, &[(r * 1.02, h * 0.6), (r * 1.02, h * 0.8), (r * 1.06, h * 0.82), (r * 0.98, h * 0.84)], seg / 2, a0, a1, 2);
                for i in 0..5 {
                    let a = a0 + (i as f64 + 0.5) / 5.0 * PI;
                    let l = Line { o: p2(r * 1.02 * cos(a), e * s * 0.62 + r * 1.02 * sin(a)), dx: -sin(a), dy: cos(a), l: 1.0 };
                    m.block(Mat::Rubber, &l, -0.5, 0.5, -0.1, 0.03, h * 0.64, h * 0.76);
                }
                for g in [-1.0, 1.0] {
                    let rows: Vec<(f64, f64)> = (0..7).map(|i| (r * 0.46 * cos(i as f64 / 6.0 * PI / 2.0), h * 0.62 + r * 0.4 * sin(i as f64 / 6.0 * PI / 2.0))).collect();
                    m.el(Kind::Vault, "small dome");
                    m.lathe(cap, g * s * 0.72, e * s * 0.72, &rows, seg / 2, 0.0, TAU, 1);
                }
                // Buttress towers on the flanks, stepping back as they rise.
                for g in [-1.0, 1.0] {
                    m.el(Kind::Wall, "great buttress");
                    let (x, y) = (g * s * 0.5, e * s * 0.98);
                    for j in 0..3 {
                        let q = j as f64;
                        m.cube(k.stone, x - s * 0.11, y - s * (0.2 - 0.05 * q), if j == 0 { low } else { 0.0 }, x + s * 0.11, y + s * (0.2 - 0.05 * q), h * (0.7 + 0.16 * q));
                    }
                    m.cube(cap, x - s * 0.13, y - s * 0.12, h * 1.02, x + s * 0.13, y + s * 0.12, h * 1.06);
                }
            }
            m.el(Kind::Wall, "drum");
            let z = h * 1.12;
            m.lathe(k.stone, 0.0, 0.0, &[(r * 1.12, z), (r * 1.12, z + r * 0.1), (r, z + r * 0.12), (r, z + r * 0.42)], seg, 0.0, TAU, 2);
            for i in 0..if k.near { 32 } else { 12 } {
                let a = i as f64 / if k.near { 32.0 } else { 12.0 } * TAU;
                let l = Line { o: p2(r * cos(a), r * sin(a)), dx: -sin(a), dy: cos(a), l: 1.0 };
                let w = r * 0.055;
                m.block(k.stone, &l, -w * 1.75 - w * 0.5, -w * 1.75 + w * 0.5, -0.1, r * 0.1, z + r * 0.1, z + r * 0.44);
                m.block(Mat::Rubber, &l, -w, w, -0.1, 0.03, z + r * 0.15, z + r * 0.38);
            }
            m.el(Kind::Vault, "great dome");
            let rows: Vec<(f64, f64)> = (0..15).map(|i| (r * 1.03 * cos(i as f64 / 14.0 * PI / 2.0), z + r * 0.42 + r * 0.66 * sin(i as f64 / 14.0 * PI / 2.0))).collect();
            m.lathe(cap, 0.0, 0.0, &rows, seg, 0.0, TAU, 1);
            finial(m, k, 0.0, 0.0, z + r * 1.08, max(1.0, r * 0.16));
            z + r * 1.4
        }
        6 => tenshu(m, k, s, n, low, 0.5, rng),
        7 => {
            let (w, d) = (s * 2.0, s * 1.7);
            let n = limit(n as f64, 2.0, 5.0) as usize;
            let grand = Look { period: if k.period < 4 { k.period } else { 2 }, ..*k };
            let h = block(m, &grand, Use::State, w, d, low, n, 5.0, [2, 2, 2], rng);
            let cover = if k.cover == Mat::Marble || k.cover == Mat::Gold { Mat::Slate } else { k.cover };
            // A large block has steep roofs round a terrace, a small one
            // has a hipped roof.
            let large = s > 18.0;
            let into = if large { d * 0.17 } else { 0.0 };
            let deck = h + if large { into * 1.7 } else { 0.0 };
            if large {
                let q = yard(-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
                m.el(Kind::Roof, "steep roof");
                q.loft(m, cover, &[(0.45, 1.0, h - 0.05), (0.45, 1.0, h + 0.12), (-into, 1.0, deck)]);
                dormers(m, &grand, cover, w / 2.0, d / 2.0, h, 1.7);
                m.el(Kind::Slab, "roof terrace");
                m.cube(Mat::Paving, -w / 2.0 + into - 0.1, -d / 2.0 + into - 0.1, deck - 0.3, w / 2.0 - into + 0.1, d / 2.0 - into + 0.1, deck);
                m.el(Kind::Wall, "terrace parapet");
                yard(-w / 2.0 + into, -d / 2.0 + into, w / 2.0 - into, d / 2.0 - into).band(m, k.trim, -0.3, 0.05, deck - 0.1, deck + 1.1, &Vec::new());
            } else {
                roof(m, &grand, w, d, h, rng);
            }
            let r = s * 0.36;
            let mut best = h;
            for x in [-w / 2.0, w / 2.0] {
                for y in [-d / 2.0, d / 2.0] {
                    let t = tower(m, k, if k.tower == 6 { 0 } else { k.tower }, k.crown, x, y, r, low, 0.0, h + 1.4, angle(y, x), &Vec::new(), rng);
                    best = max(best, t);
                }
            }
            if !large {
                return best;
            }
            // The lantern stands over the great stair, among turrets.
            let z = deck + r * 0.9;
            let c = r * 0.62;
            m.el(Kind::Ornament, "lantern");
            m.lathe(k.stone, 0.0, 0.0, &[(c * 1.5, deck), (c * 1.5, z), (c * 1.7, z + 0.3), (c * 1.7, z + 0.6), (c, z + 0.6)], 8, 0.0, TAU, 0);
            for i in 0..8 {
                let a = (i as f64 + 0.5) / 8.0 * TAU;
                m.drum(k.trim, c * 1.25 * cos(a), c * 1.25 * sin(a), 0.24, z + 0.6, z + c * 2.0, 10);
                m.bar(k.trim, p3(c * 1.5 * cos(a), c * 1.5 * sin(a), z + c * 2.1), p3(c * 0.6 * cos(a), c * 0.6 * sin(a), z + c * 3.4), 0.24, 0.3);
            }
            m.lathe(k.trim, 0.0, 0.0, &[(c * 1.1, z + c * 1.95), (c * 1.42, z + c * 2.05), (c * 1.42, z + c * 2.18), (c * 0.95, z + c * 2.25), (c * 0.7, z + c * 2.5), (c * 0.62, z + c * 3.4), (c * 0.85, z + c * 3.5), (c * 0.5, z + c * 4.0), (0.0, z + c * 5.0)], 16, 0.0, TAU, 2);
            finial(m, k, 0.0, 0.0, z + c * 4.95, 1.2);
            for i in 0..6 {
                let a = (i as f64 + 0.5) / 6.0 * TAU;
                let q = Ring { x: s * 0.6 * cos(a), y: s * 0.46 * sin(a), r: s * 0.07, p: Vec::new() };
                m.el(Kind::Wall, "roof turret");
                q.loft(m, k.stone, &[(0.0, 1.0, deck), (0.0, 1.0, deck + d * 0.17)]);
                for j in 0..4 {
                    let l = q.face(j as f64 * PI / 2.0 - PI / 2.0, 0.0);
                    m.block(Mat::Rubber, &l, -0.25, 0.25, -0.05, 0.02, deck + d * 0.17 - 2.6, deck + d * 0.17 - 0.7);
                }
                crown(m, k, 2, &q, deck + d * 0.17, rng);
            }
            for i in 0..14 {
                let a = (i as f64 + 0.2) / 14.0 * TAU;
                let (x, y) = (s * 0.7 * cos(a), s * 0.52 * sin(a));
                let t = deck + d * (0.12 + 0.16 * rng.unit());
                m.el(Kind::Ornament, "tall chimney");
                m.cube(k.stone, x - 0.75, y - 0.45, deck - 0.1, x + 0.75, y + 0.45, t);
                m.cube(Mat::Slate, x - 0.55, y - 0.48, t - 1.9, x + 0.55, y + 0.48, t - 0.7);
                m.cube(k.trim, x - 0.95, y - 0.65, t, x + 0.95, y + 0.65, t + 0.3);
                m.cube(k.trim, x - 0.6, y - 0.35, t + 0.3, x + 0.6, y + 0.35, t + 1.0);
                m.lathe(k.trim, x, y, &[(0.55, t + 1.0), (0.0, t + 1.7)], 4, 0.78, 0.78 + TAU, 0);
            }
            max(best, z + c * 5.0 + 2.0)
        }
        8 => {
            // Eight chapels, high ones on the axes, round a tent spire.
            let h = 5.0 * n as f64 + 6.0;
            m.el(Kind::Footing, "podium");
            let q = ring(4, 0.0, 0.0, s * 1.1, 0.0);
            q.loft(m, k.stone, &[(0.4, 1.0, low), (0.2, 1.0, 0.4), (0.0, 1.0, 3.6), (0.3, 1.0, 3.8), (0.3, 1.0, 4.0), (0.0, 0.0, 4.05)]);
            for i in 0..8 {
                let (a, b) = (q.p[i], q.p[(i + 1) % 8]);
                arcade(m, k, p2(a.x * 1.09, a.y * 1.09), p2(b.x * 1.09, b.y * 1.09), 0.0, 4.0);
            }
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU + PI / 8.0;
                let (big, x, y) = (i % 2 == 0, s * 0.72 * cos(a), s * 0.72 * sin(a));
                let r = if big { s * 0.29 } else { s * 0.24 };
                let z = h * if big { 0.72 } else { 0.5 } * rng.range(0.94, 1.08);
                let c = ring(if big { 4 } else { 1 }, x, y, r, a);
                m.el(Kind::Wall, "chapel");
                c.loft(m, k.stone, &[(0.0, 1.0, 3.9), (0.0, 1.0, z)]);
                for q in [0.5, 0.86] {
                    let b = lerp(3.9, z, q);
                    c.loft(m, k.trim, &[(0.0, 1.0, b), (0.16, 1.0, b + 0.12), (0.16, 1.0, b + 0.5), (0.3, 1.0, b + 0.6), (0.3, 1.0, b + 0.75), (0.0, 1.0, b + 0.85)]);
                }
                gables(m, k, &c, z, r);
                let up = z + r * 1.0;
                m.drum(k.stone, x, y, r * 0.62, z, up + r * 0.7, 24);
                m.lathe(k.trim, x, y, &[(r * 0.62, up + r * 0.5), (r * 0.78, up + r * 0.62), (r * 0.78, up + r * 0.7), (r * 0.6, up + r * 0.75)], 24, 0.0, TAU, 2);
                for j in 0..6 {
                    let b = j as f64 / 6.0 * TAU;
                    let l = Line { o: p2(x + r * 0.62 * cos(b), y + r * 0.62 * sin(b)), dx: -sin(b), dy: cos(b), l: 1.0 };
                    m.block(Mat::Rubber, &l, -r * 0.07, r * 0.07, -0.05, 0.02, up - r * 0.1, up + r * 0.4);
                }
                onion(m, k, x, y, up + r * 0.72, r * 0.86, rng);
                for j in 0..if k.near { 4 } else { 0 } {
                    let l = c.face(a + (j as f64 - 1.5) * PI / 4.0 + 0.01, 0.0);
                    m.block(k.trim, &l, -0.6, 0.6, -0.05, 0.12, 5.6, z - 1.0);
                    m.block(Mat::Rubber, &l, -0.3, 0.3, 0.1, 0.14, 6.4, min(z - 1.6, 9.0));
                }
            }
            let c = ring(4, 0.0, 0.0, s * 0.38, 0.0);
            m.el(Kind::Wall, "tent tower");
            c.loft(m, k.stone, &[(0.0, 1.0, 3.9), (0.0, 1.0, h * 0.82)]);
            gables(m, k, &c, h * 0.82, s * 0.38);
            gables(m, k, &ring(4, 0.0, 0.0, s * 0.32, 0.4), h * 0.82 + s * 0.2, s * 0.27);
            let z = h * 0.82 + s * 0.4;
            m.el(Kind::Roof, "tent roof");
            let t = z + s * 0.95;
            let e = ring(4, 0.0, 0.0, s * 0.3, 0.0);
            e.loft(m, k.stone, &[(0.0, 1.0, h * 0.8), (0.0, 1.0, z), (0.2, 1.0, z + 0.2), (0.0, 0.94, z + 0.4), (0.0, 0.26, t)]);
            for i in 0..8 {
                let p = e.p[i];
                m.bar(k.trim, p3(p.x * 0.95, p.y * 0.95, z + 0.4), p3(p.x * 0.27, p.y * 0.27, t), 0.22, 0.22);
            }
            m.drum(k.stone, 0.0, 0.0, s * 0.065, t, t + s * 0.14, 16);
            onion(m, &Look { colours: false, cover: Mat::Gold, metal: Mat::Gold, ..*k }, 0.0, 0.0, t + s * 0.14, s * 0.085, rng)
        }
        9 => {
            let f = m.frame;
            let mut best = 0.0;
            let tib = Look { period: 8, ..*k };
            for (i, q) in [(-0.62, 0.0, 0.74, 0.8, 0.72), (0.62, 0.0, 0.74, 0.8, 0.78), (0.0, 0.08, 0.72, 0.9, 1.0)].iter().enumerate() {
                let h = 4.0 * max(3.0, n as f64) * q.4;
                m.frame = turned(f, q.0 * s, q.1 * s, 0.0, 1.0, 0.0);
                let red = i == 2;
                let t = battered(m, &Look { stone: if red { Mat::RedPaint } else { k.stone }, ..tib }, q.2 * s, q.3 * s, low, h, rng);
                best = max(best, t);
                if red {
                    for x in [-0.2, 0.2] {
                        let c = x * s;
                        m.song_roof(Mat::Gold, c - s * 0.16, -s * 0.2, c + s * 0.16, s * 0.2, h + 4.2, 0.36, 0.5, 0.0);
                        m.el(Kind::Wall, "roof chapel");
                        m.cube(Mat::RedPaint, c - s * 0.12, -s * 0.15, h, c + s * 0.12, s * 0.15, h + 4.2);
                    }
                    best = max(best, h + 7.0);
                }
            }
            m.frame = f;
            best
        }
        10 => {
            // Nave and aisles, transepts, an apse, buttresses and a spire.
            let h = 7.0 + n as f64 * 2.2;
            let f = m.frame;
            let t = chapel(m, k, s * 0.62, s * 2.3, low, h, rng);
            for e in [-1.0, 1.0] {
                m.frame = turned(f, e * s * 0.46, 0.0, 0.0, 1.0, 0.0);
                m.el(Kind::Wall, "aisle");
                let q = yard(-s * 0.17, -s * 1.1, s * 0.17, s * 0.7);
                q.loft(m, k.stone, &[(0.2, 1.0, low), (0.0, 1.0, 0.5)]);
                let c = rect(-s * 0.17 + 0.4, -s * 1.1 + 0.4, s * 0.17 - 0.4, s * 0.7 - 0.4);
                for i in 0..4 {
                    storey(m, k, c[i], c[(i + 1) % 4], 0.0, h * 0.5, 0.8, if i % 2 == 1 { 5 } else { 0 }, false);
                }
                let (a, b) = (-e * s * 0.17, e * (s * 0.17 + 0.4));
                m.el(Kind::Roof, "aisle roof");
                let (y0, y1) = (-s * 1.1, s * 0.7);
                let v = |x: f64, y: f64, z: f64| p3(x, y, z);
                let (p, q, zp, zq) = if a < b { (a, b, h * 0.72, h * 0.5) } else { (b, a, h * 0.5, h * 0.72) };
                m.hexa(k.cover, [v(p, y0, zp - 0.2), v(q, y0, zq - 0.2), v(q, y1, zq - 0.2), v(p, y1, zp - 0.2), v(p, y0, zp), v(q, y0, zq), v(q, y1, zq), v(p, y1, zp)]);
                m.frame = f;
                // Flying buttresses with pinnacles.
                for i in 0..6 {
                    let y = lerp(-s, s * 0.62, i as f64 / 5.0);
                    let x = e * (s * 0.63 + 0.9);
                    m.el(Kind::Wall, "flying buttress");
                    m.cube(k.stone, x - 0.8, y - 0.4, low, x + 0.8, y + 0.4, h * 0.62);
                    m.lathe(k.trim, x, y, &[(0.55, h * 0.62), (0.55, h * 0.74), (0.7, h * 0.75), (0.0, h * 1.0)], 4, 0.78, 0.78 + TAU, 0);
                    m.bar(k.trim, p3(x, y, h * 0.62), p3(e * s * 0.31, y, h * 0.88), 0.4, 0.55);
                }
                let g = turned(f, e * s * 0.5, s * 0.35, 0.0, 1.0, 0.0);
                m.frame = g;
                m.el(Kind::Wall, "transept");
                let c = rect(-s * 0.32, -s * 0.24, s * 0.32, s * 0.24);
                for i in 0..4 {
                    storey(m, k, c[i], c[(i + 1) % 4], low, h - low, 0.8, 5, false);
                }
                let pitched = Look { period: if k.period < 2 { k.period } else { 1 }, ..*k };
                m.gable(if k.cover == Mat::Gold || k.cover == Mat::Marble { Mat::Slate } else { k.cover }, k.stone, -s * 0.32 - 0.4, -s * 0.24 - 0.4, s * 0.32 + 0.4, s * 0.24 + 0.4, h, if pitched.period == 1 { 1.5 } else { 1.05 }, 0.3, 0.2);
                m.frame = f;
            }
            let u = tower(m, k, if k.tower == 6 { 4 } else if k.tower == 0 { 1 } else { k.tower }, if matches!(k.crown, 0 | 1 | 3 | 8) { 6 } else { k.crown }, 0.0, s * 0.35, s * 0.19, 0.0, h * 0.6, h + s * 0.7 + 6.0, -PI / 2.0, &Vec::new(), rng);
            max(t, u)
        }
        _ => hall(m, k, Use::Hall, s * 1.8, min(s * 0.9, 11.0), low, 1, 6.0, [5, 5, 5], rng),
    }
}

/// A roof standing inside the parapet of a keep.
fn roof_over(m: &mut Model, k: &Look, w: f64, d: f64, z: f64, rng: &mut Rng) -> f64 {
    if k.period == 4 || k.period == 8 || k.cover == Mat::Marble {
        return z;
    }
    let plain = Look { near: false, period: if k.period < 2 { 2 } else { k.period }, ..*k };
    roof(m, &plain, w, d, z, rng)
}

/// Two tiers of pointed niches in a panel of wall.
fn niches(m: &mut Model, k: &Look, a: V2, b: V2, foot: f64, h: f64, deep: f64) {
    let l = along(a, b);
    if l.l < 1.0 {
        return;
    }
    let w = l.l * 0.62;
    for j in 0..2 {
        let z = j as f64 * h / 2.0;
        let sink = if j == 0 { foot } else { 0.0 };
        let o = Open { u: l.l / 2.0, w, sill: 0.4 - sink, head: h * 0.43 - sink, top: Top::Ogee, fill: Fill::Void };
        m.wall(Kind::Wall, k.stone, a, b, z + sink, h / 2.0 - sink, 0.8, &[o]);
        m.archivolt(k.trim, a, b, z + sink, &o, 0.38, 0.48, w * 0.06);
        m.el(Kind::Ornament, "panel");
        for u in [l.l * 0.08, l.l * 0.9] {
            m.block(k.trim, &l, u, u + l.l * 0.03, 0.4, 0.46, z + 0.5, z + h * 0.47);
        }
        m.block(k.trim, &l, l.l * 0.08, l.l * 0.93, 0.4, 0.46, z + h * 0.455, z + h * 0.475);
        m.el(Kind::Wall, "niche");
        // Five sides that close the recess.
        let q = [l.flat(l.l / 2.0 - w / 2.0, -0.4), l.flat(l.l / 2.0 - w * 0.28, -deep), l.flat(l.l / 2.0 + w * 0.28, -deep), l.flat(l.l / 2.0 + w / 2.0, -0.4)];
        for i in 0..3 {
            m.quad(k.stone, p3(q[i].x, q[i].y, z + sink), p3(q[i + 1].x, q[i + 1].y, z + sink), p3(q[i + 1].x, q[i + 1].y, z + h * 0.46), p3(q[i].x, q[i].y, z + h * 0.46));
        }
        let c = Line { o: l.flat(l.l / 2.0, -deep), dx: l.dx, dy: l.dy, l: 1.0 };
        m.block(Mat::Rubber, &c, -w * 0.13, w * 0.13, 0.0, 0.05, z + 0.5, z + h * 0.24);
        m.block(k.trim, &c, -w * 0.18, w * 0.18, 0.0, 0.08, z + h * 0.24, z + h * 0.255);
    }
}

/// A dome that swells over its drum and ends in a point.
fn bulb(m: &mut Model, k: &Look, z: f64, r: f64, seg: usize) -> f64 {
    m.el(Kind::Vault, "pointed dome");
    let mut rows = Vec::new();
    for i in 0..25 {
        let t = i as f64 / 24.0;
        let w = if t < 0.28 { lerp(0.97, 1.13, sin(t / 0.28 * PI / 2.0)) } else {
            let u = (t - 0.28) / 0.72;
            1.13 * root(max(0.0, 1.0 - u * u)) * (1.0 - 0.2 * u * u)
        };
        rows.push((r * w, z + r * 1.62 * t));
    }
    let mat = if matches!(k.cover, Mat::ClayTile | Mat::Slate) { k.trim } else { k.cover };
    m.lathe(mat, 0.0, 0.0, &rows, seg, 0.0, TAU, 1);
    z + r * 1.62
}

/// Rows of round gables that step in under a drum.
fn gables(m: &mut Model, k: &Look, q: &Ring, z: f64, r: f64) {
    m.el(Kind::Ornament, "stepped gables");
    for t in 0..2 {
        let g = -(t as f64) * r * 0.2;
        let e = q.edge(g);
        for i in 0..e.len() {
            let l = along(e[i], e[(i + 1) % e.len()]);
            let n = if q.p.len() == 4 { 2 } else { 1 };
            for j in 0..n {
                let w = l.l / n as f64;
                let u = (j as f64 + 0.5) * w;
                let b = z + t as f64 * r * 0.34;
                for i in 0..8 {
                    let (p, s) = (i as f64 / 4.0 - 1.0, (i + 1) as f64 / 4.0 - 1.0);
                    let at = |x: f64, v: f64, y: f64| l.at(u + x * w * 0.5, v, b + y);
                    let (hp, hs) = (arch_at(Top::Ogee, w, p), arch_at(Top::Ogee, w, s));
                    m.hexa(if t == 0 { k.trim } else { k.stone }, [at(p, 0.05, 0.0), at(s, 0.05, 0.0), at(s, -r * 0.22, 0.0), at(p, -r * 0.22, 0.0),
                        at(p, 0.05, hp + 0.02), at(s, 0.05, hs + 0.02), at(s, -r * 0.22, hs + 0.02), at(p, -r * 0.22, hp + 0.02)]);
                }
            }
        }
    }
    q.loft(m, k.stone, &[(-r * 0.12, 1.0, z), (-r * 0.3, 1.0, z + r * 0.7), (0.0, 0.0, z + r * 0.75)]);
}

/// A tall single room with traceried windows, an apse and a bell turret.
fn chapel(m: &mut Model, k: &Look, w: f64, d: f64, foot: f64, h: f64, rng: &mut Rng) -> f64 {
    let (x, y0, y1) = (w / 2.0, -d / 2.0, d / 2.0 - w / 2.0);
    let c = rect(-x + 0.45, y0 + 0.45, x - 0.45, y1);
    m.el(Kind::Footing, "plinth");
    yard(-x, y0, x, y1).loft(m, k.stone, &[(0.4, 1.0, foot), (0.15, 1.0, 0.5), (0.0, 1.0, 0.7)]);
    for i in [0usize, 1, 3] {
        if i == 0 {
            // The front has a deep door under a rose window.
            let l = along(c[0], c[1]);
            let door_ = Open { u: l.l / 2.0, w: min(2.6, l.l * 0.4), sill: 0.0, head: min(4.6, h * 0.45), top: if arch(k) == Top::Flat { Top::Round } else { arch(k) }, fill: Fill::Door };
            m.wall(Kind::Wall, k.stone, c[0], c[1], 0.0, h, 0.9, &[door_]);
            for j in 0..3 {
                m.archivolt(k.trim, c[0], c[1], 0.0, &door_, 0.44, 0.56 + j as f64 * 0.12, 0.2 + j as f64 * 0.18);
            }
            m.el(Kind::Window, "rose window");
            let r = min(l.l * 0.26, h * 0.16);
            let at = l.at(l.l / 2.0, 0.5, h - r * 1.4);
            let n = 24;
            for i in 0..n {
                let (a, b) = (i as f64 / n as f64 * TAU, (i as f64 + 1.0) / n as f64 * TAU);
                let p = |g: f64, r: f64, v: f64| p3(at.x + l.dx * cos(g) * r + l.dy * v, at.y + l.dy * cos(g) * r - l.dx * v, at.z + sin(g) * r);
                m.tri(Mat::Glass, p(0.0, 0.0, 0.0), p(a, r, 0.0), p(b, r, 0.0));
                m.bar(k.trim, p(a, r, 0.05), p(b, r, 0.05), 0.24, 0.28);
                m.bar(k.trim, p(a, r * 0.42, 0.04), p(b, r * 0.42, 0.04), 0.1, 0.12);
                if i % 3 == 0 {
                    m.bar(k.trim, p(a, r * 0.42, 0.04), p(a, r, 0.04), 0.09, 0.12);
                }
            }
        } else {
            storey(m, k, c[i], c[(i + 1) % 4], 0.0, h, 0.9, 5, false);
            let l = along(c[i], c[(i + 1) % 4]);
            let n = max(1.0, ((l.l - 1.6) / 4.8).floor()) as usize;
            m.el(Kind::Wall, "buttress");
            for j in 0..n + 1 {
                let u = 0.8 + j as f64 * (l.l - 1.6) / n as f64;
                for (a, b, v) in [(foot, h * 0.45, 1.5), (h * 0.45, h * 0.8, 1.0)] {
                    m.hexa(k.stone, [l.at(u - 0.35, v, a), l.at(u + 0.35, v, a), l.at(u + 0.35, 0.4, a), l.at(u - 0.35, 0.4, a),
                        l.at(u - 0.35, v, b), l.at(u + 0.35, v, b), l.at(u + 0.35, 0.4, b + 0.9), l.at(u - 0.35, 0.4, b + 0.9)]);
                }
            }
        }
    }
    m.el(Kind::Slab, "floor");
    lodge::floor(m, Mat::FloorStone, [-x + 0.45, y0 + 0.45, x - 0.45, y1], -0.25, 0.02, &[]);
    let side = openings(k, y1 - y0 - 0.45, h, 5, false);
    lodge::lodge(m, &lodge::Shell {
        r: [-x + 0.9, y0 + 0.9, x - 0.9, y1], c: [-x + 0.45, y0 + 0.45, x - 0.45, y1],
        floors: vec![lodge::Floor { z: 0.02, h: h - 0.3, lit: [Vec::new(), side.clone(), Vec::new(), side] }],
        wall: k.stone, trim: k.trim, door: (0, 0.0, min(2.6, (w - 0.9) * 0.4)), back: None,
    }, Use::Chapel, fit(k), 0.8);
    // The apse, as half of a ten-sided ring.
    let r = x - 0.45;
    let mut last = p2(r, y1);
    for i in 1..6 {
        let a = i as f64 / 5.0 * PI;
        let p = p2(r * cos(a), y1 + r * sin(a));
        let l = dist2(last, p);
        m.wall(Kind::Wall, k.stone, last, p, foot, h - foot, 0.9, &[Open { u: l / 2.0, w: l * 0.4, sill: h * 0.3 - foot, head: h * 0.88 - foot, top: arch(k), fill: Fill::Window(1, 5) }]);
        last = p;
    }
    let slope = if k.period == 0 || k.period > 3 { 1.05 } else { 1.5 };
    let cover = if k.cover == Mat::Gold || k.cover == Mat::Marble { Mat::Slate } else { k.cover };
    let f = m.frame;
    m.frame = turned(f, 0.0, 0.0, 0.0, 0.0, 1.0);
    let t = m.gable(cover, k.stone, y0, -x, y1, x, h, slope, 0.35, 0.22);
    m.frame = f;
    m.el(Kind::Roof, "apse roof");
    m.lathe(cover, 0.0, y1, &[(x + 0.5, h - 0.2), (x + 0.5, h), (0.0, h + x * slope + 0.2)], 5, 0.0, PI, 0);
    m.el(Kind::Ornament, "bell turret");
    m.lathe(k.trim, 0.0, y0 + d * 0.3, &[(0.8, t - 0.8), (0.8, t + 1.8), (1.0, t + 1.9), (0.0, t + 6.5)], 8, 0.0, TAU, 0);
    finial(m, k, 0.0, y0 + d * 0.3, t + 6.4, 0.7);
    let _ = rng;
    t + 7.0
}

/// White walls that lean back, with rows of black-framed windows.
fn battered(m: &mut Model, k: &Look, w: f64, d: f64, foot: f64, h: f64, rng: &mut Rng) -> f64 {
    let q = yard(-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
    m.el(Kind::Wall, "battered wall");
    let lean = 0.09;
    q.loft(m, k.stone, &[(lean * (h - foot), 1.0, foot), (0.0, 1.0, h)]);
    let rows = max(1.0, (h / 3.7).floor()) as usize;
    m.el(Kind::Window, "framed windows");
    for i in 0..4 {
        let l = along(q.p[i], q.p[(i + 1) % 4]);
        let n = max(1.0, (l.l / 3.0).floor()) as usize;
        for f in 1..rows {
            let z = f as f64 * h / rows as f64 + 0.5;
            let v = lean * (h - z);
            for j in 0..n {
                let u = (j as f64 + 0.5) * l.l / n as f64;
                let (a, b) = (0.5 + 0.02 * f as f64, 1.7 + 0.08 * f as f64);
                let p = |x: f64, y: f64, g: f64| l.at(u + x, v + g - lean * y, z + y);
                // A frame that widens downwards, a window and its hood.
                m.hexa(Mat::Rubber, [p(-a - 0.4, -0.25, 0.05), p(a + 0.4, -0.25, 0.05), p(a + 0.4, -0.25, -0.2), p(-a - 0.4, -0.25, -0.2), p(-a - 0.18, b, 0.05), p(a + 0.18, b, 0.05), p(a + 0.18, b, -0.2), p(-a - 0.18, b, -0.2)]);
                m.quad(Mat::Glass, p(-a, 0.0, 0.07), p(a, 0.0, 0.07), p(a, b - 0.15, 0.07), p(-a, b - 0.15, 0.07));
                if k.near {
                    m.bar(Mat::DoorWood, p(0.0, 0.0, 0.09), p(0.0, b - 0.15, 0.09), 0.07, 0.07);
                    m.bar(Mat::DoorWood, p(-a, b * 0.55, 0.09), p(a, b * 0.55, 0.09), 0.07, 0.07);
                }
                m.hexa(Mat::RedPaint, [p(-a - 0.3, b, 0.45), p(a + 0.3, b, 0.45), p(a + 0.3, b, 0.0), p(-a - 0.3, b, 0.0), p(-a - 0.3, b + 0.18, 0.45), p(a + 0.3, b + 0.18, 0.45), p(a + 0.3, b + 0.3, 0.0), p(-a - 0.3, b + 0.3, 0.0)]);
            }
        }
    }
    roof(m, k, w, d, h, rng)
}

/// A keep of tiers on a curved stone base, each under its own skirt of tiles.
fn tenshu(m: &mut Model, k: &Look, s: f64, n: usize, foot: f64, share: f64, rng: &mut Rng) -> f64 {
    let base = s * share;
    let q = yard(-s, -s * 0.86, s, s * 0.86);
    m.el(Kind::Footing, "stone base");
    stone_base(m, k, &q, foot, base, rng);
    let tiers = limit(n as f64, 2.0, 6.0) as usize;
    let mut z = base;
    let white = if k.stone == Mat::DarkTimber { Mat::Whitewash } else { k.stone };
    let tile = if matches!(k.cover, Mat::Marble | Mat::Gold) { Mat::Slate } else { k.cover };
    let deep = Look { period: 6, ..*k };
    let mut top = z;
    for i in 0..tiers {
        let t = i as f64 / tiers as f64;
        let (x, y) = (s * (0.95 - 0.56 * t), s * (0.81 - 0.5 * t));
        let h = lerp(4.6, 3.5, t) * limit(s / 11.0, 0.75, 1.25);
        let c = rect(-x, -y, x, y);
        for e in 0..4 {
            let l = along(c[e], c[(e + 1) % 4]);
            // Boards below, plaster above, and barred windows between.
            storey(m, &deep, c[e], c[(e + 1) % 4], z, h, 0.45, if i == 0 { 1 } else { 2 }, i == 0 && e == 0);
            m.el(Kind::Wall, "boards");
            m.block(if k.stone == Mat::DarkTimber { Mat::DarkTimber } else { white }, &l, 0.0, l.l, 0.2, 0.3, z, z + 0.8);
            m.block(white, &l, 0.0, l.l, 0.2, 0.3, z + h - 0.35, z + h);
            for u in [0.12, l.l - 0.12] {
                m.block(if k.stone == Mat::DarkTimber { Mat::DarkTimber } else { white }, &l, u - 0.14, u + 0.14, 0.2, 0.34, z, z + h);
            }
            if k.near {
                for j in 0..(l.l / 0.55) as usize {
                    let u = 0.28 + j as f64 * 0.55;
                    m.block(tile, &l, u - 0.05, u + 0.05, 0.3, 1.0, z + h - 0.16, z + h - 0.02);
                }
            }
        }
        m.el(Kind::Slab, "tier floor");
        m.cube(Mat::FloorWood, -x, -y, z - 0.1, x, y, z + 0.05);
        z += h;
        let over = 1.5 * limit(s / 11.0, 0.8, 1.3);
        if i + 1 == tiers {
            top = m.song_roof(tile, -x - over, -y - over, x + over, y + over, z, 0.42, 0.7, 0.0);
            // Gilt fish on the ends of the ridge.
            m.el(Kind::Ornament, "ridge fish");
            for e in [-1.0, 1.0] {
                let g = e * (x - y);
                pipe(m, k.metal, &vec![p3(g, 0.0, top), p3(g + e * 0.25, 0.0, top + 0.7), p3(g - e * 0.1, 0.0, top + 1.3), p3(g - e * 0.5, 0.0, top + 1.9)], &|t| 0.34 * (1.05 - t), 8);
            }
        } else {
            let u = (i as f64 + 1.0) / tiers as f64;
            let (nx, ny) = (s * (0.95 - 0.56 * u), s * (0.81 - 0.5 * u));
            let skirt = m.frame;
            // The skirt climbs to the next tier.
            swept(m, tile, x + over, y + over, nx + 0.1, ny + 0.1, z - 0.15, max(1.3, (x - nx + over) * 0.55), 0.6);
            z += max(1.3, (x - nx + over) * 0.55) - 0.35;
            m.el(Kind::Wall, "tier wall");
            m.cube(white, -nx, -ny, z - 1.6, nx, ny, z + 0.1);
            // Gables ride on alternate skirts, turned a quarter each time.
            for e in 0..2 {
                let side = e * 2 + i % 2;
                m.frame = skirt;
                let f = m.seat(0.0, 0.0, 0.0, side as u8);
                let (reach, wide) = if i % 2 == 0 { (y + over * 0.55, x * 0.5) } else { (x + over * 0.55, y * 0.55) };
                perch(m, k, tile, white, reach, wide, z - 1.5, wide * 0.85 + 0.5);
                m.frame = f;
            }
            m.frame = skirt;
        }
    }
    top + 1.9
}

/// A skirt of tiles from one rectangle in and up to another, corners lifted.
fn swept(m: &mut Model, mat: Mat, x: f64, y: f64, nx: f64, ny: f64, z: f64, h: f64, lift: f64) {
    m.el(Kind::Roof, "skirt roof");
    let n = 12;
    let line = |x: f64, y: f64, z: f64, lift: f64| -> Vec<V3> {
        let c = rect(-x, -y, x, y);
        let mut row = Vec::new();
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            for j in 0..n {
                let t = j as f64 / n as f64;
                let e = 2.0 * t - 1.0;
                row.push(p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), z + lift * e * e * e * e));
            }
        }
        row.push(row[0]);
        row
    };
    let mut g = Vec::new();
    g.push(line(nx, ny, z + 0.05, 0.0));
    g.push(line(x, y, z - 0.1, lift));
    for i in 0..5 {
        let t = i as f64 / 4.0;
        g.push(line(lerp(x, nx, t), lerp(y, ny, t), z + 0.12 + h * t * (0.6 + 0.4 * t), lift * (1.0 - t) * (1.0 - t)));
    }
    m.grid(mat, &g, false, 0);
    m.el(Kind::Ornament, "hip ridges");
    for e in 0..4 {
        for i in 2..6 {
            m.bar(mat, add(g[i][e * n], p3(0.0, 0.0, 0.08)), add(g[i + 1][e * n], p3(0.0, 0.0, 0.08)), 0.28, 0.26);
        }
    }
}

/// A triangular gable that sits on a skirt, facing south.
fn perch(m: &mut Model, k: &Look, tile: Mat, wall: Mat, reach: f64, half: f64, z: f64, h: f64) {
    m.el(Kind::Roof, "perched gable");
    let (y0, y1) = (-reach, -reach + half * 1.9);
    for s in [-1.0, 1.0] {
        let mut under = Vec::new();
        let mut over = Vec::new();
        for i in 0..7 {
            let t = i as f64 / 6.0;
            // The slope sags, as thrown tiles do.
            let (x, up) = (s * half * 1.12 * (1.0 - t), z + h * (t - 0.32 * sin(t * PI) * (1.0 - t * 0.4)));
            under.push((x, up));
            over.push((x, up + 0.24));
        }
        for i in 0..6 {
            let (a, b, c, d) = (under[i], under[i + 1], over[i + 1], over[i]);
            let p = |q: (f64, f64), y: f64| p3(q.0, y, q.1);
            if s < 0.0 {
                m.hexa(tile, [p(a, y0), p(b, y0), p(b, y1), p(a, y1), p(d, y0), p(c, y0), p(c, y1), p(d, y1)]);
            } else {
                m.hexa(tile, [p(b, y0), p(a, y0), p(a, y1), p(b, y1), p(c, y0), p(d, y0), p(d, y1), p(c, y1)]);
            }
            let q = y0 + 0.45;
            if s < 0.0 {
                m.quad(wall, p3(a.0, q, z - 0.3), p3(b.0, q, z - 0.3), p(b, q), p(a, q));
            } else {
                m.quad(wall, p3(b.0, q, z - 0.3), p3(a.0, q, z - 0.3), p(a, q), p(b, q));
            }
        }
    }
    m.el(Kind::Ornament, "gable ridge");
    m.cube(tile, -0.2, y0 - 0.12, z + h + 0.1, 0.2, y1, z + h + 0.55);
    m.cube(k.metal, -0.16, y0 - 0.16, z + h - 0.55, 0.16, y0 + 0.05, z + h - 0.05);
    m.cube(Mat::DarkTimber, -half * 0.18, y0 + 0.38, z + 0.2, half * 0.18, y0 + 0.46, z + h * 0.35);
}

/// A dry-stone base whose face curves in as it rises.
fn stone_base(m: &mut Model, k: &Look, q: &Ring, foot: f64, h: f64, rng: &mut Rng) {
    let mat = if matches!(k.stone, Mat::Whitewash | Mat::DarkTimber | Mat::Marble) { Mat::Stone } else { k.stone };
    let mut rows = Vec::new();
    let tall = h - foot;
    for i in 0..8 {
        let t = i as f64 / 7.0;
        rows.push((tall * 0.42 * (1.0 - t) * (1.0 - t) * 1.0 + 0.0, 1.0, foot + tall * t));
    }
    rows.push((0.0, 0.0, h));
    m.el(Kind::Footing, "stone base");
    q.loft(m, mat, &rows);
    if !k.near {
        return;
    }
    // Fitted boulders on the face, and long corner stones.
    let old = m.tint;
    let e = &q.p;
    for i in 0..e.len() {
        let l = along(e[i], e[(i + 1) % e.len()]);
        let n = min(l.l * tall * 0.55, 420.0) as usize;
        for _ in 0..n {
            let t = root(rng.unit());
            let v = tall * 0.42 * (1.0 - t) * (1.0 - t);
            let z = foot + tall * t;
            let (w, d) = (rng.range(0.4, 0.95), rng.range(0.3, 0.6));
            let u = rng.range(-v * 0.8, l.l + v * 0.8);
            if z > h - d {
                continue;
            }
            let b = tall * 0.42 * (1.0 - t - d / tall) * (1.0 - t - d / tall);
            m.tint = rng.range(-85.0, 60.0) as i8;
            m.hexa(mat, [l.at(u - w * 0.5, v + 0.07, z), l.at(u + w * 0.45, v + 0.05, z), l.at(u + w * 0.5, v - 0.4, z), l.at(u - w * 0.5, v - 0.4, z),
                l.at(u - w * 0.4, b + 0.06, z + d), l.at(u + w * 0.42, b + 0.08, z + d), l.at(u + w * 0.42, b - 0.4, z + d), l.at(u - w * 0.4, b - 0.4, z + d)]);
        }
    }
    m.tint = old;
}

// -------------------------------------------------------------- in the ward

/// A small timber-framed or stone house, for wards and villages.
fn cottage(m: &mut Model, k: &Look, l: &Land, x: f64, y: f64, a: f64, rng: &mut Rng) {
    let (w, d) = (rng.range(6.0, 9.5), rng.range(5.0, 6.4));
    let (floor, foot) = l.stand(x, y, a, w / 2.0, d / 2.0);
    let f = m.frame;
    m.frame = turned(f, x, y, floor, cos(a), sin(a));
    let old = m.tint;
    m.tint = rng.range(-60.0, 60.0) as i8;
    let framed = k.period < 3 && rng.chance(0.45);
    let wall = if framed { Mat::Plaster } else if k.stone == Mat::Marble { Mat::Limestone } else if k.stone == Mat::DarkTimber { Mat::Whitewash } else { k.stone };
    let n = 1 + rng.below(3);
    let h = n as f64 * 2.7;
    let c = rect(-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
    m.el(Kind::Footing, "footing");
    m.cube(Mat::Stone, -w / 2.0 - 0.25, -d / 2.0 - 0.25, foot - floor, w / 2.0 + 0.25, d / 2.0 + 0.25, 0.15);
    let was = m.lod;
    m.lod = 1;
    for i in 0..4 {
        let e = along(c[i], c[(i + 1) % 4]);
        for s in 0..n {
            let z = s as f64 * 2.7;
            let mut o = Vec::new();
            let bays = max(1.0, (e.l / 2.6).floor()) as usize;
            for j in 0..bays {
                let u = (j as f64 + 0.5) * e.l / bays as f64;
                if i == 0 && s == 0 && j == bays / 2 {
                    o.push(Open { u, w: 1.0, sill: 0.1, head: 2.1, top: Top::Flat, fill: Fill::Door });
                } else {
                    o.push(window(u, 0.8, 0.95, 2.1));
                }
            }
            m.wall(Kind::Wall, wall, c[i], c[(i + 1) % 4], z, 2.7, 0.4, &o);
            if k.near {
                m.el(Kind::Ornament, "frames");
                for q in o.iter() {
                    let (u0, u1) = (q.u - q.w / 2.0, q.u + q.w / 2.0);
                    m.block(Mat::DarkTimber, &e, u0 - 0.1, u1 + 0.1, 0.2, 0.27, z + q.head, z + q.head + 0.12);
                    m.block(Mat::DarkTimber, &e, u0 - 0.1, u0, 0.2, 0.26, z + q.sill, z + q.head);
                    m.block(Mat::DarkTimber, &e, u1, u1 + 0.1, 0.2, 0.26, z + q.sill, z + q.head);
                    m.block(Mat::DarkTimber, &e, q.u - 0.03, q.u + 0.03, 0.2, 0.25, z + q.sill, z + q.head);
                }
                if framed {
                    m.block(Mat::DarkTimber, &e, 0.0, e.l, 0.2, 0.26, z + 2.5, z + 2.7);
                    for j in 0..bays + 1 {
                        let u = limit(j as f64 * e.l / bays as f64, 0.1, e.l - 0.1);
                        m.block(Mat::DarkTimber, &e, u - 0.1, u + 0.1, 0.2, 0.26, z, z + 2.5);
                    }
                }
            }
        }
    }
    m.lod = was;
    let cover = if matches!(k.cover, Mat::Marble | Mat::Gold | Mat::GlazedTile) { Mat::ClayTile } else { k.cover };
    if k.period == 6 {
        m.song_roof(cover, -w / 2.0 - 0.9, -d / 2.0 - 0.9, w / 2.0 + 0.9, d / 2.0 + 0.9, h, 0.32, 0.3, 0.0);
    } else {
        let steep = if k.period > 3 { 0.45 } else { rng.range(1.0, 1.4) };
        let t = m.gable(cover, wall, -w / 2.0, -d / 2.0, w / 2.0, d / 2.0, h, steep, 0.4, 0.16);
        m.el(Kind::Ornament, "chimney");
        let u = w * rng.range(0.2, 0.38);
        m.cube(Mat::Brick, u - 0.4, 0.2, h, u + 0.4, 0.85, t + 1.1);
        m.cube(Mat::Stone, u - 0.48, 0.12, t + 1.1, u + 0.48, 0.93, t + 1.22);
    }
    m.tint = old;
    m.frame = f;
}

/// Beds edged with clipped hedges round a fountain, over a rectangle.
fn parterre(m: &mut Model, k: &Look, r: [f64; 4], z: f64, rng: &mut Rng) {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 9.0 || d < 9.0 {
        return;
    }
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    m.el(Kind::Road, "gravel");
    m.cube(Mat::Limestone, r[0], r[1], z - 0.5, r[2], r[3], z + 0.04);
    let blooms = [Mat::Blossom, Mat::RedPaint, Mat::Whitewash, Mat::Gold];
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x0, x1) = (cx + sx * w * 0.07, cx + sx * w * 0.47);
            let (y0, y1) = (cy + sy * d * 0.07, cy + sy * d * 0.47);
            let b = [min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)];
            m.el(Kind::Terrain, "lawn");
            m.cube(Mat::Grass, b[0], b[1], z, b[2], b[3], z + 0.1);
            let e = 0.55;
            for h in [[b[0], b[1], b[2], b[1] + e], [b[0], b[3] - e, b[2], b[3]], [b[0], b[1] + e, b[0] + e, b[3] - e], [b[2] - e, b[1] + e, b[2], b[3] - e]] {
                m.shrub(h, z + 0.05, 0.7, 0.0, None, rng);
            }
            let (mx, my) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
            let g = blooms[rng.below(4)];
            m.shrub([mx - w * 0.08, my - d * 0.08, mx + w * 0.08, my + d * 0.08], z + 0.05, 0.5, 0.3, Some(g), rng);
            for p in [p2(b[0] + 0.3, b[1] + 0.3), p2(b[2] - 0.3, b[3] - 0.3)] {
                m.shrub([p.x - 0.55, p.y - 0.55, p.x + 0.55, p.y + 0.55], z, 2.3, 0.6, None, rng);
            }
        }
    }
    let q = min(w, d) * 0.055 + 0.6;
    m.el(Kind::Ornament, "fountain");
    m.tube(k.trim, cx, cy, q, q + 0.35, z, z + 0.6, 24, 0.0, TAU);
    m.drum(Mat::Water, cx, cy, q, z, z + 0.45, 24);
    m.lathe(k.trim, cx, cy, &[(0.4, z), (0.2, z + 0.5), (0.18, z + 1.2), (0.95, z + 1.6), (0.95, z + 1.68), (0.15, z + 1.55), (0.12, z + 2.2), (0.0, z + 2.6)], 16, 0.0, TAU, 1);
}

/// Four beds between channels of water, with cypresses along them.
fn chahar(m: &mut Model, k: &Look, r: [f64; 4], z: f64, rng: &mut Rng) {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 12.0 || d < 12.0 {
        return;
    }
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let c = limit(min(w, d) * 0.05, 0.6, 2.6);
    let p = c + limit(min(w, d) * 0.06, 1.0, 3.6);
    m.el(Kind::Road, "paths");
    m.cube(Mat::Paving, r[0], r[1], z - 0.6, r[2], r[3], z + 0.05);
    m.el(Kind::Terrain, "beds");
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x0, x1) = (cx + sx * p, cx + sx * (w / 2.0 - 1.4));
            let (y0, y1) = (cy + sy * p, cy + sy * (d / 2.0 - 1.4));
            m.cube(Mat::Grass, min(x0, x1), min(y0, y1), z, max(x0, x1), max(y0, y1), z + 0.12);
        }
    }
    m.el(Kind::Terrain, "channels");
    for b in [[cx - c, r[1] + 1.0, cx + c, r[3] - 1.0], [r[0] + 1.0, cy - c, r[2] - 1.0, cy + c]] {
        m.cube(k.trim, b[0] - 0.3, b[1] - 0.3, z, b[2] + 0.3, b[3] + 0.3, z + 0.16);
        m.cube(Mat::Water, b[0], b[1], z, b[2], b[3], z + 0.175);
    }
    m.el(Kind::Ornament, "pool");
    m.cube(k.trim, cx - c * 2.4, cy - c * 2.4, z, cx + c * 2.4, cy + c * 2.4, z + 0.6);
    m.cube(Mat::Water, cx - c * 2.0, cy - c * 2.0, z, cx + c * 2.0, cy + c * 2.0, z + 0.61);
    let n = (d / if k.near { 5.0 } else { 14.0 }) as usize;
    for i in 0..n {
        let y = r[1] + 2.0 + (i as f64 + 0.5) * (d - 4.0) / n as f64;
        if y > cy - p - 1.0 && y < cy + p + 1.0 {
            continue;
        }
        for s in [-1.0, 1.0] {
            let x = cx + s * (p + 0.9);
            // Each cypress is a tall clipped shrub.
            m.shrub([x - 0.6, y - 0.6, x + 0.6, y + 0.6], z, 3.8 + 0.5 * rng.unit(), 0.75, None, rng);
        }
    }
    for i in 0..if k.near { 12 } else { 4 } {
        let (sx, sy) = (if i % 2 == 0 { -1.0 } else { 1.0 }, if i % 4 < 2 { -1.0 } else { 1.0 });
        m.tree(cx + sx * rng.range(p + 5.0, max(p + 5.1, w / 2.0 - 3.0)), cy + sy * rng.range(p + 4.0, max(p + 4.1, d / 2.0 - 3.0)), z, rng.range(5.0, 8.0), 0, rng);
    }
}

/// Puts what the ward holds in an open rectangle of it.
fn fill_ward(m: &mut Model, k: &Look, l: &Land, r: [f64; 4], rng: &mut Rng) {
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let (hw, hd) = ((r[2] - r[0]) / 2.0, (r[3] - r[1]) / 2.0);
    if hw < 3.0 || hd < 3.0 {
        return;
    }
    let (z, low) = l.stand(cx, cy, 0.0, hw, hd);
    let level = z - low < 2.6;
    match k.ward {
        1 if level => parterre(m, k, r, z, rng),
        3 if level => chahar(m, k, r, z, rng),
        2 => {
            let n = (hw * hd / 38.0) as usize;
            for _ in 0..min(n as f64, 9.0) as usize {
                let (x, y) = (cx + rng.range(-1.0, 1.0) * max(0.0, hw - 5.0), cy + rng.range(-1.0, 1.0) * max(0.0, hd - 4.0));
                cottage(m, k, l, x, y, rng.below(4) as f64 * PI / 2.0 + rng.range(-0.2, 0.2), rng);
            }
        }
        4 => {
            let n = max(2.0, (hw / 3.0).floor()) as usize;
            let d = max(1.0, (hd / 3.0).floor()) as usize;
            for i in 0..n {
                for j in 0..d {
                    let (x, y) = (r[0] + (i as f64 + 0.5) * hw * 2.0 / n as f64, r[1] + (j as f64 + 0.5) * hd * 2.0 / d as f64);
                    m.tree(x + rng.range(-0.5, 0.5), y + rng.range(-0.5, 0.5), l.at(x, y), rng.range(3.6, 5.6), 0, rng);
                }
            }
        }
        _ => {
            // A roofed well, and carts, barrels and hay by a stable.
            let g = l.at(cx, cy);
            m.el(Kind::Ornament, "well");
            m.tube(k.stone, cx, cy, 0.9, 1.3, g - 0.6, g + 0.95, 20, 0.0, TAU);
            m.drum(Mat::Water, cx, cy, 0.9, g - 0.6, g + 0.1, 20);
            for s in [-1.0, 1.0] {
                m.cube(Mat::DarkTimber, cx + s * 1.1 - 0.09, cy - 0.09, g, cx + s * 1.1 + 0.09, cy + 0.09, g + 2.7);
            }
            m.bar(Mat::DarkTimber, p3(cx - 1.2, cy, g + 2.0), p3(cx + 1.2, cy, g + 2.0), 0.18, 0.18);
            m.lathe(Mat::Timber, cx, cy, &[(1.9, g + 2.6), (1.9, g + 2.7), (0.0, g + 4.1)], 8, 0.0, TAU, 0);
            for i in 0..if k.near { 9 } else { 0 } {
                let (x, y) = (cx + rng.range(-0.8, 0.8) * hw, cy + rng.range(-0.8, 0.8) * hd);
                if dist2(p2(x, y), p2(cx, cy)) < 2.6 {
                    continue;
                }
                let g = l.at(x, y);
                m.el(Kind::Furniture, "stores");
                if i % 3 == 0 {
                    m.cube(Mat::Thatch, x - 0.9, y - 0.6, g - 0.1, x + 0.9, y + 0.6, g + 0.9);
                    m.cube(Mat::Thatch, x - 0.5, y - 0.5, g + 0.9, x + 0.6, y + 0.4, g + 1.6);
                } else {
                    for j in 0..3 {
                        let q = x + j as f64 * 0.7;
                        m.lathe(Mat::Timber, q, y, &[(0.0, g), (0.26, g), (0.33, g + 0.45), (0.26, g + 0.9), (0.0, g + 0.9)], 12, 0.0, TAU, 2);
                    }
                }
            }
        }
    }
}

// ----------------------------------------------------------------- layouts

/// Corners round an ellipse, the first side to the south.
fn corners(n: usize, x: f64, y: f64, rough: f64, rng: &mut Rng) -> Vec<V2> {
    let mut p = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU - PI / 2.0 - PI / n as f64;
        let r = rng.range(1.0 - rough, 1.0 + rough);
        p.push(p2(x * r * cos(a), y * r * sin(a)));
    }
    p
}

/// Raises the main building on the ground at a point, and returns its top.
fn raise(m: &mut Model, k: &Look, l: &Land, sort: usize, x: f64, y: f64, a: f64, s: f64, n: usize, rng: &mut Rng) -> f64 {
    let (floor, foot) = if matches!(sort, 0 | 2 | 3 | 7) { l.seat(x, y, a, s, s * 0.9) } else { l.stand(x, y, a, s, s * 0.9) };
    let f = m.frame;
    m.frame = turned(f, x, y, floor, cos(a), sin(a));
    let from = m.plan.len();
    let rooms = m.spaces.len();
    let t = main(m, k, sort, s, n, foot - floor, rng);
    let foot = match sort {
        0 if n > 1 => {
            let f = forestair(s, -s * 0.86, max(2.1, s * 0.22), 5.0);
            Some((f.foot, f.way))
        }
        0 => Some((p2(0.0, -s * 0.86), (0.0, -1.0))),
        2 => Some((p2(-s * 0.35, -s * 0.475), (0.0, -1.0))),
        3 => Some((p2(0.0, -s * 0.49), (0.0, -1.0))),
        7 => Some((p2(0.0, -s * 0.85), (0.0, -1.0))),
        _ => None,
    };
    if sort == 7 || sort == 3 {
        // The door of the second stair has its own steps down.
        if let Some(q) = m.spaces[rooms..].iter().find(|q| q.name == "service passage") {
            let c = p2((q.corners[0].x + q.corners[2].x) / 2.0, (q.corners[0].y + q.corners[2].y) / 2.0);
            let (o, u) = (m.world(p2(0.0, 0.0)), m.world(p2(1.0, 0.0)));
            let across = (c.x - o.x) * (u.x - o.x) + (c.y - o.y) * (u.y - o.y);
            l.steps.borrow_mut().push(Steps { frame: m.frame, at: (x, y, a, floor), from: p2(across, s * if sort == 7 { 0.85 } else { 0.49 }), way: (0.0, 1.0), own: (from, m.plan.len()) });
        }
    }
    if let Some((at, way)) = foot {
        l.steps.borrow_mut().push(Steps { frame: m.frame, at: (x, y, a, floor), from: at, way, own: (from, m.plan.len()) });
    }
    m.frame = f;
    floor + t
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: usize, seed: u64, rng: &mut Rng) -> f64 {
    let mut lock = GRAMMAR.read(text);
    let plan = lock[0].unwrap_or(rng.below(PLANS.len()));
    lock[0] = Some(plan);
    for i in 0..8 {
        // Parts that suit the layout, with now and then a stranger.
        let list = TASTE[plan][i];
        if lock[i + 1].is_none() && rng.chance(0.9) {
            lock[i + 1] = Some(list[rng.below(list.len())]);
        }
    }
    let p = GRAMMAR.design(&lock, &|_| 0.0, rng);
    GRAMMAR.describe(m, &p);
    let near = m.lod == 0;
    let k = look(&p, near);
    if m.leaves == 0 {
        m.leaves = if near { 260 } else { 60 };
    }
    m.sash = if p[7] == 2 || p[7] == 3 { Mat::Whitewash } else { Mat::DarkMetal };
    let (site, main_) = (p[1], p[2]);
    let w = wide;
    let h = w / 2.0;
    let n = floors;
    let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let rng = &mut Rng::new(seed ^ 0xCA57);
    // The outline that the ground follows, then the ground, then the walls.
    let outline = match plan {
        0 => corners(10, h, h * 0.84, 0.04, rng),
        1 => corners(8 + rng.below(3), h, h * 0.8, 0.13, rng),
        2 => vec![p2(-h, -h * 0.2), p2(-h * 0.5, -h * 0.34), p2(h * 0.1, -h * 0.3), p2(h * 0.62, -h * 0.34), p2(h, -h * 0.2), p2(h, h * 0.16), p2(h * 0.45, h * 0.3), p2(-h * 0.25, h * 0.32), p2(-h * 0.8, h * 0.28)],
        3 => rect(-h, -h * 0.92, h, h * 0.92),
        4 => {
            let tips = 5 + rng.below(3);
            let mut v = Vec::new();
            for i in 0..tips {
                let a = i as f64 / tips as f64 * TAU - PI / 2.0 + PI / tips as f64;
                let t = PI / tips as f64;
                for (da, r) in [(-t * 0.42, 0.66), (-t * 0.5, 0.79), (0.0, 1.0), (t * 0.5, 0.79), (t * 0.42, 0.66)] {
                    v.push(p2(h * r * cos(a + da), h * r * sin(a + da)));
                }
            }
            v
        }
        5 => corners(14, h, h * 0.72, 0.05, rng),
        6 => rect(-h, -h * 0.7, h, h * 0.42),
        7 => rect(-h * 0.5, -h * 0.4, h * 0.5, h * 0.6),
        8 => rect(-h, -h * 0.66, h, h * 0.66),
        9 => rect(-h * 0.8, -h * 1.35, h * 0.8, h * 0.8),
        10 => rect(-h * 0.86, -h, h * 0.86, h),
        11 => rect(-h * 0.8, -h * 0.95, h * 0.8, h * 0.8),
        12 => corners(12, h, h * 0.9, 0.06, rng),
        13 => rect(-h, -h * 0.82, h, h * 0.82),
        14 => rect(-h, -h * 0.5, h, h * 0.42),
        _ => rect(-h * 0.72, -h * 0.72, h * 0.72, h * 0.72),
    };
    let mut l = land(site, &outline, w, seed, 4.0);
    match plan {
        0 => l.rise = 6.0,
        1 => l.rise = w * 0.07,
        5 => l.rise = w * 0.03,
        12 => l.rise = w * 0.4,
        14 => l.tilt = w * 0.26,
        _ => {}
    }
    if plan == 12 {
        l.base = min(l.base, 9.0);
        l.deep = if site == 3 { l.deep * 1.7 } else { min(l.deep, 26.0) };
    }
    // The gate stands in the middle of the first side, but for the ridge.
    let side = if plan == 2 { 4 } else { 0 };
    let (a, b) = (outline[side], outline[(side + 1) % outline.len()]);
    let g = if plan == 4 {
        // Between two bastions.
        p2(0.0, -h * 0.62)
    } else {
        p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
    };
    let out = if plan == 4 { p2(0.0, -1.0) } else { let c = along(a, b); p2(c.dy, -c.dx) };
    if plan != 7 {
        road(&mut l, g, out, hand);
    }
    let mut most = 0.0;
    for r in l.rho.iter() {
        most = max(most, *r);
    }
    let reach = if near { max(most + l.deep + if site == 7 { 210.0 } else if site == 3 { 185.0 } else { 40.0 }, 190.0) } else { most + l.deep + 9.0 };
    ground(m, &k, &l, reach, rng);
    let r = limit(w * 0.036, 2.6, 5.4);
    let hw = limit(w * 0.07, 6.5, 11.0);
    let (k, l) = (&k, &l);
    let top = match plan {
        0 => {
            enclosure(m, k, l, &outline, hw, r, 4.5, 0, rng);
            let inner = corners(6, h * 0.58, h * 0.5, 0.05, rng);
            let inside = Look { gate: 4, ..*k };
            for i in 1..inner.len() {
                // A great sloping talus holds the inner walls up.
                let e = along(inner[i], inner[(i + 1) % inner.len()]);
                let (reach, up) = (hw * 0.75, hw * 0.95);
                let c = e.flat(e.l / 2.0, 0.0);
                let z = l.at(c.x, c.y);
                m.el(Kind::Wall, "talus");
                m.hexa(k.stone, [e.at(-reach * 0.55, reach, z - 4.0), e.at(e.l + reach * 0.55, reach, z - 4.0), e.at(e.l, 0.0, z - 4.0), e.at(0.0, 0.0, z - 4.0),
                    e.at(0.0, 0.9, z + up), e.at(e.l, 0.9, z + up), e.at(e.l, 0.0, z + up), e.at(0.0, 0.0, z + up)]);
            }
            enclosure(m, &inside, l, &inner, hw * 1.5, r * 1.3, 5.5, 0, rng);
            fill_ward(m, k, l, [-h * 0.2, -h * 0.34, h * 0.2, -h * 0.12], rng);
            wing(m, k, l, -h * 0.33, h * 0.1, -PI / 2.0, h * 0.36, h * 0.15, 2, [3, 2, 2], rng);
            raise(m, k, l, main_, h * 0.06, h * 0.13, 0.0, h * 0.2, n, rng)
        }
        1 => {
            enclosure(m, k, l, &outline, hw, r, 5.0, 0, rng);
            let c = outline.len();
            for i in 2..c - 1 {
                if i == c / 2 {
                    continue;
                }
                let e = along(outline[i], outline[(i + 1) % c]);
                let d = limit(w * 0.075, 5.5, 9.0);
                let q = e.flat(e.l / 2.0, -d / 2.0 - 1.4);
                if e.l > 20.0 {
                    wing(m, k, l, q.x, q.y, angle(-e.dy, -e.dx), e.l * 0.55, d, 1 + rng.below(3), [1, 2, 2], rng);
                }
            }
            fill_ward(m, k, l, [-h * 0.42, -h * 0.5, h * 0.42, -h * 0.2], rng);
            raise(m, k, l, main_, 0.0, h * 0.22, 0.0, h * 0.24, n, rng)
        }
        2 => {
            enclosure(m, k, l, &outline, hw * 0.75, r * 0.85, 4.0, 4, rng);
            let d = h * 0.3;
            let t = raise(m, k, l, main_, -h * 0.52, 0.0, 0.0, h * 0.24, n + 1, rng);
            wing(m, k, l, -h * 0.1, h * 0.14, 0.0, h * 0.42, d * 0.8, max(2.0, n as f64 - 1.0) as usize, [1, 2, 2], rng);
            wing(m, k, l, h * 0.34, h * 0.12, 0.0, h * 0.4, d * 0.6, 2, [3, 2, 2], rng);
            // A slim watch tower marks the middle.
            let (floor, foot) = l.stand(h * 0.12, h * 0.2, 0.0, r, r);
            let u = tower(m, k, k.tower, k.crown, h * 0.13, h * 0.2, r * 1.15, foot, floor, floor + 12.0 + n as f64 * 4.6, PI / 2.0, &Vec::new(), rng);
            fill_ward(m, k, l, [-h * 0.16, -h * 0.2, h * 0.5, -h * 0.06], rng);
            max(t, u)
        }
        3 => {
            let x = h * 0.92;
            let mut p = Vec::new();
            for i in 0..4 {
                let (a, b) = (outline[i], outline[(i + 1) % 4]);
                p.push(a);
                if i > 0 {
                    p.push(p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0));
                }
            }
            enclosure(m, k, l, &p, hw * 1.35, r * 1.25, 4.5, 0, rng);
            let d = h * 0.32;
            for s in [-1.0, 1.0] {
                wing(m, k, l, s * (x - d * 0.5 - 0.6), 0.0, -s * PI / 2.0, h * 1.3, d, 2, [3, 2, 2], rng);
            }
            fill_ward(m, k, l, [-h * 0.45, -h * 0.55, h * 0.45, h * 0.12], rng);
            raise(m, k, l, main_, 0.0, h * 0.5, 0.0, h * 0.3, n, rng)
        }
        4 => {
            // Earth behind a masonry scarp, and a parapet of turf.
            let q = Ring { x: 0.0, y: 0.0, r: h, p: outline.clone() };
            let z = l.base;
            let u = h * 0.055;
            m.el(Kind::Wall, "scarp");
            q.loft(m, k.stone, &[(1.6, 1.0, z - 4.0), (0.0, 1.0, z + 5.0)]);
            q.loft(m, k.trim, &[(0.0, 1.0, z + 5.0), (0.3, 1.0, z + 5.05), (0.3, 1.0, z + 5.35), (-0.3, 1.0, z + 5.4)]);
            m.el(Kind::Terrain, "rampart");
            q.loft(m, Mat::Grass, &[(-0.2, 1.0, z + 5.3), (-u * 0.7, 1.0, z + 6.9), (-u * 1.2, 1.0, z + 6.9), (-u * 1.5, 1.0, z + 5.6), (-u * 2.0, 1.0, z + 5.6), (-u * 2.6, 0.96, z + 0.1)]);
            // A turret on every point.
            let tips = outline.len() / 5;
            for i in 0..tips {
                let c = outline[i * 5 + 2];
                let b = Ring { x: c.x, y: c.y, r: 1.1, p: Vec::new() };
                m.el(Kind::Wall, "sentry turret");
                b.loft(m, k.trim, &[(0.0, 0.1, z + 2.6), (0.0, 1.0, z + 5.0)]);
                b.loft(m, k.stone, &[(0.0, 1.0, z + 5.0), (0.0, 1.0, z + 7.6)]);
                for j in 0..5 {
                    let f = b.face(j as f64 / 5.0 * TAU, 0.0);
                    m.block(Mat::Rubber, &f, -0.12, 0.12, -0.05, 0.02, z + 6.0, z + 7.0);
                }
                crown(m, k, if k.crown < 2 { 2 } else { k.crown }, &b, z + 7.6, rng);
            }
            gatehouse(m, k, l, p2(-6.4, -h * 0.62), p2(6.4, -h * 0.62), z + 6.0, rng);
            // Rows of houses round the parade.
            for ring_ in 0..2 {
                let c = h * (0.3 + 0.16 * ring_ as f64);
                let count = 6 * (ring_ + 1);
                for i in 0..count {
                    let a = (i as f64 + 0.5) / count as f64 * TAU;
                    let (x, y) = (c * cos(a), c * sin(a));
                    if y < 0.0 && x > -7.0 && x < 7.0 {
                        continue;
                    }
                    let len = TAU * c / count as f64 * 0.62;
                    let plain = Look { near: false, ..*k };
                    wing(m, &plain, l, x, y, a - PI / 2.0 + PI, limit(len, 7.0, 22.0), limit(h * 0.09, 5.0, 8.0), 1 + rng.below(2), [2, 2, 2], rng);
                    let d = c + h * 0.075;
                    m.tree(d * cos(a + 0.2), d * sin(a + 0.2), z, rng.range(6.0, 9.0), 0, rng);
                }
            }
            raise(m, k, l, main_, 0.0, 0.0, 0.0, h * 0.13, n, rng)
        }
        5 => {
            // A low outer wall, a high inner one, and streets inside.
            let outer = Look { crown: k.crown % 2, gate: 4, ..*k };
            enclosure(m, &outer, l, &outline, hw * 0.6, r * 0.75, 2.4, 0, rng);
            let mut p = Vec::new();
            for q in outline.iter() {
                p.push(p2(q.x * 0.86, q.y * 0.84));
            }
            enclosure(m, k, l, &p, hw * 1.05, r, 6.5, 0, rng);
            let mut spots: Vec<V2> = Vec::new();
            let (cx, cy, s) = (-h * 0.36, h * 0.16, h * 0.17);
            for _ in 0..900 {
                let a = rng.range(0.0, TAU);
                let q = root(rng.unit()) * 0.68;
                let c = p2(h * q * cos(a), h * 0.72 * q * sin(a));
                let mut ok = !(c.x > -4.0 && c.x < 4.0 && c.y < 0.0) && (dist2(c, p2(cx, cy)) > s * 1.7) && dist2(c, p2(h * 0.24, h * 0.1)) > h * 0.17;
                for q in spots.iter() {
                    ok = ok && dist2(*q, c) > 9.6;
                }
                if ok && spots.len() < 64 {
                    spots.push(c);
                    let turn = (angle(c.y, c.x) / (PI / 2.0) + 4.0).floor() * PI / 2.0 + rng.range(-0.14, 0.14);
                    cottage(m, k, l, c.x, c.y, turn, rng);
                }
            }
            let church = if main_ == 10 { 2 } else { 10 };
            raise(m, k, l, church, h * 0.24, h * 0.1, 0.0, h * 0.12, 4, rng);
            raise(m, k, l, main_, cx, cy, 0.0, s, n, rng)
        }
        6 => {
            let t = raise(m, k, l, main_, 0.0, 0.0, 0.0, h * 0.34, n, rng);
            let d = h * 0.2;
            let c = max(2.0, limit(n as f64 - 1.0, 2.0, 4.0)) as usize;
            for s in [-1.0, 1.0] {
                wing(m, k, l, s * h * 0.6, h * 0.12, 0.0, h * 0.54, d, c, [2, 2, 2], rng);
                let (floor, foot) = l.stand(s * h * 0.9, h * 0.12, 0.0, r, r);
                tower(m, k, if k.tower == 6 { 0 } else { k.tower }, k.crown, s * h * 0.9, h * 0.12, d * 0.62, foot, floor, floor + c as f64 * 4.2 + 1.4, -PI / 2.0, &Vec::new(), rng);
                fill_ward(m, k, l, [min(s * h * 0.12, s * h * 0.86), -h * 0.62, max(s * h * 0.12, s * h * 0.86), -h * 0.36], rng);
            }
            t
        }
        7 => {
            // The palace on the bank, and its gallery on arches to the south.
            let t = raise(m, k, l, main_, 0.0, h * 0.16, 0.0, h * 0.26, max(3.0, n as f64 - 1.0) as usize, rng);
            let long = h * 1.55;
            let (y0, y1) = (-h * 0.1, -h * 0.1 - long);
            let d = limit(h * 0.2, 6.0, 11.0);
            let z = l.base + 3.6;
            let c = max(3.0, (long / 11.0).floor()) as usize;
            for s in [-1.0, 1.0] {
                let mut o = Vec::new();
                for i in 0..c {
                    o.push(void((i as f64 + 0.5) * long / c as f64, long / c as f64 - 3.4, 0.0, z + 2.4, Top::Round));
                }
                let (a, b) = (p2(s * d / 2.0, y0), p2(s * d / 2.0, y1));
                let (a, b) = if s < 0.0 { (a, b) } else { (b, a) };
                m.wall(Kind::Bridge, k.stone, a, b, -3.6, z + 3.6, 1.0, &o);
                for q in o.iter() {
                    m.archivolt(k.trim, a, b, -3.6, q, 0.48, 0.62, 0.5);
                }
            }
            for i in 1..c {
                let y = y0 - i as f64 * long / c as f64;
                m.el(Kind::Footing, "pier");
                m.cube(k.stone, -d / 2.0, y - 1.7, -4.0, d / 2.0, y + 1.7, z - 0.4);
                for s in [-1.0, 1.0] {
                    // Cutwaters, with a half-round turret above each.
                    m.lathe(k.stone, s * d / 2.0, y, &[(1.9, -4.0), (1.9, z), (0.0, z + 1.2)], 12, 0.0, TAU, 2);
                }
            }
            let f = m.frame;
            m.frame = turned(f, 0.0, (y0 + y1) / 2.0, z, 0.0, -1.0);
            hall(m, k, Use::State, long, d, -0.6, 2, 4.4, [2, 2, 2], rng);
            m.frame = f;
            fill_ward(m, k, l, [-h * 0.46, h * 0.42, -h * 0.08, h * 0.58], rng);
            t
        }
        8 => {
            // Two courts between ranges, with arcades to the shade.
            let d = limit(h * 0.17, 5.5, 10.0);
            let (y0, y1) = (-h * 0.62, h * 0.4);
            let bare = k;
            let k = &Look { stone: if k.period == 5 { Mat::Whitewash } else { k.stone }, ..*k };
            for (x0, x1) in [(-h * 0.96, -h * 0.02), (h * 0.02, h * 0.96)] {
                let mid = (x0 + x1) / 2.0;
                let long = x1 - x0;
                wing(m, k, l, mid, y0 + d / 2.0, 0.0, long, d, 2, [1, 2, 2], rng);
                wing(m, k, l, mid, y1 - d / 2.0, 0.0, long, d, 2, [2, 2, 2], rng);
                let z = l.at(mid, 0.0);
                let c = [x0 + d + 2.4, y0 + d + 2.6, x1 - d - 2.4, y1 - d - 2.6];
                let e = rect(c[0], c[1], c[2], c[3]);
                for i in 0..4 {
                    // Arcades look into the court, so they run clockwise.
                    arcade(m, k, e[(i + 1) % 4], e[i], z, 4.0);
                }
                m.el(Kind::Roof, "arcade roof");
                Ring { x: mid, y: (c[1] + c[3]) / 2.0, r: 5.0, p: e }.band(m, if k.cover == Mat::Marble { k.stone } else { k.cover }, -0.5, 2.6, z + 4.0, z + 4.3, &Vec::new());
                m.el(Kind::Terrain, "court pool");
                let (px, py) = ((c[2] - c[0]) * 0.5, (c[1] + c[3]) / 2.0);
                let q = [mid - px * 0.2, c[1] + 3.0, mid + px * 0.2, c[3] - 3.0];
                if k.ward == 1 || k.ward == 3 || k.ward == 5 || q[3] - q[1] < 4.0 {
                    m.cube(k.trim, q[0] - 0.5, q[1] - 0.5, z - 0.2, q[2] + 0.5, q[3] + 0.5, z + 0.16);
                    m.cube(Mat::Water, q[0], q[1], z - 0.2, q[2], q[3], z + 0.17);
                    for s in [-1.0, 1.0] {
                        let x = mid + s * (px * 0.2 + 1.4);
                        m.shrub([x - 0.5, q[1], x + 0.5, q[3]], z, 0.8, 0.0, None, rng);
                    }
                    m.lathe(k.trim, mid, py, &[(0.8, z), (0.3, z + 0.5), (1.1, z + 1.0), (0.0, z + 0.9)], 16, 0.0, TAU, 1);
                } else {
                    fill_ward(m, k, l, [c[0] + 2.0, c[1] + 2.0, c[2] - 2.0, c[3] - 2.0], rng);
                }
            }
            for x in [-h * 0.96 + d / 2.0, 0.0, h * 0.96 - d / 2.0] {
                wing(m, k, l, x, (y0 + y1) / 2.0, PI / 2.0, y1 - y0 - 2.0 * d + 1.0, d, 2, [2, 2, 2], rng);
            }
            for x in [-h * 0.93, h * 0.93] {
                for y in [y0 + 1.0, y1 - 1.0] {
                    let (floor, foot) = l.stand(x, y, 0.0, r, r);
                    tower(m, bare, k.tower, k.crown, x, y, r * 1.3, foot, floor, floor + 15.0, if y < 0.0 { -PI / 2.0 } else { PI / 2.0 }, &Vec::new(), rng);
                }
            }
            raise(m, bare, l, main_, -h * 0.49, h * 0.5, 0.0, h * 0.15, n, rng)
        }
        9 => {
            let z = l.base;
            let s = h * 0.6;
            let up = max(3.0, h * 0.075);
            let cy = h * 0.12;
            let q = yard(-s, cy - s, s, cy + s);
            m.el(Kind::Footing, "platform");
            q.loft(m, k.trim, &[(0.2, 1.0, z - 1.0), (0.2, 1.0, z + 0.4), (0.0, 1.0, z + 0.5), (0.0, 1.0, z + up - 0.3), (0.3, 1.0, z + up - 0.2), (0.3, 1.0, z + up), (0.0, 0.0, z + up)]);
            for i in 0..4 {
                let e = along(q.p[i], q.p[(i + 1) % 4]);
                let c = (e.l / 3.2) as usize;
                m.el(Kind::Ornament, "blind arches");
                for j in 0..if near { c } else { 0 } {
                    let u = (j as f64 + 0.5) * e.l / c as f64;
                    m.block(k.stone, &e, u - 1.2, u + 1.2, 0.0, 0.06, z + 0.6, z + up - 0.5);
                }
                crown_line(m, k, &e, z + up);
            }
            for x in [-2.6, 2.6] {
                m.el(Kind::Stair, "platform stair");
                let c = ceil(up / 0.17) as usize;
                for i in 0..c {
                    let y = cy - s - 0.2 - (c - i) as f64 * 0.3;
                    m.cube(k.trim, x - 1.3, y, z - 0.5, x + 1.3, cy - s, z + (i as f64 + 1.0) * up / c as f64);
                }
            }
            for x in [-1.0, 1.0] {
                for y in [-1.0, 1.0] {
                    tower(m, k, k.tower, k.crown, x * s * 0.92, cy + y * s * 0.92, max(2.0, h * 0.05), z + up - 0.5, z + up, z + up + h * 0.62, angle(y, x), &Vec::new(), rng);
                }
            }
            let f = m.frame;
            m.frame = turned(f, 0.0, cy, z + up, 1.0, 0.0);
            let t = main(m, k, main_, s * 0.52, n, 0.0, rng) + z + up;
            m.frame = f;
            for x in [-1.0, 1.0] {
                let side = Look { stone: if k.stone == Mat::Marble { Mat::Brick } else { k.stone }, ..*k };
                wing(m, &side, l, x * h * 0.72, cy, -x * PI / 2.0, s * 0.7, h * 0.13, 2, [3, 2, 2], rng);
            }
            let g = [-h * 0.72, -h * 1.22, h * 0.72, cy - s - up * 1.9 - 3.0];
            match k.ward {
                1 => parterre(m, k, g, z, rng),
                4 | 2 => fill_ward(m, k, l, g, rng),
                _ => chahar(m, k, g, z, rng),
            }
            t
        }
        10 => {
            // A court with trees, then ranks of columns under long roofs.
            let z = l.base;
            let x = h * 0.82;
            let (y0, ym, y1) = (-h * 0.94, -h * 0.3, h * 0.94);
            let e = rect(-x, y0, x, y1);
            let solid = Look { crown: 0, ..*k };
            for i in 0..4 {
                let c = along(e[i], e[(i + 1) % 4]);
                if i == 0 {
                    curtain(m, &solid, e[0], p2(-6.4, y0), z - 1.5, z, z + 8.0, 1.6, false, rng);
                    curtain(m, &solid, p2(6.4, y0), e[1], z - 1.5, z, z + 8.0, 1.6, false, rng);
                } else {
                    curtain(m, &solid, e[i], e[(i + 1) % 4], z - 1.5, z, z + 8.0, 1.6, false, rng);
                }
                let _ = c;
            }
            gatehouse(m, k, l, p2(-6.4, y0), p2(6.4, y0), z + 8.0, rng);
            let naves = max(5.0, (x * 2.0 / 7.0).floor()) as usize;
            let bay = (x * 2.0 - 2.0) / naves as f64;
            for i in 0..naves + 1 {
                let u = -x + 1.0 + i as f64 * bay;
                if i > 0 && i < naves {
                    arcade(m, k, p2(u, ym), p2(u, y1 - 0.8), z, 6.6);
                    if near {
                        // A second tier of arches, open between the two.
                        m.el(Kind::Beam, "upper arch wall");
                        m.cube(k.trim, u - 0.25, ym, z + 6.6, u + 0.25, y1 - 0.8, z + 7.4);
                    }
                }
                if i < naves {
                    let f = m.frame;
                    m.frame = turned(f, u + bay / 2.0, 0.0, 0.0, 0.0, 1.0);
                    m.gable(if k.cover == Mat::Marble || k.cover == Mat::Gold { Mat::ClayTile } else { k.cover }, k.stone, ym, -bay / 2.0 + 0.3, y1 - 0.8, bay / 2.0 - 0.3, z + 7.4, 0.5, 0.25, 0.14);
                    m.frame = f;
                }
            }
            arcade(m, k, p2(-x + 1.0, ym), p2(x - 1.0, ym), z, 7.2);
            for s in [-1.0, 1.0] {
                let (a, b) = (p2(s * (x - 4.4), y0 + 5.0), p2(s * (x - 4.4), ym));
                if s < 0.0 { arcade(m, k, b, a, z, 5.0) } else { arcade(m, k, a, b, z, 5.0) }
                m.el(Kind::Roof, "court roof");
                m.cube(if k.cover == Mat::Marble { k.stone } else { k.cover }, min(s * x, s * (x - 4.8)), y0 + 5.0, z + 5.0, max(s * x, s * (x - 4.8)), ym, z + 5.3);
            }
            let court = [-x + 6.5, y0 + 7.0, x - 6.5, ym - 2.5];
            match k.ward {
                3 => chahar(m, k, court, z, rng),
                1 => parterre(m, k, court, z, rng),
                _ => fill_ward(m, k, l, court, rng),
            }
            let t = tower(m, k, k.tower, k.crown, -x * 0.5, y0 + 1.0, max(3.2, h * 0.085), z - 1.5, z, z + 14.0 + h * 0.4, -PI / 2.0, &Vec::new(), rng);
            max(t, raise(m, k, l, main_, 0.0, h * 0.42, 0.0, h * 0.22, n, rng))
        }
        11 => {
            let s = h * 0.44;
            let t = raise(m, k, l, main_, 0.0, h * 0.18, 0.0, s, n, rng);
            for x in [-1.0, 1.0] {
                for y in [-1.0, 1.0] {
                    let (px, py) = (x * s * 1.22, h * 0.18 + y * s * 1.22);
                    let (floor, foot) = l.stand(px, py, 0.0, 3.0, 3.0);
                    tower(m, k, k.tower, k.crown, px, py, max(2.4, h * 0.056), foot, floor, floor + max(t - floor, 20.0) * 0.8, angle(y, x), &Vec::new(), rng);
                }
            }
            // The forecourt, with an arcade on three sides under small domes.
            let z = l.base;
            let c = [-h * 0.62, -h * 0.86, h * 0.62, -h * 0.38];
            let e = rect(c[0], c[1], c[2], c[3]);
            for i in [3usize, 0, 1] {
                arcade(m, k, e[(i + 1) % 4], e[i], z, 5.0);
                let q = along(e[i], e[(i + 1) % 4]);
                let back = [q.flat(-3.6, 3.8), q.flat(q.l + 3.6, 3.8)];
                let cut = q.l / 2.0 + 3.6;
                m.wall(Kind::Wall, k.stone, back[0], back[1], z - 0.8, 6.6, 0.8, &if i == 0 { vec![void(cut, 4.0, 0.8, 5.0, arch(k))] } else { Vec::new() });
                m.el(Kind::Slab, "portico roof");
                m.block(k.stone, &q, -3.6, q.l + 3.6, -0.3, 4.0, z + 5.0, z + 5.4);
                let d = max(2.0, (q.l / 4.6).floor()) as usize;
                for j in 0..d {
                    let p = q.flat((j as f64 + 0.5) * q.l / d as f64, 1.9);
                    m.dome(if k.cover == Mat::ClayTile { Mat::Concrete } else { k.cover }, p.x, p.y, z + 5.4, 1.7, 0.0, if near { 20 } else { 8 });
                }
            }
            let g = [c[0] + 4.0, c[1] + 4.0, c[2] - 4.0, c[3] - 2.0];
            match k.ward {
                3 => chahar(m, k, g, z, rng),
                1 => parterre(m, k, g, z, rng),
                _ => fill_ward(m, k, l, g, rng),
            }
            t
        }
        12 => {
            enclosure(m, k, l, &outline, hw * 0.9, r * 1.1, 2.6, 0, rng);
            // Houses in rings that climb to the abbey.
            for i in 0..4 {
                let share = 0.82 - 0.14 * i as f64;
                let count = (TAU * h * share / 10.5) as usize;
                for j in 0..count {
                    let a = (j as f64 + 0.5 * (i % 2) as f64) / count as f64 * TAU;
                    // Trees hold the back of the rock.
                    if sin(a) > 0.55 && i > 0 {
                        let (x, y) = (h * share * cos(a), h * 0.9 * share * sin(a));
                        m.tree(x, y, l.at(x, y), rng.range(6.0, 10.0), 0, rng);
                        continue;
                    }
                    if i == 0 && sin(a) < -0.99 {
                        continue;
                    }
                    cottage(m, k, l, h * share * cos(a), h * 0.9 * share * sin(a), a + PI / 2.0, rng);
                }
            }
            let was = m.leaves;
            m.leaves = if k.near { 130 } else { 40 };
            for _ in 0..if k.near { 190 } else { 24 } {
                let (a, share) = (rng.range(0.0, TAU), [0.33, 0.47, 0.61, 0.75][rng.below(4)] + rng.range(-0.02, 0.02));
                let (x, y) = (h * share * cos(a), h * 0.9 * share * sin(a));
                m.tree(x, y, l.at(x, y) - 0.3, rng.range(4.0, 9.0), 0, rng);
            }
            m.leaves = was;
            // Great buttressed halls hold the church up.
            let s = h * 0.24;
            let z = l.at(0.0, 0.0);
            let under = yard(-s * 1.2, -s * 1.35, s * 1.2, s * 1.35);
            m.el(Kind::Wall, "substructure");
            under.loft(m, k.stone, &[(1.6, 1.0, z - w * 0.17), (0.0, 1.0, z + 4.0), (0.4, 1.0, z + 4.2), (0.4, 1.0, z + 4.6), (0.0, 0.0, z + 4.6)]);
            for i in 0..4 {
                let e = along(under.p[i], under.p[(i + 1) % 4]);
                let c = max(3.0, (e.l / 4.4).floor()) as usize;
                for j in 0..c + 1 {
                    let u = j as f64 * e.l / c as f64;
                    m.block(k.stone, &e, u - 0.6, u + 0.6, -0.5, 1.9, z - w * 0.17, z + 2.8);
                    if j < c {
                        let v = u + e.l / c as f64 / 2.0;
                        m.block(k.trim, &e, v - 0.75, v + 0.75, -0.5, 0.75, z - 4.6, z + 1.6);
                        m.block(Mat::Rubber, &e, v - 0.5, v + 0.5, -0.5, 0.8, z - 4.2, z + 1.2);
                    }
                }
            }
            let f = m.frame;
            for x in [-1.0, 1.0] {
                m.frame = turned(f, x * s * 1.5, 0.2 * s, z - 6.0, 0.0, 1.0);
                hall(m, k, Use::Hall, s * 1.7, s * 0.7, -w * 0.13, 3, 4.4, [4, 2, 5], rng);
            }
            m.frame = turned(f, 0.0, 0.0, z + 4.6, 1.0, 0.0);
            let t = main(m, k, main_, s, n, 0.0, rng);
            m.frame = f;
            z + 4.6 + t
        }
        13 => {
            // Three wards, each on a higher base, with corner turrets.
            let z = l.base;
            let up = limit(w * 0.055, 4.5, 9.0);
            let wards = [[-h * 0.94, -h * 0.76, h * 0.94, h * 0.76, 0.0], [-h * 0.62, -h * 0.3, h * 0.7, h * 0.7, 1.0], [-h * 0.42, h * 0.02, h * 0.3, h * 0.62, 2.0]];
            for (i, q) in wards.iter().enumerate() {
                let low = if i == 0 { z - 3.0 } else { z + up * q[4] - 0.4 };
                let t = z + up * (q[4] + 1.0);
                let c = yard(q[0], q[1], q[2], q[3]);
                stone_base(m, k, &c, low, t, rng);
                m.el(Kind::Road, "ward");
                m.cube(if k.ward == 1 || k.ward == 4 { Mat::Grass } else { Mat::Earth }, q[0] + 0.8, q[1] + 0.8, t - 0.2, q[2] - 0.8, q[3] - 0.8, t + 0.05);
                let roofed = Look { crown: if k.crown == 1 || k.crown == 3 { 0 } else { k.crown }, ..*k };
                for j in 0..4 {
                    let e = along(c.p[j], c.p[(j + 1) % 4]);
                    let (a, b) = (e.flat(0.0, -1.2), e.flat(e.l, -1.2));
                    if j == 0 {
                        // Stairs rise through a gap to the timber gate.
                        let x = if i == 0 { 0.0 } else if i == 1 { h * 0.42 } else { -h * 0.18 };
                        let cut = x - q[0];
                        curtain(m, &roofed, a, e.flat(cut - 6.4, -1.2), t - 0.6, t, t + 0.3, 1.4, false, rng);
                        curtain(m, &roofed, e.flat(cut + 6.4, -1.2), b, t - 0.6, t, t + 0.3, 1.4, false, rng);
                        let f = m.frame;
                        m.frame = turned(f, 0.0, 0.0, 0.0, 1.0, 0.0);
                        let flat = Land { site: 0, base: t, rho: vec![1.0e6; 8], rise: 0.0, tilt: 0.0, deep: 1.0, road: Vec::new(), seed, steps: std::cell::RefCell::new(Vec::new()) };
                        gatehouse(m, k, &flat, p2(x - 6.4, q[1] + 1.2), p2(x + 6.4, q[1] + 1.2), t + 4.0, rng);
                        m.frame = f;
                        m.el(Kind::Stair, "ward stair");
                        let c = ceil((t - low) / 0.18) as usize;
                        for s in 0..c {
                            // A step is bedded 0.2 m into the ward it rises
                            // from, not half a metre, so that the foot of
                            // the flight is on the ground it starts from.
                            m.cube(Mat::Stone, x - 2.4, q[1] - (c - s) as f64 * 0.34, low - 0.2, x + 2.4, q[1] + 0.6, low + (s as f64 + 1.0) * (t - low) / c as f64);
                        }
                    } else {
                        curtain(m, &roofed, a, b, t - 0.6, t, t + 0.3, 1.4, false, rng);
                    }
                }
                if i < 2 {
                    for (j, p) in c.p.iter().enumerate() {
                        // Turrets of one or two tiers at the corners.
                        let (x, y) = (p.x + if j == 0 || j == 3 { 3.6 } else { -3.6 }, p.y + if j < 2 { 3.6 } else { -3.6 });
                        let f = m.frame;
                        m.frame = turned(f, x, y, t, 1.0, 0.0);
                        if k.crown == 5 {
                            tenshu(m, k, 4.0 + 0.6 * (2 - i) as f64, 2 + (j + i) % 2, -0.2, 0.06, rng);
                        } else {
                            tower(m, k, k.tower, k.crown, 0.0, 0.0, 3.4, -0.5, 0.0, 9.0, angle(p.y, p.x), &Vec::new(), rng);
                        }
                        m.frame = f;
                    }
                }
            }
            for i in 0..if near { 26 } else { 6 } {
                let (x, y) = (rng.range(-0.86, 0.86) * h, -h * rng.range(0.42, 0.66));
                if x > -7.0 && x < h * 0.42 + 8.0 && x > h * 0.42 - 8.0 || x > -7.0 && x < 7.0 {
                    continue;
                }
                m.tree(x, y, z + up, rng.range(4.0, 9.0), if i % 3 == 0 { 1 } else { 0 }, rng);
            }
            let f = m.frame;
            m.frame = turned(f, -h * 0.06, h * 0.34, z + up * 3.0, 1.0, 0.0);
            let t = main(m, k, main_, h * 0.24, n + 1, -0.3, rng);
            m.frame = f;
            z + up * 3.0 + t
        }
        14 => {
            // Leaning blocks shoulder to shoulder up the slope.
            let c = 7;
            let tib = Look { period: 8, ..*k };
            for i in 0..c {
                let u = (i as f64 + 0.5) / c as f64 * 2.0 - 1.0;
                let mid = if u < 0.0 { -u } else { u };
                if mid < 0.2 {
                    continue;
                }
                let (x, y) = (u * h * 0.86, h * (0.1 + rng.range(-0.05, 0.05)));
                let (ww, d) = (h * 0.3, h * 0.26);
                let (floor, foot) = l.stand(x, y, 0.0, ww / 2.0, d / 2.0);
                let f = m.frame;
                m.frame = turned(f, x, y, floor, 1.0, 0.0);
                let up = 4.0 * n as f64 * lerp(1.0, 0.5, mid) * rng.range(0.9, 1.12);
                if k.period == 8 || k.stone == Mat::Whitewash {
                    battered(m, &tib, ww, d, foot - floor, up, rng);
                } else {
                    hall(m, k, Use::Range, ww, d, foot - floor, max(2.0, (up / 4.2).floor()) as usize, 4.2, [1, 2, 2], rng);
                }
                m.frame = f;
            }
            // Zigzag stairs with thick parapets on the hillside.
            let (y0, y1) = (-h * 0.46, -h * 0.08);
            let turns = 5;
            for s in [-1.0, 1.0] {
                for i in 0..turns {
                    let (t0, t1) = (i as f64 / turns as f64, (i as f64 + 1.0) / turns as f64);
                    let (xa, xb) = if i % 2 == 0 { (0.62, 0.12) } else { (0.12, 0.62) };
                    let a = p2(s * h * xa, lerp(y0, y1, t0));
                    let b = p2(s * h * xb, lerp(y0, y1, t1));
                    let e = along(a, b);
                    let parts = 20;
                    // The steps are bedded into the slope. What is buried is
                    // a footing under the flight and not a part of it, so
                    // the foot of the flight stands on the hill and not
                    // three metres inside it.
                    m.el(Kind::Footing, "stair footing");
                    for j in 0..parts {
                        let (u0, u1) = (j as f64 / parts as f64 * e.l, (j as f64 + 1.0) / parts as f64 * e.l);
                        let q = e.flat((u0 + u1) / 2.0, 0.0);
                        let z = l.at(q.x, q.y) + 0.5;
                        m.block(Mat::Paving, &e, u0, u1, -1.7, 1.7, z - 3.0, z - 0.4);
                        for v in [-1.95, 1.95] {
                            m.block(k.stone, &e, u0, u1 + 0.05, v - 0.35, v + 0.35, z - 3.6, z - 0.4);
                        }
                    }
                    m.el(Kind::Stair, "hill stair");
                    for j in 0..parts {
                        let (u0, u1) = (j as f64 / parts as f64 * e.l, (j as f64 + 1.0) / parts as f64 * e.l);
                        let q = e.flat((u0 + u1) / 2.0, 0.0);
                        let z = l.at(q.x, q.y) + 0.5;
                        m.block(Mat::Paving, &e, u0, u1, -1.7, 1.7, z - 0.4, z);
                        for v in [-1.95, 1.95] {
                            m.block(k.stone, &e, u0, u1 + 0.05, v - 0.35, v + 0.35, z - 0.4, z + 1.1);
                            m.block(k.trim, &e, u0, u1 + 0.05, v - 0.42, v + 0.42, z + 1.1, z + 1.3);
                        }
                    }
                }
            }
            let low = Look { crown: if k.crown == 5 { 8 } else { k.crown }, ..*k };
            let mut p = outline.clone();
            p[2] = p2(h, h * 0.38);
            p[3] = p2(-h, h * 0.38);
            enclosure(m, &low, l, &p, 5.5, r, 4.0, 0, rng);
            raise(m, k, l, main_, 0.0, h * 0.16, 0.0, h * 0.24, n + 2, rng)
        }
        _ => {
            let t = raise(m, k, l, main_, 0.0, h * 0.08, 0.0, h * 0.42, n, rng);
            // A bell tower apart, a low wall and a paved square.
            let (x, y) = (h * 0.56, h * 0.5);
            let (floor, foot) = l.stand(x, y, 0.0, 3.0, 3.0);
            tower(m, k, if k.tower == 6 { 6 } else { 7 }, k.crown, x, y, max(2.8, h * 0.08), foot, floor, floor + 12.0 + n as f64 * 3.0, -PI / 2.0, &Vec::new(), rng);
            let low = Look { gate: k.gate, ..*k };
            let e = rect(-h * 0.7, -h * 0.7, h * 0.7, h * 0.7);
            for i in 1..4 {
                let (a, b) = (e[i], e[(i + 1) % 4]);
                let z = l.base;
                curtain(m, &low, a, b, z - 1.2, z, z + 3.4, 0.9, false, rng);
            }
            fill_ward(m, k, l, [-h * 0.66, h * 0.48, h * 0.3, h * 0.66], rng);
            t
        }
    };
    steps(m, k, l);
    let b = l.rho.iter().fold(0.0, |a: f64, b| max(a, *b));
    let ex = min(b + 6.0, h * 1.25 + 8.0);
    m.focus = Some([-ex, -max(l.rim(0.0, -1.0), h * 0.6) - 6.0, 0.0, ex, max(l.rim(0.0, 1.0), h * 0.6) + 6.0, top]);
    let q = most + if l.site == 0 { 6.0 } else { l.deep + 9.0 };
    m.lot = Some([-q, -q, q, q]);
    m.fact("Main building", format!("{:.0} m to the top", top - l.base));
    if l.base > 5.0 {
        m.fact("Rock below the walls", format!("{:.0} m", l.base));
    }
    top
}

/// A low balustrade along a line, for platforms.
fn crown_line(m: &mut Model, k: &Look, l: &Line, z: f64) {
    m.el(Kind::Ornament, "balustrade");
    m.block(k.trim, l, 0.0, l.l, -0.28, -0.08, z, z + 0.16);
    m.block(k.trim, l, 0.0, l.l, -0.3, -0.06, z + 0.82, z + 0.96);
    let step = if k.near { 1.6 } else { 6.0 };
    for i in 0..(l.l / step) as usize + 1 {
        m.block(k.trim, l, i as f64 * step, i as f64 * step + 0.22, -0.32, -0.04, z, z + 1.1);
    }
    for i in 0..if k.near { (l.l / 0.4) as usize } else { 0 } {
        m.block(k.trim, l, i as f64 * 0.4, i as f64 * 0.4 + 0.1, -0.22, -0.14, z + 0.16, z + 0.82);
    }
}
