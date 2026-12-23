//! Works of art as books of rules, and the ways to merge them in space.
//!
//! A picture is not copied here. Each book says what a kind of art does to a
//! body: how often it folds, how far it twists, where it swells, what grows on
//! its skin, and why. The rules are functions of the angle around a building
//! and the height in it, so floors, rooms and stairs follow them.
//!
//! Books can be merged in seven ways. `together` settles every rule into one
//! value, as building types do. The other six keep each book whole and give it
//! a place: one above the other, side by side, in strands, in patches, one
//! around the other, or one growing out of the other. Towers after real works
//! can take part too, for they are functions of the same two things.

use crate::examples;
use crate::math::*;
use crate::model::{Mat, Verdict};
use crate::moves;

pub const LOBES: usize = 0;
pub const DEPTH: usize = 1;
pub const TWIST: usize = 2;
pub const SWAY: usize = 3;
pub const WAIST: usize = 4;
pub const BELLY: usize = 5;
pub const TAPER: usize = 6;
pub const FLARE: usize = 7;
pub const RIBS: usize = 8;
pub const RIBDEEP: usize = 9;
pub const WEAVE: usize = 10;
pub const RIPPLE: usize = 11;
pub const WAVES: usize = 12;
pub const GLASS: usize = 13;
pub const POINT: usize = 14;
pub const SCALE: usize = 15;
pub const ROOT: usize = 16;
pub const BLOOM: usize = 17;
pub const COUNT: usize = 18;

/// Name, unit and what it is when nobody wishes for it.
pub const FORMS: [(&str, &str, f64); COUNT] = [
    ("Folds around the body", "", 0.0), ("Depth of the folds", "share", 0.0), ("Turns on the way up", "turns", 0.0), ("Sway of the body", "share", 0.0),
    ("Narrow waist", "share", 0.0), ("Swelling body", "share", 0.0), ("Thinner towards the top", "share", 0.1), ("Wider at the foot", "share", 0.0),
    ("Ribs", "", 0.0), ("Depth of the ribs", "m", 0.4), ("Ribs that cross", "turns", 0.0), ("Waves in the floor edges", "m", 0.1),
    ("Waves around a floor", "", 0.0), ("Glass in the skin", "share", 0.6), ("Pointed top", "share", 0.3), ("Scales and mosaic", "share", 0.0),
    ("Roots that reach out", "m", 0.0), ("Top that opens like a flower", "share", 0.0),
];

pub struct Ask {
    pub id: usize,
    pub lo: f64,
    pub hi: f64,
    pub need: f64,
    pub why: &'static str,
}

pub struct Piece {
    pub id: &'static str,
    pub name: &'static str,
    pub asks: &'static [Ask],
    /// Wall, trim and accent.
    pub mats: [Mat; 3],
}

const fn a(id: usize, lo: f64, hi: f64, need: f64, why: &'static str) -> Ask {
    Ask { id, lo, hi, need, why }
}

