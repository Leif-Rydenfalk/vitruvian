//! A dream city on the heights. It is one mountain of terraces: every tier is
//! smaller than the one below and pushed to a chosen side, a wall of arches
//! holds it up, gardens lie on it, water falls from it to the next, and the
//! skyline climbs to one crown.
//!
//! The rules are of three sorts. A law must hold on the finished city and is
//! measured there: a tier lies inside the one below, the way from the bridge
//! to the crown is whole, stairs and ramps can be walked, nothing rises above
//! the crown. A need is met by the way it is drawn: a wall stands where a tier
//! ends in the open, and wild rock where it does not. A wish picks between
//! what is left. Nothing here says what a city looks like.

use crate::gothic::{self, spire};
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::shell::bush;

const LANDS: &[Move] = &[
    ("cone-hill", "A steep hill", 0), ("long-ridge", "A long ridge", 1), ("cliff-face", "The face of a cliff", 1),
    ("sea-pillar", "A pillar of rock", 2), ("rock-gorge", "A cleft between two mountains", 1), ("ring-isle", "An island in a ring of islands", 1),
];
const PLANS: &[Move] = &[
    ("round-tiers", "Rings", 0), ("crescent-tiers", "Crescents against one back", 1), ("petal-tiers", "Petals", 1),
    ("shard-tiers", "Broken shards", 1), ("bastion-tiers", "Squares with bastions", 0), ("drift-tiers", "Ovals that turn on each other", 1),
];
const WAYS: &[Move] = &[
    ("axis-stair", "One great stair on the axis", 1), ("wall-stairs", "Stairs along the walls, to and fro", 0), ("winding-way", "A way that winds round the hill", 0),
    ("horseshoe-stairs", "Pairs of stairs that meet", 1), ("flying-stairs", "Stairs on arches, from side to side", 1),
];
const CROWNS: &[Move] = &[
    ("great-dome-crown", "A great dome among lesser domes", 1), ("spire-crown", "A wood of spires", 2), ("stepped-crown", "A keep in three steps", 0),
    ("round-temple-crown", "A round temple", 0), ("gate-crown", "A gate to the sky", 2), ("twin-crown", "Two towers and a bridge", 1), ("beacon-crown", "One tall light", 1),
];
const KITS: &[Move] = &[
    ("white-pointed", "White stone, pointed arches", 0), ("white-domed", "White stone, round domes", 0), ("marble-order", "Marble and gold, with columns", 0),
    ("rock-cut", "Cut from the rock it stands on", 1), ("dark-ice", "Black stone on ice", 1), ("honey-stone-city", "Honey stone and copper green", 0),
];
const WATERS: &[Move] = &[
    ("one-cascade", "One cascade from tier to tier", 0), ("twin-cascades", "Two cascades", 1), ("veil-falls", "Broad veils of water", 1),
    ("stair-pools", "A chain of round pools", 0), ("wall-spouts", "Many thin spouts from the walls", 1), ("dry-tiers", "No falling water", 0),
];
const EDGES: &[Move] = &[
    ("arch-edge", "Balustrades over tall arches", 0), ("giant-order-edge", "Giant colonnades along the drop", 1), ("round-balconies", "Round balconies over the drop", 1),
    ("battle-edge", "Battlements and buttresses", 0), ("hanging-edge", "Gardens that hang over the edge", 0),
];
const TOWERS: &[Move] = &[
    ("corner-watch", "One tower at each turn of the wall", 0), ("tower-pairs", "Towers in pairs", 0), ("tower-wood", "A wood of slim towers", 1),
    ("rising-towers", "Towers that grow towards the crown", 0), ("few-giants", "A few giants", 1),
];
const QUARTERS: &[Move] = &[
    ("pavilion-quarter", "Domed pavilions", 0), ("palace-quarter", "Palaces", 0), ("garden-quarter", "Gardens with kiosks", 0),
    ("temple-quarter", "Temples", 0), ("mixed-quarter", "Of every sort", 0),
];
const GATES: &[Move] = &[
    ("gate-towers", "Two towers and an arch", 0), ("colossal-door", "A colossal door between guards", 1), ("triumph-arch", "A triple arch", 0),
    ("ring-gate", "A round gate", 1), ("spired-gate", "A gate under spires", 1),
];
const BELOWS: &[Move] = &[
    ("lake-below", "A lake", 0), ("sea-below", "The sea", 0), ("clouds-below", "Clouds", 2), ("wood-below", "A wood", 0), ("ice-below", "Ice and black water", 1),
];
const SKIES: &[Move] = &[
    ("clear-noon", "A clear day", 0), ("gold-hour", "Low golden sun", 0), ("late-glow", "Dusk", 1), ("star-night", "Moonlight", 1), ("morning-fog", "Mist", 1),
];

pub const GRAMMAR: Grammar = Grammar {
    id: "dream-city",
    name: "Dream cities",
    families: &[
        ("Land", LANDS), ("Tiers", PLANS), ("Way up", WAYS), ("Crown", CROWNS), ("Made of", KITS), ("Water", WATERS), ("Edges", EDGES),
        ("Towers", TOWERS), ("On the tiers", QUARTERS), ("Gate", GATES), ("Below", BELOWS), ("Sky", SKIES),
    ],
};
const LAND: usize = 0;
const PLAN: usize = 1;
const WAY: usize = 2;
const CROWN: usize = 3;
const KIT: usize = 4;
const WATER: usize = 5;
const EDGE: usize = 6;
const TOWER: usize = 7;
const QUARTER: usize = 8;
const GATE: usize = 9;
const BELOW: usize = 10;
const SKY: usize = 11;

/// What suits what, where nobody has chosen.
fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    s += match (p[KIT], p[BELOW]) {
        (4, 4) => 4.0,
        (4, _) => -3.0,
        (_, 4) => -5.0,
        _ => 0.0,
    };
    s += match (p[KIT], p[SKY]) {
        (4, 3) => 3.0,
        (4, 0) | (4, 1) => -2.0,
        (0, 0) | (1, 0) | (2, 1) | (3, 1) | (5, 1) | (2, 0) => 1.2,
        (0, 4) | (1, 4) => -1.0,
        _ => 0.0,
    };
    s += match (p[LAND], p[BELOW]) {
        (3, 3) | (5, 3) | (5, 2) => -5.0,
        (3, 2) | (3, 1) | (5, 1) => 1.5,
        _ => 0.0,
    };
    s += match (p[KIT], p[CROWN]) {
        (0, 1) | (0, 2) | (1, 0) | (2, 3) | (2, 0) | (3, 4) | (4, 5) | (5, 0) => 1.4,
        (1, 1) | (0, 3) | (3, 0) => -1.0,
        _ => 0.0,
    };
    s += match (p[KIT], p[EDGE]) {
        (0, 3) | (2, 1) | (2, 2) | (1, 0) | (5, 4) => 1.0,
        (0, 1) | (3, 2) => -1.2,
        _ => 0.0,
    };
    if p[KIT] == 3 && (p[LAND] == 2 || p[LAND] == 4) {
        s += 2.5;
    }
    if p[LAND] == 2 && p[PLAN] == 1 {
        s += 1.0;
    }
    s
}

/// What the city is made of.
#[derive(Clone, Copy)]
struct Cloth {
    stone: Mat,
    trim: Mat,
    roof: Mat,
    metal: Mat,
    rock: Mat,
    tint: i8,
    rock_tint: f64,
    top: Top,
    /// 0 cone, 1 dome, 2 lantern under a dome, 3 battlements, 4 spire.
    caps: [usize; 3],
    night: bool,
    snow: bool,
    near: bool,
    fine: bool,
}

fn cloth(p: &Vec<usize>, near: bool) -> Cloth {
    let (stone, trim, roof, metal, rock, tint, rock_tint, top, caps) = match p[KIT] {
        0 => (Mat::Whitewash, Mat::Limestone, Mat::Slate, Mat::Steel, Mat::Granite, 0, 10.0, Top::Pointed, [0, 4, 3]),
        1 => (Mat::Whitewash, Mat::Marble, Mat::Marble, Mat::Gold, Mat::Limestone, -6, -36.0, Top::Round, [2, 1, 2]),
        2 => (Mat::Marble, Mat::Marble, Mat::GlazedTile, Mat::Gold, Mat::Limestone, 10, -10.0, Top::Round, [2, 1, 3]),
        3 => (Mat::Limestone, Mat::Limestone, Mat::Limestone, Mat::Bronze, Mat::Earth, -92, 34.0, Top::Pointed, [3, 3, 1]),
        4 => (Mat::WetStone, Mat::Granite, Mat::Slate, Mat::DarkMetal, Mat::Snow, -10, -20.0, Top::Pointed, [3, 0, 1]),
        _ => (Mat::Limestone, Mat::Limestone, Mat::GlazedTile, Mat::Gold, Mat::Granite, -8, 24.0, Top::Round, [1, 0, 2]),
    };
    Cloth { stone, trim, roof, metal, rock, tint, rock_tint, top, caps, night: p[SKY] >= 2, snow: p[KIT] == 4, near, fine: near }
}

const N: usize = 144;
/// Lamplight behind a window.
const GLOW: Mat = Mat::AmberLight;
/// A window by day: darker than the wall, but not a hole.
const SHADE: Mat = Mat::Slate;

/// One terrace: its outline, corner by corner round its own centre, the
/// height of its floor, and which parts of its edge are wild rock.
struct Tier {
    c: V2,
    z: f64,
    edge: Vec<V2>,
    wild: Vec<f64>,
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}
fn mid(a: V2, b: V2, t: f64) -> V2 {
    p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t))
}
fn lift(p: V2, z: f64) -> V3 {
    p3(p.x, p.y, z)
}
fn within(l: &Vec<V2>, p: V2) -> bool {
    let mut odd = false;
    let n = l.len();
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
    }
    odd
}
/// How far a point is from a closed line.
fn off(l: &Vec<V2>, p: V2, closed: bool) -> f64 {
    let mut d = 1.0e9;
    let n = l.len();
    for i in 0..if closed { n } else { n - 1 } {
        let (a, b) = (l[i], l[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
        d = min(d, dist2(p, p2(a.x + dx * t, a.y + dy * t)));
    }
    d
}
/// The way out of a closed line at a corner.
fn way_out(l: &Vec<V2>, k: usize) -> V2 {
    let n = l.len();
    let (a, b) = (l[(k + n - 1) % n], l[(k + 1) % n]);
    let d = max(dist2(a, b), 1e-9);
    p2((b.y - a.y) / d, (a.x - b.x) / d)
}
fn grown(l: &Vec<V2>, k: f64) -> Vec<V2> {
    (0..l.len()).map(|i| { let o = way_out(l, i); p2(l[i].x + o.x * k, l[i].y + o.y * k) }).collect()
}
/// A line cut into equal parts, closed or open.
fn even(l: &Vec<V2>, n: usize, closed: bool) -> Vec<V2> {
    let m = if closed { l.len() } else { l.len() - 1 };
    let mut run = vec![0.0];
    for i in 0..m {
        run.push(run[i] + dist2(l[i], l[(i + 1) % l.len()]));
    }
    let all = run[m];
    let mut out = Vec::new();
    let mut i = 0;
    for j in 0..if closed { n } else { n + 1 } {
        let at = all * j as f64 / n as f64;
        while i + 1 < m && run[i + 1] < at {
            i += 1;
        }
        let t = limit((at - run[i]) / max(run[i + 1] - run[i], 1e-9), 0.0, 1.0);
        out.push(mid(l[i], l[(i + 1) % l.len()], t));
    }
    out
}
fn long(l: &Vec<V2>, closed: bool) -> f64 {
    let mut s = 0.0;
    for i in 1..l.len() {
        s += dist2(l[i - 1], l[i]);
    }
    if closed { s + dist2(l[l.len() - 1], l[0]) } else { s }
}

/// Everything that decides where rock and terraces are.
struct Land {
    sort: usize,
    r: f64,
    seed: u64,
    tiers: Vec<Tier>,
    foot: f64,
    sea: f64,
    /// Height that the mountain behind reaches, and the line it starts from.
    peak: f64,
    back: f64,
    /// Where the bridge comes ashore, and the height there.
    shore: V2,
    bank: f64,
    plain: f64,
}

impl Land {
    fn ridge(&self, x: f64, y: f64) -> f64 {
        let (mut s, mut k, mut f) = (0.0, 0.5, 2.3 / self.r);
        for i in 0..5 {
            let n = 1.0 - size_of(2.0 * noise(x * f + 31.0 * i as f64, y * f + 17.0, self.seed + i as u64) - 1.0);
            s += k * n * n;
            k *= 0.5;
            f *= 2.1;
        }
        s
    }
    /// The mountains that stand over the city, or far below where there are
    /// none.
    fn mount(&self, x: f64, y: f64) -> f64 {
        let r = self.r;
        match self.sort {
            2 => {
                let wave = r * 0.24 * (noise(x * 2.6 / r, 3.0, self.seed + 5) - 0.5);
                let cleft = |f: f64, k: u64| 1.0 - size_of(2.0 * noise(x * f / r, y * f * 0.4 / r, self.seed + k) - 1.0);
                let face = r * (0.1 * cleft(9.0, 21) + 0.04 * cleft(24.0, 22));
                let t = limit((y - self.back + wave + face) / (r * 0.34), 0.0, 1.0);
                let crest = 0.72 + 0.5 * noise(x * 1.7 / r + 9.0, 1.0, self.seed + 6) + 0.25 * (self.ridge(x, y) - 0.4);
                let fade = 1.0 - 0.72 * smooth(limit((size_of(x) - r * 1.1) / (r * 1.4), 0.0, 1.0));
                let up = t * (0.75 + 0.25 * t);
                self.foot + (self.peak * crest * fade - self.foot) * up - if t <= 0.0 { 1000.0 } else { 0.0 }
            }
            4 => {
                let half = r * (1.02 - 0.34 * smooth(limit((y + r * 0.2) / (r * 1.6), 0.0, 1.0)));
                let wave = r * 0.2 * (noise(y * 2.4 / r, if x > 0.0 { 5.0 } else { 9.0 }, self.seed + 5) - 0.5);
                let face = r * 0.12 * (1.0 - size_of(2.0 * noise(y * 9.0 / r, 4.0, self.seed + 21) - 1.0));
                let side = (size_of(x) - half + wave + face) / (r * 0.42);
                let rear = (y - r * 1.05 + wave) / (r * 0.6);
                let t = limit(max(side, rear), 0.0, 1.0);
                let crest = (0.7 + 0.6 * noise(x * 1.5 / r + 9.0, y * 1.3 / r, self.seed + 6) + 0.25 * (self.ridge(x, y) - 0.4)) * smooth(limit((y + r * 1.25) / (r * 1.0), 0.02, 1.0));
                self.foot + (self.peak * crest - self.foot) * t * (0.7 + 0.3 * t) - if t <= 0.0 { 1000.0 } else { 0.0 }
            }
            _ => -1000.0,
        }
    }
    /// How far a point is outside the lowest terrace, seen from its centre.
    fn beyond(&self, x: f64, y: f64) -> f64 {
        let t = &self.tiers[0];
        let (dx, dy) = (x - t.c.x, y - t.c.y);
        let d = root(dx * dx + dy * dy);
        let mut a = angle(dy, dx) / TAU * N as f64;
        if a < 0.0 {
            a += N as f64;
        }
        let k = a.floor() as usize % N;
        let e = |k: usize| dist2(t.edge[k % N], t.c);
        d - lerp(e(k), e(k + 1), a - a.floor())
    }
    /// The height of the ground outside the terraces.
    fn high(&self, x: f64, y: f64) -> f64 {
        let r = self.r;
        let d = self.beyond(x, y);
        let q = self.ridge(x, y);
        let low = self.plain + r * 0.05 * (noise(x * 1.6 / r, y * 1.6 / r, self.seed + 11) - 0.35);
        let mut h = if d < 1.5 {
            self.foot - 1.2
        } else {
            let rough = r * 0.11 * (q - 0.42) * smooth(d / (r * 0.12));
            let drop = match self.sort {
                0 => 0.42 * d + 0.25 * r * smooth(d / (r * 0.35)) * 0.4,
                1 => {
                    let along = size_of(x) / max(root(x * x + y * y), 1.0);
                    d * lerp(0.75, 0.24, along * along)
                }
                2 => d * 1.25,
                3 => d * 3.4 - 5.0 * (q - 0.3),
                4 => d * 0.5,
                _ => d * 0.55,
            };
            self.foot - drop + rough
        };
        if d > 1.5 {
            h = max(h, low);
        }
        if self.sort == 5 {
            // The ring of outer islands.
            let far = root(x * x + y * y) / r;
            let t = 1.0 - size_of(far - 2.25) / 0.42;
            let n = noise(angle(y, x) * 1.9 + 7.0, 2.0, self.seed + 31);
            if t > 0.0 && y > -r * 1.5 {
                h = max(h, self.sea - 5.0 + r * 0.42 * smooth(t) * max(0.0, n - 0.3) * (0.5 + 1.4 * q));
            }
        }
        // The bank where the bridge ends.
        let s = dist2(p2(x, y), self.shore);
        let wide = r * 0.13;
        if s < wide * 2.6 && d > 4.0 {
            let t = 1.0 - smooth(limit((s - wide) / (wide * 1.6), 0.0, 1.0));
            h = lerp(h, self.bank - 0.1, t);
        }
        max(h, self.mount(x, y))
    }
    /// A place on a terrace: `k` round it, `t` 0 at the foot of the next
    /// wall and 1 at the open edge.
    fn on(&self, i: usize, k: f64, t: f64) -> V2 {
        let j = k.floor();
        let (a, f) = ((j as i64).rem_euclid(N as i64) as usize, k - j);
        let b = (a + 1) % N;
        let e = &self.tiers[i].edge;
        let out = mid(e[a], e[b], f);
        let inn = if i + 1 < self.tiers.len() {
            let e = &self.tiers[i + 1].edge;
            mid(e[a], e[b], f)
        } else {
            self.tiers[i].c
        };
        mid(inn, out, t)
    }
    /// Whether the mountain leaves this place open.
    fn open(&self, p: V2, z: f64) -> bool {
        self.mount(p.x, p.y) < z - 0.6
    }
}

/// The outlines of the tiers. Each is drawn, pushed to its side, and then
/// held inside the one below.
fn tiers(p: &Vec<usize>, r: f64, count: usize, rng: &mut Rng) -> Vec<Tier> {
    let seed = rng.next();
    let long = if p[LAND] == 1 { rng.range(1.5, 1.9) } else { rng.range(1.0, 1.22) };
    let lobes = 4.0 + rng.below(4) as f64;
    let deep = rng.range(0.12, 0.24);
    let last = rng.range(0.25, 0.34);
    let bend = rng.range(0.8, 1.05);
    let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let back = match (p[LAND], p[PLAN]) {
        (2, _) => 0.72,
        (_, 1) => 0.8,
        _ => if p[WAY] == 0 || p[WAY] == 4 { 0.75 } else { rng.range(0.25, 0.65) },
    };
    let sway = if p[PLAN] == 5 { 0.42 } else { rng.range(0.0, 0.2) };
    let turn = rng.range(0.0, TAU);
    let mut bits: Vec<(f64, f64)> = Vec::new();
    for i in 0..8 {
        bits.push(((i as f64 + rng.range(-0.3, 0.3)) / 8.0 * TAU, rng.range(0.78, 1.12)));
    }
    let mut out: Vec<Tier> = Vec::new();
    for i in 0..count {
        let t = i as f64 / (count - 1) as f64;
        let mut s = 0.0;
        for q in 0..12 {
            // How much of the way in has been gone, bent a little.
            s = t + (bend - 1.0) * sin(t * PI) * 0.3 * (q as f64 / 11.0);
        }
        let size = r * lerp(1.0, last, s);
        let slack = r - size;
        let mut c = p2(slack * sway * side * if p[PLAN] == 5 && i % 2 == 1 { -1.0 } else { 1.0 }, slack * back);
        let spin = if p[PLAN] == 5 { turn + i as f64 * 0.55 } else { 0.0 };
        let mut edge = Vec::new();
        for k in 0..N {
            let a = k as f64 / N as f64 * TAU;
            let b = a - spin;
            let wave = 1.0 + 0.05 * sin(3.0 * a + turn + i as f64) + 0.03 * sin(5.0 * a - turn);
            let form = match p[PLAN] {
                2 => {
                    let q = cos((a - PI * 1.5) * lobes / 2.0 + if i % 2 == 1 { PI / 2.0 } else { 0.0 });
                    1.0 - deep + 1.6 * deep * size_of(q)
                }
                3 => {
                    // The straight side between two broken corners.
                    let mut f = 1.0;
                    for j in 0..8 {
                        let (mut a0, r0) = bits[(j + i) % 8];
                        let (mut a1, r1) = bits[(j + i + 1) % 8];
                        a0 += i as f64 * 0.2;
                        a1 += i as f64 * 0.2;
                        while a1 < a0 {
                            a1 += TAU;
                        }
                        let mut q = a;
                        while q < a0 {
                            q += TAU;
                        }
                        while q >= a0 + TAU {
                            q -= TAU;
                        }
                        if q <= a1 {
                            let (u, v) = (p2(r0 * cos(a0), r0 * sin(a0)), p2(r1 * cos(a1), r1 * sin(a1)));
                            let (dx, dy) = (v.x - u.x, v.y - u.y);
                            let den = cos(q) * dy - sin(q) * dx;
                            if size_of(den) > 1e-6 {
                                f = (u.x * dy - u.y * dx) / den;
                            }
                            break;
                        }
                    }
                    limit(f, 0.6, 1.25)
                }
                4 => {
                    let (c, s) = (size_of(cos(a)), size_of(sin(a)));
                    let box_ = 1.0 / max(c, s);
                    let corner = smooth(limit((box_ - 1.26) / 0.1, 0.0, 1.0));
                    let mids = smooth(limit((0.17 - min(c, s)) / 0.05, 0.0, 1.0));
                    0.82 * box_ * (1.0 + 0.07 * corner + 0.1 * mids)
                }
                5 => 1.0 / root(cos(b) * cos(b) / 1.18 + sin(b) * sin(b) * 1.3),
                _ => wave,
            };
            // The top is close to round, so that the crown has room.
            let form = if i + 1 == count { lerp(form, 1.0, 0.75) } else { form };
            let q = size * form;
            edge.push(p2(c.x + q * long * cos(a), c.y + q * sin(a)));
        }
        if i > 0 {
            // Law: a tier lies inside the one below, with room to walk.
            let under = &out[i - 1];
            let shape = grown(&under.edge, 0.0);
            let mut hub = c;
            for _ in 0..60 {
                if within(&under.edge, hub) && off(&under.edge, hub, true) > size * 0.45 {
                    break;
                }
                hub = mid(hub, under.c, 0.08);
            }
            for q in edge.iter_mut() {
                *q = p2(q.x + hub.x - c.x, q.y + hub.y - c.y);
            }
            c = hub;
            for k in 0..N {
                let front = edge[k].y - c.y < size * 0.5;
                let gap = if !front && (p[PLAN] == 1 || p[LAND] == 2) { 2.4 } else { min(9.0, r * 0.065) };
                let mut g = 0;
                while g < 60 && (!within(&shape, edge[k]) || off(&shape, edge[k], true) < gap) {
                    edge[k] = mid(edge[k], c, 0.04);
                    g += 1;
                }
            }
            // Dents left by that are smoothed, inwards only.
            for _ in 0..3 {
                let was: Vec<V2> = edge.iter().map(|q| *q).collect();
                for k in 0..N {
                    let m = mid(was[(k + N - 1) % N], was[(k + 1) % N], 0.5);
                    if dist2(m, c) < dist2(was[k], c) {
                        edge[k] = mid(was[k], m, 0.7);
                    }
                }
            }
        }
        if i > 0 {
            for q in edge.iter_mut() {
                let mut g = 0;
                while g < 90 && (!within(&out[i - 1].edge, *q) || off(&out[i - 1].edge, *q, true) < 1.6) {
                    *q = mid(*q, c, 0.04);
                    g += 1;
                }
            }
        }
        // Where the rock is left as it is. Never on the front of the lowest.
        let much = match p[KIT] { 3 | 4 => 0.52, 0 | 1 => 0.5, _ => 0.45 } + if p[PLAN] == 4 { -0.2 } else { 0.0 };
        let mut wild = Vec::new();
        for k in 0..N {
            let a = k as f64 / N as f64 * TAU;
            let n = noise(cos(a) * 1.7 + 5.0, sin(a) * 1.7 + 3.0 * i as f64, seed);
            wild.push(smooth(limit((n - 1.0 + much) / 0.06 + 0.5, 0.0, 1.0)));
        }
        out.push(Tier { c, z: 0.0, edge, wild });
    }
    out
}

/// A flight or a ramp that has been set out: its middle line with heights,
/// and what it is.
struct Leg {
    line: Vec<V3>,
    wide: f64,
    ramp: bool,
}

/// The parts of the city that stand on the ground, so that nothing is put
/// where something is, and so that the way can be measured at the end.
struct Taken {
    spots: Vec<(V2, f64, f64)>,
    /// Water that the way crosses on a slab.
    wet: Vec<(V2, f64, f64)>,
}
impl Taken {
    fn free(&self, p: V2, z: f64, r: f64) -> bool {
        let clear = |s: &(V2, f64, f64)| size_of(s.2 - z) > 1.0 || dist2(s.0, p) > s.1 + r;
        self.spots.iter().all(clear) && self.wet.iter().all(clear)
    }
}

// ------------------------------------------------------------------- pieces

/// A stretch of wall with an arch through its face, and the reveal behind it.
fn arch_bay(m: &mut Model, mat: Mat, l: &Line, u0: f64, u1: f64, z0: f64, z1: f64, w: f64, head: f64, top: Top, v0: f64, v1: f64) {
    let c = (u0 + u1) / 2.0;
    let (a, b) = (c - w / 2.0, c + w / 2.0);
    let spring = head - arch_rise(top, w);
    m.quad(mat, l.at(u0, v1, z0), l.at(a, v1, z0), l.at(a, v1, z1), l.at(u0, v1, z1));
    m.quad(mat, l.at(b, v1, z0), l.at(u1, v1, z0), l.at(u1, v1, z1), l.at(b, v1, z1));
    m.quad(mat, l.at(a, v1, z0), l.at(a, v0, z0), l.at(a, v0, spring), l.at(a, v1, spring));
    m.quad(mat, l.at(b, v0, z0), l.at(b, v1, z0), l.at(b, v1, spring), l.at(b, v0, spring));
    let n = 8;
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64 * 2.0 - 1.0, (i + 1) as f64 / n as f64 * 2.0 - 1.0);
        let (p, q) = (c + t0 * w / 2.0, c + t1 * w / 2.0);
        let (h0, h1) = (spring + arch_at(top, w, t0), spring + arch_at(top, w, t1));
        m.quad(mat, l.at(p, v1, h0), l.at(q, v1, h1), l.at(q, v1, z1), l.at(p, v1, z1));
        m.quad(mat, l.at(p, v0, h0), l.at(q, v0, h1), l.at(q, v1, h1), l.at(p, v1, h0));
    }
}

