//! Building types as books of rules, and how books are merged.
//!
//! A type is not a shape here. It is a list of wishes, each with the range
//! that satisfies it, how much the type depends on it, and the reason for it.
//! Merging two types merges their wishes, one by one:
//!
//! - the ranges overlap: one value satisfies both (`agree`);
//! - only one type has the wish: it is kept (`add`);
//! - they contradict each other, and the same wish can be met elsewhere, such
//!   as higher up or towards the court: the type that depends on it more keeps
//!   the place, and the other moves (`move`);
//! - they contradict each other everywhere: they meet in between (`meet`);
//! - the building code has the last word (`law`).
//!
//! Rooms merge by their purpose: a great hall and an assembly hall both bring
//! people together, so they become one room that satisfies both.

use crate::math::*;
use crate::model::{Mat, Verdict};

/// What can be wished for. The builder reads these values and nothing else.
pub const CLOSED: usize = 0;
pub const GLASS_LOW: usize = 1;
pub const GLASS_HIGH: usize = 2;
pub const GLASS_COURT: usize = 3;
pub const PANE: usize = 4;
pub const THICK: usize = 5;
pub const STOREY: usize = 6;
pub const FLOORS: usize = 7;
pub const WAYS: usize = 8;
pub const TOWERS: usize = 9;
pub const RISE: usize = 10;
pub const TIP: usize = 11;
pub const SLOPE: usize = 12;
pub const CROWN: usize = 13;
pub const OVER: usize = 14;
pub const WATER: usize = 15;
pub const ROOFLIFE: usize = 16;
pub const BATTER: usize = 17;
pub const PASSAGE: usize = 18;
pub const RAISED: usize = 19;
pub const ARCH: usize = 20;
pub const COUNT: usize = 21;

/// Chapters, which can have weights of their own.
pub const CHAPTERS: [&str; 4] = ["plan", "form", "light", "make"];

/// Name, unit, chapter, and where else the same wish can be met.
pub const WISHES: [(&str, &str, usize, &[usize]); COUNT] = [
    ("Court closed by buildings", "share", 0, &[]),
    ("Glass outside, near the ground", "share", 2, &[GLASS_HIGH, GLASS_COURT]),
    ("Glass outside, high up", "share", 2, &[GLASS_COURT]),
    ("Glass towards the court", "share", 2, &[]),
    ("Width of a window", "m", 2, &[]),
    ("Thickness of outer walls", "m", 1, &[]),
    ("Height of a storey", "m", 0, &[]),
    ("Storeys", "", 0, &[]),
    ("Ways in", "", 0, &[]),
    ("Corner towers", "", 1, &[]),
    ("Towers above the roofs", "m", 1, &[]),
    ("Pointed tower roofs", "slope", 1, &[]),
    ("Slope of the roofs", "slope", 1, &[TIP]),
    ("Solid parts of the roof edge", "share", 1, &[]),
    ("Top storey reaches out", "m", 1, &[]),
    ("Water around or beside it", "m", 1, &[]),
    ("Roofs that people use", "share", 0, &[]),
    ("Sloped foot of the walls", "m", 1, &[]),
    ("Width of passages", "m", 0, &[]),
    ("Floor above the land", "m", 1, &[]),
    ("Arched openings", "share", 3, &[]),
];

/// One wish: the range that satisfies it, how much depends on it, and why.
pub struct Wish {
    pub id: usize,
    pub lo: f64,
    pub hi: f64,
    pub need: f64,
    pub why: &'static str,
}

/// What a room is for. Rooms of the same purpose become one room.
pub const PURPOSES: [&str; 14] = [
    "arrive", "gather", "eat", "cook", "sleep", "lead", "learn", "make", "store", "watch", "be quiet", "move", "bathe", "rest",
];

pub struct Room {
    pub purpose: usize,
    pub name: &'static str,
    /// How many, and the floor area of one.
    pub n: f64,
    pub area: [f64; 2],
    /// Storeys high.
    pub tall: usize,
    /// How far from the way in: 0 at the door, 1 the most private.
    pub deep: f64,
    /// 0 on the ground, 1 at the top.
    pub up: f64,
    pub light: bool,
    pub load: f64,
}

pub struct Book {
    pub id: &'static str,
    pub name: &'static str,
    pub wishes: &'static [Wish],
    pub rooms: &'static [Room],
    /// Wanted qualities of the material: heavy, smooth, warm, dark, new.
    /// Low walls, high walls, roof, and trim.
    pub stuff: [[f64; 5]; 4],
}

const fn w(id: usize, lo: f64, hi: f64, need: f64, why: &'static str) -> Wish {
    Wish { id, lo, hi, need, why }
}

const fn r(purpose: usize, name: &'static str, n: f64, lo: f64, hi: f64, tall: usize, deep: f64, up: f64, light: bool, load: f64) -> Room {
    Room { purpose, name, n, area: [lo, hi], tall, deep, up, light, load }
}

