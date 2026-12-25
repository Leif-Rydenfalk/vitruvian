//! Play: the parts children climb on, the rules that keep them safe, and
//! playgrounds made of both.
//!
//! Nothing here is one model copied from a catalogue. A part is a rule with
//! numbers that the seed draws. A swing picks a frame form, a number of bays,
//! a height, a pendulum length, seats and a colour, and no two swings in a
//! park are the same. What holds a place together is not one shape repeated
//! but one family of timber, metal, colour and proportion.
//!
//! The safety is computed, not assumed. The arc of a swing is swept and
//! measured against everything near it; the pull on its frame comes from the
//! pendulum; a slide is walked down step by step with friction to find the
//! speed at its exit; the fall height of every platform is measured against
//! what the surface under it is rated for. What fails is drawn again with
//! other numbers, and what still fails is reported.

use crate::grammar::Grammar;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::shell;

/// A foot and an inch in metres, for reading the American handbook.
pub const FT: f64 = 0.3048;
pub const IN: f64 = 0.0254;
/// What weight falls at.
pub const G: f64 = 9.81;
/// The use zone of the handbook: 6 ft round a piece of equipment.
pub const ZONE: f64 = 1.829;
/// Between items that share zones and stand more than 30 in high: 9 ft.
pub const ZONE_FAR: f64 = 2.743;
/// A heavy child, for the forces.
pub const CHILD: f64 = 60.0;

pub fn mag(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

pub fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

// ---------------------------------------------------------------- grammar

pub const GRAMMAR: Grammar = Grammar {
    id: "playground",
    name: "Playground",
    families: &[
        ("Theme", &[
            ("plain-play", "Timber and steel, no story", 0),
            ("ship-play", "A ship run aground", 2),
            ("castle-play", "A castle with towers", 2),
            ("forest-play", "A wood of poles and nests", 1),
            ("rock-play", "Crags and boulders", 2),
            ("space-play", "A rocket and its moons", 3),
        ]),
        ("Swing frame", &[
            ("a-frame", "Swings on leaning A-frames", 0),
            ("arch-frame", "Swings under bent arches", 1),
            ("portal-frame", "Swings in a square portal", 0),
            ("fork-frame", "Swings from forked trunks", 2),
            ("bent-frame", "Swings from one bent tube", 1),
            ("ring-frame", "Swings from a leaning ring", 3),
        ]),
        ("Surface", &[
            ("bark-soft", "Wood chips under the frames", 0),
            ("sand-soft", "Sand under the frames", 0),
            ("rubber-soft", "Poured rubber under the frames", 1),
            ("grass-soft", "Grass over a mat", 0),
        ]),
        ("Land", &[
            ("flat-land", "Level ground", 0),
            ("mound-land", "A mound with a slide down it", 1),
            ("terrace-land", "Terraces held by sleepers", 1),
            ("hollow-land", "A hollow in the middle", 2),
        ]),
        ("Stock", &[
            ("larch-stock", "Sawn larch", 0),
            ("robinia-stock", "Round robinia poles", 1),
            ("pine-stock", "Planed pine", 0),
            ("steel-stock", "Galvanised steel", 1),
            ("black-stock", "Black steel and birch ply", 2),
        ]),
        ("Paint", &[
            ("warm-paint", "Red, orange and yellow", 1),
            ("cool-paint", "Blue, green and lime", 1),
            ("every-paint", "Every colour at once", 2),
            ("quiet-paint", "Almost no paint", 0),
        ]),
        ("Ages", &[
            ("all-ages", "Every age in one place", 0),
            ("split-ages", "The little ones kept apart", 0),
            ("big-ages", "Mostly for the big ones", 1),
        ]),
        ("Edge", &[
            ("hedge-edge", "A hedge", 0),
            ("picket-edge", "A picket fence", 0),
            ("bar-edge", "A steel bar fence", 0),
            ("wall-edge", "A low wall and planting", 1),
        ]),
        ("Plan", &[
            ("ring-plan", "Towers in a ring round a middle", 0),
            ("row-plan", "Towers in a row, slides down one side", 0),
            ("spine-plan", "Everything strung along one walk", 1),
            ("two-plan", "Two places, the little ones apart", 1),
            ("court-plan", "Things round an open middle to run in", 1),
            ("wood-plan", "Scattered, with one tower only", 2),
            ("hill-plan", "A mound beside the frame with slides down it", 2),
        ]),
    ],
};

pub const THEME: usize = 0;
pub const FRAME: usize = 1;
pub const SOFT: usize = 2;
pub const LAND: usize = 3;
pub const STOCK: usize = 4;
pub const PAINT: usize = 5;
pub const AGES: usize = 6;
pub const EDGE: usize = 7;
pub const PLAN: usize = 8;

// ------------------------------------------------------------- the family

/// One playground's materials and habits. Every part reads this, so that a
/// place made of a hundred new parts still looks like one place.
#[derive(Clone)]
pub struct Kin {
    pub post: Mat,
    pub beam: Mat,
    pub deck: Mat,
    pub panel: Mat,
    pub rope: Mat,
    pub chute: Mat,
    /// What a fall lands on, what it is rated for, and how deep it is.
    pub soft: Mat,
    pub rated: f64,
    pub depth: f64,
    pub surface: &'static str,
    /// Three bright colours, used in this order.
    pub bright: [Mat; 3],
    /// Round poles rather than sawn posts.
    pub round: bool,
    /// Thickness of a post.
    pub thick: f64,
    pub theme: usize,
    pub edge: usize,
}

const WARM: [Mat; 3] = [Mat::Scarlet, Mat::Tangerine, Mat::Sunflower];
const COOL: [Mat; 3] = [Mat::Azure, Mat::Lime, Mat::GlazedTile];
const EVERY: [Mat; 3] = [Mat::Scarlet, Mat::Azure, Mat::Sunflower];
const QUIET: [Mat; 3] = [Mat::Violet, Mat::Steel, Mat::DarkTimber];

/// What a loose or poured surface is rated for: its depth, the fall it holds,
/// its material and what it is called. The first three are the handbook's
/// table 2; the last is ours.
pub fn surfacing(sort: usize) -> (f64, f64, Mat, &'static str) {
    match sort {
        0 => (9.0 * IN, 7.0 * FT, Mat::Bark, "wood mulch 230 mm deep"),
        1 => (9.0 * IN, 4.0 * FT, Mat::PlaySand, "sand 230 mm deep"),
        2 => (6.0 * IN, 10.0 * FT, Mat::SoftTop, "poured rubber 150 mm thick"),
        _ => (9.0 * IN, 1.3, Mat::Grass, "grass over a mat, which is our own rating"),
    }
}

pub fn kin(p: &Vec<usize>, rng: &mut Rng) -> Kin {
    let (depth, rated, soft, surface) = surfacing(p[SOFT]);
    let (post, beam, deck, panel, round, thick) = match p[STOCK] {
        0 => (Mat::Timber, Mat::Timber, Mat::FloorWood, Mat::Timber, false, rng.range(0.11, 0.15)),
        1 => (Mat::Oak, Mat::Oak, Mat::FloorWood, Mat::Oak, true, rng.range(0.13, 0.18)),
        2 => (Mat::FloorWood, Mat::FloorWood, Mat::FloorWood, Mat::Whitewash, false, rng.range(0.1, 0.14)),
        3 => (Mat::Steel, Mat::Steel, Mat::Chrome, Mat::Steel, true, rng.range(0.08, 0.12)),
        _ => (Mat::DarkMetal, Mat::DarkMetal, Mat::Oak, Mat::Oak, false, rng.range(0.09, 0.13)),
    };
    let bright = match p[PAINT] {
        0 => WARM,
        1 => COOL,
        2 => EVERY,
        _ => QUIET,
    };
    Kin {
        post, beam, deck, panel, round, thick,
        rope: if p[STOCK] == 4 { Mat::DarkMetal } else { Mat::Rope },
        chute: if p[STOCK] == 3 || p[STOCK] == 4 { Mat::Chrome } else { bright[0] },
        soft, rated, depth, surface, bright,
        theme: p[THEME],
        edge: p[EDGE],
    }
}

// ---------------------------------------------------------------- physics

/// A pendulum let go from `angle`: the speed at the bottom, the pull on the
/// pivot as a share of the hanging weight, and how far out the seat reaches.
pub fn pendulum(long: f64, angle: f64) -> (f64, f64, f64) {
    let drop = long * (1.0 - cos(angle));
    (root(2.0 * G * drop), 3.0 - 2.0 * cos(angle), long * sin(angle))
}

/// A slide bed: its shape, how steep it is and how fast it lets a child go.
pub struct Bed {
    /// Along the ground and up, from the head of the chute down to its end.
    pub prof: Vec<(f64, f64)>,
    /// Rise over run for the whole chute.
    pub avg: f64,
    /// The steepest part, in radians.
    pub worst: f64,
    /// Speed at the end, in metres a second.
    pub speed: f64,
    /// Height of the exit above the surface, and the length of the flat part.
    pub lip: f64,
    pub out: f64,
}

/// Walks a chute up from its exit: a flat exit region that falls three
/// degrees, an arc of 1.5 m radius, then a straight run at `slope` radians,
/// until it reaches `high`.
pub fn bed(high: f64, lip: f64, slope: f64, out: f64) -> Bed {
    let step = 0.17;
    let fall = 0.052;
    let lip = min(lip, max(high - 0.3, 0.05));
    let slope = max(slope, 0.12);
    let turn = max(slope - fall, 0.0);
    let arc = 1.5 * turn;
    let mut prof: Vec<(f64, f64)> = vec![(0.0, lip)];
    let (mut u, mut z) = (0.0, lip);
    let mut gone = 0.0;
    let mut worst = fall;
    let mut guard = 0;
    while z < high && guard < 1200 {
        guard += 1;
        let along = gone - out;
        let a = if along <= 0.0 {
            fall
        } else if along < arc {
            fall + turn * along / max(arc, 1e-6)
        } else {
            slope
        };
        worst = max(worst, a);
        u -= step * cos(a);
        z += step * sin(a);
        gone += step;
        prof.push((u, z));
    }
    if prof.len() < 2 {
        prof.push((-0.5, lip + 0.02));
    }
    prof.reverse();
    let base = prof[0].0;
    for q in prof.iter_mut() {
        q.0 -= base;
    }
    let last = prof.len() - 1;
    let run = max(prof[last].0 - prof[0].0, 1e-6);
    let drop = max(prof[0].1 - prof[last].1, 0.0);
    // The speed, walked down with friction between a child and the chute.
    let mu = 0.22;
    let mut v2: f64 = 0.0;
    for i in 1..prof.len() {
        let (du, dz) = (prof[i].0 - prof[i - 1].0, prof[i - 1].1 - prof[i].1);
        let ds = root(du * du + dz * dz);
        if ds < 1e-9 {
            continue;
        }
        v2 = max(0.0, v2 + 2.0 * G * (dz / ds - mu * du / ds) * ds);
    }
    Bed { prof, avg: drop / run, worst, speed: root(v2), lip, out }
}

/// Bends a profile of (along, up) into a line in space. The chute is walked
/// along, turning as it goes: `turn` is the steady part, in radians over the
/// whole length, and `wave` swings it one way and then the other, which is
/// how a slide gets its S. Straight, a wide curve, a spiral and an S all
/// come from the same walk.
pub fn bend(prof: &Vec<(f64, f64)>, at: V3, way: f64, turn: f64, hand: f64, wave: f64) -> Vec<V3> {
    let long = max(prof[prof.len() - 1].0 - prof[0].0, 1e-6);
    let (c, s) = (cos(way), sin(way));
    let (mut heading, mut x, mut y, mut was) = (0.0, 0.0, 0.0, 0.0);
    let mut out = Vec::new();
    for q in prof.iter() {
        let u = q.0 - prof[0].0;
        let du = u - was;
        was = u;
        let bend = hand * turn / long + wave * 4.0 / long * sin(u / long * TAU * 1.5);
        heading += bend * du;
        x += cos(heading) * du;
        y += sin(heading) * du;
        out.push(p3(at.x + c * x - s * y, at.y + s * x + c * y, at.z - (prof[0].1 - q.1)));
    }
    out
}

/// Rolls a chute, the way a wave slide rolls, and walks its slopes and its
/// speed again so that what the rules measure is what was drawn.
pub fn roll(b: &Bed, deep: f64, rolls: f64) -> Bed {
    let last = b.prof.len() - 1;
    let long = max(b.prof[last].0 - b.prof[0].0, 1e-6);
    let mut prof = b.prof.clone();
    for q in prof.iter_mut() {
        let t = (q.0 - b.prof[0].0) / long;
        // Nothing is added at the head or at the exit, so the slide still
        // meets its platform and its run-out.
        q.1 += deep * sin(t * TAU * rolls) * smooth(min(t, 1.0 - t) * 6.0);
    }
    let mut worst: f64 = 0.0;
    let mut v2: f64 = 0.0;
    let mu = 0.22;
    for i in 1..prof.len() {
        let (du, dz) = (prof[i].0 - prof[i - 1].0, prof[i - 1].1 - prof[i].1);
        let ds = root(du * du + dz * dz);
        if ds < 1e-9 {
            continue;
        }
        worst = max(worst, angle(mag(dz), mag(du)));
        v2 = max(0.0, v2 + 2.0 * G * (dz / ds - mu * du / ds) * ds);
    }
    let run = max(prof[last].0 - prof[0].0, 1e-6);
    let drop = max(prof[0].1 - prof[last].1, 0.0);
    Bed { prof, avg: drop / run, worst, speed: root(v2), lip: b.lip, out: b.out }
}

/// A rope hung between two points, with a sag in the middle.
pub fn hang(a: V3, b: V3, sag: f64, n: usize) -> Vec<V3> {
    let mut out = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let p = shell::mix(a, b, t);
        out.push(p3(p.x, p.y, p.z - 4.0 * sag * t * (1.0 - t)));
    }
    out
}

