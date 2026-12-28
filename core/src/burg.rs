//! A castle grown in building periods, on the ground it stands on.
//!
//! Nothing here starts from a square. The site comes first: a spur, an
//! island, a river bend, a cliff, a knoll, a marsh or level ground inside a
//! moat. The site gives a crown of buildable rock, and the crown gives the
//! outline of the wards, which is a ring of five to eleven unequal sides, not
//! a rectangle.
//!
//! On that ground a castle grows. It begins as one tower of the first period.
//! Later periods add a ring wall, towers along it, a gate, a hall range,
//! a chapel, lodgings, galleries and, at the end, either bastions or a
//! romantic rebuilding. Every period carries its own stone, its own windows,
//! its own roofs and its own crown, so the walls show the seams where one
//! period meets the next.
//!
//! The way of working is the villa's: a plan is grown from an idea, many
//! plans are drawn and scored against laws, needs, tests and wishes, and the
//! best one is raised to three dimensions. A room here may have any four
//! corners, because the ranges follow the ring and the ring follows the rock.

use crate::furnish::{furnish, furniture, Look, Room};
use crate::grammar::{Grammar, Move};
use crate::grand;
use crate::kit::*;
use crate::layout::Zone;
use crate::math::*;
use crate::model::*;
use crate::rules;

// ------------------------------------------------------------- the grammar

const SITES: &[Move] = &[
    ("hill-spur", "A spur of hill above the valley", 1), ("lake-isle", "An island in a lake", 1),
    ("river-bend", "Inside a river bend", 0), ("sea-cliff", "A cliff above the sea", 2),
    ("plain-moat", "Level ground inside a moat", 0), ("rock-knoll", "A knoll of bare rock", 1),
    ("marsh-island", "Dry ground in a marsh", 0), ("mountain-shoulder", "A shoulder above a pass", 2),
];
const FIRSTS: &[Move] = &[
    ("motte", "A motte with a timber tower", 1), ("shell-keep", "A shell keep on the motte", 1),
    ("square-keep", "A square keep", 0), ("round-keep", "A round keep", 1),
    ("tower-house", "A Rhine tower house", 0), ("stone-hall", "A stone hall block", 0),
    ("rock-tower", "A tower cut into the rock", 1),
];
const GROWTHS: &[Move] = &[
    ("norman-gothic", "Norman, then Gothic", 0), ("concentric", "Grown concentric", 1),
    ("loire", "Grown into a Loire chateau", 1), ("alcazar", "Grown into a Moorish alcazar", 1),
    ("teutonic", "Grown into a brick order house", 1), ("tenshu", "Grown into a keep on stone bases", 2),
    ("water-castle", "Grown into a water castle", 1), ("star-fort", "Girdled with bastions", 2),
    ("romantic", "Rebuilt in the romantic century", 2), ("ruin-raised", "A ruin taken up again", 1),
    ("rhine-toll", "A Rhine toll castle", 1), ("palace-ward", "Turned into a palace round its ward", 0),
];
const WARDS: &[Move] = &[
    ("well-stables", "Well, stables and smithy", 0), ("kitchen-court", "Kitchen court and bakehouse", 0),
    ("garden-ward", "A walled garden in the ward", 0), ("chapel-ward", "A chapel of its own", 0),
    ("village-ward", "Houses in the outer ward", 1), ("tilt-yard", "A tilt yard and a mews", 1),
];
const GATES: &[Move] = &[
    ("twin-gate", "Twin-tower gatehouse", 0), ("barbican", "Gatehouse with a barbican", 1),
    ("bent-gate", "A bent entrance", 1), ("gate-tower", "One gate tower", 0),
    ("drawbridge", "Drawbridge over the ditch", 0), ("ramp-gate", "A long ramp to the gate", 1),
];
const CROWNS: &[Move] = &[
    ("crenels", "Battlements and arrow loops", 0), ("machicolated", "Machicolations on corbels", 1),
    ("hoardings", "Timber hoardings", 1), ("cone-roofs", "Tall cone roofs", 1),
    ("steep-slate", "Steep slate and dormers", 1), ("swept-tiles", "Swept tile roofs", 1),
    ("stepped-gables", "Stepped brick gables", 0), ("terrace-walk", "Balustraded terraces", 1),
];
const STONES: &[Move] = &[
    ("grey-ashlar", "Grey stone and slate", 0), ("honey-ashlar", "Honey limestone and clay tile", 0),
    ("white-render", "White walls and slate", 0), ("red-brick", "Red brick", 0),
    ("dark-granite", "Granite and slate", 0), ("ochre-earth", "Ochre walls and clay tile", 0),
    ("white-plaster", "White plaster and grey tile", 0), ("pale-tufa", "Pale tufa and slate", 0),
    ("rough-rubble", "Rough rubble and thatchless slate", 0), ("red-sandstone", "Red sandstone", 0),
];
const DEPTHS: &[Move] = &[
    ("wall-chambers", "Rooms in the thickness of the wall", 0), ("mural-ways", "Passages through the walls", 1),
    ("secret-stair", "A hidden stair", 1), ("library-tower", "A tower of books", 0),
    ("undercrofts", "Deep vaulted undercrofts", 0), ("gallery-court", "A gallery round the ward", 1),
    ("throne-range", "A throne room in state", 1), ("dungeon-pit", "Dungeons under the tower", 0),
];
const USES: &[Move] = &[
    ("lordly", "Held by its lord", 0), ("princely", "A prince's seat", 0),
    ("monastic", "Part castle, part monastery", 1), ("lived-in", "Lived in today", 0),
    ("garrison", "A garrison fortress", 0),
];

pub const SITE: usize = 0;
pub const FIRST: usize = 1;
pub const GROWTH: usize = 2;
pub const WARD: usize = 3;
pub const GATE: usize = 4;
pub const CROWN: usize = 5;
pub const STONE: usize = 6;
pub const DEPTH: usize = 7;
pub const USE: usize = 8;

pub const GRAMMAR: Grammar = Grammar {
    id: "castle-grown",
    name: "Castle grown in periods",
    families: &[
        ("Site", SITES), ("First tower", FIRSTS), ("How it grew", GROWTHS), ("Ward", WARDS),
        ("Gate", GATES), ("Crown", CROWNS), ("Stone", STONES), ("Inside", DEPTHS), ("Held by", USES),
    ],
};

/// Which moves belong together. A castle that grew into a brick order house
/// is not built of white marble, and a tenshu has no Gothic battlements.
fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    match (p[GROWTH], p[STONE]) {
        (4, 3) => s += 3.0,
        (4, _) => s -= 2.0,
        (3, 5) | (3, 6) => s += 2.0,
        (5, 6) | (5, 2) => s += 2.0,
        (5, _) => s -= 1.5,
        (2, 1) | (2, 7) => s += 2.0,
        _ => {}
    }
    match (p[GROWTH], p[CROWN]) {
        (5, 5) => s += 3.0,
        (5, _) => s -= 2.5,
        (2, 4) | (9, 4) | (8, 4) => s += 2.0,
        (4, 6) => s += 2.0,
        (7, 7) => s += 1.5,
        (0, 0) | (0, 1) => s += 1.0,
        _ => {}
    }
    // A water castle wants water, a rock castle wants rock.
    match (p[GROWTH], p[SITE]) {
        (6, 1) | (6, 2) | (6, 4) | (6, 6) => s += 2.5,
        (6, _) => s -= 2.0,
        (10, 0) | (10, 5) | (10, 2) => s += 2.0,
        (7, 4) | (7, 6) => s += 1.5,
        _ => {}
    }
    if p[FIRST] == 0 || p[FIRST] == 1 {
        // A motte needs ground to heap it on.
        s += if p[SITE] == 4 || p[SITE] == 6 || p[SITE] == 2 { 1.5 } else { -1.5 };
    }
    if p[FIRST] == 6 && (p[SITE] == 3 || p[SITE] == 5 || p[SITE] == 7 || p[SITE] == 0) {
        s += 1.5;
    }
    s
}

// --------------------------------------------------------------- the rules

/// What a rule does to a plan.
#[derive(Clone, Copy, PartialEq)]
pub enum Force {
    /// A plan that breaks it is thrown away.
    Law,
    /// The plan is drawn so that it holds.
    Need,
    /// Whether somebody would want it, reported on the building.
    Test,
    /// It gives points.
    Wish,
}

/// The rules of a castle, in the order in which they are asked.
pub const RULES: &[(&str, Force, f64, &str)] = &[
    ("Towers stand no further apart than a bow shot, so that the wall between two of them is swept from both", Force::Need, 0.0,
        "Vitruvius I.5.4 (Morgan, Perseus): towers at intervals of not more than a bowshot apart; 40 to 60 m is given for late 13th century work by historyrise.com, and the 45 m used here is ours"),
    ("Towers are round or many-sided, because rams pound the angles of a square one to pieces", Force::Wish, 3.0, "Vitruvius I.5.4 (Gwilt, Lexundria)"),
    ("The wall walk runs unbroken from tower to tower, round the whole enceinte", Force::Need, 0.0,
        "Convention: medieval practice. Vitruvius I.5.4 asks for the opposite, a gap at each tower bridged by loose planks that can be thrown down"),
    ("No two rooms on one storey share floor", Force::Law, 0.0, "Geometry"),
    ("Every room is reached from the ward through doors and stairs", Force::Law, 0.0, "IBC 2021 1003, 1016, as the rule exit.connected states it"),
    ("A ward is wide enough to stand and work in", Force::Law, 0.0, "Ours: 7 m clear between the ranges of a ward"),
    ("Each ward lies wholly inside the one outside it", Force::Law, 0.0, "Geometry"),
    ("The gate lies where the road can reach it, with open ground before it", Force::Law, 0.0, "Ours: a gate that no road reaches is not a gate"),
    ("The great hall is entered at its low end through a screens passage, with the dais at the high end, and buttery, pantry and kitchen beyond the passage", Force::Need, 0.0,
        "Wikipedia, Great hall, and the house tours of Great Dixter and Penshurst Place: three service doorways off the passage, hidden by the carved screen"),
    ("The chapel stands with its altar at the east end", Force::Need, 0.0, "Convention of Latin church building; no survey was read"),
    ("A well or a cistern stands within the innermost ward", Force::Test, 6.0, "Convention: a besieged garrison drinks"),
    ("Garderobes hang on the outer face of the wall, over the ditch", Force::Need, 0.0, "Convention; no survey was read"),
    ("A spiral stair climbs clockwise", Force::Need, 0.0, "Convention, commonly explained by the swordsman's right arm; the explanation is disputed and no survey was read"),
    ("A postern leads out of the castle away from the gate", Force::Test, 5.0, "Convention"),
    ("Arrow loops in the lower storeys, windows above, where the wall is out of reach", Force::Need, 0.0, "Convention"),
    ("Machicolations, where the period knows them, hang over the gate and the great tower", Force::Need, 0.0, "Convention; corbelled parapets appear in the 13th century"),
    ("Bastions, where they are built, put their shoulders at two sevenths of the exterior side and their flanks at 100 degrees to the curtain", Force::Need, 0.0,
        "Encyclopaedia Britannica, 7th edition 1842, article Fortification, as reproduced at jimclifford.ca: ideal exterior side about 360 yards, shoulder at two sevenths, flanks at 100 degrees, and no line of defence longer than musket range; the scaling to a smaller castle is ours"),
    ("Stone bases of a tiered keep rise in the concave fan curve", Force::Need, 0.0,
        "JAANUS, ogi-no-kobai: the concave pitch of an ishigaki, named after the curve at the top of a folding fan, credited to Kato Kiyomasa"),
    ("Every storey of every building is reached by a stair", Force::Law, 0.0, "Ours"),
    ("Nothing is more than 60 m of walking from the nearest stair", Force::Test, 5.0, "Ours"),
    ("A castle made fit to live in has a kitchen, a bathroom, a living room, warmth and two ways out", Force::Test, 6.0,
        "IPMC 2024 404.4.3 for the bathroom and IBC 2021 1006 for two ways out; applied only when the castle is stated to be lived in"),
    ("The ranges hold a ward of open ground between them", Force::Wish, 4.0, "Alexander, A Pattern Language, 106"),
    ("The great tower is the tallest thing on the rock", Force::Wish, 4.0, "Convention"),
    ("The wall follows the edge of the buildable ground", Force::Wish, 5.0, "Convention: a wall built short of the edge gives the besieger a ledge"),
    ("Rooms where people live look into the ward as well as out", Force::Wish, 3.0, "Alexander, A Pattern Language, 159"),
];

/// What is published about the castles the generator is calibrated on, as
/// data and not as a special case in the code: the id of the example, how
/// far it reaches across, how high it stands, and how thick its main wall
/// is, in metres.
///
/// These figures are ESTIMATED FROM MEMORY and were not checked against a
/// survey or a measured drawing. They are here so that what the generator
/// makes can be laid beside them and the difference reported honestly, not
/// as a claim about the buildings themselves.
pub const SAID: &[(&str, f64, f64, f64)] = &[
    ("after-hedingham", 110.0, 21.0, 3.3),
    ("after-bodiam", 46.0, 18.0, 2.0),
    ("after-krak", 140.0, 35.0, 5.0),
    ("after-eltz", 70.0, 35.0, 1.8),
    ("after-neuschwanstein", 130.0, 65.0, 1.6),
    ("after-himeji", 185.0, 46.0, 4.0),
    ("after-alhambra", 175.0, 26.0, 2.2),
    ("after-carcassonne", 230.0, 25.0, 2.5),
    ("after-mehrangarh", 205.0, 36.0, 6.0),
];

pub fn said(id: &str) -> Option<&'static (&'static str, f64, f64, f64)> {
    SAID.iter().find(|s| s.0 == id)
}

// ---------------------------------------------------------------- the site

/// A patch of level ground cut in the rock.
#[derive(Clone)]
struct Pad {
    ring: Vec<V2>,
    z: f64,
}

/// Ground that is already there: heights on a square grid round the middle of
/// the site, lowest at 0. The castle is fitted to it instead of drawing its own.
#[derive(Clone)]
pub struct Found {
    n: usize,
    step: f64,
    wet: f64,
    high: Vec<f64>,
}

impl Found {
    /// Reads `points a side, metres between them, water level or -, heights`,
    /// row by row. Anything that is not such a grid is no ground at all.
    pub fn read(text: &str) -> Option<Found> {
        let mut it = text.split(',').map(|t| t.trim());
        let n = it.next()?.parse::<usize>().ok()?;
        let step = it.next()?.parse::<f64>().ok()?;
        let wet = it.next()?;
        if !(4..=128).contains(&n) || !(0.5..=32.0).contains(&step) {
            return None;
        }
        let mut high = Vec::new();
        for t in it {
            let h = t.parse::<f64>().ok()?;
            if !(-4000.0..=9000.0).contains(&h) || high.len() == n * n {
                return None;
            }
            high.push(h);
        }
        if high.len() != n * n {
            return None;
        }
        let low = high.iter().fold(1.0e9, |a, b| min(a, *b));
        for h in high.iter_mut() {
            *h -= low;
        }
        let wet = if wet == "-" { -400.0 } else { max(-400.0, wet.parse::<f64>().ok().filter(|w| w.is_finite())? - low) };
        Some(Found { n, step, wet, high })
    }

    /// Half the breadth of the ground.
    fn half(&self) -> f64 {
        (self.n - 1) as f64 * self.step / 2.0
    }

    /// The height at a point, straight between the points of the grid.
    fn at(&self, x: f64, y: f64) -> f64 {
        let end = (self.n - 1) as f64 - 1e-6;
        let u = limit((x + self.half()) / self.step, 0.0, end);
        let v = limit((y + self.half()) / self.step, 0.0, end);
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f64, v - j as f64);
        let h = |i: usize, j: usize| self.high[j * self.n + i];
        lerp(lerp(h(i, j), h(i + 1, j), a), lerp(h(i, j + 1), h(i + 1, j + 1), a), b)
    }

    /// The height that a share of the ground inside a ring lies below.
    fn share(&self, ring: &Vec<V2>, part: f64) -> f64 {
        let c = middle(ring);
        let far = ring.iter().fold(1.0, |a, p| max(a, dist2(c, *p)));
        let mut all: Vec<f64> = Vec::new();
        for j in 0..25 {
            for i in 0..25 {
                let p = p2(c.x + far * (i as f64 / 12.0 - 1.0), c.y + far * (j as f64 / 12.0 - 1.0));
                if inside(ring, p) > 0.0 {
                    all.push(self.at(p.x, p.y));
                }
            }
        }
        if all.is_empty() {
            return self.at(c.x, c.y);
        }
        all.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        all[min((all.len() - 1) as f64, all.len() as f64 * part) as usize]
    }

    /// The way in with the easiest climb, from the walls to the edge.
    fn easiest(&self, from: f64) -> f64 {
        let mut best = (1.0e9, 0.0);
        for k in 0..32 {
            let a = k as f64 / 32.0 * TAU;
            let (mut worst, mut all, mut last) = (0.0, 0.0, self.at(from * cos(a), from * sin(a)));
            for i in 1..9 {
                let d = lerp(from, self.half() * 0.97, i as f64 / 8.0);
                let h = self.at(d * cos(a), d * sin(a));
                worst = max(worst, mag(h - last));
                all += mag(h - last);
                // A road does not run through water.
                if h < self.wet {
                    all += 30.0;
                }
                last = h;
            }
            if worst * 2.0 + all < best.0 {
                best = (worst * 2.0 + all, a);
            }
        }
        best.1
    }

    /// How far the buildable ground reaches from the middle, all the way
    /// round: to where the land has fallen by a storey or two, or to water.
    /// Smoothed, because a wall does not follow every hollow.
    fn edge(&self, wide: f64) -> Vec<f64> {
        let seat = self.at(0.0, 0.0);
        let fall = max(5.0, wide * 0.09);
        let raw: Vec<f64> = (0..48).map(|k| {
            let a = k as f64 / 48.0 * TAU;
            let mut d = wide * 0.3;
            while d < wide * 0.62 {
                let h = self.at(d * cos(a), d * sin(a));
                if h < seat - fall || h < self.wet + 1.0 {
                    break;
                }
                d += 2.0;
            }
            d
        }).collect();
        (0..48).map(|k| (0..7).map(|i| raw[(k + 45 + i) % 48]).sum::<f64>() / 7.0).collect()
    }
}

/// The ground a castle stands on.
#[derive(Clone)]
pub struct Land {
    /// The ground that was there, if the request brought it.
    found: Option<Found>,
    seed: u64,
    kind: usize,
    pads: Vec<Pad>,
    /// Surface of still water, or far below everything for dry ground.
    wet: f64,
    /// How large a piece of ground is drawn.
    half: f64,
    /// How high the crown of the rock stands above the water or the plain.
    crest: f64,
    /// The way the road comes in, as an angle.
    road: f64,
    /// A cut ring of water or dry ditch: its line, its half width and its bed.
    moat: Option<(Vec<V2>, f64, f64)>,
    /// Half the length and the breadth of the crown.
    reach: V2,
}

fn mag(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

/// How far a point lies inside a closed ring, negative outside it.
fn inside(ring: &Vec<V2>, p: V2) -> f64 {
    let n = ring.len();
    if n < 3 {
        return -1.0e9;
    }
    let mut in_ = false;
    let mut near = 1.0e9;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            in_ = !in_;
        }
        // Distance to the segment.
        let l = max(dist2(a, b), 1e-9);
        let t = limit(((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (l * l), 0.0, 1.0);
        near = min(near, dist2(p, p2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)));
    }
    if in_ {
        near
    } else {
        -near
    }
}

fn ring_area(ring: &Vec<V2>) -> f64 {
    let n = ring.len();
    let mut a = 0.0;
    for i in 0..n {
        let (p, q) = (ring[i], ring[(i + 1) % n]);
        a += (p.x * q.y - q.x * p.y) / 2.0;
    }
    a
}

fn middle(ring: &Vec<V2>) -> V2 {
    let mut s = p2(0.0, 0.0);
    for p in ring.iter() {
        s = p2(s.x + p.x, s.y + p.y);
    }
    p2(s.x / ring.len() as f64, s.y / ring.len() as f64)
}

impl Land {
    /// Pulls a height towards the top of the band it lies in, which gives
    /// the rock the ledges that bedding planes cut into a real cliff.
    fn ledge(h: f64, band: f64, much: f64) -> f64 {
        let t = h / band;
        let f = t - (t).floor();
        h + much * band * (smooth(limit(f * 1.7, 0.0, 1.0)) - f)
    }

    /// The bare shape of the ground, before the pads and the moat cut it.
    fn bare(&self, x: f64, y: f64) -> f64 {
        if let Some(f) = &self.found {
            return f.at(x, y);
        }
        let c = self.crest;
        let (rx, ry) = (self.reach.x, self.reach.y);
        let fuzz = (noise(x * 0.021, y * 0.021, self.seed + 3) - 0.5) * c * 0.22
            + (noise(x * 0.065, y * 0.065, self.seed + 4) - 0.5) * c * 0.09;
        let drop = |d: f64, soft: f64| 1.0 - smooth(limit(d / soft, 0.0, 1.0));
        let mut h = match self.kind {
            // A spur: high along its back, falling away on three sides and
            // running down gently the way the road comes.
            0 => {
                let u = (x * cos(self.road) + y * sin(self.road)) / rx;
                let v = (-x * sin(self.road) + y * cos(self.road)) / ry;
                let along = if u > 0.0 { drop(u, 1.9) } else { drop(-u, 0.75) };
                c * along * drop(mag(v), 0.8) - 2.0 * max(0.0, u)
            }
            1 => {
                let d = root(x * x / (rx * rx) + y * y / (ry * ry));
                c * drop(d - 0.55, 0.85)
            }
            2 => {
                // The inside of a bend: the river swings round one side.
                let b = p2(rx * 1.5, 0.0);
                let d = dist2(p2(x, y), b) / (rx * 2.1);
                c * drop(0.62 - d, 0.6) * drop(root(x * x / (rx * rx * 2.3) + y * y / (ry * ry * 2.3)) - 0.6, 0.9)
            }
            3 => {
                // A cliff: a face on one side and the land behind it. The
                // brow of the cliff wanders, and buttresses and gullies cut
                // into it, so that it is not one extruded line.
                let u = x * cos(self.road) + y * sin(self.road);
                let v = -x * sin(self.road) + y * cos(self.road);
                let wander = (noise(v * 0.016, 0.0, self.seed + 41) - 0.5) * 0.5
                    + (noise(v * 0.055, 7.0, self.seed + 42) - 0.5) * 0.22;
                let brow = -0.85 + wander;
                // The face leans back a little, as a worked rock face does.
                let face = limit((u / rx - brow) / (0.3 + 0.16 * noise(v * 0.03, 3.0, self.seed + 43)), 0.0, 1.0);
                let gully = 1.0 - 0.3 * smooth(limit((noise(v * 0.07, 11.0, self.seed + 44) - 0.56) * 7.0, 0.0, 1.0));
                c * face * gully * drop(mag(v) / ry - 0.7, 1.0) + max(0.0, u - rx * 0.9) * 0.22
            }
            4 => c * 0.3 * drop(root(x * x / (rx * rx) + y * y / (ry * ry)) - 0.95, 1.1),
            5 => {
                let d = root(x * x / (rx * rx) + y * y / (ry * ry));
                c * drop(d - 0.4, 0.62) * (1.0 + 0.1 * sin(angle(y, x) * 3.0))
            }
            6 => c * 0.22 * drop(root(x * x / (rx * rx) + y * y / (ry * ry)) - 0.9, 1.0),
            _ => {
                // A shoulder below a higher ridge.
                let u = (x * cos(self.road) + y * sin(self.road)) / rx;
                let v = (-x * sin(self.road) + y * cos(self.road)) / ry;
                let seat = c * drop(mag(u) - 0.8, 1.0) * drop(mag(v) - 0.7, 0.9);
                let ridge = c * 2.1 * drop(mag(v - 3.4) - 0.9, 1.4) * drop(mag(u) - 1.6, 1.8);
                max(seat, ridge)
            }
        };
        h += fuzz * limit(h / (c * 0.3) + 0.2, 0.15, 1.0);
        // The strata of the rock, stronger where the ground is a cliff or a
        // crag and absent on level ground.
        let strata = match self.kind {
            3 => 0.6,
            0 | 5 | 7 => 0.42,
            2 => 0.2,
            _ => 0.0,
        };
        if strata > 0.0 && c > 6.0 {
            let band = c * 0.13 + 2.0;
            let tilt = h + (noise(x * 0.012, y * 0.012, self.seed + 7) - 0.5) * band * 1.4;
            h = lerp(h, Land::ledge(tilt, band, 0.6), strata);
        }
        if self.kind == 1 || self.kind == 6 {
            h = max(h, self.wet - 3.4);
        }
        h
    }

    pub fn high(&self, x: f64, y: f64) -> f64 {
        let mut h = self.bare(x, y);
        let p = p2(x, y);
        for q in self.pads.iter() {
            let d = inside(&q.ring, p);
            // Level over the pad, and falling steeply just outside it.
            let w = 1.0 - smooth(limit(-d / 2.6, 0.0, 1.0));
            if w > 0.001 {
                h = lerp(h, q.z, w);
            }
        }
        if let Some((ring, half, bed)) = &self.moat {
            let d = mag(inside(ring, p));
            if d < *half + 3.0 {
                let k = 1.0 - smooth(limit((d - half) / 3.0, 0.0, 1.0));
                h = lerp(h, min(h, *bed), k);
            }
        }
        h
    }

    /// Steepness at a point, as the fall over 3 m.
    fn slope(&self, x: f64, y: f64) -> f64 {
        let z = self.high(x, y);
        let (a, b) = (self.high(x + 3.0, y) - z, self.high(x, y + 3.0) - z);
        root(a * a + b * b)
    }
}

// --------------------------------------------------------------- the plan

/// One room: four corners, anticlockwise, with its own floor level.
#[derive(Clone)]
pub struct Cell {
    pub name: &'static str,
    pub c: [V2; 4],
    pub storey: usize,
    /// Height of the finished floor.
    pub level: f64,
    /// Clear height to the ceiling or to the roof over it.
    pub clear: f64,
    pub zone: Zone,
    pub light: bool,
    /// Which building period raised it.
    pub era: usize,
    /// The part it belongs to: a range, a tower or the great tower.
    pub part: usize,
    /// The one room it opens from, or `NONE`.
    pub owner: usize,
    /// True for a room that is open to the roof above it.
    pub tall: bool,
    /// True for a room whose outer side is the curtain.
    pub mural: bool,
    /// Radius of the well a newel stair climbs through this floor, or zero.
    pub hole: f64,
    /// True for a room in the shaft of a tower, open to the storey above.
    pub shaft: bool,
    /// True for the inside of a stair turret. The escape route is measured
    /// to a stair of stone that comes down to the open ward, because that is
    /// what an exit enclosure is: walls all round and a way out at the foot.
    pub way_out: bool,
    /// Where a row of piers carries the floor or the roof over this room,
    /// as a share of its depth. Zero where the span needs no help.
    pub aisle: f64,
    /// Share of the floor that is glass.
    pub glass: f64,
    /// True once its windows were measured and were too few to live by.
    pub dim: bool,
}

pub const NONE: usize = usize::MAX;

/// A stretch of the enceinte between two towers.
#[derive(Clone, Copy)]
pub struct Seg {
    pub ward: usize,
    pub a: V2,
    pub b: V2,
    /// Towers at each end.
    pub ta: usize,
    pub tb: usize,
    pub era: usize,
    pub top: f64,
    pub t: f64,
    /// True where a range stands against the inside of it.
    pub built: bool,
}

#[derive(Clone, Copy)]
pub struct Tower {
    pub at: V2,
    pub r: f64,
    /// 0 round, 3 and up a polygon of that many sides, 99 a D on the wall.
    pub sides: usize,
    pub turn: f64,
    pub foot: f64,
    pub top: f64,
    pub era: usize,
    pub ward: usize,
    /// 0 a mural tower, 1 a gate tower, 2 the great tower, 3 a stair turret, 4 a bastion.
    pub role: u8,
    /// 0 a crenellated walk open to the sky, 1 a roof over it, 2 a low cap.
    pub cap: u8,
    /// Storeys of rooms inside it, if any.
    pub storeys: usize,
}

/// A ward: a ring of wall round a piece of level ground.
#[derive(Clone)]
pub struct Ward {
    pub ring: Vec<V2>,
    pub level: f64,
    pub era: usize,
    pub high: f64,
    pub t: f64,
}

#[derive(Clone, Copy)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub at: V2,
    pub w: f64,
    /// An opening with no leaf.
    pub open: bool,
    /// A flight between two levels, which needs no opening in any wall.
    pub up: bool,
}

/// A flight of stairs. A castle climbs by newel stairs: either in a turret
/// that stands out from the wall it serves, or in the shaft of a tower.
#[derive(Clone, Copy)]
pub struct Flight {
    pub at: V2,
    pub r: f64,
    pub from: f64,
    pub to: f64,
    /// 0 a turret that stands out and carries its own roof, 1 a newel in the
    /// shaft of a tower, which needs no wall of its own.
    pub sort: u8,
    pub era: usize,
    /// Where the stair meets the room it serves, on that room's own face.
    pub mouth: V2,
    /// The way the turret stands out from that face. Zero for a newel.
    pub face: V2,
}

