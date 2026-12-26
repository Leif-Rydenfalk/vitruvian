//! Castles fitted to ground that a request brings.
use vitruvian::{catalogue, model::Model};

/// A request for ground of 49 by 49 points, 7 m apart.
fn ground(f: &dyn Fn(f64, f64) -> f64, wet: &str) -> String {
    let mut out = format!("land=49,7,{wet}");
    for j in 0..49 {
        for i in 0..49 {
            out.push_str(&format!(",{:.1}", f((i as f64 - 24.0) * 7.0, (j as f64 - 24.0) * 7.0)));
        }
    }
    out
}

fn castle(seed: u32, land: &str) -> Model {
    let ask = format!("kind=castle-grown;seed={seed};width=130;floors=5;{land}");
    catalogue::build(&catalogue::parse(&ask)).expect("a castle")
}

fn hill(x: f64, y: f64) -> f64 {
    90.0 + 46.0 * (-(x * x + y * y) / 9000.0).exp() + 4.0 * (x / 31.0).sin()
}
fn slope(x: f64, y: f64) -> f64 {
    200.0 + 0.28 * x + 3.0 * (y / 27.0).sin()
}
fn cliff(x: f64, y: f64) -> f64 {
    let brow = -52.0 + 9.0 * (y / 38.0).sin();
    64.0 + 58.0 / (1.0 + (-(x - brow) / 5.0).exp())
}
fn plain(x: f64, y: f64) -> f64 {
    70.0 + (x / 40.0).sin() + (y / 55.0).cos()
}

fn fact<'a>(m: &'a Model, name: &str) -> &'a str {
    m.facts.iter().find(|f| f.0 == name).map(|f| f.1.as_str()).unwrap_or("")
}

#[test]
fn a_castle_stands_on_the_ground_it_is_given() {
    for (name, land) in [
        ("hill", ground(&hill, "-")), ("slope", ground(&slope, "-")),
        ("cliff", ground(&cliff, "62")), ("plain", ground(&plain, "-")),
    ] {
        for seed in 1..5 {
            let m = castle(seed, &land);
            println!("{name} {seed}: {} rooms, {}; {}", m.spaces.len(), fact(&m, "Plans tried"), fact(&m, "Would somebody want it"));
            assert!(m.spaces.len() > 20, "{name} {seed} has {} rooms", m.spaces.len());
            let strict = fact(&m, "Plans tried");
            assert!(!strict.is_empty(), "{name} {seed}");
        }
    }
}

#[test]
fn the_ground_changes_the_castle_and_the_seed_still_does() {
    let (a, b) = (ground(&hill, "-"), ground(&cliff, "62"));
    let size = |m: &Model| (m.spaces.len(), m.elems.len());
    assert_ne!(size(&castle(1, &a)), size(&castle(1, &b)));
    assert_ne!(size(&castle(1, &a)), size(&castle(2, &a)));
    assert_eq!(size(&castle(1, &a)), size(&castle(1, &a)));
}

#[test]
fn broken_ground_is_no_ground() {
    let plain = castle(3, "");
    for bad in ["land=", "land=4,7,-,1,2,3", "land=999999,7,-", "land=4,0,-,1", "land=x", "land=4,7,-,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,NaN"] {
        assert_eq!(castle(3, bad).elems.len(), plain.elems.len(), "{bad}");
    }
}

#[test]
fn spires_are_asked_for_by_name() {
    for land in [ground(&hill, "-"), ground(&cliff, "62")] {
        for seed in 1..4 {
            let spires = |m: &Model| m.elems.iter().filter(|e| e.name == "spire").count();
            let (low, tall) = (castle(seed, &land), castle(seed, &format!("moves=spires;{land}")));
            println!("{seed}: {} spires, {} rooms", spires(&tall), tall.spaces.len());
            assert_eq!(spires(&low), 0);
            assert!(spires(&tall) >= 5, "{seed} has {}", spires(&tall));
        }
    }
}

/// A castle that lost its hall to the lie of the land would pass every rule
/// about halls, so what it must have is asked for by name.
#[test]
fn every_castle_has_its_household() {
    for (name, land) in [("hill", ground(&hill, "-")), ("slope", ground(&slope, "-")), ("cliff", ground(&cliff, "62")), ("plain", ground(&plain, "-"))] {
        for seed in 1..5 {
            for word in ["", "moves=spires;"] {
                let m = castle(seed, &format!("{word}{land}"));
                let mut rooms: Vec<(String, usize)> = Vec::new();
                for s in m.spaces.iter() {
                    match rooms.iter_mut().find(|r| r.0 == s.name) {
                        Some(r) => r.1 += 1,
                        None => rooms.push((s.name.clone(), 1)),
                    }
                }
                println!("{name} {seed} {word} {}", rooms.iter().map(|r| format!("{} {}", r.1, r.0)).collect::<Vec<_>>().join(", "));
                for need in [&["great hall", "throne room", "living room"][..], &["castle kitchen", "kitchen"], &["solar", "great chamber", "living room"]] {
                    assert!(m.spaces.iter().any(|s| need.contains(&s.name.as_str())), "{name} {seed} {word} has no {}", need[0]);
                }
            }
        }
    }
}
