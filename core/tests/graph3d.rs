//! Comprehensive tests and 7-seed hillclimb benchmark for the 3-layer
//! organic 3D megastructure graph engine (`vitruvian::graph3d`).

use vitruvian::catalogue;
use vitruvian::export;
use vitruvian::graph3d::*;
use vitruvian::math::{p3, V3};
use vitruvian::model::MATS;

const BENCH_SEEDS: [u64; 7] = [1, 2, 3, 4, 5, 7, 11];

#[test]
fn seven_seed_organic_station_benchmark() {
    let book = RuleBook::space_station();

    let mut tot_rooms = 0usize;
    let mut tot_joins = 0usize;
    let mut tot_cycles = 0usize;
    let mut tot_elevs = 0usize;
    let mut tot_nonsq = 0usize;
    let mut tot_split = 0usize;
    let mut tot_half = 0usize;
    let mut tot_drop = 0usize;
    let mut tot_corr = 0usize;
    let mut tot_ramp = 0usize;
    let mut tot_short = 0usize;
    let mut tot_swb = 0usize;
    let mut tot_lad = 0usize;
    let mut tot_kinds = 0usize;
    let mut tot_sight = 0usize;
    let mut tot_portals = 0.0;
    let mut tot_deg = 0.0;
    let mut min_h_all = 1.0e9;
    let mut max_h_all = 0.0;
    let mut max_rigid_10m = 0.0;

    let mut tot_dead = 0usize;
    let mut failures: Vec<String> = Vec::new();
    println!("\n=== Vitruvian graph3d 7-seed benchmark ===");
    for &seed in BENCH_SEEDS.iter() {
        let anchors = vec![
            Anchor3D::new(p3(0.0, 0.0, 0.0), Dir::North, Archetype::MultiLevelAtrium),
        ];
        let cfg = GrowthConfig::station(seed, 34);
        let g = grow_from_anchors(&anchors, &book, &cfg);
        let s = g.stats();

        println!(
            "seed={:>2} | rooms={:>2} joins={:>2} cycles={:>2} dead={:>2} reach={}/{} ovlp={} clip={} | elevs={:>2} dZ(split={} half={} drop={}) 10m={:.0}% | nonsq={:>2}/{} ({:.0}%) H={:.1}..{:.1}m | deg={:.2} port/rm={:.2} sight={} | conn(C={} R={} S={} Sw={} L={} kinds={})",
            seed,
            s.room_count,
            s.join_count,
            s.cyclomatic_number,
            s.dead_end_rooms,
            s.reachable_rooms,
            s.room_count,
            s.overlap_pairs,
            s.join_clip_count,
            s.unique_elevations,
            s.delta_split_level_count,
            s.delta_half_storey_count,
            s.delta_atrium_drop_count,
            s.rigid_10m_share * 100.0,
            s.non_square_room_count,
            s.room_count,
            s.non_square_ratio * 100.0,
            s.min_room_height,
            s.max_room_height,
            s.avg_connected_degree,
            s.avg_portals_per_room,
            s.sightline_bridges,
            s.corridor_count,
            s.ramp_count,
            s.short_stair_count,
            s.switchback_stair_count,
            s.ladder_shaft_count,
            s.connector_kinds_used,
        );
        tot_dead += s.dead_end_rooms;

        if s.overlap_pairs != 0 { failures.push(format!("seed {seed}: {} overlaps", s.overlap_pairs)); }
        if s.join_clip_count != 0 { failures.push(format!("seed {seed}: {} join clips", s.join_clip_count)); }
        if s.reachable_rooms != s.room_count { failures.push(format!("seed {seed}: reach {}/{}", s.reachable_rooms, s.room_count)); }
        if s.connected_components != 1 { failures.push(format!("seed {seed}: {} components", s.connected_components)); }
        if s.room_count < 28 { failures.push(format!("seed {seed}: only {} rooms", s.room_count)); }
        if s.unique_elevations < 15 { failures.push(format!("seed {seed}: only {} unique elevations", s.unique_elevations)); }
        if s.non_square_ratio < 0.78 { failures.push(format!("seed {seed}: non_square {:.1}% < 78%", s.non_square_ratio * 100.0)); }
        if s.max_stair_pitch_deg > 35.0 { failures.push(format!("seed {seed}: stair pitch {:.1}", s.max_stair_pitch_deg)); }
        if s.max_ramp_slope > 0.14 { failures.push(format!("seed {seed}: ramp slope {:.3}", s.max_ramp_slope)); }
        if s.connector_kinds_used < 5 { failures.push(format!("seed {seed}: only {}/5 connector kinds", s.connector_kinds_used)); }
        if s.cyclomatic_number < 15 { failures.push(format!("seed {seed}: only {} cycles", s.cyclomatic_number)); }
        if s.dead_end_rooms > 5 { failures.push(format!("seed {seed}: {} dead-end rooms > 5", s.dead_end_rooms)); }
        if s.max_room_height < 24.0 { failures.push(format!("seed {seed}: max height {:.1}m < 24m", s.max_room_height)); }
        if s.rigid_10m_share > 0.12 { failures.push(format!("seed {seed}: rigid 10m share {:.0}% > 12%", s.rigid_10m_share * 100.0)); }

        tot_rooms += s.room_count;
        tot_joins += s.join_count;
        tot_cycles += s.cyclomatic_number;
        tot_elevs += s.unique_elevations;
        tot_nonsq += s.non_square_room_count;
        tot_split += s.delta_split_level_count;
        tot_half += s.delta_half_storey_count;
        tot_drop += s.delta_atrium_drop_count;
        tot_corr += s.corridor_count;
        tot_ramp += s.ramp_count;
        tot_short += s.short_stair_count;
        tot_swb += s.switchback_stair_count;
        tot_lad += s.ladder_shaft_count;
        tot_kinds += s.connector_kinds_used;
        tot_sight += s.sightline_bridges;
        tot_portals += s.avg_portals_per_room;
        tot_deg += s.avg_connected_degree;
        if s.min_room_height < min_h_all { min_h_all = s.min_room_height; }
        if s.max_room_height > max_h_all { max_h_all = s.max_room_height; }
        if s.rigid_10m_share > max_rigid_10m { max_rigid_10m = s.rigid_10m_share; }
    }

    let n = BENCH_SEEDS.len() as f64;
    println!(
        "MEAN | rooms={:.1} joins={:.1} cycles={:.1} dead={:.1} elevs={:.1} nonsq={:.1}% H={:.1}..{:.1}m deg={:.2} port/rm={:.2} sight={:.1} | dZ(split={:.1} half={:.1} drop={:.1}) max10m={:.0}% | conn(C={:.1} R={:.1} S={:.1} Sw={:.1} L={:.1} kinds={:.2}/5)",
        tot_rooms as f64 / n,
        tot_joins as f64 / n,
        tot_cycles as f64 / n,
        tot_dead as f64 / n,
        tot_elevs as f64 / n,
        (tot_nonsq as f64 / tot_rooms as f64) * 100.0,
        min_h_all,
        max_h_all,
        tot_deg / n,
        tot_portals / n,
        tot_sight as f64 / n,
        tot_split as f64 / n,
        tot_half as f64 / n,
        tot_drop as f64 / n,
        max_rigid_10m * 100.0,
        tot_corr as f64 / n,
        tot_ramp as f64 / n,
        tot_short as f64 / n,
        tot_swb as f64 / n,
        tot_lad as f64 / n,
        tot_kinds as f64 / n,
    );
    assert!(tot_dead as f64 / n <= 3.0, "mean dead-end rooms {:.2} > 3.0", tot_dead as f64 / n);
    assert!(tot_cycles as f64 / n >= 20.0, "mean cycles {:.2} < 20.0", tot_cycles as f64 / n);
    assert!(failures.is_empty(), "benchmark targets not yet met:\n{}", failures.join("\n"));
}

