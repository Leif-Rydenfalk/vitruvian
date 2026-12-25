//! Everything the library builds in wood: floors with their joists, trimmers
//! and principal beams, posts with braces, and the roof carpentry of every
//! span from a pair of rafters to a hammerbeam.
//!
//! The rule that governs the whole file: a roof whose feet are not tied
//! pushes the walls outward, and nothing inside the roof can undo that.
//! A collar shortens the bending of the rafter, it does not take the thrust
//! away. Only a tie at the feet does. Where a generator asks for an untied
//! roof, the thrust comes back with the answer and the wall must be able to
//! take it.
//!
//! What is NOT in here: fire, the drying out of green oak, the slow bending
//! of a loaded beam over years past the factor already in kmod, wind uplift
//! on the roof, and any joint but the pegged mortice and tenon and the
//! bearing of one piece on another.

use crate::math::*;
use crate::model::*;
use crate::sizing::*;

/// A timber floor, as a generator asks for it.
pub struct FloorAsk {
    /// Clear span of the joists, m.
    pub span: f64,
    /// Width of the floor across that span, m.
    pub wide: f64,
    /// What the room is used for, which sets the live load.
    pub live: f64,
    /// Dead load besides the joists: boards, ceiling, screed. kN per m2.
    pub dead: f64,
    /// Depth that may be given to the floor, m. Zero means no limit.
    pub room: f64,
    pub of: Stuff,
    /// Holes in the floor, each as [along the span, across, length, width],
    /// measured from the first bearing. Stairs and hearths.
    pub holes: Vec<[f64; 4]>,
    /// Whether a post may stand in the middle of the room. A hall or a
    /// ballroom says no, and then the joists have to reach on their own.
    pub posts_allowed: bool,
}

impl FloorAsk {
    pub fn new(span: f64, wide: f64) -> FloorAsk {
        FloorAsk { span, wide, live: 2.0, dead: 0.7, room: 0.0, of: Stuff::Softwood, holes: Vec::new(), posts_allowed: true }
    }
}

/// Deflection limits for a floor: L over 300 for the live load and L over 250
/// for all of it. EN 1995-1-1 table 7.2 recommends w of L/300 to L/500 for
/// the instant deflection and L/250 to L/350 for the final one; the softer end
/// of each range is taken, which is also close to the L/360 and L/240 of the
/// International Building Code table 1604.3.
pub const FLOOR_BOW: (f64, f64) = (300.0, 250.0);
/// For a roof, L over 240 and L over 180, as table 1604.3 of the
/// International Building Code gives for a roof with no ceiling under it.
pub const ROOF_BOW: (f64, f64) = (240.0, 180.0);

/// The spacings a carpenter works to, m.
const SPACING: [f64; 4] = [0.6, 0.4, 0.3, 0.2];

/// Builds a floor of joists, with trimmers round every hole and, where the
/// span is too far for a joist alone, a principal beam down the middle with
/// posts under it.
pub fn timber_floor(a: &FloorAsk) -> Answer {
    if a.span <= 0.0 || a.wide <= 0.0 {
        return Err(no("a floor with no size", "give it a span and a width", a.span, 0.1, "m", "ours"));
    }
    let k = book(a.of);
    // First try joists alone, the shallowest that works.
    if let Some(mut b) = joists(a, &k, a.span) {
        trim(&mut b, a, &k, a.span);
        return Ok(b);
    }
    // Then a principal beam down the middle, halving the joist span, with
    // posts under the beam at the spacing a room can carry.
    let half = a.span / 2.0;
    if a.posts_allowed {
    if let Some(mut b) = joists(a, &k, half) {
        let beam = beam_in(a, &k, half, a.wide);
        match beam {
            Some((name, bw, bd, used, posts)) => {
                b.what = format!("{}, on a {} principal beam", b.what, name);
                b.depth = max(b.depth, bd + 0.03);
                b.used = max(b.used, used);
                b.add("principal beam", p3(half, -a.wide / 2.0, -bd / 2.0), p3(half, a.wide / 2.0, -bd / 2.0), bw, bd, k.mat);
                for i in 1..posts {
                    let y = -a.wide / 2.0 + a.wide * i as f64 / posts as f64;
                    b.add("post", p3(half, y, -bd - 2.4), p3(half, y, -bd), 0.2, 0.2, k.mat);
                    // A brace each way, so that the post does not have to be
                    // held by the joint alone.
                    for s in [-1.0, 1.0] {
                        b.add("brace", p3(half, y + s * 0.8, -bd - 0.8), p3(half, y, -bd - 0.05), 0.1, 0.15, k.mat);
                    }
                }
                trim(&mut b, a, &k, half);
                return Ok(b);
            }
            None => {}
        }
    }
    }
    // Nothing fits. Say what would.
    let most = joist_reach(a, &k);
    Err(no(
        "the floor spans further than a timber joist can carry",
        &format!("shorten the span to {} m, or put a wall or a beam under it at that spacing", tidy(most)),
        a.span,
        most,
        "m",
        "sized by EN 1995-1-1 section 6.1.6 in bending and 6.1.7 in shear, with the deflections of table 7.2",
    ))
}

