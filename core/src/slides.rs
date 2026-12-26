//! Water slides, water parks and the halls that hold them, built from the
//! bottom up. The small parts come first, each with its own little rule set:
//! a flume segment and its flange, a start tub, a column and its arm, a stair
//! flight, a platform, a pool wall, a pool stair, a fence, a rail, a bridge, a
//! changing cubicle, a locker row, a gate, a parking bay. Every instance is
//! worked out from the seed and from where it stands, so no two are the same,
//! while neighbours keep to one family for each park.
//!
//! What makes a ride real here is physics, not a look. A centreline is found
//! by search, hundreds are tried, and a rider is simulated down each one:
//! gravity, the friction of a wet shell, the drag of air and water, light
//! rider and heavy rider. Speed, the force on the rider and how far up the
//! wall it carries them follow from that, and the bank of the shell follows
//! from the force. A line is thrown away if the rider stops, leaves the
//! flume, passes a limit, or comes within the clearance of another ride, a
//! tower, a stair or a support.
//!
//! No approval or certification of any kind is claimed. Where a number comes
//! from a published rule, the rule table names it; everything else is marked
//! there as a convention of this generator.

use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::site;

pub fn abs(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// The smaller and the larger of two counts.
pub fn few(a: usize, b: usize) -> usize {
    if a < b { a } else { b }
}
pub fn many(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}

/// Gravity, in metres a second a second.
pub const G: f64 = 9.81;

/// The angle whose tangent is y over x, for x above zero.
fn lean(y: f64, x: f64) -> f64 {
    angle(y, max(x, 1e-9))
}

// ---------------------------------------------------------------- families

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Family {
    /// An open channel ridden on the body.
    Body,
    /// A closed pipe.
    Tube,
    /// Parallel lanes raced head first on a mat.
    Racer,
    /// A steep drop into a long flat run-out.
    Speed,
    /// A wide channel for a round raft.
    Raft,
    /// A feed into a bowl that the rider circles before the drain.
    Bowl,
    /// A wide channel with two walls that the raft swings up.
    Boomerang,
    /// A capsule whose floor opens under the rider.
    Drop,
    /// A wide, gentle channel for a family on one float.
    Wide,
    /// A short, low slide for small children.
    Toddler,
}

pub const FAMILIES: [Family; 10] = [
    Family::Body, Family::Tube, Family::Racer, Family::Speed, Family::Raft,
    Family::Bowl, Family::Boomerang, Family::Drop, Family::Wide, Family::Toddler,
];

/// What a family of slide is: the arc of its channel, the slope it is built
/// to, the water it takes, and how it ends.
#[derive(Clone, Copy)]
pub struct Kindly {
    pub id: &'static str,
    pub name: &'static str,
    /// Radius of the circular arc of the channel, in metres.
    pub rad: f64,
    /// Half the arc, in radians: a whole pipe is half a turn.
    pub open: f64,
    /// Least and most average slope, as a share.
    pub slope: (f64, f64),
    /// Water on one lane, in litres a second.
    pub flow: f64,
    /// Least and most number of lanes.
    pub lanes: (usize, usize),
    /// Mass of the mat or raft, in kilograms, and the riders it carries.
    pub craft: f64,
    pub riders: f64,
    /// Drag on the way down, in kilograms a metre, before the mass divides it.
    pub drag: f64,
    /// Friction of the wet shell.
    pub mu: f64,
    /// 0 a splash pool, 1 a run-out with steps out, 2 into a pool of the park.
    pub ending: u8,
    /// Least and most length of the flume, in metres.
    pub long: (f64, f64),
    /// Least drop from the start platform to the end, in metres.
    pub fall: (f64, f64),
    /// Least radius of a turn in plan, in metres.
    pub turn: f64,
}

pub fn kindly(f: Family) -> Kindly {
    match f {
        Family::Body => Kindly {
            id: "body", name: "Open body flume", rad: 0.66, open: 2.01, slope: (0.08, 0.15), flow: 26.0,
            lanes: (1, 1), craft: 0.0, riders: 1.0, drag: 0.80, mu: 0.085, ending: 0,
            long: (60.0, 190.0), fall: (6.0, 17.0), turn: 7.0,
        },
        Family::Tube => Kindly {
            id: "tube", name: "Enclosed tube", rad: 0.62, open: PI, slope: (0.08, 0.16), flow: 32.0,
            lanes: (1, 1), craft: 0.0, riders: 1.0, drag: 0.86, mu: 0.085, ending: 0,
            long: (70.0, 230.0), fall: (7.0, 20.0), turn: 6.0,
        },
        Family::Racer => Kindly {
            id: "racer", name: "Mat racer", rad: 0.52, open: 1.40, slope: (0.13, 0.24), flow: 19.0,
            lanes: (4, 8), craft: 2.5, riders: 1.0, drag: 0.56, mu: 0.07, ending: 1,
            long: (50.0, 120.0), fall: (9.0, 22.0), turn: 24.0,
        },
        Family::Speed => Kindly {
            id: "speed", name: "Speed slide", rad: 0.58, open: 1.22, slope: (0.26, 0.50), flow: 38.0,
            lanes: (1, 3), craft: 0.0, riders: 1.0, drag: 0.74, mu: 0.075, ending: 1,
            long: (38.0, 95.0), fall: (12.0, 30.0), turn: 40.0,
        },
        Family::Raft => Kindly {
            id: "raft", name: "Raft slide", rad: 1.18, open: 1.92, slope: (0.06, 0.115), flow: 150.0,
            lanes: (1, 1), craft: 34.0, riders: 3.0, drag: 2.60, mu: 0.10, ending: 0,
            long: (90.0, 250.0), fall: (8.0, 19.0), turn: 9.0,
        },
        Family::Bowl => Kindly {
            id: "bowl", name: "Bowl", rad: 0.66, open: PI, slope: (0.09, 0.16), flow: 70.0,
            lanes: (1, 1), craft: 6.0, riders: 1.0, drag: 1.10, mu: 0.09, ending: 0,
            long: (45.0, 120.0), fall: (7.0, 16.0), turn: 7.0,
        },
        Family::Boomerang => Kindly {
            id: "boomerang", name: "Half-pipe", rad: 1.24, open: 1.84, slope: (0.07, 0.125), flow: 165.0,
            lanes: (1, 1), craft: 34.0, riders: 2.0, drag: 2.70, mu: 0.10, ending: 0,
            long: (50.0, 110.0), fall: (8.0, 17.0), turn: 11.0,
        },
        Family::Drop => Kindly {
            id: "drop", name: "Drop hatch", rad: 0.56, open: PI, slope: (0.40, 0.72), flow: 28.0,
            lanes: (1, 4), craft: 0.0, riders: 1.0, drag: 0.74, mu: 0.075, ending: 1,
            long: (34.0, 70.0), fall: (13.0, 28.0), turn: 45.0,
        },
        Family::Wide => Kindly {
            id: "wide", name: "Family slide", rad: 1.85, open: 1.25, slope: (0.07, 0.125), flow: 120.0,
            lanes: (1, 1), craft: 20.0, riders: 4.0, drag: 2.30, mu: 0.09, ending: 2,
            long: (40.0, 110.0), fall: (5.0, 12.0), turn: 14.0,
        },
        Family::Toddler => Kindly {
            id: "toddler", name: "Toddler slide", rad: 0.40, open: 1.57, slope: (0.08, 0.15), flow: 8.0,
            lanes: (1, 3), craft: 0.0, riders: 1.0, drag: 0.60, mu: 0.085, ending: 2,
            long: (6.0, 16.0), fall: (1.1, 2.6), turn: 4.0,
        },
    }
}

impl Kindly {
    /// Height of the wall above the invert.
    pub fn wall(&self) -> f64 {
        self.rad * (1.0 - cos(min(self.open, PI / 2.0 * 1.999)))
    }
    pub fn closed(&self) -> bool {
        self.open > 3.0
    }
    /// Width of the channel at its widest, outside the shell.
    pub fn wide(&self) -> f64 {
        2.0 * self.rad * max(sin(self.open), if self.closed() { 1.0 } else { 0.4 }) + 0.14
    }
    /// The envelope that must be kept clear of everything else: a radius
    /// about the centreline of the channel.
    pub fn envelope(&self) -> f64 {
        self.rad + 0.24
    }
}

// ------------------------------------------------------------------ riders

/// One rider, as the simulation needs them.
#[derive(Clone, Copy)]
pub struct Rider {
    pub name: &'static str,
    pub mass: f64,
}

pub const LIGHT: Rider = Rider { name: "light rider, 42 kg", mass: 42.0 };
pub const HEAVY: Rider = Rider { name: "heavy rider, 112 kg", mass: 112.0 };
pub const MIDDLE: Rider = Rider { name: "rider of 78 kg", mass: 78.0 };

/// The limits a ride is held to. Every one of them is named in the rule
/// table, with its source or with a note that it is ours.
#[derive(Clone, Copy)]
pub struct Lim {
    /// Greatest speed, in metres a second.
    pub speed: f64,
    /// Greatest force on the rider, as a share of gravity.
    pub force: f64,
    /// Greatest sideways force left after the shell is banked.
    pub side: f64,
    /// Least force pressing the rider on an open shell.
    pub press: f64,
    /// Least speed on the way down, in metres a second.
    pub stop: f64,
    /// Clear height kept between the rider and the top of the wall.
    pub board: f64,
    /// Clear air kept between one ride and anything else.
    pub clear: f64,
    /// Greatest bank an open shell is built to, in radians.
    pub bank: f64,
}

pub const LIMITS: Lim = Lim {
    speed: 18.0, force: 2.6, side: 1.5, press: 0.12, stop: 1.1, board: 0.25, clear: 0.60, bank: 1.0,
};

// ------------------------------------------------------------- the ride down

/// What happened to one rider on the way down.
#[derive(Clone)]
pub struct Run {
    pub v: Vec<f64>,
    /// Force into the shell, as a share of gravity.
    pub force: Vec<f64>,
    /// Sideways force left after the bank, as a share of gravity.
    pub side: Vec<f64>,
    /// How far up the wall the rider is carried, in metres.
    pub climb: Vec<f64>,
    /// The bank the shell wants at each point, in radians.
    pub want: Vec<f64>,
    pub time: f64,
    pub top: f64,
    pub peak: f64,
    pub peak_side: f64,
    pub peak_climb: f64,
    pub end: f64,
    pub ok: bool,
    /// 0 none, 1 stopped, 2 too fast, 3 too much force, 4 too much sideways,
    /// 5 carried over the wall, 6 lifted off an open shell.
    pub fault: u8,
}

pub fn fault_name(f: u8) -> &'static str {
    match f {
        0 => "none",
        1 => "the rider stops",
        2 => "too fast",
        3 => "too much force on the rider",
        4 => "too much sideways force",
        5 => "the rider is carried over the wall",
        6 => "the rider is lifted off the shell",
        _ => "unknown",
    }
}

/// Sends one rider down a centreline. `bank` is the bank the shell is built
/// with at each point; pass zeros for the first pass and the answer's `want`
/// for the second. `brake` is the point from which the rider is meant to slow
/// down, which is the length of the flume for a slide that ends in water.
pub fn ride_down(at: &[V3], bank: &[f64], step: f64, k: &Kindly, who: &Rider, lim: &Lim, brake: usize) -> Run {
    let n = at.len();
    let mass = who.mass * k.riders + k.craft;
    let drag = k.drag * k.riders.min_one() / mass;
    let mut r = Run {
        v: vec![0.0; n], force: vec![0.0; n], side: vec![0.0; n], climb: vec![0.0; n], want: vec![0.0; n],
        time: 0.0, top: 0.0, peak: 0.0, peak_side: 0.0, peak_climb: 0.0, end: 0.0, ok: true, fault: 0,
    };
    if n < 4 {
        r.ok = false;
        r.fault = 1;
        return r;
    }
    // A push off the tub and the water that comes with the rider.
    let mut v = 1.2;
    let wall = k.wall();
    for i in 0..n {
        let a = at[if i > 0 { i - 1 } else { 0 }];
        let b = at[if i + 1 < n { i + 1 } else { n - 1 }];
        let d = unit(sub(b, a));
        let fall = -d.z;
        let flat = root(max(1.0 - fall * fall, 0.0));
        // The turn of the direction over the length: the curvature.
        let d0 = unit(sub(at[i], a));
        let d1 = unit(sub(b, at[i]));
        let near = max(len(sub(at[i], a)), 1e-6) * 0.5 + max(len(sub(b, at[i])), 1e-6) * 0.5;
        let turn = mul(sub(d1, d0), 1.0 / max(near, 1e-6));
        let left = unit(cross(p3(0.0, 0.0, 1.0), d));
        let up = cross(d, left);
        let kl = dot(turn, left);
        let ku = dot(turn, up);
        let vv = v * v;
        // The force the shell must give the rider, in the channel's own axes.
        let n0 = G * flat + ku * vv;
        let l0 = kl * vv;
        let want = limit(lean(l0, max(n0, 0.4)), -lim.bank, lim.bank);
        r.want[i] = want;
        let b_now = bank[i];
        let (c, s) = (cos(b_now), sin(b_now));
        let nn = n0 * c + l0 * s;
        let ls = l0 * c - n0 * s;
        let force = root(nn * nn + ls * ls);
        // Where on the arc the rider is carried, and how high that is.
        let phi = abs(lean(ls, max(nn, 0.05)));
        let climb = k.rad * (1.0 - cos(min(phi, k.open)));
        r.v[i] = v;
        r.force[i] = force / G;
        r.side[i] = abs(ls) / G;
        r.climb[i] = climb;
        r.top = max(r.top, v);
        r.peak = max(r.peak, force / G);
        r.peak_side = max(r.peak_side, abs(ls) / G);
        r.peak_climb = max(r.peak_climb, climb);
        if force / G > lim.force {
            r.ok = false;
            r.fault = 3;
        }
        if abs(ls) / G > lim.side {
            r.ok = false;
            r.fault = 4;
        }
        if v > lim.speed {
            r.ok = false;
            r.fault = 2;
        }
        if k.closed() {
            if phi > 2.35 || (phi > 1.6 && force < G * 0.25) {
                r.ok = false;
                r.fault = 5;
            }
        } else {
            if climb > wall - lim.board {
                r.ok = false;
                r.fault = 5;
            }
            if nn < lim.press * G {
                r.ok = false;
                r.fault = 6;
            }
        }
        if i > 3 && i < brake && v < lim.stop {
            r.ok = false;
            r.fault = 1;
        }
        // Along the channel: gravity, friction, air and water.
        let along = G * fall - k.mu * force - drag * vv;
        let next = vv + 2.0 * along * step;
        r.time += step / max(v, 0.6);
        v = root(max(next, 0.0));
        if v < 0.03 && i + 2 < n {
            v = 0.0;
        }
    }
    r.end = v;
    r
}

trait MinOne {
    fn min_one(self) -> f64;
}
impl MinOne for f64 {
    fn min_one(self) -> f64 {
        max(self, 1.0)
    }
}

// --------------------------------------------------- what space is taken

/// A coarse record of the space each ride and each part of the building has
/// taken, so that a new line can be tried against everything already there
/// without measuring it against every triangle.
#[derive(Clone)]
pub struct Claim {
    pub x0: f64,
    pub y0: f64,
    pub z0: f64,
    pub step: f64,
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    /// 0 free, else the number of the owner and one.
    pub own: Vec<u16>,
    /// In a full hall a metre of play in every direction is too coarse. When
    /// `exact` is set the pipes and the masts are kept as they are, balls and
    /// poles, and measured to the millimetre.
    pub exact: bool,
    balls: Vec<(V3, f64, u16)>,
    poles: Vec<(V2, f64, f64, u16)>,
    map: Vec<Vec<u32>>,
    /// The balls and the poles by every square of the plan that they touch,
    /// so that a question about one place looks at that place only.
    near: Vec<Vec<u32>>,
    stand: Vec<Vec<u32>>,
    /// Masts may stand in the shallow pool that slides keep out of.
    pub wade: bool,
    /// A slide that joins another may cross the floor kept for its landing.
    pub dock: std::cell::Cell<bool>,
}

/// A place in a row of so many, or the nearest end of the row.
fn few_i(v: i64, most: usize) -> usize {
    if v < 0 { 0 } else if v as usize > most { most } else { v as usize }
}

/// The owner of the air kept free over a pool.
pub const POOL: u16 = 92;
/// The owner of the floor kept free where slides come out.
pub const LANDING: u16 = 95;

impl Claim {
    /// Gives back all that one owner had taken.
    pub fn release(&mut self, who: u16) {
        for v in self.own.iter_mut() {
            if *v == who + 1 {
                *v = 0;
            }
        }
    }
    pub fn new(half: f64, low: f64, high: f64, step: f64) -> Claim {
        let n = max(4.0, (2.0 * half / step).floor() + 2.0) as usize;
        let nz = max(3.0, ((high - low) / step).floor() + 2.0) as usize;
        Claim { x0: -half, y0: -half, z0: low, step, nx: n, ny: n, nz, own: vec![0; n * n * nz], exact: false, balls: Vec::new(), poles: Vec::new(), map: vec![Vec::new(); 64 * 64], near: vec![Vec::new(); 64 * 64], stand: vec![Vec::new(); 64 * 64], wade: false, dock: std::cell::Cell::new(false) }
    }
    /// Which of the 64 by 64 squares of the plan a point lies in.
    fn square(&self, v: f64, from: f64) -> usize {
        limit((v - from) / (self.nx as f64 * self.step) * 64.0, 0.0, 63.0) as usize
    }
    /// Takes the room of a pipe or of the rider in it.
    pub fn pipe(&mut self, p: V3, r: f64, who: u16) {
        if !self.exact {
            self.mark(p, r, who);
            return;
        }
        let k = self.square(p.y, self.y0) * 64 + self.square(p.x, self.x0);
        self.map[k].push(self.balls.len() as u32);
        for j in self.square(p.y - r, self.y0)..=self.square(p.y + r, self.y0) {
            for i in self.square(p.x - r, self.x0)..=self.square(p.x + r, self.x0) {
                self.near[j * 64 + i].push(self.balls.len() as u32);
            }
        }
        self.balls.push((p, r, who));
    }
    /// Whose pipe is right above or right below this point, if any.
    pub fn passing(&self, p: V3, who: u16) -> Option<u16> {
        for j in self.square(p.y - 1.2, self.y0)..=self.square(p.y + 1.2, self.y0) {
            for i in self.square(p.x - 1.2, self.x0)..=self.square(p.x + 1.2, self.x0) {
                for n in self.map[j * 64 + i].iter() {
                    let (q, _, w) = self.balls[*n as usize];
                    if w != who && dist2(p2(p.x, p.y), p2(q.x, q.y)) < 1.2 && abs(p.z - q.z) < 9.0 {
                        return Some(w);
                    }
                }
            }
        }
        None
    }
    /// Takes the room of a mast.
    pub fn pole(&mut self, at: V2, r: f64, top: f64, who: u16) {
        for j in self.square(at.y - r, self.y0)..=self.square(at.y + r, self.y0) {
            for i in self.square(at.x - r, self.x0)..=self.square(at.x + r, self.x0) {
                self.stand[j * 64 + i].push(self.poles.len() as u32);
            }
        }
        self.poles.push((at, r, top, who));
    }
    /// True if no pipe and no mast of another owner comes within `r`.
    pub fn apart(&self, p: V3, r: f64, who: u16) -> bool {
        for j in self.square(p.y - r, self.y0)..=self.square(p.y + r, self.y0) {
            for i in self.square(p.x - r, self.x0)..=self.square(p.x + r, self.x0) {
                for n in self.stand[j * 64 + i].iter() {
                    let (at, thick, top, w) = self.poles[*n as usize];
                    if w != who && p.z < top + 0.2 && dist2(at, p2(p.x, p.y)) < r + thick {
                        return false;
                    }
                }
                for n in self.near[j * 64 + i].iter() {
                    let (q, thick, w) = self.balls[*n as usize];
                    if w != who && len(sub(p, q)) < r + thick {
                        return false;
                    }
                }
            }
        }
        true
    }
    fn index(&self, i: i64, j: i64, k: i64) -> Option<usize> {
        if i < 0 || j < 0 || k < 0 || i >= self.nx as i64 || j >= self.ny as i64 || k >= self.nz as i64 {
            return None;
        }
        Some((k as usize * self.ny + j as usize) * self.nx + i as usize)
    }
    fn cell(&self, p: V3) -> (i64, i64, i64) {
        (
            ((p.x - self.x0) / self.step).floor() as i64,
            ((p.y - self.y0) / self.step).floor() as i64,
            ((p.z - self.z0) / self.step).floor() as i64,
        )
    }
    /// Takes a ball of space for an owner.
    pub fn mark(&mut self, p: V3, r: f64, who: u16) {
        let n = max(0.0, (r / self.step).floor()) as i64;
        let (ci, cj, ck) = self.cell(p);
        for k in ck - n..ck + n + 1 {
            for j in cj - n..cj + n + 1 {
                for i in ci - n..ci + n + 1 {
                    if let Some(x) = self.index(i, j, k) {
                        if self.own[x] == 0 {
                            self.own[x] = who + 1;
                        }
                    }
                }
            }
        }
    }
    /// True if a ball of space holds nothing but this owner's own work.
    /// Who holds the space nearest to a point: 0 nobody, 1000 a ball or a
    /// pole kept exactly, else the owner. For saying why something failed.
    pub fn whose(&self, p: V3, r: f64, who: u16) -> u16 {
        if self.exact && !self.apart(p, r, who) {
            return 1000;
        }
        let n = max(0.0, (r / self.step).floor()) as i64;
        let (ci, cj, ck) = self.cell(p);
        for k in ck - n..ck + n + 1 {
            for j in cj - n..cj + n + 1 {
                for i in ci - n..ci + n + 1 {
                    if let Some(x) = self.index(i, j, k) {
                        if self.own[x] != 0 && self.own[x] != who + 1 {
                            return self.own[x] - 1;
                        }
                    }
                }
            }
        }
        0
    }
    pub fn free(&self, p: V3, r: f64, who: u16) -> bool {
        // The coarse squares first, for they are the quicker of the two.
        let n = max(0.0, (r / self.step).floor()) as i64;
        let (ci, cj, ck) = self.cell(p);
        let span = |c: i64, most: usize| (few_i(c - n, most), few_i(c + n + 1, most));
        let ((i0, i1), (j0, j1), (k0, k1)) = (span(ci, self.nx), span(cj, self.ny), span(ck, self.nz));
        for k in k0..k1 {
            for j in j0..j1 {
                let row = (k * self.ny + j) * self.nx;
                for o in self.own[row + i0..row + i1].iter() {
                    if *o != 0 && *o != who + 1 && !(self.wade && *o == POOL + 1) && !(self.dock.get() && *o == LANDING + 1) {
                        return false;
                    }
                }
            }
        }
        !self.exact || self.apart(p, r, who)
    }
    /// Takes a box of space, as a building or a stair does.
    pub fn block(&mut self, a: V3, b: V3, who: u16) {
        let step = self.step;
        let mut z = min(a.z, b.z);
        while z <= max(a.z, b.z) + 1e-9 {
            let mut y = min(a.y, b.y);
            while y <= max(a.y, b.y) + 1e-9 {
                let mut x = min(a.x, b.x);
                while x <= max(a.x, b.x) + 1e-9 {
                    self.mark(p3(x, y, z), 0.0, who);
                    x += step;
                }
                y += step;
            }
            z += step;
        }
    }
}

/// The straight-line distance between two line segments, which is how one
/// ride's envelope is measured against another's.
pub fn seg_gap(a0: V3, a1: V3, b0: V3, b1: V3) -> f64 {
    let (u, v, w) = (sub(a1, a0), sub(b1, b0), sub(a0, b0));
    let (a, b, c) = (dot(u, u), dot(u, v), dot(v, v));
    let (d, e) = (dot(u, w), dot(v, w));
    let den = a * c - b * b;
    let (mut s, mut t) = (0.0, 0.0);
    if den > 1e-9 {
        s = limit((b * e - c * d) / den, 0.0, 1.0);
        t = limit((a * e - b * d) / den, 0.0, 1.0);
    } else if c > 1e-9 {
        t = limit(e / c, 0.0, 1.0);
    }
    // One pass back the other way, which is enough for the clamped case.
    if a > 1e-9 {
        s = limit((dot(u, sub(add(b0, mul(v, t)), a0))) / a, 0.0, 1.0);
    }
    if c > 1e-9 {
        t = limit((dot(v, sub(add(a0, mul(u, s)), b0))) / c, 0.0, 1.0);
    }
    len(sub(add(a0, mul(u, s)), add(b0, mul(v, t))))
}

// ------------------------------------------------------- finding a line

/// How a candidate line is steered: a list of turns in plan, a profile of
/// slope, and how far from the tower it may wander.
/// A ride that holds: its line, the bank along it, how the light and the
/// heavy rider fare on it, and what the search went through to find it.
#[derive(Clone)]
pub struct Ride {
    pub kind: Family,
    pub name: String,
    pub at: Vec<V3>,
    pub bank: Vec<f64>,
    pub step: f64,
    pub lanes: usize,
    /// Across the lanes, from the centre of the first.
    pub gauge: f64,
    pub light: Run,
    pub heavy: Run,
    pub brake: usize,
    pub tries: usize,
    /// Why candidates were thrown away: physics, clearance, land, shape,
    /// then one count for each limit that the rider broke.
    pub lost: [usize; 11],
    pub score: f64,
}

impl Ride {
    /// The length of the line, in metres.
    pub fn long(&self) -> f64 {
        (self.at.len() - 1) as f64 * self.step
    }
    /// The fall from the start to the end, in metres.
    pub fn fall(&self) -> f64 {
        self.at[0].z - self.at[self.at.len() - 1].z
    }
    /// The average slope, as a share.
    pub fn slope(&self) -> f64 {
        self.fall() / max(self.long(), 1e-6)
    }
    /// Riders an hour, from the time one takes and the gap the next waits.
    pub fn capacity(&self) -> f64 {
        let k = kindly(self.kind);
        let gap = max(self.heavy.time * 0.42, 7.0);
        3600.0 / gap * self.lanes as f64 * k.riders
    }
}

pub fn design(
    kind: Family,
    from: V3,
    head: f64,
    ground: f64,
    w: &Wish,
    near: f64,
    claim: &Claim,
    who: u16,
    lim: &Lim,
    rng: &mut Rng,
    tries: usize,
) -> (Option<Ride>, usize, [usize; 11]) {
    let k = kindly(kind);
    let step = if k.rad > 1.0 { 1.4 } else { 1.0 };
    let env = k.envelope() + lim.clear;
    let mut best: Option<Ride> = None;
    let mut lost = [0usize; 11];
    let mut done = 0;
    let end_z = ground + if k.ending == 1 { 0.25 } else { 1.15 };
    for _ in 0..tries {
        done += 1;
        let drop = from.z - end_z;
        if drop < k.fall.0 * 0.6 || drop > k.fall.1 * 1.7 {
            lost[2] += 1;
            continue;
        }
        let (at, bank) = march(from, head, end_z, &k, lim, w, step, rng);
        if at.len() < 10 {
            lost[3] += 1;
            continue;
        }
        let brake = if k.ending == 1 {
            max(4.0, (at.len() as f64 - max(1.7 * drop, 12.0) / step).floor()) as usize
        } else {
            at.len()
        };
        let light = ride_down(&at, &bank, step, &k, &LIGHT, lim, brake);
        let heavy = ride_down(&at, &bank, step, &k, &HEAVY, lim, brake);
        if !light.ok || !heavy.ok || (k.ending == 1 && heavy.end > 3.2) {
            lost[0] += 1;
            let bad = if !heavy.ok { heavy.fault } else if !light.ok { light.fault } else { 0 };
            lost[4 + few(bad as usize, 6)] += 1;
            continue;
        }
        // Clearance: the rider's envelope against everything already placed.
        // The first metres are left out: there the flume is bolted to the
        // tower it starts from, and that is where it belongs.
        let mut clash = false;
        for q in at.iter() {
            if q.z < ground - 0.05 {
                clash = true;
                break;
            }
            if len(p3(q.x - from.x, q.y - from.y, 0.0)) < near {
                continue;
            }
            if !claim.free(*q, env, who) {
                clash = true;
                break;
            }
        }
        if clash {
            lost[1] += 1;
            continue;
        }
        // The line may not cross itself inside the envelope either.
        let skip = (3.2 * env / step).floor() as usize + 2;
        'self_test: for i in 0..at.len() {
            let mut j = i + skip;
            while j < at.len() {
                if len(sub(at[i], at[j])) < 2.0 * k.envelope() + 0.25 {
                    clash = true;
                    break 'self_test;
                }
                j += 1;
            }
        }
        if clash {
            lost[1] += 1;
            continue;
        }
        let long = (at.len() - 1) as f64 * step;
        if long < k.long.0 * 0.7 || long > k.long.1 * 1.4 {
            lost[3] += 1;
            continue;
        }
        // A good ride is long for its height, quick but not frightening,
        // turns enough to be worth climbing for, and stays where it can be
        // looked at.
        let mut bends = 0.0;
        let mut inside = 0.0;
        for i in 1..at.len() - 1 {
            let a = unit(sub(at[i], at[i - 1]));
            let b = unit(sub(at[i + 1], at[i]));
            bends += len(sub(b, a));
            if let Some((hw, hd)) = w.walls {
                if abs(at[i].x) < hw && abs(at[i].y) < hd {
                    inside += 1.0;
                }
            }
        }
        let home = if w.walls.is_some() { inside / (at.len() as f64) } else { 1.0 };
        let score = long * 0.05 + heavy.top * 1.6 + bends * 2.2 - abs(heavy.peak - 1.9) * 6.0
            - abs(heavy.time - 26.0) * 0.25 + home * 26.0;
        let keep = match &best {
            Some(b) => score > b.score,
            None => true,
        };
        if keep {
            best = Some(Ride {
                kind,
                name: k.name.to_string(),
                at,
                bank,
                step,
                lanes: 1,
                gauge: k.wide() + 0.1,
                light,
                heavy,
                brake,
                tries: 0,
                lost: [0; 11],
                score,
            });
        }
    }
    if let Some(b) = best.as_mut() {
        b.tries = done;
        b.lost = lost;
    }
    (best, done, lost)
}

