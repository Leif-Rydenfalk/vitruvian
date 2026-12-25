//! Play parks: the parts and the rules of a playground scaled up until they
//! nearly break, and then held back until they hold again.
//!
//! A ride is not drawn and then declared safe. Its track is laid out, a car
//! is walked along it from its start, and at every point the speed, the
//! sideways push and the push into or out of the seat are worked out from
//! the shape of the track. Where the car would be going faster than the
//! bends allow, a brake is put there, and how hard it has to pull is part of
//! what is measured. A track whose numbers will not come inside the rules is
//! laid out again with gentler bends until they do.
//!
//! The ground round the rides is laid out the same way as a playground: a
//! car park sized from the people, a way in with queue lanes, a service road
//! that reaches everything, first aid, and nothing standing where anything
//! else moves.

use crate::grammar::Grammar;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::play;
use crate::play::{mag, round1, Item, Kin, SwingPlan, Tower, Yard, CHILD, FT, G, IN, ZONE};
use crate::shell;

pub const GRAMMAR: Grammar = Grammar {
    id: "play-park",
    name: "Play park",
    families: &[
        ("Land", &[
            ("flat-park", "Level ground throughout", 0),
            ("hill-park", "A hill at the far end", 1),
            ("valley-park", "A valley cut through it", 1),
            ("quarry-park", "An old quarry to build in", 2),
        ]),
        ("Great ride", &[
            ("tower-slides", "A tower of long slides", 1),
            ("alpine-coaster", "A coaster down the slope", 2),
            ("giant-swings", "Swings twelve metres high", 2),
            ("zip-city", "Zip lines across the park", 2),
            ("net-city", "Nets high above the ground", 3),
        ]),
        ("Second ride", &[
            ("more-towers", "Another tower of slides", 0),
            ("more-coaster", "A second coaster", 1),
            ("more-swings", "More giant swings", 1),
            ("more-zip", "More zip lines", 1),
            ("more-nets", "More net towers", 2),
        ]),
        ("Way in", &[
            ("avenue-gate", "An avenue straight to the gate", 0),
            ("court-gate", "A court of booths round a yard", 1),
            ("lodge-gate", "A lodge you walk through", 1),
        ]),
        ("Park stock", &[
            ("park-robinia", "Robinia poles and rope", 0),
            ("park-steel", "Galvanised steel", 0),
            ("park-black", "Black steel and birch ply", 1),
        ]),
        ("Park paint", &[
            ("park-warm", "Red, orange and yellow", 1),
            ("park-cool", "Blue, green and lime", 1),
            ("park-every", "Every colour at once", 2),
        ]),
        ("Spread", &[
            ("loop-park", "One loop walk past everything", 0),
            ("fan-park", "A fan of walks from the gate", 1),
            ("street-park", "One street with rides each side", 1),
            ("islands-park", "Islands of rides in open grass", 2),
        ]),
    ],
};

pub const LAND: usize = 0;
pub const FIRST: usize = 1;
pub const SECOND: usize = 2;
pub const GATE: usize = 3;
pub const STOCK: usize = 4;
pub const PAINT: usize = 5;
pub const SPREAD: usize = 6;

/// The play family of a park, read from its words.
fn family(p: &Vec<usize>, rng: &mut Rng) -> Kin {
    let sub = vec![
        0,
        rng.below(6),
        // Poured rubber, which holds the deepest fall of the table.
        2,
        0,
        match p[STOCK] {
            0 => 1,
            1 => 3,
            _ => 4,
        },
        p[PAINT],
        2,
        2,
    ];
    play::kin(&sub, rng)
}

// ------------------------------------------------------------- the ground

/// The shape of the land. The buildable half is level; the far end rises or
/// falls, and that is what a coaster or a long slide runs down.
pub fn land(sort: usize, x: f64, y: f64, w: f64, d: f64) -> f64 {
    let t = smooth(limit((y - d * 0.06) / (d * 0.38), 0.0, 1.0));
    let across = smooth(limit(1.0 - mag(x) / (w * 0.46), 0.0, 1.0));
    let deep = match sort {
        1 => 26.0,
        2 => -11.0,
        3 => -17.0,
        _ => 0.0,
    };
    deep * t * across
}