/// A lit or dark window with an arched head, set a little out of a face.
fn pane(m: &mut Model, mat: Mat, l: &Line, u: f64, v: f64, w: f64, z0: f64, h: f64, top: Top) {
    let spring = z0 + h - arch_rise(top, w);
    m.quad(mat, l.at(u - w / 2.0, v, z0), l.at(u + w / 2.0, v, z0), l.at(u + w / 2.0, v, spring), l.at(u - w / 2.0, v, spring));
    if top == Top::Flat {
        return;
    }
    let n = 6;
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64 * 2.0 - 1.0, (i + 1) as f64 / n as f64 * 2.0 - 1.0);
        m.tri(mat, l.at(u, v, spring), l.at(u + t1 * w / 2.0, v, spring + arch_at(top, w, t1)), l.at(u + t0 * w / 2.0, v, spring + arch_at(top, w, t0)));
    }
}

/// A raised frame round such a window.
fn frame(m: &mut Model, mat: Mat, l: &Line, u: f64, v: f64, w: f64, z0: f64, h: f64, top: Top, t: f64) {
    let spring = z0 + h - arch_rise(top, w);
    m.block(mat, l, u - w / 2.0 - t, u - w / 2.0, v, v + 0.12, z0 - 0.1, spring);
    m.block(mat, l, u + w / 2.0, u + w / 2.0 + t, v, v + 0.12, z0 - 0.1, spring);
    m.block(mat, l, u - w / 2.0 - t * 1.4, u + w / 2.0 + t * 1.4, v, v + 0.2, z0 - 0.3, z0 - 0.08);
    let n = 6;
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64 * 2.0 - 1.0, (i + 1) as f64 / n as f64 * 2.0 - 1.0);
        let q = |t: f64, w: f64, v: f64| l.at(u + t * w / 2.0, v, spring + arch_at(top, w, t));
        let big = w + 2.0 * t;
        m.quad(mat, q(t0, w, v + 0.12), q(t1, w, v + 0.12), q(t1, big, v + 0.12), q(t0, big, v + 0.12));
    }
}

fn balusters(m: &mut Model, c: &Cloth, a: V2, b: V2, z: f64) {
    let l = along(a, b);
    if l.l < 0.4 {
        return;
    }
    m.el(Kind::Railing, "balustrade");
    m.check("guard.height", 1.1, 1.067, false);
    m.block(c.trim, &l, 0.0, l.l, -0.2, 0.2, z, z + 0.16);
    m.block(c.trim, &l, 0.0, l.l, -0.22, 0.22, z + 0.94, z + 1.1);
    m.block(c.stone, &l, -0.26, 0.26, -0.26, 0.26, z, z + 1.22);
    if !c.fine {
        // Seen from far off, the balusters are one thin screen.
        m.block(c.trim, &l, 0.0, l.l, -0.03, 0.03, z + 0.16, z + 0.94);
        return;
    }
    let n = max(1.0, (l.l / 0.72).floor()) as usize;
    for i in 0..n {
        let u = (i as f64 + 0.5) * l.l / n as f64;
        m.block(c.trim, &l, u - 0.08, u + 0.08, -0.08, 0.08, z + 0.16, z + 0.94);
    }
}

fn battlement(m: &mut Model, c: &Cloth, a: V2, b: V2, z: f64) {
    let l = along(a, b);
    m.el(Kind::Ornament, "battlement");
    m.check("guard.height", 1.15, 1.067, false);
    m.block(c.stone, &l, 0.0, l.l, -0.55, 0.0, z, z + 1.15);
    let n = max(1.0, (l.l / 2.0).floor()) as usize;
    let s = l.l / n as f64;
    for i in 0..n {
        let u = (i as f64 + 0.5) * s;
        m.block(c.stone, &l, u - s * 0.29, u + s * 0.29, -0.55, 0.0, z + 1.15, z + 2.1);
    }
}

/// A column seen from some way off: flutes as facets, a gilded neck.
fn pillar(m: &mut Model, c: &Cloth, x: f64, y: f64, z: f64, h: f64, d: f64) {
    let r = d / 2.0;
    m.cube(c.trim, x - r * 1.5, y - r * 1.5, z, x + r * 1.5, y + r * 1.5, z + d * 0.3);
    if d < 0.9 && !c.fine {
        // Too thin to show more than a shaft and a head.
        m.lathe(c.trim, x, y, &[(r, z), (r * 0.84, z + h - d * 0.8), (r * 1.4, z + h)], 7, 0.0, TAU, 2);
        return;
    }
    let seg = if d > 1.0 { 16 } else { 9 };
    m.lathe(c.trim, x, y, &[(r * 1.3, z + d * 0.3), (r * 1.3, z + d * 0.45), (r, z + d * 0.6), (r * 0.98, z + h * 0.4), (r * 0.84, z + h - d * 1.1)], seg, 0.0, TAU, if d > 1.0 { 0 } else { 1 });
    m.lathe(if c.metal == Mat::Gold { Mat::Gold } else { c.trim }, x, y, &[(r * 0.86, z + h - d * 1.1), (r * 0.98, z + h - d * 0.95), (r * 0.9, z + h - d * 0.8), (r * 1.4, z + h - d * 0.2)], seg, 0.0, TAU, 1);
    m.cube(c.trim, x - r * 1.45, y - r * 1.45, z + h - d * 0.2, x + r * 1.45, y + r * 1.45, z + h);
}

fn tip(m: &mut Model, c: &Cloth, x: f64, y: f64, z: f64, s: f64) -> f64 {
    m.lathe(c.metal, x, y, &[(0.1 * s, z - 0.3 * s), (0.08 * s, z), (0.24 * s, z + 0.25 * s), (0.05 * s, z + 0.5 * s), (0.13 * s, z + 0.7 * s), (0.03 * s, z + 0.9 * s), (0.0, z + 2.0 * s)], 6, 0.0, TAU, 1);
    z + 2.0 * s
}

/// A dome. A small one that is only seen from afar has fewer rings.
fn bulb(m: &mut Model, c: &Cloth, x: f64, y: f64, z: f64, r: f64, sharp: f64, seg: usize) -> f64 {
    if c.fine || r > 4.0 {
        return m.dome(c.roof, x, y, z, r, sharp, seg);
    }
    m.el(Kind::Vault, "dome");
    let n = 7;
    let mut prof = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let a = t * PI / 2.0;
        prof.push((r * cos(a) * (1.0 + sharp * 0.2 * sin(a * 2.0)), z + r * sin(a) * (1.0 + sharp * 0.15) + sharp * 0.5 * r * max(0.0, t - 0.6) / 0.4));
    }
    m.lathe(c.roof, x, y, &prof, 12, 0.0, TAU, 1);
    prof[n].1
}

/// What a round tower ends in. `r` is the radius of its top.
fn cap(m: &mut Model, c: &Cloth, sort: usize, x: f64, y: f64, z: f64, r: f64) -> f64 {
    let seg = if c.near { 18 } else { 9 };
    match sort {
        0 => {
            m.el(Kind::Roof, "cone roof");
            let h = r * 3.6;
            m.lathe(c.roof, x, y, &[(r * 1.05, z - 0.1), (r * 1.22, z - 0.1), (r * 0.9, z + h * 0.16), (r * 0.42, z + h * 0.56), (0.0, z + h)], seg, 0.0, TAU, 1);
            tip(m, c, x, y, z + h - 0.2, max(0.7, r * 0.4))
        }
        1 => {
            let t = bulb(m, c, x, y, z, r * 0.96, 0.75, if r < 4.0 { 14 } else { seg + 6 });
            tip(m, c, x, y, t, max(0.7, r * 0.4))
        }
        2 => {
            // An open lantern of columns, and a dome on it.
            m.el(Kind::Column, "lantern");
            let h = r * 2.1;
            for i in 0..8 {
                let a = (i as f64 + 0.5) / 8.0 * TAU;
                m.drum(c.trim, x + r * 0.8 * cos(a), y + r * 0.8 * sin(a), r * 0.1, z, z + h, 6);
            }
            if c.night {
                m.lathe(Mat::Lamp, x, y, &[(r * 0.34, z), (r * 0.34, z + h * 0.8), (0.0, z + h * 0.9)], 8, 0.0, TAU, 1);
            }
            m.lathe(c.trim, x, y, &[(r * 0.6, z + h), (r * 1.18, z + h), (r * 1.18, z + h + r * 0.16), (r * 0.94, z + h + r * 0.3)], seg, 0.0, TAU, 2);
            let t = bulb(m, c, x, y, z + h + r * 0.28, r * 0.9, 0.6, if r < 4.0 { 12 } else { seg + 4 });
            tip(m, c, x, y, t, max(0.7, r * 0.4))
        }
        4 => {
            let k = gothic::kit(c.stone, c.trim, c.roof, c.metal, Mat::Glass, c.tint, c.near);
            let kids = if r > 2.4 { 4 } else { 0 };
            spire(m, &k, x, y, z, r * 0.95, r * 6.0, false, kids, 1)
        }
        _ => {
            m.el(Kind::Ornament, "battlement");
            m.lathe(c.stone, x, y, &[(r * 1.02, z - 0.1), (r * 1.02, z + 1.1), (r * 0.86, z + 1.1), (r * 0.86, z + 0.1), (0.0, z + 0.1)], seg, 0.0, TAU, 2);
            let n = max(6.0, (r * 3.4).floor()) as usize;
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                m.tube(c.stone, x, y, r * 0.86, r * 1.02, z + 1.1, z + 2.0, 2, a, a + PI / n as f64);
            }
            z + 2.0
        }
    }
}

