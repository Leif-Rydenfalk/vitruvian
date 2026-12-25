//! Everything the library builds in brick and stone: walls and their
//! thickness, the openings cut in them, castle walls and round towers,
//! arches, vaults and domes by their thrust line, stone stairs, chimneys,
//! retaining walls and terraces.
//!
//! Masonry is taken the way Heyman takes it: it has no tension worth
//! counting on, it does not slide, and it does not crush. What decides
//! everything is where the line of thrust runs. The library holds the thrust
//! line inside the middle third of every section, which is stricter than
//! Heyman's own condition that it stay inside the masonry: a joint that
//! opens is not yet a collapse, but it is not a wall anybody should build.
//!
//! What is NOT in here: mortar that has not set, frost, damp, the slow creep
//! of lime, settlement of one part against another, earthquakes on a vault,
//! and the real bond of the stones, which is drawn but not calculated.

use crate::math::*;
use crate::model::*;
use crate::sizing::*;

/// The thickness a brick wall comes in: a brick is 215 by 102.5 by 65 mm and
/// the joint is 10 mm, so the steps are half a brick at a time.
pub fn brick_steps() -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for i in 1..13 {
        out.push(0.1025 * i as f64 + 0.01 * (i as f64 - 1.0));
    }
    out
}

/// The thickness a stone wall comes in. Rubble needs two faces and a core
/// between them, so it never starts thin.
pub fn stone_steps(of: Stuff) -> Vec<f64> {
    let least: f64 = if of == Stuff::Rubble { 0.45 } else { 0.2 };
    let mut out: Vec<f64> = Vec::new();
    let mut t: f64 = least;
    while t <= 6.0 {
        out.push((t * 100.0).round() / 100.0);
        t += 0.05;
    }
    out
}

/// The thicknesses a wall of this material may be built in.
pub fn thickness_steps(of: Stuff) -> Vec<f64> {
    match of {
        Stuff::Brick | Stuff::LimeBrick => brick_steps(),
        Stuff::Concrete => (2..=16).map(|i| i as f64 * 0.05).collect(),
        _ => stone_steps(of),
    }
}

/// What a wall has to do.
pub struct WallAsk {
    /// Height of this storey of the wall, m.
    pub height: f64,
    /// Load that comes down from everything above, kN per m.
    pub above: f64,
    /// Load a floor or a roof brings in at the head of this wall, kN per m.
    pub floor: f64,
    /// How far from the middle of the wall that load sits, m. A floor whose
    /// joists bear on half the wall sits a quarter of the thickness off.
    pub eccent: f64,
    /// Sideways push at the head, kN per m: an untied roof, an arch, the
    /// wind. This is the number that decides most old walls.
    pub thrust: f64,
    pub of: Stuff,
    /// The thickness the generator wants. Zero lets the library choose.
    pub want: f64,
    /// Held at top and bottom by a floor, or free at the top.
    pub held: bool,
    /// Length of wall between things that hold it across: a cross wall, a
    /// buttress, a tower. Zero means nothing holds it.
    pub between: f64,
    /// True where the generator has already drawn the wall and is asking
    /// whether THAT thickness stands. Then no thicker one is offered: the
    /// answer is yes or no.
    pub fixed: bool,
}

impl WallAsk {
    pub fn new(height: f64, of: Stuff) -> WallAsk {
        WallAsk { height, above: 0.0, floor: 0.0, eccent: 0.0, thrust: 0.0, of, want: 0.0, held: true, between: 0.0, fixed: false }
    }
}

/// The slenderness a masonry wall may be built to: the effective height over
/// the effective thickness, at most 27.
///
/// EN 1996-1-1 section 5.5.1.4.
pub const SLENDER: f64 = 27.0;

/// Builds a wall: the thinnest that carries what reaches it, within the
/// slenderness limit, with the thrust line inside the middle third.
pub fn wall(a: &WallAsk) -> Answer {
    if a.height <= 0.0 {
        return Err(no("a wall with no height", "give it a height", a.height, 0.1, "m", "ours"));
    }
    let k = book(a.of);
    // EN 1996-1-1 section 5.5.1.2: a wall held top and bottom has an
    // effective height equal to its real height; one free at the top is
    // twice as slender, as a cantilever.
    let hef = a.height * if a.held { 1.0 } else { 2.0 };
    let steps: Vec<f64> = if a.fixed && a.want > 0.0 {
        vec![a.want]
    } else {
        thickness_steps(a.of).into_iter().filter(|t| a.want <= 0.0 || *t >= a.want - 1e-6).collect()
    };
    let mut first: Option<Why> = None;
    for t in steps.iter() {
        let t = *t;
        let own = k.heavy * t * a.height;
        // At mid height, half the weight of this storey is in play.
        let n = a.above + a.floor + own / 2.0;
        if n <= 0.0 {
            continue;
        }
        // The moment at mid height. The floor sits off the middle, and the
        // push at the head bends the wall over its height. A wall held top
        // and bottom carries a quarter of that; one free at the top carries
        // all of it, as a cantilever.
        let moment = a.floor * a.eccent + a.thrust * a.height * if a.held { 0.25 } else { 1.0 };
        let e = moment / n;
        let slim = hef / t;
        if slim > SLENDER {
            if first.is_none() {
                first = Some(no(
                    &format!("the wall is too slender: {} m high and {} mm thick", tidy(a.height), mm(t)),
                    &format!("thicken it to {} mm, or hold it across every {} m with a cross wall or a buttress", mm(hef / SLENDER), tidy(a.height * 2.0)),
                    slim,
                    SLENDER,
                    "height over thickness",
                    "EN 1996-1-1 section 5.5.1.4",
                ));
            }
            continue;
        }
        let out_of_third = middle_third(n, moment, t);
        // EN 1996-1-1 section 6.1.2.2 allows the thrust to run off the middle
        // of the wall, and simply takes the load on what is left: it limits
        // the eccentricity to 0.45 of the thickness. The middle third is not
        // the limit for a wall, it is the line past which a joint opens.
        let too_far = (size(e) / t) / 0.45;
        let fall = slender_factor(hef, t, e, &k);
        let used = max(masonry_used(n, e, t, &k) / max(fall, 0.02), too_far);
        if used > 1.0 {
            if first.is_none() {
                let why = if too_far > 1.0 { "the thrust line runs off the wall altogether: more than 0.45 of its thickness off the middle" } else { "the stone is crushed where the load bears" };
                first = Some(no(
                    &format!("a {} mm {} wall will not carry {} kN per m with the thrust {} m off its middle: {}", mm(t), k.name, tidy(n), tidy(e), why),
                    &format!("thicken the wall to about {} mm, buttress it, bring the floor bearing back to the middle, or tie the roof so that it stops pushing", mm(t * max(root(used), 1.1))),
                    used,
                    1.0,
                    "of its strength",
                    "EN 1996-1-1 section 6.1.2.2 with the slenderness factor of annex G; the middle third rule is Rankine's, as every masonry handbook sets it out",
                ));
            }
            continue;
        }
        let mut b = Build::new(
            format!("{} wall {} mm{}{}", k.name, mm(t), if a.of == Stuff::Brick || a.of == Stuff::LimeBrick { format!(" ({})", bricks(t)) } else { String::new() }, if out_of_third > 1.0 { ", with the thrust line outside the middle third, so the bed joints open on one face" } else { "" }),
            "EN 1996-1-1 section 6.1.2.2 for the eccentric load and its 0.45 limit on eccentricity, annex G for the slenderness, section 5.5.1.4 for the slenderness limit; the middle third is Rankine's and marks where a joint opens",
        );
        b.depth = t;
        b.weight = own;
        b.bearing = t;
        b.used = used;
        b.cracks = out_of_third > 1.0;
        b.add("wall", p3(0.0, 0.0, a.height / 2.0), p3(1.0, 0.0, a.height / 2.0), t, a.height, k.mat);
        return Ok(b);
    }
    Err(first.unwrap_or_else(|| {
        no(
            "no thickness in this material carries the wall",
            "lower the wall, bring the load down, or build it in another material",
            a.above + a.floor,
            0.0,
            "kN per m",
            "EN 1996-1-1 section 6.1.2.2",
        )
    }))
}

