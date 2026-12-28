//! How a room is lit. Twenty six setups, read from photographs of homes, stations, galleries, ships and film sets, and the
//! rules people who light rooms for a living work by: a room gets a general light, something that is picked out, a line that
//! shows the way, and a signal, in that order, and never all four. Every number below is a distance, a height or a share of
//! light, so the same setup fits any room and never comes out the same twice.
use crate::insides::{Inside, Stuff, FAMILIES};
use crate::math::{root, Rng};
use crate::venue::{Lamp, Part, Shape};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Setup {
    // General light, from above.
    Downlights, Slots, Troffers, Frames, Nested, Rings, Luminous, Cross, Meander, Track, Pendants, Cluster, Chandelier,
    HighBays, Tubes, Skylight,
    // Out of the walls.
    Cove, Sconces, Wash, Bars, Ribs, Belt, Bulkheads, Wall,
    // Low, to walk by, and signals.
    Skirting, Beacons,
}
use Setup::*;
pub const GENERAL: [Setup; 16] = [Downlights, Slots, Troffers, Frames, Nested, Rings, Luminous, Cross, Meander, Track, Pendants, Cluster, Chandelier, HighBays, Tubes, Skylight];
pub const ACCENT: [Setup; 8] = [Cove, Sconces, Wash, Bars, Ribs, Belt, Bulkheads, Wall];

/// Colours: 0 warm, 1 cool, 2 red, 3 purple, 4 white, 5 green, 6 amber, 7 cyan.
pub fn glow(tint: usize) -> Stuff { [Stuff::Lamp, Stuff::LampCool, Stuff::LampRed, Stuff::LampPurple, Stuff::LampWhite, Stuff::LampGreen, Stuff::LampAmber, Stuff::LampCyan][tint.min(7)] }

#[derive(Clone, Debug)]
pub struct Scheme {
    pub general: Option<Setup>, pub accent: Option<Setup>, pub guide: bool, pub signal: bool,
    /// Colour of the general light, of what is picked out, and of the line on the floor.
    pub tint: [usize; 3],
    /// Metres between lamps for every metre from the lamp to the height of a table. Over 1.5 there are dark patches.
    pub spread: f64,
    /// Width of a lamp, and how much longer than wide.
    pub size: f64, pub long: f64,
    /// Share of the free height that a hanging lamp comes down.
    pub hang: f64,
    /// Lines run along the room, or across it.
    pub across: bool,
    pub metal: Stuff,
}

/// What a family of rooms is usually lit with, first the general light, then what is picked out.
fn suits(family: &str) -> (&'static [Setup], &'static [Setup], &'static [usize], &'static [usize]) {
    match family {
        "water" => (&[Skylight, Luminous, Slots, Downlights, Rings, Troffers], &[Cove, Belt, Wash, Bulkheads], &[4, 1, 4], &[1, 7, 0]),
        "mall" => (&[Luminous, Rings, Slots, Skylight, Downlights, Frames, Nested], &[Cove, Belt, Bars, Wash], &[4, 0, 1], &[3, 7, 0, 6]),
        "office" => (&[Troffers, Slots, Frames, Luminous, Tubes, Cross], &[Wash, Belt, Sconces], &[1, 4], &[0, 4, 7]),
        "hotel" => (&[Downlights, Chandelier, Pendants, Rings, Nested], &[Sconces, Cove, Wash], &[0, 0, 6], &[0, 6]),
        "play" => (&[Cluster, Downlights, Rings, Pendants, Slots, HighBays], &[Belt, Bars, Bulkheads, Cove], &[4, 0], &[3, 7, 5, 6, 2]),
        "station" => (&[Slots, Tubes, Luminous, Meander, Rings, Cross, HighBays], &[Ribs, Belt, Bars, Wall], &[1, 4, 4], &[7, 6, 2, 1]),
        "care" => (&[Troffers, Tubes, Luminous, Slots, Downlights], &[Wash, Belt, Bulkheads], &[1, 4], &[5, 1, 4]),
        "garden" => (&[Skylight, Pendants, Cluster, Tubes, HighBays], &[Bulkheads, Belt, Sconces], &[4, 0], &[3, 0, 5]),
        "gallery" => (&[Track, Luminous, Skylight, Downlights, Slots, Frames], &[Wash, Cove, Bars, Wall], &[4, 0], &[4, 0, 3, 2]),
        "sacred" => (&[Chandelier, Skylight, Pendants, Rings, Cross], &[Sconces, Cove, Wash, Bars], &[0, 6], &[0, 6, 3]),
        "works" => (&[HighBays, Tubes, Slots, Cross, Meander], &[Bulkheads, Ribs, Bars, Wall], &[1, 6, 4], &[2, 6, 7]),
        "stacks" => (&[Pendants, Slots, Tubes, Track, Rings], &[Sconces, Belt, Wash], &[0, 0, 4], &[0, 6, 7]),
        "condo" => (&[Downlights, Track, Pendants, Rings, Frames, Cluster, Chandelier, Slots], &[Cove, Wash, Sconces, Belt], &[0, 0, 4], &[0, 6, 3]),
        _ => (&[Nested, Meander, Rings, Skylight, Cross, Luminous, Cluster], &[Ribs, Bars, Cove, Wall, Belt], &[4, 1, 3], &[7, 3, 2, 1]),
    }
}

/// How low a lamp may hang over a floor that people cross.
pub const HEAD: f64 = 2.15;
/// The height of a table: what light is measured at.
const TABLE: f64 = 0.8;