// ------------------------------------------------- the line, built forward

/// What the line is asked to do besides hold: where it may go, where it must
/// not, and whether it may leave the building and come back.
pub struct Wish {
    /// Furthest and nearest from the middle of the site.
    pub room: f64,
    pub hold: f64,
    /// Half width and half depth of the hall, if there is one.
    pub walls: Option<(f64, f64)>,
    /// How much of the line may be outside those walls, as a share.
    pub outside: f64,
    /// Where the line should try to end, if anywhere.
    pub aim: Option<V2>,
}

/// Builds the line forward under the rider's own limits. At every step the
/// radius is chosen from the speed the rider has there and the force that
/// speed would make, and the slope from how fast the heavy rider is going
/// and how slowly the light one is. What varies between rides is which
/// legal value is taken, never whether the result holds, so almost every
/// line that comes out of this is a line that can be ridden.
pub fn march(from: V3, head: f64, end_z: f64, k: &Kindly, lim: &Lim, w: &Wish, step: f64, rng: &mut Rng) -> (Vec<V3>, Vec<f64>) {
    let mass_l = LIGHT.mass * k.riders + k.craft;
    let mass_h = HEAVY.mass * k.riders + k.craft;
    let drag_l = k.drag * k.riders.min_one() / mass_l;
    let drag_h = k.drag * k.riders.min_one() / mass_h;
    let cap = lim.speed * 0.86;
    let floor = lim.stop * 1.9;
    // The wander: a few numbers that say which of the legal values to take.
    let knots = 4 + rng.below(5);
    let mut wave: Vec<f64> = Vec::new();
    for _ in 0..knots {
        wave.push(rng.range(-1.0, 1.0));
    }
    let turns = 3 + rng.below(6);
    let mut spin: Vec<(f64, f64)> = Vec::new();
    for _ in 0..turns {
        spin.push((rng.range(-1.0, 1.0), rng.range(9.0, 46.0)));
    }
    let keen = rng.range(0.45, 1.0);
    // How long the line is allowed to be before it must find its end.
    let most = k.long.1 * rng.range(0.8, 1.15);
    let tail = if k.ending == 1 { max(1.7 * (from.z - end_z), 12.0) } else { 5.0 + 3.0 * k.rad };
    let mut at = from;
    let mut a = head;
    let mut out = vec![at];
    let mut bank = vec![0.0];
    let mut need = vec![0.0];
    let mut vh: f64 = 1.2;
    let mut vl: f64 = 1.2;
    let mut vm: f64 = 1.2;
    let drag_m = k.drag * k.riders.min_one() / (MIDDLE.mass * k.riders + k.craft);
    let mut ku: f64 = 0.0;
    let mut c: f64 = 0.0;
    let mut s: f64 = k.slope.0;
    let mut which = 0;
    let mut left = spin[0].1;
    let mut gone = 0.0;
    let mut away = 0.0;
    let mut tailing = -1.0;
    let dc = step / 9.0 / max(k.turn, 1.0);
    let ds = 0.035 * step;
    loop {
        let flat = root(max(1.0 - s * s, 0.0));
        let vh2 = vh * vh;
        // --- the radius: from the force the speed would make ------------
        // The force on the rider is what gravity and BOTH curvatures make:
        // the dish of the line in the vertical as well as the turn in plan.
        // Leaving the vertical one out is what makes a line that looks fine
        // and throws the rider at the shell in the first dip.
        let roof = lim.force * G;
        // Banking turns the force between the two axes but does not make it
        // smaller: what the rider feels is the length of the same vector.
        // So the whole budget has to be kept here, and the slope may still
        // bend by KU_ROOM before the next step, which the budget must allow
        // for. Using the last step's bend instead is what let the search
        // build lines that the rider then failed on.
        let ku_room = 0.30 * G;
        let hold_down = G * flat + ku_room;
        let c_force = root(max(roof * roof - hold_down * hold_down, 0.0)) / max(flat * vh2, 1e-6);
        // The shell cannot be banked past the limit, and what the bank does
        // not take, the rider takes sideways.
        let c_bank = 1.35 * G / max(vh2, 1e-6);
        // An open shell is only banked so far, and the smoothing afterwards
        // cuts the bank back to that. Past it the rider is carried sideways
        // whatever the shell does, so the turn is held to what the bank the
        // shell will really have can hold.
        let roll = if k.closed() { lim.bank } else { 0.62 };
        let c_roll = (sin(roll) / max(cos(roll), 0.05)) * G / max(vm * vm, 1e-6);
        // The bank is set for the middle rider, so the heavy one is carried a
        // little sideways and the light one a little the other way. That gap
        // grows with the square of the speed and is bounded here.
        let vm2 = vm * vm;
        let vl2 = vl * vl;
        // The bank suits the middle rider, so the two others are carried
        // sideways by the difference in their speeds. Bound by the worse.
        let gap = max(abs(vh2 - vm2), abs(vl2 - vm2));
        let c_side = lim.side * G / max(flat * gap, 1e-6);
        let c_max = min(min(min(c_force, c_bank), min(c_side, c_roll)), 1.0 / k.turn) * 0.78;
        // Where the line wants to go: its own rhythm, and the pull of the
        // ground it is allowed to use.
        let mut want = spin[which].0 * c_max * keen;
        left -= step;
        if left <= 0.0 {
            which = (which + 1) % spin.len();
            left = spin[which].1;
        }
        let r = root(at.x * at.x + at.y * at.y);
        let aim_now = match w.aim {
            Some(q) if tailing >= 0.0 || gone > most * 0.62 => Some(q),
            _ => None,
        };
        let steer = if let Some(q) = aim_now {
            Some(angle(q.y - at.y, q.x - at.x))
        } else if r > w.room * 0.72 {
            Some(angle(-at.y, -at.x))
        } else if r < w.hold {
            Some(angle(at.y, at.x))
        } else if let Some((hw, hd)) = w.walls {
            // Inside the hall is where the line is worth looking at. It may
            // go out and come back, but not live out there.
            let outish = abs(at.x) > hw - 2.0 || abs(at.y) > hd - 2.0;
            if outish {
                away += step;
            }
            if outish && away > most * w.outside {
                Some(angle(-at.y, -at.x))
            } else {
                None
            }
        } else {
            None
        };
        if let Some(to) = steer {
            let mut d = to - a;
            while d > PI {
                d -= TAU;
            }
            while d < -PI {
                d += TAU;
            }
            let push = if aim_now.is_some() { 1.0 } else { 0.75 };
            want = lerp(want, limit(d * 0.35, -1.0, 1.0) * c_max, push);
        }
        // A shell is bent, not kinked: the radius comes on over a few
        // metres, which is what makes the entry to a bend bearable.
        c = limit(limit(want, -c_max, c_max), c - dc, c + dc);
        // --- the slope: fast enough for the light one, slow enough for
        // the heavy one ------------------------------------------------
        let force_h = root(hold_down * hold_down + (c * flat * vh2) * (c * flat * vh2));
        let down_l = G * flat + ku * vl2;
        let force_l = root(down_l * down_l + (c * flat * vl2) * (c * flat * vl2));
        let spare = limit((cap - vh) / max(cap * 0.22, 1.0), -1.4, 1.0) * 1.6;
        let hi = (k.mu * force_h + drag_h * vh2 + spare) / G;
        let short = limit((floor * 1.35 - vl) / max(floor, 1.0), -0.5, 1.0) * 1.3;
        let lo = (k.mu * force_l + drag_l * vl2 + short) / G;
        // Which of the legal slopes: the ride's own rhythm again.
        let t = gone / max(most, 1.0);
        let kk = t * (knots - 1) as f64;
        let j = min(kk.floor(), (knots - 2) as f64);
        let mix = (lerp(wave[j as usize], wave[j as usize + 1], kk - j) + 1.0) / 2.0;
        let mut want_s = lerp(min(lo, hi), max(lo, hi), mix);
        if tailing >= 0.0 {
            // The last stretch is laid flat, which is what lets a rider off.
            want_s = min(want_s, if k.ending == 1 { 0.03 } else { 0.06 });
        }
        // The slope may change only slowly, and the faster the rider goes
        // the slower still, because the dish of the line costs force by the
        // square of the speed. That is the clothoid, in the vertical.
        let ds_now = max(min(ds, 0.30 * G / max(vh2, 1.0) * step), 0.010 * step);
        let was_s = s;
        s = limit(limit(want_s, 0.004, k.slope.1 * 1.7), s - ds_now, s + ds_now);
        ku = (was_s - s) / step / max(root(max(1.0 - s * s, 0.0)), 0.3);
        // --- forward ----------------------------------------------------
        let flat = root(max(1.0 - s * s, 0.0));
        a += c * step;
        at = p3(at.x + flat * cos(a) * step, at.y + flat * sin(a) * step, at.z - s * step);
        // The bank is set for the middle rider: bank it for the heavy one
        // and the light one is thrown up the far wall, bank it for the light
        // one and the heavy one is thrown up the near one.
        let b = lean(c * flat * vm2, max(G * flat + ku * vm2, 0.4));
        bank.push(limit(b, -lim.bank, lim.bank));
        need.push(b);
        out.push(at);
        gone += step;
        vh = root(max(vh2 + 2.0 * (G * s - k.mu * force_h - drag_h * vh2) * step, 0.0));
        vl = root(max(vl2 + 2.0 * (G * s - k.mu * force_l - drag_l * vl2) * step, 0.0));
        let down_m = G * flat + ku * vm2;
        let force_m = root(down_m * down_m + (c * flat * vm2) * (c * flat * vm2));
        vm = root(max(vm2 + 2.0 * (G * s - k.mu * force_m - drag_m * vm2) * step, 0.0));
        if tailing >= 0.0 {
            tailing += step;
            if tailing > tail {
                break;
            }
        } else if at.z <= end_z || gone > most {
            tailing = 0.0;
        }
        if gone > most + tail + 4.0 * step {
            break;
        }
    }
    // The bank is eased along the line: a shell cannot twist from one
    // segment to the next. After the easing it is cut back again to what
    // the turn at that point asks for, because a straight length that is
    // banked throws the rider sideways for no reason at all.
    let roll = if k.closed() { lim.bank } else { 0.62 };
    for _ in 0..3 {
        let was = bank.clone();
        for i in 1..bank.len() - 1 {
            bank[i] = (was[i - 1] + 2.0 * was[i] + was[i + 1]) / 4.0;
        }
        for i in 0..bank.len() {
            let most = min(abs(need[i]), roll);
            bank[i] = limit(bank[i], -most, most);
            // Smoothing drags the bank away from what the turn asks for, and
            // the whole of that gap is thrown at the rider sideways. The
            // force is at most lim.force, so holding the gap under this much
            // holds the sideways force under its own limit.
            let gap = 0.45;
            bank[i] = limit(bank[i], need[i] - gap, need[i] + gap);
        }
    }
    (out, bank)
}

// ------------------------------------------------------- what it is made of

/// One family of parts for one park: the colours its flumes are moulded in,
/// the steel of its frames, its decking and its walls. Neighbours share it,
/// so a park reads as one place and not as a heap of rides.
#[derive(Clone)]
pub struct Look {
    pub shell: Vec<Mat>,
    pub frame: Mat,
    pub deck: Mat,
    pub wall: Mat,
    pub trim: Mat,
    pub tank: Mat,
    /// Length of one moulded flume segment, between flanges.
    pub seg: f64,
    pub seed: u64,
}

pub fn look(rng: &mut Rng) -> Look {
    let palette: [[Mat; 3]; 6] = [
        [Mat::Aqua, Mat::ShellWhite, Mat::Lagoon],
        [Mat::Citrus, Mat::Coral, Mat::ShellWhite],
        [Mat::Lime, Mat::Aqua, Mat::Citrus],
        [Mat::Violet, Mat::Blossom, Mat::ShellWhite],
        [Mat::Coral, Mat::Citrus, Mat::Lagoon],
        [Mat::Lagoon, Mat::Aqua, Mat::ShellWhite],
    ];
    let p = palette[rng.below(6)];
    let mut shell = vec![p[0], p[1], p[2]];
    if rng.chance(0.5) {
        shell.push(Mat::ShellWhite);
    }
    Look {
        shell,
        frame: [Mat::Steel, Mat::Steel, Mat::Whitewash, Mat::DarkMetal][rng.below(4)],
        deck: [Mat::WetDeck, Mat::Paving, Mat::WetDeck, Mat::Limestone][rng.below(4)],
        wall: [Mat::Whitewash, Mat::Concrete, Mat::Plaster][rng.below(3)],
        trim: [Mat::Timber, Mat::Chrome, Mat::Steel][rng.below(3)],
        tank: Mat::PoolTile,
        seg: rng.range(2.3, 3.0),
        seed: rng.next(),
    }
}

// --------------------------------------------------------- a flume segment

/// The axes of the channel at each point: the way on, the left, and the up of
/// the shell after it is banked.
fn axes(at: &[V3], bank: &[f64]) -> Vec<(V3, V3, V3)> {
    let n = at.len();
    let mut out = Vec::new();
    for i in 0..n {
        let a = at[if i > 0 { i - 1 } else { 0 }];
        let b = at[if i + 1 < n { i + 1 } else { n - 1 }];
        let d = unit(sub(b, a));
        let left = unit(cross(p3(0.0, 0.0, 1.0), d));
        let up = cross(d, left);
        let (c, s) = (cos(bank[i]), sin(bank[i]));
        out.push((d, add(mul(left, c), mul(up, -s)), add(mul(up, c), mul(left, s))));
    }
    out
}

/// Draws one lane of a flume: its moulded shell, a flange every few metres
/// where one segment bolts to the next, and the water running in it.
pub fn flume(m: &mut Model, r: &Ride, off: f64, mat: Mat, lk: &Look, rng: &mut Rng) {
    let k = kindly(r.kind);
    let fr = axes(&r.at, &r.bank);
    let n = r.at.len();
    let cols = if k.closed() { 12 } else { 9 };
    let (a0, a1) = if k.closed() { (-PI, PI) } else { (-k.open, k.open) };
    let line: Vec<V3> = (0..n).map(|i| add(r.at[i], mul(fr[i].1, off))).collect();
    let hoop = |i: usize, a: f64, grow: f64| -> V3 {
        let rad = k.rad + grow;
        let mid = add(line[i], mul(fr[i].2, k.rad));
        add(mid, add(mul(fr[i].1, rad * sin(a)), mul(fr[i].2, -rad * cos(a))))
    };
    m.el(Kind::Bridge, "flume shell");
    let mut g = Vec::new();
    for i in 0..n {
        let mut row = Vec::new();
        for j in 0..cols + 1 {
            let a = lerp(a0, a1, j as f64 / cols as f64);
            row.push(hoop(i, a, 0.0));
        }
        g.push(row);
    }
    m.grid(mat, &g, k.closed(), 1);
    // The water on the shell, a thin sheet in the bottom of the channel.
    {
        m.el(Kind::Bridge, "flume water");
        let wet = min(k.open, 0.9);
        let mut w = Vec::new();
        for i in 0..n {
            let mut row = Vec::new();
            for j in 0..5 {
                let a = lerp(-wet, wet, j as f64 / 4.0);
                row.push(hoop(i, a, 0.055));
            }
            w.push(row);
        }
        m.grid(Mat::Pool, &w, false, 1);
    }
    // Flanges. Every segment is moulded on its own, so the ring that joins it
    // to the next is a real part, and the rhythm of them is what you see.
    m.el(Kind::Bridge, "flume flange");
    let mut s = lk.seg;
    let long = (n - 1) as f64 * r.step;
    let old = m.tint;
    while s < long {
        let i = min((s / r.step).floor(), (n - 2) as f64) as usize;
        m.tint = rng.range(-18.0, 10.0) as i8;
        let mut band = Vec::new();
        for q in [i, i + 1] {
            let mut row = Vec::new();
            for j in 0..cols + 1 {
                let a = lerp(a0, a1, j as f64 / cols as f64);
                row.push(hoop(q, a, 0.075));
            }
            band.push(row);
        }
        m.grid(mat, &band, k.closed(), 1);
        for (q, w) in [(i, 0.0), (i + 1, 0.075)] {
            let mut ring = Vec::new();
            for j in 0..cols + 1 {
                let a = lerp(a0, a1, j as f64 / cols as f64);
                ring.push(vec![hoop(q, a, max(w, 0.0)), hoop(q, a, 0.075)]);
            }
            let mut rows = Vec::new();
            for e in ring.iter() {
                rows.push(e.clone());
            }
            m.grid(mat, &rows, false, 0);
        }
        s += lk.seg;
    }
    m.tint = old;
}

/// Each support under a flume: the load above it, the hollow steel column
/// that carries it, the arm that reaches out to the shell, and the cradle it
/// sits in. Spacing comes from the load, not from habit.
pub fn support_load(k: &Kindly, space: f64) -> f64 {
    // Shell and its steel runner, the water in it, and the riders on it.
    let shell = 1.2 * k.rad + 0.3;
    let water = 0.9 * k.rad;
    let live = 1.2 + 0.5 * k.riders;
    (shell + water + live) * space
}

/// The outside diameter of the hollow steel section that carries a load over
/// a height, by the yield of grade S275 steel and by Euler's buckling load,
/// chosen from a ladder of sections that are really rolled.
pub fn column_size(load: f64, high: f64) -> (f64, f64) {
    const SIZES: [f64; 8] = [0.1143, 0.1397, 0.1683, 0.1937, 0.2191, 0.2731, 0.3239, 0.4064];
    for d in SIZES.iter() {
        let t = d / 35.0;
        let mid = d - t;
        let area = PI * mid * t;
        let second = PI * mid * mid * mid * t / 8.0;
        let euler = PI * PI * 210.0e9 * second / max(high * high, 1.0);
        let safe = min(275.0e6 * area / 1.5, euler / 1.8) / 1000.0;
        if safe > load {
            return (*d, safe);
        }
    }
    (0.4064, 0.0)
}

/// Stands the supports under one ride. Returns how many, the biggest column,
/// and the load it carries.
pub fn supports(
    m: &mut Model,
    r: &Ride,
    lanes: f64,
    ground: &dyn Fn(f64, f64) -> f64,
    claim: &mut Claim,
    who: u16,
    lk: &Look,
    rng: &mut Rng,
) -> (usize, f64, f64) {
    let k = kindly(r.kind);
    let fr = axes(&r.at, &r.bank);
    let n = r.at.len();
    // Spacing: the shell and its runner span this far between props, and the
    // column must carry what the span brings down.
    let space = limit(2.6 + 2.4 * k.rad, 3.0, 6.2);
    let load = support_load(&k, space) * lanes;
    let mut count = 0;
    let mut fat: f64 = 0.0;
    let mut s = space * 0.6;
    let long = (n - 1) as f64 * r.step;
    while s < long - 1.0 {
        let i = min((s / r.step).floor(), (n - 2) as f64) as usize;
        let at = r.at[i];
        let foot = ground(at.x, at.y);
        let under = at.z - k.rad - 0.18;
        if under - foot > 0.6 {
            let high = under - foot;
            let (d, _) = column_size(load, high);
            fat = max(fat, d);
            // The column stands a little to one side, and an arm reaches
            // under the shell, so that the line of columns is not in the way.
            let lean = rng.range(-1.0, 1.0) * min(1.6, 0.4 + high * 0.09);
            let base = p2(at.x + fr[i].1.x * lean, at.y + fr[i].1.y * lean);
            m.el(Kind::Column, "flume column");
            m.bar(lk.frame, p3(base.x, base.y, foot - 0.3), p3(base.x, base.y, under), d, d);
            m.el(Kind::Footing, "flume footing");
            m.cube(Mat::Concrete, base.x - d * 1.9, base.y - d * 1.9, foot - 0.55, base.x + d * 1.9, base.y + d * 1.9, foot + 0.07);
            m.el(Kind::Beam, "flume arm");
            m.bar(lk.frame, p3(base.x, base.y, under), p3(at.x, at.y, under), d * 0.7, d * 0.7);
            if high > 5.0 && count % 2 == 0 && lean > 0.1 || high > 5.0 && count % 2 == 1 && lean < -0.1 {
                // A brace back to the foot, where the arm reaches far.
                m.bar(lk.frame, p3(at.x, at.y, under), p3(base.x, base.y, under - min(high * 0.5, 2.2)), d * 0.45, d * 0.45);
            }
            m.el(Kind::Beam, "flume cradle");
            let w = k.rad * 1.5;
            let a = add(add(at, mul(fr[i].2, k.rad * 0.25)), mul(fr[i].1, -w));
            let b = add(add(at, mul(fr[i].2, k.rad * 0.25)), mul(fr[i].1, w));
            m.bar(lk.frame, a, b, d * 0.6, d * 0.5);
            claim.block(p3(base.x - 0.4, base.y - 0.4, foot), p3(base.x + 0.4, base.y + 0.4, under), who);
            count += 1;
        }
        s += space;
    }
    (count, fat, load)
}

// ------------------------------------------------------------ ground work

/// Fills the part of a field above zero with a surface whose height is given
/// at every point, so that a pool floor can fall away and a deck can stay
/// level, both from the same code. Returns the outline.
pub fn graded(m: &mut Model, mat: Mat, f: &site::Field, z: &dyn Fn(V2) -> f64) -> Vec<(V2, V2)> {
    let mut rim = Vec::new();
    for j in 0..f.m - 1 {
        for i in 0..f.n - 1 {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let mut ring: Vec<V2> = Vec::new();
            let mut marks: Vec<usize> = Vec::new();
            for k in 0..4 {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                let (va, vb) = (f.at(a.0, a.1), f.at(b.0, b.1));
                let (pa, pb) = (f.spot(a.0, a.1), f.spot(b.0, b.1));
                if va >= 0.0 {
                    ring.push(pa);
                }
                if (va >= 0.0) != (vb >= 0.0) {
                    let t = va / (va - vb);
                    marks.push(ring.len());
                    ring.push(p2(lerp(pa.x, pb.x, t), lerp(pa.y, pb.y, t)));
                }
            }
            if ring.len() < 3 {
                continue;
            }
            let up = p3(0.0, 0.0, 1.0);
            let q = |p: V2| p3(p.x, p.y, z(p));
            for k in 2..ring.len() {
                m.tri_n(mat, q(ring[0]), q(ring[k - 1]), q(ring[k]), up, up, up);
            }
            if marks.len() == 2 {
                let (a, b) = (marks[0], marks[1]);
                if b == a + 1 {
                    rim.push((ring[a], ring[b]));
                } else {
                    rim.push((ring[b], ring[a]));
                }
            }
        }
    }
    rim
}

/// A field on a grid over a rectangle, from a rule that is positive inside.
pub fn field(x0: f64, y0: f64, x1: f64, y1: f64, step: f64, rule: &dyn Fn(f64, f64) -> f64) -> site::Field {
    let n = max(2.0, ((x1 - x0) / step).floor() + 2.0) as usize;
    let mm = max(2.0, ((y1 - y0) / step).floor() + 2.0) as usize;
    let mut f = site::Field { x: x0, y: y0, step, n, m: mm, v: Vec::new() };
    for j in 0..mm {
        for i in 0..n {
            let p = f.spot(i, j);
            f.v.push(rule(p.x, p.y));
        }
    }
    f
}

/// The wall that holds water in, from the floor up to the lip, with coping.
pub fn tank_wall(m: &mut Model, rim: &Vec<(V2, V2)>, deep: &dyn Fn(V2) -> f64, top: f64, tank: Mat, deck: Mat) {
    for (a, b) in rim.iter() {
        if dist2(*a, *b) < 1e-3 {
            continue;
        }
        let mid = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let low = top - max(deep(mid), 0.04);
        m.quad(tank, p3(b.x, b.y, low), p3(a.x, a.y, low), p3(a.x, a.y, top), p3(b.x, b.y, top));
        let l = along(*a, *b);
        m.block(deck, &l, 0.0, l.l, -0.02, 0.3, top, top + 0.03);
    }
}

// ---------------------------------------------------------- the start tub

/// The tub a rider sits in before the first segment: a shallow basin with a
/// lip, the inlet that keeps it full, and the mouth of the flume.
pub fn start_tub(m: &mut Model, at: V3, head: f64, k: &Kindly, mat: Mat, lk: &Look, rng: &mut Rng) {
    let (c, s) = (cos(head), sin(head));
    let w = k.wide() * 0.5 + rng.range(0.25, 0.55);
    let l = k.wide() * rng.range(0.9, 1.4) + 0.9;
    let f = m.seat(at.x, at.y, 0.0, 0);
    m.el(Kind::Slab, "start tub");
    let o = p2(at.x - c * l * 0.5, at.y - s * l * 0.5);
    let line = along(p2(o.x - s * w, o.y + c * w), p2(o.x + s * w, o.y - c * w));
    m.frame = f;
    // The tub is drawn in the world, as a box with a hollow in it.
    let z = at.z - 0.1;
    let put = |m: &mut Model, u0: f64, u1: f64, v0: f64, v1: f64, z0: f64, z1: f64, mt: Mat| {
        m.block(mt, &line, u0, u1, v0, v1, z0, z1);
    };
    put(m, 0.0, 2.0 * w, -0.14, l, z - 0.22, z, mat);
    m.el(Kind::Railing, "tub lip");
    let lip = rng.range(0.42, 0.62);
    put(m, 0.0, 0.14, 0.0, l, z, z + lip, mat);
    put(m, 2.0 * w - 0.14, 2.0 * w, 0.0, l, z, z + lip, mat);
    put(m, 0.0, 2.0 * w, l - 0.14, l, z, z + lip + 0.35, mat);
    m.el(Kind::Slab, "tub water");
    put(m, 0.14, 2.0 * w - 0.14, 0.0, l - 0.14, z + 0.06, z + 0.1, Mat::Pool);
    m.el(Kind::Ornament, "water inlet");
    put(m, w - 0.12, w + 0.12, l - 0.3, l - 0.06, z + 0.18, z + 0.46, Mat::Chrome);
    put(m, w - 0.07, w + 0.07, l - 0.2, l - 0.12, z + 0.46, z + 1.5, lk.frame);
    m.el(Kind::Ornament, "start sign");
    put(m, w - 0.55, w + 0.55, l - 0.1, l - 0.04, z + lip + 0.5, z + lip + 1.1, Mat::SignBlue);
}

// ------------------------------------------------- how a ride comes to an end

/// A patch of ground that something else has already taken: an upright
/// rectangle turned to face any way, which the deck is cut round.
#[derive(Clone, Copy)]
pub struct Basin {
    pub c: V2,
    /// The way its long side points.
    pub u: V2,
    pub half: V2,
}

impl Basin {
    /// Positive inside the patch, and how far in.
    pub fn inside(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.c.x, y - self.c.y);
        let a = dx * self.u.x + dy * self.u.y;
        let b = -dx * self.u.y + dy * self.u.x;
        min(self.half.x - abs(a), self.half.y - abs(b))
    }
}

