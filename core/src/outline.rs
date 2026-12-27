//! The plan of a room when it is not a box. Each of the four walls follows a line of its own: at every place along it the
//! wall stands so far in. Skewed rooms, L and T and cross, niches, waists, saw teeth, rooms with as many sides as you
//! like, flowers and halls that wind are all four such lines, two of them can be laid over each other, and every number in
//! them is drawn. Doors win: a wall that comes in leaves a way of the door's own width through to the middle, so from the
//! inside a door lies in a deep recess, and the middle of every room hangs together.
use crate::insides::Stuff;
use crate::math::{angle, cos, limit, root, sin, Rng, TAU};
use crate::venue::{Part, Shape};

/// Near wall (z 0), far wall, left wall (x 0), right wall. Each one: how far along, and how far in.
pub type Lines = [Vec<[f64; 2]>; 4];

/// Half of the way that always stays open through the middle.
const HALF_WAY: f64 = 1.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rule { Skew, Bite, Niches, Waist, Teeth, Bend, Swell, Sides, Flower }
pub const RULES: [Rule; 9] = [Rule::Skew, Rule::Bite, Rule::Niches, Rule::Waist, Rule::Teeth, Rule::Bend, Rule::Swell, Rule::Sides, Rule::Flower];

/// How far in a wall is at `t`.
pub fn inset(line: &[[f64; 2]], t: f64) -> f64 {
    if line.is_empty() { return 0.0 }
    let i = line.partition_point(|p| p[0] <= t).clamp(1, line.len() - 1);
    let (a, b) = (line[i - 1], line[i]);
    a[1] + (b[1] - a[1]) * limit((t - a[0]) / (b[0] - a[0]).max(1e-9), 0.0, 1.0)
}

/// A wall that comes in less than this has not moved.
const THIN: f64 = 0.03;

/// Is this place behind one of the walls?
pub fn outside(l: &Lines, w: f64, d: f64, x: f64, z: f64) -> bool {
    let behind = |line: &[[f64; 2]], t: f64, e: f64| { let q = inset(line, t); q >= THIN && e < q };
    behind(&l[0], x, z) || behind(&l[1], x, d - z) || behind(&l[2], z, x) || behind(&l[3], z, w - x)
}

type Line = Box<dyn Fn(f64) -> f64>;

