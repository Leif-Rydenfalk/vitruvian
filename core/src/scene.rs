//! Rooms that are one place, and not bays with things in them.
//!
//! `venue` fills a room bay by bay. That gives halls and stores, but never
//! the pool with its row of columns on one side and its balcony on the other:
//! what makes such a place is how a few large parts stand to each other. Here
//! a place is a set of proportions. Each is solved for the room that is there,
//! so the same scene is a corridor beside a plunge bath in ten metres and a
//! colonnade along a lake in forty-six.
//!
//! u runs along the long side of the room, v across it. The proportions were
//! read by eye from pictures of empty places; the safety of a way through is
//! walked and measured like that of any other room.

use super::*;
use crate::light::glow;

/// Which scene an inside is, if it is one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene { Baths, Metro, Frames, Underpass, Atrium, Platform }

pub fn of(id: &str) -> Option<Scene> {
    Some(match id {
        "hotel-pool" | "pool-hall" | "infinity-pool" | "pool-palace" => Scene::Baths,
        "metro-vault" | "bunker-metro" => Scene::Metro,
        "endless-frames" | "enfilade" | "hotel-corridor" | "school-corridor" => Scene::Frames,
        "subway-flooded" => Scene::Underpass,
        "mall-atrium" | "hotel-lobby" | "motel-court" | "sky-lobby" | "columbarium" => Scene::Atrium,
        "platform" | "tram-depot" => Scene::Platform,
        _ => return None,
    })
}

/// Everything a scene needs to know about its room.
struct Room { t: Turn, hu: f64, hv: f64, h: f64, r: &'static Inside, flux: f64 }

impl Hand<'_> {
    /// The floor that has to stay free, seen along the room: u0, u1, v0, v1.
    fn kept(&self, t: &Turn) -> Vec<[f64; 4]> {
        self.site.keep.iter().map(|k| {
            let q = [(k[0], k[2]), (k[1], k[3])].map(|(x, z)| { let (dx, dz) = (x - t.c[0], z - t.c[1]); (dx * t.d[0] + dz * t.d[1], dz * t.d[0] - dx * t.d[1]) });
            [q[0].0.min(q[1].0), q[0].0.max(q[1].0), q[0].1.min(q[1].1), q[0].1.max(q[1].1)]
        }).collect()
    }
    /// A slab with an oval taken out of it, from above.
    fn oval(&mut self, m: &Room, u: (f64, f64), y: (f64, f64), v: (f64, f64), c: (f64, f64), e: (f64, f64), stuff: Stuff) {
        let q = m.t.at(c.0, c.1);
        let (a, b) = if m.t.axis() == 0.0 { (e.0, e.1) } else { (e.1, e.0) };
        self.part(Shape::Bore, true, m.t.span(u, v), y, [1.0, q[0], q[1], a, b], stuff);
    }
    fn loose_shape(&mut self, shape: Shape, m: &Room, u: (f64, f64), y: (f64, f64), v: (f64, f64), p: [f64; 2], stuff: Stuff) { self.part(shape, false, m.t.span(u, v), y, [p[0], p[1], 0.0, 0.0, 0.0], stuff); }
    /// A round tube along u.
    fn tube(&mut self, m: &Room, u: (f64, f64), y: f64, v: f64, q: f64, stuff: Stuff) { self.loose_shape(Shape::Drum, m, u, (y - q, y + q), (v - q, v + q), [m.t.axis(), 0.0], stuff) }
    /// A lamp on a wall whose face is at `v` and looks along `s`.
    fn sconce(&mut self, m: &Room, u: f64, y: f64, v: f64, s: f64, tint: usize, power: f64) {
        let q = m.t.span((u - 0.6, u + 0.6), (v, v + s * 0.6));
        if self.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) { return }
        self.trim(&m.t, (u - 0.07, u + 0.07), (y - 0.16, y + 0.10), (v, v + s * 0.03), Stuff::Steel);
        self.loose_shape(Shape::Egg, m, (u - 0.11, u + 0.11), (y - 0.11, y + 0.11), (v + s * 0.03, v + s * 0.25), [0.0; 2], glow(tint));
        self.round_light(m, u, y + 0.05, v + s * 0.55, 7.5, power, tint);
    }
    fn round_light(&mut self, m: &Room, u: f64, y: f64, v: f64, far: f64, power: f64, tint: usize) {
        let q = m.t.at(u, v);
        self.out.lamps.push(Lamp { at: [q[0], y, q[1]], half: [far, 0.0], power, tint, point: true, bare: true });
    }
    /// A flat lamp in or under a ceiling, with a rim, and what falls from it.
    fn panel(&mut self, m: &Room, u: (f64, f64), y: f64, v: (f64, f64), flux: f64, tint: usize) {
        let e = 0.03;
        self.trim(&m.t, (u.0 - e, u.1 + e), (y, y + 0.05), (v.0 - e, v.1 + e), Stuff::Steel);
        self.trim(&m.t, u, (y - 0.015, y + 0.01), v, glow(tint));
        let q = m.t.span(u, v);
        let half = [((q[1] - q[0]) * 0.5).max(0.12), ((q[3] - q[2]) * 0.5).max(0.12)];
        self.out.lamps.push(Lamp { at: [(q[0] + q[1]) * 0.5, y - 0.02, (q[2] + q[3]) * 0.5], half, power: flux / (half[0] * half[1]), tint, point: false, bare: true });
    }
    /// A column with a foot and a neck.
    fn column(&mut self, m: &Room, u: f64, v: f64, y: (f64, f64), g: f64, round: bool, stuff: Stuff, foot: Stuff) {
        let shape = if round { Shape::Pillar } else { Shape::Block };
        if !self.part(shape, true, m.t.span((u - g, u + g), (v - g, v + g)), y, [0.0; 5], stuff) { return }
        for (a, b, k) in [(y.0, y.0 + 0.14, 0.05), (y.1 - 0.12, y.1, 0.07)] { self.part(shape, false, m.t.span((u - g - k, u + g + k), (v - g - k, v + g + k)), (a, b), [0.0; 5], foot); }
    }
    /// A closed door in its frame, in a wall whose face is at `v`.
    fn shut(&mut self, m: &Room, u: f64, v: f64, s: f64, leaf: Stuff) {
        let q = m.t.span((u - 0.9, u + 0.9), (v, v + s * 0.5));
        if self.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) { return }
        let t = m.t;
        for a in [(u - 0.62, u - 0.5), (u + 0.5, u + 0.62)] { self.trim(&t, a, (0.0, 2.22), (v, v + s * 0.10), Stuff::Steel) }
        self.trim(&t, (u - 0.62, u + 0.62), (2.1, 2.22), (v, v + s * 0.10), Stuff::Steel);
        self.trim(&t, (u - 0.5, u + 0.5), (0.0, 2.1), (v, v + s * 0.035), leaf);
        self.trim(&t, (u + 0.34, u + 0.40), (0.98, 1.04), (v + s * 0.035, v + s * 0.12), Stuff::Chrome);
        self.trim(&t, (u - 0.5, u + 0.5), (0.0, 0.22), (v + s * 0.035, v + s * 0.042), Stuff::Steel);
    }
}

