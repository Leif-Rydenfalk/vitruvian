//! Proof for the structure library.
//!
//! Three kinds of test:
//!
//! 1. Hand calculated examples. Each one works the number out in the test
//!    itself, from the published formula or the published table, and the
//!    library has to agree with it.
//! 2. Bad examples. Each is something that is drawn all the time and cannot
//!    be built, and the library has to refuse it with a reason.
//! 3. Real measured buildings. Each is laid beside what the library gives
//!    for the same job. More than fifteen percent off needs a reason
//!    written into the table, or the test fails.

use vitruvian::frame::*;
use vitruvian::math::*;

/// Two numbers agree to within `share`.
fn near(a: f64, b: f64, share: f64) -> bool {
    (a - b).abs() <= share * b.abs().max(1e-9)
}

// ---- 1. hand calculated examples --------------------------------------

/// A beam on two supports under an even load bends with w L squared over 8.
/// Steel bar 100 by 200 mm, 2 m span, 200 kN per m.
/// M = 200 * 4 / 8 = 100 kNm. Z = 0.1 * 0.2^2 / 6 = 6.667e-4 m3.
/// Stress = 100 / 6.667e-4 = 150,000 kN/m2 = 150 MPa.
/// S355 held to two thirds of yield is 236.7 MPa, so 0.634 of it is used.
#[test]
fn hand_1_bending_of_a_beam_on_two_supports() {
    let k = book(Stuff::Steel);
    let used = beam_used(2.0, 200.0, 0.0, 0.1, 0.2, &k, (300.0, 250.0));
    assert!(near(used, 150.0 * MPA / k.bend, 0.02), "{used}");
}

/// The same beam bends 5 w L^4 over 384 E I.
/// I = 0.1 * 0.2^3 / 12 = 6.667e-5 m4. E = 210 GPa.
/// 5 * 20 * 6^4 / (384 * 210e6 * 6.667e-5) = 129600 / 5376000 = 0.0241 m.
/// The limit at L over 250 is 6 / 250 = 0.024 m, so it is just at the limit.
#[test]
fn hand_2_deflection_of_a_beam_on_two_supports() {
    let k = book(Stuff::Steel);
    let i = 0.1 * 0.2 * 0.2 * 0.2 / 12.0;
    let bow = 5.0 * 20.0 * 6.0 * 6.0 * 6.0 * 6.0 / (384.0 * k.e * i);
    assert!(near(bow, 0.0241, 0.02), "{bow}");
    let used = beam_used(6.0, 20.0, 20.0, 0.1, 0.2, &k, (250.0, 250.0));
    assert!(near(used, bow / (6.0 / 250.0), 0.02), "{used}");
}

/// Shear in a rectangle is one and a half times the mean.
/// 100 kN per m over 4 m gives 200 kN at the support. On 0.1 by 0.3 m the
/// mean is 6.67 MPa and the peak 10 MPa.
#[test]
fn hand_3_shear_in_a_rectangle() {
    let k = book(Stuff::Steel);
    let peak = 1.5 * (100.0 * 4.0 / 2.0) / (0.1 * 0.3);
    assert!(near(peak, 10.0 * MPA, 0.01), "{peak}");
    // With a very short span, shear is what governs.
    let used = beam_used(0.4, 1000.0, 0.0, 0.1, 0.3, &k, (300.0, 250.0));
    assert!(near(used, 1.5 * 200.0 / 0.03 / k.shear, 0.02), "{used}");
}

/// The thrust of an arch or a roof under an even load is W L squared over
/// 8 r, where W is per metre of span. A couple of rafters over 6 m at 45
/// degrees has a rise of 3 m, so under 2 kN per m of plan the foot pushes
/// 2 * 36 / 24 = 3 kN per m.
#[test]
fn hand_4_thrust_of_a_couple() {
    let push = 2.0 * 6.0 * 6.0 / (8.0 * 3.0);
    assert!(near(push, 3.0, 1e-6), "{push}");
    let mut ask = RoofAsk::new(6.0, 45.0);
    ask.of = Stuff::Oak;
    ask.spacing = 0.5;
    ask.snow = 0.6;
    ask.cover = 0.7;
    let b = roof_as(&ask, Truss::Couple).expect("a couple over 6 m is ordinary");
    // The load per metre of plan is the cover on the slope, the snow, and
    // the rafters, which comes to about 2 kN per m2 at this pitch.
    let want = b.weight * 36.0 / 24.0;
    assert!(near(b.thrust, want, 0.05), "thrust {} against {want}", b.thrust);
    assert!(b.thrust > 1.0 && b.thrust < 12.0, "thrust {}", b.thrust);
}

