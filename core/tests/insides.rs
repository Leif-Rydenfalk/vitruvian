use vitruvian::insides::INSIDES;
use vitruvian::venue::{solve, Shape, Site};

fn site(id: &str, guest: Option<&str>, w: f64, d: f64, h: f64, seed: u64) -> Site {
    // One door in each wall, and the floor in front of it.
    let keep = vec![[0.0, 1.9, d * 0.5 - 1.2, d * 0.5 + 1.2], [w - 1.9, w, d * 0.5 - 1.2, d * 0.5 + 1.2], [w * 0.5 - 1.2, w * 0.5 + 1.2, 0.0, 1.9]];
    Site { width: w, depth: d, height: h, keep, inside: id.into(), guest: guest.map(|g| g.into()), step: 0.5, guards: false, head: 2.6, dig: true, seed }
}

#[test]
fn there_are_a_hundred_and_they_differ() {
    assert_eq!(INSIDES.len(), 132);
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
                    // The box round a corner reaches further than the corner; the form has its own test.
                    let clear = !p.solid || matches!(p.shape, Shape::Cut | Shape::Bore | Shape::Slant) || p.b[2] >= 2.3 || p.b[3] <= 0.05 || s.keep.iter().all(|k| p.b[0] >= k[1] - 1e-6 || p.b[1] <= k[0] + 1e-6 || p.b[4] >= k[3] - 1e-6 || p.b[5] <= k[2] + 1e-6);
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
        // The ceiling has shapes of its own and would hide what is under it.
        let roof = v.form.as_ref().map_or(14.0, |f| f.spring) - 0.01;
        let mut out = vec![];
        for x in 0..23 { for z in 0..17 { let (x, z) = (x as f64 * 2.0 + 1.0, z as f64 * 2.0 + 1.0); out.push(v.parts.iter().filter(|p| p.loose == 0 && p.solid && matches!(p.shape, Shape::Block | Shape::Ramp) && p.b[2] < roof && p.b[0] <= x && p.b[1] >= x && p.b[4] <= z && p.b[5] >= z).map(|p| (p.b[3] * 10.0) as i64).max().unwrap_or(0)) } }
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

#[test]
fn rooms_have_shapes_and_nothing_is_left_in_the_plaster() {
    use vitruvian::form::{COVERS, Outline};
    let (mut covers, mut outlines) = (vec![0; COVERS.len()], vec![]);
    for i in INSIDES { for seed in 0..6 {
        let s = site(i.id, None, 34.0, 22.0, 9.0, seed);
        let v = solve(&s);
        let f = v.form.expect("a room has a form");
        covers[COVERS.iter().position(|c| *c == f.cover).unwrap()] += 1;
        if !outlines.contains(&f.outline) { outlines.push(f.outline) }
        for l in &v.lamps { assert!(!f.outside(l.at[0], l.at[2]) && l.at[1] <= f.ceiling(l.at[0], l.at[2]) + 0.06, "{} seed {seed}: a lamp in the roof, {:?}", i.id, f.cover) }
        for k in &s.keep { for (x, z) in [(k[0], k[2]), (k[1], k[2]), (k[0], k[3]), (k[1], k[3])] { assert!(!f.outside(x, z), "{} seed {seed}: a corner in front of a door", i.id); assert!(f.ceiling(x, z) >= 2.59, "{} seed {seed}: {:?} too low at a door", i.id, f.cover) } }
    } }
    assert!(covers.iter().all(|n| *n > 5), "{covers:?}");
    assert!(outlines.contains(&Outline::Round) && outlines.contains(&Outline::Canted) && outlines.contains(&Outline::Apse), "{outlines:?}");
}

#[test]
fn the_ceiling_is_where_the_parts_say() {
    // Every form is measured twice: by its own formula, and by going up through the parts it hands over.
    for i in INSIDES { for (w, d) in [(34.0, 22.0), (12.0, 26.0)] { for seed in 0..5 {
        let v = solve(&site(i.id, None, w, d, 9.0, seed));
        let f = v.form.unwrap();
        let parts = f.parts(i);
        for a in 1..12 { for b in 1..12 {
            let (x, z) = (w * (a as f64 + 0.013) / 12.0, d * (b as f64 + 0.017) / 12.0);
            if f.outside(x, z) { continue }
            let mut y = 0.0;
            while y < 9.0 && !parts.iter().any(|p| solid(p, x, y, z)) { y += 0.02 }
            assert!((y - f.ceiling(x, z)).abs() < 0.06, "{} seed {seed} {:?} at {x} {z}: {y} and {}", i.id, f.cover, f.ceiling(x, z));
        } }
    } } }
}

fn solid(q: &vitruvian::venue::Part, x: f64, y: f64, z: f64) -> bool {
    let (b, p) = (&q.b, &q.p);
    if x < b[0] || x > b[1] || y < b[2] || y > b[3] || z < b[4] || z > b[5] { return false }
    let (cx, cz) = ((b[0] + b[1]) * 0.5, (b[4] + b[5]) * 0.5);
    match q.shape {
        Shape::Slant => x * p[0] + y * p[1] + z * p[2] > p[3],
        Shape::Bore => { let (u, v) = if p[0] == 0.0 { (z, y) } else if p[0] == 1.0 { (x, z) } else { (x, y) }; ((u - p[1]) / p[3]).powi(2) + ((v - p[2]) / p[4]).powi(2) > 1.0 }
        Shape::Bowl => ((x - cx) / p[1]).powi(2) + ((y - p[0]) / p[2]).powi(2) + ((z - cz) / p[3]).powi(2) > 1.0,
        Shape::Groin => { let v = ((y - p[0]) / p[2]).powi(2); ((x - cx) / p[1]).powi(2) + v > 1.0 && ((z - cz) / p[3]).powi(2) + v > 1.0 }
        Shape::Wave => { let u = if p[0] == 0.0 { x } else { z }; y > p[1] + p[2] * ((u / p[3] + p[4]) * std::f64::consts::TAU).sin() }
        _ => true,
    }
}

#[test]
fn rooms_are_as_high_as_they_are_wide_or_low_on_purpose() {
    let mut rng = vitruvian::math::Rng::new(9);
    for i in INSIDES.iter() {
        let mut all = vec![];
        for _ in 0..60 { let h = vitruvian::form::height(i, 22.0, 34.0, 20.0, &mut rng); assert!((2.6..=20.0).contains(&h), "{} {h}", i.id); all.push(h) }
        let (lo, hi) = all.iter().fold((99.0f64, 0.0f64), |m, h| (m.0.min(*h), m.1.max(*h)));
        assert!(hi > lo * 1.2, "{}: always {lo:.1} to {hi:.1} m", i.id);
        assert!(vitruvian::form::height(i, 4.0, 5.0, 3.0, &mut rng) <= 3.0);
    }
}

#[test]
fn every_room_is_lit_by_the_rules() {
    use std::collections::{HashMap, HashSet};
    use vitruvian::light::{ACCENT, GENERAL, HEAD};
    let (mut used, mut looks, mut most): (HashMap<_, usize>, HashSet<String>, usize) = Default::default();
    let sizes = [(10.0, 10.0, 3.4), (22.0, 34.0, 7.5), (34.0, 22.0, 9.0), (10.0, 34.0, 4.2)];
    let mut rooms = 0;
    for (n, i) in INSIDES.iter().enumerate() { for (j, (w, d, h)) in sizes.iter().enumerate() {
        let site = Site { width: *w, depth: *d, height: *h, keep: vec![[0.0, 3.0, 2.0, 5.0]], inside: i.id.into(), guest: None, step: 0.5, guards: false, head: 2.6, dig: true, seed: (n * 4 + j) as u64 };
        let v = solve(&site); rooms += 1;
        assert!(!v.lamps.is_empty(), "{} has no light", i.id);
        most = most.max(v.lamps.len());
        for l in &v.lamps {
            assert!(l.at.iter().chain(l.half.iter()).chain([&l.power]).all(|q| q.is_finite()) && l.power >= 0.0 && l.tint < 8, "{}: {:?}", i.id, l.at);
            assert!(l.at[0] > -0.01 && l.at[0] < w + 0.01 && l.at[2] > -0.01 && l.at[2] < d + 0.01 && l.at[1] < h + 0.01, "{}: a lamp outside the room at {:?}", i.id, l.at);
            if l.bare && !l.point { assert!(l.at[1] > HEAD - 0.75, "{}: a lamp hangs at {:.2} m", i.id, l.at[1]) }
        }
        let s = v.scheme.unwrap();
        for q in [s.general, s.accent].into_iter().flatten() { *used.entry(q).or_default() += 1 }
        looks.insert(format!("{:?}{:?}{:?}{}{}{:.1}{:.1}", s.general, s.accent, s.tint, s.guide, s.signal, s.size, s.spread));
    } }
    println!("{rooms} rooms, {} looks, at most {most} lamps, {used:?}", looks.len());
    for s in GENERAL.iter().chain(ACCENT.iter()) { assert!(used.get(s).copied().unwrap_or(0) > 0, "{s:?} is never used") }
    assert!(looks.len() * 100 > rooms * 97, "only {} looks in {rooms} rooms", looks.len());
    assert!(most <= 110, "{most} lamps in one room");
    assert!(vitruvian::light::looks() > 1_000_000_000);
}

#[test]
fn a_slide_ends_on_deep_water_with_a_ladder_out() {
    use vitruvian::flume::{landing, AHEAD, DEEP, PROFILE};
    // It only goes down, never steeper than one in four, and it lies on the water at the end.
    for q in PROFILE.windows(2) { let s = (q[0].1 - q[1].1) / (q[1].0 - q[0].0); assert!(s >= 0.0 && s < 0.25, "{s}") }
    assert_eq!(PROFILE[4].1, 0.0);
    for dir in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] { for (n, free) in [5.0, 9.0, 17.0, 9.0, 17.0, 30.0].into_iter().enumerate() {
        let l = landing([40.0, 60.0], dir, free, 2.0, n as u64);
        let out = |t: f64| [40.0 + dir[0] * t, 60.0 + dir[1] * t];
        let deep = |p: [f64; 2]| l.cuts.iter().filter(|c| p[0] > c[0] && p[0] < c[1] && p[1] > c[4] && p[1] < c[5]).map(|c| -c[2]).fold(0.0, f64::max);
        for i in 0..8 { let t = -0.7 + i as f64 * (AHEAD - 1.4) / 8.0; assert!(deep(out(t)) >= DEEP, "{free}: only {} m deep {t} m out", deep(out(t))) }
        let far = l.water; let reach = (far[1] - far[0]).max(far[3] - far[2]); assert!(reach >= 8.0 && reach <= free.max(5.7) + 3.7);
        assert_eq!(l.parts.iter().filter(|p| p.shape == Shape::Ladder).count(), 1);
        let p = l.parts.iter().find(|p| p.shape == Shape::Ladder).unwrap(); assert_eq!(p.p[1], dir[0] + dir[1]);
        assert!(l.parts.iter().all(|p| p.b[0] <= p.b[1] && p.b[2] < p.b[3] && p.b[4] <= p.b[5]));
    } }
}

