//! Forty-eight ways in which a floor can rise and fall inside one room, and
//! how two of them become one.
//!
//! A section is a rule and not a drawing: it says how high a place stands from
//! where the place lies, and it takes four dice of its own. Any two sections
//! can share a room: side by side, one inside the other, turned over each
//! other, or the higher or lower of both. The builder afterwards puts stairs
//! between the levels and walks them, so whatever comes out can be used.

use crate::math::{angle, cos, max, min, root, sin, Rng};

const TAU: f64 = 6.283185307179586;
/// Name, and the clear height in metres from which it makes sense.
pub const SECTIONS: [(&str, f64); 48] = [
    ("terraces", 3.0), ("amphitheatre", 3.5), ("ziggurat", 4.0), ("stepped well", 5.0), ("spiral street", 5.0), ("double helix", 6.0),
    ("split level", 3.0), ("rooms of every height", 3.5), ("bridge", 5.2), ("crossed bridges", 5.2), ("gallery all round", 5.2), ("balcony", 5.2),
    ("horseshoe gallery", 5.2), ("corner gallery", 5.2), ("pinwheel", 4.0), ("saddle", 4.0), ("valley", 4.0), ("ridge", 4.0),
    ("chequerboard", 3.0), ("dunes", 3.5), ("stage", 3.0), ("runway", 3.0), ("islands", 3.0), ("four towers", 5.0),
    ("canyon", 5.0), ("switchback", 4.5), ("cascade", 4.0), ("sunken lounge", 3.0), ("cloister", 5.2), ("nave", 3.5),
    ("transept", 3.5), ("apse", 3.5), ("bastions", 4.0), ("keep", 5.0), ("crescent", 4.0), ("fan", 4.0),
    ("quarry", 4.0), ("jetties", 3.0), ("streets and blocks", 5.0), ("causeways", 3.0), ("hanging rooms", 6.0), ("hilltop town", 6.0),
    ("colonnade above the clouds", 6.0), ("canyon city", 8.0), ("fallen slab", 3.5), ("honeycomb", 3.0), ("shelves", 6.0), ("nothing but floor", 0.0),
];

/// One throw of a section: which one, how it is turned and shifted, and its dice.
#[derive(Clone, Copy, Debug)]
pub struct Section { pub of: usize, turn: f64, at: [f64; 2], flip: bool, q: [f64; 4] }
/// How two of them share the room.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Meet { Alone, Beside, Inside, Higher, Lower, Between }

pub struct Mix { pub a: Section, pub b: Section, pub meet: Meet, line: f64, off: f64 }

fn part(x: f64) -> f64 { x - x.floor() }
fn chaos(x: f64, y: f64, s: f64) -> f64 { part(sin(x * 127.1 + y * 311.7 + s * 74.7) * 43758.5453) }

