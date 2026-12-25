//! Everything the library builds in reinforced concrete and steel: slabs,
//! beams, columns, walls and cores, steel frames, composite floors, long
//! span trusses and cantilevers with the back span that holds them down.
//!
//! The concrete follows ACI 318-19 and the steel follows AISC 360, because
//! those are the two the rest of the program already quotes. Loads are
//! factored at 1.2 dead and 1.6 live, which is equation 5.3.1b of ACI 318-19.
//!
//! What is NOT in here: fire protection, the detailing of reinforcement
//! (laps, anchorage, cover to the bars beyond a flat allowance), prestress,
//! punching shear at a flat slab column head, creep and shrinkage beyond the
//! long term deflection factor, connections of any kind in steel, and
//! lateral torsional buckling of a beam that nothing holds along its top.

use crate::math::*;
use crate::model::*;
use crate::sizing::*;

/// Strength of the concrete a part is cast in, in kN per m2. 30 MPa is the
/// usual for a floor, 50 for the columns of a tall building.
pub const C30: f64 = 30.0 * MPA;
pub const C50: f64 = 50.0 * MPA;
/// Yield of reinforcement: grade 60 bar, 60,000 psi, which is 414 MPa.
pub const REBAR: f64 = 414.0 * MPA;

/// Factored load, by equation 5.3.1b of ACI 318-19.
pub fn factored(dead: f64, live: f64) -> f64 {
    max(1.2 * dead + 1.6 * live, 1.4 * dead)
}

/// How the ends of a slab or a beam are held, which sets the least depth it
/// may be built to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ends {
    Simple,
    OneContinuous,
    BothContinuous,
    Cantilever,
}

/// The least thickness of a one way slab that needs no deflection
/// calculation: ACI 318-19 table 7.3.1.1, for grade 60 bar and normal weight
/// concrete.
pub fn slab_least(span: f64, ends: Ends) -> f64 {
    span / match ends {
        Ends::Simple => 20.0,
        Ends::OneContinuous => 24.0,
        Ends::BothContinuous => 28.0,
        Ends::Cantilever => 10.0,
    }
}

/// The least depth of a beam by the same rule: ACI 318-19 table 9.3.1.1.
pub fn beam_least(span: f64, ends: Ends) -> f64 {
    span / match ends {
        Ends::Simple => 16.0,
        Ends::OneContinuous => 18.5,
        Ends::BothContinuous => 21.0,
        Ends::Cantilever => 8.0,
    }
}

/// A one way slab of reinforced concrete.
pub fn rc_slab(span: f64, live: f64, finishes: f64, ends: Ends, room: f64) -> Answer {
    if span <= 0.0 {
        return Err(no("a slab with no span", "give it a span", span, 0.1, "m", "ours"));
    }
    let k = book(Stuff::Concrete);
    let mut t = ceil(max(slab_least(span, ends), 0.1) * 100.0) / 100.0;
    while t <= 0.45 {
        let dead = k.heavy * t + finishes;
        let w = factored(dead, live);
        // Bending of a strip one metre wide.
        let m = w * span * span / if ends == Ends::Cantilever { 2.0 } else { 8.0 };
        let d = t - 0.03;
        // The steel needed, and the share of the section it takes. ACI
        // 318-19 section 22.2: Mn equals As fy (d minus a over 2), with the
        // strength reduction factor 0.9 of table 21.2.2.
        let a_steel = m / (0.9 * REBAR * 0.9 * d);
        let ratio = a_steel / d;
        // Past about 2 percent a slab is no longer sensible: it is a beam.
        if ratio <= 0.02 && (room <= 0.0 || t <= room) {
            let mut b = Build::new(
                format!("concrete slab {} mm spanning {} m, {} mm2 of bar per metre", mm(t), tidy(span), (a_steel * 1e6) as i64),
                "least thickness by ACI 318-19 table 7.3.1.1; bending by section 22.2 with the factor 0.9 of table 21.2.2; loads factored by equation 5.3.1b",
            );
            b.depth = t;
            b.weight = k.heavy * t;
            b.bearing = max(t, 0.1);
            b.used = ratio / 0.02;
            b.add("slab", p3(0.0, 0.0, -t / 2.0), p3(span, 0.0, -t / 2.0), 1.0, t, Mat::Concrete);
            return Ok(b);
        }
        t += 0.02;
    }
    Err(no(
        &format!("a one way slab will not span {} m on its own", tidy(span)),
        &format!("put beams under it at about {} m, make it a two way slab on a grid, or post tension it", tidy(span / 2.0)),
        span,
        0.45 * 28.0,
        "m",
        "ACI 318-19 table 7.3.1.1 and section 22.2",
    ))
}

