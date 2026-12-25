//! Furniture by rules: the kinds a whole home goods store sells, each built
//! from parts whose sizes come from the human body and from the way the thing
//! is made. Nothing here copies one product. A kind is a set of rules, and a
//! seed picks one piece out of the set.
//!
//! Three layers:
//!
//! 1. Measures. Seat heights, table heights, knee room, reach, bed sizes and
//!    the room a person needs round a piece. The sources are written against
//!    the `thing.*` rules in `rules.rs`.
//! 2. Form grammar. A leg family, an arm family, a back family and a plan,
//!    drawn from what the look allows, so that a modern sofa and a Baroque
//!    sofa are two different things and not one thing in two colours.
//! 3. Construction. Frames, rails, slats, panels of a stated thickness,
//!    joints, handles, hinges, drawers, seams, piping, tufting and cushions
//!    that sag. Detail follows size: a small piece gets fewer parts.
//!
//! Every piece is drawn inside the box x in 0..w, y in 0..d, z in 0..h, with
//! its back at y = 0 and its front looking along +y. `Spec` states that box
//! before anything is drawn, so a room can keep the floor for it, and a test
//! checks that the drawing keeps to it.

use crate::decor;
use crate::furnish::{classical, leg, modernish, olden, slab_top, soft, stand, tracery, Feel, Look, Room, Side};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

// ---------------------------------------------------------------- measures

/// A seat one sits upright on, to eat or to work: the lowest and highest the
/// front edge may be. Anchored to popliteal height.
pub const SEAT_LOW: f64 = 0.40;
pub const SEAT_HIGH: f64 = 0.46;
/// A seat one leans back in. Lower, because the knees come forward.
pub const LOUNGE_LOW: f64 = 0.36;
/// A table one eats or writes at.
pub const TABLE_LOW: f64 = 0.70;
pub const TABLE_HIGH: f64 = 0.78;
/// A worktop one stands at.
pub const WORK_LOW: f64 = 0.86;
pub const WORK_HIGH: f64 = 0.95;
/// Clear height and depth under a table, for the knees.
pub const KNEE_HIGH: f64 = 0.58;
pub const KNEE_DEEP: f64 = 0.46;
/// A walkway nobody works in.
pub const PASS: f64 = 0.915;
/// Behind a seated diner: no traffic, and traffic walking past.
pub const DINER_BACK: f64 = 0.81;
pub const DINER_PASS: f64 = 1.12;
/// One place at a table.
pub const SEAT_WIDE: f64 = 0.61;
/// An aisle one person cooks in.
pub const COOK_AISLE: f64 = 1.07;
/// The three legs of the kitchen work triangle together.
pub const TRIANGLE: f64 = 7.9;
/// The highest shelf a standing adult takes things off without a step.
pub const REACH: f64 = 1.95;
/// A shelf may sag this share of its span and no more.
pub const SAG: f64 = 1.0 / 600.0;
/// Degrees above the horizontal that a lamp hides its light opening through.
pub const SHIELD: f64 = 15.0;
/// Mattress widths that the trade keeps, and their one length.
pub const BEDS: [f64; 5] = [0.80, 0.90, 1.40, 1.60, 1.80];
pub const BED_LONG: f64 = 2.00;

// ------------------------------------------------------------ the catalogue

pub const SEAT: u8 = 0;
pub const TABLE: u8 = 1;
pub const BED: u8 = 2;
pub const CASE: u8 = 3;
pub const FITTING: u8 = 4;
pub const LAMP: u8 = 5;
pub const SOFT: u8 = 6;
pub const SMALL: u8 = 7;

pub struct Sort {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub family: u8,
}

macro_rules! sorts {
    ($($id:literal $name:literal $group:literal $f:ident;)*) => {
        pub const SORTS: &[Sort] = &[$(Sort { id: $id, name: $name, group: $group, family: $f }),*];
    };
}

sorts! {
    "sofa" "Sofa" "Seating" SEAT;
    "loveseat" "Two seater" "Seating" SEAT;
    "corner-sofa" "Corner sofa" "Seating" SEAT;
    "u-sofa" "U shaped sofa" "Seating" SEAT;
    "curved-sofa" "Curved sofa" "Seating" SEAT;
    "modular-sofa" "Modular sofa" "Seating" SEAT;
    "sofa-bed" "Sofa bed" "Seating" SEAT;
    "daybed" "Daybed" "Seating" SEAT;
    "chaise" "Chaise longue" "Seating" SEAT;
    "armchair" "Armchair" "Seating" SEAT;
    "wing-chair" "Wing chair" "Seating" SEAT;
    "tub-chair" "Tub chair" "Seating" SEAT;
    "recliner" "Recliner" "Seating" SEAT;
    "egg-chair" "Shell chair" "Seating" SEAT;
    "chair" "Dining chair" "Seating" SEAT;
    "carver" "Carver chair" "Seating" SEAT;
    "office-chair" "Office chair" "Seating" SEAT;
    "rocking-chair" "Rocking chair" "Seating" SEAT;
    "bar-stool" "Bar stool" "Seating" SEAT;
    "stool" "Stool" "Seating" SEAT;
    "bench" "Bench" "Seating" SEAT;
    "storage-bench" "Hall bench with storage" "Seating" SEAT;
    "pouffe" "Pouffe" "Seating" SEAT;
    "child-chair" "Child's chair" "Children" SEAT;
    "high-chair" "High chair" "Children" SEAT;
    "garden-chair" "Garden chair" "Outdoor" SEAT;
    "garden-sofa" "Garden sofa" "Outdoor" SEAT;
    "sun-lounger" "Sun lounger" "Outdoor" SEAT;
    "dining-table" "Dining table" "Tables" TABLE;
    "round-table" "Round dining table" "Tables" TABLE;
    "extending-table" "Extending table" "Tables" TABLE;
    "coffee-table" "Coffee table" "Tables" TABLE;
    "nest-tables" "Nest of tables" "Tables" TABLE;
    "side-table" "Side table" "Tables" TABLE;
    "console-table" "Console table" "Tables" TABLE;
    "bedside-table" "Bedside table" "Tables" TABLE;
    "desk" "Desk" "Office" TABLE;
    "writing-desk" "Writing desk" "Office" TABLE;
    "standing-desk" "Standing desk" "Office" TABLE;
    "dressing-table" "Dressing table" "Tables" TABLE;
    "bar-table" "Bar table" "Tables" TABLE;
    "play-table" "Play table" "Children" TABLE;
    "garden-table" "Garden table" "Outdoor" TABLE;
    "work-table" "Work table" "Office" TABLE;
    "single-bed" "Single bed" "Beds" BED;
    "double-bed" "Double bed" "Beds" BED;
    "king-bed" "Wide bed" "Beds" BED;
    "four-poster" "Four poster bed" "Beds" BED;
    "bunk-bed" "Bunk bed" "Children" BED;
    "loft-bed" "Loft bed" "Children" BED;
    "cot" "Cot" "Children" BED;
    "guest-bed" "Guest bed" "Beds" BED;
    "wardrobe" "Wardrobe" "Storage" CASE;
    "sliding-wardrobe" "Sliding door wardrobe" "Storage" CASE;
    "open-wardrobe" "Open clothes rail" "Storage" CASE;
    "chest-of-drawers" "Chest of drawers" "Storage" CASE;
    "tallboy" "Tallboy" "Storage" CASE;
    "dresser" "Dresser" "Storage" CASE;
    "sideboard" "Sideboard" "Storage" CASE;
    "bookcase" "Bookcase" "Storage" CASE;
    "open-shelves" "Open shelves" "Storage" CASE;
    "ladder-shelf" "Ladder shelf" "Storage" CASE;
    "cube-shelf" "Cube shelving" "Storage" CASE;
    "display-cabinet" "Display cabinet" "Storage" CASE;
    "media-unit" "Media unit" "Storage" CASE;
    "shoe-cabinet" "Shoe cabinet" "Hall" CASE;
    "hall-unit" "Hall unit with hooks" "Hall" CASE;
    "coat-rack" "Coat stand" "Hall" CASE;
    "filing-cabinet" "Filing cabinet" "Office" CASE;
    "toy-store" "Toy storage" "Children" CASE;
    "wine-rack" "Wine rack" "Storage" CASE;
    "trunk" "Trunk" "Storage" CASE;
    "laundry-cupboard" "Laundry cupboard" "Laundry" CASE;
    "bath-cabinet" "Bathroom cabinet" "Bathroom" CASE;
    "kitchen-base" "Kitchen base units" "Kitchen" CASE;
    "kitchen-wall" "Kitchen wall units" "Kitchen" CASE;
    "kitchen-tall" "Kitchen tall unit" "Kitchen" CASE;
    "island" "Kitchen island" "Kitchen" CASE;
    "pantry" "Pantry shelving" "Kitchen" CASE;
    "sink-unit" "Sink and tap" "Kitchen" FITTING;
    "hob" "Hob" "Kitchen" FITTING;
    "oven" "Oven" "Kitchen" FITTING;
    "hood" "Extractor hood" "Kitchen" FITTING;
    "fridge" "Fridge" "Kitchen" FITTING;
    "dishwasher" "Dishwasher" "Kitchen" FITTING;
    "microwave" "Microwave" "Kitchen" FITTING;
    "washing-machine" "Washing machine" "Laundry" FITTING;
    "tumble-dryer" "Tumble dryer" "Laundry" FITTING;
    "basin" "Basin" "Bathroom" FITTING;
    "vanity" "Vanity unit" "Bathroom" FITTING;
    "bath" "Bath" "Bathroom" FITTING;
    "shower" "Shower" "Bathroom" FITTING;
    "toilet" "Toilet" "Bathroom" FITTING;
    "bidet" "Bidet" "Bathroom" FITTING;
    "towel-rail" "Towel rail" "Bathroom" FITTING;
    "radiator" "Radiator" "Heating" FITTING;
    "pendant" "Pendant" "Lamps" LAMP;
    "chandelier" "Chandelier" "Lamps" LAMP;
    "floor-lamp" "Floor lamp" "Lamps" LAMP;
    "arc-lamp" "Arc lamp" "Lamps" LAMP;
    "table-lamp" "Table lamp" "Lamps" LAMP;
    "desk-lamp" "Desk lamp" "Lamps" LAMP;
    "wall-lamp" "Wall lamp" "Lamps" LAMP;
    "spot" "Spot" "Lamps" LAMP;
    "track-light" "Track of spots" "Lamps" LAMP;
    "strip-light" "Strip light" "Lamps" LAMP;
    "paper-lantern" "Paper lantern" "Lamps" LAMP;
    "picture-light" "Picture light" "Lamps" LAMP;
    "rug" "Rug" "Soft" SOFT;
    "curtain" "Curtains" "Soft" SOFT;
    "blind" "Blind" "Soft" SOFT;
    "cushions" "Cushions" "Soft" SOFT;
    "mirror" "Mirror" "Walls" SMALL;
    "picture" "Picture" "Walls" SMALL;
    "clock" "Clock" "Walls" SMALL;
    "television" "Television" "Media" SMALL;
    "plant" "Plant in a pot" "Plants" SMALL;
    "planter" "Planter" "Plants" SMALL;
    "books" "Books" "Small" SMALL;
    "tableware" "Tableware" "Small" SMALL;
    "toys" "Toys" "Children" SMALL;
    "laundry-basket" "Laundry basket" "Laundry" SMALL;
    "drying-rack" "Drying rack" "Laundry" SMALL;
    "ironing-board" "Ironing board" "Laundry" SMALL;
    "parasol" "Parasol" "Outdoor" SMALL;
    "bin" "Bin" "Small" SMALL;
    "fan" "Fan" "Small" SMALL;
    "vase" "Vase" "Small" SMALL;
}

/// The larger of two counts. `math::max` works on lengths, not on counts.
pub fn most(a: usize, b: usize) -> usize {
    if a > b {
        a
    } else {
        b
    }
}

/// The smaller of two counts.
pub fn least(a: usize, b: usize) -> usize {
    if a < b {
        a
    } else {
        b
    }
}

pub fn sort_of(id: &str) -> Option<usize> {
    for i in 0..SORTS.len() {
        if SORTS[i].id == id {
            return Some(i);
        }
    }
    None
}

/// Every kind of a group, in the order of the catalogue.
/// The same, where the caller knows the kind is in the list.
pub fn kind_of(id: &str) -> usize {
    match sort_of(id) {
        Some(i) => i,
        None => 0,
    }
}

pub fn group(name: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for i in 0..SORTS.len() {
        if SORTS[i].group == name {
            out.push(i);
        }
    }
    out
}

// ------------------------------------------------------------------- a spec

/// One piece of furniture, chosen but not yet drawn. The numbers are metres
/// and the families are small numbers whose meaning is written beside each
/// draw.
#[derive(Clone, Copy)]
pub struct Spec {
    pub sort: usize,
    /// The box it fills, before anything is drawn.
    pub w: f64,
    pub d: f64,
    pub h: f64,
    /// Plan: 0 straight, 1 corner left, 2 corner right, 3 U, 4 curved,
    /// 5 round, 6 modular, 7 daybed, 8 sofa bed, 9 recliner.
    pub plan: u8,
    /// Legs: 0 square, 1 turned, 2 cabriole, 3 steel tube, 4 plinth,
    /// 5 trestle, 6 splayed round, 7 hairpin, 8 sledge, 9 castor.
    pub leg: u8,
    /// Arms: 0 none, 1 block, 2 scroll, 3 thin track, 4 flared, 5 show wood,
    /// 6 low sloped, 7 cane panel.
    pub arm: u8,
    /// Backs: 0 loose cushions, 1 tight, 2 channelled, 3 buttoned,
    /// 4 pillow top, 5 slats, 6 shell, 7 ladder, 8 spindles, 9 cane,
    /// 10 splat, 11 cross rails.
    pub back: u8,
    /// Fronts of a case: 0 flat, 1 fielded panel, 2 shaker, 3 glass,
    /// 4 slatted, 5 open, 6 sliding, 7 tambour, 8 grille.
    pub front: u8,
    /// Handles: 0 none, 1 knob, 2 bar, 3 bail on a plate, 4 cup, 5 edge pull,
    /// 6 leather strap, 7 recessed finger pull.
    pub pull: u8,
    /// Heights a body meets.
    pub seat_z: f64,
    pub arm_z: f64,
    pub back_z: f64,
    /// Degrees the back leans from upright.
    pub lean: f64,
    /// How many places, bays, drawers or tiers the piece has.
    pub places: usize,
    pub bays: usize,
    pub tiers: usize,
    /// Thickness of a panel, a shelf or a top.
    pub panel: f64,
    /// Upholstery: how deep the cushions are, how far they sag, whether a
    /// piped seam runs round them, and how many buttons tuft them.
    pub plump: f64,
    pub sag: f64,
    pub pipe: bool,
    pub tuft: usize,
    /// A valance that hides the legs.
    pub skirt: bool,
    pub rich: f64,
    pub tone: i8,
    /// Materials: the body, the second timber or metal, and the cloth.
    pub body: Mat,
    pub trim: Mat,
    pub cloth: Mat,
    pub metal: Mat,
    /// Small choices a family reads its own way.
    pub mark: u8,
}

fn blank(sort: usize, f: &Feel) -> Spec {
    Spec {
        sort,
        w: 1.0,
        d: 0.5,
        h: 0.8,
        plan: 0,
        leg: f.leg,
        arm: 1,
        back: 0,
        front: 0,
        pull: 1,
        seat_z: 0.43,
        arm_z: 0.62,
        back_z: 0.84,
        lean: 10.0,
        places: 1,
        bays: 1,
        tiers: 3,
        panel: 0.018,
        plump: f.plump,
        sag: 0.012,
        pipe: false,
        tuft: 0,
        skirt: false,
        rich: 0.5,
        tone: 0,
        body: f.wood,
        trim: f.dark,
        cloth: f.seat,
        metal: f.metal,
        mark: 0,
    }
}

/// A leg family that the look would own. The grammar never puts a steel
/// hairpin under a Baroque sofa.
fn legs_for(look: Look, rng: &mut Rng) -> u8 {
    let list: [u8; 6] = match look {
        Look::Modern => [0, 6, 3, 0, 4, 6],
        Look::Minimal => [4, 0, 3, 4, 4, 0],
        Look::HighTech => [3, 3, 9, 7, 3, 4],
        Look::Nordic => [6, 6, 0, 6, 8, 6],
        Look::MidCentury => [6, 6, 8, 6, 0, 6],
        Look::Industrial => [7, 8, 3, 7, 0, 7],
        Look::Deco => [4, 4, 1, 4, 0, 4],
        Look::Victorian => [1, 1, 2, 1, 9, 1],
        Look::Baroque => [2, 2, 1, 2, 2, 1],
        Look::Renaissance => [5, 1, 5, 0, 5, 1],
        Look::Gothic => [5, 5, 0, 5, 1, 5],
        Look::Medieval => [5, 5, 0, 5, 5, 0],
        Look::Roman => [1, 2, 1, 5, 1, 2],
        Look::Chinese => [1, 0, 1, 0, 1, 5],
        Look::Japanese => [0, 0, 5, 0, 8, 0],
        Look::Villa => [0, 4, 6, 0, 1, 4],
        Look::Classic => [1, 1, 0, 2, 1, 5],
    };
    list[rng.below(6)]
}

/// An arm family the look would own.
fn arms_for(look: Look, rng: &mut Rng) -> u8 {
    let list: [u8; 6] = match look {
        Look::Modern | Look::Villa => [1, 3, 6, 1, 1, 6],
        Look::Minimal => [3, 3, 0, 6, 3, 3],
        Look::HighTech => [3, 0, 3, 6, 3, 0],
        Look::Nordic => [5, 6, 3, 5, 1, 6],
        Look::MidCentury => [5, 6, 3, 5, 5, 1],
        Look::Industrial => [1, 5, 0, 1, 3, 5],
        Look::Deco => [1, 4, 1, 2, 1, 4],
        Look::Victorian | Look::Baroque => [2, 2, 5, 2, 4, 2],
        Look::Renaissance | Look::Gothic | Look::Medieval => [5, 5, 0, 5, 5, 0],
        Look::Roman => [2, 5, 2, 0, 2, 5],
        Look::Chinese => [5, 5, 7, 5, 0, 5],
        Look::Japanese => [0, 6, 5, 0, 6, 0],
        Look::Classic => [2, 5, 1, 4, 2, 5],
    };
    list[rng.below(6)]
}

/// A back family the look would own, for a soft piece and for a hard one.
fn backs_for(look: Look, soft_: bool, rng: &mut Rng) -> u8 {
    let list: [u8; 6] = match (look, soft_) {
        (Look::Modern, true) | (Look::Villa, true) => [0, 0, 1, 4, 0, 1],
        (Look::Minimal, true) | (Look::HighTech, true) => [1, 1, 2, 1, 1, 2],
        (Look::Nordic, true) | (Look::MidCentury, true) => [1, 0, 2, 1, 0, 1],
        (Look::Industrial, true) => [1, 3, 2, 1, 1, 3],
        (Look::Deco, true) => [2, 3, 2, 1, 2, 3],
        (Look::Victorian, true) | (Look::Baroque, true) => [3, 3, 4, 3, 2, 3],
        (_, true) => [1, 0, 3, 1, 2, 1],
        (Look::Modern, false) | (Look::Minimal, false) | (Look::HighTech, false) => [6, 6, 5, 6, 1, 6],
        (Look::MidCentury, false) => [6, 8, 5, 6, 6, 9],
        (Look::Nordic, false) => [8, 5, 7, 8, 9, 5],
        (Look::Industrial, false) => [5, 1, 11, 5, 6, 11],
        (Look::Gothic, false) | (Look::Medieval, false) => [7, 11, 5, 7, 7, 11],
        (Look::Victorian, false) | (Look::Baroque, false) | (Look::Classic, false) => [10, 10, 7, 3, 10, 11],
        (Look::Chinese, false) => [10, 5, 9, 10, 11, 5],
        (Look::Japanese, false) => [5, 5, 8, 5, 11, 5],
        (_, false) => [10, 5, 7, 11, 10, 5],
    };
    list[rng.below(6)]
}

/// A front family for a cupboard or a chest.
fn fronts_for(look: Look, rng: &mut Rng) -> u8 {
    let list: [u8; 6] = match look {
        Look::Modern | Look::Villa => [0, 2, 0, 6, 0, 3],
        Look::Minimal => [0, 0, 6, 0, 7, 0],
        Look::HighTech => [0, 6, 0, 3, 0, 6],
        Look::Nordic => [2, 0, 2, 4, 2, 5],
        Look::MidCentury => [0, 7, 4, 0, 2, 7],
        Look::Industrial => [4, 8, 0, 4, 5, 8],
        Look::Deco => [0, 3, 1, 0, 3, 1],
        Look::Victorian | Look::Baroque | Look::Classic => [1, 1, 3, 1, 8, 1],
        Look::Renaissance | Look::Gothic | Look::Medieval => [1, 1, 4, 1, 8, 1],
        Look::Roman => [1, 1, 0, 4, 1, 1],
        Look::Chinese => [1, 8, 1, 0, 1, 8],
        Look::Japanese => [0, 6, 4, 0, 6, 0],
    };
    list[rng.below(6)]
}

fn pulls_for(look: Look, rng: &mut Rng) -> u8 {
    let list: [u8; 6] = match look {
        Look::Modern | Look::Villa => [2, 1, 5, 2, 7, 2],
        Look::Minimal => [5, 7, 5, 0, 5, 7],
        Look::HighTech => [2, 5, 2, 7, 2, 5],
        Look::Nordic => [1, 6, 1, 5, 1, 2],
        Look::MidCentury => [5, 1, 2, 5, 6, 1],
        Look::Industrial => [4, 2, 4, 1, 4, 2],
        Look::Deco => [2, 1, 3, 2, 1, 2],
        Look::Victorian | Look::Baroque | Look::Classic | Look::Renaissance => [3, 1, 3, 4, 3, 1],
        Look::Gothic | Look::Medieval => [3, 3, 1, 3, 3, 1],
        Look::Roman | Look::Chinese => [1, 3, 1, 1, 3, 1],
        Look::Japanese => [0, 7, 1, 0, 7, 0],
    };
    list[rng.below(6)]
}

/// Picks one piece of a kind. The same kind, look and seed always give the
/// same piece, and two seeds give two pieces that differ in plan and form and
/// not only in colour.
pub fn pick(sort: usize, look: Look, f: &Feel, rich: f64, rng: &mut Rng) -> Spec {
    let mut s = blank(sort, f);
    s.rich = limit(rich, 0.0, 1.0);
    s.tone = (rng.range(-22.0, 22.0)) as i8;
    s.leg = legs_for(look, rng);
    s.arm = arms_for(look, rng);
    s.front = fronts_for(look, rng);
    s.pull = pulls_for(look, rng);
    s.plump = limit(f.plump + rng.range(-0.12, 0.12), 0.1, 0.98);
    s.panel = lerp(0.015, 0.032, rng.unit()) + if olden(look) { 0.016 } else { 0.0 };
    s.pipe = rng.chance(if classical(look) { 0.7 } else { 0.3 });
    s.sag = lerp(0.004, 0.03, s.plump);
    s.mark = rng.below(8) as u8;
    match SORTS[sort].family {
        SEAT => seat_spec(&mut s, look, f, rng),
        TABLE => table_spec(&mut s, look, f, rng),
        BED => bed_spec(&mut s, look, f, rng),
        CASE => case_spec(&mut s, look, f, rng),
        FITTING => fitting_spec(&mut s, look, f, rng),
        LAMP => lamp_spec(&mut s, look, f, rng),
        SOFT => soft_spec(&mut s, look, f, rng),
        _ => small_spec(&mut s, look, f, rng),
    }
    s.w = max(s.w, 0.06);
    s.d = max(s.d, 0.06);
    s.h = max(s.h, 0.04);
    s
}

/// The whole catalogue under one look, each kind once.
pub fn whole(look: Look, f: &Feel, rich: f64, rng: &mut Rng) -> Vec<Spec> {
    let mut out = Vec::new();
    for i in 0..SORTS.len() {
        out.push(pick(i, look, f, rich, rng));
    }
    out
}

// --------------------------------------------------------- choosing a size

fn id_of(s: &Spec) -> &'static str {
    SORTS[s.sort].id
}

/// Seating. The seat height comes from the body, the depth from how far back
/// one leans, and the plan from the kind.
fn seat_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    let lounge = matches!(id, "sofa" | "loveseat" | "corner-sofa" | "u-sofa" | "curved-sofa" | "modular-sofa" | "sofa-bed" | "daybed" | "chaise" | "armchair" | "wing-chair" | "tub-chair" | "recliner" | "egg-chair" | "garden-sofa" | "sun-lounger" | "pouffe");
    s.back = backs_for(look, lounge, rng);
    // Upright seats sit between the lowest and highest a body takes; a seat
    // one leans back in may drop below that, because the knees come forward.
    s.seat_z = if lounge { rng.range(LOUNGE_LOW, SEAT_HIGH - 0.02) } else { rng.range(SEAT_LOW, SEAT_HIGH) };
    s.lean = if lounge { rng.range(14.0, 26.0) } else { rng.range(4.0, 13.0) };
    s.skirt = classical(look) && s.plump > 0.6 && rng.chance(0.4);
    s.tuft = if s.back == 3 { 6 + rng.below(10) } else { 0 };
    let seat_deep = if lounge { rng.range(0.54, 0.68) } else { rng.range(0.40, 0.47) };
    match id {
        "sofa" | "loveseat" | "modular-sofa" | "sofa-bed" | "garden-sofa" => {
            s.places = if id == "loveseat" { 2 } else { 2 + rng.below(3) };
            if id == "garden-sofa" {
                s.places = 2 + rng.below(2);
            }
            let arm_w = arm_width(s.arm, s.plump);
            s.w = s.places as f64 * rng.range(0.62, 0.80) + 2.0 * arm_w;
            s.d = seat_deep + 0.22 + if s.back == 0 { 0.06 } else { 0.0 };
            s.plan = if id == "modular-sofa" { 6 } else if id == "sofa-bed" { 8 } else { 0 };
            s.arm_z = s.seat_z + rng.range(0.16, 0.26);
            s.back_z = s.seat_z + rng.range(0.34, 0.50);
            s.h = max(s.back_z, s.arm_z);
            s.bays = s.places;
        }
        "corner-sofa" | "u-sofa" | "curved-sofa" => {
            s.places = 4 + rng.below(4);
            let arm_w = arm_width(s.arm, s.plump);
            s.d = seat_deep + 0.22;
            s.w = rng.range(2.2, 3.3) + arm_w;
            s.plan = match id {
                "corner-sofa" => 1 + rng.below(2) as u8,
                "u-sofa" => 3,
                _ => 4,
            };
            // A corner or a U reaches back as far as it reaches along.
            s.arm_z = s.seat_z + rng.range(0.15, 0.24);
            s.back_z = s.seat_z + rng.range(0.32, 0.46);
            s.h = s.back_z;
            if s.plan == 4 {
                s.d = s.w * rng.range(0.38, 0.55);
            } else {
                s.d = rng.range(1.7, 2.6);
            }
            s.bays = s.places;
        }
        "daybed" | "chaise" | "sun-lounger" => {
            s.plan = 7;
            s.w = rng.range(0.70, 0.92);
            s.d = rng.range(1.65, 2.05);
            s.arm_z = s.seat_z + rng.range(0.14, 0.22);
            s.back_z = s.seat_z + rng.range(0.30, 0.46);
            s.h = s.back_z;
            if id == "sun-lounger" {
                s.seat_z = rng.range(0.30, 0.40);
                s.back_z = s.seat_z + 0.44;
                s.h = s.back_z;
                s.arm = 0;
            }
            s.places = 1;
        }
        "armchair" | "wing-chair" | "tub-chair" | "recliner" | "egg-chair" => {
            s.places = 1;
            let arm_w = arm_width(s.arm, s.plump);
            s.w = rng.range(0.66, 0.84) + 2.0 * arm_w;
            s.d = seat_deep + 0.22;
            s.arm_z = s.seat_z + rng.range(0.15, 0.25);
            s.back_z = s.seat_z + match id {
                "wing-chair" => rng.range(0.66, 0.80),
                "egg-chair" => rng.range(0.58, 0.74),
                "tub-chair" => rng.range(0.26, 0.36),
                _ => rng.range(0.36, 0.56),
            };
            s.h = max(s.back_z, s.arm_z);
            s.plan = if id == "recliner" { 9 } else if id == "tub-chair" || id == "egg-chair" { 5 } else { 0 };
            if id == "tub-chair" || id == "egg-chair" {
                s.arm = 6;
            }
            if id == "wing-chair" {
                s.arm = if s.arm == 0 { 1 } else { s.arm };
            }
        }
        "chair" | "carver" | "office-chair" | "rocking-chair" | "child-chair" | "garden-chair" => {
            s.places = 1;
            s.w = rng.range(0.42, 0.52);
            s.d = seat_deep + rng.range(0.02, 0.08);
            s.back_z = s.seat_z + rng.range(0.38, 0.58);
            s.arm_z = s.seat_z + rng.range(0.18, 0.24);
            s.arm = if id == "carver" { if s.arm == 0 { 5 } else { s.arm } } else { 0 };
            s.h = s.back_z;
            if id == "office-chair" {
                // EN 1335-1 gives an office chair a seat that rises and falls.
                s.seat_z = rng.range(0.40, 0.52);
                s.back_z = s.seat_z + rng.range(0.36, 0.56);
                s.h = s.back_z;
                s.leg = 9;
                s.arm = if rng.chance(0.6) { 3 } else { 0 };
                s.arm_z = s.seat_z + 0.21;
                s.w = rng.range(0.60, 0.70);
                s.d = rng.range(0.60, 0.70);
            }
            if id == "rocking-chair" {
                s.leg = 8;
                s.d += 0.22;
            }
            if id == "child-chair" {
                // EN 1729-1 size mark 1: a seat at 0.26 m for a child of
                // about 1 m. The engine keeps to the small end of the range.
                s.seat_z = rng.range(0.26, 0.35);
                s.back_z = s.seat_z + rng.range(0.24, 0.34);
                s.h = s.back_z;
                s.w = rng.range(0.28, 0.34);
                s.d = rng.range(0.28, 0.36);
            }
        }
        "high-chair" => {
            s.seat_z = rng.range(0.50, 0.58);
            s.back_z = s.seat_z + 0.34;
            s.h = s.back_z;
            s.w = rng.range(0.42, 0.50);
            s.d = rng.range(0.46, 0.56);
            s.places = 1;
            s.arm = 3;
            s.arm_z = s.seat_z + 0.2;
        }
        "bar-stool" => {
            // A stool for a worktop sits a knee's length below it.
            s.seat_z = rng.range(0.63, 0.78);
            s.w = rng.range(0.34, 0.44);
            s.d = s.w;
            s.back_z = if rng.chance(0.6) { s.seat_z + rng.range(0.24, 0.40) } else { s.seat_z };
            s.h = s.back_z;
            s.plan = 5;
            s.places = 1;
            s.arm = 0;
        }
        "stool" | "pouffe" => {
            s.seat_z = rng.range(0.38, 0.47);
            s.w = rng.range(0.34, 0.52);
            s.d = s.w * rng.range(0.9, 1.15);
            s.back_z = s.seat_z;
            s.h = s.seat_z;
            s.plan = if id == "pouffe" { 5 } else { 0 };
            s.places = 1;
            s.arm = 0;
            if id == "pouffe" {
                s.leg = 4;
                s.plump = max(s.plump, 0.7);
            }
        }
        "bench" | "storage-bench" => {
            s.places = 2 + rng.below(3);
            s.w = s.places as f64 * rng.range(0.44, 0.58);
            s.d = rng.range(0.34, 0.46);
            s.seat_z = rng.range(0.42, 0.47);
            s.back_z = if rng.chance(0.4) { s.seat_z + rng.range(0.34, 0.5) } else { s.seat_z };
            s.h = s.back_z;
            s.arm = 0;
            if id == "storage-bench" {
                s.back_z = s.seat_z;
                s.h = s.seat_z;
                s.tiers = 2 + rng.below(2);
                s.d = rng.range(0.36, 0.44);
            }
        }
        _ => {}
    }
    let _ = f;
}

