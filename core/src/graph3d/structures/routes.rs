//! Leif Rydenfalk, 2026-12-29 (LEIF-SAYS.md)
//! “make joins plausible so ther are branches and in 3d they join using staircases”

use super::*;
use crate::graph3d::{
    emit_deck_segment, emit_railing_run, emit_span, solve_span, ConnectorKind, ConnectorRule, JoinAssembly,
    MaterialPalette, Portal as Threshold, RailRun, SupportKind,
};
use crate::model::{Kind, Mat};

const ALIGNMENT: f64 = 1e-7;

#[derive(Clone, Debug)]
pub(super) enum Geometry {
    Span(Box<JoinAssembly>),
    Shaft,
    Slide(V3, V3),
}

fn sill(p: Portal) -> Option<Threshold> {
    Some(Threshold {
        id: p.id,
        room: p.structure,
        vol_idx: 0,
        dir: p.facing?,
        world_pos: p.position,
        width: p.width,
        height: p.height,
        deck_offset: 0.,
        connected_join: None,
    })
}

pub(super) fn plan(
    g: &StructureGraph,
    p: Portal,
    q: Portal,
    rule: LinkRule,
    cycle: bool,
) -> Option<StructureLink> {
    let a = g.nodes[p.structure].archetype;
    let b = g.nodes[q.structure].archetype;
    let delta = sub(q.position, p.position);
    let gap = dot(delta, p.normal);
    if p.normal != mul(q.normal, -1.) || gap <= 0. || !len(delta).is_finite() {
        return None;
    }
    let link = |kind, bounds, geometry, slope| {
        if rule.require.is_some_and(|k| k != kind) {
            return None;
        }
        Some(StructureLink {
            id: g.links.len(),
            structures: [p.structure, q.structure],
            portals: [p.id, q.id],
            kind,
            cycle,
            bounds,
            rise: delta.z,
            slope,
            clearance: rule.clearance,
            geometry,
        })
    };
    if p.normal.z != 0. {
        let run = len(p3(delta.x, delta.y, 0.));
        if gap < 1. || (run > ALIGNMENT && (gap < 6. || run < 2.4)) {
            return None;
        }
        let mut bounds = Aabb3::new(
            p.position.x,
            p.position.y,
            p.position.z,
            q.position.x,
            q.position.y,
            q.position.z,
        );
        let half = if run <= ALIGNMENT { 0.9 } else { 1.5 };
        bounds.x0 -= half;
        bounds.x1 += half;
        bounds.y0 -= half;
        bounds.y1 += half;
        return link(LinkKind::CagedLadder, bounds, Geometry::Shaft, 0.);
    }
    let d = p.facing?;
    let lateral = dot(delta, d.side());
    let rise = delta.z.abs();
    let landing = limit(len(delta) * 0.18, 0.95, 1.4);
    let run = len(p3(gap - 2. * landing, lateral, 0.));
    if gap <= 2. * landing + 0.25 {
        return None;
    }

    // A one-way play route only supplements an existing two-way connection.
    if p.kind == PortalKind::SlideChute {
        if !cycle
            || b != Archetype::SunkenCistern
            || delta.z > -1.
            || lateral.abs() > ALIGNMENT
            || !(0.2..=0.8).contains(&(rise / run))
        {
            return None;
        }
        let start = add(p.position, mul(p.normal, landing));
        let end = add(q.position, mul(q.normal, landing));
        let bounds = corridor_box(p.position, q.position, d, 1.05);
        return link(
            LinkKind::SlideChute,
            bounds,
            Geometry::Slide(start, end),
            rise / run,
        );
    }
    if q.kind == PortalKind::SlideChute {
        return None;
    }

    let mut r = ConnectorRule::space_station();
    r.level_threshold = 0.;
    if run >= 1.8 && rise <= run * r.max_ramp_slope {
        r.short_vertical_max = max(r.short_vertical_max, rise);
    }
    let palette = MaterialPalette {
        floor: Mat::FloorStone,
        wall: Mat::Steel,
        trim: Mat::DarkMetal,
        rail: Mat::Steel,
        roof: Mat::Titanium,
        accent: Mat::Amber,
    };
    let service = [a, b].contains(&Archetype::ServiceConduit);
    let mut j = solve_span(
        g.links.len(),
        &sill(p)?,
        &sill(q)?,
        &r,
        cycle,
        min(p.position.z, q.position.z),
        palette,
        Mat::DarkMetal,
        service,
        true,
    )?;
    // These are self-supporting building-to-building spans. Keep the stringers
    // and transfer beams, never drop a station pier through a lower route.
    j.supports.retain(|s| s.kind != SupportKind::Column);
    j.is_sightline_bridge &= !service && ![a, b].contains(&Archetype::Airlock);
    let kind = match j.kind {
        ConnectorKind::FramedCorridor if j.is_sightline_bridge => LinkKind::GlazedSkybridge,
        ConnectorKind::FramedCorridor => LinkKind::BulkheadCorridor,
        ConnectorKind::WalkableRamp => LinkKind::GentleRamp,
        ConnectorKind::ShortStairFlight => LinkKind::GrandStair,
        ConnectorKind::SwitchbackStaircase => LinkKind::DogLegStair,
        ConnectorKind::CagedLadderShaft => LinkKind::CagedLadder,
    };
    let slope = j.ramp.map_or(0., |r| r.slope_ratio);
    let mut bounds = corridor_box(p.position, q.position, d, 1.1);
    for e in &j.envelopes {
        bounds = bounds.union(e);
    }
    // Keep the entire 28 mm post on the connector side of the sill.
    for rail in &mut j.rails {
        for socket in [p, q] {
            if dot(sub(rail.start, socket.position), socket.normal).abs() < ALIGNMENT {
                rail.start = add(rail.start, mul(socket.normal, 0.02));
            }
        }
    }
    // Only the conservative union is used for inter-building admission.
    j.envelopes.clear();
    link(kind, bounds, Geometry::Span(Box::new(j)), slope)
}

