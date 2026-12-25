//! Where a water slide ends. In a park nobody drops out of a hole in a wall: the pipe comes through the wall and opens into
//! a trough, the trough runs out nearly level until its lip lies on the water, there is deep water in front of it and free
//! water beside it, and a ladder with two rails at the far end, where nobody comes down on top of you.
use crate::insides::Stuff;
use crate::math::Rng;
use crate::venue::{Lamp, Part, Shape};

/// How much higher than the lip the bottom of the trough lies, by metres from the landing point against the way you ride.
pub const PROFILE: [(f64, f64); 5] = [(-6.4, 0.80), (-4.8, 0.42), (-3.2, 0.16), (-1.9, 0.04), (-0.8, 0.0)];
/// Water in front of the lip, water beside the trough, and how deep it is where you land. Metres.
pub const AHEAD: f64 = 5.0;
pub const BESIDE: f64 = 1.2;
pub const DEEP: f64 = 1.2;

/// How a slide runs. One of them is drawn for every slide, and then every bend and every metre of fall.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { /** An even fall and lazy bends. */ Glide, /** Always round the same way. */ Coil, /** Flat, and then the floor goes. */ Plunge, /** Short falls and flats, one after another. */ Rapids, /** From side to side. */ Wander }

/// Steepest and least fall for every metre along. Four metres down for five along is what a park calls a speed slide.
pub const STEEP: f64 = 0.8;
pub const LEAST: f64 = 0.035;

/// A slide over a chain of square cells: where it turns, how it falls and how it swings.
pub struct Course {
    pub mood: Mood,
    /// How far down it is after every half cell, metres, from 0.
    pub fall: Vec<f64>,
    /// At every border between two cells, how far off the middle, metres.
    pub sway: Vec<f64>,
}

/// Which way the next cell lies: -1, 0 or 1. `n` is how many are behind us.
pub fn turn(mood: Mood, hand: i32, n: usize, rng: &mut Rng) -> i32 {
    match mood {
        Mood::Glide => if rng.chance(0.4) { if rng.chance(0.5) { 1 } else { -1 } } else { 0 },
        Mood::Coil => if rng.chance(0.85) { hand } else { 0 },
        Mood::Plunge => if rng.chance(0.18) { hand } else { 0 },
        Mood::Rapids => if rng.chance(0.55) { if rng.chance(0.5) { 1 } else { -1 } } else { 0 },
        Mood::Wander => if rng.chance(0.7) { if n % 2 == 0 { hand } else { -hand } } else { 0 },
    }
}
pub fn mood(rng: &mut Rng) -> Mood { [Mood::Glide, Mood::Coil, Mood::Coil, Mood::Plunge, Mood::Rapids, Mood::Wander][rng.below(6)] }

/// The fall and the swing over `cells` cells of `size` metres, `down` metres in all. It begins and ends gently.
pub fn course(mood: Mood, cells: usize, size: f64, down: f64, rng: &mut Rng) -> Course {
    let n = cells * 2;
    let half = size * 0.5;
    let (cliff, wide) = (rng.range(0.25, 0.7), rng.range(0.08, 0.22));
    let mut much: Vec<f64> = (0..n).map(|i| {
        let t = (i as f64 + 0.5) / n as f64;
        let a = match mood {
            Mood::Glide => rng.range(0.8, 1.2),
            Mood::Coil => rng.range(0.7, 1.3),
            Mood::Plunge => 0.35 + 3.5 * (-((t - cliff) / wide) * ((t - cliff) / wide)).exp(),
            Mood::Rapids => if i % 2 == 0 { rng.range(1.2, 2.4) } else { rng.range(0.1, 0.5) },
            Mood::Wander => rng.range(0.4, 1.6),
        };
        if i == 0 { a.min(0.5) } else if i + 1 == n { a.min(0.4) } else { a }
    }).collect();
    let (lo, hi) = (LEAST * half, STEEP * half);
    let sum: f64 = much.iter().sum();
    let rest = (down - lo * n as f64).max(0.0);
    for q in much.iter_mut() { *q = lo + rest * *q / sum }
    // What would be too steep is spread over the rest.
    for _ in 0..24 {
        let over: f64 = much.iter().map(|q| (q - hi).max(0.0)).sum();
        if over < 1e-9 { break }
        let room: f64 = much.iter().map(|q| (hi - q).max(0.0)).sum();
        for q in much.iter_mut() { if *q > hi { *q = hi } else if room > 1e-9 { *q += (hi - *q) * (over / room).min(1.0) } }
    }
    let mut fall = vec![0.0];
    for q in &much { fall.push(fall[fall.len() - 1] + q) }
    // Whatever is left of rounding goes into the last one: the end is where it was asked for.
    let k = down / fall[n].max(1e-9);
    for q in fall.iter_mut() { *q *= k }
    let far = size * match mood { Mood::Glide => 0.09, Mood::Coil => 0.05, Mood::Plunge => 0.04, Mood::Rapids => 0.16, Mood::Wander => 0.19 };
    let mut side = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let sway = (0..=cells).map(|i| { if i == 0 || i == cells { return 0.0 } side = -side; side * rng.range(0.3, 1.0) * far }).collect();
    Course { mood, fall, sway }
}