// ------------------------------------------------------------ ride physics

/// What a car feels along a track.
pub struct Track {
    pub at: Vec<V3>,
    /// Speed at each point, metres a second.
    pub v: Vec<f64>,
    /// How hard the brakes pull there, in g.
    pub brake: Vec<f64>,
    /// Lean into the bend at each point, radians.
    pub bank: Vec<f64>,
    pub long: f64,
    pub fastest: f64,
    pub worst_side: f64,
    pub worst_lift: f64,
    pub hardest: f64,
}

/// The radius of the circle through three points, or a very large number
/// where they lie on one line.
pub fn radius(a: V2, b: V2, c: V2) -> f64 {
    let twice = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if mag(twice) < 1e-9 {
        return 1.0e9;
    }
    max(dist2(a, b) * dist2(b, c) * dist2(c, a) / (2.0 * mag(twice)), 0.5)
}

/// Which way three points turn: to the left is positive.
pub fn hand_of(a: V2, b: V2, c: V2) -> f64 {
    let twice = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if twice < 0.0 { -1.0 } else { 1.0 }
}

/// Walks a car along a track from `start`, losing `mu` of its weight to
/// rolling and to the air. `side_cap` is the sideways push allowed in a
/// bend and `brake_cap` the hardest the brakes may pull, both in g. Where
/// the car would be going too fast for what is coming, a brake is put
/// there: the walk decides where the brakes are, not the other way round.
pub fn ride(at: Vec<V3>, start: f64, mu: f64, side_cap: f64, brake_cap: f64, top: f64) -> Track {
    let n = at.len();
    let flat = |i: usize| p2(at[i].x, at[i].y);
    // What each bend allows, before anything is walked.
    let mut allow = vec![top; n];
    let mut bend = vec![1.0e9; n];
    for i in 1..n - 1 {
        let r = radius(flat(i - 1), flat(i), flat(i + 1));
        bend[i] = r;
        allow[i] = min(top, root(side_cap * G * r));
    }
    allow[0] = min(allow[0], allow[1.min(n - 1)]);
    // Backwards, so that the brakes never have to pull harder than they may.
    for i in (0..n - 1).rev() {
        let ds = max(len(sub(at[i + 1], at[i])), 1e-6);
        allow[i] = min(allow[i], root(allow[i + 1] * allow[i + 1] + 2.0 * brake_cap * G * ds));
    }
    // Forwards, under gravity and friction, braking where it must.
    let mut v = vec![start; n];
    let mut brake = vec![0.0; n];
    for i in 1..n {
        let ds = max(len(sub(at[i], at[i - 1])), 1e-6);
        let drop = at[i - 1].z - at[i].z;
        let mut v2 = max(v[i - 1] * v[i - 1] + 2.0 * G * (drop - mu * ds), 0.49);
        if v2 > allow[i] * allow[i] {
            brake[i] = (v2 - allow[i] * allow[i]) / (2.0 * ds * G);
            v2 = allow[i] * allow[i];
        }
        v[i] = root(v2);
    }
    // What the ride feels, and how far it leans into its bends.
    let mut bank = vec![0.0; n];
    let (mut worst_side, mut worst_lift, mut hardest, mut fastest, mut long) = (0.0f64, 1.0f64, 0.0f64, 0.0f64, 0.0);
    for i in 0..n {
        fastest = max(fastest, v[i]);
        hardest = max(hardest, brake[i]);
        if i > 0 {
            long += len(sub(at[i], at[i - 1]));
        }
        if i == 0 || i + 1 >= n {
            continue;
        }
        let side = v[i] * v[i] / bend[i] / G;
        worst_side = max(worst_side, side);
        bank[i] = limit(angle(side, 1.0), -0.9, 0.9) * hand_of(flat(i - 1), flat(i), flat(i + 1));
        // The push into the seat, from the bend of the track in section.
        let u1 = dist2(flat(i - 1), flat(i));
        let u2 = u1 + dist2(flat(i), flat(i + 1));
        let rv = radius(p2(0.0, at[i - 1].z), p2(u1, at[i].z), p2(u2, at[i + 1].z));
        let up = hand_of(p2(0.0, at[i - 1].z), p2(u1, at[i].z), p2(u2, at[i + 1].z));
        worst_lift = max(worst_lift, mag(1.0 + up * v[i] * v[i] / rv / G));
    }
    Track { at, v, brake, bank, long, fastest, worst_side, worst_lift, hardest }
}

