//! The five books of `docs/design-rules.md` as data, and the real places
//! their numbers are calibrated on.
//!
//! Layer 1, nature, has no ranges here. Whether a thing stands is decided by
//! the calculation in `park.rs`, which may refuse a span and send the plan
//! back for a shorter one. That is why no merge can ever bend it.
//!
//! The law rules at the end of every book are the same in all of them, so
//! that a merge of any two still meets the code: when two books disagree the
//! stricter holds, and the code is in both.
//!
//! No name, sign, logo or figure of any real park is built. The real places
//! are used for their published sizes only, and every number says where it
//! comes from.

use crate::canon::*;
use crate::model::Mat;

/// The rules every water hall must meet, whatever its book. They are written
/// into each book so that merging cannot lose them.
macro_rules! lawful {
    ($($x:expr),* $(,)?) => {
        &[
            $($x,)*
            law(FLOORSLOPE, 0.0, 0.0833, "a bather must not slide into deep water where it is shallow",
                "ISPSC 2024 section 611.3, read at up.codes (Utah ISPSC 2024, chapter 6, aquatic recreation facilities): in water depths of less than 5 feet (1524 mm) the floor slope shall be not greater than 1 unit vertical in 12 units horizontal"),
            law(DECK, 1.22, 4.0, "a walkable deck right round the water, so a guard can reach anybody",
                "77 Illinois Administrative Code 820, as quoted in a public pool design checklist: a deck at least 4 feet wide right round the pool, with plunge pools, wave pools and lazy rivers excepted; the Illinois text itself was not read"),
            law(GUARD, 1.067, 1.25, "nobody falls from a deck or a bridge", "IBC 2021 section 1015.3: guards at least 42 in high"),
            law(EXITS, 2.0, 8.0, "a room that holds more than 49 people needs two ways out", "IBC 2021 section 1006.2.1"),
            law(REACH, 0.0, 76.2, "travel to a way out at most 250 ft, with sprinklers", "IBC 2021 table 1017.2"),
            law(PASSAGE, 1.118, 12.0, "people must get out side by side", "IBC 2021 table 1020.3"),
        ]
    };
}

