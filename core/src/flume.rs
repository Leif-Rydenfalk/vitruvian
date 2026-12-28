//! Water slides, as a maker of them would draw them.
//!
//! One slide is a chain of moulded shells, each two to three metres long,
//! bolted to its neighbour at a flange that stands proud of the outside and
//! that you can count down the length of the ride. Under every second or
//! third joint sits a saddle, a cradle bent to the banking of that shell, and
//! under the saddle an arm, and under the arm a round steel mast on a base
//! plate on a concrete footing in the ground. At the top is a tub with jets,
//! a grab bar and a light; at the bottom a pool or a trough with a brake, a
//! stair out, a rail, a grate and a path back to the stair tower.
//!
//! Nothing here is drawn as a shape and then checked. The line is built
//! forward: at every step the shell may only bend as hard as the speed at
//! that point allows under the force limit, the bank follows from the speed
//! and the bend, and the slope is picked from the window between the slope
//! that would stall the light rider and the slope that would run the heavy
//! rider past the speed limit. A plan of moves, a helix of so many turns at
//! so many metres radius, says what shape is wanted; the physics says what of
//! it is allowed. So nearly every try is legal and the shape is designed, not
//! stumbled into.
//!
//! No approval or certification of any kind is claimed anywhere in this file.
//! Every number that stands for a legal or engineering limit is named in the
//! rule table with its source, or is marked there as a convention of ours.

use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::site;
use crate::weave;
use crate::slides::{abs, few, many, tank_wall, Claim, Look, G};

// ====================================================================
//  families
// ====================================================================

/// The kinds of slide this file can build. The names are generic on purpose:
/// what the trade calls each of them is a trademark and is not used here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Family {
    /// Open half pipe ridden on the body, helices and bends, no vehicle.
    Body,
    /// The same, enclosed.
    Tube,
    /// Enclosed, long, many turns, a body slide that goes on and on.
    Snake,
    /// Enclosed, with translucent shells and lit rings.
    Lightline,
    /// Enclosed, threaded through a hall or a building.
    Through,
    /// Enclosed, passing through a water tank the slide does not touch.
    Aquarium,
    /// Parallel lanes, head first on a mat, with rollers over the humps.
    Racer,
    /// Parallel lanes, open, taken sitting: a wide family race.
    Spiral,
    /// One steep straight drop into a long trough with a brake.
    Speed,
    /// A capsule whose floor drops away, then a steep straight.
    Capsule,
    /// A steep drop that runs up the inside of an inclined loop.
    Loop,
    /// A wide trough for a round tube, big radii.
    Tube2,
    /// A wide trough for a four to six person raft.
    Raft,
    /// A very wide, gentle trough for a family on one float.
    Wide,
    /// A feed into a cone that the raft runs up and back down.
    Funnel,
    /// A string of small cones, one after another.
    Tantrum,
    /// A feed into a round bowl, circled, then out through the floor.
    Bowl,
    /// A bowl that drops into open air above a pool.
    Dropout,
    /// Two facing walls that the raft swings up and back down.
    Boomerang,
    /// One wall, open on top, swung across and back.
    Halfpipe,
    /// Narrows and widens so the water pulses against the rider.
    Constrictor,
    /// Runs uphill between the drops, pushed by jets.
    Coaster,
    /// A drop steep enough to unload the rider for a moment.
    Zerog,
    /// A flat dish the raft spins across.
    Saucer,
    /// Shallow, wide, following the ground over a rock face.
    Rock,
    /// Short and low, for small children.
    Toddler,
    /// A short steep chute that ends in open air over deep water.
    Plunge,
}

pub const FAMILIES: [Family; 27] = [
    Family::Body, Family::Tube, Family::Snake, Family::Lightline, Family::Through,
    Family::Aquarium, Family::Racer, Family::Spiral, Family::Speed, Family::Capsule,
    Family::Loop, Family::Tube2, Family::Raft, Family::Wide, Family::Funnel,
    Family::Tantrum, Family::Bowl, Family::Dropout, Family::Boomerang, Family::Halfpipe,
    Family::Constrictor, Family::Coaster, Family::Zerog, Family::Saucer, Family::Rock,
    Family::Toddler, Family::Plunge,
];

/// How a ride ends.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ending {
    /// A pool of water at the foot of the flume.
    Pool,
    /// A long flat trough with a water brake and steps out of the end.
    Trough,
    /// Out of the flume into open air, falling into deep water.
    Freefall,
    /// Into a pool that belongs to the park, not to the slide.
    Park,
}

/// What a family of slide is: the section of its shell, the slopes it is
/// built to, the water it takes, what rides in it, and how it ends.
#[derive(Clone, Copy)]
pub struct Kindly {
    pub id: &'static str,
    pub name: &'static str,
    /// Radius of the invert of the shell, in metres. A 1200 mm tube is 0.60.
    pub rad: f64,
    /// Half the arc of the shell, in radians. A whole pipe is PI.
    pub open: f64,
    /// Least and most average slope, as a share. EN 1069-1 sorts slides by
    /// this: up to 13 % is its Type 3, 13 to 20 % its Type 4, 20 % and over
    /// its Type 5.
    pub slope: f64,
    pub slope_top: f64,
    /// Water on one lane, in litres a second.
    pub flow: f64,
    /// Least and most number of lanes.
    pub lanes: (usize, usize),
    /// Mass of the mat, tube or raft, in kilograms, and the riders on it.
    pub craft: f64,
    pub riders: f64,
    /// Drag along the flume, in kilograms a metre, before mass divides it.
    pub drag: f64,
    /// Friction of the wet shell on what rides in it.
    pub mu: f64,
    pub ending: Ending,
    /// Least and most length of the flume, in metres.
    pub long: (f64, f64),
    /// Least and most drop from the start tub to the end, in metres.
    pub fall: (f64, f64),
    /// Least radius of a bend in plan, in metres.
    pub turn: f64,
    /// Least rider height, in metres, as parks post it. 0 for none posted.
    pub tall: f64,
    /// Riders an hour, at the dispatch this family is run at.
    pub hour: f64,
    /// Seconds between one dispatch and the next.
    pub gap: f64,
    /// A rough mark of how hard the ride is, 0 to 3, for the sign.
    pub dare: u8,
}

pub fn kindly(f: Family) -> Kindly {
    // The shared starting point: an open body flume, 1200 mm across the
    // invert, the section most of the trade's open flumes are moulded in.
    let base = Kindly {
        id: "body", name: "Open body flume", rad: 0.60, open: 2.05,
        slope: 0.09, slope_top: 0.13, flow: 26.0, lanes: (1, 1),
        craft: 0.0, riders: 1.0, drag: 0.80, mu: 0.085, ending: Ending::Pool,
        long: (55.0, 190.0), fall: (6.0, 17.0), turn: 4.3, tall: 1.10,
        hour: 160.0, gap: 20.0, dare: 1,
    };
    match f {
        Family::Body => base,
        Family::Tube => Kindly {
            id: "tube", name: "Enclosed tube", rad: 0.60, open: PI, flow: 32.0,
            long: (70.0, 230.0), fall: (7.0, 20.0), turn: 3.0, hour: 220.0, ..base
        },
        Family::Snake => Kindly {
            id: "snake", name: "Long enclosed tube", rad: 0.60, open: PI, flow: 34.0,
            slope: 0.085, slope_top: 0.115, long: (160.0, 330.0), fall: (12.0, 26.0),
            turn: 3.0, hour: 200.0, gap: 22.0, ..base
        },
        Family::Lightline => Kindly {
            id: "lightline", name: "Lit tube", rad: 0.60, open: PI, flow: 32.0,
            long: (90.0, 250.0), fall: (8.0, 22.0), turn: 3.0, hour: 210.0, ..base
        },
        Family::Through => Kindly {
            id: "through", name: "Tube through the building", rad: 0.60, open: PI, flow: 30.0,
            long: (80.0, 200.0), fall: (7.0, 18.0), turn: 3.2, hour: 200.0, ..base
        },
        Family::Aquarium => Kindly {
            id: "aquarium", name: "Tube through a water tank", rad: 0.60, open: PI, flow: 32.0,
            long: (70.0, 170.0), fall: (8.0, 19.0), turn: 4.0, hour: 190.0, dare: 2, ..base
        },
        Family::Racer => Kindly {
            id: "racer", name: "Mat racer", rad: 0.50, open: 1.32,
            slope: 0.14, slope_top: 0.19, flow: 19.0, lanes: (4, 10),
            craft: 2.5, drag: 0.56, mu: 0.07, ending: Ending::Trough,
            long: (50.0, 125.0), fall: (9.0, 23.0), turn: 16.0, tall: 1.20,
            hour: 720.0, gap: 9.0, dare: 2, ..base
        },
        Family::Spiral => Kindly {
            id: "spiral", name: "Open racing lanes", rad: 0.62, open: 1.80,
            slope: 0.12, slope_top: 0.17, flow: 24.0, lanes: (2, 6),
            ending: Ending::Trough, long: (55.0, 140.0), fall: (8.0, 20.0),
            turn: 6.0, hour: 520.0, gap: 12.0, dare: 1, ..base
        },
        Family::Speed => Kindly {
            id: "speed", name: "Speed slide", rad: 0.55, open: 1.18,
            slope: 0.30, slope_top: 0.62, flow: 38.0, lanes: (1, 3),
            drag: 0.74, mu: 0.075, ending: Ending::Trough,
            long: (36.0, 95.0), fall: (12.0, 32.0), turn: 30.0, tall: 1.32,
            hour: 320.0, gap: 11.0, dare: 3, ..base
        },
        Family::Capsule => Kindly {
            id: "capsule", name: "Drop capsule", rad: 0.52, open: PI,
            slope: 0.45, slope_top: 0.80, flow: 28.0, lanes: (1, 4),
            drag: 0.74, mu: 0.075, ending: Ending::Trough,
            long: (32.0, 72.0), fall: (13.0, 30.0), turn: 36.0, tall: 1.32,
            hour: 280.0, gap: 13.0, dare: 3, ..base
        },
        Family::Loop => Kindly {
            id: "loop", name: "Inclined loop", rad: 0.52, open: PI,
            slope: 0.40, slope_top: 0.74, flow: 34.0,
            drag: 0.74, mu: 0.075, ending: Ending::Trough,
            long: (40.0, 80.0), fall: (14.0, 26.0), turn: 30.0, tall: 1.37,
            hour: 220.0, gap: 16.0, dare: 3, ..base
        },
        Family::Tube2 => Kindly {
            id: "tube2", name: "Inner tube slide", rad: 0.78, open: 1.95,
            slope: 0.085, slope_top: 0.125, flow: 90.0,
            craft: 11.0, riders: 1.6, drag: 1.70, mu: 0.095,
            long: (80.0, 220.0), fall: (8.0, 19.0), turn: 6.0, tall: 1.00,
            hour: 320.0, gap: 18.0, ..base
        },
        Family::Raft => Kindly {
            id: "raft", name: "Raft slide", rad: 1.15, open: 1.92,
            slope: 0.07, slope_top: 0.115, flow: 150.0,
            craft: 34.0, riders: 3.2, drag: 2.60, mu: 0.10,
            long: (90.0, 250.0), fall: (8.0, 20.0), turn: 7.0, tall: 1.00,
            hour: 420.0, gap: 27.0, ..base
        },
        Family::Wide => Kindly {
            id: "wide", name: "Family slide", rad: 1.70, open: 1.22,
            // Steeper than its friction of 0.09, or nobody would reach the end.
            slope: 0.105, slope_top: 0.15, flow: 120.0,
            craft: 20.0, riders: 4.0, drag: 2.30, mu: 0.09, ending: Ending::Park,
            long: (36.0, 110.0), fall: (5.0, 12.0), turn: 11.0, tall: 0.0,
            hour: 500.0, gap: 28.0, dare: 0, ..base
        },
        Family::Funnel => Kindly {
            id: "funnel", name: "Cone", rad: 1.15, open: 1.92,
            slope: 0.085, slope_top: 0.135, flow: 165.0,
            craft: 34.0, riders: 3.2, drag: 2.60, mu: 0.10,
            long: (55.0, 135.0), fall: (10.0, 21.0), turn: 8.0, tall: 1.10,
            hour: 500.0, gap: 23.0, dare: 2, ..base
        },
        Family::Tantrum => Kindly {
            id: "tantrum", name: "Small cones in a row", rad: 0.80, open: 1.95,
            slope: 0.09, slope_top: 0.14, flow: 95.0,
            craft: 11.0, riders: 1.6, drag: 1.70, mu: 0.095,
            long: (50.0, 120.0), fall: (9.0, 18.0), turn: 6.0,
            hour: 340.0, gap: 17.0, dare: 2, ..base
        },
        Family::Bowl => Kindly {
            id: "bowl", name: "Bowl", rad: 0.78, open: 1.95,
            slope: 0.095, slope_top: 0.15, flow: 85.0,
            craft: 11.0, riders: 1.6, drag: 1.70, mu: 0.095,
            long: (45.0, 120.0), fall: (7.0, 17.0), turn: 6.0,
            hour: 380.0, gap: 17.0, dare: 2, ..base
        },
        Family::Dropout => Kindly {
            id: "dropout", name: "Bowl with a hole", rad: 0.78, open: 1.95,
            slope: 0.10, slope_top: 0.155, flow: 85.0,
            craft: 11.0, riders: 1.6, drag: 1.70, mu: 0.095, ending: Ending::Freefall,
            long: (45.0, 115.0), fall: (8.0, 18.0), turn: 6.0, tall: 1.20,
            hour: 340.0, gap: 19.0, dare: 3, ..base
        },
        Family::Boomerang => Kindly {
            id: "boomerang", name: "Facing walls", rad: 1.20, open: 1.88,
            slope: 0.112, slope_top: 0.16, flow: 165.0,
            craft: 34.0, riders: 2.4, drag: 2.70, mu: 0.10,
            long: (48.0, 110.0), fall: (8.0, 18.0), turn: 9.0, tall: 1.10,
            hour: 440.0, gap: 24.0, dare: 2, ..base
        },
        Family::Halfpipe => Kindly {
            id: "halfpipe", name: "Half pipe", rad: 1.55, open: 1.55,
            slope: 0.075, slope_top: 0.12, flow: 150.0,
            craft: 24.0, riders: 2.0, drag: 2.40, mu: 0.095,
            long: (40.0, 95.0), fall: (7.0, 15.0), turn: 12.0, tall: 1.10,
            hour: 400.0, gap: 23.0, dare: 2, ..base
        },
        Family::Constrictor => Kindly {
            id: "constrictor", name: "Pulsing tube", rad: 0.62, open: PI,
            slope: 0.095, slope_top: 0.15, flow: 44.0,
            long: (60.0, 150.0), fall: (8.0, 19.0), turn: 4.0,
            hour: 200.0, gap: 21.0, dare: 2, ..base
        },
        Family::Coaster => Kindly {
            id: "coaster", name: "Uphill tube", rad: 0.80, open: 1.95,
            slope: 0.09, slope_top: 0.15, flow: 130.0,
            craft: 13.0, riders: 1.8, drag: 1.70, mu: 0.095,
            long: (110.0, 300.0), fall: (9.0, 22.0), turn: 6.0,
            hour: 380.0, gap: 15.0, dare: 2, ..base
        },
        Family::Zerog => Kindly {
            id: "zerog", name: "Zero g drop", rad: 0.60, open: PI,
            slope: 0.13, slope_top: 0.34, flow: 36.0,
            long: (55.0, 130.0), fall: (10.0, 24.0), turn: 7.0, tall: 1.20,
            hour: 200.0, gap: 20.0, dare: 3, ..base
        },
        Family::Saucer => Kindly {
            id: "saucer", name: "Flat dish", rad: 0.80, open: 1.95,
            slope: 0.085, slope_top: 0.13, flow: 95.0,
            craft: 11.0, riders: 1.6, drag: 1.70, mu: 0.095,
            long: (42.0, 100.0), fall: (6.0, 14.0), turn: 6.0,
            hour: 340.0, gap: 18.0, ..base
        },
        Family::Rock => Kindly {
            id: "rock", name: "Slide over the rock", rad: 0.90, open: 1.10,
            slope: 0.08, slope_top: 0.14, flow: 70.0,
            drag: 0.90, mu: 0.09, ending: Ending::Park,
            long: (30.0, 90.0), fall: (4.0, 13.0), turn: 7.0, tall: 0.0,
            hour: 300.0, gap: 16.0, ..base
        },
        Family::Toddler => Kindly {
            id: "toddler", name: "Toddler slide", rad: 0.42, open: 1.50,
            slope: 0.14, slope_top: 0.34, flow: 8.0, lanes: (1, 4),
            drag: 0.60, ending: Ending::Park,
            long: (4.0, 15.0), fall: (0.8, 2.6), turn: 2.4, tall: 0.0,
            hour: 300.0, gap: 10.0, dare: 0, ..base
        },
        Family::Plunge => Kindly {
            id: "plunge", name: "Plunge chute", rad: 0.55, open: 1.25,
            slope: 0.26, slope_top: 0.48, flow: 30.0, lanes: (1, 2),
            drag: 0.74, mu: 0.075, ending: Ending::Freefall,
            long: (14.0, 45.0), fall: (4.0, 13.0), turn: 20.0, tall: 1.20,
            hour: 240.0, gap: 14.0, dare: 2, ..base
        },
    }
}

impl Kindly {
    /// Is the shell a closed pipe?
    pub fn closed(&self) -> bool {
        self.open > 3.0
    }
    /// Height of the top of the wall above the invert.
    pub fn wall(&self) -> f64 {
        self.rad * (1.0 - cos(min(self.open, PI * 0.9995)))
    }
    /// Width over the outside of the shell, which is what has to fit.
    pub fn wide(&self) -> f64 {
        let half = if self.closed() { self.rad } else { self.rad * max(sin(self.open), 0.45) };
        2.0 * (half + SKIN + LIP)
    }
    /// A radius about the centreline that nothing else may enter: the shell,
    /// its flange, and a rider's arm out of an open one.
    pub fn envelope(&self) -> f64 {
        self.rad + SKIN + LIP + FLANGE + if self.closed() { 0.0 } else { REACH }
    }
    /// How near one part of a flume may come to another part of the SAME
    /// flume, centreline to centreline. This is not the envelope: the arm a
    /// rider can put out of an open flume is allowed for against other
    /// rides, because there it could reach another slide's shell, but a
    /// rider cannot reach the coil above their own helix, since their own
    /// shell is between. What governs here is headroom: a seated rider's
    /// head, with clearance, must pass under the outside of the shell above.
    /// That is about a metre, and it is what lets a real helix coil at four
    /// to six metres radius instead of nine.
    pub fn stack(&self) -> f64 {
        self.rad + SKIN + LIP + 1.05
    }
    /// How far the splash pool must be kept deep, and how deep.
    pub fn splash(&self) -> (f64, f64) {
        // Deeper and longer the faster and heavier what arrives is.
        let deep = limit(0.914 + 0.10 * self.riders + 0.22 * self.rad, 0.914, 1.45);
        let long = limit(6.0 + 2.6 * self.rad + 1.1 * self.riders, 6.0, 15.0);
        (deep, long)
    }
    /// EN 1069-1 sorts slides into types by slope and by the speed the rider
    /// reaches. This is which of them this family is built as.
    pub fn en_type(&self, top: f64, fall: f64) -> &'static str {
        if fall <= 3.0 && self.slope_top <= 0.70 {
            "1 or 2, a children's slide"
        } else if self.rad > 1.4 && self.slope_top <= 0.35 && fall <= 8.0 && top <= 8.0 {
            "7, a wide slide"
        } else if self.lanes.1 > 1 && self.slope_top <= 0.20 {
            if self.slope_top <= 0.13 { "6.1, parallel lanes" } else { "6.2, parallel lanes" }
        } else if self.slope_top >= 0.20 {
            "5, a high speed slide"
        } else if self.slope_top > 0.13 {
            "4, a speed slide"
        } else {
            "3, a slide"
        }
    }
}

/// Thickness of the laminate, in metres. Hand laid glass fibre in a water
/// slide shell is of this order; what you read from outside is not the
/// thickness itself but the edge it is rolled over into.
pub const SKIN: f64 = 0.008;
/// The rolled edge at the top of an open shell: the laminate turns outward
/// and back on itself, which reads as an edge about this thick.
pub const LIP: f64 = 0.048;
/// How far the bolted flange stands out past the outside of the shell.
pub const FLANGE: f64 = 0.072;
/// How far a rider in an open flume can put an arm out of it.
pub const REACH: f64 = 0.42;

// ====================================================================
//  riders and limits
// ====================================================================

/// One rider, as the run down needs them.
#[derive(Clone, Copy)]
pub struct Rider {
    pub name: &'static str,
    pub mass: f64,
}

pub const LIGHT: Rider = Rider { name: "light rider, 42 kg", mass: 42.0 };
pub const HEAVY: Rider = Rider { name: "heavy rider, 112 kg", mass: 112.0 };
pub const MIDDLE: Rider = Rider { name: "rider of 78 kg", mass: 78.0 };

/// The limits a ride is held to. Each is named in the rule table with its
/// source or with a note that it is a convention of ours.
#[derive(Clone, Copy)]
pub struct Lim {
    /// Greatest speed, in metres a second.
    pub speed: f64,
    /// Greatest force on the rider, as a share of gravity.
    pub force: f64,
    /// Greatest sideways force left after the shell is banked.
    pub side: f64,
    /// Least force pressing the rider into an open shell.
    pub press: f64,
    /// Least speed anywhere before the brake, in metres a second.
    pub stop: f64,
    /// Clear height kept between the rider and the top of the wall.
    pub board: f64,
    /// Clear air kept between one ride and anything else.
    pub clear: f64,
    /// Greatest bank an open shell is built to, in radians.
    pub bank: f64,
    /// Greatest negative force, as a share of gravity: how far the rider may
    /// be unloaded over a crest.
    pub light: f64,
}

/// The general limits. Type 5 slides are let out to their own ceiling in
/// `loosen`, because that is what the standard does.
pub const LIMITS: Lim = Lim {
    speed: 14.0, force: 2.6, side: 1.5, press: 0.12, stop: 1.1,
    board: 0.25, clear: 0.60, bank: 1.05, light: -0.20,
};

/// EN 1069-1 lets a high speed slide, its Type 5, past 14 m/s; a Type 3
/// slide it holds to 8 m/s and a Type 4 to 14 m/s. This picks the ceiling
/// for a family out of that.
pub fn loosen(k: &Kindly) -> Lim {
    let mut l = LIMITS;
    if k.slope_top >= 0.20 {
        // Type 5. EN 1069-1 sets no ceiling for it, so the rule table's own
        // 18 m/s stands: that is about 65 km/h, which is what the fastest
        // slides really published reach, and a rider arriving at it can be
        // stopped in a trough of the length we build.
        l.speed = 18.0;
    } else if k.slope_top > 0.13 {
        l.speed = 14.0;
    } else {
        l.speed = 8.0;
    }
    if matches!(k.ending, Ending::Freefall) {
        l.press = -0.05;
    }
    if k.closed() {
        l.bank = 1.35;
    }
    l
}

// ====================================================================
//  the run down
// ====================================================================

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
    pub least: f64,
    pub end: f64,
    pub ok: bool,
    /// Where it went wrong, as a share of the length.
    pub at: f64,
    /// 0 none, 1 stops, 2 too fast, 3 too much force, 4 too much sideways,
    /// 5 over the wall, 6 lifted off, 7 thrown out of a closed pipe.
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
        7 => "the rider is thrown round the pipe",
        _ => "unknown",
    }
}

trait MinOne {
    fn min_one(self) -> f64;
}
impl MinOne for f64 {
    fn min_one(self) -> f64 {
        max(self, 1.0)
    }
}

/// The angle whose tangent is y over x, for x above zero.
fn lean(y: f64, x: f64) -> f64 {
    angle(y, max(x, 1e-9))
}

