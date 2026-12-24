//! Real cities, each written as a book of planning rules, and one engine that
//! builds from any book.
//!
//! Nothing here is a copy of a map or of a photograph. A book holds the
//! numbers that the city's own planners worked with: how wide its streets
//! are, how large a block is, how wide a plot is, how high a house may go,
//! how steeply the roof falls, how often a window comes, what the walls and
//! the roofs are made of, how much water and how many trees there are. The
//! engine lays blocks, cuts them into plots, and builds a house on every
//! plot by those numbers. Every seed gives another part of the same kind of
//! city, not another city.
//!
//! Books are plain data, so two of them can be merged: `blend` meets their
//! numbers in between and pools their materials, the way `book.rs` merges
//! the books of building types. Ask for it with
//! `kind=real-city;parts=paris-haussmann,amsterdam-canals`.
//!
//! ## Where the numbers come from
//!
//! Stockholm, the inner city. The street width of at least 60 Swedish feet
//! (18 m, with 40 feet or 12 m allowed as an exception), the limit of five
//! storeys over ground and four in a yard building, the facade height of the
//! street width plus 1.5 m, the courtyard of at least half the built area and
//! at least 12 m across, the smallest room height of 2.7 m, the ban on straw,
//! peat and wooden roofs in favour of terracotta, slate or metal, and the cut
//! corner of at least 2.4 m come from the Swedish building statute of 1874
//! (byggnadsstadga, 1874). The height limit of 65 feet (19.8 m) for every
//! kind of building and the greatest roof angle of 45 degrees come from
//! Stockholm's own building order of 1876 (Stockholms byggnadsordning,
//! 1876). Both were read in quotation, with the archive copies named, at
//! walkingstockholm.blogspot.com, "A planning code disguised as a building
//! code" (April 2020); the originals are in the Stockholm City Archives and
//! at Boverket. The street grid of the inner city is Albert Lindhagen's
//! general plan of 1866 and the plans that followed it.
//!
//! Stockholm, Gamla stan. The narrowest alley, Marten Trotzigs grand, is
//! 90 cm wide and has 36 steps (Swedish Wikipedia, "Marten Trotzigs grand",
//! after Stockholms gatunamn). That the oldest houses were timber, that most
//! were rebuilt in brick in the late Middle Ages, that the rich merchant
//! period gave them tall gables and carved doorways, and that the eighteenth
//! century gave many of them new roof forms, comes from the Stockholm City
//! Museum's text on Stadsholmen (Stockholmskallan, SSM_DOK_000037). Plot
//! widths, block depths and alley spacing here are estimates read off maps
//! and photographs, and are marked as estimates below.
//!
//! Umea. The town burned on 25 June 1888; about 2,300 of 3,000 people lost
//! their homes. In rebuilding, thousands of birches were planted along the
//! streets to work as fire breaks, which is why Umea is called the city of
//! birches, and the town plan of 1889 laid out a number of fire lanes 30
//! feet wide (Swedish Wikipedia, "Stadsbranden i Umea", after Mariann
//! Ahnlund, Gatunamn i Umea 1758-1937, Umea University 1973). The centre is
//! 48 blocks between the Ume river, Vastra Esplanaden, the railway and Ostra
//! Kyrkogatan (Swedish Wikipedia, "Umea"). The block here is 85 by 121 m,
//! which is the Forsete block, the one the Utopia quarter stands on, as
//! `quarter.rs` measured it off OpenStreetMap. The width of the esplanades
//! is an estimate from maps.
//!
//! The Utopia quarter itself is not built again here. The town asks
//! `quarter.rs` for it, so what stands in the Umea block is the same model
//! as `kind=city-quarter;moves=like:utopia-umea` builds.
//!
//! Paris. Facade height has followed street width since the royal
//! declaration of 10 April 1783 and the letters patent of 28 August 1784:
//! 11.70 m on a street under 7.80 m, 14.62 m between 7.80 and 9.75 m, and
//! 17.55 m above 9.75 m, with the roof held under a 45 degree line from the
//! eaves. The regulation of 27 July 1859 let facades on streets over 20 m
//! wide reach 20 m, with the roof still under the 45 degree line; Haussmann
//! also set a smallest storey height of 2.60 m. The decree of 23 July 1884
//! raised the table to 12, 15, 18 and 20 m and put the roof under a circular
//! arc instead, and asked for at least 30 square metres of courtyard where
//! rooms look onto it. Haussmann asked that balconies and floor lines run
//! on from house to house within a block, and cut stone was strongly
//! recommended on the great streets. All of this is from French Wikipedia,
//! "Reglements d'urbanisme de Paris", which gives the table after Bernard
//! Landau and C. Mignot; the decrees themselves were not read. Which
//! storeys carry the running balcony is a convention read from photographs.
//!
//! Barcelona. Cerda's plan of 1859 is a grid of blocks 113.3 m square with
//! corners cut at 45 degrees as a chamfer 15 m long, giving a block of
//! 1.24 hectares, with streets of 20, 30 and 60 m and a greatest building
//! height of 16 m, later argued up to 20 m because a 20 m street lets the
//! sun in at 45 degrees (English Wikipedia, "Cerda Plan", after Permanyer
//! and others). Cerda meant two or three sides of each block to be built
//! and the middle to be a garden; four sides were built instead.
//!
//! Amsterdam. The canal belt was decided on 5 March 1613. Its plots began
//! at 18 Amsterdam feet, a foot being 28.13 cm, so 5.06 m, and later went
//! to 20, 22, 24 and 26 feet, that is 5.6 to 7.3 m; double-wide houses on
//! the Herengracht stand on two plots; the main floor is seven to nine steps
//! above the street; warehouses went as deep as 40 m (English Wikipedia,
//! "Canal house", after Herman Janse, Building Amsterdam, 1994). The width
//! of the water and of the quays is an estimate from maps. The belt has
//! been on the UNESCO list since 1 August 2010.
//!
//! New York. The Commissioners' Plan of 1811 made the numbered streets 60
//! feet wide (18.3 m) with about 200 feet (61 m) between each pair, fifteen
//! crosstown streets 100 feet wide (30.5 m), and avenues of which Fifth is
//! 100 feet wide; avenue to avenue the blocks run 800 feet between Sixth and
//! Twelfth and 920 feet between Third and Sixth (244 to 280 m). A standard
//! lot was 100 feet deep, half the depth of the block, and 20 or 25 feet
//! wide, that is 6.1 or 7.6 m (English Wikipedia, "Commissioners' Plan of
//! 1811", after Koeppel and the Encyclopedia of New York City). The 1916
//! Zoning Resolution held the bulk of a building under a line that steps
//! back as it rises, and let a tower over a quarter of the lot rise without
//! a height limit (English Wikipedia, "1916 Zoning Resolution", after Jason
//! M. Barr). The height at the street line and the slope of that line are
//! taken from this engine's own rule `zoning.plane` in `rules.rs`, which
//! cites section 8(c) of the resolution: one and a half times the street
//! width, then three feet up for every foot of setback. One and a half times
//! the 60 foot street of the 1811 plan is 27.5 m, and the slope is one back
//! in three up. The resolution set that multiplier by district, from one to
//! two and a half; this book takes the one that `zoning.plane` names.
//!
//! Marked as estimates, because no authority was found for them: the plot
//! widths, block depths and alley spacing of Gamla stan; the width of Umea's
//! esplanades; the width of Paris's widest streets, which the sources above
//! give only as "over 20 m"; the width of the Amsterdam canals and their
//! quays; and the depth of a Barcelona plot.
//!
//! Convention, read from photographs rather than from any authority: the
//! window spacing, the eaves overhang, how wide a pavement is, how many
//! trees there are, how often a block is left open as a square, what share
//! of the houses turn a gable to the street, the back wings that stand in
//! the yards, and how much of a main street the planted strip down the
//! middle of it takes.
//!
//! Every street width in the books is the width between the facades that
//! face each other across it, which is how the ordinances measure it. The
//! pavement is taken out of that width, never out of the block.
//!
//! This is a design study. It is not a survey and not a reconstruction.

use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// How the streets lie.
pub const GRID: u8 = 0;
pub const LANES: u8 = 1;
pub const ARCS: u8 = 2;
pub const RADIAL: u8 = 3;

/// How far past the half size of the drawn quarter the ground, the water and
/// the plainer far blocks are carried, so that the town reaches the horizon
/// and has no rim.
pub const REACH: f64 = 2.5;

/// How far the bed lies below the surface of the water.
pub const DEEP: f64 = -3.6;

/// How a house is covered.
pub const PITCH: u8 = 0;
pub const MANSARD: u8 = 1;
pub const FLAT: u8 = 2;
pub const FRONT: u8 = 3;
pub const STEPPED: u8 = 4;

/// The planning rules of one city, as numbers the engine reads.
#[derive(Clone, Copy)]
pub struct Book {
    pub id: &'static str,
    pub name: &'static str,
    pub place: &'static str,
    /// How the streets lie: GRID, LANES, ARCS or RADIAL.
    pub lay: u8,
    /// Short and long side of a block, m.
    pub block: (f64, f64),
    /// Corner cut along each side, m. 0 for a square corner.
    pub chamfer: f64,
    /// Width of a main street, an ordinary street and an alley, m.
    pub main: f64,
    pub street: f64,
    pub lane: f64,
    /// How far the plan wanders from straight: 0 ruled, 1 grown.
    pub bend: f64,
    /// Narrowest and widest plot front, m.
    pub plot: (f64, f64),
    /// Least and greatest depth of a house from the street, m.
    pub depth: (f64, f64),
    /// How much of the court is kept open: 0 built over, 1 a garden.
    pub court: f64,
    /// Fewest and most storeys over ground.
    pub storeys: (f64, f64),
    /// Floor to floor above the ground storey, and the ground storey, m.
    pub storey: f64,
    pub shop: f64,
    /// Highest cornice the rules allow, m. 0 for no limit.
    pub cap: f64,
    /// Above the cap the wall steps back this far for each metre of rise.
    /// 0 for no setback.
    pub setback: f64,
    /// PITCH, MANSARD, FLAT, FRONT or STEPPED.
    pub roof: u8,
    /// Rise over run of the roof.
    pub pitch: f64,
    /// The share of houses that turn their gable to the street.
    pub front: f64,
    /// Dormers and chimneys for every ten metres of front.
    pub dormer: f64,
    pub chimney: f64,
    /// How far the eaves reach out, m.
    pub eaves: f64,
    /// Window centres along the front, m, and the window itself, m.
    pub bay: f64,
    pub win: (f64, f64),
    /// Storeys of shopfront at the foot.
    pub base: f64,
    /// Share of houses with a running balcony, and with a bay window.
    pub band: f64,
    pub oriel: f64,
    pub wall: &'static [Mat],
    pub top: &'static [Mat],
    pub sash: Mat,
    /// Width of the water and of the quay beside it, m. 0 for dry land.
    pub water: f64,
    pub quay: f64,
    /// Street trees for every ten metres of kerb.
    pub trees: f64,
    /// Share of blocks that are squares instead of houses.
    pub square: f64,
    /// The landmark: 0 none, 1 a church with a spire, 2 a dome, 3 a tower.
    pub mark: u8,
}

const PLASTER_NORTH: &[Mat] = &[Mat::Plaster, Mat::Mudbrick, Mat::Brick, Mat::RedPaint, Mat::Limestone, Mat::Plaster];
const PLASTER_CITY: &[Mat] = &[Mat::Plaster, Mat::Limestone, Mat::Whitewash, Mat::Plaster, Mat::Granite, Mat::Brick];
const TIMBER_TOWN: &[Mat] = &[Mat::RedPaint, Mat::Whitewash, Mat::Timber, Mat::Plaster, Mat::Brick, Mat::Whitewash];
const CUT_STONE: &[Mat] = &[Mat::Limestone, Mat::Limestone, Mat::Stone, Mat::Limestone, Mat::Plaster];
const RENDER_SOUTH: &[Mat] = &[Mat::Plaster, Mat::Whitewash, Mat::Limestone, Mat::Mudbrick, Mat::Plaster];
const DUTCH_BRICK: &[Mat] = &[Mat::Brick, Mat::Brick, Mat::Brick, Mat::Stone, Mat::Plaster];
const AMERICAN: &[Mat] = &[Mat::Brick, Mat::Brick, Mat::Limestone, Mat::Brick, Mat::Stone, Mat::Granite, Mat::Brick, Mat::Concrete];

const SHEET_AND_TILE: &[Mat] = &[Mat::DarkMetal, Mat::ClayTile, Mat::Slate, Mat::DarkMetal];
const SHEET_METAL: &[Mat] = &[Mat::DarkMetal, Mat::Slate, Mat::DarkMetal, Mat::ClayTile];
const ZINC: &[Mat] = &[Mat::Slate, Mat::Steel, Mat::Slate];
const SOUTH_TILE: &[Mat] = &[Mat::ClayTile, Mat::ClayTile, Mat::Paving];
const DUTCH_ROOF: &[Mat] = &[Mat::ClayTile, Mat::Slate, Mat::ClayTile, Mat::DarkMetal, Mat::Slate];
const FLAT_TOP: &[Mat] = &[Mat::Paving, Mat::Concrete, Mat::DarkMetal];