fn arm_width(arm: u8, plump: f64) -> f64 {
    match arm {
        0 => 0.02,
        3 => 0.08,
        5 => 0.06,
        6 => 0.11,
        2 | 4 => lerp(0.19, 0.30, plump),
        _ => lerp(0.15, 0.26, plump),
    }
}

/// Tables. The top is at the height the body asks for, and the legs leave
/// knee room.
fn table_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    s.back = 0;
    s.arm = 0;
    s.panel = rng.range(0.022, 0.045) + if olden(look) { 0.02 } else { 0.0 };
    match id {
        "dining-table" | "extending-table" | "work-table" => {
            s.places = 4 + 2 * rng.below(4);
            s.h = rng.range(TABLE_LOW, TABLE_HIGH);
            s.w = max(1.1, (s.places as f64 / 2.0) * rng.range(0.64, 0.78));
            s.d = rng.range(0.85, 1.05);
            s.plan = if rng.chance(0.2) { 1 } else { 0 };
            if id == "extending-table" {
                s.mark = 1;
            }
        }
        "round-table" => {
            s.h = rng.range(TABLE_LOW, TABLE_HIGH);
            s.w = rng.range(0.95, 1.55);
            s.d = s.w;
            s.plan = 5;
            s.places = max(3.0, (PI * s.w / 0.62).floor()) as usize;
            s.leg = if rng.chance(0.55) { 4 } else { s.leg };
        }
        "coffee-table" => {
            // Low enough to reach from a sofa, about the seat height.
            s.h = rng.range(0.34, 0.45);
            s.w = rng.range(0.80, 1.40);
            s.d = s.w * rng.range(0.45, 0.75);
            s.plan = if rng.chance(0.25) { 5 } else { 0 };
            if s.plan == 5 {
                s.d = s.w;
            }
            s.tiers = 1 + rng.below(2);
        }
        "nest-tables" => {
            s.h = rng.range(0.40, 0.52);
            s.w = rng.range(0.46, 0.60);
            s.d = rng.range(0.36, 0.48);
            s.tiers = 2 + rng.below(2);
        }
        "side-table" | "bedside-table" => {
            s.h = rng.range(0.50, 0.62);
            s.w = rng.range(0.36, 0.52);
            s.d = rng.range(0.34, 0.46);
            s.plan = if rng.chance(0.2) { 5 } else { 0 };
            if s.plan == 5 {
                s.d = s.w;
            }
            s.tiers = if id == "bedside-table" { 1 + rng.below(3) } else { rng.below(2) };
        }
        "console-table" => {
            s.h = rng.range(0.76, 0.88);
            s.w = rng.range(0.85, 1.45);
            s.d = rng.range(0.28, 0.40);
            s.tiers = rng.below(2);
        }
        "desk" | "writing-desk" => {
            // A fixed office table stands near 0.74 m, by EN 527-1.
            s.h = rng.range(0.72, 0.76);
            s.w = rng.range(1.15, 1.80);
            s.d = rng.range(0.62, 0.82);
            s.tiers = if id == "desk" { 2 + rng.below(2) } else { rng.below(2) };
            s.plan = if s.rich > 0.6 && s.w > 1.4 && classical(look) { 2 } else { 0 };
        }
        "standing-desk" => {
            s.h = rng.range(1.02, 1.16);
            s.w = rng.range(1.2, 1.7);
            s.d = rng.range(0.66, 0.80);
            s.leg = 3;
            s.mark = 2;
        }
        "dressing-table" => {
            s.h = rng.range(0.72, 0.78);
            s.w = rng.range(0.90, 1.30);
            s.d = rng.range(0.40, 0.52);
            s.tiers = 2 + rng.below(2);
            s.mark = 3;
        }
        "bar-table" => {
            s.h = rng.range(1.00, 1.12);
            s.w = rng.range(0.60, 1.10);
            s.d = rng.range(0.50, 0.80);
            s.leg = 4;
        }
        "play-table" => {
            // EN 1729-1 pairs a 0.26 m seat with a 0.46 m table.
            s.h = rng.range(0.46, 0.58);
            s.w = rng.range(0.70, 1.00);
            s.d = rng.range(0.50, 0.70);
        }
        "garden-table" => {
            s.h = rng.range(0.70, 0.76);
            s.w = rng.range(0.80, 1.80);
            s.d = rng.range(0.70, 0.95);
            s.leg = if rng.chance(0.5) { 3 } else { 5 };
            s.mark = 4;
        }
        _ => {}
    }
    let _ = f;
}

/// Beds. Widths come from the sizes the trade keeps.
fn bed_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    s.back = backs_for(look, true, rng);
    let wide = match id {
        "single-bed" | "guest-bed" | "bunk-bed" | "loft-bed" => BEDS[rng.below(2)],
        "double-bed" => BEDS[2],
        "king-bed" | "four-poster" => BEDS[3 + rng.below(2)],
        _ => 0.60,
    };
    s.places = if wide > 1.2 { 2 } else { 1 };
    s.w = wide + rng.range(0.06, 0.16);
    s.d = BED_LONG + rng.range(0.08, 0.22);
    // The top of the mattress: a bed one sits on the edge of to dress.
    s.seat_z = match id {
        "cot" => rng.range(0.30, 0.52),
        _ => rng.range(0.42, 0.60),
    };
    s.back_z = s.seat_z + rng.range(0.18, 0.72);
    s.h = s.back_z;
    s.tiers = 1;
    match id {
        "four-poster" => {
            s.h = rng.range(2.05, 2.45);
            s.mark = 1;
            s.back_z = s.seat_z + 0.75;
        }
        "bunk-bed" => {
            // EN 747-1 asks for a guard along an upper bunk and head room
            // under it. The engine keeps 0.75 m clear under the upper base.
            s.seat_z = rng.range(0.32, 0.42);
            s.h = s.seat_z + rng.range(1.42, 1.72);
            s.tiers = 2;
            s.mark = 2;
            s.d = BED_LONG + 0.1;
            s.w = BEDS[0] + 0.1;
        }
        "loft-bed" => {
            s.seat_z = rng.range(1.25, 1.55);
            s.h = s.seat_z + rng.range(0.4, 0.6);
            s.mark = 3;
            s.w = BEDS[1] + 0.1;
        }
        "cot" => {
            // EN 716-1 gives a cot an inside 1.20 by 0.60 m.
            s.w = 0.70;
            s.d = 1.30;
            s.h = s.seat_z + rng.range(0.42, 0.56);
            s.mark = 4;
            s.bays = max(6.0, (s.d / 0.07).floor()) as usize;
        }
        "guest-bed" => {
            s.h = s.seat_z + 0.1;
            s.mark = 5;
        }
        _ => {}
    }
    let _ = f;
}

/// Cases: anything with panels, shelves, doors or drawers.
fn case_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    s.panel = rng.range(0.016, 0.028) + if olden(look) { 0.014 } else { 0.0 };
    match id {
        "wardrobe" | "sliding-wardrobe" | "open-wardrobe" => {
            s.w = rng.range(0.90, 2.60);
            s.d = rng.range(0.56, 0.66);
            s.h = rng.range(1.90, 2.40);
            s.bays = max(1.0, ceil(s.w / rng.range(0.50, 0.70))) as usize;
            if id == "sliding-wardrobe" {
                s.front = 6;
                s.bays = most(2, s.bays.min(3));
            }
            if id == "open-wardrobe" {
                s.front = 5;
            }
            s.mark = 1;
        }
        "chest-of-drawers" | "tallboy" | "filing-cabinet" => {
            s.w = if id == "tallboy" { rng.range(0.55, 0.90) } else { rng.range(0.75, 1.35) };
            s.d = rng.range(0.42, 0.54);
            s.h = if id == "tallboy" { rng.range(1.15, 1.60) } else { rng.range(0.78, 1.05) };
            if id == "filing-cabinet" {
                s.w = rng.range(0.42, 0.50);
                s.h = rng.range(0.62, 1.32);
                s.d = rng.range(0.56, 0.62);
                s.body = f.metal;
                s.front = 0;
            }
            // A drawer one lifts clothes out of is about 0.2 m deep.
            s.tiers = max(2.0, ((s.h - 0.12) / rng.range(0.17, 0.26)).floor()) as usize;
            s.mark = 2;
        }
        "dresser" => {
            s.w = rng.range(1.00, 1.80);
            s.d = rng.range(0.44, 0.56);
            s.h = rng.range(1.85, 2.25);
            s.bays = max(2.0, (s.w / 0.56).floor()) as usize;
            s.mark = 3;
        }
        "sideboard" => {
            s.w = rng.range(1.05, 2.10);
            s.d = rng.range(0.40, 0.50);
            s.h = rng.range(0.72, 0.92);
            s.bays = max(2.0, (s.w / rng.range(0.42, 0.56)).floor()) as usize;
            s.mark = 4;
        }
        "bookcase" | "open-shelves" | "display-cabinet" | "pantry" => {
            s.w = rng.range(0.60, 1.90);
            s.d = if id == "pantry" { rng.range(0.34, 0.44) } else { rng.range(0.26, 0.38) };
            s.h = rng.range(0.90, 2.30);
            s.bays = max(1.0, ceil(s.w / rng.range(0.70, 1.00))) as usize;
            // Shelf spacing: a tall book needs 0.32 m, a paperback 0.22 m.
            s.tiers = max(2.0, ((s.h - 0.1) / rng.range(0.24, 0.38)).floor()) as usize;
            s.front = if id == "display-cabinet" { 3 } else { 5 };
            s.mark = 5;
        }
        "ladder-shelf" => {
            s.w = rng.range(0.55, 0.85);
            s.d = rng.range(0.30, 0.42);
            s.h = rng.range(1.40, 1.90);
            s.tiers = 4 + rng.below(2);
            s.front = 5;
            s.mark = 6;
        }
        "cube-shelf" => {
            s.bays = 2 + rng.below(3);
            s.tiers = 2 + rng.below(3);
            let cube = rng.range(0.33, 0.40);
            s.w = s.bays as f64 * cube;
            s.h = s.tiers as f64 * cube;
            s.d = cube;
            s.front = 5;
            s.mark = 7;
        }
        "media-unit" => {
            s.w = rng.range(1.20, 2.40);
            s.d = rng.range(0.38, 0.48);
            s.h = rng.range(0.42, 0.60);
            s.bays = max(2.0, (s.w / 0.5).floor()) as usize;
            s.mark = 4;
        }
        "shoe-cabinet" => {
            s.w = rng.range(0.70, 1.20);
            s.d = rng.range(0.22, 0.32);
            s.h = rng.range(0.85, 1.15);
            s.tiers = 2 + rng.below(3);
            s.front = 4;
            s.mark = 8;
        }
        "hall-unit" => {
            s.w = rng.range(0.80, 1.40);
            s.d = rng.range(0.30, 0.40);
            s.h = rng.range(1.80, 2.05);
            s.front = 5;
            s.mark = 9;
        }
        "coat-rack" => {
            s.w = rng.range(0.40, 0.56);
            s.d = s.w;
            s.h = rng.range(1.65, 1.90);
            s.mark = 10;
        }
        "toy-store" => {
            s.w = rng.range(0.75, 1.20);
            s.d = rng.range(0.28, 0.38);
            // Low enough that a child reaches the top shelf.
            s.h = rng.range(0.70, 1.05);
            s.bays = 2 + rng.below(2);
            s.tiers = 2 + rng.below(2);
            s.front = 5;
            s.mark = 11;
        }
        "wine-rack" => {
            s.w = rng.range(0.50, 1.20);
            s.d = rng.range(0.30, 0.38);
            s.h = rng.range(0.80, 1.80);
            s.bays = max(3.0, (s.w / 0.085).floor()) as usize;
            s.tiers = max(3.0, (s.h / 0.09).floor()) as usize;
            s.mark = 12;
        }
        "trunk" => {
            s.w = rng.range(0.70, 1.20);
            s.d = rng.range(0.40, 0.55);
            s.h = rng.range(0.40, 0.58);
            s.mark = 13;
        }
        "laundry-cupboard" => {
            s.w = rng.range(0.55, 0.95);
            s.d = rng.range(0.55, 0.62);
            s.h = rng.range(1.90, 2.20);
            s.bays = 1 + rng.below(2);
            s.mark = 1;
        }
        "bath-cabinet" => {
            s.w = rng.range(0.45, 0.85);
            s.d = rng.range(0.14, 0.22);
            s.h = rng.range(0.55, 0.80);
            s.front = if rng.chance(0.6) { 9 } else { 0 };
            s.bays = 1 + rng.below(2);
            s.mark = 14;
        }
        "kitchen-base" => {
            s.w = rng.range(1.20, 4.20);
            s.d = 0.60;
            // The worktop a person stands at.
            s.h = rng.range(WORK_LOW, WORK_HIGH);
            s.bays = max(2.0, ceil(s.w / 0.60)) as usize;
            s.mark = 20;
        }
        "kitchen-wall" => {
            s.w = rng.range(0.90, 3.00);
            s.d = 0.35;
            s.h = rng.range(0.56, 0.86);
            s.bays = max(1.0, ceil(s.w / 0.60)) as usize;
            s.mark = 21;
        }
        "kitchen-tall" => {
            s.w = rng.range(0.60, 1.25);
            s.d = 0.62;
            s.h = rng.range(2.00, 2.30);
            s.bays = max(1.0, ceil(s.w / 0.62)) as usize;
            s.mark = 22;
        }
        "island" => {
            s.w = rng.range(1.20, 2.80);
            s.d = rng.range(0.90, 1.20);
            s.h = rng.range(WORK_LOW, WORK_HIGH);
            s.bays = max(2.0, (s.w / 0.6).floor()) as usize;
            s.mark = 23;
        }
        _ => {}
    }
    s.tiers = most(1, s.tiers);
    s.bays = most(1, s.bays);
    let _ = look;
}

/// Fittings: what plumbers and fitters put in.
fn fitting_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    match id {
        "sink-unit" => {
            s.w = rng.range(0.50, 1.00);
            s.d = 0.60;
            s.h = rng.range(WORK_LOW, WORK_HIGH);
            s.bays = 1 + rng.below(2);
            s.mark = rng.below(4) as u8;
        }
        "hob" => {
            s.w = rng.range(0.58, 0.90);
            s.d = 0.52;
            s.h = rng.range(WORK_LOW, WORK_HIGH);
            s.bays = if s.w > 0.75 { 5 } else { 4 };
        }
        "oven" => {
            s.w = 0.60;
            s.d = 0.60;
            s.h = rng.range(0.58, 0.62);
            s.bays = 1 + rng.below(2);
        }
        "hood" => {
            s.w = rng.range(0.60, 0.95);
            s.d = rng.range(0.42, 0.56);
            // NKBA guideline 18 keeps 24 in between a hob and the hood.
            s.h = rng.range(0.30, 0.60);
            s.mark = rng.below(3) as u8;
        }
        "fridge" => {
            s.w = rng.range(0.60, 0.92);
            s.d = rng.range(0.62, 0.72);
            s.h = rng.range(1.40, 2.00);
            s.bays = if s.w > 0.78 { 2 } else { 1 };
        }
        "dishwasher" | "washing-machine" | "tumble-dryer" => {
            s.w = 0.60;
            s.d = 0.60;
            s.h = rng.range(0.82, 0.86);
            s.mark = if id == "dishwasher" { 0 } else { 1 };
        }
        "microwave" => {
            s.w = rng.range(0.45, 0.60);
            s.d = rng.range(0.34, 0.42);
            s.h = rng.range(0.26, 0.34);
        }
        "basin" => {
            s.w = rng.range(0.40, 0.68);
            s.d = rng.range(0.32, 0.50);
            // A basin rim stands where a person bends to it.
            s.h = rng.range(0.80, 0.90);
            s.mark = rng.below(4) as u8;
        }
        "vanity" => {
            s.w = rng.range(0.55, 1.35);
            s.d = rng.range(0.40, 0.56);
            s.h = rng.range(0.80, 0.90);
            s.bays = max(1.0, ceil(s.w / 0.6)) as usize;
            s.tiers = 1 + rng.below(2);
        }
        "bath" => {
            s.w = rng.range(0.70, 0.85);
            s.d = rng.range(1.50, 1.85);
            s.h = rng.range(0.52, 0.62);
            s.mark = rng.below(3) as u8;
        }
        "shower" => {
            s.w = rng.range(0.80, 1.10);
            s.d = rng.range(0.80, 1.20);
            s.h = rng.range(1.95, 2.15);
            s.mark = rng.below(2) as u8;
        }
        "toilet" => {
            s.w = 0.38;
            s.d = rng.range(0.62, 0.72);
            s.h = rng.range(0.74, 0.86);
            s.mark = rng.below(2) as u8;
        }
        "bidet" => {
            s.w = 0.38;
            s.d = rng.range(0.52, 0.60);
            s.h = rng.range(0.38, 0.42);
        }
        "towel-rail" => {
            s.w = rng.range(0.45, 0.70);
            s.d = 0.09;
            s.h = rng.range(0.70, 1.20);
            s.tiers = 4 + rng.below(5);
        }
        "radiator" => {
            s.w = rng.range(0.50, 1.40);
            s.d = 0.11;
            s.h = rng.range(0.40, 0.70);
            s.bays = max(4.0, (s.w / 0.055).floor()) as usize;
        }
        _ => {}
    }
    s.body = if modernish(look) { f.metal } else { Mat::Ceramic };
    s.bays = most(1, s.bays);
    s.tiers = most(1, s.tiers);
}

/// Lamps. Each has a real light opening and a shielding angle, so that the
/// bright part is hidden from a standing eye.
fn lamp_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    s.metal = if s.rich > 0.6 && classical(look) { Mat::Gold } else { f.metal };
    match id {
        "pendant" => {
            s.w = rng.range(0.18, 0.62);
            s.d = s.w;
            s.h = max(rng.range(0.20, 0.70), s.w * 0.8);
            s.mark = rng.below(6) as u8;
            s.bays = 1 + rng.below(3);
        }
        "chandelier" => {
            s.w = rng.range(0.50, 1.20);
            s.d = s.w;
            s.h = rng.range(0.45, 1.10);
            s.bays = 5 + 2 * rng.below(4);
            s.tiers = 1 + rng.below(3);
            s.mark = rng.below(3) as u8;
        }
        "floor-lamp" => {
            s.w = rng.range(0.28, 0.46);
            s.d = s.w;
            // Above a seated eye and below a standing one, so the opening is
            // not looked into.
            s.h = rng.range(1.40, 1.80);
            s.mark = rng.below(5) as u8;
        }
        "arc-lamp" => {
            s.w = rng.range(0.34, 0.46);
            s.d = rng.range(1.30, 2.00);
            s.h = rng.range(1.90, 2.20);
            s.mark = 0;
        }
        "table-lamp" => {
            s.w = rng.range(0.22, 0.42);
            s.d = s.w;
            s.h = rng.range(0.34, 0.66);
            s.mark = rng.below(6) as u8;
        }
        "desk-lamp" => {
            s.w = rng.range(0.14, 0.24);
            s.d = rng.range(0.30, 0.52);
            s.h = rng.range(0.38, 0.58);
            s.mark = rng.below(3) as u8;
        }
        "wall-lamp" => {
            s.w = rng.range(0.14, 0.34);
            s.d = rng.range(0.10, 0.28);
            s.h = rng.range(0.18, 0.46);
            s.mark = rng.below(4) as u8;
        }
        "spot" => {
            s.w = rng.range(0.07, 0.12);
            s.d = s.w;
            s.h = rng.range(0.05, 0.16);
        }
        "track-light" => {
            s.w = rng.range(0.80, 2.20);
            s.d = 0.08;
            s.h = 0.16;
            s.bays = max(2.0, (s.w / 0.35).floor()) as usize;
        }
        "strip-light" => {
            s.w = rng.range(0.40, 2.40);
            s.d = 0.04;
            s.h = 0.03;
        }
        "paper-lantern" => {
            s.w = rng.range(0.28, 0.70);
            s.d = s.w;
            s.h = s.w * rng.range(0.8, 1.4);
            s.bays = max(5.0, (s.h / 0.05).floor()) as usize;
        }
        "picture-light" => {
            s.w = rng.range(0.20, 0.42);
            s.d = 0.14;
            s.h = 0.10;
        }
        _ => {}
    }
    s.bays = most(1, s.bays);
}

fn soft_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    match id {
        "rug" => {
            s.w = rng.range(0.9, 3.4);
            s.d = s.w * rng.range(0.55, 0.95);
            s.h = 0.016;
            s.plan = if rng.chance(0.15) { 5 } else { 0 };
            if s.plan == 5 {
                s.d = s.w;
            }
            s.mark = rng.below(5) as u8;
        }
        "curtain" => {
            s.w = rng.range(0.9, 3.0);
            s.d = 0.16;
            s.h = rng.range(1.8, 3.2);
            s.bays = max(4.0, (s.w / 0.2).floor()) as usize;
            s.mark = rng.below(3) as u8;
        }
        "blind" => {
            s.w = rng.range(0.6, 2.2);
            s.d = 0.07;
            s.h = rng.range(0.6, 2.0);
            s.tiers = max(3.0, (s.h / 0.08).floor()) as usize;
            s.mark = rng.below(3) as u8;
        }
        _ => {
            s.w = rng.range(0.35, 0.56);
            s.d = rng.range(0.14, 0.2);
            s.h = s.w;
            s.places = 1 + rng.below(3);
        }
    }
    let _ = (look, f);
    s.bays = most(1, s.bays);
}

fn small_spec(s: &mut Spec, look: Look, f: &Feel, rng: &mut Rng) {
    let id = id_of(s);
    match id {
        "mirror" => {
            s.w = rng.range(0.35, 1.10);
            s.d = 0.05;
            s.h = s.w * rng.range(0.8, 2.0);
            s.plan = if rng.chance(0.3) { 5 } else { 0 };
            if s.plan == 5 {
                s.h = s.w;
            }
        }
        "picture" => {
            s.w = rng.range(0.25, 1.10);
            s.d = 0.045;
            s.h = s.w * rng.range(0.6, 1.5);
        }
        "clock" => {
            s.w = rng.range(0.22, 0.46);
            s.d = 0.07;
            s.h = s.w;
            s.mark = rng.below(3) as u8;
        }
        "television" => {
            // Screens of 1.0 to 1.7 m across the picture.
            s.w = rng.range(0.95, 1.70);
            s.d = 0.09;
            s.h = s.w * 0.59;
        }
        "plant" => {
            s.h = rng.range(0.35, 2.10);
            s.w = limit(s.h * rng.range(0.4, 0.75), 0.18, 0.95);
            s.d = s.w;
            s.mark = rng.below(5) as u8;
        }
        "planter" => {
            s.w = rng.range(0.4, 1.4);
            s.d = rng.range(0.25, 0.45);
            s.h = rng.range(0.3, 0.7);
        }
        "books" => {
            s.w = rng.range(0.2, 0.9);
            s.d = rng.range(0.14, 0.24);
            s.h = rng.range(0.18, 0.32);
        }
        "tableware" => {
            s.w = rng.range(0.3, 0.7);
            s.d = rng.range(0.2, 0.4);
            s.h = rng.range(0.1, 0.28);
        }
        "toys" => {
            s.w = rng.range(0.4, 1.0);
            s.d = rng.range(0.3, 0.8);
            s.h = rng.range(0.1, 0.4);
        }
        "laundry-basket" => {
            s.w = rng.range(0.34, 0.5);
            s.d = s.w * rng.range(0.7, 1.0);
            s.h = rng.range(0.4, 0.66);
            s.plan = if rng.chance(0.5) { 5 } else { 0 };
        }
        "drying-rack" => {
            s.w = rng.range(0.55, 0.95);
            s.d = rng.range(0.45, 0.70);
            s.h = rng.range(0.9, 1.1);
            s.tiers = 4 + rng.below(4);
        }
        "ironing-board" => {
            s.w = rng.range(0.34, 0.42);
            s.d = rng.range(1.10, 1.40);
            s.h = rng.range(0.80, 0.94);
        }
        "parasol" => {
            s.w = rng.range(1.8, 3.0);
            s.d = s.w;
            s.h = rng.range(2.1, 2.5);
            s.bays = 6 + 2 * rng.below(3);
        }
        "bin" => {
            s.w = rng.range(0.24, 0.42);
            s.d = s.w;
            s.h = rng.range(0.3, 0.72);
            s.plan = 5;
        }
        "fan" => {
            s.w = rng.range(0.3, 0.44);
            s.d = s.w;
            s.h = rng.range(0.5, 1.3);
        }
        "vase" => {
            s.w = rng.range(0.1, 0.34);
            s.d = s.w;
            s.h = rng.range(0.14, 0.6);
            s.mark = rng.below(6) as u8;
        }
        _ => {}
    }
    let _ = (look, f);
    s.bays = most(1, s.bays);
    s.tiers = most(1, s.tiers);
}

// --------------------------------------------------------------- the parts

fn rad(deg: f64) -> f64 {
    deg * PI / 180.0
}

/// How far the top of a leaning back sits behind its foot.
fn lean_off(s: &Spec) -> f64 {
    let a = rad(s.lean);
    (s.back_z - s.seat_z) * sin(a) / max(cos(a), 0.2)
}

/// A thin cord along the seam of a cushion, from corner to corner.
fn piping(m: &mut Model, mat: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, r: f64) {
    let c = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    for i in 0..4 {
        let a = c[i];
        let b = c[(i + 1) % 4];
        m.bar(mat, p3(a.0, a.1, z), p3(b.0, b.1, z), r * 2.0, r * 2.0);
    }
}

/// A cushion: a soft box that sags in the middle, with a piped seam round
/// its upper edge and buttons where the look tufts it.
fn cushion(m: &mut Model, s: &Spec, mat: Mat, a: V3, b: V3, tuft: usize) {
    let r = limit(min(b.x - a.x, min(b.y - a.y, b.z - a.z)) * 0.3, 0.012, 0.09);
    soft(m, mat, a, b, r, -s.sag);
    if s.pipe {
        piping(m, s.trim, a.x + r * 0.6, a.y + r * 0.6, b.x - r * 0.6, b.y - r * 0.6, b.z - r * 0.55, 0.008);
    }
    if tuft > 0 {
        let cols = max(1.0, root(tuft as f64)) as usize;
        let rows = most(1, tuft / most(1, cols));
        for i in 0..cols {
            for j in 0..rows {
                let x = lerp(a.x + r, b.x - r, (i as f64 + 0.5) / cols as f64);
                let y = lerp(a.y + r, b.y - r, (j as f64 + 0.5) / rows as f64);
                m.lathe(s.metal, x, y, &[(0.0, b.z - 0.012), (0.011, b.z - 0.004), (0.009, b.z + 0.002)], 8, 0.0, TAU, 1);
            }
        }
    }
}