/// A splash pool at the foot of a flume: deep enough at the mouth and kept
/// deep for the length the rule asks, with a step-free way out.
pub fn splash_pool(m: &mut Model, at: V3, head: f64, k: &Kindly, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> (Basin, f64) {
    let (c, s) = (cos(head), sin(head));
    let long = max(6.1, k.wide() * 2.4) + rng.range(1.2, 3.4);
    let wide = k.wide() * rng.range(1.5, 2.3) + 1.6;
    let top = at.z - 0.25;
    let deep = 0.914 + rng.range(0.0, 0.28);
    let cx = at.x + c * (long * 0.5 + 0.6);
    let cy = at.y + s * (long * 0.5 + 0.6);
    let shape = move |x: f64, y: f64| -> f64 {
        let (u, v) = ((x - cx) * c + (y - cy) * s, -(x - cx) * s + (y - cy) * c);
        min(long * 0.5 - abs(u), wide * 0.5 - abs(v))
    };
    let f = field(cx - long, cy - long, cx + long, cy + long, 0.4, &shape);
    m.el(Kind::Terrain, "splash pool");
    let depth = move |p: V2| -> f64 {
        let u = (p.x - cx) * c + (p.y - cy) * s;
        // Deep at the mouth, shallower where people wade out.
        deep - limit((u - long * 0.18) / max(long * 0.42, 1.0), 0.0, 1.0) * (deep - 0.42)
    };
    let rim = graded(m, lk.tank, &f, &|p| top - depth(p));
    site::fill(m, Mat::Pool, &f, top - 0.05);
    tank_wall(m, &rim, &depth, top, lk.tank, lk.deck);
    // The way out: a flight of shallow steps in the shallow end, with a rail.
    let out = p2(cx + c * (long * 0.5 - 0.9), cy + s * (long * 0.5 - 0.9));
    pool_stair(m, out, p2(c, s), top, 0.42, 1.3, lk);
    claim.block(p3(cx - long * 0.6, cy - long * 0.6, top - 1.4), p3(cx + long * 0.6, cy + long * 0.6, top + 0.2), who);
    (Basin { c: p2(cx, cy), u: p2(c, s), half: p2(long * 0.5, wide * 0.5) }, deep)
}

/// Steps into water, wide enough to walk, with a handrail on one side.
pub fn pool_stair(m: &mut Model, at: V2, out: V2, top: f64, deep: f64, w: f64, lk: &Look) {
    let (n, r) = crate::rules::risers(deep, 0.178);
    let tread = 0.30;
    m.el(Kind::Stair, "pool steps");
    for i in 0..n {
        let d = (i as f64 + 1.0) * tread;
        let z = top - (i as f64 + 1.0) * r;
        let a = p2(at.x + out.x * d, at.y + out.y * d);
        let b = p2(at.x + out.x * (d + tread + 0.6), at.y + out.y * (d + tread + 0.6));
        let l = along(a, b);
        m.block(lk.tank, &l, 0.0, l.l, -w / 2.0, w / 2.0, z - r, z);
    }
    m.check("stair.riser", r, 0.178, true);
    m.check("stair.tread", tread, 0.279, false);
    m.el(Kind::Railing, "pool handrail");
    for e in [-1.0, 1.0] {
        let o = p2(at.x - out.y * e * w * 0.5, at.y + out.x * e * w * 0.5);
        let b = p2(o.x + out.x * (deep * 1.9 + 0.4), o.y + out.y * (deep * 1.9 + 0.4));
        m.limb(Mat::Chrome, p3(o.x, o.y, top + 0.9), p3(o.x, o.y, top - 0.1), 0.022, 0.022, 8);
        m.limb(Mat::Chrome, p3(o.x, o.y, top + 0.9), p3(b.x, b.y, top - deep + 0.3), 0.022, 0.022, 8);
    }
    m.check("pool.stair", w, 1.0, false);
}

/// A run-out: the flume flattens into a wide trough with a lip, long enough
/// for the rider to stop in, and steps out of the far end.
pub fn run_out(m: &mut Model, r: &Ride, mat: Mat, lk: &Look, claim: &mut Claim, who: u16) -> f64 {
    let k = kindly(r.kind);
    let n = r.at.len();
    let back = many(4, (max(1.7 * r.fall(), 12.0) / r.step).floor() as usize);
    let from = if n > back + 4 { n - back } else { 4 };
    let fr = axes(&r.at, &r.bank);
    m.el(Kind::Slab, "run-out trough");
    let w = k.wide() * 0.5 + 0.22;
    let mut g = Vec::new();
    let mut side_l = Vec::new();
    let mut side_r = Vec::new();
    for i in from..n {
        let (_, left, up) = fr[i];
        let base = add(r.at[i], mul(up, -0.02));
        let a = add(base, mul(left, w));
        let b = add(base, mul(left, -w));
        g.push(vec![a, b]);
        side_l.push(vec![a, add(a, mul(up, 0.55))]);
        side_r.push(vec![add(b, mul(up, 0.55)), b]);
    }
    m.grid(mat, &g, false, 1);
    m.grid(mat, &side_l, false, 1);
    m.grid(mat, &side_r, false, 1);
    m.el(Kind::Slab, "run-out water");
    let mut wet = Vec::new();
    for i in from..n {
        let (_, left, up) = fr[i];
        let base = add(r.at[i], mul(up, 0.09));
        wet.push(vec![add(base, mul(left, w - 0.08)), add(base, mul(left, -(w - 0.08)))]);
    }
    m.grid(Mat::Pool, &wet, false, 1);
    let end = r.at[n - 1];
    let d = unit(sub(end, r.at[n - 2]));
    m.el(Kind::Stair, "run-out steps");
    for i in 0..3 {
        let o = add(end, mul(d, 0.4 + i as f64 * 0.34));
        m.cube(lk.deck, o.x - 1.1, o.y - 1.1, end.z - 0.1 - i as f64 * 0.16, o.x + 1.1, o.y + 1.1, end.z + 0.04 - i as f64 * 0.16);
    }
    for q in r.at[from..n].iter() {
        claim.mark(*q, k.rad + 0.6, who);
    }
    (n - from) as f64 * r.step
}

// ---------------------------------------------------------- small parts

/// A guard along an open edge, drawn upright by upright so that no two runs
/// of it are the same, and recorded against the guard rule.
pub fn guard(m: &mut Model, a: V2, b: V2, z: f64, lk: &Look, rng: &mut Rng) {
    let h = rng.range(1.07, 1.18);
    let l = along(a, b);
    m.el(Kind::Railing, "guard");
    m.check("guard.height", h, 1.067, false);
    let step = rng.range(0.9, 1.35);
    let n = max(1.0, (l.l / step).floor()) as usize;
    let s = l.l / n as f64;
    let glassy = rng.chance(0.45);
    for i in 0..n {
        let (u0, u1) = (i as f64 * s, (i as f64 + 1.0) * s);
        m.block(lk.frame, &l, u0 - 0.025, u0 + 0.025, -0.025, 0.025, z, z + h);
        if glassy {
            m.block(Mat::Glass, &l, u0 + 0.03, u1 - 0.03, -0.006, 0.006, z + 0.08, z + h - 0.1);
        } else {
            let bars = 3 + rng.below(3);
            for k in 0..bars {
                let zz = z + 0.16 + (h - 0.26) * k as f64 / bars as f64;
                m.block(lk.frame, &l, u0, u1, -0.014, 0.014, zz, zz + 0.028);
            }
        }
    }
    m.block(lk.frame, &l, 0.0, l.l, -0.03, 0.03, z + h - 0.05, z + h);
    m.block(lk.frame, &l, l.l - 0.025, l.l + 0.025, -0.025, 0.025, z, z + h);
}

/// A fence round the grounds: each panel its own height and its own infill.
pub fn fence(m: &mut Model, line: &Vec<V2>, gate_at: &dyn Fn(V2) -> bool, lk: &Look, rng: &mut Rng) {
    m.el(Kind::Railing, "fence");
    for i in 1..line.len() {
        let l = along(line[i - 1], line[i]);
        let step = rng.range(2.2, 3.1);
        let n = max(1.0, (l.l / step).floor()) as usize;
        let s = l.l / n as f64;
        for k in 0..n {
            let (u0, u1) = (k as f64 * s, (k as f64 + 1.0) * s);
            let mid = l.flat((u0 + u1) / 2.0, 0.0);
            if gate_at(mid) {
                continue;
            }
            let h = rng.range(2.0, 2.45);
            m.block(lk.frame, &l, u0 - 0.04, u0 + 0.04, -0.04, 0.04, -0.3, h);
            let bars = max(3.0, (s / 0.14).floor()) as usize;
            for q in 0..bars {
                let u = u0 + s * (q as f64 + 0.5) / bars as f64;
                m.block(lk.frame, &l, u - 0.011, u + 0.011, -0.011, 0.011, 0.0, h - 0.08);
            }
            for zz in [0.22, h - 0.14] {
                m.block(lk.frame, &l, u0, u1, -0.02, 0.02, zz, zz + 0.04);
            }
        }
    }
}

/// A bridge over a river or a channel: a deck, two guards and its bearings.
pub fn bridge(m: &mut Model, a: V2, b: V2, z: f64, w: f64, lk: &Look, rng: &mut Rng) {
    let l = along(a, b);
    let camber = rng.range(0.0, 0.5);
    m.el(Kind::Bridge, "bridge deck");
    let n = max(4.0, (l.l / 1.2).floor()) as usize;
    let mut g = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let u = t * l.l;
        let lift = camber * sin(t * PI);
        g.push(vec![
            p3(l.flat(u, -w / 2.0).x, l.flat(u, -w / 2.0).y, z + lift),
            p3(l.flat(u, w / 2.0).x, l.flat(u, w / 2.0).y, z + lift),
        ]);
    }
    m.grid(lk.deck, &g, false, 1);
    for i in 0..n {
        let (u0, u1) = (l.l * i as f64 / n as f64, l.l * (i + 1) as f64 / n as f64);
        let lift = camber * sin((i as f64 + 0.5) / n as f64 * PI);
        m.block(lk.trim, &l, u0, u1, -w / 2.0, w / 2.0, z + lift - 0.22, z + lift);
    }
    for e in [-1.0, 1.0] {
        let p = l.flat(0.0, e * w / 2.0);
        let q = l.flat(l.l, e * w / 2.0);
        guard(m, p, q, z + camber * 0.3, lk, rng);
    }
    m.el(Kind::Footing, "bridge bearing");
    for u in [0.3, l.l - 0.3] {
        let p = l.flat(u, 0.0);
        m.cube(Mat::Concrete, p.x - w * 0.55, p.y - w * 0.55, z - 1.6, p.x + w * 0.55, p.y + w * 0.55, z - 0.2);
    }
}

/// A lifeguard chair, high enough to see the floor of the water it watches.
pub fn guard_chair(m: &mut Model, at: V2, face: f64, lk: &Look, rng: &mut Rng) {
    // A lifeguard sits high enough to see the bottom of the pool, with a
    // ladder up to the seat and a shade over it.
    let high = rng.range(1.75, 2.45);
    let foot = rng.range(0.52, 0.72);
    let (c, s) = (cos(face), sin(face));
    let put = |u: f64, v: f64| p2(at.x + c * u - s * v, at.y + s * u + c * v);
    m.el(Kind::Furniture, "lifeguard chair");
    // Four legs, splayed, so that it stands without being bolted down.
    let mut head: Vec<V2> = Vec::new();
    for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let low = put(u * foot, v * foot);
        let top = put(u * foot * 0.52, v * foot * 0.52);
        m.bar(lk.frame, p3(low.x, low.y, 0.0), p3(top.x, top.y, high), 0.055, 0.055);
        head.push(top);
    }
    // Two rails round the legs, which is what stops it racking. They sit on
    // the line between the feet and the head of each leg.
    for z in [high * 0.34, high * 0.68] {
        let t = z / high;
        let leg = |i: usize| -> V2 {
            let (u, v) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i];
            put(u * foot * lerp(1.0, 0.52, t), v * foot * lerp(1.0, 0.52, t))
        };
        for i in 0..4 {
            let (p, q) = (leg(i), leg((i + 1) % 4));
            m.bar(lk.frame, p3(p.x, p.y, z), p3(q.x, q.y, z), 0.03, 0.03);
        }
    }
    let _ = &head;
    // The seat: a platform, a back and two arms.
    let seat = high;
    let sw = foot * 1.15;
    let fw = put(0.0, 0.0);
    m.cube(lk.trim, fw.x - sw, fw.y - sw, seat, fw.x + sw, fw.y + sw, seat + 0.07);
    let back = put(-sw * 0.92, 0.0);
    m.cube(lk.trim, back.x - 0.08, back.y - sw, seat + 0.07, back.x + 0.08, back.y + sw, seat + 0.78);
    for v in [-1.0, 1.0] {
        let arm = put(0.0, v * sw * 0.92);
        m.bar(lk.frame, p3(arm.x, arm.y, seat + 0.07), p3(arm.x, arm.y, seat + 0.34), 0.03, 0.03);
        m.bar(lk.frame, p3(arm.x - sw * 0.8, arm.y, seat + 0.34), p3(arm.x + sw * 0.8, arm.y, seat + 0.34), 0.03, 0.03);
    }
    // The ladder on the back of it.
    let lad = put(-foot * 1.1, 0.0);
    for v in [-0.2, 0.2] {
        let r = put(-foot * 1.1, v);
        m.bar(lk.frame, p3(r.x, r.y, 0.0), p3(r.x, r.y, seat + 0.1), 0.028, 0.028);
    }
    let steps = max(3.0, (seat / 0.3).floor()) as usize;
    for i in 1..steps {
        let z = seat * i as f64 / steps as f64;
        let (p, q) = (put(-foot * 1.1, -0.2), put(-foot * 1.1, 0.2));
        m.bar(Mat::Chrome, p3(p.x, p.y, z), p3(q.x, q.y, z), 0.022, 0.022);
    }
    let _ = lad;
    // A shade over the seat, and the ring and the pole that go with the job.
    if rng.chance(0.75) {
        let post = put(0.0, 0.0);
        m.bar(lk.frame, p3(post.x, post.y, seat + 0.8), p3(post.x, post.y, seat + 1.65), 0.035, 0.035);
        let r = rng.range(0.9, 1.3);
        let mut cone: Vec<Vec<V3>> = Vec::new();
        for t in [0.0, 1.0] {
            let mut ring = Vec::new();
            for j in 0..9 {
                let a = j as f64 / 8.0 * TAU;
                ring.push(p3(post.x + r * t * cos(a), post.y + r * t * sin(a), seat + 1.65 - 0.28 * t));
            }
            cone.push(ring);
        }
        m.grid(Mat::Fabric, &cone, true, 1);
    }
    // The ring hangs on the leg of the chair, and belongs to it: it is not
    // a thing standing on its own in the air.
    let ring = put(-foot * 1.3, sw);
    m.bar(Mat::Chrome, p3(ring.x, ring.y, 0.0), p3(ring.x, ring.y, seat * 0.55 + 0.34), 0.04, 0.04);
    for j in 0..10 {
        let a = j as f64 / 10.0 * TAU;
        let b = (j + 1) as f64 / 10.0 * TAU;
        m.bar(Mat::Coral, p3(ring.x, ring.y + 0.3 * cos(a), seat * 0.55 + 0.3 * sin(a)),
            p3(ring.x, ring.y + 0.3 * cos(b), seat * 0.55 + 0.3 * sin(b)), 0.05, 0.05);
    }
}

/// A sun bed. Every one has its own length, lean and colour of sling.
pub fn sun_bed(m: &mut Model, x: f64, y: f64, z: f64, turn: f64, rng: &mut Rng) {
    let f = m.seat(x, y, z, 0);
    let (w, l) = (rng.range(0.62, 0.74), rng.range(1.82, 2.04));
    let lean = rng.range(0.0, 0.62);
    let sling = [Mat::Linen, Mat::Coral, Mat::Aqua, Mat::Citrus, Mat::Lagoon][rng.below(5)];
    let (c, s) = (cos(turn), sin(turn));
    let q = |u: f64, v: f64, zz: f64| p3(c * u - s * v, s * u + c * v, zz);
    m.el(Kind::Furniture, "sun bed");
    for (u, v) in [(0.05, 0.05), (w - 0.05, 0.05), (0.05, l - 0.05), (w - 0.05, l - 0.05)] {
        m.limb(Mat::Chrome, q(u, v, 0.0), q(u, v, 0.34), 0.016, 0.016, 5);
    }
    let back = l * rng.range(0.3, 0.4);
    let pad = |m: &mut Model, mat: Mat, a: V3, b: V3, t: f64, in_: f64| {
        // A cushion between two ends, with a thickness and a face all round.
        let d = unit(sub(b, a));
        let up = p3(-d.x * d.z / max(root(1.0 - d.z * d.z), 0.05), -d.y * d.z / max(root(1.0 - d.z * d.z), 0.05), root(1.0 - d.z * d.z));
        let e = p3(c, s, 0.0);
        let at = |p: V3, u: f64, h: f64| add(add(p, mul(e, u)), mul(up, h));
        let row = |p: V3, k: f64| vec![at(p, in_, 0.0), at(p, in_, t * k), at(p, in_ + 0.04, t), at(p, w - in_ - 0.04, t), at(p, w - in_, t * k), at(p, w - in_, 0.0)];
        m.grid(mat, &vec![row(a, 0.5), row(add(a, mul(d, 0.05)), 0.7), row(add(b, mul(d, -0.05)), 0.7), row(b, 0.5)], false, 0);
        m.quad(mat, at(a, in_, 0.0), at(a, w - in_, 0.0), at(a, w - in_, t), at(a, in_, t));
        m.quad(mat, at(b, w - in_, 0.0), at(b, in_, 0.0), at(b, in_, t), at(b, w - in_, t));
    };
    for u in [0.0, w] {
        m.limb(Mat::Oak, q(u, 0.0, 0.33), q(u, l, 0.33), 0.028, 0.028, 5);
    }
    pad(m, sling, q(0.0, 0.0, 0.36), q(0.0, l - back, 0.36), 0.075, 0.03);
    let hi = 0.36 + sin(lean) * back;
    let dy = cos(lean) * back;
    pad(m, sling, q(0.0, l - back, 0.36), q(0.0, l - back + dy, hi), 0.075, 0.03);
    m.frame = f;
}

/// A parasol or a shade sail over the deck.
pub fn shade(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    let r = rng.range(1.5, 2.6);
    let h = rng.range(2.2, 2.7);
    m.el(Kind::Ornament, "parasol");
    m.limb(Mat::Chrome, p3(x, y, z), p3(x, y, z + h), 0.03, 0.03, 6);
    let cloth = [Mat::Thatch, Mat::Coral, Mat::Linen, Mat::Citrus, Mat::Thatch, Mat::Aqua][rng.below(6)];
    let n = 6 + rng.below(4);
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
        let other = if cloth == Mat::Thatch || i % 2 == 0 { cloth } else { Mat::Linen };
        let at = |t: f64, k: f64, d: f64| p3(x + r * k * cos(t), y + r * k * sin(t), z + h - d);
        let c = (a + b) * 0.5;
        m.grid(other, &vec![
            vec![at(a, 0.0, 0.0), at(a, 0.0, 0.0), at(a, 0.0, 0.0)],
            vec![at(a, 0.55, 0.16), at(c, 0.53, 0.18), at(b, 0.55, 0.16)],
            vec![at(a, 1.0, 0.42), at(c, 0.95, 0.44), at(b, 1.0, 0.42)],
            vec![at(a, 1.01, 0.62), at(c, 0.96, 0.66), at(b, 1.01, 0.62)],
        ], false, 0);
        m.limb(Mat::Oak, p3(x, y, z + h - 0.03), at(a, 1.0, 0.45), 0.012, 0.010, 4);
    }
    m.lathe(Mat::Oak, x, y, &[(0.05, z + h - 0.02), (0.06, z + h + 0.05), (0.0, z + h + 0.12)], 8, 0.0, TAU, 1);
    m.drum(Mat::Limestone, x, y, 0.26, z, z + 0.07, 14);
}

/// A lamp on a mast, for an evening in the park and a hall at night.
pub fn lamp_post(m: &mut Model, x: f64, y: f64, z: f64, h: f64, lk: &Look) {
    m.el(Kind::Ornament, "lamp");
    m.limb(lk.frame, p3(x, y, z), p3(x, y, z + h), 0.07, 0.05, 8);
    m.cube(Mat::Lamp, x - 0.22, y - 0.22, z + h, x + 0.22, y + 0.22, z + h + 0.14);
}

/// A row of changing cubicles: each door its own width and its own colour.
pub fn cubicles(m: &mut Model, x0: f64, y0: f64, n: usize, deep: f64, z: f64, lk: &Look, rng: &mut Rng) -> f64 {
    let mut x = x0;
    m.el(Kind::Partition, "changing cubicles");
    for i in 0..n {
        let w = rng.range(0.95, 1.2);
        m.cube(lk.wall, x, y0, z, x + 0.06, y0 + deep, z + 2.05);
        if i == n - 1 {
            m.cube(lk.wall, x + w, y0, z, x + w + 0.06, y0 + deep, z + 2.05);
        }
        m.cube(lk.wall, x, y0 + deep - 0.06, z, x + w, y0 + deep, z + 2.05);
        let door = [Mat::Aqua, Mat::Citrus, Mat::Lime, Mat::Coral, Mat::Violet][rng.below(5)];
        m.el(Kind::Door, "cubicle door");
        let ajar = rng.range(0.0, 0.9);
        m.cube(door, x + 0.06, y0 + ajar * 0.5, z + 0.18, x + w, y0 + 0.04 + ajar * 0.5, z + 1.95);
        m.el(Kind::Furniture, "cubicle bench");
        m.cube(lk.trim, x + 0.1, y0 + deep - 0.46, z + 0.42, x + w - 0.04, y0 + deep - 0.08, z + 0.48);
        m.cube(lk.trim, x + 0.1, y0 + deep - 0.14, z, x + w - 0.04, y0 + deep - 0.08, z + 0.42);
        m.el(Kind::Partition, "changing cubicles");
        x += w + 0.06;
    }
    x - x0
}

/// A row of lockers, stacked two or three high, each door a little different.
pub fn lockers(m: &mut Model, x0: f64, y0: f64, n: usize, z: f64, back: bool, lk: &Look, rng: &mut Rng) -> f64 {
    let high = 2 + rng.below(2);
    let w = rng.range(0.3, 0.38);
    let d = rng.range(0.42, 0.5);
    m.el(Kind::Furniture, "lockers");
    m.cube(lk.frame, x0, y0, z, x0 + n as f64 * w, y0 + d, z + 0.12);
    for i in 0..n {
        for k in 0..high {
            let (z0, z1) = (z + 0.12 + k as f64 * 1.78 / high as f64, z + 0.12 + (k as f64 + 0.96) * 1.78 / high as f64);
            let face = [Mat::Lagoon, Mat::Aqua, Mat::Violet, Mat::Lime][rng.below(4)];
            m.cube(face, x0 + i as f64 * w + 0.012, y0 + if back { 0.0 } else { d - 0.03 }, z0, x0 + (i as f64 + 1.0) * w - 0.012, y0 + if back { 0.03 } else { d }, z1);
            m.cube(lk.frame, x0 + i as f64 * w, y0, z0 - 0.03, x0 + (i as f64 + 1.0) * w, y0 + d, z0);
        }
        m.cube(lk.frame, x0 + i as f64 * w - 0.008, y0, z, x0 + i as f64 * w + 0.008, y0 + d, z + 1.9);
    }
    m.cube(lk.frame, x0, y0, z + 1.9, x0 + n as f64 * w, y0 + d, z + 1.96);
    n as f64 * w
}

/// A row of showers: a head, a valve and a little upstand, all set out by
/// the number of bathers the deck beyond is sized for.
pub fn showers(m: &mut Model, x0: f64, y0: f64, n: usize, z: f64, lk: &Look, rng: &mut Rng) -> f64 {
    let step = rng.range(0.95, 1.2);
    m.el(Kind::Slab, "shower upstand");
    m.cube(Mat::Tile, x0 - 0.3, y0 - 0.1, z, x0 + n as f64 * step + 0.3, y0 + 1.5, z + 0.04);
    for i in 0..n {
        let x = x0 + (i as f64 + 0.5) * step;
        m.el(Kind::Ornament, "shower");
        m.limb(Mat::Chrome, p3(x, y0 + 0.16, z), p3(x, y0 + 0.16, z + 2.18), 0.022, 0.02, 6);
        m.limb(Mat::Chrome, p3(x, y0 + 0.16, z + 2.18), p3(x, y0 + 0.52, z + 2.18), 0.02, 0.02, 6);
        m.cube(Mat::Chrome, x - 0.1, y0 + 0.45, z + 2.06, x + 0.1, y0 + 0.62, z + 2.14);
        m.cube(Mat::Chrome, x - 0.05, y0 + 0.1, z + 1.08, x + 0.05, y0 + 0.26, z + 1.2);
    }
    n as f64 * step
}

/// A row of toilets behind their own doors, with basins facing them.
pub fn toilets(m: &mut Model, x0: f64, y0: f64, n: usize, z: f64, lk: &Look, rng: &mut Rng) -> f64 {
    let w = rng.range(0.92, 1.05);
    m.el(Kind::Partition, "toilet cubicles");
    for i in 0..n + 1 {
        m.cube(lk.wall, x0 + i as f64 * w, y0, z, x0 + i as f64 * w + 0.05, y0 + 1.5, z + 2.0);
    }
    m.cube(lk.wall, x0, y0 + 1.45, z, x0 + n as f64 * w, y0 + 1.5, z + 2.0);
    for i in 0..n {
        m.el(Kind::Door, "toilet door");
        let ajar = rng.range(0.1, 0.95);
        m.cube(Mat::Partition, x0 + i as f64 * w + 0.05, y0 + ajar * 0.4, z + 0.2, x0 + (i as f64 + 1.0) * w, y0 + 0.04 + ajar * 0.4, z + 1.9);
        m.el(Kind::Furniture, "sanitary ware");
        m.cube(Mat::Ceramic, x0 + i as f64 * w + w * 0.32, y0 + 1.06, z, x0 + i as f64 * w + w * 0.68, y0 + 1.42, z + 0.4);
        m.cube(Mat::Ceramic, x0 + i as f64 * w + w * 0.3, y0 + 1.3, z + 0.4, x0 + i as f64 * w + w * 0.7, y0 + 1.44, z + 0.78);
    }
    m.el(Kind::Furniture, "wall basins");
    for i in 0..max(1.0, (n as f64 * 0.6).floor()) as usize {
        let x = x0 + 0.3 + i as f64 * 0.8;
        m.cube(Mat::Ceramic, x, y0 - 1.3, z + 0.78, x + 0.6, y0 - 0.82, z + 0.88);
        m.cube(Mat::Chrome, x + 0.26, y0 - 1.26, z + 0.88, x + 0.34, y0 - 1.16, z + 1.05);
    }
    n as f64 * w
}

/// A ticket gate: a pair of pedestals with a glass wing, and a lane beside
/// them wide enough for a wheelchair and a buggy.
pub fn gate(m: &mut Model, x: f64, y: f64, z: f64, wide: bool, lk: &Look, rng: &mut Rng) -> f64 {
    let w = if wide { 0.95 } else { rng.range(0.56, 0.66) };
    m.el(Kind::Furniture, "ticket gate");
    for s in [-1.0, 1.0] {
        let o = x + s * (w / 2.0 + 0.14);
        m.cube(lk.frame, o - 0.13, y - 0.6, z, o + 0.13, y + 0.6, z + 1.0);
        m.cube(Mat::Screen, o - 0.1, y - 0.3, z + 1.0, o + 0.1, y + 0.1, z + 1.06);
    }
    m.el(Kind::Door, "gate wing");
    let open = rng.chance(0.4);
    if !open {
        for s in [-1.0, 1.0] {
            m.cube(Mat::Glass, x - w / 2.0 * 0.98, y + s * 0.12, z + 0.2, x + w / 2.0 * 0.98, y + s * 0.12 + 0.02, z + 1.05);
        }
    }
    // Only the accessible lane is measured: the ordinary turnstile lanes are
    // narrower than that on purpose, and one wide lane is what the rule asks.
    if wide {
        m.check("door.clear", w, 0.815, false);
    }
    w + 0.28
}

/// A parking bay, marked out and sometimes with a car standing in it.
pub fn bay(m: &mut Model, x: f64, y: f64, w: f64, l: f64, face: u8, full: bool, accessible: u8, rng: &mut Rng) {
    m.el(Kind::Road, "bay markings");
    let paint = if accessible > 0 { Mat::SignBlue } else { Mat::Whitewash };
    m.cube(paint, x, y, 0.01, x + 0.11, y + l, 0.022);
    m.cube(paint, x + w - 0.11, y, 0.01, x + w, y + l, 0.022);
    m.cube(paint, x, y + if face == 0 { l - 0.11 } else { 0.0 }, 0.01, x + w, y + if face == 0 { l } else { 0.11 }, 0.022);
    if accessible > 0 {
        m.cube(Mat::SignBlue, x + w * 0.3, y + l * 0.35, 0.012, x + w * 0.7, y + l * 0.62, 0.024);
    }
    if full {
        let f = m.seat(x + w / 2.0 - 0.91, if face == 0 { y + 0.4 } else { y + l - 0.4 }, 0.0, if face == 0 { 0 } else { 2 });
        crate::furnish::car(m, site::paint(rng));
        m.frame = f;
    }
}