pub fn choose(r: &Inside, height: f64, light: f64, rng: &mut Rng) -> Scheme {
    let (gen, acc, base, extra) = suits(FAMILIES[r.family].0);
    let fits = |s: &Setup| match s { Chandelier => height > 4.2, HighBays => height > 5.0, Rings | Nested | Cluster => height > 3.0, Skylight => height > 3.2, Troffers | Luminous | Downlights => height < 11.0, _ => true };
    let mut pool: Vec<Setup> = gen.iter().copied().filter(|s| fits(s)).collect();
    // One room in five borrows a setup from somewhere else. That is what makes it strange.
    if pool.is_empty() || rng.chance(0.2) { pool = GENERAL.iter().copied().filter(|s| fits(s)).collect() }
    let general = pool[rng.below(pool.len())];
    let accent = if rng.chance(0.2) { ACCENT[rng.below(8)] } else { acc[rng.below(acc.len())] };
    let accent = if height < 2.9 && matches!(accent, Cove) { Belt } else { accent };
    // A dark room is not a bright room turned down: it has lost its general light and kept the rest.
    let bare = light < 0.3 && rng.chance(0.45);
    let t0 = if rng.chance(0.6) { r.tint } else { base[rng.below(base.len())] };
    let mut t1 = extra[rng.below(extra.len())];
    if rng.chance(0.35) { t1 = t0 }
    let t2 = if rng.chance(0.6) { t1 } else { [6, 7, 1, 4][rng.below(4)] };
    Scheme {
        general: if bare { None } else { Some(general) },
        accent: if bare || rng.chance(0.62) { Some(accent) } else { None },
        guide: height > 2.4 && rng.chance(if light < 0.4 { 0.4 } else { 0.16 }),
        signal: light < 0.5 && rng.chance(0.22),
        tint: [t0, t1, t2],
        spread: rng.range(0.85, 1.5), size: rng.range(0.7, 1.35), long: rng.range(1.6, 5.0), hang: rng.range(0.12, 0.42), across: rng.chance(0.35),
        metal: [Stuff::Steel, Stuff::Dark, Stuff::Chrome, Stuff::Gold, Stuff::White][rng.below(5)],
    }
}

/// The room as its lamps see it.
pub struct Space<'a> {
    pub width: f64, pub depth: f64, pub height: f64,
    pub light: f64,
    /// The ceiling is level, so a lamp may lie in it.
    pub flat: bool,
    pub ceiling: &'a dyn Fn(f64, f64) -> f64,
    pub outside: &'a dyn Fn(f64, f64) -> bool,
    pub floor: &'a dyn Fn(f64, f64) -> f64,
    pub doors: &'a [[f64; 4]],
    pub built: &'a [Part],
}

struct Out<'a, 'b> { s: &'a Space<'b>, k: &'a Scheme, parts: Vec<Part>, lamps: Vec<Lamp> }

impl Out<'_, '_> {
    fn put(&mut self, shape: Shape, b: [f64; 6], p: [f64; 5], stuff: Stuff) {
        let b = [b[0].max(0.0), b[1].min(self.s.width), b[2].max(0.02), b[3].min(self.s.height), b[4].max(0.0), b[5].min(self.s.depth)];
        if b[1] - b[0] > 0.004 && b[3] - b[2] > 0.004 && b[5] - b[4] > 0.004 { self.parts.push(Part { shape, b, p, stuff, solid: false, loose: 0 }) }
    }
    fn bar(&mut self, x: (f64, f64), y: (f64, f64), z: (f64, f64), stuff: Stuff) { self.put(Shape::Block, [x.0, x.1, y.0, y.1, z.0, z.1], [0.0; 5], stuff) }
    fn disc(&mut self, x: f64, z: f64, r: f64, y: (f64, f64), stuff: Stuff) { self.put(Shape::Pillar, [x - r, x + r, y.0, y.1, z - r, z + r], [0.0; 5], stuff) }
    /// Light that falls from a face, without a body of its own.
    fn shine(&mut self, at: [f64; 3], half: [f64; 2], flux: f64, tint: usize) {
        let half = [half[0].max(0.12), half[1].max(0.12)];
        self.lamps.push(Lamp { at, half, power: flux / (half[0] * half[1]), tint, point: false, bare: true });
    }
    /// Light all round, that reaches `far` metres.
    fn round(&mut self, at: [f64; 3], far: f64, power: f64, tint: usize) { self.lamps.push(Lamp { at, half: [far, 0.0], power, tint, point: true, bare: true }) }
    /// The lowest ceiling over a lamp of these half widths, or nothing if the lamp would be in a wall or in the structure.
    fn over(&self, x: f64, z: f64, a: f64, b: f64) -> Option<f64> {
        let mut top = f64::MAX;
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)] {
            let q = (x + u * (a + 0.1), z + v * (b + 0.1));
            if (self.s.outside)(q.0, q.1) { return None }
            top = top.min((self.s.ceiling)(q.0, q.1));
        }
        Some(top)
    }
    fn free(&self, b: [f64; 6]) -> bool { !self.s.built.iter().any(|p| p.solid && p.b[0] < b[1] && p.b[1] > b[0] && p.b[2] < b[3] && p.b[3] > b[2] && p.b[4] < b[5] && p.b[5] > b[4]) }
    /// Where a lamp of these half widths goes over this spot: its under side, and the ceiling. Flush where the ceiling is level, else on wires.
    fn lamp_heights(&self, x: f64, z: f64, a: f64, b: f64, hung: bool) -> Option<(f64, f64)> {
        let top = self.over(x, z, a, b)?;
        let under = (self.s.floor)(x, z) + HEAD;
        if top < under { return None }
        let y = if !hung && self.s.flat { top - 0.03 } else { (top - ((top - under) * self.k.hang).max(0.18)).max(under.min(top - 0.1)) };
        // Beams may already be there. A lamp goes under one, never into it.
        let mut y = y;
        for _ in 0..4 { if self.free([x - a, x + a, y - 0.02, y + 0.06, z - b, z + b]) { return Some((y, top)) } y -= 0.45; if y < under { return None } }
        None
    }
    fn wire(&mut self, x: f64, z: f64, y: f64) { let top = (self.s.ceiling)(x, z); if top - y > 0.06 { self.bar((x - 0.012, x + 0.012), (y, top + 0.03), (z - 0.012, z + 0.012), Stuff::Dark) } }
    /// A line of light with its back of metal, on wires if it hangs.
    fn line(&mut self, x: (f64, f64), z: (f64, f64), y: f64, tint: usize) {
        let m = self.k.metal;
        self.bar(x, (y - 0.035, y), z, glow(tint));
        let e = 0.025;
        self.bar((x.0 - e, x.1 + e), (y, y + 0.05), (z.0 - e, z.1 + e), m);
        let (a, b) = (x.1 - x.0, z.1 - z.0);
        let (cx, cz) = ((x.0 + x.1) * 0.5, (z.0 + z.1) * 0.5);
        for s in [-0.4, 0.4] { if a > b { self.wire(cx + a * s, cz, y + 0.05) } else { self.wire(cx, cz + b * s, y + 0.05) } }
    }
}

