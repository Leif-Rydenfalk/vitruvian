//! The general engine of design books.
//!
//! `book.rs` says that a building type is not a shape but a list of wishes.
//! This is the same idea carried further, so that any design, indoors or out,
//! can be written down and merged with another:
//!
//! - a rule is a **quantity measured on the model**, a range, a weight, a
//!   layer, a field over the plan where it is active, where else it can be
//!   met, its reason and its source;
//! - a book is a named list of rules;
//! - `merge` joins books by the eight points of `docs/design-rules.md` and
//!   writes down every decision it made and why;
//! - `beauty` measures the twelve rules of beauty on the finished model.
//!
//! Nothing here draws anything. The engine that reads a merged book and
//! builds from it is `park.rs`; the books themselves are in `parkbook.rs`.

use crate::math::*;
use crate::model::{Mat, Model, Verdict};

// ---------------------------------------------------------------- layers

/// Does it stand, does it drain, does the rider survive? Never bent.
pub const NATURE: u8 = 0;
/// Can people get out, not fall, not drown? Never bent.
pub const LAW: u8 = 1;
/// Can one find the way, see the child, change clothes, sit? Both are met.
pub const USE: u8 = 2;
/// Is it beautiful, and is it itself? This is what merges.
pub const DESIGN: u8 = 3;
pub const LAYERS: [&str; 4] = ["nature", "law", "use", "design"];

/// Chapters, which can carry weights of their own, as in `book.rs`.
pub const CHAPTERS: [&str; 4] = ["plan", "form", "water", "finish"];

// ----------------------------------------------------------------- fields

/// Where over the plan a rule is active. The engine gives each field a value
/// from 0 to 1 at a point, and the rule holds where that value reaches
/// `least`. This is how one book can rule the shore while another rules the
/// far side of the same hall.
pub const ANYWHERE: u8 = 0;
pub const AT_SHORE: u8 = 1;
pub const IN_WATER: u8 = 2;
pub const ON_LAND: u8 = 3;
pub const AT_WAY_IN: u8 = 4;
pub const UNDER_CROWN: u8 = 5;
pub const FAR_SIDE: u8 = 6;
pub const FIELDS: [&str; 7] = ["everywhere", "at the shore", "in the water", "on the land", "at the way in", "under the crown", "on the far side"];

#[derive(Clone, Copy)]
pub struct Field {
    pub kind: u8,
    pub least: f64,
}
pub const EVERYWHERE: Field = Field { kind: ANYWHERE, least: 0.0 };

// --------------------------------------------------------------- measures

/// Every quantity a rule can be about. Each one can be measured on a finished
/// model, which is what makes a rule a rule and not a wish.
pub const SPAN: usize = 0;
pub const LONG: usize = 1;
pub const RISE: usize = 2;
pub const BAY: usize = 3;
pub const SHELL: usize = 4;
pub const ROOFLIGHT: usize = 5;
pub const STRUCTSHOW: usize = 6;
pub const WATERSHARE: usize = 7;
pub const SHOREBOW: usize = 8;
pub const DEEP: usize = 9;
pub const SHALLOW: usize = 10;
pub const FLOORSLOPE: usize = 11;
pub const FAN: usize = 12;
pub const BODIES: usize = 13;
pub const WARMPOOLS: usize = 14;
pub const BEACHSHARE: usize = 15;
pub const ROWS: usize = 16;
pub const PATHWIND: usize = 17;
pub const HILL: usize = 18;
pub const ISLANDS: usize = 19;
pub const PLANTS: usize = 20;
pub const PLAYHIGH: usize = 21;
pub const PLAYDECKS: usize = 22;
pub const PLAYKIND: usize = 23;
pub const TOYS: usize = 24;
pub const TOYSTEP: usize = 25;
pub const TILE: usize = 26;
pub const ROUNDING: usize = 27;
pub const WALLART: usize = 28;
pub const LIGHTDAY: usize = 29;
pub const KERB: usize = 30;
pub const EDGEDEAD: usize = 31;
pub const COLOURS: usize = 32;
pub const DECK: usize = 33;
pub const EXITS: usize = 34;
pub const GUARD: usize = 35;
pub const REACH: usize = 36;
pub const SLIDES: usize = 37;
pub const PASSAGE: usize = 38;
pub const COUNT: usize = 39;

/// A quantity: its name, its unit, the layer it belongs to, its chapter,
/// whether it names a choice that may never be averaged, and where else the
/// same wish could be met instead.
pub struct Measure {
    pub name: &'static str,
    pub unit: &'static str,
    pub layer: u8,
    pub chapter: usize,
    /// A choice (a kind of roof, a kind of play structure). Half of one and
    /// half of another is nothing, so one side wins and the other moves.
    pub choice: bool,
    pub other: &'static [usize],
}

