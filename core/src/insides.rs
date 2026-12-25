//! A hundred interiors as books of rules.
//!
//! An inside is not a model here. It is a row of wishes: how its plan is
//! laid out, what its walls and its roof do, how much of its floor is raised
//! and how far, how it is lit, whether water stands in it, and which pieces
//! belong in it. `venue` solves a row for a room of any size, and merges two
//! rows where two insides meet.
//!
//! Rows marked with a number were written from fifteen reference pictures of
//! empty, in-between places, read by eye. The rest are design habit. No
//! authority is claimed for any of them; the safety of stairs, headroom and
//! ways through comes from the rule table and is measured.

/// What a surface or a piece is made of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stuff {
    Concrete, White, Dark, Steel, Wood, Stone, Brick, Soil, Hay, Grass,
    Red, Blue, Yellow, Green, Mat, Check, PoolTile, Ornate, Carpet, Paper,
    Sick, Grid, Triangles, Gold, Lamp, Chrome, Rust, Pane, Asphalt, Books,
    LampCool, LampRed, LampPurple, LampWhite, LampGreen, LampAmber, LampCyan,
}
use Stuff::*;

/// How the floor is laid out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lay { Hall, Axis, Court, Cells, Maze, Terrace, Rows, Vaults, Pit }
/// What the walls carry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge { Plain, Windows, Shutters, Doors, Drawers, Lockers, Shelves, Frames, Niches, Rail, Posters, Hills, Glazed }
/// What the roof does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Roof { Tiles, Truss, Beams, Coffers, Bare, Pipes, Lamps, Hung }
/// What may stand in a bay.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    Tower, Balls, Hoops, Springs, Turner, Blocks, Slides, Carousel, Arcade, Train,
    Tables, Vending, Counter, Kiosk, Sofa, Piano, Bed, Trolley, Curtain, Slab,
    Crops, Bales, Silo, Cow, Tree, House, Lamppost, Barn, Pots, Planter,
    Bench, Canopy, Clock, Luggage, Escalator, Barrier, Tub, KidSlide, Ring, Pillar,
    Cubicle, Balloons, Desk, Shelf, Rack, Files, Seats, Pews, Altar, Statue,
    Plinth, HangWall, Rope, Tank, Machine, Barrels, Washers, Basins, Crates, Hole,
    Colossus, Spire, Dome, Gate, GlassBox, Garden, Pump, Falls, Shards, TurnStair,
    Lounge, Island, Kitchen, Hearth, Suite, Wardrobe, Vanity,
}
use Piece::*;

pub struct Inside {
    pub id: &'static str,
    pub name: &'static str,
    pub family: usize,
    pub lay: Lay,
    pub edge: Edge,
    pub roof: Roof,
    /// Floor, wall, ceiling, and what stands out.
    pub stuff: [Stuff; 4],
    /// Light from 0 to 1, and its colour: 0 warm, 1 cool, 2 red, 3 purple, 4 white.
    pub light: (f64, f64),
    pub tint: usize,
    /// Share of the floor that is raised, and metres from level to level.
    pub raised: (f64, f64),
    pub rise: f64,
    /// Depth of the water that stands on the floor.
    pub wet: f64,
    pub kit: &'static [Piece],
    /// The reference picture it was read from, or 0.
    pub seen: usize,
}

/// Families share the spacing of columns, the height they feel right at, and
/// how full they are. Name, bay, height, share of bays with something in them.
pub const FAMILIES: [(&str, (f64, f64), (f64, f64), (f64, f64)); 14] = [
    ("water", (3.8, 5.2), (3.4, 12.0), (0.25, 0.5)),
    ("mall", (4.8, 6.0), (3.4, 10.0), (0.35, 0.6)),
    ("office", (3.0, 4.0), (2.5, 3.6), (0.7, 0.95)),
    ("hotel", (3.4, 4.4), (2.6, 5.0), (0.45, 0.7)),
    ("play", (4.0, 5.0), (3.2, 12.0), (0.65, 0.9)),
    ("station", (4.4, 5.6), (3.6, 14.0), (0.4, 0.65)),
    ("care", (3.4, 4.6), (2.6, 4.0), (0.55, 0.8)),
    ("garden", (4.6, 6.0), (4.5, 14.0), (0.55, 0.85)),
    ("gallery", (4.6, 6.0), (4.0, 9.0), (0.4, 0.6)),
    ("sacred", (4.0, 5.4), (5.0, 16.0), (0.35, 0.6)),
    ("works", (4.4, 6.0), (4.0, 14.0), (0.5, 0.8)),
    ("stacks", (3.4, 4.6), (3.0, 9.0), (0.7, 0.95)),
    ("dream", (5.0, 6.4), (8.0, 34.0), (0.45, 0.75)),
    ("condo", (4.2, 5.4), (3.2, 9.0), (0.5, 0.8)),
];