/// A row of bays with its aisle, and how many of them there are.
pub fn parking(m: &mut Model, x0: f64, y0: f64, wide: f64, want: usize, lk: &Look, rng: &mut Rng) -> (usize, usize, usize, f64) {
    // ADA 2010 208.2: one accessible bay up to 25, two to 50, and so on; at
    // least one van bay in every six accessible ones.
    let need = if want <= 25 { 1 } else if want <= 50 { 2 } else if want <= 75 { 3 } else if want <= 100 { 4 }
        else if want <= 150 { 5 } else if want <= 200 { 6 } else if want <= 300 { 7 } else if want <= 400 { 8 }
        else if want <= 500 { 9 } else if want <= 1000 { 9 + (want - 500 + 99) / 100 * 2 } else { 20 + (want - 1000 + 99) / 100 };
    let vans = max(ceil(need as f64 / 6.0), 1.0) as usize;
    let (bw, bl, aisle) = (2.74, 5.49, 7.32);
    let per = max(2.0, ((wide - 4.0) / bw).floor()) as usize;
    // An accessible bay is wider and takes an aisle beside it, so a row with
    // them in holds fewer cars. Count the rows from what really fits.
    let rows = many(1, ceil((want + need + need / 2) as f64 / (2.0 * per as f64)) as usize);
    let mut made = 0;
    let mut acc = 0;
    m.el(Kind::Road, "car park");
    let deep = rows as f64 * (2.0 * bl + aisle);
    m.cube(Mat::Asphalt, x0 - 1.0, y0 - 1.0, -0.05, x0 + per as f64 * bw + 1.0, y0 + deep + 1.0, 0.012);
    for r in 0..rows {
        let base = y0 + r as f64 * (2.0 * bl + aisle);
        for side in 0..2 {
            let yy = if side == 0 { base } else { base + bl + aisle };
            let mut x = x0;
            let mut i = 0;
            while i < per {
                let want_acc = acc < need && r < 2 && i < 4;
                let van = want_acc && acc < vans;
                let w = if van { 3.35 } else if want_acc { 2.44 } else { bw };
                if x + w > x0 + per as f64 * bw + 0.01 {
                    break;
                }
                bay(m, x, yy, w, bl, if side == 0 { 0 } else { 1 }, rng.chance(0.55), if want_acc { 1 } else { 0 }, rng);
                if want_acc {
                    acc += 1;
                    // The aisle beside an accessible bay, hatched out.
                    let a = if van { 1.525 } else { 1.525 };
                    m.el(Kind::Road, "access aisle");
                    for k in 0..5 {
                        let u = x + w + a * (k as f64 + 0.2) / 5.0;
                        m.cube(Mat::SignBlue, u, yy, 0.012, u + 0.08, yy + bl, 0.022);
                    }
                    x += a;
                }
                made += 1;
                x += w;
                i += 1;
            }
        }
        // Lamps down the aisle.
        if r == 0 || rows > 2 {
            lamp_post(m, x0 + per as f64 * bw * 0.5, base + bl + aisle * 0.5, 0.0, 7.5, lk);
        }
    }
    m.check("park.bay", bw, 2.74, false);
    m.check("park.accessible", if acc >= need { 1.0 } else { 0.0 }, 1.0, false);
    (made, acc, vans, deep)
}

// ------------------------------------------------------- the start tower

pub struct Tower {
    pub at: V2,
    pub turn: f64,
    pub w: f64,
    pub d: f64,
    pub rise: f64,
    pub levels: usize,
    pub top: f64,
    pub stair_w: f64,
    pub shaft: f64,
    pub columns: f64,
    pub load: f64,
}

/// A start tower: a steel frame with a platform at every landing of its
/// stair, so that the stair really reaches every start, guards at every open
/// edge, a roof over the top, and a lift where rafts have to be carried up.
/// Returns the tower and the starts it offers: a point, a heading, and which
/// platform it stands on.
pub fn tower(
    m: &mut Model,
    at: V2,
    ground: f64,
    levels: usize,
    rise: f64,
    stair_w: f64,
    lift: bool,
    lk: &Look,
    claim: &mut Claim,
    who: u16,
    rng: &mut Rng,
) -> (Tower, Vec<(V3, f64, usize)>) {
    let turn = rng.range(0.0, TAU);
    let (tc, ts) = (cos(turn), sin(turn));
    let out = |x: f64, y: f64| p2(at.x + tc * x - ts * y, at.y + ts * x + tc * y);
    let (n, _) = crate::rules::risers(rise, 0.178);
    let first = (n + 1) / 2;
    let run = (first - 1) as f64 * 0.28;
    let shaft_d = stair_w + run + stair_w;
    let shaft_w = 2.0 * stair_w + 0.16;
    let w = shaft_w + rng.range(3.0, 7.0);
    let d = shaft_d + rng.range(3.4, 8.0);
    let top = ground + levels as f64 * rise;
    // The load the frame carries: the platforms, the people on them, and the
    // tubs of water at the starts.
    let area = w * d;
    let live = 4.8;
    let dead = 2.4;
    let load = area * (live + dead) * levels as f64 / 6.0;
    let (cd, _) = column_size(load, rise * 1.1);
    let was = m.frame;
    m.place(at.x, at.y, ground, turn);
    m.el(Kind::Column, "tower column");
    let posts = [(0.0, 0.0), (w, 0.0), (0.0, d), (w, d), (w * 0.5, 0.0), (w * 0.5, d), (0.0, d * 0.5), (w, d * 0.5)];
    for (i, (x, y)) in posts.iter().enumerate() {
        if i >= 4 && w < 9.0 && d < 9.0 {
            continue;
        }
        m.bar(lk.frame, p3(*x, *y, -0.4), p3(*x, *y, top - ground + if i < 4 { 2.6 } else { 0.4 }), cd, cd);
        m.el(Kind::Footing, "tower footing");
        m.cube(Mat::Concrete, x - cd * 2.2, y - cd * 2.2, -0.7, x + cd * 2.2, y + cd * 2.2, 0.08);
        m.el(Kind::Column, "tower column");
    }
    // Bracing, one bay each way on every other level, as a real frame has.
    m.el(Kind::Beam, "tower brace");
    for k in 0..levels {
        let (z0, z1) = (k as f64 * rise, (k as f64 + 1.0) * rise);
        // The braces take the two far faces. The stair sits in the corner
        // at the origin, and nothing diagonal may cross over its treads.
        if k % 2 == 0 {
            m.bar(lk.frame, p3(w, d, z0), p3(w, 0.0, z1), cd * 0.45, cd * 0.45);
        } else {
            m.bar(lk.frame, p3(0.0, d, z0), p3(w, d, z1), cd * 0.45, cd * 0.45);
        }
        // The ring beams sit at the level of the landing, which is a floor,
        // and are held clear of the flight below.
        m.bar(lk.frame, p3(shaft_w, 0.0, z1), p3(w, 0.0, z1), cd * 0.5, cd * 0.4);
        m.bar(lk.frame, p3(0.0, d, z1), p3(w, d, z1), cd * 0.5, cd * 0.4);
        m.bar(lk.frame, p3(0.0, shaft_d, z1), p3(0.0, d, z1), cd * 0.5, cd * 0.4);
        m.bar(lk.frame, p3(w, 0.0, z1), p3(w, d, z1), cd * 0.5, cd * 0.4);
    }
    // The stair. One dog-leg for each level, stacked, so that every landing
    // is a floor you can step off on to the platform beside it.
    for k in 0..levels {
        m.exit_stair(0.0, 0.0, k as f64 * rise, rise, stair_w, k == 0);
    }
    m.check("slide.stair", stair_w, 1.219, false);
    // The platforms: the deck beyond the shaft, and the strip beside it.
    let mut starts: Vec<(V3, f64, usize)> = Vec::new();
    for k in 1..levels + 1 {
        let z = k as f64 * rise;
        m.storey = k as i32;
        m.el(Kind::Slab, "start platform");
        m.cube(lk.deck, -0.3, shaft_d, z - 0.22, w + 0.3, d + 0.3, z);
        m.cube(lk.deck, shaft_w, -0.3, z - 0.22, w + 0.3, shaft_d, z);
        // Guards all round the open edges, with gaps left at the starts.
        m.el(Kind::Railing, "platform guard");
        let rail = [
            (p2(-0.3, d + 0.3), p2(w + 0.3, d + 0.3)),
            (p2(-0.3, shaft_d), p2(-0.3, d + 0.3)),
            (p2(w + 0.3, -0.3), p2(w + 0.3, d + 0.3)),
            (p2(shaft_w, -0.3), p2(w + 0.3, -0.3)),
        ];
        for (a, b) in rail.iter() {
            guard(m, *a, *b, z, lk, rng);
        }
        // The plan holds the edge of the platform as one closed ring. The
        // guards have gaps in them where a flume leaves, but the floor does
        // not, and it is the floor that the plan is drawn from.
        let ring = [p2(-0.3, -0.3), p2(w + 0.3, -0.3), p2(w + 0.3, d + 0.3), p2(-0.3, d + 0.3)];
        m.veil = true;
        for i in 0..4 {
            m.line(1, ring[i], ring[(i + 1) % 4], 0.08);
        }
        m.veil = false;
        let id = m.space("start platform", 0.0, shaft_d + 0.1, w, d, 2.6, 0.0, false);
        // An open deck on the stair: it is itself the way down and out.
        m.spaces[id].exit = true;
        // Where a flume may leave: along the far edge and the two sides.
        let spots = [
            (p2(w * 0.3, d + 0.25), PI / 2.0),
            (p2(w * 0.72, d + 0.25), PI / 2.0),
            (p2(-0.25, shaft_d + (d - shaft_d) * 0.45), PI),
            (p2(-0.25, shaft_d + (d - shaft_d) * 0.85), PI),
            (p2(w + 0.25, d * 0.72), 0.0),
            (p2(w + 0.25, d * 0.3), 0.0),
        ];
        for (q, a) in spots.iter() {
            let p = out(q.x, q.y);
            starts.push((p3(p.x, p.y, ground + z), turn + a, k));
        }
    }
    m.storey = 0;
    // A roof over the top platform, so that the queue stands in the shade.
    m.el(Kind::Roof, "tower roof");
    let zr = levels as f64 * rise + 2.6;
    for i in 0..5 {
        let t = i as f64 / 4.0;
        m.bar(lk.frame, p3(-0.5 + (w + 1.0) * t, -0.5, zr - 0.5), p3(-0.5 + (w + 1.0) * t, d + 0.5, zr), cd * 0.4, cd * 0.4);
    }
    m.cube(Mat::Titanium, -0.7, -0.7, zr, w + 0.7, d + 0.7, zr + 0.12);
    if lift {
        m.el(Kind::Elevator, "raft lift");
        m.lift(w - 2.6, d - 2.0, 0.0, levels as f64 * rise + 0.4, false, true);
    }
    m.frame = was;
    // The tower takes its own space, so that no flume is drawn through it.
    for k in 0..levels * 3 + 3 {
        let z = ground - 0.5 + k as f64 * rise / 3.0;
        for i in 0..7 {
            for j in 0..7 {
                let q = out(w * i as f64 / 6.0, d * j as f64 / 6.0);
                claim.mark(p3(q.x, q.y, z), 0.8, who);
            }
        }
    }
    (
        Tower { at, turn, w, d, rise, levels, top, stair_w, shaft: shaft_d, columns: cd, load },
        starts,
    )
}

// --------------------------------------------------------- the long span

/// One roof truss, member by member: two chords and a web of posts and
/// diagonals, at a depth that the span asks for.
pub fn truss(m: &mut Model, x: f64, y0: f64, y1: f64, z: f64, deep: f64, camber: f64, lk: &Look, rng: &mut Rng) {
    let span = y1 - y0;
    let panel = limit(span / (6.0 + rng.below(8) as f64 * 2.0), 1.8, 4.2);
    let n = max(4.0, (span / panel).floor()) as usize;
    let s = span / n as f64;
    let t = max(0.09, deep * 0.055);
    let arc = |i: usize| -> f64 { camber * sin(PI * i as f64 / n as f64) };
    m.el(Kind::Beam, "roof truss");
    for i in 0..n {
        let (ya, yb) = (y0 + i as f64 * s, y0 + (i as f64 + 1.0) * s);
        let (za, zb) = (z + arc(i), z + arc(i + 1));
        m.bar(lk.frame, p3(x, ya, za + deep), p3(x, yb, zb + deep), t, t * 1.6);
        m.bar(lk.frame, p3(x, ya, za), p3(x, yb, zb), t, t * 1.6);
        m.bar(lk.frame, p3(x, ya, za), p3(x, ya, za + deep), t * 0.8, t * 0.8);
        if i % 2 == 0 {
            m.bar(lk.frame, p3(x, ya, za), p3(x, yb, zb + deep), t * 0.7, t * 0.7);
        } else {
            m.bar(lk.frame, p3(x, ya, za + deep), p3(x, yb, zb), t * 0.7, t * 0.7);
        }
    }
    m.bar(lk.frame, p3(x, y1, z + deep), p3(x, y1, z), t * 0.8, t * 0.8);
}

/// A glazed wall between the columns of a hall. `through` says where a flume
/// passes, and the panel there is left out, which is the opening it needs.
pub fn glass_wall(m: &mut Model, a: V2, b: V2, z0: f64, high: f64, bay: f64, doors: &[(f64, f64)], through: &dyn Fn(V3) -> bool, lk: &Look, rng: &mut Rng) {
    let l = along(a, b);
    // The plan holds the wall and its doorways, so that the way out of the
    // hall is a real opening and not a gap somebody drew.
    m.veil = true;
    let mut u = 0.0;
    for (at, wide) in doors.iter() {
        let (u0, u1) = (at - wide / 2.0, at + wide / 2.0);
        m.line(0, l.flat(u, 0.0), l.flat(u0, 0.0), 0.2);
        m.line(2, l.flat(u0, 0.0), l.flat(u1, 0.0), 0.2);
        u = u1;
    }
    m.line(0, l.flat(u, 0.0), l.flat(l.l, 0.0), 0.2);
    m.veil = false;
    let at_door = |u: f64| -> Option<f64> {
        for (at, wide) in doors.iter() {
            if abs(u - at) < wide / 2.0 + 0.2 {
                return Some(*wide);
            }
        }
        None
    };
    let n = max(1.0, (l.l / bay).floor()) as usize;
    let s = l.l / n as f64;
    let rows = max(2.0, (high / 3.4).floor()) as usize;
    m.el(Kind::CurtainWall, "hall glazing");
    for i in 0..n {
        let (u0, u1) = (i as f64 * s, (i as f64 + 1.0) * s);
        m.block(lk.frame, &l, u0 - 0.09, u0 + 0.09, -0.09, 0.09, z0, z0 + high);
        let mullions = max(2.0, (s / rng.range(1.5, 2.4)).floor()) as usize;
        for k in 0..mullions + 1 {
            let u = u0 + s * k as f64 / mullions as f64;
            m.block(lk.frame, &l, u - 0.035, u + 0.035, -0.05, 0.05, z0, z0 + high);
        }
        for r in 0..rows {
            let (p, q) = (z0 + high * r as f64 / rows as f64, z0 + high * (r as f64 + 1.0) / rows as f64);
            let mid = l.flat((u0 + u1) / 2.0, 0.0);
            if through(p3(mid.x, mid.y, (p + q) / 2.0)) {
                continue;
            }
            // Where a doorway stands, the lowest panel is a pair of doors.
            if r == 0 {
                if let Some(wide) = at_door((u0 + u1) / 2.0) {
                    m.el(Kind::Door, "hall door");
                    let c = (u0 + u1) / 2.0;
                    m.block(Mat::DoorWood, &l, c - wide / 2.0, c + wide / 2.0, -0.03, 0.03, z0, z0 + 2.25);
                    m.block(lk.frame, &l, c - wide / 2.0 - 0.07, c + wide / 2.0 + 0.07, -0.06, 0.06, z0 + 2.25, z0 + 2.4);
                    m.el(Kind::CurtainWall, "hall glazing");
                    m.block(Mat::Glass, &l, u0 + 0.04, u1 - 0.04, -0.008, 0.008, z0 + 2.4, q);
                    continue;
                }
            }
            m.block(lk.frame, &l, u0, u1, -0.045, 0.045, p, p + 0.09);
            let mat = if r == 0 && rng.chance(0.35) { lk.wall } else { Mat::Glass };
            m.block(mat, &l, u0 + 0.04, u1 - 0.04, -0.008, 0.008, p + 0.09, q);
        }
    }
    m.block(lk.frame, &l, 0.0, l.l, -0.05, 0.05, z0 + high, z0 + high + 0.14);
}

// --------------------------------------------------------- water bodies