impl Section {
    fn throw(height: f64, rng: &mut Rng) -> Section {
        let of = loop { let i = rng.below(SECTIONS.len()); if SECTIONS[i].1 <= height { break i } };
        // Mostly square to the walls, sometimes on the diagonal, now and then neither.
        let quarter = rng.below(4) as f64 * TAU / 4.0;
        let turn = quarter + if rng.chance(0.2) { TAU / 8.0 } else if rng.chance(0.2) { rng.range(-0.5, 0.5) } else { 0.0 };
        let shift = if rng.chance(0.4) { 0.4 } else { 0.0 };
        Section { of, turn, at: [rng.range(-1.0, 1.0) * shift, rng.range(-1.0, 1.0) * shift], flip: rng.chance(0.5), q: [rng.range(0.0, 1.0), rng.range(0.0, 1.0), rng.range(0.0, 1.0), rng.range(0.0, 1.0)] }
    }
    /// The level at a place, from 0 to 4. `u` and `v` run from -1 to 1 across the
    /// room, `s` is half of its size in metres.
    fn level(&self, u: f64, v: f64, s: [f64; 2]) -> f64 {
        let (c, n) = (cos(self.turn), sin(self.turn));
        let (x, y) = (u - self.at[0], v - self.at[1]);
        let (u, v) = (x * c + y * n, (y * c - x * n) * if self.flip { -1.0 } else { 1.0 });
        let q = &self.q;
        let (r, a) = (root(u * u + v * v), part(angle(v, u) / TAU + 1.0));
        let (au, av) = (u.abs(), v.abs());
        let edge = max(au, av);
        let top = 1.0 + (q[0] * 3.99).floor();
        let on = |yes: bool, h: f64| if yes { h } else { 0.0 };
        let (mu, mv) = (u * s[0], v * s[1]);
        match self.of {
            0 => ((u + 1.0) * (0.8 + top * 0.6)).floor(),
            1 => (r * (1.5 + top) - 0.6 - q[1] * 0.5).floor(),
            2 => ((1.05 - edge) * (1.0 + top)).floor(),
            3 => 4.0 - ((1.1 - edge) * (3.0 + q[1] * 2.0)).floor(),
            4 => on(r > 0.22 + q[1] * 0.2, (a * (3.0 + q[2] * 1.9)).floor()),
            5 => on(r > 0.25, (part(a * 2.0) * (3.0 + q[2] * 1.9)).floor()),
            6 => on(u > q[1] * 0.6 - 0.3, 1.0) + on(v > q[2] * 0.8 - 0.2 && q[3] > 0.4, 1.0),
            7 => { // every room has the height that it needs, and rooms are the size they need
                let mut best = (99.0, 0.0);
                for i in 0..7 { let k = i as f64; let (px, py) = (chaos(k, 1.0, q[0]) * 2.0 - 1.0, chaos(k, 2.0, q[1]) * 2.0 - 1.0); let d = max((u - px).abs(), (v - py).abs() * (0.7 + q[2] * 0.8)); if d < best.0 { best = (d, (chaos(k, 3.0, q[3]) * 3.99).floor()) } }
                best.1
            }
            8 => on((v - q[1] * 0.6 + 0.3).abs() < 0.2, 3.0),
            9 => on((v - q[1] * 0.6 + 0.3).abs() < 0.18 || (u - q[2] * 0.8 + 0.4).abs() < 0.18, 3.0),
            10 => on(edge > 0.62, 3.0),
            11 => on(v > 0.35 + q[1] * 0.3, 3.0),
            12 => on(v > 0.55 || au > 0.65, 3.0) * on(v > -0.75 || q[1] > 0.5, 1.0),
            13 => on(v > 0.5 || u > 0.55, 3.0),
            14 => on(edge > 0.18, (a * 4.0).floor()),
            15 => (1.5 + (au - av) * 2.6).round(),
            16 => (au * (1.0 + top) - q[1] * 0.4).floor(),
            17 => ((1.0 - au) * (1.0 + top) - q[1] * 0.3).floor(),
            18 => on(((mu / (3.0 + q[1] * 5.0)).floor() + (mv / (3.0 + q[2] * 5.0)).floor()).rem_euclid(2.0) < 0.5, 1.0 + (q[3] * 1.99).floor()),
            19 => (1.6 + 1.6 * sin(mu * (0.18 + q[1] * 0.3) + q[2] * TAU) * cos(mv * (0.12 + q[3] * 0.25))).round(),
            20 => on(u > 0.35 + q[1] * 0.3, 1.0 + (q[2] * 1.99).floor()) + on(u > 0.8 && q[3] > 0.6, 1.0),
            21 => on(av < 0.25 && u > -0.6, 1.0) + on(u > 0.65, 1.0),
            22 => on(chaos((mu / 5.0).floor(), (mv / 5.0).floor(), q[1]) > 0.62, 1.0 + (chaos((mu / 5.0).floor(), (mv / 5.0).floor(), q[2]) * 2.5).floor()),
            23 => on((au - 0.5).abs() < 0.24 && (av - 0.5).abs() < 0.24, 2.0 + (chaos(u.signum(), v.signum(), q[1]) * 2.5).floor()),
            24 => on((u + sin(v * (2.0 + q[1] * 3.0)) * 0.3).abs() > 0.24 + q[2] * 0.12, 3.0),
            25 => { let lane = ((u + 1.0) * 2.0).floor(); let up = if lane.rem_euclid(2.0) < 0.5 { v } else { -v }; ((lane + (up + 1.0) * 0.5) * 0.8).floor() }
            26 => ((u + 1.0) * 2.0 + chaos((mv / 5.0).floor(), 1.0, q[1]) * 1.4 - 0.4).floor(),
            27 => on(edge > 0.45 + q[1] * 0.2, 1.0),
            28 => on(edge > 0.35 && edge < 0.72, 3.0),
            29 => on(av > 0.38, 1.0) + on(av > 0.78 && q[1] > 0.5, 1.0),
            30 => on(av > 0.35 && au > 0.35, 1.0 + (q[1] * 1.99).floor()),
            31 => on(u > 0.1 && root((u - 0.1) * (u - 0.1) + v * v) < 0.95 && r > 0.45, 1.0) + on(u > 0.55 && av < 0.4, 1.0),
            32 => on(au > 0.55 && av > 0.55, 2.0 + (q[1] * 1.99).floor()),
            33 => on(edge < 0.42, 3.0) + on(edge < 0.2, 1.0),
            34 => on(r > 0.45 && r < 0.95 && a < 0.35 + q[1] * 0.3, 1.0 + (a * 6.0).floor()),
            35 => { let (x, y) = (u + 1.1, v + 1.1); (part(angle(y, x) / TAU + 1.0) * 4.0 * (3.0 + q[1] * 1.9)).floor() * on(root(x * x + y * y) > 0.5, 1.0) }
            36 => (1.4 + (u + v) * 0.9 + chaos((mu / 4.0).floor(), (mv / 4.0).floor(), q[1]) * 1.8).floor(),
            37 => on(part((mv / (6.0 + q[1] * 6.0)) + q[2]) < 0.45 && u > -0.5, 1.0) + on(u > 0.75, 1.0),
            38 => { let g = 9.0 + q[1] * 5.0; let (i, j) = ((mu / g + q[2]).floor(), (mv / g + q[3]).floor()); on(part(mu / g + q[2]) > 0.34 && part(mv / g + q[3]) > 0.34, 1.0 + (chaos(i, j, q[0]) * 3.5).floor()) }
            39 => on(part(mu / (8.0 + q[1] * 6.0)) < 0.4 || part(mv / (8.0 + q[2] * 6.0)) < 0.4, 1.0),
            40 => { let g = 6.0 + q[1] * 4.0; let (i, j) = ((mu / g + q[2]).floor(), (mv / g + q[3]).floor()); on(chaos(i, j, q[0]) > 0.55, 3.0 + (chaos(j, i, q[1]) * 1.99).floor()) }
            41 => ((1.0 - r) * 4.4 + chaos((mu / 5.0).floor(), (mv / 5.0).floor(), q[1]) * 1.2 - 0.2).floor(),
            42 => on(v > 0.0, 2.0) + on(v > 0.6, 1.0),
            43 => on(au > 0.3, 2.0 + (chaos((mv / 5.0).floor(), u.signum(), q[1]) * 2.6).floor()),
            44 => on((v + u * 0.5).abs() < 0.3, ((u + 1.0) * 1.8).floor()),
            45 => { let row = (mv / 4.0).floor(); let col = (mu / 4.6 + part(row * 0.5)).floor(); (chaos(col, row, q[1]) * 2.6).floor() }
            46 => on(u > 0.2, 3.0) + on(u > 0.65, 1.0) + on(u <= 0.2 && u > -0.2 && q[1] > 0.4, 1.0),
            _ => 0.0,
        }
    }
}

