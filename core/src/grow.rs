//! One building that grows: from a villa into a bridge, into a tower, into a
//! castle, or as a staircase from one storey to ten.
//!
//! A building is a sentence of parts, such as `villa*6,bridge*5,tower*5:34`.
//! The sentence becomes a row of bays, each as long as the next. Every bay
//! has a height, a depth on each side of the corridor and a style, and all of
//! these may change from bay to bay. Four things never change, and they are
//! what makes it one building:
//!
//! 1. The bays are equal, so columns stand on columns from end to end.
//! 2. The storeys are level, so one walks from the villa into the castle.
//! 3. The corridor runs through all of it, and stairs and lifts are set where
//!    the storeys need them, from the top storey down.
//! 4. A style is a set of numbers and materials, so that two of them can be
//!    mixed: between two parts the windows narrow bay by bay, and the stone
//!    climbs storey by storey.
//!
//! The row is drawn straight and then bent along an axis.

use crate::furnish::{furnish, Look, Room};
use crate::home::garage_door;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, facade, put_roof, style, way, Cover, Style, NONE};
use crate::region;

/// Floor to floor, everywhere in the building.
const RISE: f64 = 3.6;
const BASE: f64 = 0.3;
const SLAB: f64 = 0.4;
/// Width of a corridor between its walls' middles.
const WAY: f64 = 2.1;
/// Width of a stair shaft, and what a lift takes along the corridor.
const SHAFT: f64 = 2.96;
const LIFT: f64 = 2.33;

/// What a style is, as numbers that can be mixed with another's.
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
    /// The rib on every bay line: width, depth, and how far it rises over
    /// the roof.
    rib: (f64, f64, f64),
    /// How the highest parts end.
    crown: u8,
    /// Rooms on the ground, rooms above, great rooms.
    low: &'static [&'static str],
    high: &'static [&'static str],
    great: &'static [&'static str],
    /// The room to sleep in and its bathroom, and how many bays hold one.
    bed: (&'static str, &'static str, f64),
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

static KINS: [Kin; 12] = [
    Kin {
        id: "white", name: "White modern", look: Look::Villa, wall: Mat::Whitewash, foot: Mat::Whitewash, trim: Mat::Timber, sash: Mat::DarkMetal,
        win: (3.3, 0.92, 0.05, 2.8, Top::Flat, 1, 1), rib: (0.0, 0.0, 0.0), crown: EAVES,
        low: &["living room", "dining room", "kitchen diner", "gym", "studio"], high: &["living room", "study", "library", "studio"], great: &["living room", "dining room"], bed: ("main bedroom", "bathroom", 0.6), worth: 0.7,
    },
    Kin {
        id: "glass", name: "Glass and steel", look: Look::HighTech, wall: Mat::Titanium, foot: Mat::Granite, trim: Mat::Steel, sash: Mat::DarkMetal,
        win: (3.4, 0.95, 0.35, 2.95, Top::Flat, 2, 1), rib: (0.22, 0.5, 1.6), crown: CROWN,
        low: &["canteen", "gym", "lecture room", "office"], high: &["office", "office", "study room", "canteen", "library"], great: &["library", "gym", "auditorium"], bed: ("sky villa", "bathroom", 0.34), worth: 0.6,
    },
    Kin {
        id: "keep", name: "Castle", look: Look::Medieval, wall: Mat::Stone, foot: Mat::Stone, trim: Mat::Limestone, sash: Mat::Oak,
        win: (2.9, 0.36, 0.9, 2.6, Top::Pointed, 2, 3), rib: (0.95, 0.85, 1.7), crown: MERLONS,
        low: &["castle kitchen", "buttery", "workshop", "store"], high: &["solar", "library", "hearth room"], great: &["great hall", "chapel"], bed: ("bedchamber", "garderobe", 0.5), worth: 0.55,
    },
    Kin {
        id: "palace", name: "Palace", look: Look::Baroque, wall: Mat::Limestone, foot: Mat::Limestone, trim: Mat::Marble, sash: Mat::Oak,
        win: (2.4, 0.5, 0.2, 2.75, Top::Round, 2, 4), rib: (0.7, 0.22, 0.0), crown: MANSARD,
        low: &["dining room", "music room", "library", "living room"], high: &["music room", "study", "library", "living room"], great: &["living room", "dining room", "library", "music room"], bed: ("main bedroom", "bathroom", 0.5), worth: 1.0,
    },
    Kin {
        id: "minster", name: "Gothic", look: Look::Gothic, wall: Mat::Limestone, foot: Mat::Stone, trim: Mat::Limestone, sash: Mat::DarkMetal,
        win: (2.4, 0.56, 0.5, 2.9, Top::Pointed, 2, 4), rib: (0.7, 1.35, 3.4), crown: SPIRE,
        low: &["refectory", "scriptorium", "library"], high: &["scriptorium", "library", "study"], great: &["chapel", "refectory", "chapter house"], bed: ("chamber", "bathroom", 0.45), worth: 0.7,
    },
    Kin {
        id: "roman", name: "Roman arcade", look: Look::Roman, wall: Mat::Brick, foot: Mat::Limestone, trim: Mat::Marble, sash: Mat::Bronze,
        win: (3.4, 0.62, 0.3, 2.85, Top::Round, 2, 2), rib: (0.6, 0.35, 0.0), crown: DOME,
        low: &["triclinium", "taberna", "library"], high: &["tablinum", "library", "living room"], great: &["triclinium", "library"], bed: ("cubiculum", "bathroom", 0.45), worth: 0.75,
    },
    Kin {
        id: "song", name: "Chinese hall", look: Look::Chinese, wall: Mat::Whitewash, foot: Mat::Stone, trim: Mat::RedPaint, sash: Mat::RedPaint,
        win: (3.2, 0.72, 0.75, 2.6, Top::Flat, 6, 4), rib: (0.42, 0.3, 0.0), crown: SONG,
        low: &["living room", "dining room", "study"], high: &["study", "library", "living room"], great: &["living room", "ancestral hall"], bed: ("bedroom", "bathroom", 0.5), worth: 0.7,
    },
    Kin {
        id: "raw", name: "Raw concrete", look: Look::Industrial, wall: Mat::Concrete, foot: Mat::Concrete, trim: Mat::Concrete, sash: Mat::DarkMetal,
        win: (3.6, 0.66, 0.6, 2.8, Top::Flat, 1, 1), rib: (0.55, 0.95, 0.5), crown: FLAT,
        low: &["workshop", "canteen", "studio", "lecture room"], high: &["studio", "office", "library", "workroom"], great: &["library", "assembly hall"], bed: ("studio", "bathroom", 0.45), worth: 0.4,
    },
    Kin {
        id: "deco", name: "Art deco", look: Look::Deco, wall: Mat::Limestone, foot: Mat::Granite, trim: Mat::Bronze, sash: Mat::Bronze,
        win: (2.4, 0.56, 0.6, 2.8, Top::Flat, 2, 3), rib: (0.75, 0.5, 2.4), crown: CROWN,
        low: &["dining room", "library", "office", "gym"], high: &["office", "study", "music room"], great: &["music room", "library", "auditorium"], bed: ("main bedroom", "bathroom", 0.5), worth: 0.85,
    },
    Kin {
        id: "moor", name: "Moorish", look: Look::Classic, wall: Mat::Plaster, foot: Mat::Stone, trim: Mat::Whitewash, sash: Mat::DarkTimber,
        win: (2.8, 0.44, 0.5, 2.75, Top::Ogee, 2, 2), rib: (0.4, 0.2, 0.9), crown: DOME,
        low: &["dining room", "library", "kitchen diner"], high: &["study", "library", "music room"], great: &["living room", "library"], bed: ("bedroom", "bathroom", 0.55), worth: 0.75,
    },
    Kin {
        id: "mill", name: "Brick mill", look: Look::Industrial, wall: Mat::Brick, foot: Mat::Brick, trim: Mat::Steel, sash: Mat::DarkMetal,
        win: (3.5, 0.76, 0.7, 2.85, Top::Segment, 4, 4), rib: (0.7, 0.3, 0.0), crown: HIP,
        low: &["workshop", "studio", "canteen"], high: &["studio", "office", "workroom", "library"], great: &["workshop", "library"], bed: ("studio", "bathroom", 0.4), worth: 0.45,
    },
    Kin {
        id: "wood", name: "Nordic timber", look: Look::Nordic, wall: Mat::Timber, foot: Mat::Stone, trim: Mat::DarkTimber, sash: Mat::Oak,
        win: (2.9, 0.7, 0.4, 2.7, Top::Flat, 2, 1), rib: (0.3, 0.35, 0.0), crown: HIP,
        low: &["living room", "kitchen diner", "studio", "dining room"], high: &["study", "studio", "living room"], great: &["living room", "library"], bed: ("bedroom", "bathroom", 0.6), worth: 0.5,
    },
];

/// How a part grows along the row.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// Low, and rising towards what it joins.
    Villa,
    /// Climbs from its neighbour's height to its own, and widens.
    Steps,
    /// Upper storeys only, on columns, between two parts.
    Bridge,
    /// Tall and deep, with a stepped top.
    Tower,
    /// High at the ends and in the middle.
    Castle,
    /// Long and even, with a raised middle and raised ends.
    Palace,
    /// Heights that rise and fall as a wave.
    Wave,
}

static FORMS: [(&str, Form, usize, usize); 7] = [
    // Word, form, bays and storeys if the sentence does not say.
    ("villa", Form::Villa, 5, 3), ("steps", Form::Steps, 10, 10), ("bridge", Form::Bridge, 4, 2), ("tower", Form::Tower, 5, 28),
    ("castle", Form::Castle, 8, 5), ("palace", Form::Palace, 15, 4), ("wave", Form::Wave, 12, 7),
];

/// The style that a part wears if the sentence does not say.
fn usual(f: Form, rng: &mut Rng) -> usize {
    match f {
        Form::Villa => [0, 0, 11, 7][rng.below(4)],
        Form::Tower => [1, 1, 8, 7][rng.below(4)],
        Form::Castle => [2, 2, 4, 6][rng.below(4)],
        Form::Palace => [3, 3, 5, 9, 6][rng.below(5)],
        _ => rng.below(KINS.len()),
    }
}

#[derive(Clone, Copy)]
struct Act {
    form: Form,
    bays: usize,
    high: usize,
    kin: usize,
}

/// One bay of the row.
#[derive(Clone, Copy)]
struct Bay {
    act: usize,
    /// First storey that is there, and the first that is not.
    low: usize,
    top: usize,
    /// Depth of the rooms to the south and to the north of the corridor.
    south: f64,
    north: f64,
    /// Width of the middle zone between two corridors, or 0 for one corridor.
    mid: f64,
    /// Two styles, and how far it is on the way from one to the other.
    kin: (usize, usize),
    t: f64,
    bend: f64,
}

impl Bay {
    fn has(&self, f: usize) -> bool {
        f >= self.low && f < self.top
    }
    /// From the middle of the row to the wall between corridor and rooms.
    fn lane(&self) -> f64 {
        if self.mid > 0.0 { self.mid / 2.0 + WAY } else { WAY / 2.0 }
    }
    fn y0(&self) -> f64 {
        -self.lane() - self.south
    }
    fn y1(&self) -> f64 {
        self.lane() + self.north
    }
    /// Which of the two styles a storey wears: the next one climbs.
    fn wears(&self, f: usize) -> usize {
        let up = (f as f64 + 0.5) / self.top as f64 - 0.5;
        if self.t + 0.9 * up * 4.0 * self.t * (1.0 - self.t) > 0.5 { self.kin.1 } else { self.kin.0 }
    }
    fn mixed(&self, of: &dyn Fn(&Kin) -> f64) -> f64 {
        lerp(of(&KINS[self.kin.0]), of(&KINS[self.kin.1]), self.t)
    }
    /// Openings of a storey: the numbers are mixed, the materials change over.
    fn style(&self, f: usize) -> Style {
        let k = &KINS[self.wears(f)];
        let glass = self.mixed(&|k| k.win.1);
        Style {
            name: "invented", wall: k.wall, ground: k.foot, trim: k.trim, accent: k.trim,
            bay: self.mixed(&|k| k.win.0), ratio: glass, sill: self.mixed(&|k| k.win.2), head: self.mixed(&|k| k.win.3), top: k.win.4, across: k.win.5, up: k.win.6,
            cover: Cover::Flat, balcony: 0, cornice: k.crown == MANSARD || k.crown == DOME, band: k.worth > 0.72, ..style("international")
        }
    }
}