/// Feet under a box w by d, of the family the grammar chose.
fn feet(m: &mut Model, s: &Spec, f: &Feel, mat: Mat, w: f64, d: f64, h: f64, t: f64, i: f64) {
    if h < 0.015 {
        return;
    }
    match s.leg {
        8 => {
            // A sledge: a bent runner each side, front to back.
            for x in [i + t * 0.6, w - i - t * 0.6] {
                let n = 8;
                let at = |u: f64| -> V3 {
                    let y = lerp(i * 0.5, d - i * 0.5, u);
                    let lift = if u < 0.14 { smooth(u / 0.14) } else if u > 0.86 { smooth((1.0 - u) / 0.14) } else { 1.0 };
                    p3(x, y, h * lift)
                };
                for k in 0..n {
                    m.bar(s.metal, at(k as f64 / n as f64), at((k + 1) as f64 / n as f64), t * 0.7, t * 0.7);
                }
            }
        }
        9 => {
            // Short feet on castors.
            for (x, y) in [(i + t, i + t), (w - i - t, i + t), (i + t, d - i - t), (w - i - t, d - i - t)] {
                m.lathe(s.metal, x, y, &[(t * 0.3, h * 0.45), (t * 0.3, h)], 8, 0.0, TAU, 2);
                m.lathe(Mat::Rubber, x, y, &[(0.0, h * 0.02), (h * 0.42, h * 0.22), (h * 0.42, h * 0.3), (0.0, h * 0.45)], 10, 0.0, TAU, 1);
            }
        }
        _ => {
            let mut g = *f;
            g.leg = s.leg;
            stand(m, &g, mat, w, d, h, t, i);
        }
    }
}

/// A handle on a front that looks along +y.
fn pull(m: &mut Model, s: &Spec, x: f64, y: f64, z: f64, wide: f64) {
    let mt = s.metal;
    match s.pull {
        0 => {}
        1 => {
            m.lathe(mt, x, y, &[(0.007, z - 0.004), (0.007, z + 0.014)], 8, 0.0, TAU, 2);
            m.lathe(mt, x, y + 0.028, &[(0.0, z - 0.017), (0.017, z - 0.01), (0.017, z + 0.01), (0.0, z + 0.017)], 10, 0.0, TAU, 1);
        }
        2 => {
            let a = min(wide * 0.6, 0.085);
            m.cube(mt, x - a, y + 0.014, z - 0.008, x + a, y + 0.026, z + 0.008);
            for e in [-a + 0.006, a - 0.014] {
                m.cube(mt, x + e, y, z - 0.006, x + e + 0.008, y + 0.016, z + 0.006);
            }
        }
        3 => {
            m.cube(mt, x - 0.038, y, z - 0.03, x + 0.038, y + 0.005, z + 0.03);
            for k in 0..7 {
                let (p, q) = (PI + k as f64 / 7.0 * PI, PI + (k + 1) as f64 / 7.0 * PI);
                m.bar(
                    mt,
                    p3(x + 0.03 * cos(p), y + 0.015, z - 0.014 + 0.03 * sin(p)),
                    p3(x + 0.03 * cos(q), y + 0.015, z - 0.014 + 0.03 * sin(q)),
                    0.006,
                    0.006,
                );
            }
        }
        4 => {
            // A cup pull: a shell one hooks a finger under.
            for k in 0..8 {
                let (p, q) = (k as f64 / 8.0 * PI, (k + 1) as f64 / 8.0 * PI);
                m.bar(
                    mt,
                    p3(x - 0.045 + 0.09 * k as f64 / 8.0, y + 0.004 + 0.012 * sin(p), z - 0.012 - 0.012 * sin(p)),
                    p3(x - 0.045 + 0.09 * (k + 1) as f64 / 8.0, y + 0.004 + 0.012 * sin(q), z - 0.012 - 0.012 * sin(q)),
                    0.012,
                    0.02,
                );
            }
            m.cube(mt, x - 0.05, y, z - 0.014, x + 0.05, y + 0.004, z + 0.012);
        }
        5 => {
            // A lip along the whole top edge of the front.
            m.cube(mt, x - wide * 0.46, y, z + 0.004, x + wide * 0.46, y + 0.017, z + 0.018);
        }
        6 => {
            let old = m.tint;
            m.tint = -18;
            m.cube(Mat::Leather, x - 0.016, y, z - 0.055, x + 0.016, y + 0.004, z + 0.012);
            m.bar(Mat::Leather, p3(x, y + 0.004, z - 0.05), p3(x, y + 0.022, z - 0.028), 0.03, 0.004);
            m.tint = old;
        }
        _ => {
            // A finger pull cut into the front: a shadow line, no metal.
            m.cube(s.trim, x - wide * 0.45, y - 0.012, z + 0.002, x + wide * 0.45, y + 0.002, z + 0.019);
        }
    }
}

/// One door or drawer front, in the x and z plane, its face at y + t.
fn front_panel(m: &mut Model, s: &Spec, mat: Mat, x0: f64, z0: f64, x1: f64, z1: f64, y: f64, t: f64, look: Look) {
    if x1 - x0 < 0.02 || z1 - z0 < 0.02 {
        return;
    }
    let e = limit(min(x1 - x0, z1 - z0) * 0.13, 0.015, 0.07);
    match s.front {
        1 => {
            // A fielded panel: a frame, a raised field and a bead.
            m.cube(mat, x0, y, z0, x1, y + t, z1);
            m.cube(mat, x0 + e, y + t, z0 + e, x1 - e, y + t * 1.5, z1 - e);
            m.cube(mat, x0 + e * 1.7, y + t * 1.5, z0 + e * 1.7, x1 - e * 1.7, y + t * 1.9, z1 - e * 1.7);
            if olden(look) && z1 - z0 > 0.35 {
                tracery(m, mat, x0 + e, x1 - e, y + t * 1.9, z0 + e * 2.0, z1 - e * 1.4, 1, 0.02, if look == Look::Gothic { Top::Pointed } else { Top::Round });
            }
        }
        2 => {
            // A shaker front: a flat field inside a square frame.
            m.cube(mat, x0, y, z0, x1, y + t, z1);
            m.cube(mat, x0 + e, y - 0.004, z0 + e, x1 - e, y + t * 0.55, z1 - e);
        }
        3 => {
            // Glass in a frame, with glazing bars.
            m.cube(mat, x0, y, z0, x1, y + t, z1);
            m.cube(Mat::Glass, x0 + e, y + t * 0.3, z0 + e, x1 - e, y + t * 0.6, z1 - e);
            let bars = max(1.0, ((x1 - x0) / 0.26).floor()) as usize;
            for i in 1..bars {
                let x = lerp(x0 + e, x1 - e, i as f64 / bars as f64);
                m.cube(mat, x - 0.008, y + t * 0.2, z0 + e, x + 0.008, y + t * 0.8, z1 - e);
            }
            let rows = max(1.0, ((z1 - z0) / 0.3).floor()) as usize;
            for i in 1..rows {
                let z = lerp(z0 + e, z1 - e, i as f64 / rows as f64);
                m.cube(mat, x0 + e, y + t * 0.2, z - 0.008, x1 - e, y + t * 0.8, z + 0.008);
            }
        }
        4 => {
            // Slats, with air between them.
            m.cube(mat, x0, y, z0, x0 + e * 0.7, y + t, z1);
            m.cube(mat, x1 - e * 0.7, y, z0, x1, y + t, z1);
            let n = max(2.0, ((z1 - z0) / 0.065).floor()) as usize;
            for i in 0..n {
                let z = lerp(z0 + 0.012, z1 - 0.012, i as f64 / most(1, n - 1) as f64);
                m.bar(mat, p3(x0 + e * 0.5, y + t * 0.5, z + 0.012), p3(x1 - e * 0.5, y + t * 0.5, z - 0.004), (z1 - z0) / n as f64 * 0.7, t);
            }
        }
        5 => {}
        6 => {
            // A sliding leaf, standing a little proud of its neighbour.
            m.cube(mat, x0, y, z0, x1, y + t, z1);
            m.cube(s.trim, x0, y + t, z0, x1, y + t + 0.004, z1);
        }
        7 => {
            // A tambour of thin staves.
            let n = max(4.0, ((z1 - z0) / 0.022).floor()) as usize;
            for i in 0..n {
                let (a, b) = (lerp(z0, z1, i as f64 / n as f64), lerp(z0, z1, (i + 1) as f64 / n as f64));
                m.cube(mat, x0, y, a + 0.002, x1, y + t * (if i % 2 == 0 { 1.0 } else { 0.8 }), b - 0.002);
            }
        }
        8 => {
            // A grille of crossed bars over cloth.
            m.cube(mat, x0, y, z0, x1, y + t * 0.6, z1);
            m.cube(s.cloth, x0 + e, y + t * 0.6, z0 + e, x1 - e, y + t * 0.7, z1 - e);
            let n = max(2.0, ((x1 - x0) / 0.07).floor()) as usize;
            for i in 0..n + 1 {
                let x = lerp(x0 + e, x1 - e, i as f64 / n as f64);
                m.bar(s.metal, p3(x, y + t * 0.75, z0 + e), p3(x + (z1 - z0 - 2.0 * e) * 0.5, y + t * 0.75, z1 - e), 0.006, 0.006);
                m.bar(s.metal, p3(x, y + t * 0.75, z1 - e), p3(x + (z1 - z0 - 2.0 * e) * 0.5, y + t * 0.75, z0 + e), 0.006, 0.006);
            }
        }
        _ => {
            m.cube(mat, x0, y, z0, x1, y + t, z1);
        }
    }
}

/// Slats across a bed frame, as a mattress rests on.
fn slats(m: &mut Model, mat: Mat, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, t: f64) {
    let n = max(6.0, ((y1 - y0) / 0.09).floor()) as usize;
    for i in 0..n {
        let y = lerp(y0, y1 - 0.06, i as f64 / most(1, n - 1) as f64);
        m.cube(mat, x0, y, z - t, x1, y + 0.058, z);
    }
}

/// A shelf, and whether it would sag more than it may. The board is thick
/// enough for its span, which is the rule that sets the thickness.
fn shelf(m: &mut Model, mat: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, t: f64) -> f64 {
    m.cube(mat, x0, y0, z, x1, y1, z + t);
    // Sag of a board carrying books, as a share of its span. A uniform load
    // on a simply supported board: 5qL^4 / (384 EI), worked with the stiffer
    // and the weaker timbers of the trade run together. The ratio is what
    // matters, so the engine keeps the constant and measures the shape.
    let span = max(x1 - x0, 1e-6);
    let depth = max(y1 - y0, 0.1);
    let load = 220.0 * depth;
    let e = 8.0e9;
    let i = depth * t * t * t / 12.0;
    5.0 * load * span * span * span * span / (384.0 * e * max(i, 1e-12)) / span
}

// ------------------------------------------------------------- soft seats

/// One straight run of a soft seat, inside 0..w by 0..d, back at y = 0.
/// `head` and `tail` say whether the run carries an arm at each end.
fn lounge_run(m: &mut Model, s: &Spec, f: &Feel, look: Look, w: f64, d: f64, head: bool, tail: bool, back: bool, places: usize) {
    if w < 0.3 || d < 0.3 {
        return;
    }
    let aw = arm_width(s.arm, s.plump);
    let foot = match s.leg {
        4 => 0.05,
        9 => 0.07,
        _ => limit(s.seat_z * 0.32, 0.08, 0.22),
    };
    let bt = if back { limit(lerp(0.10, 0.21, s.plump), 0.08, d * 0.35) } else { 0.0 };
    let off = lean_off(s);
    let mat = s.cloth;
    let deck = s.seat_z - lerp(0.09, 0.16, s.plump);
    // The frame: a rail round the outside and the feet under it.
    m.cube(s.trim, 0.0, 0.0, foot, w, d, max(foot + 0.02, deck));
    feet(m, s, f, s.body, w, d, foot, lerp(0.05, 0.08, s.plump), 0.03);
    if s.skirt {
        // A valance to the floor instead of showing the legs.
        for (a, b, c, e) in [(0.0, 0.0, w, 0.02), (0.0, d - 0.02, w, d), (0.0, 0.0, 0.02, d), (w - 0.02, 0.0, w, d)] {
            let n = max(3.0, (max(c - a, e - b) / 0.12).floor()) as usize;
            for i in 0..n {
                let (u0, u1) = (lerp(a, c, i as f64 / n as f64), lerp(a, c, (i + 1) as f64 / n as f64));
                let (v0, v1) = (lerp(b, e, i as f64 / n as f64), lerp(b, e, (i + 1) as f64 / n as f64));
                let bow = 0.012 * sin(i as f64 * 2.0);
                m.cube(mat, min(u0, u1) - bow, min(v0, v1) - bow, 0.01, max(u1, u0 + 0.02) + bow, max(v1, v0 + 0.02) + bow, foot + 0.03);
            }
        }
    }
    // The deck the cushions lie on, webbing or springs under a loose cover.
    soft(m, mat, p3(0.01, bt * 0.5, deck - 0.05), p3(w - 0.01, d, deck), 0.03, 0.0);
    // The back.
    if back && s.back_z > s.seat_z + 0.1 {
        let x0 = if head { aw * 0.4 } else { 0.0 };
        let x1 = w - if tail { aw * 0.4 } else { 0.0 };
        match s.back {
            1 | 2 | 3 => {
                // A tight back, upholstered over the frame.
                let rows = 7;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for j in 0..rows {
                    let t = j as f64 / (rows - 1) as f64;
                    let z = lerp(deck - 0.02, s.back_z, t);
                    let y = lerp(bt + off, bt, smooth(t));
                    let mut row = Vec::new();
                    let cols = if s.back == 2 { max(4.0, (x1 - x0) / 0.12) as usize } else { 6 };
                    for i in 0..cols + 1 {
                        let u = i as f64 / cols as f64;
                        let x = lerp(x0, x1, u);
                        // A channelled back is fluted along its width.
                        let flute = if s.back == 2 { 0.016 * sin(u * cols as f64 * TAU + PI * 0.5) } else { 0.0 };
                        let belly = 0.02 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)) * s.plump;
                        row.push(p3(x, y + flute + belly, z));
                    }
                    g.push(row);
                }
                m.grid(mat, &g, false, if s.back == 2 { 2 } else { 1 });
                m.cube(mat, x0, 0.0, foot, x1, bt, s.back_z);
                if s.back == 3 {
                    let cols = max(2.0, (x1 - x0) / 0.3) as usize;
                    let rows_ = max(2.0, (s.back_z - s.seat_z) / 0.26) as usize;
                    for i in 0..cols {
                        for j in 0..rows_ {
                            let x = lerp(x0, x1, (i as f64 + 0.5) / cols as f64);
                            let z = lerp(s.seat_z + 0.08, s.back_z - 0.07, (j as f64 + 0.5) / rows_ as f64);
                            let y = lerp(bt + off, bt, smooth((z - deck) / max(s.back_z - deck, 0.01))) - 0.012;
                            m.lathe(s.metal, x, y, &[(0.0, z - 0.013), (0.012, z - 0.005), (0.01, z + 0.003)], 8, 0.0, TAU, 1);
                        }
                    }
                }
            }
            5 => {
                // Show wood: a frame with slats and a thin pad.
                for x in [x0, x1 - 0.05] {
                    m.bar(s.body, p3(x + 0.025, bt + off, deck), p3(x + 0.025, bt * 0.6, s.back_z), 0.05, bt * 0.9);
                }
                let n = max(3.0, ((s.back_z - s.seat_z) / 0.09).floor()) as usize;
                for i in 0..n {
                    let z = lerp(s.seat_z + 0.06, s.back_z - 0.03, i as f64 / most(1, n - 1) as f64);
                    let y = lerp(bt + off, bt, smooth((z - deck) / max(s.back_z - deck, 0.01)));
                    m.cube(s.body, x0, y * 0.5, z, x1, y, z + 0.055);
                }
                cushion(m, s, mat, p3(x0 + 0.04, bt * 0.6, s.seat_z + 0.02), p3(x1 - 0.04, bt + off * 0.7, s.back_z - 0.04), 0);
            }
            _ => {
                // Loose cushions, one to a place.
                m.cube(s.trim, x0, 0.0, foot, x1, bt, s.back_z - 0.04);
                let n = most(1, places);
                for i in 0..n {
                    let (a, b) = (lerp(x0, x1, i as f64 / n as f64), lerp(x0, x1, (i + 1) as f64 / n as f64));
                    cushion(
                        m,
                        s,
                        mat,
                        p3(a + 0.012, bt * 0.7, deck - 0.02),
                        p3(b - 0.012, bt + off + lerp(0.1, 0.19, s.plump), s.back_z - 0.01),
                        0,
                    );
                    if s.back == 4 {
                        // A second cushion lolling over the first.
                        cushion(m, s, s.trim, p3(a + 0.05, bt * 0.8, s.back_z - lerp(0.26, 0.4, s.plump)), p3(b - 0.05, bt + off + 0.21, s.back_z + 0.02), 0);
                    }
                }
            }
        }
    }
    // The arms.
    for (x, there) in [(0.0, head), (w - aw, tail)] {
        if !there || aw < 0.05 {
            continue;
        }
        let top = s.arm_z;
        match s.arm {
            2 => {
                // A scroll: the roll is a quarter turn of upholstery.
                soft(m, mat, p3(x, bt * 0.5, foot), p3(x + aw, d, top - aw * 0.45), 0.05, 0.0);
                let r = aw * 0.45;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for k in 0..8 {
                    let a = PI - k as f64 / 7.0 * PI * 0.85;
                    let mut row = Vec::new();
                    for j in 0..6 {
                        let v = lerp(bt * 0.5, d, j as f64 / 5.0);
                        row.push(p3(x + aw / 2.0 + r * cos(a), v, top - aw * 0.45 + r * sin(a) + r * 0.1));
                    }
                    g.push(row);
                }
                m.grid(mat, &g, false, 1);
                if s.pipe {
                    m.bar(s.trim, p3(x + aw * 0.5, bt * 0.5, top + r * 0.1), p3(x + aw * 0.5, d, top + r * 0.1), 0.014, 0.014);
                }
            }
            3 => {
                // A thin track arm, square and upright.
                soft(m, mat, p3(x, bt * 0.4, foot), p3(x + aw, d, top), 0.022, 0.0);
            }
            4 => {
                // Flared: wider at the top than at the deck.
                let mut g: Vec<Vec<V3>> = Vec::new();
                for k in 0..5 {
                    let t = k as f64 / 4.0;
                    let flare = aw * 0.42 * t;
                    let mut row = Vec::new();
                    for j in 0..6 {
                        let v = lerp(bt * 0.4, d, j as f64 / 5.0);
                        row.push(p3(x + if x < w * 0.5 { -flare } else { aw + flare }, v, lerp(foot, top, t)));
                    }
                    g.push(row);
                }
                let _ = &g;
                soft(m, mat, p3(x, bt * 0.4, foot), p3(x + aw, d, top), 0.05, 0.0);
                soft(m, mat, p3(max(0.0, x - aw * 0.1), bt * 0.4, top - 0.1), p3(min(w, x + aw * 1.1), d, top), 0.05, 0.0);
            }
            5 => {
                // Show wood: a rail on two uprights, with a thin pad.
                m.bar(s.body, p3(x + aw * 0.5, bt * 0.5, top - 0.02), p3(x + aw * 0.5, d - 0.02, top - 0.02), aw * 0.8, 0.04);
                for y in [bt + 0.04, d - 0.06] {
                    m.lathe(s.body, x + aw * 0.5, y, &[(0.018, deck - 0.02), (0.024, deck + 0.08), (0.016, top - 0.03)], 8, 0.0, TAU, 1);
                }
                cushion(m, s, mat, p3(x + aw * 0.1, bt + 0.02, top - 0.02), p3(x + aw * 0.9, d - 0.04, top + 0.035), 0);
            }
            6 => {
                // A low arm that slopes down to the front.
                let n = 6;
                for k in 0..n {
                    let (t0, t1) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
                    let z0 = lerp(top, deck + 0.05, smooth(t0));
                    let z1 = lerp(top, deck + 0.05, smooth(t1));
                    m.cube(mat, x, lerp(bt * 0.4, d, t0), foot, x + aw, lerp(bt * 0.4, d, t1) + 0.01, max(z0, z1));
                }
            }
            7 => {
                // A cane panel between two posts.
                for y in [bt + 0.03, d - 0.05] {
                    m.cube(s.body, x, y, foot, x + aw, y + 0.02, top);
                }
                m.cube(s.body, x, bt + 0.03, top - 0.03, x + aw, d - 0.03, top);
                let n = max(3.0, ((d - bt) / 0.05).floor()) as usize;
                for i in 0..n {
                    let y = lerp(bt + 0.05, d - 0.07, i as f64 / most(1, n - 1) as f64);
                    m.bar(Mat::Crop, p3(x + aw * 0.5, y, deck), p3(x + aw * 0.5, y, top - 0.03), 0.006, 0.006);
                }
            }
            0 => {}
            _ => {
                soft(m, mat, p3(x, bt * 0.4, foot), p3(x + aw, d, top), lerp(0.03, 0.08, s.plump), 0.0);
            }
        }
    }
    // The seat cushions, one to a place, sagging where they are sat on.
    let (a0, a1) = (if head { aw } else { 0.0 }, w - if tail { aw } else { 0.0 });
    let n = most(1, places);
    let front = d;
    for i in 0..n {
        let (a, b) = (lerp(a0, a1, i as f64 / n as f64), lerp(a0, a1, (i + 1) as f64 / n as f64));
        cushion(m, s, mat, p3(a + 0.008, bt + off * 0.6, deck - 0.04), p3(b - 0.008, front, s.seat_z), most(0, s.tuft / 4));
    }
    // Scatter cushions, where there is a back to lean them on.
    if back && s.back_z > s.seat_z + 0.2 {
        let k = if w > 1.7 { 2 } else { 1 };
        for i in 0..k {
            let x = lerp(a0 + 0.08, a1 - 0.5, if k == 1 { 0.0 } else { i as f64 });
            cushion(
                m,
                s,
                if i % 2 == 0 { Mat::Linen } else { f.cloth },
                p3(x, bt + off + 0.07, s.seat_z + 0.01),
                p3(x + 0.42, bt + off + 0.24, s.seat_z + 0.42),
                0,
            );
        }
    }
    let _ = look;
}

/// A soft seat of any plan: straight, corner, U, curved, daybed or modular.
fn draw_lounge(m: &mut Model, s: &Spec, f: &Feel, look: Look) {
    let aw = arm_width(s.arm, s.plump);
    let deep = limit(lerp(0.80, 0.98, s.plump), 0.72, 1.05);
    match s.plan {
        1 | 2 => {
            // An L. The corner is at one end of the back run.
            let rd = min(deep, s.d - 0.4);
            let run = max(1.0, s.d - rd);
            if s.plan == 2 {
                lounge_run(m, s, f, look, s.w, rd, true, false, true, most(1, s.places / 2));
                let g = m.seat(s.w, 0.0, 0.0, 1);
                lounge_run(m, s, f, look, run + rd, rd, false, true, true, most(1, s.places - s.places / 2));
                m.frame = g;
            } else {
                lounge_run(m, s, f, look, s.w, rd, false, true, true, most(1, s.places / 2));
                let g = m.seat(0.0, s.d, 0.0, 3);
                lounge_run(m, s, f, look, run + rd, rd, true, false, true, most(1, s.places - s.places / 2));
                m.frame = g;
            }
        }
        3 => {
            // A U: a back run and two returns.
            let rd = min(deep, s.d * 0.45);
            let run = max(0.8, s.d - rd);
            lounge_run(m, s, f, look, s.w, rd, false, false, true, most(1, s.places / 2));
            let g = m.seat(s.w, 0.0, 0.0, 1);
            lounge_run(m, s, f, look, run + rd, rd, false, true, true, most(1, s.places / 4));
            m.frame = g;
            let g = m.seat(0.0, s.d, 0.0, 3);
            lounge_run(m, s, f, look, run + rd, rd, false, true, true, most(1, s.places / 4));
            m.frame = g;
        }
        4 => {
            // A curved sofa. The back is an arc whose centre lies in front of
            // the piece, so the seats face one another a little.
            let deep = limit(deep, 0.7, max(0.75, s.d - 0.12));
            let de = max(0.12, s.d - deep);
            let rr_back = (s.w * s.w / 4.0 + de * de) / (2.0 * de);
            let flat = root(max(rr_back * rr_back - s.w * s.w / 4.0, 1e-6));
            let half = angle(s.w / 2.0, flat);
            let (cx, cy) = (s.w / 2.0, rr_back);
            let deck = s.seat_z - lerp(0.09, 0.16, s.plump);
            let foot = limit(s.seat_z * 0.3, 0.08, 0.2);
            let bt = lerp(0.12, 0.2, s.plump);
            let n = max(10.0, half * 2.0 / 0.12) as usize;
            let point = |t: f64, rad_: f64, z: f64| -> V3 {
                let a = -PI * 0.5 - half + 2.0 * half * t;
                p3(cx + rad_ * cos(a), cy + rad_ * sin(a), z)
            };
            // The plinth, the deck, and the back, each a swept band.
            for (r0, r1, z0, z1, mat) in [
                (rr_back - deep, rr_back, foot, deck, s.trim),
                (rr_back - deep, rr_back, deck, s.seat_z - 0.04, s.cloth),
                (rr_back - bt, rr_back, deck, s.back_z, s.cloth),
            ] {
                let mut g: Vec<Vec<V3>> = Vec::new();
                for k in 0..4 {
                    let (rad_, zz) = match k {
                        0 => (r0, z0),
                        1 => (r0, z1),
                        2 => (r1, z1),
                        _ => (r1, z0),
                    };
                    let mut row = Vec::new();
                    for i in 0..n + 1 {
                        row.push(point(i as f64 / n as f64, rad_, zz));
                    }
                    g.push(row);
                }
                m.grid(mat, &g, false, 0);
            }
            // Cushions along the arc, on the deck and against the back.
            let places = most(2, s.places);
            for i in 0..places {
                let t = (i as f64 + 0.5) / places as f64;
                let c = point(t, rr_back - deep * 0.5, deck);
                let wide = 2.0 * half * rr_back / places as f64 * 0.44;
                cushion(m, s, s.cloth, p3(c.x - wide, c.y - deep * 0.4, deck - 0.03), p3(c.x + wide, c.y + deep * 0.4, s.seat_z), 0);
                let b = point(t, rr_back - bt - 0.09, deck);
                cushion(m, s, s.cloth, p3(b.x - wide, b.y - 0.1, s.seat_z - 0.02), p3(b.x + wide, b.y + 0.14, s.back_z - 0.02), 0);
            }
            for t in [0.07, 0.5, 0.93] {
                let c = point(t, rr_back - deep * 0.5, 0.0);
                m.lathe(s.body, c.x, c.y, &[(0.032, 0.0), (0.038, foot)], 8, 0.0, TAU, 2);
            }
        }
        7 => {
            // A daybed: a back along one long side and an arm at the head.
            let back = s.back_z > s.seat_z + 0.12;
            let g = m.seat(0.0, 0.0, 0.0, 1);
            lounge_run(m, s, f, look, s.d, s.w, true, false, back, most(2, s.places + 1));
            m.frame = g;
        }
        8 => {
            // A sofa bed: a straight sofa whose seat lifts, shown closed with
            // the mattress fold visible at the front rail.
            lounge_run(m, s, f, look, s.w, s.d, true, true, true, s.places);
            m.cube(s.trim, aw * 0.6, s.d - 0.05, s.seat_z - 0.14, s.w - aw * 0.6, s.d, s.seat_z - 0.05);
            for x in [aw + 0.1, s.w - aw - 0.16] {
                pull(m, s, x + 0.03, s.d, s.seat_z - 0.095, 0.12);
            }
        }
        9 => {
            // A recliner: a chair whose footrest folds out of the front.
            lounge_run(m, s, f, look, s.w, s.d * 0.86, true, true, true, 1);
            let fr = m.seat(0.0, s.d * 0.86, 0.0, 0);
            m.cube(s.trim, aw * 0.5, 0.0, s.seat_z - 0.2, s.w - aw * 0.5, s.d * 0.14, s.seat_z - 0.1);
            cushion(m, s, s.cloth, p3(aw * 0.5, 0.0, s.seat_z - 0.1), p3(s.w - aw * 0.5, s.d * 0.14, s.seat_z - 0.02), 0);
            m.frame = fr;
        }
        _ => {
            lounge_run(m, s, f, look, s.w, s.d, s.arm != 0, s.arm != 0, s.back_z > s.seat_z + 0.1, s.places);
            if s.plan == 6 {
                // A modular sofa shows the gap between its parts.
                let n = most(2, s.places);
                for i in 1..n {
                    let x = s.w * i as f64 / n as f64;
                    m.cube(s.trim, x - 0.006, 0.0, s.seat_z - 0.16, x + 0.006, s.d, s.seat_z + 0.02);
                }
            }
        }
    }
}

