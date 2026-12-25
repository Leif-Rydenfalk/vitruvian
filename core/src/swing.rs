//! Swings that design themselves.
//!
//! A swing here is not one shape with numbers in it. It is four things found
//! in turn. First what the body does: how far it travels, how fast, and how
//! hard it pulls at the top. Then a structure that carries that pull, chosen
//! from a family of structural systems, none of which is a variation of
//! another. Then a form language that shapes the chosen structure: the line
//! flows, the section thickens where the bending is worst, it twists, it
//! forks, it is faceted or woven, it repeats and grows. Last the joints, the
//! seat and the grips, which follow from the first three.
//!
//! So two seeds do not give the same swing in another colour. They give a
//! different number of legs, a different topology, a different outline.

use crate::grammar::Grammar;
use crate::math::*;
use crate::model::*;
use crate::play::{mag, surfacing, CHILD, G, IN, ZONE};
use crate::shell::{sweep, Spine};

// ------------------------------------------------------------- the words

pub const GRAMMAR: Grammar = Grammar {
    id: "play-element",
    name: "One play element",
    families: &[
        ("Motion", &[
            ("one-swing", "One seat, to and fro", 0),
            ("pair-swing", "Two facing each other on one hanger", 1),
            ("nest-swing", "A nest for several to lie in", 1),
            ("bench-swing", "A long bench for ten at once", 2),
            ("ring-swing", "Seats round a ring, swinging together", 3),
            ("plank-swing", "A plank on two ropes", 0),
            ("stand-swing", "A swing to stand up on", 1),
            ("free-swing", "One rope, swinging every way", 2),
            ("under-swing", "Hung under a crossing", 2),
            ("rock-swing", "The beam itself rocks", 3),
            ("chair-swing", "A platform to roll a chair onto", 1),
            ("giant-swing", "Six metre ropes", 3),
        ]),
        ("Structure", &[
            ("arch-bones", "One bent tube, foot to foot", 0),
            ("tripod-bones", "Three legs to a point", 0),
            ("mast-bones", "A leaning mast held by a stay", 1),
            ("cable-bones", "A cable sagging between two masts", 1),
            ("ring-bones", "A ring on inclined legs", 2),
            ("wave-bones", "A beam waving over five supports", 1),
            ("rib-bones", "Laminated timber ribs leaning together", 1),
            ("fold-bones", "A folded plate", 2),
            ("tree-bones", "A trunk that branches to its tips", 2),
            ("tense-bones", "Struts that never touch, held by cables", 3),
            ("frame-bones", "A space frame of small members", 1),
            ("shell-bones", "A gridshell that is also a roof", 2),
            ("spiral-bones", "A rising spiral", 3),
            ("loop-bones", "A band that returns to itself", 3),
            ("lever-bones", "A cantilever with a counterweight", 2),
            ("spine-bones", "A spine with ribs to the ground", 2),
        ]),
        ("Form", &[
            ("calm-form", "Straight lines, even sections", 0),
            ("flow-form", "The lines bow and the sections taper", 1),
            ("sharp-form", "Few flat faces, hard folds", 1),
            ("woven-form", "Strands wrapping the members", 2),
            ("grown-form", "Forking, twisting, growing along", 2),
        ]),
        ("Stock", &[
            ("steel-made", "Galvanised round tube", 0),
            ("pole-made", "Round robinia poles", 0),
            ("glulam-made", "Laminated timber", 1),
            ("plate-made", "Cut steel plate", 1),
        ]),
        ("Finish", &[
            ("stock-shown", "The materials themselves", 0),
            ("grey-shown", "One grey material, to compare shapes", 0),
            ("bright-shown", "Painted", 1),
        ]),
        ("Surface", &[
            ("bark-under", "Wood mulch", 0),
            ("sand-under", "Sand", 0),
            ("rubber-under", "Poured rubber", 1),
            ("grass-under", "Grass over a mat", 0),
        ]),
    ],
};

pub const MOTION: usize = 0;
pub const SYSTEM: usize = 1;
pub const FORM: usize = 2;
pub const STOCKF: usize = 3;
pub const FINISH: usize = 4;
pub const UNDER: usize = 5;

pub const SYSTEMS: usize = 16;
pub const MOTIONS: usize = 12;

// ------------------------------------------------------------------ maths

/// The cube root, by Newton's method. math.rs keeps square roots only, and
/// a section modulus goes as the cube of the depth, so this is wanted to
/// size a member from the moment it carries.
pub fn cbrt(x: f64) -> f64 {
    if x <= 1e-12 {
        return 0.0;
    }
    let mut r = root(root(x)) + 1e-9;
    let mut i = 0;
    while i < 40 {
        let d = (r * r * r - x) / (3.0 * r * r);
        r = r - d;
        if mag(d) < 1e-13 {
            break;
        }
        i += 1;
    }
    r
}

/// Carries a way up along a line without letting it wring, as pipe does.
fn carry(pts: &Vec<V3>) -> Vec<V3> {
    let mut ups = Vec::new();
    let first = unit(sub(pts[1], pts[0]));
    let mut u = if first.z > 0.9 || first.z < -0.9 { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) };
    for i in 0..pts.len() {
        let b = if i + 1 < pts.len() { i + 1 } else { i };
        let a = if i > 0 { i - 1 } else { 0 };
        let d = unit(sub(pts[b], pts[a]));
        let w = sub(u, mul(d, dot(u, d)));
        if len(w) > 1e-6 {
            u = unit(w);
        }
        ups.push(u);
    }
    ups
}

/// A line from a to b, bowed `bow` metres towards `way` at its middle.
fn bow(a: V3, b: V3, way: V3, bow: f64, n: usize) -> Vec<V3> {
    let mut v = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        v.push(add(crate::shell::mix(a, b, t), mul(way, bow * sin(t * PI))));
    }
    v
}

fn line_of(a: V3, b: V3, n: usize) -> Vec<V3> {
    bow(a, b, p3(0.0, 0.0, 1.0), 0.0, n)
}

/// The point on a polyline at a share of its length, and the way it runs.
fn on(line: &Vec<V3>, s: f64) -> (V3, V3) {
    let n = line.len();
    let mut far = vec![0.0];
    for i in 1..n {
        far.push(far[i - 1] + len(sub(line[i], line[i - 1])));
    }
    let all = max(far[n - 1], 1e-9);
    let want = limit(s, 0.0, 1.0) * all;
    let mut i = 0;
    while i + 2 < n && far[i + 1] < want {
        i += 1;
    }
    let t = limit((want - far[i]) / max(far[i + 1] - far[i], 1e-9), 0.0, 1.0);
    (crate::shell::mix(line[i], line[i + 1], t), unit(sub(line[i + 1], line[i])))
}

// --------------------------------------------------------------- the stock

/// What a member is made of. Each is sized by its own allowable stress.
#[derive(Clone, Copy, PartialEq)]
pub enum Stock {
    Tube,
    Box,
    Pole,
    Glulam,
    Plate,
    Wire,
    Rope,
}

const PSI: f64 = 6.894757;

impl Stock {
    /// Allowable bending stress, kN per square metre. A thousand is 1 MPa.
    pub fn bend(self) -> f64 {
        match self {
            // AISC allowable stress design: 0.66 Fy for a compact section.
            Stock::Tube | Stock::Box | Stock::Plate => 0.66 * 50.0e3 * PSI,
            // Hem-Fir No. 2, the figure bones.rs uses for sawn timber.
            Stock::Pole => 850.0 * PSI,
            // 24F-V4 laminated timber.
            Stock::Glulam => 2400.0 * PSI,
            // A cable does not bend; this is its pull, over its whole area.
            Stock::Wire => 1570.0e3 / 5.0,
            Stock::Rope => 100.0e3 / 7.0,
        }
    }
    /// Section modulus, as a multiple of the half depth cubed.
    pub fn zed(self) -> f64 {
        match self {
            // A round tube walled a sixth of its radius: pi r2 t.
            Stock::Tube => PI / 6.0,
            // A square tube of the same wall.
            Stock::Box => 0.62,
            // Solid round: pi r3 over 4.
            Stock::Pole => PI / 4.0,
            // Rectangular, six tenths as wide as it is deep: b h2 over 6.
            Stock::Glulam => 0.8,
            // A flat plate on edge, a quarter as thick as it is deep.
            Stock::Plate => 1.0 / 3.0,
            _ => 1.0,
        }
    }
    /// The thinnest it is ever made, in half depth.
    pub fn least(self) -> f64 {
        match self {
            Stock::Tube => 0.024,
            Stock::Box => 0.025,
            Stock::Pole => 0.05,
            Stock::Glulam => 0.055,
            Stock::Plate => 0.045,
            Stock::Wire => 0.006,
            Stock::Rope => 0.011,
        }
    }
    pub fn mat(self, grey: bool, paint: Mat) -> Mat {
        if grey {
            return Mat::Concrete;
        }
        match self {
            Stock::Tube | Stock::Box => Mat::Steel,
            Stock::Plate => paint,
            Stock::Pole => Mat::Oak,
            Stock::Glulam => Mat::Timber,
            Stock::Wire => Mat::Chrome,
            Stock::Rope => Mat::Rope,
        }
    }
}

/// What the stock words pick.
pub fn stock_of(sort: usize) -> Stock {
    match sort {
        1 => Stock::Pole,
        2 => Stock::Glulam,
        3 => Stock::Plate,
        _ => Stock::Tube,
    }
}

// ---------------------------------------------------------- form language