/// A round tower: a splayed foot, rings, windows on each floor, a gallery
/// carried out on corbels, and its cap. Returns its top.
fn stem(m: &mut Model, c: &Cloth, sort: usize, x: f64, y: f64, foot: f64, z: f64, h: f64, r: f64, rng: &mut Rng) -> f64 {
    let was = m.tint;
    m.tint = (c.tint as f64 + rng.range(-8.0, 8.0)) as i8;
    m.el(Kind::Wall, "tower");
    let seg = if c.near { if r > 4.0 { 24 } else { 16 } } else { 8 };
    let z1 = z + h;
    let e = min(1.2, r * 0.32);
    let mut prof = vec![(r * 1.32, foot), (r * 1.16, z), (r * 1.16, z + 0.7), (r * 1.02, z + 1.2)];
    let rings = max(1.0, (h / 11.0).floor()) as usize;
    for i in 0..rings {
        let t = z + 1.2 + (h - 1.2 - r) * (i as f64 + 1.0) / (rings as f64 + 0.35);
        let w = r * lerp(1.0, 0.9, (t - z) / h);
        prof.extend([(w, t - 0.35), (w * 1.09, t - 0.15), (w * 1.09, t + 0.2), (w * 0.98, t + 0.45)]);
    }
    prof.extend([(r * 0.9, z1 - r * 0.75), (r * 0.9 + e, z1), (r * 0.9 + e, z1 + 1.12), (r * 0.9 + e - 0.35, z1 + 1.12), (r * 0.9 + e - 0.35, z1 + 0.05), (0.0, z1 + 0.05)]);
    m.lathe(c.stone, x, y, &prof, seg, 0.0, TAU, 2);
    m.check("guard.height", 1.12, 1.067, false);
    // Windows, turned a little from floor to floor.
    m.el(Kind::Window, "tower windows");
    let floors = max(1.0, (h / 4.6).floor()) as usize;
    let faces = if r > 4.0 { 7 } else { 5 };
    for f in 0..floors {
        let zz = z + 1.6 + (h - r - 2.6) * f as f64 / floors as f64;
        let w = min(1.1, r * 0.34);
        let hh = min(3.0, max(1.6, (h - r) / floors as f64 * 0.62));
        for q in 0..faces {
            if c.near || q % 2 == 0 {
                let a = (q as f64 + if f % 2 == 1 { 0.5 } else { 0.0 }) / faces as f64 * TAU - PI / 2.0;
                let k = r * lerp(1.0, 0.9, (zz - z) / h) * 1.035;
                let l = along(p2(x + k * cos(a) + w * sin(a), y + k * sin(a) - w * cos(a)), p2(x + k * cos(a) - w * sin(a), y + k * sin(a) + w * cos(a)));
                let lit = c.night && rng.chance(0.7);
                pane(m, if lit { GLOW } else { SHADE }, &l, l.l / 2.0, 0.02, w, zz, hh, c.top);
                if c.fine && r > 1.6 {
                    frame(m, c.trim, &l, l.l / 2.0, 0.0, w, zz, hh, c.top, 0.16);
                }
            }
        }
    }
    let t = if sort == 3 && r < 5.0 {
        cap(m, c, 3, x, y, z1 + 1.0, r * 0.9 + e)
    } else {
        // The cap stands back behind the gallery.
        m.el(Kind::Wall, "tower head");
        let q = r * 0.74;
        m.lathe(c.stone, x, y, &[(q, z1), (q, z1 + r * 0.9), (q * 1.12, z1 + r * 1.05), (q * 1.12, z1 + r * 1.15)], seg, 0.0, TAU, 2);
        cap(m, c, sort, x, y, z1 + r * 1.15, q)
    };
    m.tint = was;
    t
}

/// A building of one block in the present axes, `w` by `d`, by floors of
/// arched windows, with the roof that its kit builds. Returns its top.
fn block_house(m: &mut Model, c: &Cloth, w: f64, d: f64, floors: usize, fh: f64, roof: usize, rng: &mut Rng) -> f64 {
    let was = m.tint;
    m.tint = (c.tint as f64 + rng.range(-8.0, 8.0)) as i8;
    let (x, y) = (w / 2.0, d / 2.0);
    let h = floors as f64 * fh;
    let q = [p2(-x, -y), p2(x, -y), p2(x, y), p2(-x, y)];
    m.el(Kind::Footing, "plinth");
    m.cube(c.stone, -x - 0.35, -y - 0.35, -3.0, x + 0.35, y + 0.35, 0.5);
    m.el(Kind::Wall, "palace");
    m.cube(c.stone, -x, -y, 0.5, x, y, h);
    for s in 0..4 {
        let l = along(q[s], q[(s + 1) % 4]);
        let n = max(1.0, (l.l / limit(fh * 0.72, 3.0, 5.4)).floor()) as usize;
        let bay = l.l / n as f64;
        m.el(Kind::Window, "windows");
        for f in 0..floors {
            for i in 0..n {
                let u = (i as f64 + 0.5) * bay;
                let first = f == 0 && s == 0 && i == n / 2;
                let (ww, z0, hh) = if f == 0 { (min(fh * 0.42, bay * 0.6), 0.55, fh - 1.3) } else { (min(fh * 0.32, bay * 0.46), f as f64 * fh + 0.9, fh - 1.7) };
                let mat = if first { Mat::DoorWood } else if c.night && rng.chance(0.75) { GLOW } else { SHADE };
                pane(m, mat, &l, u, 0.03, ww, z0, hh, c.top);
                if c.fine {
                    frame(m, c.trim, &l, u, 0.0, ww, z0, hh, c.top, 0.2);
                }
            }
        }
        m.el(Kind::Ornament, "cornice");
        for f in 1..floors {
            m.block(c.trim, &l, -0.1, l.l + 0.1, -0.1, 0.18, f as f64 * fh - 0.1, f as f64 * fh + 0.2);
        }
        for i in 0..n + 1 {
            let u = limit(i as f64 * bay, 0.25, l.l - 0.25);
            m.block(c.trim, &l, u - 0.24, u + 0.24, -0.1, 0.16, 0.5, h - 0.4);
        }
        m.block(c.trim, &l, -0.5, l.l + 0.5, -0.4, 0.3, h - 0.4, h - 0.1);
        m.block(c.trim, &l, -0.7, l.l + 0.7, -0.4, 0.62, h - 0.1, h + 0.2);
    }
    let near = min(w, d);
    let top = match roof {
        0 => m.hip(c.roof, -x, -y, x, y, h + 0.2, if c.top == Top::Pointed { 1.25 } else { 0.5 }, 0.5),
        1 => {
            // A dome on a drum of windows, and small ones at the corners.
            let r = near * 0.36;
            m.el(Kind::Wall, "drum");
            m.lathe(c.stone, 0.0, 0.0, &[(r * 1.12, h + 0.2), (r * 1.12, h + 0.6), (r, h + 0.8), (r, h + r * 0.75), (r * 1.1, h + r * 0.82), (r * 1.1, h + r * 0.95)], 24, 0.0, TAU, 2);
            for i in 0..10 {
                let a = i as f64 / 10.0 * TAU;
                let l = along(p2(r * 1.015 * cos(a) + sin(a), r * 1.015 * sin(a) - cos(a)), p2(r * 1.015 * cos(a) - sin(a), r * 1.015 * sin(a) + cos(a)));
                pane(m, if c.night { GLOW } else { SHADE }, &l, 1.0, 0.0, r * 0.24, h + 1.0, r * 0.5, c.top);
            }
            let t = m.dome(c.roof, 0.0, 0.0, h + r * 0.94, r * 1.02, 0.55, 28);
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                cap(m, c, 2, sx * (x - near * 0.11), sy * (y - near * 0.11), h + 0.2, near * 0.09);
            }
            tip(m, c, 0.0, 0.0, t, r * 0.3)
        }
        2 => {
            for s in 0..4 {
                balusters(m, c, q[s], q[(s + 1) % 4], h + 0.2);
            }
            m.el(Kind::Tree, "roof garden");
            for _ in 0..(w * d / 16.0) as usize {
                bush(m, p3(rng.range(-x + 0.9, x - 0.9), rng.range(-y + 0.9, y - 0.9), h + 0.2), rng.range(0.5, 1.1), rng);
            }
            h + 1.4
        }
        _ => {
            for s in 0..4 {
                battlement(m, c, q[s], q[(s + 1) % 4], h + 0.2);
            }
            h + 2.3
        }
    };
    m.tint = was;
    top
}

/// A round building of columns under a dome.
fn tholos(m: &mut Model, c: &Cloth, x: f64, y: f64, z: f64, r: f64, h: f64, cella: bool) -> f64 {
    m.el(Kind::Footing, "steps");
    let steps = 4;
    for i in 0..steps {
        let g = r * 1.1 + 0.35 * (steps - i) as f64;
        m.drum(c.trim, x, y, g, z - if i == 0 { 2.0 } else { 0.0 }, z + 0.16 * (i + 1) as f64, if r > 8.0 { 40 } else if r > 4.0 || c.fine { 24 } else { 14 });
    }
    let z = z + 0.64;
    let n = max(8.0, (TAU * r / (h * 0.28)).floor()) as usize;
    m.el(Kind::Column, "columns");
    for i in 0..n {
        let a = (i as f64 + 0.5) / n as f64 * TAU;
        pillar(m, c, x + r * 0.94 * cos(a), y + r * 0.94 * sin(a), z, h, min(h * 0.11, r * 0.24));
    }
    if cella {
        m.el(Kind::Wall, "cella");
        m.lathe(c.stone, x, y, &[(r * 0.66, z), (r * 0.66, z + h)], 32, 0.0, TAU, 2);
        for i in 0..8 {
            let a = i as f64 / 8.0 * TAU - PI / 2.0;
            let k = r * 0.668;
            let l = along(p2(x + k * cos(a) + sin(a), y + k * sin(a) - cos(a)), p2(x + k * cos(a) - sin(a), y + k * sin(a) + cos(a)));
            pane(m, if c.night { GLOW } else { SHADE }, &l, 1.0, 0.0, r * 0.2, z + if i == 0 { 0.0 } else { h * 0.2 }, h * 0.62, Top::Round);
        }
    }
    m.el(Kind::Roof, "entablature");
    let e = h * 0.13;
    let seg = if r > 8.0 { 48 } else if r > 4.0 { 28 } else { 16 };
    m.lathe(c.trim, x, y, &[(r * 0.8, z + h), (r * 1.03, z + h), (r * 1.03, z + h + e * 0.4), (r * 1.06, z + h + e * 0.45), (r * 1.06, z + h + e), (r * 1.15, z + h + e * 1.25), (r * 1.15, z + h + e * 1.5), (r * 0.98, z + h + e * 1.5), (r * 0.98, z + h + e * 2.2), (r * 0.9, z + h + e * 2.3)], seg, 0.0, TAU, 2);
    if c.metal == Mat::Gold {
        m.lathe(Mat::Gold, x, y, &[(r * 1.045, z + h + e * 0.42), (r * 1.07, z + h + e * 0.5), (r * 1.07, z + h + e * 0.6), (r * 1.045, z + h + e * 0.66)], seg, 0.0, TAU, 1);
    }
    let t = bulb(m, c, x, y, z + h + e * 2.2, r * 0.9, 0.3, seg);
    if r > 5.0 {
        cap(m, c, 2, x, y, t - r * 0.05, r * 0.14)
    } else {
        tip(m, c, x, y, t, max(0.6, r * 0.25))
    }
}

/// Water that falls clear of a wall and breaks as it goes.
fn sheet(m: &mut Model, a: V2, out: V2, w: f64, z0: f64, z1: f64, seed: u64) {
    m.el(Kind::Terrain, "waterfall");
    let side = p2(-out.y, out.x);
    let was = m.tint;
    let cols = max(3.0, min(44.0, (w / 0.42).floor())) as usize;
    let rows = 14;
    let throw = min(4.5, root(max(z0 - z1, 0.1)) * 0.75);
    let at = |i: usize, j: usize, push: f64| {
        let t = j as f64 / rows as f64;
        let u = (i as f64 / cols as f64 - 0.5) * w * (1.0 + 0.24 * t);
        let n = noise(i as f64 * 0.9, t * 7.0 + 3.0, seed) - 0.5;
        let o = throw * root(t) + n * (0.3 + 1.1 * t) + push;
        p3(a.x + side.x * u + out.x * o, a.y + side.y * u + out.y * o, lerp(z0, z1, t))
    };
    for i in 0..cols {
        // Strands of white water with gaps that open as they fall.
        let thin = noise(i as f64 * 1.7, 9.0, seed + 1);
        for j in 0..rows {
            m.tint = limit(-46.0 + 150.0 * (noise(i as f64 * 1.3, j as f64 * 0.35, seed + 2) - 0.35), -90.0, 40.0) as i8;
            if thin > 0.72 && j > 2 && w > 2.0 {
                continue;
            }
            m.quad(Mat::Snow, at(i, j, 0.0), at(i, j + 1, 0.0), at(i + 1, j + 1, 0.0), at(i + 1, j, 0.0));
            m.quad(Mat::Snow, at(i + 1, j, -0.12), at(i + 1, j + 1, -0.12), at(i, j + 1, -0.12), at(i, j, -0.12));
        }
    }
    // Foam where it lands.
    m.tint = 0;
    for i in 0..(w * 2.2) as usize + 4 {
        let u = (noise(i as f64 * 3.1, 1.0, seed + 5) - 0.5) * w * 1.7;
        let o = throw + (noise(i as f64 * 2.3, 6.0, seed + 6) - 0.4) * 3.4;
        let s = 0.4 + 0.9 * noise(i as f64 * 5.3, 2.0, seed + 7);
        m.lathe(Mat::Snow, a.x + side.x * u + out.x * o, a.y + side.y * u + out.y * o, &[(s, z1 - 0.1), (s * 0.8, z1 + s * 0.45), (0.0, z1 + s * 0.7)], 7, 0.0, TAU, 1);
    }
    m.tint = was;
}

fn pool(m: &mut Model, c: &Cloth, x: f64, y: f64, z: f64, r: f64) {
    m.el(Kind::Terrain, "pool");
    m.lathe(Mat::Water, x, y, &[(r, z + 0.4), (0.0, z + 0.4)], 28, 0.0, TAU, 1);
    m.el(Kind::Ornament, "pool rim");
    m.tube(c.trim, x, y, r - 0.05, r + 0.5, z - 0.1, z + 0.6, 28, 0.0, TAU);
}

/// Steps or a ramp along a line, with walls under it and guards on it.
/// Returns the way over it.
fn flight(m: &mut Model, c: &Cloth, path: &Vec<V2>, z0: f64, z1: f64, wide: f64, ramp: bool, arches: bool, guards: [bool; 2]) -> Leg {
    let rise = z1 - z0;
    let mut line: Vec<V3> = Vec::new();
    let n = ceil(rise / if ramp { 0.76 } else { 0.165 }) as usize;
    let each = rise / n as f64;
    // Treads and landings, by their lengths along the way.
    let mut parts: Vec<(f64, f64, f64, f64)> = Vec::new();
    let (tread, rest) = if ramp { (each / 0.077, 1.53) } else { (0.32, 1.6) };
    let every = if ramp { 1 } else { (3.6 / each).floor() as usize };
    let (mut u, mut z) = (0.0, z0);
    for i in 0..n {
        parts.push((u, u + tread, z, z + each));
        u += tread;
        z += each;
        if (i + 1) % every == 0 && i + 1 < n {
            parts.push((u, u + rest, z, z));
            u += rest;
        }
    }
    let all = u;
    let total = long(path, false);
    // What is left over is one more landing at the foot.
    let spare = max(0.0, total - all);
    let fine = even(path, max(2.0, (total / 0.8).floor()) as usize, false);
    let step = total / (fine.len() - 1) as f64;
    let at = |u: f64| -> (V2, V2) {
        let q = limit(u / step, 0.0, fine.len() as f64 - 1.0001);
        let i = q.floor() as usize;
        let l = along(fine[i], fine[i + 1]);
        (mid(fine[i], fine[i + 1], q - i as f64), p2(l.dy, -l.dx))
    };
    let corner = |u: f64, v: f64, z: f64| -> V3 {
        let (p, n) = at(u);
        p3(p.x + n.x * v, p.y + n.y * v, z)
    };
    let h = wide / 2.0;
    m.el(Kind::Stair, if ramp { "ramp" } else { "great stair" });
    if !ramp {
        m.check("stair.riser", each, 0.178, true);
        m.check("stair.riser.min", each, 0.102, false);
        m.check("stair.tread", tread, 0.279, false);
        m.check("stair.flight", each * every as f64, 3.658, true);
        m.check("stair.width", wide - 0.6, 1.118, false);
    } else {
        m.check("ramp.slope", each / tread, 0.08334, true);
        m.check("ramp.rise", each, 0.76, true);
        m.check("route.width", wide - 0.6, 0.915, false);
    }
    let mut feet: Vec<(f64, f64, f64, f64)> = Vec::new();
    if spare > 0.05 {
        feet.push((0.0, spare, z0, z0));
    }
    for q in parts.iter() {
        feet.push((q.0 + spare, q.1 + spare, q.2, q.3));
    }
    for (u0, u1, a, b) in feet.iter() {
        let (u0, u1) = (*u0, *u1);
        let cuts = max(1.0, ceil((u1 - u0) / 2.5)) as usize;
        for i in 0..cuts {
            let (p, q) = (lerp(u0, u1, i as f64 / cuts as f64), lerp(u0, u1, (i + 1) as f64 / cuts as f64));
            let (h0, h1) = if ramp { (lerp(*a, *b, i as f64 / cuts as f64), lerp(*a, *b, (i + 1) as f64 / cuts as f64)) } else { (*b, *b) };
            let (f0, f1) = if arches { (max(z0 - 0.5, h0 - 0.9), max(z0 - 0.5, h1 - 0.9)) } else { (z0 - 0.5, z0 - 0.5) };
            m.hexa(c.trim, [corner(p, h, f0), corner(q, h, f1), corner(q, -h, f1), corner(p, -h, f0), corner(p, h, h0 + 0.02), corner(q, h, h1 + 0.02), corner(q, -h, h1 + 0.02), corner(p, -h, h0 + 0.02)]);
        }
        line.push(lift(at(u0).0, *a));
        if ramp {
            for i in 1..12 {
                let t = i as f64 / 12.0;
                line.push(lift(at(lerp(u0, u1, t)).0, lerp(*a, *b, t)));
            }
        }
        line.push(lift(at(u1).0, *b));
    }
    // The height of the way at a distance along it.
    let high = |u: f64| -> f64 {
        for q in feet.iter() {
            if u <= q.1 {
                return lerp(q.2, q.3, limit((u - q.0) / max(q.1 - q.0, 1e-9), 0.0, 1.0));
            }
        }
        z1
    };
    let bays = max(1.0, (total / 4.2).floor()) as usize;
    for s in 0..2 {
        if !guards[s] {
            continue;
        }
        let v = if s == 0 { h - 0.15 } else { 0.15 - h };
        m.el(Kind::Railing, "stair wall");
        m.check("guard.height", 1.1, 1.067, false);
        for i in 0..bays {
            let (a, b) = (total * i as f64 / bays as f64, total * (i + 1) as f64 / bays as f64);
            let (pa, pb) = (corner(a, v, 0.0), corner(b, v, 0.0));
            let l = along(p2(pa.x, pa.y), p2(pb.x, pb.y));
            // Above the steepest part of the bay, so that it is never low.
            let (ha, hb) = (high(a + 0.01), high(b));
            let bow = max(0.0, high((a + b) / 2.0) - (ha + hb) / 2.0) + 0.2;
            let g = |u: f64, vv: f64, z: f64| l.at(u, vv, z);
            for (lo, hi, t) in [(-0.6, 0.12, 0.16), (1.02, 1.2, 0.2)] {
                m.hexa(c.trim, [g(0.0, t, ha + lo), g(l.l, t, hb + lo), g(l.l, -t, hb + lo), g(0.0, -t, ha + lo), g(0.0, t, ha + bow + hi), g(l.l, t, hb + bow + hi), g(l.l, -t, hb + bow + hi), g(0.0, -t, ha + bow + hi)]);
            }
            if c.fine {
                let k = max(1.0, (l.l / 0.8).floor()) as usize;
                for j in 0..k {
                    let u = (j as f64 + 0.5) / k as f64;
                    let zz = lerp(ha, hb, u) + bow;
                    m.block(c.trim, &l, u * l.l - 0.09, u * l.l + 0.09, -0.08, 0.08, zz, zz + 1.05);
                }
            }
            m.block(c.stone, &l, -0.24, 0.24, -0.26, 0.26, ha - 0.6, ha + bow + 1.4);
            if !arches && !ramp {
                // Blind arches in the side of the stair where it is high.
                let low = min(ha, hb) - 1.4;
                if low - z0 > 2.4 {
                    let w = min(l.l * 0.56, (low - z0) * 0.62);
                    let ln = if s == 0 { l } else { along(l.flat(l.l, 0.0), l.flat(0.0, 0.0)) };
                    pane(m, if c.night { GLOW } else { SHADE }, &ln, l.l / 2.0, 0.17, w * if c.night { 0.5 } else { 1.0 }, z0 + 0.1, (low - z0) * if c.night { 0.6 } else { 1.0 }, c.top);
                    frame(m, c.trim, &ln, l.l / 2.0, 0.15, w, z0 + 0.1, low - z0, c.top, 0.3);
                }
            }
            if arches {
                // The wall under it opens in arches where it is high enough.
                let low = min(ha, hb);
                if low - z0 > 3.2 {
                    let w = l.l - 1.2;
                    arch_bay(m, c.stone, &l, 0.0, l.l, z0 - 0.5, low - 0.6, w, low - 1.2, if low - z0 > w { Top::Round } else { Top::Segment }, -0.5, if s == 0 { 0.12 } else { -0.12 });
                    m.hexa(c.stone, [g(0.0, 0.12, low - 0.6), g(l.l, 0.12, low - 0.6), g(l.l, -0.12, low - 0.6), g(0.0, -0.12, low - 0.6), g(0.0, 0.12, ha - 0.1), g(l.l, 0.12, hb - 0.1), g(l.l, -0.12, hb - 0.1), g(0.0, -0.12, ha - 0.1)]);
                } else {
                    m.hexa(c.stone, [g(0.0, 0.12, z0 - 0.5), g(l.l, 0.12, z0 - 0.5), g(l.l, -0.12, z0 - 0.5), g(0.0, -0.12, z0 - 0.5), g(0.0, 0.12, ha), g(l.l, 0.12, hb), g(l.l, -0.12, hb), g(0.0, -0.12, ha)]);
                }
            }
        }
    }
    Leg { line, wide, ramp }
}

