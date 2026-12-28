//! The idea of a plan, which architects call its parti. A building is a hall
//! with arms. An arm is a ribbon of rooms that may run straight, bend, curve,
//! coil, slip sideways or fall apart into pavilions, and its length follows
//! from the rooms that it holds. An idea is therefore a rule for turning, and
//! any two ideas can be mixed, storey by storey and bend by bend.
//!
//! Three sorts of rule decide what is built. A law throws a plan away. A need
//! is met by the way the plan is drawn. A wish gives a plan points, and the
//! plan with the most points is built.

use crate::grammar::{Grammar, Move};
use crate::layout::{want, Want, Zone, ANY};
use crate::math::*;

const ORDERS: &[Move] = &[
    ("bar", "Long bar", 0), ("slipped", "Two bars that slip past each other", 1), ("ell", "Two wings at a right angle", 0), ("tee", "Three wings", 0),
    ("cross", "Four wings", 1), ("pinwheel", "Pinwheel", 1), ("zee", "Wings that turn opposite ways", 1), ("yoo", "Wings round a garden", 0),
    ("ring", "Ring round a court", 1), ("hook", "Hook", 1), ("crescent", "Crescent", 1), ("ess", "S-curve", 1),
    ("boomerang", "Boomerang", 1), ("zigzag", "Zigzag", 2), ("coil", "Coil", 2), ("wye", "Three wings at open angles", 1),
    ("fan", "Fan", 2), ("splinter", "Splinters", 2), ("comb", "Comb", 1), ("serpent", "Serpent", 2),
    ("switchback", "Switchback", 1), ("arrow", "Arrow", 1), ("whirl", "Whirl of curved wings", 2), ("finger", "One long finger", 0),
];
const MATES: &[Move] = &[
    ("with-bar", "crossed with a bar", 0), ("with-slip", "crossed with slipped bars", 0), ("with-ell", "crossed with a right angle", 0), ("with-tee", "crossed with three wings", 0),
    ("with-cross", "crossed with four wings", 0), ("with-pinwheel", "crossed with a pinwheel", 0), ("with-zee", "crossed with opposite turns", 0), ("with-yoo", "crossed with a garden court", 0),
    ("with-ring", "crossed with a ring", 0), ("with-hook", "crossed with a hook", 0), ("with-crescent", "crossed with a crescent", 0), ("with-ess", "crossed with an S-curve", 0),
    ("with-boomerang", "crossed with a boomerang", 0), ("with-zigzag", "crossed with a zigzag", 1), ("with-coil", "crossed with a coil", 1), ("with-wye", "crossed with open angles", 0),
    ("with-fan", "crossed with a fan", 1), ("with-splinter", "crossed with splinters", 1), ("with-comb", "crossed with a comb", 0), ("with-serpent", "crossed with a serpent", 1),
    ("with-switchback", "crossed with a switchback", 0), ("with-arrow", "crossed with an arrow", 0), ("with-whirl", "crossed with a whirl", 1), ("with-finger", "crossed with a finger", 0),
];
const BLENDS: &[Move] = &[("pure", "The first idea alone", 0), ("touch", "A touch of the second", 0), ("half", "Half of each", 1), ("mostly", "Mostly the second", 0), ("apart", "One idea on each storey", 1)];
const STACKS: &[Move] = &[
    ("one-storey", "All on the ground", 0), ("stacked", "Storey on storey", 0), ("crossed", "Upper wings across the lower", 1), ("turned", "Upper storey turned", 2),
    ("slid", "Upper storey slid along", 1), ("raised", "Lifted on columns", 1), ("upside", "Living room at the top", 0), ("lookout", "A room above the roofs", 1),
    ("three", "Three storeys, each its own way", 2),
];
const EDGES: &[Move] = &[
    ("flush", "Flush sides", 0), ("staggered", "Rooms that step in and out", 1), ("sawtooth", "Bedrooms in a sawtooth", 1), ("pavilions", "Pavilions joined by glass", 1),
    ("telescope", "Wings that narrow", 1), ("slender", "One room deep", 0), ("deep", "Rooms on both sides", 0), ("broad", "Broad wings", 0),
];
const INSIDES: &[Move] = &[
    ("garden-end", "Living room at the end, in the garden", 0), ("hearth-first", "Living room by the hall", 0), ("kitchen-heart", "Kitchen in the middle", 0), ("one-space", "One great room", 0),
    ("split-living", "Two living rooms apart", 0), ("library-way", "Through a library", 0), ("long-table", "Dining room in the bend", 0), ("studio-wing", "A studio of its own", 0),
];
const ROOFS: &[Move] = &[
    ("plane", "Floating plane", 0), ("parapet", "Flat behind a parapet", 0), ("meadow", "Meadow roof", 0), ("shed", "Roof that rises to the garden", 1),
    ("teeth", "Row of north lights", 1), ("butterfly", "Butterfly", 1), ("ridge", "Long ridge", 0), ("wave", "Wave", 2),
    ("barrel", "Barrel vaults", 1), ("canopy", "Deep canopy", 0), ("tents", "A peak over each room", 2), ("crease", "Creased plane", 2),
];
const SKINS: &[Move] = &[
    ("glass-side", "Open to the garden, shut to the street", 0), ("all-glass", "Glass all round", 1), ("ribbon", "Ribbon windows", 0), ("slots", "Tall slots", 0),
    ("frames", "Few and large windows", 0), ("screens", "Screened glass", 1), ("solid", "Heavy walls, deep openings", 0),
];
const WALLS: &[Move] = &[
    ("white", "White render", 0), ("board-concrete", "Bare concrete", 0), ("larch", "Timber boards", 0), ("brickwork", "Brick", 0), ("rubble", "Stone", 0),
    ("black", "Dark metal", 0), ("travertine", "Limestone", 0), ("earth", "Rammed earth", 0), ("rust", "Bronze sheet", 1),
];

pub const ORDER: usize = 0;
pub const MATE: usize = 1;
pub const BLEND: usize = 2;
pub const STACK: usize = 3;
pub const EDGE: usize = 4;
pub const INSIDE: usize = 5;
pub const ROOF: usize = 6;
pub const SKIN: usize = 7;
pub const WALL: usize = 8;

pub const GRAMMAR: Grammar = Grammar {
    id: "modern-villa", name: "Villa from an idea",
    families: &[("Idea", ORDERS), ("Second idea", MATES), ("Mix", BLENDS), ("Storeys", STACKS), ("Edge", EDGES), ("Inside", INSIDES), ("Roof", ROOFS), ("Openings", SKINS), ("Walls", WALLS)],
};

/// What a rule does to a plan.
#[derive(Clone, Copy, PartialEq)]
pub enum Force {
    /// A plan that breaks it is thrown away.
    Law,
    /// The plan is drawn so that it holds.
    Need,
    /// Whether somebody would want it. The plan with the most tests passed
    /// is built, and the building says which ones it failed.
    Test,
    /// It gives points.
    Wish,
}