#[test]
fn deterministic_seed_repeatability_and_catalogue_preset() {
    for seed in [1u64, 4, 11] {
        let req = format!("kind=station-graph;rooms=24;seed={seed}");
        let m1 = catalogue::build(&catalogue::parse(&req)).expect("station-graph 1");
        let m2 = catalogue::build(&catalogue::parse(&req)).expect("station-graph 2");
        assert_eq!(export::fingerprint(&m1), export::fingerprint(&m2));
        assert!(m1.triangles() > 500);
        assert_eq!(m1.bufs.len(), MATS.len());
        for (i, b) in m1.bufs.iter().enumerate() {
            assert_eq!(b.pos.len() % 9, 0);
            assert!(b.pos.iter().all(|v| v.is_finite() && v.abs() < 5000.0));
            let owned: usize = m1.elems.iter().flat_map(|e| &e.ranges).filter(|r| r.mat == i).map(|r| r.count).sum();
            assert_eq!(owned, b.pos.len() / 3);
        }
        for c in m1.checks.iter() {
            assert_eq!(c.failed, 0, "seed {seed} broke rule {} at {}", c.rule, c.worst);
        }
    }
}

#[test]
fn connector_rule_covers_all_five_plausible_vertical_transitions() {
    let book = RuleBook::space_station();
    let cr = &book.connector;
    let r_a_rule = book.get(Archetype::MultiLevelAtrium);
    let r_b_rule = book.get(Archetype::SteppedGallery);

    let make_room = |id: usize, x: f64, y: f64, z: f64, rule: &RoomRule| -> RoomNode {
        let vols = vec![Aabb3::new(x - 4.0, y - 4.0, z, x + 4.0, y + 4.0, z + 6.0)];
        RoomNode {
            id,
            archetype: rule.archetype,
            footprint: rule.footprint,
            name: format!("r{id}"),
            facing: Dir::North,
            bounds: vols[0],
            volumes: vols,
            base_z: z,
            max_height: 6.0,
            deck_levels: vec![],
            depth_from_anchor: id,
            branch_id: 0,
            materials: rule.materials,
            viewport_ratio: 0.5,
            has_overlook_catwalk: true,
            allow_cantilever: false,
            prefer_ramp: rule.prefer_ramp,
            allow_ladder: rule.allow_ladder,
            portals: vec![id],
        }
    };

    let make_portal = |id: usize, room: usize, dir: Dir, pos: V3| -> Portal {
        Portal { id, room, vol_idx: 0, dir, world_pos: pos, width: 2.0, height: 2.5, deck_offset: 0.0, connected_join: None }
    };

    // 1. Level corridor (dz = 0)
    let ra = make_room(0, 0.0, 0.0, 0.0, r_a_rule);
    let rb = make_room(1, 14.0, 0.0, 0.0, r_b_rule);
    let j_corr = solve_connection(0, &ra, &make_portal(0, 0, Dir::East, p3(4.0, 0.0, 0.0)), &rb, &make_portal(1, 1, Dir::West, p3(10.0, 0.0, 0.0)), cr, false, 0.0).unwrap();
    assert_eq!(j_corr.kind, ConnectorKind::FramedCorridor);

    // 2. Walkable ramp (dz = 1.5m over long run)
    let rb_ramp = make_room(1, 24.0, 0.0, 1.5, r_b_rule);
    let j_ramp = solve_connection(1, &ra, &make_portal(0, 0, Dir::East, p3(4.0, 0.0, 0.0)), &rb_ramp, &make_portal(1, 1, Dir::West, p3(20.0, 0.0, 1.5)), cr, false, 0.0).unwrap();
    assert_eq!(j_ramp.kind, ConnectorKind::WalkableRamp);
    assert!(j_ramp.ramp.unwrap().slope_ratio <= 0.125);

    // 3. Short stair flight (dz = 2.0m over compact 6m span)
    let rb_short = make_room(1, 14.0, 0.0, 2.0, r_b_rule);
    let j_short = solve_connection(2, &ra, &make_portal(0, 0, Dir::East, p3(4.0, 0.0, 0.0)), &rb_short, &make_portal(1, 1, Dir::West, p3(10.0, 0.0, 2.0)), cr, false, 0.0).unwrap();
    assert_eq!(j_short.kind, ConnectorKind::ShortStairFlight);
    assert!(j_short.stair.unwrap().riser <= 0.178);
    assert!(j_short.stair.unwrap().tread >= 0.279);

    // 4. Switchback staircase (dz = 4.8m over 8m span)
    let rb_sw = make_room(1, 16.0, 0.0, 4.8, r_b_rule);
    let j_sw = solve_connection(3, &ra, &make_portal(0, 0, Dir::East, p3(4.0, 0.0, 0.0)), &rb_sw, &make_portal(1, 1, Dir::West, p3(12.0, 0.0, 4.8)), cr, false, 0.0).unwrap();
    assert_eq!(j_sw.kind, ConnectorKind::SwitchbackStaircase);
    assert_eq!(j_sw.stair.unwrap().flights, 2);

    // 5. Caged vertical ladder shaft (dz = 8.2m)
    let rb_lad = make_room(1, 13.0, 0.0, 8.2, r_b_rule);
    let j_lad = solve_connection(4, &ra, &make_portal(0, 0, Dir::East, p3(4.0, 0.0, 0.0)), &rb_lad, &make_portal(1, 1, Dir::West, p3(9.0, 0.0, 8.2)), cr, true, 0.0).unwrap();
    assert_eq!(j_lad.kind, ConnectorKind::CagedLadderShaft);
    let lad = j_lad.ladder.unwrap();
    assert!(lad.rung_count >= 25);
    assert!(lad.cage_hoops >= 5);
    assert!(lad.has_landing_hatches);
}