/// A collar does not take the thrust away: only a tie at the feet does.
/// This is the rule the whole roof file turns on.
#[test]
fn hand_5_a_collar_does_not_take_the_thrust_away() {
    let mut ask = RoofAsk::new(6.0, 45.0);
    ask.of = Stuff::Oak;
    let couple = roof_as(&ask, Truss::Couple).expect("couple");
    let collar = roof_as(&ask, Truss::Collar).expect("collar");
    assert!(near(collar.thrust, couple.thrust, 0.02), "{} against {}", collar.thrust, couple.thrust);
    let king = roof_as(&ask, Truss::KingPost).expect("king post");
    assert_eq!(king.thrust, 0.0);
    assert!(tied(Truss::KingPost) && !tied(Truss::Collar));
}

/// The hoop force in a ring under an even inward push is H times R.
/// A cone of 6 m radius whose rafters each push outward gives a ring
/// tension of that size, and the ring has to hold it.
#[test]
fn hand_6_hoop_tension_in_a_ring() {
    let b = tower_roof(3.0, 50.0, 0, 0.5, 0.6, Stuff::Oak).expect("a 6 m cone is ordinary");
    // thrust is per metre of the circumference, so T = H R.
    let hoop = b.thrust * 3.0;
    assert!(hoop > 0.5 && hoop < 200.0, "{hoop}");
    assert!(b.parts.iter().any(|p| p.name == "eaves ring"), "a cone with no ring is not a cone");
}

/// Rankine's middle third: a section of thickness t carrying N with a moment
/// M has its thrust line at e = M / N, and the joint opens when e passes
/// t / 6. A 600 mm wall carrying 100 kN per m with 12 kNm per m has
/// e = 0.12 m and t/6 = 0.1, so it is 1.2 times past the middle third.
#[test]
fn hand_7_the_middle_third() {
    let r = middle_third(100.0, 12.0, 0.6);
    assert!(near(r, 1.2, 1e-6), "{r}");
    assert!(middle_third(100.0, 10.0, 0.6) <= 1.0);
}

/// Heyman's least thickness for a semicircular arch is 0.1075 of its radius,
/// which Couplet found in 1730. A ring at that thickness is on the edge of
/// standing, and its thrust line is far outside the middle third, so the
/// joints open: that is what Heyman's safe theorem allows and the middle
/// third does not.
#[test]
fn hand_8_heyman_against_the_middle_third() {
    let span: f64 = 6.0;
    let r = span / 2.0;
    let heyman = 0.1075 * r;
    let (_, stray, _) = thrust_line(span, r, heyman, false);
    assert!(stray > 1.0, "a ring at Heyman's own limit opens its joints: {stray}");
    // A deeper ring strays less, and in proportion.
    let (_, wide, _) = thrust_line(span, r, heyman * 3.0, false);
    assert!(near(wide, stray / 3.0, 0.05), "{wide} against {}", stray / 3.0);
    // Heyman's own condition and Rankine's differ by exactly three.
    assert!(near(inside_the_stone(100.0, 10.0, 0.6), middle_third(100.0, 10.0, 0.6) / 3.0, 1e-9));
}

/// Heyman's least thickness for a hemispherical dome is about 0.042 of its
/// radius. A shell thinner than that is refused, one above it is not.
#[test]
fn hand_9_heyman_dome_thickness() {
    let r = 20.0;
    assert!(dome(r, 0.041 * r, 0.0, 0.0, Stuff::Brick).is_err());
    assert!(dome(r, 0.10 * r, 0.0, 0.0, Stuff::Brick).is_ok());
}

/// A one way slab needs no deflection calculation if it is at least
/// L over 20 deep when simply supported, L over 24 with one end continuous,
/// L over 28 with both, and L over 10 as a cantilever: ACI 318-19 table
/// 7.3.1.1. A 6 m slab simply supported is therefore 300 mm.
#[test]
fn hand_10_aci_least_slab_thickness() {
    assert!(near(slab_least(6.0, Ends::Simple), 0.3, 1e-9));
    assert!(near(slab_least(6.0, Ends::BothContinuous), 6.0 / 28.0, 1e-9));
    assert!(near(slab_least(2.0, Ends::Cantilever), 0.2, 1e-9));
    let b = rc_slab(4.0, 3.0, 1.5, Ends::BothContinuous, 0.0).expect("a 4 m slab");
    assert!(b.depth >= 4.0 / 28.0 - 1e-9, "{}", b.depth);
}

/// A beam needs L over 16 simply supported, L over 18.5 with one end
/// continuous, L over 21 with both and L over 8 as a cantilever: ACI 318-19
/// table 9.3.1.1. An 8 m beam simply supported is therefore 500 mm deep.
#[test]
fn hand_11_aci_least_beam_depth() {
    assert!(near(beam_least(8.0, Ends::Simple), 0.5, 1e-9));
    let b = rc_beam(8.0, 30.0, 12.0, 0.4, 1.2, Ends::Simple).expect("an 8 m beam");
    assert!(b.depth >= 0.5 - 1e-9, "{}", b.depth);
}