/// So many equal bays as come nearest to `want` metres.
fn bays(len: f64, want: f64) -> (usize, f64) { let n = (len / want).round().max(1.0); (n as usize, len / n) }

/// The room as one scene, or nothing if this scene does not fit it.
pub fn compose(site: &Site, a: &Agreed, rng: &mut Rng) -> Option<Venue> {
    let r = inside(&site.inside);
    let scene = of(r.id)?;
    let (w, d, h) = (site.width, site.depth, site.height);
    if w.min(d) < 8.0 || h < 2.8 { return None }
    let along = if w > d + 0.5 { true } else if d > w + 0.5 { false } else { rng.chance(0.5) };
    let dir = if along { DIRS[0] } else { DIRS[1] };
    let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let (hu, hv) = if along { (w * 0.5, d * 0.5) } else { (d * 0.5, w * 0.5) };
    let m = Room { t: Turn { c: [w * 0.5, d * 0.5], d: [dir[0] * s, dir[1] * s] }, hu, hv, h, r, flux: a.light * 0.0235 * w * d };
    let mut form = Form::flat(site);
    let mut o = Hand { site, out: Venue { levels: 1, ..Default::default() }, rng: Rng::new(rng.next()), loose: 0, y: 0.0 };
    let done = match scene {
        Scene::Baths => baths(&mut o, &m),
        Scene::Metro => metro(&mut o, &m, &mut form),
        Scene::Frames => frames(&mut o, &m),
        Scene::Underpass => underpass(&mut o, &m, a),
        Scene::Atrium => atrium(&mut o, &m),
        Scene::Platform => platform(&mut o, &m),
    };
    if !done { return None }
    let mut out = o.out;
    out.argued.push(format!("scene: {scene:?}"));
    out.lamps.retain(|l| l.at[0] > 0.02 && l.at[2] > 0.02 && l.at[0] < w - 0.02 && l.at[2] < d - 0.02 && l.at[1] <= form.ceiling(l.at[0], l.at[2]) + 0.05);
    if out.lamps.is_empty() { return None }
    let p = Plan { nx: 1, nz: 1, b: [w, d], h: vec![0.0], used: vec![false], fixed: vec![false], flights: vec![] };
    let (doors, floor) = walk(site, &out.parts, &p);
    let shut = doors.iter().filter(|x| !**x).count();
    if shut > 0 || !floor.iter().all(|x| *x) { return None }
    out.checks.push(Found { rule: "inside.doors", value: 0.0, ok: true });
    out.checks.push(Found { rule: "inside.levels", value: 0.0, ok: true });
    out.form = Some(form);
    Some(out)
}