pub const PIECES: &[Piece] = &[
    Piece { id: "rose-window", name: "Gothic rose window", mats: [Mat::Stone, Mat::Slate, Mat::Bronze], asks: &[
        a(LOBES, 8.0, 12.0, 1.0, "a wheel of equal petals"), a(DEPTH, 0.18, 0.3, 0.8, "stone is cut away until only lines carry"), a(TAPER, 0.22, 0.4, 0.7, "weight goes down, the eye goes up"),
        a(RIBS, 16.0, 24.0, 1.0, "every load has its own line"), a(RIBDEEP, 0.7, 1.1, 0.8, "shadow makes a line visible"), a(GLASS, 0.5, 0.75, 0.6, "walls of coloured light"),
        a(POINT, 0.9, 1.0, 1.0, "everything ends in a point"), a(ROOT, 6.0, 10.0, 0.9, "buttresses carry the thrust to the ground"), a(FLARE, 0.09, 0.22, 0.4, "a broad foot"),
    ] },
    Piece { id: "whiplash", name: "Art Nouveau whiplash line", mats: [Mat::Limestone, Mat::GlazedTile, Mat::Bronze], asks: &[
        a(LOBES, 3.0, 5.0, 0.6, "a stem has few sides"), a(DEPTH, 0.18, 0.32, 0.6, "folds as soft as cloth"), a(TWIST, 0.23, 0.52, 0.8, "a line that swings back on itself"),
        a(SWAY, 0.21, 0.38, 0.9, "nothing that grows is straight"), a(WAIST, 0.13, 0.26, 0.6, "thin where it bends"), a(RIBS, 9.0, 14.0, 0.7, "tendrils"), a(RIBDEEP, 0.5, 0.8, 0.5, "round as a branch"),
        a(RIPPLE, 0.8, 1.5, 0.8, "balconies like leaves"), a(WAVES, 3.0, 5.0, 0.6, "one long wave"), a(BLOOM, 0.7, 1.0, 0.8, "a stem ends in a flower"), a(ROOT, 4.0, 7.0, 0.6, "roots"), a(GLASS, 0.55, 0.75, 0.4, "light through leaves"),
    ] },
    Piece { id: "great-wave", name: "Great wave", mats: [Mat::Whitewash, Mat::Titanium, Mat::GlazedTile], asks: &[
        a(LOBES, 2.0, 3.0, 0.8, "a crest and a trough"), a(DEPTH, 0.28, 0.42, 0.8, "deep water moves deep"), a(TWIST, 0.4, 0.69, 0.7, "it curls over"), a(SWAY, 0.29, 0.42, 1.0, "caught just before it falls"),
        a(FLARE, 0.22, 0.45, 0.5, "it draws up the sea"), a(RIPPLE, 1.6, 2.6, 1.0, "claws of foam"), a(WAVES, 7.0, 11.0, 0.8, "many small waves on the big one"), a(GLASS, 0.6, 0.85, 0.5, "water is clear"), a(POINT, 0.3, 0.5, 0.4, "a crest"),
    ] },
    Piece { id: "starry-night", name: "Starry night", mats: [Mat::Titanium, Mat::DarkMetal, Mat::Gold], asks: &[
        a(LOBES, 5.0, 7.0, 0.6, "one stroke beside another"), a(DEPTH, 0.12, 0.23, 0.6, "thick paint"), a(TWIST, 0.92, 1.49, 1.0, "the sky turns"), a(BELLY, 0.19, 0.36, 0.5, "swirls swell"),
        a(RIBS, 18.0, 28.0, 0.8, "strokes that follow the swirl"), a(RIBDEEP, 0.4, 0.6, 0.5, "the depth of a brush"), a(RIPPLE, 0.4, 0.9, 0.5, "nothing holds still"), a(WAVES, 6.0, 9.0, 0.4, "strokes"),
        a(SCALE, 0.12, 0.22, 0.7, "yellow lights in the dark"), a(POINT, 0.7, 1.0, 0.6, "a cypress"), a(GLASS, 0.45, 0.65, 0.4, "night"),
    ] },
    Piece { id: "kiss", name: "Golden mosaic", mats: [Mat::Mosaic, Mat::Gold, Mat::Gold], asks: &[
        a(LOBES, 0.0, 2.0, 0.3, "one cloak around two bodies"), a(BELLY, 0.15, 0.34, 0.7, "a cloak that falls"), a(TAPER, 0.3, 0.45, 0.8, "two heads at the top"), a(SCALE, 0.5, 0.75, 1.0, "small pieces, each with its own light"),
        a(GLASS, 0.3, 0.45, 0.7, "ornament covers most of it"), a(RIPPLE, 0.1, 0.3, 0.3, "a quiet edge"), a(POINT, 0.1, 0.3, 0.4, "a round head"),
    ] },
    Piece { id: "bones", name: "Bones and shells", mats: [Mat::Limestone, Mat::Whitewash, Mat::GlazedTile], asks: &[
        a(LOBES, 5.0, 7.0, 0.6, "a bone is ridged where muscles hold"), a(DEPTH, 0.16, 0.28, 0.7, "no flat side"), a(WAIST, 0.26, 0.42, 1.0, "thin where little bends it"), a(FLARE, 0.27, 0.5, 0.9, "wide at the joint"),
        a(RIBS, 6.0, 9.0, 0.7, "few and strong"), a(RIBDEEP, 0.9, 1.4, 0.8, "thick where the load is"), a(RIPPLE, 0.6, 1.2, 0.6, "openings like eyes"), a(WAVES, 5.0, 8.0, 0.5, "one eye beside another"),
        a(ROOT, 5.0, 9.0, 0.8, "feet"), a(SCALE, 0.1, 0.25, 0.4, "broken tiles"), a(GLASS, 0.45, 0.65, 0.4, "round openings"),
    ] },
    Piece { id: "coral", name: "Coral", mats: [Mat::Whitewash, Mat::ClayTile, Mat::Bronze], asks: &[
        a(LOBES, 6.0, 9.0, 0.8, "polyps beside polyps"), a(DEPTH, 0.25, 0.42, 1.0, "as much surface as it can get"), a(TWIST, 0.06, 0.17, 0.4, "it turns to the light"), a(FLARE, 0.18, 0.36, 0.5, "it holds on to the rock"),
        a(RIPPLE, 1.0, 1.9, 0.8, "frilled edges"), a(WAVES, 9.0, 14.0, 0.8, "many small frills"), a(BLOOM, 0.8, 1.0, 1.0, "it opens to feed"), a(SCALE, 0.08, 0.16, 0.4, "pores"), a(GLASS, 0.55, 0.75, 0.4, "light feeds it"),
    ] },
    Piece { id: "arabesque", name: "Star arabesque", mats: [Mat::GlazedTile, Mat::Marble, Mat::Gold], asks: &[
        a(LOBES, 8.0, 8.0, 0.9, "the eight-pointed star"), a(DEPTH, 0.14, 0.23, 0.7, "two squares, one turned"), a(TWIST, 0.11, 0.29, 0.5, "the star turns as it rises"), a(RIBS, 16.0, 16.0, 0.8, "lines from star to star"),
        a(RIBDEEP, 0.3, 0.5, 0.5, "a carved screen"), a(WEAVE, 0.5, 0.8, 1.0, "lines pass over and under without end"), a(SCALE, 0.25, 0.4, 0.7, "tiles"), a(GLASS, 0.4, 0.6, 0.5, "a screen gives shade"), a(POINT, 0.45, 0.65, 0.6, "a pointed dome"),
    ] },
    Piece { id: "circuit", name: "High-tech machine", mats: [Mat::DarkMetal, Mat::Steel, Mat::RedPaint], asks: &[
        a(LOBES, 3.0, 6.0, 0.4, "parts that plug in"), a(DEPTH, 0.05, 0.14, 0.4, "flush"), a(TAPER, 0.1, 0.3, 0.4, "thin where the wind is strong"), a(RIBS, 12.0, 24.0, 0.9, "the frame stands outside"),
        a(RIBDEEP, 0.8, 1.3, 0.8, "pipes you can read"), a(WEAVE, 0.3, 0.6, 0.7, "braces instead of walls"), a(GLASS, 0.85, 0.97, 1.0, "nothing to hide"), a(RIPPLE, 0.2, 0.4, 0.3, "gangways"), a(POINT, 0.5, 0.95, 0.4, "a mast"),
    ] },
    Piece { id: "speed", name: "Futurist speed", mats: [Mat::Bronze, Mat::Titanium, Mat::Gold], asks: &[
        a(LOBES, 2.0, 4.0, 0.7, "wings that trail behind"), a(DEPTH, 0.32, 0.42, 0.9, "the air cuts into the body"), a(TWIST, 0.17, 0.34, 0.6, "one stride"), a(SWAY, 0.25, 0.42, 0.9, "it leans into its way"),
        a(WAIST, 0.16, 0.32, 0.6, "between two steps"), a(FLARE, 0.18, 0.36, 0.4, "a foot that pushes off"), a(GLASS, 0.6, 0.8, 0.5, "motion is clear"), a(RIPPLE, 0.3, 0.8, 0.4, "a wake"), a(WAVES, 2.0, 4.0, 0.4, "a wake"),
    ] },
    Piece { id: "op-waves", name: "Op art waves", mats: [Mat::Whitewash, Mat::DarkMetal, Mat::DarkMetal], asks: &[
        a(LOBES, 0.0, 0.0, 0.5, "a calm body lets the lines move"), a(RIPPLE, 2.0, 3.0, 1.0, "lines that seem to move"), a(WAVES, 4.0, 7.0, 1.0, "the same wave, a little later on each floor"), a(GLASS, 0.7, 0.9, 0.5, "black behind white"), a(POINT, 0.0, 0.2, 0.3, "no end"), a(TAPER, 0.0, 0.1, 0.4, "no end"),
    ] },
    Piece { id: "nautilus", name: "Nautilus", mats: [Mat::Marble, Mat::Limestone, Mat::Bronze], asks: &[
        a(LOBES, 1.0, 2.0, 0.6, "one arm that keeps growing"), a(DEPTH, 0.25, 0.39, 0.7, "each room larger than the last"), a(TWIST, 1.38, 2.0, 1.0, "the same turn again and again"), a(TAPER, 0.35, 0.5, 0.9, "each turn smaller by the same share"),
        a(RIBS, 14.0, 21.0, 0.6, "a wall for each season"), a(RIBDEEP, 0.4, 0.6, 0.4, "thin shell"), a(FLARE, 0.18, 0.36, 0.4, "the open mouth"), a(GLASS, 0.5, 0.7, 0.4, "pearl"), a(POINT, 0.6, 0.8, 0.5, "the first room"),
    ] },
];