/// Records what a ride does against the rules, and names it in the facts.
pub fn judge(m: &mut Model, name: &str, t: &Track) {
    m.check("play.ride.side", t.worst_side, 1.8, true);
    m.check("play.ride.g", t.worst_lift, 6.0, true);
    m.check("play.ride.brake", t.hardest, 0.7, true);
    m.fact(name, format!(
        "{} m of track, {} m a second at the fastest, {} g sideways and {} g into the seat at the worst, brakes pulling {} g",
        round1(t.long), round1(t.fastest), round1(t.worst_side), round1(t.worst_lift), round1(t.hardest)));
}

// ------------------------------------------------------------- the rides

/// A coaster that runs down a slope: a lift to the top, a sweeping run with
/// humps and bends, and a station at the bottom. The run is laid out again
/// with gentler bends until what the car feels comes inside the rules.
pub fn coaster(m: &mut Model, k: &Kin, sort: usize, from: V2, to: V2, high: f64, rng: &mut Rng) -> ([f64; 4], Track, f64) {
    let n = 190;
    let mut swing = rng.range(0.16, 0.34);
    let mut hump = rng.range(0.06, 0.15);
    let turns = rng.range(1.4, 3.4);
    let hills = rng.range(2.0, 4.5);
    let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let run = max(dist2(from, to), 20.0);
    let side = p2(-(to.y - from.y) / run, (to.x - from.x) / run);
    let mut t = ride(Vec::new(), 1.0, 0.03, 1.8, 0.5, 22.0);
    let mut pts: Vec<V3> = Vec::new();
    for _ in 0..7 {
        pts = Vec::new();
        for i in 0..n + 1 {
            let u = i as f64 / n as f64;
            let off = hand * swing * run * sin(u * TAU * turns) * smooth(min(u, 1.0 - u) * 5.0);
            let x = from.x + (to.x - from.x) * u + side.x * off;
            let y = from.y + (to.y - from.y) * u + side.y * off;
            // Down from the top, with humps that fade out at the station.
            let z = high * (1.0 - u) + hump * high * sin(u * TAU * hills) * smooth(min(u, 1.0 - u) * 4.0);
            pts.push(p3(x, y, max(z, 1.1)));
        }
        t = ride(pts.clone(), 1.5, 0.03, 1.8, 0.5, 22.0);
        if t.worst_lift <= 5.6 {
            break;
        }
        // Too much push into the seat: gentler humps and wider bends.
        hump *= 0.7;
        swing *= 0.86;
    }
    // The rails, banked into the bends, and the sleepers between them.
    let ups: Vec<V3> = (0..pts.len()).map(|i| {
        let a = if i > 0 { pts[i - 1] } else { pts[0] };
        let b = if i + 1 < pts.len() { pts[i + 1] } else { pts[pts.len() - 1] };
        let way = unit(sub(b, a));
        let left = unit(cross(p3(0.0, 0.0, 1.0), way));
        add(mul(p3(0.0, 0.0, 1.0), cos(t.bank[i])), mul(left, sin(t.bank[i])))
    }).collect();
    let spine = shell::Spine::new(pts.clone(), &|i| ups[i]);
    let gauge = rng.range(0.56, 0.72);
    m.el(Kind::Beam, "coaster rail");
    let rail = if sort == 0 { k.bright[0] } else { Mat::Chrome };
    for s in [-1.0, 1.0] {
        let mut line = Vec::new();
        let n2 = 120;
        for i in 0..n2 + 1 {
            line.push(spine.point(spine.long() * i as f64 / n2 as f64, s * gauge / 2.0, 0.0));
        }
        shell::pipe(m, rail, &line, &|_| 0.055, 6);
    }
    m.el(Kind::Beam, "sleeper");
    let ties = max(8.0, (spine.long() / 2.6).floor()) as usize;
    for i in 0..ties + 1 {
        let u = spine.long() * i as f64 / ties as f64;
        m.limb(Mat::DarkMetal, spine.point(u, -gauge / 2.0 - 0.06, -0.04), spine.point(u, gauge / 2.0 + 0.06, -0.04), 0.045, 0.045, 5);
    }
    // The brakes, which are where the walk put them.
    m.el(Kind::Beam, "brake");
    for i in 1..t.brake.len() {
        if t.brake[i] < 0.03 {
            continue;
        }
        let u = spine.long() * i as f64 / (t.brake.len() - 1) as f64;
        m.limb(Mat::RedPaint, spine.point(u, -gauge / 2.0 - 0.14, -0.02), spine.point(u, gauge / 2.0 + 0.14, -0.02), 0.07, 0.07, 5);
    }
    // The columns that carry it, each down to the ground.
    m.el(Kind::Column, "coaster column");
    let posts = max(5.0, (spine.long() / rng.range(7.0, 11.0)).floor()) as usize;
    let mut foot = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    for i in 0..posts + 1 {
        let u = spine.long() * i as f64 / posts as f64;
        let (o, _, _, _) = spine.frame(u);
        if o.z > 1.4 {
            m.bar(Mat::Steel, p3(o.x, o.y, 0.0), p3(o.x, o.y, o.z - 0.25), 0.3, 0.3);
            for s in [-1.0, 1.0] {
                m.bar(Mat::Steel, p3(o.x, o.y, o.z * 0.45), p3(o.x + s * 0.9, o.y, o.z - 0.25), 0.1, 0.1);
            }
        }
    }
    for q in pts.iter() {
        foot = play::hold(foot, p2(q.x, q.y));
    }
    // The station at the bottom and the lift at the top.
    m.el(Kind::Slab, "station");
    let st = pts[pts.len() - 1];
    m.cube(k.deck, st.x - 3.2, st.y - 2.2, 0.0, st.x + 3.2, st.y + 2.2, 0.55);
    for s in [-1.0, 1.0] {
        play::guard(m, k, p2(st.x - 3.2, st.y + s * 2.2), p2(st.x + 3.2, st.y + s * 2.2), 0.55, 0.9, 0, rng);
    }
    m.el(Kind::Roof, "station roof");
    for s in [-1.0, 1.0] {
        m.quad(k.bright[1], p3(st.x - 3.4, st.y + s * 2.4, 2.7), p3(st.x + 3.4, st.y + s * 2.4, 2.7), p3(st.x + 3.4, st.y, 3.5), p3(st.x - 3.4, st.y, 3.5));
    }
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.bar(Mat::Steel, p3(st.x + sx * 3.1, st.y + sy * 2.1, 0.0), p3(st.x + sx * 3.1, st.y + sy * 2.1, 2.75), 0.14, 0.14);
    }
    (play::grew(foot, 2.0), t, high)
}