/// The joists alone, over a span that may be shorter than the room.
fn joists(a: &FloorAsk, k: &Book, span: f64) -> Option<Build> {
    let all = stock(a.of);
    for gap in SPACING {
        for (w, d) in all.iter() {
            let own = k.heavy * w * d / gap;
            let load_all = (a.dead + a.live) * gap + own;
            let load_live = a.live * gap;
            let used = beam_used(span, load_all, load_live, *w, *d, k, FLOOR_BOW);
            // Bearing: the joist presses across the grain of what it sits on.
            // 75 mm is the least a wall plate gives it.
            if used <= 1.0 && (a.room <= 0.0 || d + 0.03 <= a.room) {
                let mut b = Build::new(
                    format!("{} joists {} x {} mm at {} mm", k.name, mm(*w), mm(*d), mm(gap)),
                    "sized in bending and shear by EN 1995-1-1 sections 6.1.6 and 6.1.7, with the deflection limits of table 7.2",
                );
                b.depth = d + 0.03;
                b.weight = own + a.dead;
                b.bearing = 0.09;
                b.spacing = gap;
                b.used = used;
                let n = limit(ceil(a.wide / gap), 1.0, 400.0) as usize;
                for i in 0..=n {
                    let y = -a.wide / 2.0 + a.wide * i as f64 / n as f64;
                    b.add("joist", p3(0.0, y, -d / 2.0), p3(span, y, -d / 2.0), *w, *d, k.mat);
                }
                return Some(b);
            }
        }
    }
    None
}

/// The longest span the deepest joist in stock will carry under this load.
/// Published span tables for sawn softwood at domestic loads give about 4.7
/// to 5.0 m for the deepest common joist, which is the figure this should
/// land near.
pub fn joist_reach(a: &FloorAsk, k: &Book) -> f64 {
    let all = stock(a.of);
    let mut best: f64 = 0.0;
    for (w, d) in all.iter() {
        if a.room > 0.0 && d + 0.03 > a.room {
            continue;
        }
        let gap = 0.3;
        let own = k.heavy * w * d / gap;
        let (la, ll) = ((a.dead + a.live) * gap + own, a.live * gap);
        // Walk the span down until it fits.
        let mut l = 12.0;
        while l > 0.3 {
            if beam_used(l, la, ll, *w, *d, k, FLOOR_BOW) <= 1.0 {
                break;
            }
            l -= 0.1;
        }
        best = max(best, l);
    }
    best
}

/// A principal beam across the floor, carrying the joists from both sides.
/// Gives name, breadth, depth, how much of it is used, and how many bays the
/// posts cut it into.
fn beam_in(a: &FloorAsk, k: &Book, joist_span: f64, across: f64) -> Option<(String, f64, f64, f64, usize)> {
    let all = stock(a.of);
    // The beam carries the joists of a strip as wide as the two half spans.
    let strip = joist_span;
    for posts in 1..9 {
        let bay = across / posts as f64;
        if bay > 7.0 {
            continue;
        }
        for (w, d) in all.iter() {
            let own = k.heavy * w * d;
            let la = (a.dead + a.live) * strip + own;
            let ll = a.live * strip;
            let used = beam_used(bay, la, ll, *w, *d, k, FLOOR_BOW);
            if used <= 1.0 && (a.room <= 0.0 || d + 0.03 <= a.room + 0.45) {
                return Some((format!("{} x {} mm", mm(*w), mm(*d)), *w, *d, used, posts));
            }
        }
    }
    None
}

/// Trimmers round every hole: the joists that would cross a stair or a hearth
/// are cut, and what is cut is carried by a trimmer on two trimming joists.
///
/// A hearth gets a trimmer whatever its size, because no timber may come
/// within 50 mm of a flue, and 100 mm of the hearth is bricked.
fn trim(b: &mut Build, a: &FloorAsk, k: &Book, span: f64) {
    for h in a.holes.iter() {
        let (x, y, l, w) = (h[0], h[1], h[2], h[3]);
        if l <= 0.0 || w <= 0.0 {
            continue;
        }
        let d = b.depth - 0.03;
        // The trimmer spans across the hole and carries the cut joists.
        for end in [x, x + l] {
            b.add("trimmer", p3(end, y, -d / 2.0), p3(end, y + w, -d / 2.0), 0.1, d, k.mat);
        }
        // The two trimming joists beside it carry the trimmer and are doubled.
        for side in [y, y + w] {
            b.add("trimming joist", p3(0.0, side, -d / 2.0), p3(span, side, -d / 2.0), 0.15, d, k.mat);
        }
        // How hard the trimmer works, so that a wide stair well shows up.
        let load = (a.dead + a.live) * span / 2.0;
        let used = beam_used(w, load, a.live * span / 2.0, 0.1, d, k, FLOOR_BOW);
        b.used = max(b.used, used);
        if used > 1.0 {
            b.what = format!("{} (the trimmer over a {} m hole is past its strength)", b.what, tidy(w));
        }
    }
}

// ---- roofs ------------------------------------------------------------