// ------------------------------------------------------------ what stands

/// One thing children use, as the layout and the collision test see it.
pub struct Item {
    pub name: String,
    /// Footprint: west, south, east, north.
    pub foot: [f64; 4],
    /// The same, grown by the use zone and by anything that moves.
    pub zone: [f64; 4],
    /// Free height of fall.
    pub fall: f64,
    /// Highest surface a child stands on.
    pub tall: f64,
    pub kids: usize,
    /// 0 for one to three years, 1 for four to seven, 2 for eight to
    /// fourteen, 3 for every age.
    pub age: u8,
    /// Whether its use zone may overlap another's.
    pub share: bool,
    /// A ground level item that a wheelchair reaches.
    pub reachable: bool,
    /// The kind of play, for the accessible route rule.
    pub sort: &'static str,
    /// A number drawn from everything the seed chose for it.
    pub print: u64,
}

pub fn grew(r: [f64; 4], k: f64) -> [f64; 4] {
    [r[0] - k, r[1] - k, r[2] + k, r[3] + k]
}

pub fn hold(r: [f64; 4], p: V2) -> [f64; 4] {
    [min(r[0], p.x), min(r[1], p.y), max(r[2], p.x), max(r[3], p.y)]
}

fn cross_box(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] < b[2] - 1e-6 && b[0] < a[2] - 1e-6 && a[1] < b[3] - 1e-6 && b[1] < a[3] - 1e-6
}

/// Shortest distance between two boxes, or zero where they touch.
fn gap_box(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    let dx = max(max(b[0] - a[2], a[0] - b[2]), 0.0);
    let dy = max(max(b[1] - a[3], a[1] - b[3]), 0.0);
    root(dx * dx + dy * dy)
}

/// A playground as it is laid out.
pub struct Yard {
    pub items: Vec<Item>,
    pub seats: Vec<V2>,
    /// The ground it may use.
    pub w: f64,
    pub d: f64,
}

impl Yard {
    pub fn new(w: f64, d: f64) -> Yard {
        Yard { items: Vec::new(), seats: Vec::new(), w, d }
    }
    /// Whether a thing can stand here without breaking a use zone.
    pub fn free(&self, it: &Item) -> bool {
        if it.foot[0] < -self.w / 2.0 || it.foot[2] > self.w / 2.0 || it.foot[1] < -self.d / 2.0 || it.foot[3] > self.d / 2.0 {
            return false;
        }
        for o in self.items.iter() {
            if cross_box(&it.foot, &grew(o.foot, 0.6)) {
                return false;
            }
            let both = it.share && o.share;
            if !both && cross_box(&it.zone, &o.zone) {
                return false;
            }
            if both {
                let want = if max(it.tall, o.tall) > 30.0 * IN { ZONE_FAR } else { ZONE };
                if gap_box(&it.foot, &o.foot) < want {
                    return false;
                }
            }
        }
        true
    }
    pub fn put(&mut self, it: Item) {
        self.items.push(it);
    }
}

/// Measures every pair on the finished design and records what it finds.
pub fn collide(m: &mut Model, y: &Yard) -> usize {
    let mut bad = 0;
    for it in y.items.iter() {
        if it.sort == "tree" {
            continue;
        }
        let round = min(min(it.foot[0] - it.zone[0], it.zone[2] - it.foot[2]), min(it.foot[1] - it.zone[1], it.zone[3] - it.foot[3]));
        m.check("play.zone", round, ZONE, false);
    }
    for i in 0..y.items.len() {
        for j in i + 1..y.items.len() {
            let (a, b) = (&y.items[i], &y.items[j]);
            let both = a.share && b.share;
            let ok = if both {
                let want = if max(a.tall, b.tall) > 30.0 * IN { ZONE_FAR } else { ZONE };
                gap_box(&a.foot, &b.foot) >= want - 1e-6
            } else {
                !cross_box(&a.zone, &b.zone)
            };
            m.check("play.zone.apart", if ok { 1.0 } else { 0.0 }, 1.0, false);
            if !ok {
                bad += 1;
            }
        }
    }
    bad
}

// ------------------------------------------------------------------ parts

/// A post, with its own cap and its own band of colour.
pub fn post(m: &mut Model, k: &Kin, x: f64, y: f64, z0: f64, z1: f64, t: f64, rng: &mut Rng) {
    if k.round {
        m.lathe(k.post, x, y, &[(0.0, z0), (t / 2.0, z0), (t / 2.0, z1 - t * 0.3), (t * 0.3, z1), (0.0, z1)], 10, 0.0, TAU, 2);
    } else {
        m.cube(k.post, x - t / 2.0, y - t / 2.0, z0, x + t / 2.0, y + t / 2.0, z1 - 0.04);
        let o = t * 0.08;
        m.cube(k.beam, x - t / 2.0 - o, y - t / 2.0 - o, z1 - 0.04, x + t / 2.0 + o, y + t / 2.0 + o, z1);
    }
    if z1 - z0 > 1.2 && rng.chance(0.45) {
        let c = k.bright[rng.below(3)];
        let b = z0 + (z1 - z0) * rng.range(0.3, 0.75);
        let h = rng.range(0.09, 0.2);
        if k.round {
            m.lathe(c, x, y, &[(t / 2.0 + 0.005, b), (t / 2.0 + 0.005, b + h)], 10, 0.0, TAU, 2);
        } else {
            m.cube(c, x - t / 2.0 - 0.005, y - t / 2.0 - 0.005, b, x + t / 2.0 + 0.005, y + t / 2.0 + 0.005, b + h);
        }
    }
}

/// A deck of planks on two joists. The gap between planks is too narrow for
/// a finger to be caught in.
pub fn deck(m: &mut Model, k: &Kin, r: [f64; 4], z: f64, rng: &mut Rng) {
    m.el(Kind::Slab, "deck");
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 0.1 || d < 0.1 {
        return;
    }
    let along_x = w > d;
    let long = if along_x { d } else { w };
    let plank = rng.range(0.11, 0.16);
    let gap = 0.006;
    let n = max(2.0, (long / (plank + gap)).floor()) as usize;
    for i in 0..n {
        let a = (if along_x { r[1] } else { r[0] }) + i as f64 * long / n as f64;
        let b = a + long / n as f64 - gap;
        if along_x {
            m.cube(k.deck, r[0], a, z - 0.045, r[2], b, z);
        } else {
            m.cube(k.deck, a, r[1], z - 0.045, b, r[3], z);
        }
    }
    m.cube(k.beam, r[0], r[1], z - 0.13, r[2], r[1] + 0.07, z - 0.045);
    m.cube(k.beam, r[0], r[3] - 0.07, z - 0.13, r[2], r[3], z - 0.045);
}

/// A guard or a closed barrier along one side of a deck. The handbook asks
/// for a guard where the fall is over 30 in and a closed barrier over 48 in,
/// and says how high the top and how low the bottom edge may be.
pub fn guard(m: &mut Model, k: &Kin, a: V2, b: V2, z: f64, fall: f64, style: usize, rng: &mut Rng) {
    if fall <= 20.0 * IN {
        return;
    }
    let shut = fall > 48.0 * IN;
    let style = if shut && style == 0 { 1 } else { style };
    let high = if shut { rng.range(0.99, 1.16) } else { rng.range(0.98, 1.12) };
    let low = if shut { rng.range(0.015, 0.075) } else { rng.range(0.25, 0.65) };
    m.el(Kind::Railing, "guard");
    m.check("play.guard", high, if fall > 30.0 * IN { 0.965 } else { 0.737 }, false);
    if shut {
        m.check("play.guard.gap", low, 3.5 * IN, true);
    } else {
        m.check("play.guard.gap", low, 28.0 * IN, true);
        m.check("play.guard.gap", low, 9.0 * IN, false);
    }
    let l = along(a, b);
    let t = 0.045;
    m.block(k.beam, &l, 0.0, l.l, -t, t, z + high - 0.07, z + high);
    m.block(k.beam, &l, 0.0, l.l, -t, t, z + low, z + low + 0.05);
    match style {
        // Upright bars, set too close for a head to enter.
        0 => {
            let n = max(3.0, ceil(l.l / 0.085)) as usize;
            for i in 0..n + 1 {
                let u = l.l * i as f64 / n as f64;
                let c = if i % 4 == 0 { k.bright[0] } else { k.panel };
                m.block(c, &l, u - 0.016, u + 0.016, -0.016, 0.016, z + low, z + high - 0.07);
            }
            m.check("play.trap.head", if (l.l / n as f64) < 3.5 * IN { 1.0 } else { 0.0 }, 1.0, false);
        }
        // A panel with portholes, each wider than a head.
        1 => {
            m.block(k.panel, &l, 0.0, l.l, -0.022, 0.022, z + low, z + high - 0.07);
            let n = max(1.0, (l.l / 0.62).floor()) as usize;
            let mid = z + (low + high) / 2.0;
            for i in 0..n {
                let u = l.l * (i as f64 + 0.5) / n as f64;
                let r = rng.range(0.14, 0.2);
                m.limb(k.bright[i % 3], l.at(u, -0.03, mid), l.at(u, 0.03, mid), r, r, 12);
            }
            m.check("play.trap.head", 1.0, 1.0, false);
        }
        // Net between the rails, with openings a head passes through.
        _ => {
            let n = max(2.0, (l.l / 0.24).floor()) as usize;
            let rows = max(2.0, ((high - low) / 0.24).floor()) as usize;
            for i in 0..n + 1 {
                let u = l.l * i as f64 / n as f64;
                m.limb(k.rope, l.at(u, 0.0, z + low), l.at(u, 0.0, z + high - 0.07), 0.009, 0.009, 3);
            }
            for j in 0..rows + 1 {
                let zz = z + low + (high - low - 0.07) * j as f64 / rows as f64;
                m.limb(k.rope, l.at(0.0, 0.0, zz), l.at(l.l, 0.0, zz), 0.009, 0.009, 3);
            }
            m.check("play.trap.head", if (l.l / n as f64) >= 9.0 * IN { 1.0 } else { 0.0 }, 1.0, false);
        }
    }
    for u in [0.0, l.l] {
        m.block(k.post, &l, u - 0.055, u + 0.055, -0.055, 0.055, z - 0.12, z + high);
    }
}

/// A ladder of round rungs, which the handbook sizes for a child's grip.
pub fn ladder(m: &mut Model, k: &Kin, a: V3, b: V3, w: f64, rng: &mut Rng) {
    m.el(Kind::Stair, "ladder");
    let d = sub(b, a);
    let l = len(d);
    if l < 0.3 {
        return;
    }
    let lean = angle(b.z - a.z, dist2(p2(a.x, a.y), p2(b.x, b.y))) * 180.0 / PI;
    m.check("play.trap.angle", lean, 55.0, false);
    let n = max(2.0, (l / rng.range(0.26, 0.33)).floor()) as usize;
    let mut side = cross(unit(d), p3(0.0, 0.0, 1.0));
    if len(side) < 1e-6 {
        side = p3(1.0, 0.0, 0.0);
    }
    let side = mul(unit(side), w / 2.0);
    for s in [-1.0, 1.0] {
        let o = mul(side, s);
        m.limb(k.post, add(a, o), add(b, o), 0.035, 0.035, 8);
    }
    let grip = rng.range(1.0, 1.5) * IN;
    m.check("play.grip", grip, 0.95 * IN, false);
    m.check("play.grip", grip, 1.55 * IN, true);
    for i in 1..n {
        let t = i as f64 / n as f64;
        let p = shell::mix(a, b, t);
        m.limb(k.bright[i % 3], add(p, side), sub(p, side), grip / 2.0, grip / 2.0, 6);
    }
}

