use vitruvian::{catalogue, dwell, export, moves, rules};

fn build(text: &str) -> vitruvian::model::Model {
    catalogue::build(&catalogue::parse(text)).expect(text)
}

#[test]
fn every_type_is_sound_and_meets_its_rules() {
    // Every type in four sizes, on as many cores as there are. A panic in one
    // of them fails the test when the threads are joined.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let all: std::sync::Mutex<(Vec<String>, Vec<(u128, String)>)> = std::sync::Mutex::new((Vec::new(), Vec::new()));
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..cores {
            s.spawn(|| loop {
                let Some(e) = catalogue::ENTRIES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { break };
                let mut bad = Vec::new();
                for (seed, floors, width) in [(1, 0, 0), (2, 1, 1), (3, 9999, 9999), (4, 0, 0)] {
                    let ask = format!("kind={};seed={seed};floors={floors};width={width}", e.id);
                    let t = std::time::Instant::now();
                    let m = build(&ask);
                    all.lock().unwrap().1.push((t.elapsed().as_millis(), ask.clone()));
                    assert!(m.triangles() > 100, "{ask} is almost empty");
                    for (i, b) in m.bufs.iter().enumerate() {
                        assert_eq!(b.pos.len() / 3 * 4, b.nrm.len(), "{ask}, material {i}");
                        assert!(b.pos.iter().all(|v| v.is_finite() && v.abs() < 5000.0), "{ask}, material {i}");
                        // Every triangle belongs to exactly one element.
                        let owned: usize = m.elems.iter().flat_map(|e| &e.ranges).filter(|r| r.mat == i).map(|r| r.count).sum();
                        assert_eq!(owned, b.pos.len() / 3, "{ask}, material {i}");
                    }
                    for c in m.checks.iter().filter(|c| c.failed > 0) {
                        bad.push(format!("{ask} breaks {} at {}: {:?}", c.rule, c.worst, m.facts.iter().find(|f| f.0 == "Structure unsolved").map(|f| &f.1)));
                    }
                }
                all.lock().unwrap().0.extend(bad);
            });
        }
    });
    let (bad, mut slow) = all.into_inner().unwrap();
    slow.sort_by(|a, b| b.cmp(a));
    for t in slow.iter().take(24) {
        println!("slow: {} s, {}", t.0 / 1000, t.1);
    }
    assert!(bad.is_empty(), "{} breaks:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn every_style_meets_the_rules() {
    for s in vitruvian::planned::STYLES {
        for kind in ["house", "terrace", "apartments", "office", "hotel", "school", "hospital"] {
            for floors in [1, 3, 12] {
                let ask = format!("kind={kind};style={};floors={floors}", s.name);
                for c in &build(&ask).checks {
                    assert_eq!(c.failed, 0, "{ask} breaks {}", c.rule);
                }
            }
        }
    }
}

#[test]
fn a_broken_rule_is_reported() {
    let mut m = vitruvian::model::Model::new();
    m.check("stair.riser", 0.3, rules::rule("stair.riser").bound, true);
    m.check("door.clear", 0.5, 0.815, false);
    assert!(m.checks.iter().all(|c| c.failed == 1));
}

#[test]
fn the_same_request_gives_the_same_model() {
    let a = export::fingerprint(&build("kind=village;seed=7"));
    assert_eq!(a, export::fingerprint(&build("kind=village;seed=7")));
    assert_ne!(a, export::fingerprint(&build("kind=village;seed=8")));
}

#[test]
fn unknown_types_and_broken_requests_are_refused() {
    assert!(catalogue::build(&catalogue::parse("kind=nothing")).is_none());
    assert_eq!(catalogue::parse("seed=x;;=;floors=-").seed, 1);
}

#[test]
fn exports_hold_every_triangle() {
    let m = build("kind=house");
    let obj = export::obj(&m);
    assert_eq!(obj.lines().filter(|l| l.starts_with("f ")).count(), m.triangles());
    let ifc = export::ifc(&m);
    assert_eq!(ifc.matches("IFCBUILDINGSTOREY(").count(), 2);
    assert!(ifc.starts_with("ISO-10303-21;") && ifc.ends_with("END-ISO-10303-21;\n"));
    assert!(export::plan_svg(&m, 0).contains("living room"));
}