const fn q(name: &'static str, unit: &'static str, layer: u8, chapter: usize, choice: bool, other: &'static [usize]) -> Measure {
    Measure { name, unit, layer, chapter, choice, other }
}

pub const MEASURES: [Measure; COUNT] = [
    q("Free span of the main hall", "m", DESIGN, 1, false, &[]),
    q("Length against span", "ratio", DESIGN, 0, false, &[]),
    q("Height at the crown", "m", DESIGN, 1, false, &[SPAN]),
    q("Step between the frames", "m", DESIGN, 1, false, &[]),
    q("Kind of shell", "kind", DESIGN, 1, true, &[ROOFLIGHT, STRUCTSHOW]),
    q("Share of the roof that lets daylight in", "share", DESIGN, 2, false, &[LIGHTDAY, WALLART]),
    q("Structure that can be seen from inside", "share", DESIGN, 1, false, &[]),
    q("Share of the floor that is water", "share", DESIGN, 0, false, &[BODIES]),
    q("Bow of the shore", "1/100m", DESIGN, 0, false, &[]),
    q("Greatest depth of water", "m", LAW, 2, false, &[]),
    q("Depth at the shallow edge", "m", LAW, 2, false, &[]),
    q("Slope of the pool floor where it is shallow", "slope", LAW, 2, false, &[]),
    q("Wave pool opens like a fan", "ratio", DESIGN, 0, false, &[SHOREBOW]),
    q("Separate bodies of water", "", DESIGN, 0, false, &[]),
    q("Small warm pools", "", USE, 0, false, &[BODIES]),
    q("Share of the land that is beach", "share", DESIGN, 0, false, &[]),
    q("Rows of loungers along the shore", "", USE, 0, false, &[]),
    q("Walked way against the straight way", "ratio", DESIGN, 0, false, &[]),
    q("Height of the planted hill", "m", DESIGN, 1, false, &[PLANTS]),
    q("Islands in the water", "", DESIGN, 0, false, &[]),
    q("Plants for each 100 m2 of land", "", DESIGN, 3, false, &[]),
    q("Height of the play structure", "m", DESIGN, 1, false, &[]),
    q("Decks on the play structure", "", USE, 1, false, &[]),
    q("Kind of play structure", "kind", DESIGN, 1, true, &[PLAYHIGH, TOYS]),
    q("Things to touch for each 100 m2 of water", "", DESIGN, 0, false, &[]),
    q("Step between the things in the water", "m", USE, 0, false, &[]),
    q("Size of one tile", "m", DESIGN, 3, false, &[ROUNDING]),
    q("Radius of the inner corners", "m", DESIGN, 3, false, &[]),
    q("Share of the wall that is painted", "share", DESIGN, 3, false, &[]),
    q("Share of the light that is daylight", "share", DESIGN, 2, false, &[ROOFLIGHT]),
    q("Height of the kerb one can sit on", "m", USE, 3, false, &[]),
    q("Longest blank stretch of an edge", "m", DESIGN, 3, true, &[]),
    q("Strong colours", "", DESIGN, 3, false, &[]),
    q("Clear deck round the water", "m", LAW, 0, false, &[]),
    q("Ways out of the hall", "", LAW, 0, false, &[]),
    q("Height of the guards", "m", LAW, 0, false, &[]),
    q("Longest way to a way out", "m", LAW, 0, false, &[]),
    q("Slides that land in the water", "", USE, 1, false, &[]),
    q("Width of the way in", "m", LAW, 0, false, &[]),
];

/// Writes a value the way its unit wants to be read.
pub fn show(id: usize, lo: f64, hi: f64) -> String {
    let unit = MEASURES[id].unit;
    let one = |v: f64| {
        if unit == "share" {
            format!("{}%", (v * 100.0 + 0.5).floor() as i64)
        } else if unit == "kind" {
            format!("{}", (v + 0.5).floor() as i64)
        } else if unit.is_empty() {
            format!("{}", (v + 0.5).floor() as i64)
        } else {
            let t = (v * 100.0 + 0.5).floor() as i64;
            let s = if t % 100 == 0 {
                format!("{}", t / 100)
            } else if t % 10 == 0 {
                format!("{}.{}", t / 100, (t / 10) % 10)
            } else {
                format!("{}.{:02}", t / 100, t % 100)
            };
            if unit == "m" { format!("{} m", s) } else { s }
        }
    };
    if hi - lo < 1.0e-9 { one(lo) } else { format!("{} to {}", one(lo), one(hi)) }
}