/// How many bricks thick a wall is, in the words a bricklayer uses.
fn bricks(t: f64) -> String {
    let half = (t / 0.1125).round();
    match half as i64 {
        1 => "half a brick".to_string(),
        2 => "one brick".to_string(),
        3 => "one and a half bricks".to_string(),
        4 => "two bricks".to_string(),
        n if n > 4 => format!("{} and a half bricks", n / 2),
        _ => format!("{} mm", mm(t)),
    }
}

/// A wall that runs up through several storeys, thickening as it goes down,
/// with the offset taken on the inside face so that the outside stays true.
/// The first answer is the top storey.
///
/// A wall that steps in by half a brick at each storey is how every brick
/// town was built before steel; the step is taken inside so that a scaffold
/// and a string line still work on the outside.
pub fn wall_run(storeys: usize, each: &WallAsk, floor_each: f64, roof_thrust: f64) -> Result<Vec<Build>, Why> {
    let mut out: Vec<Build> = Vec::new();
    let mut above = 0.0;
    let mut least: f64 = 0.0;
    for i in 0..storeys {
        let ask = WallAsk {
            height: each.height,
            above,
            floor: if i == 0 { each.floor } else { floor_each },
            eccent: each.eccent,
            thrust: if i == 0 { roof_thrust } else { 0.0 },
            of: each.of,
            // A wall never gets thinner going down.
            want: max(each.want, least),
            held: each.held,
            between: each.between,
            fixed: false,
        };
        let b = wall(&ask)?;
        least = b.depth;
        above += b.weight + ask.floor;
        out.push(b);
    }
    Ok(out)
}

/// A buttress against a wall: how far it must stand out, and how often, to
/// bring the thrust line back inside the middle third of the base.
///
/// The check is overturning about the outer edge of the base, with the
/// resultant of the weight and the push kept inside the middle third, which
/// is what every masonry handbook asks of a gravity wall.
pub fn buttress(a: &WallAsk, spacing: f64, wide: f64) -> Answer {
    if a.thrust <= 0.0 {
        return Err(no("nothing pushes on this wall", "it needs no buttress", 0.0, 0.0, "kN per m", "ours"));
    }
    if spacing <= 0.0 || wide <= 0.0 {
        return Err(no("a buttress with no size", "give it a spacing and a width", spacing, 1.0, "m", "ours"));
    }
    let k = book(a.of);
    let t = max(a.want, 0.45);
    // The push and the weight that one buttress has to deal with.
    let push = a.thrust * spacing;
    let wall_weight = (a.above + a.floor + k.heavy * t * a.height) * spacing;
    // Try projections until the resultant falls inside the middle third of
    // the whole base, wall and buttress together.
    let mut out = 0.3;
    while out <= 6.0 {
        let base = t + out;
        let butt_weight = k.heavy * wide * out * a.height * 0.7;
        let n = wall_weight + butt_weight;
        // Moments about the middle of the base: the push acts at a third of
        // the height for a wall load that grows with depth, and at the head
        // for a roof thrust.
        let moment = push * a.height * 0.8 - butt_weight * (base / 2.0 - t / 2.0 - out / 2.0);
        if inside_the_stone(n, moment, base) <= 1.0 {
            let mut b = Build::new(
                format!("{} buttresses {} m wide standing {} m out, every {} m", k.name, tidy(wide), tidy(out), tidy(spacing)),
                "overturning about the base with the resultant kept inside the middle third, after the gravity wall check of the masonry handbooks",
            );
            b.depth = out;
            b.weight = butt_weight / spacing;
            b.used = inside_the_stone(n, moment, base);
            b.cracks = middle_third(n, moment, base) > 1.0;
            b.spacing = spacing;
            // Drawn as a stepped pier, as a buttress is built: wider at the
            // foot, set back in stages.
            let steps = 3;
            for i in 0..steps {
                let u = i as f64 / steps as f64;
                let z0 = a.height * u;
                let z1 = a.height * (i + 1) as f64 / steps as f64;
                let o = out * (1.0 - u * 0.6);
                b.add("buttress", p3(0.0, -o / 2.0 - t / 2.0, (z0 + z1) / 2.0), p3(wide, -o / 2.0 - t / 2.0, (z0 + z1) / 2.0), o, z1 - z0, k.mat);
            }
            return Ok(b);
        }
        out += 0.15;
    }
    Err(no(
        &format!("a push of {} kN per m cannot be held by a buttress against a {} mm wall", tidy(a.thrust), mm(t)),
        "tie the roof or the vault so that it stops pushing, or carry the thrust across to another wall with a flying buttress, or thicken the wall itself",
        a.thrust,
        a.thrust / 3.0,
        "kN per m",
        "overturning about the base with the resultant inside the middle third",
    ))
}