#[test]
fn every_wall_has_a_line_and_no_door_is_lost() {
    use vitruvian::{math::Rng, outline::{inset, lines, outside, parts, RULES}};
    let mut seen = std::collections::HashSet::new();
    let mut count = std::collections::HashMap::new();
    for n in 0..3000u64 {
        let mut rng = Rng::new(n * 77 + 5);
        let (w, d) = ([5.0, 10.0, 22.0, 34.0][n as usize % 4], [10.0, 22.0, 10.0, 34.0, 46.0][n as usize / 4 % 5]);
        let c = rng.range(1.5, w - 1.5); let e = rng.range(1.5, d - 1.5);
        let keep = vec![[c - 1.2, c + 1.2, 0.0, 1.9], [w - 1.9, w, e - 1.2, e + 1.2], [w - c - 1.2, w - c + 1.2, d - 1.9, d]].into_iter().map(|k: [f64; 4]| [k[0].max(0.0), k[1].min(w), k[2].max(0.0), k[3].min(d)]).collect::<Vec<_>>();
        let (l, rules) = lines(w, d, &keep, &mut rng);
        for r in &rules { *count.entry(format!("{r:?}")).or_insert(0) += 1 }
        for q in &l { for p in q.windows(2) { assert!(p[1][0] > p[0][0] && p[0][1] >= 0.0 && p[0][1].is_finite()) } }
        for k in &keep { for i in 0..5 { for j in 0..5 { let (x, z) = (k[0] + (k[1] - k[0]) * i as f64 / 4.0, k[2] + (k[3] - k[2]) * j as f64 / 4.0); assert!(!outside(&l, w, d, x.clamp(0.001, w - 0.001), z.clamp(0.001, d - 0.001)), "{n} {rules:?}: a wall in front of a door") } } }
        // Everybody gets from the first door to the others, half a metre at a time.
        let g = 0.5; let (nx, nz) = ((w / g) as usize, (d / g) as usize);
        let open = |i: usize| !outside(&l, w, d, ((i % nx) as f64 + 0.5) * g, ((i / nx) as f64 + 0.5) * g);
        let cell = |k: &[f64; 4]| ((((k[0] + k[1]) * 0.5 / g) as usize).min(nx - 1)) + ((((k[2] + k[3]) * 0.5 / g) as usize).min(nz - 1)) * nx;
        let mut been = vec![false; nx * nz]; let mut q = vec![cell(&keep[0])]; been[q[0]] = true;
        while let Some(i) = q.pop() { let (x, z) = (i % nx, i / nx); for (a, b) in [(x.wrapping_sub(1), z), (x + 1, z), (x, z.wrapping_sub(1)), (x, z + 1)] { if a < nx && b < nz { let j = a + b * nx; if !been[j] && open(j) { been[j] = true; q.push(j) } } } }
        for k in &keep { assert!(been[cell(k)], "{n} {w}x{d} {rules:?}: a door nobody reaches") }
        // What is built is what was drawn.
        for p in parts(&l, w, d, 5.0, vitruvian::insides::Stuff::Stone) { assert!(p.b[0] > -1e-6 && p.b[1] < w + 1e-6 && p.b[4] > -1e-6 && p.b[5] < d + 1e-6 && p.b.iter().chain(&p.p).all(|v| v.is_finite()), "{n} {rules:?} {p:?}") }
        seen.insert((0..24).map(|i| { let t = (i / 4) as f64 / 6.0 + 0.08; (inset(&l[i % 4], t * if i % 4 < 2 { w } else { d }) * 4.0) as i64 }).collect::<Vec<_>>());
    }
    assert_eq!(count.len(), RULES.len(), "{count:?}");
    assert!(seen.len() > 2300, "only {} plans of 3000 differ", seen.len());
}