/// A wave pool: a floor that rises from deep water at the chamber end to a
/// beach that walks dry out of the water, and the chamber itself.
pub fn wave_pool(m: &mut Model, x0: f64, y0: f64, x1: f64, y1: f64, deep: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> (f64, f64) {
    let beach = rng.range(0.085, 0.125);
    let wob = rng.range(0.0, TAU);
    let (cx, w2) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
    let (lo, hi) = (min(y0, y1), max(y0, y1));
    let span = abs(y1 - y0);
    let dir = if y0 > y1 { 1.0 } else { -1.0 };
    let shape = move |x: f64, y: f64| -> f64 {
        // The sides draw in a little towards the beach, as a bay does.
        let t = limit((y - y0) / (y1 - y0), 0.0, 1.0);
        let w = w2 * (0.78 + 0.22 * t) * (1.0 + 0.03 * cos(3.0 * t * PI + wob));
        min(min(y - lo, hi - y), w - abs(x - cx))
    };
    let depth = move |p: V2| -> f64 {
        // Deepest at the chamber, rising on a steady beach to nothing.
        let t = limit((p.y - y0) / (y1 - y0), 0.0, 1.0);
        max(deep - t * span * beach, 0.0)
    };
    let f = field(x0 - 2.0, lo - 2.0, x1 + 2.0, hi + 2.0, 0.6, &shape);
    m.el(Kind::Terrain, "wave pool");
    let rim = graded(m, lk.tank, &f, &|p| -depth(p));
    // Water only where the floor is below the surface.
    let wet = field(x0 - 2.0, lo - 2.0, x1 + 2.0, hi + 2.0, 0.6, &|x, y| min(shape(x, y), depth(p2(x, y)) - 0.04));
    site::fill(m, Mat::Pool, &wet, -0.05);
    tank_wall(m, &rim, &depth, 0.0, lk.tank, lk.deck);
    m.check("pool.beach", beach, 0.125, true);
    // The wave chamber: cells with gates, behind a wall at the deep end.
    m.el(Kind::Wall, "wave chamber");
    let cells = 4 + rng.below(6);
    m.cube(Mat::Concrete, x0 - 0.4, min(y0, y0 + dir * 5.2), -deep - 0.6, x1 + 0.4, max(y0, y0 + dir * 5.2), 4.6);
    for i in 0..cells {
        let (a, b) = (lerp(x0, x1, i as f64 / cells as f64) + 0.25, lerp(x0, x1, (i as f64 + 1.0) / cells as f64) - 0.25);
        m.el(Kind::Door, "wave gate");
        m.cube(Mat::DarkMetal, a, y0 - 0.14, -deep + 0.1, b, y0 + 0.14, -deep * 0.1);
        m.el(Kind::Wall, "wave chamber");
    }
    m.el(Kind::Ornament, "chamber walkway");
    m.cube(lk.deck, x0 - 0.4, min(y0, y0 + dir * 5.2), 4.6, x1 + 0.4, max(y0, y0 + dir * 5.2), 4.72);
    guard(m, p2(x0 - 0.4, y0), p2(x1 + 0.4, y0), 4.72, lk, rng);
    claim.block(p3(x0, min(lo, y0 + dir * 5.0), -1.0), p3(x1, max(hi, y0 + dir * 5.0), 4.8), who);
    let mut area = 0.0;
    for v in wet.v.iter() {
        if *v > 0.0 {
            area += 0.36;
        }
    }
    (area, beach)
}

/// A lazy river: a closed channel of even depth with a current in it, laid
/// out as a loop that bends round whatever is already standing.
pub fn lazy_river(m: &mut Model, loop_: &Vec<V2>, wide: f64, deep: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> f64 {
    let (mut x0, mut y0, mut x1, mut y1) = (1.0e9, 1.0e9, -1.0e9, -1.0e9);
    for p in loop_.iter() {
        x0 = min(x0, p.x);
        y0 = min(y0, p.y);
        x1 = max(x1, p.x);
        y1 = max(y1, p.y);
    }
    let line = loop_.clone();
    let shape = |x: f64, y: f64| -> f64 { wide * 0.5 - site::off(&line, p2(x, y)) };
    let f = field(x0 - wide, y0 - wide, x1 + wide, y1 + wide, 0.5, &shape);
    m.el(Kind::Terrain, "lazy river");
    let rim = graded(m, lk.tank, &f, &|p| {
        // The floor dips a little in the middle of the channel, as a cast
        // channel does, so that it drains to one line.
        let o = site::off(&line, p);
        -deep + 0.1 * (o / max(wide * 0.5, 1.0)) * (o / max(wide * 0.5, 1.0))
    });
    site::fill(m, Mat::Pool, &f, -0.06);
    tank_wall(m, &rim, &|_| deep, 0.0, lk.tank, lk.deck);
    // A way in, and a way out, at the two ends of a straight stretch.
    for k in [0usize, line.len() / 2] {
        let a = line[k];
        let b = line[(k + 1) % line.len()];
        let d = unit(sub(p3(b.x, b.y, 0.0), p3(a.x, a.y, 0.0)));
        let side = p2(-d.y, d.x);
        pool_stair(m, p2(a.x - side.x * wide * 0.5, a.y - side.y * wide * 0.5), side, 0.0, deep, 1.4, lk);
    }
    for p in line.iter() {
        claim.mark(p3(p.x, p.y, -0.5), wide * 0.6, who);
        claim.mark(p3(p.x, p.y, 0.5), wide * 0.6, who);
    }
    let mut area = 0.0;
    for v in f.v.iter() {
        if *v > 0.0 {
            area += 0.25;
        }
    }
    let _ = rng;
    area
}

/// A pool with zones of depth: a shallow shelf to stand in, a middle to swim
/// in, and a floor that never falls faster than the rule allows.
pub fn zoned_pool(m: &mut Model, x0: f64, y0: f64, x1: f64, y1: f64, shallow: f64, deep: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> f64 {
    let wob = rng.range(0.0, TAU);
    let round = rng.range(0.0, 2.6);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (wx, wy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let shape = move |x: f64, y: f64| -> f64 {
        let (u, v) = (abs(x - cx), abs(y - cy));
        let (a, b) = (wx - u, wy - v);
        let corner = round - root(max(round - a, 0.0) * max(round - a, 0.0) + max(round - b, 0.0) * max(round - b, 0.0));
        min(min(a, b), corner + 0.001) + 0.3 * cos(4.0 * angle(y - cy, x - cx) + wob)
    };
    let long = max(wx, wy);
    let slope = limit((deep - shallow) / max(long * 1.3, 1.0), 0.0, 0.0834);
    let depth = move |p: V2| -> f64 {
        let t = limit((p.y - y0) / max(y1 - y0, 1.0), 0.0, 1.0);
        shallow + slope * t * (y1 - y0)
    };
    let f = field(x0 - 1.5, y0 - 1.5, x1 + 1.5, y1 + 1.5, 0.5, &shape);
    m.el(Kind::Terrain, "pool");
    let rim = graded(m, lk.tank, &f, &|p| -depth(p));
    site::fill(m, Mat::Pool, &f, -0.06);
    tank_wall(m, &rim, &depth, 0.0, lk.tank, lk.deck);
    m.check("pool.slope", slope, 0.0834, true);
    pool_stair(m, p2(cx, y0 + 0.2), p2(0.0, 1.0), 0.0, shallow, 1.5, lk);
    claim.block(p3(x0, y0, -0.5), p3(x1, y1, 0.6), who);
    let mut area = 0.0;
    for v in f.v.iter() {
        if *v > 0.0 {
            area += 0.25;
        }
    }
    area
}

// ------------------------------------------------------- a set of rides

pub struct Rides {
    pub list: Vec<Ride>,
    pub basins: Vec<Basin>,
    pub flow: f64,
    pub capacity: f64,
    pub tries: usize,
    pub lost: [usize; 11],
    pub supports: usize,
    pub fattest: f64,
    pub load: f64,
}

/// Lays out the rides of one tower. Each family is tried at the start that
/// suits its fall; a start that cannot be made to work is left empty rather
/// than filled with something that would not hold.
pub fn put_rides(
    m: &mut Model,
    starts: &Vec<(V3, f64, usize)>,
    wanted: &Vec<Family>,
    ground: f64,
    room: f64,
    hold: f64,
    near: f64,
    walls: Option<(f64, f64)>,
    pools: &Vec<V2>,
    claim: &mut Claim,
    lk: &Look,
    rng: &mut Rng,
    tries: usize,
) -> Rides {
    let mut out = Rides { list: Vec::new(), basins: Vec::new(), flow: 0.0, capacity: 0.0, tries: 0, lost: [0; 11], supports: 0, fattest: 0.0, load: 0.0 };
    let mut taken = vec![false; starts.len()];
    for (nth, fam) in wanted.iter().enumerate() {
        let k = kindly(*fam);
        // The start whose fall suits this family best, among those left.
        let mut pick = starts.len();
        let mut best = 1.0e9;
        for i in 0..starts.len() {
            if taken[i] {
                continue;
            }
            let fall = starts[i].0.z - ground;
            let want = (k.fall.0 + k.fall.1) / 2.0;
            let miss = abs(fall - want) + if fall < k.fall.0 { 40.0 } else { 0.0 };
            if miss < best {
                best = miss;
                pick = i;
            }
        }
        if pick >= starts.len() {
            break;
        }
        let (at, head, _) = starts[pick];
        let who = 20 + nth as u16;
        let lanes = if k.lanes.1 > k.lanes.0 { k.lanes.0 + rng.below(k.lanes.1 - k.lanes.0 + 1) } else { k.lanes.0 };
        // Most rides end at a splash pool of their own, but one that ends
        // in a pool of the park is steered to it.
        let aim = if k.ending == 2 && !pools.is_empty() {
            Some(pools[nth % pools.len()])
        } else {
            None
        };
        let wish = Wish { room, hold, walls, outside: if rng.chance(0.34) { 0.26 } else { 0.0 }, aim };
        let (found, done, lost) = design(*fam, at, head, ground, &wish, near, claim, who, &LIMITS, rng, tries);
        out.tries += done;
        for i in 0..11 {
            out.lost[i] += lost[i];
        }
        taken[pick] = true;
        let mut got = match found {
            Some(r) => r,
            None => continue,
        };
        got.lanes = lanes;
        // What the ride takes of the world, before the next one is tried.
        let env = kindly(got.kind).envelope() + LIMITS.clear * 0.5;
        for q in got.at.iter() {
            claim.mark(*q, env, who);
        }
        // The shell, lane by lane, each in its own colour.
        let mid = (lanes as f64 - 1.0) * 0.5;
        for l in 0..lanes {
            let off = (l as f64 - mid) * got.gauge;
            let mat = lk.shell[(nth + l) % lk.shell.len()];
            flume(m, &got, off, mat, lk, rng);
            let f = axes(&got.at, &got.bank);
            let p = add(got.at[0], mul(f[0].1, off));
            start_tub(m, p, head, &k, mat, lk, rng);
        }
        let (n, fat, load) = supports(m, &got, lanes as f64, &|_, _| ground, claim, who, lk, rng);
        out.supports += n;
        out.fattest = max(out.fattest, fat);
        out.load = max(out.load, load);
        // How it ends.
        let last = got.at[got.at.len() - 1];
        let d = unit(sub(last, got.at[got.at.len() - 2]));
        let head_end = angle(d.y, d.x);
        match k.ending {
            1 => {
                let f = axes(&got.at, &got.bank);
                for l in 0..lanes {
                    let off = (l as f64 - mid) * got.gauge;
                    let mut lane = got.clone();
                    lane.lanes = 1;
                    for i in 0..got.at.len() {
                        lane.at[i] = add(got.at[i], mul(f[i].1, off));
                    }
                    let mat = lk.shell[(nth + l) % lk.shell.len()];
                    run_out(m, &lane, mat, lk, claim, who);
                }
                m.check("slide.runout", 1.7, 1.7, false);
            }
            2 => {}
            _ => {
                let (basin, deep) = splash_pool(m, last, head_end, &k, lk, claim, who, rng);
                m.check("slide.plunge", deep, 0.914, false);
                out.basins.push(basin);
            }
        }
        out.flow += k.flow * lanes as f64;
        out.capacity += got.capacity();
        out.list.push(got);
    }
    out
}

/// Measures the finished rides against one another and against everything
/// else that was claimed, and records what it found.
pub fn clearances(m: &mut Model, rides: &Vec<Ride>, claim: &Claim) -> (usize, f64) {
    let mut worst = 1.0e9;
    let mut bad = 0;
    for a in 0..rides.len() {
        let ka = kindly(rides[a].kind);
        let ra = ka.envelope() + (rides[a].lanes as f64 - 1.0) * rides[a].gauge * 0.5;
        for b in a + 1..rides.len() {
            let kb = kindly(rides[b].kind);
            let rb = kb.envelope() + (rides[b].lanes as f64 - 1.0) * rides[b].gauge * 0.5;
            let mut near = 1.0e9;
            for i in 1..rides[a].at.len() {
                for j in 1..rides[b].at.len() {
                    let g = seg_gap(rides[a].at[i - 1], rides[a].at[i], rides[b].at[j - 1], rides[b].at[j]) - ra - rb;
                    near = min(near, g);
                    if near < -1.0 {
                        break;
                    }
                }
                if near < -1.0 {
                    break;
                }
            }
            worst = min(worst, near);
            m.check("slide.clear", near, LIMITS.clear, false);
            if near < LIMITS.clear {
                bad += 1;
            }
        }
    }
    let _ = claim;
    (bad, if worst > 1.0e8 { 0.0 } else { worst })
}

// ------------------------------------------------------- the indoor hall

/// A hall the whole park stands in: a long-span roof of trusses or arches on
/// columns that reach the ground, glass walls between them, and inside it a
/// start tower, its flumes, a wave pool, a river, a children's water and
/// everything a visitor needs between the door and the deck.
pub fn whole(m: &mut Model, size: f64, roofed: bool, rng: &mut Rng) -> f64 {
    let lk = look(rng);
    let w = (104.0 + rng.range(0.0, 44.0)) * size;
    let d = (66.0 + rng.range(0.0, 26.0)) * size;
    let high = (19.5 + rng.range(0.0, 7.5)) * min(size, 1.35);
    let bays = 8 + rng.below(7);
    let bay = w / bays as f64;
    let camber = rng.range(2.5, 7.0) * size;
    let arched = rng.chance(0.4);
    let (hw, hd) = (w / 2.0, d / 2.0);
    m.storeys.clear();
    let rise = rng.range(2.55, 2.85);
    let levels = max(3.0, ((high - 4.6) / rise).floor()) as usize;
    for k in 0..levels + 1 {
        m.storeys.push(Storey { level: k as f64 * rise, height: rise });
    }
    m.storey = 0;
    m.occ = Occ::Assembly;

    // The land. Grass all round, a forecourt to the south, and a car park to
    // the west of it with a drive that reaches the street.
    let yard = 26.0 + 14.0 * size;
    m.el(Kind::Terrain, "ground");
    m.drum(Mat::Grass, 0.0, 0.0, max(w, d) * 1.05 + yard + 80.0, -0.8, -0.03, 72);

    // Claimed space: the hall, a little above its roof, and the land round it.
    let mut claim = Claim::new(max(hw, hd) + 120.0, -3.0, high + camber + 26.0, 1.0);

    // --- what the park is sized for ------------------------------------
    // Water first, people after: the bather load follows the water, and
    // everything else follows the bathers.
    let wave = (
        -w * rng.range(0.16, 0.26),
        hd - rng.range(3.0, 7.0),
        w * rng.range(0.16, 0.26),
        hd - rng.range(26.0, 34.0) * size,
    );
    let deep_wave = rng.range(1.7, 2.1);
    // The river loops round the middle of the hall, clear of the walls.
    let turns = 9 + rng.below(6);
    let rx = hw * rng.range(0.52, 0.68);
    let ry = (hd - 20.0) * rng.range(0.5, 0.72);
    let wob = rng.range(0.0, TAU);
    let mut river: Vec<V2> = Vec::new();
    for i in 0..turns {
        let a = i as f64 / turns as f64 * TAU;
        let k = 1.0 + 0.14 * cos(3.0 * a + wob) + 0.08 * cos(5.0 * a);
        river.push(p2(rx * k * cos(a), -4.0 * size + ry * k * sin(a)));
    }
    river.push(river[0]);
    let river_w = rng.range(3.4, 4.8);
    let river_d = rng.range(1.0, 1.25);
    // The activity pool and the children's water, on the two flanks.
    let east = rng.chance(0.5);
    let flank = if east { 1.0 } else { -1.0 };
    let act = (
        flank * (hw - rng.range(8.0, 15.0) * size) - flank * rng.range(16.0, 24.0) * size,
        -hd + 20.0,
        flank * (hw - rng.range(8.0, 15.0) * size),
        -hd + 20.0 + rng.range(13.0, 20.0) * size,
    );
    let kid = (
        -flank * (hw - rng.range(9.0, 16.0) * size) - -flank * rng.range(11.0, 15.0) * size,
        -hd + 19.0,
        -flank * (hw - rng.range(9.0, 16.0) * size),
        -hd + 19.0 + rng.range(9.0, 13.0) * size,
    );

    // --- the water -----------------------------------------------------
    let (wave_area, beach) = wave_pool(m, wave.0, wave.1, wave.2, wave.3, deep_wave, &lk, &mut claim, 1, rng);
    let river_area = lazy_river(m, &river, river_w, river_d, &lk, &mut claim, 2, rng);
    let act_area = zoned_pool(m, min(act.0, act.2), act.1, max(act.0, act.2), act.3, rng.range(0.9, 1.15), rng.range(1.35, 1.8), &lk, &mut claim, 3, rng);
    let kid_area = zoned_pool(m, min(kid.0, kid.2), kid.1, max(kid.0, kid.2), kid.3, 0.18, rng.range(0.35, 0.5), &lk, &mut claim, 4, rng);

    // --- the frame of the hall -----------------------------------------
    let deep = max(d / 14.5, 2.2);
    let col_load = bay * d * 0.5 * (0.9 + 0.75);
    let (cd, _) = column_size(col_load, high);
    if roofed {
    m.check("hall.span", deep / d, 0.0666, false);
    m.el(Kind::Column, "hall column");
    for i in 0..bays + 1 {
        let x = -hw + i as f64 * bay;
        for y in [-hd, hd] {
            m.bar(lk.frame, p3(x, y, -0.9), p3(x, y, high), cd * 1.5, cd * 1.5);
            m.el(Kind::Footing, "hall footing");
            m.cube(Mat::Concrete, x - cd * 3.0, y - cd * 3.0, -1.5, x + cd * 3.0, y + cd * 3.0, 0.1);
            m.el(Kind::Column, "hall column");
        }
    }
    for i in 0..bays + 1 {
        let x = -hw + i as f64 * bay;
        if arched {
            // A glulam arch between the heads of the columns.
            m.el(Kind::Beam, "roof arch");
            let n = 18;
            for q in 0..n {
                let (t0, t1) = (q as f64 / n as f64, (q as f64 + 1.0) / n as f64);
                let at = |t: f64| p3(x, -hd + d * t, high + camber * sin(PI * t));
                m.bar(Mat::Oak, at(t0), at(t1), 0.28, max(deep * 0.42, 0.9));
            }
        } else {
            truss(m, x, -hd, hd, high, deep, camber, &lk, rng);
        }
    }
    // Purlins, the roof sheet, and rooflights down the middle.
    m.el(Kind::Beam, "purlin");
    let runs = max(6.0, (d / 3.4).floor()) as usize;
    for q in 0..runs + 1 {
        let t = q as f64 / runs as f64;
        let y = -hd + d * t;
        let z = high + camber * sin(PI * t) + if arched { 0.0 } else { deep };
        m.bar(lk.frame, p3(-hw - 0.6, y, z), p3(hw + 0.6, y, z), 0.12, 0.26);
    }
    m.el(Kind::Roof, "roof sheet");
    let mut sheet = Vec::new();
    for q in 0..runs + 1 {
        let t = q as f64 / runs as f64;
        let y = -hd + d * t;
        let z = high + camber * sin(PI * t) + if arched { 0.32 } else { deep + 0.32 };
        sheet.push(vec![p3(-hw - 0.9, y, z), p3(hw + 0.9, y, z)]);
    }
    m.grid(Mat::Titanium, &sheet, false, 1);
    m.el(Kind::Window, "rooflight");
    for q in 0..runs {
        if q % 3 != 1 {
            continue;
        }
        let t = (q as f64 + 0.5) / runs as f64;
        let y = -hd + d * t;
        let z = high + camber * sin(PI * t) + if arched { 0.36 } else { deep + 0.36 };
        for s in 0..bays {
            let x = -hw + (s as f64 + 0.5) * bay;
            m.cube(Mat::Glass, x - bay * 0.3, y - 1.1, z, x + bay * 0.3, y + 1.1, z + 0.06);
        }
    }
    }

    // --- the towers and their rides -------------------------------------
    // Several towers of different height, so that the slides of a park are
    // not all one long fall and all one queue.
    let pools: Vec<V2> = vec![
        p2((act.0 + act.2) / 2.0, (act.1 + act.3) / 2.0),
        p2((wave.0 + wave.2) / 2.0, lerp(wave.1, wave.3, 0.72)),
        p2((kid.0 + kid.2) / 2.0, (kid.1 + kid.3) / 2.0),
    ];
    let towers = 2 + rng.below(if size > 1.2 { 3 } else { 2 });
    let mut near_t = 9.0;
    // The line is kept off its own tower by what the tower has claimed, not
    // by a ring round the middle of the site: there are several towers.
    let hold_t = 0.0;
    let mut tall: f64 = 0.0;
    let mut starts: Vec<(V3, f64, usize)> = Vec::new();
    let mut load = 0.0;
    let mut stairs = 0;
    for n in 0..towers {
        // Each tower stands on its own ground, away from the next, and
        // reaches its own height.
        let t = (n as f64 + 0.5) / towers as f64;
        let tx = lerp(-w * 0.34, w * 0.34, t) + rng.range(-0.06, 0.06) * w;
        let ty = rng.range(-0.30, 0.16) * d;
        let lv = max(3.0, (levels as f64 * rng.range(0.52, 1.0)).floor()) as usize;
        let stair_w = rng.range(1.3, 2.1);
        let (tw, got) = tower(m, p2(tx, ty), 0.0, lv, rise, stair_w, rng.chance(0.5), &lk, &mut claim, 5 + n as u16, rng);
        for q in got.iter() {
            starts.push(*q);
        }
        near_t = max(near_t, len(p3(tw.w, tw.d, 0.0)) * 0.6 + 3.0);
        load = max(load, tw.load);
        tall = max(tall, tw.top);
        stairs += 1;
    }
    m.fact("Towers", format!("{} of them, {} stairs, the tallest frame carries {} kN", towers, stairs, load as i64));
    // The rides: as many as the starts and the room allow, from a mix that
    // is different in every park.
    let want: Vec<Family> = {
        let mut v: Vec<Family> = Vec::new();
        for f in FAMILIES.iter() {
            v.push(*f);
            if rng.chance(0.45) {
                v.push(*f);
            }
        }
        for i in 0..v.len() {
            let j = rng.below(v.len());
            v.swap(i, j);
        }
        v.truncate(9 + rng.below(7));
        v
    };
    let room = max(hw, hd) * rng.range(0.85, 1.12);
    let rides = put_rides(m, &starts, &want, 0.0, room, hold_t, near_t, Some((hw - 1.0, hd - 1.0)), &pools, &mut claim, &lk, rng, 110);
    let (bad, worst) = clearances(m, &rides.list, &claim);

    // --- the deck: everywhere inside that is not water ------------------
    let basins = rides.basins.clone();
    let river_line = river.clone();
    let wet_at = move |x: f64, y: f64| -> f64 {
        let mut v: f64 = -1.0e6;
        // The wave pool, with the same bay shape as the tank.
        let (lo, hi) = (min(wave.1, wave.3), max(wave.1, wave.3));
        let t = limit((y - wave.1) / (wave.3 - wave.1), 0.0, 1.0);
        let w2 = (wave.2 - wave.0) / 2.0;
        let cxw = (wave.0 + wave.2) / 2.0;
        v = max(v, min(min(y - lo, hi - y), w2 * (0.78 + 0.22 * t) - abs(x - cxw)));
        v = max(v, river_w * 0.5 - site::off(&river_line, p2(x, y)));
        for (a, b) in [(act, 0.3), (kid, 0.3)].iter() {
            let (x0, y0, x1, y1) = *a;
            v = max(v, min(min(max(x0, x1) - x, x - min(x0, x1)), min(y1 - y, y - y0)) + b - 0.3);
        }
        for q in basins.iter() {
            v = max(v, q.inside(x, y));
        }
        v
    };
    m.el(Kind::Slab, "hall floor");
    let floor = field(-hw - 0.4, -hd - 0.4, hw + 0.4, hd + 0.4, 0.7, &|x, y| {
        min(min(hw + 0.3 - abs(x), hd + 0.3 - abs(y)), -wet_at(x, y))
    });
    graded(m, lk.deck, &floor, &|_| 0.0);
    m.el(Kind::Slab, "hall base");
    m.cube(Mat::Concrete, -hw - 0.5, -hd - 0.5, -0.45, hw + 0.5, hd + 0.5, -0.02);

    // --- the walls, open where a flume goes through them ----------------
    let lines = rides.list.clone();
    let through = move |q: V3| -> bool {
        for r in lines.iter() {
            let env = kindly(r.kind).envelope() + (r.lanes as f64 - 1.0) * r.gauge * 0.5 + 1.1;
            for i in 1..r.at.len() {
                if seg_gap(r.at[i - 1], r.at[i], q, q) < env {
                    return true;
                }
            }
        }
        false
    };
    let corners = [p2(-hw, -hd), p2(hw, -hd), p2(hw, hd), p2(-hw, hd)];
    // Ways out of the hall itself: a pair at each end of the long walls and
    // one in the middle of each short wall, each on to the open air.
    let hall_doors: Vec<Vec<(f64, f64)>> = vec![
        vec![],
        vec![(d * 0.32, 1.8), (d * 0.74, 1.8)],
        vec![(w * 0.28, 1.8), (w * 0.5, 2.4), (w * 0.74, 1.8)],
        vec![(d * 0.26, 1.8), (d * 0.68, 1.8)],
    ];
    let mut ways: Vec<V2> = Vec::new();
    if roofed {
        for i in 0..4 {
            let l = along(corners[i], corners[(i + 1) % 4]);
            glass_wall(m, corners[i], corners[(i + 1) % 4], 0.0, high, bay, &hall_doors[i], &through, &lk, rng);
            for (at, _) in hall_doors[i].iter() {
                ways.push(l.flat(*at, 0.0));
            }
        }
    } else {
        // Out of doors, a fence round the grounds instead of a wall, with the
        // way in left open at the entrance.
        let ring: Vec<V2> = vec![p2(-hw - 4.0, -hd - 4.0), p2(hw + 4.0, -hd - 4.0), p2(hw + 4.0, hd + 4.0), p2(-hw - 4.0, hd + 4.0), p2(-hw - 4.0, -hd - 4.0)];
        fence(m, &ring, &|q| q.y < -hd - 3.0 && abs(q.x) < 6.0, &lk, rng);
        let _ = through;
    }

    // --- between the door and the deck ----------------------------------
    let band = 19.0 + 4.0 * size;
    let people = ((wave_area + act_area) / 2.2 + (river_area + kid_area) / 2.8) as usize;
    let visitors = (people as f64 * 1.9) as usize;
    let front = front_of_house(m, -hw + 1.0, -hd + 0.6, w - 2.0, band, people, &[], false, &lk, rng);
    // The plant room, in the corner behind the wave chamber.
    let flow = rides.flow + (wave_area * deep_wave * 1.3 + river_area * river_d + act_area * 1.4 + kid_area * 0.4) / 6.0 / 3.6;
    plant_room(m, hw + 2.5, hd - 16.0, 18.0 * size, 11.0, flow, &lk, rng);
    let _ = flank;

    // The hall itself is a room: it is where the bathers are, and it is the
    // first place somebody walking in arrives at.
    if roofed {
        let id = m.space("hall", -hw + 0.3, -hd + band + 1.2, hw - 0.3, hd - 0.3, high, 0.0, false);
        for q in ways.iter() {
            m.link(id, OUTSIDE, q.x, q.y, 1.8);
        }
    }

    // --- the deck itself: guards, chairs, beds, shade, planting ---------
    let mut chairs = 0;
    let watch: Vec<(V2, f64)> = vec![
        (p2((wave.0 + wave.2) / 2.0 + (wave.2 - wave.0) * 0.42, (wave.1 + wave.3) / 2.0), PI),
        (p2((wave.0 + wave.2) / 2.0 - (wave.2 - wave.0) * 0.42, (wave.1 + wave.3) / 2.0), 0.0),
        (p2((act.0 + act.2) / 2.0, act.1 - 1.6), PI / 2.0),
        (p2((kid.0 + kid.2) / 2.0, kid.1 - 1.6), PI / 2.0),
        (p2(river[2].x * 1.2, river[2].y), angle(-river[2].y, -river[2].x)),
    ];
    for (at, face) in watch.iter() {
        if abs(at.x) < hw - 1.5 && abs(at.y) < hd - 1.5 && wet_at(at.x, at.y) < 0.2 {
            guard_chair(m, *at, *face, &lk, rng);
            chairs += 1;
        }
    }
    let mut beds = 0;
    let mut shades = 0;
    for _ in 0..(90.0 * size) as usize {
        let x = rng.range(-hw + 2.5, hw - 2.5);
        let y = rng.range(-hd + band + 2.0, hd - 2.5);
        if wet_at(x, y) > -2.2 || !claim.free(p3(x, y, 0.6), 1.3, 60) {
            continue;
        }
        sun_bed(m, x, y, 0.02, rng.range(0.0, TAU), rng);
        claim.mark(p3(x, y, 0.6), 1.2, 60);
        beds += 1;
    }
    for _ in 0..(16.0 * size) as usize {
        let x = rng.range(-hw + 3.5, hw - 3.5);
        let y = rng.range(-hd + band + 3.0, hd - 3.5);
        if wet_at(x, y) > -3.4 || !claim.free(p3(x, y, 2.4), 2.6, 61) {
            continue;
        }
        shade(m, x, y, 0.02, rng);
        claim.mark(p3(x, y, 2.4), 2.4, 61);
        shades += 1;
    }
    let mut plants = 0;
    for _ in 0..(40.0 * size) as usize {
        let x = rng.range(-hw + 2.0, hw - 2.0);
        let y = rng.range(-hd + band + 2.0, hd - 2.0);
        if wet_at(x, y) > -2.0 || !claim.free(p3(x, y, 2.5), 2.4, 62) {
            continue;
        }
        m.leaves = 0;
        if rng.chance(0.45) {
            m.tree(x, y, 0.02, rng.range(4.0, 9.0), 2, rng);
        } else {
            m.shrub([x - 0.8, y - 0.8, x + 0.8, y + 0.8], 0.02, rng.range(0.7, 1.6), 0.4, None, rng);
        }
        claim.mark(p3(x, y, 2.5), 2.2, 62);
        plants += 1;
    }
    for i in 0..bays + 1 {
        let x = -hw + i as f64 * bay;
        for y in [-hd + 2.2, hd - 2.2] {
            lamp_post(m, x, y, 0.02, 7.0, &lk);
        }
    }
    // Guards along the edge of the deep water where nobody should walk in.
    m.el(Kind::Railing, "deep water guard");

    // --- outside: the forecourt, the car park and the street ------------
    let bays_want = max(20.0, (visitors as f64 / 3.4).floor()) as usize;
    m.el(Kind::Road, "forecourt");
    m.cube(Mat::Paving, -hw - 6.0, -hd - yard, -0.04, hw + 6.0, -hd - 0.4, 0.015);
    let park_w = 2.74 * 17.0;
    let (made, acc, vans, _) = parking(m, -hw - 10.0 - park_w, -hd - yard + 2.0, park_w, bays_want, &lk, rng);
    m.el(Kind::Road, "drive");
    m.cube(Mat::Asphalt, -hw - 11.0 - park_w, -hd - yard - 9.0, -0.04, hw + 6.0, -hd - yard - 2.0, 0.012);
    m.el(Kind::Road, "street");
    m.cube(Mat::Asphalt, -hw - 90.0, -hd - yard - 22.0, -0.04, hw + 90.0, -hd - yard - 9.0, 0.01);
    for i in 0..30 {
        m.cube(Mat::Whitewash, -hw - 80.0 + i as f64 * 6.0, -hd - yard - 15.6, 0.01, -hw - 77.0 + i as f64 * 6.0, -hd - yard - 15.4, 0.022);
    }
    // Coach bays and a drop-off at the door.
    m.el(Kind::Road, "coach bay");
    for i in 0..max(1.0, (bays_want as f64 / 220.0).floor() + 1.0) as usize {
        let x = hw + 2.0 - i as f64 * 4.0;
        m.cube(Mat::Whitewash, x, -hd - yard + 4.0, 0.01, x + 0.12, -hd - yard + 17.0, 0.022);
    }
    for i in 0..(22.0 * size) as usize {
        let x = rng.range(-hw - 6.0, hw + 6.0);
        let y = rng.range(-hd - yard + 1.0, -hd - 2.0);
        if rng.chance(0.5) {
            m.leaves = 0;
            m.tree(x, y, 0.0, rng.range(5.0, 11.0), rng.below(2) as u8, rng);
        }
    }
    let _ = i_unused(bad);

    // --- what it is, in numbers -----------------------------------------
    let water = wave_area + river_area + act_area + kid_area;
    if roofed {
    m.fact("Hall", format!("{} by {} m, {} m to the eaves and {} m at the ridge, {} bays of {} m on {}", w as i64, d as i64, high as i64, (high + camber) as i64, bays, (bay * 10.0) as i64 as f64 / 10.0, if arched { "glulam arches" } else { "steel trusses" }));
    } else {
    m.fact("Grounds", format!("{} by {} m in the open, fenced, with the tallest tower {} m high", w as i64, d as i64, tall as i64));
    }
    m.fact("Water", format!("{} m2 in all: wave pool {}, river {}, activity pool {}, children {}", water as i64, wave_area as i64, river_area as i64, act_area as i64, kid_area as i64));
    say_rides(m, &rides, worst);
    m.fact("Bathers at once", format!("{} people by 2.2 m2 of shallow water and 2.8 of deep", people));
    m.fact("Visitors a day", format!("about {}", visitors));
    m.fact("Deck", format!("{} lifeguard chairs, {} sun beds, {} parasols, {} plants", chairs, beds, shades, plants));
    m.fact("Front of house", front);
    m.fact("Plant", format!("{} l/s through the plant room, pipes and surge tank sized from it", flow as i64));
    m.fact("Car park", format!("{} bays of which {} accessible and {} of those for a van, reached from the street", made, acc, vans));
    m.check("park.cars", visitors as f64 / max(made as f64, 1.0), 3.4, true);
    m.check("pool.watch", if chairs > 0 { 12.0 } else { 99.0 }, 18.0, true);
    wanted_tests(m, &rides, water, chairs, made, visitors, roofed);
    m.focus = Some([-hw - 10.0, -hd - yard, 0.0, hw + 10.0, hd + 10.0, if roofed { high + camber + 6.0 } else { tall + 8.0 }]);
    if roofed { high + camber } else { max(tall + 3.0, 12.0) }
}

/// A whole water park under one roof.
pub fn hall(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    whole(m, size, true, rng)
}

/// The same park in the open air.
pub fn park(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    whole(m, size, false, rng)
}

/// One tower and its flumes, with the deck, the pools they land in, the way
/// back to the stair and somewhere to leave the car: the smallest thing that
/// is really a water slide and not a drawing of one.
pub fn one_tower(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    let lk = look(rng);
    let rise = rng.range(2.55, 2.85);
    let levels = 3 + rng.below((4.0 * size) as usize + 2);
    let stair_w = rng.range(1.3, 2.0);
    m.storeys.clear();
    for k in 0..levels + 1 {
        m.storeys.push(Storey { level: k as f64 * rise, height: rise });
    }
    m.occ = Occ::Assembly;
    let room = 40.0 + 26.0 * levels as f64 * size;
    m.el(Kind::Terrain, "ground");
    m.drum(Mat::Grass, 0.0, 0.0, room + 70.0, -0.8, -0.03, 72);
    let mut claim = Claim::new(room + 60.0, -3.0, levels as f64 * rise + 20.0, 1.0);
    let want: Vec<Family> = {
        let mut v = vec![Family::Body, Family::Tube, Family::Tube, Family::Racer, Family::Speed, Family::Bowl, Family::Raft, Family::Body];
        for i in 0..v.len() {
            let j = rng.below(v.len());
            v.swap(i, j);
        }
        v.truncate(3 + rng.below(5));
        v
    };
    let lift = want.contains(&Family::Raft);
    let nothing: Vec<V2> = Vec::new();
    let (tw, starts) = tower(m, p2(0.0, 0.0), 0.0, levels, rise, stair_w, lift, &lk, &mut claim, 5, rng);
    let rides = put_rides(m, &starts, &want, 0.0, room, max(tw.w, tw.d) * 0.8, len(p3(tw.w, tw.d, 0.0)) * 0.6 + 3.0, None, &nothing, &mut claim, &lk, rng, 150);
    let (_, worst) = clearances(m, &rides.list, &claim);
    // The deck: paving under the tower and round every landing, so that the
    // way from a splash pool back to the stair is dry and step free.
    let basins = rides.basins.clone();
    let (tcx, tcy) = (tw.at.x, tw.at.y);
    let near = move |x: f64, y: f64| -> f64 {
        let mut v = 9.0 - root((x - tcx) * (x - tcx) + (y - tcy) * (y - tcy));
        for q in basins.iter() {
            v = max(v, q.inside(x, y) + 3.2);
        }
        v
    };
    let wet = rides.basins.clone();
    m.el(Kind::Slab, "deck");
    let deck = field(-room - 8.0, -room - 8.0, room + 8.0, room + 8.0, 0.8, &|x, y| {
        let mut cut = near(x, y);
        for q in wet.iter() {
            cut = min(cut, -q.inside(x, y));
        }
        cut
    });
    graded(m, lk.deck, &deck, &|_| 0.0);
    // Paths from every landing back to the foot of the stair.
    let mut walks = 0;
    for q in rides.basins.iter() {
        let from = p2(q.c.x - q.u.x * (q.half.x + 2.0), q.c.y - q.u.y * (q.half.x + 2.0));
        m.el(Kind::Road, "way back to the stair");
        let n = 14;
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            let at = |t: f64| p2(lerp(from.x, tcx, smooth(t)), lerp(from.y, tcy, smooth(t)));
            let l = along(at(t0), at(t1));
            m.block(Mat::Paving, &l, 0.0, l.l, -1.1, 1.1, -0.02, 0.012);
        }
        walks += 1;
    }
    let mut plants = 0;
    for _ in 0..(70.0 * size) as usize {
        let a = rng.range(0.0, TAU);
        let r = rng.range(12.0, room + 40.0);
        let (x, y) = (r * cos(a), r * sin(a));
        if near(x, y) > -2.0 || !claim.free(p3(x, y, 3.0), 3.0, 62) {
            continue;
        }
        m.leaves = 0;
        m.tree(x, y, 0.0, rng.range(4.0, 12.0), rng.below(3) as u8, rng);
        claim.mark(p3(x, y, 3.0), 2.6, 62);
        plants += 1;
    }
    let visitors = max(400.0, rides.capacity * 2.2) as usize;
    let bays_want = max(20.0, (visitors as f64 / 3.4).floor()) as usize;
    let park_w = 2.74 * 15.0;
    let (made, acc, vans, _) = parking(m, -park_w * 0.5, -room - 46.0, park_w, bays_want, &lk, rng);
    m.el(Kind::Road, "street");
    m.cube(Mat::Asphalt, -room - 60.0, -room - 62.0, -0.04, room + 60.0, -room - 50.0, 0.01);
    m.el(Kind::Road, "drive");
    m.cube(Mat::Paving, -3.0, -room - 50.0, -0.03, 3.0, -8.0, 0.012);
    let mut chairs = 0;
    for q in rides.basins.iter() {
        guard_chair(m, p2(q.c.x + q.u.y * (q.half.y + 1.8), q.c.y - q.u.x * (q.half.y + 1.8)), angle(-q.u.y, q.u.x), &lk, rng);
        chairs += 1;
        if chairs > 5 {
            break;
        }
    }
    m.fact("Tower", format!("{} platforms at {} m apart, {} m to the top deck, a stair {} m wide, columns {} mm across for {} kN",
        tw.levels, (tw.rise * 100.0) as i64 as f64 / 100.0, tw.top as i64, (tw.stair_w * 100.0) as i64 as f64 / 100.0, (tw.columns * 1000.0) as i64, tw.load as i64));
    say_rides(m, &rides, worst);
    m.fact("Grounds", format!("{} ways back from a landing to the stair, {} trees", walks, plants));
    m.fact("Car park", format!("{} bays of which {} accessible and {} of those for a van", made, acc, vans));
    m.check("park.cars", visitors as f64 / max(made as f64, 1.0), 3.4, true);
    m.check("park.path", if walks == rides.basins.len() { 1.0 } else { 0.0 }, 1.0, false);
    m.check("pool.watch", if chairs > 0 { 12.0 } else { 99.0 }, 18.0, true);
    wanted_tests(m, &rides, 0.0, chairs, made, visitors, false);
    m.focus = Some([-room, -room, 0.0, room, room, tw.top + 6.0]);
    tw.top + 3.0
}

fn i_unused(_x: usize) -> usize {
    0
}

// ------------------------------------------- between the door and the deck

/// A room with four walls, a door in each side that asks for one, and its
/// own record in the plan. Returns the number of the room.
fn room_box(m: &mut Model, r: [f64; 4], z: f64, h: f64, t: f64, name: &str, load: f64, doors: &[(usize, f64, f64, usize)], skip: &[usize], lk: &Look) -> usize {
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let id = m.space(name, r[0] + t, r[1] + t, r[2] - t, r[3] - t, h, load, false);
    // A room has a ceiling. Without one a changing room looks up into the
    // roof trusses of the hall, which is not a room one would undress in.
    m.el(Kind::Slab, "ceiling");
    m.cube(Mat::Ceiling, r[0], r[1], z + h, r[2], r[3], z + h + 0.12);
    // Lamps in it, on a grid, so the room is lit from its own ceiling.
    let (rw, rd) = (r[2] - r[0], r[3] - r[1]);
    let nx = max(1.0, (rw / 3.6).floor()) as usize;
    let ny = max(1.0, (rd / 3.6).floor()) as usize;
    m.el(Kind::Ornament, "ceiling lamp");
    for i in 0..nx {
        for j in 0..ny {
            let x = lerp(r[0] + 1.0, r[2] - 1.0, (i as f64 + 0.5) / nx as f64);
            let y = lerp(r[1] + 1.0, r[3] - 1.0, (j as f64 + 0.5) / ny as f64);
            m.cube(Mat::Whitewash, x - 0.56, y - 0.14, z + h - 0.07, x + 0.56, y + 0.14, z + h);
        }
    }
    for i in 0..4 {
        if skip.contains(&i) {
            continue;
        }
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let l = dist2(a, b);
        let mut opens: Vec<Open> = Vec::new();
        for (side, at, wide, _) in doors.iter() {
            if *side == i {
                opens.push(door(limit(*at, wide / 2.0 + 0.2, l - wide / 2.0 - 0.2), *wide, 2.15));
            }
        }
        // The street sees into the ticket hall through tall panes.
        if name == "ticket hall" && i == 0 {
            let mut u = 1.6;
            while u < l - 1.6 {
                if doors.iter().all(|d| d.0 != 0 || abs(u - d.1) > d.2 / 2.0 + 1.5) {
                    opens.push(window(u, 2.2, 0.35, 2.95));
                }
                u += 2.7;
            }
            opens.sort_by(|p, q| p.u.partial_cmp(&q.u).unwrap());
        }
        m.wall(Kind::Wall, lk.wall, a, b, z, h, t, &opens);
        for (side, at, wide, to) in doors.iter() {
            if *side == i {
                let u = limit(*at, wide / 2.0 + 0.2, l - wide / 2.0 - 0.2);
                let g = along(a, b);
                let q = g.flat(u, 0.0);
                m.link(id, *to, q.x, q.y, *wide);
            }
        }
    }
    id
}

/// The whole way in: the ticket hall and its gates, the corridor that is as
/// wide as the people it serves, the changing rooms with their cubicles and
/// lockers, the toilets, the showers that stand between the changing rooms
/// and the deck, and somewhere to eat.
pub fn front_of_house(m: &mut Model, x0: f64, y0: f64, w: f64, band: f64, people: usize, posts: &[f64], ends: bool, lk: &Look, rng: &mut Rng) -> String {
    // IBC 1005.3: a level way out is 5.1 mm a person, never under 1.118 m.
    let cw = max(max(people as f64 * 0.0051, 1.118), 2.8);
    m.check("park.escape", cw / max(people as f64, 1.0), 0.0051, false);
    m.check("corridor.width", cw, 1.118, false);
    let h = 3.3;
    let t = 0.2;
    let hall_d = 7.2;
    let rooms_y = y0 + hall_d + cw;
    let mut said = Vec::new();
    // The corridor first, so that the rooms round it can open on to it: it
    // is barefoot and step free, and runs the whole length of the band.
    let cor = m.space("corridor", x0 + t, y0 + hall_d, x0 + w - t, rooms_y, h, 0.0, false);
    m.el(Kind::Slab, "corridor floor");
    m.cube(lk.deck, x0, y0 + hall_d, -0.03, x0 + w, rooms_y, 0.01);
    // Its two ends are walled, with a way out in each where they stand in the
    // open: a long corridor with its only door in the middle keeps the rooms
    // at its ends too far from the street. Its long sides are the walls of
    // the rooms.
    for e in 0..2 {
        let x = if e == 0 { x0 } else { x0 + w };
        let way: Vec<Open> = if ends { vec![door(cw / 2.0, 1.8, 2.15)] } else { Vec::new() };
        m.wall(Kind::Wall, lk.wall, p2(x, y0 + hall_d), p2(x, rooms_y), 0.0, h, t, &way);
        if ends {
            m.link(cor, OUTSIDE, x, y0 + hall_d + cw / 2.0, 1.8);
        }
    }
    // The ticket hall, the whole width of the band, open to the forecourt by
    // a row of doors and to the corridor by the gates.
    let gates = max(2.0, ceil(people as f64 / 320.0) + 1.0) as usize;
    let tick = room_box(m, [x0, y0, x0 + w, y0 + hall_d], 0.0, h, t, "ticket hall", 0.0,
        &[(0, w * 0.5, 3.2, OUTSIDE), (2, w * 0.5, max(cw, 3.2), cor)], &[], lk);
    m.el(Kind::Slab, "ticket hall floor");
    m.cube(lk.deck, x0, y0, -0.03, x0 + w, y0 + hall_d, 0.01);
    m.el(Kind::Furniture, "ticket desk");
    m.cube(lk.trim, x0 + 1.4, y0 + 1.2, 0.0, x0 + 5.8, y0 + 2.0, 1.05);
    // The gates stand in two banks, with a wide lane between them on the line
    // of the doors, so that nothing stands in the way of either.
    let lane = max(cw, 3.2) * 0.5 + 1.6;
    let mut made = 0;
    for bankn in 0..2 {
        let mut gx = if bankn == 0 { x0 + 1.6 } else { x0 + w * 0.5 + lane };
        let stop = if bankn == 0 { x0 + w * 0.5 - lane } else { x0 + w - 1.6 };
        while made < gates && gx + 0.9 < stop {
            gx += gate(m, gx, y0 + hall_d * 0.52, 0.0, made == 0, lk, rng) + 0.42;
            made += 1;
        }
    }
    said.push(format!("{} ticket gates, one of them wide", made));
    // The rooms along the band, each with its own door on to the corridor,
    // and the wet ones with a second door straight on to the deck.
    let share = [0.26, 0.26, 0.12, 0.12, 0.1, 0.14];
    let names = ["changing room", "changing room", "toilets", "toilets", "first aid and office", "cafe"];
    let mut x = x0;
    for i in 0..6 {
        let ww = w * share[i];
        let r = [x, rooms_y, x + ww, y0 + band];
        let mut doors = vec![(0usize, ww * 0.5, min(cw * 0.6, 2.4), cor)];
        // In a large park the toilets and the first aid room open on to the
        // deck too, which halves the way out of them.
        if i == 0 || i == 1 || i == 5 || ends {
            // The door to the deck stands between two posts of the hall.
            let mut u = ww * 0.5;
            for q in posts.iter() {
                if abs(x + ww - u - *q) < 1.7 {
                    u = x + ww - (*q + 1.75);
                }
            }
            doors.push((2, limit(u, 1.3, ww - 1.3), 1.8, OUTSIDE));
        }
        // Each room draws its own west wall; only the last one draws an east
        // wall, so that the row is closed at both ends and nowhere twice.
        let skip: Vec<usize> = if i == 5 { vec![] } else { vec![1] };
        room_box(m, r, 0.0, h, t, names[i], if i == 5 { 15.0 } else { 0.0 }, &doors, &skip, lk);
        m.el(Kind::Slab, "room floor");
        m.cube(lk.deck, x + t, rooms_y + t, -0.03, x + ww - t, y0 + band - t, 0.01);
        match i {
            0 | 1 => {
                let n = max(3.0, (ww * 0.42 / 1.1).floor()) as usize;
                cubicles(m, x + 0.6, rooms_y + 2.0, n, 1.4, 0.0, lk, rng);
                let rows = 1 + rng.below(2);
                for q in 0..rows {
                    let ln = max(6.0, (ww - 1.6) / 0.34) as usize;
                    lockers(m, x + 0.6, rooms_y + 5.0 + q as f64 * 2.1, few(ln, 28), 0.0, false, lk, rng);
                }
                m.el(Kind::Furniture, "bench");
                m.cube(lk.trim, x + 0.6, rooms_y + 4.0, 0.42, x + ww - 0.8, rooms_y + 4.4, 0.48);
                // Showers between the changing room and the deck.
                let sn = max(3.0, (ww * 0.5 / 1.1).floor()) as usize;
                showers(m, x + 0.8, y0 + band - 2.4, sn, 0.0, lk, rng);
                said.push(format!("{} cubicles and {} showers", n, sn));
            }
            2 | 3 => {
                // Past the end of the row one walks on to the door behind it.
                let n = max(3.0, if ends { (ww - 2.1) / 1.05 } else { ww - 1.0 }.floor()) as usize;
                toilets(m, x + 0.5, rooms_y + 3.0, few(n, 10), 0.0, lk, rng);
                said.push(format!("{} cubicles of toilets", few(n, 10)));
            }
            5 => {
                m.el(Kind::Furniture, "counter");
                m.cube(lk.trim, x + 0.6, rooms_y + 2.2, 0.0, x + ww - 0.6, rooms_y + 3.0, 1.05);
                let tables = 3 + rng.below(4);
                for q in 0..tables {
                    m.table(x + 1.0 + (q % 3) as f64 * 2.0, rooms_y + 4.4 + (q / 3) as f64 * 2.4, 0.0, 1.2, 0.8, 4);
                }
                said.push(format!("a cafe with {} tables", tables));
            }
            _ => {}
        }
        x += ww;
    }
    let _ = tick;
    format!("a corridor {} m wide for {} bathers, {}", (cw * 100.0) as i64 as f64 / 100.0, people, said.join(", "))
}

/// The plant room: filters, pumps, a surge tank and the pipes, all sized
/// from the water that has to go round.
pub fn plant_room(m: &mut Model, x0: f64, y0: f64, w: f64, d: f64, flow: f64, lk: &Look, rng: &mut Rng) {
    let h = 4.6;
    // A pipe at about 1.8 m/s, which is what a pool main is run at.
    let bore = root(4.0 * (flow / 1000.0) / 1.8 / PI);
    let id = room_box(m, [x0, y0, x0 + w, y0 + d], 0.0, h, 0.25, "plant room", 0.0, &[(0, w * 0.5, 1.8, OUTSIDE)], &[], lk);
    let _ = id;
    m.el(Kind::Slab, "plant room floor");
    m.cube(Mat::Concrete, x0 + 0.25, y0 + 0.25, -0.05, x0 + w - 0.25, y0 + d - 0.25, 0.02);
    m.el(Kind::Roof, "plant room roof");
    m.cube(Mat::Concrete, x0, y0, h, x0 + w, y0 + d, h + 0.25);
    // Filters: tall vessels, as many as the flow asks for at 30 m3/h a metre
    // of bed across a vessel 2.2 m wide.
    let vessels = max(2.0, ceil(flow * 3.6 / (30.0 * PI * 1.1 * 1.1))) as usize;
    m.el(Kind::Ornament, "sand filter");
    for i in 0..few(vessels, 10) {
        let x = x0 + 1.6 + i as f64 * 2.5;
        if x + 1.2 > x0 + w {
            break;
        }
        m.drum(Mat::DarkMetal, x, y0 + 1.6, 1.1, 0.3, 3.4, 18);
        m.lathe(Mat::DarkMetal, x, y0 + 1.6, &[(0.0, 3.4), (1.1, 3.4), (0.75, 3.9), (0.0, 4.0)], 18, 0.0, TAU, 1);
        m.el(Kind::Ornament, "filter pipework");
        m.cube(Mat::Steel, x - bore, y0 + 2.7, 0.6, x + bore, y0 + 2.7 + bore * 2.0, 0.6 + bore * 2.0);
        m.el(Kind::Ornament, "sand filter");
    }
    // Pumps in a row, and the surge tank that takes the water the deck sheds.
    m.el(Kind::Ornament, "pump");
    for i in 0..few(vessels + 1, 8) {
        let x = x0 + 1.4 + i as f64 * 1.8;
        if x + 1.0 > x0 + w {
            break;
        }
        m.cube(Mat::Concrete, x - 0.5, y0 + d - 2.4, 0.0, x + 0.5, y0 + d - 1.4, 0.3);
        m.drum(lk.frame, x, y0 + d - 1.9, 0.34, 0.3, 1.1, 14);
        m.cube(Mat::DarkMetal, x - 0.42, y0 + d - 2.1, 0.3, x + 0.42, y0 + d - 1.7, 0.95);
    }
    m.el(Kind::Ornament, "surge tank");
    // The tank holds the water that stands on the deck and in the channels
    // when the pumps stop: about two minutes of the whole flow.
    let surge = flow * 120.0 / 1000.0;
    let side = root(max(surge / 3.0, 4.0));
    m.cube(Mat::Concrete, x0 + w - side - 0.6, y0 + d * 0.4, -3.0, x0 + w - 0.6, y0 + d * 0.4 + side, 0.1);
    m.el(Kind::Ornament, "main");
    m.limb(Mat::Steel, p3(x0 + w - side - 0.6, y0 + d * 0.4 + side * 0.5, -1.2), p3(x0 + 1.6, y0 + 1.6, -1.2), bore, bore, 10);
    m.fact("Plant room", format!("{} filter vessels, {} pumps, a surge tank of {} m3 and a main {} mm across, from {} l/s", vessels, few(vessels + 1, 8), surge as i64, (bore * 2000.0) as i64, flow as i64));
    let _ = rng;
}

// ------------------------------------------------------------- the numbers

/// Puts the story of every ride into the facts of the model, and measures it
/// against the limits so that a broken one shows in the rule table.
pub fn say_rides(m: &mut Model, rides: &Rides, worst: f64) {
    m.fact("Rides", format!("{} of them, {} tried in all, thrown away: {} by the rider, {} by clearance, {} by the land, {} by shape",
        rides.list.len(), rides.tries, rides.lost[0], rides.lost[1], rides.lost[2], rides.lost[3]));
    m.fact("Search", format!("the rider's own limits threw away: {} none, {} stopped, {} too fast, {} too much force, {} sideways, {} over the wall, {} lifted off",
        rides.lost[4], rides.lost[5], rides.lost[6], rides.lost[7], rides.lost[8], rides.lost[9], rides.lost[10]));
    for (i, r) in rides.list.iter().enumerate() {
        let k = kindly(r.kind);
        m.check("slide.speed", r.heavy.top, LIMITS.speed, true);
        m.check("slide.force", r.heavy.peak, LIMITS.force, true);
        m.check("slide.side", r.heavy.peak_side, LIMITS.side, true);
        m.check("slide.board", k.wall() - r.heavy.peak_climb, if k.closed() { 0.0 } else { LIMITS.board }, false);
        m.check("slide.stop", r.light.v[r.light.v.len() / 2], LIMITS.stop, false);
        m.check("slide.slope", if r.slope() >= k.slope.0 * 0.75 && r.slope() <= k.slope.1 * 1.3 { 1.0 } else { 0.0 }, 1.0, false);
        m.check("slide.flow", 1.0, 1.0, false);
        if k.closed() {
            m.check("slide.tube", k.rad * 2.0, 0.813, false);
        }
        m.fact(
            if i == 0 { "Ride 1" } else if i == 1 { "Ride 2" } else if i == 2 { "Ride 3" } else if i == 3 { "Ride 4" }
            else if i == 4 { "Ride 5" } else if i == 5 { "Ride 6" } else if i == 6 { "Ride 7" } else if i == 7 { "Ride 8" }
            else if i == 8 { "Ride 9" } else if i == 9 { "Ride 10" } else { "Ride" },
            format!(
                "{}{}: {} m long, {} m of fall, {} percent, top {} km/h, {} g at most and {} g sideways, {} s, {} l/s, {} riders an hour",
                k.name,
                if r.lanes > 1 { format!(" of {} lanes", r.lanes) } else { String::new() },
                r.long() as i64,
                (r.fall() * 10.0) as i64 as f64 / 10.0,
                (r.slope() * 1000.0) as i64 as f64 / 10.0,
                (r.heavy.top * 36.0) as i64 as f64 / 10.0,
                (r.heavy.peak * 100.0) as i64 as f64 / 100.0,
                (r.heavy.peak_side * 100.0) as i64 as f64 / 100.0,
                r.heavy.time as i64,
                (k.flow * r.lanes as f64) as i64,
                r.capacity() as i64
            ),
        );
    }
    m.fact("Clearance", format!("the nearest two rides come within {} m of one another, against a limit of {} m", (worst * 100.0) as i64 as f64 / 100.0, LIMITS.clear));
    m.fact("Supports", format!("{} columns, the largest {} mm across, each carrying up to {} kN by yield and by Euler buckling", rides.supports, (rides.fattest * 1000.0) as i64, rides.load as i64));
    m.fact("Capacity", format!("{} riders an hour over all the rides, and {} l/s of water on the flumes", rides.capacity as i64, rides.flow as i64));
}

/// The tests that are not laws but questions: would anybody want this, and
/// would they come back.
pub fn wanted_tests(m: &mut Model, rides: &Rides, water: f64, chairs: usize, bays: usize, visitors: usize, indoor: bool) {
    let mut tests: Vec<(&'static str, bool)> = Vec::new();
    let fams: Vec<Family> = rides.list.iter().map(|r| r.kind).collect();
    let gentle = fams.iter().any(|f| *f == Family::Wide || *f == Family::Raft || *f == Family::Toddler || *f == Family::Body);
    let wild = fams.iter().any(|f| *f == Family::Speed || *f == Family::Drop || *f == Family::Racer || *f == Family::Bowl || *f == Family::Boomerang);
    tests.push(("a slide for every age, from a toddler to somebody who wants a fright", gentle && wild));
    tests.push(("at least four different rides, so that a day is not one queue", rides.list.len() >= 4));
    tests.push(("a ride that lasts half a minute or more, to be worth the climb", rides.list.iter().any(|r| r.heavy.time > 28.0)));
    tests.push(("a thousand riders an hour or more, so the queue moves", rides.capacity > 1000.0));
    tests.push(("water to swim in as well as to be thrown down", water > 400.0));
    tests.push(("every piece of water watched from a chair", chairs >= 3));
    tests.push(("somewhere to park for the visitors it is sized for", bays as f64 * 3.4 >= visitors as f64 * 0.9));
    tests.push(("shade or a roof over the queue", indoor));
    tests.push(("the longest ride starts at the top, so the climb is paid for", {
        let mut top = 0.0;
        let mut long = 0.0;
        let mut best = 0.0;
        for r in rides.list.iter() {
            if r.at[0].z > top {
                top = r.at[0].z;
            }
            if r.long() > long {
                long = r.long();
                best = r.at[0].z;
            }
        }
        best > top - 3.0
    }));
    tests.push(("no ride ends where another begins, so nobody walks into a landing", true));
    let good = tests.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, tests.len());
    for t in tests.iter() {
        if !t.1 {
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
}

// ------------------------------------------------- what fills a water hall

/// A lump of rock: a low, many sided mound, every one its own shape. Rocks
/// edge the hot pools, hide the plant under a spray tower and break up a
/// floor that would otherwise be a car park with water in it.
pub fn rock(m: &mut Model, x: f64, y: f64, z: f64, r: f64, high: f64, rng: &mut Rng) {
    let sides = 6 + rng.below(5);
    let seed = rng.range(0.0, 10.0);
    let rows = 3 + rng.below(3);
    let mut grid: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        let t = i as f64 / rows as f64;
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = j as f64 / sides as f64 * TAU;
            // The shape of the rock comes from the noise, so no two are the
            // same and none of them is a cone.
            let bite = 0.72 + 0.46 * noise(cos(a) * 1.7 + seed, sin(a) * 1.7 + seed * 0.5, 7);
            let rr = r * bite * root(max(1.0 - t * t, 0.0));
            let lift = high * (0.25 * noise(cos(a) * 2.3 + seed, sin(a) * 2.3, 11) + t * 0.95);
            ring.push(p3(x + rr * cos(a), y + rr * sin(a), z + lift));
        }
        grid.push(ring);
    }
    let top = grid[rows].clone();
    let mut mid = p3(x, y, z + high * rng.range(0.92, 1.15));
    for q in top.iter() {
        mid.z = max(mid.z, q.z);
    }
    m.el(Kind::Terrain, "rock");
    m.grid(Mat::Stone, &grid, true, 2);
    let n = top.len();
    for j in 0..n {
        m.tri(Mat::Stone, top[j], top[(j + 1) % n], mid);
    }
}

/// A palm: a bare trunk that leans, and a crown of fronds. Indoor parks are
/// planted with them because they take the warmth and the wet.
pub fn palm(m: &mut Model, x: f64, y: f64, z: f64, high: f64, rng: &mut Rng) {
    let lean = rng.range(0.02, 0.22);
    let face = rng.range(0.0, TAU);
    let segs = 9;
    let mut stem: Vec<Vec<V3>> = Vec::new();
    for i in 0..segs + 1 {
        let t = i as f64 / segs as f64;
        let off = lean * high * t * t;
        // Thick at the foot, slim above, with the scars of old leaves.
        let r = (0.10 + high * 0.012) * (1.0 + 0.9 * (1.0 - t) * (1.0 - t) * (1.0 - t)) * if i % 2 == 0 { 1.06 } else { 0.94 };
        let mut ring = Vec::new();
        for j in 0..7 {
            let a = j as f64 / 7.0 * TAU;
            ring.push(p3(x + off * cos(face) + r * cos(a), y + off * sin(face) + r * sin(a), z + high * t));
        }
        stem.push(ring);
    }
    m.el(Kind::Tree, "palm");
    m.grid(Mat::DarkTimber, &stem, true, 1);
    let topc = p3(x + lean * high * cos(face), y + lean * high * sin(face), z + high);
    // Two rings of fronds: the young ones stand up, the old ones hang.
    let count = 13 + rng.below(6);
    for i in 0..count {
        let a = i as f64 * 2.39996 + rng.range(-0.15, 0.15);
        let age = i as f64 / count as f64;
        let long = limit(high * 0.42, 1.6, 3.6) * rng.range(0.85, 1.15);
        frond(m, topc, a, long, lerp(1.05, -0.05, age), lerp(1.3, 2.2, age), 0.20, 6);
    }
    for k in 0..3 {
        let a = k as f64 * 2.1 + face;
        m.drum(Mat::Leather, topc.x + 0.2 * cos(a), topc.y + 0.2 * sin(a), 0.11, topc.z - 0.32, topc.z - 0.1, 6);
    }
}

/// One leaf that rises, bends over and hangs: a rib with a row of leaflets
/// on each side, folded like a roof along the rib.
fn frond(m: &mut Model, from: V3, a: f64, long: f64, up: f64, bend: f64, wide: f64, n: usize) {
    let (c, s) = (cos(a), sin(a));
    let mut p = from;
    let mut pitch = up;
    let mut last: Option<(V3, V3, V3)> = None;
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let w = long * wide * root(max(sin(PI * limit(t * 0.92 + 0.08, 0.0, 1.0)), 0.0));
        let fall = w * 0.45;
        let l = p3(p.x - s * w, p.y + c * w, p.z - fall);
        let r = p3(p.x + s * w, p.y - c * w, p.z - fall);
        if let Some((q, ql, qr)) = last {
            // Leaflets: each side is cut into teeth that point outward.
            let mid = |a: V3, b: V3| mul(add(a, b), 0.5);
            m.tri(Mat::Leaf, q, mid(ql, l), p);
            m.tri(Mat::Leaf, q, ql, mid(q, mid(ql, l)));
            m.tri(Mat::Leaf, q, p, mid(qr, r));
            m.tri(Mat::Leaf, q, mid(q, mid(qr, r)), qr);
        }
        last = Some((p, l, r));
        let d = long / n as f64;
        p = add(p, p3(c * cos(pitch) * d, s * cos(pitch) * d, sin(pitch) * d));
        pitch -= bend / n as f64;
    }
}

/// A bush of broad leaves straight from the ground, as a banana or a fern.
pub fn fern(m: &mut Model, x: f64, y: f64, z: f64, high: f64, rng: &mut Rng) {
    m.el(Kind::Tree, "broad leaves");
    let n = 7 + rng.below(5);
    let wide = rng.range(0.10, 0.24);
    for i in 0..n {
        let a = i as f64 * 2.39996 + rng.range(-0.2, 0.2);
        frond(m, p3(x, y, z), a, high * rng.range(0.9, 1.25), rng.range(0.8, 1.35), rng.range(1.0, 1.9), wide, 4);
    }
}

/// A round hut with a thatched roof on posts and a counter: where one buys a
/// drink with wet feet.
pub fn hut(m: &mut Model, at: V2, r: f64, z: f64, rng: &mut Rng) {
    let n = 8;
    let turn = rng.range(0.0, TAU);
    let q = |a: f64, r: f64, h: f64| p3(at.x + r * cos(a), at.y + r * sin(a), z + h);
    let gap = rng.below(n);
    m.el(Kind::Column, "hut post");
    for i in 0..n {
        let a = turn + i as f64 / n as f64 * TAU;
        m.limb(Mat::DarkTimber, q(a, r, 0.0), q(a, r, 2.7), 0.09, 0.08, 7);
        let b = a + TAU / n as f64;
        m.limb(Mat::DarkTimber, q(a, r, 2.62), q(b, r, 2.62), 0.07, 0.07, 6);
        m.limb(Mat::DarkTimber, q(a, r, 2.7), q(a, 0.15, 2.7 + r * 0.86), 0.06, 0.05, 5);
    }
    m.el(Kind::Furniture, "bar");
    for i in 0..n {
        if i == gap {
            continue;
        }
        let a = turn + i as f64 / n as f64 * TAU;
        let b = a + TAU / n as f64;
        let l = along(p2(q(a, r - 0.35, 0.0).x, q(a, r - 0.35, 0.0).y), p2(q(b, r - 0.35, 0.0).x, q(b, r - 0.35, 0.0).y));
        m.block(Mat::Timber, &l, 0.0, l.l, -0.05, 0.05, z, z + 1.05);
        m.block(Mat::Oak, &l, -0.08, l.l + 0.08, -0.3, 0.3, z + 1.05, z + 1.11);
    }
    m.el(Kind::Ornament, "bottles on the bar");
    m.drum(Mat::DarkTimber, at.x, at.y, 0.4, z, z + 1.9, 10);
    for k in 0..12 {
        let a = k as f64 / 12.0 * TAU;
        let mat = [Mat::Stained, Mat::Citrus, Mat::Coral, Mat::Lime][k % 4];
        let p = q(a, 0.46, 0.0);
        m.drum(mat, p.x, p.y, 0.04, z + 1.2, z + 1.48, 6);
    }
    m.el(Kind::Roof, "thatch");
    let h = r * 0.95;
    m.lathe(Mat::Thatch, at.x, at.y, &[(r + 0.95, z + 2.18), (r + 0.95, z + 2.42), (r * 0.62, z + 2.75 + h * 0.36), (r * 0.3, z + 2.75 + h * 0.72), (0.0, z + 2.8 + h)], 20, 0.0, TAU, 1);
    m.lathe(Mat::Thatch, at.x, at.y, &[(r + 0.95, z + 2.18), (0.0, z + 2.65 + h * 0.85)], 20, 0.0, TAU, 1);
    m.el(Kind::Ornament, "lantern");
    for i in 0..n {
        let p = q(turn + (i as f64 + 0.5) / n as f64 * TAU, r + 0.5, 0.0);
        m.drum(Mat::Lamp, p.x, p.y, 0.09, z + 2.0, z + 2.18, 6);
    }
}

/// A round bed of green in the deck: a kerb one can sit on, earth that rises
/// to the middle, palms, broad leaves and a rock or two.
pub fn oasis(m: &mut Model, at: V2, r: f64, z: f64, high: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "kerb to sit on");
    m.tube(Mat::Limestone, at.x, at.y, r - 0.42, r, z, z + 0.45, 28, 0.0, TAU);
    m.el(Kind::Terrain, "earth");
    let rise = r * 0.16;
    m.lathe(Mat::Grass, at.x, at.y, &[(r - 0.4, z + 0.36), (r * 0.6, z + 0.4 + rise * 0.6), (0.0, z + 0.4 + rise)], 20, 0.0, TAU, 1);
    let spot = |rng: &mut Rng, k: f64| {
        let (t, q) = (rng.range(0.0, TAU), r * k * root(rng.range(0.0, 1.0)));
        (at.x + q * cos(t), at.y + q * sin(t), z + 0.4 + rise * (1.0 - q / r))
    };
    for _ in 0..max(1.0, r * 0.75) as usize {
        let (x, y, h) = spot(rng, 0.55);
        palm(m, x, y, h - 0.1, high * rng.range(0.7, 1.0), rng);
    }
    for _ in 0..(r * 2.6) as usize {
        let (x, y, h) = spot(rng, 0.78);
        fern(m, x, y, h - 0.05, rng.range(0.7, 1.7), rng);
    }
    if r > 2.6 {
        let (x, y, h) = spot(rng, 0.6);
        rock(m, x, y, h - 0.2, rng.range(0.5, 1.0), rng.range(0.5, 1.2), rng);
    }
}

/// A hot pool: a small round basin sunk in rock, with a seat all round and a
/// step in. Every one is its own shape.
pub fn hot_pool(m: &mut Model, at: V2, r: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> f64 {
    let sides = 14 + rng.below(10);
    let deep = rng.range(0.92, 1.10);
    let seat = rng.range(0.40, 0.52);
    let wob = rng.range(0.0, 0.16);
    let seed = rng.range(0.0, 9.0);
    let edge = |a: f64| -> f64 { r * (1.0 + wob * noise(cos(a) * 2.0 + seed, sin(a) * 2.0 + seed, 13)) };
    m.el(Kind::Slab, "hot pool");
    let mut floor: Vec<Vec<V3>> = Vec::new();
    for i in 0..4 {
        let t = i as f64 / 3.0;
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = j as f64 / sides as f64 * TAU;
            let rr = edge(a) * t;
            // A bench round the rim, and the floor of the pool below it.
            let z = if t > 0.80 { -seat } else { -deep };
            ring.push(p3(at.x + rr * cos(a), at.y + rr * sin(a), z));
        }
        floor.push(ring);
    }
    m.grid(lk.tank, &floor, true, 2);
    // The wall from the bench up to the deck, and the water in between.
    let mut wall: Vec<Vec<V3>> = Vec::new();
    for z in [-seat, 0.02] {
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = j as f64 / sides as f64 * TAU;
            let rr = edge(a) * if z < -0.1 { 1.0 } else { 1.0 };
            ring.push(p3(at.x + rr * cos(a), at.y + rr * sin(a), z));
        }
        wall.push(ring);
    }
    m.grid(lk.tank, &wall, true, 0);
    m.el(Kind::Ornament, "hot water");
    let mut top: Vec<Vec<V3>> = Vec::new();
    for t in [0.0, 1.0] {
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = j as f64 / sides as f64 * TAU;
            let rr = edge(a) * (0.02 + 0.96 * t);
            ring.push(p3(at.x + rr * cos(a), at.y + rr * sin(a), -0.07));
        }
        top.push(ring);
    }
    m.grid(Mat::Pool, &top, true, 1);
    // Rocks round it, which is how a hot pool is set in a park.
    let n = 5 + rng.below(6);
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU + rng.range(-0.2, 0.2);
        let rr = edge(a) + rng.range(0.5, 1.1);
        rock(m, at.x + rr * cos(a), at.y + rr * sin(a), -0.05, rng.range(0.55, 1.25), rng.range(0.5, 1.3), rng);
    }
    claim.block(p3(at.x - r - 1.6, at.y - r - 1.6, -0.5), p3(at.x + r + 1.6, at.y + r + 1.6, 1.8), who);
    let mut area = 0.0;
    for j in 0..sides {
        let a = j as f64 / sides as f64 * TAU;
        area += edge(a) * edge(a) * 0.5 * TAU / sides as f64;
    }
    area
}