pub const BOOKS: &[Book] = &[
    Book {
        id: "house", name: "House",
        wishes: &[
            w(CLOSED, 0.0, 0.3, 0.4, "a garden is open to the sun and the street"),
            w(GLASS_LOW, 0.15, 0.35, 0.5, "daylight, and a view of who comes"),
            w(GLASS_HIGH, 0.12, 0.3, 0.4, "bedrooms want light and some privacy"),
            w(GLASS_COURT, 0.2, 0.5, 0.5, "the family sees the garden"),
            w(PANE, 0.9, 1.8, 0.4, "a window that one person can open"),
            w(THICK, 0.3, 0.45, 0.4, "warm, and no thicker than needed"),
            w(STOREY, 2.7, 3.0, 0.6, "low rooms are easy to heat"),
            w(FLOORS, 1.0, 2.0, 0.6, "one stair, used every day"),
            w(WAYS, 1.0, 3.0, 0.4, "a front door and a garden door"),
            w(SLOPE, 0.5, 1.1, 0.7, "rain and snow run off"),
            w(PASSAGE, 1.0, 1.4, 0.4, "passages are wasted space"),
            w(RAISED, 0.1, 0.5, 0.3, "dry floors"),
        ],
        rooms: &[
            r(0, "hall", 1.0, 9.0, 16.0, 1, 0.0, 0.0, false, 18.58), r(1, "living room", 1.0, 24.0, 40.0, 1, 0.3, 0.0, true, 18.58), r(2, "dining room", 1.0, 14.0, 20.0, 1, 0.4, 0.0, true, 18.58),
            r(3, "kitchen", 1.0, 12.0, 20.0, 1, 0.5, 0.0, true, 18.58), r(4, "bedroom", 4.0, 24.0, 32.0, 1, 0.9, 1.0, true, 18.58), r(6, "study", 1.0, 14.0, 20.0, 1, 0.7, 0.6, true, 18.58),
            r(8, "store", 1.0, 13.0, 18.0, 1, 0.6, 0.0, false, 27.9),
        ],
        stuff: [[0.6, 0.5, 0.8, 0.5, 0.3], [0.3, 0.5, 0.9, 0.5, 0.4], [0.5, 0.4, 0.7, 0.6, 0.2], [0.2, 0.7, 0.7, 0.3, 0.5]],
    },
    Book {
        id: "castle", name: "Castle",
        wishes: &[
            w(CLOSED, 0.9, 1.0, 1.0, "a ward that can be defended on every side"),
            w(GLASS_LOW, 0.0, 0.04, 1.0, "nobody climbs in"),
            w(GLASS_HIGH, 0.08, 0.2, 0.35, "windows only above the reach of a ladder"),
            w(GLASS_COURT, 0.15, 0.6, 0.4, "light comes from the safe side"),
            w(PANE, 0.3, 1.2, 0.35, "narrow openings in a thick wall"),
            w(THICK, 1.2, 2.4, 0.8, "walls that stop a stone"),
            w(STOREY, 4.2, 6.0, 0.6, "halls that impress"),
            w(FLOORS, 2.0, 4.0, 0.6, "height is safety"),
            w(WAYS, 1.0, 1.0, 1.0, "one gate, always watched"),
            w(TOWERS, 3.0, 4.0, 1.0, "a view along every wall"),
            w(RISE, 11.0, 24.0, 0.8, "to see far, and to be seen"),
            w(TIP, 1.4, 2.8, 0.7, "roofs that shed fire and rain"),
            w(SLOPE, 0.8, 1.6, 0.4, "steep roofs over the halls"),
            w(CROWN, 0.42, 0.6, 0.9, "cover to stand behind, gaps to look through"),
            w(OVER, 0.5, 0.9, 0.5, "to look straight down the wall"),
            w(WATER, 7.0, 12.0, 0.8, "water keeps ladders and tunnels away"),
            w(ROOFLIFE, 0.2, 0.6, 0.6, "guards walk the walls"),
            w(BATTER, 0.5, 1.2, 0.6, "a sloped foot is hard to undermine"),
            w(PASSAGE, 1.5, 2.6, 0.4, "two in armour can pass"),
            w(RAISED, 1.0, 4.0, 0.7, "the high ground"),
            w(ARCH, 0.7, 1.0, 0.5, "stone spans by arching"),
        ],
        rooms: &[
            r(0, "gatehouse", 1.0, 40.0, 60.0, 1, 0.0, 0.0, false, 18.58), r(1, "great hall", 1.0, 120.0, 190.0, 2, 0.5, 0.2, true, 4.65), r(3, "castle kitchen", 1.0, 40.0, 60.0, 1, 0.5, 0.0, true, 18.58),
            r(4, "chamber", 4.0, 32.0, 44.0, 1, 0.9, 1.0, true, 18.58), r(5, "throne room", 1.0, 70.0, 100.0, 1, 0.8, 0.6, true, 4.65), r(7, "armoury", 1.0, 36.0, 60.0, 1, 0.4, 0.0, false, 27.9),
            r(8, "cellar", 1.0, 36.0, 60.0, 1, 0.6, 0.0, false, 27.9), r(9, "guard room", 1.0, 30.0, 44.0, 1, 0.1, 0.0, false, 18.58), r(10, "chapel", 1.0, 60.0, 90.0, 1, 0.6, 0.5, true, 4.65),
        ],
        stuff: [[1.0, 0.1, 0.4, 0.6, 0.0], [1.0, 0.2, 0.4, 0.5, 0.0], [0.6, 0.4, 0.2, 0.9, 0.1], [0.9, 0.3, 0.3, 0.4, 0.0]],
    },
    Book {
        id: "villa", name: "Modern villa",
        wishes: &[
            w(CLOSED, 0.3, 0.95, 0.4, "rooms gather around a sheltered terrace"),
            w(GLASS_LOW, 0.45, 0.85, 0.5, "the garden comes in"),
            w(GLASS_HIGH, 0.55, 0.9, 1.0, "the view is why it stands here"),
            w(GLASS_COURT, 0.6, 0.95, 0.9, "inside and outside are one room"),
            w(PANE, 3.0, 7.0, 0.9, "panes from wall to wall"),
            w(THICK, 0.3, 0.6, 0.4, "thin planes"),
            w(STOREY, 3.2, 4.4, 0.6, "tall glass, low roof line"),
            w(FLOORS, 1.0, 3.0, 0.5, "long and low"),
            w(WAYS, 1.0, 5.0, 0.3, "every room opens to the garden"),
            w(SLOPE, 0.0, 0.06, 0.9, "one clean line against the sky"),
            w(OVER, 2.0, 4.5, 0.9, "rooms that float over the land"),
            w(WATER, 5.0, 9.0, 0.7, "a pool that mirrors the sky"),
            w(ROOFLIFE, 0.4, 0.9, 0.7, "roofs are gardens"),
            w(PASSAGE, 1.6, 2.6, 0.4, "a gallery, not a corridor"),
            w(RAISED, 0.1, 0.7, 0.4, "level with the terrace"),
            w(ARCH, 0.0, 0.0, 0.6, "straight lines"),
        ],
        rooms: &[
            r(0, "entrance hall", 1.0, 24.0, 44.0, 1, 0.0, 0.0, false, 18.58), r(1, "salon", 1.0, 80.0, 130.0, 2, 0.4, 0.2, true, 18.58), r(2, "dining room", 1.0, 36.0, 50.0, 1, 0.5, 0.2, true, 18.58),
            r(3, "show kitchen", 1.0, 34.0, 48.0, 1, 0.5, 0.0, true, 18.58), r(4, "suite", 5.0, 38.0, 52.0, 1, 0.9, 1.0, true, 18.58), r(6, "library", 1.0, 36.0, 50.0, 1, 0.7, 0.7, true, 18.58),
            r(7, "garage", 1.0, 44.0, 66.0, 1, 0.2, 0.0, false, 27.9), r(8, "wine cellar", 1.0, 20.0, 36.0, 1, 0.6, 0.0, false, 27.9), r(11, "gym", 1.0, 40.0, 60.0, 1, 0.7, 0.1, true, 18.58),
            r(12, "spa", 1.0, 40.0, 70.0, 1, 0.8, 0.1, true, 18.58),
        ],
        stuff: [[0.8, 0.8, 0.3, 0.5, 1.0], [0.4, 0.9, 0.5, 0.4, 1.0], [0.3, 0.9, 0.2, 0.9, 1.0], [0.2, 0.9, 0.5, 0.8, 1.0]],
    },
    Book {
        id: "school", name: "School",
        wishes: &[
            w(CLOSED, 0.6, 1.0, 0.8, "a yard that every teacher can see"),
            w(GLASS_LOW, 0.15, 0.4, 0.5, "light on the desks, few distractions"),
            w(GLASS_HIGH, 0.25, 0.5, 0.6, "even light for reading"),
            w(GLASS_COURT, 0.3, 0.6, 0.7, "eyes on the playground"),
            w(PANE, 1.8, 3.2, 0.6, "wide windows, low enough for children"),
            w(THICK, 0.3, 0.5, 0.4, "simple to build"),
            w(STOREY, 3.4, 4.2, 0.8, "air for thirty people in a room"),
            w(FLOORS, 1.0, 3.0, 0.7, "children leave quickly"),
            w(WAYS, 1.0, 1.0, 0.8, "one entrance past the reception"),
            w(SLOPE, 0.0, 0.5, 0.3, "simple roofs"),
            w(PASSAGE, 2.4, 3.2, 1.0, "a whole class passes another"),
            w(RAISED, 0.0, 0.3, 0.8, "level ways for everybody"),
            w(ROOFLIFE, 0.0, 0.3, 0.2, "a class may garden there"),
        ],
        rooms: &[
            r(0, "reception", 1.0, 30.0, 45.0, 1, 0.0, 0.0, false, 13.94), r(1, "assembly hall", 1.0, 130.0, 190.0, 2, 0.4, 0.0, true, 1.39), r(2, "canteen", 1.0, 80.0, 120.0, 1, 0.5, 0.0, true, 1.39),
            r(3, "school kitchen", 1.0, 30.0, 45.0, 1, 0.6, 0.0, false, 18.58), r(6, "classroom", 10.0, 56.0, 68.0, 1, 0.6, 0.6, true, 1.86), r(7, "workshop", 1.0, 70.0, 90.0, 1, 0.5, 0.0, true, 4.65),
            r(9, "staff room", 1.0, 34.0, 50.0, 1, 0.2, 0.2, true, 13.94), r(11, "gym", 1.0, 120.0, 180.0, 2, 0.6, 0.0, true, 4.65), r(8, "store", 1.0, 20.0, 30.0, 1, 0.6, 0.0, false, 27.9),
        ],
        stuff: [[0.6, 0.6, 0.8, 0.4, 0.6], [0.4, 0.6, 0.8, 0.3, 0.7], [0.3, 0.7, 0.4, 0.5, 0.7], [0.3, 0.8, 0.5, 0.4, 0.8]],
    },
    Book {
        id: "monastery", name: "Monastery",
        wishes: &[
            w(CLOSED, 1.0, 1.0, 1.0, "a cloister turned away from the world"),
            w(GLASS_LOW, 0.0, 0.08, 0.7, "the world stays outside"),
            w(GLASS_HIGH, 0.06, 0.16, 0.6, "light from above"),
            w(GLASS_COURT, 0.4, 0.7, 0.9, "an arcade around the garden"),
            w(PANE, 0.6, 1.4, 0.5, "a steady rhythm of openings"),
            w(THICK, 0.7, 1.2, 0.5, "silence"),
            w(STOREY, 3.6, 4.8, 0.5, "vaulted rooms"),
            w(FLOORS, 2.0, 2.0, 0.6, "work below, cells above"),
            w(WAYS, 1.0, 1.0, 0.7, "one porter"),
            w(TOWERS, 1.0, 1.0, 0.7, "one bell"),
            w(RISE, 8.0, 14.0, 0.6, "the bell is heard in the fields"),
            w(TIP, 0.8, 1.6, 0.5, "a small spire"),
            w(SLOPE, 0.5, 0.9, 0.6, "tiled roofs"),
            w(PASSAGE, 2.6, 3.4, 0.9, "walking and thinking"),
            w(ARCH, 0.8, 1.0, 0.8, "arcades"),
            w(RAISED, 0.1, 0.6, 0.3, "dry floors"),
        ],
        rooms: &[
            r(0, "porter's lodge", 1.0, 26.0, 40.0, 1, 0.0, 0.0, false, 18.58), r(1, "chapter house", 1.0, 70.0, 100.0, 1, 0.5, 0.0, true, 4.65), r(2, "refectory", 1.0, 90.0, 130.0, 1, 0.5, 0.0, true, 4.65),
            r(3, "kitchen", 1.0, 34.0, 50.0, 1, 0.5, 0.0, true, 18.58), r(4, "cell", 10.0, 22.0, 28.0, 1, 0.9, 1.0, true, 18.58), r(6, "library", 1.0, 70.0, 100.0, 1, 0.8, 0.8, true, 9.3),
            r(8, "cellar", 1.0, 40.0, 60.0, 1, 0.5, 0.0, false, 27.9), r(10, "church", 1.0, 170.0, 230.0, 2, 0.7, 0.0, true, 4.65), r(7, "scriptorium", 1.0, 40.0, 60.0, 1, 0.7, 0.5, true, 9.3),
        ],
        stuff: [[1.0, 0.4, 0.8, 0.2, 0.0], [0.9, 0.5, 0.8, 0.1, 0.0], [0.5, 0.3, 0.9, 0.5, 0.0], [0.9, 0.5, 0.7, 0.2, 0.0]],
    },
    Book {
        id: "hospital", name: "Hospital",
        wishes: &[
            w(CLOSED, 0.4, 0.8, 0.5, "every bed faces a garden"),
            w(GLASS_LOW, 0.2, 0.45, 0.5, "daylight heals"),
            w(GLASS_HIGH, 0.3, 0.6, 0.8, "a view from the bed"),
            w(GLASS_COURT, 0.3, 0.7, 0.6, "nurses see across"),
            w(PANE, 1.8, 3.6, 0.6, "low sills, seen lying down"),
            w(THICK, 0.3, 0.5, 0.3, "simple to clean and change"),
            w(STOREY, 3.8, 4.4, 0.9, "ducts above every ceiling"),
            w(FLOORS, 2.0, 4.0, 0.7, "short ways between wards"),
            w(WAYS, 2.0, 3.0, 0.8, "patients, ambulances and goods apart"),
            w(SLOPE, 0.0, 0.05, 0.5, "machines on the roof"),
            w(PASSAGE, 2.5, 3.2, 1.0, "two beds pass"),
            w(RAISED, 0.0, 0.1, 1.0, "wheels everywhere"),
            w(ROOFLIFE, 0.2, 0.5, 0.3, "fresh air for those who stay"),
        ],
        rooms: &[
            r(0, "reception", 1.0, 60.0, 90.0, 1, 0.0, 0.0, false, 13.94), r(4, "ward", 12.0, 40.0, 52.0, 1, 0.8, 0.8, true, 22.3), r(3, "kitchen", 1.0, 40.0, 60.0, 1, 0.6, 0.0, false, 18.58),
            r(2, "canteen", 1.0, 70.0, 100.0, 1, 0.3, 0.0, true, 1.39), r(7, "treatment room", 5.0, 34.0, 44.0, 1, 0.4, 0.3, true, 22.3), r(9, "nurses' room", 2.0, 26.0, 36.0, 1, 0.6, 0.6, true, 13.94),
            r(8, "store", 2.0, 20.0, 30.0, 1, 0.6, 0.2, false, 27.9), r(10, "quiet room", 1.0, 26.0, 36.0, 1, 0.8, 0.5, true, 18.58),
        ],
        stuff: [[0.4, 0.9, 0.4, 0.2, 0.9], [0.3, 0.9, 0.3, 0.1, 0.9], [0.3, 0.9, 0.2, 0.3, 0.9], [0.3, 0.9, 0.3, 0.3, 0.9]],
    },
    Book {
        id: "mall", name: "Shopping block",
        wishes: &[
            w(CLOSED, 0.7, 1.0, 0.7, "the block is built out to all its streets"),
            w(GLASS_LOW, 0.55, 0.9, 1.0, "a shop window is the whole ground floor"),
            w(GLASS_HIGH, 0.2, 0.45, 0.4, "homes and offices over the shops"),
            w(GLASS_COURT, 0.7, 1.0, 0.9, "a court under glass, lit from above"),
            w(PANE, 2.4, 5.5, 0.8, "panes as wide as a shopfront"),
            w(THICK, 0.25, 0.45, 0.4, "a frame, not a wall"),
            w(STOREY, 4.2, 5.2, 0.8, "a selling floor with the services above its ceiling"),
            w(FLOORS, 3.0, 6.0, 0.7, "three floors of shops, and homes above them"),
            w(WAYS, 3.0, 6.0, 1.0, "a way in from every street, so the block is walked through"),
            w(TOWERS, 0.0, 1.0, 0.3, "one tower, for the hotel"),
            w(SLOPE, 0.0, 0.2, 0.5, "flat roofs, because people stand on them"),
            w(ROOFLIFE, 0.5, 0.9, 0.8, "gardens and houses on the roof of the shops"),
            w(PASSAGE, 3.0, 6.0, 1.0, "two streams of people, and a window on each side"),
            w(RAISED, 0.0, 0.15, 0.9, "level with the pavement, so that everyone can walk in"),
            w(OVER, 0.0, 1.4, 0.3, "a canopy over the pavement"),
            w(ARCH, 0.0, 0.2, 0.3, "straight lintels of steel"),
        ],
        rooms: &[
            r(0, "entrance", 3.0, 18.0, 34.0, 1, 0.0, 0.0, false, 5.57), r(1, "light court", 1.0, 220.0, 340.0, 3, 0.1, 0.0, true, 1.39),
            r(11, "passage", 2.0, 50.0, 90.0, 1, 0.1, 0.0, false, 5.57), r(7, "shop", 16.0, 45.0, 90.0, 1, 0.3, 0.2, false, 5.57),
            r(2, "cafe", 2.0, 44.0, 80.0, 1, 0.3, 0.1, true, 1.39), r(3, "kitchen", 1.0, 28.0, 44.0, 1, 0.6, 0.0, false, 18.58),
            r(9, "cinema", 1.0, 150.0, 220.0, 2, 0.6, 0.5, false, 1.39), r(8, "stock room", 3.0, 26.0, 50.0, 1, 0.7, 0.0, false, 27.9),
            r(5, "office", 3.0, 56.0, 100.0, 1, 0.8, 0.7, true, 13.94), r(4, "flat", 6.0, 56.0, 86.0, 1, 0.9, 1.0, true, 18.58),
        ],
        stuff: [[0.3, 0.95, 0.3, 0.25, 1.0], [0.4, 0.85, 0.5, 0.3, 0.9], [0.3, 0.9, 0.2, 0.4, 1.0], [0.3, 0.95, 0.3, 0.5, 1.0]],
    },
    Book {
        // A castle is afraid of people. This one is afraid of the dark, and
        // answers it the same way: higher, steeper, thicker, blacker. Every
        // wish below is one a castle already has, carried past where a castle
        // would stop, so that merging it with any other book still works by
        // the ordinary rules and never by a rule of its own.
        id: "dark", name: "Dark fantasy castle",
        wishes: &[
            w(CLOSED, 0.85, 1.0, 0.9, "nothing may walk in from the waste"),
            w(GLASS_LOW, 0.0, 0.05, 0.9, "the ground floor gives the dark nothing"),
            w(GLASS_HIGH, 0.1, 0.26, 0.6, "slivers of light, far above a ladder"),
            w(GLASS_COURT, 0.2, 0.55, 0.4, "the court is the only safe view"),
            w(PANE, 0.4, 1.0, 0.8, "narrow pointed lights, close together"),
            w(THICK, 1.4, 2.6, 0.9, "black walls that swallow sound"),
            w(STOREY, 4.8, 6.4, 0.8, "halls tall enough to be lost in"),
            w(FLOORS, 3.0, 5.0, 0.7, "the long climb is the point"),
            w(WAYS, 1.0, 1.0, 0.9, "one gate, and it is watched"),
            w(TOWERS, 4.0, 4.0, 1.0, "a needle on every corner"),
            w(RISE, 24.0, 44.0, 1.0, "the towers are seen long before the land they stand on"),
            w(TIP, 2.6, 4.4, 0.9, "tips so steep that snow never settles"),
            w(SLOPE, 1.1, 2.0, 0.7, "roofs like blades against the sky"),
            w(CROWN, 0.5, 0.68, 0.8, "more wall than gap, and the gaps are narrow"),
            w(OVER, 0.6, 1.1, 0.5, "the top storey leans out over the fall"),
            w(WATER, 8.0, 14.0, 0.7, "a black moat, and no bottom to it"),
            w(ROOFLIFE, 0.15, 0.5, 0.5, "the watch walks all night"),
            w(BATTER, 0.8, 1.6, 0.7, "the wall grows out of the rock"),
            w(PASSAGE, 1.6, 2.8, 0.5, "passages narrow enough to hold"),
            w(RAISED, 1.5, 5.0, 0.8, "it stands above everything that is coming"),
            w(ARCH, 0.85, 1.0, 0.9, "every opening comes to a point"),
        ],
        rooms: &[
            r(0, "dark gatehouse", 1.0, 44.0, 66.0, 1, 0.0, 0.0, false, 18.58), r(1, "hall of shadows", 1.0, 130.0, 200.0, 2, 0.5, 0.2, true, 4.65), r(3, "scullery", 1.0, 36.0, 54.0, 1, 0.6, 0.0, true, 18.58),
            r(4, "lord's chamber", 4.0, 30.0, 42.0, 1, 0.9, 1.0, true, 18.58), r(5, "black throne room", 1.0, 80.0, 120.0, 1, 0.8, 0.7, true, 4.65), r(7, "forge", 1.0, 40.0, 64.0, 1, 0.4, 0.0, false, 27.9),
            r(8, "vault", 1.0, 36.0, 60.0, 1, 0.7, 0.0, false, 27.9), r(9, "watch room", 1.0, 28.0, 42.0, 1, 0.1, 0.0, false, 18.58), r(10, "reliquary chapel", 1.0, 60.0, 90.0, 1, 0.6, 0.5, true, 4.65),
        ],
        // Heavy, cold, dark, and cut smooth enough to hold an edge: that is
        // the darkest wall the engine's materials can give.
        stuff: [[1.0, 0.65, 0.15, 1.0, 0.2], [1.0, 0.7, 0.15, 1.0, 0.25], [0.6, 0.4, 0.1, 1.0, 0.0], [0.4, 0.9, 0.15, 1.0, 0.6]],
    },
];