/// A round soft seat: a tub chair, a pouffe or a stool on a round base.
fn draw_round_seat(m: &mut Model, s: &Spec, f: &Feel, look: Look) {
    let r = min(s.w, s.d) / 2.0;
    let (cx, cy) = (s.w / 2.0, s.d / 2.0);
    let foot = match s.leg {
        4 => 0.04,
        _ => limit(s.seat_z * 0.34, 0.07, 0.3),
    };
    let deck = s.seat_z - 0.07;
    if s.leg == 4 {
        m.lathe(s.trim, cx, cy, &[(r * 0.8, 0.0), (r * 0.86, foot)], 18, 0.0, TAU, 2);
    } else if s.leg == 9 {
        // A five star base, as an office chair stands on.
        for k in 0..5 {
            let a = k as f64 / 5.0 * TAU;
            m.bar(s.metal, p3(cx, cy, 0.05), p3(cx + r * 1.05 * cos(a), cy + r * 1.05 * sin(a), 0.035), 0.05, 0.03);
            m.lathe(Mat::Rubber, cx + r * 1.05 * cos(a), cy + r * 1.05 * sin(a), &[(0.0, 0.0), (0.028, 0.012), (0.028, 0.03), (0.0, 0.042)], 10, 0.0, TAU, 1);
        }
        m.lathe(s.metal, cx, cy, &[(0.055, 0.04), (0.055, deck * 0.7), (0.035, deck * 0.72), (0.035, deck)], 12, 0.0, TAU, 2);
    } else {
        let mut g = *f;
        g.leg = s.leg;
        let n = if s.leg == 6 || s.leg == 1 { 4 } else { 3 };
        for k in 0..n {
            let a = k as f64 / n as f64 * TAU + 0.4;
            leg(m, &g, s.body, cx + r * 0.74 * cos(a), cy + r * 0.74 * sin(a), foot + deck - foot, 0.045, cos(a), sin(a));
        }
        if s.leg == 3 || s.leg == 7 {
            m.lathe(s.metal, cx, cy, &[(r * 0.6, deck * 0.28), (r * 0.62, deck * 0.3)], 14, 0.0, TAU, 2);
        }
    }
    // The pad, and a back that wraps round where the kind asks for one.
    m.lathe(s.trim, cx, cy, &[(r * 0.94, deck - 0.03), (r * 0.98, deck)], 20, 0.0, TAU, 2);
    let rows = 6;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..rows {
        let t = j as f64 / (rows - 1) as f64;
        let mut row = Vec::new();
        for i in 0..21 {
            let a = i as f64 / 20.0 * TAU;
            let dip = -s.sag * 1.6 * (1.0 - t);
            let rr = r * lerp(0.99, 0.86, t);
            row.push(p3(cx + rr * cos(a), cy + rr * sin(a), deck + (s.seat_z - deck) * smooth(t) + dip));
        }
        g.push(row);
    }
    m.grid(s.cloth, &g, true, 1);
    if s.pipe {
        let mut row: Vec<Vec<V3>> = Vec::new();
        for k in 0..2 {
            let mut r2 = Vec::new();
            for i in 0..21 {
                let a = i as f64 / 20.0 * TAU;
                r2.push(p3(cx + r * 0.985 * cos(a), cy + r * 0.985 * sin(a), deck + 0.004 + k as f64 * 0.012));
            }
            row.push(r2);
        }
        m.grid(s.trim, &row, true, 1);
    }
    if s.back_z > s.seat_z + 0.1 {
        // A back that curves round from one arm to the other.
        let span = if s.arm == 0 { PI * 0.7 } else { PI * 1.15 };
        let n = 16;
        let mut g: Vec<Vec<V3>> = Vec::new();
        for k in 0..5 {
            let t = k as f64 / 4.0;
            let z = lerp(s.seat_z - 0.04, s.back_z, t);
            let rr = r * lerp(0.99, 1.0, t) + 0.03 * t;
            let mut row = Vec::new();
            for i in 0..n + 1 {
                let a = PI * 1.5 - span * 0.5 + span * i as f64 / n as f64;
                row.push(p3(cx + rr * cos(a), cy + rr * sin(a), z));
            }
            g.push(row);
        }
        m.grid(s.cloth, &g, false, 1);
        let mut inner: Vec<Vec<V3>> = Vec::new();
        for k in 0..5 {
            let t = k as f64 / 4.0;
            let z = lerp(s.seat_z - 0.02, s.back_z - 0.01, t);
            let rr = r * 0.84 - 0.02 * t;
            let mut row = Vec::new();
            for i in 0..n + 1 {
                let a = PI * 1.5 - span * 0.5 + span * i as f64 / n as f64;
                row.push(p3(cx + rr * cos(a), cy + rr * sin(a), z));
            }
            inner.push(row);
        }
        m.grid(s.cloth, &inner, false, 1);
    }
    let _ = look;
}

/// A chair, a bench or a stool built of timber: rails, legs, stiles and a
/// back of the family the grammar chose.
fn draw_hard(m: &mut Model, s: &Spec, f: &Feel, look: Look) {
    let (w, d) = (s.w, s.d);
    let seat = s.seat_z;
    let rail = limit(seat * 0.1, 0.03, 0.06);
    let t = limit(min(w, d) * 0.09, 0.03, 0.055);
    let wood = s.body;
    let off = lean_off(s);
    let bt = limit(d * 0.12, 0.03, 0.08);
    // Seat rails and legs.
    if s.back == 6 {
        // A moulded shell on a light base: no rails to show.
        let mut pan: Vec<Vec<V3>> = Vec::new();
        for j in 0..7 {
            let v = lerp(bt, d, j as f64 / 6.0);
            let tv = j as f64 / 6.0;
            let mut row = Vec::new();
            for i in 0..9 {
                let u = i as f64 / 8.0;
                let dip = 0.028 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)) + 0.018 * (1.0 - (2.0 * tv - 1.0) * (2.0 * tv - 1.0));
                row.push(p3(lerp(0.02, w - 0.02, u), v, seat - dip));
            }
            pan.push(row);
        }
        m.grid(s.cloth, &pan, false, 1);
        let mut back: Vec<Vec<V3>> = Vec::new();
        for j in 0..7 {
            let tv = j as f64 / 6.0;
            let z = seat + (s.back_z - seat) * smooth(tv);
            let y = bt + off * (1.0 - smooth(tv));
            let mut row = Vec::new();
            for i in 0..9 {
                let u = i as f64 / 8.0;
                let cup = 0.04 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)) * smooth(tv);
                let narrow = 1.0 - 0.14 * tv;
                row.push(p3(w / 2.0 + (u - 0.5) * (w - 0.04) * narrow, y + cup, z));
            }
            back.push(row);
        }
        m.grid(s.cloth, &back, false, 1);
        feet(m, s, f, s.metal, w, d, seat - 0.03, t * 0.8, 0.05);
        return;
    }
    m.cube(wood, t * 0.5, bt, seat - rail, w - t * 0.5, d - t * 0.4, seat - rail * 0.25);
    feet(m, s, f, wood, w, d, seat - rail, t, 0.02);
    // Stretchers low down, where the look builds them.
    if s.mark % 3 == 0 && s.leg != 4 && s.leg != 8 && s.leg != 9 {
        let z = seat * 0.33;
        for (a, b, c, e) in [(t, bt + t, w - t, bt + t + 0.026), (t, d - t - 0.026, w - t, d - t), (t, bt + t, t + 0.026, d - t), (w - t - 0.026, bt + t, w - t, d - t)] {
            m.cube(wood, a, b, z, c, e, z + 0.026);
        }
    }
    // The seat: a pad, a woven panel or a bare board.
    if s.plump > 0.4 {
        cushion(m, s, s.cloth, p3(t * 0.6, bt, seat - 0.03), p3(w - t * 0.6, d - t * 0.4, seat + lerp(0.02, 0.06, s.plump)), 0);
    } else if s.back == 9 {
        let n = max(5.0, (w / 0.035).floor()) as usize;
        m.cube(wood, t * 0.5, bt, seat - 0.016, w - t * 0.5, d - t * 0.4, seat);
        for i in 0..n {
            let x = lerp(t, w - t, i as f64 / (n - 1) as f64);
            m.bar(Mat::Crop, p3(x, bt + 0.02, seat + 0.002), p3(x, d - t, seat + 0.002), 0.007, 0.007);
        }
    } else {
        m.cube(s.cloth, t * 0.6, bt, seat - 0.014, w - t * 0.6, d - t * 0.4, seat + 0.006);
    }
    if s.back_z <= seat + 0.06 {
        if s.arm != 0 {
            return;
        }
        return;
    }
    // Two stiles carrying the back, leaning by the angle of the spec.
    let (sx0, sx1) = (t * 0.5, w - t * 0.5 - t);
    for x in [sx0, sx1] {
        if s.rich > 0.5 && (s.leg == 1 || s.leg == 2) {
            m.lathe(
                wood,
                x + t * 0.5,
                bt + off * 0.5,
                &[(t * 0.46, seat - rail), (t * 0.56, seat + 0.06), (t * 0.38, seat + 0.16), (t * 0.5, s.back_z - 0.1), (t * 0.42, s.back_z)],
                8,
                0.0,
                TAU,
                1,
            );
        } else {
            m.bar(wood, p3(x + t * 0.5, bt + off, seat - rail), p3(x + t * 0.5, bt, s.back_z), t, bt * 1.1);
        }
    }
    let y = |z: f64| bt + off * (1.0 - limit((z - seat) / max(s.back_z - seat, 0.01), 0.0, 1.0));
    match s.back {
        5 | 7 => {
            // Slats or ladder rails across the back.
            let n = if s.back == 7 { 3 + s.mark as usize % 2 } else { max(4.0, ((s.back_z - seat) / 0.085).floor()) as usize };
            for i in 0..n {
                let z = lerp(seat + 0.14, s.back_z - 0.05, i as f64 / most(1, n - 1) as f64);
                let bow = if s.back == 7 { 0.014 } else { 0.0 };
                m.cube(wood, sx0 + t, y(z) - bow, z, sx1, y(z) + bt * 0.75, z + if s.back == 7 { 0.062 } else { 0.05 });
            }
        }
        8 => {
            // Spindles between the seat and a bowed top rail.
            let n = 4 + s.mark as usize % 4;
            for i in 0..n {
                let x = lerp(sx0 + t * 1.4, sx1 - t * 0.2, i as f64 / most(1, n - 1) as f64);
                m.lathe(wood, x, y(seat + 0.2), &[(0.013, seat), (0.019, seat + (s.back_z - seat) * 0.4), (0.011, s.back_z - 0.07)], 6, 0.0, TAU, 1);
            }
            m.bar(wood, p3(sx0, y(s.back_z) - 0.004, s.back_z - 0.035), p3(sx1 + t, y(s.back_z) - 0.004, s.back_z - 0.035), bt * 0.9, 0.07);
        }
        9 => {
            // A cane panel in a frame.
            m.cube(wood, sx0 + t, y(s.back_z) - 0.004, s.back_z - 0.055, sx1, y(s.back_z) + bt * 0.7, s.back_z);
            let n = max(4.0, ((sx1 - sx0) / 0.04).floor()) as usize;
            for i in 0..n {
                let x = lerp(sx0 + t, sx1, i as f64 / most(1, n - 1) as f64);
                m.bar(Mat::Crop, p3(x, y(seat + 0.16) + bt * 0.3, seat + 0.14), p3(x, y(s.back_z) + bt * 0.3, s.back_z - 0.05), 0.006, 0.006);
            }
            let r = max(3.0, ((s.back_z - seat - 0.2) / 0.04).floor()) as usize;
            for i in 0..r {
                let z = lerp(seat + 0.16, s.back_z - 0.06, i as f64 / most(1, r - 1) as f64);
                m.bar(Mat::Crop, p3(sx0 + t, y(z) + bt * 0.3, z), p3(sx1, y(z) + bt * 0.3, z), 0.006, 0.006);
            }
        }
        10 => {
            // A splat: one shaped board up the middle, pierced where rich.
            let c = w / 2.0;
            let n = 7;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for j in 0..n {
                let tv = j as f64 / (n - 1) as f64;
                let z = lerp(seat + 0.12, s.back_z - 0.05, tv);
                let wide = w * (0.16 + 0.1 * sin(tv * PI));
                g.push(vec![p3(c - wide, y(z), z), p3(c - wide, y(z) + bt * 0.55, z), p3(c + wide, y(z) + bt * 0.55, z), p3(c + wide, y(z), z)]);
            }
            m.grid(wood, &g, true, 0);
            m.bar(wood, p3(sx0, y(s.back_z) - 0.005, s.back_z - 0.04), p3(sx1 + t, y(s.back_z) - 0.005, s.back_z - 0.04), bt, 0.08);
            if s.rich > 0.55 {
                for k in 0..2 {
                    let z = lerp(seat + 0.26, s.back_z - 0.22, k as f64);
                    m.lathe(wood, c, z, &[(w * 0.07, y(z) + 0.002), (w * 0.07, y(z) + bt * 0.55)], 8, 0.0, TAU, 2);
                }
            }
        }
        11 => {
            // Two cross rails, as a plain country chair carries.
            for k in 0..2 {
                let z = lerp(seat + 0.16, s.back_z - 0.06, k as f64);
                m.cube(wood, sx0 + t, y(z), z, sx1, y(z) + bt * 0.8, z + 0.07);
            }
        }
        3 => {
            cushion(m, s, s.cloth, p3(sx0 + t, y(s.back_z) - 0.01, seat + 0.1), p3(sx1, y(seat + 0.1) + bt * 1.1, s.back_z - 0.03), most(4, s.tuft / 2));
        }
        _ => {
            cushion(m, s, s.cloth, p3(sx0 + t, y(s.back_z) - 0.01, seat + 0.1), p3(sx1, y(seat + 0.1) + bt, s.back_z - 0.03), 0);
        }
    }
    // Arms, where the kind carries them.
    if s.arm != 0 && s.arm_z > seat + 0.1 {
        for x in [t * 0.5, w - t * 1.5] {
            m.bar(wood, p3(x + t * 0.5, bt + 0.04, s.arm_z), p3(x + t * 0.5, d - 0.04, s.arm_z - 0.015), t * 0.9, 0.032);
            m.lathe(wood, x + t * 0.5, d - 0.08, &[(0.019, seat - 0.02), (0.025, seat + 0.1), (0.016, s.arm_z - 0.02)], 8, 0.0, TAU, 1);
        }
    }
    let _ = look;
}

// ------------------------------------------------------------------ tables

/// A table top of the plan the grammar chose, with a moulded edge where the
/// look carries one.
fn table_top(m: &mut Model, s: &Spec, f: &Feel, mat: Mat, w: f64, d: f64, z: f64, t: f64) {
    if s.plan == 5 {
        let r = min(w, d) / 2.0;
        let prof: Vec<(f64, f64)> = if s.rich > 0.5 {
            vec![(0.0, z - t), (r - t * 0.9, z - t), (r - t * 0.3, z - t * 0.8), (r, z - t * 0.45), (r - t * 0.25, z - t * 0.1), (r - t * 0.9, z), (0.0, z)]
        } else {
            vec![(0.0, z - t), (r, z - t), (r, z), (0.0, z)]
        };
        m.lathe(mat, w / 2.0, d / 2.0, &prof, 28, 0.0, TAU, 2);
    } else if s.plan == 1 {
        // A top with the corners taken off.
        let c = limit(min(w, d) * 0.12, 0.04, 0.2);
        let poly = [
            p2(c, 0.0),
            p2(w - c, 0.0),
            p2(w, c),
            p2(w, d - c),
            p2(w - c, d),
            p2(c, d),
            p2(0.0, d - c),
            p2(0.0, c),
        ];
        m.prism(mat, &poly, z - t, z);
    } else {
        slab_top(m, mat, f, 0.0, 0.0, w, d, z, t);
    }
}

fn draw_table(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, d, h) = (s.w, s.d, s.h);
    let t = s.panel;
    let top = if (s.leg == 3 || s.leg == 4) && modernish(look) && s.rich > 0.5 { f.stone } else { s.body };
    table_top(m, s, f, top, w, d, h, t);
    // What carries the top.
    if s.plan == 5 && s.leg == 4 {
        // A pedestal: a column on a spreading foot.
        let r = min(w, d) * 0.5;
        m.lathe(
            s.body,
            w / 2.0,
            d / 2.0,
            &[(r * 0.56, 0.0), (r * 0.56, 0.028), (r * 0.2, 0.13), (r * 0.17, h - t - 0.12), (r * 0.44, h - t)],
            20,
            0.0,
            TAU,
            1,
        );
    } else if s.leg == 5 {
        // Trestles, braced by a stretcher.
        let i = limit(min(w, d) * 0.1, 0.06, 0.2);
        for x in [w * 0.18, w * 0.82] {
            m.cube(s.body, x - t * 1.1, d * 0.5 - t * 1.1, 0.0, x + t * 1.1, d * 0.5 + t * 1.1, h - t);
            m.cube(s.body, x - t * 1.7, i, 0.0, x + t * 1.7, d - i, t * 1.5);
            m.cube(s.body, x - t * 1.4, i + t, h - t - t * 1.8, x + t * 1.4, d - i - t, h - t);
        }
        m.cube(s.body, w * 0.18, d * 0.5 - t * 0.7, h * 0.34, w * 0.82, d * 0.5 + t * 0.7, h * 0.34 + t * 1.3);
    } else if s.leg == 3 && s.mark == 2 {
        // A standing desk on two posts and a foot each side.
        for x in [w * 0.12, w * 0.88] {
            m.cube(s.metal, x - 0.035, d * 0.5 - 0.035, 0.0, x + 0.035, d * 0.5 + 0.035, h - t);
            m.cube(s.metal, x - 0.055, d * 0.16, 0.0, x + 0.055, d * 0.84, 0.03);
            m.cube(s.metal, x - 0.045, d * 0.3, h - t - 0.05, x + 0.045, d * 0.7, h - t);
        }
        m.cube(s.metal, w * 0.12, d * 0.5 - 0.03, h - t - 0.09, w * 0.88, d * 0.5 + 0.03, h - t - 0.03);
    } else {
        let inset = limit(min(w, d) * 0.07, 0.03, 0.09);
        feet(m, s, f, s.body, w, d, h - t, limit(min(w, d) * 0.07, 0.035, 0.09), inset);
        // An apron under the top, which must leave knee room.
        if s.leg != 3 && s.leg != 7 && s.leg != 9 && h > 0.6 {
            let a = limit((h - t - KNEE_HIGH) * 0.9, 0.0, 0.1);
            if a > 0.02 {
                for (x0, y0, x1, y1) in [
                    (inset + 0.06, 0.0, w - inset - 0.06, 0.03),
                    (inset + 0.06, d - 0.03, w - inset - 0.06, d),
                    (0.0, inset + 0.06, 0.03, d - inset - 0.06),
                    (w - 0.03, inset + 0.06, w, d - inset - 0.06),
                ] {
                    m.cube(s.body, x0, y0, h - t - a, x1, y1, h - t);
                }
            }
        }
    }
    // Drawers, shelves and the fittings a kind of table carries.
    match id {
        "desk" | "writing-desk" => {
            if s.plan == 2 {
                // A pedestal desk: drawers each side under a leather top.
                let pw = min(0.46, w * 0.3);
                for x in [0.0, w - pw] {
                    m.cube(s.body, x, 0.04, 0.03, x + pw, d - 0.04, h - t);
                    for k in 0..3 {
                        let z = 0.12 + k as f64 * (h - t - 0.2) / 3.0;
                        front_panel(m, s, s.body, x + 0.02, z, x + pw - 0.02, z + (h - t - 0.24) / 3.0, d - 0.04, 0.018, look);
                        pull(m, s, x + pw * 0.5, d - 0.02, z + (h - t - 0.24) / 6.0, pw * 0.5);
                    }
                }
                let old = m.tint;
                m.tint = -18;
                m.cube(Mat::Leather, w * 0.08, d * 0.09, h, w * 0.92, d * 0.91, h + 0.003);
                m.tint = old;
            } else if s.tiers > 1 {
                let pw = min(0.42, w * 0.32);
                m.cube(s.body, w - pw, 0.05, h * 0.5, w - 0.03, d - 0.04, h - t);
                for k in 0..s.tiers.min(3) {
                    let step = (h * 0.5 - t) / s.tiers.min(3) as f64;
                    let z = h * 0.5 + 0.015 + k as f64 * step;
                    front_panel(m, s, s.body, w - pw + 0.01, z, w - 0.04, z + step - 0.015, d - 0.04, 0.016, look);
                    pull(m, s, w - pw * 0.5, d - 0.024, z + step * 0.5, pw * 0.5);
                }
            }
        }
        "dressing-table" => {
            // A mirror on the back edge, and small drawers each side.
            let mh = min(0.8, h * 1.0);
            m.cube(s.body, w * 0.2, 0.0, h, w * 0.8, 0.03, h + mh);
            m.cube(Mat::Mirror, w * 0.22, 0.03, h + 0.03, w * 0.78, 0.035, h + mh - 0.03);
            for x in [0.0, w * 0.74] {
                for k in 0..2 {
                    let z = h - t - 0.1 - k as f64 * 0.17;
                    front_panel(m, s, s.body, x + 0.02, z - 0.14, x + w * 0.26 - 0.02, z, d - 0.03, 0.016, look);
                    pull(m, s, x + w * 0.13, d - 0.014, z - 0.07, w * 0.2);
                }
            }
        }
        "bedside-table" | "side-table" | "console-table" => {
            if s.tiers > 0 {
                for k in 0..s.tiers.min(3) {
                    let step = (h - t - 0.12) / s.tiers.min(3) as f64;
                    let z = 0.1 + k as f64 * step;
                    if s.front == 5 {
                        shelf(m, s.body, 0.02, 0.02, w - 0.02, d - 0.02, z, 0.018);
                    } else {
                        front_panel(m, s, s.body, 0.025, z, w - 0.025, z + step - 0.012, d - 0.012, 0.016, look);
                        pull(m, s, w * 0.5, d + 0.004, z + step * 0.5, w * 0.5);
                    }
                }
            }
        }
        "coffee-table" => {
            if s.tiers > 1 && s.plan != 5 {
                shelf(m, s.body, 0.05, 0.05, w - 0.05, d - 0.05, h * 0.3, 0.02);
            }
        }
        "nest-tables" => {
            // Two smaller tables that slide under the first.
            for k in 1..s.tiers.min(3) {
                let kf = k as f64;
                let g = m.seat(w * 0.1 * kf, d * 0.08 * kf, 0.0, 0);
                let (w2, d2, h2) = (w - w * 0.2 * kf, d - d * 0.16 * kf, h - 0.07 * kf);
                table_top(m, s, f, s.body, w2, d2, h2, t * 0.8);
                feet(m, s, f, s.body, w2, d2, h2 - t * 0.8, 0.03, 0.02);
                m.frame = g;
            }
        }
        "extending-table" => {
            // The leaf line across the middle of the top.
            m.cube(s.trim, 0.0, d * 0.5 - 0.004, h - t * 0.4, w, d * 0.5 + 0.004, h + 0.001);
        }
        "garden-table" => {
            // A slatted top, which lets the rain through.
            let n = max(4.0, (d / 0.1).floor()) as usize;
            for i in 0..n {
                let y = lerp(0.01, d - 0.09, i as f64 / most(1, n - 1) as f64);
                m.cube(s.body, 0.01, y, h, w - 0.01, y + 0.08, h + 0.012);
            }
        }
        "work-table" | "play-table" => {
            if id == "play-table" {
                m.cube(s.trim, 0.04, 0.04, h, w - 0.04, d - 0.04, h + 0.004);
            }
        }
        _ => {}
    }
    // What stands on a table, where the kind asks for it.
    match id {
        "dining-table" | "round-table" | "extending-table" => {
            if s.rich > 0.45 {
                decor::vessel(m, w / 2.0, d / 2.0, h, min(0.26, w * 0.2), s.mark % 6, if s.rich > 0.7 { s.metal } else { Mat::Ceramic });
            }
        }
        "coffee-table" => {
            decor::books(m, w * 0.12, w * 0.46, d * 0.3, h, 0.07, rng);
            decor::vessel(m, w * 0.74, d * 0.5, h, 0.17, s.mark % 6, Mat::Ceramic);
        }
        "bedside-table" | "side-table" => {
            decor::vessel(m, w * 0.5, d * 0.45, h, 0.13, s.mark % 6, Mat::Glass);
        }
        _ => {}
    }
}

// ------------------------------------------------------------------- beds

fn draw_bed(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, l) = (s.w, s.d);
    let mt = s.seat_z;
    let base = max(0.08, mt - 0.22);
    let rail = limit(base * 0.4, 0.07, 0.16);
    let mat = s.body;
    if id == "cot" {
        // A cot: bars all round, close enough that a head cannot pass, and a
        // base that sits well below the top rail.
        let bar = 0.014;
        for (x0, y0, x1, y1) in [(0.0, 0.0, w, 0.05), (0.0, l - 0.05, w, l), (0.0, 0.0, 0.05, l), (w - 0.05, 0.0, w, l)] {
            m.cube(mat, x0, y0, s.h - 0.06, x1, y1, s.h);
            m.cube(mat, x0, y0, base - 0.05, x1, y1, base);
        }
        for (a, b, along) in [(0.06, w - 0.06, true), (0.06, l - 0.06, false)] {
            let n = max(5.0, ((b - a) / 0.065).floor()) as usize;
            for i in 0..n {
                let u = lerp(a, b, i as f64 / most(1, n - 1) as f64);
                if along {
                    for y in [0.025, l - 0.025] {
                        m.lathe(mat, u, y, &[(bar, base), (bar, s.h - 0.06)], 6, 0.0, TAU, 2);
                    }
                } else {
                    for x in [0.025, w - 0.025] {
                        m.lathe(mat, x, u, &[(bar, base), (bar, s.h - 0.06)], 6, 0.0, TAU, 2);
                    }
                }
            }
        }
        for (x, y) in [(0.025, 0.025), (w - 0.025, 0.025), (0.025, l - 0.025), (w - 0.025, l - 0.025)] {
            m.cube(mat, x - 0.028, y - 0.028, 0.0, x + 0.028, y + 0.028, s.h);
        }
        slats(m, mat, 0.05, w - 0.05, 0.06, l - 0.06, base, 0.016);
        soft(m, Mat::Linen, p3(0.055, 0.065, base), p3(w - 0.055, l - 0.065, mt), 0.03, 0.01);
        soft(m, s.cloth, p3(0.06, l * 0.4, mt - 0.01), p3(w - 0.06, l - 0.07, mt + 0.05), 0.03, 0.0);
        return;
    }
    // The frame: rails round a boarded base, with legs or a plinth.
    m.cube(mat, 0.0, 0.0, base - rail, w, l, base);
    if s.leg == 4 {
        m.cube(s.trim, 0.04, 0.04, 0.0, w - 0.04, l - 0.04, base - rail);
    } else {
        feet(m, s, f, mat, w, l, base - rail, 0.08, 0.03);
    }
    slats(m, s.trim, 0.03, w - 0.03, 0.04, l - 0.04, base, 0.018);
    // The head.
    let hh = s.back_z - mt;
    let head_t = limit(0.08, 0.05, 0.12);
    if hh > 0.08 && id != "guest-bed" && id != "loft-bed" {
        match s.back {
            1 | 2 | 3 | 4 => {
                cushion(m, s, s.cloth, p3(0.0, 0.0, base - 0.08), p3(w, head_t + 0.06, s.back_z), if s.back == 3 { most(6, s.tuft) } else { 0 });
            }
            5 => {
                // A slatted head between two posts.
                for x in [0.0, w - 0.06] {
                    m.cube(mat, x, 0.0, 0.0, x + 0.06, head_t, s.back_z);
                }
                let n = max(3.0, (hh / 0.11).floor()) as usize;
                for i in 0..n {
                    let z = lerp(base + 0.06, s.back_z - 0.06, i as f64 / most(1, n - 1) as f64);
                    m.cube(mat, 0.06, 0.02, z, w - 0.06, head_t * 0.8, z + 0.07);
                }
            }
            _ => {
                // A boarded head with panels, or tracery where it is old.
                m.cube(mat, 0.0, 0.0, 0.0, w, head_t, s.back_z - 0.07);
                let bays = max(1.0, (w / 0.55).floor()) as usize;
                if olden(look) {
                    tracery(m, mat, 0.04, w - 0.04, head_t, base + 0.1, s.back_z - 0.14, bays, 0.026, if look == Look::Gothic { Top::Pointed } else { Top::Round });
                } else {
                    for i in 0..bays {
                        let (a, b) = (w * i as f64 / bays as f64 + 0.03, w * (i + 1) as f64 / bays as f64 - 0.03);
                        front_panel(m, s, mat, a, base + 0.1, b, s.back_z - 0.17, head_t, 0.026, look);
                    }
                }
                m.cube(mat, -0.0, 0.0, s.back_z - 0.08, w, head_t + 0.02, s.back_z);
            }
        }
    }
    // The foot board, where the look builds one.
    if (olden(look) || look == Look::Victorian || look == Look::Baroque) && id != "bunk-bed" && id != "loft-bed" {
        m.cube(mat, 0.0, l - 0.07, 0.0, w, l, base + 0.4);
        m.cube(mat, 0.0, l - 0.08, base + 0.36, w, l, base + 0.44);
    }
    if s.mark == 1 {
        // Four posts, a tester and curtains at the head corners.
        let top = s.h - 0.08;
        for (x, y) in [(0.055, 0.055), (w - 0.055, 0.055), (0.055, l - 0.055), (w - 0.055, l - 0.055)] {
            if s.rich > 0.5 {
                m.lathe(
                    mat,
                    x,
                    y,
                    &[(0.05, 0.0), (0.055, 0.1), (0.036, base + 0.5), (0.058, base + 0.62), (0.034, base + 0.78), (0.046, top - 0.3), (0.046, top)],
                    8,
                    PI / 8.0,
                    TAU + PI / 8.0,
                    1,
                );
            } else {
                m.cube(mat, x - 0.045, y - 0.045, 0.0, x + 0.045, y + 0.045, top);
            }
        }
        m.el(Kind::Furniture, "tester");
        m.cube(mat, 0.0, 0.0, top, w, l, top + 0.07);
        for (a, b) in [(p3(0.0, 0.0, top - 0.22), p3(w, 0.0, top - 0.22)), (p3(w, l, top - 0.22), p3(0.0, l, top - 0.22))] {
            crate::furnish::drape(m, s.cloth, a, b, 0.22, max(3.0, w / 0.4) as usize, 0.018);
        }
        m.el(Kind::Furniture, "bed curtains");
        for x in [0.03, w - 0.03] {
            crate::furnish::drape(m, s.cloth, p3(x, 0.06, 0.05), p3(x, 0.6, 0.05), top - 0.3, 4, 0.035);
        }
        m.el(Kind::Furniture, "bed");
    }
    if s.mark == 2 {
        // A bunk: a second base above, a guard along it and a ladder.
        let up = s.h - 0.26;
        for (x, y) in [(0.045, 0.045), (w - 0.045, 0.045), (0.045, l - 0.045), (w - 0.045, l - 0.045)] {
            m.cube(mat, x - 0.04, y - 0.04, 0.0, x + 0.04, y + 0.04, s.h);
        }
        m.cube(mat, 0.0, 0.0, up - rail, w, l, up);
        slats(m, s.trim, 0.03, w - 0.03, 0.04, l - 0.04, up, 0.018);
        soft(m, Mat::Linen, p3(0.03, 0.04, up), p3(w - 0.03, l - 0.04, up + 0.17), 0.05, 0.015);
        // The guard: a rail whose top stands clear above the mattress.
        for x in [0.02, w - 0.07] {
            m.cube(mat, x, 0.08, up + 0.17, x + 0.05, l - 0.08, up + 0.34);
            m.cube(mat, x, l * 0.5 - 0.03, up, x + 0.05, l * 0.5 + 0.03, up + 0.34);
        }
        // A ladder at the foot.
        for x in [w * 0.2, w * 0.6] {
            m.cube(mat, x, l, 0.0, x + 0.045, l + 0.045, up + 0.1);
        }
        let n = max(3.0, (up / 0.28).floor()) as usize;
        for i in 0..n {
            let z = lerp(0.28, up - 0.05, i as f64 / most(1, n - 1) as f64);
            m.cube(mat, w * 0.2, l, z, w * 0.6 + 0.045, l + 0.045, z + 0.035);
        }
    }
    if s.mark == 3 {
        // A loft bed: the base high up on four posts, with a desk under it.
        for (x, y) in [(0.045, 0.045), (w - 0.045, 0.045), (0.045, l - 0.045), (w - 0.045, l - 0.045)] {
            m.cube(mat, x - 0.04, y - 0.04, 0.0, x + 0.04, y + 0.04, s.h);
        }
        for x in [0.02, w - 0.07] {
            m.cube(mat, x, 0.08, mt + 0.02, x + 0.05, l - 0.08, mt + 0.2);
        }
        let n = max(4.0, (mt / 0.28).floor()) as usize;
        for i in 0..n {
            let z = lerp(0.28, mt - 0.08, i as f64 / most(1, n - 1) as f64);
            m.cube(mat, w * 0.2, l, z, w * 0.72, l + 0.045, z + 0.035);
        }
    }
    // The mattress, the pillows and the cover.
    let top_mat = if s.mark == 3 { mt } else { mt };
    soft(m, Mat::Linen, p3(0.03, 0.04, base), p3(w - 0.03, l - 0.04, top_mat), 0.06, 0.02);
    let n = s.places;
    for i in 0..n {
        let u = w * (i as f64 + 0.5) / n as f64;
        let pw = min(0.32, w / n as f64 * 0.46);
        soft(m, Mat::Linen, p3(u - pw, 0.14, top_mat - 0.02), p3(u + pw, 0.14 + pw * 1.25, top_mat + 0.11), 0.06, 0.04);
        if s.plump > 0.5 {
            soft(m, Mat::Linen, p3(u - pw * 0.94, 0.17, top_mat + 0.09), p3(u + pw * 0.94, 0.14 + pw * 1.2, top_mat + 0.19), 0.06, 0.03);
        }
    }
    // A cover that falls over the sides, with folds in it.
    let cover = [Mat::Linen, s.cloth, Mat::Fabric][rng.below(3)];
    let k = rng.range(0.0, 50.0);
    let mut g = Vec::new();
    for j in 0..13 {
        let v = lerp(min(0.74, l * 0.36), l - 0.02, j as f64 / 12.0);
        let mut row = Vec::new();
        for i in 0..13 {
            let tv = i as f64 / 12.0;
            let (x, z) = if tv < 0.14 {
                (0.0, lerp(top_mat - min(0.3, base), top_mat, tv / 0.14))
            } else if tv > 0.86 {
                (w, lerp(top_mat, top_mat - min(0.3, base), (tv - 0.86) / 0.14))
            } else {
                (lerp(0.0, w, (tv - 0.14) / 0.72), top_mat + 0.05)
            };
            let fz = noise(x * 5.0 + k, v * 3.0, 3) * 0.04 + noise(x * 11.0, v * 9.0 + k, 5) * 0.013;
            row.push(p3(x, v, z + fz - if j == 12 { 0.1 } else { 0.0 }));
        }
        g.push(row);
    }
    m.grid(cover, &g, false, 1);
    if w > 1.2 {
        soft(m, if s.plump > 0.6 { s.cloth } else { Mat::Rug }, p3(0.0, l - 0.64, top_mat - 0.02), p3(w, l - 0.2, top_mat + 0.09), 0.03, 0.0);
    }
}

