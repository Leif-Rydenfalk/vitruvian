//! The numbers every part of the structure library is sized by: what things
//! are made of, how strong they are, how a piece on two supports is checked,
//! and the shape of the answer that a generator gets back.
//!
//! Units are metres, kN and kN per m2 throughout. A stress of 1 MPa is
//! 1000 kN per m2.
//!
//! Where a value is taken from a standard, the clause is named. Where it is
//! remembered rather than read, it says so in the source line, and the word
//! "estimated" appears. Nothing here is invented and then dressed up as a
//! code value.
//!
//! What is NOT in this file: fire, durability, creep of timber, shrinkage,
//! temperature, fatigue, and the partial factors of any one country's
//! national annex. See `frame.rs` for the whole list of what the library
//! does not cover.

use crate::math::*;
use crate::model::*;

/// 1 MPa in kN per m2.
pub const MPA: f64 = 1000.0;
/// 1 pound per square inch in kN per m2.
pub const PSI: f64 = 6.894757;
/// 1 pound per square foot in kN per m2.
pub const PSF: f64 = 0.04788;
pub const INCH: f64 = 0.0254;
/// Weight of one tonne, in kN.
pub const G: f64 = 9.80665;

/// `x` raised to a power that is not negative, by square roots alone, because
/// the house rule allows no library maths.
pub fn power(x: f64, e: f64) -> f64 {
    crate::bones::power(x, e)
}

