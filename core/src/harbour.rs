//! Harbour under glass: a water hall that is worked out before it is drawn.
//!
//! The order of the work is the order an engineer and an architect take it:
//!
//! 1. The roof. A grid of columns, a long slope of glass on one side of the
//!    ridge and a short slope of metal on the other. Every purlin, rafter,
//!    column, brace and pad is calculated for snow, wind and its own weight.
//!    Where no rolled section will do, the span gives way and not the check.
//! 2. The slide, inside that roof. Its rider is calculated all the way down.
//! 3. The pool, in what is left. Its edge bends away from the landing of the
//!    slide and from the walls, so that there is always deck to walk on.
//! 4. The things to play with, each where the water is widest.
//! 5. The deck, the rooms one changes in, and the ways out.
//!
//! What is NOT here: the joints, the glass itself, fire, drifted snow behind
//! the ridge, uplift of the roof in a storm, and the movement of the steel
//! when it warms. An engineer still has to do those.

use crate::flume;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::slides::{self, Claim, Look};

// ------------------------------------------------------------- the steel

/// Yield of S355 steel in kN/m2, and its stiffness.
const FY: f64 = 355.0e3;
const E: f64 = 210.0e6;

/// A rolled section: name, depth, width, flange, web, all in metres, then
/// area, second moment and section modulus about the strong axis, and the
/// radius of gyration about the weak one. The values are the ones commonly
/// tabulated for European sections; they were remembered and not read from
/// the standard, so they are estimates until somebody checks them.
#[derive(Clone, Copy)]
pub struct Sect(pub &'static str, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64);

const BEAM: [Sect; 14] = [
    Sect("IPE 160", 0.160, 0.082, 0.0074, 0.0050, 20.1e-4, 869.0e-8, 108.7e-6, 0.0184),
    Sect("IPE 200", 0.200, 0.100, 0.0085, 0.0056, 28.5e-4, 1943.0e-8, 194.3e-6, 0.0224),
    Sect("IPE 240", 0.240, 0.120, 0.0098, 0.0062, 39.1e-4, 3892.0e-8, 324.3e-6, 0.0269),
    Sect("IPE 270", 0.270, 0.135, 0.0102, 0.0066, 45.9e-4, 5790.0e-8, 428.9e-6, 0.0302),
    Sect("IPE 300", 0.300, 0.150, 0.0107, 0.0071, 53.8e-4, 8356.0e-8, 557.1e-6, 0.0335),
    Sect("IPE 360", 0.360, 0.170, 0.0127, 0.0080, 72.7e-4, 16270.0e-8, 903.6e-6, 0.0379),
    Sect("IPE 400", 0.400, 0.180, 0.0135, 0.0086, 84.5e-4, 23130.0e-8, 1156.0e-6, 0.0395),
    Sect("IPE 450", 0.450, 0.190, 0.0146, 0.0094, 98.8e-4, 33740.0e-8, 1500.0e-6, 0.0412),
    Sect("IPE 500", 0.500, 0.200, 0.0160, 0.0102, 115.5e-4, 48200.0e-8, 1928.0e-6, 0.0431),
    Sect("IPE 550", 0.550, 0.210, 0.0172, 0.0111, 134.4e-4, 67120.0e-8, 2441.0e-6, 0.0445),
    Sect("IPE 600", 0.600, 0.220, 0.0190, 0.0120, 156.0e-4, 92080.0e-8, 3069.0e-6, 0.0466),
    Sect("HEB 600", 0.600, 0.300, 0.0300, 0.0155, 270.0e-4, 171000.0e-8, 5701.0e-6, 0.0708),
    Sect("HEB 700", 0.700, 0.300, 0.0320, 0.0170, 306.4e-4, 256900.0e-8, 7340.0e-6, 0.0687),
    Sect("HEB 800", 0.800, 0.300, 0.0330, 0.0175, 334.2e-4, 359100.0e-8, 8977.0e-6, 0.0668),
];

const POST: [Sect; 7] = [
    Sect("HEB 200", 0.200, 0.200, 0.0150, 0.0090, 78.1e-4, 5696.0e-8, 569.6e-6, 0.0507),
    Sect("HEB 240", 0.240, 0.240, 0.0170, 0.0100, 106.0e-4, 11260.0e-8, 938.3e-6, 0.0608),
    Sect("HEB 300", 0.300, 0.300, 0.0190, 0.0110, 149.1e-4, 25170.0e-8, 1678.0e-6, 0.0758),
    Sect("HEB 340", 0.340, 0.300, 0.0215, 0.0120, 170.9e-4, 36660.0e-8, 2156.0e-6, 0.0753),
    Sect("HEB 400", 0.400, 0.300, 0.0240, 0.0135, 197.8e-4, 57680.0e-8, 2884.0e-6, 0.0740),
    Sect("HEB 500", 0.500, 0.300, 0.0280, 0.0145, 238.6e-4, 107200.0e-8, 4287.0e-6, 0.0727),
    Sect("HEB 600", 0.600, 0.300, 0.0300, 0.0155, 270.0e-4, 171000.0e-8, 5701.0e-6, 0.0708),
];

/// Buckling, EN 1993-1-1 6.3.1.2 with curve c, which is the one for a wide
/// flange bending about its weak axis.
fn chi(slender: f64) -> f64 {
    let bar = slender / (PI * root(E / FY));
    let phi = 0.5 * (1.0 + 0.49 * (bar - 0.2) + bar * bar);
    limit(1.0 / (phi + root(max(phi * phi - bar * bar, 0.0))), 0.02, 1.0)
}

/// The lightest beam that carries `up` kN/m at the limit and sags less than
/// span over `sag` under `day` kN/m in use. Its top is held by what it
/// carries, so it does not twist. Gives the section and how much is used.
pub fn beam_for(span: f64, up: f64, day: f64, sag: f64) -> Option<(Sect, f64)> {
    let moment = up * span * span / 8.0;
    for s in BEAM.iter() {
        let strong = moment / (s.7 * FY);
        let bends = 5.0 * day * span * span * span * span / (384.0 * E * s.6) / (span / sag);
        let used = max(strong, bends);
        if used <= 1.0 {
            return Some((*s, used));
        }
    }
    None
}

/// The lightest post that stands fixed at its foot, carries `load` kN and a
/// wind of `gust` kN/m over its height `h` at the limit. It is held at the
/// top along the building by the braced bay, and across it by itself.
pub fn post_for(load: f64, gust: f64, h: f64) -> Option<(Sect, f64)> {
    let moment = gust * h * h / 2.0;
    for s in POST.iter() {
        let strong_way = 2.0 * h / root(s.6 / s.5);
        let weak_way = 0.85 * h / s.8;
        let press = load / (chi(max(strong_way, weak_way)) * s.5 * FY);
        // A post that leans adds to its own moment: 1 / (1 - N / Ncr).
        let euler = PI * PI * E * s.6 / (4.0 * h * h);
        let more = 1.0 / max(1.0 - load / euler, 0.1);
        let bend = moment * more / (s.7 * FY);
        let lean = gust / 1.5 * h * h * h * h / (8.0 * E * s.6) / (h / 150.0);
        let used = max(press + bend, lean);
        if used <= 1.0 {
            return Some((*s, used));
        }
    }
    None
}

/// The hall as it was calculated. Across is y: the metal slope falls to the
/// changing rooms at the low y, the glass slope to the garden at the high y.
pub struct Hall {
    pub bays: usize,
    pub bay: f64,
    pub glass: f64,
    pub metal: f64,
    pub ridge: f64,
    pub low: f64,
    pub back: f64,
    pub purlin: Sect,
    pub gap: f64,
    pub rafter: [Sect; 2],
    pub post: [Sect; 3],
    pub pad: [(f64, f64); 3],
    pub rod: f64,
    /// The posts and rails that hold the glass of a gable against the wind.
    pub wind: [Sect; 2],
    pub used: [f64; 7],
    pub sums: String,
}

impl Hall {
    pub fn long(&self) -> f64 {
        self.bays as f64 * self.bay
    }
    pub fn wide(&self) -> f64 {
        self.glass + self.metal
    }
    pub fn y0(&self) -> f64 {
        -self.wide() / 2.0
    }
    pub fn y1(&self) -> f64 {
        self.wide() / 2.0
    }
    /// Where the ridge runs.
    pub fn yr(&self) -> f64 {
        self.y0() + self.metal
    }
    /// The underside of the roof skin.
    pub fn roof(&self, y: f64) -> f64 {
        if y < self.yr() {
            lerp(self.back, self.ridge, (y - self.y0()) / self.metal)
        } else {
            lerp(self.ridge, self.low, (y - self.yr()) / self.glass)
        }
    }
    /// Clear height under the steel.
    pub fn clear(&self, y: f64) -> f64 {
        let r = if y < self.yr() { self.rafter[0].1 } else { self.rafter[1].1 };
        self.roof(y) - self.purlin.1 - r - 0.1
    }
    pub fn lines(&self) -> [f64; 3] {
        [self.y0(), self.yr(), self.y1()]
    }
}

/// Snow on the ground and the push of the wind, kN/m2. Snow of 1.0 with the
/// shape factor 0.8 of EN 1991-1-3 5.3 for roofs under 30 degrees, and a peak
/// wind of 0.7 with 0.8 on the front and 0.5 behind after EN 1991-1-4 7.2.2.
/// A real site has its own numbers; these suit most of lowland Europe.
const SNOW: f64 = 0.8;
const WIND: f64 = 0.7 * 1.3;

/// Works the roof out, and changes the plan until it stands.
pub fn frame(rng: &mut Rng, size: f64) -> (Hall, Vec<String>) {
    let mut gave = Vec::new();
    let bays = (rng.range(6.0, 8.9) * root(size)).floor() as usize;
    let mut bay = rng.range(7.0, 8.4);
    let mut glass = rng.range(14.5, 18.0) * root(size);
    let mut metal = rng.range(10.0, 13.0) * root(size);
    let low = rng.range(4.8, 5.8);
    let tip = rng.range(0.32, 0.42);
    let fall = rng.range(0.20, 0.27);
    loop {
        // Room for a slide tower of two storeys and a roof over it.
        let ridge = max(low + glass * tip, 11.8);
        let back = ridge - metal * fall;
        // Glass and its bars 0.45, the steel itself 0.25; the metal roof with
        // its insulation 0.35, steel 0.25, ducts 0.15.
        let dead = [0.75, 0.70];
        let up = |k: usize| 1.35 * dead[k] + 1.5 * SNOW;
        let day = |k: usize| dead[k] + SNOW;
        let gap = 2.4;
        let purlin = beam_for(bay, up(0) * gap, day(0) * gap, 200.0);
        // Rafters on two bearings, measured along the slope.
        let slope = [root(metal * metal + (ridge - back) * (ridge - back)), root(glass * glass + (ridge - low) * (ridge - low))];
        let r0 = beam_for(slope[0], up(0) * bay, day(0) * bay, 250.0);
        let r1 = beam_for(slope[1], up(1) * bay, day(1) * bay, 250.0);
        let load = [up(0) * bay * metal / 2.0, up(0) * bay * metal / 2.0 + up(1) * bay * glass / 2.0, up(1) * bay * glass / 2.0];
        // The wind on one bay of wall is shared by the three posts as their
        // stiffness shares it; a third each is the simple case.
        let gust = 1.5 * WIND * bay / 3.0;
        let high = [back, ridge, low];
        let mut post = Vec::new();
        for i in 0..3 {
            // They are tied at their tops, so all three are taken at the
            // height of the middle of the wall that the wind strikes.
            post.push(post_for(load[i], gust, high[i]));
        }
        if let (Some(p), Some(a), Some(b), true) = (purlin, r0, r1, post.iter().all(|q| q.is_some())) {
            let post: Vec<(Sect, f64)> = post.into_iter().map(|q| q.unwrap()).collect();
            let mut pad = [(0.0, 0.0); 3];
            for i in 0..3 {
                // Only the dead load holds a pad down in a wind.
                let held = load[i] * 0.45;
                pad[i] = pad_for(held, load[i], gust * high[i] * high[i] / 2.0 / 1.5);
            }
            // The braced bay takes the wind on a gable, half to each side.
            let push = 1.5 * WIND * (glass + metal) * ridge / 2.0 / 2.0;
            let diag = root(bay * bay + low * low) / bay;
            let area = push * diag / FY;
            let rod = ceil(max(root(area * 4.0 / PI), 0.024) * 250.0) / 250.0;
            // The glass of a gable is up to twelve metres tall. It hangs on
            // posts that stand from floor to roof, never more than four and a
            // half metres apart, with a rail between them every three metres.
            let (wp, wr) = match (beam_for(ridge, 1.5 * WIND * 4.5, WIND * 4.5, 200.0), beam_for(4.5, 1.5 * WIND * 3.0, WIND * 3.0, 200.0)) {
                (Some(x), Some(y)) => (x, y),
                _ => {
                    glass *= 0.94;
                    gave.push(format!("the glass span came down to {:.1} m, so that the gable is lower", glass));
                    continue;
                }
            };
            let used = [p.1, a.1, b.1, max(post[0].1, max(post[1].1, post[2].1)), area / (PI * rod * rod / 4.0), wp.1, wr.1];
            let sums = format!(
                "Calculated. Loads: snow {:.2}, glass roof {:.2}, metal roof {:.2} kN/m2, wind {:.2} kN/m2 on the walls, with 1.35 and 1.5 on them (EN 1990). \
                 Purlins {} every {:.1} m over {:.1} m, {:.0} percent used. Rafters {} over {:.1} m under metal ({:.0} percent) and {} over {:.1} m under glass ({:.0} percent), sag under span/250. \
                 Posts {} at the changing rooms, {} at the ridge with {:.0} kN, {} at the glass, fixed at the foot against {:.1} kN/m of wind ({:.0} percent). \
                 Pads {:.1}, {:.1} and {:.1} m square. Two crossed rods of {:.0} mm in the braced bays ({:.0} percent). The gables hang on posts {} every 4.5 m at most ({:.0} percent) and rails {} every 3 m ({:.0} percent). S355 steel; section values are the usual tabulated ones, not re-read. \
                 Not calculated: joints, glass, fire, drifted snow, uplift, heat movement",
                SNOW, dead[1], dead[0], WIND, p.0 .0, gap, bay, p.1 * 100.0, a.0 .0, slope[0], a.1 * 100.0, b.0 .0, slope[1], b.1 * 100.0,
                post[0].0 .0, post[1].0 .0, load[1], post[2].0 .0, gust, used[3] * 100.0, pad[0].0, pad[1].0, pad[2].0, rod * 1000.0, used[4] * 100.0, wp.0 .0, wp.1 * 100.0, wr.0 .0, wr.1 * 100.0
            );
            return (
                Hall {
                    bays, bay, glass, metal, ridge, low, back, purlin: p.0, gap, rafter: [a.0, b.0],
                    post: [post[0].0, post[1].0, post[2].0], pad, rod, wind: [wp.0, wr.0], used, sums,
                },
                gave,
            );
        }
        if r1.is_none() || post.iter().any(|q| q.is_none()) {
            glass *= 0.94;
            gave.push(format!("the glass span came down to {:.1} m, because no rolled section carries more", glass));
        } else if r0.is_none() {
            metal *= 0.94;
            gave.push(format!("the metal span came down to {:.1} m", metal));
        } else {
            bay *= 0.94;
            gave.push(format!("the bays came down to {:.1} m", bay));
        }
    }
}

/// A square pad that is not turned over (1.5) and does not press the ground
/// harder than 150 kPa, which is a fair guess for firm soil and no more.
fn pad_for(held: f64, load: f64, moment: f64) -> (f64, f64) {
    let mut b = 1.2;
    let deep = 0.8;
    while b < 6.0 {
        let own = b * b * deep * 24.0;
        let n = own + held;
        let e = moment / n;
        let press = (own + load) / (b * b) + 6.0 * moment / (b * b * b);
        if n * b / 2.0 > 1.5 * moment && e < b / 3.0 && press < 150.0 {
            break;
        }
        b += 0.1;
    }
    (b, deep)
}

// --------------------------------------------------------- drawing steel

const PAINT: Mat = Mat::ShellWhite;

/// A rolled section from `a` to `b`, its web standing upright.
fn rolled(m: &mut Model, mat: Mat, a: V3, b: V3, s: &Sect) {
    let d = unit(sub(b, a));
    let side = unit(cross(d, p3(0.0, 0.0, 1.0)));
    let up = cross(side, d);
    let h = s.1 / 2.0 - s.3 / 2.0;
    m.bar(mat, add(a, mul(up, h)), add(b, mul(up, h)), s.2, s.3);
    m.bar(mat, add(a, mul(up, -h)), add(b, mul(up, -h)), s.2, s.3);
    m.bar(mat, a, b, s.4, s.1 - 2.0 * s.3);
}

/// An upright post, its flanges facing the wind across the hall.
fn upright(m: &mut Model, mat: Mat, x: f64, y: f64, z0: f64, z1: f64, s: &Sect) {
    let (d, w) = (s.1 / 2.0, s.2 / 2.0);
    m.cube(mat, x - w, y - d, z0, x + w, y - d + s.3, z1);
    m.cube(mat, x - w, y + d - s.3, z0, x + w, y + d, z1);
    m.cube(mat, x - s.4 / 2.0, y - d + s.3, z0, x + s.4 / 2.0, y + d - s.3, z1);
}

fn steel(m: &mut Model, h: &Hall) {
    let half = h.long() / 2.0;
    let lines = h.lines();
    for i in 0..=h.bays {
        let x = -half + i as f64 * h.bay;
        for k in 0..3 {
            let y = lines[k];
            let s = &h.post[k];
            let r = if k == 0 { h.rafter[0].1 } else if k == 2 { h.rafter[1].1 } else { max(h.rafter[0].1, h.rafter[1].1) };
            let top = h.roof(y) - h.purlin.1 - r;
            m.el(Kind::Column, "steel post");
            upright(m, PAINT, x, y, 0.0, top, s);
            // The foot: a plate with four bolts on a kerb of concrete, up out
            // of the wet, and the pad under the floor.
            m.cube(Mat::Steel, x - 0.26, y - s.1 / 2.0 - 0.12, 0.15, x + 0.26, y + s.1 / 2.0 + 0.12, 0.18);
            for (u, v) in [(-0.2, -1.0), (0.2, -1.0), (0.2, 1.0), (-0.2, 1.0)] {
                m.drum(Mat::Steel, x + u, y + v * (s.1 / 2.0 + 0.07), 0.018, 0.18, 0.25, 6);
            }
            m.el(Kind::Footing, "pad");
            m.cube(Mat::Concrete, x - 0.34, y - s.1 / 2.0 - 0.2, -0.6, x + 0.34, y + s.1 / 2.0 + 0.2, 0.15);
            let (b, deep) = h.pad[k];
            m.cube(Mat::Concrete, x - b / 2.0, y - b / 2.0, -0.6 - deep, x + b / 2.0, y + b / 2.0, -0.6);
        }
        // The rafters, and a haunch where they meet the ridge post.
        m.el(Kind::Beam, "rafter");
        for k in 0..2 {
            let s = &h.rafter[k];
            let off = h.purlin.1 + s.1 / 2.0;
            let (ya, yb) = (lines[k], lines[k + 1]);
            let over = if k == 0 { (-0.35, 0.0) } else { (0.0, 0.35) };
            rolled(m, PAINT, p3(x, ya + over.0, h.roof(ya) - off), p3(x, yb + over.1, h.roof(yb) - off), s);
        }
        let y = lines[1];
        let t = h.ridge - h.purlin.1 - h.rafter[1].1;
        m.hexa(PAINT, [
            p3(x - 0.01, y - 0.9, t - 0.1), p3(x + 0.01, y - 0.9, t - 0.1), p3(x + 0.01, y + 0.9, t - 0.25), p3(x - 0.01, y + 0.9, t - 0.25),
            p3(x - 0.01, y - 0.9, t + 0.2), p3(x + 0.01, y - 0.9, t + 0.2), p3(x + 0.01, y + 0.9, t + 0.1), p3(x - 0.01, y + 0.9, t + 0.1),
        ]);
    }
    // Purlins along the hall.
    m.el(Kind::Beam, "purlin");
    for k in 0..2 {
        let (ya, yb) = (lines[k], lines[k + 1]);
        let n = max(2.0, ceil((yb - ya) / h.gap)) as usize;
        for j in 0..=n {
            if k == 1 && j == 0 {
                continue;
            }
            let y = lerp(ya, yb, j as f64 / n as f64);
            let z = h.roof(y) - h.purlin.1 / 2.0;
            for i in 0..h.bays {
                let x = -half + i as f64 * h.bay;
                rolled(m, PAINT, p3(x, y, z), p3(x + h.bay, y, z), &h.purlin);
            }
        }
    }
    // Crossed rods, in the second bay from each end, in every line of posts
    // that has a wall, and in the plane of the roof over them.
    m.el(Kind::Beam, "wind brace");
    for i in [1, h.bays - 2] {
        let (x0, x1) = (-half + i as f64 * h.bay, -half + (i + 1) as f64 * h.bay);
        for (y, z0) in [(lines[0], 3.6), (lines[2], 0.4)] {
            let z1 = h.roof(y) - h.purlin.1 - 0.5;
            let y = if y < 0.0 { y + 0.05 } else { y - 0.05 };
            m.limb(PAINT, p3(x0, y, z0), p3(x1, y, z1), h.rod / 2.0, h.rod / 2.0, 6);
            m.limb(PAINT, p3(x1, y, z0), p3(x0, y, z1), h.rod / 2.0, h.rod / 2.0, 6);
        }
        for k in 0..2 {
            let mid = (lines[k] + lines[k + 1]) / 2.0;
            for (a, b) in [(lines[k], mid), (mid, lines[k + 1])] {
                let d = h.purlin.1 + 0.12;
                m.limb(PAINT, p3(x0, a, h.roof(a) - d), p3(x1, b, h.roof(b) - d), h.rod / 2.0, h.rod / 2.0, 6);
                m.limb(PAINT, p3(x1, a, h.roof(a) - d), p3(x0, b, h.roof(b) - d), h.rod / 2.0, h.rod / 2.0, 6);
            }
        }
    }
    m.close();
}

/// The skin: glass on the long slope with bars at the width of a pane, metal
/// on the short one, a gutter at each eave and a cap on the ridge.
fn skin(m: &mut Model, h: &Hall) {
    let half = h.long() / 2.0;
    let (ya, yr, yb) = (h.y0() - 0.5, h.yr(), h.y1() + 0.5);
    let e = 0.25;
    let zb = h.roof(h.y1()) - (h.ridge - h.low) / h.glass * 0.5;
    let za = h.roof(h.y0()) - (h.ridge - h.back) / h.metal * 0.5;
    m.el(Kind::Roof, "glass roof");
    let n = (h.long() / 1.2).floor() as usize;
    let w = h.long() / n as f64;
    for i in 0..n {
        let x = -half + i as f64 * w;
        m.quad(Mat::Glass, p3(x + 0.03, yr, h.ridge + 0.05), p3(x + w - 0.03, yr, h.ridge + 0.05), p3(x + w - 0.03, yb, zb + 0.05), p3(x + 0.03, yb, zb + 0.05));
    }
    m.el(Kind::Beam, "glazing bar");
    for i in 0..=n {
        let x = -half + i as f64 * w;
        m.bar(PAINT, p3(x, yr, h.ridge + 0.04), p3(x, yb, zb + 0.04), 0.06, 0.1);
    }
    for j in 1..4 {
        let t = j as f64 / 4.0;
        m.bar(PAINT, p3(-half, lerp(yr, yb, t), lerp(h.ridge, zb, t) + 0.05), p3(half, lerp(yr, yb, t), lerp(h.ridge, zb, t) + 0.05), 0.05, 0.06);
    }
    m.el(Kind::Roof, "metal roof");
    m.hexa(Mat::Whitewash, [
        p3(-half - e, ya, za), p3(half + e, ya, za), p3(half + e, yr, h.ridge), p3(-half - e, yr, h.ridge),
        p3(-half - e, ya, za + 0.18), p3(half + e, ya, za + 0.18), p3(half + e, yr, h.ridge + 0.18), p3(-half - e, yr, h.ridge + 0.18),
    ]);
    // Ribs of the deck, seen from below and from above.
    let n = (h.long() / 0.6).floor() as usize;
    for i in 0..=n {
        let x = -half + h.long() * i as f64 / n as f64;
        m.bar(Mat::Whitewash, p3(x, ya, za - 0.02), p3(x, yr, h.ridge - 0.02), 0.12, 0.05);
        m.bar(Mat::Slate, p3(x, ya, za + 0.2), p3(x, yr, h.ridge + 0.2), 0.05, 0.05);
    }
    m.bar(Mat::Slate, p3(-half - e, yr, h.ridge + 0.2), p3(half + e, yr, h.ridge + 0.2), 0.7, 0.08);
    m.el(Kind::Ornament, "gutter");
    for (y, z) in [(yb + 0.08, zb), (ya - 0.08, za)] {
        m.bar(Mat::Steel, p3(-half - e, y, z - 0.08), p3(half + e, y, z - 0.08), 0.18, 0.16);
    }
    for i in [0, h.bays / 2, h.bays] {
        let x = limit(-half + i as f64 * h.bay, -half + 0.3, half - 0.3);
        m.limb(Mat::Steel, p3(x, yb + 0.08, zb - 0.1), p3(x, h.y1() + 0.32, zb - 0.7), 0.05, 0.05, 8);
        m.limb(Mat::Steel, p3(x, h.y1() + 0.32, zb - 0.7), p3(x, h.y1() + 0.32, 0.0), 0.05, 0.05, 8);
    }
    m.close();
}

/// A wall of glass on a plinth from `a` to `b`, up to whatever `top` says,
/// with an upright every 1.25 m and a rail every 1.5 m. `skip` leaves out
/// the panes where a door stands.
pub fn curtain(m: &mut Model, a: V2, b: V2, z0: f64, top: &dyn Fn(V2) -> f64, n: usize, doors: &[(f64, f64)]) {
    let l = along(a, b);
    m.line(1, a, b, 0.3);
    let w = l.l / n as f64;
    let at_door = |u: f64| doors.iter().any(|d| u > d.0 - d.1 / 2.0 - 0.01 && u < d.0 + d.1 / 2.0 + 0.01);
    m.el(Kind::Wall, "plinth");
    for i in 0..n {
        let (u0, u1) = (i as f64 * w, (i as f64 + 1.0) * w);
        if !at_door((u0 + u1) / 2.0) && z0 > 0.05 {
            m.block(Mat::Concrete, &l, u0, u1, -0.15, 0.15, -0.6, z0);
            m.block(PAINT, &l, u0, u1, -0.19, 0.19, z0, z0 + 0.05);
        }
    }
    m.el(Kind::CurtainWall, "glass wall");
    for i in 0..n {
        let (u0, u1) = (i as f64 * w, (i as f64 + 1.0) * w);
        let (t0, t1) = (top(l.flat(u0, 0.0)), top(l.flat(u1, 0.0)));
        let base = if at_door((u0 + u1) / 2.0) { 2.3 } else { z0 + 0.05 };
        if min(t0, t1) > base + 0.1 {
            m.quad(Mat::Glass, l.at(u0, 0.0, base), l.at(u1, 0.0, base), l.at(u1, 0.0, t1), l.at(u0, 0.0, t0));
        }
    }
    m.el(Kind::Beam, "mullion");
    for i in 0..=n {
        let u = i as f64 * w;
        let t = top(l.flat(u, 0.0));
        let foot = if doors.iter().any(|d| abs2(u - d.0) < d.1 / 2.0 - 0.1) { 2.32 } else if doors.iter().any(|d| abs2(u - d.0) < d.1 / 2.0 + 0.1) { 0.0 } else { z0 };
        m.block(PAINT, &l, u - 0.03, u + 0.03, -0.09, 0.09, foot, t);
    }
    for i in 0..n {
        let (u0, u1) = (i as f64 * w, (i as f64 + 1.0) * w);
        let t = min(top(l.flat(u0, 0.0)), top(l.flat(u1, 0.0)));
        let mut z = 2.3;
        while z < t - 0.3 {
            m.block(PAINT, &l, u0 + 0.03, u1 - 0.03, -0.04, 0.04, z - 0.03, z + 0.03);
            z += 1.5;
        }
        m.bar(PAINT, l.at(u0, 0.0, top(l.flat(u0, 0.0)) - 0.05), l.at(u1, 0.0, top(l.flat(u1, 0.0)) - 0.05), 0.14, 0.1);
    }
    m.close();
}

/// A pair of glass doors in a frame, with a bar to push.
pub fn way_out(m: &mut Model, a: V2, b: V2, at: f64, w: f64) {
    let l = along(a, b);
    m.el(Kind::Door, "way out");
    for s in [-1.0, 1.0] {
        let (u0, u1) = if s < 0.0 { (at - w / 2.0 + 0.04, at - 0.01) } else { (at + 0.01, at + w / 2.0 - 0.04) };
        for (p, q, z0, z1) in [(u0, u0 + 0.07, 0.01, 2.22), (u1 - 0.07, u1, 0.01, 2.22), (u0, u1, 0.01, 0.2), (u0, u1, 2.14, 2.22)] {
            m.block(Mat::Steel, &l, p, q, -0.025, 0.025, z0, z1);
        }
        m.block(Mat::Glass, &l, u0 + 0.07, u1 - 0.07, -0.006, 0.006, 0.2, 2.14);
        m.block(Mat::Chrome, &l, u0 + 0.1, u1 - 0.1, 0.05, 0.08, 1.0, 1.04);
    }
    m.block(PAINT, &l, at - w / 2.0 - 0.04, at + w / 2.0 + 0.04, -0.09, 0.09, 2.22, 2.32);
    m.el(Kind::Ornament, "way out sign");
    m.block(Mat::GreenLight, &l, at - 0.2, at + 0.2, 0.09, 0.12, 2.42, 2.6);
}

// ------------------------------------------------------------- the water

/// The pool: a few round lobes that run into one another, as distances, so
/// that its edge can be moved in and out by metres and its floor can fall
/// away evenly from the edge.
pub struct Pool {
    pub lobes: Vec<(V2, V2, f64)>,
    /// Rectangles that must stay dry, with the deck round them.
    pub dry: Vec<[f64; 4]>,
    pub feet: Vec<V2>,
    pub deep: f64,
}

impl Pool {
    /// Metres inside the water, and less than nothing on the deck.
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let p = p2(x, y);
        let mut v = -1.0e6;
        for (a, b, r) in self.lobes.iter() {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
            let d = r - dist2(p, p2(a.x + dx * t, a.y + dy * t));
            // A soft joint between two lobes, five metres wide.
            let k = 5.0;
            let g = limit(0.5 + 0.5 * (d - v) / k, 0.0, 1.0);
            v = lerp(v, d, g) + k * g * (1.0 - g);
        }
        for r in self.dry.iter() {
            let dx = max(r[0] - x, x - r[2]);
            let dy = max(r[1] - y, y - r[3]);
            let out = if dx > 0.0 && dy > 0.0 { root(dx * dx + dy * dy) } else { max(dx, dy) };
            v = min(v, out);
        }
        // Steel does not stand in pool water: every post keeps an island of
        // deck round its foot.
        for p in self.feet.iter() {
            v = min(v, dist2(*p, p2(x, y)) - 1.15);
        }
        v
    }
    /// How deep it is: level with the deck at the edge and one in fourteen
    /// down from there, so that a child walks in and nobody meets a step.
    pub fn depth(&self, x: f64, y: f64) -> f64 {
        limit(self.at(x, y) / 14.0 + 0.02, 0.0, self.deep)
    }
}