// ------------------------------------------------------------------ cases

/// A carcase: two sides, a back, a top and a bottom, of a stated thickness,
/// on a plinth or on feet.
fn carcase(m: &mut Model, s: &Spec, f: &Feel, mat: Mat, w: f64, d: f64, h: f64, plinth: f64) {
    let t = s.panel;
    if plinth > 0.005 {
        m.cube(s.trim, 0.03, 0.02, 0.0, w - 0.03, d, plinth);
    } else {
        feet(m, s, f, mat, w, d, 0.0, 0.05, 0.03);
    }
    // Sides, back, bottom and top.
    for x in [0.0, w - t] {
        m.cube(mat, x, 0.0, plinth, x + t, d, h);
    }
    m.cube(mat, 0.0, 0.0, plinth, w, t * 0.7, h);
    m.cube(mat, t, 0.0, plinth, w - t, d, plinth + t);
    m.cube(mat, t, 0.0, h - t, w - t, d, h);
}

/// A drawer box behind a front: the sides one sees when it is open, and the
/// front itself, which stands a little proud of the carcase.
fn drawer(m: &mut Model, s: &Spec, mat: Mat, x0: f64, x1: f64, z0: f64, z1: f64, y: f64, look: Look) {
    front_panel(m, s, mat, x0, z0, x1, z1, y, s.panel * 0.9, look);
    let n = if x1 - x0 > 0.55 { 2 } else { 1 };
    for i in 0..n {
        let x = lerp(x0, x1, (i as f64 + 0.5) / n as f64);
        pull(m, s, x, y + s.panel * 0.9, (z0 + z1) * 0.5, (x1 - x0) / n as f64);
    }
}

fn draw_case(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, d, h) = (s.w, s.d, s.h);
    let t = s.panel;
    let mat = s.body;
    let plinth = if modernish(look) { if s.leg == 4 { 0.05 } else { 0.0 } } else { limit(h * 0.06, 0.06, 0.13) };
    match s.mark {
        1 => {
            // A wardrobe or a laundry cupboard: a tall carcase with doors, a
            // rail inside and a cornice over the top.
            let cor = if modernish(look) { 0.0 } else { limit(h * 0.04, 0.04, 0.09) };
            carcase(m, s, f, mat, w, d, h - cor, plinth);
            let n = s.bays;
            for i in 0..n {
                let (a, b) = (lerp(t, w - t, i as f64 / n as f64), lerp(t, w - t, (i + 1) as f64 / n as f64));
                if s.front == 5 {
                    // Open: a rail with hangers on it.
                    m.lathe(s.metal, 0.0, d * 0.45, &[(0.016, h * 0.74), (0.016, h * 0.74)], 6, 0.0, TAU, 2);
                    m.bar(s.metal, p3(a, d * 0.45, h * 0.74), p3(b, d * 0.45, h * 0.74), 0.026, 0.026);
                    let k = max(3.0, ((b - a) / 0.05).floor()) as usize;
                    for q in 0..k {
                        let x = lerp(a + 0.04, b - 0.04, q as f64 / most(1, k - 1) as f64);
                        m.bar(s.metal, p3(x, d * 0.45, h * 0.74), p3(x, d * 0.45, h * 0.74 - 0.05), 0.006, 0.006);
                        m.cube(s.cloth, x - 0.016, d * 0.2, h * 0.3, x + 0.016, d * 0.8, h * 0.74 - 0.05);
                    }
                } else if s.front == 6 {
                    // Sliding leaves, one in front of the other.
                    let over = if i % 2 == 0 { 0.0 } else { 0.016 };
                    m.cube(mat, a - 0.01, d + over, plinth + 0.01, b + 0.01, d + over + t, h - cor - 0.01);
                    let x = if i % 2 == 0 { b - 0.05 } else { a + 0.03 };
                    m.cube(s.metal, x, d + over + t, h * 0.42, x + 0.014, d + over + t + 0.012, h * 0.6);
                } else {
                    front_panel(m, s, mat, a + 0.004, plinth + 0.01, b - 0.004, h - cor - 0.012, d, t, look);
                    // A hinge each side, where the door swings.
                    for z in [plinth + 0.1, h - cor - 0.16] {
                        let x = if i % 2 == 0 { a + 0.006 } else { b - 0.018 };
                        m.lathe(s.metal, x + 0.006, d + t * 0.5, &[(0.009, z), (0.009, z + 0.05)], 8, 0.0, TAU, 2);
                    }
                    pull(m, s, if i % 2 == 0 { b - 0.055 } else { a + 0.055 }, d + t, h * 0.48, 0.1);
                }
            }
            if cor > 0.0 {
                m.cube(mat, 0.0, 0.0, h - cor, w, d + 0.02, h - cor * 0.45);
                m.cube(mat, 0.0, 0.0, h - cor * 0.45, w, d + 0.035, h);
            }
        }
        2 => {
            // A chest of drawers.
            carcase(m, s, f, mat, w, d, h - t, plinth);
            let n = s.tiers;
            for i in 0..n {
                let (z0, z1) = (lerp(plinth + t, h - t * 2.0, i as f64 / n as f64), lerp(plinth + t, h - t * 2.0, (i + 1) as f64 / n as f64));
                drawer(m, s, mat, t + 0.006, w - t - 0.006, z0 + 0.005, z1 - 0.005, d, look);
            }
            slab_top(m, mat, f, -0.012, -0.012, w + 0.012, d + 0.012, h, t * 1.2);
        }
        3 => {
            // A dresser: a cupboard below and open shelves of plates above.
            let low = min(0.92, h * 0.46);
            carcase(m, s, f, mat, w, d, low - 0.03, plinth);
            for i in 0..s.bays {
                let (a, b) = (lerp(t, w - t, i as f64 / s.bays as f64), lerp(t, w - t, (i + 1) as f64 / s.bays as f64));
                front_panel(m, s, mat, a + 0.006, plinth + 0.02, b - 0.006, low - 0.06, d, t, look);
                pull(m, s, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, d + t, low * 0.56, 0.1);
            }
            slab_top(m, mat, f, -0.015, -0.015, w + 0.015, d + 0.02, low, t * 1.2);
            let rack = min(d * 0.55, 0.26);
            for x in [0.0, w - t] {
                m.cube(mat, x, 0.0, low, x + t, rack, h);
            }
            m.cube(mat, 0.0, 0.0, low, w, t * 0.6, h - 0.03);
            let k = max(2.0, ((h - low - 0.1) / 0.33).floor()) as usize;
            for i in 0..k {
                let z = lerp(low + 0.1, h - 0.1, i as f64 / k as f64);
                shelf(m, mat, t, 0.0, w - t, rack, z, 0.022);
                decor::plates(m, t + 0.05, w - t - 0.05, rack * 0.25, z + 0.022, rng);
                if i == 0 {
                    let j = max(1.0, (w / 0.3).floor()) as usize;
                    for q in 0..j {
                        let x = w * (q as f64 + 0.5) / j as f64;
                        decor::vessel(m, x, rack * 0.6, z - 0.16, 0.14, (q % 6) as u8, Mat::Ceramic);
                    }
                }
            }
            m.cube(mat, -0.012, -0.012, h - 0.03, w + 0.012, rack + 0.02, h);
        }
        4 => {
            // A sideboard or a media unit: doors and drawers side by side.
            carcase(m, s, f, mat, w, d, h - t, plinth);
            for i in 0..s.bays {
                let (a, b) = (lerp(t, w - t, i as f64 / s.bays as f64), lerp(t, w - t, (i + 1) as f64 / s.bays as f64));
                if i % 3 == 1 && h > 0.55 {
                    for k in 0..3 {
                        let (z0, z1) = (
                            lerp(plinth + t, h - t * 2.0, k as f64 / 3.0),
                            lerp(plinth + t, h - t * 2.0, (k + 1) as f64 / 3.0),
                        );
                        drawer(m, s, mat, a + 0.005, b - 0.005, z0 + 0.004, z1 - 0.004, d, look);
                    }
                } else {
                    front_panel(m, s, mat, a + 0.005, plinth + t + 0.006, b - 0.005, h - t * 2.0, d, t, look);
                    pull(m, s, if i % 2 == 0 { b - 0.045 } else { a + 0.045 }, d + t, (h + plinth) * 0.5, 0.09);
                }
            }
            slab_top(m, if s.rich > 0.55 && classical(look) { f.stone } else { mat }, f, -0.012, -0.012, w + 0.012, d + 0.012, h, t * 1.2);
            if id == "media-unit" {
                // A slot for the box that feeds the screen, and a cable hole.
                m.cube(Mat::Screen, w * 0.5 - 0.14, d, h * 0.3, w * 0.5 + 0.14, d + 0.004, h * 0.3 + 0.05);
                m.lathe(s.metal, w * 0.5, t * 0.3, &[(0.02, h - t * 1.2), (0.02, h + 0.002)], 10, 0.0, TAU, 2);
            }
        }
        5 => {
            // A bookcase, open shelves, a pantry or a display cabinet.
            let cor = if modernish(look) { 0.0 } else { limit(h * 0.035, 0.03, 0.07) };
            m.cube(s.trim, 0.02, 0.0, 0.0, w - 0.02, d, plinth);
            for i in 0..s.bays + 1 {
                let x = limit((w - t) * i as f64 / s.bays as f64, 0.0, w - t);
                m.cube(mat, x, 0.0, plinth, x + t, d, h - cor);
            }
            m.cube(mat, 0.0, 0.0, plinth, w, t * 0.6, h - cor);
            // Shelves, each thick enough that it does not sag.
            let span = (w - t) / s.bays as f64;
            let mut worst = 0.0;
            for k in 0..s.tiers + 1 {
                let z = plinth + (h - cor - plinth - t) * k as f64 / s.tiers as f64;
                let th = limit(span * 0.055, 0.018, 0.045);
                worst = max(worst, shelf(m, mat, 0.0, 0.0, w, d, z, th));
                if k == s.tiers {
                    break;
                }
                let tall = (h - cor - plinth - t) / s.tiers as f64 - th - 0.02;
                for i in 0..s.bays {
                    let (a, b) = (lerp(t, w - t, i as f64 / s.bays as f64) + 0.02, lerp(t, w - t, (i + 1) as f64 / s.bays as f64) - 0.02);
                    match (rng.below(5) + i + k) % 5 {
                        0 | 1 | 2 => decor::books(m, a, b, 0.02, z + th, tall, rng),
                        3 => {
                            let q = 1 + rng.below(2);
                            for e in 0..q {
                                let x = lerp(a + 0.1, b - 0.1, if q == 1 { 0.5 } else { e as f64 / (q - 1) as f64 });
                                decor::vessel(m, x, d * 0.4, z + th, min(tall * 0.8, 0.24), rng.below(6) as u8, if rng.chance(0.4) { s.metal } else { Mat::Ceramic });
                            }
                        }
                        _ => decor::plates(m, a, b, d * 0.25, z + th, rng),
                    }
                }
            }
            m.check("thing.shelf", worst, SAG, true);
            if s.front == 3 {
                for i in 0..s.bays {
                    let (a, b) = (lerp(t, w - t, i as f64 / s.bays as f64), lerp(t, w - t, (i + 1) as f64 / s.bays as f64));
                    front_panel(m, s, mat, a + 0.004, plinth + 0.01, b - 0.004, h - cor - 0.01, d, t, look);
                    pull(m, s, if i % 2 == 0 { b - 0.04 } else { a + 0.04 }, d + t, h * 0.5, 0.08);
                }
            }
            if cor > 0.0 {
                m.cube(mat, -0.012, -0.012, h - cor, w + 0.012, d + 0.02, h - cor * 0.45);
                m.cube(mat, -0.028, -0.028, h - cor * 0.45, w + 0.028, d + 0.035, h);
                if s.rich > 0.6 && w > 0.9 {
                    for e in [-1.0, 1.0] {
                        m.bar(mat, p3(w / 2.0 + e * w * 0.3, d * 0.4, h), p3(w / 2.0 + e * 0.06, d * 0.4, h + min(w * 0.09, 0.14)), 0.5, 0.04);
                    }
                }
            }
        }
        6 => {
            // A ladder shelf: two leaning uprights and shelves that narrow.
            let lean = min(0.1, d * 0.3);
            for x in [0.0, w - 0.05] {
                m.bar(mat, p3(x + 0.025, d - lean - 0.02, 0.0), p3(x + 0.025, d - lean - 0.02 - lean, h), 0.05, 0.05);
            }
            for k in 0..s.tiers {
                let tv = k as f64 / most(1, s.tiers - 1) as f64;
                let z = lerp(0.2, h - 0.12, tv);
                let dd = lerp(d, d * 0.45, tv);
                shelf(m, mat, 0.0, d - lean * tv - dd, w, d - lean * tv, z, 0.02);
                if k < 2 {
                    decor::books(m, 0.08, w - 0.08, d - lean * tv - dd * 0.7, z + 0.02, 0.2, rng);
                } else {
                    decor::vessel(m, w * 0.5, d - lean * tv - dd * 0.5, z + 0.02, 0.18, (k % 6) as u8, Mat::Ceramic);
                }
            }
        }
        7 => {
            // Cube shelving: a grid of square holes.
            let cw = (w - t) / s.bays as f64;
            let ch = (h - t) / s.tiers as f64;
            for i in 0..s.bays + 1 {
                m.cube(mat, limit(cw * i as f64, 0.0, w - t), 0.0, 0.0, limit(cw * i as f64, 0.0, w - t) + t, d, h);
            }
            for k in 0..s.tiers + 1 {
                m.cube(mat, 0.0, 0.0, limit(ch * k as f64, 0.0, h - t), w, d, limit(ch * k as f64, 0.0, h - t) + t);
            }
            m.cube(mat, 0.0, 0.0, 0.0, w, t * 0.5, h);
            for i in 0..s.bays {
                for k in 0..s.tiers {
                    let (a, b) = (cw * i as f64 + t + 0.015, cw * (i + 1) as f64 - 0.015);
                    let z = ch * k as f64 + t;
                    match (i + k * 3 + s.mark as usize) % 4 {
                        0 | 1 => decor::books(m, a, b, 0.03, z, ch * 0.72, rng),
                        2 => {
                            // A drawer box in one hole.
                            front_panel(m, s, s.trim, a, z + 0.01, b, z + ch - t - 0.03, d, t, look);
                            pull(m, s, (a + b) * 0.5, d + t, z + ch * 0.45, b - a);
                        }
                        _ => decor::vessel(m, (a + b) * 0.5, d * 0.45, z, min(ch * 0.7, 0.2), ((i + k) % 6) as u8, Mat::Ceramic),
                    }
                }
            }
        }
        8 => {
            // A shoe cabinet: shallow trays that tip out.
            carcase(m, s, f, mat, w, d, h - t, plinth);
            for k in 0..s.tiers {
                let (z0, z1) = (lerp(plinth + t, h - t * 2.0, k as f64 / s.tiers as f64), lerp(plinth + t, h - t * 2.0, (k + 1) as f64 / s.tiers as f64));
                m.cube(mat, t + 0.004, d, z0 + 0.006, w - t - 0.004, d + t, z1 - 0.006);
                m.cube(mat, t + 0.01, d + t, z1 - 0.03, w - t - 0.01, d + t + min(0.06, d * 0.2), z1 - 0.006);
                pull(m, s, w * 0.5, d + t, (z0 + z1) * 0.5, w * 0.4);
            }
            slab_top(m, mat, f, -0.01, -0.01, w + 0.01, d + 0.01, h, t);
        }
        9 => {
            // A hall unit: a bench, hooks above it and a shelf over them.
            m.cube(mat, 0.0, 0.0, 0.0, t, d, h);
            m.cube(mat, w - t, 0.0, 0.0, w, d, h);
            m.cube(mat, 0.0, 0.0, 0.0, w, t * 0.6, h);
            shelf(m, mat, 0.0, 0.0, w, d, 0.45, 0.028);
            m.cube(s.cloth, t, 0.02, 0.478, w - t, d - 0.02, 0.52);
            shelf(m, mat, 0.0, 0.0, w, d * 0.8, h - 0.4, 0.026);
            shelf(m, mat, 0.0, 0.0, w, d * 0.8, h - t, 0.026);
            let k = max(2.0, (w / 0.24).floor()) as usize;
            for i in 0..k {
                let x = w * (i as f64 + 0.5) / k as f64;
                m.lathe(s.metal, x, t, &[(0.011, h - 0.56), (0.011, h - 0.5)], 6, 0.0, TAU, 2);
                m.bar(s.metal, p3(x, t, h - 0.53), p3(x, t + 0.055, h - 0.56), 0.016, 0.016);
                if i % 2 == 0 {
                    m.cube(s.cloth, x - 0.1, t + 0.03, h - 1.1, x + 0.1, t + 0.1, h - 0.56);
                }
            }
            for i in 0..3 {
                let x = w * (i as f64 + 0.5) / 3.0;
                decor::vessel(m, x, d * 0.4, h - 0.4 + 0.026, 0.16, (i * 2) as u8, Mat::Ceramic);
            }
        }
        10 => {
            // A coat stand: a post on a foot, with pegs near the top.
            let c = (w / 2.0, d / 2.0);
            let n = if s.leg == 2 { 4 } else { 3 };
            for k in 0..n {
                let a = k as f64 / n as f64 * TAU + 0.3;
                m.bar(mat, p3(c.0 + w * 0.44 * cos(a), c.1 + d * 0.44 * sin(a), 0.0), p3(c.0, c.1, h * 0.22), 0.035, 0.03);
            }
            m.lathe(mat, c.0, c.1, &[(0.035, 0.0), (0.03, h * 0.5), (0.04, h * 0.62), (0.028, h - 0.1), (0.045, h - 0.04), (0.0, h)], 10, 0.0, TAU, 1);
            for k in 0..5 {
                let a = k as f64 / 5.0 * TAU;
                let z = h - 0.1 - 0.12 * (k % 2) as f64;
                m.bar(mat, p3(c.0, c.1, z), p3(c.0 + w * 0.4 * cos(a), c.1 + d * 0.4 * sin(a), z + 0.05), 0.022, 0.022);
                m.lathe(mat, c.0 + w * 0.4 * cos(a), c.1 + d * 0.4 * sin(a), &[(0.0, z + 0.05), (0.022, z + 0.062), (0.0, z + 0.078)], 8, 0.0, TAU, 1);
                if k < 2 {
                    m.cube(s.cloth, c.0 + w * 0.3 * cos(a) - 0.09, c.1 + d * 0.3 * sin(a) - 0.05, z - 0.8, c.0 + w * 0.3 * cos(a) + 0.09, c.1 + d * 0.3 * sin(a) + 0.05, z + 0.05);
                }
            }
        }
        11 => {
            // Toy storage: open bays with boxes that lift out.
            for i in 0..s.bays + 1 {
                let x = limit((w - t) * i as f64 / s.bays as f64, 0.0, w - t);
                m.cube(mat, x, 0.0, 0.0, x + t, d, h);
            }
            for k in 0..s.tiers + 1 {
                let z = limit((h - t) * k as f64 / s.tiers as f64, 0.0, h - t);
                m.cube(mat, 0.0, 0.0, z, w, d, z + t);
            }
            for i in 0..s.bays {
                for k in 0..s.tiers {
                    let (a, b) = ((w - t) * i as f64 / s.bays as f64 + t + 0.02, (w - t) * (i + 1) as f64 / s.bays as f64 - 0.01);
                    let z = (h - t) * k as f64 / s.tiers as f64 + t;
                    let box_h = (h - t) / s.tiers as f64 - t - 0.04;
                    let col = [Mat::RedPaint, Mat::SignBlue, Mat::Crop, Mat::GlazedTile][(i + k) % 4];
                    m.cube(col, a, 0.02, z + 0.01, b, d - 0.02, z + box_h);
                    m.cube(s.trim, a + 0.02, d - 0.03, z + box_h * 0.6, b - 0.02, d - 0.01, z + box_h * 0.8);
                }
            }
        }
        12 => {
            // A wine rack: a lattice of uprights and shelves.
            for i in 0..s.bays + 1 {
                let x = limit(w * i as f64 / s.bays as f64, 0.0, w - 0.02);
                m.cube(mat, x, 0.0, 0.0, x + 0.02, d, h);
            }
            for k in 0..s.tiers + 1 {
                let z = limit(h * k as f64 / s.tiers as f64, 0.0, h - 0.02);
                m.cube(mat, 0.0, 0.0, z, w, d, z + 0.02);
            }
            for k in 0..s.tiers {
                for i in 0..s.bays {
                    if (i * 7 + k * 3 + s.mark as usize) % 10 < 7 {
                        let x = w * (i as f64 + 0.5) / s.bays as f64;
                        let z = h * (k as f64 + 0.5) / s.tiers as f64;
                        m.bar(Mat::GlazedTile, p3(x, d * 0.15, z), p3(x, d * 0.78, z), 0.062, 0.062);
                        m.bar(Mat::GlazedTile, p3(x, d * 0.78, z), p3(x, d, z), 0.026, 0.026);
                    }
                }
            }
        }
        13 => {
            // A trunk: a box with a domed lid, banded in metal.
            m.cube(mat, 0.0, 0.0, 0.0, w, d, h * 0.72);
            let lid = h * 0.28;
            let n = 7;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for j in 0..n {
                let a = PI * j as f64 / (n - 1) as f64;
                g.push(vec![
                    p3(0.0, d * 0.5 - d * 0.5 * cos(a), h * 0.72 + lid * sin(a)),
                    p3(w, d * 0.5 - d * 0.5 * cos(a), h * 0.72 + lid * sin(a)),
                ]);
            }
            m.grid(mat, &g, false, 2);
            for x in [w * 0.16, w * 0.84] {
                m.cube(s.metal, x - 0.018, -0.004, 0.0, x + 0.018, d + 0.004, h * 0.72);
            }
            m.cube(s.metal, 0.0, -0.004, h * 0.68, w, d + 0.004, h * 0.73);
            pull(m, s, w * 0.5, d, h * 0.45, 0.1);
        }
        14 => {
            // A bathroom cabinet: a shallow case with a mirror door.
            carcase(m, s, f, s.body, w, d, h, 0.0);
            for i in 0..s.bays {
                let (a, b) = (lerp(t, w - t, i as f64 / s.bays as f64), lerp(t, w - t, (i + 1) as f64 / s.bays as f64));
                m.cube(s.body, a + 0.004, d, 0.006, b - 0.004, d + t, h - 0.006);
                m.cube(Mat::Mirror, a + 0.016, d + t, 0.018, b - 0.016, d + t + 0.003, h - 0.018);
            }
            m.lathe(Mat::Lamp, w * 0.5, d * 0.5, &[(w * 0.42, h + 0.02), (w * 0.42, h + 0.06)], 6, 0.0, TAU, 2);
        }
        20 | 23 => {
            // Kitchen base units, or an island. A worktop over doors and
            // drawers, with a kickboard set back under them.
            let kick = 0.12;
            m.cube(s.trim, 0.03, 0.05, 0.0, w - 0.03, d, kick);
            m.cube(mat, 0.0, 0.0, kick, w, d, h - 0.04);
            for i in 0..s.bays {
                let (a, b) = (w * i as f64 / s.bays as f64 + 0.004, w * (i + 1) as f64 / s.bays as f64 - 0.004);
                if i % 3 == 2 {
                    for k in 0..3 {
                        let (z0, z1) = (kick + 0.01 + k as f64 * (h - kick - 0.08) / 3.0, kick + 0.01 + (k + 1) as f64 * (h - kick - 0.08) / 3.0);
                        drawer(m, s, mat, a, b, z0, z1 - 0.008, d, look);
                    }
                } else {
                    front_panel(m, s, mat, a, kick + 0.012, b, h - 0.06, d, s.panel, look);
                    pull(m, s, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, d + s.panel, h * 0.6, 0.1);
                }
            }
            // The worktop, with a lip at the front.
            let wt = if s.rich > 0.5 { f.stone } else { Mat::Worktop };
            m.cube(wt, -0.01, 0.0, h - 0.04, w + 0.01, d + 0.02, h);
            if s.mark == 23 {
                // An island: a return top one sits at, with stools' knee room.
                m.cube(wt, -0.01, -0.3, h - 0.04, w + 0.01, 0.0, h);
                for x in [w * 0.1, w * 0.9] {
                    m.bar(s.metal, p3(x, -0.26, h - 0.04), p3(x, -0.04, h - 0.34), 0.03, 0.03);
                }
            } else {
                // An upstand where the top meets the wall.
                m.cube(wt, 0.0, 0.0, h, w, 0.022, h + 0.06);
            }
        }
        21 => {
            // Wall units: a run of doors hung clear of the worktop.
            for i in 0..s.bays {
                let (a, b) = (w * i as f64 / s.bays as f64 + 0.004, w * (i + 1) as f64 / s.bays as f64 - 0.004);
                m.cube(mat, a - 0.004, 0.0, 0.0, b + 0.004, d, h);
                front_panel(m, s, mat, a, 0.008, b, h - 0.008, d, s.panel, look);
                pull(m, s, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, d + s.panel, 0.08, 0.1);
            }
            m.cube(s.trim, 0.0, 0.0, -0.025, w, d * 0.86, 0.0);
            m.lathe(Mat::Lamp, w * 0.5, d * 0.5, &[(w * 0.44, -0.022), (w * 0.44, -0.004)], 6, 0.0, TAU, 2);
        }
        22 => {
            // A tall unit: a larder, or a housing for an oven.
            carcase(m, s, f, mat, w, d, h, 0.12);
            let split = if s.mark == 22 && s.bays > 1 { 0.5 } else { 1.0 };
            let n = most(1, s.bays);
            for i in 0..n {
                let (a, b) = (lerp(t, w - t, i as f64 / n as f64), lerp(t, w - t, (i + 1) as f64 / n as f64));
                front_panel(m, s, mat, a + 0.004, 0.14, b - 0.004, h * split - 0.01, d, s.panel, look);
                pull(m, s, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, d + s.panel, h * split * 0.6, 0.1);
                if split < 1.0 {
                    front_panel(m, s, mat, a + 0.004, h * split + 0.01, b - 0.004, h - 0.02, d, s.panel, look);
                    pull(m, s, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, d + s.panel, h * split + 0.1, 0.1);
                }
            }
        }
        _ => {
            // A plain case with a front and a top: filing, laundry, the rest.
            carcase(m, s, f, mat, w, d, h - t, plinth);
            let n = most(1, s.tiers);
            for k in 0..n {
                let (z0, z1) = (lerp(plinth + t, h - t * 2.0, k as f64 / n as f64), lerp(plinth + t, h - t * 2.0, (k + 1) as f64 / n as f64));
                drawer(m, s, mat, t + 0.005, w - t - 0.005, z0 + 0.005, z1 - 0.005, d, look);
            }
            slab_top(m, mat, f, 0.0, 0.0, w, d, h, t);
        }
    }
    // A shelf unit tall enough to tip is held back to the wall.
    if h > 1.3 && d < h * 0.45 {
        m.el(Kind::Furniture, "wall bracket");
        for x in [w * 0.2, w * 0.8] {
            m.cube(s.metal, x - 0.02, -0.02, h - 0.1, x + 0.02, 0.0, h - 0.04);
        }
        m.el(Kind::Furniture, SORTS[s.sort].name);
    }
}