/// Sends one rider down a centreline. `bank` is the bank the shell is built
/// with at each point. `brake` is the point from which the rider is meant to
/// slow, which is the end of the flume for a slide that ends in water.
pub fn ride_down(at: &[V3], bank: &[f64], step: f64, k: &Kindly, who: &Rider, lim: &Lim, brake: usize) -> Run {
    let n = at.len();
    let mass = who.mass * k.riders + k.craft;
    let drag = k.drag * k.riders.min_one() / mass;
    let mut r = Run {
        v: vec![0.0; n], force: vec![0.0; n], side: vec![0.0; n], climb: vec![0.0; n],
        want: vec![0.0; n], time: 0.0, top: 0.0, peak: 0.0, peak_side: 0.0,
        peak_climb: 0.0, least: 9.9, end: 0.0, ok: true, at: 0.0, fault: 0,
    };
    if n < 4 {
        r.ok = false;
        r.fault = 1;
        return r;
    }
    // The push off the tub, and the water that comes down with the rider.
    let mut v: f64 = 1.2;
    let wall = k.wall();
    let mut bad = 0u8;
    for i in 0..n {
        // Curvature needs a point on each side. At the two ends of the line
        // there is no such point, so the window is slid inwards rather than
        // folded onto itself. Folding it leaves a step of zero length, and
        // the unit of a step of zero length is straight up, which reads as
        // an enormous upward bend: the first and last metre of every line
        // then appear to throw eight g at the rider and the line is thrown
        // away. Nothing is wrong with the line. Everything is wrong with
        // asking a three point rule for an answer at a point with two.
        let mid = if i == 0 {
            1
        } else if i + 1 >= n {
            n - 2
        } else {
            i
        };
        let a = at[mid - 1];
        let b = at[mid + 1];
        let d = unit(sub(b, a));
        let fall = -d.z;
        let flat = root(max(1.0 - fall * fall, 0.0));
        // How hard the line turns over its length: the curvature, split into
        // the part that bends it sideways and the part that bends it up.
        let d0 = unit(sub(at[mid], a));
        let d1 = unit(sub(b, at[mid]));
        let near = max(len(sub(at[mid], a)), 1e-6) * 0.5 + max(len(sub(b, at[mid])), 1e-6) * 0.5;
        let turn = mul(sub(d1, d0), 1.0 / max(near, 1e-6));
        let left = unit(cross(p3(0.0, 0.0, 1.0), d));
        let up = cross(d, left);
        let kl = dot(turn, left);
        let ku = dot(turn, up);
        let vv = v * v;
        // What the shell must give the rider, in the shell's own axes.
        let n0 = G * flat + ku * vv;
        let l0 = kl * vv;
        r.want[i] = limit(lean(l0, max(n0, 0.4)), -lim.bank, lim.bank);
        let (c, s) = (cos(bank[i]), sin(bank[i]));
        let nn = n0 * c + l0 * s;
        let ls = l0 * c - n0 * s;
        let force = root(nn * nn + ls * ls);
        // Where round the section the rider is carried, and how high that is.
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
        r.least = min(r.least, nn / G);
        let mut hurt = 0u8;
        if force / G > lim.force {
            hurt = 3;
        }
        if abs(ls) / G > lim.side {
            hurt = 4;
        }
        if v > lim.speed {
            hurt = 2;
        }
        if k.closed() {
            if phi > 2.35 || (phi > 1.6 && force < G * 0.25) {
                hurt = 7;
            }
        } else {
            if climb > wall - lim.board {
                hurt = 5;
            }
            if nn < lim.press * G {
                hurt = 6;
            }
        }
        if nn / G < lim.light {
            hurt = 6;
        }
        if i > 3 && i < brake && v < lim.stop {
            hurt = 1;
        }
        if hurt != 0 && bad == 0 {
            bad = hurt;
            r.at = i as f64 / (n - 1) as f64;
        }
        // Along the shell: gravity, friction, air and water. In the run
        // out the water is held much deeper on purpose, and ploughing
        // through it is what stops a rider: that is the brake, and it is
        // worth modelling, because without it a run out either has to be
        // absurdly long or the rider arrives at the steps still moving.
        let (mu_i, drag_i) = if i >= brake {
            (k.mu + 0.20, drag * 3.6)
        } else {
            (k.mu, drag)
        };
        let along = G * fall - mu_i * force - drag_i * vv;
        let next = vv + 2.0 * along * step;
        r.time += step / max(v, 0.6);
        v = root(max(next, 0.0));
        if v < 0.03 && i + 2 < n {
            v = 0.0;
        }
    }
    if bad != 0 {
        r.ok = false;
        r.fault = bad;
    }
    r.end = v;
    r
}

// ====================================================================
//  the plan: what shape is wanted
// ====================================================================

/// One move of a plan. The numbers are what is wanted; what the physics
/// allows at the speed of the moment is what is built.
#[derive(Clone, Copy, Debug)]
pub enum Move {
    /// A straight run of so many metres.
    Straight(f64),
    /// A helix: turns, radius in metres, and which hand (-1 or 1).
    Helix(f64, f64, f64),
    /// One bend: how far round in radians, radius, hand.
    Bend(f64, f64, f64),
    /// Two bends the other way about: how far round each, radius, first hand.
    Ess(f64, f64, f64),
    /// A steep straight of so many metres of fall at so steep a slope.
    Drop(f64, f64),
    /// A crest that unloads the rider: metres over the top.
    Crest(f64),
    /// A run uphill of so many metres of rise.
    Uphill(f64),
    /// Into a cone of so many metres across, and out again.
    Cone(f64),
    /// Into a bowl of so many metres across, so many times round.
    Round(f64, f64),
    /// Up a wall so many metres high and back down.
    Wall(f64),
    /// A flat run of so many metres: the brake, or a landing.
    Flat(f64),
}

impl Move {
    /// How long the move is along the flume, in metres, roughly.
    pub fn long(&self) -> f64 {
        match *self {
            Move::Straight(l) => l,
            Move::Helix(t, r, _) => t * TAU * r,
            Move::Bend(a, r, _) => abs(a) * r,
            Move::Ess(a, r, _) => 2.0 * abs(a) * r,
            Move::Drop(f, s) => f / max(s, 0.05),
            Move::Crest(l) => l,
            Move::Uphill(h) => h / 0.11,
            Move::Cone(d) => d * 1.9,
            Move::Round(d, t) => t * PI * d * 0.82,
            Move::Wall(h) => h * 3.2,
            Move::Flat(l) => l,
        }
    }
    /// How much the move turns the plan in plan view, in radians, signed.
    pub fn turn(&self) -> f64 {
        match *self {
            Move::Helix(t, _, h) => t * TAU * h,
            Move::Bend(a, _, h) => a * h,
            Move::Ess(_, _, _) => 0.0,
            Move::Round(_, t) => t * TAU,
            _ => 0.0,
        }
    }
}

/// A plan is a list of moves and the ground rules the line is laid under.
#[derive(Clone)]
pub struct Plan {
    pub moves: Vec<Move>,
    /// Furthest from and nearest to the middle of the site.
    pub room: f64,
    pub hold: f64,
    /// Half width and half depth of a hall, if the ride is in one.
    pub walls: Option<(f64, f64)>,
    /// Where the exit should land, if the park cares.
    pub aim: Option<V2>,
}

/// Draws a plan for a family: a shape somebody would want to ride, in the
/// vocabulary of moves, with its sizes taken from the family's own radii.
pub fn plan_for(k: &Kindly, f: Family, fall: f64, rng: &mut Rng) -> Vec<Move> {
    let hand = if rng.chance(0.5) { 1.0 } else { -1.0 };
    // A helix wants a radius a rider can take at the speed of that part of
    // the ride, and one the shell is really moulded in: the trade's curve
    // radii run 3.0, 4.25 and 6.0 m for a 1200 mm tube.
    let shelf = [3.0, 4.25, 6.0, 7.5, 9.0, 11.0, 14.0];
    // A helix must have room between one coil and the next: the drop over a
    // whole turn has to be more than two riders' envelopes. That sets the
    // smallest radius a helix of this family can be built in, and it is
    // usually bigger than the smallest bend the family can take.
    // The drop over one whole turn has to be more than the headroom between
    // one coil and the next, worked out at a slope well under the family's
    // own, because the march may run shallower than the family's middle.
    let coil = (k.stack() + 0.70) / (TAU * max(k.slope * 0.78, 0.025));
    let least_r = max(k.turn, coil);
    let pick = |rng: &mut Rng, least: f64| -> f64 {
        let mut best = shelf[shelf.len() - 1];
        for s in shelf.iter() {
            if *s >= least {
                best = *s;
                break;
            }
        }
        max(least, best * rng.range(0.92, 1.28))
    };
    let r1 = pick(rng, least_r);
    let r2 = pick(rng, least_r * 1.3);
    let mut v: Vec<Move> = Vec::new();
    match f {
        Family::Body | Family::Tube | Family::Lightline => {
            // Open flumes are not all the same shape, and jittering the
            // numbers of one shape does not make them different: it makes
            // the same slide over and over with a slightly longer straight.
            // Real ones fall into a handful of plans, and which plan is
            // used is mostly decided by the site. These are those plans.
            v.push(Move::Straight(rng.range(5.0, 13.0)));
            match rng.below(6) {
                // Round, down, round again: the common one.
                0 => {
                    v.push(Move::Helix(rng.range(1.4, 2.6), r1, hand));
                    v.push(Move::Straight(rng.range(8.0, 22.0)));
                    if rng.chance(0.65) {
                        v.push(Move::Ess(rng.range(0.7, 1.4), r2, -hand));
                    }
                    v.push(Move::Helix(rng.range(1.2, 2.4), r2,
                        if rng.chance(0.6) { -hand } else { hand }));
                }
                // One long corkscrew wrapped round the tower, which is what
                // you build when the site is barely wider than the tower.
                1 => {
                    v.push(Move::Helix(rng.range(3.0, 5.2), r1 * rng.range(0.80, 1.0), hand));
                    v.push(Move::Straight(rng.range(6.0, 16.0)));
                    if rng.chance(0.5) {
                        v.push(Move::Bend(rng.range(0.9, 2.2), r2, -hand));
                    }
                }
                // No helix at all: a run of S bends down a long thin site.
                2 => {
                    let n = 4 + rng.below(4);
                    let mut h = hand;
                    for _ in 0..n {
                        v.push(Move::Ess(rng.range(0.9, 1.9), r2 * rng.range(0.85, 1.25), h));
                        v.push(Move::Straight(rng.range(5.0, 13.0)));
                        h = -h;
                    }
                }
                // A switchback: down, half turn, back the other way, again.
                3 => {
                    let n = 2 + rng.below(3);
                    let mut h = hand;
                    for _ in 0..n {
                        v.push(Move::Bend(PI * rng.range(0.88, 1.12), r1 * rng.range(0.8, 1.1), h));
                        v.push(Move::Straight(rng.range(9.0, 20.0)));
                        h = -h;
                    }
                }
                // Wide at the top where the rider is slow, tight at the
                // bottom where the bank can hold them.
                4 => {
                    v.push(Move::Helix(rng.range(1.0, 1.8), r1 * rng.range(1.3, 1.8), hand));
                    v.push(Move::Straight(rng.range(10.0, 24.0)));
                    v.push(Move::Helix(rng.range(1.8, 3.4), r2 * rng.range(0.72, 0.92), hand));
                }
                // A helix, a long straight away from the tower, then a run
                // of alternating bends coming back to the pool.
                _ => {
                    v.push(Move::Helix(rng.range(1.2, 2.2), r1, hand));
                    v.push(Move::Straight(rng.range(14.0, 30.0)));
                    let n = 2 + rng.below(4);
                    let mut h = -hand;
                    for _ in 0..n {
                        v.push(Move::Bend(rng.range(0.9, 2.4), r2 * rng.range(0.85, 1.3), h));
                        v.push(Move::Straight(rng.range(4.0, 11.0)));
                        h = -h;
                    }
                }
            }
            v.push(Move::Straight(rng.range(6.0, 14.0)));
        }
        Family::Snake | Family::Through => {
            v.push(Move::Straight(rng.range(8.0, 16.0)));
            let n = 3 + rng.below(4);
            let mut h = hand;
            for i in 0..n {
                let r = if i % 2 == 0 { r1 } else { r2 };
                v.push(Move::Helix(rng.range(1.1, 2.3), r, h));
                v.push(Move::Straight(rng.range(7.0, 20.0)));
                if rng.chance(0.5) {
                    v.push(Move::Ess(rng.range(0.6, 1.3), r * 1.3, -h));
                }
                h = -h;
            }
            v.push(Move::Straight(rng.range(6.0, 12.0)));
        }
        Family::Aquarium => {
            v.push(Move::Straight(rng.range(7.0, 14.0)));
            v.push(Move::Helix(rng.range(1.3, 2.3), r1, hand));
            v.push(Move::Straight(rng.range(16.0, 30.0)));
            v.push(Move::Bend(rng.range(1.0, 2.2), r2, -hand));
            v.push(Move::Straight(rng.range(8.0, 16.0)));
        }
        Family::Racer | Family::Spiral => {
            // Lanes may not cross, so a racer turns together and gently, and
            // what it has instead of turns is a run of humps.
            v.push(Move::Straight(rng.range(5.0, 10.0)));
            let humps = 2 + rng.below(4);
            // The humps share out the drop that exists. Picking a height
            // for each of them and hoping is how a racer ends up digging
            // its way into the ground halfway along.
            let each = limit(fall * rng.range(0.62, 0.80) / humps as f64, 1.2, 4.2);
            for _ in 0..humps {
                v.push(Move::Drop(each * rng.range(0.82, 1.18), rng.range(0.20, 0.34)));
                v.push(Move::Straight(rng.range(4.0, 9.0)));
            }
            if rng.chance(0.5) {
                v.push(Move::Bend(rng.range(0.4, 1.1), pick(rng, k.turn), hand));
            }
            v.push(Move::Straight(rng.range(6.0, 12.0)));
            v.push(Move::Flat(rng.range(14.0, 26.0)));
        }
        Family::Speed => {
            v.push(Move::Straight(rng.range(2.5, 5.0)));
            v.push(Move::Drop(fall * rng.range(0.70, 0.88), rng.range(0.50, 0.80)));
            v.push(Move::Straight(rng.range(4.0, 9.0)));
            v.push(Move::Flat(max(20.0, fall * rng.range(1.5, 2.1))));
        }
        Family::Capsule => {
            v.push(Move::Drop(fall * rng.range(0.74, 0.92), rng.range(0.62, 0.95)));
            v.push(Move::Straight(rng.range(4.0, 10.0)));
            v.push(Move::Flat(max(20.0, fall * rng.range(1.5, 2.2))));
        }
        Family::Loop => {
            v.push(Move::Drop(fall * rng.range(0.55, 0.72), rng.range(0.55, 0.82)));
            v.push(Move::Wall(rng.range(4.5, 8.0)));
            v.push(Move::Straight(rng.range(5.0, 11.0)));
            v.push(Move::Flat(max(18.0, fall * rng.range(1.2, 1.8))));
        }
        Family::Tube2 | Family::Saucer => {
            v.push(Move::Straight(rng.range(7.0, 14.0)));
            v.push(Move::Helix(rng.range(1.0, 2.1), r1, hand));
            v.push(Move::Straight(rng.range(9.0, 20.0)));
            v.push(Move::Ess(rng.range(0.8, 1.6), r2, -hand));
            if rng.chance(0.55) {
                v.push(Move::Helix(rng.range(0.9, 1.8), r2, -hand));
            }
            v.push(Move::Straight(rng.range(7.0, 14.0)));
        }
        Family::Raft | Family::Wide => {
            v.push(Move::Straight(rng.range(8.0, 16.0)));
            v.push(Move::Bend(rng.range(1.0, 2.4), pick(rng, k.turn * 1.4), hand));
            v.push(Move::Straight(rng.range(10.0, 22.0)));
            if rng.chance(0.7) {
                v.push(Move::Ess(rng.range(0.9, 1.7), pick(rng, k.turn * 1.6), -hand));
            }
            if rng.chance(0.5) {
                v.push(Move::Helix(rng.range(0.9, 1.6), pick(rng, k.turn * 1.5), -hand));
            }
            v.push(Move::Straight(rng.range(8.0, 16.0)));
        }
        Family::Funnel => {
            v.push(Move::Straight(rng.range(7.0, 14.0)));
            v.push(Move::Bend(rng.range(0.8, 2.0), pick(rng, k.turn * 1.3), hand));
            v.push(Move::Straight(rng.range(8.0, 16.0)));
            v.push(Move::Cone(rng.range(15.0, 21.0)));
            v.push(Move::Straight(rng.range(9.0, 18.0)));
        }
        Family::Tantrum => {
            v.push(Move::Straight(rng.range(6.0, 12.0)));
            let n = 2 + rng.below(3);
            for _ in 0..n {
                v.push(Move::Cone(rng.range(7.0, 11.0)));
                v.push(Move::Straight(rng.range(5.0, 11.0)));
            }
            v.push(Move::Straight(rng.range(5.0, 10.0)));
        }
        Family::Bowl | Family::Dropout => {
            v.push(Move::Straight(rng.range(7.0, 14.0)));
            v.push(Move::Helix(rng.range(0.9, 1.8), r1, hand));
            v.push(Move::Straight(rng.range(7.0, 15.0)));
            v.push(Move::Round(rng.range(11.0, 17.0), rng.range(1.4, 2.6)));
            v.push(Move::Straight(rng.range(4.0, 10.0)));
        }
        Family::Boomerang | Family::Halfpipe => {
            v.push(Move::Straight(rng.range(7.0, 15.0)));
            if rng.chance(0.5) {
                v.push(Move::Bend(rng.range(0.7, 1.6), pick(rng, k.turn * 1.4), hand));
            }
            v.push(Move::Wall(rng.range(5.0, 9.0)));
            if matches!(f, Family::Boomerang) {
                v.push(Move::Wall(rng.range(4.0, 7.5)));
            }
            v.push(Move::Straight(rng.range(8.0, 16.0)));
        }
        Family::Constrictor => {
            v.push(Move::Straight(rng.range(6.0, 12.0)));
            let n = 2 + rng.below(3);
            let mut h = hand;
            for _ in 0..n {
                v.push(Move::Helix(rng.range(1.0, 2.0), r1, h));
                v.push(Move::Straight(rng.range(6.0, 13.0)));
                h = -h;
            }
            v.push(Move::Straight(rng.range(5.0, 11.0)));
        }
        Family::Coaster => {
            v.push(Move::Straight(rng.range(7.0, 13.0)));
            let n = 2 + rng.below(4);
            let mut h = hand;
            for _ in 0..n {
                v.push(Move::Drop(rng.range(3.0, 7.0), rng.range(0.22, 0.42)));
                v.push(Move::Uphill(rng.range(1.6, 4.2)));
                v.push(Move::Helix(rng.range(0.8, 1.7), r1, h));
                h = -h;
            }
            v.push(Move::Straight(rng.range(6.0, 13.0)));
        }
        Family::Zerog => {
            v.push(Move::Straight(rng.range(6.0, 12.0)));
            v.push(Move::Helix(rng.range(1.0, 2.0), r1, hand));
            v.push(Move::Drop(rng.range(5.0, 11.0), rng.range(0.30, 0.52)));
            v.push(Move::Crest(rng.range(5.0, 10.0)));
            v.push(Move::Straight(rng.range(7.0, 15.0)));
            if rng.chance(0.5) {
                v.push(Move::Helix(rng.range(0.9, 1.7), r2, -hand));
            }
            v.push(Move::Straight(rng.range(6.0, 12.0)));
        }
        Family::Rock => {
            v.push(Move::Straight(rng.range(5.0, 11.0)));
            v.push(Move::Ess(rng.range(0.6, 1.4), pick(rng, k.turn), hand));
            v.push(Move::Straight(rng.range(7.0, 16.0)));
            if rng.chance(0.5) {
                v.push(Move::Bend(rng.range(0.6, 1.5), pick(rng, k.turn * 1.2), -hand));
            }
            v.push(Move::Straight(rng.range(5.0, 12.0)));
        }
        Family::Toddler => {
            v.push(Move::Straight(rng.range(2.0, 4.0)));
            if rng.chance(0.4) {
                v.push(Move::Drop(rng.range(0.5, 1.1), rng.range(0.22, 0.38)));
            }
            v.push(Move::Straight(rng.range(2.0, 5.0)));
        }
        Family::Plunge => {
            v.push(Move::Straight(rng.range(2.0, 5.0)));
            v.push(Move::Drop(fall * rng.range(0.6, 0.85), rng.range(0.34, 0.56)));
            v.push(Move::Straight(rng.range(2.5, 6.0)));
        }
    }
    fit(&mut v, k, fall, rng);
    v
}

/// Cuts the plan to the drop there really is. A flume that falls at its own
/// slope covers so much ground for so much height, and a plan longer than
/// that would run out of height half way through a helix and wind the rest
/// of its coils into itself. So every move is scaled, and a plan that is
/// still too long has its moves dropped from the middle, where a ride can
/// lose one and still read as itself.
pub fn fit(v: &mut Vec<Move>, k: &Kindly, fall: f64, rng: &mut Rng) {
    let slope = lerp(k.slope, k.slope_top, 0.45);
    let want = limit(fall / max(slope, 0.02), k.long.0, k.long.1) * rng.range(0.92, 1.06);
    let mut total: f64 = 0.0;
    for q in v.iter() {
        total += q.long();
    }
    if total < 1.0 {
        return;
    }
    // Throw whole moves away until what is left can be scaled without
    // stretching it out of shape. The straights go first, longest first: a
    // flume that has lost twenty metres of straight has lost twenty metres,
    // while a flume that has lost a helix has lost the reason anybody
    // climbed the stairs for it. Only when there is no straight left to
    // give does a turn go, and then one from the middle.
    while v.len() > 3 && total > want * 1.45 {
        let mut cut = v.len();
        let mut longest = 3.0;
        for i in 0..v.len() {
            if let Move::Straight(l) = v[i] {
                if l > longest {
                    longest = l;
                    cut = i;
                }
            }
        }
        if cut == v.len() {
            if total <= want * 1.9 {
                break;
            }
            cut = 1 + rng.below(v.len() - 2);
        }
        total -= v[cut].long();
        v.remove(cut);
    }
    // The straights give way before the turns do: a flume that has lost a
    // coil has lost its shape, one that has lost ten metres of straight has
    // only lost ten metres.
    let f = limit(want / total, 0.40, 2.2);
    let fs = limit(f * f * 1.15, 0.22, 2.6);
    let ft = limit(root(f) * 0.96, 0.52, 1.7);
    for q in v.iter_mut() {
        *q = match *q {
            Move::Straight(l) => Move::Straight(max(l * fs, 2.5)),
            Move::Helix(t, r, h) => Move::Helix(max(t * ft, 0.6), r, h),
            Move::Bend(a, r, h) => Move::Bend(limit(a * ft, 0.3, 3.4), r, h),
            Move::Ess(a, r, h) => Move::Ess(limit(a * ft, 0.3, 2.2), r, h),
            Move::Drop(d, sl) => Move::Drop(min(d * f, fall * 0.92), sl),
            Move::Crest(l) => Move::Crest(l * ft),
            Move::Uphill(h) => Move::Uphill(min(h * f, fall * 0.3)),
            Move::Cone(d) => Move::Cone(d),
            Move::Round(d, t) => Move::Round(d, max(t * ft, 0.8)),
            Move::Wall(h) => Move::Wall(h),
            Move::Flat(l) => Move::Flat(l),
        };
    }
}

// ====================================================================
//  the line, built forward
// ====================================================================

/// What a move asks of the line at the point the march has reached.
struct Want {
    /// The curvature wanted in plan, in one over metres, signed.
    bend: f64,
    /// The slope wanted, as a share, or none to let the speed decide.
    slope: Option<f64>,
    /// How much the line should climb instead of fall.
    rise: f64,
    /// Is the move over?
    done: bool,
}