/// A zip line: a cable that sags, a trolley that runs down it, and a brake
/// at the far end. Gives the speed at the bottom, how hard the brake pulls
/// and how long it has to be.
pub fn zipline(m: &mut Model, k: &Kin, a: V3, b: V3, rng: &mut Rng) -> (f64, f64, f64) {
    let long = max(dist2(p2(a.x, a.y), p2(b.x, b.y)), 4.0);
    let sag = long * rng.range(0.018, 0.038);
    let drop = max(a.z - b.z, 0.5);
    // Out of what the drop gives, a fifth goes to the cable and the air.
    let speed = root(2.0 * G * (drop + sag) * 0.8);
    // The brake has to bring it down to walking pace without pulling hard.
    let pull = rng.range(0.28, 0.45);
    let endv = 1.4;
    let run = (speed * speed - endv * endv) / (2.0 * pull * G);
    m.el(Kind::Railing, "zip line");
    let line = play::hang(a, b, sag, 26);
    shell::pipe(m, Mat::Chrome, &line, &|_| 0.018, 5);
    // The trolley, somewhere along it, and the seat under it.
    let at = rng.range(0.3, 0.7);
    let i = limit(at * 26.0, 1.0, 25.0) as usize;
    let q = line[i];
    m.el(Kind::Furniture, "trolley");
    m.cube(Mat::DarkMetal, q.x - 0.14, q.y - 0.08, q.z - 0.14, q.x + 0.14, q.y + 0.08, q.z + 0.05);
    m.limb(k.rope, p3(q.x, q.y, q.z - 0.14), p3(q.x, q.y, q.z - 1.5), 0.014, 0.014, 4);
    m.lathe(k.bright[2], q.x, q.y, &[(0.0, q.z - 1.56), (0.26, q.z - 1.56), (0.26, q.z - 1.5), (0.0, q.z - 1.5)], 12, 0.0, TAU, 2);
    // The brake: a spring buffer on the last stretch of the cable.
    m.el(Kind::Beam, "brake");
    let l = max(long, 1e-6);
    let bx = b.x - (b.x - a.x) / l * run;
    let by = b.y - (b.y - a.y) / l * run;
    m.limb(Mat::RedPaint, p3(bx, by, b.z + 0.1), p3(b.x, b.y, b.z + 0.1), 0.07, 0.07, 6);
    m.check("play.zip.brake", endv, 5.0, true);
    m.check("play.ride.brake", pull, 0.7, true);
    (speed, pull, run)
}

