//! Placing buildings, choosing openings and reserving full 3D routes.
//!
//! Leif Rydenfalk, 2026-12-29 (LEIF-SAYS.md)
//! “any house shoudl bea ble to be linked to any hosue in 3d and rules.”
//! “we need ore control and systems to grow out from indibvidual points”
//! “i dont mean twiting and rotating. thats not what i meant.”
//!
//! Dimensions are metres in Model coordinates (Z up). A portal position is the
//! centre of the sill, or the centre of the opening for a horizontal hatch.
//! IDs are stable for the lifetime of a graph. Failed placements and failed
//! joins leave all IDs, occupancies and reservations untouched.

use super::{Aabb3, Dir};
use crate::math::*;
use crate::model::{Model, Occ, Stage};

mod buildings;
mod routes;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum Archetype {
    Airlock,
    Stairwell,
    Cafeteria,
    Study,
    ServiceConduit,
    ModernVilla,
    TerraceHouse,
    CourtyardHouse,
    OfficeWing,
    ObservatoryDeck,
    PoolHall,
    PlaygroundAtrium,
    CastleKeep,
    StationConcourse,
    HydroponicVault,
    SunkenCistern,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SizeClass {
    Small,
    Medium,
    Monumental,
}

impl Archetype {
    /// Stable Blood IDs. Size describes the default programme, not a limit on resizing.
    pub const ALL: [Self; 16] = [
        Self::Airlock,
        Self::Stairwell,
        Self::Cafeteria,
        Self::Study,
        Self::ServiceConduit,
        Self::ModernVilla,
        Self::TerraceHouse,
        Self::CourtyardHouse,
        Self::OfficeWing,
        Self::ObservatoryDeck,
        Self::PoolHall,
        Self::PlaygroundAtrium,
        Self::CastleKeep,
        Self::StationConcourse,
        Self::HydroponicVault,
        Self::SunkenCistern,
    ];

    pub fn size_class(self) -> SizeClass {
        match self as i32 {
            0..=4 => SizeClass::Small,
            5..=9 => SizeClass::Medium,
            _ => SizeClass::Monumental,
        }
    }

    /// Footprint, deck rise and number of occupied decks above ground.
    fn dimensions(self) -> (f64, f64, f64, usize) {
        use Archetype::*;
        match self {
            Airlock => (4., 5., 3.25, 1),
            Stairwell => (6., 6., 3.5, 2),
            Cafeteria => (8., 7., 3.75, 1),
            Study => (6., 5., 3.25, 1),
            ServiceConduit => (4., 8., 3.25, 1),
            ModernVilla => (18., 14., 3.5, 2),
            TerraceHouse => (10., 17., 3.25, 2),
            CourtyardHouse => (23., 20., 3.75, 2),
            OfficeWing => (28., 14., 3.5, 3),
            ObservatoryDeck => (16., 18., 4.25, 2),
            PoolHall => (42., 28., 5., 2),
            PlaygroundAtrium => (36., 30., 4., 3),
            CastleKeep => (26., 24., 4.5, 4),
            StationConcourse => (70., 34., 6., 2),
            HydroponicVault => (48., 26., 5.25, 2),
            SunkenCistern => (32., 30., 4.75, 1),
        }
    }

