//! What a building stands on, and what keeps it from falling over sideways:
//! strip and pad footings, footings stepped down a slope, rafts, piles, and
//! the check that there is a lateral system at all.
//!
//! What is NOT in here: settlement over time, consolidation of clay, heave,
//! the swelling of clay under trees, groundwater, ground that moves, slopes
//! that slide, and any dynamic analysis of an earthquake. The earthquake
//! check is the equivalent lateral force method only, which is the simplest
//! one the codes allow and is not enough for an irregular building.

use crate::math::*;
use crate::model::*;
use crate::sizing::*;

/// What a building may stand on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ground {
    Rock,
    SoftRock,
    Gravel,
    Sand,
    Clay,
    /// Made ground, peat, silt: nothing may bear on it.
    Poor,
}

/// What the ground takes, in kN per m2, before anything is known about it.
///
/// Table 1806.2 of the International Building Code 2021, the presumptive
/// load bearing values: crystalline bedrock 12,000 psf, sedimentary rock
/// 4,000 psf, sandy gravel and gravel 3,000 psf, sand and silty or clayey
/// sand 2,000 psf, clay and sandy or silty clay 1,500 psf. Made ground is
/// not in the table because nothing may bear on it without a site
/// investigation.
pub fn ground_takes(g: Ground) -> f64 {
    match g {
        Ground::Rock => 12000.0 * PSF,
        Ground::SoftRock => 4000.0 * PSF,
        Ground::Gravel => 3000.0 * PSF,
        Ground::Sand => 2000.0 * PSF,
        Ground::Clay => 1500.0 * PSF,
        Ground::Poor => 0.0,
    }
}

/// The name of the ground, for a report.
pub fn ground_name(g: Ground) -> &'static str {
    match g {
        Ground::Rock => "rock",
        Ground::SoftRock => "soft rock",
        Ground::Gravel => "sandy gravel",
        Ground::Sand => "sand",
        Ground::Clay => "clay",
        Ground::Poor => "made ground or peat",
    }
}

/// How deep a footing must go to be below the frost, m. This is the one
/// number that changes most from place to place: 450 mm in southern
/// England, 750 mm in northern England, 1220 mm in New York, 1.8 m and more
/// in central Sweden and Finland.
///
/// Section 1809.5 of the International Building Code sends it to the local
/// frost line; the numbers here are the usual ones for those places, and
/// they are estimated.
pub fn frost_depth(cold: f64) -> f64 {
    limit(cold, 0.45, 2.2)
}

/// A strip footing under a wall.
pub fn strip_footing(load: f64, wall: f64, g: Ground, frost: f64) -> Answer {
    let take = ground_takes(g);
    if take <= 0.0 {
        return Err(no(
            &format!("nothing may bear on {}", ground_name(g)),
            "take the load down to firm ground on piles, or dig the soft ground out and replace it",
            0.0,
            1.0,
            "kN per m2",
            "table 1806.2 of the International Building Code 2021 gives no value for made ground, peat or mud",
        ));
    }
    // At least as wide as the wall plus 100 mm each side, and never under
    // 450 mm, which is what a digger bucket cuts.
    let wide = max(max(load / take, wall + 0.2), 0.45);
    let wide = ceil(wide * 20.0) / 20.0;
    // The projection either side bends the footing, which sets its depth.
    // A plain concrete footing spreads the load at about 45 degrees, so the
    // depth is at least the projection (section 1809.9 of the International
    // Building Code asks the thickness to be at least the projection for
    // plain concrete).
    let out = (wide - wall) / 2.0;
    let deep = max(max(out, 0.2), 0.15);
    if wide > 4.0 {
        return Err(no(
            &format!("a strip {} m wide is wider than a strip footing is built", tidy(wide)),
            "put the whole building on a raft, or take the load down on piles",
            wide,
            4.0,
            "m",
            "ours: past about 4 m the strips of a building meet and a raft is cheaper",
        ));
    }
    let mut b = Build::new(
        format!("strip footing {} mm wide and {} mm deep, {} m below the ground, on {}", mm(wide), mm(deep), tidy(frost_depth(frost)), ground_name(g)),
        "table 1806.2 of the International Building Code 2021 for what the ground takes; section 1809.9 for the thickness of plain concrete; section 1809.5 for the frost depth",
    );
    b.depth = deep;
    b.weight = book(Stuff::Concrete).heavy * wide * deep;
    b.bearing = wide;
    b.used = load / (wide * take);
    b.add("footing", p3(0.0, 0.0, -frost_depth(frost) - deep / 2.0), p3(1.0, 0.0, -frost_depth(frost) - deep / 2.0), wide, deep, Mat::Concrete);
    Ok(b)
}