/// Seven laws, each a number, not a preset shape. They are mixed gradually,
/// so the family a swing belongs to is a region of this space, not a name.
#[derive(Clone)]
pub struct Form {
    /// How far a line bows away from straight, as a share of its length.
    pub flow: f64,
    /// 0 keeps one section throughout, 1 follows the bending moment.
    pub taper: f64,
    /// Radians the section turns over the length of a member.
    pub twist: f64,
    /// How much a member forks near its head.
    pub branch: f64,
    /// 0 round, 1 three flat faces.
    pub facet: f64,
    /// How much a second strand wraps the first.
    pub weave: f64,
    /// How much each repeat grows over the one before.
    pub grow: f64,
    /// How far the supports lean out of the plane of the swing.
    pub lean: f64,
    pub seg: usize,
}

pub fn form(sort: usize, rng: &mut Rng) -> Form {
    // Each word is a region, not a point: the numbers still vary inside it.
    let (flow, taper, twist, branch, facet, weave, grow) = match sort {
        0 => ((0.0, 0.05), (0.0, 0.3), (0.0, 0.1), (0.0, 0.1), (0.0, 0.2), (0.0, 0.05), (0.0, 0.05)),
        1 => ((0.1, 0.3), (0.6, 1.0), (0.0, 0.5), (0.0, 0.25), (0.0, 0.25), (0.0, 0.2), (0.0, 0.2)),
        2 => ((0.02, 0.14), (0.3, 0.9), (0.0, 0.3), (0.0, 0.2), (0.7, 1.0), (0.0, 0.1), (0.05, 0.3)),
        3 => ((0.05, 0.22), (0.2, 0.8), (0.3, 1.4), (0.1, 0.4), (0.1, 0.6), (0.55, 1.0), (0.0, 0.25)),
        _ => ((0.08, 0.28), (0.5, 1.0), (0.2, 1.1), (0.45, 0.9), (0.0, 0.5), (0.1, 0.5), (0.25, 0.6)),
    };
    Form {
        flow: rng.range(flow.0, flow.1),
        taper: rng.range(taper.0, taper.1),
        twist: rng.range(twist.0, twist.1),
        branch: rng.range(branch.0, branch.1),
        facet: rng.range(facet.0, facet.1),
        weave: rng.range(weave.0, weave.1),
        grow: rng.range(grow.0, grow.1),
        lean: rng.range(-0.35, 0.45),
        seg: 10 + rng.below(9),
    }
}

// ------------------------------------------------------------- the motion

pub const BELT: usize = 0;
pub const BUCKET: usize = 1;
pub const SHELL: usize = 2;
pub const NET: usize = 3;
pub const PLANK: usize = 4;
pub const HAMMOCK: usize = 5;
pub const SADDLE: usize = 6;
pub const DISC: usize = 7;
pub const NEST: usize = 8;
pub const BENCH: usize = 9;
pub const FACE: usize = 10;
pub const DECK: usize = 11;

/// What the body does. Everything else is answerable to this.
#[derive(Clone)]
pub struct Motion {
    pub id: usize,
    pub name: &'static str,
    /// How many hang from the structure.
    pub seats: usize,
    pub seat: usize,
    /// How wide the seat is along the hanger line.
    pub wide: f64,
    /// The clear length the hanger line must cover.
    pub span: f64,
    /// Length of a hanger, and where the seat rests above the surface.
    pub rope: f64,
    pub rest: f64,
    /// How far from rest it is let go, in radians.
    pub swung: f64,
    /// 0 to and fro across the hanger line, 1 every way, 2 round a ring.
    pub axis: u8,
    /// Mass of the riders of one seat, in kilograms.
    pub riders: f64,
    /// How far apart the two cords of one hanger are.
    pub spread: f64,
}

pub fn motion(sort: usize, rng: &mut Rng) -> Motion {
    let sort = sort % MOTIONS;
    let (name, seats, seat, wide, rope, swung, axis, riders) = match sort {
        0 => ("one seat to and fro", 1 + rng.below(2), BELT, 0.45, rng.range(1.7, 2.3), 1.05, 0u8, CHILD),
        1 => ("two facing each other", 1, FACE, 1.0, rng.range(1.7, 2.2), 0.95, 0, 2.0 * CHILD),
        2 => ("a nest to lie in", 1, NEST, rng.range(0.95, 1.3), rng.range(1.8, 2.4), 0.9, 1, 3.0 * CHILD),
        3 => ("a bench for ten", 1, BENCH, rng.range(4.2, 6.0), rng.range(2.3, 3.1), 0.8, 0, 10.0 * CHILD),
        4 => ("a ring that swings round", 6 + rng.below(5), DISC, 0.42, rng.range(1.9, 2.6), 0.85, 2, CHILD),
        5 => ("a plank on two ropes", 1, PLANK, rng.range(0.8, 1.25), rng.range(1.8, 2.4), 1.0, 0, 2.0 * CHILD),
        6 => ("a swing to stand on", 1 + rng.below(2), SADDLE, 0.5, rng.range(2.0, 2.7), 1.1, 0, CHILD),
        7 => ("one rope, every way", 1, BUCKET, 0.5, rng.range(1.35, 1.68), 1.0, 1, CHILD),
        8 => ("hung under a crossing", 2 + rng.below(2), SHELL, 0.5, rng.range(1.6, 2.2), 0.9, 0, CHILD),
        9 => ("a beam that rocks", 2 + rng.below(3), HAMMOCK, rng.range(0.9, 1.3), rng.range(1.4, 2.0), 0.7, 0, 2.0 * CHILD),
        10 => ("a platform for a chair", 1, DECK, rng.range(1.25, 1.6), rng.range(2.1, 2.8), 0.6, 0, 2.5 * CHILD),
        _ => ("six metre ropes", 1 + rng.below(2), NET, 0.75, rng.range(4.6, 6.4), 1.15, 0, 2.0 * CHILD),
    };
    // The seat at rest is drawn first and the pivot follows from it, so
    // that table 7 is kept by how the swing is made, not by a later repair.
    let rest = match seat {
        BUCKET => rng.range(0.63, 0.72),
        DECK => rng.range(0.34, 0.44),
        NEST => rng.range(0.42, 0.62),
        _ => rng.range(0.4, 0.66),
    };
    // Each seat wants 30 in from the frame and 24 in between; a ring
    // measures its span round the ring instead.
    let mut span = if axis == 2 {
        seats as f64 * (wide + 24.0 * IN) / PI
    } else {
        2.0 * 30.0 * IN + seats as f64 * wide + 24.0 * IN * (seats as f64 - 1.0)
    };
    span = max(span, 1.6) + rng.range(0.05, 0.5);
    Motion { id: sort, name, seats, seat, wide, span, rope, rest, swung, axis, riders, spread: rng.range(0.53, 0.72) }
}

impl Motion {
    pub fn pivot(&self) -> f64 {
        self.rope + self.rest
    }
    /// Speed at the bottom, the pull as a share of the hanging weight, and
    /// how far the seat reaches out.
    pub fn force(&self) -> (f64, f64, f64) {
        let drop = self.rope * (1.0 - cos(self.swung));
        (root(2.0 * G * drop), 3.0 - 2.0 * cos(self.swung), self.rope * sin(self.swung))
    }
    /// The pull of one seat at the bottom of its travel, in kN.
    pub fn pull(&self) -> f64 {
        let (_, g, _) = self.force();
        self.riders * g * G / 1000.0
    }
}

// ---------------------------------------------------------- the structure

/// One member: where it runs, how thick it is at each point, what of.
pub struct Limb {
    pub line: Vec<V3>,
    pub rad: Vec<f64>,
    pub stock: Stock,
    /// 0 a cable, 1 a cantilever, 2 held at both ends.
    pub held: u8,
    pub worst: f64,
}

/// A whole structure, before it is drawn.
pub struct Bones {
    pub limbs: Vec<Limb>,
    /// The line the hangers are fixed to.
    pub beam: Vec<V3>,
    /// Where the structure meets the ground.
    pub feet: Vec<V2>,
    pub tall: f64,
    pub name: &'static str,
    /// A code for how the parts are joined, for the variety test.
    pub topo: u8,
    /// The worst share of the allowable stress anywhere.
    pub worst: f64,
}

/// Sizes one member from the bending it carries, thick where it works
/// hardest. `load` is in kN, `held` says how it is propped.
fn shape(line: Vec<V3>, stock: Stock, held: u8, load: f64, f: &Form) -> Limb {
    let n = line.len();
    let mut mom = vec![0.0; n];
    let mut run = 0.0;
    for i in 1..n {
        run += len(sub(line[i], line[i - 1]));
    }
    if held == 2 {
        // A two pinned arch under its load: the thrust times how far the
        // line leaves the chord between its feet, less the simple bending.
        let (a, b) = (line[0], line[n - 1]);
        let chord = sub(b, a);
        let l = max(len(chord), 1e-6);
        let d = mul(chord, 1.0 / l);
        let mut rise: f64 = 0.0;
        for p in line.iter() {
            let q = sub(*p, a);
            rise = max(rise, len(sub(q, mul(d, dot(q, d)))));
        }
        let thrust = load * l / max(4.0 * rise, 0.25);
        for i in 0..n {
            let q = sub(line[i], a);
            let x = dot(q, d);
            let off = len(sub(q, mul(d, dot(q, d))));
            mom[i] = mag(load * 0.5 * min(x, l - x) - thrust * off);
        }
    } else if held == 1 {
        // A cantilever: the load at the free end, times how far off it is.
        let tip = line[n - 1];
        for i in 0..n {
            mom[i] = load * len(sub(tip, line[i])) * 0.6;
        }
    }
    let z = stock.zed() * stock.bend();
    // Slender members are made stouter than the bending alone asks for,
    // because they must not buckle and must not be alarming to lean on.
    let floor = max(stock.least(), run / 90.0);
    let mut big: f64 = floor;
    let mut want = Vec::new();
    for i in 0..n {
        let r = max(floor, cbrt(mom[i] / max(z, 1e-9)));
        big = max(big, r);
        want.push(r);
    }
    let mut rad = Vec::new();
    let mut worst: f64 = 0.0;
    for i in 0..n {
        // Taper mixes between one section throughout and the true profile.
        let r = lerp(big, want[i], f.taper);
        rad.push(r);
        if held != 0 {
            worst = max(worst, mom[i] / max(stock.zed() * r * r * r * stock.bend(), 1e-9));
        }
    }
    if held == 0 {
        let area = PI * rad[0] * rad[0];
        worst = load / max(area * stock.bend(), 1e-9);
    }
    Limb { line, rad, stock, held, worst }
}