/// A walk with columns on one side, and beyond them the water. Over the walk the ceiling is low;
/// over the water it is as high as the house, and a balcony goes round it with an oval hole for the light.
fn baths(o: &mut Hand, m: &Room) -> bool {
    if !o.site.dig { return false }
    let (t, hu, hv, h) = (m.t, m.hu, m.hv, m.h);
    let (wall, sky) = (m.r.stuff[1], m.r.stuff[2]);
    let cool = if o.rng.chance(0.6) { 7 } else { 1 };
    let warm = if m.r.tint == 0 || o.rng.chance(0.6) { 0 } else { m.r.tint };
    let walk_w = (hv * 2.0 * o.rng.range(0.24, 0.34)).clamp(2.6, 6.0);
    let edge = -hv + walk_w;
    let low = (h - 0.7).min(o.rng.range(2.9, 3.6)).max(2.8).max(o.site.head);
    let split = h - low > 0.9;
    let (n, b) = bays(hu * 2.0, o.rng.range(4.2, 6.2));
    // The low ceiling over the walk, with its face towards the water.
    if split { o.block(&t, (-hu, hu), (low, h), (-hv, edge + 0.25), sky); o.trim(&t, (-hu, hu), (low - 0.06, low + 0.22), (edge + 0.25, edge + 0.29), wall) }
    let top = if split { low } else { h };
    let g = o.rng.range(0.28, 0.46);
    let round = o.rng.chance(0.75);
    for i in 0..=n { let u = (-hu + b * i as f64).clamp(-hu + g + 0.02, hu - g - 0.02); if i > 0 && i < n { o.column(m, u, edge, (0.0, top), g, round, wall, Stuff::PoolTile) } }
    // The walk: doors that do not open, a lamp between each two, panels in the ceiling down its middle.
    let leaf = o.any(&[Stuff::Wood, Stuff::Dark, Stuff::Blue]);
    let each = m.flux * 0.40 / n as f64;
    for i in 0..n {
        let u = -hu + b * (i as f64 + 0.5);
        o.shut(m, u, -hv, 1.0, leaf);
        o.sconce(m, u + b * 0.5, 2.05, -hv, 1.0, warm, 0.62);
        if !o.rng.chance(0.18) { o.panel(m, (u - 0.6, u + 0.6), top - 0.02, (-hv + walk_w * 0.5 - 0.3, -hv + walk_w * 0.5 + 0.3), each, if warm == 0 { 0 } else { 4 }) }
    }
    // The water. It keeps a deck round itself, and its long sides are never quite straight.
    let deck = o.rng.range(1.5, 2.2);
    let (u0, u1) = (-hu + deck + 0.6, hu - deck - 0.6);
    let (v0, v1) = (edge + g + deck * 0.75, hv - deck);
    // Where a door opens on the water, the water draws back: on the side where that costs least.
    let (mut u0, mut u1, mut v1) = (u0, u1, v1);
    for k in o.kept(&t) {
        if k[0] >= u1 || k[1] <= u0 || k[2] >= v1 || k[3] <= v0 { continue }
        let cost = [(k[1] + 0.2 - u0) * (v1 - v0), (u1 - k[0] + 0.2) * (v1 - v0), (v1 - k[2] + 0.2) * (u1 - u0)];
        if cost[2] <= cost[0] && cost[2] <= cost[1] { v1 = k[2] - 0.2 } else if cost[0] <= cost[1] { u0 = k[1] + 0.2 } else { u1 = k[0] - 0.2 }
    }
    let (cu, cv, ru, rv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5, (u1 - u0) * 0.5, (v1 - v0) * 0.5);
    if rv < 1.3 || ru < 2.0 { return false }
    let deep = -1.5;
    let q = t.span((u0, u1), (v0, v1));
    if !o.part(Shape::Cut, true, q, (deep, 0.3), [0.0; 5], Stuff::PoolTile) { return false }
    let kind = o.rng.below(3);
    if kind == 0 { o.oval(m, (u0, u1), (deep, 0.0), (v0, v1), (cu, cv), (ru, rv), Stuff::PoolTile) }
    else if kind == 1 { let k = rv.min(ru * 0.8); o.oval(m, (u1 - k, u1), (deep, 0.0), (v0, v1), (u1 - k, cv), (k, rv), Stuff::PoolTile) }
    // Broad steps out of it at one end, over the whole width.
    for i in 0..2 { let k = u0 + 0.6 * (2 - i) as f64; o.block(&t, (u0, k + if kind == 0 { ru * 0.25 } else { 0.0 }), (deep, deep + 0.5 * (i + 1) as f64), (v0, v1), Stuff::PoolTile); }
    o.out.water.push([q[0], q[1], q[2], q[3], -0.14]);
    // A rim of another colour where the deck ends, for the straight ones.
    if kind != 0 { let k = if kind == 1 { rv.min(ru * 0.8) } else { 0.0 }; for v in [(v0 - 0.3, v0), (v1, v1 + 0.3)] { o.trim(&t, (u0, u1 - k), (0.0, 0.025), v, Stuff::Blue) } }
    // Two bent tubes and the rungs between them. What climbs is the ladder; the tubes are only seen.
    let lu = cu + ru * 0.05;
    for s in [-0.24, 0.24] { let u = lu + s; for v in [v0 + 0.10, v0 - 0.42] { o.loose_shape(Shape::Pillar, m, (u - 0.022, u + 0.022), (if v > v0 { -1.1 } else { 0.0 }, 0.82), (v - 0.022, v + 0.022), [0.0; 2], Stuff::Chrome) } o.loose_shape(Shape::Drum, m, (u - 0.022, u + 0.022), (0.80, 0.844), (v0 - 0.44, v0 + 0.12), [2.0 - t.axis(), 0.0], Stuff::Chrome) }
    for i in 0..4 { let y = -1.0 + 0.28 * i as f64; o.trim(&t, (lu - 0.24, lu + 0.24), (y, y + 0.03), (v0 + 0.07, v0 + 0.13), Stuff::Chrome) }
    { let q = t.span((lu - 0.5, lu + 0.5), (v0 + 0.02, v0 + 0.6)); let (ax, sg) = if t.axis() == 0.0 { (2.0, -t.d[0]) } else { (0.0, t.d[1]) }; o.part(Shape::Ladder, false, q, (deep, 0.0), [ax, sg, 0.0, 0.0, 0.0], Stuff::Chrome); }
    // Lamps under water, so that the pool itself lights the room.
    let k = bays(ru * 2.0, 5.0).0;
    for i in 0..k { let u = u0 + ru * 2.0 * (i as f64 + 0.5) / k as f64; let e = if kind == 0 { let x = (u - cu) / ru; rv * root((1.0 - x * x).max(0.0)) } else if kind == 1 && u > u1 - rv { rv * 0.5 } else { rv }; o.round_light(m, u, -0.55, cv + e - 0.5, 8.0, 0.75, cool); o.loose_shape(Shape::Egg, m, (u - 0.13, u + 0.13), (-0.68, -0.42), (cv + e - 0.20, cv + e - 0.04), [0.0; 2], glow(cool)); }
    // The balcony, if the house is high enough for it: its hole is the shape of the water, a little larger.
    let up = low + 0.45;
    if split && h > up + 2.4 && hv > 7.0 {
        let k = o.rng.range(0.4, 1.1);
        let (eu, ev) = ((ru + k).min(hu - 0.9), (rv + k).min((hv - edge) * 0.5));
        o.oval(m, (-hu, hu), (low, up), (edge + 0.29, hv), (cu, cv), (eu, ev), sky);
        // Up to it by a ladder at the end of the oval.
        let e = cu + eu;
        if e + 0.9 < hu { let q = t.span((e - 0.62, e - 0.04), (cv - 0.5, cv + 0.5)); let (ax, sg) = if t.axis() == 0.0 { (0.0, t.d[0]) } else { (2.0, t.d[1]) }; o.part(Shape::Ladder, false, q, (0.0, up), [ax, sg, 0.0, 0.0, 0.0], Stuff::Chrome);
            for s in [-0.25, 0.25] { o.loose_shape(Shape::Pillar, m, (e - 0.12, e - 0.07), (0.0, up + 0.9), (cv + s - 0.025, cv + s + 0.025), [0.0; 2], Stuff::Chrome) }
            let mut y = 0.3; while y < up { o.trim(&t, (e - 0.115, e - 0.075), (y, y + 0.035), (cv - 0.25, cv + 0.25), Stuff::Chrome); y += 0.3 }
            o.spot(&t, hu - 0.8, hv - 0.9, up, 3); o.spot(&t, -hu + 0.9, hv - 0.9, up, 2) }
        for i in 1..n { let u = -hu + b * i as f64; let x: f64 = (u - cu) / eu; if x.abs() < 1.0 { let v = cv + ev * root(1.0 - x * x) + g + 0.35; if v < hv - g - 0.1 { o.column(m, u, v, (0.0, low), g, round, wall, Stuff::PoolTile) } } }
    }
    // A band of small tiles at the height of a hand, all round the water, and dark windows high up.
    let y = 1.55;
    let (k, s) = bays(hu * 2.0, 0.42);
    for i in 0..k { let u = -hu + s * i as f64; o.trim(&t, (u, u + s * 0.5), (y, y + 0.2), (hv - 0.012, hv), Stuff::Blue); o.trim(&t, (u + s * 0.5, u + s), (y + 0.2, y + 0.4), (hv - 0.012, hv), Stuff::Blue) }
    for i in 0..n { let u = -hu + b * (i as f64 + 0.5); o.sconce(m, u - b * 0.5, 2.35, hv, -1.0, warm, 0.7);
        let (a, c) = if split && h > up + 2.4 { (up + 0.9, (up + 2.3).min(h - 0.3)) } else { (2.8, (h - 0.35).min(4.6)) };
        if c - a > 0.6 { o.trim(&t, (u - b * 0.36, u + b * 0.36), (a, c), (hv - 0.02, hv), Stuff::Pane); for q in [(u - b * 0.36 - 0.05, u - b * 0.36), (u - 0.03, u + 0.03), (u + b * 0.36, u + b * 0.36 + 0.05)] { o.trim(&t, q, (a - 0.05, c + 0.05), (hv - 0.07, hv), Stuff::Dark) } for q in [(a - 0.05, a), (c, c + 0.05)] { o.trim(&t, (u - b * 0.36, u + b * 0.36), q, (hv - 0.07, hv), Stuff::Dark) } } }
    // What was left on the deck, all in one line and facing the water.
    let k = o.rng.below(4) + 1;
    for i in 0..k { let u = cu - ru * 0.6 + 1.5 * i as f64; let v = hv - deck * 0.5; o.block(&t, (u - 0.32, u + 0.32), (0.26, 0.34), (v - 0.62, v + 0.62), Stuff::White); for q in [-0.5, 0.45] { o.trim(&t, (u - 0.3, u + 0.3), (0.0, 0.26), (v + q, v + q + 0.05), Stuff::White) } }
    o.spot(&t, cu + ru * 0.5, cv, deep, 2);
    o.spot(&t, hu - 0.7, -hv + 0.8, 0.0, 1);
    true
}