/// A beam of reinforced concrete on two supports.
pub fn rc_beam(span: f64, load: f64, live: f64, width: f64, room: f64, ends: Ends) -> Answer {
    if span <= 0.0 {
        return Err(no("a beam with no span", "give it a span", span, 0.1, "m", "ours"));
    }
    let k = book(Stuff::Concrete);
    let least = beam_least(span, ends);
    let widths: Vec<f64> = if width > 0.0 { vec![width] } else { vec![0.3, 0.4, 0.5, 0.6, 0.8, 1.0] };
    for bw in widths {
        let mut d = ceil(max(least, 0.3) * 20.0) / 20.0;
        while d <= min(2.4, if room > 0.0 { room } else { 2.4 }) {
            let own = k.heavy * bw * d;
            let w = factored(load + own, live);
            let m = w * span * span / if ends == Ends::Cantilever { 2.0 } else { 8.0 };
            let v = w * span / 2.0;
            let de = d - 0.06;
            let a_steel = m / (0.9 * REBAR * 0.9 * de);
            let ratio = a_steel / (bw * de);
            // ACI 318-19 section 22.5.5.1: the concrete alone takes two root
            // f'c in pound units, with the factor 0.75 of table 21.2.2.
            let vc = 0.75 * 2.0 * root(C30 / PSI) * PSI * bw * de;
            // Stirrups may be added up to four times that, beyond which the
            // section has to grow (section 22.5.1.2).
            let vmax = vc * 4.0;
            if ratio <= 0.025 && v <= vmax && d >= least {
                let mut b = Build::new(
                    format!("concrete beam {} x {} mm over {} m, {} mm2 of bar, {} stirrups", mm(bw), mm(d), tidy(span), (a_steel * 1e6) as i64, if v > vc { "with" } else { "nominal" }),
                    "least depth by ACI 318-19 table 9.3.1.1; bending by section 22.2; shear by sections 22.5.5.1 and 22.5.1.2; loads factored by equation 5.3.1b",
                );
                b.depth = d;
                b.weight = own;
                b.bearing = 0.2;
                b.used = max(ratio / 0.025, v / vmax);
                b.add("beam", p3(0.0, 0.0, -d / 2.0), p3(span, 0.0, -d / 2.0), bw, d, Mat::Concrete);
                return Ok(b);
            }
            d += 0.05;
        }
    }
    Err(no(
        &format!("no concrete beam of this width carries {} m", tidy(span)),
        &format!("widen the beam, deepen it past the {} m that is free, or put a column under the middle", tidy(room)),
        span,
        room * 16.0,
        "m",
        "ACI 318-19 table 9.3.1.1 and sections 22.2 and 22.5",
    ))
}