// ----------------------------------------------------------------- rules

/// Where a rule comes from. A rule with a legal or engineering limit needs a
/// real source; the rest say honestly that they were read off a picture or
/// are ours.
#[derive(Clone, Copy, PartialEq)]
pub enum Origin {
    /// A code or a standard, named in `source`.
    Code,
    /// Measured on a real, named place.
    Measured,
    /// Read off one of the reference pictures. An estimate, and says so.
    Picture,
    /// Our own design habit, with no authority behind it.
    Ours,
}

pub struct Rule {
    pub what: usize,
    pub lo: f64,
    pub hi: f64,
    /// How much the design depends on it, from 0 to 1.
    pub weight: f64,
    /// Without it the design is no longer itself.
    pub heart: bool,
    pub field: Field,
    pub why: &'static str,
    pub from: Origin,
    pub source: &'static str,
}

pub const fn r(what: usize, lo: f64, hi: f64, weight: f64, why: &'static str) -> Rule {
    Rule { what, lo, hi, weight, heart: false, field: EVERYWHERE, why, from: Origin::Picture, source: "read off the reference picture, an estimate" }
}
/// The same, but this rule is one of the two or three without which the
/// design is not itself.
pub const fn heart(what: usize, lo: f64, hi: f64, why: &'static str) -> Rule {
    Rule { what, lo, hi, weight: 1.0, heart: true, field: EVERYWHERE, why, from: Origin::Picture, source: "read off the reference picture, an estimate" }
}
/// A rule that a code or a standard sets.
pub const fn law(what: usize, lo: f64, hi: f64, why: &'static str, source: &'static str) -> Rule {
    Rule { what, lo, hi, weight: 1.0, heart: false, field: EVERYWHERE, why, from: Origin::Code, source }
}
/// A rule taken from a published size of a real place.
pub const fn real(what: usize, lo: f64, hi: f64, weight: f64, why: &'static str, source: &'static str) -> Rule {
    Rule { what, lo, hi, weight, heart: false, field: EVERYWHERE, why, from: Origin::Measured, source }
}
/// Puts a rule on one part of the plan only.
pub const fn only(mut x: Rule, kind: u8, least: f64) -> Rule {
    x.field = Field { kind, least };
    x
}

/// Four colours and the share each takes: about 60, 30 and 10 percent, with
/// the strongest colour in the smallest share.
pub struct Palette {
    pub most: Mat,
    pub next: Mat,
    pub mark: Mat,
    pub water: Mat,
    pub shares: [f64; 3],
}

pub struct Book {
    pub id: &'static str,
    pub name: &'static str,
    /// The real place its numbers were calibrated on, and what is published
    /// about it. Never copied as a shape; only its sizes are used.
    pub after: &'static str,
    pub rules: &'static [Rule],
    pub palette: Palette,
}

impl Book {
    pub fn rule(&self, what: usize) -> Option<&Rule> {
        self.rules.iter().find(|x| x.what == what)
    }
    pub fn hearts(&self) -> Vec<&Rule> {
        self.rules.iter().filter(|x| x.heart).collect()
    }
}

// ----------------------------------------------------------------- merge

/// A merged book: the band each measure is allowed in, what each book on its
/// own would have chosen, and a readable report of every decision.
pub struct Merged {
    pub title: String,
    pub books: Vec<&'static Book>,
    pub weight: Vec<f64>,
    /// The band left after layers 1 to 3 have spoken.
    pub lo: [f64; COUNT],
    pub hi: [f64; COUNT],
    /// What each book would choose on its own, within that band.
    pub own: Vec<[f64; COUNT]>,
    /// The value at the mix as a whole.
    pub pick: [f64; COUNT],
    /// Which book chooses the main space and the structure.
    pub lead: usize,
    pub report: Vec<Verdict>,
    /// Set when two hearts contradict each other and neither can move.
    pub refused: Option<String>,
    pub field: Vec<(usize, Field, usize)>,
}

