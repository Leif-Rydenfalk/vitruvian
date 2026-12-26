//! The great lagoon hall: a town of water under one arched roof.
//!
//! A row of steel arches, closed at both ends by half a dome, over a floor
//! two hundred metres long. At one end a lagoon lies against a painted sky,
//! and its beach climbs in rings to the deck, so that everybody sees the
//! water over the heads of those in front. In the middle a garden with a
//! winding path, and a river round it. At the other end the slide towers.
//!
//! The arch is calculated as an arch with three hinges, which can be solved
//! by hand: one hinge at each foot and one at the crown. Snow lies on all of
//! it or on one half of it, and the wind pushes one side and sucks at the
//! rest. The tube, the depth of the truss and the tie under the floor follow
//! from that, and where no tube will do, the arch grows deeper.

use crate::flume;
use crate::harbour::{self, beam_for, Pool};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::slides::{self, Claim};

const FY: f64 = 355.0e3;
const E: f64 = 210.0e6;

/// A round tube: across and wall in metres. Its numbers are geometry, so
/// they are calculated here and not read from a table.
#[derive(Clone, Copy)]
pub struct Tube(pub f64, pub f64);

impl Tube {
    pub fn area(&self) -> f64 {
        PI * (self.0 - self.1) * self.1
    }
    pub fn gyration(&self) -> f64 {
        root(self.0 * self.0 + (self.0 - 2.0 * self.1) * (self.0 - 2.0 * self.1)) / 4.0
    }
    /// What it carries pressed over a free length, EN 1993-1-1 6.3.1 with
    /// curve a for a tube rolled hot.
    pub fn carries(&self, free: f64) -> f64 {
        let bar = free / self.gyration() / (PI * root(E / FY));
        let phi = 0.5 * (1.0 + 0.21 * (bar - 0.2) + bar * bar);
        let chi = min(1.0 / (phi + root(max(phi * phi - bar * bar, 0.0))), 1.0);
        chi * self.area() * FY
    }
    pub fn say(&self) -> String {
        format!("{:.0} x {:.0} mm", self.0 * 1000.0, self.1 * 1000.0)
    }
}

const TUBES: [Tube; 9] = [
    Tube(0.1143, 0.0063), Tube(0.1397, 0.008), Tube(0.1683, 0.010), Tube(0.2191, 0.0125), Tube(0.273, 0.0125),
    Tube(0.3239, 0.016), Tube(0.4064, 0.016), Tube(0.508, 0.020), Tube(0.610, 0.025),
];

/// The arch: half its span, its rise, and how square its shoulders are.
#[derive(Clone)]
pub struct Arch {
    pub a: f64,
    pub f: f64,
    pub n: f64,
    pub step: f64,
    pub deep: f64,
    pub chord: Tube,
    pub web: Tube,
    pub used: f64,
    pub push: f64,
    pub foot: f64,
    pub sums: String,
}

impl Arch {
    /// A point of the arch at an angle from 0 to PI, and the way out of it.
    pub fn at(&self, t: f64) -> (V2, V2) {
        let p = |t: f64| {
            let (c, s) = (cos(t), max(sin(t), 0.0));
            let y = pow(if c < 0.0 { -c } else { c }, 2.0 / self.n) * if c < 0.0 { -1.0 } else { 1.0 };
            p2(self.a * y, self.f * pow(s, 2.0 / self.n))
        };
        let (u, v) = (p(max(t - 0.004, 0.0)), p(min(t + 0.004, PI)));
        let l = max(dist2(u, v), 1e-9);
        (p(t), p2((v.y - u.y) / l, -(v.x - u.x) / l))
    }
    /// How high the skin is at a distance from the middle.
    pub fn high(&self, d: f64) -> f64 {
        let d = if d < 0.0 { -d } else { d } / self.a;
        if d >= 1.0 {
            0.0
        } else {
            self.f * pow(1.0 - pow(d, self.n), 1.0 / self.n)
        }
    }
    pub fn turn(&self, z: f64) -> f64 {
        asin01(pow(limit(z / self.f, 0.0, 1.0), self.n / 2.0))
    }
}

fn pow(x: f64, p: f64) -> f64 {
    if x <= 0.0 {
        0.0
    } else {
        x.powf(p)
    }
}

fn asin01(x: f64) -> f64 {
    angle(x, root(max(1.0 - x * x, 0.0)))
}