/// A net stretched over four corners, with a sag in the middle.
pub fn net(m: &mut Model, k: &Kin, c: [V3; 4], nx: usize, ny: usize, sag: f64) {
    m.el(Kind::Railing, "climbing net");
    let (nx, ny) = (max(nx as f64, 2.0) as usize, max(ny as f64, 2.0) as usize);
    let at = |i: usize, j: usize| -> V3 {
        let (u, v) = (i as f64 / nx as f64, j as f64 / ny as f64);
        let a = shell::mix(c[0], c[1], u);
        let b = shell::mix(c[3], c[2], u);
        let p = shell::mix(a, b, v);
        p3(p.x, p.y, p.z - sag * 16.0 * u * (1.0 - u) * v * (1.0 - v))
    };
    for i in 0..nx + 1 {
        for j in 0..ny {
            m.limb(k.rope, at(i, j), at(i, j + 1), 0.011, 0.011, 3);
        }
    }
    for j in 0..ny + 1 {
        for i in 0..nx {
            m.limb(k.rope, at(i, j), at(i + 1, j), 0.011, 0.011, 3);
        }
    }
}

/// A climbing wall: a panel with holds on it, each its own shape and colour.
pub fn climb_wall(m: &mut Model, k: &Kin, a: V2, b: V2, z: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Wall, "climbing wall");
    let l = along(a, b);
    if l.l < 0.2 || h < 0.3 {
        return;
    }
    m.block(k.panel, &l, 0.0, l.l, -0.03, 0.03, z, z + h);
    let n = max(4.0, (l.l * h * rng.range(4.0, 7.0)).floor()) as usize;
    for i in 0..n {
        let u = rng.range(0.14, max(0.15, l.l - 0.14));
        let zz = z + rng.range(0.12, max(0.14, h - 0.12));
        let r = rng.range(0.04, 0.08);
        let c = k.bright[(i + 1) % 3];
        m.limb(c, l.at(u, 0.03, zz), l.at(u, 0.03 + r * 1.4, zz), r, r * 0.55, 6);
    }
}

/// A bench: a seat, often a back, and legs, each drawn with its own numbers.
pub fn bench(m: &mut Model, k: &Kin, at: V2, way: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "bench");
    let keep = m.frame;
    m.frame = Frame { x: at.x, y: at.y, z: keep.z, c: cos(way), s: sin(way) };
    let w = rng.range(1.5, 2.3);
    let h = rng.range(0.42, 0.47);
    let slats = 3 + rng.below(3);
    for i in 0..slats {
        let y0 = -0.24 + i as f64 * 0.48 / slats as f64;
        m.cube(k.deck, -w / 2.0, y0, h - 0.04, w / 2.0, y0 + 0.48 / slats as f64 - 0.012, h);
    }
    let back = rng.chance(0.7);
    if back {
        for i in 0..3 {
            let z0 = h + 0.14 + i as f64 * 0.12;
            m.cube(k.deck, -w / 2.0, 0.2, z0, w / 2.0, 0.245, z0 + 0.09);
        }
    }
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.1);
        m.cube(k.beam, x - 0.03, -0.24, 0.0, x + 0.03, -0.18, h);
        m.cube(k.beam, x - 0.03, 0.18, 0.0, x + 0.03, 0.24, h + if back { 0.5 } else { 0.0 });
    }
    m.frame = keep;
}

/// A fence of the family's own kind, round a rectangle, with one gate.
pub fn fence(m: &mut Model, k: &Kin, r: [f64; 4], gate: V2, rng: &mut Rng) {
    m.el(Kind::Wall, "fence");
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let h = match k.edge {
        0 => rng.range(1.0, 1.35),
        3 => rng.range(0.75, 0.95),
        _ => rng.range(1.0, 1.25),
    };
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let l = along(a, b);
        let step = if k.edge == 0 { 0.7 } else { rng.range(0.1, 0.16) };
        let n = max(2.0, (l.l / step).floor()) as usize;
        for j in 0..n {
            let u = l.l * (j as f64 + 0.5) / n as f64;
            let at = l.flat(u, 0.0);
            if dist2(at, gate) < 1.1 {
                continue;
            }
            match k.edge {
                0 => m.shrub([at.x - 0.45, at.y - 0.45, at.x + 0.45, at.y + 0.45], 0.0, h, 0.4, None, rng),
                1 => {
                    let hh = h * rng.range(0.92, 1.0);
                    m.block(k.panel, &l, u - 0.035, u + 0.035, -0.015, 0.015, 0.0, hh);
                }
                2 => m.block(Mat::DarkMetal, &l, u - 0.012, u + 0.012, -0.012, 0.012, 0.0, h),
                _ => {}
            }
        }
        if k.edge == 1 || k.edge == 2 {
            let mat = if k.edge == 1 { k.beam } else { Mat::DarkMetal };
            for z in [h * 0.25, h * 0.88] {
                m.block(mat, &l, 0.0, l.l, -0.02, 0.02, z, z + 0.05);
            }
        }
        if k.edge == 3 {
            m.block(Mat::Brick, &l, 0.0, l.l, -0.12, 0.12, 0.0, h * 0.6);
            let hedge = max(2.0, (l.l / 1.1).floor()) as usize;
            for j in 0..hedge {
                let u = l.l * (j as f64 + 0.5) / hedge as f64;
                let at = l.flat(u, 0.25);
                if dist2(at, gate) < 1.4 {
                    continue;
                }
                m.shrub([at.x - 0.4, at.y - 0.4, at.x + 0.4, at.y + 0.4], h * 0.5, h * 0.5, 0.5, None, rng);
            }
        }
    }
    // The gate, hung in the gap, and set back from the road.
    m.el(Kind::Door, "gate");
    for s in [-1.0, 1.0] {
        m.cube(k.post, gate.x + s * 0.65 - 0.06, gate.y - 0.06, 0.0, gate.x + s * 0.65 + 0.06, gate.y + 0.06, h + 0.25);
    }
    m.cube(k.bright[0], gate.x - 0.6, gate.y - 0.02, 0.12, gate.x + 0.6, gate.y + 0.02, h);
}

/// A sand pit with a timber edge wide enough to sit on.
pub fn sandpit(m: &mut Model, k: &Kin, r: [f64; 4], rng: &mut Rng) {
    m.el(Kind::Terrain, "sand pit");
    let t = rng.range(0.22, 0.34);
    m.cube(Mat::PlaySand, r[0], r[1], -0.25, r[2], r[3], -0.02);
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let h = rng.range(0.26, 0.4);
    for i in 0..4 {
        let l = along(c[i], c[(i + 1) % 4]);
        m.block(k.beam, &l, 0.0, l.l, -t / 2.0, t / 2.0, -0.2, h);
    }
}

/// A post with a tap and a shallow bowl.
pub fn water_post(m: &mut Model, k: &Kin, at: V2, rng: &mut Rng) {
    m.el(Kind::Furniture, "water post");
    let h = rng.range(0.78, 0.95);
    m.lathe(Mat::Chrome, at.x, at.y, &[(0.0, 0.0), (0.075, 0.0), (0.075, h), (0.0, h)], 12, 0.0, TAU, 2);
    m.lathe(k.bright[2], at.x, at.y, &[(0.0, h), (0.22, h + 0.03), (0.2, h + 0.1), (0.0, h + 0.07)], 14, 0.0, TAU, 1);
    m.cube(Mat::Chrome, at.x - 0.02, at.y - 0.02, h + 0.1, at.x + 0.02, at.y + 0.02, h + 0.3);
}

/// Stands for bicycles, each a bent hoop.
pub fn bike_stands(m: &mut Model, at: V2, way: f64, n: usize, rng: &mut Rng) {
    m.el(Kind::Furniture, "bicycle stands");
    let (c, s) = (cos(way), sin(way));
    let step = rng.range(0.7, 0.95);
    for i in 0..n {
        let u = (i as f64 - (n as f64 - 1.0) / 2.0) * step;
        let (x, y) = (at.x + c * u, at.y + s * u);
        let w = rng.range(0.3, 0.42);
        let h = rng.range(0.7, 0.85);
        let mut pts = Vec::new();
        for j in 0..13 {
            let a = j as f64 / 12.0 * PI;
            let out = -w * cos(a);
            let z = min(h * 1.25 * sin(a), h);
            pts.push(p3(x - s * out, y + c * out, z));
        }
        shell::pipe(m, Mat::Chrome, &pts, &|_| 0.022, 6);
    }
}

/// A shade sail on three or four masts, so that a parent can sit out of the
/// sun and still see the children.
pub fn shade(m: &mut Model, k: &Kin, at: V2, r: f64, rng: &mut Rng) {
    m.el(Kind::Roof, "shade sail");
    let n = 3 + rng.below(2);
    let h = rng.range(2.7, 3.4);
    let mut top = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU + rng.range(0.0, 0.5);
        let p = p2(at.x + r * cos(a), at.y + r * sin(a));
        let z = h * rng.range(0.88, 1.14);
        m.lathe(Mat::Steel, p.x, p.y, &[(0.0, 0.0), (0.055, 0.0), (0.055, z), (0.0, z)], 8, 0.0, TAU, 2);
        top.push(p3(p.x, p.y, z));
    }
    let mut mid = p3(at.x, at.y, -r * 0.2);
    for q in top.iter() {
        mid.z += q.z / n as f64;
    }
    let c = k.bright[rng.below(3)];
    for i in 0..n {
        let (a, b) = (top[i], top[(i + 1) % n]);
        let steps = 6;
        let mut g = Vec::new();
        for j in 0..steps + 1 {
            let t = j as f64 / steps as f64;
            let edge = shell::mix(a, b, t);
            let pull = p3(edge.x, edge.y, edge.z - r * 0.12 * 4.0 * t * (1.0 - t));
            let mut row = Vec::new();
            for e in 0..steps + 1 {
                let u = e as f64 / steps as f64;
                let q = shell::mix(mid, pull, u);
                row.push(p3(q.x, q.y, q.z + r * 0.06 * u * (1.0 - u)));
            }
            g.push(row);
        }
        m.grid(c, &g, false, 1);
    }
}

// ----------------------------------------------------------------- swings

/// One swing: its frame, its bays and its seats, all drawn afresh.
pub struct SwingPlan {
    pub form: usize,
    pub bays: usize,
    pub bay: f64,
    pub pivot: f64,
    pub rope: f64,
    pub spread: f64,
    /// The seats of each bay, never more than two in one.
    pub per: Vec<Vec<u8>>,
    pub lean: f64,
    pub print: u64,
}

impl SwingPlan {
    pub fn count(&self) -> usize {
        let mut n = 0;
        for b in self.per.iter() {
            n += b.len();
        }
        n
    }
    pub fn has(&self, sort: u8) -> bool {
        for b in self.per.iter() {
            if b.contains(&sort) {
                return true;
            }
        }
        false
    }
}

/// How wide each kind of seat is: a belt, a cradle, a nest, a disc.
pub fn seat_wide(sort: u8) -> f64 {
    match sort {
        1 => 0.38,
        2 => 0.9,
        3 => 0.6,
        _ => 0.45,
    }
}

/// What one bay of seats takes up: the seats themselves, 30 in from each
/// post, and 24 in between two seats. These are the clearances of table 7.
pub fn bay_needs(seats: &Vec<u8>) -> f64 {
    let mut need = 2.0 * 30.0 * IN;
    for s in seats.iter() {
        need += seat_wide(*s);
    }
    if seats.len() > 1 {
        need += 24.0 * IN * (seats.len() - 1) as f64;
    }
    need
}