// ---------------------------------------------------------------- fittings

/// A tap: a spout over a basin or a sink, of the family the look carries.
fn tap(m: &mut Model, s: &Spec, x: f64, y: f64, z: f64, h: f64) {
    let mt = if s.rich > 0.6 { Mat::Gold } else { Mat::Chrome };
    match s.mark % 4 {
        0 => {
            // A single lever on a round base.
            m.lathe(mt, x, y, &[(0.026, z), (0.026, z + 0.012), (0.016, z + 0.02), (0.016, z + h * 0.6)], 12, 0.0, TAU, 2);
            let n = 6;
            for k in 0..n {
                let a = PI * 0.5 * k as f64 / n as f64;
                let b = PI * 0.5 * (k + 1) as f64 / n as f64;
                m.bar(
                    mt,
                    p3(x, y + h * 0.3 * sin(a), z + h * 0.6 + h * 0.3 * (1.0 - cos(a))),
                    p3(x, y + h * 0.3 * sin(b), z + h * 0.6 + h * 0.3 * (1.0 - cos(b))),
                    0.03,
                    0.03,
                );
            }
            m.cube(mt, x - 0.012, y - 0.07, z + h * 0.52, x + 0.012, y + 0.01, z + h * 0.56);
        }
        1 => {
            // Two handles and a spout between them.
            for e in [-0.07, 0.07] {
                m.lathe(mt, x + e, y, &[(0.022, z), (0.024, z + 0.03), (0.012, z + 0.05), (0.03, z + 0.07), (0.03, z + 0.082)], 10, 0.0, TAU, 1);
            }
            m.lathe(mt, x, y, &[(0.024, z), (0.018, z + h * 0.5)], 10, 0.0, TAU, 2);
            m.bar(mt, p3(x, y, z + h * 0.5), p3(x, y + h * 0.42, z + h * 0.5), 0.022, 0.022);
            m.lathe(mt, x, y + h * 0.42, &[(0.012, z + h * 0.5), (0.012, z + h * 0.42)], 8, 0.0, TAU, 2);
        }
        2 => {
            // A tall bridge tap, as over a deep sink.
            m.lathe(mt, x, y, &[(0.03, z), (0.02, z + 0.06), (0.02, z + h)], 12, 0.0, TAU, 2);
            m.bar(mt, p3(x, y, z + h), p3(x, y + h * 0.36, z + h), 0.03, 0.03);
            m.bar(mt, p3(x, y + h * 0.36, z + h), p3(x, y + h * 0.36, z + h * 0.78), 0.022, 0.022);
            m.cube(mt, x - 0.055, y - 0.012, z + h * 0.62, x + 0.055, y + 0.012, z + h * 0.66);
        }
        _ => {
            // A wall spout over the bowl.
            m.cube(mt, x - 0.03, y, z + h * 0.7, x + 0.03, y + 0.04, z + h * 0.82);
            m.bar(mt, p3(x, y + 0.04, z + h * 0.76), p3(x, y + h * 0.5, z + h * 0.7), 0.026, 0.026);
            for e in [-0.085, 0.085] {
                m.lathe(mt, x + e, y + 0.02, &[(0.02, z + h * 0.76), (0.02, z + h * 0.76)], 8, 0.0, TAU, 2);
                m.bar(mt, p3(x + e, y + 0.02, z + h * 0.76), p3(x + e, y + 0.09, z + h * 0.76), 0.02, 0.02);
            }
        }
    }
}

/// A bowl sunk into a top: the rim, the sides and the waste.
fn bowl(m: &mut Model, mat: Mat, x: f64, y: f64, z: f64, rx: f64, ry: f64, deep: f64, round: bool) {
    if round {
        m.lathe(mat, x, y, &[(rx, z), (rx, z - deep * 0.15), (rx * 0.88, z - deep * 0.8), (rx * 0.3, z - deep), (0.0, z - deep)], 20, 0.0, TAU, 1);
    } else {
        let n = 5;
        let mut g: Vec<Vec<V3>> = Vec::new();
        for j in 0..n {
            let t = j as f64 / (n - 1) as f64;
            let k = lerp(1.0, 0.82, smooth(t));
            let zz = z - deep * t;
            g.push(vec![
                p3(x - rx * k, y - ry * k, zz),
                p3(x + rx * k, y - ry * k, zz),
                p3(x + rx * k, y + ry * k, zz),
                p3(x - rx * k, y + ry * k, zz),
                p3(x - rx * k, y - ry * k, zz),
            ]);
        }
        m.grid(mat, &g, false, 0);
        m.cube(mat, x - rx * 0.82, y - ry * 0.82, z - deep - 0.004, x + rx * 0.82, y + ry * 0.82, z - deep);
    }
    m.lathe(Mat::Chrome, x, y, &[(0.0, z - deep + 0.002), (0.022, z - deep + 0.004), (0.022, z - deep + 0.008)], 10, 0.0, TAU, 1);
}

fn draw_fitting(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, d, h) = (s.w, s.d, s.h);
    let white = Mat::Ceramic;
    let steel = Mat::Chrome;
    match id {
        "sink-unit" => {
            m.cube(Mat::Worktop, 0.0, 0.0, h - 0.04, w, d, h);
            for i in 0..s.bays {
                let bw = w / s.bays as f64;
                bowl(m, steel, bw * (i as f64 + 0.5), d * 0.52, h - 0.04, bw * 0.38, d * 0.3, 0.17, false);
            }
            tap(m, s, w * 0.5, 0.11, h, 0.3);
            // A drainer grooved into the top.
            if s.bays == 1 && w > 0.7 {
                for k in 0..5 {
                    let x = lerp(w * 0.78, w * 0.96, k as f64 / 4.0);
                    m.cube(steel, x, d * 0.25, h - 0.006, x + 0.01, d * 0.8, h - 0.002);
                }
            }
        }
        "hob" => {
            m.cube(Mat::Screen, 0.0, 0.0, h - 0.012, w, d, h);
            m.cube(steel, -0.006, -0.006, h - 0.014, w + 0.006, d + 0.006, h - 0.006);
            let cols = if s.bays > 4 { 3 } else { 2 };
            let rows = if s.bays > 4 { 2 } else { 2 };
            for i in 0..cols {
                for j in 0..rows {
                    if i * rows + j >= s.bays {
                        continue;
                    }
                    let x = w * (i as f64 + 0.5) / cols as f64;
                    let y = d * (j as f64 + 0.5) / rows as f64;
                    let r = min(w / cols as f64, d / rows as f64) * 0.34;
                    if s.mark % 2 == 0 {
                        // Rings drawn on glass.
                        m.lathe(steel, x, y, &[(r, h + 0.001), (r * 0.94, h + 0.001)], 18, 0.0, TAU, 2);
                    } else {
                        // Cast pan supports over a gas burner.
                        for k in 0..4 {
                            let a = k as f64 / 4.0 * TAU + 0.4;
                            m.bar(Mat::DarkMetal, p3(x, y, h + 0.012), p3(x + r * cos(a), y + r * sin(a), h + 0.012), 0.016, 0.016);
                        }
                        m.lathe(Mat::DarkMetal, x, y, &[(r * 0.4, h), (r * 0.36, h + 0.016), (0.0, h + 0.02)], 12, 0.0, TAU, 1);
                    }
                }
            }
        }
        "oven" => {
            m.cube(Mat::DarkMetal, 0.0, 0.0, 0.0, w, d, h);
            for k in 0..s.bays {
                let (z0, z1) = (h * k as f64 / s.bays as f64 + 0.012, h * (k + 1) as f64 / s.bays as f64 - 0.012);
                m.cube(steel, 0.01, d, z0, w - 0.01, d + 0.02, z1);
                m.cube(Mat::Screen, 0.05, d + 0.02, z0 + 0.06, w - 0.05, d + 0.024, z1 - 0.1);
                m.cube(steel, 0.05, d + 0.02, z1 - 0.07, w - 0.05, d + 0.05, z1 - 0.05);
                for e in [0.07, 0.13] {
                    m.lathe(steel, e, d + 0.02, &[(0.014, z1 - 0.055), (0.014, z1 - 0.03)], 10, 0.0, TAU, 2);
                }
            }
        }
        "hood" => {
            match s.mark % 3 {
                0 => {
                    // A chimney hood: a canopy and a flue up to the ceiling.
                    let n = 5;
                    let mut g: Vec<Vec<V3>> = Vec::new();
                    for j in 0..n {
                        let t = j as f64 / (n - 1) as f64;
                        let k = lerp(1.0, 0.3, t);
                        g.push(vec![
                            p3(w * 0.5 - w * 0.5 * k, d * 0.5 - d * 0.5 * k, t * h * 0.5),
                            p3(w * 0.5 + w * 0.5 * k, d * 0.5 - d * 0.5 * k, t * h * 0.5),
                            p3(w * 0.5 + w * 0.5 * k, d * 0.5 + d * 0.5 * k, t * h * 0.5),
                            p3(w * 0.5 - w * 0.5 * k, d * 0.5 + d * 0.5 * k, t * h * 0.5),
                            p3(w * 0.5 - w * 0.5 * k, d * 0.5 - d * 0.5 * k, t * h * 0.5),
                        ]);
                    }
                    m.grid(steel, &g, false, 0);
                    m.cube(steel, w * 0.35, d * 0.35, h * 0.5, w * 0.65, d * 0.65, h);
                }
                1 => {
                    // A flat box hood under a wall unit.
                    m.cube(steel, 0.0, 0.0, h - min(h, 0.12), w, d, h);
                    m.cube(Mat::Screen, 0.02, 0.02, h - min(h, 0.12), w - 0.02, d - 0.02, h - min(h, 0.12) + 0.006);
                }
                _ => {
                    // An island hood: a flat shade on two rods.
                    m.cube(steel, 0.0, 0.0, h - 0.1, w, d, h - 0.04);
                    for x in [w * 0.2, w * 0.8] {
                        m.lathe(steel, x, d * 0.5, &[(0.014, h - 0.04), (0.014, h)], 8, 0.0, TAU, 2);
                    }
                }
            }
            m.lathe(Mat::Lamp, w * 0.5, d * 0.5, &[(w * 0.2, 0.002), (w * 0.2, 0.008)], 10, 0.0, TAU, 2);
        }
        "fridge" => {
            m.cube(steel, 0.0, 0.0, 0.0, w, d, h);
            m.cube(Mat::DarkMetal, 0.02, 0.0, 0.0, w - 0.02, d, 0.05);
            for i in 0..s.bays {
                let (a, b) = (w * i as f64 / s.bays as f64 + 0.006, w * (i + 1) as f64 / s.bays as f64 - 0.006);
                let split = if s.bays == 1 { h * 0.72 } else { h };
                m.cube(steel, a, d, 0.05, b, d + 0.02, split - 0.006);
                m.cube(steel, if i == 0 { b - 0.03 } else { a + 0.012 }, d + 0.02, split * 0.45, if i == 0 { b - 0.012 } else { a + 0.03 }, d + 0.045, split * 0.8);
                if s.bays == 1 {
                    m.cube(steel, a, d, split + 0.006, b, d + 0.02, h - 0.006);
                    m.cube(steel, b - 0.03, d + 0.02, split + 0.07, b - 0.012, d + 0.045, split + 0.2);
                }
            }
        }
        "dishwasher" | "washing-machine" | "tumble-dryer" => {
            m.cube(steel, 0.0, 0.0, 0.0, w, d, h);
            if s.mark == 0 {
                m.cube(steel, 0.006, d, 0.04, w - 0.006, d + 0.018, h - 0.07);
                m.cube(Mat::DarkMetal, 0.02, d + 0.018, h - 0.065, w - 0.02, d + 0.04, h - 0.02);
            } else {
                m.lathe(Mat::Glass, w * 0.5, d, &[(0.0, h * 0.46), (w * 0.3, h * 0.46), (w * 0.3, h * 0.46)], 20, 0.0, TAU, 1);
                m.lathe(Mat::DarkMetal, w * 0.5, d, &[(w * 0.3, h * 0.46), (w * 0.34, h * 0.46)], 22, 0.0, TAU, 2);
                m.lathe(Mat::Glass, w * 0.5, d + 0.03, &[(w * 0.26, h * 0.46), (0.0, h * 0.46)], 20, 0.0, TAU, 1);
                m.cube(Mat::Screen, 0.06, d, h - 0.1, w - 0.06, d + 0.004, h - 0.04);
                for e in [0.1, w - 0.1] {
                    m.lathe(Mat::DarkMetal, e, d + 0.004, &[(0.018, h - 0.075), (0.018, h - 0.06)], 10, 0.0, TAU, 2);
                }
            }
        }
        "microwave" => {
            m.cube(Mat::DarkMetal, 0.0, 0.0, 0.0, w, d, h);
            m.cube(Mat::Screen, 0.012, d, 0.012, w * 0.7, d + 0.012, h - 0.012);
            m.cube(steel, w * 0.72, d, 0.03, w - 0.014, d + 0.012, h - 0.03);
        }
        "basin" => {
            match s.mark % 4 {
                0 => {
                    // A pedestal basin.
                    m.lathe(white, w * 0.5, d * 0.55, &[(w * 0.18, 0.0), (w * 0.2, 0.03), (w * 0.12, h * 0.4), (w * 0.16, h - 0.1)], 16, 0.0, TAU, 1);
                    bowl(m, white, w * 0.5, d * 0.55, h, w * 0.46, d * 0.4, 0.17, false);
                    m.cube(white, 0.0, 0.0, h - 0.06, w, d, h);
                }
                1 => {
                    // A counter basin, a bowl standing on a shelf.
                    m.cube(if s.rich > 0.5 { f.stone } else { white }, 0.0, 0.0, h - 0.12, w, d, h - 0.08);
                    for x in [0.02, w - 0.06] {
                        m.cube(Mat::Chrome, x, d * 0.2, 0.0, x + 0.04, d * 0.3, h - 0.12);
                    }
                    bowl(m, white, w * 0.5, d * 0.55, h, min(w, d) * 0.34, min(w, d) * 0.34, 0.13, true);
                    m.lathe(white, w * 0.5, d * 0.55, &[(min(w, d) * 0.36, h - 0.08), (min(w, d) * 0.36, h)], 20, 0.0, TAU, 2);
                }
                2 => {
                    // A wall hung basin with a bottle trap under it.
                    m.cube(white, 0.0, 0.0, h - 0.17, w, d, h);
                    bowl(m, white, w * 0.5, d * 0.55, h - 0.01, w * 0.42, d * 0.36, 0.13, false);
                    m.lathe(Mat::Chrome, w * 0.5, d * 0.55, &[(0.03, h - 0.17), (0.03, h - 0.33)], 10, 0.0, TAU, 2);
                }
                _ => {
                    // A narrow cloakroom basin in a corner.
                    m.cube(white, 0.0, 0.0, h - 0.12, w, d, h);
                    bowl(m, white, w * 0.5, d * 0.6, h, w * 0.4, d * 0.32, 0.11, false);
                }
            }
            tap(m, s, w * 0.5, d * 0.12, h, 0.24);
        }
        "vanity" => {
            let kick = 0.1;
            m.cube(s.trim, 0.03, 0.04, 0.0, w - 0.03, d, kick);
            m.cube(f.wood, 0.0, 0.0, kick, w, d, h - 0.06);
            for i in 0..s.bays {
                let (a, b) = (w * i as f64 / s.bays as f64 + 0.005, w * (i + 1) as f64 / s.bays as f64 - 0.005);
                if s.tiers > 1 {
                    for k in 0..2 {
                        let (z0, z1) = (kick + 0.01 + k as f64 * (h - kick - 0.1) / 2.0, kick + 0.01 + (k + 1) as f64 * (h - kick - 0.1) / 2.0);
                        drawer(m, s, f.wood, a, b, z0, z1 - 0.008, d, look);
                    }
                } else {
                    front_panel(m, s, f.wood, a, kick + 0.012, b, h - 0.08, d, s.panel, look);
                    pull(m, s, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, d + s.panel, h * 0.62, 0.1);
                }
            }
            m.cube(if s.rich > 0.5 { f.stone } else { Mat::Worktop }, -0.008, 0.0, h - 0.06, w + 0.008, d + 0.012, h);
            bowl(m, white, w * 0.5, d * 0.56, h, min(w * 0.36, 0.22), min(d * 0.3, 0.17), 0.14, w < 0.7);
            tap(m, s, w * 0.5, 0.1, h, 0.26);
            // A mirror over it, within reach of a standing eye.
            m.cube(Mat::Mirror, w * 0.1, 0.004, h + 0.22, w * 0.9, 0.012, h + 0.22 + min(0.9, w));
            m.cube(f.wood, w * 0.1 - 0.02, 0.0, h + 0.2, w * 0.9 + 0.02, 0.014, h + 0.22);
        }
        "bath" => {
            match s.mark % 3 {
                0 => {
                    // A bath panelled in on three sides.
                    m.cube(white, 0.0, 0.0, 0.0, w, d, h);
                    bowl(m, white, w * 0.5, d * 0.5, h, w * 0.42, d * 0.44, min(h - 0.08, 0.4), false);
                    tap(m, s, w * 0.5, 0.1, h, 0.2);
                }
                1 => {
                    // A roll top on four feet.
                    let r = min(w, d * 0.42) * 0.5;
                    m.lathe(white, w * 0.5, d * 0.5, &[(0.0, 0.14), (w * 0.3, 0.14), (w * 0.4, 0.2)], 18, 0.0, TAU, 1);
                    let n = 9;
                    let mut g: Vec<Vec<V3>> = Vec::new();
                    for j in 0..n {
                        let t = j as f64 / (n - 1) as f64;
                        let a = PI * t;
                        let yy = d * 0.5 - (d * 0.5 - 0.02) * cos(a);
                        let k = sin(a) * 0.4 + 0.6;
                        g.push(vec![
                            p3(w * 0.5 - w * 0.5 * k, yy, 0.18),
                            p3(w * 0.5 - w * 0.5 * k, yy, h - 0.03),
                            p3(w * 0.5 - w * 0.46 * k, yy, h),
                            p3(w * 0.5 + w * 0.46 * k, yy, h),
                            p3(w * 0.5 + w * 0.5 * k, yy, h - 0.03),
                            p3(w * 0.5 + w * 0.5 * k, yy, 0.18),
                        ]);
                    }
                    m.grid(white, &g, false, 1);
                    let _ = r;
                    for (x, y) in [(w * 0.16, d * 0.12), (w * 0.84, d * 0.12), (w * 0.16, d * 0.88), (w * 0.84, d * 0.88)] {
                        m.lathe(if s.rich > 0.6 { Mat::Gold } else { Mat::Bronze }, x, y, &[(0.045, 0.0), (0.03, 0.06), (0.05, 0.14), (0.04, 0.2)], 10, 0.0, TAU, 1);
                    }
                    tap(m, s, w * 0.5, 0.06, h, 0.22);
                }
                _ => {
                    // A bath set into a tiled surround.
                    m.cube(f.stone, 0.0, 0.0, 0.0, w, d, h);
                    bowl(m, white, w * 0.5, d * 0.5, h, w * 0.38, d * 0.4, min(h - 0.1, 0.38), false);
                    tap(m, s, w * 0.5, 0.14, h, 0.2);
                }
            }
            m.quad(Mat::Water, p3(w * 0.1, d * 0.08, h - 0.1), p3(w * 0.9, d * 0.08, h - 0.1), p3(w * 0.9, d * 0.92, h - 0.1), p3(w * 0.1, d * 0.92, h - 0.1));
        }
        "shower" => {
            // A tray, two glass screens and the fittings on the wall.
            m.cube(white, 0.0, 0.0, 0.0, w, d, 0.06);
            m.lathe(Mat::Chrome, w * 0.5, d * 0.5, &[(0.0, 0.058), (0.05, 0.062), (0.05, 0.066)], 14, 0.0, TAU, 1);
            m.cube(Mat::Glass, w - 0.012, 0.0, 0.06, w, d, h);
            if s.mark == 0 {
                m.cube(Mat::Glass, 0.0, d - 0.012, 0.06, w, d, h);
            }
            m.cube(Mat::Chrome, w - 0.016, 0.0, h - 0.016, w, d, h);
            m.lathe(Mat::Chrome, w * 0.5, 0.06, &[(0.014, 1.0), (0.014, h - 0.2)], 10, 0.0, TAU, 2);
            m.bar(Mat::Chrome, p3(w * 0.5, 0.06, h - 0.2), p3(w * 0.5, d * 0.36, h - 0.2), 0.024, 0.024);
            m.lathe(Mat::Chrome, w * 0.5, d * 0.36, &[(0.09, h - 0.22), (0.095, h - 0.235), (0.0, h - 0.24)], 18, 0.0, TAU, 1);
            m.cube(Mat::Chrome, w * 0.5 - 0.06, 0.06, 1.05, w * 0.5 + 0.06, 0.12, 1.2);
        }
        "toilet" => {
            // A pan, a seat and a cistern.
            m.lathe(white, w * 0.5, d * 0.62, &[(w * 0.3, 0.0), (w * 0.26, h * 0.3), (w * 0.4, h - 0.06), (w * 0.42, h - 0.02)], 18, 0.0, TAU, 1);
            m.lathe(white, w * 0.5, d * 0.62, &[(w * 0.42, h - 0.02), (w * 0.3, h - 0.06), (0.0, h - 0.1)], 18, 0.0, TAU, 1);
            m.lathe(Mat::Screen, w * 0.5, d * 0.62, &[(w * 0.28, h - 0.09), (w * 0.28, h - 0.085)], 18, 0.0, TAU, 2);
            m.lathe(s.trim, w * 0.5, d * 0.62, &[(w * 0.3, h), (w * 0.44, h), (w * 0.44, h + 0.018), (w * 0.3, h + 0.018)], 18, 0.0, TAU, 2);
            if s.mark == 0 {
                m.cube(white, 0.0, 0.0, h - 0.04, w, min(d * 0.32, 0.2), h + 0.4);
                m.lathe(Mat::Chrome, w * 0.5, min(d * 0.32, 0.2) * 0.5, &[(0.028, h + 0.4), (0.028, h + 0.41)], 12, 0.0, TAU, 2);
            } else {
                m.cube(Mat::Tile, 0.0, 0.0, 0.0, w, 0.09, h + 0.42);
                m.cube(Mat::Chrome, w * 0.5 - 0.08, 0.09, h + 0.25, w * 0.5 + 0.08, 0.098, h + 0.33);
            }
            // The seat, raised a little off the rim.
            m.lathe(s.trim, w * 0.5, d * 0.62, &[(w * 0.44, h + 0.02), (w * 0.44, h + 0.03)], 18, 0.0, TAU, 2);
        }
        "bidet" => {
            m.lathe(white, w * 0.5, d * 0.6, &[(w * 0.28, 0.0), (w * 0.24, h * 0.4), (w * 0.4, h - 0.04), (w * 0.42, h)], 16, 0.0, TAU, 1);
            bowl(m, white, w * 0.5, d * 0.6, h, w * 0.34, d * 0.3, 0.1, true);
            tap(m, s, w * 0.5, 0.08, h, 0.16);
        }
        "towel-rail" => {
            for x in [0.0, w - 0.03] {
                m.cube(Mat::Chrome, x, 0.0, 0.0, x + 0.03, d * 0.5, h);
            }
            for k in 0..s.tiers {
                let z = lerp(0.04, h - 0.04, k as f64 / most(1, s.tiers - 1) as f64);
                m.bar(Mat::Chrome, p3(0.015, d * 0.3, z), p3(w - 0.015, d * 0.3, z), 0.016, 0.016);
            }
            if s.mark % 2 == 0 {
                crate::furnish::drape(m, Mat::Linen, p3(w * 0.15, d * 0.55, h - 0.18), p3(w * 0.6, d * 0.55, h - 0.18), 0.5, 4, 0.02);
            }
        }
        "radiator" => {
            for i in 0..s.bays {
                let x = lerp(0.01, w - 0.04, i as f64 / most(1, s.bays - 1) as f64);
                m.lathe(s.body, x + 0.015, d * 0.5, &[(0.016, 0.03), (0.022, h * 0.1), (0.022, h * 0.9), (0.016, h)], 8, 0.0, TAU, 1);
            }
            m.cube(s.body, 0.0, d * 0.3, 0.0, w, d * 0.7, 0.035);
            m.cube(s.body, 0.0, d * 0.3, h - 0.035, w, d * 0.7, h);
            m.lathe(Mat::Chrome, 0.03, d * 0.5, &[(0.02, 0.0), (0.02, 0.03)], 8, 0.0, TAU, 2);
        }
        _ => {}
    }
    let _ = rng;
}

// ------------------------------------------------------------------- lamps

/// How far above the horizontal a shade hides the bright part of a lamp,
/// in degrees. The source sits `up` above the opening, whose half width is
/// `half`. Measured and reported against `thing.glare`.
fn shield(up: f64, half: f64) -> f64 {
    if half < 1e-6 {
        return 90.0;
    }
    angle(up, half) * 180.0 / PI
}

/// A shade with a real opening: the cone or drum of cloth, paper or metal
/// round a source that sits inside it. Gives the shielding angle.
fn shade(m: &mut Model, s: &Spec, cx: f64, cy: f64, zt: f64, top_r: f64, bot_r: f64, deep: f64, mat: Mat) -> f64 {
    let deep = max(deep, (bot_r * 0.2679 + 0.006) / 0.42);
    let n = 20;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for k in 0..2 {
        let (r, z) = if k == 0 { (top_r, zt) } else { (bot_r, zt - deep) };
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let a = i as f64 / n as f64 * TAU;
            // A pleated shade swells a little between its folds.
            let swell = if s.mark % 3 == 1 { 1.0 + 0.035 * sin(a * n as f64 * 0.5) } else { 1.0 };
            row.push(p3(cx + r * swell * cos(a), cy + r * swell * sin(a), z));
        }
        g.push(row);
    }
    m.grid(mat, &g, true, if s.mark % 3 == 1 { 2 } else { 1 });
    // The source sits up inside the shade, far enough that a standing eye
    // does not look into it. tan 15 degrees is 0.2679, so the lamp is set at
    // least that share of the opening radius above the opening.
    let up = limit(max(bot_r * 0.2679 + 0.006, deep * 0.42), deep * 0.2, deep * 0.9);
    m.lathe(Mat::Lamp, cx, cy, &[(0.0, zt - deep + up + 0.03), (min(bot_r, top_r) * 0.42, zt - deep + up), (0.0, zt - deep + up - 0.03)], 12, 0.0, TAU, 1);
    shield(up, bot_r)
}