#[test]
fn multi_anchor_growth_merges_into_cyclic_plumb_megastructure() {
    let book = RuleBook::space_station();
    let anchors = vec![
        Anchor3D::new(p3(0.0, 0.0, 0.0), Dir::North, Archetype::MultiLevelAtrium),
        Anchor3D::new(p3(36.0, 6.0, 3.6), Dir::West, Archetype::VaultedChamber),
    ];
    let cfg = GrowthConfig::station(9, 40);
    let g = grow_from_anchors(&anchors, &book, &cfg);
    let s = g.stats();

    assert_eq!(s.overlap_pairs, 0);
    assert_eq!(s.join_clip_count, 0);
    assert_eq!(s.connected_components, 1, "two anchors must merge into one connected cyclic megastructure");
    assert_eq!(s.reachable_rooms, s.room_count);
    assert!(s.cyclomatic_number >= 16);
    assert!(s.non_square_ratio >= 0.78);
    assert!(s.max_room_height >= 24.0);
    assert_eq!(s.connector_kinds_used, 5);

    // Verify every room sub-volume is strictly plumb and level with positive dimensions.
    for r in g.rooms.iter() {
        assert!(!r.volumes.is_empty());
        for v in r.volumes.iter() {
            assert!(v.width() > 2.0 && v.depth() > 2.0 && v.height() >= 3.0);
        }
    }
}