/// Builds one of sixteen structural systems to carry a motion. None of them
/// is a variation of another: the number of supports, the way the parts are
/// joined and the outline are all different.
pub fn bones(sys: usize, mo: &Motion, st: Stock, f: &Form, grow: f64, rise: f64, rng: &mut Rng) -> Bones {
    let sys = sys % SYSTEMS;
    let s = mo.span * grow;
    let p = mo.pivot() * rise;
    let w = mo.pull() * mo.seats as f64;
    let half = s / 2.0;
    let seg = f.seg;
    let mut limbs: Vec<Limb> = Vec::new();
    let feet: Vec<V2>;
    let beam: Vec<V3>;
    let topo: u8;
    let name: &'static str;
    // How far the rider reaches out, so that the structure can keep clear.
    let (_, _, reach) = mo.force();
    let out = reach + 0.9;
    match sys {
        0 => {
            // One bent tube, foot to foot, the hangers fixed to the crown.
            name = "one bent tube";
            topo = 0;
            let e = rng.range(0.5, 1.5);
            let crown = p + rng.range(0.35, 1.3);
            let mut line = Vec::new();
            let n = seg * 2;
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let x = lerp(-half - e, half + e, t);
                // Not a circle: a power curve, so the springing is steep.
                let k = 1.0 - mag(2.0 * t - 1.0);
                let z = crown * (k * (2.0 - k)) * 0.5 + crown * 0.5 * smooth(k);
                let y = f.flow * s * 0.35 * sin(t * PI) * (if f.lean > 0.0 { 1.0 } else { -1.0 });
                line.push(p3(x, y, min(z, crown)));
            }
            let mut top = Vec::new();
            for q in line.iter() {
                if mag(q.x) <= half && q.z > p * 0.8 {
                    top.push(*q);
                }
            }
            if top.len() < 2 {
                top = vec![p3(-half, 0.0, crown), p3(half, 0.0, crown)];
            }
            beam = top;
            feet = vec![p2(-half - e, line[0].y), p2(half + e, 0.0)];
            limbs.push(shape(line, st, 2, w, f));
        }
        1 => {
            // Two tripods, a beam between their apexes.
            name = "two tripods";
            topo = 1;
            let apex = p + rng.range(0.2, 0.7);
            let spreadf = rng.range(0.7, 1.5);
            let mut fe = Vec::new();
            for side in 0..2 {
                let sx = if side == 0 { -1.0 } else { 1.0 };
                let a = p3(sx * (half + rng.range(0.1, 0.5)), f.lean * 0.4 * sx, apex);
                for leg in 0..3 {
                    let ang = leg as f64 / 3.0 * TAU + sx * f.twist * 0.4 + rng.range(-0.1, 0.1);
                    let foot = p3(a.x + spreadf * cos(ang), a.y + spreadf * sin(ang) * (1.0 + f.lean), 0.0);
                    fe.push(p2(foot.x, foot.y));
                    limbs.push(shape(bow(foot, a, p3(0.0, 0.0, 1.0), f.flow * apex * 0.4, seg), st, 1, w * 0.4, f));
                }
            }
            let a = p3(-half, 0.0, apex);
            let b = p3(half, 0.0, apex);
            let line = bow(a, b, p3(0.0, 0.0, -1.0), f.flow * s * 0.18, seg);
            beam = line.clone();
            limbs.push(shape(line, st, 2, w, f));
            feet = fe;
        }
        2 => {
            // A mast leaning over the swing, held back by a stay.
            name = "a leaning mast and its stay";
            topo = 2;
            let base = p2(-half - rng.range(0.6, 1.6), rng.range(-0.4, 0.4));
            let head = p3(base.x + rng.range(0.6, 1.8), base.y * 0.3, p + rng.range(0.8, 2.2));
            let mast = bow(p3(base.x, base.y, 0.0), head, p3(1.0, 0.0, 0.0), f.flow * head.z * 0.5, seg);
            limbs.push(shape(mast, st, 1, w, f));
            let anchor = p2(base.x - rng.range(1.6, 3.4), base.y);
            limbs.push(shape(line_of(head, p3(anchor.x, anchor.y, 0.0), 4), Stock::Wire, 0, w * 1.6, f));
            let tip = p3(half + rng.range(0.1, 0.6), 0.0, p + rng.range(0.0, 0.45));
            let arm = bow(head, tip, p3(0.0, 0.0, 1.0), f.flow * s * 0.25, seg);
            beam = arm.clone();
            limbs.push(shape(arm, st, 1, w, f));
            feet = vec![base, anchor];
        }
        3 => {
            // Two masts and a cable sagging between them.
            name = "a cable between two masts";
            topo = 3;
            let lift = rng.range(0.9, 2.4);
            let mut fe = Vec::new();
            let mut heads = Vec::new();
            for side in 0..2 {
                let sx = if side == 0 { -1.0 } else { 1.0 };
                let foot = p2(sx * (half + rng.range(0.5, 1.4)), f.lean * sx * 0.6);
                let head = p3(foot.x * rng.range(0.92, 1.0), foot.y * 0.2, p + lift * rng.range(0.85, 1.15));
                limbs.push(shape(bow(p3(foot.x, foot.y, 0.0), head, p3(-sx, 0.0, 0.0), f.flow * head.z * 0.3, seg), st, 1, w * 0.7, f));
                let back = p2(sx * (half + rng.range(2.2, 3.8)), foot.y);
                limbs.push(shape(line_of(head, p3(back.x, back.y, 0.0), 4), Stock::Wire, 0, w, f));
                fe.push(foot);
                fe.push(back);
                heads.push(head);
            }
            // A true catenary, found by how much it must sag to reach p.
            let sag = max(heads[0].z - p, 0.25);
            let mut line = Vec::new();
            let n = seg * 2;
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let q = 2.0 * t - 1.0;
                line.push(p3(lerp(heads[0].x, heads[1].x, t), lerp(heads[0].y, heads[1].y, t), heads[0].z - sag * (1.0 - q * q)));
            }
            beam = line.clone();
            limbs.push(shape(line, Stock::Wire, 0, w * 2.5, f));
            feet = fe;
        }
        4 => {
            // A ring held up on legs leaning in, the seats round it.
            name = "a ring on inclined legs";
            topo = 4;
            let r = max(half, 1.4);
            let tilt = rng.range(0.0, 0.42);
            let lift = p + rng.range(0.0, 0.5);
            let mut line = Vec::new();
            let n = seg * 3;
            for i in 0..n + 1 {
                let a = i as f64 / n as f64 * TAU;
                line.push(p3(r * cos(a), r * sin(a), lift + r * sin(a) * sin(tilt)));
            }
            beam = line.clone();
            limbs.push(shape(line, st, 2, w, f));
            let legs = 3 + rng.below(2);
            let mut fe = Vec::new();
            for i in 0..legs {
                let a = i as f64 / legs as f64 * TAU + f.twist * 0.3;
                let top = p3(r * cos(a), r * sin(a), lift + r * sin(a) * sin(tilt));
                let foot = p2(top.x * rng.range(1.15, 1.6), top.y * rng.range(1.15, 1.6));
                fe.push(foot);
                limbs.push(shape(bow(p3(foot.x, foot.y, 0.0), top, p3(0.0, 0.0, 1.0), f.flow * top.z * 0.4, seg), st, 1, w * 0.5, f));
            }
            feet = fe;
        }
        5 => {
            // A beam waving over five posts of unequal height. The seats
            // hang from the crests, so each rope is a different length.
            name = "a beam waving over five posts";
            topo = 5;
            let posts = 4 + rng.below(3);
            let mut fe = Vec::new();
            let mut heads = Vec::new();
            for i in 0..posts {
                let t = i as f64 / (posts - 1) as f64;
                let x = lerp(-half - 0.3, half + 0.3, t);
                let z = p + rng.range(-0.25, 0.55) + f.grow * 1.2 * t;
                let y = f.lean * 0.8 * sin(t * PI * 2.0);
                heads.push(p3(x, y, z));
                fe.push(p2(x, y));
                limbs.push(shape(line_of(p3(x, y, 0.0), p3(x, y, z), seg), st, 1, w * 0.4, f));
            }
            let mut line = Vec::new();
            let n = seg * 3;
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let (q, _) = on(&heads, t);
                line.push(p3(q.x, q.y, q.z + f.flow * 1.4 * sin(t * PI * posts as f64)));
            }
            beam = line.clone();
            limbs.push(shape(line, st, 2, w, f));
            feet = fe;
        }
        6 => {
            // Laminated ribs leaning against one another, a pointed arch.
            name = "laminated ribs leaning together";
            topo = 6;
            let bays = 2 + rng.below(2);
            let apex = p + rng.range(0.5, 1.8);
            let foot_out = rng.range(0.8, 2.0);
            let mut fe = Vec::new();
            let mut heads = Vec::new();
            for i in 0..bays {
                let t = if bays == 1 { 0.5 } else { i as f64 / (bays - 1) as f64 };
                let x = lerp(-half, half, t);
                let z = apex * (1.0 + f.grow * (t - 0.5));
                heads.push(p3(x, 0.0, z));
                for side in 0..2 {
                    let sy = if side == 0 { -1.0 } else { 1.0 };
                    let foot = p2(x + f.lean * 0.5 * sy, sy * foot_out);
                    fe.push(foot);
                    limbs.push(shape(bow(p3(foot.x, foot.y, 0.0), p3(x, 0.0, z), p3(0.0, sy, 0.0), f.flow * z * 0.6, seg), Stock::Glulam, 1, w * 0.5, f));
                }
            }
            let line = if heads.len() > 1 {
                bow(heads[0], heads[heads.len() - 1], p3(0.0, 0.0, 1.0), f.flow * s * 0.15, seg)
            } else {
                line_of(p3(-half, 0.0, apex), p3(half, 0.0, apex), seg)
            };
            beam = line.clone();
            limbs.push(shape(line, Stock::Glulam, 2, w, f));
            feet = fe;
        }
        7 => {
            // A folded plate: one sheet creased into legs and a beam.
            name = "a folded plate";
            topo = 7;
            let folds = 3 + rng.below(3);
            let top = p + rng.range(0.15, 0.6);
            let mut fe = Vec::new();
            for side in 0..2 {
                let sx = if side == 0 { -1.0 } else { 1.0 };
                let x = sx * (half + rng.range(0.15, 0.5));
                let mut line = Vec::new();
                for i in 0..folds + 1 {
                    let t = i as f64 / folds as f64;
                    let y = (if i % 2 == 0 { 1.0 } else { -1.0 }) * rng.range(0.35, 1.0) * (1.0 - t * 0.4);
                    line.push(p3(x + f.lean * t * sx, y, t * top));
                }
                fe.push(p2(line[0].x, line[0].y));
                limbs.push(shape(line, Stock::Plate, 1, w * 0.6, f));
            }
            let a = p3(-half, 0.0, top);
            let b = p3(half, 0.0, top);
            let mut line = Vec::new();
            let n = max(4.0, folds as f64 * 2.0) as usize;
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let y = (if i % 2 == 0 { 1.0 } else { -1.0 }) * f.facet * 0.3;
                line.push(p3(lerp(a.x, b.x, t), y, top - f.flow * 0.6 * sin(t * PI)));
            }
            beam = line.clone();
            limbs.push(shape(line, Stock::Plate, 2, w, f));
            feet = fe;
        }
        8 => {
            // A trunk that branches to its tips, the beam on the tips.
            name = "a trunk that branches";
            topo = 8;
            let trunks = if s > 4.0 { 2 } else { 1 };
            let mut tips: Vec<V3> = Vec::new();
            let mut fe = Vec::new();
            for t in 0..trunks {
                let bx = if trunks == 1 { 0.0 } else { (t as f64 - 0.5) * s * 0.7 };
                let foot = p2(bx, f.lean * 0.3);
                fe.push(foot);
                let fork = p + rng.range(-1.0, -0.4);
                let root3 = p3(bx, foot.y, 0.0);
                let knee = p3(bx + f.flow * 0.6, foot.y * 0.5, fork);
                limbs.push(shape(bow(root3, knee, p3(0.3, 0.0, 0.0), f.flow * fork * 0.4, seg), st, 1, w, f));
                let arms = 2 + rng.below(2);
                for a in 0..arms {
                    let ang = a as f64 / arms as f64 * TAU + f.twist;
                    let mid = p3(knee.x + cos(ang) * s * 0.18, knee.y + sin(ang) * 0.5, lerp(fork, p, 0.55));
                    limbs.push(shape(bow(knee, mid, p3(cos(ang), 0.0, 0.0), f.flow * 0.5, seg), st, 1, w * 0.5, f));
                    let kids = 2;
                    for q in 0..kids {
                        let sx = if q == 0 { -1.0 } else { 1.0 };
                        let tip = p3(mid.x + sx * s * (0.18 + f.branch * 0.3) / trunks as f64, mid.y + sin(ang) * 0.4, p + rng.range(0.0, 0.3));
                        limbs.push(shape(bow(mid, tip, p3(sx, 0.0, 0.3), f.flow * 0.4, seg), st, 1, w * 0.25, f));
                        tips.push(tip);
                    }
                }
            }
            // The beam runs over the tips, from the leftmost to the right.
            let (mut lo, mut hi) = (tips[0], tips[0]);
            for q in tips.iter() {
                if q.x < lo.x {
                    lo = *q;
                }
                if q.x > hi.x {
                    hi = *q;
                }
            }
            let a = p3(min(lo.x, -half), lo.y, lo.z);
            let b = p3(max(hi.x, half), hi.y, hi.z);
            let line = bow(a, b, p3(0.0, 0.0, 1.0), f.flow * s * 0.12, seg);
            beam = line.clone();
            limbs.push(shape(line, st, 2, w, f));
            feet = fe;
        }
        9 => {
            // Struts that never touch, held apart by cables alone.
            name = "struts held apart by cables";
            topo = 9;
            let r = max(half * 0.9, 1.2);
            let top = p + rng.range(0.2, 0.8);
            let legs = 3;
            let mut fe = Vec::new();
            let mut heads = Vec::new();
            let skew = rng.range(0.5, 1.2);
            for i in 0..legs {
                let a = i as f64 / legs as f64 * TAU;
                let foot = p2(r * cos(a), r * sin(a) * (1.0 + f.lean * 0.4));
                let head = p3(r * 0.55 * cos(a + skew), r * 0.55 * sin(a + skew), top);
                fe.push(foot);
                heads.push(head);
                limbs.push(shape(line_of(p3(foot.x, foot.y, 0.0), head, seg), st, 1, w * 0.5, f));
            }
            for i in 0..legs {
                let j = (i + 1) % legs;
                limbs.push(shape(line_of(heads[i], heads[j], 3), Stock::Wire, 0, w * 0.8, f));
                limbs.push(shape(line_of(heads[i], p3(fe[j].x, fe[j].y, 0.0), 3), Stock::Wire, 0, w * 0.8, f));
            }
            let a = p3(-half, 0.0, top - 0.1);
            let b = p3(half, 0.0, top - 0.1);
            let line = bow(a, b, p3(0.0, 0.0, -1.0), f.flow * s * 0.1, seg);
            beam = line.clone();
            limbs.push(shape(line, st, 2, w, f));
            feet = fe;
        }
        10 => {
            // A space frame: two chords and the diagonals between them.
            name = "a space frame";
            topo = 10;
            let deep = rng.range(0.35, 0.95);
            let top = p + deep;
            let n = 4 + rng.below(5);
            let mut up: Vec<V3> = Vec::new();
            let mut lo: Vec<V3> = Vec::new();
            for i in 0..n + 1 {
                let t = i as f64 / n as f64;
                let x = lerp(-half - 0.4, half + 0.4, t);
                let camber = f.flow * s * 0.07 * sin(t * PI);
                up.push(p3(x, f.twist * 0.25 * sin(t * PI * 2.0), top + camber));
                lo.push(p3(x, -f.twist * 0.25 * sin(t * PI * 2.0), p - 0.05 + camber));
            }
            limbs.push(shape(up.clone(), st, 2, w * 0.6, f));
            limbs.push(shape(lo.clone(), st, 2, w * 0.6, f));
            for i in 0..n {
                limbs.push(shape(line_of(lo[i], up[i + 1], 2), Stock::Tube, 1, w * 0.2, f));
                limbs.push(shape(line_of(up[i], lo[i + 1], 2), Stock::Tube, 1, w * 0.2, f));
            }
            let mut fe = Vec::new();
            for side in 0..2 {
                let sx = if side == 0 { -1.0 } else { 1.0 };
                for q in 0..2 {
                    let sy = if q == 0 { -1.0 } else { 1.0 };
                    let foot = p2(sx * (half + rng.range(0.1, 0.6)), sy * rng.range(0.7, 1.6));
                    fe.push(foot);
                    limbs.push(shape(line_of(p3(foot.x, foot.y, 0.0), p3(sx * half, 0.0, p - 0.05), seg), st, 1, w * 0.3, f));
                }
            }
            beam = lo;
            feet = fe;
        }
        11 => {
            // A gridshell, which is a roof as well as a frame.
            name = "a gridshell that is also a roof";
            topo = 11;
            let rx = half + rng.range(0.8, 2.0);
            let ry = max(out + 0.6, rng.range(2.0, 3.6));
            let crown = p + rng.range(0.6, 1.8);
            let ribs = 3 + rng.below(3);
            let mut fe = Vec::new();
            for i in 0..ribs {
                let t = if ribs == 1 { 0.5 } else { i as f64 / (ribs - 1) as f64 };
                let y = lerp(-ry, ry, t) * rng.range(0.9, 1.0);
                let h = crown * root(max(1.0 - (y / ry) * (y / ry), 0.04));
                let mut line = Vec::new();
                let nn = seg * 2;
                for q in 0..nn + 1 {
                    let u = q as f64 / nn as f64;
                    let x = lerp(-rx, rx, u);
                    let k = 1.0 - (x / rx) * (x / rx);
                    line.push(p3(x, y + f.twist * 0.3 * sin(u * PI), h * root(max(k, 0.0))));
                }
                fe.push(p2(-rx, y));
                fe.push(p2(rx, y));
                limbs.push(shape(line, st, 2, w * 0.5, f));
            }
            // The lengthways members, which make it a shell and not ribs.
            let longs = 3 + rng.below(3);
            for i in 0..longs {
                let u = (i as f64 + 0.5) / longs as f64;
                let x = lerp(-rx * 0.82, rx * 0.82, u);
                let k = 1.0 - (x / rx) * (x / rx);
                let mut line = Vec::new();
                for q in 0..seg + 1 {
                    let v = q as f64 / seg as f64;
                    let y = lerp(-ry, ry, v);
                    let h = crown * root(max(1.0 - (y / ry) * (y / ry), 0.04));
                    line.push(p3(x, y, h * root(max(k, 0.0))));
                }
                limbs.push(shape(line, st, 2, w * 0.3, f));
            }
            let a = p3(-half, 0.0, p);
            let b = p3(half, 0.0, p);
            let line = bow(a, b, p3(0.0, 0.0, 1.0), f.flow * s * 0.08, seg);
            beam = line.clone();
            limbs.push(shape(line, st, 2, w, f));
            feet = fe;
        }
        12 => {
            // A rising spiral, so no two seats hang from the same height.
            name = "a rising spiral";
            topo = 12;
            let r = max(half * 0.8, 1.3);
            let turns = rng.range(1.1, 2.4);
            let top = p + rng.range(0.4, 1.6);
            let nn = seg * 4;
            let mut line = Vec::new();
            for i in 0..nn + 1 {
                let t = i as f64 / nn as f64;
                let a = t * turns * TAU;
                let rr = r * (0.45 + 0.55 * t) * (1.0 + f.grow * (t - 0.5));
                line.push(p3(rr * cos(a), rr * sin(a), top * smooth(t)));
            }
            limbs.push(shape(line.clone(), st, 1, w, f));
            // A mast up the middle, because a spiral alone would unwind.
            limbs.push(shape(line_of(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, top), seg), st, 1, w * 0.5, f));
            let mut up = Vec::new();
            for q in line.iter() {
                if q.z > p * 0.72 {
                    up.push(*q);
                }
            }
            if up.len() < 2 {
                up = vec![line[nn - 1], line[nn]];
            }
            beam = up;
            feet = vec![p2(line[0].x, line[0].y), p2(0.0, 0.0)];
        }
        13 => {
            // A band that returns to itself, turning over as it goes.
            name = "a band that returns to itself";
            topo = 13;
            let rx = half + rng.range(0.3, 1.2);
            let ry = max(out * 0.5, rng.range(0.9, 2.1));
            let lift = p + rng.range(0.1, 0.9);
            let nn = seg * 4;
            let mut line = Vec::new();
            for i in 0..nn + 1 {
                let t = i as f64 / nn as f64;
                let a = t * TAU;
                let z = lift * (0.5 - 0.5 * cos(a * (1.0 + f.grow))) + 0.12;
                line.push(p3(rx * cos(a), ry * sin(a) * (1.0 + f.twist * 0.2 * cos(a)), z));
            }
            limbs.push(shape(line.clone(), st, 2, w, f));
            let mut up = Vec::new();
            for q in line.iter() {
                if q.z > lift * 0.75 {
                    up.push(*q);
                }
            }
            if up.len() < 2 {
                up = vec![p3(-half, 0.0, lift), p3(half, 0.0, lift)];
            }
            beam = up;
            let mut fe = Vec::new();
            for q in line.iter() {
                if q.z < 0.2 {
                    fe.push(p2(q.x, q.y));
                }
            }
            if fe.len() < 2 {
                fe = vec![p2(rx, 0.0), p2(-rx, 0.0)];
            }
            feet = vec![fe[0], fe[fe.len() - 1]];
        }
        14 => {
            // One mast, a long arm over the swing and a stone behind it.
            name = "a cantilever and its counterweight";
            topo = 14;
            let base = p2(-half - rng.range(0.3, 1.1), rng.range(-0.3, 0.3));
            let head = p3(base.x, base.y, p + rng.range(0.6, 2.0));
            limbs.push(shape(bow(p3(base.x, base.y, 0.0), head, p3(-1.0, 0.0, 0.0), f.flow * head.z * 0.35, seg), st, 1, w * 1.4, f));
            let tip = p3(half + rng.range(0.1, 0.7), 0.0, p + rng.range(-0.1, 0.4));
            let arm = bow(head, tip, p3(0.0, 0.0, 1.0), f.flow * s * 0.3, seg);
            beam = arm.clone();
            limbs.push(shape(arm, st, 1, w, f));
            let back = p3(base.x - rng.range(1.0, 2.2), base.y, head.z - rng.range(0.1, 0.5));
            limbs.push(shape(line_of(head, back, 4), st, 1, w * 0.6, f));
            limbs.push(shape(line_of(back, p3(back.x, back.y, 0.5), 3), Stock::Wire, 0, w, f));
            feet = vec![base, p2(back.x, back.y)];
        }
        _ => {
            // A spine with ribs down to the ground, alternately each side.
            name = "a spine with ribs";
            topo = 15;
            let top = p + rng.range(0.25, 1.1);
            let nn = seg * 3;
            let mut line = Vec::new();
            for i in 0..nn + 1 {
                let t = i as f64 / nn as f64;
                line.push(p3(lerp(-half - 0.5, half + 0.5, t), f.twist * 0.5 * sin(t * PI * 2.0), top - f.flow * 1.2 * (1.0 - sin(t * PI))));
            }
            beam = line.clone();
            limbs.push(shape(line.clone(), st, 2, w, f));
            let ribs = 4 + rng.below(5);
            let mut fe = Vec::new();
            for i in 0..ribs {
                let t = (i as f64 + 0.5) / ribs as f64;
                let (q, _) = on(&line, t);
                let sy = if i % 2 == 0 { 1.0 } else { -1.0 };
                let spread = rng.range(0.6, 1.8) * (1.0 + f.grow * (t - 0.5));
                let foot = p2(q.x + f.lean * 0.4, q.y + sy * spread);
                fe.push(foot);
                limbs.push(shape(bow(q, p3(foot.x, foot.y, 0.0), p3(0.0, sy, 0.0), f.flow * q.z * 0.5, seg), st, 1, w * 0.45, f));
            }
            feet = fe;
        }
    }
    let mut tall: f64 = 0.0;
    let mut worst: f64 = 0.0;
    for l in limbs.iter() {
        for q in l.line.iter() {
            tall = max(tall, q.z);
        }
        worst = max(worst, l.worst);
    }
    Bones { limbs, beam, feet, tall, name, topo, worst }
}