/// Builds the centreline forward under the rider's limits. At every step the
/// bend is clamped to what the speed allows, eased in over a few metres so
/// that no shell is kinked, and the slope is picked from the window between
/// stalling the light rider and running the heavy rider past the limit.
pub fn march(
    from: V3, head: f64, end_z: f64, k: &Kindly, lim: &Lim,
    plan: &Plan, step: f64, sight: Option<&dyn Fn(V3) -> bool>, rng: &mut Rng,
) -> (Vec<V3>, Vec<f64>, Vec<usize>) {
    let mass_l = LIGHT.mass * k.riders + k.craft;
    let mass_h = HEAVY.mass * k.riders + k.craft;
    let drag_l = k.drag * k.riders.min_one() / mass_l;
    let drag_h = k.drag * k.riders.min_one() / mass_h;
    let cap = lim.speed * 0.90;
    let floor = lim.stop * 1.9;
    let tail = match k.ending {
        Ending::Trough => max(1.8 * (from.z - end_z), 14.0),
        Ending::Freefall => 3.0,
        _ => 4.0 + 3.2 * k.rad,
    };
    let mut at = from;
    let mut a = head;
    let mut out = vec![at];
    let mut bank = vec![0.0];
    let mut mark = vec![0usize];
    let mut vh: f64 = 1.2;
    let mut vl: f64 = 1.2;
    let mut c: f64 = 0.0;
    let mut s: f64 = k.slope * 0.8;
    let mut gone = 0.0;
    let mut which = 0usize;
    let mut done_in_move = 0.0;
    let mut tailing = -1.0;
    // How fast the bend may come on: a shell is bent, not kinked. A metre of
    // flume may add this much curvature, which is what makes the entry to a
    // bend bearable and is why a real one has a clothoid in it.
    let dc = step / max(5.5 * k.rad + 2.0, 3.0) / max(k.turn, 1.0) * 2.4;
    let ds = 0.040 * step;
    let most = k.long.1 * 1.25;
    loop {
        let flat = root(max(1.0 - s * s, 0.0));
        let vh2 = vh * vh;
        // --- how hard the line may bend here --------------------------
        let roof = lim.force * G;
        let hold = G * flat;
        let by_force = root(max(roof * roof - hold * hold, 0.0)) / max(flat * vh2, 1e-6);
        // What the bank cannot take, the rider takes sideways.
        let by_bank = (G * sin(lim.bank) + lim.side * G * cos(lim.bank)) / max(vh2, 1e-6);
        // Whatever bank is chosen suits one speed. What is left over for
        // the riders who are not at that speed is the spread times the
        // curvature, and that is sideways force on them.
        let spread = abs(vh2 - vl * vl) * 0.5;
        let by_spread = lim.side * G / max(flat * spread, 1e-6);
        // An open shell only leans so far. Past that the bank simply is
        // not there, and asking the turn for more than the real bank can
        // hold is asking the rider to hold themselves in.
        let roll = if k.closed() { lim.bank } else { min(lim.bank, k.open - PI * 0.5 + 0.18) };
        let by_roll = sin(roll) / max(cos(roll), 0.2) * G / max((vh2 + vl * vl) * 0.5, 1e-6);
        let c_max = min(min(min(by_force, by_bank), min(by_spread, by_roll)), 1.0 / k.turn) * 0.92;
        // --- what the move wants --------------------------------------
        let w = ask(plan, which, done_in_move, k, c_max, gone, rng);
        if w.done {
            which += 1;
            done_in_move = 0.0;
            if which >= plan.moves.len() && tailing < 0.0 {
                tailing = 0.0;
            }
        }
        let mut want = w.bend;
        // --- and what the site wants ----------------------------------
        let r = root(at.x * at.x + at.y * at.y);
        let aim_now = match plan.aim {
            Some(q) if tailing >= 0.0 => Some(q),
            _ => None,
        };
        let steer = if let Some(q) = aim_now {
            Some(angle(q.y - at.y, q.x - at.x))
        } else if r > plan.room {
            Some(angle(-at.y, -at.x))
        } else if r < plan.hold {
            Some(angle(at.y, at.x))
        } else if let Some((hw, hd)) = plan.walls {
            if abs(at.x) > hw - 2.0 || abs(at.y) > hd - 2.0 {
                Some(angle(-at.y, -at.x))
            } else {
                None
            }
        } else {
            None
        };
        // --- and what stands in the way --------------------------------
        // In a building the line looks a few metres ahead. Where it would
        // meet steel, a wall, the roof or itself, it takes the nearest
        // heading that is open, as whoever lays it out would do.
        let mut dodge: Option<f64> = None;
        if let Some(open) = sight {
            let gap = k.stack() + step * 0.5;
            let past = out.len().saturating_sub((9.0 / step) as usize);
            let see = |h: f64| -> f64 {
                let mut far = 0.0;
                for i in 1..6 {
                    let d = i as f64 * 1.5;
                    let q = p3(at.x + cos(h) * d, at.y + sin(h) * d, at.z - s * d);
                    if !open(q) || out[..past].iter().any(|o| len(sub(*o, q)) < gap) {
                        break;
                    }
                    far = d;
                }
                far
            };
            if gone > 2.5 && see(a) < 7.4 {
                let hand = if c < 0.0 { -1.0 } else { 1.0 };
                let mut most = -1.0e9;
                for turn in [0.0, 0.3, 0.6, 0.95, 1.35, 1.8, 2.4] {
                    for side in [hand, -hand] {
                        let q = see(a + side * turn) - turn * 1.1 - if side == hand { 0.0 } else { 0.9 };
                        if q > most {
                            most = q;
                            dodge = Some(a + side * turn);
                        }
                    }
                }
            }
        }
        let steer = if dodge.is_some() { dodge } else { steer };
        if tailing >= 0.0 {
            // The last stretch runs out straight: a flume that is still
            // turning as it reaches the water cannot be climbed out of, and
            // a helix that goes on after the height is gone winds into
            // itself.
            want = want * 0.12;
        }
        if let Some(to) = steer {
            let mut d = to - a;
            while d > PI {
                d -= TAU;
            }
            while d < -PI {
                d += TAU;
            }
            let push = if dodge.is_some() { 1.0 } else if aim_now.is_some() { 0.9 } else { 0.7 };
            want = lerp(want, limit(d * if dodge.is_some() { 1.6 } else { 0.40 }, -1.0, 1.0) * c_max, push);
        }
        c = limit(limit(want, -c_max, c_max), c - dc, c + dc);
        // --- the slope ------------------------------------------------
        let force_h = root(hold * hold + (c * flat * vh2) * (c * flat * vh2));
        let vl2 = vl * vl;
        let force_l = root(hold * hold + (c * flat * vl2) * (c * flat * vl2));
        // The slope is not nudged towards the right speed, it is solved for
        // it. Over one step the speed goes v2 -> v2 + 2(g s - mu a - c v2)s,
        // so the slope that lands the heavy rider exactly on the ceiling at
        // the end of this step is known, and so is the one that lands the
        // light rider exactly on the floor. Those two are the window. A
        // controller that only leans against the error overshoots, and an
        // overshoot of half a metre a second is the difference between a
        // line that is legal and one that is thrown away.
        //
        // The speed is brought to where it should be over a few metres, not
        // over one. Asking for it in a single step fights the rate the
        // slope is allowed to change at, and the slope then saws up and
        // down from step to step. A saw is a vertical curvature, a vertical
        // curvature is force on the rider, and that is enough to throw away
        // every line the search makes.
        let reach = 4.0 * step;
        // Steep enough that the light rider is still moving at the far end.
        let need = (floor * floor * 1.3 - vl2) / (2.0 * reach);
        let lo = (k.mu * force_l + drag_l * vl2 + limit(need, -2.2, 5.0)) / G;
        // Shallow enough that the heavy rider has not passed the ceiling.
        let head = (cap * cap - vh2) / (2.0 * reach);
        let hi = (k.mu * force_h + drag_h * vh2 + limit(head, -5.0, 2.4)) / G;
        let mut want_s = match w.slope {
            Some(q) => max(q, min(lo, hi)),
            None => lerp(min(lo, hi), max(lo, hi), 0.55),
        };
        if w.rise > 0.0 {
            // Uphill: only as far up as the speed in hand will carry it. A
            // rider's speed is a height: v squared over twice g is how far
            // they can climb before they stop, and the light one is the one
            // who has to make it. Half of what is left is taken in any one
            // step, and a reserve is kept so nobody arrives at the top of a
            // wave wall at walking pace and slides back down it.
            let spare = (vl2 - floor * floor * 1.35) / (2.0 * G);
            let rate = max(spare, 0.0) * 0.5 / max(step, 0.1);
            want_s = -min(w.rise, rate);
        }
        if tailing >= 0.0 {
            want_s = min(want_s, if matches!(k.ending, Ending::Trough) { 0.028 } else { 0.055 });
        }
        // The family's own band is the ceiling, not a suggestion. A 1200 mm
        // open flume is built at nine to thirteen per cent, and a line that
        // runs at twenty is not that slide any more: it is a different type
        // under the standard, it arrives too fast, and it will not match the
        // real slide it is laid beside. Only a move that asks for a steep
        // straight, which is what a speed slide is made of, may go past it.
        let roof_s = max(k.slope_top * 1.12, w.slope.unwrap_or(0.0));
        // Bending the line upwards costs force just as bending it sideways
        // does: a flume that flattens out under a rider presses them into
        // the shell, and if it is turning at the same time the two add. So
        // the rate the slope may change at is itself limited by the force
        // that is left after gravity, and then the bend is cut back to what
        // is left after that. Leaving this out is what makes a line that
        // looks perfectly reasonable throw 2.8 g at the bottom of a helix.
        let spare_up = max(lim.force * G * 0.92 - G * flat, 0.5);
        let ds_now = min(ds, spare_up / max(vh2, 1.0) * step);
        let s_was = s;
        let want_s = lerp(s, want_s, 0.40);
        s = limit(limit(want_s, -0.16, roof_s), s - ds_now * 1.8, s + ds_now);
        let kv = (s - s_was) / step;
        let flat_now = root(max(1.0 - s * s, 0.0));
        // Flattening out is a dip and presses the rider into the shell;
        // steepening is a crest and lifts them off it. Both are real, so
        // take the sign rather than the size: charging for a crest as if
        // it were a dip throws away capacity the line actually has. A
        // floor is kept under it so that a crest can never be read as
        // free room to turn as hard as one likes.
        let lift = -kv * vh2 / max(flat_now, 0.3);
        let n_need = max(G * flat_now + lift, 0.35 * G);
        let roof_f = lim.force * G * 0.94;
        let room = root(max(roof_f * roof_f - n_need * n_need, 0.0));
        c = limit(c, -room / max(flat_now * vh2, 1e-6), room / max(flat_now * vh2, 1e-6));
        // --- forward ---------------------------------------------------
        let flat = root(max(1.0 - s * s, 0.0));
        a += c * step;
        // A flume cannot be built below the ground it stands on. If the
        // plan asks for more drop than there is, the line runs out level
        // instead of digging, and the search then rejects it for being the
        // wrong length rather than for being underground, which is both
        // true and a far more useful thing to be told.
        let down = min(s * step, max(at.z - end_z, 0.0));
        at = p3(at.x + flat * cos(a) * step, at.y + flat * sin(a) * step, at.z - down);
        if down < s * step - 1e-9 {
            s = 0.0;
        }
        // Bank for a rider between the two. Banking for the heavy one
        // throws the light one up the inside wall, and banking for the
        // light one throws the heavy one up the outside, so the middle is
        // the only choice that serves both, and the gap between them is
        // what the sideways limit is really about.
        let vm2 = (vh2 + vl2) * 0.5;
        bank.push(limit(lean(c * flat * vm2, max(G * flat, 0.4)), -lim.bank, lim.bank));
        out.push(at);
        mark.push(few(which, plan.moves.len().max(1) - 1));
        gone += step;
        done_in_move += step;
        vh = root(max(vh2 + 2.0 * (G * s - k.mu * force_h - drag_h * vh2) * step, 0.0));
        vl = root(max(vl2 + 2.0 * (G * s - k.mu * force_l - drag_l * vl2) * step, 0.0));
        if tailing >= 0.0 {
            tailing += step;
            if tailing > tail {
                break;
            }
        } else if at.z <= end_z || gone > most {
            tailing = 0.0;
        }
        if gone > most + tail + 6.0 * step {
            break;
        }
    }
    // The bank is eased along the line: a shell cannot twist from one
    // segment to the next.
    // A shell is bent, not kinked, so the bank is smoothed along it. But
    // smoothing drags the bank away from what a sharp entry asks for, and
    // every radian of that gap lands on the rider sideways: the sideways
    // force is the whole force times the sine of the gap. So the smoothed
    // bank is clamped back to within half a radian of the need.
    let asked = bank.clone();
    for _ in 0..4 {
        let was = bank.clone();
        for i in 1..bank.len() - 1 {
            bank[i] = (was[i - 1] + 2.0 * was[i] + was[i + 1]) / 4.0;
        }
    }
    for i in 0..bank.len() {
        bank[i] = limit(bank[i], asked[i] - 0.45, asked[i] + 0.45);
    }
    if k.closed() {
        for b in bank.iter_mut() {
            *b *= 0.80;
        }
    }
    (out, bank, mark)
}

/// What the move at `which` asks for, `done` metres into it.
fn ask(plan: &Plan, which: usize, done: f64, k: &Kindly, c_max: f64, _gone: f64, _rng: &mut Rng) -> Want {
    if which >= plan.moves.len() {
        return Want { bend: 0.0, slope: None, rise: 0.0, done: false };
    }
    let mv = plan.moves[which];
    let long = mv.long();
    let over = done >= long;
    match mv {
        Move::Straight(_) | Move::Flat(_) => Want {
            bend: 0.0,
            slope: if matches!(mv, Move::Flat(_)) { Some(0.012) } else { None },
            rise: 0.0,
            done: over,
        },
        Move::Helix(_, r, h) => Want { bend: min(1.0 / r, c_max) * h, slope: None, rise: 0.0, done: over },
        Move::Bend(_, r, h) => Want { bend: min(1.0 / r, c_max) * h, slope: None, rise: 0.0, done: over },
        Move::Ess(_, r, h) => {
            let hand = if done < long * 0.5 { h } else { -h };
            Want { bend: min(1.0 / r, c_max) * hand, slope: None, rise: 0.0, done: over }
        }
        Move::Drop(_, sl) => Want { bend: 0.0, slope: Some(sl), rise: 0.0, done: over },
        Move::Crest(_) => {
            // Over the top: the line rounds off so the rider is light for a
            // moment, then falls away under them.
            let t = limit(done / max(long, 1.0), 0.0, 1.0);
            Want { bend: 0.0, slope: Some(lerp(0.02, 0.44, smooth(t))), rise: 0.0, done: over }
        }
        Move::Uphill(h) => Want { bend: 0.0, slope: None, rise: h / max(long, 1.0), done: over },
        Move::Cone(d) => {
            // The cone: in at the bottom, up the far wall, back down, out.
            // What the line does is swing hard one way and back.
            let t = limit(done / max(long, 1.0), 0.0, 1.0);
            let r = max(d * 0.42, k.turn);
            let hand = if t < 0.5 { 1.0 } else { -1.0 };
            let ease = sin(limit(t * 2.0, 0.0, 1.0) * PI).max_at(0.35);
            Want { bend: min(1.0 / r, c_max) * hand * ease, slope: None, rise: 0.0, done: over }
        }
        Move::Round(d, _) => {
            let r = max(d * 0.46, k.turn);
            Want { bend: min(1.0 / r, c_max), slope: None, rise: 0.0, done: over }
        }
        Move::Wall(h) => {
            // Up the wall: a hard swing one way, the slope dying away as it
            // climbs, then back.
            let t = limit(done / max(long, 1.0), 0.0, 1.0);
            let r = max(h * 0.75, k.turn);
            let hand = if t < 0.5 { 1.0 } else { -1.0 };
            let up = if t < 0.4 { 0.0 } else if t < 0.6 { (t - 0.4) * 2.0 } else { 0.0 };
            Want {
                bend: min(1.0 / r, c_max) * hand * sin(limit(t * 2.0, 0.0, 1.0) * PI).max_at(0.4),
                slope: None,
                rise: up * h * 0.14,
                done: over,
            }
        }
    }
}

trait MaxAt {
    fn max_at(self, f: f64) -> f64;
}
impl MaxAt for f64 {
    fn max_at(self, f: f64) -> f64 {
        max(abs(self), f)
    }
}

// ====================================================================
//  what a park asks for, and what it gets back
// ====================================================================

/// What a park asks of this file for one ride.
pub struct Ask<'a> {
    pub family: Family,
    /// The lip of the start tub, in world co-ordinates.
    pub from: V3,
    /// Which way the flume leaves the platform, in radians.
    pub head: f64,
    /// The deck at the foot of it.
    pub ground: f64,
    /// How far out from the middle of the site the line may reach.
    pub room: f64,
    /// How near the middle it may come: the stair tower stands there.
    pub hold: f64,
    /// Half width and half depth of a hall, if the ride is in one.
    pub walls: Option<(f64, f64)>,
    /// Where the exit should land, if the park cares.
    pub aim: Option<V2>,
    /// How many lanes; 0 lets the family choose.
    pub lanes: usize,
    /// Slides that stand already and have room beside them at the end.
    pub docks: Vec<weave::Dock>,
    /// Whether the landing may stand on a place, if somebody minds.
    pub land: Option<&'a dyn Fn(V2) -> bool>,
    /// Places on the floor where it may come out, which way, and how many
    /// metres it comes in straight.
    pub pads: Vec<(V2, f64, f64)>,
    /// How far a point lies inside the hall at a height, and how far in its
    /// middle is.
    pub field: Option<&'a dyn Fn(V2, f64) -> f64>,
    pub deep: f64,
    /// In a narrow hall: the line looks ahead.
    pub tight: bool,
}

/// A ride: the line, what the riders do on it, and what it needs.
#[derive(Clone)]
pub struct Ride {
    pub kind: Family,
    pub name: String,
    pub at: Vec<V3>,
    pub bank: Vec<f64>,
    /// Which move of the plan each point belongs to.
    pub mark: Vec<usize>,
    pub step: f64,
    pub lanes: usize,
    /// Width over all the lanes together.
    pub gauge: f64,
    pub light: Run,
    pub heavy: Run,
    pub plan: Vec<Move>,
    /// From which point the rider is meant to be slowing down.
    pub brake: usize,
    /// How far round the line turns in all, in radians.
    pub turned: f64,
    /// How many times it changes which way it turns.
    pub swaps: usize,
    /// How many separate falls of more than two metres.
    pub drops: usize,
    pub score: f64,
    /// The cones, walls and bowls in it, and how many loops it has.
    pub big: Vec<weave::Big>,
    pub loops: usize,
    /// How many times it passes over or under another slide.
    pub passes: usize,
    /// It comes out beside another slide, into the same water.
    pub dock: Option<(usize, f64)>,
}

impl Ride {
    pub fn long(&self) -> f64 {
        (self.at.len() - 1) as f64 * self.step
    }
    pub fn fall(&self) -> f64 {
        self.at[0].z - self.at[self.at.len() - 1].z
    }
    pub fn slope(&self) -> f64 {
        self.fall() / max(self.long(), 1.0)
    }
    pub fn end(&self) -> V3 {
        self.at[self.at.len() - 1]
    }
    /// Which way the flume points where it ends.
    pub fn out(&self) -> f64 {
        let n = self.at.len();
        angle(self.at[n - 1].y - self.at[n - 3].y, self.at[n - 1].x - self.at[n - 3].x)
    }
    /// Takes the air over its landing, along the way it runs out and not in a
    /// box square to the compass, which would take twice as much.
    pub fn take_landing(&self, claim: &mut Claim, base: f64) {
        let k = kindly(self.kind);
        let (e, a) = (self.end(), self.out());
        let long = if matches!(k.ending, Ending::Trough) { 4.0 } else { k.splash().1 + 3.0 } + 1.0;
        let w = max(self.gauge * 0.5, k.wide() * 0.8) + 1.9;
        for i in 0..=((long + 1.0) / 0.6) as usize {
            for j in 0..=(2.0 * w / 0.6) as usize {
                let (u, o) = (i as f64 * 0.6 - 1.0, j as f64 * 0.6 - w);
                let q = p2(e.x + u * cos(a) - o * sin(a), e.y + u * sin(a) + o * cos(a));
                claim.block(p3(q.x, q.y, base), p3(q.x, q.y, base + 2.6), crate::slides::LANDING);
            }
        }
    }
    /// The rectangle in plan the landing needs kept clear.
    pub fn room(&self) -> [f64; 4] {
        room_for(self.kind, self.end(), self.out())
    }
}

/// The same for a line that ends at `e` and points along `a`.
fn room_for(kind: Family, e: V3, a: f64) -> [f64; 4] {
        let k = kindly(kind);
        let (deep, long) = k.splash();
        let _ = deep;
        let reach = match k.ending {
            Ending::Trough => 4.0,
            _ => long + 3.0,
        };
        let w = k.wide() * 1.6 + 3.2;
        let far = p2(e.x + cos(a) * reach, e.y + sin(a) * reach);
        [min(e.x, far.x) - w, min(e.y, far.y) - w, max(e.x, far.x) + w, max(e.y, far.y) + w]
}

/// Litres a second the ride takes, over all its lanes.
pub fn flow(r: &Ride) -> f64 {
    kindly(r.kind).flow * r.lanes as f64
}

/// Riders an hour, at the dispatch this family is run at.
pub fn capacity(r: &Ride) -> f64 {
    let k = kindly(r.kind);
    // The dispatch may not be quicker than the ride lets one rider get clear
    // of the next: a rider is sent when the one before has left the flume.
    let gap = max(k.gap, r.heavy.time * 0.42);
    3600.0 / gap * k.riders * r.lanes as f64
}

/// The rectangle the exit needs. For the park, so it keeps its deck and its
/// swimmers off it.
pub fn exit_room(r: &Ride) -> [f64; 4] {
    r.room()
}

/// Why tries were thrown away, so the search can say what it is short of.
#[derive(Clone, Default)]
pub struct Tally {
    /// What a threaded search came to when it came to nothing.
    pub words: Vec<String>,
    pub tried: usize,
    /// 0 drop wrong, 1 too short or long, 2 clash with something else,
    /// 3 crosses itself, 4 off the ground, 5 to 12 the rider faults, and
    /// 13 arriving at the steps out of the run out still moving.
    pub lost: [usize; 14],
    /// The nearest miss: the worst numbers of a line that was thrown away,
    /// and how far down it they happened, so the search can say not only
    /// that it failed but by how much.
    pub near_force: f64,
    pub near_speed: f64,
    pub near_side: f64,
    pub near_at: f64,
    pub near_long: f64,
}

impl Tally {
    /// What the nearest miss looked like, in words.
    /// What the lines were lost to, in words.
    pub fn losses(&self) -> String {
        let mut said = Vec::new();
        for i in 0..14 {
            if self.lost[i] > 0 {
                said.push(format!("{} {}", self.lost[i], why(i)));
            }
        }
        said.join(", ")
    }
    pub fn miss(&self) -> String {
        format!("nearest miss: {} g, {} m/s, {} g sideways, {} of the way down a line of {} m",
            (self.near_force * 100.0).floor() / 100.0,
            (self.near_speed * 10.0).floor() / 10.0,
            (self.near_side * 100.0).floor() / 100.0,
            (self.near_at * 100.0).floor() / 100.0,
            self.near_long as i64)
    }
}

pub fn why(i: usize) -> &'static str {
    match i {
        0 => "the drop does not suit the family",
        1 => "too short or too long",
        2 => "it runs into something else",
        3 => "it runs into itself",
        4 => "it goes under the ground",
        13 => "still moving too fast at the steps out of the run out",
        _ => fault_name((i - 5) as u8),
    }
}