/// A column of reinforced concrete.
///
/// ACI 318-19 section 22.4.2: the axial strength of a tied column is
/// 0.80 times 0.85 f'c (Ag minus Ast) plus fy Ast, with the strength
/// reduction factor 0.65 of table 21.2.2. Slenderness may be set aside in a
/// braced frame while the effective height over the radius of gyration stays
/// under 34 minus 12 times the ratio of end moments, and the radius of a
/// rectangle is 0.3 of its side (section 6.2.5).
pub fn rc_column(load: f64, height: f64, braced: bool, strong: bool, room: f64) -> Answer {
    let fc = if strong { C50 } else { C30 };
    let mut side: f64 = 0.25;
    while side <= 2.5 {
        if room > 0.0 && side > room {
            break;
        }
        for steel in [0.01, 0.02, 0.04, 0.06] {
            let ag = side * side;
            let hold = 0.65 * 0.80 * (0.85 * fc * (1.0 - steel) + REBAR * steel) * ag;
            // Slenderness. An unbraced column is far worse: ACI puts its
            // limit at 22.
            let slim = height * if braced { 1.0 } else { 1.2 } / (0.3 * side);
            let limit_slim = if braced { 34.0 } else { 22.0 };
            if load <= hold && slim <= limit_slim {
                let mut b = Build::new(
                    format!("concrete column {} x {} mm at {} MPa with {} percent of steel", mm(side), mm(side), (fc / MPA) as i64, (steel * 100.0 + 0.5) as i64),
                    "ACI 318-19 section 22.4.2 with the factor of table 21.2.2; slenderness by section 6.2.5",
                );
                b.depth = side;
                b.weight = book(Stuff::Concrete).heavy * ag * height;
                b.bearing = side;
                b.used = max(load / hold, slim / limit_slim);
                b.add("column", p3(0.0, 0.0, 0.0), p3(0.0, 0.0, height), side, side, Mat::Concrete);
                return Ok(b);
            }
        }
        side += 0.05;
    }
    Err(no(
        &format!("a concrete column carrying {} kN over {} m cannot be built in the room there is", tidy(load), tidy(height)),
        "bring the load down by adding columns above, shorten the storey, or carry the load on a wall or a core instead",
        load,
        0.65 * 0.8 * (0.85 * fc * 0.94 + REBAR * 0.06) * 6.25,
        "kN",
        "ACI 318-19 sections 22.4.2 and 6.2.5",
    ))
}

/// A wall of reinforced concrete by the simplified method.
///
/// ACI 318-19 section 11.5.3.1: the strength is 0.55 f'c Ag times one minus
/// the square of the effective height over 32 times the thickness, with the
/// factor 0.65.
pub fn rc_wall(load: f64, height: f64, want: f64, strong: bool) -> Answer {
    let fc = if strong { C50 } else { C30 };
    let mut t = max(want, 0.15);
    while t <= 1.2 {
        let k = height / (32.0 * t);
        if k < 1.0 {
            let hold = 0.65 * 0.55 * fc * t * (1.0 - k * k);
            if load <= hold {
                let mut b = Build::new(
                    format!("concrete wall {} mm at {} MPa", mm(t), (fc / MPA) as i64),
                    "ACI 318-19 section 11.5.3.1, the simplified method for walls, with the factor of table 21.2.2",
                );
                b.depth = t;
                b.weight = book(Stuff::Concrete).heavy * t * height;
                b.bearing = t;
                b.used = load / hold;
                b.add("wall", p3(0.0, 0.0, height / 2.0), p3(1.0, 0.0, height / 2.0), t, height, Mat::Concrete);
                return Ok(b);
            }
        }
        t += 0.025;
    }
    Err(no(
        &format!("a concrete wall will not carry {} kN per m over {} m", tidy(load), tidy(height)),
        "thicken the wall past 1.2 m only with a full design, or carry the load on columns",
        load,
        0.65 * 0.55 * fc * 1.2,
        "kN per m",
        "ACI 318-19 section 11.5.3.1",
    ))
}