/// The function that Rattle proves in `proofs/stairs`, in millimetres.
#[test]
fn stairs_match_the_proved_module() {
    for rise in 1000..6000u64 {
        for most in [178, 190, 197] {
            let mut n = 1;
            while n * most < rise {
                n += 1;
            }
            assert_eq!(rules::risers(rise as f64 / 1000.0, most as f64 / 1000.0).0 as u64, n, "{rise} by {most}");
        }
    }
}

#[test]
fn design_numbers_come_back_as_the_same_design() {
    for k in 0..20_000u64 {
        let n = 1 + k * 274_177 % moves::count();
        assert_eq!(moves::number(&moves::from_number(n)), n);
        let n = 1 + k * 7_919 % dwell::count();
        assert_eq!(dwell::number(&dwell::from_number(n)), n);
    }
    let mut ids: Vec<&str> = moves::MOVES.iter().map(|m| m.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 100);
    let mut ids: Vec<&str> = dwell::MOVES.iter().map(|m| m.0).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), dwell::FAMILIES.iter().map(|f| f.1).sum::<usize>());
}

/// Every single move is built once, with the rest drawn from a seed.
#[test]
fn every_move_builds() {
    let mut all = Vec::new();
    for (kind, ids) in [("tower", moves::MOVES.iter().map(|m| m.id).collect::<Vec<_>>()), ("house", dwell::MOVES.iter().map(|m| m.0).collect())] {
        for (i, id) in ids.iter().enumerate() {
            let ask = format!("kind={kind};seed={i};moves={id}");
            let m = build(&ask);
            assert!(m.bufs.iter().all(|b| b.pos.iter().all(|v| v.is_finite())), "{ask}");
            all.push(stands(&ask, &m));
        }
    }
    share("moves", &all);
}

/// Taller buildings around a school leave its own list of storeys alone.
#[test]
fn neighbours_add_no_storeys() {
    for (kind, floors) in [("school", 3), ("office", 6), ("tower", 60)] {
        let m = build(&format!("kind={kind};floors={floors}"));
        assert!(m.storeys.len() >= floors && m.storeys.len() <= floors + 1, "{kind} has {} storeys", m.storeys.len());
        assert!(m.elems.iter().all(|e| e.storey <= floors as i32 + 1), "{kind}");
    }
}

#[test]
fn every_grammar_move_builds() {
    let mut all = Vec::new();
    for g in vitruvian::examples::GRAMMARS {
        for n in [1, 4321, g.count() / 3, g.count()] {
            assert_eq!(g.number(&g.from_number(n)), n);
        }
        let mut seed = 0;
        for (_, list) in g.families {
            for v in *list {
                seed += 1;
                let kind = match g.id { "space" if v.0 == "domes" => "space-colony", "space" => "space-station", k => k };
                let ask = format!("kind={kind};seed={seed};moves={}", v.0);
                all.push(sound(&ask));
            }
        }
    }
    share("grammar moves", &all);
}

#[test]
fn every_example_builds_and_crosses() {
    let mut all = Vec::new();
    let list = vitruvian::examples::EXAMPLES;
    for (i, e) in list.iter().enumerate() {
        for w in e.6.split(',') {
            let known = moves::MOVES.iter().any(|m| m.id == w) || moves::FRAMES.iter().any(|f| vitruvian::model::mat_name(*f) == w)
                || dwell::MOVES.iter().any(|m| m.0 == w) || vitruvian::examples::GRAMMARS.iter().any(|g| g.find(w).is_some());
            assert!(known, "{} has the unknown word {w}", e.0);
        }
        // Crossed with the next example of its own type.
        let mate = list.iter().cycle().skip(i + 1).find(|x| x.3 == e.3).unwrap();
        all.push(sound(&format!("kind={};seed=1;floors={};width={};moves=like:{}", e.3, e.4, e.5, e.0)));
        all.push(sound(&format!("kind={};seed=2;moves=like:{},like:{}", e.3, e.0, mate.0)));
    }
    share("examples", &all);
}

fn sound(ask: &str) -> Option<bool> {
    let m = build(ask);
    assert!(m.triangles() > 500, "{ask} is almost empty");
    assert!(m.triangles() < 6_000_000, "{ask} has {} triangles", m.triangles());
    for b in &m.bufs {
        assert!(b.pos.iter().all(|v| v.is_finite() && v.abs() < 5000.0), "{ask}");
    }
    stands(ask, &m)
}