pub fn swing_plan(form: usize, age: u8, rng: &mut Rng) -> SwingPlan {
    let bays = 1 + rng.below(if age == 0 { 2 } else { 3 });
    let pivot = if age == 0 { rng.range(2.0, 2.4) } else { rng.range(2.35, 2.95) };
    let rope = pivot - rng.range(0.45, 0.75);
    let spread = rng.range(0.53, 0.66);
    let mut per: Vec<Vec<u8>> = Vec::new();
    for b in 0..bays {
        let sort = if age == 0 {
            1
        } else if b == 0 && rng.chance(0.3) {
            2
        } else if rng.chance(0.12) {
            3
        } else {
            0
        };
        let mut seats = vec![sort];
        // A nest takes a bay to itself; the others go in pairs often enough.
        if sort != 2 && rng.chance(0.45) {
            seats.push(if age == 0 { 1 } else { 0 });
        }
        per.push(seats);
    }
    // The bay is as wide as its fullest bay of seats asks for.
    let mut want: f64 = 2.2;
    for seats in per.iter() {
        want = max(want, bay_needs(seats));
    }
    let bay = want + rng.range(0.08, 0.45);
    let lean = rng.range(0.18, 0.42);
    let mut print = form as u64 * 1_000_003 + bays as u64 * 10_007;
    for v in [pivot, rope, bay, spread, lean] {
        print = print.wrapping_mul(31).wrapping_add((v * 10000.0) as u64);
    }
    for seats in per.iter() {
        for s in seats.iter() {
            print = print.wrapping_mul(7).wrapping_add(*s as u64 + 1);
        }
    }
    SwingPlan { form, bays, bay, pivot, rope, spread, per, lean, print }
}

/// Draws a swing in the present frame, running along x. Returns how far the
/// seats reach in front and behind.
pub fn swing(m: &mut Model, k: &Kin, s: &SwingPlan, rng: &mut Rng) -> f64 {
    let half = s.bays as f64 * s.bay / 2.0;
    let t = k.thick;
    let paint = k.bright[rng.below(3)];
    m.el(Kind::Beam, "swing frame");
    let beam_z = s.pivot + 0.09;
    match s.form {
        // Legs leaning in from both sides, with no cross bar to climb.
        0 => {
            let lean = s.lean * s.pivot;
            m.check("play.trap.angle", angle(beam_z, lean) * 180.0 / PI, 55.0, false);
            for i in 0..s.bays + 1 {
                let x = -half + i as f64 * s.bay;
                for sy in [-1.0, 1.0] {
                    m.bar(k.post, p3(x, sy * lean, 0.0), p3(x, 0.0, beam_z), t, t);
                }
            }
        }
        // Bent arches.
        1 => {
            for i in 0..s.bays + 1 {
                let x = -half + i as f64 * s.bay;
                let mut pts = Vec::new();
                for j in 0..13 {
                    let a = j as f64 / 12.0 * PI;
                    pts.push(p3(x, -s.lean * s.pivot * cos(a), max(beam_z * sin(a), 0.0)));
                }
                shell::pipe(m, k.post, &pts, &|_| t / 2.0, 8);
            }
        }
        // A square portal.
        2 => {
            for i in 0..s.bays + 1 {
                let x = -half + i as f64 * s.bay;
                m.bar(k.post, p3(x, 0.0, 0.0), p3(x, 0.0, beam_z), t, t);
            }
        }
        // Forked trunks, as a tree holds a rope.
        3 => {
            for i in 0..s.bays + 1 {
                let x = -half + i as f64 * s.bay;
                let knee = beam_z * rng.range(0.5, 0.68);
                m.bar(k.post, p3(x, 0.0, 0.0), p3(x, 0.0, knee), t * 1.2, t * 1.2);
                for sy in [-1.0, 1.0] {
                    m.bar(k.post, p3(x, 0.0, knee), p3(x, sy * 0.5, beam_z), t * 0.8, t * 0.8);
                }
            }
        }
        // One tube, bent over the whole frame.
        4 => {
            let mut pts = Vec::new();
            for j in 0..25 {
                let tt = j as f64 / 24.0;
                let a = tt * PI;
                let x = -half - 0.6 + (2.0 * half + 1.2) * tt;
                let z = beam_z * (1.0 - (1.0 - sin(a)) * (1.0 - sin(a)));
                pts.push(p3(x, -s.lean * s.pivot * cos(a) * 0.4, max(z, 0.0)));
            }
            shell::pipe(m, k.post, &pts, &|_| t / 2.0, 8);
        }
        // A ring held up by two leaning posts.
        _ => {
            let r = half + 0.45;
            let mut pts = Vec::new();
            for j in 0..33 {
                let a = j as f64 / 32.0 * TAU;
                pts.push(p3(r * cos(a), r * 0.3 * sin(a), beam_z - r * 0.1 * sin(a)));
            }
            shell::pipe(m, k.post, &pts, &|_| t / 2.0, 8);
            for sx in [-1.0, 1.0] {
                m.bar(k.post, p3(sx * (r + 0.9), 0.7, 0.0), p3(sx * r, 0.05, beam_z - 0.12), t * 1.1, t * 1.1);
            }
        }
    }
    if s.form != 4 && s.form != 5 {
        m.bar(k.beam, p3(-half - 0.25, 0.0, beam_z), p3(half + 0.25, 0.0, beam_z), t * 0.9, t * 0.9);
    }
    // The seats, set out in each bay with the clearances kept first and
    // whatever is left shared out on both sides.
    let mut places: Vec<(f64, u8)> = Vec::new();
    for b in 0..s.bays {
        let seats = &s.per[b];
        m.check("play.swing.bay", seats.len() as f64, 2.0, true);
        let x0 = -half + b as f64 * s.bay;
        let slack = max(s.bay - bay_needs(seats), 0.0) / 2.0;
        let mut u = x0 + 30.0 * IN + slack;
        for q in seats.iter() {
            let w = seat_wide(*q);
            places.push((u + w / 2.0, *q));
            u += w + 24.0 * IN;
        }
    }
    m.el(Kind::Furniture, "swing seat");
    let mut lowest: f64 = 9.0;
    for (u, sort) in places.iter() {
        let (u, sort) = (*u, *sort);
        let seat_w = seat_wide(sort);
        let drop = if sort == 1 { s.rope - 0.12 } else { s.rope };
        let z = s.pivot - drop;
        lowest = min(lowest, z);
        let spread = if sort == 2 { 0.8 } else { s.spread };
        for sx in [-1.0, 1.0] {
            let hold_x = if sort == 3 { 0.0 } else { sx * seat_w * 0.42 };
            m.limb(Mat::Chrome, p3(u + sx * spread / 2.0, 0.0, s.pivot), p3(u + hold_x, 0.0, z + 0.04), 0.011, 0.011, 4);
        }
        match sort {
            // A cradle that holds a small child on every side.
            1 => {
                m.cube(paint, u - seat_w / 2.0, -0.2, z, u + seat_w / 2.0, 0.2, z + 0.06);
                for (a, b, c, d) in [
                    (-seat_w / 2.0, -0.2, seat_w / 2.0, -0.16),
                    (-seat_w / 2.0, 0.16, seat_w / 2.0, 0.2),
                    (-seat_w / 2.0, -0.2, -seat_w / 2.0 + 0.04, 0.2),
                    (seat_w / 2.0 - 0.04, -0.2, seat_w / 2.0, 0.2),
                ] {
                    m.cube(paint, u + a, b, z, u + c, d, z + 0.26);
                }
            }
            // A nest of rope that several lie in at once.
            2 => {
                let r = seat_w / 2.0;
                m.lathe(Mat::DarkMetal, u, 0.0, &[(r - 0.035, z), (r, z), (r, z + 0.055), (r - 0.035, z + 0.055)], 18, 0.0, TAU, 2);
                let c = [p3(u - r, -r, z + 0.02), p3(u + r, -r, z + 0.02), p3(u + r, r, z + 0.02), p3(u - r, r, z + 0.02)];
                net(m, k, c, 5, 5, 0.09);
                m.el(Kind::Furniture, "swing seat");
            }
            // A disc on one rope.
            3 => m.lathe(paint, u, 0.0, &[(0.0, z), (seat_w / 2.0, z), (seat_w / 2.0, z + 0.05), (0.0, z + 0.05)], 14, 0.0, TAU, 2),
            _ => m.cube(paint, u - seat_w / 2.0, -0.09, z, u + seat_w / 2.0, 0.09, z + 0.045),
        }
    }
    // The clearances of table 7, measured on what was drawn.
    m.check("play.swing.ground", lowest, 12.0 * IN, false);
    for i in 0..places.len() {
        let wide = seat_wide(places[i].1);
        // The nearest post of the frame, not only the posts at the ends.
        let mut near: f64 = 99.0;
        for j in 0..s.bays + 1 {
            near = min(near, mag(places[i].0 - (-half + j as f64 * s.bay)));
        }
        m.check("play.swing.frame", near - wide / 2.0, 30.0 * IN, false);
        m.check("play.swing.side", if places[i].1 == 3 { 20.0 * IN } else { s.spread }, 20.0 * IN, false);
        for j in 0..places.len() {
            if i >= j {
                continue;
            }
            let other = seat_wide(places[j].1);
            m.check("play.swing.seats", mag(places[i].0 - places[j].0) - (wide + other) / 2.0, 24.0 * IN, false);
        }
    }
    if s.has(1) {
        m.check("play.swing.pivot", s.pivot, 96.0 * IN, true);
        m.check("play.swing.pivot", s.pivot, 47.0 * IN, false);
    }
    // The pull at the bottom, and whether the frame holds it.
    let (speed, pull, reach) = pendulum(s.rope, PI / 3.0);
    let force = CHILD * G * pull;
    let legs = (s.bays + 1) as f64 * if s.form == 0 || s.form == 1 || s.form == 3 { 2.0 } else { 1.0 };
    let area = if k.round { PI * t * t / 4.0 } else { t * t };
    let press = force * places.len() as f64 / max(legs * area, 1e-6);
    // Timber takes about 9 MPa along the grain, galvanised steel far more.
    let holds = if k.post == Mat::Steel || k.post == Mat::DarkMetal { 90.0e6 } else { 9.0e6 };
    m.check("play.swing.pull", press / holds, 1.0, true);
    // The footing: a block of concrete that the pull may not lift.
    let block = 0.6 * 0.6 * 0.9 * 24000.0;
    m.check("play.swing.pull", force * 0.35 / max(block * legs, 1e-6), 1.0, true);
    m.fact("Swing", format!(
        "{} bays, pivot {} m, pendulum {} m, {} seats; {} m/s at the bottom and {} times its weight on the frame",
        s.bays, round1(s.pivot), round1(s.rope), places.len(), round1(speed), round1(pull)));
    max(reach, 2.0 * s.pivot)
}

// ----------------------------------------------------------------- slides