// ------------------------------------------------------------ the hangers

/// Where one seat hangs: the beam point it is fixed to, a rigid drop link
/// to the pivot, the way it travels, and its rope.
pub struct Hang {
    pub top: V3,
    pub pivot: V3,
    pub way: V3,
    pub rope: f64,
    pub seat: usize,
    pub wide: f64,
}

/// Places the seats along the beam, keeping 30 in from the ends of the
/// hanger line and 24 in between. Where the beam runs higher than the
/// motion wants its pivot, a rigid link drops to the pivot, so that every
/// seat rests at the one height table 7 asks for.
pub fn hangers(b: &Bones, mo: &Motion, extra: f64) -> Vec<Hang> {
    let n = mo.seats;
    let mut out = Vec::new();
    let mut run = 0.0;
    for i in 1..b.beam.len() {
        run += len(sub(b.beam[i], b.beam[i - 1]));
    }
    let run = max(run, 0.5);
    // A ring only swings round if the beam closes on itself.
    let shut = len(sub(b.beam[0], b.beam[b.beam.len() - 1])) < 0.6;
    let want = mo.pivot();
    for i in 0..n {
        let s = if mo.axis == 2 && shut {
            (i as f64 + 0.5) / n as f64
        } else {
            // The clearances are kept first, and the slack shared out.
            // The inset may never eat into the 24 in between two seats.
            let room = if n > 1 {
                max(0.0, (1.0 - (mo.wide + 24.0 * IN) * (n - 1) as f64 / run) * 0.5)
            } else {
                0.45
            };
            let edge = min(min((30.0 * IN + mo.wide * 0.5 + extra) / run, room), 0.45);
            if n == 1 {
                0.5
            } else {
                lerp(edge, 1.0 - edge, i as f64 / (n - 1) as f64)
            }
        };
        let (at, along) = on(&b.beam, s);
        let flat = unit(p3(along.x, along.y, 0.0));
        let way = if mo.axis == 2 && shut { flat } else { unit(p3(-flat.y, flat.x, 0.0)) };
        let pivot = p3(at.x, at.y, min(at.z, want));
        out.push(Hang { top: at, pivot, way, rope: mo.rope, seat: mo.seat, wide: mo.wide });
    }
    out
}