/// The most bays in one row, and the most bays times storeys.
const MOST_BAYS: usize = 100;
const MOST_FLOORS: usize = 600;

/// Reads a sentence. A word is a form or a style, then `*bays`, `:storeys`
/// and `/style`, as in `tower*5:34/deco`. A sentence comes from a link that
/// anybody can write, so it ends where the time to draw it would run away.
fn read(text: &str, rng: &mut Rng) -> Vec<Act> {
    let mut out: Vec<Act> = Vec::new();
    let (mut long, mut area) = (0, 0);
    for word in text.split(',') {
        let mut w = word.trim();
        let (mut kin, mut bays, mut high) = (None, 0, 0);
        if let Some((a, b)) = w.split_once('/') {
            kin = KINS.iter().position(|k| k.id == b.trim());
            w = a;
        }
        if let Some((a, b)) = w.split_once(':') {
            high = b.trim().parse::<usize>().unwrap_or(0);
            w = a;
        }
        if let Some((a, b)) = w.split_once('*') {
            bays = b.trim().parse::<usize>().unwrap_or(0);
            w = a;
        }
        let form = match FORMS.iter().find(|f| f.0 == w.trim()) {
            Some(f) => f,
            None => continue,
        };
        let bays = if bays == 0 { form.2 } else { bays };
        let high = if high == 0 { form.3 } else { high };
        let kin = match kin { Some(k) => k, None => usual(form.1, rng) };
        let most = if form.1 == Form::Tower { 60 } else { 24 };
        let bays = bays.clamp(3, 31);
        if long + bays > MOST_BAYS || area + bays > MOST_FLOORS {
            break;
        }
        let high = high.clamp(1, most).min((MOST_FLOORS - area) / bays);
        long += bays;
        area += bays * high;
        out.push(Act { form: form.1, bays, high, kin });
    }
    out
}

/// Writes a sentence: parts that may stand side by side, in an order that
/// somebody could ask for.
fn write(rng: &mut Rng) -> String {
    let n = |rng: &mut Rng, a: usize, b: usize| a + rng.below(b - a + 1);
    match rng.below(9) {
        0 => format!("villa*{}:3,bridge*{}:2,tower*{}:{},castle*{}:{}", n(rng, 4, 6), n(rng, 3, 5), n(rng, 4, 6), n(rng, 18, 42), n(rng, 7, 10), n(rng, 4, 6)),
        1 => format!("steps*{}:{}", n(rng, 10, 16), n(rng, 7, 12)),
        2 => format!("palace*{}:{}", 2 * n(rng, 7, 13) + 1, n(rng, 3, 5)),
        3 => format!("castle*{}:{},bridge*{}:2,tower*{}:{},bridge*{}:1,villa*{}:3", n(rng, 6, 9), n(rng, 4, 6), n(rng, 3, 4), n(rng, 4, 5), n(rng, 14, 30), n(rng, 3, 4), n(rng, 4, 6)),
        4 => format!("wave*{}:{}", n(rng, 14, 24), n(rng, 5, 11)),
        5 => format!("tower*4:{},bridge*3:2,tower*5:{},bridge*3:2,tower*4:{}", n(rng, 12, 24), n(rng, 26, 44), n(rng, 12, 28)),
        6 => format!("palace*{}:4,bridge*{}:2,tower*{}:{}", 2 * n(rng, 4, 6) + 1, n(rng, 3, 5), n(rng, 5, 6), n(rng, 20, 40)),
        7 => format!("villa*{}:3,steps*{}:{},tower*{}:{}", n(rng, 4, 6), n(rng, 5, 9), n(rng, 7, 10), n(rng, 4, 6), n(rng, 16, 36)),
        _ => {
            let mut parts: Vec<String> = Vec::new();
            let count = n(rng, 3, 5);
            let mut before = "bridge";
            for i in 0..count {
                let word = loop {
                    let w = FORMS[rng.below(7)].0;
                    if w == "bridge" && (before == "bridge" || i + 1 == count) || w == before {
                        continue;
                    }
                    break w;
                };
                before = word;
                parts.push(match word {
                    "bridge" => format!("bridge*{}:{}", n(rng, 3, 5), n(rng, 1, 3)),
                    "tower" => format!("tower*{}:{}", n(rng, 4, 6), n(rng, 12, 36)),
                    "palace" => format!("palace*{}:{}", 2 * n(rng, 3, 6) + 1, n(rng, 3, 5)),
                    "steps" => format!("steps*{}:{}", n(rng, 5, 9), n(rng, 6, 10)),
                    "wave" => format!("wave*{}:{}", n(rng, 7, 12), n(rng, 5, 9)),
                    "castle" => format!("castle*{}:{}", n(rng, 6, 9), n(rng, 4, 6)),
                    _ => format!("villa*{}:3", n(rng, 4, 6)),
                });
            }
            parts.join(",")
        }
    }
}

/// Turns the sentence into bays.
fn row(acts: &Vec<Act>, rng: &mut Rng) -> Vec<Bay> {
    let mut out: Vec<Bay> = Vec::new();
    let mut from: Vec<usize> = Vec::new();
    let start = if rng.chance(0.5) { acts[0].kin } else { rng.below(KINS.len()) };
    for (a, act) in acts.iter().enumerate() {
        from.push(out.len());
        let n = act.bays;
        let last = out.last().map(|b| b.top).unwrap_or(1);
        let to_bridge = a + 1 < acts.len() && acts[a + 1].form == Form::Bridge;
        let by_bridge = a > 0 && acts[a - 1].form == Form::Bridge;
        // What joins a bridge must reach up to it.
        let least = if to_bridge || by_bridge { 3 } else { 1 };
        let peak = max(act.high as f64, least as f64) as usize;
        let slope = rng.below(4);
        let begin = if a == 0 { act.kin } else { acts[a - 1].kin };
        let end = if a + 1 < acts.len() { acts[a + 1].kin } else { act.kin };
        let (s0, n0) = (rng.range(6.2, 7.4), rng.range(5.7, 6.6));
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64;
            let mut b = Bay { act: a, low: 0, top: peak, south: s0, north: n0, mid: 0.0, kin: (act.kin, act.kin), t: 0.0, bend: 0.0 };
            let edge = (n - 1 - i).min(i);
            match act.form {
                Form::Villa => {
                    let k = if to_bridge { i as f64 / (n - 1) as f64 } else if by_bridge { 1.0 - i as f64 / (n - 1) as f64 } else { [t, 1.0 - t, 1.0 - 2.0 * if t > 0.5 { t - 0.5 } else { 0.5 - t }, 0.5][slope] };
                    b.top = 1 + (k * (peak - 1) as f64 + 0.5).floor() as usize;
                }
                Form::Steps => {
                    let lo = if a == 0 { 1.0 } else { last as f64 };
                    b.top = (lo + ((i + 1) as f64 / n as f64 * (peak as f64 - lo) + 0.001).floor()) as usize;
                    let wide = limit((b.top as f64 - 3.0) / 6.0, 0.0, 1.0);
                    b.south = lerp(5.6, 8.0, t);
                    b.north = lerp(5.6, 7.6, t);
                    b.mid = if b.top > 3 { lerp(6.4, 12.0, wide) } else { 0.0 };
                    if a == 0 {
                        b.kin = (start, act.kin);
                        b.t = t;
                    } else {
                        b.kin = (begin, act.kin);
                        b.t = smooth(t);
                    }
                }
                Form::Bridge => {
                    b.top = act.high.min(4);
                    b.south = rng.range(4.6, 4.6001) + 0.8 * sin(PI * t);
                    b.north = 0.0;
                    b.kin = (begin, end);
                    b.t = (i as f64 + 1.0) / (n as f64 + 1.0);
                }
                Form::Tower => {
                    let c = mag((i as f64 - (n - 1) as f64 / 2.0) / (n as f64 / 2.0));
                    let k = [1.0 - 0.34 * c * c, 1.0 - 0.3 * t, 0.7 + 0.3 * t, 1.0 - 0.22 * (1.0 - c)][slope];
                    b.top = max((peak as f64 * k).floor(), 3.0) as usize;
                    b.south = 8.0;
                    b.north = 7.6;
                    b.mid = 9.5;
                }
                Form::Castle => {
                    let tall = edge < 2 || i + 1 == n / 2 || i == n / 2;
                    b.top = if tall { peak } else { peak - if peak > 3 { 1 + slope % 2 } else { 0 } };
                    b.south = s0 + if tall { 0.9 } else { 0.0 };
                }
                Form::Palace => {
                    let heart = mag(i as f64 - (n - 1) as f64 / 2.0) < 1.6;
                    b.top = peak + if heart { 1 } else { 0 } - if !heart && edge > 1 && peak > 3 { 1 } else { 0 };
                    b.south = 7.2 + if heart { 1.4 } else if edge < 2 { 0.9 } else { 0.0 };
                    b.north = 6.8 + if heart { 1.0 } else { 0.0 };
                    b.mid = if peak > 2 { 10.5 } else { 0.0 };
                }
                Form::Wave => {
                    let k = 0.5 - 0.5 * cos(TAU * t * (1.0 + slope as f64 * 0.5) + if slope > 1 { PI } else { 0.0 });
                    b.top = 1 + (k * (peak - 1) as f64 + 0.5).floor() as usize;
                    b.mid = 7.0;
                    if n > 6 {
                        b.kin = (begin, act.kin);
                        b.t = if a == 0 { 0.0 } else { smooth(t * 1.6) };
                    }
                }
            }
            if to_bridge && i + 2 >= n || by_bridge && i < 2 {
                b.top = b.top.max(least);
            }
            out.push(b);
        }
    }
    // Two parts that touch lend each other a little of their style.
    for i in 1..out.len() {
        if out[i].act != out[i - 1].act && out[i].kin.0 == out[i].kin.1 && out[i - 1].kin.0 == out[i - 1].kin.1 && out[i].kin.0 != out[i - 1].kin.0 {
            let (p, q) = (out[i - 1].kin.0, out[i].kin.0);
            out[i - 1].kin = (p, q);
            out[i - 1].t = 0.32;
            out[i].kin = (p, q);
            out[i].t = 0.68;
        }
    }
    // Bridges hang between the storeys that both ends have.
    for (a, act) in acts.iter().enumerate() {
        if act.form != Form::Bridge {
            continue;
        }
        let (i0, i1) = (from[a], from[a] + act.bays);
        if i0 == 0 || i1 >= out.len() {
            for b in out[i0..i1].iter_mut() {
                b.north = 5.6;
            }
            continue;
        }
        let near = out[i0 - 1].top.min(out[i1].top);
        let high = act.high.clamp(1, 4).min(near - 2);
        let low = limit(near as f64 - high as f64 - rng.below(2) as f64, 2.0, 7.0) as usize;
        for b in out[i0..i1].iter_mut() {
            b.low = low;
            b.top = (low + high).min(near);
        }
    }
    // No storey is one bay long: such a turret has no room beside its stair.
    let n = out.len();
    for _ in 0..3 {
        for i in 0..n {
            if out[i].low > 0 {
                continue;
            }
            let l = if i > 0 && out[i - 1].low == 0 { out[i - 1].top } else { 0 };
            let r = if i + 1 < n && out[i + 1].low == 0 { out[i + 1].top } else { 0 };
            if out[i].top > l.max(r) && out[i].top > 1 {
                if l >= r && l > 0 {
                    out[i - 1].top = out[i].top;
                } else if r > 0 {
                    out[i + 1].top = out[i].top;
                }
            }
        }
    }
    out
}