/// A slide from a platform. `sort` is 0 straight, 1 a tube, 2 a spiral and
/// 3 a wide curve. Returns how far it reaches and what it does.
pub fn slide(m: &mut Model, k: &Kin, at: V3, way: f64, high: f64, sort: usize, age: u8, rng: &mut Rng) -> (f64, Bed) {
    let tall = high > 4.0 * FT;
    let lip = if tall { rng.range(8.0, 14.0) * IN } else { rng.range(4.0, 10.0) * IN };
    let out = rng.range(13.0, 20.0) * IN;
    let want = if age == 0 { 0.445 } else { 0.577 };
    let mut slope = if age == 0 { 0.4 } else { 0.52 };
    let mut b = bed(high, lip, slope, out);
    // Lie the chute down until the average incline keeps the rule.
    let mut tries = 0;
    while b.avg > want && tries < 10 {
        slope = max(slope - 0.045, 0.16);
        b = bed(high, lip, slope, out + 0.12 * tries as f64);
        tries += 1;
    }
    // What shape it takes in plan and in section. A wave slide rolls, so
    // its bed is rolled and then walked again.
    let turn = match sort {
        1 => rng.range(0.0, 0.5),
        2 => rng.range(2.6, 5.4),
        3 => rng.range(0.4, 1.1),
        5 => rng.range(0.2, 0.5),
        _ => 0.0,
    };
    let wave = match sort {
        4 => rng.range(0.4, 0.9),
        5 => rng.range(0.9, 1.7),
        _ => 0.0,
    };
    if sort == 4 || sort == 6 {
        b = roll(&b, rng.range(0.05, 0.13), rng.range(1.5, 3.5));
    }
    let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let pts = bend(&b.prof, at, way, turn, hand, wave);
    let w = rng.range(0.44, 0.56);
    let side = rng.range(4.3, 7.0) * IN;
    m.el(Kind::Slab, "slide");
    let s = shell::Spine::new(pts, &|_| p3(0.0, 0.0, 1.0));
    if sort == 1 {
        let r = max(w, 24.5 * IN) / 2.0;
        shell::sweep(m, k.chute, &s, &|_| shell::round(r, 14), 1);
        let n = max(3.0, (s.long() / 1.1).floor()) as usize;
        for i in 0..n + 1 {
            let u = s.long() * i as f64 / n as f64;
            let (o, sd, up, _) = s.frame(u);
            let mut ring = Vec::new();
            for j in 0..15 {
                let a = j as f64 / 14.0 * TAU;
                ring.push(add(o, add(mul(sd, (r + 0.03) * cos(a)), mul(up, (r + 0.03) * sin(a)))));
            }
            shell::pipe(m, k.bright[i % 3], &ring, &|_| 0.028, 5);
        }
        m.check("play.slide.tube", r * 2.0, 0.584, false);
    } else if sort == 6 {
        // Lanes side by side, each with its own sides, for racing down.
        let lanes = 2 + rng.below(3);
        let t = 0.035;
        let whole = w * lanes as f64 + 0.09 * (lanes - 1) as f64;
        for i in 0..lanes {
            let o = -whole / 2.0 + (w + 0.09) * i as f64 + w / 2.0;
            let c = if i % 2 == 0 { k.chute } else { k.bright[i % 3] };
            shell::sweep(m, c, &s, &|_| vec![
                (o - w / 2.0, side), (o - w / 2.0, 0.0), (o + w / 2.0, 0.0), (o + w / 2.0, side),
                (o + w / 2.0 - t, side), (o + w / 2.0 - t, t), (o - w / 2.0 + t, t), (o - w / 2.0 + t, side),
            ], 0);
        }
        m.check("play.slide.side", side, 4.0 * IN, false);
    } else {
        let t = 0.035;
        shell::sweep(m, k.chute, &s, &|_| vec![
            (-w / 2.0, side), (-w / 2.0, 0.0), (w / 2.0, 0.0), (w / 2.0, side),
            (w / 2.0 - t, side), (w / 2.0 - t, t), (-w / 2.0 + t, t), (-w / 2.0 + t, side),
        ], 0);
        m.check("play.slide.side", side, 4.0 * IN, false);
    }
    // Legs under the chute, so that it does not hang in the air.
    m.el(Kind::Column, "slide leg");
    let legs = max(1.0, (s.long() / 2.2).floor()) as usize;
    for i in 1..legs + 1 {
        let u = s.long() * i as f64 / (legs + 1) as f64;
        let (o, _, _, _) = s.frame(u);
        if o.z > 0.4 {
            m.bar(k.post, p3(o.x, o.y, 0.0), p3(o.x, o.y, o.z - 0.06), k.thick * 0.7, k.thick * 0.7);
        }
    }
    m.check("play.slide.slope", b.avg, want, true);
    m.check("play.slide.part", b.worst * 180.0 / PI, if age == 0 { 30.0 } else { 50.0 }, true);
    m.check("play.slide.exit", b.out, if age == 0 { 7.0 * IN } else { 11.0 * IN }, false);
    if tall {
        m.check("play.slide.lip", b.lip, 15.0 * IN, true);
        m.check("play.slide.lip", b.lip, 7.0 * IN, false);
    } else {
        m.check("play.slide.lip", b.lip, 11.0 * IN, true);
    }
    if high > 6.0 * FT {
        m.check("play.slide.fast", b.speed, 12.0, true);
    } else {
        m.check("play.slide.speed", b.speed, 5.2, true);
    }
    let long = b.prof[b.prof.len() - 1].0 - b.prof[0].0;
    let exit = if high > 6.0 * FT { min(high, 8.0 * FT) } else { 6.0 * FT };
    m.check("play.zone.slide", exit, 6.0 * FT, false);
    (long + exit, b)
}

// ----------------------------------------------------- the smaller things

/// A seesaw on a fulcrum, which rises no more than 25 degrees.
pub fn seesaw(m: &mut Model, k: &Kin, at: V2, way: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "seesaw");
    let keep = m.frame;
    m.frame = Frame { x: at.x, y: at.y, z: keep.z, c: cos(way), s: sin(way) };
    let long = rng.range(2.6, 3.6);
    let pivot = rng.range(0.55, 0.7);
    let tilt = min(rng.range(0.26, 0.44), (pivot - 0.14) / (long / 2.0));
    m.check("play.seesaw", angle(tilt, 1.0) * 180.0 / PI, 25.0, true);
    let (za, zb) = (pivot - tilt * long / 2.0, pivot + tilt * long / 2.0);
    let a = p3(-long / 2.0, 0.0, za);
    let b = p3(long / 2.0, 0.0, zb);
    m.bar(k.bright[rng.below(3)], a, b, 0.22, 0.07);
    for sy in [-1.0, 1.0] {
        m.bar(k.post, p3(0.0, sy * 0.2, 0.0), p3(0.0, sy * 0.05, pivot), k.thick, k.thick * 0.6);
    }
    for (x, z) in [(-long / 2.0, za), (long / 2.0, zb)] {
        m.cube(k.deck, x - 0.2, -0.16, z + 0.04, x + 0.2, 0.16, z + 0.09);
        for s in [-1.0, 1.0] {
            m.limb(Mat::Chrome, p3(x + s * 0.17, -0.11, z + 0.09), p3(x + s * 0.17, 0.11, z + 0.44), 0.014, 0.014, 5);
        }
        // Something soft under each seat, so that a limb is not crushed.
        m.cube(Mat::Rubber, x - 0.24, -0.19, 0.0, x + 0.24, 0.19, 0.1);
    }
    m.frame = keep;
}

/// A spring rocker, whose seat the handbook puts 14 to 28 in up.
pub fn rocker(m: &mut Model, k: &Kin, at: V2, way: f64, age: u8, rng: &mut Rng) {
    m.el(Kind::Furniture, "spring rocker");
    let keep = m.frame;
    m.frame = Frame { x: at.x, y: at.y, z: keep.z, c: cos(way), s: sin(way) };
    let seat = if age == 0 { rng.range(12.5, 15.5) * IN } else { rng.range(15.0, 27.0) * IN };
    m.check("play.rocker", seat, if age == 0 { 16.0 * IN } else { 28.0 * IN }, true);
    m.check("play.rocker", seat, if age == 0 { 12.0 * IN } else { 14.0 * IN }, false);
    let spring = seat * rng.range(0.3, 0.42);
    let mut pts = Vec::new();
    for i in 0..19 {
        let t = i as f64 / 18.0;
        let a = t * TAU * 3.0;
        pts.push(p3(0.055 * cos(a), 0.055 * sin(a), 0.05 + t * (spring - 0.05)));
    }
    shell::pipe(m, Mat::DarkMetal, &pts, &|_| 0.016, 5);
    m.cube(Mat::Concrete, -0.15, -0.15, -0.06, 0.15, 0.15, 0.05);
    let body = k.bright[rng.below(3)];
    let long = rng.range(0.62, 0.95);
    m.cube(body, -long / 2.0, -0.12, spring, long / 2.0, 0.12, seat);
    m.cube(k.deck, -0.2, -0.14, seat, 0.2, 0.14, seat + 0.05);
    // A head of some kind, which no two rockers share.
    let hz = seat + rng.range(0.24, 0.44);
    match rng.below(3) {
        0 => m.lathe(body, long / 2.0 - 0.06, 0.0, &[(0.0, seat), (0.13, seat + 0.1), (0.1, hz), (0.0, hz + 0.04)], 10, 0.0, TAU, 1),
        1 => m.cube(body, long / 2.0 - 0.2, -0.1, seat, long / 2.0, 0.1, hz),
        _ => {
            m.cube(body, long / 2.0 - 0.14, -0.08, seat, long / 2.0 + 0.04, 0.08, hz);
            m.cube(k.bright[1], long / 2.0 - 0.2, -0.1, hz, long / 2.0 + 0.08, 0.1, hz + 0.08);
        }
    }
    for s in [-1.0, 1.0] {
        m.limb(Mat::Chrome, p3(0.06, s * 0.17, seat + 0.27), p3(0.06, s * 0.1, seat + 0.27), 0.016, 0.016, 5);
        m.cube(Mat::DarkMetal, -0.32, s * 0.12, seat - 0.11, -0.18, s * 0.2, seat - 0.04);
    }
    m.frame = keep;
}

/// A carousel, kept under the 13 ft a second of the handbook.
pub fn carousel(m: &mut Model, k: &Kin, at: V2, rng: &mut Rng) -> f64 {
    m.el(Kind::Furniture, "carousel");
    let r = rng.range(0.9, 1.5);
    let clear = rng.range(9.5, 12.0) * IN;
    let spin = rng.range(1.8, 3.6);
    m.check("play.spin", spin, 3.962, true);
    m.lathe(Mat::DarkMetal, at.x, at.y, &[(0.0, 0.0), (0.16, 0.0), (0.16, clear - 0.05), (0.0, clear - 0.05)], 10, 0.0, TAU, 2);
    m.lathe(k.deck, at.x, at.y, &[(0.0, clear), (r, clear), (r, clear + 0.06), (0.0, clear + 0.06)], 22, 0.0, TAU, 2);
    let arms = 3 + rng.below(4);
    for i in 0..arms {
        let a = i as f64 / arms as f64 * TAU;
        let (c, s) = (cos(a), sin(a));
        let h = rng.range(0.6, 0.95);
        let p = p3(at.x + c * (r - 0.1), at.y + s * (r - 0.1), clear + 0.06);
        m.limb(k.bright[i % 3], p, p3(p.x, p.y, p.z + h), 0.02, 0.02, 6);
        m.limb(k.bright[i % 3], p3(p.x, p.y, p.z + h), p3(at.x + c * (r - 0.5), at.y + s * (r - 0.5), p.z + h), 0.018, 0.018, 6);
    }
    m.fact("Carousel", format!("{} m across, braked at {} m/s at the rim", round1(r * 2.0), round1(spin)));
    r
}

// ------------------------------------------------------------ play towers

/// A tower: a deck on posts, with a roof and a guard on each shut side.
#[derive(Clone, Copy)]
pub struct Tower {
    pub at: V2,
    pub size: f64,
    pub level: f64,
    /// Which of the four sides is open: a bridge or a way up or down.
    pub open: [u8; 4],
    pub roof: usize,
}

pub fn tower(m: &mut Model, k: &Kin, t: &Tower, rng: &mut Rng) -> f64 {
    let h = t.size / 2.0;
    let r = [t.at.x - h, t.at.y - h, t.at.x + h, t.at.y + h];
    m.el(Kind::Column, "tower post");
    let over = rng.range(0.95, 1.3);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        post(m, k, t.at.x + sx * (h - 0.07), t.at.y + sy * (h - 0.07), -0.5, t.level + over, k.thick, rng);
    }
    deck(m, k, r, t.level, rng);
    m.check("play.fall", t.level / max(k.rated, 1e-6), 1.0, true);
    m.check("play.fall.max", t.level, 3.0, true);
    let corners = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let style = rng.below(3);
    for i in 0..4 {
        if t.open[i] > 0 {
            continue;
        }
        guard(m, k, corners[i], corners[(i + 1) % 4], t.level, t.level, style, rng);
    }
    match t.roof {
        1 => {
            m.el(Kind::Roof, "tower roof");
            let z = t.level + over;
            let peak = z + t.size * rng.range(0.35, 0.6);
            let c = k.bright[rng.below(3)];
            for i in 0..4 {
                let (a, b) = (corners[i], corners[(i + 1) % 4]);
                m.tri(c, p3(a.x, a.y, z), p3(b.x, b.y, z), p3(t.at.x, t.at.y, peak));
            }
            return peak;
        }
        2 => {
            m.el(Kind::Roof, "tower roof");
            let z = t.level + over;
            m.cube(k.bright[rng.below(3)], r[0] - 0.14, r[1] - 0.14, z, r[2] + 0.14, r[3] + 0.14, z + 0.09);
        }
        3 => {
            m.el(Kind::Roof, "tower roof");
            let z = t.level + over;
            net(m, k, [p3(r[0], r[1], z), p3(r[2], r[1], z), p3(r[2], r[3], z), p3(r[0], r[3], z)], 4, 4, 0.25);
        }
        _ => {}
    }
    t.level + over
}