/// A core of shear walls round the lifts and stairs, which is what holds a
/// tall building up against the wind.
///
/// The core is taken as a hollow box. Its strength against sway is its
/// second moment about the axis asked for; the check is that the stress from
/// the overturning moment stays in compression once the weight of the
/// building is counted, and that the sway stays inside the limit.
pub fn rc_core(wide: f64, deep: f64, t: f64, height: f64, weight: f64, moment: f64) -> Answer {
    if wide <= 0.0 || deep <= 0.0 || t <= 0.0 {
        return Err(no("a core with no size", "give it a width, a depth and a wall thickness", wide, 3.0, "m", "ours"));
    }
    let area = wide * deep - (wide - 2.0 * t) * (deep - 2.0 * t);
    let inner = max(deep - 2.0 * t, 0.0);
    let i = (wide * deep * deep * deep - max(wide - 2.0 * t, 0.0) * inner * inner * inner) / 12.0;
    let z = i / (deep / 2.0);
    // The stress at the far face: weight pressing, moment pulling.
    let press = weight / area;
    let pull = moment / max(z, 1e-9);
    if pull > press {
        return Err(no(
            &format!("the core lifts off on the windward side: the wind pulls {} kN per m2 and only {} kN per m2 of weight holds it down", tidy(pull), tidy(press)),
            &format!("widen the core to about {} m, tie it down into the ground, or add outriggers to the perimeter columns", tidy(deep * root(pull / max(press, 1e-9)))),
            pull,
            press,
            "kN per m2",
            "the core taken as a hollow box in bending; the overturning check of NYC Building Code 2022 equation 16-19",
        ));
    }
    // Sway, with cracked concrete at seven tenths of its stiffness, as a
    // cantilever under a load that is even over the height.
    let e = book(Stuff::Concrete).e * 0.7;
    let even = moment * 2.0 / (height * height);
    let sway = even * power(height, 4.0) / (8.0 * e * max(i, 1e-9)) / height;
    if sway > 0.0025 {
        return Err(no(
            &format!("the building sways {} of its height, which is more than one in four hundred", tidy(sway)),
            "widen the core, add shear walls across the plan, or brace the outside frame",
            sway,
            0.0025,
            "of the height",
            "ours, after common practice: one in four hundred of the height under service wind; no authority was read",
        ));
    }
    let mut b = Build::new(
        format!("concrete core {} by {} m with {} mm walls", tidy(wide), tidy(deep), mm(t)),
        "the core as a hollow box in bending; sway at one in four hundred, which is ours after common practice",
    );
    b.depth = deep;
    b.weight = book(Stuff::Concrete).heavy * area;
    b.used = max(pull / press, sway / 0.0025);
    b.bearing = t;
    for (a, c, w) in [
        (p3(-wide / 2.0, -deep / 2.0, 0.0), p3(wide / 2.0, -deep / 2.0, 0.0), t),
        (p3(-wide / 2.0, deep / 2.0, 0.0), p3(wide / 2.0, deep / 2.0, 0.0), t),
        (p3(-wide / 2.0, -deep / 2.0, 0.0), p3(-wide / 2.0, deep / 2.0, 0.0), t),
        (p3(wide / 2.0, -deep / 2.0, 0.0), p3(wide / 2.0, deep / 2.0, 0.0), t),
    ] {
        b.add("core wall", p3(a.x, a.y, height / 2.0), p3(c.x, c.y, height / 2.0), w, height, Mat::Concrete);
    }
    Ok(b)
}