impl Merged {
    /// The value of a measure where the local mix of the books is `at`, one
    /// weight for each book. Numbers meet in between; choices never do.
    pub fn at(&self, what: usize, at: &[f64]) -> f64 {
        if MEASURES[what].choice {
            let mut best = 0;
            for i in 1..self.own.len() {
                if at.get(i).copied().unwrap_or(0.0) > at.get(best).copied().unwrap_or(0.0) {
                    best = i;
                }
            }
            return self.own[best][what];
        }
        let (mut s, mut n) = (0.0, 0.0);
        for i in 0..self.own.len() {
            let w = at.get(i).copied().unwrap_or(0.0);
            s += self.own[i][what] * w;
            n += w;
        }
        if n < 1.0e-9 {
            return self.pick[what];
        }
        limit(s / n, self.lo[what], self.hi[what])
    }
    pub fn v(&self, what: usize) -> f64 {
        self.pick[what]
    }
    pub fn n(&self, what: usize) -> usize {
        max(0.0, self.pick[what] + 0.5).floor() as usize
    }
    /// The local mix at a point, so that the change from one book to the
    /// other is gradual: it takes at least three bays to pass from one to the
    /// other, and a rule switches on where its weight passes a half.
    pub fn mix_at(&self, u: f64) -> Vec<f64> {
        let n = self.books.len();
        if n < 2 {
            return vec![1.0];
        }
        let mut out = vec![0.0; n];
        // The books are laid along the plan in their own order, each holding
        // a stretch as wide as its weight, with a soft edge between them.
        let total: f64 = self.weight.iter().sum();
        let (mut at, mut edge) = (0.0, Vec::new());
        for i in 0..n {
            edge.push((at, at + self.weight[i] / max(total, 1.0e-9)));
            at = edge[i].1;
        }
        let soft = 0.22;
        for i in 0..n {
            let (a, b) = edge[i];
            let v = smooth((u - (a - soft)) / (2.0 * soft)) * (1.0 - smooth((u - (b - soft)) / (2.0 * soft)));
            out[i] = max(v, 0.001);
        }
        out
    }
}

struct Ask {
    lo: f64,
    hi: f64,
    force: f64,
    book: usize,
    why: &'static str,
    heart: bool,
    field: Field,
    from: Origin,
    source: &'static str,
}

/// Reads `lagoon*3,tiled*2~finish*2`: books with a weight, and a weight for
/// one chapter of a book.
pub fn read(text: &str, books: &'static [Book]) -> Vec<(&'static Book, [f64; 4])> {
    let mut out: Vec<(&'static Book, [f64; 4])> = Vec::new();
    for one in text.split(',') {
        let mut bits = one.split('~');
        let head = bits.next().unwrap_or("").trim();
        let mut it = head.split('*');
        let id = it.next().unwrap_or("").trim();
        let k = limit(it.next().unwrap_or("1").parse::<f64>().unwrap_or(1.0), 0.02, 20.0);
        for b in books.iter() {
            if b.id == id && !out.iter().any(|p| p.0.id == id) && out.len() < 4 {
                let mut weight = [k; 4];
                for bit in bits.by_ref() {
                    let mut it = bit.split('*');
                    let name = it.next().unwrap_or("").trim();
                    let k = limit(it.next().unwrap_or("1").parse::<f64>().unwrap_or(1.0), 0.0, 20.0);
                    for c in 0..4 {
                        if CHAPTERS[c] == name {
                            weight[c] *= k;
                        }
                    }
                }
                out.push((b, weight));
                break;
            }
        }
    }
    out
}

fn note(report: &mut Vec<Verdict>, what: usize, kind: &'static str, asks: &[Ask], books: &[&'static Book], result: String) {
    let sides = asks
        .iter()
        .map(|a| (books[a.book].name.to_string(), show(what, a.lo, a.hi), a.why.to_string()))
        .collect();
    report.push(Verdict { rule: MEASURES[what].name.to_string(), kind, sides, result, built: String::new() });
}