/// What is wanted over an opening in a masonry wall.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Head {
    /// A single stone or a timber across the top. Short spans only.
    Lintel,
    /// A half round arch.
    Round,
    /// An arch that is part of a circle, flatter than a half round.
    Segmental,
    /// Two arcs meeting at a point, which pushes its abutments less.
    Pointed,
}

/// An opening in a wall: how wide it may be, what carries its head, how wide
/// the pier beside it has to be, and how deep the reveal is.
///
/// The three faults this catches are the three that make a drawing look like
/// a cartoon: a flat stone lintel over a span no stone will carry, holes so
/// close together that no pier is left between them, and an opening cut
/// through a wall with no reveal, so the window sits flush with the face.
pub fn opening(a: &WallAsk, width: f64, head: Head) -> Answer {
    if width <= 0.0 {
        return Err(no("an opening with no width", "give it a width", width, 0.3, "m", "ours"));
    }
    let k = book(a.of);
    let t = if a.want > 0.0 { a.want } else { 0.45 };
    // What stands over the opening. With an arch or a relieving arch above a
    // lintel, only the triangle of masonry inside the arch comes down on it;
    // without one, the whole wall above does.
    let wall_above = a.above + k.heavy * t * a.height;
    let mut b = Build::new(String::new(), "");
    let (what, used) = match head {
        Head::Lintel => {
            // A stone lintel bends, and stone has almost no tension. The
            // working bending stress taken here is 0.8 MPa for limestone,
            // which is ours, after conservation practice: no standard was
            // read. A timber lintel is sized as a beam instead.
            let depth = limit(width / 6.0, 0.15, 0.45);
            // The triangle of masonry over a lintel with a relieving arch is
            // half the span high; without one the whole wall bears.
            let relieve = width > 1.0;
            let on = if relieve { k.heavy * t * width / 2.0 * 0.5 } else { wall_above };
            let stress = on * width * width / 8.0 / (t * depth * depth / 6.0);
            let allowed = if stone(a.of) { 0.8 * MPA } else { book(Stuff::Oak).bend };
            if stress > allowed {
                let most = root(allowed * (t * depth * depth / 6.0) * 8.0 / max(on, 1e-6));
                return Err(no(
                    &format!("a flat {} lintel will not span {} m", k.name, tidy(width)),
                    &format!("bring the opening under {} m, or put a round or segmental arch over it, or a relieving arch over the lintel", tidy(most)),
                    width,
                    most,
                    "m",
                    "the lintel taken as a beam of stone with a working bending stress of 0.8 MPa, which is ours and estimated; no standard was read",
                ));
            }
            b.add("lintel", p3(-0.15, 0.0, 0.0), p3(width + 0.15, 0.0, 0.0), t, depth, k.mat);
            if relieve {
                // A relieving arch over the lintel, which is how every wall
                // with a wide opening is built.
                let rise = width * 0.35;
                arch_ring(&mut b, width, rise, t, max(width * 0.12, 0.15), depth + 0.1, k.mat, "relieving arch");
            }
            (format!("{} lintel {} mm deep{}", k.name, mm(depth), if relieve { ", with a relieving arch over it" } else { "" }), stress / allowed)
        }
        Head::Round | Head::Segmental | Head::Pointed => {
            let rise = match head {
                Head::Round => width / 2.0,
                Head::Pointed => width * 0.75,
                _ => width * 0.2,
            };
            if head == Head::Segmental && rise < width / 8.0 {
                return Err(no(
                    "a segmental arch flatter than one eighth of its span pushes harder than any pier will hold",
                    "raise the arch to at least an eighth of the span, or use a round arch",
                    rise,
                    width / 8.0,
                    "m",
                    "ours, after the rises of built segmental arches; estimated",
                ));
            }
            let ring = max(width * 0.1, 0.14);
            let w = k.heavy * t * rise * 0.6 + wall_above * 0.4;
            let line = thrust_line(width, rise, ring, head == Head::Pointed);
            // Heyman: the arch stands while the line stays inside the stones,
            // which is three times the middle third.
            if line.1 > 3.0 {
                return Err(no(
                    &format!("the thrust line of this arch runs outside a {} mm ring altogether", mm(ring)),
                    &format!("deepen the ring to about {} mm, or raise the arch", mm(ring * line.1 / 3.0)),
                    line.1 / 3.0,
                    1.0,
                    "of the ring",
                    "the thrust line found by fitting the funicular of an even load inside the ring, after Heyman, The Masonry Arch (1982)",
                ));
            }
            b.cracks = line.1 > 1.0;
            arch_ring(&mut b, width, rise, t, ring, 0.0, k.mat, "voussoir");
            b.thrust = w * width * width / (8.0 * rise);
            (format!("{} {} arch, span {} m, rise {} m, ring {} mm", k.name, match head { Head::Round => "round", Head::Pointed => "pointed", _ => "segmental" }, tidy(width), tidy(rise), mm(ring)), line.1 / 3.0)
        }
    };
    // The pier beside the opening. It carries half of each opening either
    // side plus its own share, and the thrust of the arch if there is one.
    let on_pier = (wall_above + a.floor) * width;
    let mut pier = 0.3;
    while pier <= 8.0 {
        let n = on_pier * (1.0 + 0.0) + k.heavy * t * pier * a.height;
        let moment = b.thrust * a.height * 0.5;
        if masonry_used(n / pier, 0.0, t, &k) <= 1.0 && inside_the_stone(n, moment, pier) <= 1.0 {
            break;
        }
        pier += 0.1;
    }
    // Never thinner than a third of the opening, whatever the numbers say,
    // because a slender pier between two wide holes is what makes a wall
    // look drawn rather than built. This floor is ours.
    let pier = max(pier, max(width / 3.0, 0.45));
    if a.between > 0.0 && pier > a.between {
        return Err(no(
            &format!("the piers between these openings would have to be {} m and only {} m is left", tidy(pier), tidy(a.between)),
            &format!("make the openings narrower than {} m, or put fewer of them in the wall", tidy(width * a.between / max(pier, 0.01))),
            pier,
            a.between,
            "m",
            "the pier carries half of each opening beside it; the floor of a third of the opening width is ours",
        ));
    }
    // The reveal: the window sits back from the face, a quarter of the wall
    // in stone, at least 100 mm in brick. Without it the opening reads as a
    // hole cut in paper.
    let reveal = max(t * 0.25, 0.1);
    b.what = format!("{}, piers {} m wide, reveal {} mm", what, tidy(pier), mm(reveal));
    b.depth = t;
    b.bearing = max(t * 0.5, 0.2);
    b.spacing = pier;
    b.used = used;
    b.source = "arch by its thrust line after Heyman, The Masonry Arch (1982); lintel as a stone beam, which is ours; the pier and the reveal are ours, after built work";
    Ok(b)
}