/// Searches for a line for one ride. Draws nothing.
pub fn design(ask: &Ask, claim: &Claim, who: u16, rng: &mut Rng, tries: usize) -> (Option<Ride>, Tally) {
    let mut k = kindly(ask.family);
    // In a building a line is threaded between what stands there already.
    let threads = ask.walls.is_some() && (claim.exact || tries == 0);
    if threads {
        k.turn = min(k.turn, 9.0);
        // In a high hall they are all built as Type 4 of EN 1069-1, whose
        // slope is 13 to 20 percent.
        k.slope_top = max(k.slope_top, 0.18);
    }
    let lim = loosen(&k);
    let step = if k.rad > 1.0 { 1.3 } else { 1.0 };
    // How many lanes side by side decides how much room the line needs, so
    // when it is threaded that is settled first. Two or three tubes wound
    // together as one bundle are built as well as racers.
    let bundle = if !threads {
        0
    } else if ask.lanes > 0 {
        few(many(ask.lanes, k.lanes.0), k.lanes.1)
    } else if k.lanes.1 > k.lanes.0 {
        k.lanes.0 + rng.below(few(k.lanes.1, 6) - k.lanes.0 + 1)
    } else if k.rad < 0.7 && !matches!(ask.family, Family::Loop | Family::Zerog | Family::Dropout | Family::Constrictor) && rng.chance(0.3) {
        2 + rng.below(2)
    } else {
        1
    };
    let half = max(k.wide() * bundle as f64 + 0.10 * (bundle as f64 - 1.0), k.wide()) * 0.5;
    let env = max(k.envelope(), if bundle > 1 { half + 0.12 } else { 0.0 }) + lim.clear;
    let mut best: Option<Ride> = None;
    let mut t = Tally::default();
    let end_z = ask.ground
        + match k.ending {
            Ending::Trough => 0.30,
            Ending::Freefall => 3.2,
            _ => 1.15,
        };
    let drop = ask.from.z - end_z;
    if drop < k.fall.0 * 0.70 || drop > k.fall.1 * if threads { 4.0 } else { 1.8 } {
        t.lost[0] += 1;
        return (None, t);
    }
    let mut good = 0;
    let near0 = ask.hold + k.wide();
    let open = |q: V3| len(p3(q.x - ask.from.x, q.y - ask.from.y, 0.0)) < near0 || claim.free(q, env, who);
    let list = if threads {
        let c = weave::Course { k, lim, step, end_z, floor: ask.ground, half, open: &open, claim, who, why: std::cell::Cell::new([0; 8]), hits: std::cell::RefCell::new(Vec::new()), docks: &ask.docks, pads: &ask.pads, field: ask.field, deep: ask.deep, tight: ask.tight };
        weave::thread(&c, ask.family, ask.from, ask.head, &mut t.words, rng)
    } else {
        Vec::new()
    };
    if threads && list.is_empty() {
        t.tried += 1;
        t.lost[2] += 1;
    }
    for go in 0..if threads { list.len() } else { tries } {
        if good >= if threads { 1 } else { 10 } {
            break;
        }
        t.tried += 1;
        let (at, bank, mark, moves) = if threads {
            (list[go].at.clone(), list[go].bank.clone(), list[go].mark.clone(), Vec::new())
        } else {
            let plan = Plan {
                moves: plan_for(&k, ask.family, drop, rng),
                room: ask.room,
                hold: ask.hold,
                walls: ask.walls,
                aim: ask.aim,
            };
            let (at, bank, mark) = march(ask.from, ask.head, end_z, &k, &lim, &plan, step, None, rng);
            (at, bank, mark, plan.moves)
        };
        if at.len() < 10 {
            t.lost[1] += 1;
            continue;
        }
        let long = (at.len() - 1) as f64 * step;
        // The longest slide there is runs for 1,111 m (Penang). What limits
        // one here is its height; the family's own length is for a slide
        // that stands alone.
        if long < k.long.0 * 0.7 || long > if threads { 1111.0 } else { k.long.1 * 1.45 } {
            t.lost[1] += 1;
            continue;
        }
        let brake = match k.ending {
            Ending::Trough => {
                let back = max(1.8 * if threads { min(drop, 15.0) } else { drop }, 14.0) / step;
                max(4.0, at.len() as f64 - back) as usize
            }
            // A rider about to drop into deep water is not judged on the
            // last few metres: slowing there is the point, not a fault.
            _ => max(4.0, at.len() as f64 - 4.0) as usize,
        };
        let light = ride_down(&at, &bank, step, &k, &LIGHT, &lim, brake);
        let heavy = ride_down(&at, &bank, step, &k, &HEAVY, &lim, brake);
        if !light.ok || !heavy.ok {
            let bad = if !heavy.ok { heavy.fault } else { light.fault };
            t.lost[5 + few(bad as usize, 7)] += 1;
            let worse = if !heavy.ok { &heavy } else { &light };
            if worse.peak > t.near_force {
                t.near_force = worse.peak;
                t.near_speed = worse.top;
                t.near_side = worse.peak_side;
                t.near_at = worse.at;
                t.near_long = long;
            }
            continue;
        }
        if matches!(k.ending, Ending::Trough) && heavy.end > 3.2 {
            t.lost[13] += 1;
            continue;
        }
        // On the ground, and clear of everything already standing.
        claim.dock.set(threads && list[go].dock.is_some());
        let mut clash = 0u8;
        let near = ask.hold + k.wide();
        for q in at.iter() {
            if q.z < ask.ground - 0.05 {
                clash = 4;
                break;
            }
            if len(p3(q.x - ask.from.x, q.y - ask.from.y, 0.0)) < near {
                continue;
            }
            if !claim.free(*q, env, who) {
                clash = 2;
                break;
            }
        }
        if clash == 0 && ask.walls.is_some() && at.len() > 2 {
            // Where it lets the rider out there has to be floor for the pool.
            let (e, b) = (at[at.len() - 1], at[at.len() - 2]);
            let d = max(len(p3(e.x - b.x, e.y - b.y, 0.0)), 1e-6);
            for i in 1..4 {
                let q = p3(e.x + (e.x - b.x) / d * 2.2 * i as f64, e.y + (e.y - b.y) / d * 2.2 * i as f64, ask.ground + 1.0);
                if !claim.free(q, 1.6, who) {
                    clash = 2;
                }
            }
        }
        claim.dock.set(false);
        if let (Some(dry), 0) = (ask.land, clash) {
            // The pool at its end has to lie on open deck, all four corners.
            if !(threads && list[go].dock.is_some()) {
                let e = at[at.len() - 1];
                let a = angle(e.y - at[at.len() - 3].y, e.x - at[at.len() - 3].x);
                let corners = if threads {
                    // Square to the way it comes out.
                    let long = if matches!(k.ending, Ending::Trough) { 4.0 } else { k.splash().1 + 3.0 };
                    let side = max(half, k.wide() * 0.8) + 1.3;
                    [(0.0, -side), (long, -side), (long, side), (0.0, side)].map(|(u, o)| p2(e.x + u * cos(a) - o * sin(a), e.y + u * sin(a) + o * cos(a)))
                } else {
                    let b = room_for(ask.family, e, a);
                    [p2(b[0], b[1]), p2(b[2], b[1]), p2(b[2], b[3]), p2(b[0], b[3])]
                };
                if !corners.iter().all(|c| dry(*c)) {
                    clash = 2;
                }
            }
        }
        if clash == 0 {
            // And clear of itself. Points far apart along the line may not
            // come within two envelopes of each other. Every second point is
            // looked at, with the gap widened by the step to make up for the
            // ones left out, which is what makes this cheap enough to do
            // inside the search rather than after it.
            let skip = (3.4 * env / step).floor() as usize + 2;
            let want = k.stack() + step * 0.5;
            let n = at.len();
            'own: for i in (0..n).step_by(2) {
                let mut j = i + skip;
                while j < n {
                    if mark[i] < weave::BIG && mark[j] < weave::BIG && len(sub(at[i], at[j])) < want {
                        clash = 3;
                        break 'own;
                    }
                    j += 2;
                }
            }
        }
        if clash != 0 {
            t.lost[clash as usize] += 1;
            continue;
        }
        // The shape, measured: how far round it turns in all, how often it
        // changes hand, and how many separate falls there are in it.
        let (mut turned, mut swaps, mut drops) = (0.0, 0usize, 0usize);
        let mut was = 0.0;
        let mut falling = false;
        let mut fell = 0.0;
        for i in 1..at.len() - 1 {
            let a0 = angle(at[i].y - at[i - 1].y, at[i].x - at[i - 1].x);
            let a1 = angle(at[i + 1].y - at[i].y, at[i + 1].x - at[i].x);
            let mut d = a1 - a0;
            while d > PI {
                d -= TAU;
            }
            while d < -PI {
                d += TAU;
            }
            turned += abs(d);
            if d * was < -1e-5 && abs(d) > 0.004 {
                swaps += 1;
            }
            if abs(d) > 0.004 {
                was = d;
            }
            let fall = at[i].z - at[i + 1].z;
            if fall > step * 0.16 {
                falling = true;
                fell += fall;
            } else if falling {
                if fell > 2.0 {
                    drops += 1;
                }
                falling = false;
                fell = 0.0;
            }
        }
        if falling && fell > 2.0 {
            drops += 1;
        }
        // A good ride is long for its height, quick but not frightening,
        // turns enough to be worth the climb, and stays in sight.
        let home = match ask.walls {
            Some((hw, hd)) => {
                let mut inside = 0.0;
                for q in at.iter() {
                    if abs(q.x) < hw && abs(q.y) < hd {
                        inside += 1.0;
                    }
                }
                inside / at.len() as f64
            }
            None => 1.0,
        };
        let score = long * 0.05 + heavy.top * 1.5 + turned * 2.4 + swaps as f64 * 1.6
            - abs(heavy.peak - 1.9) * 6.0 - abs(heavy.time - 26.0) * 0.22 + home * 26.0;
        good += 1;
        let keep = match &best {
            Some(b) => score > b.score,
            None => true,
        };
        if keep {
            let lanes = if threads {
                bundle
            } else if ask.lanes > 0 {
                few(many(ask.lanes, k.lanes.0), k.lanes.1)
            } else if k.lanes.1 > k.lanes.0 {
                k.lanes.0 + rng.below(k.lanes.1 - k.lanes.0 + 1)
            } else {
                k.lanes.0
            };
            best = Some(Ride {
                kind: ask.family,
                name: k.name.to_string(),
                at,
                bank,
                mark,
                step,
                lanes,
                gauge: k.wide() * lanes as f64 + 0.10 * (lanes as f64 - 1.0),
                light,
                heavy,
                plan: moves,
                brake,
                turned,
                swaps,
                drops,
                score,
                big: if threads { list[go].big.clone() } else { Vec::new() },
                loops: if threads { list[go].loops } else { 0 },
                passes: if threads { list[go].passes } else { 0 },
                dock: if threads { list[go].dock } else { None },
            });
        }
    }
    (best, t)
}

// ====================================================================
//  the shell
// ====================================================================

/// The frame of the flume at each point: along, left and up, with the up
/// turned by the bank so that the shell leans into its bends.
pub fn axes(at: &[V3], bank: &[f64]) -> Vec<(V3, V3, V3)> {
    let n = at.len();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let a = at[if i > 0 { i - 1 } else { 0 }];
        let b = at[if i + 1 < n { i + 1 } else { n - 1 }];
        let d = unit(sub(b, a));
        let flat = unit(cross(p3(0.0, 0.0, 1.0), d));
        let up = cross(d, flat);
        let (c, s) = (cos(bank[i]), sin(bank[i]));
        out.push((d, add(mul(flat, c), mul(up, -s)), add(mul(up, c), mul(flat, s))));
    }
    out
}

/// The section of the shell, as a closed loop of (across, up) in the frame
/// of the flume, measured from the invert where the rider sits.
///
/// An open flume is one moulding: the inside face up one side, over a rolled
/// edge at the top, down the outside, under the bottom, and up over the
/// other edge. The laminate is of the order of 8 mm, which nobody would see;
/// what is seen is the edge it is rolled into, which is about 50 mm, and the
/// way the shell thickens towards it. A closed pipe is two mouldings bolted
/// together down both sides, so it has a seam at the spring line as well.
///
/// The answer is a list of strips with a tag: 0 is the face the rider slides
/// on, which is moulded in a pale gel coat on nearly every real slide, and 1
/// is the outside and the rolled edge, which is the colour the slide is
/// known by. A flume that is one colour inside and out is the clearest sign
/// that nobody looked at a real one.
pub fn section(k: &Kindly, lod: u8) -> Vec<(Vec<(f64, f64)>, u8)> {
    let ri = k.rad;
    let fine = if lod > 0 { 2 } else { 1 };
    let mut v: Vec<(f64, f64)> = Vec::new();
    let at = |r: f64, a: f64| (r * sin(a), k.rad - r * cos(a));
    if k.closed() {
        // Two loops: the outside, and the inside turned the other way about
        // so that it is seen from within. A pipe read from without and from
        // the rider's seat both.
        let ro = ri + SKIN + 0.010;
        let n = 20 / fine;
        let mut out = Vec::new();
        for j in 0..=n {
            out.push(at(ro, -PI + TAU * j as f64 / n as f64));
        }
        let mut ins = Vec::new();
        for j in 0..=n {
            ins.push(at(ri, PI - TAU * j as f64 / n as f64));
        }
        return vec![(out, 1), (ins, 0)];
    }
    // How thick the shell is at an angle: the laminate, swelling into the
    // rolled edge over the last fifteen degrees or so.
    let fat = |a: f64| -> f64 {
        SKIN + LIP * smooth(limit((abs(a) - (k.open - 0.30)) / 0.30, 0.0, 1.0))
    };
    let n = max(8.0, (k.open * 7.0 / fine as f64).floor()) as usize;
    // Up the inside: the face the rider is on, moulded pale.
    let mut face = Vec::new();
    for j in 0..=n {
        let a = lerp(-k.open, k.open, j as f64 / n as f64);
        face.push(at(ri, a));
    }
    // Over the rolled edge: a half round joining the inside to the outside.
    let bead = |a: f64, back: bool| -> Vec<(f64, f64)> {
        let ro = ri + fat(a);
        let (pi_, po) = (at(ri, a), at(ro, a));
        let c = ((pi_.0 + po.0) * 0.5, (pi_.1 + po.1) * 0.5);
        let r = len(p3(po.0 - c.0, po.1 - c.1, 0.0));
        // The edge is rolled away from the channel, which is up and out.
        let t = (cos(a), sin(a));
        let a0 = angle(pi_.1 - c.1, pi_.0 - c.0);
        let mut out = Vec::new();
        let m = 5 / fine + 2;
        for j in 1..m {
            let b = a0 + PI * j as f64 / m as f64 * if back { -1.0 } else { 1.0 };
            let (dx, dy) = (cos(b) * r, sin(b) * r);
            out.push((c.0 + dx + t.0 * 0.004, c.1 + dy + t.1 * 0.004));
        }
        out
    };
    // The rolled edge, the outside, and the other rolled edge: one strip in
    // the colour of the slide, starting and ending where the pale face does,
    // so the two together close the moulding into a solid thing with a real
    // edge that is seen from below.
    v.push(at(ri, k.open));
    for q in bead(k.open, false) {
        v.push(q);
    }
    for j in 0..=n {
        let a = lerp(k.open, -k.open, j as f64 / n as f64);
        v.push(at(ri + fat(a), a));
    }
    for q in bead(-k.open, true) {
        v.push(q);
    }
    v.push(at(ri, -k.open));
    vec![(face, 0), (v, 1)]
}

/// Where the outside of the shell is at an angle, for a saddle to sit on.
pub fn outside(k: &Kindly, a: f64) -> (f64, f64) {
    let fat = if k.closed() {
        SKIN + 0.010
    } else {
        SKIN + LIP * smooth(limit((abs(a) - (k.open - 0.30)) / 0.30, 0.0, 1.0))
    };
    let r = k.rad + fat;
    (r * sin(a), k.rad - r * cos(a))
}

/// Builds the shell of one lane of a ride: the mouldings, the flange at each
/// joint with its bolts, the seam of a closed pipe, and the water in it.
/// `off` moves the lane sideways for a racer. Returns the joint points.
pub fn shell(m: &mut Model, r: &Ride, off: f64, mat: Mat, clear: bool, lk: &Look, rng: &mut Rng) -> Vec<usize> {
    let k = kindly(r.kind);
    let fr = axes(&r.at, &r.bank);
    let n = r.at.len();
    let loops = section(&k, m.lod);
    // The face the rider is on is pale on nearly every real slide: a white
    // or near-white gel coat inside, the colour of the ride outside.
    let pale = if mat == Mat::ShellWhite { Mat::Marble } else { Mat::ShellWhite };
    // A point of the section at hoop `i`, pushed out by `grow`.
    let put = |i: usize, q: (f64, f64), grow: f64| -> V3 {
        let (_, left, up) = fr[i];
        let mid = add(r.at[i], mul(left, off));
        // The outward direction at this point of the section, from the
        // centre of the invert circle.
        let c = add(mid, mul(up, k.rad));
        let p = add(add(mid, mul(left, q.0)), mul(up, q.1));
        if grow.abs() < 1e-9 {
            return p;
        }
        let d = unit(sub(p, c));
        add(p, mul(d, grow))
    };
    m.el(Kind::Bridge, "flume shell");
    let old = m.tint;
    // Where the joints fall. Every moulding is its own part, so the tint
    // steps at each joint, which is what you see down a real one.
    let seg = lk.seg;
    let long = (n - 1) as f64 * r.step;
    let mut joints: Vec<usize> = Vec::new();
    let mut s = seg;
    while s < long - 0.4 {
        joints.push(min((s / r.step).floor(), (n - 2) as f64) as usize);
        s += seg;
    }
    // The mouldings, one grid each, so that nothing is smoothed across a
    // joint and each one takes its own shade of the gel coat.
    let mut edges: Vec<usize> = vec![0];
    for j in joints.iter() {
        edges.push(*j);
    }
    edges.push(n - 1);
    for w in 0..edges.len() - 1 {
        let (a, b) = (edges[w], edges[w + 1]);
        if b <= a {
            continue;
        }
        m.tint = rng.range(-14.0, 8.0) as i8;
        let see_through = clear && w % 3 == 1;
        for (prof, tag) in loops.iter() {
            let shade = if see_through {
                Mat::Glass
            } else if *tag == 0 {
                pale
            } else {
                mat
            };
            let mut g = Vec::new();
            for i in a..=b {
                let mut row = Vec::new();
                for q in prof.iter() {
                    row.push(put(i, *q, 0.0));
                }
                g.push(row);
            }
            m.grid(shade, &g, k.closed(), 2);
        }
    }
    m.tint = old;
    // The flange at each joint: a ring standing proud of the outside, two
    // plates back to back, with the bolts that hold them.
    m.el(Kind::Bridge, "flume flange");
    let mut face: Vec<(f64, f64)> = Vec::new();
    {
        let steps = if k.closed() { 22 } else { max(10.0, (k.open * 8.0).floor()) as usize };
        let (a0, a1) = if k.closed() { (-PI, PI) } else { (-k.open, k.open) };
        for j in 0..=steps {
            face.push(outside(&k, lerp(a0, a1, j as f64 / steps as f64)));
        }
    }
    let ring = |m: &mut Model, i: usize, grow: f64, u0: f64, u1: f64| {
        let mut g = Vec::new();
        for (t, gr) in [(u0, 0.0), (u0, grow), (u1, grow), (u1, 0.0)] {
            let mut row = Vec::new();
            for q in face.iter() {
                let at = put(i, *q, gr);
                let (d, _, _) = fr[i];
                row.push(add(at, mul(d, t)));
            }
            g.push(row);
        }
        m.grid(Mat::ShellWhite, &g, k.closed(), 0);
    };
    for j in joints.iter() {
        ring(m, *j, FLANGE, -0.024, 0.024);
    }
    // The bolts. Round the outside of the flange, at the pitch a maker would
    // set them at. They are small, but a slide without them is a toy.
    if m.lod == 0 {
        m.el(Kind::Bridge, "flange bolts");
        let pitch = 0.17;
        let mut walk: Vec<f64> = Vec::new();
        if k.closed() {
            let n_b = max(8.0, (TAU * (k.rad + FLANGE) / pitch).floor()) as usize;
            for b in 0..n_b {
                walk.push(-PI + TAU * b as f64 / n_b as f64);
            }
        } else {
            let n_b = max(5.0, (2.0 * k.open * (k.rad + FLANGE) / pitch).floor()) as usize;
            for b in 0..=n_b {
                walk.push(lerp(-k.open, k.open, b as f64 / n_b as f64));
            }
        }
        for j in joints.iter() {
            let (d, left, up) = fr[*j];
            let mid = add(r.at[*j], mul(left, off));
            for a in walk.iter() {
                let q = outside(&k, *a);
                let c = add(mid, mul(up, k.rad));
                let p = add(add(mid, mul(left, q.0)), mul(up, q.1));
                let out = unit(sub(p, c));
                let head = add(p, mul(out, FLANGE * 0.72));
                m.bar(Mat::Steel, add(head, mul(d, -0.030)), add(head, mul(d, 0.030)), 0.022, 0.022);
            }
        }
    }
    // A closed pipe is two mouldings: the seam runs the whole length on both
    // sides, and that is the line you read a tube slide by.
    if k.closed() {
        m.el(Kind::Bridge, "pipe seam");
        for hand in [-1.0, 1.0] {
            let a = hand * PI / 2.0;
            let q = outside(&k, a);
            let mut g = Vec::new();
            for i in 0..n {
                let (_, left, up) = fr[i];
                let mid = add(r.at[i], mul(left, off));
                let c = add(mid, mul(up, k.rad));
                let p = add(add(mid, mul(left, q.0)), mul(up, q.1));
                let out = unit(sub(p, c));
                g.push(vec![add(p, mul(out, 0.004)), add(p, mul(out, FLANGE * 0.62))]);
            }
            m.grid(Mat::ShellWhite, &g, false, 1);
        }
    }
    // The water, a sheet in the bottom of the channel, thinner the faster it
    // runs. Where the rider is thrown up a bend it runs up with them.
    m.el(Kind::Bridge, "flume water");
    let wet = min(k.open, 1.05);
    let mut w = Vec::new();
    for i in 0..n {
        let mut row = Vec::new();
        let swing = limit(r.bank[i] * 0.8, -0.7, 0.7);
        for j in 0..7 {
            let a = limit(lerp(-wet, wet, j as f64 / 6.0) + swing, -(k.open - 0.06), k.open - 0.06);
            let deep = 0.030 + 0.030 * (1.0 - limit(r.heavy.v[i] / 12.0, 0.0, 1.0));
            let (_, left, up) = fr[i];
            let mid = add(r.at[i], mul(left, off));
            let c = add(mid, mul(up, k.rad));
            let rr = k.rad - deep;
            row.push(add(c, mul(unit(sub(add(add(mid, mul(left, k.rad * sin(a))), mul(up, k.rad - k.rad * cos(a))), c)), rr)));
        }
        w.push(row);
    }
    m.grid(Mat::Water, &w, false, 1);
    // Rings of light inside a closed pipe, which is how a dark one is lit.
    if k.closed() && clear && m.lod == 0 {
        m.el(Kind::Ornament, "light ring");
        let mut s = seg * 2.0;
        while s < long {
            let i = min((s / r.step).floor(), (n - 2) as f64) as usize;
            let (d, left, up) = fr[i];
            let mid = add(r.at[i], mul(left, off));
            let c = add(mid, mul(up, k.rad));
            let mut g = Vec::new();
            for t in [-0.05, 0.05] {
                let mut row = Vec::new();
                for b in 0..17 {
                    let a = -PI + TAU * b as f64 / 16.0;
                    let p = add(add(c, mul(left, (k.rad - 0.01) * sin(a))), mul(up, -(k.rad - 0.01) * cos(a)));
                    row.push(add(p, mul(d, t)));
                }
                g.push(row);
            }
            m.grid([Mat::AmberLight, Mat::GreenLight, Mat::RedLight][(s / seg) as usize % 3], &g, true, 0);
            s += seg * 2.0;
        }
    }
    joints
}


/// A round tube between two points, which is what every steel member of a
/// water slide really is.
pub fn pipe(m: &mut Model, mat: Mat, a: V3, b: V3, r: f64) {
    let d = sub(b, a);
    let l = len(d);
    if l < 1e-4 || r < 1e-4 {
        return;
    }
    let d = mul(d, 1.0 / l);
    let mut side = cross(d, p3(0.0, 0.0, 1.0));
    if len(side) < 1e-5 {
        side = p3(1.0, 0.0, 0.0);
    }
    let side = unit(side);
    let up = cross(d, side);
    let n = if m.lod == 0 { 10 } else { 6 };
    let mut g = Vec::new();
    for e in [a, b] {
        let mut row = Vec::new();
        for j in 0..=n {
            let t = TAU * j as f64 / n as f64;
            row.push(add(e, add(mul(side, r * cos(t)), mul(up, r * sin(t)))));
        }
        g.push(row);
    }
    m.grid(mat, &g, true, 1);
    for (e, s) in [(a, -1.0), (b, 1.0)] {
        let mut poly = Vec::new();
        for j in 0..n {
            let t = TAU * j as f64 / n as f64 * s;
            poly.push(add(e, add(mul(side, r * cos(t)), mul(up, r * sin(t)))));
        }
        for j in 2..n {
            m.tri(mat, poly[0], poly[j - 1], poly[j]);
        }
    }
}

// ====================================================================
//  supports
// ====================================================================

/// What one arm carries: a point under the flume, the bank of the shell
/// there, and the section it has to cradle.
#[derive(Clone, Copy)]
pub struct Arm {
    pub to: V3,
    pub along: V3,
    pub left: V3,
    pub up: V3,
    pub rad: f64,
    pub open: f64,
    pub closed: bool,
    pub load: f64,
    pub span: f64,
}

/// One mast. A mast may carry more than one arm, at more than one height,
/// which is how a real park gets four slides past each other on one stalk.
#[derive(Clone)]
pub struct Prop {
    pub at: V2,
    pub foot: f64,
    pub dia: f64,
    pub arms: Vec<Arm>,
    /// A portal: a second leg, where one leg would be a silly cantilever.
    pub twin: Option<V2>,
    /// Sideways force at the top, in kilonewtons: wind on the shell it
    /// carries plus what a banked bend throws out of it.
    pub side: f64,
}