/// The rules of the plan, in the order in which they are asked.
pub const RULES: &[(&str, Force, f64, &str)] = &[
    ("Two rooms on a storey never share floor", Force::Law, 0.0, "Geometry"),
    ("Every room is reached without crossing a bedroom or a bathroom", Force::Law, 0.0, "IPMC 2024 404.4.2"),
    ("A living room or bedroom has at least 6.5 m2 and 2.134 m each way", Force::Law, 0.0, "IRC R304"),
    ("A living room or bedroom has outside wall enough for its windows", Force::Law, 0.0, "IRC R303.1"),
    ("A window has at least 2.4 m of open air before it", Force::Law, 0.0, "Ours; the inspector asks for 1.5 m"),
    ("The hall has a front door in an outside wall", Force::Law, 0.0, "IBC 2021 1003"),
    ("An upper room stands on rooms, or on columns that reach open ground", Force::Law, 0.0, "NYC Building Code 2022 1609.1.4"),
    ("A car drives from the street straight at the garage, over open ground", Force::Test, 6.0, "Ours: nobody builds a drive that leads nowhere"),
    ("The front door is seen from the street, with nothing before it", Force::Test, 6.0, "Alexander, A Pattern Language, 110"),
    ("No room lies more than 30 m from the hall", Force::Test, 6.0, "Ours: a walk through a house is not a hike"),
    ("Hallways and galleries take at most 30 percent of the floor", Force::Test, 6.0, "Ours"),
    ("A hallway is at least 0.914 m wide", Force::Need, 0.0, "IRC R311.6"),
    ("The stair stands in the same place on every storey", Force::Need, 0.0, "Geometry"),
    ("A bathroom on every storey with bedrooms", Force::Need, 0.0, "IPMC 2024 404.4.3"),
    ("Kitchen, dining room and living room follow one another", Force::Need, 0.0, "Habit"),
    ("The best bedroom ends its wing and has its own bathroom", Force::Need, 0.0, "Habit"),
    ("The living room looks at the garden", Force::Wish, 3.0, "Habit"),
    ("Light from two sides in living rooms", Force::Wish, 2.0, "Alexander, A Pattern Language, 159"),
    ("Little floor is spent on corridors", Force::Wish, 14.0, "Habit"),
    ("The kitchen is within 22 m of the car, for the shopping", Force::Test, 6.0, "Habit"),
    ("The garage door is within 18 m of the front door", Force::Test, 6.0, "Habit"),
    ("The rooms where one sits have ground of their own, or a terrace, to step out to", Force::Test, 6.0, "Alexander, A Pattern Language, 163"),
    ("Upper storeys rest on lower ones", Force::Wish, 3.0, "Habit"),
    ("The wings hold a garden between them", Force::Wish, 3.0, "Alexander, A Pattern Language, 106"),
    ("The plan fits a plot", Force::Wish, 2.0, "Habit"),
];

/// One room: four corners, anticlockwise.
#[derive(Clone, Copy)]
pub struct Cell {
    pub want: Want,
    pub c: [V2; 4],
    pub storey: usize,
    /// The arm it belongs to, or 99 for the hall.
    pub arm: usize,
    /// Way along the arm at its two ends, and across it from 0 to 1.
    pub u: [f64; 2],
    pub v: [f64; 2],
    /// The cell that it belongs to, or `ANY`.
    pub owner: usize,
    /// 1 where the arm turns left inside this room, -1 to the right, else 0.
    pub knee: i8,
}

/// A stretch of wall between two cells, or between a cell and open air.
#[derive(Clone, Copy)]
pub struct Edge {
    pub a: usize,
    /// `ANY` for open air.
    pub b: usize,
    pub p: V2,
    pub q: V2,
    /// Which side of `a` it lies on.
    pub side: usize,
}

#[derive(Clone, Copy)]
pub struct Gate {
    pub edge: usize,
    pub w: f64,
    /// An opening without a leaf.
    pub open: bool,
}

#[derive(Clone)]
pub struct Plan {
    pub cells: Vec<Cell>,
    pub edges: Vec<Edge>,
    pub gates: Vec<Gate>,
    /// Edge with the front door.
    pub entry: usize,
    pub floors: usize,
    /// The stair hall: its corner, the way along x, and its size.
    pub hub: (V2, V2, f64, f64),
    /// Columns under rooms that reach out: storey, place.
    pub posts: Vec<(usize, V2)>,
    pub score: f64,
    pub pick: Vec<usize>,
    /// Plans drawn, and why others were thrown away.
    pub tried: usize,
    pub lost: [usize; 7],
    /// What somebody who lives here would ask, and whether it holds.
    pub tests: Vec<(&'static str, bool)>,
}

pub const FLIGHT: f64 = 0.95;
pub const LAND: f64 = 1.3;

pub fn turn(d: V2, a: f64) -> V2 {
    let (c, s) = (cos(a), sin(a));
    p2(c * d.x - s * d.y, s * d.x + c * d.y)
}
pub fn left(d: V2) -> V2 {
    p2(-d.y, d.x)
}
pub fn step(p: V2, d: V2, k: f64) -> V2 {
    p2(p.x + d.x * k, p.y + d.y * k)
}
pub fn mag(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}
fn tan(a: f64) -> f64 {
    sin(a) / cos(a)
}

pub fn area(c: &[V2; 4]) -> f64 {
    let mut a = 0.0;
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        a += (p.x * q.y - q.x * p.y) / 2.0;
    }
    a
}
pub fn middle(c: &[V2; 4]) -> V2 {
    p2((c[0].x + c[1].x + c[2].x + c[3].x) / 4.0, (c[0].y + c[1].y + c[2].y + c[3].y) / 4.0)
}
/// How far a point lies inside a room, or outside it if below 0.
pub fn within(c: &[V2; 4], p: V2) -> f64 {
    let mut d = 1.0e9;
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let l = max(dist2(a, b), 1e-9);
        d = min(d, ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / l);
    }
    d
}
/// Whether two rooms share floor, by the axes that could part them.
pub fn clash(a: &[V2; 4], b: &[V2; 4], slack: f64) -> bool {
    for (r, s) in [(a, b), (b, a)] {
        for i in 0..4 {
            let (p, q) = (r[i], r[(i + 1) % 4]);
            let l = dist2(p, q);
            if l < 1e-6 {
                continue;
            }
            // The side is a border if all of the other room is past it.
            let mut near = -1.0e9;
            for k in 0..4 {
                near = max(near, ((q.x - p.x) * (s[k].y - p.y) - (q.y - p.y) * (s[k].x - p.x)) / l);
            }
            if near < slack {
                return false;
            }
        }
    }
    true
}