/// How long a way must be to climb so much.
fn needs(rise: f64, ramp: bool) -> f64 {
    let n = ceil(rise / if ramp { 0.76 } else { 0.165 });
    let each = rise / n;
    if ramp { n * each / 0.077 + (n - 1.0) * 1.53 } else { n * 0.32 + (n / (3.6 / each).floor()).floor() * 1.6 }
}

// ------------------------------------------------------------------ the rock

fn rock(m: &mut Model, l: &Land, c: &Cloth, p: &Vec<usize>) {
    let r = l.r;
    let half = r * 2.75;
    let n = if m.lod == 0 { 230 } else { 70 };
    let step = 2.0 * half / n as f64;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let (x, y) = (-half + i as f64 * step, -half + j as f64 * step);
            let (a, b) = (x + step * 0.7 * (noise(x * 0.31, y * 0.31, l.seed + 40) - 0.5), y + step * 0.7 * (noise(x * 0.31, y * 0.31, l.seed + 41) - 0.5));
            let z = l.high(a, b);
            let e = step * 0.8;
            let (dx, dy) = (l.high(a + e, b) - z, l.high(a, b + e) - z);
            let fall = root(dx * dx + dy * dy) + 0.001;
            let steep = limit(fall / e / 1.4, 0.0, 1.0);
            // Beds of hard rock stand proud of a steep face, cracks cut it.
            let bed = sin(z * 26.0 / r + noise(a * 1.4 / r, b * 1.4 / r, l.seed + 51) * 6.0);
            let joint = noise(a * 9.0 / r, b * 9.0 / r, l.seed + 53);
            let out = (bed * 0.016 + (noise(a * 14.0 / r, b * 14.0 / r, l.seed + 54) - 0.5) * 0.024 - if joint > 0.8 { (joint - 0.8) * 0.12 } else { 0.0 }) * r * steep;
            let (ox, oy) = if l.beyond(a, b) > 6.0 { (-dx / fall * out, -dy / fall * out) } else { (0.0, 0.0) };
            row.push(p3(a + ox, b + oy, z));
        }
        g.push(row);
    }
    let way = |i: usize, j: usize| -> V3 {
        let (a, b, c_, d) = (g[j][if i > 0 { i - 1 } else { 0 }], g[j][(i + 1).min(n)], g[if j > 0 { j - 1 } else { 0 }][i], g[(j + 1).min(n)][i]);
        unit(cross(sub(b, a), sub(d, c_)))
    };
    m.el(Kind::Terrain, "rock");
    let was = m.tint;
    let white = l.tiers[l.tiers.len() - 1].z * 1.05;
    for j in 0..n {
        for i in 0..n {
            let (a, b, d, e) = (g[j][i], g[j][i + 1], g[j + 1][i + 1], g[j + 1][i]);
            if max(max(a.z, b.z), max(d.z, e.z)) < l.sea - 3.0 {
                continue;
            }
            let (na, nb, nd, ne) = (way(i, j), way(i + 1, j), way(i + 1, j + 1), way(i, j + 1));
            let up = (na.z + nb.z + nd.z + ne.z) / 4.0;
            let q = noise(a.x * 0.05, a.y * 0.05, l.seed + 77);
            let mat = ground_mat(c, up, q, a.z, white);
            m.tint = rock_tint(c, mat, a, l.seed);
            if mat == c.rock && mat != Mat::Snow {
                m.tri(mat, a, b, d);
                m.tri(mat, a, d, e);
            } else {
                m.tri_n(mat, a, b, d, na, nb, nd);
                m.tri_n(mat, a, d, e, na, nd, ne);
            }
        }
    }
    m.tint = was;
    // The far country: mountains round the edge of the picture.
    m.el(Kind::Terrain, "far mountains");
    let (rows, cols) = if m.lod == 0 { (64, 480) } else { (10, 60) };
    let high = r * [0.5, 0.6, 0.8, 0.3, 1.0, 0.3][l.sort];
    let far = |i: usize, j: usize| -> V3 {
        let t = i as f64 / rows as f64;
        let a = j as f64 / cols as f64 * TAU;
        let d = r * lerp(2.62, 9.0, t * t * 0.6 + t * 0.4);
        let (x, y) = (d * cos(a), d * sin(a));
        let n = l.ridge(x * 0.42 + 800.0, y * 0.42 + 300.0) + 0.3 * (l.ridge(x * 1.3 + 90.0, y * 1.3) - 0.4);
        let front = 1.0 - 0.8 * smooth(limit(-sin(a) * 1.6 - 0.5, 0.0, 1.0));
        let gap = if [1, 2, 4].contains(&p[BELOW]) { max(0.0, noise(cos(a) * 1.9 + 3.0, sin(a) * 1.9 + 3.0, l.seed + 90) - 0.34) * 2.0 } else { 1.0 };
        let z = l.sea - 4.0 + high * front * gap * smooth(limit((t - 0.1) / 0.55, 0.0, 1.0)) * (0.1 + 1.5 * n);
        p3(x, y, if i == 0 { l.sea - 6.0 } else { z })
    };
    let mut f: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        f.push((0..cols + 1).map(|j| far(i, j % cols)).collect());
    }
    for i in 0..rows {
        for j in 0..cols {
            let (a, b, d, e) = (f[i][j], f[i + 1][j], f[i + 1][j + 1], f[i][j + 1]);
            let nn = unit(cross(sub(b, a), sub(e, a)));
            let top = max(a.z, d.z);
            if max(top, max(b.z, e.z)) < l.sea - 1.0 {
                continue;
            }
            let mat = if c.snow || top > high * 0.95 && nn.z > 0.5 { Mat::Snow } else if nn.z > 0.7 { Mat::Grass } else { Mat::Granite };
            m.tint = if mat == Mat::Grass { -50 } else if mat == Mat::Snow { -14 } else { 10 };
            m.tri(mat, a, b, d);
            m.tri(mat, a, d, e);
        }
    }
    m.tint = was;
}

fn ground_mat(c: &Cloth, up: f64, q: f64, z: f64, white: f64) -> Mat {
    if c.snow {
        // Bare ice on the steep faces and snow on everything else.
        return if up < 0.55 { if q < 0.22 { Mat::WetStone } else { Mat::Glazing } } else { Mat::Snow };
    }
    if z > white && up > 0.55 {
        return Mat::Snow;
    }
    if up > 0.7 { Mat::Grass } else if up > 0.56 && q > 0.45 { Mat::Moss } else { c.rock }
}

fn rock_tint(c: &Cloth, mat: Mat, a: V3, seed: u64) -> i8 {
    let fine = noise(a.x * 0.4, a.z * 0.5 + a.y * 0.2, seed + 78) - 0.5;
    let broad = noise(a.x * 0.05, a.y * 0.05, seed + 79) - 0.5;
    limit(match mat {
        Mat::Grass => -46.0 + 60.0 * broad,
        Mat::Moss => -20.0 + 60.0 * fine,
        Mat::Snow => -8.0 + 20.0 * broad,
        Mat::Glazing => 20.0 + 60.0 * fine,
        _ => c.rock_tint + 70.0 * broad + 46.0 * fine,
    }, -120.0, 100.0) as i8
}

/// The terraces themselves, as one skin from the lowest foot to the top.
fn skin(m: &mut Model, l: &Land, c: &Cloth, p: &Vec<usize>) {
    let was = m.tint;
    let n = l.tiers.len();
    for i in 0..n {
        let t = &l.tiers[i];
        let foot = if i == 0 { l.foot - 3.0 } else { l.tiers[i - 1].z };
        // The face: hidden behind the arches, or wild rock.
        m.el(Kind::Terrain, "terrace");
        let rows = 9;
        let inner = |k: usize| if i + 1 < n { l.tiers[i + 1].edge[k] } else { t.c };
        let face = |k: usize, j: usize| -> V3 {
            let k = k % N;
            let e = t.edge[k];
            let o = way_out(&t.edge, k);
            let w = t.wild[k];
            let u = j as f64 / rows as f64;
            let room = if i == 0 { (t.z - foot) * 0.4 } else { min(off(&l.tiers[i - 1].edge, e, true) * 0.62, (t.z - foot) * 0.75) };
            let rough = ((noise(k as f64 * 0.9, u * 4.0 + i as f64 * 7.0, l.seed + 60) - 0.5) * 4.6 + (noise(k as f64 * 0.31, u * 1.5 + i as f64 * 7.0, l.seed + 61) - 0.5) * 6.0 + (noise(k as f64 * 1.7, 5.0 + i as f64 * 7.0, l.seed + 62) - 0.5) * 4.0) * w * sin(u * PI) * min(1.0, room / 6.0);
            let plain = if j == 0 { -0.6 } else { -3.0 };
            let v = lerp(plain, -0.6 + room * (0.35 * u + 0.65 * u * u) + rough, w);
            let z = if j == 1 { lerp(t.z - 0.7, lerp(t.z, foot, u), w) } else { lerp(t.z, foot, u) };
            p3(e.x + o.x * v, e.y + o.y * v, if j == rows { foot - 0.3 } else { z })
        };
        for k in 0..N {
            for j in 0..rows {
                let (a, b, d, e) = (face(k, j + 1), face(k + 1, j + 1), face(k + 1, j), face(k, j));
                let nn = unit(cross(sub(b, a), sub(e, a)));
                let wild = t.wild[k] > 0.5;
                let mat = if !wild { c.stone } else if c.snow { if j == 0 || j + 1 == rows || (j as f64) < 5.0 * noise(k as f64 * 0.7, 3.0 + i as f64, l.seed + 63) - 1.0 { Mat::Snow } else { Mat::Glazing } } else if j == 0 { Mat::Grass } else { c.rock };
                m.tint = if wild { rock_tint(c, mat, a, l.seed) } else { c.tint };
                m.tri(mat, a, b, d);
                m.tri(mat, a, d, e);
            }
        }
        // The floor: paving at both edges, and gardens between.
        let green = match p[QUARTER] { 2 => 0.2, 1 => 0.45, _ => 0.33 };
        let wide = 5;
        for k in 0..N {
            for j in 0..wide {
                let (t0, t1) = (j as f64 / wide as f64, (j + 1) as f64 / wide as f64);
                let q = |k: usize, s: f64| { let e = face(k, 0); lift(mid(inner(k % N), p2(e.x, e.y), s), t.z) };
                let (a, b, d, e) = (q(k, t0), q(k, t1), q(k + 1, t1), q(k + 1, t0));
                let patch = noise(k as f64 * 0.075 + 40.0 * i as f64, 2.0, l.seed + 85);
                let lawn = (j > 0 && j < wide - if p[EDGE] == 1 { 2 } else { 1 } || t.wild[k] > 0.5) && patch > green && i + 1 < n;
                let mat = if c.snow { if lawn || j % 2 == 1 { Mat::Snow } else { Mat::Granite } } else if lawn { Mat::Grass } else if c.metal == Mat::Gold { Mat::Marble } else { Mat::Paving };
                m.tint = if mat == Mat::Grass { -40 } else if (k + j) % 2 == 0 { -6 } else { 4 };
                if i + 1 == n && j == 0 {
                    m.tri(mat, a, b, d);
                } else {
                    m.quad(mat, a, b, d, e);
                }
            }
        }
    }
    m.tint = was;
}

