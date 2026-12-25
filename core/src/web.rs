//! A mesh of buildings, and one villa of ten thousand rooms.
//!
//! `grow.rs` makes one building as a row of equal bays. This makes a graph.
//! Nodes are halls, courts, towers, pavilions and winter gardens; edges are
//! wings, galleries, bridges, colonnades and stairs in a slope. The graph is
//! grown outward from a heart by rules, and then closed into loops, so that
//! there are always two ways from anywhere.
//!
//! Nothing in the graph is decided by a list of shapes. Five numbers are
//! fields over the ground, each smooth noise plus the pull of a few places:
//! height, bay, room depth, worth and style. A rule switches on where a field
//! passes a threshold, and the switch is soft, so that between two rules
//! there is a band where both are found:
//!
//! * above a height: a lift, and a stair that reaches the top;
//! * above a span: an arcade carries the wing instead of a wall;
//! * near water: a loggia on the water side instead of windows;
//! * near the heart: rooms of two storeys;
//! * far out: cottages, one storey, with a roof of their own.
//!
//! Every room exists as a space with a name, a size, doors and windows, in
//! every part of the mesh, however far from the viewer it is. What changes
//! with distance is only the drawing: near the point that the request asks
//! for, the full detail of a villa with its furniture; further out, walls and
//! windows without furniture; furthest out, a light shell with plan lines but
//! almost no triangles. The whole of a house of ten thousand rooms can be
//! walked, because the floors and the walls are all there.

use crate::furnish::{furnish, Look, Room};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, facade, put_roof, style, way, Cover, Style, NONE};

/// Floor to floor, everywhere in the mesh, so that one walks from any wing
/// into any other without a step.
const RISE: f64 = 3.5;
const BASE: f64 = 0.35;
const SLAB: f64 = 0.38;
/// Width of a corridor between the middles of its walls.
const WAY: f64 = 2.3;
const SHAFT: f64 = 2.96;
const LIFT: f64 = 2.33;
/// The least gap between two wings that do not touch, after the courtyard of
/// the Swedish building statute of 1874: at least 12 m across.
const GAP: f64 = 12.0;
/// No wing runs further than this without an event: a hall, a court, a tower
/// or a view. Ours, after the length at which a corridor stops being a street
/// and starts being a tunnel.
const REACH: f64 = 58.0;

// ---------------------------------------------------------------- styles

/// A style as numbers that can be mixed with another's, and as the rooms that
/// a quarter in that style would hold.
struct Kin {
    id: &'static str,
    name: &'static str,
    look: Look,
    wall: Mat,
    foot: Mat,
    trim: Mat,
    sash: Mat,
    /// Windows: bay, share of it, sill, head, arch, panes across and up.
    win: (f64, f64, f64, f64, Top, u8, u8),
    /// The rib on every bay line: width, depth, rise over the roof.
    rib: (f64, f64, f64),
    crown: u8,
    /// 0 plain, 1 palatial.
    worth: f64,
}

const FLAT: u8 = 0;
const EAVES: u8 = 1;
const MERLONS: u8 = 2;
const HIP: u8 = 3;
const MANSARD: u8 = 4;
const SPIRE: u8 = 5;
const CROWN: u8 = 6;
const SONG: u8 = 7;
const DOME: u8 = 8;
const PANTILE: u8 = 9;

static KINS: [Kin; 14] = [
    Kin {
        id: "white", name: "White modern", look: Look::Villa, wall: Mat::Whitewash, foot: Mat::Whitewash, trim: Mat::Timber, sash: Mat::DarkMetal,
        win: (3.3, 0.92, 0.05, 2.8, Top::Flat, 1, 1), rib: (0.0, 0.0, 0.0), crown: EAVES, worth: 0.7,
    },
    Kin {
        id: "palace", name: "Palace", look: Look::Baroque, wall: Mat::Limestone, foot: Mat::Limestone, trim: Mat::Marble, sash: Mat::Oak,
        win: (2.4, 0.5, 0.2, 2.75, Top::Round, 2, 4), rib: (0.7, 0.22, 0.0), crown: MANSARD, worth: 1.0,
    },
    Kin {
        id: "keep", name: "Castle", look: Look::Medieval, wall: Mat::Stone, foot: Mat::Stone, trim: Mat::Limestone, sash: Mat::Oak,
        win: (2.9, 0.36, 0.9, 2.6, Top::Pointed, 2, 3), rib: (0.95, 0.85, 1.7), crown: MERLONS, worth: 0.55,
    },
    Kin {
        id: "roman", name: "Roman arcade", look: Look::Roman, wall: Mat::Brick, foot: Mat::Limestone, trim: Mat::Marble, sash: Mat::Bronze,
        win: (3.4, 0.62, 0.3, 2.85, Top::Round, 2, 2), rib: (0.6, 0.35, 0.0), crown: DOME, worth: 0.75,
    },
    Kin {
        id: "wood", name: "Nordic timber", look: Look::Nordic, wall: Mat::Timber, foot: Mat::Stone, trim: Mat::DarkTimber, sash: Mat::Oak,
        win: (2.9, 0.7, 0.4, 2.7, Top::Flat, 2, 1), rib: (0.3, 0.35, 0.0), crown: HIP, worth: 0.5,
    },
    Kin {
        id: "song", name: "Chinese hall", look: Look::Chinese, wall: Mat::Whitewash, foot: Mat::Stone, trim: Mat::RedPaint, sash: Mat::RedPaint,
        win: (3.2, 0.72, 0.75, 2.6, Top::Flat, 6, 4), rib: (0.42, 0.3, 0.0), crown: SONG, worth: 0.7,
    },
    Kin {
        id: "moor", name: "Moorish", look: Look::Classic, wall: Mat::Plaster, foot: Mat::Stone, trim: Mat::Whitewash, sash: Mat::DarkTimber,
        win: (2.8, 0.44, 0.5, 2.75, Top::Ogee, 2, 2), rib: (0.4, 0.2, 0.9), crown: DOME, worth: 0.75,
    },
    Kin {
        id: "minster", name: "Gothic", look: Look::Gothic, wall: Mat::Limestone, foot: Mat::Stone, trim: Mat::Limestone, sash: Mat::DarkMetal,
        win: (2.4, 0.56, 0.5, 2.9, Top::Pointed, 2, 4), rib: (0.7, 1.35, 3.4), crown: SPIRE, worth: 0.7,
    },
    Kin {
        id: "glass", name: "Glass and steel", look: Look::HighTech, wall: Mat::Titanium, foot: Mat::Granite, trim: Mat::Steel, sash: Mat::DarkMetal,
        win: (3.4, 0.95, 0.35, 2.95, Top::Flat, 2, 1), rib: (0.22, 0.5, 1.6), crown: CROWN, worth: 0.6,
    },
    Kin {
        id: "deco", name: "Art deco", look: Look::Deco, wall: Mat::Limestone, foot: Mat::Granite, trim: Mat::Bronze, sash: Mat::Bronze,
        win: (2.4, 0.56, 0.6, 2.8, Top::Flat, 2, 3), rib: (0.75, 0.5, 2.4), crown: CROWN, worth: 0.85,
    },
    Kin {
        id: "mill", name: "Brick mill", look: Look::Industrial, wall: Mat::Brick, foot: Mat::Brick, trim: Mat::Steel, sash: Mat::DarkMetal,
        win: (3.5, 0.76, 0.7, 2.85, Top::Segment, 4, 4), rib: (0.7, 0.3, 0.0), crown: HIP, worth: 0.45,
    },
    Kin {
        id: "south", name: "Mediterranean", look: Look::Classic, wall: Mat::Plaster, foot: Mat::Stone, trim: Mat::Limestone, sash: Mat::DarkTimber,
        win: (2.9, 0.52, 0.85, 2.6, Top::Segment, 2, 3), rib: (0.3, 0.18, 0.0), crown: PANTILE, worth: 0.6,
    },
    Kin {
        id: "shaker", name: "Plain board", look: Look::MidCentury, wall: Mat::Whitewash, foot: Mat::Stone, trim: Mat::Timber, sash: Mat::Timber,
        win: (2.6, 0.58, 0.8, 2.4, Top::Flat, 2, 3), rib: (0.18, 0.12, 0.0), crown: HIP, worth: 0.4,
    },
    Kin {
        id: "raw", name: "Raw concrete", look: Look::Industrial, wall: Mat::Concrete, foot: Mat::Concrete, trim: Mat::Concrete, sash: Mat::DarkMetal,
        win: (3.6, 0.66, 0.6, 2.8, Top::Flat, 1, 1), rib: (0.55, 0.95, 0.5), crown: FLAT, worth: 0.4,
    },
];

/// Two styles and how far it is from the first to the second.
#[derive(Clone, Copy)]
struct Mix(usize, usize, f64);

impl Mix {
    fn wears(&self, f: usize, top: usize) -> usize {
        let up = (f as f64 + 0.5) / max(1.0, top as f64) - 0.5;
        if self.2 + 0.9 * up * 4.0 * self.2 * (1.0 - self.2) > 0.5 { self.1 } else { self.0 }
    }
    fn of(&self, pick: &dyn Fn(&Kin) -> f64) -> f64 {
        lerp(pick(&KINS[self.0]), pick(&KINS[self.1]), self.2)
    }
    /// Openings of a storey: the numbers mix, the materials change over.
    fn style(&self, f: usize, top: usize) -> Style {
        let k = &KINS[self.wears(f, top)];
        Style {
            name: "invented", wall: k.wall, ground: k.foot, trim: k.trim, accent: k.trim,
            bay: self.of(&|k| k.win.0), ratio: self.of(&|k| k.win.1), sill: self.of(&|k| k.win.2),
            head: self.of(&|k| k.win.3), top: k.win.4, across: k.win.5, up: k.win.6,
            cover: Cover::Flat, balcony: 0, cornice: k.crown == MANSARD || k.crown == DOME,
            band: k.worth > 0.72, ..style("international")
        }
    }
    fn worth(&self) -> f64 {
        self.of(&|k| k.worth)
    }
}

// ---------------------------------------------------- the fields over a site

/// A place that pulls the fields towards itself: a hill where the house wants
/// to be tall, a quarter with a character and a style of its own.
struct Pull {
    at: V2,
    r: f64,
    high: f64,
    kin: usize,
    worth: f64,
    trade: usize,
}

/// Every number that varies over the ground. Nothing here is a list of
/// shapes: a rule reads a field and switches on where it passes a threshold.
struct Field {
    seed: u64,
    reach: f64,
    heart: V2,
    pulls: Vec<Pull>,
    /// A stream or a lake shore: two ends and a half width.
    water: Vec<(V2, V2, f64)>,
    /// The road that the mesh has to cross somewhere.
    road: Vec<(V2, V2, f64)>,
    /// Height of the ground, as a slope and a swell.
    tilt: V2,
}

fn mag(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// The nearest point of a line to `p`, and how far away it is.
fn to_line(p: V2, a: V2, b: V2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = dx * dx + dy * dy;
    if l < 1e-9 {
        return dist2(p, a);
    }
    let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / l, 0.0, 1.0);
    dist2(p, p2(a.x + dx * t, a.y + dy * t))
}

impl Field {
    fn new(reach: f64, rng: &mut Rng) -> Field {
        let seed = rng.next();
        let mut pulls: Vec<Pull> = Vec::new();
        let kinds = KINS.len();
        // The heart itself pulls hardest, and wears the style of the house.
        let first = rng.below(kinds);
        pulls.push(Pull {
            at: p2(0.0, 0.0), r: reach * rng.range(0.34, 0.5), high: rng.range(4.0, 7.0),
            kin: first, worth: rng.range(0.85, 1.0), trade: 0,
        });
        let n = 5 + rng.below(6);
        for i in 0..n {
            let a = (i as f64 + rng.range(0.0, 0.8)) / n as f64 * TAU;
            let d = reach * rng.range(0.3, 0.95);
            pulls.push(Pull {
                at: p2(d * cos(a), d * sin(a)),
                r: reach * rng.range(0.22, 0.46),
                high: rng.range(1.2, 9.5),
                kin: rng.below(kinds),
                worth: rng.range(0.25, 1.0),
                trade: 1 + i % (TRADES.len() - 1),
            });
        }
        // One quarter is always a tower: somewhere the house stands up.
        let k = 1 + rng.below(pulls.len() - 1);
        pulls[k].high = rng.range(12.0, 26.0);
        let mut water = Vec::new();
        if rng.chance(0.8) {
            let a = rng.range(0.0, TAU);
            let o = p2(reach * rng.range(-0.3, 0.3), reach * rng.range(-0.3, 0.3));
            let far = reach * 1.6;
            water.push((
                p2(o.x - far * cos(a), o.y - far * sin(a)),
                p2(o.x + far * cos(a), o.y + far * sin(a)),
                rng.range(7.0, 22.0),
            ));
        }
        let mut road = Vec::new();
        let a = rng.range(0.0, TAU);
        let o = p2(reach * rng.range(-0.5, 0.5), reach * rng.range(-0.5, 0.5));
        let far = reach * 1.8;
        road.push((p2(o.x - far * cos(a), o.y - far * sin(a)), p2(o.x + far * cos(a), o.y + far * sin(a)), rng.range(4.0, 7.0)));
        Field {
            seed, reach, heart: p2(0.0, 0.0), pulls, water, road,
            tilt: p2(rng.range(-0.06, 0.06), rng.range(-0.06, 0.06)),
        }
    }

