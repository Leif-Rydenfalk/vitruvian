//! Leif Rydenfalk, 2026-12-29 (LEIF-SAYS.md):
//! “it needs to be organic in 3d the actual design and palcement of the rooms”
//!
//! The central crossing serves all four facade sockets. The northeast bay
//! carries vertical circulation, the southwest bay can open through several
//! decks and the other two bays can be separately enclosed rooms.

use super::{routes, Archetype, PortalKind, StructureNode};
use crate::graph3d::{
    emit_deck_ladder, emit_deck_segment, emit_flight, emit_railing_run, put_wall_box, Aabb3, Dir, RailRun,
    StairDetail,
};
use crate::math::{angle, ceil, lerp, p2, p3, smooth, V3};
use crate::model::{Kind, Mat, Model, OUTSIDE};

const WALL: f64 = 0.16;
const SLAB: f64 = 0.20;
type Rect = [f64; 4];

/// Partition a floor into nonoverlapping solid strips. Use the same pieces
/// for the mesh and the net area, including rooms with several openings.
fn subtract(pieces: &mut Vec<Rect>, [a, b, c, d]: Rect) {
    let old = std::mem::take(pieces);
    for [x, y, u, v] in old {
        if a >= u || c <= x || b >= v || d <= y {
            pieces.push([x, y, u, v]);
            continue;
        }
        let (l, r) = (a.max(x), c.min(u));
        pieces.extend(
            [
                [x, y, l, v],
                [r, y, u, v],
                [l, y, r, b.max(y)],
                [l, d.min(v), r, v],
            ]
            .into_iter()
            .filter(|p| p[2] > p[0] && p[3] > p[1]),
        );
    }
}

fn guard(m: &mut Model, start: V3, end: V3) {
    emit_railing_run(
        m,
        &RailRun {
            start,
            end,
            height: 1.1,
            mat: Mat::Steel,
        },
    );
}

/// Perimeter guards, optionally with a gate in either end (low or high X).
fn rim(m: &mut Model, [x, y, u, v]: Rect, z: f64, west: bool, east: bool) {
    for b in [y, v] {
        guard(m, p3(x, b, z), p3(u, b, z));
    }
    for (a, closed) in [(x, west), (u, east)] {
        if closed {
            guard(m, p3(a, y, z), p3(a, v, z));
        }
    }
}

struct Finish {
    wall: Mat,
    floor: Mat,
    frame: Mat,
    roof: Mat,
}

fn finish(kind: Archetype) -> Finish {
    use Archetype::*;
    use Mat::*;
    let (wall, floor, frame, roof) = match kind {
        ModernVilla => (Whitewash, Oak, DarkMetal, Concrete),
        TerraceHouse => (Brick, FloorWood, Whitewash, Slate),
        CourtyardHouse => (Plaster, Mosaic, Oak, ClayTile),
        OfficeWing => (Concrete, Carpet, Chrome, Slate),
        ObservatoryDeck => (Titanium, FloorStone, Bronze, Glazing),
        CastleKeep => (RoughStone, FloorStone, Limestone, Slate),
        PoolHall => (Whitewash, WetDeck, Aqua, Glazing),
        SunkenCistern => (WetStone, WetDeck, Bronze, Stone),
        PlaygroundAtrium => (ShellWhite, Rubber, Citrus, Lagoon),
        HydroponicVault => (Steel, Tile, Olive, Glazing),
        Study | Cafeteria => (Plaster, Oak, Walnut, DarkTimber),
        Airlock | ServiceConduit | Stairwell | StationConcourse => (Steel, Concrete, Amber, Titanium),
    };
    Finish {
        wall,
        floor,
        frame,
        roof,
    }
}