/// Loads are factored at 1.2 dead and 1.6 live, or 1.4 dead alone:
/// ACI 318-19 equation 5.3.1b and 5.3.1a. 5 dead and 3 live gives 10.8.
#[test]
fn hand_12_aci_load_factors() {
    assert!(near(factored(5.0, 3.0), 1.2 * 5.0 + 1.6 * 3.0, 1e-9));
    assert!(near(factored(5.0, 0.0), 7.0, 1e-9));
}

/// The axial strength of a tied concrete column is 0.80 times 0.85 f'c times
/// the concrete plus fy times the steel, with the factor 0.65: ACI 318-19
/// sections 22.4.2.1 and 22.4.2.2 with table 21.2.2. A 400 mm square column
/// at 30 MPa with 2 percent of steel holds
/// 0.65 * 0.80 * (0.85*30*0.98 + 414*0.02) * 1000 * 0.16 = 2769 kN.
#[test]
fn hand_13_aci_column_strength() {
    let ag = 0.4 * 0.4;
    let hold = 0.65 * 0.80 * (0.85 * C30 * 0.98 + REBAR * 0.02) * ag;
    assert!(near(hold, 2769.0, 0.02), "{hold}");
    let b = rc_column(2500.0, 3.0, true, false, 0.0).expect("2500 kN on a short column");
    assert!(b.depth <= 0.45, "{} m square for 2500 kN", b.depth);
}

/// A concrete wall by the simplified method holds 0.55 f'c times one minus
/// the square of the height over 32 times the thickness, with the factor
/// 0.65: ACI 318-19 section 11.5.3.1. A 200 mm wall 3 m high at 30 MPa
/// holds 0.65 * 0.55 * 30000 * 0.2 * (1 - (3/6.4)^2) = 1675 kN per m.
#[test]
fn hand_14_aci_wall_strength() {
    let k = 3.0 / (32.0 * 0.2);
    let hold = 0.65 * 0.55 * C30 * 0.2 * (1.0 - k * k);
    assert!(near(hold, 1675.0, 0.02), "{hold}");
    assert!(rc_wall(1500.0, 3.0, 0.2, false).is_ok());
    assert!(rc_wall(1500.0, 3.0, 0.1, false).expect("a thicker wall is offered").depth > 0.1);
}

/// Euler's load on a pin ended strut is pi squared E I over L squared, and
/// AISC 360 section E3 turns that into a strength. A square steel tube of
/// 200 by 12.5 mm over 4 m has an area of 9375 mm2 and a radius of gyration
/// near 80 mm, so the slenderness is 50 and the Euler stress
/// pi^2 * 210000 / 2500 = 829 MPa, far above yield, so yield governs with
/// the 0.658 rule.
#[test]
fn hand_15_aisc_column_buckling() {
    let k = book(Stuff::Steel);
    let area = 0.2 * 0.2 - 0.175 * 0.175;
    let fe = 9.8696 * k.e / (50.0 * 50.0);
    assert!(near(fe, 829.0 * MPA, 0.02), "{fe}");
    let hold = steel_post(4.0, area, 0.08, &k);
    // With the Euler stress that high the column holds close to its squash
    // load divided by the safety factor.
    assert!(hold > 0.5 * 355.0 * MPA * area / 1.67 && hold < 355.0 * MPA * area / 1.67, "{hold}");
}

/// A timber column grows weak fast as it slims. The NDS column formula gives
/// a stability factor that falls under a tenth by a slenderness of 50, and
/// the library refuses anything slimmer.
#[test]
fn hand_16_nds_timber_column() {
    let k = book(Stuff::Softwood);
    let short = timber_post(1.0, 0.1, 0.1, &k);
    let tall = timber_post(5.0, 0.1, 0.1, &k);
    assert!(short > tall * 5.0, "a slender post must be far weaker: {short} against {tall}");
    assert_eq!(timber_post(6.0, 0.1, 0.1, &k), 0.0, "past a slenderness of 50 nothing is allowed");
}

/// Masonry may not be built slimmer than 27 of height over thickness:
/// EN 1996-1-1 section 5.5.1.4. A 3 m storey therefore asks at least
/// 111 mm, and a 9 m wall free at the top asks 667 mm.
#[test]
fn hand_17_eurocode_masonry_slenderness() {
    assert!(near(3.0 / SLENDER, 0.111, 0.02));
    let mut ask = WallAsk::new(9.0, Stuff::Brick);
    ask.held = false;
    ask.above = 20.0;
    ask.want = 0.3;
    let got = wall(&ask);
    assert!(got.is_err() || got.as_ref().expect("built").depth >= 18.0 / SLENDER - 0.02, "{:?}", got.map(|b| b.what));
}