fn mag(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// The stretches of bays that hold a storey.
fn runs(bays: &Vec<Bay>, f: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < bays.len() {
        if !bays[i].has(f) {
            i += 1;
            continue;
        }
        let a = i;
        while i < bays.len() && bays[i].has(f) {
            i += 1;
        }
        out.push((a, i - 1));
    }
    out
}

/// Sets the stairs and lifts, from the top storey down. A stair stands in the
/// bay at each end of a storey, so that no corridor ends blind, two of them
/// serve every storey, and none is further than five bays from the next.
fn cores(bays: &Vec<Bay>) -> Vec<bool> {
    let n = bays.len();
    // Where one corridor becomes two stands a lobby, and no stair.
    let joint = |i: usize| i > 0 && bays[i - 1].mid == 0.0 || i + 1 < n && bays[i + 1].mid == 0.0;
    let fits = |i: usize| bays[i].low == 0 && (bays[i].mid >= 6.3 && !joint(i) || bays[i].mid == 0.0 && bays[i].north > 5.5);
    let mut core = vec![false; n];
    let tall = bays.iter().map(|b| b.top).max().unwrap_or(1);
    for f in (1..tall).rev() {
        for (a, b) in runs(bays, f) {
            // With two corridors the end bay joins them, and the stair may
            // stand one bay further in.
            for (end, step) in [(a, 1i64), (b, -1i64)] {
                let wide = bays[end].mid > 0.0;
                let far = if wide { 1 } else { 0 };
                let mut have = false;
                for d in 0..far + 1 {
                    let i = end as i64 + step * d as i64;
                    have = have || i >= a as i64 && i <= b as i64 && core[i as usize];
                }
                if have {
                    continue;
                }
                let mut at = end as i64 + if wide && b - a >= 3 { step } else { 0 };
                while at >= a as i64 && at <= b as i64 && !fits(at as usize) {
                    at += step;
                }
                if at >= a as i64 && at <= b as i64 {
                    core[at as usize] = true;
                }
            }
            // Two ways down from every storey, also from a short one.
            for i in a..b + 1 {
                if (a..b + 1).filter(|j| core[*j]).count() < 2 && !core[i] && fits(i) {
                    core[i] = true;
                }
            }
            let mut last = a;
            for i in a..b + 1 {
                if core[i] {
                    last = i;
                } else if i - last >= 6 {
                    let mut at = i;
                    while at > last + 1 && !fits(at) {
                        at -= 1;
                    }
                    if fits(at) {
                        core[at] = true;
                        last = at;
                    }
                }
            }
        }
    }
    core
}

#[derive(Clone, Copy, PartialEq)]
enum Use {
    Room(&'static str),
    /// Two rooms side by side in one bay.
    Pair(&'static str, &'static str),
    /// A bedroom with an entry, a bathroom and a wardrobe of its own.
    Suite(&'static str, &'static str),
    /// Where one comes in from the street.
    Lobby,
    Garage,
    Core,
}

/// One or more bays of one side, on one storey or two.
#[derive(Clone, Copy)]
struct Unit {
    what: Use,
    side: usize,
    f: usize,
    a: usize,
    b: usize,
    high: usize,
    kin: usize,
}

const FREE: usize = 777_777;

/// Gives every bay of every storey something to be.
fn uses(acts: &Vec<Act>, bays: &Vec<Bay>, core: &Vec<bool>, rng: &mut Rng) -> (Vec<Unit>, Vec<[Vec<usize>; 2]>) {
    let n = bays.len();
    let tall = bays.iter().map(|b| b.top).max().unwrap_or(1);
    let mut units: Vec<Unit> = Vec::new();
    let mut map: Vec<[Vec<usize>; 2]> = (0..tall).map(|_| [vec![FREE; n], vec![FREE; n]]).collect();
    let deep = |i: usize, side: usize| if side == 0 { bays[i].south } else { bays[i].north };
    let put = |units: &mut Vec<Unit>, map: &mut Vec<[Vec<usize>; 2]>, u: Unit| {
        for f in u.f..u.f + u.high {
            for i in u.a..u.b + 1 {
                map[f][u.side][i] = units.len();
            }
        }
        units.push(u);
    };
    let one = |what: Use, side: usize, f: usize, i: usize| Unit { what, side, f, a: i, b: i, high: 1, kin: bays[i].wears(f) };
    for i in 0..n {
        if core[i] && bays[i].mid == 0.0 {
            for f in 0..bays[i].top {
                put(&mut units, &mut map, one(Use::Core, 1, f, i));
            }
        }
    }
    // Every part has a front door of its own, and the first villa a garage.
    let mut from = 0;
    for act in acts.iter() {
        let to = from + act.bays;
        if act.form != Form::Bridge {
            let mut at = from + act.bays / 2;
            if act.form == Form::Villa {
                let g = if from == 0 { from } else { to - 1 };
                if bays[g].south > 5.4 {
                    put(&mut units, &mut map, one(Use::Garage, 0, 0, g));
                }
                at = if from == 0 { from + 1 } else { to - 2 };
            }
            put(&mut units, &mut map, one(Use::Lobby, 0, 0, at));
            // Long parts have more doors.
            for far in [from + 1, to - 2] {
                if act.bays > 10 && far != at && map[0][0][far] == FREE {
                    put(&mut units, &mut map, one(Use::Lobby, 0, 0, far));
                }
            }
        }
        from = to;
    }
    // Rooms of several bays stand only where the row runs straight.
    let same = |i: usize, j: usize, side: usize| i == j || mag(bays[i].bend) < 1e-9 && mag(bays[j].bend) < 1e-9 && bays[i].act == bays[j].act && mag(deep(i, side) - deep(j, side)) < 1e-6 && mag(bays[i].lane() - bays[j].lane()) < 1e-6;
    let free = |map: &Vec<[Vec<usize>; 2]>, side: usize, f: usize, a: usize, b: usize| -> bool {
        (a..b + 1).all(|i| i < n && bays[i].has(f) && deep(i, side) > 1.0 && map[f][side][i] == FREE && same(a, i, side))
    };
    // Great rooms of two storeys, in the heart of each part.
    from = 0;
    for act in acts.iter() {
        let to = from + act.bays;
        let kin = &KINS[act.kin];
        if act.form != Form::Bridge {
            let tries = 2 + act.bays / 4;
            for k in 0..tries {
                let side = rng.below(2);
                let wide = 1 + rng.below(3);
                let a = from + rng.below(act.bays);
                let top = bays[a].top;
                let f = if k < 2 || top < 7 { rng.below(2) } else { rng.below(top - 1) };
                let b = a + wide - 1;
                if b < to && free(&map, side, f, a, b) && f + 1 < tall && free(&map, side, f + 1, a, b) {
                    put(&mut units, &mut map, Unit { what: Use::Room(kin.great[rng.below(kin.great.len())]), side, f, a, b, high: 2, kin: bays[a].wears(f) });
                }
            }
        }
        from = to;
    }
    for f in 0..tall {
        for side in 0..2 {
            let mut turn = rng.below(4);
            for i in 0..n {
                if !free(&map, side, f, i, i) {
                    continue;
                }
                let k = bays[i].wears(f);
                let kin = &KINS[k];
                let list = if f == 0 { kin.low } else { kin.high };
                turn += 1;
                let name = list[turn % list.len()];
                let mut u = one(Use::Room(name), side, f, i);
                if (f > 0 || side == 1) && mag(bays[i].bend) < 1e-9 && deep(i, side) > 5.4 && rng.chance(kin.bed.2) {
                    u.what = Use::Suite(kin.bed.0, kin.bed.1);
                } else if mag(bays[i].bend) < 1e-9 && rng.chance(0.28) && ["study", "office", "library", "studio", "workroom", "study room", "tablinum"].contains(&name) {
                    u.what = Use::Pair(name, list[(turn + 1) % list.len()]);
                } else {
                    let want = if rng.chance(0.45) { 1 } else { 0 };
                    if want == 1 && i + 1 < n && free(&map, side, f, i + 1, i + 1) && same(i, i + 1, side) {
                        u.b = i + 1;
                    }
                }
                put(&mut units, &mut map, u);
            }
        }
    }
    (units, map)
}

/// People, as square metres for each.
fn load(name: &str) -> f64 {
    match name {
        "great hall" | "chapel" | "refectory" | "chapter house" | "auditorium" | "assembly hall" | "canteen" | "lecture room" | "ancestral hall" => 1.39,
        "library" | "gym" | "scriptorium" => 4.65,
        "office" | "study room" | "workroom" => 13.94,
        _ => 18.58,
    }
}

/// Glass is needed wherever somebody stays.
fn lived(name: &str) -> bool {
    !["store", "buttery", "garderobe", "bathroom", "wardrobe", "garage", "lobby", "gatehouse", "toilet", "corridor", "hall"].contains(&name)
}

/// A room to be furnished once the walls stand.
struct Fit {
    name: &'static str,
    storey: usize,
    r: [f64; 4],
    h: f64,
    out: [bool; 4],
    ways: Vec<(bool, f64, f64, f64)>,
    bar: Vec<[f64; 4]>,
    bay: usize,
}

/// How deep the gallery in a great room is: none in a shallow one.
fn loft(u: &Unit, b: &Bay) -> f64 {
    let d = if u.side == 0 { b.south } else { b.north };
    if d > 6.0 && (u.a + u.f) % 3 != 0 { 1.7 } else { 0.0 }
}

/// A ceiling with a shape: vault, coffers, steps, wave, dome or a slope up to
/// the light. It hangs inside the height of the room, never lower than 2.5 m
/// over the floor, and gives back the height at which lamps may hang.
fn heaven(m: &mut Model, k: &Kin, r: [f64; 4], z: f64, h: f64, tall: bool, turn: usize) -> f64 {
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    let drop = if tall { min(2.2, w * 0.28) } else { 0.55 };
    if w < 3.0 || d < 3.0 || h - drop < 2.5 {
        return h;
    }
    m.el(Kind::Ornament, "shaped ceiling");
    let old = [Look::Medieval, Look::Gothic, Look::Roman, Look::Baroque].contains(&k.look);
    let sort = if old { [0, 1, 0, 4, 1, 0][turn] } else { turn };
    let top = z + h - 0.05;
    let (n, c) = (if tall { 20 } else { 14 }, 10);
    let mat = if k.id == "wood" { Mat::Oak } else { Mat::Ceiling };
    if sort == 1 || sort == 2 {
        // Coffers, or steps that rise towards the middle.
        if sort == 1 {
            let (a, b) = (max(2.0, (w / 1.7).floor()) as usize, max(2.0, (d / 1.7).floor()) as usize);
            for i in 0..a + 1 {
                let x = lerp(r[0] + 0.1, r[2] - 0.1, i as f64 / a as f64);
                m.cube(mat, x - 0.1, r[1], top - 0.28, x + 0.1, r[3], top + 0.03);
            }
            for i in 0..b + 1 {
                let y = lerp(r[1] + 0.1, r[3] - 0.1, i as f64 / b as f64);
                m.cube(mat, r[0], y - 0.1, top - 0.27, r[2], y + 0.1, top + 0.03);
            }
        } else {
            for i in 0..3 {
                let e = 0.45 + 0.45 * i as f64;
                let (lo, hi) = (top - 0.42 + 0.14 * i as f64, top - 0.28 + 0.14 * i as f64 + 0.01);
                let q = 0.45 * i as f64;
                m.cube(mat, r[0] + q, r[1] + q, lo, r[0] + e, r[3] - q, hi);
                m.cube(mat, r[2] - e, r[1] + q, lo, r[2] - q, r[3] - q, hi);
                m.cube(mat, r[0] + e, r[1] + q, lo, r[2] - e, r[1] + e, hi);
                m.cube(mat, r[0] + e, r[3] - e, lo, r[2] - e, r[3] - q, hi);
            }
        }
        return h - 0.3;
    }
    let height = |u: f64, v: f64| -> f64 {
        let a = 2.0 * u - 1.0;
        let b = 2.0 * v - 1.0;
        let up = match sort {
            0 => root(max(0.0, 1.0 - a * a)),
            3 => 0.5 + 0.5 * cos(TAU * (u * 1.5 + 0.25 * sin(PI * v))),
            4 => root(max(0.0, 1.0 - min(1.0, a * a + b * b))),
            _ => smooth(0.5 + 0.5 * b * if r[1] < 0.0 { -1.0 } else { 1.0 }),
        };
        // Towards the windows every shape rises, so that none cuts the light.
        let far = d * if r[1] < 0.0 { v } else { 1.0 - v };
        let up = 1.0 - (1.0 - up) * smooth(limit((far - 0.3) / 1.7, 0.0, 1.0));
        top - drop * (1.0 - up)
    };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..c + 1 {
        let v = j as f64 / c as f64;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            // Seen from below, so the rows run the other way.
            let u = 1.0 - i as f64 / n as f64;
            row.push(p3(lerp(r[0], r[2], u), lerp(r[1], r[3], v), height(u, v)));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
    // What closes the edge between the shape and the flat ceiling.
    for (a, along_x) in [(r[1], true), (r[3], true), (r[0], false), (r[2], false)] {
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            let (p, q) = if along_x {
                let v = if a == r[1] { 0.0 } else { 1.0 };
                (p3(lerp(r[0], r[2], t0), a, height(t0, v)), p3(lerp(r[0], r[2], t1), a, height(t1, v)))
            } else {
                let u = if a == r[0] { 0.0 } else { 1.0 };
                (p3(a, lerp(r[1], r[3], t0), height(u, t0)), p3(a, lerp(r[1], r[3], t1), height(u, t1)))
            };
            if top - min(p.z, q.z) > 0.02 {
                m.quad(mat, p, q, p3(q.x, q.y, top + 0.04), p3(p.x, p.y, top + 0.04));
                m.quad(mat, q, p, p3(p.x, p.y, top + 0.04), p3(q.x, q.y, top + 0.04));
            }
        }
    }
    if tall && sort == 0 && old {
        // Ribs under the vault.
        for j in 0..4 {
            let y = lerp(r[1] + 0.2, r[3] - 0.2, j as f64 / 3.0);
            for i in 0..n {
                let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                m.bar(k.trim, p3(lerp(r[0], r[2], t0), y, height(t0, 0.5) - 0.06), p3(lerp(r[0], r[2], t1), y, height(t1, 0.5) - 0.06), 0.2, 0.18);
            }
        }
    }
    h - drop * if sort == 0 || sort == 4 { 0.35 } else { 1.0 }
}

struct Site {
    /// Where the bay lines are.
    x: Vec<f64>,
}

pub fn build(m: &mut Model, text: &str, rng: &mut Rng) -> f64 {
    let mut said = text.to_string();
    let mut acts = read(text, rng);
    while acts.is_empty() || acts.iter().all(|a| a.form == Form::Bridge) {
        said = write(rng);
        acts = read(&said, rng);
    }
    let mut bays = row(&acts, rng);
    let l = (rng.range(7.2, 7.6) * 20.0).floor() / 20.0;
    let core = cores(&bays);
    m.axis = bend(&mut bays, &core, l, &acts, rng);
    let (units, map) = uses(&acts, &bays, &core, rng);
    let mut told: Vec<String> = Vec::new();
    for a in acts.iter() {
        let word = FORMS.iter().find(|f| f.1 == a.form).unwrap().0;
        told.push(format!("{}*{}:{}/{}", word, a.bays, a.high, KINS[a.kin].id));
    }
    let _ = said;
    m.fact("Sentence", told.join(","));
    m.fact("Styles", {
        let mut s: Vec<&str> = Vec::new();
        for b in bays.iter() {
            for k in [b.kin.0, b.kin.1] {
                if !s.contains(&KINS[k].name) {
                    s.push(KINS[k].name);
                }
            }
        }
        s.join(", then ")
    });
    let n = bays.len();
    let x: Vec<f64> = (0..n + 1).map(|i| (i as f64 - n as f64 / 2.0) * l).collect();
    let site = Site { x };
    raise(m, &acts, &bays, &core, &units, &map, &site, rng)
}

/// Bends the row: each part has a curve of its own, never tighter than its
/// depth allows, and never so far that the row meets itself.
fn bend(bays: &mut Vec<Bay>, core: &Vec<bool>, l: f64, acts: &Vec<Act>, rng: &mut Rng) -> Vec<region::Arc> {
    let want: Vec<f64> = acts.iter().map(|a| {
        let most = match a.form { Form::Palace | Form::Tower => 0.0, Form::Castle => 0.16, Form::Bridge => 0.14, _ => 0.2 };
        if rng.chance(0.2) { 0.0 } else { most * rng.range(0.4, 1.0) * if rng.chance(0.5) { 1.0 } else { -1.0 } }
    }).collect();
    for k in 0..9 {
        let shrink = 1.0 - k as f64 / 8.0;
        let mut parts: Vec<(f64, f64)> = Vec::new();
        for (i, b) in bays.iter_mut().enumerate() {
            let half = max(-b.y0(), b.y1()) + 1.5;
            let most = 0.36 * l / half;
            // Every third bay takes the turn of three, so that the others
            // are straight and hold rooms with square corners.
            let k = if core[i] || i % 3 != 1 { 0.0 } else { 2.6 };
            b.bend = limit(want[b.act] * shrink * k, -most, most);
            parts.push((l, b.bend));
        }
        let half = bays.len() as f64 * l / 2.0;
        let axis = region::axis(-half, &parts);
        // Bays that are not neighbours keep apart.
        let mut clear = true;
        let n = bays.len();
        for i in 0..n {
            for j in i + 4..n {
                let at = |i: usize| region::follow(&axis, -half + (i as f64 + 0.5) * l, 0.0).0;
                let wide = max(-bays[i].y0(), bays[i].y1()) + max(-bays[j].y0(), bays[j].y1()) + 16.0;
                clear = clear && dist2(at(i), at(j)) > min(wide, (j - i) as f64 * l * 0.8);
            }
        }
        if clear {
            return axis;
        }
    }
    Vec::new()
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

fn raise(m: &mut Model, acts: &Vec<Act>, bays: &Vec<Bay>, core: &Vec<bool>, units: &Vec<Unit>, map: &Vec<[Vec<usize>; 2]>, site: &Site, rng: &mut Rng) -> f64 {
    let n = bays.len();
    let x = &site.x;
    let l = x[1] - x[0];
    let tall = bays.iter().map(|b| b.top).max().unwrap_or(1);
    let clear = RISE - SLAB;
    let level = |f: usize| BASE + f as f64 * RISE;
    let has = |i: i64, f: usize| i >= 0 && (i as usize) < n && bays[i as usize].has(f);
    let light = tall > 14;
    m.cast = true;
    m.lining = Some(Mat::Partition);
    m.leaves = 0;
    let mut fits: Vec<Fit> = Vec::new();
    // The first room of every unit, which the storey above it needs too.
    let mut face: Vec<Vec<(f64, f64, usize)>> = vec![Vec::new(); units.len()];
    // Where the front of a unit begins, seen from its corridor.
    let mut skip: Vec<f64> = vec![0.0; units.len()];
    let mut doors = 0;
    let posts = posts(bays, x);

    m.storey = 0;
    m.el(Kind::Footing, "plinth");
    for i in 0..n {
        if bays[i].low == 0 {
            m.cube(KINS[bays[i].wears(0)].foot, x[i], bays[i].y0() - 0.3, -0.5, x[i + 1], bays[i].y1() + 0.3, BASE - 0.02);
        }
    }

    for f in 0..tall {
        m.storey = f as i32;
        let z = level(f);
        m.stand_on(z);
        m.storeys.push(Storey { level: z, height: RISE });

        // Floors. What is open below a great room, a stair or a lift stays out.
        let mut holes: Vec<[f64; 4]> = Vec::new();
        let mut above: Vec<[f64; 4]> = Vec::new();
        for i in 0..n {
            let b = &bays[i];
            for (g, list) in [(f, &mut holes), (f + 1, &mut above)] {
                if !b.has(g) || g == 0 {
                    continue;
                }
                if core[i] {
                    for h in shafts(b, x[i]) {
                        list.push(h);
                    }
                }
                for side in 0..2 {
                    let u = map[g][side][i];
                    if u != FREE && units[u].high == 2 && units[u].f + 1 == g {
                        let c = b.lane() + loft(&units[u], b);
                        list.push(if side == 0 { [x[i], b.y0(), x[i + 1], -c] } else { [x[i], c, x[i + 1], b.y1()] });
                    }
                }
            }
        }
        for h in holes.clone() {
            m.void(&h);
        }
        for i in 0..n {
            let b = &bays[i];
            if !b.has(f) {
                continue;
            }
            let k = &KINS[b.wears(f)];
            let r = [x[i], b.y0(), x[i + 1], b.y1()];
            let mine: Vec<[f64; 4]> = holes.iter().filter(|h| h[0] < r[2] - 0.01 && h[2] > r[0] + 0.01).cloned().collect();
            m.el(Kind::Slab, "floor slab");
            deck(m, Mat::Concrete, r, z - if f > 0 { SLAB } else { 0.3 }, z - 0.02, &mine);
            m.el(Kind::Slab, "floor finish");
            deck(m, if k.worth > 0.72 || k.look == Look::Medieval || k.look == Look::Gothic { Mat::FloorStone } else { Mat::FloorWood }, r, z - 0.02, z, &mine);
            let over: Vec<[f64; 4]> = above.iter().filter(|h| h[0] < r[2] - 0.01 && h[2] > r[0] + 0.01).cloned().collect();
            m.el(Kind::Slab, "ceiling");
            deck(m, Mat::Ceiling, r, z + clear - 0.015, z + clear, &over);
        }

        // Corridors, bay by bay, for they may bend.
        let mut lane: Vec<(usize, usize)> = vec![(NONE, NONE); n];
        let mut middle: Vec<usize> = vec![NONE; n];
        let mut stair: Vec<usize> = vec![NONE; n];
        for i in 0..n {
            let b = &bays[i];
            if !b.has(f) {
                continue;
            }
            let c = b.lane();
            if b.mid > 0.0 {
                let h = b.mid / 2.0;
                let s = m.space("corridor", x[i], -c, x[i + 1], -h, clear, 0.0, false);
                let q = m.space("corridor", x[i], h, x[i + 1], c, clear, 0.0, false);
                lane[i] = (s, q);
            } else {
                let s = m.space("corridor", x[i], -c, x[i + 1], c, clear, 0.0, false);
                lane[i] = (s, s);
            }
            m.check("corridor.width", WAY - 0.16, 1.118, false);
        }
        for i in 1..n {
            if !bays[i].has(f) || !bays[i - 1].has(f) {
                continue;
            }
            let (p, q) = (&bays[i - 1], &bays[i]);
            if p.mid > 0.0 && q.mid > 0.0 {
                // Two corridors that may stand a little apart meet along
                // what they share.
                let (lo, hi) = (max(p.mid, q.mid) / 2.0, min(p.lane(), q.lane()));
                for (a, b, s) in [(lane[i - 1].0, lane[i].0, -1.0), (lane[i - 1].1, lane[i].1, 1.0)] {
                    m.link(a, b, x[i], s * (lo + hi) / 2.0, hi - lo);
                    m.line(4, p2(x[i], s * lo), p2(x[i], s * hi), 0.0);
                }
            } else if p.mid == 0.0 && q.mid == 0.0 {
                m.link(lane[i - 1].0, lane[i].0, x[i], 0.0, WAY);
                m.line(4, p2(x[i], -WAY / 2.0), p2(x[i], WAY / 2.0), 0.0);
            }
        }

        // The middle zone: stairs and lifts, places to meet, and rooms that
        // need no daylight.
        for i in 0..n {
            let b = &bays[i];
            if !b.has(f) || b.mid == 0.0 {
                continue;
            }
            let h = b.mid / 2.0;
            let (x0, x1) = (x[i], x[i + 1]);
            let ends = |j: i64| !has(j, f) || bays[j as usize].mid == 0.0;
            if core[i] {
                let s = m.space("exit stair", x0, -h, x0 + SHAFT, h, clear, 0.0, false);
                m.spaces[s].exit = true;
                stair[i] = s;
                way(m, lane[i].0, s, x0 + SHAFT / 2.0, -h, 1.0);
                let pass = m.space("corridor", x0 + SHAFT + LIFT + 0.1, -h, x1, h, clear, 0.0, false);
                let xm = (x0 + SHAFT + LIFT + 0.1 + x1) / 2.0;
                let w = x1 - x0 - SHAFT - LIFT - 0.1;
                for (a, y) in [(lane[i].0, -h), (lane[i].1, h)] {
                    m.link(pass, a, xm, y, w);
                    m.line(4, p2(xm - w / 2.0, y), p2(x1, y), 0.0);
                }
                firm(m, p2(x0, -h), p2(x0, h), z, clear, &[]);
                firm(m, p2(x0 + SHAFT, -h), p2(x0 + SHAFT, h), z, clear, &[]);
                firm(m, p2(x0 + SHAFT + LIFT + 0.1, -h), p2(x0 + SHAFT + LIFT + 0.1, h), z, clear, &[]);
                thin(m, p2(x0, -h), p2(x0 + SHAFT, -h), z, clear, &[door(SHAFT / 2.0, 1.0, 2.1)]);
                thin(m, p2(x0, h), p2(x0 + SHAFT, h), z, clear, &[]);
                let down = if f > 0 { SLAB } else { 0.0 };
                m.lift(x0 + SHAFT + 0.05, -h, z - down, RISE, false, f == 0);
                m.lift(x0 + SHAFT + 0.05, h - 1.75, z - down, RISE, true, false);
                if b.has(f + 1) {
                    m.exit_stair(x0 + 0.2, -h + 0.12, z, RISE, 1.2, false);
                }
                middle[i] = pass;
                continue;
            }
            let left = ends(i as i64 - 1);
            let right = ends(i as i64 + 1);
            // The ends join both corridors, and so does every fourth bay.
            if left || right || (i + f) % 4 == 0 {
                let name = if f == 0 { "lobby" } else { "gallery" };
                let s = m.space(name, x0, -h, x1, h, clear, 0.0, false);
                let w = l - 1.6;
                for (a, y) in [(lane[i].0, -h), (lane[i].1, h)] {
                    m.link(s, a, (x0 + x1) / 2.0, y, w);
                    thin(m, p2(x0, y), p2(x1, y), z, clear, &[void(l / 2.0, w, 0.0, clear - 0.35, Top::Flat)]);
                }
                for (j, xe) in [(i as i64 - 1, x0), (i as i64 + 1, x1)] {
                    if has(j, f) && bays[j as usize].mid == 0.0 {
                        m.link(s, lane[j as usize].0, xe, 0.0, WAY);
                        m.line(4, p2(xe, -WAY / 2.0), p2(xe, WAY / 2.0), 0.0);
                        // The rest of its side is closed.
                        for (p, q) in [(-h, -WAY / 2.0), (WAY / 2.0, h)] {
                            if xe > x0 {
                                // The rooms there bring this wall.
                                break;
                            }
                            thin(m, p2(xe, p), p2(xe, q), z, clear, &[]);
                        }
                    }
                }
                middle[i] = s;
                fits.push(Fit { name, storey: f, r: [x0, -h, x1, h], h: clear, out: [false; 4], ways: vec![(false, -h, (x0 + x1) / 2.0, 2.6), (false, h, (x0 + x1) / 2.0, 2.6)], bar: Vec::new(), bay: i });
            } else {
                let name = ["toilet", "store", "home cinema", "wine cellar", "laundry"][(i * 3 + f) % 5];
                let s = m.space(name, x0, -h, x1, h, clear, 18.58, false);
                way(m, s, lane[i].0, x0 + l / 2.0, -h, 1.0);
                thin(m, p2(x0, -h), p2(x1, -h), z, clear, &[door(l / 2.0, 1.0, 2.1)]);
                thin(m, p2(x0, h), p2(x1, h), z, clear, &[]);
                middle[i] = s;
                fits.push(Fit { name, storey: f, r: [x0, -h, x1, h], h: clear, out: [false; 4], ways: vec![(false, -h, (x0 + x1) / 2.0, 1.0)], bar: Vec::new(), bay: i });
            }
        }
        // Walls between two bays of the middle zone.
        for i in 1..n {
            let (p, q) = (&bays[i - 1], &bays[i]);
            if !p.has(f) || !q.has(f) {
                continue;
            }
            // Where the corridor steps out it passes the rooms before it.
            if q.lane() > p.lane() + 0.03 {
                let from = if p.mid == 0.0 { q.mid / 2.0 } else { p.lane() };
                for s in [-1.0, 1.0] {
                    thin(m, p2(x[i], s * from), p2(x[i], s * q.lane()), z, clear, &[]);
                }
            }
            if p.mid == 0.0 || q.mid == 0.0 {
                continue;
            }
            let h = max(p.mid, q.mid) / 2.0;
            if !core[i] {
                thin(m, p2(x[i], -h), p2(x[i], h), z, clear, &[]);
            }
        }

        // The rooms.
        for i in 0..n {
            let b = &bays[i];
            if !b.has(f) {
                continue;
            }
            for side in 0..2 {
                let u = map[f][side][i];
                if u == FREE || units[u].a != i {
                    continue;
                }
                let unit = units[u];
                let c = b.lane();
                let d = if side == 0 { b.south } else { b.north };
                let sign = if side == 0 { -1.0 } else { 1.0 };
                let y = |v: f64| sign * (c + v);
                let (x0, x1) = (x[unit.a], x[unit.b + 1]);
                let rect = |a: f64, b: f64, v0: f64, v1: f64| [a, min(y(v0), y(v1)), b, max(y(v0), y(v1))];
                let hall = if side == 0 { lane[i].0 } else { lane[i].1 };
                let out = |front: bool, w: bool, e: bool| if side == 0 { [front, e, false, w] } else { [false, e, front, w] };
                let ways_of = |q: f64| (false, y(0.0), q, 1.0);
                let bar: Vec<[f64; 4]> = columns_in(&posts, f, x0, x1, side);
                if unit.f < f {
                    // The upper half of a great room: a gallery looks down
                    // into it, and one steps onto it from the corridor.
                    let wide = loft(&unit, b);
                    if wide > 0.0 {
                        let r = rect(x0, x1, 0.0, wide);
                        let s = m.space("gallery", r[0], r[1], r[2], r[3], clear, 0.0, false);
                        let q = x0 + l / 2.0;
                        way(m, s, hall, q, y(0.0), 1.2);
                        thin(m, p2(x0, y(0.0)), p2(x1, y(0.0)), z, clear, &[door(q - x0, 1.2, 2.1)]);
                        let k = &KINS[unit.kin];
                        m.rail(if k.worth > 0.72 { Mat::Bronze } else { Mat::DarkMetal }, p2(x0 + 0.1, y(wide - 0.06)), p2(x1 - 0.1, y(wide - 0.06)), z, 1.1, 0.11);
                    } else {
                        thin(m, p2(x0, y(0.0)), p2(x1, y(0.0)), z, clear, &[]);
                    }
                    if has(unit.a as i64 - 1, f) {
                        thin(m, p2(x0, y(0.0)), p2(x0, y(d)), z, clear, &[]);
                    }
                    continue;
                }
                let west = !has(unit.a as i64 - 1, f);
                let east = !has(unit.b as i64 + 1, f);
                let mut opens: Vec<Open> = Vec::new();
                match unit.what {
                    Use::Room(name) => {
                        let h = if unit.high == 2 { clear + RISE } else { clear };
                        let r = rect(x0, x1, 0.0, d);
                        let s = m.space(name, r[0], r[1], r[2], r[3], h, load(name), lived(name));
                        let q = x0 + l / 2.0;
                        let wide = if unit.high == 2 || unit.b > unit.a { 1.5 } else { 1.0 };
                        way(m, s, hall, q, y(0.0), wide);
                        opens.push(door(q - x0, wide, 2.1));
                        let mut ways = vec![(false, y(0.0), q, wide)];
                        if x1 - x0 > 1.5 * l {
                            // A large room has a second way out.
                            let q = x1 - l / 2.0;
                            let hall = if side == 0 { lane[unit.b].0 } else { lane[unit.b].1 };
                            way(m, s, hall, q, y(0.0), 1.0);
                            opens.push(door(q - x0, 1.0, 2.1));
                            ways.push((false, y(0.0), q, 1.0));
                        }
                        face[u].push((x0, x1, s));
                        // Under a roof, or two storeys high, a room has a
                        // ceiling with a shape of its own.
                        let above = f + unit.high;
                        let bare = (unit.a..unit.b + 1).all(|j| !bays[j].has(above));
                        let mut h = h;
                        if unit.high == 2 || bare {
                            let v0 = if unit.high == 2 { loft(&unit, b) } else { 0.0 };
                            h = heaven(m, &KINS[unit.kin], rect(x0 + 0.08, x1 - 0.08, v0 + 0.08, d - 0.14), z, h, unit.high == 2, rng.below(6));
                        }
                        // The floor under a gallery stays free to walk.
                        let under = if unit.high == 2 { loft(&unit, b) } else { 0.0 };
                        for w in ways.iter_mut() {
                            w.1 = y(under);
                        }
                        fits.push(Fit { name, storey: f, r: rect(x0, x1, under, d), h, out: out(true, west, east), ways, bar, bay: i });
                    }
                    Use::Lobby => {
                        let name = if KINS[unit.kin].look == Look::Medieval { "gatehouse" } else { "lobby" };
                        let r = rect(x0, x1, 0.0, d);
                        let s = m.space(name, r[0], r[1], r[2], r[3], clear, 18.58, false);
                        let q = x0 + l / 2.0;
                        m.link(s, hall, q, y(0.0), 2.6);
                        opens.push(void(l / 2.0, 2.6, 0.0, 2.6, Top::Flat));
                        way(m, s, OUTSIDE, q, y(d), 1.5);
                        face[u].push((x0, x1, s));
                        fits.push(Fit { name, storey: f, r, h: clear, out: out(true, west, east), ways: vec![(false, y(0.0), q, 2.6), (false, y(d), q, 1.5)], bar, bay: i });
                    }
                    Use::Garage => {
                        let r = rect(x0, x1, 0.0, d);
                        let s = m.space("garage", r[0], r[1], r[2], r[3], clear, 18.58, false);
                        let q = x0 + l / 2.0;
                        way(m, s, hall, q, y(0.0), 1.0);
                        opens.push(door(l / 2.0, 1.0, 2.1));
                        face[u].push((x0, x1, s));
                        fits.push(Fit { name: "garage", storey: f, r, h: clear, out: out(true, west, east), ways: vec![(false, y(0.0), q, 1.0)], bar, bay: i });
                    }
                    Use::Pair(p, q) => {
                        let xm = (x0 + x1) / 2.0;
                        for (name, a, e, w0, e0) in [(p, x0, xm, west, false), (q, xm, x1, false, east)] {
                            let r = rect(a, e, 0.0, d);
                            let s = m.space(name, r[0], r[1], r[2], r[3], clear, load(name), true);
                            let at = (a + e) / 2.0;
                            way(m, s, hall, at, y(0.0), 1.0);
                            opens.push(door(at - x0, 1.0, 2.1));
                            face[u].push((a, e, s));
                            fits.push(Fit { name, storey: f, r, h: clear, out: out(true, w0, e0), ways: vec![ways_of(at)], bar: bar.clone(), bay: i });
                        }
                        thin(m, p2(xm, y(0.0)), p2(xm, y(d)), z, clear, &[]);
                    }
                    Use::Suite(bed, bath) => {
                        let deep = 2.3;
                        let (xa, xb) = (x0 + 2.1, x0 + 4.7);
                        let ri = rect(x0, xa, 0.0, deep);
                        let entry = m.space("hall", ri[0], ri[1], ri[2], ri[3], clear, 0.0, false);
                        let rb = rect(xa, xb, 0.0, deep);
                        let wet = m.space(bath, rb[0], rb[1], rb[2], rb[3], clear, 0.0, false);
                        let rw = rect(xb, x1, 0.0, deep);
                        let robe = m.space("wardrobe", rw[0], rw[1], rw[2], rw[3], clear, 0.0, false);
                        let r = rect(x0, x1, deep, d);
                        let s = m.space(bed, r[0], r[1], r[2], r[3], clear, 18.58, true);
                        let q = x0 + 1.4;
                        way(m, entry, hall, q, y(0.0), 0.95);
                        opens.push(door(q - x0, 0.95, 2.1));
                        way(m, s, entry, q, y(deep), 0.95);
                        way(m, wet, entry, xa, y(deep / 2.0), 0.92);
                        let qr = (xb + x1) / 2.0;
                        way(m, robe, s, qr, y(deep), 0.92);
                        thin(m, p2(x0, y(deep)), p2(x1, y(deep)), z, clear, &[door(q - x0, 0.95, 2.1), door(qr - x0, 0.92, 2.1)]);
                        thin(m, p2(xa, y(0.0)), p2(xa, y(deep)), z, clear, &[door(deep / 2.0, 0.92, 2.1)]);
                        thin(m, p2(xb, y(0.0)), p2(xb, y(deep)), z, clear, &[]);
                        face[u].push((x0, x1, s));
                        skip[u] = deep;
                        fits.push(Fit { name: bed, storey: f, r, h: clear, out: out(true, west, east), ways: vec![(false, y(deep), q, 0.95), (false, y(deep), qr, 0.92)], bar: bar.clone(), bay: i });
                        fits.push(Fit { name: bath, storey: f, r: rb, h: clear, out: [false; 4], ways: vec![(true, xa, y(deep / 2.0), 0.92)], bar: Vec::new(), bay: i });
                        fits.push(Fit { name: "wardrobe", storey: f, r: rw, h: clear, out: [false; 4], ways: vec![(false, y(deep), qr, 0.92)], bar, bay: i });
                    }
                    Use::Core => {
                        let r = [x0, c, x0 + SHAFT, c + d];
                        let s = m.space("exit stair", r[0], r[1], r[2], r[3], clear, 0.0, false);
                        m.spaces[s].exit = true;
                        way(m, hall, s, x0 + SHAFT / 2.0, c, 1.0);
                        opens.push(door(SHAFT / 2.0, 1.0, 2.1));
                        let xl = x0 + SHAFT + 0.05;
                        let xs = xl + LIFT + 0.05;
                        let st = m.space("store", xs, c, x1, c + d, clear, 27.9, false);
                        way(m, st, hall, (xs + x1) / 2.0, c, 0.95);
                        opens.push(door((xs + x1) / 2.0 - x0, 0.95, 2.1));
                        firm(m, p2(x0, c), p2(x0, c + d), z, clear, &[]);
                        firm(m, p2(x0 + SHAFT, c), p2(x0 + SHAFT, c + d), z, clear, &[]);
                        firm(m, p2(xs, c), p2(xs, c + d), z, clear, &[]);
                        m.lift(xl, c, z - if f > 0 { SLAB } else { 0.0 }, RISE, false, f == 0);
                        if b.has(f + 1) {
                            m.exit_stair(x0 + 0.2, c + 0.12, z, RISE, 1.2, false);
                        }
                        face[u].push((x0, x0 + SHAFT, s));
                        face[u].push((x0 + SHAFT, xs, NONE));
                        face[u].push((xs, x1, st));
                        fits.push(Fit { name: "store", storey: f, r: [xs, c, x1, c + d], h: clear, out: [false, east, true, false], ways: vec![(false, c, (xs + x1) / 2.0, 0.95)], bar, bay: i });
                    }
                }
                if unit.what == Use::Core {
                    // The lifts stand in the wall themselves.
                    let xl = SHAFT + 0.05;
                    let (a, e) = (opens[0], opens[1]);
                    thin(m, p2(x0, c), p2(x0 + xl, c), z, clear, &[a]);
                    thin(m, p2(x0 + xl + LIFT, c), p2(x1, c), z, clear, &[Open { u: e.u - xl - LIFT, ..e }]);
                } else {
                    thin(m, p2(x0, y(0.0)), p2(x1, y(0.0)), z, clear, &opens);
                }
                // The wall to the neighbour on the left. Cores bring their own.
                if has(unit.a as i64 - 1, f) && unit.what != Use::Core {
                    let p = &bays[unit.a - 1];
                    let e = min(d, if side == 0 { p.south + p.lane() - c } else { p.north + p.lane() - c });
                    // Rooms to live in open into one another, so that a
                    // storey is a chain of places and not a row of boxes.
                    let v = map[f][side][unit.a - 1];
                    let open = |k: Use| match k { Use::Room(a) => ["living room", "dining room", "kitchen diner", "library", "studio", "music room", "hearth room", "canteen", "triclinium", "gym", "solar"].contains(&a), _ => false };
                    let joined = v != FREE && units[v].f == f && open(units[v].what) && open(unit.what) && bays[unit.a].act == p.act && mag(b.lane() - p.lane()) < 1e-6 && (u + f) % 3 != 0;
                    if joined {
                        let w = min(e - 2.2, 3.4);
                        let mid = e * 0.55;
                        let (s, t) = (face[u][0].2, face[v][face[v].len() - 1].2);
                        m.link(s, t, x0, y(mid), w);
                        m.line(4, p2(x0, y(mid - w / 2.0)), p2(x0, y(mid + w / 2.0)), 0.0);
                        let k = &KINS[unit.kin];
                        thin(m, p2(x0, y(0.0)), p2(x0, y(e)), z, clear, &[void(mid, w, 0.0, 2.75, if k.win.4 == Top::Flat { Top::Flat } else { Top::Round })]);
                        for fit in fits.iter_mut() {
                            if fit.storey == f && (fit.bay == unit.a || fit.bay == units[v].a) && fit.r[1] * sign >= 0.0 && fit.r[3] * sign >= 0.0 && (mag(fit.r[0] - x0) < 0.01 || mag(fit.r[2] - x0) < 0.01) {
                                fit.ways.push((true, x0, y(mid), w));
                            }
                        }
                    } else if e > 0.2 {
                        thin(m, p2(x0, y(0.0)), p2(x0, y(e)), z, clear, &[]);
                    }
                }
            }
            // A bridge has rooms on one side and a wall of glass on the other.
            if b.north < 1.0 {
                let st = Style { bay: 2.4, ratio: 0.9, sill: 0.4, head: 2.9, ..b.style(f) };
                facade(m, &st, p2(x[i + 1], b.y1()), p2(x[i], b.y1()), z, RISE, &[(0.0, l, lane[i].1)], -1.0, 1, f + 1 == b.top, light);
            }
        }

        // Outside walls, long sides.
        for i in 0..n {
            let b = &bays[i];
            if !b.has(f) {
                continue;
            }
            let st = b.style(f);
            m.sash = KINS[b.wears(f)].sash;
            for side in 0..2 {
                let u = map[f][side][i];
                if u == FREE {
                    continue;
                }
                let yy = if side == 0 { b.y0() } else { b.y1() };
                let mut segs: Vec<(f64, f64, usize)> = Vec::new();
                for s in face[u].iter() {
                    let (a, e) = (max(s.0, x[i]), min(s.1, x[i + 1]));
                    if e - a > 0.05 {
                        segs.push((a - x[i], e - x[i], s.2));
                    }
                }
                if side == 1 {
                    segs = segs.iter().rev().map(|s| (l - s.1, l - s.0, s.2)).collect();
                }
                let (p, q) = if side == 0 { (p2(x[i], yy), p2(x[i + 1], yy)) } else { (p2(x[i + 1], yy), p2(x[i], yy)) };
                let what = units[u].what;
                if what == Use::Garage && f == 0 {
                    garage_door(m, &st, p, q, z, RISE);
                    m.spot("garage", p2((x[i] + x[i + 1]) / 2.0, yy), p2(0.0, -1.0));
                    continue;
                }
                let entry = if what == Use::Lobby && f == units[u].f { l / 2.0 } else { -1.0 };
                facade(m, &st, p, q, z, RISE, &segs, entry, f, f + 1 == b.top, light && f > 3);
                if entry > 0.0 {
                    m.spot(if doors == 0 { "door" } else { "side" }, p2((x[i] + x[i + 1]) / 2.0, yy), p2(0.0, -1.0));
                    doors += 1;
                    let form = acts[b.act].form;
                    if !(form == Form::Palace && acts[b.act].high > 2 && acts[b.act].bays % 2 == 1 && units[u].a > 2 && i + 3 < n && b.south > 8.5) {
                        porch(m, b, (x[i] + x[i + 1]) / 2.0, yy);
                    }
                }
            }
        }
        // Outside walls across the row, where the next bay is lower or less deep.
        for i in 0..n {
            let b = &bays[i];
            if !b.has(f) {
                continue;
            }
            let st = b.style(f);
            m.sash = KINS[b.wears(f)].sash;
            for (j, xe, east) in [(i as i64 - 1, x[i], false), (i as i64 + 1, x[i + 1], true)] {
                // What the wall passes, from south to north.
                let c = b.lane();
                let mut line: Vec<(f64, f64, usize)> = Vec::new();
                for side in 0..2 {
                    let u = map[f][side][i];
                    let d = if side == 0 { b.south } else { b.north };
                    if u == FREE {
                        continue;
                    }
                    let list = &face[u];
                    let id = if list.is_empty() { NONE } else if east { list[list.len() - 1].2 } else { list[0].2 };
                    let id = if units[u].what == Use::Core { NONE } else { id };
                    if side == 0 {
                        line.push((-c - d, -c - skip[u], id));
                        if skip[u] > 0.0 {
                            line.push((-c - skip[u], -c, NONE));
                        }
                        if b.mid > 0.0 {
                            line.push((-c, -b.mid / 2.0, lane[i].0));
                            line.push((-b.mid / 2.0, b.mid / 2.0, if core[i] && !east { stair[i] } else { middle[i] }));
                            line.push((b.mid / 2.0, c, lane[i].1));
                        } else {
                            line.push((-c, c, lane[i].0));
                        }
                    } else {
                        if skip[u] > 0.0 {
                            line.push((c, c + skip[u], NONE));
                        }
                        line.push((c + skip[u], c + d, id));
                    }
                }
                let cut = |line: &Vec<(f64, f64, usize)>, lo: f64, hi: f64| -> Vec<(f64, f64, usize)> {
                    line.iter().filter(|s| min(s.1, hi) - max(s.0, lo) > 0.02).map(|s| (max(s.0, lo) - lo, min(s.1, hi) - lo, s.2)).collect()
                };
                let mut pieces: Vec<(f64, f64)> = Vec::new();
                if !has(j, f) {
                    pieces.push((b.y0(), b.y1()));
                } else {
                    let o = &bays[j as usize];
                    if o.y0() - b.y0() > 0.05 {
                        pieces.push((b.y0(), o.y0()));
                    }
                    if b.y1() - o.y1() > 0.05 {
                        pieces.push((o.y1(), b.y1()));
                    }
                }
                for (lo, hi) in pieces {
                    let mut segs = cut(&line, lo, hi);
                    let whole = !has(j, f);
                    let mut entry = -1.0;
                    if f == 0 && whole {
                        // The corridor ends in a door to the open.
                        let y = if b.mid > 0.0 { -(b.mid + WAY) / 2.0 } else { 0.0 };
                        way(m, lane[i].0, OUTSIDE, xe, y, 1.05);
                        entry = y - lo;
                    }
                    let (p, q) = if east { (p2(xe, lo), p2(xe, hi)) } else { (p2(xe, hi), p2(xe, lo)) };
                    if !east {
                        let w = hi - lo;
                        segs = segs.iter().rev().map(|s| (w - s.1, w - s.0, s.2)).collect();
                        if entry > 0.0 {
                            entry = w - entry;
                        }
                    }
                    if hi - lo < 1.1 {
                        segs.clear();
                    }
                    facade(m, &st, p, q, z, RISE, &segs, entry, f, f + 1 == b.top, light && f > 3);
                }
            }
        }
    }
    m.lining = None;

    // Columns, from the ground to the highest floor that rests on them.
    for q in posts.iter() {
        let at = m.world(p2(q.x, q.y));
        for f in 0..q.top {
            m.storey = f as i32;
            m.stand_on(level(f));
            let mut side = max(0.3, 0.15 * root((q.top - f) as f64));
            for t in m.thick.iter() {
                if t.0 == f as i32 && dist2(t.1, at) < 0.45 {
                    side = max(side, t.2);
                }
            }
            let open = !q.of.iter().any(|i| bays[*i].has(f));
            m.el(Kind::Column, "column");
            let foot = if f == 0 { -0.4 } else { level(f) - if open { SLAB } else { 0.02 } };
            m.cube(if open { KINS[bays[q.of[0]].wears(f)].foot } else { Mat::Concrete }, q.x - side / 2.0, q.y - side / 2.0, foot, q.x + side / 2.0, q.y + side / 2.0, level(f + 1) - SLAB);
        }
    }

    ribs(m, bays, x, &level);
    let mut from = 0;
    for a in acts.iter() {
        if a.form == Form::Palace && a.bays % 2 == 1 && a.high > 2 {
            portico(m, &bays[from + a.bays / 2], x[from + a.bays / 2 - 1], x[from + a.bays / 2 + 2], &level);
        }
        from += a.bays;
    }
    let peak = tops(m, acts, bays, x, &level, rng);
    if acts.iter().any(|a| a.form == Form::Bridge) {
        belly(m, bays, x, &level);
    }
    tests(m, acts, bays, core, units, l);
    fit_out(m, bays, fits, &level, rng);
    m.axis = Vec::new();
    peak
}

/// Holes for the stair and the lifts of a core.
fn shafts(b: &Bay, x0: f64) -> Vec<[f64; 4]> {
    let c = if b.mid > 0.0 { -b.mid / 2.0 } else { b.lane() };
    let mut out = vec![[x0 + 0.15, c + 1.32, x0 + SHAFT - 0.13, c + 5.36]];
    out.push([x0 + SHAFT + 0.05, c, x0 + SHAFT + 0.05 + LIFT, c + 1.75]);
    if b.mid > 0.0 {
        out.push([x0 + SHAFT + 0.05, b.mid / 2.0 - 1.75, x0 + SHAFT + 0.05 + LIFT, b.mid / 2.0]);
    }
    out
}

struct Post {
    x: f64,
    y: f64,
    /// Bays that rest on it.
    of: Vec<usize>,
    top: usize,
}

/// Columns stand on the bay lines: at both fronts and along the corridors.
fn posts(bays: &Vec<Bay>, x: &Vec<f64>) -> Vec<Post> {
    let mut out: Vec<Post> = Vec::new();
    for j in 0..bays.len() + 1 {
        let mut here: Vec<Post> = Vec::new();
        for i in [j as i64 - 1, j as i64] {
            if i < 0 || i as usize >= bays.len() {
                continue;
            }
            let b = &bays[i as usize];
            let c = b.lane();
            let mut ys = vec![b.y0() + 0.42, -c - 0.3, c + if b.north > 1.0 { 0.3 } else { -0.42 }];
            if b.north > 1.0 {
                ys.push(b.y1() - 0.42);
            }
            // At the end of the row the column stands inside the wall.
            let xx = x[j] + if j == 0 { 0.42 } else if j == bays.len() { -0.42 } else { 0.0 };
            for y in ys {
                match here.iter_mut().find(|q| mag(q.y - y) < 0.9) {
                    Some(q) => {
                        q.of.push(i as usize);
                        q.top = q.top.max(b.top);
                    }
                    None => here.push(Post { x: xx, y, of: vec![i as usize], top: b.top }),
                }
            }
        }
        out.append(&mut here);
    }
    out
}

/// Floor that columns take from the rooms of a side.
fn columns_in(posts: &Vec<Post>, f: usize, x0: f64, x1: f64, side: usize) -> Vec<[f64; 4]> {
    let mut out = Vec::new();
    for q in posts.iter() {
        if f < q.top && q.x > x0 - 0.6 && q.x < x1 + 0.6 && (q.y < 0.0) == (side == 0) {
            let s = max(0.3, 0.15 * root((q.top - f) as f64)) / 2.0 + 0.05;
            out.push([q.x - s, q.y - s, q.x + s, q.y + s]);
        }
    }
    out
}

/// A roof over a front door, in the measure of its style.
fn porch(m: &mut Model, b: &Bay, x: f64, y: f64) {
    let k = &KINS[b.wears(0)];
    m.steps(if k.worth > 0.72 { Mat::Marble } else { Mat::Stone }, x - 1.6, x + 1.6, y - 0.18, 0.0, BASE, 0.34, 2);
    m.el(Kind::Ornament, "porch");
    let z = BASE + 2.75;
    if k.worth > 0.72 || k.look == Look::Gothic {
        for s in [-1.35, 1.35] {
            m.column(k.trim, x + s, y - 1.5, 0.0, z, 0.34, 1);
        }
        m.el(Kind::Ornament, "porch");
        m.cube(k.trim, x - 1.75, y - 1.9, z, x + 1.75, y - 0.17, z + 0.3);
    } else {
        m.cube(k.trim, x - 1.6, y - 1.5, z, x + 1.6, y - 0.17, z + 0.14);
    }
}

/// The great porch of a palace: columns two storeys high before the three
/// middle bays, with a pediment over them, and broad steps.
fn portico(m: &mut Model, b: &Bay, x0: f64, x1: f64, level: &dyn Fn(usize) -> f64) {
    let k = &KINS[b.wears(0)];
    let (y, z) = (b.y0() - 0.18, level(2) + 0.6);
    let out = y - 4.2;
    m.storey = 0;
    m.el(Kind::Slab, "porch floor");
    m.cube(Mat::Marble, x0 - 0.6, out - 0.7, -0.4, x1 + 0.6, y, BASE - 0.02);
    m.steps(Mat::Marble, x0 - 0.6, x1 + 0.6, out - 0.7, 0.0, BASE - 0.02, 0.36, 2);
    let n = 8;
    for i in 0..n {
        // The doors stand in the middle of the bays, and so does no column.
        let x = lerp(x0 + 0.5, x1 - 0.5, i as f64 / (n - 1) as f64);
        m.column(k.trim, x, out, BASE - 0.02, z, 0.95, 1);
    }
    m.el(Kind::Ornament, "entablature");
    m.cube(k.wall, x0 - 0.2, out - 0.55, z, x1 + 0.2, y, z + 0.9);
    m.cube(k.trim, x0 - 0.6, out - 0.95, z + 0.9, x1 + 0.6, y, z + 1.15);
    // The pediment.
    let (h, w) = ((x1 - x0) * 0.13, (x1 - x0) / 2.0 + 0.6);
    let c = (x0 + x1) / 2.0;
    let zz = z + 1.15;
    for (e, m0, d0) in [(0.5, k.wall, 0.0), (0.3, k.trim, 1.0)] {
        let front = out - e - d0 * 0.6;
        let back = if d0 > 0.0 { y } else { out + 0.3 };
        let low = if d0 > 0.0 { h } else { 0.0 };
        for s in [-1.0, 1.0] {
            // Half of the gable field, or one slope of its roof.
            let (p, q) = (c + s * w, c);
            let (za, zb) = (zz, zz + h);
            let t = if low > 0.0 { 0.28 } else { 0.0 };
            let f = |x: f64, y: f64, z: f64| p3(x, y, z);
            let (lo0, lo1) = if low > 0.0 { (za, zb) } else { (za, za) };
            let (l0, l1, h0, h1) = if s < 0.0 { (p, q, (lo0, za + t), (lo1, zb + t)) } else { (q, p, (lo1, zb + t), (lo0, za + t)) };
            m.hexa(m0, [
                f(l0, front, h0.0), f(l1, front, h1.0), f(l1, back, h1.0), f(l0, back, h0.0),
                f(l0, front, h0.1), f(l1, front, h1.1), f(l1, back, h1.1), f(l0, back, h0.1),
            ]);
        }
    }
}

/// The rib on every bay line. One rule for all styles: a fin of steel on the
/// tower grows deeper and broader until it is a buttress of the castle.
fn ribs(m: &mut Model, bays: &Vec<Bay>, x: &Vec<f64>, level: &dyn Fn(usize) -> f64) {
    let n = bays.len();
    for j in 0..n + 1 {
        for side in 0..2 {
            let near: Vec<usize> = [j as i64 - 1, j as i64].iter().filter(|i| **i >= 0 && (**i as usize) < n).map(|i| *i as usize).collect();
            // It stands on the deeper of the two bays.
            let at = |i: usize| if side == 0 { -bays[i].y0() } else { bays[i].y1() };
            let i = *near.iter().max_by(|a, b| at(**a).total_cmp(&at(**b)).then(bays[**a].top.cmp(&bays[**b].top))).unwrap();
            let b = &bays[i];
            let (w, d, up) = (b.mixed(&|k| k.rib.0), b.mixed(&|k| k.rib.1), b.mixed(&|k| k.rib.2));
            if w < 0.12 || d < 0.1 {
                continue;
            }
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let y = sign * (at(i) + 0.17);
            let xx = limit(x[j], x[0] + w / 2.0 - 0.18, x[n] - w / 2.0 + 0.18);
            for f in b.low..b.top {
                m.storey = f as i32;
                m.el(Kind::Ornament, "rib");
                let k = &KINS[b.wears(f)];
                // A buttress steps back as it rises, a fin does not.
                let heavy = limit((w - 0.3) / 0.5, 0.0, 1.0);
                let part = (f - b.low) as f64 / b.top as f64;
                let e = max(0.12, d * (1.0 - 0.6 * heavy * part));
                let foot = if f == 0 { -0.3 } else { level(f) };
                let head = level(f + 1) + if f + 1 == b.top { up } else { 0.0 };
                m.cube(if heavy > 0.3 { k.wall } else { k.trim }, xx - w / 2.0, min(y, y + sign * e), foot, xx + w / 2.0, max(y, y + sign * e), head);
                if f + 1 == b.top && up > 1.0 && w > 0.4 {
                    let r = w * 0.62;
                    let c = y + sign * e / 2.0;
                    m.lathe(k.trim, xx, c, &[(r, head), (r, head + 0.15), (0.02, head + 0.6 + up * 0.7)], 4, PI / 4.0, PI / 4.0 + TAU, 1);
                }
            }
        }
    }
}

/// Arches or haunches under a bridge, from column to column.
fn belly(m: &mut Model, bays: &Vec<Bay>, x: &Vec<f64>, level: &dyn Fn(usize) -> f64) {
    for (i, b) in bays.iter().enumerate() {
        if b.low == 0 {
            continue;
        }
        m.storey = b.low as i32;
        let k = &KINS[b.wears(b.low)];
        let deep = b.mixed(&|k| if k.win.4 == Top::Flat { 0.55 } else { 2.4 });
        let z = level(b.low) - SLAB;
        m.el(Kind::Beam, "arch under the bridge");
        for y in [b.y0() + 0.42, b.y1() - 0.42] {
            let n = 14;
            for q in 0..n {
                let h = |s: f64| {
                    let u = 2.0 * s - 1.0;
                    z - 0.25 - deep * (1.0 - root(max(0.0, 1.0 - u * u)))
                };
                let (s0, s1) = (q as f64 / n as f64, (q + 1) as f64 / n as f64);
                let (x0, x1) = (lerp(x[i], x[i + 1], s0), lerp(x[i], x[i + 1], s1));
                m.hexa(k.wall, [
                    p3(x0, y - 0.2, h(s0)), p3(x1, y - 0.2, h(s1)), p3(x1, y + 0.2, h(s1)), p3(x0, y + 0.2, h(s0)),
                    p3(x0, y - 0.2, z), p3(x1, y - 0.2, z), p3(x1, y + 0.2, z), p3(x0, y + 0.2, z),
                ]);
            }
        }
    }
}

/// Roofs, terraces and what crowns them. Gives back the highest point.
fn tops(m: &mut Model, acts: &Vec<Act>, bays: &Vec<Bay>, x: &Vec<f64>, level: &dyn Fn(usize) -> f64, rng: &mut Rng) -> f64 {
    let n = bays.len();
    let mut peak = 0.0;
    let mut i = 0;
    while i < n {
        // Bays of one height and one depth are covered together.
        let a = i;
        let b = bays[a];
        let alike = |j: usize| bays[j].top == b.top && bays[j].act == b.act && mag(bays[j].y0() - b.y0()) < 1e-6 && mag(bays[j].y1() - b.y1()) < 1e-6 && mag(bays[j].bend) < 1e-4 && mag(b.bend) < 1e-4;
        i += 1;
        while i < n && alike(i) {
            i += 1;
        }
        let e = i - 1;
        let z = level(b.top);
        m.storey = b.top as i32 - 1;
        let side = |j: i64| if j < 0 || j as usize >= n { 0 } else { bays[j as usize].top };
        let (l, r) = (side(a as i64 - 1), side(e as i64 + 1));
        let highest = l <= b.top && r <= b.top;
        let summit = l < b.top && r < b.top;
        let k = &KINS[b.wears(b.top - 1)];
        let (x0, x1, y0, y1) = (x[a], x[e + 1], b.y0(), b.y1());
        let palace = acts[b.act].form == Form::Palace;
        let long = e - a + 1 > 3;
        let crown = if b.low > 0 { FLAT } else if k.crown == DOME && long { HIP } else if palace && summit && k.crown == MANSARD && a > 1 && e + 2 < n { DOME } else { k.crown };
        peak = max(peak, z + 1.1);
        // Next to something taller the roof stops short of its wall, and a
        // gutter runs between them.
        let pitched = mag(b.bend) < 1e-4 && (summit && crown == SONG || [HIP, MANSARD, SPIRE].contains(&crown) && (e > a || summit));
        if pitched {
            let st = Style { wall: k.wall, trim: k.trim, cover: match crown {
                HIP => Cover::Hip(if k.wall == Mat::Timber { Mat::Slate } else { Mat::ClayTile }, 0.42),
                MANSARD => Cover::Mansard,
                SONG => Cover::Song,
                _ => Cover::Hip(Mat::Slate, 0.85),
            }, ..b.style(b.top - 1) };
            m.el(Kind::Roof, "roof slab");
            m.cube(Mat::Concrete, x0, y0, z - SLAB, x1, y1, z);
            let away = if crown == SONG { 0.0 } else { 0.95 };
            let (x2, x3) = (x0 + if l >= b.top { away } else { 0.0 }, x1 - if r >= b.top { away } else { 0.0 });
            peak = max(peak, put_roof(m, &st, x2, y0, x3, y1, z));
            if crown == SPIRE && summit {
                peak = max(peak, spire(m, k, (x0 + x1) / 2.0, 0.0, z + 2.0, min(x1 - x0, 7.0) * 0.32));
            }
            continue;
        }
        // A flat roof that people use, bay by bay so that it bends.
        for j in a..e + 1 {
            m.el(Kind::Roof, "roof terrace");
            m.cube(Mat::Concrete, x[j], y0, z - SLAB, x[j + 1], y1, z - 0.06);
            m.cube(if k.worth > 0.72 { Mat::Marble } else if j % 3 == 1 { Mat::Timber } else { Mat::Paving }, x[j], y0, z - 0.06, x[j + 1], y1, z);
            m.check("guard.height", 1.1, 1.067, false);
            let mut edges = vec![(p2(x[j], y0), p2(x[j + 1], y0)), (p2(x[j + 1], y1), p2(x[j], y1))];
            if j == a && l < b.top {
                edges.push((p2(x0, y1), p2(x0, y0)));
            }
            if j == e && r < b.top {
                edges.push((p2(x1, y0), p2(x1, y1)));
            }
            for (p, q) in edges {
                parapet(m, k, crown, p, q, z);
            }
            if crown == EAVES && highest && b.top > 1 {
                // A thin roof over part of it, on slender posts.
                m.el(Kind::Roof, "sun roof");
                m.cube(k.trim, x[j] - 0.2, y0 - 0.8, z + 2.9, x[j + 1] + 0.2, 0.8, z + 3.08);
                for (px, py) in [(x[j] + 0.5, y0 + 0.5), (x[j + 1] - 0.5, y0 + 0.5), (x[j] + 0.5, 0.4), (x[j + 1] - 0.5, 0.4)] {
                    m.cube(Mat::DarkMetal, px - 0.05, py - 0.05, z, px + 0.05, py + 0.05, z + 2.9);
                }
                peak = max(peak, z + 3.1);
            }
            // Planters, so that a terrace is a garden.
            if !(crown == MERLONS) && x[j + 1] - x[j] > 3.0 {
                let was = m.leaves;
                m.leaves = 300;
                m.el(Kind::Furniture, "planter");
                let yy = lerp(y0 + 1.6, y1 - 1.6, rng.unit());
                let xx = (x[j] + x[j + 1]) / 2.0;
                m.cube(Mat::Concrete, xx - 1.3, yy - 0.45, z, xx + 1.3, yy + 0.45, z + 0.45);
                m.shrub([xx - 1.2, yy - 0.4, xx + 1.2, yy + 0.4], z + 0.4, 0.8, 0.6, None, rng);
                m.leaves = was;
            }
        }
        if !highest {
            continue;
        }
        let (cx, wide) = ((x0 + x1) / 2.0, min(x1 - x0, y1 - y0));
        if crown == DOME && summit {
            let r = wide * 0.3;
            m.el(Kind::Wall, "drum");
            m.tube(k.wall, cx, 0.0, r - 0.3, r, z, z + r * 0.7, 32, 0.0, TAU);
            for q in 0..16 {
                let t = q as f64 / 16.0 * TAU;
                m.el(Kind::Ornament, "drum");
                m.drum(k.trim, cx + (r + 0.16) * cos(t), (r + 0.16) * sin(t), 0.17, z, z + r * 0.7, 10);
            }
            m.el(Kind::Ornament, "drum");
            m.tube(k.trim, cx, 0.0, r - 0.3, r + 0.42, z + r * 0.7, z + r * 0.7 + 0.35, 32, 0.0, TAU);
            let t = m.dome(if k.id == "moor" { Mat::GlazedTile } else { Mat::Bronze }, cx, 0.0, z + r * 0.7 + 0.35, r, if k.id == "moor" { 0.8 } else { 0.0 }, 40);
            peak = max(peak, spire(m, k, cx, 0.0, t - 0.1, 0.35));
        } else if crown == CROWN && summit && b.top > 8 {
            // The frame goes on above the last floor, and ends in a mast.
            m.el(Kind::Ornament, "crown");
            let up = 5.4;
            let cols = ((x1 - x0) / 1.8) as usize;
            for (yy, s) in [(y0 + 0.6, 1.0), (y1 - 0.6, -1.0)] {
                for q in 0..cols + 1 {
                    let xx = lerp(x0 + 0.6, x1 - 0.6, q as f64 / cols as f64);
                    m.bar(k.trim, p3(xx, yy, z), p3(xx, yy + s * 1.0, z + up), 0.16, 0.3);
                }
                m.cube(k.trim, x0 + 0.5, min(yy + s * 0.8, yy + s * 1.2), z + up - 0.2, x1 - 0.5, max(yy + s * 0.8, yy + s * 1.2), z + up + 0.15);
            }
            m.lathe(Mat::Steel, cx, 0.0, &[(0.7, z), (0.5, z + 7.0), (0.12, z + 9.0 + wide * 0.6), (0.02, z + 12.0 + wide * 0.6)], 12, 0.0, TAU, 1);
            peak = max(peak, z + 12.0 + wide * 0.6);
        } else if crown == MERLONS && summit {
            // Round towers stand at the corners of the high parts.
            for (xx, yy) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                let r = 2.1;
                let (px, py) = (xx, if yy < 0.0 { yy - r * 0.55 } else { yy + r * 0.55 });
                m.el(Kind::Ornament, "round tower");
                m.lathe(k.wall, px, py, &[(r * 1.12, -0.4), (r, 2.5), (r, z + 2.2), (r * 1.18, z + 2.9), (r * 1.18, z + 3.9), (r * 1.02, z + 3.9), (r * 1.02, z + 3.3), (0.0, z + 3.3)], 28, 0.0, TAU, 1);
                m.el(Kind::Roof, "tower roof");
                m.lathe(Mat::Slate, px, py, &[(r * 1.05, z + 3.5), (r * 0.5, z + 6.3), (0.03, z + 9.4)], 28, 0.0, TAU, 1);
                peak = max(peak, z + 9.4);
            }
        }
    }
    peak
}

fn spire(m: &mut Model, k: &Kin, x: f64, y: f64, z: f64, r: f64) -> f64 {
    m.el(Kind::Ornament, "lantern");
    m.lathe(k.trim, x, y, &[(r, z), (r, z + r * 2.4), (r * 1.2, z + r * 2.6), (r * 1.1, z + r * 2.9), (r * 0.4, z + r * 6.0), (0.02, z + r * 11.0)], 8, PI / 8.0, PI / 8.0 + TAU, 1);
    z + r * 11.0
}

/// The edge of a roof that people walk on.
fn parapet(m: &mut Model, k: &Kin, crown: u8, a: V2, b: V2, z: f64) {
    let l = along(a, b);
    if crown == EAVES || crown == CROWN || k.win.1 > 0.85 {
        m.el(Kind::Railing, "guard");
        m.block(k.wall, &l, 0.0, l.l, -0.18, 0.18, z - 0.02, z + 0.16);
        m.block(Mat::Glass, &l, 0.0, l.l, -0.012, 0.012, z + 0.16, z + 1.06);
        m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.03, 0.03, z + 1.06, z + 1.1);
        return;
    }
    m.el(Kind::Railing, "parapet");
    m.block(k.wall, &l, 0.0, l.l, -0.18, 0.18, z - 0.02, z + 1.1);
    if crown == MERLONS {
        let n = max(1.0, (l.l / 1.5).floor()) as usize;
        for i in 0..n {
            let u = l.l * (i as f64 + 0.5) / n as f64;
            m.block(k.wall, &l, u - 0.42, u + 0.42, -0.18, 0.18, z + 1.1, z + 1.95);
            m.block(k.trim, &l, u - 0.46, u + 0.46, -0.22, 0.22, z + 1.95, z + 2.03);
        }
        // Corbels carry the walk.
        for i in 0..(l.l / 0.75) as usize {
            let u = (i as f64 + 0.5) * 0.75;
            m.block(k.trim, &l, u - 0.12, u + 0.12, 0.18, 0.42, z - 0.55, z - 0.1);
        }
        m.block(k.wall, &l, 0.0, l.l, 0.18, 0.45, z - 0.1, z + 0.12);
    } else {
        m.block(k.trim, &l, 0.0, l.l, -0.24, 0.24, z + 1.1, z + 1.2);
    }
}

/// What somebody who lives or works there would ask.
fn tests(m: &mut Model, acts: &Vec<Act>, bays: &Vec<Bay>, core: &Vec<bool>, units: &Vec<Unit>, l: f64) {
    let n = bays.len();
    let mut list: Vec<(&str, bool)> = Vec::new();
    // Neighbours share a storey, and stairs join the storeys.
    let joined = (1..n).all(|i| bays[i].low.max(bays[i - 1].low) < bays[i].top.min(bays[i - 1].top));
    list.push(("One can walk indoors from the first room to the last", joined));
    let doors: Vec<usize> = units.iter().filter(|u| u.what == Use::Lobby).map(|u| u.a).collect();
    let near = (0..n).all(|i| bays[i].low > 0 || doors.iter().any(|d| mag(*d as f64 - i as f64) * l < 56.0));
    list.push(("A front door is within a minute's walk of every room on the ground", near));
    let lifts = (0..n).all(|i| bays[i].top == 1 || (0..n).any(|j| core[j] && bays[j].top >= bays[i].top && mag(j as f64 - i as f64) * l < 46.0));
    list.push(("Every upper room has a lift within 46 m", lifts));
    let soft = (1..n).all(|i| {
        let glass = |b: &Bay| b.mixed(&|k| k.win.1);
        mag(glass(&bays[i]) - glass(&bays[i - 1])) < 0.45
    });
    list.push(("No style ends in a hard cut", soft));
    let mut whole = 0.0;
    let mut hall = 0.0;
    for b in bays.iter() {
        let k = (b.top - b.low) as f64;
        whole += k * (b.y1() - b.y0());
        hall += k * if b.mid > 0.0 { 2.0 * WAY } else { WAY };
    }
    list.push(("Corridors take less than a quarter of the floor", hall < 0.25 * whole));
    let mut kinds: Vec<&str> = Vec::new();
    for u in units.iter() {
        let name = match u.what { Use::Room(a) | Use::Pair(a, _) | Use::Suite(a, _) => a, _ => continue };
        if !kinds.contains(&name) {
            kinds.push(name);
        }
    }
    list.push(("There are at least eight kinds of room", kinds.len() >= 8));
    list.push(("Every part has a great room of two storeys", acts.iter().enumerate().all(|(a, act)| act.form == Form::Bridge || act.high < 2 || units.iter().any(|u| u.high == 2 && bays[u.a].act == a))));
    let good = list.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, list.len());
    for t in list.iter() {
        if !t.1 {
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
    m.fact("Kinds of room", format!("{}", kinds.len()));
    m.fact("Bays", format!("{} of {} m, on one grid and one set of floors", n, l));
}

/// Furnishes the rooms. In a very large building every storey near the
/// ground and the top is furnished, and of the others every fourth.
fn fit_out(m: &mut Model, bays: &Vec<Bay>, fits: Vec<Fit>, level: &dyn Fn(usize) -> f64, rng: &mut Rng) {
    if m.bare {
        return;
    }
    let all = fits.len();
    let mut done = 0;
    for f in fits {
        let b = &bays[f.bay];
        let seen = f.storey < 3 || f.storey + 2 > b.top || f.storey % 5 == 0;
        if !seen || done > 240 {
            continue;
        }
        done += 1;
        let k = &KINS[b.wears(f.storey)];
        let mut room = Room::new(f.r, level(f.storey), f.h - 0.015, f.out, f.ways, k.look).worth(k.worth);
        for r in f.bar {
            room.bar_off(r);
        }
        let (p, q) = (&KINS[b.kin.0], &KINS[b.kin.1]);
        if b.t > 0.2 && b.t < 0.8 && p.look != q.look {
            // Between two styles the room itself is of both.
            room.mates = vec![(p.look, 1.0 - b.t), (q.look, b.t)];
        }
        m.storey = f.storey as i32;
        m.stand_on(level(f.storey));
        furnish(m, f.name, &mut room, rng);
    }
    m.fact("Rooms furnished", format!("{} of {}", done, all));
}
