//! Where a water slide ends. In a park nobody drops out of a hole in a wall: the pipe comes through the wall and opens into
//! a trough, the trough runs out nearly level until its lip lies on the water, there is deep water in front of it and free
//! water beside it, and a ladder with two rails at the far end, where nobody comes down on top of you.
use crate::insides::Stuff;
use crate::venue::{Lamp, Part, Shape};

/// How much higher than the lip the bottom of the trough lies, by metres from the landing point against the way you ride.
pub const PROFILE: [(f64, f64); 5] = [(-6.4, 0.80), (-4.8, 0.42), (-3.2, 0.16), (-1.9, 0.04), (-0.8, 0.0)];
/// Water in front of the lip, water beside the trough, and how deep it is where you land. Metres.
pub const AHEAD: f64 = 5.0;
pub const BESIDE: f64 = 1.2;
pub const DEEP: f64 = 1.2;

pub struct Landing {
    /// Holes in the floor: x0, x1, y0, y1, z0, z1. The floor is at 0.
    pub cuts: Vec<[f64; 6]>,
    /// x0, x1, z0, z1 and the surface.
    pub water: [f64; 5],
    pub parts: Vec<Part>,
    pub lamps: Vec<Lamp>,
}

/// `at` is the landing point, `dir` the way you ride (one of the four), `free` the metres from there to the far wall, and
/// `half` half the width of the trough.
pub fn landing(at: [f64; 2], dir: [f64; 2], free: f64, half: f64) -> Landing {
    let end = (free - 1.3).clamp(4.4, 8.5);
    let wide = half + BESIDE;
    let flat = |t: (f64, f64), s: (f64, f64)| {
        let p = |t: f64, s: f64| [at[0] + dir[0] * t - dir[1] * s, at[1] + dir[1] * t + dir[0] * s];
        let (a, b) = (p(t.0, s.0), p(t.1, s.1));
        [a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1])]
    };
    let solid = |t: (f64, f64), y: (f64, f64), s: (f64, f64)| { let q = flat(t, s); [q[0], q[1], y.0, y.1, q[2], q[3]] };
    let mut parts = vec![];
    let mut trim = |shape: Shape, t: (f64, f64), y: (f64, f64), s: (f64, f64), p: [f64; 5], stuff: Stuff| parts.push(Part { shape, b: solid(t, y, s), p, stuff, solid: false, loose: 0 });
    // A shelf half a metre down goes round it, so that you can also walk out. Not in front of the ladder.
    let cuts = vec![solid((-3.6, end), (-0.5, 0.6), (-wide, wide)), solid((-2.9, end - 0.7), (-DEEP, 0.6), (0.7 - wide, wide - 0.7)), solid((end - 0.8, end), (-DEEP, 0.6), (-0.55, 0.55))];
    // A rim of stone, a finger high.
    let (rim, none) = (0.32, [0.0; 5]);
    for s in [-1.0, 1.0] { let q = (s * wide, s * (wide + rim)); trim(Shape::Block, (-3.6 - rim, end + rim), (-0.02, 0.05), (q.0.min(q.1), q.0.max(q.1)), none, Stuff::Stone) }
    for q in [(-wide, -0.5), (0.5, wide)] { trim(Shape::Block, (end, end + rim), (-0.02, 0.05), q, none, Stuff::Stone) }
    // The ladder: two rails that rise over the rim and bend back to the floor, and rungs a hand apart.
    let along = if dir[0] != 0.0 { 0.0 } else { 2.0 };
    for s in [-0.27, 0.27] {
        trim(Shape::Pillar, (end - 0.12, end - 0.08), (-DEEP + 0.05, 0.92), (s - 0.02, s + 0.02), none, Stuff::Chrome);
        trim(Shape::Drum, (end - 0.12, end + 0.52), (0.90, 0.94), (s - 0.02, s + 0.02), [along, 0.0, 0.0, 0.0, 0.0], Stuff::Chrome);
        trim(Shape::Pillar, (end + 0.48, end + 0.52), (0.0, 0.92), (s - 0.02, s + 0.02), none, Stuff::Chrome);
        trim(Shape::Pillar, (end + 0.42, end + 0.58), (0.0, 0.03), (s - 0.08, s + 0.08), none, Stuff::Chrome);
    }
    for i in 0..4 { let y = -DEEP + 0.24 + i as f64 * 0.27; trim(Shape::Block, (end - 0.14, end - 0.06), (y, y + 0.03), (-0.27, 0.27), none, Stuff::Chrome) }
    parts.push(Part { shape: Shape::Ladder, b: solid((end - 0.75, end), (-DEEP, 0.06), (-0.5, 0.5)), p: [along, dir[0] + dir[1], 0.0, 0.0, 0.0], stuff: Stuff::Chrome, solid: false, loose: 0 });
    // Two saddles carry the trough where it comes over the rim.
    for (t, y) in [(-3.45, 0.18), (-4.7, 0.40)] { for s in [-0.55, 0.55] { let mut leg = |t: (f64, f64), y: (f64, f64), s: (f64, f64)| parts.push(Part { shape: Shape::Block, b: solid(t, y, s), p: none, stuff: Stuff::Steel, solid: false, loose: 0 }); leg((t - 0.05, t + 0.05), (-0.5, y + 0.10), (s * half - 0.06, s * half + 0.06)) } }
    let mid = |t: f64, s: f64, y: f64| { let q = flat((t, t), (s, s)); [q[0], y, q[2]] };
    let lamps = [-1.0, 1.0].map(|s| Lamp { at: mid(end * 0.45, s * (wide - 0.9), -0.45), half: [5.5, 0.0], power: 0.62, tint: 7, point: true, bare: true }).into();
    let q = flat((-3.6, end), (-wide, wide));
    Landing { cuts, water: [q[0], q[1], q[2], q[3], -0.12], parts, lamps }
}