/// A pad footing under a column.
pub fn pad_footing(load: f64, column: f64, g: Ground, frost: f64) -> Answer {
    let take = ground_takes(g);
    if take <= 0.0 {
        return Err(no(
            &format!("nothing may bear on {}", ground_name(g)),
            "take the load down to firm ground on piles",
            0.0,
            1.0,
            "kN per m2",
            "table 1806.2 of the International Building Code 2021",
        ));
    }
    let side = max(max(root(load / take), column + 0.3), 0.6);
    let side = ceil(side * 20.0) / 20.0;
    if side > 6.0 {
        return Err(no(
            &format!("a pad {} m square is more than one column should carry on this ground", tidy(side)),
            "put the columns closer together, raft the whole plan, or take the load down on piles",
            side,
            6.0,
            "m",
            "ours: past about 6 m the pads of neighbouring columns meet and a raft is cheaper",
        ));
    }
    let out = (side - column) / 2.0;
    let deep = max(out * 0.6, 0.3);
    let mut b = Build::new(
        format!("pad footing {} x {} mm, {} mm deep, {} m below the ground, on {}", mm(side), mm(side), mm(deep), tidy(frost_depth(frost)), ground_name(g)),
        "table 1806.2 of the International Building Code 2021; the depth from the projection, after section 1809.9",
    );
    b.depth = deep;
    b.weight = book(Stuff::Concrete).heavy * side * side * deep;
    b.bearing = side;
    b.used = load / (side * side * take);
    b.add("footing", p3(0.0, 0.0, -frost_depth(frost) - deep / 2.0), p3(0.0, 0.0, -frost_depth(frost) - deep / 2.0), side, deep, Mat::Concrete);
    Ok(b)
}

/// Footings stepped down a slope, which is how a building sits on a hill
/// without digging the whole site out.
///
/// The top and bottom of every footing stay level, the step down is at most
/// 600 mm at a time, and the ground between two steps is not steeper than
/// one in two. A footing that follows the slope instead of stepping slides.
pub fn stepped_footing(fall: f64, along: f64, load: f64, wall: f64, g: Ground, frost: f64) -> Answer {
    if fall <= 0.0 {
        return strip_footing(load, wall, g, frost);
    }
    let slope = fall / max(along, 1e-6);
    if slope > 0.5 {
        return Err(no(
            &format!("the ground falls one in {} under this wall", tidy(1.0 / max(slope, 1e-6))),
            "cut the site into terraces with retaining walls between them, or take the building down to firm ground on piles",
            slope,
            0.5,
            "fall over run",
            "ours, after the usual limit that stepped footings are not taken down slopes steeper than one in two; section R403.1.5 of the International Residential Code asks the bottom of a footing to be level; estimated",
        ));
    }
    let base = strip_footing(load, wall, g, frost)?;
    let steps = limit(ceil(fall / 0.6), 1.0, 30.0) as usize;
    let mut b = Build::new(
        format!("{}, stepped down the slope in {} steps of {} mm", base.what, steps, mm(fall / steps as f64)),
        "table 1806.2 of the International Building Code 2021; the stepping after section R403.1.5 of the International Residential Code; the 600 mm step and the one in two limit are ours",
    );
    b.depth = base.depth;
    b.weight = base.weight;
    b.bearing = base.bearing;
    b.used = base.used;
    for i in 0..steps {
        let (x0, x1) = (along * i as f64 / steps as f64, along * (i + 1) as f64 / steps as f64);
        let z = -frost_depth(frost) - fall * (steps - i) as f64 / steps as f64;
        b.add("footing", p3(x0, 0.0, z), p3(x1, 0.0, z), base.bearing, base.depth, Mat::Concrete);
        if i + 1 < steps {
            b.add("step", p3(x1, 0.0, z), p3(x1, 0.0, z + fall / steps as f64), base.bearing, 0.3, Mat::Concrete);
        }
    }
    Ok(b)
}