fn draw_lamp(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, d, h) = (s.w, s.d, s.h);
    let (cx, cy) = (w / 2.0, d / 2.0);
    let mt = s.metal;
    let mut cut = 90.0;
    match id {
        "pendant" => {
            // Hung from the ceiling: the box drawn from the top of its flex
            // down, so z = h is the ceiling and z = 0 the lowest point.
            m.lathe(mt, cx, cy, &[(0.045, h), (0.045, h - 0.016), (0.008, h - 0.02)], 10, 0.0, TAU, 1);
            match s.mark % 6 {
                0 => {
                    // A drum of cloth.
                    m.bar(mt, p3(cx, cy, h - 0.02), p3(cx, cy, s.h - 0.02), 0.008, 0.008);
                    cut = shade(m, s, cx, cy, h - 0.02, w * 0.5, w * 0.5, h * 0.55, Mat::Lamp);
                }
                1 => {
                    // A cone of metal.
                    m.bar(mt, p3(cx, cy, h - 0.02), p3(cx, cy, h * 0.55), 0.008, 0.008);
                    cut = shade(m, s, cx, cy, h * 0.55, w * 0.1, w * 0.5, h * 0.5, mt);
                }
                2 => {
                    // A globe of glass.
                    let r = min(w, h) * 0.5;
                    m.bar(mt, p3(cx, cy, h - 0.02), p3(cx, cy, r * 2.0), 0.008, 0.008);
                    let n = 12;
                    let mut g: Vec<Vec<V3>> = Vec::new();
                    for j in 0..n {
                        let a = PI * j as f64 / (n - 1) as f64;
                        let mut row = Vec::new();
                        for i in 0..21 {
                            let b = i as f64 / 20.0 * TAU;
                            row.push(p3(cx + r * sin(a) * cos(b), cy + r * sin(a) * sin(b), r - r * cos(a)));
                        }
                        g.push(row);
                    }
                    m.grid(Mat::Glass, &g, true, 1);
                    m.lathe(Mat::Lamp, cx, cy, &[(0.0, r + 0.04), (r * 0.4, r), (0.0, r - 0.04)], 12, 0.0, TAU, 1);
                    // Frosted glass spreads the light over the whole globe,
                    // so there is no bright opening to shield.
                }
                3 => {
                    // A cluster of small shades at different drops.
                    for k in 0..s.bays {
                        let a = k as f64 / s.bays as f64 * TAU;
                        let rr = if s.bays == 1 { 0.0 } else { w * 0.3 };
                        let drop = h * lerp(0.3, 0.85, (k as f64 + 0.5) / s.bays as f64);
                        let (px, py) = (cx + rr * cos(a), cy + rr * sin(a));
                        m.bar(mt, p3(px, py, h - 0.02), p3(px, py, h - drop), 0.006, 0.006);
                        cut = min(cut, shade(m, s, px, py, h - drop, w * 0.14, w * 0.2, h * 0.14, mt));
                    }
                }
                4 => {
                    // A rise and fall lamp with a wide reflector.
                    m.bar(mt, p3(cx, cy, h), p3(cx, cy, h * 0.42), 0.007, 0.007);
                    cut = shade(m, s, cx, cy, h * 0.42, w * 0.16, w * 0.5, h * 0.38, if s.rich > 0.6 { Mat::Gold } else { mt });
                    m.lathe(mt, cx, cy, &[(w * 0.5, h * 0.42 - h * 0.38), (w * 0.47, h * 0.42 - h * 0.38 - 0.012)], 20, 0.0, TAU, 2);
                }
                _ => {
                    // A lantern: a frame of bars with glass between them.
                    let r = w * 0.5;
                    let n = if olden(look) { 6 } else { 4 };
                    for k in 0..n {
                        let a = k as f64 / n as f64 * TAU;
                        let b = (k + 1) as f64 / n as f64 * TAU;
                        m.bar(mt, p3(cx + r * cos(a), cy + r * sin(a), h * 0.2), p3(cx + r * cos(a), cy + r * sin(a), h * 0.85), 0.014, 0.014);
                        m.quad(
                            Mat::Glass,
                            p3(cx + r * cos(a), cy + r * sin(a), h * 0.2),
                            p3(cx + r * cos(b), cy + r * sin(b), h * 0.2),
                            p3(cx + r * cos(b), cy + r * sin(b), h * 0.85),
                            p3(cx + r * cos(a), cy + r * sin(a), h * 0.85),
                        );
                    }
                    m.lathe(mt, cx, cy, &[(r * 1.08, h * 0.2), (r * 1.08, h * 0.16), (r * 0.6, h * 0.12), (0.0, h * 0.1)], n * 2, 0.0, TAU, 1);
                    m.lathe(mt, cx, cy, &[(r * 1.08, h * 0.85), (r * 0.8, h * 0.96), (0.0, h)], n * 2, 0.0, TAU, 1);
                    m.bar(mt, p3(cx, cy, h), p3(cx, cy, h), 0.008, 0.008);
                    decor::candle(m, cx, cy, h * 0.24, h * 0.3, Mat::Linen);
                }
            }
        }
        "chandelier" => {
            // A stem, tiers of arms, and a light on each arm.
            m.lathe(mt, cx, cy, &[(0.018, h), (0.03, h - 0.1), (0.022, h - 0.2)], 10, 0.0, TAU, 1);
            let body = min(w, h) * 0.2;
            m.lathe(mt, cx, cy, &[(0.02, h - 0.2), (body, h - 0.3), (body * 1.1, h * 0.5), (body * 0.6, h * 0.3), (0.0, h * 0.2)], 14, 0.0, TAU, 1);
            for tier in 0..s.tiers {
                let tv = if s.tiers == 1 { 0.0 } else { tier as f64 / (s.tiers - 1) as f64 };
                let arms = most(3, s.bays - 2 * tier);
                let reach = w * 0.5 * lerp(1.0, 0.55, tv);
                let z = h * lerp(0.42, 0.72, tv);
                for k in 0..arms {
                    let a = k as f64 / arms as f64 * TAU + tv * 0.4;
                    let (px, py) = (cx + reach * cos(a), cy + reach * sin(a));
                    // A scrolled arm, swept out and up.
                    let n = 7;
                    for q in 0..n {
                        let (t0, t1) = (q as f64 / n as f64, (q + 1) as f64 / n as f64);
                        let at = |t: f64| p3(cx + reach * t * cos(a), cy + reach * t * sin(a), z - 0.12 * sin(t * PI) + 0.1 * t * t);
                        m.bar(mt, at(t0), at(t1), 0.018, 0.018);
                    }
                    let zz = z + 0.1;
                    if s.mark % 3 == 0 {
                        decor::candle(m, px, py, zz, 0.2, Mat::Linen);
                        m.lathe(mt, px, py, &[(0.04, zz - 0.01), (0.045, zz), (0.02, zz + 0.01)], 10, 0.0, TAU, 1);
                    } else {
                        cut = min(cut, shade(m, s, px, py, zz + 0.14, w * 0.08, w * 0.11, 0.13, Mat::Lamp));
                    }
                }
                if s.rich > 0.5 {
                    // Drops of glass hung between the arms.
                    for k in 0..arms * 2 {
                        let a = k as f64 / (arms * 2) as f64 * TAU + 0.2;
                        let (px, py) = (cx + reach * 0.78 * cos(a), cy + reach * 0.78 * sin(a));
                        for q in 0..3 {
                            m.lathe(Mat::Glass, px, py, &[(0.0, z - 0.04 - q as f64 * 0.07), (0.016, z - 0.07 - q as f64 * 0.07), (0.0, z - 0.1 - q as f64 * 0.07)], 6, 0.0, TAU, 1);
                        }
                    }
                }
            }
        }
        "floor-lamp" => {
            let base = min(w, d) * 0.5;
            match s.mark % 5 {
                0 => {
                    // A drum on a slim stem.
                    m.lathe(mt, cx, cy, &[(0.0, 0.0), (base, 0.012), (base * 0.9, 0.022), (0.016, 0.034), (0.016, h - w * 0.5)], 14, 0.0, TAU, 2);
                    cut = shade(m, s, cx, cy, h, w * 0.46, w * 0.5, w * 0.5, Mat::Lamp);
                }
                1 => {
                    // A cone on a tripod.
                    for k in 0..3 {
                        let a = k as f64 / 3.0 * TAU + 0.5;
                        m.bar(f.wood, p3(cx + base * cos(a), cy + base * sin(a), 0.0), p3(cx, cy, h * 0.62), 0.026, 0.026);
                    }
                    cut = shade(m, s, cx, cy, h, w * 0.26, w * 0.5, h * 0.3, Mat::Lamp);
                }
                2 => {
                    // An uplighter: the opening faces the ceiling.
                    m.lathe(mt, cx, cy, &[(0.0, 0.0), (base, 0.014), (0.018, 0.04), (0.018, h - 0.22)], 14, 0.0, TAU, 2);
                    m.lathe(mt, cx, cy, &[(0.04, h - 0.22), (w * 0.5, h), (w * 0.48, h - 0.01), (0.04, h - 0.23)], 20, 0.0, TAU, 1);
                    m.lathe(Mat::Lamp, cx, cy, &[(0.0, h - 0.1), (w * 0.2, h - 0.14), (0.0, h - 0.18)], 12, 0.0, TAU, 1);
                    cut = 90.0;
                }
                3 => {
                    // A reading lamp whose head bends over a chair.
                    m.lathe(mt, cx, cy, &[(0.0, 0.0), (base, 0.014), (0.016, 0.04), (0.016, h - 0.12)], 14, 0.0, TAU, 2);
                    m.bar(mt, p3(cx, cy, h - 0.12), p3(cx, cy + d * 0.5, h), 0.018, 0.018);
                    cut = shade(m, s, cx, cy + d * 0.5, h, w * 0.18, w * 0.3, 0.16, mt);
                }
                _ => {
                    // Three small shades up one stem.
                    m.lathe(mt, cx, cy, &[(0.0, 0.0), (base, 0.014), (0.018, 0.04), (0.018, h)], 14, 0.0, TAU, 2);
                    for k in 0..3 {
                        let z = lerp(h * 0.5, h - 0.05, k as f64 / 2.0);
                        let a = k as f64 * 2.1;
                        let reach = w * 0.42;
                        m.bar(mt, p3(cx, cy, z), p3(cx + reach * cos(a), cy + reach * sin(a), z + 0.04), 0.012, 0.012);
                        cut = min(cut, shade(m, s, cx + reach * cos(a), cy + reach * sin(a), z + 0.16, w * 0.1, w * 0.14, 0.12, Mat::Lamp));
                    }
                }
            }
        }
        "arc-lamp" => {
            // A heavy base and a long arc that reaches over a sofa.
            m.lathe(if s.rich > 0.5 { f.stone } else { mt }, cx, cy, &[(0.0, 0.0), (w * 0.5, 0.02), (w * 0.46, 0.05), (0.03, 0.07), (0.03, 0.1)], 18, 0.0, TAU, 1);
            let n = 14;
            let at = |t: f64| p3(cx, cy + (d - 0.2) * smooth(t), 0.1 + (h - 0.3) * sin(t * PI * 0.5));
            for k in 0..n {
                m.bar(mt, at(k as f64 / n as f64), at((k + 1) as f64 / n as f64), 0.022, 0.022);
            }
            let end = at(1.0);
            cut = shade(m, s, end.x, end.y, end.z, 0.12, 0.17, 0.2, mt);
        }
        "table-lamp" | "desk-lamp" => {
            if id == "desk-lamp" {
                // A jointed arm with a small head over the work.
                m.lathe(mt, cx, 0.09, &[(0.0, 0.0), (w * 0.5, 0.012), (w * 0.44, 0.022), (0.014, 0.03)], 12, 0.0, TAU, 1);
                m.bar(mt, p3(cx, 0.09, 0.03), p3(cx, 0.12, h), 0.016, 0.016);
                m.bar(mt, p3(cx, 0.12, h), p3(cx, d - 0.1, h - 0.07), 0.016, 0.016);
                cut = shade(m, s, cx, d - 0.1, h - 0.07, w * 0.3, w * 0.5, 0.11, mt);
            } else {
                match s.mark % 6 {
                    0 | 1 => {
                        // A turned stem with a shade of cloth.
                        m.lathe(
                            if s.rich > 0.55 { f.stone } else { mt },
                            cx,
                            cy,
                            &[(0.0, 0.0), (w * 0.3, 0.008), (w * 0.26, 0.03), (w * 0.12, 0.08), (w * 0.17, h * 0.42), (w * 0.08, h * 0.6)],
                            14,
                            0.0,
                            TAU,
                            1,
                        );
                        cut = shade(m, s, cx, cy, h, w * 0.37, w * 0.5, h * 0.4, Mat::Lamp);
                    }
                    2 => {
                        // A globe of glass on a ring.
                        let r = min(w, h * 0.7) * 0.5;
                        m.lathe(mt, cx, cy, &[(0.0, 0.0), (r * 0.8, 0.01), (r * 0.7, 0.02), (r * 0.5, h - r * 2.0)], 14, 0.0, TAU, 1);
                        let n = 10;
                        let mut g: Vec<Vec<V3>> = Vec::new();
                        for j in 0..n {
                            let a = PI * j as f64 / (n - 1) as f64;
                            let mut row = Vec::new();
                            for i in 0..19 {
                                let b = i as f64 / 18.0 * TAU;
                                row.push(p3(cx + r * sin(a) * cos(b), cy + r * sin(a) * sin(b), h - r - r * cos(a)));
                            }
                            g.push(row);
                        }
                        m.grid(Mat::Glass, &g, true, 1);
                        m.lathe(Mat::Lamp, cx, cy, &[(0.0, h - r + 0.03), (r * 0.4, h - r), (0.0, h - r - 0.03)], 10, 0.0, TAU, 1);
                    }
                    3 => {
                        // A cone of metal on a thin stem.
                        m.lathe(mt, cx, cy, &[(0.0, 0.0), (w * 0.3, 0.01), (0.012, 0.03), (0.012, h * 0.5)], 12, 0.0, TAU, 2);
                        m.bar(mt, p3(cx, cy, h * 0.5), p3(cx + w * 0.22, cy + d * 0.14, h - 0.04), 0.014, 0.014);
                        cut = shade(m, s, cx + w * 0.22, cy + d * 0.14, h, w * 0.1, w * 0.26, h * 0.26, mt);
                    }
                    4 => {
                        // A lamp of paper on a timber foot.
                        m.lathe(f.dark, cx, cy, &[(0.0, 0.0), (w * 0.26, 0.012), (0.014, 0.03), (0.014, h * 0.28)], 10, 0.0, TAU, 2);
                        let n = 9;
                        let mut g: Vec<Vec<V3>> = Vec::new();
                        for j in 0..n {
                            let t = j as f64 / (n - 1) as f64;
                            let rr = w * 0.5 * sin(PI * limit(0.18 + t * 0.7, 0.0, 1.0));
                            let mut row = Vec::new();
                            for i in 0..17 {
                                let b = i as f64 / 16.0 * TAU;
                                row.push(p3(cx + rr * cos(b), cy + rr * sin(b), lerp(h * 0.28, h, t)));
                            }
                            g.push(row);
                        }
                        m.grid(Mat::Lamp, &g, true, 1);
                    }
                    _ => {
                        // A block of stone with a tube of glass in it.
                        m.cube(f.stone, cx - w * 0.3, cy - d * 0.3, 0.0, cx + w * 0.3, cy + d * 0.3, h * 0.2);
                        m.lathe(Mat::Glass, cx, cy, &[(w * 0.16, h * 0.2), (w * 0.16, h)], 14, 0.0, TAU, 2);
                        m.lathe(Mat::Lamp, cx, cy, &[(w * 0.1, h * 0.26), (w * 0.1, h - 0.03)], 12, 0.0, TAU, 2);
                    }
                }
            }
        }
        "wall-lamp" => {
            // Fixed to the wall at y = 0, the light thrown up or down.
            match s.mark % 4 {
                0 => {
                    m.cube(mt, cx - 0.035, 0.0, h * 0.2, cx + 0.035, 0.03, h * 0.6);
                    m.bar(mt, p3(cx, 0.03, h * 0.4), p3(cx, d * 0.7, h * 0.5), 0.016, 0.016);
                    cut = shade(m, s, cx, d * 0.7, h, w * 0.3, w * 0.5, h * 0.45, Mat::Lamp);
                }
                1 => {
                    // A half bowl that throws the light up the wall.
                    let n = 10;
                    let mut g: Vec<Vec<V3>> = Vec::new();
                    for j in 0..n {
                        let t = j as f64 / (n - 1) as f64;
                        let mut row = Vec::new();
                        for i in 0..11 {
                            let a = PI * i as f64 / 10.0;
                            row.push(p3(cx + w * 0.5 * lerp(0.3, 1.0, t) * cos(a), d * lerp(0.1, 1.0, t) * sin(a), lerp(h * 0.2, h, smooth(t))));
                        }
                        g.push(row);
                    }
                    m.grid(if s.rich > 0.6 { Mat::Gold } else { Mat::Lamp }, &g, false, 1);
                    m.lathe(Mat::Lamp, cx, d * 0.4, &[(0.0, h * 0.6), (w * 0.18, h * 0.55), (0.0, h * 0.5)], 10, 0.0, TAU, 1);
                    cut = 90.0;
                }
                2 => {
                    // A reading light on a swing arm.
                    m.lathe(mt, cx, 0.02, &[(0.04, h * 0.4), (0.04, h * 0.55)], 10, 0.0, TAU, 2);
                    m.bar(mt, p3(cx, 0.03, h * 0.48), p3(cx, d * 0.8, h * 0.72), 0.014, 0.014);
                    cut = shade(m, s, cx, d * 0.8, h, w * 0.2, w * 0.4, h * 0.3, mt);
                }
                _ => {
                    // A sconce holding a candle, or a lamp shaped like one.
                    m.cube(f.wood, cx - w * 0.3, 0.0, 0.0, cx + w * 0.3, 0.03, h * 0.7);
                    m.bar(mt, p3(cx, 0.03, h * 0.3), p3(cx, d * 0.8, h * 0.45), 0.016, 0.016);
                    decor::candle(m, cx, d * 0.8, h * 0.45, h * 0.5, Mat::Linen);
                }
            }
        }
        "spot" => {
            m.lathe(mt, cx, cy, &[(w * 0.5, h), (w * 0.5, h * 0.3), (w * 0.42, 0.0)], 14, 0.0, TAU, 2);
            m.lathe(Mat::Lamp, cx, cy, &[(0.0, h * 0.5), (w * 0.3, h * 0.35), (0.0, h * 0.3)], 12, 0.0, TAU, 1);
            cut = shield(h * 0.3, w * 0.42);
        }
        "track-light" => {
            m.cube(mt, 0.0, 0.0, h - 0.04, w, d, h);
            for k in 0..s.bays {
                let x = w * (k as f64 + 0.5) / s.bays as f64;
                m.lathe(mt, x, d * 0.5, &[(0.014, h - 0.04), (0.014, h - 0.08)], 8, 0.0, TAU, 2);
                m.lathe(mt, x, d * 0.5, &[(0.035, h - 0.08), (0.045, h - 0.16), (0.04, h - 0.165)], 12, 0.0, TAU, 1);
                m.lathe(Mat::Lamp, x, d * 0.5, &[(0.0, h - 0.11), (0.026, h - 0.14), (0.0, h - 0.15)], 10, 0.0, TAU, 1);
            }
            cut = shield(0.045, 0.045);
        }
        "strip-light" => {
            m.cube(mt, 0.0, 0.0, h - 0.012, w, d, h);
            m.cube(Mat::Lamp, 0.004, 0.004, h - 0.018, w - 0.004, d - 0.004, h - 0.012);
            cut = 90.0;
        }
        "paper-lantern" => {
            // A sphere of ribs with paper over them.
            let r = w * 0.5;
            let n = most(5, s.bays);
            let mut g: Vec<Vec<V3>> = Vec::new();
            for j in 0..n {
                let a = PI * (0.08 + 0.84 * j as f64 / (n - 1) as f64);
                let mut row = Vec::new();
                for i in 0..19 {
                    let b = i as f64 / 18.0 * TAU;
                    row.push(p3(cx + r * sin(a) * cos(b), cy + r * sin(a) * sin(b), h * 0.5 - h * 0.5 * cos(a)));
                }
                g.push(row);
            }
            m.grid(Mat::Lamp, &g, true, 1);
            m.lathe(f.dark, cx, cy, &[(r * 0.3, h), (r * 0.26, h - 0.02)], 12, 0.0, TAU, 2);
        }
        "picture-light" => {
            m.cube(mt, cx - w * 0.5, 0.0, 0.0, cx + w * 0.5, 0.025, h);
            m.bar(mt, p3(cx, 0.025, h * 0.5), p3(cx, d * 0.6, h * 0.8), 0.014, 0.014);
            m.lathe(mt, cx, d * 0.6, &[(0.03, h * 0.8), (0.03, h)], 10, PI, TAU + PI, 2);
            m.cube(mt, cx - w * 0.46, d * 0.4, h * 0.8, cx + w * 0.46, d * 0.8, h);
            m.cube(Mat::Lamp, cx - w * 0.42, d * 0.45, h * 0.78, cx + w * 0.42, d * 0.75, h * 0.8);
            cut = 90.0;
        }
        _ => {}
    }
    // Only a lamp with a bright opening is measured. A candle, a frosted
    // globe and a paper lantern spread their light over a wide, dim surface
    // and have no opening to hide.
    if cut < 89.0 {
        m.check("thing.glare", cut, SHIELD, false);
    }
    let _ = rng;
}

// -------------------------------------------------- soft goods and small

fn draw_soft(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, d, h) = (s.w, s.d, s.h);
    match id {
        "rug" => {
            let (ground, border) = match look {
                Look::Modern | Look::Minimal | Look::Nordic | Look::MidCentury => (Mat::Rug, Mat::Linen),
                Look::Industrial | Look::HighTech => (Mat::Felt, Mat::Slate),
                Look::Japanese => (Mat::Tatami, Mat::DarkTimber),
                _ => (Mat::RedPaint, Mat::Gold),
            };
            let old = m.tint;
            m.tint = -8;
            if s.plan == 5 {
                m.lathe(ground, w / 2.0, d / 2.0, &[(0.0, 0.0), (w / 2.0, 0.0), (w / 2.0, 0.011), (0.0, 0.011)], 28, 0.0, TAU, 2);
                m.tint = 22;
                for k in 0..3 {
                    let r = w / 2.0 * lerp(0.35, 0.92, k as f64 / 2.0);
                    m.lathe(border, w / 2.0, d / 2.0, &[(r, 0.011), (r + 0.03, 0.011), (r + 0.03, 0.0135), (r, 0.0135)], 26, 0.0, TAU, 2);
                }
            } else {
                m.cube(ground, 0.0, 0.0, 0.0, w, d, 0.011);
                m.tint = 22;
                let e = limit(min(w, d) * 0.08, 0.05, 0.2);
                for (a, b) in [(e * 0.4, e * 0.7), (e, e * 1.3)] {
                    m.cube(border, a, a, 0.011, w - a, b, 0.0135);
                    m.cube(border, a, d - b, 0.011, w - a, d - a, 0.0135);
                    m.cube(border, a, a, 0.011, b, d - a, 0.0135);
                    m.cube(border, w - b, a, 0.011, w - a, d - a, 0.0135);
                }
                // A pattern inside the border, of the kind the look keeps.
                m.tint = 12;
                match s.mark {
                    0 => {}
                    1 => {
                        let n = max(2.0, (w / 0.4).floor()) as usize;
                        for i in 0..n {
                            if i % 2 == 0 {
                                m.cube(border, lerp(e * 1.6, w - e * 1.6, i as f64 / n as f64), e * 1.6, 0.0135, lerp(e * 1.6, w - e * 1.6, (i + 1) as f64 / n as f64), d - e * 1.6, 0.0145);
                            }
                        }
                    }
                    2 => {
                        for k in 0..3 {
                            let q = e * 1.8 + k as f64 * 0.07;
                            m.cube(border, q, q, 0.0135, w - q, d - q, 0.0145);
                            m.cube(ground, q + 0.035, q + 0.035, 0.0145, w - q - 0.035, d - q - 0.035, 0.0155);
                        }
                    }
                    3 => {
                        let n = max(3.0, (min(w, d) / 0.3).floor()) as usize;
                        for i in 0..n {
                            for j in 0..n {
                                if (i + j) % 2 == 0 {
                                    let x = lerp(e * 1.8, w - e * 1.8, i as f64 / n as f64);
                                    let y = lerp(e * 1.8, d - e * 1.8, j as f64 / n as f64);
                                    m.cube(border, x, y, 0.0135, x + (w - e * 3.6) / n as f64 * 0.7, y + (d - e * 3.6) / n as f64 * 0.7, 0.0145);
                                }
                            }
                        }
                    }
                    _ => {
                        // A medallion in the middle.
                        m.lathe(border, w / 2.0, d / 2.0, &[(min(w, d) * 0.2, 0.0135), (min(w, d) * 0.3, 0.0135), (min(w, d) * 0.3, 0.0145), (min(w, d) * 0.2, 0.0145)], 24, 0.0, TAU, 2);
                    }
                }
            }
            m.tint = old;
            // A fringe at each end, where the look keeps one.
            if classical(look) || olden(look) {
                for y in [0.0, d] {
                    let n = max(8.0, (w / 0.03).floor()) as usize;
                    for i in 0..n {
                        let x = w * (i as f64 + 0.5) / n as f64;
                        m.bar(Mat::Linen, p3(x, y, 0.006), p3(x, y + if y > 0.0 { 0.045 } else { -0.045 }, 0.004), 0.008, 0.008);
                    }
                }
            }
        }
        "curtain" => {
            // Two leaves gathered at the sides, on a pole or a track.
            let head = h;
            match s.mark % 3 {
                0 => {
                    m.lathe(s.metal, 0.0, d * 0.5, &[(0.016, head), (0.016, head)], 8, 0.0, TAU, 2);
                    m.bar(s.metal, p3(-0.04, d * 0.5, head), p3(w + 0.04, d * 0.5, head), 0.03, 0.03);
                    for x in [-0.05, w + 0.05] {
                        m.lathe(s.metal, x, d * 0.5, &[(0.0, head - 0.03), (0.03, head), (0.0, head + 0.03)], 10, 0.0, TAU, 1);
                    }
                }
                1 => {
                    // A pelmet board hiding the track.
                    m.cube(f.wood, -0.03, 0.0, head - 0.14, w + 0.03, d, head);
                }
                _ => {
                    m.cube(s.metal, 0.0, d * 0.4, head - 0.02, w, d * 0.6, head);
                }
            }
            for k in 0..2 {
                let (a, b) = if k == 0 { (0.0, w * 0.3) } else { (w * 0.7, w) };
                crate::furnish::drape(m, s.cloth, p3(a, d * 0.5, 0.02), p3(b, d * 0.5, 0.02), head - 0.06, most(3, s.bays / 3), 0.045);
            }
            // A sheer behind, which lets the light through.
            crate::furnish::drape(m, Mat::Linen, p3(0.0, d * 0.2, 0.05), p3(w, d * 0.2, 0.05), head - 0.1, most(5, s.bays), 0.015);
        }
        "blind" => {
            match s.mark % 3 {
                0 => {
                    // A roller blind, part way down.
                    m.lathe(s.metal, 0.0, d * 0.5, &[(0.022, h), (0.022, h)], 8, 0.0, TAU, 2);
                    m.bar(s.metal, p3(0.0, d * 0.5, h - 0.025), p3(w, d * 0.5, h - 0.025), 0.05, 0.05);
                    let drop = h * lerp(0.2, 0.75, (s.tiers % 5) as f64 / 4.0);
                    m.cube(s.cloth, 0.0, d * 0.45, h - 0.05 - drop, w, d * 0.5, h - 0.05);
                    m.cube(f.wood, 0.0, d * 0.42, h - 0.07 - drop, w, d * 0.53, h - 0.05 - drop);
                }
                1 => {
                    // A Roman blind, gathered in folds.
                    let folds = 4;
                    let drop = h * 0.4;
                    for k in 0..folds {
                        let z = h - 0.03 - k as f64 * drop / folds as f64;
                        m.cube(s.cloth, 0.0, d * 0.3, z - drop / folds as f64 * 0.8, w, d * 0.3 + 0.05 + 0.02 * (k % 2) as f64, z);
                    }
                    m.cube(f.wood, -0.02, d * 0.25, h - 0.04, w + 0.02, d * 0.45, h);
                }
                _ => {
                    // A venetian blind of slats.
                    m.cube(s.metal, 0.0, d * 0.3, h - 0.035, w, d * 0.6, h);
                    for k in 0..s.tiers {
                        let z = h - 0.05 - k as f64 * (h - 0.1) / s.tiers as f64;
                        m.cube(s.metal, 0.0, d * 0.32, z, w, d * 0.56, z + 0.004);
                    }
                    for x in [w * 0.15, w * 0.85] {
                        m.bar(s.metal, p3(x, d * 0.44, h - 0.035), p3(x, d * 0.44, h - 0.05 - (h - 0.1)), 0.004, 0.004);
                    }
                }
            }
        }
        _ => {
            // Cushions, a throw, and other soft things on their own.
            for i in 0..s.places {
                let x = i as f64 * 0.04;
                cushion(m, s, if i % 2 == 0 { s.cloth } else { Mat::Linen }, p3(x, 0.0, i as f64 * h * 0.3), p3(x + w - 0.04, d, i as f64 * h * 0.3 + h * 0.34), if i == 0 { 4 } else { 0 });
            }
        }
    }
    let _ = rng;
}

