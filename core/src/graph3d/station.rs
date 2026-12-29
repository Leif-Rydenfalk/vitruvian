//! Detailed station types. The Dungeon exhaustively matches the original
//! families, and constructs public structs by literal. Keep those shapes intact.

use super::Portal;
use super::{Archetype as Family, ConnectorKind as Link, FootprintKind as Plan};
use super::{JoinAssembly, RoomNode, RoomRule, RuleBook};
use crate::math::{limit, min, p3, V3};
use crate::model::Mat;

/// Wire IDs shared with blood/vitruvian-core.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Archetype {
    Atrium,
    DockingConcourse,
    MezzanineGallery,
    ReactorBay,
    HydroponicVault,
    AirlockHub,
    FloodedCistern,
    ControlDeck,
    CatwalkBridge,
    ServiceConduit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum ConnectorKind {
    BulkheadCorridor,
    GentleRamp,
    GrandStair,
    DogLegStair,
    CatwalkStair,
    CagedLadder,
    Skybridge,
}

/// Compact per-join metadata retained by the viewer without cloning meshes,
/// clearance envelopes, supports or the solver's graph.
#[derive(Clone, Copy, Debug)]
pub struct ConnectorMeta {
    pub rooms: [usize; 2],
    pub kind: ConnectorKind,
    pub cycle: bool,
    pub ends: [V3; 2],
    pub landings: usize,
    pub rail_runs: usize,
    pub rail_height: f64,
    pub hoops: usize,
    pub rungs: usize,
    pub risers: usize,
    pub slope: f64,
}

impl From<&JoinAssembly> for ConnectorMeta {
    fn from(join: &JoinAssembly) -> Self {
        Self {
            rooms: [join.room_a, join.room_b],
            kind: join.station_kind(),
            cycle: join.is_cycle_edge,
            ends: [join.landing_a, join.landing_b],
            landings: join.landing_count(),
            rail_runs: join.rails.len(),
            rail_height: join.rails.first().map_or(0.0, |rail| rail.height),
            hoops: join.ladder.map_or(0, |l| l.cage_hoops),
            rungs: join.ladder.map_or(0, |l| l.rung_count),
            risers: join.stair.map_or(0, |s| s.step_count),
            slope: join.ramp.map_or(0.0, |r| r.slope_ratio),
        }
    }
}

impl JoinAssembly {
    pub fn station_kind(&self) -> ConnectorKind {
        use ConnectorKind::*;
        match self.kind {
            Link::FramedCorridor if self.is_sightline_bridge => Skybridge,
            Link::FramedCorridor => BulkheadCorridor,
            Link::WalkableRamp => GentleRamp,
            Link::ShortStairFlight if self.width <= 1.65 => CatwalkStair,
            Link::ShortStairFlight => GrandStair,
            Link::SwitchbackStaircase => DogLegStair,
            Link::CagedLadderShaft => CagedLadder,
        }
    }

    pub fn landing_count(&self) -> usize {
        2 + self.stair.map_or(0, |s| s.flights.saturating_sub(1))
            + self.ramp.map_or(0, |r| r.rest_landings)
    }
}

impl Archetype {
    pub const ALL: [Self; 10] = [
        Self::Atrium,
        Self::DockingConcourse,
        Self::MezzanineGallery,
        Self::ReactorBay,
        Self::HydroponicVault,
        Self::AirlockHub,
        Self::FloodedCistern,
        Self::ControlDeck,
        Self::CatwalkBridge,
        Self::ServiceConduit,
    ];

    // Distinct family/plan combinations preserve identity through resizing,
    // reorientation, material substitution and renaming by downstream clients.
    fn plan(self) -> (Family, Plan) {
        match self {
            Self::Atrium => (Family::MultiLevelAtrium, Plan::VaultedChamber),
            Self::DockingConcourse => (Family::TShapeJunction, Plan::MultiLevelAtrium),
            Self::MezzanineGallery => (Family::SteppedGallery, Plan::MultiLevelAtrium),
            Self::ReactorBay => (Family::VaultedChamber, Plan::MultiLevelAtrium),
            Self::HydroponicVault => (Family::SunkenPoolCourt, Plan::VaultedChamber),
            Self::AirlockHub => (Family::TShapeJunction, Plan::SteppedHall),
            Self::FloodedCistern => (Family::SunkenPoolCourt, Plan::MultiLevelAtrium),
            Self::ControlDeck => (Family::ObservationDeck, Plan::MultiLevelAtrium),
            Self::CatwalkBridge => (Family::CorridorGallery, Plan::SteppedHall),
            Self::ServiceConduit => (Family::ServiceBay, Plan::LShape),
        }
    }

