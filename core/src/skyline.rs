//! Skyscrapers of the kind that stand in Shenzhen and Beijing, and five
//! further families drawn from reference pictures.
//!
//! A tower here is not a box. It is a choice from eight families, each of
//! which reads a real building as a rule rather than as a shape to copy:
//!
//! * the plan family, which says what one floor is: a superellipse, a
//!   rounded triangle, a petal, a stadium, a bundle of tubes, a split pair;
//! * the silhouette curve, which says how wide that plan is at each height:
//!   a vase with a waist and a flared lip, entasis, a plain taper, setbacks;
//! * the twist, which turns the floors while the core stands still;
//! * the shaft family, which says what the tall part is made of: a plain
//!   shaft, a service spine with capsules clipped to it, a sculpted shell
//!   with light lines, a shaft that branches into roots at the ground,
//!   an armoured one of faceted plates, or linked concrete shafts carrying
//!   glass boxes over planted terraces;
//! * the structure, which switches on by threshold: outriggers above a
//!   slenderness, mega columns above a height, belt trusses at each zone;
//! * the skin, a unitised curtain wall of real panel sizes, with spandrels,
//!   fins whose depth answers to which way the face looks, and lit joints;
//! * the crown, fourteen of them, each grown out of the shaft's own lines;
//! * the foot, which says how the tower meets the ground.
//!
//! Above that sits the programme: parking and a metro concourse below,
//! retail and a lobby in the podium, then offices, refuge floors, sky
//! lobbies, hotel, homes and an observatory, in a stack whose thresholds
//! come from the rules, not from taste.

use crate::frame::{self, Grid, Plate};
use crate::furnish::{furnish, Look, Room};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, way, BAY};

/// How a single floor is shaped.
pub const PLANS: [&str; 10] = [
    "superellipse", "squircle", "rounded square", "rounded triangle", "petal",
    "stadium", "bundle", "split", "lens", "chamfered",
];

/// How wide that plan is at each height.
pub const CURVES: [&str; 10] = [
    "vase", "entasis", "taper", "needle", "flare",
    "setbacks", "waist", "bamboo", "shoulder", "barrel",
];

pub const TWISTS: [&str; 5] = ["none", "slow", "full", "settle", "return"];

/// What the tall part is made of.
pub const SHAFTS: [&str; 6] = ["plain", "capsules", "sculpted", "rooted", "armoured", "terraced"];

/// The structure that carries it.
pub const BONES: [&str; 6] = [
    "core and outriggers", "mega frame", "diagrid", "bundled tube",
    "converging columns", "exoskeleton fins",
];

pub const SKINS: [&str; 6] = [
    "unitised flush", "deep fins", "spandrel bands", "shingled", "double skin", "faceted plate",
];

/// Each crown grows out of a line the shaft already has.
pub const CROWNS: [&str; 14] = [
    "taper to a prism", "columns meeting at a point", "flared lip", "fins past the roof",
    "folded petals", "lantern", "spire from the core", "open frame",
    "stepped tiers", "sloped cut", "arched gate", "twisted blade",
    "sky garden ring", "mast field",
];

/// How the tower meets the ground.
pub const FEET: [&str; 6] = ["plinth", "flared", "roots", "splayed legs", "terraced steps", "platform"];

/// The mix of uses stacked up the building.
pub const STACKS: [&str; 5] = ["offices", "offices and hotel", "offices and homes", "homes", "mixed"];

// ------------------------------------------------------------ small helpers

/// Distance from nought, without the standard library.
pub fn far(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

/// Does this point stand inside the outline, and `edge` clear of every side?
pub fn held(p: &Vec<V2>, q: V2, edge: f64) -> bool {
    let n = p.len();
    if n < 3 {
        return false;
    }
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let long = dx * dx + dy * dy;
        let t = if long < 1.0e-9 { 0.0 } else { limit(((q.x - a.x) * dx + (q.y - a.y) * dy) / long, 0.0, 1.0) };
        let (ax, ay) = (a.x + dx * t - q.x, a.y + dy * t - q.y);
        if ax * ax + ay * ay < edge * edge {
            return false;
        }
    }
    odd
}

/// The largest rectangle about a centre, of a given shape, that stands
/// inside an outline with a little clear of its edge. Rooms may not reach
/// past the floor they stand on, so every room on a floor is held in here.
pub fn boxed(p: &Vec<V2>, c: V2, aspect: f64, edge: f64) -> V2 {
    let (mut lo, mut hi) = (0.0, 0.0);
    for q in p.iter() {
        hi = max(hi, dist2(*q, c));
    }
    for _ in 0..16 {
        let mid = (lo + hi) / 2.0;
        let (x, y) = (mid * aspect, mid);
        let mut fits = true;
        for k in 0..4 {
            let q = p2(c.x + if k < 2 { -x } else { x }, c.y + if k % 2 == 0 { -y } else { y });
            fits = fits && held(p, q, edge);
        }
        if fits {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    p2(lo * aspect, lo)
}

/// The floor outside a rectangular core, as a slab with a soffit.
pub fn ring_deck(m: &mut Model, top: Mat, p: &Vec<V2>, core: [f64; 4], z0: f64, z1: f64) {
    let n = p.len();
    let (mx, my) = ((core[0] + core[2]) / 2.0, (core[1] + core[3]) / 2.0);
    let (cx, cy) = (max(core[2] - mx, 0.1), max(core[3] - my, 0.1));
    let hit = |q: V2| -> V2 {
        let (dx, dy) = (q.x - mx, q.y - my);
        let k = max(far(dx) / cx, far(dy) / cy);
        if k < 1.0 {
            q
        } else {
            p2(mx + dx / k, my + dy / k)
        }
    };
    let corners = [p2(-cx, -cy), p2(cx, -cy), p2(cx, cy), p2(-cx, cy)];
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let mut cuts = vec![0.0, 1.0];
        for c in corners.iter() {
            let (ax, ay) = (a.x - mx, a.y - my);
            let (bx, by) = (b.x - mx, b.y - my);
            let den = (bx - ax) * c.y - (by - ay) * c.x;
            if den > 1e-9 || den < -1e-9 {
                let t = (ay * c.x - ax * c.y) / den;
                let q = p2(lerp(ax, bx, t), lerp(ay, by, t));
                if t > 1e-6 && t < 1.0 - 1e-6 && q.x * c.x + q.y * c.y > 0.0 {
                    cuts.push(t);
                }
            }
        }
        for i in 1..cuts.len() {
            let mut j = i;
            while j > 0 && cuts[j - 1] > cuts[j] {
                cuts.swap(j - 1, j);
                j -= 1;
            }
        }
        for k in 0..cuts.len() - 1 {
            let e = |t: f64| p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
            let (u, v) = (e(cuts[k]), e(cuts[k + 1]));
            let (hu, hv) = (hit(u), hit(v));
            let at = |q: V2, z: f64| p3(q.x, q.y, z);
            m.quad(top, at(u, z1), at(v, z1), at(hv, z1), at(hu, z1));
            m.quad(Mat::Concrete, at(hu, z0), at(hv, z0), at(v, z0), at(u, z0));
            m.quad(Mat::Concrete, at(u, z0), at(v, z0), at(v, z1), at(u, z1));
        }
    }
}

// -------------------------------------------------------------- the design

/// Every choice that makes one tower unlike the next.
#[derive(Clone)]
pub struct Design {
    pub plan: usize,
    pub curve: usize,
    pub twist: usize,
    pub shaft: usize,
    pub bone: usize,
    pub skin: usize,
    pub crown: usize,
    pub foot: usize,
    pub stack: usize,
    /// Dials that move slowly: see `k` below for what each one is.
    pub k: [f64; 20],
    pub floors: usize,
    /// Half the width of the plan at the foot of the shaft.
    pub half: f64,
    pub seed: u64,
}

/// What each dial means.
pub const K_ROUND: usize = 0; // how square a superellipse is, 0 circle to 2 nearly square
pub const K_ASPECT: usize = 1; // depth over width of the plan
pub const K_WAIST: usize = 2; // narrowest share of the foot width
pub const K_AT: usize = 3; // the height, as a share, where the waist sits
pub const K_CROWNW: usize = 4; // the width at the top as a share of the foot
pub const K_TURN: usize = 5; // the whole turn in radians
pub const K_LOBE: usize = 6; // how deep a petal or chamfer cuts
pub const K_PANEL: usize = 7; // width of one facade panel
pub const K_SPAND: usize = 8; // height of the spandrel
pub const K_FIN: usize = 9; // depth of a fin on the sunniest face
pub const K_SPLIT: usize = 10; // width of the slot in a split plan
pub const K_PODIUM: usize = 11; // podium floors
pub const K_LEGS: usize = 12; // how far the legs of a splayed foot reach out
pub const K_POD: usize = 13; // length of one capsule
pub const K_LIGHT: usize = 14; // how strong the lit joints are
pub const K_TERR: usize = 15; // how far a terrace steps back
pub const K_GREEN: usize = 16; // how much planting
pub const K_SIDES: usize = 17; // sides of a rounded polygon
pub const K_SETB: usize = 18; // how often the setbacks fall
pub const K_BATT: usize = 19; // batter of a sculpted shell

impl Design {
    /// A tower drawn from the families, with every dial in its own range.
    pub fn pick(rng: &mut Rng, floors: usize, half: f64) -> Design {
        let mut k = [0.0f64; 20];
        let plan = rng.below(PLANS.len());
        let curve = rng.below(CURVES.len());
        k[K_ROUND] = rng.range(0.15, 1.9);
        k[K_ASPECT] = rng.range(0.62, 1.0);
        k[K_WAIST] = rng.range(0.60, 0.86);
        k[K_AT] = rng.range(0.55, 0.82);
        k[K_CROWNW] = rng.range(0.52, 0.98);
        k[K_TURN] = rng.range(0.0, 2.1);
        k[K_LOBE] = rng.range(0.06, 0.26);
        k[K_PANEL] = rng.range(1.2, 1.8);
        k[K_SPAND] = rng.range(0.9, 1.25);
        k[K_FIN] = rng.range(0.18, 0.72);
        k[K_SPLIT] = rng.range(4.0, 11.0);
        k[K_PODIUM] = rng.range(2.0, 5.49);
        k[K_LEGS] = rng.range(0.1, 0.42);
        k[K_POD] = rng.range(11.0, 16.0);
        k[K_LIGHT] = rng.range(0.0, 1.0);
        k[K_TERR] = rng.range(1.6, 4.5);
        k[K_GREEN] = rng.range(0.0, 1.0);
        k[K_SIDES] = rng.range(3.0, 8.49);
        k[K_SETB] = rng.range(8.0, 18.0);
        k[K_BATT] = rng.range(0.0, 0.035);
        Design {
            plan,
            curve,
            twist: rng.below(TWISTS.len()),
            shaft: if rng.chance(0.62) { 0 } else { 1 + rng.below(SHAFTS.len() - 1) },
            bone: rng.below(BONES.len()),
            skin: rng.below(SKINS.len()),
            crown: rng.below(CROWNS.len()),
            foot: rng.below(FEET.len()),
            stack: rng.below(STACKS.len()),
            k,
            floors,
            half,
            seed: rng.next(),
        }
    }

    /// One line that says what this tower is.
    pub fn describe(&self) -> String {
        format!(
            "{} plan on a {} curve, {} twist, {} shaft, {}, {} skin, {} crown, {} foot, {}",
            PLANS[self.plan], CURVES[self.curve], TWISTS[self.twist], SHAFTS[self.shaft],
            BONES[self.bone], SKINS[self.skin], CROWNS[self.crown], FEET[self.foot], STACKS[self.stack]
        )
    }
}

// ------------------------------------------------------------- the geometry

/// A superellipse radius at an angle, with half sides a and b. `round` runs
/// from nought, a true ellipse, through one, a soft square, to two, a
/// rectangle with eased corners.
pub fn supell(a: f64, b: f64, round: f64, ang: f64) -> f64 {
    let c = far(cos(ang) / max(a, 1e-6));
    let s = far(sin(ang) / max(b, 1e-6));
    let n2 = root(c * c + s * s);
    let (q, p) = (c * c, s * s);
    let n4 = root(root(q * q + p * p));
    let (q2, p2_) = (q * q, p * p);
    let n8 = root(root(root(q2 * q2 + p2_ * p2_)));
    let d = if round < 1.0 { lerp(n2, n4, round) } else { lerp(n4, n8, limit(round - 1.0, 0.0, 1.0)) };
    1.0 / max(d, 1e-9)
}

/// A rounded polygon: the circle of a radius pulled in towards flat sides.
pub fn rounded(sides: f64, soft: f64, ang: f64) -> f64 {
    let n = max(sides, 3.0);
    let step = TAU / n;
    let mut a = ang;
    while a < 0.0 {
        a += TAU;
    }
    let i = (a / step) as i64 as f64;
    let off = a - step * i;
    let u = off / step - 0.5;
    // A flat side is a cosine away; soft eases it back towards the circle.
    let flat = cos(step / 2.0) / max(cos(u * step), 1e-6);
    lerp(flat, 1.0, limit(soft, 0.0, 1.0))
}

/// How the plan is shaped, the curve it follows and how it turns, all held
/// together so that any floor can be asked for at any height.
pub struct Shape {
    pub d: Design,
    /// Floor to floor of each storey, in order, and the level of its floor.
    pub levels: Vec<(f64, f64)>,
    pub top: f64,
}

impl Shape {
    /// The half width of the plan at a share of the height.
    pub fn wide(&self, t: f64) -> f64 {
        let k = &self.d.k;
        let (waist, at, crown) = (k[K_WAIST], k[K_AT], k[K_CROWNW]);
        match self.d.curve {
            // Wide foot, a waist, then a flared lip, after the way the
            // plan of China Zun narrows to about three quarters at four
            // fifths of its height and widens again to the crown.
            0 => {
                if t < at {
                    lerp(1.0, waist, smooth(t / max(at, 1e-6)))
                } else {
                    lerp(waist, crown, smooth((t - at) / max(1.0 - at, 1e-6)))
                }
            }
            // Entasis: a swell low down, then a slow narrowing.
            1 => 1.0 + 0.055 * sin(PI * t) - (1.0 - waist) * t * t,
            // A plain taper to the crown width.
            2 => lerp(1.0, crown, t),
            // A needle: most of the loss in the top third.
            3 => lerp(1.0, crown * 0.55, smooth(limit((t - 0.45) / 0.55, 0.0, 1.0))),
            // A flare: narrow foot opening upwards.
            4 => lerp(waist, 1.0, smooth(t)),
            // Setbacks that fall every so many storeys.
            5 => {
                let n = max(k[K_SETB], 6.0);
                let steps = ceil(self.d.floors as f64 / n);
                let i = ceil(t * self.d.floors as f64 / n);
                lerp(1.0, crown, limit(i / max(steps, 1.0), 0.0, 1.0))
            }
            // A tight waist held long, as the two turned ellipses of a
            // television tower give at about a third of their height.
            6 => {
                let u = limit((t - 0.1) / 0.3, 0.0, 1.0);
                let v = limit((t - 0.4) / 0.6, 0.0, 1.0);
                lerp(1.0, waist, smooth(u)) * lerp(1.0, crown / max(waist, 0.2), smooth(v))
            }
            // Bamboo: a straight shaft that steps in at each joint.
            7 => {
                let joints = 5.0;
                let i = ceil(t * joints);
                lerp(1.0, crown, limit(i / joints, 0.0, 1.0)) * (1.0 + 0.012 * sin(t * joints * TAU))
            }
            // A shoulder: full width to the shoulder, then a quick step in.
            8 => {
                if t < at {
                    1.0
                } else {
                    lerp(1.0, crown, smooth((t - at) / max(1.0 - at, 1e-6)))
                }
            }
            // A barrel: widest in the middle.
            _ => lerp(waist, 1.0, smooth(1.0 - far(t * 2.0 - 1.0))),
        }
    }

    /// How far the floors have turned at a share of the height. The core
    /// never turns: only the plate around it does.
    pub fn turn(&self, t: f64) -> f64 {
        let a = self.d.k[K_TURN];
        match self.d.twist {
            0 => 0.0,
            1 => a * 0.35 * t,
            2 => a * t,
            3 => a * smooth(t),
            _ => a * sin(PI * t),
        }
    }

    /// The plan outline at a share of the height, as a ring of points.
    pub fn ring(&self, t: f64, segs: usize) -> Vec<V2> {
        let k = &self.d.k;
        let half = self.d.half * self.wide(t);
        let a = half;
        let b = half * k[K_ASPECT];
        let turn = self.turn(t);
        let n = max(segs as f64, 12.0) as usize;
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let ang = TAU * i as f64 / n as f64;
            let q = ang - turn;
            let r = match self.d.plan {
                0 => supell(a, b, k[K_ROUND], q),
                1 => supell(a, b, 1.0, q),
                2 => supell(a, b, 1.75, q),
                // A rounded polygon, as the plan of a tapering supertall:
                // a triangle with eased corners softens as it rises.
                3 => {
                    let sides = max(k[K_SIDES], 3.0) as i64 as f64;
                    supell(a, b, 0.0, q) * rounded(sides, 0.26 + 0.22 * t, q)
                }
                // Petals: lobes round a round core.
                4 => supell(a, b, 0.4, q) * (1.0 - k[K_LOBE] * (0.5 + 0.5 * cos(max(k[K_SIDES], 3.0) as i64 as f64 * q))),
                // A stadium: two half circles joined by straight sides.
                5 => {
                    let e = max(a - b, 0.0);
                    let c = cos(q);
                    let s = sin(q);
                    far(e * c) + root(max(b * b - e * e * s * s, 0.0))
                }
                // A bundle of tubes: the outline of several squares.
                6 => {
                    let lobes = 4.0;
                    let w = 1.0 - 0.14 * (0.5 + 0.5 * cos(lobes * q + PI / 4.0));
                    supell(a, b, 1.6, q) * w
                }
                // A split pair: the outline of one half, moved outwards.
                7 => supell(a - k[K_SPLIT] / 2.0, b, k[K_ROUND], q) + k[K_SPLIT] / 2.0 * far(cos(q)),
                // A lens: two arcs meeting at points.
                8 => supell(a, b * 0.72, 0.1, q),
                // Chamfered corners.
                _ => supell(a, b, 1.8, q) * (1.0 - k[K_LOBE] * 0.5 * (0.5 + 0.5 * cos(4.0 * q + PI))),
            };
            let r = max(r, 1.5);
            out.push(p2(r * cos(ang), r * sin(ang)));
        }
        out
    }

    /// The outline of the floor of a storey, and of its ceiling.
    pub fn plate(&self, f: usize, segs: usize) -> Vec<V2> {
        let t = if self.top < 1e-6 { 0.0 } else { self.levels[f].0 / self.top };
        self.ring(limit(t, 0.0, 1.0), segs)
    }
}