#[test]
fn no_two_slides_run_alike_and_none_is_too_steep() {
    use vitruvian::{flume::{course, mood, turn, LEAST, STEEP}, math::Rng};
    for n in 0..4000u64 {
        let mut rng = Rng::new(n); let m = mood(&mut rng); let hand = if n % 2 == 0 { 1 } else { -1 };
        let mut c = vec![[6.0, 6.0]]; let mut dir = [1.0f64, 0.0];
        let cells = 2 + rng.below(9);
        for i in 1..cells { if i > 1 { match turn(m, hand, i, &mut rng) { 1 => dir = [dir[1], -dir[0]], -1 => dir = [-dir[1], dir[0]], _ => {} } } let q: [f64; 2] = c[i - 1]; c.push([q[0] + dir[0] * 12.0, q[1] + dir[1] * 12.0]) }
        let down = (cells as f64 * 12.0 * rng.range(0.08, 0.5)).max(3.0);
        let k = course(m, cells, 12.0, down, &mut rng);
        assert!((k.fall[cells * 2] - down).abs() < 1e-6);
        for q in k.fall.windows(2) { let s = (q[1] - q[0]) / 6.0; assert!(s >= LEAST * 0.5 && s <= STEEP * 1.15, "{m:?} {s}") }
        let l = k.line(&c, [1.0, 0.0], 12.0);
        assert_eq!(l.len(), cells * 2 - 1);
        // The pipe, 2.3 m wide to each side, stays in the cells it was given.
        for (i, p) in l.iter().enumerate() { let q = c[i / 2]; assert!((p[0] - q[0]).abs() <= 6.01 && (p[2] - q[1]).abs() <= 6.01, "{m:?}"); if i % 2 == 0 { assert!((p[0] - q[0]).abs() < 3.4 && (p[2] - q[1]).abs() < 3.4, "{m:?} {p:?} {q:?}") } }
    }
}

#[test]
fn a_scene_is_one_place_in_a_room_of_any_size() {
    use vitruvian::venue::scene;
    let mut made = std::collections::BTreeMap::new();
    for i in INSIDES { if scene::of(i.id).is_none() { continue } for (w, d, h) in [(10.0, 10.0, 3.4), (22.0, 10.0, 5.0), (22.0, 34.0, 8.0), (34.0, 22.0, 12.0), (46.0, 34.0, 14.0)] { for seed in 0..6 {
        let v = solve(&site(i.id, None, w, d, h, seed));
        assert!(v.checks.iter().filter(|c| c.rule.starts_with("inside.")).all(|c| c.ok), "{} {w}x{d}x{h} seed {seed}", i.id);
        assert!(v.parts.len() < 6000, "{} {w}x{d}x{h} has {} parts", i.id, v.parts.len());
        *made.entry(i.id).or_insert(0) += v.argued.iter().any(|a| a.starts_with("scene")) as usize;
    } } }
    println!("{made:?}");
    // Every one of them has to happen, or it is only a name.
    for (id, n) in &made { assert!(*n >= 4, "{id} was drawn as a scene {n} times in 30") }
}