/// Each band terminates at the underside of the deck above. Every connected
/// socket cuts its own band, even if a different level has a closed wall.
fn facade(m: &mut Model, n: &StructureNode, f: &Finish, b: Aabb3, hall: usize, z: f64, top: f64) {
    for dir in [Dir::North, Dir::East, Dir::South, Dir::West] {
        let span = match dir {
            Dir::North | Dir::South => b.x1,
            Dir::East | Dir::West => b.y1 - WALL,
        };
        let panel = |m: &mut Model, mat, a, u, low, high, thickness| {
            put_wall_box(m, &b, dir, mat, a, u, low, high, thickness);
        };
        let door = n
            .portals
            .iter()
            .find(|p| p.normal == dir.vec() && p.position.z == z && (p.used || n.is_exit(p)));
        let (half, head) = door.map_or((0., z), |p| (p.width * 0.5, z + p.height));
        if let Some(p) = door {
            if n.is_exit(p) {
                let c = n.bounds.center();
                m.link(hall, OUTSIDE, p.position.x - c.x, p.position.y - c.y, p.width);
                m.el(Kind::Door, "exterior exit lintel");
            } else {
                m.el(Kind::Door, "portal lintel");
            }
            panel(m, f.frame, -half, half, head, head + 0.12, WALL);
            m.el(Kind::Wall, "spandrel");
            panel(m, f.wall, -half, half, head + 0.12, top, WALL);
        }
        // Split at the door jambs. Window panes replace solid wall material.
        let sill = z + if n.archetype == Archetype::ObservatoryDeck {
            0.35
        } else {
            0.95
        };
        let lintel = (top - 0.38).min(z + 4.2);
        for (lo, hi) in [(-span, -half), (half, span)] {
            m.el(Kind::Wall, "facade bay");
            if z < n.ground || n.archetype == Archetype::ServiceConduit {
                panel(m, f.wall, lo, hi, z, top, WALL);
                continue;
            }
            panel(m, f.wall, lo, hi, z, sill, WALL);
            panel(m, f.wall, lo, hi, lintel, top, WALL);
            let count = ceil((hi - lo) / 3.2) as usize;
            let pitch = (hi - lo) / count as f64;
            let jamb = pitch
                * match n.archetype {
                    Archetype::CastleKeep | Archetype::Airlock => 0.38,
                    Archetype::TerraceHouse | Archetype::Study => 0.22,
                    _ => 0.08,
                };
            m.el(Kind::Window, "framed glazing");
            for i in 0..count {
                let a = lo + i as f64 * pitch;
                let u = a + pitch;
                panel(m, f.frame, a, a + jamb, sill, lintel, WALL);
                panel(m, f.frame, u - jamb, u, sill, lintel, WALL);
                panel(m, Mat::Glass, a + jamb, u - jamb, sill, lintel, 0.05);
            }
        }
    }
}

struct Core {
    hole: Rect,
    stair: bool,
}

impl Core {
    fn fit(n: &StructureNode, x: f64, y: f64) -> Self {
        // Fit the longest flight once so successive landings line up.
        let rise = n.levels.windows(2).map(|p| p[1] - p[0]).fold(0., f64::max);
        let run = ceil(rise / (2. * 0.178)) * 0.28 + 1.2;
        let end = 1.2 + run;
        // A compact stairwell can borrow an unused facade bay, provided
        // every deck keeps the approaches to its occupied sockets clear.
        if n.archetype == Archetype::Stairwell && 2. * x >= run + 1.6 && y >= 3. {
            let a = 1.35 - x;
            for (dir, near, far) in [(Dir::South, -2.8, -0.96), (Dir::North, 0.96, 2.8)] {
                if !n
                    .portals
                    .iter()
                    .any(|p| p.normal == dir.vec() && (p.used || n.is_exit(p)))
                {
                    return Self {
                        hole: [a, near, a + run, far],
                        stair: true,
                    };
                }
            }
        }
        if x >= end + 0.2 && y >= 3.7 {
            Self {
                hole: [1.2, 1.2, end, 3.5],
                stair: true,
            }
        } else {
            Self {
                hole: [x - 1.06, y - 1.06, x - 0.16, y - 0.16],
                stair: false,
            }
        }
    }

