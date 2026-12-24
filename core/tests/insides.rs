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

#[test]
fn the_layout_differs_and_not_only_the_furniture() {
    // The heights that can be stood on, on a grid over the whole room: what is left when colours and furniture are gone.
    let plan = |seed: u64| {
        let v = solve(&site("mall-atrium", None, 46.0, 34.0, 14.0, seed));
        let mut out = vec![];
        for x in 0..23 { for z in 0..17 { let (x, z) = (x as f64 * 2.0 + 1.0, z as f64 * 2.0 + 1.0); out.push(v.parts.iter().filter(|p| p.loose == 0 && p.solid && p.shape == Shape::Block && p.b[0] <= x && p.b[1] >= x && p.b[4] <= z && p.b[5] >= z).map(|p| (p.b[3] * 10.0) as i64).max().unwrap_or(0)) } }
        out
    };
    let all: Vec<_> = (0..200).map(plan).collect();
    let mut different = 0;
    for (i, a) in all.iter().enumerate() { if all[..i].iter().all(|b| a.iter().zip(b).filter(|(x, y)| x != y).count() * 10 > a.len()) { different += 1 } }
    assert!(different > 150, "only {different} of 200 rooms differ in more than a tenth of their floor");
}

#[test]
fn every_section_is_used_and_is_level_somewhere() {
    use vitruvian::{math::Rng, sections::{Mix, SECTIONS}};
    let mut seen = vec![0; SECTIONS.len()];
    let mut rng = Rng::new(1);
    for _ in 0..4000 {
        let m = Mix::throw(14.0, &mut rng);
        seen[m.a.of] += 1;
        for i in 0..9 { for j in 0..9 { let h = m.level(i as f64 / 4.0 - 1.0, j as f64 / 4.0 - 1.0, [23.0, 17.0]); assert!((0.0..=4.0).contains(&h), "{} gives {h}", m.say()) } }
    }
    assert!(seen.iter().all(|n| *n > 20), "{seen:?}");
}
