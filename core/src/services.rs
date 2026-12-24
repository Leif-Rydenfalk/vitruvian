//! What makes a building usable and safe: the use it is put to, and the rules
//! of fire, water, air, energy and access that follow from that use. Measured
//! on the finished model, after the audit.
//!
//! Every rule here says to which use it applies. A pyramid has no toilets, and
//! a study of one room has no services, so those rules are reported as not
//! applicable and never as passed.

use crate::math::*;
use crate::model::*;

/// The plain name of a use, and the occupancy group that stands for it.
pub fn use_name(o: Occ) -> (&'static str, &'static str) {
    match o {
        Occ::None => ("not stated", "-"),
        Occ::Assembly => ("people gather", "A-3"),
        Occ::Business => ("offices", "B"),
        Occ::School => ("school", "E"),
        Occ::Factory => ("making things", "F-1"),
        Occ::Care => ("care with beds", "I-2"),
        Occ::Shop => ("shops", "M"),
        Occ::Hotel => ("beds for a night", "R-1"),
        Occ::Flats => ("flats", "R-2"),
        Occ::House => ("one or two households", "R-3"),
        Occ::Store => ("storage", "S-1"),
        Occ::Utility => ("nobody lives or works in it", "U"),
    }
}

/// True where the people in the building are not at home.
pub fn public(o: Occ) -> bool {
    match o {
        Occ::Assembly | Occ::Business | Occ::School | Occ::Factory | Occ::Care | Occ::Shop | Occ::Store => true,
        _ => false,
    }
}

/// True where people sleep in homes of their own.
pub fn homes(o: Occ) -> bool {
    o == Occ::Flats || o == Occ::House
}

/// The use that the rooms of a model speak of, where the type does not say.
fn rooms_say(m: &Model) -> Occ {
    let (mut beds, mut flats, mut desks, mut class, mut ward, mut shop, mut guest) = (0, 0, 0, 0, 0, 0, 0);
    for s in m.spaces.iter() {
        let n = s.name.as_str();
        if n.contains("bedroom") || n == "chamber" || n == "cubiculum" || n == "loft chamber" {
            beds += 1;
        }
        if n == "entrance hall" || n == "study bedroom" {
            flats += 1;
        }
        if n == "office" || n == "meeting room" {
            desks += 1;
        }
        if n == "classroom" || n == "study room" {
            class += 1;
        }
        if n == "ward" {
            ward += 1;
        }
        if n == "shop" || n == "taberna" {
            shop += 1;
        }
        if n == "guest room" {
            guest += 1;
        }
    }
    if ward > 0 {
        Occ::Care
    } else if class > 2 {
        Occ::School
    } else if guest > 2 {
        Occ::Hotel
    } else if desks > 2 {
        Occ::Business
    } else if shop > 2 {
        Occ::Shop
    } else if flats > 3 || beds > 8 {
        Occ::Flats
    } else if beds > 0 {
        Occ::House
    } else if m.spaces.is_empty() {
        Occ::Utility
    } else {
        Occ::Assembly
    }
}

/// The use of a building and how far it is checked, from its type, and from
/// its rooms where the type covers many uses.
pub fn stated(kind: &str, group: &str, m: &Model) -> (Occ, Stage) {
    match kind {
        "house" | "luxury" | "estate" | "farmhouse" | "terrace" | "pavilion" | "shotgun" => return (Occ::House, Stage::New),
        "hall-house" | "burgess-house" | "byre-house" | "domus" | "siheyuan" => return (Occ::House, Stage::Historic),
        "student-house" | "apartments" | "city-lot" | "tower-homes" => return (Occ::Flats, Stage::New),
        // Shops below, homes and offices above: the use that asks most.
        "city-quarter" => return (Occ::Flats, Stage::New),
        "hotel" => return (Occ::Hotel, Stage::New),
        "office" => return (Occ::Business, Stage::New),
        "school" => return (Occ::School, Stage::New),
        "hospital" => return (Occ::Care, Stage::New),
        "factory" => return (Occ::Factory, Stage::New),
        _ => {}
    }
    match group {
        "Towers" => (Occ::Business, Stage::New),
        "Houses" | "Homes" | "Mixed use" => (Occ::House, Stage::New),
        "Work and public" => (Occ::Business, Stage::New),
        "Vernacular" => (Occ::House, Stage::Historic),
        "Sacred" | "Classical" => (Occ::Assembly, Stage::Historic),
        "Ancient" => (Occ::Utility, Stage::Historic),
        "Castles and palaces" => (rooms_say(m), Stage::Historic),
        "Bridges" => (Occ::Utility, Stage::Study),
        "Shells and spans" | "Landmarks" | "Interiors" => (Occ::Assembly, Stage::Study),
        "Megastructures" | "Space" | "Composed" => (rooms_say(m), Stage::Study),
        "Settlements" => (Occ::House, Stage::Study),
        _ => (rooms_say(m), Stage::Study),
    }
}

/// Measures the services of a finished model and says where rules do not apply.
pub fn serve(m: &mut Model, kind: &str, group: &str) {
    let (o, s) = stated(kind, group, m);
    if m.occ == Occ::None {
        m.occ = o;
    }
    m.stage = s;
    let (name, g) = use_name(m.occ);
    m.fact("Use", format!("{} ({} in the building code)", name, g));
    m.fact("Checked as", match m.stage {
        Stage::New => "a new building".to_string(),
        Stage::Historic => "existing or historic, not checked as new".to_string(),
        Stage::Study => "a study of form or of one room, not a whole building with services".to_string(),
    });
    m.check("use.group", if m.occ == Occ::None { 0.0 } else { 1.0 }, 1.0, false);
}
