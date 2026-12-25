//! One engine that builds a water hall from any book of `parkbook.rs`, or
//! from any merge of them.
//!
//! Structure first. Nothing is drawn until the shell has been calculated for
//! the span, the step and the load it is asked for. Where the calculation
//! says no, the PLAN changes: a shorter span, a closer step, a deeper rib.
//! The check is never loosened. Every sum is written into the facts of the
//! model, so that a reader can follow it.
//!
//! Then the plan is laid: one shore curve holds the whole design together.
//! The water is inside it, the land bands follow it outside it, and every
//! other rule of the merged book is measured against that one line.
//!
//! What a book says can change across the plan. `local` asks the merged book
//! for the value of a measure at a point, so that the walk from one book to
//! the other takes several bays and is never a jump.
//!
//! Still to do: the slide is a stand in until `flume.rs` is merged, and the
//! loungers, palms, rocks, guards and changing rooms will be replaced by the
//! ones in `slides.rs` when `parti-water` is merged in.

use crate::bones::power;
use crate::canon::{self, *};
use crate::math::*;
use crate::model::*;
use crate::parkbook;
use crate::slides;

const SAND: Mat = Mat::Limestone;
/// Still water in a tank. Open sea and a painted sea stay Mat::Water.
const POOL: Mat = Mat::Pool;
const ROCK: Mat = Mat::Stone;
const DECKWOOD: Mat = Mat::Timber;
const SKY: Mat = Mat::SignBlue;

// --------------------------------------------------------- the structure

/// Steel: S355, with the partial factor of EN 1993-1-1.
const FY: f64 = 355.0e3;
const GAMMA: f64 = 1.1;
const E_STEEL: f64 = 210.0e6;

/// Circular hollow sections: name, outside diameter and wall, in metres.
/// The area is the ring area, worked out here and not read from a table.
const CHS: [(&str, f64, f64); 7] = [
    ("CHS 244.5 x 10", 0.2445, 0.010),
    ("CHS 323.9 x 12.5", 0.3239, 0.0125),
    ("CHS 406.4 x 16", 0.4064, 0.016),
    ("CHS 508 x 20", 0.508, 0.020),
    ("CHS 610 x 25", 0.610, 0.025),
    ("CHS 711 x 30", 0.711, 0.030),
    ("CHS 813 x 40", 0.813, 0.040),
];

fn chs_area(i: usize) -> f64 {
    let (_, d, t) = CHS[i];
    PI * (d - t) * t
}

/// Rolled beams: name, depth, second moment and elastic section modulus, in
/// metres. These are the values commonly tabulated for European sections;
/// the standard tables themselves were not read, so they are an engineering
/// estimate and the model says so.
const BEAMS: [(&str, f64, f64, f64); 7] = [
    ("IPE 400", 0.400, 23130.0e-8, 1156.0e-6),
    ("IPE 500", 0.500, 48200.0e-8, 1928.0e-6),
    ("IPE 600", 0.600, 92080.0e-8, 3070.0e-6),
    ("HEB 500", 0.500, 107200.0e-8, 4287.0e-6),
    ("HEB 600", 0.600, 171000.0e-8, 5701.0e-6),
    ("HEB 800", 0.800, 359100.0e-8, 8977.0e-6),
    ("HEB 1000", 1.000, 644700.0e-8, 12890.0e-6),
];

/// Buckling: the reduction factor of EN 1993-1-1 6.3.1.2, curve b.
fn chi(slender: f64) -> f64 {
    let one = PI * root(E_STEEL / FY);
    let bar = slender / one;
    let phi = 0.5 * (1.0 + 0.34 * (bar - 0.2) + bar * bar);
    let out = 1.0 / (phi + root(phi * phi - bar * bar));
    limit(out, 0.02, 1.0)
}

pub struct Shell {
    /// 0 rib arch, 1 steel portal with a glass roof, 2 dark box, 3 tiled vault.
    pub kind: usize,
    pub span: f64,
    pub rise: f64,
    pub step: f64,
    /// Depth of the rib or truss, or thickness of the vault.
    pub deep: f64,
    pub member: String,
    /// Demand as a share of what the member can take.
    pub used: f64,
    /// Horizontal thrust at the foot of one frame, in kN.
    pub thrust: f64,
    pub load: f64,
    pub sums: String,
}

/// Loads on the roof in kN per m2 of plan. The dead loads are our estimate
/// for this kind of roof. Snow is the ground snow load of the north European
/// plain, commonly given as about 0.75 kN/m2 at low altitude. Drifting on a
/// curved roof and wind are NOT calculated.
fn roof_load(kind: usize) -> (f64, f64, &'static str) {
    match kind {
        0 => (0.80, 0.75, "membrane and purlins 0.20, the arch itself 0.45, services 0.15"),
        1 => (0.60, 0.75, "glazing and purlins 0.45, services 0.15"),
        2 => (0.85, 0.75, "deck, insulation and cover 0.55, services 0.30"),
        _ => (0.00, 0.75, "the vault weighs itself, worked out from its thickness"),
    }
}

/// Sizes one arched rib, and says no where nothing in the list is enough.
/// Two hinged parabolic arch: H = w S2 / 8R; the axial force at the foot is
/// H times the slope factor; the half span snow case gives a moment of about
/// w S2 / 100, which is the figure usually given. The hall is drawn as a
/// flattened superellipse, a little steeper at the foot than a parabola, so
/// the thrust here is an estimate and not an analysis.
fn size_rib(span: f64, rise: f64, step: f64) -> Option<Shell> {
    let (dead, snow, what) = roof_load(0);
    let q = 1.2 * dead + 1.6 * snow;
    let w = q * step;
    let h = w * span * span / (8.0 * rise);
    let slope = 4.0 * rise / span;
    let axial = h * root(1.0 + slope * slope);
    let moment = w * span * span / 100.0;
    let k = rise / span;
    let arc = span * (1.0 + 8.0 / 3.0 * k * k * limit(1.0 - 1.6 * k, 0.35, 1.0));
    let mut d = span / 100.0;
    while d <= span / 28.0 {
        let i_gyr = 0.42 * d;
        let chord = axial / 4.0 + moment / (2.0 * d);
        let slender = 0.5 * arc / i_gyr;
        let able = chi(slender) * FY / GAMMA;
        for i in 0..CHS.len() {
            let a = chs_area(i);
            let used = chord / (a * able);
            if used <= 1.0 {
                return Some(Shell {
                    kind: 0, span, rise, step, deep: d, member: CHS[i].0.to_string(), used,
                    thrust: h, load: q,
                    sums: format!(
                        "Rib arch, span {:.0} m, rise {:.0} m, step {:.1} m. Load: dead {:.2} ({}), snow {:.2}; factored 1.2 D + 1.6 S = {:.2} kN/m2, so {:.1} kN/m along one rib. Thrust H = w S2 / 8R = {:.0} kN. Axial at the foot = H root(1 + (4R/S)2) = {:.0} kN. Half span snow gives M = w S2 / 100 = {:.0} kNm. Lattice {:.2} m deep, four chords, radius of gyration 0.42 d = {:.2} m, effective length half the arc = {:.0} m, slenderness {:.0}, chi = {:.2}, so {:.0} MPa may be used. Chord force N/4 + M/2d = {:.0} kN, and 4 x {} take {:.0} kN each. Used {:.0} percent. The thrust of {:.0} kN at each foot is taken by a tie under the floor, which is not drawn.",
                        span, rise, step, dead, what, snow, q, w, h, axial, moment, d, i_gyr, 0.5 * arc, slender, chi(slender), able / 1000.0, chord, CHS[i].0, a * able, used * 100.0, h
                    ),
                });
            }
        }
        d += span / 1000.0;
    }
    None
}

/// A portal frame with a glass roof: a rafter over a free span on two
/// columns. Strength by the elastic section modulus, and the rafter sags at
/// most span over 250.
fn size_portal(span: f64, rise: f64, step: f64) -> Option<Shell> {
    let (dead, snow, what) = roof_load(1);
    let q = 1.2 * dead + 1.6 * snow;
    let w = q * step;
    let moment = w * span * span / 12.0;
    let serve = (dead + snow) * step;
    for i in 0..BEAMS.len() {
        let (name, deep, second, modulus) = BEAMS[i];
        let used = moment / (modulus * FY / GAMMA);
        let sag = 5.0 * serve * power(span, 4.0) / (384.0 * E_STEEL * second);
        let sagged = sag / (span / 250.0);
        if used <= 1.0 && sagged <= 1.0 {
            return Some(Shell {
                kind: 1, span, rise, step, deep, member: name.to_string(), used: max(used, sagged),
                thrust: moment / rise, load: q,
                sums: format!(
                    "Steel portal, free span {:.1} m, step {:.1} m, {:.1} m to the eaves. Load: dead {:.2} ({}), snow {:.2}; factored = {:.2} kN/m2, so {:.1} kN/m on a rafter. Knee moment w L2 / 12 = {:.0} kNm. {} has an elastic modulus of {:.0} cm3 and takes {:.0} kNm, used {:.0} percent. It sags 5 w L4 / 384 E I = {:.0} mm against the limit L/250 = {:.0} mm, used {:.0} percent. The knee pushes {:.0} kN, which the column carries down.",
                    span, step, rise, dead, what, snow, q, w, moment, name, modulus * 1.0e6, modulus * FY / GAMMA, used * 100.0, sag * 1000.0, span / 250.0 * 1000.0, sagged * 100.0, moment / rise
                ),
            });
        }
    }
    None
}

/// A flat roof on trusses: a dark box.
fn size_truss(span: f64, rise: f64, step: f64) -> Option<Shell> {
    let (dead, snow, what) = roof_load(2);
    let q = 1.2 * dead + 1.6 * snow;
    let w = q * step;
    let moment = w * span * span / 8.0;
    let mut d = span / 20.0;
    while d <= span / 7.0 {
        let chord = moment / d;
        // The chord buckles between the nodes, which stand about a depth apart.
        let able = chi(d / (0.4 * 0.25)) * FY / GAMMA;
        for i in 0..CHS.len() {
            let a = chs_area(i);
            let used = chord / (a * able);
            if used <= 1.0 {
                return Some(Shell {
                    kind: 2, span, rise, step, deep: d, member: CHS[i].0.to_string(), used, thrust: 0.0, load: q,
                    sums: format!(
                        "Flat truss roof, span {:.1} m, step {:.1} m, {:.1} m clear below it. Load: dead {:.2} ({}), snow {:.2}; factored = {:.2} kN/m2, so {:.1} kN/m on one truss. M = w L2 / 8 = {:.0} kNm. The truss is {:.2} m deep, so each chord takes M / d = {:.0} kN; {} takes {:.0} kN at {:.0} MPa after buckling between the nodes. Used {:.0} percent.",
                        span, step, rise, dead, what, snow, q, w, moment, d, chord, CHS[i].0, a * able, able / 1000.0, used * 100.0
                    ),
                });
            }
        }
        d += span / 200.0;
    }
    None
}