/// A vault, ribs across it, and lines of light that run away from you.
fn metro(o: &mut Hand, m: &Room, form: &mut Form) -> bool {
    let (t, hu, hv, h) = (m.t, m.hu, m.hv, m.h);
    if h < 4.0 { return false }
    form.cover = Cover::Barrel;
    form.spring = (h - hv * o.rng.range(0.7, 1.0)).max(o.site.head.max(2.6)).min(h - 0.8);
    let parts = form.parts(m.r);
    o.out.parts.extend(parts);
    let roof = |v: f64| { let q = t.at(0.0, v); form.ceiling(q[0], q[1]) };
    let tint = if m.r.id == "bunker-metro" { 2 } else { 4 };
    let lines = if hv > 7.0 { 5 } else { 3 };
    let (n, b) = bays(hu * 2.0, o.rng.range(2.4, 3.4));
    let each = m.flux * 0.8 / (n * lines) as f64;
    let wide = o.rng.range(0.07, 0.15);
    let gap = o.rng.range(0.06, 0.4);
    let reach = o.rng.range(0.5, 0.72);
    for i in 0..n { let u = -hu + b * i as f64;
        for j in 0..lines { let v = hv * reach * (j as f64 * 2.0 / (lines - 1) as f64 - 1.0); let y = roof((v.abs() + wide) * if v < 0.0 { -1.0 } else { 1.0 }) - 0.10; if o.rng.chance(0.05) { continue } o.panel(m, (u + gap * 0.5, u + b - gap * 0.5), y, (v - wide, v + wide), each, tint) }
        // Ribs: short straight pieces that follow the curve.
        if i > 0 && i % 2 == 0 { let k = 18; for j in 0..k { let (a, c) = (hv * (j as f64 * 2.0 / k as f64 - 1.0), hv * ((j + 1) as f64 * 2.0 / k as f64 - 1.0)); let (p, q) = (roof(a), roof(c)); let y = p.min(q); o.trim(&t, (u - 0.09, u + 0.09), ((y - 0.05).max(form.spring - 0.3), (y + (p - q).abs() + 0.02).min(h)), (a, c), Stuff::Steel) } }
    }
    // Benches cut from the wall, ducts above them, slabs of another stone below.
    for s in [-1.0, 1.0] { let v = s * hv;
        o.tube(m, (-hu, hu), form.spring - 0.25, v - s * 0.32, 0.24, Stuff::Steel);
        let (k, e) = bays(hu * 2.0, 1.2);
        for i in 0..k { let u = -hu + e * i as f64; let q = t.span((u, u + e), (v - s * 0.4, v)); if o.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) { continue } o.trim(&t, (u + 0.012, u + e - 0.012), (0.0, 0.95), (v - s * 0.05, v), Stuff::Dark); if i % 6 < 4 { o.block(&t, (u, u + e), (0.38, 0.46), (v - s * 0.50, v - s * 0.05), m.r.stuff[0]); if i % 2 == 0 { o.trim(&t, (u + 0.1, u + 0.2), (0.0, 0.38), (v - s * 0.45, v - s * 0.05), Stuff::Steel) } } }
    }
    // The floor repeats the lines of the ceiling in short strokes.
    let (k, e) = bays(hu * 2.0, 1.5);
    for i in 0..k { let u = -hu + e * i as f64; for j in 0..lines { let v = hv * reach * 0.8 * (j as f64 * 2.0 / (lines - 1) as f64 - 1.0); o.trim(&t, (u + 0.1, u + e * 0.72), (0.0, 0.012), (v - 0.035, v + 0.035), Stuff::White) } }
    o.spot(&t, hu - 1.0, hv - 1.0, 0.0, 1);
    true
}