fn abs(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

/// The most that presses, bends and shears the arch, over all loads, then
/// the push outward at a foot and the weight on it. kN and kNm.
fn solve(h: &Arch) -> [f64; 5] {
    let n = 120;
    let pts: Vec<V2> = (0..=n).map(|i| h.at(PI * i as f64 / n as f64).0).collect();
    let mut most = [0.0; 5];
    for case in 0..4 {
        // 0 snow everywhere, 1 snow on one half, 2 wind, 3 wind and snow.
        let mut load: Vec<(V2, V2)> = Vec::new();
        for i in 0..n {
            let (p, q) = (pts[i], pts[i + 1]);
            let l = dist2(p, q);
            let mid = p2((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
            let flat = abs(q.x - p.x);
            let tilt = angle(abs(q.y - p.y), flat) * 180.0 / PI;
            // Skin and purlins 0.40, the truss 0.45, lamps and pipes 0.10.
            let mut down = 1.35 * 0.95 * h.step * l;
            // Snow slides off what is steeper than 60 degrees.
            let snow = 0.8 * limit((60.0 - tilt) / 30.0, 0.0, 1.0) * h.step * flat;
            let on = match case { 0 => 1.0, 1 => if mid.x > 0.0 { 1.0 } else { 0.5 }, 2 => 0.0, _ => 0.5 };
            down += 1.5 * snow * on;
            let mut f = p2(0.0, -down);
            if case >= 2 {
                // Wind of 0.9 kN/m2, which is that of a hall forty metres
                // high: pushed at on one side, sucked at over the crown.
                let out = h.at(PI * (i as f64 + 0.5) / n as f64).1;
                let c = if mid.x > 0.6 * h.a { -0.7 } else if mid.x > -0.5 * h.a { 0.8 } else { 0.4 };
                let w = 1.5 * 0.9 * c * h.step * l * if case == 3 { 0.6 } else { 1.0 };
                f = p2(f.x + out.x * w, f.y + out.y * w);
            }
            load.push((mid, f));
        }
        // Round the far foot, then round the hinge at the crown.
        let mut va = 0.0;
        for (p, f) in load.iter() {
            va += (p.x + h.a) * f.y - p.y * f.x;
        }
        // The first point is the foot at +a; turning about the foot at -a.
        let va = -va / (2.0 * h.a);
        let mut left = 0.0;
        for (p, f) in load.iter().take(n / 2) {
            left += p.x * f.y - (p.y - h.f) * f.x;
        }
        let ha = -(h.a * va + left) / h.f;
        let (mut fx, mut fy) = (ha, va);
        most[3] = max(most[3], abs(ha));
        most[4] = max(most[4], abs(va));
        for i in 1..n {
            fx += load[i - 1].1.x;
            fy += load[i - 1].1.y;
            let c = pts[i];
            let mut m = (h.a - c.x) * va - (0.0 - c.y) * ha;
            for (p, f) in load.iter().take(i) {
                m += (p.x - c.x) * f.y - (p.y - c.y) * f.x;
            }
            let (t0, t1) = (pts[i - 1], pts[i + 1]);
            let l = dist2(t0, t1);
            let d = p2((t1.x - t0.x) / l, (t1.y - t0.y) / l);
            most[0] = max(most[0], abs(fx * d.x + fy * d.y));
            most[1] = max(most[1], abs(m));
            most[2] = max(most[2], abs(fx * d.y - fy * d.x));
        }
    }
    most
}

/// Sizes the arch. The truss grows deeper until a tube that can be bought
/// will do for its chords.
pub fn arch(a: f64, f: f64, n: f64, step: f64) -> Arch {
    let mut h = Arch { a, f, n, step, deep: 1.8, chord: TUBES[8], web: TUBES[2], used: 9.0, push: 0.0, foot: 0.0, sums: String::new() };
    let q = solve(&h);
    let panel = 3.0;
    loop {
        // Two chords outside and one inside, so each outer one has a quarter
        // of the pressing and half of the bending, the inner one half of it.
        let force = q[0] / 2.0 + q[1] / h.deep;
        if let Some(c) = TUBES.iter().filter(|c| c.0 <= 0.33).find(|c| force <= c.carries(panel)) {
            h.chord = *c;
            h.used = force / c.carries(panel);
            break;
        }
        if h.deep >= 5.0 {
            let c = TUBES.iter().find(|c| force <= c.carries(panel)).unwrap_or(&TUBES[8]);
            h.chord = *c;
            h.used = force / c.carries(panel);
            break;
        }
        h.deep += 0.2;
    }
    // The webs share the shear between two planes, at about 50 degrees.
    let web = q[2] / 2.0 / 0.77;
    let long = root(h.deep * h.deep + 1.5 * 1.5);
    h.web = *TUBES.iter().find(|c| web <= c.carries(long)).unwrap_or(&TUBES[8]);
    h.push = q[3];
    h.foot = q[4];
    let tie = q[3] / FY;
    h.sums = format!(
        "Calculated as an arch with three hinges, {:.0} m wide and {:.0} m high, one every {:.1} m, for snow on all of it, snow on half of it, wind, and wind with snow (dead 0.95, snow 0.8, wind 0.9 kN/m2, with 1.35 and 1.5 on them). \
         At the worst place it is pressed with {:.0} kN and bent with {:.0} kNm. That makes a truss {:.1} m deep with chords of {} ({:.0} percent used) and webs of {}, S355. \
         Each foot pushes outward with {:.0} kN, held by a tie of {:.0} mm2 of steel under the floor, and down with {:.0} kN. \
         Not calculated: the joints, buckling of the arch sideways as a whole, the dome ends as a shell (each rib is given the arch's size, though it carries less), the skin, heat, fire, and a storm on the open building site",
        2.0 * a, f, step, q[0], q[1], h.deep, h.chord.say(), h.used * 100.0, h.web.say(), q[3], tie * 1.0e6, q[4]);
    h
}

// ------------------------------------------------------------ the shell

struct Hall {
    h: Arch,
    /// Half the length of the straight part, and how many bays it has.
    l2: f64,
    bays: usize,
    /// The painted wall behind the lagoon.
    xb: f64,
    ribs: usize,
    ring: f64,
}

impl Hall {
    fn out(&self, x: f64, y: f64) -> f64 {
        let dx = max(abs(x) - self.l2, 0.0);
        root(dx * dx + y * y)
    }
    /// Metres inside the outer line of the hall.
    fn inside(&self, x: f64, y: f64) -> f64 {
        self.h.a - self.out(x, y)
    }
    fn roof(&self, x: f64, y: f64) -> f64 {
        self.h.high(self.out(x, y))
    }
    /// Every rib: where it stands, which way it runs out, and whether it is a
    /// whole arch.
    fn ribs(&self) -> Vec<(V2, V2, bool)> {
        let mut v = Vec::new();
        for i in 0..=self.bays {
            v.push((p2(-self.l2 + i as f64 * self.h.step, 0.0), p2(0.0, 1.0), true));
        }
        for e in [-1.0, 1.0] {
            for i in 1..self.ribs {
                let t = -PI / 2.0 + PI * i as f64 / self.ribs as f64;
                v.push((p2(e * self.l2, 0.0), p2(e * cos(t), sin(t)), false));
            }
        }
        v
    }
}

fn rib(m: &mut Model, h: &Arch, at: V2, dir: V2, t0: f64, t1: f64, paint: Mat) {
    let put = |p: V2, w: f64| p3(at.x + dir.x * p.x - dir.y * w, at.y + dir.y * p.x + dir.x * w, p.y);
    let mut long = 0.0;
    for i in 0..40 {
        long += dist2(h.at(lerp(t0, t1, i as f64 / 40.0)).0, h.at(lerp(t0, t1, (i as f64 + 1.0) / 40.0)).0);
    }
    let n = max(4.0, ceil(long / 3.0)) as usize;
    let w = 0.75;
    let r = h.chord.0 / 2.0;
    let rw = h.web.0 / 2.0;
    let node = |i: f64| {
        let (p, o) = h.at(lerp(t0, t1, i / n as f64));
        // At the feet the truss comes together on its hinge.
        let pinch = limit(min(p.y / 4.0, 1.0), 0.12, 1.0);
        let q = p2(p.x - o.x * h.deep * pinch, p.y - o.y * h.deep * pinch);
        (put(p, -w * pinch), put(p, w * pinch), put(q, 0.0))
    };
    m.el(Kind::Beam, "arch");
    for i in 0..n {
        let (a, b, c) = node(i as f64);
        let (d, e, f) = node(i as f64 + 1.0);
        m.limb(paint, a, d, r, r, 8);
        m.limb(paint, b, e, r, r, 8);
        m.limb(paint, c, f, r, r, 8);
        m.limb(paint, a, b, rw * 0.8, rw * 0.8, 5);
        if i % 2 == 0 {
            m.limb(paint, a, f, rw, rw, 5);
            m.limb(paint, b, f, rw, rw, 5);
        } else {
            m.limb(paint, c, d, rw, rw, 5);
            m.limb(paint, c, e, rw, rw, 5);
        }
    }
    m.close();
}

/// All of the steel, the skin, the low wall round the foot and its doors.
/// Gives the ways out.
fn shell(m: &mut Model, s: &Hall, floor: &dyn Fn(f64, f64) -> f64, free: &dyn Fn(V2) -> bool, rng: &mut Rng) -> Vec<(V2, V2, V2, f64)> {
    let h = &s.h;
    let paint = Mat::ShellWhite;
    let sill = 3.6;
    let t0 = h.turn(sill);
    let crown = {
        // Where the ribs of a dome end on their ring.
        let d = pow(s.ring / h.a, h.n / 2.0);
        PI / 2.0 - asin01(d)
    };
    for (at, dir, whole) in s.ribs() {
        rib(m, h, at, dir, 0.0, if whole { PI } else { crown }, paint);
        m.el(Kind::Footing, "arch foot");
        for e in if whole { vec![1.0, -1.0] } else { vec![1.0] } {
            let p = p2(at.x + dir.x * e * (h.a - 0.2), at.y + dir.y * e * (h.a - 0.2));
            let z = floor(p.x - dir.x * e * 1.5, p.y - dir.y * e * 1.5);
            let l = along(p2(p.x - dir.x * e * 1.3, p.y - dir.y * e * 1.3), p2(p.x + dir.x * e * 0.7, p.y + dir.y * e * 0.7));
            m.block(Mat::Concrete, &l, 0.0, l.l, -0.8, 0.8, z - 0.1, 0.35);
            let side = max(1.6, root(h.foot / 150.0));
            m.block(Mat::Concrete, &l, l.l / 2.0 - side / 2.0, l.l / 2.0 + side / 2.0, -side / 2.0, side / 2.0, -2.6, -1.7);
            m.block(Mat::Concrete, &l, 0.2, l.l - 0.2, -0.6, 0.6, -1.7, z - 0.1);
        }
    }
    // The ring at the top of each dome, with a window in it.
    for e in [-1.0, 1.0] {
        m.el(Kind::Beam, "crown ring");
        let (p, _) = h.at(crown);
        let n = 20;
        for i in 0..n {
            let a = |i: usize, r: f64, z: f64| {
                let t = -PI / 2.0 + PI * i as f64 / n as f64;
                p3(e * (s.l2 + r * cos(t)), r * sin(t), z)
            };
            m.limb(paint, a(i, p.x, p.y), a(i + 1, p.x, p.y), h.chord.0 / 2.0, h.chord.0 / 2.0, 8);
            m.limb(paint, a(i, p.x, p.y - h.deep), a(i + 1, p.x, p.y - h.deep), h.chord.0 / 2.0, h.chord.0 / 2.0, 8);
            m.tri(Mat::Glass, a(i, p.x, p.y + 0.2), a(i + 1, p.x, p.y + 0.2), p3(e * s.l2, 0.0, h.f + 0.2));
        }
    }
    // The skin. Between two arches it is a cushion that swells outward. The
    // crown is clear, so that the light falls on the water; which of the
    // sides is clear is this hall's own.
    let style = rng.below(6);
    // The ends are a sky of printed cushions: the colour changes with the
    // height, from the horizon to the crown. Some are left clear.
    let sky: [Mat; 4] = [
        [Mat::ShellWhite, Mat::Aqua, Mat::Aqua, Mat::Lagoon],
        [Mat::ShellWhite, Mat::ShellWhite, Mat::Aqua, Mat::Lagoon],
        [Mat::Glass, Mat::Glass, Mat::Glass, Mat::Glass],
        [Mat::Aqua, Mat::Aqua, Mat::Lagoon, Mat::SignBlue],
        [Mat::Glass, Mat::ShellWhite, Mat::Aqua, Mat::SignBlue],
    ][rng.below(5)];
    let hue = [Mat::Aqua, Mat::Lagoon, Mat::Citrus, Mat::Lime, Mat::Coral][rng.below(5)];
    let (ta, tb) = (rng.range(0.24, 0.31) * PI, rng.range(0.69, 0.76) * PI);
    let rows = 9;
    let cushion = |m: &mut Model, mat: Mat, put: &dyn Fn(f64, V2) -> V3, t0: f64, t1: f64| {
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..=rows {
            let t = lerp(t0, t1, i as f64 / rows as f64);
            let (p, o) = h.at(t);
            let mut row = Vec::new();
            for j in 0..=4 {
                let u = j as f64 / 4.0;
                let out = 0.22 + 0.55 * 4.0 * u * (1.0 - u) * limit((p.y - 3.0) / 4.0, 0.0, 1.0);
                row.push(put(u, p2(p.x + o.x * out, p.y + o.y * out)));
            }
            g.push(row);
        }
        m.grid(mat, &g, false, 1);
    };
    m.el(Kind::Roof, "skin");
    for i in 0..s.bays {
        let x0 = -s.l2 + i as f64 * h.step;
        let put = |u: f64, p: V2| p3(x0 + u * h.step, p.x, p.y);
        let sides = match style {
            0 => (Mat::Glass, Mat::ShellWhite),
            1 => if i % 2 == 0 { (Mat::Glass, Mat::Glass) } else { (Mat::ShellWhite, Mat::ShellWhite) },
            // One bay in three in a colour, in a wave along the hall, or
            // every bay clear.
            2 => (if i % 3 == 0 { hue } else { Mat::ShellWhite }, if i % 3 == 1 { hue } else { Mat::ShellWhite }),
            3 => (Mat::Glass, Mat::Glass),
            4 => if i % 2 == 0 { (hue, Mat::Glass) } else { (Mat::Glass, hue) },
            _ => (Mat::ShellWhite, Mat::ShellWhite),
        };
        cushion(m, sides.0, &put, t0, ta);
        cushion(m, Mat::Glass, &put, ta, tb);
        cushion(m, sides.1, &put, tb, PI - t0);
    }
    m.el(Kind::Roof, "dome");
    for e in [-1.0, 1.0] {
        for i in 0..s.ribs {
            let put = |u: f64, p: V2| {
                let t = -PI / 2.0 + PI * (i as f64 + u) / s.ribs as f64;
                p3(e * (s.l2 + p.x * cos(t)), p.x * sin(t), p.y)
            };
            for (k, mat) in sky.iter().enumerate() {
                let at = |k: usize| lerp(t0, crown, [0.0, 0.22, 0.45, 0.7, 1.0][k]);
                cushion(m, *mat, &put, at(k), at(k + 1));
            }
        }
    }
    // Purlins between the arches, sized for a strip of skin and snow.
    let gap = 4.5;
    let up = (1.35 * 0.35 + 1.5 * 0.8) * gap;
    let need = up * h.step * h.step / 8.0;
    let tube = *TUBES.iter().find(|c| need <= c.area() * c.gyration() * c.gyration() / (c.0 / 2.0) * FY
        && 5.0 * up / 1.45 * pow(h.step, 4.0) / (384.0 * E * c.area() * c.gyration() * c.gyration()) < h.step / 200.0).unwrap_or(&TUBES[8]);
    m.fact("Purlins", format!("Calculated: tubes of {} every {:.1} m along the roof, {:.0} kNm in each, sag under span/200", tube.say(), gap, need));
    let mut long = 0.0;
    for i in 0..60 {
        long += dist2(h.at(PI * i as f64 / 60.0).0, h.at(PI * (i as f64 + 1.0) / 60.0).0);
    }
    let k = (long / gap / 2.0).floor() as usize * 2;
    m.el(Kind::Beam, "purlin");
    for j in 1..k {
        let t = lerp(t0, PI - t0, j as f64 / k as f64);
        let (p, _) = h.at(t);
        for i in 0..s.bays {
            let x0 = -s.l2 + i as f64 * h.step;
            m.limb(paint, p3(x0, p.x, p.y), p3(x0 + h.step, p.x, p.y), tube.0 / 2.0, tube.0 / 2.0, 6);
            // Crossed rods in the bays next to the ends, all the way over.
            if (i == 0 || i == s.bays - 1) && j + 1 < k {
                let (q, _) = h.at(lerp(t0, PI - t0, (j as f64 + 1.0) / k as f64));
                m.limb(paint, p3(x0, p.x, p.y), p3(x0 + h.step, q.x, q.y), 0.025, 0.025, 4);
                m.limb(paint, p3(x0 + h.step, p.x, p.y), p3(x0, q.x, q.y), 0.025, 0.025, 4);
            }
        }
        if t < crown {
            for e in [-1.0, 1.0] {
                for i in 0..s.ribs {
                    let a = |i: usize| {
                        let t = -PI / 2.0 + PI * i as f64 / s.ribs as f64;
                        p3(e * (s.l2 + p.x * cos(t)), p.x * sin(t), p.y)
                    };
                    m.limb(paint, a(i), a(i + 1), tube.0 / 2.0, tube.0 / 2.0, 6);
                }
            }
        }
    }
    // The low wall between the feet: glass on a plinth, a door in every
    // second one where the deck is level with the ground.
    let mut outs = Vec::new();
    let r = h.a + 0.12;
    let mut line: Vec<(V2, V2)> = Vec::new();
    for i in 0..s.bays {
        let x0 = -s.l2 + i as f64 * h.step;
        line.push((p2(x0 + h.step, r), p2(x0, r)));
    }
    for e in [-1.0, 1.0] {
        for i in 0..s.ribs {
            let a = |i: usize| {
                let t = -PI / 2.0 + PI * i as f64 / s.ribs as f64;
                p2(e * (s.l2 + r * cos(t)), r * sin(t))
            };
            line.push(if e > 0.0 { (a(i), a(i + 1)) } else { (a(i + 1), a(i)) });
        }
    }
    let mut since = 1;
    for (a, b) in line {
        let mid = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let l = dist2(a, b);
        let n = max(2.0, (l / 2.6 + 0.5).floor()) as usize * 2;
        let w = l / n as f64;
        let low = floor(mid.x * 0.97, mid.y * 0.95) < -0.01 || mid.x > s.xb - 4.0;
        since += 1;
        let door = !low && since >= 2 && free(p2(mid.x * 0.98, mid.y * 0.98));
        let u = ((n / 2) as f64 + if (n / 2) % 2 == 0 { 1.0 } else { 0.0 }) * w;
        if door {
            since = 0;
            harbour::curtain(m, a, b, 0.45, &|_| sill + 0.05, n, &[(u, 2.0 * w)]);
            harbour::way_out(m, a, b, u, 2.0 * w);
            let g = along(a, b);
            m.line(2, g.flat(u - w, 0.0), g.flat(u + w, 0.0), 0.2);
            let k = max(dist2(mid, p2(limit(mid.x, -s.l2, s.l2), 0.0)), 1e-6);
            let dir = p2((mid.x - limit(mid.x, -s.l2, s.l2)) / k, mid.y / k);
            outs.push((g.flat(u, 0.0), dir, mid, 2.0 * w));
        } else {
            harbour::curtain(m, a, b, 0.45, &|_| sill + 0.05, n, &[]);
        }
        m.el(Kind::Beam, "eave beam");
        m.bar(paint, p3(a.x, a.y, sill), p3(b.x, b.y, sill), 0.35, 0.25);
    }
    m.close();
    outs
}

// ------------------------------------------------------------ the floor

/// One point of the floor: x, y and how far it is inside each thing.
pub type Spot = [f64; 10];
pub const LAGOON: usize = 2;
pub const GARDEN: usize = 3;
pub const PATH: usize = 4;
pub const RIVER: usize = 5;
pub const PLAY: usize = 6;
pub const LAND: usize = 7;
pub const ROOM: usize = 8;
pub const WAVE: usize = 9;

fn cut(ring: &Vec<Spot>, k: usize, at: f64, more: bool) -> Vec<Spot> {
    let mut out: Vec<Spot> = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (va, vb) = if more { (a[k] - at, b[k] - at) } else { (at - a[k], at - b[k]) };
        if va >= 0.0 {
            out.push(a);
        }
        if (va >= 0.0) != (vb >= 0.0) {
            let t = va / (va - vb);
            let mut c = a;
            for j in 0..c.len() {
                c[j] = lerp(a[j], b[j], t);
            }
            out.push(c);
        }
    }
    out
}

pub struct Floor {
    pub net: Vec<Vec<Spot>>,
}

impl Floor {
    fn each(&self, f: &mut dyn FnMut(Vec<Spot>)) {
        for j in 0..self.net.len() - 1 {
            for i in 0..self.net[0].len() - 1 {
                let q = [self.net[j][i], self.net[j][i + 1], self.net[j + 1][i + 1], self.net[j + 1][i]];
                f(vec![q[0], q[1], q[2]]);
                f(vec![q[0], q[2], q[3]]);
            }
        }
    }
    /// Lays what lies between all the limits, at the height that is asked.
    pub fn lay(&self, m: &mut Model, kind: Kind, name: &str, mat: Mat, keep: &[(usize, f64, bool)], z: &dyn Fn(&Spot) -> f64, smooth: bool) {
        m.el(kind, name);
        self.each(&mut |t| {
            for (k, at, more) in keep {
                if t.iter().all(|p| if *more { p[*k] < *at } else { p[*k] > *at }) {
                    return;
                }
            }
            let mut ring = t;
            for (k, at, more) in keep {
                ring = cut(&ring, *k, *at, *more);
                if ring.len() < 3 {
                    return;
                }
            }
            let p: Vec<V3> = ring.iter().map(|p| p3(p[0], p[1], z(p))).collect();
            let up = p3(0.0, 0.0, 1.0);
            for k in 2..p.len() {
                if smooth {
                    m.tri_n(mat, p[0], p[k - 1], p[k], up, up, up);
                } else {
                    m.tri(mat, p[0], p[k - 1], p[k]);
                }
            }
        });
    }
    /// An upright face along the line where one of the numbers is `at`.
    pub fn face(&self, m: &mut Model, kind: Kind, name: &str, mat: Mat, k: usize, at: f64, keep: &[(usize, f64, bool)], z0: f64, z1: f64) {
        m.el(kind, name);
        self.each(&mut |t| {
            let mut ring = t;
            for (k, at, more) in keep {
                ring = cut(&ring, *k, *at, *more);
                if ring.len() < 3 {
                    return;
                }
            }
            let mut hit: Vec<V2> = Vec::new();
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if (a[k] >= at) != (b[k] >= at) {
                    let t = (at - a[k]) / (b[k] - a[k]);
                    hit.push(p2(lerp(a[0], b[0], t), lerp(a[1], b[1], t)));
                }
            }
            if hit.len() == 2 {
                m.quad(mat, p3(hit[0].x, hit[0].y, z0), p3(hit[1].x, hit[1].y, z0), p3(hit[1].x, hit[1].y, z1), p3(hit[0].x, hit[0].y, z1));
            }
        });
    }
}

/// A painted range of hills along the wall, lit on one side of each top.
fn hills(m: &mut Model, x: f64, wy: f64, z0: f64, high: f64, mat: Mat, cap: Option<Mat>, rng: &mut Rng) {
    let seed = rng.next() % 9000;
    let wild = rng.range(0.10, 0.2);
    let top = |y: f64| z0 + high * (0.25 + 0.75 * noise(y * wild, 3.0, seed)) * (0.75 + 0.25 * noise(y * wild * 5.0, 9.0, seed));
    let n = ceil(2.0 * wy / 0.8) as usize;
    for i in 0..n {
        let (y0, y1) = (lerp(-wy, wy, i as f64 / n as f64), lerp(-wy, wy, (i as f64 + 1.0) / n as f64));
        m.quad(mat, p3(x, y1, z0), p3(x, y0, z0), p3(x, y0, top(y0)), p3(x, y1, top(y1)));
        if let Some(c) = cap {
            let line = |y: f64| z0 + high * (0.62 + 0.08 * noise(y * 1.7, 5.0, seed));
            if top(y0) > line(y0) && top(y1) > line(y1) {
                m.quad(c, p3(x - 0.004, y1, line(y1)), p3(x - 0.004, y0, line(y0)), p3(x - 0.004, y0, top(y0)), p3(x - 0.004, y1, top(y1)));
            }
        }
    }
}

/// A painted cloud: a heap of round puffs on the wall.
fn cloud(m: &mut Model, x: f64, y: f64, z: f64, size: f64, top: f64, rng: &mut Rng) {
    for i in 0..7 {
        let u = (i as f64 - 3.0) / 3.0;
        let r = size * (0.42 - 0.2 * u * u) * rng.range(0.8, 1.2);
        let (cy, cz) = (y + u * size * 1.1, z + r * 0.35);
        let xx = x - 0.004 * (i as f64 + 1.0);
        for k in 0..18 {
            let a = |k: usize| k as f64 / 18.0 * TAU;
            let p = |t: f64| p3(xx, cy + r * cos(t), limit(cz + r * sin(t), z - size * 0.12, top));
            m.tri(Mat::Whitewash, p3(xx, cy, cz), p(a(k)), p(a(k + 1)));
        }
    }
}

// --------------------------------------------------------- the whole place

pub fn build(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    whole(m, size, false, rng)
}

/// The same park under the open sky: a fence with gates where the hall has
/// its walls, lamps on masts, and nothing that needs a roof.
pub fn garden(m: &mut Model, size: f64, rng: &mut Rng) -> f64 {
    whole(m, size, true, rng)
}

/// A water hall that a book of rules asks for, or a merge of several. The
/// book that leads decides how wide it is and which building carries it: a
/// narrow one is a glass hall by a harbour, a wide one stands on arches.
pub fn from_book(m: &mut Model, text: &str, rng: &mut Rng) -> f64 {
    let book = crate::canon::merge(if text.trim().is_empty() { "lagoon" } else { text }, crate::parkbook::BOOKS, rng);
    let span = book.v(crate::canon::SPAN);
    if span < 60.0 {
        harbour::build(m, limit(span / 40.0, 0.6, 1.4), rng)
    } else {
        whole(m, limit(span / 160.0, 0.8, 1.3), false, rng)
    }
}

/// The fence of an open park. It keeps children out when nobody watches the
/// water, so its bars stand less than ten centimetres apart and it is too
/// high to climb. The gates are the ways out.
fn fence(m: &mut Model, s: &Hall, floor: &dyn Fn(f64, f64) -> f64, free: &dyn Fn(V2) -> bool, wide: f64) -> Vec<(V2, V2, V2, f64)> {
    let h = &s.h;
    let r = h.a + 0.12;
    let mut line: Vec<(V2, V2)> = Vec::new();
    for i in 0..s.bays {
        let x0 = -s.l2 + i as f64 * h.step;
        line.push((p2(x0 + h.step, r), p2(x0, r)));
    }
    for e in [-1.0, 1.0] {
        for i in 0..s.ribs {
            let a = |i: usize| {
                let t = -PI / 2.0 + PI * i as f64 / s.ribs as f64;
                p2(e * (s.l2 + r * cos(t)), r * sin(t))
            };
            line.push(if e > 0.0 { (a(i), a(i + 1)) } else { (a(i + 1), a(i)) });
        }
        // Beside the rooms at the front.
        let (p, q) = (p2(e * wide / 2.0, -r), p2(e * s.l2, -r));
        if dist2(p, q) > 1.0 {
            // In lengths of one bay, so that gates can open along it.
            let n = max(1.0, (dist2(p, q) / h.step).ceil()) as usize;
            let (p, q) = if e > 0.0 { (p, q) } else { (q, p) };
            for i in 0..n {
                let at = |i: usize| p2(lerp(p.x, q.x, i as f64 / n as f64), -r);
                line.push((at(i), at(i + 1)));
            }
        }
    }
    let high = 2.4;
    let mut outs = Vec::new();
    let mut since = 1;
    for (a, b) in line.iter() {
        let (a, b) = (*a, *b);
        let mid = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let g = along(a, b);
        let low = floor(mid.x * 0.97, mid.y * 0.95) < -0.01 || mid.x > s.xb - 4.0;
        since += 1;
        let (u, w) = (g.l / 2.0, 2.4);
        let gate = !low && since >= 2 && free(p2(mid.x * 0.98, mid.y * 0.98)) && g.l > 5.0;
        if gate {
            since = 0;
            harbour::way_out(m, a, b, u, w);
            m.line(2, g.flat(u - w / 2.0, 0.0), g.flat(u + w / 2.0, 0.0), 0.2);
            let k = max(dist2(mid, p2(limit(mid.x, -s.l2, s.l2), 0.0)), 1e-6);
            let dir = p2((mid.x - limit(mid.x, -s.l2, s.l2)) / k, mid.y / k);
            outs.push((g.flat(u, 0.0), dir, mid, w));
        }
        m.line(1, a, b, 0.1);
        m.el(Kind::Railing, "fence");
        let spans = if gate { vec![(0.0, u - w / 2.0 - 0.05), (u + w / 2.0 + 0.05, g.l)] } else { vec![(0.0, g.l)] };
        for (p, q) in spans {
            let n = max(1.0, ((q - p) / 2.5 + 0.5).floor()) as usize;
            for k in 0..=n {
                let x = lerp(p, q, k as f64 / n as f64);
                m.block(Mat::DarkMetal, &g, x - 0.04, x + 0.04, -0.04, 0.04, -0.6, high + 0.05);
            }
            for z in [0.08, high - 0.12] {
                m.block(Mat::DarkMetal, &g, p, q, -0.02, 0.02, z, z + 0.04);
            }
            let bars = max(2.0, ((q - p) / 0.115).floor()) as usize;
            for k in 0..bars {
                let x = lerp(p, q, (k as f64 + 0.5) / bars as f64);
                let (c, e) = (g.flat(x, 0.0), 0.009);
                m.limb(Mat::DarkMetal, p3(c.x, c.y, 0.08), p3(c.x, c.y, high), e, e, 3);
            }
        }
    }
    m.close();
    outs
}

/// One room for the park that `aqua` makes: a hall of steel arches, or a field
/// inside a fence. All that is in it comes from the same rules as the halls of
/// a building without an outside; only what stands round it is made here.
fn whole(m: &mut Model, size: f64, outdoors: bool, rng: &mut Rng) -> f64 {
    let step = rng.range(10.0, 12.0);
    let a = rng.range(60.0, 74.0) * root(size);
    // Nobody may be further than 76.2 m from a door, and the doors are in the
    // outer wall. So a great hall grows longer and not wider than this.
    let whole = a;
    let a = min(a, 82.0);
    let f = a * rng.range(0.74, 0.86);
    let h = arch(a, f, rng.range(2.1, 2.7), step);
    let bays = (rng.range(12.0, 15.0) * size * whole / a + 0.5).floor() as usize;
    let l2 = bays as f64 * step / 2.0;
    let ribs = (PI * a / step + 0.5).floor() as usize;
    let s = Hall { l2, bays, xb: l2 + a * rng.range(0.46, 0.58), ribs, ring: a * 0.11, h };
    let mut lk = slides::look(rng);
    // Galvanised, or painted in one light colour, as the trade delivers them.
    lk.frame = [Mat::Titanium, Mat::ShellWhite, Mat::Aqua, Mat::Titanium, Mat::Lime][rng.below(5)];
    lk.deck = [Mat::Limestone, Mat::ClayTile, Mat::FloorStone, Mat::Paving][rng.below(4)];
    m.storeys.clear();
    m.storeys.push(Storey { level: 0.0, height: f });
    m.occ = Occ::Assembly;
    m.open_air = outdoors;
    m.storey = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
    m.leaves = 0;

    let strong = [Mat::Coral, Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Violet, Mat::Lagoon, Mat::RedPaint];
    let turn = rng.below(7);
    let fg = rng.range(0.0, TAU);

    // ---- the building ----------------------------------------------------
    let flat = |_: f64, _: f64| 0.0;
    let any = |_: V2| true;
    let outs = if outdoors { fence(m, &s, &flat, &any, min(2.0 * l2 - 1.0, 74.0)) } else { shell(m, &s, &flat, &any, rng) };
    // The painted sky behind the lagoon, on a wall with piers behind it.
    let wy = root(max(pow(a * 0.93, 2.0) - pow(s.xb - l2, 2.0), 1.0));
    let wall_h = min(s.h.high(root(pow(s.xb - l2, 2.0) + wy * wy)) - 1.0, rng.range(9.0, 11.0));
    let wall_h = max(wall_h, 7.0);
    m.el(Kind::Wall, "painted sky");
    let tones = [(0.0, 0.34, Mat::Aqua), (0.34, 0.7, Mat::Lagoon), (0.7, 1.0, Mat::SignBlue)];
    for (u, v, mat) in tones {
        m.cube(mat, s.xb, -wy, if u == 0.0 { -2.2 } else { u * wall_h }, s.xb + 0.3, wy, v * wall_h);
    }
    m.cube(Mat::ShellWhite, s.xb - 0.1, -wy, wall_h, s.xb + 0.4, wy, wall_h + 0.25);
    m.el(Kind::Ornament, "painted cloud");
    let mut y = -wy + 5.0;
    while y < wy - 5.0 {
        let size = rng.range(2.6, 5.2);
        let z = rng.range(wall_h * 0.3, wall_h * 0.72);
        if y + size * 1.5 < wy && y - size * 1.5 > -wy {
            cloud(m, s.xb - 0.01, y, z, size, wall_h - 0.1, rng);
        }
        y += rng.range(7.0, 12.0);
    }
    // Far hills, near hills and an island coast, one before the other.
    let sea = wall_h * rng.range(0.24, 0.34);
    match rng.below(3) {
        0 => {
            hills(m, s.xb - 0.05, wy, sea, wall_h * 0.42, Mat::Titanium, Some(Mat::Whitewash), rng);
            hills(m, s.xb - 0.07, wy, sea, wall_h * 0.22, Mat::Moss, None, rng);
        }
        1 => {
            hills(m, s.xb - 0.05, wy, sea, wall_h * 0.30, Mat::Violet, None, rng);
            hills(m, s.xb - 0.07, wy, sea, wall_h * 0.18, Mat::Leaf, None, rng);
        }
        _ => {
            hills(m, s.xb - 0.05, wy, sea, wall_h * 0.26, Mat::Leaf, None, rng);
            hills(m, s.xb - 0.07, wy, sea, wall_h * 0.07, Mat::Sand, None, rng);
        }
    }
    m.el(Kind::Column, "pier");
    let n = (wy * 2.0 / 5.0).floor() as usize;
    for i in 0..=n {
        let y = lerp(-wy + 0.3, wy - 0.3, i as f64 / n as f64);
        m.cube(Mat::Concrete, s.xb + 0.3, y - 0.25, -1.2, s.xb + 1.3, y + 0.25, wall_h - 0.5);
        m.cube(Mat::Concrete, s.xb - 0.2, y - 0.9, -1.9, s.xb + 2.2, y + 0.9, -1.2);
    }
    m.el(Kind::Slab, "floor behind the sky");
    m.cube(Mat::Concrete, s.xb + 0.3, -wy, -0.2, l2 + a * 0.96, wy, 0.0);


    // The rooms at the front, on the side of the street. They are measured for
    // a hall a third of which is water.
    let xb = s.xb;
    let inside = |p: V2| min(s.inside(p.x, p.y) - 0.5, xb - 0.4 - p.x);
    let b = [-l2 - a, -a, xb, a];
    let mut ground: [f64; 2] = [0.0; 2];
    let mut y = b[1];
    while y < b[3] {
        let mut x = b[0];
        while x < b[2] {
            if inside(p2(x, y)) > 0.0 {
                ground[0] += 1.0;
            }
            x += 1.0;
        }
        y += 1.0;
    }
    ground[1] = ground[0] / 3.0;
    let people = ((ground[0] - ground[1]) / 7.0 + ground[1] / 4.0).floor();
    let band = 7.2 + max(people * 0.0066, 2.8) + 9.6;
    let wide = min(2.0 * l2 - 1.0, 74.0);
    let feet: Vec<f64> = (0..=bays).map(|i| -l2 + i as f64 * step).collect();
    let front = slides::front_of_house(m, -wide / 2.0, -a - 0.35 - band, wide, band, people as usize, &feet, &lk, rng);
    m.fact("Rooms", front);
    m.el(Kind::Roof, "roof of the rooms");
    m.cube(Mat::Felt, -wide / 2.0 - 0.3, -a - 0.65 - band, 3.42, wide / 2.0 + 0.3, -a - 0.2, 3.7);
    // The wall between the rooms and the ends of the straight part.
    for e in [-1.0, 1.0] {
        let (p, q) = (p2(e * wide / 2.0, -a - 0.12), p2(e * l2, -a - 0.12));
        if !outdoors && dist2(p, q) > 1.0 {
            let n = max(1.0, (dist2(p, q) / 1.3).floor()) as usize;
            if e > 0.0 {
                harbour::curtain(m, p, q, 0.45, &|_| 3.65, n, &[]);
            } else {
                harbour::curtain(m, q, p, 0.45, &|_| 3.65, n, &[]);
            }
        }
    }
    // The hall is one air, but its ends are round and a room is recorded as a
    // box. So each end is written down as a row of boxes that step in with the
    // curve and stand open to one another, with a step wherever a door is.
    let tall = min(s.h.high(a * 0.8), 20.0);
    let load = ground[0] / max(people, 1.0);
    let id = m.space(if outdoors { "water park" } else { "water hall" }, -l2, -a + 0.2, l2, a - 0.2, tall, load, !outdoors);
    m.spaces[id].exit = true;
    m.spaces[id].glazing = ground[0] * 0.4;
    // The room each way out opens from, found as the boxes are made.
    let mut of: Vec<usize> = vec![id; outs.len()];
    for (side, name) in [(-1.0, "slide end"), (1.0, "lagoon end")] {
        let end = if side > 0.0 { min(s.xb - 0.5 - l2, a - 0.3) } else { a - 0.3 };
        let mut cuts: Vec<f64> = Vec::new();
        for (p, _, _, _) in outs.iter() {
            let d = p.x * side - l2;
            if d > 0.5 {
                cuts.push(min(d, end));
            }
        }
        for q in 1..=6 {
            let d = end * q as f64 / 6.0;
            if q == 6 || cuts.iter().all(|c| abs(*c - d) > 2.5) {
                cuts.push(d);
            }
        }
        cuts.sort_by(|p, q| p.partial_cmp(q).unwrap());
        cuts.dedup_by(|p, q| abs(*p - *q) < 0.05);
        let (mut was, mut back) = (0.0, id);
        for d in cuts.iter() {
            let half = root(max(a * a - d * d, 1.0)) - 0.2;
            let (x0, x1) = (side * (l2 + was), side * (l2 + d));
            let n = m.space(name, min(x0, x1), -half, max(x0, x1), half, tall, load, !outdoors);
            m.spaces[n].exit = true;
            m.spaces[n].glazing = ground[0] * 0.03;
            // The line is open from end to end, so one crosses it wherever the
            // way is shortest: in the middle or out by either side.
            for y in [0.0, -2.0 / 3.0, 2.0 / 3.0] {
                m.link(back, n, x0, y * half, half * 2.0 / 3.0);
            }
            // Nothing is built here, so the line has no thickness.
            for y in [-1.0, -1.0 / 3.0, 1.0 / 3.0] {
                m.line(4, p2(x0, y * half), p2(x0, (y + 2.0 / 3.0) * half), 0.0);
            }
            for (k, (p, _, _, _)) in outs.iter().enumerate() {
                let o = p.x * side - l2;
                if o > 0.5 && min(o, end) > was + 0.01 && min(o, end) <= d + 0.06 {
                    of[k] = n;
                }
            }
            was = *d;
            back = n;
        }
    }
    for (k, (p, dir, _, w)) in outs.iter().enumerate() {
        m.link(of[k], OUTSIDE, p.x, p.y, *w);
        m.spot("way out", *p, *dir);
    }

    // ---- the ground outside ------------------------------------------------
    m.el(Kind::Terrain, "ground");
    let rim = |t: f64, r: f64| {
        // Round the outline: straight sides and round ends.
        let (c, q) = (cos(t), sin(t));
        let mut lo = 0.0;
        let mut hi = l2 + r + 1.0;
        for _ in 0..24 {
            let k = (lo + hi) / 2.0;
            if s.out(c * k, q * k) < r { lo = k } else { hi = k }
        }
        p2(c * lo, q * lo)
    };
    let nn = 96;
    let out_r = max(146.0, l2 + a + 12.0);
    for i in 0..nn {
        let (t0, t1) = (i as f64 / nn as f64 * TAU, (i as f64 + 1.0) / nn as f64 * TAU);
        let mut last = (rim(t0, a + 0.1), rim(t1, a + 0.1));
        for (r, mat) in [(a + 4.0, Mat::Paving), (0.0, Mat::Grass)] {
            let next = if r > 0.0 { (rim(t0, r), rim(t1, r)) } else { (p2(out_r * cos(t0), out_r * sin(t0)), p2(out_r * cos(t1), out_r * sin(t1))) };
            m.quad(mat, p3(last.0.x, last.0.y, -0.05), p3(next.0.x, next.0.y, -0.05), p3(next.1.x, next.1.y, -0.05), p3(last.1.x, last.1.y, -0.05));
            last = next;
        }
    }


    // ---- the park in it ----------------------------------------------------
    // Every door of the hall, to the street and to the changing rooms, keeps
    // the floor before it free.
    let mut ways: Vec<V2> = outs.iter().map(|o| o.0).collect();
    let mut gates: Vec<(V2, V2)> = outs.iter().map(|o| (o.0, p2(-o.1.x, -o.1.y))).collect();
    for d in m.doors.iter().filter(|d| d.at.y > -a - 1.5 && abs(d.at.x) < wide / 2.0) {
        ways.push(d.at);
        gates.push((p2(d.at.x, -a), p2(0.0, 1.0)));
    }
    let rim_at = |rng: &mut Rng| {
        // A point on the outline of the floor, and the way out of it there.
        let t = rng.range(0.0, TAU);
        let q = rim(t, a - 0.5);
        if q.x > xb - 1.0 {
            return None;
        }
        let c = p2(limit(q.x, -l2, l2), 0.0);
        let k = max(dist2(q, c), 1e-6);
        Some((q, p2((q.x - c.x) / k, (q.y - c.y) / k)))
    };
    let made = {
        let site = crate::aqua::Site {
            inside: &inside, top: &|p| if outdoors { f + 1.0 } else { s.roof(p.x, p.y) - s.h.deep - 0.8 }, b, h: f, deep: a - 0.5, gates,
            ring: 0.0, galleries: Vec::new(), rim: &rim_at, around: &|k| crate::within::rings(b, &|p| inside(p) - k), taken: Vec::new(),
        };
        // There are no galleries to start from, so there are towers.
        let free = -1.0;
        let wish = crate::aqua::Wish {
            slides: free, towers: limit(3.0 + 2.0 * size + rng.below(3) as f64, 3.0, 9.0).floor(), lagoons: free, gardens: free, plays: free, rides: free, rails: free, walks: free, decks: free, hill: free, thick: free,
        };
        crate::aqua::fill(&site, &wish, rng)
    };
    m.close();
    crate::aqua::set_down(m, &made, p3(0.0, 0.0, 0.0), 1.0, 0.0);
    for q in made.checks.iter() {
        m.check(q.0, q.1, q.2, q.3);
    }
    ground[1] = made.water;

    // ---- the land round it -------------------------------------------------
    if outdoors {
        // Land all round: low wooded hills, so that the park lies in a valley
        // and not on an endless lawn.
        m.el(Kind::Terrain, "hills around the park");
        let seed = rng.next();
        let steps = 14;
        let land = |x: f64, y: f64| {
            let u = root(max(len(p3(x, y, 0.0)) - out_r - 12.0, 0.0) / 900.0);
            let lift = smooth(limit(u * 1.6, 0.0, 1.0));
            lift * (22.0 + 60.0 * noise(x * 0.004, y * 0.004, seed) + 10.0 * noise(x * 0.015, y * 0.015, seed)) - 0.3
        };
        for ring in 0..steps {
            let high = |k: usize, t: f64| {
                let u = k as f64 / steps as f64;
                let d = out_r + 900.0 * u * u + if k == 0 { 0.0 } else { 12.0 };
                let (x, y) = (cos(t) * d, sin(t) * d);
                p3(x, y, land(x, y))
            };
            for i in 0..96 {
                let (t0, t1) = (i as f64 / 96.0 * TAU, (i as f64 + 1.0) / 96.0 * TAU);
                m.quad(Mat::Grass, high(ring, t0), high(ring + 1, t0), high(ring + 1, t1), high(ring, t1));
            }
        }
        // Woods on them, in stands with clearings between.
        m.el(Kind::Ornament, "woods on the hills");
        for _ in 0..5200 {
            let d = out_r + 26.0 + 760.0 * rng.unit() * root(rng.unit());
            let t = rng.range(0.0, TAU);
            let (x, y) = (cos(t) * d, sin(t) * d);
            if noise(x * 0.012 + 40.0, y * 0.012, seed) < 0.44 {
                continue;
            }
            let (z, high, wide) = (land(x, y), rng.range(8.0, 17.0), rng.range(2.6, 4.6));
            let mat = [Mat::Leaf, Mat::Leaf, Mat::Moss][rng.below(3)];
            // A crown of two tiers for a fir, a round one for a broad tree.
            let line = if rng.chance(0.55) {
                vec![(wide, z + high * 0.12), (wide * 0.45, z + high * 0.52), (wide * 0.66, z + high * 0.50), (0.0, z + high)]
            } else {
                vec![(wide * 0.5, z + high * 0.16), (wide * 1.15, z + high * 0.42), (wide * 0.85, z + high * 0.68), (0.0, z + high * 0.82)]
            };
            m.lathe(mat, x, y, &line, 6, 0.0, TAU, 1);
        }
        m.close();
    }
    // The way in: a roof like a wave on six posts, over the street doors.
    m.el(Kind::Roof, "wave roof over the entrance");
    let ey = -a - 0.65 - band;
    for (dz, mat) in [(0.0, strong[(turn + 5) % 7]), (0.22, Mat::ShellWhite)] {
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..=40 {
            let x = lerp(-17.0, 17.0, i as f64 / 40.0);
            let z = 4.6 + 0.75 * sin(x * 0.42 + fg) + 0.03 * abs(x) + dz;
            g.push(vec![p3(x, ey + 0.6, z), p3(x, ey - 4.0, z + 0.25), p3(x, ey - 8.0, z + 0.9)]);
        }
        m.grid(mat, &g, false, 1);
    }
    m.el(Kind::Column, "entrance post");
    for x in [-15.0, -10.0, -5.6, 5.6, 10.0, 15.0] {
        let z = 4.6 + 0.75 * sin(x * 0.42 + fg) + 0.03 * abs(x);
        m.limb(Mat::ShellWhite, p3(x, ey - 5.4, 0.0), p3(x - 0.5, ey - 6.2, z + 0.4), 0.12, 0.10, 10);
        m.limb(Mat::ShellWhite, p3(x, ey - 5.4, 0.0), p3(x + 0.5, ey - 4.2, z + 0.2), 0.12, 0.10, 10);
    }
    m.el(Kind::Road, "forecourt");
    m.cube(Mat::Paving, -wide / 2.0, ey - 16.0, -0.2, wide / 2.0, ey, 0.0);
    for i in 0..10 {
        let x = lerp(-wide / 2.0 + 3.0, wide / 2.0 - 3.0, i as f64 / 9.0);
        if abs(x) > 6.0 {
            slides::oasis(m, p2(x, ey - 12.5), 1.8, 0.0, rng.range(4.0, 6.5), rng);
        }
    }

    // Lamps under every arch.
    m.el(Kind::Ornament, "lamp");
    if outdoors {
        // Four lamps on every mast, just inside the fence, and a row of
        // trees outside it that keeps the wind and the street away.
        for i in 0..=bays {
            for y in [a - 0.9, -a + 0.9] {
                let x = -l2 + i as f64 * step;
                if i % 2 == 1 || x > s.xb - 2.0 || ways.iter().any(|o| dist2(*o, p2(x, y)) < 3.5) || (y < 0.0 && abs(x) < wide / 2.0 + 1.0) {
                    continue;
                }
                m.el(Kind::Column, "lamp mast");
                m.limb(Mat::Titanium, p3(x, y, -0.4), p3(x, y, 14.0), 0.13, 0.07, 10);
                m.el(Kind::Ornament, "lamp");
                m.cube(Mat::DarkMetal, x - 1.1, y - 0.06, 13.9, x + 1.1, y + 0.06, 14.05);
                for k in 0..4 {
                    let u = x - 0.9 + k as f64 * 0.6;
                    m.cube(Mat::DarkMetal, u - 0.2, y - 0.14, 14.05, u + 0.2, y + 0.14, 14.4);
                    m.cube(Mat::Lamp, u - 0.17, y - 0.12, 14.0, u + 0.17, y + 0.12, 14.05);
                }
            }
        }
        let mut beds: Vec<V2> = Vec::new();
        for i in 0..110 {
            let t = (i as f64 + rng.range(-0.3, 0.3)) / 110.0 * TAU;
            let q = rim(t, a + rng.range(6.5, 11.0));
            if q.y > -a * 0.9 && q.x < s.xb + 1.0 && outs.iter().all(|o| dist2(o.0, q) > 7.5) && beds.iter().all(|o| dist2(*o, q) > 5.0) {
                beds.push(q);
                slides::oasis(m, q, rng.range(1.4, 2.2), -0.05, rng.range(5.0, 9.5), rng);
            }
        }
    }
    for i in 0..if outdoors { 0 } else { bays + 1 } {
        for k in 1..8 {
            let t = PI * (0.18 + 0.64 * k as f64 / 8.0);
            let (p, o) = s.h.at(t);
            let (y, z) = (p.x - o.x * (s.h.deep + 0.6), p.y - o.y * (s.h.deep + 0.6));
            let x = -l2 + i as f64 * step;
            m.drum(Mat::DarkMetal, x, y, 0.28, z - 0.1, z + 0.35, 8);
            m.drum(Mat::Lamp, x, y, 0.24, z - 0.16, z - 0.1, 8);
        }
    }

    // ---- the numbers ------------------------------------------------------
    if !outdoors {
        m.check("struct.roof", s.h.used, 1.0, true);
    }
    m.check("slide.built", made.slides as f64, 6.0, false);
    if outdoors {
        m.fact("Park", format!("{:.0} m long and {:.0} m wide under the open sky; {:.0} m2 of ground, {:.0} m2 of it water; room for {:.0} people",
            2.0 * (l2 + a), 2.0 * a, ground[0], ground[1], people));
    } else {
        m.fact("Hall", format!("{:.0} m long, {:.0} m wide and {:.0} m high under {} arches and {} ribs; {:.0} m2 of floor, {:.0} m2 of it water; room for {:.0} people",
            2.0 * (l2 + a), 2.0 * a, f, bays + 1, 2 * (ribs - 1), ground[0], ground[1], people));
        m.fact("Frame", s.h.sums.clone());
    }
    m.fact("Slides", format!("{} slides of {} kinds from {} towers, {:.0} m of slide in all, the longest {:.0} m, from up to {:.0} m; {} of them end in another", made.slides, made.kinds, made.towers, made.metres, made.long, made.high, made.joined));
    m.fact("In the park", made.said.clone());
    m.fact("Park search", made.search.clone());
    m.fact("Things", format!("{} things of {} sorts", made.things, made.sorts));
    m.fact("Daylight", "1".to_string());

    // ---- where to look from ------------------------------------------------
    let mut left = vec![("by the water", "Beach"), ("from the highest tower", "Slide deck"), ("from the floor", "Shore"), ("from a raised path", "Side")];
    for (name, at, to) in made.eyes.iter() {
        let head = angle(to.y - at.y, to.x - at.x) * 180.0 / PI - 90.0;
        let say = format!("{:.2} {:.2} {:.2} {:.1}", at.x, at.y, at.z, head);
        if *name == "from the highest tower" {
            m.fact("Lookout", format!("{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}", at.x, at.y, at.z + 0.2, to.x, to.y, 2.0));
        }
        if let Some(i) = left.iter().position(|l| l.0 == *name) {
            m.fact(left.remove(i).1, say.clone());
        }
        m.fact(&format!("Park {name}"), say);
    }
    m.focus = Some([-l2 - a - 4.0, -a - band - 4.0, 0.0, l2 + a + 4.0, a + 4.0, f + 1.0]);
    f + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tube worked by hand: 219.1 by 12.5 mm has 8113 mm2 and 73.2 mm.
    #[test]
    fn a_tube_by_hand() {
        let t = Tube(0.2191, 0.0125);
        assert!(abs(t.area() * 1.0e6 - 8113.0) < 5.0, "{}", t.area());
        assert!(abs(t.gyration() * 1.0e3 - 73.2) < 0.3, "{}", t.gyration());
    }

    /// A round arch under its own even weight per metre of its length: each
    /// foot carries half of all of it, and the push follows from the crown.
    #[test]
    fn the_feet_carry_the_arch() {
        let h = arch(40.0, 32.0, 2.0, 10.0);
        // Dead load alone, by hand: about 1.35 x 0.95 x 10 kN/m over an arc
        // of some 113 m, half to each foot, is 726 kN; snow adds to it.
        assert!(h.foot > 726.0 && h.foot < 1300.0, "{}", h.foot);
        assert!(h.push > 200.0 && h.push < 800.0, "{}", h.push);
        assert!(h.used <= 1.0);
    }

    #[test]
    fn every_arch_stands() {
        for seed in 1..60 {
            let mut r = Rng::new(seed);
            let a = r.range(60.0, 74.0);
            let h = arch(a, a * r.range(0.74, 0.86), r.range(2.1, 2.7), r.range(10.0, 12.0));
            assert!(h.used <= 1.0, "seed {seed}: {}", h.used);
            assert!(abs(h.high(0.0) - h.f) < 1e-6 && h.high(a) < 1e-6);
        }
    }
}