/// Merges books by the eight points of `docs/design-rules.md`.
pub fn merge(text: &str, all: &'static [Book], rng: &mut Rng) -> Merged {
    let mut parts = read(text, all);
    if parts.is_empty() {
        parts = read(all[0].id, all);
    }
    let books: Vec<&'static Book> = parts.iter().map(|p| p.0).collect();
    let weight: Vec<f64> = parts.iter().map(|p| (p.1[0] + p.1[1] + p.1[2] + p.1[3]) / 4.0).collect();
    // 3. One leads: the book with the most weight chooses the main space and
    // the structure.
    let mut lead = 0;
    for i in 1..weight.len() {
        if weight[i] > weight[lead] {
            lead = i;
        }
    }
    let mut out = Merged {
        title: books.iter().map(|b| b.name.to_string()).collect::<Vec<_>>().join(" + "),
        books: books.clone(),
        weight: weight.clone(),
        lo: [0.0; COUNT],
        hi: [0.0; COUNT],
        own: vec![[0.0; COUNT]; books.len()],
        pick: [0.0; COUNT],
        lead,
        report: Vec::new(),
        refused: None,
        field: Vec::new(),
    };
    // Wishes that had to move, by the measure they went to.
    let mut moved: Vec<(usize, usize, f64, f64)> = Vec::new();
    for what in 0..COUNT {
        let m = &MEASURES[what];
        let mut asks: Vec<Ask> = Vec::new();
        for (i, p) in parts.iter().enumerate() {
            for x in p.0.rules.iter() {
                if x.what == what && p.1[m.chapter] > 0.0 {
                    asks.push(Ask {
                        lo: x.lo, hi: x.hi, force: x.weight * p.1[m.chapter] * if x.heart { 2.5 } else { 1.0 },
                        book: i, why: x.why, heart: x.heart, field: x.field, from: x.from, source: x.source,
                    });
                }
            }
        }
        // A rule that was moved here counts more: this is its last place.
        for v in moved.iter() {
            if v.0 == what {
                for a in asks.iter_mut() {
                    if a.book == v.1 {
                        a.force *= 1.6;
                        a.lo = max(a.lo, min(v.2, a.hi));
                    }
                }
            }
        }
        if asks.is_empty() {
            continue;
        }
        for a in asks.iter() {
            if a.field.kind != ANYWHERE {
                out.field.push((what, a.field, a.book));
            }
        }
        let (mut lo, mut hi) = (-1.0e9, 1.0e9);
        for a in asks.iter() {
            lo = max(lo, a.lo);
            hi = min(hi, a.hi);
        }
        let agree = lo <= hi + 1.0e-9;
        if agree {
            if asks.len() > 1 {
                // 7. Shared rules get stronger: what both books want becomes
                // the thread of the new design.
                note(&mut out.report, what, "kept, both wanted it", &asks, &books, format!("{}, which both books allow", show(what, lo, hi)));
            } else {
                note(&mut out.report, what, "kept", &asks, &books, format!("{}, nobody disagrees", show(what, lo, hi)));
            }
        } else if m.layer == NATURE || m.layer == LAW {
            // 1. Layers 1 to 3 are joined, not mixed. The stricter holds.
            let mut keep = 0;
            for i in 1..asks.len() {
                // For a limit, stricter is the narrower band on the safe side.
                if asks[i].hi < asks[keep].hi || (asks[i].hi <= asks[keep].hi && asks[i].lo > asks[keep].lo) {
                    keep = i;
                }
            }
            lo = asks[keep].lo;
            hi = asks[keep].hi;
            for a in asks.iter() {
                lo = max(lo, min(a.lo, hi));
            }
            note(&mut out.report, what, "the stricter holds", &asks, &books, format!("{}: this is a rule of {}, so it is joined and never mixed. {} is the stricter", show(what, lo, hi), LAYERS[m.layer as usize], books[asks[keep].book].name));
        } else if m.layer == USE {
            // 3. Both needs are met, by more space if need be.
            lo = asks.iter().fold(-1.0e9, |s, a| max(s, a.lo));
            hi = max(lo, asks.iter().fold(-1.0e9, |s, a| max(s, a.hi)));
            note(&mut out.report, what, "both met", &asks, &books, format!("{}: a rule of use, so the design grows until both are met", show(what, lo, hi)));
        } else {
            // Design. The strongest keeps the place.
            let mut top = 0;
            for i in 1..asks.len() {
                if asks[i].force > asks[top].force {
                    top = i;
                }
            }
            // 2. Two hearts that contradict and cannot move: refuse, and say why.
            let hearts: Vec<usize> = (0..asks.len()).filter(|i| asks[*i].heart).collect();
            let somewhere = m.other.iter().copied().find(|o| !books.iter().any(|b| b.rule(*o).map_or(false, |x| x.heart)));
            if hearts.len() > 1 && somewhere.is_none() {
                let text = format!(
                    "{} is the heart of {} ({}) and of {} ({}), the two wishes do not overlap, and there is no other place for either",
                    m.name, books[asks[hearts[0]].book].name, show(what, asks[hearts[0]].lo, asks[hearts[0]].hi),
                    books[asks[hearts[1]].book].name, show(what, asks[hearts[1]].lo, asks[hearts[1]].hi)
                );
                note(&mut out.report, what, "refused, because", &asks, &books, text.clone());
                out.refused = Some(text);
                lo = asks[top].lo;
                hi = asks[top].hi;
            } else if let Some(o) = somewhere.filter(|_| m.choice || hearts.len() == 1) {
                // 5. Choices are never averaged: one side wins here, the
                // other gets another place.
                lo = asks[top].lo;
                hi = asks[top].hi;
                let mut gone = String::new();
                for (i, a) in asks.iter().enumerate() {
                    if i != top && (a.lo > hi + 1.0e-9 || a.hi < lo - 1.0e-9) {
                        moved.push((o, a.book, a.lo, a.hi));
                        gone = if gone.is_empty() { books[a.book].name.to_string() } else { format!("{} and {}", gone, books[a.book].name) };
                    }
                }
                note(&mut out.report, what, "moved", &asks, &books, format!("{}. {} keeps this place; {} gets it in \"{}\"", show(what, lo, hi), books[asks[top].book].name, gone, MEASURES[o].name));
            } else {
                // 4. Numbers meet in between, by weight.
                let (mut s, mut n) = (0.0, 0.0);
                for a in asks.iter() {
                    let near = if a.lo > hi { a.lo } else if a.hi < lo { a.hi } else { (a.lo + a.hi) / 2.0 };
                    s += near * a.force;
                    n += a.force;
                }
                lo = s / max(n, 1.0e-9);
                hi = lo;
                note(&mut out.report, what, "met in between", &asks, &books, format!("{}, by weight", show(what, lo, lo)));
            }
        }
        out.lo[what] = lo;
        out.hi[what] = hi;
        out.pick[what] = if m.choice { asks.iter().fold((0.0, -1.0), |s, a| if a.force > s.1 { (a.lo, a.force) } else { s }).0 } else { rng.range(lo, hi) };
        // What each book would have chosen on its own, kept inside the band,
        // so that the change across the plan is gradual and not a jump.
        for (i, _) in parts.iter().enumerate() {
            let own = asks.iter().find(|a| a.book == i);
            out.own[i][what] = match own {
                Some(a) if m.choice => a.lo,
                Some(a) => limit((a.lo + a.hi) / 2.0, lo, hi),
                None => out.pick[what],
            };
        }
        // The source of a rule follows it into the report.
        if let Some(a) = asks.iter().find(|a| a.from == Origin::Code || a.from == Origin::Measured) {
            if let Some(v) = out.report.last_mut() {
                v.built = format!("source: {}", a.source);
            }
        }
    }
    out
}