/// How close the structure comes to the body of a swinging rider. The arc
/// is walked from one end to the other with a box round the rider.
pub fn clearance(b: &Bones, h: &Hang, swung: f64) -> f64 {
    let mut worst = 99.0;
    let steps = 13;
    for i in 0..steps {
        let a = lerp(-swung, swung, i as f64 / (steps - 1) as f64);
        let seat = add(h.pivot, add(mul(h.way, h.rope * sin(a)), p3(0.0, 0.0, -h.rope * cos(a))));
        // The rider sits on it and leans back, so take a body above it.
        for q in 0..4 {
            let body = add(seat, p3(0.0, 0.0, q as f64 * 0.4));
            for l in b.limbs.iter() {
                for (j, w) in l.line.iter().enumerate() {
                    // The rope's own fixing is not an obstruction.
                    if len(sub(*w, h.top)) < 0.5 || len(sub(*w, h.pivot)) < 0.5 {
                        continue;
                    }
                    let d = len(sub(*w, body)) - l.rad[j] - 0.3 - h.wide * 0.5;
                    worst = min(worst, d);
                }
            }
        }
    }
    worst
}

/// How near the structure comes to the side of a seat at rest. This is
/// what dimension D1 of table 7 measures, and it is not the same as the
/// clearance through the arc.
pub fn side_clear(b: &Bones, h: &Hang) -> f64 {
    let c = add(h.pivot, p3(0.0, 0.0, -h.rope));
    let mut worst = 99.0;
    for l in b.limbs.iter() {
        for (j, q) in l.line.iter().enumerate() {
            if mag(q.z - c.z) > 0.9 {
                continue;
            }
            let d = len(p3(q.x - c.x, q.y - c.y, 0.0)) - l.rad[j] - h.wide * 0.5;
            worst = min(worst, d);
        }
    }
    worst
}