/// Materials and their qualities: heavy, smooth, warm, dark, new.
const STUFF: &[(Mat, [f64; 5])] = &[
    (Mat::Stone, [1.0, 0.1, 0.4, 0.55, 0.0]), (Mat::Limestone, [0.9, 0.5, 0.7, 0.15, 0.1]), (Mat::Granite, [1.0, 0.8, 0.2, 0.7, 0.5]), (Mat::Concrete, [0.9, 0.7, 0.3, 0.45, 0.85]),
    (Mat::Brick, [0.7, 0.4, 0.9, 0.5, 0.3]), (Mat::Whitewash, [0.5, 0.9, 0.4, 0.0, 0.8]), (Mat::Plaster, [0.5, 0.7, 0.8, 0.15, 0.3]), (Mat::Timber, [0.2, 0.6, 1.0, 0.35, 0.6]),
    (Mat::DarkTimber, [0.3, 0.5, 0.8, 0.9, 0.5]), (Mat::Titanium, [0.3, 1.0, 0.1, 0.3, 1.0]), (Mat::DarkMetal, [0.4, 0.95, 0.15, 0.95, 1.0]), (Mat::Bronze, [0.5, 0.9, 0.7, 0.75, 0.8]),
];
const COVERS: &[(Mat, [f64; 5])] = &[
    (Mat::Slate, [0.6, 0.4, 0.2, 0.85, 0.1]), (Mat::ClayTile, [0.5, 0.3, 1.0, 0.5, 0.1]), (Mat::DarkMetal, [0.4, 0.95, 0.15, 0.95, 1.0]), (Mat::Titanium, [0.3, 1.0, 0.1, 0.35, 1.0]), (Mat::Bronze, [0.5, 0.85, 0.6, 0.7, 0.7]),
];