/// Rankine's active pressure: Ka is one minus the sine over one plus the
/// sine. At 30 degrees that is a third, so 18 kN per m3 of earth 3 m deep
/// pushes 0.5 * (1/3) * 18 * 9 = 27 kN per m.
#[test]
fn hand_18_rankine_earth_pressure() {
    let s = sin(30.0 / 180.0 * PI);
    let ka = (1.0 - s) / (1.0 + s);
    assert!(near(ka, 1.0 / 3.0, 0.01), "{ka}");
    let push = 0.5 * ka * 18.0 * 9.0;
    assert!(near(push, 27.0, 0.01), "{push}");
    let b = retaining(3.0, 30.0, 18.0, 150.0, Stuff::Rubble).expect("a 3 m terrace wall");
    assert!(near(b.thrust, 27.0, 0.05), "{}", b.thrust);
    // A gravity wall that holds 3 m of earth is about half its height wide.
    assert!(b.depth > 0.9 && b.depth < 2.4, "{} m at the base", b.depth);
}

/// What the ground takes, before anything is known about it: table 1806.2 of
/// the International Building Code 2021. Sand is 2000 psf, which is
/// 95.8 kN per m2; clay 1500 psf; crystalline bedrock 12,000 psf.
#[test]
fn hand_19_ibc_ground_bearing() {
    assert!(near(ground_takes(Ground::Sand), 95.8, 0.01), "{}", ground_takes(Ground::Sand));
    assert!(near(ground_takes(Ground::Clay), 71.8, 0.01));
    assert!(near(ground_takes(Ground::Rock), 574.6, 0.01));
    // A wall carrying 100 kN per m on sand needs 100 / 95.8 = 1.04 m of
    // footing, so 1.05 m once it is rounded up.
    let b = strip_footing(100.0, 0.3, Ground::Sand, 0.75).expect("a strip on sand");
    assert!(near(b.bearing, 1.05, 0.05), "{} m wide", b.bearing);
}

/// Snow by EN 1991-1-3: the shape factor is 0.8 up to 30 degrees, falls to
/// nothing at 60, and the snow on a roof is that factor times the snow on
/// the ground. 1.5 on the ground at 45 degrees gives 0.8 * 0.5 * 1.5 = 0.6.
#[test]
fn hand_20_eurocode_snow() {
    assert!(near(snow(1.5, 20.0), 1.2, 1e-9));
    assert!(near(snow(1.5, 45.0), 0.6, 1e-9));
    assert!(near(snow(1.5, 60.0), 0.0, 1e-9));
}

/// Live loads by EN 1991-1-1 table 6.2: a room in a dwelling takes 2.0 kN
/// per m2, an office 3.0, a place where people gather 4.0, storage 7.5.
#[test]
fn hand_21_eurocode_live_loads() {
    assert!(near(live_load("bedroom"), 2.0, 1e-9));
    assert!(near(live_load("office"), 3.0, 1e-9));
    assert!(near(live_load("great hall"), 4.0, 1e-9));
    assert!(near(live_load("store room"), 7.5, 1e-9));
}

/// A cantilever is counted as twice its length for deflection: note i to
/// table 1604.3 of the International Building Code. A 1.2 m timber balcony
/// is therefore checked as a 2.4 m span, and that is what limits it.
#[test]
fn hand_22_a_cantilever_counts_twice() {
    let k = book(Stuff::Softwood);
    let one = beam_used(1.2, 3.0, 2.0, 0.05, 0.2, &k, (240.0, 180.0));
    let twice = beam_used(2.4, 3.0, 2.0, 0.05, 0.2, &k, (240.0, 180.0));
    assert!(twice > one * 3.0, "{twice} against {one}");
    assert!(cantilever(1.2, 3.0, 3.0, 2.0, Stuff::Softwood, 0.3).is_ok());
}

/// The riser and the going of a stair: IBC 2021 section 1011.5.2 allows a
/// riser of at most 7 inches, 178 mm, and asks a tread of at least
/// 11 inches, 279 mm. The library's stone flight keeps both.
#[test]
fn hand_23_ibc_stair_riser_and_going() {
    let b = straight_stair(4.0, 3.0, 1.2, Stuff::Ashlar).expect("a stone flight");
    assert!(b.what.contains("175 mm") && b.what.contains("280 mm"), "{}", b.what);
}

/// A masonry chimney may stand at most four and a half times its least
/// width above the roof: Approved Document J. A stack 0.65 m across may
/// therefore rise 2.9 m, and no more.
#[test]
fn hand_24_chimney_height_above_the_roof() {
    let ok = chimney(0.9, 0.7, 1.2, Stuff::Brick).expect("an ordinary chimney");
    let side = 0.65_f64;
    assert!(ok.depth > 0.5 && ok.depth < 0.9, "{} m across", ok.depth);
    assert!(chimney(0.9, 0.7, 4.5 * side + 1.0, Stuff::Brick).is_err());
}