impl Prop {
    pub fn top(&self) -> f64 {
        let mut z: f64 = self.foot;
        for a in self.arms.iter() {
            z = max(z, a.to.z - a.rad);
        }
        z
    }
    /// The worst moment at the foot, in kilonewton metres: every arm's load
    /// times its reach, added as vectors in plan.
    pub fn moment(&self) -> f64 {
        let (mut mx, mut my) = (0.0, 0.0);
        for a in self.arms.iter() {
            mx += a.load * (a.to.x - self.at.x);
            my += a.load * (a.to.y - self.at.y);
        }
        // The arms hang their load out to one side, and the wind and the
        // bends push at the top. Both turn the mast about its foot, and the
        // pad has to hold both down.
        root(mx * mx + my * my) + self.side * max(self.top() - self.foot, 0.3)
    }
    pub fn load(&self) -> f64 {
        let mut s = 0.0;
        for a in self.arms.iter() {
            s += a.load;
        }
        s
    }
    pub fn reach(&self) -> f64 {
        let mut r: f64 = 0.0;
        for a in self.arms.iter() {
            r = max(r, len(p3(a.to.x - self.at.x, a.to.y - self.at.y, 0.0)));
        }
        r
    }
}

/// Dead and live load on one support, in kilonewtons: the shell and its
/// steel, the water running in it, and the riders over that span. Our own
/// figures, from the mass of the laminate and the water it holds.
pub fn support_load(k: &Kindly, space: f64, lanes: f64) -> f64 {
    // Laminate of 8 mm at about 1500 kg per cubic metre, over the wetted
    // arc, plus the runner it is bolted to.
    let arc = if k.closed() { TAU } else { 2.0 * k.open + 1.0 };
    let shell = arc * k.rad * SKIN * 1500.0 * 0.00981 + 0.45;
    // Water: a sheet 50 mm deep over the invert.
    let water = 2.0 * k.rad * 0.05 * 9.81;
    // Riders: a dispatch of them, over the span.
    let live = (HEAVY.mass * k.riders + k.craft) * 9.81 / 1000.0 * 1.5;
    (shell + water + live) * space * lanes
}

/// The outside diameter of the hollow round section that carries a load over
/// a height: by the yield of grade S275 steel with a factor of 1.5, and by
/// Euler's buckling load with a factor of 1.8, chosen from a ladder of
/// sections that are really rolled.
pub fn column_size(load: f64, high: f64) -> (f64, f64) {
    column_sized(load, high, 0.0)
}

/// The same, but with a horizontal force at the top as well, in kN. This is
/// what really decides the mast under a water slide. A free standing mast
/// carrying a flume ten metres up is not governed by its weight, which is
/// small, but by what pushes it sideways: wind on the shell, and the side
/// load a loaded raft throws out of a banked bend. Sizing such a mast on
/// weight alone gives a scaffold pole, which is what it then looks like.
/// Axial stress and bending stress are added and kept under the yield of
/// grade S275 with a factor of 1.5; buckling is checked as before.
pub fn column_sized(load: f64, high: f64, side: f64) -> (f64, f64) {
    const SIZES: [f64; 16] = [0.0889, 0.1143, 0.1397, 0.1683, 0.1937, 0.2191, 0.2731, 0.3239, 0.4064, 0.4572, 0.508, 0.610, 0.711, 0.813, 0.914, 1.016];
    let moment = side * 1000.0 * max(high, 0.3);
    for d in SIZES.iter() {
        let t = d / 32.0;
        let mid = d - t;
        let area = PI * mid * t;
        let second = PI * mid * mid * mid * t / 8.0;
        let z = second * 2.0 / d;
        // A mast held only at its foot buckles at a length of twice its own.
        let eff = high * 2.0;
        let euler = PI * PI * 210.0e9 * second / max(eff * eff, 1.0);
        // What is left of the yield once the bending has taken its share.
        let room = 275.0e6 / 1.5 - moment / max(z, 1e-9);
        if room <= 0.0 {
            continue;
        }
        let safe = min(room * area, euler / 1.8) / 1000.0;
        if safe > load {
            return (*d, safe);
        }
    }
    (1.016, 0.0)
}

/// The sideways force on one mast, in kN: wind across the shell it holds,
/// plus the side load a bend throws out of it. Wind at 0.6 kN per square
/// metre is an ordinary design pressure for a low open structure in a
/// temperate place, and the shell presents its own width to it.
pub fn side_load(k: &Kindly, space: f64, lanes: f64, force: f64) -> f64 {
    let face = (k.rad * 2.0 + SKIN + LIP) * lanes * space;
    let wind = 0.6 * face;
    // The rider and the water push out of a banked bend, and the shell
    // passes that to whatever is holding it up.
    let swing = (HEAVY.mass * k.riders + 50.0 * space) * G * force * 0.001 * 0.35;
    wind + swing
}

/// The outside diameter of an arm that has to carry a load at a reach,
/// chosen by bending: the stress in the section at the root stays under the
/// yield of S275 with a factor of 1.5.
pub fn arm_size(load: f64, reach: f64) -> (f64, f64) {
    const SIZES: [f64; 9] = [0.0889, 0.1143, 0.1397, 0.1683, 0.1937, 0.2191, 0.2731, 0.3239, 0.4064];
    let moment = load * 1000.0 * max(reach, 0.2);
    for d in SIZES.iter() {
        let t = d / 32.0;
        let inner = d - 2.0 * t;
        let z = PI * (d * d * d * d - inner * inner * inner * inner) / (32.0 * d);
        if 275.0e6 / 1.5 * z > moment {
            return (*d, 275.0e6 / 1.5 * z / 1000.0 / max(reach, 0.2));
        }
    }
    (0.4064, 0.0)
}

/// The side of the square concrete pad under a mast, and how deep it is, so
/// that the pad will not be turned over by the moment the arms put on it.
/// Concrete at 24 kN per cubic metre, a factor of 1.5 against overturning,
/// and the ground taken to carry 150 kPa.
pub fn footing_size(load: f64, moment: f64) -> (f64, f64) {
    let mut b: f64 = 0.9;
    let mut deep: f64 = 0.65;
    for _ in 0..40 {
        let weight = b * b * deep * 24.0;
        let hold = (weight + load) * b * 0.5;
        let press = (weight + load) / (b * b);
        // The load must also stay inside the middle third of the pad, or a
        // corner of it lifts.
        let e = moment / max(weight + load, 1.0);
        if hold > moment * 1.5 && press < 150.0 && e < b / 6.0 {
            return (b, deep);
        }
        b += 0.12;
        if b > 2.0 {
            deep += 0.08;
        }
        if b > 4.4 {
            break;
        }
    }
    (b, deep)
}

/// The register of masts on a site. Rides ask it to carry a point; it hands
/// the work to a mast that is already there if one is near enough, and that
/// is how several slides come to share one stalk.
#[derive(Clone)]
pub struct Masts {
    /// The line now being held, with the room its rider needs: a mast may
    /// not go up through a lower turn of the slide it carries.
    pub path: Vec<V3>,
    pub around: f64,
    pub list: Vec<Prop>,
    /// How far an arm may reach out from a mast.
    pub reach: f64,
    /// The masts stand on a floor with rooms under it: the plate is bolted to
    /// the slab and there is no footing.
    pub slab: bool,
}

impl Masts {
    pub fn new() -> Masts {
        Masts { slab: false, list: Vec::new(), reach: 3.4, path: Vec::new(), around: 0.0 }
    }
    /// Gives every mast the thickness that its load so far asks for.
    pub fn size(&mut self) {
        for p in self.list.iter_mut() {
            p.dia = column_sized(p.load() * 1.35, p.top() - p.foot, p.side).0;
        }
    }
    /// Whether a mast can stand at a place from one height to another: clear
    /// of all that is there, and of the slide's own other turns.
    fn stands(&self, at: V2, z0: f64, z1: f64, claim: &Claim, who: u16) -> bool {
        if !claim.exact {
            let mut z = z0;
            while z < z1 {
                if !claim.free(p3(at.x, at.y, z), 0.55, who) {
                    return false;
                }
                z += 0.8;
            }
            return true;
        }
        let mut z = z0;
        while z < z1 {
            // The mast is sized last and may come out 0.7 m thick, so the
            // room is measured for that and not for the pole it starts as.
            if !claim.free(p3(at.x, at.y, z), 0.97, who) {
                return false;
            }
            z += 0.8;
        }
        let near = self.around + 0.30;
        !self.path.iter().any(|p| p.z > z0 - near && p.z < z1 - near && dist2(p2(p.x, p.y), at) < near)
    }
    /// Asks for a point under a flume to be carried. Returns false if there
    /// is nowhere to stand a mast, which is a reason to move the line.
    pub fn carry(
        &mut self,
        to: V3,
        fr: (V3, V3, V3),
        k: &Kindly,
        load: f64,
        span: f64,
        side: f64,
        ground: &dyn Fn(f64, f64) -> f64,
        claim: &Claim,
        who: u16,
        rng: &mut Rng,
    ) -> bool {
        let under = to.z - k.rad - SKIN;
        // A mast already standing, near enough to reach and clear of the
        // shell it would have to pass, takes another arm.
        let mut best: Option<usize> = None;
        // In a hall full of slides an arm may reach further: it is sized by
        // its own bending, so a longer one is only a thicker one.
        let far = if claim.exact { self.reach * 1.2 } else { self.reach };
        let mut near = far;
        for (i, p) in self.list.iter().enumerate() {
            let d = len(p3(p.at.x - to.x, p.at.y - to.y, 0.0));
            if d > far || d < 0.25 {
                continue;
            }
            // Two arms may not sit on top of one another.
            let mut tight = false;
            for a in p.arms.iter() {
                if abs(a.to.z - to.z) < 1.1 && len(p3(a.to.x - to.x, a.to.y - to.y, 0.0)) < 1.4 {
                    tight = true;
                }
            }
            // Four slides to a mast, as the trade does; more makes a tower of it.
            if tight || p.foot > under - 1.2 || (claim.exact && p.arms.len() >= 4) {
                continue;
            }
            // A mast that has to grow for it needs the air above it too.
            if claim.exact && under > p.top() + 0.1 && !self.stands(p.at, p.top() + 0.5, under - 0.3, claim, who) {
                continue;
            }
            if claim.exact && !arm_free(claim, p.at, to, under, who) {
                continue;
            }
            if d < near {
                near = d;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            let at = self.list[i].at;
            self.list[i].arms.push(Arm {
                to, along: fr.0, left: fr.1, up: fr.2,
                rad: k.rad, open: k.open, closed: k.closed(), load,
                span: len(p3(at.x - to.x, at.y - to.y, 0.0)),
            });
            // A mast that carries a second flume carries its wind too.
            self.list[i].side += side;
            return true;
        }
        // Otherwise a new mast. It stands to one side, so that the line of
        // them is not under the flume and in the way of the path beneath.
        let mut tries = 0;
        while tries < if claim.exact { 90 } else { 14 } {
            tries += 1;
            let hand = if tries % 2 == 0 { 1.0 } else { -1.0 };
            let out = lerp(0.35, if tries > 40 { far } else { self.reach * 0.92 }, rng.range(0.0, 1.0));
            let mut at = p2(to.x + fr.1.x * out * hand, to.y + fr.1.y * out * hand);
            // Square to the slide first; then any way there is ground for it.
            if tries > 30 {
                let a = rng.range(0.0, TAU);
                at = p2(to.x + cos(a) * out, to.y + sin(a) * out);
            }
            let foot = ground(at.x, at.y);
            if under - foot < 0.55 {
                return false;
            }
            // Nothing may be in the way of the mast over its whole height:
            // not a flume, not a stair, not a door, not a swimmer.
            let clear = self.stands(at, foot + 0.4, under - 0.3, claim, who) && (!claim.exact || arm_free(claim, at, to, under, who));
            if !clear {
                continue;
            }
            self.list.push(Prop {
                at,
                foot,
                dia: 0.1683,
                arms: vec![Arm {
                    to, along: fr.0, left: fr.1, up: fr.2,
                    rad: k.rad, open: k.open, closed: k.closed(), load,
                    span: out,
                }],
                twin: None,
                side,
            });
            let _ = span;
            return true;
        }
        false
    }

    /// Sizes and draws every mast: the footing, the base plate with its
    /// holding-down bolts, the mast, each arm with its saddle, the ties that
    /// hold a long arm, and the bracing of a tall one.
    pub fn draw(&mut self, m: &mut Model, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng) -> (usize, f64, f64, f64) {
        let mut fat: f64 = 0.0;
        let mut worst: f64 = 0.0;
        let mut pad: f64 = 0.0;
        for (i, p) in self.list.iter_mut().enumerate() {
            let top = p.top();
            let high = top - p.foot;
            let load = p.load();
            let moment = p.moment();
            let (d, _) = column_sized(load * 1.35, high, p.side);
            p.dia = d;
            fat = max(fat, d);
            worst = max(worst, load);
            let (b, deep) = footing_size(load, moment);
            pad = max(pad, b);
            // The footing: a pad in the ground, its top a little proud of it
            // so that the plate above never stands in water.
            // In a hall it lies under the tiles, where nobody trips on it.
            // Where two meet they are poured one after the other, each a few
            // millimetres lower than the last.
            let proud = if claim.exact { -0.055 } else { 0.09 } - 0.002 * (i % 25) as f64;
            if !self.slab {
                m.el(Kind::Footing, "flume footing");
                m.cube(Mat::Concrete, p.at.x - b * 0.5, p.at.y - b * 0.5, p.foot - deep,
                       p.at.x + b * 0.5, p.at.y + b * 0.5, p.foot + proud);
            }
            // The base plate, thick, square, and its four holding-down bolts.
            m.el(Kind::Footing, "base plate");
            let pl = d * 2.1;
            if claim.exact {
                // Set in the floor: a round flange nobody stubs a toe on.
                m.drum(lk.frame, p.at.x, p.at.y, d * 0.85, p.foot - 0.05, p.foot + 0.03, 18);
            } else {
                m.cube(lk.frame, p.at.x - pl * 0.5, p.at.y - pl * 0.5, p.foot + max(proud, 0.0),
                   p.at.x + pl * 0.5, p.at.y + pl * 0.5, p.foot + 0.115);
            }
            if m.lod == 0 {
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        let (bx, by) = (p.at.x + sx * pl * 0.36, p.at.y + sy * pl * 0.36);
                        m.drum(Mat::Steel, bx, by, 0.019, p.foot + 0.115, p.foot + 0.165, 6);
                    }
                }
                // The stiffeners that a real plate is welded to the mast with.
                for q in 0..4 {
                    let a = PI * 0.5 * q as f64 + PI * 0.25;
                    let (ux, uy) = (cos(a), sin(a));
                    m.bar(lk.frame,
                          p3(p.at.x + ux * d * 0.45, p.at.y + uy * d * 0.45, p.foot + 0.115),
                          p3(p.at.x + ux * d * 0.95, p.at.y + uy * d * 0.95, p.foot + 0.115),
                          0.014, 0.42);
                }
            }
            m.el(Kind::Column, "flume mast");
            m.drum(lk.frame, p.at.x, p.at.y, d * 0.5, p.foot + if claim.exact { 0.03 } else { 0.115 }, top, if m.lod == 0 { 14 } else { 8 });
            // A cap on the top of the mast, as every hollow one has.
            m.el(Kind::Column, "mast cap");
            m.drum(lk.frame, p.at.x, p.at.y, d * 0.56, top, top + 0.016, 12);
            claim.block(p3(p.at.x - d, p.at.y - d, p.foot), p3(p.at.x + d, p.at.y + d, top), who);
            // The arms.
            let many_arms = p.arms.len() > 1;
            for a in p.arms.iter() {
                let under = a.to.z - a.rad - SKIN - 0.02;
                let root = p3(p.at.x, p.at.y, under);
                let tip = p3(a.to.x, a.to.y, under);
                let span = len(sub(tip, root));
                let (ad, _) = arm_size(a.load, span);
                m.el(Kind::Beam, "flume arm");
                if span > 0.22 {
                    pipe(m, lk.frame, root, tip, ad * 0.5);
                    // A tie back up the mast, where the arm reaches far: it
                    // is what stops a cantilever of this length drooping.
                    if span > 1.5 {
                        let up = p3(p.at.x, p.at.y, min(under + span * 0.95, a.to.z + a.rad * 0.4));
                        m.el(Kind::Beam, "arm tie");
                        pipe(m, lk.frame, up, add(tip, mul(unit(sub(root, tip)), span * 0.22)), ad * 0.26);
                    }
                }
                // The saddle: a cradle bent to the shell and to its banking,
                // bolted under a joint, with two short legs onto the arm.
                saddle(m, a, lk);
                let _ = many_arms;
            }
            // Where the arm reaches far for the height it stands at, a
            // cantilever is the wrong answer and everybody builds an A
            // frame instead: a raking leg from under the shell down to its
            // own pad, so the arm is propped rather than bent.
            if p.arms.len() == 1 {
                let a = p.arms[0];
                let span = len(p3(a.to.x - p.at.x, a.to.y - p.at.y, 0.0));
                let raked = span > max(high * 0.42, 1.6);
                if raked {
                    let under = a.to.z - a.rad - SKIN - 0.02;
                    // The leg lands past the shell, leaning the other way
                    // from the mast, which is what makes the frame stiff.
                    let out = 0.55 + (under - p.foot) * 0.30;
                    let toe = p2(a.to.x + (a.to.x - p.at.x) / max(span, 0.1) * out,
                                 a.to.y + (a.to.y - p.at.y) / max(span, 0.1) * out);
                    // Only where it is out of everybody's way; the arm is
                    // sized to do without it.
                    if claim.exact && !brace_free(claim, p3(a.to.x, a.to.y, under), p3(toe.x, toe.y, p.foot)) {
                        continue;
                    }
                    let (ld, _) = column_size(a.load * 0.6, under - p.foot);
                    m.el(Kind::Column, "raking leg");
                    pipe(m, lk.frame, p3(toe.x, toe.y, p.foot + 0.1), p3(a.to.x, a.to.y, under), ld * 0.5);
                    m.el(Kind::Footing, "raking leg footing");
                    let (lb, ldeep) = footing_size(a.load * 0.6, a.load * 0.2);
                    m.cube(Mat::Concrete, toe.x - lb * 0.5, toe.y - lb * 0.5, p.foot - ldeep,
                           toe.x + lb * 0.5, toe.y + lb * 0.5, p.foot + proud);
                    claim.block(p3(toe.x - 0.4, toe.y - 0.4, p.foot), p3(toe.x + 0.4, toe.y + 0.4, under), who);
                }
            }
            // A mast that carries more than one arm gets a head across it,
            // so the arms spring from the head and not from the shaft: a T
            // where they face the same way, a Y where they splay.
            if p.arms.len() > 1 {
                let mut lo: f64 = 1.0e9;
                let mut hi: f64 = -1.0e9;
                for a in p.arms.iter() {
                    let u = a.to.z - a.rad - SKIN - 0.02;
                    lo = min(lo, u);
                    hi = max(hi, u);
                }
                if hi - lo < 1.4 {
                    m.el(Kind::Beam, "mast head");
                    let a0 = p.arms[0];
                    let a1 = p.arms[p.arms.len() - 1];
                    let d0 = unit(p3(a0.to.x - p.at.x, a0.to.y - p.at.y, 0.0));
                    let d1 = unit(p3(a1.to.x - p.at.x, a1.to.y - p.at.y, 0.0));
                    let z = (lo + hi) * 0.5;
                    pipe(m, lk.frame,
                         p3(p.at.x + d0.x * 0.55, p.at.y + d0.y * 0.55, z),
                         p3(p.at.x + d1.x * 0.55, p.at.y + d1.y * 0.55, z), d * 0.40);
                }
            }
            // A tall mast on its own is tied back: two ties down to a small
            // pad, in the plane across the line, which is how they stand.
            if high > 7.0 && p.arms.len() == 1 {
                let a = p.arms[0];
                m.el(Kind::Beam, "mast bracing");
                for hand in [-1.0, 1.0] {
                    let out = p3(p.at.x + a.left.x * hand * high * 0.34,
                                 p.at.y + a.left.y * hand * high * 0.34, p.foot + 0.1);
                    // The mast is sized to stand alone, so in a hall a tie
                    // that would cross a slide or a path is left out.
                    if claim.exact && !brace_free(claim, p3(p.at.x, p.at.y, p.foot + high * 0.62), out) {
                        continue;
                    }
                    pipe(m, lk.frame, p3(p.at.x, p.at.y, p.foot + high * 0.62), out, d * 0.20);
                    m.el(Kind::Footing, "brace footing");
                    m.cube(Mat::Concrete, out.x - 0.4, out.y - 0.4, p.foot - 0.5, out.x + 0.4, out.y + 0.4, p.foot + min(proud, 0.06));
                    m.el(Kind::Beam, "mast bracing");
                }
            }
            let _ = rng;
        }
        (self.list.len(), fat, worst, pad)
    }
}

/// The cradle under one shell: a band bent to the outside of the section at
/// the banking of that point, and the two legs that carry it to the arm.
pub fn saddle(m: &mut Model, a: &Arm, lk: &Look) {
    let k = Kindly { rad: a.rad, open: a.open, ..kindly(Family::Body) };
    let arc = if a.closed { 1.15 } else { min(a.open * 0.80, 1.15) };
    let n = if m.lod == 0 { 9 } else { 5 };
    let wide = limit(a.rad * 0.30, 0.18, 0.40);
    m.el(Kind::Beam, "saddle");
    let mut g = Vec::new();
    for t in [-wide * 0.5, wide * 0.5] {
        let mut row = Vec::new();
        for j in 0..=n {
            let b = lerp(-arc, arc, j as f64 / n as f64);
            let (across, up) = outside(&k, b);
            let c = add(a.to, mul(a.up, a.rad));
            let p = add(add(a.to, mul(a.left, across)), mul(a.up, up));
            let out = unit(sub(p, c));
            row.push(add(add(p, mul(out, 0.012)), mul(a.along, t)));
        }
        g.push(row);
    }
    m.grid(lk.frame, &g, false, 1);
    // The outside of the band, so it reads as a bent plate and not a film.
    let mut h = Vec::new();
    for t in [-wide * 0.5, wide * 0.5] {
        let mut row = Vec::new();
        for j in 0..=n {
            let b = lerp(-arc, arc, j as f64 / n as f64);
            let (across, up) = outside(&k, b);
            let c = add(a.to, mul(a.up, a.rad));
            let p = add(add(a.to, mul(a.left, across)), mul(a.up, up));
            let out = unit(sub(p, c));
            row.push(add(add(p, mul(out, 0.040)), mul(a.along, t)));
        }
        h.push(row);
    }
    m.grid(lk.frame, &h, false, 1);
    // The legs: from the ends of the band down to the arm under it.
    let under = a.to.z - a.rad - SKIN - 0.02;
    for hand in [-1.0, 1.0] {
        let (across, up) = outside(&k, arc * hand);
        let p = add(add(a.to, mul(a.left, across)), mul(a.up, up));
        let down = p3(p.x, p.y, under);
        m.bar(lk.frame, p, down, 0.052, 0.052);
    }
}

// ====================================================================
//  the start
// ====================================================================