    fn connect(&self, m: &mut Model, low: f64, high: f64, last: bool) {
        let [a, b, u, v] = self.hole;
        rim(m, self.hole, high, false, true);
        if !self.stair {
            emit_deck_ladder(m, p3(a + 0.06, (b + v) * 0.5, high), low, false);
            return;
        }
        let mid = (low + high) * 0.5;
        let turn = u - 1.2;
        let count = ceil((mid - low) / 0.178) as usize;
        let st = StairDetail {
            flights: 2,
            step_count: 2 * count,
            riser: (mid - low) / count as f64,
            tread: (turn - a) / count as f64,
            pitch_deg: angle(mid - low, turn - a).to_degrees(),
            width: (v - b) * 0.5,
        };
        m.el(Kind::Slab, "half landing");
        m.cube(Mat::FloorStone, turn, b, mid - SLAB, u, v, mid);
        for (x0, x1, y, z) in [
            (a, turn, b + st.width * 0.5, low),
            (turn, a, v - st.width * 0.5, mid),
        ] {
            m.el(Kind::Stair, "return stair");
            emit_flight(
                m,
                Mat::FloorStone,
                p3(x0, y, z),
                p3(x1, y, z + mid - low),
                st,
                false,
            );
            for edge in [y - 0.5 * st.width, y + 0.5 * st.width] {
                guard(m, p3(x0, edge, z), p3(x1, edge, z + mid - low));
            }
        }
        rim(m, [turn, b, u, v], mid, false, true);
        if last {
            guard(m, p3(a, b, high), p3(a, b + st.width, high));
        }
    }
}

fn hatch(m: &mut Model, n: &StructureNode, roof: bool, pieces: &mut Vec<Rect>) {
    let Some(p) = n.portals.iter().find(|p| {
        p.used
            && if roof {
                p.kind == PortalKind::RoofHatch
            } else {
                p.kind == PortalKind::FloorHatch
            }
    }) else {
        return;
    };
    let h = p.width * 0.5;
    let hole = [-h, -h, h, h];
    subtract(pieces, hole);
    let (z0, z1) = if roof {
        (n.levels[n.levels.len() - 1], n.bounds.z1)
    } else {
        rim(m, hole, n.levels[0], false, true);
        (n.bounds.z0, n.levels[0])
    };
    // Match the external ladder right up to the shared plane, without a
    // floor plug or a rail projecting into the other owner's envelope.
    routes::shaft(m, p3(0., 0., z0), p3(0., 0., z1), roof);
}

/// Two inhabited corner bays meet the hall through separate openings.
/// The access cross stays continuous between opposite exterior doors.
fn suites(m: &mut Model, k: Archetype, hall: usize, floor: &mut Vec<Rect>, z: f64, top: f64, x: f64, y: f64) {
    use Archetype::*;
    let rooms = match k {
        ModernVilla | CourtyardHouse | TerraceHouse => ["bedroom", "dining room"],
        OfficeWing => ["meeting room", "project room"],
        ObservatoryDeck => ["instrument lab", "control room"],
        CastleKeep => ["guardroom", "great chamber"],
        _ => return,
    };
    if x < 4.5 || y < 4.5 {
        return;
    }
    for (i, room) in rooms.into_iter().enumerate() {
        let bounds = if i == 0 {
            [-x, 1.4, -1.4, y]
        } else {
            [1.4, -y, x, -1.4]
        };
        let [a, b, u, v] = bounds;
        let mid = (a + u) * 0.5;
        let door = if i == 0 { b } else { v };
        let end = if i == 0 { u } else { a };
        subtract(floor, bounds);
        let id = m.space(room, a, b, u, v, top - z, 12., false);
        m.link(hall, id, mid, door, 1.1);
        m.el(Kind::Partition, "suite walls");
        m.cube(Mat::Partition, end - 0.05, b, z, end + 0.05, v, top);
        for (l, r, sill) in [
            (a, mid - 0.55, z),
            (mid + 0.55, u, z),
            (mid - 0.55, mid + 0.55, z + 2.2),
        ] {
            m.cube(Mat::Partition, l, door - 0.05, sill, r, door + 0.05, top);
        }
        if room == "bedroom" {
            m.bed(a + 0.2, v - 2.25, z, 1.4);
        } else {
            m.table(mid - 0.8, (b + v) * 0.5 - 0.4, z, 1.6, 0.8, 4);
        }
    }
}