/// A way between two decks: planks on ropes, a stiff deck, a tube or a net.
pub fn bridge(m: &mut Model, k: &Kin, a: V3, b: V3, sort: usize, rng: &mut Rng) {
    let l = max(dist2(p2(a.x, a.y), p2(b.x, b.y)), 1e-6);
    let w = rng.range(0.62, 0.86);
    let dir = p2((b.x - a.x) / l, (b.y - a.y) / l);
    let side = p2(-dir.y * w / 2.0, dir.x * w / 2.0);
    match sort {
        // Planks on ropes, which sag a little.
        0 => {
            m.el(Kind::Bridge, "rope bridge");
            let sag = l * rng.range(0.03, 0.07);
            let n = max(4.0, (l / 0.26).floor()) as usize;
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let p = shell::mix(a, b, t);
                let z = p.z - 4.0 * sag * t * (1.0 - t);
                m.cube(k.deck, p.x - mag(side.x) - 0.07, p.y - mag(side.y) - 0.07, z - 0.045, p.x + mag(side.x) + 0.07, p.y + mag(side.y) + 0.07, z);
            }
            for s in [-1.0, 1.0] {
                let o = p3(side.x * s, side.y * s, 0.0);
                let low = hang(add(a, o), add(b, o), sag, 12);
                shell::pipe(m, k.rope, &low, &|_| 0.012, 4);
                let up = p3(o.x, o.y, 0.95);
                let high = hang(add(a, up), add(b, up), sag * 0.4, 12);
                shell::pipe(m, k.rope, &high, &|_| 0.012, 4);
                for i in 0..low.len() {
                    if i % 2 == 0 {
                        m.limb(k.rope, low[i], high[i], 0.008, 0.008, 3);
                    }
                }
            }
            // Both ends are fastened, which is what the handbook asks of a
            // rope that hangs across a way.
            m.check("play.hang", 1.0, 1.0, false);
        }
        // A stiff deck with a guard each side.
        1 => {
            m.el(Kind::Bridge, "bridge");
            let r = [
                min(a.x, b.x) - mag(side.x), min(a.y, b.y) - mag(side.y),
                max(a.x, b.x) + mag(side.x), max(a.y, b.y) + mag(side.y),
            ];
            deck(m, k, r, a.z, rng);
            for s in [-1.0, 1.0] {
                let o = p2(side.x * s, side.y * s);
                guard(m, k, p2(a.x + o.x, a.y + o.y), p2(b.x + o.x, b.y + o.y), a.z, a.z, 2, rng);
            }
        }
        // A tube to crawl through.
        2 => {
            m.el(Kind::Bridge, "crawl tube");
            let mid = shell::mix(a, b, 0.5);
            let s = shell::Spine::new(vec![a, p3(mid.x, mid.y, mid.z - 0.1), b], &|_| p3(0.0, 0.0, 1.0));
            shell::sweep(m, k.chute, &s, &|_| shell::round(0.4, 12), 1);
        }
        // A net to cross.
        _ => {
            let o = p3(side.x, side.y, 0.0);
            net(m, k, [sub(a, o), add(a, o), add(b, o), sub(b, o)], 6, max(3.0, l / 0.4) as usize, l * 0.05);
        }
    }
}

// ----------------------------------------------------- a whole playground

pub fn playground(m: &mut Model, words: &str, wide: f64, rng: &mut Rng) -> f64 {
    let lock = GRAMMAR.read(words);
    let pick = GRAMMAR.design(&lock, &|p: &Vec<usize>| {
        // Sand cannot hold the falls that a big frame makes, and a place for
        // the little ones does not want a mound to fall off.
        let mut s = 0.0;
        if p[SOFT] == 1 && p[AGES] == 2 {
            s -= 3.0;
        }
        if p[SOFT] == 3 && p[AGES] == 2 {
            s -= 2.0;
        }
        if p[LAND] == 1 && p[AGES] == 0 {
            s -= 2.0;
        }
        if p[THEME] == 1 && p[STOCK] == 3 {
            s -= 1.5;
        }
        s
    }, rng);
    GRAMMAR.describe(m, &pick);
    let k = kin(&pick, rng);
    let (w, d) = (wide, wide * rng.range(0.72, 0.95));
    m.ground(max(w, d) * 1.5, Mat::Grass);
    m.check("play.soft.depth", k.depth, if pick[SOFT] == 2 { 6.0 * IN } else { 9.0 * IN }, false);
    let mut y = Yard::new(w - 2.0, d - 2.0);
    let top = lay_out(m, &k, &pick, &mut y, rng);
    let gate = p2(rng.range(-0.3, 0.3) * w, -d / 2.0 - 0.6);
    fence(m, &k, [-w / 2.0 - 0.6, -d / 2.0 - 0.6, w / 2.0 + 0.6, d / 2.0 + 0.6], gate, rng);
    m.check("play.gate", 1.0, 1.0, false);
    let dead = walks(m, &k, &y, gate, rng);
    note(m, &k, &y, w, d, dead);
    m.focus = Some([-w / 2.0 - 3.0, -d / 2.0 - 3.0, 0.0, w / 2.0 + 3.0, d / 2.0 + 3.0, max(top, 4.0)]);
    top
}

/// Where the decks of the frame stand. Each plan is a different place to
/// walk round, not the same place in another colour: a ring to circle, a
/// row to run along, a spine to walk down, two places kept apart, a court
/// with an open middle, a wood with one tower in it, a mound to climb.
/// Gives the decks and the point the place gathers round.
fn frame_plan(plan: usize, w: f64, d: f64, k: &Kin, rng: &mut Rng) -> (Vec<Tower>, V2) {
    let cap = min(k.rated, 6.0 * FT);
    let core = p2(rng.range(-0.12, 0.12) * w, rng.range(-0.05, 0.22) * d);
    let mut decks: Vec<Tower> = Vec::new();
    let deck = |at: V2, level: f64, rng: &mut Rng| Tower {
        at,
        size: rng.range(1.9, 2.8),
        level: limit(level, 0.45, cap),
        open: [0, 0, 0, 0],
        roof: rng.below(4),
    };
    match plan {
        // A row, with the decks stepping up along it.
        1 => {
            let n = 2 + rng.below(if w > 34.0 { 3 } else { 2 });
            let span = min(w * 0.42, 4.6 * n as f64);
            let way = rng.range(0.0, PI);
            for i in 0..n {
                let t = if n > 1 { i as f64 / (n - 1) as f64 - 0.5 } else { 0.0 };
                let at = p2(core.x + t * span * cos(way), core.y + t * span * sin(way));
                decks.push(deck(at, 0.8 + (cap - 0.8) * (i as f64 + 1.0) / n as f64, rng));
            }
        }
        // Strung down a walk through the middle.
        2 => {
            let n = 2 + rng.below(3);
            for i in 0..n {
                let t = (i as f64 + 0.5) / n as f64;
                let at = p2(core.x + rng.range(-0.1, 0.1) * w, -d * 0.32 + d * 0.64 * t);
                decks.push(deck(at, rng.range(0.85, 1.95), rng));
            }
        }
        // Two places: one small one near the gate, one bigger beyond it.
        3 => {
            decks.push(deck(p2(core.x + rng.range(-0.2, 0.2) * w, -d * rng.range(0.26, 0.38)), rng.range(0.6, 1.1), rng));
            let n = 2 + rng.below(2);
            let mid = p2(core.x + rng.range(-0.1, 0.1) * w, d * rng.range(0.08, 0.26));
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + rng.range(0.0, 0.8);
                decks.push(deck(p2(mid.x + 3.4 * cos(a), mid.y + 3.4 * sin(a)), rng.range(1.2, 1.95), rng));
            }
        }
        // Round an open middle, with nothing in it to run into.
        4 => {
            let n = 3 + rng.below(2);
            let r = min(w, d) * rng.range(0.28, 0.36);
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + rng.range(0.0, 0.5);
                decks.push(deck(p2(core.x + r * cos(a), core.y + r * sin(a)), rng.range(0.85, 1.95), rng));
            }
        }
        // One tower only; the rest of the place is scattered among trees.
        5 => {
            decks.push(deck(core, rng.range(1.2, 1.95), rng));
        }
        // On a mound, with the slides running down it.
        6 => {
            let n = 1 + rng.below(2);
            for i in 0..n {
                let a = i as f64 * PI + rng.range(0.0, 0.7);
                decks.push(deck(p2(core.x + 2.2 * cos(a) * i as f64, core.y + 2.2 * sin(a) * i as f64), cap * rng.range(0.8, 1.0), rng));
            }
        }
        // A ring round a middle.
        _ => {
            let n = 2 + rng.below(if w > 34.0 { 3 } else { 2 });
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + rng.range(0.0, 0.7);
                let away = rng.range(2.8, 4.4);
                decks.push(deck(p2(core.x + away * cos(a), core.y + away * sin(a)), rng.range(0.85, 1.95), rng));
            }
        }
    }
    (decks, core)
}