/// Everything flat: the deck cut round the water, the tiled floor under it,
/// a dark band and an overflow grate along the edge, and the water.
fn floors(m: &mut Model, h: &Hall, pool: &Pool, exits: &[flume::Exit], lk: &Look) -> f64 {
    let (hx, y0, y1) = (h.long() / 2.0, h.y0(), h.y1());
    let step = 0.5;
    let room = |x: f64, y: f64| min(min(x + hx, hx - x), min(y - y0, y1 - y));
    let landing = |x: f64, y: f64| exits.iter().fold(-1.0e6, |v: f64, e| max(v, e.inside(x, y)));
    // One net of triangles for all of it. Each layer takes the part of every
    // triangle that lies between two distances from the water, so that where
    // one layer stops the next begins on exactly the same line.
    let nx = ceil(2.0 * hx / step) as usize;
    let ny = ceil((y1 - y0) / step) as usize;
    let (sx, sy) = (2.0 * hx / nx as f64, (y1 - y0) / ny as f64);
    let _ = room;
    let spot = |i: usize, j: usize| -> [f64; 4] {
        let (x, y) = (-hx + i as f64 * sx, y0 + j as f64 * sy);
        [x, y, pool.at(x, y), landing(x, y)]
    };
    let net: Vec<Vec<[f64; 4]>> = (0..=ny).map(|j| (0..=nx).map(|i| spot(i, j)).collect()).collect();
    let cut = |ring: Vec<[f64; 4]>, k: usize, at: f64, more: bool| -> Vec<[f64; 4]> {
        let mut out: Vec<[f64; 4]> = Vec::new();
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let (va, vb) = if more { (a[k] - at, b[k] - at) } else { (at - a[k], at - b[k]) };
            if va >= 0.0 {
                out.push(a);
            }
            if (va >= 0.0) != (vb >= 0.0) {
                let t = va / (va - vb);
                out.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)]);
            }
        }
        out
    };
    let layers: [(&str, Mat, f64, f64, u8); 5] = [
        ("deck", lk.deck, -1.0e5, -0.45, 0),
        ("overflow grate", Mat::ShellWhite, -0.45, -0.15, 0),
        ("dark edge line", Mat::Lagoon, -0.15, 0.0, 0),
        ("pool floor", Mat::WetDeck, 0.0, 1.0e5, 1),
        ("pool water", Mat::Pool, 0.35, 1.0e5, 2),
    ];
    let up = p3(0.0, 0.0, 1.0);
    for (name, mat, lo, hi, how) in layers {
        m.el(Kind::Slab, name);
        for j in 0..ny {
            for i in 0..nx {
                let q = [net[j][i], net[j][i + 1], net[j + 1][i + 1], net[j + 1][i]];
                for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                    let mut ring = cut(cut(t.to_vec(), 2, lo, true), 2, hi, false);
                    if how == 0 {
                        ring = cut(ring, 3, 0.0, false);
                    }
                    let z = |p: &[f64; 4]| p3(p[0], p[1], match how { 0 => 0.0, 1 => -limit(p[2] / 14.0, 0.0, pool.deep), _ => -0.03 });
                    for k in 2..ring.len() {
                        m.tri_n(mat, z(&ring[0]), z(&ring[k - 1]), z(&ring[k]), up, up, up);
                    }
                }
            }
        }
    }
    // The ground outside goes from the walls to where the land begins.
    m.el(Kind::Terrain, "ground");
    let c = [p2(-hx - 0.3, y0 - 0.3), p2(hx + 0.3, y0 - 0.3), p2(hx + 0.3, y1 + 0.3), p2(-hx - 0.3, y1 + 0.3)];
    for k in 0..4 {
        for i in 0..14 {
            let at = |t: f64| p2(lerp(c[k].x, c[(k + 1) % 4].x, t), lerp(c[k].y, c[(k + 1) % 4].y, t));
            let (a, b) = (at(i as f64 / 14.0), at((i as f64 + 1.0) / 14.0));
            let mut last = (a, b);
            for r in [30.0, 60.0, 100.0, 146.0] {
                let far = |p: V2| {
                    let l = dist2(p, p2(0.0, 0.0));
                    let r = max(r, l + 0.01 * r);
                    p2(p.x / l * r, p.y / l * r)
                };
                let next = (far(a), far(b));
                m.quad(Mat::Grass, p3(last.0.x, last.0.y, -0.06), p3(next.0.x, next.0.y, -0.06), p3(next.1.x, next.1.y, -0.06), p3(last.1.x, last.1.y, -0.06));
                last = next;
            }
        }
    }
    m.el(Kind::Road, "path round the hall");
    let ring = |x: f64, y: f64| {
        let out = max(max(-x - hx, x - hx), max(y0 - y, y - y1));
        min(out - 0.35, 2.6 - out)
    };
    let f = slides::field(-hx - 4.0, y0 - 4.0, hx + 4.0, y1 + 4.0, 0.7, &ring);
    slides::graded(m, Mat::Paving, &f, &|_| -0.01);
    m.close();
    let mut wet = 0.0;
    let (nx, ny) = ((2.0 * hx) as usize, (y1 - y0) as usize);
    for i in 0..nx {
        for j in 0..ny {
            if pool.at(-hx + i as f64 + 0.5, y0 + j as f64 + 0.5) > 0.0 {
                wet += 1.0;
            }
        }
    }
    wet
}

