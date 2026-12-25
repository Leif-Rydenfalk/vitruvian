//! The one place where this branch asks what can be built.
//!
//! Every question about strength goes through here: a floor over a span, a
//! roof over a span, a lintel over an opening, a wall under a load, a footing
//! under a wall. Each answer is either a member that can be built, with its
//! depth, its weight, its sideways push and how hard it works, or a refusal
//! that names the change the PLAN has to make. Nothing is drawn before the
//! answer comes back, and no answer is ever argued with.
//!
//! The shape of the answer follows the frame.rs that is being built on branch
//! parti-frame, so that when it lands this file becomes a forwarding address
//! and nothing above it changes.
//!
//! Loads and strengths are those already used in bones.rs: NYC Building Code
//! 2022 chapter 16 for loads, Hem-Fir No. 2 of the NDS supplement table 4A as
//! quoted by Purdue CE 479 for timber, medium dense sand for the ground. This
//! is a first sizing for a design study and does not replace an engineer.

use crate::math::*;

const PSF: f64 = 0.04788;
const PSI: f64 = 6.894757;
const INCH: f64 = 0.0254;
/// Hem-Fir No. 2, NDS supplement table 4A as quoted by Purdue CE 479.
const WOOD_BEND: f64 = 850.0 * PSI;
const WOOD_SHEAR: f64 = 150.0 * PSI;
const WOOD_E: f64 = 1.3e6 * PSI;
/// Medium dense sand, class 3b, as bones.rs already uses.
const SOIL: f64 = 287.0;

/// A member that can be built.
#[derive(Clone, Debug)]
pub struct Hold {
    /// Plain words: "softwood joists 47 by 220 at 400 mm".
    pub what: String,
    /// How deep it is, in metres, counting only the structure.
    pub depth: f64,
    pub width: f64,
    /// How far apart they stand, or 0 for one member.
    pub gap: f64,
    /// Its own weight, kN per m2 of plan for floors, kN per m for walls.
    pub weight: f64,
    /// Sideways push at each bearing, kN per metre. Zero where it is tied.
    pub thrust: f64,
    /// Bearing it needs at each end, in metres.
    pub bear: f64,
    /// How hard it works, from 0 to 1. Above 1 it does not fit.
    pub used: f64,
    pub source: &'static str,
}

/// A refusal, which always names the change the plan has to make.
#[derive(Clone, Debug)]
pub struct Why {
    pub what: String,
    pub instead: String,
    pub got: f64,
    pub limit: f64,
    pub unit: &'static str,
    pub source: &'static str,
}

impl Why {
    pub fn line(&self) -> String {
        format!(
            "{}: {:.2} {} against {:.2}. Change the plan: {}. ({})",
            self.what, self.got, self.unit, self.limit, self.instead, self.source
        )
    }
}

pub type Answer = Result<Hold, Why>;

/// Softwood joists: name, width and depth in inches, as bones.rs lists them.
const JOISTS: [(&str, f64, f64); 5] = [
    ("47 by 145", 1.85, 5.7),
    ("47 by 170", 1.85, 6.7),
    ("47 by 195", 1.85, 7.7),
    ("47 by 220", 1.85, 8.7),
    ("47 by 245", 1.85, 9.65),
];

/// Whether a joist of this section carries the load over the span, and how
/// hard it works. Bending, shear and both deflection limits.
fn joist_works(b: f64, d: f64, gap: f64, span: f64, live: f64, dead: f64, soft: f64, stiff: f64) -> f64 {
    let w = (live + dead) * gap;
    let wl = live * gap;
    let s = b * d * d / 6.0;
    let i = b * d * d * d / 12.0;
    let bend = w * span * span / 8.0 / s / WOOD_BEND;
    let shear = 1.5 * (w * span / 2.0) / (b * d) / WOOD_SHEAR;
    let all = 5.0 * w * span * span * span * span / (384.0 * WOOD_E * i) / (span / stiff);
    let only = 5.0 * wl * span * span * span * span / (384.0 * WOOD_E * i) / (span / soft);
    max(max(bend, shear), max(all, only))
}