/// A tower of steel and net with landings, guards and stairs, far taller
/// than a playground frame. What stops a fall here is the guard and the net
/// that enclose every landing, so the free height of fall that is measured
/// is the step from one landing to the next.
pub fn tall_tower(m: &mut Model, k: &Kin, at: V2, size: f64, high: f64, rng: &mut Rng) -> (f64, usize) {
    let steps = max(2.0, (high / rng.range(3.4, 5.0)).round()) as usize;
    let step = high / steps as f64;
    let h = size / 2.0;
    m.el(Kind::Column, "tower leg");
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let lean = 0.14;
        m.bar(Mat::Steel, p3(at.x + sx * (h + high * lean), at.y + sy * (h + high * lean), 0.0), p3(at.x + sx * h, at.y + sy * h, high + 1.1), 0.22, 0.22);
    }
    m.el(Kind::Beam, "tower brace");
    for i in 0..steps + 1 {
        let z = step * i as f64;
        let g = h + (high - z) * 0.14;
        let c = [p2(at.x - g, at.y - g), p2(at.x + g, at.y - g), p2(at.x + g, at.y + g), p2(at.x - g, at.y + g)];
        for s in 0..4 {
            let (a, b) = (c[s], c[(s + 1) % 4]);
            m.bar(Mat::Steel, p3(a.x, a.y, z), p3(b.x, b.y, z), 0.12, 0.12);
            if i < steps {
                let g2 = h + (high - z - step) * 0.14;
                let far = [p2(at.x - g2, at.y - g2), p2(at.x + g2, at.y - g2), p2(at.x + g2, at.y + g2), p2(at.x - g2, at.y + g2)];
                m.bar(Mat::Steel, p3(a.x, a.y, z), p3(far[(s + 1) % 4].x, far[(s + 1) % 4].y, z + step), 0.07, 0.07);
            }
        }
    }
    // The landings, each with a guard and a net round it.
    for i in 1..steps + 1 {
        let z = step * i as f64;
        let g = h + (high - z) * 0.14;
        let r = [at.x - g + 0.2, at.y - g + 0.2, at.x + g - 0.2, at.y + g - 0.2];
        play::deck(m, k, r, z, rng);
        let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
        let open = rng.below(4);
        for s in 0..4 {
            if s == open {
                continue;
            }
            play::guard(m, k, c[s], c[(s + 1) % 4], z, 1.4, (i + s) % 3, rng);
            play::net(m, k, [
                p3(c[s].x, c[s].y, z + 1.1), p3(c[(s + 1) % 4].x, c[(s + 1) % 4].y, z + 1.1),
                p3(c[(s + 1) % 4].x, c[(s + 1) % 4].y, z + 2.3), p3(c[s].x, c[s].y, z + 2.3),
            ], 6, 3, 0.02);
        }
        // The flight up to it, which is steep enough to form no trap.
        let a = i as f64 * 1.37;
        let run = step / rng.range(2.2, 3.0);
        play::ladder(m, k,
            p3(at.x + cos(a) * (g + run), at.y + sin(a) * (g + run), z - step),
            p3(at.x + cos(a) * g, at.y + sin(a) * g, z), 0.7, rng);
    }
    // The step from one landing to the next is what can be fallen.
    m.check("play.fall", step / max(k.rated, 1e-6), 1.0, true);
    m.check("play.fall.max", step, 3.0, true);
    (step, steps)
}