/// The walls that hold the terraces: bays of arches, and what stands on them.
fn walls(m: &mut Model, l: &Land, c: &Cloth, p: &Vec<usize>, legs: &Vec<Leg>, taken: &mut Taken, rng: &mut Rng) -> Vec<V3> {
    // The middles of the bays of the colonnades, in their order.
    let mut aisle: Vec<V3> = Vec::new();
    let sort = p[EDGE];
    for i in 0..l.tiers.len() {
        let t = &l.tiers[i];
        let z = t.z;
        let foot = if i == 0 { l.foot - 2.0 } else { l.tiers[i - 1].z };
        let all = long(&t.edge, true);
        let bay = [5.2, 6.2, 5.6, 6.4, 5.6][sort];
        let n = max(8.0, (all / bay).floor()) as usize;
        let q = even(&t.edge, n, true);
        // Whether each joint is in the open and built.
        let built = |j: usize| -> bool {
            let e = q[j % n];
            let mut k = 0;
            let mut best = 1.0e9;
            for x in 0..N {
                let d = dist2(e, t.edge[x]);
                if d < best {
                    best = d;
                    k = x;
                }
            }
            t.wild[k] < 0.5
        };
        let on: Vec<bool> = (0..n).map(|j| built(j)).collect();
        let clear: Vec<bool> = (0..n).map(|j| l.open(q[j], z)).collect();
        let near_way = |a: V2, high: bool| -> f64 {
            let mut d = 1.0e9;
            for g in legs.iter() {
                for w in g.line.iter() {
                    if high && size_of(w.z - z) < 1.3 || !high && w.z > foot - 0.5 && w.z < z + 0.5 {
                        d = min(d, dist2(p2(w.x, w.y), a) - g.wide / 2.0);
                    }
                }
            }
            d
        };
        for j in 0..n {
            let (a, b) = (q[j], q[(j + 1) % n]);
            if !clear[j] || !clear[(j + 1) % n] {
                continue;
            }
            let ln = along(a, b);
            let h = mid(a, b, 0.5);
            let gap = near_way(h, true);
            let has_way = near_way(h, false) < 1.6;
            let wall = on[j] && on[(j + 1) % n];
            let was = m.tint;
            m.tint = (c.tint as f64 + rng.range(-9.0, 9.0)) as i8;
            if wall {
                m.el(Kind::Wall, "terrace wall");
                let high = z - foot;
                // One storey of arches, or two where the wall is tall.
                let two = high > 11.0 && sort != 3;
                let split = if two { foot + high * 0.52 } else { foot };
                let mut decks = vec![(split, z)];
                if two {
                    decks.push((foot, split));
                }
                for (s, (lo, hi)) in decks.iter().enumerate() {
                    let w = min(ln.l - 1.5, (hi - lo) * 0.7);
                    let head = hi - 1.0;
                    let solid = has_way || w < 1.4 || sort == 3 && (j + i) % 3 != 0;
                    if solid {
                        m.quad(c.stone, ln.at(0.0, 0.0, *lo - 0.5), ln.at(ln.l, 0.0, *lo - 0.5), ln.at(ln.l, 0.0, *hi), ln.at(0.0, 0.0, *hi));
                    } else {
                        let deep = min(arch_rise(c.top, w), (head - lo) * 0.8);
                        let top = if deep < arch_rise(c.top, w) { Top::Segment } else { c.top };
                        arch_bay(m, c.stone, &ln, 0.0, ln.l, *lo - 0.3, *hi, w, head, top, -1.2, 0.0);
                        // Light at the back of the arch, or shade.
                        let lit = c.night && (j * 7 + i * 3 + s) % 5 < 3;
                        let was = m.tint;
                        m.tint = if lit { 0 } else { -90 };
                        pane(m, if lit { GLOW } else { c.stone }, &ln, ln.l / 2.0, -2.6, w * if lit { 0.34 } else { 1.05 }, *lo - 0.3, (head - lo) * if lit { 0.6 } else { 1.0 }, Top::Flat);
                        m.tint = was;
                        if !lit {
                            pane(m, SHADE, &ln, ln.l / 2.0, -2.5, w * 0.36, *lo, (head - lo) * 0.55, c.top);
                        }
                    }
                }
                m.el(Kind::Ornament, "pier");
                let out = if sort == 3 { 1.3 } else { 0.45 };
                m.hexa(c.trim, [
                    ln.at(-0.6, out * if sort == 3 { 2.0 } else { 1.3 }, foot - 0.5), ln.at(0.6, out * if sort == 3 { 2.0 } else { 1.3 }, foot - 0.5), ln.at(0.6, -0.2, foot - 0.5), ln.at(-0.6, -0.2, foot - 0.5),
                    ln.at(-0.6, out * 0.8, z - 0.6), ln.at(0.6, out * 0.8, z - 0.6), ln.at(0.6, -0.2, z - 0.6), ln.at(-0.6, -0.2, z - 0.6),
                ]);
                m.block(c.trim, &ln, -0.1, ln.l + 0.1, -1.4, 0.5, z - 0.75, z - 0.45);
                m.block(c.trim, &ln, -0.2, ln.l + 0.2, -1.4, 0.8, z - 0.45, z);
                if two && !has_way {
                    m.block(c.trim, &ln, -0.1, ln.l + 0.1, -0.2, 0.35, split - 0.35, split + 0.05);
                }
            }
            m.tint = was;
            // The guard, but for the place where the way arrives.
            if gap > 0.2 {
                let (u, v) = if wall { (ln.flat(0.0, 0.3), ln.flat(ln.l, 0.3)) } else { (ln.flat(0.0, -0.9), ln.flat(ln.l, -0.9)) };
                if sort == 3 {
                    battlement(m, c, ln.flat(0.0, if wall { 0.7 } else { -0.6 }), ln.flat(ln.l, if wall { 0.7 } else { -0.6 }), z);
                } else {
                    balusters(m, c, u, v, z);
                }
                if sort == 4 && !c.snow && gap > 1.0 {
                    m.el(Kind::Tree, "hanging garden");
                    m.block(c.trim, &ln, 0.4, ln.l - 0.4, -2.2, -0.9, z, z + 0.7);
                    for s in 0..4 {
                        let u = (s as f64 + 0.5) / 4.0 * ln.l;
                        let w = ln.flat(u, -1.5);
                        bush(m, lift(w, z + 0.6), rng.range(0.7, 1.2), rng);
                        // Trails that hang over the edge and down the wall.
                        let drop = rng.range(1.0, 7.0);
                        let mut d = 0.0;
                        while d < min(drop, z - foot - 1.0) {
                            bush(m, ln.at(u + rng.range(-0.4, 0.4), 0.95 + rng.range(-0.1, 0.25), z - 0.9 - d), rng.range(0.3, 0.62) * (1.1 - d / drop * 0.6), rng);
                            d += 0.62;
                        }
                    }
                }
            }
        }
        // Colonnades and balconies on the open front of the tiers.
        if sort == 1 && i + 1 < l.tiers.len() {
            let h = limit((l.tiers[i + 1].z - z) * 1.05, 6.0, 15.0);
            let deep = min(5.0, h * 0.42);
            for j in 0..n {
                let (a, b) = (j, (j + 1) % n);
                // Runs of columns with gaps between them.
                if (j / 7 + i) % 3 == 2 || !on[a] || !on[b] || !clear[a] || !clear[b] {
                    continue;
                }
                let ln = along(q[a], q[b]);
                let c0 = ln.flat(ln.l / 2.0, -1.2 - deep / 2.0);
                if !free_of(legs, c0, z, deep / 2.0 + h * 0.13 + ln.l / 2.0 + 0.6) || !within(&t.edge, ln.flat(ln.l / 2.0, -2.0 - deep)) || within(&l.tiers[i + 1].edge, ln.flat(ln.l / 2.0, -2.0 - deep)) {
                    continue;
                }
                aisle.push(lift(c0, z));
                let end = (j / 7) != ((j + 1) % n / 7) || j + 1 == n || !on[(j + 2) % n] || !clear[(j + 2) % n];
                m.el(Kind::Column, "giant order");
                for v in [-1.3, -1.3 - deep] {
                    for u in if end { vec![0.0, ln.l] } else { vec![0.0] } {
                        let w = ln.flat(u, v);
                        pillar(m, c, w.x, w.y, z, h, h * 0.13);
                        taken.spots.push((w, h * 0.13, z));
                    }
                }
                m.el(Kind::Roof, "entablature");
                let e = h * 0.13;
                for v in [-1.3, -1.3 - deep] {
                    m.block(c.trim, &ln, -0.1, ln.l + 0.1, v - h * 0.055, v + h * 0.055, z + h, z + h + e);
                }
                m.block(c.trim, &ln, -0.4, ln.l + 0.4, -1.3 - deep - h * 0.1, -1.3 + h * 0.1, z + h + e, z + h + e * 1.5);
                m.block(c.trim, &ln, -0.6, ln.l + 0.6, -1.3 - deep - h * 0.15, -1.3 + h * 0.15, z + h + e * 1.5, z + h + e * 1.8);
                if c.metal == Mat::Gold {
                    m.block(Mat::Gold, &ln, 0.0, ln.l, -1.3 + h * 0.05, -1.3 + h * 0.062, z + h + e * 0.35, z + h + e * 0.6);
                }
            }
        }
        if sort == 2 {
            let every = max(3.0, (rng.range(17.0, 26.0) / bay).floor()) as usize;
            let shift = rng.below(every);
            for j in 0..n {
                if j % every != shift || !clear[j] || !free_of(legs, q[j], z, 7.0) || near_way(q[j], false) < 5.5 {
                    continue;
                }
                let r = rng.range(3.4, 6.2);
                let o = q[j];
                m.el(Kind::Slab, "round balcony");
                let was = m.tint;
                m.tint = c.tint;
                let h = min(z - foot, r * 1.5);
                m.lathe(c.trim, o.x, o.y, &[(0.0, z - h), (r * 0.12, z - h), (r * 0.3, z - h * 0.72), (r * 0.36, z - h * 0.62), (r * 0.66, z - h * 0.32), (r * 0.72, z - h * 0.24), (r, z - 0.6), (r + 0.3, z - 0.45), (r + 0.3, z + 0.04), (0.0, z + 0.04)], if c.fine { 28 } else { 18 }, 0.0, TAU, 2);
                m.tint = was;
                let k = if c.fine { 18 } else { 12 };
                for s in 0..k {
                    let f = |s: usize| { let a = s as f64 / k as f64 * TAU; p2(o.x + r * cos(a), o.y + r * sin(a)) };
                    let (a, b) = (f(s), f(s + 1));
                    if !within(&t.edge, a) || !within(&t.edge, b) {
                        balusters(m, c, a, b, z + 0.04);
                    }
                }
                if r > 4.6 {
                    tholos(m, c, o.x, o.y, z, r * 0.42, r * 0.9, false);
                }
                taken.spots.push((o, r, z));
            }
        }
    }
    aisle
}

// ----------------------------------------------------------------- the crown

fn crown(m: &mut Model, l: &Land, c: &Cloth, p: &Vec<usize>, need: f64, rng: &mut Rng) -> (f64, f64) {
    let t = &l.tiers[l.tiers.len() - 1];
    // The largest circle that fits on the top terrace, less the walk round it.
    let r = max(7.0, off(&t.edge, t.c, true) - 5.0);
    let (x, y, z) = (t.c.x, t.c.y, t.z);
    let lift_up = limit(need - z, r * 1.5, r * [2.9, 5.0, 3.8, 2.3, 2.7, 5.0, 5.2][p[CROWN]]);
    let need = z + lift_up;
    let was = m.tint;
    m.tint = c.tint;
    let top = match p[CROWN] {
        0 => {
            // An eight-sided base, a colonnade, a drum and the great dome.
            let h = lift_up * 0.24;
            let b = r * 0.98;
            m.el(Kind::Wall, "palace");
            m.lathe(c.stone, x, y, &[(b, z - 1.0), (b, z + h), (b * 1.04, z + h), (b * 1.04, z + h + 0.6), (0.0, z + h + 0.6)], 8, PI / 8.0, TAU + PI / 8.0, 0);
            for s in 0..8 {
                let f = |s: usize, k: f64| { let a = (s as f64 + 0.5) / 8.0 * TAU; p2(x + b * k * cos(a), y + b * k * sin(a)) };
                let ln = along(f(s, 1.0), f(s + 1, 1.0));
                for e in 0..3 {
                    let u = ln.l * (e as f64 + 0.5) / 3.0;
                    let w = ln.l * 0.2;
                    pane(m, if c.night { GLOW } else { SHADE }, &ln, u, 0.05, w, z + 0.2, h * 0.8, c.top);
                    frame(m, c.trim, &ln, u, 0.0, w, z + 0.2, h * 0.8, c.top, w * 0.16);
                }
                let k = f(s, 0.94);
                stem(m, c, c.caps[0], k.x, k.y, z - 1.0, z, h * 1.25, r * 0.105, rng);
            }
            let q = r * 0.66;
            let g = lift_up * 0.2;
            let z1 = z + h + 0.6;
            m.el(Kind::Wall, "drum");
            m.lathe(c.stone, x, y, &[(q * 0.84, z1), (q * 0.84, z1 + g)], 40, 0.0, TAU, 1);
            let n = max(16.0, (TAU * q / 3.0).floor()) as usize;
            m.el(Kind::Column, "drum columns");
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                pillar(m, c, x + q * cos(a), y + q * sin(a), z1, g, g * 0.11);
                let k = q * 0.85;
                let a = a + PI / n as f64;
                let ln = along(p2(x + k * cos(a) + sin(a), y + k * sin(a) - cos(a)), p2(x + k * cos(a) - sin(a), y + k * sin(a) + cos(a)));
                pane(m, if c.night { GLOW } else { SHADE }, &ln, 1.0, 0.0, q * 1.7 / n as f64, z1 + g * 0.12, g * 0.7, c.top);
            }
            m.el(Kind::Roof, "drum cornice");
            m.lathe(c.trim, x, y, &[(q * 0.8, z1 + g), (q * 1.08, z1 + g), (q * 1.08, z1 + g * 1.08), (q * 1.14, z1 + g * 1.12), (q * 1.14, z1 + g * 1.18), (q * 0.9, z1 + g * 1.2), (q * 0.9, z1 + g * 1.36)], 48, 0.0, TAU, 2);
            let d = m.dome(c.roof, x, y, z1 + g * 1.34, q * 0.93, 0.35, 56);
            // Ribs of metal over the dome.
            m.el(Kind::Ornament, "ribs");
            for i in 0..16 {
                let a = i as f64 / 16.0 * TAU;
                for s in 0..8 {
                    let f = |s: usize| { let b = s as f64 / 8.0 * PI / 2.0; let k = q * 0.95 * cos(b) * (1.0 + 0.084 * sin(b * 2.0)); p3(x + k * cos(a), y + k * sin(a), z1 + g * 1.34 + q * 0.98 * sin(b)) };
                    m.bar(c.metal, f(s), f(s + 1), q * 0.014, q * 0.014);
                }
            }
            cap(m, c, 2, x, y, d - q * 0.06, q * 0.22)
        }
        1 => {
            // Spires in rings, lower and thinner the further out.
            let mut best = 0.0;
            for (ring, n, k, h, w) in [(0, 1, 0.0, 1.0, 0.2), (1, 5, 0.36, 0.66, 0.125), (2, 8, 0.66, 0.47, 0.1), (3, 12, 0.92, 0.3, 0.075)] {
                for i in 0..n {
                    let a = (i as f64 + 0.5 * (ring % 2) as f64) / n as f64 * TAU + 0.3;
                    let q = r * w;
                    let h = lift_up * h * if ring == 0 { 1.0 } else { rng.range(0.86, 1.1) };
                    // Shaft and cap share the height between them.
                    let shaft = max(h - q * 7.5, h * 0.45);
                    let t = stem(m, c, 4, x + r * k * cos(a), y + r * k * sin(a), z - 1.0, z, shaft, q, rng);
                    best = max(best, t);
                }
            }
            m.el(Kind::Wall, "hall between the spires");
            let h = lift_up * 0.2;
            for (k, g) in [(0.9, 0.62), (0.62, 1.0), (0.34, 1.6)] {
                m.lathe(c.stone, x, y, &[(r * k, z - 1.0), (r * k, z + h * g), (r * k * 1.05, z + h * g), (r * k * 1.05, z + h * g + 1.2), (r * k * 0.98, z + h * g + 1.2), (r * k * 0.98, z + h * g + 0.3), (0.0, z + h * g + 0.3)], 24, 0.0, TAU, 0);
                for i in 0..24 {
                    let a = (i as f64 + 0.5) / 24.0 * TAU;
                    let q = r * k * 0.996;
                    let ln = along(p2(x + q * cos(a) + sin(a), y + q * sin(a) - cos(a)), p2(x + q * cos(a) - sin(a), y + q * sin(a) + cos(a)));
                    pane(m, if c.night { GLOW } else { SHADE }, &ln, 1.0, 0.0, q * 0.12, z + h * g * 0.28, h * g * 0.6, c.top);
                }
            }
            best
        }
        2 => {
            let mut z0 = z;
            let mut best = z;
            let hs = [0.27, 0.2, 0.15];
            for s in 0..3 {
                let w = r * [1.36, 0.92, 0.56][s];
                let h = lift_up * hs[s];
                let floors = max(1.0, (h / 4.4).floor()) as usize;
                let f = m.frame;
                m.place(x, y, z0, 0.0);
                block_house(m, c, w, w, floors, h / floors as f64, 3, rng);
                m.frame = f;
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let q = r * [0.15, 0.115, 0.085][s];
                    best = max(best, stem(m, c, c.caps[1], x + a * w / 2.0, y + b * w / 2.0, z0 - 1.0, z0, h * 1.22, q, rng));
                }
                z0 += h + 0.2;
            }
            let q = r * 0.16;
            max(best, stem(m, c, c.caps[0], x, y, z0 - 1.0, z0, limit(need - z0 - q * 5.0, q * 2.0, q * 7.0), q, rng))
        }
        3 => {
            let h = lift_up * 0.46;
            for (a, k) in [(0.0, 1.0), (1.0, 1.0), (2.0, 1.0), (3.0, 1.0)] {
                let b = (a + 0.5) * PI / 2.0;
                stem(m, c, 2, x + r * k * cos(b), y + r * k * sin(b), z - 1.0, z, h * 0.6, r * 0.1, rng);
            }
            tholos(m, c, x, y, z, r * 0.78, h, true)
        }
        4 => {
            // Frames inside frames, each set back from the last, and the sky
            // through the middle.
            let h = lift_up * 0.98;
            let f = m.frame;
            m.place(x, y, z, 0.0);
            for s in 0..5 {
                let k = 1.0 - s as f64 * 0.115;
                let (w, hh) = (r * 1.25 * k, h * (1.0 - s as f64 * 0.075));
                let t = r * 0.085;
                let d = r * (0.42 - 0.06 * s as f64);
                m.el(Kind::Wall, "sky gate");
                m.cube(c.stone, -w / 2.0, -d, -1.0, -w / 2.0 + t, d, hh);
                m.cube(c.stone, w / 2.0 - t, -d, -1.0, w / 2.0, d, hh);
                m.cube(c.stone, -w / 2.0, -d, hh - t, w / 2.0, d, hh);
                m.el(Kind::Ornament, "gilding");
                for q in [-d - 0.04, d] {
                    m.cube(c.metal, -w / 2.0 + t * 0.42, q, 0.0, -w / 2.0 + t * 0.56, q + 0.04, hh - t * 0.5);
                    m.cube(c.metal, w / 2.0 - t * 0.56, q, 0.0, w / 2.0 - t * 0.42, q + 0.04, hh - t * 0.5);
                    m.cube(c.metal, -w / 2.0 + t * 0.42, q, hh - t * 0.56, w / 2.0 - t * 0.42, q + 0.04, hh - t * 0.42);
                }
            }
            if c.night {
                m.el(Kind::Ornament, "light of the gate");
                m.cube(Mat::Lamp, -r * 0.33, -0.1, 0.0, r * 0.33, 0.1, h * 0.66);
            }
            m.frame = f;
            for s in [-1.0, 1.0] {
                stem(m, c, c.caps[0], x + s * r * 0.86, y - r * 0.3, z - 1.0, z, h * 0.34, r * 0.1, rng);
            }
            z + h
        }
        5 => {
            let mut best = 0.0;
            for s in [-1.0, 1.0] {
                let q = r * 0.27;
                best = max(best, stem(m, c, c.caps[1], x + s * r * 0.6, y, z - 1.0, z, max(lift_up - q * 4.6, lift_up * 0.55), q, rng));
                for (a, b) in [(-1.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0)] {
                    stem(m, c, c.caps[0], x + s * r * 0.6 + a * r * 0.24, y + b * r * 0.24, z - 1.0, z, lift_up * 0.3, r * 0.07, rng);
                }
            }
            for k in [0.3, 0.46] {
                let zz = z + lift_up * k;
                let (a, b) = (p2(x - r * 0.4, y), p2(x + r * 0.4, y));
                let ln = along(a, b);
                m.el(Kind::Bridge, "high bridge");
                m.block(c.stone, &ln, 0.0, ln.l, -2.2, 2.2, zz - 0.8, zz);
                for v in [-2.2, 2.2] {
                    arch_bay(m, c.stone, &ln, 0.0, ln.l, zz - r * 0.3, zz - 0.8, ln.l * 0.96, zz - 1.2, Top::Segment, -v, v);
                    balusters(m, c, ln.flat(0.0, v * 0.92), ln.flat(ln.l, v * 0.92), zz);
                }
            }
            let f = m.frame;
            m.place(x, y, z, 0.0);
            block_house(m, c, r * 0.7, r * 0.8, 2, limit(lift_up * 0.09, 4.0, 7.0), if c.top == Top::Pointed { 0 } else { 1 }, rng);
            m.frame = f;
            best
        }
        _ => {
            // Three shafts, each inside the last, and a light on the point.
            let mut z0 = z;
            for (k, h) in [(0.62, 0.2), (0.42, 0.27), (0.27, 0.3)] {
                let q = r * k;
                stem(m, c, 3, x, y, z0 - 1.0, z0, lift_up * h - 1.2, q * 0.86, rng);
                z0 += lift_up * h;
            }
            for i in 0..8 {
                let a = (i as f64 + 0.5) / 8.0 * TAU;
                stem(m, c, c.caps[1], x + r * 0.86 * cos(a), y + r * 0.86 * sin(a), z - 1.0, z, lift_up * 0.16, r * 0.07, rng);
            }
            m.el(Kind::Ornament, "beacon");
            let q = r * 0.2;
            m.lathe(Mat::Lamp, x, y, &[(q * 0.6, z0), (q * 0.7, z0 + q * 2.0), (0.0, z0 + q * 2.2)], 16, 0.0, TAU, 1);
            cap(m, c, 2, x, y, z0, q)
        }
    };
    m.tint = was;
    (top, r)
}