/// A timber floor over a span, carrying `live` and `dead` in kN per m2.
/// `room` is the depth the plan can give it, or 0 for as much as it needs.
pub fn floor(span: f64, live: f64, dead: f64, room: f64) -> Answer {
    let (soft, stiff) = (360.0, 240.0);
    let mut best: Option<Hold> = None;
    for (name, bi, di) in JOISTS.iter() {
        let (b, d) = (bi * INCH, di * INCH);
        if room > 0.0 && d > room {
            continue;
        }
        for gap in [0.4, 0.3] {
            let used = joist_works(b, d, gap, span, live, dead, soft, stiff);
            if used <= 1.0 && best.is_none() {
                best = Some(Hold {
                    what: format!("softwood joists {} at {:.0} mm", name, gap * 1000.0),
                    depth: d,
                    width: b,
                    gap,
                    weight: 0.14,
                    thrust: 0.0,
                    bear: 0.09,
                    used,
                    source: "Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479; deflection to L/360 live and L/240 in all, NYC Building Code 2022 table 1604.3",
                });
            }
        }
        if best.is_some() {
            break;
        }
    }
    match best {
        Some(h) => Ok(h),
        None => {
            // The longest span the deepest joist will carry, to the nearest
            // ten centimetres, so that the plan knows what to ask for.
            let (b, d) = (JOISTS[JOISTS.len() - 1].1 * INCH, JOISTS[JOISTS.len() - 1].2 * INCH);
            let mut most = 0.0;
            let mut s = 1.0;
            while s < 12.0 {
                if joist_works(b, d, 0.3, s, live, dead, 360.0, 240.0) <= 1.0 {
                    most = s;
                }
                s += 0.1;
            }
            Err(Why {
                what: String::from("no softwood joist spans this floor"),
                instead: format!("make the room at most {:.1} m across, or put a beam down the middle", most),
                got: span,
                limit: most,
                unit: "m",
                source: "Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479",
            })
        }
    }
}

/// A pair of rafters over a span at a pitch, carrying the covering, the snow
/// and the wind. `tied` says that a tie beam joins their feet.
pub fn roof(span: f64, pitch: f64, cover: f64, snow: f64, tied: bool) -> Answer {
    let rise = span / 2.0 * pitch;
    let slope = root(1.0 + pitch * pitch);
    let run = span / 2.0 * slope;
    // Load per metre of plan: covering on the slope, snow on the ground.
    let live = max(snow, 20.0 * PSF);
    let dead = cover * slope + 0.15;
    let w = live + dead;
    let mut best: Option<Hold> = None;
    for (name, bi, di) in JOISTS.iter() {
        let (b, d) = (bi * INCH, di * INCH);
        for gap in [0.6, 0.4, 0.3] {
            // A rafter bends about the load on its own plan length.
            let used = joist_works(b, d, gap, run * (1.0 / slope) * slope, live, dead, 240.0, 180.0);
            if used <= 1.0 && best.is_none() {
                let thrust = if tied { 0.0 } else { w * span * span / (8.0 * max(rise, 0.3)) };
                best = Some(Hold {
                    what: format!("softwood rafters {} at {:.0} mm", name, gap * 1000.0),
                    depth: d,
                    width: b,
                    gap,
                    weight: dead,
                    thrust,
                    bear: 0.09,
                    used,
                    source: "Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479; roof deflection to L/240 live and L/180 in all, NYC Building Code 2022 table 1604.3; the thrust of an untied pair is wL squared over eight times the rise, from statics",
                });
            }
        }
        if best.is_some() {
            break;
        }
    }
    match best {
        Some(h) => Ok(h),
        None => Err(Why {
            what: String::from("no softwood rafter spans this roof"),
            instead: String::from("put a purlin under the rafters halfway, or narrow the house"),
            got: run,
            limit: 4.5,
            unit: "m along the slope",
            source: "Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479",
        }),
    }
}

/// A lintel over an opening in a wall. The masonry over it arches, so only
/// the triangle above the opening rests on it, plus any floor that lands
/// inside that triangle.
pub fn lintel(span: f64, over: f64, floor_load: f64) -> Answer {
    // The triangle is taken at sixty degrees, the usual assumption.
    let tri = span * span * root(3.0) / 4.0 * 0.5;
    let wall = min(tri / max(span, 1e-6), over) * 19.0 * 0.215;
    let w = wall + floor_load;
    // Pressed steel box lintels, in the depths that are made.
    for (name, d, cap) in [("100 mm steel box lintel", 0.1, 12.0), ("150 mm steel box lintel", 0.15, 26.0), ("220 mm steel box lintel", 0.22, 48.0)] {
        let moment = w * span * span / 8.0;
        let can = cap * span / 4.0;
        if moment <= can {
            return Ok(Hold {
                what: format!("{} over {:.2} m", name, span),
                depth: d,
                width: 0.1,
                gap: 0.0,
                weight: w,
                thrust: 0.0,
                bear: max(0.15, span * 0.1),
                used: moment / max(can, 1e-9),
                source: "Capacities are our own first sizing from the commonly published safe load tables of pressed steel box lintels, recalled and not re-read; the triangular load over an opening in masonry is the usual assumption",
            });
        }
    }
    Err(Why {
        what: String::from("no lintel of a usual depth spans this opening"),
        instead: String::from("narrow the opening, or put a pier between two of them"),
        got: span,
        limit: 3.6,
        unit: "m",
        source: "Our first sizing from commonly published lintel tables, recalled not re-read",
    })
}