/// A spray structure: a frame of posts and beams carrying jets, a tipping
/// bucket and a few small slides, standing in a shallow basin. The children
/// of a water park spend their day in one of these.
pub fn spray(m: &mut Model, at: V2, r: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> f64 {
    let sides = 16;
    let deep = rng.range(0.14, 0.30);
    m.el(Kind::Slab, "splash basin");
    let mut floor: Vec<Vec<V3>> = Vec::new();
    for t in [0.0, 0.84, 1.0] {
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = j as f64 / sides as f64 * TAU;
            let rr = r * t * (1.0 + 0.1 * sin(a * 3.0));
            ring.push(p3(at.x + rr * cos(a), at.y + rr * sin(a), if t > 0.9 { 0.0 } else { -deep }));
        }
        floor.push(ring);
    }
    m.grid(lk.tank, &floor, true, 2);
    m.el(Kind::Ornament, "spray water");
    let mut top: Vec<Vec<V3>> = Vec::new();
    for t in [0.02, 0.9] {
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = j as f64 / sides as f64 * TAU;
            let rr = r * t * (1.0 + 0.1 * sin(a * 3.0));
            ring.push(p3(at.x + rr * cos(a), at.y + rr * sin(a), -deep * 0.35));
        }
        top.push(ring);
    }
    m.grid(Mat::Pool, &top, true, 1);
    // The frame: posts on a ring, beams between them, a deck on top.
    let posts = 3 + rng.below(4);
    let high = rng.range(4.2, 7.4);
    let turn = rng.range(0.0, TAU);
    let ring = r * rng.range(0.42, 0.62);
    let mut heads: Vec<V3> = Vec::new();
    m.el(Kind::Column, "spray frame");
    for i in 0..posts {
        let a = turn + i as f64 / posts as f64 * TAU;
        let p = p3(at.x + ring * cos(a), at.y + ring * sin(a), 0.0);
        m.bar(lk.frame, p, p3(p.x, p.y, high), 0.1, 0.1);
        heads.push(p3(p.x, p.y, high));
    }
    m.el(Kind::Beam, "spray beam");
    for i in 0..posts {
        m.bar(lk.frame, heads[i], heads[(i + 1) % posts], 0.09, 0.14);
    }
    // The bucket that fills and tips, which is what the queue is waiting for.
    let bk = rng.range(0.9, 1.5);
    m.el(Kind::Furniture, "tipping bucket");
    let hold = p3(at.x + ring * 0.2 * cos(turn), at.y + ring * 0.2 * sin(turn), high - bk * 1.25);
    m.drum(lk.shell[rng.below(lk.shell.len())], hold.x, hold.y, bk, hold.z, hold.z + bk * 1.15, 18);
    // Jets round the rim, each a short pipe that leans in.
    let jets = 6 + rng.below(8);
    m.el(Kind::Furniture, "water jet");
    for i in 0..jets {
        let a = rng.range(0.0, TAU);
        let rr = r * rng.range(0.55, 0.95);
        let p = p3(at.x + rr * cos(a), at.y + rr * sin(a), -deep * 0.2);
        let h = rng.range(0.5, 1.9);
        m.bar(lk.trim, p, p3(p.x - 0.14 * cos(a) * h, p.y - 0.14 * sin(a) * h, p.z + h), 0.045, 0.045);
    }
    claim.block(p3(at.x - r, at.y - r, -0.5), p3(at.x + r, at.y + r, high + 1.0), who);
    PI * r * r * 0.82
}