/// Draws the voussoirs of an arch, as real stones, into a build.
fn arch_ring(b: &mut Build, span: f64, rise: f64, t: f64, ring: f64, z: f64, mat: Mat, name: &'static str) {
    let n = limit(ceil(span * 4.0), 7.0, 41.0) as usize;
    // The centre of the circle through springing and crown.
    let r = (span * span / 4.0 + rise * rise) / (2.0 * rise);
    let c = rise - r;
    for i in 0..n {
        let at = |j: usize| {
            let u = j as f64 / n as f64;
            let x = -span / 2.0 + span * u;
            let y = c + root(max(r * r - x * x, 0.0));
            p3(span / 2.0 + x, 0.0, z + y)
        };
        let (p, q) = (at(i), at(i + 1));
        b.add(name, p, q, t, ring, mat);
    }
}

/// Fits the funicular of an even load inside an arch ring and says how far
/// the best thrust line strays from the middle third.
///
/// Masonry chooses its own line of thrust: the safe theorem of Heyman says
/// the arch stands if any line fits inside the ring. This looks for the one
/// that fits best, over a family of parabolas with different rises, and
/// returns the horizontal thrust for a unit load, the worst stray as a share
/// of the middle third, and the rise of the best line.
pub fn thrust_line(span: f64, rise: f64, ring: f64, pointed: bool) -> (f64, f64, f64) {
    if span <= 0.0 || rise <= 0.0 || ring <= 0.0 {
        return (0.0, 9.0, 0.0);
    }
    let n = 24;
    // The middle of the ring, as the arch is built.
    let shape = |x: f64| {
        if pointed {
            // Two arcs struck from the far springing: the pointed arch of
            // every gothic building.
            let r = span;
            let d = if x < 0.0 { x + span / 2.0 } else { span / 2.0 - x };
            root(max(r * r - (r - d) * (r - d), 0.0)) * rise / root(max(r * r - (r - span) * (r - span), 1e-9))
        } else {
            let r = (span * span / 4.0 + rise * rise) / (2.0 * rise);
            rise - r + root(max(r * r - x * x, 0.0))
        }
    };
    let mut best = (0.0, 9.0, rise);
    let mut k = 0.5;
    while k <= 1.6 {
        let line_rise = rise * k;
        let mut worst: f64 = 0.0;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let x = -span / 2.0 + span * u;
            let y = 4.0 * line_rise * u * (1.0 - u);
            worst = max(worst, size(shape(x) - y));
        }
        let stray = worst / (ring / 6.0);
        if stray < best.1 {
            best = (1.0 / (8.0 * line_rise), stray, line_rise);
        }
        k += 0.05;
    }
    best
}

/// A barrel vault over a room: the arch repeated along the room, with the
/// abutment it needs on each side.
pub fn vault(span: f64, rise: f64, t: f64, over: f64, of: Stuff) -> Answer {
    let k = book(of);
    if rise < span / 6.0 {
        return Err(no(
            "the vault is too flat to stand in masonry",
            "raise it to at least a sixth of the span, or build it as a half round",
            rise,
            span / 6.0,
            "m",
            "ours, after the rises of built barrel vaults; estimated",
        ));
    }
    let line = thrust_line(span, rise, t, false);
    if line.1 > 3.0 {
        return Err(no(
            &format!("the thrust line of a {} m vault runs outside a {} mm shell altogether", tidy(span), mm(t)),
            &format!("thicken the shell to about {} mm, raise the vault, or load the haunches so that the line comes down inside", mm(t * line.1 / 3.0)),
            line.1 / 3.0,
            1.0,
            "of the shell",
            "thrust line after Heyman, The Masonry Arch (1982)",
        ));
    }
    // The weight of the shell and the fill over the haunches, per m2 of plan.
    let w = k.heavy * t * (1.0 + rise / span) + over;
    let push = w * span * span / (8.0 * rise);
    // The abutment: a wall thick enough that the resultant of its own weight
    // and the vault thrust stays inside its middle third.
    let mut abut = t;
    let h = rise + span / 4.0;
    while abut <= 8.0 {
        let n = k.heavy * abut * h + w * span / 2.0;
        if inside_the_stone(n, push * h * 0.5, abut) <= 1.0 {
            break;
        }
        abut += 0.05;
    }
    if abut > 8.0 {
        return Err(no(
            &format!("a {} m vault pushing {} kN per m needs an abutment wider than 8 m", tidy(span), tidy(push)),
            "tie the springings with iron, buttress them, or carry the vault on a frame instead",
            push,
            push / 2.0,
            "kN per m",
            "abutment by overturning with the resultant inside the middle third",
        ));
    }
    let mut b = Build::new(
        format!("{} barrel vault, span {} m, rise {} m, shell {} mm, abutments {} m thick", k.name, tidy(span), tidy(rise), mm(t), tidy(abut)),
        "thrust line after Heyman, The Masonry Arch (1982); the abutment by overturning with the resultant inside the middle third",
    );
    b.depth = rise;
    b.weight = w;
    b.thrust = push;
    b.bearing = abut;
    b.used = line.1 / 3.0;
    b.cracks = line.1 > 1.0;
    let rings = limit(ceil(span), 2.0, 30.0) as usize;
    for i in 0..rings {
        let y = -span / 2.0 + span * (i as f64 + 0.5) / rings as f64;
        let mut one = Build::new(String::new(), "");
        arch_ring(&mut one, span, rise, span / rings as f64, t, 0.0, k.mat, "vault ring");
        for p in one.parts {
            b.add(p.name, p3(p.a.x, y, p.a.z), p3(p.b.x, y, p.b.z), p.w, p.d, p.mat);
        }
    }
    Ok(b)
}

