//! Every rule that chooses a number can also be told that number.
//!
//! A design first draws all its numbers from its seed. What is asked for by
//! name in `set=` then takes the place of what was drawn, and nothing else
//! changes its draw, so that one slider moves one thing. The engine says back
//! which number each of them has, so that a slider can start from there.

use std::cell::RefCell;

pub struct Dial {
    pub id: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub lo: f64,
    pub hi: f64,
    pub step: f64,
}

const fn d(id: &'static str, group: &'static str, label: &'static str, lo: f64, hi: f64, step: f64) -> Dial {
    Dial { id, group, label, lo, hi, step }
}

/// What can be set in the complex.
pub const COMPLEX: &[Dial] = &[
    d("site.wide", "What is given", "Land from west to east, m", 40.0, 200.0, 1.0),
    d("site.deep", "What is given", "Land from south to north, m", 40.0, 200.0, 1.0),
    d("glass.count", "What is given", "Sheets of glass at hand", 50.0, 6000.0, 50.0),
    d("level.area", "Building", "Floor area of a level, m2", 900.0, 9000.0, 100.0),
    d("level.height", "Building", "Height of a level, m", 3.6, 8.0, 0.1),
    d("level.less", "Building", "Narrower for each level up, percent", -6.0, 12.0, 0.5),
    d("level.twist", "Building", "Turned for each level up, degrees", -10.0, 10.0, 0.5),
    d("level.sway", "Building", "Levels pushed out over each other, m", 0.0, 9.0, 0.5),
    d("limbs.even", "Building", "Wings that reach the top, percent", 0.0, 100.0, 5.0),
    d("hall.count", "Halls and parks", "Halls", 1.0, 7.0, 1.0),
    d("hall.wide", "Halls and parks", "Radius of the great hall, m", 9.0, 34.0, 0.5),
    d("park.every", "Halls and parks", "Levels between one park and the next", 2.0, 10.0, 1.0),
    d("park.mouth", "Halls and parks", "Opening down to the next park, m", 5.0, 16.0, 0.5),
    d("park.less", "Halls and parks", "Each park narrower than the one below, percent", 0.0, 20.0, 1.0),
    d("hall.step", "Halls and parks", "Wider for each level down, m", 0.0, 1.6, 0.1),
    d("hall.gallery", "Halls and parks", "Width of the galleries, m", 2.2, 6.0, 0.1),
    d("hall.bridges", "Halls and parks", "Bridges, percent of the levels", 0.0, 100.0, 5.0),
    d("hall.homes", "Halls and parks", "Halls kept for homes, farms and markets", 0.0, 4.0, 1.0),
    d("slide.most", "Slides", "Slides in each hall, at the most", 0.0, 30.0, 1.0),
    d("slide.through", "Slides", "Slides on through to a park below, at the most", 0.0, 8.0, 1.0),
    d("slide.open", "Slides", "Liking for open slides", -5.0, 5.0, 0.5),
    d("slide.tube", "Slides", "Liking for closed tubes", -5.0, 5.0, 0.5),
    d("slide.raft", "Slides", "Liking for rafts and tubes to sit in", -5.0, 5.0, 0.5),
    d("slide.great", "Slides", "Liking for funnels, bowls and walls", -5.0, 5.0, 0.5),
    d("slide.loop", "Slides", "Liking for loops and drops", -5.0, 5.0, 0.5),
    d("water.share", "Water", "Water, percent of the hall floor", 0.0, 60.0, 1.0),
    d("water.deep", "Water", "Depth of the pools, m", 0.2, 1.4, 0.05),
    d("water.round", "Water", "Waves in the edge of the pools", 0.0, 1.2, 0.05),
    d("room.size", "Rooms", "Size of a room, m2", 45.0, 420.0, 5.0),
    d("room.mix", "Rooms", "How unlike in size, percent", 0.0, 70.0, 5.0),
    d("room.long", "Rooms", "How long and narrow", 0.7, 1.7, 0.05),
    d("way.wide", "Rooms", "Width of the corridors, m", 2.2, 6.0, 0.1),
    d("way.wind", "Rooms", "How much the corridors wind", 0.0, 3.0, 0.1),
    d("post.apart", "Structure", "Between the columns, m", 5.5, 10.0, 0.1),
    d("roof.rise", "Structure", "Rise of the glass roofs, percent", 8.0, 45.0, 1.0),
    d("air.flow", "Air", "Air for each m2, litres a second", 2.0, 10.0, 0.5),
    d("exit.canopy", "Way in and out", "Roof over the doors reaches out, m", 0.8, 5.0, 0.1),
    d("exit.path", "Way in and out", "Width of the paths outside, m", 2.0, 8.0, 0.2),
    d("window.form", "Windows and walls", "Kind: 0 single, 1 flowing band, 2 net of cells, 3 pebbles", 0.0, 3.0, 1.0),
    d("window.wide", "Windows and walls", "Distance between windows, m", 1.6, 12.0, 0.1),
    d("window.share", "Windows and walls", "Glass, percent of the wall", 8.0, 92.0, 1.0),
    d("window.round", "Windows and walls", "Shape: 1 a diamond, 2 round, 6 nearly square", 1.1, 6.0, 0.1),
    d("window.lean", "Windows and walls", "Windows lean, percent", -70.0, 70.0, 2.0),
    d("window.egg", "Windows and walls", "Wider below or above", -0.7, 0.7, 0.05),
    d("window.wild", "Windows and walls", "How unlike the windows are, percent", 0.0, 90.0, 5.0),
    d("glass.panel", "What is given", "Width of a sheet of glass, m", 0.8, 2.6, 0.1),
    d("glass.high", "What is given", "Height of a sheet of glass, m", 0.8, 6.0, 0.1),
    d("brow.deep", "Windows and walls", "Overhang above each level, m", 0.0, 2.4, 0.1),
    d("brow.wave", "Windows and walls", "How much the overhang swells, percent", 0.0, 100.0, 5.0),
    d("brow.green", "Windows and walls", "Planted edge, percent of the length", 0.0, 100.0, 5.0),
    d("tree.roof", "Trees and ground", "Trees on the terraces, percent of the columns", 0.0, 100.0, 5.0),
    d("tree.high", "Trees and ground", "Height of the trees, m", 3.0, 16.0, 0.5),
    d("tree.count", "Trees and ground", "Trees round the building", 0.0, 140.0, 5.0),
    d("hill.high", "Trees and ground", "Height of the hills, m", 0.0, 26.0, 1.0),
    d("hill.wide", "Trees and ground", "Width of a hill, m", 14.0, 70.0, 2.0),
];