pub struct Wanted {
    pub purpose: usize,
    pub name: String,
    /// The name whose furniture it gets.
    pub like: &'static str,
    pub area: f64,
    pub tall: usize,
    pub deep: f64,
    pub up: f64,
    pub light: bool,
    pub load: f64,
}

pub struct Merged {
    pub value: [f64; COUNT],
    pub rooms: Vec<Wanted>,
    pub mats: [Mat; 4],
    pub verdicts: Vec<Verdict>,
    pub title: String,
    /// How new the materials are, from 0 to 1.
    pub fresh: f64,
}

/// A book and its weight in each chapter.
struct Part {
    book: &'static Book,
    weight: [f64; 4],
}

/// Reads `castle*1,villa*1~make*3~light*2`.
fn read(text: &str) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for one in text.split(',') {
        let mut bits = one.split('~');
        let head = bits.next().unwrap_or("").trim();
        let mut it = head.split('*');
        let id = it.next().unwrap_or("");
        let k = limit(it.next().unwrap_or("1").parse::<f64>().unwrap_or(1.0), 0.05, 20.0);
        for b in BOOKS.iter() {
            if b.id == id && !out.iter().any(|p| p.book.id == id) && out.len() < 6 {
                let mut weight = [k; 4];
                for bit in bits.by_ref() {
                    let mut it = bit.split('*');
                    let name = it.next().unwrap_or("").trim();
                    let k = limit(it.next().unwrap_or("1").parse::<f64>().unwrap_or(1.0), 0.0, 20.0);
                    for c in 0..4 {
                        if CHAPTERS[c] == name {
                            weight[c] *= k;
                        }
                    }
                }
                out.push(Part { book: b, weight });
                break;
            }
        }
    }
    out
}