// ------------------------------------------------------------ the programme

#[derive(Clone, Copy, PartialEq)]
pub enum Job {
    Garage,
    Metro,
    Retail,
    Lobby,
    Office,
    SkyLobby,
    Refuge,
    Hotel,
    Homes,
    Observatory,
}

impl Job {
    /// Floor to floor, in metres, that this use asks for.
    pub fn rise(self) -> f64 {
        match self {
            Job::Garage => 3.3,
            Job::Metro => 4.6,
            Job::Retail => 5.2,
            Job::Lobby => 12.0,
            Job::Office => 4.0,
            Job::SkyLobby => 7.2,
            Job::Refuge => 4.6,
            Job::Hotel => 3.5,
            Job::Homes => 3.2,
            Job::Observatory => 6.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Job::Garage => "parking",
            Job::Metro => "metro concourse",
            Job::Retail => "retail",
            Job::Lobby => "lobby",
            Job::Office => "offices",
            Job::SkyLobby => "sky lobby",
            Job::Refuge => "refuge and plant",
            Job::Hotel => "hotel",
            Job::Homes => "homes",
            Job::Observatory => "observatory",
        }
    }
    /// Live load in kN per m2, from the common office and home values.
    pub fn load(self) -> f64 {
        match self {
            Job::Garage => 2.5,
            Job::Metro | Job::Retail | Job::Lobby | Job::SkyLobby => 4.8,
            Job::Office => 2.4,
            Job::Refuge => 5.0,
            Job::Hotel | Job::Homes => 2.0,
            Job::Observatory => 4.0,
        }
    }
}

/// One storey of the building.
#[derive(Clone, Copy)]
pub struct Level {
    pub job: Job,
    /// The level of its floor, from the street.
    pub z: f64,
    pub h: f64,
}

/// The whole stack, from the deepest basement to the observatory.
///
/// Refuge floors are set by GB 50016: the first one no more than 50 m above
/// the ground that the fire service reaches, and no more than 50 m between
/// any two. The stack therefore cannot be written out by hand: it has to be
/// grown storey by storey, watching that height.
pub fn stack(d: &Design, rng: &mut Rng, deep: bool) -> Vec<Level> {
    let mut out: Vec<Level> = Vec::new();
    let basements = if deep { 2 } else { 0 };
    let mut z = 0.0;
    for i in 0..basements {
        let job = if i == 0 { Job::Metro } else { Job::Garage };
        z -= job.rise();
        out.push(Level { job, z, h: job.rise() });
    }
    out.reverse();
    let mut z = 0.0;
    // The podium: a lobby at the street, shops above it.
    let podium = max(d.k[K_PODIUM], 1.0) as usize;
    out.push(Level { job: Job::Lobby, z, h: Job::Lobby.rise() });
    z += Job::Lobby.rise();
    for _ in 1..podium {
        out.push(Level { job: Job::Retail, z, h: Job::Retail.rise() });
        z += Job::Retail.rise();
    }
    // The tower. Which use follows which comes from the stack family: the
    // heaviest floor plate at the bottom, the lightest and most private at
    // the top, as every mixed tower is arranged.
    let n = d.floors;
    let (office_to, hotel_to) = match d.stack {
        0 => (n, n),
        1 => (n * 62 / 100, n),
        2 => (n * 58 / 100, n * 58 / 100),
        3 => (0, 0),
        _ => (n * 45 / 100, n * 72 / 100),
    };
    let mut refuge_at = 0.0;
    let mut since_lobby = 0usize;
    // Whether this is a high building at all is decided on the height it
    // really reaches from the street, podium and all, not on floor count.
    let tall = z + n as f64 * 3.2 > 100.0;
    let mut i = 0usize;
    while i < n {
        let plain = if i < office_to {
            Job::Office
        } else if i < hotel_to {
            Job::Hotel
        } else {
            Job::Homes
        };
        // A sky lobby where the lifts change over, which a tower needs once
        // it is deeper than one bank of cars can serve.
        let job = if n > 40 && since_lobby >= 34 && i + 3 < n { Job::SkyLobby } else { plain };
        // A refuge floor where the next storey would carry anybody more
        // than fifty metres above the last place of refuge. This is asked
        // before the storey is placed, whatever that storey would be, so
        // that no tall storey can carry the stack over the bound.
        if tall && z + job.rise() > refuge_at + 50.0 && i + 2 < n {
            out.push(Level { job: Job::Refuge, z, h: Job::Refuge.rise() });
            refuge_at = z;
            z += Job::Refuge.rise();
            since_lobby += 1;
            i += 1;
            continue;
        }
        out.push(Level { job, z, h: job.rise() });
        z += job.rise();
        since_lobby = if job == Job::SkyLobby { 0 } else { since_lobby + 1 };
        i += 1;
    }
    // An observatory where the plan has narrowed enough to be worth one.
    if n > 45 || rng.chance(0.3) {
        if tall && z + Job::Observatory.rise() > refuge_at + 50.0 {
            out.push(Level { job: Job::Refuge, z, h: Job::Refuge.rise() });
            z += Job::Refuge.rise();
        }
        out.push(Level { job: Job::Observatory, z, h: Job::Observatory.rise() });
    }
    out
}

// ----------------------------------------------------------------- the core

/// The core: lifts in banks, two exit stairs, a bay of toilets behind.
pub struct Core {
    pub cw: f64,
    pub cd: f64,
    pub gx: usize,
    pub gy: usize,
    pub lifts: usize,
    pub shaft: f64,
    pub pass: f64,
    pub sw: f64,
    pub group: f64,
    pub cd1: f64,
}

pub const SW: f64 = 1.25;
pub const PASS: f64 = 1.8;
pub const CAR: f64 = 2.33;
pub const CD1: f64 = 6.6;

/// How large a core this floor area needs. One lift to four thousand square
/// metres is the teaching figure; the stairs and the lift hall set the rest.
pub fn core_for(floors: usize, half: f64, aspect: f64, gross_each: f64) -> Core {
    let shaft = 2.0 * SW + 0.16 + 0.24;
    let group = 4.0 * CAR;
    let (mut gx, mut gy) = (1usize, 1usize);
    let (mut cw, mut cd, mut lifts) = (0.0, 0.0, 0usize);
    for _ in 0..14 {
        cw = gx as f64 * group + 2.0 * PASS + 2.0 * shaft;
        cd = gy as f64 * CD1;
        lifts = max(2.0, ceil(gross_each * floors as f64 / 4181.0)) as usize;
        let groups = (lifts + 7) / 8;
        if groups <= gx * gy {
            break;
        }
        if gy <= gx {
            gy += 1;
        } else {
            gx += 1;
        }
    }
    if lifts > gx * gy * 8 {
        lifts = gx * gy * 8;
    }
    let _ = (half, aspect);
    Core { cw, cd: cd + BAY, gx, gy, lifts, shaft, pass: PASS, sw: SW, group, cd1: CD1 }
}

// ----------------------------------------------------------------- the skin

/// How much sun a face takes, from nought on the north east to one on the
/// south west. South is towards less y, west towards less x. Shading is
/// worth its depth only where the sun reaches, so the fins answer to this.
pub fn sunny(nx: f64, ny: f64) -> f64 {
    max(0.0, -(0.62 * nx + 0.78 * ny))
}

/// A unitised curtain wall between two outlines: a spandrel of real height,
/// vision glass above it, a transom, mullions and fins that deepen on the
/// sunny faces, with a lit joint where the design asks for one.
pub fn clad(m: &mut Model, d: &Design, lo: &Vec<V2>, hi: &Vec<V2>, z0: f64, z1: f64, job: Job, fine: bool) {
    let n = lo.len();
    if n < 3 || n != hi.len() {
        return;
    }
    let h = max(z1 - z0, 0.5);
    let spand = limit(d.k[K_SPAND], 0.6, h * 0.45);
    let vs = spand / h;
    let glass = match job {
        Job::Refuge => Mat::Titanium,
        Job::Garage | Job::Metro => Mat::Concrete,
        _ => Mat::Glazing,
    };
    let band = match d.skin {
        3 => Mat::Titanium,
        5 => Mat::Titanium,
        _ => Mat::DarkMetal,
    };
    let at = |i: usize, v: f64| -> V3 {
        let (a, b) = (lo[i], hi[i]);
        p3(lerp(a.x, b.x, v), lerp(a.y, b.y, v), lerp(z0, z1, v))
    };
    m.el(Kind::CurtainWall, "curtain wall");
    for i in 0..n {
        let j = (i + 1) % n;
        // The spandrel, the glass above it, and the shadow gap at the head.
        m.quad(band, at(i, 0.0), at(j, 0.0), at(j, vs), at(i, vs));
        m.quad(glass, at(i, vs), at(j, vs), at(j, 0.94), at(i, 0.94));
        m.quad(band, at(i, 0.94), at(j, 0.94), at(j, 1.0), at(i, 1.0));
    }
    if m.lod > 0 {
        return;
    }
    // The outside of the floor is a wall in the plan, glass most of the way.
    // Without it the rooms of the storey would stand in the open air as far
    // as any check on the plan can tell.
    for i in 0..n {
        let j = (i + 1) % n;
        m.line(if i % 3 == 1 { 0 } else { 1 }, lo[i], lo[j], 0.12);
    }
    // Mullions, fins and the lit joint stand on the lower outline, which is
    // where the unit is fixed to the floor.
    let every = match d.skin {
        1 => 1,
        4 => 3,
        _ => 2,
    };
    let lit = d.k[K_LIGHT] > 0.55 && (job == Job::Lobby || job == Job::SkyLobby || job == Job::Refuge || fine);
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b) = (lo[i], lo[j]);
        let l = along(a, b);
        if l.l < 0.05 {
            continue;
        }
        let (nx, ny) = (l.dy, -l.dx);
        let sun = sunny(nx, ny);
        if fine {
            m.el(Kind::Ornament, "mullion");
            m.block(Mat::Titanium, &l, 0.0, 0.07, -0.02, 0.09, z0, z1);
        }
        if i % every == 0 && d.skin != 0 {
            let deep = d.k[K_FIN] * (0.42 + 0.58 * sun) * if d.skin == 1 { 1.6 } else { 1.0 };
            if deep > 0.1 {
                m.el(Kind::Ornament, "fin");
                m.block(Mat::Titanium, &l, 0.0, 0.08, 0.0, deep, z0 + 0.1, z1 - 0.05);
            }
        }
        if lit {
            m.el(Kind::Ornament, "lit joint");
            m.block(Mat::Lamp, &l, 0.1, l.l - 0.1, 0.02, 0.07, z0 + spand - 0.12, z0 + spand - 0.04);
        }
        // A faceted skin folds each panel out of the plane, so the light
        // breaks across the face instead of sliding over it.
        if d.skin == 5 && i % 2 == 0 {
            m.el(Kind::Ornament, "facet");
            let mid = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            let out = p2(mid.x + nx * 0.35, mid.y + ny * 0.35);
            m.quad(Mat::Titanium, p3(a.x, a.y, z0), p3(out.x, out.y, (z0 + z1) / 2.0), p3(b.x, b.y, z1), p3(a.x, a.y, z1));
        }
    }
}

// ------------------------------------------------------------ the structure

/// Which rules the height and the slenderness switch on.
pub struct Switches {
    pub slender: f64,
    pub outriggers: bool,
    pub mega: bool,
    pub damper: bool,
    pub belt: bool,
    pub double_deck: bool,
}

pub fn switches(total: f64, half: f64, floors: usize) -> Switches {
    let slender = total / max(half * 2.0, 1.0);
    Switches {
        slender,
        // Above a slenderness of five a tower is ruled by how much it moves,
        // not by whether it stands, so it gets outriggers.
        outriggers: slender > 5.0,
        mega: total > 250.0,
        damper: total > 200.0,
        belt: total > 180.0,
        double_deck: floors > 60,
    }
}

/// Mega columns, belt trusses, outriggers and bracing, each switched on by
/// the threshold it belongs to and drawn over the whole shaft at once.
pub fn bones(m: &mut Model, sh: &Shape, core: &Core, sw: &Switches, zones: &Vec<f64>) {
    let d = &sh.d;
    let top = sh.top;
    if top < 1.0 {
        return;
    }
    let segs = 8usize;
    let big = match d.bone {
        1 => 8,
        3 => 8,
        4 => 20,
        5 => 16,
        _ => 0,
    };
    if big > 0 && (sw.mega || d.bone == 4 || d.bone == 5) {
        m.el(Kind::Column, "mega column");
        // Each column follows the outline, so it leans in with the waist and
        // out with the crown. They narrow as the load they carry falls away,
        // the way the legs of a lattice tower do: two metres at the foot to
        // a little over one at the head.
        let steps = max(16.0, top / 8.0) as usize;
        for c in 0..big {
            let ang = TAU * (c as f64 + 0.5) / big as f64;
            let mut was = p2(0.0, 0.0);
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let ring = sh.ring(t, 48);
                let i = ((ang + sh.turn(t)) / TAU * 48.0 + 480.0) as usize % 48;
                let q = ring[i];
                if s > 0 {
                    m.storey = max(0.0, lerp(0.0, m.storeys.len() as f64 - 1.0, t)) as i32;
                    let w = lerp(2.0, 1.1, t);
                    let w = if d.bone == 4 || d.bone == 5 { w * 0.45 } else { w };
                    m.bar(Mat::Concrete, p3(was.x, was.y, lerp(0.0, top, (s - 1) as f64 / steps as f64)), p3(q.x, q.y, lerp(0.0, top, t)), w, w);
                }
                was = q;
            }
        }
    }
    if d.bone == 2 {
        // A diagrid: each cross spans four storeys of the face.
        m.el(Kind::Beam, "diagrid");
        let steps = max(6.0, top / 18.0) as usize;
        for s in 0..steps {
            let (t0, t1) = (s as f64 / steps as f64, (s + 1) as f64 / steps as f64);
            let (r0, r1) = (sh.ring(t0, 24), sh.ring(t1, 24));
            let (z0, z1) = (t0 * top, t1 * top);
            for i in 0..24 {
                let j = (i + 1) % 24;
                let k = (i + 2) % 24;
                m.bar(Mat::Steel, p3(r0[i].x, r0[i].y, z0), p3(r1[k].x, r1[k].y, z1), 0.6, 0.6);
                m.bar(Mat::Steel, p3(r0[k].x, r0[k].y, z0), p3(r1[i].x, r1[i].y, z1), 0.6, 0.6);
                let _ = j;
            }
        }
    }
    // A belt truss rings the tower at every refuge floor, and where the
    // tower is slender enough to need them the outriggers reach from the
    // core out to the columns in the same plane.
    for z in zones.iter() {
        let t = limit(z / top, 0.0, 1.0);
        let ring = sh.ring(t, segs);
        if sw.belt {
            m.el(Kind::Beam, "belt truss");
            for i in 0..segs {
                let j = (i + 1) % segs;
                m.bar(Mat::Steel, p3(ring[i].x, ring[i].y, z + 0.4), p3(ring[j].x, ring[j].y, z + 0.4), 0.7, 1.1);
                m.bar(Mat::Steel, p3(ring[i].x, ring[i].y, z + 0.4), p3(ring[j].x, ring[j].y, z + 3.6), 0.4, 0.4);
            }
        }
        if sw.outriggers {
            m.el(Kind::Beam, "outrigger");
            let (cx, cy) = (core.cw / 2.0, core.cd / 2.0);
            for i in 0..4 {
                let c = p2(if i < 2 { -cx } else { cx }, if i % 2 == 0 { -cy } else { cy });
                let q = ring[(i * segs / 4 + segs / 8) % segs];
                m.bar(Mat::Steel, p3(c.x, c.y, z + 0.4), p3(q.x, q.y, z + 0.4), 0.8, 1.4);
                m.bar(Mat::Steel, p3(c.x, c.y, z + 3.6), p3(q.x, q.y, z + 0.4), 0.5, 0.5);
            }
        }
    }
}

// --------------------------------------------------------------- the crowns

/// A ring of points closed back on itself, ready for `grid`.
fn loop_of(r: &Vec<V2>, z: f64, k: f64, lift: f64) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::with_capacity(r.len() + 1);
    for q in r.iter() {
        out.push(p3(q.x * k, q.y * k, z + lift));
    }
    out.push(p3(r[0].x * k, r[0].y * k, z + lift));
    out
}

