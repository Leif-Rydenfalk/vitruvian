use vitruvian::insides::INSIDES;
use vitruvian::venue::{solve, Shape, Site};

fn site(id: &str, guest: Option<&str>, w: f64, d: f64, h: f64, seed: u64) -> Site {
    // One door in each wall, and the floor in front of it.
    let keep = vec![[0.0, 1.9, d * 0.5 - 1.2, d * 0.5 + 1.2], [w - 1.9, w, d * 0.5 - 1.2, d * 0.5 + 1.2], [w * 0.5 - 1.2, w * 0.5 + 1.2, 0.0, 1.9]];
    Site { width: w, depth: d, height: h, keep, inside: id.into(), guest: guest.map(|g| g.into()), step: 0.5, guards: false, dig: true, seed }
}

#[test]
fn there_are_a_hundred_and_they_differ() {
    assert_eq!(INSIDES.len(), 100);
    for (i, a) in INSIDES.iter().enumerate() { assert!(INSIDES[..i].iter().all(|b| b.id != a.id && b.name != a.name), "{}", a.id) }
}

#[test]
fn every_inside_can_be_walked_and_stays_in_its_room() {
    let mut bad = vec![];
    for i in INSIDES {
        for (w, d, h) in [(10.0, 10.0, 3.4), (22.0, 10.0, 5.0), (22.0, 34.0, 8.0), (10.0, 34.0, 4.0), (46.0, 34.0, 14.0)] {
            for seed in 0..4 {
                let s = site(i.id, None, w, d, h, seed);
                let v = solve(&s);
                for c in v.checks.iter().filter(|c| c.rule.starts_with("inside.") && !c.ok) { bad.push(format!("{} {w}x{d}x{h} seed {seed}: {} {}", i.id, c.rule, c.value)) }
                for p in &v.parts {
                    assert!(p.b.iter().chain(&p.p).all(|x| x.is_finite()), "{}", i.id);
                    assert!(p.b[0] >= 0.0 && p.b[1] <= w && p.b[4] >= 0.0 && p.b[5] <= d && p.b[3] <= h + 1e-9, "{} {:?}", i.id, p);
                    let clear = !p.solid || p.shape == Shape::Cut || p.b[2] >= 2.3 || p.b[3] <= 0.05 || s.keep.iter().all(|k| p.b[0] >= k[1] - 1e-6 || p.b[1] <= k[0] + 1e-6 || p.b[4] >= k[3] - 1e-6 || p.b[5] <= k[2] + 1e-6);
                    assert!(clear, "{} has something in front of a door: {:?}", i.id, p);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn every_pair_merges() {
    for a in INSIDES { for b in INSIDES { let v = solve(&site(a.id, Some(b.id), 22.0, 22.0, 6.0, 7)); assert!(v.checks.iter().filter(|c| c.rule == "inside.doors").all(|c| c.ok), "{} with {}", a.id, b.id); assert!(!v.lamps.is_empty()) } }
}

#[test]
fn the_same_seed_gives_the_same_room() {
    let f = |seed| solve(&site("mall-atrium", Some("suburb"), 34.0, 22.0, 9.0, seed)).parts.iter().map(|p| format!("{p:?}")).collect::<String>();
    assert_eq!(f(3), f(3));
    assert_ne!(f(3), f(4));
}

#[test]
fn a_missing_railing_is_reported() {
    let v = solve(&site("ramp-museum", None, 34.0, 34.0, 9.0, 2));
    assert!(v.levels > 1);
    assert!(v.checks.iter().any(|c| c.rule == "guard.height" && !c.ok));
}