/// A length of an arm: bands of rooms side by side, and the turn after it.
struct Slice {
    long: f64,
    /// Name, reach from and to across the arm, and the band it serves: 0
    /// nobody, 1 the slice before, 2 the slice after.
    bands: Vec<(&'static str, f64, f64, u8)>,
    bend: f64,
    /// What a sharp turn after this slice holds.
    knee: &'static str,
}

/// How an arm turns.
#[derive(Clone, Copy)]
struct Turning {
    port: usize,
    /// Slip along the side of the hall, from -1 to 1.
    slip: f64,
    lead: f64,
    kind: u8,
    much: f64,
}

const fn t(port: usize, slip: f64, lead: f64, kind: u8, much: f64) -> Turning {
    Turning { port, slip, lead, kind, much }
}

const Q: f64 = PI / 2.0;
/// Ways of turning: straight, even curve, one knee, two knees the same way,
/// two knees that undo each other, zigzag, tightening curve, and S-curve.
fn order(i: usize) -> [Turning; 4] {
    match i {
        0 => [t(0, 0.0, 0.0, 0, 0.0), t(2, 0.0, 0.0, 0, 0.0), t(0, 0.0, 0.0, 0, 0.0), t(2, 0.0, 0.0, 0, 0.0)],
        1 => [t(0, 1.0, 0.0, 0, 0.0), t(2, 1.0, 0.0, 0, 0.0), t(1, 0.6, 0.0, 0, 0.0), t(3, 0.6, 0.0, 0, 0.0)],
        2 => [t(0, 0.5, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0), t(2, 0.0, 0.0, 0, 0.0)],
        3 => [t(0, 0.0, 0.0, 0, 0.0), t(2, 0.0, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0), t(3, -0.8, 0.0, 0, 0.0)],
        4 => [t(0, 0.0, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0), t(2, 0.0, 0.0, 0, 0.0), t(3, -0.9, 0.0, 0, 0.0)],
        5 => [t(0, 1.0, 0.0, 0, 0.0), t(1, 1.0, 0.0, 0, 0.0), t(2, 1.0, 0.0, 0, 0.0), t(3, 1.0, 0.0, 0, 0.0)],
        6 => [t(0, 0.3, 0.0, 2, Q), t(2, 0.3, 0.0, 2, Q), t(1, 0.0, 0.0, 0, 0.0), t(3, 0.8, 0.0, 0, 0.0)],
        7 => [t(0, 0.0, 0.0, 2, Q), t(2, 0.0, 0.0, 2, -Q), t(0, 0.0, 0.0, 2, Q), t(2, 0.0, 0.0, 2, -Q)],
        8 => [t(0, 0.0, 0.0, 3, Q), t(2, 0.0, 0.0, 2, -Q), t(1, 0.0, 0.0, 0, 0.0), t(2, 0.0, 0.0, 2, -Q)],
        9 => [t(0, 0.0, 0.0, 3, Q), t(3, 0.7, 0.0, 0, 0.0), t(2, 0.0, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0)],
        10 => [t(0, 0.0, 0.0, 1, 1.3), t(2, 0.0, 0.0, 1, -1.3), t(3, 0.8, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0)],
        11 => [t(0, 0.0, 0.0, 1, 1.2), t(2, 0.0, 0.0, 1, 1.2), t(1, 0.0, 0.0, 1, 0.8), t(3, 0.8, 0.0, 1, 0.8)],
        12 => [t(0, 0.0, 0.55, 0, 0.0), t(2, 0.0, -0.55, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0), t(3, 0.8, 0.0, 0, 0.0)],
        13 => [t(0, 0.0, 0.0, 5, 0.95), t(2, 0.0, 0.0, 5, -0.95), t(1, 0.0, 0.0, 5, 0.8), t(3, 0.8, 0.0, 5, 0.8)],
        14 => [t(0, 0.0, 0.0, 6, 3.6), t(2, 0.0, 0.0, 1, 0.7), t(3, 0.7, 0.0, 0, 0.0), t(1, 0.0, 0.0, 1, 0.7)],
        15 => [t(0, 0.0, 0.52, 0, 0.0), t(2, 0.0, -0.52, 0, 0.0), t(3, 0.8, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0)],
        16 => [t(0, 0.0, 0.7, 0, 0.0), t(2, 0.0, -0.7, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0), t(0, 0.0, -0.5, 0, 0.0)],
        17 => [t(0, 0.4, 0.6, 5, 0.5), t(2, 0.4, 0.7, 2, 0.6), t(1, -0.4, -0.5, 2, 0.8), t(3, 0.7, 0.5, 2, -0.6)],
        18 => [t(0, 0.0, 0.0, 2, Q), t(2, 0.0, 0.0, 2, -Q), t(1, 0.0, 0.0, 0, 0.0), t(3, 0.8, 0.0, 0, 0.0)],
        19 => [t(0, 0.0, 0.0, 7, 2.2), t(2, 0.0, 0.0, 7, 2.0), t(1, 0.0, 0.0, 7, 1.4), t(3, 0.8, 0.0, 0, 0.0)],
        20 => [t(0, 0.0, 0.0, 4, Q), t(2, 0.0, 0.0, 4, Q), t(1, 0.0, 0.0, 4, Q), t(3, 0.8, 0.0, 0, 0.0)],
        21 => [t(0, 0.0, 1.0, 0, 0.0), t(2, 0.0, -1.0, 0, 0.0), t(3, 0.7, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0)],
        22 => [t(0, 0.6, 0.0, 1, 1.1), t(1, 0.6, 0.0, 1, 1.1), t(2, 0.6, 0.0, 1, 1.1), t(3, 0.9, 0.0, 1, 1.1)],
        _ => [t(0, 0.0, 0.0, 0, 0.0), t(0, 0.0, 0.0, 0, 0.0), t(3, 0.8, 0.0, 0, 0.0), t(1, 0.0, 0.0, 0, 0.0)],
    }
}

/// How many arms an idea has: programs beyond these join an arm.
fn arms_of(i: usize) -> usize {
    match i {
        0 | 1 | 2 | 7 | 8 | 10 | 11 | 12 | 13 | 19 | 20 | 21 => 2,
        23 => 1,
        4 | 5 | 16 | 17 | 22 => 4,
        _ => 3,
    }
}

/// The turn after slice `k` of `n`.
fn swing(w: &Turning, k: usize, n: usize) -> f64 {
    if n < 2 || k + 1 >= n {
        return 0.0;
    }
    let (m, i) = ((n - 1) as f64, k as f64);
    match w.kind {
        1 => w.much / m,
        2 => if k == (n - 1) / 2 { w.much } else { 0.0 },
        3 => if k == (n - 1) / 3 || k == (n - 1) * 2 / 3 && n > 3 { w.much } else { 0.0 },
        4 => if k == (n - 1) / 3 { w.much } else if k == (n - 1) * 2 / 3 && n > 3 { -w.much } else { 0.0 },
        5 => if k % 2 == 0 { w.much } else { -w.much },
        6 => w.much * 2.0 * (i + 1.0) / (m * (m + 1.0)),
        7 => if i < m / 2.0 { w.much / m } else { -w.much / m },
        _ => 0.0,
    }
}

/// A sharper turn than this gets a room of its own.
const KNEE: f64 = 0.44;

fn slice(name: &'static str, long: f64, half: f64) -> Slice {
    Slice { long, bands: vec![(name, -half, half, 0)], bend: 0.0, knee: "" }
}

/// Bedrooms along a corridor, the best one at the end.
fn sleeping(beds: usize, best: bool, deep: f64, hand: f64, both: bool, more: &Vec<&'static str>, size: f64, rng: &mut Rng) -> (Vec<Slice>, f64) {
    let hall = 1.36;
    let mut out: Vec<Slice> = Vec::new();
    let half = if both { hall / 2.0 + deep } else { (hall + deep) / 2.0 };
    // Across the arm: the corridor, then the rooms, on the side of `hand`.
    let at = |a: f64, b: f64| -> (f64, f64) {
        let (p, q) = (-half + a, -half + b);
        if hand > 0.0 { (p, q) } else { (-q, -p) }
    };
    let mut items: Vec<&'static str> = Vec::new();
    let plain = if best { beds - 1 } else { beds };
    for i in 0..plain {
        items.push(if i % 3 == 2 { "single bedroom" } else { "bedroom" });
        if i % 2 == 0 {
            items.push("+bath");
        }
    }
    if plain == 0 {
        items.push("+wash");
    }
    for n in more.iter() {
        items.push(*n);
    }
    let long = |n: &str, rng: &mut Rng| -> f64 {
        if n == "+bath" || n == "+wash" { rng.range(1.95, 2.4) } else { max(2.75, want(n).area * size * rng.range(0.92, 1.12) / deep) }
    };
    let put = |bands: &mut Vec<(&'static str, f64, f64, u8)>, n: &'static str, a: f64, b: f64, far: bool| {
        // Wet rooms stand behind one another: the shared one by the corridor.
        if n == "+bath" || n == "+wash" {
            let c = if far { b - (b - a) * 0.5 } else { a + (b - a) * 0.5 };
            let (near, back) = if far { ((c, b), (a, c)) } else { ((a, c), (c, b)) };
            let (p, q) = at(near.0, near.1);
            bands.push(("bathroom", p, q, 0));
            let (p, q) = at(back.0, back.1);
            bands.push((if n == "+bath" { "en suite" } else { "utility room" }, p, q, if n == "+bath" { 1 } else { 9 }));
        } else {
            let (p, q) = at(a, b);
            bands.push((n, p, q, 0));
        }
    };
    let mut i = 0;
    while i < items.len() {
        let mut bands = Vec::new();
        let mut l = long(items[i], rng);
        if both {
            let mate = if i + 1 < items.len() { items[i + 1] } else { "store" };
            let (a, b) = (items[i], mate);
            // Two rooms face each other; baths pair with a store.
            let (a, b, used) = if a == "+bath" { (a, if b == "+bath" { b } else { "store" }, if b == "+bath" { 2 } else { 1 }) } else if b == "+bath" { (a, if i + 2 < items.len() && items[i + 2] != "+bath" { items[i + 2] } else { "study" }, 1) } else { (a, b, 2) };
            if used == 1 && i + 2 < items.len() && b == items[i + 2] && b != "+bath" && b != "store" {
                items.remove(i + 2);
            }
            l = max(l, if b == "store" || b == "+bath" { 0.0 } else { 2.75 });
            put(&mut bands, a, 0.0, deep, true);
            let (p, q) = at(deep, deep + hall);
            bands.push(("corridor", p, q, 0));
            put(&mut bands, b, deep + hall, 2.0 * deep + hall, false);
            i += used;
        } else {
            let (p, q) = at(0.0, hall);
            bands.push(("corridor", p, q, 0));
            put(&mut bands, items[i], hall, hall + deep, false);
            i += 1;
        }
        out.push(Slice { long: l, bands, bend: 0.0, knee: "family room" });
    }
    if best {
        // Wardrobe and bath of the best bedroom, then the bedroom across the
        // whole wing.
        let mut bands = Vec::new();
        let low = if both { deep } else { 0.0 };
        if both {
            let (p, q) = at(0.0, deep);
            bands.push(("study", p, q, 0));
        }
        let (p, q) = at(low, low + hall);
        bands.push(("corridor", p, q, 0));
        let (p, q) = at(low + hall, low + hall + deep * 0.46);
        bands.push(("wardrobe", p, q, 2));
        let (p, q) = at(low + hall + deep * 0.46, low + hall + deep);
        bands.push(("en suite", p, q, 2));
        out.push(Slice { long: if both { max(2.9, rng.range(2.3, 3.0)) } else { rng.range(2.2, 2.9) }, bands, bend: 0.0, knee: "family room" });
        out.push(slice("main bedroom", max(3.5, want("main bedroom").area * size * rng.range(1.0, 1.35) / (2.0 * half)), half));
    }
    // An own bath belongs to the bedroom before it, if there is one there.
    (out, half)
}

struct Wing {
    slices: Vec<Slice>,
    half: f64,
    way: Turning,
    /// Across the arm, the middle of what has to meet the hall.
    door: f64,
}

/// Walks along an arm and lays down its rooms.
fn lay(cells: &mut Vec<Cell>, w: &Wing, storey: usize, arm: usize, at: V2, dir: V2, first: usize) {
    let (mut p, mut d) = (at, dir);
    let mut n = left(d);
    let mut run = 0.0;
    let add_ = |cells: &mut Vec<Cell>, name: &'static str, c: [V2; 4], u: [f64; 2], v: [f64; 2]| -> usize {
        cells.push(Cell { want: want(name), c, storey, arm, u, v, owner: ANY, knee: 0 });
        cells.len() - 1
    };
    let knee = |cells: &mut Vec<Cell>, name: &'static str, p: &mut V2, d: &mut V2, bend: f64, half: f64, run: &mut f64| {
        let (n0, n1) = (left(*d), left(turn(*d, bend)));
        let k = 2.0 * half / cos(bend / 2.0);
        let mid = turn(n0, bend / 2.0);
        let wide = 2.0 * half * tan(mag(bend) / 2.0);
        let name = if wide < 2.4 || half < 1.3 { "gallery" } else { name };
        let u = [*run, *run + wide];
        if bend > 0.0 {
            let i = step(*p, n0, half);
            let c = [step(*p, n0, -half), step(i, mid, -k), step(i, n1, -2.0 * half), i];
            let id = add_(cells, name, c, u, [0.0, 1.0]);
            cells[id].knee = 1;
            *p = step(i, n1, -half);
        } else {
            let i = step(*p, n0, -half);
            let c = [i, step(i, n1, 2.0 * half), step(i, mid, k), step(*p, n0, half)];
            let id = add_(cells, name, c, u, [0.0, 1.0]);
            cells[id].knee = -1;
            *p = step(i, n1, half);
        }
        *d = turn(*d, bend);
        *run += wide;
    };
    if mag(w.way.lead) > 0.05 {
        let name = if w.slices.is_empty() { "gallery" } else { w.slices[0].knee };
        knee(cells, if name.is_empty() { "library" } else { name }, &mut p, &mut d, w.way.lead, w.half, &mut run);
        n = left(d);
    }
    let mut owed: Vec<(usize, u8)> = Vec::new();
    let mut before = ANY;
    for s in w.slices.iter() {
        let e = step(p, d, s.long);
        let soft = mag(s.bend) > 1e-6 && mag(s.bend) <= KNEE;
        let n1 = if soft { turn(left(d), s.bend / 2.0) } else { left(d) };
        let k1 = if soft { 1.0 / cos(s.bend / 2.0) } else { 1.0 };
        let n1 = p2(n1.x * k1, n1.y * k1);
        let mut bed = ANY;
        let from = cells.len();
        for (name, a, b, serves) in s.bands.iter() {
            let c = [step(p, n, *a), step(e, n1, *a), step(e, n1, *b), step(p, n, *b)];
            let v = [(a + w.half) / (2.0 * w.half), (b + w.half) / (2.0 * w.half)];
            let id = add_(cells, name, c, [run, run + s.long], v);
            if *serves == 1 {
                cells[id].owner = before;
            } else if *serves == 2 {
                owed.push((id, 2));
            } else if *serves == 9 {
                // Behind the bathroom: it opens from there or from a side.
                cells[id].owner = ANY;
            }
            if name.contains("bedroom") {
                bed = id;
            }
        }
        if s.bands.len() == 1 {
            for (id, _) in owed.iter() {
                if *id < from {
                    cells[*id].owner = from;
                }
            }
            owed.clear();
        }
        if bed != ANY {
            before = bed;
        }
        run += s.long;
        p = e;
        n = n1;
        if mag(s.bend) > KNEE {
            knee(cells, if s.knee.is_empty() { "gallery" } else { s.knee }, &mut p, &mut d, s.bend, w.half, &mut run);
            n = left(d);
            before = ANY;
        } else if soft {
            d = turn(d, s.bend);
        }
    }
    let _ = first;
}