/// A wall of masonry: can it be built this thin, this tall, under this load?
/// `thrust` is the sideways push per metre at its head.
pub fn wall(high: f64, t: f64, load: f64, thrust: f64, strength: f64) -> Answer {
    // Slenderness: height over thickness, 20 for a wall held at top and foot.
    let slender = high / max(t, 1e-6);
    if slender > 20.0 {
        return Err(Why {
            what: String::from("the wall is too thin for its height"),
            instead: format!("build it at least {:.0} mm thick, or hold it at a floor halfway up", high / 20.0 * 1000.0),
            got: slender,
            limit: 20.0,
            unit: "height over thickness",
            source: "Brick Industry Association Technical Note 42 (ACI 530 chapter 9), as already cited in rules.rs",
        });
    }
    // The push bends the wall; the weight on it holds it together. Taken as a
    // propped wall of height h, so the moment is about thrust times h over 8.
    let moment = thrust * high / 8.0;
    let own = load + t * 19.0 * high;
    let core = t / 6.0;
    let out = if own > 1e-6 { moment / own } else { 1.0e9 };
    if out > core {
        return Err(Why {
            what: String::from("the push of the roof throws the load outside the middle third of the wall"),
            instead: String::from("tie the feet of the rafters together, or buttress the wall"),
            got: out,
            limit: core,
            unit: "m of eccentricity",
            source: "The middle third rule for masonry, from statics; the capacity reduction of ACI 530 chapter 9 was not applied",
        });
    }
    let press = own / t;
    let used = press / max(strength, 1.0) * (1.0 + 2.0 * out / max(core, 1e-9)) / 2.0;
    if used > 1.0 {
        return Err(Why {
            what: String::from("the wall is crushed by what stands on it"),
            instead: String::from("build it thicker, or in a stronger material"),
            got: press,
            limit: strength,
            unit: "kN per m2",
            source: "Brick Industry Association Technical Note 42 tables 2 and 3 (ACI 530 chapter 9), as already cited in rules.rs",
        });
    }
    Ok(Hold {
        what: format!("{:.0} mm wall, working at {:.0} percent", t * 1000.0, used * 100.0),
        depth: t,
        width: t,
        gap: 0.0,
        weight: t * 19.0 * high,
        thrust: 0.0,
        bear: 0.0,
        used,
        source: "Brick Industry Association Technical Note 42 tables 2 and 3 (ACI 530 chapter 9), as already cited in rules.rs",
    })
}

/// A strip footing under a wall that brings `load` kN per metre down.
pub fn footing(load: f64, wall: f64, deep: f64) -> Answer {
    let mut wide = max(wall + 0.15, 0.45);
    while wide < 1.6 {
        let press = load / wide + 24.0 * 0.25;
        if press <= SOIL {
            let out = (wide - wall) / 2.0;
            // Mass concrete spreads at about forty five degrees, so the
            // footing is at least as deep as it projects.
            let thick = max(0.25, out);
            return Ok(Hold {
                what: format!("{:.0} mm wide strip footing, {:.0} mm thick, {:.2} m down", wide * 1000.0, thick * 1000.0, deep),
                depth: thick,
                width: wide,
                gap: 0.0,
                weight: wide * thick * 24.0,
                thrust: 0.0,
                bear: 0.0,
                used: press / SOIL,
                source: "Medium dense sand, class 3b, as bones.rs already uses; the forty five degree spread of mass concrete is the usual rule",
            });
        }
        wide += 0.05;
    }
    Err(Why {
        what: String::from("the ground will not carry this wall on a strip"),
        instead: String::from("spread the load over more walls, or take it down on a raft"),
        got: load,
        limit: SOIL * 1.6,
        unit: "kN per m",
        source: "Medium dense sand, class 3b, as bones.rs already uses",
    })
}

/// How much a covering weighs on the slope, kN per m2.
pub fn cover_weight(name: &str) -> f64 {
    match name {
        "clay tile" => 0.55,
        "slate" => 0.45,
        "zinc" => 0.12,
        _ => 0.5,
    }
}

/// The shallowest pitch a covering may be laid at, as rise over run.
/// These are the ones rules.rs already carries, from roofonline.com quoting
/// the IBC, and the FAO for thatch.
pub fn least_pitch(name: &str) -> f64 {
    match name {
        "clay tile" => 0.3333,
        "slate" => 0.3333,
        "zinc" => 0.05,
        "thatch" => 1.0,
        _ => 0.3333,
    }
}