    fn style(self) -> &'static str {
        use Archetype::*;
        match self {
            Airlock | ServiceConduit | StationConcourse => "bulkhead",
            Stairwell | OfficeWing => "steel",
            Cafeteria | Study | TerraceHouse => "timber",
            ModernVilla | ObservatoryDeck | HydroponicVault => "glazed",
            CourtyardHouse | CastleKeep => "masonry",
            PoolHall | SunkenCistern => "wet",
            PlaygroundAtrium => "play",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortalKind {
    BasementTunnel,
    GroundDoor,
    MezzanineBalcony,
    UpperTerrace,
    RoofHatch,
    FloorHatch,
    SlideChute,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portal {
    pub id: usize,
    pub structure: usize,
    pub level: usize,
    pub kind: PortalKind,
    pub position: V3,
    pub normal: V3,
    pub width: f64,
    pub height: f64,
    pub style: &'static str,
    pub used: bool,
    facing: Option<Dir>,
}

#[derive(Clone, Debug)]
pub struct StructureNode {
    pub id: usize,
    pub archetype: Archetype,
    pub bounds: Aabb3,
    pub ground: f64,
    pub levels: Vec<f64>,
    pub portals: Vec<Portal>,
}

impl StructureNode {
    pub fn is_exit(&self, p: &Portal) -> bool {
        p.kind == PortalKind::GroundDoor
            && !p.used
            && !self
                .portals
                .iter()
                .any(|q| q.kind == PortalKind::FloorHatch && q.used)
            && self
                .portals
                .iter()
                .find(|q| q.kind == PortalKind::GroundDoor && !q.used)
                .is_some_and(|q| q.id == p.id)
    }

    pub fn socket(&self, face: Dir, level: usize) -> Option<usize> {
        self.portals
            .iter()
            .find(|p| p.facing == Some(face) && p.level == level)
            .map(|p| p.id)
    }

    fn sockets(&mut self, first: usize) {
        let b = self.bounds;
        let c = b.center();
        let top = self.levels.len() - 1;
        let mut push = |level, kind, position, normal, facing: Option<Dir>| {
            self.portals.push(Portal {
                id: first + self.portals.len(),
                structure: self.id,
                level,
                kind,
                position,
                normal,
                width: 1.8,
                height: if facing.is_some() { 2.4 } else { 1.8 },
                style: self.archetype.style(),
                used: false,
                facing,
            });
        };
        use PortalKind::*;
        for (i, &z) in self.levels.iter().enumerate() {
            for face in [Dir::North, Dir::East, Dir::South, Dir::West] {
                let kind = if z < self.ground {
                    BasementTunnel
                } else if z == self.ground {
                    GroundDoor
                } else if self.archetype == Archetype::PlaygroundAtrium && i == top {
                    SlideChute
                } else if i == top && i > 2 {
                    UpperTerrace
                } else {
                    MezzanineBalcony
                };
                let (x, y) = match face {
                    Dir::North => (c.x, b.y1),
                    Dir::East => (b.x1, c.y),
                    Dir::South => (c.x, b.y0),
                    Dir::West => (b.x0, c.y),
                };
                push(i, kind, p3(x, y, z), face.vec(), Some(face));
            }
        }
        push(top, RoofHatch, p3(c.x, c.y, b.z1), p3(0., 0., 1.), None);
        push(0, FloorHatch, p3(c.x, c.y, b.z0), p3(0., 0., -1.), None);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum LinkKind {
    BulkheadCorridor = 0,
    GentleRamp = 1,
    GrandStair = 2,
    DogLegStair = 3,
    CagedLadder = 5,
    GlazedSkybridge = 6,
    SlideChute = 7,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LinkRule {
    /// Require this transition or fail without consuming either portal.
    pub require: Option<LinkKind>,
    /// Extra separation from unrelated structures and existing links.
    pub clearance: f64,
}

#[derive(Clone, Debug)]
pub struct StructureLink {
    pub id: usize,
    pub structures: [usize; 2],
    pub portals: [usize; 2],
    pub kind: LinkKind,
    pub cycle: bool,
    /// Includes the landing guards, enclosing cage, turning space and headroom.
    pub bounds: Aabb3,
    pub rise: f64,
    pub slope: f64,
    pub clearance: f64,
    geometry: routes::Geometry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphError {
    Dimensions,
    UnknownEndpoint,
    SameStructure,
    Occupied,
    Blocked,
    NoRoute,
}

#[derive(Clone, Debug, Default)]
pub struct StructureGraph {
    nodes: Vec<StructureNode>,
    links: Vec<StructureLink>,
    index: Vec<(usize, usize)>,
}

impl StructureGraph {
    pub fn structures(&self) -> &[StructureNode] {
        &self.nodes
    }
    pub fn links(&self) -> &[StructureLink] {
        &self.links
    }
    pub fn portal(&self, id: usize) -> Option<&Portal> {
        let &(n, p) = self.index.get(id)?;
        Some(&self.nodes[n].portals[p])
    }

    /// Place the archetype about the supplied ground-floor centre.
    pub fn place(&mut self, kind: Archetype, centre: V3) -> Result<usize, GraphError> {
        let (w, d, pitch, count) = kind.dimensions();
        let levels: Vec<_> = (-1..=count as i32).map(|i| centre.z + i as f64 * pitch).collect();
        let b = Aabb3::new(
            centre.x - w / 2.,
            centre.y - d / 2.,
            levels[0] - 0.2,
            centre.x + w / 2.,
            centre.y + d / 2.,
            levels[count + 1] + pitch,
        );
        self.place_custom(kind, b, centre.z, levels)
    }

    /// Supply an arbitrary footprint, roof elevation and uneven deck schedule.
    /// The first slab is 200 mm thick. Ground must name an actual occupied level.
    pub fn place_custom(
        &mut self,
        archetype: Archetype,
        bounds: Aabb3,
        ground: f64,
        levels: Vec<f64>,
    ) -> Result<usize, GraphError> {
        let b = bounds;
        if ![
            b.x0,
            b.y0,
            b.z0,
            b.x1,
            b.y1,
            b.z1,
            ground,
            b.width(),
            b.depth(),
            b.height(),
        ]
        .iter()
        // Model stores vertices as f32. Reject coordinates at which even
        // the two faces of a 25 mm ladder rung would round to one point.
        .all(|v| v.is_finite() && (v.abs() + 0.025) as f32 > v.abs() as f32)
            || b.width() < 4.
            || b.depth() < 4.
            || !levels.contains(&ground)
            || levels.iter().any(|z| !z.is_finite())
            || (levels[0] - 0.2 - b.z0).abs() > 1e-7
            || levels.windows(2).any(|p| p[1] - p[0] < 3.2 - 1e-7)
            || b.z1 - levels[levels.len() - 1] < 3.2 - 1e-7
        {
            return Err(GraphError::Dimensions);
        }
        if self.nodes.iter().any(|n| n.bounds.intersects(&b, 0.))
            || self.links.iter().any(|l| l.bounds.intersects(&b, l.clearance))
        {
            return Err(GraphError::Blocked);
        }
        let id = self.nodes.len();
        let mut node = StructureNode {
            id,
            archetype,
            bounds,
            ground,
            levels,
            portals: Vec::new(),
        };
        node.sockets(self.index.len());
        self.index.extend((0..node.portals.len()).map(|i| (id, i)));
        self.nodes.push(node);
        Ok(id)
    }

    /// Search free openings in order of travel cost, with stable ID tie breaks.
    pub fn connect(&mut self, a: usize, b: usize, rule: LinkRule) -> Result<usize, GraphError> {
        let from = self.nodes.get(a).ok_or(GraphError::UnknownEndpoint)?;
        let to = self.nodes.get(b).ok_or(GraphError::UnknownEndpoint)?;
        if a == b {
            return Err(GraphError::SameStructure);
        }
        let mut pairs = Vec::new();
        for p in from.portals.iter().filter(|p| !p.used) {
            for q in to
                .portals
                .iter()
                .filter(|q| !q.used && q.normal == mul(p.normal, -1.))
            {
                let d = sub(q.position, p.position);
                if dot(p.normal, d) <= 0. {
                    continue;
                }
                let cost = len(d)
                    + 2. * d.z.abs()
                    + 0.1 * ((p.position.z - from.ground).abs() + (q.position.z - to.ground).abs());
                pairs.push((cost, p.id, q.id));
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, p, q) in pairs {
            if let Ok(id) = self.link_portals(p, q, rule) {
                return Ok(id);
            }
        }
        Err(GraphError::NoRoute)
    }

    pub fn link_portals(&mut self, a: usize, b: usize, rule: LinkRule) -> Result<usize, GraphError> {
        let p = *self.portal(a).ok_or(GraphError::UnknownEndpoint)?;
        let q = *self.portal(b).ok_or(GraphError::UnknownEndpoint)?;
        if p.structure == q.structure {
            return Err(GraphError::SameStructure);
        }
        if p.used || q.used {
            return Err(GraphError::Occupied);
        }
        if !rule.clearance.is_finite() || rule.clearance < 0. {
            return Err(GraphError::Dimensions);
        }
        let cycle = self.visited(p.structure)[q.structure];
        let link = routes::plan(self, p, q, rule, cycle).ok_or(GraphError::NoRoute)?;
        if self.nodes.iter().any(|n| {
            n.bounds.intersects(
                &link.bounds,
                if link.structures.contains(&n.id) {
                    0.
                } else {
                    rule.clearance
                },
            )
        }) || self.links.iter().any(|l| {
            l.bounds
                .intersects(&link.bounds, max(l.clearance, rule.clearance))
        }) {
            return Err(GraphError::Blocked);
        }
        for id in [a, b] {
            let (n, i) = self.index[id];
            self.nodes[n].portals[i].used = true;
        }
        let id = link.id;
        self.links.push(link);
        Ok(id)
    }

    // Slides supplement the two-way network. Never rely on climbing a chute.
    fn visited(&self, start: usize) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        if start >= seen.len() {
            return seen;
        }
        let mut edges = vec![Vec::new(); self.nodes.len()];
        for e in &self.links {
            if e.kind == LinkKind::SlideChute {
                continue;
            }
            let [a, b] = e.structures;
            edges[a].push(b);
            edges[b].push(a);
        }
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(n) = stack.pop() {
            for &i in &edges[n] {
                if !seen[i] {
                    seen[i] = true;
                    stack.push(i);
                }
            }
        }
        seen
    }

    pub fn reachable_from(&self, start: usize) -> usize {
        self.visited(start).into_iter().filter(|&v| v).count()
    }

    pub fn cycles(&self) -> usize {
        self.links.iter().filter(|l| l.cycle).count()
    }

    pub fn elevations(&self) -> Vec<f64> {
        let mut z: Vec<_> = self.nodes.iter().flat_map(|n| n.levels.iter().copied()).collect();
        z.sort_by(f64::total_cmp);
        z.dedup();
        z
    }

    pub fn build_into(self, m: &mut Model) {
        m.title = format!("Linked architecture ({} structures)", self.nodes.len());
        m.occ = Occ::Assembly;
        m.stage = Stage::Study;
        m.paced = true;
        // A single storey height would be misleading across independent
        // buildings. Rank occupied levels for the plan selector instead.
        let levels = self.elevations();
        let spaces: Vec<_> = self
            .nodes
            .iter()
            .map(|n| buildings::emit(m, n, &levels))
            .collect();
        for l in &self.links {
            let [p, q] = l.portals.map(|id| self.portal(id).unwrap());
            let z = self.nodes[p.structure].levels[p.level];
            m.storey = levels.partition_point(|&v| v < z) as i32;
            l.emit(m, p, q);
            if l.kind != LinkKind::SlideChute {
                m.link(
                    spaces[p.structure][p.level],
                    spaces[q.structure][q.level],
                    p.position.x,
                    p.position.y,
                    p.width,
                );
            }
        }
        if let Some(b) = self
            .nodes
            .iter()
            .map(|n| n.bounds)
            .chain(self.links.iter().map(|l| l.bounds))
            .reduce(|a, b| a.union(&b))
        {
            m.focus = Some([b.x0, b.y0, b.z0, b.x1, b.y1, b.z1]);
            m.top = b.z1;
        }
        m.storey = 0;
        m.fact("Structures", self.nodes.len().to_string());
        m.fact("Links", self.links.len().to_string());
        m.fact("Independent cycles", self.cycles().to_string());
        m.fact("Reachable structures", self.reachable_from(0).to_string());
        m.structure_graph = Some(Box::new(self));
        m.close();
    }

    pub fn to_model(&self) -> Model {
        let mut m = Model::new();
        self.clone().build_into(&mut m);
        m
    }
}

impl StructureGraph {
    /// Grow from a chosen building. Candidates are tried on each facade, then
    /// above the roof. Nothing is published until the new structure is joined.
    pub fn branch(
        &mut self,
        parent: usize,
        kind: Archetype,
        rng: &mut Rng,
        prefer_roof: bool,
    ) -> Result<usize, GraphError> {
        let n = self.nodes.get(parent).ok_or(GraphError::UnknownEndpoint)?;
        let b = n.bounds;
        let c = b.center();
        let base = n.ground;
        let (w, d, pitch, _) = kind.dimensions();
        let first = rng.below(4);
        for i in 0..5 {
            let slot = if prefer_roof { (i + 4) % 5 } else { i };
            let centre = if slot == 4 {
                p3(c.x, c.y, b.z1 + pitch + 0.2 + rng.range(3., 7.))
            } else {
                let face = Dir::North.turn_cw(first + slot);
                let dist = match face {
                    Dir::North | Dir::South => (b.depth() + d) * 0.5,
                    _ => (b.width() + w) * 0.5,
                } + rng.range(9., 21.);
                let offset = add(mul(face.vec(), dist), mul(face.side(), rng.range(-6., 6.)));
                p3(c.x + offset.x, c.y + offset.y, base + rng.range(-6., 7.))
            };
            let Ok(child) = self.place(kind, centre) else {
                continue;
            };
            if self.connect(parent, child, LinkRule::default()).is_ok() {
                return Ok(child);
            }
            let removed = self.nodes.pop().unwrap();
            self.index.truncate(removed.portals[0].id);
        }
        Err(GraphError::NoRoute)
    }

    /// Seed three linked streets from the largest actual footprint in each
    /// bay. First join the streets, then close independent transversals, then
    /// grow freely off their walls and roofs. No random retry can drop a node.
    pub fn mixed(seed: u64, count: usize) -> Result<Self, GraphError> {
        use Archetype::*;
        let mut g = Self::default();
        let mut rng = Rng::new(seed);
        let programme = [
            (ModernVilla, -2.),
            (PoolHall, 0.),
            (Cafeteria, -2.),
            (PlaygroundAtrium, 0.),
            (StationConcourse, 1.),
            (CastleKeep, 5.5),
            (TerraceHouse, -3.),
            (SunkenCistern, -1.5),
            (HydroponicVault, -2.),
            (OfficeWing, -3.25),
            (Airlock, 1.),
            (ServiceConduit, 1.),
        ];
        let mut widths = [0.; 4];
        let mut depths = [0.; 3];
        for (i, (kind, _)) in programme.iter().enumerate() {
            let (w, d, _, _) = kind.dimensions();
            widths[i % 4] = max(widths[i % 4], w);
            depths[i / 4] = max(depths[i / 4], d);
        }
        let mut x = [0.; 4];
        let mut y = [0.; 3];
        for i in 1..4 {
            x[i] = x[i - 1] + (widths[i] + widths[i - 1]) * 0.5 + rng.range(9., 12.);
        }
        for i in 1..3 {
            y[i] = y[i - 1] + (depths[i] + depths[i - 1]) * 0.5 + rng.range(18., 21.);
        }
        for (i, (kind, z)) in programme.into_iter().take(count).enumerate() {
            let id = g.place(kind, p3(x[i % 4], y[i / 4], z))?;
            if i == 0 {
                continue;
            }
            if i % 4 == 0 {
                g.connect(i - 4, id, LinkRule::default())?;
            } else {
                // Villa terrace to pool mezzanine. Other neighbours start at
                // ground so the varying street grades determine the transition.
                let (l, r) = if i == 1 { (3, 2) } else { (1, 1) };
                let a = g.nodes[i - 1].socket(Dir::East, l).unwrap();
                let b = g.nodes[i].socket(Dir::West, r).unwrap();
                g.link_portals(a, b, LinkRule::default())?;
            }
        }
        for i in 4..g.nodes.len() {
            if i % 4 == 0 {
                continue;
            }
            if i == 7 {
                let p = g.nodes[3].socket(Dir::North, 4).unwrap();
                let q = g.nodes[7].socket(Dir::South, 1).unwrap();
                g.link_portals(
                    p,
                    q,
                    LinkRule {
                        require: Some(LinkKind::SlideChute),
                        ..Default::default()
                    },
                )?;
            } else {
                g.connect(i - 4, i, LinkRule::default())?;
            }
        }
        for i in programme.len()..count {
            let kind = match i {
                12 => ObservatoryDeck,
                13 => CourtyardHouse,
                14 => Study,
                15 => Stairwell,
                _ => Archetype::ALL[rng.below(Archetype::ALL.len())],
            };
            let first = if i == 12 { 4 } else { rng.below(i) };
            let mut attached = None;
            for k in 0..i {
                let parent = (first + k) % i;
                if g.branch(parent, kind, &mut rng, i % 5 == 2).is_ok() {
                    attached = Some(parent);
                    break;
                }
            }
            let parent = attached.ok_or(GraphError::NoRoute)?;
            // Search nearby siblings across branches. Rejected shortcuts cost
            // no openings, so later growth still has the same opportunities.
            let here = g.nodes[i].bounds.center();
            let mut candidates: Vec<_> = (0..i)
                .filter(|&j| j != parent)
                .map(|j| (len(sub(here, g.nodes[j].bounds.center())), j))
                .filter(|&(dist, _)| dist < 75.)
                .collect();
            candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, j) in candidates {
                if g.connect(i, j, LinkRule::default()).is_ok() {
                    break;
                }
            }
        }
        Ok(g)
    }
}