/// A raft under the whole plan.
pub fn raft(total: f64, plan: f64, g: Ground) -> Answer {
    let take = ground_takes(g);
    let press = total / max(plan, 1e-6);
    if take <= 0.0 || press > take {
        return Err(no(
            &format!("the building presses {} kN per m2 on {} which takes {}", tidy(press), ground_name(g), tidy(take)),
            "take the load down to firm ground on piles or caissons under the raft",
            press,
            take,
            "kN per m2",
            "table 1806.2 of the International Building Code 2021",
        ));
    }
    // A raft is about a twentieth of the column spacing deep, and never less
    // than 400 mm. The twentieth is ours.
    let t = max(0.4, root(plan) / 20.0);
    let mut b = Build::new(
        format!("raft {} mm thick under {} m2 of plan on {}, pressing {} kN per m2", mm(t), plan as i64, ground_name(g), tidy(press)),
        "table 1806.2 of the International Building Code 2021; the thickness is ours",
    );
    b.depth = t;
    b.weight = book(Stuff::Concrete).heavy * t * plan;
    b.bearing = root(plan);
    b.used = press / take;
    b.add("raft", p3(0.0, 0.0, -t / 2.0), p3(root(plan), 0.0, -t / 2.0), root(plan), t, Mat::Concrete);
    Ok(b)
}

/// Piles down to firm ground: what one pile holds, by what it bears on at
/// the toe and what the ground grips along its side.
///
/// The capacity is the end bearing plus the shaft friction, divided by a
/// factor of safety of 2.5, which is what is usual for a pile designed from
/// soil parameters rather than from a test.
pub fn piles(load: f64, side: f64, depth: f64, g: Ground, grip: f64) -> Answer {
    let take = ground_takes(g);
    if take <= 0.0 {
        return Err(no(
            "there is no firm ground for the piles to reach",
            "drive the piles deeper until they reach rock or dense sand, or use friction piles with a tested capacity",
            depth,
            depth * 2.0,
            "m",
            "table 1806.2 of the International Building Code 2021",
        ));
    }
    let toe = PI * side * side / 4.0 * take * 3.0;
    let shaft = PI * side * depth * grip;
    let one = (toe + shaft) / 2.5;
    if one <= 0.0 {
        return Err(no("the pile holds nothing", "make it longer or wider", one, 1.0, "kN", "ours"));
    }
    let n = limit(ceil(load / one), 1.0, 400.0) as usize;
    let mut b = Build::new(
        format!("{} piles {} mm across and {} m deep to {}, each holding {} kN", n, mm(side), tidy(depth), ground_name(g), tidy(one)),
        "end bearing taken as three times the presumptive value of table 1806.2 of the International Building Code 2021, plus shaft friction, at a factor of safety of 2.5; the factor of three on end bearing and the 2.5 are ours and estimated",
    );
    b.depth = depth;
    b.weight = book(Stuff::Concrete).heavy * PI * side * side / 4.0 * depth * n as f64;
    b.bearing = side;
    b.used = load / (one * n as f64);
    for i in 0..n {
        let x = (i as f64 - (n as f64 - 1.0) / 2.0) * side * 3.0;
        b.add("pile", p3(x, 0.0, -depth), p3(x, 0.0, 0.0), side, side, Mat::Concrete);
    }
    Ok(b)
}

// ---- standing up sideways --------------------------------------------

/// What holds a building against wind and earthquake.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lateral {
    /// Walls in the plane of the push.
    ShearWalls,
    /// Beams and columns joined so that the joints carry moment.
    MomentFrame,
    /// Diagonals in the frame.
    Braced,
    /// A core of walls round the lifts and stairs.
    Core,
    /// Nothing at all. A building with this does not stand.
    None,
}

/// What a lateral system has to hold.
pub struct SwayAsk {
    pub height: f64,
    /// The plan, m.
    pub wide: f64,
    pub deep: f64,
    pub storeys: usize,
    /// Weight of the whole building, kN.
    pub weight: f64,
    /// Length of wall in the plane of the push, on the worst storey, m.
    pub walls_along: f64,
    pub walls_across: f64,
    pub system: Lateral,
    /// How far the middle of the walls sits from the middle of the plan, m.
    /// A building whose stiffness is all on one side twists.
    pub off_centre: f64,
}