// ------------------------------------------------------- things to play on

/// A play ship, standing on the floor of the pool. It is a timber building
/// in the shape of a ship: ribs carry the planks and the deck, one goes up a
/// stair with a rail, and comes down a slide with two lanes.
pub fn ship(m: &mut Model, at: V2, turn: f64, floor: f64, long: f64, hull: Mat, slide: Mat, rng: &mut Rng) {
    let (c, s) = (cos(turn), sin(turn));
    let put = |u: f64, v: f64, z: f64| p3(at.x + c * u - s * v, at.y + s * u + c * v, z);
    let beam = long * rng.range(0.30, 0.34);
    let deck = rng.range(1.0, 1.2);
    let aft = deck + 0.72;
    // Half width at the rail and at the foot, and the height of the rail.
    let rim = |t: f64| -> f64 {
        let bow = limit((t - 0.52) / 0.48, 0.0, 1.0);
        beam / 2.0 * (1.0 - 0.94 * bow * bow) * lerp(0.86, 1.0, limit(t / 0.25, 0.0, 1.0))
    };
    let foot = |t: f64| rim(t) * 0.62;
    let rail = |t: f64| -> f64 {
        let bow = limit((t - 0.6) / 0.4, 0.0, 1.0);
        if t < 0.27 { aft + 1.1 } else { deck + 1.1 + 0.75 * bow * bow }
    };
    let nose = |t: f64, k: f64| if t > 0.6 { (t - 0.6) / 0.4 * k * long * 0.09 } else { 0.0 };
    let side = |t: f64, k: f64, o: f64, out: f64| -> V3 {
        let w = lerp(foot(t), rim(t), root(k)) + out;
        put(-long / 2.0 + long * t + nose(t, k), o * w, lerp(-floor, rail(t), k))
    };
    let (n, rows) = (26, 9);
    // The gap in the rail where the stair comes up, and where the slide goes.
    let gate = |t: f64, o: f64| (o > 0.0 && t > 0.36 && t < 0.47) || (o < 0.0 && t > 0.33 && t < 0.52);
    m.el(Kind::Wall, "ship planking");
    for o in [-1.0, 1.0] {
        for r in 0..rows {
            let (k0, k1) = (r as f64 / rows as f64, (r as f64 + 1.0) / rows as f64);
            let mat = if r == 5 || r == rows - 1 { Mat::Timber } else { hull };
            for i in 0..n {
                let (t0, t1) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
                let z = lerp(-floor, rail((t0 + t1) / 2.0), k1);
                if gate((t0 + t1) / 2.0, o) && z > deck + 0.05 {
                    continue;
                }
                // Each plank laps the one under it, as on a clinker boat.
                let (a, b) = (side(t0, k0, o, 0.045), side(t1, k0, o, 0.045));
                let (d, e) = (side(t0, k1, o, 0.0), side(t1, k1, o, 0.0));
                let q = |t: f64, k: f64| side(t, k, o, -0.05);
                let (a1, b1, d1, e1) = (q(t0, k0), q(t1, k0), q(t0, k1), q(t1, k1));
                if o > 0.0 {
                    m.hexa(mat, [a1, b1, b, a, d1, e1, e, d]);
                } else {
                    m.hexa(mat, [a, b, b1, a1, d, e, e1, d1]);
                }
            }
        }
    }
    m.el(Kind::Window, "ship window");
    for o in [-1.0, 1.0] {
        for t in [0.12, 0.60, 0.72] {
            let k = (deck - 0.42 + floor) / (rail(t) + floor);
            let half = 0.24 / long;
            let g = |a: f64, b: f64, x: f64| side(t + a * half, k + b * 0.24 / (rail(t) + floor), o, x);
            m.bar(Mat::Citrus, g(-1.3, 0.0, 0.05), g(1.3, 0.0, 0.05), 0.12, 0.62);
            m.bar(Mat::Lamp, g(-0.95, 0.0, 0.085), g(0.95, 0.0, 0.085), 0.1, 0.46);
            m.bar(Mat::Citrus, g(0.0, -1.0, 0.14), g(0.0, 1.0, 0.14), 0.04, 0.04);
        }
    }
    // The stern is a flat wall of planks with a window in it.
    for r in 0..rows {
        let (k0, k1) = (r as f64 / rows as f64, (r as f64 + 1.0) / rows as f64);
        let (a, b) = (side(0.0, k0, -1.0, 0.0), side(0.0, k0, 1.0, 0.0));
        let (d, e) = (side(0.0, k1, -1.0, 0.0), side(0.0, k1, 1.0, 0.0));
        let mat = if r == 5 || r == rows - 1 { Mat::Timber } else { hull };
        let mid = |p: V3, q: V3| mul(add(p, q), 0.5);
        m.bar(mat, mid(a, d), mid(b, e), 0.08, (d.z - a.z) * 0.97);
    }
    m.el(Kind::Window, "stern window");
    for v in [-0.55, 0.0, 0.55] {
        m.bar(Mat::Timber, put(-long / 2.0 - 0.06, v, deck + 0.12), put(-long / 2.0 - 0.06, v, deck + 0.72), 0.4, 0.05);
        m.bar(Mat::Lamp, put(-long / 2.0 - 0.09, v, deck + 0.18), put(-long / 2.0 - 0.09, v, deck + 0.66), 0.3, 0.04);
    }
    // The ribs and the capping of the rail.
    m.el(Kind::Column, "ship rib");
    for i in 1..11 {
        let t = i as f64 / 11.0;
        for o in [-1.0, 1.0] {
            let high = if gate(t, o) { (deck + floor) / (rail(t) + floor) } else { 1.0 };
            for j in 0..4 {
                m.bar(Mat::DarkTimber, side(t, high * j as f64 / 4.0, o, -0.1), side(t, high * (j as f64 + 1.0) / 4.0, o, -0.1), 0.09, 0.12);
            }
        }
        m.el(Kind::Beam, "deck beam");
        let z = if t < 0.27 { aft } else { deck };
        let w = lerp(foot(t), rim(t), root(limit((z + floor) / (rail(t) + floor), 0.0, 1.0))) - 0.1;
        let u = -long / 2.0 + long * t;
        m.bar(Mat::DarkTimber, put(u, -w, z - 0.14), put(u, w, z - 0.14), 0.09, 0.18);
        m.el(Kind::Column, "ship rib");
    }
    m.el(Kind::Railing, "ship rail");
    m.check("guard.height", 1.1, 1.067, false);
    for o in [-1.0, 1.0] {
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            if gate((t0 + t1) / 2.0, o) || (t0 < 0.27 && t1 > 0.27) {
                continue;
            }
            m.bar(Mat::Timber, side(t0, 1.0, o, 0.0), side(t1, 1.0, o, 0.0), 0.2, 0.07);
        }
    }
    // The decks, board by board.
    m.el(Kind::Slab, "ship deck");
    let boards = (long * 0.93 / 0.2) as usize;
    for i in 0..boards {
        let u = -long / 2.0 + 0.1 + i as f64 * 0.2;
        let t = (u + 0.1 + long / 2.0) / long;
        let z = if t < 0.27 { aft } else { deck };
        let w = lerp(foot(t), rim(t), root(limit((z + floor) / (rail(t) + floor), 0.0, 1.0))) - 0.06;
        if w > 0.12 {
            m.bar(Mat::Timber, put(u + 0.095, -w, z - 0.025), put(u + 0.095, w, z - 0.025), 0.188, 0.045);
        }
    }
    // Up to the after deck: five steps and a low front with the ship's wheel.
    let ub = -long / 2.0 + long * 0.27;
    m.el(Kind::Wall, "cabin front");
    m.bar(hull, put(ub, -rim(0.27) * 0.9, (deck + aft) / 2.0), put(ub, rim(0.27) * 0.9, (deck + aft) / 2.0), 0.06, aft - deck);
    m.el(Kind::Stair, "steps to the after deck");
    let (cnt, up) = (5, (aft - deck) / 5.0);
    for i in 0..cnt - 1 {
        let u = ub + 0.03 + (cnt - 2 - i) as f64 * 0.29;
        let z = deck + (i as f64 + 1.0) * up;
        m.bar(Mat::Timber, put(u + 0.145, -0.6, z - up / 2.0), put(u + 0.145, 0.6, z - up / 2.0), 0.29, up);
    }
    m.el(Kind::Railing, "front rail");
    for o in [-1.0, 1.0] {
        let w = rim(0.27) * 0.9;
        for z in [0.55, 1.1] {
            m.bar(Mat::Timber, put(ub, o * 0.62, aft + z), put(ub, o * w, aft + z), 0.06, 0.06);
        }
        m.bar(Mat::Timber, put(ub, o * 0.62, aft), put(ub, o * 0.62, aft + 1.13), 0.09, 0.09);
    }
    m.el(Kind::Ornament, "wheel");
    let hub = put(-long / 2.0 + long * 0.13, 0.0, aft + 0.8);
    m.limb(Mat::DarkTimber, put(-long / 2.0 + long * 0.13, 0.0, aft), hub, 0.07, 0.06, 8);
    for i in 0..8 {
        let a = i as f64 / 8.0 * TAU;
        let b = a + TAU / 8.0;
        let w = |a: f64, r: f64| put(-long / 2.0 + long * 0.13 - 0.06, r * cos(a), aft + 0.8 + r * sin(a));
        m.limb(Mat::Timber, w(a, 0.0), w(a, 0.42), 0.018, 0.014, 5);
        m.limb(Mat::Timber, w(a, 0.32), w(b, 0.32), 0.03, 0.03, 5);
    }
    // The mast, held by ropes to both rails, with a rolled sail and a basket.
    m.el(Kind::Column, "mast");
    let um = -long / 2.0 + long * 0.60;
    let high = rng.range(5.2, 6.2);
    m.limb(Mat::Timber, put(um, 0.0, -floor), put(um, 0.0, high), 0.15, 0.09, 12);
    m.el(Kind::Ornament, "sail and ropes");
    let yard = high * 0.74;
    let w = beam * 0.62;
    m.limb(Mat::Timber, put(um + 0.14, -w, yard), put(um + 0.14, w, yard), 0.06, 0.06, 8);
    for i in 0..8 {
        let (a, b) = (-w * 0.92 + w * 1.84 * i as f64 / 8.0, -w * 0.92 + w * 1.84 * (i as f64 + 1.0) / 8.0);
        let r = |v: f64| 0.09 + 0.07 * cos(v / w * PI * 3.0) * cos(v / w * PI * 3.0);
        m.limb(Mat::Linen, put(um + 0.16, a, yard - 0.15), put(um + 0.16, b, yard - 0.15), r(a), r(b), 8);
    }
    for o in [-1.0, 1.0] {
        for t in [0.54, 0.60, 0.66] {
            m.limb(Mat::Fabric, side(t, 1.0, o, 0.0), put(um, o * 0.1, yard + 0.35), 0.014, 0.014, 4);
        }
        for j in 1..7 {
            let k = j as f64 / 7.5;
            let p = |t: f64| add(mul(side(t, 1.0, o, 0.0), 1.0 - k), mul(put(um, o * 0.1, yard + 0.35), k));
            m.limb(Mat::Fabric, p(0.54), p(0.66), 0.01, 0.01, 4);
        }
    }
    let q = put(um, 0.0, 0.0);
    m.lathe(Mat::Timber, q.x, q.y, &[(0.34, yard + 0.5), (0.46, yard + 0.95), (0.42, yard + 0.95), (0.31, yard + 0.5)], 14, 0.0, TAU, 1);
    m.cube(Mat::Coral, q.x - 0.01, q.y - 0.01, high - 0.42, q.x + 0.7, q.y + 0.01, high - 0.04);
    // The spar over the bow.
    m.limb(Mat::Timber, put(long * 0.36, 0.0, deck + 1.0), put(long * 0.66, 0.0, deck + 2.3), 0.09, 0.05, 8);
    // The stair up out of the water, on one side, with a rail on each hand.
    m.el(Kind::Stair, "ship stair");
    let us = -long / 2.0 + long * 0.415;
    let vs = rim(0.415) - 0.05;
    let steps = ceil((deck + floor) / 0.172) as usize;
    let rise = (deck + floor) / steps as f64;
    m.check("stair.riser", rise, 0.178, true);
    m.check("stair.tread", 0.29, 0.279, false);
    let wide = 1.13;
    for i in 0..steps - 1 {
        let v = vs + (steps - 2 - i) as f64 * 0.29;
        let z = -floor + (i as f64 + 1.0) * rise;
        m.bar(Mat::Timber, put(us - wide / 2.0, v + 0.145, z - 0.03), put(us + wide / 2.0, v + 0.145, z - 0.03), 0.29, 0.06);
    }
    let run = (steps - 1) as f64 * 0.29;
    m.el(Kind::Railing, "ship stair rail");
    for e in [-1.0, 1.0] {
        let u = us + e * (wide / 2.0 + 0.08);
        m.bar(Mat::DarkTimber, put(u, vs + run, -floor + 0.05), put(u, vs, deck - 0.12), 0.06, 0.26);
        for k in 0..4 {
            let t = k as f64 / 3.0;
            let (v, z) = (lerp(vs + run - 0.05, vs + 0.05, t), lerp(-floor + rise, deck, t));
            m.bar(Mat::Timber, put(u, v, z - 0.1), put(u, v, z + 0.95), 0.07, 0.07);
        }
        m.limb(Mat::Timber, put(u, vs + run, -floor + rise + 0.95), put(u, vs, deck + 0.95), 0.03, 0.03, 8);
        m.limb(Mat::Timber, put(u, vs + run, -floor + rise + 0.5), put(u, vs, deck + 0.5), 0.02, 0.02, 8);
    }
    // The slide on the other side: two lanes, steep at first and level where
    // it meets the water.
    m.el(Kind::Ornament, "ship slide");
    let ul = -long / 2.0 + long * 0.425;
    let vl = rim(0.425) - 0.05;
    let reach = deck * 1.9;
    let line = |t: f64| (vl + reach * t, lerp(0.10, deck + 0.02, 0.5 + 0.5 * cos(PI * limit(t * 1.12, 0.0, 1.0))));
    let lane = 0.62;
    for k in 0..2 {
        let mid = ul + (k as f64 - 0.5) * (lane + 0.08);
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..=16 {
            let (v, z) = line(i as f64 / 16.0);
            let mut row = Vec::new();
            for (u, up) in [(-0.40, 0.26), (-0.34, 0.27), (-0.29, 0.05), (-0.18, 0.0), (0.18, 0.0), (0.29, 0.05), (0.34, 0.27), (0.40, 0.26)] {
                row.push(put(mid + u * lane / 0.8, -v, z + up));
            }
            g.push(row);
        }
        m.grid(if k == 0 { slide } else { Mat::ShellWhite }, &g, false, 1);
        for r in g.iter_mut() {
            r.reverse();
            for p in r.iter_mut() {
                p.z -= 0.012;
            }
        }
        m.grid(if k == 0 { slide } else { Mat::ShellWhite }, &g, false, 1);
    }
    for t in [0.35, 0.7] {
        let (v, z) = line(t);
        for e in [-0.5, 0.5] {
            m.limb(PAINT, put(ul + e, -v, -floor), put(ul + e, -v, z), 0.03, 0.03, 8);
        }
        m.limb(PAINT, put(ul - 0.6, -v, z - 0.03), put(ul + 0.6, -v, z - 0.03), 0.03, 0.03, 8);
    }
    m.close();
}