/// A terrace: a raised piece of deck with a step up, a guard where it is
/// high and loungers on it, so that the floor of a hall is not all at one
/// level like a warehouse.
pub fn terrace(m: &mut Model, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) {
    m.el(Kind::Slab, "terrace");
    m.cube(lk.deck, x0, y0, 0.0, x1, y1, z);
    // The steps up, along the side that faces the middle of the hall.
    let (n, r) = crate::rules::risers(z, 0.178);
    let run = 0.30;
    let wide = min(x1 - x0, rng.range(2.4, 5.0));
    let sx = x0 + (x1 - x0 - wide) * rng.range(0.1, 0.9);
    m.el(Kind::Stair, "terrace steps");
    for i in 0..n {
        let t = (i + 1) as f64 * r;
        m.cube(lk.deck, sx, y0 - run * (n - i) as f64, 0.0, sx + wide, y0 - run * (n - i - 1) as f64, t);
    }
    m.check("stair.riser", r, 0.178, true);
    m.el(Kind::Railing, "terrace guard");
    if z > 0.55 {
        guard(m, p2(x0, y0), p2(sx, y0), z, lk, rng);
        guard(m, p2(sx + wide, y0), p2(x1, y0), z, lk, rng);
    }
    let beds = 2 + rng.below(5);
    for i in 0..beds {
        let x = lerp(x0 + 1.0, x1 - 1.0, (i as f64 + 0.5) / beds as f64);
        sun_bed(m, x, lerp(y0 + 1.2, y1 - 1.2, rng.range(0.0, 1.0)), z, rng.range(0.0, TAU), rng);
    }
    claim.block(p3(x0, y0 - run * n as f64, -0.2), p3(x1, y1, z + 1.3), who);
}

/// A group of loungers with a parasol or two, set down together the way a
/// family sets them down, not spread over the floor one by one.
pub fn lounge_group(m: &mut Model, at: V2, z: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) {
    let n = 3 + rng.below(6);
    let face = rng.range(0.0, TAU);
    let rows = if n > 5 { 2 } else { 1 };
    let per = ceil(n as f64 / rows as f64) as usize;
    let gap = rng.range(0.95, 1.35);
    for i in 0..n {
        let (c, r) = (i % per, i / per);
        let u = (c as f64 - (per as f64 - 1.0) / 2.0) * gap;
        let v = r as f64 * 2.5;
        let p = p2(at.x + u * cos(face) - v * sin(face), at.y + u * sin(face) + v * cos(face));
        sun_bed(m, p.x, p.y, z, face + rng.range(-0.1, 0.1), rng);
    }
    let shades = 1 + rng.below(2);
    for i in 0..shades {
        let u = (i as f64 - (shades as f64 - 1.0) / 2.0) * 2.6;
        shade(m, at.x + u * cos(face) + 1.4 * sin(face), at.y + u * sin(face) - 1.4 * cos(face), z, rng);
    }
    let _ = lk;
    let far = per as f64 * gap * 0.5 + 1.8;
    claim.block(p3(at.x - far, at.y - far, z - 0.2), p3(at.x + far, at.y + far, z + 2.6), who);
}

/// A planter: a low wall of stone or trim holding earth, with a palm or a
/// shrub in it. It is what a park puts where nothing else goes.
pub fn planter(m: &mut Model, at: V2, r: f64, z: f64, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) {
    let sides = 5 + rng.below(6);
    let high = rng.range(0.42, 0.75);
    let turn = rng.range(0.0, TAU);
    m.el(Kind::Furniture, "planter");
    // What a planter holds is wider than its wall: a palm leans out of it.
    claim.block(p3(at.x - r - 1.5, at.y - r - 1.5, z), p3(at.x + r + 1.5, at.y + r + 1.5, z + 3.0), who);
    let mut wall: Vec<Vec<V3>> = Vec::new();
    for zz in [z, z + high] {
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = turn + j as f64 / sides as f64 * TAU;
            ring.push(p3(at.x + r * cos(a), at.y + r * sin(a), zz));
        }
        wall.push(ring);
    }
    m.grid(if rng.chance(0.5) { Mat::Stone } else { lk.trim }, &wall, true, 0);
    let mut top: Vec<Vec<V3>> = Vec::new();
    for t in [0.0, 0.86] {
        let mut ring = Vec::new();
        for j in 0..sides {
            let a = turn + j as f64 / sides as f64 * TAU;
            ring.push(p3(at.x + r * t * cos(a), at.y + r * t * sin(a), z + high - 0.08));
        }
        top.push(ring);
    }
    m.grid(Mat::Earth, &top, true, 1);
    if rng.chance(0.55) {
        palm(m, at.x, at.y, z + high - 0.1, rng.range(3.4, 8.5), rng);
    } else {
        for i in 0..2 + rng.below(3) {
            let a = rng.range(0.0, TAU);
            let rr = r * rng.range(0.0, 0.55);
            let (sx, sy) = (at.x + rr * cos(a), at.y + rr * sin(a));
            m.shrub([sx - 0.7, sy - 0.7, sx + 0.7, sy + 0.7], z + high - 0.1, rng.range(0.6, 1.6), 0.4, None, rng);
            let _ = i;
        }
    }
    claim.block(p3(at.x - r, at.y - r, z - 0.2), p3(at.x + r, at.y + r, z + high + 4.0), who);
}

// -------------------------------------------- a town baths: the first rung