/// The crown. Every one of the fourteen grows out of a line the shaft
/// already has: its outline, its columns, its fins or its core. None of
/// them is a hat dropped on a box.
pub fn crown(m: &mut Model, sh: &Shape, core: &Core, rng: &mut Rng) -> f64 {
    let d = &sh.d;
    let top = sh.top - 0.3;
    let ring = sh.ring(1.0, 40);
    let n = ring.len();
    let wide = d.half * sh.wide(1.0);
    let mut head;
    m.el(Kind::Roof, "crown");
    match d.crown {
        // The plate narrows quickly to a flat prism, the way a tapering
        // supertall finishes its own taper rather than stopping.
        0 => {
            let tall = lerp(14.0, 34.0, rng.unit());
            let rows = 10;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..=rows {
                let v = i as f64 / rows as f64;
                g.push(loop_of(&ring, top, lerp(1.0, 0.24, smooth(v)), tall * v));
            }
            m.grid(Mat::Glazing, &g, true, 1);
            head = top + tall;
            let cap: Vec<V2> = ring.iter().map(|q| p2(q.x * 0.24, q.y * 0.24)).collect();
            m.cap(Mat::Titanium, &cap, head, true);
        }
        // The external columns leave the face and meet at one point, which
        // is how a tower with many slender outside columns ends.
        1 => {
            let tall = lerp(22.0, 46.0, rng.unit());
            let big = 16;
            for c in 0..big {
                let i = c * n / big;
                let q = ring[i];
                m.el(Kind::Column, "crown column");
                let steps = 8;
                for s in 0..steps {
                    let (t0, t1) = (s as f64 / steps as f64, (s + 1) as f64 / steps as f64);
                    let k0 = 1.0 - smooth(t0);
                    let k1 = 1.0 - smooth(t1);
                    m.bar(Mat::Titanium, p3(q.x * k0, q.y * k0, top + tall * t0), p3(q.x * k1, q.y * k1, top + tall * t1), lerp(1.0, 0.3, t0), lerp(1.0, 0.3, t0));
                }
            }
            head = top + tall;
        }
        // A flared lip: the vase opens at the very top and is finished with
        // a deep rim that throws a shadow on the glass below.
        2 => {
            let tall = lerp(10.0, 20.0, rng.unit());
            let rows = 8;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..=rows {
                let v = i as f64 / rows as f64;
                g.push(loop_of(&ring, top, lerp(1.0, 1.22, smooth(v)), tall * v));
            }
            m.grid(Mat::Glazing, &g, true, 1);
            let lip: Vec<V2> = ring.iter().map(|q| p2(q.x * 1.22, q.y * 1.22)).collect();
            let inner: Vec<V2> = ring.iter().map(|q| p2(q.x * 1.05, q.y * 1.05)).collect();
            m.grid(Mat::Titanium, &vec![loop_of(&lip, top + tall, 1.0, 0.0), loop_of(&lip, top + tall, 1.0, 2.2), loop_of(&inner, top + tall, 1.0, 2.2)], true, 1);
            head = top + tall + 2.2;
        }
        // The fins of the skin run past the roof and taper away, so the
        // crown is the same lines the face has had all the way up.
        3 => {
            let tall = lerp(12.0, 26.0, rng.unit());
            m.cap(Mat::Titanium, &ring, top, true);
            for i in 0..n {
                let j = (i + 1) % n;
                let l = along(ring[i], ring[j]);
                if l.l < 0.05 || i % 2 != 0 {
                    continue;
                }
                let pull = tall * (0.5 + 0.5 * sin(PI * i as f64 / n as f64));
                m.el(Kind::Ornament, "crown fin");
                m.block(Mat::Titanium, &l, 0.0, 0.14, -0.3, d.k[K_FIN] + 0.2, top - 6.0, top + pull);
            }
            head = top + tall;
        }
        // Petals fold in and up and meet in pairs over the roof.
        4 => {
            let tall = lerp(16.0, 30.0, rng.unit());
            let rows = 10;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..=rows {
                let v = i as f64 / rows as f64;
                let mut row: Vec<V3> = Vec::new();
                for k in 0..=n {
                    let q = ring[k % n];
                    let ang = TAU * (k % n) as f64 / n as f64;
                    let fold = 1.0 - smooth(v) * (0.55 + 0.42 * cos(4.0 * ang));
                    row.push(p3(q.x * fold, q.y * fold, top + tall * smooth(v)));
                }
                g.push(row);
            }
            m.grid(Mat::Titanium, &g, true, 1);
            head = top + tall;
        }
        // A lantern: a glazed drum that carries the light of the building.
        5 => {
            let r = wide * 0.46;
            m.drum(Mat::Glazing, 0.0, 0.0, r, top, top + 14.0, 32);
            m.el(Kind::Ornament, "lantern ribs");
            for i in 0..16 {
                let a = TAU * i as f64 / 16.0;
                m.bar(Mat::Titanium, p3(r * cos(a), r * sin(a), top), p3(r * cos(a), r * sin(a), top + 14.0), 0.3, 0.3);
            }
            let b = top + 14.0;
            m.lathe(Mat::Titanium, 0.0, 0.0, &[(r, b), (r * 0.8, b + 3.0), (r * 0.3, b + 5.5), (0.0, b + 7.0)], 32, 0.0, TAU, 1);
            m.el(Kind::Ornament, "lantern light");
            m.drum(Mat::Lamp, 0.0, 0.0, r * 0.2, top + 14.0, top + 16.0, 12);
            head = top + 21.0;
        }
        // A spire straight out of the core, which is the only line that has
        // run the whole height without turning.
        6 => {
            let tall = lerp(30.0, 70.0, rng.unit());
            m.cap(Mat::Titanium, &ring, top, true);
            m.el(Kind::Ornament, "spire");
            let w = min(core.cw, core.cd) * 0.5;
            m.lathe(Mat::Titanium, 0.0, 0.0, &[(w, top), (w * 0.45, top + tall * 0.4), (w * 0.12, top + tall * 0.8), (0.0, top + tall)], 12, 0.0, TAU, 1);
            for i in 0..4 {
                let a = TAU * i as f64 / 4.0 + PI / 4.0;
                m.bar(Mat::Steel, p3(w * 1.8 * cos(a), w * 1.8 * sin(a), top), p3(0.0, 0.0, top + tall * 0.45), 0.2, 0.2);
            }
            head = top + tall;
        }
        // An open frame over the roof, which the plant needs anyway.
        7 => {
            let tall = lerp(14.0, 26.0, rng.unit());
            m.cap(Mat::Concrete, &ring, top, true);
            m.el(Kind::Beam, "crown frame");
            let k = 0.62;
            for i in 0..n {
                if i % 3 != 0 {
                    continue;
                }
                let q = ring[i];
                m.bar(Mat::Titanium, p3(q.x * k, q.y * k, top), p3(q.x * k, q.y * k, top + tall), 0.5, 0.5);
            }
            for lv in 0..3 {
                let z = top + tall * (lv + 1) as f64 / 3.0;
                let r: Vec<V2> = ring.iter().map(|q| p2(q.x * k, q.y * k)).collect();
                for i in 0..n {
                    let j = (i + 1) % n;
                    m.bar(Mat::Titanium, p3(r[i].x, r[i].y, z), p3(r[j].x, r[j].y, z), 0.35, 0.35);
                }
            }
            head = top + tall;
        }
        // Stepped tiers, the setback rule carried on past the last floor.
        8 => {
            let mut z = top;
            let mut k = 1.0;
            for _ in 0..4 {
                let step = rng.range(3.5, 6.5);
                let r: Vec<V2> = ring.iter().map(|q| p2(q.x * k, q.y * k)).collect();
                m.prism(Mat::Titanium, &r, z, z + step);
                m.cap(Mat::Titanium, &r, z + step, true);
                z += step;
                k *= rng.range(0.68, 0.82);
            }
            head = z;
        }
        // A sloped cut: the top is taken off by one plane, so the glass of
        // the face runs up to a single clean edge.
        9 => {
            let tall = lerp(12.0, 28.0, rng.unit());
            let lean = rng.range(0.35, 0.95);
            let mut lo: Vec<V3> = Vec::new();
            let mut hi: Vec<V3> = Vec::new();
            for k in 0..=n {
                let q = ring[k % n];
                let up = tall * (0.5 + 0.5 * (q.y / max(wide, 1.0)) * lean);
                lo.push(p3(q.x, q.y, top));
                hi.push(p3(q.x * 0.94, q.y * 0.94, top + max(up, 1.0)));
            }
            m.grid(Mat::Glazing, &vec![lo, hi.clone()], true, 1);
            let face: Vec<V2> = ring.iter().map(|q| p2(q.x * 0.94, q.y * 0.94)).collect();
            m.el(Kind::Roof, "cut face");
            for i in 0..n {
                let j = (i + 1) % n;
                m.tri(Mat::Titanium, hi[i], hi[j], p3(0.0, 0.0, top + tall));
            }
            let _ = face;
            head = top + tall * (0.5 + 0.5 * lean);
        }
        // Two halves bend towards each other and meet: the gate that a
        // split tower has been drawing since the ground.
        10 => {
            let tall = lerp(18.0, 34.0, rng.unit());
            let rows = 10;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..=rows {
                let v = i as f64 / rows as f64;
                let mut row: Vec<V3> = Vec::new();
                for k in 0..=n {
                    let q = ring[k % n];
                    let pull = 1.0 - 0.72 * smooth(v);
                    row.push(p3(q.x * pull, q.y * lerp(1.0, 0.92, smooth(v)), top + tall * smooth(v)));
                }
                g.push(row);
            }
            m.grid(Mat::Glazing, &g, true, 1);
            head = top + tall;
        }
        // A blade: the twist carries on hard while the plan flattens.
        11 => {
            let tall = lerp(16.0, 32.0, rng.unit());
            let rows = 12;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..=rows {
                let v = i as f64 / rows as f64;
                let a = 0.9 * smooth(v);
                let (c, s) = (cos(a), sin(a));
                let mut row: Vec<V3> = Vec::new();
                for k in 0..=n {
                    let q = ring[k % n];
                    let (x, y) = (q.x * lerp(1.0, 0.30, smooth(v)), q.y * lerp(1.0, 0.86, smooth(v)));
                    row.push(p3(x * c - y * s, x * s + y * c, top + tall * v));
                }
                g.push(row);
            }
            m.grid(Mat::Titanium, &g, true, 1);
            head = top + tall;
        }
        // A sky garden under an open ring, so the last floor is a place and
        // not a lid.
        12 => {
            m.cap(Mat::Grass, &ring, top + 0.1, true);
            m.el(Kind::Railing, "garden rail");
            for i in 0..n {
                let j = (i + 1) % n;
                m.rail(Mat::Titanium, ring[i], ring[j], top + 0.1, 1.1, 1.4);
            }
            if m.lod == 0 {
                m.el(Kind::Tree, "roof trees");
                for i in 0..10 {
                    let a = TAU * i as f64 / 10.0;
                    let r = wide * 0.62;
                    m.tree(r * cos(a), r * sin(a), top + 0.1, rng.range(3.2, 5.0), (i % 3) as u8, rng);
                }
            }
            let halo: Vec<V2> = ring.iter().map(|q| p2(q.x * 1.12, q.y * 1.12)).collect();
            m.el(Kind::Roof, "halo");
            m.grid(Mat::Titanium, &vec![loop_of(&halo, top + 13.0, 1.0, 0.0), loop_of(&halo, top + 13.0, 0.8, 1.6)], true, 1);
            for i in 0..n {
                if i % 4 != 0 {
                    continue;
                }
                m.bar(Mat::Titanium, p3(ring[i].x, ring[i].y, top), p3(halo[i].x, halo[i].y, top + 13.0), 0.3, 0.3);
            }
            head = top + 14.6;
        }
        // A field of masts and dishes on a service platform: the crown of a
        // tower whose whole business is what it carries.
        _ => {
            m.cap(Mat::Titanium, &ring, top, true);
            m.el(Kind::Ornament, "mast field");
            let masts = 7 + rng.below(7);
            let mut tallest: f64 = 0.0;
            for i in 0..masts {
                let a = TAU * i as f64 / masts as f64 + rng.range(0.0, 0.4);
                let r = wide * rng.range(0.15, 0.78);
                let (x, y) = (r * cos(a), r * sin(a));
                let tall = rng.range(8.0, 30.0);
                tallest = max(tallest, tall);
                m.bar(Mat::Titanium, p3(x, y, top), p3(x, y, top + tall), 0.22, 0.22);
                for k in 1..4 {
                    let z = top + tall * k as f64 / 4.0;
                    m.bar(Mat::Titanium, p3(x - 0.9, y, z), p3(x + 0.9, y, z), 0.1, 0.1);
                }
            }
            for i in 0..3 {
                let a = TAU * i as f64 / 3.0 + 0.5;
                let r = wide * 0.55;
                m.lathe(Mat::Titanium, r * cos(a), r * sin(a), &[(0.0, top + 1.0), (2.2, top + 1.5), (2.4, top + 2.6)], 16, 0.0, TAU, 1);
            }
            head = top + tallest;
        }
    }
    head
}

// ----------------------------------------------------------------- the foot

/// How the tower meets the ground. The foot is drawn round the podium, so
/// the floors inside it keep their own plan whatever the outside does.
pub fn foot(m: &mut Model, sh: &Shape, lift: f64, rng: &mut Rng) {
    let d = &sh.d;
    let ring = sh.ring(0.0, 40);
    let n = ring.len();
    let wide = d.half;
    m.el(Kind::Footing, "foot");
    match d.foot {
        // A plinth of stone, a step up from the pavement.
        0 => {
            let r: Vec<V2> = ring.iter().map(|q| p2(q.x * 1.3, q.y * 1.3)).collect();
            m.prism(Mat::Granite, &r, -0.5, 0.25);
            m.cap(Mat::Granite, &r, 0.25, true);
        }
        // A flared foot: the shell sweeps out and down and lands on the
        // ground as one curved surface, the way a poured shell can.
        1 => {
            let rows = 14;
            let out = rng.range(1.7, 2.4);
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..=rows {
                let v = i as f64 / rows as f64;
                // Flat at the ground, vertical where it meets the shaft.
                let k = lerp(out, 1.0, smooth(v));
                g.push(loop_of(&ring, 0.0, k, lift * smooth(v * 0.82 + 0.18) - lift * smooth(0.18)));
            }
            m.grid(Mat::Concrete, &g, true, 1);
            let skirt: Vec<V2> = ring.iter().map(|q| p2(q.x * out, q.y * out)).collect();
            m.prism(Mat::Concrete, &skirt, -0.6, 0.0);
        }
        // Roots: the shaft divides at the ground into legs that run out,
        // widen and settle into decks at different levels.
        2 => {
            let legs = 3 + rng.below(3);
            for c in 0..legs {
                let a = TAU * c as f64 / legs as f64 + rng.range(0.0, 0.3);
                let reach = wide * rng.range(2.4, 4.2);
                let rows = 12;
                let half = wide * 0.42;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for i in 0..=rows {
                    let v = i as f64 / rows as f64;
                    let r = lerp(wide * 0.5, reach, smooth(v));
                    let z = lift * (1.0 - smooth(v));
                    let w = lerp(half, half * 2.6, smooth(v));
                    let (cx, cy) = (r * cos(a), r * sin(a));
                    let (px, py) = (-sin(a) * w, cos(a) * w);
                    let drop = lerp(0.0, 2.2, smooth(v));
                    g.push(vec![
                        p3(cx - px, cy - py, z - drop),
                        p3(cx - px * 0.5, cy - py * 0.5, z),
                        p3(cx + px * 0.5, cy + py * 0.5, z),
                        p3(cx + px, cy + py, z - drop),
                    ]);
                }
                m.el(Kind::Slab, "root");
                m.grid(Mat::Concrete, &g, false, 1);
                m.el(Kind::Ornament, "root light");
                for i in 0..rows {
                    let (a0, a1) = (g[i][0], g[i + 1][0]);
                    m.bar(Mat::AmberLight, p3(a0.x, a0.y, a0.z + 0.12), p3(a1.x, a1.y, a1.z + 0.12), 0.14, 0.1);
                    let (b0, b1) = (g[i][3], g[i + 1][3]);
                    m.bar(Mat::AmberLight, p3(b0.x, b0.y, b0.z + 0.12), p3(b1.x, b1.y, b1.z + 0.12), 0.14, 0.1);
                }
            }
        }
        // Splayed legs: the corners of the plan come down leaning out, and
        // the glass of the lobby stands behind them.
        3 => {
            let legs = 4 + rng.below(3);
            let out = 1.0 + d.k[K_LEGS];
            for c in 0..legs {
                let i0 = c * n / legs;
                let rows = 8;
                let span = n / legs / 2;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for r in 0..=rows {
                    let v = r as f64 / rows as f64;
                    let k = lerp(out, 1.0, smooth(v));
                    let z = lift * v;
                    let mut row: Vec<V3> = Vec::new();
                    for s in 0..=span {
                        let q = ring[(i0 + s) % n];
                        row.push(p3(q.x * k, q.y * k, z));
                    }
                    g.push(row);
                }
                m.el(Kind::Column, "splayed leg");
                m.grid(Mat::Titanium, &g, false, 1);
                // The inner face of the leg, so it reads as a solid piece.
                let mut h: Vec<Vec<V3>> = Vec::new();
                for r in 0..=rows {
                    let v = r as f64 / rows as f64;
                    let k = lerp(out, 1.0, smooth(v)) * 0.88;
                    let z = lift * v;
                    let mut row: Vec<V3> = Vec::new();
                    for s in 0..=span {
                        let q = ring[(i0 + s) % n];
                        row.push(p3(q.x * k, q.y * k, z));
                    }
                    h.push(row);
                }
                m.grid(Mat::DarkMetal, &h, false, 1);
                for r in 0..rows {
                    for s in [0usize, span] {
                        m.quad(Mat::Titanium, g[r][s], g[r + 1][s], h[r + 1][s], h[r][s]);
                    }
                }
            }
        }
        // Broad steps and planted terraces, so the ground floor is reached
        // from a place and not from a kerb.
        4 => {
            let steps = 6;
            for i in 0..steps {
                let k = 1.0 + (steps - i) as f64 * d.k[K_TERR] / wide;
                let r: Vec<V2> = ring.iter().map(|q| p2(q.x * k, q.y * k)).collect();
                let z = i as f64 * 0.6;
                m.prism(Mat::Paving, &r, z - 0.7, z);
                m.cap(Mat::Paving, &r, z, true);
                if i > 0 {
                    m.el(Kind::Railing, "terrace rail");
                    for j in 0..r.len() {
                        m.rail(Mat::Titanium, r[j], r[(j + 1) % r.len()], z, 1.1, 1.5);
                    }
                    m.el(Kind::Footing, "terrace");
                }
            }
            if m.lod == 0 {
                m.el(Kind::Tree, "terrace trees");
                for i in 0..14 {
                    let a = TAU * i as f64 / 14.0 + 0.2;
                    let r = wide * rng.range(1.3, 2.1);
                    m.tree(r * cos(a), r * sin(a), (i % 6) as f64 * 0.6, rng.range(3.0, 6.0), (i % 3) as u8, rng);
                }
            }
        }
        // A platform on water, with a ribbed deck edge and mooring.
        _ => {
            let r = wide * 2.6;
            m.el(Kind::Terrain, "water");
            m.drum(Mat::Water, 0.0, 0.0, r * 3.0, -1.4, -0.9, 48);
            m.el(Kind::Slab, "platform");
            m.drum(Mat::Titanium, 0.0, 0.0, r, -1.6, 0.4, 56);
            m.el(Kind::Ornament, "deck ribs");
            for i in 0..40 {
                let a = TAU * i as f64 / 40.0;
                m.bar(Mat::DarkMetal, p3(r * 0.86 * cos(a), r * 0.86 * sin(a), -0.2), p3(r * cos(a), r * sin(a), -0.2), 0.5, 0.7);
            }
            m.el(Kind::Railing, "platform rail");
            for i in 0..40 {
                let (a, b) = (TAU * i as f64 / 40.0, TAU * (i + 1) as f64 / 40.0);
                m.rail(Mat::Titanium, p2(r * cos(a), r * sin(a)), p2(r * cos(b), r * sin(b)), 0.4, 1.1, 1.6);
            }
        }
    }
}