pub const BOOKS: &[Book] = &[
    // ------------------------------------------------------------- 1
    Book {
        id: "lagoon",
        name: "Lagoon dome",
        after: "A tropical bath in a former airship hangar near Berlin. Published: the hall is about 360 m long, 210 m wide and 107 m high, with about 66,000 m2 of floor; its lagoon is given as about 1,200 m2 and its sea as about 4,400 m2 and 140 m long (Wikipedia, Tropical Islands Resort, and the resort's own pages, read December 2026). The step of the arches, the winding of the path and the shares of beach and water are read off the pictures and are estimates.",
        rules: lawful![
            heart(SHOREBOW, 0.4, 0.9, "one long bow holds the whole hall together: water inside it, land outside it"),
            heart(PATHWIND, 3.5, 6.0, "the path through the planting winds so tightly that the walk is about five times the straight way"),
            heart(SHELL, 0.0, 0.0, "one clear hall of arched ribs that meet in a dome at the end"),
            real(SPAN, 198.0, 214.0, 0.9, "the hall is as wide as the airship it was built for", "Wikipedia, Tropical Islands Resort: 210 m wide"),
            real(LONG, 1.6, 1.78, 0.7, "a barrel as long as it needs to be, closed by a dome", "360 m by 210 m is 1.71"),
            real(RISE, 96.0, 107.0, 0.8, "nothing inside it ever touches the roof", "Wikipedia, Tropical Islands Resort: 107 m high"),
            r(BAY, 16.0, 26.0, 0.6, "an even step of great arches, read off the picture"),
            r(ROOFLIGHT, 0.08, 0.22, 0.5, "light membrane between the ribs, never a glass roof"),
            r(STRUCTSHOW, 0.9, 1.0, 0.9, "the whole frame is seen from the beach"),
            real(WATERSHARE, 0.09, 0.16, 0.8, "beach and land are more than water", "about 5,600 m2 of the published pools against 66,000 m2 of floor is 8.5 percent; the warm pools raise it"),
            r(DEEP, 1.25, 1.5, 0.6, "a lagoon one can stand in"),
            r(SHALLOW, 0.0, 0.05, 0.7, "the water runs out onto the sand with no step at all"),
            r(FLOORSLOPE, 0.035, 0.07, 0.6, "a beach, not a wall"),
            r(BODIES, 3.0, 5.0, 0.6, "a lagoon, a sea, and warm pools one meets late"),
            r(WARMPOOLS, 2.0, 3.0, 0.5, "small free shaped pools behind the planting"),
            r(BEACHSHARE, 0.32, 0.5, 0.7, "the sand is the room one stays in"),
            r(ROWS, 5.0, 8.0, 0.6, "rows of loungers that follow the same bow"),
            r(HILL, 6.0, 13.0, 0.6, "a planted hill in the middle, so one never sees it all"),
            r(ISLANDS, 1.0, 1.0, 0.6, "an island off centre, reached by a wooden bridge"),
            r(PLANTS, 18.0, 40.0, 0.7, "a forest, not a few pots"),
            r(WALLART, 0.55, 0.9, 0.7, "a painted sky wall hides where the water ends"),
            r(LIGHTDAY, 0.45, 0.8, 0.5, "daylight through the membrane"),
            r(KERB, 0.3, 0.45, 0.4, "a kerb one can sit on"),
            r(COLOURS, 2.0, 3.0, 0.5, "the building is quiet and nearly white; the colour is in the water and the plants"),
            r(TILE, 0.0, 0.0, 0.4, "nothing is tiled; it is sand, rock and timber"),
            r(PLAYHIGH, 4.0, 9.0, 0.3, "a small play rock, not the main thing"),
            r(PLAYKIND, 2.0, 2.0, 0.4, "the hall leads, not a figure in it"),
            r(TOYS, 0.4, 1.5, 0.3, "very few things in the water"),
            r(SLIDES, 2.0, 5.0, 0.4, "slides come down the hill at the far end"),
            r(EDGEDEAD, 4.0, 8.0, 0.5, "benches, steps and plants along every edge"),
        ],
        palette: Palette { most: Mat::Limestone, next: Mat::Water, mark: Mat::Leaf, water: Mat::Water, shares: [0.6, 0.3, 0.1] },
    },
    // ------------------------------------------------------------- 2
    Book {
        id: "saga",
        name: "Saga ship",
        after: "A children's water hall built round a long ship, in a northern holiday village. No published sizes were found, so every number here is read off the picture and is an estimate.",
        rules: lawful![
            heart(PLAYKIND, 0.0, 0.0, "one figure leads, and it is the structure itself: a ship with decks, stairs and nets"),
            heart(SHALLOW, 0.1, 0.3, "the water is ankle deep and flat, so the smallest child can walk in it"),
            r(SHELL, 2.0, 2.0, 0.8, "a dark box: no daylight, warm light on wood and rock"),
            r(SPAN, 26.0, 46.0, 0.6, "a hall one can see across, so a parent sees the child"),
            r(LONG, 1.2, 1.7, 0.4, "nearly square"),
            r(RISE, 6.5, 10.0, 0.6, "high enough for a mast and a deck above a deck"),
            r(BAY, 5.0, 8.0, 0.5, "beams one does not look at"),
            r(ROOFLIGHT, 0.0, 0.03, 0.8, "no daylight at all"),
            r(LIGHTDAY, 0.0, 0.05, 0.8, "warm light on wood and rock, blue light on the walls"),
            r(STRUCTSHOW, 0.1, 0.35, 0.5, "rocks and trees hide the railings, the columns and the doors"),
            r(WATERSHARE, 0.38, 0.56, 0.7, "water is most of the floor"),
            r(SHOREBOW, 0.8, 2.2, 0.7, "a free, round edge, never a straight line"),
            r(DEEP, 0.3, 0.45, 0.7, "nowhere out of a child's depth"),
            r(FLOORSLOPE, 0.0, 0.03, 0.6, "flat, so a toddler does not slip"),
            r(BODIES, 2.0, 4.0, 0.5, "a shallow bay, warm pools at the side"),
            r(BEACHSHARE, 0.0, 0.08, 0.5, "no beach: a tiled and timber floor"),
            r(ROWS, 0.0, 2.0, 0.4, "a few seats for parents, not rows"),
            r(PLAYHIGH, 6.0, 9.5, 0.9, "the ship stands above everything in the room"),
            r(PLAYDECKS, 3.0, 4.0, 0.8, "wide steps, then deck, then bridge, then a rock with a second deck"),
            r(TOYS, 5.0, 12.0, 0.9, "many small things to touch, each alone in the water"),
            r(TOYSTEP, 3.0, 5.0, 0.7, "far enough apart that two children do not meet"),
            r(SLIDES, 3.0, 6.0, 0.7, "several short slides of different heights from the same decks"),
            r(WALLART, 0.8, 1.0, 0.8, "a painted landscape carries on the real rocks and trees in front of it"),
            r(HILL, 1.5, 3.5, 0.6, "low rocks, which hide what they have to hide"),
            r(PLANTS, 5.0, 12.0, 0.5, "a few dark firs against the painted sky"),
            r(KERB, 0.3, 0.45, 0.7, "a timber kerb one can sit on"),
            r(COLOURS, 5.0, 8.0, 0.8, "every small thing has its own strong colour"),
            r(TILE, 0.1, 0.25, 0.4, "a small tile on the floor around the water"),
            r(ISLANDS, 0.0, 1.0, 0.3, "a rock in the water"),
            r(EDGEDEAD, 3.0, 6.0, 0.6, "something to climb on or sit on every few metres"),
        ],
        palette: Palette { most: Mat::Timber, next: Mat::Water, mark: Mat::RedPaint, water: Mat::Water, shares: [0.55, 0.3, 0.15] },
    },
    // ------------------------------------------------------------- 3
    Book {
        id: "harbour",
        name: "Harbour under glass",
        after: "A pirate themed water hall under a sloping glass roof, in an American resort hotel. No published sizes were found, so the sizes here are read off the picture and are estimates; the column grid of 7.5 to 9 m and the storey height follow ordinary steel practice.",
        rules: lawful![
            heart(SHELL, 1.0, 1.0, "a plain white steel hall: columns on a grid, a sloping glass roof, everything visible"),
            heart(ROOFLIGHT, 0.55, 0.9, "the roof is the light, so the hall is bright at noon and dark at night"),
            r(SPAN, 14.0, 24.0, 0.7, "the free span is one bay of the grid; the columns stand in the water"),
            r(LONG, 1.3, 2.0, 0.4, "a long hall along the glass"),
            r(RISE, 9.0, 14.0, 0.7, "two storeys of air over the water"),
            r(BAY, 7.0, 9.5, 0.8, "an ordinary steel grid"),
            r(STRUCTSHOW, 0.85, 1.0, 0.9, "nothing is hidden: beams, purlins and bracing are all seen"),
            r(LIGHTDAY, 0.7, 0.95, 0.8, "daylight does the work"),
            r(WATERSHARE, 0.42, 0.62, 0.7, "the water reaches the columns on every side"),
            r(SHOREBOW, 0.25, 0.8, 0.5, "a soft edge, but the hall behind it is square"),
            r(DEEP, 0.5, 0.95, 0.6, "a standing depth for a family"),
            r(SHALLOW, 0.2, 0.35, 0.6, "one walks in"),
            r(FLOORSLOPE, 0.0, 0.04, 0.5, "nearly flat"),
            r(BODIES, 2.0, 4.0, 0.5, "the harbour, and quieter pools at the side"),
            r(PLAYKIND, 1.0, 1.0, 0.9, "the play things are sculptures standing in the water, bigger than a person and smaller than a house"),
            r(PLAYHIGH, 5.0, 8.5, 0.8, "a ship one can walk onto, under the roof and not through it"),
            r(PLAYDECKS, 2.0, 3.0, 0.6, "a deck and a crow's nest"),
            r(TOYS, 1.5, 4.0, 0.6, "a few large objects, not a field of small ones"),
            r(TOYSTEP, 6.0, 12.0, 0.5, "each object has room around it"),
            r(SLIDES, 2.0, 4.0, 0.8, "one closed tube leaves its tower and sweeps through the whole hall between the columns"),
            r(WALLART, 0.0, 0.15, 0.6, "the walls are white; the colour is the slide"),
            r(COLOURS, 3.0, 4.0, 0.7, "a white hall, so the slide may be bright red"),
            r(BEACHSHARE, 0.0, 0.1, 0.5, "a tiled deck, not sand"),
            r(TILE, 0.15, 0.3, 0.5, "a deck of small tiles with a rope and post fence"),
            r(ROWS, 1.0, 3.0, 0.5, "a quiet deck of chairs round the edge"),
            r(PLANTS, 2.0, 8.0, 0.4, "a few palms in pots"),
            r(HILL, 0.0, 1.5, 0.3, "no hill: the hall is flat"),
            r(ISLANDS, 0.0, 1.0, 0.3, "the ship is the island"),
            r(KERB, 0.2, 0.4, 0.5, "a low kerb at the deck"),
            r(EDGEDEAD, 5.0, 9.0, 0.5, "barrels, ropes and rails on the structure at head height"),
        ],
        palette: Palette { most: Mat::Whitewash, next: Mat::Water, mark: Mat::RedPaint, water: Mat::Water, shares: [0.6, 0.3, 0.1] },
    },
    // ------------------------------------------------------------- 4
    Book {
        id: "bowl",
        name: "Beach bowl",
        after: "A wave pool with a sand coloured beach and a bowl slide over rock terraces. No published sizes were found. The fan of a wave pool, its greatest depth of about 1.8 to 2.4 m at the machine and the beach slope follow common practice for wave pools and are our estimate, not a code.",
        rules: lawful![
            heart(FAN, 2.4, 3.6, "the water opens like a fan: narrow and deep at the machine, three times as wide at the beach"),
            heart(SHALLOW, 0.0, 0.04, "the floor rises without a step until it is dry land, in sand colour"),
            r(SPAN, 44.0, 84.0, 0.7, "one room holds the whole fan"),
            r(LONG, 1.3, 1.9, 0.5, "longer than it is wide, because the wave has to run"),
            r(RISE, 13.0, 23.0, 0.7, "high enough for the bowl to stand over the terraces"),
            r(SHELL, 2.0, 2.0, 0.4, "a dark themed box, lit from within"),
            r(BAY, 9.0, 14.0, 0.5, "a truss roof at an even step"),
            r(ROOFLIGHT, 0.0, 0.12, 0.4, "a little light at the ridge"),
            r(LIGHTDAY, 0.05, 0.3, 0.4, "mostly made light"),
            r(STRUCTSHOW, 0.3, 0.6, 0.4, "the trusses are there but the rock takes the eye"),
            r(WATERSHARE, 0.3, 0.46, 0.7, "the wave pool is the room"),
            r(SHOREBOW, 0.15, 0.5, 0.6, "a wide, soft shore across the whole end"),
            r(DEEP, 1.8, 2.4, 0.8, "deep at the machine, so the wave has water to form in"),
            r(FLOORSLOPE, 0.05, 0.0833, 0.7, "a beach one walks up, at the steepest the code allows"),
            r(BODIES, 1.0, 3.0, 0.6, "one great water, and perhaps a warm pool at the side"),
            r(BEACHSHARE, 0.4, 0.62, 0.8, "sand, and more sand"),
            r(ROWS, 3.0, 6.0, 0.6, "loungers on the dry sand"),
            r(HILL, 5.0, 10.0, 0.7, "rock terraces close the back"),
            r(PLANTS, 5.0, 14.0, 0.6, "palms at an uneven step along the kerb"),
            r(SLIDES, 2.0, 5.0, 0.8, "a bowl or half pipe over the terraces is the crown; the tubes coil at the side, never in front of the water"),
            r(PLAYKIND, 2.0, 2.0, 0.6, "no figure: the wave and the slide are the show"),
            r(PLAYHIGH, 0.0, 4.0, 0.3, "nothing stands in the water"),
            r(TOYS, 0.0, 0.8, 0.5, "the wave needs an empty surface"),
            r(WALLART, 0.3, 0.7, 0.5, "painted rock and sky behind the terraces"),
            r(COLOURS, 3.0, 5.0, 0.6, "sand, water, and two colours of tube that change at every second joint"),
            r(TILE, 0.0, 0.1, 0.4, "sand and rock, with tile only on the deck"),
            r(ISLANDS, 0.0, 0.0, 0.5, "nothing in the water"),
            r(KERB, 0.25, 0.4, 0.4, "a kerb along the dry side only"),
            r(EDGEDEAD, 5.0, 10.0, 0.4, "the back is rock, which counts as alive"),
        ],
        palette: Palette { most: Mat::Limestone, next: Mat::Water, mark: Mat::RedPaint, water: Mat::Water, shares: [0.6, 0.28, 0.12] },
    },
    // ------------------------------------------------------------- 5
    Book {
        id: "tiled",
        name: "Tiled dream",
        after: "A flooded, tiled passage that opens on a lit fairground, in an old town baths. No published sizes were found; the tile of 10 to 15 cm, the passage of about 3 m and the round lamps are read off the picture and are estimates.",
        rules: lawful![
            heart(TILE, 0.09, 0.15, "one small, plain tile covers everything: walls, floor and steps"),
            heart(ROUNDING, 0.04, 0.12, "every inner corner is round, so the room has no seams"),
            heart(PASSAGE, 2.5, 3.6, "a narrow passage opens suddenly on a wide room"),
            r(SHELL, 3.0, 3.0, 0.9, "a low tiled vault, and no frame to be seen"),
            r(SPAN, 16.0, 34.0, 0.6, "the room the passage opens on"),
            r(LONG, 1.1, 1.6, 0.4, "a plain rectangle"),
            r(RISE, 3.4, 5.2, 0.8, "low, so that the opening feels wide"),
            r(BAY, 3.0, 5.0, 0.5, "round lamps in the ceiling at an even step"),
            r(ROOFLIGHT, 0.0, 0.0, 0.9, "no daylight anywhere"),
            r(LIGHTDAY, 0.0, 0.02, 0.9, "pink light against pale green tile"),
            r(STRUCTSHOW, 0.0, 0.1, 0.8, "nothing of how it stands is shown"),
            r(WATERSHARE, 0.55, 0.9, 0.8, "water is the floor"),
            r(SHOREBOW, 0.0, 0.3, 0.6, "straight walls, and the water simply reaches them"),
            r(DEEP, 0.45, 0.9, 0.6, "one walks down steps into it, along a steel rail"),
            r(SHALLOW, 0.25, 0.5, 0.7, "it is already water where one begins"),
            r(FLOORSLOPE, 0.0, 0.02, 0.6, "the floor is flat and the depth changes by a step"),
            r(BODIES, 1.0, 2.0, 0.6, "one water, and the passage is part of it"),
            r(BEACHSHARE, 0.0, 0.0, 0.8, "no sand"),
            r(ROWS, 0.0, 0.0, 0.8, "no furniture"),
            r(PLANTS, 0.0, 1.0, 0.8, "nothing grows here"),
            r(PLAYKIND, 2.0, 2.0, 0.5, "the strangeness comes from repetition and from what is left out"),
            r(PLAYHIGH, 0.0, 3.0, 0.4, "nothing stands in the water"),
            r(TOYS, 0.0, 0.5, 0.7, "nothing to touch"),
            r(WALLART, 0.25, 0.6, 0.7, "what waits beyond is strongly coloured and only half seen"),
            r(COLOURS, 2.0, 2.0, 0.9, "two colours only"),
            r(KERB, 0.0, 0.12, 0.5, "the tile simply turns up the wall"),
            r(ISLANDS, 0.0, 0.0, 0.6, "nothing in the water"),
            r(HILL, 0.0, 0.0, 0.7, "the floor is flat"),
            r(SLIDES, 0.0, 1.0, 0.4, "none, or one seen through the opening"),
            r(EDGEDEAD, 12.0, 30.0, 0.8, "a blank tiled wall is the point; nothing happens along it"),
        ],
        palette: Palette { most: Mat::GlazedTile, next: Mat::Water, mark: Mat::Blossom, water: Mat::Water, shares: [0.62, 0.3, 0.08] },
    },
];