// -------------------------------------------------------------- the seats

/// A seat as a section curve, closed, in (across the travel, up), at a
/// share `u` along its width. Every seat in the place comes from here.
fn section(sort: usize, u: f64, rng_mix: f64) -> Vec<(f64, f64)> {
    let dip = sin(u * PI);
    match sort {
        BELT => {
            // A strap that dishes along its width.
            let z = -0.05 * dip;
            vec![(-0.11, z + 0.015), (0.11, z + 0.015), (0.11, z - 0.015), (-0.11, z - 0.015)]
        }
        BUCKET => {
            // A tub with high sides and holes for the legs, drawn as a
            // closed section: up the outside, over, down the inside.
            let h = 0.16 + 0.1 * dip;
            let o = 0.21;
            let i = o - 0.035;
            vec![(-o, 0.0), (-o, h), (-i, h), (-i, 0.035), (i, 0.035), (i, h), (o, h), (o, 0.0)]
        }
        SHELL => {
            let back = 0.1 + 0.26 * u * u;
            vec![(-0.19, 0.0), (-0.19, 0.03), (0.17, back), (0.2, back), (0.2, -0.02), (-0.19, -0.03)]
        }
        PLANK | NET => {
            let t = 0.022 + 0.01 * dip;
            vec![(-0.13, -t), (0.13, -t), (0.13, t), (-0.13, t)]
        }
        HAMMOCK => {
            let d = -0.09 * dip;
            vec![(-0.26, d - 0.012), (0.26, d - 0.012), (0.26, d + 0.012), (-0.26, d + 0.012)]
        }
        SADDLE => {
            // Rises at the front and the back, so the rider is held.
            let lip = 0.07 + 0.05 * (1.0 - dip);
            vec![(-0.2, lip), (-0.16, 0.0), (0.16, 0.0), (0.2, lip), (0.2, lip - 0.03), (0.16, -0.03), (-0.16, -0.03), (-0.2, lip - 0.03)]
        }
        BENCH => {
            // A plank with a back board behind it.
            let h = 0.34 + rng_mix * 0.12;
            vec![(-0.22, 0.0), (0.16, 0.0), (0.16, 0.03), (0.2, 0.03), (0.2, h), (0.16, h), (0.16, 0.06), (-0.22, 0.03)]
        }
        FACE => {
            // Two seats facing, with a footboard between them.
            vec![(-0.4, 0.0), (-0.22, 0.0), (-0.22, 0.03), (-0.08, 0.03), (-0.08, -0.14), (0.08, -0.14), (0.08, 0.03), (0.22, 0.03), (0.22, 0.0), (0.4, 0.0), (0.4, -0.04), (-0.4, -0.04)]
        }
        DECK => {
            // A platform with a kerb each way to keep a wheel on.
            let k = 0.1;
            vec![(-0.7, 0.0), (-0.7, k), (-0.64, k), (-0.64, 0.04), (0.64, 0.04), (0.64, k), (0.7, k), (0.7, 0.0), (0.7, -0.05), (-0.7, -0.05)]
        }
        _ => vec![(-0.15, -0.02), (0.15, -0.02), (0.15, 0.02), (-0.15, 0.02)],
    }
}

/// Draws one seat, its drop link and its hangers.
fn draw_seat(m: &mut Model, d: &Dress, h: &Hang, mo: &Motion, f: &Form) {
    let down = p3(0.0, 0.0, -1.0);
    let side = unit(cross(down, h.way));
    let at = add(h.pivot, mul(down, h.rope));
    m.el(Kind::Ornament, "hanger");
    // Where the beam runs higher than the pivot, a rigid link comes down.
    if h.top.z > h.pivot.z + 0.02 {
        m.limb(d.trim, h.top, h.pivot, 0.03, 0.03, 6);
    }
    // The two cords of one hanger, spread so the seat does not twist.
    let cords = if mo.axis == 1 { 1 } else { 2 };
    for c in 0..cords {
        let o = if cords == 1 { 0.0 } else { (c as f64 - 0.5) * mo.spread };
        let top = add(h.pivot, mul(side, o));
        let bot = add(at, mul(side, o * min(1.0, h.wide / max(mo.spread, 1e-6))));
        m.limb(d.tie, top, bot, 0.016, 0.014, 5);
    }
    // The fixing at the top: a plate and a pin, which is where it wears.
    m.limb(d.trim, add(h.pivot, mul(side, -mo.spread * 0.6)), add(h.pivot, mul(side, mo.spread * 0.6)), 0.03, 0.03, 8);
    m.el(Kind::Furniture, "seat");
    let long = h.wide;
    match h.seat {
        NEST | DISC => {
            // A round seat is turned, not swept.
            let r = long * 0.5;
            let deep = if h.seat == NEST { 0.17 } else { 0.035 };
            let z = at.z;
            let prof: Vec<(f64, f64)> = vec![
                (0.0, z - deep * 0.3),
                (r * 0.75, z - deep * 0.35),
                (r, z),
                (r, z + deep),
                (r - 0.05, z + deep),
                (r - 0.05, z + 0.02),
                (0.0, z + 0.02),
            ];
            m.lathe(d.seat, at.x, at.y, &prof, 16, 0.0, TAU, 1);
            if h.seat == NEST {
                let n = 5;
                for i in 0..n {
                    let a = i as f64 / n as f64 * PI;
                    m.limb(d.tie, add(at, p3(r * cos(a), r * sin(a), 0.0)), add(at, p3(-r * cos(a), -r * sin(a), 0.0)), 0.012, 0.012, 3);
                }
            }
        }
        _ => {
            let a = add(at, mul(side, -long * 0.5));
            let b = add(at, mul(side, long * 0.5));
            let pts = vec![a, crate::shell::mix(a, b, 0.5), b];
            let ups = carry(&pts);
            let sp = Spine::new(pts, &|i| ups[i]);
            let mix = f.grow;
            let mat = d.seat;
            let kind = h.seat;
            sweep(m, mat, &sp, &|t| section(kind, t, mix), 1);
        }
    }
}

// ------------------------------------------------------------- the drawing

/// The materials one element is shown in.
pub struct Dress {
    pub frame: Mat,
    pub tie: Mat,
    pub seat: Mat,
    pub trim: Mat,
    pub grey: bool,
}

pub fn dress(finish: usize, st: Stock, rng: &mut Rng) -> Dress {
    let paint = [Mat::Scarlet, Mat::Sunflower, Mat::Azure, Mat::Lime, Mat::Violet, Mat::Tangerine][rng.below(6)];
    match finish {
        1 => Dress { frame: Mat::Concrete, tie: Mat::Concrete, seat: Mat::Concrete, trim: Mat::Concrete, grey: true },
        2 => Dress { frame: paint, tie: Mat::Rope, seat: Mat::Rubber, trim: Mat::Chrome, grey: false },
        _ => Dress { frame: st.mat(false, paint), tie: Mat::Rope, seat: Mat::Rubber, trim: Mat::Chrome, grey: false },
    }
}