/// Fit a solid triangular apron and a matching guard to the outside of an
/// oblique turn. On a dog-leg the receiving platform is narrower than the sill.
fn turn(m: &mut Model, j: &JoinAssembly, at: V3, other: V3, normal: V3) {
    let onward = unit(p3(other.x - at.x, other.y - at.y, 0.));
    let bend = cross(normal, onward).z;
    let width = j.stair.map_or(j.width, |s| s.width);
    for side in [-1., 1.] {
        let edge = |d: V3, w| add(at, mul(p3(-d.y, d.x, 0.), side * w * 0.5));
        let a = edge(normal, j.width);
        let b = edge(onward, width);
        if bend.abs() <= ALIGNMENT {
            if width < j.width {
                guard(m, a, b);
            }
        } else if side * bend < 0. {
            let mut poly = [at, a, b].map(|p| p2(p.x, p.y));
            if bend < 0. {
                poly.swap(1, 2);
            }
            m.el(Kind::Bridge, "turning apron");
            m.prism(j.deck_mat, &poly, at.z - 0.22, at.z);
            guard(m, a, b);
        }
    }
}

fn corridor_box(a: V3, b: V3, d: Dir, half: f64) -> Aabb3 {
    let side = d.side();
    let (x, y) = (side.x.abs() * half, side.y.abs() * half);
    Aabb3::new(
        min(a.x, b.x) - x,
        min(a.y, b.y) - y,
        min(a.z, b.z) - 0.55,
        max(a.x, b.x) + x,
        max(a.y, b.y) + y,
        max(a.z, b.z) + 2.65,
    )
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

pub(super) fn shaft(m: &mut Model, low: V3, high: V3, open_base: bool) {
    let height = high.z - low.z;
    m.el(Kind::Stair, "hatch ladder");
    for y in [-0.26, 0.26] {
        let side = p3(0.65, y, 0.);
        m.bar(Mat::Steel, add(low, side), add(high, side), 0.05, 0.05);
    }
    let count = ceil(height / 0.3) as usize;
    for i in 0..count {
        let rung = add(low, p3(0.65, 0., height * (i as f64 + 0.5) / count as f64));
        m.bar(
            Mat::Chrome,
            sub(rung, p3(0., 0.26, 0.)),
            add(rung, p3(0., 0.26, 0.)),
            0.035,
            0.035,
        );
    }
    let low = if open_base { add(low, p3(0., 0., 2.)) } else { low };
    if high.z - low.z < 0.1 {
        return;
    }
    m.el(Kind::Railing, "hatch safety cage");
    let hoops = ceil((high.z - low.z) / 0.9) as usize;
    for i in 0..=hoops {
        let z = lerp(low.z + 0.05, high.z - 0.05, i as f64 / hoops as f64);
        m.tube(
            Mat::Steel,
            low.x,
            low.y,
            0.69,
            0.73,
            z - 0.025,
            z + 0.025,
            16,
            0.,
            TAU,
        );
    }
    for (x, y) in [(-0.71, 0.), (0., 0.71), (0., -0.71)] {
        let offset = p3(x, y, 0.);
        m.bar(Mat::Steel, add(low, offset), add(high, offset), 0.045, 0.045);
    }
}

fn hatch_link(m: &mut Model, a: V3, b: V3) {
    let (low, high) = if a.z < b.z { (a, b) } else { (b, a) };
    if len(p3(low.x - high.x, low.y - high.y, 0.)) <= ALIGNMENT {
        return shaft(m, low, high, false);
    }
    let mid = (low.z + high.z) * 0.5;
    let u = p3(low.x, low.y, mid);
    let v = p3(high.x, high.y, mid);
    shaft(m, low, u, false);
    shaft(m, v, high, true);
    let dir = unit(sub(v, u));
    let side = p3(-dir.y, dir.x, 0.);
    let point = |x, y| add(u, add(mul(dir, x), mul(side, y)));
    // A three-sided apron leaves the lower ladder well open.
    m.el(Kind::Bridge, "shaft transfer landing");
    emit_deck_segment(m, Mat::Steel, point(-1., 0.), point(-0.76, 0.), 2., 0.2);
    emit_deck_segment(m, Mat::Steel, point(0.76, 0.), add(v, dir), 2., 0.2);
    for sign in [-1., 1.] {
        emit_deck_segment(
            m,
            Mat::Steel,
            point(-0.76, sign * 0.88),
            point(0.76, sign * 0.88),
            0.24,
            0.2,
        );
        guard(m, point(-1., sign), add(add(v, dir), mul(side, sign)));
    }
    for base in [sub(u, dir), add(v, dir)] {
        guard(m, sub(base, side), add(base, side));
    }
}

fn slide(m: &mut Model, p: Portal, q: Portal, start: V3, end: V3) {
    let side = p.facing.unwrap().side();
    for (s, t) in [(p.position, start), (end, q.position)] {
        m.el(Kind::Bridge, "chute apron");
        emit_deck_segment(m, Mat::WetDeck, s, t, 1.8, 0.2);
        for sign in [-1., 1.] {
            let offset = mul(side, sign * 0.9);
            let inset = mul(unit(sub(t, s)), 0.02);
            guard(m, add(add(s, offset), inset), sub(add(t, offset), inset));
        }
    }
    let point = |t| {
        p3(
            lerp(start.x, end.x, t),
            lerp(start.y, end.y, t),
            lerp(start.z, end.z, smooth(t)),
        )
    };
    let count = ceil(len(sub(end, start)) / 0.4) as usize;
    for i in 0..count {
        let a = point(i as f64 / count as f64);
        let b = point((i + 1) as f64 / count as f64);
        m.el(Kind::Bridge, "slide chute");
        emit_deck_segment(m, Mat::Aqua, a, b, 1.8, 0.14);
        m.el(Kind::Railing, "slide sidewall");
        for sign in [-1., 1.] {
            let offset = add(mul(side, sign * 0.84), p3(0., 0., 1.1));
            emit_deck_segment(m, Mat::Lagoon, add(a, offset), add(b, offset), 0.12, 1.1);
        }
    }
}

impl StructureLink {
    pub fn risers(&self) -> usize {
        match &self.geometry {
            Geometry::Span(j) => j.stair.map_or(0, |s| s.step_count),
            _ => 0,
        }
    }
    pub fn guard_height(&self) -> f64 {
        match &self.geometry {
            Geometry::Span(j) => j.rails[0].height,
            Geometry::Shaft => 0.,
            Geometry::Slide(..) => 1.1,
        }
    }

    pub(super) fn emit(&self, m: &mut Model, p: &Portal, q: &Portal) {
        match &self.geometry {
            Geometry::Span(j) => {
                emit_span(m, j, 0.);
                turn(m, j, j.landing_a, j.landing_b, p.normal);
                turn(m, j, j.landing_b, j.landing_a, q.normal);
                if let Some(s) = j.stair {
                    m.check("stair.riser", s.riser, 0.178, true);
                    m.check("stair.tread", s.tread, 0.279, false);
                }
                if let Some(r) = j.ramp {
                    m.check("ramp.slope", r.slope_ratio, 0.125, true);
                }
                m.check("guard.height", j.rails[0].height, 1.067, false);
            }
            Geometry::Shaft => hatch_link(m, p.position, q.position),
            Geometry::Slide(a, b) => slide(m, *p, *q, *a, *b),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connector_mesh_fits_reserved_volume_including_posts_and_landings() {
        let g = StructureGraph::mixed(17, 26).unwrap();
        for link in g.links() {
            let [p, q] = link.portals.map(|id| g.portal(id).unwrap());
            let mut m = Model::new();
            link.emit(&mut m, p, q);
            m.close();
            let b = link.bounds.padded(0.0001);
            assert!(m.triangles() > 0);
            for v in m.bufs.iter().flat_map(|buf| buf.pos.chunks_exact(3)) {
                assert!(
                    (b.x0..=b.x1).contains(&(v[0] as f64))
                        && (b.y0..=b.y1).contains(&(v[1] as f64))
                        && (b.z0..=b.z1).contains(&(v[2] as f64)),
                    "{:?} {} vertex {v:?} outside {b:?}",
                    link.kind,
                    link.id
                );
            }
        }
    }
}