fn station_graph(seed: u64, rooms: usize) -> Graph3D {
    let anchor = Anchor3D::new(p3(0., 0., 0.), Dir::North, Archetype::MultiLevelAtrium);
    grow_from_anchors(
        &[anchor],
        &RuleBook::space_station(),
        &GrowthConfig::station(seed, rooms),
    )
}

#[test]
fn station_presets_have_real_decks_hatches_and_stable_families() {
    use station::{Archetype as Detail, SocketKind};

    for (id, kind) in Detail::ALL.into_iter().enumerate() {
        let mut book = RuleBook::space_station();
        let rule = book.station_rule(kind).unwrap().clone();
        assert_eq!(kind as usize, id);
        assert!(rule.height_range.0 >= 3. && rule.height_range.1 <= 18.);
        assert!(rule.height_range.0 < rule.height_range.1);
        // Select this exact profile through the original custom rulebook API.
        book.rooms = vec![rule.clone()];
        let anchor = Anchor3D::new(p3(3., -2., 1.5), Dir::East, rule.archetype);
        let config = GrowthConfig {
            max_rooms: 1,
            ..GrowthConfig::station(71, 6)
        };
        let g = grow_from_anchors(&[anchor], &book, &config);
        let room = &g.rooms[0];
        assert_eq!(room.station_kind(), Some(kind));
        assert!(room.max_height >= rule.height_range.0 && room.max_height <= rule.height_range.1);
        let sockets = room.sockets(&g.portals);
        assert!(sockets.iter().any(|s| s.kind == SocketKind::Floor));
        if !rule.internal_decks.is_empty() {
            assert!(!room.deck_levels.is_empty());
            for &z in &room.deck_levels {
                assert!(sockets
                    .iter()
                    .any(|s| s.kind == SocketKind::Mezzanine && s.position.z == z));
                assert!(sockets
                    .iter()
                    .any(|s| s.kind == SocketKind::ShaftHatch && s.position.z == z));
            }
            let m = g.to_model();
            assert_eq!(
                m.elems.iter().filter(|e| e.name == "shaft hatch landing").count(),
                1
            );
            assert_eq!(
                m.elems.iter().filter(|e| e.name == "mezzanine ladder").count(),
                room.deck_levels.len()
            );
            for label in ["shaft hatch landing", "mezzanine ladder", "shaft safety cage"] {
                assert!(
                    m.elems.iter().any(|e| e.name == label && !e.ranges.is_empty()),
                    "{kind:?}: {label}"
                );
            }
        }
        if kind == Detail::FloodedCistern {
            assert!(room.bounds.z0 < room.base_z);
            assert!(g.to_model().elems.iter().any(|e| e.name == "dry cistern walkway"));
        }
    }
}