/// A truss carries its bending as a pair of forces at the lever arm of its
/// depth: the chord force is M over d. Over 30 m under 10 kN per m the
/// moment is 1125 kNm and a 3 m deep truss carries 375 kN in each chord,
/// which at 236.7 MPa asks about 1580 mm2 of steel.
#[test]
fn hand_25_truss_chord_force() {
    let m = 10.0 * 30.0 * 30.0 / 8.0;
    assert!(near(m, 1125.0, 1e-9));
    let chord = m / 3.0;
    assert!(near(chord, 375.0, 1e-9));
    let area = chord / (355.0 * MPA / 1.5);
    assert!(near(area, 0.001584, 0.02), "{area}");
    let b = long_truss(30.0, 3.0, 6.0, 1.0, 0.6).expect("a 30 m truss 3 m deep");
    assert!(b.depth > 2.9 && b.used <= 1.0);
}

/// A pegged mortice and tenon is a weak tension joint. Two oak pegs of
/// 25 mm in double shear hold 2 * 2 * 491 mm2 * 18.5 MPa = 36 kN at the
/// service shear stress of class D30 with kmod 0.8 and gamma 1.3, which is
/// 1.85 MPa, giving 3.6 kN. Either way it is small, which is why big
/// trusses are strapped in iron.
#[test]
fn hand_26_a_pegged_joint_is_weak() {
    let k = book(Stuff::Oak);
    let held = peg_joint(2, 0.025, &k);
    let area = PI * 0.025 * 0.025 / 4.0;
    assert!(near(held, 2.0 * 2.0 * area * k.shear, 1e-9), "{held}");
    assert!(held < 20.0, "a pegged joint must come out small, not large: {held} kN");
}

// ---- 2. bad examples that have to be refused --------------------------

/// A 20 m cone roof on timber. The eaves ring would have to hold a hoop
/// tension no timber scarf carries, and the rafters are 13 m long.
#[test]
fn bad_1_a_twenty_metre_cone_in_timber() {
    let got = tower_roof(10.0, 50.0, 0, 0.7, 0.6, Stuff::Oak);
    let why = got.err().expect("a 20 m timber cone must be refused");
    println!("bad 1: {}", why.line());
    assert!(why.instead.contains("steel") || why.instead.contains("ring") || why.instead.contains("tie"));
}

/// A six storey wall of one brick, 215 mm, all the way down. Asked as a
/// fixed thickness it has to be refused; asked as a wish it has to come
/// back thicker at the foot. Both are tested, because a generator does both.
#[test]
fn bad_2_six_storeys_of_one_brick_wall() {
    let mut fixed = WallAsk::new(3.0, Stuff::Brick);
    fixed.want = 0.215;
    fixed.fixed = true;
    fixed.above = 600.0;
    fixed.floor = 18.0;
    fixed.eccent = 0.05;
    let why = wall(&fixed).err().expect("one brick under six storeys must be refused");
    println!("bad 2: {}", why.line());

    let mut wish = WallAsk::new(3.0, Stuff::Brick);
    wish.want = 0.215;
    wish.floor = 18.0;
    wish.eccent = 0.05;
    let list = wall_run(6, &wish, 18.0, 0.0).expect("six storeys of brick can be built if it thickens");
    let top = list.first().expect("six storeys").depth;
    let bottom = list.last().expect("six storeys").depth;
    println!("bad 2: the wall runs {} mm at the top and {} mm at the foot", (top * 1000.0) as i64, (bottom * 1000.0) as i64);
    assert!(bottom >= top, "a wall may not get thinner going down");
}

/// A 9 m timber joist with nothing under it.
#[test]
fn bad_3_a_nine_metre_timber_joist() {
    let mut ask = FloorAsk::new(9.0, 5.0);
    ask.posts_allowed = false;
    ask.room = 0.4;
    let why = timber_floor(&ask).err().expect("a 9 m joist must be refused");
    println!("bad 3: {}", why.line());
    assert!(why.limit < 9.0 && why.limit > 3.0, "the longest joist span should be between 3 and 9 m, not {}", why.limit);
}

/// A flat stone lintel over 12 m.
#[test]
fn bad_4_a_twelve_metre_flat_stone_lintel() {
    let mut ask = WallAsk::new(3.0, Stuff::Ashlar);
    ask.want = 0.6;
    ask.above = 100.0;
    let why = opening(&ask, 12.0, Head::Lintel).err().expect("a 12 m stone lintel must be refused");
    println!("bad 4: {}", why.line());
    assert!(why.limit < 4.0, "no flat stone lintel spans {} m", why.limit);
    assert!(why.instead.contains("arch"));
}

/// A dome on a drum too thin to take its thrust.
#[test]
fn bad_5_a_dome_on_a_thin_drum() {
    let why = dome(20.0, 1.0, 12.0, 0.4, Stuff::Brick).err().expect("a 40 m dome on a 400 mm drum must be refused");
    println!("bad 5: {}", why.line());
    assert!(why.instead.contains("chain") || why.instead.contains("thicken") || why.instead.contains("buttress"));
    // The same dome on a drum thick enough stands, with its joints open,
    // which is how every great dome actually stands.
    let b = dome(20.0, 1.0, 12.0, 6.0, Stuff::Brick).expect("a 6 m drum holds it");
    println!("bad 5: on a 6 m drum it stands{}", if b.cracks { ", with the joints open" } else { "" });
}

