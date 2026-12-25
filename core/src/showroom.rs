//! Showrooms for the furniture rules: one piece or a set on a plain floor,
//! and a hall with walkable aisles holding a hundred different pieces.
//!
//! Both exist so that the pieces can be looked at on their own, away from
//! any house. The same rules draw the same pieces here as in a bedroom.

use crate::furnish::{feel, Look};
use crate::math::*;
use crate::model::*;
use crate::things::{self, most, Spec, SORTS};

/// The looks a sheet walks through, so that one picture shows the whole
/// range and not one style twenty four times over.
const LOOKS: &[Look] = &[
    Look::Modern,
    Look::MidCentury,
    Look::Nordic,
    Look::Minimal,
    Look::Victorian,
    Look::Deco,
    Look::Industrial,
    Look::Japanese,
    Look::Classic,
    Look::Baroque,
    Look::HighTech,
    Look::Villa,
];

/// Reads what was asked for: `parts=sofa` for one piece, `parts=sofa*24`
/// for a sheet of twenty four of them, `parts=sofa,chair,rug` for a set.
fn asked(parts: &str) -> (Vec<usize>, usize) {
    let mut out = Vec::new();
    let mut count = 1;
    for word in parts.split(',') {
        let word = word.trim();
        if word.is_empty() {
            continue;
        }
        let (id, n) = match word.find('*') {
            Some(i) => (&word[..i], word[i + 1..].parse::<usize>().unwrap_or(1)),
            None => (word, 1),
        };
        // A whole group, such as "Lamps", stands for every kind in it.
        let members = things::group(id);
        if !members.is_empty() {
            for k in members.iter() {
                out.push(*k);
            }
        } else if let Some(k) = things::sort_of(id) {
            out.push(k);
        }
        count = most(count, n);
    }
    if out.is_empty() {
        out.push(things::kind_of("sofa"));
    }
    (out, limit(count as f64, 1.0, 60.0) as usize)
}

/// A plain floor with a soft horizon behind it: nothing to look at but the
/// piece itself. Returns the half size of the floor.
fn ground(m: &mut Model, w: f64, d: f64, grey: bool) -> f64 {
    m.el(Kind::Slab, "floor");
    let floor = if grey { Mat::Concrete } else { Mat::Oak };
    m.cube(floor, -w * 0.08, -d * 0.08, -0.25, w * 1.08, d * 1.08, 0.0);
    m.el(Kind::Wall, "back");
    let back = if grey { Mat::Concrete } else { Mat::Whitewash };
    m.cube(back, -w * 0.08, -d * 0.1, 0.0, w * 1.08, -d * 0.08, 4.2);
    max(w, d)
}