/// Where lamps of a grid go: the first half a step from the wall, as the rule has it. Never more than `most`.
pub fn grid(w: f64, d: f64, step: [f64; 2], most: usize) -> (Vec<[f64; 2]>, [f64; 2]) {
    let mut s = step;
    let (mut nx, mut nz);
    loop {
        nx = ((w / s[0]).round() as usize).max(1);
        nz = ((d / s[1]).round() as usize).max(1);
        if nx * nz <= most { break }
        s = [s[0] * 1.12, s[1] * 1.12];
    }
    let (a, b) = (w / nx as f64, d / nz as f64);
    let mut out = vec![];
    for j in 0..nz { for i in 0..nx { out.push([a * (i as f64 + 0.5), b * (j as f64 + 0.5)]) } }
    (out, [a, b])
}

pub fn light(s: &Space, k: &Scheme, rng: &mut Rng) -> (Vec<Part>, Vec<Lamp>) {
    let mut o = Out { s, k, parts: vec![], lamps: vec![] };
    // All the light a room of this size gets, and how it is shared out.
    let all = s.light * 0.0235 * s.width * s.depth;
    let share = if k.general.is_none() { 0.0 } else if k.accent.is_some() { 0.75 } else { 1.0 };
    if let Some(g) = k.general { general(&mut o, g, all * share, rng) }
    if let Some(a) = k.accent { accent(&mut o, a, if k.general.is_none() { 0.95 } else { 0.42 }, rng) }
    if k.guide { skirting(&mut o) }
    if k.signal { beacons(&mut o, rng) }
    (o.parts, o.lamps)
}

