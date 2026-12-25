//! Boats, buildings, machines and settlements, put together from parts.
use vitruvian::{camp, catalogue, export, model::Model, vessel, works};

fn build(text: &str) -> Model {
    catalogue::build(&catalogue::parse(text)).unwrap_or_else(|| panic!("nothing for {text}"))
}

/// The worst joints, by the names of their parts.
fn faults(ask: &str, m: &Model, out: &mut Vec<String>) {
    let a = m.made.as_ref().expect("parts");
    let mut told = 0;
    for j in a.joints.iter().filter(|j| j.gap > 0.05) {
        told += 1;
        if told < 6 {
            out.push(format!("{ask}: {} to {} gap {:.2}", a.parts[j.a].name, a.parts[j.b].name, j.gap));
        }
    }
    for (i, p) in a.parts.iter().enumerate() {
        if !p.ground && !a.joints.iter().any(|j| j.a == i && j.b < i || j.b == i && j.a < i) {
            out.push(format!("{ask}: {} has nothing to hold on to", p.name));
        }
    }
    for c in m.checks.iter().filter(|c| c.failed > 0 && c.rule != "make.touch") {
        out.push(format!("{ask}: {} fails {} of {}, worst {:.2}", c.rule, c.failed, c.tested, c.worst));
    }
}

#[test]
fn every_building_holds_together() {
    let mut bad = Vec::new();
    for w in works::GRAMMAR.families[0].1 {
        for seed in 1..=24 {
            let ask = format!("kind=works;seed={seed};moves={}", w.0);
            let m = build(&ask);
            faults(&ask, &m, &mut bad);
            if m.made.as_ref().unwrap().stages.len() < 2 {
                bad.push(format!("{ask} has one step"));
            }
        }
    }
    assert!(bad.is_empty(), "{} faults\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn every_boat_floats_upright() {
    let mut bad = Vec::new();
    for h in vessel::GRAMMAR.families[0].1 {
        for rig in vessel::GRAMMAR.families[1].1 {
            for seed in 1..=4 {
                for width in [0, 1, 999] {
                    let ask = format!("kind=boat-{};seed={seed};width={width};moves={}", h.0, rig.0);
                    faults(&ask, &build(&ask), &mut bad);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} faults\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn settlements_have_room_and_ways() {
    let mut bad = Vec::new();
    for plan in camp::GRAMMAR.families[0].1 {
        for age in camp::GRAMMAR.families[1].1 {
            for seed in 1..=3 {
                let ask = format!("kind=settlement;seed={seed};floors=40;moves={},{},plan", plan.0, age.0);
                let m = build(&ask);
                let a = m.made.as_ref().unwrap();
                let lost = a.plots.iter().filter(|p| p.kind.is_empty()).count();
                if lost > 4 {
                    bad.push(format!("{ask}: {lost} buildings found no place"));
                }
                faults(&ask, &m, &mut bad);
            }
        }
    }
    assert!(bad.is_empty(), "{} faults\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn nothing_moves_when_a_building_is_added() {
    let list = ["campfire", "shelter", "shelter", "farm", "woodcamp", "furnace", "house", "house", "wall", "tower", "steam", "factory"];
    for plan in ["round-fire", "winding", "streets"] {
        let mut last: Vec<(String, f64, f64, f64)> = Vec::new();
        for n in 1..=list.len() {
            let m = build(&format!("kind=settlement;seed=7;parts={};moves={plan},plan,quick", list[..n].join(",")));
            let now: Vec<_> = m.made.unwrap().plots.iter().map(|p| (p.kind.clone(), p.x, p.y, p.turn)).collect();
            assert_eq!(now.len(), n);
            assert_eq!(&now[..n - 1], &last[..], "{plan}, {n}");
            last = now;
        }
    }
}

#[test]
fn land_is_kept_to() {
    // Water in the west, a hill in the north.
    let mut land = String::new();
    for j in 0..60 {
        for i in 0..60 {
            land.push(if i < 14 { '~' } else if j > 46 { '^' } else { '.' });
        }
    }
    let m = build(&format!("kind=settlement;seed=2;parts=campfire,shelter*6,dock,mine,farm*2;moves=round-fire,plan,land:60:3:{land}"));
    assert!(m.checks.iter().all(|c| c.failed == 0));
    let a = m.made.unwrap();
    let dock = a.plots.iter().find(|p| p.kind == "dock").expect("a harbour");
    assert!(dock.x < -30.0, "the harbour is at {}", dock.x);
    let mine = a.plots.iter().find(|p| p.kind == "mine").expect("a mine");
    assert!(mine.y > 20.0, "the mine is at {}", mine.y);
}

#[test]
fn steps_and_pulling_apart_change_the_picture_only() {
    let whole = build("kind=works;seed=1;moves=house");
    let first = build("kind=works;seed=1;moves=house,step:1");
    let apart = build("kind=works;seed=1;moves=house,apart:0.8");
    assert!(first.triangles() < whole.triangles() / 2);
    assert_eq!(apart.triangles(), whole.triangles());
    assert_eq!(first.made.as_ref().unwrap().parts.len(), whole.made.as_ref().unwrap().parts.len());
    let json = export::made_json(&whole);
    assert!(json.contains("\"stages\":[[\"Lay the footing\"") && json.ends_with('}'));
    // Every triangle of a part is where the list says.
    let a = whole.made.as_ref().unwrap();
    for p in &a.parts {
        assert!(!p.drawn.is_empty(), "{} is not drawn", p.name);
        for d in &p.drawn {
            assert!((d.1 + d.2) * 3 <= whole.bufs[d.0].pos.len());
        }
    }
}