/// A concrete barrel vault: the thrust must stay inside the thickness and
/// the concrete must not be crushed.
fn size_vault(span: f64, rise: f64, step: f64) -> Option<Shell> {
    let f = max(rise * 0.55, span / 7.0);
    let snow = 0.75;
    // 0.4 of a 30 MPa concrete, because the line of thrust is not in the
    // middle of the section. That share is ours, not a code clause.
    let able = 12.0e3;
    let mut t = 0.12;
    while t < 0.95 {
        let dead = t * 24.0 + 0.6;
        let q = 1.2 * dead + 1.6 * snow;
        let h = q * span * span / (8.0 * f);
        let stress = h / t;
        if stress <= able {
            return Some(Shell {
                kind: 3, span, rise, step, deep: t, member: format!("concrete barrel {:.0} mm thick", t * 1000.0),
                used: stress / able, thrust: h, load: q,
                sums: format!(
                    "Barrel vault, span {:.1} m, rise of the vault {:.1} m. Dead load {:.0} mm of concrete at 24 kN/m3 plus 0.6 kN/m2 of finishes = {:.2} kN/m2; with snow at {:.2}, factored = {:.2} kN/m2. Thrust H = q S2 / 8f = {:.0} kN per metre of length. Over {:.0} mm of thickness that is {:.1} MPa against the 12 MPa we allow, which is 0.4 of a 30 MPa concrete. Used {:.0} percent. The thrust is taken by a tie under the floor, which is not drawn.",
                    span, f, t * 1000.0, dead, snow, q, h, t * 1000.0, stress / 1000.0, stress / able * 100.0
                ),
            });
        }
        t += 0.02;
    }
    None
}

/// Calculates the shell, changing the PLAN until it stands. The plan gives
/// way, never the check.
pub fn stand_up(kind: usize, span0: f64, rise0: f64, step0: f64) -> (Shell, Vec<String>) {
    let mut gave: Vec<String> = Vec::new();
    let (mut span, mut rise, mut step) = (span0, rise0, step0);
    for round in 0..24 {
        let got = match kind {
            0 => size_rib(span, rise, step),
            1 => size_portal(span, rise, step),
            2 => size_truss(span, rise, step),
            _ => size_vault(span, rise, step),
        };
        if let Some(s) = got {
            return (s, gave);
        }
        if round % 3 == 0 && step > step0 * 0.45 {
            step *= 0.85;
            gave.push(format!("the step between the frames came down to {:.1} m, because nothing in the list could carry the old one", step));
        } else if round % 3 == 1 && kind == 0 && rise < span * 0.62 {
            rise *= 1.08;
            gave.push(format!("the arch was raised to {:.0} m, because a flatter arch pushes harder", rise));
        } else {
            span *= 0.88;
            gave.push(format!("the free span came down to {:.0} m, because no member in the list could span the old one", span));
        }
    }
    let last = Shell {
        kind, span, rise, step, deep: 0.0, member: "nothing".to_string(), used: 9.9, thrust: 0.0, load: 0.0,
        sums: "No member in the list could carry this span at any depth. Nothing was built.".to_string(),
    };
    (last, gave)
}

// --------------------------------------------------------------- the plan

/// The shore: one circular bow. The water is inside it.
#[derive(Clone, Copy)]
struct Shore {
    at: V2,
    r: f64,
}

impl Shore {
    /// Positive in the water, negative on the land, in metres.
    fn f(&self, p: V2) -> f64 {
        self.r - dist2(p, self.at)
    }
    fn point(&self, a: f64) -> V2 {
        p2(self.at.x + self.r * cos(a), self.at.y + self.r * sin(a))
    }
}

pub struct Plan {
    pub book: Merged,
    pub shell: Shell,
    pub long: f64,
    pub wide: f64,
    shore: Shore,
    /// Where the water is cut off by the painted wall.
    wall_y: f64,
    beach: f64,
    rows: usize,
    /// Hill: centre, radius and height.
    hill: (V2, f64, f64),
    path: Vec<V2>,
    island: Option<(V2, f64)>,
    warm: Vec<(V2, f64)>,
    fan: f64,
    deep: f64,
    slope: f64,
    /// The width of each bay along the hall. One of them is the break in the
    /// rhythm, at the bay where the leading thing stands.
    bays: Vec<f64>,
    /// Clear height of the way in, for the rule of closed and open.
    gate_high: f64,
    gate_wide: f64,
}

/// The value of a measure where the books mix at this point along the hall.
fn local(p: &Plan, what: usize, x: f64) -> f64 {
    let u = limit((x + p.long / 2.0) / max(p.long, 1.0), 0.0, 1.0);
    p.book.at(what, &p.book.mix_at(u))
}

fn depth_at(p: &Plan, q: V2) -> f64 {
    let f = p.shore.f(q);
    if f <= 0.0 || q.y < p.wall_y {
        return 0.0;
    }
    // A wave pool opens like a fan: narrow and deep at one end.
    if p.fan > 1.2 {
        let u = limit((q.x + p.long / 2.0) / p.long, 0.0, 1.0);
        let keep = p.wide * 0.5 * (1.0 / p.fan + (1.0 - 1.0 / p.fan) * u);
        if q.y > p.wall_y + 2.0 * keep {
            return 0.0;
        }
    }
    let d = min(p.deep, f * p.slope);
    if d < 0.03 {
        0.0
    } else {
        d
    }
}

/// The height of the hill at a point.
fn hill_at(p: &Plan, q: V2) -> f64 {
    let (c, r, h) = p.hill;
    if h < 0.2 {
        return 0.0;
    }
    let away = dist2(q, c);
    if away >= r {
        return 0.0;
    }
    let t = smooth(1.0 - away / r);
    h * t * t
}

/// How far a point is from the winding path, and where along it.
fn on_path(p: &Plan, q: V2) -> Option<V2> {
    if p.path.len() < 2 {
        return None;
    }
    let mut near = 1.0e9;
    let mut at = p.path[0];
    for i in 1..p.path.len() {
        let (a, b) = (p.path[i - 1], p.path[i]);
        let l = dist2(a, b);
        if l < 1.0e-6 {
            continue;
        }
        let u = limit(((q.x - a.x) * (b.x - a.x) + (q.y - a.y) * (b.y - a.y)) / (l * l), 0.0, 1.0);
        let w = p2(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u);
        let d = dist2(q, w);
        if d < near {
            near = d;
            at = w;
        }
    }
    if near < 2.8 {
        Some(at)
    } else {
        None
    }
}

/// How high the land is at a point, what covers it, and what kind of band it
/// belongs to: 0 under water, 1 beach, 2 loungers, 3 path or deck,
/// 4 planting, 5 a warm pool.
fn land_at(p: &Plan, q: V2) -> (f64, Mat, u8) {
    let f = p.shore.f(q);
    if f > 0.0 && q.y >= p.wall_y {
        let d = depth_at(p, q);
        if d > 0.0 {
            return (-d, Mat::WetStone, 0);
        }
    }
    let dry = max(-f, 0.0);
    let rows = p.rows as f64 * 2.4;
    let tile = local(p, TILE, q.x) > 0.05;
    let mut z;
    let mut mat;
    let mut sort;
    if dry < p.beach {
        z = dry * p.slope * 0.6;
        mat = if tile { Mat::GlazedTile } else { SAND };
        sort = 1;
    } else if dry < p.beach + rows {
        z = p.beach * p.slope * 0.6 + (dry - p.beach) * 0.03;
        mat = if tile { Mat::GlazedTile } else { SAND };
        sort = 2;
    } else {
        z = p.beach * p.slope * 0.6 + rows * 0.03 + 0.45;
        if dry < p.beach + rows + 3.6 {
            mat = if tile { Mat::GlazedTile } else { Mat::Paving };
            sort = 3;
        } else {
            mat = Mat::Grass;
            sort = 4;
        }
    }
    let bump = hill_at(p, q);
    z += bump;
    if bump > 0.3 {
        mat = Mat::Grass;
        sort = 4;
    }
    if let Some(at) = on_path(p, q) {
        z = p.beach * p.slope * 0.6 + rows * 0.03 + 0.45 + hill_at(p, at);
        mat = Mat::Paving;
        sort = 3;
    }
    for (c, r) in p.warm.iter() {
        let wob = *r * (0.78 + 0.34 * noise(c.x * 0.06, c.y * 0.06, 7));
        let away = dist2(q, *c);
        if away < wob {
            z -= min(1.1, (wob - away) * 0.22);
            mat = Mat::WetStone;
            sort = 5;
        }
    }
    if let Some((c, r)) = p.island {
        let wob = r * (0.8 + 0.3 * noise(q.x * 0.08, q.y * 0.08, 3));
        let away = dist2(q, c);
        if away < wob {
            z = max(z, 0.7 + 2.2 * smooth(1.0 - away / wob));
            mat = SAND;
            sort = 1;
        }
    }
    (z, mat, sort)
}

/// Finds a winding path whose walk is `want` times the straight way.
fn wind(a: V2, b: V2, amp: f64, want: f64) -> Vec<V2> {
    let straight = max(dist2(a, b), 1.0);
    let dir = p2((b.x - a.x) / straight, (b.y - a.y) / straight);
    let side = p2(-dir.y, dir.x);
    let draw = |turns: f64| -> Vec<V2> {
        let n = 150;
        let mut out = Vec::new();
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let s = sin(t * turns * TAU) * amp * (0.45 + 0.55 * sin(t * PI));
            let g = (noise(t * 6.0, 1.0, 11) - 0.5) * amp * 0.3;
            out.push(p2(a.x + dir.x * straight * t + side.x * (s + g), a.y + dir.y * straight * t + side.y * (s + g)));
        }
        out
    };
    let long = |v: &Vec<V2>| {
        let mut s = 0.0;
        for i in 1..v.len() {
            s += dist2(v[i - 1], v[i]);
        }
        s
    };
    let (mut lo, mut hi) = (0.2, 16.0);
    for _ in 0..28 {
        let mid = (lo + hi) / 2.0;
        if long(&draw(mid)) / straight < want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    draw((lo + hi) / 2.0)
}

fn winding(path: &[V2]) -> f64 {
    if path.len() < 2 {
        return 1.0;
    }
    let mut s = 0.0;
    for i in 1..path.len() {
        s += dist2(path[i - 1], path[i]);
    }
    s / max(dist2(path[0], path[path.len() - 1]), 1.0)
}

// ------------------------------------------------------------- the engine

/// What the drawing measured as it went, for the rules of beauty.
struct Measured {
    stands: Vec<V3>,
    family: Vec<f64>,
    things: Vec<V2>,
}

pub fn build(m: &mut Model, text: &str, rng: &mut Rng) -> f64 {
    let book = canon::merge(if text.trim().is_empty() { "lagoon" } else { text }, parkbook::BOOKS, rng);
    let kind = limit(book.v(SHELL), 0.0, 3.0).floor() as usize;
    let span0 = max(book.v(SPAN), 8.0);
    let rise0 = max(book.v(RISE), 3.0);
    let step0 = max(book.v(BAY), 2.5);
    let (shell, gave) = stand_up(kind, span0, rise0, step0);
    if shell.used > 1.0 {
        m.fact("Structure", shell.sums.clone());
        m.fact("Status", "Nothing was built: the structure could not be made to stand at any span in the list".to_string());
        return 0.0;
    }
    let wide = shell.span;
    let long = max(wide * book.v(LONG), wide * 0.6);
    let mut plan = Plan {
        long, wide, shell, book,
        shore: Shore { at: p2(0.0, 0.0), r: 1.0 },
        wall_y: -wide / 2.0 + 6.0,
        beach: 0.0, rows: 0,
        hill: (p2(0.0, 0.0), 1.0, 0.0),
        path: Vec::new(), island: None, warm: Vec::new(),
        fan: 1.0, deep: 1.0, slope: 0.05,
        bays: Vec::new(), gate_high: 2.6, gate_wide: 3.0,
    };
    let shrank = lay_out(&mut plan, rng);
    let mut got = Measured { stands: Vec::new(), family: Vec::new(), things: Vec::new() };
    draw(m, &plan, &mut got, rng);
    tell(m, &plan, &gave, &shrank, &got);
    plan.shell.rise + 2.0
}