pub const BOOKS: &[Book] = &[
    // Gamla stan. Lanes, narrow plots, ochre and rust plaster, steep roofs of
    // sheet metal and tile, a quay along the water, a church with a spire.
    Book {
        id: "stockholm-gamla-stan", name: "Stockholm, Gamla stan", place: "Stockholm, the old town",
        lay: LANES, block: (28.0, 74.0), chamfer: 0.0,
        main: 9.0, street: 6.0, lane: 4.0, bend: 0.85,
        plot: (5.0, 9.5), depth: (9.0, 13.5), court: 0.18,
        storeys: (3.0, 5.0), storey: 2.85, shop: 3.3,
        cap: 19.8, setback: 0.0,
        roof: PITCH, pitch: 1.0, front: 0.45, dormer: 0.9, chimney: 1.1, eaves: 0.35,
        bay: 2.5, win: (1.0, 1.5), base: 1.0, band: 0.0, oriel: 0.05,
        wall: PLASTER_NORTH, top: SHEET_AND_TILE, sash: Mat::Whitewash,
        water: 70.0, quay: 11.0, trees: 0.0, square: 0.1, mark: 1,
    },
    // The inner city of the Lindhagen plan: closed blocks with courts, five
    // to seven storeys, eighteen metre streets, mansards and bay windows.
    Book {
        id: "stockholm-inner", name: "Stockholm, inner city", place: "Stockholm, Ostermalm and Vasastan",
        lay: GRID, block: (62.0, 104.0), chamfer: 3.4,
        main: 30.0, street: 18.0, lane: 12.0, bend: 0.12,
        plot: (14.0, 24.0), depth: (13.0, 16.0), court: 0.72,
        storeys: (5.0, 7.0), storey: 3.1, shop: 4.2,
        cap: 19.8, setback: 0.0,
        roof: MANSARD, pitch: 0.9, front: 0.0, dormer: 1.0, chimney: 0.7, eaves: 0.4,
        bay: 3.2, win: (1.25, 2.0), base: 1.0, band: 0.3, oriel: 0.34,
        wall: PLASTER_CITY, top: SHEET_METAL, sash: Mat::Whitewash,
        water: 0.0, quay: 0.0, trees: 0.5, square: 0.09, mark: 3,
    },
    // Umea after the fire: the river, broad esplanades of birches, timber
    // houses and brick, and low blocks between them.
    Book {
        id: "umea", name: "Umea", place: "Umea, after the fire of 1888",
        lay: GRID, block: (85.0, 121.0), chamfer: 0.0,
        main: 36.0, street: 16.0, lane: 8.9, bend: 0.1,
        plot: (11.0, 20.0), depth: (11.0, 15.0), court: 0.68,
        storeys: (2.0, 4.0), storey: 3.0, shop: 3.6,
        cap: 0.0, setback: 0.0,
        roof: PITCH, pitch: 0.75, front: 0.22, dormer: 0.5, chimney: 0.9, eaves: 0.6,
        bay: 2.9, win: (1.15, 1.6), base: 1.0, band: 0.07, oriel: 0.14,
        wall: TIMBER_TOWN, top: SHEET_METAL, sash: Mat::Whitewash,
        water: 320.0, quay: 14.0, trees: 1.5, square: 0.06, mark: 1,
    },
    // Haussmann's Paris: cut stone to a flat cornice line, running balconies,
    // a mansard of slate, and avenues that meet at a place.
    Book {
        id: "paris-haussmann", name: "Paris, Haussmann", place: "Paris, 1853 to 1927",
        lay: RADIAL, block: (58.0, 112.0), chamfer: 6.0,
        main: 30.0, street: 20.0, lane: 9.6, bend: 0.06,
        plot: (12.0, 22.0), depth: (13.0, 17.0), court: 0.5,
        storeys: (6.0, 6.0), storey: 3.0, shop: 4.3,
        cap: 20.0, setback: 0.0,
        roof: MANSARD, pitch: 1.0, front: 0.0, dormer: 1.1, chimney: 1.4, eaves: 0.35,
        bay: 3.0, win: (1.3, 2.3), base: 1.0, band: 0.92, oriel: 0.06,
        wall: CUT_STONE, top: ZINC, sash: Mat::Whitewash,
        water: 0.0, quay: 0.0, trees: 1.6, square: 0.08, mark: 2,
    },
    // Cerda's Eixample: blocks of 113.3 m with 15 m chamfers, 20 m streets,
    // flat roofs and terraces, and a garden left in the middle.
    Book {
        id: "barcelona-eixample", name: "Barcelona, Eixample", place: "Barcelona, after Cerda, 1859",
        lay: GRID, block: (113.3, 113.3), chamfer: 15.0,
        main: 60.0, street: 20.0, lane: 20.0, bend: 0.0,
        plot: (13.0, 24.0), depth: (17.0, 24.0), court: 0.44,
        storeys: (5.0, 7.0), storey: 3.1, shop: 4.4,
        cap: 20.0, setback: 0.0,
        roof: FLAT, pitch: 0.2, front: 0.0, dormer: 0.0, chimney: 0.5, eaves: 0.1,
        bay: 3.4, win: (1.4, 2.4), base: 1.0, band: 0.78, oriel: 0.1,
        wall: RENDER_SOUTH, top: SOUTH_TILE, sash: Mat::DarkTimber,
        water: 0.0, quay: 0.0, trees: 1.4, square: 0.07, mark: 2,
    },
    // The canal belt: curved bands of brick houses, narrow plots, gables to
    // the water, quays with elms, and bridges.
    Book {
        id: "amsterdam-canals", name: "Amsterdam, canal belt", place: "Amsterdam, from 1613",
        lay: ARCS, block: (52.0, 86.0), chamfer: 0.0,
        main: 24.0, street: 12.0, lane: 4.0, bend: 0.0,
        plot: (5.1, 7.4), depth: (16.0, 25.0), court: 0.68,
        storeys: (4.0, 5.0), storey: 3.0, shop: 3.4,
        cap: 0.0, setback: 0.0,
        roof: FRONT, pitch: 1.1, front: 1.0, dormer: 0.2, chimney: 0.8, eaves: 0.12,
        bay: 1.85, win: (1.15, 2.0), base: 1.0, band: 0.1, oriel: 0.0,
        wall: DUTCH_BRICK, top: DUTCH_ROOF, sash: Mat::Whitewash,
        water: 26.0, quay: 9.0, trees: 1.2, square: 0.05, mark: 1,
    },
    // Manhattan: the grid of 1811 and the setback envelope of 1916, on lots
    // of twenty-five feet, with water towers and flat roofs.
    Book {
        id: "new-york-grid", name: "New York, Manhattan", place: "New York, 1811 grid and 1916 zoning",
        lay: GRID, block: (61.0, 260.0), chamfer: 0.0,
        main: 30.5, street: 18.3, lane: 18.3, bend: 0.0,
        plot: (7.6, 30.5), depth: (22.0, 30.5), court: 0.1,
        storeys: (6.0, 24.0), storey: 3.4, shop: 4.8,
        cap: 27.5, setback: 0.3334,
        roof: STEPPED, pitch: 0.0, front: 0.0, dormer: 0.0, chimney: 0.4, eaves: 0.0,
        bay: 3.0, win: (1.5, 2.2), base: 1.0, band: 0.12, oriel: 0.04,
        wall: AMERICAN, top: FLAT_TOP, sash: Mat::DarkMetal,
        water: 0.0, quay: 0.0, trees: 0.7, square: 0.05, mark: 3,
    },
];

pub fn book(id: &str) -> Option<&'static Book> {
    for b in BOOKS.iter() {
        if b.id == id {
            return Some(b);
        }
    }
    None
}

/// Two books met in between: numbers interpolated, choices taken from the
/// side that weighs more, materials pooled. This is how `book.rs` merges the
/// books of building types, applied to whole cities.
pub fn blend(a: &Book, b: &Book, k: f64) -> Book {
    let f = |x: f64, y: f64| lerp(x, y, k);
    let pair = |x: (f64, f64), y: (f64, f64)| (f(x.0, y.0), f(x.1, y.1));
    let near = k < 0.5;
    Book {
        id: if near { a.id } else { b.id },
        name: if near { a.name } else { b.name },
        place: if near { a.place } else { b.place },
        lay: if near { a.lay } else { b.lay },
        block: pair(a.block, b.block),
        chamfer: f(a.chamfer, b.chamfer),
        main: f(a.main, b.main),
        street: f(a.street, b.street),
        lane: f(a.lane, b.lane),
        bend: f(a.bend, b.bend),
        plot: pair(a.plot, b.plot),
        depth: pair(a.depth, b.depth),
        court: f(a.court, b.court),
        storeys: pair(a.storeys, b.storeys),
        storey: f(a.storey, b.storey),
        shop: f(a.shop, b.shop),
        cap: if a.cap == 0.0 || b.cap == 0.0 { max(a.cap, b.cap) } else { f(a.cap, b.cap) },
        setback: f(a.setback, b.setback),
        roof: if near { a.roof } else { b.roof },
        pitch: f(a.pitch, b.pitch),
        dormer: f(a.dormer, b.dormer),
        front: f(a.front, b.front),
        chimney: f(a.chimney, b.chimney),
        eaves: f(a.eaves, b.eaves),
        bay: f(a.bay, b.bay),
        win: pair(a.win, b.win),
        base: f(a.base, b.base),
        band: f(a.band, b.band),
        oriel: f(a.oriel, b.oriel),
        wall: if near { a.wall } else { b.wall },
        top: if near { a.top } else { b.top },
        sash: if near { a.sash } else { b.sash },
        water: f(a.water, b.water),
        quay: f(a.quay, b.quay),
        trees: f(a.trees, b.trees),
        square: f(a.square, b.square),
        mark: if near { a.mark } else { b.mark },
    }
}

// The grammar: which city, which part of it, and from where it is seen.

const CITIES: &[Move] = &[
    ("stockholm-gamla-stan", "Stockholm, Gamla stan", 0),
    ("stockholm-inner", "Stockholm, the inner city", 0),
    ("umea", "Umea after the fire", 0),
    ("paris-haussmann", "Paris, Haussmann", 0),
    ("barcelona-eixample", "Barcelona, the Eixample", 0),
    ("amsterdam-canals", "Amsterdam, the canal belt", 0),
    ("new-york-grid", "New York, the Manhattan grid", 0),
];

const PARTS: &[Move] = &[
    ("plain-quarter", "A quarter of ordinary blocks", 0),
    ("by-the-water", "Where the city meets its water", 1),
    ("round-a-square", "Round a square with a landmark on it", 1),
    ("along-a-main-street", "Along the widest street", 0),
];

const EYES: &[Move] = &[
    ("from-the-air", "From the air, over the roofs", 0),
    ("from-the-street", "From the pavement, looking along a street", 0),
];

/// How far into its life the quarter has got. Few quarters stand as they
/// were first built: storeys were added, plots were rebuilt, and older, lower
/// houses were left standing between the new ones.
const AGES: &[Move] = &[
    ("as-first-built", "As first built, to the rule of its day", 0),
    ("raised-a-storey", "Raised by a storey, with a new roof", 0),
    ("patched", "Patched: older and lower houses left between", 0),
    ("new-infill", "New buildings put in on a few plots", 0),
];

/// What the land does under the quarter.
const GROUNDS: &[Move] = &[
    ("level-ground", "Level ground", 0),
    ("falls-to-the-water", "Falling to the water", 1),
    ("on-a-ridge", "Rising over a ridge", 0),
];

/// What goes on at street level, which decides the ground floor.
const TRADES: &[Move] = &[
    ("homes-only", "Homes only, a door to each house", 0),
    ("shops-below", "Shops below, homes above", 0),
    ("workshops-and-yards", "Workshops with yards behind", 0),
    ("offices-and-banks", "Offices and banks, a tall base", 0),
];

/// Whether one builder laid the whole block or each plot was built on its own.
const GRAINS: &[Move] = &[
    ("one-builder", "One builder, one height, one colour", 0),
    ("plot-by-plot", "Plot by plot, each its own", 0),
];

pub const GRAMMAR: Grammar = Grammar {
    id: "real-city",
    name: "Real cities",
    families: &[
        ("City", CITIES),
        ("Part", PARTS),
        ("Seen", EYES),
        ("Age", AGES),
        ("Ground", GROUNDS),
        ("Trade", TRADES),
        ("Grain", GRAINS),
    ],
};

pub const CITY: usize = 0;
pub const PART: usize = 1;
pub const EYE: usize = 2;
pub const AGE: usize = 3;
pub const GROUND: usize = 4;
pub const TRADE: usize = 5;
pub const GRAIN: usize = 6;

/// Everything the engine carries while it builds.
struct Town {
    b: Book,
    walls: Vec<Mat>,
    tops: Vec<Mat>,
    /// Half size of the land.
    hx: f64,
    hy: f64,
    /// Where the camera stands, and how near a house has to be to be built
    /// in full.
    eye: V2,
    detail: f64,
    /// The wave that bends the plan.
    wave: [f64; 4],
    /// Most storeys the request allows.
    cap: f64,
    /// Which age, ground, trade and grain the design asked for.
    age: usize,
    ground: usize,
    trade: usize,
    grain: usize,
    /// How far the ground rises or falls over the quarter.
    lift: f64,
}

impl Town {
    /// From the ruled plan to the ground.
    fn at(&self, p: V2) -> V2 {
        let k = &self.wave;
        p2(p.x + k[0] * sin(p.y * k[1]), p.y + k[2] * sin(p.x * k[3]))
    }
    /// How high the land lies under a point of the ruled plan.
    fn rise(&self, p: V2) -> f64 {
        if self.ground == 1 {
            // Falling to the water, which lies off the low edge.
            return self.lift * smooth(limit((p.y + self.hy) / (2.0 * self.hy), 0.0, 1.0));
        }
        if self.ground == 2 {
            // A ridge down the middle, as Stadsholmen has, falling away at
            // both ends so that the water's edge stays at the water.
            let across = smooth(limit(1.0 - size(p.x) / (self.hx * 0.8), 0.0, 1.0));
            let along = smooth(limit((p.y + self.hy) / (self.hy * 0.7), 0.0, 1.0));
            return self.lift * across * along;
        }
        0.0
    }
    fn ring(&self, poly: &Vec<V2>) -> Vec<V2> {
        let mut out = Vec::new();
        for q in poly.iter() {
            out.push(self.at(*q));
        }
        out
    }
    fn wall_of(&self, rng: &mut Rng) -> Mat {
        self.walls[rng.below(self.walls.len())]
    }
    fn top_of(&self, rng: &mut Rng) -> Mat {
        self.tops[rng.below(self.tops.len())]
    }
}

fn size(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// Twice the area of a ring, positive when it turns counter-clockwise.
fn turn(poly: &Vec<V2>) -> f64 {
    let mut a = 0.0;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        a += p.x * q.y - q.x * p.y;
    }
    a
}

/// A ring moved inward by `d`. The ring must turn counter-clockwise, so that
/// inward is to the left of travel. An empty answer means nothing is left.
/// True when a point lies inside a ring. Counts how often a ray from the
/// point crosses the ring's sides.
fn inside(poly: &Vec<V2>, p: V2) -> bool {
    let mut n = false;
    for i in 0..poly.len() {
        let (a, c) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.y > p.y) != (c.y > p.y) {
            let x = a.x + (p.y - a.y) / (c.y - a.y) * (c.x - a.x);
            if p.x < x {
                n = !n;
            }
        }
    }
    n
}

fn inset(poly: &Vec<V2>, d: f64) -> Vec<V2> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let mut out: Vec<V2> = Vec::new();
    for i in 0..n {
        let p = poly[i];
        let a = poly[(i + n - 1) % n];
        let b = poly[(i + 1) % n];
        let l0 = max(dist2(a, p), 1e-9);
        let l1 = max(dist2(p, b), 1e-9);
        let n0 = p2(-(p.y - a.y) / l0, (p.x - a.x) / l0);
        let n1 = p2(-(b.y - p.y) / l1, (b.x - p.x) / l1);
        let (mut bx, mut by) = (n0.x + n1.x, n0.y + n1.y);
        let l = root(bx * bx + by * by);
        if l < 1e-6 {
            continue;
        }
        bx /= l;
        by /= l;
        let k = d / max(bx * n1.x + by * n1.y, 0.34);
        out.push(p2(p.x + bx * k, p.y + by * k));
    }
    if out.len() < 3 || turn(&out) < 1.0 {
        return Vec::new();
    }
    out
}

/// What is left of a ring on the side `ax + by <= c`.
fn clip(poly: &Vec<V2>, a: f64, b: f64, c: f64) -> Vec<V2> {
    let n = poly.len();
    let mut out: Vec<V2> = Vec::new();
    for i in 0..n {
        let p = poly[i];
        let q = poly[(i + 1) % n];
        let (dp, dq) = (a * p.x + b * p.y - c, a * q.x + b * q.y - c);
        if dp <= 0.0 {
            out.push(p);
        }
        if (dp < 0.0 && dq > 0.0) || (dp > 0.0 && dq < 0.0) {
            let t = dp / (dp - dq);
            out.push(p2(lerp(p.x, q.x, t), lerp(p.y, q.y, t)));
        }
    }
    if out.len() < 3 {
        return Vec::new();
    }
    out
}