// ------------------------------------------------------------------ the gate

/// The gate at the end of the bridge, in the present axes: the way runs along
/// +y through the middle. Returns the width that it leaves open.
fn gate(m: &mut Model, c: &Cloth, sort: usize, w: f64, h: f64, rng: &mut Rng) -> f64 {
    let was = m.tint;
    m.tint = c.tint;
    let l = along(p2(-w * 1.6, 0.0), p2(w * 1.6, 0.0));
    let mid_u = l.l / 2.0;
    match sort {
        0 | 4 => {
            m.el(Kind::Wall, "gate");
            for (v0, v1) in [(-1.6, 1.6), (1.6, -1.6)] {
                arch_bay(m, c.stone, &l, mid_u - w * 0.9, mid_u + w * 0.9, -1.0, h, w, h * 0.74, c.top, v0, v1);
            }
            m.block(c.stone, &l, mid_u - w * 0.9, mid_u + w * 0.9, -1.6, 1.6, h, h + 0.5);
            let o = Open { u: mid_u, w, sill: 0.0, head: h * 0.74, top: c.top, fill: Fill::Void };
            m.el(Kind::Ornament, "gate arch");
            m.archivolt(c.trim, p2(-w * 1.6, 0.0), p2(w * 1.6, 0.0), 0.0, &o, 1.5, 1.95, w * 0.1);
            battlement(m, c, l.flat(mid_u - w * 0.9, 1.6), l.flat(mid_u + w * 0.9, 1.6), h + 0.5);
            for s in [-1.0, 1.0] {
                stem(m, c, if sort == 4 { 4 } else { 3 }, s * w * 1.15, -0.6, -6.0, 0.0, h * 1.25, w * 0.36, rng);
            }
        }
        1 => {
            // Orders set back one behind the other, leaves of dark metal that
            // stand open, and two guards.
            m.el(Kind::Wall, "colossal door");
            for s in 0..4 {
                let k = 1.0 + 0.2 * (3 - s) as f64;
                let v = 3.4 - 1.1 * s as f64;
                arch_bay(m, c.stone, &l, mid_u - w * (0.72 * k + 0.12), mid_u + w * (0.72 * k + 0.12), -1.0, h * (1.0 + 0.08 * (3 - s) as f64), w * k, h * (0.8 + 0.066 * (3 - s) as f64), c.top, v - 1.2, v);
            }
            let ww = w * 1.6 * 0.72 + w * 0.12;
            m.block(c.stone, &l, mid_u - ww - w * 0.5, mid_u - ww, -w * 0.5, 3.6, -8.0, h * 1.32);
            m.block(c.stone, &l, mid_u + ww, mid_u + ww + w * 0.5, -w * 0.5, 3.6, -8.0, h * 1.32);
            m.block(c.trim, &l, mid_u - ww - w * 0.6, mid_u + ww + w * 0.6, -w * 0.52, 4.0, h * 1.32, h * 1.4);
            m.block(c.stone, &l, mid_u - ww, mid_u + ww, -w * 0.5, 1.0, h * 1.12, h * 1.32);
            m.block(c.stone, &l, mid_u - ww * 0.8, mid_u + ww * 0.8, -w * 0.4, 2.0, h * 1.4, h * 1.62);
            m.block(c.trim, &l, mid_u - ww * 0.86, mid_u + ww * 0.86, -w * 0.42, 2.4, h * 1.62, h * 1.68);
            for s in 0..5 {
                let u = mid_u + (s as f64 - 2.0) * ww * 0.3;
                pane(m, if c.night { GLOW } else { SHADE }, &l, u, 2.03, ww * 0.13, h * 1.44, h * 0.14, c.top);
            }
            // The great leaves stay shut, with gold set in them, and people pass
            // through a door as high as four men in their foot.
            m.el(Kind::Door, "leaves");
            let spring = h * 0.8 - arch_rise(c.top, w);
            let (dw, dh) = (w * 0.44, h * 0.24);
            for s in [-1.0, 1.0] {
                m.block(Mat::DarkMetal, &l, mid_u + if s < 0.0 { -w * 0.5 } else { dw * 0.5 }, mid_u + if s < 0.0 { -dw * 0.5 } else { w * 0.5 }, -0.9, -0.5, 0.0, dh);
            }
            m.block(Mat::DarkMetal, &l, mid_u - w * 0.5, mid_u + w * 0.5, -0.9, -0.5, dh, spring);
            pane(m, Mat::DarkMetal, &l, mid_u, -0.5, w, spring, arch_rise(c.top, w), c.top);
            m.el(Kind::Ornament, "gold in the leaves");
            let t = w * 0.018;
            let line = |m: &mut Model, a: (f64, f64), b: (f64, f64)| m.bar(Mat::Gold, l.at(mid_u + a.0 * w, -0.46, a.1), l.at(mid_u + b.0 * w, -0.46, b.1), t, 0.12);
            for s in [-1.0, 1.0] {
                line(m, (s * 0.03, dh * 1.1), (s * 0.03, h * 0.76));
                line(m, (s * 0.46, dh * 0.1), (s * 0.46, spring));
                line(m, (s * dw / w * 0.56, 0.1), (s * dw / w * 0.56, dh * 1.04));
                for i in 0..6 {
                    let z = lerp(dh * 1.15, spring * 0.96, i as f64 / 6.0);
                    let g = (spring - dh) / 6.0;
                    line(m, (s * 0.03, z + g * 0.7), (s * 0.24, z));
                    line(m, (s * 0.24, z), (s * 0.44, z + g * 0.7));
                    if i % 2 == 0 {
                        line(m, (s * 0.12, z + g * 0.8), (s * 0.36, z + g * 0.8));
                    }
                }
                line(m, (0.0, dh * 1.05), (s * dw / w * 0.56, dh * 1.05));
            }
            // Fire bowls on pillars on both sides.
            for s in [-1.0, 1.0] {
                let u = mid_u + s * (ww + w * 0.25);
                m.el(Kind::Ornament, "fire bowl");
                m.block(c.trim, &l, u - w * 0.2, u + w * 0.2, 3.6, 3.6 + w * 0.4, -3.0, h * 0.1);
                let q = l.flat(u, 3.6 + w * 0.2);
                let k = w * 0.13;
                m.lathe(c.trim, q.x, q.y, &[(k, h * 0.1), (k * 0.8, h * 0.5), (k * 1.2, h * 0.52), (k * 1.3, h * 0.55)], 10, 0.0, TAU, 0);
                m.lathe(Mat::Bronze, q.x, q.y, &[(k * 0.5, h * 0.55), (k * 1.7, h * 0.6), (k * 1.7, h * 0.615), (0.0, h * 0.6)], 16, 0.0, TAU, 2);
                m.lathe(Mat::AmberLight, q.x, q.y, &[(k * 1.2, h * 0.6), (k * 1.0, h * 0.65), (k * 0.4, h * 0.71), (0.0, h * 0.78)], 9, 0.0, TAU, 1);
            }
        }
        2 => {
            m.el(Kind::Wall, "triumphal arch");
            for (v0, v1) in [(-2.0, 2.0), (2.0, -2.0)] {
                arch_bay(m, c.stone, &l, mid_u - w * 0.75, mid_u + w * 0.75, -1.0, h, w, h * 0.78, Top::Round, v0, v1);
                for s in [-1.0, 1.0] {
                    let q = mid_u + s * w * 1.1;
                    arch_bay(m, c.stone, &l, q - w * 0.35, q + w * 0.35, -1.0, h, w * 0.42, h * 0.5, Top::Round, v0, v1);
                }
            }
            for s in [-1.0, 1.0] {
                m.block(c.stone, &l, mid_u + s * w * 1.45 - 0.05, mid_u + s * w * 1.45 + 0.05, -2.0, 2.0, -1.0, h);
            }
            m.block(c.trim, &l, mid_u - w * 1.55, mid_u + w * 1.55, -2.5, 2.5, h, h * 1.05);
            m.block(c.stone, &l, mid_u - w * 1.4, mid_u + w * 1.4, -1.9, 1.9, h * 1.05, h * 1.24);
            m.block(c.trim, &l, mid_u - w * 1.5, mid_u + w * 1.5, -2.2, 2.2, h * 1.24, h * 1.29);
            m.el(Kind::Column, "columns of the arch");
            for u in [-1.45, -0.75, 0.75, 1.45] {
                pillar(m, c, u * w, -2.7, 0.0, h, h * 0.07);
            }
        }
        _ => {
            // A ring to walk through, on a low base.
            m.el(Kind::Wall, "ring gate");
            let r = h * 0.66;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for (k, v) in [(0.74, -2.2), (1.0, -2.2), (1.0, 2.2), (0.74, 2.2), (0.74, -2.2)] {
                g.push((0..49).map(|i| { let a = i as f64 / 48.0 * TAU; p3(r * k * cos(a), v, r * 0.5 + r * k * sin(a)) }).collect());
            }
            // Wound so that the faces look out of the ring.
            g.reverse();
            m.grid(c.stone, &g, true, 2);
            m.el(Kind::Ornament, "ring");
            for v in [-2.26, 2.2] {
                let mut g: Vec<Vec<V3>> = Vec::new();
                for (k, e) in [(0.87, v), (0.93, v), (0.93, v + 0.06), (0.87, v + 0.06), (0.87, v)] {
                    g.push((0..49).map(|i| { let a = i as f64 / 48.0 * TAU; p3(r * k * cos(a), e, r * 0.5 + r * k * sin(a)) }).collect());
                }
                g.reverse();
                m.grid(if c.night { GLOW } else { c.metal }, &g, true, 2);
            }
            for s in [-1.0, 1.0] {
                stem(m, c, c.caps[0], s * r * 1.2, 0.0, -6.0, 0.0, h * 0.8, w * 0.24, rng);
            }
            m.tint = was;
            // The ring is as wide at the floor as its circle there.
            return min(w, 2.0 * root(0.74 * 0.74 - 0.5 * 0.5) * r);
        }
    }
    m.tint = was;
    w * if sort == 1 { 0.44 } else { 1.0 }
}

/// A bridge on tall arches from the bank to the gate, level at `z`.
fn bridge(m: &mut Model, l: &Land, c: &Cloth, a: V2, b: V2, z: f64, w: f64) {
    let ln = along(a, b);
    let n = max(2.0, (ln.l / 12.0 + 0.5).floor()) as usize;
    let s = ln.l / n as f64;
    let was = m.tint;
    m.tint = c.tint;
    m.el(Kind::Bridge, "bridge");
    m.block(c.trim, &ln, 0.0, ln.l, -w / 2.0, w / 2.0, z - 0.7, z);
    for i in 0..n {
        let (u0, u1) = (i as f64 * s, (i + 1) as f64 * s);
        let q = ln.flat((u0 + u1) / 2.0, 0.0);
        let low = max(l.high(q.x, q.y), l.sea) - 3.0;
        for (v0, v1) in [(-w / 2.0, w / 2.0), (w / 2.0, -w / 2.0)] {
            if z - low > 4.0 {
                let ww = s - 2.6;
                let rise = arch_rise(c.top, ww);
                let top = if z - 1.6 - rise > low + 1.0 { c.top } else { Top::Segment };
                arch_bay(m, c.stone, &ln, u0, u1, low, z - 0.7, ww, z - 1.6, top, v0, v1);
            } else {
                m.quad(c.stone, ln.at(u0, v1, low - 3.0), ln.at(u1, v1, low - 3.0), ln.at(u1, v1, z - 0.7), ln.at(u0, v1, z - 0.7));
            }
        }
    }
    for i in 0..n + 1 {
        for v in [-w / 2.0 - 0.7, w / 2.0] {
            let u = i as f64 * s;
            let q = ln.flat(u, v);
            let low = max(l.high(q.x, q.y), l.sea) - 6.0;
            m.block(c.trim, &ln, u - 1.0, u + 1.0, v, v + 0.7, low, z + 0.1);
        }
    }
    m.tint = was;
    for i in 0..n * 2 {
        let (u0, u1) = (i as f64 * s / 2.0, (i + 1) as f64 * s / 2.0);
        for v in [-w / 2.0 + 0.3, w / 2.0 - 0.3] {
            balusters(m, c, ln.flat(u0, v), ln.flat(u1, v), z);
        }
    }
    if c.night {
        m.el(Kind::Ornament, "bridge lamps");
        for i in 0..n + 1 {
            for v in [-w / 2.0 + 0.3, w / 2.0 - 0.3] {
                let q = ln.flat(i as f64 * s, v);
                m.drum(c.metal, q.x, q.y, 0.08, z + 1.2, z + 3.0, 6);
                m.lathe(Mat::Lamp, q.x, q.y, &[(0.0, z + 2.9), (0.28, z + 3.2), (0.0, z + 3.6)], 8, 0.0, TAU, 1);
            }
        }
    }
}

// ---------------------------------------------------------------- the clouds

/// A sheet of cloud: round heads on round heads, at three sizes, with gaps
/// through which the water shows.
fn clouds(m: &mut Model, l: &Land, z: f64) {
    m.el(Kind::Terrain, "clouds");
    let was = m.tint;
    let r = l.r;
    let head = |x: f64, y: f64, size: f64, k: u64| -> f64 {
        // The highest ball over this place, of those whose centres are jittered
        // about the squares round it.
        let (i, j) = ((x / size).floor(), (y / size).floor());
        let mut h: f64 = 0.0;
        for a in -1..2 {
            for b in -1..2 {
                let (u, v) = (i + a as f64, j + b as f64);
                let q = noise(u * 7.3 + 0.5, v * 7.3 + 0.5, l.seed + k);
                let c = p2((u + 0.2 + 0.6 * q) * size, (v + 0.2 + 0.6 * noise(u * 5.1 + 0.5, v * 9.7 + 0.5, l.seed + k + 1)) * size);
                let rad = size * (0.5 + 0.55 * q);
                let d = dist2(p2(x, y), c) / rad;
                if d < 1.0 {
                    h = max(h, rad * root(1.0 - d * d));
                }
            }
        }
        h
    };
    let high = |x: f64, y: f64| -> f64 {
        let far = root(x * x + y * y) / r;
        let heap = noise(x * 1.1 / r + 40.0, y * 1.1 / r + 40.0, l.seed + 100) - 0.34 + 0.07 * min(far, 5.0);
        let up = limit(heap * 3.0, 0.0, 1.0);
        let h = head(x, y, r * 0.42, 101) * 0.75 + head(x, y, r * 0.17, 103) * 0.6 + head(x, y, r * 0.07, 105) * 0.5 + head(x, y, r * 0.032, 107) * 0.4;
        z - r * 0.12 + h * (0.25 + 0.9 * up) * up - r * 0.12 * (1.0 - up)
    };
    let (rows, cols) = if m.lod == 0 { (190, 620) } else { (40, 120) };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        let t = i as f64 / rows as f64;
        let d = r * (0.8 + 1.5 * t + 6.5 * t * t * t);
        g.push((0..cols + 1).map(|j| { let a = (j % cols) as f64 / cols as f64 * TAU; p3(d * cos(a), d * sin(a), high(d * cos(a), d * sin(a))) }).collect());
    }
    let mut up: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        let (a, b) = (if i > 0 { i - 1 } else { 0 }, (i + 1).min(rows));
        up.push((0..cols + 1).map(|j| unit(cross(sub(g[b][j], g[a][j]), sub(g[i][(j + 1) % cols], g[i][(j + cols - 1) % cols])))).collect());
    }
    for i in 0..rows {
        for j in 0..cols {
            if max(g[i][j].z, g[i + 1][j + 1].z) < l.sea {
                continue;
            }
            m.tint = limit(6.0 + 14.0 * (g[i][j].z - z) / (r * 0.2), -20.0, 24.0) as i8;
            m.tri_n(Mat::Snow, g[i][j], g[i + 1][j], g[i + 1][j + 1], up[i][j], up[i + 1][j], up[i + 1][j + 1]);
            m.tri_n(Mat::Snow, g[i][j], g[i + 1][j + 1], g[i][j + 1], up[i][j], up[i + 1][j + 1], up[i][j + 1]);
        }
    }
    m.tint = was;
}

// ------------------------------------------------------------------ the city