/// Size without a sign.
pub fn size(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

/// Two places after the point, for text.
pub fn tidy(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// Millimetres, rounded, for text.
pub fn mm(x: f64) -> i64 {
    (x * 1000.0 + 0.5) as i64
}

/// What a piece may be made of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stuff {
    /// Sawn softwood, Hem-Fir No. 2, as a modern floor is framed.
    Softwood,
    /// European oak of strength class D30, as old carpentry is framed.
    Oak,
    /// Glued laminated softwood, GL24h.
    Glulam,
    /// Clay brick in cement mortar, as built since about 1900.
    Brick,
    /// Brick or dressed stone in lime mortar, as built before that.
    LimeBrick,
    /// Dressed stone laid in courses, in lime mortar.
    Ashlar,
    /// Broken stone and mortar between two dressed faces.
    Rubble,
    /// Reinforced concrete.
    Concrete,
    /// Structural steel.
    Steel,
}

/// The numbers one material is sized by. Stresses are what may be used in
/// service, not the strength at failure: the factor of safety of the standard
/// named in `source` is already inside them.
pub struct Book {
    pub name: &'static str,
    /// Bending, kN per m2.
    pub bend: f64,
    /// Shear along the piece, kN per m2.
    pub shear: f64,
    /// Compression, kN per m2.
    pub press: f64,
    /// Tension. Masonry is taken as having none, after Heyman.
    pub pull: f64,
    /// Stiffness, kN per m2.
    pub e: f64,
    /// Weight, kN per m3.
    pub heavy: f64,
    /// How the material is drawn.
    pub mat: Mat,
    pub source: &'static str,
}

/// The book of a material.
pub fn book(s: Stuff) -> Book {
    match s {
        Stuff::Softwood => Book {
            name: "softwood", bend: 850.0 * PSI, shear: 150.0 * PSI, press: 1300.0 * PSI, pull: 525.0 * PSI,
            e: 1.3e6 * PSI, heavy: 5.0, mat: Mat::Timber,
            source: "Hem-Fir No. 2, NDS Supplement table 4A, as quoted by Purdue CE 479; weight 500 kg per m3 is ours",
        },
        Stuff::Oak => Book {
            // D30 of EN 338: fm,k 30, fc,0,k 23, fv,k 3.0, E0,mean 10 GPa,
            // characteristic density 530 kg per m3. Service values use
            // kmod 0.8 for service class 2 and medium term loading, and the
            // material factor 1.3 of EN 1995-1-1 table 2.3.
            name: "oak", bend: 30.0 * MPA * 0.8 / 1.3, shear: 3.0 * MPA * 0.8 / 1.3, press: 23.0 * MPA * 0.8 / 1.3,
            pull: 18.0 * MPA * 0.8 / 1.3, e: 10.0e3 * MPA, heavy: 7.2, mat: Mat::Oak,
            source: "EN 338 class D30 with kmod 0.8 and the material factor 1.3 of EN 1995-1-1 table 2.3; the class values are remembered, not read, so estimated",
        },
        Stuff::Glulam => Book {
            // GL24h of EN 14080.
            name: "glulam", bend: 24.0 * MPA * 0.8 / 1.25, shear: 3.5 * MPA * 0.8 / 1.25, press: 24.0 * MPA * 0.8 / 1.25,
            pull: 19.2 * MPA * 0.8 / 1.25, e: 11.5e3 * MPA, heavy: 4.2, mat: Mat::Timber,
            source: "GL24h of EN 14080 with kmod 0.8 and the material factor 1.25 of EN 1995-1-1 table 2.3; estimated, the table was not read",
        },
        Stuff::Brick => Book {
            // Allowable compression for unreinforced clay masonry by the
            // working stress method: a quarter of f'm, with f'm about
            // 1500 psi for clay units in type N mortar.
            name: "brick", bend: 0.0, shear: 25.0 * PSI, press: 0.25 * 1500.0 * PSI, pull: 0.0,
            e: 700.0 * 1500.0 * PSI, heavy: 19.0, mat: Mat::Brick,
            source: "TMS 402 / ACI 530 allowable stress design, as set out in Brick Industry Association Technical Note 42; E is 700 f'm of the same note; estimated",
        },
        Stuff::LimeBrick => Book {
            // Lime mortar is much weaker than cement mortar, and old work is
            // never as sound as new. Conservation practice puts the working
            // compressive stress of sound historic brickwork near 0.7 MPa.
            name: "brick in lime mortar", bend: 0.0, shear: 0.05 * MPA, press: 0.7 * MPA, pull: 0.0,
            e: 2.0e3 * MPA, heavy: 18.0, mat: Mat::Brick,
            source: "ours, after the working stresses quoted for historic lime mortar brickwork in conservation practice; estimated, no standard was read",
        },
        Stuff::Ashlar => Book {
            // Dressed limestone in lime mortar. The stone itself takes far
            // more; the mortar bed and the dressing govern.
            name: "ashlar", bend: 0.0, shear: 0.1 * MPA, press: 2.0 * MPA, pull: 0.0,
            e: 8.0e3 * MPA, heavy: 22.0, mat: Mat::Limestone,
            source: "ours, after the working stresses usual for dressed limestone in lime mortar; estimated, no standard was read",
        },
        Stuff::Rubble => Book {
            // Two dressed faces with broken stone and mortar between, as a
            // castle wall is built. The core is the weak part.
            name: "rubble", bend: 0.0, shear: 0.04 * MPA, press: 0.5 * MPA, pull: 0.0,
            e: 2.0e3 * MPA, heavy: 21.0, mat: Mat::Stone,
            source: "ours, after the working stresses usual for lime mortared rubble with a weak core; estimated, no standard was read",
        },
        Stuff::Concrete => Book {
            // C30/37. The sizing routines use the full ACI or Eurocode method
            // where it matters; these are the plain numbers.
            name: "concrete", bend: 0.0, shear: 0.5 * MPA, press: 30.0 * MPA / 1.5 * 0.85, pull: 0.0,
            e: 33.0e3 * MPA, heavy: 25.0, mat: Mat::Concrete,
            source: "C30/37 of EN 1992-1-1 with the material factor 1.5 and the long term factor 0.85 of section 3.1.6; ACI 318-19 is used in the sizing itself",
        },
        Stuff::Steel => Book {
            // S355 in Europe, close to A992 grade 50 in the United States.
            name: "steel", bend: 355.0 * MPA / 1.5, shear: 355.0 * MPA / 1.5 / 1.732, press: 355.0 * MPA / 1.5,
            pull: 355.0 * MPA / 1.5, e: 210.0e3 * MPA, heavy: 78.5, mat: Mat::Steel,
            source: "S355 of EN 10025, held to two thirds of yield, which is close to the 1.67 safety factor of AISC 360 allowable strength design",
        },
    }
}

/// Whether the material is masonry, which has no tension to count on.
pub fn stone(s: Stuff) -> bool {
    matches!(s, Stuff::Brick | Stuff::LimeBrick | Stuff::Ashlar | Stuff::Rubble)
}

/// Whether the material is wood.
pub fn wood(s: Stuff) -> bool {
    matches!(s, Stuff::Softwood | Stuff::Oak | Stuff::Glulam)
}

/// One member of an assembly, in the local frame of the piece: x runs along
/// the span from the first bearing, y across it, z up from the bearing.
#[derive(Clone)]
pub struct Piece {
    /// What it is called: rafter, collar, joist, lintel, voussoir, tie.
    pub name: &'static str,
    pub a: V3,
    pub b: V3,
    /// Breadth across the piece, m.
    pub w: f64,
    /// Depth of the piece, m.
    pub d: f64,
    pub mat: Mat,
}

/// A buildable assembly: what to make it of, what it weighs, how deep it is,
/// what it pushes sideways, and the members that draw it.
#[derive(Clone)]
pub struct Build {
    /// What it is, in words a drawing can carry.
    pub what: String,
    pub parts: Vec<Piece>,
    /// Depth the assembly takes below the floor it carries, m.
    pub depth: f64,
    /// Weight of the assembly itself, kN per m2 of the plan it covers, or
    /// kN per m of length for a wall.
    pub weight: f64,
    /// Sideways push at each bearing, kN per m. Zero for a beam.
    pub thrust: f64,
    /// Length of bearing each end needs, m.
    pub bearing: f64,
    /// Spacing of the repeating member, m. Zero where there is none.
    pub spacing: f64,
    /// The worst demand as a share of what the member can take, 0 to 1.
    pub used: f64,
    /// True where the thrust line leaves the middle third, so joints open on
    /// one face. The piece still stands, by Heyman's safe theorem, as long
    /// as the line stays inside the masonry: this is how almost every old
    /// dome and vault actually works, cracks and all. It is not a fault, but
    /// a generator should know, because a cracked arch moves.
    pub cracks: bool,
    /// Where the numbers come from.
    pub source: &'static str,
}

impl Build {
    pub fn new(what: String, source: &'static str) -> Build {
        Build { what, parts: Vec::new(), depth: 0.0, weight: 0.0, thrust: 0.0, bearing: 0.0, spacing: 0.0, used: 0.0, cracks: false, source }
    }
    pub fn add(&mut self, name: &'static str, a: V3, b: V3, w: f64, d: f64, mat: Mat) {
        self.parts.push(Piece { name, a, b, w, d, mat });
    }
    /// The longest member in it, for a sanity check on what a yard can carry.
    pub fn longest(&self) -> f64 {
        self.parts.iter().map(|p| len(sub(p.b, p.a))).fold(0.0, max)
    }
}

/// Why the library will not build what was asked for, and what the plan must
/// change to instead. A generator that gets this must change the plan: it may
/// not change the check.
#[derive(Clone)]
pub struct Why {
    /// What fails, in a few words.
    pub what: String,
    /// What would work: a shorter span, a thicker wall, another roof.
    pub instead: String,
    /// The number asked for and the number allowed, in the units of `unit`.
    pub got: f64,
    pub limit: f64,
    pub unit: &'static str,
    /// The rule and where it comes from.
    pub source: &'static str,
}

/// What the library answers.
pub type Answer = Result<Build, Why>;

/// A refusal.
pub fn no(what: &str, instead: &str, got: f64, limit: f64, unit: &'static str, source: &'static str) -> Why {
    Why { what: what.to_string(), instead: instead.to_string(), got, limit, unit, source }
}

impl Why {
    /// One line that a report can print.
    pub fn line(&self) -> String {
        format!("{}: {} {} against a limit of {} {}. Change the plan: {}. ({})", self.what, tidy(self.got), self.unit, tidy(self.limit), self.unit, self.instead, self.source)
    }
}

// ---- the checks that every piece goes through -------------------------

/// How much of a rectangular beam on two supports is used by an even load.
/// `all` and `live` are loads per metre of the beam, in kN per m. `limits`
/// are the two deflection limits: live load and all load, as L over the
/// number given.
///
/// Strength in bending and in shear, and both deflections, each as a share of
/// one. The worst of them is the answer.
pub fn beam_used(l: f64, all: f64, live: f64, b: f64, d: f64, k: &Book, limits: (f64, f64)) -> f64 {
    if b <= 0.0 || d <= 0.0 || l <= 0.0 {
        return 9.0;
    }
    let z = b * d * d / 6.0;
    let i = b * d * d * d / 12.0;
    // Bending at the middle, shear at the support, by the usual formulas for
    // an even load on two supports.
    let bend = all * l * l / 8.0 / z / k.bend;
    // Shear stress at the neutral axis of a rectangle is 1.5 times the mean.
    let shear = 1.5 * (all * l / 2.0) / (b * d) / k.shear;
    let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * k.e * i);
    let d1 = bow(live) / (l / limits.0);
    let d2 = bow(all) / (l / limits.1);
    max(max(bend, shear), max(d1, d2))
}