    /// Smooth noise in [0, 1], two octaves, keyed so that each field has its
    /// own shape over the same ground.
    fn wave(&self, p: V2, k: u64, scale: f64) -> f64 {
        let s = self.seed ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let a = noise(p.x / scale, p.y / scale, s);
        let b = noise(p.x / (scale * 0.36), p.y / (scale * 0.36), s ^ 0x5851_F42D);
        limit(a * 0.7 + b * 0.3, 0.0, 1.0)
    }

    /// How many storeys the house wants here.
    fn high(&self, p: V2) -> f64 {
        let mut h = 0.0;
        let mut w = 0.0;
        for q in self.pulls.iter() {
            let k = smooth(limit(1.0 - dist2(p, q.at) / q.r, 0.0, 1.0)) + 0.02;
            h += q.high * k;
            w += k;
        }
        let h = if w > 1e-6 { h / w } else { 2.0 };
        // Over water nothing stands, and by the water it keeps low.
        let wet = self.wet(p);
        let h = h * lerp(1.0, 0.45, wet) + (self.wave(p, 1, 92.0) - 0.45) * 3.4;
        max(1.0, h)
    }

    /// The bay: how far apart the columns stand.
    fn bay(&self, p: V2) -> f64 {
        lerp(6.1, 9.2, self.wave(p, 2, 134.0))
    }

    /// How deep the rooms are on each side of the corridor.
    fn deep(&self, p: V2) -> f64 {
        lerp(5.0, 8.6, self.wave(p, 3, 108.0))
    }

    /// How richly it is built here, from plain out at the edge to palatial at
    /// the heart.
    fn worth(&self, p: V2) -> f64 {
        let mut h = 0.0;
        let mut w = 0.0;
        for q in self.pulls.iter() {
            let k = smooth(limit(1.0 - dist2(p, q.at) / q.r, 0.0, 1.0)) + 0.02;
            h += q.worth * k;
            w += k;
        }
        limit((if w > 1e-6 { h / w } else { 0.5 }) * 0.8 + 0.3 * self.wave(p, 4, 78.0), 0.0, 1.0)
    }

    /// Two styles and the share of the second. Deep inside a quarter the
    /// share is nothing; at the border between two it comes to a half, so
    /// that the change is a band and not a cut.
    fn kin(&self, p: V2) -> Mix {
        let (mut best, mut next) = ((0usize, -1.0f64), (0usize, -1.0f64));
        for (i, q) in self.pulls.iter().enumerate() {
            let w = 1.0 / (0.45 + dist2(p, q.at) / q.r) * (0.75 + 0.5 * self.wave(p, 10 + i as u64, 62.0));
            if w > best.1 {
                next = best;
                best = (i, w);
            } else if w > next.1 {
                next = (i, w);
            }
        }
        let a = self.pulls[best.0].kin;
        let b = self.pulls[next.0].kin;
        if next.1 <= 0.0 || a == b {
            return Mix(a, a, 0.0);
        }
        let t = limit(next.1 / (best.1 + next.1), 0.0, 0.5);
        Mix(a, b, smooth(t * 2.0) * 0.5)
    }

    /// Which quarter, and so which character, is in charge here.
    fn trade(&self, p: V2) -> usize {
        let (mut best, mut at) = (-1.0f64, 0usize);
        for (i, q) in self.pulls.iter().enumerate() {
            let w = 1.0 / (0.45 + dist2(p, q.at) / q.r) * (0.75 + 0.5 * self.wave(p, 10 + i as u64, 62.0));
            if w > best {
                best = w;
                at = i;
            }
        }
        self.pulls[at].trade
    }

    /// Nearness to water, 1 on the shore and 0 beyond 34 m.
    fn wet(&self, p: V2) -> f64 {
        let mut k: f64 = 0.0;
        for (a, b, w) in self.water.iter() {
            let d = to_line(p, *a, *b) - *w;
            k = max(k, smooth(limit(1.0 - d / 34.0, 0.0, 1.0)));
        }
        k
    }

    /// True where the ground itself is water and nothing may stand.
    fn drowned(&self, p: V2) -> bool {
        self.water.iter().any(|(a, b, w)| to_line(p, *a, *b) < *w + 2.0)
    }

    fn on_road(&self, p: V2) -> bool {
        self.road.iter().any(|(a, b, w)| to_line(p, *a, *b) < *w + 1.5)
    }

    /// Height of the ground: a tilt and a long swell.
    fn land(&self, p: V2) -> f64 {
        self.tilt.x * p.x + self.tilt.y * p.y + (self.wave(p, 6, 190.0) - 0.5) * 9.0
    }
}

/// A rule switches on above a threshold, and in a band round the threshold it
/// is on only sometimes, so that over the ground the change is gradual and
/// two rules are found side by side.
fn gate(x: f64, at: f64, band: f64, key: u64) -> bool {
    let t = smooth((x - at) / max(1e-6, band) + 0.5);
    let mut r = Rng::new(key);
    r.unit() < t
}

// ------------------------------------------------------------- the graph

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort {
    /// The one room that the whole house is about.
    Heart,
    /// A hall with rooms around it.
    Hall,
    /// A ring of rooms round an open court.
    Court,
    /// Small on the ground and tall, with a lift.
    Tower,
    /// One storey, its own roof, out at the edge.
    Pavilion,
    /// Glass over a garden.
    Garden,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm {
    /// Rooms on both sides of a corridor.
    Wing,
    /// Rooms on one side, glass on the other.
    Gallery,
    /// Upper storeys only, carried on columns over water or a road.
    Bridge,
    /// Columns and a roof: a walk, with no rooms.
    Colonnade,
    /// A wing that climbs a slope in flights.
    Steps,
}

struct Node {
    sort: Sort,
    at: V2,
    /// Half the width and half the depth, in its own turn.
    hx: f64,
    hy: f64,
    turn: f64,
    top: usize,
    mix: Mix,
    trade: usize,
    lift: bool,
    /// Height of the ground under it, rounded to whole storeys.
    foot: f64,
}

struct Span {
    a: usize,
    b: usize,
    sort: Arm,
    /// 0 the grand route, 1 everyday, 2 service.
    rank: u8,
    bays: usize,
    bay: f64,
    low: usize,
    top: usize,
    south: f64,
    north: f64,
    mix: Mix,
    trade: usize,
    arcade: bool,
    loggia: bool,
    mid: V2,
    turn: f64,
    len: f64,
    foot: f64,
}

struct Web {
    nodes: Vec<Node>,
    spans: Vec<Span>,
}

/// A rectangle with a turn, for keeping two parts of the house apart.
#[derive(Clone, Copy)]
struct Box2 {
    at: V2,
    hx: f64,
    hy: f64,
    c: f64,
    s: f64,
}

impl Box2 {
    fn new(at: V2, hx: f64, hy: f64, turn: f64) -> Box2 {
        Box2 { at, hx, hy, c: cos(turn), s: sin(turn) }
    }
    /// How far the box reaches from its middle along a direction.
    fn reach(&self, d: V2) -> f64 {
        mag(d.x * self.c + d.y * self.s) * self.hx + mag(-d.x * self.s + d.y * self.c) * self.hy
    }
    fn corners(&self) -> [V2; 4] {
        let (ux, uy) = (self.c * self.hx, self.s * self.hx);
        let (vx, vy) = (-self.s * self.hy, self.c * self.hy);
        [
            p2(self.at.x - ux - vx, self.at.y - uy - vy),
            p2(self.at.x + ux - vx, self.at.y + uy - vy),
            p2(self.at.x + ux + vx, self.at.y + uy + vy),
            p2(self.at.x - ux + vx, self.at.y - uy + vy),
        ]
    }
}

/// The shortest distance between two turned rectangles, or 0 where they
/// overlap. Measured on the four axes of their sides, which is exact for
/// rectangles that do not overlap on any of them.
fn between(a: &Box2, b: &Box2) -> f64 {
    let d = p2(b.at.x - a.at.x, b.at.y - a.at.y);
    let mut worst: f64 = -1.0e9;
    for (c, s) in [(a.c, a.s), (-a.s, a.c), (b.c, b.s), (-b.s, b.c)] {
        let n = p2(c, s);
        let off = mag(d.x * n.x + d.y * n.y);
        let gap = off - a.reach(n) - b.reach(n);
        worst = max(worst, gap);
    }
    max(0.0, worst)
}

impl Web {
    fn node_box(&self, i: usize) -> Box2 {
        let n = &self.nodes[i];
        Box2::new(n.at, n.hx, n.hy, n.turn)
    }
    fn span_box(&self, i: usize) -> Box2 {
        let w = &self.spans[i];
        Box2::new(w.mid, w.len / 2.0, max(w.south, w.north) + WAY / 2.0, w.turn)
    }
    /// Whether a new box may stand here: it keeps a court's width from every
    /// part that it does not touch.
    fn free(&self, b: &Box2, skip: &[usize], skip_spans: &[usize], gap: f64) -> bool {
        for i in 0..self.nodes.len() {
            if skip.contains(&i) {
                continue;
            }
            if between(b, &self.node_box(i)) < gap {
                return false;
            }
        }
        for i in 0..self.spans.len() {
            if skip_spans.contains(&i) || skip.contains(&self.spans[i].a) || skip.contains(&self.spans[i].b) {
                continue;
            }
            if between(b, &self.span_box(i)) < gap {
                return false;
            }
        }
        true
    }
}

/// The character of a quarter: what the rooms in it are for.
struct Trade {
    name: &'static str,
    /// Rooms on the ground, rooms above, and the great room of the quarter.
    low: &'static [&'static str],
    high: &'static [&'static str],
    great: &'static str,
    /// Where somebody sleeps, and the bathroom beside it.
    bed: (&'static str, &'static str),
    /// How much of the quarter is given to beds.
    rest: f64,
}

static TRADES: [Trade; 10] = [
    Trade {
        name: "state rooms",
        low: &["great hall", "dining room", "drawing room", "music room", "gallery", "card room"],
        high: &["drawing room", "music room", "study", "gallery", "boudoir"],
        great: "great hall", bed: ("state bedroom", "bathroom"), rest: 0.18,
    },
    Trade {
        name: "family apartments",
        low: &["living room", "kitchen diner", "dining room", "nursery", "study"],
        high: &["living room", "study", "nursery", "playroom", "sitting room"],
        great: "living room", bed: ("bedroom", "bathroom"), rest: 0.56,
    },
    Trade {
        name: "guest wings",
        low: &["guest sitting room", "breakfast room", "luggage room"],
        high: &["guest sitting room", "writing room"],
        great: "guest sitting room", bed: ("guest room", "bathroom"), rest: 0.72,
    },
    Trade {
        name: "libraries",
        low: &["library", "reading room", "map room", "archive"],
        high: &["library", "reading room", "study", "print room"],
        great: "library", bed: ("scholar's room", "bathroom"), rest: 0.14,
    },
    Trade {
        name: "workshops",
        low: &["workshop", "studio", "pottery", "joinery", "laundry", "sewing room"],
        high: &["studio", "drawing office", "workroom", "store"],
        great: "workshop", bed: ("studio", "bathroom"), rest: 0.12,
    },
    Trade {
        name: "baths and pools",
        low: &["swimming pool", "plunge bath", "sauna", "changing room", "massage room"],
        high: &["gym", "yoga room", "rest room", "changing room"],
        great: "swimming pool", bed: ("rest room", "bathroom"), rest: 0.1,
    },
    Trade {
        name: "kitchens and stores",
        low: &["kitchen", "scullery", "larder", "bakery", "dairy", "still room", "servery"],
        high: &["store", "linen room", "housekeeper's room", "staff sitting room"],
        great: "kitchen", bed: ("staff bedroom", "bathroom"), rest: 0.34,
    },
    Trade {
        name: "stables and garages",
        low: &["stable", "tack room", "carriage house", "garage", "forge", "feed store"],
        high: &["groom's room", "hay loft", "store", "saddle room"],
        great: "carriage house", bed: ("groom's bedroom", "bathroom"), rest: 0.22,
    },
    Trade {
        name: "theatres and games",
        low: &["theatre", "billiard room", "ballroom", "home cinema", "bowling alley"],
        high: &["dressing room", "green room", "games room", "music room"],
        great: "theatre", bed: ("artist's room", "bathroom"), rest: 0.14,
    },
    Trade {
        name: "chapel and gardens",
        low: &["chapel", "orangery", "aviary", "potting room", "flower room"],
        high: &["observatory", "study", "chapel gallery", "store"],
        great: "chapel", bed: ("chaplain's room", "bathroom"), rest: 0.14,
    },
];