fn play_slide(m: &mut Model, [a, b, u, v]: Rect, levels: &[f64], i: usize) {
    // Alternate lanes to keep successive entrances and run-outs apart.
    // A gate at the west end receives the slide from the floor above.
    let (low, high) = (levels[i - 1], levels[i]);
    let spread = ((v - b) * 0.5 - 0.75).clamp(0., 1.6);
    let lane = |k: usize| (b + v) * 0.5 + if k % 2 == 0 { spread } else { -spread };
    let y = lane(i);
    let last = i + 1 == levels.len();
    rim(m, [a, b, u, v], high, last, false);
    for (x, at) in [(u, y), (a, lane(i + 1))] {
        if x == a && last {
            continue;
        }
        for s in [-1., 1.] {
            guard(
                m,
                p3(x, at + s * 0.65, high),
                p3(x, if s < 0. { b } else { v }, high),
            );
        }
    }
    m.el(Kind::Bridge, "atrium play slide");
    let path = |t| p3(lerp(u, a, t), y, lerp(high, low, smooth(t)));
    for i in 0..24 {
        let (p, q) = (path(i as f64 / 24.), path((i + 1) as f64 / 24.));
        emit_deck_segment(m, Mat::Coral, p, q, 1.3, 0.09);
        for s in [-1., 1.] {
            let cheek = |p: V3| p3(p.x, p.y + s * 0.61, p.z + 0.6);
            emit_deck_segment(m, Mat::Citrus, cheek(p), cheek(q), 0.08, 0.6);
        }
    }
}

fn fit_out(m: &mut Model, kind: Archetype, x: f64, y: f64, z: f64, top: f64) {
    use Archetype::*;
    match kind {
        Study => {
            m.el(Kind::Furniture, "library stacks");
            m.cube(Mat::Walnut, -x, 1.05, z, -x + 0.32, y, z + 2.);
            for i in 0..5 {
                let shelf = z + 0.4 * i as f64;
                m.cube(
                    Mat::Books,
                    -x + 0.32,
                    1.1,
                    shelf + 0.05,
                    -x + 0.35,
                    y - 0.04,
                    shelf + 0.38,
                );
            }
        }
        Cafeteria => {
            m.el(Kind::Furniture, "cafe tables");
            for sign in [-1., 1.] {
                let side = if sign < 0. { -x + 0.1 } else { x - 0.9 };
                if x > 2.2 && y > 3.0 {
                    m.table(side, -y + 0.6, z, 0.8, 0.7, 2);
                } else {
                    m.drum(Mat::Chrome, side + 0.4, -y + 0.4, 0.08, z, z + 0.72, 8);
                    m.drum(Mat::Oak, side + 0.4, -y + 0.4, 0.3, z + 0.72, z + 0.76, 16);
                }
            }
        }
        Airlock => {
            m.el(Kind::Furniture, "pressure interlock");
            m.cube(Mat::DarkMetal, -x, -y, z, -x + 0.4, -1.15, z + 1.6);
            m.cube(Mat::GreenLight, -x + 0.4, -y, z + 1.3, -x + 0.45, -1.15, z + 1.45);
        }
        Stairwell => {
            m.el(Kind::Beam, "landing lights");
            m.cube(Mat::Lamp, -x, 1.1, top - 0.22, -x + 0.16, y, top);
        }
        ServiceConduit => {
            m.el(Kind::Duct, "parallel service mains");
            for i in 0..3 {
                let at = -y + 0.15 + 0.25 * i as f64;
                m.bar(
                    Mat::Chrome,
                    p3(-x, at, top - 0.16),
                    p3(x, at, top - 0.16),
                    0.18,
                    0.18,
                );
            }
        }
        HydroponicVault if x >= 5. && y >= 5. => {
            m.el(Kind::Furniture, "irrigated growing beds");
            for i in 0..((x - 2.) / 1.8) as usize {
                let a = 1.5 + 1.8 * i as f64;
                m.cube(Mat::PoolTile, a, -y + 1., z, a + 1., -1.5, z + 0.7);
                m.cube(
                    Mat::PlantLeaf,
                    a + 0.1,
                    -y + 1.1,
                    z + 0.7,
                    a + 0.9,
                    -1.6,
                    z + 1.05,
                );
            }
        }
        StationConcourse if x >= 5. && y >= 5. => {
            m.el(Kind::Furniture, "departure board");
            m.cube(Mat::SignBlue, 1.5, -y, z + 1.4, x - 1., -y + 0.2, z + 2.9);
            for i in 0..5 {
                let row = z + 1.6 + 0.25 * i as f64;
                m.cube(Mat::Lamp, 1.7, -y + 0.2, row, x - 1.2, -y + 0.22, row + 0.05);
            }
        }
        ObservatoryDeck if x >= 5. && y >= 5. => {
            m.el(Kind::Furniture, "tracking telescope");
            m.drum(Mat::Steel, -3., -3., 0.36, z, z + 1.35, 16);
            m.bar(
                Mat::Titanium,
                p3(-2., -2., z + 0.9),
                p3(-4., -4., z + 2.1),
                0.45,
                0.45,
            );
        }
        _ => {}
    }
}