/// A free combination keeps every rule of layout and services. If its structure
/// cannot be mended it has to say so itself: it is then a concept, and it counts
/// against the share that must stand.
fn stands(ask: &str, m: &vitruvian::model::Model) -> Option<bool> {
    let (mut whole, mut broken) = (true, false);
    for c in &m.checks {
        if c.failed > 0 {
            // Every break is named before the test fails, not only the first.
            if !c.rule.starts_with("struct.") {
                broken = true;
                println!("BREAKS {ask} breaks {}: {} {:?}", c.rule, c.worst, m.facts.iter().find(|f| f.0 == "Longest way out").map(|f| &f.1));
                continue;
            }
            whole = false;
            println!("CONCEPT {ask} breaks {}: {} {:?}", c.rule, c.worst, m.facts.iter().find(|f| f.0 == "Structure unsolved").map(|f| f.1.chars().take(260).collect::<String>()));
        }
    }
    if broken {
        return None;
    }
    let status = m.facts.iter().find(|f| f.0 == "Status").map_or("", |f| f.1.as_str());
    assert!(whole != status.starts_with("Concept only"), "{ask} does not say what it is: {status}");
    Some(whole)
}

fn share(name: &str, list: &[Option<bool>]) {
    let broken = list.iter().filter(|x| x.is_none()).count();
    assert_eq!(broken, 0, "{name}: {broken} of {} break a rule of layout", list.len());
    let good = list.iter().filter(|x| **x == Some(true)).count();
    println!("SHARE {name}: {good} of {} stand", list.len());
    assert!(good * 20 >= list.len() * 19, "{name}: only {good} of {} stand", list.len());
}

#[test]
fn estates_live_and_export() {
    for seed in 1..=8 {
        let m = build(&format!("kind=estate;seed={seed}"));
        let day = vitruvian::living::day(&m);
        assert!(day.len() > 3, "nobody lives on estate {seed}");
        for p in &day {
            assert!(p.acts.len() > 6, "{} has nothing to do on estate {seed}", p.name);
            assert!(p.line.windows(2).all(|w| w[0][0] <= w[1][0]), "{} travels back in time", p.name);
            assert!(p.far > 40.0 && p.far < 6000.0, "{} walks {} m on estate {seed}", p.name, p.far);
        }
    }
    use vitruvian::exchange as x;
    for ask in ["kind=estate;seed=2", "kind=house;seed=3", "kind=office", "kind=temple-doric", "kind=bridge"] {
        let m = build(ask);
        assert!(x::dxf(&m).ends_with("0\nEOF\n"));
        assert_eq!(x::stl(&m).len(), 84 + 50 * m.triangles());
        assert!(x::usda(&m).matches('{').count() == x::usda(&m).matches('}').count());
        let g = x::gbxml(&m);
        assert_eq!(g.matches("<Surface ").count(), g.matches("</Surface>").count());
        assert_eq!(g.matches("<Space ").count(), m.spaces.len());
        assert!(!g.contains("NaN") && !x::cityjson(&m).contains("NaN"));
        assert_eq!(x::rooms_csv(&m).lines().count(), m.spaces.len() + 1);
        assert!(x::bill_csv(&m).lines().count() > 2);
        assert!(x::report(&m).contains("Not looked at"));
    }
}

#[test]
fn any_parts_compose() {
    for ask in ["kind=composed", "kind=composed;seed=2;width=20", "kind=composed;parts=estate*2,tower-twist:5,house/twist,nonsense,arcology", "kind=composed;parts=bridge,temple-doric,domus*3"] {
        let m = build(ask);
        assert!(m.triangles() > 50_000 && m.triangles() < 9_000_000, "{ask} has {} triangles", m.triangles());
        assert!(m.checks.iter().all(|c| c.failed == 0), "{ask} breaks a rule");
    }
}