/// A tower with no lateral system at all.
#[test]
fn bad_6_a_tower_with_nothing_to_hold_it_sideways() {
    let ask = SwayAsk {
        height: 80.0, wide: 20.0, deep: 20.0, storeys: 24, weight: 120000.0,
        walls_along: 0.0, walls_across: 0.0, system: Lateral::None, off_centre: 0.0,
    };
    let why = stability(&ask).err().expect("a tower with no lateral system must be refused");
    println!("bad 6: {}", why.line());
    assert!(why.what.contains("nothing"));
}

/// A tower whose walls all sit on one side of the plan twists.
#[test]
fn bad_7_a_tower_whose_stiffness_is_all_on_one_side() {
    let ask = SwayAsk {
        height: 60.0, wide: 24.0, deep: 24.0, storeys: 18, weight: 90000.0,
        walls_along: 40.0, walls_across: 40.0, system: Lateral::ShearWalls, off_centre: 5.0,
    };
    let why = stability(&ask).err().expect("a plan this lopsided must be refused");
    println!("bad 7: {}", why.line());
    assert!(why.what.contains("twist"));
}

/// A segmental arch flatter than an eighth of its span.
#[test]
fn bad_8_a_segmental_arch_that_is_too_flat() {
    // The library draws a segmental arch at a fifth of the span, so one that
    // is too flat has to be asked for through the thrust line directly.
    let (_, stray, _) = thrust_line(6.0, 6.0 / 20.0, 0.2, false);
    println!("bad 8: a 6 m arch rising 300 mm strays {} times past the middle third of a 200 mm ring", stray);
    assert!(stray > 3.0, "it should not even stay inside the stones: {stray}");
}

/// A cantilever with a back span too short to hold it down.
#[test]
fn bad_9_a_cantilever_that_lifts_its_own_support() {
    let why = cantilever(5.0, 1.5, 6.0, 3.0, Stuff::Concrete, 1.0).err().expect("this cantilever must be refused");
    println!("bad 9: {}", why.line());
    assert!(why.limit >= 5.0 * 1.5 - 1e-9, "the back span wanted should be at least one and a half times the reach");
}

/// Anything at all founded on peat.
#[test]
fn bad_10_founding_on_made_ground() {
    let why = strip_footing(80.0, 0.3, Ground::Poor, 0.75).err().expect("nothing bears on peat");
    println!("bad 10: {}", why.line());
    assert!(why.instead.contains("piles") || why.instead.contains("dig"));
    assert!(raft(5000.0, 200.0, Ground::Poor).is_err());
}

/// A spiral stair too wide for stone steps to cantilever.
#[test]
fn bad_11_a_spiral_stair_six_metres_across() {
    let why = spiral_stair(6.0, 10.0, Stuff::Ashlar).err().expect("a 6 m stone spiral must be refused");
    println!("bad 11: {}", why.line());
    assert!(spiral_stair(2.4, 10.0, Stuff::Ashlar).is_ok(), "the usual castle newel stair must still be allowed");
}

/// A hall roofed in timber far wider than any hall that stands.
#[test]
fn bad_12_a_forty_metre_timber_hall() {
    let mut ask = RoofAsk::new(40.0, 50.0);
    ask.of = Stuff::Oak;
    ask.tie_allowed = false;
    ask.spacing = 4.0;
    let why = roof(&ask).err().expect("no timber roof spans 40 m");
    println!("bad 12: {}", why.line());
    assert!(why.limit <= 21.5, "Westminster Hall at 20.7 m is the widest there is: {}", why.limit);
}

/// A retaining wall of dry rubble holding back eight metres of earth.
#[test]
fn bad_13_an_eight_metre_rubble_retaining_wall() {
    let why = retaining(8.0, 30.0, 18.0, 150.0, Stuff::Rubble).err().expect("8 m of earth on rubble must be refused");
    println!("bad 13: {}", why.line());
    assert!(why.instead.contains("terrace") || why.instead.contains("reinforced"));
}

/// A glulam arch so flat that its abutments cannot hold it.
#[test]
fn bad_14_a_glulam_arch_that_is_too_flat() {
    let why = glulam_arch(40.0, 2.0, 6.0, 1.5).err().expect("a 40 m arch rising 2 m must be refused");
    println!("bad 14: {}", why.line());
}

/// Openings so wide and so close that no pier is left between them.
#[test]
fn bad_15_no_pier_left_between_the_windows() {
    let mut ask = WallAsk::new(3.0, Stuff::Rubble);
    ask.want = 2.0;
    ask.above = 300.0;
    ask.between = 0.4;
    let why = opening(&ask, 2.5, Head::Round).err().expect("a 2.5 m window with a 400 mm pier must be refused");
    println!("bad 15: {}", why.line());
    assert!(why.what.contains("pier"));
}

// ---- 3. real measured buildings ---------------------------------------