fn general(o: &mut Out, g: Setup, flux: f64, rng: &mut Rng) {
    let (w, d, h) = (o.s.width, o.s.depth, o.s.height);
    let (t, m, k) = (o.k.tint[0], o.k.metal, o.k.size);
    let g_ = glow(t);
    let free = (h - TABLE).max(1.6);
    let step = (free * o.k.spread).clamp(2.2, 9.0);
    let along = (w >= d) != o.k.across;
    let dead = 0.45 * (1.0 - o.s.light);
    // Lamps of about `a` by `b` half metres on a grid.
    let lay = |step: [f64; 2], most: usize| { let (p, s) = grid(w, d, step, most); let n = p.len() as f64; (p, s, flux / n) };
    match g {
        Downlights => { let (p, _, f) = lay([step * 0.72, step * 0.72], 42); let r = 0.09 + 0.05 * k;
            for q in p { if rng.chance(dead) { continue } if let Some((y, _)) = o.lamp_heights(q[0], q[1], r, r, false) { o.disc(q[0], q[1], r + 0.03, (y, y + 0.05), m); o.disc(q[0], q[1], r, (y - 0.012, y + 0.02), g_); o.wire(q[0], q[1], y + 0.05); o.shine([q[0], y, q[1]], [r, r], f, t) } } }
        Slots => { let lane = (step * 0.9).max(2.6); let run = 3.0 + 1.6 * k; let (p, s, f) = lay(if along { [run, lane] } else { [lane, run] }, 30); let e = 0.05 + 0.03 * k;
            for q in p { if rng.chance(dead) { continue } let (a, b) = if along { (s[0] * 0.5 - 0.04, e) } else { (e, s[1] * 0.5 - 0.04) }; if let Some((y, _)) = o.lamp_heights(q[0], q[1], a, b, false) { o.line((q[0] - a, q[0] + a), (q[1] - b, q[1] + b), y, t); o.shine([q[0], y - 0.04, q[1]], [a * 0.8, b * 0.8], f, t) } } }
        Troffers => { let (a, b) = if along { (0.6 * k, 0.3 * k) } else { (0.3 * k, 0.6 * k) }; let (p, _, f) = lay([step, step * 0.8], 36);
            for q in p { if rng.chance(dead) { continue } if let Some((y, _)) = o.lamp_heights(q[0], q[1], a, b, false) { o.bar((q[0] - a - 0.04, q[0] + a + 0.04), (y, y + 0.05), (q[1] - b - 0.04, q[1] + b + 0.04), m); o.bar((q[0] - a, q[0] + a), (y - 0.012, y + 0.01), (q[1] - b, q[1] + b), g_);
                // The bars of the grille.
                for i in 1..3 { let u = -1.0 + i as f64 * 2.0 / 3.0; if a > b { o.bar((q[0] + a * u - 0.012, q[0] + a * u + 0.012), (y - 0.03, y), (q[1] - b, q[1] + b), m) } else { o.bar((q[0] - a, q[0] + a), (y - 0.03, y), (q[1] + b * u - 0.012, q[1] + b * u + 0.012), m) } }
                for (i, j) in [(-1.0, -1.0), (1.0, 1.0)] { o.wire(q[0] + a * i * 0.9, q[1] + b * j * 0.9, y + 0.05) }
                o.shine([q[0], y, q[1]], [a, b], f, t) } } }
        Frames | Nested => { let half = (0.55 + 0.75 * k).min(w.min(d) * 0.3); let (p, _, f) = lay([(step * 1.5).max(half * 2.6), (step * 1.5).max(half * 2.6)], if g == Nested { 7 } else { 14 }); let n = if g == Nested { 3 } else { 1 };
            for q in p { if rng.chance(dead * 0.6) { continue } for i in 0..n { let a = half * (1.0 - 0.28 * i as f64); let Some((y0, _)) = o.lamp_heights(q[0], q[1], a, a, true) else { break }; let y = y0 - 0.22 * i as f64; if y < (o.s.floor)(q[0], q[1]) + HEAD { break } let e = 0.04;
                for s in [-1.0, 1.0] { o.line((q[0] - a, q[0] + a), (q[1] + s * a - e, q[1] + s * a + e), y, t); o.line((q[0] + s * a - e, q[0] + s * a + e), (q[1] - a, q[1] + a), y, t) }
                o.shine([q[0], y - 0.05, q[1]], [a, a], f / n as f64, t) } } }
        Rings => { let r = (0.5 + 0.7 * k).min(w.min(d) * 0.28); let (p, _, f) = lay([(step * 1.4).max(r * 2.7), (step * 1.4).max(r * 2.7)], 12);
            for q in p { if rng.chance(dead * 0.6) { continue } if let Some((y, _)) = o.lamp_heights(q[0], q[1], r, r, true) { let v = 0.045; o.put(Shape::Ring, [q[0] - r, q[0] + r, y - v, y + v, q[1] - r, q[1] + r], [1.0, v, 0.0, 0.0, 0.0], g_); o.put(Shape::Ring, [q[0] - r - 0.03, q[0] + r + 0.03, y, y + 0.1, q[1] - r - 0.03, q[1] + r + 0.03], [1.0, 0.05, 0.0, 0.0, 0.0], m); for a in 0..3 { let c = [(1.0, 0.0), (-0.5, 0.866), (-0.5, -0.866)][a]; o.wire(q[0] + r * c.0, q[1] + r * c.1, y + 0.06) } o.shine([q[0], y - 0.05, q[1]], [r * 0.8, r * 0.8], f, t) } } }
        Luminous => { let half = (0.8 + 0.5 * k).min(w.min(d) * 0.25); let (p, _, f) = lay([half * 2.0 + 0.14, half * 2.0 + 0.14], 25);
            // Not the whole ceiling but the middle of it: the edge stays dark, so that it reads as a sheet.
            for q in p { if rng.chance(dead) || q[0] < w * 0.12 || q[0] > w * 0.88 || q[1] < d * 0.12 || q[1] > d * 0.88 { continue } if let Some((y, _)) = o.lamp_heights(q[0], q[1], half, half, false) { o.bar((q[0] - half - 0.05, q[0] + half + 0.05), (y, y + 0.06), (q[1] - half - 0.05, q[1] + half + 0.05), m); o.bar((q[0] - half, q[0] + half), (y - 0.015, y + 0.01), (q[1] - half, q[1] + half), g_); o.wire(q[0], q[1], y + 0.06); o.shine([q[0], y, q[1]], [half, half], f * 1.4, t) } } }
        Cross => { let a = 0.6 + 0.6 * k; let (p, _, f) = lay([(step * 1.2).max(a * 2.4), (step * 1.2).max(a * 2.4)], 16);
            for q in p { if rng.chance(dead) { continue } if let Some((y, _)) = o.lamp_heights(q[0], q[1], a, a, false) { let e = 0.05; o.line((q[0] - a, q[0] + a), (q[1] - e, q[1] + e), y, t); for s in [-1.0, 1.0] { let (u, v) = (e + 0.03, a); let z = if s < 0.0 { (q[1] - v, q[1] - u) } else { (q[1] + u, q[1] + v) }; o.line((q[0] - e, q[0] + e), z, y, t) } o.shine([q[0], y - 0.04, q[1]], [a * 0.7, a * 0.7], f, t) } } }
        Meander => { // One line that wanders over the ceiling in right angles and never crosses itself.
            let cell = (step * 0.8).max(1.8); let (nx, nz) = (((w - 1.0) / cell).floor().max(1.0) as i32, ((d - 1.0) / cell).floor().max(1.0) as i32); let (ox, oz) = ((w - nx as f64 * cell) * 0.5, (d - nz as f64 * cell) * 0.5);
            let mut at = (rng.below(nx as usize + 1) as i32, rng.below(nz as usize + 1) as i32); let mut seen = vec![at]; let n = ((nx * nz) as usize).clamp(4, 30); let mut legs = vec![];
            let mut dir = (1, 0);
            for _ in 0..n { let mut to = vec![]; for e in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let q = (at.0 + e.0, at.1 + e.1); if q.0 >= 0 && q.1 >= 0 && q.0 <= nx && q.1 <= nz && !seen.contains(&q) { to.push(e); if e == dir { to.push(e) } } } if to.is_empty() { break } dir = to[rng.below(to.len())]; let q = (at.0 + dir.0, at.1 + dir.1); legs.push((at, q)); seen.push(q); at = q }
            let f = flux / legs.len().max(1) as f64;
            for (a, b) in legs { let (x0, x1) = (ox + a.0.min(b.0) as f64 * cell, ox + a.0.max(b.0) as f64 * cell); let (z0, z1) = (oz + a.1.min(b.1) as f64 * cell, oz + a.1.max(b.1) as f64 * cell); let e = 0.05; let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5); let (p, q) = ((x1 - x0) * 0.5 + e, (z1 - z0) * 0.5 + e); if let Some((y, _)) = o.lamp_heights(cx, cz, p, q, false) { o.line((cx - p, cx + p), (cz - q, cz + q), y, t); o.shine([cx, y - 0.04, cz], [p * 0.8, q * 0.8], f, t) } } }
        Track => { // Rails a third of the height from the wall, with heads that look at it.
            let off = (h / 3.0).clamp(0.7, w.min(d) * 0.4); let n = ((if along { w } else { d }) / (step * 0.55)).round().clamp(2.0, 14.0) as usize; let f = flux / (n * 2) as f64;
            for side in 0..2 { for i in 0..n { let len = if along { w } else { d }; let u = len * (i as f64 + 0.5) / n as f64; let half = len / n as f64 * 0.5; let v = if side == 0 { off } else { (if along { d } else { w }) - off }; let q = if along { (u, v) } else { (v, u) }; let (a, b) = if along { (half, 0.03) } else { (0.03, half) };
                let Some((y, _)) = o.lamp_heights(q.0, q.1, a, b, false) else { continue }; o.bar((q.0 - a, q.0 + a), (y - 0.03, y + 0.02), (q.1 - b, q.1 + b), m); o.wire(q.0, q.1, y + 0.02); if rng.chance(dead) { continue }
                o.disc(q.0, q.1, 0.07, (y - 0.26, y - 0.05), m); o.disc(q.0, q.1, 0.055, (y - 0.275, y - 0.24), g_); o.shine([q.0, y - 0.28, q.1], [0.14, 0.14], f, t) } } }
        Pendants => { // In a row down the middle, or two where the room is wide.
            let (len, wide) = if along { (w, d) } else { (d, w) }; let rows = if wide > 9.0 { 2 } else { 1 }; let r = 0.16 + 0.14 * k; let n = (len / (step * 0.8).max(r * 6.0)).round().clamp(1.0, 14.0) as usize; let f = flux / (n * rows) as f64; let globe = rng.chance(0.5);
            for j in 0..rows { for i in 0..n { if rng.chance(dead) { continue } let (u, v) = (len * (i as f64 + 0.5) / n as f64, wide * (j as f64 + 0.5) / rows as f64); let q = if along { (u, v) } else { (v, u) }; let Some((y, _)) = o.lamp_heights(q.0, q.1, r, r, true) else { continue };
                if globe { o.put(Shape::Egg, [q.0 - r, q.0 + r, y - r, y + r, q.1 - r, q.1 + r], [0.0; 5], g_); o.disc(q.0, q.1, 0.06, (y + r - 0.02, y + r + 0.08), m); o.wire(q.0, q.1, y + r) } else { o.put(Shape::Spike, [q.0 - r, q.0 + r, y, y + r * 1.1, q.1 - r, q.1 + r], [1.0, 1.0, 0.0, 0.0, 0.0], m); o.put(Shape::Egg, [q.0 - r * 0.45, q.0 + r * 0.45, y - r * 0.2, y + r * 0.6, q.1 - r * 0.45, q.1 + r * 0.45], [0.0; 5], g_); o.wire(q.0, q.1, y + r) }
                o.shine([q.0, y - r - 0.02, q.1], [r, r], f * 0.7, t); if globe { o.round([q.0, y, q.1], (step * 1.3).clamp(3.0, 9.0), 0.16 + 0.3 * o.s.light, t) } } } }
        Cluster => { let n = ((w * d / 9.0) as usize).clamp(5, 24); let f = flux / n as f64; let c = [w * rng.range(0.38, 0.62), d * rng.range(0.38, 0.62)]; let far = (w.min(d) * 0.36).min(5.0);
            for i in 0..n { let (a, q) = (i as f64 * 2.39996, far * root((i as f64 + 0.4) / n as f64)); let (x, z) = (c[0] + q * crate::math::cos(a), c[1] + q * crate::math::sin(a)); let r = 0.08 + 0.13 * k * rng.unit(); let Some((_, top)) = o.lamp_heights(x, z, r, r, true) else { continue }; let low = (o.s.floor)(x, z) + HEAD + r; if top - 0.4 < low { continue } let y = top - 0.3 - (top - 0.3 - low) * o.k.hang * 1.6 * rng.unit().min(0.62);
                o.put(Shape::Egg, [x - r, x + r, y - r, y + r, z - r, z + r], [0.0; 5], g_); o.wire(x, z, y + r); o.shine([x, y - r - 0.02, z], [r, r], f, t) } }
        Chandelier => { // As many metres across as the width and the length together have twelve metres.
            let r = ((w + d) / 24.0).clamp(0.45, 2.6); let (x, z) = (w * 0.5, d * 0.5); let Some((y, top)) = o.lamp_heights(x, z, r, r, true) else { return general(o, Slots, flux, rng) }; let tiers = if r > 1.0 { 3 } else { 2 }; o.disc(x, z, 0.12, (top - 0.08, top + 0.02), m); o.wire(x, z, y);
            for i in 0..tiers { let q = r * (1.0 - 0.3 * i as f64); let v = y + 0.42 * i as f64; if v > top - 0.15 { break } o.put(Shape::Ring, [x - q, x + q, v - 0.04, v + 0.04, z - q, z + q], [1.0, 0.04, 0.0, 0.0, 0.0], m); let n = (6.0 + q * 5.0) as usize; for j in 0..n { let a = j as f64 / n as f64 * crate::math::TAU + i as f64 * 0.3; let (u, e) = (x + q * crate::math::cos(a), z + q * crate::math::sin(a)); o.disc(u, e, 0.018, (v + 0.03, v + 0.13), Stuff::White); o.put(Shape::Egg, [u - 0.035, u + 0.035, v + 0.13, v + 0.23, e - 0.035, e + 0.035], [0.0; 5], g_) } }
            o.shine([x, y - 0.06, z], [r * 0.8, r * 0.8], flux * 0.75, t); o.round([x, y + 0.2, z], (w.max(d) * 0.75).min(20.0), 0.35 + 0.5 * o.s.light, t) }
        HighBays => { let (p, _, f) = lay([step * 0.95, step * 0.95], 24); let r = 0.2 + 0.1 * k;
            for q in p { if rng.chance(dead) { continue } if let Some((y, _)) = o.lamp_heights(q[0], q[1], r, r, true) { o.put(Shape::Spike, [q[0] - r, q[0] + r, y, y + r * 1.2, q[1] - r, q[1] + r], [1.0, 1.0, 0.0, 0.0, 0.0], m); o.disc(q[0], q[1], r * 0.75, (y - 0.01, y + 0.03), g_); o.wire(q[0], q[1], y + r); o.shine([q[0], y - 0.02, q[1]], [r, r], f, t) } } }
        Tubes => { let a = 0.6 * k + 0.2; let (p, _, f) = lay(if along { [step * 1.1, step * 0.8] } else { [step * 0.8, step * 1.1] }, 28);
            for q in p { if rng.chance(dead) { continue } let (u, v) = if along { (a, 0.09) } else { (0.09, a) }; if let Some((y, _)) = o.lamp_heights(q[0], q[1], u, v, false) { o.bar((q[0] - u, q[0] + u), (y, y + 0.05), (q[1] - v, q[1] + v), Stuff::White); for s in [-0.045, 0.045] { if along { o.bar((q[0] - a + 0.04, q[0] + a - 0.04), (y - 0.05, y - 0.015), (q[1] + s - 0.016, q[1] + s + 0.016), g_) } else { o.bar((q[0] + s - 0.016, q[0] + s + 0.016), (y - 0.05, y - 0.015), (q[1] - a + 0.04, q[1] + a - 0.04), g_) } } for s in [-0.85, 0.85] { if along { o.wire(q[0] + a * s, q[1], y + 0.05) } else { o.wire(q[0], q[1] + a * s, y + 0.05) } } o.shine([q[0], y - 0.06, q[1]], [u, v], f, t) } } }
        Skylight => { let (a, b) = ((w * 0.16 * k).clamp(0.6, 3.6), (d * 0.16 * k).clamp(0.6, 3.6)); let (p, _, f) = lay([(a * 3.0).max(step), (b * 3.0).max(step)], 6);
            for q in p { if let Some((y, _)) = o.lamp_heights(q[0], q[1], a, b, false) { o.bar((q[0] - a - 0.12, q[0] + a + 0.12), (y - 0.1, y + 0.04), (q[1] - b - 0.12, q[1] - b), m); o.bar((q[0] - a - 0.12, q[0] + a + 0.12), (y - 0.1, y + 0.04), (q[1] + b, q[1] + b + 0.12), m); o.bar((q[0] - a - 0.12, q[0] - a), (y - 0.1, y + 0.04), (q[1] - b, q[1] + b), m); o.bar((q[0] + a, q[0] + a + 0.12), (y - 0.1, y + 0.04), (q[1] - b, q[1] + b), m); o.bar((q[0] - a, q[0] + a), (y, y + 0.03), (q[1] - b, q[1] + b), g_); let n = (a / 0.6).round().max(1.0) as usize; for i in 1..n { let u = -a + 2.0 * a * i as f64 / n as f64; o.bar((q[0] + u - 0.025, q[0] + u + 0.025), (y - 0.06, y + 0.01), (q[1] - b, q[1] + b), m) } for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { o.wire(q[0] + a * i, q[1] + b * j, y + 0.04) } o.shine([q[0], y - 0.02, q[1]], [a, b], f, t) } } }
        _ => {}
    }
}