#[test]
fn default_station_closes_real_loops_without_intersecting_routes() {
    use std::collections::BTreeSet;

    let spec = catalogue::parse("kind=station-graph");
    let g = station_graph(spec.seed, 28);
    let s = g.stats();
    assert_eq!(s.room_count, 28);
    assert_eq!(g.count_room_overlaps(0.), 0);
    assert_eq!(s.join_clip_count, 0);
    assert!(s.unique_elevations >= 10);
    assert!(g.rooms.iter().any(|r| (r.base_z % 10.).abs() > 0.5));
    assert!(g.rooms.iter().any(|r| r.station_kind().is_some()));
    assert!(g.rooms.iter().any(|r| r.branch_id > 0));
    assert!(g
        .joins
        .iter()
        .any(|j| j.is_cycle_edge && g.rooms[j.room_a].branch_id != g.rooms[j.room_b].branch_id));
    let mut edges = BTreeSet::new();
    for (i, j) in g.joins.iter().enumerate() {
        assert_eq!(i, j.id);
        assert_ne!(j.room_a, j.room_b);
        assert!(edges.insert((j.room_a.min(j.room_b), j.room_a.max(j.room_b))));
        for (rid, pid) in [(j.room_a, j.portal_a), (j.room_b, j.portal_b)] {
            let p = &g.portals[pid];
            assert_eq!(p.room, rid);
            assert_eq!(p.connected_join, Some(i));
            assert!(g.rooms[rid].portals.contains(&pid));
            assert!((p.world_pos.z - g.rooms[rid].base_z - p.deck_offset).abs() < 1e-9);
        }
        for env in &j.envelopes {
            assert!(!g.rooms.iter().any(|r| r.intersects_aabb(env, -1e-6)));
            assert!(!g.joins[..i]
                .iter()
                .flat_map(|other| &other.envelopes)
                .any(|e| env.intersects(e, 0.)));
        }
        if let Some(ramp) = j.ramp {
            let usable = ramp.run - 1.2 * ramp.rest_landings as f64;
            assert!(ramp.rise <= usable / 8. + 1e-10);
        }
        if let Some(st) = j.stair {
            assert!((st.step_count as f64 * st.riser - j.elevation_delta.abs()).abs() < 1e-9);
            assert!(st.riser <= 0.178 + 1e-10 && st.tread >= 0.28 - 1e-10);
        }
    }
    for support in g.supports.iter().filter(|s| s.kind != SupportKind::TransferBeam) {
        let b = Aabb3::from_segment(support.a, support.b, support.width.max(support.depth), 0.);
        assert!(!g.rooms.iter().any(|r| r.intersects_aabb(&b, 0.)));
        assert!(!g
            .joins
            .iter()
            .flat_map(|j| &j.envelopes)
            .any(|e| b.intersects(e, 0.)));
    }
    for room in &g.rooms {
        assert_eq!(g.reachable_from(room.id), g.rooms.len());
    }
    let independent_loops = edges.len() + 1 - g.rooms.len();
    assert!(independent_loops >= 4);
    assert_eq!(independent_loops, s.cycle_edge_count);
    let m = catalogue::build(&spec).unwrap();
    assert_eq!(m.station_connectors.len(), g.joins.len());
    let json = export::meta_json(&m);
    assert_eq!(json.matches("\"openByDefault\":true").count(), g.joins.len());
    assert_eq!(json.matches("\"railRuns\":").count(), g.joins.len());
}

#[test]
fn station_layout_and_connector_metadata_are_repeatable() {
    let a = station_graph(91, 18);
    let b = station_graph(91, 18);
    assert_eq!(a.rooms.len(), b.rooms.len());
    for (l, r) in a.rooms.iter().zip(&b.rooms) {
        assert_eq!(l.volumes, r.volumes);
        assert_eq!(l.deck_levels, r.deck_levels);
        assert_eq!(l.station_kind(), r.station_kind());
    }
    assert_eq!(export::meta_json(&a.to_model()), export::meta_json(&b.to_model()));
}

#[test]
fn custom_loop_policy_applies_to_both_closure_passes() {
    let mut book = RuleBook::space_station();
    book.connector.loop_closure_chance = 0.;
    let anchor = Anchor3D::new(p3(0., 0., 0.), Dir::East, Archetype::MultiLevelAtrium);
    let g = grow_from_anchors(&[anchor], &book, &GrowthConfig::station(13, 16));
    assert_eq!(g.reachable_from(0), g.rooms.len());
    assert_eq!(g.joins.len() + 1, g.rooms.len());
    assert!(g.joins.iter().all(|j| !j.is_cycle_edge));
}