/// The forms of roof carpentry, in the order a carpenter reaches for them as
/// the span grows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Truss {
    /// A pair of rafters, nothing else. It spreads the walls.
    Couple,
    /// A collar between the rafters, which halves their bending. It still
    /// spreads the walls.
    Collar,
    /// Two crossed braces from foot to upper rafter, which leaves the middle
    /// open. It still spreads the walls.
    Scissor,
    /// A tie beam at the feet with a post in the middle carrying a collar
    /// purlin along the roof. No thrust.
    CrownPost,
    /// A tie beam with a post hanging its middle and two struts to the
    /// principal rafters. No thrust.
    KingPost,
    /// A tie beam with two posts, a straining beam between them, and the
    /// attic left open. No thrust.
    QueenPost,
    /// Curved braces from a wall post up to the collar, the floor of the hall
    /// left clear. It spreads the walls, less than a couple does.
    ArchBrace,
    /// Short beams at the wall head carry posts that carry the upper roof,
    /// so the hall is open to the ridge. It spreads the walls, and the walls
    /// must be buttressed.
    Hammerbeam,
}

/// How a truss is named in words.
pub fn truss_name(t: Truss) -> &'static str {
    match t {
        Truss::Couple => "couple",
        Truss::Collar => "collar rafter",
        Truss::Scissor => "scissor",
        Truss::CrownPost => "crown post",
        Truss::KingPost => "king post",
        Truss::QueenPost => "queen post",
        Truss::ArchBrace => "arch braced collar",
        Truss::Hammerbeam => "hammerbeam",
    }
}

/// Whether the form ties its own feet. One that does not pushes the walls out.
pub fn tied(t: Truss) -> bool {
    matches!(t, Truss::CrownPost | Truss::KingPost | Truss::QueenPost)
}

/// The spans each form is found at in standing buildings, m. These are the
/// ranges the carpentry literature reports, not a code limit: the sizing
/// below is what actually decides. They keep the generator from reaching for
/// a hammerbeam over a shed.
///
/// Ranges after Cecil Hewett, English Historic Carpentry (1980), and
/// L. F. Salzman, Building in England down to 1540 (1952). Remembered from
/// those works rather than read off a table, so estimated.
pub fn usual_span(t: Truss) -> (f64, f64) {
    match t {
        Truss::Couple => (1.5, 5.0),
        Truss::Collar => (2.5, 6.5),
        Truss::Scissor => (4.0, 9.0),
        Truss::CrownPost => (4.0, 8.0),
        Truss::KingPost => (5.0, 11.0),
        Truss::QueenPost => (8.0, 14.0),
        Truss::ArchBrace => (6.0, 11.0),
        // Westminster Hall, 1393 to 1399, spans 20.7 m and is the widest
        // timber roof of its age in England.
        Truss::Hammerbeam => (8.0, 21.0),
    }
}

/// What a roof has to do.
pub struct RoofAsk {
    /// Clear span between the wall heads, m.
    pub span: f64,
    /// Pitch in degrees from the horizontal.
    pub pitch: f64,
    /// Between trusses, m. Common rafter roofs use the rafter spacing.
    pub spacing: f64,
    /// Weight of the covering, on the slope, kN per m2: thatch 0.4, plain
    /// clay tile 0.7, slate 0.5, lead 0.9, pantile 0.5.
    pub cover: f64,
    /// Snow on the ground, kN per m2, which the pitch then reduces.
    pub snow: f64,
    pub of: Stuff,
    /// Whether a tie beam may cross the room. A hall open to the roof may
    /// not have one.
    pub tie_allowed: bool,
    /// Whether the roof has to carry a floor in the attic.
    pub attic: bool,
}

impl RoofAsk {
    pub fn new(span: f64, pitch: f64) -> RoofAsk {
        RoofAsk { span, pitch, spacing: 0.4, cover: 0.7, snow: 0.6, of: Stuff::Oak, tie_allowed: true, attic: false }
    }
}

/// Loads on the roof per metre run of one rafter or truss: all of it, the
/// part that comes and goes, and the total per metre of plan.
fn roof_load(a: &RoofAsk, k: &Book, w: f64, d: f64) -> (f64, f64, f64) {
    let rad = a.pitch / 180.0 * PI;
    let c = max(cos(rad), 0.08);
    let slope_from_plan = 1.0 / c;
    let snow = snow(a.snow, a.pitch);
    // Per metre run along the slope.
    let dead = a.cover * a.spacing + k.heavy * w * d;
    let live = snow * a.spacing * c;
    // Per metre of plan, for the thrust.
    let plan = (a.cover * slope_from_plan + snow) * a.spacing + k.heavy * w * d * slope_from_plan;
    (dead + live, live, plan)
}

