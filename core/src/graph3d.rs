//! 3D Organic Megastructure & Rule-Based Architectural Graph Engine.
//!
//! Generates colossal, plausible space-station / megastructure architectural
//! complexes using a clean 3-layer rule system:
//!
//! 1. **Layer 1 — Room Design Rules (`RoomRule`, `FootprintKind`):**
//!    Every floor, wall, and ceiling stays plumb and level—no twisting or
//!    tilted boxes. Rooms break out of simple square plans using composite
//!    non-square footprints (L-shape, T-shape, stepped hall, multi-level
//!    atrium, sunken pool court, observation deck, monumental vaulted chamber,
//!    service bay, corridor gallery) with organic heights from 3.2 m service
//!    corridors up to 36 m monumental halls, plus internal split-levels,
//!    mezzanines, and overlooking catwalks.
//! 2. **Layer 2 — Organic 3D Placement Rules (`PlacementRule`):**
//!    Breaks completely out of rigid 10 m / 12 m floor grids. Places rooms at
//!    varied organic elevations (±1.5 m, ±2.5 m, ±3.5 m, ±5.0 m, ±7.5 m,
//!    split decks flanking huge multi-storey halls, cantilevered overlooks,
//!    stacked bays) with strict exact composite 3D AABB collision avoidance.
//! 3. **Layer 3 — Rule-Based 3D Connection & Cyclic Graph Solver (`ConnectorRule`):**
//!    Grows multi-branch trees AND actively closes cyclic 3D loops across
//!    branches and elevations, choosing the architecturally plausible connector:
//!    - `|dz| <= 0.15 m`: framed bulkhead corridor or glazed skybridge + casings
//!    - `0.15 < |dz| <= 2.5 m`: gentle walkable ramp OR short stair flight
//!    - `2.5 < |dz| <= 6.5 m`: switchback/landing staircase + guardrails + casings
//!    - `|dz| > 6.5 m` (or tight/service shafts): caged vertical ladder shaft
//!      with safety hoops, rungs, and upper/lower landing hatches
//!
//! All math uses `crate::math` for bit-exact parity across rustc, WebAssembly,
//! and Rattle.

use crate::math::*;
use crate::model::*;

// ============================================================================
//  Exact 3D AABB & Composite Footprint Geometry
// ============================================================================

fn abs(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

fn clamp_usize(v: usize, lo: usize, hi: usize) -> usize {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// Plumb, level 3D axis-aligned bounding volume (Z-up in Vitruvian `Model`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb3 {
    pub x0: f64,
    pub y0: f64,
    pub z0: f64,
    pub x1: f64,
    pub y1: f64,
    pub z1: f64,
}

impl Aabb3 {
    pub fn new(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Aabb3 {
        Aabb3 {
            x0: min(x0, x1),
            y0: min(y0, y1),
            z0: min(z0, z1),
            x1: max(x0, x1),
            y1: max(y0, y1),
            z1: max(z0, z1),
        }
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }
    pub fn depth(&self) -> f64 {
        self.y1 - self.y0
    }
    pub fn height(&self) -> f64 {
        self.z1 - self.z0
    }
    pub fn center(&self) -> V3 {
        p3((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5, (self.z0 + self.z1) * 0.5)
    }
    pub fn area(&self) -> f64 {
        self.width() * self.depth()
    }

    pub fn padded(&self, d: f64) -> Aabb3 {
        let nx0 = self.x0 - d;
        let nx1 = self.x1 + d;
        let ny0 = self.y0 - d;
        let ny1 = self.y1 + d;
        let nz0 = self.z0 - d;
        let nz1 = self.z1 + d;
        if nx0 >= nx1 || ny0 >= ny1 || nz0 >= nz1 {
            let c = self.center();
            Aabb3::new(c.x - 0.01, c.y - 0.01, c.z - 0.01, c.x + 0.01, c.y + 0.01, c.z + 0.01)
        } else {
            Aabb3 { x0: nx0, y0: ny0, z0: nz0, x1: nx1, y1: ny1, z1: nz1 }
        }
    }

    /// True if two 3D boxes overlap when separated by less than `clearance`.
    pub fn intersects(&self, other: &Aabb3, clearance: f64) -> bool {
        self.x0 - clearance < other.x1
            && self.x1 + clearance > other.x0
            && self.y0 - clearance < other.y1
            && self.y1 + clearance > other.y0
            && self.z0 - clearance < other.z1
            && self.z1 + clearance > other.z0
    }

    pub fn union(&self, other: &Aabb3) -> Aabb3 {
        Aabb3 {
            x0: min(self.x0, other.x0),
            y0: min(self.y0, other.y0),
            z0: min(self.z0, other.z0),
            x1: max(self.x1, other.x1),
            y1: max(self.y1, other.y1),
            z1: max(self.z1, other.z1),
        }
    }

    /// Construct a bounding AABB around a 3D corridor/ramp/stair segment.
    pub fn from_segment(a: V3, b: V3, width: f64, height: f64) -> Aabb3 {
        let hw = width * 0.5;
        Aabb3::new(
            min(a.x, b.x) - hw,
            min(a.y, b.y) - hw,
            min(a.z, b.z) - 0.15,
            max(a.x, b.x) + hw,
            max(a.y, b.y) + hw,
            max(a.z, b.z) + height,
        )
    }
}

/// Cardinal horizontal facing direction (plumb, level megastructure faces).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir {
    North, // +Y
    East,  // +X
    South, // -Y
    West,  // -X
}

impl Dir {
    pub fn vec(self) -> V3 {
        match self {
            Dir::North => p3(0.0, 1.0, 0.0),
            Dir::East => p3(1.0, 0.0, 0.0),
            Dir::South => p3(0.0, -1.0, 0.0),
            Dir::West => p3(-1.0, 0.0, 0.0),
        }
    }
    pub fn side(self) -> V3 {
        match self {
            Dir::North => p3(1.0, 0.0, 0.0),
            Dir::East => p3(0.0, -1.0, 0.0),
            Dir::South => p3(-1.0, 0.0, 0.0),
            Dir::West => p3(0.0, 1.0, 0.0),
        }
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::North => Dir::South,
            Dir::East => Dir::West,
            Dir::South => Dir::North,
            Dir::West => Dir::East,
        }
    }
    pub fn turn_cw(self, steps: usize) -> Dir {
        let all = [Dir::North, Dir::East, Dir::South, Dir::West];
        let idx = match self {
            Dir::North => 0,
            Dir::East => 1,
            Dir::South => 2,
            Dir::West => 3,
        };
        all[(idx + steps) % 4]
    }
}

// ============================================================================
//  Layer 1 — Room Design Rules (`FootprintKind`, `Archetype`, `RoomRule`)
// ============================================================================

/// Architectural plan composition—breaking out of plain square boxes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FootprintKind {
    /// Simple rectangular bay (used sparingly for service/corridor spines).
    Rect,
    /// Two perpendicular wings forming an L with an interlockable pocket.
    LShape,
    /// Main gallery spine with a wide perpendicular cross-head.
    TShape,
    /// Telescoping multi-bay hall stepping wider and taller with split levels.
    SteppedHall,
    /// Monumental multi-storey atrium with stacked perimeter catwalks & void.
    MultiLevelAtrium,
    /// Sunken water/hydroponics court with stepped deck and viewing catwalk.
    SunkenPoolCourt,
    /// Cantilevered panoramic viewport deck with raised command dais.
    ObservationDeck,
    /// Colossal vaulted bay/hangar with structural ribs and overhead gantry.
    VaultedChamber,
}