/// People, as square metres for each, after the occupant load tables.
fn load(name: &str) -> f64 {
    match name {
        "great hall" | "ballroom" | "theatre" | "chapel" | "swimming pool" => 1.4,
        "library" | "reading room" | "gallery" | "home cinema" | "gym" => 4.6,
        "kitchen" | "scullery" | "bakery" | "dairy" | "servery" | "workshop" | "joinery" | "pottery" | "forge" | "laundry" => 18.58,
        "store" | "larder" | "archive" | "feed store" | "hay loft" | "luggage room" | "linen room" => 27.9,
        "garage" | "carriage house" | "stable" => 18.58,
        _ => 18.58,
    }
}

/// Glass is needed wherever somebody stays.
fn lived(name: &str) -> bool {
    ![
        "store", "larder", "archive", "garderobe", "bathroom", "wardrobe", "garage", "lobby",
        "gatehouse", "toilet", "corridor", "hall", "scullery", "linen room", "luggage room",
        "feed store", "hay loft", "plant room", "cellar", "exit stair", "lift lobby",
    ]
    .contains(&name)
}

/// A room is anything with a name of its own: corridors, stairs and lift
/// lobbies are the ways between them and are counted apart.
fn is_room(name: &str) -> bool {
    !["corridor", "exit stair", "lift lobby", "gallery walk", "colonnade", "hall"].contains(&name)
}

// --------------------------------------------------------------- growing

/// Grows the graph from the heart outward until it holds the rooms that were
/// asked for, then closes it into loops.
fn grow(f: &Field, want: usize, rng: &mut Rng) -> Web {
    let mut web = Web { nodes: Vec::new(), spans: Vec::new() };
    let at = f.heart;
    let mix = f.kin(at);
    let high = f.high(at);
    web.nodes.push(Node {
        sort: Sort::Heart, at, hx: f.bay(at) * 1.6, hy: f.deep(at) * 1.7, turn: rng.range(0.0, TAU),
        top: max(2.0, high.floor()) as usize, mix, trade: 0, lift: high > 5.0,
        foot: 0.0,
    });
    // How many rooms the graph holds so far, counted the way the layout will.
    let mut rooms = node_rooms(&web.nodes[0]);
    let mut front: Vec<usize> = vec![0];
    let mut guard = 0;
    while rooms < want && guard < 20_000 {
        guard += 1;
        if front.is_empty() {
            break;
        }
        let pick = rng.below(front.len());
        let from = front.remove(pick);
        let seat = web.nodes[from].at;
        let arms = match web.nodes[from].sort {
            Sort::Heart => 4 + rng.below(3),
            Sort::Hall | Sort::Court => 2 + rng.below(3),
            Sort::Tower => 1 + rng.below(3),
            _ => rng.below(2),
        };
        let mut grown = 0;
        for k in 0..arms + 3 {
            if grown >= arms || rooms >= want {
                break;
            }
            // Arms leave at quarter turns to the node, so that rooms meet at
            // square corners, with a little turn taken by the wing itself.
            let turn = web.nodes[from].turn + (k % 4) as f64 * PI / 2.0 + rng.range(-0.22, 0.22);
            let dir = p2(cos(turn), sin(turn));
            let bay = f.bay(seat);
            let most = (REACH / bay).floor() as usize;
            let bays = (3 + rng.below(most.max(4) - 2)).clamp(3, most.max(4));
            let len = bays as f64 * bay;
            let out = web.node_box(from).reach(dir);
            let start = p2(seat.x + dir.x * out, seat.y + dir.y * out);
            let mid = p2(start.x + dir.x * len / 2.0, start.y + dir.y * len / 2.0);
            let end = p2(start.x + dir.x * len, start.y + dir.y * len);
            if dist2(end, f.heart) > f.reach * 1.15 {
                continue;
            }
            let deep = f.deep(mid);
            // What the fields say here, and which rules that switches on.
            let hi = f.high(mid);
            let wet = f.wet(mid);
            let over = f.drowned(mid) || f.on_road(mid);
            let sort = if over {
                Arm::Bridge
            } else if gate(f.land(end) - f.land(start), 2.6, 2.2, rng.next()) {
                Arm::Steps
            } else if gate(hi, 1.9, 1.1, rng.next()) {
                if gate(deep, 8.1, 1.0, rng.next()) { Arm::Gallery } else { Arm::Wing }
            } else {
                Arm::Colonnade
            };
            let (south, north) = match sort {
                Arm::Gallery => (deep, 0.0),
                Arm::Bridge => (deep * 0.72, 0.0),
                Arm::Colonnade => (0.0, 0.0),
                _ => (deep, deep * rng.range(0.78, 1.0)),
            };
            let low = if sort == Arm::Bridge { 1 + rng.below(2) } else { 0 };
            let top = max(low as f64 + 1.0, hi.floor()) as usize;
            let w = Span {
                a: from, b: web.nodes.len(), sort, rank: 2, bays, bay, low, top, south, north,
                mix: f.kin(mid), trade: f.trade(mid),
                // Above a span the wall becomes an arcade, and by the water a
                // loggia takes the place of the windows.
                arcade: gate(bay, 7.6, 0.9, rng.next()) && sort != Arm::Bridge,
                loggia: gate(wet, 0.45, 0.3, rng.next()),
                mid, turn, len, foot: 0.0,
            };
            let wb = Box2::new(mid, len / 2.0, max(south, north) + WAY / 2.0, turn);
            if !web.free(&wb, &[from], &[], GAP) {
                continue;
            }
            // What stands at the far end of the arm.
            let ehi = f.high(end);
            let ewet = f.wet(end);
            let far = dist2(end, f.heart) / f.reach;
            let esort = if f.drowned(end) {
                continue;
            } else if gate(ehi, 7.5, 3.0, rng.next()) {
                Sort::Tower
            } else if gate(ewet, 0.55, 0.3, rng.next()) {
                Sort::Garden
            } else if gate(far, 0.74, 0.2, rng.next()) {
                Sort::Pavilion
            } else if gate(f.worth(end), 0.6, 0.3, rng.next()) {
                Sort::Court
            } else {
                Sort::Hall
            };
            let ebay = f.bay(end);
            let edeep = f.deep(end);
            let (hx, hy) = match esort {
                Sort::Tower => (ebay * rng.range(0.8, 1.1), ebay * rng.range(0.8, 1.1)),
                Sort::Court => (ebay * rng.range(1.9, 2.8), edeep * rng.range(1.9, 2.6)),
                Sort::Pavilion => (ebay * rng.range(0.7, 1.2), edeep * rng.range(0.6, 1.0)),
                Sort::Garden => (ebay * rng.range(1.1, 1.8), edeep * rng.range(1.0, 1.5)),
                _ => (ebay * rng.range(1.2, 1.9), edeep * rng.range(1.1, 1.7)),
            };
            let etop = match esort {
                Sort::Tower => max(6.0, ehi * rng.range(1.4, 2.6)).floor() as usize,
                Sort::Pavilion => 1,
                Sort::Garden => 2,
                _ => max(1.0, ehi.floor()) as usize,
            };
            let node = Node {
                sort: esort, at: end, hx, hy, turn,
                top: etop.clamp(1, 44), mix: f.kin(end), trade: f.trade(end),
                lift: gate(etop as f64, 4.5, 1.5, rng.next()),
                foot: 0.0,
            };
            let nb = Box2::new(end, hx, hy, turn);
            if !web.free(&nb, &[from], &[], GAP) {
                continue;
            }
            rooms += span_rooms(&w) + node_rooms(&node);
            web.nodes.push(node);
            web.spans.push(w);
            front.push(web.nodes.len() - 1);
            grown += 1;
        }
    }
    loops(&mut web, f, rng);
    ranks(&mut web);
    web
}

/// Closes the graph: wherever two parts of the house stand near each other
/// without a way between them, and the walk round would be long, a gallery,
/// a bridge or a colonnade is put in. After this every storey has two ways.
fn loops(web: &mut Web, f: &Field, rng: &mut Rng) {
    let n = web.nodes.len();
    let mut pairs: Vec<(usize, usize, f64)> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let d = dist2(web.nodes[i].at, web.nodes[j].at);
            if d < REACH * 2.0 {
                pairs.push((i, j, d));
            }
        }
    }
    // The nearest pairs first, so that short links are preferred.
    for i in 1..pairs.len() {
        let mut j = i;
        while j > 0 && pairs[j - 1].2 > pairs[j].2 {
            pairs.swap(j - 1, j);
            j -= 1;
        }
    }
    for (i, j, _) in pairs {
        if web.spans.iter().any(|w| w.a == i && w.b == j || w.a == j && w.b == i) {
            continue;
        }
        // Only where the walk round is at least three links long: a link
        // beside another link makes no new way.
        if hops(web, i, j) < 3 {
            continue;
        }
        let (pa, pb) = (web.nodes[i].at, web.nodes[j].at);
        let l = max(dist2(pa, pb), 1e-6);
        let dir = p2((pb.x - pa.x) / l, (pb.y - pa.y) / l);
        let turn = angle(dir.y, dir.x);
        let oa = web.node_box(i).reach(dir);
        let ob = web.node_box(j).reach(dir);
        let len = l - oa - ob;
        if len < 6.0 {
            continue;
        }
        let start = p2(pa.x + dir.x * oa, pa.y + dir.y * oa);
        let mid = p2(start.x + dir.x * len / 2.0, start.y + dir.y * len / 2.0);
        let share = web.nodes[i].top.min(web.nodes[j].top);
        if share == 0 {
            continue;
        }
        let over = f.drowned(mid) || f.on_road(mid);
        let sort = if over {
            Arm::Bridge
        } else if gate(f.worth(mid), 0.55, 0.3, rng.next()) {
            Arm::Gallery
        } else {
            Arm::Colonnade
        };
        let bay = f.bay(mid);
        let bays = max(2.0, (len / bay).floor()) as usize;
        let deep = if sort == Arm::Colonnade { 0.0 } else { f.deep(mid) * 0.7 };
        let low = if sort == Arm::Bridge { limit(share as f64 - 2.0, 1.0, 5.0) as usize } else { 0 };
        let top = if sort == Arm::Colonnade { 1 } else { (low + 1 + rng.below(2)).min(share) };
        if top <= low {
            continue;
        }
        let w = Span {
            a: i, b: j, sort, rank: 1, bays, bay: len / bays as f64, low, top,
            south: deep, north: 0.0, mix: f.kin(mid), trade: f.trade(mid),
            arcade: sort == Arm::Colonnade, loggia: gate(f.wet(mid), 0.45, 0.3, rng.next()),
            mid, turn, len, foot: 0.0,
        };
        let wb = Box2::new(mid, len / 2.0, max(w.south, w.north) + WAY / 2.0, turn);
        if !web.free(&wb, &[i, j], &[], if sort == Arm::Bridge { 2.0 } else { GAP }) {
            continue;
        }
        web.spans.push(w);
    }
}

/// How many links the shortest way from one node to another takes.
fn hops(web: &Web, from: usize, to: usize) -> usize {
    let n = web.nodes.len();
    let mut seen = vec![usize::MAX; n];
    seen[from] = 0;
    let mut queue = vec![from];
    let mut at = 0;
    while at < queue.len() {
        let i = queue[at];
        at += 1;
        if i == to {
            return seen[i];
        }
        if seen[i] >= 6 {
            continue;
        }
        for w in web.spans.iter() {
            for (p, q) in [(w.a, w.b), (w.b, w.a)] {
                if p == i && seen[q] == usize::MAX {
                    seen[q] = seen[i] + 1;
                    queue.push(q);
                }
            }
        }
    }
    if seen[to] == usize::MAX { 99 } else { seen[to] }
}

/// The hierarchy of routes. The grand route is the longest way through the
/// heart; what hangs off it is everyday; the rest is service.
fn ranks(web: &mut Web) {
    let n = web.nodes.len();
    if n == 0 {
        return;
    }
    // Distance in links from the heart.
    let mut deep = vec![usize::MAX; n];
    deep[0] = 0;
    let mut queue = vec![0usize];
    let mut at = 0;
    while at < queue.len() {
        let i = queue[at];
        at += 1;
        for w in web.spans.iter() {
            for (p, q) in [(w.a, w.b), (w.b, w.a)] {
                if p == i && deep[q] == usize::MAX {
                    deep[q] = deep[i] + 1;
                    queue.push(q);
                }
            }
        }
    }
    let far = deep.iter().filter(|d| **d != usize::MAX).cloned().max().unwrap_or(0);
    for w in web.spans.iter_mut() {
        let (p, q) = (deep[w.a], deep[w.b]);
        if p == usize::MAX || q == usize::MAX {
            w.rank = 2;
        } else if p.min(q) <= 1 && w.sort != Arm::Colonnade {
            w.rank = 0;
        } else if p.min(q) * 3 <= far * 2 {
            w.rank = 1;
        } else {
            w.rank = 2;
        }
    }
}