/// The step of the outline nearest to an angle, seen from the lowest tier.
fn ahead(a: f64) -> f64 {
    a / TAU * N as f64
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    GRAMMAR.describe(m, &p);
    match p[SKY] {
        1 => m.fact("Hour", "7.5".to_string()),
        2 => m.fact("Mood", "dusk".to_string()),
        3 => m.fact("Mood", "moonlight".to_string()),
        4 => m.fact("Mood", "mist".to_string()),
        _ => {}
    }
    m.fact("Haze", format!("{}", 0.085 / (wide * 0.5)));
    if p[BELOW] != 3 {
        m.fact("Open water", "yes".to_string());
    }
    let c = cloth(&p, m.lod == 0);
    // On a large city the balusters and frames are too small to see.
    let c = Cloth { fine: c.near && wide < 340.0, ..c };
    m.place(0.0, 0.0, 0.0, 0.0);
    m.storey = 0;
    let r = wide * 0.5;
    let sea = 1.2;

    // The mass: how many tiers fit, how high each is.
    let count = max(3.0, min(floors as f64, (r * 0.8 / 9.0).floor() + 1.0)) as usize;
    let mut set = tiers(&p, r, count, rng);
    let front = -PI / 2.0 + rng.range(-0.1, 0.1);
    let kf = ahead(front + TAU);
    let steep = [1.0, 0.75, 1.15, 1.05, 1.0, 0.85][p[LAND]] * rng.range(0.9, 1.2);
    let foot = r * [0.13, 0.16, 0.2, 0.42, 0.14, 0.05][p[LAND]] + sea;
    let hold = max(6.0, min(14.0, r * 0.07));
    let mut z = foot + hold;
    let grow = rng.range(0.9, 1.15);
    for i in 0..count {
        set[i].z = z;
        let t = i as f64 / (count - 1) as f64;
        let mut up = limit(r * steep / count as f64 * lerp(1.0, grow, t), 5.0, 24.0);
        if (p[WAY] == 0 || p[WAY] == 4) && i + 1 < count {
            // A stair that goes straight at the wall needs its length in the
            // terrace before it, so the wall may only be so high.
            let k = kf as usize % N;
            let deep = dist2(set[i].edge[k], set[i + 1].edge[k]) - 3.0;
            while up > 4.0 && needs(up, false) > deep {
                up -= 0.25;
            }
        }
        z += up;
    }
    let peak = set[count - 1].z * rng.range(1.35, 1.7);
    let base = set[0].z;
    let gate_at = {
        let k = kf as usize % N;
        mid(set[0].edge[k], set[0].edge[(k + 1) % N], kf - kf.floor())
    };
    let reach = limit(r * 0.6, 36.0, 95.0);
    let shore = p2(gate_at.x + cos(front) * reach, gate_at.y + sin(front) * reach);
    let top = &set[count - 1];
    let back = top.c.y + off(&top.edge, top.c, true) * 0.55;
    let wet = match p[BELOW] { 3 => 6.0, _ => -9.0 };
    // The front of the lowest tier is built, so that the gate has a wall.
    for q in 0..N {
        let d = (q as f64 - kf + N as f64 * 1.5) % N as f64 - N as f64 * 0.5;
        if size_of(d) < N as f64 * 0.07 {
            for t in set.iter_mut() {
                t.wild[q] = 0.0;
            }
        }
    }
    let land = Land { sort: p[LAND], r, seed: rng.next() % 1_000_000, tiers: set, foot, sea, peak, back, shore, bank: base, plain: sea + wet };
    rock(m, &land, &c, &p);
    skin(m, &land, &c, &p);
    m.el(Kind::Terrain, "water");
    if p[BELOW] != 3 {
        let q = 4600.0;
        let was = m.tint;
        m.tint = if c.snow { -70 } else { 0 };
        m.quad(Mat::Water, p3(-q, -q, sea), p3(q, -q, sea), p3(q, q, sea), p3(-q, q, sea));
        m.tint = was;
    }
    if p[BELOW] == 2 {
        clouds(m, &land, sea + foot * 0.42);
    }

    // ----------------------------------------------------------- the way up
    let mut legs: Vec<Leg> = Vec::new();
    let mut taken = Taken { spots: Vec::new(), wet: Vec::new() };
    let mut route: Vec<V3> = Vec::new();
    let w0 = limit(r * 0.05, 5.0, 9.0);
    route.push(lift(shore, base));
    route.push(lift(gate_at, base));
    let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
    // Where the way stands now: how far round, on which tier.
    let mut k = kf;
    for i in 1..count {
        let t = &land.tiers[i];
        let (z0, z1) = (land.tiers[i - 1].z, t.z);
        let side = match p[WAY] { 1 | 4 => if i % 2 == 1 { hand } else { -hand }, _ => hand };
        let width = limit(r * 0.03, 2.6, 5.0);
        let straight = p[WAY] == 0 || p[WAY] == 4;
        let mut built: Vec<(Vec<V2>, f64)> = Vec::new();
        if straight {
            // From side to side, or all on one line.
            let k1 = if p[WAY] == 0 { kf } else { kf + side * rng.range(3.0, 9.0) };
            let e = {
                let q = land.on(i, k1, 1.0);
                q
            };
            let out = {
                let a = land.on(i, k1 - 1.0, 1.0);
                let b = land.on(i, k1 + 1.0, 1.0);
                let d = max(dist2(a, b), 1e-9);
                p2((b.y - a.y) / d, (a.x - b.x) / d)
            };
            let run = needs(z1 - z0, false);
            let s = p2(e.x + out.x * (run + 0.4), e.y + out.y * (run + 0.4));
            let under = &land.tiers[i - 1].edge;
            if within(under, s) && off(under, s, true) > 1.6 {
                built.push((vec![s, p2(e.x - out.x * 1.2, e.y - out.y * 1.2)], k1));
            }
        }
        if built.is_empty() {
            // Along the wall, as far out as its own width.
            let ring = grown(&t.edge, width / 2.0 + 0.5);
            let fine = even(&ring, 720, true);
            let all = long(&ring, true);
            let run = needs(z1 - z0, false) + 1.0;
            let round = needs(z1 - z0, true) + 1.0;
            let ramp = p[WAY] == 2 && round < all * 0.62;
            let run = if ramp { round } else { run };
            let want = if p[WAY] == 2 { k + hand * 4.0 } else { kf - side * run / all * N as f64 * if p[WAY] == 3 { 1.0 } else { 0.5 } };
            // Slide the flight along until it stands in the open.
            let mut best = (1.0e9, want);
            for q in 0..40 {
                let a = want + (q as f64 - 20.0) * 1.5;
                let mut bad = size_of(a - want) * 0.05;
                for s in 0..13 {
                    let kk = a + side * run / all * N as f64 * s as f64 / 12.0;
                    let j = (kk / N as f64 * 720.0).rem_euclid(720.0) as usize % 720;
                    if !land.open(fine[j], z1 + 0.5) || !within(&land.tiers[i - 1].edge, fine[j]) || off(&land.tiers[i - 1].edge, fine[j], true) < width / 2.0 {
                        bad += 1.0;
                    }
                }
                if bad < best.0 {
                    best = (bad, a);
                }
            }
            let start = best.1;
            let mut pairs = vec![(start, side)];
            if p[WAY] == 3 {
                // Its mirror image comes up to the same landing.
                pairs.push((start + 2.0 * side * run / all * N as f64, -side));
            }
            for (start, side) in pairs {
                let mut line = Vec::new();
                let mut gone = 0.0;
                let j0 = (start / N as f64 * 720.0).rem_euclid(720.0) as i64;
                let mut j = 0;
                line.push(fine[(j0 % 720) as usize]);
                while gone < run && j < 700 {
                    j += 1;
                    let q = fine[(j0 + side as i64 * j).rem_euclid(720) as usize];
                    gone += dist2(q, line[line.len() - 1]);
                    line.push(q);
                }
                built.push((line, start + side * j as f64 / 720.0 * N as f64));
            }
            legs.push(flight_of(m, &c, &built[0].0, z0, z1, width, ramp, side));
            if built.len() > 1 {
                legs.push(flight_of(m, &c, &built[1].0, z0, z1, width, false, -side));
            }
        } else {
            let wide = if p[WAY] == 0 { w0 * 1.2 } else { width * 1.3 };
            legs.push(flight(m, &c, &built[0].0, z0, z1, wide, false, true, [true, true]));
        }
        // Across the terrace below, to the foot of this flight.
        let main = legs.len() - if built.len() > 1 { 2 } else { 1 };
        let first = legs[main].line[0];
        let to = nearest(&land, i - 1, p2(first.x, first.y), k);
        across(&land, i - 1, &mut route, k, to, z0);
        for q in legs[main].line.iter() {
            route.push(*q);
        }
        let end = legs[main].line[legs[main].line.len() - 1];
        k = nearest(&land, i, p2(end.x, end.y), k);
        // From the head of the flight in over the edge.
        route.push(lift(land.on(i, k, 0.86), z1));
        // Set the start of the other of a pair on the way too.
        if built.len() > 1 {
            let q = legs[main + 1].line[0];
            let mut spur = Vec::new();
            let kk = nearest(&land, i - 1, p2(q.x, q.y), k);
            across(&land, i - 1, &mut spur, to, kk, z0);
            legs.push(Leg { line: spur, wide: 3.0, ramp: false });
        }
        // A paved landing joins the head of the flight to the terrace.
        m.el(Kind::Slab, "landing");
        let a = p2(end.x, end.y);
        let b = land.on(i, k, 0.8);
        let ln = along(a, b);
        m.block(c.trim, &ln, -legs[main].wide * 0.5, ln.l, -legs[main].wide * 0.5, legs[main].wide * 0.5, z1 - 0.5, z1 + 0.03);
    }
    let last = &land.tiers[count - 1];
    let (_, crown_r) = (0.0, max(7.0, off(&last.edge, last.c, true) - 5.0));
    let a = angle(last.edge[k.rem_euclid(N as f64) as usize % N].y - last.c.y, last.edge[k.rem_euclid(N as f64) as usize % N].x - last.c.x);
    // The door of the crown looks down the axis.
    let door = -PI / 2.0;
    let mut turn = a;
    while turn - door > PI {
        turn -= TAU;
    }
    while door - turn > PI {
        turn += TAU;
    }
    for s in 0..9 {
        let b = lerp(turn, door, s as f64 / 8.0);
        route.push(p3(last.c.x + (crown_r + 2.2) * cos(b), last.c.y + (crown_r + 2.2) * sin(b), last.z));
    }
    legs.push(Leg { line: route.iter().map(|q| *q).collect(), wide: w0 * 0.55, ramp: false });
    // Paving on the way where it crosses a terrace.
    m.el(Kind::Road, "paved way");
    for i in 1..route.len() {
        let (a, b) = (route[i - 1], route[i]);
        if size_of(a.z - b.z) < 0.001 && i > 1 {
            let ln = along(p2(a.x, a.y), p2(b.x, b.y));
            if ln.l > 0.05 {
                m.block(c.trim, &ln, -0.7, ln.l + 0.7, -w0 * 0.27, w0 * 0.27, a.z - 0.2, a.z + 0.05);
            }
        }
    }

    if c.night {
        m.el(Kind::Ornament, "lamps of the way");
        let mut run = 0.0;
        for i in 1..route.len() {
            let (a, b) = (route[i - 1], route[i]);
            run += dist2(p2(a.x, a.y), p2(b.x, b.y));
            if run > 7.0 && size_of(a.z - b.z) < 0.01 && i > 2 {
                run = 0.0;
                let ln = along(p2(a.x, a.y), p2(b.x, b.y));
                let q = ln.flat(ln.l, w0 * 0.27 + 0.4);
                m.drum(c.metal, q.x, q.y, 0.08, b.z, b.z + 2.6, 6);
                m.lathe(Mat::AmberLight, q.x, q.y, &[(0.0, b.z + 2.5), (0.34, b.z + 2.9), (0.0, b.z + 3.4)], 8, 0.0, TAU, 1);
            }
        }
    }

    // ------------------------------------------------- bridge, gate and walls
    bridge(m, &land, &c, shore, gate_at, base, w0);
    let f = m.frame;
    m.place(gate_at.x, gate_at.y, base, front + PI / 2.0);
    let gate_h = if p[GATE] == 1 { limit(r * 0.27, 16.0, 52.0) } else { limit(r * 0.17, 12.0, 34.0) };
    let clear = gate(m, &c, p[GATE], max(w0 * 0.9, gate_h * 0.36), gate_h, rng);
    m.frame = f;
    m.check("dream.gate", clear, 2.4, false);
    let aisle = walls(m, &land, &c, &p, &legs, &mut taken, rng);

    // -------------------------------------------------------------- the water
    let mut falls: Vec<(f64, f64)> = Vec::new();
    match p[WATER] {
        0 => falls.push((kf - hand * rng.range(17.0, 25.0), limit(r * 0.06, 4.0, 13.0))),
        1 => {
            for s in [-1.0, 1.0] {
                falls.push((kf + s * rng.range(16.0, 23.0), limit(r * 0.045, 3.2, 10.0)));
            }
        }
        2 => falls.push((kf - hand * rng.range(19.0, 26.0), limit(r * 0.15, 9.0, 28.0))),
        3 => falls.push((kf - hand * rng.range(15.0, 20.0), limit(r * 0.04, 3.0, 8.0))),
        4 => {
            for s in 0..9 {
                let d = 7.0 + 6.2 * (s / 2) as f64;
                falls.push((kf + if s % 2 == 0 { d } else { -d }, rng.range(1.2, 2.6)));
            }
        }
        _ => {}
    }
    let mut spouts = 0;
    for (n, (kw, w)) in falls.iter().enumerate() {
        for i in (0..count).rev() {
            if p[WATER] == 4 && (n + i) % 2 == 1 {
                continue;
            }
            let lip = land.on(i, *kw, 1.0);
            let t = &land.tiers[i];
            let q = land.on(i, *kw, 0.5);
            if !land.open(lip, t.z) || !free_of(&legs, lip, t.z, w / 2.0 + 0.6) && p[WATER] != 4 {
                continue;
            }
            let j = kw.rem_euclid(N as f64) as usize % N;
            let out = way_out(&t.edge, j);
            let low = if i == 0 { sea } else { land.tiers[i - 1].z + 0.45 };
            // Where a flight climbs the wall below, water would fall on it.
            let below = p2(lip.x + out.x * 3.0, lip.y + out.y * 3.0);
            if !free_under(&legs, below, low, t.z, w / 2.0 + 1.0) {
                continue;
            }
            if p[WATER] != 4 {
                m.el(Kind::Terrain, "channel");
                let ln = along(q, p2(lip.x + out.x * 0.9, lip.y + out.y * 0.9));
                if i + 1 == count || i + 1 < count && dist2(q, lip) > 1.0 {
                    m.block(Mat::Water, &ln, 0.0, ln.l, -w / 2.0, w / 2.0, t.z - 0.2, t.z + 0.04);
                    if p[WATER] == 3 || i + 1 == count || *w > 3.0 {
                        let rr = min(max(w * 0.75, 2.2), dist2(q, lip) * 0.8);
                        if taken.spots.iter().all(|s| size_of(s.2 - t.z) > 1.0 || dist2(s.0, q) > s.1 + rr + 0.6) && free_of(&legs, q, t.z, rr + 1.2) && i + 1 < count {
                            pool(m, &c, q.x, q.y, t.z, rr);
                            taken.spots.push((q, rr + 0.6, t.z));
                        }
                    }
                }
                for s in 0..4 {
                    taken.wet.push((mid(q, lip, s as f64 / 3.0), w / 2.0 + 0.5, t.z));
                }
            } else {
                m.el(Kind::Ornament, "spout");
                let ln = along(p2(lip.x - out.x * 0.5, lip.y - out.y * 0.5), p2(lip.x + out.x * 1.2, lip.y + out.y * 1.2));
                m.block(c.trim, &ln, 0.0, ln.l, -w / 2.0 - 0.3, w / 2.0 + 0.3, t.z - 1.7, t.z - 1.2);
            }
            let hgt = if p[WATER] == 4 { t.z - 1.2 } else { t.z };
            let from = p2(lip.x + out.x * 1.0, lip.y + out.y * 1.0);
            let mut low = low;
            if i == 0 {
                let e = p2(lip.x + out.x * 5.0, lip.y + out.y * 5.0);
                low = max(sea, land.high(e.x, e.y));
            }
            sheet(m, from, out, *w, hgt, low, land.seed + (n * 31 + i) as u64);
            spouts += 1;
            if i > 0 && p[WATER] != 4 {
                // The pool that takes it.
                let e = p2(from.x + out.x * 2.4, from.y + out.y * 2.4);
                let rr = max(2.0, w * 0.62);
                if within(&land.tiers[i - 1].edge, p2(e.x + out.x * rr, e.y + out.y * rr)) && free_of(&legs, e, land.tiers[i - 1].z, rr + 1.2) {
                    pool(m, &c, e.x, e.y, land.tiers[i - 1].z, rr);
                    taken.spots.push((e, rr + 0.6, land.tiers[i - 1].z));
                }
            } else if i == 0 && p[BELOW] != 2 {
                // On down the wild slope as one stream, to the water below.
                m.el(Kind::Terrain, "stream");
                let mut line = vec![p3(from.x + out.x * 2.0, from.y + out.y * 2.0, low + 0.3)];
                for s in 1..90 {
                    let last = line[line.len() - 1];
                    // It runs to the lowest side, but not back to the wall.
                    let mut best = (1.0e9, last);
                    for q in 0..9 {
                        let b = angle(out.y, out.x) + (q as f64 - 4.0) * 0.26;
                        let e = p2(last.x + cos(b) * 2.6, last.y + sin(b) * 2.6);
                        let h = land.high(e.x, e.y) + 0.35 * size_of(q as f64 - 4.0) * 0.4;
                        if h < best.0 {
                            best = (h, p3(e.x, e.y, max(sea, min(last.z, land.high(e.x, e.y) + 0.7))));
                        }
                    }
                    line.push(best.1);
                    if best.1.z <= sea + 0.05 && s > 3 {
                        break;
                    }
                }
                let cols = 7;
                let row = |j: usize, u: usize| -> V3 {
                    let (a, b) = (line[if j > 0 { j - 1 } else { 0 }], line[(j + 1).min(line.len() - 1)]);
                    let g = along(p2(a.x, a.y), p2(b.x, b.y));
                    let v = (u as f64 / cols as f64 - 0.5) * w * 1.1;
                    let e = 0.5 * (noise(j as f64 * 0.8, u as f64 * 0.9, land.seed + 91) - 0.5);
                    p3(line[j].x + g.dy * v, line[j].y - g.dx * v, line[j].z + e + 1.3 - 0.8 * (v / w) * (v / w))
                };
                let was = m.tint;
                for j in 0..line.len() - 1 {
                    for u in 0..cols {
                        let n = noise(j as f64 * 0.35, u as f64 * 1.3, land.seed + 92);
                        m.tint = (-50.0 + 110.0 * n) as i8;
                        let flat = size_of(line[j].z - line[j + 1].z) < 0.25;
                        let mat = if flat && n < 0.6 { Mat::Water } else { Mat::Snow };
                        m.quad(mat, row(j, u), row(j + 1, u), row(j + 1, u + 1), row(j, u + 1));
                        m.quad(mat, row(j, u + 1), row(j + 1, u + 1), row(j + 1, u), row(j, u));
                    }
                }
                m.tint = was;
            }
        }
    }

    // -------------------------------------------------- what stands on the tiers
    let whole = land.tiers[count - 1].z - base;
    // The crown is built first, and nothing else may rise near its top, so
    // the skyline has one highest point.
    let top_z = land.tiers[count - 1].z;
    let (top, _) = crown(m, &land, &c, &p, top_z + whole * rng.range(0.6, 0.9) + r * 0.12, rng);
    let roof_line = base + (top - base) / 1.16;
    let mut tallest = 0.0;
    // Where a tier is built up, and where it is garden: 0 to 1.
    let busy = |i: usize, k: f64| -> f64 {
        let a = k / N as f64 * TAU;
        noise(cos(a) * 1.6 + 9.0 + 0.4 * i as f64, sin(a) * 1.6 + 9.0, land.seed + 200)
    };
    for i in 0..count {
        let t = &land.tiers[i];
        let e = i as f64 / (count - 1) as f64;
        let foot = if i == 0 { land.foot - 4.0 } else { land.tiers[i - 1].z - 1.0 };
        let all = long(&t.edge, true);
        // Towers on the line of the wall, by the space they keep.
        let (gap, tw, th) = match p[TOWER] {
            0 => (36.0, 1.0, 1.0),
            1 => (48.0, 0.9, 1.1),
            2 => (20.0, 0.66, 1.35),
            3 => (32.0, 0.8 + 0.3 * e, 0.6 + 1.3 * e),
            _ => (95.0, 1.7, 1.75),
        };
        let gap = gap * 0.7 * limit(r / 150.0, 0.5, 1.6);
        let n = max(3.0, (all / gap + 0.5).floor()) as usize;
        let shift = rng.unit();
        for j in 0..n {
            let kk = (j as f64 + shift + rng.range(-0.12, 0.12)) / n as f64 * N as f64;
            let pair = if p[TOWER] == 1 { vec![-1.0, 1.0] } else { vec![0.0] };
            for s in pair {
                let kt = kk + s * tw * limit(r * 0.021, 1.6, 4.6) * 2.6 / all * N as f64;
                let rr = tw * limit(r * 0.021, 1.6, 4.6) * lerp(0.7, 1.4, rng.unit() * rng.unit() + 0.3 * busy(i, kt));
                let at = land.on(i, kt, 1.0);
                if !land.open(at, t.z + 2.0) || !taken.free(at, t.z, rr * 1.4) || !free_of(&legs, at, t.z, rr * 1.5 + 0.6) || !free_under(&legs, at, foot, t.z, rr * 1.5 + 0.4) {
                    continue;
                }
                let town = busy(i, kk);
                // Towers gather where the houses are; the gardens have few.
                if town < 0.5 && rng.chance(0.75) {
                    continue;
                }
                let h = th * limit(whole / count as f64, 6.0, 18.0) * lerp(0.6, 1.25, e) * lerp(0.7, 1.7, rng.unit() * rng.unit() + 0.25 * town);
                let h = min(h, roof_line - t.z - rr * 8.0);
                if h < rr * 2.2 {
                    continue;
                }
                let sort = c.caps[if rng.chance(0.68) { 0 } else { 1 + rng.below(2) }];
                let top = stem(m, &c, sort, at.x, at.y, foot, t.z, h, rr, rng);
                tallest = max(tallest, top);
                taken.spots.push((at, rr * 1.35, t.z));
            }
        }
        if i + 1 == count {
            break;
        }
        // The chief building of the tier stands beside the axis, and rises
        // past the terrace behind it, so the masses climb as one.
        for s in 0..9 {
            let kk = kf + [0.0, 3.0, -3.0, 6.0, -6.0, 9.0, -9.0, 13.0, -13.0][s];
            let (a, b) = (land.on(i, kk, 0.0), land.on(i, kk, 1.0));
            let deep = dist2(a, b);
            let size = min(deep - 5.6, r * 0.21);
            if size < 7.0 {
                break;
            }
            let at = mid(a, b, (size * 0.5 + 0.6) / deep);
            if !land.open(at, t.z) || !taken.free(at, t.z, size * 0.62) || !free_of(&legs, at, t.z, size * 0.62 + 0.4) {
                continue;
            }
            let step = land.tiers[i + 1].z - t.z;
            let face = angle(b.y - a.y, b.x - a.x) + PI / 2.0;
            let up = min(step * rng.range(0.9, 1.3), roof_line - t.z - size * 1.4);
            if up < 2.0 {
                break;
            }
            let f = m.frame;
            m.place(at.x, at.y, t.z, face);
                        let q = if (i + p[QUARTER]) % 3 == 2 && c.top == Top::Round {
                m.frame = f;
                tholos(m, &c, at.x, at.y, t.z, size * 0.46, max(up * 0.8, 5.0), true) - t.z
            } else {
                // A broad hall with tall arches, and a smaller one on its back.
                let (lo, hi) = (max(up * 0.62, 5.0), max(up * 0.5, 4.6));
                let fl = max(1.0, (lo / 7.5 + 0.4).floor());
                block_house(m, &c, size, size * 0.86, fl as usize, lo / fl, if c.top == Top::Round { 2 } else { 3 }, rng);
                for (sx, sy, k) in [(-1.0, -1.0, 1.25), (1.0, -1.0, 1.25), (-1.0, 1.0, 1.7), (1.0, 1.0, 1.7)] {
                    stem(m, &c, c.caps[0], sx * size * 0.5, sy * size * 0.43, -2.0, 0.0, lo * k, size * if sy < 0.0 { 0.09 } else { 0.075 }, rng);
                }
                let g = m.frame;
                m.frame = Frame { x: g.x - 0.1 * size * g.s, y: g.y + 0.1 * size * g.c, z: g.z + lo + 0.2, c: g.c, s: g.s };
                let fh = max(1.0, (hi / 6.5 + 0.4).floor());
                let q = lo + 0.2 + block_house(m, &c, size * 0.64, size * 0.56, fh as usize, hi / fh, match c.top { Top::Round => 1, _ => if p[KIT] == 0 { 0 } else { 3 } }, rng);
                m.frame = f;
                q
            };
            tallest = max(tallest, t.z + q);
            taken.spots.push((at, size * 0.6, t.z));
            break;
        }
        // Houses along the back of the terrace, wall to wall in the towns and
        // far apart in the gardens.
        let room = 12.5 * limit(r / 150.0, 0.7, 1.5);
        let ring: Vec<V2> = (0..N).map(|q| land.on(i, q as f64, 0.5)).collect();
        let all = long(&ring, true);
        let n = max(3.0, (all / room).floor()) as usize;
        let shift = rng.unit();
        for j in 0..n {
            let kk = (j as f64 + shift) / n as f64 * N as f64;
            let (a, b) = (land.on(i, kk, 0.0), land.on(i, kk, 1.0));
            let deep = dist2(a, b);
            let town = busy(i, kk);
            if town < 0.44 && j % 3 != 0 {
                continue;
            }
            let sort = match p[QUARTER] { 0 => if rng.chance(0.4) { 0 } else { 1 }, 1 => if rng.chance(0.8) { 1 } else { 0 }, 2 => if rng.chance(0.45) { 3 } else { 4 }, 3 => if rng.chance(0.4) { 2 } else { 1 }, _ => [0, 1, 1, 2, 3][rng.below(5)] };
            let size = min(deep - 6.0, room * 0.92) * rng.range(0.78, 1.0);
            if size < 3.4 || sort == 4 {
                continue;
            }
            // It stands to the back of the terrace, and looks out.
            let at = mid(a, b, (size / 2.0 + 0.7) / deep + rng.range(0.0, 0.05));
            let half = size * 0.56;
            if !land.open(at, t.z) || !taken.free(at, t.z, half) || !free_of(&legs, at, t.z, half + 0.5) {
                continue;
            }
            let face = angle(b.y - a.y, b.x - a.x) + PI / 2.0;
            let fh = rng.range(4.0, 4.8);
            let most = max(1.0, (min((land.tiers[i + 1].z - t.z) * rng.range(0.5, 1.7), roof_line - t.z - size) / fh).floor());
            let top = match sort {
                0 | 1 => {
                    let f = m.frame;
                    m.place(at.x, at.y, t.z, face);
                    let (w, d) = if sort == 1 { (size, size * 0.78) } else { (size * 0.86, size * 0.86) };
                    let fl = if sort == 1 { limit(most, 1.0, 6.0) } else { limit(most, 1.0, 3.0) } as usize;
                    let roof = if sort == 0 && c.top == Top::Round { 1 } else if c.top == Top::Round { [2, 0, 1][rng.below(3)] } else { [0, 3, 0][rng.below(3)] };
                    let q = block_house(m, &c, w, d, fl, fh, roof, rng);
                    m.frame = f;
                    t.z + q
                }
                2 => tholos(m, &c, at.x, at.y, t.z, size * 0.44, size * rng.range(0.5, 0.75), true),
                _ => tholos(m, &c, at.x, at.y, t.z, min(size * 0.3, 3.2), min(size * 0.45, 4.6), false),
            };
            tallest = max(tallest, top);
            taken.spots.push((at, half, t.z));
        }
    }

    // ------------------------------------------------------------ the planting
    let leaves = m.leaves;
    m.leaves = if m.lod > 0 { 24 } else if c.fine { 90 } else { 52 };
    if !c.snow {
        for i in 0..count - 1 {
            let t = &land.tiers[i];
            let n = (long(&t.edge, true) / if p[QUARTER] == 2 { 3.6 } else { 6.0 }) as usize;
            for _ in 0..if m.lod == 0 { n * 2 } else { n / 6 } {
                let kk = rng.range(0.0, N as f64);
                if busy(i, kk) > 0.5 && rng.chance(0.6) {
                    continue;
                }
                let wild = t.wild[kk as usize % N] > 0.5;
                let s = if wild { rng.range(0.3, 0.97) } else { rng.range(0.25, 0.75) };
                let at = land.on(i, kk, s);
                if land.open(at, t.z) && taken.free(at, t.z, 1.2) && free_of(&legs, at, t.z, 1.2) {
                    let sort = if p[KIT] == 0 || rng.chance(0.3) { 1 } else if p[KIT] == 2 && rng.chance(0.4) { 2 } else { 0 };
                    m.tree(at.x, at.y, t.z, rng.range(4.0, 9.0), sort, rng);
                    taken.spots.push((at, 1.4, t.z));
                }
            }
            // What grows on the wild rock: small trees at the head and the
            // foot of it, and bushes between.
            m.leaves = if m.lod == 0 { 44 } else { 12 };
            for q in 0..N {
                if t.wild[q] > 0.5 && land.open(t.edge[q], t.z) {
                    let o = way_out(&t.edge, q);
                    let low = if i == 0 { land.foot } else { land.tiers[i - 1].z };
                    for s in 0..if m.lod == 0 { 4 } else { 1 } {
                        let u = rng.unit();
                        let v = -1.0 + (0.35 * u + 0.65 * u * u) * min((t.z - low) * 0.75, 14.0) * 0.9;
                        let side = rng.range(-2.0, 2.0);
                        let at = p3(t.edge[q].x + o.x * v - o.y * side, t.edge[q].y + o.y * v + o.x * side, lerp(t.z, low, u) - 0.3);
                        if !free_of(&legs, p2(at.x, at.y), at.z, 2.0) || !free_under(&legs, p2(at.x, at.y), low, t.z, 2.0) {
                            continue;
                        }
                        if s < 3 {
                            m.tree(at.x, at.y, at.z, rng.range(3.0, 6.5), if p[KIT] == 0 && s == 0 { 1 } else { 0 }, rng);
                        } else {
                            m.el(Kind::Tree, "bushes");
                            bush(m, at, rng.range(0.6, 1.3), rng);
                        }
                    }
                }
            }
            m.leaves = if m.lod > 0 { 24 } else if c.fine { 90 } else { 52 };
        }
    }
    // A wood on the slopes.
    m.leaves = if m.lod > 0 { 16 } else if c.fine { 42 } else { 30 };
    let most = if m.lod == 0 { if c.snow { 200 } else { 1300 } } else { 90 };
    let mut n = 0;
    for _ in 0..9000 {
        if n >= most {
            break;
        }
        let d = r * (0.9 + 1.7 * rng.unit() * rng.unit());
        let a = rng.range(0.0, TAU);
        let (x, y) = (d * cos(a), d * sin(a));
        if land.beyond(x, y) < 4.0 {
            continue;
        }
        let z = land.high(x, y);
        let slope = size_of(land.high(x + 2.5, y) - z) + size_of(land.high(x, y + 2.5) - z);
        if z < sea + 0.8 || slope > 3.6 || dist2(p2(x, y), shore) < r * 0.09 || off(&vec![shore, gate_at], p2(x, y), false) < w0 * 0.9 {
            continue;
        }
        if noise(x * 4.0 / r, y * 4.0 / r, land.seed + 5) < 0.3 {
            continue;
        }
        let near = d < r * 1.6;
        m.tree(x, y, z - 0.3, rng.range(6.0, 13.0) * if near { 1.0 } else { 1.25 }, if c.snow || p[KIT] == 0 || z > top_z || rng.chance(0.4) { 1 } else { 0 }, rng);
        n += 1;
    }
    m.leaves = leaves;

    // ------------------------------------------------ what the city is held to
    for i in 1..count {
        let (a, b) = (&land.tiers[i - 1], &land.tiers[i]);
        let mut inside = 1.0;
        for q in b.edge.iter() {
            if !within(&a.edge, *q) {
                inside = 0.0;
            }
        }
        m.check("dream.inside", inside, 1.0, false);
        m.check("dream.shrink", plane(&b.edge) / plane(&a.edge), 0.97, true);
    }
    m.check("dream.crown", (top - base) / max(tallest - base, 1.0), 1.1, false);
    // The way is walked from the bridge to the door: no step in it may be
    // higher than a riser, no part may be missing, and nothing may stand on it.
    let mut good = 0.0;
    for i in 1..route.len() {
        let (a, b) = (route[i - 1], route[i]);
        let d = dist2(p2(a.x, a.y), p2(b.x, b.y));
        let up = size_of(b.z - a.z);
        let whole = d < reach + 1.0 && (up < 0.18 || up / max(d, 1e-9) < 0.08334);
        let mut clear = true;
        for s in taken.spots.iter() {
            if size_of(s.2 - b.z) < 1.0 && dist2(s.0, p2(b.x, b.y)) < s.1 + 0.46 {
                clear = false;
            }
        }
        if whole && clear {
            good += 1.0;
        } else {
            m.fact("Way broken at", format!("height {} m: {}", (b.z - base) as i64, if clear { format!("{} up in {} cm", (up * 100.0) as i64, (d * 100.0) as i64) } else { "something stands on it".to_string() }));
        }
    }
    m.check("dream.way", good / (route.len() - 1) as f64, 1.0, false);
    m.fact("Way", format!("{} m from the bridge to the crown, {} m up", walk(&route) as i64, (top_z - base) as i64));
    // A place to stand, and where to look: down the longest straight run of a
    // colonnade, or else along the open edge of a terrace.
    let i = count / 3;
    let k = kf - hand * 14.0;
    let (mut e, mut a) = (lift(land.on(i, k, 0.9), land.tiers[i].z), lift(land.on(i, k - hand * 8.0, 1.12), land.tiers[i].z));
    for j in 0..aisle.len() {
        if j + 4 < aisle.len() && aisle[j].z == aisle[j + 4].z && dist2(p2(aisle[j].x, aisle[j].y), p2(aisle[j + 4].x, aisle[j + 4].y)) > 20.0 && aisle[j].y < land.tiers[0].c.y {
            e = aisle[j];
            a = aisle[j + 4];
            break;
        }
    }
    m.fact("Lookout", format!("{},{},{},{},{},{}", e.x, e.y, e.z + 1.8, a.x, a.y, a.z + 2.4));
    m.fact("Tiers built", format!("{}", count));
    m.fact("Falls", format!("{}", spouts));
    m.fact("Rooms", "The city is drawn from outside; its rooms are not planned".to_string());
    // Walls were drawn as scenery and are no plan of rooms.
    m.plan.clear();
    let hold = land.tiers[0].edge.iter().fold([1.0e9, 1.0e9, -1.0e9, -1.0e9], |b: [f64; 4], q| [min(b[0], q.x), min(b[1], q.y), max(b[2], q.x), max(b[3], q.y)]);
    m.focus = Some([hold[0] * 0.96, hold[1] * 0.96, sea, hold[2] * 0.96, hold[3] * 0.96, top]);
    top
}