/// Draws one member, with the form laws on it: the section turns as it
/// goes, it has as many faces as the faceting asks for, and a second
/// strand wraps it where the weaving does.
fn draw_limb(m: &mut Model, d: &Dress, l: &Limb, f: &Form) {
    let mat = l.stock.mat(d.grey, d.frame);
    if l.stock == Stock::Wire || l.stock == Stock::Rope {
        for i in 1..l.line.len() {
            m.limb(mat, l.line[i - 1], l.line[i], l.rad[i - 1], l.rad[i], 4);
        }
        return;
    }
    let ups = carry(&l.line);
    let rad = l.rad.clone();
    let n = rad.len();
    let sp = Spine::new(l.line.clone(), &|i| ups[i]);
    let sides = if f.facet > 0.74 {
        3
    } else if f.facet > 0.46 {
        4
    } else if f.facet > 0.22 {
        6
    } else {
        10
    };
    let flat = l.stock == Stock::Glulam || l.stock == Stock::Plate;
    let twist = f.twist;
    let get = move |t: f64| -> f64 {
        let x = limit(t, 0.0, 1.0) * (n - 1) as f64;
        let i = min(x.floor(), (n - 2) as f64);
        let s = x - i;
        lerp(rad[i as usize], rad[i as usize + 1], s)
    };
    let mode = if sides > 6 { 1 } else { 0 };
    sweep(m, mat, &sp, &|t| {
        let r = get(t);
        let a0 = twist * t;
        let mut v = Vec::new();
        if flat {
            // A rectangle: six tenths as wide as it is deep, on edge.
            let (a, b) = (r * 0.6, r);
            for q in 0..4 {
                let ang = q as f64 / 4.0 * TAU + PI / 4.0 + a0;
                let (c, s) = (cos(ang), sin(ang));
                let k = root(2.0);
                v.push((a * c * k, b * s * k));
            }
        } else {
            for q in 0..sides {
                let ang = q as f64 / sides as f64 * TAU + a0;
                v.push((r * cos(ang), r * sin(ang)));
            }
        }
        v
    }, mode);
    // The weaving: a thin strand winding round the member.
    if f.weave > 0.5 && l.line.len() > 4 {
        let turns = 2.0 + f.weave * 5.0;
        let mut strand = Vec::new();
        for i in 0..l.line.len() {
            let t = i as f64 / (l.line.len() - 1) as f64;
            let (o, sd, up, _) = sp.frame(t * sp.long());
            let a = t * turns * TAU;
            let r = get(t) + 0.025;
            strand.push(add(o, add(mul(sd, r * cos(a)), mul(up, r * sin(a)))));
        }
        for i in 1..strand.len() {
            m.limb(if d.grey { Mat::Concrete } else { d.trim }, strand[i - 1], strand[i], 0.011, 0.011, 3);
        }
    }
}

/// A footing that holds the leg down. Returns how hard it is worked.
fn footing(m: &mut Model, at: V2, lift: f64) -> f64 {
    // Concrete at 24 kN per m3, with the ground over it taken as nothing.
    let mut side = 0.45;
    let mut work = 9.0;
    let mut i = 0;
    while i < 14 {
        let hold = side * side * 0.7 * 24.0;
        work = lift / max(hold, 1e-6);
        if work <= 1.0 {
            break;
        }
        side += 0.12;
        i += 1;
    }
    m.cube(Mat::Concrete, at.x - side / 2.0, at.y - side / 2.0, -0.7, at.x + side / 2.0, at.y + side / 2.0, 0.02);
    work
}

// ------------------------------------------------------------ the element

/// What two seeds are compared by: the supports, the topology and the
/// outline. Heights are taken in bins across and along, so that two swings
/// of the same silhouette give the same list even in one grey material.
pub fn silhouette(b: &Bones) -> Vec<i64> {
    let mut v: Vec<i64> = vec![b.feet.len() as i64, b.topo as i64, b.limbs.len() as i64];
    let (mut x0, mut x1, mut y0, mut y1) = (1e9, -1e9, 1e9, -1e9);
    for l in b.limbs.iter() {
        for q in l.line.iter() {
            x0 = min(x0, q.x);
            x1 = max(x1, q.x);
            y0 = min(y0, q.y);
            y1 = max(y1, q.y);
        }
    }
    let bins = 16;
    let mut front = vec![0.0; bins];
    let mut side = vec![0.0; bins / 2];
    let mut curve = 0.0;
    for l in b.limbs.iter() {
        for q in l.line.iter() {
            let i = min(((q.x - x0) / max(x1 - x0, 1e-6) * (bins - 1) as f64).floor(), (bins - 1) as f64) as usize;
            front[i] = max(front[i], q.z);
            let j = min(((q.y - y0) / max(y1 - y0, 1e-6) * (bins / 2 - 1) as f64).floor(), (bins / 2 - 1) as f64) as usize;
            side[j] = max(side[j], q.z);
        }
        for i in 2..l.line.len() {
            let a = unit(sub(l.line[i - 1], l.line[i - 2]));
            let c = unit(sub(l.line[i], l.line[i - 1]));
            curve += len(sub(c, a));
        }
    }
    for q in front.iter() {
        v.push((q / 0.25) as i64);
    }
    for q in side.iter() {
        v.push((q / 0.25) as i64);
    }
    v.push((curve / 0.4) as i64);
    v.push(((x1 - x0) / 0.3) as i64);
    v.push(((y1 - y0) / 0.3) as i64);
    v
}

/// Everything one element is, before it is drawn. Made so that the tests
/// can read it without a Model.
pub struct Piece {
    pub mo: Motion,
    pub f: Form,
    pub st: Stock,
    pub sys: usize,
    pub b: Bones,
    pub hangs: Vec<Hang>,
    /// The least clearance through the whole arc, and at the seat's side.
    pub clear: f64,
    pub side: f64,
    pub rise: f64,
    pub grow: f64,
    pub extra: f64,
}

/// Finds a swing: the motion, a structure for it, and the form on it.
///
/// Three things are repaired by rebuilding, not by nudging the drawing.
/// If the hanger line came out below the pivot the body needs, the whole
/// structure is built taller. If the rider would strike the frame through
/// the arc, or sit nearer to a leg than 30 in, it is built wider. A wild
/// shape gets this wrong often, and this is where it is caught.
pub fn piece(pick: &Vec<usize>, rng: &mut Rng) -> Piece {
    let mo = motion(pick[MOTION], rng);
    let f = form(pick[FORM], rng);
    let st = stock_of(pick[STOCKF]);
    let sys = pick[SYSTEM] % SYSTEMS;
    let want = mo.pivot();
    let near = if mo.seat == BUCKET { 20.0 * IN } else { 30.0 * IN };
    let (mut grow, mut rise, mut extra) = (1.0, 1.0, 0.0);
    let mut tries = 0;
    loop {
        let b = bones(sys, &mo, st, &f, grow, rise, rng);
        let mut low = 1e9;
        for q in b.beam.iter() {
            low = min(low, q.z);
        }
        let hangs = hangers(&b, &mo, extra);
        let (mut clear, mut side) = (99.0, 99.0);
        for h in hangs.iter() {
            clear = min(clear, clearance(&b, h, mo.swung));
            side = min(side, side_clear(&b, h));
        }
        tries += 1;
        let tall_enough = low >= want - 0.02;
        if (tall_enough && clear >= 0.42 && side >= near + 0.01) || tries >= 9 {
            return Piece { mo, f, st, sys, b, hangs, clear, side, rise, grow, extra };
        }
        if !tall_enough {
            rise = min(3.2, rise * (want + 0.1) / max(low, 0.4));
        } else if extra < 0.55 {
            extra += 0.28;
        } else {
            grow = grow * 1.15 + 0.12;
        }
    }
}

/// Draws one element on its own safe surface, so that its design can be
/// seen. The same functions make the swings in a whole playground.
pub fn element(m: &mut Model, words: &str, wide: f64, rng: &mut Rng) -> f64 {
    let lock = GRAMMAR.read(words);
    let pick = GRAMMAR.design(&lock, &|p: &Vec<usize>| {
        let mut s = 0.0;
        // A cable cannot hold a bench of ten still, and a nest wants room.
        if p[MOTION] == 3 && (p[SYSTEM] == 9 || p[SYSTEM] == 12) {
            s -= 2.0;
        }
        if p[MOTION] == 4 && p[SYSTEM] != 4 {
            s -= 1.0;
        }
        if p[MOTION] == 11 && p[SYSTEM] == 7 {
            s -= 1.5;
        }
        // Plate is cut, so it suits folds and sharp faces.
        if p[STOCKF] == 3 && p[FORM] == 2 {
            s += 1.0;
        }
        s
    }, rng);
    GRAMMAR.describe(m, &pick);
    let pc = piece(&pick, rng);
    let d = dress(pick[FINISH], pc.st, rng);
    let (depth, rated, soft, surface) = surfacing(pick[UNDER] % 4);
    // The safe surface is sized from where the riders actually go: 6 ft
    // past the furthest reach of any seat, and twice the pivot height,
    // which is what the handbook asks in front of and behind a swing.
    let (_, _, reach) = pc.mo.force();
    let mut far: f64 = 0.0;
    for h in pc.hangs.iter() {
        far = max(far, len(p3(h.pivot.x, h.pivot.y, 0.0)) + reach);
    }
    for at in pc.b.feet.iter() {
        far = max(far, len(p3(at.x, at.y, 0.0)) * 0.6);
    }
    let bed = max(far + ZONE + 0.12, 2.0 * pc.mo.pivot() + 0.12);
    let plot = max(wide, 2.0 * bed + 2.0);
    m.ground(plot * 1.6, if d.grey { Mat::Concrete } else { Mat::Grass });
    m.el(Kind::Terrain, "safe surface");
    m.lathe(if d.grey { Mat::Concrete } else { soft }, 0.0, 0.0, &[(0.0, 0.02), (bed, 0.02), (bed, -depth)], 28, 0.0, TAU, 1);
    m.check("play.soft.depth", depth, if pick[UNDER] % 4 == 2 { 6.0 * IN } else { 9.0 * IN }, false);
    draw(m, &d, &pc);
    checks(m, &pc, rated, bed);
    facts(m, &pc, surface);
    let top = max(pc.b.tall, pc.mo.pivot()) + 0.6;
    m.focus = Some([-bed - 1.0, -bed - 1.0, 0.0, bed + 1.0, bed + 1.0, top]);
    top
}