/// Random numbers name random mixes, and each must hold every rule.
#[test]
fn random_fusions_hold() {
    let ids: Vec<&str> = vitruvian::catalogue::ENTRIES.iter().map(|e| e.id).filter(|k| vitruvian::fuse::grafts(k)).collect();
    let mut all = Vec::new();
    std::thread::scope(|s| {
        let mut hands = Vec::new();
        for t in 0..4u64 {
            let ids = &ids;
            hands.push(s.spawn(move || {
                let mut mine = Vec::new();
                let mut r = 77 + t * 1_000_003;
                let mut next = |n: u64| {
                    r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    (r >> 33) % n
                };
                for i in 0..36 {
                    let crag = vitruvian::crag::GRAMMAR.count() * vitruvian::dwell::count();
                    let n = next(1 << 31) * next(1 << 12) % crag + 1;
                    mine.push(sound(&format!("kind=crag;seed={};floors={};width={};moves={n}", i + 1, 4 + next(9), 50 + next(111))));
                    let (a, b) = (ids[next(ids.len() as u64) as usize], ids[next(ids.len() as u64) as usize]);
                    let n = next(1 << 31) * next(1 << 31) + 1;
                    mine.push(sound(&format!("kind=fusion;seed={};floors={};width={};moves={n};parts={a},{b}@sky", i + 1, 16 + next(80), 34 + next(37))));
                }
                mine
            }));
        }
        for h in hands {
            all.extend(h.join().unwrap());
        }
    });
    share("fusions", &all);
}

#[test]
fn free_interiors_are_sound() {
    let kinds = ["", "-atrium", "-library", "-museum", "-concert", "-station", "-chapel", "-garden", "-metro", "-living"];
    for i in 0..300usize {
        let ask = format!("kind=interior{};seed={};width={};floors={}", kinds[i % 10], 100 + i, 8 + i * 7 % 73, 1 + i * 11 % 20);
        assert!(sound(&ask).is_some(), "{ask} breaks a rule of layout");
    }
}

/// Rules that a person stacks are kept together with the built-in ones.
#[test]
fn stacked_rules_are_kept() {
    let asks = [
        ("kind=tower", "height<180,height>140,area>20000,exits>=2"),
        ("kind=tower-twist", "storeys=30..45,travel<60,slender<6"),
        ("kind=house", "area=140..220,room.bedroom>=3,share.glass<0.3"),
        ("kind=crag", "height<240,room.great-hall>=1,room.bedroom>=6,share.glass>0.02"),
        ("kind=office", "people>600,travel<70,height<60"),
        ("kind=fusion;parts=castle@sky", "height<3*width,rooms>300,exits>=2"),
    ];
    let mut kept = 0;
    for (kind, rules) in asks {
        for seed in 1..=3 {
            let ask = format!("{kind};seed={seed};rules={rules}");
            let m = build(&ask);
            let bad: Vec<String> = m.asked.iter().filter(|a| !a.ok).map(|a| format!("{} is {:?}", a.text, a.value)).collect();
            assert!(m.checks.iter().all(|c| c.failed == 0), "{ask} breaks a built-in rule");
            println!("{ask}: {bad:?}");
            kept += bad.is_empty() as usize;
        }
    }
    assert!(kept >= 15, "only {kept} of 18 keep all their rules");
    // Two rules that cannot both hold are reported, not hidden.
    let m = build("kind=house;rules=height>50,height<4,nonsense");
    assert_eq!(m.asked.len(), 3);
    assert!(m.asked.iter().filter(|a| !a.ok).count() >= 2);
}

/// The rules of any two types, or all of them, merge into one sound building.
#[test]
fn merged_books_build() {
    let books: Vec<&str> = vitruvian::book::BOOKS.iter().map(|b| b.id).collect();
    let mut asks = vec!["castle*1,villa*1~make*3".to_string(), books.join(",")];
    for (i, a) in books.iter().enumerate() {
        asks.push(a.to_string());
        for b in &books[i + 1..] {
            asks.push(format!("{a},{b}"));
            asks.push(format!("{a}*2,{b}*1~light*3"));
        }
    }
    let mut bad = Vec::new();
    for (i, a) in asks.iter().enumerate() {
        for seed in [1, 2 + i] {
            let ask = format!("kind=merged;seed={seed};parts={a}");
            let m = build(&ask);
            assert!(!m.merged.is_empty() || !a.contains(','), "{ask} has no merged rules");
            bad.push(stands(&ask, &m));
        }
    }
    share("merged books", &bad);
}