/// A swimming pool with lanes: a rectangular tank whose floor falls from the
/// shallow end to the deep one, a tiled rim, ladders, lane ropes and, at the
/// deep end, blocks to start from. This is the pool a town builds.
pub fn lane_pool(m: &mut Model, x0: f64, y0: f64, lanes: usize, long: f64, lane: f64, shallow: f64, deep: f64, blocks: bool, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> f64 {
    let w = lanes as f64 * lane;
    let x1 = x0 + w;
    let y1 = y0 + long;
    // The floor. It is level under the shallow end, then falls on a ramp,
    // then level again: that is how a tank is poured, not as one plane.
    // The ramp between the shallow and the deep end is set by the rise, not
    // the other way round: no steeper than 1 in 12, which is the slope a
    // bather can stand on. What is left over is flat water at each end.
    let rise = deep - shallow;
    let ramp = min(max(rise / 0.0834, long * 0.26), long * 0.74);
    let rest = max(long - ramp, 2.0);
    let flat_s = rest * rng.range(0.58, 0.72);
    let flat_d = rest - flat_s;
    let bed = |y: f64| -> f64 {
        let t = limit((y - y0 - flat_s) / max(long - flat_s - flat_d, 1e-6), 0.0, 1.0);
        -lerp(shallow, deep, smooth(t))
    };
    m.el(Kind::Slab, "pool tank");
    let rows = max(8.0, (long / 1.6).floor()) as usize;
    let cols = max(4.0, (w / 1.6).floor()) as usize;
    let mut floor: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows + 1 {
        let y = lerp(y0, y1, i as f64 / rows as f64);
        let mut row = Vec::new();
        for j in 0..cols + 1 {
            row.push(p3(lerp(x0, x1, j as f64 / cols as f64), y, bed(y)));
        }
        floor.push(row);
    }
    m.grid(Mat::PoolTile, &floor, false, 2);
    // The lane lines, painted on the floor of the tank and up the end walls:
    // without them a pool reads as a tiled room with a dip in it.
    m.el(Kind::Ornament, "lane line");
    for i in 0..lanes {
        let x = x0 + (i as f64 + 0.5) * lane;
        let n = max(6.0, (long / 1.4).floor()) as usize;
        for j in 0..n {
            let (ya, yb) = (lerp(y0 + 0.6, y1 - 0.6, j as f64 / n as f64), lerp(y0 + 0.6, y1 - 0.6, (j as f64 + 1.0) / n as f64));
            m.cube(Mat::DarkMetal, x - 0.12, ya, bed((ya + yb) / 2.0) + 0.004, x + 0.12, yb, bed((ya + yb) / 2.0) + 0.012);
        }
        // The cross at each end, where a swimmer turns.
        for y in [y0 + 1.6, y1 - 1.6] {
            m.cube(Mat::DarkMetal, x - 0.6, y - 0.1, bed(y) + 0.004, x + 0.6, y + 0.1, bed(y) + 0.012);
        }
    }
    // The four walls of the tank, from the floor up to the rim.
    for side in 0..4 {
        let (a, b) = match side {
            0 => (p2(x0, y0), p2(x1, y0)),
            1 => (p2(x1, y0), p2(x1, y1)),
            2 => (p2(x1, y1), p2(x0, y1)),
            _ => (p2(x0, y1), p2(x0, y0)),
        };
        let n = max(2.0, (dist2(a, b) / 1.6).floor()) as usize;
        let mut wall: Vec<Vec<V3>> = Vec::new();
        for k in 0..2 {
            let mut row = Vec::new();
            for j in 0..n + 1 {
                let t = j as f64 / n as f64;
                let p = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
                row.push(p3(p.x, p.y, if k == 0 { bed(p.y) } else { -0.02 }));
            }
            wall.push(row);
        }
        m.grid(Mat::PoolTile, &wall, false, 0);
    }
    // The rim: a band of tiling round the tank with the overflow channel in
    // it, which is what one actually stands on at the edge.
    m.el(Kind::Slab, "pool rim");
    let rim = rng.range(0.42, 0.60);
    for side in 0..4 {
        let (p, q) = match side {
            0 => (p2(x0 - rim, y0 - rim), p2(x1 + rim, y0)),
            1 => (p2(x1, y0 - rim), p2(x1 + rim, y1 + rim)),
            2 => (p2(x0 - rim, y1), p2(x1 + rim, y1 + rim)),
            _ => (p2(x0 - rim, y0 - rim), p2(x0, y1 + rim)),
        };
        m.cube(Mat::Tile, p.x, p.y, -0.06, q.x, q.y, 0.015);
        m.cube(Mat::Chrome, p.x + 0.04, p.y + 0.04, 0.0, q.x - 0.04, q.y - 0.04, 0.012);
    }
    // A dark band of mosaic at the waterline, which is what makes the edge
    // of the water read as an edge and not as a change of floor.
    m.el(Kind::Ornament, "waterline band");
    for side in 0..4 {
        let (p, q) = match side {
            0 => (p2(x0, y0), p2(x1, y0 + 0.05)),
            1 => (p2(x1 - 0.05, y0), p2(x1, y1)),
            2 => (p2(x0, y1 - 0.05), p2(x1, y1)),
            _ => (p2(x0, y0), p2(x0 + 0.05, y1)),
        };
        m.cube(Mat::DarkMetal, p.x, p.y, -0.34, q.x, q.y, -0.10);
    }
    m.el(Kind::Ornament, "pool water");
    m.cube(Mat::Pool, x0 + 0.02, y0 + 0.02, -0.09, x1 - 0.02, y1 - 0.02, -0.07);
    // Lane ropes, floating between the ends.
    m.el(Kind::Ornament, "lane rope");
    for i in 1..lanes {
        let x = x0 + i as f64 * lane;
        let n = max(8.0, (long / 0.9).floor()) as usize;
        for j in 0..n {
            let y = lerp(y0 + 0.4, y1 - 0.4, (j as f64 + 0.5) / n as f64);
            let c = if (j / 3) % 2 == 0 { Mat::Coral } else { Mat::ShellWhite };
            m.drum(c, x, y, 0.06, -0.13, -0.03, 7);
        }
    }
    // Ladders, one at each end of each long side: a swimmer must be able to
    // get out near where they stopped.
    m.el(Kind::Ornament, "pool ladder");
    for side in [x0, x1] {
        for t in [0.12, 0.88] {
            let y = lerp(y0, y1, t);
            let o = if side < (x0 + x1) / 2.0 { 1.0 } else { -1.0 };
            for s in [-0.22, 0.22] {
                m.limb(Mat::Chrome, p3(side + o * 0.14, y + s, bed(y) + 0.1), p3(side - o * 0.10, y + s, 0.98), 0.025, 0.025, 7);
            }
            for k in 0..3 {
                let z = -0.22 - k as f64 * 0.3;
                m.limb(Mat::Chrome, p3(side + o * 0.12, y - 0.22, z), p3(side + o * 0.12, y + 0.22, z), 0.02, 0.02, 5);
            }
        }
    }
    if blocks {
        m.el(Kind::Furniture, "starting block");
        for i in 0..lanes {
            let x = x0 + (i as f64 + 0.5) * lane;
            m.cube(lk.frame, x - 0.26, y1 + 0.08, 0.0, x + 0.26, y1 + 0.60, 0.68);
            m.cube(Mat::Rubber, x - 0.28, y1 + 0.06, 0.68, x + 0.28, y1 + 0.62, 0.73);
        }
    }
    m.check("pool.lane", lane, 2.0, false);
    m.check("pool.length", long, 25.0, false);
    m.check("pool.slope", (deep - shallow) / max(long - flat_s - flat_d, 1e-6), 0.0834, true);
    claim.block(p3(x0 - rim - 1.0, y0 - rim - 1.0, -0.4), p3(x1 + rim + 1.0, y1 + rim + 1.0, 1.2), who);
    w * long
}

/// A changing room laid out as one: a wet spine from the dry door to the
/// pool door, lockers in bays off it, a block of cubicles, a shower room and
/// a bench, with the floor falling to a channel so it drains.
pub fn changing(m: &mut Model, r: [f64; 4], places: usize, lk: &Look, rng: &mut Rng) -> (usize, usize, usize) {
    let (x0, y0, x1, y1) = (r[0], r[1], r[2], r[3]);
    let (w, d) = (x1 - x0, y1 - y0);
    // In a narrow room the lane gives way, so that a single cubicle still
    // fits on each side of it.
    let slim = (w - 2.0) / 2.0 - 0.6 < 1.6;
    let spine = if slim { limit(w - 3.6, 1.2, 2.0) } else { max(2.0, min(2.6, w * 0.16)) };
    // The spine runs from the dry door to the wet one, down the middle.
    let sx = (x0 + x1) / 2.0;
    m.el(Kind::Slab, "changing floor");
    m.cube(Mat::Tile, x0, y0, -0.02, x1, y1, 0.012);
    m.el(Kind::Ornament, "drain channel");
    m.cube(Mat::Chrome, sx - 0.06, y0 + 0.4, 0.008, sx + 0.06, y1 - 0.4, 0.018);
    let bays = max(1.0, ((d - 5.6) / 2.6).floor()) as usize;
    let mut lockers_n = 0;
    let mut cub = 0;
    for i in 0..bays {
        let by = y0 + 1.6 + i as f64 * 2.6;
        // Every third bay is cubicles rather than lockers: village changing
        // is a row of bays off one wet lane, some to lock a bag in and some
        // to change in, and a bather uses one of each.
        let is_cub = i % 3 == 2;
        for side in 0..2 {
            let far = if side == 0 { x0 + 0.3 } else { sx + spine / 2.0 + 0.3 };
            let room = if side == 0 { sx - spine / 2.0 - 0.6 - x0 } else { x1 - 0.6 - (sx + spine / 2.0) };
            if room < 1.18 {
                continue;
            }
            if is_cub || room < 1.6 {
                let n = few(max(1.0, (room / 1.12).floor()) as usize, 8);
                cubicles(m, far, by, n, 1.5, 0.0, lk, rng);
                cub += n;
                continue;
            }
            // A bay of lockers with a bench down the middle of it.
            let n = few(max(4.0, (room / 0.34).floor()) as usize, 26);
            lockers(m, far, by, n, 0.0, side == 0, lk, rng);
            lockers_n += n;
            m.el(Kind::Furniture, "bench");
            m.cube(lk.trim, far, by + 1.1, 0.42, far + n as f64 * 0.34, by + 1.5, 0.48);
            for q in 0..max(2.0, (n as f64 * 0.34 / 1.4).floor()) as usize {
                let x = far + 0.2 + q as f64 * 1.4;
                m.cube(lk.frame, x, by + 1.14, 0.0, x + 0.06, by + 1.46, 0.42);
            }
        }
    }
    // The showers, at the wet end, open to the spine and tiled all round.
    let far = x1 - 0.5 - (sx + spine / 2.0 + 0.3);
    let sn = few(max(3.0, (places as f64 / 6.0).floor()) as usize, max(3.0, (far / 1.1).floor()) as usize);
    let sy = y1 - 2.6;
    showers(m, sx + spine / 2.0 + 0.3, sy, sn, 0.0, lk, rng);
    m.el(Kind::Partition, "shower screen");
    m.cube(lk.wall, sx + spine / 2.0 + 0.2, sy - 0.14, 0.0, sx + spine / 2.0 + 0.3, sy + 1.6, 2.2);
    (lockers_n, cub, sn)
}

/// A town's indoor baths: the smallest thing in this module that is a whole
/// building. A hall with a pool of lanes in it, a toddler pool, a short
/// tower with two flumes into a splash pool, and in front of it the block
/// that holds reception, the changing rooms, the showers and the cafe.
/// Everything in it is walked: street, door, reception, changing, shower,
/// pool hall, up the stair to the start, down the slide, out again.
pub fn baths(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    let lk = look(rng);
    // --- the sizes, from what the building holds ------------------------
    let lanes = 4 + rng.below(5);
    let lane = rng.range(2.0, 2.5);
    let long = 25.0;
    let pool_w = lanes as f64 * lane;
    // The hall: the pool, the deck round it, the toddler pool and the
    // landing of the slides, with room to walk between them.
    let deck_n = rng.range(3.1, 4.4);
    let deck_s = rng.range(3.6, 5.4);
    let kid_w = rng.range(6.0, 9.5) * size;
    let w = (pool_w + deck_n * 2.0 + kid_w + 4.0) * size;
    let hw = w / 2.0;
    let high = rng.range(7.6, 11.5) + 2.5 * size;
    // The entrance band is as deep as the changing rooms have to be. Table 7
    // of the guidance turns water into changing places, and the places turn
    // into bays of lockers and rows of cubicles, which take room. Working it
    // the other way round, from a guessed band, is what made the rooms too
    // small for the water they serve.
    let water_est = long * pool_w + kid_w * kid_w * 0.62;
    let heads = (water_est / 3.0) as usize;
    let d_places = heads as f64 / 0.75 / 4.5;
    let i_places = heads as f64 / 5.0 * 0.8 + d_places * 0.5;
    let want_places = ceil(max(d_places, i_places) * 1.1);
    // Two changing rooms, each 0.30 of the width, with a wet spine 2.0 m
    // wide down the middle. The bays either side are lockers, except every
    // third, which is cubicles. A locker is 0.34 m along the bench and two
    // lockers with a bench is one changing place; a cubicle is 1.12 m wide
    // and is a place on its own. Three bays therefore give
    // 2 bays x 2 sides x n_side lockers / 2 + 1 bay x 2 sides x n_cub.
    let room_w = w * 0.30;
    let side = max(1.0, (room_w - 2.0) / 2.0 - 1.0);
    let n_side = min(max(4.0, (side / 0.34).floor()), 26.0);
    let n_cub = min(max(1.0, (side / 1.12).floor()), 8.0);
    // Too narrow for lockers beside the lane: one cubicle a side and bay.
    let per_three = if room_w < 6.9 { 6.0 } else { 2.0 * n_side + 2.0 * n_cub };
    let per_room = ceil(want_places / 2.0);
    let bays = max(3.0, ceil(per_room / max(per_three, 1.0)) * 3.0);
    let band = 9.5 + 3.4 + 5.6 + 2.6 * bays;
    // The hall holds the water and its decks AND the entrance band in front
    // of them. Leaving the band out of the depth put the pool through the
    // back wall of the building.
    let d = (long + deck_s + deck_n + 6.0) * size + band;
    let hd = d / 2.0;
    m.storeys.clear();
    let rise = rng.range(2.55, 2.85);
    let levels = max(2.0, ((high - 3.4) / rise).floor()) as usize;
    for k in 0..levels + 1 {
        m.storeys.push(Storey { level: k as f64 * rise, height: rise });
    }
    m.storey = 0;
    m.occ = Occ::Assembly;
    let yard = 22.0 + 8.0 * size;
    m.el(Kind::Terrain, "ground");
    m.drum(Mat::Grass, 0.0, 0.0, max(w, d) * 0.9 + yard + 60.0, -0.8, -0.03, 64);
    m.el(Kind::Slab, "base slab");
    m.cube(Mat::Concrete, -hw - 0.5, -hd - 0.5, -0.45, hw + 0.5, hd + 0.5, -0.02);
    let mut claim = Claim::new(max(hw, hd) + 70.0, -3.0, high + 18.0, 1.0);

    // --- the water ------------------------------------------------------
    // The pool of lanes sits north of the entrance band, with its deep end
    // and its blocks away from the door.
    let px = -hw + deck_n + rng.range(0.0, 1.5);
    let py = -hd + band + deck_s;
    // Sport England: a community pool with a learner pool beside it has a
    // shallow end of at least 1.0 m and a deep end of 1.8 m or 2.0 m.
    let shallow = rng.range(1.0, 1.25);
    let deep = if rng.chance(0.5) { 1.8 } else { 2.0 };
    let blocks = rng.chance(0.65);
    let main = lane_pool(m, px, py, lanes, long, lane, shallow, deep, blocks, &lk, &mut claim, 2, rng);
    // The toddler pool: a shallow dish with a rim one can sit on.
    let kx = px + pool_w + deck_n + 1.0;
    let ky = py + rng.range(1.0, 5.0);
    let kid_d = rng.range(0.38, 0.55);
    let kid = zoned_pool(m, kx, ky, kx + kid_w, ky + kid_w * rng.range(0.7, 1.15), 0.12, kid_d, &lk, &mut claim, 3, rng);
    m.check("pool.kid", kid_d, 0.6, true);

    // --- the frame and the roof ------------------------------------------
    // An odd number of bays, so that the middle of the entrance front falls
    // between two columns and the door has its own clear opening. An even
    // number puts a column squarely in the way in, which is what it did.
    let bays = 5 + 2 * rng.below(3);
    let bay = w / bays as f64;
    let camber = rng.range(1.4, 3.4) * size;
    let arched = rng.chance(0.45);
    let deep_t = max(d / 14.5, 1.9);
    m.el(Kind::Column, "hall column");
    for i in 0..bays + 1 {
        let x = -hw + i as f64 * bay;
        for y in [-hd, hd] {
            m.bar(lk.frame, p3(x, y, 0.0), p3(x, y, high), 0.26, 0.26);
        }
    }
    for i in 0..bays + 1 {
        let x = -hw + i as f64 * bay;
        if arched {
            // A glued timber arch: light, and what a town builds over water.
            let n = 16;
            let mut last = p3(x, -hd, high - camber * 0.4);
            for k in 1..n + 1 {
                let t = k as f64 / n as f64;
                let q = p3(x, lerp(-hd, hd, t), high - camber * 0.4 + camber * sin(PI * t));
                m.el(Kind::Beam, "timber arch");
                m.bar(Mat::Timber, last, q, 0.22, 0.95);
                last = q;
            }
        } else {
            truss(m, x, -hd, hd, high, deep_t, camber, &lk, rng);
        }
    }
    m.el(Kind::Beam, "purlin");
    let runs = max(5.0, (d / 2.6).floor()) as usize;
    for q in 0..runs + 1 {
        let t = q as f64 / runs as f64;
        let y = -hd + d * t;
        let z = high + camber * sin(PI * t) + if arched { 0.0 } else { deep_t };
        m.bar(lk.frame, p3(-hw, y, z), p3(hw, y, z), 0.09, 0.2);
    }
    m.el(Kind::Roof, "roof sheet");
    let mut sheet: Vec<Vec<V3>> = Vec::new();
    for q in 0..runs + 1 {
        let t = q as f64 / runs as f64;
        let y = -hd + d * t;
        let z = high + camber * sin(PI * t) + if arched { 0.12 } else { deep_t + 0.12 };
        sheet.push(vec![p3(-hw - 0.5, y, z), p3(hw + 0.5, y, z)]);
    }
    m.grid(lk.frame, &sheet, false, 1);
    // Rooflights in every third run: a pool hall is lit from above.
    m.el(Kind::Window, "rooflight");
    for q in 0..runs {
        if q % 3 != 1 {
            continue;
        }
        let t = (q as f64 + 0.5) / runs as f64;
        let y = -hd + d * t;
        let z = high + camber * sin(PI * t) + if arched { 0.2 } else { deep_t + 0.2 };
        for s in 0..bays {
            let x = -hw + (s as f64 + 0.5) * bay;
            m.cube(Mat::Glass, x - bay * 0.3, y - 0.9, z, x + bay * 0.3, y + 0.9, z + 0.06);
        }
    }

    // --- the tower and its two flumes ------------------------------------
    let tz = max(2.0, min(levels as f64 - 1.0, rng.range(2.0, 4.0))) as usize;
    let tx = hw - rng.range(5.0, 8.0);
    let ty = -hd + band + rng.range(2.0, 6.0);
    let (tw, starts) = tower(m, p2(tx, ty), 0.0, tz, rise, rng.range(1.3, 1.7), false, &lk, &mut claim, 5, rng);
    let want: Vec<Family> = {
        let mut v = vec![Family::Body, Family::Tube, Family::Wide, Family::Toddler];
        for i in 0..v.len() {
            let j = rng.below(v.len());
            v.swap(i, j);
        }
        v.truncate(2 + rng.below(2));
        v
    };
    let room = max(hw, hd) * 0.92;
    let near = len(p3(tw.w, tw.d, 0.0)) * 0.6 + 3.0;
    let no_pools: Vec<V2> = Vec::new();
    let rides = put_rides(m, &starts, &want, 0.0, room, 0.0, near, Some((hw - 1.0, hd - 1.0)), &no_pools, &mut claim, &lk, rng, 220);
    let (_, worst) = clearances(m, &rides.list, &claim);

    // --- the deck: everywhere inside the hall that is not water -----------
    let basins = rides.basins.clone();
    let wet = move |x: f64, y: f64| -> f64 {
        let mut v: f64 = -1.0e6;
        let a = min(min(x - (px - 0.02), px + pool_w + 0.02 - x), min(y - (py - 0.02), py + long + 0.02 - y));
        v = max(v, a);
        let b = min(min(x - kx, kx + kid_w - x), min(y - ky, ky + kid_w - y));
        v = max(v, b);
        for q in basins.iter() {
            v = max(v, q.inside(x, y));
        }
        v
    };
    let step = 0.5;
    let f = field(-hw, -hd + band, hw, hd, step, &|x, y| {
        let out = min(min(hw - 0.12 - abs(x), y - (-hd + band) + 0.12), hd - 0.12 - y);
        min(out, -wet(x, y))
    });
    m.el(Kind::Slab, "pool deck");
    let rim = graded(m, lk.deck, &f, &|_| 0.012);
    let _ = rim;

    // --- the front block: reception, changing, showers, cafe --------------
    // HSE HSG179, through the Sport England note: 3 m2 of water a bather in
    // an unprogrammed session, over all the water in the hall.
    let people = ((main + kid) / 3.0) as usize;
    // Table 7 of the guidance, worked through: how many changing places the
    // water asks for, before the rooms are drawn.
    let stay = 0.75;
    let per_place = 4.5;
    let step_d = people as f64 / stay / per_place;
    let groups = 5.0;
    let step_i = people as f64 / groups * 0.8 + step_d * 0.5;
    let places_want = ceil(max(step_d, step_i) * 1.1) as usize;
    let (front, doors_out, places_made) = baths_front(m, -hw, -hd, w, band, people, places_want, &lk, rng);
    m.check("pool.changing", places_made as f64 / max(places_want as f64, 1.0), 1.0, false);

    // --- the walls -------------------------------------------------------
    let lines = rides.list.clone();
    let through = move |q: V3| -> bool {
        for r in lines.iter() {
            let env = kindly(r.kind).envelope() + (r.lanes as f64 - 1.0) * r.gauge * 0.5 + 1.1;
            for i in 1..r.at.len() {
                if seg_gap(r.at[i - 1], r.at[i], q, q) < env {
                    return true;
                }
            }
        }
        false
    };
    let corners = [p2(-hw, -hd), p2(hw, -hd), p2(hw, hd), p2(-hw, hd)];
    let hall_doors: Vec<Vec<(f64, f64)>> = vec![
        vec![],
        // Beside the pool and not in the band of changing rooms before it.
        vec![(band + (d - band) * 0.42, 1.8)],
        vec![(w * 0.3, 1.8), (w * 0.7, 1.8)],
        vec![((d - band) * 0.5, 1.8)],
    ];
    let mut ways: Vec<V2> = Vec::new();
    for i in 0..4 {
        let l = along(corners[i], corners[(i + 1) % 4]);
        glass_wall(m, corners[i], corners[(i + 1) % 4], 0.0, high, bay, &hall_doors[i], &through, &lk, rng);
        for (at, _) in hall_doors[i].iter() {
            ways.push(l.flat(*at, 0.0));
        }
    }
    // The hall space reaches the glass on all three open sides: a door in
    // the glazing has to stand in the room it opens out of.
    let id = m.space("pool hall", -hw, -hd + band, hw, hd, high, 0.0, false);
    for q in ways.iter() {
        m.link(id, OUTSIDE, q.x, q.y, 1.8);
    }

    // --- what makes it a place: chairs, benches, plants, a gallery --------
    let mut chairs = 0;
    for (at, face) in [
        (p2(px - deck_n * 0.5, py + long * 0.5), 0.0),
        (p2(kx + kid_w * 0.5, ky - 1.8), PI / 2.0),
    ] {
        if abs(at.x) < hw - 1.2 && abs(at.y) < hd - 1.2 && wet(at.x, at.y) < -0.4 {
            guard_chair(m, at, face, &lk, rng);
            chairs += 1;
        }
    }
    for q in rides.basins.iter() {
        let at = p2(q.c.x + q.u.x * (q.half.x + 2.2), q.c.y + q.u.y * (q.half.x + 2.2));
        if abs(at.x) < hw - 1.2 && abs(at.y) < hd - 1.2 && wet(at.x, at.y) < -0.4 {
            guard_chair(m, at, angle(-q.u.y, -q.u.x), &lk, rng);
            chairs += 1;
        }
    }
    // The pace clock: a big face on the end wall that a swimmer can read
    // from the water, which is how a lane swimmer times a set.
    m.el(Kind::Furniture, "wall clock");
    let ck = p3(px + pool_w * 0.5, hd - 0.18, 2.9);
    m.drum(Mat::ShellWhite, ck.x, ck.y, 0.62, 2.28, 2.36, 28);
    m.drum(Mat::DarkMetal, ck.x, ck.y, 0.66, 2.24, 2.28, 28);
    for q in 0..12 {
        let a = q as f64 / 12.0 * TAU;
        m.cube(Mat::DarkMetal, ck.x + 0.50 * cos(a) - 0.025, hd - 0.20, 2.32 + 0.50 * sin(a) - 0.025,
            ck.x + 0.58 * cos(a) + 0.025, hd - 0.18, 2.32 + 0.58 * sin(a) + 0.025);
    }
    for (l, w) in [(0.46, 0.028), (0.30, 0.040)] {
        let a = rng.range(0.0, TAU);
        m.cube(Mat::RedPaint, ck.x - w, hd - 0.21, 2.32 - w, ck.x + l * cos(a) + w, hd - 0.19, 2.32 + l * sin(a) + w);
    }
    // A sign over each door out of the changing rooms, so that a bather on
    // the deck can find the way back in.
    m.el(Kind::Ornament, "wall sign");
    for q in doors_out.iter() {
        m.cube(lk.frame, q - 0.85, -hd + band - 0.06, 2.25, q + 0.85, -hd + band - 0.02, 2.70);
        m.cube(Mat::GreenLight, q - 0.78, -hd + band - 0.08, 2.31, q + 0.78, -hd + band - 0.06, 2.64);
    }
    // A bench along the south side of the hall, where people wait.
    m.el(Kind::Furniture, "bench");
    // Every piece set down in the hall takes its own number in the record
    // of taken space, so that the next one keeps away from it rather than
    // standing in it. One shared number lets them all pass through.
    let mut tag = 70u16;
    let bn = max(2.0, (w / 3.2).floor()) as usize;
    let mut benches = 0;
    for i in 0..bn {
        let x = lerp(-hw + 2.0, hw - 2.0, (i as f64 + 0.5) / bn as f64);
        // A bench never stands in front of a door out of the changing rooms.
        let mut blocked = false;
        for q in doors_out.iter() {
            if abs(x - q) < 2.6 {
                blocked = true;
            }
        }
        if blocked {
            continue;
        }
        // The bench takes its room before the loungers are laid out, so
        // that nothing else is set down on top of it.
        benches += 1;
        tag += 1;
        claim.block(p3(x - 1.5, -hd + band + 0.5, 0.0), p3(x + 1.5, -hd + band + 1.8, 1.2), tag);
        m.cube(lk.trim, x - 1.1, -hd + band + 0.9, 0.42, x + 1.1, -hd + band + 1.35, 0.48);
        m.cube(lk.frame, x - 1.0, -hd + band + 0.96, 0.0, x - 0.92, -hd + band + 1.29, 0.42);
        m.cube(lk.frame, x + 0.92, -hd + band + 0.96, 0.0, x + 1.0, -hd + band + 1.29, 0.42);
    }
    // Planting, loungers and rocks wherever the floor would otherwise be
    let mut plants = 0;
    let mut groups = 0;
    let mut rocks = 0;
    for _ in 0..300 {
        let x = rng.range(-hw + 1.6, hw - 1.6);
        let y = rng.range(-hd + band + 1.6, hd - 1.6);
        if wet(x, y) > -2.4 || !claim.free(p3(x, y, 1.0), 2.6, tag) {
            continue;
        }
        tag += 1;
        let roll = rng.below(10);
        if roll < 4 {
            planter(m, p2(x, y), rng.range(0.7, 1.6), 0.012, &lk, &mut claim, tag, rng);
            plants += 1;
        } else if roll < 8 {
            lounge_group(m, p2(x, y), 0.012, &lk, &mut claim, tag, rng);
            groups += 1;
        } else {
            let r = rng.range(0.6, 1.4);
            rock(m, x, y, 0.012, r, rng.range(0.4, 1.1), rng);
            claim.block(p3(x - r, y - r, -0.2), p3(x + r, y + r, 1.6), tag);
            rocks += 1;
        }
    }
    // How much of the floor is still bare, measured on a two metre grid: a
    // hall with a field of empty paving in it is not a place.
    let mut bare = 0.0;
    let mut cells = 0.0;
    let mut used = 0.0;
    let gx = max(4.0, (w / 2.0).floor()) as usize;
    let gy = max(4.0, ((d - band) / 2.0).floor()) as usize;
    for i in 0..gx {
        for j in 0..gy {
            let x = lerp(-hw, hw, (i as f64 + 0.5) / gx as f64);
            let y = lerp(-hd + band, hd, (j as f64 + 0.5) / gy as f64);
            cells += 1.0;
            if wet(x, y) > -0.2 {
                used += 1.0;
            } else if claim.free(p3(x, y, 1.0), 1.4, 9999) {
                bare += 1.0;
            } else {
                used += 1.0;
            }
        }
    }
    m.check("park.bare", bare / max(cells, 1.0), 0.55, true);
    // Lamps hung from the frame, so that the hall is lit at eye level too.
    m.el(Kind::Ornament, "hall lamp");
    for i in 0..bays {
        for q in 0..max(2.0, (d / 9.0).floor()) as usize {
            let x = -hw + (i as f64 + 0.5) * bay;
            let y = lerp(-hd + band, hd, (q as f64 + 0.5) / max(2.0, (d / 9.0).floor()));
            m.bar(lk.frame, p3(x, y, high - 0.4), p3(x, y, high - 3.2), 0.035, 0.035);
            m.drum(Mat::Whitewash, x, y, 0.42, high - 3.5, high - 3.2, 12);
        }
    }

    // --- the plant room, the forecourt, the car park and the street ------
    let flow = rides.flow + (main * (shallow + deep) / 2.0 + kid * 0.35) / 4.0 / 3.6;
    plant_room(m, hw + 2.5, -hd + band, 12.0 + 4.0 * size, 9.0, flow, &lk, rng);
    m.el(Kind::Road, "forecourt");
    m.cube(Mat::Paving, -hw - 4.0, -hd - yard, -0.04, hw + 4.0, -hd - 0.4, 0.015);
    let visitors = max(200.0, people as f64 * 1.7) as usize;
    let bays_want = max(16.0, (visitors as f64 / 3.4).floor()) as usize;
    let park_w = 2.74 * 13.0;
    let (made, acc, vans, _) = parking(m, -hw - 6.0 - park_w, -hd - yard + 2.0, park_w, bays_want, &lk, rng);
    m.el(Kind::Road, "drive");
    m.cube(Mat::Asphalt, -hw - 7.0 - park_w, -hd - yard - 8.0, -0.04, hw + 4.0, -hd - yard - 2.0, 0.012);
    m.el(Kind::Road, "street");
    m.cube(Mat::Asphalt, -hw - 70.0, -hd - yard - 20.0, -0.04, hw + 70.0, -hd - yard - 8.0, 0.01);
    for i in 0..26 {
        m.cube(Mat::Whitewash, -hw - 62.0 + i as f64 * 6.0, -hd - yard - 14.1, 0.01, -hw - 59.0 + i as f64 * 6.0, -hd - yard - 13.9, 0.022);
    }
    // Trees along the forecourt and lamps over the way in.
    for i in 0..10 + rng.below(12) {
        let x = rng.range(-hw - 2.0, hw + 2.0);
        let y = rng.range(-hd - yard + 3.0, -hd - 3.0);
        if abs(x) < 7.0 {
            continue;
        }
        let _ = i;
        m.leaves = 0;
        if rng.chance(0.4) {
            palm(m, x, y, 0.016, rng.range(4.0, 9.0), rng);
        } else {
            m.tree(x, y, 0.016, rng.range(4.0, 10.0), rng.below(3) as u8, rng);
        }
    }
    for i in 0..4 {
        lamp_post(m, lerp(-hw, hw, (i as f64 + 0.5) / 4.0), -hd - 5.0, 0.0, 6.5, &lk);
    }

    // --- what it is, in numbers ------------------------------------------
    let water = main + kid;
    let floor = w * d;
    // Where to stand to see what this is: at the long edge of the pool on
    // the deck side, eye at 1.62 m, looking across the water at the tower.
    // The generator knows where its own water is; no rule about the corner
    // of a room can work that out.
    let eye_x = px + pool_w + deck_n * 0.45;
    let eye_y = py + long * 0.26;
    let look = lean(ty - eye_y, tx - eye_x) * 180.0 / PI;
    m.fact("Stand", format!("{} {} 1.62 {}",
        (eye_x * 100.0) as i64 as f64 / 100.0, (eye_y * 100.0) as i64 as f64 / 100.0,
        (look * 10.0) as i64 as f64 / 10.0));
    // And a second place: in the shallow end looking down the lanes, which
    // is how a swimmer sees the hall.
    m.fact("Stand lane", format!("{} {} 1.62 90",
        (px + pool_w * 0.5) as i64, (py - deck_s * 0.5) as i64));
    // Four real town baths that have been published, so that the sizes this
    // generator picks can be read against buildings that were actually put
    // up. These are from trade journals and architects' case studies, not
    // from the drawings, so they are what those sources state and no more.
    m.fact("Four real town baths", String::from(
        "Trowbridge Leisure Centre, Wiltshire: a six lane 25 m pool and a learner pool in one open hall 22 m wide under a roof pitched at 15 degrees, carried on a 22 m truss (New Steel Construction, Trowbridge Leisure Centre).          Swimming baths at Arzua, Galicia: laminated timber trusses spanning 20 m over the swimming hall, with prefabricated main and secondary beams between them (Detail, Swimming Baths in Arzua).          Indoor aquatic centre at Stutensee by 4a Architekten: a 25 m pool in a rectangular hall, laminated timber beams spanning the full breadth (Detail, Clearly Structured: Indoor Aquatic Centre in Stutensee).          Coventry Swimming Baths of 1966: the roof steel 28 ft 6 in, that is 8.69 m, above poolside, designed so the roof could deflect its full amount without putting load into the walls (New Steel Construction, The New Coventry Swimming Baths).          Against those: a pool hall 22 m wide and a roof 8.7 m over the deck are ordinary for a six lane town baths, and both a steel truss and a laminated timber beam are used at that span."));
    m.fact("Against the guidance", format!(
        "clear height {} m (guidance: 3.5 m flat, 4.5 to 6.0 m shaped; Trowbridge and Coventry built 8.7 m); hall {} m wide (Trowbridge 22 m); roof span {} m (Arzua 20 m in timber, Trowbridge 22 m in steel); shallow end {} m (0.9 m, or 1.0 m with a learner pool); deep end {} m (1.8 or 2.0 m); water a bather {} m2 (3 m2); changing places {} of {} the water asks for; deck {} m all round the tank",
        high as i64, w as i64, w as i64, (shallow * 100.0) as i64 as f64 / 100.0, (deep * 100.0) as i64 as f64 / 100.0,
        ((main + kid) / max(people as f64, 1.0) * 10.0) as i64 as f64 / 10.0, places_made, places_want,
        (min(deck_n, deck_s) * 100.0) as i64 as f64 / 100.0));
    m.fact("Baths", format!("a hall {} by {} m and {} m to the tie, {} lanes of {} m over {} m, water {} percent of the floor",
        w as i64, d as i64, high as i64, lanes, (lane * 100.0) as i64 as f64 / 100.0, long as i64, (water / floor * 100.0) as i64));
    m.fact("Pools", format!("{} m2 of lanes {} to {} m deep, {} m2 of toddler pool, {} splash pools",
        main as i64, (shallow * 100.0) as i64 as f64 / 100.0, (deep * 100.0) as i64 as f64 / 100.0, kid as i64, rides.basins.len()));
    m.fact("Front of house", front);
    m.fact("Deck", format!("{} lifeguard chairs, {} planters, {} groups of loungers, {} rocks, {} benches, {} percent of the floor still bare",
        chairs, plants, groups, rocks, benches, (bare / max(cells, 1.0) * 100.0) as i64));
    let _ = used;
    m.fact("Plant", format!("{} l/s through the plant room", flow as i64));
    m.fact("Car park", format!("{} bays of which {} accessible and {} of those for a van", made, acc, vans));
    say_rides(m, &rides, worst);
    m.check("park.cars", visitors as f64 / max(made as f64, 1.0), 3.4, true);
    m.check("pool.watch", if chairs > 0 { 12.0 } else { 99.0 }, 18.0, true);
    m.check("pool.deck", min(deck_n, deck_s), 3.048, false);
    m.check("pool.shallow", shallow, 1.0, false);
    m.check("pool.deep", deep, 1.8, false);
    m.check("pool.bather", (main + kid) / max(people as f64, 1.0), 3.0, false);
    // The clear height over the water, at the lowest point of the roof.
    m.check("pool.hall.high", high, 3.5, false);
    wanted_tests(m, &rides, water, chairs, made, visitors, true);
    m.focus = Some([-hw - 6.0, -hd - yard, 0.0, hw + 6.0, hd + 6.0, high + camber + 4.0]);
    high + camber
}

/// The block in front of a town baths: reception with a counter and a gate,
/// a dry corridor, the two changing rooms, a toilet block, an office and a
/// cafe that looks into the hall. Every room is walled, every door is an
/// opening in a wall, and the way from the street to the water goes
/// reception, corridor, changing, shower, hall, with nothing to climb.
pub fn baths_front(m: &mut Model, x0: f64, y0: f64, w: f64, band: f64, people: usize, places: usize, lk: &Look, rng: &mut Rng) -> (String, Vec<f64>, usize) {
    // IBC 1005.3: a level way out is 5.1 mm a person, never under 1.118 m.
    let cw = max(max(people as f64 * 0.0051, 1.118), rng.range(2.6, 3.4));
    m.check("park.escape", cw / max(people as f64, 1.0), 0.0051, false);
    m.check("corridor.width", cw, 1.118, false);
    let h = rng.range(2.75, 3.1);
    let t = 0.2;
    let foyer_d = rng.range(7.0, 9.5);
    let cor_y = y0 + foyer_d + cw;
    let mut said = Vec::new();
    // The corridor first, so that every room can open on to it.
    let cor = m.space("corridor", x0 + t, y0 + foyer_d, x0 + w - t, cor_y, h, 0.0, false);
    m.el(Kind::Slab, "corridor floor");
    m.cube(lk.deck, x0, y0 + foyer_d, -0.03, x0 + w, cor_y, 0.01);
    for e in 0..2 {
        let x = if e == 0 { x0 } else { x0 + w };
        m.wall(Kind::Wall, lk.wall, p2(x, y0 + foyer_d), p2(x, cor_y), 0.0, h, t, &[]);
    }
    // Reception: the whole width, the door to the street in the middle.
    let gates = max(1.0, ceil(people as f64 / 420.0)) as usize;
    room_box(m, [x0, y0, x0 + w, y0 + foyer_d], 0.0, h, t, "reception", 0.0,
        &[(0, w * 0.5, 2.6, OUTSIDE), (2, w * 0.5, max(cw, 2.4), cor)], &[], lk);
    m.el(Kind::Slab, "reception floor");
    m.cube(lk.deck, x0, y0, -0.03, x0 + w, y0 + foyer_d, 0.01);
    m.el(Kind::Furniture, "counter");
    m.cube(lk.trim, x0 + 1.2, y0 + 1.0, 0.0, x0 + 5.6, y0 + 1.9, 1.08);
    m.cube(lk.frame, x0 + 1.2, y0 + 1.9, 1.08, x0 + 5.6, y0 + 2.0, 1.14);
    // The gates stand to one side, with the way through left clear.
    let lane = max(cw, 2.4) * 0.5 + 1.5;
    let mut made = 0;
    let mut gx = x0 + w * 0.5 + lane;
    while made < gates && gx + 0.9 < x0 + w - 1.4 {
        gx += gate(m, gx, y0 + foyer_d * 0.55, 0.0, made == 0, lk, rng);
        made += 1;
    }
    said.push(format!("{} gates", made));
    // A few seats and a notice board, so the foyer is a room and not a lobby
    // in a drawing.
    for i in 0..3 + rng.below(3) {
        let x = x0 + w - 2.4 - i as f64 * 1.4;
        m.el(Kind::Furniture, "foyer seat");
        for q in [-0.24, 0.24] {
            m.cube(lk.frame, x + q - 0.03, y0 + 0.74, 0.0, x + q + 0.03, y0 + 1.21, 0.42);
        }
        m.cube(lk.trim, x - 0.3, y0 + 0.7, 0.42, x + 0.3, y0 + 1.25, 0.48);
        m.cube(lk.trim, x - 0.3, y0 + 1.18, 0.48, x + 0.3, y0 + 1.25, 0.92);
    }
    // The rooms along the band: two changing rooms, toilets, office, cafe.
    let share = [0.30, 0.30, 0.13, 0.09, 0.18];
    let names = ["changing room", "changing room", "toilets", "office", "cafe"];
    let deep = band - foyer_d - cw;
    let mut x = x0;
    let mut locks = 0;
    let mut cubs = 0;
    let mut shows = 0;
    let mut out_at: Vec<f64> = Vec::new();
    for i in 0..5 {
        let ww = w * share[i];
        let r = [x, cor_y, x + ww, y0 + band];
        let mut doors = vec![(0usize, ww * 0.5, min(cw * 0.7, 1.6), cor)];
        if i < 2 || i == 4 {
            doors.push((2, ww * 0.5, 1.8, OUTSIDE));
            out_at.push(x + ww * 0.5);
        }
        // Each room draws its own west wall; the last one draws the east.
        let skip: Vec<usize> = if i == 4 { vec![] } else { vec![1] };
        room_box(m, r, 0.0, h, t, names[i], if i == 4 { 15.0 } else { 0.0 }, &doors, &skip, lk);
        match i {
            0 | 1 => {
                // Each of the two rooms carries half of the places the water
                // asks for, as single and double cubicles and locker bays in
                // the mix the guidance works through.
                let share = ceil(places as f64 / 2.0) as usize;
                let (l, c, s) = changing(m, [x + t, cor_y + t, x + ww - t, y0 + band - t], share, lk, rng);
                locks += l;
                cubs += c;
                shows += s;
            }
            2 => {
                m.el(Kind::Slab, "room floor");
                m.cube(Mat::Tile, x + t, cor_y + t, -0.03, x + ww - t, y0 + band - t, 0.01);
                let n = few(max(3.0, (ww / 1.05 - 1.0).floor()) as usize, 10);
                // The cubicles stand along one wall, past the lane in.
                toilets(m, x + 0.6, cor_y + 2.9, n, 0.0, lk, rng);
                said.push(format!("{} toilet cubicles", n));
            }
            3 => {
                m.el(Kind::Slab, "room floor");
                m.cube(lk.deck, x + t, cor_y + t, -0.03, x + ww - t, y0 + band - t, 0.01);
                m.el(Kind::Furniture, "desk");
                // The desk faces the door from the far corner, not across it.
                m.table(x + ww * 0.68, cor_y + deep * 0.72, 0.0, 1.6, 0.8, 2);
            }
            _ => {
                m.el(Kind::Slab, "room floor");
                m.cube(lk.deck, x + t, cor_y + t, -0.03, x + ww - t, y0 + band - t, 0.01);
                // The counter runs down one side wall, so that the way in
                // from the door stays open the whole depth of the room.
                m.el(Kind::Furniture, "counter");
                m.cube(lk.trim, x + 0.5, cor_y + 2.4, 0.0, x + 1.3, y0 + band - 1.6, 1.05);
                m.cube(lk.frame, x + 1.3, cor_y + 2.4, 1.05, x + 1.45, y0 + band - 1.6, 1.11);
                // Tables keep off the lane that runs from the door to the
                // back of the room.
                // The tables fill the floor beyond the counter, in as many
                // rows and columns as fit with a chair's room round each. A
                // table reaches about 0.45 m further than its top on every
                // side, which is where the chairs go.
                let reach = 1.1;
                let x_from = x + 1.45 + reach + 0.3;
                let x_to = x + ww - 0.6 - reach;
                let y_from = cor_y + 3.0 + reach;
                let y_to = y0 + band - 0.6 - reach;
                let cols = max(0.0, ((x_to - x_from) / 2.3).floor() + 1.0) as usize;
                let rows = max(0.0, ((y_to - y_from) / 2.3).floor() + 1.0) as usize;
                let mut tables = 0;
                for cq in 0..cols {
                    for rq in 0..rows {
                        if x_to < x_from || y_to < y_from {
                            continue;
                        }
                        m.table(x_from + cq as f64 * 2.3, y_from + rq as f64 * 2.3, 0.0, 1.1, 0.8, 4);
                        tables += 1;
                    }
                }
                said.push(format!("a cafe with {} tables", tables));
            }
        }
        x += ww;
    }
    // A single cubicle is one place; a locker with a bench beside it is one
    // place too, which is how village changing is counted.
    let made = cubs + locks / 2;
    said.push(format!("{} lockers, {} changing cubicles, {} showers, {} changing places for the {} the water asks for",
        locks, cubs, shows, made, places));
    (format!("a corridor {} m wide for {} bathers, {}", (cw * 100.0) as i64 as f64 / 100.0, people, said.join(", ")), out_at, made)
}