/// Picks the simplest form that will carry the span, and builds it.
pub fn roof(a: &RoofAsk) -> Answer {
    let order = if a.tie_allowed {
        [Truss::Couple, Truss::Collar, Truss::CrownPost, Truss::KingPost, Truss::QueenPost]
    } else {
        [Truss::Couple, Truss::Collar, Truss::Scissor, Truss::ArchBrace, Truss::Hammerbeam]
    };
    let mut last: Option<Why> = None;
    for t in order {
        if a.attic && !matches!(t, Truss::QueenPost | Truss::Collar) {
            continue;
        }
        let (lo, hi) = usual_span(t);
        if a.span < lo * 0.7 || a.span > hi {
            continue;
        }
        match roof_as(a, t) {
            Ok(b) => return Ok(b),
            Err(w) => last = Some(w),
        }
    }
    Err(last.unwrap_or_else(|| {
        let hi = order.iter().map(|t| usual_span(*t).1).fold(0.0, max);
        no(
            "no timber roof of this kind reaches the span",
            &format!("bring the span under {} m with a wall, a row of posts or an arcade, or roof it in steel", tidy(hi)),
            a.span,
            hi,
            "m",
            "spans after Hewett, English Historic Carpentry (1980), and Salzman, Building in England down to 1540 (1952); estimated",
        )
    }))
}