// ------------------------------------------------- the five reference shafts

/// A point on the face at a share of the height and a world angle.
pub fn on_face(sh: &Shape, t: f64, ang: f64) -> V2 {
    let n = 48usize;
    let ring = sh.ring(limit(t, 0.0, 1.0), n);
    let mut a = ang;
    while a < 0.0 {
        a += TAU;
    }
    ring[(a / TAU * n as f64 + 0.5) as usize % n]
}

/// What the shaft family adds outside the glass. Each one reads a picture
/// as a rule rather than as a shape: a line that runs from crown to ground,
/// bays that hang off the frame, boxes that cantilever from blank shafts.
pub fn shaft_extra(m: &mut Model, sh: &Shape, lift: f64, rng: &mut Rng) {
    let d = &sh.d;
    let top = sh.top;
    if top < 4.0 {
        return;
    }
    match d.shaft {
        // A sculpted shell: a lit line that leaves the crown, follows one
        // edge of the shell the whole way down, sweeps out at the foot and
        // runs along the ground, and a slot window that does the same.
        2 => {
            let lines = 2 + rng.below(3);
            for c in 0..lines {
                let a0 = TAU * c as f64 / lines as f64 + rng.range(0.0, 0.5);
                let drift = rng.range(-0.5, 0.5);
                let rows = 40;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for i in 0..=rows {
                    let v = i as f64 / rows as f64;
                    // Down the face for four fifths, then out to the ground.
                    let on = limit(v / 0.78, 0.0, 1.0);
                    let t = 1.0 - on;
                    let a = a0 + drift * smooth(on);
                    let q = on_face(sh, t, a);
                    let away = max(0.0, (v - 0.78) / 0.22);
                    let reach = 1.0 + 1.9 * smooth(away);
                    let z = top * t * (1.0 - smooth(away)) + lift * 0.1;
                    let (x, y) = (q.x * reach, q.y * reach);
                    let (nx, ny) = (cos(a), sin(a));
                    g.push(vec![
                        p3(x + nx * 0.12 - ny * 0.6, y + ny * 0.12 + nx * 0.6, z),
                        p3(x + nx * 0.42, y + ny * 0.42, z),
                        p3(x + nx * 0.12 + ny * 0.6, y + ny * 0.12 - nx * 0.6, z),
                    ]);
                }
                m.el(Kind::Ornament, "light line");
                m.grid(Mat::Lamp, &g, false, 1);
            }
            // A slot window with rounded ends, cut up the shell.
            let slots = 1 + rng.below(2);
            for c in 0..slots {
                let a = TAU * (c as f64 + 0.35) / (slots + 1) as f64;
                let (t0, t1) = (rng.range(0.04, 0.16), rng.range(0.45, 0.75));
                let rows = 16;
                let mut g: Vec<Vec<V3>> = Vec::new();
                for i in 0..=rows {
                    let v = i as f64 / rows as f64;
                    let t = lerp(t0, t1, v);
                    // The ends are round: the slot narrows to nothing.
                    let w = 2.2 * root(max(1.0 - (v * 2.0 - 1.0) * (v * 2.0 - 1.0), 0.0));
                    let q = on_face(sh, t, a);
                    let (nx, ny) = (cos(a), sin(a));
                    g.push(vec![
                        p3(q.x * 0.995 - ny * w, q.y * 0.995 + nx * w, top * t),
                        p3(q.x * 1.01, q.y * 1.01, top * t),
                        p3(q.x * 0.995 + ny * w, q.y * 0.995 - nx * w, top * t),
                    ]);
                }
                m.el(Kind::Window, "slot window");
                m.grid(Mat::Glazing, &g, false, 1);
                for i in 0..rows {
                    if i % 2 != 0 {
                        continue;
                    }
                    let (a0, b0) = (g[i][0], g[i][2]);
                    m.bar(Mat::Titanium, a0, b0, 0.12, 0.12);
                }
            }
        }
        // A rooted shaft: a lit edge runs the whole height to meet the
        // roots, which the foot family draws.
        3 => {
            let edges = 3 + rng.below(3);
            for c in 0..edges {
                let a = TAU * c as f64 / edges as f64;
                let rows = 30;
                m.el(Kind::Ornament, "edge light");
                for i in 0..rows {
                    let (t0, t1) = (i as f64 / rows as f64, (i + 1) as f64 / rows as f64);
                    let (p, q) = (on_face(sh, t0, a), on_face(sh, t1, a));
                    m.bar(Mat::AmberLight, p3(p.x * 1.01, p.y * 1.01, top * t0), p3(q.x * 1.01, q.y * 1.01, top * t1), 0.2, 0.2);
                }
            }
        }
        // Armour: hanging bays clipped to the frame every few storeys, each
        // one a box with cut corners, on whichever face has room for it.
        4 => {
            let bays = max(4.0, top / 22.0) as usize;
            for c in 0..bays {
                let t = (c as f64 + 0.5) / bays as f64;
                let a = rng.range(0.0, TAU);
                let q = on_face(sh, t, a);
                let (nx, ny) = (cos(a), sin(a));
                let (w, h, out) = (rng.range(3.5, 7.0), rng.range(3.0, 7.5), rng.range(1.6, 3.4));
                let z = top * t;
                let o = p2(q.x + nx * out, q.y + ny * out);
                m.el(Kind::Ornament, "hanging bay");
                let corners = [
                    p3(q.x - ny * w, q.y + nx * w, z),
                    p3(o.x - ny * w * 0.7, o.y + nx * w * 0.7, z + h * 0.18),
                    p3(o.x - ny * w * 0.7, o.y + nx * w * 0.7, z + h * 0.82),
                    p3(q.x - ny * w, q.y + nx * w, z + h),
                ];
                let far_side = [
                    p3(q.x + ny * w, q.y - nx * w, z),
                    p3(o.x + ny * w * 0.7, o.y - nx * w * 0.7, z + h * 0.18),
                    p3(o.x + ny * w * 0.7, o.y - nx * w * 0.7, z + h * 0.82),
                    p3(q.x + ny * w, q.y - nx * w, z + h),
                ];
                m.grid(Mat::Titanium, &vec![corners.to_vec(), far_side.to_vec()], false, 1);
                m.quad(Mat::Glazing, corners[1], far_side[1], far_side[2], corners[2]);
                m.el(Kind::Beam, "bay bracket");
                m.bar(Mat::DarkMetal, p3(q.x, q.y, z), p3(o.x, o.y, z + h * 0.18), 0.4, 0.4);
                m.bar(Mat::DarkMetal, p3(q.x, q.y, z + h), p3(o.x, o.y, z + h * 0.82), 0.3, 0.3);
            }
        }
        // Blank shafts beside the tower carry glass boxes that cantilever
        // past them, with planting on every roof they make.
        5 => {
            let shafts = 2 + rng.below(3);
            let wide = d.half;
            for c in 0..shafts {
                let a = TAU * c as f64 / shafts as f64 + 0.4;
                let r = wide * rng.range(1.15, 1.45);
                let (x, y) = (r * cos(a), r * sin(a));
                let (w, dp) = (rng.range(4.0, 7.0), rng.range(4.0, 7.0));
                let tall = top * rng.range(0.45, 0.95);
                m.el(Kind::Wall, "blank shaft");
                m.cube(Mat::Concrete, x - w / 2.0, y - dp / 2.0, 0.0, x + w / 2.0, y + dp / 2.0, tall);
                // Boxes slung between the shaft and the tower.
                let boxes = 2 + rng.below(4);
                for b in 0..boxes {
                    let z = lift + (tall - lift) * (b as f64 + 0.5) / boxes as f64;
                    let hh = rng.range(3.4, 4.6);
                    let reach = rng.range(0.55, 1.0);
                    let q = on_face(sh, limit(z / top, 0.0, 1.0), a);
                    let o = p2(lerp(q.x, x, reach + 0.35), lerp(q.y, y, reach + 0.35));
                    let bw = rng.range(4.0, 8.0);
                    let (nx, ny) = (-sin(a), cos(a));
                    m.el(Kind::Slab, "glass box");
                    let lo = vec![
                        p3(q.x - nx * bw, q.y - ny * bw, z),
                        p3(o.x - nx * bw * 0.86, o.y - ny * bw * 0.86, z),
                        p3(o.x + nx * bw * 0.86, o.y + ny * bw * 0.86, z),
                        p3(q.x + nx * bw, q.y + ny * bw, z),
                    ];
                    let hi: Vec<V3> = lo.iter().map(|q| p3(q.x, q.y, z + hh)).collect();
                    m.grid(Mat::Glazing, &vec![lo.clone(), hi.clone()], false, 1);
                    m.quad(Mat::Concrete, lo[0], lo[1], lo[2], lo[3]);
                    m.quad(Mat::Grass, hi[3], hi[2], hi[1], hi[0]);
                    m.el(Kind::Beam, "box frame");
                    for k in 0..4 {
                        m.bar(Mat::DarkMetal, lo[k], hi[k], 0.22, 0.22);
                    }
                    if m.lod == 0 && d.k[K_GREEN] > 0.3 {
                        m.el(Kind::Tree, "box planting");
                        for t in 0..3 {
                            let u = (t as f64 + 0.5) / 3.0;
                            let px = lerp(lo[0].x, lo[3].x, u);
                            let py = lerp(lo[0].y, lo[3].y, u);
                            m.tree(px, py, z + hh, rng.range(2.2, 3.6), (t % 3) as u8, rng);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- the floors

/// A storey taller than one flight may rise gets a landing in the middle
/// and a flight each side of it, so that no flight rises past the bound.
fn flights(m: &mut Model, x: f64, y: f64, z: f64, h: f64, w: f64) {
    let runs = max(1.0, ceil(h / 6.9)) as usize;
    let each = h / runs as f64;
    for i in 0..runs {
        m.exit_stair(x, y, z + each * i as f64, each, w, false);
    }
}

/// The part of a wall thickness that grows outwards as the core thickens
/// downwards, so that the shafts inside keep their size all the way.
fn core_wall(floors: usize, f: usize) -> (f64, f64) {
    let left = if f >= floors { 0 } else { floors - f };
    let t = limit(ceil((0.15 + 0.0125 * left as f64) * 20.0) / 20.0, 0.25, 1.1);
    (t, (t - 0.25) / 2.0)
}

/// The core on one floor: the lift hall, the cars, two protected stairs and
/// the bay of toilets behind the lifts. Every floor of a tower has this,
/// and nothing above the ground is reached except through it.
fn core_floor(m: &mut Model, c: &Core, z: f64, h: f64, clear: f64, floors: usize, f: usize, more: bool, cars: bool, which: usize) -> (usize, usize, usize) {
    let (kx0, kx1) = (-c.cw / 2.0, c.cw / 2.0);
    let (ky0, ky1) = (-c.cd / 2.0, c.cd / 2.0);
    let hall = m.space("lift hall", kx0 + c.shaft, ky0, kx1 - c.shaft, ky1, clear, 0.0, false);
    let sa = m.space("exit stair A", kx0, ky0, kx0 + c.shaft, ky0 + c.cd1, clear, 0.0, false);
    let sb = m.space("exit stair B", kx1 - c.shaft, ky0, kx1, ky0 + c.cd1, clear, 0.0, false);
    m.spaces[sa].exit = true;
    m.spaces[sb].exit = true;
    way(m, hall, sa, kx0 + c.shaft, ky0 + 0.8, 1.0);
    way(m, hall, sb, kx1 - c.shaft, ky0 + 0.8, 1.0);
    if m.lod > 0 {
        return (hall, sa, sb);
    }
    let (t, grow) = core_wall(floors, f);
    let left = if f >= floors { 0 } else { floors - f };
    let t2 = limit(ceil((0.18 + 0.005 * left as f64) * 20.0) / 20.0, 0.2, 0.5);
    let thin = (t2 - 0.2) / 2.0;
    let gate = vec![door(c.shaft + c.pass / 2.0, 1.2, 2.15), door(c.cw - c.shaft - c.pass / 2.0, 1.2, 2.15)];
    m.wall(Kind::Wall, Mat::Interior, p2(kx0, ky0 - grow), p2(kx1, ky0 - grow), z, clear + 0.1, t, &gate);
    m.wall(Kind::Wall, Mat::Interior, p2(kx1, ky1 + grow), p2(kx0, ky1 + grow), z, clear + 0.1, t, &gate);
    // The hall is reached from all four sides, which is what keeps the
    // walk to a stair short on a wide floor.
    let side = vec![door(c.cd / 2.0 + c.shaft, 1.2, 2.15)];
    m.wall(Kind::Wall, Mat::Interior, p2(kx1 + grow, ky0), p2(kx1 + grow, ky1), z, clear + 0.1, t, &side);
    m.wall(Kind::Wall, Mat::Interior, p2(kx0 - grow, ky1), p2(kx0 - grow, ky0), z, clear + 0.1, t, &side);
    // Toilets in the bay behind the lifts, on both sides of the hall.
    let mut toilets = Vec::new();
    let ty = ky1 - BAY;
    if ty > ky0 + 1.4 {
        toilets.push(door(ty - ky0 + 1.4, 0.95, 2.1));
        let ta = m.space("toilets", kx0, ty, kx0 + c.shaft, ky1, clear, 0.0, false);
        let tb = m.space("toilets", kx1 - c.shaft, ty, kx1, ky1, clear, 0.0, false);
        way(m, hall, ta, kx0 + c.shaft, ty + 1.4, 0.95);
        way(m, hall, tb, kx1 - c.shaft, ty + 1.4, 0.95);
        m.wall(Kind::Partition, Mat::Partition, p2(kx0, ty), p2(kx0 + c.shaft, ty), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Partition, p2(kx1 - c.shaft, ty), p2(kx1, ty), z, clear, 0.2, &[]);
        for k in 0..2 {
            m.bath(kx0 + 0.3, ty + 0.4 + k as f64 * 1.4, z);
            m.bath(kx1 - 1.6, ty + 0.4 + k as f64 * 1.4, z);
        }
    }
    let mut sd = vec![door(0.8, 1.0, 2.1)];
    for q in toilets.iter() {
        sd.push(*q);
    }
    m.wall(Kind::Partition, Mat::Partition, p2(kx0 + c.shaft + thin, ky0), p2(kx0 + c.shaft + thin, ky1), z, clear, t2, &sd);
    m.wall(Kind::Partition, Mat::Partition, p2(kx1 - c.shaft - thin, ky0), p2(kx1 - c.shaft - thin, ky1), z, clear, t2, &sd);
    if more {
        flights(m, kx0 + 0.15, ky0 + 0.15, z, h, c.sw);
        flights(m, kx1 - c.shaft + 0.1, ky0 + 0.15, z, h, c.sw);
    }
    // The cars. A tall tower zones them: each bank serves its own run of
    // storeys, so only the banks that pass this floor are drawn with cars.
    let mut left = c.lifts;
    for g in 0..c.gx * c.gy {
        let col = g % c.gx;
        let row = g / c.gx;
        let bx = kx0 + c.shaft + c.pass + col as f64 * c.group;
        let cy = ky0 + (row as f64 + 0.5) * c.cd1;
        for k in 0..8 {
            if left == 0 {
                break;
            }
            left -= 1;
            let x = bx + (k / 2) as f64 * CAR;
            let here = cars && (g == which || c.gx * c.gy == 1);
            if k % 2 == 0 {
                m.lift(x, cy + 1.5, z - 0.3, h, false, here && k == 0);
            } else {
                m.lift(x, cy - 3.25, z - 0.3, h, true, here && k == 3);
            }
        }
    }
    (hall, sa, sb)
}

/// An open office floor: four zones round the core, joined at the corners,
/// each one lit by the glass it stands behind.
fn office_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64, job: Job, rng: &mut Rng) {
    let (kx0, kx1) = (-c.cw / 2.0, c.cw / 2.0);
    let (ky0, ky1) = (-c.cd / 2.0, c.cd / 2.0);
    let name = if job == Job::Office { "open office" } else { job.name() };
    // Square metres to one person: the business figure of 150 square feet.
    let load = 13.94;
    let wide = ex - kx1 > 2.6 && ey - ky1 > 2.6;
    if !wide {
        return;
    }
    let n = m.space(name, -ex, ky1, ex, ey, clear, load, true);
    let s = m.space(name, -ex, -ey, ex, ky0, clear, load, true);
    let e = m.space(name, kx1, ky0, ex, ky1, clear, load, true);
    let w = m.space(name, -ex, ky0, kx0, ky1, clear, load, true);
    // The daylight each zone takes: a band of glass along the outside of it.
    let band = min(clear - 1.0, 2.6) * 0.74;
    m.spaces[n].glazing = 2.0 * ex * band;
    m.spaces[s].glazing = 2.0 * ex * band;
    m.spaces[e].glazing = 2.0 * ey * band;
    m.spaces[w].glazing = 2.0 * ey * band;
    m.link(n, e, (kx1 + ex) / 2.0, ky1, ex - kx1);
    m.link(s, e, (kx1 + ex) / 2.0, ky0, ex - kx1);
    m.link(n, w, (kx0 - ex) / 2.0, ky1, ex - kx1);
    m.link(s, w, (kx0 - ex) / 2.0, ky0, ex - kx1);
    for (u0, u1) in [(kx1, ex), (-ex, kx0)] {
        m.line(4, p2(u0, ky1), p2(u1, ky1), 0.0);
        m.line(4, p2(u0, ky0), p2(u1, ky0), 0.0);
    }
    let (pa, pb) = (kx0 + c.shaft + c.pass / 2.0, kx1 - c.shaft - c.pass / 2.0);
    for px in [pa, pb] {
        m.link(n, hall, px, ky1, 1.2);
        m.link(s, hall, px, ky0, 1.2);
    }
    m.link(e, hall, kx1, 0.0, 1.2);
    m.link(w, hall, kx0, 0.0, 1.2);
    m.check("lease.span", ey - ky1, 12.8, true);
    if m.lod > 0 || m.triangles() > 1_600_000 {
        return;
    }
    m.el(Kind::Furniture, "desks");
    let rows = max(2.0, (ey - ky1) / 3.2) as usize;
    for q in 0..rows {
        let y = ky1 + 1.8 + q as f64 * 3.0;
        if y > ey - 1.2 {
            break;
        }
        let mut x = -ex + 1.6;
        while x < ex - 2.6 {
            m.table(x + 0.8, y, z, 1.6, 0.8, 2);
            m.table(x + 0.8, -y, z, 1.6, 0.8, 2);
            x += rng.range(2.6, 3.4);
        }
    }
}

/// A refuge floor: a place to stand, with the plant that the zone needs
/// beside it. It takes the whole plate and has no other use.
fn refuge_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64) {
    let (kx0, kx1) = (-c.cw / 2.0, c.cw / 2.0);
    let (ky0, ky1) = (-c.cd / 2.0, c.cd / 2.0);
    let r = m.space("refuge area", -ex, -ey, ex, ky0, clear, 0.0, false);
    let p = m.space("plant room", -ex, ky1, ex, ey, clear, 0.0, false);
    let e = m.space("plant room", kx1, ky0, ex, ky1, clear, 0.0, false);
    let w = m.space("refuge area", -ex, ky0, kx0, ky1, clear, 0.0, false);
    m.link(r, w, (kx0 - ex) / 2.0, ky0, ex - kx1);
    m.link(p, e, (kx1 + ex) / 2.0, ky1, ex - kx1);
    m.link(r, e, (kx1 + ex) / 2.0, ky0, ex - kx1);
    m.line(4, p2(-ex, ky0), p2(kx0, ky0), 0.0);
    m.line(4, p2(kx1, ky0), p2(ex, ky0), 0.0);
    m.line(4, p2(kx1, ky1), p2(ex, ky1), 0.0);
    let (pa, pb) = (kx0 + c.shaft + c.pass / 2.0, kx1 - c.shaft - c.pass / 2.0);
    m.link(r, hall, pa, ky0, 1.2);
    m.link(p, hall, pb, ky1, 1.2);
    if m.lod > 0 {
        return;
    }
    if ey < ky1 + 4.4 {
        return;
    }
    m.el(Kind::Furniture, "plant");
    let mut x = -ex + 2.0;
    while x < ex - 2.0 {
        m.cube(Mat::DarkMetal, x, ky1 + 1.2, z, x + 2.2, ky1 + 4.0, z + 2.4);
        x += 3.4;
    }
}

/// One tall room that takes the whole plate: a lobby, a sky lobby or an
/// observatory. It is furnished, because it is where people wait.
fn hall_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64, job: Job, look: Look, rng: &mut Rng) -> usize {
    let (kx0, kx1) = (-c.cw / 2.0, c.cw / 2.0);
    let (ky0, ky1) = (-c.cd / 2.0, c.cd / 2.0);
    let name = match job {
        Job::Lobby => "lobby",
        Job::SkyLobby => "sky lobby",
        _ => "observatory",
    };
    // The corners of the south side are kept for two more stairs.
    let pull = c.shaft + 0.6;
    let bx = max(ex - pull, kx1 + 1.0);
    let big = m.space(name, -bx, -ey, bx, ky0, clear, 9.29, true);
    let n = m.space(name, -ex, ky1, ex, ey, clear, 9.29, true);
    let e = m.space(name, kx1, ky0, ex, ky1, clear, 9.29, true);
    let w = m.space(name, -ex, ky0, kx0, ky1, clear, 9.29, true);
    let band = min(clear - 1.0, 12.0) * 0.8;
    m.spaces[big].glazing = 2.0 * bx * band;
    m.spaces[n].glazing = 2.0 * ex * band;
    m.spaces[e].glazing = 2.0 * ey * band;
    m.spaces[w].glazing = 2.0 * ey * band;
    m.link(n, e, (kx1 + ex) / 2.0, ky1, ex - kx1);
    m.link(big, e, (kx1 + ex) / 2.0, ky0, ex - kx1);
    m.link(n, w, (kx0 - ex) / 2.0, ky1, ex - kx1);
    m.link(big, w, (kx0 - ex) / 2.0, ky0, ex - kx1);
    for (u0, u1) in [(kx1, ex), (-ex, kx0)] {
        m.line(4, p2(u0, ky1), p2(u1, ky1), 0.0);
        m.line(4, p2(u0, ky0), p2(u1, ky0), 0.0);
    }
    let (pa, pb) = (kx0 + c.shaft + c.pass / 2.0, kx1 - c.shaft - c.pass / 2.0);
    m.link(big, hall, pa, ky0, 1.2);
    m.link(n, hall, pb, ky1, 1.2);
    m.link(e, hall, kx1, 0.0, 1.2);
    m.link(w, hall, kx0, 0.0, 1.2);
    if m.lod > 0 {
        return big;
    }
    m.el(Kind::Furniture, "reception");
    m.cube(Mat::Marble, -4.5, ky0 - 3.4, z, 4.5, ky0 - 2.4, z + 1.12);
    let _ = pull;
    if m.triangles() < 1_300_000 {
        let deep = min(ey - ky1, 9.0);
        let mut room = Room::new([-min(ex, 11.0), ky1 + 0.3, min(ex, 11.0), ky1 + 0.3 + deep], z, min(clear, 4.2), [false, false, true, false], vec![], look)
            .glazed(vec![(false, ky1 + 0.3 + deep, 0.0, 2.0 * min(ex, 11.0) - 2.0, 0.3, min(clear, 4.2) - 0.4)]);
        furnish(m, if job == Job::Observatory { "gallery" } else { "reception" }, &mut room, rng);
    }
    big
}

/// Two more protected stairs, in the two south corners of the plate, for a
/// floor that holds more people than two stairs may serve. The big room has
/// already been pulled in from the corners, so no room overlaps a stair and
/// each door stands on a wall the two of them share.
fn corner_stairs(m: &mut Model, c: &Core, zone: usize, ex: f64, ey: f64, z: f64, h: f64, clear: f64, more: bool) {
    let inset = 0.6;
    for (name, x, left) in [("exit stair C", ex - c.shaft - inset, true), ("exit stair D", -ex + inset, false)] {
        let s = m.space(name, x, -ey, x + c.shaft, -ey + c.cd1, clear, 0.0, false);
        m.spaces[s].exit = true;
        let at = if left { x } else { x + c.shaft };
        way(m, zone, s, at, -ey + 0.8, 1.0);
        if m.lod > 0 {
            continue;
        }
        m.wall(Kind::Partition, Mat::Interior, p2(x, -ey), p2(x + c.shaft, -ey), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Interior, p2(x, -ey + c.cd1), p2(x + c.shaft, -ey + c.cd1), z, clear, 0.2, &[]);
        let (side, other) = if left { (x, x + c.shaft) } else { (x + c.shaft, x) };
        m.wall(Kind::Partition, Mat::Interior, p2(side, -ey), p2(side, -ey + c.cd1), z, clear, 0.2, &[door(0.8, 1.0, 2.1)]);
        m.wall(Kind::Partition, Mat::Interior, p2(other, -ey), p2(other, -ey + c.cd1), z, clear, 0.2, &[]);
        if more {
            flights(m, x + 0.13, -ey + 0.15, z, h, c.sw);
        }
    }
}

/// Two more stairs at the ends of the south band, their doors on the
/// corridor that runs the whole width there. The shops in that band are
/// pulled in from the ends to leave room, so nothing overlaps.
fn band_stairs(m: &mut Model, c: &Core, zone: usize, ex: f64, cy: f64, k: f64, z: f64, h: f64, clear: f64, more: bool) {
    let y1 = -cy - k;
    let y0 = y1 - c.cd1;
    for (name, x) in [("exit stair C", -ex + 0.6), ("exit stair D", ex - 0.6 - c.shaft)] {
        let s = m.space(name, x, y0, x + c.shaft, y1, clear, 0.0, false);
        m.spaces[s].exit = true;
        way(m, zone, s, x + c.shaft / 2.0, y1, 1.0);
        if m.lod > 0 {
            continue;
        }
        m.wall(Kind::Partition, Mat::Interior, p2(x, y1), p2(x + c.shaft, y1), z, clear, 0.2, &[door(c.shaft / 2.0, 1.0, 2.1)]);
        m.wall(Kind::Partition, Mat::Interior, p2(x, y0), p2(x + c.shaft, y0), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Interior, p2(x, y0), p2(x, y1), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Interior, p2(x + c.shaft, y0), p2(x + c.shaft, y1), z, clear, 0.2, &[]);
        if more {
            flights(m, x + 0.13, y0 + 0.15, z, h, c.sw);
        }
    }
}

/// The corridor that rings the core on a floor of homes or hotel rooms.
/// It is a loop, so no part of it is a dead end.
fn ring_corridor(m: &mut Model, c: &Core, hall: usize, ex: f64, z: f64, clear: f64, k: f64, rug: Mat) -> [usize; 4] {
    let (cx, cy) = (c.cw / 2.0, c.cd / 2.0);
    // The long sides run the whole width of the plate, so every unit on
    // them has a door straight onto the corridor. The short sides join them
    // at the corners, which makes the corridor a loop with no dead end.
    let s = m.space("corridor", -ex, -cy - k, ex, -cy, clear, 0.0, false);
    let n = m.space("corridor", -ex, cy, ex, cy + k, clear, 0.0, false);
    let w = m.space("corridor", -cx - k, -cy, -cx, cy, clear, 0.0, false);
    let e = m.space("corridor", cx, -cy, cx + k, cy, clear, 0.0, false);
    way(m, s, w, -cx - k / 2.0, -cy, k);
    way(m, s, e, cx + k / 2.0, -cy, k);
    way(m, n, w, -cx - k / 2.0, cy, k);
    way(m, n, e, cx + k / 2.0, cy, k);
    let (pa, pb) = (-cx + c.shaft + c.pass / 2.0, cx - c.shaft - c.pass / 2.0);
    way(m, s, hall, pa, -cy, 1.2);
    way(m, n, hall, pb, cy, 1.2);
    way(m, e, hall, cx, 0.0, 1.2);
    way(m, w, hall, -cx, 0.0, 1.2);
    m.check("corridor.width", k, 1.118, false);
    if m.lod == 0 {
        m.el(Kind::Slab, "corridor floor");
        for r in [[-ex, -cy - k, ex, -cy], [-ex, cy, ex, cy + k], [-cx - k, -cy, -cx, cy], [cx, -cy, cx + k, cy]] {
            m.cube(rug, r[0], r[1], z + 0.001, r[2], r[3], z + 0.025);
        }
    }
    [s, n, w, e]
}

/// A flat off a corridor, drawn in its own frame: the corridor is below
/// nought, the flat runs from nought to `deep`, x from nought to `across`.
/// Every room people live in has its own daylight and the hall has a way
/// out that does not pass through another room.
fn flat(m: &mut Model, across: f64, deep: f64, z: f64, clear: f64, lobby: usize, look: Look, rng: &mut Rng) {
    let w = across - 0.15;
    if w < 5.4 || deep < 8.6 {
        return;
    }
    let (h0, h1) = (w * 0.36, w * 0.36 + 1.9);
    let back = deep - 5.3;
    let hall = m.space("hall", h0, 0.0, h1, back, clear, 0.0, false);
    way(m, lobby, hall, (h0 + h1) / 2.0, 0.0, 1.0);
    m.check("home.hall", h1 - h0, 0.914, false);
    let bath = m.space("bathroom", 0.0, 0.0, h0, 2.75, clear, 0.0, false);
    way(m, hall, bath, h0, 1.4, 0.95);
    let dress = m.space("wardrobe", 0.0, 2.75, h0, back, clear, 0.0, false);
    way(m, hall, dress, h0, (2.75 + back) / 2.0, 0.95);
    let util = m.space("utility room", h1, 0.0, w, 2.75, clear, 0.0, false);
    way(m, hall, util, h1, 1.4, 0.95);
    let store = m.space("store", h1, 2.75, w, back, clear, 0.0, false);
    way(m, hall, store, h1, (2.75 + back) / 2.0, 0.95);
    let cut = max(h1, w * 0.56);
    let live = m.space("living room", 0.0, back, cut, deep - 0.25, clear, 18.58, true);
    way(m, hall, live, (h0 + h1) / 2.0, back, 1.2);
    let bed = m.space("main bedroom", cut, back, w, deep - 0.25, clear, 18.58, true);
    way(m, live, bed, cut, back + 0.95, 0.95);
    let tall = min(clear - 1.0, 1.85);
    m.spaces[live].glazing = cut * tall * 0.72;
    m.spaces[bed].glazing = (w - cut) * tall * 0.72;
    m.check("home.living", cut * (deep - 0.25 - back), 11.15, false);
    m.check("se.turn", 1.35, 1.3, false);
    m.check("room.height", clear, 2.4, false);
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Slab, "flat floor");
    m.cube(Mat::FloorWood, 0.05, 0.05, z + 0.001, w - 0.05, deep - 0.3, z + 0.025);
    m.cube(Mat::Tile, 0.05, 0.05, z + 0.001, h0 - 0.05, 2.7, z + 0.03);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(w, 0.0), z, clear, 0.12, &[
        door(1.4, 0.95, 2.1),
        door((h0 + h1) / 2.0, 1.0, 2.1),
        door(h1 + 1.4, 0.95, 2.1),
    ]);
    m.wall(Kind::Partition, Mat::Partition, p2(h0, 0.0), p2(h0, back), z, clear, 0.1, &[door(1.4, 0.95, 2.1), door((2.75 + back) / 2.0, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(h1, 0.0), p2(h1, back), z, clear, 0.1, &[door(1.4, 0.95, 2.1), door((2.75 + back) / 2.0, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 2.75), p2(h0, 2.75), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(h1, 2.75), p2(w, 2.75), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, back), p2(w, back), z, clear, 0.12, &[door((h0 + h1) / 2.0, 1.2, 2.2)]);
    m.wall(Kind::Partition, Mat::Partition, p2(cut, back), p2(cut, deep - 0.25), z, clear, 0.12, &[door(0.95, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(w, 0.0), p2(w, deep - 0.25), z, clear, 0.12, &[]);
    let out = [false, false, true, false];
    if m.triangles() < 1_500_000 {
        let mut room = Room::new([cut, back, w, deep - 0.25], z, clear, out, vec![(true, cut, back + 0.9, 0.9)], look);
        furnish(m, "main bedroom", &mut room, rng);
        let mut sit = Room::new([0.0, back, cut, deep - 0.25], z, clear, out, vec![(false, back, (h0 + h1) / 2.0, 1.2)], look);
        furnish(m, "living room", &mut sit, rng);
        let mut kit = Room::new([0.0, deep - 3.5, min(cut, 3.4), deep - 0.25], z, clear, out, vec![], look);
        furnish(m, "kitchen", &mut kit, rng);
        let mut wet = Room::new([0.0, 0.0, h0, 2.75], z, clear, [false, false, false, false], vec![(true, h0, 1.4, 0.85)], look);
        furnish(m, "bathroom", &mut wet, rng);
    }
    let _ = (util, store, dress);
}

/// A hotel bedroom off a corridor, in the same frame as a flat.
fn guest(m: &mut Model, across: f64, deep: f64, z: f64, clear: f64, lobby: usize, look: Look, rng: &mut Rng) {
    let w = across - 0.15;
    if w < 3.4 || deep < 6.5 {
        return;
    }
    let bath = m.space("en suite", 0.0, 0.0, 2.3, 2.5, clear, 0.0, false);
    let room = m.space("guest room", 0.0, 2.5, w, deep - 0.25, clear, 18.58, true);
    let hall = m.space("hall", 2.3, 0.0, w, 2.5, clear, 0.0, false);
    way(m, lobby, hall, (2.3 + w) / 2.0, 0.0, 1.0);
    way(m, hall, bath, 2.3, 1.25, 0.95);
    way(m, hall, room, (2.3 + w) / 2.0, 2.5, 1.0);
    m.spaces[room].glazing = w * min(clear - 1.1, 1.9) * 0.7;
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Slab, "room floor");
    m.cube(Mat::Rug, 0.05, 0.05, z + 0.001, w - 0.05, deep - 0.3, z + 0.025);
    m.cube(Mat::Tile, 0.05, 0.05, z + 0.001, 2.25, 2.45, z + 0.03);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(w, 0.0), z, clear, 0.12, &[door((2.3 + w) / 2.0, 1.0, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(2.3, 0.0), p2(2.3, 2.5), z, clear, 0.1, &[door(1.25, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 2.5), p2(2.3, 2.5), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(w, 0.0), p2(w, deep - 0.25), z, clear, 0.12, &[]);
    if m.triangles() < 1_500_000 {
        let mut r = Room::new([0.0, 2.5, w, deep - 0.25], z, clear, [false, false, true, false], vec![(false, 2.5, (2.3 + w) / 2.0, 1.0)], look);
        furnish(m, "guest room", &mut r, rng);
        let mut wet = Room::new([0.0, 0.0, 2.3, 2.5], z, clear, [false, false, false, false], vec![(true, 2.3, 1.25, 0.85)], look);
        furnish(m, "bathroom", &mut wet, rng);
    }
}

/// A floor of homes or hotel rooms: a corridor loop round the core, and
/// units on all four sides of it. The corners go to the long sides, so no
/// two units ever overlap.
fn lived_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64, job: Job, look: Look, rng: &mut Rng) {
    let k = 1.6;
    let (cx, cy) = (c.cw / 2.0, c.cd / 2.0);
    let rug = if job == Job::Hotel { Mat::Rug } else { Mat::FloorStone };
    let ring = ring_corridor(m, c, hall, ex, z, clear, k, rug);
    let least = if job == Job::Hotel { 6.5 } else { 8.6 };
    let wide = if job == Job::Hotel { 4.2 } else { 7.4 };
    // The four bands outside the corridor.
    let bands: [(f64, f64, f64, f64, usize, u8); 4] = [
        (-ex, ex, ey - cy - k, -cy - k, ring[0], 2),
        (-ex, ex, ey - cy - k, cy + k, ring[1], 0),
        (-cy, cy, ex - cx - k, -cx - k, ring[2], 1),
        (-cy, cy, ex - cx - k, cx + k, ring[3], 3),
    ];
    for (a0, a1, deep, at, lobby, q) in bands.iter() {
        let span = a1 - a0;
        let deep = min(*deep, 13.0);
        if deep < least || span < wide {
            continue;
        }
        let n = max(1.0, (span / wide) as i64 as f64) as usize;
        let across = span / n as f64;
        for i in 0..n {
            let u = a0 + i as f64 * across;
            let (sx, sy) = match *q {
                2 => (u + across, *at),
                0 => (u, *at),
                1 => (*at, u),
                _ => (*at, u + across),
            };
            let was = m.seat(sx, sy, 0.0, *q);
            if job == Job::Hotel {
                guest(m, across, deep, z, clear, *lobby, look, rng);
            } else {
                flat(m, across, deep, z, clear, *lobby, look, rng);
            }
            m.frame = was;
        }
    }
}

/// A floor of the mall in the podium: an atrium over the lobby, a loop of
/// walkway round it, and shop units outside that.
fn retail_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64, look: Look, rng: &mut Rng) {
    let k = 3.2;
    let (cx, cy) = (c.cw / 2.0, c.cd / 2.0);
    let ring = ring_corridor(m, c, hall, ex, z, clear, k, Mat::FloorStone);
    m.spaces[ring[0]].name = "mall".to_string();
    m.spaces[ring[1]].name = "mall".to_string();
    m.spaces[ring[2]].name = "mall".to_string();
    m.spaces[ring[3]].name = "mall".to_string();
    let pull = c.shaft + 1.2;
    let bands: [(f64, f64, f64, f64, usize, u8); 4] = [
        (-ex + pull, ex - pull, ey - cy - k, -cy - k, ring[0], 2),
        (-ex, ex, ey - cy - k, cy + k, ring[1], 0),
        (-cy, cy, ex - cx - k, -cx - k, ring[2], 1),
        (-cy, cy, ex - cx - k, cx + k, ring[3], 3),
    ];
    for (a0, a1, deep, at, lobby, q) in bands.iter() {
        let span = a1 - a0;
        let deep = min(*deep, 16.0);
        if deep < 5.0 || span < 6.0 {
            continue;
        }
        let n = max(1.0, (span / 9.5) as i64 as f64) as usize;
        let across = span / n as f64;
        for i in 0..n {
            let u = a0 + i as f64 * across;
            let (sx, sy) = match *q {
                2 => (u + across, *at),
                0 => (u, *at),
                1 => (*at, u),
                _ => (*at, u + across),
            };
            let was = m.seat(sx, sy, 0.0, *q);
            // Five and a half square metres to a person is the mercantile
            // figure, and the audit knows a shop by it.
            let s = m.space("shop", 0.1, 0.0, across - 0.1, deep - 0.3, clear, 5.57, true);
            way(m, *lobby, s, across / 2.0, 0.0, 2.4);
            m.spaces[s].glazing = across * min(clear - 0.6, 3.2) * 0.8;
            if m.lod == 0 {
                m.wall(Kind::Partition, Mat::Partition, p2(0.1, 0.0), p2(across - 0.1, 0.0), z, clear, 0.12, &[void(across / 2.0, 2.4, 0.0, 2.8, Top::Flat)]);
                m.wall(Kind::Partition, Mat::Partition, p2(0.1, 0.0), p2(0.1, deep - 0.3), z, clear, 0.12, &[]);
                m.wall(Kind::Partition, Mat::Partition, p2(across - 0.1, 0.0), p2(across - 0.1, deep - 0.3), z, clear, 0.12, &[]);
                m.cube(Mat::FloorStone, 0.15, 0.05, z + 0.001, across - 0.15, deep - 0.35, z + 0.025);
                if m.triangles() < 1_200_000 {
                    let mut r = Room::new([0.15, 0.1, across - 0.15, deep - 0.35], z, clear, [true, false, false, false], vec![(false, 0.0, across / 2.0, 2.4)], look);
                    furnish(m, "shop", &mut r, rng);
                }
            }
            m.frame = was;
        }
    }
    band_stairs(m, c, ring[0], ex, cy, k, z, 5.2, clear, m.lod == 0);
}

/// Parking below ground: bays either side of an aisle, with the ramp that
/// really leads down to them.
fn garage_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64, ramp: Option<(f64, f64)>) {
    let (cx, cy) = (c.cw / 2.0, c.cd / 2.0);
    let a = m.space("parking", -ex, -ey, ex, -cy - 0.2, clear, 0.0, false);
    let b = m.space("parking", -ex, cy + 0.2, ex, ey, clear, 0.0, false);
    let w = m.space("parking", -ex, -cy - 0.2, -cx - 0.2, cy + 0.2, clear, 0.0, false);
    let e = m.space("parking", cx + 0.2, -cy - 0.2, ex, cy + 0.2, clear, 0.0, false);
    m.link(a, w, (-ex - cx) / 2.0, -cy - 0.2, 6.0);
    m.link(a, e, (ex + cx) / 2.0, -cy - 0.2, 6.0);
    m.link(b, w, (-ex - cx) / 2.0, cy + 0.2, 6.0);
    m.link(b, e, (ex + cx) / 2.0, cy + 0.2, 6.0);
    let (pa, pb) = (-cx + c.shaft + c.pass / 2.0, cx - c.shaft - c.pass / 2.0);
    m.link(a, hall, pa, -cy, 1.2);
    m.link(b, hall, pb, cy, 1.2);
    m.link(e, hall, cx, 0.0, 1.2);
    m.link(w, hall, -cx, 0.0, 1.2);
    if let Some((rx, ry)) = ramp {
        // The way a car comes in. It is a ramp, not a door, so it is noted
        // as a place on the edge rather than as an opening in a wall.
        m.spot("parking ramp", p2(rx, ry), p2(0.0, -1.0));
    }
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Ornament, "bay markings");
    let mut x = -ex + 1.0;
    while x < ex - 2.6 {
        for y in [-ey + 0.3, ey - 2.8] {
            if y + 5.0 < -cy || y > cy {
                m.cube(Mat::Whitewash, x, y, z + 0.01, x + 0.1, y + 5.0, z + 0.02);
            }
        }
        x += 2.6;
    }
}

/// The metro concourse at the deepest level, with gates and a platform.
fn metro_floor(m: &mut Model, c: &Core, hall: usize, ex: f64, ey: f64, z: f64, clear: f64) {
    let (cx, cy) = (c.cw / 2.0, c.cd / 2.0);
    let a = m.space("metro concourse", -ex, -ey, ex, -cy - 0.2, clear, 4.65, false);
    let b = m.space("metro platform", -ex, cy + 0.2, ex, ey, clear, 4.65, false);
    let w = m.space("metro concourse", -ex, -cy - 0.2, -cx - 0.2, cy + 0.2, clear, 4.65, false);
    let e = m.space("metro concourse", cx + 0.2, -cy - 0.2, ex, cy + 0.2, clear, 4.65, false);
    m.link(a, w, (-ex - cx) / 2.0, -cy - 0.2, 4.0);
    m.link(a, e, (ex + cx) / 2.0, -cy - 0.2, 4.0);
    m.link(b, w, (-ex - cx) / 2.0, cy + 0.2, 4.0);
    m.link(b, e, (ex + cx) / 2.0, cy + 0.2, 4.0);
    let (pa, pb) = (-cx + c.shaft + c.pass / 2.0, cx - c.shaft - c.pass / 2.0);
    m.link(a, hall, pa, -cy, 1.2);
    m.link(b, hall, pb, cy, 1.2);
    m.link(e, hall, cx, 0.0, 1.2);
    m.link(w, hall, -cx, 0.0, 1.2);
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Ornament, "gate line");
    let mut x = -ex + 2.0;
    while x < ex - 2.0 {
        m.cube(Mat::DarkMetal, x, -cy - 1.4, z, x + 0.5, -cy - 0.4, z + 1.0);
        x += 1.3;
    }
    m.el(Kind::Ornament, "platform edge");
    m.cube(Mat::Whitewash, -ex, ey - 1.2, z + 0.01, ex, ey - 0.8, z + 0.03);
    m.cube(Mat::Rubber, -ex, ey - 0.2, z - 1.1, ex, ey, z + 0.0);
}

// ---------------------------------------------------------- putting it up

/// What was built, so that the podium and the streets can be drawn to it.
pub struct Made {
    pub top: f64,
    pub head: f64,
    pub levels: Vec<Level>,
    pub core: Core,
    pub half: f64,
    pub podium: f64,
    pub lift: f64,
    pub lot: f64,
}

/// The outline of the podium, which is wider than the shaft and squarer.
pub fn podium_ring(half: f64, aspect: f64, n: usize) -> Vec<V2> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let a = TAU * i as f64 / n as f64;
        let r = supell(half, half * aspect, 1.75, a);
        out.push(p2(r * cos(a), r * sin(a)));
    }
    out
}