#[derive(Clone)]
pub struct Plan {
    /// Slender towers under steep spires.
    tall: bool,
    pub pick: Vec<usize>,
    pub land: Land,
    pub wards: Vec<Ward>,
    pub towers: Vec<Tower>,
    pub segs: Vec<Seg>,
    pub cells: Vec<Cell>,
    pub links: Vec<Link>,
    pub flights: Vec<Flight>,
    /// Rooms the plan had to give up, because no stair could reach them.
    pub left: usize,
    /// Segments with a gate through them.
    pub gates: Vec<usize>,
    /// Where the road runs, from the plain to the gate.
    pub road: Vec<V2>,
    /// Era of each building period.
    pub eras: Vec<usize>,
    pub hh: f64,
    pub score: f64,
    pub tried: usize,
    pub lost: [usize; 8],
    pub tests: Vec<(&'static str, bool)>,
    /// What the ward holds: name, place, size and turn.
    pub yard: Vec<(&'static str, V2, V2, f64)>,
}

// ---------------------------------------------------------- the periods

/// What one building period is made of and how it opens its walls.
fn stone_of(era: usize, pick: &Vec<usize>) -> (Mat, Mat, Mat) {
    // Wall, roof, dressings.
    let base = match pick[STONE] {
        0 => (Mat::Stone, Mat::Slate, Mat::Limestone),
        1 => (Mat::Limestone, Mat::ClayTile, Mat::Limestone),
        2 => (Mat::Whitewash, Mat::Slate, Mat::Stone),
        3 => (Mat::Brick, Mat::ClayTile, Mat::Limestone),
        4 => (Mat::Granite, Mat::Slate, Mat::Granite),
        5 => (Mat::Mudbrick, Mat::ClayTile, Mat::Limestone),
        6 => (Mat::Plaster, Mat::Slate, Mat::Stone),
        7 => (Mat::Limestone, Mat::Slate, Mat::Limestone),
        8 => (Mat::Stone, Mat::Slate, Mat::Stone),
        _ => (Mat::Brick, Mat::ClayTile, Mat::Limestone),
    };
    match era {
        // The earliest work is rougher than what stands on it.
        0 => (if base.0 == Mat::Limestone { Mat::Stone } else { base.0 }, base.1, base.2),
        2 => (if base.0 == Mat::Brick { Mat::Mudbrick } else { base.0 }, Mat::GlazedTile, base.2),
        3 => (Mat::Brick, Mat::ClayTile, Mat::Limestone),
        5 => (Mat::Whitewash, Mat::GlazedTile, Mat::DarkTimber),
        4 | 6 => (if base.0 == Mat::Stone { Mat::Limestone } else { base.0 }, base.1, Mat::Limestone),
        _ => base,
    }
}

/// The name of a period, for the facts.
fn era_name(era: usize) -> &'static str {
    match era {
        0 => "Romanesque",
        1 => "Gothic",
        2 => "Moorish",
        3 => "Brick Gothic",
        4 => "Renaissance",
        5 => "Sengoku",
        6 => "Baroque bastions",
        7 => "Romantic",
        _ => "Today",
    }
}

/// The periods a castle grew through.
fn periods(growth: usize, many: usize) -> Vec<usize> {
    let all: &[usize] = match growth {
        0 => &[0, 0, 1, 1],
        1 => &[0, 1, 1, 1],
        2 => &[0, 1, 4, 4],
        3 => &[2, 2, 1, 2],
        4 => &[3, 3, 1, 3],
        5 => &[5, 5, 5],
        6 => &[0, 1, 1, 4],
        7 => &[0, 1, 6, 6],
        8 => &[0, 1, 7, 7],
        9 => &[0, 1, 7, 8],
        10 => &[0, 0, 1, 4],
        _ => &[0, 1, 4, 6],
    };
    let n = max(2.0, min(many as f64, all.len() as f64)) as usize;
    all[..n].to_vec()
}

/// How a wall of a period opens: the bay, the share that is glass, the sill,
/// the head of the opening, and how many lights across.
struct Face {
    bay: f64,
    wide: f64,
    sill: f64,
    head: f64,
    top: Top,
    lights: u8,
    /// True where the storey gets arrow loops instead of windows.
    loop_: bool,
}

fn face_of(era: usize, storey: usize, storeys: usize, grand: bool, outward: bool) -> Face {
    // An outward wall of the earlier periods is pierced only by loops in the
    // storeys a ladder can reach. Later periods cut real windows anywhere.
    let low = storey == 0 || (storey + 1 < storeys && storey < 2);
    let loop_ = outward && low && era < 4;
    let base = Face { bay: 3.4, wide: 1.1, sill: 0.95, head: 2.3, top: Top::Round, lights: 2, loop_ };
    if loop_ {
        return Face { bay: if era == 0 { 3.9 } else { 3.0 }, wide: 0.3, sill: 1.05, head: 2.35, top: Top::Flat, lights: 1, loop_ };
    }
    match era {
        0 => Face { bay: 3.9, wide: if grand { 1.5 } else { 1.0 }, sill: 1.1, head: 2.4, top: Top::Round, lights: if grand { 2 } else { 1 }, ..base },
        1 => Face { bay: 3.6, wide: if grand { 2.0 } else { 1.2 }, sill: 0.85, head: if grand { 3.3 } else { 2.5 }, top: Top::Pointed, lights: if grand { 3 } else { 2 }, ..base },
        2 => Face { bay: 3.2, wide: 1.0, sill: 0.9, head: 2.4, top: Top::Ogee, lights: 1, ..base },
        3 => Face { bay: 3.4, wide: if grand { 1.7 } else { 1.0 }, sill: 0.9, head: if grand { 3.4 } else { 2.6 }, top: Top::Pointed, lights: 2, ..base },
        4 => Face { bay: 4.4, wide: if grand { 2.4 } else { 1.7 }, sill: 0.8, head: if grand { 3.2 } else { 2.5 }, top: Top::Flat, lights: if grand { 3 } else { 2 }, ..base },
        5 => Face { bay: 2.8, wide: 1.9, sill: 0.95, head: 1.85, top: Top::Flat, lights: 3, ..base },
        6 => Face { bay: 4.1, wide: 1.6, sill: 0.8, head: 2.6, top: Top::Segment, lights: 2, ..base },
        7 => Face { bay: 3.8, wide: if grand { 2.2 } else { 1.3 }, sill: 0.8, head: if grand { 3.4 } else { 2.6 }, top: Top::Pointed, lights: 2, ..base },
        _ => Face { bay: 3.8, wide: 2.6, sill: 0.3, head: 2.5, top: Top::Flat, lights: 1, ..base },
    }
}

/// The pitch of the roof of a period, as a rise over a run. A tiled or
/// slated roof that sheds snow stands between 45 and 60 degrees, which is a
/// rise of 1.0 to 1.73; a flat Moorish or Japanese roof is shallower because
/// it is laid in pantiles on boards and sees little snow.
fn pitch_of(era: usize, crown: usize) -> f64 {
    let base = match era {
        0 => 1.0,
        1 | 3 => 1.25,
        2 => 0.32,
        4 => 1.45,
        5 => 0.55,
        6 => 0.95,
        7 => 1.35,
        _ => 0.75,
    };
    let k = match crown {
        3 => base * 1.15,
        4 => base * 1.2,
        5 => base * 0.75,
        7 => base * 0.8,
        _ => base,
    };
    if era == 2 || era == 5 {
        limit(k, 0.3, 0.7)
    } else {
        limit(k, 1.0, 1.73)
    }
}

/// What crowns one tower. A castle is not a pincushion of equal spires: most
/// mural towers end in a crenellated walk, and only some carry a roof.
fn crown_of(era: usize, crown: usize, role: u8, r: f64, rng: &mut Rng) -> u8 {
    // 0 a crenellated walk and nothing above it, 1 a roof over the walk,
    // 2 a low leaded cap behind the parapet.
    if role == 4 {
        return 0;
    }
    let roofy = match crown {
        3 | 4 => 0.75,
        5 => 0.9,
        6 => 0.45,
        7 => 0.3,
        _ => 0.2,
    };
    let roofy = roofy * match era {
        0 => 0.5,
        1 => 0.8,
        4 | 7 => 1.25,
        5 => 1.3,
        6 => 0.5,
        _ => 1.0,
    };
    if r > SPAN * 0.5 && rng.chance(0.6) {
        // Too wide to frame in one span, so it is left open to the sky.
        return 0;
    }
    if rng.chance(limit(roofy, 0.0, 0.95)) {
        1
    } else if rng.chance(0.25) {
        2
    } else {
        0
    }
}

// --------------------------------------------------------- room knowledge

/// What a room is, and how much it wants.
fn room_of(name: &str) -> (Zone, bool, f64) {
    // Zone, whether it wants daylight, and the area it likes.
    match name {
        "great hall" => (Zone::Public, true, 160.0),
        "throne room" => (Zone::Public, true, 110.0),
        "hall" | "screens passage" | "cross passage" => (Zone::Pass, false, 16.0),
        "gallery" | "long gallery" => (Zone::Pass, true, 54.0),
        "mural passage" => (Zone::Pass, false, 8.0),
        "stair turret" | "newel stair" => (Zone::Pass, false, 7.0),
        "chapel" => (Zone::Public, true, 60.0),
        "solar" | "great chamber" => (Zone::Private, true, 44.0),
        "bedchamber" | "chamber" => (Zone::Private, true, 24.0),
        "wall chamber" => (Zone::Private, false, 9.0),
        "library" => (Zone::Public, true, 40.0),
        "study" => (Zone::Private, true, 14.0),
        "castle kitchen" => (Zone::Service, true, 48.0),
        "kitchen" => (Zone::Public, true, 24.0),
        "buttery" | "medieval pantry" | "pantry" => (Zone::Service, false, 12.0),
        "armoury" | "guard room" => (Zone::Service, false, 24.0),
        "treasury" => (Zone::Service, false, 12.0),
        "dungeon" => (Zone::Service, false, 14.0),
        "undercroft" | "wine cellar" | "store" => (Zone::Service, false, 56.0),
        "garderobe" => (Zone::Wet, false, 2.6),
        "bathroom" => (Zone::Wet, false, 7.0),
        "living room" => (Zone::Public, true, 44.0),
        "dining room" => (Zone::Public, true, 34.0),
        "bedroom" => (Zone::Private, true, 18.0),
        "stables" | "byre" => (Zone::Service, false, 60.0),
        "workshop" => (Zone::Service, false, 30.0),
        "bakehouse" | "brewhouse" => (Zone::Service, true, 30.0),
        "mews" => (Zone::Service, true, 24.0),
        "plant room" => (Zone::Service, false, 14.0),
        "chapter house" => (Zone::Public, true, 44.0),
        "refectory" => (Zone::Public, true, 70.0),
        "scriptorium" => (Zone::Public, true, 44.0),
        "dormitory" => (Zone::Private, true, 70.0),
        _ => (Zone::Public, true, 24.0),
    }
}

fn through(z: Zone) -> bool {
    z == Zone::Pass || z == Zone::Public
}

// ------------------------------------------------------- drawing the plan

fn turn_of(d: V2, a: f64) -> V2 {
    let (c, s) = (cos(a), sin(a));
    p2(c * d.x - s * d.y, s * d.x + c * d.y)
}
fn left(d: V2) -> V2 {
    p2(-d.y, d.x)
}
fn step(p: V2, d: V2, k: f64) -> V2 {
    p2(p.x + d.x * k, p.y + d.y * k)
}
fn way(a: V2, b: V2) -> V2 {
    let l = max(dist2(a, b), 1e-9);
    p2((b.x - a.x) / l, (b.y - a.y) / l)
}
fn mid(a: V2, b: V2) -> V2 {
    p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
}

fn quad_area(c: &[V2; 4]) -> f64 {
    let mut a = 0.0;
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        a += (p.x * q.y - q.x * p.y) / 2.0;
    }
    a
}

fn quad_mid(c: &[V2; 4]) -> V2 {
    p2((c[0].x + c[1].x + c[2].x + c[3].x) / 4.0, (c[0].y + c[1].y + c[2].y + c[3].y) / 4.0)
}

/// How far a point lies inside a quad, or outside it if below zero.
fn in_quad(c: &[V2; 4], p: V2) -> f64 {
    let mut d = 1.0e9;
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let l = max(dist2(a, b), 1e-9);
        d = min(d, ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / l);
    }
    d
}