/// The same frame again and again, so that the far end is a picture of the near one.
fn frames(o: &mut Hand, m: &Room) -> bool {
    let (t, hu, hv, h) = (m.t, m.hu, m.hv, m.h);
    let (n, b) = bays(hu * 2.0, o.rng.range(2.8, 4.2));
    if n < 3 { return false }
    // How many ways run beside each other: one in a narrow room, up to four in a wide one.
    let (ways, lane) = bays(hv * 2.0, o.rng.range(5.6, 8.0));
    let low = (h - 0.3).min(o.rng.range(2.75, 3.4)).max(2.6).max(o.site.head);
    if low > h - 0.15 { return false }
    let deep = o.rng.range(0.16, 0.34);
    let pier = lane * o.rng.range(0.13, 0.20);
    let (wall, foot) = (m.r.stuff[1], m.r.stuff[3]);
    let homely = matches!(m.r.family, 3 | 8);
    let each = m.flux * 0.9 / ((n - 1) * ways) as f64;
    let tint = m.r.tint;
    // Between the frames the ceiling is a tray with a lamp in it.
    if h - low > 0.5 { let y = low + 0.45; if h - y > 0.1 { o.block(&t, (-hu, hu), (y, h), (-hv, hv), m.r.stuff[2]); } }
    let up = (low + 0.45).min(h);
    for i in 1..n { let u = -hu + b * i as f64;
        for j in 0..=ways { let v = -hv + lane * j as f64; let (a, c) = ((v - pier).max(-hv), (v + pier).min(hv));
            if !o.block(&t, (u - deep, u + deep), (0.0, low), (a, c), wall) { continue }
            o.trim(&t, (u - deep - 0.02, u + deep + 0.02), (0.0, 0.85), ((a - 0.02).max(-hv), (c + 0.02).min(hv)), foot);
            o.trim(&t, (u - deep - 0.035, u + deep + 0.035), (0.85, 0.90), ((a - 0.035).max(-hv), (c + 0.035).min(hv)), if homely { Stuff::Gold } else { Stuff::Steel }) }
        o.block(&t, (u - deep, u + deep), (low, up), (-hv, hv), wall);
        o.trim(&t, (u - deep - 0.03, u + deep + 0.03), (low - 0.10, low), (-hv, hv), foot);
    }
    for i in 0..n { let u = -hu + b * (i as f64 + 0.5);
        for j in 0..ways { let v = -hv + lane * (j as f64 + 0.5);
            if homely { o.tube_ring(m, u, up - 0.16, v, 0.26, tint); o.round_light(m, u, up - 0.30, v, 7.0, 0.95, tint) }
            else if i > 0 && !o.rng.chance(0.08) { let e = (b * 0.5 - deep - 0.12).min(0.9); o.panel(m, (u - e, u + e), up - 0.02, (v - 0.32, v + 0.32), each, tint) } }
        // Runner, or the rail that keeps left from right.
        for j in 0..ways { let v = -hv + lane * (j as f64 + 0.5); if homely { o.trim(&t, (u - b * 0.5, u + b * 0.5), (0.0, 0.014), (v - 0.85, v + 0.85), if m.r.id == "hotel-corridor" { Stuff::Ornate } else { Stuff::Red }) } else if lane > 5.5 && i % 5 != 2 && i > 0 && i + 1 < n { o.tube(m, (u - b * 0.5, u + b * 0.5), 0.95, v, 0.025, Stuff::Chrome); o.loose_shape(Shape::Pillar, m, (u - 0.025, u + 0.025), (0.0, 0.95), (v - 0.025, v + 0.025), [0.0; 2], Stuff::Chrome) } }
        for s in [-1.0, 1.0] { if homely || i % 3 == 1 { o.shut(m, u, s * hv, -s, if homely { Stuff::Wood } else { Stuff::Blue }) } else { o.trim(&t, (u - b * 0.3, u + b * 0.3), (1.0, 2.2), (s * hv - s * 0.04, s * hv), Stuff::Pane) } }
    }
    o.spot(&t, hu - 0.8, hv - 0.8, 0.0, 1);
    true
}