/// Raise one tower: the stack, the core, every floor with what is in it,
/// the skin, the structure, the crown and the foot.
pub fn raise(m: &mut Model, d: Design, look: Look, rng: &mut Rng, first: bool, deep: bool) -> Made {
    let mut d = d;
    let levels = stack(&d, rng, deep);
    // The plate must hold the core and a lease depth that daylight reaches
    // across, so the core decides how wide the tower is, not the wish.
    let rough = 3.35 * d.half * d.half * d.k[K_ASPECT];
    let mut core = core_for(d.floors, d.half, d.k[K_ASPECT], rough);
    let span = if d.stack == 3 { 11.4 } else { 12.2 };
    d.half = max(d.half, core.cw / 2.0 + span + 1.4);
    let aspect = d.k[K_ASPECT];
    // No room may be deeper from the core to the glass than daylight and a
    // lease plan allow. A plate wider than that gives its extra depth to
    // the core, which is what a supertall does: more lifts, more plant and
    // more risers, all in the middle, and the floor round it stays usable.
    {
        let probe = Shape { d: d.clone(), levels: Vec::new(), top: 1.0 };
        let ring0 = probe.ring(0.0, 48);
        let q = boxed(&ring0, p2(0.0, 0.0), aspect, 0.35);
        core.cw = max(core.cw, 2.0 * (q.x - span));
        core.cd = max(core.cd, 2.0 * (q.y - span));
    }
    let mut sh = Shape { d: d.clone(), levels: Vec::new(), top: 0.0 };
    let mut above: Vec<(usize, Level)> = Vec::new();
    for (i, l) in levels.iter().enumerate() {
        if l.z >= -0.01 {
            above.push((i, *l));
        }
    }
    let shaft_from = above.iter().position(|q| q.1.job != Job::Lobby && q.1.job != Job::Retail).unwrap_or(0);
    let lift = if shaft_from < above.len() { above[shaft_from].1.z } else { 0.0 };
    for (_, l) in above.iter() {
        sh.levels.push((l.z, l.h));
    }
    sh.top = above.last().map(|q| q.1.z + q.1.h).unwrap_or(10.0);
    let total = sh.top;
    let sw = switches(total, d.half, d.floors);
    let podium_half = d.half * lerp(1.45, 2.05, d.k[K_PODIUM] / 5.5);
    let lot = podium_half + 34.0;
    let home = m.frame;
    if first {
        let gross = rough * d.floors as f64;
        m.fact("Design", d.describe());
        m.fact("Gross floor area", format!("{} m2", gross as i64));
        m.fact("Lifts", format!("{} in {} groups", core.lifts, core.gx * core.gy));
        m.fact("Core", format!("{} percent of a typical floor", (core.cw * core.cd * 100.0 / max(rough, 1.0)) as i64));
        m.fact("Slenderness", format!("1 to {}", (sw.slender * 10.0) as i64 as f64 / 10.0));
        m.fact(
            "Switched on",
            format!(
                "{}{}{}{}",
                if sw.outriggers { "outriggers, " } else { "" },
                if sw.mega { "mega columns, " } else { "" },
                if sw.damper { "tuned mass damper, " } else { "" },
                if sw.double_deck { "double deck lifts" } else { "single deck lifts" }
            ),
        );
        m.fact("Lobby glass", format!("{} m tall", Job::Lobby.rise() as i64));
        m.check("lift.area", gross / max(core.lifts as f64, 1.0), 4181.0, true);
        m.check("tower.core", core.cw * core.cd / max(rough, 1.0), 0.38, true);
        m.check("tower.slender", sw.slender, 13.0, true);
    }
    // Where the refuge floors are, which is where the belts and outriggers
    // go too: the structure and the escape plan share their levels.
    let mut zones: Vec<f64> = Vec::new();
    let mut refuge_area = 0.0;
    let mut last_refuge = 0.0;
    for (_, l) in above.iter() {
        if l.job == Job::Refuge {
            zones.push(l.z);
            m.check("tower.refuge", l.z - last_refuge, 50.0, true);
            last_refuge = l.z;
        }
    }
    // Floors.
    let mut plates: Vec<Plate> = Vec::new();
    let mut storey = 0i32;
    let count = levels.len();
    let deepest = levels.iter().filter(|l| l.z < 0.0).count() as i32;
    let ramp_at = p2(0.0, -lot * 0.52);
    for (i, l) in levels.iter().enumerate() {
        storey = i as i32 - deepest;
        m.storey = storey;
        m.frame = home;
        m.stand_on(l.z);
        if storey >= 0 && m.lod == 0 {
            while m.storeys.len() < storey as usize {
                m.storeys.push(Storey { level: l.z, height: l.h });
            }
            m.storeys.push(Storey { level: l.z, height: l.h });
        }
        let clear = l.h - if l.job == Job::Homes || l.job == Job::Hotel { 0.5 } else { 0.75 };
        let t = limit(l.z / max(total, 1.0), 0.0, 1.0);
        let t1 = limit((l.z + l.h) / max(total, 1.0), 0.0, 1.0);
        let below = l.z < -0.01;
        let podium = !below && l.z < lift - 0.01;
        let outer = if below {
            podium_ring(lot * 0.78, 0.9, 32)
        } else if podium {
            podium_ring(podium_half, aspect, 40)
        } else {
            sh.ring(t, 48)
        };
        let upper = if below || podium { outer.clone() } else { sh.ring(t1, 48) };
        // The floor, outside the core and through it.
        if m.lod == 0 {
            m.el(Kind::Slab, "floor");
            ring_deck(m, if below { Mat::Concrete } else { Mat::FloorStone }, &outer, [-core.cw / 2.0, -core.cd / 2.0, core.cw / 2.0, core.cd / 2.0], l.z - 0.3, l.z);
            let (kx0, ky0) = (-core.cw / 2.0, -core.cd / 2.0);
            let (kx1, ky1) = (core.cw / 2.0, core.cd / 2.0);
            // A stair shaft is open the whole way: the stair lays its own
            // landings, and a slab across it would stand over the treads.
            let mut holes = vec![
                [kx0 + 0.1, ky0 + 1.45, kx0 + core.shaft - 0.1, ky0 + core.cd1 - 0.1],
                [kx1 - core.shaft + 0.1, ky0 + 1.45, kx1 - 0.1, ky0 + core.cd1 - 0.1],
            ];
            for g in 0..core.gy {
                let cy = ky0 + (g as f64 + 0.5) * core.cd1;
                holes.push([kx0 + core.shaft + core.pass, cy - 3.25, kx1 - core.shaft - core.pass, cy - 1.52]);
                holes.push([kx0 + core.shaft + core.pass, cy + 1.52, kx1 - core.shaft - core.pass, cy + 3.25]);
            }
            deck(m, Mat::Concrete, [kx0, ky0, kx1, ky1], l.z - 0.3, l.z, &holes);
        }
        // How far a room may reach from the middle of this floor.
        let q = boxed(&outer, p2(0.0, 0.0), aspect, 0.35);
        let ex = max(q.x, core.cw / 2.0 + 1.2);
        let ey = max(q.y, core.cd / 2.0 + 1.2);
        if m.lod == 0 {
            plates.push(Plate {
                edge: outer.clone(),
                hold: vec![[-core.cw / 2.0, -core.cd / 2.0, core.cw / 2.0, core.cd / 2.0]],
                shun: vec![[-core.cw / 2.0 - 0.6, -core.cd / 2.0 - 0.6, core.cw / 2.0 + 0.6, core.cd / 2.0 + 0.6]],
                must: Vec::new(),
                z: l.z,
                h: l.h,
            });
        }
        let which = if total > 1.0 { limit(l.z / total * (core.gx * core.gy) as f64, 0.0, (core.gx * core.gy) as f64 - 1.0) as usize } else { 0 };
        let (hall, _sa, _sb) = core_floor(m, &core, l.z, l.h, clear, count, i, i + 1 < count, m.lod == 0, which);
        match l.job {
            Job::Garage => garage_floor(m, &core, hall, ex, ey, l.z, clear, if i + 1 == deepest as usize { Some((ramp_at.x, -ey)) } else { None }),
            Job::Metro => metro_floor(m, &core, hall, ex, ey, l.z, clear),
            Job::Retail => {
                retail_floor(m, &core, hall, ex, ey, l.z, clear, look, rng);
            }
            Job::Lobby | Job::SkyLobby | Job::Observatory => {
                let big = hall_floor(m, &core, hall, ex, ey, l.z, clear, l.job, look, rng);
                corner_stairs(m, &core, big, ex, ey, l.z, l.h, clear, m.lod == 0);
                if l.job == Job::Lobby {
                    way(m, big, OUTSIDE, 0.0, -ey, 2.4);
                    way(m, big, OUTSIDE, ex, 0.0, 1.8);
                    m.spot("entrance", p2(0.0, -ey), p2(0.0, -1.0));
                    m.spot("side entrance", p2(ex, 0.0), p2(1.0, 0.0));
                }
            }
            Job::Refuge => {
                refuge_floor(m, &core, hall, ex, ey, l.z, clear);
                refuge_area += 2.0 * ex * (ey - core.cd / 2.0);
            }
            Job::Homes | Job::Hotel => {
                if d.shaft == 1 {
                    pod_floor(m, &core, &d, hall, l.z, l.h, clear, i, look, rng);
                } else {
                    lived_floor(m, &core, hall, ex, ey, l.z, clear, l.job, look, rng);
                }
            }
            Job::Office => {
                if d.shaft == 1 {
                    pod_floor(m, &core, &d, hall, l.z, l.h, clear, i, look, rng);
                } else {
                    office_floor(m, &core, hall, ex, ey, l.z, clear, l.job, rng);
                }
            }
        }
        // The skin, and the capsules that some towers hang on their spine.
        if m.lod < 2 {
            let job = l.job;
            clad(m, &d, &outer, &upper, l.z - 0.3, l.z + l.h - 0.3, job, !below && (l.z < lift + 40.0 || l.z > total - 40.0 || d.floors < 30));
        }
    }
    let _ = storey;
    m.frame = home;
    if refuge_area > 1.0 {
        // GB 50016 asks for a quarter of a square metre to a person on a
        // refuge floor, which is what this area holds.
        m.fact("Refuge capacity", format!("{} people on {} floors", (refuge_area / 0.25) as i64, zones.len()));
    }
    // Columns, from the roof down to the ground, so nothing stands on air.
    if m.lod == 0 && !plates.is_empty() {
        let grid = Grid { step: 8.0, reach: 7.0, inset: 1.2, load: 13.5, skin: 0.0 };
        for (f, row) in frame::frame(&plates, &grid).iter().enumerate() {
            if f >= plates.len() {
                break;
            }
            m.storey = f as i32 - deepest;
            frame::raise(m, Mat::Concrete, row, plates[f].z, plates[f].h, 0.3, true);
        }
    }
    m.storey = max(0.0, (count as i32 - deepest - 1) as f64) as i32;
    m.frame = home;
    bones(m, &sh, &core, &sw, &zones);
    shaft_extra(m, &sh, lift, rng);
    foot(m, &sh, lift, rng);
    let head = crown(m, &sh, &core, rng);
    Made { top: total, head, levels, core, half: d.half, podium: podium_half, lift, lot }
}