/// The stretch of a side of one room that lies against another.
fn touch(p: V2, q: V2, c: &[V2; 4]) -> Option<(f64, f64)> {
    let l = dist2(p, q);
    if l < 1e-6 {
        return None;
    }
    let d = p2((q.x - p.x) / l, (q.y - p.y) / l);
    let mut out: Option<(f64, f64)> = None;
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let off = |r: V2| (r.y - p.y) * d.x - (r.x - p.x) * d.y;
        if mag(off(a)) > 0.012 || mag(off(b)) > 0.012 {
            continue;
        }
        let (u, v) = ((a.x - p.x) * d.x + (a.y - p.y) * d.y, (b.x - p.x) * d.x + (b.y - p.y) * d.y);
        // Neighbours run along the wall in opposite directions.
        let (lo, hi) = (max(0.0, v), min(l, u));
        if hi - lo > 0.04 {
            out = Some((lo, hi));
        }
    }
    out
}

/// All the walls of a plan, inside and outside.
pub fn walls(cells: &Vec<Cell>) -> Vec<Edge> {
    let mut out = Vec::new();
    for i in 0..cells.len() {
        for side in 0..4 {
            let (p, q) = (cells[i].c[side], cells[i].c[(side + 1) % 4]);
            let l = dist2(p, q);
            if l < 0.02 {
                continue;
            }
            let d = p2((q.x - p.x) / l, (q.y - p.y) / l);
            let mut free = vec![(0.0, l)];
            for j in 0..cells.len() {
                if j == i || cells[j].storey != cells[i].storey {
                    continue;
                }
                if let Some((a, b)) = touch(p, q, &cells[j].c) {
                    if i < j {
                        out.push(Edge { a: i, b: j, p: step(p, d, a), q: step(p, d, b), side });
                    }
                    let mut next = Vec::new();
                    for (s, e) in free.iter() {
                        if a > *s + 0.04 {
                            next.push((*s, min(a, *e)));
                        }
                        if b < *e - 0.04 {
                            next.push((max(b, *s), *e));
                        }
                        if a >= *e || b <= *s {
                            // Not touched: it was pushed above, whole.
                        }
                    }
                    free = next;
                    free.retain(|f| f.1 - f.0 > 0.04);
                }
            }
            for (s, e) in free.iter() {
                out.push(Edge { a: i, b: ANY, p: step(p, d, *s), q: step(p, d, *e), side });
            }
        }
    }
    out
}

fn through(z: Zone) -> bool {
    z == Zone::Pass || z == Zone::Public
}