/// The same for a beam whose section is given by its area and its second
/// moment, as a steel section or a truss is.
pub fn section_used(l: f64, all: f64, live: f64, area: f64, i: f64, z: f64, k: &Book, limits: (f64, f64)) -> f64 {
    if area <= 0.0 || i <= 0.0 || z <= 0.0 || l <= 0.0 {
        return 9.0;
    }
    let bend = all * l * l / 8.0 / z / k.bend;
    let shear = (all * l / 2.0) / area / k.shear;
    let bow = |w: f64| 5.0 * w * l * l * l * l / (384.0 * k.e * i);
    max(max(bend, shear), max(bow(live) / (l / limits.0), bow(all) / (l / limits.1)))
}

/// The strength left in a timber column of side `b` by side `d`, height `h`,
/// by the column formula of the NDS: the stability factor Cp.
///
/// NDS 2018 section 3.7.1, as set out by Purdue CE 479. The emptiness factor
/// c is 0.8 for sawn timber, and KcE is 0.3 for visually graded wood.
pub fn timber_post(h: f64, b: f64, d: f64, k: &Book) -> f64 {
    let least = min(b, d);
    if least <= 0.0 {
        return 0.0;
    }
    let slim = h / least;
    // Sawn timber is not allowed past a slenderness of 50.
    if slim > 50.0 {
        return 0.0;
    }
    let fce = 0.3 * k.e / (slim * slim);
    let ratio = fce / k.press;
    let a = (1.0 + ratio) / 1.6;
    let cp = a - root(max(a * a - ratio / 0.8, 0.0));
    k.press * cp * b * d
}