/// One rule's four walls, and the places along them where something happens.
fn draw(rule: Rule, w: f64, d: f64, rng: &mut Rng) -> ([Line; 4], [Vec<f64>; 4]) {
    let run = [w, w, d, d];
    // How far a wall may come in at most.
    let most = [d, d, w, w].map(|q| (q * 0.5 - HALF_WAY).max(0.0));
    let even = |s: usize| { let n = ((run[s] / 1.6) as usize).clamp(6, 18); (0..=n).map(|i| run[s] * i as f64 / n as f64).collect::<Vec<_>>() };
    let none = || -> [Line; 4] { [Box::new(|_| 0.0), Box::new(|_| 0.0), Box::new(|_| 0.0), Box::new(|_| 0.0)] };
    let mut at: [Vec<f64>; 4] = Default::default();
    let mut f = none();
    let long = w >= d;
    let pair = if long { [0, 1] } else { [2, 3] };
    match rule {
        Rule::Skew => for s in 0..4 {
            if rng.chance(0.3) { continue }
            let (a, b, l) = (rng.unit() * most[s] * 0.75, rng.unit() * most[s] * 0.75, run[s]);
            // Straight, or with one knee.
            let (k, e) = (rng.range(0.25, 0.75) * l, if rng.chance(0.4) { rng.unit() * most[s] * 0.6 } else { -1.0 });
            at[s] = vec![k];
            f[s] = Box::new(move |t| if e < 0.0 { a + (b - a) * t / l } else if t < k { a + (e - a) * t / k } else { e + (b - e) * (t - k) / (l - k) });
        },
        // Corners taken away: one is an L, two a T or a Z, three a stair, four a cross.
        Rule::Bite => {
            let n = 1 + rng.below(4);
            let first = rng.below(4);
            let mut bite = [[0.0; 2]; 4];
            for i in 0..n { bite[(first + i * if n == 2 { 1 + rng.below(3) } else { 1 }) % 4] = [rng.range(0.35, 1.0) * most[2], rng.range(0.35, 1.0) * most[0]] }
            for s in 0..2 {
                let (p, q) = (bite[s * 2], bite[s * 2 + 1]);
                at[s] = vec![p[0] - 0.01, p[0], w - q[0], w - q[0] + 0.01];
                f[s] = Box::new(move |x| if x < p[0] { p[1] } else if x > w - q[0] { q[1] } else { 0.0 });
            }
        }
        // Niches with ribs between them: square, slanted or round.
        Rule::Niches => {
            let (kind, wide, deep, rib) = (rng.below(3), rng.range(3.0, 7.0), rng.range(0.7, 2.4), rng.range(0.15, 0.5));
            let both = rng.chance(0.75);
            for s in if rng.chance(0.4) { vec![0, 1, 2, 3] } else { pair.to_vec() } {
                if !both && s % 2 == 1 { continue }
                let l = run[s];
                let n = ((l / wide + 0.5) as usize).max(1) as f64;
                let e = deep.min(most[s] * 0.7);
                let g = move |t: f64| {
                    let q = t / l * n;
                    let u = q - q.floor();
                    if u < rib * 0.5 || u > 1.0 - rib * 0.5 { return e }
                    let v = (u - 0.5) / (0.5 - rib * 0.5);
                    match kind { 0 => 0.0, 1 => e * limit((v.abs() - 0.5) * 2.0, 0.0, 1.0), _ => e * (1.0 - root((1.0 - v * v).max(0.0))) }
                };
                for i in 0..n as usize { let c = |u: f64| (i as f64 + u) / n * l; let (a, b) = (rib * 0.5, 1.0 - rib * 0.5); at[s].extend([c(a), c(a) + 0.01, c(b) - 0.01, c(b)]); if kind == 1 { at[s].extend([c(0.5 - (0.5 - a) * 0.5), c(0.5 + (0.5 - a) * 0.5)]) } if kind == 2 { for k in 1..6 { at[s].push(c(a + (b - a) * k as f64 / 6.0)) } } }
                f[s] = Box::new(g);
            }
        }
        // Narrow in the middle, or wide in the middle; round or with an edge.
        Rule::Waist => {
            let (out, sharp, share, c) = (rng.chance(0.4), rng.chance(0.4), rng.range(0.4, 0.95), rng.range(0.3, 0.7));
            for s in if rng.chance(0.3) { [0, 1, 2, 3].to_vec() } else { pair.to_vec() } {
                let (l, e) = (run[s], most[s] * share * if s / 2 == pair[0] / 2 { 1.0 } else { 0.5 });
                at[s] = if sharp { vec![c * l] } else { even(s) };
                f[s] = Box::new(move |t| { let u = t / l; let v = if u < c { u / c } else { (1.0 - u) / (1.0 - c) }; let q = if sharp { v } else { 0.5 - 0.5 * cos(v * TAU * 0.5) }; e * if out { 1.0 - q } else { q } });
            }
        }
        // A fold after a fold, straight up on one side or even on both.
        Rule::Teeth => {
            let (wide, deep, lean) = (rng.range(3.0, 7.5), rng.range(0.8, 3.0), [0.02, 0.5, 0.5, 0.98][rng.below(4)]);
            for s in pair {
                let l = run[s];
                let n = ((l / wide + 0.5) as usize).max(1);
                let e = deep.min(most[s] * 0.8);
                for i in 0..n { at[s].extend([i as f64 / n as f64 * l, (i as f64 + lean) / n as f64 * l]) }
                f[s] = Box::new(move |t| { let q = t / l * n as f64; let u = q - q.floor(); e * if u < lean { u / lean } else { (1.0 - u) / (1.0 - lean) } });
            }
        }
        // The room itself winds from one end to the other.
        Rule::Bend => {
            let (l, across) = (run[pair[0]], d.min(w));
            let half = rng.range(0.24, 0.36) * across;
            let half = half.max(HALF_WAY).min(across * 0.5);
            // Never further off the middle than this, or a door's way would miss it.
            let far = (half - 0.5).min(across * 0.5 - half).max(0.0);
            let n = ((l / rng.range(5.0, 10.0) + 0.5) as usize).max(2);
            let sign = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let knee: Vec<f64> = (0..=n).map(|i| { let q = if i % 2 == 0 { sign } else { -sign }; q * rng.range(0.55, 1.0) * far }).collect();
            let round = rng.chance(0.5);
            for (i, s) in pair.into_iter().enumerate() {
                let k = knee.clone();
                at[s] = if round { even(s) } else { (0..=n).map(|i| l * i as f64 / n as f64).collect() };
                let side = if i == 0 { 1.0 } else { -1.0 };
                f[s] = Box::new(move |t| { let q = limit(t / l, 0.0, 1.0) * n as f64; let j = (q as usize).min(n - 1); let u = q - j as f64; let u = if round { u * u * (3.0 - 2.0 * u) } else { u }; (across * 0.5 + side * (k[j] + (k[j + 1] - k[j]) * u) - half).max(0.0) });
            }
        }
        // Walls that roll: two waves of different length.
        Rule::Swell => for s in 0..4 {
            let (a, b, p, q) = (rng.range(5.0, 12.0), rng.range(9.0, 24.0), rng.unit(), rng.unit());
            let e = (most[s] * 0.7).min(rng.range(1.0, 3.6));
            at[s] = even(s);
            f[s] = Box::new(move |t| e * (0.5 + 0.3 * sin((t / a + p) * TAU) + 0.2 * sin((t / b + q) * TAU)));
        },
        // Any number of sides at any angle, or a rim that swings in and out.
        Rule::Sides | Rule::Flower => {
            let n = if rule == Rule::Sides { 3 + rng.below(7) } else { 2 + rng.below(6) } as f64;
            let (turn, dent) = (rng.unit() * TAU, rng.range(0.15, 0.5));
            let (rx, rz) = (w * 0.5, d * 0.5);
            let (sides, squash) = (rule == Rule::Sides, rng.range(1.0, 1.16));
            // How far the rim is from the middle in a direction, where 1 is the round that fits the box.
            let rim = move |a: f64| if sides { let q = ((a + turn) / TAU * n).rem_euclid(1.0) - 0.5; squash * cos(TAU * 0.5 / n) / cos(q * TAU / n) } else { squash * (1.0 - dent * (0.5 + 0.5 * cos(a * n + turn))) };
            let inside = move |x: f64, z: f64| { let (u, v) = (x / rx - 1.0, z / rz - 1.0); let r = root(u * u + v * v); r < 1e-6 || r <= rim(angle(v, u)) };
            for s in 0..4 {
                at[s] = even(s);
                if sides { at[s].extend((0..n as usize).map(|i| { let a = i as f64 * TAU / n - turn; let q = if s < 2 { cos(a) } else { sin(a) }; run[s] * 0.5 * (1.0 + q * squash) })) }
                let deep = if s < 2 { rz } else { rx };
                f[s] = Box::new(move |t| {
                    let hit = |e: f64| match s { 0 => inside(t, e), 1 => inside(t, d - e), 2 => inside(e, t), _ => inside(w - e, t) };
                    if hit(0.0) { return 0.0 }
                    let Some(i) = (1..=24).find(|i| hit(deep * *i as f64 / 24.0)) else { return deep };
                    let (mut lo, mut hi) = (deep * (i - 1) as f64 / 24.0, deep * i as f64 / 24.0);
                    for _ in 0..12 { let m = (lo + hi) * 0.5; if hit(m) { hi = m } else { lo = m } }
                    hi
                });
            }
        }
    }
    (f, at)
}