/// Draws a found element in the frame it is already in.
pub fn draw(m: &mut Model, d: &Dress, pc: &Piece) {
    m.el(Kind::Column, "swing structure");
    for l in pc.b.limbs.iter() {
        draw_limb(m, d, l, &pc.f);
    }
    for h in pc.hangs.iter() {
        draw_seat(m, d, h, &pc.mo, &pc.f);
    }
    m.el(Kind::Footing, "footings");
    let mut work: f64 = 0.0;
    let lift = pc.mo.pull() * pc.mo.seats as f64 / max(pc.b.feet.len() as f64, 1.0) * 1.3;
    for at in pc.b.feet.iter() {
        work = max(work, footing(m, *at, lift));
    }
    m.check("play.swing.foot", work, 1.0, true);
}

/// Every rule this element can be measured against.
pub fn checks(m: &mut Model, pc: &Piece, rated: f64, bed: f64) {
    let mo = &pc.mo;
    // Table 7, dimension D3: the seat at rest above the surface.
    let rest = mo.rest;
    m.check("play.swing.ground", rest, if mo.seat == BUCKET { 24.0 * IN } else { 12.0 * IN }, false);
    // D4: the two cords of one hanger.
    if mo.axis != 1 {
        m.check("play.swing.side", mo.spread, 20.0 * IN, false);
    }
    // D1, measured sideways from the seat to the nearest member.
    m.check("play.swing.frame", min(pc.side, 9.0), if mo.seat == BUCKET { 20.0 * IN } else { 30.0 * IN }, false);
    // D2, from one seat to the next.
    if pc.hangs.len() > 1 {
        let mut gap = 99.0;
        for i in 1..pc.hangs.len() {
            let a = pc.hangs[i - 1].pivot;
            let b = pc.hangs[i].pivot;
            gap = min(gap, len(sub(a, b)) - mo.wide);
        }
        m.check("play.swing.seats", gap, if mo.seat == BUCKET { 20.0 * IN } else { 24.0 * IN }, false);
    }
    // 5.3.8.3.2, which is written for a full bucket only.
    if mo.seat == BUCKET {
        let mut lo: f64 = 99.0;
        let mut hi: f64 = 0.0;
        for h in pc.hangs.iter() {
            lo = min(lo, h.pivot.z);
            hi = max(hi, h.pivot.z);
        }
        m.check("play.swing.pivot", hi, 96.0 * IN, true);
        // Read the other way round, so that one rule holds both ends.
        m.check("play.swing.pivot", 2.0 * 2.438 - lo, 2.0 * 2.438 - 47.0 * IN, true);
    }
    // The fall of a swing is the height of its seat at rest.
    m.check("play.fall", rest / max(rated, 0.3), 1.0, true);
    m.check("play.fall.max", rest, 3.0, true);
    // The structure is sized by the pull of every seat at the bottom.
    m.check("play.swing.pull", pc.b.worst, 1.0, true);
    // Nothing of the structure in the way of a swinging body.
    m.check("play.swing.sweep", min(pc.clear, 9.0), 0.4, false);
    // The use zone, measured on the safe surface that was drawn: 6 ft
    // clear past the furthest the rider reaches, and twice the pivot
    // height in front of and behind a swing that goes to and fro.
    let (_, _, reach) = mo.force();
    let mut far: f64 = 0.0;
    for h in pc.hangs.iter() {
        far = max(far, len(p3(h.pivot.x, h.pivot.y, 0.0)) + reach);
    }
    m.check("play.zone", bed - far, ZONE, false);
    m.check("play.zone.swing", bed / max(mo.pivot(), 0.5), 2.0, false);
}

fn facts(m: &mut Model, pc: &Piece, surface: &'static str) {
    let mo = &pc.mo;
    let (speed, pull, reach) = mo.force();
    m.fact("Motion", mo.name.to_string());
    m.fact("Structure", pc.b.name.to_string());
    m.fact("Supports on the ground", format!("{}", pc.b.feet.len()));
    m.fact("Members", format!("{}", pc.b.limbs.len()));
    m.fact("Seats", format!("{}", pc.hangs.len()));
    m.fact("Pivot above the surface", format!("{:.2} m", mo.pivot()));
    m.fact("Rope", format!("{:.2} m", mo.rope));
    m.fact("Seat at rest", format!("{:.2} m", mo.rest));
    m.fact("Speed at the bottom", format!("{:.1} m a second", speed));
    m.fact("Pull at the bottom", format!("{:.1} times the hanging weight", pull));
    m.fact("Reach", format!("{:.2} m each way", reach));
    m.fact("Clear through the arc", format!("{:.2} m", min(pc.clear, 9.0)));
    m.fact("Clear at the side of a seat", format!("{:.2} m", min(pc.side, 9.0)));
    m.fact("Built taller by", format!("{:.2} times, wider by {:.2}, seats in by {:.2} m", pc.rise, pc.grow, pc.extra));
    m.fact("Worst member worked to", format!("{:.0} percent of its allowable stress", pc.b.worst * 100.0));
    m.fact("Surface", surface.to_string());
    let f = &pc.f;
    m.fact("Form", format!(
        "flow {:.2}, taper {:.2}, twist {:.2}, branch {:.2}, facet {:.2}, weave {:.2}, growth {:.2}",
        f.flow, f.taper, f.twist, f.branch, f.facet, f.weave, f.grow
    ));
}

// --------------------------------------------------------------- the tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cube_root_is_a_cube_root() {
        for x in [0.001, 0.5, 1.0, 8.0, 1000.0, 27.0] {
            let r = cbrt(x);
            assert!(mag(r * r * r - x) < 1e-7, "cbrt({}) gave {}", x, r);
        }
    }

    #[test]
    fn a_member_is_thickest_where_the_bending_is_worst() {
        let f = Form { flow: 0.0, taper: 1.0, twist: 0.0, branch: 0.0, facet: 0.0, weave: 0.0, grow: 0.0, lean: 0.0, seg: 10 };
        let line = line_of(p3(0.0, 0.0, 3.0), p3(3.0, 0.0, 3.0), 10);
        let l = shape(line, Stock::Tube, 1, 4.0, &f);
        let n = l.rad.len();
        // A cantilever is thickest at its root and thinnest at its tip.
        assert!(l.rad[0] > l.rad[n - 1], "root {} tip {}", l.rad[0], l.rad[n - 1]);
        for i in 1..n {
            assert!(l.rad[i] <= l.rad[i - 1] + 1e-9, "the taper turns back at {}", i);
        }
    }

    #[test]
    fn every_structure_carries_every_motion() {
        for sys in 0..SYSTEMS {
            for mot in 0..MOTIONS {
                let mut rng = Rng::new(7 + (sys * 31 + mot) as u64);
                let mut p = vec![0; GRAMMAR.families.len()];
                p[MOTION] = mot;
                p[SYSTEM] = sys;
                p[FORM] = (sys + mot) % 5;
                p[STOCKF] = mot % 4;
                let pc = piece(&p, &mut rng);
                assert!(pc.b.limbs.len() > 0, "system {} has no members", sys);
                assert!(pc.b.feet.len() > 0, "system {} does not reach the ground", sys);
                assert!(pc.hangs.len() == pc.mo.seats, "system {} lost a seat", sys);
                for h in pc.hangs.iter() {
                    assert!(h.rope > 0.4, "system {} motion {} gave a rope of {}", sys, mot, h.rope);
                    // Every seat must reach the pivot height its body needs.
                    assert!(
                        mag(h.pivot.z - pc.mo.pivot()) < 0.03,
                        "system {} motion {} hangs at {} and not {}",
                        sys, mot, h.pivot.z, pc.mo.pivot()
                    );
                }
                assert!(pc.b.worst <= 1.0001, "system {} is overstressed at {}", sys, pc.b.worst);
            }
        }
    }

    #[test]
    fn a_rider_swings_clear_of_the_structure() {
        let mut short = 0;
        for seed in 1..121u64 {
            let mut rng = Rng::new(seed);
            let p = GRAMMAR.from_number(seed.wrapping_mul(2654435761) % GRAMMAR.count() + 1);
            let pc = piece(&p, &mut rng);
            if pc.clear < 0.4 || pc.side < 30.0 * IN {
                short += 1;
            }
        }
        assert!(short == 0, "{} of 120 swings came too near their own frame", short);
    }

    #[test]
    fn no_two_swings_of_a_kind_look_alike() {
        // Two hundred seeds of each motion, compared by their structure
        // and their outline alone, as if both were in one grey material.
        for mot in 0..MOTIONS {
            let mut seen: Vec<Vec<i64>> = Vec::new();
            let mut alike = 0;
            let mut systems: Vec<usize> = Vec::new();
            for seed in 1..201u64 {
                let mut rng = Rng::new(seed * 97 + mot as u64);
                let mut p = GRAMMAR.from_number(seed.wrapping_mul(2654435761) % GRAMMAR.count() + 1);
                p[MOTION] = mot;
                let pc = piece(&p, &mut rng);
                if !systems.contains(&pc.sys) {
                    systems.push(pc.sys);
                }
                let s = silhouette(&pc.b);
                if seen.contains(&s) {
                    alike += 1;
                }
                seen.push(s);
            }
            assert!(alike == 0, "motion {}: {} of 200 seeds drew a swing already drawn", mot, alike);
            assert!(systems.len() >= 12, "motion {} only reached {} of 16 structures", mot, systems.len());
        }
    }

    #[test]
    fn the_same_seed_draws_the_same_swing() {
        for seed in [3u64, 19, 44] {
            let mut a = Rng::new(seed);
            let mut b = Rng::new(seed);
            let p = GRAMMAR.from_number(seed + 1);
            let x = piece(&p, &mut a);
            let y = piece(&p, &mut b);
            assert!(silhouette(&x.b) == silhouette(&y.b), "seed {} drew two different swings", seed);
        }
    }
}