/// The start of a ride, as an attendant stands at it: a tub of moving water
/// with jets into it, a grab bar over it, the gate, the queue rail, the sign
/// with the rules on it, the light that says go, and for a raft slide the
/// conveyor that brings the rafts up and the place they are stacked.
pub fn start_tub(m: &mut Model, at: V3, head: f64, k: &Kindly, lanes: usize, deck: f64, lk: &Look, rng: &mut Rng) {
    let (c, s) = (cos(head), sin(head));
    let l = along(p2(at.x - c * 3.4, at.y - s * 3.4), p2(at.x, at.y));
    let w = k.wide() * lanes as f64 * 0.5 + 0.5;
    let lip = at.z;
    // The deck the tub stands on, and the attendant stands beside. A start
    // tub floating off the end of a landing with the attendant, the sign
    // and the light in mid air is the commonest thing to forget, and the
    // easiest to see in a picture.
    m.el(Kind::Slab, "start deck");
    m.block(lk.deck, &l, -1.1, l.l + 0.5, -w - 1.25, w + 1.25, deck - 0.16, deck);
    m.el(Kind::Beam, "start deck beam");
    for v in [-w - 1.15, w + 1.15] {
        let a = l.at(-1.0, v, deck - 0.26);
        let b = l.at(l.l + 0.4, v, deck - 0.26);
        pipe(m, lk.frame, a, b, 0.07);
    }
    m.el(Kind::Railing, "start deck rail");
    {
        let p0 = l.flat(-1.1, -w - 1.25);
        let p1 = l.flat(-1.1, w + 1.25);
        m.rail(lk.trim, p0, p1, deck, 1.10, 1.2);
        let p2 = l.flat(l.l * 0.55, -w - 1.25);
        m.rail(lk.trim, p0, p2, deck, 1.10, 1.2);
        let p3 = l.flat(l.l * 0.55, w + 1.25);
        m.rail(lk.trim, p1, p3, deck, 1.10, 1.2);
    }
    // The tub: a moulded box, open at the front where the flume takes over.
    m.el(Kind::Bridge, "start tub");
    let sh = lk.shell[0];
    m.block(sh, &l, 0.0, l.l, -w, -w + 0.09, lip - 0.52, lip + 0.16);
    m.block(sh, &l, 0.0, l.l, w - 0.09, w, lip - 0.52, lip + 0.16);
    m.block(sh, &l, 0.0, 0.09, -w, w, lip - 0.52, lip + 0.30);
    m.block(sh, &l, 0.0, l.l, -w, w, lip - 0.52, lip - 0.43);
    m.el(Kind::Bridge, "start water");
    m.block(Mat::Water, &l, 0.09, l.l, -w + 0.09, w - 0.09, lip - 0.43, lip - 0.19);
    // The jets at the back of the tub, which is where the water comes from.
    if m.lod == 0 {
        m.el(Kind::Bridge, "water jet");
        let jets = max(2.0, (2.0 * w / 0.55).floor()) as usize;
        for i in 0..jets {
            let v = lerp(-w + 0.3, w - 0.3, i as f64 / max(jets as f64 - 1.0, 1.0));
            let a = l.at(0.10, v, lip - 0.30);
            let b = l.at(0.34, v, lip - 0.28);
            pipe(m, Mat::Chrome, a, b, 0.038);
        }
    }
    // The grab bar over the mouth: the rider holds it and lets go.
    m.el(Kind::Railing, "grab bar");
    pipe(m, Mat::Chrome, l.at(l.l - 0.55, -w + 0.05, lip + 0.95), l.at(l.l - 0.55, w - 0.05, lip + 0.95), 0.021);
    for v in [-w + 0.07, w - 0.07] {
        pipe(m, Mat::Chrome, l.at(l.l - 0.55, v, lip + 0.16), l.at(l.l - 0.55, v, lip + 0.95), 0.021);
    }
    // The gate the attendant holds shut between dispatches.
    m.el(Kind::Door, "start gate");
    let open = rng.chance(0.5);
    let swing = if open { 1.25 } else { 0.0 };
    let gl = along(l.flat(l.l - 2.3, -w + 0.1), l.flat(l.l - 2.3 + swing, w - 0.1));
    m.block(lk.trim, &gl, 0.0, gl.l, -0.02, 0.02, lip + 0.35, lip + 1.05);
    m.block(lk.trim, &gl, 0.0, gl.l, -0.02, 0.02, lip + 0.12, lip + 0.22);
    // The queue rail behind it, on both sides.
    m.el(Kind::Railing, "queue rail");
    for hand in [-1.0, 1.0] {
        let a = l.flat(-0.2, hand * (w + 0.75));
        let b = l.flat(-6.5, hand * (w + 0.75));
        m.rail(lk.trim, a, b, deck, 1.10, 1.3);
    }
    // The sign: who may ride, and how.
    m.el(Kind::Ornament, "rider sign");
    let sx = l.flat(l.l - 3.2, w + 0.55);
    let post = p3(sx.x, sx.y, deck);
    pipe(m, Mat::Steel, post, p3(sx.x, sx.y, deck + 2.25), 0.030);
    let sl = along(l.flat(l.l - 3.2 - 0.45, w + 0.55), l.flat(l.l - 3.2 + 0.45, w + 0.55));
    m.block(Mat::SignBlue, &sl, 0.0, sl.l, -0.02, 0.02, deck + 1.35, deck + 2.25);
    // The height stick beside it, marked where the rule says.
    if k.tall > 0.01 {
        m.el(Kind::Ornament, "height stick");
        let hx = l.flat(l.l - 4.2, w + 0.55);
        m.bar(Mat::ShellWhite, p3(hx.x, hx.y, deck), p3(hx.x, hx.y, deck + 1.65), 0.11, 0.035);
        let hl = along(l.flat(l.l - 4.35, w + 0.55), l.flat(l.l - 4.05, w + 0.55));
        m.block(Mat::RedPaint, &hl, 0.0, hl.l, -0.021, 0.021, deck + k.tall - 0.02, deck + k.tall + 0.02);
        m.check("slide.rider.sign", 1.0, 1.0, false);
    }
    // The light over the mouth: red while the one before is still in it.
    m.el(Kind::Ornament, "start light");
    let tx = l.flat(l.l - 0.9, -(w + 0.5));
    pipe(m, Mat::Steel, p3(tx.x, tx.y, deck), p3(tx.x, tx.y, deck + 2.5), 0.034);
    let go = rng.chance(0.5);
    m.drum(if go { Mat::GreenLight } else { Mat::RedLight }, tx.x, tx.y, 0.085, deck + 2.3, deck + 2.46, 10);
    m.drum(if go { Mat::DarkMetal } else { Mat::AmberLight }, tx.x, tx.y, 0.085, deck + 2.10, deck + 2.26, 10);
    // Where the attendant stands, and sees both the queue and the mouth.
    let ax = l.flat(l.l - 1.9, -(w + 0.68));
    let by = m.world(ax);
    // One attendant stands between two starts that lie close together.
    if !m.spots.iter().any(|s| (s.0 == "attendant" && dist2(s.1, by) < 1.3) || (s.0 == "rafts" && dist2(s.1, by) < 1.5)) {
        m.el(Kind::Furniture, "attendant's place");
        m.cube(lk.deck, ax.x - 0.45, ax.y - 0.45, deck, ax.x + 0.45, ax.y + 0.45, deck + 0.14);
    }
    m.spot("attendant", p2(ax.x, ax.y), p2(at.x, at.y));
    // A raft slide needs its rafts brought up and somewhere to stack them.
    if k.craft > 15.0 {
        // They lie in one pile behind the attendant, on the platform, no
        // higher than a hand reaches.
        // Two raft slides that start side by side share one pile.
        let q = l.flat(l.l - 3.75, -(w + 0.95));
        // Dice of its own: whether a pile lies here must not change how the
        // masts are thrown, or the slide built is not the one that was tried.
        let mut own = Rng::new(rng.next());
        let rng = &mut own;
        let there = m.world(q);
        let shared = m.spots.iter().any(|s| (s.0 == "rafts" && dist2(s.1, there) < 1.6) || (s.0 == "attendant" && dist2(s.1, there) < 1.75));
        if !shared {
            m.el(Kind::Furniture, "rafts waiting");
            m.spot("rafts", q, p2(at.x, at.y));
        }
        for i in 0..if shared { 0 } else { 3 + rng.below(4) } {
            let z = deck + i as f64 * 0.30;
            let mat = [Mat::Citrus, Mat::Coral, Mat::Lagoon, Mat::Lime][rng.below(4)];
            m.lathe(mat, q.x, q.y, &[(0.0, z + 0.02), (0.62, z + 0.02), (0.72, z + 0.16), (0.60, z + 0.30), (0.40, z + 0.12), (0.0, z + 0.10)], 14, 0.0, TAU, 1);
        }
    }
}

// ====================================================================
//  the exits
// ====================================================================

/// Where a ride ends and how it lets the rider out. Everything a park needs
/// to keep its deck and its swimmers clear of.
pub struct Exit {
    pub kind: Ending,
    /// Middle of the water or of the trough.
    pub at: V2,
    /// The way it points.
    pub out: V2,
    pub half: V2,
    pub deep: f64,
    /// Where somebody walks out of it onto the deck.
    pub step_out: V2,
}

impl Exit {
    /// Positive inside the water, and how far in.
    pub fn inside(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.at.x, y - self.at.y);
        let a = dx * self.out.x + dy * self.out.y;
        let b = -dx * self.out.y + dy * self.out.x;
        min(self.half.x - abs(a), self.half.y - abs(b))
    }
}

/// The grating along the side of a trough, where the water the rider brings
/// with them goes back to the tank.
fn grate(m: &mut Model, a: V2, b: V2, z: f64, w: f64) {
    m.el(Kind::Slab, "drain grate");
    let l = along(a, b);
    m.block(Mat::DarkMetal, &l, 0.0, l.l, -w * 0.5, w * 0.5, z - 0.12, z - 0.10);
    if m.lod > 0 {
        return;
    }
    let n = max(2.0, (l.l / 0.09).floor()) as usize;
    for i in 0..n {
        let u = l.l * i as f64 / n as f64;
        m.block(Mat::Steel, &l, u, u + 0.055, -w * 0.5, w * 0.5, z - 0.10, z - 0.02);
    }
}

/// A flight of shallow steps out of water, with a rail beside it.
pub fn water_steps(m: &mut Model, at: V2, out: V2, top: f64, deep: f64, w: f64, lk: &Look) {
    m.el(Kind::Stair, "steps out of the water");
    let n = max(2.0, ceil(deep / 0.17)) as usize;
    for i in 0..n {
        let d = i as f64 + 1.0;
        let c = p2(at.x + out.x * d * 0.34, at.y + out.y * d * 0.34);
        let l = along(p2(c.x - out.y * w * 0.5, c.y + out.x * w * 0.5), p2(c.x + out.y * w * 0.5, c.y - out.x * w * 0.5));
        m.block(lk.tank, &l, 0.0, l.l, -0.17, 0.17, top - deep, top - deep + d * deep / n as f64);
    }
    m.el(Kind::Railing, "pool rail");
    for hand in [-1.0, 1.0] {
        let a = p2(at.x + out.y * hand * w * 0.5, at.y - out.x * hand * w * 0.5);
        let b = p2(a.x + out.x * (n as f64 * 0.34 + 0.6), a.y + out.y * (n as f64 * 0.34 + 0.6));
        pipe(m, Mat::Chrome, p3(a.x, a.y, top - deep * 0.3), p3(b.x, b.y, top + 0.95), 0.021);
        pipe(m, Mat::Chrome, p3(b.x, b.y, top), p3(b.x, b.y, top + 0.95), 0.021);
    }
}

/// Builds the end of a ride. A pool at the foot of the flume, a trough with
/// a brake for a slide that arrives fast, or open air over deep water.
pub fn exit(m: &mut Model, r: &Ride, lk: &Look, ground: f64, claim: &mut Claim, who: u16, rng: &mut Rng) -> Exit {
    let k = kindly(r.kind);
    let e = r.end();
    let a = r.out();
    let (c, s) = (cos(a), sin(a));
    let (deep, want_long) = k.splash();
    // Who joins another slide lands in its water and has none of their own.
    if r.dock.is_some() {
        let long = want_long * 0.5;
        return Exit {
            kind: k.ending, at: p2(e.x + c * long, e.y + s * long), out: p2(c, s), half: p2(long * 0.8, 0.8), deep,
            step_out: p2(e.x + c * want_long, e.y + s * want_long),
        };
    }
    let own = if claim.exact { crate::slides::LANDING } else { who };
    match k.ending {
        Ending::Trough => {
            // A long flat trough with water in it, which is the brake. The
            // rider slides to a stop and climbs out of the end of it.
            let n = r.at.len();
            let from = few(r.brake, n - 3);
            let fr = axes(&r.at, &r.bank);
            let w = k.wide() * r.lanes as f64 * 0.5 + 0.30;
            m.el(Kind::Slab, "run-out trough");
            let mut floor = Vec::new();
            let mut lhs = Vec::new();
            let mut rhs = Vec::new();
            for i in from..n {
                let (_, left, up) = fr[i];
                let base = add(r.at[i], mul(up, -0.02));
                let p = add(base, mul(left, w));
                let q = add(base, mul(left, -w));
                floor.push(vec![p, q]);
                lhs.push(vec![p, add(p, mul(up, 0.60))]);
                rhs.push(vec![add(q, mul(up, 0.60)), q]);
            }
            let mat = lk.shell[0];
            m.grid(mat, &floor, false, 1);
            m.grid(mat, &lhs, false, 1);
            m.grid(mat, &rhs, false, 1);
            m.el(Kind::Slab, "brake water");
            let mut wet = Vec::new();
            for i in from..n {
                let (_, left, up) = fr[i];
                // The water deepens along the trough: that is the brake.
                let t = (i - from) as f64 / max((n - from) as f64 - 1.0, 1.0);
                let base = add(r.at[i], mul(up, 0.06 + 0.16 * smooth(t)));
                wet.push(vec![add(base, mul(left, w - 0.06)), add(base, mul(left, -(w - 0.06)))]);
            }
            m.grid(Mat::Water, &wet, false, 1);
            // Out of the end: three steps and a rail, onto the deck.
            let end = r.at[n - 1];
            m.el(Kind::Stair, "steps out of the trough");
            for i in 0..3 {
                let o = add(end, mul(p3(c, s, 0.0), 0.45 + i as f64 * 0.36));
                m.cube(lk.deck, o.x - w - 0.2, o.y - w - 0.2, ground - 0.02, o.x + w + 0.2, o.y + w + 0.2, end.z + 0.03 - i as f64 * (end.z - ground) / 3.0);
            }
            m.el(Kind::Railing, "trough rail");
            for hand in [-1.0, 1.0] {
                let p = p2(end.x - s * hand * (w + 0.1), end.y + c * hand * (w + 0.1));
                let q = p2(p.x + c * 2.4, p.y + s * 2.4);
                m.rail(lk.trim, p, q, ground, 1.10, 1.2);
            }
            grate(m, p2(end.x - s * (w + 0.25), end.y + c * (w + 0.25)),
                  p2(r.at[from].x - s * (w + 0.25), r.at[from].y + c * (w + 0.25)), ground, 0.30);
            for q in r.at[from..n].iter() {
                claim.mark(*q, k.rad + 0.8, own);
            }
            let mid = p2((end.x + r.at[from].x) * 0.5, (end.y + r.at[from].y) * 0.5);
            Exit {
                kind: Ending::Trough,
                at: mid,
                out: p2(c, s),
                half: p2((n - from) as f64 * r.step * 0.5, w + 0.5),
                deep: 0.22,
                step_out: p2(end.x + c * 1.6, end.y + s * 1.6),
            }
        }
        _ => {
            // A pool. The mouth of the flume stands a little over the water,
            // the water is kept at full depth for the length the rule asks,
            // and then the floor rises to where people wade out.
            let free = matches!(k.ending, Ending::Freefall);
            let long = want_long + rng.range(1.0, 3.5) + if free { 3.0 } else { 0.0 };
            let wide = k.wide() * r.lanes as f64 * rng.range(1.7, 2.4) + 2.2;
            // In a hall the water is wide enough for others to come in beside.
            let wide = if claim.exact && r.lanes == 1 && !free { max(wide, (k.wide() * 1.6 + 2.3) * 2.0) } else { wide };
            let top = e.z - if free { e.z - ground - 0.25 } else { 0.22 };
            let cx = e.x + c * (long * 0.5 + 0.7);
            let cy = e.y + s * (long * 0.5 + 0.7);
            let deep = if free { deep + 0.55 } else { deep };
            let shape = move |x: f64, y: f64| -> f64 {
                let (u, v) = ((x - cx) * c + (y - cy) * s, -(x - cx) * s + (y - cy) * c);
                min(long * 0.5 - abs(u), wide * 0.5 - abs(v))
            };
            let f = crate::slides::field(cx - long, cy - long, cx + long, cy + long, 0.4, &shape);
            m.el(Kind::Terrain, "splash pool");
            let hold = want_long * 0.55;
            let depth = move |p: V2| -> f64 {
                let u = (p.x - cx) * c + (p.y - cy) * s;
                // Full depth under the mouth and for the length the rule
                // asks, then rising to the shallow end people walk out of.
                let past = (u + long * 0.5) - hold;
                deep - limit(past / max(long - hold, 1.0), 0.0, 1.0) * (deep - 0.45)
            };
            let rim = crate::slides::graded(m, lk.tank, &f, &|p| top - depth(p));
            site::fill(m, Mat::Pool, &f, top - 0.04);
            tank_wall(m, &rim, &depth, top, lk.tank, lk.deck);
            // The water stands above the deck, so the tank has an outside too:
            // a wall down into the ground with a band of tiles round it, and
            // a stair down from the lip.
            let up = top - ground;
            let mut down = 0.0;
            if up > 0.12 {
                m.el(Kind::Slab, "outside of the splash pool");
                for (a, b) in rim.iter() {
                    if dist2(*a, *b) < 1e-3 {
                        continue;
                    }
                    let l = along(*a, *b);
                    m.block(Mat::ShellWhite, &l, -0.02, l.l + 0.02, 0.01, 0.20, ground - 0.3, top);
                    if up > 0.4 {
                        m.block(lk.tank, &l, -0.02, l.l + 0.02, 0.20, 0.215, top - 0.28, top - 0.08);
                    }
                }
                m.el(Kind::Stair, "steps down from the splash pool");
                let n = ceil(up / 0.17) as usize;
                let (tread, w) = (0.30, 1.5);
                let foot = p2(cx + c * (long * 0.5 + 0.2), cy + s * (long * 0.5 + 0.2));
                for i in 1..n {
                    let d = (i as f64 - 0.5) * tread;
                    let q = p2(foot.x + c * d, foot.y + s * d);
                    let l = along(p2(q.x - s * w * 0.5, q.y + c * w * 0.5), p2(q.x + s * w * 0.5, q.y - c * w * 0.5));
                    m.block(lk.deck, &l, 0.0, l.l, -tread * 0.5, tread * 0.5, ground - 0.05, top - i as f64 * up / n as f64);
                }
                m.check("stair.riser", up / n as f64, 0.178, true);
                m.el(Kind::Railing, "rail beside the steps");
                down = (n as f64 - 1.0) * tread;
                for hand in [-1.0, 1.0] {
                    let (x, y) = (foot.x + s * hand * w * 0.5, foot.y - c * hand * w * 0.5);
                    let (u, v) = (x + c * down, y + s * down);
                    pipe(m, Mat::Chrome, p3(x, y, top), p3(x, y, top + 0.9), 0.021);
                    pipe(m, Mat::Chrome, p3(u, v, ground), p3(u, v, ground + 0.95), 0.021);
                    pipe(m, Mat::Chrome, p3(x, y, top + 0.9), p3(u, v, ground + 0.95), 0.021);
                }
            }
            let out = p2(cx + c * (long * 0.5 - 1.0), cy + s * (long * 0.5 - 1.0));
            water_steps(m, out, p2(c, s), top, 0.45, 1.4, lk);
            grate(m, p2(cx - s * (wide * 0.5 + 0.3), cy + c * (wide * 0.5 + 0.3)),
                  p2(cx + c * long * 0.4 - s * (wide * 0.5 + 0.3), cy + s * long * 0.4 + c * (wide * 0.5 + 0.3)), top, 0.26);
            // The lifeguard, where the arrival can be seen.
            crate::slides::guard_chair(m, p2(cx - s * (wide * 0.5 + 1.35), cy + c * (wide * 0.5 + 1.35)), angle(-c, s), lk, rng);
            claim.block(p3(cx - long * 0.6, cy - long * 0.6, top - 1.6), p3(cx + long * 0.6, cy + long * 0.6, top + 0.25), own);
            m.check("slide.plunge", deep, 0.914, false);
            Exit {
                kind: k.ending,
                at: p2(cx, cy),
                out: p2(c, s),
                half: p2(long * 0.5, wide * 0.5),
                deep,
                step_out: p2(out.x + c * (1.6 + down), out.y + s * (1.6 + down)),
            }
        }
    }
}

// ====================================================================
//  building one ride
// ====================================================================

// Keep all 64 seed bits until after choosing a colour, including on wasm32.
fn shell_index(seed: u64, lane: usize, count: usize) -> usize {
    ((seed % count as u64) as usize + lane % count) % count
}

#[test]
fn shell_palette_uses_high_seed_bits() {
    assert_eq!(shell_index(1u64 << 32, 0, 3), 1);
    assert_eq!(shell_index(1u64 << 32, 2, 3), 0);
    assert_eq!(shell_index(u64::MAX, 1, 4), 0);
}

/// What came of building a ride.
pub struct Parts {
    pub mouldings: usize,
    pub props: usize,
    pub exit: Exit,
    /// Points of the line a support could not be found for.
    pub unheld: usize,
}

/// Draws one ride whole: the start tub, every lane of the shell, the
/// supports under it, and the end of it.
pub fn build(
    m: &mut Model,
    r: &Ride,
    lk: &Look,
    ground: &dyn Fn(f64, f64) -> f64,
    masts: &mut Masts,
    claim: &mut Claim,
    who: u16,
    rng: &mut Rng,
) -> Parts {
    let k = kindly(r.kind);
    let fr = axes(&r.at, &r.bank);
    let n = r.at.len();
    let head = angle(r.at[2].y - r.at[0].y, r.at[2].x - r.at[0].x);
    let deck = r.at[0].z - 0.16;
    start_tub(m, r.at[0], head, &k, r.lanes, deck, lk, rng);
    // The lanes. One flume is one lane in the middle; a racer is a bank of
    // them side by side, each its own moulding, all on the same runner.
    let mut joints: Vec<usize> = Vec::new();
    // Where a big shape takes over, the flume stops, and starts again behind.
    let mut parts: Vec<(usize, usize)> = Vec::new();
    let mut a = 0;
    for b in r.big.iter() {
        parts.push((a, b.from));
        a = b.to;
    }
    parts.push((a, n - 1));
    let clear = matches!(r.kind, Family::Lightline | Family::Aquarium | Family::Through) || rng.chance(0.18);
    for i in 0..r.lanes {
        let off = (i as f64 - (r.lanes as f64 - 1.0) * 0.5) * (k.wide() + 0.10);
        let mat = lk.shell[shell_index(lk.seed, i, lk.shell.len())];
        joints.clear();
        for (a, b) in parts.iter() {
            if *b < *a + 3 {
                continue;
            }
            if r.big.is_empty() {
                joints = shell(m, r, off, mat, clear, lk, rng);
                continue;
            }
            let mut q = r.clone();
            q.at = r.at[*a..=*b].to_vec();
            q.bank = r.bank[*a..=*b].to_vec();
            q.heavy.v = r.heavy.v[*a..=*b].to_vec();
            joints.push(*a + 1);
            for j in shell(m, &q, off, mat, clear, lk, rng) {
                joints.push(*a + j);
            }
            joints.push(*b - 1);
        }
    }
    let mut unheld = 0;
    for b in r.big.iter() {
        unheld += weave::build(m, b, &r.at, k.rad, lk, claim, who, rng);
    }
    // The supports. One goes under a flange joint, because that is where a
    // shell is stiff enough to be held, and they are spaced by the load.
    let lanes = r.lanes as f64;
    let space = limit(3.6 + 2.6 * k.rad, 4.6, 9.0);
    let load = support_load(&k, space, lanes);
    // What pushes a mast sideways: wind on the shell it holds and the side
    // load the worst bend throws out of it. On a free standing mast ten
    // metres tall this, not the weight, is what decides the section.
    let push = side_load(&k, space, lanes, r.heavy.peak_side / G + 0.25);
    let mut props = 0;
    masts.path = r.at.clone();
    masts.around = if r.lanes > 1 { max(k.envelope(), r.gauge * 0.5 + 0.12) } else { k.envelope() };
    let mut last = -99.0;
    for j in joints.iter() {
        let s = *j as f64 * r.step;
        if parts.iter().any(|p| p.0 > 0 && *j == p.0 + 1) {
            last = -99.0;
        }
        if s - last < space - 0.6 {
            continue;
        }
        let at = r.at[*j];
        // Near the ground a slide does not stand on a mast at all: it sits
        // on a low pier, which is cheaper, stiffer and what is built.
        let floor = ground(at.x, at.y);
        if at.z - k.rad - floor < 0.55 {
            let under = at.z - k.rad - SKIN - 0.02;
            if under > floor + 0.05 {
                m.el(Kind::Footing, "pier");
                let w = k.rad + 0.26;
                m.cube(Mat::Concrete, at.x - w, at.y - w * 0.55, floor - 0.35,
                       at.x + w, at.y + w * 0.55, under);
            }
            props += 1;
            last = s;
            continue;
        }
        // A bank of lanes is held under the whole bank, not under one of
        // them: the cradle spans them all and the arm carries the lot.
        let wide = Kindly { rad: (k.wide() * lanes + 0.10 * (lanes - 1.0)) * 0.5, open: 1.1, ..k };
        let hold = if r.lanes > 1 { &wide } else { &k };
        // If no mast can stand under this joint, the next joint along is
        // tried: what matters is the span the shell has to carry, not the
        // exact joint it is held at. Only a span nearly twice what the
        // load allows is counted as a shell nobody is holding up.
        if masts.carry(at, fr[*j], hold, load, space, push, ground, claim, who, rng) {
            props += 1;
            last = s;
        } else if s - last > space * 1.9 {
            unheld += 1;
            last = s;
        }
    }
    let ex = exit(m, r, lk, ground(r.end().x, r.end().y), claim, who, rng);
    // The space the ride takes is recorded, so nothing is built into it.
    for i in 0..n {
        claim.pipe(r.at[i], if r.lanes > 1 { max(k.envelope(), r.gauge * 0.5 + 0.12) } else { k.envelope() }, who);
    }
    Parts { mouldings: joints.len() + 1, props, exit: ex, unheld }
}

