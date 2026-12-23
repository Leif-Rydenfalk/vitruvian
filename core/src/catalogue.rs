//! Everything that can be asked for, and the way from a request to a model.

use crate::audit::audit;
use crate::folk;
use crate::historic;
use crate::math::*;
use crate::model::*;
use crate::modern;
use crate::planned::*;
use crate::settle::{self, Region};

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
    "house" "House" "Homes" "Any style" ("Storeys", 1, 4, 2), ("Width", 8, 18, 11), "georgian";
    "terrace" "Terraced houses" "Homes" "Any style" ("Storeys", 2, 5, 3), ("Houses", 2, 9, 5), "victorian";
    "apartments" "Apartment block" "Homes" "Any style" ("Storeys", 2, 16, 6), ("Width", 30, 90, 46), "haussmann";
    "pavilion" "Cantilevered house" "Homes" "1930s America" NO, NO, "";
    "office" "Office building" "Work and public" "Any style" ("Storeys", 2, 16, 6), ("Width", 30, 90, 52), "international";
    "hotel" "Hotel" "Work and public" "Any style" ("Storeys", 2, 16, 8), ("Width", 30, 90, 50), "art-deco";
    "school" "School" "Work and public" "Any style" ("Storeys", 1, 5, 3), ("Width", 40, 100, 62), "brutalist";
    "hospital" "Hospital" "Work and public" "Any style" ("Storeys", 2, 12, 5), ("Width", 40, 100, 70), "bauhaus";
    "factory" "Sawtooth factory" "Work and public" "19th century" ("Bays", 3, 12, 7), NO, "";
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
    "bridge" "Suspension bridge" "Shells and spans" "20th century" NO, ("Span", 200, 1280, 480), "";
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
    "city" "Modern city" "Settlements" "After 1916" ("Blocks a side", 3, 9, 6), NO, "";
}

pub struct Spec {
    pub kind: String,
    pub style: String,
    pub seed: u64,
    pub floors: i32,
    pub width: i32,
}

/// Reads `kind=house;style=georgian;seed=3;floors=2;width=11`.
pub fn parse(text: &str) -> Spec {
    let mut s = Spec { kind: "house".to_string(), style: String::new(), seed: 1, floors: 0, width: 0 };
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

pub fn build(spec: &Spec) -> Option<Model> {
    let e = entry(&spec.kind)?;
    let mut m = Model::new();
    let m = &mut m;
    let mut rng = Rng::new(spec.seed);
    let rng = &mut rng;
    let fl = within(spec.floors, e.floors) as usize;
    let wide = within(spec.width, e.width) as f64;
    let name = if spec.style.is_empty() { e.style.to_string() } else { spec.style.clone() };
    let st = style(&name);
    let id = e.id;
    let planned = e.group == "Homes" || e.group == "Work and public" || e.group == "Towers";
    let mut business = false;
    if planned && id != "pavilion" && id != "factory" {
        let r = if e.group == "Towers" { wide * 1.6 } else if id == "house" { 24.0 } else { wide * 0.9 + 12.0 };
        m.ground(if id == "terrace" { 60.0 } else { r }, Mat::Grass);
    }
    let marble = Mat::Marble;
    let half = PI / 2.0;
    let height = match id {
        "house" => {
            let d = rng.range(7.8, 9.6);
            m.el(Kind::Road, "path");
            m.cube(Mat::Paving, -0.7, -20.0, -0.05, 0.7, -d / 2.0 - 0.2, 0.03);
            let t = house(m, &st, wide, d, fl, rng);
            for (x, y) in [(-15.0, -9.0), (14.0, 8.0), (-12.0, 12.0), (15.5, -11.0)] {
                let h = rng.range(5.0, 9.0);
                m.tree(x + rng.range(-1.0, 1.0), y, 0.0, h, if st.name == "nordic" { 1 } else { 0 }, rng);
            }
            t
        }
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
        "apartments" => slab(m, &st, Program::Homes, wide, fl, rng),
        "office" => {
            business = true;
            slab(m, &st, Program::Offices, wide, fl, rng)
        }
        "hotel" => slab(m, &st, Program::Hotel, wide, fl, rng),
        "school" => slab(m, &st, Program::School, wide, fl, rng),
        "hospital" => slab(m, &st, Program::Hospital, wide, fl, rng),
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
        "tower-homes" => tower(m, &st, Form::Box, fl, wide, true, rng),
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
            folk::japanese_house(m)
        }
        "windmill" => {
            m.ground(26.0, Mat::Grass);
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
        "bridge" => modern::suspension_bridge(m, wide),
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
        _ => settle::city(m, fl, rng),
    };
    m.close();
    m.title = e.name.to_string();
    if e.group == "Settlements" {
        m.spaces.clear();
        m.doors.clear();
        m.storeys.clear();
        m.plan.clear();
        m.checks.clear();
    } else {
        audit(m, business);
    }
    // The highest point that was built, spires and towers included.
    let mut top = 0.0;
    for el in m.elems.iter() {
        if el.kind == Kind::Terrain || el.kind == Kind::Tree || e.group == "Settlements" {
            continue;
        }
        for r in el.ranges.iter() {
            for v in r.start..r.start + r.count {
                top = max(top, m.bufs[r.mat].pos[v * 3 + 2] as f64);
            }
        }
    }
    let height = max(top, if e.group == "Settlements" { height } else { 0.0 });
    m.fact("Height", format!("{} m", (height * 10.0) as i64 as f64 / 10.0));
    m.lod = 0;
    let out = std::mem::replace(m, Model::new());
    Some(out)
}