// --------------------------------------------------- what every bay holds

/// One piece of a plan: a stretch of bays on one side of a corridor, on one
/// storey, and what it is.
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    /// One room over the whole stretch.
    Room(&'static str),
    /// Two rooms side by side in one bay.
    Pair(&'static str, &'static str),
    /// A bedroom with its own hall, bathroom and wardrobe.
    Suite(&'static str, &'static str),
    /// A whole small apartment: hall, kitchen, bathroom, living room, beds.
    Flat(usize),
    /// Where one comes in from the grounds.
    Lobby,
    /// Stair, lift and a store beside them.
    Core,
    /// Nothing: a bay that the corridor passes without a room.
    Open,
}

impl Cell {
    /// How many named rooms it makes, over how many bays.
    fn rooms(&self) -> usize {
        match self {
            Cell::Room(_) => 1,
            Cell::Pair(_, _) => 2,
            Cell::Suite(_, _) => 3,
            Cell::Flat(beds) => 3 + 2 * beds,
            Cell::Lobby => 1,
            Cell::Core => 1,
            Cell::Open => 0,
        }
    }
}

struct Piece {
    cell: Cell,
    side: usize,
    f: usize,
    a: usize,
    b: usize,
    /// 1, or 2 for a room that reaches through two storeys.
    high: usize,
}

/// Where the stairs stand along a wing: at both ends of every storey, and
/// never more than five bays apart, so that no corridor ends blind and every
/// storey has two ways down.
fn cores_of(w: &Span) -> Vec<bool> {
    let n = w.bays;
    let mut core = vec![false; n];
    if w.sort == Arm::Colonnade || w.top <= w.low {
        return core;
    }
    if w.top - w.low > 1 && n >= 3 {
        core[0] = true;
        core[n - 1] = true;
        let mut last = 0;
        for i in 1..n - 1 {
            if i - last >= 6 {
                core[i] = true;
                last = i;
            }
        }
    }
    core
}

/// Gives every bay of every storey of a wing something to be. The same
/// numbers come out every time, so the count made while the graph grows and
/// the rooms laid out afterwards always agree.
fn plan_span(w: &Span, key: u64) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    if w.sort == Arm::Colonnade {
        return out;
    }
    let mut rng = Rng::new(key);
    let rng = &mut rng;
    let core = cores_of(w);
    let t = &TRADES[w.trade];
    let sides = if w.north > 0.5 { 2 } else { 1 };
    for f in w.low..w.top {
        for side in 0..sides {
            let deep = if side == 0 { w.south } else { w.north };
            if deep < 2.4 {
                continue;
            }
            let mut i = 0;
            while i < w.bays {
                if core[i] && side + 1 == sides {
                    out.push(Piece { cell: Cell::Core, side, f, a: i, b: i, high: 1 });
                    i += 1;
                    continue;
                }
                // A front door on the ground, at the far end of a wing that
                // reaches out of the mesh.
                if f == 0 && side == 0 && i == 0 && w.rank == 0 && rng.chance(0.4) {
                    out.push(Piece { cell: Cell::Lobby, side, f, a: 0, b: 0, high: 1 });
                    i += 1;
                    continue;
                }
                // A room of two storeys where the house is grand, and only
                // where the storey above is there to be opened into.
                let grand = w.mix.worth() > 0.66 && f + 2 <= w.top && deep > 6.2 && rng.chance(0.14);
                if grand && i + 2 <= w.bays {
                    out.push(Piece { cell: Cell::Room(t.great), side, f, a: i, b: i + 1, high: 2 });
                    i += 2;
                    continue;
                }
                // Beds, in whole apartments where a family lives, in suites
                // where guests stay, and plain rooms elsewhere.
                if rng.unit() < t.rest {
                    if w.trade == 1 && i + 3 <= w.bays && deep > 5.8 {
                        let beds = 1 + rng.below(3);
                        out.push(Piece { cell: Cell::Flat(beds), side, f, a: i, b: i + 2, high: 1 });
                        i += 3;
                        continue;
                    }
                    if i + 2 <= w.bays && deep > 5.4 {
                        out.push(Piece { cell: Cell::Suite(t.bed.0, t.bed.1), side, f, a: i, b: i + 1, high: 1 });
                        i += 2;
                        continue;
                    }
                    out.push(Piece { cell: Cell::Room(t.bed.0), side, f, a: i, b: i, high: 1 });
                    i += 1;
                    continue;
                }
                let list = if f == 0 { t.low } else { t.high };
                let name = list[rng.below(list.len())];
                // A small bay holds two small rooms instead of one big one.
                if deep < 5.6 && rng.chance(0.3) && w.bay > 6.4 {
                    out.push(Piece { cell: Cell::Pair("store", "toilet"), side, f, a: i, b: i, high: 1 });
                    i += 1;
                    continue;
                }
                let wide = if rng.chance(0.3) && i + 2 <= w.bays { 2 } else { 1 };
                out.push(Piece { cell: Cell::Room(name), side, f, a: i, b: i + wide - 1, high: 1 });
                i += wide;
            }
        }
    }
    out
}

fn span_rooms(w: &Span) -> usize {
    plan_span(w, span_key(w)).iter().map(|p| p.cell.rooms()).sum()
}

/// A stream of numbers of its own for each wing, keyed to where it stands, so
/// that a wing is the same however the graph round it grew.
fn span_key(w: &Span) -> u64 {
    let x = (w.mid.x * 64.0) as i64 as u64;
    let y = (w.mid.y * 64.0) as i64 as u64;
    x.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ y.wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ ((w.bays as u64) << 7)
}

fn node_key(n: &Node) -> u64 {
    let x = (n.at.x * 64.0) as i64 as u64;
    let y = (n.at.y * 64.0) as i64 as u64;
    x.wrapping_mul(0xFF51_AFD7_ED55_8CCD) ^ y.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((n.top as u64) << 11)
}