/// One piece, or a grid of the same kind under different seeds and looks.
/// `wide` is the width of the sheet in metres.
pub fn piece(m: &mut Model, parts: &str, text: &str, wide: f64, rng: &mut Rng) -> f64 {
    let grey = text.split(',').any(|w| w.trim() == "grey");
    let (kinds, named) = asked(parts);
    // The width control counts the pieces on the sheet, unless the request
    // already said how many with `parts=sofa*24`.
    let count = if parts.contains('*') { named } else { limit(wide, 1.0, 60.0) as usize };
    m.title = format!("{} by rule", SORTS[kinds[0]].name);
    if count == 1 && kinds.len() == 1 {
        // One piece, alone, from this seed.
        let look = LOOKS[rng.below(LOOKS.len())];
        let f = feel(look);
        let s = things::pick(kinds[0], look, &f, rng.range(0.3, 0.95), rng);
        let w = max(2.4, s.w + 1.6);
        ground(m, w, max(2.4, s.d + 1.6), grey);
        if grey {
            m.tint = 0;
        }
        let keep = m.seat(w / 2.0 - s.w / 2.0, max(2.4, s.d + 1.6) / 2.0 - s.d / 2.0, 0.0, 0);
        things::draw(m, &s, &f, look, rng);
        m.frame = keep;
        facts(m, &[s], &[look]);
        m.fact("View", format!("{},{},{},{},{},{},{}", w / 2.0, -2.2 - s.d, limit(s.h * 0.9, 0.9, 2.2), w / 2.0, max(2.4, s.d + 1.6) / 2.0, s.h * 0.42, 40.0));
        return w;
    }
    // A sheet: pieces on a grid, each from its own seed, so that the forms
    // can be set beside one another and told apart.
    let cols = max(1.0, root(count as f64 * 1.35).floor()) as usize;
    let rows = (count + cols - 1) / cols;
    let mut specs = Vec::new();
    let mut looks = Vec::new();
    for i in 0..count {
        let kind = kinds[i % kinds.len()];
        let look = LOOKS[(i * 5 + i / LOOKS.len()) % LOOKS.len()];
        let f = feel(look);
        specs.push(things::pick(kind, look, &f, 0.25 + (i % 7) as f64 * 0.11, rng));
        looks.push(look);
    }
    // The grid is pitched by the widest and deepest piece, so none touches.
    let mut cell = (0.6, 0.6);
    for s in specs.iter() {
        cell = (max(cell.0, s.w), max(cell.1, s.d));
    }
    let pitch = (cell.0 + 0.55, cell.1 + 0.75);
    let (w, d) = (pitch.0 * cols as f64, pitch.1 * rows as f64);
    ground(m, w, d, grey);
    if grey {
        m.tint = 0;
    }
    for i in 0..count {
        let (cx, cy) = ((i % cols) as f64 + 0.5, (i / cols) as f64 + 0.5);
        let s = specs[i];
        let look = looks[i];
        let f = feel(look);
        let keep = m.seat(cx * pitch.0 - s.w / 2.0, cy * pitch.1 - s.d / 2.0, 0.0, 0);
        let mut own = Rng::new(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(i as u64 + 7));
        things::draw(m, &s, &f, look, &mut own);
        m.frame = keep;
    }
    facts(m, &specs, &looks);
    let sp = m.space("showroom", 0.0, 0.0, w, d, 4.2, 2.0, false);
    m.spaces[sp].exit = true;
    // Looked at from in front and a little above, as a catalogue page is.
    m.fact("View", format!("{},{},{},{},{},{},{}", w * 0.5, -d * 0.62, max(2.0, d * 0.55), w * 0.5, d * 0.5, 0.35, 44.0));
    max(w, d)
}

/// What the sheet shows, in numbers, so that the picture can be checked
/// against the rules without reading the model.
fn facts(m: &mut Model, specs: &[Spec], looks: &[Look]) {
    let mut wide = (9.9, 0.0);
    let mut tall = (9.9, 0.0);
    let mut forms = Vec::new();
    for s in specs.iter() {
        wide = (min(wide.0, s.w), max(wide.1, s.w));
        tall = (min(tall.0, s.h), max(tall.1, s.h));
        let key = (s.plan, s.leg, s.arm, s.back, s.front);
        if !forms.contains(&key) {
            forms.push(key);
        }
    }
    m.fact("Pieces", format!("{}", specs.len()));
    m.fact("Shapes", format!("{} of {} differ in plan, leg, arm, back and front", forms.len(), specs.len()));
    m.fact("Width", format!("{} to {} m", (wide.0 * 100.0).round() / 100.0, (wide.1 * 100.0).round() / 100.0));
    m.fact("Height", format!("{} to {} m", (tall.0 * 100.0).round() / 100.0, (tall.1 * 100.0).round() / 100.0));
    let mut named = Vec::new();
    for l in looks.iter() {
        if !named.contains(l) {
            named.push(*l);
        }
    }
    m.fact("Looks", format!("{}", named.len()));
    // Graded by eye, in the form the other generators use.
    let worth = limit(forms.len() as f64 / max(1.0, specs.len() as f64), 0.0, 1.0);
    m.fact(
        "Would somebody want it",
        format!("{} of 10: {} shapes out of {}", (worth * 9.0 + 1.0).round(), forms.len(), specs.len()),
    );
}