/// A rolled steel beam on two supports.
pub fn steel_beam(span: f64, load: f64, live: f64, room: f64) -> Answer {
    let k = book(Stuff::Steel);
    for s in rolled() {
        if room > 0.0 && s.d > room {
            continue;
        }
        let w = load + k.heavy * s.area;
        let used = section_used(span, w, live, s.area * 0.4, s.i, s.z, &k, (360.0, 240.0));
        if used <= 1.0 {
            let mut b = Build::new(
                format!("{} steel beam over {} m", s.name, tidy(span)),
                "bending by AISC 360 chapter F with the allowable strength of section B3.2; deflection at L over 360 live and L over 240 in all, by table 1604.3 of the International Building Code",
            );
            b.depth = s.d;
            b.weight = k.heavy * s.area;
            b.bearing = 0.1;
            b.used = used;
            b.add("beam", p3(0.0, 0.0, -s.d / 2.0), p3(span, 0.0, -s.d / 2.0), s.d * 0.5, s.d, Mat::Steel);
            return Ok(b);
        }
    }
    Err(no(
        &format!("no rolled section carries {} m in the {} m of depth there is", tidy(span), tidy(room)),
        "use a plate girder, a truss, or bring the span under about 20 m",
        span,
        20.0,
        "m",
        "AISC 360 chapter F against the W shapes of the Steel Construction Manual",
    ))
}

/// A steel column.
pub fn steel_column(load: f64, height: f64, room: f64) -> Answer {
    let k = book(Stuff::Steel);
    for (side, wall) in HOLLOW.iter() {
        if room > 0.0 && *side > room {
            continue;
        }
        let area = side * side - (side - 2.0 * wall) * (side - 2.0 * wall);
        // The radius of gyration of a square tube is close to 0.4 of its side.
        let hold = steel_post(height, area, side * 0.4, &k);
        if load <= hold && hold > 0.0 {
            let mut b = Build::new(
                format!("steel tube {} x {} x {} mm", mm(*side), mm(*side), mm(*wall)),
                "AISC 360 section E3, flexural buckling, with the allowable strength of section B3.2",
            );
            b.depth = *side;
            b.weight = k.heavy * area * height;
            b.bearing = *side;
            b.used = load / hold;
            b.add("column", p3(0.0, 0.0, 0.0), p3(0.0, 0.0, height), *side, *side, Mat::Steel);
            return Ok(b);
        }
    }
    // Then the heavier rolled shapes, turned on edge.
    for s in rolled() {
        let hold = steel_post(height, s.area, s.r, &k);
        if load <= hold && hold > 0.0 && (room <= 0.0 || s.d <= room) {
            let mut b = Build::new(format!("{} steel column", s.name), "AISC 360 section E3 with the allowable strength of section B3.2");
            b.depth = s.d;
            b.weight = k.heavy * s.area * height;
            b.bearing = s.d;
            b.used = load / hold;
            b.add("column", p3(0.0, 0.0, 0.0), p3(0.0, 0.0, height), s.d, s.d, Mat::Steel);
            return Ok(b);
        }
    }
    Err(no(
        &format!("no single steel column carries {} kN over {} m", tidy(load), tidy(height)),
        "build the column up from plates, fill the tube with concrete, or shorten the storey",
        load,
        4000.0,
        "kN",
        "AISC 360 section E3",
    ))
}