/// The ways to merge, and what each does to a rule that two books disagree on.
pub const WAYS: [(&str, &str, &str); 7] = [
    ("together", "Every rule becomes one rule", ""),
    ("rise", "One turns into the other on the way up", "each keeps its own rule at its own height"),
    ("sides", "Each has its own side", "each keeps its own rule on its own side"),
    ("strands", "Wound around each other", "each keeps its own rule on its own strand"),
    ("patches", "Grown together in patches", "each keeps its own rule in its own patches"),
    ("around", "One is the skeleton, the other the body in it", "the first keeps its rule outside, the others inside"),
    ("graft", "One grows out of the other", "the first keeps its rule below the graft, the others above"),
];

#[derive(Clone)]
pub struct Layer {
    pub name: String,
    pub v: [f64; COUNT],
    pub mats: [Mat; 3],
    pub weight: f64,
    pub phase: f64,
    /// A tower after a real work: its moves and proportions.
    work: Option<(moves::Pick, [f64; 12])>,
}

/// A body made of one or more layers.
#[derive(Clone)]
pub struct Field {
    pub layers: Vec<Layer>,
    pub way: usize,
    pub seed: u64,
    phase: f64,
    /// Makes the floor area the same for every design.
    even: f64,
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}
fn part(x: f64) -> f64 {
    x - x.floor()
}