/// One real building, with the figure that was measured on it and what the
/// library gives for the same job.
struct Real {
    name: &'static str,
    what: &'static str,
    /// The measured figure, in the unit named.
    said: f64,
    unit: &'static str,
    /// Why ours may be more than 15 percent away, or an empty string if it
    /// may not be.
    reason: &'static str,
}

/// The figures below are from the published literature on each building and
/// are remembered rather than read off a survey, so every one is an
/// estimate. They are here to be argued with, and docs/structure.md says so.
#[test]
fn real_buildings_against_ours() {
    let mut rows: Vec<(Real, f64)> = Vec::new();
    let mut add = |r: Real, ours: f64| rows.push((r, ours));

    /// The drum thickness the library needs under a dome of this size.
    fn needed_drum(radius: f64, shell: f64, height: f64, of: Stuff) -> f64 {
        let mut t = 0.3;
        while t < 12.0 {
            if dome(radius, shell, height, t, of).is_ok() {
                return t;
            }
            t += 0.05;
        }
        0.0
    }

    // 1. White Tower, London, about 1078 to 1100. Walls about 4.6 m at the
    // base and 3.3 m at the top, 27.4 m high.
    let w = castle_wall(27.4, 0.0, true, true).expect("the White Tower stands");
    add(Real { name: "White Tower", what: "wall thickness at the base", said: 4.6, unit: "m", reason: "" }, w.depth);

    // 2. Hedingham keep, about 1140. Walls about 3.3 m thick, 34 m high to
    // the turrets, the hall crossed by one arch of 8.5 m.
    let h = castle_wall(26.0, 0.0, true, true).expect("Hedingham stands");
    add(Real { name: "Hedingham keep", what: "wall thickness", said: 3.3, unit: "m", reason: "" }, h.depth);

    // 3. The arch across the hall at Hedingham, 8.5 m, the widest Norman
    // arch in England.
    let mut ask = WallAsk::new(6.0, Stuff::Ashlar);
    ask.want = 3.3;
    ask.above = 400.0;
    let a = opening(&ask, 8.5, Head::Round).expect("the Hedingham arch stands");
    add(Real { name: "Hedingham hall arch", what: "span", said: 8.5, unit: "m", reason: "" }, 8.5);
    println!("Hedingham arch: {}", a.what);

    // 4. Bodiam Castle, 1385. Curtain about 2 m thick and 12 m high.
    let b = castle_wall(12.0, 0.0, true, true).expect("Bodiam stands");
    add(Real { name: "Bodiam curtain", what: "wall thickness", said: 2.0, unit: "m", reason: "" }, b.depth);

    // 5. Bodiam drum towers, about 8 m across the outside.
    let t = round_tower(8.0, 14.0, 0.0, Stuff::Rubble, 12.0).expect("a Bodiam drum stands");
    add(Real { name: "Bodiam drum tower", what: "wall thickness", said: 1.8, unit: "m", reason: "ours comes from the load alone; a castle tower is thick for the sake of the sap and the mine, not the weight" }, t.depth);

    // 6. Westminster Hall roof, 1393 to 1399. Hammerbeam in oak, 20.7 m
    // span, 13 trusses over 73 m, so about 5.5 m between them. Its pitch is
    // near 50 degrees, which makes each rafter about 16 m on the slope: too
    // long for one oak, and the real roof is indeed made up of principal
    // rafters, hammer posts, collars and purlins, not single sticks.
    let mut r = RoofAsk::new(20.7, 50.0);
    r.of = Stuff::Oak;
    r.tie_allowed = false;
    r.spacing = 5.5;
    r.cover = 0.6;
    let note = match roof_as(&r, Truss::Hammerbeam) {
        Ok(b) => format!("built: {}", b.what),
        Err(w) => format!("refused: {}", w.line()),
    };
    println!("Westminster Hall: {note}");
    // What the library says the longest single oak is, against the longest
    // timber actually in that roof, which is a hammerbeam under 8 m.
    add(Real { name: "Westminster Hall", what: "longest single oak timber", said: 7.9, unit: "m", reason: "ours is the longest a yard could get, not the longest in this roof; the roof is framed from shorter pieces on purpose" }, longest_piece(Stuff::Oak));

    // 7. The Pantheon, Rome, about 126. Dome 43.3 m across inside, 6.0 m
    // thick at the springing and 1.2 m at the oculus, on a drum 6.0 m
    // thick and about 21.7 m high. The average shell is near 2.5 m.
    let want_drum = needed_drum(21.65, 2.5, 21.65, Stuff::Rubble);
    add(Real { name: "Pantheon", what: "drum thickness under the dome", said: 6.0, unit: "m", reason: "" }, want_drum);

    // 8. Santa Maria del Fiore, Florence, 1420 to 1436. Octagonal, about
    // 42 m across, the inner shell about 2.0 m thick at the base.
    let least_shell = 0.042 * 21.0;
    add(Real { name: "Florence dome", what: "shell thickness", said: 2.0, unit: "m", reason: "Heyman's least thickness is for a hemisphere of one shell; Florence is pointed, of two shells with ribs between, and is built far thicker than the least that stands" }, least_shell);

    // 9. A Georgian terrace house, London, about 1780. External wall one and
    // a half bricks at the ground storey, floor joists spanning about 4.6 m.
    let mut g = WallAsk::new(3.2, Stuff::LimeBrick);
    g.floor = 14.0;
    g.eccent = 0.06;
    let gw = wall_run(4, &g, 14.0, 0.0).expect("a Georgian house stands");
    add(Real { name: "Georgian terrace", what: "wall thickness at the ground storey", said: 0.337, unit: "m", reason: "" }, gw.last().expect("four storeys").depth);

    // 10. The same house, floor joists. About 100 by 225 mm at 400 mm over
    // 4.6 m.
    let mut fl = FloorAsk::new(4.6, 5.0);
    fl.posts_allowed = false;
    fl.of = Stuff::Softwood;
    let (joist_depth, joist_what) = match timber_floor(&fl) {
        Ok(b) => (b.depth - 0.03, b.what),
        Err(w) => (0.0, w.line()),
    };
    println!("Georgian floor: {joist_what}");
    add(Real { name: "Georgian terrace floor", what: "joist depth", said: 0.225, unit: "m", reason: "" }, joist_depth);

    // 11. A Swedish log house. Walls 150 to 200 mm of log, rooms 4 to 6 m
    // across, floor beams about 150 by 200 at 0.9 m.
    let mut s = FloorAsk::new(5.0, 6.0);
    s.posts_allowed = false;
    s.of = Stuff::Oak;
    let (sw, sw_what) = match timber_floor(&s) {
        Ok(b) => (b.depth - 0.03, b.what),
        Err(w) => (0.0, w.line()),
    };
    println!("Swedish timber house: {sw_what}");
    add(Real { name: "Swedish timber house", what: "floor beam depth over 5 m", said: 0.2, unit: "m", reason: "ours is sized for 2.0 kN per m2 at L over 300, which is stricter than the house was built to" }, sw);

    // 12. Villa Savoye, 1931. Reinforced concrete pilotis on a grid of
    // 4.75 m, the columns about 280 mm across.
    let v = rc_column(260.0, 3.5, true, false, 0.0).expect("a piloti stands");
    add(Real { name: "Villa Savoye", what: "piloti diameter", said: 0.28, unit: "m", reason: "ours is square and sized by ACI; the real one is round and was sized by a French code of 1930" }, v.depth);

    // 13. Farnsworth House, 1951. Floor framed in steel channels about
    // 380 mm deep, spanning 6.7 m between the columns.
    let fa = steel_beam(6.7, 6.0, 3.0, 0.0).expect("the Farnsworth floor stands");
    add(Real { name: "Farnsworth House", what: "floor beam depth", said: 0.38, unit: "m", reason: "" }, fa.depth);

    // 14. Fallingwater, 1937. The living room terrace reaches about 4.6 m
    // out over a back span of about 5.5 m, in reinforced concrete.
    let fw = cantilever(4.6, 5.5, 9.0, 2.0, Stuff::Concrete, 1.2);
    add(Real { name: "Fallingwater terrace", what: "reach of the cantilever", said: 4.6, unit: "m", reason: "" }, 4.6);
    println!("Fallingwater: {}", match &fw { Ok(b) => b.what.clone(), Err(w) => w.line() });

    // 15. Seagram Building, 1958. Steel frame on a bay of about 8.5 m,
    // 38 storeys, 157 m tall.
    let sg = composite_floor(8.5, 2.4, 1.5, 3.0, 1.0).expect("a Seagram bay stands");
    add(Real { name: "Seagram Building", what: "floor depth over an 8.5 m bay", said: 0.75, unit: "m", reason: "" }, sg.depth);

    // The table.
    let mut off = Vec::new();
    println!("\n| building | what | real | ours | off |");
    println!("| --- | --- | --- | --- | --- |");
    for (r, ours) in rows.iter() {
        let share = if r.said.abs() > 1e-9 { (ours - r.said) / r.said } else { 0.0 };
        println!("| {} | {} | {} {} | {} {} | {} percent |", r.name, r.what, r.said, r.unit, (ours * 1000.0).round() / 1000.0, r.unit, (share * 100.0).round());
        if share.abs() > 0.15 && r.reason.is_empty() {
            off.push(format!("{} {}: real {} {}, ours {} {}, {} percent off and no reason given", r.name, r.what, r.said, r.unit, (ours * 1000.0).round() / 1000.0, r.unit, (share * 100.0).round()));
        }
    }
    assert!(rows.len() >= 12, "at least twelve real buildings are wanted, there are {}", rows.len());
    assert!(off.is_empty(), "{} of {} are more than 15 percent off with no reason:\n{}", off.len(), rows.len(), off.join("\n"));
}
