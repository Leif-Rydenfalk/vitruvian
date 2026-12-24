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

/// A foot and a square foot in metres, for reading the tables of the IBC.
const FT: f64 = 0.3048;
const SQFT: f64 = 0.09290304;
/// What the tables print as UL, unlimited.
const UL: f64 = 1.0e6;

/// The construction types of IBC ch. 6 that the engine states, in the order
/// of the columns of tables 504.3, 504.4 and 506.2 that were read.
pub const TYPES: [&str; 8] = ["I-A", "II-A", "II-B", "III-A", "III-B", "IV-HT", "V-A", "V-B"];

/// Allowed height in feet, storeys and area of one storey in square feet, for
/// a building with sprinklers throughout. Zero where the row was not read, and
/// so is not checked.
pub struct Limit {
    pub ft: [f64; 8],
    pub storeys: [f64; 8],
    pub sqft: [f64; 8],
}

/// Table 504.3 prints one row for A, B, E, F, M, S and U.
const SHARED_FT: [f64; 8] = [UL, 85.0, 75.0, 85.0, 75.0, 85.0, 70.0, 60.0];

/// The rows of tables 504.3, 504.4 and 506.2 for each use, with sprinklers.
pub fn limit(o: Occ) -> Limit {
    match o {
        Occ::Assembly => Limit {
            ft: SHARED_FT,
            storeys: [UL, 4.0, 3.0, 4.0, 3.0, 4.0, 3.0, 2.0],
            sqft: [UL, 46500.0, 28500.0, 42000.0, 28500.0, 45000.0, 34500.0, 18000.0],
        },
        Occ::Business => Limit {
            ft: SHARED_FT,
            storeys: [UL, 6.0, 4.0, 6.0, 0.0, 0.0, 4.0, 3.0],
            sqft: [UL, 112500.0, 69000.0, 85500.0, 0.0, 0.0, 54000.0, 27000.0],
        },
        Occ::School => Limit {
            ft: SHARED_FT,
            storeys: [UL, 4.0, 3.0, 4.0, 3.0, 4.0, 2.0, 2.0],
            sqft: [UL, 79500.0, 43500.0, 70500.0, 43500.0, 76500.0, 55500.0, 28500.0],
        },
        // The storeys and area of F-1 were not read.
        Occ::Factory => Limit { ft: SHARED_FT, storeys: [0.0; 8], sqft: [0.0; 8] },
        Occ::Care => Limit {
            ft: [UL, 85.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            storeys: [0.0; 8],
            sqft: [UL, 45000.0, 33000.0, 36000.0, 0.0, 36000.0, 28500.0, 0.0],
        },
        Occ::Shop => Limit {
            ft: SHARED_FT,
            storeys: [UL, 5.0, 3.0, 5.0, 0.0, 0.0, 4.0, 2.0],
            sqft: [UL, 64500.0, 37500.0, 55500.0, 0.0, 0.0, 42000.0, 27000.0],
        },
        Occ::Hotel => Limit {
            ft: [0.0; 8],
            storeys: [UL, 5.0, 5.0, 5.0, 5.0, 5.0, 4.0, 3.0],
            sqft: [UL, 72000.0, 48000.0, 72000.0, 48000.0, 61500.0, 36000.0, 21000.0],
        },
        Occ::Flats => Limit {
            ft: [UL, 85.0, 75.0, 85.0, 0.0, 0.0, 70.0, 60.0],
            storeys: [UL, 5.0, 5.0, 5.0, 0.0, 0.0, 4.0, 3.0],
            sqft: [UL, 72000.0, 48000.0, 72000.0, 0.0, 0.0, 36000.0, 21000.0],
        },
        // One and two household houses are built under the IRC, which has no
        // table of construction types.
        Occ::House => Limit { ft: [0.0; 8], storeys: [0.0; 8], sqft: [0.0; 8] },
        Occ::Store => Limit {
            ft: SHARED_FT,
            storeys: [UL, 5.0, 4.0, 4.0, 4.0, 5.0, 4.0, 2.0],
            sqft: [UL, 78000.0, 52500.0, 78000.0, 52500.0, 76500.0, 42000.0, 27000.0],
        },
        _ => Limit { ft: [0.0; 8], storeys: [0.0; 8], sqft: [0.0; 8] },
    }
}

/// The surface of one stretch of triangles.
fn range_area(m: &Model, r: &Range) -> f64 {
    let p = &m.bufs[r.mat].pos;
    let mut a = 0.0;
    for t in 0..r.count / 3 {
        let q = |i: usize| {
            let k = (r.start + t * 3 + i) * 3;
            p3(p[k] as f64, p[k + 1] as f64, p[k + 2] as f64)
        };
        a += len(cross(sub(q(1), q(0)), sub(q(2), q(0)))) * 0.5;
    }
    a
}

/// Surface of the walls and the frame that carries the floors, as steel or
/// concrete, as masonry, and as timber or other stuff that burns.
fn frame_mix(m: &Model) -> [f64; 3] {
    let mut mix = [0.0; 3];
    for e in m.elems.iter() {
        let holds = e.kind == Kind::Wall || e.kind == Kind::CurtainWall || e.kind == Kind::Column || e.kind == Kind::Beam || e.kind == Kind::Slab;
        if !holds {
            continue;
        }
        for r in e.ranges.iter() {
            let k = match MATS[r.mat].0 {
                Mat::Concrete | Mat::Steel | Mat::Glass | Mat::Glazing | Mat::Titanium | Mat::Chrome | Mat::DarkMetal | Mat::Bronze | Mat::Stained | Mat::Mirror => 0,
                Mat::Stone | Mat::Limestone | Mat::Marble | Mat::Brick | Mat::Granite | Mat::Mudbrick | Mat::Plaster | Mat::Whitewash | Mat::Interior | Mat::Partition | Mat::GlazedTile | Mat::Mosaic | Mat::WetStone | Mat::Tile | Mat::Earth => 1,
                Mat::Timber | Mat::DarkTimber | Mat::Oak | Mat::Thatch | Mat::DoorWood | Mat::Felt | Mat::Fabric | Mat::Curtain | Mat::Linen => 2,
                _ => 3,
            };
            if k < 3 {
                mix[k] += range_area(m, r);
            }
        }
    }
    mix
}

/// The construction type that the walls and the frame of the model state.
/// Walls and floors that burn make it a type V; a frame of steel or concrete
/// makes it a type I; masonry walls with floors of neither make it a type III.
pub fn build_type(m: &Model) -> usize {
    let mix = frame_mix(m);
    let all = mix[0] + mix[1] + mix[2];
    if all < 1.0e-6 {
        return 7;
    }
    if mix[2] > all * 0.5 {
        7
    } else if mix[0] > all * 0.2 {
        0
    } else {
        3
    }
}

/// People on each storey, by the net floor area that one person is given.
pub fn load_by_storey(m: &Model) -> Vec<f64> {
    let mut on: Vec<f64> = Vec::new();
    for _ in 0..m.storeys.len() {
        on.push(0.0);
    }
    if on.is_empty() {
        on.push(0.0);
    }
    for s in m.spaces.iter() {
        if s.load <= 0.0 || s.storey < 0 {
            continue;
        }
        let f = s.storey as usize;
        while on.len() <= f {
            on.push(0.0);
        }
        on[f] += ceil(s.area / s.load);
    }
    on
}

/// Net floor area of each storey.
fn area_by_storey(m: &Model) -> Vec<f64> {
    let mut on: Vec<f64> = Vec::new();
    for s in m.spaces.iter() {
        if s.storey < 0 {
            continue;
        }
        let f = s.storey as usize;
        while on.len() <= f {
            on.push(0.0);
        }
        on[f] += s.area;
    }
    on
}

/// The narrow side of a room, which is the width of a stair shaft.
fn narrow(s: &Space) -> f64 {
    min(dist2(s.corners[0], s.corners[1]), dist2(s.corners[1], s.corners[2]))
}

/// Common path of egress travel allowed, in metres, with sprinklers.
fn common_path(o: Occ) -> f64 {
    match o {
        Occ::Assembly | Occ::School | Occ::Shop | Occ::Hotel | Occ::Care | Occ::Utility => 75.0 * FT,
        Occ::Business | Occ::Factory | Occ::Store => 100.0 * FT,
        Occ::Flats | Occ::House => 125.0 * FT,
        Occ::None => 75.0 * FT,
    }
}

/// Where section 903.2 asks for a sprinkler system, and why.
pub fn sprinklers(m: &Model, o: Occ) -> (bool, String) {
    let storeys = m.storeys.len();
    let mut area = 0.0;
    for a in area_by_storey(m).iter() {
        area = max(area, *a);
    }
    let mut people = 0.0;
    for p in load_by_storey(m).iter() {
        people += *p;
    }
    if o == Occ::Hotel || o == Occ::Flats || o == Occ::House {
        return (true, "every building with a home in it (903.2.8)".to_string());
    }
    let big = 12000.0 * SQFT;
    if o == Occ::Assembly {
        if area > big {
            return (true, format!("people gather on more than {} m2 (903.2.1.3)", big as i64));
        }
        if people >= 300.0 {
            return (true, "300 people or more gather here (903.2.1.3)".to_string());
        }
    }
    if (o == Occ::Business || o == Occ::Shop || o == Occ::Store || o == Occ::Factory) && area > big {
        return (true, format!("a fire area of more than {} m2 (903.2.7, 903.2.9)", big as i64));
    }
    if (o == Occ::Shop || o == Occ::Store) && storeys > 3 {
        return (true, "shops or storage more than three storeys above the ground (903.2.7, 903.2.9)".to_string());
    }
    if o == Occ::School && (area > big || people >= 300.0) {
        return (true, "a school of more than 12,000 sq ft or 300 people (903.2.3)".to_string());
    }
    if o == Occ::Care {
        return (true, "care with beds (903.2.6)".to_string());
    }
    (false, String::new())
}

/// Fire: the construction type, what it allows, the ratings the design states,
/// the width of the ways out, and the alarms.
fn fire(m: &mut Model) {
    let storeys = m.storeys.len() as f64;
    let mut most = 0.0;
    for a in area_by_storey(m).iter() {
        most = max(most, *a);
    }
    let (wet, why) = sprinklers(m, m.occ);
    if m.stage == Stage::New {
        let t = build_type(m);
        let lim = limit(m.occ);
        m.fact("Construction type", format!("{}, from the walls and the frame", TYPES[t]));
        if wet {
            m.fact("Sprinklers", format!("a system throughout is assumed, because {}", why));
        } else {
            m.fact("Sprinklers", "none is required by section 903.2, and none is assumed".to_string());
        }
        let top = m.top;
        if lim.ft[t] > 0.0 && top > 0.0 {
            m.check("fire.height", top, lim.ft[t] * FT, true);
        }
        if lim.storeys[t] > 0.0 && storeys > 0.0 {
            m.check("fire.storeys", storeys, lim.storeys[t], true);
        }
        if lim.sqft[t] > 0.0 && most > 0.0 {
            m.check("fire.area", most, lim.sqft[t] * SQFT, true);
        }
        let hours = if storeys >= 4.0 { 2.0 } else { 1.0 };
        let mut stairs = 0;
        for s in m.spaces.iter() {
            if s.exit {
                stairs += 1;
            }
        }
        if stairs > 0 {
            m.fact("Exit stair enclosure", format!("{} hours stated, for {} stair shafts", hours as i64, stairs));
        }
        if homes(m.occ) || m.occ == Occ::Hotel {
            m.fact("Between dwellings", format!("{} walls and floors stated", if wet { "half hour" } else { "one hour" }));
        }
    }
    // Width of the ways out, measured storey by storey. A study of one room
    // does not plan its ways out, so only whole buildings are measured.
    if m.stage != Stage::New {
        return;
    }
    let people = load_by_storey(m);
    let mut swing = 0;
    for s in m.spaces.iter() {
        if s.load > 0.0 && ceil(s.area / s.load) >= 50.0 {
            swing += 1;
        }
    }
    for f in 0..people.len() {
        if people[f] <= 0.0 {
            continue;
        }
        let mut stair = 0.0;
        for s in m.spaces.iter() {
            if s.exit && s.storey == f as i32 {
                stair += narrow(s);
            }
        }
        if stair > 0.0 {
            m.check("fire.egress.stair", stair / people[f], 0.0076, false);
        }
        let mut door = 0.0;
        for d in m.doors.iter() {
            if d.b == OUTSIDE && d.a < m.spaces.len() && m.spaces[d.a].storey == f as i32 {
                door += d.width;
            }
        }
        if door > 0.0 {
            m.check("fire.egress.door", door / people[f], 0.0051, false);
        }
    }
    if swing > 0 {
        m.fact("Doors hung to swing out", format!("{} rooms hold 50 people or more", swing));
    }
    // The common path: rooms with one door only.
    if m.stage == Stage::New {
        let bound = common_path(m.occ);
        let mut paths: Vec<f64> = Vec::new();
        for (i, s) in m.spaces.iter().enumerate() {
            if s.exit || s.load <= 0.0 {
                continue;
            }
            let mut at = None;
            let mut n = 0;
            for d in m.doors.iter() {
                if d.a == i || d.b == i {
                    n += 1;
                    at = Some(d.at);
                }
            }
            if n != 1 {
                continue;
            }
            if let Some(p) = at {
                let mut far = 0.0;
                for c in s.corners.iter() {
                    let (dx, dy) = (c.x - p.x, c.y - p.y);
                    far = max(far, (if dx < 0.0 { -dx } else { dx }) + (if dy < 0.0 { -dy } else { dy }));
                }
                paths.push(far);
            }
        }
        for far in paths.iter() {
            m.check("fire.common.path", *far, bound, true);
        }
    }
    // Smoke alarms, where people sleep.
    if homes(m.occ) || m.occ == Occ::Hotel {
        let mut beds = 0;
        for s in m.spaces.iter() {
            if s.name.contains("bedroom") || s.name == "guest room" || s.name == "chamber" {
                beds += 1;
            }
        }
        if beds > 0 {
            let storeys = if m.storeys.is_empty() { 1 } else { m.storeys.len() };
            m.fact("Smoke alarms", format!("{}: one in each of {} rooms where people sleep, and one on each of {} storeys outside them", beds + storeys, beds, storeys));
        }
    }
}

/// One fixture for each so many people, and after the first so many a second
/// ratio: "1 per 25 for the first 50 and 1 per 50 for the remainder".
fn stepped(n: f64, first: f64, a: f64, b: f64) -> f64 {
    if n <= first {
        n / a
    } else {
        first / a + (n - first) / b
    }
}

/// What the plumbing code asks for, and what the rooms of the plan hold.
pub struct Water {
    pub people: f64,
    pub wc: f64,
    pub lav: f64,
    pub fountain: f64,
    /// Rooms with fixtures in them, and their floor area.
    pub wet: usize,
    pub area: f64,
    /// Dwellings, counted by their entrance halls or guest rooms.
    pub units: usize,
    /// True where the row of table 403.1 for this use was read.
    pub known: bool,
}

/// True of a room that holds fixtures.
pub fn wet_room(name: &str) -> bool {
    if name.contains("lobby") {
        return false;
    }
    name.contains("bath") || name.contains("toilet") || name.contains("shower") || name == "en suite" || name == "spa" || name == "garderobe" || name == "cloakroom" || name == "washroom" || name == "latrine"
}

/// Toilets, basins and drinking fountains: what the use needs, and what
/// the plan holds for them.
pub fn water(m: &Model, o: Occ) -> Water {
    let mut people = 0.0;
    for p in load_by_storey(m).iter() {
        people += *p;
    }
    let (mut wet, mut area, mut units) = (0, 0.0, 0);
    for s in m.spaces.iter() {
        if wet_room(&s.name) {
            wet += 1;
            area += s.area;
        }
        if s.name == "entrance hall" || s.name == "guest room" {
            units += 1;
        }
    }
    if homes(o) || o == Occ::Hotel {
        if units == 0 {
            units = 1;
        }
    }
    // Table 403.1 divides the people in half by sex and applies each ratio to
    // each half, then rounds the sum of the fractions up.
    let half = people / 2.0;
    let (wc, lav, fountain, known) = match o {
        Occ::Business => (2.0 * stepped(half, 50.0, 25.0, 50.0), 2.0 * stepped(half, 80.0, 40.0, 80.0), people / 100.0, true),
        Occ::School => (2.0 * half / 50.0, 2.0 * half / 50.0, people / 100.0, true),
        Occ::Shop => (half / 500.0 + half / 750.0, 2.0 * half / 750.0, people / 1000.0, true),
        Occ::Assembly => (half / 125.0 + half / 65.0, 2.0 * half / 200.0, people / 500.0, true),
        Occ::Hotel | Occ::Flats | Occ::House => (units as f64, units as f64, 0.0, true),
        _ => (0.0, 0.0, 0.0, false),
    };
    Water { people, wc: ceil(wc), lav: ceil(lav), fountain: ceil(fountain), wet, area, units, known }
}

/// Water: fixtures by use and by the number of people, against the wet rooms
/// that the plan really holds.
fn plumbing(m: &mut Model) {
    let w = water(m, m.occ);
    if m.stage != Stage::New {
        return;
    }
    if m.spaces.is_empty() {
        m.fact("Fixtures", "this type lays out no rooms, so toilets and basins are not counted".to_string());
        return;
    }
    if !w.known {
        let g = use_name(m.occ).1;
        if m.occ != Occ::Utility {
            m.fact("Fixtures", format!("the row of table 403.1 for group {} was not read, so the number of toilets is not checked", g));
        }
        return;
    }
    if homes(m.occ) || m.occ == Occ::Hotel {
        m.fact("Fixtures", format!("{} dwellings, each with a toilet, a basin, a bath or shower and a kitchen sink; {} rooms hold fixtures", w.units, w.wet));
        m.check("water.home", w.wet as f64 / w.units as f64, 1.0, false);
        return;
    }
    if w.people <= 0.0 {
        return;
    }
    m.fact("Fixtures", format!("{} toilets, {} basins, {} drinking fountains and a service sink, for {} people", w.wc as i64, w.lav as i64, w.fountain as i64, w.people as i64));
    m.fact("Rooms with fixtures", format!("{} rooms, {} m2", w.wet, w.area as i64));
    let need = w.wc + w.lav;
    if need > 0.0 {
        m.check("water.rooms", w.area / need, 2.0, false);
    }
}

/// True of a room that people only pass through.
pub fn pass_room(name: &str) -> bool {
    name.contains("corridor") || name.contains("hall") || name.contains("landing") || name.contains("lobby") || name.contains("stair") || name.contains("passage") || name == "vestibule" || name == "entry" || name == "genkan" || name == "fauces"
}

/// True of a room that holds plant, a shaft or a stair.
pub fn shaft_room(name: &str) -> bool {
    name.contains("stair") || name.contains("lift") || name.contains("plant") || name.contains("shaft") || name.contains("riser")
}

/// Outdoor air for one room, in litres a second: so much for each person and
/// so much for each square metre, as the mechanical code's table gives it.
pub fn room_flow(o: Occ, s: &Space) -> f64 {
    if s.name == "court" || s.name == "garden" || s.name == "terrace" {
        return 0.0;
    }
    if pass_room(&s.name) {
        return s.area * 0.3;
    }
    let people = if s.load > 0.0 { ceil(s.area / s.load) } else { 0.0 };
    match o {
        // A dwelling is aired a third of its volume over each hour, and never
        // less than 15 cubic feet a minute for each person.
        Occ::House | Occ::Flats | Occ::Hotel => max(s.area * s.height * 0.0972, people * 7.1),
        Occ::Business => people * 2.36 + s.area * 0.3,
        Occ::School => people * 4.72 + s.area * 0.61,
        Occ::Shop => people * 3.54 + s.area * 0.61,
        Occ::Assembly => people * 2.36 + s.area * 0.3,
        _ => 0.0,
    }
}

/// Air: windows that open, the outdoor air that is stated for each room, the
/// height of ceilings, and the room that shafts and plant take.
fn air(m: &mut Model) {
    if m.stage != Stage::New {
        return;
    }
    let mut flow = 0.0;
    let mut open: Vec<(f64, f64)> = Vec::new();
    let mut highs: Vec<f64> = Vec::new();
    let (mut shafts, mut all) = (0.0, 0.0);
    for s in m.spaces.iter() {
        flow += room_flow(m.occ, s);
        all += s.area;
        if shaft_room(&s.name) {
            shafts += s.area;
        }
        if s.habitable && s.area > 0.0 {
            // Half of the glass is taken to open.
            open.push((s.glazing * 0.5, s.area));
        }
        let occupied = s.habitable || s.load > 0.0;
        if occupied && !homes(m.occ) && !wet_room(&s.name) && !shaft_room(&s.name) && s.height > 0.0 && s.name != "court" && s.name != "garden" && s.name != "terrace" {
            highs.push(s.height);
        }
    }
    for (o, a) in open.iter() {
        m.check("air.openable", o / a, 0.04, false);
    }
    for h in highs.iter() {
        m.check("air.ceiling", *h, 2.286, false);
    }
    if flow > 0.0 {
        m.fact("Outdoor air", format!("{} litres a second for the whole building", flow as i64));
    }
    let storeys = m.storeys.len();
    let deep = m.occ == Occ::Business || m.occ == Occ::Hotel || m.occ == Occ::Care || m.occ == Occ::School;
    if all > 0.0 && shafts > 0.0 {
        m.fact("Shafts, stairs and plant", format!("{} m2, {} percent of the floor area", shafts as i64, (100.0 * shafts / all) as i64));
        if deep && storeys > 3 {
            m.check("air.plant", shafts / all, 0.03, false);
        }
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
    if m.stage != Stage::New {
        m.fact("Not applicable", "the rules of fire, water, air, energy and access are written for whole new buildings, so they are not measured here".to_string());
    }
    fire(m);
    plumbing(m);
    air(m);
}