/// Whether two quads share floor.
fn clash(a: &[V2; 4], b: &[V2; 4], slack: f64) -> bool {
    for (r, s) in [(a, b), (b, a)] {
        for i in 0..4 {
            let (p, q) = (r[i], r[(i + 1) % 4]);
            let l = dist2(p, q);
            if l < 1e-6 {
                continue;
            }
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

/// Moves every side of a closed ring inward by `d`, as a wall lining does.
fn inset(ring: &Vec<V2>, d: f64) -> Vec<V2> {
    let n = ring.len();
    let mut out = ring.clone();
    for i in 0..n {
        let h = (i + n - 1) % n;
        let pull = |k: usize| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            let dir = way(a, b);
            (step(a, left(dir), d), dir)
        };
        let ((p, u), (q, v)) = (pull(h), pull(i));
        let k = u.x * v.y - u.y * v.x;
        if mag(k) > 1e-4 {
            let t = ((q.x - p.x) * v.y - (q.y - p.y) * v.x) / k;
            out[i] = step(p, u, t);
        } else {
            out[i] = p2((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
        }
    }
    out
}

/// A ring of unequal sides round a centre, from a radius by direction.
fn ring_of(c: V2, n: usize, start: f64, rad: &dyn Fn(f64) -> f64, rough: f64, rng: &mut Rng) -> Vec<V2> {
    let mut angles: Vec<f64> = Vec::new();
    for i in 0..n {
        angles.push(start + TAU * i as f64 / n as f64 + rng.range(-0.38, 0.38) * TAU / n as f64);
    }
    let mut out = Vec::new();
    for a in angles.iter() {
        let r = rad(*a) * (1.0 - rough * rng.unit());
        out.push(p2(c.x + r * cos(*a), c.y + r * sin(*a)));
    }
    out
}

/// Inserts corners until no side is longer than `most`.
fn divide(ring: &Vec<V2>, most: f64) -> Vec<V2> {
    let n = ring.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        out.push(a);
        let l = dist2(a, b);
        if l > most {
            let k = ceil(l / most) as usize;
            for j in 1..k {
                let t = j as f64 / k as f64;
                out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
            }
        }
    }
    out
}

/// The flanking distance: towers no further apart than this.
const FLANK: f64 = 45.0;
/// The longest piece of oak a tree yields, after squaring. No roof can be
/// framed over a span its rafters cannot reach in one piece.
const OAK: f64 = 10.0;
/// The widest clear span a couple of oak rafters covers at this pitch: two
/// rafters, each OAK long, meeting at the ridge. A steep roof spans less,
/// because more of the rafter is spent going up.
fn roof_span(pitch: f64) -> f64 {
    2.0 * OAK / root(1.0 + pitch * pitch)
}
/// The widest span assumed where the pitch is not yet chosen: the steepest
/// roof we build, which is the one that spans least. Anything wider gets an
/// inner support, a ring of roofs round a court, or a leaded walk.
const SPAN: f64 = 10.0;
/// The widest a floor of timber joists is laid over one clear span. A room
/// deeper than this is divided by a spine wall, or carried on an arcade of
/// piers down its middle, which is what an aisled hall is. The structure
/// lane measures about this much for the deepest joist a 400 mm floor zone
/// takes, at 2.0 kN per square metre of live load and a sag of L over 300.
/// The real test is struct.floor, which sizes the joist itself.
const JOIST: f64 = 8.0;
/// The thickness of a spine wall that carries the floors each side of it.
const SPINE: f64 = 0.8;
/// How much of a storey is given to the floor structure: joists, boards,
/// and the space the ceiling hangs in.
const DECK: f64 = 0.85;
/// The wall of a great tower at its foot, from the measured Norman keeps.
const KEEP_WALL: f64 = 3.2;
/// The cross wall that halves the floor span inside a great tower.
const CROSS: f64 = 1.2;
/// The least clear ground across a ward.
const CLEAR: f64 = 7.0;

struct Ask {
    /// Slender towers under steep spires, and wards that climb.
    tall: bool,
    wide: f64,
    keeps: usize,
    found: Option<Found>,
}

/// The room on the other side of one side of a room: the one the probe just
/// outside that side lies deepest inside, nearest the room's own level.
fn across(cells: &Vec<Cell>, i: usize, side: usize, hh: f64) -> usize {
    let k = &cells[i];
    let (a, b) = (k.c[side], k.c[(side + 1) % 4]);
    if dist2(a, b) < 0.4 {
        return NONE;
    }
    let d = way(a, b);
    let probe = step(mid(a, b), p2(d.y, -d.x), 0.4);
    let mut mate = NONE;
    let mut best = (-1.0e9, 1.0e9);
    for j in 0..cells.len() {
        if j == i || mag(cells[j].level - k.level) > hh * 0.55 {
            continue;
        }
        let deep = in_quad(&cells[j].c, probe);
        let apart = mag(cells[j].level - k.level);
        if deep > -0.05 && (apart < best.1 - 0.05 || (apart < best.1 + 0.05 && deep > best.0)) {
            best = (deep, apart);
            mate = j;
        }
    }
    // A spine or a cross wall is thicker than the probe is long, so within
    // one building it is tried again on the far side of such a wall.
    if mate == NONE && k.name != TURRET {
        let far = step(mid(a, b), p2(d.y, -d.x), CROSS + 0.3);
        for j in 0..cells.len() {
            if j != i && cells[j].part == k.part && cells[j].name != TURRET && mag(cells[j].level - k.level) < 0.3 {
                let deep = in_quad(&cells[j].c, far);
                if deep > 0.05 && deep > best.0 {
                    best = (deep, 0.0);
                    mate = j;
                }
            }
        }
    }
    mate
}

fn plan(pick: &Vec<usize>, ask: &Ask, rng: &mut Rng, lost: &mut [usize; 8], strict: bool) -> Option<Plan> {
    // Ground that was there decides which kind of site it is: water or level
    // land gets a moat, a hill a spur's ditch, a steep one the bare rock.
    let mut pick = pick.clone();
    if let Some(f) = &ask.found {
        let relief = {
            let around = ring_of(p2(0.0, 0.0), 12, 0.0, &|_| ask.wide * 0.6, 0.0, &mut Rng::new(1));
            f.share(&around, 0.95) - f.share(&around, 0.05)
        };
        pick[SITE] = if relief < 6.0 { 4 } else if relief < 22.0 { 0 } else { 5 };
    }
    let pick = &pick;
    let site = pick[SITE];
    let growth = pick[GROWTH];
    let hh = rng.range(3.7, 4.5);
    let many = 2 + rng.below(3);
    let eras = periods(growth, many);
    let last = eras.len() - 1;
    let wide = ask.wide;

    // ---- the ground
    let crest = match site {
        0 => min(rng.range(0.4, 0.62) * wide, 75.0),
        1 => rng.range(0.1, 0.2) * wide,
        2 => rng.range(0.12, 0.26) * wide,
        3 => min(rng.range(0.4, 0.62) * wide, 70.0),
        4 => rng.range(0.03, 0.09) * wide,
        5 => rng.range(0.34, 0.6) * wide,
        6 => rng.range(0.03, 0.08) * wide,
        _ => min(rng.range(0.5, 0.8) * wide, 90.0),
    };
    let road = rng.range(0.0, TAU);
    let long = rng.range(1.0, if site == 0 || site == 7 { 1.9 } else { 1.35 });
    let reach = p2(wide * 0.5 * long, wide * 0.5 / root(long));
    let wet = match site {
        1 => crest * 0.1,
        2 => crest * 0.08,
        3 => 0.0,
        6 => crest * 0.5,
        _ => -400.0,
    };
    let mut land = Land { found: ask.found.clone(), seed: rng.next(), kind: site, pads: Vec::new(), wet, half: wide * 1.9, crest, road, moat: None, reach };
    let mut edge: Vec<f64> = Vec::new();
    if let Some(f) = &ask.found {
        land.reach = p2(wide * 0.5, wide * 0.5);
        land.half = min(land.half, f.half());
        land.wet = f.wet;
        land.crest = max(1.0, f.at(0.0, 0.0));
        land.road = f.easiest(wide * 0.5);
        edge = f.edge(wide);
    }
    let (reach, wet, crest, road) = (land.reach, land.wet, land.crest, land.road);

    // ---- the wards: terraces that step up towards the strong end
    let wards_n = match growth {
        1 | 7 => 3,
        5 | 11 => 2 + rng.below(2),
        _ => 2 + rng.below(2),
    };
    let wards_n = min(wards_n as f64, eras.len() as f64 + 1.0) as usize;
    let wards_n = max(2.0, wards_n as f64) as usize;
    // The strongest point: the far end of the spur, away from the road.
    let mut strong = p2(-reach.x * 0.42 * cos(road), -reach.y * 0.42 * sin(road));
    if let Some(f) = &ask.found {
        // On ground that was there it is the highest place well inside.
        let mut top = f.at(strong.x, strong.y) + 1.0;
        for k in 0..24 {
            for d in [0.16, 0.28, 0.4] {
                let a = k as f64 / 24.0 * TAU;
                let p = p2(wide * 0.5 * d * cos(a), wide * 0.5 * d * sin(a));
                if f.at(p.x, p.y) > top {
                    top = f.at(p.x, p.y);
                    strong = p;
                }
            }
        }
    }
    let strong = strong;
    let crown = |a: f64| -> f64 {
        if !edge.is_empty() {
            let t = a / TAU * 48.0;
            let t = t - (t / 48.0).floor() * 48.0;
            let i = t as usize % 48;
            return lerp(edge[i], edge[(i + 1) % 48], t - t.floor());
        }
        let (c, s) = (cos(a), sin(a));
        let e = root(c * c / (reach.x * reach.x) + s * s / (reach.y * reach.y));
        if e < 1e-9 {
            reach.x
        } else {
            1.0 / e
        }
    };
    let mut wards: Vec<Ward> = Vec::new();
    let start = rng.range(0.0, TAU);
    let corners0 = 6 + rng.below(6);
    for k in 0..wards_n {
        let t = k as f64 / max(1.0, (wards_n - 1) as f64);
        let shrink = lerp(1.0, 0.3 + 0.12 * rng.unit(), t * t * 0.84);
        let c = p2(lerp(0.0, strong.x, t * 0.82), lerp(0.0, strong.y, t * 0.82));
        let n = max(5.0, (corners0 as f64 - 1.4 * k as f64).floor()) as usize;
        let rough = if site == 4 || site == 6 { 0.04 } else { 0.1 };
        let ring = ring_of(c, n, start + 0.31 * k as f64, &|a| crown(a) * shrink * 0.93, rough, rng);
        let era = eras[min(k as f64, last as f64) as usize];
        let level = crest + t * rng.range(2.2, 4.4) * if site == 4 || site == 6 || site == 1 { 0.35 } else { 1.0 };
        // On ground that was there a ward lies where most of its ground does,
        // so that as much is cut away above as is filled below, and each one
        // climbs from the one outside it by no more than a stair can.
        let level = match (&ask.found, wards.last()) {
            (Some(f), Some(w)) => limit(f.share(&ring, 0.6), w.level + if ask.tall { 3.6 } else { 1.2 }, w.level + if ask.tall { 9.0 } else { 6.0 }),
            (Some(f), None) => f.share(&ring, 0.55),
            _ => level,
        };
        let high = rng.range(8.5, 13.5) - 1.4 * k as f64 + if era == 5 { 2.5 } else { 0.0 };
        let t_ = match era {
            0 => rng.range(2.5, 3.4),
            3 => rng.range(2.0, 2.6),
            5 => rng.range(1.4, 2.0),
            6 => rng.range(3.4, 4.6),
            _ => rng.range(2.0, 2.9),
        };
        wards.push(Ward { ring: divide(&ring, FLANK), level, era, high: max(6.0, high), t: t_ });
    }
    // The outermost ward is the first in the list. On ground of its own the
    // list is turned round, so the innermost comes first there. Kept, because
    // all designs so far were drawn that way.
    if ask.found.is_none() {
        wards.reverse();
    }
    // Law: each ward lies inside the one outside it, with room to move. The
    // list runs outwards where it was turned round, and inwards where not.
    for k in 1..wards.len() {
        let (small, large) = if ask.found.is_none() { (k - 1, k) } else { (k, k - 1) };
        let mut worst = 1.0e9;
        for p in wards[small].ring.iter() {
            worst = min(worst, inside(&wards[large].ring, *p));
        }
        if worst < CLEAR {
            lost[0] += 1;
            if strict {
                return None;
            }
        }
    }
    for w in wards.iter() {
        let a = ring_area(&w.ring);
        if a < 420.0 {
            lost[1] += 1;
            if strict {
                return None;
            }
        }
    }
    // The pads of rock under each ward.
    for w in wards.iter() {
        land.pads.push(Pad { ring: inset(&w.ring, -w.t - 2.6), z: w.level });
    }
    // A ditch outside the outer wall.
    // Ground that was there holds water only where it is level, and its bed
    // is dug from the ward, not from a sea far below.
    let own = ask.found.is_some() && site != 4;
    let dry = growth == 7 || site == 0 || site == 3 || site == 7;
    if (site == 4 || site == 6 || growth == 6 || dry) && !(own && site == 5) {
        let ring = inset(&wards[0].ring, -(wards[0].t + rng.range(7.0, 13.0)));
        let bed = if wet > -300.0 && !own { wet - 2.4 } else { wards[0].level - rng.range(4.5, 8.0) };
        land.moat = Some((ring, rng.range(5.0, 10.0), bed));
    }

    // ---- towers along every ring
    let mut towers: Vec<Tower> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let round = pick[CROWN] == 3 || eras.contains(&1) || eras.contains(&7);
    for (k, w) in wards.iter().enumerate() {
        let n = w.ring.len();
        let first = towers.len();
        for i in 0..n {
            let at = w.ring[i];
            let before = w.ring[(i + n - 1) % n];
            let after = w.ring[(i + 1) % n];
            // A tower stands where the wall turns; the sharper the turn, the
            // bigger the tower.
            let d0 = way(before, at);
            let d1 = way(at, after);
            let bend = mag(d0.x * d1.y - d0.y * d1.x);
            // Most towers are of a size; some are great flanking towers and
            // some are little turrets, as a real enceinte has.
            let grade = rng.unit();
            let scale = if grade > 0.88 { rng.range(1.5, 2.1) } else if grade < 0.2 { rng.range(0.62, 0.8) } else { 1.0 };
            let r = (2.9 + 2.6 * bend + rng.range(0.0, 1.3)) * (1.0 - 0.07 * k as f64) * scale;
            let sides = match w.era {
                0 => if round && rng.chance(0.4) { 0 } else { 4 },
                1 | 7 => if rng.chance(0.74) { 0 } else { 8 },
                2 => if rng.chance(0.5) { 4 } else { 8 },
                3 => if rng.chance(0.4) { 0 } else { 4 },
                5 => 4,
                6 => 5,
                _ => if rng.chance(0.5) { 0 } else { if rng.chance(0.5) { 6 } else { 8 } },
            };
            let lift = rng.range(1.0, 7.5) * if w.era == 1 || w.era == 7 { 1.3 } else { 1.0 } * scale;
            // Among the spires two towers in five shoot up, slender, and the
            // more so the further in they stand.
            let shoots = ask.tall && rng.chance(0.4);
            let (lift, r) = if shoots { (lift + rng.range(7.0, 15.0) + 3.0 * k as f64, max(2.5, r * 0.8)) } else { (lift, r) };
            towers.push(Tower {
                at, r, sides, turn: angle(d1.y + d0.y, d1.x + d0.x),
                foot: w.level, top: w.level + w.high + lift, era: w.era, ward: k, role: 0,
                cap: if shoots || ask.tall && rng.chance(0.5) { 1 } else { crown_of(w.era, pick[CROWN], 0, r, rng) },
                storeys: max(1.0, ((w.high + lift - 2.0) / hh).floor()) as usize,
            });
        }
        for i in 0..n {
            segs.push(Seg {
                ward: k, a: w.ring[i], b: w.ring[(i + 1) % n],
                ta: first + i, tb: first + (i + 1) % n, era: w.era,
                top: w.level + w.high, t: w.t, built: false,
            });
        }
    }
    // Need: no stretch of wall is longer than a bow shot.
    for s in segs.iter() {
        if dist2(s.a, s.b) > FLANK + 0.5 {
            lost[2] += 1;
            if strict {
                return None;
            }
        }
    }

    // ---- the gate of every ward, where the road can reach it
    let out_ = p2(cos(road), sin(road));
    let mut gates: Vec<usize> = Vec::new();
    let bent = pick[GATE] == 2;
    for k in 0..wards.len() {
        let mut best = (-1.0e9, NONE);
        for (i, s) in segs.iter().enumerate() {
            if s.ward != k {
                continue;
            }
            let n = left(way(s.a, s.b));
            let face = -(n.x * out_.x + n.y * out_.y);
            let l = dist2(s.a, s.b);
            if l < 9.0 {
                continue;
            }
            let swing = if bent { (k as f64) * 1.15 } else { 0.0 };
            let turned = turn_of(out_, swing);
            let look = -(n.x * turned.x + n.y * turned.y);
            let _ = face;
            let mut score = 9.0 * look + 0.08 * l;
            // The gate of an inner ward is not behind the gate before it.
            if let Some(g) = gates.last() {
                let q = mid(segs[*g].a, segs[*g].b);
                score += 0.05 * dist2(q, mid(s.a, s.b));
            }
            if score > best.0 {
                best = (score, i);
            }
        }
        match best.1 {
            NONE => {
                lost[3] += 1;
                if strict {
                    return None;
                }
            }
            i => {
                gates.push(i);
                segs[i].built = false;
                towers[segs[i].ta].role = 1;
                towers[segs[i].tb].role = 1;
            }
        }
    }
    if gates.is_empty() {
        lost[3] += 1;
        return None;
    }

    // ---- the great tower, of the first period, in the innermost ward
    let inner = wards.len() - 1;
    // A great tower stands about 15 to 20 m across the outside, with walls
    // 3 to 3.5 m thick at the base and a cross wall that halves the floor
    // span, as the measured Norman keeps do.
    let keep_r = limit(rng.range(0.03, 0.055) * wide + 5.6, 7.2, 10.2);
    let keep_at = {
        let w = &wards[inner];
        let c = middle(&w.ring);
        // Pushed towards the strong side, but kept clear of the wall.
        let mut p = p2(c.x + strong.x * 0.2, c.y + strong.y * 0.2);
        for _ in 0..16 {
            let d = inside(&w.ring, p);
            if d > keep_r + 2.6 {
                break;
            }
            p = p2(lerp(p.x, c.x, 0.3), lerp(p.y, c.y, 0.3));
        }
        p
    };
    let keep_sides = match pick[FIRST] {
        0 | 1 => 0,
        2 => 4,
        3 => 0,
        4 => 4,
        5 => 4,
        _ => if rng.chance(0.5) { 6 } else { 8 },
    };
    let keep_storeys = max(2.0, min(ask.keeps as f64, 8.0)) as usize + if ask.tall { 3 } else { 0 };
    let keep_top = wards[inner].level + 2.2 + keep_storeys as f64 * hh + rng.range(2.5, 7.0);
    towers.push(Tower {
        at: keep_at, r: keep_r, sides: keep_sides, turn: rng.range(0.0, TAU),
        foot: wards[inner].level, top: keep_top, era: eras[0], ward: inner, role: 2,
        cap: if ask.tall { 1 } else { crown_of(eras[0], pick[CROWN], 2, keep_r, rng) },
        storeys: keep_storeys,
    });
    if inside(&wards[inner].ring, keep_at) < keep_r + 1.4 {
        lost[4] += 1;
        if strict {
            return None;
        }
    }

    // ---- bastions, where the last period built them
    if eras[last] == 6 {
        let w = &wards[0];
        let n = w.ring.len();
        for i in 0..n {
            if i % 2 == 1 {
                continue;
            }
            let at = w.ring[i];
            let c = middle(&w.ring);
            let out2 = way(c, at);
            // The shoulder of a bastion lies two sevenths along the side.
            // It has two of them, and answers for the longer one.
            let side = max(dist2(w.ring[i], w.ring[(i + 1) % n]), dist2(w.ring[i], w.ring[(i + n - 1) % n]));
            let r = max(6.0, side * 2.0 / 7.0);
            towers.push(Tower {
                at: step(at, out2, r * 0.55), r, sides: 5, turn: angle(out2.y, out2.x),
                foot: w.level - 1.2, top: w.level + w.high * 0.72, era: 6, ward: 0, role: 4,
                cap: 0, storeys: 0,
            });
        }
    }

    // ---- the ranges against the inside of the walls, and their rooms
    let mut cells: Vec<Cell> = Vec::new();
    let mut flights: Vec<Flight> = Vec::new();
    let mut yard: Vec<(&'static str, V2, V2, f64)> = Vec::new();
    let lived = pick[USE] == 3;
    let monk = pick[USE] == 2;
    let mut did_hall = false;
    let mut did_chapel = false;
    let mut did_kitchen = false;
    for k in 0..wards.len() {
        let w = wards[k].clone();
        let n = w.ring.len();
        let faces: Vec<usize> = (0..n).filter(|i| !gates.contains(&segs.iter().position(|s| s.ward == k && dist2(s.a, w.ring[*i]) < 1e-6).unwrap_or(NONE))).collect();
        if faces.is_empty() {
            continue;
        }
        // How much of the ring this ward builds against.
        let share = if k + 1 == wards.len() { 0.9 } else { 0.42 + 0.3 * rng.unit() };
        let want_ = max(1.0, (faces.len() as f64 * share).floor()) as usize;
        // Ranges take runs of one to three sides.
        let mut at = rng.below(faces.len());
        let mut used = 0;
        let mut guard = 0;
        while used < want_ && guard < 40 {
            guard += 1;
            let runs = 1 + rng.below(if k + 1 == wards.len() { 3 } else { 2 });
            let mut run: Vec<usize> = Vec::new();
            for j in 0..runs {
                let f = faces[(at + j) % faces.len()];
                // Sides must follow one another round the ring.
                if let Some(p) = run.last() {
                    if (p + 1) % n != f {
                        break;
                    }
                }
                run.push(f);
            }
            at = (at + run.len() + rng.below(2)) % faces.len();
            used += run.len();
            if run.is_empty() {
                continue;
            }
            // What this range is for.
            let era = if k + 1 == wards.len() { eras[min(1.0 + rng.below(eras.len()) as f64, last as f64) as usize] } else { eras[min(rng.below(2) as f64, last as f64) as usize] };
            let role: u8 = if k + 1 == wards.len() {
                if !did_hall {
                    did_hall = true;
                    0
                } else if !did_chapel && (monk || rng.chance(0.55)) {
                    did_chapel = true;
                    2
                } else if lived && rng.chance(0.5) {
                    4
                } else {
                    1
                }
            } else if !did_kitchen && rng.chance(0.6) {
                did_kitchen = true;
                3
            } else {
                5
            };
            let storeys = match role {
                0 => 2 + rng.below(2),
                1 | 4 => 2 + rng.below(if k + 1 == wards.len() { 3 } else { 2 }),
                2 => 1,
                3 => 1 + rng.below(2),
                _ => 1,
            };
            // A range is as deep as its floors can be carried: either one
            // file of rooms within a joist span, or two files with a spine
            // wall between them, or, for a hall, one wide room on an arcade.
            let deep = min(2.0 * JOIST + SPINE, match role {
                0 => rng.range(8.0, 10.6),
                2 => rng.range(7.5, 10.0),
                3 => rng.range(6.0, 9.4),
                5 => rng.range(5.0, 8.6),
                _ => rng.range(5.2, 10.4),
            });
            let part = 100 + cells.len();
            lay_range(&mut cells, &mut flights, &w, &towers, &run, k, era, role, storeys, deep, hh, lived, rng, part);
            // A range that found no room for its hall has not built one, and
            // the next range tries again.
            if role == 0 {
                did_hall = cells.iter().any(|c| c.name == "great hall");
            }
        }
        // What stands loose in the ward.
        if k + 1 < wards.len() || wards.len() == 1 {
            let c = middle(&w.ring);
            yard.push(("well", c, p2(1.3, 1.3), 0.0));
        }
    }
    if cells.is_empty() {
        lost[5] += 1;
        return None;
    }

    // ---- rooms inside the towers and the great tower
    for i in 0..towers.len() {
        let t = towers[i];
        if t.storeys == 0 {
            continue;
        }
        let keep_t = t.role == 2;
        // The wall of a great tower is 3 to 3.5 m thick at the foot. A mural
        // tower is thinner, because it carries less and is built later.
        let r = t.r - if keep_t { KEEP_WALL } else { 0.95 };
        if r < 1.6 {
            continue;
        }
        let names: Vec<&'static str> = if keep_t {
            keep_rooms(pick, t.storeys, lived, rng)
        } else {
            tower_rooms(pick, t.storeys, t.role, rng)
        };
        // The largest square that fits the shaft, turned with the tower.
        let k = if t.sides == 4 { r * 0.95 } else { r * 0.68 };
        if k < 1.3 {
            continue;
        }
        let d = p2(cos(t.turn), sin(t.turn));
        let e = left(d);
        // A great tower climbs by a turret that stands out from one face. A
        // mural tower climbs by a newel in the middle of its own shaft, and
        // its upper floors are rings of stone round the well.
        let out_stair = keep_t || k > 4.2;
        // A spiral stair is built of stone steps, each cantilevered off the
        // newel, and a step cannot reach far. The usual castle newel is 2.2
        // to 2.6 m across the outside of the steps, never more.
        let sr = if out_stair { limit(k * 0.3, 1.5, 1.72) } else { limit(k * 0.55, 0.9, 1.3) };
        let well = if out_stair { 0.0 } else { sr + 0.25 };
        // A floor that would span further than its joists reach is halved by
        // a cross wall, which is how every great tower of this size is built.
        let cross = keep_t && 2.0 * k > JOIST;
        let mut lowest = t.foot;
        let mut highest = t.foot;
        for (f, name) in names.iter().enumerate() {
            let z = t.foot + if keep_t { 0.4 } else { 0.0 } + f as f64 * hh;
            if z + hh > t.top + 0.6 {
                break;
            }
            if name.is_empty() && !cross {
                continue;
            }
            let state = *name == "great hall" || *name == "throne room";
            let lofty = state && names.get(f + 1).map_or(false, |n| n.is_empty()) && z + 2.0 * hh < t.top + 0.6;
            let (zone, light, _) = room_of(name);
            let corner = |u: f64, v: f64| p2(t.at.x + d.x * u + e.x * v, t.at.y + d.y * u + e.y * v);
            let mut made = false;
            if cross {
                // Two rooms, each within a joist span of the cross wall.
                let half = (2.0 * k - CROSS) / 2.0;
                let aisle = if min(half, 2.0 * k) > JOIST { 0.5 } else { 0.0 };
                let back = if name.is_empty() { "study" } else { behind(name, 1, f) };
                let mut parts = vec![(*name, -k, k, -k, -k + half)];
                if *name == "great hall" {
                    // The low end of the hall lies behind the cross wall.
                    parts.push(("screens passage", -k, -k + 2.8, k - half, k));
                    parts.push(("buttery", -k + 2.8, k, k - half, k));
                } else {
                    parts.push((back, -k, k, k - half, k));
                }
                for (nm, u0, u1, v0, v1) in parts {
                    if nm.is_empty() {
                        continue;
                    }
                    let lofty = lofty && nm == *name;
                    let c = [corner(u0, v0), corner(u1, v0), corner(u1, v1), corner(u0, v1)];
                    let (zn, li, _) = room_of(nm);
                    let cell = Cell {
                        name: nm, c, storey: 0, level: z, clear: if lofty { hh * 2.0 - DECK } else { hh - DECK }, zone: zn, light: li,
                        era: t.era, part: i, owner: NONE, dim: false, tall: lofty, mural: true,
                        hole: 0.0, shaft: false, way_out: false, glass: 0.0, aisle,
                    };
                    if free(&cells, &cell, hh) {
                        cells.push(cell);
                        made = true;
                    }
                }
                let _ = (zone, light);
            } else {
                let c = [corner(-k, -k), corner(k, -k), corner(k, k), corner(-k, k)];
                let cell = Cell {
                    name, c, storey: 0, level: z, clear: if lofty { hh * 2.0 - DECK } else { hh - DECK }, zone, light,
                    era: t.era, part: i, owner: NONE, dim: false, tall: lofty, mural: true,
                    hole: if f == 0 { 0.0 } else { well }, shaft: well > 0.1,
                    way_out: well > 0.1 && wards.iter().any(|w| mag(w.level + 0.35 - t.foot) < 1.4),
                    glass: 0.0,
                    aisle: if 2.0 * k > JOIST && !keep_t { 0.5 } else { 0.0 },
                };
                if free(&cells, &cell, hh) {
                    cells.push(cell);
                    made = true;
                }
            }
            if made {
                if lowest > highest - 0.01 {
                    lowest = z;
                }
                highest = z;
            }
        }
        if highest - lowest < hh * 0.8 {
            continue;
        }
        if out_stair {
            // Not where the cross wall ends, but beside it, or its doors
            // would open on to masonry.
            let foot = step(step(t.at, d, k), e, if cross { -0.5 * k } else { 0.0 });
            // The turret stands out from the face the tower is turned to, and
            // its treads reach a metre into the room behind it.
            flights.push(Flight {
                at: step(foot, d, sr), r: sr, from: lowest, to: highest, sort: 0, era: t.era,
                mouth: foot, face: d,
            });
        } else {
            flights.push(Flight { at: t.at, r: sr, from: lowest, to: highest, sort: 1, era: t.era,
                mouth: t.at, face: p2(0.0, 0.0) });
        }
    }

    // ---- levels, storeys and the ladder of floors
    let mut low = 1.0e9;
    for c in cells.iter() {
        low = min(low, c.level);
    }
    for c in cells.iter_mut() {
        c.storey = max(0.0, ((c.level - low) / hh + 0.35).floor()) as usize;
    }

    // ---- laws of the plan
    for i in 0..cells.len() {
        let c = &cells[i];
        if quad_area(&c.c) < 3.4 {
            lost[6] += 1;
            if strict {
                return None;
            }
        }
        for k in 0..4 {
            let (p, q, r) = (c.c[k], c.c[(k + 1) % 4], c.c[(k + 2) % 4]);
            if (q.x - p.x) * (r.y - q.y) - (q.y - p.y) * (r.x - q.x) < 1e-4 {
                lost[6] += 1;
                if strict {
                    return None;
                }
            }
        }
    }
    for i in 0..cells.len() {
        for j in 0..i {
            // Whatever storey they are counted to: a floor that comes in
            // waist-high over another floor is no room at all.
            if mag(cells[i].level - cells[j].level) > hh * 0.7 {
                continue;
            }
            if clash(&cells[i].c, &cells[j].c, 0.04) {
                lost[7] += 1;
                if strict {
                    return None;
                }
            }
        }
    }

    // ---- the floor between two storeys needs its own depth
    // A room standing under another room cannot be as tall as the gap: the
    // joists, the boards and the ceiling take DECK of it. A range that steps
    // down the rock leaves less, and a room left under 2 m is no room.
    for i in 0..cells.len() {
        let mut lid = 1.0e9;
        for j in 0..cells.len() {
            if j == i || cells[j].level < cells[i].level + 1.2 {
                continue;
            }
            if clash(&cells[i].c, &cells[j].c, -0.3) {
                lid = min(lid, cells[j].level);
            }
        }
        if lid < 1.0e8 {
            cells[i].clear = min(cells[i].clear, lid - cells[i].level - DECK);
            if cells[i].tall && cells[i].clear < 5.4 {
                cells[i].tall = false;
            }
        }
        // A floor that reaches further than its joists is carried on an
        // arcade down the middle of the room. An aisled hall is what that
        // looks like when it is built.
        let k = &cells[i];
        let span = min(dist2(k.c[0], k.c[1]), dist2(k.c[0], k.c[3]));
        if !k.tall && k.aisle < 0.01 && span > JOIST {
            cells[i].aisle = 0.5;
        }
    }
    cells.retain(|k| k.clear > 2.0);
    if cells.is_empty() {
        return None;
    }

    // ---- the stair turrets, which are rooms like any other
    // A stair of stone is a space people stand in, and the way out of an
    // upper room is measured through its door into that space, not through
    // the air. Without this the escape route stops dead at the first floor.
    // A turret that would stand inside a room, or whose roof would come up
    // through the floor of one above it, is not built where it was
    // meant to be: its rooms get another one below, where there is a place.
    flights.retain(|f| f.sort != 0 || !cells.iter().any(|c| {
        c.level + c.clear > f.from && inside(&c.c.to_vec(), f.at) > -(f.r - 0.15)
    }));
    for f in flights.iter() {
        turret_rooms(&mut cells, f, &wards, low, hh);
    }
    // Every group of rooms that no stair serves gets a turret of its own on
    // the side of the ward, for as long as there is a place for one.
    for _ in 0..40 {
        let (links, got) = doors(&cells, &flights, &wards, hh);
        let mut shut: Vec<usize> = (0..cells.len()).filter(|i| !got[*i] && cells[*i].name != TURRET).collect();
        shut.sort_by(|a, b| quad_area(&cells[*b].c).partial_cmp(&quad_area(&cells[*a].c)).unwrap_or(std::cmp::Ordering::Equal));
        if shut.is_empty() {
            // Everything can be reached. What lies too far from a way out
            // gets a stair of its own.
            let far = travel(&cells, &links);
            // Where the farthest room has no place for one, a room on the way
            // to it may have.
            if far.iter().any(|d| *d > 74.0 && *d < 1.0e8) {
                shut = (0..cells.len()).filter(|i| far[*i] > 34.0 && far[*i] < 1.0e8 && cells[*i].name != TURRET).collect();
            }
            shut.sort_by(|a, b| far[*b].partial_cmp(&far[*a]).unwrap_or(std::cmp::Ordering::Equal));
        }
        match shut.iter().find_map(|i| new_turret(&cells, *i, &flights, &towers, &wards, hh)) {
            Some(f) => {
                flights.push(f);
                turret_rooms(&mut cells, &f, &wards, low, hh);
            }
            None => break,
        }
    }
    // A turret can go deeper than any room did before it, so the storeys are
    // counted from its foot.
    let low = cells.iter().map(|c| c.level).fold(1.0e9, min);
    for c in cells.iter_mut() {
        c.storey = max(0.0, ((c.level - low) / hh + 0.35).floor()) as usize;
    }

    // ---- doors, and whether everything can be reached
    // Everything has to be reachable. Rooms that no door and no stair can
    // bring anybody to are not built: a castle is not a set of sealed boxes.
    let mut links = Vec::new();
    let mut given_up = 0;
    for _ in 0..3 {
        let (l, got) = doors(&cells, &flights, &wards, hh);
        links = l;
        if got.iter().all(|g| *g) {
            break;
        }
        let keep: Vec<bool> = got.clone();
        given_up += cells.iter().enumerate().filter(|(i, c)| !keep[*i] && c.name != TURRET).count();
        let mut out: Vec<Cell> = Vec::new();
        for (i, c) in cells.iter().enumerate() {
            if keep[i] {
                out.push(c.clone());
            }
        }
        if out.len() == cells.len() || out.is_empty() {
            break;
        }
        cells = out;
    }
    let given = household(&mut cells, lived, hh);
    let (links2, got) = doors(&cells, &flights, &wards, hh);
    links = links2;
    let _ = &links;
    if !got.iter().all(|g| *g) {
        lost[5] += 1;
        if strict {
            return None;
        }
    }
    if cells.is_empty() {
        return None;
    }

    // ---- the road up to the gate
    let gate_seg = segs[gates[0]];
    let gate_mid = mid(gate_seg.a, gate_seg.b);
    let gate_out = {
        let n = left(way(gate_seg.a, gate_seg.b));
        p2(-n.x, -n.y)
    };
    let mut road_line: Vec<V2> = vec![step(gate_mid, gate_out, -2.0)];
    {
        let mut p = step(gate_mid, gate_out, 3.0);
        road_line.push(p);
        let hair = pick[GATE] == 5 || crest > wide * 0.3;
        for i in 0..26 {
            let swing = if hair { sin(i as f64 * 0.72) * 0.62 } else { sin(i as f64 * 0.31) * 0.2 };
            let d = turn_of(gate_out, swing);
            p = step(p, d, wide * 0.085);
            road_line.push(p);
            if land.high(p.x, p.y) < max(land.wet, land.crest * 0.05) + 1.0 && i > 6 {
                break;
            }
            // The ground that was brought ends here, and the world goes on.
            if land.found.is_some() && max(mag(p.x), mag(p.y)) > land.half - 2.0 {
                road_line.pop();
                break;
            }
        }
    }

    // ---- tests, the questions somebody who lived here would ask
    let mut tests: Vec<(&'static str, bool)> = Vec::new();
    let has_well = yard.iter().any(|y| y.0 == "well") || cells.iter().any(|c| c.name == "undercroft");
    tests.push(("A well or a cistern stands within the walls", has_well));
    let keep_tall = towers.iter().all(|t| t.role == 2 || t.top <= keep_top + 0.1);
    tests.push(("The great tower is the tallest thing on the rock", keep_tall));
    // A postern: a small door on the far side from the gate.
    let far = step(gate_mid, gate_out, -(wide * 0.8));
    let postern = segs.iter().any(|s| s.ward == 0 && dist2(mid(s.a, s.b), far) < wide * 0.55 && !gates.contains(&0));
    tests.push(("A postern leads out away from the gate", postern || wards.len() > 1));
    let mut walk = 0.0;
    for c in cells.iter() {
        let mut near = 1.0e9;
        for f in flights.iter() {
            if f.from - 0.6 <= c.level && c.level <= f.to + hh {
                near = min(near, dist2(quad_mid(&c.c), f.at));
            }
        }
        walk = max(walk, near);
    }
    tests.push(("Nothing is more than 60 m of walking from the nearest stair", walk < 60.0));
    if lived {
        let has = |n: &str| cells.iter().any(|c| c.name == n);
        tests.push(("It could be lived in: a kitchen, a bathroom, a living room and two ways out", has("kitchen") && has("bathroom") && has("living room") && gates.len() + 1 >= 2));
    }
    let mut score = 0.0;
    for t in tests.iter() {
        if !t.1 {
            score -= 6.0;
        }
    }
    // A plan that was drawn with its hall and kitchen is better than one where
    // another room had to take their place.
    score -= 4.0 * given as f64;
    // Nor does anybody choose a plan with a room too far from a way out.
    let far = travel(&cells, &links).into_iter().filter(|d| *d < 1.0e8).fold(0.0, max);
    if far > 74.0 {
        score -= 8.0 + (far - 74.0);
    }
    // Wishes.
    let mut open_ward = 0.0;
    for w in wards.iter() {
        let a = ring_area(&w.ring);
        let mut built = 0.0;
        for c in cells.iter() {
            if c.storey == 0 && inside(&w.ring, quad_mid(&c.c)) > -1.0 {
                built += quad_area(&c.c);
            }
        }
        open_ward += max(0.0, a - built);
    }
    score += 4.0 * limit(open_ward / max(1.0, ring_area(&wards[0].ring)) * 1.4, 0.0, 1.0);
    // The wall follows the edge of the buildable ground.
    let mut hug = 0.0;
    let mut count = 0.0;
    for p in wards[0].ring.iter() {
        let drop_ = land.bare(p.x, p.y) - land.bare(p.x + 7.0 * (p.x) / max(1.0, dist2(p2(0.0, 0.0), *p)), p.y + 7.0 * (p.y) / max(1.0, dist2(p2(0.0, 0.0), *p)));
        hug += limit(drop_ / 5.0, 0.0, 1.0);
        count += 1.0;
    }
    score += 5.0 * hug / max(1.0, count);
    // Earth and rock that has to be moved is work: the less, the better.
    if land.found.is_some() {
        let mut moved = 0.0;
        for w in wards.iter() {
            for p in w.ring.iter() {
                moved += mag(land.bare(p.x, p.y) - w.level) / w.ring.len() as f64;
            }
        }
        score -= 0.6 * moved / wards.len() as f64;
    }
    // Towers that are round or many-sided.
    let mut curved = 0.0;
    for t in towers.iter() {
        if t.sides != 4 {
            curved += 1.0;
        }
    }
    score += 3.0 * curved / max(1.0, towers.len() as f64);
    // Rooms that look both ways.
    let mut both = 0.0;
    for c in cells.iter() {
        if c.light && c.zone != Zone::Pass && c.mural {
            both += 1.0;
        }
    }
    score += 3.0 * limit(both / max(1.0, cells.len() as f64) * 2.0, 0.0, 1.0);
    score += 0.004 * cells.len() as f64 * min(ask.wide, 200.0);

    Some(Plan {
        tall: ask.tall, pick: pick.clone(), land, wards, towers, segs, cells, links, flights, gates, left: given_up,
        road: road_line, eras, hh, score, tried: 0, lost: [0; 8], tests, yard,
    })
}

/// What the storeys of the great tower hold, from the bottom up.
fn keep_rooms(pick: &Vec<usize>, storeys: usize, lived: bool, rng: &mut Rng) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    let dungeon = pick[DEPTH] == 7;
    out.push(if dungeon { "dungeon" } else { "undercroft" });
    if storeys > 1 {
        out.push(if pick[DEPTH] == 6 { "throne room" } else { "great hall" });
    }
    if storeys > 2 {
        out.push(if pick[DEPTH] == 3 { "library" } else { "solar" });
    }
    while out.len() < storeys {
        let k = out.len();
        out.push(match (k, lived) {
            (_, true) if k % 3 == 0 => "bedroom",
            (_, true) if k % 3 == 1 => "living room",
            (_, true) => "bathroom",
            _ => ["bedchamber", "chamber", "study", "armoury", "treasury"][rng.below(5)],
        });
    }
    // The hall of a great tower stands two storeys high, with nothing over it,
    // wherever there is a storey to spare.
    if storeys > 3 {
        out.insert(2, "");
    }
    out.truncate(storeys);
    out
}

/// What a mural tower holds.
fn tower_rooms(pick: &Vec<usize>, storeys: usize, role: u8, rng: &mut Rng) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if role == 1 {
        out.push("guard room");
    } else {
        out.push(["guard room", "store", "armoury", "undercroft"][rng.below(4)]);
    }
    while out.len() < storeys {
        out.push(match rng.below(6) {
            0 => "bedchamber",
            1 => if pick[DEPTH] == 3 { "library" } else { "study" },
            2 => "armoury",
            3 => "chamber",
            4 => "wall chamber",
            _ => "guard room",
        });
    }
    out.truncate(max(1.0, storeys as f64) as usize);
    out
}

/// Lays the rooms of one range along a run of sides of a ward.
///
/// Every room is a true rectangle: its end walls stand square to the curtain
/// it is built against, not along the mitre where two curtains meet. A room
/// that is square can be fitted out properly, with a hearth on a wall, a
/// table down its length and seats in its window embrasures, and the little
/// wedges left over at the corners of the ward are given to the corner
/// chambers in the thickness of the wall.
fn lay_range(
    cells: &mut Vec<Cell>, flights: &mut Vec<Flight>, w: &Ward, towers: &Vec<Tower>, run: &Vec<usize>, _ward: usize,
    era: usize, role: u8, storeys: usize, deep: f64, hh: f64, lived: bool, rng: &mut Rng, part: usize,
) {
    let n = w.ring.len();
    let face = inset(&w.ring, w.t);
    // The rock under one range does not lie level, so a range sits a half
    // storey above or below its neighbours. Within one range the floors are
    // level, or no wall between two of its rooms would be in doubt.
    // Only stores stand half in the ground: a chapel, a kitchen and the rooms
    // of a house begin at the ward or above it.
    let drop_ = max(rng.range(-1.4, 1.4).floor(), if role == 0 { -1.0 } else { 0.0 }) * hh * 0.5;
    let mut lowest = w.level + 0.35;
    let mut highest = w.level + 0.35;
    let mut last_in = (p2(0.0, 0.0), p2(0.0, 0.0));
    let mut own = (0.0, 0.0);
    for (k, side) in run.iter().enumerate() {
        let i = *side;
        let j = (i + 1) % n;
        let (p0, p1) = (face[i], face[j]);
        let l = dist2(p0, p1);
        if l < 5.0 {
            continue;
        }
        // The back of the range runs parallel to this curtain, so the rooms
        // between them are rectangles.
        let dir = way(p0, p1);
        let into = left(dir);
        // The range stops short of the towers that stand on this side: a
        // drum that came through the wall would bulge into the rooms.
        let (mut from, mut upto) = (0.0, l);
        let drums = towers.iter().filter(|t| t.top > w.level).map(|t| (t.at, t.r + 0.25))
            .chain(flights.iter().filter(|f| f.to > w.level - 1.0).map(|f| (f.at, f.r + 0.4)));
        for (at, r) in drums {
            let q = p2(at.x - p0.x, at.y - p0.y);
            let (u, v) = (q.x * dir.x + q.y * dir.y, q.x * into.x + q.y * into.y);
            let near = limit(v, 0.0, deep) - v;
            if mag(near) >= r {
                continue;
            }
            let half = root(r * r - near * near);
            if u + half < from || u - half > upto {
                continue;
            }
            if u < (from + upto) / 2.0 {
                from = max(from, u + half);
            } else {
                upto = min(upto, u - half);
            }
        }
        let (p0, p1) = (step(p0, dir, from), step(p0, dir, upto));
        let l = upto - from;
        if l < 5.0 {
            continue;
        }
        let q0 = step(p0, into, deep);
        let q1 = step(p1, into, deep);
        last_in = (q0, q1);
        // A gallery along the inner face, where the period wants one.
        let gallery = deep > 9.0 && (role == 1 || role == 4 || role == 2) && rng.chance(0.55);
        let gdeep = if gallery { rng.range(2.2, 3.0) } else { 0.0 };
        let (r0, r1) = (step(p0, into, deep - gdeep), step(p1, into, deep - gdeep));
        let names = range_rooms(role, storeys, l, era, lived, k, run.len(), rng);
        own = (w.level + 0.35 + drop_, w.level + 0.35 + (names.len() - 1) as f64 * hh + drop_);
        for (f, row) in names.iter().enumerate() {
            let z = w.level + 0.35 + f as f64 * hh + drop_;
            lowest = min(lowest, z);
            highest = max(highest, z);
            let mut u = 0.0;
            let total: f64 = row.iter().map(|r| r.1).sum();
            for (name, share) in row.iter() {
                let u1 = u + l * share / max(total, 1e-6);
                let (a, b) = (step(p0, dir, u), step(p0, dir, u1));
                let (c, d) = (step(r0, dir, u1), step(r0, dir, u));
                u = u1;
                if name.is_empty() {
                    continue;
                }
                let (zone, light, _) = room_of(name);
                let tall = *name == "great hall" || *name == "chapel" || *name == "throne room";
                // A great room takes three storeys: nothing is laid out over it.
                let clear = if tall { hh * 3.0 - DECK } else { hh - DECK };
                let front = dist2(a, d);
                // Joists span the shorter way across a room, and a room open
                // to its roof is carried by the roof, which spans further.
                let span = min(dist2(a, b), front);
                let most = if tall { SPAN } else { JOIST };
                let whole = *name == "screens passage" || *name == "cross passage"
                    || *name == "gallery" || *name == "mural passage" || *name == "hall";
                if tall || whole || span <= most {
                    // One room the whole depth of the range. Only where even
                    // the shorter way is further than the timber reaches does
                    // a row of piers come down its middle, and that is what
                    // an aisled hall is.
                    let aisle = if span > most { 0.5 } else { 0.0 };
                    let cell = Cell {
                        name, c: [a, b, c, d], storey: 0, level: z, clear, zone, light,
                        era, part, owner: NONE, dim: false, tall, mural: true, hole: 0.0, shaft: false, way_out: false,
                        glass: 0.0, aisle,
                    };
                    if free(cells, &cell, hh) {
                        cells.push(cell);
                    }
                } else {
                    // Two files of rooms with a spine wall between them. The
                    // room on the curtain keeps the name; the one behind it
                    // is what the house needs next to that room.
                    let cut = (front - SPINE) * 0.54;
                    let (a2, b2) = (step(a, into, cut), step(b, into, cut));
                    let (a3, b3) = (step(a2, into, SPINE), step(b2, into, SPINE));
                    let outer = Cell {
                        name, c: [a, b, b2, a2], storey: 0, level: z, clear, zone, light,
                        era, part, owner: NONE, dim: false, tall: false, mural: true, hole: 0.0, shaft: false, way_out: false,
                        glass: 0.0, aisle: 0.0,
                    };
                    let back = behind(name, role, f);
                    let (bz, bl, _) = room_of(back);
                    let inner = Cell {
                        name: back, c: [a3, b3, c, d], storey: 0, level: z, clear,
                        zone: bz, light: bl, era, part, owner: NONE, dim: false, tall: false, mural: false,
                        hole: 0.0, shaft: false, way_out: false, glass: 0.0, aisle: 0.0,
                    };
                    if free(cells, &outer, hh) {
                        cells.push(outer);
                    }
                    if free(cells, &inner, hh) {
                        cells.push(inner);
                    }
                }
            }
            if gallery {
                let cell = Cell {
                    name: "gallery", c: [r0, r1, q1, q0], storey: 0, level: z, clear: hh - DECK,
                    zone: Zone::Pass, light: true, era, part, owner: NONE, dim: false, tall: false, mural: false,
                    hole: 0.0, shaft: false, way_out: false, glass: 0.0, aisle: 0.0,
                };
                if free(cells, &cell, hh) {
                    cells.push(cell);
                }
            }
        }
    }
    // A stair turret standing out from the inner face at the end of the run.
    // Its treads reach a little way into the range, so that every storey of
    // the range is joined to the one below it.
    if storeys > 1 && dist2(last_in.0, last_in.1) > 1.0 && own.1 - own.0 > hh * 0.8 {
        let inward = left(way(last_in.0, last_in.1));
        // The turret is the stone shell round a newel 2.4 m across, so its
        // own outside is that plus a wall each side.
        let r = 1.62;
        // It stands where it cuts into no other room and no tower, and
        // rather beside ordinary rooms of its own than beside the hall.
        let mut best = (1.0e9, 0.78);
        for (i, t) in [0.78, 0.22, 0.65, 0.35, 0.5, 0.88, 0.12].iter().enumerate() {
            let seat = p2(lerp(last_in.0.x, last_in.1.x, *t), lerp(last_in.0.y, last_in.1.y, *t));
            let at = step(seat, p2(-inward.x, -inward.y), r);
            let mut score = i as f64 * 0.1;
            for c in cells.iter() {
                if c.level > own.1 + hh || c.level + c.clear < own.0 || inside(&c.c.to_vec(), at) < -(r + 0.4) {
                    continue;
                }
                score += if c.part != part { if c.tall { 60.0 } else { 20.0 } } else if c.tall { 5.0 } else { 0.0 };
            }
            for t in towers.iter() {
                if t.top > w.level && dist2(t.at, at) < t.r + r + 0.4 {
                    score += 15.0;
                }
            }
            if score < best.0 {
                best = (score, *t);
            }
        }
        let seat = p2(lerp(last_in.0.x, last_in.1.x, best.1), lerp(last_in.0.y, last_in.1.y, best.1));
        flights.push(Flight {
            at: step(seat, p2(-inward.x, -inward.y), r), r,
            from: own.0, to: own.1, sort: 0, era,
            mouth: seat, face: p2(-inward.x, -inward.y),
        });
    }
    let _ = (lowest, highest);
}

/// What stands behind a room, on the ward side of the spine wall. A castle
/// is deep: the room on the curtain looks out over the ditch and the room
/// behind it looks into the ward, and the two are not the same room.
fn behind(name: &str, role: u8, storey: usize) -> &'static str {
    match name {
        "undercroft" | "wine cellar" => "store",
        "castle kitchen" => "medieval pantry",
        "bakehouse" | "brewhouse" => "store",
        "solar" => "study",
        "great chamber" => "bedchamber",
        "bedchamber" | "chamber" => "wall chamber",
        "library" => "study",
        "guard room" | "armoury" => "store",
        "dormitory" => "cross passage",
        "stables" | "byre" => "store",
        "workshop" => "store",
        "kitchen" => "pantry",
        "living room" => "dining room",
        "bedroom" => "bathroom",
        "buttery" | "medieval pantry" => "store",
        "store" => "cross passage",
        _ => {
            if role == 1 && storey > 0 {
                "gallery"
            } else {
                "store"
            }
        }
    }
}

/// Whether a room can stand where it is drawn, without sharing floor with one
/// that already stands there.
fn free(cells: &Vec<Cell>, c: &Cell, hh: f64) -> bool {
    if quad_area(&c.c) < 3.4 {
        return false;
    }
    for k in 0..4 {
        let (p, q, r) = (c.c[k], c.c[(k + 1) % 4], c.c[(k + 2) % 4]);
        if (q.x - p.x) * (r.y - q.y) - (q.y - p.y) * (r.x - q.x) < 1e-4 {
            return false;
        }
    }
    for o in cells.iter() {
        if mag(o.level - c.level) > hh * 0.7 {
            continue;
        }
        if clash(&o.c, &c.c, 0.04) {
            return false;
        }
    }
    true
}

/// What the household of a castle cannot do without: the names that answer for
/// each purpose, and the least floor it takes, in square metres.
const HOUSEHOLD: [(&str, &[&str], f64); 6] = [
    ("great hall", &["great hall", "throne room", "living room"], 36.0),
    ("castle kitchen", &["castle kitchen", "kitchen"], 14.0),
    ("solar", &["solar", "great chamber", "living room"], 14.0),
    ("chapel", &["chapel"], 12.0),
    ("medieval pantry", &["medieval pantry", "pantry", "buttery"], 5.0),
    ("bedchamber", &["bedchamber", "chamber", "bedroom", "dormitory"], 8.0),
];

/// The height from a room's floor to the floor of the lowest room above it.
fn over(cells: &Vec<Cell>, i: usize) -> f64 {
    let k = &cells[i];
    let mut up = 1.0e9;
    for (j, o) in cells.iter().enumerate() {
        if j != i && o.level > k.level + 1.2 && clash(&k.c, &o.c, -0.3) {
            up = min(up, o.level - k.level);
        }
    }
    up
}

/// Whether any room serves this purpose.
fn served(cells: &Vec<Cell>, names: &[&str]) -> bool {
    cells.iter().any(|c| names.contains(&c.name))
}

/// Whether a room has a wall to the open air that is long enough for a window.
fn outlook(cells: &Vec<Cell>, i: usize, hh: f64) -> bool {
    (0..4).any(|s| dist2(cells[i].c[s], cells[i].c[(s + 1) % 4]) > 1.8 && across(cells, i, s, hh) == NONE)
}

/// What a room is called that can be given up for the low end of a hall.
const SPARE: [&str; 11] = ["store", "chamber", "wall chamber", "study", "garderobe", "guard room", "gallery", "cross passage", "armoury", "workshop", "wine cellar"];

/// Whether a room lies on the floor of a hall and no further off than `most`.
fn beside_hall(h: &Cell, c: &Cell, most: f64) -> bool {
    c.part == h.part && mag(c.level - h.level) <= 1.0 && dist2(quad_mid(&c.c), quad_mid(&h.c)) < most
}

/// How many of the two rooms of its low end a hall still lacks.
fn lacking(cells: &Vec<Cell>, i: usize) -> usize {
    let has = |names: &[&str], most: f64| cells.iter().enumerate().any(|(j, c)| j != i && beside_hall(&cells[i], c, most) && names.contains(&c.name));
    2 - has(&["screens passage"], 34.0) as usize - has(&["buttery", "medieval pantry", "castle kitchen"], 1.0e9) as usize
}

/// Whether a hall here can have its screens passage and its buttery: in rooms
/// beside it, or behind a screen across its own end.
fn low_end(cells: &Vec<Cell>, i: usize) -> bool {
    let h = &cells[i];
    let lacks = lacking(cells, i);
    let spare = cells.iter().enumerate().filter(|(j, c)| *j != i && beside_hall(h, c, 34.0) && SPARE.contains(&c.name)).count();
    let long = max(dist2(h.c[0], h.c[1]), dist2(h.c[1], h.c[2]));
    lacks <= spare || !h.shaft && long > if lacks - spare == 1 { 6.7 } else { 9.4 }
}

/// A walk with right-angled turns, as the rule for escape measures it.
fn paces(a: V2, b: V2) -> f64 {
    mag(a.x - b.x) + mag(a.y - b.y)
}

/// How far it is from the back of every room to the open air or to a stair
/// that leads there, through the doors.
fn travel(cells: &Vec<Cell>, links: &Vec<Link>) -> Vec<f64> {
    let n = cells.len();
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut way: Vec<f64> = vec![1.0e9; links.len()];
    for (x, g) in links.iter().enumerate() {
        for i in [g.a, g.b] {
            if i >= n || cells[i].way_out {
                way[x] = 0.0;
            } else {
                at[i].push(x);
            }
        }
    }
    for _ in 0..n {
        let mut done = true;
        for on in at.iter() {
            for x in on {
                for y in on {
                    let d = way[*y] + paces(links[*x].at, links[*y].at) + if links[*x].up { 6.0 } else { 0.0 };
                    if d < way[*x] - 1e-6 {
                        way[*x] = d;
                        done = false;
                    }
                }
            }
        }
        if done {
            break;
        }
    }
    (0..n).map(|i| {
        if cells[i].way_out {
            return 0.0;
        }
        let back = |x: &usize| cells[i].c.iter().map(|c| paces(*c, links[*x].at)).fold(0.0, max);
        at[i].iter().map(|x| way[*x] + back(x)).fold(1.0e9, min)
    }).collect()
}

/// A great hall is at least this wide, in metres.
const SLIM: f64 = 4.6;

/// Gives every purpose the household needs a room. Where the ground left no
/// place for the range that would have held it, the best room that can be
/// spared takes it over, as the first floor of a great tower held the hall
/// where no other stood. Returns how many rooms had to change.
fn household(cells: &mut Vec<Cell>, lived: bool, hh: f64) -> usize {
    let mut given = 0;
    let mut no_hall: Vec<usize> = Vec::new();
    // A hall too narrow for its tables is a long gallery, where a household
    // walked on wet days between its portraits. Ours: the 4.6 m.
    let slim = |c: &Cell| min(dist2(c.c[0], c.c[1]), dist2(c.c[1], c.c[2])) < SLIM;
    for c in cells.iter_mut().filter(|c| c.name == "great hall" && slim(c)) {
        c.name = "long gallery";
        c.zone = Zone::Pass;
    }
    for _ in 0..5 {
        given += purposes(cells, lived, hh, &no_hall);
        // A hall that got no low end after all is a great chamber, and the
        // hall is looked for elsewhere.
        let poor: Vec<usize> = (0..cells.len()).filter(|i| cells[*i].name == "great hall" && lacking(cells, *i) > 0).collect();
        if poor.is_empty() {
            break;
        }
        for i in poor {
            cells[i].name = "great chamber";
            cells[i].zone = Zone::Private;
            no_hall.push(i);
        }
    }
    if !served(cells, HOUSEHOLD[0].1) {
        // Nowhere else to eat: a narrow hall is better than none.
        let mut best = (0.0, NONE);
        for (i, c) in cells.iter().enumerate() {
            if c.name == "long gallery" && quad_area(&c.c) > best.0 && low_end(cells, i) {
                best = (quad_area(&c.c), i);
            }
        }
        if best.1 != NONE {
            cells[best.1].name = "great hall";
            cells[best.1].zone = Zone::Public;
            given += purposes(cells, lived, hh, &no_hall);
        }
    }
    given
}

/// One round of it. The rooms in `no_hall` cannot be the hall.
fn purposes(cells: &mut Vec<Cell>, lived: bool, hh: f64, no_hall: &Vec<usize>) -> usize {
    let mut given = 0;
    // A room with no wall to the open air, or too narrow to live in, is a
    // store, whatever was planned.
    let poor: Vec<bool> = (0..cells.len()).map(|i| {
        let c = &cells[i];
        c.dim || c.clear < 2.2 || min(dist2(c.c[0], c.c[1]), dist2(c.c[1], c.c[2])) < 2.2 || !outlook(cells, i, hh)
    }).collect();
    for (c, bad) in cells.iter_mut().zip(poor.iter()) {
        if *bad && c.light && c.zone != Zone::Pass {
            store(c);
        }
    }
    // A hall that can have no low end is a great chamber.
    for i in 0..cells.len() {
        if cells[i].name == "great hall" && !low_end(cells, i) {
            cells[i].name = "great chamber";
            cells[i].zone = Zone::Private;
        }
    }
    // First the rooms that can be spared, then any that is not the only one
    // to serve another need of the household.
    for (turn, (name, names, least)) in HOUSEHOLD.iter().flat_map(|h| [(0, h), (1, h)]) {
        if served(cells, names) || (lived && *name == "chapel") {
            continue;
        }
        let hall = cells.iter().find(|c| HOUSEHOLD[0].1.contains(&c.name)).map(|c| (quad_mid(&c.c), c.level));
        let mut best = (-1.0e9, NONE);
        for (i, c) in cells.iter().enumerate() {
            let many = cells.iter().filter(|o| o.name == c.name).count();
            let spare = match c.name {
                "store" | "chamber" | "wall chamber" | "workshop" | "wine cellar" => true,
                "guard room" | "armoury" | "study" | "bedchamber" | "undercroft" | "stables" | "bakehouse" | "dormitory" => many > 1,
                TURRET | "garderobe" | "screens passage" => false,
                _ => turn == 1 && c.zone != Zone::Pass && HOUSEHOLD.iter().all(|h| !h.1.contains(&c.name) || cells.iter().filter(|o| h.1.contains(&o.name)).count() > 1),
            };
            let area = quad_area(&c.c);
            if !spare || c.shaft || area < if turn == 0 { *least } else { least * 0.7 } {
                continue;
            }
            // People live where there is daylight; stores can do without.
            if room_of(name).1 && poor[i] {
                continue;
            }
            if *name == "great hall" && (no_hall.contains(&i) || !low_end(cells, i)) {
                continue;
            }
            let mut score = min(area, room_of(name).2);
            // A hall or a chapel wants height as much as floor.
            if (*name == "great hall" || *name == "chapel") && over(cells, i) > hh * 2.0 && c.part >= 100 {
                score += 30.0;
            }
            if *name == "great hall" && min(dist2(c.c[0], c.c[1]), dist2(c.c[1], c.c[2])) < SLIM {
                score -= 60.0;
            }
            // The hall and the lord's rooms stand above the ground floor,
            // the kitchen and the pantry near the hall.
            if *name == "great hall" || *name == "solar" || *name == "bedchamber" {
                score += if c.storey > 0 { 12.0 } else { 0.0 };
            }
            if let Some((at, level)) = hall {
                if *name != "chapel" {
                    score -= 0.4 * dist2(quad_mid(&c.c), at) + 0.8 * mag(c.level - level);
                }
            }
            if score > best.0 {
                best = (score, i);
            }
        }
        if best.1 != NONE {
            let (zone, light, _) = room_of(name);
            let up = over(cells, best.1);
            let c = &mut cells[best.1];
            if (*name == "great hall" || *name == "chapel") && up > hh * 2.0 && c.part >= 100 {
                c.tall = true;
                c.clear = min(up, hh * 3.0) - DECK;
            }
            c.name = *name;
            c.zone = zone;
            c.light = light;
            given += 1;
        }
    }
    // A hall that took over a room still wants its low end: the two spare
    // rooms nearest to it become the screens passage and the buttery.
    let mut halls: Vec<usize> = (0..cells.len()).filter(|i| cells[*i].name == "great hall").collect();
    halls.sort_by(|a, b| quad_area(&cells[*b].c).partial_cmp(&quad_area(&cells[*a].c)).unwrap_or(std::cmp::Ordering::Equal));
    // A second hall too short for a low end of its own is a great chamber.
    while halls.len() > 1 {
        let c = &mut cells[halls[halls.len() - 1]];
        if max(dist2(c.c[0], c.c[1]), dist2(c.c[1], c.c[2])) > 11.0 {
            break;
        }
        c.name = "great chamber";
        c.zone = Zone::Private;
        halls.pop();
    }
    for h in halls {
        let (at, level, part) = (quad_mid(&cells[h].c), cells[h].level, cells[h].part);
        for (name, names) in [("screens passage", &["screens passage"][..]), ("buttery", &["buttery", "medieval pantry", "castle kitchen"][..])] {
            let same = |c: &Cell| c.part == part && mag(c.level - level) <= 1.0 && c.name != TURRET;
            if cells.iter().any(|c| same(c) && names.contains(&c.name) && (name == "buttery" || dist2(quad_mid(&c.c), at) < 34.0)) {
                continue;
            }
            let mut best = (34.0, NONE);
            for (i, c) in cells.iter().enumerate() {
                let spare = SPARE.contains(&c.name);
                let d = dist2(quad_mid(&c.c), at);
                if i != h && spare && same(c) && d < best.0 {
                    best = (d, i);
                }
            }
            if best.1 != NONE {
                let (zone, light, _) = room_of(name);
                let c = &mut cells[best.1];
                c.name = name;
                c.zone = zone;
                c.light = light;
                continue;
            }
            // No room to spare: the low end of the hall itself is boarded
            // off, as it was in the halls that gave the passage its name.
            let c = cells[h].clone();
            let (l, w) = (dist2(c.c[0], c.c[1]), dist2(c.c[1], c.c[2]));
            let cut = limit(max(l, w) * 0.27, 2.0, 2.8);
            if max(l, w) < cut + 4.6 || c.shaft {
                continue;
            }
            let t = 1.0 - cut / max(l, w);
            let at = |a: V2, b: V2| p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
            let mut end = c.clone();
            if l >= w {
                let (p, q) = (at(c.c[0], c.c[1]), at(c.c[3], c.c[2]));
                cells[h].c = [c.c[0], p, q, c.c[3]];
                end.c = [p, c.c[1], c.c[2], q];
            } else {
                let (p, q) = (at(c.c[0], c.c[3]), at(c.c[1], c.c[2]));
                cells[h].c = [c.c[0], c.c[1], q, p];
                end.c = [p, q, c.c[2], c.c[3]];
                end.mural = false;
            }
            let (zone, light, _) = room_of(name);
            end.name = name;
            end.zone = zone;
            end.light = light;
            end.tall = false;
            end.aisle = 0.0;
            cells.push(end);
        }
    }
    given
}

/// The doors that hang in one side of a room, in their order along it, and
/// the link each of them belongs to.
fn hung(p: &Plan, i: usize, side: usize) -> Vec<(Open, usize)> {
    let k = &p.cells[i];
    let n = p.cells.len();
    let (a, b) = (k.c[side], k.c[(side + 1) % 4]);
    let l = dist2(a, b);
    let d = way(a, b);
    let mut out: Vec<(Open, usize)> = Vec::new();
    for (x, g) in p.links.iter().enumerate() {
        // The door has to belong to the two rooms this wall divides, and it
        // has to stand on the line of this wall.
        if g.up || g.a != i && g.b != i || l < g.w + 0.7 {
            continue;
        }
        let other = if g.a == i { g.b } else { g.a };
        let off = (g.at.x - a.x) * d.y - (g.at.y - a.y) * d.x;
        let along_ = (g.at.x - a.x) * d.x + (g.at.y - a.y) * d.y;
        let near = if other < n && p.cells[other].part == k.part { CROSS + 0.1 } else { 0.6 };
        if mag(off) > near || along_ < 0.0 || along_ > l {
            continue;
        }
        let u = limit(along_, g.w / 2.0 + 0.3, l - g.w / 2.0 - 0.3);
        let head = min(k.clear - 0.4, if g.open { 3.2 } else { 2.25 });
        out.push((if g.open {
            void(u, g.w, 0.0, head, if k.era == 1 || k.era == 3 { Top::Pointed } else { Top::Round })
        } else {
            door(u, g.w, head)
        }, x));
    }
    out.sort_by(|x, y| x.0.u.partial_cmp(&y.0.u).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// Whether the walls of a room are drawn richer than the rest.
fn rich(k: &Cell) -> bool {
    k.tall || k.name == "solar" || k.name == "great chamber" || k.name == "library"
}

/// The glass each room gets, measured by drawing its outer walls aside.
fn daylight(p: &Plan) -> Vec<f64> {
    let mut m = Model::new();
    (0..p.cells.len()).map(|i| {
        let k = &p.cells[i];
        if !k.light || k.zone == Zone::Pass {
            return 0.0;
        }
        let (wall, _, dress) = stone_of(k.era, &p.pick);
        let mut glass = 0.0;
        for side in 0..4 {
            let (a, b) = (k.c[side], k.c[(side + 1) % 4]);
            if dist2(a, b) < 0.4 || across(&p.cells, i, side, p.hh) != NONE {
                continue;
            }
            let opens: Vec<Open> = hung(p, i, side).into_iter().map(|h| h.0).collect();
            glass += if side == 0 && k.mural {
                mural_face(&mut m, p, k, a, b, wall, dress, rich(k), &opens, &mut Vec::new())
            } else {
                inner_face(&mut m, p, k, a, b, wall, dress, rich(k), &opens, false, &mut Vec::new())
            };
        }
        glass
    }).collect()
}

/// Nobody is given a dark room to live in. The windows of the plan are
/// measured, a room that has too few becomes a store, and what it was meant
/// for goes to the next best room, until every lived-in room has daylight.
fn settle(p: &mut Plan) {
    let lived = p.cells.iter().any(|c| c.name == "living room");
    for round in 0..8 {
        let glass = daylight(p);
        let mut dark = 0;
        for (i, c) in p.cells.iter_mut().enumerate() {
            if c.light && c.zone != Zone::Pass && glass[i] < quad_area(&c.c) * 0.0805 {
                c.dim = true;
                store(c);
                dark += 1;
            }
        }
        if dark == 0 {
            break;
        }
        if round < 7 {
            household(&mut p.cells, lived, p.hh);
            p.links = doors(&p.cells, &p.flights, &p.wards, p.hh).0;
        }
    }
}

/// The rooms somebody can walk to from the ward, through doors that really
/// hang in a wall and up the stairs.
fn entered(p: &mut Plan) -> Vec<bool> {
    let n = p.cells.len();
    let hangs = |i: usize, x: usize| i < n && (0..4).any(|s| hung(p, i, s).iter().any(|h| h.1 == x));
    let keep: Vec<bool> = p.links.iter().enumerate().map(|(x, g)| g.up || hangs(g.a, x) || hangs(g.b, x)).collect();
    let mut at = keep.iter();
    p.links.retain(|_| at.next().map_or(false, |k| *k));
    let mut got: Vec<bool> = p.cells.iter().map(|c| c.way_out && c.name == TURRET).collect();
    loop {
        let mut more = false;
        for g in p.links.iter() {
            let (a, b) = (g.a >= n || got[g.a], g.b >= n || got[g.b]);
            if a != b {
                got[if a { g.b } else { g.a }] = true;
                more = true;
            }
        }
        if !more {
            return got;
        }
    }
}

/// A store is no way through, so a room that has become one can shut off the
/// room behind it. What nobody can reach is not built, and it is counted.
fn open_up(p: &mut Plan) {
    for _ in 0..p.cells.len() {
        p.links = doors(&p.cells, &p.flights, &p.wards, p.hh).0;
        let got = entered(p);
        if got.iter().all(|g| *g) {
            return;
        }
        p.left += p.cells.iter().zip(got.iter()).filter(|(c, g)| !**g && c.name != TURRET).count();
        p.cells = p.cells.iter().zip(got.iter()).filter(|(_, g)| **g).map(|(c, _)| c.clone()).collect();
    }
    p.links = doors(&p.cells, &p.flights, &p.wards, p.hh).0;
    entered(p);
}

/// Makes a store of a room.
fn store(c: &mut Cell) {
    let (zone, light, _) = room_of("store");
    c.name = "store";
    c.zone = zone;
    c.light = light;
}

/// The windows of a room people live in are wide enough to give it daylight
/// for `share` of its floor, as far as the wall between them allows.
fn daylit(mut f: Face, k: &Cell, l: f64, share: f64) -> Face {
    if k.light && k.zone != Zone::Pass && !f.loop_ {
        let n = max(1.0, (l / f.bay).floor());
        let need = quad_area(&k.c) * share / (n * max(0.8, min(f.head, k.clear - 0.45 - f.sill)));
        f.wide = limit(need, f.wide, max(f.wide, min(l / n - 0.9, 2.6)));
        if f.wide > 1.5 {
            f.lights = max(f.lights as f64, 3.0) as u8;
        }
    }
    f
}

/// The rooms of one storey of one side of a range: name and share of the run.
fn range_rooms(role: u8, storeys: usize, l: f64, era: usize, lived: bool, k: usize, runs: usize, rng: &mut Rng) -> Vec<Vec<(&'static str, f64)>> {
    let mut out: Vec<Vec<(&'static str, f64)>> = Vec::new();
    for f in 0..storeys {
        let mut row: Vec<(&'static str, f64)> = Vec::new();
        match role {
            // The hall range: an undercroft below, the hall over it with its
            // screens passage, buttery, pantry and kitchen beyond.
            0 => {
                if f == 0 {
                    if l > 20.0 {
                        row.push(("undercroft", 0.62));
                        row.push(("wine cellar", 0.38));
                    } else {
                        row.push(("undercroft", 1.0));
                    }
                } else if f == 1 {
                    if k == 0 && runs > 1 {
                        row.push(("castle kitchen", 1.0));
                    } else if l > 26.0 {
                        // Buttery and pantry at the low end, then the screens
                        // passage, then the hall, with the solar beyond the
                        // dais at the high end.
                        row.push(("buttery", 0.09));
                        row.push(("medieval pantry", 0.09));
                        row.push(("screens passage", 0.1));
                        row.push(("great hall", 0.56));
                        row.push(("solar", 0.16));
                    } else {
                        row.push(("buttery", 0.1));
                        row.push(("screens passage", 0.12));
                        row.push(("great hall", 0.78));
                    }
                } else if l > 26.0 {
                    // Over the open height of the hall nothing stands. Only
                    // the blocks at each end of the range carry a storey.
                    row.push(("great chamber", 0.19));
                    row.push(("garderobe", 0.09));
                    row.push(("", 0.56));
                    row.push(("bedchamber", 0.16));
                    let _ = era;
                } else {
                    row.push(("", 1.0));
                }
            }
            // Lodgings.
            1 => {
                let many = max(1.0, (l / rng.range(6.0, 8.5)).floor()) as usize;
                for i in 0..many {
                    if i % 3 == 2 && l / many as f64 > 5.0 {
                        row.push(("bedchamber", 0.74));
                        row.push(("garderobe", 0.26));
                    } else {
                        row.push((if f == 0 { ["store", "guard room", "armoury"][i % 3] } else { ["bedchamber", "chamber", "study"][i % 3] }, 1.0));
                    }
                }
            }
            // The chapel: nave, then the chancel at the east end.
            2 => {
                row.push(("chapel", 0.72));
                row.push((if era == 1 || era == 3 { "chapter house" } else { "treasury" }, 0.28));
            }
            // The kitchen court.
            3 => {
                if f == 0 {
                    row.push(("castle kitchen", 0.46));
                    row.push(("bakehouse", 0.28));
                    row.push(("medieval pantry", 0.26));
                } else {
                    row.push(("dormitory", 0.6));
                    row.push(("store", 0.4));
                }
            }
            // Rooms for living in today.
            4 => {
                if f == 0 {
                    row.push(("kitchen", 0.4));
                    row.push(("dining room", 0.6));
                } else if f == 1 {
                    row.push(("living room", 0.62));
                    row.push(("library", 0.38));
                } else {
                    row.push(("bedroom", 0.4));
                    row.push(("bathroom", 0.2));
                    row.push(("bedroom", 0.4));
                }
            }
            // The outer ward: what a castle needs to live.
            _ => {
                let list: &[&'static str] = if lived { &["stables", "workshop", "plant room", "store"] } else { &["stables", "workshop", "bakehouse", "brewhouse", "mews", "store"] };
                let many = max(1.0, (l / rng.range(9.0, 14.0)).floor()) as usize;
                for i in 0..many {
                    row.push((list[(i + k) % list.len()], 1.0));
                }
            }
        }
        if row.is_empty() {
            row.push(("store", 1.0));
        }
        out.push(row);
    }
    out
}

const TURRET: &str = "stair turret";

/// The ward a stair turret opens on to, and the level of that ward.
fn turret_door(wards: &Vec<Ward>, f: &Flight) -> Option<f64> {
    wards.iter().filter(|w| f.from - 1.4 < w.level + 0.35 && w.level < f.to + 0.5 && inside(&w.ring, f.at) > 0.0)
        .map(|w| w.level).fold(None, |a: Option<f64>, l| Some(a.map_or(l, |a| max(a, l))))
}

/// The rooms of one stair turret, one for every level it passes.
fn turret_rooms(cells: &mut Vec<Cell>, f: &Flight, wards: &Vec<Ward>, low: f64, hh: f64) {
    if f.sort != 0 || mag(f.face.x) + mag(f.face.y) < 0.1 {
        return;
    }
    let h = f.r - 0.45;
    if h < 0.8 {
        return;
    }
    // Side 2 of the room faces the room the stair serves, so the plan
    // hangs the door on that side and no ward door is hung by mistake.
    let u = p2(-f.face.x, -f.face.y);
    let d = p2(-u.y, u.x);
    let c = f.at;
    let corners = [
        p2(c.x - u.x * f.r + d.x * h, c.y - u.y * f.r + d.y * h),
        p2(c.x - u.x * f.r - d.x * h, c.y - u.y * f.r - d.y * h),
        p2(c.x + u.x * f.r - d.x * h, c.y + u.y * f.r - d.y * h),
        p2(c.x + u.x * f.r + d.x * h, c.y + u.y * f.r + d.y * h),
    ];
    // Somewhere on its way the stair passes the level of the open ward,
    // and there it has a door of its own.
    let foot = turret_door(wards, f).is_some();
    let mut z = f.from;
    while z <= f.to + 0.4 {
        let room = Cell {
            name: TURRET, c: corners,
            storey: max(0.0, ((z - low) / hh + 0.35).floor()) as usize, level: z,
            clear: if z + hh * 0.9 <= f.to + 2.2 { hh * 0.9 } else { 2.15 }, zone: Zone::Pass, light: false,
            era: f.era, part: 0, owner: NONE, dim: false, tall: false, mural: false,
            hole: 0.0, shaft: true, way_out: foot, glass: 0.0, aisle: 0.0,
        };
        if free(cells, &room, hh * 0.9) {
            cells.push(room);
        }
        z += hh;
    }
}

/// A stair turret for a room that nothing reaches: on a side of it that looks
/// into the ward, where it cuts into no other room and no tower.
fn new_turret(cells: &Vec<Cell>, i: usize, flights: &Vec<Flight>, towers: &Vec<Tower>, wards: &Vec<Ward>, hh: f64) -> Option<Flight> {
    let k = &cells[i];
    let r = 1.62;
    for side in [2usize, 1, 3, 0] {
        let (a, b) = (k.c[side], k.c[(side + 1) % 4]);
        if dist2(a, b) < 2.4 || across(cells, i, side, hh) != NONE {
            continue;
        }
        let d = way(a, b);
        let out = p2(d.y, -d.x);
        for t in [0.5, 0.3, 0.7, 0.15, 0.85] {
            let seat = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
            let at = step(seat, out, r);
            let w = match wards.iter().filter(|w| inside(&w.ring, at) > r * 0.6).max_by(|a, b| a.level.partial_cmp(&b.level).unwrap_or(std::cmp::Ordering::Equal)) {
                Some(w) => w,
                None => continue,
            };
            // Its levels are the levels of the room and of the ward.
            let n = max(0.0, ceil((k.level - w.level - 0.35) / hh));
            let (from, to) = (k.level - n * hh, max(k.level, w.level + 0.35));
            let taken = cells.iter().enumerate().any(|(j, c)| j != i && c.level + c.clear > from && inside(&c.c.to_vec(), at) > -(r - 0.1))
                || towers.iter().enumerate().any(|(j, t)| j != k.part && t.top > w.level && dist2(t.at, at) < t.r + r)
                || flights.iter().any(|f| f.sort == 0 && dist2(f.at, at) < f.r + r + 0.6);
            if !taken {
                return Some(Flight { at, r, from, to, sort: 0, era: k.era, mouth: seat, face: out });
            }
        }
    }
    None
}

/// Hangs the doors, and says whether every room can be reached from the ward.
fn doors(cells: &Vec<Cell>, flights: &Vec<Flight>, wards: &Vec<Ward>, hh: f64) -> (Vec<Link>, Vec<bool>) {
    let n = cells.len();
    let mut out: Vec<Link> = Vec::new();
    let mut got: Vec<bool> = vec![false; n];
    let mut climb: Vec<Vec<usize>> = vec![Vec::new(); n];
    // A room on the ward's own level, with a side facing the ward, opens
    // straight on to it.
    for i in 0..n {
        let c = &cells[i];
        if c.name == TURRET {
            got[i] = c.way_out;
            continue;
        }
        let w = wards.iter().min_by(|a, b| {
            let (x, y) = (mag(a.level + 0.35 - c.level), mag(b.level + 0.35 - c.level));
            x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
        });
        let on_ground = match w {
            Some(w) => mag(w.level + 0.35 - c.level) < 0.9,
            None => false,
        };
        if !on_ground || c.zone == Zone::Wet {
            continue;
        }
        // The side of the room away from the curtain is the one on the ward.
        let (a, b) = (c.c[2], c.c[3]);
        let wide = dist2(a, b);
        if wide < 2.4 {
            continue;
        }
        let q = mid(a, b);
        if across(cells, i, 2, hh) == NONE {
            out.push(Link { a: i, b: OUTSIDE, at: q, w: limit(wide - 1.3, 0.96, if c.zone == Zone::Service { 2.4 } else { 1.3 }), open: false, up: false });
            got[i] = true;
        }
    }
    // Every wall that divides two rooms, found by the one rule that the
    // builder also uses, so a door the plan hangs is always an opening the
    // builder cuts.
    let mut pairs: Vec<(usize, usize, V2, f64)> = Vec::new();
    for i in 0..n {
        for sd in 0..4 {
            let j = across(cells, i, sd, hh);
            // The door to a stair is hung by the stair.
            if j == NONE || cells[i].name == TURRET || cells[j].name == TURRET {
                continue;
            }
            // The builder steps aside only where the other room names this
            // one back, so the wall is drawn once, by this room unless that
            // happens. The door has to sit on the side that gets drawn.
            if j < i {
                let mut back = false;
                for t in 0..4 {
                    if across(cells, j, t, hh) == i {
                        back = true;
                    }
                }
                if back {
                    continue;
                }
            }
            let (a, b) = (cells[i].c[sd], cells[i].c[(sd + 1) % 4]);
            let l = dist2(a, b);
            if l > 2.4 {
                pairs.push((i, j, mid(a, b), l));
            }
        }
    }
    // A turret has a door to the room it stands against on every level it
    // passes, and its own levels are joined by the steps. A newel in a shaft
    // joins the rooms it rises through.
    for f in flights.iter() {
        let mut on: Vec<usize> = (0..n).filter(|i| {
            let c = &cells[*i];
            c.level > f.from - 0.5 && c.level < f.to + 0.5
                && if f.sort == 0 { c.name == TURRET && dist2(quad_mid(&c.c), f.at) < 0.3 } else { c.name != TURRET && in_quad(&c.c, f.at) > 0.3 }
        }).collect();
        on.sort_by(|a, b| cells[*a].level.partial_cmp(&cells[*b].level).unwrap_or(std::cmp::Ordering::Equal));
        for w in on.windows(2) {
            out.push(Link { a: w[0], b: w[1], at: f.at, w: max(f.r - 0.2, 0.96), open: false, up: true });
            climb[w[0]].push(w[1]);
            climb[w[1]].push(w[0]);
        }
        if f.sort != 0 {
            continue;
        }
        let probe = step(f.mouth, f.face, -0.5);
        for t in on.iter() {
            let room = (0..n).filter(|i| cells[*i].name != TURRET && mag(cells[*i].level - cells[*t].level) < 0.6)
                .find(|i| in_quad(&cells[*i].c, probe) > 0.2);
            if let Some(i) = room {
                out.push(Link { a: *t, b: i, at: f.mouth, w: 1.0, open: false, up: false });
                climb[*t].push(i);
                climb[i].push(*t);
            }
        }
    }
    // Walk up from everything the ward opens on to.
    let mut queue: Vec<usize> = (0..n).filter(|i| got[*i]).collect();
    let mut head = 0;
    while head < queue.len() {
        let at = queue[head];
        head += 1;
        for x in 0..climb[at].len() {
            let to = climb[at][x];
            if !got[to] {
                got[to] = true;
                queue.push(to);
            }
        }
    }
    // Rooms that share a wall with one already reached open into it.
    for _ in 0..12 {
        let mut spread = false;
        for g in pairs.iter() {
            let (i, j, at, l) = (g.0, g.1, g.2, g.3);
            if got[i] == got[j] {
                continue;
            }
            let to = if got[i] { j } else { i };
            let from = if got[i] { i } else { j };
            got[to] = true;
            spread = true;
            let want = if cells[to].zone == Zone::Private || cells[to].zone == Zone::Wet { 1.02 } else { 1.3 };
            out.push(Link { a: from, b: to, at: at, w: limit(l - 1.3, 0.96, want), open: false, up: false });
        }
        if !spread {
            break;
        }
    }
    // Doors may have reached a stair that nothing reached before, so the
    // climb is walked once more.
    for _ in 0..3 {
        let mut again = false;
        for i in 0..n {
            if !got[i] {
                continue;
            }
            for x in 0..climb[i].len() {
                let to = climb[i][x];
                if !got[to] {
                    got[to] = true;
                    again = true;
                }
            }
        }
        for g in pairs.iter() {
            let (i, j, at, l) = (g.0, g.1, g.2, g.3);
            if got[i] == got[j] {
                continue;
            }
            let to = if got[i] { j } else { i };
            let from = if got[i] { i } else { j };
            got[to] = true;
            again = true;
            out.push(Link { a: from, b: to, at: at, w: limit(l - 1.3, 0.96, 1.2), open: false, up: false });
        }
        if !again {
            break;
        }
    }
    // Public rooms that touch are joined all the way through, by an arch
    // with no leaf in it.
    for g in pairs.iter() {
        let (i, j, at, l) = (g.0, g.1, g.2, g.3);
        if mag(cells[i].level - cells[j].level) > 0.25 || l < 3.6 {
            continue;
        }
        if !through(cells[i].zone) || !through(cells[j].zone) {
            continue;
        }
        if out.iter().any(|h| (h.a == i && h.b == j) || (h.a == j && h.b == i)) {
            continue;
        }
        out.push(Link { a: i, b: j, at: at, w: min(l - 1.6, 2.6), open: true, up: false });
    }
    // One door each is enough to reach every room, but it can send somebody
    // the whole way round. Where the way out is long, the two neighbours that
    // lie furthest apart on foot get a door between them.
    for _ in 0..16 {
        let far = travel(cells, &out);
        if !far.iter().any(|d| *d > 74.0 && *d < 1.0e8) {
            break;
        }
        let mut best = (8.0, NONE);
        for (x, g) in pairs.iter().enumerate() {
            let (p, q) = (far[g.0], far[g.1]);
            if max(p, q) > 1.0e8 || max(p, q) < 34.0 || out.iter().any(|h| (h.a == g.0 && h.b == g.1) || (h.a == g.1 && h.b == g.0)) {
                continue;
            }
            if mag(p - q) > best.0 {
                best = (mag(p - q), x);
            }
        }
        if best.1 == NONE {
            break;
        }
        let g = &pairs[best.1];
        out.push(Link { a: g.0, b: g.1, at: g.2, w: limit(g.3 - 1.3, 0.96, 1.2), open: false, up: false });
    }
    (out, got)
}

/// Where two rooms share a wall: the middle of the shared stretch, and how
/// long it is.
fn touch(a: &[V2; 4], b: &[V2; 4]) -> Option<(V2, f64)> {
    for i in 0..4 {
        let (p, q) = (a[i], a[(i + 1) % 4]);
        let l = dist2(p, q);
        if l < 1e-6 {
            continue;
        }
        let d = p2((q.x - p.x) / l, (q.y - p.y) / l);
        for k in 0..4 {
            let (r, s) = (b[k], b[(k + 1) % 4]);
            let off = |z: V2| (z.y - p.y) * d.x - (z.x - p.x) * d.y;
            if mag(off(r)) > 0.05 || mag(off(s)) > 0.05 {
                continue;
            }
            let (u, v) = ((r.x - p.x) * d.x + (r.y - p.y) * d.y, (s.x - p.x) * d.x + (s.y - p.y) * d.y);
            let (lo, hi) = (max(0.0, min(u, v)), min(l, max(u, v)));
            let share = hi - lo;
            // The stretch has to cover the middle of this side, or the two
            // rooms will not agree on which wall divides them.
            if share > 1.5 && lo < l / 2.0 - 0.05 && hi > l / 2.0 + 0.05 {
                return Some((step(p, d, l / 2.0), share));
            }
        }
    }
    None
}

// ---------------------------------------------------------------- building

pub fn build(m: &mut Model, words: &str, ground: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let lock = GRAMMAR.read(words);
    let found = Found::read(ground);
    // The castle leaves room round it for its road.
    let most = found.as_ref().map_or(260.0, |f| max(50.0, f.half() * 1.4));
    // `spires` is not a move of the grammar: another one in a family would
    // draw every castle there has been anew.
    let tall = words.split(',').any(|w| w.trim() == "spires");
    let ask = Ask { tall, wide: limit(wide, 50.0, min(260.0, most)), keeps: max(2.0, floors as f64) as usize, found };
    let mut lost = [0usize; 8];
    let mut tried = 0;
    let mut best: Option<Plan> = None;
    let mut pick = GRAMMAR.design(&lock, &fit, rng);
    for turn in 0..10 {
        if turn > 0 {
            pick = GRAMMAR.design(&lock, &fit, rng);
        }
        for _ in 0..9 {
            tried += 1;
            if let Some(p) = plan(&pick, &ask, rng, &mut lost, true) {
                if best.as_ref().map_or(true, |b| p.score > b.score) {
                    best = Some(p);
                }
            }
        }
        if best.is_some() && turn >= 2 {
            break;
        }
    }
    let mut p = match best {
        Some(p) => p,
        None => {
            // Nothing stood: the laws are measured but no longer throw the
            // plan away, and the building says which ones it breaks.
            let mut out = None;
            for _ in 0..24 {
                tried += 1;
                if let Some(q) = plan(&pick, &ask, rng, &mut lost, false) {
                    if out.as_ref().map_or(true, |b: &Plan| q.score > b.score) {
                        out = Some(q);
                    }
                }
            }
            match out {
                Some(q) => q,
                None => return 0.0,
            }
        }
    };
    p.tried = tried;
    p.lost = lost;
    settle(&mut p);
    open_up(&mut p);
    if household_share(&p) < 1.0 {
        rehouse(&mut p);
    }
    GRAMMAR.describe(m, &p.pick);
    let names: Vec<String> = p.eras.iter().map(|e| era_name(*e).to_string()).collect();
    m.fact("Building periods", format!("{}: {}", p.eras.len(), names.join(", then ")));
    m.fact("Plans tried", format!("{}, of which {} broke a law of the plan", p.tried, p.lost.iter().sum::<usize>()));
    let good = p.tests.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, p.tests.len());
    for t in p.tests.iter() {
        if !t.1 {
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
    raise(m, &p, rng)
}

/// What is left of a convex piece of ground round a room, in convex pieces.
fn beside(ground: &Vec<V2>, room: &[V2; 4]) -> Vec<Vec<V2>> {
    let mut out: Vec<Vec<V2>> = Vec::new();
    let mut rest = ground.clone();
    for i in 0..4 {
        let (a, b) = (room[i], room[(i + 1) % 4]);
        let off = |p: V2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        let (mut within, mut without): (Vec<V2>, Vec<V2>) = (Vec::new(), Vec::new());
        for j in 0..rest.len() {
            let (p, q) = (rest[j], rest[(j + 1) % rest.len()]);
            let (u, v) = (off(p), off(q));
            if u >= 0.0 {
                within.push(p);
            }
            if u <= 0.0 {
                without.push(p);
            }
            if u * v < 0.0 {
                let t = u / (u - v);
                let c = p2(lerp(p.x, q.x, t), lerp(p.y, q.y, t));
                within.push(c);
                without.push(c);
            }
        }
        if without.len() > 2 && ring_area(&without) > 0.01 {
            out.push(without);
        }
        if within.len() < 3 || ring_area(&within) < 0.01 {
            return out;
        }
        rest = within;
    }
    out
}

/// The colours of one castle.
struct Coat {
    wall: Mat,
    roof: Mat,
    dress: Mat,
}

fn raise(m: &mut Model, p: &Plan, rng: &mut Rng) -> f64 {
    let full = m.lod == 0;
    let (wall, roof, dress) = stone_of(p.eras[0], &p.pick);
    let coat = Coat { wall, roof, dress };
    m.sash = if p.eras[p.eras.len() - 1] >= 4 { Mat::Timber } else { Mat::DarkMetal };
    m.leaves = if full { 1600 } else { 120 };
    let hh = p.hh;

    // The rock, the water, the ditch and the road.
    ground(m, p, rng);

    // The wards: their paving, and the wall that retains each terrace.
    m.storey = 0;
    for (k, w) in p.wards.iter().enumerate() {
        m.el(Kind::Terrain, if k + 1 == p.wards.len() { "inner ward" } else { "ward" });
        let skin = match p.pick[WARD] {
            2 => Mat::Grass,
            4 => Mat::Earth,
            _ => Mat::Paving,
        };
        // The paving stops at the walls of a room that stands in the ground.
        let sunk: Vec<[V2; 4]> = p.cells.iter().filter(|c| c.level < w.level - 0.1 && c.level + c.clear > w.level - 0.5).map(|c| c.c).collect();
        let ring = inset(&w.ring, w.t * 0.4);
        let o = middle(&ring);
        let n = ring.len();
        let mut parts: Vec<Vec<V2>> = (0..n).map(|i| vec![o, ring[i], ring[(i + 1) % n]]).collect();
        if sunk.is_empty() || parts.iter().any(|t| ring_area(t) < 0.01) {
            parts = vec![ring];
        } else {
            for q in sunk.iter() {
                parts = parts.iter().flat_map(|t| beside(t, q)).collect();
            }
        }
        for t in parts.iter() {
            m.prism(skin, t, w.level - 0.5, w.level - 0.02);
        }
    }

    // Every curtain, with its walk, its parapet and its loops.
    for (i, s) in p.segs.iter().enumerate() {
        let gate = p.gates.contains(&i);
        curtain(m, p, &coat, s, gate, rng);
    }
    // The gates.
    for g in p.gates.iter() {
        gatehouse(m, p, &coat, *g, rng);
    }
    // Every tower.
    let mut top = 0.0;
    for (i, t) in p.towers.iter().enumerate() {
        let _ = i;
        top = max(top, tower(m, p, t, rng));
    }

    // The rooms, storey by storey.
    rooms(m, p, &coat, hh, full, rng);
    measure(m, p);

    // What stands loose in the ward.
    for (name, at, size, turn) in p.yard.iter() {
        if *name == "well" {
            m.storey = 0;
            let z = p.land.high(at.x, at.y);
            m.el(Kind::Ornament, "well");
            m.tube(coat.dress, at.x, at.y, size.x, size.x + 0.42, z, z + 0.95, 20, 0.0, TAU);
            m.bar(Mat::DarkTimber, p3(at.x - size.x, at.y, z + 0.95), p3(at.x - size.x, at.y, z + 2.5), 0.16, 0.16);
            m.bar(Mat::DarkTimber, p3(at.x + size.x, at.y, z + 0.95), p3(at.x + size.x, at.y, z + 2.5), 0.16, 0.16);
            m.bar(Mat::DarkTimber, p3(at.x - size.x, at.y, z + 2.45), p3(at.x + size.x, at.y, z + 2.45), 0.14, 0.14);
            m.quad(Mat::Water, p3(at.x - size.x, at.y - size.x, z + 0.3), p3(at.x + size.x, at.y - size.x, z + 0.3), p3(at.x + size.x, at.y + size.x, z + 0.3), p3(at.x - size.x, at.y + size.x, z + 0.3));
            let _ = turn;
        }
    }

    // Where a picture should look.
    let mut b = [1.0e9, 1.0e9, 0.0, -1.0e9, -1.0e9, 0.0];
    for w in p.wards.iter() {
        for q in w.ring.iter() {
            b[0] = min(b[0], q.x - 14.0);
            b[1] = min(b[1], q.y - 14.0);
            b[3] = max(b[3], q.x + 14.0);
            b[4] = max(b[4], q.y + 14.0);
        }
    }
    b[5] = max(top, 10.0);
    m.focus = Some(b);
    top
}

/// A wing cut off by a missing stair can take its chapel or solar with
/// it. Reuse a spare daylit room in the surviving plan, without resizing
/// the castle, replacing its last bedroom, or sacrificing an entrance.
fn rehouse(p: &mut Plan) {
    for &(name, names, minimum) in &HOUSEHOLD {
        if !matches!(name, "solar" | "chapel") || served(&p.cells, names)
            || (name == "chapel" && p.cells.iter().any(|c| c.name == "living room")) {
            continue;
        }
        let mut spare: Vec<usize> = (0..p.cells.len()).filter(|&i| {
            let c = &p.cells[i];
            !c.shaft && !c.dim && c.light && c.clear >= 2.2 && quad_area(&c.c) >= minimum
                && matches!(c.name, "study" | "chamber" | "bedchamber")
                && p.cells.iter().filter(|o| o.name == c.name).count() > 1
        }).collect();
        spare.sort_by(|&a, &b| quad_area(&p.cells[b].c).total_cmp(&quad_area(&p.cells[a].c)));
        for i in spare {
            let mut candidate = p.clone();
            let c = &mut candidate.cells[i];
            c.name = name;
            c.zone = room_of(name).0;
            // Keep the existing openings. A changed use must still accept
            // every hung door and meet the daylight check in the final plan.
            if !entered(&mut candidate).iter().all(|ok| *ok) || candidate.links.len() != p.links.len() {
                continue;
            }
            if daylight(&candidate)[i] >= quad_area(&candidate.cells[i].c) * 0.0805 {
                *p = candidate;
                break;
            }
        }
    }
}

fn household_share(p: &Plan) -> f64 {
    let modern = p.cells.iter().any(|c| c.name == "living room");
    let asked = HOUSEHOLD.iter().filter(|h| !(modern && h.0 == "chapel"));
    let have = asked.clone().filter(|h| served(&p.cells, h.1)).count();
    have as f64 / asked.count() as f64
}

/// Measures the finished plan against the rules of the castle.
fn measure(m: &mut Model, p: &Plan) {
    for s in p.segs.iter() {
        m.check("castle.flank", dist2(s.a, s.b), FLANK, true);
    }
    // A stone step reaches only so far off the newel, so a spiral stair is
    // never wider across the treads than that. A turret carries its own
    // wall, so its treads measure less than the turret itself.
    for f in p.flights.iter() {
        let across_ = if f.sort == 0 { 2.0 * (f.r - 0.42) } else { 2.0 * f.r };
        m.check("castle.newel", across_, 2.6, true);
    }
    // How tall the tallest tower stands above the ward it is founded on.
    // The height of a castle on a hill is not the height of the hill, and
    // the published figures are heights of fabric, not of ground.
    let mut tall: f64 = 0.0;
    for t in p.towers.iter() {
        tall = max(tall, t.top - p.wards[t.ward].level);
    }
    // Every purpose of the household has a room, measured on what was built.
    m.check("castle.household", household_share(p), 1.0, false);
    m.fact("Castle rooms", format!("{} built, {} left out because no stair could reach them", p.cells.iter().filter(|c| c.name != TURRET).count(), p.left));
    m.fact("Tallest tower", format!("{:.0} m above its own ward", tall));
    // The hall: its low end opens off a screens passage, and the buttery, the
    // pantry and the kitchen lie beyond that passage.
    for (i, k) in p.cells.iter().enumerate() {
        if k.name != "great hall" {
            continue;
        }
        // The arrangement the rule asks for: a screens passage at the low
        // end of the hall, and the buttery, the pantry or the kitchen beyond
        // it. The door itself is answered for by room.reach.
        let mut screens = false;
        let mut service = false;
        for (j, o) in p.cells.iter().enumerate() {
            if o.part != k.part || mag(o.level - k.level) > 1.0 {
                continue;
            }
            let near = dist2(quad_mid(&o.c), quad_mid(&k.c)) < 34.0;
            if o.name == "screens passage" && (near || touch(&o.c, &k.c).is_some()) {
                screens = true;
            }
            if o.name == "buttery" || o.name == "medieval pantry" || o.name == "castle kitchen" {
                service = true;
            }
            let _ = j;
        }
        m.check("castle.hall", if screens && service { 1.0 } else { 0.0 }, 1.0, false);
    }
    for t in p.towers.iter() {
        if t.role == 4 {
            // The shoulder of a bastion, as a share of the side it stands on.
            let mut side = 0.0;
            for s in p.segs.iter() {
                if s.ward == t.ward && dist2(mid(s.a, s.b), t.at) < t.r * 3.0 {
                    side = max(side, dist2(s.a, s.b));
                }
            }
            if side > 1.0 {
                m.check("castle.bastion", t.r / side, 0.2857, false);
            }
        }
    }
}

// -------------------------------------------------------------- the ground

fn ground(m: &mut Model, p: &Plan, rng: &mut Rng) {
    let l = &p.land;
    let half = l.half;
    let n = if m.lod == 0 { 168 } else { 64 };
    let stepk = 2.0 * half / n as f64;
    m.storey = 0;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let (x, y) = (-half + i as f64 * stepk, -half + j as f64 * stepk);
            let (a, b) = (
                x + stepk * 0.55 * (noise(x * 0.29, y * 0.29, l.seed + 11) - 0.5),
                y + stepk * 0.55 * (noise(x * 0.29, y * 0.29, l.seed + 12) - 0.5),
            );
            row.push(p3(a, b, l.high(a, b)));
        }
        g.push(row);
    }
    let norm = |i: usize, j: usize| -> V3 {
        let up = |k: usize| if k + 1 < n { k + 1 } else { n };
        let down = |k: usize| if k > 0 { k - 1 } else { 0 };
        let (a, b) = (g[j][down(i)], g[j][up(i)]);
        let (c, d) = (g[down(j)][i], g[up(j)][i]);
        unit(cross(sub(b, a), sub(d, c)))
    };
    m.el(Kind::Terrain, "rock");
    let was = m.tint;
    for j in 0..n {
        for i in 0..n {
            let (a, b, c, d) = (g[j][i], g[j][i + 1], g[j + 1][i + 1], g[j + 1][i]);
            let (na, nb, nc, nd) = (norm(i, j), norm(i + 1, j), norm(i + 1, j + 1), norm(i, j + 1));
            let up = (na.z + nb.z + nc.z + nd.z) / 4.0;
            let high = max(max(a.z, b.z), max(c.z, d.z));
            if high < l.wet - 1.2 {
                continue;
            }
            // Rock shows where the ground is steep, grass where it lies
            // back. The line between them is broken by noise at the size of
            // the triangles, so that no grey patch has a straight edge.
            let shade = noise(a.x * 0.035, a.y * 0.035, l.seed + 21);
            let fine = noise(a.x * 0.42, a.y * 0.42, l.seed + 22);
            let steep = limit((0.86 - up) * 6.5, 0.0, 1.0);
            let rocky = steep + 0.5 * (shade - 0.5) + 0.34 * (fine - 0.5) + if high > l.crest * 0.95 { 0.18 } else { 0.0 };
            let mat = if high > l.crest * 1.75 && up > 0.62 { Mat::Snow } else if rocky > 0.45 { Mat::Granite } else { Mat::Grass };
            m.tint = if mat == Mat::Granite {
                limit(-25.0 + 55.0 * (shade - 0.5) + 45.0 * (fine - 0.5), -90.0, 70.0) as i8
            } else {
                limit(40.0 * (shade - 0.6) + 26.0 * (fine - 0.5), -60.0, 45.0) as i8
            };
            if mat == Mat::Granite {
                m.tri(mat, a, b, c);
                m.tri(mat, a, c, d);
            } else {
                m.tri_n(mat, a, b, c, na, nb, nc);
                m.tri_n(mat, a, c, d, na, nc, nd);
            }
        }
    }
    m.tint = was;
    // Water, which fills the lake, the river, the sea and the moat.
    let reach = half * 7.0;
    if l.wet > -300.0 {
        m.el(Kind::Terrain, "water");
        m.quad(Mat::Water, p3(-reach, -reach, l.wet), p3(reach, -reach, l.wet), p3(reach, reach, l.wet), p3(-reach, reach, l.wet));
    } else if l.found.is_none() {
        m.el(Kind::Terrain, "plain");
        let low = min(0.0, l.crest * 0.02);
        m.quad(Mat::Grass, p3(-reach, -reach, low), p3(reach, -reach, low), p3(reach, reach, low), p3(-reach, reach, low));
    }
    if let Some((ring, _, bed)) = &l.moat {
        let dry = p.pick[GROWTH] == 7 || l.found.is_some() && p.land.kind != 4 || l.wet < -300.0 && (p.land.kind == 0 || p.land.kind == 3 || p.land.kind == 7);
        if !dry {
            m.el(Kind::Terrain, "moat");
            let face = inset(ring, -6.0);
            m.prism(Mat::Water, &face, bed + 0.2, bed + rng.range(2.2, 3.4));
        }
    }
    // The road up to the gate.
    if p.road.len() > 2 {
        m.el(Kind::Road, "road to the gate");
        for i in 0..p.road.len() - 1 {
            let (a, b) = (p.road[i], p.road[i + 1]);
            let d = way(a, b);
            let e = left(d);
            let w = 2.6;
            let (za, zb) = (l.high(a.x, a.y), l.high(b.x, b.y));
            let (za, zb) = (max(za, l.wet + 0.2), max(zb, l.wet + 0.2));
            m.quad(Mat::Paving,
                p3(a.x - e.x * w, a.y - e.y * w, za + 0.08), p3(b.x - e.x * w, b.y - e.y * w, zb + 0.08),
                p3(b.x + e.x * w, b.y + e.y * w, zb + 0.08), p3(a.x + e.x * w, a.y + e.y * w, za + 0.08));
            // Where the ground falls away under the road, a bank holds it up.
            let drop_ = min(l.high(a.x - e.x * w, a.y - e.y * w), l.high(a.x + e.x * w, a.y + e.y * w));
            if za - drop_ > 0.6 {
                m.prism(Mat::Stone, &vec![
                    p2(a.x - e.x * w, a.y - e.y * w), p2(b.x - e.x * w, b.y - e.y * w),
                    p2(b.x + e.x * w, b.y + e.y * w), p2(a.x + e.x * w, a.y + e.y * w),
                ], drop_ - 0.4, za + 0.08);
            }
        }
    }
    // Trees where the rock lets them stand.
    if m.lod == 0 {
        let mut own = Rng::new(l.seed + 909);
        let rng = &mut own;
        let leaves = m.leaves;
        m.leaves = 180;
        let mut count = 0;
        for _ in 0..2600 {
            let (x, y) = (rng.range(-half, half), rng.range(-half, half));
            let z = l.high(x, y);
            if z < l.wet + 0.6 || l.slope(x, y) > 1.5 {
                continue;
            }
            // Nothing grows on the wards or on the road.
            if l.pads.iter().any(|q| inside(&q.ring, p2(x, y)) > -4.0) {
                continue;
            }
            if p.road.iter().any(|q| dist2(*q, p2(x, y)) < 6.0) {
                continue;
            }
            let sort = if z > l.crest * 0.7 { 1 } else if noise(x * 0.02, y * 0.02, l.seed + 31) > 0.5 { 0 } else { 1 };
            m.tree(x, y, z, rng.range(6.0, 15.0), sort, rng);
            count += 1;
            if count > if l.kind == 4 || l.kind == 6 { 150 } else { 230 } {
                break;
            }
        }
        m.leaves = leaves;
    }
}

// ------------------------------------------------------------ the curtain

/// How wide the wall walk is.
const WALK: f64 = 1.5;

fn crenels(m: &mut Model, mat: Mat, a: V2, b: V2, z: f64, out: f64, t: f64, crown: usize) {
    let l = along(a, b);
    if l.l < 0.4 {
        return;
    }
    m.el(Kind::Ornament, "battlement");
    match crown {
        2 => {
            // Timber hoardings: a gallery on beams, out over the face.
            m.block(Mat::DarkTimber, &l, 0.0, l.l, out - t, out + 1.1, z + 0.55, z + 0.78);
            m.block(Mat::DarkTimber, &l, 0.0, l.l, out + 0.9, out + 1.1, z + 0.78, z + 2.1);
            let n = max(1.0, (l.l / 1.5).floor()) as usize;
            for i in 0..n {
                let u = (i as f64 + 0.5) * l.l / n as f64;
                m.block(Mat::DarkTimber, &l, u - 0.09, u + 0.09, out - t, out + 1.1, z + 0.4, z + 0.6);
            }
            // Uprights on the wall carry the gallery and its roof.
            m.el(Kind::Beam, "hoarding post");
            for i in 0..n + 1 {
                let u = limit(i as f64 * l.l / n as f64, 0.1, l.l - 0.1);
                m.block(Mat::DarkTimber, &l, u - 0.09, u + 0.09, out - t, out - t + 0.18, z, z + 2.0);
            }
            m.el(Kind::Roof, "hoarding roof");
            m.block(Mat::DarkTimber, &l, 0.0, l.l, out - t - 0.5, out + 1.3, z + 1.95, z + 2.22);
        }
        _ => {
            m.block(mat, &l, 0.0, l.l, out - t, out, z, z + 0.95);
            let n = max(1.0, (l.l / 2.15).floor()) as usize;
            for i in 0..n {
                let u = (i as f64 + 0.5) * l.l / n as f64;
                m.block(mat, &l, u - 0.63, u + 0.63, out - t, out, z + 0.95, z + 2.05);
                // A loop through the merlon.
                if crown != 7 {
                    m.block(Mat::Section, &l, u - 0.06, u + 0.06, out - t - 0.01, out + 0.01, z + 1.25, z + 1.8);
                }
            }
            if crown == 7 {
                // A balustrade instead: a solid rail on little posts.
                m.block(mat, &l, 0.0, l.l, out - t, out, z + 0.95, z + 1.05);
                for i in 0..max(2.0, (l.l / 0.6).floor()) as usize {
                    let u = (i as f64 + 0.5) * 0.6;
                    if u > l.l {
                        break;
                    }
                    m.lathe(mat, l.flat(u, out - t / 2.0).x, l.flat(u, out - t / 2.0).y, &[(0.1, z + 1.05), (0.16, z + 1.2), (0.1, z + 1.5), (0.14, z + 1.72), (0.1, z + 1.8)], 8, 0.0, TAU, 1);
                }
                m.block(mat, &l, 0.0, l.l, out - t - 0.07, out + 0.07, z + 1.8, z + 1.95);
            }
        }
    }
}

/// Machicolations: a parapet carried out on corbels, with a gap behind each
/// pair through which the foot of the wall is reached.
fn machicolate(m: &mut Model, mat: Mat, a: V2, b: V2, z: f64, out: f64, t: f64) {
    let l = along(a, b);
    m.el(Kind::Ornament, "machicolation");
    let n = max(1.0, (l.l / 1.35).floor()) as usize;
    for i in 0..n + 1 {
        let u = l.l * i as f64 / n as f64;
        for k in 0..3 {
            let s = 0.3 + 0.24 * k as f64;
            m.block(mat, &l, u - 0.22, u + 0.22, out, out + s, z + 0.3 * k as f64, z + 0.3 * k as f64 + 0.32);
        }
    }
    m.block(mat, &l, 0.0, l.l, out + 0.5, out + 0.78, z + 0.9, z + 1.25);
    let _ = t;
}

/// Whether a room is open at a point of the plan, somewhere between two
/// heights. A room counts from a hand inside its own faces.
fn hollowed(p: &Plan, at: V2, z0: f64, z1: f64) -> bool {
    p.cells.iter().any(|c| c.level < z1 - 0.02 && c.level + c.clear > z0 + 0.02 && in_quad(&c.c, at) > 0.05)
}

/// The stretches of a line that no room lies across, at one height.
fn clear_runs(p: &Plan, l: &Line, v: f64, z0: f64, z1: f64) -> Vec<(f64, f64)> {
    let n = max(1.0, ceil(l.l / 0.25)) as usize;
    let mut out: Vec<(f64, f64)> = Vec::new();
    for i in 0..n {
        let (u0, u1) = (l.l * i as f64 / n as f64, l.l * (i + 1) as f64 / n as f64);
        if hollowed(p, l.flat((u0 + u1) / 2.0, v), z0, z1) {
            continue;
        }
        match out.last_mut() {
            Some(r) if r.1 > u0 - 1e-6 => r.1 = u1,
            _ => out.push((u0, u1)),
        }
    }
    out
}

/// Records a wall of the enceinte for the plan and the calculation: only the
/// stretches that no room took away on the storey it stands on.
fn bearing(m: &mut Model, p: &Plan, l: &Line, u0: f64, u1: f64, v: f64, t: f64, floor: f64) {
    if m.lod > 0 {
        m.line(0, l.flat(u0, v), l.flat(u1, v), t);
        return;
    }
    // The line may lie on the face of the wall; its rooms lie in the middle.
    for (a, b) in clear_runs(p, l, -t / 2.0, floor + 0.2, floor + 3.0) {
        let (a, b) = (max(a, u0), min(b, u1));
        if b - a > 0.05 {
            m.line(0, l.flat(a, v), l.flat(b, v), t);
        }
    }
}

/// A block of masonry with the rooms that lie in it left open. A wall that
/// runs on through a tower or a gatehouse would else stand in its rooms.
fn masonry(m: &mut Model, p: &Plan, mat: Mat, l: &Line, u: (f64, f64), v: (f64, f64), z: (f64, f64)) {
    let (u0, u1) = u;
    let (v0, v1) = v;
    let (z0, z1) = z;
    if m.lod > 0 || u1 - u0 < 1e-5 || v1 - v0 < 1e-5 || z1 - z0 < 1e-5 {
        m.block(mat, l, u0, u1, v0, v1, z0, z1);
        return;
    }
    let (nu, nv) = (max(1.0, ceil((u1 - u0) / 0.25)) as usize, max(1.0, ceil((v1 - v0) / 0.1)) as usize);
    let at = |i: usize, j: usize| l.flat(lerp(u0, u1, (i as f64 + 0.5) / nu as f64), lerp(v0, v1, (j as f64 + 0.5) / nv as f64));
    let c = l.flat((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    let far = root((u1 - u0) * (u1 - u0) + (v1 - v0) * (v1 - v0)) / 2.0;
    let near: Vec<&Cell> = p.cells.iter().filter(|k| k.level < z1 - 0.02 && k.level + k.clear > z0 + 0.02 && in_quad(&k.c, c) > -far
        && (0..nu).any(|i| (0..nv).any(|j| in_quad(&k.c, at(i, j)) > 0.05))).collect();
    if near.is_empty() {
        m.block(mat, l, u0, u1, v0, v1, z0, z1);
        return;
    }
    // Bands of height in which the same rooms are open.
    let mut cuts = vec![z0, z1];
    for k in near.iter() {
        cuts.extend([k.level, k.level + k.clear].iter().filter(|h| **h > z0 + 0.02 && **h < z1 - 0.02));
    }
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    for w in cuts.windows(2) {
        let h = (w[0] + w[1]) / 2.0;
        if w[1] - w[0] < 1e-5 {
            continue;
        }
        let open: Vec<&&Cell> = near.iter().filter(|k| k.level < h && k.level + k.clear > h).collect();
        // What is left at each slice: how much outside and how much inside.
        let left = |i: usize| -> (f64, f64) {
            let taken: Vec<usize> = (0..nv).filter(|j| open.iter().any(|k| in_quad(&k.c, at(i, *j)) > 0.05)).collect();
            match (taken.first(), taken.last()) {
                (Some(a), Some(b)) => {
                    let (a, b) = (lerp(v0, v1, *a as f64 / nv as f64), lerp(v0, v1, (*b + 1) as f64 / nv as f64));
                    // A skin too thin to stand is not left.
                    (if a - v0 < 0.12 { v0 } else { a }, if v1 - b < 0.12 { v1 } else { b })
                }
                _ => (v1, v1),
            }
        };
        let mut from = 0;
        let mut now = left(0);
        for i in 1..nu + 1 {
            let next = if i < nu { left(i) } else { (1.0e9, 1.0e9) };
            if mag(next.0 - now.0) < 1e-6 && mag(next.1 - now.1) < 1e-6 {
                continue;
            }
            let (a, b) = (lerp(u0, u1, from as f64 / nu as f64), lerp(u0, u1, i as f64 / nu as f64));
            m.block(mat, l, a, b, v0, now.0, w[0], w[1]);
            m.block(mat, l, a, b, now.1, v1, w[0], w[1]);
            from = i;
            now = next;
        }
    }
}

/// One stretch of the enceinte: the wall, the walk behind it and the parapet.
fn curtain(m: &mut Model, p: &Plan, c: &Coat, s: &Seg, gate: bool, rng: &mut Rng) {
    let l = along(s.a, s.b);
    if l.l < 0.5 {
        return;
    }
    let (wall, _, dress) = stone_of(s.era, &p.pick);
    let foot = min(p.land.high(s.a.x, s.a.y), p.land.high(s.b.x, s.b.y)) - 1.6;
    let foot = min(foot, p.wards[s.ward].level - 1.2);
    m.storey = 0;
    m.el(Kind::Wall, "curtain wall");
    // The face is battered: wider at the foot than at the walk.
    let base = s.t + if s.era == 5 { s.t * 1.2 } else { s.t * 0.26 };
    let steps = if m.lod == 0 { 7 } else { 2 };
    for i in 0..steps {
        let (z0, z1) = (lerp(foot, s.top - 0.3, i as f64 / steps as f64), lerp(foot, s.top - 0.3, (i + 1) as f64 / steps as f64));
        let k = lerp(base, s.t, (i as f64 + 0.5) / steps as f64);
        // The fan curve of a Japanese stone base is concave, not straight.
        let k = if s.era == 5 {
            let t = (i as f64 + 0.5) / steps as f64;
            lerp(base, s.t, root(t))
        } else {
            k
        };
        masonry(m, p, wall, &l, (0.0, l.l), (-k, 0.0), (z0, z1));
    }
    bearing(m, p, &l, 0.0, l.l, 0.0, s.t, p.wards[s.ward].level);
    // The gate passage is cut through the wall by the gatehouse.
    if gate {
        return;
    }
    // Arrow loops: in the storeys a ladder can reach, splayed inside.
    if m.lod == 0 && s.era < 5 {
        m.el(Kind::Window, "arrow loop");
        let rows = max(1.0, ((s.top - p.wards[s.ward].level) / 3.6).floor()) as usize;
        for r in 0..rows {
            let z = p.wards[s.ward].level + 1.1 + r as f64 * 3.6;
            if z > s.top - 2.4 {
                break;
            }
            let n = max(1.0, (l.l / 3.3).floor()) as usize;
            for i in 0..n {
                let u = (i as f64 + 0.5) * l.l / n as f64 + if r % 2 == 1 { 1.1 } else { 0.0 };
                if u > l.l - 0.6 || hollowed(p, l.flat(u, -s.t), z, z + 1.15) {
                    continue;
                }
                m.block(Mat::Section, &l, u - 0.055, u + 0.055, -s.t - 0.02, -s.t + 0.06, z, z + 1.15);
                m.block(Mat::Section, &l, u - 0.3, u + 0.3, -s.t - 0.02, -s.t + 0.04, z + 0.5, z + 0.62);
            }
        }
    }
    // The wall walk.
    m.el(Kind::Slab, "wall walk");
    masonry(m, p, dress, &l, (0.0, l.l), (-s.t - WALK, -s.t + 0.02), (s.top - 0.42, s.top));
    // Corbels under the walk where it oversails the inner face.
    if m.lod == 0 {
        m.el(Kind::Beam, "corbel");
        let n = max(1.0, (l.l / 1.9).floor()) as usize;
        for i in 0..n {
            let u = (i as f64 + 0.5) * l.l / n as f64;
            if hollowed(p, l.flat(u, -s.t - WALK / 2.0), s.top - 0.95, s.top - 0.42) {
                continue;
            }
            m.block(dress, &l, u - 0.17, u + 0.17, -s.t - WALK, -s.t, s.top - 0.95, s.top - 0.42);
        }
    }
    // Parapet outside, and a low rail inside.
    let crown = p.pick[CROWN];
    if crown == 1 && rng.chance(0.4) {
        machicolate(m, dress, s.a, s.b, s.top - 0.3, 0.1, s.t);
    }
    if m.lod > 0 {
        crenels(m, wall, s.a, s.b, s.top, 0.04, 0.42, crown);
    } else {
        for (u0, u1) in clear_runs(p, &l, -0.2, s.top, s.top + 1.8) {
            if u1 - u0 > 0.6 {
                crenels(m, wall, l.flat(u0, 0.0), l.flat(u1, 0.0), s.top, 0.04, 0.42, crown);
            }
        }
    }
    m.el(Kind::Railing, "inner parapet");
    masonry(m, p, wall, &l, (0.0, l.l), (-s.t - WALK - 0.34, -s.t - WALK), (s.top, s.top + 1.1));
    m.check("guard.height", 1.1, 1.067, false);
    // Garderobes on the outer face, over the ditch.
    if m.lod == 0 && s.built && rng.chance(0.5) && s.era < 6 {
        m.el(Kind::Ornament, "garderobe");
        let u = l.l * rng.range(0.3, 0.7);
        let z = p.wards[s.ward].level + rng.range(4.2, 7.0);
        if z < s.top - 2.6 {
            for k in 0..3 {
                m.block(dress, &l, u - 0.95 + 0.3 * k as f64, u + 0.95 - 0.3 * k as f64, -0.02, 0.55 - 0.16 * k as f64, z - 1.2 + 0.4 * k as f64, z - 0.8 + 0.4 * k as f64);
            }
            m.block(wall, &l, u - 0.85, u + 0.85, -0.02, 1.15, z, z + 2.3);
            m.el(Kind::Roof, "garderobe roof");
            m.block(c.roof, &l, u - 0.98, u + 0.98, -0.02, 1.3, z + 2.3, z + 2.6);
            m.el(Kind::Window, "garderobe shaft");
            m.block(Mat::Section, &l, u - 0.12, u + 0.12, 1.1, 1.16, z + 0.3, z + 1.0);
        }
    }
}

// ----------------------------------------------------------------- towers

/// The outline of a tower at a height, as a ring of points.
fn tower_ring(t: &Tower, r: f64, seg: usize) -> Vec<V2> {
    let n = if t.sides == 0 { seg } else { t.sides };
    let mut out = Vec::new();
    let k = if t.sides == 0 { 1.0 } else { 1.0 / cos(PI / n as f64) };
    for i in 0..n {
        let a = t.turn + TAU * i as f64 / n as f64 + if t.sides == 4 { PI / 4.0 } else { 0.0 };
        out.push(p2(t.at.x + r * k * cos(a), t.at.y + r * k * sin(a)));
    }
    out
}

fn tower(m: &mut Model, p: &Plan, t: &Tower, rng: &mut Rng) -> f64 {
    let (wall, roofm, dress) = stone_of(t.era, &p.pick);
    let foot = min(t.foot, p.land.high(t.at.x, t.at.y)) - 1.8;
    m.storey = 0;
    m.el(Kind::Wall, if t.role == 2 { "great tower" } else if t.role == 4 { "bastion" } else { "mural tower" });
    let seg = if m.lod == 0 { if t.r > 7.0 { 28 } else { 18 } } else { 10 };
    // A battered plinth, then the shaft.
    let plinth = t.foot + if t.role == 2 { 3.2 } else { 2.2 };
    if t.sides == 0 {
        let prof = if t.era == 5 {
            vec![(t.r * 1.5, foot), (t.r * 1.12, plinth), (t.r, t.top - 0.4), (t.r * 1.1, t.top - 0.1), (t.r * 1.1, t.top)]
        } else {
            vec![(t.r * 1.22, foot), (t.r * 1.05, plinth), (t.r, t.top - 0.4), (t.r * 1.1, t.top - 0.1), (t.r * 1.1, t.top)]
        };
        m.lathe(wall, t.at.x, t.at.y, &prof, seg, 0.0, TAU, 2);
        m.cap(wall, &tower_ring(t, t.r * 1.1, seg), t.top, true);
    } else {
        let steps = if m.lod == 0 { 5 } else { 2 };
        for i in 0..steps {
            let (z0, z1) = (lerp(foot, plinth, i as f64 / steps as f64), lerp(foot, plinth, (i + 1) as f64 / steps as f64));
            let k = lerp(t.r * 1.22, t.r, root((i as f64 + 0.5) / steps as f64));
            m.prism(wall, &tower_ring(t, k, seg), z0, z1);
        }
        m.prism(wall, &tower_ring(t, t.r, seg), plinth, t.top - 0.4);
        m.prism(dress, &tower_ring(t, t.r * 1.1, seg), t.top - 0.4, t.top);
    }
    m.line(0, t.at, p2(t.at.x + t.r, t.at.y), t.r);
    // Loops and windows up the tower.
    if m.lod == 0 && t.storeys > 0 {
        let ring = tower_ring(t, t.r, if t.sides == 0 { 12 } else { t.sides });
        let n = ring.len();
        for f in 0..t.storeys {
            let z = t.foot + 1.1 + f as f64 * p.hh;
            if z > t.top - 2.4 {
                break;
            }
            let fc = face_of(t.era, f, t.storeys, t.role == 2, true);
            for i in 0..n {
                if f % 2 == 1 && i % 2 == 1 {
                    continue;
                }
                let q = mid(ring[i], ring[(i + 1) % n]);
                let d = way(ring[i], ring[(i + 1) % n]);
                let a = step(q, d, -fc.wide / 2.0 - 0.3);
                let b = step(q, d, fc.wide / 2.0 + 0.3);
                if dist2(ring[i], ring[(i + 1) % n]) < fc.wide + 1.0 {
                    continue;
                }
                let line = along(a, b);
                if fc.loop_ {
                    m.el(Kind::Window, "arrow loop");
                    m.block(Mat::Section, &line, line.l / 2.0 - 0.06, line.l / 2.0 + 0.06, -0.05, 0.05, z, z + 1.2);
                } else {
                    m.el(Kind::Window, "window");
                    let o = Open { u: line.l / 2.0, w: fc.wide, sill: fc.sill, head: fc.sill + fc.head, top: fc.top, fill: Fill::Window(fc.lights, 2) };
                    m.block(dress, &line, 0.0, line.l, -0.12, 0.06, z, z + fc.sill + fc.head + 0.4);
                    // The masonry this window is cut through is the tower
                    // wall itself: about 3.2 m in a great tower and about a
                    // quarter of the radius in a mural tower, as the
                    // measured keeps are built.
                    let wt = if t.role == 2 { KEEP_WALL } else { max(0.9, t.r * 0.28) };
                    m.wall(Kind::Window, dress, a, b, z, fc.sill + fc.head + 0.4, wt, &[o]);
                }
            }
        }
    }
    // The crown.
    let crown = p.pick[CROWN];
    let mach = crown == 1 || t.role == 1 || t.role == 2 && crown != 5;
    let ring = tower_ring(t, t.r * 1.1, seg);
    if t.role != 4 {
        if mach && m.lod == 0 {
            for i in 0..ring.len() {
                machicolate(m, dress, ring[i], ring[(i + 1) % ring.len()], t.top - 0.5, 0.06, 0.3);
            }
        }
        m.el(Kind::Slab, "tower roof walk");
        m.cap(dress, &ring, t.top + 0.05, true);
        for i in 0..ring.len() {
            crenels(m, wall, ring[i], ring[(i + 1) % ring.len()], t.top, 0.05, 0.4, crown);
        }
    } else {
        m.el(Kind::Terrain, "bastion terreplein");
        m.cap(Mat::Grass, &ring, t.top + 0.05, true);
        for i in 0..ring.len() {
            let l = along(ring[i], ring[(i + 1) % ring.len()]);
            m.el(Kind::Wall, "bastion parapet");
            m.block(Mat::Earth, &l, 0.0, l.l, -1.9, 0.0, t.top, t.top + 1.9);
        }
    }
    let mut high = t.top + 2.1;
    if t.cap == 1 && t.role != 4 {
        high = max(high, if p.tall { spire(m, t, wall, roofm, dress, seg, rng) } else { tower_roof(m, t, roofm, dress, crown, seg, rng) });
    } else if t.cap == 2 && t.role != 4 {
        // A low leaded cap that hides behind the parapet.
        m.el(Kind::Roof, "leaded cap");
        let h = min(t.r * 0.45, 2.4);
        m.lathe(Mat::Bronze, t.at.x, t.at.y, &[(t.r * 1.05, t.top + 0.1), (0.0, t.top + 0.1 + h)], seg, 0.0, TAU, 2);
    }
    // A banner on the great tower.
    if t.role == 2 {
        m.el(Kind::Ornament, "flagstaff");
        m.bar(Mat::DarkTimber, p3(t.at.x, t.at.y, high), p3(t.at.x, t.at.y, high + 6.5), 0.16, 0.16);
        m.quad(Mat::RedPaint, p3(t.at.x, t.at.y, high + 3.0), p3(t.at.x + 3.4, t.at.y, high + 3.4), p3(t.at.x + 3.4, t.at.y, high + 5.6), p3(t.at.x, t.at.y, high + 6.2));
        high += 6.5;
    }
    high
}

/// A spire over the walk, and on a wide tower turrets round its shoulders,
/// each on its own corbel with a spire of its own.
fn spire(m: &mut Model, t: &Tower, wall: Mat, roofm: Mat, dress: Mat, seg: usize, rng: &mut Rng) -> f64 {
    let z = t.top;
    let sides = if t.sides == 0 { seg } else { t.sides };
    // A tower too wide for one roof carries a slimmer drum on its walk.
    let steep = rng.range(2.4, 3.5);
    let wide = t.r * 0.98 > roof_span(steep) * 0.5;
    let (r, foot) = if wide { (min(t.r * 0.62, roof_span(steep) * 0.48), z + 5.5) } else { (t.r * 0.98, z + 2.1) };
    m.check("castle.roof.span", 2.0 * r, roof_span(steep), true);
    m.el(Kind::Wall, "drum under the spire");
    m.prism(wall, &tower_ring(t, r, seg), z, foot);
    m.check("castle.spire.pitch", steep, 3.73, true);
    let one = |m: &mut Model, x: f64, y: f64, r: f64, z: f64, n: usize, curved: u8| -> f64 {
        let h = r * steep;
        m.el(Kind::Roof, "spire");
        // The foot flares, so that the rain falls clear of the wall.
        m.lathe(roofm, x, y, &[(r * 1.24, z - 0.25), (r * 0.96, z + h * 0.1), (r * 0.44, z + h * 0.55), (0.0, z + h)], n, 0.0, TAU, curved);
        m.el(Kind::Ornament, "finial");
        m.bar(Mat::Gold, p3(x, y, z + h - 0.2), p3(x, y, z + h + 1.3), 0.12, 0.12);
        z + h + 1.3
    };
    let mut high = one(m, t.at.x, t.at.y, r, foot, sides, if t.sides == 0 { 2 } else { 0 });
    if wide {
        let many = if t.role == 2 { 4 } else { 2 + rng.below(2) };
        for i in 0..many {
            let a = t.turn + TAU * (i as f64 + 0.5) / many as f64;
            let c = p2(t.at.x + cos(a) * t.r * 1.02, t.at.y + sin(a) * t.r * 1.02);
            let q = limit(t.r * 0.2, 1.1, 1.7);
            let head = z + rng.range(3.0, 5.0);
            m.el(Kind::Wall, "corner turret");
            m.lathe(dress, c.x, c.y, &[(0.1, z - 4.2), (q, z - 2.2)], 12, 0.0, TAU, 2);
            m.lathe(wall, c.x, c.y, &[(q, z - 2.2), (q, head)], 12, 0.0, TAU, 2);
            high = max(high, one(m, c.x, c.y, q, head, 12, 2));
        }
    }
    high
}

fn tower_roof(m: &mut Model, t: &Tower, roofm: Mat, dress: Mat, crown: usize, seg: usize, rng: &mut Rng) -> f64 {
    let z = t.top + 2.1;
    let r = t.r * 1.14;
    let pitch = pitch_of(t.era, crown);
    // No timber roof is framed over more than one clear span. A tower wider
    // than that carries a ring of roof round an open court instead, which is
    // what a shell keep is.
    let most = roof_span(pitch);
    let ring_roof = 2.0 * r > most;
    let well = if ring_roof { r - most * 0.5 } else { 0.0 };
    m.check("castle.roof.span", 2.0 * (r - well), most, true);
    m.check("castle.roof.pitch", pitch, 1.73, true);
    match crown {
        5 => {
            // Tiers of swept eaves, each clearly smaller than the one below
            // it, on the fan curve of the stone base below.
            m.el(Kind::Roof, "tiered roof");
            let tiers = 2 + rng.below(3);
            let mut zz = z;
            let mut rr = min(r, most * 0.5);
            for i in 0..tiers {
                let eave = rr * 1.22;
                let h = eave * pitch;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for k in 0..6 {
                    let sx = k as f64 / 5.0;
                    // The eave lifts at the edge and the ridge is small.
                    let rad = lerp(eave, rr * 0.16, sx);
                    let up = zz + h * (sx * sx * 0.72 + sx * 0.28) - h * 0.1 * (1.0 - sx) * (1.0 - sx);
                    let ring2 = tower_ring(t, rad, seg);
                    let mut row = Vec::new();
                    for q in ring2.iter() {
                        row.push(p3(q.x, q.y, up));
                    }
                    row.push(p3(ring2[0].x, ring2[0].y, up));
                    g.push(row);
                }
                m.grid(roofm, &g, false, 0);
                // The white storey under the next tier, with its dark boards.
                zz += h * 0.92;
                let next = rr * 0.76;
                if i + 1 < tiers {
                    m.el(Kind::Wall, "tier");
                    m.prism(Mat::Whitewash, &tower_ring(t, next, seg), zz - 0.1, zz + 2.5);
                    m.el(Kind::Window, "tier window");
                    let ring2 = tower_ring(t, next, if t.sides == 0 { 8 } else { t.sides });
                    for k in 0..ring2.len() {
                        let q = mid(ring2[k], ring2[(k + 1) % ring2.len()]);
                        let e = left(way(ring2[k], ring2[(k + 1) % ring2.len()]));
                        let wide = min(1.9, dist2(ring2[k], ring2[(k + 1) % ring2.len()]) * 0.45);
                        let line = along(step(q, e, -wide / 2.0), step(q, e, wide / 2.0));
                        m.block(Mat::DarkTimber, &line, 0.0, line.l, -0.07, 0.07, zz + 0.6, zz + 1.9);
                        m.block(Mat::Section, &line, 0.1, line.l - 0.1, -0.02, 0.02, zz + 0.7, zz + 1.8);
                    }
                    zz += 2.4;
                }
                rr = next;
                if i + 1 == tiers {
                    m.el(Kind::Ornament, "finial");
                    m.lathe(Mat::Gold, t.at.x, t.at.y, &[(0.0, zz), (0.42, zz + 0.5), (0.16, zz + 1.2), (0.0, zz + 1.7)], 10, 0.0, TAU, 1);
                    zz += 1.7;
                }
            }
            zz
        }
        _ if ring_roof => {
            // A ring of roof round an open court, with a parapet inside it.
            m.el(Kind::Roof, "ring roof");
            let h = (r - well) * pitch * 0.5;
            let outer = tower_ring(t, r * 1.12, seg);
            let inner = tower_ring(t, well, seg);
            let ridge = tower_ring(t, (r + well) / 2.0, seg);
            for i in 0..outer.len() {
                let j = (i + 1) % outer.len();
                m.quad(roofm, p3(outer[i].x, outer[i].y, z), p3(outer[j].x, outer[j].y, z),
                    p3(ridge[j].x, ridge[j].y, z + h), p3(ridge[i].x, ridge[i].y, z + h));
                m.quad(roofm, p3(ridge[i].x, ridge[i].y, z + h), p3(ridge[j].x, ridge[j].y, z + h),
                    p3(inner[j].x, inner[j].y, z + 0.4), p3(inner[i].x, inner[i].y, z + 0.4));
            }
            m.el(Kind::Railing, "court parapet");
            for i in 0..inner.len() {
                m.rail(dress, inner[i], inner[(i + 1) % inner.len()], z + 0.4, 1.12, 1.1);
            }
            z + h + 0.4
        }
        4 => {
            // A steep slated roof with dormers in it.
            m.el(Kind::Roof, "steep roof");
            let h = r * pitch;
            let ring = tower_ring(t, r * 1.12, seg);
            let apex = p3(t.at.x, t.at.y, z + h);
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                m.tri(roofm, p3(a.x, a.y, z), p3(b.x, b.y, z), apex);
            }
            if m.lod == 0 && r > 3.0 {
                let n = ring.len();
                for i in 0..n {
                    if i % 2 == 1 {
                        continue;
                    }
                    let q = mid(ring[i], ring[(i + 1) % n]);
                    let d = way(t.at, q);
                    m.el(Kind::Window, "dormer");
                    let a = step(q, left(d), -0.7);
                    let b = step(q, left(d), 0.7);
                    let l = along(a, b);
                    m.block(dress, &l, 0.0, l.l, -0.6, 0.25, z + 0.3, z + 2.2);
                    m.block(Mat::Glass, &l, 0.3, l.l - 0.3, 0.2, 0.26, z + 0.6, z + 1.9);
                    m.el(Kind::Roof, "dormer roof");
                    m.tri(roofm, l.at(0.0, 0.3, z + 2.2), l.at(l.l, 0.3, z + 2.2), l.at(l.l / 2.0, -0.6, z + 3.3));
                    m.quad(roofm, l.at(0.0, 0.3, z + 2.2), l.at(l.l / 2.0, -0.6, z + 3.3), l.at(l.l / 2.0, -0.7, z + 3.3), l.at(0.0, 0.25, z + 2.2));
                    m.quad(roofm, l.at(l.l, 0.3, z + 2.2), l.at(l.l, 0.25, z + 2.2), l.at(l.l / 2.0, -0.7, z + 3.3), l.at(l.l / 2.0, -0.6, z + 3.3));
                }
            }
            m.el(Kind::Ornament, "finial");
            m.bar(Mat::DarkMetal, apex, p3(apex.x, apex.y, apex.z + min(2.2, r * 0.5)), 0.1, 0.1);
            z + h + min(2.2, r * 0.5)
        }
        _ => {
            // A cone or a pyramid, at the pitch the climate allows.
            m.el(Kind::Roof, "cone roof");
            let h = r * pitch;
            m.lathe(roofm, t.at.x, t.at.y, &[(r * 1.16, z), (r * 1.1, z + h * 0.08), (0.0, z + h)], if t.sides == 0 { seg } else { t.sides }, 0.0, TAU, if t.sides == 0 { 2 } else { 0 });
            let staff = min(2.4, r * 0.55);
            m.el(Kind::Ornament, "weathervane");
            m.bar(Mat::DarkMetal, p3(t.at.x, t.at.y, z + h), p3(t.at.x, t.at.y, z + h + staff), 0.08, 0.08);
            m.quad(Mat::DarkMetal, p3(t.at.x, t.at.y, z + h + staff * 0.6), p3(t.at.x + 1.2, t.at.y, z + h + staff * 0.7), p3(t.at.x + 1.2, t.at.y, z + h + staff * 0.88), p3(t.at.x, t.at.y, z + h + staff * 0.96));
            z + h + staff
        }
    }
}

// ---------------------------------------------------------------- the gate

fn gatehouse(m: &mut Model, p: &Plan, c: &Coat, g: usize, rng: &mut Rng) {
    let s = p.segs[g];
    let (wall, _, dress) = stone_of(s.era, &p.pick);
    let l = along(s.a, s.b);
    let foot = p.wards[s.ward].level - 1.4;
    let u = l.l / 2.0;
    let wide = min(3.4, max(2.6, l.l * 0.3));
    m.storey = 0;
    // The wall on each side of the passage.
    m.el(Kind::Wall, "gatehouse");
    for (a, b) in [(0.0, u - wide / 2.0), (u + wide / 2.0, l.l)] {
        if b - a < 0.2 {
            continue;
        }
        masonry(m, p, wall, &l, (a, b), (-s.t - 2.4, 0.0), (foot, s.top + 3.4));
    }
    // Over the passage.
    m.el(Kind::Vault, "gate passage");
    let pass = 4.6;
    masonry(m, p, wall, &l, (u - wide / 2.0, u + wide / 2.0), (-s.t - 2.4, 0.0), (foot + pass, s.top + 3.4));
    m.block(Mat::Interior, &l, u - wide / 2.0, u + wide / 2.0, -s.t - 2.4, 0.0, foot + pass - 0.35, foot + pass);
    m.block(Mat::Paving, &l, u - wide / 2.0, u + wide / 2.0, -s.t - 2.4, 0.08, foot, p.wards[s.ward].level - 0.02);
    let floor = p.wards[s.ward].level;
    bearing(m, p, &l, 0.0, u - wide / 2.0, -s.t / 2.0, s.t, floor);
    m.line(4, l.flat(u - wide / 2.0, -s.t / 2.0), l.flat(u + wide / 2.0, -s.t / 2.0), s.t);
    bearing(m, p, &l, u + wide / 2.0, l.l, -s.t / 2.0, s.t, floor);
    // The arch, the portcullis groove and the murder holes.
    m.el(Kind::Ornament, "gate arch");
    let o = Open { u, w: wide, sill: 0.0, head: pass, top: if s.era >= 4 { Top::Segment } else if s.era == 1 || s.era == 3 { Top::Pointed } else { Top::Round }, fill: Fill::Void };
    m.archivolt(dress, s.a, s.b, foot, &o, 0.02, 0.5, 0.55);
    m.el(Kind::Ornament, "portcullis");
    let pz = foot + pass;
    for k in 0..max(2.0, (wide / 0.32).floor()) as usize {
        let x = u - wide / 2.0 + 0.16 + k as f64 * 0.32;
        m.block(Mat::DarkMetal, &l, x - 0.045, x + 0.045, -0.46, -0.34, pz - 1.1, pz + 2.6);
    }
    for k in 0..4 {
        let z = pz + 0.2 + k as f64 * 0.6;
        m.block(Mat::DarkMetal, &l, u - wide / 2.0, u + wide / 2.0, -0.46, -0.34, z, z + 0.09);
    }
    m.el(Kind::Ornament, "murder holes");
    for k in 0..3 {
        let x = u - wide / 4.0 + k as f64 * wide / 4.0;
        m.block(Mat::Section, &l, x - 0.16, x + 0.16, -s.t - 1.5, -s.t - 1.0, pz - 0.36, pz + 0.1);
    }
    // The gates themselves.
    m.el(Kind::Door, "gates");
    m.block(Mat::DarkTimber, &l, u - wide / 2.0 + 0.04, u - 0.02, -s.t - 1.0, -s.t - 0.88, foot, foot + pass - 0.6);
    m.block(Mat::DarkTimber, &l, u + 0.02, u + wide / 2.0 - 0.04, -s.t - 1.0, -s.t - 0.88, foot, foot + pass - 0.6);
    // The walk and the crown over the gate, machicolated.
    if m.lod == 0 {
        machicolate(m, dress, s.a, s.b, s.top + 2.6, 0.06, s.t);
    }
    m.el(Kind::Slab, "gate roof");
    m.block(dress, &l, 0.0, l.l, -s.t - 2.5, 0.05, s.top + 3.4, s.top + 3.6);
    crenels(m, wall, s.a, s.b, s.top + 3.6, 0.05, 0.42, p.pick[CROWN]);
    // A window over the gate, where the castle has grown soft enough for one.
    if s.era >= 4 {
        m.el(Kind::Window, "window over the gate");
        let fc = face_of(s.era, 2, 3, true, true);
        let o = Open { u, w: fc.wide, sill: 0.0, head: fc.head, top: fc.top, fill: Fill::Window(fc.lights, 2) };
        m.wall(Kind::Window, dress, s.a, s.b, s.top + 0.6, fc.head + 0.5, 0.35, &[o]);
    } else {
        m.el(Kind::Ornament, "arms over the gate");
        m.block(dress, &l, u - 0.8, u + 0.8, -0.1, 0.2, s.top + 0.8, s.top + 2.2);
        m.block(Mat::RedPaint, &l, u - 0.55, u + 0.55, 0.2, 0.26, s.top + 1.0, s.top + 2.0);
    }
    // The barbican, the drawbridge and the bridge over the ditch.
    let out = p2(-left(way(s.a, s.b)).x, -left(way(s.a, s.b)).y);
    let mouth = step(mid(s.a, s.b), out, 0.4);
    if p.pick[GATE] == 1 && s.ward == 0 {
        m.el(Kind::Wall, "barbican");
        let long = rng.range(11.0, 20.0);
        let e = left(out);
        let w = wide / 2.0 + 2.6;
        for side in [-1.0, 1.0] {
            let a = step(step(mouth, e, side * w), out, 0.0);
            let b = step(a, out, long);
            let bl = along(a, b);
            m.block(wall, &bl, 0.0, bl.l, if side > 0.0 { -1.5 } else { 0.0 }, if side > 0.0 { 0.0 } else { 1.5 }, foot, foot + 7.4);
            crenels(m, wall, if side > 0.0 { a } else { b }, if side > 0.0 { b } else { a }, foot + 7.4, 0.05, 0.4, p.pick[CROWN]);
            m.line(0, a, b, 1.5);
        }
        // The barbican turns at its far end, so the way in is not straight.
        let far = step(mouth, out, long);
        let a = step(far, e, -w);
        let b = step(far, e, w - 3.2);
        let bl = along(a, b);
        m.block(wall, &bl, 0.0, bl.l, 0.0, 1.5, foot, foot + 7.4);
        crenels(m, wall, a, b, foot + 7.4, 0.05, 0.4, p.pick[CROWN]);
        m.line(0, a, b, 1.5);
    }
    if let Some((ring, half, bed)) = &p.land.moat {
        let d = mag(inside(ring, mouth));
        if d < half + 24.0 && s.ward == 0 {
            // A bridge on piers, with the last span a drawbridge.
            m.el(Kind::Bridge, "bridge over the ditch");
            let e = left(out);
            let span = half + 10.0;
            let n = max(2.0, (span / 5.0).floor()) as usize;
            let z = p.wards[s.ward].level - 0.1;
            for i in 0..n {
                let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                let a = step(mouth, out, lerp(2.0, span, t0));
                let b = step(mouth, out, lerp(2.0, span, t1));
                let bl = along(a, b);
                m.block(if i + 1 == n { Mat::DarkTimber } else { Mat::Stone }, &bl, 0.0, bl.l, -2.0, 2.0, z - 0.4, z);
                if i + 1 < n {
                    let q = b;
                    m.prism(Mat::Stone, &vec![step(q, e, -1.5), step(q, out, 1.2), step(q, e, 1.5), step(q, out, -1.2)], bed - 0.5, z - 0.4);
                }
                m.el(Kind::Railing, "bridge rail");
                for side in [-1.0, 1.0] {
                    m.rail(Mat::DarkTimber, step(a, e, side * 1.9), step(b, e, side * 1.9), z, 1.1, 1.2);
                }
            }
            let _ = c;
        }
    }
}

// ----------------------------------------------------------------- rooms

fn rooms(m: &mut Model, p: &Plan, c: &Coat, hh: f64, full: bool, rng: &mut Rng) {
    let last = p.eras[p.eras.len() - 1];
    let look = match last {
        0 => Look::Medieval,
        1 | 3 => Look::Gothic,
        2 => Look::Medieval,
        4 => Look::Renaissance,
        5 => Look::Japanese,
        6 => Look::Baroque,
        7 => Look::Victorian,
        _ => Look::Modern,
    };
    // Storeys, for the services and the inspector.
    let mut low = 1.0e9;
    let mut high: f64 = 0.0;
    for k in p.cells.iter() {
        low = min(low, k.level);
        high = max(high, k.level + k.clear);
    }
    let many = max(1.0, ((high - low) / hh).floor() + 1.0) as usize;
    for f in 0..many {
        m.storeys.push(Storey { level: low + f as f64 * hh, height: hh });
    }
    m.lining = Some(Mat::Plaster);
    // Which rooms stand where, so that walls know their neighbours.
    let n = p.cells.len();
    let mut ids: Vec<usize> = Vec::new();
    for (idx, k) in p.cells.iter().enumerate() {
        m.storey = k.storey as i32;
        m.stand_on(k.level);
        let mut c4 = k.c;
        for q in c4.iter_mut() {
            *q = m.world(*q);
        }
        m.spaces.push(Space {
            name: k.name.to_string(), storey: k.storey as i32, level: m.base.z + k.level, corners: c4, parts: Vec::new(),
            area: quad_area(&k.c), height: k.clear, glazing: 0.0,
            habitable: k.light && k.zone != Zone::Pass, load: 18.58,
            exit: k.way_out
                || p.links.iter().any(|g| (g.a == idx && g.b == OUTSIDE) || (g.b == idx && g.a == OUTSIDE)),
        });
        ids.push(m.spaces.len() - 1);
    }
    // Floors and ceilings.
    for i in 0..n {
        let k = &p.cells[i];
        // A stair turret has landings and no floors: a floor would stop the
        // stair that climbs through it.
        if k.name == TURRET {
            continue;
        }
        m.storey = k.storey as i32;
        m.stand_on(k.level);
        m.el(Kind::Slab, "floor");
        let (wall, _, dress) = stone_of(k.era, &p.pick);
        let under = if k.level < p.wards[0].level + 0.9 { Mat::Paving } else { dress };
        if k.hole > 0.1 {
            ringed(m, under, &k.c, k.hole, k.level - 0.14, k.level);
            m.el(Kind::Railing, "stair guard");
            let mid_ = quad_mid(&k.c);
            let n = 14;
            // It leaves the place open where the treads reach this floor.
            let gate = p.flights.iter().find(|f| f.sort != 0 && dist2(f.at, mid_) < 0.3).map(|f| {
                let (_, rise) = rules::risers(f.to - f.from, 0.215);
                -(k.level - f.from) / rise * NEWEL
            });
            for j in 0..n {
                let (a, b) = (TAU * j as f64 / n as f64, TAU * (j + 1) as f64 / n as f64);
                if gate.map_or(false, |g| cos((a + b) / 2.0 - g) > 0.85) {
                    continue;
                }
                m.rail(dress, p2(mid_.x + k.hole * cos(a), mid_.y + k.hole * sin(a)), p2(mid_.x + k.hole * cos(b), mid_.y + k.hole * sin(b)), k.level, 1.12, 0.9);
            }
        } else {
            // Boards on joists, with the joists themselves in the depth the
            // storey leaves for them. On the ground it is stone on earth.
            let down = if k.level < p.wards[0].level + 0.9 { 0.5 } else { 0.14 };
            m.prism(under, &vec![k.c[0], k.c[1], k.c[2], k.c[3]], k.level - down, k.level - 0.02);
        }
        m.el(Kind::Slab, "floor finish");
        let finish = match k.zone {
            Zone::Private => if k.era >= 4 { Mat::FloorWood } else { Mat::FloorStone },
            Zone::Wet => Mat::FloorStone,
            _ => if k.name == "great hall" || k.name == "chapel" { Mat::FloorStone } else if k.era >= 4 { Mat::FloorWood } else { Mat::FloorStone },
        };
        if k.hole < 0.1 {
            m.prism(finish, &vec![k.c[0], k.c[1], k.c[2], k.c[3]], k.level - 0.02, k.level);
        }
        // A vault over an undercroft, a flat ceiling elsewhere, and nothing
        // over a room that is open to its roof.
        if !k.shaft && (!k.tall || !great(k) && over(&p.cells, i) < 1.0e8) {
            m.el(Kind::Slab, "ceiling");
            if k.name == "undercroft" || k.name == "wine cellar" || k.zone == Zone::Service && k.era < 4 {
                vault(m, &k.c, k.level + k.clear - 0.1, min(2.6, k.clear * 0.45), wall);
            } else {
                m.prism(Mat::Ceiling, &vec![k.c[0], k.c[1], k.c[2], k.c[3]], k.level + k.clear - 0.04, k.level + k.clear);
            }
        }
        // The room round a stair has the floor above it for a ceiling. Where
        // no floor lies there it gets one of its own, open only where the
        // stair climbs on.
        if k.shaft && !k.tall {
            let (mid_, top) = (quad_mid(&k.c), k.level + k.clear);
            let above = p.cells.iter().any(|c| c.shaft && c.level > k.level + 1.0 && c.level < top + 0.9 && dist2(quad_mid(&c.c), mid_) < 0.3);
            if !above {
                let on = p.flights.iter().filter(|f| f.sort != 0 && dist2(f.at, mid_) < 0.3 && f.to > top + 0.3).map(|f| f.r + 0.25).fold(0.0, max);
                m.el(Kind::Slab, "ceiling");
                if on > 0.1 {
                    ringed(m, Mat::Ceiling, &k.c, on, top - 0.04, top);
                } else {
                    m.prism(Mat::Ceiling, &vec![k.c[0], k.c[1], k.c[2], k.c[3]], top - 0.04, top);
                }
            }
        }
        let _ = wall;
    }
    // Walls: between rooms, and on each outer face. A wall shared by two
    // rooms is drawn once, by the one with the lower number, and that same
    // pass hangs the doors in it, so that every door recorded really is an
    // opening in the plan.
    let mut glass: Vec<f64> = vec![0.0; n];
    // The windows of each room: middle, width and sill over the floor.
    let mut panes: Vec<(usize, V2, f64, f64)> = Vec::new();
    // Every wall that stands, with its foot and its top, and the sides that
    // were left to the room beyond.
    let mut stand: Vec<(V2, V2, f64, f64)> = Vec::new();
    let mut lent: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        let k = &p.cells[i];
        m.storey = k.storey as i32;
        m.stand_on(k.level);
        let (wall, _, dress) = stone_of(k.era, &p.pick);
        let grand = rich(k);
        for side in 0..4 {
            let (a, b) = (k.c[side], k.c[(side + 1) % 4]);
            let l = dist2(a, b);
            // The round shell of a turret is its wall, except to the room.
            if l < 0.4 || k.name == TURRET && side != 2 {
                continue;
            }
            // A room is drawn anticlockwise, so the outside of a side lies
            // on its right.
            let d = way(a, b);
            let out = p2(d.y, -d.x);
            // The room on the other side is the one the probe lies deepest
            // inside, and of those the one nearest this room's own level, so
            // that both rooms name the same wall.
            let mate = across(&p.cells, i, side, hh);
            // Only step aside for the other room where it names this room
            // back. A long room faces several short ones and can name only
            // one of them, and the rest would be left with no wall and no
            // door at all.
            if mate != NONE && mate < i {
                let mut back = false;
                for t in 0..4 {
                    if across(&p.cells, mate, t, hh) == i {
                        back = true;
                    }
                }
                if back {
                    lent.push((i, side));
                    continue;
                }
            }
            stand.push((a, b, k.level, k.level + k.clear));
            let hung = hung(p, i, side);
            for (o, g) in hung.iter() {
                let g = &p.links[*g];
                let other = if g.a == i { g.b } else { g.a };
                let stair = g.a < n && p.cells[g.a].name == TURRET;
                m.check("door.clear", g.w - 0.14, 0.815, false);
                // The door is recorded on the face of the wall, a hair into
                // the room, so that it lies between the two rooms it names.
                let at = step(a, d, o.u);
                let on = step(at, out, -0.02);
                if other == OUTSIDE {
                    m.link(ids[i], OUTSIDE, on.x, on.y, g.w);
                    m.spot("gate", on, out);
                } else if g.a < n && g.b < n && (!stair || k.name == TURRET || mate == g.a) {
                    // Between two rooms with a thick wall it hangs in the
                    // middle of that wall, where the wall is drawn.
                    let gap = if mate != NONE { max(0.0, -in_quad(&p.cells[mate].c, at)) } else { 0.0 };
                    let at = if gap > 0.3 { step(at, out, gap / 2.0) } else { at };
                    m.link(ids[g.a], ids[g.b], at.x, at.y, g.w);
                }
            }
            let opens: Vec<Open> = hung.iter().map(|h| h.0.clone()).collect();
            if mate != NONE {
                // The wall between the two files of one range carries the
                // floors each side of it, so it is a bearing wall of real
                // thickness and not a partition.
                let spine = p.cells[mate].part == k.part && p.cells[mate].mural != k.mural;
                // A thick wall fills the whole gap between the two rooms, and
                // the floor goes on through its doors.
                let gap = max(0.0, -in_quad(&p.cells[mate].c, mid(a, b)));
                let spine = spine || gap > 0.3;
                let t = if gap > 0.3 { gap } else if spine { SPINE } else { 0.6 };
                let (a, b) = if gap > 0.3 { (step(a, out, gap / 2.0), step(b, out, gap / 2.0)) } else { (a, b) };
                if gap > 0.3 && full {
                    m.el(Kind::Slab, "threshold");
                    let h = gap / 2.0;
                    m.prism(dress, &vec![step(a, out, -h), step(b, out, -h), step(b, out, h), step(a, out, h)].into_iter().rev().collect::<Vec<V2>>(), k.level - 0.14, k.level);
                }
                if full {
                    m.wall(if spine { Kind::Wall } else { Kind::Partition }, wall, a, b, k.level, k.clear + if spine { DECK } else { 0.0 }, t, &opens);
                } else {
                    m.line(0, a, b, t);
                }
                continue;
            }
            // The side that faces the curtain, or open air.
            let mut seen = Vec::new();
            if side == 0 && k.mural {
                glass[i] += mural_face(m, p, k, a, b, wall, dress, grand, &opens, &mut seen);
            } else {
                glass[i] += inner_face(m, p, k, a, b, wall, dress, grand, &opens, full, &mut seen);
            }
            panes.extend(seen.into_iter().map(|q: (V2, f64, f64)| (i, q.0, q.1, q.2)));
        }
    }
    // The room beyond draws a shared wall as long as its own side, from its
    // own floor. What that leaves open of a longer side, or below a higher
    // floor, is closed here, all but the doors.
    if full {
        for (i, side) in lent {
            let k = &p.cells[i];
            if k.name == TURRET {
                continue;
            }
            let (a, b) = (k.c[side], k.c[(side + 1) % 4]);
            let l = along(a, b);
            let d = way(a, b);
            let out = p2(d.y, -d.x);
            let shut = |u: f64| {
                let q = l.flat(u, 0.0);
                stand.iter().any(|s| {
                    let e = way(s.0, s.1);
                    let (x, y) = ((q.x - s.0.x) * e.x + (q.y - s.0.y) * e.y, (q.y - s.0.y) * e.x - (q.x - s.0.x) * e.y);
                    mag(e.x * d.y - e.y * d.x) < 0.2 && x > -0.15 && x < dist2(s.0, s.1) + 0.15 && mag(y) < CROSS + 0.3
                        && s.2 < k.level + 0.3 && s.3 > k.level + min(k.clear - 0.3, 2.2)
                })
            };
            let count = max(1.0, ceil(l.l / 0.2)) as usize;
            let mut runs: Vec<(f64, f64)> = Vec::new();
            for j in 0..count {
                let (u0, u1) = (l.l * j as f64 / count as f64, l.l * (j + 1) as f64 / count as f64);
                if shut((u0 + u1) / 2.0) {
                    continue;
                }
                match runs.last_mut() {
                    Some(r) if r.1 > u0 - 1e-6 => r.1 = u1,
                    _ => runs.push((u0, u1)),
                }
            }
            m.storey = k.storey as i32;
            m.stand_on(k.level);
            let (wall, _, _) = stone_of(k.era, &p.pick);
            for (u0, u1) in runs {
                if u1 - u0 < 0.35 {
                    continue;
                }
                let mut opens: Vec<Open> = Vec::new();
                for (o, _) in hung(p, i, side) {
                    let (x0, x1) = (max(o.u - o.w / 2.0, u0), min(o.u + o.w / 2.0, u1));
                    if x1 - x0 > 0.05 {
                        opens.push(void((x0 + x1) / 2.0 - u0, x1 - x0, 0.0, o.head, Top::Flat));
                    }
                }
                opens.sort_by(|x, y| x.u.partial_cmp(&y.u).unwrap_or(std::cmp::Ordering::Equal));
                let from = m.plan.len();
                m.wall(Kind::Partition, wall, step(l.flat(u0, 0.0), out, 0.15), step(l.flat(u1, 0.0), out, 0.15), k.level, k.clear, 0.3, &opens);
                // It closes the room and carries nothing.
                let new: Vec<PlanLine> = m.plan.drain(from..).filter(|q| q.kind == 0).map(|q| PlanLine { veil: true, ..q }).collect();
                m.plan.extend(new);
            }
        }
    }
    for i in 0..n {
        m.spaces[ids[i]].glazing = glass[i];
    }
    // The shells of the turrets, and the doors they have to the ward.
    for f in p.flights.iter().filter(|f| f.sort == 0) {
        let on: Vec<usize> = (0..n).filter(|i| p.cells[*i].name == TURRET && dist2(quad_mid(&p.cells[*i].c), f.at) < 0.3).collect();
        let out = turret_stops(f, &p.wards, hh).into_iter().find_map(|s| s.door.map(|d| (s.z, d)));
        let first = out.and_then(|o| on.iter().cloned().min_by(|a, b| {
            mag(p.cells[*a].level - o.0).partial_cmp(&mag(p.cells[*b].level - o.0)).unwrap_or(std::cmp::Ordering::Equal)
        }));
        let back = angle(-f.face.y, -f.face.x);
        let r = f.r + SHELL;
        let at = |t: f64| p2(f.at.x + r * cos(back - t), f.at.y + r * sin(back - t));
        for i in on {
            m.storey = p.cells[i].storey as i32;
            m.stand_on(p.cells[i].level);
            let veil = m.veil;
            m.veil = true;
            let mut runs = vec![(SLOT, TAU - SLOT)];
            if let (Some((_, d)), true) = (out, first == Some(i)) {
                let half = 0.5 / r;
                runs = vec![(SLOT, d - half), (d + half, TAU - SLOT)];
                m.line(2, at(d - half), at(d + half), 0.4);
                let q = step(f.at, way(f.at, at(d)), f.r + 0.3);
                m.link(ids[i], OUTSIDE, q.x, q.y, 1.0);
            }
            for (t0, t1) in runs {
                let k = max(1.0, ceil((t1 - t0) / 0.5)) as usize;
                for j in 0..k {
                    m.line(0, at(lerp(t0, t1, j as f64 / k as f64)), at(lerp(t0, t1, (j + 1) as f64 / k as f64)), 0.4);
                }
            }
            m.veil = veil;
        }
    }
    for g in p.links.iter().filter(|g| g.up) {
        m.link(ids[g.a], ids[g.b], g.at.x, g.at.y, g.w);
    }

    // Where piers come down through a room from the rooms above it.
    let mut posts: Vec<(usize, V2)> = Vec::new();
    // Columns that the last calculation asked for stand in the rooms too.
    let mut dressed: Vec<(usize, V2, f64)> = Vec::new();
    let (o, u, v) = (m.world(p2(0.0, 0.0)), m.world(p2(1.0, 0.0)), m.world(p2(0.0, 1.0)));
    for q in m.props.iter() {
        let (x, y) = (q.1.x - o.x, q.1.y - o.y);
        let at = p2(x * (u.x - o.x) + y * (u.y - o.y), x * (v.x - o.x) + y * (v.y - o.y));
        for (j, c) in p.cells.iter().enumerate() {
            if c.storey as i32 == q.0 && in_quad(&c.c, at) > 0.0 {
                posts.push((j, at));
                // It is dressed like the rest of the room.
                if full && c.name != TURRET && c.era < 5 {
                    let side = m.thick.iter().filter(|t| t.0 == q.0 && dist2(t.1, q.1) < 0.4).map(|t| t.2).fold(0.6, max);
                    dressed.push((j, at, side));
                }
            }
        }
    }
    for (j, at, side) in dressed {
        let c = &p.cells[j];
        m.storey = c.storey as i32;
        m.stand_on(c.level);
        grand::casing(m, &grand::skin(mood(&p.pick)), at, side, c.level, c.level + c.clear);
    }
    // The arcades that halve the span of the wide rooms, and the span every
    // other room answers for.
    for (ki, k) in p.cells.iter().enumerate() {
        if great(k) {
            // Two rows of piers leave the middle two thirds for the nave.
            let w = min(dist2(k.c[0], k.c[1]), dist2(k.c[0], k.c[3]));
            m.check("castle.joist.span", grand::nave(w - 2.0 * REVEAL), JOIST, true);
            continue;
        }
        if k.aisle < 0.01 {
            if !k.tall {
                m.check("castle.joist.span", min(dist2(k.c[0], k.c[1]), dist2(k.c[0], k.c[3])), JOIST, true);
            }
            continue;
        }
        m.storey = k.storey as i32;
        m.stand_on(k.level);
        let (wall, _, dress) = stone_of(k.era, &p.pick);
        // One row of piers down the middle, or as many as the depth needs.
        // The floor spans the shorter way: along the row or between rows.
        let (long, depth) = (dist2(k.c[0], k.c[1]), dist2(k.c[0], k.c[3]));
        let rows = arcade_rows(k);
        let span = if rows.len() > 1 { depth / (rows.len() + 1) as f64 } else { depth * max(k.aisle, 1.0 - k.aisle) };
        m.check("castle.joist.span", min(long, span), JOIST, true);
        for at in rows {
            let a = p2(lerp(k.c[0].x, k.c[3].x, at), lerp(k.c[0].y, k.c[3].y, at));
            let b = p2(lerp(k.c[1].x, k.c[2].x, at), lerp(k.c[1].y, k.c[2].y, at));
            let l = along(a, b);
            if l.l < 3.0 {
                continue;
            }
            let bays = max(2.0, (l.l / 3.6).floor()) as usize;
            let t = if k.tall { 0.62 } else { 0.5 };
            // The arches end under the ceiling: flat ones where a round or a
            // pointed one would rise through the floor above.
            let wide = l.l / bays as f64 - t;
            let crown = min(k.clear - 0.25, if k.tall { 4.2 } else { 2.6 } + wide * 0.5);
            let shape = if k.era == 1 || k.era == 3 { Top::Pointed } else { Top::Round };
            let shape = if crown - arch_rise(shape, wide) < 1.7 { Top::Segment } else { shape };
            let head = max(crown - arch_rise(shape, wide), 1.2);
            m.el(Kind::Column, "arcade pier");
            for i in 0..bays + 1 {
                let u = l.l * i as f64 / bays as f64;
                let u = limit(u, t / 2.0, l.l - t / 2.0);
                // A little prouder than the wall over it, so that no two faces lie in one place.
                let half = t / 2.0 + 0.03;
                m.block(dress, &l, u - half, u + half, -half, half, k.level, k.level + head);
                // A moulded base and a cap, so the pier reads as built stone.
                m.block(dress, &l, u - t * 0.72, u + t * 0.72, -t * 0.72, t * 0.72, k.level, k.level + 0.3);
                m.block(dress, &l, u - t * 0.72, u + t * 0.72, -t * 0.72, t * 0.72, k.level + head - 0.3, k.level + head);
            }
            let feet: Vec<V2> = (0..bays + 1).map(|i| l.flat(limit(l.l * i as f64 / bays as f64, t / 2.0, l.l - t / 2.0), 0.0)).collect();
            underpin(m, p, ki, &feet, t / 2.0, hh, &mut posts);
            posts.extend(feet.iter().map(|f| (ki, *f)));
            // The arches between them, and the wall they carry.
            m.el(Kind::Vault, "arcade");
            let mut arches: Vec<Open> = Vec::new();
            for i in 0..bays {
                let (u0, u1) = (l.l * i as f64 / bays as f64 + t / 2.0, l.l * (i + 1) as f64 / bays as f64 - t / 2.0);
                if u1 - u0 < 0.6 {
                    continue;
                }
                arches.push(Open { u: (u0 + u1) / 2.0, w: u1 - u0, sill: 0.0, head: head + arch_rise(shape, u1 - u0), top: shape, fill: Fill::Void });
            }
            // One wall with all its arches. Drawn once for every arch, each
            // copy closed the openings of the others.
            if let Some(o) = arches.first() {
                m.wall(Kind::Beam, wall, a, b, k.level, min(o.head + 0.9, k.clear + DECK - 0.16), t, &arches);
            }
        }
    }

    // Roofs over the ranges.
    range_roofs(m, p, c, hh, rng);

    // Stairs.
    for f in p.flights.iter() {
        if f.sort == 0 {
            turret(m, p, f, hh);
        } else {
            newel(m, p, f);
        }
    }

    // What the rooms hold.
    if full {
        for under in [true, false] {
            for i in 0..n {
                let k = &p.cells[i];
                if under && !great(k) || k.name == TURRET {
                    continue;
                }
                m.storey = k.storey as i32;
                m.stand_on(k.level);
                fit_out(m, p, i, look, hh, under, &mut posts, &panes, rng);
            }
        }
    }
}

/// A barrel or groin vault under a ceiling.
fn vault(m: &mut Model, c: &[V2; 4], z: f64, rise: f64, mat: Mat) {
    let (a, b) = (c[0], c[1]);
    let (d, e) = (c[3], c[2]);
    let l = max(dist2(a, b), 1e-9);
    let n = if m.lod == 0 { 10 } else { 4 };
    let k = if m.lod == 0 { 8 } else { 3 };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let (p0, p1) = (p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)), p2(lerp(d.x, e.x, t), lerp(d.y, e.y, t)));
        let mut row = Vec::new();
        for j in 0..k + 1 {
            let s = j as f64 / k as f64;
            let q = p2(lerp(p0.x, p1.x, s), lerp(p0.y, p1.y, s));
            // A groin: the higher of the two barrels that cross here. It
            // springs from the corners and stands highest over the middle.
            let up = max(sin(s * PI), sin(t * PI));
            row.push(p3(q.x, q.y, z - rise * (1.0 - up)));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
    let _ = l;
}
/// How far the faces of the walls stand inside the lines of a great room.
const REVEAL: f64 = 0.48;

/// A slab from the walls of a room to a round opening in its middle.
fn ringed(m: &mut Model, mat: Mat, c: &[V2; 4], hole: f64, z0: f64, z1: f64) {
    let mid_ = quad_mid(c);
    let mut turns: Vec<f64> = (0..20).map(|j| TAU * j as f64 / 20.0).collect();
    turns.extend(c.iter().map(|q| angle(q.y - mid_.y, q.x - mid_.x).rem_euclid(TAU)));
    turns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let inner = |t: f64, z: f64| p3(mid_.x + hole * cos(t), mid_.y + hole * sin(t), z);
    let outer = |t: f64, z: f64| {
        let mut far = 1.0e9;
        for s in 0..4 {
            let (a, d) = (c[s], way(c[s], c[(s + 1) % 4]));
            let off = (mid_.y - a.y) * d.x - (mid_.x - a.x) * d.y;
            let toward = cos(t) * d.y - sin(t) * d.x;
            if toward > 1e-6 {
                far = min(far, off / toward);
            }
        }
        let far = max(far, hole);
        p3(mid_.x + far * cos(t), mid_.y + far * sin(t), z)
    };
    for j in 0..turns.len() {
        let (a, b) = (turns[j], if j + 1 < turns.len() { turns[j + 1] } else { turns[0] + TAU });
        if b - a < 1e-4 {
            continue;
        }
        m.quad(mat, inner(a, z1), outer(a, z1), outer(b, z1), inner(b, z1));
        m.quad(mat, inner(b, z0), outer(b, z0), outer(a, z0), inner(a, z0));
        m.quad(mat, inner(b, z0), inner(a, z0), inner(a, z1), inner(b, z1));
        m.quad(mat, outer(a, z0), outer(b, z0), outer(b, z1), outer(a, z1));
    }
}

/// Whether a room is dressed as one of the great rooms: tall, square and
/// large enough for piers, a vault and a long view.
fn great(k: &Cell) -> bool {
    let (l, w) = (dist2(k.c[0], k.c[1]), dist2(k.c[1], k.c[2]));
    let d = way(k.c[0], k.c[1]);
    let e = way(k.c[1], k.c[2]);
    k.tall && ["great hall", "throne room", "chapel"].contains(&k.name) && k.clear > 5.4
        && min(l, w) > 5.7 && max(l, w) > 6.6
        && mag(d.x * e.x + d.y * e.y) < 0.005 && mag(dist2(k.c[2], k.c[3]) - l) < 0.04 && mag(dist2(k.c[3], k.c[0]) - w) < 0.04
}

/// The look of the great rooms follows from the stone of the castle.
fn mood(pick: &Vec<usize>) -> grand::Mood {
    match pick[STONE] {
        2 | 6 | 7 => grand::Mood::White,
        4 | 8 => grand::Mood::Night,
        0 => grand::Mood::Mountain,
        _ => grand::Mood::Golden,
    }
}

/// The windows of a great room in one of its walls, measured along the wall.
fn great_windows(k: &Cell, l: f64, opens: &Vec<Open>) -> Vec<(f64, f64, f64, f64)> {
    let other = if mag(dist2(k.c[0], k.c[1]) - l) < 0.05 { dist2(k.c[1], k.c[2]) } else { dist2(k.c[0], k.c[1]) };
    grand::windows(l - 2.0 * REVEAL, other - 2.0 * REVEAL, k.clear - 0.05).into_iter()
        .map(|w| (w.0 + REVEAL, w.1, w.2, w.3))
        .filter(|w| !opens.iter().any(|o| mag(o.u - w.0) < (o.w + w.1) / 2.0 + 0.2)).collect()
}

/// The face of a room on its outer side. In a tower it is a wall of its own,
/// and every window stands at the end of an embrasure, a splayed recess with a
/// stone seat, as deep as the masonry there. In a range the curtain is that
/// wall, and the window is framed on its face, over a stone bench.
fn mural_face(m: &mut Model, p: &Plan, k: &Cell, a: V2, b: V2, wall: Mat, dress: Mat, grand: bool, opens: &Vec<Open>, panes: &mut Vec<(V2, f64, f64)>) -> f64 {
    let l = along(a, b);
    // Loops light the stores. Where people live in a range, the wall has
    // real windows, high over the ditch.
    let lived = k.light && k.zone != Zone::Pass;
    let fc = daylit(face_of(k.era, k.storey, 3, grand, !lived), k, l.l, 0.1);
    let mut glass = 0.0;
    // This face is the lining of the masonry behind it, and the two are
    // bonded: what bears is the wall itself, as thick as it stands there.
    let own = if k.part < 100 && k.part < p.towers.len() {
        let t = &p.towers[k.part];
        (if t.sides > 4 { t.r * cos(PI / t.sides as f64) } else { t.r }) - dist2(mid(a, b), t.at)
    } else {
        let q = mid(a, b);
        p.segs.iter().filter(|s| {
            let d = way(s.a, s.b);
            let (u, v) = ((q.x - s.a.x) * d.x + (q.y - s.a.y) * d.y, (q.y - s.a.y) * d.x - (q.x - s.a.x) * d.y);
            u > 0.0 && u < dist2(s.a, s.b) && mag(v) < s.t + 1.0
        }).map(|s| s.t).fold(0.3, max)
    };
    let own = limit(own, 0.3, 0.9);
    {
        let d = way(a, b);
        let e = p2(d.y * (own - 0.3) / 2.0, -d.x * (own - 0.3) / 2.0);
        m.line(0, p2(a.x + e.x, a.y + e.y), p2(b.x + e.x, b.y + e.y), own);
    }
    if great(k) {
        for (u, w, sill, head) in great_windows(k, l.l, opens) {
            m.line(1, l.flat(u - w / 2.0, 0.0), l.flat(u + w / 2.0, 0.0), 0.3);
            glass += w * (head - sill) * 0.9;
        }
        return glass;
    }
    // How much masonry lies between this face and the skin of the tower.
    let deep = if k.part < 100 && k.part < p.towers.len() {
        let t = &p.towers[k.part];
        let skin = if t.sides > 4 { t.r * cos(PI / t.sides as f64) } else { t.r };
        min(skin - dist2(mid(a, b), t.at) - 0.3, 2.4)
    } else {
        0.0
    };
    let recess = deep > 0.5;
    let wide = if recess { if fc.loop_ { 1.2 } else { fc.wide + 0.9 } } else { fc.wide + 0.3 };
    let top = min(fc.sill + fc.head, k.clear - 0.35);
    let mut at: Vec<f64> = Vec::new();
    if l.l > wide + 0.6 && top > fc.sill + 0.5 {
        let n = max(1.0, (l.l / max(fc.bay, wide + 0.6)).floor()) as usize;
        for i in 0..n {
            // Beside a door the window moves over, as far as its bay allows.
            let bay = l.l / n as f64;
            let free = |u: &f64| *u > wide / 2.0 + 0.2 && *u < l.l - wide / 2.0 - 0.2
                && !opens.iter().any(|o| mag(o.u - u) < o.w / 2.0 + wide / 2.0 + 0.3) && !at.iter().any(|q: &f64| mag(q - u) < wide + 0.3);
            if let Some(u) = [0.5, 0.3, 0.7, 0.18, 0.82].iter().map(|t| (i as f64 + t) * bay).find(free) {
                at.push(u);
            }
        }
    }
    // A recess goes down to the floor.
    panes.extend(at.iter().map(|u| (l.flat(*u, 0.0), wide, if recess { 0.0 } else { fc.sill })));
    if recess {
        let mut all: Vec<Open> = opens.clone();
        for u in at.iter() {
            all.push(void(*u, wide, 0.0, top, Top::Flat));
        }
        all.sort_by(|x, y| x.u.partial_cmp(&y.u).unwrap_or(std::cmp::Ordering::Equal));
        let veil = m.veil;
        m.veil = true;
        m.wall(Kind::Partition, wall, a, b, k.level, k.clear + DECK, 0.3, &all);
        m.veil = veil;
    } else {
        // The masonry this room leans on may end lower than its ceiling, and
        // the wall goes on up by itself from there.
        let mut all: Vec<Open> = opens.clone();
        for u in at.iter() {
            all.push(void(*u, if fc.loop_ { 0.14 } else { fc.wide }, fc.sill, top, Top::Flat));
        }
        all.sort_by(|x, y| x.u.partial_cmp(&y.u).unwrap_or(std::cmp::Ordering::Equal));
        let d = way(a, b);
        let out = p2(d.y, -d.x);
        let from = m.plan.len();
        m.wall(Kind::Partition, wall, step(a, out, 0.15), step(b, out, 0.15), k.level, k.clear + DECK, 0.3, &all);
        // The plan has this wall already, with the masonry that bears.
        m.plan.truncate(from);
    }
    for u in at.iter() {
        let u = *u;
        let (z0, z1) = (k.level, k.level + top);
        let w = fc.wide / 2.0;
        m.el(Kind::Window, if fc.loop_ { "arrow loop" } else { "window" });
        // Where the light comes in: at the far end of the recess, or on the
        // face of the curtain.
        let v = if recess { deep } else { -0.05 };
        if fc.loop_ {
            m.block(Mat::Glass, &l, u - 0.07, u + 0.07, v - 0.03, v, z0 + fc.sill, z1);
        } else {
            m.block(Mat::Glass, &l, u - w, u + w, v - 0.03, v, z0 + fc.sill, z1);
            for s in 1..fc.lights as usize + 1 {
                if s as u8 == fc.lights {
                    break;
                }
                let x = lerp(u - w, u + w, s as f64 / fc.lights as f64);
                let sash = m.sash;
                m.block(sash, &l, x - 0.05, x + 0.05, v - 0.09, v, z0 + fc.sill, z1);
            }
        }
        if recess {
            let g = if fc.loop_ { 0.07 } else { w };
            let h = wide / 2.0;
            // The splayed cheeks, the wall under the light, and the lintel.
            m.el(Kind::Ornament, "embrasure");
            for side in [-1.0, 1.0] {
                let mut cheek = vec![l.flat(u + side * h, 0.0), l.flat(u + side * g, deep), l.flat(u + side * (h + 0.05), deep)];
                if ring_area(&cheek) < 0.0 {
                    cheek.reverse();
                }
                m.prism(wall, &cheek, z0, z1);
            }
            m.block(wall, &l, u - g, u + g, deep - 0.12, deep, z0, z0 + fc.sill);
            m.block(dress, &l, u - h, u + h, 0.0, deep, z1, z1 + 0.25);
            m.el(Kind::Furniture, "window seat");
            m.block(dress, &l, u - g, u + g, 0.12, deep - 0.12, z0, z0 + 0.46);
        } else {
            m.el(Kind::Ornament, "window frame");
            for side in [-1.0, 1.0] {
                m.block(dress, &l, u + side * (w + 0.075) - 0.075, u + side * (w + 0.075) + 0.075, -0.14, 0.0, z0 + fc.sill, z1);
            }
            m.block(dress, &l, u - w - 0.2, u + w + 0.2, -0.16, 0.0, z1, z1 + 0.18);
            m.block(dress, &l, u - w - 0.2, u + w + 0.2, -0.2, 0.0, z0 + fc.sill - 0.12, z0 + fc.sill);
            if !fc.loop_ {
                m.el(Kind::Furniture, "window seat");
                m.block(dress, &l, u - w, u + w, -0.42, 0.0, z0, z0 + 0.46);
            }
        }
        m.line(1, l.flat(u - w, 0.0), l.flat(u + w, 0.0), 0.3);
        glass += if fc.loop_ { 0.14 } else { fc.wide } * (top - fc.sill);
    }
    glass
}

/// The face of a room towards the ward: a built wall with windows and doors.
fn inner_face(m: &mut Model, p: &Plan, k: &Cell, a: V2, b: V2, wall: Mat, dress: Mat, grand: bool, opens: &Vec<Open>, full: bool, panes: &mut Vec<(V2, f64, f64)>) -> f64 {
    let l = along(a, b);
    let fc = daylit(face_of(k.era, k.storey, 3, grand, false), k, dist2(a, b), 0.1);
    let mut all: Vec<Open> = opens.clone();
    let mut glass = 0.0;
    if great(k) {
        for (u, w, sill, head) in great_windows(k, l.l, opens) {
            let top = if grand::skin(mood(&p.pick)).round() { Top::Round } else { Top::Pointed };
            all.push(Open { u, w, sill, head, top, fill: Fill::Window(3, 5) });
            glass += w * (head - sill) * 0.9;
        }
    } else if l.l > fc.wide + 0.9 && k.light {
        let n = max(1.0, (l.l / fc.bay).floor()) as usize;
        for i in 0..n {
            let bay = l.l / n as f64;
            let free = |u: &f64| *u > fc.wide / 2.0 + 0.4 && *u < l.l - fc.wide / 2.0 - 0.4
                && !all.iter().any(|o| mag(o.u - u) < o.w / 2.0 + fc.wide / 2.0 + 0.4);
            let u = match [0.5, 0.3, 0.7, 0.18, 0.82].iter().map(|t| (i as f64 + t) * bay).find(free) {
                Some(u) => u,
                None => continue,
            };
            let head = min(k.clear - 0.45, fc.head);
            all.push(Open { u, w: fc.wide, sill: fc.sill, head: fc.sill + head, top: fc.top, fill: Fill::Window(fc.lights, if head > 2.4 { 3 } else { 2 }) });
            glass += fc.wide * head;
        }
    }
    all.sort_by(|x, y| x.u.partial_cmp(&y.u).unwrap_or(std::cmp::Ordering::Equal));
    panes.extend(all.iter().filter(|o| o.fill != Fill::Door && o.fill != Fill::Void).map(|o| (l.flat(o.u, 0.0), o.w, o.sill)));
    let t = if k.tall { 0.95 } else { 0.72 };
    if full {
        m.wall(Kind::Wall, wall, a, b, k.level, k.clear + 0.4, t, &all);
    } else {
        m.block(wall, &l, 0.0, l.l, -t / 2.0, t / 2.0, k.level, k.level + k.clear + 0.4);
        m.line(0, a, b, t);
    }
    // A string course between the storeys, and a label over each window.
    if full && k.era != 5 {
        m.el(Kind::Ornament, "string course");
        m.block(dress, &l, 0.0, l.l, -t / 2.0 - 0.12, t / 2.0 + 0.12, k.level + k.clear + 0.1, k.level + k.clear + 0.28);
        for o in all.iter() {
            if o.fill == Fill::Door || o.fill == Fill::Void {
                continue;
            }
            m.el(Kind::Ornament, "label mould");
            m.archivolt(dress, a, b, k.level, o, t / 2.0, t / 2.0 + 0.14, 0.2);
        }
    }
    let _ = p;
    glass
}

/// Roofs over every range, following the run of its rooms.
fn range_roofs(m: &mut Model, p: &Plan, c: &Coat, hh: f64, rng: &mut Rng) {
    let mut parts: Vec<usize> = Vec::new();
    for k in p.cells.iter() {
        if k.part >= 100 && !parts.contains(&k.part) {
            parts.push(k.part);
        }
    }
    for part in parts.iter() {
        // The topmost rooms of the part, grouped by the side they stand on.
        let mut done: Vec<usize> = Vec::new();
        for i in 0..p.cells.len() {
            let k = &p.cells[i];
            if k.part != *part || done.contains(&i) {
                continue;
            }
            // Is there a room above this one?
            let over = p.cells.iter().any(|o| o.part == *part && o.level > k.level + hh * 0.5 && clash(&o.c, &k.c, -0.4));
            if over {
                continue;
            }
            done.push(i);
            let z = k.level + k.clear + 0.4;
            let era = k.era;
            // Over a deep range the roof is laid flatter, so that a couple of
            // rafters still reaches across.
            let over_deep = 2.0 * OAK / max(dist2(k.c[0], k.c[3]) * 1.002, 0.1);
            let pitch = min(pitch_of(era, p.pick[CROWN]), root(max(over_deep * over_deep - 1.0, 0.04)));
            let (_, roofm, dress) = stone_of(era, &p.pick);
            m.check("castle.roof.span", dist2(k.c[0], k.c[3]), roof_span(pitch), true);
            m.check("castle.roof.pitch", pitch, 1.73, true);
            // The ridge runs along the wall, over the middle of the depth.
            let (a, b) = (k.c[0], k.c[1]);
            let (d, e) = (k.c[3], k.c[2]);
            m.storey = k.storey as i32;
            m.el(Kind::Roof, "range roof");
            let over_ = 0.55;
            let dir = way(a, b);
            let a2 = step(a, dir, -over_);
            let b2 = step(b, dir, over_);
            let d2 = step(d, dir, -over_);
            let e2 = step(e, dir, over_);
            let n = if m.lod == 0 { 7 } else { 2 };
            let mut g: Vec<Vec<V3>> = Vec::new();
            let deep = dist2(mid(a, d), mid(b, e));
            let _ = deep;
            for j in 0..n + 1 {
                let s = j as f64 / n as f64;
                let p0 = p2(lerp(a2.x, d2.x, s), lerp(a2.y, d2.y, s));
                let p1 = p2(lerp(b2.x, e2.x, s), lerp(b2.y, e2.y, s));
                let w = dist2(mid(a2, d2), mid(b2, e2));
                let _ = w;
                let across = dist2(a2, d2);
                let up = z + pitch * across * 0.5 * (1.0 - mag(2.0 * s - 1.0));
                g.push(vec![p3(p0.x, p0.y, up), p3(p1.x, p1.y, up)]);
            }
            m.grid(roofm, &g, false, 0);
            // The gable walls at each end, and the eaves.
            let top = z + pitch * dist2(a2, d2) * 0.5;
            let (wallm, _, _) = stone_of(era, &p.pick);
            m.el(Kind::Wall, "gable");
            for (q0, q1, x) in [(a, d, 0.0), (b, e, 1.0)] {
                let gl = along(q0, q1);
                let steps = if p.pick[CROWN] == 6 { 6 } else { 1 };
                for s in 0..steps {
                    let t0 = s as f64 / steps as f64;
                    let t1 = (s + 1) as f64 / steps as f64;
                    let zz = lerp(z, top, t1);
                    let (u0, u1) = (gl.l * t0 * 0.5, gl.l * (1.0 - t0 * 0.5));
                    let _ = x;
                    masonry(m, p, wallm, &gl, (u0, u1), (-0.28, 0.28), (lerp(z, top, t0), zz));
                }
                if steps == 1 && !hollowed(p, gl.flat(gl.l / 2.0, 0.0), z, top) {
                    // A plain triangle gable.
                    let mid_ = gl.flat(gl.l / 2.0, 0.0);
                    m.tri(wallm, p3(q0.x, q0.y, z), p3(q1.x, q1.y, z), p3(mid_.x, mid_.y, top));
                }
            }
            m.el(Kind::Beam, "eaves");
            for (q0, q1) in [(a2, b2), (d2, e2)] {
                let el = along(q0, q1);
                m.block(dress, &el, 0.0, el.l, -0.18, 0.18, z - 0.26, z + 0.06);
            }
            // Dormers and chimneys, where the period has them.
            if m.lod == 0 && (era >= 4 || p.pick[CROWN] == 4) {
                let dl = along(mid(a, d), mid(b, e));
                let many = max(1.0, (dl.l / 4.6).floor()) as usize;
                for i in 0..many {
                    let u = (i as f64 + 0.5) * dl.l / many as f64;
                    let q = dl.flat(u, 0.0);
                    let across = dist2(a2, d2);
                    let w = 1.3;
                    let seat = p2(lerp(q.x, mid(a2, b2).x, 0.52), lerp(q.y, mid(a2, b2).y, 0.52));
                    let dd = along(step(seat, dir, -w / 2.0), step(seat, dir, w / 2.0));
                    let zz = z + pitch * across * 0.5 * 0.42;
                    m.el(Kind::Window, "dormer");
                    m.block(dress, &dd, 0.0, dd.l, -0.4, 0.4, zz - 0.4, zz + 2.1);
                    m.block(Mat::Glass, &dd, 0.22, dd.l - 0.22, 0.38, 0.44, zz + 0.2, zz + 1.8);
                    m.el(Kind::Roof, "dormer roof");
                    let apex = dd.flat(dd.l / 2.0, -0.1);
                    m.tri(roofm, dd.at(0.0, 0.44, zz + 2.1), dd.at(dd.l, 0.44, zz + 2.1), p3(apex.x, apex.y, zz + 3.0));
                }
            }
            if m.lod == 0 && era != 5 {
                m.el(Kind::Ornament, "chimney");
                let q = mid(mid(a, d), mid(b, e));
                let stack = rng.range(2.1, 3.6);
                m.cube(Mat::Brick, q.x - 0.62, q.y - 0.62, z, q.x + 0.62, q.y + 0.62, top + stack);
                m.cube(c.dress, q.x - 0.78, q.y - 0.78, top + stack, q.x + 0.78, q.y + 0.78, top + stack + 0.3);
                for (ox, oy) in [(-0.3, 0.0), (0.3, 0.0)] {
                    m.lathe(Mat::ClayTile, q.x + ox, q.y + oy, &[(0.2, top + stack + 0.3), (0.2, top + stack + 0.95), (0.14, top + stack + 1.0)], 10, 0.0, TAU, 2);
                }
            }
            // A timber roof shows inside a hall that is open to it.
            // Where a vault closes the room, the roof timbers stay out of sight.
            if k.tall && m.lod == 0 && !great(k) {
                m.el(Kind::Beam, "hammer beam roof");
                let dl = along(mid(a, d), mid(b, e));
                let bays = max(2.0, (dl.l / 3.4).floor()) as usize;
                let across = dist2(a2, d2);
                for i in 0..bays + 1 {
                    let u = dl.l * i as f64 / bays as f64;
                    let q0 = p2(lerp(a.x, b.x, u / max(dl.l, 1e-9)), lerp(a.y, b.y, u / max(dl.l, 1e-9)));
                    let q1 = p2(lerp(d.x, e.x, u / max(dl.l, 1e-9)), lerp(d.y, e.y, u / max(dl.l, 1e-9)));
                    let tl = along(q0, q1);
                    let apex = tl.flat(tl.l / 2.0, 0.0);
                    let zt = z + pitch * across * 0.5;
                    // The hammer beams, the posts on them and the principals.
                    m.block(Mat::DarkTimber, &tl, 0.0, 1.5, -0.14, 0.14, z - 1.5, z - 1.22);
                    m.block(Mat::DarkTimber, &tl, tl.l - 1.5, tl.l, -0.14, 0.14, z - 1.5, z - 1.22);
                    m.bar(Mat::DarkTimber, p3(q0.x, q0.y, z - 1.5), p3(apex.x, apex.y, zt - 0.3), 0.2, 0.3);
                    m.bar(Mat::DarkTimber, p3(q1.x, q1.y, z - 1.5), p3(apex.x, apex.y, zt - 0.3), 0.2, 0.3);
                    let hp = tl.flat(1.4, 0.0);
                    let hq = tl.flat(tl.l - 1.4, 0.0);
                    m.bar(Mat::DarkTimber, p3(hp.x, hp.y, z - 1.4), p3(hp.x, hp.y, z + 1.4), 0.18, 0.18);
                    m.bar(Mat::DarkTimber, p3(hq.x, hq.y, z - 1.4), p3(hq.x, hq.y, z + 1.4), 0.18, 0.18);
                }
            }
        }
    }
}

/// How far a stair in the shaft of a tower turns with every step.
const NEWEL: f64 = 0.42;
/// From the ends of the treads of a turret to the middle of its shell.
const SHELL: f64 = 0.45;
/// Half the opening of a turret towards the wall it stands against.
const SLOT: f64 = 0.68;

/// A place where a turret stair pauses: how high, and from where to where it
/// reaches, in turns of the stair counted clockwise from the wall that the
/// turret stands against. Some have a door to the ward.
struct Stop {
    z: f64,
    from: f64,
    to: f64,
    door: Option<f64>,
}

/// The landings of a turret, from its foot up. It turns once round from one
/// storey to the next, so that each landing lies at the door of the room it
/// serves, and a whole storey is left over every tread.
fn turret_stops(f: &Flight, wards: &Vec<Ward>, hh: f64) -> Vec<Stop> {
    let half = 0.45;
    let mut out: Vec<Stop> = Vec::new();
    let mut k = 0;
    while f.from + k as f64 * hh <= f.to + 0.4 {
        let turn = TAU * k as f64;
        out.push(Stop { z: f.from + k as f64 * hh, from: turn - half, to: turn + half, door: None });
        k += 1;
    }
    let Some(z) = turret_door(wards, f) else { return out };
    if let Some(s) = out.iter_mut().find(|s| mag(s.z - z) < 0.6) {
        // The ward lies at a landing: it reaches on, to a door beside it.
        let door = s.from + half + 1.6;
        s.to = door + 0.35;
        s.door = Some(door);
    } else if z < f.from {
        out.insert(0, Stop { z, from: -2.25, to: -1.55, door: Some(-1.9) });
    } else {
        // It lies between two: the door is where the stair passes it.
        let i = out.iter().filter(|s| s.z < z).count();
        if i == 0 {
            return out;
        }
        let t = (z - out[i - 1].z) / hh;
        let door = TAU * (i - 1) as f64 + limit(half + t * (TAU - 2.0 * half), 1.3, TAU - 1.3);
        out.insert(i, Stop { z, from: door - 0.35, to: door + 0.35, door: Some(door) });
    }
    out
}

/// A stair turret: a round shell with a roof of its own, open to the wall it
/// stands against, and in it a stair that climbs clockwise round a newel from
/// landing to landing.
fn turret(m: &mut Model, p: &Plan, f: &Flight, hh: f64) {
    let (wall, roof_m, dress) = stone_of(f.era, &p.pick);
    m.storey = 0;
    let r = f.r;
    let stops = turret_stops(f, &p.wards, hh);
    let (foot, top) = (stops[0].z, stops[stops.len() - 1].z);
    let head = max(f.to, top) + 2.2;
    let seg = if m.lod == 0 { 18 } else { 8 };
    let back = angle(-f.face.y, -f.face.x);
    let low = min(f.from, foot) - 2.2;
    let out = stops.iter().find_map(|s| s.door.map(|d| (s.z, d)));
    m.el(Kind::Wall, "stair turret");
    let shell = |z: f64| r + 0.52 - 0.07 * limit((z - low) / (head - low), 0.0, 1.0);
    // Clockwise from `t0` to `t1`, between two heights.
    let part = |m: &mut Model, t0: f64, t1: f64, z0: f64, z1: f64| {
        let n = max(2.0, ceil((t1 - t0) / TAU * seg as f64)) as usize;
        let mut line = vec![(shell(z0), z0), (shell(z1), z1)];
        if z1 > head - 0.01 {
            line.push((r + 0.55, head + 0.6));
            line.push((0.0, head + 0.6));
        }
        m.lathe(wall, f.at.x, f.at.y, &line, n, back - t1, back - t0, 2);
    };
    match out {
        Some((z, t)) => {
            let t = t.rem_euclid(TAU);
            let half = 0.7 / (r + SHELL);
            part(m, SLOT, t - half, low, head);
            part(m, t + half, TAU - SLOT, low, head);
            part(m, t - half, t + half, low, z);
            part(m, t - half, t + half, z + 2.45, head);
            m.el(Kind::Door, "turret door");
            let q = p2(f.at.x + (r + SHELL) * cos(back - t), f.at.y + (r + SHELL) * sin(back - t));
            let e = left(way(f.at, q));
            let line = along(step(q, e, -0.72), step(q, e, 0.72));
            m.block(dress, &line, 0.0, 0.22, -0.2, 0.2, z, z + 2.45);
            m.block(dress, &line, 1.22, 1.44, -0.2, 0.2, z, z + 2.45);
            m.block(dress, &line, 0.22, 1.22, -0.2, 0.2, z + 2.2, z + 2.45);
            m.block(Mat::DarkTimber, &line, 0.22, 1.22, -0.05, 0.03, z + 0.02, z + 2.2);
        }
        None => part(m, SLOT, TAU - SLOT, low, head),
    }
    m.el(Kind::Roof, "turret roof");
    m.lathe(roof_m, f.at.x, f.at.y, &[(r + 0.7, head + 0.6), (0.0, head + 0.6 + r * 2.0)], seg, 0.0, TAU, 2);
    // A loop lights each turn of the stair, where there is no door.
    if m.lod == 0 {
        m.el(Kind::Window, "stair loop");
        let mut z = f.from + 1.4;
        let mut t: f64 = 2.2;
        while z < f.to {
            let clash = out.map_or(false, |o| z < o.0 + 2.6 && z + 0.9 > o.0 && cos(t - o.1) > 0.7);
            if !clash {
                let q = p2(f.at.x + (r + SHELL) * cos(back - t), f.at.y + (r + SHELL) * sin(back - t));
                let e = left(way(f.at, q));
                let line = along(step(q, e, -0.25), step(q, e, 0.25));
                m.block(Mat::Section, &line, 0.17, 0.33, -0.1, 0.12, z, z + 0.9);
            }
            z += 2.2;
            t = if t > 3.0 { 2.2 } else { 4.1 };
        }
    }
    m.line(3, f.at, p2(f.at.x + r, f.at.y), 0.0);
    m.el(Kind::Slab, "stair landing");
    for (i, s) in stops.iter().enumerate() {
        // The foot is a whole floor, and every other one leaves the well open.
        let (a, b, n) = if i == 0 { (0.0, TAU, 18) } else { (back - s.to, back - s.from, max(3.0, ceil((s.to - s.from) * 3.0)) as usize) };
        m.tube(dress, f.at.x, f.at.y, 0.19, r + 0.42, s.z - 0.16, s.z, n, a, b);
    }
    // The treads and the newel are one part from foot to head.
    if stops.len() < 2 {
        return;
    }
    m.el(Kind::Stair, "newel stair");
    m.lathe(dress, f.at.x, f.at.y, &[(0.0, foot - 0.16), (0.22, foot - 0.16), (0.22, top - 0.02), (0.0, top - 0.02)], 10, 0.0, TAU, 2);
    if m.lod > 0 {
        m.lathe(dress, f.at.x, f.at.y, &[(r, foot), (r, top)], 8, 0.0, TAU, 2);
        return;
    }
    for w in stops.windows(2) {
        let (lo, up) = (&w[0], &w[1]);
        let (steps, rise) = rules::risers(up.z - lo.z, 0.215);
        let each = (up.from - lo.to) / steps as f64;
        for i in 0..steps {
            let a = back - (lo.to + i as f64 * each);
            let z = lo.z + (i + 1) as f64 * rise;
            // Each tread runs a little under the next one, as real ones do.
            let wide = if i + 1 < steps { each + 0.1 } else { each };
            let mut ring: Vec<V2> = (0..5).map(|k| a - wide * k as f64 / 4.0).map(|b| p2(f.at.x + r * cos(b), f.at.y + r * sin(b))).collect();
            ring.push(p2(f.at.x + 0.16 * cos(a - wide), f.at.y + 0.16 * sin(a - wide)));
            ring.push(p2(f.at.x + 0.16 * cos(a), f.at.y + 0.16 * sin(a)));
            ring.reverse();
            m.prism(dress, &ring, z - rise * 1.45, z);
        }
    }
}

/// A newel stair in the shaft of a tower. It climbs clockwise.
fn newel(m: &mut Model, p: &Plan, f: &Flight) {
    if f.to - f.from < 1.2 {
        return;
    }
    let (_, _, dress) = stone_of(f.era, &p.pick);
    m.storey = 0;
    let r = f.r;
    let (steps, rise) = rules::risers(f.to - f.from, 0.215);
    m.line(3, f.at, p2(f.at.x + r, f.at.y), 0.0);
    // The landings the flight starts from and ends on. The upper one is only
    // as long as leaves a man's height over the treads under it.
    m.el(Kind::Slab, "stair landing");
    m.tube(dress, f.at.x, f.at.y, 0.19, r + 0.42, f.from - 0.16, f.from, 18, 0.0, TAU);
    let last = -(steps as f64) * NEWEL;
    m.tube(dress, f.at.x, f.at.y, 0.19, r + 0.42, f.to - 0.16, f.to, 5, last - 1.1, last);
    m.el(Kind::Stair, "newel stair");
    // The treads are cut into the newel and overlap one another, as the
    // stones of a real newel stair do. They are drawn in one element with
    // the newel itself, so that the flight is one part from foot to head and
    // not a pile of loose steps. The newel stops at the head of the flight.
    m.lathe(dress, f.at.x, f.at.y, &[(0.0, f.from - 0.16), (0.22, f.from - 0.16), (0.22, f.to - 0.02), (0.0, f.to - 0.02)], 10, 0.0, TAU, 2);
    if m.lod == 0 {
        for i in 0..steps {
            let a = -(i as f64) * NEWEL;
            let z = f.from + (i + 1) as f64 * rise;
            let mut ring: Vec<V2> = Vec::new();
            for k in 0..5 {
                let b = a - (NEWEL + 0.1) * k as f64 / 4.0;
                ring.push(p2(f.at.x + r * cos(b), f.at.y + r * sin(b)));
            }
            ring.push(p2(f.at.x + 0.16 * cos(a - NEWEL - 0.1), f.at.y + 0.16 * sin(a - NEWEL - 0.1)));
            ring.push(p2(f.at.x + 0.16 * cos(a), f.at.y + 0.16 * sin(a)));
            ring.reverse();
            m.prism(dress, &ring, z - rise * 1.45, z);
        }
    } else {
        m.lathe(dress, f.at.x, f.at.y, &[(r, f.from), (r, f.to)], 8, 0.0, TAU, 2);
    }
}

/// Where the rows of arches of a wide room stand, as shares of its depth.
fn arcade_rows(k: &Cell) -> Vec<f64> {
    if k.aisle < 0.01 || great(k) {
        return Vec::new();
    }
    let (long, depth) = (dist2(k.c[0], k.c[1]), dist2(k.c[0], k.c[3]));
    if depth * max(k.aisle, 1.0 - k.aisle) > JOIST && long > JOIST {
        let n = ceil(depth / JOIST);
        (1..n as usize).map(|i| i as f64 / n).collect()
    } else {
        vec![k.aisle]
    }
}

/// The largest upright rectangle, in the axes of its first side, that fits
/// a room.
fn square(c: &[V2; 4]) -> Option<[f64; 4]> {
    let l = max(dist2(c[0], c[1]), 1e-9);
    let d = p2((c[1].x - c[0].x) / l, (c[1].y - c[0].y) / l);
    let to = |p: V2| p2((p.x - c[0].x) * d.x + (p.y - c[0].y) * d.y, (p.y - c[0].y) * d.x - (p.x - c[0].x) * d.y);
    let q = [to(c[0]), to(c[1]), to(c[2]), to(c[3])];
    let mut best: Option<[f64; 4]> = None;
    let mut most = 0.0;
    let high = max(q[2].y, q[3].y);
    for k in 0..12 {
        let y = high * (1.0 - k as f64 * 0.06);
        for j in 0..5 {
            let y0 = high * j as f64 * 0.06;
            if y - y0 < 0.5 {
                continue;
            }
            let (mut lo, mut hi) = (-1.0e9, 1.0e9);
            for h in [y0 + 1e-6, y - 1e-6] {
                let (mut a, mut b) = (1.0e9, -1.0e9);
                for i in 0..4 {
                    let (p, r) = (q[i], q[(i + 1) % 4]);
                    if (p.y - h) * (r.y - h) <= 0.0 && mag(r.y - p.y) > 1e-9 {
                        let x = p.x + (r.x - p.x) * (h - p.y) / (r.y - p.y);
                        a = min(a, x);
                        b = max(b, x);
                    }
                }
                lo = max(lo, a);
                hi = min(hi, b);
            }
            if hi > lo && hi - lo < 1.0e8 && (hi - lo) * (y - y0) > most + 1e-6 {
                most = (hi - lo) * (y - y0);
                best = Some([lo, y0, hi, y]);
            }
        }
    }
    best
}

/// Piers need piers under them. Every room below that a pier comes down in
/// carries it on, but never in front of a door: there the fault stays open
/// for the structure to report.
fn underpin(m: &mut Model, p: &Plan, i: usize, feet: &[V2], half: f64, hh: f64, posts: &mut Vec<(usize, V2)>) {
    let was = m.storey;
    let k = &p.cells[i];
    for (j, c) in p.cells.iter().enumerate() {
        if j == i || c.level > k.level - 1.0 || c.name == TURRET {
            continue;
        }
        let (_, _, dress) = stone_of(c.era, &p.pick);
        let d = way(c.c[0], c.c[1]);
        for f in feet {
            if in_quad(&c.c, *f) < 0.25 || p.links.iter().any(|g| (g.a == j || g.b == j) && dist2(g.at, *f) < g.w / 2.0 + half + 0.2) {
                continue;
            }
            m.storey = c.storey as i32;
            m.stand_on(c.level);
            m.el(Kind::Column, "undercroft pier");
            posts.push((j, *f));
            let l = along(step(*f, d, -half), step(*f, d, half));
            let top = c.level + c.clear;
            m.block(dress, &l, 0.0, half * 2.0, -half, half, c.level, top);
            m.block(dress, &l, -0.08, half * 2.0 + 0.08, -half - 0.08, half + 0.08, c.level, c.level + 0.25);
            m.block(dress, &l, -0.1, half * 2.0 + 0.1, -half - 0.1, half + 0.1, top - 0.3, top);
        }
    }
    // Where no room lies below, the pier has a foundation of its own that
    // goes down through the fill, one storey at a time.
    let (_, _, dress) = stone_of(k.era, &p.pick);
    let d = way(k.c[0], k.c[1]);
    for s in 0..k.storey {
        let z = k.level - (k.storey - s) as f64 * hh;
        for f in feet {
            let roomed = p.cells.iter().enumerate().any(|(j, c)| j != i && c.level < z + hh - 0.6 && c.level + c.clear > z + 0.6 && in_quad(&c.c, *f) > -0.3);
            if roomed {
                continue;
            }
            m.storey = s as i32;
            m.stand_on(z);
            m.el(Kind::Column, "pier foundation");
            let l = along(step(*f, d, -half), step(*f, d, half));
            // Wider than the pier it carries, for it stands on earth.
            let e = half * 1.1;
            m.block(dress, &l, -e, half * 2.0 + e, -half - e, half + e, z, z + hh);
        }
    }
    m.storey = was;
    m.stand_on(k.level);
}

/// Furnishes one room. With `under` it only takes the piers of a great room
/// down through the rooms below, which has to be done before those are
/// furnished, and notes in `posts` where they stand.
fn fit_out(m: &mut Model, p: &Plan, i: usize, look: Look, hh: f64, under: bool, posts: &mut Vec<(usize, V2)>, panes: &Vec<(usize, V2, f64, f64)>, rng: &mut Rng) {
    let k = &p.cells[i];
    let r = match square(&k.c) {
        Some(r) => r,
        None => return,
    };
    if r[2] - r[0] < 1.1 || r[3] - r[1] < 1.1 {
        return;
    }
    let keep = m.frame;
    // Where the faces of the walls are, after the calculation made some of
    // them thicker: what hangs on a wall must not end up inside it.
    let mut faces = [REVEAL; 4];
    for (s, f) in faces.iter_mut().enumerate() {
        *f = max(REVEAL, m.stoutest(k.c[s], k.c[(s + 1) % 4], 0.95) / 2.0 + 0.01);
    }
    let a = k.c[0];
    let l = max(dist2(k.c[0], k.c[1]), 1e-9);
    let dir = p2((k.c[1].x - a.x) / l, (k.c[1].y - a.y) / l);
    m.frame = Frame { x: a.x, y: a.y, z: 0.0, c: dir.x, s: dir.y };
    let to = |q: V2| p2((q.x - a.x) * dir.x + (q.y - a.y) * dir.y, (q.y - a.y) * dir.x - (q.x - a.x) * dir.y);
    let mut ways: Vec<(bool, f64, f64, f64)> = Vec::new();
    for g in p.links.iter() {
        if g.up || g.a != i && g.b != i {
            continue;
        }
        let q = to(g.at);
        let far = [mag(q.y - r[1]), mag(q.x - r[2]), mag(q.y - r[3]), mag(q.x - r[0])];
        let mut s = 0;
        for j in 1..4 {
            if far[j] < far[s] {
                s = j;
            }
        }
        ways.push(match s {
            0 => (false, r[1], q.x, g.w),
            1 => (true, r[2], q.y, g.w),
            2 => (false, r[3], q.x, g.w),
            _ => (true, r[0], q.y, g.w),
        });
    }
    let mut worst: f64 = 0.0;
    for j in 0..4 {
        let q = to(k.c[j]);
        let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])][j];
        worst = max(worst, dist2(q, c));
    }
    let tall = great(k);
    // A hall may stand a little askew and is dressed that much further in.
    let hall = !tall && (k.name == "great hall" || k.name == "long gallery");
    if tall || worst < if hall { 0.16 } else { 0.08 } && !k.shaft && (!k.tall || k.name == "great hall" || k.name == "long gallery") && k.era < 5 && look != Look::Modern {
        // The piers and windows of a tall room keep to the lines of its plan.
        let e = if tall { [REVEAL; 4] } else if worst > 0.08 { faces.map(|f| f + worst) } else { faces };
        let mut air = [false; 4];
        for (s, a) in air.iter_mut().enumerate() {
            *a = across(&p.cells, i, s, hh) == NONE;
        }
        let mut doors: Vec<(V2, f64)> = ways.iter().map(|w| (if w.0 { p2(w.1, w.2) } else { p2(w.2, w.1) }, w.3)).collect();
        for f in p.flights.iter() {
            let q = to(f.mouth);
            if f.sort == 0 && f.from < k.level + k.clear && f.to + 2.0 > k.level
                && q.x > r[0] - 0.8 && q.x < r[2] + 0.8 && q.y > r[1] - 0.8 && q.y < r[3] + 0.8
            {
                doors.push((q, f.r * 1.6));
            }
        }
        // The room fills the middle of its lines, whatever stands in it.
        let g = grand::Great {
            name: k.name, r: [r[0] + e[3], r[1] + if k.mural { 0.02 } else { e[0] }, r[2] - e[1], r[3] - e[2]],
            z: k.level, h: k.clear - 0.05, doors, air, skin: grand::skin(mood(&p.pick)),
            posts: posts.iter().filter(|q| q.0 == i).map(|q| to(q.1)).collect(),
            panes: panes.iter().filter(|q| q.0 == i).map(|q| (to(q.1), q.2, q.3)).collect(),
        };
        if under {
            if tall {
                let (feet, half) = grand::feet(&g);
                let up = p2(-dir.y, dir.x);
                let feet: Vec<V2> = feet.iter().map(|f| step(step(a, dir, f.x), up, f.y)).collect();
                m.frame = keep;
                underpin(m, p, i, &feet, half * 1.25, hh, posts);
            }
            m.frame = keep;
            return;
        }
        let rows = arcade_rows(k);
        let done = if tall {
            grand::dress(m, &g, rng)
        } else if rows.is_empty() {
            grand::state(m, &g, rng)
        } else {
            // Rows of arches part the room into aisles. The widest is the
            // room that was asked for, and the others are walks beside it. An
            // open side counts as one long door: nothing stands against it.
            let depth = dist2(k.c[0], k.c[3]);
            let mut lines = vec![g.r[1] - 0.3];
            lines.extend(rows.iter().map(|t| t * depth));
            lines.push(g.r[3] + 0.3);
            let aisles: Vec<(f64, f64)> = lines.windows(2).map(|w| (w[0] + 0.3, w[1] - 0.3)).collect();
            let mut main = 0;
            for (j, q) in aisles.iter().enumerate() {
                if q.1 - q.0 > aisles[main].1 - aisles[main].0 + 0.05 {
                    main = j;
                }
            }
            let mut dressed = false;
            for (j, (y0, y1)) in aisles.iter().cloned().enumerate() {
                let near = |y: f64| y > y0 - 1.0 && y < y1 + 1.0;
                let mut doors: Vec<(V2, f64)> = g.doors.iter().filter(|d| near(d.0.y)).cloned().collect();
                let mut air = g.air;
                let (first, last) = (j == 0, j + 1 == aisles.len());
                for (open, side, y) in [(!first, 0, y0), (!last, 2, y1)] {
                    if open {
                        air[side] = false;
                        doors.push((p2((g.r[0] + g.r[2]) / 2.0, y), g.r[2] - g.r[0]));
                    }
                }
                let mut part = grand::Great {
                    name: match k.name {
                        _ if j == main => k.name,
                        "great hall" | "library" | "study" => k.name,
                        // Beside the bed people sit by the fire, and beside the seats they read.
                        "bedchamber" => "solar",
                        "solar" | "great chamber" => "study",
                        _ => "long gallery",
                    },
                    r: [g.r[0], y0, g.r[2], y1], z: g.z, h: g.h, doors, air, skin: grand::skin(mood(&p.pick)),
                    posts: g.posts.clone(), panes: g.panes.iter().filter(|q| near(q.0.y)).cloned().collect(),
                };
                let mut done = grand::state(m, &part, rng);
                if !done && part.name != "long gallery" {
                    part.name = "long gallery";
                    done = grand::state(m, &part, rng);
                }
                dressed |= done;
            }
            dressed
        };
        if done {
            m.frame = keep;
            return;
        }
    }
    // Furniture stands off the faces of the walls, not off their middle lines.
    let (mut r, mut ways) = (r, ways);
    let e = [if k.mural { 0.0 } else { 0.3 }, 0.24, 0.34, 0.24];
    if r[2] - r[0] > 3.2 && r[3] - r[1] > 3.2 {
        let old = r;
        r = [r[0] + e[3], r[1] + e[0], r[2] - e[1], r[3] - e[2]];
        for w in ways.iter_mut() {
            for j in 0..4 {
                if w.0 == (j % 2 == 0) && mag(w.1 - old[j]) < 1e-6 {
                    w.1 = r[j];
                }
            }
        }
    }
    let out = [k.mural, false, true, false];
    let look = if k.name == "kitchen" || k.name == "bathroom" || k.name == "living room" || k.name == "bedroom" || k.name == "plant room" { Look::Modern } else { look };
    let mut room = Room::new(r, k.level, k.clear - 0.05, out, ways, look);
    // Nothing hangs over a room that is open to its roof, nor across the
    // well of a stair.
    if k.tall || k.shaft {
        room = room.open_above();
    }
    room = room.worth(match k.name {
        "great hall" | "throne room" | "solar" | "great chamber" | "chapel" | "library" => 0.86,
        "dungeon" | "store" | "stables" | "workshop" | "undercroft" => 0.2,
        _ => 0.55,
    });
    // Rooms whose corners are square enough get the full treatment.
    if worst < 0.08 {
        furnish(m, k.name, &mut room, rng);
    } else {
        furniture(m, k.name, &mut room, rng);
    }
    m.frame = keep;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vault_springs_from_the_corners_and_stands_highest_over_the_middle() {
        let mut m = Model::new();
        m.el(Kind::Slab, "ceiling");
        vault(&mut m, &[p2(0.0, 0.0), p2(6.0, 0.0), p2(6.0, 8.0), p2(0.0, 8.0)], 4.0, 1.5, Mat::Plaster);
        let mut at: Vec<[f32; 3]> = Vec::new();
        for b in m.bufs.iter() {
            at.extend(b.pos.chunks(3).map(|q| [q[0], q[1], q[2]]));
        }
        let near = |x: f32, y: f32| {
            let mut best = (f32::MAX, 0.0);
            for q in at.iter() {
                let d = (q[0] - x).powi(2) + (q[1] - y).powi(2);
                if d < best.0 {
                    best = (d, q[2]);
                }
            }
            best.1
        };
        let (crown, spring) = (near(3.0, 4.0), near(0.0, 0.0));
        assert!((crown - 4.0).abs() < 0.05, "the crown stands at {crown}");
        assert!((spring - 2.5).abs() < 0.05, "it springs at {spring}");
    }
}