/// The rooms of a node: a ring round a hall, a court or a lift.
fn plan_node(n: &Node) -> Vec<(&'static str, usize, usize)> {
    let mut out: Vec<(&'static str, usize, usize)> = Vec::new();
    let mut rng = Rng::new(node_key(n));
    let t = &TRADES[n.trade];
    match n.sort {
        Sort::Garden => {
            out.push(("winter garden", 0, 2));
        }
        Sort::Pavilion => {
            out.push((t.great, 0, 1));
            out.push(("toilet", 0, 1));
        }
        Sort::Tower => {
            for f in 0..n.top {
                let list = if f == 0 { t.low } else { t.high };
                out.push((list[rng.below(list.len())], f, 1));
                if f > 0 && rng.chance(0.5) {
                    out.push((t.bed.0, f, 1));
                    out.push(("bathroom", f, 1));
                }
            }
        }
        Sort::Court => {
            for f in 0..n.top {
                let list = if f == 0 { t.low } else { t.high };
                for _ in 0..4 {
                    out.push((list[rng.below(list.len())], f, 1));
                }
                out.push((t.bed.0, f, 1));
                out.push(("bathroom", f, 1));
            }
        }
        Sort::Heart | Sort::Hall => {
            out.push((if n.sort == Sort::Heart { "great hall" } else { t.great }, 0, 2));
            for f in 0..n.top {
                let list = if f == 0 { t.low } else { t.high };
                let k = if f == 0 { 2 } else { 4 };
                for _ in 0..k {
                    out.push((list[rng.below(list.len())], f, 1));
                }
            }
        }
    }
    out
}

fn node_rooms(n: &Node) -> usize {
    plan_node(n).len()
}

// --------------------------------------------------------------- drawing

/// How much of a part is drawn. Rooms, doors and plan lines are always all
/// there: only the triangles change.
const FULL: u8 = 0;
const PLAIN: u8 = 1;
const SHELL: u8 = 2;

/// A room waiting to be furnished.
struct Fit {
    name: &'static str,
    storey: usize,
    r: [f64; 4],
    z: f64,
    h: f64,
    out: [bool; 4],
    ways: Vec<(bool, f64, f64, f64)>,
    look: Look,
    worth: f64,
    mates: Vec<(Look, f64)>,
}

struct Site {
    /// What is drawn in full, and what only as a shell.
    focus: V2,
    near: f64,
    mid: f64,
    /// How many triangles have been spent.
    spent: usize,
    budget: usize,
    fits: Vec<Fit>,
    /// Where the rooms of each part begin in the model, for the facts.
    gate: Option<V2>,
}

/// Which band a part falls in.
fn band(site: &Site, at: V2, m: &Model) -> u8 {
    let d = dist2(at, site.focus);
    if d < site.near && m.triangles() < site.budget {
        FULL
    } else if d < site.mid && m.triangles() < site.budget {
        PLAIN
    } else {
        SHELL
    }
}

/// A corridor wall, or any other wall that carries nothing.
fn thin(m: &mut Model, a: V2, b: V2, z: f64, h: f64, opens: &[Open]) {
    if dist2(a, b) > 0.05 {
        m.wall(Kind::Partition, Mat::Partition, a, b, z, h, 0.14, opens);
    }
}

fn firm(m: &mut Model, a: V2, b: V2, z: f64, h: f64, opens: &[Open]) {
    m.wall(Kind::Wall, Mat::Interior, a, b, z, h, 0.25, opens);
}

/// Puts the model into the band: a shell draws its walls as boxes with flat
/// openings and keeps every plan line, which is what the rooms and the
/// inspector need, at a few triangles for a whole storey.
fn set_band(m: &mut Model, b: u8) {
    m.lod = if b == SHELL { 1 } else { 0 };
    m.plain = b == SHELL;
    m.bare = b != FULL;
}

/// Raises one wing.
fn raise_span(m: &mut Model, w: &Span, site: &mut Site, rng: &mut Rng) {
    let b = band(site, w.mid, m);
    set_band(m, b);
    let pieces = plan_span(w, span_key(w));
    let clear = RISE - SLAB;
    let level = |f: usize| w.foot + BASE + f as f64 * RISE;
    let n = w.bays;
    let l = w.bay;
    let x: Vec<f64> = (0..n + 1).map(|i| (i as f64 - n as f64 / 2.0) * l).collect();
    let core = cores_of(w);
    let lane = WAY / 2.0 + if w.rank == 0 { 0.5 } else { 0.0 };
    m.place(w.mid.x, w.mid.y, 0.0, w.turn);
    let kin = |f: usize| &KINS[w.mix.wears(f, w.top)];

    // A colonnade: columns, a roof and a floor, and no rooms.
    if w.sort == Arm::Colonnade {
        let z = level(0);
        m.storey = 0;
        m.stand_on(z);
        let k = kin(0);
        m.el(Kind::Slab, "paving");
        m.cube(Mat::Paving, x[0], -lane - 1.1, z - 0.3, x[n], lane + 1.1, z);
        m.el(Kind::Column, "column");
        for i in 0..n + 1 {
            for s in [-1.0, 1.0] {
                m.column(k.trim, x[i], s * (lane + 0.9), z, 3.5, 0.44, if k.worth > 0.7 { 2 } else { 0 });
            }
        }
        m.el(Kind::Beam, "architrave");
        for s in [-1.0, 1.0] {
            m.cube(k.trim, x[0] - 0.3, s * (lane + 0.9) - 0.3, z + 3.5, x[n] + 0.3, s * (lane + 0.9) + 0.3, z + 4.1);
        }
        m.el(Kind::Roof, "colonnade roof");
        m.cube(Mat::ClayTile, x[0] - 0.5, -lane - 1.5, z + 4.1, x[n] + 0.5, lane + 1.5, z + 4.35);
        let s = m.space("colonnade", x[0], -lane - 0.9, x[n], lane + 0.9, 3.5, 0.0, false);
        m.spaces[s].exit = true;
        m.place(0.0, 0.0, 0.0, 0.0);
        return;
    }

    // Under a bridge: the columns that carry it, and the arches between them.
    if w.low > 0 {
        let z = level(0);
        m.storey = 0;
        m.el(Kind::Column, "pier");
        for i in 0..n + 1 {
            m.cube(kin(0).foot, x[i] - 0.6, -1.0, z - 1.4, x[i] + 0.6, 1.0, level(w.low));
        }
    }

    let mut rooms: Vec<usize> = vec![NONE; pieces.len()];
    for f in w.low..w.top {
        m.storey = f as i32;
        let z = level(f);
        m.stand_on(z);
        while m.storeys.len() <= f {
            let at = m.storeys.len();
            m.storeys.push(Storey { level: BASE + at as f64 * RISE, height: RISE });
        }
        let k = kin(f);
        let deep_s = w.south;
        let deep_n = w.north;
        let y0 = -lane - deep_s;
        let y1 = lane + deep_n;

        // Floors and the ceiling over them.
        let mut holes: Vec<[f64; 4]> = Vec::new();
        for i in 0..n {
            if core[i] && deep_n > 2.4 && f > w.low {
                holes.push([x[i] + 0.1, lane, x[i] + SHAFT, lane + min(deep_n, 3.2)]);
            }
        }
        for h in holes.iter() {
            m.void(h);
        }
        m.el(Kind::Slab, "floor slab");
        deck(m, Mat::Concrete, [x[0], y0, x[n], y1], z - if f > w.low { SLAB } else { 0.32 }, z - 0.02, &holes);
        m.el(Kind::Slab, "floor finish");
        let fin = if w.mix.worth() > 0.7 { Mat::FloorStone } else { Mat::FloorWood };
        deck(m, fin, [x[0], y0, x[n], y1], z - 0.02, z, &holes);
        if b != SHELL {
            m.el(Kind::Slab, "ceiling");
            deck(m, Mat::Ceiling, [x[0], y0, x[n], y1], z + clear - 0.015, z + clear, &holes);
        }

        // The corridor, bay by bay, with a door at each end of the wing.
        let hall = m.space("corridor", x[0], -lane, x[n], lane, clear, 0.0, false);
        m.check("corridor.width", 2.0 * lane - 0.16, 1.118, false);
        m.spaces[hall].exit = f == 0;

        // The rooms of this storey.
        for (pi, p) in pieces.iter().enumerate() {
            if p.f != f {
                continue;
            }
            let side = p.side;
            let d = if side == 0 { deep_s } else { deep_n };
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let yof = |v: f64| sign * (lane + v);
            let (a, e) = (x[p.a], x[p.b + 1]);
            let rect = |u0: f64, u1: f64, v0: f64, v1: f64| {
                [u0, min(yof(v0), yof(v1)), u1, max(yof(v0), yof(v1))]
            };
            let high = if p.high == 2 { clear + RISE } else { clear };
            let look = k.look;
            let worth = w.mix.worth();
            let mut mates = Vec::new();
            if w.mix.2 > 0.18 && KINS[w.mix.0].look != KINS[w.mix.1].look {
                mates = vec![(KINS[w.mix.0].look, 1.0 - w.mix.2), (KINS[w.mix.1].look, w.mix.2)];
            }
            let west = p.a == 0;
            let east = p.b + 1 == n;
            let out = |front: bool| if side == 0 { [front, east, false, west] } else { [false, east, front, west] };
            match p.cell {
                Cell::Open => {}
                Cell::Core => {
                    let r = rect(a, a + SHAFT, 0.0, min(d, 3.2));
                    let s = m.space("exit stair", r[0], r[1], r[2], r[3], clear, 0.0, false);
                    m.spaces[s].exit = true;
                    rooms[pi] = s;
                    way(m, hall, s, a + SHAFT / 2.0, yof(0.0), 1.12);
                    thin(m, p2(a, yof(0.0)), p2(a + SHAFT, yof(0.0)), z, clear, &[door(SHAFT / 2.0, 1.12, 2.1)]);
                    firm(m, p2(a, yof(0.0)), p2(a, yof(min(d, 3.2))), z, clear, &[]);
                    firm(m, p2(a + SHAFT, yof(0.0)), p2(a + SHAFT, yof(min(d, 3.2))), z, clear, &[]);
                    if f + 1 < w.top {
                        m.exit_stair(a + 0.2, yof(0.14) * if side == 0 { 1.0 } else { 1.0 }, z, RISE, 1.2, false);
                    }
                    if w.top - w.low > 4 {
                        m.lift(a + SHAFT + 0.05, yof(0.0), z - if f > w.low { SLAB } else { 0.0 }, RISE, side == 1, f == w.low);
                        m.check("lift.car", 1.4, 1.37, false);
                    }
                }
                Cell::Lobby => {
                    let r = rect(a, e, 0.0, d);
                    let s = m.space("lobby", r[0], r[1], r[2], r[3], clear, 18.58, false);
                    rooms[pi] = s;
                    let q = (a + e) / 2.0;
                    way(m, s, hall, q, yof(0.0), 2.4);
                    way(m, s, OUTSIDE, q, yof(d), 1.6);
                    m.spaces[s].exit = true;
                    thin(m, p2(a, yof(0.0)), p2(e, yof(0.0)), z, clear, &[void(q - a, 2.4, 0.0, 2.6, Top::Flat)]);
                    site.gate = site.gate.or(Some(m.world(p2(q, yof(d)))));
                    m.spot("door", p2(q, yof(d)), p2(0.0, sign));
                    site.fits.push(Fit {
                        name: "lobby", storey: f, r, z, h: clear, out: out(true),
                        ways: vec![(false, yof(0.0), q, 2.4), (false, yof(d), q, 1.6)],
                        look, worth, mates: mates.clone(),
                    });
                }
                Cell::Room(name) => {
                    let r = rect(a, e, 0.0, d);
                    let s = m.space(name, r[0], r[1], r[2], r[3], high, load(name), lived(name));
                    rooms[pi] = s;
                    let q = a + l / 2.0;
                    let wide = if p.high == 2 || p.b > p.a { 1.5 } else { 1.0 };
                    way(m, s, hall, q, yof(0.0), wide);
                    let mut opens = vec![door(q - a, wide, 2.1)];
                    let mut ways = vec![(false, yof(0.0), q, wide)];
                    if e - a > 1.6 * l {
                        let q2 = e - l / 2.0;
                        way(m, s, hall, q2, yof(0.0), 1.0);
                        opens.push(door(q2 - a, 1.0, 2.1));
                        ways.push((false, yof(0.0), q2, 1.0));
                    }
                    thin(m, p2(a, yof(0.0)), p2(e, yof(0.0)), z, clear, &opens);
                    m.check("room.area", (e - a) * d, 6.5, false);
                    m.check("room.height", high - 0.1, 2.134, false);
                    site.fits.push(Fit { name, storey: f, r, z, h: high, out: out(true), ways, look, worth, mates: mates.clone() });
                    if p.high == 2 && b == FULL {
                        // A gallery looks down into the room from above.
                        m.el(Kind::Railing, "gallery guard");
                        m.rail(if worth > 0.7 { Mat::Bronze } else { Mat::DarkMetal },
                            p2(a + 0.1, yof(1.7)), p2(e - 0.1, yof(1.7)), z + RISE, 1.1, 0.11);
                        m.check("guard.height", 1.1, 1.067, false);
                    }
                }
                Cell::Pair(p0, p1) => {
                    let xm = (a + e) / 2.0;
                    for (name, u0, u1) in [(p0, a, xm), (p1, xm, e)] {
                        let r = rect(u0, u1, 0.0, d);
                        let s = m.space(name, r[0], r[1], r[2], r[3], clear, load(name), lived(name));
                        let q = (u0 + u1) / 2.0;
                        way(m, s, hall, q, yof(0.0), 0.92);
                        thin(m, p2(u0, yof(0.0)), p2(u1, yof(0.0)), z, clear, &[door(q - u0, 0.92, 2.1)]);
                        site.fits.push(Fit { name, storey: f, r, z, h: clear, out: out(true), ways: vec![(false, yof(0.0), q, 0.92)], look, worth, mates: mates.clone() });
                        if rooms[pi] == NONE {
                            rooms[pi] = s;
                        }
                    }
                    thin(m, p2(xm, yof(0.0)), p2(xm, yof(d)), z, clear, &[]);
                }
                Cell::Suite(bed, bath) => {
                    let deep = 2.4;
                    let (xa, xb) = (a + 2.2, a + 4.8);
                    let entry = m.space("hall", a, min(yof(0.0), yof(deep)), xa, max(yof(0.0), yof(deep)), clear, 0.0, false);
                    let rb = rect(xa, xb, 0.0, deep);
                    let wet = m.space(bath, rb[0], rb[1], rb[2], rb[3], clear, 0.0, false);
                    let rw = rect(xb, e, 0.0, deep);
                    let robe = m.space("wardrobe", rw[0], rw[1], rw[2], rw[3], clear, 0.0, false);
                    let r = rect(a, e, deep, d);
                    let s = m.space(bed, r[0], r[1], r[2], r[3], clear, 18.58, true);
                    rooms[pi] = s;
                    let q = a + 1.4;
                    way(m, entry, hall, q, yof(0.0), 0.95);
                    way(m, s, entry, q, yof(deep), 0.95);
                    way(m, wet, entry, xa, yof(deep / 2.0), 0.92);
                    let qr = (xb + e) / 2.0;
                    way(m, robe, s, qr, yof(deep), 0.92);
                    thin(m, p2(a, yof(0.0)), p2(e, yof(0.0)), z, clear, &[door(q - a, 0.95, 2.1)]);
                    thin(m, p2(a, yof(deep)), p2(e, yof(deep)), z, clear, &[door(q - a, 0.95, 2.1), door(qr - a, 0.92, 2.1)]);
                    thin(m, p2(xa, yof(0.0)), p2(xa, yof(deep)), z, clear, &[door(deep / 2.0, 0.92, 2.1)]);
                    thin(m, p2(xb, yof(0.0)), p2(xb, yof(deep)), z, clear, &[]);
                    site.fits.push(Fit { name: bed, storey: f, r, z, h: clear, out: out(true), ways: vec![(false, yof(deep), q, 0.95), (false, yof(deep), qr, 0.92)], look, worth, mates: mates.clone() });
                    site.fits.push(Fit { name: bath, storey: f, r: rb, z, h: clear, out: [false; 4], ways: vec![(true, xa, yof(deep / 2.0), 0.92)], look, worth, mates: Vec::new() });
                }
                Cell::Flat(beds) => {
                    // A whole apartment: a hall off the corridor, a kitchen
                    // and a bathroom behind it, a living room on the front,
                    // and the bedrooms beside it.
                    let deep = 2.5;
                    let third = (e - a) / 3.0;
                    let hall_r = rect(a, a + third, 0.0, deep);
                    let own = m.space("hall", hall_r[0], hall_r[1], hall_r[2], hall_r[3], clear, 0.0, false);
                    rooms[pi] = own;
                    let q = a + third / 2.0;
                    way(m, own, hall, q, yof(0.0), 1.0);
                    thin(m, p2(a, yof(0.0)), p2(e, yof(0.0)), z, clear, &[door(q - a, 1.0, 2.1)]);
                    let kr = rect(a + third, a + 2.0 * third, 0.0, deep);
                    let kit = m.space("kitchen", kr[0], kr[1], kr[2], kr[3], clear, 18.58, true);
                    way(m, kit, own, a + third, yof(deep / 2.0), 0.92);
                    let br = rect(a + 2.0 * third, e, 0.0, deep);
                    let bat = m.space("bathroom", br[0], br[1], br[2], br[3], clear, 0.0, false);
                    way(m, bat, own, a + 2.0 * third, yof(deep / 2.0), 0.85);
                    thin(m, p2(a + third, yof(0.0)), p2(a + third, yof(deep)), z, clear, &[door(deep / 2.0, 0.92, 2.1)]);
                    thin(m, p2(a + 2.0 * third, yof(0.0)), p2(a + 2.0 * third, yof(deep)), z, clear, &[door(deep / 2.0, 0.85, 2.1)]);
                    let share = (e - a) / (beds + 1) as f64;
                    let lr = rect(a, a + share, deep, d);
                    let liv = m.space("living room", lr[0], lr[1], lr[2], lr[3], clear, 18.58, true);
                    way(m, liv, own, a + third / 2.0, yof(deep), 1.2);
                    site.fits.push(Fit { name: "living room", storey: f, r: lr, z, h: clear, out: out(true), ways: vec![(false, yof(deep), a + third / 2.0, 1.2)], look, worth, mates: mates.clone() });
                    site.fits.push(Fit { name: "kitchen", storey: f, r: kr, z, h: clear, out: [false; 4], ways: vec![(true, a + third, yof(deep / 2.0), 0.92)], look, worth, mates: Vec::new() });
                    site.fits.push(Fit { name: "bathroom", storey: f, r: br, z, h: clear, out: [false; 4], ways: vec![(true, a + 2.0 * third, yof(deep / 2.0), 0.85)], look, worth, mates: Vec::new() });
                    let mut opens: Vec<Open> = Vec::new();
                    for k in 0..beds {
                        let (u0, u1) = (a + share * (k + 1) as f64, a + share * (k + 2) as f64);
                        let rr = rect(u0, u1, deep, d);
                        let bed = m.space("bedroom", rr[0], rr[1], rr[2], rr[3], clear, 18.58, true);
                        let at = (u0 + u1) / 2.0;
                        way(m, bed, own, at, yof(deep), 0.92);
                        opens.push(door(at - a, 0.92, 2.1));
                        thin(m, p2(u0, yof(deep)), p2(u0, yof(d)), z, clear, &[]);
                        site.fits.push(Fit { name: "bedroom", storey: f, r: rr, z, h: clear, out: out(true), ways: vec![(false, yof(deep), at, 0.92)], look, worth, mates: mates.clone() });
                        let _ = bed;
                    }
                    opens.insert(0, door(a + third / 2.0 - a, 1.2, 2.1));
                    thin(m, p2(a, yof(deep)), p2(e, yof(deep)), z, clear, &opens);
                }
            }
            // The wall to the bay before this one.
            if p.a > 0 && p.cell != Cell::Core {
                thin(m, p2(a, yof(0.0)), p2(a, yof(d)), z, clear, &[]);
            }
        }

        // The walls that face the grounds, with their windows.
        let st = Style { cover: Cover::Flat, ..w.mix.style(f, w.top) };
        m.sash = k.sash;
        for side in 0..2 {
            let d = if side == 0 { deep_s } else { deep_n };
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let yy = sign * (lane + d);
            if d < 0.5 {
                // A bridge or a gallery: glass from floor to ceiling.
                let gl = Style { bay: 2.5, ratio: 0.92, sill: 0.3, head: clear - 0.4, ..st };
                let (a, e) = (p2(x[n], yy), p2(x[0], yy));
                let (a, e) = if side == 0 { (e, a) } else { (a, e) };
                m.el(Kind::CurtainWall, "glass wall");
                if b == SHELL {
                    m.wall(Kind::CurtainWall, Mat::Glass, a, e, z, clear, 0.12, &[]);
                } else {
                    facade(m, &gl, a, e, z, RISE, &[(0.0, w.len, hall)], -1.0, f + 1, f + 1 == w.top, false);
                }
                continue;
            }
            // Which room each stretch of the wall belongs to.
            let mut segs: Vec<(f64, f64, usize)> = Vec::new();
            for (pi, p) in pieces.iter().enumerate() {
                if p.f != f || p.side != side || rooms[pi] == NONE {
                    continue;
                }
                segs.push((x[p.a] - x[0], x[p.b + 1] - x[0], rooms[pi]));
            }
            if segs.is_empty() {
                segs.push((0.0, w.len, NONE));
            }
            for i in 1..segs.len() {
                let mut j = i;
                while j > 0 && segs[j - 1].0 > segs[j].0 {
                    segs.swap(j - 1, j);
                    j -= 1;
                }
            }
            let (a, e) = if side == 0 { (p2(x[0], yy), p2(x[n], yy)) } else { (p2(x[n], yy), p2(x[0], yy)) };
            if side == 1 {
                for s in segs.iter_mut() {
                    let (u0, u1) = (w.len - s.1, w.len - s.0);
                    s.0 = u0;
                    s.1 = u1;
                }
                for i in 1..segs.len() {
                    let mut j = i;
                    while j > 0 && segs[j - 1].0 > segs[j].0 {
                        segs.swap(j - 1, j);
                        j -= 1;
                    }
                }
            }
            let entry = -1.0;
            if b == SHELL {
                // A box with one window to a bay: twelve triangles for the
                // wall and two for each opening, and the plan lines in full.
                let mut opens: Vec<Open> = Vec::new();
                for i in 0..n {
                    let u = (i as f64 + 0.5) * l;
                    opens.push(window(u, min(2.4, l * st.ratio), st.sill, st.head));
                }
                m.wall(Kind::Wall, k.wall, a, e, z, RISE, 0.4, &opens);
                for s in segs.iter() {
                    if s.2 < NONE {
                        let wide = min(2.4, l * st.ratio) * max(1.0, ((s.1 - s.0) / l).floor());
                        m.spaces[s.2].glazing += wide * (st.head - st.sill);
                    }
                }
            } else if w.loggia && f == w.low && d > 4.0 {
                // By the water the ground storey opens as a loggia.
                m.el(Kind::Column, "loggia column");
                for i in 0..n + 1 {
                    m.column(k.trim, x[i], yy, z, clear - 0.3, 0.42, if k.worth > 0.7 { 2 } else { 0 });
                }
                m.el(Kind::Beam, "loggia beam");
                m.cube(k.trim, x[0] - 0.3, yy - 0.3, z + clear - 0.3, x[n] + 0.3, yy + 0.3, z + clear);
                for s in segs.iter() {
                    if s.2 < NONE {
                        m.spaces[s.2].glazing += (s.1 - s.0) * 2.4;
                    }
                }
            } else {
                let arc = if w.arcade && f == w.low {
                    Style { ratio: 0.82, sill: 0.1, head: clear - 0.5, top: Top::Round, ..st }
                } else {
                    st
                };
                facade(m, &arc, a, e, z, RISE, &segs, entry, f + 1, f + 1 == w.top, false);
            }
            // The ends of the wing.
            for (i, xx) in [(0usize, x[0]), (n, x[n])] {
                let _ = i;
                let (p, q) = if xx < 0.0 { (p2(xx, yy), p2(xx, sign * lane)) } else { (p2(xx, sign * lane), p2(xx, yy)) };
                if b == SHELL {
                    m.wall(Kind::Wall, k.wall, p, q, z, RISE, 0.4, &[]);
                } else {
                    m.wall(Kind::Wall, k.wall, p, q, z, RISE, 0.4, &[]);
                }
            }
        }

        // The rib on every bay line, from a steel fin to a stone buttress.
        if b != SHELL && k.rib.0 > 0.05 {
            m.el(Kind::Ornament, "rib");
            for i in 0..n + 1 {
                for (yy, dy) in [(y0, -k.rib.1), (y1, k.rib.1)] {
                    m.cube(k.trim, x[i] - k.rib.0 / 2.0, min(yy, yy + dy), z, x[i] + k.rib.0 / 2.0, max(yy, yy + dy), z + RISE);
                }
            }
        }
    }

    // The roof.
    let top = level(w.top);
    let k = kin(w.top.saturating_sub(1));
    let y0 = -lane - w.south;
    let y1 = lane + max(w.north, 0.6);
    crown(m, k, w.mix.worth(), [x[0], y0, x[n], y1], top, b, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// What ends a part at the top, in the measure of its style.
fn crown(m: &mut Model, k: &Kin, worth: f64, r: [f64; 4], z: f64, b: u8, rng: &mut Rng) -> f64 {
    let (x0, y0, x1, y1) = (r[0], r[1], r[2], r[3]);
    if b == SHELL {
        // A light roof: one slab and, where the style has a slope, one hip.
        m.el(Kind::Roof, "roof");
        match k.crown {
            HIP | PANTILE | MANSARD | EAVES => {
                let mat = if k.crown == PANTILE { Mat::ClayTile } else if k.crown == MANSARD { Mat::Slate } else { Mat::Concrete };
                return m.hip(mat, x0 - 0.3, y0 - 0.3, x1 + 0.3, y1 + 0.3, z, 0.42, 0.5);
            }
            SONG => {
                m.cube(Mat::Slate, x0 - 1.0, y0 - 1.0, z, x1 + 1.0, y1 + 1.0, z + 0.9);
                return z + 0.9;
            }
            _ => {
                m.cube(Mat::Concrete, x0 - 0.2, y0 - 0.2, z, x1 + 0.2, y1 + 0.2, z + 0.3);
                m.cube(k.wall, x0 - 0.2, y0 - 0.2, z + 0.3, x1 + 0.2, y1 + 0.2, z + 1.1);
                return z + 1.1;
            }
        }
    }
    let st = Style {
        name: "invented", wall: k.wall, trim: k.trim, ground: k.foot, accent: k.trim,
        bay: k.win.0, ratio: k.win.1, sill: k.win.2, head: k.win.3, top: k.win.4,
        across: k.win.5, up: k.win.6, cornice: worth > 0.7,
        cover: match k.crown {
            EAVES => Cover::Eaves,
            HIP => Cover::Hip(Mat::ClayTile, 0.45),
            PANTILE => Cover::Hip(Mat::ClayTile, 0.38),
            MANSARD => Cover::Mansard,
            SONG => Cover::Song,
            _ => Cover::Flat,
        },
        ..style("international")
    };
    let t = put_roof(m, &st, x0, y0, x1, y1, z);
    match k.crown {
        MERLONS => {
            m.el(Kind::Ornament, "merlons");
            let step = 1.5;
            for (a, b, along_x) in [(x0, x1, true), (y0, y1, false)] {
                let n = max(2.0, ((b - a) / step).floor()) as usize;
                for i in 0..n {
                    if i % 2 == 1 {
                        continue;
                    }
                    let u0 = lerp(a, b, i as f64 / n as f64);
                    let u1 = lerp(a, b, (i as f64 + 1.0) / n as f64);
                    for s in 0..2 {
                        let v = if s == 0 { if along_x { y0 } else { x0 } } else if along_x { y1 } else { x1 };
                        if along_x {
                            m.cube(k.wall, u0, v - 0.3, t, u1, v + 0.3, t + 0.9);
                        } else {
                            m.cube(k.wall, v - 0.3, u0, t + 0.0, v + 0.3, u1, t + 0.9);
                        }
                    }
                }
            }
            return t + 0.9;
        }
        SPIRE => {
            m.el(Kind::Roof, "spire");
            let cx = (x0 + x1) / 2.0;
            let cy = (y0 + y1) / 2.0;
            let rr = min(x1 - x0, y1 - y0) / 2.0;
            let h = rr * rng.range(2.2, 3.6);
            m.lathe(Mat::Slate, cx, cy, &[(rr, 0.0), (rr * 0.55, h * 0.4), (0.0, h)], 10, 0.0, TAU, 1);
            return t + h;
        }
        CROWN => {
            m.el(Kind::Ornament, "crown");
            let mut zz = t;
            let (mut a, mut b) = (x0, x1);
            let (mut c, mut d) = (y0, y1);
            for i in 0..4 {
                let k0 = 0.14 + 0.05 * i as f64;
                let (dx, dy) = ((b - a) * k0, (d - c) * k0);
                a += dx;
                b -= dx;
                c += dy;
                d -= dy;
                if b - a < 1.4 || d - c < 1.4 {
                    break;
                }
                let h = 1.6 - 0.22 * i as f64;
                m.cube(k.trim, a, c, zz, b, d, zz + h);
                zz += h;
            }
            return zz;
        }
        DOME => {
            let cx = (x0 + x1) / 2.0;
            let cy = (y0 + y1) / 2.0;
            let rr = min(x1 - x0, y1 - y0) / 2.0 * 0.8;
            if rr > 2.0 {
                m.el(Kind::Vault, "dome");
                m.drum(k.wall, cx, cy, rr + 0.3, t, t + rr * 0.35, 20);
                return m.dome(if k.worth > 0.8 { Mat::Gold } else { Mat::GlazedTile }, cx, cy, t + rr * 0.35, rr, 0.6, 20);
            }
            return t;
        }
        _ => {}
    }
    t
}

/// Raises one node: a hall, a court, a tower, a pavilion or a winter garden.
fn raise_node(m: &mut Model, nd: &Node, site: &mut Site, rng: &mut Rng) {
    let b = band(site, nd.at, m);
    set_band(m, b);
    let list = plan_node(nd);
    let clear = RISE - SLAB;
    let level = |f: usize| nd.foot + BASE + f as f64 * RISE;
    m.place(nd.at.x, nd.at.y, 0.0, nd.turn);
    let kin = |f: usize| &KINS[nd.mix.wears(f, nd.top)];
    let worth = nd.mix.worth();
    let (hx, hy) = (nd.hx, nd.hy);
    // The open middle of a court, kept at the width that a court needs.
    let court = if nd.sort == Sort::Court {
        let w = min(hx, hy) * 2.0 - 2.0 * min(hx, hy) * 0.55;
        max(GAP, w)
    } else {
        0.0
    };
    let (cx, cy) = (court / 2.0, court / 2.0);

    for f in 0..nd.top {
        m.storey = f as i32;
        let z = level(f);
        m.stand_on(z);
        while m.storeys.len() <= f {
            let at = m.storeys.len();
            m.storeys.push(Storey { level: BASE + at as f64 * RISE, height: RISE });
        }
        let k = kin(f);
        let tall = nd.sort == Sort::Heart || nd.sort == Sort::Hall || nd.sort == Sort::Garden;
        // Floors. A court is open in the middle, and so is a hall of two
        // storeys above the ground.
        let mut holes: Vec<[f64; 4]> = Vec::new();
        if nd.sort == Sort::Court {
            holes.push([-cx, -cy, cx, cy]);
        }
        if tall && f == 1 {
            let (a, c) = (hx * 0.52, hy * 0.52);
            holes.push([-a, -c, a, c]);
            m.void(&[-a, -c, a, c]);
        }
        m.el(Kind::Slab, "floor slab");
        deck(m, Mat::Concrete, [-hx, -hy, hx, hy], z - if f > 0 { SLAB } else { 0.32 }, z - 0.02, &holes);
        m.el(Kind::Slab, "floor finish");
        deck(m, if worth > 0.7 { Mat::FloorStone } else { Mat::FloorWood }, [-hx, -hy, hx, hy], z - 0.02, z, &holes);

        // The hall itself, or the ring round the court.
        let hall = if nd.sort == Sort::Court {
            let s = m.space("corridor", -hx + 0.2, -cy, -cx, cy, clear, 0.0, false);
            m.spaces[s].exit = f == 0;
            // The walk round the court, as four stretches that join.
            let others = [
                m.space("corridor", cx, -cy, hx - 0.2, cy, clear, 0.0, false),
                m.space("corridor", -hx + 0.2, -hy + 0.2, hx - 0.2, -cy, clear, 0.0, false),
                m.space("corridor", -hx + 0.2, cy, hx - 0.2, hy - 0.2, clear, 0.0, false),
            ];
            for o in others {
                m.link(s, o, -cx - 0.1, 0.0, 2.0);
            }
            m.link(others[0], others[1], cx + 0.1, -cy - 0.1, 2.0);
            m.link(others[0], others[2], cx + 0.1, cy + 0.1, 2.0);
            m.check("plan.sthlm.court", court, 12.0, false);
            s
        } else if nd.sort == Sort::Garden {
            let s = m.space("winter garden", -hx + 0.3, -hy + 0.3, hx - 0.3, hy - 0.3, clear * 2.0, 1.4, true);
            m.spaces[s].exit = true;
            s
        } else {
            let name = if f == 0 && tall { if nd.sort == Sort::Heart { "great hall" } else { "hall" } } else { "corridor" };
            let (a, c) = if f == 0 && tall { (hx * 0.52, hy * 0.52) } else { (min(hx * 0.52, WAY), min(hy * 0.52, WAY)) };
            let s = m.space(name, -a, -c, a, c, if f == 0 && tall { clear + RISE } else { clear }, 1.4, false);
            m.spaces[s].exit = f == 0;
            if f == 0 && tall {
                m.spot("door", p2(0.0, -hy), p2(0.0, -1.0));
                site.gate = site.gate.or(Some(m.world(p2(0.0, -hy))));
                m.link(s, OUTSIDE, 0.0, -hy, 2.2);
                site.fits.push(Fit {
                    name, storey: f, r: [-a, -c, a, c], z, h: clear + RISE, out: [false; 4],
                    ways: vec![(false, -c, 0.0, 2.2)], look: k.look, worth, mates: Vec::new(),
                });
            }
            s
        };

        // The rooms of this storey, set round the hall.
        let mine: Vec<&(&'static str, usize, usize)> = list.iter().filter(|r| r.1 == f).collect();
        let count = mine.len();
        if count > 0 && nd.sort != Sort::Garden {
            // Four sides, and the rooms shared out between them.
            let (ix, iy) = if nd.sort == Sort::Court { (cx, cy) } else {
                let (a, c) = if f == 0 && tall { (hx * 0.52, hy * 0.52) } else { (min(hx * 0.52, WAY), min(hy * 0.52, WAY)) };
                (a, c)
            };
            let mut at = 0;
            for side in 0..4 {
                let here = (count + 3 - side) / 4;
                if here == 0 {
                    continue;
                }
                for j in 0..here {
                    if at >= count {
                        break;
                    }
                    let (name, _, high) = *mine[at];
                    at += 1;
                    let t0 = j as f64 / here as f64;
                    let t1 = (j + 1) as f64 / here as f64;
                    let r = match side {
                        0 => [lerp(-hx + 0.2, hx - 0.2, t0), -hy + 0.2, lerp(-hx + 0.2, hx - 0.2, t1), -iy],
                        1 => [ix, lerp(-iy, iy, t0), hx - 0.2, lerp(-iy, iy, t1)],
                        2 => [lerp(-hx + 0.2, hx - 0.2, t0), iy, lerp(-hx + 0.2, hx - 0.2, t1), hy - 0.2],
                        _ => [-hx + 0.2, lerp(-iy, iy, t0), -ix, lerp(-iy, iy, t1)],
                    };
                    if r[2] - r[0] < 1.8 || r[3] - r[1] < 1.8 {
                        continue;
                    }
                    let h = if high == 2 { clear + RISE } else { clear };
                    let s = m.space(name, r[0], r[1], r[2], r[3], h, load(name), lived(name));
                    // The way in, from the hall or the walk round the court.
                    let (dx, dy, along) = match side {
                        0 => ((r[0] + r[2]) / 2.0, r[3], true),
                        1 => (r[0], (r[1] + r[3]) / 2.0, false),
                        2 => ((r[0] + r[2]) / 2.0, r[1], true),
                        _ => (r[2], (r[1] + r[3]) / 2.0, false),
                    };
                    way(m, s, hall, dx, dy, 1.0);
                    let (wa, wb) = if along { (p2(r[0], dy), p2(r[2], dy)) } else { (p2(dx, r[1]), p2(dx, r[3])) };
                    let off = if along { dx - min(wa.x, wb.x) } else { dy - min(wa.y, wb.y) };
                    thin(m, wa, wb, z, clear, &[door(off, 1.0, 2.1)]);
                    m.check("room.area", (r[2] - r[0]) * (r[3] - r[1]), 6.5, false);
                    let outs = match side {
                        0 => [true, false, false, false],
                        1 => [false, true, false, false],
                        2 => [false, false, true, false],
                        _ => [false, false, false, true],
                    };
                    site.fits.push(Fit {
                        name, storey: f, r, z, h, out: outs,
                        ways: vec![(!along, if along { dy } else { dx }, if along { dx } else { dy }, 1.0)],
                        look: k.look, worth, mates: Vec::new(),
                    });
                }
            }
        }

        // Stair and lift.
        if nd.top > 1 {
            let (sx, sy) = (hx - 0.3 - SHAFT, -hy + 0.3);
            let s = m.space("exit stair", sx, sy, sx + SHAFT, sy + 3.0, clear, 0.0, false);
            m.spaces[s].exit = true;
            way(m, hall, s, sx + SHAFT / 2.0, sy + 3.0, 1.12);
            if f + 1 < nd.top {
                m.exit_stair(sx + 0.2, sy + 0.14, z, RISE, 1.2, false);
            }
            // Above a height the stair is not enough: a lift serves the top.
            if nd.lift {
                m.lift(sx - LIFT - 0.1, sy, z - if f > 0 { SLAB } else { 0.0 }, RISE, false, f == 0);
                m.check("lift.car", 1.4, 1.37, false);
            }
        }

        // The walls that face the grounds.
        let st = Style { cover: Cover::Flat, ..nd.mix.style(f, nd.top) };
        m.sash = k.sash;
        let c = [p2(-hx, -hy), p2(hx, -hy), p2(hx, hy), p2(-hx, hy)];
        for i in 0..4 {
            let (a, e) = (c[i], c[(i + 1) % 4]);
            let wide = dist2(a, e);
            if nd.sort == Sort::Garden {
                m.el(Kind::CurtainWall, "glass wall");
                let gl = Style { bay: 2.6, ratio: 0.94, sill: 0.2, head: clear * 2.0 - 0.5, ..st };
                facade(m, &gl, a, e, z, RISE * 2.0, &[(0.0, wide, hall)], -1.0, f + 1, true, false);
                continue;
            }
            if b == SHELL {
                let n = max(1.0, (wide / st.bay).floor()) as usize;
                let mut opens: Vec<Open> = Vec::new();
                for j in 0..n {
                    opens.push(window((j as f64 + 0.5) * wide / n as f64, min(2.2, st.bay * st.ratio), st.sill, st.head));
                }
                m.wall(Kind::Wall, k.wall, a, e, z, RISE, 0.4, &opens);
            } else {
                facade(m, &st, a, e, z, RISE, &[(0.0, wide, NONE)], -1.0, f + 1, f + 1 == nd.top, false);
            }
        }
    }
    let top = level(nd.top);
    let k = kin(nd.top.saturating_sub(1));
    if nd.sort == Sort::Garden {
        m.el(Kind::Roof, "glass roof");
        m.cube(Mat::Glass, -hx, -hy, nd.foot + BASE + 2.0 * RISE, hx, hy, nd.foot + BASE + 2.0 * RISE + 0.1);
    } else {
        crown(m, k, worth, [-hx, -hy, hx, hy], top, b, rng);
    }
    m.place(0.0, 0.0, 0.0, 0.0);
}

// --------------------------------------------------------- walks and facts

/// The walking graph read back from the model: a room, its middle, and which
/// doors lead out of it. Nothing of how the house was made is used here.
struct Walk {
    near: Vec<Vec<(usize, u32)>>,
    mid: Vec<V2>,
}

fn walking(m: &Model) -> Walk {
    let n = m.spaces.len();
    let mid: Vec<V2> = m
        .spaces
        .iter()
        .map(|s| {
            let mut p = p2(0.0, 0.0);
            for c in s.corners.iter() {
                p.x += c.x / 4.0;
                p.y += c.y / 4.0;
            }
            p
        })
        .collect();
    let mut near: Vec<Vec<(usize, u32)>> = (0..n + 1).map(|_| Vec::new()).collect();
    for d in m.doors.iter() {
        let a = if d.a >= n { n } else { d.a };
        let b = if d.b >= n { n } else { d.b };
        if a == b {
            continue;
        }
        let pa = if a == n { d.at } else { mid[a] };
        let pb = if b == n { d.at } else { mid[b] };
        // A walk from room to room goes by the door between them.
        let w = ((dist2(pa, d.at) + dist2(d.at, pb)) * 100.0) as u32 + 1;
        near[a].push((b, w));
        near[b].push((a, w));
    }
    Walk { near, mid }
}

/// The walking distance from a set of rooms to every room, in centimetres.
fn spread(w: &Walk, from: &[usize]) -> Vec<u32> {
    let n = w.near.len();
    let mut best = vec![u32::MAX; n];
    // A queue sorted by distance, kept small by only pushing what improves.
    let mut heap: Vec<(u32, usize)> = Vec::new();
    for f in from.iter() {
        if *f < n {
            best[*f] = 0;
            heap.push((0, *f));
        }
    }
    while let Some(k) = pop(&mut heap) {
        let (d, i) = k;
        if d > best[i] {
            continue;
        }
        for (j, e) in w.near[i].iter() {
            let q = d.saturating_add(*e);
            if q < best[*j] {
                best[*j] = q;
                push(&mut heap, (q, *j));
            }
        }
    }
    best
}

/// A heap of the smallest first, written out because the engine takes no
/// libraries beyond the language itself.
fn push(heap: &mut Vec<(u32, usize)>, v: (u32, usize)) {
    heap.push(v);
    let mut i = heap.len() - 1;
    while i > 0 {
        let p = (i - 1) / 2;
        if heap[p].0 <= heap[i].0 {
            break;
        }
        heap.swap(p, i);
        i = p;
    }
}

fn pop(heap: &mut Vec<(u32, usize)>) -> Option<(u32, usize)> {
    if heap.is_empty() {
        return None;
    }
    let last = heap.len() - 1;
    heap.swap(0, last);
    let out = heap.pop();
    let n = heap.len();
    let mut i = 0;
    loop {
        let (l, r) = (2 * i + 1, 2 * i + 2);
        let mut s = i;
        if l < n && heap[l].0 < heap[s].0 {
            s = l;
        }
        if r < n && heap[r].0 < heap[s].0 {
            s = r;
        }
        if s == i {
            break;
        }
        heap.swap(i, s);
        i = s;
    }
    out
}

/// Rooms whose name holds one of these words.
fn named(m: &Model, words: &[&str]) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, s) in m.spaces.iter().enumerate() {
        if words.iter().any(|w| s.name.contains(w)) {
            out.push(i);
        }
    }
    out
}

/// What somebody who lives there would ask, measured on the finished model.
fn tests(m: &mut Model, web: &Web, want: usize) {
    let w = walking(m);
    let n = m.spaces.len();
    let homes: Vec<usize> = (0..n).filter(|i| m.spaces[*i].habitable && is_room(&m.spaces[*i].name)).collect();
    let rooms = (0..n).filter(|i| is_room(&m.spaces[*i].name)).count();
    let outside = n;

    let mut list: Vec<(&str, bool)> = Vec::new();
    let mut said: Vec<String> = Vec::new();

    // Everyday walks: how far it is to the nearest of each thing.
    let errands: [(&str, &[&str], f64); 6] = [
        ("kitchen", &["kitchen", "scullery", "servery", "kitchen diner"], 120.0),
        ("bath", &["bathroom", "toilet", "plunge bath"], 40.0),
        ("way out", &["lobby", "great hall", "colonnade", "winter garden"], 76.2),
        ("lift", &["lift lobby", "exit stair"], 60.0),
        ("garden", &["winter garden", "orangery", "colonnade"], 200.0),
        ("car", &["garage", "carriage house", "stable"], 400.0),
    ];
    for (what, words, bound) in errands.iter() {
        let from = named(m, words);
        if from.is_empty() {
            said.push(format!("no {} at all", what));
            list.push(("Every room has every errand within reach", false));
            continue;
        }
        let d = spread(&w, &from);
        let mut worst = 0u32;
        let mut unreached = 0;
        for i in homes.iter() {
            if d[*i] == u32::MAX {
                unreached += 1;
            } else {
                worst = worst.max(d[*i]);
            }
        }
        let far = worst as f64 / 100.0;
        said.push(format!("{} at most {:.0} m away{}", what, far, if unreached > 0 { format!(", {} rooms never", unreached) } else { String::new() }));
        list.push((if *what == "way out" { "A way out is within 76 m of every room" } else { "Every errand is within reach of every room" }, unreached == 0 && far <= *bound));
    }

    // Reachable from outside.
    let out = spread(&w, &[outside]);
    let lost = (0..n).filter(|i| out[*i] == u32::MAX).count();
    list.push(("Every room can be reached from the grounds", lost == 0));
    m.check("exit.connected", if n == 0 { 1.0 } else { (n - lost) as f64 / n as f64 }, 1.0, false);

    // The longest walk in the house, from the front door.
    let mut longest = 0u32;
    let mut at = 0usize;
    for i in 0..n {
        if out[i] != u32::MAX && out[i] > longest {
            longest = out[i];
            at = i;
        }
    }

    // Two ways from every storey: every room on a storey above the ground
    // reaches at least two different exit stairs.
    let mut ways_ok = true;
    let stairs: Vec<usize> = named(m, &["exit stair"]);
    if !stairs.is_empty() {
        let mut reach: Vec<usize> = vec![0; n];
        for s in stairs.iter() {
            let d = spread(&w, &[*s]);
            for i in 0..n {
                if d[i] != u32::MAX && d[i] < 12_000 {
                    reach[i] += 1;
                }
            }
        }
        for i in 0..n {
            if m.spaces[i].storey > 0 && m.spaces[i].habitable && reach[i] < 2 {
                ways_ok = false;
            }
        }
    } else {
        ways_ok = false;
    }
    list.push(("Two ways lead down from every storey", ways_ok));

    // No two wings share ground.
    let mut clash = 0;
    for i in 0..web.spans.len() {
        let bi = web.span_box(i);
        for j in i + 1..web.spans.len() {
            let (a, b) = (&web.spans[i], &web.spans[j]);
            if a.a == b.a || a.a == b.b || a.b == b.a || a.b == b.b {
                continue;
            }
            if a.top <= b.low || b.top <= a.low {
                continue;
            }
            if between(&bi, &web.span_box(j)) < 0.5 {
                clash += 1;
            }
        }
    }
    list.push(("No two wings stand in the same place", clash == 0));

    // Loops: edges less nodes plus one, which is how many ways round there are.
    let cycles = (web.spans.len() + 1).saturating_sub(web.nodes.len());
    list.push(("There is more than one way round", cycles >= 2));
    list.push(("The house holds the rooms that were asked for", rooms >= want));

    let good = list.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, list.len());
    let mut seen: Vec<&str> = Vec::new();
    for t in list.iter() {
        if !t.1 && !seen.contains(&t.0) {
            seen.push(t.0);
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
    m.fact("Everyday walks", said.join(", "));
    m.fact("Rooms", format!("{} named rooms and {} ways between them, {} spaces in all", rooms, n - rooms, n));
    let far_room = if at < n { m.spaces[at].name.clone() } else { String::new() };
    m.fact("Longest walk", format!("{:.0} m from the door to the {}", longest as f64 / 100.0, far_room));
    m.fact("Loops", format!("{} ways round, over {} parts and {} links", cycles, web.nodes.len(), web.spans.len()));
    m.fact("Ways out", format!("{}", m.spaces.iter().filter(|s| s.exit).count()));

    // Rooms by use, the twelve commonest.
    let mut kinds: Vec<(usize, String)> = Vec::new();
    for s in m.spaces.iter() {
        if !is_room(&s.name) {
            continue;
        }
        match kinds.iter().position(|k| k.1 == s.name) {
            Some(i) => kinds[i].0 += 1,
            None => kinds.push((1, s.name.clone())),
        }
    }
    kinds.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let total = kinds.len();
    let head: Vec<String> = kinds.iter().take(14).map(|k| format!("{} {}", k.0, k.1)).collect();
    m.fact("Rooms by use", format!("{} kinds: {}", total, head.join(", ")));
    m.check("exit.travel", longest as f64 / 100.0 / max(1.0, web.nodes.len() as f64), 76.2, true);
}

// ------------------------------------------------------------------ build

/// Builds a mesh of buildings, or a villa of as many rooms as were asked for.
///
/// `want` is the number of named rooms to grow to. `text` may hold
/// `at:<room number>`, `at:<x>,<y>` or `heart`, and says where the full
/// detail goes.
pub fn build(m: &mut Model, want: usize, text: &str, rng: &mut Rng) -> f64 {
    // The site grows with the house: ten thousand rooms need half a kilometre.
    let reach = limit(90.0 + root(want as f64) * 4.6, 110.0, 620.0);
    let field = Field::new(reach, rng);
    let web = grow(&field, want, rng);

    m.cast = true;
    m.lining = Some(Mat::Partition);
    m.leaves = 0;
    m.occ = Occ::House;

    // The ground, the water and the road.
    m.el(Kind::Terrain, "ground");
    let r = reach * 1.35;
    m.drum(Mat::Grass, 0.0, 0.0, r, -0.8, -0.02, 48);
    for (a, b, wid) in field.water.iter() {
        m.el(Kind::Terrain, "water");
        let l = max(dist2(*a, *b), 1e-6);
        let (dx, dy) = ((b.x - a.x) / l, (b.y - a.y) / l);
        let (nx, ny) = (-dy * *wid, dx * *wid);
        m.quad(Mat::Water,
            p3(a.x + nx, a.y + ny, 0.06), p3(b.x + nx, b.y + ny, 0.06),
            p3(b.x - nx, b.y - ny, 0.06), p3(a.x - nx, a.y - ny, 0.06));
    }
    for (a, b, wid) in field.road.iter() {
        m.el(Kind::Road, "drive");
        let l = max(dist2(*a, *b), 1e-6);
        let (dx, dy) = ((b.x - a.x) / l, (b.y - a.y) / l);
        let (nx, ny) = (-dy * *wid, dx * *wid);
        m.quad(Mat::Asphalt,
            p3(a.x + nx, a.y + ny, 0.04), p3(b.x + nx, b.y + ny, 0.04),
            p3(b.x - nx, b.y - ny, 0.04), p3(a.x - nx, a.y - ny, 0.04));
    }

    // Where the full detail goes. A room number is read after a first,
    // room-only pass, because only then is it known where room N stands.
    let mut focus = field.heart;
    let mut asked_room = usize::MAX;
    for word in text.split(',') {
        let w = word.trim();
        if let Some(v) = w.strip_prefix("at:") {
            if let Some((a, b)) = v.split_once(':') {
                let (x, y) = (a.trim().parse::<f64>().unwrap_or(0.0), b.trim().parse::<f64>().unwrap_or(0.0));
                focus = p2(x, y);
            } else if let Ok(k) = v.trim().parse::<usize>() {
                asked_room = k;
            }
        }
    }
    if asked_room != usize::MAX {
        // Count the rooms part by part, in the order they will be laid out,
        // and take the middle of the part that holds the one asked for.
        let mut seen = 0usize;
        let mut found = false;
        for (i, nd) in web.nodes.iter().enumerate() {
            let k = node_rooms(nd);
            if !found && asked_room < seen + k {
                focus = nd.at;
                found = true;
            }
            seen += k;
            let _ = i;
        }
        for sp in web.spans.iter() {
            let k = span_rooms(sp);
            if !found && asked_room < seen + k {
                focus = sp.mid;
                found = true;
            }
            seen += k;
        }
    }

    let mut site = Site {
        focus,
        near: 62.0,
        mid: 190.0,
        spent: 0,
        budget: 3_400_000,
        fits: Vec::new(),
        gate: None,
    };

    for nd in web.nodes.iter() {
        raise_node(m, nd, &mut site, rng);
    }
    for sp in web.spans.iter() {
        raise_span(m, sp, &mut site, rng);
    }
    set_band(m, FULL);
    m.place(0.0, 0.0, 0.0, 0.0);

    // Trees in the courts and along the water, few and far apart, and only
    // near the focus, where somebody can see them.
    m.leaves = 0;
    m.el(Kind::Tree, "tree");
    let mut tr = Rng::new(field.seed ^ 0x7EE5);
    for _ in 0..240 {
        let a = tr.range(0.0, TAU);
        let d = reach * root(tr.unit()) * 1.2;
        let p = p2(d * cos(a), d * sin(a));
        if field.drowned(p) || field.on_road(p) || dist2(p, focus) > 230.0 {
            continue;
        }
        let near = web.nodes.iter().any(|n| between(&Box2::new(p, 1.0, 1.0, 0.0), &Box2::new(n.at, n.hx, n.hy, n.turn)) < 3.5)
            || (0..web.spans.len()).any(|i| between(&Box2::new(p, 1.0, 1.0, 0.0), &web.span_box(i)) < 3.5);
        if near {
            continue;
        }
        let h = tr.range(7.0, 16.0);
        m.tree(p.x, p.y, 0.0, h, 0, &mut tr);
    }

    // Furniture, in the rooms near the focus only, and at most this many, so
    // that the walk through the house stays quick.
    if !m.bare {
        let mut done = 0;
        let all = site.fits.len();
        let mut fits: Vec<usize> = (0..all).collect();
        fits.sort_by(|a, b| {
            let (p, q) = (&site.fits[*a], &site.fits[*b]);
            let da = dist2(p2((p.r[0] + p.r[2]) / 2.0, (p.r[1] + p.r[3]) / 2.0), focus);
            let db = dist2(p2((q.r[0] + q.r[2]) / 2.0, (q.r[1] + q.r[3]) / 2.0), focus);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        for i in fits {
            if done >= 260 || m.triangles() > site.budget {
                break;
            }
            let f = &site.fits[i];
            let at = p2((f.r[0] + f.r[2]) / 2.0, (f.r[1] + f.r[3]) / 2.0);
            if dist2(at, focus) > site.near {
                continue;
            }
            done += 1;
            let mut room = Room::new(f.r, f.z, f.h - 0.015, f.out, f.ways.clone(), f.look).worth(f.worth);
            room.mates = f.mates.clone();
            m.storey = f.storey as i32;
            m.stand_on(f.z);
            furnish(m, f.name, &mut room, rng);
        }
        m.fact("Rooms furnished", format!("{} of {}", done, all));
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    site.spent = m.triangles();

    // What the fields and the rules did, so that it can be read back.
    let mut styles: Vec<&str> = Vec::new();
    for nd in web.nodes.iter() {
        for k in [nd.mix.0, nd.mix.1] {
            if !styles.contains(&KINS[k].name) {
                styles.push(KINS[k].name);
            }
        }
    }
    for sp in web.spans.iter() {
        for k in [sp.mix.0, sp.mix.1] {
            if !styles.contains(&KINS[k].name) {
                styles.push(KINS[k].name);
            }
        }
    }
    let mut sorts = [0usize; 6];
    for nd in web.nodes.iter() {
        let k = match nd.sort {
            Sort::Heart => 0, Sort::Hall => 1, Sort::Court => 2,
            Sort::Tower => 3, Sort::Pavilion => 4, Sort::Garden => 5,
        };
        sorts[k] += 1;
    }
    let mut arms = [0usize; 5];
    for sp in web.spans.iter() {
        let k = match sp.sort {
            Arm::Wing => 0, Arm::Gallery => 1, Arm::Bridge => 2, Arm::Colonnade => 3, Arm::Steps => 4,
        };
        arms[k] += 1;
    }
    m.fact("Mesh", format!(
        "{} halls, {} courts, {} towers, {} pavilions, {} winter gardens and one heart, joined by {} wings, {} galleries, {} bridges, {} colonnades and {} stairs",
        sorts[1], sorts[2], sorts[3], sorts[4], sorts[5], arms[0], arms[1], arms[2], arms[3], arms[4]));
    m.fact("Styles", format!("{} over the site: {}", styles.len(), styles.join(", ")));
    m.fact("Quarters", {
        let mut had: Vec<&str> = Vec::new();
        for q in field.pulls.iter() {
            if !had.contains(&TRADES[q.trade].name) {
                had.push(TRADES[q.trade].name);
            }
        }
        had.join(", ")
    });
    m.fact("Rules switched on", format!(
        "{} wings carry an arcade, {} wear a loggia by the water, {} parts have a lift, {} bridges cross water or the drive",
        web.spans.iter().filter(|s| s.arcade).count(),
        web.spans.iter().filter(|s| s.loggia).count(),
        web.nodes.iter().filter(|n| n.lift).count(),
        arms[2]));
    m.fact("Detail", format!(
        "full within {:.0} m of {:.0}, {:.0}, walls and windows to {:.0} m, light shells beyond",
        site.near, focus.x, focus.y, site.mid));

    tests(m, &web, want);

    // Pictures look at the detail, not at the whole half kilometre.
    let mut b = [focus.x - 110.0, focus.y - 110.0, 0.0, focus.x + 110.0, focus.y + 110.0, m.top];
    if let Some(g) = site.gate {
        b[0] = min(b[0], g.x - 20.0);
        b[1] = min(b[1], g.y - 20.0);
        b[3] = max(b[3], g.x + 20.0);
        b[4] = max(b[4], g.y + 20.0);
    }
    m.focus = Some(b);
    m.top
}