/// A composite floor: a steel beam acting with the concrete slab on top of
/// it through shear studs.
///
/// Composite action is taken as lifting the section modulus by 1.4 and the
/// second moment by 2.0, which is in the range that composite design gives
/// for a usual deck and stud layout. Those two factors are ours and
/// estimated; AISC 360 chapter I is the real method and it was not worked.
pub fn composite_floor(span: f64, live: f64, finishes: f64, spacing: f64, room: f64) -> Answer {
    let k = book(Stuff::Steel);
    // A 130 mm slab on steel deck, which is the usual.
    let slab = 0.13;
    let dead = book(Stuff::Concrete).heavy * slab * 0.8 + finishes;
    for s in rolled() {
        if room > 0.0 && s.d + slab > room {
            continue;
        }
        let w = (dead + live) * spacing + k.heavy * s.area;
        let wl = live * spacing;
        let used = section_used(span, w, wl, s.area * 0.4, s.i * 2.0, s.z * 1.4, &k, (360.0, 240.0));
        if used <= 1.0 {
            let studs = limit(ceil(span / 0.3), 4.0, 200.0) as i64;
            let mut b = Build::new(
                format!("{} steel beams at {} m under a {} mm composite deck slab, {} shear studs each", s.name, tidy(spacing), mm(slab), studs),
                "the bare section by AISC 360 chapter F; composite action taken as 1.4 on the section modulus and 2.0 on the second moment, which is ours and estimated, not worked by chapter I",
            );
            b.depth = s.d + slab;
            b.weight = dead + k.heavy * s.area / spacing;
            b.bearing = 0.1;
            b.spacing = spacing;
            b.used = used;
            b.add("beam", p3(0.0, 0.0, -s.d / 2.0 - slab), p3(span, 0.0, -s.d / 2.0 - slab), s.d * 0.5, s.d, Mat::Steel);
            b.add("deck slab", p3(0.0, 0.0, -slab / 2.0), p3(span, 0.0, -slab / 2.0), spacing, slab, Mat::Concrete);
            return Ok(b);
        }
    }
    Err(no(
        &format!("no composite beam carries {} m in {} m of depth", tidy(span), tidy(room)),
        "deepen the floor, bring the beams closer together, or use a truss",
        span,
        24.0,
        "m",
        "AISC 360 chapters F and I",
    ))
}

/// A long span truss: two chords held apart, which carry the bending as a
/// pair of forces, with a web between them.
///
/// A truss wants a depth of a tenth to a fifteenth of its span. Shallower
/// than a twentieth and the chord forces run away.
pub fn long_truss(span: f64, depth: f64, spacing: f64, load: f64, live: f64) -> Answer {
    let k = book(Stuff::Steel);
    if depth < span / 20.0 {
        return Err(no(
            &format!("a truss {} m deep over {} m is too shallow", tidy(depth), tidy(span)),
            &format!("deepen it to between {} and {} m, which is a tenth to a fifteenth of the span", tidy(span / 15.0), tidy(span / 10.0)),
            depth,
            span / 20.0,
            "m",
            "ours, after the depth to span ratios of built roof trusses; estimated",
        ));
    }
    let d = depth - 0.1;
    for chord in [0.001, 0.002, 0.004, 0.008, 0.016, 0.03, 0.05] {
        let w = (load + live) * spacing + 2.4 * chord * k.heavy;
        let i = chord * d * d / 2.0;
        let z = chord * d;
        // The web of a truss is about the size of its chord.
        let used = section_used(span, w, live * spacing, chord, i, z, &k, (240.0, 180.0));
        if used <= 1.0 {
            let panels = limit(ceil(span / max(depth, 1.0)), 4.0, 40.0) as usize;
            let mut b = Build::new(
                format!("steel trusses at {} m, {} m deep, chords of {} mm2, {} panels", tidy(spacing), tidy(depth), (chord * 1e6) as i64, panels),
                "the chords as a pair of forces at the lever arm of the depth, by AISC 360 chapters D and E; deflection by table 1604.3 of the International Building Code",
            );
            b.depth = depth;
            b.weight = 2.4 * chord * k.heavy / spacing;
            b.bearing = 0.3;
            b.spacing = spacing;
            b.used = used;
            let side = root(chord);
            for i in 0..panels {
                let (x0, x1) = (span * i as f64 / panels as f64, span * (i + 1) as f64 / panels as f64);
                b.add("top chord", p3(x0, 0.0, 0.0), p3(x1, 0.0, 0.0), side, side, Mat::Steel);
                b.add("bottom chord", p3(x0, 0.0, -depth), p3(x1, 0.0, -depth), side, side, Mat::Steel);
                b.add("web", p3(x0, 0.0, 0.0), p3(x1, 0.0, -depth), side * 0.7, side * 0.7, Mat::Steel);
                b.add("post", p3(x1, 0.0, 0.0), p3(x1, 0.0, -depth), side * 0.7, side * 0.7, Mat::Steel);
            }
            return Ok(b);
        }
    }
    Err(no(
        &format!("no truss of this depth carries {} m", tidy(span)),
        "deepen the truss, bring the trusses closer together, or hang the roof from cables",
        span,
        100.0,
        "m",
        "AISC 360 chapters D and E",
    ))
}