impl Layer {
    pub fn r(&self, a: f64, t: f64) -> f64 {
        if let Some((pick, k)) = &self.work {
            let a = moves::wrap(a - moves::turned(pick[moves::MOTION], t, t * 60.0, 60.0, k));
            return moves::outline(pick[moves::PLAN], a, t, k) * moves::rise(pick[moves::RISE], t, k) * moves::ridges(pick[moves::MOTION], a, t, k);
        }
        let v = &self.v;
        let n = (v[LOBES] + 0.5).floor();
        let x = n * (a - self.phase - TAU * v[TWIST] * t);
        // Round waves, or petals that meet in a cusp.
        let fold = lerp(0.5 + 0.5 * cos(x), size_of(cos(x * 0.5)), smooth(v[POINT] * 1.6 - 0.4));
        let s = 1.0 - t;
        let body = (1.0 - v[TAPER] * (0.5 * t + 0.5 * t * t)) * (1.0 - v[WAIST] * sin(PI * t)) * (1.0 + v[BELLY] * sin(PI * min(1.0, t * 1.15))) * (1.0 + v[FLARE] * s * s * s * s * s);
        body * (1.0 - v[DEPTH] * if n > 0.0 { 1.0 - fold } else { 0.0 })
    }
    /// How far the body has moved sideways, in radii.
    pub fn centre(&self, t: f64) -> V2 {
        if let Some((pick, k)) = &self.work {
            return moves::travel(pick[moves::MOTION], t, t * 60.0, k);
        }
        let s = self.v[SWAY] * sin(PI * 1.5 * t);
        p2(s * cos(self.phase), s * sin(self.phase))
    }
}