fn draw_small(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    let id = id_of(s);
    let (w, d, h) = (s.w, s.d, s.h);
    match id {
        "mirror" => {
            let fr = limit(min(w, h) * 0.07, 0.02, 0.09);
            let mat = if s.rich > 0.6 { Mat::Gold } else { f.wood };
            if s.plan == 5 {
                m.lathe(mat, w / 2.0, 0.02, &[(w / 2.0, 0.0), (w / 2.0, 0.0)], 2, 0.0, TAU, 2);
                let n = 28;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for k in 0..2 {
                    let r = w / 2.0 - fr * k as f64;
                    let mut row = Vec::new();
                    for i in 0..n + 1 {
                        let a = i as f64 / n as f64 * TAU;
                        row.push(p3(w / 2.0 + r * cos(a), d * 0.5, h / 2.0 + r * sin(a)));
                    }
                    g.push(row);
                }
                m.grid(mat, &g, true, 1);
                m.lathe(Mat::Mirror, w / 2.0, h / 2.0, &[(0.0, d * 0.5), (w / 2.0 - fr, d * 0.5)], n, 0.0, TAU, 1);
            } else {
                m.cube(mat, 0.0, 0.0, 0.0, w, d * 0.6, h);
                m.cube(Mat::Mirror, fr, d * 0.6, fr, w - fr, d * 0.6 + 0.004, h - fr);
                if s.rich > 0.5 {
                    m.cube(mat, fr * 0.4, d * 0.6, fr * 0.4, w - fr * 0.4, d * 0.75, h - fr * 0.4);
                    m.cube(Mat::Mirror, fr, d * 0.75, fr, w - fr, d * 0.76, h - fr);
                }
            }
        }
        "picture" => {
            let fr = limit(min(w, h) * 0.06, 0.012, 0.055);
            let mat = if s.rich > 0.6 && classical(look) { Mat::Gold } else { f.dark };
            m.cube(mat, 0.0, 0.0, 0.0, w, d * 0.7, h);
            let l = crate::kit::along(p2(0.0, d * 0.7), p2(w, d * 0.7));
            let sc = decor::scheme(look, "gallery", 20.0, 3.0, s.rich, rng);
            decor::canvas(m, &l, fr, w - fr, fr, h - fr, 0.004, s.mark % 7, rng);
            let _ = sc;
            if s.rich > 0.45 {
                m.cube(mat, fr * 0.5, d * 0.7, fr * 0.5, w - fr * 0.5, d * 0.78, h - fr * 0.5);
            }
        }
        "clock" => {
            let r = w / 2.0;
            match s.mark % 3 {
                0 => {
                    m.lathe(f.wood, r, d * 0.5, &[(r, 0.0), (r, 0.0)], 2, 0.0, TAU, 2);
                    let n = 26;
                    let mut g: Vec<Vec<V3>> = Vec::new();
                    for k in 0..3 {
                        let (rr, yy) = [(r, 0.0), (r, d * 0.7), (r * 0.86, d * 0.7)][k];
                        let mut row = Vec::new();
                        for i in 0..n + 1 {
                            let a = i as f64 / n as f64 * TAU;
                            row.push(p3(r + rr * cos(a), yy, r + rr * sin(a)));
                        }
                        g.push(row);
                    }
                    m.grid(f.wood, &g, true, 0);
                    m.lathe(Mat::Whitewash, r, r, &[(0.0, d * 0.68), (r * 0.86, d * 0.68)], n, 0.0, TAU, 1);
                }
                1 => {
                    m.cube(f.dark, 0.0, 0.0, 0.0, w, d * 0.7, h);
                    m.cube(Mat::Whitewash, 0.015, d * 0.7, 0.015, w - 0.015, d * 0.71, h - 0.015);
                }
                _ => {
                    m.lathe(s.metal, r, d * 0.5, &[(r, 0.0), (r, 0.0)], 2, 0.0, TAU, 2);
                    m.lathe(Mat::Whitewash, r, r, &[(0.0, d * 0.6), (r * 0.95, d * 0.6), (r, d * 0.5)], 24, 0.0, TAU, 1);
                }
            }
            // Marks round the dial and two hands.
            for k in 0..12 {
                let a = k as f64 / 12.0 * TAU;
                m.cube(Mat::Screen, r + r * 0.78 * cos(a) - 0.006, d * 0.7, r + r * 0.78 * sin(a) - 0.006, r + r * 0.78 * cos(a) + 0.006, d * 0.72, r + r * 0.78 * sin(a) + 0.006);
            }
            for (len, a) in [(r * 0.5, 1.1), (r * 0.72, 3.9)] {
                m.bar(Mat::Screen, p3(r, d * 0.72, r), p3(r + len * cos(a), d * 0.72, r + len * sin(a)), 0.008, 0.008);
            }
        }
        "television" => {
            m.cube(Mat::DarkMetal, 0.0, 0.0, h * 0.06, w, d, h);
            m.cube(Mat::Screen, 0.012, d, h * 0.072, w - 0.012, d + 0.003, h - 0.012);
            // A stand of two feet, or a bracket on the wall.
            if s.mark % 2 == 0 {
                for x in [w * 0.16, w * 0.84] {
                    m.cube(Mat::DarkMetal, x - 0.02, d * 0.2, 0.0, x + 0.02, d + 0.1, h * 0.06);
                }
            } else {
                m.cube(Mat::DarkMetal, w * 0.42, -0.04, h * 0.4, w * 0.58, 0.0, h * 0.6);
            }
        }
        "plant" => {
            crate::furnish::plant(m, f, w / 2.0, d / 2.0, 0.0, h, s.mark % 5);
            m.el(Kind::Furniture, "plant");
        }
        "planter" => {
            m.cube(f.wood, 0.0, 0.0, 0.0, w, d, h);
            m.cube(Mat::Earth, 0.03, 0.03, h - 0.04, w - 0.03, d - 0.03, h - 0.01);
            let n = max(2.0, (w / 0.3).floor()) as usize;
            for i in 0..n {
                crate::furnish::sprig(m, w * (i as f64 + 0.5) / n as f64, d * 0.5, h - 0.01, min(0.34, w / n as f64));
            }
        }
        "books" => {
            decor::books(m, 0.0, w, d * 0.3, 0.0, h, rng);
        }
        "tableware" => {
            decor::plates(m, 0.0, w * 0.5, d * 0.4, 0.0, rng);
            decor::vessel(m, w * 0.74, d * 0.5, 0.0, h, s.mark % 6, Mat::Ceramic);
        }
        "toys" => {
            for i in 0..9 {
                let x = w * limit(0.5 + noise(i as f64 * 1.3, 0.4, 7), 0.05, 0.9);
                let y = d * limit(0.5 + noise(i as f64 * 2.1, 1.7, 11), 0.05, 0.9);
                let k = [Mat::RedPaint, Mat::Crop, Mat::GlazedTile, Mat::SignBlue][i % 4];
                let q = h * 0.5;
                if i % 3 == 0 {
                    m.lathe(k, x, y, &[(0.0, 0.0), (q * 0.5, q * 0.4), (0.0, q)], 12, 0.0, TAU, 1);
                } else {
                    m.cube(k, x, y, 0.0, min(x + q, w), min(y + q, d), q);
                }
            }
        }
        "laundry-basket" => {
            if s.plan == 5 {
                let r = w / 2.0;
                m.lathe(Mat::Crop, r, d / 2.0, &[(r * 0.8, 0.0), (r, h * 0.2), (r, h * 0.92), (r * 0.98, h), (r * 0.9, h * 0.9)], 20, 0.0, TAU, 1);
                m.lathe(f.wood, r, d / 2.0, &[(r * 0.98, h), (r * 1.04, h * 1.0)], 20, 0.0, TAU, 2);
            } else {
                m.cube(s.cloth, 0.0, 0.0, 0.0, w, d, h);
                m.cube(s.metal, 0.0, 0.0, h - 0.02, w, d, h);
            }
        }
        "drying-rack" => {
            for x in [0.0, w - 0.025] {
                m.bar(s.metal, p3(x + 0.012, 0.02, 0.0), p3(x + 0.012, d * 0.4, h), 0.025, 0.025);
                m.bar(s.metal, p3(x + 0.012, d - 0.02, 0.0), p3(x + 0.012, d * 0.6, h), 0.025, 0.025);
            }
            for k in 0..s.tiers {
                let z = lerp(h * 0.3, h - 0.04, k as f64 / most(1, s.tiers - 1) as f64);
                let y = lerp(d * 0.4, d * 0.5, k as f64 / most(1, s.tiers - 1) as f64);
                m.bar(s.metal, p3(0.0, y, z), p3(w, y, z), 0.01, 0.01);
                if k % 2 == 0 {
                    crate::furnish::drape(m, Mat::Linen, p3(w * 0.15, y, z - 0.35), p3(w * 0.6, y, z - 0.35), 0.35, 3, 0.02);
                }
            }
        }
        "ironing-board" => {
            let n = 9;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for j in 0..n {
                let t = j as f64 / (n - 1) as f64;
                let k = if t > 0.8 { lerp(1.0, 0.3, (t - 0.8) / 0.2) } else { 1.0 };
                g.push(vec![
                    p3(w * 0.5 - w * 0.5 * k, d * t, h - 0.02),
                    p3(w * 0.5 + w * 0.5 * k, d * t, h - 0.02),
                ]);
            }
            m.grid(Mat::Linen, &g, false, 1);
            for (a, b) in [((w * 0.2, d * 0.2), (w * 0.8, d * 0.75)), ((w * 0.8, d * 0.2), (w * 0.2, d * 0.75))] {
                m.bar(s.metal, p3(a.0, a.1, h - 0.03), p3(b.0, b.1, 0.0), 0.02, 0.02);
            }
        }
        "parasol" => {
            let r = w / 2.0;
            m.lathe(s.metal, r, d / 2.0, &[(0.0, 0.0), (r * 0.22, 0.02), (r * 0.2, 0.05), (0.022, 0.07), (0.022, h)], 12, 0.0, TAU, 1);
            let n = s.bays;
            for k in 0..n {
                let (a, b) = (k as f64 / n as f64 * TAU, (k + 1) as f64 / n as f64 * TAU);
                m.tri(s.cloth, p3(r, d / 2.0, h), p3(r + r * cos(a), d / 2.0 + r * sin(a), h - r * 0.32), p3(r + r * cos(b), d / 2.0 + r * sin(b), h - r * 0.32));
                m.bar(s.metal, p3(r, d / 2.0, h - 0.02), p3(r + r * cos(a), d / 2.0 + r * sin(a), h - r * 0.32), 0.012, 0.012);
            }
        }
        "bin" => {
            let r = w / 2.0;
            m.lathe(s.metal, r, d / 2.0, &[(r * 0.84, 0.0), (r, h * 0.08), (r, h - 0.03), (r * 0.96, h - 0.02)], 18, 0.0, TAU, 1);
            m.lathe(s.metal, r, d / 2.0, &[(0.0, h), (r * 1.04, h - 0.02), (r * 1.04, h - 0.035)], 18, 0.0, TAU, 1);
            m.cube(s.metal, r - 0.02, d / 2.0 - r * 1.06, h * 0.1, r + 0.02, d / 2.0 - r * 0.9, h * 0.14);
        }
        "fan" => {
            let r = w / 2.0;
            m.lathe(s.metal, r, d / 2.0, &[(0.0, 0.0), (r * 0.8, 0.014), (0.022, 0.04), (0.022, h - r)], 12, 0.0, TAU, 1);
            for k in 0..4 {
                let a = k as f64 / 4.0 * TAU;
                m.tri(s.metal, p3(r, d / 2.0, h - r), p3(r + r * 0.8 * cos(a), d / 2.0, h - r + r * 0.8 * sin(a)), p3(r + r * 0.6 * cos(a + 0.8), d / 2.0 + 0.03, h - r + r * 0.6 * sin(a + 0.8)));
            }
            let n = 20;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for k in 0..2 {
                let y = d / 2.0 + if k == 0 { -r * 0.3 } else { r * 0.3 };
                let mut row = Vec::new();
                for i in 0..n + 1 {
                    let a = i as f64 / n as f64 * TAU;
                    row.push(p3(r + r * cos(a), y, h - r + r * sin(a)));
                }
                g.push(row);
            }
            m.grid(Mat::Chrome, &g, true, 1);
        }
        _ => {
            decor::vessel(m, w / 2.0, d / 2.0, 0.0, h, s.mark % 6, if s.rich > 0.6 { s.metal } else { Mat::Ceramic });
            if s.mark % 2 == 0 {
                crate::furnish::sprig(m, w / 2.0, d / 2.0, h, min(0.4, h * 0.7));
            }
        }
    }
}

// -------------------------------------------------------------- the draw

/// Measure a piece against the human limits before it is drawn, so that a
/// wrong size is reported and not hidden. The bounds are the ones named in
/// the rules: see rules.rs, topic "thing".
fn measure(m: &mut Model, s: &Spec) {
    let id = id_of(s);
    match SORTS[s.sort].family {
        SEAT => {
            if s.seat_z > 0.0 {
                if id == "bar-stool" {
                    // A stool at a 0.90 to 1.05 m counter sits 0.25 to 0.33 m
                    // under it, so the knees clear the worktop.
                    m.check("thing.stool", s.seat_z, 1.12, true);
                } else if id == "child-chair" || id == "high-chair" {
                    m.check("thing.child.seat", s.seat_z, 0.60, true);
                } else if s.plump > 0.45 {
                    // A soft seat sinks, so it starts lower.
                    m.check("thing.lounge.low", s.seat_z, LOUNGE_LOW, false);
                    m.check("thing.lounge.high", s.seat_z, SEAT_HIGH, true);
                } else {
                    m.check("thing.seat.low", s.seat_z, SEAT_LOW, false);
                    m.check("thing.seat.high", s.seat_z, SEAT_HIGH, true);
                }
            }
            if s.back_z > s.seat_z + 0.05 {
                // A back one leans on reaches at least to the shoulder blade.
                m.check("thing.back", s.back_z - s.seat_z, 0.30, false);
            }
            if s.arm != 0 && s.arm_z > s.seat_z {
                // An arm one rests on sits 0.17 to 0.28 m over the seat.
                m.check("thing.arm.low", s.arm_z - s.seat_z, 0.15, false);
                m.check("thing.arm.high", s.arm_z - s.seat_z, 0.32, true);
            }
        }
        TABLE => {
            if id == "standing-desk" {
                m.check("thing.stand.high", s.h, 1.25, true);
                m.check("thing.stand.low", s.h, 0.95, false);
            } else if id == "coffee-table" || id == "nest-tables" || id == "side-table" || id == "bedside-table" {
                // A low table is within reach of a seated hand.
                m.check("thing.low.top", s.h, 0.70, true);
            } else if id == "bar-table" {
                m.check("thing.bar.top", s.h, 1.15, true);
            } else if id == "play-table" {
                m.check("thing.child.top", s.h, 0.64, true);
            } else {
                m.check("thing.top.low", s.h, TABLE_LOW, false);
                m.check("thing.top.high", s.h, TABLE_HIGH, true);
                // Knee room under a table one sits at.
                m.check("thing.knee", s.h - 0.06, KNEE_HIGH, false);
            }
            if s.places > 0 {
                // Each diner needs his own share of the edge.
                let edge = if s.plan == 5 { PI * s.w } else { (s.w + s.d) * 2.0 };
                m.check("thing.elbow", edge / s.places as f64, SEAT_WIDE, false);
            }
        }
        BED => {
            if id != "cot" {
                m.check("thing.bed.long", s.d, 1.90, false);
                m.check("thing.bed.wide", s.w, 0.78, false);
                if s.mark != 2 && s.mark != 3 {
                    // The top of the mattress, which one sits on to dress.
                    m.check("thing.bed.low", s.seat_z, 0.38, false);
                    m.check("thing.bed.high", s.seat_z, 0.68, true);
                }
            } else {
                // EN 716-1 asks 0.50 m from the mattress to the rail top.
                m.check("thing.cot.guard", s.h - s.seat_z, 0.50, false);
            }
        }
        CASE => {
            if s.mark == 1 {
                // A hanging rail needs 1.00 m under it for a coat and 1.50 m
                // for a dress, and the rail must be reachable: 1.85 m or so.
                m.check("thing.rail.high", s.h * 0.74, 1.95, true);
                m.check("thing.rail.low", s.h * 0.74, 1.00, false);
            }
            if s.mark == 20 || s.mark == 23 {
                m.check("thing.worktop.low", s.h, WORK_LOW, false);
                m.check("thing.worktop.high", s.h, WORK_HIGH, true);
            }
            if s.mark == 21 {
                // The gap between worktop and wall units, so one can work.
                m.check("thing.splash", 1.33 - s.h, 0.45, false);
            }
            // The top shelf has to be reachable by a standing arm.
            if s.mark == 5 || s.mark == 7 {
                m.check("thing.reach", s.h, REACH, true);
            }
            // A tall case is deep enough, or held to the wall, not to tip.
            // EN 14749 tests storage stability by the method of EN 16122.
            if s.h > 1.30 {
                m.check("thing.tip", s.d, 0.28, false);
            }
        }
        FITTING => {
            if id == "basin" || id == "vanity" {
                m.check("thing.basin.low", s.h, 0.78, false);
                m.check("thing.basin.high", s.h, 0.95, true);
            }
            if id == "toilet" {
                m.check("thing.pan.low", s.h, 0.38, false);
                m.check("thing.pan.high", s.h, 0.48, true);
            }
            if id == "hob" || id == "sink-unit" {
                m.check("thing.worktop.low", s.h, WORK_LOW, false);
                m.check("thing.worktop.high", s.h, WORK_HIGH, true);
            }
        }
        _ => {}
    }
}

/// Draw one piece in its own box: x from 0 to w, y from 0 to d, z from 0 up,
/// the back at y = 0 and the front looking along +y. Nothing is drawn below
/// z = 0, so a piece set on a floor stands on it.
pub fn draw(m: &mut Model, s: &Spec, f: &Feel, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, SORTS[s.sort].name);
    measure(m, s);
    match SORTS[s.sort].family {
        SEAT => {
            let id = id_of(s);
            if s.plump > 0.45 {
                if id == "tub-chair" || id == "egg-chair" || id == "pouffe" {
                    draw_round_seat(m, s, f, look, rng);
                } else {
                    draw_lounge(m, s, f, look, rng);
                }
            } else if id == "bar-stool" || id == "stool" || id == "office-chair" {
                draw_round_seat(m, s, f, look, rng);
            } else {
                draw_hard(m, s, f, look, rng);
            }
        }
        TABLE => draw_table(m, s, f, look, rng),
        BED => draw_bed(m, s, f, look, rng),
        CASE => draw_case(m, s, f, look, rng),
        FITTING => draw_fitting(m, s, f, look, rng),
        LAMP => draw_lamp(m, s, f, look, rng),
        SOFT => draw_soft(m, s, f, look, rng),
        _ => draw_small(m, s, f, look, rng),
    }
}

/// Draw a piece whose back stands at a wall, turned so that it faces into
/// the room. `turn` is a quarter turn count: 0 faces +y, 1 faces -x, and so
/// on, as `Model::seat` counts them.
pub fn put(m: &mut Model, s: &Spec, f: &Feel, look: Look, x: f64, y: f64, z: f64, turn: u8, rng: &mut Rng) {
    let keep = m.seat(x, y, z, turn);
    draw(m, s, f, look, rng);
    m.frame = keep;
}

/// The box a piece wants on the floor once it is turned: width along x and
/// depth along y swap on an odd quarter turn.
pub fn foot(s: &Spec, turn: u8) -> (f64, f64) {
    if turn % 2 == 0 {
        (s.w, s.d)
    } else {
        (s.d, s.w)
    }
}

// --------------------------------------------------------- putting it down

/// The floor a piece covers, from its back left corner at (x, y) and the
/// quarter turn it is set at.
pub fn turned(x: f64, y: f64, w: f64, d: f64, turn: u8) -> [f64; 4] {
    match turn % 4 {
        0 => [x, y, x + w, y + d],
        1 => [x - d, y, x, y + w],
        2 => [x - w, y - d, x, y],
        _ => [x, y - w, x + d, y],
    }
}

/// Puts a piece at a place one has chosen, if the floor there is free, and
/// takes it away again if what was drawn does not fit after all.
pub fn at(m: &mut Model, room: &mut Room, s: &Spec, f: &Feel, look: Look, x: f64, y: f64, turn: u8, rng: &mut Rng) -> bool {
    let b = turned(x, y, s.w, s.d, turn);
    if !room.open(b) {
        return false;
    }
    room.bar_off(b);
    let k = m.mark();
    let keep = m.seat(x, y, room.z, turn);
    draw(m, s, f, look, rng);
    m.frame = keep;
    if room.settle(m, &k, 0.0, 0) {
        true
    } else {
        m.undo(&k);
        false
    }
}

/// Finds a stretch of wall for a piece and draws it there, looking again if
/// what was drawn turns out to stand in a door's way or in another piece.
pub fn at_wall(m: &mut Model, room: &mut Room, s: &Spec, f: &Feel, look: Look, front: f64, tall: bool, side: Side, rng: &mut Rng) -> bool {
    let mut done = false;
    for _ in 0..3 {
        match room.wall(s.w, s.d, front, tall, side) {
            Some((x, y, q)) => {
                let k = m.mark();
                let keep = m.seat(x, y, room.z, q);
                draw(m, s, f, look, rng);
                m.frame = keep;
                if room.settle(m, &k, front, q) {
                    done = true;
                    break;
                }
                m.undo(&k);
            }
            None => break,
        }
    }
    room.forget();
    done
}

/// Which kinds a room of this name can take, over and above what furnish.rs
/// already puts in it. Only pieces that stand on the floor: lamps on the
/// ceiling and things on the walls are hung elsewhere.
fn wanted(name: &str) -> &'static [&'static str] {
    let has = |w: &str| name.contains(w);
    if has("living") || has("sitting") || has("lounge") || has("drawing") || has("parlour") || has("salon") {
        &["armchair", "wing-chair", "tub-chair", "side-table", "console-table", "bookcase", "open-shelves", "plant", "floor-lamp", "pouffe", "nest-tables", "trunk", "cube-shelf"]
    } else if has("dining") || has("breakfast") {
        &["sideboard", "dresser", "display-cabinet", "wine-rack", "plant", "console-table", "chair"]
    } else if has("kitchen") {
        &["kitchen-tall", "pantry", "bar-stool", "microwave", "dishwasher", "bin", "wine-rack"]
    } else if has("bed") || has("nursery") {
        &["bedside-table", "chest-of-drawers", "tallboy", "wardrobe", "dressing-table", "armchair", "trunk", "laundry-basket", "mirror"]
    } else if has("child") || has("kid") || has("playroom") {
        &["toy-store", "child-chair", "play-table", "toys", "bookcase", "cube-shelf"]
    } else if has("bath") || has("shower") || has("wc") || has("cloak") {
        &["bath-cabinet", "towel-rail", "laundry-basket", "bin", "stool"]
    } else if has("study") || has("office") || has("library") || has("work") {
        &["bookcase", "filing-cabinet", "office-chair", "desk", "armchair", "ladder-shelf", "plant", "open-shelves"]
    } else if has("hall") || has("entry") || has("porch") || has("lobby") || has("corridor") {
        &["hall-unit", "shoe-cabinet", "coat-rack", "console-table", "bench", "plant", "mirror"]
    } else if has("laundry") || has("utility") || has("store") || has("pantry") {
        &["laundry-cupboard", "washing-machine", "tumble-dryer", "drying-rack", "ironing-board", "open-shelves", "laundry-basket"]
    } else if has("terrace") || has("garden") || has("loggia") || has("balcony") || has("yard") {
        &["garden-chair", "garden-table", "garden-sofa", "sun-lounger", "parasol", "planter", "plant"]
    } else {
        &["plant", "bench", "console-table", "open-shelves", "side-table", "stool"]
    }
}

/// A group of pieces round one middle: what a zone of a large room holds.
fn cluster(m: &mut Model, room: &mut Room, f: &Feel, look: Look, cx: f64, cy: f64, kind: usize, rich: f64, rng: &mut Rng) {
    match kind % 5 {
        0 => {
            // A sofa facing two chairs across a low table, on a rug. The
            // table stands 0.40 m off the knees, the chairs 0.90 m apart,
            // and a passage of 0.90 m is kept all round.
            let sofa = pick(kind_of("sofa"), look, f, rich, rng);
            let table = pick(kind_of("coffee-table"), look, f, rich, rng);
            let seat = pick(kind_of("armchair"), look, f, rich, rng);
            let rug = pick(kind_of("rug"), look, f, rich, rng);
            // The knee gap between a sofa and the low table it serves.
            let gap = rng.range(0.38, 0.48);
            let span = max(sofa.w, table.w + seat.w * 2.0 + 0.6) + 0.4;
            let deep = sofa.d + gap + table.d + gap + seat.d;
            if !room.open([cx - span / 2.0 - 0.45, cy - deep / 2.0 - 0.45, cx + span / 2.0 + 0.45, cy + deep / 2.0 + 0.45]) {
                return;
            }
            let y0 = cy - deep / 2.0;
            at(m, room, &rug, f, look, cx - span / 2.0 + 0.1, y0 + sofa.d * 0.6, 0, rng);
            at(m, room, &sofa, f, look, cx - sofa.w / 2.0, y0, 0, rng);
            at(m, room, &table, f, look, cx - table.w / 2.0, y0 + sofa.d + gap, 0, rng);
            let far = y0 + sofa.d + gap + table.d + gap + seat.d;
            at(m, room, &seat, f, look, cx - table.w / 2.0 - 0.3, far, 2, rng);
            at(m, room, &seat, f, look, cx + table.w / 2.0 + 0.3 + seat.w, far, 2, rng);
            m.check("thing.knees", gap, 0.35, false);
            // How far the eye is from a screen on the far wall of the zone.
            m.check("thing.gaze", gap * 2.0 + table.d + seat.d, 1.5, false);
        }
        1 => {
            // A table with chairs all round, 0.75 m kept behind each one.
            let table = pick(kind_of(if rng.chance(0.3) { "round-table" } else { "dining-table" }), look, f, rich, rng);
            let chair = pick(kind_of("chair"), look, f, rich, rng);
            let span = table.w + (chair.d + DINER_BACK) * 2.0;
            let deep = table.d + (chair.d + DINER_BACK) * 2.0;
            if !room.open([cx - span / 2.0, cy - deep / 2.0, cx + span / 2.0, cy + deep / 2.0]) {
                return;
            }
            room.bar_off([cx - span / 2.0, cy - deep / 2.0, cx + span / 2.0, cy + deep / 2.0]);
            let k = m.mark();
            let keep = m.seat(cx - table.w / 2.0, cy - table.d / 2.0, room.z, 0);
            draw(m, &table, f, look, rng);
            // Each place is one seat wide, so no two diners share an elbow.
            let n = max(1.0, (table.w / SEAT_WIDE).floor()) as usize;
            for i in 0..n {
                let x = table.w * (i as f64 + 0.5) / n as f64;
                for (y, t) in [(-chair.d, 0u8), (table.d + chair.d, 2u8)] {
                    let g = m.seat(if t == 0 { x - chair.w / 2.0 } else { x + chair.w / 2.0 }, y, 0.0, t);
                    draw(m, &chair, f, look, rng);
                    m.frame = g;
                }
            }
            m.frame = keep;
            room.settle(m, &k, 0.0, 0);
            m.check("thing.diner", chair.d + DINER_BACK, DINER_PASS, false);
        }
        2 => {
            // A reading corner: a chair, a lamp and shelves behind it.
            let case = pick(kind_of("bookcase"), look, f, rich, rng);
            let seat = pick(kind_of("wing-chair"), look, f, rich, rng);
            let lamp = pick(kind_of("floor-lamp"), look, f, rich, rng);
            let side = pick(kind_of("side-table"), look, f, rich, rng);
            at(m, room, &case, f, look, cx - case.w / 2.0, cy - 0.9, 0, rng);
            at(m, room, &seat, f, look, cx - seat.w / 2.0, cy + 0.2, 0, rng);
            at(m, room, &lamp, f, look, cx + seat.w / 2.0 + 0.1, cy + 0.2, 0, rng);
            at(m, room, &side, f, look, cx - seat.w / 2.0 - side.w - 0.1, cy + 0.3, 0, rng);
        }
        3 => {
            // A work bay: a desk, a chair and a cabinet.
            let desk = pick(kind_of("desk"), look, f, rich, rng);
            let chair = pick(kind_of("office-chair"), look, f, rich, rng);
            let case = pick(kind_of("filing-cabinet"), look, f, rich, rng);
            if at(m, room, &desk, f, look, cx - desk.w / 2.0, cy - desk.d, 0, rng) {
                at(m, room, &chair, f, look, cx - chair.w / 2.0, cy + 0.72, 2, rng);
                at(m, room, &case, f, look, cx + desk.w / 2.0 + 0.1, cy - desk.d, 0, rng);
            }
        }
        _ => {
            // A stand of plants, a bench and a pair of stools.
            let bench = pick(kind_of("bench"), look, f, rich, rng);
            let stool = pick(kind_of("stool"), look, f, rich, rng);
            at(m, room, &bench, f, look, cx - bench.w / 2.0, cy, 0, rng);
            for e in [-1.0, 1.0] {
                let s2 = pick(kind_of("plant"), look, f, rich, rng);
                at(m, room, &s2, f, look, cx + e * (bench.w / 2.0 + 0.3), cy, 0, rng);
            }
            at(m, room, &stool, f, look, cx - stool.w / 2.0, cy + bench.d + 0.9, 0, rng);
        }
    }
}

/// Adds the catalogue's variety to a room that furnish.rs has already laid
/// out, and breaks a large room into zones instead of leaving a bare middle.
/// It never moves what is already there, and it draws from the room's own
/// stream, so the same seed gives the same room.
pub fn fill(m: &mut Model, name: &str, room: &mut Room, f: &Feel, s: &decor::Scheme, p: &decor::Purse, rng: &mut Rng) {
    if m.bare || m.lod > 0 {
        return;
    }
    let look = room.look;
    let (rw, rd) = (room.r[2] - room.r[0], room.r[3] - room.r[1]);
    let area = rw * rd;
    if area < 2.0 {
        return;
    }
    let rich = s.rich;
    // A large room with a bare middle is divided into zones, each with a
    // group of its own, so that one crosses it between rooms of furniture
    // and not over an empty floor.
    if area > 34.0 && room.free() > 0.42 && p.can(m, 2) {
        let long = max(rw, rd);
        let n = limit((long / 5.5).floor(), 1.0, 4.0) as usize;
        let across = limit((min(rw, rd) / 5.5).floor(), 1.0, 2.0) as usize;
        for i in 0..n {
            for j in 0..across {
                let u = (i as f64 + 0.5) / n as f64;
                let v = (j as f64 + 0.5) / across as f64;
                let (cx, cy) = if rw >= rd {
                    (lerp(room.r[0], room.r[2], u), lerp(room.r[1], room.r[3], v))
                } else {
                    (lerp(room.r[0], room.r[2], v), lerp(room.r[1], room.r[3], u))
                };
                cluster(m, room, f, look, cx, cy, i + j * 3 + rng.below(5), rich, rng);
            }
        }
    }
    // Then the kinds this room can take, against its walls.
    let list = wanted(name);
    let mut budget = limit(area / 7.0, 1.0, 8.0) as usize;
    if !p.can(m, 2) {
        budget = 2;
    }
    let mut put = 0;
    for _ in 0..budget * 3 {
        if put >= budget || room.free() < 0.3 {
            break;
        }
        let id = list[rng.below(list.len())];
        let sort = kind_of(id);
        let spec = pick(sort, look, f, rich, rng);
        let tall = spec.h > 1.25;
        let front = if SORTS[sort].family == SEAT { 0.5 } else { PASS * 0.55 };
        let side = match SORTS[sort].family {
            SEAT | SMALL => Side::Corner,
            _ => Side::Middle,
        };
        if at_wall(m, room, &spec, f, look, front, tall, side, rng) {
            put += 1;
        }
    }
}