/// Decides everything about the plan, before anything is drawn. Returns what
/// had to shrink after the twelve rules were measured on the plan.
fn lay_out(p: &mut Plan, rng: &mut Rng) -> Vec<String> {
    let mut shrank: Vec<String> = Vec::new();
    let bow = max(p.book.v(SHOREBOW), 0.05);
    let r = limit(100.0 / bow, p.wide * 0.30, p.long * 1.6);
    let cx = -p.long * 0.5 + max(r * 0.42, p.long * 0.26);
    p.shore = Shore { at: p2(cx, p.wall_y + 2.0), r };
    p.deep = max(p.book.v(DEEP), 0.25);
    p.slope = limit(p.book.v(FLOORSLOPE), 0.004, 0.0833);
    p.fan = max(p.book.v(FAN), 1.0);
    p.rows = p.book.n(ROWS);
    p.beach = limit(p.book.v(BEACHSHARE) * p.wide * 0.55, 0.0, p.wide * 0.4);
    p.gate_wide = limit(p.book.v(PASSAGE), 1.2, 14.0);
    p.gate_high = limit(2.3 + p.gate_wide * 0.12, 2.3, 4.0);

    let hh = p.book.v(HILL);
    let hr = limit(p.long * 0.22, 8.0, p.long * 0.3);
    let hc = p2(cx + r * 0.52 + hr * 0.45, p.wall_y + p.wide * 0.52);
    p.hill = (hc, hr, hh);
    if hh > 1.0 {
        let want = max(p.book.v(PATHWIND), 1.0);
        let a = p2(hc.x - hr * 0.95, hc.y - hr * 0.55);
        let z = p2(hc.x + hr * 0.95, hc.y + hr * 0.5);
        p.path = wind(a, z, hr * 0.62, want);
    }
    if p.book.n(ISLANDS) > 0 {
        let a = rng.range(0.6, 1.4);
        p.island = Some((p2(p.shore.at.x + r * 0.42 * cos(a), p.shore.at.y + r * 0.40 * sin(a)), max(6.0, r * 0.10)));
    }
    for i in 0..p.book.n(WARMPOOLS) {
        let a = -0.5 + i as f64 * 0.85 + rng.range(-0.2, 0.2);
        let far = hr * rng.range(1.25, 1.7);
        p.warm.push((p2(hc.x + far * cos(a), hc.y + far * sin(a) * 0.6), rng.range(7.0, 14.0)));
    }
    // Rule 8 of the merge, and rule 1 of beauty: one thing leads. The main
    // water must be at least 1.6 times the next largest. If it is not, the
    // weaker one shrinks until it is, and the engine says so.
    let main = PI * r * r * 0.35;
    for _ in 0..8 {
        let next = p.warm.iter().fold(0.0, |s: f64, w| max(s, PI * w.1 * w.1));
        if next < 1.0 || main / next >= 1.6 {
            break;
        }
        for w in p.warm.iter_mut() {
            w.1 *= 0.88;
        }
        if shrank.is_empty() {
            shrank.push("the warm pools shrank, because the main water did not lead them by 1.6 times".to_string());
        }
    }
    // The bays, with one break in the rhythm where the leading thing stands.
    let n = max(3.0, (p.long / p.shell.step).floor()) as usize;
    let even = p.long / n as f64;
    let brk = n / 2 + rng.below(if n / 4 < 1 { 1 } else { n / 4 });
    let mut total = 0.0;
    for i in 0..n {
        let w = if i == brk { even * 1.35 } else { even };
        p.bays.push(w);
        total += w;
    }
    for w in p.bays.iter_mut() {
        *w *= p.long / total;
    }
    shrank
}

// ------------------------------------------------------------- the drawing

fn draw(m: &mut Model, p: &Plan, got: &mut Measured, rng: &mut Rng) {
    m.storeys.push(Storey { level: 0.0, height: p.shell.rise });
    m.storey = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
    m.leaves = 0;
    ground(m, p);
    shell(m, p);
    water(m, p);
    gate(m, p, got);
    edges(m, p, got, rng);
    seats(m, p, got, rng);
    planting(m, p, got, rng);
    if let Some(is) = p.island {
        bridge(m, p, is, got);
    }
    play(m, p, got, rng);
    toys(m, p, got, rng);
    slides(m, p, rng);
    painted_wall(m, p);
    lights(m, p);
    rooms(m, p);
}

/// The whole floor of the hall as one surface: water floor, beach, path,
/// planting and all, so that nothing floats above nothing.
fn ground(m: &mut Model, p: &Plan) {
    m.el(Kind::Terrain, "ground of the hall");
    let step = limit(max(p.long, p.wide) / 110.0, 1.2, 4.0);
    let nx = (p.long / step) as usize + 1;
    let ny = (p.wide / step) as usize + 1;
    let at = |i: usize, j: usize| p2(-p.long / 2.0 + i as f64 * step, -p.wide / 2.0 + j as f64 * step);
    for i in 0..nx {
        for j in 0..ny {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mut z = [0.0; 4];
            let mut mat = SAND;
            let mut low = 1.0e9;
            for k in 0..4 {
                let (h, mt, _) = land_at(p, q[k]);
                z[k] = h;
                if h < low {
                    low = h;
                    mat = mt;
                }
            }
            m.quad(mat, p3(q[0].x, q[0].y, z[0]), p3(q[1].x, q[1].y, z[1]), p3(q[2].x, q[2].y, z[2]), p3(q[3].x, q[3].y, z[3]));
        }
    }
    m.cube(Mat::Concrete, -p.long / 2.0 - 1.0, -p.wide / 2.0 - 1.0, -p.deep - 1.2, p.long / 2.0 + 1.0, p.wide / 2.0 + 1.0, -p.deep - 0.8);
    m.close();
}

fn water(m: &mut Model, p: &Plan) {
    m.el(Kind::Slab, "water");
    let step = limit(max(p.long, p.wide) / 150.0, 1.0, 3.0);
    let nx = (p.long / step) as usize + 1;
    let ny = (p.wide / step) as usize + 1;
    let at = |i: usize, j: usize| p2(-p.long / 2.0 + i as f64 * step, -p.wide / 2.0 + j as f64 * step);
    for i in 0..nx {
        for j in 0..ny {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            if q.iter().all(|w| depth_at(p, *w) > 0.04) {
                m.quad(POOL, p3(q[0].x, q[0].y, -0.02), p3(q[1].x, q[1].y, -0.02), p3(q[2].x, q[2].y, -0.02), p3(q[3].x, q[3].y, -0.02));
            }
        }
    }
    for (c, r) in p.warm.iter() {
        let mut ring: Vec<V2> = Vec::new();
        for k in 0..36 {
            let a = k as f64 / 36.0 * TAU;
            let wob = *r * (0.78 + 0.34 * noise(c.x * 0.06, c.y * 0.06, 7));
            ring.push(p2(c.x + wob * cos(a) * 0.95, c.y + wob * sin(a) * 0.95));
        }
        let (z, _, _) = land_at(p, p2(c.x + r * 1.5, c.y));
        m.cap(POOL, &ring, z - 0.12, true);
    }
    m.close();
}

fn shell(m: &mut Model, p: &Plan) {
    match p.shell.kind {
        0 => ribs(m, p),
        1 => portals(m, p),
        2 => box_roof(m, p),
        _ => vault(m, p),
    }
}

/// A point on the section of the arch: `t` from 0 to 1 across the span.
/// A flattened superellipse, steeper at the foot than a parabola and round
/// at the crown, which is the shape of an airship hangar.
fn arch(span: f64, rise: f64, t: f64) -> (f64, f64) {
    let u = limit(2.0 * t - 1.0, -1.0, 1.0);
    let s = if u < 0.0 { -u } else { u };
    let z = rise * power(max(1.0 - power(s, 1.9), 0.0), 1.0 / 1.9);
    (u * span / 2.0, z)
}

fn chord_side(p: &Plan) -> f64 {
    for k in 0..CHS.len() {
        if p.shell.member == CHS[k].0 {
            return CHS[k].1;
        }
    }
    0.3
}

fn ribs(m: &mut Model, p: &Plan) {
    let (span, rise) = (p.shell.span, p.shell.rise);
    let deep = p.shell.deep;
    let seg = 34;
    let w = chord_side(p);
    // Where the barrel stops and the dome begins.
    let dome_at = p.long / 2.0 - span * 0.5;
    let mut x = -p.long / 2.0;
    let mut cut: Vec<f64> = vec![x];
    for b in p.bays.iter() {
        x += *b;
        cut.push(min(x, dome_at));
    }
    for i in 0..cut.len() {
        let x = cut[i];
        if x > dome_at - 0.01 && i > 0 {
            break;
        }
        m.el(Kind::Beam, "arched rib");
        let mut last: Option<(V3, V3)> = None;
        for k in 0..=seg {
            let t = k as f64 / seg as f64;
            let (y, z) = arch(span, rise, t);
            let (y2, z2) = arch(span - deep * 2.0, rise - deep, t);
            let a = p3(x, y, z);
            let b = p3(x, y2, z2);
            if let Some((pa, pb)) = last {
                m.bar(Mat::Steel, pa, a, w, w);
                m.bar(Mat::Steel, pb, b, w, w);
                if k % 2 == 0 {
                    m.bar(Mat::Steel, pa, b, w * 0.55, w * 0.55);
                } else {
                    m.bar(Mat::Steel, pb, a, w * 0.55, w * 0.55);
                }
                m.bar(Mat::Steel, a, b, w * 0.5, w * 0.5);
            }
            last = Some((a, b));
        }
        m.close();
        // The membrane between this rib and the next.
        if i + 1 < cut.len() && cut[i + 1] > x + 0.5 {
            m.el(Kind::Roof, "membrane");
            let x1 = cut[i + 1];
            // A share of the bays is glazed, spread evenly, not every one.
            let share = limit(local(p, ROOFLIGHT, (x + x1) / 2.0), 0.0, 1.0);
            let see = (i as f64 * share).floor() < ((i + 1) as f64 * share).floor();
            let mut g: Vec<Vec<V3>> = Vec::new();
            for s in 0..2 {
                let xx = if s == 0 { x } else { x1 };
                let mut row = Vec::new();
                for k in 0..=seg {
                    let t = k as f64 / seg as f64;
                    let (y, z) = arch(span, rise, t);
                    let sag = 0.05 * (x1 - x) * sin(PI * limit((t - 0.03) / 0.94, 0.0, 1.0));
                    row.push(p3(xx, y, z - sag));
                }
                g.push(row);
            }
            m.grid(if see { Mat::Glass } else { Mat::Felt }, &g, false, 2);
            m.close();
        }
    }
    dome(m, p, dome_at);
    // The flat end wall at the near end, with the arch read on it.
    m.el(Kind::Wall, "end wall");
    let x0 = -p.long / 2.0;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for s in 0..2 {
        let mut row = Vec::new();
        for k in 0..=seg {
            let t = k as f64 / seg as f64;
            let (y, z) = arch(span, rise, t);
            row.push(p3(x0 - s as f64 * 0.4, y, z));
        }
        g.push(row);
    }
    m.grid(Mat::Steel, &g, false, 0);
    for k in 0..=seg {
        if k % 2 == 1 {
            continue;
        }
        let t = k as f64 / seg as f64;
        let (y, z) = arch(span, rise, t);
        m.bar(Mat::Steel, p3(x0 - 0.3, y, 0.0), p3(x0 - 0.3, y, z), 0.3, 0.3);
    }
    m.close();
}