pub fn book(id: &str) -> Option<&'static Book> {
    BOOKS.iter().find(|b| b.id == id)
}

/// What is publicly known about a real place, measure by measure, so that the
/// same rules can be sent through it and the result laid beside it.
pub struct Real {
    pub book: &'static str,
    pub place: &'static str,
    pub given: &'static [(usize, f64, &'static str)],
}

pub const REAL: &[Real] = &[
    Real {
        book: "lagoon",
        place: "the airship hangar near Berlin",
        given: &[
            (SPAN, 210.0, "Wikipedia, Tropical Islands Resort, read December 2026: 210 m wide"),
            (RISE, 107.0, "the same: 107 m high"),
            (LONG, 1.714, "the same: 360 m long by 210 m wide"),
            (WATERSHARE, 0.085, "about 1,200 m2 of lagoon and 4,400 m2 of sea against about 66,000 m2 of floor; the warm pools are not counted, so the real share is a little higher"),
            (BAY, 24.0, "our estimate: about fifteen main arches counted in the pictures over a hall of 360 m. The published number of frames was not found"),
            (PATHWIND, 5.0, "our estimate from the picture of the winding path"),
        ],
    },
];

/// The table the NEW COURSE asks for: real against ours, with a reason where
/// the difference is more than 15 percent.
pub fn against_real(id: &str, built: &[(usize, f64)]) -> String {
    let real = match REAL.iter().find(|r| r.book == id) {
        Some(r) => r,
        None => return format!("No published sizes were found for the place that \"{}\" is calibrated on, so nothing is claimed", id),
    };
    let mut out = format!("Laid beside {}:", real.place);
    for (what, want, why) in real.given.iter() {
        let got = built.iter().find(|b| b.0 == *what).map(|b| b.1);
        match got {
            Some(v) => {
                let off = if *want > 1.0e-9 { (v - want) / want } else { 0.0 };
                let size = if off < 0.0 { -off } else { off };
                out.push_str(&format!(
                    " {}: real {}, ours {}, {:.0} percent{}.",
                    MEASURES[*what].name, show(*what, *want, *want), show(*what, v, v), off * 100.0,
                    if size > 0.15 { " OFF BY MORE THAN 15 PERCENT" } else { "" }
                ));
                if size > 0.15 {
                    out.push_str(&format!(" Reason: the range of the book was merged or the plan was changed by the structure. Source of the real number: {}.", why));
                }
            }
            None => out.push_str(&format!(" {}: not measured on ours.", MEASURES[*what].name)),
        }
    }
    out
}

/// Every rule of every book, with its source, for the rule document.
pub fn sources() -> String {
    let mut out = String::new();
    for b in BOOKS.iter() {
        out.push_str(&format!("\n## {}\n\n{}\n\n", b.name, b.after));
        out.push_str("| Measure | Range | Weight | Heart | Layer | Why | Source |\n|---|---|---|---|---|---|---|\n");
        for x in b.rules.iter() {
            let m = &MEASURES[x.what];
            out.push_str(&format!(
                "| {} | {} | {:.2} | {} | {} | {} | {} |\n",
                m.name, show(x.what, x.lo, x.hi), x.weight,
                if x.heart { "yes" } else { "" }, LAYERS[m.layer as usize], x.why,
                match x.from {
                    Origin::Code => x.source,
                    Origin::Measured => x.source,
                    Origin::Picture => "read off the reference picture, an estimate",
                    Origin::Ours => "ours, no authority",
                }
            ));
        }
    }
    out
}