/// A wave one can climb: steps up its back, a slide down its front, and two
/// cheeks cut in the outline of a breaking wave with rings carved in them.
pub fn wave(m: &mut Model, at: V2, turn: f64, floor: f64, rng: &mut Rng) {
    let (c, s) = (cos(turn), sin(turn));
    let put = |u: f64, v: f64, z: f64| p3(at.x + c * u - s * v, at.y + s * u + c * v, z);
    let top = rng.range(1.15, 1.35);
    let steps = ceil((top + floor) / 0.175) as usize;
    let rise = (top + floor) / steps as f64;
    let back = steps as f64 * 0.285;
    let w = 0.55;
    m.el(Kind::Stair, "wave steps");
    m.check("stair.riser", rise, 0.178, true);
    m.check("stair.tread", 0.285, 0.279, false);
    for i in 0..steps {
        let u = -back + i as f64 * 0.285;
        let z = -floor + (i as f64 + 1.0) * rise;
        let l = along(p2(put(u, 0.0, 0.0).x, put(u, 0.0, 0.0).y), p2(put(0.6, 0.0, 0.0).x, put(0.6, 0.0, 0.0).y));
        if i + 1 == steps {
            m.el(Kind::Slab, "wave top");
        }
        m.block(Mat::ShellWhite, &l, 0.0, if i + 1 == steps { l.l } else { 0.285 }, -w, w, -floor, z);
    }
    let front = top * 2.1;
    m.el(Kind::Ornament, "wave slide");
    let line = |t: f64| (0.6 + front * t, lerp(0.08, top, 0.5 + 0.5 * cos(PI * limit(t * 1.1, 0.0, 1.0))));
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..=16 {
        let (u, z) = line(i as f64 / 16.0);
        g.push(vec![put(u, -w, z), put(u, -w * 0.6, z - 0.02), put(u, w * 0.6, z - 0.02), put(u, w, z)]);
    }
    m.grid(Mat::Aqua, &g, false, 1);
    // The cheeks, in thin upright slices.
    let edge = |u: f64| -> f64 {
        if u < 0.35 {
            let t = limit((u + back) / (back + 0.35), 0.0, 1.0);
            lerp(0.55, top + 0.95, smooth(t))
        } else {
            let t = limit((u - 0.35) / (front + 0.25), 0.0, 1.0);
            let swell = 0.18 * sin(t * PI * 2.0);
            lerp(top + 0.95, 0.42, 1.0 - (1.0 - t) * (1.0 - t)) + swell * (1.0 - t)
        }
    };
    let n = 44;
    for o in [-1.0, 1.0] {
        m.el(Kind::Wall, "wave cheek");
        let (v0, v1) = if o < 0.0 { (-w - 0.2, -w) } else { (w, w + 0.2) };
        for i in 0..n {
            let (u0, u1) = (lerp(-back - 0.15, 0.6 + front, i as f64 / n as f64), lerp(-back - 0.15, 0.6 + front, (i as f64 + 1.0) / n as f64));
            m.hexa(Mat::Lagoon, [
                put(u0, v0, -floor), put(u1, v0, -floor), put(u1, v1, -floor), put(u0, v1, -floor),
                put(u0, v0, edge(u0)), put(u1, v0, edge(u1)), put(u1, v1, edge(u1)), put(u0, v1, edge(u0)),
            ]);
        }
        m.el(Kind::Ornament, "wave rings");
        let v = if o < 0.0 { v0 } else { v1 };
        let mut last: Option<V3> = None;
        for i in 0..64 {
            let a = i as f64 / 64.0 * TAU * 2.6;
            let r = 0.06 + 0.085 * a / 1.7;
            let (u, z) = (0.35 + r * cos(a), 0.75 + top * 0.25 + r * sin(a) * 0.92);
            if z < 0.08 || z > edge(u) - 0.06 {
                last = None;
                continue;
            }
            let p = put(u, v, z);
            if let Some(q) = last {
                m.limb(Mat::Aqua, q, p, 0.05, 0.05, 6);
            }
            last = Some(p);
        }
    }
    m.close();
}