/// Builds one named form, or says why it cannot be built.
pub fn roof_as(a: &RoofAsk, t: Truss) -> Answer {
    if a.span <= 0.0 {
        return Err(no("a roof with no span", "give it a span", a.span, 0.1, "m", "ours"));
    }
    if a.pitch < 2.0 || a.pitch > 70.0 {
        return Err(no(
            "the pitch is outside what a rafter roof is built at",
            "use between 15 and 55 degrees for tile, slate or thatch, and a flat roof below that",
            a.pitch,
            if a.pitch < 2.0 { 2.0 } else { 70.0 },
            "degrees",
            "ours, after the pitches at which the coverings are laid",
        ));
    }
    let k = book(a.of);
    let rad = a.pitch / 180.0 * PI;
    let rise = a.span / 2.0 * sin(rad) / max(cos(rad), 0.08);
    let slope = a.span / 2.0 / max(cos(rad), 0.08);
    // No piece of timber longer than a yard can get it. This is the limit
    // that catches roofs whose numbers work and whose timbers do not exist.
    let longest = longest_piece(a.of);
    if slope > longest {
        return Err(no(
            &format!("the rafter of a {} m roof at {} degrees is {} m long in one piece, and {} is got in lengths up to {} m", tidy(a.span), tidy(a.pitch), tidy(slope), k.name, tidy(longest)),
            &format!("bring the span under {} m at this pitch, lower the pitch, scarf the rafter over a purlin carried on posts, or build the roof in glulam or steel", tidy(longest * 2.0 * cos(rad))),
            slope,
            longest,
            "m in one piece",
            "ours, after the lengths reported in the carpentry literature (Hewett 1980, Salzman 1952) and the practice of timber yards; estimated",
        ));
    }
    let all = stock(a.of);
    // A roof whose trusses stand apart has common rafters of its own at
    // about 400 mm, carried on purlins, and the truss carries the purlins.
    // One at the rafter spacing has no purlins and each rafter does it all.
    let trussed = a.spacing > 1.2;
    let rafter_gap = if trussed { 0.4 } else { a.spacing };
    // How far the rafter bends between its held points.
    let share = match t {
        // The collar holds the rafter near two thirds of the way up, so the
        // longer of the two parts is what bends.
        Truss::Collar | Truss::ArchBrace | Truss::Hammerbeam => 0.66,
        Truss::Scissor => 0.6,
        // A purlin under each principal rafter holds the common rafters.
        Truss::CrownPost | Truss::KingPost | Truss::QueenPost => 0.55,
        Truss::Couple => 1.0,
    };
    // The common rafter spans from purlin to purlin, which is a third of the
    // slope in a trussed roof; in a common rafter roof it spans the share of
    // the slope that nothing holds.
    let bend_span = if trussed { slope / 3.0 } else { slope * share };
    let common = RoofAsk {
        span: a.span, pitch: a.pitch, spacing: rafter_gap, cover: a.cover,
        snow: a.snow, of: a.of, tie_allowed: a.tie_allowed, attic: a.attic,
    };
    for (w, d) in all.iter() {
        let (la, ll, per_rafter) = roof_load(&common, &k, *w, *d);
        // Per metre of plan, for the thrust and the weight.
        let plan = per_rafter / rafter_gap;
        let used = beam_used(bend_span, la, ll, *w, *d, &k, ROOF_BOW);
        if used > 1.0 {
            continue;
        }
        // In a trussed roof the principal rafter of the truss carries the
        // purlins over the distance between the points that hold it.
        let mut most = used;
        if trussed {
            let truss_span = slope * share;
            let on = plan * a.spacing;
            let mut found = false;
            for (pw, pd) in all.iter() {
                if beam_used(truss_span, on + k.heavy * pw * pd, on * 0.3, *pw, *pd, &k, ROOF_BOW) <= 1.0 && *pd <= 0.9 {
                    most = max(most, beam_used(truss_span, on + k.heavy * pw * pd, on * 0.3, *pw, *pd, &k, ROOF_BOW));
                    found = true;
                    break;
                }
            }
            if !found {
                continue;
            }
        }
        let used = most;
        // The thrust at the foot, per metre of wall, from the couple taken
        // as a three pin arch.
        let push = if tied(t) {
            0.0
        } else if t == Truss::Hammerbeam || t == Truss::ArchBrace {
            // The brace carries part of the push into the wall lower down,
            // which is why these walls are buttressed. Half is ours, and an
            // estimate: no measured value was read.
            plan * a.span * a.span / (8.0 * max(rise, 0.3)) * 0.5
        } else {
            plan * a.span * a.span / (8.0 * max(rise, 0.3))
        };
        let mut b = Build::new(
            format!("{} roof in {}, rafters {} x {} mm at {} mm{}, pitch {} degrees", truss_name(t), k.name, mm(*w), mm(*d), mm(rafter_gap), if trussed { format!(", trusses at {} m on purlins", tidy(a.spacing)) } else { String::new() }, tidy(a.pitch)),
            "rafters sized in bending and shear by EN 1995-1-1 sections 6.1.6 and 6.1.7, deflection by table 1604.3 of the International Building Code; the thrust is the three pin arch value W L squared over 8 r, which every carpentry text gives",
        );
        b.depth = rise;
        b.weight = plan;
        b.thrust = push;
        b.bearing = 0.1;
        b.spacing = a.spacing;
        b.used = used;
        // The rafters, both sides.
        for s in [-1.0, 1.0] {
            b.add("rafter", p3(a.span / 2.0 + s * a.span / 2.0, 0.0, 0.0), p3(a.span / 2.0, 0.0, rise), *w, *d, k.mat);
        }
        let pull_at_the_feet = plan * a.span * a.span / (8.0 * max(rise, 0.3)) * a.spacing;
        let joint = match t {
            Truss::Couple => Ok(()),
            Truss::Collar => {
                let z = rise * 0.6;
                let x = a.span / 2.0 * (1.0 - z / max(rise, 1e-6));
                b.add("collar", p3(a.span / 2.0 - x, 0.0, z), p3(a.span / 2.0 + x, 0.0, z), *w, *d, k.mat);
                Ok(())
            }
            Truss::Scissor => {
                for s in [-1.0, 1.0] {
                    let foot = p3(a.span / 2.0 + s * a.span / 2.0, 0.0, 0.0);
                    let head = p3(a.span / 2.0 - s * a.span * 0.18, 0.0, rise * 0.72);
                    b.add("scissor brace", foot, head, *w, *d, k.mat);
                }
                Ok(())
            }
            Truss::CrownPost | Truss::KingPost | Truss::QueenPost => {
                // The tie beam takes the whole thrust as tension, and the
                // joint at its end has to hold that tension.
                let pull = pull_at_the_feet;
                let tie = tie_beam(a, &k, pull, t);
                match tie {
                    Err(e) => Err(e),
                    Ok((tw, td, tused)) => {
                        b.used = max(b.used, tused);
                        b.add("tie beam", p3(0.0, 0.0, -td / 2.0), p3(a.span, 0.0, -td / 2.0), tw, td, k.mat);
                        match t {
                            Truss::CrownPost => {
                                b.add("crown post", p3(a.span / 2.0, 0.0, 0.0), p3(a.span / 2.0, 0.0, rise * 0.6), 0.16, 0.16, k.mat);
                                for s in [-1.0, 1.0] {
                                    b.add("brace", p3(a.span / 2.0, 0.0, rise * 0.3), p3(a.span / 2.0 + s * a.span * 0.12, 0.0, rise * 0.6), 0.1, 0.12, k.mat);
                                }
                            }
                            Truss::KingPost => {
                                b.add("king post", p3(a.span / 2.0, 0.0, 0.0), p3(a.span / 2.0, 0.0, rise), 0.18, 0.18, k.mat);
                                for s in [-1.0, 1.0] {
                                    b.add("strut", p3(a.span / 2.0, 0.0, rise * 0.25), p3(a.span / 2.0 + s * a.span * 0.25, 0.0, rise * 0.5), 0.12, 0.15, k.mat);
                                }
                            }
                            _ => {
                                let x = a.span * 0.25;
                                for s in [-1.0, 1.0] {
                                    b.add("queen post", p3(a.span / 2.0 + s * x, 0.0, 0.0), p3(a.span / 2.0 + s * x, 0.0, rise * 0.5), 0.18, 0.18, k.mat);
                                }
                                b.add("straining beam", p3(a.span / 2.0 - x, 0.0, rise * 0.5), p3(a.span / 2.0 + x, 0.0, rise * 0.5), *w, *d, k.mat);
                            }
                        }
                        Ok(())
                    }
                }
            }
            Truss::ArchBrace => {
                let z = rise * 0.66;
                let x = a.span / 2.0 * (1.0 - z / max(rise, 1e-6));
                b.add("collar", p3(a.span / 2.0 - x, 0.0, z), p3(a.span / 2.0 + x, 0.0, z), *w, *d, k.mat);
                // The brace is drawn as three short pieces, which is how a
                // curved brace is cut from the grown shape of the tree.
                for s in [-1.0, 1.0] {
                    let foot = a.span / 2.0 + s * a.span / 2.0;
                    let mid = a.span / 2.0 + s * (a.span / 2.0 - x) * 0.55;
                    b.add("arch brace", p3(foot, 0.0, -1.6), p3(foot - s * (foot - mid) * 0.6, 0.0, z * 0.45), 0.12, 0.2, k.mat);
                    b.add("arch brace", p3(foot - s * (foot - mid) * 0.6, 0.0, z * 0.45), p3(a.span / 2.0 - s * -x, 0.0, z), 0.12, 0.2, k.mat);
                    b.add("wall post", p3(foot, 0.0, -2.6), p3(foot, 0.0, 0.0), 0.18, 0.18, k.mat);
                }
                Ok(())
            }
            Truss::Hammerbeam => {
                let out = a.span * 0.16;
                let z = rise * 0.66;
                let x = a.span / 2.0 * (1.0 - z / max(rise, 1e-6));
                for s in [-1.0, 1.0] {
                    let foot = a.span / 2.0 + s * a.span / 2.0;
                    let inner = foot - s * out;
                    b.add("hammerbeam", p3(foot, 0.0, -0.2), p3(inner, 0.0, -0.2), 0.2, 0.45, k.mat);
                    b.add("hammer post", p3(inner, 0.0, -0.2), p3(inner, 0.0, z * 0.9), 0.2, 0.25, k.mat);
                    b.add("wall post", p3(foot, 0.0, -3.0), p3(foot, 0.0, -0.2), 0.2, 0.3, k.mat);
                    b.add("arch brace", p3(foot, 0.0, -3.0), p3(inner, 0.0, -0.2), 0.15, 0.3, k.mat);
                }
                b.add("collar", p3(a.span / 2.0 - x, 0.0, z), p3(a.span / 2.0 + x, 0.0, z), *w, *d, k.mat);
                Ok(())
            }
        };
        if let Err(e) = joint {
            return Err(e);
        }
        // Purlins, where the trusses stand far apart, and the ridge.
        if a.spacing > 1.2 {
            for s in [-1.0, 1.0] {
                for u in [0.35, 0.7] {
                    let x = a.span / 2.0 + s * a.span / 2.0 * (1.0 - u);
                    b.add("purlin", p3(x, -a.spacing / 2.0, rise * u), p3(x, a.spacing / 2.0, rise * u), 0.15, 0.2, k.mat);
                }
            }
            b.add("ridge", p3(a.span / 2.0, -a.spacing / 2.0, rise), p3(a.span / 2.0, a.spacing / 2.0, rise), 0.1, 0.25, k.mat);
            // Wind bracing in the plane of the roof, which keeps the row of
            // trusses from folding over. Without it a row of trusses is a
            // house of cards.
            for s in [-1.0, 1.0] {
                let x = a.span / 2.0 + s * a.span * 0.25;
                b.add("wind brace", p3(a.span / 2.0 + s * a.span * 0.4, -a.spacing / 2.0, rise * 0.3), p3(x, a.spacing / 2.0, rise * 0.55), 0.08, 0.12, k.mat);
            }
        }
        // The eaves, which carry the gutter and keep the water off the wall.
        for s in [-1.0, 1.0] {
            let foot = a.span / 2.0 + s * a.span / 2.0;
            b.add("wall plate", p3(foot, -a.spacing / 2.0, -0.07), p3(foot, a.spacing / 2.0, -0.07), 0.12, 0.1, k.mat);
        }
        return Ok(b);
    }
    // Nothing in stock bends that far.
    let hi = usual_span(t).1;
    Err(no(
        &format!("the rafter of a {} roof over {} m is past the strength of {}", truss_name(t), tidy(a.span), k.name),
        &format!("bring the span under about {} m, raise the pitch, bring the trusses closer than {} m, or build the roof in steel or glulam", tidy(min(hi, a.span * 0.8)), tidy(a.spacing)),
        a.span,
        hi,
        "m",
        "rafter sized in bending by EN 1995-1-1 section 6.1.6 against the stock sizes a yard keeps",
    ))
}