/// Spots along the four walls: the point on the wall, its middle distance to the next, and the way into the room.
fn round_walls(w: f64, d: f64, step: f64, most: usize) -> Vec<([f64; 2], f64, [f64; 2])> {
    let step = step.max(2.0 * (w + d) / most as f64);
    let mut out = vec![];
    for (len, f) in [(w, 0), (w, 1), (d, 2), (d, 3)] { let n = (len / step).round().max(1.0) as usize; let e = len / n as f64; for i in 0..n { let u = e * (i as f64 + 0.5); out.push(match f { 0 => ([u, 0.0], e, [0.0, 1.0]), 1 => ([u, d], e, [0.0, -1.0]), 2 => ([0.0, u], e, [1.0, 0.0]), _ => ([w, u], e, [-1.0, 0.0]) }) } }
    out
}

/// A spot on the wall of the box, moved to where the wall really stands, and as long a piece of it as is straight there.
fn seat(o: &Out, (at, e, n): ([f64; 2], f64, [f64; 2])) -> Option<([f64; 2], f64, [f64; 2])> {
    let most = if n[0] == 0.0 { o.s.depth } else { o.s.width } * 0.8;
    // How far in the wall is, `u` along it from the spot.
    let deep = |u: f64| { let mut t = 0.0; while t < most { let q = [at[0] + n[0] * (t + 0.02) + n[1] * u, at[1] + n[1] * (t + 0.02) + n[0] * u]; if !(o.s.outside)(q[0], q[1]) { return Some(t) } t += 0.04 } None };
    let t = deep(0.0)?;
    if t == 0.0 && deep(e * 0.5) == Some(0.0) && deep(-e * 0.5) == Some(0.0) { return Some((at, e, n)) }
    let mut half = 0.0;
    for i in 1..=6 { let u = e * 0.5 * i as f64 / 6.0; if [u, -u].iter().all(|u| deep(*u).is_some_and(|q| (q - t).abs() < 0.07)) { half = u } else { break } }
    (half > 0.12).then(|| ([at[0] + n[0] * t, at[1] + n[1] * t], half * 2.0, n))
}