/// Low, tiled, lit from both edges of its ceiling, with a rail on each side and water where the floor was.
fn underpass(o: &mut Hand, m: &Room, a: &Agreed) -> bool {
    let (t, hu, hv, h) = (m.t, m.hu, m.hv, m.h);
    let (ways, lane) = bays(hv * 2.0, o.rng.range(5.4, 7.6));
    let low = h.min(o.rng.range(2.7, 3.3)).max(o.site.head.max(2.6)).min(h);
    if h - low > 0.2 { o.block(&t, (-hu, hu), (low, h), (-hv, hv), m.r.stuff[2]); }
    let y = if h - low > 0.2 { low } else { h };
    let (n, b) = bays(hu * 2.0, o.rng.range(3.4, 4.6));
    let tint = if o.rng.chance(0.75) { m.r.tint } else { o.any(&[1, 5, 7]) };
    // Walls between the ways, open where one crosses to the next.
    let gate = o.rng.below(3);
    for j in 1..ways { let v = -hv + lane * j as f64; for i in 0..n { if (i + gate) % 3 == 0 { continue } let u = -hu + b * i as f64; o.block(&t, (u, u + b), (0.0, y), (v - 0.2, v + 0.2), m.r.stuff[1]); } }
    for j in 0..ways { let c = -hv + lane * (j as f64 + 0.5); let e = lane * 0.5 - if ways > 1 { 0.2 } else { 0.0 };
        for i in 0..n { let u = -hu + b * (i as f64 + 0.5);
            for s in [-1.0, 1.0] { let v = c + s * (if (s > 0.0 && j + 1 == ways) || (s < 0.0 && j == 0) { lane * 0.5 } else { e });
                let solid = (s > 0.0 && j + 1 == ways) || (s < 0.0 && j == 0) || (i + gate) % 3 != 0;
                // The lamp in the corner under the ceiling, in a box of steel.
                o.trim(&t, (u - 0.75, u + 0.75), (y - 0.16, y), (v - s * 0.34, v), Stuff::Steel);
                if !o.rng.chance(0.12) { o.trim(&t, (u - 0.68, u + 0.68), (y - 0.18, y - 0.155), (v - s * 0.31, v - s * 0.05), glow(tint)); o.round_light(m, u, y - 0.42, v - s * 0.5, 7.0, 0.62 + a.light * 0.5, tint) }
                let q = t.span((u - b * 0.5, u + b * 0.5), (v - s * 0.4, v)); if !solid || o.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) { continue }
                for k in [0.72, 0.98] { o.tube(m, (u - b * 0.5, u + b * 0.5), k, v - s * 0.12, 0.024, Stuff::Chrome) }
                for k in [-0.3, 0.3] { let x = u + b * k; o.trim(&t, (x - 0.02, x + 0.02), (0.66, 1.02), (v - s * 0.10, v), Stuff::Steel) }
                if i % 2 == 0 { let f = o.any(&[Stuff::Pane, Stuff::Blue, Stuff::Dark, Stuff::Red]); let k = o.rng.range(0.42, 0.7); o.trim(&t, (u - k - 0.05, u + k + 0.05), (1.22, 2.22), (v - s * 0.05, v), Stuff::Steel); o.trim(&t, (u - k, u + k), (1.27, 2.17), (v - s * 0.06, v - s * 0.05), f) }
            } }
        // Pipes that found their own way.
        let v = c + lane * o.rng.range(-0.2, 0.2); o.tube(m, (-hu, hu), y - 0.12, v, 0.06, Stuff::Steel); o.tube(m, (-hu, hu), y - 0.10, v + 0.16, 0.035, Stuff::Rust);
    }
    o.out.water.push([0.0, o.site.width, 0.0, o.site.depth, a.wet.max(0.24)]);
    o.spot(&t, hu - 0.9, hv - 0.9, 0.0, 1);
    true
}