/// The tie beam of a trussed roof, and the joint at its end. It is in tension
/// for the whole thrust of the roof, and the tenon at the end of it has to
/// hold that tension through its pegs.
///
/// A pegged mortice and tenon is a weak tension joint, which is why every
/// large truss from the seventeenth century on has iron straps at the feet.
fn tie_beam(a: &RoofAsk, k: &Book, pull: f64, t: Truss) -> Result<(f64, f64, f64), Why> {
    let all = stock(a.of);
    if a.span > longest_piece(a.of) {
        return Err(no(
            &format!("a tie beam across {} m cannot be got in one piece of {}", tidy(a.span), k.name),
            "scarf the tie over a post or an arcade, or use a roof whose feet are tied by the floor instead",
            a.span,
            longest_piece(a.of),
            "m in one piece",
            "ours, after the lengths reported in the carpentry literature; estimated",
        ));
    }
    for (w, d) in all.iter() {
        // A tie beam of a queen post roof may carry an attic floor as well.
        let (la, ll) = if a.attic {
            ((2.0 + 0.6) * a.spacing + k.heavy * w * d, 2.0 * a.spacing)
        } else {
            (0.25 * a.spacing + k.heavy * w * d, 0.0)
        };
        // It hangs from the post in the middle, so it bends over half spans.
        let bend = beam_used(a.span / if t == Truss::CrownPost { 1.0 } else { 2.0 }, la, ll, *w, *d, k, FLOOR_BOW);
        // Tension across the net section: the mortice takes out a third.
        let pulled = pull / (k.pull * w * d * 0.67);
        if max(bend, pulled) <= 1.0 {
            let held = peg_joint(2, 0.025, k);
            if pull > held {
                return Err(no(
                    &format!("the foot of the tie beam has to hold {} kN and a pegged joint holds {} kN", tidy(pull), tidy(held)),
                    "strap the foot in iron, or lower the pitch so that the thrust falls, or bring the trusses closer together",
                    pull,
                    held,
                    "kN",
                    "two oak pegs of 25 mm in double shear at the shear strength of EN 338 class D30; the shear area of a peg is ours and estimated",
                ));
            }
            return Ok((*w, *d, max(bend, pulled)));
        }
    }
    Err(no(
        "no tie beam in stock carries the span and the thrust",
        "shorten the span, or make the tie in two pieces scarfed over a post",
        a.span,
        usual_span(t).1,
        "m",
        "EN 1995-1-1 section 6.1.2 in tension and 6.1.6 in bending",
    ))
}