#[test]
fn station_connector_geometry_and_metadata_agree_in_both_directions() {
    use station::ConnectorKind as Detail;

    let template = station_graph(1, 6).rooms.remove(0);
    let cr = ConnectorRule::space_station();
    for (span, rise, width, expected, label) in [
        (5., 0., 2., Detail::BulkheadCorridor, "bulkhead corridor"),
        (18., 1.5, 2.4, Detail::GentleRamp, "ramp rest landing"),
        (6., 2., 2.6, Detail::GrandStair, "grand stair"),
        (8., 4.8, 2., Detail::DogLegStair, "dog-leg half landing"),
        (6., 2., 1.4, Detail::CatwalkStair, "grated catwalk stair"),
        (6., 8.2, 1.6, Detail::CagedLadder, "ladder safety cage"),
        (14., 0., 2., Detail::Skybridge, "skybridge"),
    ] {
        for sign in [1., -1.] {
            let mut rooms = Vec::new();
            let mut portals = Vec::new();
            for (id, x, z, dir) in [(0, 0., 0., Dir::East), (1, span, sign * rise, Dir::West)] {
                let x0 = if id == 0 { x - 8. } else { x };
                let bounds = Aabb3::new(x0, -4., z, x0 + 8., 4., z + 6.);
                rooms.push(RoomNode {
                    id,
                    bounds,
                    volumes: vec![bounds],
                    deck_levels: vec![],
                    base_z: z,
                    max_height: 6.,
                    portals: vec![id],
                    ..template.clone()
                });
                portals.push(Portal {
                    id,
                    room: id,
                    dir,
                    vol_idx: 0,
                    world_pos: p3(x, 0., z),
                    width,
                    height: 2.5,
                    deck_offset: 0.,
                    connected_join: Some(0),
                });
            }
            let join = solve_connection(
                0,
                &rooms[0],
                &portals[0],
                &rooms[1],
                &portals[1],
                &cr,
                false,
                -12.,
            )
            .unwrap();
            assert_eq!(join.station_kind(), expected);
            assert!(join.rails.len() >= 6);
            assert!(join.rails.iter().all(|rail| rail.height >= 1.067));
            if let Some(ladder) = join.ladder {
                assert!(ladder.has_landing_hatches && ladder.cage_hoops > 0);
                assert!(join.supports.iter().all(|s| s.b.z < ladder.z_low));
            }
            let g = Graph3D {
                rooms,
                portals,
                joins: vec![join],
                supports: vec![],
                seed: 1,
                ground_z: -12.,
            };
            let m = g.to_model();
            let meta = &m.station_connectors[0];
            assert_eq!(meta.kind, expected);
            assert_eq!(meta.rail_runs, g.joins[0].rails.len());
            assert_eq!(meta.hoops > 0, expected == Detail::CagedLadder);
            assert_eq!(
                meta.landings,
                if matches!(expected, Detail::DogLegStair | Detail::GentleRamp) {
                    3
                } else {
                    2
                }
            );
            for name in [label, "guardrail", "connector landing", "bulkhead casing"] {
                assert!(
                    m.elems.iter().any(|e| e.name == name && !e.ranges.is_empty()),
                    "{expected:?}: {name}"
                );
            }
            let json = export::meta_json(&m);
            assert!(json.contains(&format!("\"kind\":\"{expected:?}\"")));
            assert!(json.contains(&format!("\"cageHoops\":{}", meta.hoops)));
        }
    }
}

mod any_house {
    use super::{catalogue, export, p3, Aabb3, Dir};
    use vitruvian::graph3d::structures::{
        Archetype::{self, *},
        GraphError, LinkKind, LinkRule, PortalKind, StructureGraph,
    };
    use vitruvian::math::{dot, mul};
    use vitruvian::model::Kind;