/// What can be set in the inside without an outside.
pub const WITHIN: &[Dial] = &[
    d("place.count", "The whole", "Spaces", 2.0, 120.0, 1.0),
    d("place.size", "The whole", "Size of the spaces, percent", 50.0, 250.0, 5.0),
    d("place.high", "The whole", "Height of the spaces, percent", 60.0, 250.0, 5.0),
    d("place.down", "The whole", "Ways that go down, percent", 0.0, 100.0, 5.0),
    d("place.deep", "The whole", "Deepest floor, m below the start", 0.0, 300.0, 5.0),
    d("place.loops", "The whole", "Doors that lead round, percent of the spaces", 0.0, 200.0, 5.0),
    d("way.long", "Hallways", "Length, m", 6.0, 90.0, 1.0),
    d("way.wide", "Hallways", "Width, m", 1.6, 8.0, 0.1),
    d("like.pools", "How often", "Pool rooms", 0.0, 6.0, 0.1),
    d("like.flood", "How often", "Flooded halls", 0.0, 6.0, 0.1),
    d("like.wood", "How often", "Woods under lamps", 0.0, 6.0, 0.1),
    d("like.columns", "How often", "Halls of columns", 0.0, 6.0, 0.1),
    d("like.slides", "How often", "Slide halls", 0.0, 6.0, 0.1),
    d("like.park", "How often", "Water parks", 0.0, 6.0, 0.1),
    d("like.memory", "How often", "Rooms from childhood", 0.0, 6.0, 0.1),
    d("like.village", "How often", "Villages", 0.0, 6.0, 0.1),
    d("like.bowls", "How often", "Skate parks", 0.0, 6.0, 0.1),
    d("like.sunken", "How often", "Sunken halls", 0.0, 6.0, 0.1),
    d("like.court", "How often", "Courts with galleries", 0.0, 6.0, 0.1),
    d("like.grotto", "How often", "Grottos", 0.0, 6.0, 0.1),
    d("like.books", "How often", "Libraries", 0.0, 6.0, 0.1),
    d("like.arena", "How often", "Arenas", 0.0, 6.0, 0.1),
    d("like.garden", "How often", "Winter gardens", 0.0, 6.0, 0.1),
    d("slide.most", "Slides and water", "Slides in each hall, at the most", 0.0, 60.0, 1.0),
    d("park.count", "The parks", "Water parks, at the most", 0.0, 6.0, 1.0),
    d("park.halls", "The parks", "Halls that run together to one park", 1.0, 6.0, 1.0),
    d("park.towers", "The parks", "Slide towers", 0.0, 12.0, 1.0),
    d("park.lagoons", "The parks", "Lagoons", 0.0, 5.0, 1.0),
    d("park.gardens", "The parks", "Gardens", 0.0, 5.0, 1.0),
    d("park.pools", "The parks", "Pools to play in", 0.0, 10.0, 1.0),
    d("park.rides", "The parks", "Great rides", 0.0, 14.0, 1.0),
    d("park.rails", "The parks", "Coasters and trains round the hall", 0.0, 4.0, 1.0),
    d("park.decks", "The parks", "Terraces that widen the galleries", 0.0, 16.0, 1.0),
    d("park.walks", "The parks", "Raised paths across the hall", 0.0, 10.0, 1.0),
    d("park.hill", "The parks", "Height of the hills, m", 0.0, 14.0, 0.5),
    d("park.thick", "The parks", "How many things stand in it, percent", 0.0, 300.0, 10.0),
    d("slide.ways", "Slides and water", "Ways down that are slides, percent", 0.0, 100.0, 5.0),
    d("gallery.most", "Slides and water", "Galleries in a hall, at the most", 1.0, 20.0, 1.0),
    d("water.share", "Slides and water", "Water, percent of the floor", 0.0, 90.0, 1.0),
    d("light.bright", "Light and colour", "Brightness, percent", 10.0, 250.0, 5.0),
    d("light.warm", "Light and colour", "Warmth of the lamps", -100.0, 150.0, 5.0),
    d("light.dark", "Light and colour", "Dark places, percent", 0.0, 100.0, 5.0),
    d("light.apart", "Light and colour", "Between the lamps, m", 1.6, 12.0, 0.1),
    d("light.lava", "Light and colour", "Arenas with red-lit water, percent", 0.0, 100.0, 5.0),
    d("light.missing", "Light and colour", "Lamps that are out, percent", 0.0, 90.0, 5.0),
    d("colour.strong", "Light and colour", "Strength of the colours, percent", 0.0, 100.0, 5.0),
    d("tree.count", "Things", "Trees in a green place", 0.0, 80.0, 1.0),
    d("thing.thick", "Things", "Loose things for each 100 m2", 0.0, 6.0, 0.1),
];