/// The strength left in a steel column of area `area` and radius of gyration
/// `r`, by the flexural buckling rules of AISC 360 section E3, held to the
/// allowable strength of section B3.2.
pub fn steel_post(h: f64, area: f64, r: f64, k: &Book) -> f64 {
    if area <= 0.0 || r <= 0.0 {
        return 0.0;
    }
    // Yield, as the book holds it at two thirds already.
    let fy = k.pull * 1.5;
    let slim = h / r;
    let fe = 9.8696 * k.e / (slim * slim);
    let ratio = fy / fe;
    let fcr = if ratio <= 2.25 { fy * power(0.658, ratio) } else { 0.877 * fe };
    fcr / 1.67 * area
}

/// Whether the thrust line stays inside the middle third of a section of
/// thickness `t`, carrying `n` kN per m with a moment of `m` kNm per m.
/// This is the no tension rule: the eccentricity may not pass t/6.
///
/// Rankine's middle third rule, as every masonry handbook sets it out. It is
/// the stricter of the two conditions in use: Heyman's safe theorem asks
/// only that the thrust stay inside the masonry, the middle third asks that
/// no joint opens at all. Over one, a joint opens.
pub fn middle_third(n: f64, moment: f64, t: f64) -> f64 {
    if n <= 1e-9 || t <= 0.0 {
        return 9.0;
    }
    (size(moment) / n) / (t / 6.0)
}

/// Heyman's own condition: the thrust line stays inside the masonry, so the
/// eccentricity does not pass half the thickness. Over one, the piece turns
/// about an edge and falls.
///
/// Heyman, The stone skeleton (1966) and The masonry arch (1982): masonry
/// has no tension, does not slide and does not crush, and a structure stands
/// if any line of thrust can be found inside it.
pub fn inside_the_stone(n: f64, moment: f64, t: f64) -> f64 {
    if n <= 1e-9 || t <= 0.0 {
        return 9.0;
    }
    (size(moment) / n) / (t / 2.0)
}

/// How much of a masonry section is used in compression, with the thrust at
/// an eccentricity `e` from the middle, by the usual reduced area: the stress
/// is taken over a width of t - 2e.
///
/// EN 1996-1-1 section 6.1.2.2 reduces the section in just this way through
/// the factor 1 - 2 e / t.
pub fn masonry_used(n: f64, e: f64, t: f64, k: &Book) -> f64 {
    if t <= 0.0 {
        return 9.0;
    }
    let share = 1.0 - 2.0 * size(e) / t;
    if share <= 0.02 {
        return 9.0;
    }
    n / (k.press * t * share)
}