#[test]
fn showroom_entrances_and_fixtures_match_the_plan() {
    use vitruvian::{model::{Occ, OUTSIDE}, services::water};
    let m = build("kind=showroom;seed=1");
    assert!(m.bufs.iter().all(|b| b.pos.iter().all(|v| v.is_finite())));
    let w = water(&m, Occ::Assembly);
    assert!(w.people > 0.0 && w.wc > 0.0 && w.lav > 0.0);
    let count = m.spaces.iter().filter(|s| s.name == "washroom").count();
    assert!(count as f64 >= w.wc && count as f64 >= w.lav);
    for (i, room) in m.spaces.iter().enumerate() {
        let d = m.doors.iter().find(|d| d.a == i && d.b == OUTSIDE).unwrap();
        assert_eq!(d.width, if room.name == "washroom" { 1.0 } else { 2.0 });
    }
    let leaves: Vec<_> = m.elems.iter().filter(|e| e.name == "washroom door").collect();
    assert_eq!(leaves.len(), count);
    for leaf in leaves {
        let mut left = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        for r in &leaf.ranges {
            for v in m.bufs[r.mat].pos.chunks_exact(3).skip(r.start).take(r.count) {
                left = left.min(v[0]);
                right = right.max(v[0]);
            }
        }
        assert!((0.04..0.06).contains(&(right - left)), "leaf spans the opening");
    }
    for rule in ["exit.connected", "water.rooms", "fire.common.path"] {
        assert!(m.checks.iter().any(|c| c.rule == rule && c.tested > 0 && c.failed == 0));
    }
}

#[test]
fn largest_showroom_hall_has_reachable_exits_on_both_sides() {
    use vitruvian::model::OUTSIDE;
    let m = build("kind=showroom;seed=3;width=9999;moves=hall_of_columns");
    let hall = m.spaces.iter().position(|s| s.name == "hall of columns").unwrap();
    let exits: Vec<_> = m.doors.iter().filter(|d| d.a == hall && d.b == OUTSIDE).collect();
    assert!(exits.iter().any(|d| d.at.y > 0.0));
    assert!(exits.iter().any(|d| d.at.y < 0.0));
    assert!(m.checks.iter().any(|c| c.rule == "exit.travel" && c.tested > 0 && c.failed == 0));
}

#[test]
fn villa_en_suite_access_follows_the_built_door() {
    for (seed, shape) in [(39, "with-coil"), (41, "with-fan"), (46, "with-arrow"), (69, "deep"), (106, "rust")] {
        let ask = format!("kind=modern-villa;seed={seed};moves={shape}");
        let m = build(&ask);
        for rule in ["home.through", "home.wc"] {
            let check = m.checks.iter().find(|c| c.rule == rule).expect(rule);
            assert_eq!(check.failed, 0, "{ask} breaks {rule}");
        }
    }
}

#[test]
fn showroom_mid_size_exits_and_open_gallery_doors() {
    use vitruvian::model::OUTSIDE;
    for name in ["hall of columns", "cave home", "star house", "garden hall", "brass house"] {
        let m = build(&format!("kind=showroom;seed=1;moves={}", name.replace(' ', "_")));
        let index = m.spaces.iter().position(|s| s.name == name).expect(name);
        let exits: Vec<_> = m.doors.iter().filter(|d| d.a == index && d.b == OUTSIDE).collect();
        assert!(exits.iter().any(|d| d.at.y > 0.0 && d.width == 2.0), "{name}");
        let front = exits.iter().find(|d| d.at.y < 0.0).expect(name);
        if name != "hall of columns" {
            let door = m.elems.iter().find(|e| e.name == "door of the great room").expect(name);
            assert!(!door.ranges.is_empty());
            for r in &door.ranges {
                for v in m.bufs[r.mat].pos.chunks_exact(3).skip(r.start).take(r.count) {
                    assert!((v[0] as f64 - front.at.x).abs() >= 1.0, "{name} leaf blocks aisle");
                }
            }
        }
    }
}

#[test]
fn sky_castle_keeps_the_household_after_daylight_and_stair_checks() {
    let m = build("kind=fusion;seed=3;floors=66;width=53;moves=887278393711916269;parts=palace-hall,castle-grown@sky");
    assert!(m.facts.iter().any(|(k, v)| k == "Planted" && v.contains("castle-grown@sky")));
    let check = m.checks.iter().find(|c| c.rule == "castle.household").expect("castle graft");
    assert!(check.tested > 0 && check.failed == 0, "household share {}", check.worst);
}