    fn assert_clear(g: &StructureGraph) {
        let bounds: Vec<_> = g
            .structures()
            .iter()
            .map(|n| n.bounds)
            .chain(g.links().iter().map(|l| l.bounds))
            .collect();
        for (i, a) in bounds.iter().enumerate() {
            for b in &bounds[..i] {
                assert!(!a.intersects(b, 0.), "overlap {a:?} {b:?}");
            }
        }
        let mut occupied = std::collections::BTreeSet::new();
        for e in g.links() {
            let [p, q] = e.portals.map(|id| g.portal(id).unwrap());
            assert!(occupied.insert(p.id) && occupied.insert(q.id));
            assert!(p.used && q.used);
            assert_eq!(p.normal, mul(q.normal, -1.));
            assert_eq!([p.structure, q.structure], e.structures);
            assert_eq!(q.position.z - p.position.z, e.rise);
            if e.kind == LinkKind::GentleRamp {
                assert!(e.slope > 0. && e.slope <= 0.125);
            }
            if e.kind != LinkKind::CagedLadder {
                assert!(e.guard_height() >= 1.067);
            }
            if e.risers() != 0 {
                assert!(e.rise.abs() / e.risers() as f64 <= 0.178);
            }
        }
        for n in g.structures() {
            for p in &n.portals {
                assert_eq!(occupied.contains(&p.id), p.used);
                assert_eq!(dot(p.normal, p.normal), 1.);
                assert!(p.width >= 1.2 && p.height >= if p.normal.z == 0. { 2.25 } else { 1.8 });
                let b = n.bounds;
                let v = p.position;
                assert!(
                    v.x == b.x0 || v.x == b.x1 || v.y == b.y0 || v.y == b.y1 || v.z == b.z0 || v.z == b.z1
                );
            }
        }
    }

    #[test]
    fn all_ordered_pairs_can_bridge_across_oblique_offsets() {
        for a in Archetype::ALL {
            for b in Archetype::ALL {
                let mut g = StructureGraph::default();
                g.place(a, p3(-50., 0., 0.)).unwrap();
                g.place(b, p3(85., 13.25, 2.25)).unwrap();
                let p = g.structures()[0].socket(Dir::East, 1).unwrap();
                let q = g.structures()[1].socket(Dir::West, 1).unwrap();
                g.link_portals(p, q, LinkRule::default())
                    .unwrap_or_else(|e| panic!("{a:?} to {b:?}: {e:?}"));
                assert_eq!(g.links()[0].kind, LinkKind::GentleRamp);
                assert_eq!(g.reachable_from(1), 2);
                assert_clear(&g);
            }
        }
    }

    #[test]
    fn branching_cycles_and_levels_survive_seed_and_size_sweeps() {
        for seed in [0, 1, 7, 31, 1618, u64::MAX] {
            for count in [12, 16, 24, 60] {
                let g =
                    StructureGraph::mixed(seed, count).unwrap_or_else(|e| panic!("{seed}/{count}: {e:?}"));
                assert_eq!(g.structures().len(), count);
                assert_clear(&g);
                // Rebuild undirected connectivity without any downhill chutes.
                let mut seen = vec![false; count];
                seen[0] = true;
                let mut degree = vec![0; count];
                for e in g.links() {
                    for i in e.structures {
                        degree[i] += 1;
                    }
                }
                for _ in 0..count {
                    for e in g.links().iter().filter(|e| e.kind != LinkKind::SlideChute) {
                        let [a, b] = e.structures;
                        if seen[a] || seen[b] {
                            seen[a] = true;
                            seen[b] = true;
                        }
                    }
                }
                assert!(seen.iter().all(|&b| b));
                assert_eq!(g.reachable_from(count - 1), count);
                assert!(degree.iter().filter(|&&d| d >= 3).count() >= 3);
                assert_eq!(g.cycles(), g.links().len() + 1 - count);
                assert!(g.cycles() >= 4);
                let mut z: Vec<_> = g.structures().iter().map(|n| n.ground).collect();
                z.sort_by(f64::total_cmp);
                z.dedup();
                assert!(z.len() >= 7 && z.windows(2).any(|p| p[1] - p[0] < 2.));
                if count >= 16 {
                    for k in Archetype::ALL {
                        assert!(g.structures().iter().any(|n| n.archetype == k));
                    }
                }
                for k in [
                    LinkKind::GlazedSkybridge,
                    LinkKind::GrandStair,
                    LinkKind::GentleRamp,
                    LinkKind::DogLegStair,
                    LinkKind::BulkheadCorridor,
                    LinkKind::CagedLadder,
                    LinkKind::SlideChute,
                ] {
                    assert!(g.links().iter().any(|e| e.kind == k), "{seed}/{count} {k:?}");
                }
            }
        }
    }