fn accent(o: &mut Out, a: Setup, power: f64, rng: &mut Rng) {
    let (w, d, h) = (o.s.width, o.s.depth, o.s.height);
    let (t, m, k) = (o.k.tint[1], o.k.metal, o.k.size);
    let g = glow(t);
    let power = power * (0.55 + 0.6 * o.s.light);
    // The eye is at 1.6 m. A lamp on a wall hangs a little over it, higher where the room is.
    let eye = (1.75 + (h - 3.0).max(0.0) * 0.12).min(2.9);
    let step = match a { Cove | Belt => 3.4, Wash => (h / 3.0).clamp(1.2, 2.6), Bars => 1.4 + 1.4 * k, Ribs => 3.0 + 1.6 * k, Bulkheads => 4.0 * k + 1.0, Wall => 5.0, _ => (h * 0.9).clamp(2.4, 4.2) };
    let far = |s: f64| (s * 2.1).clamp(3.0, 9.0);
    if a == Ribs { // Portals: up one wall, over, and down the other, on every bay. The oldest corridor in space.
        let along = w >= d; let (len, wide) = if along { (w, d) } else { (d, w) }; let n = (len / step).round().clamp(1.0, 12.0) as usize; let e = 0.05; let deep = 0.09;
        for i in 0..n { let u = len * (i as f64 + 0.5) / n as f64;
            for side in 0..2 { let v = if side == 0 { (0.0, deep) } else { (wide - deep, wide) }; let q = if along { [u, (v.0 + v.1) * 0.5] } else { [(v.0 + v.1) * 0.5, u] }; let inn = if side == 0 { 0.6 } else { -0.6 }; let p = if along { [u, q[1] + inn] } else { [q[0] + inn, u] };
                if (o.s.outside)(p[0], p[1]) || door(o, p, 0.5) { continue } let f = (o.s.floor)(p[0], p[1]); let top = (o.s.ceiling)(q[0], q[1]).min((o.s.ceiling)(p[0], p[1])); if top - f < 2.0 { continue }
                let mut put = |x: f64, y: (f64, f64), v: (f64, f64), s: Stuff| if along { o.bar((u - x, u + x), y, v, s) } else { o.bar(v, y, (u - x, u + x), s) };
                put(e, (f + 0.12, top - 0.05), v, g); put(e + 0.09, (f, top), if side == 0 { (0.0, deep - 0.03) } else { (wide - deep + 0.03, wide) }, m);
                let mid = (f + (top - f) * 0.5).min(f + 3.4); o.round([p[0], mid, p[1]], far(step), power * 0.8, t) }
            let q = if along { [u, wide * 0.5] } else { [wide * 0.5, u] };
            if o.s.flat { if let Some(top) = o.over(q[0], q[1], if along { e } else { wide * 0.4 }, if along { wide * 0.4 } else { e }) { let v = (0.35, wide - 0.35); if along { o.bar((u - e, u + e), (top - 0.05, top - 0.01), v, g) } else { o.bar(v, (top - 0.05, top - 0.01), (u - e, u + e), g) } } } }
        return }
    let pair = rng.chance(0.5);
    for (at, e, n) in round_walls(w, d, step, if a == Bars { 34 } else { 26 }) {
        let Some((at, e, n)) = seat(o, (at, e, n)) else { continue };
        let p = [at[0] + n[0] * 0.55, at[1] + n[1] * 0.55];
        if (o.s.outside)(p[0], p[1]) { continue }
        let near = (o.s.outside)(at[0] + n[0] * 0.02, at[1] + n[1] * 0.02); if near { continue }
        let f = (o.s.floor)(p[0], p[1]); let top = (o.s.ceiling)(at[0] + n[0] * 0.05, at[1] + n[1] * 0.05).min((o.s.ceiling)(p[0], p[1])); if top - f < 2.2 { continue }
        let x = n[0] == 0.0; // the wall runs along x
        let high = matches!(a, Cove | Wash) && top - f > 3.4;
        if !high && door(o, p, e * 0.5 + 0.1) { continue }
        // u along the wall, y, and how far out of it.
        let slab = |o: &mut Out, u: (f64, f64), y: (f64, f64), v: (f64, f64), s: Stuff| { let c = if x { at[0] } else { at[1] }; let r = if x { at[1] } else { at[0] }; let q = n[0] + n[1]; let (a, b) = (r + q * v.0, r + q * v.1); let v = (a.min(b), a.max(b)); if x { o.bar((c + u.0, c + u.1), y, v, s) } else { o.bar(v, y, (c + u.0, c + u.1), s) } };
        let put = |v: f64, y: f64| [at[0] + n[0] * v, y, at[1] + n[1] * v];
        if !o.free([p[0] - 0.4, p[0] + 0.4, f + eye - 0.3, f + eye + 0.3, p[1] - 0.4, p[1] + 0.4]) && !high { continue }
        match a {
            Cove => { // A shelf a hand's width under the ceiling. The lamp lies behind its lip, so only the ceiling is seen lit.
                let drop = (h * 0.09).clamp(0.25, 0.7); let y = top - drop; slab(o, (-e * 0.5, e * 0.5), (y - 0.05, y), (0.0, 0.3), Stuff::White); slab(o, (-e * 0.5, e * 0.5), (y, y + 0.07), (0.27, 0.3), Stuff::White); slab(o, (-e * 0.5, e * 0.5), (y, y + 0.025), (0.12, 0.17), g); let q = put(0.35, y + 0.12); o.round(q, far(e).min(5.5), power * 0.75, t) }
            Belt => { let y = f + if pair { 1.05 } else { eye + 0.35 }; if y > top - 0.2 { continue } slab(o, (-e * 0.5, e * 0.5), (y - 0.07, y + 0.07), (0.0, 0.035), m); slab(o, (-e * 0.5, e * 0.5), (y - 0.025, y + 0.025), (0.0, 0.055), g); let q = put(0.35, y); o.round(q, far(e).min(6.0), power * 0.6, t) }
            Wash => { let y = top - 0.12; let v = (h / 3.0).clamp(0.5, 1.4); if !o.s.flat { continue } let q = put(v, y); if (o.s.outside)(q[0], q[2]) || !o.free([q[0] - 0.1, q[0] + 0.1, y - 0.1, y + 0.1, q[2] - 0.1, q[2] + 0.1]) { continue } o.disc(q[0], q[2], 0.08, (y - 0.12, y + 0.14), m); o.disc(q[0], q[2], 0.06, (y - 0.135, y - 0.1), g); let q = put(v * 0.45, y - 0.7); o.round(q, (h * 0.8).clamp(2.6, 5.5), power * 0.7, t) }
            Bars => { let (y0, y1) = if pair { (f + 0.3, (f + 2.6).min(top - 0.2)) } else { (f + 0.05, (top - 0.08).min(f + 5.0)) }; let b = 0.03 + 0.02 * k; slab(o, (-b - 0.03, b + 0.03), (y0 - 0.04, y1 + 0.04), (0.0, 0.03), m); slab(o, (-b, b), (y0, y1), (0.0, 0.07), g); let q = put(0.4, (y0 + y1) * 0.5); o.round(q, far(e).min(5.0), power * 0.62, t) }
            Bulkheads => { let y = f + eye + 0.25; let r = 0.11; let q = put(0.1, y); o.put(Shape::Egg, [q[0] - r, q[0] + r, y - r, y + r, q[2] - r, q[2] + r], [0.0; 5], g); slab(o, (-0.16, 0.16), (y - 0.16, y + 0.16), (0.0, 0.05), m); slab(o, (-0.015, 0.015), (y - 0.16, y + 0.16), (0.19, 0.215), m); slab(o, (-0.16, 0.16), (y - 0.015, y + 0.015), (0.19, 0.215), m); let q = put(0.45, y); o.round(q, far(e).min(7.0), power, t) }
            Wall => { let (cu, cy) = (6, 3); let s = 0.34; for i in 0..cu { for j in 0..cy { if rng.chance(0.28) { continue } let u = (i as f64 - (cu as f64 - 1.0) * 0.5) * (s + 0.06); let y = f + 0.7 + j as f64 * (s + 0.06); if y + s > top - 0.1 { continue } slab(o, (u - s * 0.5, u + s * 0.5), (y, y + s), (0.0, 0.04), g) } } slab(o, (-1.28, 1.28), (f + 0.6, (f + 0.78 + cy as f64 * 0.4).min(top)), (0.0, 0.02), m); let q = put(0.6, f + 1.3); o.round(q, 6.0, power, t) }
            _ => { // Sconces: a plate, light up the wall and down it.
                let y = f + eye; let l = 0.16 + 0.1 * k; slab(o, (-0.06, 0.06), (y - l, y + l), (0.0, 0.11), m); slab(o, (-0.045, 0.045), (y + l, y + l + 0.02), (0.02, 0.1), g); slab(o, (-0.045, 0.045), (y - l - 0.02, y - l), (0.02, 0.1), g); for s in [-1.0, 1.0] { let q = put(0.32, y + s * (l + 0.35)); o.round(q, 3.4, power * 0.62, t) } }
        }
    }
}