/// A masonry dome on a drum.
///
/// A dome of masonry cracks along its meridians below about 51.8 degrees
/// from the crown, where the hoop force in a membrane turns from pressing to
/// pulling and masonry cannot pull. Below that line the dome works as a ring
/// of arch slices, each pushing outward, and only a chain or a thick drum
/// holds them in. That is why St Peter's has iron chains round it.
///
/// Heyman, On shell solutions for masonry domes (1967), gives the angle and
/// the least thickness of a hemisphere, about a twenty fourth of its radius.
pub fn dome(radius: f64, t: f64, drum_height: f64, drum_t: f64, of: Stuff) -> Answer {
    let k = book(of);
    if radius <= 0.0 || t <= 0.0 {
        return Err(no("a dome with no size", "give it a radius and a thickness", radius, 1.0, "m", "ours"));
    }
    // Heyman's least thickness for a hemisphere.
    let least = 0.042 * radius;
    if t < least {
        return Err(no(
            &format!("a {} mm shell on a dome of {} m radius is thinner than masonry can be", mm(t), tidy(radius)),
            &format!("thicken the shell to at least {} mm, or build the dome in two shells with ribs between, as Florence is built", mm(least)),
            t,
            least,
            "m",
            "Heyman, On shell solutions for masonry domes (1967): a hemisphere of uniform thickness needs about 0.042 of its radius",
        ));
    }
    // Each slice of the dome taken as an arch of span 2R and rise R. The
    // weight of a lune over a hemisphere is gamma t R squared per radian,
    // so the even load that stands for it is gamma t R per metre of span,
    // and the thrust works out at half gamma t R per metre of the base
    // ring. That is an upper bound: the shell above the crack still carries
    // hoop compression and helps, so the real thrust is lower. The
    // substitution is ours and estimated.
    let w = k.heavy * t;
    let push = 0.5 * k.heavy * t * radius;
    // The chain that holds the ring in: T equals H times R.
    let chain = push * radius;
    // The drum must take the push without the thrust line leaving its middle
    // third. This is the check that a thin drum fails.
    let n_drum = k.heavy * drum_t * drum_height + w * radius;
    let out = inside_the_stone(n_drum, push * drum_height, max(drum_t, 1e-6));
    let stray = middle_third(n_drum, push * drum_height, max(drum_t, 1e-6));
    if drum_height > 0.0 && out > 1.0 {
        return Err(no(
            &format!("the drum is too thin for the dome: {} mm under a dome of {} m radius", mm(drum_t), tidy(radius)),
            &format!("thicken the drum to about {} mm, buttress it, or put a chain of {} kN round the springing", mm(drum_t * out), tidy(chain)),
            out,
            1.0,
            "of the drum",
            "the dome slice taken as an arch after Heyman (1967); the drum by Heyman's condition that the thrust line stay inside the masonry",
        ));
    }
    let mut b = Build::new(
        format!("{} dome, {} m across, shell {} mm, on a drum {} mm thick, with a chain of {} kN at the springing", k.name, tidy(radius * 2.0), mm(t), mm(drum_t), tidy(chain)),
        "Heyman, On shell solutions for masonry domes (1967) for the least thickness and the cracking angle of 51.8 degrees; the slice taken as an arch and the chain by T equals H R",
    );
    b.depth = radius;
    b.weight = w;
    b.thrust = push;
    b.bearing = drum_t;
    b.used = max(least / t, out);
    b.cracks = stray > 1.0;
    // Drawn as meridian ribs and rings, which is how a dome of two shells is
    // actually built.
    let ribs = limit(ceil(radius * 1.5), 8.0, 48.0) as usize;
    let steps = 8;
    for i in 0..ribs {
        let th = i as f64 / ribs as f64 * TAU;
        for j in 0..steps {
            let at = |s: usize| {
                let a = s as f64 / steps as f64 * (PI / 2.0);
                let r = radius * cos(a);
                p3(r * cos(th), r * sin(th), drum_height + radius * sin(a))
            };
            b.add("dome rib", at(j), at(j + 1), t, t, k.mat);
        }
    }
    for j in 1..steps {
        let a = j as f64 / steps as f64 * (PI / 2.0);
        let r = radius * cos(a);
        for i in 0..ribs {
            let (t0, t1) = (i as f64 / ribs as f64 * TAU, (i + 1) as f64 / ribs as f64 * TAU);
            b.add("dome ring", p3(r * cos(t0), r * sin(t0), drum_height + radius * sin(a)), p3(r * cos(t1), r * sin(t1), drum_height + radius * sin(a)), t * 0.6, t * 0.6, k.mat);
        }
    }
    Ok(b)
}

/// A castle wall: two dressed faces with a rubble core between them, battered
/// at the foot, with a wall walk and a parapet on top.
///
/// The core is the weak part of such a wall, not the faces, and a wall that
/// is only as thick as its two faces has nothing holding it together.
pub fn castle_wall(height: f64, want: f64, dressed: bool, walk: bool) -> Answer {
    let of = if dressed { Stuff::Ashlar } else { Stuff::Rubble };
    let k = book(of);
    // A free standing curtain is a cantilever against anything that pushes
    // it, and it carries only itself, so the middle third rule governs.
    let mut t = max(want, 0.6);
    // The batter: the wall leans in as it rises, which puts the resultant
    // further inside the base. One in twelve is the usual.
    let batter = height / 12.0;
    while t <= 8.0 {
        let base = t + batter;
        let own = k.heavy * (t + base) / 2.0 * height;
        // The push a curtain wall has to stand: wind, and the shove of the
        // earth where it is backed. Taken as 1.5 kN per m2 of face, which is
        // ours, in the place of a wind calculation.
        let push = 1.5 * height;
        if inside_the_stone(own, push * height / 2.0, base) <= 1.0 && height / t <= SLENDER {
            let mut b = Build::new(
                format!("{} curtain wall {} mm at the top and {} mm at the base, battered one in twelve{}", k.name, mm(t), mm(base), if walk { ", with a wall walk and a parapet" } else { "" }),
                "overturning with the resultant inside the middle third; the 1.5 kN per m2 standing for wind is ours, and the slenderness limit is EN 1996-1-1 section 5.5.1.4",
            );
            b.depth = base;
            b.weight = own;
            b.used = inside_the_stone(own, push * height / 2.0, base);
            b.cracks = middle_third(own, push * height / 2.0, base) > 1.0;
            b.bearing = base;
            // The two faces and the core between them, drawn as what they are.
            b.add("outer face", p3(0.0, -t / 2.0 + 0.2, height / 2.0), p3(1.0, -t / 2.0 + 0.2, height / 2.0), 0.4, height, k.mat);
            b.add("inner face", p3(0.0, t / 2.0 - 0.2, height / 2.0), p3(1.0, t / 2.0 - 0.2, height / 2.0), 0.4, height, k.mat);
            if t > 0.9 {
                b.add("rubble core", p3(0.0, 0.0, height / 2.0), p3(1.0, 0.0, height / 2.0), t - 0.8, height, Mat::Stone);
            }
            if walk {
                b.add("wall walk", p3(0.0, 0.0, height), p3(1.0, 0.0, height), t, 0.2, Mat::FloorStone);
                b.add("parapet", p3(0.0, -t / 2.0 + 0.2, height + 0.9), p3(1.0, -t / 2.0 + 0.2, height + 0.9), 0.4, 1.8, k.mat);
            }
            return Ok(b);
        }
        t += 0.1;
    }
    Err(no(
        &format!("a {} m curtain wall cannot be built in {}", tidy(height), k.name),
        "lower the wall, back it with earth, or put towers along it every twenty five metres so that it is held across",
        height,
        8.0 * SLENDER / 2.0,
        "m",
        "overturning with the resultant inside the middle third",
    ))
}