const fn of(id: &'static str, name: &'static str, family: usize, lay: Lay, edge: Edge, roof: Roof, stuff: [Stuff; 4], light: (f64, f64), tint: usize, raised: (f64, f64), rise: f64, wet: f64, seen: usize, kit: &'static [Piece]) -> Inside {
    Inside { id, name, family, lay, edge, roof, stuff, light, tint, raised, rise, wet, kit, seen }
}
use Edge::*;
use Lay::*;
use Roof::{Bare, Beams, Coffers, Hung, Lamps, Pipes, Tiles, Truss};

pub const INSIDES: &[Inside] = &[
    // Water.
    of("subway-flooded", "Flooded underpass", 0, Axis, Posters, Beams, [PoolTile, White, White, Steel], (0.35, 0.6), 3, (0.0, 0.15), 0.5, 0.3, 3, &[Bench, Barrier]),
    of("vault-lake", "Tiled vaults over a lake", 0, Vaults, Plain, Bare, [PoolTile, White, White, PoolTile], (0.05, 0.2), 1, (0.0, 0.0), 0.5, 0.45, 11, &[Ring]),
    of("pool-hall", "Swimming hall", 0, Pit, Windows, Beams, [White, White, White, Blue], (0.7, 1.0), 4, (0.1, 0.25), 0.5, 0.0, 0, &[Bench, KidSlide, Tub]),
    of("pool-terraces", "Pools on terraces", 0, Terrace, Plain, Bare, [White, White, White, PoolTile], (0.7, 1.0), 4, (0.35, 0.6), 1.0, 0.0, 0, &[Tub, KidSlide, Pillar]),
    of("pool-rings", "Moon gates in shallow water", 0, Hall, Niches, Bare, [White, White, White, White], (0.6, 0.9), 4, (0.1, 0.3), 1.0, 0.32, 0, &[Ring, Pillar, Tub]),
    of("bath-house", "Bath house", 0, Court, Niches, Coffers, [PoolTile, White, White, Gold], (0.3, 0.5), 0, (0.15, 0.3), 0.5, 0.0, 0, &[Tub, Basins, Bench, Statue]),
    of("shower-rooms", "Shower rooms", 0, Cells, Plain, Pipes, [White, White, White, Steel], (0.35, 0.6), 4, (0.0, 0.0), 0.5, 0.1, 0, &[Basins, Bench]),
    of("water-park", "Water park with its lights off", 0, Terrace, Hills, Truss, [PoolTile, Blue, Dark, Yellow], (0.15, 0.35), 1, (0.3, 0.55), 1.5, 0.3, 0, &[Slides, KidSlide, Tower, Tub]),
    of("cistern", "Cistern", 0, Vaults, Plain, Bare, [Stone, Brick, Brick, Stone], (0.05, 0.15), 0, (0.0, 0.0), 0.5, 0.45, 0, &[Statue]),
    // Malls.
    of("mall-street", "Mall street with its shutters down", 1, Axis, Shutters, Tiles, [Check, Concrete, Grid, Dark], (0.2, 0.45), 1, (0.0, 0.12), 0.5, 0.0, 2, &[Bench, Kiosk, Planter]),
    of("mall-escalator", "Mall floor with one escalator", 1, Hall, Shutters, Tiles, [Dark, White, Grid, Steel], (0.1, 0.25), 1, (0.15, 0.3), 3.0, 0.0, 7, &[Escalator, Pillar, Kiosk]),
    of("mall-atrium", "Mall atrium with planters", 1, Court, Shutters, Beams, [Check, White, Dark, Dark], (0.15, 0.35), 3, (0.2, 0.4), 3.0, 0.0, 13, &[Planter, Pots, Escalator, Bench]),
    of("food-court", "Food court", 1, Hall, Shutters, Tiles, [Check, Yellow, Grid, Red], (0.4, 0.7), 4, (0.15, 0.3), 0.5, 0.0, 0, &[Tables, Counter, Vending, Pots]),
    of("cafeteria", "Cafeteria", 1, Rows, Windows, Tiles, [Check, White, Grid, Yellow], (0.45, 0.75), 4, (0.0, 0.2), 0.5, 0.0, 0, &[Tables, Counter, Vending]),
    of("arcade", "Arcade", 1, Rows, Posters, Bare, [Mat, Dark, Dark, Red], (0.1, 0.25), 3, (0.0, 0.2), 0.5, 0.0, 0, &[Arcade, Vending, Bench]),
    of("cinema-foyer", "Cinema foyer", 1, Terrace, Posters, Coffers, [Ornate, Red, Dark, Gold], (0.2, 0.4), 0, (0.2, 0.4), 0.5, 0.0, 0, &[Counter, Rope, Sofa, Pots]),
    of("cinema", "Cinema", 1, Terrace, Plain, Bare, [Ornate, Red, Dark, Red], (0.05, 0.15), 0, (0.5, 0.7), 0.5, 0.0, 0, &[Seats]),
    of("supermarket", "Supermarket", 1, Rows, Shelves, Tiles, [White, White, Grid, Steel], (0.6, 0.9), 4, (0.0, 0.0), 0.5, 0.0, 0, &[Shelf, Kiosk, Counter]),
    of("furniture-store", "Rooms for sale", 1, Cells, Frames, Tiles, [Wood, White, Grid, Blue], (0.5, 0.8), 0, (0.0, 0.2), 0.5, 0.0, 0, &[Bed, Sofa, Tables, Shelf]),
    of("bowling", "Bowling hall", 1, Rows, Posters, Beams, [Wood, Dark, Dark, Red], (0.15, 0.35), 3, (0.1, 0.25), 0.5, 0.0, 0, &[Seats, Counter, Arcade]),
    of("laundrette", "Laundrette", 1, Rows, Windows, Tiles, [Check, White, Grid, Yellow], (0.5, 0.8), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Washers, Bench, Tables]),
    // Offices.
    of("yellow-rooms", "Yellow rooms", 2, Cells, Plain, Tiles, [Carpet, Sick, Grid, Sick], (0.5, 0.8), 0, (0.0, 0.0), 0.5, 0.0, 6, &[Pillar]),
    of("yellow-hall", "Yellow hall with inner windows", 2, Hall, Windows, Tiles, [Sick, Sick, Grid, Dark], (0.5, 0.8), 0, (0.0, 0.1), 0.5, 0.0, 6, &[Pillar]),
    of("office-party", "Office after the party", 2, Rows, Plain, Tiles, [Carpet, Concrete, Grid, Blue], (0.2, 0.4), 3, (0.0, 0.0), 0.5, 0.0, 14, &[Cubicle, Cubicle, Balloons]),
    of("cubicles", "Cubicles without end", 2, Rows, Plain, Tiles, [Carpet, White, Grid, Blue], (0.5, 0.8), 1, (0.0, 0.0), 0.5, 0.0, 14, &[Cubicle]),
    of("carpet-steps", "Carpet that became steps", 2, Terrace, Doors, Tiles, [Carpet, Paper, Grid, Wood], (0.4, 0.7), 0, (0.45, 0.7), 0.5, 0.0, 9, &[Hole, Pillar]),
    of("meeting-rooms", "Meeting rooms", 2, Cells, Windows, Tiles, [Carpet, White, Grid, Wood], (0.4, 0.7), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Tables, Desk, Pots]),
    of("typing-pool", "Typing hall", 2, Rows, Windows, Coffers, [Wood, Paper, White, Wood], (0.3, 0.6), 0, (0.0, 0.15), 0.5, 0.0, 0, &[Desk, Files]),
    of("server-room", "Server room", 2, Rows, Plain, Pipes, [Steel, White, Dark, Blue], (0.15, 0.3), 1, (0.0, 0.1), 0.5, 0.0, 0, &[Rack]),
    of("control-room", "Control room", 2, Terrace, Windows, Beams, [Steel, Dark, Dark, Yellow], (0.15, 0.3), 1, (0.35, 0.55), 0.5, 0.0, 0, &[Desk, Machine, Rack]),
    of("waiting-room", "Waiting room", 2, Hall, Posters, Tiles, [Carpet, Paper, Grid, Green], (0.4, 0.7), 4, (0.0, 0.1), 0.5, 0.0, 0, &[Seats, Pots, Vending, Clock]),
    // Hotels and homes.
    of("hotel-corridor", "Hotel corridor", 3, Axis, Doors, Coffers, [Ornate, Paper, White, Wood], (0.4, 0.6), 0, (0.0, 0.1), 0.5, 0.0, 4, &[Sofa, Pots]),
    of("hotel-lobby", "Hotel lobby", 3, Court, Doors, Coffers, [Ornate, Paper, White, Gold], (0.3, 0.5), 0, (0.2, 0.4), 1.5, 0.0, 4, &[Sofa, Piano, Pots, Counter, Clock]),
    of("ballroom", "Ballroom", 3, Hall, Frames, Coffers, [Wood, Paper, White, Gold], (0.2, 0.45), 0, (0.1, 0.25), 1.0, 0.0, 0, &[Piano, Tables, Seats]),
    of("dormitory", "Dormitory", 3, Rows, Windows, Beams, [Wood, White, White, Steel], (0.2, 0.4), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Bed, Files]),
    of("living-rooms", "The same living room again", 3, Cells, Frames, Bare, [Carpet, Paper, White, Wood], (0.3, 0.6), 0, (0.0, 0.2), 0.5, 0.0, 0, &[Sofa, Tables, Shelf, Pots]),
    of("motel-court", "Motel court under a roof", 3, Court, Doors, Tiles, [Asphalt, White, Grid, Red], (0.25, 0.5), 3, (0.2, 0.35), 3.0, 0.0, 15, &[Vending, Tub, Lamppost]),
    of("inner-court", "Court that only has windows inside", 3, Court, Windows, Tiles, [Grass, White, Grid, Wood], (0.6, 0.9), 4, (0.05, 0.2), 0.5, 0.0, 1, &[Bench, Pots]),
    of("tower-court", "Bottom of a tower court", 3, Court, Windows, Bare, [Asphalt, Concrete, Concrete, Yellow], (0.15, 0.35), 1, (0.05, 0.2), 0.5, 0.0, 12, &[Lamppost, Bench, Barrier]),
    of("stair-lobby", "Lobby of nothing but levels", 3, Terrace, Doors, Bare, [Stone, White, White, Gold], (0.4, 0.7), 0, (0.5, 0.75), 1.5, 0.0, 0, &[Pillar, Pots]),
    // Play.
    of("playground", "Playground hall", 4, Axis, Hills, Truss, [Mat, Dark, Dark, Red], (0.15, 0.35), 2, (0.1, 0.3), 1.5, 0.0, 0, &[Tower, Turner, Springs, Hoops, Balls]),
    of("play-train", "Playground with a train", 4, Axis, Posters, Truss, [Mat, Blue, Dark, Yellow], (0.15, 0.35), 2, (0.1, 0.3), 1.0, 0.0, 0, &[Train, Tower, Canopy, Bench, Springs]),
    of("ball-steps", "Steps down to a sea of balls", 4, Terrace, Hills, Lamps, [Mat, White, Triangles, Yellow], (0.45, 0.7), 0, (0.35, 0.55), 0.5, 0.0, 5, &[Balls, Balls, Blocks, Hoops]),
    of("slide-room", "Green room with three slides", 4, Hall, Hills, Tiles, [Dark, Green, Grid, Yellow], (0.3, 0.5), 1, (0.05, 0.2), 0.5, 0.0, 10, &[Slides, Blocks]),
    of("soft-maze", "Soft maze", 4, Maze, Plain, Hung, [Mat, Yellow, Dark, Red], (0.2, 0.4), 0, (0.0, 0.0), 0.5, 0.0, 0, &[]),
    of("carousel-hall", "Carousel hall", 4, Hall, Posters, Lamps, [Wood, Red, Dark, Gold], (0.2, 0.4), 0, (0.1, 0.25), 0.5, 0.0, 0, &[Carousel, Bench, Kiosk, Springs]),
    of("kindergarten", "Kindergarten at night", 4, Cells, Hills, Tiles, [Mat, White, Grid, Yellow], (0.15, 0.35), 1, (0.0, 0.2), 0.5, 0.0, 0, &[Blocks, Tables, Springs, Shelf]),
    of("trampolines", "Hall of pits", 4, Pit, Hills, Truss, [Mat, Dark, Dark, Blue], (0.2, 0.4), 3, (0.2, 0.4), 1.0, 0.0, 0, &[Balls, Blocks, Hoops]),
    of("party-room", "Birthday that nobody came to", 4, Rows, Posters, Tiles, [Mat, Yellow, Grid, Red], (0.4, 0.7), 4, (0.0, 0.1), 0.5, 0.0, 0, &[Tables, Balloons, Balls]),
    of("gym-hall", "School gym", 4, Hall, Plain, Beams, [Wood, White, White, Red], (0.4, 0.7), 4, (0.1, 0.25), 1.0, 0.0, 0, &[Hoops, Blocks, Bench]),
    // Stations.
    of("platform", "Platform", 5, Axis, Posters, Beams, [Concrete, Check, Steel, Yellow], (0.2, 0.4), 1, (0.3, 0.5), 1.0, 0.0, 0, &[Bench, Clock, Luggage, Barrier]),
    of("station-hall", "Station hall", 5, Court, Windows, Truss, [Stone, Stone, Steel, Gold], (0.2, 0.4), 0, (0.25, 0.45), 3.0, 0.0, 0, &[Clock, Kiosk, Bench, Luggage, Train]),
    of("canopies", "Canopies under a roof", 5, Axis, Posters, Truss, [Mat, Dark, Dark, Yellow], (0.15, 0.3), 2, (0.1, 0.25), 0.5, 0.0, 0, &[Canopy, Bench, Clock]),
    of("departure-gate", "Departure gate", 5, Rows, Windows, Tiles, [Carpet, White, Grid, Blue], (0.4, 0.7), 1, (0.0, 0.15), 0.5, 0.0, 0, &[Seats, Desk, Luggage, Vending]),
    of("baggage-claim", "Baggage claim", 5, Hall, Posters, Tiles, [White, Concrete, Grid, Yellow], (0.3, 0.6), 4, (0.0, 0.1), 0.5, 0.0, 0, &[Carousel, Luggage, Trolley]),
    of("ticket-hall", "Ticket hall", 5, Axis, Shutters, Coffers, [Check, Green, White, Steel], (0.3, 0.5), 0, (0.05, 0.2), 0.5, 0.0, 0, &[Barrier, Kiosk, Clock]),
    of("car-park", "Car park", 5, Terrace, Plain, Beams, [Asphalt, Concrete, Concrete, Yellow], (0.2, 0.4), 1, (0.3, 0.5), 1.5, 0.0, 0, &[Pillar, Barrier]),
    of("tram-depot", "Depot", 5, Rows, Windows, Truss, [Concrete, Brick, Steel, Red], (0.15, 0.35), 1, (0.0, 0.2), 1.0, 0.0, 0, &[Train, Crates, Machine]),
    of("bunker-metro", "Metro that was a shelter", 5, Vaults, Posters, Bare, [Stone, White, White, Red], (0.15, 0.3), 2, (0.0, 0.0), 0.5, 0.0, 0, &[Bench, Clock]),
    // Care and school.
    of("morgue", "Morgue", 6, Hall, Drawers, Pipes, [Check, White, Dark, Rust], (0.1, 0.25), 1, (0.0, 0.0), 0.5, 0.0, 8, &[Slab, Trolley, Basins]),
    of("ward", "Ward", 6, Rows, Windows, Tiles, [Green, White, Grid, Steel], (0.3, 0.6), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Bed, Curtain, Trolley]),
    of("operating", "Operating theatre with rows to watch from", 6, Terrace, Windows, Lamps, [Check, White, White, Steel], (0.3, 0.6), 1, (0.35, 0.55), 0.5, 0.0, 0, &[Slab, Trolley, Basins]),
    of("care-corridors", "Corridors of a hospital", 6, Cells, Doors, Tiles, [Green, White, Grid, Yellow], (0.4, 0.7), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Trolley, Bed, Seats]),
    of("school-corridor", "School corridor", 6, Axis, Lockers, Tiles, [Check, White, Grid, Red], (0.3, 0.6), 1, (0.0, 0.15), 0.5, 0.0, 0, &[Bench, Files]),
    of("classrooms", "Classrooms through classrooms", 6, Cells, Windows, Tiles, [Wood, White, Grid, Green], (0.4, 0.7), 4, (0.0, 0.2), 0.5, 0.0, 0, &[Desk, Shelf]),
    of("lecture-hall", "Lecture hall", 6, Terrace, Plain, Coffers, [Wood, Wood, White, Wood], (0.2, 0.45), 0, (0.5, 0.7), 0.5, 0.0, 0, &[Seats, Desk]),
    of("laboratory", "Laboratory", 6, Rows, Shelves, Pipes, [White, White, White, Yellow], (0.5, 0.8), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Basins, Counter, Tank]),
    // Gardens and streets indoors.
    of("farm-hall", "Farm that needs no sun", 7, Rows, Plain, Beams, [Soil, Wood, Dark, Green], (0.3, 0.6), 3, (0.05, 0.2), 0.5, 0.0, 0, &[Crops, Crops, Crops, Bales, Cow]),
    of("barn-hall", "Barn inside a hall", 7, Hall, Plain, Beams, [Soil, Wood, Dark, Red], (0.2, 0.45), 0, (0.05, 0.25), 1.5, 0.0, 0, &[Barn, Silo, Bales, Cow, Crops]),
    of("suburb", "Suburb under a ceiling", 7, Axis, Plain, Tiles, [Grass, White, Grid, White], (0.6, 0.9), 4, (0.0, 0.15), 0.5, 0.0, 15, &[House, House, Tree, Lamppost]),
    of("night-street", "Street with no sky", 7, Axis, Windows, Bare, [Asphalt, Concrete, Dark, Yellow], (0.1, 0.25), 1, (0.05, 0.2), 0.5, 0.0, 12, &[Lamppost, House, Barrier, Bench]),
    of("greenhouse", "Greenhouse", 7, Rows, Windows, Truss, [Soil, White, White, Green], (0.6, 0.9), 4, (0.1, 0.3), 0.5, 0.0, 0, &[Planter, Crops, Tree, Pots]),
    of("hedge-maze", "Hedge maze under lamps", 7, Maze, Plain, Lamps, [Grass, Green, Dark, Green], (0.2, 0.45), 1, (0.0, 0.0), 0.5, 0.0, 0, &[]),
    of("mini-golf", "Minigolf in the dark", 7, Terrace, Hills, Bare, [Grass, Dark, Dark, Blue], (0.1, 0.3), 3, (0.25, 0.5), 0.5, 0.0, 0, &[Ring, House, Springs, Tree]),
    of("winter-garden", "Winter garden", 7, Court, Niches, Truss, [Stone, White, White, Green], (0.4, 0.7), 4, (0.2, 0.4), 1.5, 0.0, 0, &[Tree, Planter, Bench, Statue]),
    of("zoo-inside", "Animal house without animals", 7, Cells, Windows, Pipes, [Concrete, Green, Dark, Stone], (0.15, 0.35), 1, (0.0, 0.25), 1.0, 0.0, 0, &[Tree, Tub, Crates]),
    // Galleries.
    of("white-gallery", "White gallery", 8, Hall, Frames, Tiles, [Wood, White, White, Gold], (0.6, 0.9), 4, (0.0, 0.15), 0.5, 0.0, 0, &[HangWall, Plinth, Rope, Bench]),
    of("enfilade", "Rooms in a row, doors in one line", 8, Cells, Frames, Coffers, [Wood, Red, White, Gold], (0.3, 0.5), 0, (0.0, 0.0), 0.5, 0.0, 0, &[Bench, Plinth, Statue]),
    of("sculpture-hall", "Sculpture hall", 8, Axis, Niches, Coffers, [Stone, Stone, White, White], (0.3, 0.6), 4, (0.1, 0.3), 1.0, 0.0, 0, &[Statue, Plinth, Pillar]),
    of("ramp-museum", "Museum of levels", 8, Terrace, Frames, Bare, [White, White, White, Red], (0.6, 0.9), 4, (0.5, 0.75), 1.0, 0.0, 0, &[Plinth, HangWall]),
    of("dark-gallery", "Gallery with one light for each thing", 8, Hall, Plain, Pipes, [Dark, Dark, Dark, Gold], (0.05, 0.15), 0, (0.0, 0.2), 0.5, 0.0, 0, &[Plinth, Statue, Rope]),
    of("museum-store", "What the museum never shows", 8, Rows, Shelves, Pipes, [Concrete, Concrete, Dark, Wood], (0.15, 0.35), 1, (0.0, 0.2), 1.0, 0.0, 0, &[Crates, Statue, Rack, HangWall]),
    of("wax-hall", "Figures behind ropes", 8, Cells, Frames, Coffers, [Ornate, Dark, Dark, Red], (0.1, 0.25), 2, (0.0, 0.1), 0.5, 0.0, 0, &[Statue, Rope, Sofa]),
    of("aquarium", "Aquarium", 8, Axis, Windows, Bare, [Carpet, Blue, Dark, Blue], (0.1, 0.25), 1, (0.0, 0.2), 0.5, 0.0, 0, &[Tank, Bench]),
    // Sacred and old.
    of("nave", "Nave", 9, Axis, Windows, Beams, [Stone, Stone, Stone, Gold], (0.1, 0.25), 0, (0.1, 0.25), 0.5, 0.0, 0, &[Pews, Altar, Statue]),
    of("crypt", "Crypt", 9, Vaults, Niches, Bare, [Stone, Stone, Stone, Dark], (0.05, 0.15), 0, (0.0, 0.0), 0.5, 0.0, 0, &[Slab, Statue]),
    of("throne-hall", "Throne hall", 9, Terrace, Niches, Beams, [Stone, Stone, Wood, Red], (0.1, 0.25), 0, (0.2, 0.35), 1.0, 0.0, 0, &[Altar, Statue, Pillar]),
    of("columbarium", "Wall of small doors", 9, Court, Drawers, Coffers, [Stone, White, Stone, Gold], (0.2, 0.4), 4, (0.25, 0.45), 3.0, 0.0, 8, &[Bench, Statue, Pots]),
    of("theatre", "Theatre", 9, Terrace, Frames, Lamps, [Ornate, Red, Dark, Gold], (0.1, 0.25), 0, (0.45, 0.65), 0.5, 0.0, 0, &[Seats, Piano]),
    of("temple-forest", "Forest of columns", 9, Rows, Plain, Bare, [Stone, Stone, Stone, Gold], (0.1, 0.25), 0, (0.0, 0.2), 1.0, 0.0, 0, &[Pillar, Pillar, Pillar, Statue]),
    // Works.
    of("boiler-hall", "Boiler hall", 10, Hall, Plain, Pipes, [Steel, Brick, Steel, Rust], (0.1, 0.3), 0, (0.2, 0.4), 3.0, 0.0, 0, &[Tank, Machine, Barrels]),
    of("turbine-hall", "Turbine hall", 10, Axis, Windows, Truss, [Check, Concrete, Steel, Yellow], (0.2, 0.45), 1, (0.2, 0.4), 3.0, 0.0, 0, &[Machine, Tank]),
    of("warehouse", "Warehouse", 10, Rows, Plain, Truss, [Concrete, Steel, Steel, Yellow], (0.25, 0.5), 1, (0.0, 0.15), 1.0, 0.0, 0, &[Rack, Crates, Barrels]),
    of("cold-store", "Cold store", 10, Cells, Plain, Pipes, [Steel, White, White, Blue], (0.3, 0.5), 1, (0.0, 0.0), 0.5, 0.0, 0, &[Crates, Rack, Slab]),
    of("ghost-factory", "Factory of toys", 10, Rows, Posters, Pipes, [Concrete, Yellow, Dark, Red], (0.1, 0.3), 2, (0.1, 0.3), 1.0, 0.0, 0, &[Machine, Springs, Crates, Blocks]),
    of("water-works", "Water works", 10, Pit, Plain, Beams, [Concrete, PoolTile, Concrete, Steel], (0.2, 0.4), 1, (0.2, 0.4), 1.0, 0.0, 0, &[Tank, Machine]),
    // Stacks.
    of("library", "Library", 11, Rows, Shelves, Coffers, [Wood, Wood, White, Books], (0.2, 0.45), 0, (0.1, 0.3), 1.5, 0.0, 0, &[Shelf, Shelf, Desk, Sofa]),
    of("archive", "Archive", 11, Rows, Drawers, Pipes, [Concrete, Concrete, Dark, Steel], (0.15, 0.35), 1, (0.0, 0.15), 0.5, 0.0, 0, &[Files, Rack, Crates]),
    of("lost-property", "Lost property", 11, Maze, Shelves, Tiles, [Check, Wood, Grid, Wood], (0.2, 0.45), 0, (0.0, 0.0), 0.5, 0.0, 0, &[]),
    of("record-hall", "Hall of locked boxes", 11, Terrace, Lockers, Coffers, [Stone, Steel, White, Gold], (0.2, 0.4), 1, (0.35, 0.55), 1.0, 0.0, 0, &[Files, Desk, Rope]),
    // Places that were dreamt first. Read from pictures that were kept for years.
    of("cloud-colonnade", "Colonnade above the clouds", 12, Axis, Plain, Bare, [Stone, White, White, Gold], (0.7, 1.0), 0, (0.2, 0.4), 1.0, 0.0, 0, &[Colossus, Colossus, Statue]),
    of("white-citadel", "White town on a hill", 12, Terrace, Windows, Bare, [White, White, White, Grass], (0.7, 1.0), 4, (0.5, 0.8), 1.5, 0.0, 0, &[Spire, Spire, Dome, Garden, Falls]),
    of("cathedral-canyon", "Canyon of cathedrals", 12, Court, Windows, Bare, [Stone, Gold, Dark, Gold], (0.2, 0.4), 0, (0.4, 0.7), 3.0, 0.0, 0, &[Spire, Spire, Statue, Gate]),
    of("carved-gate", "Gate cut in a mountain", 12, Hall, Niches, Bare, [Stone, Stone, Stone, Gold], (0.15, 0.35), 0, (0.3, 0.5), 1.0, 0.0, 0, &[Gate, Statue, Falls, Colossus]),
    of("hanging-gardens", "Hanging gardens", 12, Terrace, Niches, Bare, [White, Stone, White, Grass], (0.7, 1.0), 0, (0.4, 0.7), 1.5, 0.0, 0, &[Garden, Garden, Tree, Colossus, Falls]),
    of("pool-palace", "Palace round a turquoise pool", 12, Pit, Niches, Coffers, [Stone, White, White, Gold], (0.7, 1.0), 4, (0.2, 0.4), 1.0, 0.0, 0, &[Colossus, Dome, Garden, Tub]),
    of("moss-stair", "Stair to a door in the moss", 12, Terrace, Plain, Bare, [Stone, Stone, Stone, Green], (0.1, 0.25), 0, (0.4, 0.7), 1.0, 0.0, 0, &[Gate, Garden, Lamppost]),
    of("column-plain", "Meadow under a roof too high to see", 12, Rows, Plain, Beams, [Grass, White, White, White], (0.7, 1.0), 4, (0.0, 0.0), 0.5, 0.0, 0, &[Colossus, Colossus, Tree]),
    of("glass-boxes", "Lit rooms hanging in fog", 12, Hall, Plain, Bare, [Concrete, Concrete, Dark, Lamp], (0.1, 0.25), 0, (0.2, 0.5), 3.0, 0.0, 0, &[GlassBox, GlassBox, GlassBox]),
    of("portal", "A lit door with nothing round it", 12, Axis, Plain, Bare, [Soil, Dark, Dark, Lamp], (0.05, 0.15), 0, (0.2, 0.4), 1.0, 0.0, 0, &[Gate, Shards]),
    of("broken-steps", "Steps that broke off in the air", 12, Terrace, Plain, Bare, [White, Stone, White, Blue], (0.4, 0.7), 1, (0.5, 0.8), 1.5, 0.0, 0, &[Shards, Shards, Gate]),
    of("ice-town", "Town on a wall of ice", 12, Terrace, Windows, Bare, [White, Blue, Dark, Lamp], (0.1, 0.25), 1, (0.5, 0.8), 1.5, 0.0, 0, &[House, Spire, Falls, Lamppost]),
    of("snow-ring", "Ring street round a red tower", 12, Court, Windows, Bare, [White, Brick, Dark, Red], (0.15, 0.35), 2, (0.3, 0.6), 3.0, 0.0, 0, &[Spire, Lamppost, House, Tree]),
    of("titan-hall", "Hall held up by somebody", 12, Axis, Windows, Beams, [Concrete, Stone, Concrete, Stone], (0.2, 0.4), 0, (0.2, 0.4), 3.0, 0.0, 0, &[Statue, Colossus, Statue]),
    of("wall-of-homes", "Slope with a thousand houses", 12, Terrace, Windows, Bare, [Grass, White, White, Red], (0.6, 0.9), 0, (0.6, 0.85), 1.5, 0.0, 0, &[House, House, Tree, House, Spire]),
    // And the ones that somebody photographed.
    of("metro-vault", "Metro vault with lines of light", 5, Axis, Plain, Lamps, [Stone, White, White, Lamp], (0.6, 0.9), 4, (0.0, 0.1), 0.5, 0.0, 0, &[Bench, Clock]),
    of("under-the-road", "Under the road at night", 5, Rows, Plain, Beams, [Concrete, Concrete, Concrete, Steel], (0.05, 0.2), 1, (0.1, 0.3), 1.0, 0.0, 0, &[Pillar, Barrier, Pillar]),
    of("filling-station", "Filling station with nobody at it", 5, Hall, Plain, Bare, [Asphalt, Dark, Dark, Red], (0.05, 0.15), 1, (0.0, 0.1), 0.5, 0.0, 0, &[Pump, Pump, Vending, Lamppost]),
    of("green-stairwell", "Green stairwell", 6, Terrace, Plain, Pipes, [Stone, Sick, Sick, Dark], (0.15, 0.35), 1, (0.4, 0.7), 1.0, 0.0, 0, &[TurnStair, Pillar]),
    of("open-stairwell", "Stairwell you can see to the bottom of", 3, Court, Doors, Bare, [Stone, Paper, White, Dark], (0.2, 0.4), 0, (0.4, 0.6), 3.0, 0.0, 0, &[TurnStair, TurnStair, Pots]),
    of("ribbon-lobby", "Lobby with ribbons of light", 1, Hall, Rail, Lamps, [Red, White, Dark, White], (0.3, 0.5), 2, (0.15, 0.35), 3.0, 0.0, 0, &[Pillar, Escalator, Counter]),
    of("hotel-pool", "Hotel pool after closing", 0, Pit, Doors, Tiles, [PoolTile, Paper, Grid, Yellow], (0.25, 0.45), 0, (0.0, 0.2), 0.5, 0.0, 0, &[KidSlide, Pillar, Bench]),
    of("endless-frames", "Frame after frame after frame", 1, Axis, Plain, Beams, [Check, White, White, Brick], (0.4, 0.7), 4, (0.0, 0.0), 0.5, 0.0, 0, &[Pillar, Barrier]),
    of("old-landing", "Landing with the door left open", 3, Cells, Doors, Bare, [Brick, Paper, Wood, Dark], (0.1, 0.25), 0, (0.0, 0.2), 0.5, 0.0, 0, &[TurnStair, Shelf, Pots]),
    // Homes for people who had money, with nobody in them.
    of("penthouse", "Living room at the top", 13, Terrace, Glazed, Beams, [Wood, White, White, Dark], (0.5, 0.8), 0, (0.2, 0.45), 1.0, 0.0, 0, &[Lounge, Hearth, Lounge, Piano, Pots]),
    of("condo-kitchen", "Kitchen nobody cooked in", 13, Rows, Glazed, Lamps, [Stone, White, White, Wood], (0.6, 0.85), 0, (0.0, 0.1), 0.5, 0.0, 0, &[Island, Kitchen, Tables]),
    of("sky-suite", "Bedroom with a view of nothing", 13, Terrace, Glazed, Coffers, [Carpet, Wood, White, Dark], (0.3, 0.55), 0, (0.2, 0.4), 0.5, 0.0, 0, &[Suite, Wardrobe, Lounge]),
    of("marble-bath", "Bath of one piece of stone", 13, Hall, Niches, Lamps, [Stone, Stone, White, Gold], (0.55, 0.8), 4, (0.15, 0.35), 0.5, 0.0, 0, &[Tub, Vanity, Tub, Planter]),
    of("wardrobe-hall", "Dressing room without an end", 13, Rows, Plain, Tiles, [Carpet, Wood, White, Gold], (0.45, 0.7), 0, (0.0, 0.1), 0.5, 0.0, 0, &[Wardrobe, Wardrobe, Sofa]),
    of("infinity-pool", "Private pool under glass", 13, Pit, Glazed, Beams, [PoolTile, Stone, Wood, Dark], (0.6, 0.9), 1, (0.0, 0.2), 0.5, 0.0, 0, &[Lounge, Planter, Pots]),
    of("sky-lobby", "Lobby of a tower", 13, Court, Glazed, Lamps, [Stone, Stone, White, Gold], (0.55, 0.85), 0, (0.2, 0.45), 1.5, 0.0, 0, &[Lounge, Garden, Counter, Hearth]),
    of("villa-stair", "Villa built round its stair", 13, Terrace, Glazed, Bare, [Wood, White, White, Wood], (0.55, 0.85), 0, (0.35, 0.65), 1.5, 0.0, 0, &[TurnStair, Lounge, Hearth, Garden]),
];

/// The inside with this name, or the first.
pub fn inside(id: &str) -> &'static Inside {
    INSIDES.iter().find(|i| i.id == id).unwrap_or(&INSIDES[0])
}

/// The section that a place cannot do without, by its number in `sections`.
pub fn section(id: &str) -> Option<usize> {
    Some(match id {
        "cloud-colonnade" => 42, "white-citadel" => 41, "cathedral-canyon" => 43, "wall-of-homes" => 0, "ice-town" => 0, "snow-ring" => 4,
        "glass-boxes" => 40, "hanging-gardens" => 26, "moss-stair" => 2, "open-stairwell" => 10, "broken-steps" => 44, "titan-hall" => 16,
        _ => return None,
    })
}