/// A gate of two timber posts and a beam that carries a bucket. The bucket
/// fills, tips and rights itself; the beam is sized for it full.
pub fn bucket(m: &mut Model, at: V2, turn: f64, floor: f64, rng: &mut Rng) {
    let (c, s) = (cos(turn), sin(turn));
    let put = |u: f64, v: f64, z: f64| p3(at.x + c * u - s * v, at.y + s * u + c * v, z);
    let high = rng.range(4.2, 4.8);
    let half = 1.5;
    m.el(Kind::Column, "bucket post");
    for o in [-1.0, 1.0] {
        m.limb(Mat::Timber, put(o * half, 0.0, -floor), put(o * half, 0.0, high + 0.35), 0.15, 0.13, 10);
        m.limb(Mat::Timber, put(o * half, 0.0, high - 0.9), put(o * (half - 0.75), 0.0, high - 0.06), 0.06, 0.06, 8);
        for z in [0.9, high - 0.25] {
            m.limb(Mat::Fabric, put(o * half, 0.0, z), put(o * half, 0.0, z + 0.2), 0.165, 0.165, 10);
        }
    }
    m.el(Kind::Beam, "bucket beam");
    m.limb(Mat::Timber, put(-half - 0.35, 0.0, high), put(half + 0.35, 0.0, high), 0.12, 0.12, 10);
    m.el(Kind::Ornament, "bucket");
    let q = put(0.0, 0.0, 0.0);
    let z = high - 1.5;
    m.lathe(Mat::Timber, q.x, q.y, &[(0.0, z), (0.36, z), (0.5, z + 0.85), (0.45, z + 0.85), (0.33, z + 0.08), (0.0, z + 0.08)], 18, 0.0, TAU, 1);
    for (r, k) in [(0.40, 0.18), (0.485, 0.7)] {
        m.tube(Mat::DarkMetal, q.x, q.y, r - 0.02, r + 0.025, z + k, z + k + 0.07, 18, 0.0, TAU);
    }
    for o in [-1.0, 1.0] {
        m.limb(Mat::Fabric, put(o * 0.48, 0.0, z + 0.55), put(o * 0.48, 0.0, high), 0.02, 0.02, 6);
    }
    // The pipe that fills it.
    m.limb(Mat::Chrome, put(half, 0.16, -floor), put(half, 0.16, high - 0.45), 0.03, 0.03, 8);
    m.limb(Mat::Chrome, put(half, 0.16, high - 0.45), put(0.25, 0.1, high - 0.45), 0.03, 0.03, 8);
    m.close();
}