/// The slenderness factor of a masonry wall, the capacity that is left at
/// mid height, by the shape of Annex G of EN 1996-1-1.
///
/// `hef` is the effective height, `t` the thickness, `e` the eccentricity at
/// mid height. The factor is one at a short, truly axial wall, and falls
/// away as the wall grows slender or the thrust moves off the middle.
///
/// The form of the annex is remembered, not read, so it is marked estimated.
pub fn slender_factor(hef: f64, t: f64, e: f64, k: &Book) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    let em = max(size(e) / t, 0.05);
    let a1 = 1.0 - 2.0 * em;
    if a1 <= 0.0 {
        return 0.0;
    }
    // The slenderness, made dimensionless with the strength over the stiffness.
    let lam = (hef / t) * root(k.press / max(k.e, 1.0));
    let below = 0.73 - 1.17 * em;
    if below <= 0.02 {
        return 0.0;
    }
    let u = (lam - 0.063) / below;
    // e to the minus u squared over two, by the series, which is enough here.
    let x = u * u / 2.0;
    let fall = 1.0 / power(2.718281828459045, min(x, 40.0));
    max(a1 * fall, 0.0)
}

/// Draws an assembly into the model, with its span running from `a` to `b` at
/// height `z`. The local x of every piece runs along that line, the local y
/// across it to the left, and the local z straight up.
pub fn raise(m: &mut Model, build: &Build, a: V2, b: V2, z: f64) {
    let l = dist2(a, b);
    if l < 1e-6 {
        return;
    }
    let d = p2((b.x - a.x) / l, (b.y - a.y) / l);
    let put = |p: V3| p3(a.x + d.x * p.x - d.y * p.y, a.y + d.y * p.x + d.x * p.y, z + p.z);
    for piece in build.parts.iter() {
        m.bar(piece.mat, put(piece.a), put(piece.b), piece.w, piece.d);
    }
}

/// The same, as its own element of the model, so that it can be named and
/// found again.
pub fn raise_as(m: &mut Model, kind: Kind, name: &str, build: &Build, a: V2, b: V2, z: f64) {
    m.el(kind, name);
    raise(m, build, a, b, z);
    m.close();
}

/// Sizes that a yard keeps, in millimetres, for sawn timber. A piece is only
/// buildable if it is one of these.
pub const SAWN: [(f64, f64); 18] = [
    (0.038, 0.14), (0.038, 0.184), (0.038, 0.235), (0.038, 0.285),
    (0.05, 0.15), (0.05, 0.2), (0.05, 0.25), (0.05, 0.3),
    (0.075, 0.225), (0.075, 0.3), (0.1, 0.2), (0.1, 0.25),
    (0.1, 0.3), (0.125, 0.3), (0.15, 0.3), (0.15, 0.4),
    (0.2, 0.4), (0.25, 0.5),
];

/// Sizes that old carpentry works in, squared with an axe or a saw. Wider and
/// deeper than modern sawn stock, and in fewer steps.
pub const SQUARED: [(f64, f64); 14] = [
    (0.1, 0.125), (0.1, 0.15), (0.125, 0.175), (0.15, 0.2), (0.175, 0.225),
    (0.2, 0.25), (0.225, 0.3), (0.25, 0.35), (0.3, 0.4), (0.3, 0.45),
    (0.35, 0.5), (0.4, 0.6), (0.45, 0.7), (0.5, 0.85),
];

/// Glulam is made up of 40 mm boards, so its depth comes in those steps.
pub fn glulam_depths() -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    let mut d: f64 = 0.24;
    while d <= 2.2 {
        out.push(d);
        d += 0.08;
    }
    out
}

/// The longest single piece of this material a yard can get, m.
///
/// This is the limit that catches the roofs nobody could ever have built:
/// the stress may be fine and the timber still not exist. The greatest oaks
/// gave beams of about ten metres, and the hammerbeams of Westminster Hall
/// are under eight. Modern sawn softwood is cut to six metres as a rule and
/// to about thirteen as a special order. Glulam is made up from short
/// boards, so it is limited by the lorry and not by the tree. Steel is
/// rolled to about eighteen metres and spliced beyond that.
///
/// These lengths are ours, after the carpentry literature (Hewett 1980,
/// Salzman 1952) and the practice of timber yards, and they are estimated:
/// no table was read.
pub fn longest_piece(s: Stuff) -> f64 {
    match s {
        Stuff::Oak => 10.0,
        Stuff::Softwood => 13.0,
        Stuff::Glulam => 40.0,
        Stuff::Steel => 18.0,
        Stuff::Concrete => 24.0,
        _ => 1.5,
    }
}

/// The stock a material is cut from.
pub fn stock(s: Stuff) -> Vec<(f64, f64)> {
    match s {
        Stuff::Oak => SQUARED.to_vec(),
        Stuff::Glulam => glulam_depths().into_iter().flat_map(|d| [0.09f64, 0.115, 0.14, 0.165, 0.19, 0.24].map(move |b| (b, d))).collect(),
        _ => SAWN.to_vec(),
    }
}