// ---------------------------------------------------- the twelve of beauty

pub struct Score {
    pub n: usize,
    pub name: &'static str,
    /// What was measured, in the unit of the rule.
    pub value: f64,
    /// 0 to 1. Below 0.5 the rule is not kept.
    pub score: f64,
    pub why: String,
    /// False where the model gives nothing to measure, so no score is claimed.
    pub measured: bool,
}

pub const BEAUTY: [&str; 12] = [
    "One thing leads",
    "Three sizes",
    "A line that ties it together",
    "Rhythm, and one break in it",
    "Few materials, unequal shares",
    "Closed and open",
    "A back and a view",
    "Edges are alive",
    "Always something half hidden",
    "It says how it stands",
    "The hand and the eye",
    "Variation inside one family",
];

/// What the measuring needs besides the model itself.
pub struct Seen {
    /// The one line that should tie the design together, as a polyline.
    pub thread: Vec<V2>,
    /// Where people stand, for the rule of the hand and the eye.
    pub stands: Vec<V3>,
    /// Clear height at the way in and in the main space.
    pub low: f64,
    pub high: f64,
    /// Sizes of the parts of one family, for the last rule.
    pub family: Vec<f64>,
    /// Step between the frames, and where the step is broken.
    pub steps: Vec<f64>,
    /// Longest blank stretch of an edge, in metres.
    pub blank: f64,
    /// Share of the structure that can be seen from inside.
    pub shown: f64,
}

fn tri_area(p: &[f32], i: usize) -> f64 {
    let g = |k: usize| p3(p[i * 9 + k * 3] as f64, p[i * 9 + k * 3 + 1] as f64, p[i * 9 + k * 3 + 2] as f64);
    len(cross(sub(g(1), g(0)), sub(g(2), g(0)))) / 2.0
}

/// The surface each material covers, in square metres.
pub fn material_share(m: &Model) -> Vec<(Mat, f64)> {
    let mut out: Vec<(Mat, f64)> = Vec::new();
    for (i, b) in m.bufs.iter().enumerate() {
        let mut s = 0.0;
        for t in 0..b.pos.len() / 9 {
            s += tri_area(&b.pos, t);
        }
        if s > 1.0 {
            out.push((crate::model::MATS[i].0, s));
        }
    }
    for i in 1..out.len() {
        let mut j = i;
        while j > 0 && out[j - 1].1 < out[j].1 {
            out.swap(j - 1, j);
            j -= 1;
        }
    }
    out
}