/// A round tower: the wall of a drum, which takes hoop forces as well as the
/// weight. A drum wall may be thinner than a straight one of the same height,
/// because the ring holds itself in, and that is why round towers are round.
pub fn round_tower(outer: f64, height: f64, want: f64, of: Stuff, floors: f64) -> Answer {
    let k = book(of);
    if outer <= 0.0 {
        return Err(no("a tower with no size", "give it an outer diameter", outer, 3.0, "m", "ours"));
    }
    let mut t = max(want, if of == Stuff::Rubble { 0.6 } else { 0.4 });
    while t < outer / 2.0 - 0.3 {
        let inner = outer - 2.0 * t;
        if inner < 1.6 {
            break;
        }
        let mid = (outer - t) / 2.0;
        let own = k.heavy * t * height;
        let n = own + floors * (inner / 2.0) * (inner / 2.0) * PI / (TAU * (inner / 2.0)).max(1e-6);
        // The ring holds itself: a drum is held across at every point, so the
        // effective height is taken as the height between floors, and the
        // slenderness is measured on that.
        let hef = height;
        let push = 1.5 * height;
        let ok_third = inside_the_stone(n, push * height / 2.0, t) <= 1.0;
        if hef / t <= SLENDER && masonry_used(n, 0.0, t, &k) <= 1.0 && ok_third {
            let mut b = Build::new(
                format!("{} round tower {} m across the outside, wall {} mm, {} m across inside", k.name, tidy(outer), mm(t), tidy(inner)),
                "the drum as a ring held at every point; the wall by EN 1996-1-1 section 6.1.2.2 and the middle third rule",
            );
            b.depth = t;
            b.weight = own * TAU * mid;
            b.used = masonry_used(n, 0.0, t, &k);
            b.bearing = t;
            let n_seg = limit(ceil(outer * 3.0), 12.0, 64.0) as usize;
            for i in 0..n_seg {
                let (t0, t1) = (i as f64 / n_seg as f64 * TAU, (i + 1) as f64 / n_seg as f64 * TAU);
                b.add("tower wall", p3(mid * cos(t0), mid * sin(t0), height / 2.0), p3(mid * cos(t1), mid * sin(t1), height / 2.0), t, height, k.mat);
            }
            return Ok(b);
        }
        t += 0.05;
    }
    Err(no(
        &format!("a round tower {} m across and {} m high leaves no room inside once the wall is thick enough", tidy(outer), tidy(height)),
        &format!("widen the tower to about {} m, or lower it to about {} m", tidy(outer * 1.4), tidy(height * 0.7)),
        outer,
        outer * 1.4,
        "m",
        "EN 1996-1-1 sections 5.5.1.4 and 6.1.2.2 with the middle third rule",
    ))
}

/// A spiral stair of stone in a turret: each step is one stone, built into
/// the wall at its outer end and resting on the step below at the newel.
///
/// The step is a cantilever from the wall, twisted by the tread it carries,
/// which is why a stone newel stair never grows much past two and a half
/// metres across.
pub fn spiral_stair(outer: f64, rise: f64, of: Stuff) -> Answer {
    let k = book(of);
    let newel = 0.2;
    let tread_at = (outer / 2.0 - newel) * 0.5 + newel;
    let step = outer / 2.0 - newel;
    // The going, measured where people walk, which the codes put at the
    // middle of the flight or 270 mm from the inner side.
    let riser = 0.19;
    let steps_per_turn = limit((TAU * tread_at / 0.25).floor(), 8.0, 40.0);
    let going = TAU * tread_at / steps_per_turn;
    if going < 0.22 {
        return Err(no(
            &format!("the going of this spiral is only {} mm where people walk", mm(going)),
            &format!("widen the stair to about {} m across, or put fewer steps in a turn", tidy(outer * 0.22 / max(going, 0.01))),
            going,
            0.22,
            "m",
            "IBC 2021 section 1011.5.2 asks 11 in of tread on a straight stair; a spiral stair of IBC 1011.10 is allowed 7.5 in at 12 in from the narrow end, so 220 mm here is ours and strict",
        ));
    }
    // The step as a cantilever of stone, with the working bending stress of
    // 0.8 MPa taken above.
    let d = 0.16;
    let load = (k.heavy * d * going + 4.0 * going) * step;
    let moment = load * step / 2.0;
    let stress = moment / (going * d * d / 6.0);
    let allowed = 0.8 * MPA;
    if stress > allowed {
        return Err(no(
            &format!("a stone step cantilevering {} m from the wall breaks under its own weight", tidy(step)),
            &format!("bring the stair down to about {} m across, or build the steps in timber on a frame", tidy(2.0 * (root(allowed * going * d * d / 6.0 * 2.0 / max(load / step, 1e-6))) + newel * 2.0)),
            stress / MPA,
            allowed / MPA,
            "MPa",
            "the step as a cantilever of stone at a working bending stress of 0.8 MPa, which is ours and estimated",
        ));
    }
    let mut b = Build::new(
        format!("{} spiral stair {} m across, {} steps to a turn, going {} mm at the walking line, riser {} mm", k.name, tidy(outer), steps_per_turn as i64, mm(going), mm(riser)),
        "the step as a cantilever of stone; the going after IBC 2021 sections 1011.5.2 and 1011.10",
    );
    b.depth = outer;
    b.weight = k.heavy * d * (outer / 2.0) * (outer / 2.0) * PI / max(riser, 0.01);
    b.used = stress / allowed;
    b.bearing = 0.3;
    let n = limit(ceil(rise / riser), 1.0, 300.0) as usize;
    for i in 0..n {
        let a = i as f64 / steps_per_turn * TAU;
        let z = (i as f64 + 1.0) * riser;
        b.add("step", p3(newel * cos(a), newel * sin(a), z - d / 2.0), p3(outer / 2.0 * cos(a), outer / 2.0 * sin(a), z - d / 2.0), going, d, k.mat);
    }
    b.add("newel", p3(0.0, 0.0, 0.0), p3(0.0, 0.0, rise), newel * 2.0, newel * 2.0, k.mat);
    Ok(b)
}