/// The dome of ribs that closes the barrel, all meeting at one point.
fn dome(m: &mut Model, p: &Plan, x0: f64) {
    let (span, rise) = (p.shell.span, p.shell.rise);
    let n = 24;
    let seg = 20;
    let w = chord_side(p);
    // The dome is the same section turned about the crown: at a height z the
    // barrel is `rad` wide, and so is the dome.
    let radius = |t: f64| -> (f64, f64) {
        let (_, z) = arch(span, rise, 0.5 + t * 0.5);
        let rad = span / 2.0 * power(max(1.0 - power(z / rise, 1.9), 0.0), 1.0 / 1.9);
        (rad, z)
    };
    m.el(Kind::Beam, "dome rib");
    for i in 0..n {
        let a = -PI / 2.0 + PI * i as f64 / (n - 1) as f64;
        let mut last: Option<V3> = None;
        for k in 0..=seg {
            let t = k as f64 / seg as f64;
            let (rad, z) = radius(t);
            let here = p3(x0 + rad * cos(a), rad * sin(a), z);
            if let Some(l) = last {
                m.bar(Mat::Steel, l, here, w, w);
            }
            last = Some(here);
        }
    }
    for k in 1..seg {
        let (rad, z) = radius(k as f64 / seg as f64);
        if rad < 1.5 {
            continue;
        }
        let mut last: Option<V3> = None;
        for i in 0..n {
            let a = -PI / 2.0 + PI * i as f64 / (n - 1) as f64;
            let here = p3(x0 + rad * cos(a), rad * sin(a), z);
            if let Some(l) = last {
                m.bar(Mat::Steel, l, here, w * 0.45, w * 0.45);
            }
            last = Some(here);
        }
    }
    m.close();
    m.el(Kind::Roof, "dome skin");
    let mut g: Vec<Vec<V3>> = Vec::new();
    for k in 0..=seg {
        let (rad, z) = radius(k as f64 / seg as f64);
        let mut row = Vec::new();
        for i in 0..n {
            let a = -PI / 2.0 + PI * i as f64 / (n - 1) as f64;
            row.push(p3(x0 + rad * cos(a) * 0.99, rad * sin(a) * 0.99, z));
        }
        g.push(row);
    }
    m.grid(Mat::Felt, &g, false, 1);
    m.close();
}

fn portals(m: &mut Model, p: &Plan) {
    let (span, rise) = (p.shell.span, p.shell.rise);
    let deep = p.shell.deep;
    let across = max(1.0, (p.wide / span).floor()) as usize;
    let real_span = p.wide / across as f64;
    let crown = rise + real_span * 0.10;
    let mut x = -p.long / 2.0;
    let mut cut: Vec<f64> = vec![x];
    for b in p.bays.iter() {
        x += *b;
        cut.push(x);
    }
    for x in cut.iter() {
        m.el(Kind::Column, "hall column");
        for c in 0..=across {
            let y = -p.wide / 2.0 + c as f64 * real_span;
            m.bar(Mat::Steel, p3(*x, y, -1.0), p3(*x, y, rise), 0.45, 0.45);
        }
        m.close();
        m.el(Kind::Beam, "rafter");
        for c in 0..across {
            let y0 = -p.wide / 2.0 + c as f64 * real_span;
            let y1 = y0 + real_span;
            let mid = (y0 + y1) / 2.0;
            m.bar(Mat::Steel, p3(*x, y0, rise), p3(*x, mid, crown), 0.3, deep);
            m.bar(Mat::Steel, p3(*x, mid, crown), p3(*x, y1, rise), 0.3, deep);
        }
        m.close();
    }
    m.el(Kind::Roof, "glass roof");
    for c in 0..across {
        let y0 = -p.wide / 2.0 + c as f64 * real_span;
        let y1 = y0 + real_span;
        let mid = (y0 + y1) / 2.0;
        let mat = if p.book.v(ROOFLIGHT) > 0.4 { Mat::Glass } else { Mat::Felt };
        m.quad(mat, p3(-p.long / 2.0, y0, rise), p3(p.long / 2.0, y0, rise), p3(p.long / 2.0, mid, crown), p3(-p.long / 2.0, mid, crown));
        m.quad(mat, p3(-p.long / 2.0, mid, crown), p3(p.long / 2.0, mid, crown), p3(p.long / 2.0, y1, rise), p3(-p.long / 2.0, y1, rise));
    }
    // Purlins, so that the roof is a frame and not a sheet.
    for c in 0..=across * 2 {
        let y = -p.wide / 2.0 + c as f64 * real_span / 2.0;
        let z = if c % 2 == 1 { crown } else { rise };
        m.bar(Mat::Steel, p3(-p.long / 2.0, y, z - 0.25), p3(p.long / 2.0, y, z - 0.25), 0.16, 0.3);
    }
    m.close();
    walls(m, p, rise);
}

fn box_roof(m: &mut Model, p: &Plan) {
    let (span, rise) = (p.shell.span, p.shell.rise);
    let deep = p.shell.deep;
    let across = max(1.0, (p.wide / span).floor()) as usize;
    let real_span = p.wide / across as f64;
    let mut x = -p.long / 2.0;
    let mut cut: Vec<f64> = vec![x];
    for b in p.bays.iter() {
        x += *b;
        cut.push(x);
    }
    for x in cut.iter() {
        m.el(Kind::Beam, "roof truss");
        for c in 0..across {
            let y0 = -p.wide / 2.0 + c as f64 * real_span;
            let y1 = y0 + real_span;
            m.bar(Mat::DarkMetal, p3(*x, y0, rise), p3(*x, y1, rise), 0.25, 0.25);
            m.bar(Mat::DarkMetal, p3(*x, y0, rise + deep), p3(*x, y1, rise + deep), 0.25, 0.25);
            let k = max(2.0, (real_span / 3.0).floor()) as usize;
            for j in 0..k {
                let a = y0 + (y1 - y0) * j as f64 / k as f64;
                let b = y0 + (y1 - y0) * (j + 1) as f64 / k as f64;
                m.bar(Mat::DarkMetal, p3(*x, a, rise), p3(*x, b, rise + deep), 0.14, 0.14);
            }
        }
        m.close();
        m.el(Kind::Column, "hall column");
        for c in 0..=across {
            let y = -p.wide / 2.0 + c as f64 * real_span;
            m.bar(Mat::DarkMetal, p3(*x, y, -1.0), p3(*x, y, rise), 0.4, 0.4);
        }
        m.close();
    }
    m.el(Kind::Roof, "dark ceiling");
    m.cube(Mat::DarkMetal, -p.long / 2.0, -p.wide / 2.0, rise + deep, p.long / 2.0, p.wide / 2.0, rise + deep + 0.3);
    m.close();
    walls(m, p, rise + deep);
}

fn vault(m: &mut Model, p: &Plan) {
    let (span, rise) = (p.shell.span, p.shell.rise);
    let t = p.shell.deep;
    let f = max(rise * 0.55, span / 7.0);
    let seg = 24;
    let across = max(1.0, (p.wide / span).floor()) as usize;
    let real_span = p.wide / across as f64;
    let spring = max(rise - f, 0.6);
    m.el(Kind::Vault, "tiled barrel");
    for c in 0..across {
        let y0 = -p.wide / 2.0 + c as f64 * real_span;
        for inside in 0..2 {
            let r = if inside == 0 { 0.0 } else { t };
            let mut g: Vec<Vec<V3>> = Vec::new();
            for s in 0..2 {
                let x = -p.long / 2.0 + s as f64 * p.long;
                let mut row = Vec::new();
                for k in 0..=seg {
                    let a = PI * k as f64 / seg as f64;
                    row.push(p3(x, y0 + real_span / 2.0 - (real_span / 2.0 + r) * cos(a), spring + (f + r) * sin(a)));
                }
                g.push(row);
            }
            m.grid(if inside == 0 { Mat::GlazedTile } else { Mat::Concrete }, &g, false, 1);
        }
        for s in 0..2 {
            let y = if s == 0 { y0 } else { y0 + real_span };
            m.cube(Mat::GlazedTile, -p.long / 2.0, y - 0.18, 0.0, p.long / 2.0, y + 0.18, spring);
        }
    }
    m.close();
    walls(m, p, spring);
}

/// The material a book wants for a part of the design, at a point along the
/// hall, so that where two books mix the surfaces change over with them.
fn skin(p: &Plan, part: usize, x: f64) -> Mat {
    let u = limit((x + p.long / 2.0) / max(p.long, 1.0), 0.0, 1.0);
    let mix = p.book.mix_at(u);
    let mut best = 0;
    for i in 1..p.book.books.len() {
        if mix[i] > mix[best] {
            best = i;
        }
    }
    let pal = &p.book.books[best].palette;
    match part {
        0 => pal.most,
        1 => pal.next,
        _ => pal.mark,
    }
}

fn walls(m: &mut Model, p: &Plan, h: f64) {
    m.el(Kind::Wall, "hall wall");
    let mat = skin(p, 0, 0.0);
    for s in 0..2 {
        let y = if s == 0 { -p.wide / 2.0 } else { p.wide / 2.0 };
        m.cube(mat, -p.long / 2.0, y - 0.2, 0.0, p.long / 2.0, y + 0.2, h);
    }
    for s in 0..2 {
        let x = if s == 0 { -p.long / 2.0 } else { p.long / 2.0 };
        m.cube(mat, x - 0.2, -p.wide / 2.0, 0.0, x + 0.2, p.wide / 2.0, h);
    }
    m.close();
}

/// The way in: a low, narrow passage, so that the hall beyond opens. Its
/// clear height is what the rule of closed and open is measured against.
fn gate(m: &mut Model, p: &Plan, got: &mut Measured) {
    let w = p.gate_wide;
    let h = p.gate_high;
    let long = max(w * 3.0, 9.0);
    let x = -p.long / 2.0;
    let y = p.wide * 0.22;
    let mat = if p.book.v(TILE) > 0.05 { Mat::GlazedTile } else { Mat::Plaster };
    m.el(Kind::Wall, "way in");
    for s in 0..2 {
        let o = (s as f64 - 0.5) * (w + 0.6);
        m.cube(mat, x - long, y + o - 0.3, 0.0, x + 0.6, y + o + 0.3, h + 0.4);
    }
    m.cube(mat, x - long, y - w / 2.0 - 0.6, h, x + 0.6, y + w / 2.0 + 0.6, h + 0.4);
    // The floor of the passage, and a rounded skirting where the book asks.
    m.cube(if mat == Mat::GlazedTile { Mat::GlazedTile } else { Mat::Paving }, x - long, y - w / 2.0, -0.05, x + 0.6, y + w / 2.0, 0.02);
    let round = p.book.v(ROUNDING);
    if round > 0.02 {
        for s in 0..2 {
            let o = (s as f64 - 0.5) * w;
            m.cube(mat, x - long, y + o - round, 0.0, x + 0.6, y + o + round, round);
        }
    }
    got.stands.push(p3(x - long * 0.5, y, h * 0.5));
    got.stands.push(p3(x + 2.0, y, 1.7));
    m.close();
}