fn door(o: &Out, p: [f64; 2], e: f64) -> bool { o.s.doors.iter().any(|k| p[0] > k[0] - e && p[0] < k[1] + e && p[1] > k[2] - e && p[1] < k[3] + e) }

/// A line a hand over the floor, along the longest way through. It is for finding out in the dark.
fn skirting(o: &mut Out) {
    let (w, d) = (o.s.width, o.s.depth); let t = o.k.tint[2];
    for (at, e, n) in round_walls(w, d, 2.4, 40) {
        let Some((at, e, n)) = seat(o, (at, e, n)) else { continue };
        let p = [at[0] + n[0] * 0.4, at[1] + n[1] * 0.4];
        if (o.s.outside)(p[0], p[1]) || (o.s.outside)(at[0] + n[0] * 0.02, at[1] + n[1] * 0.02) || door(o, p, e * 0.5) { continue }
        let f = (o.s.floor)(p[0], p[1]); let (u, b) = (e * 0.36, 0.03);
        if n[0] == 0.0 { let z = at[1] + n[1] * b * 0.5; o.bar((at[0] - u, at[0] + u), (f + 0.16, f + 0.2), (z - b * 0.5, z + b * 0.5), glow(t)) } else { let x = at[0] + n[0] * b * 0.5; o.bar((x - b * 0.5, x + b * 0.5), (f + 0.16, f + 0.2), (at[1] - u, at[1] + u), glow(t)) }
        o.round([p[0], f + 0.25, p[1]], 2.4, 0.3, t);
    }
}