/// What a pegged mortice and tenon holds in tension: the pegs in double
/// shear. Two oak pegs of 25 mm hold about 19 kN.
pub fn peg_joint(pegs: usize, peg: f64, k: &Book) -> f64 {
    let area = PI * peg * peg / 4.0;
    // Each peg crosses two shear planes. Oak pegs are used whatever the rest
    // of the frame is made of.
    let oak = book(Stuff::Oak);
    let shear = if wood(Stuff::Oak) { oak.shear } else { k.shear };
    pegs as f64 * 2.0 * area * shear
}

/// A roof over a round or many sided tower: rafters that all meet at one
/// point, with a ring at the eaves that has to hold the whole thrust as hoop
/// tension. This is the piece a generator usually forgets, and it is why a
/// wide cone cannot be built in timber.
///
/// `sides` is 0 for a cone and 4 or more for a pyramid.
pub fn tower_roof(radius: f64, pitch: f64, sides: usize, cover: f64, snow_on_ground: f64, of: Stuff) -> Answer {
    if radius <= 0.0 {
        return Err(no("a tower roof with no radius", "give it a radius", radius, 0.1, "m", "ours"));
    }
    let k = book(of);
    let rad = pitch / 180.0 * PI;
    let c = max(cos(rad), 0.08);
    let rise = radius * sin(rad) / c;
    let slope = radius / c;
    if slope > longest_piece(of) {
        return Err(no(
            &format!("the rafters of a {} m cone at {} degrees are {} m long, and {} is got in lengths up to {} m", tidy(radius * 2.0), tidy(pitch), tidy(slope), k.name, tidy(longest_piece(of))),
            &format!("bring the tower under {} m across, lower the pitch, or frame the cone in steel or glulam", tidy(2.0 * longest_piece(of) * c)),
            slope,
            longest_piece(of),
            "m in one piece",
            "ours, after the lengths reported in the carpentry literature; estimated",
        ));
    }
    let all = stock(of);
    // The rafters stand at about 500 mm at the eaves, which is where they are
    // furthest apart.
    let gap = 0.5;
    let n = limit(ceil(TAU * radius / gap), 6.0, 400.0) as usize;
    let gap = TAU * radius / n as f64;
    for (w, d) in all.iter() {
        let snow_load = snow(snow_on_ground, pitch);
        // A rafter of a cone carries a wedge, so the load per metre run grows
        // from nothing at the apex to its full value at the eaves. Taken as
        // an even load of two thirds of the value at the eaves, which is the
        // same bending at the middle to within a tenth. That substitution is
        // ours.
        let la = ((cover + snow_load * c) * gap + k.heavy * w * d) * 0.67;
        let ll = snow_load * c * gap * 0.67;
        let used = beam_used(slope, la, ll, *w, *d, &k, ROOF_BOW);
        if used > 1.0 {
            continue;
        }
        // The thrust of each rafter at the eaves, and the ring that holds it.
        let plan = (cover / c + snow_load) * gap + k.heavy * w * d / c;
        let push = plan * radius * 2.0 * radius * 2.0 / (8.0 * max(rise, 0.3)) / 2.0;
        // Hoop tension in the eaves ring: T = H times R, with H the push per
        // metre of the circumference.
        let hoop = push / gap * radius;
        // The ring is a timber curb, scarfed and strapped. Its section has to
        // hold the hoop tension across the net section of the scarf, which is
        // half the piece.
        let mut ring = None;
        for (rw, rd) in all.iter() {
            if hoop <= k.pull * rw * rd * 0.5 {
                ring = Some((*rw, *rd));
                break;
            }
        }
        let (rw, rd) = match ring {
            Some(r) => r,
            None => {
                let most = k.pull * 0.5 * 0.5 * 0.85 * 0.5;
                return Err(no(
                    &format!("the eaves ring of a {} m cone has to hold {} kN of hoop tension", tidy(radius * 2.0), tidy(hoop)),
                    "put a tie beam or a ring of iron at the eaves, or bring the tower down to a span the ring can hold, or frame the cone in steel",
                    hoop,
                    most,
                    "kN",
                    "hoop tension T equals H times R for a ring under an even inward push, which is the standard ring formula; the scarf taking half the section is ours",
                ));
            }
        };
        let mut b = Build::new(
            format!(
                "{} roof in {} over a {} m tower, {} rafters {} x {} mm, eaves ring {} x {} mm",
                if sides == 0 { "conical" } else { "pyramidal" }, k.name, tidy(radius * 2.0), n, mm(*w), mm(*d), mm(rw), mm(rd)
            ),
            "rafters by EN 1995-1-1 section 6.1.6; the ring by the hoop formula T equals H R; the even load standing for the wedge is ours and estimated",
        );
        b.depth = rise;
        b.weight = plan / max(gap, 0.01);
        b.thrust = push / gap;
        b.bearing = 0.1;
        b.spacing = gap;
        b.used = used;
        let corners = if sides == 0 { n } else { sides };
        for i in 0..n {
            let t = i as f64 / n as f64 * TAU;
            // On a pyramid the rafters of one face lie in that face.
            let r = if sides == 0 { radius } else { radius * cos(PI / sides as f64) / max(cos(((t * sides as f64 / TAU).fract() - 0.5) * TAU / sides as f64), 0.3) };
            let r = min(r, radius * 1.45);
            b.add("rafter", p3(r * cos(t), r * sin(t), 0.0), p3(0.0, 0.0, rise), *w, *d, k.mat);
        }
        for i in 0..corners {
            let (t0, t1) = (i as f64 / corners as f64 * TAU, (i + 1) as f64 / corners as f64 * TAU);
            b.add("eaves ring", p3(radius * cos(t0), radius * sin(t0), -rd / 2.0), p3(radius * cos(t1), radius * sin(t1), -rd / 2.0), rw, rd, k.mat);
        }
        // A ring of collars halfway up holds the rafters in, as a cone roof
        // of any size is framed.
        for i in 0..corners {
            let (t0, t1) = (i as f64 / corners as f64 * TAU, (i + 1) as f64 / corners as f64 * TAU);
            let r = radius * 0.5;
            b.add("collar ring", p3(r * cos(t0), r * sin(t0), rise * 0.5), p3(r * cos(t1), r * sin(t1), rise * 0.5), 0.08, 0.14, k.mat);
        }
        return Ok(b);
    }
    Err(no(
        &format!("no rafter in {} reaches up a {} m slope", k.name, tidy(slope)),
        "bring the tower down to about 9 m across, or lower the pitch, or frame the cone in steel",
        radius * 2.0,
        9.0,
        "m",
        "rafter sized in bending by EN 1995-1-1 section 6.1.6 against the stock sizes a yard keeps",
    ))
}