/// Checks that the building has something to hold it sideways, and says what
/// is missing.
///
/// The wind comes from chapter 27 of ASCE 7-16 through the same routine the
/// rest of the program uses. The earthquake is the equivalent lateral force
/// of ASCE 7-16 section 12.8, which is the simplest method the code allows.
pub fn stability(a: &SwayAsk) -> Answer {
    if a.system == Lateral::None {
        return Err(no(
            "the building has nothing at all to hold it sideways",
            "put shear walls each way, brace the frame, make the joints carry moment, or build a core round the stairs and lifts",
            0.0,
            1.0,
            "lateral systems",
            "section 1609.1.4 of the International Building Code 2021 asks for a continuous load path for lateral force",
        ));
    }
    let (shear_x, moment_x) = crate::bones::wind(a.height, a.deep);
    let (shear_y, moment_y) = crate::bones::wind(a.height, a.wide);
    // The earthquake, by section 12.8 of ASCE 7-16. The map values here are
    // New York on site class D, which is what the rest of the program uses.
    let sds = 2.0 / 3.0 * 1.57 * 0.296;
    let sd1 = 2.0 / 3.0 * 2.40 * 0.061;
    let r = match a.system {
        Lateral::ShearWalls | Lateral::Core => 5.0,
        Lateral::Braced => 3.25,
        Lateral::MomentFrame => 8.0,
        Lateral::None => 1.0,
    };
    // The period, by equation 12.8-7 with the values of table 12.8-2 for a
    // building of concrete shear walls.
    let beat = 0.016 * power(a.height / 0.3048, 0.9);
    let cs = max(min(sds / r, sd1 / (beat * r)), max(0.044 * sds, 0.01));
    let quake = cs * a.weight;
    let push_x = max(shear_x, quake);
    let push_y = max(shear_y, quake);
    // Twist: a building whose stiffness sits off the middle of its plan
    // twists under the push, and the far corner moves much further than the
    // middle. ASCE 7-16 section 12.8.4.3 calls past 1.2 an irregularity.
    let twist = 1.0 + 6.0 * size(a.off_centre) / max(a.wide, 1e-6);
    if twist > 1.4 {
        return Err(no(
            &format!("the walls that hold this building sit {} m off the middle of the plan, so it twists", tidy(a.off_centre)),
            "put walls or bracing on the open side as well, so that the stiffness sits near the middle of the plan",
            twist,
            1.4,
            "times the straight sway",
            "ASCE 7-16 section 12.8.4.3, where a ratio past 1.2 is a torsional irregularity and past 1.4 is an extreme one",
        ));
    }
    match a.system {
        Lateral::ShearWalls | Lateral::Core => {
            // Walls of 200 mm of concrete take about 0.5 MPa of shear over
            // their length, which is the limit of ACI 318-19 section 11.5.4.3
            // of 8 root f'c in pound units.
            let hold = |l: f64| l * 0.2 * 8.0 * root(C_FC / PSI) * PSI * 0.8;
            let need_x = push_x * twist;
            let need_y = push_y * twist;
            if hold(a.walls_along) < need_x || hold(a.walls_across) < need_y {
                let short = if hold(a.walls_along) < need_x { ("the long way", a.walls_along, need_x) } else { ("across", a.walls_across, need_y) };
                let want = short.2 / max(hold(1.0), 1e-9);
                return Err(no(
                    &format!("there is {} m of shear wall {} and {} m is needed", tidy(short.1), short.0, tidy(want)),
                    &format!("add {} m of wall that way, on every storey, or brace the frame instead", tidy(want - short.1)),
                    short.1,
                    want,
                    "m of wall",
                    "ACI 318-19 section 11.5.4.3 for what a wall takes in shear; the push from ASCE 7-16 chapter 27 for wind and section 12.8 for the earthquake",
                ));
            }
        }
        _ => {}
    }
    // Overturning, by the case 0.9 dead plus the wind of ASCE 7-16
    // section 2.3.1.
    let hold_x = 0.9 * a.weight * a.wide / 2.0;
    let hold_y = 0.9 * a.weight * a.deep / 2.0;
    if hold_x < moment_x || hold_y < moment_y {
        return Err(no(
            "the wind turns the building over",
            "widen the plan, add weight, or anchor the walls into the ground",
            min(hold_x / max(moment_x, 1e-9), hold_y / max(moment_y, 1e-9)),
            1.0,
            "of the overturning",
            "ASCE 7-16 section 2.3.1, the case of nine tenths of the dead load with the wind; NYC Building Code 2022 equation 16-19",
        ));
    }
    let mut b = Build::new(
        format!(
            "{} holding {} kN the long way and {} kN across, with {} governing and a twist factor of {}",
            match a.system { Lateral::ShearWalls => "shear walls", Lateral::Core => "a core", Lateral::Braced => "braced bays", Lateral::MomentFrame => "moment frames", Lateral::None => "nothing" },
            tidy(push_x), tidy(push_y),
            if max(shear_x, shear_y) >= quake { "wind" } else { "the earthquake" },
            tidy(twist)
        ),
        "wind by ASCE 7-16 chapter 27; earthquake by the equivalent lateral force method of ASCE 7-16 section 12.8; overturning by section 2.3.1; twist after section 12.8.4.3",
    );
    b.thrust = max(push_x, push_y);
    b.used = max(max(moment_x / max(hold_x, 1e-9), moment_y / max(hold_y, 1e-9)), twist / 1.4);
    Ok(b)
}

/// The concrete the shear walls are cast in.
const C_FC: f64 = 30.0 * MPA;