/// A cantilever and the back span that holds it down.
///
/// The thing a drawing always forgets: a cantilever lifts its far support.
/// If the dead load on the back span is not enough to hold that support
/// down, the building has to be tied into the ground there, or the back span
/// has to be longer. The usual rule is a back span of at least one and a
/// half times the reach, and this works the number out instead of assuming it.
pub fn cantilever(reach: f64, back: f64, dead: f64, live: f64, of: Stuff, room: f64) -> Answer {
    if reach <= 0.0 {
        return Err(no("a cantilever with no reach", "give it a reach", reach, 0.1, "m", "ours"));
    }
    // Uplift at the far support of a beam with a cantilever at one end.
    // Moments about the near support: the far reaction is the back span
    // dead load holding down, less the cantilever load turning about it.
    //   R = w_back * back / 2 - w_tip * reach^2 / (2 * back)
    // Only nine tenths of the dead load may be counted on the back span,
    // because the live load there may be absent, and the full live load
    // stands on the cantilever.
    let tip = dead + live;
    let hold = 0.9 * dead;
    let turn = tip * reach * reach / (2.0 * max(back, 1e-9)) - hold * back / 2.0;
    if turn > 0.0 {
        // The back span that would hold it down: back = reach times the
        // root of the load ratio, and never under one and a half times the
        // reach, which is the rule of thumb it has to beat anyway.
        let need = max(reach * 1.5, reach * root(tip / max(hold, 1e-9)));
        return Err(no(
            &format!("the cantilever lifts its far support by {} kN per m of width", tidy(turn)),
            &format!("make the back span at least {} m, load it with the building above, or hold it down into the ground", tidy(need)),
            back,
            need,
            "m",
            "uplift at the far support with nine tenths of the dead load holding down, after the overturning case 0.9D plus 1.0W of ASCE 7-16 section 2.3.1; the use of it for a cantilever is ours",
        ));
    }
    // Then the member itself, over twice the reach, which is how the
    // International Building Code counts a cantilever for deflection
    // (table 1604.3, note i).
    let out = match of {
        Stuff::Concrete => rc_beam(reach, dead, live, 0.0, room, Ends::Cantilever)?,
        Stuff::Steel => steel_beam(reach * 2.0, dead + live, live, room)?,
        _ => {
            let k = book(of);
            let mut found = None;
            for (w, d) in stock(of) {
                if room > 0.0 && d > room {
                    continue;
                }
                // A cantilever bends with wL squared over 2, which is four
                // times a span of the same length, so it is checked at twice.
                if beam_used(reach * 2.0, dead + live + k.heavy * w * d, live, w, d, &k, (240.0, 180.0)) <= 1.0 {
                    let mut b = Build::new(format!("{} cantilever {} x {} mm reaching {} m", k.name, mm(w), mm(d), tidy(reach)), "a cantilever counted as twice its length, by note i to table 1604.3 of the International Building Code");
                    b.depth = d;
                    b.used = beam_used(reach * 2.0, dead + live + k.heavy * w * d, live, w, d, &k, (240.0, 180.0));
                    b.add("cantilever", p3(-back, 0.0, -d / 2.0), p3(reach, 0.0, -d / 2.0), w, d, k.mat);
                    found = Some(b);
                    break;
                }
            }
            match found {
                Some(b) => b,
                None => return Err(no("no timber carries this cantilever", "shorten the reach or build it in steel", reach, 2.5, "m", "EN 1995-1-1 section 6.1.6")),
            }
        }
    };
    let mut b = out;
    b.what = format!("{}, with a back span of {} m that holds it down", b.what, tidy(back));
    Ok(b)
}