/// Reserve roof relief inside the envelope. Even the shortest top room
/// keeps its full 2.4 m opening plus space for the lintel.
fn roof(m: &mut Model, n: &StructureNode, f: &Finish, b: Aabb3, z: f64, atrium: Option<Rect>) {
    let (x, y) = (b.x1, b.y1);
    let mut pieces = vec![[-x, -y, x, y]];
    hatch(m, n, true, &mut pieces);
    let active = pieces.len() > 1;
    if let Some(hole @ [a, lo, u, v]) = atrium {
        subtract(&mut pieces, hole);
        if n.archetype != Archetype::CourtyardHouse {
            m.el(Kind::Roof, "atrium rooflight");
            m.cube(Mat::Glazing, a, lo, z - 0.06, u, v, z);
        }
    }
    m.el(Kind::Roof, "roof deck");
    for [a, lo, u, v] in pieces {
        m.cube(f.roof, a, lo, z - SLAB, u, v, z);
    }
    if n.archetype == Archetype::CastleKeep {
        m.el(Kind::Wall, "crenellated parapet");
        for dir in [Dir::North, Dir::South, Dir::East, Dir::West] {
            let span = match dir {
                Dir::North | Dir::South => x,
                _ => y - 0.4,
            };
            let count = ceil(span / 1.1) as usize;
            let step = span * 2. / count as f64;
            put_wall_box(m, &b, dir, f.wall, -span, span, z, z + 0.18, 0.4);
            for i in 0..count {
                let a = -span + step * i as f64;
                put_wall_box(m, &b, dir, f.wall, a, a + 0.56 * step, z + 0.18, b.z1, 0.4);
            }
        }
        if active {
            m.el(Kind::Roof, "hatch curb");
            let mut collar = vec![[-1., -1., 1., 1.]];
            subtract(&mut collar, [-0.9, -0.9, 0.9, 0.9]);
            for [a, lo, u, v] in collar {
                m.cube(Mat::Steel, a, lo, z, u, v, b.z1);
            }
        }
    }
    if n.archetype == Archetype::TerraceHouse {
        m.el(Kind::Roof, "slate gable");
        // A flat strip along the ridge allows a hatch at the roof datum.
        let mut ridge = vec![[-1., -y, 1., y]];
        if active {
            subtract(&mut ridge, [-0.9, -0.9, 0.9, 0.9]);
        }
        for [a, lo, u, v] in ridge {
            m.cube(f.roof, a, lo, z, u, v, b.z1);
        }
        for side in [-1., 1.] {
            emit_deck_segment(
                m,
                f.roof,
                p3(side, 0., b.z1),
                p3(side * x, 0., z + 0.08),
                2. * y,
                0.08,
            );
            for end in [-y, y] {
                let a = p3(side, end, z);
                let b0 = p3(side * x, end, z);
                let c = p3(side, end, b.z1 - 0.08);
                if end * side < 0. {
                    m.tri(f.wall, a, b0, c);
                } else {
                    m.tri(f.wall, a, c, b0);
                }
            }
        }
    }
}