// ====================================================================
//  the stair tower
// ====================================================================

pub struct Tow {
    pub at: V2,
    pub w: f64,
    pub d: f64,
    pub levels: usize,
    pub rise: f64,
    pub top: f64,
    pub stair_w: f64,
    pub columns: f64,
    pub load: f64,
    /// Places at the two sides of each landing where another slide may leave.
    pub sides: Vec<(V3, f64)>,
}

/// The tower a slide starts from: a square of columns, a flight of stairs
/// turning about the middle of it, a landing at every level, a rail round
/// every edge, bracing in the sides that have no stair in them, and a roof
/// over the top so that the attendant is out of the sun.
pub fn tower(
    m: &mut Model, at: V2, turn: f64, levels: usize, rise: f64, stair_w: f64,
    lift: bool, lk: &Look, claim: &mut Claim, who: u16, rng: &mut Rng,
) -> (Tow, Vec<(V3, f64)>) {
    // The tower is not a guessed box. The stair decides it: a riser of at
    // most 178 mm sets how many steps half a storey takes, a tread of at
    // least 279 mm sets how long that flight is, a landing is at least as
    // deep as the stair is wide, and the plan is a flight plus a landing
    // at each end. The two flights sit side by side across the tower.
    let land = max(stair_w, 1.20);
    let steps = max(8.0, ceil(rise * 0.5 / 0.178)) as usize;
    let tread = 0.285 + rng.range(0.0, 0.05);
    let run = steps as f64 * tread;
    let w = 2.0 * land + run;
    let d = 2.0 * stair_w + 0.45 + rng.range(0.0, 0.9) + if lift { 2.2 } else { 0.0 };
    let top = levels as f64 * rise;
    // Every landing carries a queue: people at 4 per square metre is what a
    // crowd on a stair landing weighs, and that is what the columns take.
    let load = w * d * 4.0 * 0.75 * levels as f64;
    // A tower is not only pressed down. Wind blows across its whole face
    // and tries to tip it over, and what resists that is one pair of
    // columns pulling while the other pushes. On an open tower eleven
    // metres tall that couple is of the same order as the weight of the
    // queue, so a column sized on weight alone is too thin by half.
    let face = w * top;
    let wind = 0.6 * face;
    let couple = wind * top * 0.5 / max(d, 1.0) * 0.5;
    // Each storey is held square by its landing, so a column buckles over
    // one storey, not over the whole tower.
    let (dia, _) = column_size(load / 4.0 + couple, rise * 1.1);
    let (c, s) = (cos(turn), sin(turn));
    let put = |u: f64, v: f64| p2(at.x + c * u - s * v, at.y + s * u + c * v);
    m.el(Kind::Column, "tower column");
    let posts = [(-w * 0.5, -d * 0.5), (w * 0.5, -d * 0.5), (w * 0.5, d * 0.5), (-w * 0.5, d * 0.5)];
    for q in posts.iter() {
        let p = put(q.0, q.1);
        m.drum(lk.frame, p.x, p.y, dia * 0.5, -0.6, top + 0.4, if m.lod == 0 { 12 } else { 6 });
        m.el(Kind::Footing, "tower footing");
        let (b, deep) = footing_size(load / 4.0, load / 4.0 * 0.4);
        m.cube(Mat::Concrete, p.x - b * 0.5, p.y - b * 0.5, -deep, p.x + b * 0.5, p.y + b * 0.5, if claim.exact { -0.05 } else { 0.08 });
        m.el(Kind::Column, "tower column");
    }
    // A column up the middle of a tall one, which is what a stair turns on.
    if levels > 4 {
        let p = put(0.0, 0.0);
        m.drum(lk.frame, p.x, p.y, dia * 0.42, -0.6, top + 0.4, 10);
    }
    // The tower stands on a slab. Without one the bottom flight of stairs
    // ends on bare soil, which is both wrong and what the inspector calls
    // a stair that lands in the air.
    m.el(Kind::Slab, "tower slab");
    {
        let l = along(put(-w * 0.5 - 0.5, -d * 0.5 - 0.5), put(w * 0.5 + 0.5, -d * 0.5 - 0.5));
        m.block(Mat::Concrete, &l, 0.0, l.l, 0.0, d + 1.0, -0.25, 0.0);
    }
    let mut starts: Vec<(V3, f64)> = Vec::new();
    let mut sides: Vec<(V3, f64)> = Vec::new();
    // A slide tower stair is a dog leg: one flight up one side of the
    // tower, a half landing at the far end, one flight back up the other
    // side, and a full landing where the slides leave. Two flights of
    // equal rise with a turn at each end is what nearly every real tower
    // does, and it is the arrangement that keeps the two flights in
    // different halves of the plan, so neither is ever under the other,
    // with the landings at the two ends clear of both.
    let va = -d * 0.5 + stair_w * 0.5 + 0.06;
    let vb = d * 0.5 - stair_w * 0.5 - 0.06;
    for k in 1..=levels {
        let z1 = k as f64 * rise;
        let z0 = z1 - rise;
        let zh = z0 + rise * 0.5;
        // Each landing reaches a little past where its flight ends, so a
        // flight lands on floor rather than stopping at its edge.
        let lap = 0.34;
        m.el(Kind::Slab, "landing");
        for (u0, u1, z) in [(w * 0.5 - land - lap, w * 0.5, zh), (-w * 0.5, -w * 0.5 + land + lap, z1)] {
            let l = along(put(u0, -d * 0.5), put(u1, -d * 0.5));
            m.block(lk.deck, &l, 0.0, l.l, 0.0, d, z - 0.16, z);
            m.el(Kind::Beam, "landing beam");
            for v in [0.04, d - 0.04] {
                let a = put(u0, -d * 0.5 + v);
                let b = put(u1, -d * 0.5 + v);
                pipe(m, lk.frame, p3(a.x, a.y, z - 0.26), p3(b.x, b.y, z - 0.26), dia * 0.3);
            }
            m.el(Kind::Slab, "landing");
        }
        let step_up = rise * 0.5 / steps as f64;
        for (u_from, u_to, v, zb) in [
            (-w * 0.5 + land, w * 0.5 - land, va, z0),
            (w * 0.5 - land, -w * 0.5 + land, vb, zh),
        ] {
            m.el(Kind::Stair, "tower stair");
            let dir = if u_to > u_from { 1.0 } else { -1.0 };
            for i in 0..steps {
                let u = u_from + dir * (i as f64 + 0.5) * tread;
                let p = put(u, v);
                let l = along(p2(p.x - c * tread * 0.5, p.y - s * tread * 0.5),
                              p2(p.x + c * tread * 0.5, p.y + s * tread * 0.5));
                let up = zb + (i as f64 + 1.0) * step_up;
                m.block(lk.deck, &l, 0.0, l.l, -stair_w * 0.5, stair_w * 0.5, up - 0.05, up);
                // The riser, which closes the gap under the tread. A stair
                // of floating slabs is the clearest sign of a drawn stair.
                let (r0, r1) = if dir > 0.0 { (0.0, 0.05) } else { (l.l - 0.05, l.l) };
                m.el(Kind::Wall, "stair riser");
                m.block(lk.deck, &l, r0, r1, -stair_w * 0.5, stair_w * 0.5,
                        zb + i as f64 * step_up, up);
                m.el(Kind::Stair, "tower stair");
            }
            m.el(Kind::Beam, "stair stringer");
            for off in [-stair_w * 0.5 - 0.05, stair_w * 0.5 + 0.05] {
                let a = put(u_from, v + off);
                let b = put(u_to, v + off);
                pipe(m, lk.frame, p3(a.x, a.y, zb - 0.16), p3(b.x, b.y, zb + rise * 0.5 - 0.16), 0.075);
            }
            m.el(Kind::Railing, "stair rail");
            for off in [-stair_w * 0.5, stair_w * 0.5] {
                let a = put(u_from, v + off);
                let b = put(u_to, v + off);
                let n = max(3.0, (run / 1.3).floor()) as usize;
                for i in 0..=n {
                    let t = i as f64 / n as f64;
                    let q = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
                    m.drum(lk.trim, q.x, q.y, 0.022, zb + t * rise * 0.5, zb + t * rise * 0.5 + 1.10, 6);
                }
                pipe(m, lk.frame, p3(a.x, a.y, zb + 1.10), p3(b.x, b.y, zb + rise * 0.5 + 1.10), 0.024);
            }
        }
        m.check("stair.riser", step_up, 0.178, true);
        m.check("stair.riser.min", step_up, 0.102, false);
        m.check("stair.tread", tread, 0.279, false);
        m.check("stair.width", stair_w, 1.118, false);
        m.check("stair.flight", rise * 0.5, 3.658, true);
        // Headroom: the flights are in different halves of the plan and
        // the landings sit at the ends, so the only thing over a tread is
        // the storey above it, a whole rise up.
        m.check("stair.headroom", rise - 0.30, 2.032, false);
        m.el(Kind::Railing, "landing rail");
        for (u0, u1, z) in [(w * 0.5 - land - lap, w * 0.5, zh), (-w * 0.5, -w * 0.5 + land + lap, z1)] {
            let edge = [(u0, -d * 0.5), (u1, -d * 0.5), (u1, d * 0.5), (u0, d * 0.5)];
            for i in 0..4 {
                let a = put(edge[i].0, edge[i].1);
                let b = put(edge[(i + 1) % 4].0, edge[(i + 1) % 4].1);
                m.rail(lk.trim, a, b, z, 1.10, 1.2);
            }
        }
        // Where a slide may leave this landing, and which way.
        // Slides leave from the full landing, which is at one end of the
        // tower, and they leave facing away from the stair that feeds it.
        let out = turn + PI + rng.range(-0.75, 0.75);
        let p = put(-w * 0.5 - 0.1, rng.range(-d * 0.4, d * 0.4));
        starts.push((p3(p.x, p.y, z1 + 0.22), out));
        for hand in [-1.0, 1.0] {
            let p = put(-w * 0.5 + land * 0.5, hand * (d * 0.5 + 0.1));
            sides.push((p3(p.x, p.y, z1 + 0.22), turn + hand * PI * 0.5 + hand * 0.25));
        }
        if k >= 2 && levels > 3 {
            // Bracing in one side, where the stair is not.
            m.el(Kind::Beam, "tower bracing");
            let (u0, v0) = (posts[(k + 1) % 4].0, posts[(k + 1) % 4].1);
            let (u1, v1) = (posts[(k + 2) % 4].0, posts[(k + 2) % 4].1);
            let a = put(u0, v0);
            let b = put(u1, v1);
            pipe(m, lk.frame, p3(a.x, a.y, z1 - rise), p3(b.x, b.y, z1), dia * 0.26);
            pipe(m, lk.frame, p3(b.x, b.y, z1 - rise), p3(a.x, a.y, z1), dia * 0.26);
        }
    }
    // The lift, where rafts or a wheelchair have to come up.
    if lift {
        m.el(Kind::Elevator, "lift");
        let p = put(0.0, d * 0.5 - 1.1);
        m.cube(Mat::Glass, p.x - 1.0, p.y - 1.0, 0.0, p.x + 1.0, p.y + 1.0, top + 1.2);
        for q in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            m.el(Kind::Column, "lift post");
            m.drum(lk.frame, p.x + q.0, p.y + q.1, 0.07, 0.0, top + 1.4, 8);
        }
    }
    // The roof over the top landing.
    m.el(Kind::Roof, "tower roof");
    let hang = 0.6;
    let pitch = rng.range(0.25, 0.8);
    let ridge = top + 2.5 + pitch;
    let corners = [put(-w * 0.5 - hang, -d * 0.5 - hang), put(w * 0.5 + hang, -d * 0.5 - hang),
                   put(w * 0.5 + hang, d * 0.5 + hang), put(-w * 0.5 - hang, d * 0.5 + hang)];
    let mid0 = put(0.0, -d * 0.5 - hang);
    let mid1 = put(0.0, d * 0.5 + hang);
    let roof = lk.trim;
    m.quad(roof, p3(corners[0].x, corners[0].y, top + 2.5), p3(mid0.x, mid0.y, ridge),
           p3(mid1.x, mid1.y, ridge), p3(corners[3].x, corners[3].y, top + 2.5));
    m.quad(roof, p3(mid0.x, mid0.y, ridge), p3(corners[1].x, corners[1].y, top + 2.5),
           p3(corners[2].x, corners[2].y, top + 2.5), p3(mid1.x, mid1.y, ridge));
    m.el(Kind::Column, "roof post");
    for q in posts.iter() {
        let p = put(q.0, q.1);
        m.drum(lk.frame, p.x, p.y, dia * 0.34, top + 0.4, top + 2.5, 8);
    }
    claim.block(p3(at.x - w * 0.5 - 0.4, at.y - d * 0.5 - 0.4, -1.0), p3(at.x + w * 0.5 + 0.4, at.y + d * 0.5 + 0.4, top + 2.6), who);
    (Tow { at, w, d, levels, rise, top, stair_w, columns: dia, load, sides }, starts)
}

// ====================================================================
//  one slide tower on a small site
// ====================================================================

/// The catalogue type "water-slide": one stair tower, the slides that leave
/// it, their supports, their landings, the deck between them and the way
/// back to the foot of the stair.
pub fn site(m: &mut Model, size: f64, platforms: usize, rng: &mut Rng) -> f64 {
    let lk = crate::slides::look(rng);
    let rise = rng.range(2.55, 2.95);
    // How many rides this site is for. A small one is a single flume, which
    // is what most pools in the world actually have.
    let want = limit(1.0 + (size - 0.60) * 5.4, 1.0, 9.0).floor() as usize;
    let levels = if platforms > 0 {
        platforms
    } else {
        max(3.0, min(3.0 + size * 3.0, 9.0)).floor() as usize
    };
    m.storeys.clear();
    for k in 0..levels + 1 {
        m.storeys.push(Storey { level: k as f64 * rise, height: rise });
    }
    m.occ = Occ::Assembly;
    let room = 34.0 + 22.0 * levels as f64 * max(size, 0.6);
    m.el(Kind::Terrain, "ground");
    m.drum(Mat::Grass, 0.0, 0.0, room + 60.0, -0.8, -0.03, 72);
    let mut claim = Claim::new(room + 50.0, -3.0, levels as f64 * rise + 22.0, 1.0);
    claim.exact = true;
    // The families on this site. The first is always a plain open flume:
    // the slide that every pool starts with and the one that has to be
    // right before anything else is worth drawing.
    let mut want_fam: Vec<Family> = vec![Family::Body];
    let pool: Vec<Family> = vec![
        Family::Tube, Family::Tube2, Family::Racer, Family::Speed, Family::Raft,
        Family::Bowl, Family::Body, Family::Lightline, Family::Funnel, Family::Wide,
        Family::Snake, Family::Boomerang, Family::Constrictor, Family::Capsule,
        Family::Spiral, Family::Zerog, Family::Saucer, Family::Dropout,
    ];
    while want_fam.len() < want {
        want_fam.push(pool[rng.below(pool.len())]);
    }
    let lift = want_fam.iter().any(|f| kindly(*f).craft > 15.0);
    let stair_w = rng.range(1.25, 1.95);
    let (tw, starts) = tower(m, p2(0.0, 0.0), rng.range(0.0, TAU), levels, rise, stair_w, lift, &lk, &mut claim, 5, rng);
    let hold = len(p3(tw.w, tw.d, 0.0)) * 0.6 + 2.5;
    // Each ride is designed, then built, in turn: a later one has to keep
    // clear of every earlier one, and of every mast already standing.
    let mut masts = Masts::new();
    let mut rides: Vec<Ride> = Vec::new();
    let mut exits: Vec<Exit> = Vec::new();
    let mut mouldings = 0;
    let mut unheld = 0;
    let mut tried = 0;
    let mut lost = [0usize; 14];
    let ground = |_x: f64, _y: f64| 0.0;
    let mut use_start: Vec<usize> = (0..starts.len()).collect();
    for (n, fam) in want_fam.iter().enumerate() {
        let k = kindly(*fam);
        // From a platform high enough for the family and not yet used.
        // Which platform. The first slide goes to the one nearest the fall
        // of the real slide it is laid beside; the rest take what is left.
        let mut aim_z = 0.0;
        if n == 0 {
            for q in REAL.iter() {
                if q.family == *fam {
                    // Where the maker publishes a band, aim at the middle
                    // of it, not at its bottom edge.
                    aim_z = if q.fall_hi > q.fall { (q.fall + q.fall_hi) * 0.5 } else { q.fall } + 1.15;
                    break;
                }
            }
        }
        let mut best: Option<usize> = None;
        let mut near_z = 1.0e9;
        for (i, s) in use_start.iter().enumerate() {
            let z = starts[*s].0.z;
            if z < k.fall.0 * 0.8 || z > k.fall.1 * 1.7 {
                continue;
            }
            if aim_z > 0.0 {
                if abs(z - aim_z) < near_z {
                    near_z = abs(z - aim_z);
                    best = Some(i);
                }
                continue;
            }
            best = Some(i);
            if rng.chance(0.5) {
                break;
            }
        }
        let si = match best {
            Some(i) => use_start.remove(i),
            None => continue,
        };
        let (from, head) = starts[si];
        let _ = si;
        let ask = Ask {
            family: *fam,
            from,
            head,
            ground: 0.0,
            room,
            hold,
            walls: None,
            aim: None,
            lanes: 0, docks: Vec::new(), land: None, pads: Vec::new(), field: None, deep: 0.0, tight: false,
        };
        let who = 10 + n as u16;
        // The first slide is the reason for the tower, so it is sought longer.
        for _ in 0..if n == 0 { 12 } else { 4 } {
            let (got, t) = design(&ask, &claim, who, rng, 55);
            tried += t.tried;
            for i in 0..14 {
                lost[i] += t.lost[i];
            }
            let Some(r) = got else { continue };
            // On paper first: every joint held, and air between all masts and
            // all slides. What does not pass is not built.
            let mut held = None;
            for _ in 0..6 {
                let start = *rng;
                let mut paper = Model::new();
                paper.lod = 1;
                let (mut some, mut kept) = (masts.clone(), claim.clone());
                let p = build(&mut paper, &r, &lk, &ground, &mut some, &mut kept, who, rng);
                if p.unheld > 0 {
                    continue;
                }
                some.size();
                rides.push(r.clone());
                let gap = clearances(&rides, &some);
                rides.pop();
                if gap >= 0.60 {
                    held = Some(start);
                    break;
                }
            }
            let Some(start) = held else {
                lost[2] += 1;
                continue;
            };
            let mut same = start;
            let rng = &mut same;
            let p = build(m, &r, &lk, &ground, &mut masts, &mut claim, 10 + n as u16, rng);
            mouldings += p.mouldings;
            unheld += p.unheld;
            exits.push(p.exit);
            rides.push(r);
            masts.size();
            for k in masts.list.iter() {
                claim.pole(k.at, max(k.dia * 0.5 + 0.02, 0.36), k.top(), who);
                if let Some(t) = k.twin {
                    claim.pole(t, max(k.dia * 0.5 + 0.02, 0.36), k.top(), who);
                }
            }
            break;
        }
    }
    let (props, fat, worst_load, pad) = masts.draw(m, &lk, &mut claim, 60, rng);
    // The deck: paving under the tower and round every landing, so that the
    // way from the water back to the stair is dry and has no step in it.
    let wet: Vec<([f64; 2], [f64; 2], [f64; 2])> =
        exits.iter().map(|e| ([e.at.x, e.at.y], [e.out.x, e.out.y], [e.half.x, e.half.y])).collect();
    let inside = move |x: f64, y: f64| -> f64 {
        let mut v: f64 = -1.0e9;
        for (c, u, h) in wet.iter() {
            let (dx, dy) = (x - c[0], y - c[1]);
            let a = dx * u[0] + dy * u[1];
            let b = -dx * u[1] + dy * u[0];
            v = max(v, min(h[0] - abs(a), h[1] - abs(b)));
        }
        v
    };
    let near_tower = move |x: f64, y: f64| -> f64 { 9.0 - root(x * x + y * y) };
    m.el(Kind::Slab, "deck");
    let f = crate::slides::field(-room - 8.0, -room - 8.0, room + 8.0, room + 8.0, 0.8,
        &|x, y| min(max(near_tower(x, y), inside(x, y) + 3.4), -inside(x, y)));
    crate::slides::graded(m, lk.deck, &f, &|_| 0.0);
    // A path from every landing back to the foot of the stair.
    let mut walks = 0;
    for e in exits.iter() {
        m.el(Kind::Road, "way back to the stair");
        let from = e.step_out;
        let n = 14;
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            let at = |t: f64| p2(lerp(from.x, 0.0, smooth(t)), lerp(from.y, 0.0, smooth(t)));
            let l = along(at(t0), at(t1));
            m.block(Mat::Paving, &l, 0.0, l.l, -1.2, 1.2, -0.02, 0.014);
        }
        walks += 1;
    }
    // Trees and lamps, where no slide, pool, mast or path is.
    let mut plants = 0;
    for _ in 0..(60.0 * size) as usize {
        let a = rng.range(0.0, TAU);
        let rr = rng.range(14.0, room + 32.0);
        let (x, y) = (rr * cos(a), rr * sin(a));
        if inside(x, y) > -2.5 || near_tower(x, y) > -2.0 || !claim.free(p3(x, y, 3.0), 3.2, 62) {
            continue;
        }
        m.leaves = 0;
        m.tree(x, y, 0.0, rng.range(4.0, 11.0), rng.below(3) as u8, rng);
        claim.mark(p3(x, y, 3.0), 2.8, 62);
        plants += 1;
    }
    // ---- what it is, in numbers -----------------------------------
    let (mut flow_all, mut hour_all, mut long_all) = (0.0, 0.0, 0.0);
    let (mut fastest, mut hardest) = (0.0f64, 0.0f64);
    for r in rides.iter() {
        flow_all += flow(r);
        hour_all += capacity(r);
        long_all += r.long() * r.lanes as f64;
        fastest = max(fastest, r.heavy.top);
        hardest = max(hardest, r.heavy.peak);
    }
    m.fact("Tower", format!(
        "{} landings {} m apart, {} m to the top, a stair {} m wide, columns {} mm for {} kN",
        tw.levels, (tw.rise * 100.0).floor() / 100.0, tw.top.floor(),
        (tw.stair_w * 100.0).floor() / 100.0, (tw.columns * 1000.0) as i64, tw.load as i64));
    say_rides(m, &rides, &exits);
    m.fact("Supports", format!(
        "{} masts under {} mouldings, the biggest {} mm across carrying {} kN on a pad {} m square; sized by S275 yield with a factor of 1.5, by Euler buckling with 1.8, arms by bending, pads against overturning with 1.5",
        props, mouldings, (fat * 1000.0) as i64, worst_load as i64, (pad * 10.0).floor() / 10.0));
    // Laid beside a real one, figure by figure. The first slide of every
    // site is the plain open flume, and that is the one the table is for.
    for r in rides.iter() {
        let mut found: Option<&Real> = None;
        for q in REAL.iter() {
            if q.family == r.kind {
                found = Some(q);
                break;
            }
        }
        if let Some(q) = found {
            beside(m, r, q);
            break;
        }
    }
    m.fact("Water", format!("{} litres a second over {} slides, {} m of flume in all", flow_all as i64, rides.len(), long_all as i64));
    m.fact("Capacity", format!("{} riders an hour", hour_all as i64));
    m.fact("Structure", format!(
        "Calculated, not assumed. Every mast is sized against the yield of grade S275 with a factor of 1.5 and against Euler buckling with a factor of 1.8 at an effective length of twice the mast, over a ladder of circular hollow sections that are really rolled. A mast is sized for what pushes it sideways as well as what presses it down: wind at 0.6 kN per square metre on the face of the shell it carries, and the side load the worst bend of that ride throws out of it, both as a bending moment added to the axial stress. The tower columns take the wind on the whole face of the tower as a couple between the windward and leeward pairs. Every arm is sized by the bending moment of its load at its reach, against the same yield with the same factor. Every pad is sized against overturning with a factor of 1.5, with the resultant kept inside the middle third and the ground never pressed past 150 kPa, concrete at 24 kN per cubic metre. {} masts were sized this way. The tower columns take the weight of a full landing at 4 people a square metre and are sized by the same two checks. No part of this is a code of practice and none is claimed; the sums are the engine's own and are stated in the rule table",
        props));
    m.fact("Search", format!("{} lines tried; thrown away: {}", tried, lost_words(&lost)));
    m.fact("Grounds", format!("{} ways back from the water to the stair, {} trees", walks, plants));
    // ---- the tests -------------------------------------------------
    m.check("slide.built", rides.len() as f64, 1.0, false);
    m.check("slide.held", unheld as f64, 0.0, true);
    m.check("slide.speed", fastest, 18.0, true);
    m.check("slide.force", hardest, 2.6, true);
    m.check("park.path", if walks == exits.len() { 1.0 } else { 0.0 }, 1.0, false);
    let gap = clearances(&rides, &masts);
    m.fact("Clearance", format!("the nearest two things come is {} m", (gap * 100.0).floor() / 100.0));
    m.check("slide.clear", gap, 0.60, false);
    wanted(m, &rides, &exits, props, unheld, gap);
    // Where a rider's eye is, half way down the first slide.
    if let Some(r) = rides.first() {
        let i = r.at.len() / 2;
        let e = r.at[i];
        let f = axes(&r.at, &r.bank)[i];
        let eye = add(e, mul(f.2, 0.95));
        let to = add(eye, mul(f.0, 8.0));
        m.fact("Lookout", format!("{},{},{},{},{},{}",
            (eye.x * 100.0).floor() / 100.0, (eye.y * 100.0).floor() / 100.0, (eye.z * 100.0).floor() / 100.0,
            (to.x * 100.0).floor() / 100.0, (to.y * 100.0).floor() / 100.0, (to.z * 100.0).floor() / 100.0));
    }
    m.focus = Some([-room, -room, 0.0, room, room, tw.top + 6.0]);
    tw.top + 3.0
}