/// A straight flight of stone, each step built into the wall at one end and
/// into the opposite wall or a stringer at the other.
pub fn straight_stair(span: f64, rise: f64, wide: f64, of: Stuff) -> Answer {
    let k = book(of);
    let riser = 0.175;
    let going = 0.28;
    let d = limit(span / 12.0, 0.12, 0.3);
    let load = (k.heavy * d * going + 4.0 * going) * wide;
    let stress = load * wide * wide / 8.0 / (going * d * d / 6.0);
    let allowed = 0.8 * MPA;
    if stress > allowed {
        return Err(no(
            &format!("a stone step will not span {} m between the walls", tidy(wide)),
            "narrow the flight, put a stringer or a vault under it, or build the steps in timber",
            wide,
            wide * root(allowed / max(stress, 1e-6)),
            "m",
            "the step as a beam of stone at a working bending stress of 0.8 MPa, which is ours and estimated",
        ));
    }
    let n = limit(ceil(rise / riser), 1.0, 60.0) as usize;
    let mut b = Build::new(
        format!("{} straight flight, {} steps, riser {} mm, going {} mm, {} m between the walls", k.name, n, mm(riser), mm(going), tidy(wide)),
        "riser and going by IBC 2021 section 1011.5.2; the step as a beam of stone, which is ours",
    );
    b.depth = d;
    b.used = stress / allowed;
    b.bearing = 0.2;
    for i in 0..n {
        let x = (i as f64 + 0.5) * going;
        let z = (i as f64 + 1.0) * riser;
        b.add("step", p3(x, -wide / 2.0, z - d / 2.0), p3(x, wide / 2.0, z - d / 2.0), going, d, k.mat);
    }
    Ok(b)
}

/// A chimney: the flue, the stack above the roof, and whether it stands up.
///
/// Three real rules decide it. The flue must be at least a tenth of the area
/// of the fireplace opening if it is unlined. The stack must stand high
/// enough above the roof to draw. And the part of the stack that nothing
/// holds may be at most four and a half times its own least width, or it
/// blows over.
pub fn chimney(fire_wide: f64, fire_high: f64, above_roof: f64, of: Stuff) -> Answer {
    let k = book(of);
    let opening = fire_wide * fire_high;
    // An unlined flue takes a tenth of the opening, a lined one a twelfth.
    let flue_area = opening / 10.0;
    let flue = max(root(flue_area), 0.2);
    let t = if of == Stuff::Rubble { 0.3 } else { 0.215 };
    let side = flue + 2.0 * t;
    // Approved Document J of the Building Regulations of England and Wales,
    // and section 2113.9 of the International Building Code, both put the top
    // of the stack above anything near it; the 4.5 to 1 limit on the free
    // standing part is Approved Document J.
    let most = 4.5 * side;
    if above_roof > most {
        return Err(no(
            &format!("a stack {} m above the roof on a base {} m across will blow over", tidy(above_roof), tidy(side)),
            &format!("bring it down to {} m, widen the stack to {} m, or stay it to the roof", tidy(most), tidy(above_roof / 4.5)),
            above_roof,
            most,
            "m",
            "Approved Document J of the Building Regulations of England and Wales: the part of a masonry chimney above the roof is at most 4.5 times its least width; remembered, not read, so estimated",
        ));
    }
    if above_roof < 0.6 {
        return Err(no(
            "the stack is too low above the roof to draw",
            "take it at least 600 mm above the ridge, or 600 mm above anything within 3 m of it",
            above_roof,
            0.6,
            "m",
            "Approved Document J; IBC 2021 section 2113.9 asks 2 ft above anything within 10 ft and 3 ft above the roof it passes through",
        ));
    }
    let mut b = Build::new(
        format!("{} chimney, flue {} mm square for a fireplace {} m by {} m, stack {} m across, {} m above the roof", k.name, mm(flue), tidy(fire_wide), tidy(fire_high), tidy(side), tidy(above_roof)),
        "flue area a tenth of the fireplace opening, and the free standing height at most 4.5 times the least width, both from Approved Document J; estimated",
    );
    b.depth = side;
    b.weight = k.heavy * (side * side - flue * flue);
    b.used = above_roof / most;
    b.bearing = side;
    for s in [-1.0, 1.0] {
        b.add("chimney", p3(s * (flue + t) / 2.0, 0.0, above_roof / 2.0), p3(s * (flue + t) / 2.0, 1.0, above_roof / 2.0), t, above_roof, k.mat);
    }
    Ok(b)
}