/// Shares of a line from 0 to 1, with soft borders. `ring` joins its ends.
fn shares(layers: &Vec<Layer>, s: f64, soft: f64, ring: bool) -> [f64; 6] {
    let mut out = [0.0; 6];
    let mut all = 0.0;
    for l in layers.iter() {
        all += l.weight;
    }
    let step = |c: f64| smooth((s - c) / soft + 0.5);
    let mut from = 0.0;
    let n = layers.len();
    for i in 0..n {
        let to = from + layers[i].weight / all;
        let lo = if i == 0 && !ring { 1.0 } else { step(from) };
        let hi = if i + 1 == n && !ring { 0.0 } else { step(to) };
        out[i] += lo - hi;
        from = to;
    }
    if ring {
        out[n - 1] += 1.0 - step(0.0);
        out[0] += step(1.0);
    }
    out
}

impl Field {
    /// How much of each layer there is at a place.
    pub fn weights(&self, a: f64, t: f64) -> [f64; 6] {
        let mut out = [0.0; 6];
        if self.layers.len() < 2 {
            out[0] = 1.0;
            return out;
        }
        let around = part((a - self.phase) / TAU);
        match self.way {
            1 => shares(&self.layers, t, 0.34, false),
            2 => shares(&self.layers, around, 0.16, true),
            3 => shares(&self.layers, part(around * 2.0 + t * 2.4), 0.2, true),
            4 => {
                let n = noise(cos(a) * 2.3 + 9.0, sin(a) * 2.3 + t * 5.0 + 9.0, self.seed);
                shares(&self.layers, limit((n - 0.5) * 1.7 + 0.5, 0.0, 1.0), 0.14, false)
            }
            6 => shares(&self.layers, t, 0.07, false),
            _ => {
                let mut all = 0.0;
                for l in self.layers.iter() {
                    all += l.weight;
                }
                for (i, l) in self.layers.iter().enumerate() {
                    out[i] = l.weight / all;
                }
                if self.way == 5 {
                    // The body belongs to the inner ones.
                    let rest = max(all - self.layers[0].weight, 1e-6);
                    for (i, l) in self.layers.iter().enumerate() {
                        out[i] = if i == 0 { 0.0 } else { l.weight / rest };
                    }
                }
                out
            }
        }
    }
    fn raw(&self, a: f64, t: f64) -> f64 {
        if self.way == 0 {
            // One set of rules; works lend their outline by weight.
            let w = self.weights(a, t);
            let (mut s, mut n) = (0.0, 0.0);
            let mut own = None;
            for (i, l) in self.layers.iter().enumerate() {
                if l.work.is_some() {
                    s += w[i] * l.r(a, t);
                } else {
                    n += w[i];
                    own = Some(l);
                }
            }
            return s + if let Some(l) = own { n * l.r(a, t) } else { 0.0 };
        }
        let w = self.weights(a, t);
        let mut s = 0.0;
        for (i, l) in self.layers.iter().enumerate() {
            if w[i] > 0.0005 {
                s += w[i] * l.r(a, t);
            }
        }
        if self.way == 6 && self.layers.len() > 1 {
            // What grows out of a cut stem is thinner than the stem.
            s *= 1.0 - 0.2 * (1.0 - w[0]);
        }
        s
    }
    pub fn r(&self, a: f64, t: f64) -> f64 {
        self.raw(a, limit(t, 0.0, 1.0)) * self.even
    }
    pub fn centre(&self, t: f64) -> V2 {
        let t = limit(t, 0.0, 1.0);
        let mut s = p2(0.0, 0.0);
        for q in 0..4 {
            let w = self.weights(self.phase + (q as f64 + 0.5) * TAU / 4.0, t);
            for (i, l) in self.layers.iter().enumerate() {
                let c = l.centre(t);
                s = p2(s.x + c.x * w[i] / 4.0, s.y + c.y * w[i] / 4.0);
            }
        }
        s
    }
    pub fn value(&self, id: usize, w: &[f64; 6]) -> f64 {
        let mut s = 0.0;
        for (i, l) in self.layers.iter().enumerate() {
            s += w[i] * l.v[id];
        }
        s
    }
    /// The layer that a small piece of skin belongs to: near a border the
    /// pieces of both are mixed, as in a mosaic.
    pub fn owner(&self, w: &[f64; 6], dice: f64) -> usize {
        let mut s = 0.0;
        for i in 0..self.layers.len() {
            s += w[i];
            if dice < s {
                return i;
            }
        }
        self.layers.len() - 1
    }
    pub fn sways(&self) -> bool {
        let c = self.centre(0.33);
        root(c.x * c.x + c.y * c.y) > 0.03
    }
}