impl Mix {
    /// One that has a given section in it, if the room is high enough for it.
    pub fn with(of: usize, height: f64, rng: &mut Rng) -> Mix {
        let mut m = Mix::throw(height, rng);
        if SECTIONS[of].1 <= height { m.a.of = of; if matches!(m.meet, Meet::Lower | Meet::Between) { m.meet = Meet::Higher } }
        m
    }
    pub fn throw(height: f64, rng: &mut Rng) -> Mix {
        let (a, b) = (Section::throw(height, rng), Section::throw(height, rng));
        let meet = [Meet::Alone, Meet::Beside, Meet::Beside, Meet::Inside, Meet::Higher, Meet::Lower, Meet::Between][rng.below(7)];
        Mix { a, b, meet, line: rng.range(0.0, TAU), off: rng.range(-0.3, 0.3) }
    }
    /// The level at a place: `u` and `v` from -1 to 1, `s` half of the room in metres.
    pub fn level(&self, u: f64, v: f64, s: [f64; 2]) -> f64 {
        let (a, b) = (self.a.level(u, v, s), self.b.level(u, v, s));
        let side = u * cos(self.line) + v * sin(self.line) - self.off;
        let h = match self.meet {
            Meet::Alone => a,
            Meet::Beside => if side < 0.0 { a } else { b },
            Meet::Inside => if max(u.abs(), v.abs()) < 0.55 + self.off * 0.4 { b } else { a },
            Meet::Higher => max(a, b),
            Meet::Lower => min(a, b),
            // One turns into the other on the way through the room.
            Meet::Between => { let k = max(0.0, min(1.0, side * 0.7 + 0.5)); (a * (1.0 - k) + b * k).round() }
        };
        max(0.0, min(4.0, h))
    }
    pub fn say(&self) -> String {
        let (a, b) = (SECTIONS[self.a.of].0, SECTIONS[self.b.of].0);
        match self.meet { Meet::Alone => a.into(), Meet::Beside => format!("{a} beside {b}"), Meet::Inside => format!("{b} inside {a}"), Meet::Higher => format!("{a} over {b}"), Meet::Lower => format!("{a} cut by {b}"), Meet::Between => format!("{a} turning into {b}") }
    }
}