/// A hall with its floors round it: columns at the edge of the hole, a stair up, and planters below.
fn atrium(o: &mut Hand, m: &Room) -> bool {
    let (t, hu, hv, h) = (m.t, m.hu, m.hv, m.h);
    let storey = ceil((o.site.head + 0.5) * 2.0).max(7.0) * 0.5;
    if h < storey + 2.6 || hv < 7.0 { return false }
    let floors = (((h - 2.4) / storey) as usize).clamp(1, 4);
    let slab = 0.5;
    let wide = (hv * o.rng.range(0.32, 0.46)).clamp(2.6, 5.5);
    let (wall, foot) = (m.r.stuff[1], m.r.stuff[3]);
    let oval = o.rng.chance(0.35);
    let step = if o.rng.chance(0.4) { o.rng.range(0.3, 0.8) } else { 0.0 };
    let (n, b) = bays((hu - wide) * 2.0, o.rng.range(4.6, 6.4));
    let (k, c) = bays((hv - wide) * 2.0, o.rng.range(4.6, 6.4));
    let g = o.rng.range(0.26, 0.4);
    let round = o.rng.chance(0.7);
    let tint = m.r.tint;
    let each = m.flux * 0.55 / (floors * (n + k) * 2) as f64;
    let run = 0.55;
    let steps = (storey / 0.5) as usize;
    let long = steps as f64 * run;
    if long + 2.0 > (hu - wide) * 2.0 { return false }
    for f in 1..=floors {
        let y = storey * f as f64;
        let e = wide + step * (f - 1) as f64;
        let (iu, iv) = (hu - e, hv - e);
        if iv < 2.0 { break }
        let face = (y - slab, y);
        if oval && f > 1 { o.oval(m, (-hu, hu), face, (-hv, hv), (0.0, 0.0), (iu, iv), m.r.stuff[2]) }
        else { for v in [(-hv, -iv), (iv, hv)] { o.block(&t, (-hu, hu), face, v, m.r.stuff[2]); } for u in [(-hu, -iu), (iu, hu)] { o.block(&t, u, face, (-iv, iv), m.r.stuff[2]); }
            // The edge of a floor is what you see of it from below.
            for (v, s) in [(-iv, 1.0), (iv, -1.0)] { o.trim(&t, (-iu, iu), (y - slab - 0.08, y + 0.12), (v, v + s * 0.06), foot); o.trim(&t, (-iu, iu), (y - slab - 0.10, y - slab - 0.08), (v, v + s * 0.05), glow(tint)) }
            for (u, s) in [(-iu, 1.0), (iu, -1.0)] { o.trim(&t, (u, u + s * 0.06), (y - slab - 0.08, y + 0.12), (-iv, iv), foot) } }
        // Shops, or rooms, behind each floor.
        for i in 0..n { let u = -(hu - wide) + b * (i as f64 + 0.5); for s in [-1.0, 1.0] { let v = s * hv;
            let q = t.span((u - b * 0.45, u + b * 0.45), (v - s * 0.4, v)); let y0 = storey * (f - 1) as f64; if y0 < 1.0 && o.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) { continue }
            let lit = o.rng.chance(0.16);
            o.trim(&t, (u - b * 0.40, u + b * 0.40), (y0, y0 + 2.5), (v - s * 0.03, v), if lit { glow(tint) } else { Stuff::Pane }); if lit { o.round_light(m, u, y0 + 1.5, v - s * 0.8, 7.0, 0.8, tint) }
            let mut x = y0 + 0.1; if !lit { while x < y0 + 2.4 { o.trim(&t, (u - b * 0.40, u + b * 0.40), (x, x + 0.025), (v - s * 0.06, v - s * 0.03), Stuff::Steel); x += 0.17 } }
            for q in [(u - b * 0.44, u - b * 0.40), (u + b * 0.40, u + b * 0.44)] { o.trim(&t, q, (y0, y0 + 2.55), (v - s * 0.12, v), foot) } o.trim(&t, (u - b * 0.44, u + b * 0.44), (y0 + 2.5, y0 + 2.85), (v - s * 0.16, v), foot);
            if !o.rng.chance(0.25) { o.panel(m, (u - 0.6, u + 0.6), y - slab - 0.02, (s * (hv - wide * 0.5) - 0.2, s * (hv - wide * 0.5) + 0.2), each, tint) } } }
        o.spot(&t, hu - 1.0, if f % 2 == 0 { hv - 1.0 } else { 1.0 - hv }, y, (f + 1).min(3));
    }
    // Columns go through all of it, outside the hole.
    let (cu, cv) = (hu - wide + g + 0.08, hv - wide + g + 0.08);
    let top = if h - storey * floors as f64 > 3.2 { storey * floors as f64 - slab } else { h };
    for i in 0..=n { let u = -(hu - wide) + b * i as f64; for s in [-1.0, 1.0] { o.column(m, if i == 0 { -cu } else if i == n { cu } else { u }, s * cv, (0.0, top), g, round, wall, foot) } }
    for i in 1..k { let v = -(hv - wide) + c * i as f64; for s in [-1.0, 1.0] { o.column(m, s * cu, v, (0.0, top), g, round, wall, foot) } }
    // From floor to floor along the hole, each stair with its body under it, one above the other and turned about.
    for f in 0..floors { let e = wide + step * f as f64; let s = if f % 2 == 0 { 1.0 } else { -1.0 }; let y0 = storey * f as f64; let v = s * (hv - e); let u0 = -long * 0.5;
        for i in 0..steps { let u = u0 + run * i as f64; let y = y0 + 0.5 * (i + 1) as f64; let under = if f == 0 { 0.0 } else { (y - 1.3).max(y0) }; if !o.block(&t, (u, u + run), (under, y), (v - s * 1.7, v), wall) { continue }
            for q in [0.0, 0.25] { o.trim(&t, (u + run * q * 2.0 - 0.01, u + run * q * 2.0 + 0.04), (y - 0.25 + q - 0.03, y - 0.25 + q), (v - s * 1.68, v - s * 0.02), foot) } }
    }
    // Below: planters with a seat round them, in one line down the middle, and one of them empty.
    let (k, e) = bays((hu - wide) * 2.0 - 2.0, o.rng.range(4.0, 6.0));
    let big = ((hv - wide) * 0.36).clamp(0.7, 1.5);
    let hollow = o.rng.below(k);
    for i in 0..k { let u = -(hu - wide) + 1.0 + e * (i as f64 + 0.5); let q = big.min(e * 0.3);
        for (a, c) in [((u - q, u + q), (-big, -big + 0.22)), ((u - q, u + q), (big - 0.22, big)), ((u - q, u - q + 0.22), (-big + 0.22, big - 0.22)), ((u + q - 0.22, u + q), (-big + 0.22, big - 0.22))] { o.block(&t, a, (0.0, 0.52), c, m.r.stuff[0]); o.trim(&t, a, (0.52, 0.57), c, foot) }
        o.block(&t, (u - q + 0.22, u + q - 0.22), (0.0, 0.4), (-big + 0.22, big - 0.22), Stuff::Soil);
        if i == hollow { o.spot(&t, u, 0.0, 0.4, 2); continue }
        for _ in 0..5 { let (x, z, y) = (u + o.rng.range(-0.6, 0.6) * q, o.rng.range(-0.6, 0.6) * big, o.rng.range(0.8, 2.4)); o.loose_shape(Shape::Pillar, m, (x - 0.025, x + 0.025), (0.4, y), (z - 0.025, z + 0.025), [0.0; 2], Stuff::Wood); for k in 0..3 { let q = 0.42 - 0.1 * k as f64; let y = y - 0.12 + 0.14 * k as f64; o.loose_shape(Shape::Egg, m, (x - q, x + q), (y, y + 0.12), (z - q * 0.7, z + q * 0.7), [0.0; 2], Stuff::Green) } } }
    // Daylight that is not: one large sheet over the hole.
    let (a, c) = ((hu - wide) * 0.6, (hv - wide) * 0.5);
    let (p, q) = bays(a * 2.0, 2.4);
    for i in 0..p { let u = -a + q * i as f64; if !o.rng.chance(0.2) { o.panel(m, (u + 0.05, u + q - 0.05), h - 0.05, (-c, c), m.flux * 0.45 / p as f64, tint) } }
    true
}