impl Course {
    /// How far down it is at a share of the way, 0 to 1.
    pub fn down(&self, t: f64) -> f64 { let n = self.fall.len() - 1; let q = t.clamp(0.0, 1.0) * n as f64; let i = (q as usize).min(n - 1); self.fall[i] + (self.fall[i + 1] - self.fall[i]) * (q - i as f64) }

    /// The line of the pipe over cells that touch: x, how far down, z. `centre` has every cell, `into` the way into the
    /// first and out of the last one. The borders at both ends are left out, for there the two rooms begin.
    pub fn line(&self, centre: &[[f64; 2]], into: [f64; 2], size: f64) -> Vec<[f64; 3]> {
        let n = centre.len();
        let dir = |i: usize| if i == 0 { into } else { [(centre[i][0] - centre[i - 1][0]) / size, (centre[i][1] - centre[i - 1][1]) / size] };
        let h = size * 0.5;
        let mut out = vec![];
        for i in 0..n {
            let c = centre[i];
            let a = dir(i);
            let b = if i + 1 < n { dir(i + 1) } else { a };
            let (p, q) = (self.sway[i], if i + 1 < n { self.sway[i + 1] } else { 0.0 });
            // Left of the way we go.
            let (na, nb) = ([-a[1], a[0]], [-b[1], b[0]]);
            if a[0] * b[0] + a[1] * b[1] > 0.5 {
                let m = (p + q) * 0.5;
                out.push([c[0] + na[0] * m, self.down((i as f64 + 0.5) / n as f64), c[1] + na[1] * m]);
            } else {
                // Where the way in and the way out cross, and from there a round corner cut as far as the shorter of the two allows.
                let x = [c[0] + na[0] * p + nb[0] * q, c[1] + na[1] * p + nb[1] * q];
                let (la, lb) = (h + nb[0] * q * a[0] + nb[1] * q * a[1], h - na[0] * p * b[0] - na[1] * p * b[1]);
                let k = 0.293 * la.min(lb);
                out.push([x[0] - a[0] * k + b[0] * k, self.down((i as f64 + 0.5) / n as f64), x[1] - a[1] * k + b[1] * k]);
            }
            if i + 1 < n { out.push([c[0] + b[0] * h + nb[0] * q, self.down((i as f64 + 1.0) / n as f64), c[1] + b[1] * h + nb[1] * q]) }
        }
        out
    }
}

pub struct Landing {
    /// Holes in the floor: x0, x1, y0, y1, z0, z1. The floor is at 0.
    pub cuts: Vec<[f64; 6]>,
    /// x0, x1, z0, z1 and the surface.
    pub water: [f64; 5],
    pub parts: Vec<Part>,
    pub lamps: Vec<Lamp>,
}