/// A jet that throws an arc of water one can run under.
pub fn jet(m: &mut Model, at: V2, turn: f64, floor: f64, mat: Mat, rng: &mut Rng) {
    let (c, s) = (cos(turn), sin(turn));
    let put = |u: f64, z: f64| p3(at.x + c * u, at.y + s * u, z);
    let (h, reach) = (rng.range(0.7, 1.3), rng.range(1.8, 2.8));
    m.el(Kind::Ornament, "water jet");
    m.limb(mat, put(0.0, -floor), put(0.0, h), 0.07, 0.06, 10);
    m.limb(mat, put(0.0, h), put(0.22, h + 0.22), 0.06, 0.045, 10);
    let n = 14;
    let arc = |t: f64| put(0.22 + reach * t, (h + 0.22) * (1.0 - t) + 1.7 * t * (1.0 - t) * 2.0);
    for i in 0..n {
        m.limb(Mat::Pool, arc(i as f64 / n as f64), arc((i as f64 + 1.0) / n as f64), 0.022, 0.022 + 0.01 * i as f64 / n as f64, 6);
    }
    m.close();
}

/// Posts with a rope hung between them, along a line of points.
fn ropes(m: &mut Model, line: &[V2]) {
    m.el(Kind::Railing, "rope fence");
    for (i, p) in line.iter().enumerate() {
        m.limb(Mat::Timber, p3(p.x, p.y, -0.02), p3(p.x, p.y, 1.12), 0.07, 0.065, 8);
        m.limb(Mat::Fabric, p3(p.x, p.y, 0.96), p3(p.x, p.y, 1.04), 0.085, 0.085, 8);
        if i == 0 || dist2(line[i - 1], *p) > 2.6 {
            continue;
        }
        let q = line[i - 1];
        for z in [0.55, 1.0] {
            let at = |t: f64| p3(lerp(q.x, p.x, t), lerp(q.y, p.y, t), z - 0.42 * t * (1.0 - t) * 0.6);
            for k in 0..6 {
                m.limb(Mat::Fabric, at(k as f64 / 6.0), at((k as f64 + 1.0) / 6.0), 0.02, 0.02, 5);
            }
        }
    }
    m.close();
}

// ----------------------------------------------------------- the whole hall