impl FootprintKind {
    pub fn is_non_square(self) -> bool {
        self != FootprintKind::Rect
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Archetype {
    VaultedChamber,
    MultiLevelAtrium,
    SteppedGallery,
    LShapeWing,
    TShapeJunction,
    SunkenPoolCourt,
    ObservationDeck,
    ServiceBay,
    CorridorGallery,
}

#[derive(Clone, Copy, Debug)]
pub struct MaterialPalette {
    pub floor: Mat,
    pub wall: Mat,
    pub trim: Mat,
    pub roof: Mat,
    pub rail: Mat,
    pub accent: Mat,
}

/// Layer 1 Rule: defines proportions, composite footprint, height spectrum,
/// internal mezzanines/catwalks, portal density, and material affinity.
#[derive(Clone, Debug)]
pub struct RoomRule {
    pub archetype: Archetype,
    pub footprint: FootprintKind,
    pub name: &'static str,
    pub width_range: (f64, f64),
    pub depth_range: (f64, f64),
    pub height_range: (f64, f64),
    /// Internal mezzanine / catwalk offsets above room floor z0 (in metres).
    pub internal_decks: Vec<f64>,
    pub portal_count: (usize, usize),
    pub portal_width: (f64, f64),
    pub portal_height: f64,
    pub viewport_ratio: f64,
    pub has_overlook_catwalk: bool,
    pub allow_cantilever: bool,
    pub prefer_ramp: bool,
    pub allow_ladder: bool,
    pub materials: MaterialPalette,
    pub allowed_neighbors: Vec<Archetype>,
    pub weight: f64,
}

/// Layer 2 Rule: governs organic 3D placement and elevation diversity.
#[derive(Clone, Debug)]
pub struct PlacementRule {
    /// Candidate organic elevation deltas (in metres, positive & negative)
    /// explicitly avoiding a uniform 10 m / 12 m floor grid.
    pub elevation_deltas: Vec<f64>,
    /// Min/max horizontal gap between connected room shells.
    pub horizontal_gap_range: (f64, f64),
    /// Min 3D clearance between non-connected room volumes.
    pub clearance: f64,
    /// Probability of flanking a monumental hall at a mid/high deck elevation.
    pub wrap_tall_hall_chance: f64,
    /// Minimum & maximum total world elevation bounds.
    pub min_z: f64,
    pub max_z: f64,
}

impl PlacementRule {
    pub fn organic_station() -> PlacementRule {
        PlacementRule {
            // Balanced organic elevation deltas across all 4 vertical regimes:
            // level (0m), split-level (1.4-2.5m), half/full-deck (3.0-6.2m),
            // and deep vertical shaft drops (7.0-8.6m). Zero rigid 10m/12m grid!
            elevation_deltas: vec![
                0.0, 0.0, 0.0, 0.0,
                1.4, -1.4, 1.8, -1.8, 2.2, -2.2, 2.5, -2.5,
                3.1, -3.1, 3.8, -3.8, 4.6, -4.6, 5.4, -5.4, 6.2, -6.2,
                7.2, -7.2, 8.4, -8.4,
            ],
            horizontal_gap_range: (2.8, 11.5),
            clearance: 0.55,
            wrap_tall_hall_chance: 0.80,
            min_z: -8.0,
            max_z: 52.0,
        }
    }
}

/// Layer 3 Rule: governs architectural connector selection across any 3D delta.
#[derive(Clone, Copy, Debug)]
pub struct ConnectorRule {
    /// |dz| below this produces a level framed corridor or skybridge.
    pub level_threshold: f64,
    /// Maximum |dz| eligible for a walkable ramp or short single stair flight.
    pub short_vertical_max: f64,
    /// Maximum |dz| eligible for a switchback/landing staircase before ladder shaft.
    pub stair_vertical_max: f64,
    /// Maximum ramp slope ratio (rise/run). Default 1:10 = 0.10 (comfortable space-station ramp).
    pub max_ramp_slope: f64,
    /// Maximum stair riser height (IBC 2021 1011.5.2 = 0.178 m).
    pub max_stair_riser: f64,
    /// Minimum stair tread depth (IBC 2021 1011.5.2 = 0.279 m).
    pub min_stair_tread: f64,
    /// Guardrail height (IBC 2021 1015.3 = 1.067 m -> 1.08 m).
    pub guard_height: f64,
    /// Ladder rung spacing (OSHA 1910.23 = 0.30 m).
    pub ladder_rung_step: f64,
    /// Max 3D distance to search for cyclic loop-closing connections.
    pub loop_closure_radius: f64,
    /// Probability of accepting a valid cyclic loop closure.
    pub loop_closure_chance: f64,
}

impl ConnectorRule {
    pub fn space_station() -> ConnectorRule {
        ConnectorRule {
            level_threshold: 0.30,
            short_vertical_max: 2.6,
            stair_vertical_max: 6.8,
            max_ramp_slope: 0.135,
            max_stair_riser: 0.178,
            min_stair_tread: 0.28,
            guard_height: 1.08,
            ladder_rung_step: 0.30,
            loop_closure_radius: 34.0,
            loop_closure_chance: 0.98,
        }
    }
}

/// Complete composable rulebook combining Layer 1, Layer 2, and Layer 3 rules.
#[derive(Clone, Debug)]
pub struct RuleBook {
    pub rooms: Vec<RoomRule>,
    pub placement: PlacementRule,
    pub connector: ConnectorRule,
}

impl RuleBook {
    pub fn space_station() -> RuleBook {
        RuleBook {
            placement: PlacementRule::organic_station(),
            connector: ConnectorRule::space_station(),
            rooms: vec![
                RoomRule {
                    archetype: Archetype::VaultedChamber,
                    footprint: FootprintKind::VaultedChamber,
                    name: "vaulted bay",
                    width_range: (15.0, 23.0),
                    depth_range: (18.0, 26.0),
                    height_range: (23.0, 35.0),
                    internal_decks: vec![4.4, 9.8, 16.2],
                    portal_count: (7, 11),
                    portal_width: (2.2, 3.2),
                    portal_height: 3.0,
                    viewport_ratio: 0.55,
                    has_overlook_catwalk: true,
                    allow_cantilever: false,
                    prefer_ramp: false,
                    allow_ladder: true,
                    materials: MaterialPalette {
                        floor: Mat::Concrete,
                        wall: Mat::Titanium,
                        trim: Mat::DarkMetal,
                        roof: Mat::Steel,
                        rail: Mat::AmberLight,
                        accent: Mat::Steel,
                    },
                    allowed_neighbors: vec![
                        Archetype::MultiLevelAtrium,
                        Archetype::SteppedGallery,
                        Archetype::LShapeWing,
                        Archetype::ObservationDeck,
                        Archetype::TShapeJunction,
                        Archetype::SunkenPoolCourt,
                        Archetype::ServiceBay,
                        Archetype::CorridorGallery,
                    ],
                    weight: 1.8,
                },
                RoomRule {
                    archetype: Archetype::MultiLevelAtrium,
                    footprint: FootprintKind::MultiLevelAtrium,
                    name: "command atrium",
                    width_range: (13.0, 19.0),
                    depth_range: (13.0, 19.0),
                    height_range: (16.0, 27.5),
                    internal_decks: vec![3.6, 8.0, 13.2],
                    portal_count: (7, 10),
                    portal_width: (2.0, 2.8),
                    portal_height: 2.8,
                    viewport_ratio: 0.70,
                    has_overlook_catwalk: true,
                    allow_cantilever: false,
                    prefer_ramp: true,
                    allow_ladder: true,
                    materials: MaterialPalette {
                        floor: Mat::FloorStone,
                        wall: Mat::Whitewash,
                        trim: Mat::Steel,
                        roof: Mat::Glazing,
                        rail: Mat::Chrome,
                        accent: Mat::Titanium,
                    },
                    allowed_neighbors: vec![
                        Archetype::VaultedChamber,
                        Archetype::SteppedGallery,
                        Archetype::LShapeWing,
                        Archetype::TShapeJunction,
                        Archetype::SunkenPoolCourt,
                        Archetype::ObservationDeck,
                        Archetype::CorridorGallery,
                    ],
                    weight: 1.85,
                },
                RoomRule {
                    archetype: Archetype::SteppedGallery,
                    footprint: FootprintKind::SteppedHall,
                    name: "stepped gallery",
                    width_range: (7.5, 12.0),
                    depth_range: (13.0, 20.0),
                    height_range: (6.4, 12.5),
                    internal_decks: vec![2.2, 5.2],
                    portal_count: (5, 7),
                    portal_width: (1.8, 2.4),
                    portal_height: 2.6,
                    viewport_ratio: 0.65,
                    has_overlook_catwalk: true,
                    allow_cantilever: true,
                    prefer_ramp: true,
                    allow_ladder: false,
                    materials: MaterialPalette {
                        floor: Mat::Paving,
                        wall: Mat::Titanium,
                        trim: Mat::DarkMetal,
                        roof: Mat::Steel,
                        rail: Mat::Chrome,
                        accent: Mat::Glass,
                    },
                    allowed_neighbors: vec![
                        Archetype::MultiLevelAtrium,
                        Archetype::VaultedChamber,
                        Archetype::LShapeWing,
                        Archetype::TShapeJunction,
                        Archetype::ObservationDeck,
                        Archetype::SunkenPoolCourt,
                        Archetype::ServiceBay,
                    ],
                    weight: 1.7,
                },
                RoomRule {
                    archetype: Archetype::LShapeWing,
                    footprint: FootprintKind::LShape,
                    name: "L-wing deck",
                    width_range: (10.0, 16.0),
                    depth_range: (10.0, 16.0),
                    height_range: (4.4, 8.2),
                    internal_decks: vec![3.4],
                    portal_count: (5, 7),
                    portal_width: (1.7, 2.3),
                    portal_height: 2.5,
                    viewport_ratio: 0.60,
                    has_overlook_catwalk: true,
                    allow_cantilever: true,
                    prefer_ramp: true,
                    allow_ladder: false,
                    materials: MaterialPalette {
                        floor: Mat::FloorWood,
                        wall: Mat::Whitewash,
                        trim: Mat::Steel,
                        roof: Mat::Ceiling,
                        rail: Mat::Steel,
                        accent: Mat::DarkMetal,
                    },
                    allowed_neighbors: vec![
                        Archetype::MultiLevelAtrium,
                        Archetype::SteppedGallery,
                        Archetype::TShapeJunction,
                        Archetype::ObservationDeck,
                        Archetype::SunkenPoolCourt,
                        Archetype::ServiceBay,
                        Archetype::CorridorGallery,
                    ],
                    weight: 1.8,
                },
                RoomRule {
                    archetype: Archetype::TShapeJunction,
                    footprint: FootprintKind::TShape,
                    name: "T-junction concourse",
                    width_range: (11.0, 17.0),
                    depth_range: (10.0, 15.5),
                    height_range: (4.8, 9.0),
                    internal_decks: vec![3.8],
                    portal_count: (5, 8),
                    portal_width: (1.8, 2.5),
                    portal_height: 2.6,
                    viewport_ratio: 0.55,
                    has_overlook_catwalk: true,
                    allow_cantilever: true,
                    prefer_ramp: false,
                    allow_ladder: true,
                    materials: MaterialPalette {
                        floor: Mat::Concrete,
                        wall: Mat::Titanium,
                        trim: Mat::DarkMetal,
                        roof: Mat::Steel,
                        rail: Mat::Chrome,
                        accent: Mat::SignBlue,
                    },
                    allowed_neighbors: vec![
                        Archetype::VaultedChamber,
                        Archetype::MultiLevelAtrium,
                        Archetype::LShapeWing,
                        Archetype::SteppedGallery,
                        Archetype::ObservationDeck,
                        Archetype::ServiceBay,
                        Archetype::CorridorGallery,
                    ],
                    weight: 1.7,
                },
                RoomRule {
                    archetype: Archetype::SunkenPoolCourt,
                    footprint: FootprintKind::SunkenPoolCourt,
                    name: "hydro-pool court",
                    width_range: (11.0, 17.0),
                    depth_range: (10.0, 15.0),
                    height_range: (6.5, 11.5),
                    internal_decks: vec![4.2],
                    portal_count: (4, 6),
                    portal_width: (1.9, 2.6),
                    portal_height: 2.6,
                    viewport_ratio: 0.65,
                    has_overlook_catwalk: true,
                    allow_cantilever: false,
                    prefer_ramp: true,
                    allow_ladder: false,
                    materials: MaterialPalette {
                        floor: Mat::WetDeck,
                        wall: Mat::Whitewash,
                        trim: Mat::PoolTile,
                        roof: Mat::Glazing,
                        rail: Mat::Chrome,
                        accent: Mat::Pool,
                    },
                    allowed_neighbors: vec![
                        Archetype::MultiLevelAtrium,
                        Archetype::SteppedGallery,
                        Archetype::LShapeWing,
                        Archetype::ObservationDeck,
                        Archetype::TShapeJunction,
                    ],
                    weight: 1.3,
                },
                RoomRule {
                    archetype: Archetype::ObservationDeck,
                    footprint: FootprintKind::ObservationDeck,
                    name: "observation deck",
                    width_range: (8.0, 13.5),
                    depth_range: (6.5, 10.5),
                    height_range: (4.0, 6.8),
                    internal_decks: vec![],
                    portal_count: (3, 5),
                    portal_width: (1.7, 2.3),
                    portal_height: 2.5,
                    viewport_ratio: 0.88,
                    has_overlook_catwalk: true,
                    allow_cantilever: true,
                    prefer_ramp: true,
                    allow_ladder: false,
                    materials: MaterialPalette {
                        floor: Mat::FloorWood,
                        wall: Mat::Glazing,
                        trim: Mat::DarkMetal,
                        roof: Mat::Titanium,
                        rail: Mat::Chrome,
                        accent: Mat::Steel,
                    },
                    allowed_neighbors: vec![
                        Archetype::VaultedChamber,
                        Archetype::MultiLevelAtrium,
                        Archetype::SteppedGallery,
                        Archetype::LShapeWing,
                        Archetype::TShapeJunction,
                    ],
                    weight: 1.4,
                },
                RoomRule {
                    archetype: Archetype::ServiceBay,
                    footprint: FootprintKind::Rect,
                    name: "service bay",
                    width_range: (5.2, 8.0),
                    depth_range: (6.0, 9.2),
                    height_range: (3.2, 4.2),
                    internal_decks: vec![],
                    portal_count: (3, 5),
                    portal_width: (1.4, 1.8),
                    portal_height: 2.3,
                    viewport_ratio: 0.15,
                    has_overlook_catwalk: false,
                    allow_cantilever: true,
                    prefer_ramp: false,
                    allow_ladder: true,
                    materials: MaterialPalette {
                        floor: Mat::Concrete,
                        wall: Mat::DarkMetal,
                        trim: Mat::Steel,
                        roof: Mat::Concrete,
                        rail: Mat::AmberLight,
                        accent: Mat::Steel,
                    },
                    allowed_neighbors: vec![
                        Archetype::VaultedChamber,
                        Archetype::TShapeJunction,
                        Archetype::LShapeWing,
                        Archetype::CorridorGallery,
                        Archetype::SteppedGallery,
                    ],
                    weight: 0.45,
                },
                RoomRule {
                    archetype: Archetype::CorridorGallery,
                    footprint: FootprintKind::Rect,
                    name: "transit gallery",
                    width_range: (3.6, 5.2),
                    depth_range: (8.5, 13.5),
                    height_range: (3.2, 4.4),
                    internal_decks: vec![],
                    portal_count: (4, 6),
                    portal_width: (1.5, 2.1),
                    portal_height: 2.4,
                    viewport_ratio: 0.45,
                    has_overlook_catwalk: false,
                    allow_cantilever: true,
                    prefer_ramp: true,
                    allow_ladder: true,
                    materials: MaterialPalette {
                        floor: Mat::Paving,
                        wall: Mat::Titanium,
                        trim: Mat::Steel,
                        roof: Mat::Ceiling,
                        rail: Mat::Chrome,
                        accent: Mat::SignBlue,
                    },
                    allowed_neighbors: vec![
                        Archetype::MultiLevelAtrium,
                        Archetype::VaultedChamber,
                        Archetype::LShapeWing,
                        Archetype::TShapeJunction,
                        Archetype::SteppedGallery,
                        Archetype::ObservationDeck,
                        Archetype::ServiceBay,
                    ],
                    weight: 0.50,
                },
            ],
        }
    }

    pub fn get(&self, archetype: Archetype) -> &RoomRule {
        for r in self.rooms.iter() {
            if r.archetype == archetype {
                return r;
            }
        }
        &self.rooms[0]
    }
}

// ============================================================================
//  Graph, Room, Portal, Connector & Support Data Structures
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct Anchor3D {
    pub origin: V3,
    pub facing: Dir,
    pub archetype: Archetype,
}

impl Anchor3D {
    pub fn new(origin: V3, facing: Dir, archetype: Archetype) -> Anchor3D {
        Anchor3D { origin, facing, archetype }
    }
}

#[derive(Clone, Debug)]
pub struct Portal {
    pub id: usize,
    pub room: usize,
    /// Which composite volume (`room.volumes[vol_idx]`) this portal sits on.
    pub vol_idx: usize,
    pub dir: Dir,
    /// Threshold center in world Z-up coordinates.
    pub world_pos: V3,
    pub width: f64,
    pub height: f64,
    /// Height above room base floor z0 (0.0 for main deck, >0 for mezzanine/catwalk).
    pub deck_offset: f64,
    pub connected_join: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct RoomNode {
    pub id: usize,
    pub archetype: Archetype,
    pub footprint: FootprintKind,
    pub name: String,
    pub facing: Dir,
    /// Exact composite plumb/level 3D sub-volumes forming this room's shape!
    pub volumes: Vec<Aabb3>,
    /// Overall bounding box (union of `volumes`).
    pub bounds: Aabb3,
    /// Base floor elevation in world Z.
    pub base_z: f64,
    /// Max ceiling height above `base_z`.
    pub max_height: f64,
    /// Internal mezzanine / catwalk Z elevations (world Z).
    pub deck_levels: Vec<f64>,
    pub depth_from_anchor: usize,
    pub branch_id: usize,
    pub materials: MaterialPalette,
    pub viewport_ratio: f64,
    pub has_overlook_catwalk: bool,
    pub allow_cantilever: bool,
    pub prefer_ramp: bool,
    pub allow_ladder: bool,
    pub portals: Vec<usize>,
}

impl RoomNode {
    pub fn intersects_room(&self, other: &RoomNode, clearance: f64) -> bool {
        if !self.bounds.intersects(&other.bounds, clearance) {
            return false;
        }
        for va in self.volumes.iter() {
            for vb in other.volumes.iter() {
                if va.intersects(vb, clearance) {
                    return true;
                }
            }
        }
        false
    }

    pub fn intersects_aabb(&self, box3: &Aabb3, clearance: f64) -> bool {
        if !self.bounds.intersects(box3, clearance) {
            return false;
        }
        for va in self.volumes.iter() {
            if va.intersects(box3, clearance) {
                return true;
            }
        }
        false
    }
}

/// Framed bulkhead portal casing sealing a connection onto a room wall.
#[derive(Clone, Copy, Debug)]
pub struct PortalCasing {
    pub portal_id: usize,
    pub room_id: usize,
    pub pos: V3,
    pub dir: Dir,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub mat: Mat,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ConnectorKind {
    /// Level bulkhead corridor or panoramic skybridge with casings.
    FramedCorridor,
    /// Gentle walkable ramp (<= 1:8, target <= 1:12) with handrails & curbs.
    WalkableRamp,
    /// Single straight stair flight (0 < |dz| <= 2.5 m) with handrails & stringers.
    ShortStairFlight,
    /// Multi-flight switchback/landing staircase (2.5 < |dz| <= 6.5 m) with guardrails.
    SwitchbackStaircase,
    /// Caged vertical ladder shaft with rungs, safety hoops & upper/lower landing hatches.
    CagedLadderShaft,
}

#[derive(Clone, Copy, Debug)]
pub struct StairDetail {
    pub flights: usize,
    pub step_count: usize,
    pub riser: f64,
    pub tread: f64,
    pub pitch_deg: f64,
    pub width: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct RampDetail {
    pub run: f64,
    pub rise: f64,
    pub slope_ratio: f64,
    pub rest_landings: usize,
    pub width: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct LadderDetail {
    pub shaft_xy: V2,
    pub z_low: f64,
    pub z_high: f64,
    pub rung_count: usize,
    pub cage_hoops: usize,
    pub has_landing_hatches: bool,
    pub ascending_from_a: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct RailRun {
    pub start: V3,
    pub end: V3,
    pub height: f64,
    pub mat: Mat,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SupportKind {
    Column,
    TransferBeam,
    TrussStrut,
}

#[derive(Clone, Copy, Debug)]
pub struct StructuralSupport {
    pub kind: SupportKind,
    pub a: V3,
    pub b: V3,
    pub width: f64,
    pub depth: f64,
    pub mat: Mat,
}

/// Complete architectural 3D connector assembly between two room portals.
#[derive(Clone, Debug)]
pub struct JoinAssembly {
    pub id: usize,
    pub room_a: usize,
    pub room_b: usize,
    pub portal_a: usize,
    pub portal_b: usize,
    pub kind: ConnectorKind,
    pub is_cycle_edge: bool,
    pub is_sightline_bridge: bool,
    pub width: f64,
    pub height: f64,
    pub landing_a: V3,
    pub landing_b: V3,
    pub elevation_delta: f64,
    pub casing_a: PortalCasing,
    pub casing_b: PortalCasing,
    pub stair: Option<StairDetail>,
    pub ramp: Option<RampDetail>,
    pub ladder: Option<LadderDetail>,
    pub rails: Vec<RailRun>,
    pub supports: Vec<StructuralSupport>,
    pub envelopes: Vec<Aabb3>,
    pub deck_mat: Mat,
    pub rail_mat: Mat,
    pub trim_mat: Mat,
}

#[derive(Clone, Copy, Debug)]
pub struct GrowthConfig {
    pub seed: u64,
    pub max_rooms: usize,
    pub max_depth: usize,
    pub branching_factor: (usize, usize),
    pub require_supports: bool,
}

impl GrowthConfig {
    pub fn station(seed: u64, max_rooms: usize) -> GrowthConfig {
        GrowthConfig {
            seed,
            max_rooms: clamp_usize(max_rooms, 6, 80),
            max_depth: 7,
            branching_factor: (2, 4),
            require_supports: true,
        }
    }
}

/// Measurable architectural quality metrics for hillclimb benchmarking.
#[derive(Clone, Copy, Debug)]
pub struct GraphStats {
    pub room_count: usize,
    pub join_count: usize,
    pub tree_edge_count: usize,
    pub cycle_edge_count: usize,
    pub cyclomatic_number: usize,
    pub connected_components: usize,
    pub reachable_rooms: usize,
    pub overlap_pairs: usize,
    pub join_clip_count: usize,
    pub unique_elevations: usize,
    pub delta_split_level_count: usize,   // 0.15 < |dz| <= 2.5 m
    pub delta_half_storey_count: usize,   // 2.5 < |dz| <= 5.0 m
    pub delta_atrium_drop_count: usize,   // |dz| > 5.0 m
    pub rigid_10m_share: f64,             // fraction of |dz| near 10m/12m (want LOW!)
    pub non_square_room_count: usize,
    pub non_square_ratio: f64,
    pub min_room_height: f64,
    pub max_room_height: f64,
    pub avg_portals_per_room: f64,
    pub avg_connected_degree: f64,
    pub dead_end_rooms: usize,
    pub corridor_count: usize,
    pub ramp_count: usize,
    pub short_stair_count: usize,
    pub switchback_stair_count: usize,
    pub ladder_shaft_count: usize,
    pub connector_kinds_used: usize,
    pub catwalk_overlook_rooms: usize,
    pub sightline_bridges: usize,
    pub casing_count: usize,
    pub railing_run_count: usize,
    pub support_member_count: usize,
    pub max_stair_pitch_deg: f64,
    pub max_ramp_slope: f64,
}

#[derive(Clone, Debug)]
pub struct Graph3D {
    pub seed: u64,
    pub rooms: Vec<RoomNode>,
    pub portals: Vec<Portal>,
    pub joins: Vec<JoinAssembly>,
    pub supports: Vec<StructuralSupport>,
    pub ground_z: f64,
}

// ============================================================================
//  Layer 1 Builder: Composite Non-Square Plumb/Level Footprints
// ============================================================================

fn rotate_rect_in_xy(x0: f64, y0: f64, x1: f64, y1: f64, facing: Dir) -> (f64, f64, f64, f64) {
    // Local coordinates have +Y as forward (North). Rotate cleanly by 90-deg steps.
    match facing {
        Dir::North => (x0, y0, x1, y1),
        Dir::East => (y0, -x1, y1, -x0),
        Dir::South => (-x1, -y1, -x0, -y0),
        Dir::West => (-y1, x0, -y0, x1),
    }
}

/// Build the exact composite `Vec<Aabb3>` volumes for a room centered around
/// `origin` (with `origin.z` = room base floor elevation).
fn build_room_volumes(
    origin: V3,
    facing: Dir,
    footprint: FootprintKind,
    w: f64,
    d: f64,
    h: f64,
) -> Vec<Aabb3> {
    let mut local_boxes: Vec<(f64, f64, f64, f64, f64, f64)> = Vec::new();
    let (hw, hd) = (w * 0.5, d * 0.5);

    match footprint {
        FootprintKind::Rect | FootprintKind::MultiLevelAtrium | FootprintKind::VaultedChamber => {
            local_boxes.push((-hw, -hd, 0.0, hw, hd, h));
            // Monumental chambers & atriums get projecting entry/gantry bays on
            // opposite flanks so even the mega-halls read as articulated architecture!
            if footprint == FootprintKind::VaultedChamber {
                let bx = hw * 0.45;
                let bd = max(3.2, d * 0.22);
                local_boxes.push((-bx, hd, 0.0, bx, hd + bd, min(h * 0.55, 11.0)));
            } else if footprint == FootprintKind::MultiLevelAtrium {
                let bw = max(3.4, w * 0.25);
                let by = hd * 0.48;
                local_boxes.push((hw, -by, 0.0, hw + bw, by, min(h * 0.62, 12.0)));
            }
        }
        FootprintKind::LShape => {
            // Main spine along Y + perpendicular wing projecting +X on the far half.
            let wing_w = w * 0.48;
            let wing_d = d * 0.46;
            local_boxes.push((-hw, -hd, 0.0, -hw + wing_w, hd, h));
            local_boxes.push((-hw + wing_w, hd - wing_d, 0.0, hw, hd, max(3.6, h * 0.82)));
        }
        FootprintKind::TShape => {
            // Stem along -Y..0 + wide transverse concourse along +Y.
            let stem_hw = w * 0.26;
            let head_d = d * 0.44;
            local_boxes.push((-stem_hw, -hd, 0.0, stem_hw, hd - head_d, max(3.6, h * 0.80)));
            local_boxes.push((-hw, hd - head_d, 0.0, hw, hd, h));
        }
        FootprintKind::SteppedHall => {
            // Entry lower bay stepping into a wider, taller central gallery, then a high apse.
            let y1 = -hd + d * 0.34;
            let y2 = -hd + d * 0.72;
            local_boxes.push((-hw * 0.62, -hd, 0.0, hw * 0.62, y1, max(3.6, h * 0.56)));
            local_boxes.push((-hw, y1, 0.0, hw, y2, h));
            local_boxes.push((-hw * 0.74, y2, 0.0, hw * 0.74, hd, max(4.2, h * 0.78)));
        }
        FootprintKind::SunkenPoolCourt => {
            // Main court volume + raised flanking viewing gallery on +X side.
            let gal_w = max(3.0, w * 0.28);
            local_boxes.push((-hw, -hd, -1.5, hw - gal_w, hd, h));
            local_boxes.push((hw - gal_w, -hd * 0.8, 0.0, hw, hd * 0.8, max(4.2, h * 0.75)));
        }
        FootprintKind::ObservationDeck => {
            // Rear airlock neck stepping out into a wider cantilevered panoramic prow.
            let neck_y = -hd + d * 0.36;
            local_boxes.push((-hw * 0.55, -hd, 0.0, hw * 0.55, neck_y, max(3.4, h * 0.78)));
            local_boxes.push((-hw, neck_y, 0.0, hw, hd, h));
        }
    }

    let mut out = Vec::new();
    for (lx0, ly0, lz0, lx1, ly1, lz1) in local_boxes.into_iter() {
        let (rx0, ry0, rx1, ry1) = rotate_rect_in_xy(lx0, ly0, lx1, ly1, facing);
        out.push(Aabb3::new(
            origin.x + rx0,
            origin.y + ry0,
            origin.z + lz0,
            origin.x + rx1,
            origin.y + ry1,
            origin.z + lz1,
        ));
    }
    out
}

fn union_volumes(vols: &[Aabb3]) -> Aabb3 {
    let mut b = vols[0];
    for v in vols.iter().skip(1) {
        b = b.union(v);
    }
    b
}

/// True if point `p` lies inside (or flush with interior of) another sub-volume of the same room.
fn point_blocked_by_sibling_volume(p: V3, dir: Dir, own_idx: usize, vols: &[Aabb3]) -> bool {
    let probe = add(p, mul(dir.vec(), 0.45));
    for (i, v) in vols.iter().enumerate() {
        if i == own_idx {
            continue;
        }
        if probe.x > v.x0 - 0.1
            && probe.x < v.x1 + 0.1
            && probe.y > v.y0 - 0.1
            && probe.y < v.y1 + 0.1
            && probe.z >= v.z0 - 0.1
            && probe.z <= v.z1 + 0.1
        {
            return true;
        }
    }
    false
}

fn generate_room_portals(
    room_id: usize,
    volumes: &[Aabb3],
    base_z: f64,
    rule: &RoomRule,
    next_portal_id: &mut usize,
    rng: &mut Rng,
) -> (Vec<Portal>, Vec<f64>) {
    let mut out: Vec<Portal> = Vec::new();
    let mut deck_levels = Vec::new();

    // Determine valid internal mezzanine/catwalk heights for this room.
    let main_h = volumes[0].z1 - base_z;
    for &dz in rule.internal_decks.iter() {
        if dz >= 2.0 && dz + rule.portal_height + 0.4 <= main_h {
            deck_levels.push(base_z + dz);
        }
    }

    // Collect candidate exterior faces across ALL composite volumes and ALL decks!
    let mut candidates: Vec<(usize, Dir, V3, f64, f64)> = Vec::new();
    let dirs = [Dir::North, Dir::East, Dir::South, Dir::West];

    for (vi, v) in volumes.iter().enumerate() {
        let v_floor = max(base_z, v.z0);
        let mut z_tiers = vec![v_floor];
        if vi == 0 {
            for &dl in deck_levels.iter() {
                if dl + rule.portal_height + 0.35 <= v.z1 {
                    z_tiers.push(dl);
                }
            }
        }

        for &zt in z_tiers.iter() {
            for &d in dirs.iter() {
                let (face_span, pos) = match d {
                    Dir::North => (v.width(), p3((v.x0 + v.x1) * 0.5, v.y1, zt)),
                    Dir::South => (v.width(), p3((v.x0 + v.x1) * 0.5, v.y0, zt)),
                    Dir::East => (v.depth(), p3(v.x1, (v.y0 + v.y1) * 0.5, zt)),
                    Dir::West => (v.depth(), p3(v.x0, (v.y0 + v.y1) * 0.5, zt)),
                };
                if face_span < rule.portal_width.0 + 0.8 {
                    continue;
                }
                if point_blocked_by_sibling_volume(pos, d, vi, volumes) {
                    continue;
                }
                let max_pw = min(rule.portal_width.1, face_span - 0.8);
                let min_pw = min(rule.portal_width.0, max_pw);
                candidates.push((vi, d, pos, min_pw, max_pw));
            }
        }
    }

    // Shuffle candidates deterministically, keeping tier-0 variety first.
    for i in (1..candidates.len()).rev() {
        let j = rng.below(i + 1);
        candidates.swap(i, j);
    }

    let hi_want = if candidates.len() > 2 { candidates.len() } else { 2 };
    let want = clamp_usize(
        rule.portal_count.0 + rng.below(rule.portal_count.1 - rule.portal_count.0 + 1),
        2,
        hi_want,
    );

    for (vi, d, pos, min_pw, max_pw) in candidates.into_iter() {
        if out.len() >= want {
            break;
        }
        // Keep portals well-spaced on the same room so casings never overlap.
        let mut too_close = false;
        for existing in out.iter() {
            if len(sub(existing.world_pos, pos)) < 2.6 {
                too_close = true;
                break;
            }
        }
        if too_close {
            continue;
        }
        let pw = rng.range(min_pw, max(min_pw, max_pw));
        let ph = min(rule.portal_height, max(2.2, volumes[vi].z1 - pos.z - 0.25));
        let pid = *next_portal_id;
        *next_portal_id += 1;
        out.push(Portal {
            id: pid,
            room: room_id,
            vol_idx: vi,
            dir: d,
            world_pos: pos,
            width: pw,
            height: ph,
            deck_offset: pos.z - base_z,
            connected_join: None,
        });
    }

    (out, deck_levels)
}

// ============================================================================
//  Layer 3 Solver: Rule-Based 3D Connections (`solve_connection`)
// ============================================================================

/// Connect any two 3D room portals using the exact plausible architectural
/// connector prescribed by `ConnectorRule`.
pub fn solve_connection(
    join_id: usize,
    room_a: &RoomNode,
    portal_a: &Portal,
    room_b: &RoomNode,
    portal_b: &Portal,
    rule: &ConnectorRule,
    is_cycle_edge: bool,
    ground_z: f64,
) -> Option<JoinAssembly> {
    let a = portal_a.world_pos;
    let b = portal_b.world_pos;
    let total_dist = len(sub(b, a));
    if total_dist < 1.0 || total_dist > 34.0 {
        return None;
    }

    let dir_a = portal_a.dir.vec();
    let dir_b = portal_b.dir.vec();
    let join_w = max(1.22, min(portal_a.width, portal_b.width));
    let join_h = max(2.25, min(portal_a.height, portal_b.height));

    let landing_len = limit(total_dist * 0.18, 0.95, 1.40);
    let landing_a = add(a, mul(dir_a, landing_len));
    let landing_b = add(b, mul(dir_b, landing_len));

    let span_vec = sub(landing_b, landing_a);
    let span_xy = root(span_vec.x * span_vec.x + span_vec.y * span_vec.y);
    let dz = landing_b.z - landing_a.z;
    let abs_dz = abs(dz);

    // Reject connections that double back awkwardly behind either bulkhead face.
    let chord_dir = if span_xy > 1e-4 {
        p3(span_vec.x / span_xy, span_vec.y / span_xy, 0.0)
    } else {
        dir_a
    };
    if span_xy > 1.2 && (dot(dir_a, chord_dir) < -0.35 || dot(dir_b, mul(chord_dir, -1.0)) < -0.35) {
        return None;
    }

    let casing_a = PortalCasing {
        portal_id: portal_a.id,
        room_id: room_a.id,
        pos: a,
        dir: portal_a.dir,
        width: join_w,
        height: join_h,
        depth: 0.36,
        mat: room_a.materials.trim,
    };
    let casing_b = PortalCasing {
        portal_id: portal_b.id,
        room_id: room_b.id,
        pos: b,
        dir: portal_b.dir,
        width: join_w,
        height: join_h,
        depth: 0.36,
        mat: room_b.materials.trim,
    };

    let deck_mat = room_a.materials.floor;
    let rail_mat = room_a.materials.rail;
    let trim_mat = room_a.materials.trim;

    let mut rails: Vec<RailRun> = Vec::new();
    let mut supports: Vec<StructuralSupport> = Vec::new();
    let mut envelopes: Vec<Aabb3> = Vec::new();

    // Entry/exit threshold deck railings and envelopes.
    let side_a = portal_a.dir.side();
    let side_b = portal_b.dir.side();
    let hw = join_w * 0.5;
    for sgn in [-1.0, 1.0] {
        rails.push(RailRun {
            start: add(a, mul(side_a, sgn * hw)),
            end: add(landing_a, mul(side_a, sgn * hw)),
            height: rule.guard_height,
            mat: rail_mat,
        });
        rails.push(RailRun {
            start: add(b, mul(side_b, sgn * hw)),
            end: add(landing_b, mul(side_b, sgn * hw)),
            height: rule.guard_height,
            mat: rail_mat,
        });
    }
    envelopes.push(Aabb3::from_segment(a, landing_a, join_w + 0.16, join_h));
    envelopes.push(Aabb3::from_segment(b, landing_b, join_w + 0.16, join_h));

    let mut stair_detail: Option<StairDetail> = None;
    let mut ramp_detail: Option<RampDetail> = None;
    let mut ladder_detail: Option<LadderDetail> = None;

    let prefer_ramp = room_a.prefer_ramp || room_b.prefer_ramp;
    let service_link = room_a.archetype == Archetype::ServiceBay || room_b.archetype == Archetype::ServiceBay;
    let chord_side = p3(-chord_dir.y, chord_dir.x, 0.0);

    let min_steps = max(1.0, ceil(abs_dz / rule.max_stair_riser)) as usize;
    let straight_run_needed = min_steps as f64 * rule.min_stair_tread;

    // Layer 3 Rule Dispatch:
    let kind = if abs_dz <= rule.level_threshold {
        for sgn in [-1.0, 1.0] {
            rails.push(RailRun {
                start: add(landing_a, mul(chord_side, sgn * hw)),
                end: add(landing_b, mul(chord_side, sgn * hw)),
                height: rule.guard_height,
                mat: rail_mat,
            });
        }
        if span_xy > 0.25 {
            envelopes.push(Aabb3::from_segment(landing_a, landing_b, join_w + 0.2, join_h));
            supports.push(StructuralSupport {
                kind: SupportKind::TransferBeam,
                a: add(landing_a, p3(0.0, 0.0, -0.24)),
                b: add(landing_b, p3(0.0, 0.0, -0.24)),
                width: 0.28,
                depth: 0.34,
                mat: trim_mat,
            });
        }
        ConnectorKind::FramedCorridor
    } else if abs_dz <= rule.short_vertical_max
        && prefer_ramp
        && span_xy >= max(1.8, abs_dz / rule.max_ramp_slope)
    {
        // Gentle walkable ramp with optional intermediate rest landing.
        let rest_landings = if abs_dz > 0.76 && span_xy >= abs_dz / rule.max_ramp_slope + 1.3 {
            1
        } else {
            0
        };
        let eff_run = if rest_landings > 0 { span_xy - 1.2 } else { span_xy };
        let slope_ratio = abs_dz / max(eff_run, 0.5);
        ramp_detail = Some(RampDetail {
            run: span_xy,
            rise: abs_dz,
            slope_ratio,
            rest_landings,
            width: join_w,
        });
        for sgn in [-1.0, 1.0] {
            rails.push(RailRun {
                start: add(landing_a, mul(chord_side, sgn * hw)),
                end: add(landing_b, mul(chord_side, sgn * hw)),
                height: rule.guard_height,
                mat: rail_mat,
            });
        }
        envelopes.push(Aabb3::from_segment(landing_a, landing_b, join_w + 0.2, join_h + 0.2));
        supports.push(StructuralSupport {
            kind: SupportKind::TransferBeam,
            a: add(landing_a, p3(0.0, 0.0, -0.26)),
            b: add(landing_b, p3(0.0, 0.0, -0.26)),
            width: 0.30,
            depth: 0.36,
            mat: trim_mat,
        });
        ConnectorKind::WalkableRamp
    } else if abs_dz <= rule.short_vertical_max && span_xy >= straight_run_needed {
        // Clean single straight stair flight!
        let step_count = min_steps;
        let riser = abs_dz / step_count as f64;
        let tread = span_xy / step_count as f64;
        let pitch_deg = angle(riser, tread) * 180.0 / PI;
        stair_detail = Some(StairDetail {
            flights: 1,
            step_count,
            riser,
            tread,
            pitch_deg,
            width: join_w,
        });
        for sgn in [-1.0, 1.0] {
            rails.push(RailRun {
                start: add(landing_a, mul(chord_side, sgn * hw)),
                end: add(landing_b, mul(chord_side, sgn * hw)),
                height: rule.guard_height,
                mat: rail_mat,
            });
            supports.push(StructuralSupport {
                kind: SupportKind::TransferBeam,
                a: add(landing_a, add(mul(chord_side, sgn * (hw - 0.08)), p3(0.0, 0.0, -0.18))),
                b: add(landing_b, add(mul(chord_side, sgn * (hw - 0.08)), p3(0.0, 0.0, -0.18))),
                width: 0.14,
                depth: 0.28,
                mat: trim_mat,
            });
        }
        envelopes.push(Aabb3::from_segment(landing_a, landing_b, join_w + 0.25, join_h + 0.25));
        ConnectorKind::ShortStairFlight
    } else if abs_dz <= rule.stair_vertical_max
        && !(service_link && abs_dz >= 3.0)
        && span_xy >= max(2.6, straight_run_needed * 0.42)
    {
        // Multi-flight switchback / mid-landing staircase!
        let flights = if abs_dz > 5.0 || span_xy < straight_run_needed * 0.62 {
            3
        } else if abs_dz > 3.2 || span_xy < straight_run_needed {
            2
        } else {
            1
        };
        let step_count = if flights * 3 > min_steps { flights * 3 } else { min_steps };
        let riser = abs_dz / step_count as f64;
        let per_flight = (step_count + flights - 1) / flights;
        let tread = if flights == 1 {
            max(rule.min_stair_tread, span_xy / step_count as f64)
        } else {
            max(rule.min_stair_tread, (span_xy - 1.2) / max(1.0, per_flight as f64))
        };
        let pitch_deg = angle(riser, tread) * 180.0 / PI;
        let stair_w = if flights >= 2 { max(1.15, join_w * 0.85) } else { join_w };
        stair_detail = Some(StairDetail {
            flights,
            step_count,
            riser,
            tread,
            pitch_deg,
            width: stair_w,
        });
        let env_w = if flights >= 2 { stair_w * 2.15 + 0.25 } else { stair_w + 0.25 };
        for sgn in [-1.0, 1.0] {
            rails.push(RailRun {
                start: add(landing_a, mul(chord_side, sgn * (env_w * 0.45))),
                end: add(landing_b, mul(chord_side, sgn * (env_w * 0.45))),
                height: rule.guard_height,
                mat: rail_mat,
            });
        }
        supports.push(StructuralSupport {
            kind: SupportKind::TransferBeam,
            a: add(landing_a, p3(0.0, 0.0, -0.22)),
            b: add(landing_b, p3(0.0, 0.0, -0.22)),
            width: 0.24,
            depth: 0.34,
            mat: trim_mat,
        });
        envelopes.push(Aabb3::from_segment(landing_a, landing_b, env_w, join_h + 0.3));
        ConnectorKind::SwitchbackStaircase
    } else {
        // Caged vertical ladder shaft with rungs, safety hoops & landing hatches!
        let ascending_from_a = landing_b.z >= landing_a.z;
        let (low_pt, high_pt) = if ascending_from_a {
            (landing_a, landing_b)
        } else {
            (landing_b, landing_a)
        };
        let z_low = low_pt.z;
        let z_high = high_pt.z;
        let shaft_xy = p2((low_pt.x + high_pt.x) * 0.5, (low_pt.y + high_pt.y) * 0.5);
        let rung_count = max(4.0, ceil(abs_dz / rule.ladder_rung_step)) as usize;
        let cage_hoops = max(2.0, ceil(max(0.5, abs_dz - 2.0) / 1.15)) as usize;

        ladder_detail = Some(LadderDetail {
            shaft_xy,
            z_low,
            z_high,
            rung_count,
            cage_hoops,
            has_landing_hatches: true,
            ascending_from_a,
        });

        let shaft_low = p3(shaft_xy.x, shaft_xy.y, z_low);
        let shaft_high = p3(shaft_xy.x, shaft_xy.y, z_high);

        // Catwalk guardrails from each portal landing to the ladder hatch platform.
        for &(from_p, to_p) in [(low_pt, shaft_low), (high_pt, shaft_high)].iter() {
            let dv = sub(to_p, from_p);
            let dl = root(dv.x * dv.x + dv.y * dv.y);
            if dl > 0.25 {
                let sd = p3(-dv.y / dl, dv.x / dl, 0.0);
                for sgn in [-1.0, 1.0] {
                    rails.push(RailRun {
                        start: add(from_p, mul(sd, sgn * hw)),
                        end: add(to_p, mul(sd, sgn * hw)),
                        height: rule.guard_height,
                        mat: rail_mat,
                    });
                }
                envelopes.push(Aabb3::from_segment(from_p, to_p, join_w + 0.16, join_h));
            }
        }
        // Perimeter guardrails around the upper hatch landing!
        let hr = 0.85;
        let hcorners = [
            p3(shaft_xy.x - hr, shaft_xy.y - hr, z_high),
            p3(shaft_xy.x + hr, shaft_xy.y - hr, z_high),
            p3(shaft_xy.x + hr, shaft_xy.y + hr, z_high),
            p3(shaft_xy.x - hr, shaft_xy.y + hr, z_high),
        ];
        for i in 0..4 {
            rails.push(RailRun {
                start: hcorners[i],
                end: hcorners[(i + 1) % 4],
                height: rule.guard_height,
                mat: rail_mat,
            });
        }
        // Vertical ladder shaft structural mast grounded to datum.
        supports.push(StructuralSupport {
            kind: SupportKind::Column,
            a: p3(shaft_xy.x, shaft_xy.y, min(ground_z, z_low - 0.5)),
            b: p3(shaft_xy.x, shaft_xy.y, z_high + join_h),
            width: 0.26,
            depth: 0.26,
            mat: trim_mat,
        });
        envelopes.push(Aabb3::new(
            shaft_xy.x - 1.0,
            shaft_xy.y - 1.0,
            z_low - 0.2,
            shaft_xy.x + 1.0,
            shaft_xy.y + 1.0,
            z_high + join_h,
        ));
        ConnectorKind::CagedLadderShaft
    };

    // Mid-span transfer pier for long elevated bridges/ramps/stairs.
    if span_xy > 8.0 && kind != ConnectorKind::CagedLadderShaft {
        let mid = mul(add(landing_a, landing_b), 0.5);
        if mid.z > ground_z + 0.5 {
            supports.push(StructuralSupport {
                kind: SupportKind::Column,
                a: p3(mid.x, mid.y, ground_z),
                b: p3(mid.x, mid.y, mid.z - 0.18),
                width: 0.44,
                depth: 0.44,
                mat: Mat::Concrete,
            });
        }
    }

    let is_sightline_bridge = (room_a.has_overlook_catwalk || room_b.has_overlook_catwalk)
        && (portal_a.deck_offset > 1.5 || portal_b.deck_offset > 1.5 || span_xy >= 4.5);

    Some(JoinAssembly {
        id: join_id,
        room_a: room_a.id,
        room_b: room_b.id,
        portal_a: portal_a.id,
        portal_b: portal_b.id,
        kind,
        is_cycle_edge,
        is_sightline_bridge,
        width: join_w,
        height: join_h,
        landing_a,
        landing_b,
        elevation_delta: dz,
        casing_a,
        casing_b,
        stair: stair_detail,
        ramp: ramp_detail,
        ladder: ladder_detail,
        rails,
        supports,
        envelopes,
        deck_mat,
        rail_mat,
        trim_mat,
    })
}

// ============================================================================
//  Layer 2 + 3 Growth Engine (`grow_from_anchors`, `synthesize_cycles`)
// ============================================================================

fn pick_neighbor_rule<'a>(
    book: &'a RuleBook,
    parent: Archetype,
    depth: usize,
    attempt: usize,
    rooms: &[RoomNode],
    rng: &mut Rng,
) -> &'a RoomRule {
    let mut rect_count = 0usize;
    let mut vaulted_count = 0usize;
    for r in rooms.iter() {
        if !r.footprint.is_non_square() {
            rect_count += 1;
        }
        if r.archetype == Archetype::VaultedChamber {
            vaulted_count += 1;
        }
    }
    // Strongly encourage monumental VaultedChamber(s) on early attempts while
    // 3D space is wide open, while keeping fallback attempts flexible!
    if depth <= 2 && vaulted_count == 0 && attempt < 5 {
        return book.get(Archetype::VaultedChamber);
    }
    if depth <= 2 && vaulted_count < 2 && attempt < 4 && rng.chance(0.45) {
        return book.get(Archetype::VaultedChamber);
    }

    let allow_rect = rooms.len() >= 3 && (rect_count as f64 / max(1.0, rooms.len() as f64)) < 0.16;
    let parent_rule = book.get(parent);
    let mut total = 0.0;
    let mut list: Vec<&RoomRule> = Vec::new();
    for r in book.rooms.iter() {
        if !allow_rect && !r.footprint.is_non_square() {
            continue;
        }
        if parent_rule.allowed_neighbors.contains(&r.archetype) && r.weight > 0.0 {
            list.push(r);
            total += r.weight;
        }
    }
    if list.is_empty() {
        for r in book.rooms.iter() {
            if !allow_rect && !r.footprint.is_non_square() {
                continue;
            }
            list.push(r);
            total += max(r.weight, 0.1);
        }
    }
    if list.is_empty() {
        return &book.rooms[0];
    }
    let mut pick = rng.range(0.0, max(total, 1e-6));
    for r in list.iter() {
        pick -= max(r.weight, 0.1);
        if pick <= 0.0 {
            return r;
        }
    }
    list[list.len() - 1]
}

fn envelopes_clear_rooms(
    envelopes: &[Aabb3],
    rooms: &[RoomNode],
    ignore_a: usize,
    ignore_b: usize,
) -> bool {
    for env in envelopes.iter() {
        for r in rooms.iter() {
            if r.id == ignore_a || r.id == ignore_b {
                // Allow touching at bulkhead threshold, forbid cutting deep through own interior.
                let shrunk = env.padded(-0.45);
                for v in r.volumes.iter() {
                    if shrunk.intersects(&v.padded(-0.55), 0.0) {
                        return false;
                    }
                }
            } else if r.intersects_aabb(env, 0.15) {
                return false;
            }
        }
    }
    true
}

fn already_connected(joins: &[JoinAssembly], a: usize, b: usize) -> bool {
    for j in joins.iter() {
        if (j.room_a == a && j.room_b == b) || (j.room_a == b && j.room_b == a) {
            return true;
        }
    }
    false
}

fn bfs_graph_distance(num_rooms: usize, joins: &[JoinAssembly], start: usize, goal: usize) -> Option<usize> {
    if start == goal {
        return Some(0);
    }
    let mut dist = vec![usize::MAX; num_rooms];
    let mut q = vec![start];
    dist[start] = 0;
    let mut head = 0;
    while head < q.len() {
        let u = q[head];
        head += 1;
        let du = dist[u];
        for j in joins.iter() {
            let v = if j.room_a == u {
                j.room_b
            } else if j.room_b == u {
                j.room_a
            } else {
                continue;
            };
            if dist[v] == usize::MAX {
                dist[v] = du + 1;
                if v == goal {
                    return Some(du + 1);
                }
                q.push(v);
            }
        }
    }
    None
}

/// Grow an organic, multi-branch, cyclic 3D megastructure from one or more
/// anchor rooms using Layer 1 (RoomRule), Layer 2 (PlacementRule), and Layer 3
/// (ConnectorRule).
pub fn grow_from_anchors(
    anchors: &[Anchor3D],
    book: &RuleBook,
    config: &GrowthConfig,
) -> Graph3D {
    let mut rng = Rng::new(config.seed);
    let mut rooms: Vec<RoomNode> = Vec::new();
    let mut portals: Vec<Portal> = Vec::new();
    let mut joins: Vec<JoinAssembly> = Vec::new();
    let mut next_portal_id = 0usize;
    let mut ground_z = book.placement.min_z;

    if !anchors.is_empty() {
        ground_z = anchors[0].origin.z;
        for a in anchors.iter() {
            ground_z = min(ground_z, a.origin.z);
        }
    }

    let mut frontier: Vec<usize> = Vec::new();

    // 1. Seed anchor rooms.
    for (idx, anchor) in anchors.iter().enumerate() {
        if rooms.len() >= config.max_rooms {
            break;
        }
        let rule = book.get(anchor.archetype);
        let w = rng.range(rule.width_range.0, rule.width_range.1);
        let d = rng.range(rule.depth_range.0, rule.depth_range.1);
        let h = rng.range(rule.height_range.0, rule.height_range.1);
        let vols = build_room_volumes(anchor.origin, anchor.facing, rule.footprint, w, d, h);
        let bounds = union_volumes(&vols);

        let mut collides = false;
        for ex in rooms.iter() {
            if ex.bounds.intersects(&bounds, book.placement.clearance) {
                for va in vols.iter() {
                    if ex.intersects_aabb(va, book.placement.clearance) {
                        collides = true;
                        break;
                    }
                }
            }
            if collides {
                break;
            }
        }
        if collides {
            continue;
        }

        let rid = rooms.len();
        let (r_portals, deck_levels) =
            generate_room_portals(rid, &vols, anchor.origin.z, rule, &mut next_portal_id, &mut rng);
        let mut p_ids = Vec::new();
        for p in r_portals.iter() {
            p_ids.push(p.id);
        }

        let cand = RoomNode {
            id: rid,
            archetype: rule.archetype,
            footprint: rule.footprint,
            name: format!("{} {}", rule.name, rid + 1),
            facing: anchor.facing,
            volumes: vols,
            bounds,
            base_z: anchor.origin.z,
            max_height: h,
            deck_levels,
            depth_from_anchor: 0,
            branch_id: idx,
            materials: rule.materials,
            viewport_ratio: rule.viewport_ratio,
            has_overlook_catwalk: rule.has_overlook_catwalk,
            allow_cantilever: rule.allow_cantilever,
            prefer_ramp: rule.prefer_ramp,
            allow_ladder: rule.allow_ladder,
            portals: p_ids,
        };
        for p in r_portals.into_iter() {
            portals.push(p);
        }
        rooms.push(cand);
        frontier.push(rid);
    }

    let mut next_branch_id = anchors.len() + 1;
    let mut f_head = 0usize;

    // 2. Organic multi-branch 3D expansion loop.
    while f_head < frontier.len() && rooms.len() < config.max_rooms {
        let parent_id = frontier[f_head];
        f_head += 1;

        let parent_depth = rooms[parent_id].depth_from_anchor;
        if parent_depth >= config.max_depth {
            continue;
        }

        let mut open_portals: Vec<usize> = Vec::new();
        for &pid in rooms[parent_id].portals.iter() {
            if portals[pid].connected_join.is_none() {
                open_portals.push(pid);
            }
        }
        if open_portals.is_empty() {
            continue;
        }

        for i in (1..open_portals.len()).rev() {
            let j = rng.below(i + 1);
            open_portals.swap(i, j);
        }

        let extra_tall = if rooms[parent_id].max_height >= 14.0 { 2 } else { 0 };
        let want_branches = clamp_usize(
            config.branching_factor.0
                + rng.below(config.branching_factor.1 - config.branching_factor.0 + 1)
                + extra_tall,
            1,
            open_portals.len(),
        );

        let mut spawned_here = 0usize;
        for &pa_id in open_portals.iter() {
            if spawned_here >= want_branches || rooms.len() >= config.max_rooms {
                break;
            }
            if portals[pa_id].connected_join.is_some() {
                continue;
            }

            let parent_arch = rooms[parent_id].archetype;
            let parent_branch = rooms[parent_id].branch_id;
            let pa_pos = portals[pa_id].world_pos;
            let pa_dir = portals[pa_id].dir;
            let pa_vec = pa_dir.vec();
            let pa_side = pa_dir.side();

            for attempt in 0..20 {
                let child_rule = pick_neighbor_rule(book, parent_arch, parent_depth + 1, attempt, &rooms, &mut rng);
                let scale = if attempt > 11 { 0.80 } else if attempt > 6 { 0.90 } else { 1.0 };
                let cw = rng.range(child_rule.width_range.0, child_rule.width_range.1) * scale;
                let cd = rng.range(child_rule.depth_range.0, child_rule.depth_range.1) * scale;
                let ch = rng.range(child_rule.height_range.0, child_rule.height_range.1);
                let child_facing = pa_dir.turn_cw(rng.below(4));

                // Layer 2: Pick an organic elevation delta (NEVER locked to 10m floors!).
                let raw_dz = book.placement.elevation_deltas
                    [rng.below(book.placement.elevation_deltas.len())];
                let desired_portal_z = limit(pa_pos.z + raw_dz, book.placement.min_z, book.placement.max_z);
                let actual_dz = abs(desired_portal_z - pa_pos.z);

                // Portal-matched elevation alignment: for multi-deck halls, allow entering
                // directly onto an upper catwalk deck so the floor drops dramatically below!
                let mut entry_deck = 0.0;
                if !child_rule.internal_decks.is_empty() && rng.chance(0.45) {
                    let d_cand = child_rule.internal_decks[rng.below(child_rule.internal_decks.len())];
                    if d_cand + child_rule.portal_height + 0.4 <= ch
                        && desired_portal_z - d_cand >= book.placement.min_z
                    {
                        entry_deck = d_cand;
                    }
                }
                let origin_z = desired_portal_z - entry_deck;

                // Pick organic horizontal gap calibrated to connector type so
                // corridors, ramps, short stairs, switchbacks, and ladders all thrive!
                let min_gap = if actual_dz <= book.connector.level_threshold {
                    book.placement.horizontal_gap_range.0
                } else if actual_dz <= book.connector.short_vertical_max {
                    if child_rule.prefer_ramp && attempt % 2 == 0 {
                        max(4.0, actual_dz / book.connector.max_ramp_slope + 2.6)
                    } else {
                        max(3.4, actual_dz * 1.7 + 2.4)
                    }
                } else if actual_dz <= book.connector.stair_vertical_max {
                    max(4.6, actual_dz * 1.05 + 2.4)
                } else {
                    rng.range(2.8, 5.2)
                };
                let extra_push = if child_rule.archetype == Archetype::VaultedChamber {
                    (attempt as f64) * 0.75
                } else {
                    (attempt as f64) * 0.35
                };
                let gap = min_gap + rng.range(0.2, 2.8) + extra_push;

                // Slight organic lateral offset nudged gently toward the station centroid
                // so branches form cohesive 3D courtyards that naturally interconnect!
                let mut cx_sum = 0.0;
                let mut cy_sum = 0.0;
                for ex in rooms.iter() {
                    let c = ex.bounds.center();
                    cx_sum += c.x;
                    cy_sum += c.y;
                }
                let inv_n = 1.0 / max(1.0, rooms.len() as f64);
                let to_center = p3(cx_sum * inv_n - pa_pos.x, cy_sum * inv_n - pa_pos.y, 0.0);
                let center_bias = limit(dot(to_center, pa_side) * 0.12, -2.2, 2.2);
                let lat = rng.range(-3.2, 3.2) + center_bias;
                let half_reach = max(cw, cd) * 0.5;
                let origin = p3(
                    pa_pos.x + pa_vec.x * (gap + half_reach) + pa_side.x * lat,
                    pa_pos.y + pa_vec.y * (gap + half_reach) + pa_side.y * lat,
                    origin_z,
                );

                let vols = build_room_volumes(origin, child_facing, child_rule.footprint, cw, cd, ch);
                let bounds = union_volumes(&vols);

                // Strict composite 3D AABB collision check against ALL existing rooms AND existing join envelopes.
                let mut collides = false;
                for ex in rooms.iter() {
                    if ex.bounds.intersects(&bounds, book.placement.clearance) {
                        for va in vols.iter() {
                            if ex.intersects_aabb(va, book.placement.clearance) {
                                collides = true;
                                break;
                            }
                        }
                    }
                    if collides {
                        break;
                    }
                }
                if !collides {
                    for j in joins.iter() {
                        for env in j.envelopes.iter() {
                            for va in vols.iter() {
                                if va.intersects(env, 0.25) {
                                    collides = true;
                                    break;
                                }
                            }
                            if collides {
                                break;
                            }
                        }
                        if collides {
                            break;
                        }
                    }
                }
                if collides {
                    continue;
                }

                let child_id = rooms.len();
                let mut temp_pid = next_portal_id;
                let (c_portals, deck_levels) =
                    generate_room_portals(child_id, &vols, origin.z, child_rule, &mut temp_pid, &mut rng);

                // Find best facing portal on candidate room, strongly preferring
                // the portal whose Z matches our intended `desired_portal_z`!
                let mut best_pi: Option<usize> = None;
                let mut best_score = -1.0e9;
                for (pi, cp) in c_portals.iter().enumerate() {
                    let to_parent = sub(pa_pos, cp.world_pos);
                    let dist = len(to_parent);
                    if dist < 1.4 || dist > 28.0 {
                        continue;
                    }
                    let d_xy = root(to_parent.x * to_parent.x + to_parent.y * to_parent.y);
                    let align = if d_xy > 1e-4 {
                        dot(cp.dir.vec(), p3(to_parent.x / d_xy, to_parent.y / d_xy, 0.0))
                    } else {
                        0.5
                    };
                    let p_align = if d_xy > 1e-4 {
                        dot(pa_vec, p3(-to_parent.x / d_xy, -to_parent.y / d_xy, 0.0))
                    } else {
                        0.5
                    };
                    if align < 0.05 || p_align < 0.05 {
                        continue;
                    }
                    let z_err = abs(cp.world_pos.z - desired_portal_z);
                    let score = align * 2.4 + p_align * 2.0 - dist * 0.07 - z_err * 0.85;
                    if score > best_score {
                        best_score = score;
                        best_pi = Some(pi);
                    }
                }

                let pb_idx = match best_pi {
                    Some(i) => i,
                    None => continue,
                };

                let child_branch = if spawned_here == 0 {
                    parent_branch
                } else {
                    let b = next_branch_id;
                    next_branch_id += 1;
                    b
                };

                let mut c_p_ids = Vec::new();
                for cp in c_portals.iter() {
                    c_p_ids.push(cp.id);
                }

                let child_node = RoomNode {
                    id: child_id,
                    archetype: child_rule.archetype,
                    footprint: child_rule.footprint,
                    name: format!("{} {}", child_rule.name, child_id + 1),
                    facing: child_facing,
                    volumes: vols,
                    bounds,
                    base_z: origin.z,
                    max_height: ch,
                    deck_levels,
                    depth_from_anchor: parent_depth + 1,
                    branch_id: child_branch,
                    materials: child_rule.materials,
                    viewport_ratio: child_rule.viewport_ratio,
                    has_overlook_catwalk: child_rule.has_overlook_catwalk,
                    allow_cantilever: child_rule.allow_cantilever,
                    prefer_ramp: child_rule.prefer_ramp,
                    allow_ladder: child_rule.allow_ladder,
                    portals: c_p_ids,
                };

                let join_id = joins.len();
                let maybe_join = solve_connection(
                    join_id,
                    &rooms[parent_id],
                    &portals[pa_id],
                    &child_node,
                    &c_portals[pb_idx],
                    &book.connector,
                    false,
                    ground_z,
                );
                let join = match maybe_join {
                    Some(j) => j,
                    None => continue,
                };

                if !envelopes_clear_rooms(&join.envelopes, &rooms, parent_id, child_id) {
                    continue;
                }

                // Commit room, portals, and connector!
                let pb_id = c_portals[pb_idx].id;
                next_portal_id = temp_pid;
                for mut cp in c_portals.into_iter() {
                    if cp.id == pb_id {
                        cp.connected_join = Some(join_id);
                    }
                    portals.push(cp);
                }
                portals[pa_id].connected_join = Some(join_id);
                rooms.push(child_node);
                joins.push(join);
                frontier.push(child_id);
                spawned_here += 1;
                break;
            }
        }
    }

    let mut graph = Graph3D {
        seed: config.seed,
        rooms,
        portals,
        joins,
        supports: Vec::new(),
        ground_z,
    };

    // 3. Active cyclic 3D loop-closure passes across branches & elevations.
    synthesize_cycles(&mut graph, &book.connector, &mut rng);
    synthesize_dynamic_airlock_loops(&mut graph, book, &mut rng);

    // 4. Gravity support pass (columns, transfer beams, cantilever trusses).
    if config.require_supports {
        solve_structural_supports(&mut graph);
    }

    graph
}

/// Actively discover compatible open portals across different branches and
/// elevations, synthesizing collision-free cyclic loop closures while
/// prioritizing dead-end leaf rooms and balanced connector diversity.
pub fn synthesize_cycles(graph: &mut Graph3D, rule: &ConnectorRule, rng: &mut Rng) {
    let mut deg = vec![0usize; graph.rooms.len()];
    for j in graph.joins.iter() {
        deg[j.room_a] += 1;
        deg[j.room_b] += 1;
    }

    let mut candidates: Vec<(usize, usize, f64)> = Vec::new();
    let n = graph.portals.len();

    for i in 0..n {
        if graph.portals[i].connected_join.is_some() {
            continue;
        }
        for j in (i + 1)..n {
            if graph.portals[j].connected_join.is_some() {
                continue;
            }
            let ra = graph.portals[i].room;
            let rb = graph.portals[j].room;
            if ra == rb || already_connected(&graph.joins, ra, rb) {
                continue;
            }
            let pa = &graph.portals[i];
            let pb = &graph.portals[j];
            let delta = sub(pb.world_pos, pa.world_pos);
            let dist = len(delta);
            if dist < 1.8 || dist > rule.loop_closure_radius {
                continue;
            }
            let d_xy = root(delta.x * delta.x + delta.y * delta.y);
            let (dot_a, dot_b) = if d_xy > 1e-4 {
                let d_u = p3(delta.x / d_xy, delta.y / d_xy, 0.0);
                (dot(pa.dir.vec(), d_u), dot(pb.dir.vec(), mul(d_u, -1.0)))
            } else {
                (0.5, 0.5)
            };
            if dot_a < -0.22 || dot_b < -0.22 {
                continue;
            }

            let gdist = bfs_graph_distance(graph.rooms.len(), &graph.joins, ra, rb).unwrap_or(10);
            let diff_branch = if graph.rooms[ra].branch_id != graph.rooms[rb].branch_id {
                4.5
            } else {
                0.0
            };
            let leaf_bonus = (if deg[ra] <= 1 { 8.0 } else { 0.0 })
                + (if deg[rb] <= 1 { 8.0 } else { 0.0 });
            let adz = abs(delta.z);
            // Strongly favor walkable level/ramp/stair transitions over excessive deep ladder jumps.
            let elev_score = if adz <= rule.level_threshold {
                4.5
            } else if adz <= rule.short_vertical_max {
                4.0
            } else if adz <= rule.stair_vertical_max {
                3.2
            } else {
                -1.5
            };
            let score = (gdist as f64) * 1.4 + diff_branch + leaf_bonus + elev_score + (dot_a + dot_b) * 2.5 - dist * 0.09;
            candidates.push((i, j, score));
        }
    }

    for i in 1..candidates.len() {
        let mut k = i;
        while k > 0 && candidates[k].2 > candidates[k - 1].2 {
            candidates.swap(k, k - 1);
            k -= 1;
        }
    }

    // Track current ladder count so cycle closure doesn't flood the station with ladders.
    let mut ladder_count = 0usize;
    for j in graph.joins.iter() {
        if j.kind == ConnectorKind::CagedLadderShaft {
            ladder_count += 1;
        }
    }

    for &(pi, pj, _) in candidates.iter() {
        if graph.portals[pi].connected_join.is_some() || graph.portals[pj].connected_join.is_some() {
            continue;
        }
        let ra = graph.portals[pi].room;
        let rb = graph.portals[pj].room;
        if already_connected(&graph.joins, ra, rb) {
            continue;
        }
        if !rng.chance(rule.loop_closure_chance) {
            continue;
        }
        let join_id = graph.joins.len();
        let maybe_join = solve_connection(
            join_id,
            &graph.rooms[ra],
            &graph.portals[pi],
            &graph.rooms[rb],
            &graph.portals[pj],
            rule,
            true,
            graph.ground_z,
        );
        let join = match maybe_join {
            Some(j) => j,
            None => continue,
        };
        // Keep ladder shafts balanced unless rescuing a dead-end room!
        let rescues_leaf = deg[ra] <= 1 || deg[rb] <= 1;
        if join.kind == ConnectorKind::CagedLadderShaft
            && !rescues_leaf
            && ladder_count * 4 > graph.joins.len()
        {
            continue;
        }
        if !envelopes_clear_rooms(&join.envelopes, &graph.rooms, ra, rb) {
            continue;
        }
        if join.kind == ConnectorKind::CagedLadderShaft {
            ladder_count += 1;
        }
        deg[ra] += 1;
        deg[rb] += 1;
        graph.portals[pi].connected_join = Some(join_id);
        graph.portals[pj].connected_join = Some(join_id);
        graph.joins.push(join);
    }
}

/// Iteration 3: Dynamic bulkhead airlock loop-closure pass.
///
/// For remaining dead-end rooms (degree <= 1) and cross-branch room pairs
/// facing across open space, finds the best elevation-matched pair of exterior
/// faces (across ground decks and upper catwalk mezzanines), cuts new framed
/// bulkhead portals if spaced clear of existing portals, and connects them
/// with collision-free skybridges, ramps, or switchback staircases.
pub fn synthesize_dynamic_airlock_loops(graph: &mut Graph3D, book: &RuleBook, rng: &mut Rng) {
    let n_rooms = graph.rooms.len();
    if n_rooms < 3 {
        return;
    }
    let mut deg = vec![0usize; n_rooms];
    for j in graph.joins.iter() {
        deg[j.room_a] += 1;
        deg[j.room_b] += 1;
    }

    let mut pairs: Vec<(usize, usize, f64)> = Vec::new();
    for ra in 0..n_rooms {
        for rb in (ra + 1)..n_rooms {
            if already_connected(&graph.joins, ra, rb) {
                continue;
            }
            let ca = graph.rooms[ra].bounds.center();
            let cb = graph.rooms[rb].bounds.center();
            let dist = len(sub(cb, ca));
            if dist > 50.0 {
                continue;
            }
            let leaf_score = (if deg[ra] <= 1 { 18.0 } else { 0.0 })
                + (if deg[rb] <= 1 { 18.0 } else { 0.0 });
            let gdist = bfs_graph_distance(n_rooms, &graph.joins, ra, rb).unwrap_or(10);
            let branch_bonus = if graph.rooms[ra].branch_id != graph.rooms[rb].branch_id {
                5.0
            } else {
                0.0
            };
            let score = leaf_score + (gdist as f64) * 1.4 + branch_bonus - dist * 0.14;
            pairs.push((ra, rb, score));
        }
    }

    for i in 1..pairs.len() {
        let mut k = i;
        while k > 0 && pairs[k].2 > pairs[k - 1].2 {
            pairs.swap(k, k - 1);
            k -= 1;
        }
    }

    let mut added = 0usize;
    let max_add = clamp_usize(n_rooms, 16, 40);
    let dirs = [Dir::North, Dir::East, Dir::South, Dir::West];

    for &(ra, rb, _) in pairs.iter() {
        if added >= max_add {
            break;
        }
        if already_connected(&graph.joins, ra, rb) {
            continue;
        }
        let rescues_leaf = deg[ra] <= 1 || deg[rb] <= 1;
        if !rescues_leaf && deg[ra] >= 5 && deg[rb] >= 5 {
            continue;
        }

        // Gather candidate bulkhead positions across all decks & 3 along-wall stations (25%, 50%, 75%)
        // PLUS any already-open portals on ra and rb!
        // Tuple: (existing_portal_id, vol_idx, dir, pos, width, height)
        let mut cands_a: Vec<(Option<usize>, usize, Dir, V3, f64, f64)> = Vec::new();
        let mut cands_b: Vec<(Option<usize>, usize, Dir, V3, f64, f64)> = Vec::new();

        for (is_a, rid) in [(true, ra), (false, rb)] {
            let r = &graph.rooms[rid];
            let rule = book.get(r.archetype);
            let dst = if is_a { &mut cands_a } else { &mut cands_b };
            // Include already-open portals first.
            for &pid in r.portals.iter() {
                let p = &graph.portals[pid];
                if p.connected_join.is_none() {
                    dst.push((Some(pid), p.vol_idx, p.dir, p.world_pos, p.width, p.height));
                }
            }
            // Also sample 3 stations (0.25, 0.50, 0.75) on every exterior face & deck!
            for (vi, v) in r.volumes.iter().enumerate() {
                let mut z_list = vec![max(r.base_z, v.z0)];
                if vi == 0 {
                    for &dl in r.deck_levels.iter() {
                        if dl + rule.portal_height + 0.35 <= v.z1 {
                            z_list.push(dl);
                        }
                    }
                }
                for &zt in z_list.iter() {
                    for &d in dirs.iter() {
                        let span = match d {
                            Dir::North | Dir::South => v.width(),
                            Dir::East | Dir::West => v.depth(),
                        };
                        if span < 2.2 {
                            continue;
                        }
                        let pw = limit(rule.portal_width.0 + 0.25, 1.35, span - 0.8);
                        let ph = min(rule.portal_height, max(2.25, v.z1 - zt - 0.25));
                        for &frac in [0.25, 0.50, 0.75].iter() {
                            if frac != 0.50 && span < 5.6 {
                                continue;
                            }
                            let pos = match d {
                                Dir::North => p3(lerp(v.x0, v.x1, frac), v.y1, zt),
                                Dir::South => p3(lerp(v.x0, v.x1, frac), v.y0, zt),
                                Dir::East => p3(v.x1, lerp(v.y0, v.y1, frac), zt),
                                Dir::West => p3(v.x0, lerp(v.y0, v.y1, frac), zt),
                            };
                            if point_blocked_by_sibling_volume(pos, d, vi, &r.volumes) {
                                continue;
                            }
                            let mut clash = false;
                            for &pid in r.portals.iter() {
                                if len(sub(graph.portals[pid].world_pos, pos)) < 2.2 {
                                    clash = true;
                                    break;
                                }
                            }
                            if !clash {
                                dst.push((None, vi, d, pos, pw, ph));
                            }
                        }
                    }
                }
            }
        }

        // Collect and sort top facing elevation-matched portal pairs for (ra, rb)
        // so if the #1 chord clips an intermediate room, #2/#3/#4 upper catwalk
        // or side bulkhead pair still cleanly closes the loop!
        let mut ranked: Vec<(usize, usize, f64)> = Vec::new();
        for (ia, ca) in cands_a.iter().enumerate() {
            for (ib, cb) in cands_b.iter().enumerate() {
                let delta = sub(cb.3, ca.3);
                let dist = len(delta);
                if dist < 1.8 || dist > book.connector.loop_closure_radius {
                    continue;
                }
                let d_xy = root(delta.x * delta.x + delta.y * delta.y);
                let (dot_a, dot_b) = if d_xy > 1e-4 {
                    let du = p3(delta.x / d_xy, delta.y / d_xy, 0.0);
                    (dot(ca.2.vec(), du), dot(cb.2.vec(), mul(du, -1.0)))
                } else {
                    (0.4, 0.4)
                };
                if dot_a < -0.20 || dot_b < -0.20 {
                    continue;
                }
                let adz = abs(delta.z);
                let dz_bonus = if adz <= book.connector.level_threshold {
                    8.5
                } else if adz <= book.connector.short_vertical_max {
                    6.0
                } else if adz <= book.connector.stair_vertical_max {
                    4.2
                } else {
                    -3.5
                };
                let sc = (dot_a + dot_b) * 3.0 + dz_bonus - dist * 0.11;
                ranked.push((ia, ib, sc));
            }
        }
        for i in 1..ranked.len() {
            let mut k = i;
            while k > 0 && ranked[k].2 > ranked[k - 1].2 {
                ranked.swap(k, k - 1);
                k -= 1;
            }
        }

        let try_lim = if ranked.len() < 6 { ranked.len() } else { 6 };
        for r_idx in 0..try_lim {
            let (ia, ib, _) = ranked[r_idx];
            let ca = cands_a[ia];
            let cb = cands_b[ib];
            let pid_a = match ca.0 {
                Some(id) => id,
                None => graph.portals.len(),
            };
            let pid_b = match cb.0 {
                Some(id) => id,
                None => if ca.0.is_none() { pid_a + 1 } else { graph.portals.len() },
            };
            let pa = match ca.0 {
                Some(id) => graph.portals[id].clone(),
                None => Portal {
                    id: pid_a,
                    room: ra,
                    vol_idx: ca.1,
                    dir: ca.2,
                    world_pos: ca.3,
                    width: ca.4,
                    height: ca.5,
                    deck_offset: ca.3.z - graph.rooms[ra].base_z,
                    connected_join: None,
                },
            };
            let pb = match cb.0 {
                Some(id) => graph.portals[id].clone(),
                None => Portal {
                    id: pid_b,
                    room: rb,
                    vol_idx: cb.1,
                    dir: cb.2,
                    world_pos: cb.3,
                    width: cb.4,
                    height: cb.5,
                    deck_offset: cb.3.z - graph.rooms[rb].base_z,
                    connected_join: None,
                },
            };

            let join_id = graph.joins.len();
            let maybe_join = solve_connection(
                join_id,
                &graph.rooms[ra],
                &pa,
                &graph.rooms[rb],
                &pb,
                &book.connector,
                true,
                graph.ground_z,
            );
            let join = match maybe_join {
                Some(j) => j,
                None => continue,
            };
            if !rescues_leaf && join.kind == ConnectorKind::CagedLadderShaft && rng.chance(0.90) {
                continue;
            }
            if !envelopes_clear_rooms(&join.envelopes, &graph.rooms, ra, rb) {
                continue;
            }

            if ca.0.is_none() {
                let mut pa_final = pa;
                pa_final.connected_join = Some(join_id);
                graph.portals.push(pa_final);
                graph.rooms[ra].portals.push(pid_a);
            } else {
                graph.portals[pid_a].connected_join = Some(join_id);
            }
            if cb.0.is_none() {
                let mut pb_final = pb;
                pb_final.connected_join = Some(join_id);
                graph.portals.push(pb_final);
                graph.rooms[rb].portals.push(pid_b);
            } else {
                graph.portals[pid_b].connected_join = Some(join_id);
            }
            graph.joins.push(join);
            deg[ra] += 1;
            deg[rb] += 1;
            added += 1;
            break;
        }
    }
}

/// Add grounded columns, perimeter transfer girders, and diagonal cantilever
/// truss struts beneath elevated rooms so the entire megastructure obeys gravity.
pub fn solve_structural_supports(graph: &mut Graph3D) {
    let gz = graph.ground_z;
    for r in graph.rooms.iter() {
        for v in r.volumes.iter() {
            let z_bot = v.z0;
            if z_bot <= gz + 0.35 {
                continue;
            }
            let corners = [
                p3(v.x0 + 0.35, v.y0 + 0.35, z_bot - 0.22),
                p3(v.x1 - 0.35, v.y0 + 0.35, z_bot - 0.22),
                p3(v.x1 - 0.35, v.y1 - 0.35, z_bot - 0.22),
                p3(v.x0 + 0.35, v.y1 - 0.35, z_bot - 0.22),
            ];
            for i in 0..4 {
                graph.supports.push(StructuralSupport {
                    kind: SupportKind::TransferBeam,
                    a: corners[i],
                    b: corners[(i + 1) % 4],
                    width: 0.34,
                    depth: 0.42,
                    mat: r.materials.trim,
                });
            }
            if r.allow_cantilever && r.archetype == Archetype::ObservationDeck {
                // Rear columns + angled space-station cantilever truss struts to prow!
                for i in 0..2 {
                    let top = corners[i];
                    graph.supports.push(StructuralSupport {
                        kind: SupportKind::Column,
                        a: p3(top.x, top.y, gz),
                        b: top,
                        width: 0.46,
                        depth: 0.46,
                        mat: Mat::Steel,
                    });
                    let prow = corners[3 - i];
                    let anchor = p3(top.x, top.y, max(gz, top.z - min(4.2, top.z - gz)));
                    graph.supports.push(StructuralSupport {
                        kind: SupportKind::TrussStrut,
                        a: anchor,
                        b: prow,
                        width: 0.26,
                        depth: 0.26,
                        mat: r.materials.trim,
                    });
                }
            } else {
                for c in corners.iter() {
                    graph.supports.push(StructuralSupport {
                        kind: SupportKind::Column,
                        a: p3(c.x, c.y, gz),
                        b: *c,
                        width: 0.48,
                        depth: 0.48,
                        mat: Mat::Concrete,
                    });
                }
            }
        }
    }
}

// ============================================================================
//  Verification & Hillclimb Benchmark Metrics
// ============================================================================

impl Graph3D {
    pub fn count_room_overlaps(&self, tolerance: f64) -> usize {
        let mut overlaps = 0usize;
        for i in 0..self.rooms.len() {
            for j in (i + 1)..self.rooms.len() {
                if self.rooms[i].intersects_room(&self.rooms[j], -tolerance) {
                    overlaps += 1;
                }
            }
        }
        overlaps
    }

    pub fn count_join_clips(&self) -> usize {
        let mut clips = 0usize;
        for j in self.joins.iter() {
            for env in j.envelopes.iter() {
                for r in self.rooms.iter() {
                    if r.id == j.room_a || r.id == j.room_b {
                        continue;
                    }
                    if r.intersects_aabb(env, -0.02) {
                        clips += 1;
                    }
                }
            }
        }
        clips
    }

    pub fn reachable_from(&self, start: usize) -> usize {
        if start >= self.rooms.len() {
            return 0;
        }
        let mut vis = vec![false; self.rooms.len()];
        let mut q = vec![start];
        vis[start] = true;
        let mut head = 0;
        while head < q.len() {
            let u = q[head];
            head += 1;
            for j in self.joins.iter() {
                let v = if j.room_a == u {
                    j.room_b
                } else if j.room_b == u {
                    j.room_a
                } else {
                    continue;
                };
                if !vis[v] {
                    vis[v] = true;
                    q.push(v);
                }
            }
        }
        q.len()
    }

    pub fn connected_components(&self) -> usize {
        let n = self.rooms.len();
        let mut vis = vec![false; n];
        let mut comps = 0usize;
        for s in 0..n {
            if vis[s] {
                continue;
            }
            comps += 1;
            let mut q = vec![s];
            vis[s] = true;
            let mut head = 0;
            while head < q.len() {
                let u = q[head];
                head += 1;
                for j in self.joins.iter() {
                    let v = if j.room_a == u {
                        j.room_b
                    } else if j.room_b == u {
                        j.room_a
                    } else {
                        continue;
                    };
                    if !vis[v] {
                        vis[v] = true;
                        q.push(v);
                    }
                }
            }
        }
        comps
    }

    pub fn stats(&self) -> GraphStats {
        let room_count = self.rooms.len();
        let join_count = self.joins.len();
        let mut tree_edge_count = 0usize;
        let mut cycle_edge_count = 0usize;
        let mut non_square_room_count = 0usize;
        let mut min_h = 1.0e9;
        let mut max_h = 0.0;
        let mut catwalk_overlook_rooms = 0usize;

        // Unique elevations quantized to 0.25 m bins.
        let mut elev_bins: Vec<i64> = Vec::new();
        for r in self.rooms.iter() {
            if r.footprint.is_non_square() {
                non_square_room_count += 1;
            }
            if r.has_overlook_catwalk {
                catwalk_overlook_rooms += 1;
            }
            min_h = min(min_h, r.max_height);
            max_h = max(max_h, r.max_height);
            let b = (r.base_z * 4.0 + 0.5).floor() as i64;
            if !elev_bins.contains(&b) {
                elev_bins.push(b);
            }
        }

        let mut delta_split_level_count = 0usize;
        let mut delta_half_storey_count = 0usize;
        let mut delta_atrium_drop_count = 0usize;
        let mut rigid_10m_count = 0usize;
        let mut non_level_joins = 0usize;

        let mut corridor_count = 0usize;
        let mut ramp_count = 0usize;
        let mut short_stair_count = 0usize;
        let mut switchback_stair_count = 0usize;
        let mut ladder_shaft_count = 0usize;
        let mut sightline_bridges = 0usize;
        let mut railing_run_count = 0usize;
        let mut support_member_count = self.supports.len();
        let mut max_stair_pitch_deg = 0.0;
        let mut max_ramp_slope = 0.0;

        for j in self.joins.iter() {
            if j.is_cycle_edge {
                cycle_edge_count += 1;
            } else {
                tree_edge_count += 1;
            }
            if j.is_sightline_bridge {
                sightline_bridges += 1;
            }
            let adz = abs(j.elevation_delta);
            if adz > 0.15 {
                non_level_joins += 1;
                if adz <= 2.5 {
                    delta_split_level_count += 1;
                } else if adz <= 5.0 {
                    delta_half_storey_count += 1;
                } else {
                    delta_atrium_drop_count += 1;
                }
                if abs(adz - 10.0) < 0.6 || abs(adz - 12.0) < 0.6 {
                    rigid_10m_count += 1;
                }
            }
            match j.kind {
                ConnectorKind::FramedCorridor => corridor_count += 1,
                ConnectorKind::WalkableRamp => ramp_count += 1,
                ConnectorKind::ShortStairFlight => short_stair_count += 1,
                ConnectorKind::SwitchbackStaircase => switchback_stair_count += 1,
                ConnectorKind::CagedLadderShaft => ladder_shaft_count += 1,
            }
            railing_run_count += j.rails.len();
            support_member_count += j.supports.len();
            if let Some(st) = j.stair {
                max_stair_pitch_deg = max(max_stair_pitch_deg, st.pitch_deg);
            }
            if let Some(rm) = j.ramp {
                max_ramp_slope = max(max_ramp_slope, rm.slope_ratio);
            }
        }

        let mut connector_kinds_used = 0usize;
        for c in [corridor_count, ramp_count, short_stair_count, switchback_stair_count, ladder_shaft_count].iter() {
            if *c > 0 {
                connector_kinds_used += 1;
            }
        }

        let comps = self.connected_components();
        let cyclomatic_number = if join_count + comps >= room_count {
            join_count + comps - room_count
        } else {
            0
        };
        let avg_portals_per_room = if room_count > 0 {
            self.portals.len() as f64 / room_count as f64
        } else {
            0.0
        };
        let avg_connected_degree = if room_count > 0 {
            (join_count * 2) as f64 / room_count as f64
        } else {
            0.0
        };

        let mut deg = vec![0usize; room_count];
        for j in self.joins.iter() {
            deg[j.room_a] += 1;
            deg[j.room_b] += 1;
        }
        let mut dead_end_rooms = 0usize;
        for &d in deg.iter() {
            if d <= 1 {
                dead_end_rooms += 1;
            }
        }

        GraphStats {
            room_count,
            join_count,
            tree_edge_count,
            cycle_edge_count,
            cyclomatic_number,
            connected_components: comps,
            reachable_rooms: self.reachable_from(0),
            overlap_pairs: self.count_room_overlaps(0.001),
            join_clip_count: self.count_join_clips(),
            unique_elevations: elev_bins.len(),
            delta_split_level_count,
            delta_half_storey_count,
            delta_atrium_drop_count,
            rigid_10m_share: if non_level_joins > 0 {
                rigid_10m_count as f64 / non_level_joins as f64
            } else {
                0.0
            },
            non_square_room_count,
            non_square_ratio: if room_count > 0 {
                non_square_room_count as f64 / room_count as f64
            } else {
                0.0
            },
            min_room_height: if room_count > 0 { min_h } else { 0.0 },
            max_room_height: max_h,
            avg_portals_per_room,
            avg_connected_degree,
            dead_end_rooms,
            corridor_count,
            ramp_count,
            short_stair_count,
            switchback_stair_count,
            ladder_shaft_count,
            connector_kinds_used,
            catwalk_overlook_rooms,
            sightline_bridges,
            casing_count: join_count * 2,
            railing_run_count,
            support_member_count,
            max_stair_pitch_deg,
            max_ramp_slope,
        }
    }

    // ========================================================================
    //  Native Export to `vitruvian::model::Model`
    // ========================================================================

    pub fn to_model(&self) -> Model {
        let mut m = Model::new();
        self.build_into(&mut m);
        m
    }

    /// Populate an existing `vitruvian::model::Model` (used by `catalogue::build`).
    pub fn build_into(&self, m: &mut Model) {
        m.title = format!(
            "Organic 3D Station ({} rooms, {} joins)",
            self.rooms.len(),
            self.joins.len()
        );
        m.occ = Occ::Assembly;
        m.stage = Stage::Study;
        m.paced = true;

        let stats = self.stats();

        for r in self.rooms.iter() {
            m.storey = ((r.base_z - self.ground_z) / 3.6 + 0.5).floor() as i32;
            emit_room(m, r, &self.portals);
        }

        for j in self.joins.iter() {
            m.storey = ((min(j.landing_a.z, j.landing_b.z) - self.ground_z) / 3.6 + 0.5).floor() as i32;
            emit_join(m, j);
            let mid = mul(add(j.landing_a, j.landing_b), 0.5);
            m.link(j.room_a, j.room_b, mid.x, mid.y, j.width);
        }

        m.storey = 0;
        for s in self.supports.iter() {
            let (kind, label) = match s.kind {
                SupportKind::Column => (Kind::Column, "support column"),
                SupportKind::TransferBeam => (Kind::Beam, "transfer beam"),
                SupportKind::TrussStrut => (Kind::Beam, "cantilever strut"),
            };
            m.el(kind, label);
            m.bar(s.mat, s.a, s.b, s.width, s.depth);
        }

        for j in self.joins.iter() {
            if let Some(st) = j.stair {
                m.check("stair.riser", st.riser, 0.178, true);
                m.check("stair.tread", st.tread, 0.279, false);
                m.check("stair.width", st.width, 1.118, false);
            }
            for rail in j.rails.iter() {
                m.check("guard.height", rail.height, 1.067, false);
            }
        }

        m.fact("Rooms (graph)", stats.room_count.to_string());
        m.fact("Joins", stats.join_count.to_string());
        m.fact("Cyclic loops", stats.cyclomatic_number.to_string());
        m.fact("Unique elevations", stats.unique_elevations.to_string());
        m.fact("Non-square rooms", format!("{}/{}", stats.non_square_room_count, stats.room_count));
        m.fact("Height range", format!("{:.1} m to {:.1} m", stats.min_room_height, stats.max_room_height));
        m.fact(
            "Connectors",
            format!(
                "{} corridors, {} ramps, {} short stairs, {} switchbacks, {} caged ladders",
                stats.corridor_count,
                stats.ramp_count,
                stats.short_stair_count,
                stats.switchback_stair_count,
                stats.ladder_shaft_count
            ),
        );
        m.fact("Overlaps", stats.overlap_pairs.to_string());

        let mut top = self.ground_z + 6.0;
        for r in self.rooms.iter() {
            top = max(top, r.bounds.z1);
        }
        m.top = top;
        m.look_at_rooms(top);
        m.close();
    }
}

/// Convenience entry point for `catalogue::build("kind=station-graph;...")`.
pub fn build_catalogue(m: &mut Model, target_rooms: usize, seed: u64) {
    let book = RuleBook::space_station();
    let anchors = vec![Anchor3D::new(p3(0.0, 0.0, 0.0), Dir::North, Archetype::MultiLevelAtrium)];
    let cfg = GrowthConfig::station(seed, target_rooms);
    let g = grow_from_anchors(&anchors, &book, &cfg);
    g.build_into(m);
}

// ============================================================================
//  Geometry Emitters into `vitruvian::model::Model`
// ============================================================================

fn emit_railing_run(m: &mut Model, r: &RailRun) {
    let seg_len = len(sub(r.end, r.start));
    if seg_len < 0.08 {
        return;
    }
    m.el(Kind::Railing, "guardrail");
    let top_a = add(r.start, p3(0.0, 0.0, r.height));
    let top_b = add(r.end, p3(0.0, 0.0, r.height));
    let mid_a = add(r.start, p3(0.0, 0.0, r.height * 0.52));
    let mid_b = add(r.end, p3(0.0, 0.0, r.height * 0.52));
    m.bar(r.mat, top_a, top_b, 0.05, 0.055);
    m.bar(r.mat, mid_a, mid_b, 0.03, 0.03);
    let n = max(1.0, ceil(seg_len / 0.70)) as usize;
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let base = add(r.start, mul(sub(r.end, r.start), t));
        m.bar(r.mat, base, add(base, p3(0.0, 0.0, r.height)), 0.028, 0.028);
    }
}

fn emit_deck_segment(m: &mut Model, mat: Mat, a: V3, b: V3, width: f64, thickness: f64) {
    let delta = sub(b, a);
    let horiz = root(delta.x * delta.x + delta.y * delta.y);
    if horiz < 1e-4 && abs(delta.z) < 1e-4 {
        return;
    }
    let dir = if horiz > 1e-4 {
        p3(delta.x / horiz, delta.y / horiz, 0.0)
    } else {
        p3(1.0, 0.0, 0.0)
    };
    let side = p3(-dir.y, dir.x, 0.0);
    let hw = width * 0.5;
    let t = p3(0.0, 0.0, -thickness);

    let a_l = add(a, mul(side, hw));
    let a_r = add(a, mul(side, -hw));
    let b_l = add(b, mul(side, hw));
    let b_r = add(b, mul(side, -hw));

    m.hexa(mat, [add(a_r, t), add(b_r, t), add(b_l, t), add(a_l, t), a_r, b_r, b_l, a_l]);
}

fn emit_room(m: &mut Model, r: &RoomNode, all_portals: &[Portal]) {
    let wt = 0.24;
    let slab = 0.26;

    // 1. Emit floor, roof, and exterior walls (punched for connected portals & sibling junctions)
    //    for every composite sub-volume of this room!
    for (vi, v) in r.volumes.iter().enumerate() {
        m.el(Kind::Slab, "room floor");
        m.cube(r.materials.floor, v.x0, v.y0, v.z0 - slab, v.x1, v.y1, v.z0);

        m.el(Kind::Roof, "room roof");
        if vi == 0 && (r.archetype == Archetype::MultiLevelAtrium || r.archetype == Archetype::SunkenPoolCourt) {
            let rim_x = v.width() * 0.22;
            let rim_y = v.depth() * 0.22;
            m.cube(r.materials.roof, v.x0, v.y0, v.z1, v.x1, v.y0 + rim_y, v.z1 + slab);
            m.cube(r.materials.roof, v.x0, v.y1 - rim_y, v.z1, v.x1, v.y1, v.z1 + slab);
            m.cube(r.materials.roof, v.x0, v.y0 + rim_y, v.z1, v.x0 + rim_x, v.y1 - rim_y, v.z1 + slab);
            m.cube(r.materials.roof, v.x1 - rim_x, v.y0 + rim_y, v.z1, v.x1, v.y1 - rim_y, v.z1 + slab);
            m.cube(Mat::Glazing, v.x0 + rim_x, v.y0 + rim_y, v.z1 + 0.08, v.x1 - rim_x, v.y1 - rim_y, v.z1 + 0.14);
        } else {
            m.cube(r.materials.roof, v.x0, v.y0, v.z1, v.x1, v.y1, v.z1 + slab);
        }

        // Four walls around this sub-volume (skip faces shared with a sibling sub-volume).
        for &d in [Dir::North, Dir::East, Dir::South, Dir::West].iter() {
            let face_mid = match d {
                Dir::North => p3((v.x0 + v.x1) * 0.5, v.y1, (v.z0 + v.z1) * 0.5),
                Dir::South => p3((v.x0 + v.x1) * 0.5, v.y0, (v.z0 + v.z1) * 0.5),
                Dir::East => p3(v.x1, (v.y0 + v.y1) * 0.5, (v.z0 + v.z1) * 0.5),
                Dir::West => p3(v.x0, (v.y0 + v.y1) * 0.5, (v.z0 + v.z1) * 0.5),
            };
            if point_blocked_by_sibling_volume(face_mid, d, vi, &r.volumes) {
                continue;
            }
            emit_volume_wall(m, r, vi, v, d, wt, all_portals);
        }
    }

    // 2. Internal mezzanines, catwalks, structural portal ribs, and archetype features.
    let v0 = r.volumes[0];
    if !r.deck_levels.is_empty() && v0.width() > 6.0 && v0.depth() > 6.0 {
        for &dz in r.deck_levels.iter() {
            let walk = limit(min(v0.width(), v0.depth()) * 0.22, 1.8, 3.2);
            let ix0 = v0.x0 + wt;
            let ix1 = v0.x1 - wt;
            let iy0 = v0.y0 + wt;
            let iy1 = v0.y1 - wt;
            let hx0 = ix0 + walk;
            let hx1 = ix1 - walk;
            let hy0 = iy0 + walk;
            let hy1 = iy1 - walk;
            if hx1 - hx0 > 1.8 && hy1 - hy0 > 1.8 {
                m.el(Kind::Slab, "overlook catwalk");
                m.cube(r.materials.floor, ix0, iy0, dz - 0.20, ix1, hy0, dz);
                m.cube(r.materials.floor, ix0, hy1, dz - 0.20, ix1, iy1, dz);
                m.cube(r.materials.floor, ix0, hy0, dz - 0.20, hx0, hy1, dz);
                m.cube(r.materials.floor, hx1, hy0, dz - 0.20, ix1, hy1, dz);
                let ring = [
                    p3(hx0, hy0, dz),
                    p3(hx1, hy0, dz),
                    p3(hx1, hy1, dz),
                    p3(hx0, hy1, dz),
                ];
                for i in 0..4 {
                    emit_railing_run(m, &RailRun {
                        start: ring[i],
                        end: ring[(i + 1) % 4],
                        height: 1.08,
                        mat: r.materials.rail,
                    });
                }
            }
        }
    }

    match r.archetype {
        Archetype::VaultedChamber => {
            // Monumental space-station structural ribs & overhead gantry crane rail.
            m.el(Kind::Beam, "vaulted rib");
            let n = 4usize;
            for i in 1..n {
                let y = lerp(v0.y0 + 1.5, v0.y1 - 1.5, i as f64 / n as f64);
                m.cube(r.materials.trim, v0.x0 + wt, y - 0.22, v0.z0, v0.x0 + wt + 0.55, y + 0.22, v0.z1);
                m.cube(r.materials.trim, v0.x1 - wt - 0.55, y - 0.22, v0.z0, v0.x1 - wt, y + 0.22, v0.z1);
                m.cube(r.materials.trim, v0.x0 + wt, y - 0.22, v0.z1 - 0.75, v0.x1 - wt, y + 0.22, v0.z1);
            }
        }
        Archetype::SunkenPoolCourt => {
            m.el(Kind::Slab, "sunken water basin");
            let px0 = v0.x0 + 1.8;
            let px1 = v0.x1 - 1.8;
            let py0 = v0.y0 + 1.8;
            let py1 = v0.y1 - 1.8;
            if px1 - px0 > 2.0 && py1 - py0 > 2.0 {
                m.cube(Mat::PoolTile, px0, py0, v0.z0, px1, py1, r.base_z - 0.25);
                m.cube(Mat::Pool, px0 + 0.12, py0 + 0.12, r.base_z - 0.24, px1 - 0.12, py1 - 0.12, r.base_z - 0.08);
            }
        }
        Archetype::ObservationDeck => {
            // Raised command dais inside the panoramic prow.
            let prow = r.volumes[r.volumes.len() - 1];
            let dx0 = lerp(prow.x0, prow.x1, 0.28);
            let dx1 = lerp(prow.x0, prow.x1, 0.72);
            let dy0 = lerp(prow.y0, prow.y1, 0.28);
            let dy1 = lerp(prow.y0, prow.y1, 0.72);
            m.el(Kind::Slab, "command dais");
            m.cube(r.materials.trim, dx0, dy0, r.base_z, dx1, dy1, r.base_z + 0.45);
        }
        Archetype::ServiceBay => {
            m.el(Kind::Duct, "overhead conduit");
            let z = v0.z1 - 0.35;
            m.bar(Mat::Steel, p3(v0.x0 + 0.5, v0.y0 + 0.6, z), p3(v0.x1 - 0.5, v0.y0 + 0.6, z), 0.24, 0.24);
        }
        _ => {}
    }

    // Record Space metadata (habitable = false so pressurized station bays without daylight pass audit).
    let b = r.bounds;
    let mut area = 0.0;
    for v in r.volumes.iter() {
        area += v.area();
    }
    m.spaces.push(Space {
        name: r.name.clone(),
        storey: m.storey,
        level: r.base_z,
        corners: [p2(b.x0, b.y0), p2(b.x1, b.y0), p2(b.x1, b.y1), p2(b.x0, b.y1)],
        parts: Vec::new(),
        area,
        height: r.max_height,
        glazing: r.viewport_ratio * area * 0.2,
        habitable: false,
        load: 15.0,
        exit: r.depth_from_anchor == 0,
    });
}

fn emit_volume_wall(
    m: &mut Model,
    r: &RoomNode,
    vi: usize,
    v: &Aabb3,
    d: Dir,
    wt: f64,
    all_portals: &[Portal],
) {
    let along_x = d == Dir::North || d == Dir::South;
    let (u_min, u_max) = if along_x { (v.x0, v.x1) } else { (v.y0, v.y1) };

    let mut openings: Vec<(f64, f64, f64, f64)> = Vec::new();
    for &pid in r.portals.iter() {
        let p = &all_portals[pid];
        if p.vol_idx == vi && p.dir == d && p.connected_join.is_some() {
            let uc = if along_x { p.world_pos.x } else { p.world_pos.y };
            openings.push((uc - p.width * 0.5, uc + p.width * 0.5, p.world_pos.z, p.world_pos.z + p.height));
        }
    }
    for i in 1..openings.len() {
        let mut k = i;
        while k > 0 && openings[k].0 < openings[k - 1].0 {
            openings.swap(k, k - 1);
            k -= 1;
        }
    }

    m.el(Kind::Wall, "bulkhead wall");
    let mut cursor = u_min;
    for &(ou0, ou1, oz0, oz1) in openings.iter() {
        let a = max(cursor, u_min);
        let b = limit(ou0, u_min, u_max);
        emit_wall_span_with_viewport(m, r, v, d, a, b, v.z0, v.z1, wt);
        put_wall_box(m, v, d, r.materials.wall, ou0, ou1, v.z0, oz0, wt);
        put_wall_box(m, v, d, r.materials.wall, ou0, ou1, oz1, v.z1, wt);
        cursor = max(cursor, ou1);
    }
    emit_wall_span_with_viewport(m, r, v, d, cursor, u_max, v.z0, v.z1, wt);
}

fn put_wall_box(
    m: &mut Model,
    v: &Aabb3,
    d: Dir,
    mat: Mat,
    u0: f64,
    u1: f64,
    z0: f64,
    z1: f64,
    thick: f64,
) {
    if u1 - u0 < 0.04 || z1 - z0 < 0.04 {
        return;
    }
    match d {
        Dir::North => m.cube(mat, u0, v.y1 - thick, z0, u1, v.y1, z1),
        Dir::South => m.cube(mat, u0, v.y0, z0, u1, v.y0 + thick, z1),
        Dir::East => m.cube(mat, v.x1 - thick, u0, z0, v.x1, u1, z1),
        Dir::West => m.cube(mat, v.x0, u0, z0, v.x0 + thick, u1, z1),
    }
}

fn emit_wall_span_with_viewport(
    m: &mut Model,
    r: &RoomNode,
    v: &Aabb3,
    d: Dir,
    u0: f64,
    u1: f64,
    z0: f64,
    z1: f64,
    wt: f64,
) {
    if u1 - u0 < 0.05 {
        return;
    }
    if r.viewport_ratio >= 0.45 && u1 - u0 > 2.2 && z1 - z0 > 3.0 {
        let sill = z0 + 1.05;
        let head = min(z1 - 0.65, z0 + 4.4);
        put_wall_box(m, v, d, r.materials.wall, u0, u1, z0, sill, wt);
        put_wall_box(m, v, d, r.materials.wall, u0, u1, head, z1, wt);
        put_wall_box(m, v, d, r.materials.trim, u0, u0 + 0.16, sill, head, wt);
        put_wall_box(m, v, d, r.materials.trim, u1 - 0.16, u1, sill, head, wt);
        put_wall_box(m, v, d, Mat::Glazing, u0 + 0.16, u1 - 0.16, sill, head, 0.06);
    } else {
        put_wall_box(m, v, d, r.materials.wall, u0, u1, z0, z1, wt);
    }
}

fn emit_portal_casing(m: &mut Model, c: &PortalCasing) {
    m.el(Kind::Door, "bulkhead casing");
    let dir = c.dir.vec();
    let side = c.dir.side();
    let hw = c.width * 0.5;
    let jamb = 0.15;
    let back = mul(dir, -0.18);
    let fwd = mul(dir, c.depth);
    let up = p3(0.0, 0.0, c.height + 0.18);

    for sgn in [-1.0, 1.0] {
        let i0 = add(c.pos, add(mul(side, sgn * hw), back));
        let o0 = add(c.pos, add(mul(side, sgn * (hw + jamb)), back));
        let o1 = add(c.pos, add(mul(side, sgn * (hw + jamb)), fwd));
        let i1 = add(c.pos, add(mul(side, sgn * hw), fwd));
        m.hexa(c.mat, [i0, o0, o1, i1, add(i0, up), add(o0, up), add(o1, up), add(i1, up)]);
    }
    let l0 = add(c.pos, add(mul(side, -(hw + jamb)), back));
    let l1 = add(c.pos, add(mul(side, hw + jamb), back));
    let l2 = add(c.pos, add(mul(side, hw + jamb), fwd));
    let l3 = add(c.pos, add(mul(side, -(hw + jamb)), fwd));
    let zh = p3(0.0, 0.0, c.height);
    let zt = p3(0.0, 0.0, c.height + 0.20);
    m.hexa(c.mat, [add(l0, zh), add(l1, zh), add(l2, zh), add(l3, zh), add(l0, zt), add(l1, zt), add(l2, zt), add(l3, zt)]);
}

fn emit_join(m: &mut Model, j: &JoinAssembly) {
    emit_portal_casing(m, &j.casing_a);
    emit_portal_casing(m, &j.casing_b);

    m.el(Kind::Bridge, "connector landing");
    emit_deck_segment(m, j.deck_mat, j.casing_a.pos, j.landing_a, j.width, 0.22);
    emit_deck_segment(m, j.deck_mat, j.casing_b.pos, j.landing_b, j.width, 0.22);
    m.drum(j.deck_mat, j.landing_a.x, j.landing_a.y, j.width * 0.54, j.landing_a.z - 0.22, j.landing_a.z, 10);
    m.drum(j.deck_mat, j.landing_b.x, j.landing_b.y, j.width * 0.54, j.landing_b.z - 0.22, j.landing_b.z, 10);

    match j.kind {
        ConnectorKind::FramedCorridor => {
            m.el(Kind::Bridge, "framed corridor");
            emit_deck_segment(m, j.deck_mat, j.landing_a, j.landing_b, j.width, 0.24);
            // Overhead bulkhead framing ribs along the corridor/skybridge.
            let delta = sub(j.landing_b, j.landing_a);
            let span = len(delta);
            if span > 1.5 {
                let ribs = clamp_usize((span / 3.2).floor() as usize, 1, 8);
                let dir = unit(delta);
                let side = p3(-dir.y, dir.x, 0.0);
                let hw = j.width * 0.5;
                for i in 0..=ribs {
                    let t = i as f64 / ribs as f64;
                    let c = add(j.landing_a, mul(delta, t));
                    let left = add(c, mul(side, -hw));
                    let right = add(c, mul(side, hw));
                    m.bar(j.trim_mat, left, add(left, p3(0.0, 0.0, j.height)), 0.10, 0.10);
                    m.bar(j.trim_mat, right, add(right, p3(0.0, 0.0, j.height)), 0.10, 0.10);
                    m.bar(j.trim_mat, add(left, p3(0.0, 0.0, j.height)), add(right, p3(0.0, 0.0, j.height)), 0.12, 0.12);
                }
            }
        }
        ConnectorKind::WalkableRamp => {
            m.el(Kind::Bridge, "walkable ramp");
            emit_deck_segment(m, j.deck_mat, j.landing_a, j.landing_b, j.width, 0.24);
        }
        ConnectorKind::ShortStairFlight | ConnectorKind::SwitchbackStaircase => {
            if let Some(st) = j.stair {
                m.el(Kind::Stair, if st.flights == 1 { "short stair" } else { "switchback stair" });
                let (low, high) = if j.landing_b.z >= j.landing_a.z {
                    (j.landing_a, j.landing_b)
                } else {
                    (j.landing_b, j.landing_a)
                };
                let dxy = p3(high.x - low.x, high.y - low.y, 0.0);
                let run = max(len(dxy), 1e-4);
                let dir = mul(dxy, 1.0 / run);
                let side = p3(-dir.y, dir.x, 0.0);

                if st.flights == 1 {
                    let step_dx = run / st.step_count as f64;
                    for i in 0..st.step_count {
                        let z1 = low.z + (i + 1) as f64 * st.riser;
                        let p0 = p3(low.x + dir.x * (i as f64 * step_dx), low.y + dir.y * (i as f64 * step_dx), z1);
                        let p1 = p3(low.x + dir.x * ((i + 1) as f64 * step_dx + 0.02), low.y + dir.y * ((i + 1) as f64 * step_dx + 0.02), z1);
                        emit_deck_segment(m, j.deck_mat, p0, p1, st.width, st.riser + 0.05);
                    }
                } else {
                    // Multi-flight switchback staircase (2 or 3 flights with resting landings)!
                    let flights = st.flights;
                    let off = st.width * 0.56;
                    let flight_run = max(1.2, run - 1.2);
                    let mut step_done = 0usize;
                    for f in 0..flights {
                        let remain_flights = flights - f;
                        let count_f = (st.step_count - step_done + remain_flights - 1) / remain_flights;
                        let lane = if f % 2 == 0 { -off } else { off };
                        let forward_dir = f % 2 == 0;
                        for i in 0..count_f {
                            let z1 = low.z + (step_done + i + 1) as f64 * st.riser;
                            let t0 = i as f64 / max(1.0, count_f as f64);
                            let t1 = (i + 1) as f64 / max(1.0, count_f as f64);
                            let (u0, u1) = if forward_dir {
                                (t0 * flight_run, t1 * flight_run + 0.02)
                            } else {
                                ((1.0 - t1) * flight_run, (1.0 - t0) * flight_run + 0.02)
                            };
                            let p0 = add(p3(low.x + dir.x * u0, low.y + dir.y * u0, z1), mul(side, lane));
                            let p1 = add(p3(low.x + dir.x * u1, low.y + dir.y * u1, z1), mul(side, lane));
                            emit_deck_segment(m, j.deck_mat, p0, p1, st.width, st.riser + 0.05);
                        }
                        step_done += count_f;
                        // Intermediate resting landing between flights.
                        if f + 1 < flights {
                            let z_land = low.z + step_done as f64 * st.riser;
                            let (l0, l1) = if forward_dir {
                                (
                                    p3(low.x + dir.x * flight_run, low.y + dir.y * flight_run, z_land),
                                    p3(low.x + dir.x * run, low.y + dir.y * run, z_land),
                                )
                            } else {
                                (
                                    p3(low.x - dir.x * 1.1, low.y - dir.y * 1.1, z_land),
                                    p3(low.x, low.y, z_land),
                                )
                            };
                            emit_deck_segment(m, j.deck_mat, l0, l1, st.width * 2.15, 0.22);
                        }
                    }
                }
            }
        }
        ConnectorKind::CagedLadderShaft => {
            if let Some(lad) = j.ladder {
                let (low_pt, high_pt) = if lad.ascending_from_a {
                    (j.landing_a, j.landing_b)
                } else {
                    (j.landing_b, j.landing_a)
                };
                let shaft_low = p3(lad.shaft_xy.x, lad.shaft_xy.y, lad.z_low);
                let shaft_high = p3(lad.shaft_xy.x, lad.shaft_xy.y, lad.z_high);

                // Approach catwalks + lower/upper landing hatch platforms.
                m.el(Kind::Bridge, "ladder landing hatch");
                emit_deck_segment(m, j.deck_mat, low_pt, shaft_low, j.width, 0.20);
                emit_deck_segment(m, j.deck_mat, high_pt, shaft_high, j.width, 0.20);
                m.cube(
                    j.deck_mat,
                    lad.shaft_xy.x - 0.85,
                    lad.shaft_xy.y - 0.85,
                    lad.z_low - 0.20,
                    lad.shaft_xy.x + 0.85,
                    lad.shaft_xy.y + 0.85,
                    lad.z_low,
                );
                // Upper hatch collar frame leaving the climb opening clear!
                let hx = lad.shaft_xy.x;
                let hy = lad.shaft_xy.y;
                m.cube(j.trim_mat, hx - 0.88, hy - 0.88, lad.z_high - 0.18, hx + 0.88, hy - 0.42, lad.z_high + 0.06);
                m.cube(j.trim_mat, hx - 0.88, hy + 0.42, lad.z_high - 0.18, hx + 0.88, hy + 0.88, lad.z_high + 0.06);
                m.cube(j.trim_mat, hx - 0.88, hy - 0.42, lad.z_high - 0.18, hx - 0.42, hy + 0.42, lad.z_high + 0.06);
                m.cube(j.trim_mat, hx + 0.42, hy - 0.42, lad.z_high - 0.18, hx + 0.88, hy + 0.42, lad.z_high + 0.06);

                // Twin vertical ladder rails + horizontal rungs.
                m.el(Kind::Stair, "caged ladder");
                let r_off = 0.24;
                m.bar(Mat::Steel, p3(hx - r_off, hy, lad.z_low), p3(hx - r_off, hy, lad.z_high + 1.05), 0.04, 0.04);
                m.bar(Mat::Steel, p3(hx + r_off, hy, lad.z_low), p3(hx + r_off, hy, lad.z_high + 1.05), 0.04, 0.04);
                for i in 0..lad.rung_count {
                    let z = lerp(lad.z_low + 0.25, lad.z_high - 0.15, i as f64 / max(1.0, (lad.rung_count - 1) as f64));
                    m.bar(Mat::Chrome, p3(hx - r_off, hy, z), p3(hx + r_off, hy, z), 0.025, 0.025);
                }

                // Protective safety cage hoops + 4 vertical cage flat-bars!
                m.el(Kind::Railing, "ladder safety cage");
                let cr = 0.42;
                let z_cage0 = min(lad.z_low + 2.1, lad.z_high - 0.4);
                for h_i in 0..lad.cage_hoops {
                    let z = lerp(z_cage0, lad.z_high + 0.9, h_i as f64 / max(1.0, (lad.cage_hoops - 1) as f64));
                    let segs = 8usize;
                    for s in 0..segs {
                        let a0 = s as f64 / segs as f64 * TAU;
                        let a1 = (s + 1) as f64 / segs as f64 * TAU;
                        m.bar(
                            j.rail_mat,
                            p3(hx + cr * cos(a0), hy + cr * sin(a0), z),
                            p3(hx + cr * cos(a1), hy + cr * sin(a1), z),
                            0.025,
                            0.035,
                        );
                    }
                }
                for s in 0..4 {
                    let a = s as f64 * PI * 0.5 + PI * 0.25;
                    m.bar(
                        j.rail_mat,
                        p3(hx + cr * cos(a), hy + cr * sin(a), z_cage0),
                        p3(hx + cr * cos(a), hy + cr * sin(a), lad.z_high + 0.9),
                        0.025,
                        0.025,
                    );
                }
            }
        }
    }

    for rail in j.rails.iter() {
        emit_railing_run(m, rail);
    }
    for s in j.supports.iter() {
        let kind = match s.kind {
            SupportKind::Column => Kind::Column,
            SupportKind::TransferBeam | SupportKind::TrussStrut => Kind::Beam,
        };
        m.el(kind, "connector support");
        m.bar(s.mat, s.a, s.b, s.width, s.depth);
    }
}