/// Two edges, the drop between them, and a train that is not coming.
fn platform(o: &mut Hand, m: &Room) -> bool {
    if !o.site.dig { return false }
    let (t, hu, hv, h) = (m.t, m.hu, m.hv, m.h);
    let bed = 2.7;
    // Rails along both walls and the platform between them, or rails in the middle and people on both sides.
    let middle = hv > 6.5 && o.rng.chance(0.5);
    let beds: Vec<(f64, f64)> = if middle { vec![(-bed, bed)] } else if hv > 5.5 { vec![(-hv, -hv + bed), (hv - bed, hv)] } else { vec![(hv - bed, hv)] };
    let mut any = false;
    for (v0, v1) in &beds {
        // A door in the wall keeps its way: there the rails end under a deck.
        let near: Vec<(f64, f64)> = o.kept(&t).iter().filter(|k| k[3] > v0 - 0.1 && k[2] < v1 + 0.1).map(|k| (k[0] - 0.3, k[1] + 0.3)).collect();
        let mut at = -hu;
        let mut stops: Vec<(f64, f64)> = near.clone(); stops.sort_by(|a, b| a.0.total_cmp(&b.0)); stops.push((hu, hu));
        for s in stops { if s.0 - at > 4.0 { let u = (at, s.0.min(hu)); any |= o.part(Shape::Cut, true, t.span(u, (*v0, *v1)), (-1.0, 0.3), [0.0; 5], Stuff::Dark);
            // One step at each end, or nobody would come out again.
            for q in [(u.0, u.0 + 0.8), (u.1 - 0.8, u.1)] { o.block(&t, q, (-1.0, -0.5), (*v0, *v1), Stuff::Concrete); }
            let tracks = if v1 - v0 > 4.0 { vec![(v0 + v1) * 0.5 - 1.3, (v0 + v1) * 0.5 + 1.3] } else { vec![(v0 + v1) * 0.5] };
            for c in tracks { let (k, e) = bays(u.1 - u.0 - 1.8, 0.62); for i in 0..k { let x = u.0 + 0.9 + e * i as f64; o.trim(&t, (x, x + 0.24), (-1.0, -0.90), (c - 1.15, c + 1.15), Stuff::Wood) } for s in [-0.72, 0.72] { o.trim(&t, (u.0 + 0.8, u.1 - 0.8), (-0.90, -0.78), (c + s - 0.035, c + s + 0.035), Stuff::Chrome) } } }
            at = at.max(s.1); }
    }
    if !any { return false }
    // The edge: a white line to stand behind, and studs.
    for (v0, v1) in &beds { for (v, s) in [(*v0, -1.0), (*v1, 1.0)] { if v.abs() > hv - 0.1 { continue } o.trim(&t, (-hu, hu), (0.0, 0.012), (v + s * 0.02, v + s * 0.34), Stuff::White); o.trim(&t, (-hu, hu), (0.0, 0.016), (v + s * 0.62, v + s * 0.74), Stuff::Yellow) } }
    let low = (h - 0.5).min(o.rng.range(3.6, 5.0)).max(3.0).min(h);
    let (n, b) = bays(hu * 2.0, o.rng.range(4.8, 6.6));
    let lanes: Vec<f64> = if middle { vec![-(bed + hv) * 0.5, (bed + hv) * 0.5] } else if beds.len() == 2 { if hv - bed > 5.0 { vec![-(hv - bed) * 0.45, (hv - bed) * 0.45] } else { vec![0.0] } } else { vec![-bed * 0.5] };
    let g = o.rng.range(0.22, 0.34);
    let (tint, each) = (m.r.tint, m.flux * 0.95 / (n * lanes.len()) as f64);
    let clad = o.any(&[Stuff::Check, Stuff::White, Stuff::Green, Stuff::Steel]);
    for v in &lanes { for i in 0..n { let u = -hu + b * (i as f64 + 0.5);
        o.column(m, u, *v, (0.0, h), g, false, clad, Stuff::Dark);
        o.trim(&t, (u - g - 0.02, u + g + 0.02), (1.9, 2.2), (v - g - 0.02, v + g + 0.02), if i % 2 == 0 { Stuff::Blue } else { Stuff::White });
        // Long boxes of light between the columns, on two rods.
        if i + 1 < n && !o.rng.chance(0.15) { let c = u + b * 0.5; let e = b * 0.30; let y = low - 0.3; o.trim(&t, (c - e, c + e), (y, y + 0.14), (v - 0.22, v + 0.22), Stuff::Dark); o.panel(m, (c - e + 0.04, c + e - 0.04), y - 0.02, (v - 0.17, v + 0.17), each, tint); for s in [-0.7, 0.7] { o.trim(&t, (c + e * s - 0.012, c + e * s + 0.012), (y, h), (v - 0.012, v + 0.012), Stuff::Dark) } }
        // Seats, back to back, where nobody has to pass.
        if i % 3 == 1 && i + 1 < n { let c = u + b * 0.5; o.block(&t, (c - 1.0, c + 1.0), (0.40, 0.46), (v - 0.45, v + 0.45), m.r.stuff[3]); o.trim(&t, (c - 1.0, c + 1.0), (0.46, 0.95), (v - 0.03, v + 0.03), m.r.stuff[3]); for s in [-0.8, 0.8] { o.trim(&t, (c + s - 0.03, c + s + 0.03), (0.0, 0.40), (v - 0.38, v + 0.38), Stuff::Steel) } } } }
    // Slats across the whole ceiling, dark, so that it is lower than it is.
    if h - low > 0.4 { let (k, e) = bays(hu * 2.0, 0.6); if k < 90 { for i in 0..k { let u = -hu + e * i as f64; o.trim(&t, (u, u + e * 0.45), (low + 0.1, low + 0.14), (-hv, hv), Stuff::Dark) } } }
    // Names and pictures on the walls beyond the rails.
    for s in [-1.0, 1.0] { for i in 0..n { let u = -hu + b * i as f64 + b * 0.5; let v = s * hv; let q = t.span((u - 1.3, u + 1.3), (v - s * 0.4, v)); if o.site.keep.iter().any(|k| q[0] < k[1] && q[1] > k[0] && q[2] < k[3] && q[3] > k[2]) { continue } let f = o.any(&[Stuff::Blue, Stuff::Red, Stuff::Pane, Stuff::Triangles, Stuff::Yellow]); o.trim(&t, (u - 1.25, u + 1.25), (0.9, 2.45), (v - s * 0.05, v), Stuff::Steel); o.trim(&t, (u - 1.18, u + 1.18), (0.97, 2.38), (v - s * 0.06, v - s * 0.05), f) } }
    o.spot(&t, hu - 0.8, beds[0].0 * 0.5 + beds[0].1 * 0.5, -0.5, 2);
    true
}

impl Hand<'_> {
    /// A bowl of glass under a ceiling.
    fn tube_ring(&mut self, m: &Room, u: f64, y: f64, v: f64, r: f64, tint: usize) {
        self.loose_shape(Shape::Egg, m, (u - r, u + r), (y - 0.12, y + 0.10), (v - r, v + r), [0.0; 2], glow(tint));
        self.part(Shape::Ring, false, m.t.span((u - r - 0.03, u + r + 0.03), (v - r - 0.03, v + r + 0.03)), (y + 0.02, y + 0.09), [1.0, 0.035, 0.0, 0.0, 0.0], Stuff::Gold);
    }
}