/// Hangs the doors. Bedrooms and bathrooms get one, and nobody has to walk
/// through them. Gives nothing if some room cannot be reached.
fn doors(cells: &mut [Cell], edges: &Vec<Edge>) -> Option<Vec<Gate>> {
    let mut out: Vec<Gate> = Vec::new();
    let mut reached: Vec<bool> = cells.iter().map(|_| false).collect();
    for i in 0..cells.len() {
        reached[i] = cells[i].arm == 99;
    }
    // Rooms that one walks through, outwards from the hall.
    let mut moved = true;
    while moved {
        moved = false;
        for (k, e) in edges.iter().enumerate() {
            if e.b == ANY || reached[e.a] == reached[e.b] {
                continue;
            }
            let (a, b) = (cells[e.a].want, cells[e.b].want);
            let l = dist2(e.p, e.q);
            if through(a.zone) && through(b.zone) && l > 1.15 {
                let public = a.zone == Zone::Public && b.zone == Zone::Public;
                out.push(Gate { edge: k, w: min(l - 0.24, if public { 4.2 } else { 1.8 }), open: true });
                reached[e.a] = true;
                reached[e.b] = true;
                moved = true;
            }
        }
    }
    for (k, e) in edges.iter().enumerate() {
        // Rooms that lie in a ring are joined all the way round.
        if e.b != ANY && through(cells[e.a].want.zone) && through(cells[e.b].want.zone) && dist2(e.p, e.q) > 1.15 && !out.iter().any(|g| g.edge == k) {
            out.push(Gate { edge: k, w: min(dist2(e.p, e.q) - 0.24, 1.8), open: true });
        }
    }
    for round in 0..4 {
        for i in 0..cells.len() {
            if reached[i] || through(cells[i].want.zone) {
                continue;
            }
            let mut best = (0.0, ANY);
            for (k, e) in edges.iter().enumerate() {
                if e.b == ANY || (e.a != i && e.b != i) || dist2(e.p, e.q) < 1.16 {
                    continue;
                }
                let o = if e.a == i { e.b } else { e.a };
                if !reached[o] {
                    continue;
                }
                let z = cells[o].want.zone;
                let own = cells[i].owner;
                let s = if own != ANY {
                    if o == own { 10.0 } else { 0.0 }
                } else if z == Zone::Pass {
                    5.0
                } else if z == Zone::Public {
                    3.0
                } else if z == Zone::Service && cells[i].want.zone == Zone::Service {
                    4.0
                } else {
                    0.0
                };
                // A lost own bath opens from the bedroom that it touches.
                let s = if s == 0.0 && round > 1 && cells[i].want.name == "en suite" && z == Zone::Private && cells[o].want.name.contains("bedroom") { 2.0 } else { s };
                if s > 0.0 && s + min(dist2(e.p, e.q), 2.0) * 0.1 > best.0 {
                    best = (s + min(dist2(e.p, e.q), 2.0) * 0.1, k);
                }
            }
            if best.1 != ANY {
                // Record the bedroom served by the selected door, which can
                // differ from the intended owner after a wing bends.
                if cells[i].want.name == "en suite" {
                    let e = &edges[best.1];
                    let other = if e.a == i { e.b } else { e.a };
                    if cells[other].want.zone == Zone::Private && cells[other].want.name.contains("bedroom") {
                        cells[i].owner = other;
                    }
                }
                reached[i] = true;
                out.push(Gate { edge: best.1, w: if cells[i].want.zone == Zone::Private { 1.0 } else { 0.95 }, open: false });
            }
        }
    }
    if reached.iter().all(|r| *r) { Some(out) } else { None }
}

/// The rooms of each wing and storey, from the sizes that were asked for.
struct Program {
    beds: usize,
    size: f64,
}