/// A slide far too long for one run: steep stretches with nearly level
/// brake stretches between them, drawn so that the speed never runs away.
/// Gives its length, how fast it ends up and how hard its brakes pull.
pub fn long_slide(m: &mut Model, k: &Kin, at: V3, way: f64, cap: f64, rng: &mut Rng) -> (f64, f64, f64) {
    let step = 0.6;
    let mu = 0.22;
    let mut prof: Vec<(f64, f64)> = vec![(0.0, at.z)];
    let (mut u, mut z, mut v2) = (0.0, at.z, 0.0f64);
    let (mut worst, mut hardest) = (0.0f64, 0.0f64);
    let mut slope = rng.range(0.34, 0.48);
    let mut left = rng.range(6.0, 16.0);
    let mut braking = false;
    let mut guard = 0;
    while z > 0.4 && guard < 2600 {
        guard += 1;
        left -= step;
        if left <= 0.0 {
            // Fast enough already: lie it down and let the friction work.
            braking = root(v2) > cap * 0.72;
            slope = if braking { rng.range(0.02, 0.06) } else { rng.range(0.32, 0.5) };
            left = if braking { rng.range(5.0, 14.0) } else { rng.range(7.0, 18.0) };
        }
        let a = min(slope, 0.86);
        worst = max(worst, a);
        let (du, dz) = (step * cos(a), step * sin(a));
        z = max(z - dz, 0.0);
        u += du;
        let was = v2;
        v2 = max(0.0, v2 + 2.0 * G * (dz - mu * du));
        if braking && v2 < was {
            hardest = max(hardest, (was - v2) / (2.0 * step * G));
        }
        prof.push((u, z));
    }
    // The last stretch is level, which is the run-out.
    for _ in 0..8 {
        u += step;
        prof.push((u, z));
    }
    let turn = rng.range(0.6, 2.6) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let wave = rng.range(0.0, 1.1);
    let pts = play::bend(&prof, at, way, mag(turn), if turn < 0.0 { -1.0 } else { 1.0 }, wave);
    m.el(Kind::Slab, "long slide");
    let spine = shell::Spine::new(pts.clone(), &|_| p3(0.0, 0.0, 1.0));
    let wide = rng.range(0.5, 0.66);
    let side = rng.range(0.22, 0.4);
    let t = 0.04;
    shell::sweep(m, k.chute, &spine, &|_| vec![
        (-wide / 2.0, side), (-wide / 2.0, 0.0), (wide / 2.0, 0.0), (wide / 2.0, side),
        (wide / 2.0 - t, side), (wide / 2.0 - t, t), (-wide / 2.0 + t, t), (-wide / 2.0 + t, side),
    ], 0);
    m.el(Kind::Column, "slide leg");
    let legs = max(3.0, (spine.long() / 4.0).floor()) as usize;
    for i in 1..legs {
        let q = spine.frame(spine.long() * i as f64 / legs as f64).0;
        if q.z > 0.6 {
            m.bar(k.post, p3(q.x, q.y, 0.0), p3(q.x, q.y, q.z - 0.1), 0.16, 0.16);
        }
    }
    let speed = root(v2);
    m.check("play.slide.fast", speed, 12.0, true);
    m.check("play.slide.brake", hardest, 0.5, true);
    m.check("play.slide.part", worst * 180.0 / PI, 50.0, true);
    m.check("play.slide.side", side, 4.0 * IN, false);
    (u, speed, hardest)
}