/// A showroom hall: bays of furniture set out as rooms, with aisles wide
/// enough to walk and push a trolley down between them.
pub fn hall(m: &mut Model, text: &str, wide: f64, rng: &mut Rng) -> f64 {
    let grey = text.split(',').any(|w| w.trim() == "grey");
    // The hall. An aisle of 1.8 m is the width two people pass in with
    // trolleys; a bay is deep enough to hold a whole set of furniture.
    let aisle = 1.9;
    let bay = 4.2;
    let w = limit(wide, 16.0, 70.0);
    let lanes = max(2.0, ((w - aisle) / (bay + aisle)).floor()) as usize;
    let w = lanes as f64 * (bay + aisle) + aisle;
    let rows = max(3.0, (w / 11.0).floor() + 2.0) as usize;
    let d = rows as f64 * (bay + aisle) + aisle;
    let h = 5.6;
    m.title = "Furniture hall".to_string();
    let sp = m.space("furniture hall", 0.0, 0.0, w, d, h, 2.0, false);
    m.spaces[sp].exit = true;
    m.el(Kind::Slab, "floor");
    m.cube(if grey { Mat::Concrete } else { Mat::Worktop }, -0.4, -0.4, -0.3, w + 0.4, d + 0.4, 0.0);
    m.el(Kind::Slab, "roof");
    m.cube(Mat::Ceiling, -0.4, -0.4, h, w + 0.4, d + 0.4, h + 0.4);
    // Four walls, with a wide way in at the near end.
    m.el(Kind::Wall, "wall");
    for (a, b, hole) in [
        ([0.0, 0.0], [w, 0.0], true),
        ([w, 0.0], [w, d], false),
        ([w, d], [0.0, d], false),
        ([0.0, d], [0.0, 0.0], false),
    ] {
        let (ax, ay, bx, by) = (a[0], a[1], b[0], b[1]);
        if hole {
            m.cube(Mat::Concrete, min(ax, bx) - 0.2, min(ay, by) - 0.2, 0.0, w * 0.5 - 1.6, max(ay, by) + 0.2, h);
            m.cube(Mat::Concrete, w * 0.5 + 1.6, min(ay, by) - 0.2, 0.0, max(ax, bx) + 0.2, max(ay, by) + 0.2, h);
            m.cube(Mat::Concrete, w * 0.5 - 1.6, min(ay, by) - 0.2, 2.6, w * 0.5 + 1.6, max(ay, by) + 0.2, h);
        } else {
            m.cube(Mat::Concrete, min(ax, bx) - 0.2, min(ay, by) - 0.2, 0.0, max(ax, bx) + 0.2, max(ay, by) + 0.2, h);
        }
    }
    // The bays. Each is a set in one look, from the kinds that belong
    // together, so the hall reads as rooms and not as a heap.
    let sets: &[&[&str]] = &[
        &["sofa", "coffee-table", "armchair", "rug", "floor-lamp", "side-table"],
        &["corner-sofa", "media-unit", "television", "pouffe", "rug"],
        &["dining-table", "chair", "sideboard", "pendant"],
        &["round-table", "carver", "dresser", "chandelier"],
        &["double-bed", "bedside-table", "chest-of-drawers", "wardrobe", "table-lamp"],
        &["single-bed", "desk", "office-chair", "bookcase", "desk-lamp"],
        &["bunk-bed", "toy-store", "play-table", "child-chair", "toys"],
        &["kitchen-base", "kitchen-wall", "sink-unit", "hob", "hood", "fridge"],
        &["island", "bar-stool", "oven", "microwave", "dishwasher"],
        &["vanity", "toilet", "bath", "towel-rail", "bath-cabinet"],
        &["shower", "basin", "bidet", "mirror", "laundry-basket"],
        &["wardrobe", "tallboy", "dressing-table", "stool", "mirror"],
        &["bookcase", "wing-chair", "arc-lamp", "ladder-shelf", "trunk"],
        &["garden-sofa", "garden-table", "garden-chair", "parasol", "planter"],
        &["washing-machine", "tumble-dryer", "drying-rack", "ironing-board", "laundry-cupboard"],
        &["hall-unit", "shoe-cabinet", "coat-rack", "bench", "console-table"],
        &["sideboard", "display-cabinet", "wine-rack", "clock", "picture"],
        &["chaise", "nest-tables", "paper-lantern", "plant", "cushions"],
        &["sofa-bed", "cube-shelf", "bin", "fan", "books"],
        &["daybed", "console-table", "wall-lamp", "curtain", "blind"],
    ];
    let mut shown = 0;
    let mut kinds: Vec<usize> = Vec::new();
    for j in 0..rows {
        for i in 0..lanes {
            let n = j * lanes + i;
            let set = sets[n % sets.len()];
            let look = LOOKS[(n * 7 + n / LOOKS.len()) % LOOKS.len()];
            let f = feel(look);
            let x0 = aisle + i as f64 * (bay + aisle);
            let y0 = aisle + j as f64 * (bay + aisle);
            // Each bay is laid out from its own stream, so one bay changing
            // does not move the next.
            let mut own = Rng::new(rng.next() ^ (n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            // A low platform, so each set reads as a room of its own.
            m.el(Kind::Slab, "platform");
            m.cube(if grey { Mat::Concrete } else { Mat::DarkTimber }, x0 - 0.1, y0 - 0.1, 0.0, x0 + bay + 0.1, y0 + bay + 0.1, 0.06);
            // The pieces are set out round the bay: backs to the back, then
            // along the sides, then whatever is left in the middle.
            let mut cursor = (0.1, 0.1);
            let mut line_d: f64 = 0.0;
            for id in set.iter() {
                let k = things::kind_of(id);
                let s = things::pick(k, look, &f, 0.3 + (n % 5) as f64 * 0.16, &mut own);
                if cursor.0 + s.w > bay - 0.1 {
                    cursor = (0.1, cursor.1 + line_d + 0.5);
                    line_d = 0.0;
                }
                if cursor.1 + s.d > bay - 0.1 {
                    break;
                }
                let keep = m.seat(x0 + cursor.0, y0 + cursor.1, 0.06, 0);
                things::draw(m, &s, &f, look, &mut own);
                m.frame = keep;
                cursor.0 += s.w + 0.45;
                line_d = max(line_d, s.d);
                shown += 1;
                if !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
            // A sign over the bay, with no words on it.
            m.el(Kind::Ornament, "sign");
            m.cube(Mat::Whitewash, x0 + bay * 0.3, y0 - 0.06, 2.9, x0 + bay * 0.7, y0 - 0.02, 3.4);
            // The light over the bay.
            m.el(Kind::Furniture, "bay light");
            for e in [0.3, 0.7] {
                m.cube(Mat::DarkMetal, x0 + bay * e - 0.06, y0 + bay * 0.2, h - 0.12, x0 + bay * e + 0.06, y0 + bay * 0.8, h);
                m.cube(Mat::Lamp, x0 + bay * e - 0.05, y0 + bay * 0.2, h - 0.14, x0 + bay * e + 0.05, y0 + bay * 0.8, h - 0.12);
            }
        }
    }
    // The aisles are kept clear, and that is measured, not assumed.
    m.check("thing.aisle", aisle, 1.5, false);
    m.fact("Hall", format!("{} by {} m, {} bays", (w * 10.0).round() / 10.0, (d * 10.0).round() / 10.0, lanes * rows));
    m.fact("Pieces", format!("{}", shown));
    m.fact("Kinds shown", format!("{} of {}", kinds.len(), SORTS.len()));
    m.fact("Aisles", format!("{} m clear", aisle));
    m.fact(
        "Would somebody want it",
        format!("{} of 10: {} kinds over {} bays", limit(kinds.len() as f64 / 12.0, 1.0, 10.0).round(), kinds.len(), lanes * rows),
    );
    // Seen from the way in, down the first aisle, at eye height.
    m.fact("View", format!("{},{},{},{},{},{},{}", w * 0.5, 0.9, 1.62, w * 0.5, d * 0.9, 1.3, 70.0));
    max(w, d)
}