    #[test]
    fn rejected_placement_and_crossing_preserve_sockets_and_ids() {
        let mut g = StructureGraph::default();
        for (x, y) in [(-20., 0.), (20., 0.), (0., -20.), (0., 20.)] {
            g.place(Study, p3(x, y, 0.)).unwrap();
        }
        let faces = [Dir::East, Dir::West, Dir::North, Dir::South];
        let [a, b, c, d] = std::array::from_fn(|i| g.structures()[i].socket(faces[i], 1).unwrap());
        g.link_portals(a, b, LinkRule::default()).unwrap();
        assert_eq!(
            g.link_portals(a, b, LinkRule::default()),
            Err(GraphError::Occupied)
        );
        assert_eq!(
            g.link_portals(c, d, LinkRule::default()),
            Err(GraphError::Blocked)
        );
        assert!(!g.portal(c).unwrap().used && !g.portal(d).unwrap().used);
        assert_eq!(g.place(Airlock, p3(0., 0., 0.)), Err(GraphError::Blocked));
        assert_eq!(g.place(Study, p3(20., 0., 0.)), Err(GraphError::Blocked));
        assert_eq!(g.place(Airlock, p3(0., 0., 20.)), Ok(4));
        g.connect(2, 3, LinkRule::default()).unwrap();
        assert_clear(&g);
    }

    #[test]
    fn custom_decks_and_vertical_hatch_pair_have_real_clearance() {
        for offset in [0., 8.] {
            let mut g = StructureGraph::default();
            let b = Aabb3::new(-65., -40., -4.2, 65., 40., 18.);
            assert_eq!(
                g.place_custom(OfficeWing, b, 0., vec![-4., 0., 2.]),
                Err(GraphError::Dimensions)
            );
            g.place_custom(OfficeWing, b, 0., vec![-4., 0., 3.25, 8.75, 13.])
                .unwrap();
            g.place(Airlock, p3(offset, 0., 32.)).unwrap();
            g.connect(0, 1, LinkRule::default()).unwrap();
            assert_clear(&g);
            let e = &g.links()[0];
            assert_eq!(e.kind, LinkKind::CagedLadder);
            assert_eq!(g.portal(e.portals[0]).unwrap().kind, PortalKind::RoofHatch);
            assert_eq!(g.portal(e.portals[1]).unwrap().kind, PortalKind::FloorHatch);
            let m = g.to_model();
            assert!(m.elems.iter().any(|el| el.name == "hatch safety cage"));
        }
    }

    #[test]
    fn catalogue_mesh_and_metadata_are_reproducible() {
        let spec = catalogue::parse("kind=any-house-3d;floors=20;seed=987");
        let a = catalogue::build(&spec).unwrap();
        let b = catalogue::build(&spec).unwrap();
        let g = a.structure_graph.as_ref().unwrap();
        assert_eq!(g.structures().len(), 20);
        assert_eq!(export::fingerprint(&a), export::fingerprint(&b));
        assert_eq!(export::meta_json(&a), export::meta_json(&b));
        assert!(a
            .bufs
            .iter()
            .zip(&b.bufs)
            .all(|(p, q)| p.pos == q.pos && p.nrm == q.nrm));
        assert!(a.checks.iter().all(|c| c.failed == 0));
        assert_ne!(
            g.structures()[1].bounds,
            StructureGraph::mixed(988, 20).unwrap().structures()[1].bounds
        );
        let json = export::meta_json(&a);
        for key in [
            "structures",
            "portals",
            "links",
            "rules_applied",
            "cycles",
            "elevations",
        ] {
            assert!(json.contains(&format!("\"{key}\":")));
        }
        for k in [
            Kind::Wall,
            Kind::Roof,
            Kind::Window,
            Kind::Railing,
            Kind::Door,
            Kind::Stair,
            Kind::Bridge,
            Kind::Slab,
        ] {
            assert!(
                a.elems.iter().any(|e| e.kind == k && !e.ranges.is_empty()),
                "{k:?}"
            );
        }
        assert!(a.elems.iter().any(|e| e.name == "slide chute"));
    }

    #[test]
    fn every_building_mesh_stays_inside_its_reservation() {
        for k in Archetype::ALL {
            let mut g = StructureGraph::default();
            g.place(k, p3(17., -23., 4.5)).unwrap();
            let b = g.structures()[0].bounds.padded(1e-4);
            let m = g.to_model();
            assert!(m.triangles() > 100);
            for p in m.bufs.iter().flat_map(|b| b.pos.chunks_exact(3)) {
                let [x, y, z] = [p[0] as f64, p[1] as f64, p[2] as f64];
                assert!(
                    (b.x0..=b.x1).contains(&x) && (b.y0..=b.y1).contains(&y) && (b.z0..=b.z1).contains(&z),
                    "{k:?} {p:?} outside {b:?}"
                );
            }
        }
    }
}