/// Measures the twelve rules of beauty on a finished model.
pub fn beauty(m: &Model, s: &Seen) -> Vec<Score> {
    let mut out: Vec<Score> = Vec::new();
    let mut add = |n: usize, value: f64, score: f64, why: String, measured: bool| {
        out.push(Score { n, name: BEAUTY[n], value, score, why, measured });
    };
    // 1. One thing leads.
    let mut areas: Vec<f64> = m.spaces.iter().map(|q| q.area).collect();
    for i in 1..areas.len() {
        let mut j = i;
        while j > 0 && areas[j - 1] < areas[j] {
            areas.swap(j - 1, j);
            j -= 1;
        }
    }
    if areas.len() > 1 && areas[1] > 1.0 {
        let k = areas[0] / areas[1];
        add(0, k, limit(k / 1.6, 0.0, 1.0), format!("the largest space is {:.0} m2, the next {:.0} m2, which is {:.2} times", areas[0], areas[1], k), true);
    } else {
        add(0, 0.0, 0.0, "there is only one space to compare".to_string(), false);
    }
    // 2. Three sizes.
    let mut sizes: Vec<f64> = Vec::new();
    for e in m.elems.iter() {
        let mut b = [1.0e9, -1.0e9, 1.0e9, -1.0e9, 1.0e9, -1.0e9];
        for r in e.ranges.iter() {
            let p = &m.bufs[r.mat].pos;
            for v in r.start..r.start + r.count {
                for k in 0..3 {
                    b[k * 2] = min(b[k * 2], p[v * 3 + k] as f64);
                    b[k * 2 + 1] = max(b[k * 2 + 1], p[v * 3 + k] as f64);
                }
            }
        }
        if b[1] > b[0] {
            sizes.push(max(b[1] - b[0], max(b[3] - b[2], b[5] - b[4])));
        }
    }
    if sizes.len() > 8 {
        let big = sizes.iter().fold(0.0, |a: f64, b| max(a, *b));
        let (mut l, mut mid, mut small) = (0, 0, 0);
        for v in sizes.iter() {
            if *v > big * 0.3 {
                l += 1;
            } else if *v > big * 0.06 {
                mid += 1;
            } else {
                small += 1;
            }
        }
        let got = (l > 0) as usize + (mid > 0) as usize + (small > 0) as usize;
        add(1, got as f64, got as f64 / 3.0, format!("{} large, {} middle and {} small parts, of {} in all", l, mid, small, sizes.len()), true);
    } else {
        add(1, 0.0, 0.0, "too few parts to sort by size".to_string(), false);
    }
    // 3. A line that ties it together.
    if s.thread.len() > 2 {
        let mut long = 0.0;
        for i in 1..s.thread.len() {
            long += dist2(s.thread[i - 1], s.thread[i]);
        }
        let mut near = 0;
        for q in m.spaces.iter() {
            let c = p2((q.corners[0].x + q.corners[2].x) / 2.0, (q.corners[0].y + q.corners[2].y) / 2.0);
            let mut d = 1.0e9;
            for p in s.thread.iter() {
                d = min(d, dist2(c, *p));
            }
            if d < 40.0 {
                near += 1;
            }
        }
        let share = near as f64 / max(1.0, m.spaces.len() as f64);
        add(2, long, limit(share / 0.6, 0.0, 1.0), format!("one line {:.0} m long passes within 40 m of {} of {} spaces", long, near, m.spaces.len()), true);
    } else {
        add(2, 0.0, 0.0, "the design has no one line to follow".to_string(), false);
    }
    // 4. Rhythm, and one break in it.
    if s.steps.len() > 3 {
        let mean: f64 = s.steps.iter().sum::<f64>() / s.steps.len() as f64;
        let mut off = 0;
        let mut worst = 0.0;
        for v in s.steps.iter() {
            let d = max(*v - mean, mean - *v) / max(mean, 1.0e-6);
            if d > 0.2 {
                off += 1;
            }
            worst = max(worst, d);
        }
        let good = if off == 1 { 1.0 } else if off == 0 { 0.4 } else { limit(1.0 - (off - 1) as f64 * 0.3, 0.0, 1.0) };
        add(3, off as f64, good, format!("{} steps of about {:.1} m, {} of them broken, the worst by {:.0}%", s.steps.len(), mean, off, worst * 100.0), true);
    } else {
        add(3, 0.0, 0.0, "nothing repeats often enough to have a rhythm".to_string(), false);
    }
    // 5. Few materials, unequal shares.
    let mats = material_share(m);
    if mats.len() > 1 {
        let all: f64 = mats.iter().map(|q| q.1).sum();
        let a = mats[0].1 / all;
        let b = if mats.len() > 1 { mats[1].1 / all } else { 0.0 };
        let c = if mats.len() > 2 { mats[2].1 / all } else { 0.0 };
        let want = [0.6, 0.3, 0.1];
        let got = [a, b, c];
        let mut err = 0.0;
        for i in 0..3 {
            err += max(got[i] - want[i], want[i] - got[i]);
        }
        add(4, a, limit(1.0 - err * 1.4, 0.0, 1.0), format!("{} materials; the three largest take {:.0}, {:.0} and {:.0} percent against 60, 30 and 10", mats.len(), a * 100.0, b * 100.0, c * 100.0), true);
    } else {
        add(4, 0.0, 0.0, "one material only".to_string(), false);
    }
    // 6. Closed and open.
    if s.low > 0.1 && s.high > 0.1 {
        let k = s.high / s.low;
        add(5, k, limit(k / 2.0, 0.0, 1.0), format!("the way in is {:.1} m clear and the main space {:.0} m, which is {:.1} times", s.low, s.high, k), true);
    } else {
        add(5, 0.0, 0.0, "the heights of the way in and the main space were not recorded".to_string(), false);
    }
    // 7. A back and a view: seats with something solid behind them.
    add(6, 0.0, 0.0, "seats are not yet told apart from other furniture in the model".to_string(), false);
    // 8. Edges are alive.
    if s.blank > 0.0 {
        add(7, s.blank, limit((12.0 - s.blank) / 4.0, 0.0, 1.0), format!("the longest blank stretch of an edge is {:.1} m, and the rule asks for at most 8 m", s.blank), true);
    } else {
        add(7, 0.0, 0.0, "no edge was followed".to_string(), false);
    }
    // 9. Always something half hidden.
    add(8, 0.0, 0.0, "what can be seen from where is not measured yet; it needs a view test".to_string(), false);
    // 10. It says how it stands.
    if s.shown > 0.0 {
        add(9, s.shown, limit(s.shown / 0.7, 0.0, 1.0), format!("{:.0} percent of the structure stands in the open air of the hall", s.shown * 100.0), true);
    } else {
        add(9, 0.0, 0.0, "the structure was not counted".to_string(), false);
    }
    // 11. The hand and the eye.
    if !s.stands.is_empty() {
        let mut small = 0;
        for e in m.elems.iter() {
            let mut b = [1.0e9, -1.0e9, 1.0e9, -1.0e9, 1.0e9, -1.0e9];
            for r in e.ranges.iter() {
                let p = &m.bufs[r.mat].pos;
                for v in r.start..r.start + r.count {
                    for k in 0..3 {
                        b[k * 2] = min(b[k * 2], p[v * 3 + k] as f64);
                        b[k * 2 + 1] = max(b[k * 2 + 1], p[v * 3 + k] as f64);
                    }
                }
            }
            if b[1] <= b[0] {
                continue;
            }
            let size = max(b[1] - b[0], max(b[3] - b[2], b[5] - b[4]));
            if size > 0.1 {
                continue;
            }
            let c = p2((b[0] + b[1]) / 2.0, (b[2] + b[3]) / 2.0);
            if s.stands.iter().any(|q| dist2(p2(q.x, q.y), c) < 3.0) {
                small += 1;
            }
        }
        add(10, small as f64, limit(small as f64 / max(1.0, s.stands.len() as f64 * 0.5), 0.0, 1.0), format!("{} parts smaller than 10 cm stand within 3 m of the {} places a person stands", small, s.stands.len()), true);
    } else {
        add(10, 0.0, 0.0, "no place a person stands was recorded".to_string(), false);
    }
    // 12. Variation inside one family.
    if s.family.len() > 2 {
        let mean: f64 = s.family.iter().sum::<f64>() / s.family.len() as f64;
        let mut spread = 0.0;
        let mut same = 0;
        for (i, a) in s.family.iter().enumerate() {
            spread = max(spread, max(*a - mean, mean - *a));
            for b in s.family.iter().skip(i + 1) {
                if max(*a - *b, *b - *a) < 0.01 * mean {
                    same += 1;
                }
            }
        }
        let k = spread / max(mean, 1.0e-6);
        add(11, k, limit(k / 0.25, 0.0, 1.0) * if same > 0 { 0.6 } else { 1.0 }, format!("{} of one family, spread {:.0} percent about the mean, {} pairs alike", s.family.len(), k * 100.0, same), true);
    } else {
        add(11, 0.0, 0.0, "no family of parts was recorded".to_string(), false);
    }
    out
}

/// The twelve, written for the facts of a model.
pub fn beauty_line(scores: &[Score]) -> String {
    let good = scores.iter().filter(|s| s.measured && s.score >= 0.5).count();
    let said = scores.iter().filter(|s| s.measured).count();
    let mut text = format!("{} of {} measured rules of beauty kept, {} not measured", good, said, scores.len() - said);
    for s in scores.iter() {
        if s.measured && s.score < 0.5 {
            text.push_str(&format!("; not kept: {} ({})", s.name, s.why));
        }
    }
    text
}