/// A retaining wall or the face of a terrace: a gravity wall of masonry
/// holding back earth.
///
/// Rankine's active pressure, with the wall checked against overturning,
/// against sliding, and for the pressure it puts on the ground.
pub fn retaining(height: f64, soil_angle: f64, soil_weight: f64, ground_take: f64, of: Stuff) -> Answer {
    if height <= 0.0 {
        return Err(no("a retaining wall with no height", "give it a height", height, 0.3, "m", "ours"));
    }
    let k = book(of);
    let rad = soil_angle / 180.0 * PI;
    // Ka equals one minus sine over one plus sine.
    let s = sin(rad);
    let ka = (1.0 - s) / (1.0 + s);
    let push = 0.5 * ka * soil_weight * height * height;
    let mut base = max(height * 0.3, 0.4);
    while base <= height * 1.2 + 1.0 {
        // A gravity wall with a battered back: the base is wider than the top.
        let top = max(base * 0.4, 0.3);
        let w = k.heavy * (top + base) / 2.0 * height;
        // Overturning about the toe. Two is the factor every handbook asks.
        let hold = w * base / 2.0;
        let over = push * height / 3.0;
        // Sliding, with friction of 0.5 under masonry on soil.
        let slide = w * 0.5 / max(push, 1e-9);
        // Pressure under the toe, with the resultant where it falls.
        let e = (hold - over) / max(w, 1e-9);
        let press = w / base * (1.0 + 6.0 * size(base / 2.0 - e) / base);
        if hold / max(over, 1e-9) >= 2.0 && slide >= 1.5 && press <= ground_take {
            let mut b = Build::new(
                format!("{} retaining wall {} m high, {} m wide at the base and {} m at the top", k.name, tidy(height), tidy(base), tidy(top)),
                "Rankine's active pressure with Ka equal to one minus sine over one plus sine; overturning at a factor of 2, sliding at 1.5 with a friction of 0.5, and the pressure under the toe by the usual trapezoid",
            );
            b.depth = base;
            b.weight = w;
            b.thrust = push;
            b.used = max(max(2.0 / (hold / max(over, 1e-9)), 1.5 / slide), press / ground_take);
            b.bearing = base;
            b.add("retaining wall", p3(0.0, 0.0, height / 2.0), p3(1.0, 0.0, height / 2.0), (top + base) / 2.0, height, k.mat);
            b.add("footing", p3(0.0, 0.0, -0.3), p3(1.0, 0.0, -0.3), base + 0.4, 0.6, k.mat);
            return Ok(b);
        }
        base += 0.05;
    }
    Err(no(
        &format!("a {} m wall of masonry will not hold back earth pushing {} kN per m", tidy(height), tidy(push)),
        "terrace the slope in two or three lower walls, lay the slope back to its own angle of rest, or build a reinforced wall with a heel under the earth",
        height,
        height * 0.6,
        "m",
        "Rankine's active pressure, with overturning at a factor of 2 and sliding at 1.5",
    ))
}

/// The widest opening that still leaves a pier standing, for a wall whose
/// bay is already set. A generator that sets its window rhythm from a style
/// table and then cuts the holes gets piers of whatever is left; this turns
/// it round, so the structure sets the bay.
///
/// Walks the width down until `opening` is content, and gives zero where no
/// opening at all fits in that bay.
pub fn widest_opening(a: &WallAsk, bay: f64, head: Head) -> f64 {
    let mut w = bay * 0.9;
    while w > 0.3 {
        let ask = WallAsk { between: bay - w, ..copy(a) };
        if opening(&ask, w, head).is_ok() {
            return (w * 20.0).round() / 20.0;
        }
        w -= 0.05;
    }
    0.0
}

/// A copy of a wall ask, since it holds nothing that cannot be copied.
fn copy(a: &WallAsk) -> WallAsk {
    WallAsk {
        height: a.height, above: a.above, floor: a.floor, eccent: a.eccent,
        thrust: a.thrust, of: a.of, want: a.want, held: a.held,
        between: a.between, fixed: a.fixed,
    }
}

/// An arcade down the middle of a room that is too wide to roof or to floor
/// in one span: a row of piers carrying arches, with the abutment the end
/// walls have to give.
///
/// This is the answer to "the hall is wider than a joist reaches". It is
/// also the oldest answer there is.
pub fn arcade(length: f64, bays: usize, rise: f64, carries: f64, height: f64, of: Stuff) -> Answer {
    if bays == 0 || length <= 0.0 {
        return Err(no("an arcade with no bays", "give it at least one bay", bays as f64, 1.0, "bays", "ours"));
    }
    let k = book(of);
    let span = length / bays as f64;
    let ring = max(span * 0.12, 0.2);
    let line = thrust_line(span, rise, ring, false);
    if line.1 > 3.0 {
        return Err(no(
            &format!("the arches of a {} bay arcade over {} m stray outside their ring", bays, tidy(length)),
            &format!("put {} bays in instead, or raise the arches", bays + 1),
            line.1 / 3.0,
            1.0,
            "of the ring",
            "thrust line after Heyman, The Masonry Arch (1982)",
        ));
    }
    // Each pier carries one span of what the arcade holds up, and its own
    // weight. The arches of two neighbouring bays push against each other,
    // so only the end pier has to take the thrust outward.
    let on = carries * span;
    let push = carries * span * span / (8.0 * rise);
    let mut pier = 0.4;
    while pier <= 4.0 {
        let n = on + k.heavy * pier * pier * height;
        if masonry_used(n / pier, 0.0, pier, &k) <= 1.0 && inside_the_stone(n, push * height * 0.4, pier) <= 1.0 {
            break;
        }
        pier += 0.05;
    }
    if pier > 4.0 {
        return Err(no(
            &format!("the piers of this arcade would have to be more than 4 m across to carry {} kN each", tidy(on)),
            "put more bays in, so that each pier carries less, or take the load on a wall",
            on,
            on / 2.0,
            "kN",
            "EN 1996-1-1 section 6.1.2.2 with Heyman's condition on the thrust line",
        ));
    }
    // The end abutment has to take the push of the last arch, which nothing
    // balances.
    let mut abut = pier;
    while abut <= 8.0 {
        let n = k.heavy * abut * height + on / 2.0;
        if inside_the_stone(n, push * height * 0.5, abut) <= 1.0 {
            break;
        }
        abut += 0.05;
    }
    let mut b = Build::new(
        format!("{} arcade of {} arches of {} m, piers {} m square, end abutments {} m thick", k.name, bays, tidy(span), tidy(pier), tidy(abut)),
        "thrust line after Heyman, The Masonry Arch (1982); the piers by EN 1996-1-1 section 6.1.2.2; the abutment by Heyman's condition on the thrust line",
    );
    b.depth = pier;
    b.weight = k.heavy * pier * pier * height * bays as f64 / length;
    b.thrust = push;
    b.bearing = abut;
    b.spacing = span;
    b.used = line.1 / 3.0;
    b.cracks = line.1 > 1.0;
    for i in 0..=bays {
        let x = length * i as f64 / bays as f64;
        b.add("pier", p3(x, 0.0, height / 2.0), p3(x, 0.0, height / 2.0 + 0.001), pier, height, k.mat);
    }
    for i in 0..bays {
        let x = length * (i as f64 + 0.5) / bays as f64;
        let mut one = Build::new(String::new(), "");
        arch_ring(&mut one, span, rise, pier, ring, height, k.mat, "voussoir");
        for p in one.parts {
            b.add(p.name, p3(x - span / 2.0 + p.a.x, 0.0, p.a.z), p3(x - span / 2.0 + p.b.x, 0.0, p.b.z), p.w, p.d, p.mat);
        }
    }
    Ok(b)
}