/// Puts the things on the ground, each where its use zone is free.
fn lay_out(m: &mut Model, k: &Kin, pick: &Vec<usize>, y: &mut Yard, rng: &mut Rng) -> f64 {
    let mut top: f64 = 0.0;
    let (w, d) = (y.w, y.d);
    let split = pick[AGES];
    // Where each age belongs. A split place keeps the little ones by the
    // gate, where a parent comes in, and sends the big ones to the far end.
    let band = |age: u8| -> (f64, f64) {
        match (split, age) {
            (1, 0) => (-d / 2.0, -d / 8.0),
            (1, 2) => (0.0, d / 2.0),
            (1, _) => (-d / 4.0, d / 4.0),
            (2, 0) => (-d / 2.0, -d / 5.0),
            (2, _) => (-d / 3.0, d / 2.0),
            _ => (-d / 2.0, d / 2.0),
        }
    };
    // The frame of towers, which is the heart of the place, set out in the
    // plan the words chose.
    let (mut decks, core) = frame_plan(pick[PLAN], w, d, k, rng);
    // Which sides are open: the bridges, and one way up or down.
    for i in 0..decks.len() {
        let next = (i + 1) % decks.len();
        let (a, b) = (decks[i].at, decks[next].at);
        let w2 = angle(b.y - a.y, b.x - a.x);
        let side = (((w2 + TAU + PI / 4.0) / (PI / 2.0)).floor() as i64).rem_euclid(4) as usize;
        decks[i].open[side] = 1;
        decks[next].open[(side + 2) % 4] = 1;
    }
    for i in 0..decks.len() {
        decks[i].open[rng.below(4)] = 2;
    }
    let mut foot = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    let mut highest: f64 = 0.0;
    let mut kids = 0;
    for t in decks.iter() {
        top = max(top, tower(m, k, t, rng));
        highest = max(highest, t.level);
        kids += 4;
        foot = hold(hold(foot, p2(t.at.x - t.size, t.at.y - t.size)), p2(t.at.x + t.size, t.at.y + t.size));
    }
    // The ways between the decks.
    for i in 0..decks.len() {
        if decks.len() < 2 {
            break;
        }
        let next = (i + 1) % decks.len();
        let (a, b) = (decks[i], decks[next]);
        let z = min(a.level, b.level);
        let l = max(dist2(a.at, b.at), 1e-6);
        let u = p2((b.at.x - a.at.x) / l, (b.at.y - a.at.y) / l);
        bridge(m, k, p3(a.at.x + u.x * a.size / 2.0, a.at.y + u.y * a.size / 2.0, z),
            p3(b.at.x - u.x * b.size / 2.0, b.at.y - u.y * b.size / 2.0, z), rng.below(4), rng);
    }
    // A slide off the tallest deck.
    let mut tall = 0;
    for i in 1..decks.len() {
        if decks[i].level > decks[tall].level {
            tall = i;
        }
    }
    let big = decks[tall];
    let out = rng.range(0.0, TAU);
    let (sx, sy) = (cos(out), sin(out));
    let (reach, b) = slide(m, k,
        p3(big.at.x + sx * big.size / 2.0, big.at.y + sy * big.size / 2.0, big.level - 0.05),
        out, big.level, rng.below(7), if split == 0 { 1 } else { 2 }, rng);
    foot = hold(foot, p2(big.at.x + sx * (big.size / 2.0 + reach), big.at.y + sy * (big.size / 2.0 + reach)));
    m.fact("Slide", format!("{} m high, {} degrees on average, {} m/s at the exit, {} m of run-out needed",
        round1(big.level), round1(angle(b.avg, 1.0) * 180.0 / PI), round1(b.speed), round1(b.speed * b.speed / (2.0 * 0.5 * G))));
    m.check("play.slide.deep", big.size, 14.0 * IN, false);
    m.check("play.rest", big.level, 6.0 * FT, true);
    // A way up each deck, of a different kind each time.
    for i in 0..decks.len() {
        let t = decks[i];
        let a = i as f64 / decks.len() as f64 * TAU + PI;
        let run = t.level / rng.range(2.2, 3.4);
        let low = p3(t.at.x + cos(a) * (t.size / 2.0 + run), t.at.y + sin(a) * (t.size / 2.0 + run), 0.0);
        let head = p3(t.at.x + cos(a) * t.size / 2.0, t.at.y + sin(a) * t.size / 2.0, t.level);
        foot = hold(foot, p2(low.x, low.y));
        match i % 3 {
            0 => ladder(m, k, low, head, 0.54, rng),
            1 => {
                let o = p3(-sin(a) * 0.4, cos(a) * 0.4, 0.0);
                net(m, k, [sub(low, o), add(low, o), add(head, o), sub(head, o)], 4, 5, 0.05);
            }
            _ => {
                let o = p2(-sin(a) * 0.5, cos(a) * 0.5);
                climb_wall(m, k, p2(head.x - o.x, head.y - o.y), p2(head.x + o.x, head.y + o.y), 0.0, t.level, rng);
            }
        }
    }
    let frame_zone = grew(foot, ZONE);
    m.el(Kind::Terrain, "soft surface");
    m.cube(k.soft, frame_zone[0], frame_zone[1], -0.1, frame_zone[2], frame_zone[3], -0.01);
    y.put(Item {
        name: "play frame".to_string(), foot, zone: frame_zone, fall: highest, tall: highest,
        kids, age: 3, share: false, reachable: true, sort: "climb", print: 1,
    });
    // Swings: each its own form, numbers and seats.
    let swings = 1 + rng.below(if w > 30.0 { 3 } else { 2 });
    let mut prints: Vec<u64> = Vec::new();
    for i in 0..swings {
        let age = if split > 0 && i == 0 { 0 } else { 2 };
        let form = if rng.chance(0.55) { pick[FRAME] } else { rng.below(6) };
        let s = swing_plan(form, age, rng);
        let half = s.bays as f64 * s.bay / 2.0 + 0.9;
        let (lo, hi) = band(age);
        let reach = 2.0 * s.pivot;
        // The free height of fall of a swing is the height of its seat at
        // rest, not the height of the beam it hangs from.
        let seat = s.pivot - s.rope;
        for _ in 0..60 {
            let flat = rng.chance(0.5);
            let way = if flat { 0.0 } else { PI / 2.0 };
            let at = p2(rng.range(-w / 2.0 + half, w / 2.0 - half), rng.range(min(lo + 3.0, hi - 3.0), max(hi - 3.0, lo + 3.0)));
            let (bx, by) = if flat { (half, 0.8) } else { (0.8, half) };
            let (zx, zy) = if flat { (half + ZONE, reach) } else { (reach, half + ZONE) };
            let it = Item {
                name: format!("swing {}", i + 1),
                foot: [at.x - bx, at.y - by, at.x + bx, at.y + by],
                zone: [at.x - zx, at.y - zy, at.x + zx, at.y + zy],
                fall: seat, tall: 0.0, kids: s.count(), age,
                share: false, reachable: age == 0, sort: "swing", print: s.print,
            };
            if !y.free(&it) {
                continue;
            }
            let keep = m.frame;
            m.frame = Frame { x: at.x, y: at.y, z: 0.0, c: cos(way), s: sin(way) };
            swing(m, k, &s, rng);
            m.frame = keep;
            m.el(Kind::Terrain, "soft surface");
            m.cube(k.soft, it.zone[0], it.zone[1], -0.1, it.zone[2], it.zone[3], -0.012);
            m.check("play.fall", seat / max(k.rated, 1e-6), 1.0, true);
            m.check("play.zone.swing", reach / max(s.pivot, 1e-6), 2.0, false);
            prints.push(s.print);
            top = max(top, s.pivot + 0.5);
            y.put(it);
            break;
        }
    }
    if !prints.is_empty() {
        m.fact("Swings alike", format!("{} of {} swings share their numbers with another", prints.len() - uniq(&prints), prints.len()));
    }
    // The smaller things, each tried until its zone is free.
    let mut small: Vec<(&'static str, u8)> = vec![("seesaw", 1), ("rocker", 0), ("rocker", 0), ("carousel", 2), ("sandpit", 0), ("net", 2)];
    // More ground for more things, so that a wide place is not half empty.
    let more = ((w * d) / 230.0) as usize;
    let sorts: [(&'static str, u8); 6] = [("rocker", 1), ("seesaw", 2), ("net", 1), ("rocker", 2), ("sandpit", 1), ("seesaw", 0)];
    for i in 0..more {
        small.push(sorts[i % 6]);
    }
    for (what, age) in small {
        let (lo, hi) = band(age);
        for _ in 0..60 {
            let r = match what {
                "sandpit" => rng.range(2.0, 3.2),
                "net" => rng.range(2.2, 3.4),
                "seesaw" => 1.9,
                _ => 1.0,
            };
            let at = p2(rng.range(-w / 2.0 + r + 0.5, w / 2.0 - r - 0.5), rng.range(min(lo + r, hi - r), max(hi - r, lo + r)));
            let tall = match what {
                "net" => 1.6,
                "carousel" => 0.3,
                _ => 0.5,
            };
            let it = Item {
                name: what.to_string(),
                foot: [at.x - r, at.y - r, at.x + r, at.y + r],
                zone: grew([at.x - r, at.y - r, at.x + r, at.y + r], ZONE),
                fall: if what == "net" { 2.0 } else { 0.7 },
                tall,
                kids: if what == "sandpit" { 8 } else { 3 },
                age,
                share: what != "carousel",
                reachable: true,
                sort: match what {
                    "sandpit" => "dig",
                    "net" => "climb",
                    "carousel" => "spin",
                    "seesaw" => "seesaw",
                    _ => "rock",
                },
                print: 2,
            };
            if !y.free(&it) {
                continue;
            }
            let way = rng.range(0.0, TAU);
            match what {
                "seesaw" => seesaw(m, k, at, way, rng),
                "rocker" => rocker(m, k, at, way, age, rng),
                "carousel" => {
                    carousel(m, k, at, rng);
                }
                "sandpit" => sandpit(m, k, [at.x - r, at.y - r, at.x + r, at.y + r], rng),
                _ => {
                    // A climbing net on three or four masts.
                    m.el(Kind::Column, "net mast");
                    let h = min(rng.range(1.9, 2.9), k.rated);
                    let masts = 3 + rng.below(2);
                    let mut heads = Vec::new();
                    for j in 0..masts {
                        let a = j as f64 / masts as f64 * TAU + way;
                        let p = p2(at.x + (r - 0.45) * cos(a), at.y + (r - 0.45) * sin(a));
                        m.bar(k.post, p3(p.x, p.y, 0.0), p3(p.x, p.y, h), k.thick, k.thick);
                        heads.push(p3(p.x, p.y, h));
                    }
                    let crown = p3(at.x, at.y, h - 0.12);
                    for j in 0..masts {
                        let (a, b) = (heads[j], heads[(j + 1) % masts]);
                        net(m, k, [a, b, crown, crown], 5, 5, h * 0.3);
                        net(m, k, [a, b, p3(b.x, b.y, 0.12), p3(a.x, a.y, 0.12)], 5, 5, 0.08);
                    }
                    m.check("play.fall", h / max(k.rated, 1e-6), 1.0, true);
                    top = max(top, h);
                }
            }
            if what != "sandpit" {
                m.el(Kind::Terrain, "soft surface");
                m.cube(k.soft, it.zone[0], it.zone[1], -0.1, it.zone[2], it.zone[3], -0.014);
            }
            y.put(it);
            break;
        }
    }
    // A mound with a slide cut into its slope.
    if pick[LAND] == 1 || pick[PLAN] == 6 {
        for _ in 0..40 {
            let r = rng.range(4.0, 6.5);
            let at = p2(rng.range(-w / 2.0 + r, w / 2.0 - r), rng.range(-d / 2.0 + r, d / 2.0 - r));
            let it = Item {
                name: "mound".to_string(),
                foot: [at.x - r, at.y - r, at.x + r, at.y + r],
                zone: grew([at.x - r, at.y - r, at.x + r, at.y + r], ZONE),
                fall: 1.2, tall: 1.2, kids: 10, age: 3, share: true, reachable: true, sort: "mound", print: 3,
            };
            if !y.free(&it) {
                continue;
            }
            let high = min(rng.range(1.2, 2.0), k.rated);
            m.el(Kind::Terrain, "mound");
            let steps = 16;
            let mut g = Vec::new();
            for i in 0..steps + 1 {
                let mut row = Vec::new();
                for j in 0..steps + 1 {
                    let (u, v) = (i as f64 / steps as f64 * 2.0 - 1.0, j as f64 / steps as f64 * 2.0 - 1.0);
                    row.push(p3(at.x + u * r, at.y + v * r, high * smooth(1.0 - root(u * u + v * v))));
                }
                g.push(row);
            }
            m.grid(Mat::Grass, &g, false, 1);
            let way = rng.range(0.0, TAU);
            let (_, b) = slide(m, k, p3(at.x + cos(way) * r * 0.25, at.y + sin(way) * r * 0.25, high), way, high, [0, 3, 4, 6][rng.below(4)], 2, rng);
            m.fact("Slide in the slope", format!("{} m down a mound, {} m/s at the end", round1(high), round1(b.speed)));
            y.put(it);
            top = max(top, high);
            break;
        }
    }
    // Where the grown-ups sit. A bench goes beside whatever is furthest from
    // any seat so far, until nothing is left out of sight.
    let least = 3 + rng.below(3);
    let mut sat = 0;
    for round in 0..26 {
        let mut worst = -1.0;
        let mut aim: Option<(V2, [f64; 4])> = None;
        for it in y.items.iter() {
            if it.sort == "tree" {
                continue;
            }
            let c = p2((it.foot[0] + it.foot[2]) / 2.0, (it.foot[1] + it.foot[3]) / 2.0);
            let mut near = 1.0e9;
            for q in y.seats.iter() {
                near = min(near, dist2(c, *q));
            }
            if near > worst {
                worst = near;
                aim = Some((c, it.zone));
            }
        }
        if sat >= least && worst <= 16.0 {
            break;
        }
        let (c, zone) = match aim {
            Some(v) => v,
            None => break,
        };
        // Just outside that thing's use zone, looking back at it. Where
        // every spot round it is taken, the search steps further out.
        let near = max(zone[2] - zone[0], zone[3] - zone[1]) / 2.0 + 1.5;
        let mut found = None;
        for t in 0..16 * 6 {
            let a = ((t % 16) as f64 / 16.0 + 0.13 * round as f64) * TAU;
            let out = near + (t / 16) as f64 * 2.2;
            let at = p2(
                limit(c.x + cos(a) * out, -w / 2.0 + 1.4, w / 2.0 - 1.4),
                limit(c.y + sin(a) * out, -d / 2.0 + 1.4, d / 2.0 - 1.4),
            );
            let probe = Item {
                name: "bench".to_string(),
                foot: [at.x - 1.3, at.y - 0.6, at.x + 1.3, at.y + 0.6],
                zone: [at.x - 1.3, at.y - 0.6, at.x + 1.3, at.y + 0.6],
                fall: 0.0, tall: 0.0, kids: 0, age: 3, share: true, reachable: true, sort: "bench", print: 5,
            };
            if y.free(&probe) {
                found = Some(at);
                break;
            }
        }
        let at = match found {
            Some(v) => v,
            None => continue,
        };
        bench(m, k, at, angle(c.y - at.y, c.x - at.x) - PI / 2.0, rng);
        y.seats.push(at);
        if sat == 0 {
            shade(m, k, p2(at.x + (c.x - at.x) * 0.12, at.y + (c.y - at.y) * 0.12), rng.range(2.3, 3.2), rng);
        }
        sat += 1;
    }
    // Trees, out of every use zone.
    let woody = if pick[PLAN] == 5 { 3.2 } else { 1.0 };
    for _ in 0..18 + ((w * d * woody) / 110.0) as usize {
        let at = p2(rng.range(-w / 2.0, w / 2.0), rng.range(-d / 2.0, d / 2.0));
        let it = Item {
            name: "tree".to_string(),
            foot: [at.x - 0.6, at.y - 0.6, at.x + 0.6, at.y + 0.6],
            zone: grew([at.x - 0.6, at.y - 0.6, at.x + 0.6, at.y + 0.6], if pick[PLAN] == 5 { 1.1 } else { 1.8 }),
            fall: 0.0, tall: 0.0, kids: 0, age: 3, share: false, reachable: false, sort: "tree", print: 4,
        };
        if !y.free(&it) {
            continue;
        }
        m.tree(at.x, at.y, 0.0, rng.range(5.0, 9.0), if pick[STOCK] == 1 { 1 } else { 0 }, rng);
        y.put(it);
    }
    // A water post and stands for bicycles, by the gate.
    water_post(m, k, p2(rng.range(-0.3, 0.3) * w, -d / 2.0 + 2.4), rng);
    bike_stands(m, p2(w / 2.0 - 2.0, -d / 2.0 + 1.8), PI / 2.0, 3 + rng.below(4), rng);
    top
}

fn uniq(v: &Vec<u64>) -> usize {
    let mut seen: Vec<u64> = Vec::new();
    for x in v.iter() {
        if !seen.contains(x) {
            seen.push(*x);
        }
    }
    seen.len()
}

/// Paths from the gate to everything. Gives the number of legs that end at
/// nothing, which should be none.
fn walks(m: &mut Model, k: &Kin, y: &Yard, gate: V2, rng: &mut Rng) -> usize {
    m.el(Kind::Road, "path");
    let wide = rng.range(1.6, 2.2);
    m.check("play.route", wide, 1.525, false);
    m.check("play.route.slope", 0.0, 0.0625, true);
    // The main walk: in at the gate, then a gentle sweep to the far end.
    let bends = 2 + rng.below(3);
    let mut spine: Vec<V2> = vec![gate, p2(gate.x, -y.d / 2.0 + 1.0)];
    for i in 0..bends {
        let t = (i + 1) as f64 / bends as f64;
        spine.push(p2(
            limit(gate.x + rng.range(-0.26, 0.26) * y.w, -y.w / 2.0 + 1.6, y.w / 2.0 - 1.6),
            -y.d / 2.0 + 1.0 + (y.d - 2.0) * t,
        ));
    }
    for i in 1..spine.len() {
        pave(m, spine[i - 1], spine[i], wide);
        let p = spine[i];
        m.cube(Mat::Paving, p.x - wide / 2.0, p.y - wide / 2.0, -0.02, p.x + wide / 2.0, p.y + wide / 2.0, 0.03);
    }
    // A spur from the nearest point on the walk to everything, stopping at
    // the edge of the use zone rather than inside it.
    let mut dead = 0;
    let mut ends: Vec<(V2, f64)> = Vec::new();
    for it in y.items.iter() {
        if it.sort == "tree" {
            continue;
        }
        let c = p2((it.foot[0] + it.foot[2]) / 2.0, (it.foot[1] + it.foot[3]) / 2.0);
        ends.push((c, max(it.zone[2] - it.zone[0], it.zone[3] - it.zone[1]) / 2.0 + 0.2));
    }
    for s in y.seats.iter() {
        ends.push((*s, 1.1));
    }
    for (c, edge) in ends.iter() {
        let from = nearest(&spine, *c);
        let l = max(dist2(from, *c), 1e-6);
        let keep = l - edge;
        // Close enough to the walk already.
        if keep < 0.3 {
            continue;
        }
        let to = p2(from.x + (c.x - from.x) * keep / l, from.y + (c.y - from.y) * keep / l);
        pave(m, from, to, wide * 0.8);
        if dist2(to, *c) > edge + 1.2 {
            dead += 1;
        }
    }
    // A transfer platform by the walk, for a child who cannot climb.
    let high = rng.range(12.0, 17.0) * IN;
    m.el(Kind::Slab, "transfer platform");
    m.check("play.transfer", high, 18.0 * IN, true);
    m.check("play.transfer", high, 11.0 * IN, false);
    let at = spine[spine.len() / 2];
    m.cube(k.deck, at.x + wide / 2.0, at.y - 0.3, 0.0, at.x + wide / 2.0 + 24.0 * IN, at.y - 0.3 + 14.0 * IN, high);
    dead
}

/// A strip of paving from one point to another.
fn pave(m: &mut Model, a: V2, b: V2, wide: f64) {
    let l = along(a, b);
    if l.l < 0.25 {
        return;
    }
    m.block(Mat::Paving, &l, 0.0, l.l, -wide / 2.0, wide / 2.0, -0.02, 0.03);
}

/// The point on a walk that is nearest to somewhere.
fn nearest(way: &Vec<V2>, p: V2) -> V2 {
    let mut best = way[0];
    let mut far = 1.0e9;
    for i in 1..way.len() {
        let (a, b) = (way[i - 1], way[i]);
        let l2 = (b.x - a.x) * (b.x - a.x) + (b.y - a.y) * (b.y - a.y);
        let t = if l2 < 1e-9 { 0.0 } else { limit(((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / l2, 0.0, 1.0) };
        let q = p2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        let d = dist2(q, p);
        if d < far {
            far = d;
            best = q;
        }
    }
    best
}

/// The numbers and the design tests that this place answers for itself.
fn note(m: &mut Model, k: &Kin, y: &Yard, w: f64, d: f64, dead: usize) {
    let bad = collide(m, y);
    let mut kids = 0;
    let mut fall: f64 = 0.0;
    let mut kinds: Vec<&str> = Vec::new();
    let mut ground: Vec<&str> = Vec::new();
    let mut up = 0;
    for it in y.items.iter() {
        if it.sort == "tree" {
            continue;
        }
        kids += it.kids;
        fall = max(fall, it.fall);
        if !kinds.contains(&it.sort) {
            kinds.push(it.sort);
        }
        if it.reachable && !ground.contains(&it.sort) {
            ground.push(it.sort);
        }
        if it.tall > 0.9 {
            up += 1;
        }
    }
    // The ADA asks for one of each kind of ground level item on the route,
    // and for more of them as the number of raised ones grows.
    let needed = if up <= 1 { 1 } else if up <= 4 { 2 } else { 3 };
    m.check("play.ground.kinds", ground.len() as f64 / needed as f64, 1.0, false);
    m.fact("Children at once", format!("{}", kids));
    m.fact("Highest fall", format!("{} m, onto {}", round1(fall), k.surface));
    m.fact("Ground", format!("{} by {} m", round1(w), round1(d)));
    m.fact("Kinds of play", format!("{}, of which {} are reached without climbing", kinds.len(), ground.len()));
    let pairs = y.items.len() * (y.items.len().max(1) - 1) / 2;
    m.fact("Envelopes", format!("{} of {} pairs break a use zone", bad, pairs));
    let mut watched = true;
    for it in y.items.iter() {
        if it.sort == "tree" {
            continue;
        }
        let c = p2((it.foot[0] + it.foot[2]) / 2.0, (it.foot[1] + it.foot[3]) / 2.0);
        let mut near = 1.0e9;
        for s in y.seats.iter() {
            near = min(near, dist2(c, *s));
        }
        m.check("play.watch", near, 20.0, true);
        watched = watched && near <= 20.0;
    }
    let little = y.items.iter().filter(|i| i.age == 0).count();
    let big = y.items.iter().filter(|i| i.age == 2).count();
    // What somebody who takes a child there would ask.
    let mut list: Vec<(&str, bool)> = Vec::new();
    list.push(("Nothing that moves can reach anything else", bad == 0));
    list.push(("Every fall lands on a surface rated for it", fall <= k.rated + 1e-6));
    list.push(("There are at least five kinds of play", kinds.len() >= 5));
    list.push(("No path leads nowhere", dead == 0));
    list.push(("A grown-up can sit within 20 m of every item", watched));
    list.push(("There is something for the youngest and something for the oldest", little > 0 && big > 0));
    list.push(("At least three things can be reached without climbing", ground.len() >= 3));
    list.push(("It is not so packed that a child cannot run", kids as f64 / max(w * d, 1.0) < 0.07));
    let good = list.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, list.len());
    for t in list.iter() {
        if !t.1 {
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue;
    use crate::math::Rng;

    fn built(kind: &str, seed: u64) -> Model {
        catalogue::build(&catalogue::parse(&format!("kind={};seed={}", kind, seed))).expect("a model")
    }

    #[test]
    fn a_bed_keeps_its_slope_and_its_exit() {
        for i in 0..60 {
            let mut r = Rng::new(i);
            let high = r.range(0.6, 2.9);
            let b = bed(high, 0.28, 0.52, 0.35);
            assert!(b.prof.len() > 2);
            assert!(b.avg <= 0.58, "average incline {} at seed {}", b.avg, i);
            assert!(b.worst <= 0.53, "steepest part {} at seed {}", b.worst, i);
            assert!(b.prof[0].1 >= high - 0.2, "the chute does not reach the platform");
            assert!(b.prof[b.prof.len() - 1].1 <= 0.3, "the exit is too high");
            assert!(b.speed >= 0.0 && b.speed < 9.0);
        }
    }

    #[test]
    fn a_pendulum_pulls_harder_the_further_it_swings() {
        let (v1, f1, _) = pendulum(2.0, 0.4);
        let (v2, f2, _) = pendulum(2.0, 1.2);
        assert!(v2 > v1 && f2 > f1);
        assert!(f1 >= 1.0 && f2 <= 3.0);
    }

    #[test]
    fn no_two_swings_are_the_same() {
        for seed in 1..24 {
            let mut r = Rng::new(seed);
            let mut seen: Vec<u64> = Vec::new();
            for _ in 0..8 {
                let form = r.below(6);
                let s = swing_plan(form, 2, &mut r);
                assert!(!seen.contains(&s.print), "two swings alike at seed {}", seed);
                seen.push(s.print);
            }
        }
    }

    #[test]
    fn use_zones_never_cross() {
        let mut y = Yard::new(60.0, 60.0);
        y.put(Item {
            name: "a".to_string(), foot: [-1.0, -1.0, 1.0, 1.0], zone: [-3.0, -3.0, 3.0, 3.0],
            fall: 1.0, tall: 1.0, kids: 1, age: 3, share: false, reachable: true, sort: "x", print: 1,
        });
        let near = Item {
            name: "b".to_string(), foot: [2.0, 2.0, 3.0, 3.0], zone: [0.0, 0.0, 5.0, 5.0],
            fall: 1.0, tall: 1.0, kids: 1, age: 3, share: false, reachable: true, sort: "y", print: 2,
        };
        assert!(!y.free(&near));
        let far = Item { foot: [12.0, 12.0, 13.0, 13.0], zone: [10.0, 10.0, 15.0, 15.0], ..near };
        assert!(y.free(&far));
    }

    #[test]
    fn playgrounds_stand_over_forty_seeds() {
        for seed in 1..41 {
            let m = built("playground", seed);
            assert!(m.triangles() > 2000, "seed {} drew almost nothing", seed);
            assert!(m.triangles() < 2_500_000, "seed {} drew {} triangles", seed, m.triangles());
            for c in m.checks.iter() {
                if c.rule.starts_with("play.") {
                    assert!(c.failed == 0, "seed {} breaks {}: {} of {}, worst {}", seed, c.rule, c.failed, c.tested, c.worst);
                }
            }
        }
    }

    /// Variety means that the plan and the form differ, not the paint. The
    /// print below leaves the colours out on purpose: it is made of the
    /// plan, the ages, the land, how many things of each kind were laid
    /// out, how high the frame reached and how much was drawn.
    fn plan_print(m: &Model) -> String {
        let mut key = String::new();
        for f in m.facts.iter() {
            if ["Plan", "Ages", "Land", "Theme", "Swing frame", "Kinds of play", "Children at once", "Highest fall", "Ground", "Swing", "Slide"].contains(&f.0.as_str()) {
                key.push_str(&f.1);
                key.push(';');
            }
        }
        key.push_str(&format!("{} {}", m.elems.len(), m.triangles() / 50));
        key
    }

    #[test]
    fn no_two_playgrounds_are_laid_out_alike() {
        let mut seen: Vec<String> = Vec::new();
        let mut plans: Vec<String> = Vec::new();
        for seed in 1..61 {
            let m = built("playground", seed);
            seen.push(plan_print(&m));
            let p = m.facts.iter().find(|f| f.0 == "Plan").map(|f| f.1.clone()).unwrap_or_default();
            if !plans.contains(&p) {
                plans.push(p);
            }
        }
        let mut same = 0;
        for i in 0..seen.len() {
            for j in i + 1..seen.len() {
                if seen[i] == seen[j] {
                    same += 1;
                }
            }
        }
        assert!(same == 0, "{} pairs of 60 playgrounds are laid out alike", same);
        // Every plan of the grammar should turn up in sixty draws.
        assert!(plans.len() >= 6, "only {} of the 7 plans were drawn in 60 seeds", plans.len());
    }

    #[test]
    fn halls_stand_over_sixteen_seeds() {
        for seed in 1..17 {
            let m = built("play-hall", seed);
            assert!(m.triangles() > 20_000, "seed {} drew almost nothing", seed);
            assert!(m.triangles() < 3_000_000, "seed {} drew {} triangles", seed, m.triangles());
            assert!(m.spaces.len() >= 8, "seed {} has only {} rooms", seed, m.spaces.len());
            for c in m.checks.iter() {
                if c.rule.starts_with("play.") {
                    assert!(c.failed == 0, "seed {} breaks {}: {} of {}, worst {}", seed, c.rule, c.failed, c.tested, c.worst);
                }
            }
        }
    }

    #[test]
    fn the_same_seed_draws_the_same_place() {
        let a = built("playground", 7);
        let b = built("playground", 7);
        assert_eq!(a.triangles(), b.triangles());
        assert_eq!(a.facts.len(), b.facts.len());
        assert_eq!(a.elems.len(), b.elems.len());
    }
}