    fn from_plan(family: Family, plan: Plan) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.plan() == (family, plan))
    }

    pub(super) fn rule(self, book: &RuleBook) -> RoomRule {
        let (family, footprint) = self.plan();
        let base = book.get(family);
        let (name, width_range, depth_range, height_range, internal_decks) = match self {
            Self::Atrium => (
                "vaulted atrium",
                (15., 22.),
                (16., 24.),
                (8., 18.),
                vec![3.5, 7.5, 11.5],
            ),
            Self::DockingConcourse => (
                "docking concourse",
                (12., 17.),
                (17., 25.),
                (6., 12.),
                vec![3., 6.5],
            ),
            Self::MezzanineGallery => (
                "mezzanine gallery",
                (10., 14.),
                (14., 22.),
                (6., 9.),
                vec![2.8],
            ),
            Self::ReactorBay => (
                "reactor bay",
                (14., 20.),
                (14., 21.),
                (12., 18.),
                vec![3.5, 7., 10.5],
            ),
            Self::HydroponicVault => (
                "hydroponic vault",
                (11., 16.),
                (15., 22.),
                (8., 14.),
                vec![3.2, 6.4],
            ),
            Self::AirlockHub => ("airlock hub", (8., 11.), (11., 15.), (3.4, 6.), vec![]),
            Self::FloodedCistern => (
                "flooded cistern",
                (12., 18.),
                (13., 19.),
                (7., 13.),
                vec![3., 6.],
            ),
            Self::ControlDeck => ("control deck", (10., 15.), (10., 14.), (6., 9.), vec![3.]),
            Self::CatwalkBridge => ("catwalk bridge", (5., 7.), (12., 21.), (3.4, 5.), vec![]),
            Self::ServiceConduit => ("service conduit", (6., 8.), (9., 14.), (3., 4.), vec![]),
        };
        let narrow = matches!(self, Self::CatwalkBridge | Self::ServiceConduit);
        let cargo = matches!(self, Self::Atrium | Self::DockingConcourse);
        let mut materials = base.materials;
        materials.accent = match self {
            Self::ReactorBay => Mat::AmberLight,
            Self::HydroponicVault => Mat::PlantLeaf,
            Self::AirlockHub => Mat::GreenLight,
            Self::ControlDeck => Mat::Screen,
            _ => base.materials.accent,
        };
        RoomRule {
            name,
            footprint,
            width_range,
            depth_range,
            height_range,
            materials,
            has_overlook_catwalk: !internal_decks.is_empty() || self == Self::CatwalkBridge,
            portal_count: if internal_decks.is_empty() {
                (4, 6)
            } else {
                (7, 11)
            },
            internal_decks,
            portal_width: if narrow {
                (1.35, 1.6)
            } else if cargo {
                (2.4, 3.2)
            } else {
                (1.8, 2.4)
            },
            portal_height: if narrow { 2.25 } else { 2.4 },
            prefer_ramp: cargo
                || matches!(
                    self,
                    Self::FloodedCistern | Self::HydroponicVault | Self::AirlockHub
                ),
            allow_ladder: true,
            weight: if narrow { 0.85 } else { 1.6 },
            ..base.clone()
        }
    }
}

impl RuleBook {
    pub(super) fn rule_for(&self, room: &RoomNode) -> &RoomRule {
        self.rooms
            .iter()
            .find(|r| r.archetype == room.archetype && r.footprint == room.footprint)
            .unwrap_or_else(|| self.get(room.archetype))
    }

    pub fn station_rule(&self, kind: Archetype) -> Option<&RoomRule> {
        self.rooms.iter().find(|r| r.station_kind() == Some(kind))
    }
}

impl RoomRule {
    pub fn station_kind(&self) -> Option<Archetype> {
        Archetype::from_plan(self.archetype, self.footprint)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SocketKind {
    Floor,
    Mezzanine,
    ShaftHatch,
}

#[derive(Clone, Copy, Debug)]
pub struct Socket {
    pub kind: SocketKind,
    pub position: V3,
    /// Vertical hatches face into the central void, not a compass wall.
    pub portal_id: Option<usize>,
}

impl RoomNode {
    pub fn station_kind(&self) -> Option<Archetype> {
        Archetype::from_plan(self.archetype, self.footprint)
    }

    pub(super) fn walk_width(&self) -> f64 {
        let v = self.volumes[0];
        limit(min(v.width(), v.depth()) * 0.22, 1.8, 3.2)
    }

    pub(super) fn hatch_at(&self, z: f64) -> V3 {
        let v = self.volumes[0];
        p3(v.x0 + 0.24 + self.walk_width(), v.center().y, z)
    }

    pub fn sockets(&self, portals: &[Portal]) -> Vec<Socket> {
        let mut sockets = Vec::new();
        for &id in &self.portals {
            let p = &portals[id];
            sockets.push(Socket {
                kind: if p.deck_offset > 0.0 {
                    SocketKind::Mezzanine
                } else {
                    SocketKind::Floor
                },
                position: p.world_pos,
                portal_id: Some(id),
            });
        }
        if !self.deck_levels.is_empty() {
            for &z in std::iter::once(&self.base_z).chain(&self.deck_levels) {
                sockets.push(Socket {
                    kind: SocketKind::ShaftHatch,
                    position: self.hatch_at(z),
                    portal_id: None,
                });
            }
        }
        sockets
    }
}