// --------------------------------------------------------------- capsules

/// One capsule: a flat in a pod clipped to the service spine. The door is
/// on the spine side, the glass on the other three.
fn capsule(m: &mut Model, len: f64, deep: f64, z: f64, clear: f64, lobby: usize, at: f64, look: Look, rng: &mut Rng) {
    if len < 7.0 || deep < 5.6 {
        return;
    }
    let at = limit(at, 2.9, len - 2.9);
    let wet = 2.4;
    let hall = m.space("hall", at - 0.9, 0.0, at + 0.9, wet, clear, 0.0, false);
    way(m, lobby, hall, at, 0.0, 1.0);
    let bath = m.space("bathroom", 0.0, 0.0, at - 0.9, wet, clear, 0.0, false);
    way(m, hall, bath, at - 0.9, wet / 2.0, 0.9);
    let kit = m.space("kitchen", at + 0.9, 0.0, len, wet, clear, 0.0, false);
    way(m, hall, kit, at + 0.9, wet / 2.0, 0.9);
    let cut = len * 0.56;
    let live = m.space("living room", 0.0, wet, cut, deep, clear, 18.58, true);
    let bed = m.space("main bedroom", cut, wet, len, deep, clear, 18.58, true);
    way(m, hall, live, at, wet, 1.1);
    way(m, live, bed, cut, wet + 0.9, 0.9);
    let tall = min(clear - 1.0, 1.9);
    m.spaces[live].glazing = (cut + deep - wet) * tall * 0.8;
    m.spaces[bed].glazing = (len - cut + deep - wet) * tall * 0.8;
    m.check("home.living", cut * (deep - wet), 11.15, false);
    m.check("room.height", clear, 2.4, false);
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Slab, "capsule floor");
    m.cube(Mat::FloorWood, 0.05, 0.05, z + 0.001, len - 0.05, deep - 0.05, z + 0.025);
    m.cube(Mat::Tile, 0.05, 0.05, z + 0.001, at - 0.95, wet - 0.05, z + 0.03);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(len, 0.0), z, clear, 0.12, &[door(at, 1.0, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(at - 0.9, 0.0), p2(at - 0.9, wet), z, clear, 0.1, &[door(wet / 2.0, 0.9, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(at + 0.9, 0.0), p2(at + 0.9, wet), z, clear, 0.1, &[door(wet / 2.0, 0.9, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, wet), p2(len, wet), z, clear, 0.12, &[door(at, 1.1, 2.2)]);
    m.wall(Kind::Partition, Mat::Partition, p2(cut, wet), p2(cut, deep), z, clear, 0.1, &[door(0.9, 0.9, 2.1)]);
    if m.triangles() < 1_500_000 {
        let out = [false, true, true, true];
        let mut sit = Room::new([0.0, wet, cut, deep], z, clear, out, vec![(false, wet, at, 1.1)], look);
        furnish(m, "living room", &mut sit, rng);
        let mut rest = Room::new([cut, wet, len, deep], z, clear, out, vec![(true, cut, wet + 0.9, 0.9)], look);
        furnish(m, "main bedroom", &mut rest, rng);
        let mut k = Room::new([at + 0.9, 0.0, len, wet], z, clear, [true, true, false, false], vec![(true, at + 0.9, wet / 2.0, 0.9)], look);
        furnish(m, "kitchen", &mut k, rng);
        let mut b = Room::new([0.0, 0.0, at - 0.9, wet], z, clear, [true, false, false, true], vec![(true, at - 0.9, wet / 2.0, 0.85)], look);
        furnish(m, "bathroom", &mut b, rng);
    }
}

/// A floor of the capsule family: pods clipped to the spine, staggered so
/// that each one has sky above it and the lot below.
fn pod_floor(m: &mut Model, c: &Core, d: &Design, hall: usize, z: f64, h: f64, clear: f64, f: usize, look: Look, rng: &mut Rng) {
    let (cx, cy) = (c.cw / 2.0, c.cd / 2.0);
    let len = d.k[K_POD];
    let deep = 6.6;
    let (pa, pb) = (-cx + c.shaft + c.pass / 2.0, cx - c.shaft - c.pass / 2.0);
    let swing = if f % 2 == 0 { 0.34 } else { 0.66 };
    for side in 0..2 {
        let (gate, q, at_y) = if side == 0 { (pa, 2u8, -cy) } else { (pb, 0u8, cy) };
        let off = len * if side == 0 { swing } else { 1.0 - swing };
        let sx = if side == 0 { gate + off } else { gate - off };
        let was = m.seat(sx, at_y, 0.0, q);
        capsule(m, len, deep, z, clear, hall, off, look, rng);
        m.frame = was;
        if m.lod > 1 {
            continue;
        }
        // The shell of the pod: rounded ends, a glass band down its length.
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let (x0, x1) = (min(sx, if side == 0 { sx - len } else { sx + len }), max(sx, if side == 0 { sx - len } else { sx + len }));
        let (y0, y1) = if side == 0 { (at_y - deep, at_y) } else { (at_y, at_y + deep) };
        m.el(Kind::Wall, "capsule shell");
        let r = deep / 2.0;
        let mid = (y0 + y1) / 2.0;
        m.cube(Mat::Titanium, x0 + r, y0, z - 0.35, x1 - r, y1, z + h - 0.5);
        for x in [x0 + r, x1 - r] {
            m.lathe(Mat::Titanium, x, mid, &[(0.0, z - 0.35), (r, z - 0.35), (r, z + h - 0.5), (0.0, z + h - 0.5)], 18, 0.0, TAU, 2);
        }
        m.el(Kind::Window, "capsule band");
        m.cube(Mat::Glazing, x0 + r, y0 + sign * 0.06, z + 0.9, x1 - r, y1 + sign * 0.06, z + clear - 0.5);
        m.el(Kind::Beam, "pod bracket");
        for u in [0.25, 0.75] {
            let x = lerp(x0, x1, u);
            m.bar(Mat::DarkMetal, p3(x, at_y, z - 0.35), p3(x, mid, z - 0.35), 0.5, 0.5);
        }
    }
}

// ------------------------------------------------------------ surroundings

/// The block the tower stands on: streets, a drop off loop, a ramp that
/// really leads down to the car park, a service bay, a bus stop, a metro
/// entrance, a plaza, trees and crossings. No path here leads nowhere:
/// every one of them is recorded as a walk from the lobby door.
pub fn around(m: &mut Model, made: &Made, d: &Design, rng: &mut Rng) {
    let lot = made.lot;
    let p = made.podium;
    m.lot = Some([-lot, -lot, lot, lot]);
    m.storey = 0;
    m.el(Kind::Terrain, "ground");
    m.cube(Mat::Paving, -lot, -lot, -0.12, lot, lot, 0.0);
    // Two streets: the main one on the south, a side street on the east.
    let road = 11.0;
    m.el(Kind::Road, "main street");
    m.cube(Mat::Asphalt, -lot, -lot, -0.02, lot, -lot + road, 0.02);
    m.el(Kind::Road, "side street");
    m.cube(Mat::Asphalt, lot - road, -lot, -0.02, lot, lot, 0.02);
    m.el(Kind::Ornament, "kerb");
    m.cube(Mat::Granite, -lot, -lot + road, -0.02, lot - road, -lot + road + 0.3, 0.14);
    m.cube(Mat::Granite, lot - road - 0.3, -lot + road, -0.02, lot - road, lot, 0.14);
    m.el(Kind::Ornament, "crossing");
    for i in 0..9 {
        let x = -lot * 0.42 + i as f64 * 1.1;
        m.cube(Mat::Whitewash, x, -lot, 0.02, x + 0.55, -lot + road, 0.04);
    }
    // The drop off: a loop that leaves the main street, runs to the lobby
    // door under a canopy, and comes back out.
    let door = p2(0.0, -p - 1.0);
    let loop_y = -p - 10.0;
    m.el(Kind::Road, "drop off");
    m.cube(Mat::Asphalt, -p * 0.75, loop_y, -0.02, p * 0.75, door.y + 0.4, 0.02);
    m.cube(Mat::Asphalt, -p * 0.75, -lot + road, -0.02, -p * 0.75 + 7.0, loop_y, 0.02);
    m.cube(Mat::Asphalt, p * 0.75 - 7.0, -lot + road, -0.02, p * 0.75, loop_y, 0.02);
    m.el(Kind::Roof, "canopy");
    m.cube(Mat::Titanium, -p * 0.62, door.y - 7.0, 6.2, p * 0.62, door.y + 1.0, 6.6);
    for x in [-p * 0.55, 0.0, p * 0.55] {
        m.el(Kind::Column, "canopy column");
        m.lathe(Mat::Titanium, x, door.y - 6.0, &[(0.22, 0.0), (0.22, 6.2), (0.6, 6.2)], 12, 0.0, TAU, 2);
    }
    // The ramp down to the car park: one in twelve, with its walls, and a
    // flat piece at each end so no car grounds on it.
    let depth = 2.0 * Job::Garage.rise() + 1.0;
    let slope = 0.0834;
    let run = depth / slope;
    let rx = lot * 0.52;
    m.el(Kind::Road, "garage ramp");
    let steps = 14;
    for i in 0..steps {
        let (u0, u1) = (i as f64 / steps as f64, (i + 1) as f64 / steps as f64);
        let (y0, y1) = (-lot + road + run * u0, -lot + road + run * u1);
        let (z0, z1) = (-depth * u0, -depth * u1);
        m.quad(Mat::Asphalt, p3(rx - 3.6, y0, z0), p3(rx + 3.6, y0, z0), p3(rx + 3.6, y1, z1), p3(rx - 3.6, y1, z1));
        for x in [rx - 3.6, rx + 3.6] {
            m.quad(Mat::Concrete, p3(x, y0, z0), p3(x, y1, z1), p3(x, y1, z1 + 1.2), p3(x, y0, z0 + 1.2));
        }
    }
    m.check("ramp.slope", slope, 0.08334, true);
    m.spot("garage ramp", p2(rx, -lot + road), p2(0.0, -1.0));
    // A service bay cut into the north side, with a dock at lorry height.
    m.el(Kind::Road, "service bay");
    m.cube(Mat::Asphalt, -14.0, p + 1.0, -0.02, 14.0, p + 16.0, 0.02);
    m.cube(Mat::Concrete, -12.0, p + 1.0, 0.0, 12.0, p + 3.0, 1.1);
    m.cube(Mat::Asphalt, 10.0, p + 16.0, -0.02, 17.0, lot, 0.02);
    m.spot("service bay", p2(0.0, p + 1.0), p2(0.0, 1.0));
    // A bus bay on the main street, with a shelter.
    m.el(Kind::Road, "bus bay");
    m.cube(Mat::Asphalt, -lot * 0.7, -lot + road, -0.02, -lot * 0.7 + 12.0, -lot + road + 3.2, 0.02);
    m.el(Kind::Roof, "bus shelter");
    m.cube(Mat::Glass, -lot * 0.7, -lot + road + 3.4, 2.6, -lot * 0.7 + 5.0, -lot + road + 5.0, 2.72);
    for x in [-lot * 0.7 + 0.2, -lot * 0.7 + 4.8] {
        m.cube(Mat::Steel, x, -lot + road + 4.8, 0.0, x + 0.12, -lot + road + 4.95, 2.6);
    }
    let bus = p2(-lot * 0.7 + 6.0, -lot + road + 4.2);
    m.spot("bus stop", bus, p2(0.0, -1.0));
    // The metro entrance: a canopy over real steps down to the concourse.
    let mx = -p - 12.0;
    m.el(Kind::Stair, "metro steps");
    let drop = Job::Garage.rise() * 2.0 + Job::Metro.rise();
    m.steps(Mat::Granite, mx - 3.0, mx + 3.0, -lot * 0.2, 0.0, -0.17, 0.30, (drop / 0.17) as usize);
    m.el(Kind::Roof, "metro canopy");
    m.cube(Mat::Glass, mx - 3.6, -lot * 0.2 - 1.2, 3.2, mx + 3.6, -lot * 0.2 + 2.0, 3.32);
    m.el(Kind::Column, "canopy post");
    for cx in [mx - 3.4, mx + 3.4] {
        m.cube(Mat::Steel, cx - 0.09, -lot * 0.2 + 1.7, 0.0, cx + 0.09, -lot * 0.2 + 1.9, 3.2);
    }
    m.el(Kind::Railing, "metro rail");
    for x in [mx - 3.2, mx + 3.2] {
        m.rail(Mat::Steel, p2(x, -lot * 0.2), p2(x, -lot * 0.2 + 10.0), 0.0, 1.1, 1.5);
    }
    let metro = p2(mx, -lot * 0.2 + 1.0);
    m.spot("metro entrance", metro, p2(-1.0, 0.0));
    // A plaza on the west, with trees and seats.
    m.el(Kind::Terrain, "plaza");
    m.cube(Mat::Granite, -lot + 6.0, -p, -0.04, -p - 2.0, p, 0.06);
    if m.lod == 0 {
        m.el(Kind::Tree, "street trees");
        let mut x = -lot + 10.0;
        while x < lot - road - 6.0 {
            m.tree(x, -lot + road + 2.2, 0.0, rng.range(5.0, 8.0), (rng.below(3)) as u8, rng);
            x += rng.range(7.0, 11.0);
        }
        for i in 0..10 {
            let a = TAU * i as f64 / 10.0;
            m.tree(-p - 14.0 + 10.0 * cos(a), 9.0 * sin(a), 0.0, rng.range(4.5, 7.5), (i % 3) as u8, rng);
        }
        if d.k[K_GREEN] > 0.5 {
            for i in 0..8 {
                m.tree(rng.range(-p, p), p + rng.range(18.0, 26.0), 0.0, rng.range(4.0, 7.0), (i % 3) as u8, rng);
            }
        }
    }
    // Every way out leads somewhere, and the walks say where.
    let front = p2(0.0, -p - 1.2);
    m.walks.push(("to the drop off", vec![front, p2(0.0, door.y - 4.0)]));
    m.walks.push(("to the bus stop", vec![front, p2(0.0, -lot + road + 4.2), bus]));
    m.walks.push(("to the metro", vec![front, p2(-p - 4.0, -p - 1.2), metro]));
    m.walks.push(("to the crossing", vec![front, p2(-lot * 0.4, -p - 1.2), p2(-lot * 0.4, -lot + road)]));
    m.walks.push(("to the plaza", vec![front, p2(-p - 4.0, -p - 1.2), p2(-p - 10.0, 0.0)]));
    m.walks.push(("to the side street", vec![p2(p + 1.2, 0.0), p2(lot - road - 1.0, 0.0)]));
}

// ------------------------------------------------- towers that already stand

/// What is publicly known about a tower that stands, as numbers only. The
/// same rules draw it as draw every other one here: this is a reading of
/// its proportion and structure, not a copy of its shape.
pub struct Known {
    pub name: &'static str,
    pub floors: usize,
    /// Half the width of the plan at the foot, in metres.
    pub half: f64,
    pub plan: usize,
    pub curve: usize,
    pub twist: usize,
    pub bone: usize,
    pub skin: usize,
    pub crown: usize,
    pub foot: usize,
    pub stack: usize,
    pub waist: f64,
    pub at: f64,
    pub crown_w: f64,
    pub turn: f64,
}

/// Read from published figures: height, floor count, width at the base and
/// at the waist, the structure named in the engineer's own account.
pub const STAND: [Known; 6] = [
    // 528 m, 108 floors, about 78 m across at the base, narrowing to about
    // 54 m at four fifths of the height and widening again to the crown.
    Known { name: "after the Beijing zun tower", floors: 108, half: 39.0, plan: 2, curve: 0, twist: 0, bone: 1, skin: 1, crown: 2, foot: 0, stack: 0, waist: 0.69, at: 0.74, crown_w: 0.89, turn: 0.0 },
    // 632 m, 128 floors, a turn of 120 degrees over the height, nine zones.
    Known { name: "after the Shanghai spiral", floors: 128, half: 41.0, plan: 3, curve: 2, twist: 2, bone: 0, skin: 4, crown: 0, foot: 0, stack: 4, waist: 0.80, at: 0.70, crown_w: 0.55, turn: 2.09 },
    // 599 m, 115 floors, a core with outriggers to eight super columns and
    // belt trusses at each of seven mechanical floors, a tapered prism top.
    Known { name: "after the Shenzhen finance tower", floors: 115, half: 40.0, plan: 2, curve: 2, twist: 0, bone: 1, skin: 1, crown: 0, foot: 0, stack: 0, waist: 0.70, at: 0.70, crown_w: 0.46, turn: 0.0 },
    // 393 m, 67 floors, 56 outside columns on round column free plates,
    // drawing in to 28 and meeting at one point at the peak.
    Known { name: "after the Shenzhen headquarters", floors: 67, half: 27.0, plan: 1, curve: 3, twist: 0, bone: 4, skin: 0, crown: 1, foot: 0, stack: 0, waist: 0.86, at: 0.62, crown_w: 0.52, turn: 0.0 },
    // Two ellipses turned against each other give a waist of about 21 by
    // 27 metres between the columns, which are 2 m at the foot and 1.1 m
    // at the head.
    Known { name: "after the Guangzhou lattice tower", floors: 78, half: 33.0, plan: 8, curve: 6, twist: 1, bone: 4, skin: 0, crown: 13, foot: 0, stack: 4, waist: 0.33, at: 0.34, crown_w: 0.42, turn: 0.75 },
    // About 200 m, split in two by a tunnel below, with a full height
    // atrium between the halves and four bridges across it.
    Known { name: "after the Beijing split tower", floors: 46, half: 31.0, plan: 7, curve: 1, twist: 1, bone: 0, skin: 2, crown: 10, foot: 4, stack: 1, waist: 0.92, at: 0.60, crown_w: 0.86, turn: 0.78 },
];

/// Turn published figures into a design through the ordinary families.
pub fn after(i: usize, rng: &mut Rng) -> Design {
    let k = &STAND[i % STAND.len()];
    let mut d = Design::pick(rng, k.floors, k.half);
    d.plan = k.plan;
    d.curve = k.curve;
    d.twist = k.twist;
    d.bone = k.bone;
    d.skin = k.skin;
    d.crown = k.crown;
    d.foot = k.foot;
    d.stack = k.stack;
    d.shaft = 0;
    d.k[K_WAIST] = k.waist;
    d.k[K_AT] = k.at;
    d.k[K_CROWNW] = k.crown_w;
    d.k[K_TURN] = k.turn;
    d.k[K_ASPECT] = 0.9;
    d.k[K_PODIUM] = 4.0;
    d
}

/// A design pinned to one of the five reference pictures, so that each one
/// has a fixed recreation beside endless variations of the same family.
pub fn like(shaft: usize, rng: &mut Rng) -> Design {
    let mut d = Design::pick(rng, 0, 0.0);
    d.shaft = shaft;
    match shaft {
        // Capsules on a spine, on a platform in water.
        1 => {
            d.floors = 24;
            d.half = 9.0;
            d.plan = 2;
            d.curve = 7;
            d.twist = 0;
            d.bone = 3;
            d.skin = 0;
            d.crown = 13;
            d.foot = 5;
            d.stack = 3;
            d.k[K_PODIUM] = 2.0;
            d.k[K_ASPECT] = 0.95;
        }
        // A sculpted concrete shell with light lines and a slot window.
        2 => {
            d.floors = 44;
            d.half = 24.0;
            d.plan = 0;
            d.curve = 8;
            d.twist = 1;
            d.bone = 0;
            d.skin = 2;
            d.crown = 9;
            d.foot = 1;
            d.stack = 1;
            d.k[K_ROUND] = 1.3;
            d.k[K_LIGHT] = 0.95;
            d.k[K_FIN] = 0.2;
        }
        // A shaft that branches into roots, ramps and plazas.
        3 => {
            d.floors = 70;
            d.half = 19.0;
            d.plan = 4;
            d.curve = 3;
            d.twist = 3;
            d.bone = 5;
            d.skin = 1;
            d.crown = 11;
            d.foot = 2;
            d.stack = 0;
            d.k[K_LIGHT] = 0.9;
        }
        // Faceted armour, splayed legs, hanging bays.
        4 => {
            d.floors = 38;
            d.half = 20.0;
            d.plan = 9;
            d.curve = 5;
            d.twist = 0;
            d.bone = 1;
            d.skin = 5;
            d.crown = 8;
            d.foot = 3;
            d.stack = 2;
            d.k[K_LEGS] = 0.34;
            d.k[K_FIN] = 0.5;
        }
        // Blank shafts carrying rounded glass boxes over planted terraces.
        _ => {
            d.floors = 14;
            d.half = 18.0;
            d.plan = 2;
            d.curve = 5;
            d.twist = 0;
            d.bone = 0;
            d.skin = 0;
            d.crown = 12;
            d.foot = 4;
            d.stack = 0;
            d.k[K_GREEN] = 0.95;
            d.k[K_TERR] = 3.4;
            d.k[K_PODIUM] = 2.0;
        }
    }
    d
}

// ------------------------------------------------------------ what it makes

/// Graded tests: would somebody want this building, and would it stand?
fn wanted(m: &mut Model, made: &Made, d: &Design) {
    let mut homes = 0;
    let mut kitchens = 0;
    let mut baths = 0;
    let mut shops = 0;
    let mut refuge = 0;
    let mut lit = 0;
    for s in m.spaces.iter() {
        match s.name.as_str() {
            "living room" => homes += 1,
            "kitchen" => kitchens += 1,
            "bathroom" | "en suite" => baths += 1,
            "shop" => shops += 1,
            "refuge area" => refuge += 1,
            _ => {}
        }
        if s.habitable && s.glazing > 0.08 * s.area {
            lit += 1;
        }
    }
    let lives = d.stack != 0;
    let tall = made.top > 100.0;
    let tests: Vec<(bool, &str)> = vec![
        (made.core.lifts >= 2, "two lifts at least"),
        (!tall || refuge > 0, "a refuge floor where the height asks for one"),
        (!lives || homes > 0, "homes with a living room"),
        (!lives || kitchens >= homes && kitchens > 0, "a kitchen in every home"),
        (!lives || baths >= homes && baths > 0, "a bathroom in every home"),
        (lit > 0, "daylight in the rooms people use"),
        (shops > 0, "shops in the podium"),
        (m.walks.len() >= 5, "a way out that leads somewhere"),
        (made.head > made.top + 4.0, "a crown that grows out of the shaft"),
        (made.top / (made.half * 2.0) < 13.0, "slender, but not past what a tower is built to"),
        (made.lift > 10.0, "a podium at the street before the tower starts"),
    ];
    let n = tests.len();
    let good = tests.iter().filter(|q| q.0).count();
    let mut text = format!("{} of {} passed", good, n);
    for (ok, why) in tests.iter() {
        if !ok {
            text = format!("{}; not: {}", text, why);
        }
    }
    m.fact("Would somebody want it", text);
}

/// One skyscraper with its podium and its block.
pub fn build(m: &mut Model, floors: usize, wide: f64, seed: u64) -> f64 {
    let mut rng = Rng::new(seed ^ 0x5b17_0e51_c0de_1a7d);
    let mut d = Design::pick(&mut rng, floors, wide);
    // Every so often a tower belongs to one of the five picture families,
    // which are the same grammar with their dials pinned.
    if seed % 7 == 3 {
        d = like(1 + (seed as usize / 7) % 5, &mut rng);
    }
    let look = Look::Modern;
    let made = raise(m, d.clone(), look, &mut rng, true, true);
    around(m, &made, &d, &mut rng);
    wanted(m, &made, &d);
    made.head
}

/// A named tower, drawn from published figures through the same rules.
pub fn build_known(m: &mut Model, which: usize) -> f64 {
    let mut rng = Rng::new(0x9e37_79b9_7f4a_7c15 ^ which as u64);
    let d = after(which, &mut rng);
    let look = Look::Modern;
    let made = raise(m, d.clone(), look, &mut rng, true, true);
    around(m, &made, &d, &mut rng);
    wanted(m, &made, &d);
    m.fact("After", STAND[which % STAND.len()].name.to_string());
    made.head
}

/// Two to five towers on one podium, joined by sky bridges.
pub fn build_cluster(m: &mut Model, floors: usize, wide: f64, seed: u64) -> f64 {
    let mut rng = Rng::new(seed ^ 0x7f4a_7c15_1a7d_0e51);
    let n = 2 + rng.below(4);
    // Far enough apart that no two podiums stand in the same place, which
    // they would read as one building if they did.
    let spread = wide * 4.4 + 30.0;
    let mut heads: Vec<(V2, f64, f64)> = Vec::new();
    let home = m.frame;
    let mut head: f64 = 0.0;
    let mut widest: f64 = 0.0;
    for i in 0..n {
        let (x, y) = match (n, i) {
            (2, 0) => (-spread / 2.0, 0.0),
            (2, _) => (spread / 2.0, 0.0),
            (3, _) => {
                let a = TAU * i as f64 / 3.0 + PI / 2.0;
                (spread * 0.6 * cos(a), spread * 0.6 * sin(a))
            }
            (4, _) => ((if i % 2 == 0 { -1.0 } else { 1.0 }) * spread / 2.0, (if i < 2 { -1.0 } else { 1.0 }) * spread / 2.0),
            _ => {
                let a = TAU * i as f64 / n as f64;
                (spread * 0.72 * cos(a), spread * 0.72 * sin(a))
            }
        };
        let tall = (floors as f64 * rng.range(0.55, 1.0)) as usize;
        let wish = wide * rng.range(0.78, 1.05);
        let mut d = Design::pick(&mut rng, max(12.0, tall as f64) as usize, wish);
        // One podium under them all: only the first tower draws it.
        // Only the first tower digs down and carries the mall: the rest
        // stand on the same deck with a lobby of their own.
        d.k[K_PODIUM] = if i == 0 { max(d.k[K_PODIUM], 3.0) } else { 1.0 };
        m.place(x, y, 0.0, rng.range(0.0, TAU));
        let made = raise(m, d.clone(), Look::Modern, &mut rng, i == 0, i == 0);
        m.frame = home;
        head = max(head, made.head);
        widest = max(widest, made.podium);
        heads.push((p2(x, y), made.top, made.half));
        if i == 0 {
            let only = made;
            let d0 = d.clone();
            m.place(0.0, 0.0, 0.0, 0.0);
            around(m, &Made { lot: spread + only.podium + 34.0, ..only }, &d0, &mut rng);
            m.frame = home;
        }
    }
    // Sky bridges: each one links two towers at a height both of them have,
    // and lands where a refuge floor already is on each side.
    m.storey = 0;
    m.el(Kind::Bridge, "sky bridge");
    for i in 0..heads.len() {
        let j = (i + 1) % heads.len();
        if heads.len() == 2 && i == 1 {
            break;
        }
        let (a, ta, ra) = heads[i];
        let (b, tb, rb) = heads[j];
        let reach = dist2(a, b);
        if reach < 1.0 {
            continue;
        }
        let bridges = 1 + rng.below(3);
        for k in 0..bridges {
            let z = min(ta, tb) * (0.35 + 0.5 * (k as f64 + 0.5) / bridges as f64);
            let dir = p2((b.x - a.x) / reach, (b.y - a.y) / reach);
            let p = p2(a.x + dir.x * ra, a.y + dir.y * ra);
            let q = p2(b.x - dir.x * rb, b.y - dir.y * rb);
            let w = rng.range(4.0, 7.5);
            let l = along(p, q);
            m.block(Mat::Glazing, &l, 0.0, l.l, -w / 2.0, w / 2.0, z, z + 4.2);
            m.block(Mat::Concrete, &l, 0.0, l.l, -w / 2.0 - 0.2, w / 2.0 + 0.2, z - 0.5, z);
            m.block(Mat::Titanium, &l, 0.0, l.l, -w / 2.0 - 0.2, w / 2.0 + 0.2, z + 4.2, z + 4.6);
            for u in 0..6 {
                let uu = l.l * (u as f64 + 0.5) / 6.0;
                m.block(Mat::Titanium, &l, uu, uu + 0.16, -w / 2.0 - 0.05, w / 2.0 + 0.05, z, z + 4.2);
            }
        }
    }
    let _ = widest;
    m.fact("Towers", format!("{} on one podium", n));
    head
}