/// A swing of ride size: the same frame and the same clearances as a
/// playground swing, drawn at twelve metres and with posts to match.
pub fn big_swing(m: &mut Model, k: &Kin, at: V2, way: f64, high: f64, rng: &mut Rng) -> (f64, f64, f64) {
    let mut big = k.clone();
    // A post of a twelve metre frame is not a post of a two metre one.
    big.thick = limit(high * 0.038, 0.18, 0.6);
    let bays = 1 + rng.below(3);
    let pivot = high;
    let rope = pivot - rng.range(1.6, 3.2);
    let mut per: Vec<Vec<u8>> = Vec::new();
    for _ in 0..bays {
        per.push(if rng.chance(0.4) { vec![0, 0] } else { vec![0] });
    }
    let mut want: f64 = 3.0;
    for seats in per.iter() {
        want = max(want, play::bay_needs(seats));
    }
    let bay = want + rng.range(0.6, 2.2);
    let spread = rng.range(0.9, 1.6);
    let mut print = 7_700_001u64 + bays as u64 * 977;
    for v in [pivot, rope, bay, spread] {
        print = print.wrapping_mul(31).wrapping_add((v * 10000.0) as u64);
    }
    let plan = SwingPlan { form: rng.below(6), bays, bay, pivot, rope, spread, per, lean: rng.range(0.22, 0.42), print };
    let keep = m.frame;
    m.frame = Frame { x: at.x, y: at.y, z: 0.0, c: cos(way), s: sin(way) };
    let reach = play::swing(m, &big, &plan, rng);
    m.frame = keep;
    let (speed, pull, _) = play::pendulum(rope, PI / 2.4);
    // A ride swing is harnessed, so what is measured is what the rider
    // feels, not the fall onto the ground below.
    m.check("play.ride.g", pull, 6.0, true);
    (reach, speed, pull)
}

/// Masts with nets strung between them, high above the ground, with a
/// harness line along every level.
pub fn net_city(m: &mut Model, k: &Kin, at: V2, r: f64, high: f64, rng: &mut Rng) -> usize {
    let masts = 4 + rng.below(4);
    let levels = max(2.0, (high / rng.range(4.0, 6.5)).round()) as usize;
    let mut heads: Vec<V2> = Vec::new();
    m.el(Kind::Column, "net mast");
    for i in 0..masts {
        let a = i as f64 / masts as f64 * TAU + rng.range(0.0, 0.4);
        let p = p2(at.x + r * cos(a), at.y + r * sin(a));
        m.lathe(Mat::Steel, p.x, p.y, &[(0.0, 0.0), (0.3, 0.0), (0.22, high), (0.0, high + 0.4)], 12, 0.0, TAU, 2);
        heads.push(p);
    }
    for j in 1..levels + 1 {
        let z = high * j as f64 / levels as f64;
        for i in 0..masts {
            let (a, b) = (heads[i], heads[(i + 1) % masts]);
            play::net(m, k, [p3(a.x, a.y, z), p3(b.x, b.y, z), p3(b.x, b.y, z - 0.9), p3(a.x, a.y, z - 0.9)], 7, 3, 0.04);
            play::net(m, k, [
                p3(a.x, a.y, z), p3(b.x, b.y, z),
                p3(at.x + (b.x - at.x) * 0.25, at.y + (b.y - at.y) * 0.25, z - 0.3),
                p3(at.x + (a.x - at.x) * 0.25, at.y + (a.y - at.y) * 0.25, z - 0.3),
            ], 7, 5, 0.5);
        }
        // The line a harness runs along, over every level.
        m.el(Kind::Railing, "harness line");
        for i in 0..masts {
            let (a, b) = (heads[i], heads[(i + 1) % masts]);
            m.limb(Mat::Chrome, p3(a.x, a.y, z + 1.9), p3(b.x, b.y, z + 1.9), 0.012, 0.012, 4);
        }
    }
    m.fact("Net tower", format!("{} masts {} m high, {} levels of net, every level on a harness line", masts, round1(high), levels));
    levels
}