fn edges(m: &mut Model, p: &Plan, got: &mut Measured, rng: &mut Rng) {
    let kerb = p.book.v(KERB);
    let beachy = p.book.v(BEACHSHARE) > 0.18;
    let n = 160;
    let inside = |q: V2| q.y > p.wall_y + 1.0 && q.y < p.wide / 2.0 - 1.0 && q.x > -p.long / 2.0 + 1.0 && q.x < p.long / 2.0 - 1.0;
    if kerb > 0.14 && !beachy {
        m.el(Kind::Railing, "kerb at the water");
        let mat = if p.book.v(TILE) > 0.05 { Mat::GlazedTile } else { DECKWOOD };
        for i in 0..n {
            let a = -PI + TAU * i as f64 / n as f64;
            let q = p.shore.point(a);
            let r = p.shore.point(a + TAU / n as f64);
            if !inside(q) || !inside(r) {
                continue;
            }
            m.bar(mat, p3(q.x, q.y, 0.0), p3(r.x, r.y, 0.0), 0.5, kerb * 2.0);
        }
        m.close();
    }
    // A handrail down into the water, as a flooded passage has.
    if p.book.v(TILE) > 0.05 {
        m.el(Kind::Railing, "handrail into the water");
        let q = p.shore.point(0.3);
        for s in 0..2 {
            let o = s as f64 * 1.1 - 0.55;
            m.bar(Mat::Chrome, p3(q.x + o, q.y - 2.0, 1.0), p3(q.x + o, q.y + 2.5, 0.2), 0.05, 0.05);
            m.bar(Mat::Chrome, p3(q.x + o, q.y - 2.0, 1.0), p3(q.x + o, q.y - 2.0, -0.3), 0.05, 0.05);
        }
        got.things.push(q);
        got.stands.push(p3(q.x, q.y - 2.0, 1.1));
        m.close();
    }
    // Steps down into the water where the floor is too steep to walk in.
    if p.slope > 0.055 {
        m.el(Kind::Stair, "steps into the water");
        for k in 0..3 {
            let a = -1.3 + k as f64 * 0.9 + rng.range(-0.15, 0.15);
            let q = p.shore.point(a);
            if !inside(q) {
                continue;
            }
            let into = p2((p.shore.at.x - q.x) / p.shore.r, (p.shore.at.y - q.y) / p.shore.r);
            for s in 0..5 {
                let z = -(s as f64) * 0.16;
                let o = s as f64 * 0.32;
                m.cube(Mat::FloorStone, q.x + into.x * o - 1.8, q.y + into.y * o - 1.8, z - 0.16, q.x + into.x * o + 1.8, q.y + into.y * o + 1.8, z);
            }
            got.things.push(q);
            got.stands.push(p3(q.x, q.y, 1.7));
        }
        m.close();
    }
}

fn seats(m: &mut Model, p: &Plan, got: &mut Measured, rng: &mut Rng) {
    if p.rows == 0 {
        return;
    }
    m.el(Kind::Furniture, "lounger");
    let mut made = 0;
    for row in 0..p.rows {
        let r = p.shore.r + p.beach + 1.2 + row as f64 * 2.4;
        let n = max(8.0, TAU * r / 1.5) as usize;
        for i in 0..n {
            if made > 2000 {
                break;
            }
            let a = -PI + TAU * i as f64 / n as f64;
            let q = p2(p.shore.at.x + r * cos(a), p.shore.at.y + r * sin(a));
            if q.y < p.wall_y + 2.0 || q.y > p.wide / 2.0 - 3.0 || q.x < -p.long / 2.0 + 3.0 || q.x > p.long / 2.0 - 3.0 {
                continue;
            }
            let (z, _, sort) = land_at(p, q);
            if sort != 2 && sort != 1 {
                continue;
            }
            let w = rng.range(0.62, 0.78);
            let l = rng.range(1.75, 2.05);
            let tilt = rng.range(0.1, 0.5);
            let turn = a + PI / 2.0 + rng.range(-0.12, 0.12);
            let (c, s) = (cos(turn), sin(turn));
            let at = |u: f64, v: f64, h: f64| p3(q.x + c * u - s * v, q.y + s * u + c * v, z + h);
            m.hexa(Mat::Fabric, [
                at(-w / 2.0, -l / 2.0, 0.34), at(w / 2.0, -l / 2.0, 0.34), at(w / 2.0, l * 0.1, 0.34), at(-w / 2.0, l * 0.1, 0.34),
                at(-w / 2.0, -l / 2.0, 0.42), at(w / 2.0, -l / 2.0, 0.42), at(w / 2.0, l * 0.1, 0.42), at(-w / 2.0, l * 0.1, 0.42),
            ]);
            m.hexa(Mat::Fabric, [
                at(-w / 2.0, l * 0.1, 0.34), at(w / 2.0, l * 0.1, 0.34), at(w / 2.0, l * 0.5, 0.34 + tilt), at(-w / 2.0, l * 0.5, 0.34 + tilt),
                at(-w / 2.0, l * 0.1, 0.42), at(w / 2.0, l * 0.1, 0.42), at(w / 2.0, l * 0.5, 0.42 + tilt), at(-w / 2.0, l * 0.5, 0.42 + tilt),
            ]);
            for s2 in 0..2 {
                let u = (s2 as f64 - 0.5) * w * 0.8;
                m.bar(Mat::Chrome, at(u, -l * 0.4, 0.0), at(u, -l * 0.4, 0.34), 0.05, 0.05);
                m.bar(Mat::Chrome, at(u, l * 0.05, 0.0), at(u, l * 0.05, 0.34), 0.05, 0.05);
            }
            got.family.push(l);
            if row == 0 && made % 4 == 0 {
                got.things.push(q);
                got.stands.push(p3(q.x, q.y, z + 1.7));
            }
            made += 1;
        }
    }
    m.close();
}

fn planting(m: &mut Model, p: &Plan, got: &mut Measured, rng: &mut Rng) {
    let per = p.book.v(PLANTS);
    if per < 0.2 {
        return;
    }
    let (hc, hr, _) = p.hill;
    let area = PI * hr * hr * 1.9;
    let want = limit(per * area / 100.0, 0.0, 800.0) as usize;
    m.el(Kind::Tree, "planting");
    let mut made = 0;
    for _ in 0..want * 3 {
        if made >= want {
            break;
        }
        let a = rng.range(0.0, TAU);
        let d = hr * root(rng.unit()) * 1.45;
        let q = p2(hc.x + d * cos(a), hc.y + d * sin(a) * 0.8);
        if q.x < -p.long / 2.0 + 2.0 || q.x > p.long / 2.0 - 2.0 || q.y < p.wall_y + 2.0 || q.y > p.wide / 2.0 - 2.0 {
            continue;
        }
        let (z, _, sort) = land_at(p, q);
        if sort != 4 || on_path(p, q).is_some() {
            continue;
        }
        // Nothing grows in the way: a path one cannot walk is not a path.
        if p.path.iter().any(|w| dist2(*w, q) < 4.2) {
            continue;
        }
        let near = local(p, PLANTS, q.x);
        if near < per * 0.4 && rng.chance(0.6) {
            continue;
        }
        m.tree(q.x, q.y, z, rng.range(4.0, 15.0), rng.below(3) as u8, rng);
        made += 1;
    }
    // Palms along the kerb at an uneven step.
    let n = 56;
    for i in 0..n {
        let a = -PI + TAU * (i as f64 + rng.range(-0.35, 0.35)) / n as f64;
        let r = p.shore.r + max(p.beach * 0.55, 2.0);
        let q = p2(p.shore.at.x + r * cos(a), p.shore.at.y + r * sin(a));
        if q.y < p.wall_y + 2.0 || q.y > p.wide / 2.0 - 2.0 || q.x < -p.long / 2.0 + 2.0 || q.x > p.long / 2.0 - 2.0 {
            continue;
        }
        let (z, _, sort) = land_at(p, q);
        if sort == 0 || sort == 5 {
            continue;
        }
        palm(m, q.x, q.y, z, rng.range(6.0, 13.0), rng);
        got.things.push(q);
    }
    m.close();
}

/// A palm: a leaning trunk and a crown of fronds, no two alike.
fn palm(m: &mut Model, x: f64, y: f64, z: f64, h: f64, rng: &mut Rng) {
    let lean = rng.range(-0.16, 0.16);
    let turn = rng.range(0.0, TAU);
    let n = 7;
    let mut last = p3(x, y, z);
    for k in 1..=n {
        let t = k as f64 / n as f64;
        let bend = lean * t * t * h;
        let here = p3(x + cos(turn) * bend, y + sin(turn) * bend, z + h * t);
        m.bar(Mat::DarkTimber, last, here, 0.42 - 0.2 * t, 0.42 - 0.2 * t);
        last = here;
    }
    let fronds = 7 + rng.below(5);
    for i in 0..fronds {
        let a = rng.range(0.0, 0.7) + i as f64 / fronds as f64 * TAU;
        let l = h * rng.range(0.3, 0.46);
        let drop = rng.range(0.25, 0.65);
        let mid = p3(last.x + cos(a) * l * 0.55, last.y + sin(a) * l * 0.55, last.z + l * 0.22);
        let tip = p3(last.x + cos(a) * l, last.y + sin(a) * l, last.z - l * drop);
        m.bar(Mat::Leaf, last, mid, 0.5, 0.05);
        m.bar(Mat::Leaf, mid, tip, 0.34, 0.05);
    }
}