/// The dials of a type of building.
pub fn of(kind: &str) -> &'static [Dial] {
    match kind {
        "complex" => COMPLEX,
        "within" => WITHIN,
        _ => &[],
    }
}

/// What was asked for, and what each of them came to be.
pub struct Dials {
    list: &'static [Dial],
    asked: Vec<(String, f64)>,
    used: RefCell<Vec<(&'static str, f64)>>,
}

impl Dials {
    /// Reads `hall.wide=22,level.area=3000`. Names nobody knows are left out.
    pub fn read(list: &'static [Dial], text: &str) -> Dials {
        let mut asked = Vec::new();
        for part in text.split(',') {
            let Some((id, v)) = part.split_once('=') else { continue };
            let (Some(d), Ok(v)) = (list.iter().find(|d| d.id == id.trim()), v.trim().parse::<f64>()) else { continue };
            if v.is_finite() {
                asked.push((d.id.to_string(), v.max(d.lo).min(d.hi)));
            }
        }
        Dials { list, asked, used: RefCell::new(Vec::new()) }
    }
    pub fn asked(&self, id: &str) -> bool {
        self.asked.iter().any(|a| a.0 == id)
    }
    /// The number that was asked for, or else the one that was drawn.
    pub fn get(&self, id: &str, drawn: f64) -> f64 {
        let d = self.list.iter().find(|d| d.id == id).expect("a dial that is on the list");
        let v = self.asked.iter().find(|a| a.0 == id).map(|a| a.1).unwrap_or(drawn);
        let mut used = self.used.borrow_mut();
        if !used.iter().any(|u| u.0 == d.id) {
            used.push((d.id, v));
        }
        v
    }
    pub fn say(&self) -> String {
        self.used.borrow().iter().map(|u| format!("{}={:.2}", u.0, u.1)).collect::<Vec<String>>().join(",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dial_takes_the_place_of_the_draw_and_stays_in_its_bounds() {
        let d = Dials::read(COMPLEX, "hall.wide=22,level.height=900,nonsense=3,room.size=x");
        assert_eq!(d.get("hall.wide", 11.0), 22.0);
        assert_eq!(d.get("level.height", 5.0), 8.0);
        assert_eq!(d.get("room.size", 120.0), 120.0);
        assert!(d.say().starts_with("hall.wide=22.00,level.height=8.00"));
    }

    #[test]
    fn every_dial_has_a_name_of_its_own_and_room_to_move() {
        for (i, d) in COMPLEX.iter().enumerate() {
            assert!(d.lo < d.hi && d.step > 0.0 && d.step < d.hi - d.lo, "{}", d.id);
            assert!(COMPLEX.iter().skip(i + 1).all(|o| o.id != d.id), "{}", d.id);
        }
    }
}