fn lost_words(lost: &[usize; 14]) -> String {
    let mut out = String::new();
    for i in 0..14 {
        if lost[i] == 0 {
            continue;
        }
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(&format!("{} {}", lost[i], why(i)));
    }
    if out.is_empty() {
        out.push_str("none");
    }
    out
}

/// How near any two parts of the whole site come to each other: every ride
/// against every other, and every ride against every mast.
/// Whether an arm from a mast to a slide passes under or through nothing
/// that belongs to somebody else.
fn arm_free(claim: &Claim, at: V2, to: V3, z: f64, who: u16) -> bool {
    let long = dist2(at, p2(to.x, to.y));
    let n = ceil(long / 0.6) as usize;
    for i in 1..n {
        let t = i as f64 / n as f64;
        // Near its own mast the claim is the mast's.
        if t * long < 0.7 {
            continue;
        }
        if !claim.free(p3(lerp(at.x, to.x, t), lerp(at.y, to.y, t), z - 0.1), 0.25, who) {
            return false;
        }
    }
    true
}

/// Whether a tie from a mast to the ground crosses nothing on its way.
fn brace_free(claim: &Claim, top: V3, toe: V3) -> bool {
    let n = max(4.0, ceil(len(sub(top, toe)) / 0.5)) as usize;
    for i in 0..=n {
        let t = lerp(0.22, 0.97, i as f64 / n as f64);
        if !claim.free(p3(lerp(top.x, toe.x, t), lerp(top.y, toe.y, t), lerp(top.z, toe.z, t)), 0.25, 0) {
            return false;
        }
    }
    true
}

pub fn clearances(rides: &Vec<Ride>, masts: &Masts) -> f64 {
    let mut worst: f64 = 99.0;
    for a in 0..rides.len() {
        let ka = kindly(rides[a].kind);
        for b in a + 1..rides.len() {
            let kb = kindly(rides[b].kind);
            let want = ka.envelope() + kb.envelope();
            // Two points on a line are no farther apart than the line between
            // them is long, so where it is far away the next points cannot be
            // the nearest and are passed over. Nothing nearer is missed.
            let line = &rides[b].at;
            let hop = max(line.windows(2).fold(0.0, |v: f64, w| max(v, len(sub(w[0], w[1])))), 0.1) * 2.0;
            for p in rides[a].at.iter().step_by(2) {
                let mut i = 0;
                while i < line.len() {
                    let d = len(sub(*p, line[i])) - want;
                    if d < worst {
                        worst = d;
                    }
                    i += 2 + 2 * ((d - worst) / hop) as usize;
                }
            }
        }
        // And against the masts, leaving out the one that holds it.
        for m in masts.list.iter() {
            let mut own = false;
            for arm in m.arms.iter() {
                for p in rides[a].at.iter() {
                    if len(sub(*p, arm.to)) < 0.3 {
                        own = true;
                    }
                }
            }
            if own {
                continue;
            }
            for p in rides[a].at.iter().step_by(2) {
                if p.z > m.top() + 0.2 {
                    continue;
                }
                let d = len(p3(p.x - m.at.x, p.y - m.at.y, 0.0)) - ka.envelope() - m.dia * 0.5;
                if d < worst {
                    worst = d;
                }
            }
        }
    }
    worst
}

/// What each ride is, in the words a park would print beside it.
pub fn say_rides(m: &mut Model, rides: &Vec<Ride>, exits: &Vec<Exit>) {
    for (i, r) in rides.iter().enumerate() {
        let k = kindly(r.kind);
        let end = match exits.get(i).map(|e| e.kind) {
            Some(Ending::Trough) => "a trough with a water brake",
            Some(Ending::Freefall) => "open air over deep water",
            Some(Ending::Park) => "a pool of the park",
            _ => "a splash pool",
        };
        m.fact(&format!("Slide {}", i + 1), format!(
            "{}{}, {} m long, {} m of fall, {} per cent average, {} m a second at the fastest, {} g at the worst, {} seconds, turns {} degrees in {} changes of hand and {} falls, EN 1069-1 type {}, ends in {}{}",
            k.name,
            if r.lanes > 1 { format!(", {} lanes", r.lanes) } else { String::new() },
            r.long() as i64, (r.fall() * 10.0).floor() / 10.0, (r.slope() * 100.0).floor(),
            (r.heavy.top * 10.0).floor() / 10.0, (r.heavy.peak * 100.0).floor() / 100.0,
            r.heavy.time as i64, (r.turned * 57.3).floor(), r.swaps, r.drops,
            k.en_type(r.heavy.top, r.fall()), end,
            if k.tall > 0.01 { format!(", {} cm to ride", (k.tall * 100.0) as i64) } else { String::new() }));
    }
}

/// The graded tests: would somebody want to ride this, and would the person
/// who has to sign for it believe the drawing?
pub fn wanted(m: &mut Model, rides: &Vec<Ride>, exits: &Vec<Exit>, props: usize, unheld: usize, gap: f64) {
    let mut marks: Vec<(String, f64)> = Vec::new();
    let mut add_mark = |name: &str, got: f64| marks.push((name.to_string(), limit(got, 0.0, 1.0)));
    // Is there anything here at all?
    add_mark("there is a ride", if rides.is_empty() { 0.0 } else { 1.0 });
    // Does every ride stand up?
    add_mark("every shell is held", if props > 0 && unheld == 0 { 1.0 } else if props > 0 { 0.4 } else { 0.0 });
    add_mark("nothing touches anything", limit(gap / 0.6, 0.0, 1.0));
    // Is it worth climbing for? A ride of twenty seconds and a few turns is.
    let mut worth = 0.0;
    for r in rides.iter() {
        let t = limit(r.heavy.time / 25.0, 0.0, 1.0);
        let turn = limit(r.turned / 9.0, 0.0, 1.0);
        let hand = limit(r.swaps as f64 / 3.0, 0.0, 1.0);
        worth += (t + turn + hand) / 3.0;
    }
    add_mark("worth the climb", worth / max(rides.len() as f64, 1.0));
    // Is every ride a different shape, not a different colour?
    let mut apart = 0.0;
    let mut pairs = 0.0;
    for a in 0..rides.len() {
        for b in a + 1..rides.len() {
            let d = abs(rides[a].turned - rides[b].turned) / 6.0
                + abs(rides[a].long() - rides[b].long()) / 60.0
                + abs(rides[a].fall() - rides[b].fall()) / 8.0
                + abs(rides[a].swaps as f64 - rides[b].swaps as f64) / 3.0
                + abs(rides[a].drops as f64 - rides[b].drops as f64) / 2.0;
            apart += limit(d / 2.0, 0.0, 1.0);
            pairs += 1.0;
        }
    }
    add_mark("no two the same shape", if pairs < 0.5 { 1.0 } else { apart / pairs });
    // Can everybody get out of the water and back to the stair?
    add_mark("a way out of every landing", if exits.len() == rides.len() && !rides.is_empty() { 1.0 } else { 0.0 });
    let mut total = 0.0;
    let mut words = String::new();
    for (n, v) in marks.iter() {
        total += *v;
        if !words.is_empty() {
            words.push_str(", ");
        }
        words.push_str(&format!("{} {}", n, (v * 100.0).floor() as i64));
    }
    let score = total / max(marks.len() as f64, 1.0);
    m.fact("Would somebody want it", format!("{} out of 100. {}", (score * 100.0).floor() as i64, words));
    m.check("want.slide", score, 0.60, false);
}

// ====================================================================
//  beside a real one
// ====================================================================

/// A real slide, as its maker or its park publishes it. Only figures that
/// are really published are filled in; a zero means nobody published one and
/// nothing is claimed. Where the source gives a range rather than a figure,
/// the middle of the range is used and the note says so.
///
/// These are data, not special cases: a slide built "after" one of them goes
/// through exactly the same rules, the same forward march and the same
/// limits as a slide built from a seed. The only thing the entry does is
/// choose the family and set the fall and the length the search aims at.
pub struct Real {
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    /// Fall from the start to the water, in metres.
    pub fall: f64,
    /// Length of flume, in metres.
    pub long: f64,
    /// Average slope, as a share.
    pub slope: f64,
    /// Greatest speed, in metres a second.
    pub speed: f64,
    /// Riders an hour.
    pub hour: f64,
    /// Inside of the flume, in millimetres.
    pub bore: f64,
    /// The top of the published range, where the maker publishes a range
    /// and not one number. A maker sells a section, not a slide: the
    /// figures that come with it are bands, and a design that sits inside
    /// the band is not off by anything. Comparing against the middle of a
    /// band and calling the distance an error is a made up failure.
    /// Zero means the figure beside it is a single published number.
    pub fall_hi: f64,
    pub long_hi: f64,
    pub slope_hi: f64,
    /// True when the speed above is a ceiling the type may not pass, not a
    /// speed anybody measured. Coming in under a ceiling is right, not
    /// twenty per cent wrong.
    pub speed_is_cap: bool,
    pub note: &'static str,
    pub source: &'static str,
}

pub const REAL: [Real; 7] = [
    Real {
        id: "open-1200", name: "a 1200 mm open body flume", family: Family::Body,
        fall: 6.0, long: 60.0, slope: 0.10, speed: 8.0, hour: 0.0, bore: 1200.0,
        fall_hi: 15.0, long_hi: 100.0, slope_hi: 0.13, speed_is_cap: true,
        note: "no throughput is published for this section, so ours is only reported; the makers publish ranges, not one slide: a start height of 1.5 m to over 15 m, a length of 40 to 100 m, a gradient of 10 to 12 per cent for a slide of this type and up to 8 m/s. The middle of each range is used here",
        source: "Aquarena tube slides product page; Pol-Glass tube slide catalogue, which gives an optimal length of 60 to 100 m and an average slope of 10 to 13 per cent for its 1000 and 1200 mm sections",
    },
    Real {
        id: "tube-1200", name: "a 1200 mm enclosed tube", family: Family::Tube,
        fall: 6.0, long: 60.0, slope: 0.10, speed: 8.0, hour: 220.0, bore: 1200.0,
        fall_hi: 15.0, long_hi: 100.0, slope_hi: 0.13, speed_is_cap: true,
        note: "optimal length 60 to 100 m and average slope 10 to 13 per cent, middles used; curve radii of 3.0, 4.25 and 6.0 m are the ones the section is really moulded in",
        source: "Pol-Glass tube slide catalogue; Van Egdom Tube 1200, inside diameter 1200 mm, curves in 3000, 4250 and 6000 mm radii",
    },
    Real {
        id: "tube-1500", name: "a 1500 mm inner tube slide", family: Family::Tube2,
        fall: 6.0, long: 80.0, slope: 0.09, speed: 0.0, hour: 625.0, bore: 1500.0,
        fall_hi: 15.0, long_hi: 200.0, slope_hi: 0.13, speed_is_cap: false,
        note: "length 80 to 200 m and 250 to 1000 riders an hour, middles used; start height about 6 m to over 15 m",
        source: "Aquarena tube slides product page",
    },
    Real {
        id: "cone-18", name: "an 18 m cone for a round raft", family: Family::Funnel,
        fall: 15.0, long: 0.0, slope: 0.0, speed: 8.9, hour: 720.0, bore: 0.0,
        fall_hi: 0.0, long_hi: 0.0, slope_hi: 0.0, speed_is_cap: false,
        note: "the published figures are the speed, the capacity, the 45 degree maximum vertical angle and 2 to 6 riders on a round tube; the fall is ours, from the cone the ride needs",
        source: "Wikipedia on the Tornado ride class: 20 mph, that is 32 km/h, 720 riders an hour, maximum vertical angle 45 degrees",
    },
    Real {
        id: "bowl-18", name: "an 18 m bowl with a hole in the floor", family: Family::Dropout,
        fall: 14.0, long: 0.0, slope: 0.0, speed: 0.0, hour: 0.0, bore: 0.0,
        fall_hi: 0.0, long_hi: 0.0, slope_hi: 0.0, speed_is_cap: false,
        note: "only the bowl across and the four riders are published; everything else here is ours",
        source: "ProSlide BehemothBOWL 60 product page: a bowl of about 18 m across, up to 4 riders",
    },
    Real {
        id: "speed-41", name: "a 41 m speed slide", family: Family::Speed,
        fall: 41.0, long: 0.0, slope: 0.0, speed: 0.0, hour: 0.0, bore: 0.0,
        fall_hi: 0.0, long_hi: 0.0, slope_hi: 0.0, speed_is_cap: false,
        note: "the height is published as 135 ft; the length, the slope and the speed are not, so they are ours",
        source: "Wikipedia on Beach Park, Fortaleza: Insano, 135 ft, about 41 m, built 1997",
    },
    Real {
        id: "snake-281", name: "a 281 m enclosed tube", family: Family::Snake,
        fall: 24.0, long: 281.0, slope: 0.0, speed: 0.0, hour: 0.0, bore: 0.0,
        fall_hi: 0.0, long_hi: 0.0, slope_hi: 0.0, speed_is_cap: false,
        note: "the length is published; the fall is ours, from the slope the family is built to",
        source: "Wikipedia on Therme Erding: the longest of the 20 slides in its Galaxy area is 281 m",
    },
];

pub fn real_by(id: &str) -> Option<&'static Real> {
    for r in REAL.iter() {
        if r.id == id {
            return Some(r);
        }
    }
    None
}

/// Lays a built ride beside the real one it was calibrated on, figure by
/// figure, and says how far off each one is. More than 15 per cent off is a
/// failed test, not a footnote.
pub fn beside(m: &mut Model, r: &Ride, real: &Real) -> f64 {
    let k = kindly(r.kind);
    let mut worst: f64 = 0.0;
    let mut words = String::new();
    let tidy = |x: f64| (x * 10.0).floor() / 10.0;
    // low is the published figure, or the bottom of the published band.
    // high is zero where one number is published, and the top of the band
    // where a range is. cap means the figure is a ceiling, not a value.
    let mut row = |what: &str, low: f64, high: f64, cap: bool, got: f64, unit: &str,
                   worst: &mut f64, words: &mut String| {
        if !words.is_empty() {
            words.push_str("; ");
        }
        if low < 1e-6 {
            words.push_str(&format!("{}: not published, ours {} {}", what, tidy(got), unit));
            return;
        }
        if cap {
            let off = if got <= low { 0.0 } else { (got - low) / low };
            *worst = max(*worst, off);
            words.push_str(&format!("{}: at most {} {} is allowed, ours {} {}, {}",
                what, tidy(low), unit, tidy(got), unit,
                if off <= 0.0 { String::from("inside it") } else { format!("{} per cent over", (off * 100.0).floor()) }));
            return;
        }
        if high > low {
            let off = if got < low { (low - got) / low } else if got > high { (got - high) / high } else { 0.0 };
            *worst = max(*worst, off);
            words.push_str(&format!("{}: published {} to {} {}, ours {} {}, {}",
                what, tidy(low), tidy(high), unit, tidy(got), unit,
                if off <= 0.0 { String::from("inside the range") } else { format!("{} per cent outside it", (off * 100.0).floor()) }));
            return;
        }
        let off = abs(got - low) / low;
        *worst = max(*worst, off);
        words.push_str(&format!("{}: real {} {}, ours {} {}, {} per cent off",
            what, tidy(low), unit, tidy(got), unit, (off * 100.0).floor()));
    };
    row("fall", real.fall, real.fall_hi, false, r.fall(), "m", &mut worst, &mut words);
    row("length", real.long, real.long_hi, false, r.long(), "m", &mut worst, &mut words);
    row("average slope", real.slope * 100.0, real.slope_hi * 100.0, false,
        r.slope() * 100.0, "per cent", &mut worst, &mut words);
    row("top speed", real.speed, 0.0, real.speed_is_cap, r.heavy.top, "m/s", &mut worst, &mut words);
    row("riders an hour", real.hour, 0.0, false, capacity(r), "", &mut worst, &mut words);
    row("inside the flume", real.bore, 0.0, false, k.rad * 2000.0, "mm", &mut worst, &mut words);
    m.fact("Beside a real one", format!("After {}. {}. Source: {}. Note: {}",
        real.name, words, real.source, real.note));
    m.check("slide.beside", worst, 0.15, true);
    worst
}

// ====================================================================
//  tests
// ====================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn try_one(f: Family, high: f64, seed: u64) -> (Option<Ride>, Tally) {
        let mut rng = Rng::new(seed);
        let claim = Claim::new(160.0, -3.0, high + 14.0, 1.0);
        let ask = Ask {
            family: f,
            from: p3(4.0, 0.0, high),
            head: 0.0,
            ground: 0.0,
            room: 110.0,
            hold: 7.0,
            walls: None,
            aim: None,
            lanes: 0, docks: Vec::new(), land: None, pads: Vec::new(), field: None, deep: 0.0, tight: false,
        };
        let (got, t) = design(&ask, &claim, 11, &mut rng, 60);
        (got, t)
    }

    fn words(t: &Tally) -> String {
        let mut out = String::new();
        for i in 0..14 {
            if t.lost[i] > 0 {
                out.push_str(&format!("{}x {} / ", t.lost[i], why(i)));
            }
        }
        out.push_str(&t.miss());
        out
    }

    #[test]
    fn a_plain_body_flume_is_found() {
        let (got, t) = try_one(Family::Body, 9.0, 1);
        assert!(got.is_some(), "no line in {} tries: {}", t.tried, words(&t));
        let r = got.unwrap();
        assert!(r.long() > 40.0, "only {} m long", r.long());
        assert!(r.turned > 3.0, "only {} radians of turn", r.turned);
    }

    #[test]
    fn a_body_flume_is_found_from_most_seeds() {
        let mut found = 0;
        let mut last = String::new();
        for s in 1..13u64 {
            let (got, t) = try_one(Family::Body, 7.0 + (s % 5) as f64, s);
            if got.is_some() {
                found += 1;
            } else {
                last = words(&t);
            }
        }
        assert!(found >= 10, "only {} of 12 seeds found a line; last: {}", found, last);
    }

    #[test]
    fn every_family_is_found_at_a_height_that_suits_it() {
        let mut bad: Vec<String> = Vec::new();
        for f in FAMILIES.iter() {
            let k = kindly(*f);
            let high = lerp(k.fall.0, k.fall.1, 0.45) + 1.2;
            let mut any = false;
            for s in 1..5u64 {
                if try_one(*f, high, s).0.is_some() {
                    any = true;
                    break;
                }
            }
            if !any {
                let (_, t) = try_one(*f, high, 1);
                bad.push(format!("{} at {:.0} m: {}", k.id, high, words(&t)));
            }
        }
        assert!(bad.is_empty(), "families with no line: {}", bad.join(" ;; "));
    }

    #[test]
    fn a_found_line_keeps_every_limit() {
        let (got, _) = try_one(Family::Body, 9.0, 3);
        let r = got.expect("no line");
        let k = kindly(r.kind);
        let lim = loosen(&k);
        assert!(r.heavy.ok && r.light.ok, "a rider fails on a line that was kept");
        assert!(r.heavy.top <= lim.speed + 1e-6, "{} m/s past the ceiling", r.heavy.top);
        assert!(r.heavy.peak <= lim.force + 1e-6, "{} g past the limit", r.heavy.peak);
        // And it does not run into itself.
        let want = k.stack();
        let skip = (3.4 * k.envelope() / r.step).floor() as usize + 2;
        for i in 0..r.at.len() {
            let mut j = i + skip;
            while j < r.at.len() {
                assert!(len(sub(r.at[i], r.at[j])) >= want - 0.6,
                        "the line comes within {} m of itself", len(sub(r.at[i], r.at[j])));
                j += 1;
            }
        }
    }

    #[test]
    fn the_shapes_of_many_seeds_are_not_the_same() {
        let mut shapes: Vec<(f64, f64, usize, usize)> = Vec::new();
        for s in 1..17u64 {
            if let (Some(r), _) = try_one(Family::Body, 9.0, s) {
                shapes.push((r.turned, r.long(), r.swaps, r.drops));
            }
        }
        assert!(shapes.len() >= 12, "only {} of 16 seeds gave a line", shapes.len());
        let mut same = 0;
        for a in 0..shapes.len() {
            for b in a + 1..shapes.len() {
                let d = abs(shapes[a].0 - shapes[b].0) / 6.0
                    + abs(shapes[a].1 - shapes[b].1) / 40.0
                    + abs(shapes[a].2 as f64 - shapes[b].2 as f64) / 3.0;
                if d < 0.18 {
                    same += 1;
                }
            }
        }
        let pairs = shapes.len() * (shapes.len() - 1) / 2;
        assert!(same * 6 < pairs, "{} of {} pairs of seeds are the same shape", same, pairs);
    }

    #[test]
    fn a_mast_and_its_pad_are_sized_by_the_sums() {
        // A heavier load needs a fatter mast, and a longer reach a bigger pad.
        let (small, _) = column_size(20.0, 6.0);
        let (big, _) = column_size(220.0, 6.0);
        assert!(big > small, "a heavier load got no fatter a mast");
        let (tall, _) = column_size(20.0, 16.0);
        assert!(tall > small, "a taller mast did not grow against buckling");
        let (near, _) = footing_size(40.0, 20.0);
        let (far, _) = footing_size(40.0, 160.0);
        assert!(far > near, "a bigger moment got no bigger a pad");
        // And the pad it gives really does hold the moment it was given.
        let (b, deep) = footing_size(60.0, 150.0);
        let weight = b * b * deep * 24.0;
        assert!((weight + 60.0) * b * 0.5 >= 150.0 * 1.5 - 1e-6, "the pad it chose turns over");
        assert!((weight + 60.0) / (b * b) <= 150.0 + 1e-6, "the pad it chose presses the ground too hard");
    }
}


// Grid routes and landing troughs use the same public API as existing games.
#[path = "landing.rs"]
mod grid;
pub use grid::{course, landing, mood, turn, Course, Landing, Mood, AHEAD, BESIDE, DEEP, LEAST, PROFILE, STEEP};