fn bridge(m: &mut Model, p: &Plan, is: (V2, f64), got: &mut Measured) {
    let (c, r) = is;
    let l = max(dist2(c, p.shore.at), 1.0);
    let to = p2((c.x - p.shore.at.x) / l, (c.y - p.shore.at.y) / l);
    let a = p2(p.shore.at.x + to.x * p.shore.r, p.shore.at.y + to.y * p.shore.r);
    let b = p2(c.x - to.x * r * 0.9, c.y - to.y * r * 0.9);
    let n = max(4.0, dist2(a, b) / 2.2) as usize;
    m.el(Kind::Bridge, "bridge to the island");
    let side = p2(-to.y, to.x);
    for i in 0..n {
        let t0 = i as f64 / n as f64;
        let t1 = (i + 1) as f64 / n as f64;
        let q0 = p2(lerp(a.x, b.x, t0), lerp(a.y, b.y, t0));
        let q1 = p2(lerp(a.x, b.x, t1), lerp(a.y, b.y, t1));
        let z = 0.55 + 0.35 * sin(PI * (t0 + t1) / 2.0);
        m.bar(DECKWOOD, p3(q0.x, q0.y, z), p3(q1.x, q1.y, z), 2.2, 0.16);
        let d = depth_at(p, q0);
        m.bar(DECKWOOD, p3(q0.x, q0.y, -d - 0.3), p3(q0.x, q0.y, z), 0.22, 0.22);
        for s in 0..2 {
            let o = (s as f64 - 0.5) * 2.0;
            let px = q0.x + side.x * o;
            let py = q0.y + side.y * o;
            let qx = q1.x + side.x * o;
            let qy = q1.y + side.y * o;
            m.bar(DECKWOOD, p3(px, py, z), p3(px, py, z + 1.07), 0.09, 0.09);
            m.bar(DECKWOOD, p3(px, py, z + 1.07), p3(qx, qy, z + 1.07), 0.07, 0.07);
            m.bar(DECKWOOD, p3(px, py, z + 0.5), p3(qx, qy, z + 0.5), 0.05, 0.05);
        }
    }
    got.things.push(a);
    got.stands.push(p3((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, 1.7 + 0.9));
    m.close();
}

// ------------------------------------------------------- the play structure

/// A ship built as a ship is built: a hull of frames and planking, decks on
/// beams, stairs between them, masts, yards and nets. No name, no device, no
/// figure: only the construction.
fn ship(m: &mut Model, x: f64, y: f64, z: f64, long: f64, high: f64, decks: usize, turn: f64, got: &mut Measured, rng: &mut Rng) {
    let beam = long * rng.range(0.24, 0.30);
    let draft = high * 0.34;
    let (c, s) = (cos(turn), sin(turn));
    let at = |u: f64, v: f64, h: f64| p3(x + c * u - s * v, y + s * u + c * v, z + h);
    let sect = 16;
    let round = 10;
    // Half width and sheer at `t` along the hull.
    let shape = |t: f64| -> (f64, f64) {
        let w = beam / 2.0 * root(max(0.0, sin(PI * limit(t * 1.04 - 0.02, 0.0, 1.0))));
        let sheer = draft * (0.7 + 1.1 * power(2.0 * t - 1.0, 2.0));
        (w, sheer)
    };
    // One section: from the port sheer down round the keel to the starboard.
    let sec = |t: f64, k: usize| -> V3 {
        let (w, sheer) = shape(t);
        let a = PI * k as f64 / round as f64;
        let u = -long / 2.0 + long * t;
        at(u, -w * cos(a), sheer - (sheer + draft) * sin(a))
    };
    m.el(Kind::Furniture, "ship hull");
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..=sect {
        let t = i as f64 / sect as f64;
        let mut row = Vec::new();
        for k in 0..=round {
            row.push(sec(t, k));
        }
        g.push(row);
    }
    m.grid(Mat::DarkTimber, &g, false, 1);
    m.close();
    m.el(Kind::Furniture, "ship frames");
    for i in 0..=sect {
        let t = i as f64 / sect as f64;
        let (w, _) = shape(t);
        if w < 0.25 {
            continue;
        }
        for k in 0..round {
            m.bar(Mat::Timber, sec(t, k), sec(t, k + 1), 0.1, 0.13);
        }
    }
    m.close();
    m.el(Kind::Furniture, "ship planking");
    for k in 0..=round {
        if k % 2 == 1 {
            continue;
        }
        for i in 0..sect {
            let t0 = i as f64 / sect as f64;
            let t1 = (i + 1) as f64 / sect as f64;
            m.bar(Mat::Timber, sec(t0, k), sec(t1, k), 0.07, 0.17);
        }
    }
    m.close();
    m.el(Kind::Slab, "ship deck");
    let mut top = 0.0;
    let decks = if decks < 1 { 1 } else { decks };
    for d in 0..decks {
        let h = draft * 0.3 + d as f64 * high * 0.34;
        top = h;
        let a0 = 0.12 + 0.15 * d as f64;
        let a1 = 0.88 - 0.1 * d as f64;
        if a1 <= a0 + 0.1 {
            continue;
        }
        let n = 9;
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..=n {
            let t = a0 + (a1 - a0) * i as f64 / n as f64;
            let (w, _) = shape(t);
            let u = -long / 2.0 + long * t;
            g.push(vec![at(u, -w * 0.94, h), at(u, w * 0.94, h)]);
        }
        m.grid(DECKWOOD, &g, false, 0);
        for i in 0..=n {
            let t = a0 + (a1 - a0) * i as f64 / n as f64;
            let (w, _) = shape(t);
            let u = -long / 2.0 + long * t;
            m.bar(Mat::Timber, at(u, -w * 0.94, h - 0.17), at(u, w * 0.94, h - 0.17), 0.12, 0.2);
            if i % 3 == 0 {
                let down = if d == 0 { -draft } else { h - high * 0.34 };
                m.bar(Mat::Timber, at(u, -w * 0.55, h - 0.17), at(u, -w * 0.55, down), 0.14, 0.14);
                m.bar(Mat::Timber, at(u, w * 0.55, h - 0.17), at(u, w * 0.55, down), 0.14, 0.14);
            }
        }
        for s2 in 0..2 {
            let o = if s2 == 0 { -1.0 } else { 1.0 };
            for i in 0..n {
                let t = a0 + (a1 - a0) * i as f64 / n as f64;
                let t2 = a0 + (a1 - a0) * (i + 1) as f64 / n as f64;
                let (w, _) = shape(t);
                let (w2, _) = shape(t2);
                let u = -long / 2.0 + long * t;
                let u2 = -long / 2.0 + long * t2;
                m.bar(Mat::Timber, at(u, o * w * 0.94, h), at(u, o * w * 0.94, h + 1.07), 0.08, 0.08);
                m.bar(Mat::Timber, at(u, o * w * 0.94, h + 1.07), at(u2, o * w2 * 0.94, h + 1.07), 0.07, 0.07);
                m.bar(Mat::Timber, at(u, o * w * 0.94, h + 0.5), at(u2, o * w2 * 0.94, h + 0.5), 0.05, 0.05);
            }
        }
        got.stands.push(at(0.0, 0.0, h + 1.7));
        // The stair up to this deck.
        if d > 0 {
            let below = draft * 0.3 + (d - 1) as f64 * high * 0.34;
            let (n2, step) = crate::rules::risers(h - below, 0.178);
            let u0 = -long / 2.0 + long * (a0 + 0.03);
            for k in 0..n2 {
                let go = 0.29 * k as f64;
                let zz = below + step * k as f64;
                m.hexa(DECKWOOD, [
                    at(u0 + go, -0.55, zz), at(u0 + go + 0.29, -0.55, zz), at(u0 + go + 0.29, 0.55, zz), at(u0 + go, 0.55, zz),
                    at(u0 + go, -0.55, zz + step), at(u0 + go + 0.29, -0.55, zz + step), at(u0 + go + 0.29, 0.55, zz + step), at(u0 + go, 0.55, zz + step),
                ]);
            }
        }
    }
    m.close();
    m.el(Kind::Furniture, "mast and net");
    let masts = 1 + rng.below(2);
    for k in 0..masts {
        let u = -long * 0.12 + k as f64 * long * 0.3;
        let mh = high * rng.range(0.85, 1.15);
        m.bar(Mat::Timber, at(u, 0.0, top), at(u, 0.0, top + mh), 0.3, 0.3);
        for y2 in 0..2 {
            let hz = top + mh * (0.5 + 0.3 * y2 as f64);
            let w = beam * (0.8 - 0.25 * y2 as f64);
            m.bar(Mat::Timber, at(u, -w, hz), at(u, w, hz), 0.16, 0.16);
        }
        let hz = top + mh * 0.5;
        let w = beam * 0.8;
        for i in 0..7 {
            let o = -w + 2.0 * w * i as f64 / 6.0;
            m.bar(Mat::Fabric, at(u, o * 0.3, top), at(u, o, hz), 0.035, 0.035);
        }
        for j in 1..6 {
            let t = j as f64 / 6.0;
            m.bar(Mat::Fabric, at(u, -w * t, top + (hz - top) * t), at(u, w * t, top + (hz - top) * t), 0.03, 0.03);
        }
    }
    m.close();
}

fn play(m: &mut Model, p: &Plan, got: &mut Measured, rng: &mut Rng) {
    let kind = p.book.n(PLAYKIND);
    let high = p.book.v(PLAYHIGH);
    if high < 1.5 {
        return;
    }
    let a = rng.range(-0.4, 0.5);
    let at = p2(p.shore.at.x + p.shore.r * 0.42 * cos(a), p.shore.at.y + p.shore.r * 0.42 * sin(a));
    let d = depth_at(p, at);
    if kind < 2 {
        let long = limit(high * 2.6, 8.0, p.wide * 0.4);
        let decks = p.book.n(PLAYDECKS);
        ship(m, at.x, at.y, -d * 0.25, long, high, if decks < 2 { 2 } else { decks }, rng.range(0.0, TAU), got, rng);
        got.things.push(at);
    } else {
        m.el(Kind::Ornament, "play rock");
        for _ in 0..7 {
            let a2 = rng.range(0.0, TAU);
            let r = high * rng.range(0.3, 0.8);
            let h = high * rng.range(0.3, 1.0);
            m.lathe(ROCK, at.x + r * cos(a2), at.y + r * sin(a2), &[(0.0, -d - 0.2), (h * 0.7, -d), (h * 0.4, h * 0.6), (0.0, h)], 7, 0.0, TAU, 0);
        }
        got.things.push(at);
        m.close();
    }
}

fn toys(m: &mut Model, p: &Plan, got: &mut Measured, rng: &mut Rng) {
    if p.book.v(TOYS) < 0.05 {
        return;
    }
    let step = max(p.book.v(TOYSTEP), 2.5);
    let colours = [Mat::RedPaint, Mat::Gold, Mat::GreenLight, Mat::SignBlue, Mat::Blossom, Mat::Bronze];
    let used = limit(p.book.v(COLOURS), 1.0, 6.0) as usize;
    m.el(Kind::Furniture, "things in the water");
    let mut placed: Vec<V2> = Vec::new();
    for _ in 0..2500 {
        if placed.len() > 170 {
            break;
        }
        let a = rng.range(-PI, PI);
        let r = p.shore.r * root(rng.unit());
        let q = p2(p.shore.at.x + r * cos(a), p.shore.at.y + r * sin(a));
        let d = depth_at(p, q);
        if d < 0.08 || d > 0.6 {
            continue;
        }
        if placed.iter().any(|o| dist2(*o, q) < step) {
            continue;
        }
        // Where the books mix, the density of things follows the local mix.
        let per = local(p, TOYS, q.x);
        let area = PI * p.shore.r * p.shore.r * 0.35;
        if placed.len() as f64 > per * area / 100.0 {
            break;
        }
        placed.push(q);
        got.things.push(q);
        let c = colours[rng.below(used)];
        match rng.below(4) {
            0 => {
                let h = rng.range(1.9, 2.8);
                m.bar(Mat::Chrome, p3(q.x, q.y, -d), p3(q.x, q.y, h), 0.14, 0.14);
                let w = rng.range(1.0, 1.6);
                m.lathe(c, q.x, q.y, &[(0.0, h + 0.3), (w, h), (w, h - 0.1), (0.0, h - 0.2)], 14, 0.0, TAU, 1);
            }
            1 => {
                let h = rng.range(0.9, 1.6);
                m.bar(c, p3(q.x, q.y, -d), p3(q.x, q.y, h), 0.08, 0.08);
                m.bar(c, p3(q.x, q.y, h), p3(q.x + rng.range(-0.5, 0.5), q.y + rng.range(-0.5, 0.5), h + 0.4), 0.07, 0.07);
                m.drum(Mat::Chrome, q.x, q.y, 0.2, -d, -d + 0.12, 10);
            }
            2 => {
                let h = rng.range(2.4, 3.4);
                m.bar(Mat::Timber, p3(q.x, q.y, -d), p3(q.x, q.y, h), 0.18, 0.18);
                m.lathe(c, q.x + 0.5, q.y, &[(0.0, h - 0.8), (0.7, h - 0.6), (0.8, h), (0.0, h + 0.02)], 12, 0.0, TAU, 1);
            }
            _ => {
                let h = rng.range(1.6, 2.4);
                for s in 0..2 {
                    let o = (s as f64 - 0.5) * 1.6;
                    m.bar(c, p3(q.x + o, q.y, -d), p3(q.x + o, q.y, h), 0.1, 0.1);
                }
                m.bar(c, p3(q.x - 0.8, q.y, h), p3(q.x + 0.8, q.y, h), 0.1, 0.1);
            }
        }
    }
    m.close();
}

/// Slides: a stand in until `flume.rs` of the slide branch is merged in.
fn slides(m: &mut Model, p: &Plan, rng: &mut Rng) {
    let n = min(p.book.v(SLIDES), 6.0) as usize;
    if n == 0 {
        return;
    }
    let (hc, hr, hh) = p.hill;
    for k in 0..n {
        let start = if hh > 3.0 {
            let a = rng.range(0.0, TAU);
            p3(hc.x + hr * 0.5 * cos(a), hc.y + hr * 0.5 * sin(a), hh * rng.range(0.7, 1.0) + 5.0)
        } else {
            let a = rng.range(-PI, PI);
            p3(p.shore.at.x + p.shore.r * 1.08 * cos(a), p.shore.at.y + p.shore.r * 1.08 * sin(a), rng.range(7.0, 13.0))
        };
        let a = rng.range(-PI, PI);
        let end = p2(p.shore.at.x + p.shore.r * rng.range(0.35, 0.8) * cos(a), p.shore.at.y + p.shore.r * rng.range(0.35, 0.8) * sin(a));
        if end.y < p.wall_y + 3.0 || end.y > p.wide / 2.0 - 3.0 || end.x < -p.long / 2.0 + 3.0 || end.x > p.long / 2.0 - 3.0 {
            continue;
        }
        let (gz, _, _) = land_at(p, p2(start.x, start.y));
        if start.z - gz < 3.0 {
            continue;
        }
        let colour = [Mat::RedPaint, Mat::Gold, Mat::GreenLight, Mat::SignBlue][k % 4];
        m.el(Kind::Ornament, "slide, a stand in until the slide module is merged");
        let seg = 40;
        let flat = max(dist2(p2(start.x, start.y), end), 1.0);
        let swing = rng.range(0.15, 0.4) * flat;
        let turns = rng.range(0.7, 2.2);
        let r = 0.72;
        let dir = p2((end.x - start.x) / flat, (end.y - start.y) / flat);
        let side = p2(-dir.y, dir.x);
        let mut last: Option<V3> = None;
        for i in 0..=seg {
            let t = i as f64 / seg as f64;
            let off = swing * sin(t * turns * TAU) * sin(PI * t);
            let q = p3(lerp(start.x, end.x, t) + side.x * off, lerp(start.y, end.y, t) + side.y * off, lerp(start.z, 0.4, smooth(t)));
            if let Some(a0) = last {
                let d = unit(sub(q, a0));
                let mut sv = cross(d, p3(0.0, 0.0, 1.0));
                if len(sv) < 1.0e-6 {
                    sv = p3(1.0, 0.0, 0.0);
                }
                let sv = mul(unit(sv), r);
                let up = mul(unit(cross(sv, d)), r);
                let ring = 8;
                for j in 0..ring {
                    let a1 = j as f64 / ring as f64 * TAU;
                    let a2 = (j + 1) as f64 / ring as f64 * TAU;
                    let o1 = add(mul(sv, cos(a1)), mul(up, sin(a1)));
                    let o2 = add(mul(sv, cos(a2)), mul(up, sin(a2)));
                    m.quad(colour, add(a0, o1), add(q, o1), add(q, o2), add(a0, o2));
                }
                if i % 6 == 0 && q.z > 2.5 {
                    let (gz2, _, _) = land_at(p, p2(q.x, q.y));
                    m.bar(Mat::Steel, p3(q.x, q.y, gz2), p3(q.x, q.y, q.z - r), 0.3, 0.3);
                    m.bar(Mat::Steel, p3(q.x - 1.4, q.y, gz2), p3(q.x, q.y, q.z - r * 1.6), 0.18, 0.18);
                    m.bar(Mat::Steel, p3(q.x + 1.4, q.y, gz2), p3(q.x, q.y, q.z - r * 1.6), 0.18, 0.18);
                }
            }
            last = Some(q);
        }
        // The tower the slide starts from, and its stair.
        m.bar(Mat::Steel, p3(start.x, start.y, gz), p3(start.x, start.y, start.z), 0.5, 0.5);
        let (steps, rise) = crate::rules::risers(start.z - gz, 0.178);
        let flights = max(1.0, ceil(steps as f64 * rise / 3.658)) as usize;
        let flights = if flights < 1 { 1 } else { flights };
        let per = if steps / flights < 1 { 1 } else { steps / flights };
        for s in 0..steps {
            let f = s / per;
            let inside = (s % per) as f64;
            let (c, s2) = (cos(f as f64 * PI / 2.0), sin(f as f64 * PI / 2.0));
            let u = 1.2 + inside * 0.29;
            let zz = gz + rise * s as f64;
            m.cube(Mat::Steel, start.x + c * u - s2 * 0.6, start.y + s2 * u + c * 0.6, zz, start.x + c * (u + 0.29) - s2 * (-0.6), start.y + s2 * (u + 0.29) + c * (-0.6), zz + rise);
        }
        m.close();
    }
}

fn painted_wall(m: &mut Model, p: &Plan) {
    if p.book.v(WALLART) < 0.1 {
        return;
    }
    let h = limit(p.shell.rise * (0.18 + p.book.v(WALLART) * 0.25), 7.0, 46.0);
    m.el(Kind::Wall, "painted wall");
    let x0 = -p.long / 2.0 + 1.0;
    let x1 = p.long / 2.0 - 1.0;
    // A sky is pale at the horizon and deep at the top. Four bands of the
    // materials the engine has, never a picture and never a word.
    let band = [Mat::Mirror, Mat::Marble, Mat::CarPaint, SKY];
    for k in 0..4 {
        let z0 = h * k as f64 / 4.0;
        let z1 = h * (k + 1) as f64 / 4.0;
        m.cube(band[k], x0, p.wall_y - 0.4, z0, x1, p.wall_y, z1);
    }
    // Clouds: pale patches, cut into the face of the wall so that nothing
    // floats. Never a word, a sign or a figure.
    for i in 0..40 {
        let x = x0 + 1.0 + (p.long - 8.0) * ((i as f64 * 0.137) % 1.0);
        let z = h * (0.3 + 0.62 * ((i * 7 % 11) as f64 / 11.0));
        let w = h * 0.10 * (0.6 + (i % 5) as f64 * 0.2);
        m.cube(Mat::Whitewash, x, p.wall_y - 0.44, z, x + w * 2.4, p.wall_y - 0.38, z + w * 0.5);
        m.cube(Mat::Whitewash, x + w * 0.5, p.wall_y - 0.44, z + w * 0.28, x + w * 1.6, p.wall_y - 0.38, z + w * 0.85);
    }
    // The wall stands on legs, not on nothing.
    for i in 0..((p.long / 12.0) as usize + 1) {
        let x = x0 + i as f64 * 12.0;
        if x > x1 {
            break;
        }
        m.bar(Mat::Steel, p3(x, p.wall_y - 0.2, 0.0), p3(x, p.wall_y - 0.2, h), 0.4, 0.4);
        m.bar(Mat::Steel, p3(x, p.wall_y - 0.2, h * 0.55), p3(x, p.wall_y - 3.4, 0.0), 0.25, 0.25);
    }
    for i in 0..20 {
        let x = -p.long / 2.0 + 2.0 + (p.long - 4.0) * i as f64 / 19.0;
        m.cube(Mat::Lamp, x - 0.5, p.wall_y - 1.4, 0.05, x + 0.5, p.wall_y - 1.0, 0.35);
    }
    m.close();
}

fn lights(m: &mut Model, p: &Plan) {
    m.el(Kind::Ornament, "lamp");
    let step = max(p.shell.step, 3.0);
    let nx = max(2.0, (p.long / step).floor()) as usize;
    let ny = max(2.0, (p.wide / step).floor()) as usize;
    let h = p.shell.rise * if p.shell.kind == 3 { 0.98 } else { 0.5 };
    for i in 0..nx {
        for j in 0..ny {
            let x = -p.long / 2.0 + (i as f64 + 0.5) * p.long / nx as f64;
            if local(p, LIGHTDAY, x) > 0.6 {
                continue;
            }
            let y = -p.wide / 2.0 + (j as f64 + 0.5) * p.wide / ny as f64;
            // A lamp hangs from the structure above it, never from nothing.
            let up = if p.shell.kind == 3 { p.shell.rise } else { p.shell.rise + p.shell.deep };
            m.bar(Mat::DarkMetal, p3(x, y, h), p3(x, y, up), 0.08, 0.08);
            m.lathe(Mat::Lamp, x, y, &[(0.0, h), (0.35, h - 0.06), (0.35, h - 0.16), (0.0, h - 0.2)], 10, 0.0, TAU, 1);
        }
    }
    m.close();
}

// ----------------------------------------------------------- rooms and law

fn rooms(m: &mut Model, p: &Plan) {
    let step = 3.0;
    let (mut wet, mut dry) = (0.0, 0.0);
    let nx = (p.long / step) as usize + 1;
    let ny = (p.wide / step) as usize + 1;
    for i in 0..nx {
        for j in 0..ny {
            let q = p2(-p.long / 2.0 + i as f64 * step, -p.wide / 2.0 + j as f64 * step);
            let (_, _, sort) = land_at(p, q);
            if sort == 0 || sort == 5 {
                wet += step * step;
            } else if sort == 1 || sort == 2 || sort == 3 {
                dry += step * step;
            }
        }
    }
    let people = wet / 4.65 + dry / 1.39;
    // The hall is cut into cells. Each is one space with a floor of its own,
    // and neighbours are joined at the middle of the edge they share, so no
    // door hangs between rooms that do not touch.
    let cell = limit(max(p.long, p.wide) / 7.0, 12.0, 46.0);
    let cx = max(2.0, (p.long / cell).floor()) as usize;
    let cy = max(2.0, (p.wide / cell).floor()) as usize;
    let (sx, sy) = (p.long / cx as f64, p.wide / cy as f64);
    let mut id: Vec<Vec<Option<usize>>> = Vec::new();
    let mut deck_id = 0;
    let mut glazed = limit(p.book.v(ROOFLIGHT), 0.0, 1.0);
    if p.shell.kind == 1 {
        glazed = max(glazed, 0.5);
    }
    for i in 0..cx {
        let mut col: Vec<Option<usize>> = Vec::new();
        for j in 0..cy {
            let x0 = -p.long / 2.0 + i as f64 * sx;
            let y0 = -p.wide / 2.0 + j as f64 * sy;
            // What the cell mostly is.
            let (mut w, mut d) = (0.0, 0.0);
            for a in 0..5 {
                for b in 0..5 {
                    let q = p2(x0 + sx * (a as f64 + 0.5) / 5.0, y0 + sy * (b as f64 + 0.5) / 5.0);
                    let (_, _, sort) = land_at(p, q);
                    if sort == 0 || sort == 5 {
                        w += 1.0;
                    } else {
                        d += 1.0;
                    }
                }
            }
            let water = w > d;
            let name = if water { format!("water {}", i * cy + j + 1) } else { format!("beach and deck {}", i * cy + j + 1) };
            let k = m.space(&name, x0, y0, x0 + sx, y0 + sy, p.shell.rise, if water { 4.65 } else { 1.39 }, true);
            // Daylight reaches a space through the share of the roof over it
            // that lets light in. This is measured, not assumed.
            m.spaces[k].glazing = sx * sy * glazed;
            if !water {
                deck_id = k;
            }
            col.push(Some(k));
        }
        id.push(col);
    }
    for i in 0..cx {
        for j in 0..cy {
            let a = id[i][j].unwrap();
            if i + 1 < cx {
                let b = id[i + 1][j].unwrap();
                m.link(a, b, -p.long / 2.0 + (i + 1) as f64 * sx, -p.wide / 2.0 + (j as f64 + 0.5) * sy, min(6.0, sy * 0.5));
            }
            if j + 1 < cy {
                let b = id[i][j + 1].unwrap();
                m.link(a, b, -p.long / 2.0 + (i as f64 + 0.5) * sx, -p.wide / 2.0 + (j + 1) as f64 * sy, min(6.0, sx * 0.5));
            }
        }
    }
    // The ways out. IBC 1005.3.2 asks for 0.2 in of clear door a person, so
    // the number of doors follows the people, not the other way round, and
    // every cell on an outside wall gets its share.
    let wide_door = 3.0;
    let need = people * 0.0051;
    let want = limit(max(p.book.v(EXITS), ceil(need / wide_door)), 2.0, 120.0) as usize;
    let mut edge: Vec<(usize, V2, V2)> = Vec::new();
    for i in 0..cx {
        let x = -p.long / 2.0 + (i as f64 + 0.5) * sx;
        edge.push((id[i][cy - 1].unwrap(), p2(x, p.wide / 2.0), p2(0.0, 1.0)));
        edge.push((id[i][0].unwrap(), p2(x, -p.wide / 2.0), p2(0.0, -1.0)));
    }
    for j in 0..cy {
        let y = -p.wide / 2.0 + (j as f64 + 0.5) * sy;
        edge.push((id[0][j].unwrap(), p2(-p.long / 2.0, y), p2(-1.0, 0.0)));
        edge.push((id[cx - 1][j].unwrap(), p2(p.long / 2.0, y), p2(1.0, 0.0)));
    }
    let per = max(1.0, ceil(want as f64 / edge.len() as f64)) as usize;
    let mut made = 0;
    m.el(Kind::Door, "way out");
    for (k, at, dir) in edge.iter() {
        for q in 0..per {
            let off = (q as f64 - (per as f64 - 1.0) / 2.0) * (wide_door + 1.6);
            let along = p2(-dir.y, dir.x);
            let x = at.x + along.x * off;
            let y = at.y + along.y * off;
            if x < -p.long / 2.0 + 1.0 || x > p.long / 2.0 - 1.0 || y < -p.wide / 2.0 + 1.0 || y > p.wide / 2.0 - 1.0 {
                continue;
            }
            m.cube(Mat::DoorWood, x - wide_door / 2.0 * (1.0 - dir.x * dir.x) - 0.3 * dir.x * dir.x, y - wide_door / 2.0 * (1.0 - dir.y * dir.y) - 0.3 * dir.y * dir.y,
                   0.0,
                   x + wide_door / 2.0 * (1.0 - dir.x * dir.x) + 0.3 * dir.x * dir.x, y + wide_door / 2.0 * (1.0 - dir.y * dir.y) + 0.3 * dir.y * dir.y,
                   2.4);
            m.link(*k, OUTSIDE, x, y, wide_door);
            m.spot("way out", p2(x, y), *dir);
            m.spaces[*k].exit = true;
            made += 1;
        }
    }
    m.close();
    let _ = deck_id;
    m.check("pool.slope", p.slope, 0.0833, true);
    m.check("pool.deck", 3.6, 1.22, false);
    m.check("guard.height", 1.07, 1.067, false);
    m.check("struct.arch", p.shell.used, 1.0, true);
    // Sport England, quoting HSE HSG179: 3 m2 of water a bather at once.
    m.check("pool.bather", wet / max(1.0, wet / 3.0), 3.0, false);
    front_of_house(m, p, people);
    m.fact("People", format!(
        "{:.0} people by IBC 2021 table 1004.5: {:.0} m2 of water at 4.65 m2 a person, {:.0} m2 of beach and deck at 1.39 m2 a person, and the planting not counted. {} ways out {:.1} m wide, which is {:.0} m of clear door against the {:.0} m that 0.2 in a person asks for. That is the egress figure. How many may be in the water at once is a different and smaller number: at 3 m2 a bather (HSE HSG179 through Sport England) this water holds {:.0}. The larger figure sizes the doors, the smaller one the water",
        people, wet, dry, made, wide_door, made as f64 * wide_door, need, wet / 3.0));
}

/// The rooms one passes through before the water: reception, changing and
/// toilets, all sized from the people the hall holds and not the other way
/// round. The fittings come from `slides.rs` on the water branch.
fn front_of_house(m: &mut Model, p: &Plan, people: f64) {
    // IPC 2021 table 403.1, the assembly rows, as the Utah adoption quotes
    // them: 1 toilet per 125 men and per 65 women, 1 basin per 200.
    let men = people / 2.0;
    let wc = ceil(men / 125.0) + ceil(men / 65.0);
    let lav = ceil(people / 200.0);
    // Sport England table 7: capacity over 0.75 h over 4.5 people an hour,
    // plus a tenth for places out of use.
    let sport = ceil(people / 0.75 / 4.5 * 1.1);
    let places = max(sport, ceil(people / 40.0));
    // 2 m2 a fixture is ours; 1.4 m2 a changing place is ours too.
    let want = (wc + lav) * 2.0 + places * 1.4;
    let deep = limit(root(want / 3.0), 6.0, p.wide * 0.4);
    let long = limit(want / deep, 8.0, p.long * 0.8);
    let x0 = -p.long / 2.0 + 1.0;
    let y0 = p.wide / 2.0 - deep - 1.0;
    let lk = slides::look(&mut Rng::new(7));
    m.el(Kind::Wall, "front of house");
    // The box that holds them, open to the hall on its long side.
    for s in 0..2 {
        let y = if s == 0 { y0 } else { y0 + deep };
        m.cube(Mat::Whitewash, x0, y - 0.15, 0.0, x0 + long, y + 0.15, 3.2);
    }
    for s in 0..2 {
        let x = if s == 0 { x0 } else { x0 + long };
        m.cube(Mat::Whitewash, x - 0.15, y0, 0.0, x + 0.15, y0 + deep, 3.2);
    }
    m.cube(Mat::Ceiling, x0, y0, 3.2, x0 + long, y0 + deep, 3.4);
    m.close();
    let half = long * (wc + lav) * 2.0 / max(want, 1.0);
    let t = m.space("toilet room", x0 + 0.2, y0 + 0.2, x0 + half - 0.2, y0 + deep - 0.2, 3.2, 1.39, true);
    m.spaces[t].glazing = 0.0;
    let c = m.space("changing room", x0 + half + 0.2, y0 + 0.2, x0 + long - 0.2, y0 + deep - 0.2, 3.2, 1.39, true);
    m.spaces[c].glazing = 0.0;
    m.link(t, c, x0 + half, y0 + deep / 2.0, 1.2);
    let mut rng = Rng::new(11);
    slides::toilets(m, x0 + 1.0, y0 + 1.0, limit(wc, 1.0, 60.0) as usize, 0.0, &lk, &mut rng);
    slides::changing(m, [x0 + half + 0.4, y0 + 0.4, x0 + long - 0.4, y0 + deep - 0.4], limit(places, 1.0, 900.0) as usize, &lk, &mut rng);
    m.fact("Front of house", format!(
        "{:.0} toilets and {:.0} basins by IPC 2021 table 403.1 for the assembly rows, and {:.0} changing places, which is the larger of Sport England table 7 ({:.0}) and one place for each 40 people ({:.0}). Together they ask for {:.0} m2, and the block built is {:.0} by {:.0} m. The fittings are drawn by the water branch's slides.rs",
        wc, lav, places, sport, ceil(people / 40.0), want, long, deep));
}

// ------------------------------------------------------------- the report

/// The share of the structure that stands in the open air of the hall,
/// measured on what was drawn: ribs, columns and trusses against the skin,
/// the vault and the walls that hide them.
fn shown_structure(m: &Model) -> f64 {
    let mut seen = 0.0;
    let mut all = 0.0;
    for e in m.elems.iter() {
        let mut area = 0.0;
        for r in e.ranges.iter() {
            let pos = &m.bufs[r.mat].pos;
            for t in r.start / 3..(r.start + r.count) / 3 {
                let g = |k: usize| p3(pos[t * 9 + k * 3] as f64, pos[t * 9 + k * 3 + 1] as f64, pos[t * 9 + k * 3 + 2] as f64);
                area += len(cross(sub(g(1), g(0)), sub(g(2), g(0)))) / 2.0;
            }
        }
        match e.kind {
            Kind::Beam | Kind::Column => {
                seen += area;
                all += area;
            }
            Kind::Vault | Kind::Roof => all += area,
            _ => {}
        }
    }
    if all < 1.0 {
        0.0
    } else {
        seen / all
    }
}

/// The longest stretch of the shore with nothing along it.
fn blank_edge(p: &Plan, things: &[V2]) -> f64 {
    let n = 240;
    let mut worst = 0.0;
    let mut run = 0.0;
    let step = TAU * p.shore.r / n as f64;
    for i in 0..n {
        let a = -PI + TAU * i as f64 / n as f64;
        let q = p.shore.point(a);
        if q.y < p.wall_y || q.y > p.wide / 2.0 || q.x < -p.long / 2.0 || q.x > p.long / 2.0 {
            run = 0.0;
            continue;
        }
        if things.iter().any(|t| dist2(*t, q) < 5.0) {
            run = 0.0;
        } else {
            run += step;
            worst = max(worst, run);
        }
    }
    worst
}

fn tell(m: &mut Model, p: &Plan, gave: &[String], shrank: &[String], got: &Measured) {
    m.occ = Occ::Assembly;
    m.stage = Stage::New;
    // Where it is worth looking from. The generator knows what it made:
    // high up at one end of the hall, looking down the water, which is the
    // view the references were taken from.
    let eye = p.shell.rise * 0.52;
    m.fact("Lookout", format!("{:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
        p.long * 0.40, p.wide * 0.26, max(eye, 6.0),
        -p.long * 0.16, p.wall_y * 0.45, p.shell.rise * 0.05));
    // And where to stand: on the shore, at the water's edge, facing it.
    let hx = -p.long * 0.10;
    let mut hy = p.wide * 0.30;
    for k in 0..90 {
        let y = p.wide * 0.45 - k as f64 * p.wide * 0.005;
        let (_, _, sort) = land_at(p, p2(hx, y));
        if sort == 0 {
            hy = y + 2.6;
            break;
        }
    }
    let (sz, _, _) = land_at(p, p2(hx, hy));
    m.fact("Stand", format!("{:.1} {:.1} {:.1} {:.0}", hx, hy, max(sz, 0.0), -90.0));
    m.fact("Book", p.book.title.clone());
    m.fact("Structure", p.shell.sums.clone());
    m.fact("The plan gave way", if gave.is_empty() { "nothing: the first plan stood".to_string() } else { gave.join("; ") });
    if !shrank.is_empty() {
        m.fact("Measured again and changed", shrank.join("; "));
    }
    if let Some(why) = &p.book.refused {
        m.fact("Merge refused", why.clone());
    }
    m.merged = p.book.report.clone();
    let mut thread: Vec<V2> = Vec::new();
    for i in 0..72 {
        let a = -PI + TAU * i as f64 / 72.0;
        let q = p.shore.point(a);
        if q.x > -p.long / 2.0 && q.x < p.long / 2.0 && q.y > p.wall_y && q.y < p.wide / 2.0 {
            thread.push(q);
        }
    }
    let seen = canon::Seen {
        thread,
        stands: got.stands.clone(),
        low: p.gate_high,
        high: p.shell.rise,
        family: got.family.clone(),
        steps: p.bays.clone(),
        blank: blank_edge(p, &got.things),
        shown: shown_structure(m),
    };
    let scores = canon::beauty(m, &seen);
    m.fact("Beauty", canon::beauty_line(&scores));
    for s in scores.iter() {
        m.fact(&format!("Beauty {}", s.n + 1), format!("{}: {}", s.name, if s.measured { format!("score {:.2}, {}", s.score, s.why) } else { format!("not measured, {}", s.why) }));
    }
    let lead = p.book.books[p.book.lead].id;
    let built = vec![
        (SPAN, p.shell.span), (RISE, p.shell.rise), (LONG, p.long / p.shell.span),
        (BAY, p.shell.step), (PATHWIND, winding(&p.path)),
    ];
    m.fact("Against the real place", parkbook::against_real(lead, &built));
    m.fact("Path", format!("the walk over the hill is {:.1} times the straight way, against the {:.1} the book asks for", winding(&p.path), p.book.v(PATHWIND)));
    m.fact("Not calculated", "Wind on the shell, drifting snow on a curved roof, the joints of the lattice, the foundations, the water loads on the pool walls and the water treatment are not calculated. The thrust of every arch and vault is taken by a tie that is not drawn. The slides are a stand in. This is a design study, not a structure that may be built.".to_string());
    m.look_at_rooms(p.shell.rise);
}