/// A rectangle as a ring that turns counter-clockwise, with its corners cut.
/// `cut` is the length of the cut face itself, as Cerda gave it.
fn boxed(r: [f64; 4], cut: f64) -> Vec<V2> {
    let mut poly = vec![p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    if cut > 0.3 {
        let c = min(cut * 0.7071068, min(r[2] - r[0], r[3] - r[1]) * 0.4);
        poly = clip(&poly, -1.0, -1.0, -(r[0] + r[1]) - c);
        poly = clip(&poly, 1.0, -1.0, (r[2] - r[1]) - c);
        poly = clip(&poly, 1.0, 1.0, (r[2] + r[3]) - c);
        poly = clip(&poly, -1.0, 1.0, (-r[0] + r[3]) - c);
    }
    poly
}

/// Where the circles of a ring city have their centre, and the radius of each
/// band of canal and houses.
fn arcs(t: &Town) -> (V2, f64, Vec<f64>) {
    let r0 = t.hx * 2.6;
    let span = t.b.block.0 * 2.0 + t.b.street * 2.0 + t.b.water + t.b.quay * 2.0;
    let mut out = Vec::new();
    let mut r = r0 - t.hy;
    while r < r0 + t.hy {
        out.push(r);
        r += span;
    }
    (p2(0.0, -r0), span, out)
}

/// The half angle at radius `r` that reaches `out` to each side across the
/// plan. Near the middle of the circles that is the whole turn.
fn fan(out: f64, r: f64) -> f64 {
    if r <= out * 1.02 {
        PI
    } else {
        angle(out, root(r * r - out * out))
    }
}

/// The near bank of the river, as a line across the plan. The water lies
/// on the low side of it.
fn river(t: &Town, x: f64) -> f64 {
    -t.hy - 6.0 + 9.0 * sin(x * 0.0035)
}

/// True where the water of this book lies. The ground is not laid here, so
/// that no slab covers the water and makes it read as a road.
fn wet(t: &Town, p: V2) -> bool {
    let b = t.b;
    if b.water < 1.0 {
        return false;
    }
    if b.lay == ARCS {
        let (mid, span, bands) = arcs(t);
        let r = dist2(p, mid);
        // Which band of the belt this point falls in, and how far it is
        // from the middle of that band.
        let k = ((r - bands[0]) / span + 0.5).floor();
        return size(r - (bands[0] + k * span)) < b.water / 2.0;
    }
    p.y < river(t, p.x) && p.y > river(t, p.x) - b.water
}

/// How many leaves a tree at `p` is given. A count over a thousand is what
/// makes the tree builder draw a tree twig by twig, with leaves of a hand's
/// width; under it the crown is a cheap spray of leaves as wide as the tree
/// is tall, which is only right far from the eye. So the count falls with
/// the distance, and the tree builder's own crowd rule keeps the total down.
fn leafage(t: &Town, p: V2) -> usize {
    let off = dist2(p, t.eye);
    if off < t.detail * 0.3 {
        2200
    } else if off < t.detail * 0.7 {
        1200
    } else {
        40
    }
}

/// Trees, lamps and kerb along the streets of one block, then its houses.
fn pave(m: &mut Model, t: &Town, ring: &Vec<V2>, lift: f64, rng: &mut Rng) {
    m.place(0.0, 0.0, lift, 0.0);
    // The block's edge is the line the houses are built on, so the pavement
    // is laid outside it, in the street, and the kerb stands at its far edge.
    let walk = walk_of(t);
    let kerb = inset(ring, -walk);
    let bent = t.ring(if kerb.len() > 2 { &kerb } else { ring });
    let inner = t.ring(ring);
    m.el(Kind::Road, "pavement");
    // The pavement is a band between the building line and the kerb, not a
    // slab over the whole block. Paving the block over showed through as
    // bare stone wherever a house did not cover it.
    if kerb.len() > 2 && bent.len() == inner.len() {
        for i in 0..bent.len() {
            let j = (i + 1) % bent.len();
            m.quad(Mat::Paving, p3(bent[i].x, bent[i].y, 0.15), p3(bent[j].x, bent[j].y, 0.15), p3(inner[j].x, inner[j].y, 0.15), p3(inner[i].x, inner[i].y, 0.15));
        }
    } else {
        m.cap(Mat::Paving, &bent, 0.15, true);
    }
    m.el(Kind::Road, "kerb");
    for i in 0..bent.len() {
        let l = along(bent[i], bent[(i + 1) % bent.len()]);
        m.block(Mat::Granite, &l, 0.0, l.l, -0.06, 0.16, 0.0, 0.17);
    }
    let edge = if kerb.len() > 2 { kerb } else { ring.clone() };
    for i in 0..edge.len() {
        let l = along(edge[i], edge[(i + 1) % edge.len()]);
        let n = (l.l * t.b.trees / 10.0) as usize;
        for k in 0..n {
            let u = l.l * (k as f64 + 0.5) / n as f64;
            if u < 4.0 || u > l.l - 4.0 {
                continue;
            }
            // Trees stand in the pavement, inside the kerb.
            let q = t.at(l.flat(u, -min(1.5, walk * 0.5)));
            m.leaves = leafage(t, q);
            m.tree(q.x, q.y, 0.16, rng.range(7.0, 12.0), 0, rng);
        }
        // A lamp every twenty-five metres, facing the carriageway.
        let k = max(1.0, (l.l / 25.0).floor()) as usize;
        for j in 0..k {
            let u = l.l * (j as f64 + 0.5) / k as f64;
            let c = t.at(l.flat(u, -min(0.9, walk * 0.3)));
            let o = t.at(l.flat(u, 1.4));
            let g = max(dist2(c, o), 1e-9);
            crate::site::lamp(m, c, p2((o.x - c.x) / g, (o.y - c.y) / g), if t.b.street > 20.0 { 9.0 } else { 6.2 });
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// A planted strip down the middle of a main street, with trees in it.
/// Umea's esplanades were laid out after the fire of 1888 as wide planted
/// streets that fire could not cross, and the birches in them are what the
/// town is known for. The width of the street is the book's; how much of it
/// the strip takes was read from photographs.
fn esplanade(m: &mut Model, t: &Town, a: V2, c: V2, wide: f64, rng: &mut Rng) {
    let b = t.b;
    if b.trees < 0.3 || wide < 20.0 {
        return;
    }
    let strip = min(wide * 0.3, 9.0);
    let l = along(a, c);
    let n = 40;
    m.el(Kind::Road, "esplanade");
    for i in 0..n {
        let (u0, u1) = (l.l * i as f64 / n as f64, l.l * (i + 1) as f64 / n as f64);
        let q = |u: f64, v: f64| {
            let p = l.flat(u, v);
            let g = t.at(p);
            p3(g.x, g.y, t.rise(p) + 0.16)
        };
        m.quad(Mat::Grass, q(u0, -strip / 2.0), q(u1, -strip / 2.0), q(u1, strip / 2.0), q(u0, strip / 2.0));
    }
    // Two rows of birches down it, at the spacing the book gives.
    let step = 10.0 / max(b.trees, 0.1);
    let mut u = step;
    while u < l.l - 4.0 {
        for s in [-1.0, 1.0] {
            let p = l.flat(u, s * strip * 0.28);
            let g = t.at(p);
            m.leaves = leafage(t, g);
            m.tree(g.x, g.y, t.rise(p) + 0.16, rng.range(9.0, 14.0), 0, rng);
        }
        u += step;
    }
}

/// How wide the pavement is. It is taken out of the street, never out of the
/// block, so that the street width of the book is the width between facades.
fn walk_of(t: &Town) -> f64 {
    min(3.2, max(t.b.street * 0.26, 0.6))
}

/// The ground a block is laid on. A block is one terrace, so that its houses
/// and its pavement meet, and the streets fall between the blocks.
fn lift_of(t: &Town, ring: &Vec<V2>) -> f64 {
    let mut z: f64 = 0.0;
    for q in ring.iter() {
        z = max(z, t.rise(*q));
    }
    z
}

/// A square: paving, trees round the edge, benches and a fountain.
fn square(m: &mut Model, t: &Town, ring: &Vec<V2>, lift: f64, rng: &mut Rng) {
    m.place(0.0, 0.0, lift, 0.0);
    let bent = t.ring(ring);
    m.el(Kind::Road, "square");
    m.cap(if rng.chance(0.5) { Mat::Granite } else { Mat::Paving }, &bent, 0.16, true);
    let inner = inset(ring, 6.0);
    if inner.len() > 2 {
        let mut cx = 0.0;
        let mut cy = 0.0;
        for q in inner.iter() {
            cx += q.x / inner.len() as f64;
            cy += q.y / inner.len() as f64;
        }
        if rng.chance(0.55) {
            m.el(Kind::Ornament, "fountain");
            let c = t.at(p2(cx, cy));
            m.drum(Mat::Granite, c.x, c.y, 4.2, 0.16, 0.8, 18);
            m.drum(Mat::Water, c.x, c.y, 3.9, 0.8, 0.86, 18);
            m.drum(Mat::Granite, c.x, c.y, 0.8, 0.8, 2.6, 12);
            m.drum(Mat::Granite, c.x, c.y, 1.7, 2.6, 2.8, 14);
        }
        for q in inner.iter() {
            if rng.chance(0.6) {
                let c = t.at(*q);
                m.leaves = leafage(t, c);
                m.tree(c.x, c.y, 0.16, rng.range(8.0, 13.0), 0, rng);
            }
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
}

/// The Utopia quarter of Umea, set into a block of the town. It is asked of
/// the city-quarter book, not copied, so a change there shows up here. The
/// outline that book uses for it is the Forsete block measured off
/// OpenStreetMap, which is the block this town's blocks are sized from.
fn utopia(m: &mut Model, t: &Town, ring: &Vec<V2>, lift: f64, rng: &mut Rng) -> f64 {
    let mut c = p2(0.0, 0.0);
    for q in ring.iter() {
        c.x += q.x / ring.len() as f64;
        c.y += q.y / ring.len() as f64;
    }
    // The long way of the block, with the short way across it.
    let (mut long, mut short, mut at) = (0.0, 1.0e9, 0usize);
    for i in 0..ring.len() {
        let l = along(ring[i], ring[(i + 1) % ring.len()]);
        if l.l > long {
            long = l.l;
            at = i;
        }
        short = min(short, l.l);
    }
    let (a, e) = (ring[at], ring[(at + 1) % ring.len()]);
    let dir = angle(e.y - a.y, e.x - a.x);
    let g = t.at(c);
    // As wide as the block holds. The quarter is seven tenths as deep as it
    // is wide, so the short way of the block sets a width of its own.
    // Room is left all round, because the quarter carries canopies and
    // steps that stand outside the outline it is drawn from.
    let wide = min(min(long - 18.0, (short - 16.0) / 0.70), 124.0);
    if wide < 40.0 {
        return blockfill(m, t, ring, lift, rng) - lift;
    }
    let was = (m.lod, m.sash, m.leaves);
    m.lod = 1;
    m.leaves = 60;
    m.place(g.x, g.y, lift, dir);
    // The moves of the Utopia work, read out in full. The quarter reads
    // single words, so `like:` has to be expanded before it is handed on,
    // or none of the work's moves would be heard at all. The one word
    // changed is the season: the work is drawn in deep winter, and a block
    // under snow in the middle of a summer town would be wrong.
    let text = crate::examples::expand("city-quarter", "like:utopia-umea,white-night", 7);
    let out = crate::quarter::build(m, &text, wide, 5, 7, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    m.lod = was.0;
    m.sash = was.1;
    m.leaves = was.2;
    out
}

/// Houses along every street side of a block, and a court behind them.
/// Returns the height of the tallest house on it.
fn blockfill(m: &mut Model, t: &Town, ring: &Vec<V2>, lift: f64, rng: &mut Rng) -> f64 {
    let b = t.b;
    // The ring is the building line itself: the street of the book is the
    // width between the facades that face each other across it.
    let line = ring.clone();
    let mut high: f64 = 0.0;
    if line.len() < 3 {
        return 0.0;
    }
    // One builder lays the whole block to one width, one height and one
    // colour; otherwise every plot is its own.
    let same = Plot {
        w: rng.range(b.plot.0, b.plot.1),
        d: rng.range(b.depth.0, b.depth.1),
        floors: storeys_of(t, rng),
        wall: t.wall_of(rng),
        cover: t.top_of(rng),
        tint: rng.range(-18.0, 14.0) as i8,
        sort: 0,
        ends: (false, false),
    };
    for i in 0..line.len() {
        let a = line[i];
        let c = line[(i + 1) % line.len()];
        let l = along(a, c);
        if l.l < 3.4 {
            continue;
        }
        let dir = angle(c.y - a.y, c.x - a.x);
        // A cut corner is too short for a plot of its own, so one house takes
        // the whole of it: the chamfer building of the Eixample and of the
        // Lindhagen blocks.
        let short = l.l < b.plot.0 * 1.1;
        let mut u = 0.0;
        while u + b.plot.0 * 0.5 < l.l && (!short || u < 0.1) {
            let mut lot = if t.grain == 0 {
                same
            } else {
                Plot {
                    w: rng.range(b.plot.0, b.plot.1),
                    d: rng.range(b.depth.0, b.depth.1),
                    floors: storeys_of(t, rng),
                    wall: t.wall_of(rng),
                    cover: t.top_of(rng),
                    tint: rng.range(-30.0, 22.0) as i8,
                    sort: 0,
                    ends: (false, false),
                }
            };
            // An older house left standing, or a new one put in on one plot.
            if t.age == 2 && rng.chance(0.3) {
                lot.sort = 1;
                lot.floors = if lot.floors > 2 { lot.floors * 2 / 3 } else { 1 };
            } else if t.age == 3 && rng.chance(0.16) {
                lot.sort = 2;
                lot.floors = lot.floors + 2;
            }
            if short || l.l - u - lot.w < b.plot.0 {
                lot.w = l.l - u;
            }
            // Even where one builder laid the whole block, no two houses
            // weather or burn alike, which is what gives a street of brick
            // its grain.
            lot.tint = rng.range(-30.0, 22.0) as i8;
            let mid = l.flat(u + lot.w / 2.0, 0.0);
            // A house may be no deeper than the block is wide at this
            // point. On a wedge cut by an avenue the two sides would
            // otherwise build through one another, and the backs and
            // flanks that came through would stand bare in the far street.
            let mut room = lot.d;
            while room > 3.5 && !inside(&line, l.flat(u + lot.w / 2.0, -room)) {
                room -= 1.0;
            }
            lot.d = max(3.5, room);
            let g = t.at(mid);
            let off = dist2(g, t.eye);
            let near = off < t.detail;
            // The first and last house of a run turns its flank to the
            // street that crosses at the corner. A corner house in any of
            // these cities carries its front round that corner, so the
            // flank that will never be built against gets its windows.
            let turns = off < t.detail * 2.0;
            lot.ends = (turns && u < 0.1, turns && u + lot.w > l.l - 0.1);
            let was = m.lod;
            m.lod = if near { 0 } else { 1 };
            m.place(g.x, g.y, lift, dir + turnage(t, mid));
            high = max(high, lift + house(m, t, &lot, near, rng));
            m.lod = was;
            u += lot.w;
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    // What is left inside is a court, a garden or more building. A block
    // too narrow to hold one is solid, as the wedges between Haussmann's
    // avenues are: the offset would turn itself inside out there, so the
    // way it turns is asked before anything is laid in it.
    let court = inset(ring, (b.depth.0 + b.depth.1) / 2.0);
    if court.len() > 2 && turn(&court) > 60.0 {
        let mut bent = Vec::new();
        for q in court.iter() {
            let g = t.at(*q);
            bent.push(p2(g.x, g.y));
        }
        m.el(Kind::Terrain, "court");
        let mat = if b.court > 0.55 { Mat::Grass } else if b.court > 0.3 { Mat::Paving } else { Mat::Asphalt };
        m.cap(mat, &bent, lift + 0.2, true);
        // Back wings in the yard: the gardshus of a Stockholm block, the
        // batiment sur cour of a Paris one, the workshops that fill the
        // middle of an Eixample block. A yard that is mostly green keeps
        // them out.
        if b.court < 0.62 {
            for k in 0..court.len() {
                let (ca, ce) = (court[k], court[(k + 1) % court.len()]);
                let l = along(ca, ce);
                if l.l < 9.0 {
                    continue;
                }
                let dir = angle(ce.y - ca.y, ce.x - ca.x);
                let mut u = rng.range(1.0, 4.0);
                while u + 7.0 < l.l {
                    let w = rng.range(6.0, 12.0);
                    let dp = rng.range(5.0, 9.0);
                    if !rng.chance(0.62) {
                        u += w + rng.range(2.0, 7.0);
                        continue;
                    }
                    // The inside of the yard is to the left of its edge.
                    let mid = l.flat(u + w / 2.0, -dp / 2.0);
                    let g = t.at(mid);
                    let n = rng.range(1.0, 3.4) as usize + 1;
                    let z = n as f64 * b.storey;
                    let (wa, tp) = (t.wall_of(rng), t.top_of(rng));
                    m.place(g.x, g.y, lift + 0.2, dir + turnage(t, mid));
                    m.el(Kind::Wall, "back wing");
                    m.cube(wa, -w / 2.0, -dp / 2.0, 0.0, w / 2.0, dp / 2.0, z);
                    m.el(Kind::Roof, "wing roof");
                    m.cube(tp, -w / 2.0 - 0.2, -dp / 2.0 - 0.2, z, w / 2.0 + 0.2, dp / 2.0 + 0.2, z + 0.25);
                    m.place(0.0, 0.0, 0.0, 0.0);
                    u += w + rng.range(2.0, 7.0);
                }
            }
        }
        // A workshop quarter keeps sheds and stores in its yards.
        if t.trade == 2 {
            for (k, q) in court.iter().enumerate() {
                if k % 2 > 0 || !rng.chance(0.6) {
                    continue;
                }
                let g = t.at(*q);
                m.el(Kind::Wall, "shed");
                m.cube(Mat::DarkTimber, g.x - 2.6, g.y - 2.0, lift + 0.2, g.x + 2.6, g.y + 2.0, lift + 2.9);
                m.el(Kind::Roof, "shed roof");
                m.cube(Mat::Felt, g.x - 2.9, g.y - 2.3, lift + 2.9, g.x + 2.9, g.y + 2.3, lift + 3.1);
            }
        }
        if b.court > 0.3 {
            let mut n = 0;
            for q in court.iter() {
                if n < 9 && rng.chance(b.court) {
                    let c = t.at(*q);
                    m.leaves = leafage(t, c);
                    m.tree(c.x, c.y, lift + 0.2, rng.range(5.0, 9.0), 0, rng);
                    n += 1;
                }
            }
        }
    }
    high
}

/// One plot, as the block's builder laid it out.
#[derive(Clone, Copy)]
struct Plot {
    w: f64,
    /// How deep the house stands back from the street.
    d: f64,
    floors: usize,
    wall: Mat,
    cover: Mat,
    /// How light or dark this house's plaster or brick is burnt.
    tint: i8,
    /// 0 as the book says, 1 an older and lower house, 2 a new building.
    sort: u8,
    /// Whether the left and the right flank of the house stand open to a
    /// street, which is so at the two ends of a run along a block side.
    ends: (bool, bool),
}

/// How many storeys a house on this plot has, within the book and the request.
fn storeys_of(t: &Town, rng: &mut Rng) -> usize {
    let b = t.b;
    max(1.0, min(rng.range(b.storeys.0, b.storeys.1 + 0.99).floor(), t.cap)) as usize
}

/// How far the ground is turned under a point, so that a house stands square
/// on the bent plan.
fn turnage(t: &Town, p: V2) -> f64 {
    let k = &t.wave;
    (k[2] * k[3] * cos(p.x * k[3]) - k[0] * k[1] * cos(p.y * k[1])) / 2.0
}

/// One house on one plot, at the frame already set: the street is at y = 0
/// and the block runs towards positive y. Returns the height reached.
fn house(m: &mut Model, t: &Town, lot: &Plot, near: bool, rng: &mut Rng) -> f64 {
    let b = t.b;
    let w = lot.w;
    let d = lot.d;
    // A new building put in on an old plot is plainer and flat topped; an
    // older one left standing keeps the materials of its own day.
    let wall = if lot.sort == 2 { Mat::Concrete } else { lot.wall };
    let cover = if lot.sort == 2 { Mat::Felt } else { lot.cover };
    let floors = lot.floors;
    // Offices and banks take a tall base; homes only need a door.
    let gh = match t.trade {
        0 => min(b.shop, b.storey + 0.4),
        3 => b.shop + 1.1,
        _ => b.shop,
    };
    let sh = b.storey;
    let want = gh + (floors - 1) as f64 * sh;
    // The cornice may rise no higher than the rules allow.
    let cap = if t.age == 1 && b.cap > 0.0 { b.cap + b.storey } else { b.cap };
    let eave = if cap > 0.0 && lot.sort != 2 { min(want, cap) } else { want };
    let th = 0.45;
    let was = m.sash;
    m.sash = b.sash;
    m.tint = lot.tint;
    m.el(Kind::Wall, "walls");
    m.cube(wall, -w / 2.0, th / 2.0, 0.0, w / 2.0, d, eave);
    // A plinth of stone under the front.
    m.el(Kind::Wall, "plinth");
    m.cube(Mat::Granite, -w / 2.0 - 0.1, -0.38, 0.0, w / 2.0 + 0.1, 0.2, min(0.75, gh * 0.2));
    // How many storeys below are given over to trade.
    let base = if t.trade == 0 { 0 } else { b.base as usize };
    let mut z = 0.0;
    for f in 0..floors {
        let h = if f == 0 { gh } else { sh };
        if z + h > eave + 0.01 {
            break;
        }
        let mut opens: Vec<Open> = Vec::new();
        if f == 0 && t.trade == 0 && w > 3.0 {
            // Homes only: a door, and a window beside it.
            let head = min(h - 0.9, 2.3);
            opens.push(door(min(1.1, w * 0.3), 1.05, head));
            let u = w * 0.68;
            let ww = min(b.win.0, w * 0.4);
            if ww > 0.5 && w > 5.0 {
                opens.push(Open { u, w: ww, sill: 0.95, head: 0.95 + min(b.win.1, h - 1.5), top: Top::Flat, fill: Fill::Window(2, 2) });
            }
        } else if f == 0 && t.trade == 2 && w > 4.5 {
            // A workshop: one wide door for a cart, and a loft light over it.
            let head = min(h - 0.7, 3.4);
            opens.push(Open { u: w * 0.5, w: min(w - 1.4, 3.6), sill: 0.0, head, top: Top::Segment, fill: Fill::Door });
        } else if f < base && w > 5.0 && b.base > 0.0 {
            // A shop: a door at one end and a wide window beside it. A bank
            // takes tall windows the whole way along instead.
            let head = min(h - 0.9, if t.trade == 3 { 4.2 } else { 3.1 });
            opens.push(door(0.95, 1.15, head));
            let (u0, u1) = (1.95, w - 0.55);
            if u1 - u0 > 1.4 {
                opens.push(Open { u: (u0 + u1) / 2.0, w: u1 - u0, sill: if t.trade == 3 { 0.85 } else { 0.42 }, head, top: Top::Flat, fill: Fill::Window(max(2.0, ((u1 - u0) / 1.5).floor()) as u8, if t.trade == 3 { 3 } else { 1 }) });
            }
        } else {
            let n = max(1.0, (w / b.bay).floor()) as usize;
            let ww = min(b.win.0, w / n as f64 - 0.8);
            let wh = min(b.win.1, h - 1.3);
            if ww > 0.4 && wh > 0.7 {
                for i in 0..n {
                    let u = w * (i as f64 + 0.5) / n as f64;
                    let sill = if f == 0 { 0.95 } else { max(0.72, h - wh - 0.75) };
                    let up = if wh > 1.9 { 3 } else { 2 };
                    opens.push(Open { u, w: ww, sill, head: sill + wh, top: Top::Flat, fill: Fill::Window(2, up) });
                }
            }
        }
        m.wall(Kind::Wall, wall, p2(-w / 2.0, 0.0), p2(w / 2.0, 0.0), z, h, th, &opens);
        // A sill course and a lintel band over the openings of this storey.
        // Near the eye they follow each window; further off the same two
        // courses are drawn right across the front, because that is what
        // they read as, and a wall without them is a flat sheet. They are
        // what gives a Paris street its horizontal lines at any distance.
        if f >= base && !opens.is_empty() {
            m.el(Kind::Ornament, "string course");
            if near {
                for o in opens.iter() {
                    let x = o.u - w / 2.0;
                    m.cube(Mat::Limestone, x - o.w / 2.0 - 0.14, -0.4, z + o.sill - 0.09, x + o.w / 2.0 + 0.14, -0.2, z + o.sill);
                    m.cube(Mat::Limestone, x - o.w / 2.0 - 0.16, -0.34, z + o.head, x + o.w / 2.0 + 0.16, -0.2, z + o.head + 0.14);
                }
            } else {
                let (s, hd) = (opens[0].sill, opens[0].head);
                m.cube(Mat::Limestone, -w / 2.0, -0.36, z + s - 0.1, w / 2.0, -0.2, z + s);
                if z + hd + 0.16 < eave {
                    m.cube(Mat::Limestone, -w / 2.0, -0.32, z + hd, w / 2.0, -0.2, z + hd + 0.14);
                }
            }
        }
        z += h;
    }
    // Where a flank stands open to the street it is given the windows of a
    // corner house, rather than the blank party wall that waits for a
    // neighbour that is never going to be built.
    for s in [-1.0, 1.0] {
        if (s < 0.0 && !lot.ends.0) || (s > 0.0 && !lot.ends.1) {
            continue;
        }
        flank(m, t, lot, s, gh, sh, eave, wall);
    }
    // The fascia over the shop, and a sign hung from it.
    if base > 0 && b.base > 0.0 && w > 5.0 && t.trade == 1 {
        m.el(Kind::Ornament, "shop fascia");
        m.cube(Mat::DarkTimber, -w / 2.0, -0.44, gh - 0.85, w / 2.0, -0.2, gh - 0.1);
        if near && rng.chance(0.5) {
            let s = [Mat::Gold, Mat::DarkMetal, Mat::RedPaint, Mat::SignBlue][rng.below(4)];
            // An iron bracket out of the wall, with a thin board hung from
            // it. A shop sign is a board, never a box.
            m.el(Kind::Ornament, "hanging sign");
            m.cube(Mat::DarkMetal, -0.05, -1.02, gh - 0.22, 0.05, -0.2, gh - 0.14);
            m.cube(Mat::DarkMetal, -0.05, -1.02, gh - 0.9, 0.05, -0.96, gh - 0.14);
            m.cube(s, -0.66, -1.0, gh - 0.88, 0.66, -0.96, gh - 0.2);
        }
    }
    // Running balconies, on the same storeys all along the block.
    if b.band > 0.01 && floors > 2 {
        let upper = if floors - 1 < 4 { floors - 1 } else { 4 };
        for f in [1, upper] {
            if rng.chance(b.band) {
                let zb = gh + (f - 1) as f64 * sh;
                if zb + 0.1 < eave {
                    m.el(Kind::Railing, "balcony");
                    m.cube(Mat::Limestone, -w / 2.0, -0.95, zb - 0.16, w / 2.0, -0.2, zb);
                    m.cube(Mat::DarkMetal, -w / 2.0 + 0.08, -0.9, zb, w / 2.0 - 0.08, -0.84, zb + 1.07);
                    m.el(Kind::Wall, "walls");
                }
            }
        }
    }
    // A bay window over the door.
    if rng.chance(b.oriel) && floors > 3 && w > 7.0 {
        m.el(Kind::Window, "bay window");
        let (z0, z1) = (gh, min(eave - 0.2, gh + (floors - 2) as f64 * sh));
        if z1 > z0 + 2.0 {
            let o = rng.range(-w * 0.2, w * 0.2);
            m.cube(wall, o - 1.5, -0.95, z0, o + 1.5, -0.2, z1);
            for k in 0..((z1 - z0) / sh) as usize {
                let zz = z0 + k as f64 * sh;
                m.cube(Mat::Glass, o - 1.15, -0.98, zz + 0.9, o + 1.15, -0.94, min(z1 - 0.3, zz + sh - 0.6));
            }
            m.cube(cover, o - 1.7, -1.1, z1, o + 1.7, -0.2, z1 + 0.3);
        }
    }
    // The cornice, then the roof.
    m.el(Kind::Ornament, "cornice");
    let stone = if wall == Mat::Limestone || wall == Mat::Stone { wall } else { Mat::Limestone };
    m.cube(stone, -w / 2.0 - 0.34, -0.72, eave - 0.62, w / 2.0 + 0.34, -0.1, eave - 0.3);
    m.cube(stone, -w / 2.0 - 0.2, -0.5, eave - 0.3, w / 2.0 + 0.2, -0.1, eave);
    let mut high = if lot.sort == 2 {
        m.el(Kind::Roof, "roof");
        m.cube(cover, -w / 2.0 - 0.1, -0.1, eave, w / 2.0 + 0.1, d + 0.1, eave + 0.22);
        m.el(Kind::Railing, "parapet");
        m.cube(wall, -w / 2.0 - 0.1, -0.2, eave + 0.22, w / 2.0 + 0.1, 0.1, eave + 1.07);
        eave + 1.07
    } else {
        roof(m, t, w, d, eave, wall, cover, near, rng)
    };
    // Above the cornice the envelope steps back as it rises, and over a
    // quarter of the lot a tower may go on without a limit.
    if b.setback > 0.0 && want > eave + 2.0 {
        let mut zz = high;
        let mut inx = 0.0;
        while zz < want - 1.5 && w / 2.0 - inx > 3.0 && d - inx > 5.0 {
            let stage = min(sh * 2.0, want - zz);
            inx += stage * b.setback;
            m.el(Kind::Wall, "setback");
            m.cube(wall, -w / 2.0 + inx, inx, zz, w / 2.0 - inx, d, zz + stage);
            panes(m, -w / 2.0 + inx, w / 2.0 - inx, inx - 0.04, zz, stage, sh, b.bay, b.win);
            zz += stage;
            m.el(Kind::Railing, "parapet");
            m.cube(wall, -w / 2.0 + inx - 0.14, inx - 0.14, zz, w / 2.0 - inx + 0.14, inx + 0.2, zz + 0.9);
            high = zz + 0.9;
        }
        if w > 16.0 && d > 18.0 && rng.chance(0.35) {
            let (tw, td) = (w * 0.5, d * 0.5);
            let tall = rng.range(14.0, 44.0);
            m.el(Kind::Wall, "tower");
            m.cube(wall, -tw / 2.0, d * 0.25, high, tw / 2.0, d * 0.25 + td, high + tall);
            panes(m, -tw / 2.0, tw / 2.0, d * 0.25 - 0.04, high, tall, sh, b.bay, b.win);
            m.el(Kind::Ornament, "crown");
            m.lathe(cover, 0.0, d * 0.25 + td / 2.0, &[(tw * 0.5, high + tall), (tw * 0.3, high + tall + 2.4), (tw * 0.12, high + tall + 4.4), (0.0, high + tall + 7.0)], 10, 0.0, TAU, 0);
            high = high + tall + 7.0;
        }
    }
    m.tint = 0;
    m.sash = was;
    high
}

/// The windows down one flank of a corner house, at the frame of the house
/// itself. `side` is -1 for the left flank and 1 for the right.
fn flank(m: &mut Model, t: &Town, lot: &Plot, side: f64, gh: f64, sh: f64, eave: f64, wall: Mat) {
    let b = t.b;
    let (w, d) = (lot.w, lot.d);
    if d < 5.0 || w < 3.0 {
        return;
    }
    let run = d - 2.2;
    let n = max(1.0, (run / b.bay).floor()) as usize;
    let ww = min(b.win.0, run / n as f64 - 0.8);
    if ww < 0.4 {
        return;
    }
    let face = side * w / 2.0;
    let (xa, xb) = (min(face, face + side * 0.07), max(face, face + side * 0.07));
    let (sa, sb) = (min(face, face + side * 0.17), max(face, face + side * 0.17));
    for pass in 0..2 {
        if pass == 0 {
            m.el(Kind::Window, "flank windows");
        } else {
            m.el(Kind::Ornament, "flank courses");
        }
        let mut z = 0.0;
        let mut f = 0;
        while z + 1.6 < eave {
            let h = if f == 0 { gh } else { sh };
            let wh = min(b.win.1, h - 1.3);
            let sill = z + if f == 0 { 0.95 } else { max(0.72, h - wh - 0.75) };
            if wh > 0.7 && sill + wh + 0.2 < eave {
                for i in 0..n {
                    let y = 1.1 + run * (i as f64 + 0.5) / n as f64;
                    if pass == 0 {
                        m.cube(Mat::Glass, xa, y - ww / 2.0, sill, xb, y + ww / 2.0, sill + wh);
                    } else {
                        m.cube(Mat::Limestone, sa, y - ww / 2.0 - 0.14, sill - 0.1, sb, y + ww / 2.0 + 0.14, sill);
                        m.cube(Mat::Limestone, sa, y - ww / 2.0 - 0.16, sill + wh, sb, y + ww / 2.0 + 0.16, sill + wh + 0.14);
                    }
                }
            }
            z += h;
            f += 1;
        }
    }
    // The cornice carries on round the corner too.
    m.el(Kind::Ornament, "flank cornice");
    let stone = if wall == Mat::Limestone || wall == Mat::Stone { wall } else { Mat::Limestone };
    let (ca, cb) = (min(face, face + side * 0.34), max(face, face + side * 0.34));
    m.cube(stone, ca, -0.1, eave - 0.62, cb, d, eave - 0.3);
}

/// Flat panes of glass in a row along a wall, for parts seen from far off.
fn panes(m: &mut Model, x0: f64, x1: f64, y: f64, z0: f64, h: f64, sh: f64, bay: f64, win: (f64, f64)) {
    m.el(Kind::Window, "windows");
    let n = max(1.0, ((x1 - x0) / bay).floor()) as usize;
    let rows = max(1.0, (h / sh).floor()) as usize;
    let ww = min(win.0, (x1 - x0) / n as f64 - 0.7);
    if ww < 0.3 {
        return;
    }
    for r in 0..rows {
        let z = z0 + r as f64 * sh + 0.9;
        let zt = min(z + win.1, z0 + h - 0.4);
        if zt < z + 0.5 {
            continue;
        }
        for i in 0..n {
            let x = x0 + (x1 - x0) * (i as f64 + 0.5) / n as f64;
            m.quad(Mat::Glass, p3(x - ww / 2.0, y, z), p3(x + ww / 2.0, y, z), p3(x + ww / 2.0, y, zt), p3(x - ww / 2.0, y, zt));
        }
    }
}

/// The roof of one house, in the form its city builds.
fn roof(m: &mut Model, t: &Town, w: f64, d: f64, eave: f64, wall: Mat, cover: Mat, near: bool, rng: &mut Rng) -> f64 {
    let b = t.b;
    let mut high = eave;
    match b.roof {
        MANSARD => {
            let h = min(b.storey * 1.25, 4.1);
            high = mansard(m, cover, wall, w, d, eave, h, b.bay, near);
            let n = (w * b.chimney / 10.0 + 0.4) as usize;
            for k in 0..n {
                m.el(Kind::Wall, "chimney");
                let x = w * (k as f64 + 0.7) / (n as f64 + 0.4) - w / 2.0;
                let hh = high + rng.range(0.8, 1.7);
                m.cube(wall, x - 0.42, d * 0.5 - 0.42, eave - 0.4, x + 0.42, d * 0.5 + 0.42, hh);
                m.cube(Mat::ClayTile, x - 0.3, d * 0.5 - 0.3, hh, x + 0.3, d * 0.5 + 0.3, hh + 0.5);
                high = max(high, hh + 0.5);
            }
        }
        FLAT => {
            m.el(Kind::Roof, "roof");
            m.cube(cover, -w / 2.0, 0.0, eave, w / 2.0, d, eave + 0.1);
            m.el(Kind::Railing, "parapet");
            let c = [p2(-w / 2.0, 0.0), p2(w / 2.0, 0.0), p2(w / 2.0, d), p2(-w / 2.0, d)];
            for i in 0..4 {
                let l = along(c[i], c[(i + 1) % 4]);
                m.block(wall, &l, 0.0, l.l, -0.12, 0.12, eave, eave + 0.95);
            }
            high = eave + 0.95;
            // A stair head and a tank on the terrace.
            if near {
                m.el(Kind::Wall, "stair head");
                m.cube(wall, -1.3, d * 0.5, eave, 1.3, d * 0.5 + 2.4, eave + 2.5);
                high = eave + 2.5;
            }
        }
        FRONT => {
            high = front_gable(m, w, d, eave, wall, cover, b.pitch, near, rng);
        }
        STEPPED => {
            m.el(Kind::Roof, "roof");
            m.cube(cover, -w / 2.0, 0.0, eave, w / 2.0, d, eave + 0.12);
            m.el(Kind::Railing, "parapet");
            let c = [p2(-w / 2.0, 0.0), p2(w / 2.0, 0.0), p2(w / 2.0, d), p2(-w / 2.0, d)];
            for i in 0..4 {
                let l = along(c[i], c[(i + 1) % 4]);
                m.block(wall, &l, 0.0, l.l, -0.14, 0.14, eave, eave + 1.1);
            }
            high = eave + 1.1;
            m.el(Kind::Furniture, "water tower");
            if near && w > 9.0 {
                let (x, y) = (rng.range(-w * 0.2, w * 0.2), d * 0.55);
                for k in 0..4 {
                    let a = k as f64 / 4.0 * TAU + 0.4;
                    m.bar(Mat::DarkTimber, p3(x + 1.5 * cos(a), y + 1.5 * sin(a), eave), p3(x + 1.1 * cos(a), y + 1.1 * sin(a), eave + 3.2), 0.12, 0.12);
                }
                m.drum(Mat::DarkTimber, x, y, 1.9, eave + 3.2, eave + 7.0, 12);
                m.lathe(Mat::DarkTimber, x, y, &[(1.9, eave + 7.0), (0.0, eave + 8.6)], 12, 0.0, TAU, 0);
                high = max(high, eave + 8.6);
            }
        }
        _ if rng.chance(b.front) => {
            high = front_gable(m, w, d, eave, wall, cover, b.pitch, near, rng);
        }
        _ => {
            let over = b.eaves;
            high = m.gable(cover, wall, -w / 2.0, 0.0, w / 2.0, d, eave, b.pitch, over, 0.1);
            // Dormers on the slope that faces the street.
            let n = if near { (w * b.dormer / 10.0 + 0.5) as usize } else { 0 };
            for k in 0..n {
                let x = w * (k as f64 + 0.5) / n as f64 - w / 2.0;
                let y = d * 0.22;
                let zr = eave - over * b.pitch + (y + over) * b.pitch;
                m.el(Kind::Window, "dormer");
                m.cube(wall, x - 0.62, y - 0.9, zr - 0.3, x + 0.62, y + 0.5, zr + 1.25);
                m.cube(Mat::Glass, x - 0.44, y - 0.93, zr - 0.05, x + 0.44, y - 0.88, zr + 0.95);
                m.el(Kind::Roof, "dormer roof");
                m.cube(cover, x - 0.78, y - 1.05, zr + 1.25, x + 0.78, y + 0.5, zr + 1.4);
            }
            // Chimneys on the ridge.
            let n = (w * b.chimney / 10.0 + 0.4) as usize;
            for k in 0..n {
                let x = w * (k as f64 + 0.7) / (n as f64 + 0.4) - w / 2.0;
                m.el(Kind::Wall, "chimney");
                let hh = high + rng.range(0.9, 1.9);
                m.cube(Mat::Brick, x - 0.4, d / 2.0 - 0.42, eave - 0.4, x + 0.4, d / 2.0 + 0.42, hh);
                m.cube(Mat::Stone, x - 0.5, d / 2.0 - 0.52, hh, x + 0.5, d / 2.0 + 0.52, hh + 0.14);
                m.cube(Mat::ClayTile, x - 0.16, d / 2.0 - 0.16, hh + 0.14, x + 0.16, d / 2.0 + 0.16, hh + 0.52);
                high = max(high, hh + 0.52);
            }
        }
    }
    high
}

/// A mansard: a steep lower slope that turns over into a shallow upper one,
/// closed at the top, with dormers in the steep part where the eye can see
/// them. The one in the kit leaves its top open, which a block of flats does
/// not.
fn mansard(m: &mut Model, cover: Mat, wall: Mat, w: f64, d: f64, z: f64, h: f64, bay: f64, near: bool) -> f64 {
    m.el(Kind::Roof, "mansard");
    // The break between the two slopes lies about a third of the way in.
    let inx = min(min(d, w) * 0.3, h * 0.85);
    let half = max(min(w, d) / 2.0 - inx, 0.4);
    let rise = min(half * 0.42, 2.2);
    let ring = |i: f64, zz: f64| vec![
        p3(-w / 2.0 + i, i, zz),
        p3(w / 2.0 - i, i, zz),
        p3(w / 2.0 - i, d - i, zz),
        p3(-w / 2.0 + i, d - i, zz),
        p3(-w / 2.0 + i, i, zz),
    ];
    let g = vec![ring(0.0, z), ring(inx, z + h), ring(inx + half, z + h + rise)];
    m.grid(cover, &g, false, 0);
    // On a short house the upper slope stops before it meets itself, so the
    // flat between is laid as well. On a long one the top ring is the ridge
    // itself and nothing is left open.
    let (a, c) = (-w / 2.0 + inx + half, w / 2.0 - inx - half);
    let (lo, hi) = (min(a, c), max(a, c));
    let (y0, y1) = (inx + half, d - inx - half);
    if hi - lo > 0.15 && y1 - y0 > 0.15 {
        m.cap(cover, &[p2(lo, y0), p2(hi, y0), p2(hi, y1), p2(lo, y1)], z + h + rise, true);
    }
    let top = z + h + rise;
    if !near {
        return top;
    }
    // Dormers in the steep slope that faces the street. They stand proud of
    // the facade below, as a dormer does.
    let mut n = (w / max(bay, 2.4)) as usize;
    if n < 1 {
        n = 1;
    }
    for k in 0..n {
        let x = w * (k as f64 + 0.5) / n as f64 - w / 2.0;
        if size(x) + 0.95 > w / 2.0 - 0.3 {
            continue;
        }
        m.el(Kind::Window, "dormer");
        m.cube(wall, x - 0.72, -0.34, z + 0.3, x + 0.72, inx * 0.8 + 0.2, z + h * 0.94);
        m.cube(Mat::Glass, x - 0.5, -0.4, z + 0.62, x + 0.5, -0.32, z + h * 0.82);
        m.el(Kind::Roof, "dormer roof");
        m.cube(cover, x - 0.9, -0.46, z + h * 0.94, x + 0.9, inx * 0.8 + 0.2, z + h * 0.94 + 0.16);
    }
    top
}

/// A roof whose ridge runs back from the street, so that the gable faces it:
/// a point, a stair of steps, a neck or a bell, as the Dutch and the Hanse
/// towns built them. Returns the top of the gable.
fn front_gable(m: &mut Model, w: f64, d: f64, eave: f64, wall: Mat, cover: Mat, pitch: f64, near: bool, rng: &mut Rng) -> f64 {
    let half = w / 2.0;
    let rise = half * pitch;
    let sort = rng.below(4);
    // The silhouette of the gable wall, as a height over the eaves.
    let up = |x: f64| -> f64 {
        let s = size(x) / half;
        match sort {
            // A stair of steps.
            1 => {
                let k = (s * 5.0).floor();
                rise * (1.0 - k / 5.0) * 0.96
            }
            // A neck: shoulders, then a straight neck with a top piece.
            2 => {
                if s < 0.34 { rise * 1.05 } else if s < 0.52 { rise * 0.34 } else { rise * 0.1 }
            }
            // A bell.
            3 => rise * (1.0 - s * s) * (1.0 - 0.3 * s),
            _ => rise * (1.0 - s),
        }
    };
    m.el(Kind::Roof, "roof");
    // The two slopes, back from the gable.
    m.quad(cover, p3(-half, 0.0, eave), p3(0.0, 0.0, eave + rise), p3(0.0, d, eave + rise), p3(-half, d, eave));
    m.quad(cover, p3(0.0, 0.0, eave + rise), p3(half, 0.0, eave), p3(half, d, eave), p3(0.0, d, eave + rise));
    m.el(Kind::Wall, "gable");
    // The gable wall as a row of slabs that follow the silhouette.
    let steps = if !near { 6 } else if sort == 1 { 10 } else { 16 };
    for i in 0..steps {
        let x0 = -half + w * i as f64 / steps as f64;
        let x1 = -half + w * (i + 1) as f64 / steps as f64;
        let h = max(up((x0 + x1) / 2.0), 0.0);
        if h < 0.02 {
            continue;
        }
        m.cube(wall, x0, -0.3, eave - 0.1, x1, 0.3, eave + h);
        m.el(Kind::Roof, "gable coping");
        m.cube(Mat::Stone, x0 - 0.06, -0.38, eave + h, x1 + 0.06, 0.34, eave + h + 0.12);
        m.el(Kind::Wall, "gable");
    }
    let top = eave + up(0.0) + 0.12;
    // Windows in the gable, and the beam that hoists goods to the loft.
    m.el(Kind::Window, "loft window");
    let mut zz = eave + 0.9;
    while zz + 1.1 < top - 0.6 {
        let wide = min(1.1, w * 0.3);
        m.cube(Mat::Glass, -wide / 2.0, -0.36, zz, wide / 2.0, -0.24, zz + 1.1);
        zz += 2.5;
    }
    m.el(Kind::Beam, "hoisting beam");
    m.cube(Mat::DarkTimber, -0.09, -1.3, top - 0.75, 0.09, -0.3, top - 0.55);
    m.cube(Mat::DarkMetal, -0.05, -1.22, top - 1.15, 0.05, -1.12, top - 0.75);
    top
}

/// A church with a spire, a dome or a tower, on the middle of a square.
fn landmark(m: &mut Model, t: &Town, at: V2, lift: f64, rng: &mut Rng) -> f64 {
    let b = t.b;
    let was = m.lod;
    m.lod = 0;
    m.place(at.x, at.y, lift, rng.range(0.0, TAU));
    let wall = if b.mark == 1 { Mat::Brick } else { Mat::Limestone };
    let cover = if b.mark == 1 { Mat::DarkMetal } else { Mat::Steel };
    let (w, d) = (22.0, 44.0);
    let body = 19.0;
    m.el(Kind::Wall, "church walls");
    m.cube(wall, -w / 2.0, -d / 2.0, 0.0, w / 2.0, d / 2.0, body);
    // Tall windows down both sides.
    m.el(Kind::Window, "church window");
    for s in [-1.0, 1.0] {
        for i in 0..7 {
            let y = -d / 2.0 + d * (i as f64 + 0.5) / 7.0;
            m.cube(Mat::Stained, s * (w / 2.0) - 0.06, y - 1.1, 5.0, s * (w / 2.0) + 0.06, y + 1.1, 13.5);
            m.el(Kind::Column, "buttress");
            let (bx0, bx1) = (min(s * (w / 2.0 + 0.8), s * (w / 2.0) - 0.05 * s), max(s * (w / 2.0 + 0.8), s * (w / 2.0) - 0.05 * s));
            m.cube(wall, bx0, y - 2.3, 0.0, bx1, y - 1.7, body - 1.0);
            m.el(Kind::Window, "church window");
        }
    }
    let mut high = body;
    if b.mark == 2 {
        m.el(Kind::Vault, "dome");
        high = m.dome(cover, 0.0, 0.0, body, w / 2.0 + 1.0, 0.55, 22);
        m.el(Kind::Ornament, "lantern");
        m.drum(Mat::Limestone, 0.0, 0.0, 2.2, high - 0.4, high + 4.2, 14);
        high = m.dome(cover, 0.0, 0.0, high + 4.2, 2.3, 0.5, 14);
    } else {
        m.el(Kind::Roof, "church roof");
        high = m.gable(cover, wall, -w / 2.0, -d / 2.0, w / 2.0, d / 2.0, body, 0.95, 0.5, 0.12);
        // The tower at the west end.
        let tw = 9.0;
        m.el(Kind::Wall, "tower");
        let tower = if b.mark == 3 { 36.0 } else { 44.0 };
        m.cube(wall, -tw / 2.0, -d / 2.0 - tw, 0.0, tw / 2.0, -d / 2.0 + 1.0, tower);
        m.el(Kind::Window, "belfry");
        for s in [-1.0, 1.0] {
            m.cube(Mat::Screen, s * tw / 2.0 - 0.06, -d / 2.0 - tw + 1.6, tower - 8.0, s * tw / 2.0 + 0.06, -d / 2.0 - 1.4, tower - 2.5);
        }
        m.cube(Mat::Screen, -tw / 2.0 + 1.6, -d / 2.0 - tw - 0.06, tower - 8.0, tw / 2.0 - 1.6, -d / 2.0 - tw + 0.06, tower - 2.5);
        if b.mark == 3 {
            m.el(Kind::Ornament, "clock");
            m.cube(Mat::Whitewash, -2.2, -d / 2.0 - tw - 0.1, tower - 15.0, 2.2, -d / 2.0 - tw + 0.02, tower - 10.6);
            m.el(Kind::Roof, "tower roof");
            high = max(high, m.hip(cover, -tw / 2.0, -d / 2.0 - tw, tw / 2.0, -d / 2.0 + 1.0, tower, 0.9, 0.6));
        } else {
            // A baroque crown: a swelling stage, then a tall spire.
            m.el(Kind::Roof, "spire");
            let cx = 0.0;
            let cy = -d / 2.0 - tw / 2.0;
            m.lathe(cover, cx, cy, &[(tw * 0.7, tower), (tw * 0.52, tower + 3.0), (tw * 0.6, tower + 5.2), (tw * 0.34, tower + 7.6), (tw * 0.3, tower + 9.0)], 14, 0.0, TAU, 0);
            m.el(Kind::Ornament, "lantern");
            m.drum(Mat::Whitewash, cx, cy, tw * 0.26, tower + 9.0, tower + 13.0, 12);
            m.el(Kind::Roof, "spire");
            m.lathe(cover, cx, cy, &[(tw * 0.3, tower + 13.0), (tw * 0.2, tower + 15.4), (0.0, tower + 26.0)], 12, 0.0, TAU, 0);
            m.el(Kind::Ornament, "cross");
            m.cube(Mat::Gold, cx - 0.08, cy - 0.08, tower + 26.0, cx + 0.08, cy + 0.08, tower + 29.0);
            m.cube(Mat::Gold, cx - 0.7, cy - 0.07, tower + 27.4, cx + 0.7, cy + 0.07, tower + 27.6);
            high = max(high, tower + 29.0);
        }
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    m.lod = was;
    high
}

/// The water of the city, and its quays.
fn water(m: &mut Model, t: &Town, rng: &mut Rng) {
    let b = t.b;
    if b.water < 1.0 {
        return;
    }
    // The water lies below the street, with a wall between them.
    let face = 0.17;
    let low = -1.45;
    if b.lay == ARCS {
        // Canals between the bands of houses, carried on past the blocks
        // that are drawn in full so that the belt leaves the picture.
        let (mid, span, near) = arcs(t);
        let mut rings: Vec<f64> = Vec::new();
        let mut r = near[0] - span;
        while r > near[0] - t.hx * (REACH - 1.0) && r > span * 0.6 {
            rings.push(r);
            r -= span;
        }
        let mut r = near[near.len() - 1] + span;
        while r < near[near.len() - 1] + t.hx * (REACH - 1.0) {
            rings.push(r);
            r += span;
        }
        let drawn = rings.len();
        for r in near.iter() {
            rings.push(*r);
        }
        for (k, r) in rings.iter().enumerate() {
            // The near canals carry walls, quays, bridges and boats; the
            // far ones are water and bed only, which costs almost nothing.
            let full = k >= drawn;
            let half = if full { angle(t.hx * 1.12, *r) } else { fan(t.hx * REACH, *r) };
            let n = if full { 44 } else { 20 };
            let q = |a: f64, rr: f64, z: f64| p3(mid.x + rr * sin(a), mid.y + rr * cos(a), z);
            let (i0, i1) = (r - b.water / 2.0, r + b.water / 2.0);
            for i in 0..n {
                let a0 = -half + 2.0 * half * i as f64 / n as f64;
                let a1 = -half + 2.0 * half * (i + 1) as f64 / n as f64;
                m.el(Kind::Terrain, "canal");
                m.quad(Mat::Water, q(a0, i0, low), q(a1, i0, low), q(a1, i1, low), q(a0, i1, low));
                m.el(Kind::Terrain, "canal bed");
                m.quad(Mat::Earth, q(a0, i0, DEEP), q(a1, i0, DEEP), q(a1, i1, DEEP), q(a0, i1, DEEP));
                if !full {
                    continue;
                }
                m.el(Kind::Wall, "canal wall");
                for e in [i0, i1] {
                    let (u, v) = (q(a0, e, low), q(a1, e, low));
                    m.quad(Mat::Granite, p3(u.x, u.y, low), p3(v.x, v.y, low), p3(v.x, v.y, face), p3(u.x, u.y, face));
                    m.quad(Mat::Granite, p3(v.x, v.y, low), p3(u.x, u.y, low), p3(u.x, u.y, face), p3(v.x, v.y, face));
                }
                // The quay on both banks.
                m.el(Kind::Road, "quay");
                for e in [i0 - b.quay, i1] {
                    m.quad(Mat::Paving, q(a0, e, face), q(a1, e, face), q(a1, e + b.quay, face), q(a0, e + b.quay, face));
                }
            }
            // Bridges over the canal, and boats moored along it.
            if !full {
                continue;
            }
            let mut a = -half + rng.range(0.04, 0.1);
            while a < half {
                m.el(Kind::Bridge, "bridge");
                let (u, v) = (q(a, i0 - b.quay, face), q(a, i1 + b.quay, face));
                let l = along(p2(u.x, u.y), p2(v.x, v.y));
                m.block(Mat::Brick, &l, 0.0, l.l, -2.7, 2.7, face - 0.45, face + 0.15);
                m.el(Kind::Railing, "bridge parapet");
                for e in [-2.8, 2.8] {
                    m.block(Mat::Brick, &l, 0.0, l.l, e - 0.14, e + 0.14, face - 0.3, face + 1.07);
                }
                if rng.chance(0.7) {
                    m.el(Kind::Furniture, "boat");
                    let c = q(a + rng.range(0.012, 0.03), r + rng.range(-b.water * 0.3, b.water * 0.3), low);
                    let g = along(p2(c.x, c.y), p2(c.x + sin(a), c.y + cos(a)));
                    m.block(Mat::DarkTimber, &g, -5.0, 5.0, -1.3, 1.3, low - 0.35, low + 0.45);
                    m.block(Mat::Whitewash, &g, -3.2, 2.6, -1.1, 1.1, low + 0.45, low + 1.35);
                }
                a += rng.range(0.085, 0.2);
            }
        }
        return;
    }
    // A river or a strait along the low edge of the land, with a quay wall.
    // It runs right across the plan, well past the blocks that are drawn in
    // full, so that it leaves the picture rather than ending in the middle.
    let n = 44;
    let wide = t.hx * REACH;
    let edge = |x: f64| river(t, x);
    m.el(Kind::Terrain, "water");
    for i in 0..n {
        let x0 = -wide + wide * 2.0 * i as f64 / n as f64;
        let x1 = -wide + wide * 2.0 * (i + 1) as f64 / n as f64;
        m.quad(Mat::Water, p3(x0, edge(x0) - b.water, low), p3(x1, edge(x1) - b.water, low), p3(x1, edge(x1), low), p3(x0, edge(x0), low));
    }
    // The bed under it. Without something to look at through the water it
    // shows nothing at all and reads as a slab of road.
    m.el(Kind::Terrain, "river bed");
    for i in 0..n {
        let x0 = -wide + wide * 2.0 * i as f64 / n as f64;
        let x1 = -wide + wide * 2.0 * (i + 1) as f64 / n as f64;
        m.quad(Mat::Earth, p3(x0, edge(x0) - b.water, DEEP), p3(x1, edge(x1) - b.water, DEEP), p3(x1, edge(x1), DEEP), p3(x0, edge(x0), DEEP));
    }
    // The quay wall only where the town stands. Past the town the bank is
    // open ground, which the land lays.
    for i in 0..n {
        let x0 = -wide + wide * 2.0 * i as f64 / n as f64;
        let x1 = -wide + wide * 2.0 * (i + 1) as f64 / n as f64;
        if x1 < -t.hx * 1.12 || x0 > t.hx * 1.12 {
            continue;
        }
        m.el(Kind::Wall, "quay wall");
        m.quad(Mat::Granite, p3(x0, edge(x0), low), p3(x1, edge(x1), low), p3(x1, edge(x1), face), p3(x0, edge(x0), face));
        m.el(Kind::Road, "quay");
        m.quad(Mat::Paving, p3(x0, edge(x0), face), p3(x1, edge(x1), face), p3(x1, edge(x1) + b.quay, face), p3(x0, edge(x0) + b.quay, face));
    }
    // Bollards, moored boats and trees along the quay.
    let mut x = -t.hx;
    while x < t.hx {
        m.el(Kind::Furniture, "bollard");
        let yq = edge(x) + 1.5;
        m.drum(Mat::DarkMetal, x, yq, 0.24, face, face + 0.65, 8);
        if rng.chance(0.34) {
            m.el(Kind::Furniture, "boat");
            let yb = edge(x) - 4.2;
            m.cube(Mat::DarkTimber, x - 1.6, yb - 5.5, low - 0.4, x + 1.6, yb + 5.5, low + 0.5);
            m.cube(Mat::Whitewash, x - 1.3, yb - 2.4, low + 0.5, x + 1.3, yb + 3.4, low + 1.6);
        }
        if rng.chance(0.5) && b.trees > 0.3 {
            let c = river(t, x) + b.quay - 2.0;
            m.leaves = leafage(t, p2(x, c));
            m.tree(x, c, face, rng.range(8.0, 13.0), 0, rng);
        }
        x += rng.range(13.0, 26.0);
    }
}

/// The ground. Where the town stands it is the road surface the blocks sit
/// in; past the last blocks it is open land, with the last row mixed so that
/// the town does not end at a straight rim. Nothing is laid over the water.
fn land(m: &mut Model, t: &Town, rng: &mut Rng) {
    let b = t.b;
    let out = t.hx * REACH;
    // The road surface reaches as far as the far blocks do, and the last
    // row of it is mixed with open land so the edge is not a straight line.
    // The open land lies a hand below the road, where the viewer's own
    // ground is, so that the two greens meet without a seam or a rim.
    let town = t.hx * (REACH - 0.7);
    let q = |a: f64, c: f64, drop: f64| {
        let p = p2(a, c);
        let g = t.at(p);
        p3(g.x, g.y, t.rise(p) - drop)
    };
    if b.lay == ARCS && b.water >= 1.0 {
        // A belt of canals: the ground is laid as the strips between them,
        // which leaves the water uncovered without any ragged edge.
        let (mid, span, near) = arcs(t);
        // The innermost band to lay. The belt is carried inwards as far as
        // the view needs, but never past the middle of its own circles.
        let mut r = near[0];
        while r - span > span * 0.6 && near[0] - r < t.hx * (REACH - 1.0) {
            r -= span;
        }
        let mut edges: Vec<f64> = Vec::new();
        edges.push(1.0);
        edges.push(r - b.water / 2.0);
        while r < near[near.len() - 1] + t.hx * REACH {
            edges.push(r + b.water / 2.0);
            edges.push(r + span - b.water / 2.0);
            r += span;
        }
        let n = 48;
        // Two passes, so that all the road is one element and all the open
        // land another, however many pieces each is cut into.
        for pass in 0..2 {
            if pass == 0 {
                m.el(Kind::Road, "streets");
            } else {
                m.el(Kind::Terrain, "open land");
            }
            for k in 0..edges.len() / 2 {
                let (r0, r1) = (edges[k * 2], edges[k * 2 + 1]);
                if r1 - r0 < 0.5 {
                    continue;
                }
                let rm = (r0 + r1) / 2.0;
                let half = fan(out, rm);
                let far = size(rm - (near[0] + near[near.len() - 1]) / 2.0) > town;
                for i in 0..n {
                    let a0 = -half + 2.0 * half * i as f64 / n as f64;
                    let a1 = -half + 2.0 * half * (i + 1) as f64 / n as f64;
                    let road = !far && size(a0) * rm < town;
                    if road != (pass == 0) {
                        continue;
                    }
                    let drop = if road { 0.0 } else { 0.1 };
                    let w = |a: f64, rr: f64| {
                        let p = p2(mid.x + rr * sin(a), mid.y + rr * cos(a));
                        let g = t.at(p);
                        p3(g.x, g.y, t.rise(p) - drop)
                    };
                    m.quad(if road { Mat::Asphalt } else { Mat::Grass }, w(a0, r0), w(a1, r0), w(a1, r1), w(a0, r1));
                }
            }
        }
        return;
    }
    // Everywhere else the ground is a plain grid, trimmed to the banks of
    // the river where there is one, so that no slab lies over the water.
    let n = 60;
    let step = out * 2.0 / n as f64;
    let hi = |x: f64| river(t, x);
    let lo = |x: f64| river(t, x) - b.water;
    // Which cells are street and which are open land is settled once, so
    // that the two passes below agree with one another.
    let mut road: Vec<bool> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let c = p2(-out + step * (i as f64 + 0.5), -out + step * (j as f64 + 0.5));
            let off = max(size(c.x), size(c.y) / 0.78);
            road.push(off < town - step * 1.6 || (off < town + step * 0.8 && rng.chance(0.45)));
        }
    }
    for pass in 0..2 {
        if pass == 0 {
            m.el(Kind::Road, "streets");
        } else {
            m.el(Kind::Terrain, "open land");
        }
        for i in 0..n {
            for j in 0..n {
                let on = road[i * n + j];
                let (x0, x1) = (-out + step * i as f64, -out + step * (i + 1) as f64);
                let (y0, y1) = (-out + step * j as f64, -out + step * (j + 1) as f64);
                let drop = if on { 0.0 } else { 0.1 };
                let mat = if on { Mat::Asphalt } else { Mat::Grass };
                if b.water < 1.0 {
                    if on == (pass == 0) {
                        m.quad(mat, q(x0, y0, drop), q(x1, y0, drop), q(x1, y1, drop), q(x0, y1, drop));
                    }
                    continue;
                }
                // The piece of this cell on the town's side of the near
                // bank, trimmed to the bank itself so that no ground is
                // laid over the water.
                let (a0, a1) = (max(y0, hi(x0)), max(y0, hi(x1)));
                if on == (pass == 0) && y1 > a0 + 0.1 && y1 > a1 + 0.1 {
                    m.quad(mat, q(x0, a0, drop), q(x1, a1, drop), q(x1, y1, drop), q(x0, y1, drop));
                }
                // And the piece beyond the far bank, which is open country
                // on the other side of the river whatever this cell is.
                let (c0, c1) = (min(y1, lo(x0)), min(y1, lo(x1)));
                if pass == 1 && c0 > y0 + 0.1 && c1 > y0 + 0.1 {
                    m.quad(Mat::Grass, q(x0, y0, 0.1), q(x1, y0, 0.1), q(x1, c1, 0.1), q(x0, c0, 0.1));
                }
            }
        }
    }
}

/// The town does not stop where the blocks that are drawn in full stop. The
/// same book lays plainer blocks past them, roof and wall only, which carry
/// the fabric of the city out to the horizon at almost no cost.
fn afar(m: &mut Model, t: &Town, rng: &mut Rng) {
    let b = t.b;
    let out = t.hx * (REACH - 0.7);
    let was = m.lod;
    m.lod = 1;
    if b.lay == ARCS {
        let (mid, span, near) = arcs(t);
        let mut rings: Vec<f64> = Vec::new();
        let mut r = near[0] - span;
        while r > near[0] - t.hx * (REACH - 1.0) && r > span * 0.6 {
            rings.push(r);
            r -= span;
        }
        let mut r = near[near.len() - 1] + span;
        while r < near[near.len() - 1] + t.hx * (REACH - 1.0) {
            rings.push(r);
            r += span;
        }
        for r in rings.iter() {
            // One block fills the band between one canal and the next, as
            // it does in the quarter that is drawn in full.
            let (i0, i1) = (r + b.water / 2.0 + b.quay, r + span - b.water / 2.0 - b.quay);
            if i1 - i0 < 20.0 {
                continue;
            }
            let rr = (i0 + i1) / 2.0;
            let half = fan(out, rr);
            let step = (b.block.1 + b.lane) / rr;
            let k = (2.0 * half / step) as usize;
            for i in 0..k {
                let a = -half + step * (i as f64 + 0.5);
                let c = p2(mid.x + rr * sin(a), mid.y + rr * cos(a));
                // The fabric thins as it goes out, the way a town's edge
                // does, so that the built ground has no rim of its own.
                let off = max(size(c.x), size(c.y) / 0.78);
                if !rng.chance(limit((out - off) / (out * 0.45), 0.15, 1.0)) {
                    continue;
                }
                far_block(m, t, c, 1.5708 - a, (i1 - i0) / 2.0, b.block.1 / 2.0, rng);
            }
        }
        m.lod = was;
        return;
    }
    let (sx, sy) = (b.block.0 + b.street, b.block.1 + b.street);
    let nx = (out / sx) as i64 + 1;
    let ny = (out / sy) as i64 + 1;
    for i in -nx..nx + 1 {
        for j in -ny..ny + 1 {
            let p = p2(i as f64 * sx, j as f64 * sy);
            // Inside the quarter that is drawn in full, nothing is added.
            if size(p.x) < t.hx + sx && size(p.y) < t.hy + sy {
                continue;
            }
            if size(p.x) > out || size(p.y) > out {
                continue;
            }
            // Nothing is laid in the water, and a block is wider than the
            // point that stands for it, so both its ends are asked too.
            if wet(t, p) || wet(t, p2(p.x, p.y - sy / 2.0)) || wet(t, p2(p.x, p.y + sy / 2.0)) {
                continue;
            }
            // The fabric thins as it goes out, the way a town's edge does,
            // so that the built ground has no rim of its own either.
            let off = max(size(p.x), size(p.y) / 0.78);
            if !rng.chance(limit((out - off) / (out * 0.45), 0.15, 1.0)) {
                continue;
            }
            far_block(m, t, p, 0.0, b.block.0 / 2.0, b.block.1 / 2.0, rng);
        }
    }
    m.lod = was;
}

/// One plain block far from the eye: four ranges of wall under four ranges
/// of roof, with no plots, windows or yard.
fn far_block(m: &mut Model, t: &Town, p: V2, lie: f64, w: f64, d: f64, rng: &mut Rng) {
    let b = t.b;
    let g = t.at(p);
    let lift = t.rise(p);
    let n = max(1.0, min(rng.range(b.storeys.0, b.storeys.1 + 0.99).floor(), t.cap));
    let h = b.shop + (n - 1.0) * b.storey;
    let h = max(3.0, if b.cap > 0.0 { min(h, b.cap) } else { h });
    let deep = min(b.depth.1, min(w, d) * 0.7);
    if deep < 3.0 {
        return;
    }
    let rise = if b.roof == FLAT || b.roof == STEPPED { 0.3 } else { min(deep * 0.45 * b.pitch, 4.6) };
    // The foot is sunk well in, so that a far block never stands proud of
    // the ground, which is laid in cells far wider than a block and so does
    // not follow a slope as closely.
    let foot = -1.6;
    m.tint = rng.range(-26.0, 16.0) as i8;
    let (wa, tp) = (t.wall_of(rng), t.top_of(rng));
    m.place(g.x, g.y, lift, lie);
    // The two ranges across take the corners, and the two along butt into
    // them rather than lying through them, so that no two faces fall on
    // one another.
    let (y0, y1) = (-d + deep / 2.0, d - deep / 2.0);
    m.el(Kind::Wall, "far block");
    for s in [-1.0, 1.0] {
        m.cube(wa, -w, s * d - deep / 2.0, foot, w, s * d + deep / 2.0, h);
        m.cube(wa, s * w - deep / 2.0, y0, foot, s * w + deep / 2.0, y1, h);
    }
    m.el(Kind::Roof, "far roof");
    for s in [-1.0, 1.0] {
        m.cube(tp, -w - 0.3, s * d - deep / 2.0 - 0.3, h, w + 0.3, s * d + deep / 2.0 + 0.3, h + rise);
        m.cube(tp, s * w - deep / 2.0 - 0.3, y0, h, s * w + deep / 2.0 + 0.3, y1, h + rise);
    }
    m.place(0.0, 0.0, 0.0, 0.0);
    m.tint = 0;
}

/// Where the blocks of a city lie, as rings that turn counter-clockwise,
/// and the middle line of every main street, so that the main streets can
/// be planted down the middle where the book asks for it.
fn blocks(t: &Town, rng: &mut Rng) -> (Vec<Vec<V2>>, Vec<(V2, V2, f64)>) {
    let b = t.b;
    let mut out: Vec<Vec<V2>> = Vec::new();
    let mut mains: Vec<(V2, V2, f64)> = Vec::new();
    match b.lay {
        ARCS => {
            // Bands between the canals, cut by lanes that run outward.
            let (mid, span, rings) = arcs(t);
            for r in rings.iter() {
                let (i0, i1) = (r + b.water / 2.0 + b.quay, r + span - b.water / 2.0 - b.quay);
                if i1 - i0 < 20.0 {
                    continue;
                }
                let half = angle(t.hx * 1.05, *r);
                let step = (b.block.1 + b.lane) / r;
                let n = (2.0 * half / step) as usize;
                for i in 0..n {
                    let a0 = -half + step * i as f64;
                    let a1 = a0 + step - b.lane / r;
                    let mut ring: Vec<V2> = Vec::new();
                    let q = |a: f64, rr: f64| p2(mid.x + rr * sin(a), mid.y + rr * cos(a));
                    for j in 0..5 {
                        ring.push(q(lerp(a1, a0, j as f64 / 4.0), i0));
                    }
                    for j in 0..5 {
                        ring.push(q(lerp(a0, a1, j as f64 / 4.0), i1));
                    }
                    if turn(&ring) < 0.0 {
                        ring.reverse();
                    }
                    out.push(ring);
                }
            }
        }
        LANES => {
            // Long thin blocks along the ridge, with alleys across them. The
            // blocks never close their lanes: each corner wanders by less
            // than half the narrowest gap between two blocks.
            let stepx = b.block.0 + b.street;
            let stepy = b.block.1 + b.lane;
            let sway = min(b.street, b.lane) * 0.4;
            let nx = (t.hx * 2.0 / stepx) as i64 + 1;
            let ny = (t.hy * 2.0 / stepy) as i64 + 1;
            for i in -nx..nx + 1 {
                for j in -ny..ny + 1 {
                    let (x, y) = (i as f64 * stepx, j as f64 * stepy);
                    if size(x) > t.hx || size(y) > t.hy {
                        continue;
                    }
                    let w = b.block.0 * rng.range(0.84, 1.0);
                    let d = b.block.1 * rng.range(0.66, 1.0);
                    let mut ring = boxed([x - w / 2.0, y - d / 2.0, x + w / 2.0, y + d / 2.0], 0.0);
                    // Each corner wanders, as a grown town's blocks do.
                    for q in ring.iter_mut() {
                        q.x += rng.range(-sway, sway);
                        q.y += rng.range(-sway, sway);
                    }
                    if turn(&ring) > 0.0 {
                        out.push(ring);
                    }
                }
            }
        }
        _ => {
            let stepx = b.block.0 + b.street;
            let stepy = b.block.1 + b.street;
            let nx = (t.hx * 2.0 / stepx) as i64 + 1;
            let ny = (t.hy * 2.0 / stepy) as i64 + 1;
            // One main street each way, wider than the rest: everything past
            // it is pushed out by the difference.
            let mainx = (rng.range(-0.34, 0.34) * nx as f64) as i64;
            let mainy = (rng.range(-0.34, 0.34) * ny as f64) as i64;
            let grow = b.main - b.street;
            // The middle of each of those two streets, which is where the
            // planted strip of an esplanade goes.
            let cx = mainx as f64 * stepx + b.block.0 / 2.0 + b.main / 2.0;
            let cy = mainy as f64 * stepy + b.block.1 / 2.0 + b.main / 2.0;
            mains.push((p2(cx, -t.hy), p2(cx, t.hy), b.main));
            mains.push((p2(-t.hx, cy), p2(t.hx, cy), b.main));
            for i in -nx..nx + 1 {
                for j in -ny..ny + 1 {
                    let x = i as f64 * stepx + if i > mainx { grow } else { 0.0 };
                    let y = j as f64 * stepy + if j > mainy { grow } else { 0.0 };
                    let (w, d) = (b.block.0, b.block.1);
                    if size(x) > t.hx || size(y) > t.hy {
                        continue;
                    }
                    out.push(boxed([x - w / 2.0, y - d / 2.0, x + w / 2.0, y + d / 2.0], b.chamfer));
                }
            }
            if b.lay == RADIAL {
                // Two avenues that cross at a place, cutting the grid into
                // wedges, as Haussmann cut his.
                let place = p2(rng.range(-0.2, 0.2) * t.hx, rng.range(-0.2, 0.2) * t.hy);
                let mut cut: Vec<Vec<V2>> = Vec::new();
                let arms = [rng.range(0.3, 0.7), rng.range(1.9, 2.4)];
                for ring in out.iter() {
                    let mut pieces = vec![ring.clone()];
                    for a in arms.iter() {
                        let (nx2, ny2) = (sin(*a), -cos(*a));
                        let c = nx2 * place.x + ny2 * place.y;
                        let mut next: Vec<Vec<V2>> = Vec::new();
                        for p in pieces.iter() {
                            for s in [-1.0, 1.0] {
                                let q = clip(p, s * nx2, s * ny2, s * c - b.main / 2.0);
                                if turn(&q) > 700.0 {
                                    next.push(q);
                                }
                            }
                        }
                        pieces = next;
                    }
                    for p in pieces.iter() {
                        cut.push(p.clone());
                    }
                }
                out = cut;
                // An avenue cut through the grid is not planted down the
                // middle, so the esplanades of a grid town do not apply.
                mains.truncate(0);
            }
        }
    }
    (out, mains)
}

/// A city from its book. Returns the height of the tallest building.
pub fn build(m: &mut Model, words: &str, parts: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let lock = GRAMMAR.read(words);
    let pick = GRAMMAR.design(&lock, &|_: &Vec<usize>| 0.0, rng);
    let mut b = match book(CITIES[pick[CITY]].0) {
        Some(x) => *x,
        None => BOOKS[0],
    };
    // Two books asked for by name are merged, the way building types are.
    let mut named: Vec<&'static Book> = Vec::new();
    for word in parts.split(',') {
        if let Some(x) = book(word.trim()) {
            named.push(x);
        }
    }
    if named.len() == 1 {
        b = *named[0];
    } else if named.len() > 1 {
        b = blend(named[0], named[1], 0.5);
        for i in 2..named.len() {
            b = blend(&b, named[i], 1.0 / (i as f64 + 1.0));
        }
        m.fact("Merged books", format!("{} and {}", named[0].name, named[1].name));
    }
    let part = pick[PART];
    let street = pick[EYE] == 1;
    let age = pick[AGE];
    let ground = pick[GROUND];
    let trade = pick[TRADE];
    let grain = pick[GRAIN];
    // A quarter raised by a storey stands a storey higher all along.
    if age == 1 {
        b.storeys = (b.storeys.0 + 1.0, b.storeys.1 + 1.0);
    }
    if age == 2 {
        b.storeys = (max(1.0, b.storeys.0 - 1.0), b.storeys.1);
    }
    // Offices want a deeper plan and leave no garden; homes keep their yard.
    if trade == 3 {
        b.court = b.court * 0.4;
        b.depth = (b.depth.0 + 3.0, b.depth.1 + 4.0);
    }
    let mut walls: Vec<Mat> = Vec::new();
    let mut tops: Vec<Mat> = Vec::new();
    for x in b.wall.iter() {
        walls.push(*x);
    }
    for x in b.top.iter() {
        tops.push(*x);
    }
    if named.len() > 1 {
        for x in named[1].wall.iter() {
            walls.push(*x);
        }
        for x in named[1].top.iter() {
            tops.push(*x);
        }
    }
    let bend = b.bend;
    let mut t = Town {
        b,
        walls,
        tops,
        hx: wide,
        hy: wide * 0.78,
        eye: p2(0.0, 0.0),
        detail: 120.0,
        wave: [rng.range(7.0, 16.0) * bend, TAU / rng.range(260.0, 520.0), rng.range(6.0, 14.0) * bend, TAU / rng.range(260.0, 520.0)],
        cap: floors as f64,
        age,
        ground,
        trade,
        grain,
        lift: 0.0,
    };
    // How far the land climbs, kept gentle so that a street stays walkable.
    t.lift = match ground {
        1 => rng.range(9.0, 18.0),
        2 => rng.range(7.0, 15.0),
        _ => 0.0,
    };
    // Which part of the city the eye is in.
    match part {
        1 => t.eye = p2(rng.range(-0.3, 0.3) * t.hx, -t.hy + b.quay + 14.0),
        3 => t.eye = p2(rng.range(-0.2, 0.2) * t.hx, rng.range(-0.2, 0.2) * t.hy),
        _ => t.eye = p2(rng.range(-0.45, 0.45) * t.hx, rng.range(-0.45, 0.45) * t.hy),
    }
    if b.water < 1.0 && part == 1 {
        t.eye.y = rng.range(-0.4, 0.4) * t.hy;
    }
    t.detail = if street { 155.0 } else { 100.0 };

    let was = (m.lod, m.leaves);
    m.lod = 1;
    m.leaves = 40;
    m.storey = 0;
    land(m, &t, rng);
    water(m, &t, rng);
    afar(m, &t, rng);

    let (rings, mains) = blocks(&t, rng);
    for (a, c, across) in mains.iter() {
        esplanade(m, &t, *a, *c, *across, rng);
    }
    let mut count = 0;
    let mut squares = 0;
    let mut marked = false;
    let mut sited = false;
    let mut high: f64 = 0.0;
    // Which blocks were built on, so that a sight line is only stopped by
    // a block that has houses on it. A square is seen across, not into.
    let mut solid: Vec<bool> = Vec::new();
    for _ in rings.iter() {
        solid.push(false);
    }
    // The block nearest the eye is a square when the part asks for one.
    let mut best = (1.0e18, 0usize);
    for (i, ring) in rings.iter().enumerate() {
        let mut c = p2(0.0, 0.0);
        for q in ring.iter() {
            c.x += q.x / ring.len() as f64;
            c.y += q.y / ring.len() as f64;
        }
        let g = t.at(c);
        let d = dist2(g, t.eye);
        if d < best.0 {
            best = (d, i);
        }
    }
    // The nearest block that houses were built on. The camera stands beside
    // that one, never beside a square or a sliver that nothing was built on.
    let mut shot = (1.0e18, 0usize, false);
    let mut built: Vec<usize> = Vec::new();
    for (i, ring) in rings.iter().enumerate() {
        if turn(ring) < 200.0 {
            continue;
        }
        let mut mid = p2(0.0, 0.0);
        for q in ring.iter() {
            mid.x += q.x / ring.len() as f64;
            mid.y += q.y / ring.len() as f64;
        }
        let off = dist2(t.at(mid), t.eye);
        let lift = lift_of(&t, ring);
        pave(m, &t, ring, lift, rng);
        let wanted = part == 2 && i == best.1;
        if wanted || rng.chance(b.square) {
            square(m, &t, ring, lift, rng);
            squares += 1;
            if !marked && b.mark > 0 {
                let mut c = p2(0.0, 0.0);
                for q in ring.iter() {
                    c.x += q.x / ring.len() as f64;
                    c.y += q.y / ring.len() as f64;
                }
                if turn(ring) > 2600.0 {
                    marked = true;
                    high = max(high, lift + landmark(m, &t, t.at(c), lift, rng));
                }
            }
            continue;
        }
        // Utopia stands a block or two off, so that it is in the picture
        // from the air without filling the street view.
        if b.id == "umea" && !sited && off > 110.0 && off < 260.0 {
            sited = true;
            solid[i] = true;
            high = max(high, lift + utopia(m, &t, ring, lift, rng));
            count += 1;
            continue;
        }
        high = max(high, blockfill(m, &t, ring, lift, rng));
        solid[i] = true;
        built.push(i);
        if off < shot.0 {
            shot = (off, i, true);
        }
        count += 1;
    }
    m.place(0.0, 0.0, 0.0, 0.0);

    // Where the camera stands. A street view looks along a street, with
    // houses on both sides; a view from the air looks down over the roofs.
    let wet = part == 1 && b.water > 0.0;
    // A box round every block, so that the sight line below can pass over
    // most of them without looking at their corners one by one.
    let mut boxes: Vec<[f64; 4]> = Vec::new();
    for ring in rings.iter() {
        let mut r = [1.0e18, 1.0e18, -1.0e18, -1.0e18];
        for q in ring.iter() {
            r[0] = min(r[0], q.x);
            r[1] = min(r[1], q.y);
            r[2] = max(r[2], q.x);
            r[3] = max(r[3], q.y);
        }
        boxes.push(r);
    }
    // How far a sight line from `a` towards `c` runs before it meets a
    // block. This is what tells the camera whether it can see down a
    // street at all, or whether the flank of the next block is in the way.
    let run = |a: V2, c: V2| {
        let l = along(a, c);
        let mut clear = 0.0;
        let mut s = 5.0;
        while s < 230.0 {
            let p = l.flat(s, 0.0);
            let mut hit = false;
            for (k, r) in boxes.iter().enumerate() {
                if !solid[k] || p.x < r[0] || p.y < r[1] || p.x > r[2] || p.y > r[3] {
                    continue;
                }
                if inside(&rings[k], p) {
                    hit = true;
                }
            }
            if hit {
                break;
            }
            clear = s;
            s += 5.0;
        }
        clear
    };
    // A ring city on water is seen from its quay, looking along the canal.
    // The canal's own geometry says where that is, so the camera does not
    // have to go looking for it.
    let onquay = street && b.lay == ARCS && b.water > 1.0;
    if onquay {
        let (mid, _, bands) = arcs(&t);
        let er = dist2(t.eye, mid);
        let mut rr = bands[0];
        for r in bands.iter() {
            if size(r - er) < size(rr - er) {
                rr = *r;
            }
        }
        // On the quay of the near bank, a step back from the canal wall.
        let stand = rr - b.water / 2.0 - b.quay * 0.45;
        let ea = angle(t.eye.x - mid.x, t.eye.y - mid.y);
        let at = |a: f64, r: f64| p2(mid.x + r * sin(a), mid.y + r * cos(a));
        let from = t.at(at(ea, stand));
        // Along the canal, and a little across it, so that the water and
        // the houses on the far bank are both in the picture.
        let look = t.at(at(ea + 0.14, stand + b.water * 0.55));
        m.fact(
            "Camera",
            format!("{},{},{},{},{},{},{}", round1(from.x), round1(from.y), round1(1.65), round1(look.x), round1(look.y), round1(max(7.0, min(high * 0.5, 20.0))), 64),
        );
    }
    if street && shot.2 && !onquay {
        // Every side of every block that houses were built on is a candidate
        // street. The one that wins is the longest, or by the water the one
        // that faces it, among those whose camera point stands in the open:
        // inside no block and inside no yard.
        let mut pick = (-1.0e18, p2(0.0, 0.0), p2(0.0, 0.0), 0.0);
        // Standing in the open is the one rule that cannot be given up. If
        // no side has houses across the way, the best open side is used.
        let mut loose = (-1.0e18, p2(0.0, 0.0), p2(0.0, 0.0), 0.0);
        // A ring city's sides are the short pieces its arcs are drawn with,
        // so the camera asks for a side that runs round the ring, not one
        // that runs across it.
        let ctr = if b.lay == ARCS { arcs(&t).0 } else { p2(0.0, 0.0) };
        let least = if b.lay == ARCS { 6.0 } else { 14.0 };
        for &i in built.iter() {
            let ring = &rings[i];
            for k in 0..ring.len() {
                let (a, c) = (ring[k], ring[(k + 1) % ring.len()]);
                let l = along(a, c);
                if l.l < least {
                    continue;
                }
                let mid = l.flat(l.l * 0.5, 0.0);
                let away = dist2(t.at(mid), t.eye);
                // The outside of a block that turns counter-clockwise is to
                // the right of the way the side runs.
                let gap = if wet { b.quay * 0.5 } else { max(b.street * 0.5, walk_of(&t) + 0.9) };
                let here = l.flat(l.l * 0.3, gap);
                let there = l.flat(l.l * 0.75, gap);
                let mut open = true;
                for other in rings.iter() {
                    if inside(other, here) || inside(other, there) {
                        open = false;
                    }
                }
                if !open {
                    continue;
                }
                // There have to be houses across the way. A point taken a
                // little past the far kerb has to fall inside another block
                // that was built on, which rules out standing at the edge of
                // a square, or at the edge of the town looking at nothing.
                let over = l.flat(l.l * 0.3, gap + max(b.main, b.street) * 0.55 + 2.5);
                let swim = l.flat(l.l * 0.3, gap + b.water + b.quay * 1.6 + 4.0);
                let (mut facing, mut onwater) = (false, false);
                for &j in built.iter() {
                    if j == i {
                        continue;
                    }
                    if inside(&rings[j], over) {
                        facing = true;
                    }
                    if wet && inside(&rings[j], swim) {
                        onwater = true;
                    }
                }
                // The sight line has to be clear. A side may be long and
                // have houses facing it and still be useless, because round
                // the corner the flank of the next block stands square in
                // the view. This is what that costs, measured.
                let clear = run(here, l.flat(l.l * 0.3 + 10.0, gap));
                if clear < max(40.0, b.street * 2.0) {
                    continue;
                }
                // Long straight sides make the best streets, and a long
                // clear view down one is worth more than either. Round a
                // ring city, the sides that follow the ring win.
                let mut score = min(l.l, 46.0) + min(clear, 170.0) * 0.5 - away * 0.06;
                if b.lay == ARCS {
                    let r = max(dist2(mid, ctr), 0.001);
                    let (rx, ry) = ((mid.x - ctr.x) / r, (mid.y - ctr.y) / r);
                    score += (1.0 - size(l.dx * rx + l.dy * ry)) * 50.0;
                }
                if onwater {
                    score += 55.0;
                }
                // The camera looks down the length that is clear, never
                // past its end into whatever closes it.
                let shot = (score, here, l.flat(l.l * 0.3 + max(clear, 60.0), gap), lift_of(&t, ring));
                if score > loose.0 {
                    loose = shot;
                }
                if (facing || onwater) && score > pick.0 {
                    pick = shot;
                }
            }
        }
        let won = if pick.0 > -1.0e17 { pick } else { loose };
        if won.0 > -1.0e17 {
            let from = t.at(won.1);
            let look = t.at(won.2);
            let up = won.3;
            m.fact(
                "Camera",
                format!("{},{},{},{},{},{},{}", round1(from.x), round1(from.y), round1(up + 1.65), round1(look.x), round1(look.y), round1(up + max(7.0, min(high * 0.62, 26.0))), 64),
            );
        }
    } else if !street {
        // By the water the view from the air comes in over the town towards
        // the water, so that the river or the canals are in the picture.
        let a = if wet && b.lay != ARCS { rng.range(-2.3, -0.85) } else { rng.range(0.0, TAU) };
        let back = 300.0;
        let from = p2(t.eye.x - back * cos(a), t.eye.y - back * sin(a));
        m.fact(
            "Camera",
            format!("{},{},{},{},{},{},{}", round1(from.x), round1(from.y), round1(245.0 + t.lift), round1(t.eye.x), round1(t.eye.y), round1(t.lift + max(high * 0.3, 8.0)), 58),
        );
    }
    // What the viewer frames: the quarter round the eye, not the whole land.
    let r = if street { 150.0 } else { min(t.hx, 340.0) };
    m.focus = Some([t.eye.x - r, t.eye.y - r, 0.0, t.eye.x + r, t.eye.y + r, max(high, 30.0)]);
    m.spots.truncate(0);
    m.lod = was.0;
    m.leaves = was.1;
    m.fact("City", b.name.to_string());
    m.fact("Street width", format!("{} m main, {} m ordinary", round1(b.main), round1(b.street)));
    m.fact("Block", format!("{} by {} m", round1(b.block.0), round1(b.block.1)));
    m.fact("Plot front", format!("{} to {} m", round1(b.plot.0), round1(b.plot.1)));
    m.fact("Storeys", format!("{} to {}", b.storeys.0 as i64, min(b.storeys.1, t.cap) as i64));
    m.fact("Blocks of houses", format!("{}", count));
    if squares > 0 {
        m.fact("Squares", format!("{}", squares));
    }
    GRAMMAR.describe(m, &pick);
    high
}

fn round1(x: f64) -> f64 {
    (x * 10.0 + 0.5).floor() / 10.0
}