/// One red lamp where somebody should have stopped.
fn beacons(o: &mut Out, rng: &mut Rng) {
    let all = round_walls(o.s.width, o.s.depth, 6.0, 12);
    for _ in 0..6 { let Some((at, _, n)) = seat(o, all[rng.below(all.len())]) else { continue }; let p = [at[0] + n[0] * 0.5, at[1] + n[1] * 0.5]; if (o.s.outside)(p[0], p[1]) || (o.s.outside)(at[0] + n[0] * 0.02, at[1] + n[1] * 0.02) || door(o, p, 0.6) { continue }
        let y = ((o.s.floor)(p[0], p[1]) + 2.7).min((o.s.ceiling)(p[0], p[1]) - 0.35); let (x, z) = (at[0] + n[0] * 0.14, at[1] + n[1] * 0.14); o.disc(x, z, 0.12, (y - 0.05, y), Stuff::Dark); o.put(Shape::Egg, [x - 0.09, x + 0.09, y - 0.02, y + 0.2, z - 0.09, z + 0.09], [0.0; 5], Stuff::LampRed); o.round([p[0], y, p[1]], 8.0, 0.7, 2); return }
}

/// How many different looks there are before a single length is changed: setups, colours and what is left out.
pub fn looks() -> u64 {
    let families: u64 = 14; let general = GENERAL.len() as u64 + 1; let accent = ACCENT.len() as u64 + 1;
    // Spacing, size, length and hang, each in steps that can be told apart by eye.
    let steps = 13 * 13 * 14 * 12;
    families * general * accent * 2 * 2 * 8 * 8 * 8 * steps * 2 * 5
}