fn show(id: usize, lo: f64, hi: f64) -> String {
    let unit = FORMS[id].1;
    let f = |v: f64| {
        if unit == "share" {
            format!("{}%", (v * 100.0 + 0.5) as i64)
        } else if unit.is_empty() {
            format!("{}", (v + 0.5) as i64)
        } else {
            let t = (v * 10.0 + 0.5) as i64;
            format!("{}.{} {}", t / 10, t % 10, unit)
        }
    };
    if hi - lo < 1.0e-6 { f(lo) } else { format!("{} to {}", f(lo), f(hi)) }
}

/// What the skin and top of a tower after a real work come to in these rules.
fn of_work(pick: &moves::Pick) -> [f64; COUNT] {
    let mut v = [0.0; COUNT];
    for i in 0..COUNT {
        v[i] = FORMS[i].2;
    }
    let set: &[(usize, f64)] = match pick[moves::SKIN] {
        1 | 2 | 16 => &[(RIBS, 30.0), (RIBDEEP, 0.5), (GLASS, 0.85)],
        3 | 4 => &[(RIPPLE, 0.8), (WAVES, 3.0), (GLASS, 0.85)],
        5 | 7 => &[(RIPPLE, 1.3), (GLASS, 0.7)],
        6 => &[(RIPPLE, 2.4), (WAVES, 5.0), (GLASS, 0.8)],
        8 => &[(RIBS, 4.0), (RIBDEEP, 1.1), (WEAVE, 0.75), (GLASS, 0.85)],
        9 | 10 | 11 => &[(RIBS, 14.0), (RIBDEEP, 0.7), (WEAVE, 0.55), (GLASS, 0.9)],
        12 => &[(RIBS, 14.0), (RIBDEEP, 0.7), (TWIST, 0.4), (GLASS, 0.85)],
        13 | 14 | 17 => &[(SCALE, 0.4), (GLASS, 0.75)],
        15 => &[(GLASS, 0.45), (RIBS, 24.0), (RIBDEEP, 0.6)],
        _ => &[(GLASS, 0.95)],
    };
    for (i, x) in set.iter() {
        v[*i] = *x;
    }
    v[POINT] = match pick[moves::CROWN] { 3 | 4 | 11 => 0.9, 5 => 0.2, 1 | 2 | 6 | 10 => 0.5, _ => 0.3 };
    v[BLOOM] = if pick[moves::CROWN] == 7 { 1.0 } else { 0.0 };
    v
}