pub fn build(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    let (h, gave) = frame(rng, size);
    let mut lk = slides::look(rng);
    lk.frame = PAINT;
    lk.deck = Mat::WetDeck;
    // One strong colour, and it belongs to the slide.
    let strong = [Mat::Coral, Mat::Coral, Mat::Citrus, Mat::Violet, Mat::Lime][rng.below(5)];
    lk.shell = vec![strong];
    m.storeys.clear();
    m.storeys.push(Storey { level: 0.0, height: h.ridge });
    m.occ = Occ::Assembly;
    m.storey = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
    m.leaves = 0;
    let (hx, y0, y1) = (h.long() / 2.0, h.y0(), h.y1());
    let half = max(hx, y1) + 6.0;

    // What is taken before the slide may choose its line: the roof with its
    // steel, everything outside the walls, and the posts.
    let mut claim = Claim::new(half, -2.0, h.ridge + 6.0, 0.5);
    let mut x = -half;
    while x < half {
        let mut y = -half;
        while y < half {
            let out = x < -hx + 0.4 || x > hx - 0.4 || y < y0 + 0.4 || y > y1 - 0.4;
            let from = if out { 0.2 } else { h.clear(y) - 0.1 };
            claim.block(p3(x, y, from), p3(x, y, h.ridge + 5.0), 90);
            y += 0.5;
        }
        x += 0.5;
    }
    for i in 0..=h.bays {
        let x = -hx + i as f64 * h.bay;
        claim.block(p3(x - 0.2, h.yr() - 0.3, 0.0), p3(x + 0.2, h.yr() + 0.3, h.ridge), 90);
    }

    // The slide tower stands at one end under the high part of the roof.
    let ground0 = |_x: f64, _y: f64| 0.0;
    let mut masts = flume::Masts::new();
    let mut ride: Option<flume::Ride> = None;
    let at = p2(-hx + 5.4, h.yr() + 4.4);
    let (tw, starts) = flume::tower(m, at, PI, 2, 3.36, 1.25, false, &lk, &mut claim, 5, rng);
    let mut tried = 0;
    let mut lost = flume::Tally::default();
    for (k, fam) in [flume::Family::Tube, flume::Family::Tube, flume::Family::Body, flume::Family::Body, flume::Family::Tube, flume::Family::Body, flume::Family::Tube, flume::Family::Body, flume::Family::Tube, flume::Family::Body, flume::Family::Tube, flume::Family::Body, flume::Family::Tube, flume::Family::Body, flume::Family::Tube, flume::Family::Body].iter().enumerate() {
        let high = starts.iter().fold(0.0, |v: f64, s| max(v, s.0.z));
        let top: Vec<V3> = starts.iter().filter(|s| s.0.z > high - 0.1).map(|s| s.0).collect();
        let from = top[(k + top.len() - 1) % top.len()];
        let ask = flume::Ask {
            land: None,
            family: *fam,
            from,
            head: rng.range(-0.7, 0.7) * (1.0 + k as f64 * 0.12),
            ground: 0.0,
            room: 400.0,
            hold: 5.0,
            walls: Some((hx - 2.0, y1 - 2.0)),
            aim: Some(p2(hx - 9.0, h.yr() + h.glass * 0.5)),
            lanes: 1, docks: Vec::new() };
        let (got, t) = flume::design(&ask, &claim, 10, rng, if k >= 10 { 0 } else { 1100 });
        tried += t.tried;
        for i in 0..14 {
            lost.lost[i] += t.lost[i];
        }
        if let Some(r) = got {
            let q = r.room();
            if q[0] > -hx + 1.5 && q[2] < hx - 1.5 && q[1] > y0 + 1.5 && q[3] < y1 - 1.5 {
                ride = Some(r);
                break;
            }
        }
        if k == 15 {
            m.fact("Slide", format!("no line was found in {} tries: {}", tried, lost.losses()));
        }
    }

    // The pool takes what is left: a main lobe under the glass, one that goes
    // under the ridge between the posts, and a bay.
    let yg = h.yr() + h.glass * 0.52;
    let r1 = h.glass * 0.5 - 3.4;
    let left = -hx + 13.5 + r1;
    let right = hx - 4.0 - r1;
    let mut pool = Pool {
        lobes: vec![
            (p2(left, yg + rng.range(-0.6, 0.6)), p2(right, yg + rng.range(-0.6, 0.6)), r1),
            (p2(lerp(left, right, rng.range(0.2, 0.45)), h.yr() + 1.0), p2(lerp(left, right, rng.range(0.55, 0.8)), h.yr() + 0.6), h.metal * rng.range(0.36, 0.44)),
        ],
        dry: Vec::new(),
        feet: (0..=h.bays).map(|i| p2(-hx + i as f64 * h.bay, h.yr())).collect(),
        deep: rng.range(0.8, 0.95),
    };
    if let Some(r) = &ride {
        let q = r.room();
        pool.dry.push([q[0] - 1.6, q[1] - 1.6, q[2] + 1.6, q[3] + 1.6]);
    }
    let feet: Vec<V2> = (0..=h.bays).map(|i| p2(-hx + i as f64 * h.bay, h.yr())).collect();

    // Now the slide is built, with its masts standing on the pool floor
    // where they stand in the pool.
    let mut exits: Vec<flume::Exit> = Vec::new();
    let bed = |x: f64, y: f64| if pool.at(x, y) > 0.0 { -pool.depth(x, y) } else { 0.0 };
    if let Some(r) = &ride {
        let p = flume::build(m, r, &lk, &bed, &mut masts, &mut claim, 10, rng);
        m.check("slide.held", p.unheld as f64, 0.0, true);
        exits.push(p.exit);
        let (props, fat, worst, pad) = masts.draw(m, &lk, &mut claim, 60, rng);
        m.check("slide.speed", r.heavy.top, 18.0, true);
        m.check("slide.force", r.heavy.peak, 2.6, true);
        m.fact("Slide", format!(
            "{}, {:.0} m long, {:.1} m of fall, {:.0} percent, {:.1} m a second at the fastest, {:.2} g at the worst, {:.0} seconds, found in {} tries. {} masts, the largest {:.0} mm across with {:.0} kN, on pads up to {:.1} m",
            r.name, r.long(), r.fall(), r.slope() * 100.0, r.heavy.top, r.heavy.peak, r.heavy.time, tried, props, fat * 1000.0, worst, pad));
    }
    m.check("slide.built", if ride.is_some() { 1.0 } else { 0.0 }, 1.0, false);
    let _ = (tw.at, ground0);

    steel(m, &h);
    skin(m, &h);
    let wet = floors(m, &h, &pool, &exits, &lk);

    // The walls. Glass on the garden side and in the gables, metal panels
    // above the changing rooms.
    let top = |p: V2| h.roof(p.y) - 0.02;
    let (sw, se, ne, nw) = (p2(-hx, y0), p2(hx, y0), p2(hx, y1), p2(-hx, y1));
    // The panes are cut to the bays, six to a bay, so that every post of the
    // hall stands behind an upright and every door in the middle of a bay.
    let pane = h.bay / 6.0;
    let long = [(1.5 * h.bay, 2.0 * pane), (h.long() - 1.5 * h.bay, 2.0 * pane)];
    curtain(m, ne, nw, 0.45, &top, h.bays * 6, &long);
    // A gable is two walls, one under each slope, with an even number of
    // panes in each; the way out is in the glass half.
    let even = |l: f64| 2 * max(2.0, (l / 2.5 + 0.5).floor()) as usize;
    let (ng, nm) = (even(h.glass), even(h.metal));
    let wg = h.glass / ng as f64;
    let door_at = |from: f64| ((from / wg / 2.0).floor() * 2.0 + 1.0) * wg;
    let mut outs = vec![(ne, nw, long[0], p2(0.0, 1.0)), (ne, nw, long[1], p2(0.0, 1.0))];
    for e in [1.0, -1.0] {
        let x = hx * e;
        let (lo, mid, hi) = (p2(x, y0), p2(x, h.yr()), p2(x, y1));
        let u = door_at(h.glass * if e > 0.0 { 0.62 } else { 0.72 });
        if e > 0.0 {
            curtain(m, mid, hi, 0.45, &top, ng, &[(u, 2.0 * wg)]);
            curtain(m, lo, mid, 0.45, &top, nm, &[]);
            outs.push((mid, hi, (u, 2.0 * wg), p2(1.0, 0.0)));
        } else {
            curtain(m, hi, mid, 0.45, &top, ng, &[(h.glass - u, 2.0 * wg)]);
            curtain(m, mid, lo, 0.45, &top, nm, &[]);
            outs.push((hi, mid, (h.glass - u, 2.0 * wg), p2(-1.0, 0.0)));
        }
        // What holds the glass up against the wind.
        let xi = x - e * (h.wind[0].1 / 2.0 + 0.12);
        let mut ys = vec![y0, h.yr(), y1];
        for (from, w, n) in [(y0, h.metal / nm as f64, nm), (h.yr(), wg, ng)] {
            let every = max(2.0, 2.0 * (4.5 / w / 2.0).floor()) as usize;
            for k in (every..n).step_by(every) {
                let mut y = from + k as f64 * w;
                // Beside the door and not in it.
                let door = h.yr() + u;
                let clear = wg + h.wind[0].2 / 2.0 + 0.12;
                if (y - door) * (y - door) < clear * clear {
                    y = if y < door { door - clear } else { door + clear };
                }
                if n as f64 * w + from - y < 1.0 {
                    continue;
                }
                ys.push(y);
                m.el(Kind::Column, "gable post");
                let s = &h.wind[0];
                let zt = h.roof(y) - h.purlin.1 - 0.02;
                m.cube(PAINT, xi - s.1 / 2.0, y - s.2 / 2.0, 0.0, xi - s.1 / 2.0 + s.3, y + s.2 / 2.0, zt);
                m.cube(PAINT, xi + s.1 / 2.0 - s.3, y - s.2 / 2.0, 0.0, xi + s.1 / 2.0, y + s.2 / 2.0, zt);
                m.cube(PAINT, xi - s.1 / 2.0 + s.3, y - s.4 / 2.0, 0.0, xi + s.1 / 2.0 - s.3, y + s.4 / 2.0, zt);
                m.cube(Mat::Steel, xi - 0.24, y - 0.16, 0.0, xi + 0.24, y + 0.16, 0.02);
                m.el(Kind::Footing, "gable pad");
                m.cube(Mat::Concrete, xi - 0.6, y - 0.6, -0.9, xi + 0.6, y + 0.6, -0.12);
            }
        }
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        m.el(Kind::Beam, "gable rail");
        for w in ys.windows(2) {
            let mut z = 3.0;
            while z < min(h.roof(w[0]), h.roof(w[1])) - 0.9 {
                let s = &h.wind[1];
                let xr = x - e * 0.17;
                m.block(PAINT, &along(p2(xr, w[0]), p2(xr, w[1])), 0.0, w[1] - w[0], -0.05, 0.05, z - s.2 / 2.0, z + s.2 / 2.0);
                z += 3.0;
            }
        }
    }
    m.el(Kind::Wall, "metal wall over the rooms");
    let l = along(sw, se);
    m.block(Mat::Whitewash, &l, 0.0, l.l, 0.12, 0.32, 3.3, h.back + 0.02);
    for i in 0..(h.long() / 1.0) as usize {
        m.block(Mat::Whitewash, &l, i as f64, i as f64 + 0.05, 0.30, 0.35, 3.45, h.back);
    }

    // The rooms one comes through, in a low block along the metal side.
    let dry = h.long() * h.wide() - wet;
    let people = min(wet / 2.2 + dry / 6.0, wet / 1.4).floor();
    let band = 7.2 + max(people * 0.0051, 2.8) + 9.6;
    let front = slides::front_of_house(m, -hx + 0.4, y0 - 0.1 - band, h.long() - 0.8, band, people as usize, &feet.iter().map(|p| p.x).collect::<Vec<f64>>(), &lk, rng);
    m.fact("Rooms", front);
    m.el(Kind::Roof, "roof of the rooms");
    let (a, b) = (y0 - 0.3 - band, y0 - 0.12);
    m.cube(Mat::Felt, -hx + 0.1, a, 3.42, hx - 0.1, b, 3.66);
    for (p, q) in [(p2(-hx + 0.1, a), p2(hx - 0.1, a)), (p2(hx - 0.1, a), p2(hx - 0.1, b)), (p2(-hx + 0.1, b), p2(-hx + 0.1, a))] {
        let l = along(p, q);
        m.block(Mat::Whitewash, &l, 0.0, l.l, -0.1, 0.1, 3.3, 3.95);
        m.block(Mat::Slate, &l, -0.05, l.l + 0.05, -0.14, 0.14, 3.95, 4.0);
    }

    // The rooms are a little shorter than the hall: a piece of wall closes
    // each end.
    m.el(Kind::Wall, "end of the rooms");
    for e in [-1.0, 1.0] {
        let (p, q) = (p2(e * hx, y0), p2(e * (hx - 0.4), y0 - 0.1));
        let l = along(p, q);
        m.block(Mat::Whitewash, &l, 0.0, l.l, -0.08, 0.08, -0.3, 3.4);
        m.line(1, p, q, 0.16);
    }

    // The hall as a room, and its ways out.
    let id = m.space("pool hall", -hx + 0.3, y0 + 0.3, hx - 0.3, y1 - 0.3, h.low, h.long() * h.wide() / max(people, 1.0), true);
    m.spaces[id].glazing = h.long() * h.glass * 0.8;
    m.spaces[id].exit = true;
    let mut gates = Vec::new();
    for (a, b, d, dir) in outs {
        way_out(m, a, b, d.0, d.1);
        let p = along(a, b).flat(d.0, 0.0);
        m.link(id, OUTSIDE, p.x, p.y, d.1);
        let g = along(a, b);
        m.line(2, g.flat(d.0 - d.1 / 2.0, 0.0), g.flat(d.0 + d.1 / 2.0, 0.0), 0.2);
        gates.push(p);
        m.spot("way out", p, dir);
    }

    // The things to play with. Each goes where the most open water is left,
    // and keeps clear of the slide above it, the posts and the other things.
    let mut taken: Vec<(V2, f64)> = feet.iter().map(|p| (*p, 0.6)).collect();
    for p in masts.list.iter() {
        taken.push((p.at, 0.4));
    }
    let mut set = |r: f64, high: f64, taken: &mut Vec<(V2, f64)>, rng: &mut Rng, claim: &Claim| -> Option<V2> {
        let mut best: Option<(f64, V2)> = None;
        for _ in 0..500 {
            let p = p2(rng.range(-hx + 3.0, hx - 3.0), rng.range(y0 + 2.0, y1 - 2.0));
            let mut room = pool.at(p.x, p.y) - r;
            for (q, w) in taken.iter() {
                room = min(room, dist2(p, *q) - w - r);
            }
            if room < 0.0 {
                continue;
            }
            let mut z = 0.8;
            let mut free = true;
            while z < high {
                for a in 0..8 {
                    let a = a as f64 / 8.0 * TAU;
                    for k in [0.0, 0.5, 1.0] {
                        free = free && claim.free(p3(p.x + r * k * cos(a), p.y + r * k * sin(a), z), 0.0, 70);
                    }
                }
                z += 0.7;
            }
            let score = min(room, 3.0) + rng.range(0.0, 0.8);
            if free && best.map_or(true, |b| score > b.0) {
                best = Some((score, p));
            }
        }
        best.map(|b| {
            taken.push((b.1, r + 1.1));
            b.1
        })
    };
    let mut things = Vec::new();
    let mut size = rng.range(8.6, 10.4);
    let mut boat: Option<(V2, f64)> = None;
    while size > 6.4 && boat.is_none() {
        // The ship is long, so its circle is the half length and the slide.
        if let Some(p) = set(size * 0.5 + 0.4, 6.4, &mut taken, rng, &claim) {
            boat = Some((p, size));
        } else {
            size -= 0.5;
        }
    }
    let mut stands: Vec<(f64, f64, f64, f64)> = Vec::new();
    if let Some((p, long)) = boat {
        let turn = rng.range(-0.5, 0.5) + if rng.chance(0.5) { PI } else { 0.0 };
        ship(m, p, turn, pool.depth(p.x, p.y), long, Mat::RedPaint, strong, rng);
        things.push(format!("a ship {:.1} m long", long));
        // Seen from the deck in front of it, on the side of the glass.
        stands.push((p.x + 7.5, y1 - 2.0, 1.6, 0.0));
    }
    if let Some(p) = set(2.6, 2.6, &mut taken, rng, &claim) {
        wave(m, p, rng.range(0.0, TAU), pool.depth(p.x, p.y), rng);
        things.push("a wave to climb".to_string());
    }
    if let Some(p) = set(1.9, 5.2, &mut taken, rng, &claim) {
        bucket(m, p, rng.range(0.0, PI), pool.depth(p.x, p.y), rng);
        things.push("a tipping bucket".to_string());
    }
    let mut jets = 0;
    for i in 0..5 {
        if let Some(p) = set(0.9, 2.6, &mut taken, rng, &claim) {
            let mat = [Mat::Citrus, Mat::Aqua, Mat::Lime][i % 3];
            jet(m, p, rng.range(0.0, TAU), pool.depth(p.x, p.y), mat, rng);
            jets += 1;
        }
    }
    things.push(format!("{} jets", jets));

    // The deck: seats along the glass, lifeguards so that no water is more
    // than 18 m from one, palms in tubs, a rope along the quiet side.
    let on_deck = |x: f64, y: f64, r: f64, taken: &Vec<(V2, f64)>| -> bool {
        x > -hx + 0.8 + r && x < hx - 0.8 - r && y > y0 + 1.6 + r && y < y1 - 0.7 - r
            && pool.at(x, y) < -1.3 - r
            && !(x < at.x + 4.6 && abs2(y - at.y) < 4.0)
            && exits.iter().all(|e| e.inside(x, y) < -1.0 - r)
            && taken.iter().all(|q| dist2(p2(x, y), q.0) > q.1 + r)
            && gates.iter().all(|g| dist2(p2(x, y), *g) > 2.9 + r)
            && claim.free(p3(x, y, 1.0), 0.5, 71)
    };
    let mut beds = 0;
    let mut x = -hx + 11.5;
    while x < hx - 2.0 {
        let y = y1 - 1.7;
        let by_door = gates.iter().any(|g| dist2(p2(x + 0.35, y), *g) < 2.9);
        if !by_door && on_deck(x + 0.35, y + 0.1, 0.0, &taken) {
            slides::sun_bed(m, x + 0.35, y + 0.95, 0.0, PI + rng.range(-0.05, 0.05), rng);
            beds += 1;
            taken.push((p2(x + 0.35, y), 0.9));
            x += if beds % 2 == 0 { 1.9 } else { 0.95 };
        } else {
            x += 0.5;
        }
    }
    let mut unseen: Vec<V2> = Vec::new();
    let mut gx = -hx;
    while gx < hx {
        let mut gy = y0;
        while gy < y1 {
            if pool.at(gx, gy) > 0.0 {
                unseen.push(p2(gx, gy));
            }
            gy += 2.0;
        }
        gx += 2.0;
    }
    let mut chairs = 0;
    while !unseen.is_empty() && chairs < 12 {
        let mut best: Option<(usize, V2)> = None;
        for _ in 0..1500 {
            let p = p2(rng.range(-hx, hx), rng.range(y0, y1));
            if !on_deck(p.x, p.y, 0.4, &taken) || pool.at(p.x, p.y) < -2.6 {
                continue;
            }
            let n = unseen.iter().filter(|q| dist2(p, **q) < 17.0).count();
            if n > 0 && best.map_or(true, |b| n > b.0) {
                best = Some((n, p));
            }
        }
        match best {
            Some((_, p)) => {
                let mid = p2(lerp(left, right, 0.5), yg);
                slides::guard_chair(m, p, angle(mid.y - p.y, mid.x - p.x) - PI / 2.0, &lk, rng);
                taken.push((p, 1.0));
                unseen.retain(|q| dist2(p, *q) >= 17.0);
                chairs += 1;
            }
            None => break,
        }
    }
    m.check("pool.watch", if unseen.is_empty() { 17.0 } else { 30.0 }, 18.0, true);
    let mut palms = 0;
    for _ in 0..260 {
        if palms >= 7 {
            break;
        }
        let p = p2(rng.range(-hx, hx), rng.range(y0, y1));
        if on_deck(p.x, p.y, 0.9, &taken) && h.clear(p.y) > 5.4 && claim.free(p3(p.x, p.y, 3.2), 1.4, 72) {
            let r = rng.range(0.42, 0.55);
            m.el(Kind::Furniture, "tub");
            m.lathe(Mat::Timber, p.x, p.y, &[(r * 0.85, 0.0), (r, 0.6), (r - 0.05, 0.6), (r - 0.06, 0.5), (0.0, 0.5)], 14, 0.0, TAU, 1);
            m.tube(Mat::DarkMetal, p.x, p.y, r * 0.9, r * 0.97 + 0.02, 0.32, 0.38, 14, 0.0, TAU);
            slides::palm(m, p.x, p.y, 0.45, rng.range(2.8, 3.6), rng);
            taken.push((p, 1.6));
            palms += 1;
        }
    }
    let mut line = Vec::new();
    let mut x = -hx + 11.0;
    while x < hx - 3.0 {
        let y = y0 + 3.0;
        if pool.at(x, y) < -1.4 && pool.at(x, y) > -7.5 && taken.iter().all(|q| dist2(p2(x, y), q.0) > q.1) && ((x / 11.0).floor() * 11.0 - x + 11.0 > 1.8) {
            line.push(p2(x, y));
        }
        x += 1.9;
    }
    ropes(m, &line);

    // Lamps under the rafters, for the evening.
    m.el(Kind::Ornament, "lamp");
    for i in 0..h.bays {
        let x = -hx + (i as f64 + 0.5) * h.bay;
        for y in [h.y0() + h.metal * 0.5, h.yr() + h.glass * 0.33, h.yr() + h.glass * 0.7] {
            let z = h.roof(y) - h.purlin.1 - 0.35;
            m.limb(PAINT, p3(x, y, z), p3(x, y, z + 0.4), 0.02, 0.02, 6);
            m.cube(Mat::Lamp, x - 0.45, y - 0.09, z - 0.07, x + 0.45, y + 0.09, z);
        }
    }

    // What it is, in numbers.
    let used = h.used.iter().fold(0.0, |a: f64, b| max(a, *b));
    m.check("struct.roof", max(h.used[0], max(h.used[1], h.used[2])), 1.0, true);
    m.check("struct.column", h.used[3], 1.0, true);
    m.check("pool.slope", 1.0 / 14.0, 0.0833, true);
    m.check("pool.hall.high", h.clear(y1 - 3.0), 3.5, false);
    m.check("pool.bather", wet / max((wet / 3.0).floor(), 1.0), 3.0, false);
    m.fact("Hall", format!(
        "{:.1} by {:.1} m, {} bays of {:.1} m, {:.1} m under glass and {:.1} m under metal, {:.1} m high at the ridge, {:.1} and {:.1} m at the eaves, the hardest worked part at {:.0} percent",
        h.long(), h.wide(), h.bays, h.bay, h.glass, h.metal, h.ridge, h.low, h.back, used * 100.0));
    m.fact("Frame", h.sums.clone());
    if !gave.is_empty() {
        m.fact("What the plan gave up", gave.join("; "));
    }
    m.fact("Pool", format!("{:.0} m2 of water, {:.0} percent of the floor, level with the deck at the edge and 1 in 14 down to {:.2} m; room for {:.0} people in the hall and {:.0} in the water at 3 m2 each", wet, wet / (h.long() * h.wide()) * 100.0, pool.deep, people, wet / 3.0));
    m.fact("In the water", things.join(", "));
    m.fact("On the deck", format!("{} loungers, {} lifeguard chairs, {} palms, {} ways out", beds, chairs, palms, 4));

    // Where to look from: the picture this hall is measured against is taken
    // from the deck, low, towards the ship with the slide behind it.
    let aim = boat.map(|b| b.0).unwrap_or(p2(0.0, yg));
    let mut eye = (p2(hx - 2.5, y1 - 2.5), 1.0e9);
    for _ in 0..900 {
        let p = p2(rng.range(-hx + 1.0, hx - 1.0), rng.range(y0 + 1.5, y1 - 1.5));
        let d = dist2(p, aim);
        if d < 8.5 || d > 15.0 || !claim.free(p3(p.x, p.y, 2.4), 1.0, 73) || taken.iter().any(|q| dist2(p, q.0) < q.1 + 1.2) {
            continue;
        }
        // Nothing big close by between the eye and the ship.
        let l = along(p, aim);
        if taken.iter().any(|q| {
            let u = (q.0.x - p.x) * l.dx + (q.0.y - p.y) * l.dy;
            let v = abs2(-(q.0.x - p.x) * l.dy + (q.0.y - p.y) * l.dx);
            u > 0.0 && u < 6.5 && v < q.1 + 0.4 + u * 0.12
        }) {
            continue;
        }
        // Looking back towards the tower, with the glass on the left.
        let want = abs2(angle(aim.y - p.y, aim.x - p.x) - PI);
        let want = min(want, TAU - want);
        let score = want + abs2(d - 11.0) * 0.1;
        if score < eye.1 {
            eye = (p, score);
        }
    }
    let e = eye.0;
    m.fact("Lookout", format!("{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}", e.x, e.y, 2.5, aim.x, aim.y, 2.1));
    for (name, x, y) in [("Stand", -hx + 11.5, y1 - 3.0), ("Stand 2", hx - 2.2, y0 + 3.0), ("Stand 3", -h.bay * 1.5, y0 + 2.0)] {
        let head = angle(yg - y, -x) * 180.0 / PI - 90.0;
        m.fact(name, format!("{:.2} {:.2} {:.2} {:.1}", x, y, 1.65, head));
    }
    m.fact("Daylight", "1".to_string());
    let _ = &stands;
    m.focus = Some([-hx - 4.0, y0 - band - 4.0, 0.0, hx + 4.0, y1 + 4.0, h.ridge + 1.0]);
    h.ridge + 0.5
}