/// `at` is the landing point, `dir` the way you ride (one of the four), `free` the metres from there to the far wall, and
/// `half` half the width of the trough. The same `seed` gives the same pool: how long, how wide and how deep it is.
pub fn landing(at: [f64; 2], dir: [f64; 2], free: f64, half: f64, seed: u64) -> Landing {
    let mut rng = Rng::new(seed);
    let most = (free - 1.3).clamp(4.4, 13.0);
    let end = rng.range(4.4f64.max(most * 0.6), most);
    let wide = half + BESIDE + rng.unit() * 0.9;
    let deep = DEEP + (rng.unit() * 1.4 * 2.0).round() * 0.5;
    let flat = |t: (f64, f64), s: (f64, f64)| {
        let p = |t: f64, s: f64| [at[0] + dir[0] * t - dir[1] * s, at[1] + dir[1] * t + dir[0] * s];
        let (a, b) = (p(t.0, s.0), p(t.1, s.1));
        [a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1])]
    };
    let solid = |t: (f64, f64), y: (f64, f64), s: (f64, f64)| { let q = flat(t, s); [q[0], q[1], y.0, y.1, q[2], q[3]] };
    let mut parts = vec![];
    let mut trim = |shape: Shape, t: (f64, f64), y: (f64, f64), s: (f64, f64), p: [f64; 5], stuff: Stuff| parts.push(Part { shape, b: solid(t, y, s), p, stuff, solid: false, loose: 0 });
    // A shelf half a metre down goes round it, so that you can also walk out. Not in front of the ladder.
    let cuts = vec![solid((-3.6, end), (-0.5, 0.6), (-wide, wide)), solid((-2.9, end - 0.7), (-deep, 0.6), (0.7 - wide, wide - 0.7)), solid((end - 0.8, end), (-deep, 0.6), (-0.55, 0.55))];
    // A rim of stone, a finger high.
    let (rim, none) = (0.32, [0.0; 5]);
    for s in [-1.0, 1.0] { let q = (s * wide, s * (wide + rim)); trim(Shape::Block, (-3.6 - rim, end + rim), (-0.02, 0.05), (q.0.min(q.1), q.0.max(q.1)), none, Stuff::Stone) }
    for q in [(-wide, -0.5), (0.5, wide)] { trim(Shape::Block, (end, end + rim), (-0.02, 0.05), q, none, Stuff::Stone) }
    // The ladder: two rails that rise over the rim and bend back to the floor, and rungs a hand apart.
    let along = if dir[0] != 0.0 { 0.0 } else { 2.0 };
    for s in [-0.27, 0.27] {
        trim(Shape::Pillar, (end - 0.12, end - 0.08), (-deep + 0.05, 0.92), (s - 0.02, s + 0.02), none, Stuff::Chrome);
        trim(Shape::Drum, (end - 0.12, end + 0.52), (0.90, 0.94), (s - 0.02, s + 0.02), [along, 0.0, 0.0, 0.0, 0.0], Stuff::Chrome);
        trim(Shape::Pillar, (end + 0.48, end + 0.52), (0.0, 0.92), (s - 0.02, s + 0.02), none, Stuff::Chrome);
        trim(Shape::Pillar, (end + 0.42, end + 0.58), (0.0, 0.03), (s - 0.08, s + 0.08), none, Stuff::Chrome);
    }
    for i in 0..((deep - 0.12) / 0.27) as usize { let y = -deep + 0.24 + i as f64 * 0.27; trim(Shape::Block, (end - 0.14, end - 0.06), (y, y + 0.03), (-0.27, 0.27), none, Stuff::Chrome) }
    parts.push(Part { shape: Shape::Ladder, b: solid((end - 0.75, end), (-deep, 0.06), (-0.5, 0.5)), p: [along, dir[0] + dir[1], 0.0, 0.0, 0.0], stuff: Stuff::Chrome, solid: false, loose: 0 });
    // Two saddles carry the trough where it comes over the rim.
    for (t, y) in [(-3.45, 0.18), (-4.7, 0.40)] { for s in [-0.55, 0.55] { let mut leg = |t: (f64, f64), y: (f64, f64), s: (f64, f64)| parts.push(Part { shape: Shape::Block, b: solid(t, y, s), p: none, stuff: Stuff::Steel, solid: false, loose: 0 }); leg((t - 0.05, t + 0.05), (-0.5, y + 0.10), (s * half - 0.06, s * half + 0.06)) } }
    let mid = |t: f64, s: f64, y: f64| { let q = flat((t, t), (s, s)); [q[0], y, q[2]] };
    let lamps = [-1.0, 1.0].map(|s| Lamp { at: mid(end * 0.45, s * (wide - 0.9), -0.45), half: [5.5, 0.0], power: 0.62, tint: 7, point: true, bare: true }).into();
    let q = flat((-3.6, end), (-wide, wide));
    Landing { cuts, water: [q[0], q[1], q[2], q[3], -0.12], parts, lamps }
}