/// Emit within the node envelope. Return the circulation-space IDs in level
/// order so the caller can link each exterior opening at its true elevation.
pub(super) fn emit(m: &mut Model, n: &StructureNode, elevations: &[f64]) -> Vec<usize> {
    use Archetype::*;
    let f = finish(n.archetype);
    let b = n.bounds;
    let c = b.center();
    let frame = m.seat(c.x, c.y, 0., 0);
    let deck = m.deck;
    let (x, y) = (b.width() * 0.5, b.depth() * 0.5);
    let local = Aabb3::new(-x, -y, b.z0, x, y, b.z1);
    let slab = [-x, -y, x, y];
    let room = [-x + WALL, -y + WALL, x - WALL, y - WALL];
    let core = Core::fit(n, x, y);
    let relief = match n.archetype {
        CastleKeep | TerraceHouse => (b.z1 - n.levels[n.levels.len() - 1] - 2.8).min(1.2),
        _ => 0.,
    };
    let eaves = b.z1 - relief;
    let atrium = [-x + 1.85, -y + 1.85, -1.4, -1.4];
    let open = x >= 4.8
        && y >= 4.8
        && matches!(
            n.archetype,
            CourtyardHouse
                | ModernVilla
                | PoolHall
                | PlaygroundAtrium
                | StationConcourse
                | HydroponicVault
                | SunkenCistern
                | CastleKeep
        );
    let base = if n.archetype == SunkenCistern {
        n.levels[0]
    } else {
        n.ground
    };
    let mut halls = Vec::with_capacity(n.levels.len());
    for (i, &z) in n.levels.iter().enumerate() {
        let top = n.levels.get(i + 1).copied().unwrap_or(eaves) - SLAB;
        m.storey = elevations.partition_point(|&v| v < z) as i32;
        m.stand_on(z);
        let hall = m.space(
            &format!("{:?} {} deck {}", n.archetype, n.id, i),
            room[0],
            room[1],
            room[2],
            room[3],
            top - z,
            12.,
            false,
        );
        let mut pieces = vec![slab];
        if i == 0 {
            hatch(m, n, false, &mut pieces);
        } else {
            subtract(&mut pieces, core.hole);
            core.connect(m, n.levels[i - 1], z, i + 1 == n.levels.len());
            let width = (core.hole[3] - core.hole[1]) / if core.stair { 2. } else { 1. };
            m.link(
                halls[i - 1],
                hall,
                core.hole[0],
                core.hole[3] - width * 0.5,
                width,
            );
        }
        halls.push(hall);

        if open && z > base {
            subtract(&mut pieces, atrium);
            if n.archetype == PlaygroundAtrium {
                play_slide(m, atrium, &n.levels, i);
            } else {
                rim(m, atrium, z, true, true);
            }
        }
        m.el(
            Kind::Slab,
            if open && z > base {
                "mezzanine balcony"
            } else {
                "finished floor"
            },
        );
        for &[a, b, u, v] in &pieces {
            m.cube(f.floor, a, b, z - SLAB, u, v, z);
        }
        if open && z == base && matches!(n.archetype, PoolHall | SunkenCistern) {
            let [a, b, u, v] = atrium;
            m.el(Kind::Slab, "tiled reservoir");
            m.cube(Mat::PoolTile, a, b, z, u, v, z + 0.1);
            m.cube(
                Mat::Pool,
                a + 0.15,
                b + 0.15,
                z + 0.1,
                u - 0.15,
                v - 0.15,
                z + 0.65,
            );
            for x in [a, u - 0.15] {
                m.cube(Mat::PoolTile, x, b, z + 0.1, x + 0.15, v, z + 0.7);
            }
            for y in [b, v - 0.15] {
                m.cube(Mat::PoolTile, a + 0.15, y, z + 0.1, u - 0.15, y + 0.15, z + 0.7);
            }
            subtract(&mut pieces, atrium);
        }

        facade(m, n, &f, local, hall, z, top);
        suites(m, n.archetype, hall, &mut pieces, z, top, room[2], room[3]);
        fit_out(m, n.archetype, room[2], room[3], z, top);
        let mut area = 0.;
        let mut parts = Vec::new();
        for [a, b, u, v] in pieces {
            let (a, b, u, v) = (a.max(room[0]), b.max(room[1]), u.min(room[2]), v.min(room[3]));
            if a < u && b < v {
                area += (u - a) * (v - b);
                parts.push(
                    [p2(a, b), p2(u, b), p2(u, v), p2(a, v)]
                        .map(|p| m.world(p))
                        .to_vec(),
                );
            }
        }
        m.spaces[hall].area = area;
        m.spaces[hall].parts = parts;
    }

    roof(m, n, &f, local, eaves, open.then_some(atrium));
    m.frame = frame;
    m.deck = deck;
    halls
}
