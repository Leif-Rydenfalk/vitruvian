//! Everything that can be asked for, and the way from a request to a model.

use crate::arcology;
use crate::audit::audit;
use crate::bones;
use crate::bridge;
use crate::chamber;
use crate::city;
use crate::compose;
use crate::croft::{croft, Bound};
use crate::folk;
use crate::asks;
use crate::crag;
use crate::quarter;
use crate::dread;
use crate::cave;
use crate::dream;
use crate::newcast;
use crate::fuse;
use crate::graph3d;
use crate::hall;
use crate::inspect;
use crate::dwell;
use crate::examples;
use crate::metro;
use crate::home;
use crate::landmark;
use crate::layout;
use crate::historic;
use crate::math::*;
use crate::model::*;
use crate::modern;
use crate::parcel;
use crate::planned::*;
use crate::region;
use crate::settle::{self, Region};
use crate::estate;
use crate::keep;
use crate::living;
use crate::site;
use crate::slides;
use crate::space;
use crate::moves;
use crate::tower;

pub struct Entry {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub place: &'static str,
    /// What the size and floors mean here, and their range: name, least,
    /// most, usual. An empty name hides the control.
    pub floors: (&'static str, i32, i32, i32),
    pub width: (&'static str, i32, i32, i32),
    /// The usual style, or empty if style does not apply.
    pub style: &'static str,
}

const NO: (&str, i32, i32, i32) = ("", 0, 0, 0);

macro_rules! entries {
    ($($id:literal $name:literal $group:literal $place:literal $f:expr, $w:expr, $s:literal;)*) => {
        pub const ENTRIES: &[Entry] = &[$(Entry { id: $id, name: $name, group: $group, place: $place, floors: $f, width: $w, style: $s }),*];
    };
}

entries! {
    "house" "House" "Houses" "Any style" ("Storeys", 1, 4, 2), ("Width", 7, 24, 13), "invented";
    "luxury" "Luxury villa" "Houses" "Any style" ("Storeys", 1, 3, 2), ("Width", 16, 34, 23), "invented";
    "modern-villa" "Modern villa" "Houses" "Grown from an idea: a hall with arms that bend, curl and cross" NO, ("Size, percent", 80, 150, 108), "";
    "grown" "Growing building" "Grown" "One building that turns from villa to bridge, tower, castle or palace" NO, ("Width", 90, 110, 100), "";
    "grown-steps" "Staircase of storeys" "Grown" "One storey at one end and ten at the other, wider and wider" NO, ("Width", 90, 110, 100), "";
    "grown-palace" "Great palace" "Grown" "Up to thirty bays with two storey halls" NO, ("Width", 90, 110, 100), "";
    "water-baths" "Town baths" "Water" "An indoor pool for a town: lanes, a toddler pool, two flumes, changing rooms, a cafe" NO, ("Size, percent", 80, 150, 100), "";
    "water-slide" "Water slide tower" "Water" "One tower, its flumes, their pools and the way back to the stair" ("Platforms", 3, 9, 5), ("Size, percent", 60, 160, 100), "";
    "water-park" "Water park" "Water" "Towers, flumes, wave pool, river, pools, changing rooms, car park" NO, ("Size, percent", 70, 170, 100), "";
    "water-hall" "Indoor water park" "Water" "The whole park under one long-span roof, walked from the door to the deck" NO, ("Size, percent", 70, 170, 100), "";
    "water-park-wild" "Water park, scaled up" "Water" "The same rules at ten times the size: a tall tower, many flumes, a park for ten thousand" NO, ("Size, percent", 110, 240, 170), "";
    "estate" "Villa estate" "Houses" "House, guest houses, pool, gardens and gates" ("Storeys", 1, 3, 2), ("Plot, m", 60, 140, 84), "invented";
    "farmhouse" "Farmhouse" "Houses" "Any style" ("Storeys", 1, 3, 2), ("Width", 9, 24, 14), "invented";
    "student-house" "Luxury student residence" "Houses" "Any style" ("Storeys", 2, 5, 4), ("Width", 14, 26, 19), "invented";
    "hall-house" "Medieval hall house" "Houses" "England, 15th century" ("Storeys", 1, 2, 2), ("Width", 13, 24, 17), "half-timbered";
    "burgess-house" "Medieval town house" "Houses" "Germany, 15th century" ("Storeys", 2, 5, 4), ("Width", 6, 10, 7), "half-timbered";
    "byre-house" "Byre house" "Houses" "Europe, before 1700" NO, ("Width", 14, 26, 18), "cottage";
    "domus" "Roman town house" "Houses" "Pompeii, 1st century" NO, ("Width", 14, 26, 18), "mediterranean";
    "siheyuan" "Courtyard residence" "Houses" "Beijing, Ming and Qing" NO, ("Width", 14, 26, 16), "chinese";
    "shotgun" "Shotgun house" "Houses" "New Orleans, 19th century" NO, NO, "colonial";
    "terrace" "Terraced houses" "Homes" "Any style" ("Storeys", 2, 5, 3), ("Houses", 2, 9, 5), "victorian";
    "apartments" "Apartment block" "Homes" "Any style" ("Storeys", 2, 16, 6), ("Width", 30, 90, 46), "invented";
    "pavilion" "Cantilevered house" "Homes" "1930s America" NO, NO, "";
    "city-quarter" "City quarter" "Mixed use" "Shops, homes, hotel and offices in one block" ("Storeys", 5, 14, 9), ("Block, m", 70, 240, 121), "";
    "city-lot" "New building on a real lot" "Homes" "New York City zoning, 2024" NO, NO, "";
    "office" "Office building" "Work and public" "Any style" ("Storeys", 2, 16, 6), ("Width", 30, 90, 52), "invented";
    "hotel" "Hotel" "Work and public" "Any style" ("Storeys", 2, 16, 8), ("Width", 30, 90, 50), "invented";
    "school" "School" "Work and public" "Any style" ("Storeys", 1, 5, 3), ("Width", 40, 100, 62), "invented";
    "hospital" "Hospital" "Work and public" "Any style" ("Storeys", 2, 12, 5), ("Width", 40, 100, 70), "invented";
    "factory" "Sawtooth factory" "Work and public" "19th century" ("Bays", 3, 12, 7), NO, "";
    "tower" "Skyscraper" "Towers" "Designed by the engine" ("Storeys", 12, 128, 66), ("Width", 30, 70, 54), "";
    "tower-joined" "Joined towers" "Towers" "Bridged, braided, arched" ("Storeys", 16, 110, 60), ("Width", 34, 80, 60), "";
    "tower-box" "Glass office tower" "Towers" "Since the 1950s" ("Storeys", 10, 90, 38), ("Width", 30, 70, 40), "";
    "tower-setback" "Setback skyscraper" "Towers" "New York, 1916 to 1961" ("Storeys", 24, 90, 48), ("Lot", 60, 84, 64), "art-deco";
    "tower-twist" "Twisted tower" "Towers" "Since 2005" ("Storeys", 10, 90, 54), ("Width", 34, 60, 38), "";
    "tower-taper" "Tapered tower" "Towers" "Since the 1960s" ("Storeys", 10, 100, 60), ("Width", 40, 80, 50), "";
    "tower-round" "Round tower" "Towers" "Since the 1960s" ("Storeys", 10, 90, 42), ("Width", 34, 60, 42), "";
    "tower-diagrid" "Diagrid tower" "Towers" "Since 2004" ("Storeys", 12, 80, 39), ("Width", 40, 70, 46), "";
    "tower-triangle" "Three-sided tower" "Towers" "Since the 1990s" ("Storeys", 10, 90, 46), ("Width", 40, 70, 46), "";
    "tower-organic" "Flowing tower" "Towers" "Since the 2000s" ("Storeys", 10, 90, 52), ("Width", 40, 70, 46), "";
    "tower-homes" "Residential tower" "Towers" "Since the 1960s" ("Storeys", 10, 90, 40), ("Width", 30, 60, 34), "";
    "temple-doric" "Doric temple" "Classical" "Greece, 5th century BC" ("Columns in front", 4, 10, 6), NO, "";
    "temple-ionic" "Ionic temple" "Classical" "Ionia, 4th century BC" ("Columns in front", 4, 10, 6), NO, "";
    "temple-corinthian" "Corinthian temple" "Classical" "Rome, 1st century" ("Columns in front", 4, 10, 8), NO, "";
    "pantheon" "Domed rotunda" "Classical" "Rome, 2nd century" NO, NO, "";
    "amphitheatre" "Amphitheatre" "Classical" "Rome, 1st century" NO, ("Size, percent", 30, 100, 100), "";
    "aqueduct" "Aqueduct" "Classical" "Roman Gaul" ("Spans", 4, 14, 8), NO, "";
    "arch" "Triumphal arch" "Classical" "Rome, 4th century" NO, NO, "";
    "villa" "Domed villa" "Classical" "Veneto, 16th century" NO, NO, "";
    "cathedral" "Gothic cathedral" "Sacred" "France, 13th century" ("Nave bays", 4, 12, 7), NO, "";
    "church" "Romanesque church" "Sacred" "Europe, 11th century" NO, ("Width", 8, 18, 11), "";
    "stave-church" "Stave church" "Sacred" "Norway, 12th century" NO, NO, "";
    "byzantine" "Domed church" "Sacred" "Constantinople, 6th century" NO, NO, "";
    "mosque" "Imperial mosque" "Sacred" "Ottoman, 16th century" ("Minarets", 1, 4, 4), NO, "";
    "shikhara" "Nagara temple" "Sacred" "India, 11th century" NO, NO, "";
    "pagoda" "Pagoda" "Sacred" "China" ("Storeys", 3, 13, 7), NO, "";
    "pagoda-timber" "Timber pagoda" "Sacred" "Japan, 7th century" ("Storeys", 3, 7, 5), NO, "";
    "hall" "Timber hall" "Sacred" "Song China" ("Bays", 3, 11, 5), NO, "";
    "palace-hall" "Palace hall" "Sacred" "Ming China" ("Bays", 5, 13, 9), NO, "";
    "pyramid" "Pyramid" "Ancient" "Egypt, 26th century BC" NO, ("Half base", 30, 115, 115), "";
    "step-pyramid" "Step pyramid" "Ancient" "Yucatan, 9th century" NO, ("Half base", 15, 40, 28), "";
    "ziggurat" "Ziggurat" "Ancient" "Mesopotamia, 21st century BC" NO, ("Half base", 20, 50, 32), "";
    "castle" "Castle" "Ancient" "Europe, 13th century" NO, ("Radius", 28, 60, 38), "";
    "keep" "Castle or palace" "Castles and palaces" "Designed by the engine" ("Storeys", 2, 9, 4), ("Width, m", 60, 240, 120), "";
    "castle-hill" "Hill castle" "Castles and palaces" "Europe, 13th century" ("Storeys", 2, 9, 4), ("Width, m", 60, 200, 100), "";
    "castle-moat" "Moated castle" "Castles and palaces" "England and France, 14th century" ("Storeys", 2, 6, 3), ("Width, m", 50, 140, 64), "";
    "castle-ridge" "Ridge castle" "Castles and palaces" "Alps, 19th century" ("Storeys", 3, 9, 5), ("Width, m", 80, 200, 130), "";
    "chateau" "Chateau" "Castles and palaces" "Loire, 16th century" ("Storeys", 2, 6, 3), ("Width, m", 80, 220, 140), "";
    "castle-japan" "Castle with a tiered keep" "Castles and palaces" "Japan, 1600s" ("Storeys", 2, 6, 5), ("Width, m", 70, 200, 120), "";
    "tomb-garden" "Domed tomb and garden" "Castles and palaces" "Mughal India" ("Storeys", 2, 6, 3), ("Width, m", 80, 220, 150), "";
    "mosque-court" "Courtyard mosque" "Castles and palaces" "Cordoba to Isfahan" ("Storeys", 2, 6, 3), ("Width, m", 70, 180, 110), "";
    "abbey-mount" "Abbey on a mount" "Castles and palaces" "Normandy" ("Storeys", 2, 8, 5), ("Width, m", 100, 240, 170), "";
    "palace-hill" "Hillside palace" "Castles and palaces" "Tibet, 17th century" ("Storeys", 3, 9, 6), ("Width, m", 100, 240, 180), "";
    "walled-city" "Walled city" "Castles and palaces" "Languedoc, 13th century" ("Storeys", 2, 7, 4), ("Width, m", 120, 240, 190), "";
    "fort-star" "Star fort" "Castles and palaces" "Low Countries, 17th century" ("Storeys", 2, 5, 2), ("Width, m", 120, 240, 180), "";
    "yurt" "Yurt" "Vernacular" "Mongolia" NO, NO, "";
    "igloo" "Snow house" "Vernacular" "Arctic Canada" NO, NO, "";
    "tipi" "Tipi" "Vernacular" "Great Plains" NO, NO, "";
    "trullo" "Trulli" "Vernacular" "Apulia" NO, NO, "";
    "rondavel" "Round houses" "Vernacular" "Southern Africa" NO, NO, "";
    "longhouse" "Longhouse" "Vernacular" "Viking Age Scandinavia" NO, NO, "";
    "stilt-house" "Stilt house" "Vernacular" "South-East Asia" NO, NO, "";
    "riad" "Courtyard house" "Vernacular" "Morocco" NO, NO, "";
    "minka" "Tatami house" "Vernacular" "Japan" NO, NO, "";
    "windmill" "Windmill" "Vernacular" "Netherlands" NO, NO, "";
    "lighthouse" "Lighthouse" "Vernacular" "Atlantic coast" NO, NO, "";
    "geodesic" "Geodesic dome" "Shells and spans" "1950s on" ("Frequency", 2, 9, 5), ("Radius", 8, 50, 26), "";
    "shell" "Thin shell" "Shells and spans" "Mexico, 1950s" ("Petals", 4, 12, 8), ("Radius", 12, 40, 21), "";
    "sails" "Sail-vaulted hall" "Shells and spans" "Harbour city, 1970s" NO, NO, "";
    "freeform" "Free-form gallery" "Shells and spans" "Since the 2000s" NO, NO, "";
    "stadium" "Stadium" "Shells and spans" "Contemporary" NO, NO, "";
    "glasshouse" "Palm house" "Shells and spans" "19th century" NO, NO, "";
    "bridge" "Bridge" "Bridges" "Designed by the engine" ("Clearance, m", 5, 120, 30), ("Main span, m", 60, 1280, 260), "";
    "bridge-foot" "Footbridge" "Bridges" "Curved, coiled, grown" ("Clearance, m", 4, 100, 9), ("Main span, m", 24, 260, 80), "";
    "bridge-city" "Inhabited bridge" "Bridges" "Houses, markets, gardens" ("Clearance, m", 6, 60, 14), ("Main span, m", 60, 420, 140), "";
    "bridge-suspension" "Suspension bridge" "Bridges" "20th century" NO, ("Span", 200, 1280, 480), "";
    "landmark" "Landmark" "Landmarks" "Museums, operas, stadiums of our time" ("Height, m", 10, 240, 42), ("Width, m", 30, 400, 130), "";
    "arcology" "City in one building" "Megastructures" "Designed by the engine" ("Height, m", 60, 1500, 420), ("Width, m", 120, 1200, 360), "";
    "sky-city" "Linked skyscrapers" "Megastructures" "Streets in the sky" ("Height, m", 100, 1000, 420), ("Width, m", 160, 900, 340), "";
    "space-elevator" "Space elevator" "Space" "Earth end, at sea" ("Port height, m", 120, 900, 380), ("Port width, m", 160, 900, 420), "";
    "space-station" "Space habitat" "Space" "Designed by the engine" NO, ("Size, m", 160, 2000, 900), "";
    "space-colony" "Domed settlement" "Space" "Moon and Mars" NO, ("Size, m", 160, 900, 380), "";
    "station-graph" "Organic 3D station" "Space" "Rules-based non-square rooms, varied elevations, ramps, stairs and ladders" ("Rooms", 12, 60, 28), NO, "";
    "any-house-3d" "Linked houses and halls" "Space" "Cross terraces, pool galleries, play decks and service shafts at different elevations" ("Structures", 12, 60, 20), NO, "";
    "interior" "Interior" "Interiors" "Designed by the engine" ("Storeys high", 1, 20, 4), ("Width, m", 8, 80, 30), "";
    "interior-atrium" "Atrium" "Interiors" "Galleries round a void" ("Storeys high", 1, 20, 7), ("Width, m", 8, 80, 40), "";
    "interior-library" "Great library" "Interiors" "Books and light" ("Storeys high", 1, 20, 4), ("Width, m", 8, 80, 34), "";
    "interior-museum" "Gallery of art" "Interiors" "Museums since the 1950s" ("Storeys high", 1, 20, 2), ("Width, m", 8, 80, 28), "";
    "interior-concert" "Concert hall" "Interiors" "Terraces round the stage" ("Storeys high", 1, 20, 4), ("Width, m", 8, 80, 44), "";
    "interior-station" "Terminal hall" "Interiors" "Airports and stations" ("Storeys high", 1, 20, 4), ("Width, m", 8, 80, 48), "";
    "interior-chapel" "Chapel" "Interiors" "Light and structure" ("Storeys high", 1, 20, 3), ("Width, m", 8, 80, 18), "";
    "interior-garden" "Winter garden" "Interiors" "Planting under glass" ("Storeys high", 1, 20, 4), ("Width, m", 8, 80, 50), "";
    "interior-metro" "Metro station" "Interiors" "Platforms under ground" ("Storeys high", 1, 20, 2), ("Width, m", 8, 80, 20), "";
    "interior-cave" "Cave lounge" "Interiors" "Rock, one great mouth and a view" ("Height, steps", 1, 6, 2), ("Width, m", 10, 30, 16), "";
    "interior-living" "Living space" "Interiors" "Lofts and lounges" ("Storeys high", 1, 20, 2), ("Width, m", 8, 80, 11), "";
    "room" "Furnished room" "Interiors" "One room, furnished by rule" NO, ("Width, m", 3, 20, 7), "";
    "village" "English village" "Settlements" "England" ("Dwellings", 8, 70, 38), NO, "";
    "village-nordic" "Nordic village" "Settlements" "Scandinavia" ("Dwellings", 8, 70, 32), NO, "";
    "village-mediterranean" "Mediterranean village" "Settlements" "Southern Europe" ("Dwellings", 8, 70, 42), NO, "";
    "village-japanese" "Japanese village" "Settlements" "Japan" ("Dwellings", 8, 60, 26), NO, "";
    "village-chinese" "Chinese village" "Settlements" "China" ("Dwellings", 8, 60, 30), NO, "";
    "village-african" "Round-house village" "Settlements" "Southern Africa" ("Compounds", 8, 40, 18), NO, "";
    "village-trulli" "Trulli village" "Settlements" "Apulia" ("Dwellings", 8, 60, 34), NO, "";
    "camp-steppe" "Steppe camp" "Settlements" "Mongolia" ("Yurts", 8, 40, 16), NO, "";
    "village-water" "Water village" "Settlements" "South-East Asia" ("Houses", 8, 50, 28), NO, "";
    "town" "Walled town" "Settlements" "Europe, 14th century" ("Rings", 3, 7, 4), NO, "";
    "shenzhen" "Shenzhen district" "Settlements" "Pearl River Delta, today" ("Tallest, storeys", 40, 128, 108), ("Half size", 180, 520, 330), "";
    "city" "Modern city" "Settlements" "Today" ("Tallest, storeys", 20, 100, 58), ("Half size", 180, 520, 300), "";
    "dark-cathedral" "Dark cathedral" "Castles and palaces" "Designed by the engine, after the Gothic north" ("Nave bays", 4, 14, 8), ("Width, m", 26, 70, 40), "";
    "dark-citadel" "Dark citadel" "Castles and palaces" "A city-castle of spires on a cliff" ("Palace storeys", 3, 7, 5), ("Rock, m", 180, 560, 340), "";
    "new-castle" "Modern castle" "Castles and palaces" "Concrete, glass and black steel" ("Storeys", 1, 8, 3), ("Ward, m", 60, 200, 110), "";
    "dream-city" "Dream city on the heights" "Castles and palaces" "Terraces, water and one crown, designed by the engine" ("Tiers", 3, 9, 6), ("Width, m", 140, 520, 300), "";
    "merged" "Merged rules" "Composed" "The rules of several building types merged into one building" NO, NO, "";
    "crag" "Castle and cliff villa" "Composed" "Castle, mountain villa and cliff house on one rock" ("Castle storeys", 4, 12, 7), ("Great tower, m", 50, 160, 92), "";
    "art-tower" "Tower from works of art" "Composed" "Rules of art and of real towers, merged in seven ways" ("Storeys", 12, 80, 38), ("Width", 34, 60, 46), "";
    "art-town" "Gothic future town" "Composed" "Rules of art over a whole town" ("Storeys of the towers", 20, 80, 44), ("Width", 260, 520, 380), "";
    "room-merge" "Merged interior" "Composed" "The rules of two styles in one room" NO, ("Width, m", 3, 20, 8), "";
    "fusion" "Fusion" "Composed" "Any traditions in one building" ("Storeys", 16, 110, 46), ("Width", 34, 70, 46), "";
    "composed" "Composed quarter" "Composed" "Any parts together, each on a lot of its own" NO, ("Lots", 2, 30, 12), "";
    "metropolis" "Metropolis" "Settlements" "A whole city by a river" ("Tallest, m", 160, 800, 420), ("Across, m", 2000, 8000, 4000), "";
    "castle-grown" "Grown castle" "Castles and palaces" "Grown in building periods from a first tower, on the ground it stands on" ("Storeys of the great tower", 2, 8, 4), ("Ward, m", 60, 240, 130), "";
    "real-city" "Real city" "Settlements" "Stockholm, Umea, Paris, Barcelona, Amsterdam, New York, each from its own planning rules" ("Storeys at most", 3, 40, 24), ("Across, m", 240, 900, 470), "";
    "lagoon" "Great lagoon hall" "Water" "A hall two hundred metres long on calculated steel arches: a lagoon with a beach in rings, a garden with a river round it, and slides from three towers" NO, ("Size, percent", 80, 130, 100), "";
    "showroom" "Rooms side by side" "Water" "Rooms of the complex on their own, to look at: name them in moves, or see all that are after pictures" NO, ("Floor of each, 0 lets it choose", 0, 9000, 0), "";
    "complex" "Complex of childhood rooms" "Water" "One huge inside of many levels: halls with slides cut through them, bridges and corridors above and below, a skate park, and rooms that each are a memory from childhood. Outline, levels, halls and rooms are all grown by rules" ("Levels, 0 lets it choose", 0, 60, 0), ("Size, percent", 50, 200, 100), "";
    "within" "Inside without an outside" "Water" "Starts in a hallway, and every door leads on: pool rooms, flooded halls, woods under lamps, slide halls with galleries, villages, stairs that go down. Any plan, any height, lit by its own lamps, all grown by rules" ("Spaces, 0 lets it choose", 0, 120, 0), ("Size, percent", 60, 300, 100), "";
    "harbour" "Harbour under glass" "Water" "A calculated steel hall with a sloping glass roof, a play ship in shallow water and one closed slide" NO, ("Size, percent", 90, 125, 100), "";
    "park-book" "Water hall from a book of rules" "Composed" "One engine, any book of docs/design-rules.md, or any merge of them" NO, NO, "";
}

pub struct Spec {
    pub kind: String,
    pub style: String,
    pub seed: u64,
    pub floors: i32,
    pub width: i32,
    pub beds: i32,
    pub baths: i32,
    pub shape: String,
    pub build: String,
    /// Rooms to add, as `library:16,gym`.
    pub rooms: String,
    /// Climate: cold, mild or dry, or empty to let the seed choose.
    /// Design moves, materials or a design number for a tower.
    pub moves: String,
    pub climate: String,
    /// Axis of the plan: straight, angled or curved, or empty.
    pub axis: String,
    /// Height of a section through the model, or 0.
    pub cut: f64,
    /// What a composed scene is made of.
    pub parts: String,
    /// Rules to keep, as `height<120,rooms>40`.
    pub rules: String,
    /// Numbers that take the place of what the seed draws: see `dials.rs`.
    pub set: String,
    /// Only the outside, without a city around it, to stand among others.
    pub far: bool,
    /// Ground that is already there, for a castle that is fitted to it: see
    /// `burg::Found`.
    pub land: String,
}

/// Reads `kind=house;style=georgian;seed=3;floors=2;width=11`.
pub fn parse(text: &str) -> Spec {
    let mut s = Spec { kind: "house".to_string(), style: String::new(), seed: 1, floors: 0, width: 0, beds: 0, baths: 0, shape: String::new(), build: String::new(), rooms: String::new(), moves: String::new(), climate: String::new(), axis: String::new(), cut: 0.0, parts: String::new(), rules: String::new(), set: String::new(), far: false, land: String::new() };
    for part in text.split(';') {
        let mut it = part.splitn(2, '=');
        let key = it.next().unwrap_or("").trim();
        let value = it.next().unwrap_or("").trim();
        match key {
            "kind" => s.kind = value.to_string(),
            "style" => s.style = value.to_string(),
            "seed" => s.seed = value.parse::<u64>().unwrap_or(1),
            "floors" => s.floors = value.parse::<i32>().unwrap_or(0),
            "width" => s.width = value.parse::<i32>().unwrap_or(0),
            "beds" => s.beds = value.parse::<i32>().unwrap_or(0),
            "baths" => s.baths = value.parse::<i32>().unwrap_or(0),
            "shape" => s.shape = value.to_string(),
            "build" => s.build = value.to_string(),
            "rooms" => s.rooms = value.to_string(),
            "moves" => s.moves = value.to_string(),
            "climate" => s.climate = value.to_string(),
            "axis" => s.axis = value.to_string(),
            "rules" => s.rules = value.to_string(),
            "parts" => s.parts = value.to_string(),
            "set" => s.set = value.to_string(),
            "land" => s.land = value.to_string(),
            "cut" => s.cut = value.parse::<f64>().unwrap_or(0.0),
            _ => {}
        }
    }
    s
}

pub fn entry(id: &str) -> Option<&'static Entry> {
    for e in ENTRIES.iter() {
        if e.id == id {
            return Some(e);
        }
    }
    None
}

fn within(v: i32, r: (&'static str, i32, i32, i32)) -> i32 {
    if v == 0 {
        r.3
    } else if v < r.1 {
        r.1
    } else if v > r.2 {
        r.2
    } else {
        v
    }
}

/// The rooms named in a request. Unknown names are left out.
fn extra_rooms(text: &str) -> Vec<layout::Want> {
    let mut out = Vec::new();
    for part in text.split(',') {
        let mut it = part.splitn(2, ':');
        let name = it.next().unwrap_or("").trim();
        let area = it.next().unwrap_or("").trim().parse::<f64>().unwrap_or(0.0);
        for r in layout::ROOMS.iter() {
            if r.name == name && r.zone != layout::Zone::Void && out.len() < 12 {
                let a = if area > 0.0 { limit(area, r.least, 80.0) } else { r.area };
                out.push(layout::Want { area: a, ..*r });
            }
        }
    }
    out
}

const SHAPES: [home::Shape; 5] = [home::Shape::Free, home::Shape::Block, home::Shape::Ell, home::Shape::Yoo, home::Shape::Court];

/// A house on its plot, from the constraints in the request.
fn dwelling(m: &mut Model, spec: &Spec, st: &Style, wide: f64, fl: usize, rng: &mut Rng) -> f64 {
    let land = if spec.kind == "estate" { wide } else { 0.0 };
    let id = if land > 0.0 { "luxury" } else { spec.kind.as_str() };
    let wide = if land > 0.0 { limit(land * 0.26, 17.0, 31.0) } else { wide };
    let some = |v: i32, usual: i32, most: i32| (if v <= 0 { usual } else if v > most { most } else { v }) as usize;
    let beds = some(spec.beds, if id == "luxury" { 5 } else if id == "farmhouse" { 4 } else { 3 }, 9);
    let baths = some(spec.baths, if id == "luxury" { 4 } else { 2 }, 9);
    let fab = home::fabric(&spec.build);
    let fl = if fl < 1 { 1 } else if fl > fab.storeys { fab.storeys } else { fl };
    // A residence that stacks four storeys of sleeping rooms may not be built
    // of wood: the fire rules ask for walls and a frame that do not burn.
    let fab = if id == "student-house" && fl > 3 && spec.build.is_empty() { home::fabric("concrete") } else { fab };
    m.cast = fab.name == "concrete";
    let mut h = home::preset(id, wide, beds, baths, fl, &extra_rooms(&spec.rooms), fab);
    match spec.shape.as_str() {
        "free" => h.shape = home::Shape::Free,
        "block" => h.shape = home::Shape::Block,
        "L" => h.shape = home::Shape::Ell,
        "U" => h.shape = home::Shape::Yoo,
        "court" => h.shape = home::Shape::Court,
        _ => {}
    }
    // Cold places shed snow from steep roofs; dry ones build flat.
    let snow = match spec.climate.as_str() {
        "cold" => 0.95,
        "mild" => 0.4,
        "dry" => 0.05,
        _ => rng.range(0.0, 0.85),
    };
    let free = h.today && !h.row && id != "shotgun";
    let made;
    let own = st.name == "invented" && free;
    let mut picks = [0; 10];
    let st = if own {
        let mut lock = dwell::read(&spec.moves);
        for i in 0..dwell::FAMILIES[dwell::WALL].1 {
            let w = BUILDS[i].wall;
            if h.fabric.wall == Some(w) || (w == Mat::Timber && h.fabric.wall == Some(Mat::Oak)) {
                lock[dwell::WALL] = Some(i);
            }
        }
        picks = dwell::design(&lock, snow, rng);
        if spec.shape.is_empty() {
            h.shape = SHAPES[picks[dwell::OUTLINE]];
        }
        made = dwell::style(&picks, h.fabric.span);
        &made
    } else if st.name == "invented" {
        made = invent(h.fabric.wall, h.fabric.span, snow, rng);
        &made
    } else {
        st
    };
    let mut bent = if !free { 0 } else {
        match spec.axis.as_str() {
            "straight" => 0,
            "angled" => 1,
            "curved" => 2,
            _ => if own { picks[dwell::LINE] } else { [0, 0, 1, 2, 1][rng.below(5)] },
        }
    };
    if bent > 0 {
        h.width *= 1.22;
        h.squeeze = 0.74;
    }
    let mut p = home::plan(&h, if m.lod > 0 { 900 } else if h.shape == home::Shape::Free { 12000 } else { 9000 }, rng);
    // If the rooms do not fit an outline of their own, a calmer one is tried,
    // and at last a straight one.
    if p.broken > 0 && m.lod == 0 && (h.shape == home::Shape::Free || own && spec.shape.is_empty()) {
        let was = h.shape;
        for turn in 0..7 {
            if p.broken == 0 {
                break;
            }
            let mut q = h.clone();
            q.shape = [home::Shape::Free, home::Shape::Ell, home::Shape::Yoo, home::Shape::Free, home::Shape::Ell, home::Shape::Yoo, home::Shape::Block][turn];
            if turn == 0 && was == home::Shape::Free {
                continue;
            }
            if turn > 2 && bent > 0 {
                q.width /= 1.22;
                q.squeeze = 1.0;
            }
            let o = home::plan(&q, if q.shape == home::Shape::Free { 12000 } else { 9000 }, rng);
            if o.broken < p.broken {
                if turn > 2 {
                    bent = 0;
                }
                p = o;
                h = q;
            }
        }
    }
    m.leaves = if m.lod > 0 { 260 } else { 4500 };
    m.fact("Unmet needs", format!("{}", p.broken));
    if bent > 0 {
        // Turn no more sharply than the depth of the plan allows.
        let tight = 0.25 / (p.d / 2.0);
        let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let half = p.w / 2.0;
        m.axis = if bent == 1 {
            // Two straight wings with a knee between them.
            let l = min(p.w * 0.5, rng.range(4.5, 8.0));
            let at = rng.range(-0.18, 0.18) * p.w - l / 2.0;
            region::axis(at, &[(l, hand * min(rng.range(0.3, 0.8), tight * l))])
        } else {
            let k = tight * rng.range(0.45, 0.95);
            if if own { bent == 2 } else { rng.chance(0.65) } {
                region::axis(-half, &[(p.w, hand * k * p.w)])
            } else {
                region::axis(-half, &[(half, hand * k * half), (half, -hand * k * half)])
            }
        };
        m.fact("Axis", ["straight", "angled", "curved", "S-curved"][bent].to_string());
    }
    if own {
        for i in 0..5 {
            if SHAPES[i] == h.shape {
                picks[dwell::OUTLINE] = i;
            }
        }
        picks[dwell::LINE] = bent;
        dwell::describe(m, &picks);
    }
    if !free {
        let r = max(p.w, p.d) * 0.5;
        m.ground(r + 34.0, Mat::Grass);
        m.el(Kind::Road, "path");
        let mut door = 0.0;
        for g in p.floors[0].gates.iter() {
            if g.b == layout::ANY {
                door = g.mid;
            }
        }
        let y = -p.d / 2.0;
        m.cube(if h.today { Mat::Paving } else { Mat::Earth }, door - 0.9, y - 12.0, -0.05, door + 0.9, y - 0.2, 0.02);
        if h.row {
            // The street, and the neighbours' walls.
            m.cube(Mat::Stone, -r - 16.0, y - 7.0, -0.1, r + 16.0, y - 0.25, 0.03);
            for s in [-1.0, 1.0] {
                let mut nb = home::preset(id, wide, beds, baths, fl, &Vec::new(), fab);
                nb.row = true;
                let q = home::plan(&nb, 1500, rng);
                m.place(s * (p.w + q.w) / 2.0, 0.0, 0.0, 0.0);
                far_house(m, st, &nb, &q, rng);
                m.place(0.0, 0.0, 0.0, 0.0);
            }
        } else {
            for (sx, sy) in [(-1.35, -0.55), (1.15, 0.65), (-0.85, 1.05), (1.2, -0.75), (0.1, 1.2)] {
                let k = rng.range(6.0, 11.0);
                m.tree(sx * (r + 6.0) + rng.range(-1.5, 1.5), sy * (r + 6.0), 0.0, k, if st.name == "nordic" { 1 } else { 0 }, rng);
            }
        }
        let t = home::raise(m, st, &h, &p, rng);
        m.look_at_rooms(t);
        return t;
    }
    let t = home::raise(m, st, &h, &p, rng);
    m.axis = Vec::new();
    m.look_at_rooms(t);
    let sort = if st.name == "nordic" || snow > 0.6 { 1 } else if snow < 0.15 { 2 } else { 0 };
    let rich = if id == "luxury" { 0.75 + 0.25 * rng.unit() } else if id == "student-house" { 0.4 } else { rng.unit() * 0.5 };
    if land > 0.0 {
        // The grounds have a number too: the villa counts fastest.
        let mut text = spec.moves.clone();
        for w in spec.moves.split(',') {
            if let Ok(n) = w.trim().parse::<u64>() {
                text = format!("{}", (if n > 0 { n - 1 } else { 0 }) / dwell::count() + 1);
            }
        }
        let (s, p) = estate::lay(m, &text, st, &h, land, sort, rng);
        for f in m.facts.iter_mut() {
            if f.0 == "Design number" {
                f.1 = format!("{} of {}", (estate::GRAMMAR.number(&p) - 1) * dwell::count() + dwell::number(&picks), estate::GRAMMAR.count() * dwell::count());
            }
        }
        m.lot = Some([s.west - 1.0, s.street + 5.9, s.east + 1.0, s.north + 1.0]);
        if m.lod == 0 {
            site::country(m, &s, &Vec::new(), sort, rng);
        }
        return t;
    }
    let s = site::plot(m, st.ratio > 0.5, rich, sort, rng);
    m.lot = Some([s.west - 0.6, s.street + 5.9, s.east + 0.6, s.north + 0.6]);
    if m.lod == 0 {
        neighbours(m, &s, fab, snow, sort, rng);
    }
    t
}

/// The street of a villa.
fn neighbours(m: &mut Model, s: &site::Site, fab: home::Fabric, snow: f64, sort: u8, rng: &mut Rng) {
    // Neighbours, each designed in its turn, seen from outside. The lot
    // itself is taken, so that nothing is built over the house.
    let mut taken: Vec<[f64; 4]> = Vec::new();
    taken.push([s.west - 1.0, s.street, s.east + 1.0, s.north + 1.0]);
    let mut left = s.west - 9.0;
    let mut right = s.east + 9.0;
    for i in 0..5 {
        let mut nb = home::preset("house", rng.range(9.0, 14.0), 2 + rng.below(3), 1, 1 + rng.below(2), &Vec::new(), fab);
        nb.high = rng.range(2.75, 3.05);
        let look = invent(None, fab.span, snow, rng);
        let q = home::plan(&nb, 700, rng);
        let (x, up) = match i {
            0 => (left - q.w / 2.0, true),
            1 => (right + q.w / 2.0, true),
            _ => ((i as f64 - 3.0) * 30.0 + rng.range(-5.0, 5.0), false),
        };
        if i == 0 {
            left -= q.w;
        } else if i == 1 {
            right += q.w;
        }
        let set = rng.range(6.0, 10.0) + q.d / 2.0 + 6.2;
        let mut x = x;
        let mut y = if up { s.road(x) + set } else { s.road(x) - set };
        // No neighbour may stand where another one stands. The offsets of
        // the street used to put two houses in one place, where their roofs
        // and walls ran through each other. Each is moved along the street
        // until its lot is free, with 1.5 m between.
        for _ in 0..10 {
            let mut clash = false;
            for r in taken.iter() {
                clash = clash || (x - q.w / 2.0 < r[2] + 1.5 && r[0] - 1.5 < x + q.w / 2.0
                    && y - q.d / 2.0 < r[3] + 1.5 && r[1] - 1.5 < y + q.d / 2.0);
            }
            if !clash {
                break;
            }
            x += q.w + 3.0;
            y = if up { s.road(x) + set } else { s.road(x) - set };
        }
        m.place(x, y, 0.0, if up { rng.range(-0.05, 0.05) } else { PI + rng.range(-0.05, 0.05) });
        m.tint = rng.range(-60.0, 60.0) as i8;
        far_house(m, &look, &nb, &q, rng);
        m.tint = 0;
        m.place(0.0, 0.0, 0.0, 0.0);
        taken.push([x - q.w / 2.0, y - q.d / 2.0, x + q.w / 2.0, y + q.d / 2.0]);
    }
    site::country(m, s, &taken, sort, rng);
}

/// A house seen from outside only, which leaves the rooms and checks alone.
fn far_house(m: &mut Model, st: &Style, h: &home::Home, p: &home::Plans, rng: &mut Rng) {
    m.lod = 1;
    let (a, b, c, d) = (m.spaces.len(), m.doors.len(), m.checks.len(), m.spots.len());
    home::raise(m, st, h, p, rng);
    m.spaces.truncate(a);
    m.doors.truncate(b);
    m.checks.truncate(c);
    m.spots.truncate(d);
    m.lod = 0;
}

/// A larger building of today on its lot in town: the engine picks its line,
/// walls, windows and roof as for a house, and the city grows around it.
fn civic(m: &mut Model, spec: &Spec, st: &Style, prog: Program, wide: f64, fl: usize, rng: &mut Rng) -> f64 {
    let made;
    let st = if st.name == "invented" {
        let mut lock = dwell::read(&spec.moves);
        lock[dwell::OUTLINE] = Some(1);
        // Tall slabs keep to roofs that a crane can lay.
        if fl > 7 && lock[dwell::ROOF].is_none() {
            lock[dwell::ROOF] = Some([0, 1, 6, 8, 14][rng.below(5)]);
        }
        let picks = dwell::design(&lock, 0.3, rng);
        let bent = picks[dwell::LINE];
        let half = wide / 2.0 + 3.0;
        let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
        if bent == 1 {
            // The knee keeps clear of the lifts in the middle.
            let at = half * rng.range(0.3, 0.45) * if rng.chance(0.5) { 1.0 } else { -1.0 } - 6.0;
            m.axis = region::axis(at, &[(12.0, hand * rng.range(0.25, 0.33))]);
        } else if bent == 2 {
            m.axis = region::axis(-half, &[(2.0 * half, hand * half * rng.range(0.014, 0.026))]);
        } else if bent == 3 {
            let k = hand * half * rng.range(0.012, 0.022);
            m.axis = region::axis(-half, &[(half, k), (half, -k)]);
        }
        dwell::describe(m, &picks);
        let s = dwell::style(&picks, 7.5);
        made = Style { balcony: if prog == Program::Homes || prog == Program::Hotel { s.balcony } else { 0 }, ..s };
        &made
    } else {
        st
    };
    let t = slab(m, st, prog, wide, fl, rng);
    m.axis = Vec::new();
    m.look_at_rooms(t);
    let b = m.focus.unwrap_or([-40.0, -40.0, 0.0, 40.0, 40.0, t]);
    if m.lod > 0 {
        return t;
    }
    let keep = max(max(-b[0], b[3]), max(-b[1], b[4])) + 12.0;
    let _ = city::build(m, &city::Asks { x: 210.0, y: 210.0, high: if fl > 12 { fl * 2 } else { 24 }, old: 0.15, flyover: false, keep }, rng);
    t
}

/// The plot of an old house that stands alone, on level ground.
fn plot_of(m: &mut Model, bound: Bound, house: [f64; 4], plot: [f64; 4], door: f64, rng: &mut Rng) {
    if m.leaves == 0 {
        m.leaves = if m.lod > 0 { 60 } else { 700 };
    }
    croft(m, bound, house, plot, door, &|_, _| -0.02, rng);
}

/// Builds what is asked for. Rules in the request start a search for a
/// variation that keeps them.
pub fn build(spec: &Spec) -> Option<Model> {
    if spec.rules.trim().is_empty() {
        return one(spec);
    }
    let e = entry(&spec.kind)?;
    let first = asks::Try { seed: spec.seed, floors: within(spec.floors, e.floors), width: within(spec.width, e.width) };
    let open = |given: i32, r: (&'static str, i32, i32, i32)| if given == 0 && r.2 > r.1 { Some((r.1, r.2)) } else { None };
    let make = |t: asks::Try| {
        one(&Spec {
            seed: t.seed, floors: t.floors, width: t.width, rules: String::new(), kind: spec.kind.clone(), moves: spec.moves.clone(), style: spec.style.clone(), shape: spec.shape.clone(),
            build: spec.build.clone(), rooms: spec.rooms.clone(), climate: spec.climate.clone(), axis: spec.axis.clone(), parts: spec.parts.clone(), set: spec.set.clone(), land: spec.land.clone(), ..*spec
        })
    };
    asks::solve(&spec.rules, first, open(spec.floors, e.floors), open(spec.width, e.width), &make)
}

/// What the calculation of a design asks for, so that it stands.
struct Mend {
    thick: Vec<(i32, V2, f64)>,
    stout: Vec<(i32, V2, V2, f64)>,
    props: Vec<(i32, V2, f64, f64)>,
}

/// Draws a design, calculates it, and draws it again with thicker columns and
/// walls, and with more columns, where the loads ask for them.
fn one(spec: &Spec) -> Option<Model> {
    let mut best = tried(spec)?;
    // A park or a stack of halls that breaks a rule is thrown away and drawn
    // again from another number, as a designer would; the best one is kept.
    if !["complex", "water-park", "water-park-wild", "water-hall", "lagoon", "harbour"].contains(&spec.kind.as_str()) {
        return Some(best);
    }
    let broken = |m: &Model| m.checks.iter().map(|c| c.failed).sum::<usize>();
    // A stack of halls has the most to get right, and is quick to draw unless
    // it is a tower.
    for k in 1..if spec.kind == "complex" && spec.floors <= 12 { 10u64 } else if spec.kind == "complex" { 3 } else { 4 } {
        if broken(&best) == 0 {
            break;
        }
        let next = tried(&Spec {
            seed: spec.seed.wrapping_add(k * 1_000_003), rules: String::new(), kind: spec.kind.clone(), moves: spec.moves.clone(), style: spec.style.clone(), shape: spec.shape.clone(),
            build: spec.build.clone(), rooms: spec.rooms.clone(), climate: spec.climate.clone(), axis: spec.axis.clone(), parts: spec.parts.clone(), set: spec.set.clone(), land: spec.land.clone(), ..*spec
        });
        if let Some(m) = next {
            if broken(&m) < broken(&best) {
                best = m;
                best.fact("Drawn again", format!("{k} times, until fewer rules were broken"));
            }
        }
    }
    Some(best)
}

fn tried(spec: &Spec) -> Option<Model> {
    let mut mend = Mend { thick: Vec::new(), stout: Vec::new(), props: Vec::new() };
    for round in 0..12 {
        // Large buildings are first drawn without furniture, until every
        // column is strong enough, and then once more with it.
        let draft = spec.kind.starts_with("grown") && !(spec.cut > 0.0 || spec.far || round == 11);
        let mut m = drawn(spec, &mend, draft)?;
        if draft && m.thicker.is_empty() && m.stouter.is_empty() && m.propped.is_empty() {
            m = drawn(spec, &mend, false)?;
            m.thicker.clear();
            m.stouter.clear();
            m.propped.clear();
        }
        if m.thicker.is_empty() && m.stouter.is_empty() && m.propped.is_empty() || spec.cut > 0.0 || spec.far || round == 11 {
            if round > 0 {
                m.fact("Mended", format!("{} columns and {} walls made thicker and {} columns added after {} calculations", mend.thick.len(), mend.stout.len(), mend.props.len(), round));
            }
            verdict(&mut m);
            return Some(m);
        }
        for k in m.thicker.drain(..) {
            match mend.thick.iter_mut().find(|t| t.0 == k.0 && dist2(t.1, k.1) < 0.3) {
                Some(t) => t.2 = max(t.2, k.2),
                None => mend.thick.push(k),
            }
        }
        for k in m.stouter.drain(..) {
            match mend.stout.iter_mut().find(|t| t.0 == k.0 && dist2(t.1, k.1) < 0.3 && dist2(t.2, k.2) < 0.3) {
                Some(t) => t.3 = max(t.3, k.3),
                None => mend.stout.push(k),
            }
        }
        mend.props.extend(m.propped.drain(..));
    }
    None
}

/// Says whether a design meets every rule that was measured on it.
fn verdict(m: &mut Model) {
    if m.checks.is_empty() {
        return;
    }
    let bad: Vec<&str> = m.checks.iter().filter(|c| c.failed > 0).map(|c| c.rule).collect();
    let text = if bad.is_empty() {
        format!("Meets all {} rules that could be measured on it. An engineer, an architect and the authority must still approve it", m.checks.len())
    } else {
        format!("Concept only, not to be built: {} of {} rules are not met ({})", bad.len(), m.checks.len(), bad.join(", "))
    };
    m.fact("Status", text);
}

/// Walks through a finished design with the inspector, which measures the
/// model and knows nothing of how it was made, and adds what it finds to what
/// the design says about itself. Gives the number of faults.
pub fn inspected(m: &mut Model) -> usize {
    // A building cut open has no roof to find.
    if m.cut < 1.0e8 || m.lod > 0 || m.facts.iter().any(|f| f.0 == "Inspector") {
        return 0;
    }
    let found = inspect::inspect(m);
    let (mut good, mut said, mut faults) = (0, 0, 0);
    let mut text = String::new();
    for (s, t) in found.scores.iter().zip(inspect::TESTS.iter()) {
        if s.state == inspect::PASSED {
            good += 1;
        }
        if s.state == inspect::PASSED || s.state == inspect::FAILED {
            said += 1;
        }
        if s.state == inspect::FAILED && t.severity == inspect::FAULT {
            faults += s.failed;
            text.push_str(&format!("; not kept: {} ({} of {})", t.text, s.failed, s.tested));
        }
    }
    if said == 0 {
        return 0;
    }
    m.fact("Inspector", format!("{} of {} tests of the finished model passed{}", good, said, text));
    if faults > 0 {
        for f in m.facts.iter_mut() {
            if f.0 == "Status" {
                if f.1.starts_with("Meets") {
                    f.1 = format!("Concept only, not to be built: every rule of its own is met, but the inspector finds {} faults in the finished model", faults);
                } else {
                    f.1.push_str(&format!(", and the inspector finds {} faults", faults));
                }
            }
        }
    }
    faults
}

/// One drawing without mending, to measure how long each part takes.
pub fn once(spec: &Spec) -> Option<Model> {
    drawn(spec, &Mend { thick: Vec::new(), stout: Vec::new(), props: Vec::new() }, false)
}

/// Calculates the structure once more, to measure how long that takes.
pub fn again(m: &mut Model, spec: &Spec) {
    if let Some(e) = entry(&spec.kind) {
        structure(m, e);
    }
}

fn drawn(spec: &Spec, mend: &Mend, draft: bool) -> Option<Model> {
    let e = entry(&spec.kind)?;
    // Examples become the moves that they stand for.
    let words = examples::expand(&spec.kind, &spec.moves, spec.seed);
    let whole = Spec { moves: words, kind: spec.kind.clone(), style: spec.style.clone(), shape: spec.shape.clone(), build: spec.build.clone(), rooms: spec.rooms.clone(), climate: spec.climate.clone(), axis: spec.axis.clone(), parts: spec.parts.clone(), set: spec.set.clone(), land: spec.land.clone(), rules: String::new(), ..*spec };
    let spec = &whole;
    let mut m = Model::new();
    m.thick = mend.thick.clone();
    m.stout = mend.stout.clone();
    m.props = mend.props.clone();
    m.bare = draft;
    let m = &mut m;
    if spec.cut > 0.0 {
        m.cut = spec.cut;
    }
    if spec.far {
        m.lod = 1;
    }
    let mut rng = Rng::new(spec.seed);
    let rng = &mut rng;
    let fl = within(spec.floors, e.floors) as usize;
    let wide = within(spec.width, e.width) as f64;
    let name = if spec.style.is_empty() { e.style.to_string() } else { spec.style.clone() };
    let st = style(&name);
    let id = e.id;
    let planned = e.group == "Homes" || e.group == "Work and public" || e.group == "Towers";
    let mut business = false;
    let civic_ = ["apartments", "office", "hotel", "school", "hospital"].contains(&id);
    if planned && id != "pavilion" && id != "factory" && id != "city-lot" && !civic_ {
        let r = if e.group == "Towers" { wide * 1.6 } else if id == "house" { 24.0 } else { wide * 0.9 + 12.0 };
        m.ground(if id == "terrace" { 60.0 } else { r }, Mat::Grass);
    }
    let marble = Mat::Marble;
    let half = PI / 2.0;
    let height = match id {
        "water-slide" => {
            let n = if spec.floors > 0 { within(spec.floors, e.floors) as usize } else { 0 };
            crate::flume::site(m, wide / 100.0, n, rng)
        }
        "water-baths" => slides::baths(m, wide / 100.0, rng),
        "water-park" | "water-park-wild" => crate::lagoon::garden(m, wide / 100.0, rng),
        "water-hall" => crate::lagoon::build(m, wide / 100.0, rng),
        "modern-villa" => {
            let beds = if spec.beds <= 0 { 3 + rng.below(3) } else if spec.beds > 7 { 7 } else { spec.beds as usize };
            let t = crate::villa::build(m, &spec.moves, beds, wide / 100.0, rng);
            m.look_at_rooms(t);
            let sort = [0, 0, 1, 2][rng.below(4)];
            let rich = 0.55 + 0.45 * rng.unit();
            let s = site::plot(m, true, rich, sort, rng);
            m.lot = Some([s.west - 0.6, s.street + 5.9, s.east + 0.6, s.north + 0.6]);
            if m.lod == 0 {
                neighbours(m, &s, home::fabric(""), rng.range(0.0, 0.85), sort, rng);
            }
            t
        }
        "grown" | "grown-steps" | "grown-palace" => {
            let words = if !spec.parts.is_empty() {
                spec.parts.clone()
            } else if id == "grown-steps" {
                format!("steps*{}:{}", 11 + rng.below(6), 9 + rng.below(4))
            } else if id == "grown-palace" {
                format!("palace*{}:{}", 2 * (9 + rng.below(6)) + 1, 4 + rng.below(3))
            } else {
                spec.moves.clone()
            };
            let t = crate::grow::build(m, &words, rng);
            m.look_at_rooms(t);
            let s = site::plot(m, true, 0.4 + 0.5 * rng.unit(), [0, 0, 1, 2][rng.below(4)], rng);
            m.lot = Some([s.west - 0.6, s.street + 5.9, s.east + 0.6, s.north + 0.6]);
            t
        }
        _ if e.group == "Houses" => dwelling(m, spec, &st, wide, fl, rng),
        "city-lot" => parcel::build(m, &spec.parts, rng),
        "terrace" => {
            let n = wide as usize;
            let mut t = 0.0;
            for i in 0..n {
                m.place((i as f64 - (n as f64 - 1.0) / 2.0) * 9.2, 0.0, 0.0, 0.0);
                m.tint = rng.range(-70.0, 70.0) as i8;
                // One house in full, and its neighbours from outside.
                m.lod = if i == n / 2 { 0 } else { 1 };
                let (rooms, links) = (m.spaces.len(), m.doors.len());
                t = house(m, &st, 8.8, 8.4, fl, rng);
                if m.lod > 0 {
                    m.spaces.truncate(rooms);
                    m.doors.truncate(links);
                }
            }
            m.lod = 0;
            m.tint = 0;
            m.place(0.0, 0.0, 0.0, 0.0);
            m.el(Kind::Road, "street");
            m.cube(Mat::Asphalt, -46.0, -20.0, -0.05, 46.0, -11.0, 0.02);
            m.cube(Mat::Paving, -46.0, -11.0, -0.05, 46.0, -7.5, 0.13);
            t
        }
        "apartments" => civic(m, spec, &st, Program::Homes, wide, fl, rng),
        "office" => {
            business = true;
            civic(m, spec, &st, Program::Offices, wide, fl, rng)
        }
        "hotel" => civic(m, spec, &st, Program::Hotel, wide, fl, rng),
        "school" => civic(m, spec, &st, Program::School, wide, fl, rng),
        "hospital" => civic(m, spec, &st, Program::Hospital, wide, fl, rng),
        "pavilion" => {
            m.ground(34.0, Mat::Grass);
            for i in 0..16 {
                let a = i as f64 / 16.0 * TAU;
                let h = rng.range(9.0, 15.0);
                m.tree(rng.range(20.0, 30.0) * cos(a), 4.0 + 24.0 * sin(a), 0.0, h, 0, rng);
            }
            modern::pavilion(m, rng)
        }
        "factory" => {
            m.ground(60.0, Mat::Paving);
            modern::factory(m, fl)
        }
        "tower" | "tower-box" | "tower-twist" | "tower-taper" | "tower-round" | "tower-diagrid" | "tower-triangle" | "tower-organic" | "tower-homes" | "tower-joined" => {
            let set = match id {
                "tower-box" => "square,prism,upright,whole,single",
                "tower-twist" => ["twist,single", "wring,single", "fan,single", "ease,single"][rng.below(4)],
                "tower-taper" => ["taper,upright", "needle,upright", "bell,upright", "bottle,upright"][rng.below(4)],
                "tower-round" => ["circle", "ellipse", "squircle"][rng.below(3)],
                "tower-diagrid" => ["diagrid", "braces", "honeycomb", "cells"][rng.below(4)],
                "tower-triangle" => "triangle",
                "tower-organic" => ["curl", "coil", "snake", "sway"][rng.below(4)],
                "tower-joined" => ["skybridge", "ladder", "kiss", "arch", "braid", "triple-braid", "skydeck", "family", "fork", "ring", "vines"][rng.below(11)],
                _ => "",
            };
            let w = tower::Wish {
                floors: fl, width: wide, homes: id == "tower-homes", lock: moves::read(&spec.moves, moves::read(set, moves::OPEN)), reach: wide * 1.35 + 12.0,
                podium: (2 + rng.below(3), wide * 0.5 + 15.0, wide * 0.5 + 13.0),
            };
            m.place(0.0, 0.0, 0.0, 0.0);
            let t = made(m, &w, rng);
            m.look_at_rooms(t);
            if m.lod > 0 {
                return finish(m, e, spec, t, business);
            }
            // The lot is as large as the group needs.
            let b = m.focus.unwrap_or([-40.0, -40.0, 0.0, 40.0, 40.0, t]);
            let keep = max(wide * 0.5 + 24.0, max(max(-b[0], b[3]), max(-b[1], b[4])) + 14.0);
            let (_, _) = city::build(m, &city::Asks { x: 210.0, y: 210.0, high: fl * 2 / 3, old: 0.2, flyover: false, keep }, rng);
            t
        }
        "city-quarter" => quarter::build(m, &spec.moves, wide, fl, spec.seed, rng),
        "dark-cathedral" => dread::cathedral(m, &spec.moves, wide, fl, rng),
        "dark-citadel" => dread::citadel(m, &spec.moves, wide, fl, rng),
        "interior-cave" => cave::build(m, &spec.moves, wide, fl as f64, rng),
        "dream-city" => dream::build(m, &spec.moves, wide, fl, rng),
        "new-castle" => newcast::build(m, &spec.moves, wide, fl, rng),
        "castle-grown" => crate::burg::build(m, &spec.moves, &spec.land, wide, fl, rng),
        "merged" => crate::blend::build(m, &spec.parts, rng),
        "crag" => crag::build(m, &spec.moves, wide, fl, rng),
        "art-tower" => crate::bloom::tower(m, &spec.parts, &spec.moves, wide, fl, rng),
        "art-town" => crate::bloom::town(m, &spec.parts, &spec.moves, wide, fl, rng),
        "fusion" => fuse::build(m, &spec.moves, &spec.parts, wide, fl, spec.seed, rng),
        "composed" => compose::build(m, &spec.parts, wide as usize, spec.seed, rng),
        "metropolis" => metro::build(m, wide, fl as f64, rng),
        "city" => {
            let (t, _) = city::build(m, &city::Asks { x: wide, y: wide * 0.8, high: fl, old: 0.0, flyover: false, keep: 0.0 }, rng);
            t
        }
        "shenzhen" => {
            let (t, _) = city::build(m, &city::Asks { x: wide, y: wide * 0.8, high: fl, old: 0.42, flyover: true, keep: 0.0 }, rng);
            t
        }
        "real-city" => crate::real::build(m, &spec.moves, &spec.parts, wide, fl, rng),
        "lagoon" => crate::lagoon::build(m, wide / 100.0, rng),
        "harbour" => crate::harbour::build(m, wide / 100.0, rng),
        "showroom" => crate::showroom::build(m, &spec.moves, wide, rng),
        "complex" => crate::complex::build(m, wide / 100.0, fl, &crate::dials::Dials::read(crate::dials::of("complex"), &spec.set), rng),
        "within" => crate::within::build(m, fl as usize, wide / 100.0, &crate::dials::Dials::read(crate::dials::of("within"), &spec.set), rng),
        "park-book" => {
            let words = if spec.parts.is_empty() { spec.moves.clone() } else { spec.parts.clone() };
            crate::lagoon::from_book(m, &words, rng)
        }
        _ if e.group == "Towers" => {
            business = true;
            let form = match id {
                "tower-setback" => Form::Setback,
                "tower-twist" => Form::Twist,
                "tower-taper" => Form::Taper,
                "tower-round" => Form::Round,
                "tower-diagrid" => Form::Diagrid,
                "tower-triangle" => Form::Triangle,
                "tower-organic" => Form::Organic,
                _ => Form::Box,
            };
            tower(m, &st, form, fl, wide, false, rng)
        }
        "temple-doric" => {
            m.ground(60.0, Mat::Earth);
            historic::temple(m, Mat::Limestone, fl, 1, 2, 1.3)
        }
        "temple-ionic" => {
            m.ground(60.0, Mat::Earth);
            historic::temple(m, marble, fl, 2, 1, 1.05)
        }
        "temple-corinthian" => {
            m.ground(70.0, Mat::Paving);
            historic::temple(m, marble, fl, 3, 0, 1.2)
        }
        "pantheon" => {
            m.ground(70.0, Mat::Paving);
            historic::pantheon(m)
        }
        "amphitheatre" => {
            m.ground(wide * 1.5, Mat::Paving);
            historic::amphitheatre(m, wide / 100.0)
        }
        "aqueduct" => {
            m.ground(fl as f64 * 16.0, Mat::Grass);
            historic::aqueduct(m, fl)
        }
        "arch" => {
            m.ground(32.0, Mat::Paving);
            historic::triumphal_arch(m)
        }
        "villa" => {
            m.ground(48.0, Mat::Grass);
            historic::palladian(m)
        }
        "cathedral" => {
            m.ground(110.0, Mat::Paving);
            historic::cathedral(m, fl)
        }
        "church" => {
            m.ground(wide * 3.4, Mat::Grass);
            historic::church(m, Mat::Stone, Mat::ClayTile, wide, wide * 2.5, false)
        }
        "stave-church" => {
            m.ground(32.0, Mat::Grass);
            for i in 0..9 {
                let a = i as f64 / 9.0 * TAU;
                let h = rng.range(9.0, 15.0);
                m.tree(24.0 * cos(a), 24.0 * sin(a), 0.0, h, 1, rng);
            }
            folk::stave_church(m)
        }
        "byzantine" => {
            m.ground(62.0, Mat::Paving);
            historic::domed(m, 0)
        }
        "mosque" => {
            m.ground(98.0, Mat::Paving);
            historic::domed(m, fl)
        }
        "shikhara" => {
            m.ground(44.0, Mat::Earth);
            historic::shikhara(m)
        }
        "pagoda" => {
            m.ground(26.0, Mat::Paving);
            folk::pagoda(m, fl, false)
        }
        "pagoda-timber" => {
            m.ground(26.0, Mat::Paving);
            folk::pagoda(m, fl, true)
        }
        "hall" => {
            m.ground(fl as f64 * 5.0 + 12.0, Mat::Paving);
            folk::hall(m, fl, false, Mat::Slate)
        }
        "palace-hall" => {
            m.ground(fl as f64 * 5.0 + 24.0, Mat::Paving);
            folk::hall(m, fl, true, Mat::Gold)
        }
        "pyramid" => {
            m.ground(wide * 2.6, Mat::Earth);
            historic::pyramid(m, 0, wide)
        }
        "step-pyramid" => {
            m.ground(wide * 2.4, Mat::Grass);
            historic::pyramid(m, 1, wide)
        }
        "ziggurat" => {
            m.ground(wide * 2.4, Mat::Earth);
            historic::pyramid(m, 2, wide)
        }
        "castle" => {
            m.ground(wide * 2.0, Mat::Grass);
            historic::castle(m, wide, rng)
        }
        "yurt" => {
            m.ground(13.0, Mat::Grass);
            folk::round_house(m, 0, 0.0, 0.0, 3.2, -half)
        }
        "igloo" => {
            m.ground(12.0, Mat::Snow);
            folk::round_house(m, 3, 0.0, 0.0, 2.2, -half)
        }
        "tipi" => {
            m.ground(12.0, Mat::Grass);
            folk::round_house(m, 4, 0.0, 0.0, 2.6, -half)
        }
        "trullo" => {
            m.ground(20.0, Mat::Earth);
            folk::round_house(m, 1, 0.0, 0.0, 3.2, -half);
            folk::round_house(m, 1, 5.2, 1.6, 2.7, -half);
            folk::round_house(m, 1, -4.6, 2.4, 2.4, -half);
            folk::round_house(m, 1, 0.8, 5.0, 2.8, half)
        }
        "rondavel" => {
            m.ground(18.0, Mat::Earth);
            folk::round_house(m, 2, 0.0, 3.0, 3.1, -half);
            folk::round_house(m, 2, -7.4, -1.0, 2.4, 0.2);
            folk::round_house(m, 2, 7.2, -1.4, 2.6, PI - 0.3)
        }
        "longhouse" => {
            m.ground(28.0, Mat::Grass);
            plot_of(m, Bound::Wattle, [-14.6, -4.6, 14.6, 4.6], [-19.0, -13.0, 19.0, 15.0], -7.0, rng);
            folk::longhouse(m)
        }
        "stilt-house" => {
            m.ground(30.0, Mat::Earth);
            folk::stilt_house(m, true)
        }
        "riad" => {
            m.ground(24.0, Mat::Earth);
            folk::riad(m)
        }
        "minka" => {
            m.ground(18.0, Mat::Grass);
            plot_of(m, Bound::Bamboo, [-6.6, -5.4, 6.6, 5.4], [-11.0, -11.0, 11.0, 13.0], 3.0, rng);
            folk::japanese_house(m)
        }
        "windmill" => {
            m.ground(26.0, Mat::Grass);
            plot_of(m, Bound::Stone, [-7.0, -7.0, 7.0, 7.0], [-14.0, -14.0, 14.0, 15.0], 0.0, rng);
            folk::windmill(m)
        }
        "lighthouse" => folk::lighthouse(m),
        "geodesic" => {
            m.ground(wide * 2.0, Mat::Grass);
            modern::geodesic(m, wide, fl)
        }
        "shell" => {
            m.ground(wide * 2.0, Mat::Paving);
            modern::shell(m, fl, wide)
        }
        "sails" => {
            m.el(Kind::Terrain, "harbour");
            m.drum(Mat::Water, 0.0, 0.0, 130.0, -0.8, -0.05, 64);
            modern::sails(m)
        }
        "freeform" => {
            m.ground(80.0, Mat::Paving);
            modern::freeform(m, spec.seed)
        }
        "stadium" => {
            m.ground(140.0, Mat::Paving);
            modern::stadium(m)
        }
        "glasshouse" => {
            m.ground(46.0, Mat::Grass);
            modern::glasshouse(m)
        }
        "bridge-suspension" => modern::suspension_bridge(m, wide),
        "bridge" | "bridge-foot" | "bridge-city" => {
            let set = match id {
                "bridge-foot" => ["foot-deck", "foot-deck", "garden-deck", "tube-deck"][rng.below(4)],
                "bridge-city" => ["house-deck", "market-deck", "garden-deck"][rng.below(3)],
                _ => "",
            };
            bridge::build(m, &format!("{},{}", set, spec.moves), wide, fl as f64, rng)
        }
        "landmark" => landmark::build(m, &spec.moves, wide, fl as f64, rng),
        "arcology" | "sky-city" | "space-elevator" => {
            let set = match id {
                "sky-city" => ["linked", "ring-deck", "linked", "loop"][rng.below(4)],
                "space-elevator" => ["tether,sea,waisted", "tether,sea,ziggurat", "tether,sea,mountain", "tether,sea,orb"][rng.below(4)],
                _ => "",
            };
            arcology::build(m, &format!("{},{}", set, spec.moves), wide, fl as f64, rng)
        }
        "keep" | "castle-hill" | "castle-moat" | "castle-ridge" | "chateau" | "castle-japan" | "tomb-garden" | "mosque-court" | "abbey-mount" | "palace-hill" | "walled-city" | "fort-star" => {
            let set = match id {
                "castle-hill" => ["hill-ward", "concentric", "hill-ward,snow-peaks"][rng.below(3)],
                "castle-moat" => ["four-square,wet-moat", "four-square,lake-isle"][rng.below(2)],
                "castle-ridge" => "ridge-castle",
                "chateau" => ["grand-chateau", "grand-chateau", "river-gallery"][rng.below(3)],
                "castle-japan" => "stone-bases",
                "tomb-garden" => "garden-tomb",
                "mosque-court" => ["hypostyle", "domed-precinct"][rng.below(2)],
                "abbey-mount" => "mount-abbey",
                "palace-hill" => "hill-palace",
                "walled-city" => "walled-town",
                "fort-star" => "star-fort",
                _ => "",
            };
            keep::build(m, &format!("{},{}", set, spec.moves), wide, fl, spec.seed, rng)
        }
        "space-station" => space::build(m, &spec.moves, wide, false, rng),
        "space-colony" => space::build(m, &spec.moves, wide, true, rng),
        "station-graph" => { graph3d::build_catalogue(m, fl, spec.seed); 0.0 }
        "any-house-3d" => {
            graph3d::structures::StructureGraph::mixed(spec.seed, fl).ok()?.build_into(m);
            m.top
        }
        "interior" | "interior-atrium" | "interior-library" | "interior-museum" | "interior-concert" | "interior-station" | "interior-chapel" | "interior-garden" | "interior-metro" | "interior-living" => {
            let set = match id {
                "interior-atrium" => ["atrium", "leaning-floors", "canyon-hall", "eye", "rotunda"][rng.below(5)],
                "interior-library" => ["library-use,shelf-wall", "library-use,atrium,shelf-wall", "library-use,column-forest", "library-use,book-tower", "library-use,arcades", "library-use,portals,nave"][rng.below(6)],
                "interior-museum" => ["museum-use,cycloids", "museum-use,rotunda", "museum-use,nave", "museum-use,filigree,round-room", "museum-use,north-lights", "museum-use,glass-net"][rng.below(6)],
                "interior-concert" => "vineyard,concert-use",
                "interior-station" => ["terminal-use,bamboo-waves", "terminal-use,funnels", "terminal-use,spine-light", "terminal-use,glass-net", "terminal-use,fold-roof", "terminal-use,glulam"][rng.below(6)],
                "interior-chapel" => ["chapel-use,crown-ribs,round-room", "chapel-use,cross-wall,nave,plain-ceiling", "chapel-use,pointed,aisles", "chapel-use,copper-disc,rough-rock,round-room", "chapel-use,tents,nave", "chapel-use,star-vaults,aisles", "chapel-use,fold-roof"][rng.below(7)],
                "interior-garden" => ["garden-use,vortex,round-room,waterfall", "garden-use,hex-dome,round-room", "garden-use,glass-net", "garden-use,glulam,nave"][rng.below(4)],
                "interior-metro" => ["metro-use,grotto,rock-roof,red-rock", "metro-use,nave", "metro-use,aisles", "metro-use,grotto,rock-roof,rough-rock"][rng.below(4)],
                "interior-living" => ["salon,home-use", "salon,home-use,joists", "sunken,lounge-use", "sunken,home-use"][rng.below(4)],
                _ => "",
            };
            hall::build(m, &format!("{},{}", set, spec.moves), wide, fl as f64, rng)
        }
        "room" => chamber::build(m, &spec.moves, wide, rng),
        "room-merge" => chamber::merged(m, &spec.parts, &spec.moves, wide, rng),
        "village" => settle::village(m, Region::English, fl, spec.seed, rng),
        "village-nordic" => settle::village(m, Region::Nordic, fl, spec.seed, rng),
        "village-mediterranean" => settle::village(m, Region::Mediterranean, fl, spec.seed, rng),
        "village-japanese" => settle::village(m, Region::Japanese, fl, spec.seed, rng),
        "village-chinese" => settle::village(m, Region::Chinese, fl, spec.seed, rng),
        "village-african" => settle::village(m, Region::African, fl, spec.seed, rng),
        "village-trulli" => settle::village(m, Region::Trulli, fl, spec.seed, rng),
        "camp-steppe" => settle::village(m, Region::Steppe, fl, spec.seed, rng),
        "village-water" => settle::village(m, Region::Water, fl, spec.seed, rng),
        "town" => settle::walled_town(m, fl, rng),
        _ => return None,
    };
    finish(m, e, spec, height, business)
}

/// Sizes the structure, by the ways of building that the type allows.
fn structure(m: &mut Model, e: &Entry) {
    let old = ["Classical", "Sacred", "Ancient", "Castles and palaces", "Vernacular"].contains(&e.group)
        && e.id != "new-castle"
        || ["hall-house", "burgess-house", "byre-house", "domus", "siheyuan"].contains(&e.id);
    let light = !m.cast && e.group == "Houses" || e.id == "terrace" || e.id == "pavilion";
    let trade = if old { bones::Trade::Old } else if light { bones::Trade::Light } else { bones::Trade::Frame };
    let alone = ["Houses", "Homes", "Work and public", "Towers", "Grown"].contains(&e.group) && e.id != "estate" && e.id != "tower-joined" && e.id != "city-lot";
    // A room without the building round it, and places off the Earth, have no
    // structure to follow.
    if e.group == "Interiors" || e.group == "Space" || e.id == "room-merge" {
        m.fact("Structure", "Not calculated for a single room".to_string());
        return;
    }
    if e.group == "Water" || e.id == "park-book" {
        // The frames of a water park are sized in its own module, from the
        // load each flume support and each platform really carries, and the
        // answer is in the facts. The building lane's calculation is for
        // walls and floors, which a park has few of.
        m.fact("Structure", "Flume supports, the tower frame and the roof are sized in the water module, by yield and by Euler buckling; see Supports and Hall".to_string());
        return;
    }
    bones::stand(m, trade, light || old, alone);
}

/// Columns that the last calculation asked for, where a floor or a wall found
/// no support.
fn props(m: &mut Model, e: &Entry) {
    if m.props.is_empty() || !m.axis.is_empty() {
        return;
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    let mat = if ["Classical", "Sacred", "Ancient", "Castles and palaces"].contains(&e.group) { Mat::Stone } else { Mat::Concrete };
    for q in m.props.clone() {
        m.storey = q.0;
        m.el(Kind::Column, "added column");
        let mut side: f64 = if mat == Mat::Stone { 0.6 } else { 0.4 };
        for k in m.thick.iter() {
            if k.0 == q.0 && dist2(k.1, q.1) < 0.4 {
                side = max(side, k.2);
            }
        }
        m.bar(mat, p3(q.1.x, q.1.y, q.2), p3(q.1.x, q.1.y, q.2 + q.3 - 0.3), side, side);
    }
    m.close();
}

/// Checks and measures what was built, and hands it over.
fn finish(m: &mut Model, e: &Entry, spec: &Spec, height: f64, business: bool) -> Option<Model> {
    m.close();
    m.title = e.name.to_string();
    if e.group == "Settlements" {
        m.spaces.clear();
        m.doors.clear();
        m.storeys.clear();
        m.plan.clear();
        m.checks.clear();
    } else if !spec.far && e.id != "composed" {
        props(m, e);
        audit(m, business, spec.kind == "city-quarter");
        structure(m, e);
        if e.group == "Houses" {
            living::note(m);
        }
    }
    // The highest point that was built, spires and towers included.
    let mut top: f64 = 0.0;
    for el in m.elems.iter() {
        if el.kind == Kind::Terrain || el.kind == Kind::Tree || e.group == "Settlements" {
            continue;
        }
        for r in el.ranges.iter() {
            for v in r.start..r.start + r.count {
                let q = &m.bufs[r.mat].pos;
                // A city around the building does not count.
                if let Some(f) = m.focus {
                    let (x, y) = (q[v * 3] as f64, q[v * 3 + 1] as f64);
                    if x < f[0] - 1.0 || y < f[1] - 1.0 || x > f[3] + 1.0 || y > f[4] + 1.0 {
                        continue;
                    }
                }
                top = max(top, q[v * 3 + 2] as f64);
            }
        }
    }
    let height = max(top, if e.group == "Settlements" { height } else { 0.0 });
    m.top = height;
    m.fact("Height", format!("{} m", (height * 10.0) as i64 as f64 / 10.0));
    // The services know the use of the building, and need its height.
    if e.group != "Settlements" && !spec.far && e.id != "composed" {
        crate::services::serve(m, e.id, e.group, &spec.climate);
    }
    m.lod = 0;
    let out = std::mem::replace(m, Model::new());
    Some(out)
}