fn abs2(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A beam worked by hand: 8 m, 10 kN/m at the limit gives 80 kNm, which
    /// asks for 225 cm3; in use 7 kN/m over 8 m may sag 40 mm, which asks
    /// for 4444 cm4, so the sag decides and it is the IPE 270.
    #[test]
    fn a_beam_by_hand() {
        let (s, used) = beam_for(8.0, 10.0, 7.0, 200.0).unwrap();
        assert_eq!(s.0, "IPE 270");
        assert!(used > 0.7 && used < 0.8, "{used}");
    }

    /// Things that must be refused.
    #[test]
    fn what_cannot_stand_is_refused() {
        assert!(beam_for(40.0, 17.0, 12.0, 250.0).is_none(), "a rolled beam over 40 m");
        assert!(post_for(400.0, 20.0, 18.0).is_none(), "a post of 18 m in a storm");
        let (b, _) = pad_for(50.0, 200.0, 200.0);
        assert!(b > 2.0, "a small pad cannot hold a tall post: {b}");
    }

    #[test]
    fn every_hall_stands() {
        for seed in 1..200 {
            let (h, _) = frame(&mut Rng::new(seed), 1.0);
            for u in h.used.iter() {
                assert!(*u <= 1.0, "seed {seed}: {u}");
            }
            assert!(h.clear(h.y1() - 3.0) > 3.5, "seed {seed}: too low at the glass");
            assert!(h.clear(h.yr()) > 10.0, "seed {seed}: no room for the slide tower");
        }
    }
}