/// Reads `rose-window*2,circuit*1,gherkin` and a way to merge, and says how
/// each rule came out.
pub fn read(text: &str, way: &str, rng: &mut Rng) -> (Field, Vec<Verdict>) {
    let mut found: Vec<(&'static Piece, f64)> = Vec::new();
    let mut layers: Vec<Layer> = Vec::new();
    let seed = rng.next();
    let words = if text.trim().is_empty() {
        let n = PIECES.len();
        let i = rng.below(n);
        let j = (i + 1 + rng.below(n - 1)) % n;
        format!("{},{}", PIECES[i].id, PIECES[j].id)
    } else {
        text.to_string()
    };
    for one in words.split(',') {
        let mut it = one.trim().split('*');
        let id = it.next().unwrap_or("");
        let weight = limit(it.next().unwrap_or("1").parse::<f64>().unwrap_or(1.0), 0.05, 20.0);
        if layers.len() >= 6 {
            break;
        }
        let phase = rng.range(0.0, TAU);
        if let Some(p) = PIECES.iter().find(|p| p.id == id) {
            let mut v = [0.0; COUNT];
            for i in 0..COUNT {
                v[i] = FORMS[i].2;
            }
            for q in p.asks.iter() {
                v[q.id] = rng.range(q.lo, q.hi);
            }
            v[LOBES] = (v[LOBES] + 0.5).floor();
            v[RIBS] = (v[RIBS] + 0.5).floor();
            v[WAVES] = (v[WAVES] + 0.5).floor();
            found.push((p, weight));
            layers.push(Layer { name: p.name.to_string(), v, mats: p.mats, weight, phase, work: None });
        } else if let Some(e) = examples::find(id) {
            if e.3 != "tower" {
                continue;
            }
            let d = moves::draw(&moves::read(e.6, moves::OPEN), false, rng);
            let mut k = [0.0; 12];
            for x in k.iter_mut() {
                *x = rng.unit();
            }
            layers.push(Layer { name: e.1.to_string(), v: of_work(&d.pick), mats: [moves::FRAMES[d.frame], moves::METALS[d.metal], Mat::Gold], weight, phase, work: Some((d.pick, k)) });
        }
    }
    if layers.is_empty() {
        return read("rose-window,circuit", way, rng);
    }
    let mut at = WAYS.iter().position(|w| way.split(',').any(|x| x.trim() == w.0));
    if at.is_none() {
        at = Some(rng.below(7));
    }
    let way = if layers.len() < 2 { 0 } else { at.unwrap_or(0) };

    // The rules, one by one.
    let mut verdicts: Vec<Verdict> = Vec::new();
    let mut one = [0.0; COUNT];
    for id in 0..COUNT {
        one[id] = FORMS[id].2;
        let mut asks: Vec<(f64, f64, f64, &'static str, &'static str)> = Vec::new();
        for (p, w) in found.iter() {
            for q in p.asks.iter() {
                if q.id == id {
                    asks.push((q.lo, q.hi, q.need * w, p.name, q.why));
                }
            }
        }
        if asks.is_empty() {
            continue;
        }
        let sides: Vec<(String, String, String)> = asks.iter().map(|q| (q.3.to_string(), show(id, q.0, q.1), q.4.to_string())).collect();
        let (mut lo, mut hi) = (-1.0e9, 1.0e9);
        for q in asks.iter() {
            lo = max(lo, q.0);
            hi = min(hi, q.1);
        }
        let kind;
        let mut how = String::new();
        if lo <= hi + 1e-9 {
            kind = if asks.len() > 1 { "agree" } else { "add" };
        } else if way > 0 {
            kind = "move";
        } else {
            let (mut s, mut n) = (0.0, 0.0);
            for q in asks.iter() {
                let near = if q.0 > hi { q.0 } else if q.1 < lo { q.1 } else { (q.0 + q.1) / 2.0 };
                s += near * q.2;
                n += q.2;
            }
            lo = s / n;
            hi = lo;
            kind = "meet";
            how = ". They meet in between, by weight".to_string();
        }
        let result = if kind == "move" {
            format!("Both hold: {}", WAYS[way].2)
        } else {
            one[id] = rng.range(lo, hi);
            if id == LOBES || id == RIBS || id == WAVES {
                one[id] = (one[id] + 0.5).floor();
            }
            // What both agree on is one value for the whole body.
            for l in layers.iter_mut() {
                if l.work.is_none() && (kind == "agree" || way == 0) {
                    l.v[id] = one[id];
                }
            }
            format!("{}{}", show(id, one[id], one[id]), how)
        };
        verdicts.push(Verdict { rule: FORMS[id].0.to_string(), kind, sides, result, built: String::new() });
    }
    let phase = rng.range(0.0, TAU);
    if way == 0 {
        for l in layers.iter_mut() {
            l.phase = phase;
        }
    }
    let mut f = Field { layers, way, seed, phase, even: 1.0 };
    let (mut s, mut n) = (0.0, 0.0);
    for i in 0..12 {
        for j in 0..24 {
            let r = f.raw(j as f64 / 24.0 * TAU, (i as f64 + 0.5) / 12.0);
            s += r * r;
            n += 1.0;
        }
    }
    f.even = 1.0 / root(max(s / n, 0.01));
    (f, verdicts)
}