pub fn show(id: usize, lo: f64, hi: f64) -> String {
    let unit = WISHES[id].1;
    let f = |v: f64| {
        if unit == "share" {
            format!("{}%", (v * 100.0 + 0.5) as i64)
        } else if unit.is_empty() {
            format!("{}", (v + 0.5) as i64)
        } else {
            let t = (v * 10.0 + 0.5) as i64;
            let s = if t % 10 == 0 { format!("{}", t / 10) } else { format!("{}.{}", t / 10, t % 10) };
            if unit == "m" { format!("{} m", s) } else { s }
        }
    };
    if hi - lo < 1.0e-6 { f(lo) } else { format!("{} to {}", f(lo), f(hi)) }
}

/// Merges the books named in `text`.
pub fn merge(text: &str, rng: &mut Rng) -> Merged {
    let mut parts = read(text);
    if parts.is_empty() {
        parts = read("castle,villa");
    }
    let mut verdicts: Vec<Verdict> = Vec::new();
    let mut value = [0.0; COUNT];
    // Wishes that had to move, by where they went.
    let mut moved: Vec<(usize, usize, f64, f64)> = Vec::new();
    for id in 0..COUNT {
        let chapter = WISHES[id].2;
        // Range, force and owner of each wish for this.
        let mut asks: Vec<(f64, f64, f64, usize, &'static str)> = Vec::new();
        for (i, p) in parts.iter().enumerate() {
            for x in p.book.wishes.iter() {
                if x.id == id && p.weight[chapter] > 0.0 {
                    asks.push((x.lo, x.hi, x.need * p.weight[chapter], i, x.why));
                }
            }
        }
        // A wish that was moved here counts more, for this is its last place.
        for v in moved.iter() {
            if v.0 == id {
                for a in asks.iter_mut() {
                    if a.3 == v.1 {
                        a.2 *= 1.6;
                        a.0 = max(a.0, min(v.2, a.1));
                    }
                }
            }
        }
        if asks.is_empty() {
            continue;
        }
        let sides: Vec<(String, String, String)> = asks.iter().map(|a| (parts[a.3].book.name.to_string(), show(id, a.0, a.1), a.4.to_string())).collect();
        let (mut lo, mut hi) = (-1.0e9, 1.0e9);
        for a in asks.iter() {
            lo = max(lo, a.0);
            hi = min(hi, a.1);
        }
        let (kind, how);
        if lo <= hi + 1.0e-9 {
            kind = if asks.len() > 1 { "agree" } else { "add" };
            how = String::new();
        } else {
            // The strongest keeps its range.
            let mut top = 0;
            for i in 1..asks.len() {
                if asks[i].2 > asks[top].2 {
                    top = i;
                }
            }
            let other = WISHES[id].3.iter().copied().find(|o| asks.iter().enumerate().all(|(i, a)| i == top || parts[a.3].book.wishes.iter().any(|x| x.id == *o)));
            if let Some(o) = other {
                (lo, hi) = (asks[top].0, asks[top].1);
                let mut gone = String::new();
                for (i, a) in asks.iter().enumerate() {
                    if i != top && (a.0 > hi || a.1 < lo) {
                        moved.push((o, a.3, a.0, a.1));
                        gone = if gone.is_empty() { parts[a.3].book.name.to_string() } else { format!("{} and {}", gone, parts[a.3].book.name) };
                    }
                }
                kind = "move";
                how = format!(". {} keeps this place; {} gets it in \"{}\"", parts[asks[top].3].book.name, gone, WISHES[o].0);
            } else {
                // They meet between their nearest ends, by weight.
                let (mut s, mut n) = (0.0, 0.0);
                for a in asks.iter() {
                    let near = if a.0 > hi { a.0 } else if a.1 < lo { a.1 } else { (a.0 + a.1) / 2.0 };
                    s += near * a.2;
                    n += a.2;
                }
                lo = s / n;
                hi = lo;
                kind = "meet";
                how = ". They meet in between, by weight".to_string();
            }
        }
        value[id] = rng.range(lo, hi);
        verdicts.push(Verdict { rule: WISHES[id].0.to_string(), kind, sides, result: format!("{}{}", show(id, value[id], value[id]), how), built: String::new() });
    }
    let title = parts.iter().map(|p| p.book.name.to_string()).collect::<Vec<_>>().join(" + ");
    // The code speaks last.
    let mut law = |value: &mut [f64; COUNT], id: usize, v: f64, why: &str| {
        verdicts.push(Verdict { rule: WISHES[id].0.to_string(), kind: "law", sides: vec![("Building code".to_string(), show(id, v, v), why.to_string())], result: format!("{} instead of {}", show(id, v, v), show(id, value[id], value[id])), built: String::new() });
        value[id] = v;
    };
    if value[RAISED] > 0.7 {
        law(&mut value, RAISED, 0.7, "one ramp rises at most 0.76 m, and everybody has to get in (ADA 405.6)");
    }
    let school = parts.iter().any(|p| p.book.id == "school");
    let wide = if school { 1.9 } else { 1.2 };
    if value[PASSAGE] < wide {
        law(&mut value, PASSAGE, wide, "people must get out side by side (IBC table 1020.3)");
    }
    if value[STOREY] < 2.7 {
        law(&mut value, STOREY, 2.7, "rooms are at least 2.13 m high below the beams (IRC R305)");
    }

    // Rooms: by purpose, what is one stays one and satisfies all.
    let mut rooms: Vec<Wanted> = Vec::new();
    let strongest = parts.iter().map(|p| p.weight[0]).fold(0.0, max);
    for purpose in 0..PURPOSES.len() {
        let mut same: Vec<(&'static Room, f64, usize)> = Vec::new();
        for (i, p) in parts.iter().enumerate() {
            for q in p.book.rooms.iter() {
                if q.purpose == purpose {
                    same.push((q, p.weight[0] / strongest, i));
                }
            }
        }
        same.retain(|s| s.1 > 0.12);
        if same.is_empty() {
            continue;
        }
        let single = same.iter().all(|s| s.0.n <= 1.0);
        if single {
            let mut best = 0;
            for i in 0..same.len() {
                if same[i].1 > same[best].1 + 0.01 || (same[i].0.area[1] > same[best].0.area[1] && same[i].1 >= same[best].1 - 0.01) {
                    best = i;
                }
            }
            let k = same[best].0;
            let mut names = vec![k.name];
            let (mut lo, mut hi, mut tall, mut deep, mut up, mut light, mut load, mut n) = (0.0, 0.0, 1, 0.0, 0.0, false, 1.0e9, 0.0);
            for s in same.iter() {
                if !names.contains(&s.0.name) {
                    names.push(s.0.name);
                }
                lo = max(lo, s.0.area[0]);
                hi = max(hi, s.0.area[1]);
                tall = if s.0.tall > tall { s.0.tall } else { tall };
                deep += s.0.deep * s.1;
                up += s.0.up * s.1;
                light = light || s.0.light;
                if s.0.load < load {
                    load = s.0.load;
                }
                n += s.1;
            }
            let area = rng.range(lo, hi);
            let name = names.join(" and ");
            if same.len() > 1 {
                let sides = same.iter().map(|s| (parts[s.2].book.name.to_string(), s.0.name.to_string(), format!("{} to {} m2", s.0.area[0] as i64, s.0.area[1] as i64))).collect();
                verdicts.push(Verdict { rule: format!("A room to {}", PURPOSES[purpose]), kind: "one room", sides, result: format!("One room of {} m2{} for all of it", area as i64, if tall > 1 { ", two storeys high," } else { "" }), built: String::new() });
            }
            rooms.push(Wanted { purpose, name, like: k.name, area, tall, deep: deep / n, up: up / n, light, load });
        } else {
            let mut sides = Vec::new();
            let mut total = 0;
            for s in same.iter() {
                let n = max(1.0, (s.0.n * min(1.0, s.1) * if same.len() > 1 { 0.75 } else { 1.0 } + 0.5).floor()) as usize;
                total += n;
                for _ in 0..n {
                    rooms.push(Wanted { purpose, name: s.0.name.to_string(), like: s.0.name, area: rng.range(s.0.area[0], s.0.area[1]), tall: s.0.tall, deep: s.0.deep, up: s.0.up, light: s.0.light, load: s.0.load });
                }
                sides.push((parts[s.2].book.name.to_string(), format!("{} x {}", n, s.0.name), format!("{} to {} m2 each", s.0.area[0] as i64, s.0.area[1] as i64)));
            }
            if same.len() > 1 {
                verdicts.push(Verdict { rule: format!("Rooms to {}", PURPOSES[purpose]), kind: "add", sides, result: format!("{} rooms side by side", total), built: String::new() });
            }
        }
    }

    // Materials: the mean of the wanted qualities, and what comes nearest.
    let mut mats = [Mat::Concrete; 4];
    let mut fresh = 0.0;
    for part in 0..4 {
        let mut q = [0.0; 5];
        let mut n = 0.0;
        for p in parts.iter() {
            for k in 0..5 {
                q[k] += p.book.stuff[part][k] * p.weight[3];
            }
            n += p.weight[3];
        }
        let n = max(n, 1.0e-6);
        for k in 0..5 {
            q[k] /= n;
        }
        fresh += q[4] / 4.0;
        let list = if part == 2 { COVERS } else { STUFF };
        let mut best = 1.0e9;
        for (m, v) in list.iter() {
            if part == 3 && (*m == mats[0] || *m == mats[1]) {
                continue;
            }
            let mut d = 0.0;
            for k in 0..5 {
                let e = (v[k] - q[k]) * [1.1, 0.8, 0.8, 0.7, 1.5][k];
                d += e * e;
            }
            d *= rng.range(0.85, 1.15);
            if d < best {
                best = d;
                mats[part] = *m;
            }
        }
        if parts.len() > 1 {
            let words = |v: &[f64; 5]| {
                let mut o: Vec<&str> = Vec::new();
                for (k, (hi, lo)) in [("heavy", "light"), ("smooth", "rough"), ("warm", "cool"), ("dark", "pale"), ("new", "old")].iter().enumerate() {
                    if v[k] > 0.68 {
                        o.push(hi);
                    } else if v[k] < 0.32 {
                        o.push(lo);
                    }
                }
                o.join(", ")
            };
            let sides = parts.iter().map(|p| (p.book.name.to_string(), words(&p.book.stuff[part]), String::new())).collect();
            verdicts.push(Verdict { rule: ["Material of the low walls", "Material of the high walls", "Material of the roofs", "Material of the trims"][part].to_string(), kind: "meet", sides, result: format!("{} comes nearest", crate::model::mat_name(mats[part])), built: String::new() });
        }
    }
    Merged { value, rooms, mats, verdicts, title, fresh }
}