/// The four walls of a room. `keep` is floor that stays free: x0, x1, z0, z1.
pub fn lines(w: f64, d: f64, keep: &[[f64; 4]], rng: &mut Rng) -> (Lines, Vec<Rule>) {
    let slim = w.min(d) < 6.0;
    let mut rules = vec![if slim { [Rule::Bend, Rule::Niches, Rule::Teeth, Rule::Swell, Rule::Skew][rng.below(5)] } else { RULES[rng.below(9)] }];
    // Two rules at once, but a hall that winds and a rim of its own are enough by themselves.
    if !slim && rng.chance(0.4) && !matches!(rules[0], Rule::Bend) { let r = [Rule::Skew, Rule::Bite, Rule::Niches, Rule::Teeth, Rule::Swell][rng.below(5)]; if r != rules[0] { rules.push(r) } }
    let drawn: Vec<_> = rules.iter().map(|r| draw(*r, w, d, rng)).collect();
    // The way from every door to the middle.
    let mut free: Vec<[f64; 4]> = vec![];
    for k in keep {
        let b = [k[0] - 0.1, k[1] + 0.1, k[2] - 0.1, k[3] + 0.1];
        free.push(b);
        let (nx, nz) = ((b[0] < 0.4) as u8 + (b[1] > w - 0.4) as u8, (b[2] < 0.4) as u8 + (b[3] > d - 0.4) as u8);
        if nz > 0 || nx == 0 { free.push([b[0], b[1], b[2].min(d * 0.5 - 1.2), b[3].max(d * 0.5 + 1.2)]) }
        if nx > 0 { free.push([b[0].min(w * 0.5 - 1.2), b[1].max(w * 0.5 + 1.2), b[2], b[3]]) }
    }
    let bend = rules[0] == Rule::Bend;
    let mut out: Lines = Default::default();
    for s in 0..4 {
        let (run, across) = if s < 2 { (w, d) } else { (d, w) };
        let most = if bend && (s < 2) == (w >= d) { across } else { (across * 0.5 - HALF_WAY).max(0.0) };
        // The free floor as this wall sees it: from, to, how far away.
        let see: Vec<[f64; 3]> = free.iter().map(|q| match s { 0 => [q[0], q[1], q[2]], 1 => [q[0], q[1], d - q[3]], 2 => [q[2], q[3], q[0]], _ => [q[2], q[3], w - q[1]] }).collect();
        let deep = |t: f64| see.iter().filter(|q| t >= q[0] - 1e-9 && t <= q[1] + 1e-9).fold(drawn.iter().map(|q| q.0[s](t)).fold(0.0, f64::max).min(most), |a, q| a.min(q[2])).max(0.0);
        let mut at = vec![0.0, run];
        for q in &drawn { at.extend(&q.1[s]) }
        for q in &see { at.extend([q[0] - 0.01, q[0], q[1], q[1] + 0.01]) }
        at.retain(|t| *t >= 0.0 && *t <= run);
        at.sort_by(f64::total_cmp);
        at.dedup_by(|a, b| *a - *b < 1e-6);
        let mut l: Vec<[f64; 2]> = at.into_iter().map(|t| [t, deep(t)]).collect();
        // Straight on through a point: the point is not needed.
        let mut i = 1;
        while i + 1 < l.len() { let (a, b, c) = (l[i - 1], l[i], l[i + 1]); let y = a[1] + (c[1] - a[1]) * (b[0] - a[0]) / (c[0] - a[0]); if (y - b[1]).abs() < 1e-5 { l.remove(i); } else { i += 1 } }
        if l.iter().any(|p| p[1] > 0.05) { out[s] = l }
    }
    (out, rules)
}