fn walk(l: &Vec<V3>) -> f64 {
    let mut s = 0.0;
    for i in 1..l.len() {
        s += len(sub(l[i], l[i - 1]));
    }
    s
}
fn plane(l: &Vec<V2>) -> f64 {
    let mut s = 0.0;
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        s += (a.x * b.y - b.x * a.y) / 2.0;
    }
    s
}

/// A flight along a wall: the guard is on the open side only.
fn flight_of(m: &mut Model, c: &Cloth, path: &Vec<V2>, z0: f64, z1: f64, wide: f64, ramp: bool, side: f64) -> Leg {
    // Going round with the outline, the open side is on the right.
    flight(m, c, path, z0, z1, wide, ramp, false, [side > 0.0, side < 0.0])
}

/// How far round a terrace a point is, near a guess.
fn nearest(l: &Land, i: usize, p: V2, guess: f64) -> f64 {
    let mut best = (1.0e9, guess);
    for q in 0..N * 2 {
        let k = q as f64 / 2.0;
        for t in [0.3, 1.0] {
            let d = dist2(l.on(i, k, t), p);
            if d < best.0 {
                best = (d, k);
            }
        }
    }
    let mut k = best.1;
    while k - guess > N as f64 / 2.0 {
        k -= N as f64;
    }
    while guess - k > N as f64 / 2.0 {
        k += N as f64;
    }
    k
}

/// The way along a terrace from one place round it to another.
fn across(l: &Land, i: usize, route: &mut Vec<V3>, from: f64, to: f64, z: f64) {
    let n = max(2.0, ceil(size_of(to - from))) as usize;
    for s in 0..n + 1 {
        let t = s as f64 / n as f64;
        route.push(lift(l.on(i, lerp(from, to, t), 0.62), z));
    }
}

/// Whether a circle at this height keeps clear of every way.
fn free_of(legs: &Vec<Leg>, p: V2, z: f64, r: f64) -> bool {
    legs.iter().all(|g| g.line.is_empty() || {
        let l: Vec<V2> = g.line.iter().filter(|q| size_of(q.z - z) < 3.0).map(|q| p2(q.x, q.y)).collect();
        l.len() < 2 || off(&l, p, false) > r + g.wide / 2.0
    })
}
/// The same for a flight that climbs somewhere between two heights.
fn free_under(legs: &Vec<Leg>, p: V2, lo: f64, hi: f64, r: f64) -> bool {
    legs.iter().all(|g| g.line.iter().all(|q| q.z < lo + 0.3 || q.z > hi - 0.3 || dist2(p2(q.x, q.y), p) > r + g.wide / 2.0))
}