/// Rooms to live in, one after another from the hall outwards.
fn living(inside: usize, great: f64, half: f64, rng: &mut Rng) -> Vec<Slice> {
    let list: &[(&'static str, f64)] = match inside {
        0 => &[("kitchen", 17.0), ("dining room", 17.0), ("living room", 34.0)],
        1 => &[("living room", 34.0), ("dining room", 17.0), ("kitchen", 18.0)],
        2 => &[("dining room", 17.0), ("kitchen", 20.0), ("living room", 36.0)],
        3 => &[("kitchen diner", 28.0), ("great room", 48.0)],
        4 => &[("living room", 26.0), ("kitchen diner", 28.0), ("family room", 24.0)],
        5 => &[("library", 17.0), ("living room", 32.0), ("dining room", 17.0), ("kitchen", 17.0)],
        6 => &[("kitchen", 18.0), ("dining room", 20.0), ("living room", 34.0)],
        _ => &[("kitchen", 17.0), ("dining room", 17.0), ("living room", 32.0)],
    };
    let mut out = Vec::new();
    for (n, a) in list.iter() {
        let l = max(want(n).narrow + 0.2, a * great * rng.range(0.88, 1.15) / (2.0 * half));
        let mut s = slice(n, l, half);
        s.knee = if inside == 6 { "dining room" } else if inside == 5 { "library" } else { ["library", "music room", "family room"][rng.below(3)] };
        out.push(s);
    }
    out
}

fn draw(pick: &Vec<usize>, ask: &Program, high: f64, calm: f64, rng: &mut Rng, lost: &mut [usize; 7]) -> Option<Plan> {
    let (a, b, stack, edge, inside) = (pick[ORDER], pick[MATE], pick[STACK], pick[EDGE], pick[INSIDE]);
    let floors = match stack { 0 => 1, 7 | 8 => 3, _ => 2 };
    let run = (crate::rules::risers(high, 0.19).0 - 1) as f64 * 0.255;
    // The hall, with the stair free in the middle so that every side opens.
    let (hw, hd) = if floors > 1 { (FLIGHT + 2.0 * rng.range(1.34, 1.9), run + 2.0 * LAND + rng.range(0.0, 0.8)) } else { (rng.range(2.6, 5.2), rng.range(3.4, 7.0)) };
    let size = ask.size;
    let mut cells: Vec<Cell> = Vec::new();
    let mix = [0.0, 0.25, 0.5, 0.78, 0.0][pick[BLEND]];
    let hand0 = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let shut = rng.range(0.85, 1.12);
    let mut arm = 0;
    let mut placed: Vec<[usize; 2]> = Vec::new();
    for f in 0..floors {
        let corner = p2(0.0, 0.0);
        let box_ = [corner, p2(hw, 0.0), p2(hw, hd), p2(0.0, hd)];
        let name = if f == 0 { "hall" } else { "landing" };
        cells.push(Cell { want: want(name), c: box_, storey: f, arm: 99, u: [0.0, hw], v: [0.0, 1.0], owner: ANY, knee: 0 });
        // Which wings this storey has: 0 living, 1 best bedrooms, 2 others,
        // 3 service, 4 studio.
        let few = ask.beds < 4;
        let mut groups: Vec<u8> = match (stack, f) {
            (0, _) => if few { vec![0, 1, 3] } else { vec![0, 1, 2, 3] },
            (5, 0) => vec![3],
            (5, _) => if few { vec![0, 1] } else { vec![0, 1, 2] },
            (6, 0) => if few { vec![1, 3] } else { vec![1, 2, 3] },
            (6, _) => vec![0],
            (7, 0) | (8, 0) => vec![0, 3],
            (7, 1) => if few { vec![1] } else { vec![1, 2] },
            (7, _) => vec![4],
            (8, 1) => if few { vec![4] } else { vec![2, 4] },
            (8, _) => vec![1],
            (_, 0) => vec![0, 3],
            _ => if few { vec![1] } else { vec![1, 2] },
        };
        if inside == 7 && f == 0 && stack != 7 && stack != 8 && stack != 5 {
            groups.push(4);
        }
        // The storey follows its own idea, or a mixture of both.
        let (one, two, part) = if pick[BLEND] == 4 { if f % 2 == 0 { (a, a, 0.0) } else { (b, b, 0.0) } } else if stack == 8 && f == 1 { (b, a, mix) } else { (a, b, mix) };
        let (oa, ob) = (order(one), order(two));
        let most = max(arms_of(one) as f64, if part > 0.4 { arms_of(two) as f64 } else { 0.0 }) as usize;
        let shift = match stack { 2 => f, 7 => f, _ => 0 };
        let start = if f == 0 { 0 } else { rng.below(2) };
        let mut wings: Vec<Wing> = Vec::new();
        for (g, what) in groups.iter().enumerate() {
            let deep = rng.range(3.75, 4.5) * if edge == 7 { 1.1 } else { 1.0 };
            let half = match edge { 5 => rng.range(2.2, 2.6), 7 => rng.range(3.3, 3.75), _ => rng.range(2.5, 3.3) };
            let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let (mut slices, half, door) = match what {
                0 => (living(inside, size, half, rng), half, 0.0),
                1 | 2 => {
                    let n = if *what == 1 { if few { ask.beds } else { ask.beds / 2 } } else { ask.beds - ask.beds / 2 };
                    let more: Vec<&'static str> = if *what == 2 && rng.chance(0.4) { vec!["playroom"] } else if rng.chance(0.4) { vec!["study"] } else { Vec::new() };
                    let both = edge == 6 && n > 2;
                    let (s, h) = sleeping(n, *what == 1, deep, hand, both, &more, 0.85 + 0.15 * size, rng);
                    let door = if both { 0.0 } else { hand * (-h + 0.68) };
                    (s, h, door)
                }
                3 => {
                    let half = max(half, 2.6);
                    let mut s = vec![slice("utility room", max(1.9, 7.5 / (2.0 * half)), half)];
                    if rng.chance(0.4) {
                        s.push(slice(["store", "laundry", "wine cellar"][rng.below(3)], max(2.0, 8.0 / (2.0 * half)), half));
                    }
                    s.push(slice("garage", max(5.7, rng.range(33.0, 38.0) / (2.0 * half)), half));
                    (s, half, 0.0)
                }
                _ => {
                    let mut s = vec![slice(if f == 0 { "library" } else { "gallery" }, max(3.0, 13.0 / (2.0 * half)), half)];
                    s.push(slice(["studio", "gym", "music room"][rng.below(3)], max(3.4, 26.0 * size / (2.0 * half)), half));
                    (s, half, 0.0)
                }
            };
            // Service rooms and further bedrooms join an arm if the idea has
            // fewer arms than the house has wings.
            if g >= most && !wings.is_empty() && *what == 3 {
                let to = &mut wings[0];
                let ends = to.slices.last().map_or(false, |s| s.bands[0].0.contains("kitchen") || s.bands[0].0.contains("dining"));
                if ends && groups[0] == 0 {
                    for mut s in slices.drain(..) {
                        s.bands[0].1 = -to.half;
                        s.bands[0].2 = to.half;
                        to.slices.push(s);
                    }
                    continue;
                }
            }
            let k = (g + start) % 4;
            let (p, q) = (oa[k], ob[k]);
            let mut w = Turning { port: (if part > 0.6 { q.port } else { p.port } + shift) % 4, slip: lerp(p.slip, q.slip, part), lead: lerp(p.lead, q.lead, part), kind: p.kind, much: p.much };
            if stack == 3 && f > 0 {
                w.lead += hand0 * rng.range(0.46, 0.8);
            }
            if stack == 4 && f > 0 {
                w.slip = -w.slip - 0.8 * hand0;
            }
            w.lead *= calm;
            if mag(w.lead) < KNEE {
                w.lead = 0.0;
            } else if *what == 3 {
                w.lead = 0.0;
            }
            // Rooms, then the ways between them.
            let n = slices.len();
            for i in 0..n {
                let mut turn_ = lerp(swing(&p, i, n), swing(&q, i, n), part) * calm;
                if mag(mag(turn_) - Q) > 0.02 {
                    turn_ *= shut;
                }
                let head = i + 1 < n && slices[i + 1].bands.len() > 1 && slices[i].bands.len() > 1 || i + 1 < n && slices[i].bands.len() == 1 && slices[i + 1].bands.len() == 1;
                // Nothing may part a best bedroom from its bath, and a garage
                // needs no bend.
                let bound = !head || *what == 3;
                slices[i].bend = if bound || mag(turn_) < 0.03 { 0.0 } else { limit(turn_, -1.75, 1.75) };
            }
            for i in 0..n {
                let mut lose = 0.0;
                if mag(slices[i].bend) <= KNEE {
                    lose += half * tan(mag(slices[i].bend) / 2.0);
                }
                if i > 0 && mag(slices[i - 1].bend) <= KNEE {
                    lose += half * tan(mag(slices[i - 1].bend) / 2.0);
                }
                slices[i].long += lose * 0.9;
            }
            // The edge of the arm.
            for i in 0..n {
                let (before, after) = (if i > 0 { slices[i - 1].bend } else { w.lead }, slices[i].bend);
                let loose = before == 0.0 && after == 0.0;
                if slices[i].bands.len() == 1 && loose && i > 0 && *what != 3 && slices[i].bands[0].0 != "main bedroom" {
                    if edge == 1 {
                        let k = rng.range(-1.0, 1.0) * half * 0.55;
                        slices[i].bands[0].1 += k;
                        slices[i].bands[0].2 += k;
                    } else if edge == 4 {
                        let k = 1.0 - 0.13 * i as f64;
                        slices[i].bands[0].1 *= k;
                        slices[i].bands[0].2 *= k;
                        slices[i].long /= k;
                    }
                }
                if edge == 2 && loose && slices[i].bands.len() == 2 {
                    // The room reaches out past the corridor side.
                    let b = &mut slices[i].bands[1];
                    let k = if i % 2 == 0 { rng.range(0.5, 1.3) } else { 0.0 };
                    if hand > 0.0 { b.2 += k } else { b.1 -= k }
                }
            }
            if edge == 3 && *what != 3 {
                // Short glass galleries between the rooms.
                let mut next: Vec<Slice> = Vec::new();
                let many = slices.len();
                for (i, mut s) in slices.drain(..).enumerate() {
                    let bend = s.bend;
                    let part = s.bands.len() == 1 && i + 1 < many && i % 2 == 0 || mag(bend) > 0.0 && s.bands.len() == 1;
                    if !part {
                        next.push(s);
                        continue;
                    }
                    s.bend = 0.0;
                    next.push(s);
                    let mut g = slice("gallery", rng.range(1.9, 3.2), 0.95);
                    g.bend = if mag(bend) > KNEE { limit(bend, -KNEE, KNEE) } else { bend };
                    next.push(g);
                    if mag(bend) > 0.0 {
                        let mut g = slice("gallery", rng.range(1.9, 2.8), 0.95);
                        let rest = bend - limit(bend, -KNEE, KNEE);
                        if mag(rest) > 0.01 {
                            g.bend = limit(rest, -KNEE, KNEE);
                            next.push(g);
                            g = slice("gallery", rng.range(1.9, 2.6), 0.95);
                            let last = rest - limit(rest, -KNEE, KNEE);
                            if mag(last) > 0.01 {
                                g.bend = limit(last, -KNEE, KNEE);
                                next.push(g);
                                g = slice("gallery", 2.0, 0.95);
                            }
                        }
                        next.push(g);
                    }
                }
                slices = next;
            }
            let door = if slices.is_empty() { 0.0 } else { door };
            // Two wings never leave the hall by the same side.
            for _ in 0..4 {
                if wings.iter().any(|o| o.way.port == w.port) {
                    w.port = (w.port + 1) % 4;
                }
            }
            wings.push(Wing { slices, half, way: w, door });
        }
        for w in wings.iter() {
            let (o, d, long) = match w.way.port {
                0 => (p2(hw, hd / 2.0), p2(1.0, 0.0), hd),
                1 => (p2(hw / 2.0, hd), p2(0.0, 1.0), hw),
                2 => (p2(0.0, hd / 2.0), p2(-1.0, 0.0), hd),
                _ => (p2(hw / 2.0, 0.0), p2(0.0, -1.0), hw),
            };
            // The part that meets the hall stays within its side.
            let need = if w.door == 0.0 { 0.9 } else { 0.72 };
            let most = max(0.0, long / 2.0 - need);
            let slip = limit(w.way.slip + rng.range(-0.25, 0.25), -1.0, 1.0);
            let off = if w.door == 0.0 {
                let room = w.half + long / 2.0 - 1.7;
                limit(slip * mag(long / 2.0 - w.half), -room, room)
            } else {
                slip * most - w.door
            };
            let first = cells.len();
            lay(&mut cells, w, f, arm, step(o, left(d), off), d, first);
            placed.push([first, cells.len()]);
            arm += 1;
        }
        // An arm that comes round closes the ring.
        if one == 8 || two == 8 && part > 0.4 || one == 9 {
            for k in placed.iter() {
                if k[1] <= k[0] || cells[k[1] - 1].storey != f {
                    continue;
                }
                close(&mut cells, k[1] - 1);
            }
        }
    }
    // Laws.
    for i in 0..cells.len() {
        let c = &cells[i].c;
        for k in 0..4 {
            let (p, q, r) = (c[k], c[(k + 1) % 4], c[(k + 2) % 4]);
            if (q.x - p.x) * (r.y - q.y) - (q.y - p.y) * (r.x - q.x) < 1e-3 {
                lost[2] += 1;
                return None;
            }
        }
        for j in 0..i {
            if cells[j].storey == cells[i].storey && clash(&cells[i].c, &cells[j].c, 0.02) {
                lost[0] += 1;
                return None;
            }
        }
        let w = cells[i].want;
        if w.light && w.zone != Zone::Pass {
            let side = min(min(dist2(c[0], c[1]), dist2(c[1], c[2])), min(dist2(c[2], c[3]), dist2(c[3], c[0])));
            if side < 2.2 || area(c) < max(w.least * 0.9, 6.6) {
                lost[2] += 1;
                return None;
            }
        }
    }
    let edges = walls(&cells);
    let gates = match doors(&mut cells, &edges) {
        Some(g) => g,
        None => {
            lost[1] += 1;
            return None;
        }
    };
    // Outside wall with open air before it.
    let mut light: Vec<f64> = cells.iter().map(|_| 0.0).collect();
    let mut sides: Vec<usize> = cells.iter().map(|_| 0).collect();
    for e in edges.iter() {
        if e.b != ANY {
            continue;
        }
        let l = dist2(e.p, e.q);
        let out = p2((e.q.y - e.p.y) / l, -(e.q.x - e.p.x) / l);
        let mut free = 0.0;
        for k in 0..5 {
            let p = step(e.p, p2((e.q.x - e.p.x) / l, (e.q.y - e.p.y) / l), l * (k as f64 + 0.5) / 5.0);
            let mut open = true;
            for far in [0.6, 1.3, 1.9, 2.4] {
                let p = step(p, out, far);
                open = open && !cells.iter().any(|c| c.storey == cells[e.a].storey && within(&c.c, p) > 0.0);
            }
            if open {
                free += l / 5.0;
            } else if cells[e.a].want.light && cells[e.a].want.zone != Zone::Pass && l > 1.1 {
                // Windows stand along the whole wall, so all of it must see out.
                lost[4] += 1;
                return None;
            }
        }
        if free > 1.0 {
            light[e.a] += free;
            sides[e.a] += 1;
        }
    }
    for i in 0..cells.len() {
        let w = cells[i].want;
        if w.light && w.zone != Zone::Pass && light[i] < max(1.5, area(&cells[i].c) * 0.075) {
            lost[3] += 1;
            return None;
        }
    }
    // The front door.
    let mut entry = ANY;
    let mut most = 1.7;
    for (k, e) in edges.iter().enumerate() {
        if e.b != ANY || cells[e.a].storey > 0 || cells[e.a].arm != 99 {
            continue;
        }
        let l = dist2(e.p, e.q);
        if l > most {
            most = l;
            entry = k;
        }
    }
    if entry == ANY {
        lost[5] += 1;
        return None;
    }
    // Columns under what reaches out.
    let mut posts: Vec<(usize, V2)> = Vec::new();
    let mut over = 0.0;
    let mut upper = 0.0;
    for i in 0..cells.len() {
        let f = cells[i].storey;
        if f == 0 {
            continue;
        }
        let c = &cells[i].c;
        for k in 0..25 {
            let (s, r) = ((k % 5) as f64 / 5.0 + 0.1, (k / 5) as f64 / 5.0 + 0.1);
            let p = p2(lerp(lerp(c[0].x, c[1].x, s), lerp(c[3].x, c[2].x, s), r), lerp(lerp(c[0].y, c[1].y, s), lerp(c[3].y, c[2].y, s), r));
            let part = area(c) / 25.0;
            upper += part;
            if !cells.iter().any(|o| o.storey + 1 == f && within(&o.c, p) > 0.0) {
                over += part;
            }
        }
    }
    for e in edges.iter() {
        let f = cells[e.a].storey;
        if f == 0 || e.b != ANY {
            continue;
        }
        let l = dist2(e.p, e.q);
        let d = p2((e.q.x - e.p.x) / l, (e.q.y - e.p.y) / l);
        let n = max(1.0, ceil(l / 5.4)) as usize;
        for k in 0..n + 1 {
            // A little inside the wall line.
            let p = step(step(e.p, d, limit(l * k as f64 / n as f64, min(0.2, l / 2.0), max(l - 0.2, l / 2.0))), left(d), 0.0);
            if cells.iter().any(|o| o.storey + 1 == f && within(&o.c, p) > -0.25) || posts.iter().any(|o| o.0 == f && dist2(o.1, p) < 2.7) {
                continue;
            }
            posts.push((f, p));
        }
    }
    let mut stands = true;
    for (f, p) in posts.iter() {
        // A column that would land close to a window or the door is refused.
        for o in cells.iter() {
            stands = stands && !(o.storey + 1 == *f && o.arm == 99 && within(&o.c, *p) > -1.0);
        }
    }
    if !stands || upper > 0.0 && over > upper * if stack == 5 { 0.92 } else { 0.62 } {
        lost[6] += 1;
        return None;
    }
    // No hike indoors.
    let mut tests: Vec<(&'static str, bool)> = Vec::new();
    let mut near = true;
    let (mut ways, mut floor) = (0.0, 0.0);
    for c in cells.iter() {
        let a = area(&c.c);
        floor += a;
        if c.want.zone == Zone::Pass {
            ways += a;
        }
        near = near && (c.arm == 99 || c.u[0] <= 30.0);
    }
    tests.push(("No room lies more than 30 m from the hall", near));
    tests.push(("Hallways take at most 30 percent of the floor", ways <= 0.3 * floor));
    // The house turns until the street works: a straight way for the car, a
    // front door in sight, and the rooms where one sits towards the garden.
    let clear = |p: V2, d: V2, to: f64, wide: f64| -> bool {
        // Open ground from a wall outwards, as wide as what passes there.
        let mut far_ = 0.5;
        while far_ < to {
            for side in [-wide, 0.0, wide] {
                let q = step(step(p, d, far_), left(d), side);
                if cells.iter().any(|c| c.storey == 0 && within(&c.c, q) > -0.3) || posts.iter().any(|o| o.0 == 1 && dist2(o.1, q) < 0.7) {
                    return false;
                }
            }
            far_ += 0.7;
        }
        true
    };
    let face = |e: &Edge| {
        let l = dist2(e.p, e.q);
        (p2((e.p.x + e.q.x) / 2.0, (e.p.y + e.q.y) / 2.0), p2((e.q.y - e.p.y) / l, -(e.q.x - e.p.x) / l), l)
    };
    let door = face(&edges[entry]);
    let mut cars: Vec<(V2, V2, f64)> = Vec::new();
    for e in edges.iter() {
        if e.b == ANY && cells[e.a].want.name == "garage" && dist2(e.p, e.q) > 3.3 {
            let g = face(e);
            if clear(g.0, g.1, 9.0, 1.4) {
                cars.push(g);
            }
        }
    }
    let has = cells.iter().any(|c| c.want.name == "garage");
    let mut best = (-1.0e9, 0.0, false, false);
    let start = rng.range(0.0, 0.26);
    for k in 0..24 {
        let a = start + TAU * k as f64 / 24.0;
        let south = turn(p2(0.0, -1.0), -a);
        let toward = |d: V2| d.x * south.x + d.y * south.y;
        let mut s = 0.0;
        let seen = toward(door.1) > 0.2 && clear(step(door.0, door.1, 0.8), south, 30.0, 0.6);
        s += 1.5 * toward(door.1) + if seen { 6.0 } else { 0.0 };
        let mut drives = !has;
        if has {
            let mut car = 0.0;
            for g in cars.iter() {
                // Straight out, and then on to the street.
                if toward(g.1) > 0.35 && clear(step(g.0, g.1, 6.0), south, 40.0, 1.5) {
                    drives = true;
                    car = max(car, 6.0 + 1.5 * toward(g.1) + 0.3 * min(g.2, 5.8) - 0.1 * dist2(g.0, door.0));
                }
            }
            s += car;
        }
        for (i, e) in edges.iter().enumerate() {
            let _ = i;
            if e.b == ANY && cells[e.a].want.zone == Zone::Public {
                let f = face(e);
                s -= 0.12 * f.2 * toward(f.1);
            }
        }
        if s > best.0 {
            best = (s, a, seen, drives);
        }
    }
    tests.push(("The front door is seen from the street", best.2));
    tests.push(("A car drives straight from the street to the garage", best.3));
    let by = best.1;
    let shopping = {
        let of = |n: &str| cells.iter().position(|c| c.want.name.contains(n));
        match (of("garage"), of("kitchen")) {
            (Some(a), Some(b)) => dist2(middle(&cells[a].c), middle(&cells[b].c)),
            _ => 0.0,
        }
    };
    let mut far = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    for c in cells.iter_mut() {
        for q in c.c.iter_mut() {
            *q = turn(*q, by);
            far = [min(far[0], q.x), min(far[1], q.y), max(far[2], q.x), max(far[3], q.y)];
        }
    }
    let mid = p2((far[0] + far[2]) / 2.0, (far[1] + far[3]) / 2.0);
    let move_ = |p: V2| p2(p.x - mid.x, p.y - mid.y);
    for c in cells.iter_mut() {
        for q in c.c.iter_mut() {
            *q = move_(*q);
        }
    }
    for p in posts.iter_mut() {
        p.1 = move_(turn(p.1, by));
    }
    let mut edges = edges;
    for e in edges.iter_mut() {
        e.p = move_(turn(e.p, by));
        e.q = move_(turn(e.q, by));
    }
    let hub = (move_(turn(p2(0.0, 0.0), by)), turn(p2(1.0, 0.0), by), hw, hd);
    tests.push(("The kitchen is near the car", shopping < 22.0));
    let mut gap = 1.0e9;
    for e in edges.iter() {
        if e.b == ANY && cells[e.a].want.name == "garage" {
            gap = min(gap, dist2(e.p, edges[entry].p));
        }
    }
    tests.push(("The garage is near the front door", !has || gap < 18.0));
    let mut steps_out = true;
    for (i, c) in cells.iter().enumerate() {
        if c.want.zone != Zone::Public || c.want.name.contains("kitchen") && !c.want.name.contains("diner") {
            continue;
        }
        // On the ground every outside wall will do. Higher up, a roof must
        // lie before one of them.
        steps_out = steps_out && edges.iter().any(|e| {
            if e.a != i || e.b != ANY || dist2(e.p, e.q) < 2.4 {
                return false;
            }
            let f = face(e);
            c.storey == 0 || cells.iter().any(|o| o.storey + 1 == c.storey && within(&o.c, step(f.0, f.1, 1.3)) > 0.0)
        });
    }
    tests.push(("One steps out from the rooms where one sits", steps_out));
    // Wishes.
    let mut score = 0.0;
    for t in tests.iter() {
        score += if t.1 { 0.0 } else { -6.0 };
    }
    let (mut hall, mut whole, mut ground) = (0.0, 0.0, 0.0);
    for i in 0..cells.len() {
        let c = &cells[i];
        let a = area(&c.c);
        whole += a;
        if c.storey == 0 {
            ground += a;
        }
        if c.want.zone == Zone::Pass {
            hall += a;
        }
        if ["living room", "great room"].contains(&c.want.name) {
            for e in edges.iter() {
                if e.a == i && e.b == ANY {
                    let l = dist2(e.p, e.q);
                    if (e.q.x - e.p.x) / l < -0.5 && l > 2.5 {
                        score += 3.0;
                        break;
                    }
                }
            }
            if sides[i] > 1 {
                score += 2.0;
            }
        }
    }
    score -= 14.0 * max(0.0, hall / whole - 0.14) + 0.12 * max(0.0, shopping - 9.0);
    score += 0.3 * best.0;
    if upper > 0.0 {
        score -= 3.0 * over / upper;
    }
    let (w, d) = (far[2] - far[0], far[3] - far[1]);
    score += 3.0 * limit(1.0 - ground / (w * d), 0.0, 0.7);
    score -= 2.0 * max(0.0, max(w, d) / 34.0 - 1.0);
    if max(w, d) > 62.0 {
        lost[6] += 1;
        return None;
    }
    Some(Plan { cells, edges, gates, entry, floors, hub, posts, score, pick: pick.clone(), tried: 0, lost: [0; 7], tests })
}

/// Lengthens the last room of an arm until it meets the wall before it.
fn close(cells: &mut Vec<Cell>, i: usize) {
    let c = cells[i].c;
    let (f, l) = (cells[i].storey, dist2(c[0], c[1]));
    if l < 1e-6 {
        return;
    }
    let d = p2((c[1].x - c[0].x) / l, (c[1].y - c[0].y) / l);
    let mut best = 6.0;
    for o in 0..cells.len() {
        if o == i || cells[o].storey != f {
            continue;
        }
        for k in 0..4 {
            let (p, q) = (cells[o].c[k], cells[o].c[(k + 1) % 4]);
            let s = dist2(p, q);
            // The wall must face the arm squarely.
            if s < 1e-6 || mag((q.x - p.x) * d.x + (q.y - p.y) * d.y) / s > 0.001 {
                continue;
            }
            let far = (p.x - c[1].x) * d.x + (p.y - c[1].y) * d.y;
            let side = |r: V2| (r.y - c[0].y) * d.x - (r.x - c[0].x) * d.y;
            let (lo, hi) = (min(side(p), side(q)), max(side(p), side(q)));
            let (a, b) = (side(c[0]), side(c[3]));
            if far > 0.05 && far < best && min(hi, b) - max(lo, a) > 1.2 {
                best = far;
            }
        }
    }
    if best < 6.0 {
        cells[i].c[1] = step(c[1], d, best);
        cells[i].c[2] = step(c[2], d, best);
        cells[i].u[1] += best;
    }
}

/// Finds a plan for a design. Moves that the person asked for are kept, and
/// the others give way if no plan can be drawn with them.
pub fn solve(lock: &Vec<Option<usize>>, beds: usize, size: f64, high: f64, rng: &mut Rng) -> Option<Plan> {
    let ask = Program { beds: if beds < 2 { 2 } else { beds }, size };
    let fit = |p: &Vec<usize>| -> f64 {
        let mut s = 0.0;
        // A wave or a vault wants an arm that runs on, tents want rooms apart.
        if p[ROOF] == 10 && p[EDGE] == 3 { s += 1.0 }
        if p[ORDER] == p[MATE] { s -= 1.0 }
        s
    };
    let mut lost = [0; 7];
    let mut tried = 0;
    for turn_ in 0..14 {
        let mut now = lock.clone();
        if turn_ > 9 {
            // Nothing stood: the storeys and the edge go their own way.
            now[STACK] = Some(if turn_ > 11 { 0 } else { 1 });
            now[EDGE] = Some(0);
        }
        let pick = GRAMMAR.design(&now, &fit, rng);
        let mut best: Option<Plan> = None;
        let mut stood = 0;
        for k in 0..260 {
            tried += 1;
            // Bends ease off a little if they do not work.
            let calm = if k < 120 { 1.0 } else { lerp(1.0, 0.7, (k - 120) as f64 / 140.0) };
            if let Some(p) = draw(&pick, &ask, high, calm, rng, &mut lost) {
                stood += 1;
                if best.as_ref().map_or(true, |b| p.score > b.score) {
                    best = Some(p);
                }
                if stood >= 14 {
                    break;
                }
            }
        }
        if let Some(mut p) = best {
            p.tried = tried;
            p.lost = lost;
            return Some(p);
        }
    }
    None
}