/// Steel sections a mill rolls: name, depth, area in m2, second moment in m4,
/// section modulus in m3, radius of gyration about the weak axis in m.
///
/// The American W shapes, from the AISC Steel Construction Manual, part 1.
pub struct Rolled {
    pub name: &'static str,
    pub d: f64,
    pub area: f64,
    pub i: f64,
    pub z: f64,
    pub r: f64,
}

/// The sections, in inch units turned into metres.
pub fn rolled() -> Vec<Rolled> {
    // name, depth in, area in2, Ix in4, Sx in3, ry in.
    const W: [(&str, f64, f64, f64, f64, f64); 14] = [
        ("W8x10", 7.89, 2.96, 30.8, 7.81, 0.841),
        ("W8x18", 8.14, 5.26, 61.9, 15.2, 1.23),
        ("W10x22", 10.17, 6.49, 118.0, 23.2, 1.33),
        ("W12x26", 12.22, 7.65, 204.0, 33.4, 1.51),
        ("W14x30", 13.84, 8.85, 291.0, 42.0, 1.49),
        ("W16x36", 15.86, 10.6, 448.0, 56.5, 1.52),
        ("W18x50", 18.0, 14.7, 800.0, 88.9, 1.65),
        ("W21x62", 20.99, 18.3, 1330.0, 127.0, 1.77),
        ("W24x76", 23.92, 22.4, 2100.0, 176.0, 1.92),
        ("W27x94", 26.92, 27.7, 3270.0, 243.0, 2.12),
        ("W30x108", 29.83, 31.7, 4470.0, 299.0, 2.15),
        ("W36x135", 35.55, 39.7, 7800.0, 439.0, 2.38),
        ("W40x167", 40.0, 49.3, 11600.0, 600.0, 2.47),
        ("W44x230", 43.6, 67.8, 20800.0, 971.0, 2.88),
    ];
    W.iter()
        .map(|(name, d, a, i, z, r)| Rolled {
            name,
            d: d * INCH,
            area: a * INCH * INCH,
            i: i * INCH * INCH * INCH * INCH,
            z: z * INCH * INCH * INCH,
            r: r * INCH,
        })
        .collect()
}

/// Square hollow sections, as a column of a small frame is made: side and
/// wall thickness in metres.
pub const HOLLOW: [(f64, f64); 10] = [
    (0.1, 0.005), (0.12, 0.005), (0.15, 0.006), (0.15, 0.01), (0.2, 0.008),
    (0.2, 0.0125), (0.25, 0.01), (0.25, 0.016), (0.3, 0.0125), (0.4, 0.016),
];

/// Live load of a floor by what the room is for, in kN per m2.
///
/// EN 1991-1-1 table 6.2: category A, rooms in dwellings, 2.0; category B,
/// offices, 3.0; category C, places where people gather, 4.0 to 5.0; category
/// D, shops, 4.0 to 5.0; category E, storage, 7.5 and up. Stairs and
/// balconies of a dwelling take 3.0.
pub fn live_load(use_of_room: &str) -> f64 {
    let has = |w: &str| use_of_room.contains(w);
    if has("store") || has("stack") || has("stock") {
        7.5
    } else if has("shop") || has("market") {
        5.0
    } else if has("hall") || has("assembly") || has("church") || has("gallery") || has("stair") || has("corridor") || has("landing") {
        4.0
    } else if has("office") || has("study") || has("school") || has("class") {
        3.0
    } else if has("roof") {
        0.75
    } else {
        // Rooms of a dwelling.
        2.0
    }
}

/// Snow on a roof in kN per m2 of plan, for the place and the pitch.
///
/// EN 1991-1-3 section 5.2: s = mu1 * Ce * Ct * sk, with the shape factor mu1
/// of table 5.2, which is 0.8 up to 30 degrees, falls to zero at 60, and the
/// exposure and thermal factors taken as one. `ground` is the snow on the
/// ground, sk: about 0.6 kN per m2 in southern England, 2.0 in central
/// Sweden, 1.0 in northern Germany.
pub fn snow(ground: f64, pitch_degrees: f64) -> f64 {
    let a = limit(pitch_degrees, 0.0, 90.0);
    let mu = if a <= 30.0 { 0.8 } else if a >= 60.0 { 0.0 } else { 0.8 * (60.0 - a) / 30.0 };
    ground * mu
}