/// A glued laminated arch over a long span, as a hall or a pool is roofed.
/// The arch is a parabola, so that an even load gives almost no bending, and
/// what is left is the bending from the load on one half only.
pub fn glulam_arch(span: f64, rise: f64, spacing: f64, load: f64) -> Answer {
    if rise <= 0.0 || span <= 0.0 {
        return Err(no("an arch with no rise", "give it a rise of about a fifth of the span", rise, span / 8.0, "m", "ours"));
    }
    if rise < span / 12.0 {
        return Err(no(
            "the arch is too flat: a flat arch pushes its abutments apart harder than they can hold",
            "raise it to at least a seventh of the span",
            rise,
            span / 7.0,
            "m",
            "ours, after the rise to span ratios of built glulam arches; estimated",
        ));
    }
    let k = book(Stuff::Glulam);
    let w = load * spacing;
    // Thrust of a parabolic arch under an even load.
    let push = w * span * span / (8.0 * rise);
    // Bending from the load on one half only, which is the case that sizes a
    // two pin arch: about W L squared over 50 at the quarter point. The
    // divisor is ours, after the usual influence lines for a two pin arch,
    // and is an estimate.
    let moment = w * span * span / 50.0;
    for d in glulam_depths() {
        for b0 in [0.14, 0.19, 0.24, 0.32, 0.4] {
            let z = b0 * d * d / 6.0;
            let area = b0 * d;
            let stress = moment / z + push / area;
            if stress <= k.bend && d <= span / 25.0 + 0.4 {
                let mut out = Build::new(
                    format!("glulam arch {} x {} mm at {} m, span {} m, rise {} m", mm(b0), mm(d), tidy(spacing), tidy(span), tidy(rise)),
                    "arch thrust W L squared over 8 r; the bending from half span loading taken as W L squared over 50 is ours and estimated; the section by EN 1995-1-1 section 6.2.4, bending with axial compression",
                );
                out.depth = rise;
                out.weight = load;
                out.thrust = push / spacing;
                out.bearing = 0.3;
                out.spacing = spacing;
                out.used = stress / k.bend;
                let n = 16;
                for i in 0..n {
                    let at = |j: usize| {
                        let u = j as f64 / n as f64;
                        let x = u * span;
                        p3(x, 0.0, 4.0 * rise * u * (1.0 - u))
                    };
                    out.add("arch", at(i), at(i + 1), b0, d, Mat::Timber);
                }
                return Ok(out);
            }
        }
    }
    Err(no(
        "no glulam section carries the arch",
        "raise the arch, bring the arches closer together, or build it in steel",
        span,
        60.0,
        "m",
        "EN 1995-1-1 section 6.2.4",
    ))
}