/// What fills the box behind the walls, up to `h`.
pub fn parts(l: &Lines, w: f64, d: f64, h: f64, stuff: Stuff) -> Vec<Part> {
    let mut out = vec![];
    for s in 0..4 { for q in l[s].windows(2) {
        let ((a, u), (b, v)) = ((q[0][0], q[0][1]), (q[1][0], q[1][1]));
        let deep = u.max(v);
        if deep < THIN || b - a < 0.015 { continue }
        let y = |e: f64| if s % 2 == 1 { (if s == 1 { d } else { w }) - e } else { e };
        let e = (y(0.0).min(y(deep)), y(0.0).max(y(deep)));
        let box_ = if s < 2 { [a, b, 0.0, h, e.0, e.1] } else { [e.0, e.1, 0.0, h, a, b] };
        if (u - v).abs() < 0.01 { out.push(Part { shape: Shape::Block, b: box_, p: [0.0; 5], stuff, solid: true, loose: 0 }); continue }
        // Solid behind the line from one end to the other.
        let m = (v - u) / (b - a);
        let k = root(1.0 + m * m);
        let (nt, ne) = (m / k, if s % 2 == 1 { 1.0 } else { -1.0 } / k);
        let c = nt * a + ne * y(u);
        out.push(Part { shape: Shape::Slant, b: box_, p: if s < 2 { [nt, 0.0, ne, c, 0.0] } else { [ne, 0.0, nt, c, 0.0] }, stuff, solid: true, loose: 0 });
    } }
    out
}
