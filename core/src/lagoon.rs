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

fn whole(m: &mut Model, size: f64, outdoors: bool, rng: &mut Rng) -> f64 {
    let step = rng.range(10.0, 12.0);
    let a = rng.range(60.0, 74.0) * root(size);
    let f = a * rng.range(0.74, 0.86);
    let h = arch(a, f, rng.range(2.1, 2.7), step);
    let bays = (rng.range(12.0, 15.0) * size + 0.5).floor() as usize;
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

    // ---- the plan, as distances ------------------------------------------
    // The lagoon: half a round lake against the wall, its shore pushed in and
    // out by two slow waves.
    let c1 = p2(s.xb - 1.0, 0.0);
    let r0 = a * rng.range(0.58, 0.66);
    let (w2, w3, f2, f3) = (rng.range(0.05, 0.12), rng.range(0.03, 0.07), rng.range(0.0, TAU), rng.range(0.0, TAU));
    let shore = move |t: f64| r0 * (1.0 + w2 * sin(2.0 * t + f2) + w3 * sin(3.0 * t + f3));
    let isle_t = PI + rng.range(0.25, 0.6) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let isle_r = a * rng.range(0.10, 0.13);
    let isle = p2(c1.x + r0 * 0.52 * cos(isle_t), c1.y + r0 * 0.52 * sin(isle_t));
    let xb = s.xb;
    let lagoon = move |x: f64, y: f64| -> f64 {
        let r = dist2(p2(x, y), c1);
        let v = shore(angle(y - c1.y, x - c1.x)) - r;
        min(min(v, xb - 0.4 - x), dist2(p2(x, y), isle) - isle_r)
    };
    let sand = 8.0;
    let tier = rng.range(3.3, 3.8);
    let drop = 0.15;
    let tiers = 4;
    let low = -(tiers as f64) * drop;
    let rings = sand + tier * (tiers as f64 - 1.0);
    // The level of the ground at a distance from the water.
    let level = move |l: f64| -> f64 {
        if l > -sand {
            low
        } else {
            min(low + ((-l - sand) / tier).floor() * drop + drop, 0.0)
        }
    };
    // The garden: round, with a winding path, and the river all round it.
    let rg = a * rng.range(0.36, 0.42);
    let c2 = p2(c1.x - r0 * 1.12 - rings - rg - 10.0, rng.range(-0.08, 0.08) * a);
    let (g3, g5, fg) = (rng.range(0.06, 0.12), rng.range(0.03, 0.06), rng.range(0.0, TAU));
    let garden = move |x: f64, y: f64| -> f64 {
        let t = angle(y - c2.y, x - c2.x);
        rg * (1.0 + g3 * sin(3.0 * t + fg) + g5 * sin(5.0 * t - fg)) - dist2(p2(x, y), c2)
    };
    let river_w = rng.range(3.6, 4.6);
    let river = move |x: f64, y: f64| river_w / 2.0 - abs(garden(x, y) + 1.4 + river_w / 2.0);
    let wind = 4 + rng.below(3);
    let mut trail: Vec<V2> = Vec::new();
    for i in 0..=96 {
        let t = i as f64 / 96.0 * TAU;
        let r = rg * (0.56 + 0.2 * sin(wind as f64 * t + fg));
        trail.push(p2(c2.x + r * cos(t), c2.y + r * sin(t)));
    }
    // Three ways into the garden, over the river.
    let gates: Vec<f64> = (0..3).map(|i| fg + i as f64 * TAU / 3.0 + rng.range(-0.3, 0.3)).collect();
    let edge = |t: f64, more: f64| {
        let r = rg * (1.0 + g3 * sin(3.0 * t + fg) + g5 * sin(5.0 * t - fg)) + more;
        p2(c2.x + r * cos(t), c2.y + r * sin(t))
    };
    let mut spurs: Vec<(V2, V2)> = Vec::new();
    for t in gates.iter() {
        let e = edge(*t, 0.6);
        let q = trail.iter().fold((1.0e9, e), |b: (f64, V2), p| if dist2(*p, e) < b.0 { (dist2(*p, e), *p) } else { b }).1;
        spurs.push((e, q));
    }
    let path = |x: f64, y: f64| -> f64 {
        let mut d = 1.0e9;
        let mut seg = |a: V2, b: V2| {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let t = limit(((x - a.x) * dx + (y - a.y) * dy) / max(dx * dx + dy * dy, 1e-9), 0.0, 1.0);
            d = min(d, dist2(p2(x, y), p2(a.x + dx * t, a.y + dy * t)));
        };
        for i in 0..96 {
            seg(trail[i], trail[i + 1]);
        }
        for (a, b) in spurs.iter() {
            seg(*a, *b);
        }
        1.2 - d
    };
    let hill = 2.2 + rng.range(0.0, 1.4);

    // ---- what is taken before a slide may choose its line ----------------
    let half = l2 + a + 3.0;
    let mut claim = Claim::new(half, -2.0, f + 6.0, 1.0);
    claim.exact = true;
    let top = f + 4.0;
    let mut x = -half + 0.5;
    while x < half {
        let mut y = -a - 3.0;
        while y < a + 3.0 {
            let roof = if !outdoors {
                s.roof(x, y) - s.h.deep - 1.2
            } else if s.inside(x, y) > s.h.deep + 1.0 {
                f + 1.0
            } else {
                0.0
            };
            claim.block(p3(x, y, max(roof, 0.2)), p3(x, y, top), 90);
            if x > s.xb - 1.5 {
                claim.block(p3(x, y, 0.0), p3(x, y, 12.0), 90);
            }
            let l = lagoon(x, y);
            if l > -rings - 1.0 || river(x, y) > -1.0 {
                claim.block(p3(x, y, -1.0), p3(x, y, 3.0), 91);
            }
            y += 1.0;
        }
        x += 1.0;
    }
    // ---- the slides ------------------------------------------------------
    let deck_x = c2.x - rg - river_w - 4.0;
    let mid = p2((deck_x - l2 - a) / 2.0 + 2.0, 0.0);
    let mut masts = flume::Masts::new();
    masts.reach = 6.0;
    let mut rides: Vec<flume::Ride> = Vec::new();
    let mut exits: Vec<flume::Exit> = Vec::new();
    let mut said = Vec::new();
    let mut from: Vec<(V3, f64, f64, V2)> = Vec::new();
    let mut peak = (0.0, p2(0.0, 0.0), 0.0);
    let far = -l2 - a * rng.range(0.42, 0.5);
    let plan = [
        (p2(far, 0.0), 0.0),
        (p2(-l2 + rng.range(-4.0, 4.0), a * 0.60), -2.1),
        (p2(-l2 + rng.range(-4.0, 4.0), -a * 0.60), 2.1),
    ];
    // ---- the pool to play in, where the deck is widest ---------------------
    let mut play = Pool { lobes: Vec::new(), dry: Vec::new(), feet: Vec::new(), deep: 0.45 };
    let mut best = (0.0, mid, 0.0);
    for _ in 0..900 {
        let q = p2(rng.range(-l2 - a, l2), rng.range(-a, a));
        let mut r = min(-garden(q.x, q.y) - river_w - 5.0, min(-lagoon(q.x, q.y) - rings - 3.5, s.inside(q.x, q.y) - s.h.deep - 3.5));
        for (at, _) in plan.iter() {
            r = min(r, dist2(q, *at) - 8.5);
        }
        if min(r, 21.0) > best.0 {
            best = (min(r, 21.0), q, rng.range(0.0, TAU));
        }
    }
    let (pr, pc, pt) = best;
    let has_play = pr > 6.5;
    if has_play {
        let q = |t: f64, r: f64| p2(pc.x + r * cos(t), pc.y + r * sin(t));
        play.lobes.push((q(pt, pr * 0.42), q(pt + PI, pr * 0.42), pr * 0.56));
        play.lobes.push((q(pt + 1.7, pr * 0.25), q(pt + 1.7, pr * 0.3), pr * 0.6));
    }
    // The slides keep out of the air just over it, and out of the middle of
    // its largest part altogether, where the fort will stand; only their
    // masts may stand in the water.
    let keep = p2(pc.x + pr * 0.42 * cos(pt), pc.y + pr * 0.42 * sin(pt));
    let keep2 = p2(pc.x - pr * 0.46 * cos(pt), pc.y - pr * 0.46 * sin(pt));
    if has_play {
        let mut y = -pr - 1.0;
        while y <= pr + 1.0 {
            let mut x = -pr - 1.0;
            while x <= pr + 1.0 {
                let q = p2(pc.x + x, pc.y + y);
                if dist2(q, keep) < min(pr * 0.52, 9.2) || dist2(q, keep2) < min(pr * 0.40, 7.4) {
                    claim.block(p3(q.x, q.y, -1.0), p3(q.x, q.y, 12.0), 93);
                } else if play.at(q.x, q.y) > -1.0 {
                    claim.block(p3(q.x, q.y, -1.0), p3(q.x, q.y, 4.6), slides::POOL);
                }
                x += 0.9;
            }
            y += 0.9;
        }
    }
    // Two squares on the deck with no mast in them, for a stage or a wheel.
    let mut squares: Vec<V2> = Vec::new();
    for _ in 0..1500 {
        let q = p2(rng.range(-l2 - a, l2), rng.range(-a, a));
        let mut r = min(-garden(q.x, q.y) - river_w - 3.0, min(-lagoon(q.x, q.y) - rings - 2.0, s.inside(q.x, q.y) - s.h.deep - 4.0));
        r = min(r, dist2(q, pc) - pr - 3.0);
        for (at, _) in plan.iter() {
            r = min(r, dist2(q, *at) - 9.0);
        }
        // Not across the way in from the street.
        if squares.len() < 2 + size as usize && r > 5.0 && !(abs(q.x) < 12.0 && q.y < -a * 0.55) && squares.iter().all(|o| dist2(*o, q) > 26.0) {
            let mut y = -5.0;
            while y <= 5.0 {
                let mut x = -5.0;
                while x <= 5.0 {
                    if x * x + y * y < 25.5 {
                        claim.block(p3(q.x + x, q.y + y, -1.0), p3(q.x + x, q.y + y, 8.0), 93);
                    }
                    x += 0.9;
                }
                y += 0.9;
            }
            squares.push(q);
        }
    }
    for (i, (at, out)) in plan.iter().enumerate() {
        let rise = rng.range(3.0, 3.35);
        let clear = if outdoors { f * 0.94 } else { s.roof(at.x - 5.0, at.y * 1.06) - s.h.deep - 4.6 };
        let most = max(2.0, (clear / rise).floor()) as usize;
        let levels = min(most as f64, [14.0, 10.0, 9.0][i] + rng.below(3) as f64) as usize;
        let (tw, starts) = flume::tower(m, *at, out + PI, levels, rise, rng.range(1.4, 1.9), i == 0, &lk, &mut claim, 5 + i as u16, rng);
        said.push(format!("{} landings, {:.1} m", levels, tw.top));
        if tw.top > peak.0 {
            peak = (tw.top, *at, tw.w);
        }
        for (p, head) in starts.into_iter().chain(tw.sides.iter().copied()) {
            from.push((p, head, len(p3(tw.w, tw.d, 0.0)) * 0.5 + 1.5, *at));
        }
    }
    // The highest starts choose first: they need the most room.
    from.sort_by(|a, b| b.0.z.partial_cmp(&a.0.z).unwrap());
    // But a bowl comes before them all. It is the widest shape, twelve to
    // sixteen metres across, and it is fed from half way up a tower.
    let mut early = 0;
    for _ in 0..60 {
        let i = rng.below(from.len());
        if early < 7 && i >= early && from[i].0.z > 12.0 && from[i].0.z < 25.0 {
            let one = from.remove(i);
            from.insert(0, one);
            early += 1;
        }
    }
    use flume::Family::*;
    let kinds = [
        Funnel, Loop, Raft, Tube, Boomerang, Bowl, Racer, Halfpipe, Snake, Tantrum, Tube2, Body,
        Coaster, Dropout, Lightline, Speed, Spiral, Zerog, Saucer, Constrictor, Wide, Capsule,
    ];
    let mut count = vec![0usize; kinds.len()];
    let strong = [Mat::Coral, Mat::Citrus, Mat::Aqua, Mat::Lime, Mat::Violet, Mat::Lagoon, Mat::RedPaint];
    let turn = rng.below(7);
    let mut tried = 0;
    let mut lost = [0usize; 14];
    let mut unheld = 0;
    let mut unheld_lines = 0;
    let land = |p: V2, r: f64| -> bool {
        garden(p.x, p.y) + 1.4 + river_w < -1.2 - r && dist2(p, pc) > pr + r + 1.0 && squares.iter().all(|q| dist2(p, *q) > r + 6.5) && lagoon(p.x, p.y) < -rings - 1.0 - r && s.inside(p.x, p.y) > s.h.deep + 1.5 + r
    };
    // Twice round: the second time for the landings that found nothing.
    let mut used = vec![false; from.len()];
    let mut known = 0;
    let mut tall: Vec<f64> = Vec::new();
    let mut searched = 0;
    let mut stuck: Vec<String> = Vec::new();
    let mut docks: Vec<crate::weave::Dock> = Vec::new();
    let mut joined = 0;
    let fine = m.lod;
    m.lod = 1;
    let mut turnn = 0;
    for (n, (p, head, hold, _)) in (0..5).flat_map(|_| from.iter().enumerate()) {
        turnn += 1;
        // Two rounds of all the starts, and more only while there are few slides.
        if turnn > from.len() * 2 && rides.len() >= 8 {
            break;
        }
        let first = turnn <= early;
        if (first && !rides.is_empty()) || used[n] || rides.len() >= 26 || searched > 300 {
            continue;
        }
        // What suits this height, the kinds that are not here yet first.
        let mut can: Vec<(f64, usize)> = Vec::new();
        for (i, k) in kinds.iter().enumerate() {
            let q = flume::kindly(*k);
            let fall = p.z - 1.15;
            if (!first || matches!(*k, Bowl | Dropout | Saucer)) && fall >= q.fall.0 * 0.85 && fall <= q.fall.1 * if q.slope_top > 0.25 { 1.6 } else { 3.6 } {
                // The great shapes need the most room, so they are asked first.
                let great = matches!(*k, Funnel | Loop | Boomerang | Bowl | Halfpipe | Tantrum | Dropout);
                // The widest shape of all goes first, while the air is empty.
                let bowl = matches!(*k, Bowl | Dropout | Loop | Boomerang) && count[i] == 0 && searched < 90;
                can.push((count[i] as f64 * 10.0 + if bowl { -14.0 } else if great { -3.0 } else if i < 11 { 0.0 } else { 3.0 } + rng.range(0.0, 6.0), i));
            }
        }
        can.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (_, i) in can.iter().take(5) {
            searched += 1;
            let mut aim = mid;
            for _ in 0..30 {
                aim = p2(rng.range(-l2 - a * 0.8, deck_x + 6.0), rng.range(-0.8, 0.8) * a);
                if land(aim, 5.0) && dist2(aim, p2(p.x, p.y)) > 14.0 {
                    break;
                }
            }
            let dry = |q: V2| land(q, 0.0);
            let ask = flume::Ask {
                family: kinds[*i], from: *p, head: *head + rng.range(-0.35, 0.35), ground: 0.0, room: 900.0, hold: *hold,
                walls: Some((l2 + a - 7.0, a - 6.0)), aim: Some(aim), lanes: 0, docks: docks.clone(), land: Some(&dry), pads: Vec::new(), field: None, deep: 0.0, tight: false,
            };
            let who = 100 + n as u16;
            let (got, t) = flume::design(&ask, &claim, who, rng, 90);
            tried += t.tried;
            if stuck.len() < 14 {
                stuck.extend(t.words.iter().cloned());
            }
            for q in 0..14 {
                lost[q] += t.lost[q];
            }
            if first {
                stuck.push(format!("FIRST {:?} from {:.0} m: {} tried, {}, {}", kinds[*i], p.z, t.tried, t.losses(), t.miss()));
            }
            if let Some(r) = got {
                let b = r.room();
                let corners = [p2(b[0], b[1]), p2(b[2], b[1]), p2(b[2], b[3]), p2(b[0], b[3])];
                if r.dock.is_none() && !corners.iter().all(|c| land(*c, 0.0)) {
                    if first {
                        stuck.push("FIRST lands badly".to_string());
                    }
                    lost[2] += 1;
                    continue;
                }
                // Air enough between this one and all that stands already.
                rides.push(r);
                if flume::clearances(&rides, &masts) < 0.60 {
                    rides.pop();
                    lost[2] += 1;
                    continue;
                }
                let r = rides.pop().unwrap();
                let c = strong[(turn + rides.len()) % 7];
                lk.shell = match rng.below(4) {
                    0 => vec![c, Mat::ShellWhite],
                    1 => vec![c, strong[(turn + rides.len() + 2) % 6]],
                    _ => vec![c],
                };
                // It is built once on paper first, up to six times with the
                // masts thrown another way. A slide with a joint that finds
                // no place to stand is not built at all.
                let mut held = None;
                for _ in 0..6 {
                    let start = *rng;
                    let mut paper = Model::new();
                    paper.lod = 1;
                    let (mut some, mut kept) = (masts.clone(), claim.clone());
                    kept.wade = true;
                    let q = flume::build(&mut paper, &r, &lk, &|_, _| 0.0, &mut some, &mut kept, who, rng);
                    if q.unheld > 0 {
                        continue;
                    }
                    // And with every mast as thick as it now has to be, all
                    // of them still have air between them.
                    some.size();
                    rides.push(r.clone());
                    let gap = flume::clearances(&rides, &some);
                    rides.pop();
                    if gap >= 0.60 {
                        held = Some(start);
                        break;
                    }
                }
                if first {
                    stuck.push(format!("FIRST found, held {}", held.is_some()));
                }
                let Some(start) = held else {
                    lost[2] += 1;
                    unheld_lines += 1;
                    continue;
                };
                used[n] = true;
                claim.wade = true;
                let mut same = start;
                let q = flume::build(m, &r, &lk, &|_, _| 0.0, &mut masts, &mut claim, who, &mut same);
                if let Some((i, side)) = r.dock {
                    joined += 1;
                    if side > 0.0 { docks[i].left = false } else { docks[i].right = false }
                } else {
                    claim.block(p3(b[0] - 1.0, b[1] - 1.0, 0.0), p3(b[2] + 1.0, b[3] + 1.0, 2.6), slides::LANDING);
                    let k = flume::kindly(r.kind);
                    if r.lanes == 1 && !matches!(k.ending, flume::Ending::Trough | flume::Ending::Freefall) {
                        docks.push(crate::weave::Dock { e: r.end(), a: r.out(), half: k.envelope(), water: k.wide() * 1.6 + 2.3, left: true, right: true });
                    }
                }
                claim.wade = false;
                unheld += q.unheld;
                masts.size();
                // The masts of this one are in the way of the next.
                for k in masts.list.iter().skip(known) {
                    claim.pole(k.at, max(k.dia * 0.5 + 0.02, 0.36), k.top(), who);
                    if let Some(t) = k.twin {
                        claim.pole(t, max(k.dia * 0.5 + 0.02, 0.36), k.top(), who);
                    }
                }
                // One that grew to take another arm holds more air than before.
                for (i, k) in masts.list.iter().take(known).enumerate() {
                    if k.top() > tall[i] + 0.05 {
                        claim.pole(k.at, max(k.dia * 0.5 + 0.02, 0.36), k.top(), who);
                    }
                }
                tall = masts.list.iter().map(|k| k.top()).collect();
                known = masts.list.len();
                exits.push(q.exit);
                rides.push(r);
                count[*i] += 1;
                break;
            }
        }
    }
    let (props, fat, worst, pad) = masts.draw(m, &lk, &mut claim, 60, rng);
    m.lod = fine;

    claim.release(slides::POOL);
    claim.release(93);
    let landing = |x: f64, y: f64| exits.iter().fold(-1.0e6, |v: f64, e| max(v, e.inside(x, y)));
    if has_play {
        for p in masts.list.iter() {
            if dist2(p.at, pc) < pr + 2.0 {
                play.feet.push(p.at);
            }
        }
    }
    let played = |x: f64, y: f64| if has_play { play.at(x, y) } else { -1.0e5 };

    // ---- the floor -------------------------------------------------------
    let cell = 0.85;
    let nx = ceil((l2 + a + 0.4) * 2.0 / cell) as usize;
    let ny = ceil((a + 0.4) * 2.0 / cell) as usize;
    // The pattern in the open deck, in the way great squares and sea fronts are
    // laid: long waves, rings that spread from the water, round islands, or
    // rays from the garden. Above nought lies the one stone, below the other.
    let (style, wide_wave, turnw) = (rng.below(5), rng.range(5.5, 9.5), rng.range(0.0, TAU));
    let seedw = rng.next() % 9000;
    let pattern = |x: f64, y: f64| -> f64 {
        let (u, v) = (x * cos(turnw) + y * sin(turnw), y * cos(turnw) - x * sin(turnw));
        let k = TAU / (wide_wave * 2.0);
        // Turned into metres, so that the line between them keeps one width.
        match style {
            0 => sin(k * (u + 1.9 * sin(v * TAU / 17.0))) / k,
            1 => sin(k * dist2(p2(x, y), c1)) / k,
            2 => (noise(x / wide_wave, y / wide_wave, seedw) - 0.5) * wide_wave * 0.9,
            3 => sin(k * (u + 0.9 * abs(sin(v * TAU / 24.0)) * wide_wave * 0.5)) / k,
            _ => {
                let d = p2(x + l2 * 0.2, y);
                let r = max(root(d.x * d.x + d.y * d.y), 1.0);
                sin(16.0 * angle(d.y, d.x) + r * 0.05) * r / 16.0
            }
        }
    };
    let mut net = Vec::new();
    for j in 0..=ny {
        let mut row = Vec::new();
        for i in 0..=nx {
            let (x, y) = (-l2 - a - 0.4 + i as f64 * cell, -a - 0.4 + j as f64 * cell);
            let g = garden(x, y);
            row.push([x, y, lagoon(x, y), g, if g > -2.0 { path(x, y) } else { -9.0 }, river(x, y), played(x, y), landing(x, y), min(s.inside(x, y) + 0.1, s.xb - x), pattern(x, y)]);
        }
        net.push(row);
    }
    let fl = Floor { net };
    let hall = (ROOM, 0.0, true);
    let zero = |_: &Spot| 0.0;
    // The promenade follows the river in a second paving, with a line of
    // colour between it and the open deck, so that the floor shows the way.
    let walk = rng.range(4.2, 6.4);
    let prom = match lk.deck {
        Mat::ClayTile => Mat::Limestone,
        Mat::Limestone => [Mat::ClayTile, Mat::Timber][rng.below(2)],
        _ => [Mat::ClayTile, Mat::Timber, Mat::Limestone][rng.below(3)],
    };
    let line = [Mat::Mosaic, Mat::Aqua, Mat::Coral, Mat::Lagoon][rng.below(4)];
    let second = match lk.deck {
        Mat::ClayTile => [Mat::Sand, Mat::Limestone][rng.below(2)],
        Mat::Limestone => [Mat::ClayTile, Mat::FloorStone, Mat::WetDeck][rng.below(3)],
        _ => [Mat::Limestone, Mat::ClayTile, Mat::Sand][rng.below(3)],
    };
    let far0 = -walk - 0.5;
    let all = (-1.0e9, 1.0e9);
    for (name, mat, near, far, wave) in [("promenade deck finish", prom, -0.3, -walk, all), ("deck finish line", line, -walk, far0, all),
        ("deck finish", lk.deck, far0, -1.0e9, (0.14, 1.0e9)), ("deck pattern finish", second, far0, -1.0e9, (-1.0e9, -0.14)), ("deck pattern line", line, far0, -1.0e9, (-0.14, 0.14))] {
        let mut keep = vec![hall, (LAGOON, -rings, false), (RIVER, near, false), (GARDEN, -1.0, false), (PLAY, -2.4, false), (LAND, -1.5, false)];
        if far > -1.0e8 {
            keep.push((RIVER, far, true));
        }
        if wave.0 > -1.0e8 {
            keep.push((WAVE, wave.0, true));
        }
        if wave.1 < 1.0e8 {
            keep.push((WAVE, wave.1, false));
        }
        fl.lay(m, Kind::Slab, name, mat, &keep, &zero, true);
    }
    // Rough, bright tiles wherever feet are wet: round the play pool and
    // round every place a slide comes out.
    let wet_tile = [Mat::PoolTile, Mat::Mosaic, Mat::WetDeck, Mat::GlazedTile][rng.below(4)];
    let dry = [hall, (LAGOON, -rings, false), (RIVER, -0.3, false), (GARDEN, -1.0, false)];
    let mut ring = dry.to_vec();
    ring.extend([(PLAY, -2.4, true), (PLAY, -0.45, false), (LAND, 0.0, false)]);
    fl.lay(m, Kind::Slab, "wet deck finish", wet_tile, &ring, &zero, true);
    let mut ring = dry.to_vec();
    ring.extend([(PLAY, -2.4, false), (LAND, -1.5, true), (LAND, 0.0, false)]);
    fl.lay(m, Kind::Slab, "wet deck finish", wet_tile, &ring, &zero, true);
    let bands = [Mat::Sand, Mat::Timber, Mat::Sand];
    let turnb = rng.below(3);
    for k in 0..tiers - 1 {
        let (hi, lo) = (-sand - tier * k as f64, -sand - tier * (k as f64 + 1.0));
        let z = low + drop * (k as f64 + 1.0);
        fl.lay(m, Kind::Slab, "beach terrace finish", bands[(k + turnb) % 3], &[hall, (LAGOON, hi, false), (LAGOON, lo, true)], &|_| z, true);
        fl.face(m, Kind::Slab, "terrace step finish", Mat::Limestone, LAGOON, hi, &[hall], z - drop, z);
    }
    fl.face(m, Kind::Slab, "terrace step finish", Mat::Limestone, LAGOON, -rings, &[hall], -drop, 0.0);
    fl.lay(m, Kind::Slab, "sand", Mat::Sand, &[hall, (LAGOON, 0.0, false), (LAGOON, -sand, true)], &|_| low, true);
    let bed = move |l: f64| low - limit(l / 13.0, 0.0, 1.35);
    fl.lay(m, Kind::Slab, "lagoon floor", Mat::WetDeck, &[hall, (LAGOON, 0.0, true)], &|p| bed(p[LAGOON]), true);
    fl.lay(m, Kind::Slab, "lagoon water", Mat::Pool, &[hall, (LAGOON, 0.5, true)], &|_| low - 0.035, true);
    // The river: a channel with walls, and a rounded edge on each side.
    fl.lay(m, Kind::Slab, "river edge finish", Mat::Limestone, &[(RIVER, -0.3, true), (RIVER, 0.0, false)], &|_| 0.02, true);
    fl.lay(m, Kind::Slab, "river bank finish", lk.deck, &[(GARDEN, 0.0, false), (GARDEN, -1.1, true), (RIVER, -0.3, false)], &zero, true);
    fl.lay(m, Kind::Slab, "river floor", Mat::PoolTile, &[(RIVER, 0.0, true)], &|_| -1.0, true);
    fl.lay(m, Kind::Slab, "river water", Mat::Pool, &[(RIVER, 0.0, true)], &|_| -0.12, true);
    fl.face(m, Kind::Wall, "river wall", Mat::PoolTile, RIVER, 0.0, &[], -1.0, 0.02);
    // The garden: earth that rises away from the path, behind a kerb.
    let grow = move |p: &Spot| 0.28 + hill * smooth(limit(min(p[GARDEN], -p[PATH]) / 7.0, 0.0, 1.0));
    fl.lay(m, Kind::Terrain, "garden", Mat::Grass, &[(GARDEN, 0.0, true), (PATH, 0.0, false)], &grow, false);
    fl.lay(m, Kind::Road, "garden path", Mat::Paving, &[(GARDEN, 0.0, true), (PATH, 0.0, true)], &zero, true);
    fl.face(m, Kind::Wall, "garden kerb", Mat::Stone, PATH, 0.0, &[(GARDEN, 0.0, true)], 0.0, 0.3);
    fl.face(m, Kind::Wall, "garden kerb", Mat::Stone, GARDEN, 0.0, &[(PATH, 0.0, false)], 0.0, 0.3);
    if has_play {
        fl.lay(m, Kind::Slab, "overflow grate", Mat::ShellWhite, &[(PLAY, -0.45, true), (PLAY, -0.15, false)], &zero, true);
        fl.lay(m, Kind::Slab, "dark edge line", Mat::Lagoon, &[(PLAY, -0.15, true), (PLAY, 0.0, false)], &zero, true);
        fl.lay(m, Kind::Slab, "play pool floor", Mat::Aqua, &[(PLAY, 0.0, true)], &|p| -limit(p[PLAY] / 14.0, 0.0, 0.45), true);
        fl.lay(m, Kind::Slab, "play pool water", Mat::Pool, &[(PLAY, 0.35, true)], &|_| -0.03, true);
    }
    m.close();
    let floor = move |x: f64, y: f64| level(lagoon(x, y));

    // ---- the building ----------------------------------------------------
    // A way out opens where no leg of a slide and no landing is in front.
    let way = |q: V2| claim.apart(p3(q.x, q.y, 1.2), 1.8, 84) && landing(q.x, q.y) < -2.2 && played(q.x, q.y) < -2.0;
    let outs = if outdoors { fence(m, &s, &floor, &way, min(2.0 * l2 - 1.0, 74.0)) } else { shell(m, &s, &floor, &way, rng) };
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

    // The rooms at the front, on the side of the street.
    let ground = {
        let mut v = [0.0; 3];
        for row in fl.net.iter() {
            for p in row.iter() {
                if p[ROOM] > 0.0 {
                    v[0] += cell * cell;
                    if p[LAGOON] > 0.0 || p[RIVER] > 0.0 || p[PLAY] > 0.0 {
                        v[1] += cell * cell;
                    }
                    if p[LAGOON] > 0.0 {
                        v[2] += cell * cell;
                    }
                }
            }
        }
        v
    };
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

    // ---- what stands on it ---------------------------------------------------
    // Bridges into the garden.
    // Every door of the hall, to the street and to the changing rooms, keeps
    // the floor before it free.
    let ways: Vec<V2> = outs.iter().map(|o| o.0).chain(m.doors.iter().map(|d| d.at).filter(|p| p.y > -a - 1.5)).collect();
    let mut busy: Vec<(V2, f64)> = ways.iter().map(|o| (*o, 4.2)).collect();
    // Where a visitor stands to look stays clear.
    let on = |t: f64, more: f64| p2(c1.x + (shore(t) + more) * cos(t), c1.y + (shore(t) + more) * sin(t));
    let eyes = vec![on(PI * 0.80, 10.0), p2(deck_x + 1.0, a * 0.12), on(PI * 1.2, 2.0), p2(-l2 - a * 0.1, a * 0.32)];
    let by_t = angle(c2.y - pc.y, c2.x - pc.x) + PI;
    let by_pool = p2(pc.x + (pr + 1.2) * cos(by_t), pc.y + (pr + 1.2) * sin(by_t));
    for q in eyes.iter() {
        busy.push((*q, 3.2));
    }
    busy.push((by_pool, 3.2));
    for t in gates.iter() {
        let (p, q) = (edge(*t, 0.9), edge(*t, 1.4 + river_w + 1.0));
        slides::bridge(m, p, q, 0.1, 2.2, &lk, rng);
        busy.push((q, 2.5));
    }
    // And one to the island.
    let out_t = angle(isle.y - c1.y, isle.x - c1.x);
    let at = |r: f64| p2(c1.x + r * cos(out_t), c1.y + r * sin(out_t));
    let (p, q) = (at(dist2(isle, c1) + isle_r - 1.0), at(shore(out_t) + 1.2));
    slides::bridge(m, p, q, low + 0.12, 1.9, &lk, rng);
    busy.push((q, 2.5));

    use crate::things::{self, Zone, THINGS};
    let mut had = vec![0usize; THINGS.len()];
    let kit = [strong[turn], strong[(turn + 2) % 7], strong[(turn + 4) % 7]];
    // One thing of a zone that still has a turn left, big ones first.
    // A larger park has more of everything small; of the great pieces one is
    // enough.
    let more = limit(2.4 * size, 1.5, 4.5);
    let most = |i: usize| if THINGS[i].most > 1 && THINGS[i].r < 2.45 && THINGS[i].zone != Zone::Air { (THINGS[i].most as f64 * more).ceil() as usize } else { THINGS[i].most };
    let pick = |zone: Zone, had: &Vec<usize>, k: usize, all: usize, rng: &mut Rng| -> Option<usize> {
        let mut can: Vec<usize> = (0..THINGS.len()).filter(|i| THINGS[*i].zone == zone && had[*i] < most(*i)).collect();
        if can.is_empty() {
            return None;
        }
        can.sort_by(|a, b| (THINGS[*b].r - 4.0 * had[*b] as f64).partial_cmp(&(THINGS[*a].r - 4.0 * had[*a] as f64)).unwrap());
        // As the tries run on, the choice moves from the big to the small.
        let n = can.len();
        let from = (k * n / max(all as f64, 1.0) as usize).min(n - 1);
        Some(can[(from + rng.below(5)).min(n - 1)])
    };
    // Is there air for it, all the way up?
    let air_for = |q: V2, z: f64, r: f64, high: f64, c: &Claim, who: u16| {
        let mut h = min(r, 0.8) + 0.2;
        while h < high {
            if !c.free(p3(q.x, q.y, z + h), r + 0.25, who) {
                return false;
            }
            h += 1.2;
        }
        true
    };
    let air_over = |q: V2, z: f64, r: f64, high: f64, c: &Claim| air_for(q, z, r, high, c, 80);
    // The things that stand between the plants come first, the plants after.
    for k in 0..900 {
        let Some(i) = pick(Zone::Green, &had, k, 900, rng) else { break };
        let th = &THINGS[i];
        let (t, r) = (rng.range(0.0, TAU), rg * 1.1 * root(rng.unit()));
        let q = p2(c2.x + r * cos(t), c2.y + r * sin(t));
        let ground = |x: f64, y: f64| 0.28 + hill * smooth(limit(min(garden(x, y), -path(x, y)) / 7.0, 0.0, 1.0));
        if garden(q.x, q.y) < th.r + 0.5 || -path(q.x, q.y) < th.r + 0.3 || busy.iter().any(|b| dist2(b.0, q) < b.1 + th.r) {
            continue;
        }
        let e = th.r * 0.7;
        let (mut lo, mut hi) = (ground(q.x, q.y), ground(q.x, q.y));
        for (u, v) in [(e, 0.0), (-e, 0.0), (0.0, e), (0.0, -e)] {
            lo = min(lo, ground(q.x + u, q.y + v));
            hi = max(hi, ground(q.x + u, q.y + v));
        }
        if hi - lo > if th.r > 2.2 { 1.5 } else { 0.7 } || !air_over(q, lo, th.r * 0.8, th.high, &claim) {
            continue;
        }
        let z = if hi - lo > 0.4 && th.r > 1.2 { lerp(lo, hi, 0.75) } else { lerp(lo, hi, 0.4) };
        if hi - lo > 0.4 && th.r > 1.2 {
            m.el(Kind::Terrain, "terrace in the garden");
            m.drum(Mat::Stone, q.x, q.y, th.r * 0.92, lo - 0.6, z, 22);
            m.drum(Mat::Grass, q.x, q.y, th.r * 0.86, z, z + 0.02, 22);
        }
        things::put(m, th, p3(q.x, q.y, z), rng.range(0.0, TAU), &kit, rng);
        claim.block(p3(q.x - e, q.y - e, lo), p3(q.x + e, q.y + e, lo + th.high), 86);
        busy.push((q, th.r + 0.3));
        had[i] += 1;
    }
    // Rocks, palms and bushes, each where it has room.
    let mut plants = 0;
    let open = |x: f64, y: f64, z: f64, r: f64, c: &Claim| c.free(p3(x, y, z + 1.0), r, 80) && c.free(p3(x, y, z + 3.5), r, 80) && c.free(p3(x, y, z + 7.0), r, 80);
    for k in 0..9 {
        let t = k as f64 / 9.0 * TAU + rng.range(-0.2, 0.2);
        let r = isle_r * rng.range(0.3, 0.7);
        let q = p2(isle.x + r * cos(t), isle.y + r * sin(t));
        if k % 2 == 0 {
            slides::rock(m, q.x, q.y, low - 0.2, rng.range(0.9, 2.1), rng.range(0.8, 2.6), rng);
        } else {
            slides::palm(m, q.x, q.y, low, rng.range(5.0, 9.0), rng);
            plants += 1;
        }
    }
    for _ in 0..620 {
        let (t, r) = (rng.range(0.0, TAU), rg * 1.15 * root(rng.range(0.0, 1.0)));
        let q = p2(c2.x + r * cos(t), c2.y + r * sin(t));
        let (g, w) = (garden(q.x, q.y), path(q.x, q.y));
        if g < 0.9 || w > -0.8 {
            continue;
        }
        let z = 0.28 + hill * smooth(limit(min(g, -w) / 7.0, 0.0, 1.0));
        if busy.iter().any(|b| dist2(b.0, q) < b.1 + 0.2) {
            continue;
        }
        let kind = rng.below(10);
        if kind < 4 && min(g, -w) > 1.4 && open(q.x, q.y, z, 1.6, &claim) {
            slides::palm(m, q.x, q.y, z - 0.1, rng.range(5.0, 11.0), rng);
            claim.block(p3(q.x - 1.0, q.y - 1.0, z), p3(q.x + 1.0, q.y + 1.0, z + 9.0), 80);
            plants += 1;
        } else if kind < 5 && min(g, -w) > 2.4 && claim.free(p3(q.x, q.y, z + 1.0), 1.5, 81) {
            slides::rock(m, q.x, q.y, z - 0.4, rng.range(1.0, 2.6), rng.range(1.0, 3.6), rng);
        } else if claim.free(p3(q.x, q.y, z + 1.0), 0.6, 81) {
            if rng.chance(0.75) {
                slides::fern(m, q.x, q.y, z - 0.05, rng.range(0.8, 2.6), rng);
            } else {
                let r = rng.range(0.5, 1.0);
                m.shrub([q.x - r, q.y - r, q.x + r, q.y + r], z - 0.05, rng.range(0.6, 1.4), 0.4, if rng.chance(0.4) { Some(Mat::Blossom) } else { None }, rng);
            }
            plants += 1;
        }
    }
    // The lifeguards, on the sand, so that none of the water is further from
    // one than 18 m, as far as the shore and the island let them.
    let st = out_t + if rng.chance(0.5) { 0.75 } else { -0.75 };
    let sp = p2(c1.x + shore(st) * 0.62 * cos(st), c1.y + shore(st) * 0.62 * sin(st));
    busy.push((sp, 8.5));
    let mut unseen: Vec<V2> = Vec::new();
    for row in fl.net.iter().step_by(3) {
        for p in row.iter().step_by(3) {
            if (p[LAGOON] > 0.0 && p[ROOM] > 0.0) || p[PLAY] > 0.0 {
                unseen.push(p2(p[0], p[1]));
            }
        }
    }
    let all = unseen.len();
    let mut chairs = 0;
    for _ in 0..26 {
        let mut best: Option<(usize, V2)> = None;
        for _ in 0..260 {
            let q = p2(rng.range(-l2 - a, s.xb - 1.0), rng.range(-a, a));
            let l = lagoon(q.x, q.y);
            let by = (l < -0.9 && l > -2.6) || (has_play && played(q.x, q.y) < -1.0 && played(q.x, q.y) > -2.4 && landing(q.x, q.y) < -1.0);
            if !by || s.inside(q.x, q.y) < s.h.deep + 1.0 || busy.iter().any(|b| dist2(b.0, q) < b.1) {
                continue;
            }
            let n = unseen.iter().filter(|u| dist2(**u, q) < 17.5).count();
            if n > 0 && best.map_or(true, |b| n > b.0) {
                best = Some((n, q));
            }
        }
        if let Some((_, q)) = best {
            let to = if lagoon(q.x, q.y) > -3.0 { p2(c1.x - r0 * 0.4, 0.0) } else { pc };
            let z = floor(q.x, q.y);
            let f = m.seat(0.0, 0.0, z, 0);
            slides::guard_chair(m, q, angle(to.y - q.y, to.x - q.x) - PI / 2.0, &lk, rng);
            m.frame = f;
            busy.push((q, 2.8));
            unseen.retain(|u| dist2(*u, q) >= 17.5);
            chairs += 1;
        }
    }
    // What no chair on the shore reaches is watched from chairs that stand in
    // the lagoon itself, each on a round block of its own.
    for _ in 0..12 {
        let mut best: Option<(usize, V2)> = None;
        for _ in 0..260 {
            if unseen.is_empty() {
                break;
            }
            let u = unseen[rng.below(unseen.len())];
            let q = p2(u.x + rng.range(-12.0, 12.0), u.y + rng.range(-12.0, 12.0));
            if lagoon(q.x, q.y) < 3.0 || q.x > s.xb - 2.0 || dist2(q, isle) < isle_r + 1.5 || busy.iter().any(|b| dist2(b.0, q) < b.1 + 1.0) {
                continue;
            }
            let n = unseen.iter().filter(|u| dist2(**u, q) < 17.5).count();
            if best.map_or(true, |b| n > b.0) {
                best = Some((n, q));
            }
        }
        if let Some((_, q)) = best {
            m.el(Kind::Footing, "guard's block");
            m.drum(Mat::Limestone, q.x, q.y, 1.15, bed(lagoon(q.x, q.y)), low + 0.12, 20);
            let f = m.seat(0.0, 0.0, low + 0.12, 0);
            slides::guard_chair(m, q, rng.range(0.0, TAU), &lk, rng);
            m.frame = f;
            busy.push((q, 2.2));
            unseen.retain(|u| dist2(*u, q) >= 17.5);
            chairs += 1;
        }
    }
    // And in the middle of a wide play pool, where the water is to the knee.
    for _ in 0..if has_play { 4 } else { 0 } {
        let mut best: Option<(usize, V2)> = None;
        for _ in 0..400 {
            if unseen.is_empty() {
                break;
            }
            let u = unseen[rng.below(unseen.len())];
            let q = p2(u.x + rng.range(-14.0, 14.0), u.y + rng.range(-14.0, 14.0));
            if played(q.x, q.y) < 1.6 || !claim.free(p3(q.x, q.y, 1.6), 1.3, 84) || busy.iter().any(|b| dist2(b.0, q) < b.1 + 0.8) || play.feet.iter().any(|b| dist2(*b, q) < 1.6) {
                continue;
            }
            let n = unseen.iter().filter(|u| dist2(**u, q) < 17.5).count();
            if best.map_or(true, |b| n > b.0) {
                best = Some((n, q));
            }
        }
        if let Some((_, q)) = best {
            m.el(Kind::Footing, "guard's block");
            m.drum(Mat::Coral, q.x, q.y, 1.15, -0.5, 0.12, 20);
            let f = m.seat(0.0, 0.0, 0.12, 0);
            slides::guard_chair(m, q, rng.range(0.0, TAU), &lk, rng);
            m.frame = f;
            claim.block(p3(q.x - 1.0, q.y - 1.0, 0.0), p3(q.x + 1.0, q.y + 1.0, 3.4), 84);
            busy.push((q, 2.2));
            unseen.retain(|u| dist2(*u, q) >= 17.5);
            chairs += 1;
        }
    }
    m.check("pool.watch", if unseen.is_empty() { 17.5 } else { 30.0 }, 18.0, true);

    // What lies on the sand and what is afloat.
    for k in 0..700 {
        let Some(i) = pick(Zone::Beach, &had, k, 700, rng) else { break };
        let th = &THINGS[i];
        let t = rng.range(PI * 0.55, PI * 1.45);
        let r = shore(t) + rng.range(th.r + 0.3, max(sand - th.r, th.r + 0.4));
        let q = p2(c1.x + r * cos(t), c1.y + r * sin(t));
        if lagoon(q.x, q.y) > -th.r - 0.2 || lagoon(q.x, q.y) < -sand + th.r || s.inside(q.x, q.y) < s.h.deep + 2.0 + th.r || busy.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 0.4) || !air_for(q, low, th.r, th.high, &claim, 91) {
            continue;
        }
        things::put(m, th, p3(q.x, q.y, low), rng.range(0.0, TAU), &kit, rng);
        busy.push((q, th.r + 0.7));
        had[i] += 1;
    }
    let mut afloat: Vec<(V2, f64)> = busy.clone();
    for k in 0..900 {
        let Some(i) = pick(Zone::Float, &had, k, 900, rng) else { break };
        let th = &THINGS[i];
        let q = p2(rng.range(c1.x - r0 * 1.2, c1.x), rng.range(-r0 * 1.2, r0 * 1.2));
        if lagoon(q.x, q.y) < th.r + 1.5 || afloat.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 1.2) || !air_for(q, low, th.r, th.high, &claim, 91) {
            continue;
        }
        things::put(m, th, p3(q.x, q.y, low - 0.05), rng.range(0.0, TAU), &kit, rng);
        afloat.push((q, th.r));
        had[i] += 1;
    }
    // What hangs under the roof, each on its own line from an arch.
    let mut hung: Vec<(V3, f64)> = Vec::new();
    for k in 0..if outdoors { 0 } else { 1200 } {
        let Some(i) = pick(Zone::Air, &had, k, 1200, rng) else { break };
        let th = &THINGS[i];
        let bay = -l2 + step * rng.below(bays + 1) as f64;
        let q = p2(bay, rng.range(-0.7, 0.7) * a);
        let roof = s.roof(q.x, q.y) - s.h.deep;
        if roof < th.high + 12.0 || q.x > s.xb - th.r - 1.0 {
            continue;
        }
        let z = rng.range(9.0, roof - th.high - 4.0);
        let c = p3(q.x, q.y, z + th.high * 0.5);
        if hung.iter().any(|h| len(sub(h.0, c)) < h.1 + th.r + 7.0) || !air_over(q, z - 1.0, th.r, th.high + 1.0, &claim) {
            continue;
        }
        let mut line = z + th.high;
        let mut open = true;
        while line < roof - 2.6 && open {
            open = claim.free(p3(q.x, q.y, line), 0.5, 80);
            line += 1.0;
        }
        if !open {
            continue;
        }
        things::put(m, th, p3(q.x, q.y, z), rng.range(0.0, TAU), &kit, rng);
        for (u, v) in [(0.5, 0.0), (-0.25, 0.43), (-0.25, -0.43)] {
            m.limb(Mat::Chrome, p3(q.x + u * th.r, q.y + v * th.r, z + th.high * 0.6), p3(q.x, q.y, z + th.high + 1.0), 0.012, 0.012, 4);
        }
        m.limb(Mat::Chrome, p3(q.x, q.y, z + th.high + 1.0), p3(q.x, q.y, roof), 0.014, 0.014, 4);
        claim.block(p3(q.x - th.r, q.y - th.r, z), p3(q.x + th.r, q.y + th.r, z + th.high), 87);
        hung.push((c, th.r));
        had[i] += 1;
    }
    // The beach: rows of beds that follow the shore, a way through every
    // twelve metres, a parasol here and there, palms between.
    let mut beds = 0;
    let cloth = |m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng| slides::shade(m, x, y, z, rng);
    for k in 0..tiers + 1 {
        let back = if k == 0 { sand - 3.1 } else { sand + tier * (k as f64 - 1.0) + 0.55 };
        let z = if k == 0 { low } else { min(low + drop * k as f64, 0.0) };
        let mut t = PI * 0.5;
        while t < PI * 1.5 {
            let r = shore(t) + back;
            let q = p2(c1.x + r * cos(t), c1.y + r * sin(t));
            let gap = (t * r0 / 12.0).fract();
            let clear = s.inside(q.x, q.y) > s.h.deep + 4.2 && q.x < s.xb - 4.0 && busy.iter().all(|b| dist2(b.0, q) > b.1) && lagoon(q.x, q.y) < 0.0 && dist2(q, isle) > isle_r + 3.0;
            if clear && gap < 0.84 {
                if gap > 0.40 && gap < 0.47 && k > 0 {
                    slides::palm(m, q.x + 0.9 * cos(t), q.y + 0.9 * sin(t), z, rng.range(4.0, 7.0), rng);
                    plants += 1;
                    t += 1.3 / r;
                    continue;
                }
                slides::sun_bed(m, q.x, q.y, z, t - PI / 2.0, rng);
                beds += 1;
                if beds % 6 == 0 {
                    cloth(m, q.x + 1.0 * cos(t + 0.02), q.y + 1.0 * sin(t + 0.02), z, rng);
                }
            }
            t += 1.16 / r;
        }
    }
    // Things to play with: a ship by the island, and the play pool.
    let mut things = Vec::new();
    if lagoon(sp.x, sp.y) > 5.5 {
        let f = m.seat(0.0, 0.0, low, 0);
        harbour::ship(m, sp, st + PI / 2.0, bed(lagoon(sp.x, sp.y)) * -1.0 + low, rng.range(11.0, 14.0), [Mat::RedPaint, Mat::DarkTimber, Mat::Timber][rng.below(3)], strong[turn], rng);
        m.frame = f;
        things.push("a ship in the lagoon".to_string());
    }
    let mut wet: Vec<(V2, f64)> = Vec::new();
    if has_play {
        let mut set: Vec<(V2, f64)> = play.feet.iter().map(|p| (*p, 0.7)).collect();
        for i in 0..THINGS.len() {
            let th = &THINGS[i];
            if (th.name.starts_with("fort") || th.name.starts_with("smaller fort")) && had.iter().zip(THINGS.iter()).all(|(h, t)| *h == 0 || t.zone != Zone::Splash)
                && play.at(keep.x, keep.y) > th.r + 0.4 {
                things::put(m, th, p3(keep.x, keep.y, -0.03), rng.range(0.0, TAU), &kit, rng);
                set.push((keep, th.r));
                had[i] += 1;
            }
        }
        if set.iter().all(|b| dist2(b.0, keep) > 0.01) {
            set.push((keep, 0.2));
        }
        let mut put = |r: f64, rng: &mut Rng| -> Option<V2> {
            let mut best: Option<(f64, V2)> = None;
            for _ in 0..400 {
                let q = p2(pc.x + rng.range(-pr, pr), pc.y + rng.range(-pr, pr));
                let mut room = play.at(q.x, q.y) - r;
                for (o, w) in set.iter() {
                    room = min(room, dist2(*o, q) - w - r);
                }
                if room > 0.0 && claim.free(p3(q.x, q.y, 2.0), r, 82) && claim.free(p3(q.x, q.y, 4.5), r, 82) && best.map_or(true, |b| room < b.0) {
                    best = Some((room, q));
                }
            }
            best.map(|b| {
                set.push((b.1, r + 0.9));
                b.1
            })
        };
        let deep = |q: V2| play.depth(q.x, q.y);
        let mut long = min(pr * 0.6, 10.5);
        while long > 6.0 {
            if let Some(q) = put(long * 0.5 + 0.3, rng) {
                harbour::ship(m, q, rng.range(0.0, TAU), deep(q), long, Mat::DarkTimber, strong[(turn + 1) % 7], rng);
                things.push(format!("a ship {:.0} m long in the play pool", long));
                break;
            }
            long -= 0.6;
        }
        for _ in 0..2 {
            if let Some(q) = put(2.6, rng) {
                harbour::wave(m, q, rng.range(0.0, TAU), deep(q), rng);
                things.push("a wave to climb".to_string());
            }
        }
        for _ in 0..2 {
            if let Some(q) = put(1.8, rng) {
                harbour::bucket(m, q, rng.range(0.0, TAU), deep(q), rng);
                things.push("a tipping bucket".to_string());
            }
        }
        for i in 0..9 {
            if let Some(q) = put(0.7, rng) {
                harbour::jet(m, q, rng.range(0.0, TAU), deep(q), strong[i % 6], rng);
            }
        }
        wet = set;
    }
    if has_play {
        let mut set: Vec<(V2, f64)> = play.feet.iter().map(|p| (*p, 0.3)).collect();
        set.extend(wet.iter().copied());
        for k in 0..1500 {
            let Some(i) = pick(Zone::Splash, &had, k, 1500, rng) else { break };
            let th = &THINGS[i];
            let q = p2(pc.x + rng.range(-pr, pr) * 1.1, pc.y + rng.range(-pr, pr) * 1.1);
            if play.at(q.x, q.y) < th.r + 0.6 || set.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 0.45) || !air_over(q, 0.0, th.r, th.high, &claim) {
                continue;
            }
            things::put(m, th, p3(q.x, q.y, -0.03), rng.range(0.0, TAU), &kit, rng);
            set.push((q, th.r));
            had[i] += 1;
        }
    }
    // Splash pads: a soft floor in bright rings with no standing water on it,
    // where the smallest play under things that spray. They lie wherever the
    // deck is open enough, and a mast may stand in one.
    let legs: Vec<(V2, f64)> = masts.list.iter().map(|p| (p.at, 0.75)).collect();
    let mut pads: Vec<(V2, f64)> = Vec::new();
    for _ in 0..2 + (2.0 * size) as usize {
        let mut best = (0.0, 0.0, p2(0.0, 0.0));
        let widest = rng.range(5.0, 9.5);
        for _ in 0..1600 {
            let q = p2(rng.range(-l2 - a, l2 + 8.0), rng.range(-a, a));
            let mut r = min(min(-garden(q.x, q.y) - 1.4 - river_w, -lagoon(q.x, q.y) - rings), min(s.inside(q.x, q.y) - s.h.deep - 2.0, min(-landing(q.x, q.y), -played(q.x, q.y)))) - 2.6;
            if q.y < -a * 0.8 && abs(q.x) < wide / 2.0 + 2.0 {
                r = min(r, s.inside(q.x, q.y) - 9.0);
            }
            for o in ways.iter() {
                r = min(r, dist2(*o, q) - 5.0);
            }
            for t in plan.iter() {
                r = min(r, dist2(t.0, q) - 9.0);
            }
            for o in squares.iter() {
                r = min(r, dist2(*o, q) - 7.0);
            }
            for b in busy.iter().chain(pads.iter()) {
                r = min(r, dist2(b.0, q) - b.1 - 2.0);
            }
            // Few masts in it is better than many.
            let r = min(r, widest);
            let worth = r - 0.35 * legs.iter().filter(|f| dist2(f.0, q) < r).count() as f64;
            if r > 4.2 && worth > best.0 {
                best = (worth, r, q);
            }
        }
        let (_, r, q) = best;
        if r <= 0.0 {
            break;
        }
        pads.push((q, r));
        let (n1, n2, t1, t2) = (2.0 + rng.below(3) as f64, 3.0 + rng.below(4) as f64, rng.range(0.0, TAU), rng.range(0.0, TAU));
        let edge = |t: f64, k: f64| {
            let d = r * k * (0.90 + 0.06 * sin(n1 * t + t1) + 0.04 * sin(n2 * t + t2));
            (q.x + d * cos(t), q.y + d * sin(t))
        };
        m.el(Kind::Ornament, "splash pad");
        let first = rng.below(7);
        let bands = 3 + rng.below(3);
        for b in 0..bands {
            let (o, i) = (1.0 - b as f64 / bands as f64, 1.0 - (b as f64 + 1.0) / bands as f64);
            let mut g: Vec<Vec<V3>> = Vec::new();
            for (k, z) in [(o, if b == 0 { 0.004 } else { 0.03 }), (i, 0.03)] {
                g.push((0..48).map(|j| {
                    let e = edge(j as f64 / 48.0 * TAU, k);
                    p3(e.0, e.1, z)
                }).collect());
            }
            m.grid(if b % 2 == 1 { Mat::ShellWhite } else { strong[(first + b) % 7] }, &g, true, 1);
        }
        let mut set: Vec<(V2, f64)> = legs.iter().filter(|f| dist2(f.0, q) < r + 1.0).copied().collect();
        for k in 0..500 {
            let Some(i) = pick(Zone::Splash, &had, k, 500, rng) else { break };
            let th = &THINGS[i];
            let (t, d) = (rng.range(0.0, TAU), max(r * 0.9 - th.r, 0.0) * root(rng.unit()));
            let at = p2(q.x + d * cos(t), q.y + d * sin(t));
            if th.r > r * 0.8 || set.iter().any(|b| dist2(b.0, at) < b.1 + th.r + 0.5) || !air_over(at, 0.0, th.r, th.high, &claim) {
                continue;
            }
            things::put(m, th, p3(at.x, at.y, 0.03), rng.range(0.0, TAU), &kit, rng);
            set.push((at, th.r));
            had[i] += 1;
        }
        busy.push((q, r));
    }
    m.fact("Splash pads", format!("{} on the deck, with no standing water: {}", pads.len(), pads.iter().map(|p| format!("{:.0} m across", p.1 * 2.0)).collect::<Vec<_>>().join(", ")));
    // Where the masts stand close, the ground is planted and nobody walks
    // there: the way goes round every bed, 1.8 m wide at the least.
    let mut bare_feet: Vec<V2> = masts.list.iter().map(|p| p.at).filter(|p| played(p.x, p.y) < -1.0 && landing(p.x, p.y) < -0.5 && pads.iter().all(|b| dist2(b.0, *p) > b.1 + 0.5)).collect();
    let (mut beds, mut hidden) = (0, 0);
    let kerb = rng.below(4);
    for _ in 0..(110.0 * size) as usize + 30 {
        if bare_feet.is_empty() {
            break;
        }
        let mut best = (0.0, 0.0, p2(0.0, 0.0));
        for _ in 0..260 {
            let f = bare_feet[rng.below(bare_feet.len())];
            let r = rng.range(1.4, 5.4);
            let q = p2(f.x + rng.range(-0.6, 0.6) * r, f.y + rng.range(-0.6, 0.6) * r);
            let mut room = min(min(-garden(q.x, q.y) - 1.4 - river_w, -lagoon(q.x, q.y) - rings), min(s.inside(q.x, q.y) - s.h.deep - 1.5, min(-landing(q.x, q.y), -played(q.x, q.y)))) - 2.2;
            if q.y < -a * 0.8 && abs(q.x) < wide / 2.0 + 2.0 {
                room = min(room, s.inside(q.x, q.y) - 9.0);
            }
            if room < r || ways.iter().any(|o| dist2(*o, q) < r + 4.6) || plan.iter().any(|t| dist2(t.0, q) < r + 9.0) || squares.iter().any(|o| dist2(*o, q) < r + 6.6) || busy.iter().any(|b| dist2(b.0, q) < b.1 + r + 1.8) {
                continue;
            }
            // A mast stands well inside the kerb or well outside it.
            let mut n = 0.0;
            for p in masts.list.iter() {
                let d = dist2(p.at, q);
                if d < r * 0.84 - 0.75 {
                    n += 1.0;
                } else if d < r + 0.7 {
                    n = -1.0e6;
                }
            }
            let worth = n - 0.045 * r * r;
            if n > 0.5 && worth > best.0 && claim.free(p3(q.x, q.y, 1.1), 0.5, 60) {
                best = (worth, r, q);
            }
        }
        let (_, r, q) = best;
        if r <= 0.0 {
            continue;
        }
        let inside: Vec<V2> = masts.list.iter().map(|p| p.at).filter(|p| dist2(*p, q) < r).collect();
        let air = |p: V2, wide: f64, high: f64| {
            let mut z = 0.9;
            while z < high {
                if !claim.free(p3(p.x, p.y, z), min(wide, 0.5 + z * 0.3), 80) {
                    return false;
                }
                z += 0.8;
            }
            claim.free(p3(p.x, p.y, high), wide, 80)
        };
        things::bed(m, q, r, if rng.chance(0.75) { kerb } else { rng.below(4) }, &inside, &kit, &air, rng);
        hidden += inside.len();
        beds += 1;
        busy.push((q, r));
        bare_feet.retain(|p| dist2(*p, q) > r);
    }
    // A mast that stands alone where people walk wears a soft sleeve.
    m.el(Kind::Ornament, "soft sleeve on a mast");
    for p in masts.list.iter() {
        if bare_feet.iter().any(|f| dist2(*f, p.at) < 0.01) || played(p.at.x, p.at.y) > 0.0 || pads.iter().any(|b| dist2(b.0, p.at) < b.1) {
            let (w, from) = (p.dia * 0.5 + 0.05, max(p.foot, 0.0));
            for k in 0..5 {
                let z = from + 0.06 + 0.42 * k as f64;
                m.drum(if k % 2 == 0 { kit[0] } else { Mat::ShellWhite }, p.at.x, p.at.y, w, z, z + 0.42, 16);
            }
        }
    }
    m.fact("Beds round the masts", format!("{} beds of green round {} masts, {} masts stand alone in a soft sleeve", beds, hidden, bare_feet.len()));
    // The wide deck: green beds, huts, tables and seats, with room to walk
    // between them all.
    let mut set: Vec<(V2, f64)> = busy.clone();
    let (mut huts, mut green) = (0, 0);
    let mut big = vec!["carousel", "stage", "little wheel", "machine to surf on", "wall to climb over a pool", "ropes from post to post", "bumping boats", "flying chairs", "ship that swings", "trampolines in the floor", "small golf with a windmill"];
    for i in 0..big.len() {
        let j = rng.below(big.len());
        big.swap(i, j);
    }
    for (q, name) in squares.iter().zip(big.iter()) {
        for i in 0..THINGS.len() {
            if THINGS[i].name == *name && landing(q.x, q.y) < -6.0 {
                things::put(m, &THINGS[i], p3(q.x, q.y, 0.0), angle(c1.y - q.y, c1.x - q.x) + PI * 0.5, &kit, rng);
                set.push((*q, THINGS[i].r));
                had[i] += 1;
            }
        }
    }
    let mut rest = 0;
    for k in 0..6000 {
        let q = p2(rng.range(-l2 - a, l2 + 8.0), rng.range(-a, a));
        let r = if huts < 7 && k % 5 == 0 { 3.6 } else { rng.range(1.7, 4.6) };
        let free = min(min(-garden(q.x, q.y) - 1.4 - river_w, -lagoon(q.x, q.y) - rings), min(s.inside(q.x, q.y) - s.h.deep - 1.5, min(-landing(q.x, q.y), -played(q.x, q.y)))) - 2.6;
        if free < r || ways.iter().any(|o| dist2(*o, q) < r + 5.0) || (q.y < -a * 0.8 && abs(q.x) < wide / 2.0 + 2.0 && s.inside(q.x, q.y) < 9.0 + r) {
            continue;
        }
        if set.iter().any(|b| dist2(b.0, q) < b.1 + r + 1.7) || plan.iter().any(|t| dist2(t.0, q) < r + 9.0) {
            continue;
        }
        let mut clear = true;
        for z in [0.5, 1.5, 2.5, 3.5, 4.5] {
            clear = clear && claim.free(p3(q.x, q.y, z), r + 0.5, 85);
        }
        if !clear {
            continue;
        }
        let mut air = 4.5;
        while air < 12.0 && claim.free(p3(q.x, q.y, air + 1.0), r + 0.5, 85) {
            air += 1.0;
        }
        set.push((q, r));
        if huts < 7 && k % 5 == 0 && air > 6.5 {
            slides::hut(m, q, 2.5, 0.0, rng);
            huts += 1;
        } else if r > 2.6 && rest * 2 < green + 2 {
            // Sun beds in a ring under one shade, heads to the middle.
            slides::shade(m, q.x, q.y, 0.0, rng);
            // As many as lie side by side where they are closest, at the heads.
            let near = r - 0.1 - 2.04;
            let n = min(((r - 0.2) * 2.3).floor(), (PI / angle(0.50, near)).floor()) as usize;
            for i in 0..n {
                let t = (i as f64 + 0.5) / n as f64 * TAU + fg;
                // Feet outward: the bed runs from its foot to its head.
                let (o, e) = (p2(cos(t), sin(t)), p2(-sin(t), cos(t)));
                let at = p2(q.x + o.x * (r - 0.1) - e.x * 0.36, q.y + o.y * (r - 0.1) - e.y * 0.36);
                slides::sun_bed(m, at.x, at.y, 0.0, t + PI * 0.5, rng);
            }
            rest += 1;
        } else if air > 5.5 && (green < 22 || rng.chance(0.5)) {
            slides::oasis(m, q, r, 0.0, min(air - 1.8, 8.5), rng);
            green += 1;
        } else {
            // Tables in a ring, with a chair's depth and a way between them.
            let d = r - 1.1;
            let n = if d < 1.25 { 1 } else { (PI / angle(1.25, root(max(d * d - 1.5625, 0.01)))).floor() as usize };
            for i in 0..n {
                let t = i as f64 / n as f64 * TAU + fg;
                let d = if n == 1 { 0.0 } else { d };
                things::cafe_table(m, p2(q.x + d * cos(t), q.y + d * sin(t)), &kit, rng);
            }
        }
    }
    // And everything else a day at the water needs, down to the bins, with
    // 1.6 m left round each to walk past.
    for k in 0..9000 {
        let Some(i) = pick(Zone::Deck, &had, k, 9000, rng) else { break };
        let th = &THINGS[i];
        let q = p2(rng.range(-l2 - a, l2 + 8.0), rng.range(-a, a));
        let free = min(min(-garden(q.x, q.y) - 1.4 - river_w, -lagoon(q.x, q.y) - rings), min(s.inside(q.x, q.y) - s.h.deep - 1.5, min(-landing(q.x, q.y), -played(q.x, q.y)))) - 1.8;
        if free < th.r || ways.iter().any(|o| dist2(*o, q) < th.r + 4.0) || (q.y < -a * 0.8 && abs(q.x) < wide / 2.0 + 2.0 && s.inside(q.x, q.y) < 9.0 + th.r) {
            continue;
        }
        if set.iter().any(|b| dist2(b.0, q) < b.1 + th.r + 1.6) || plan.iter().any(|t| dist2(t.0, q) < th.r + 8.0) || !air_over(q, 0.0, th.r + 0.2, max(th.high, 2.4), &claim) {
            continue;
        }
        // Its face to the water.
        let head = angle(c1.y - q.y, c1.x - q.x) + PI * 0.5;
        things::put(m, th, p3(q.x, q.y, 0.0), head + rng.range(-0.3, 0.3), &kit, rng);
        set.push((q, th.r));
        had[i] += 1;
    }
    // What is painted and laid on the deck. From every landing a line of dots
    // in the slide's own colour leads back to the foot of its stair, and in
    // the open places lie round pictures in mosaic.
    let bare = |q: V2, r: f64| -garden(q.x, q.y) - 1.4 - river_w > r && -lagoon(q.x, q.y) - rings > r && s.inside(q.x, q.y) - s.h.deep - 1.0 > r
        && landing(q.x, q.y) < -r && played(q.x, q.y) < -r - 0.3;
    m.el(Kind::Ornament, "painted way back to the stair");
    let mut dots = 0;
    for (i, (r, e)) in rides.iter().zip(exits.iter()).enumerate() {
        let from = p2(r.at[0].x, r.at[0].y);
        let home = plan.iter().fold(plan[0].0, |b, t| if dist2(t.0, from) < dist2(b, from) { t.0 } else { b });
        let d = dist2(home, e.step_out);
        let (ux, uy) = ((home.x - e.step_out.x) / max(d, 1e-6), (home.y - e.step_out.y) / max(d, 1e-6));
        let bow = rng.range(-0.16, 0.16) * d;
        let n = (d / 0.8) as usize;
        for k in 1..n {
            let t = k as f64 / n as f64;
            let w = bow * sin(PI * t);
            let q = p2(e.step_out.x + ux * d * t - uy * w, e.step_out.y + uy * d * t + ux * w);
            if d - d * t < 5.5 || !bare(q, 0.2) || set.iter().any(|b| dist2(b.0, q) < b.1 + 0.2) {
                continue;
            }
            m.drum(strong[i % 7], q.x, q.y, 0.17, -0.01, 0.014, 10);
            dots += 1;
        }
    }
    let mut pictures = 0;
    for _ in 0..1500 {
        if pictures >= 26 {
            break;
        }
        let r = rng.range(1.7, 3.6);
        let q = p2(rng.range(-l2 - a, l2 + 8.0), rng.range(-a, a));
        if !bare(q, r + 0.4) || set.iter().any(|b| dist2(b.0, q) < b.1 + r + 0.3) || plan.iter().any(|t| dist2(t.0, q) < r + 6.0) || !claim.apart(p3(q.x, q.y, 0.5), r, 84) {
            continue;
        }
        set.push((q, r));
        m.el(Kind::Ornament, "mosaic in the deck");
        let (one, two, three) = (strong[rng.below(7)], strong[rng.below(7)], [Mat::ShellWhite, Mat::Aqua, Mat::Citrus][rng.below(3)]);
        m.drum(one, q.x, q.y, r, -0.01, 0.010, 40);
        m.drum(Mat::ShellWhite, q.x, q.y, r * 0.92, -0.01, 0.014, 40);
        // A star of so many arms: a sun, a starfish, a compass or a flower.
        let arms = [5, 6, 8, 12, 16][rng.below(5)];
        let (deep, twist, turn0) = (rng.range(0.28, 0.62), rng.range(-0.5, 0.5), rng.range(0.0, TAU));
        let at = |t: f64, d: f64, z: f64| p3(q.x + d * cos(t), q.y + d * sin(t), z);
        for (big, mat, z, shift) in [(0.86, two, 0.018, 0.0), (0.56, three, 0.022, 0.5), (0.30, one, 0.026, 0.0)] {
            for j in 0..arms {
                let t = turn0 + (j as f64 + shift) / arms as f64 * TAU;
                let h = PI / arms as f64;
                let tip = at(t + twist * h, r * big, z);
                m.tri(mat, at(0.0, 0.0, z), at(t - h, r * big * deep, z), tip);
                m.tri(mat, at(0.0, 0.0, z), tip, at(t + h, r * big * deep, z));
            }
        }
        pictures += 1;
    }
    m.close();
    m.fact("Laid in the deck", format!("{} dots that lead from the landings back to the stairs, {} mosaics", dots, pictures));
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
    m.check("slide.built", rides.len() as f64, 6.0, false);
    m.check("slide.held", unheld as f64, 0.0, true);
    m.check("pool.slope", 1.0 / 13.0, 0.0833, true);
    m.check("stair.riser", drop, 0.178, true);
    let (mut fast, mut hard) = (0.0, 0.0);
    for r in rides.iter() {
        fast = max(fast, r.heavy.top);
        hard = max(hard, r.heavy.peak);
    }
    if !rides.is_empty() {
        m.check("slide.speed", fast, 18.0, true);
        m.check("slide.force", hard, 2.6, true);
        let gap = flume::clearances(&rides, &masts);
        m.check("slide.clear", gap, 0.60, false);
        m.fact("Clearance", format!("the nearest two slides, or a slide and a mast, come is {:.2} m", gap));
    }
    let long = rides.iter().fold(0.0, |v, r| v + r.long());
    flume::say_rides(m, &rides, &exits);
    if outdoors {
        m.fact("Park", format!("{:.0} m long and {:.0} m wide under the open sky; {:.0} m2 of ground, {:.0} m2 of it water; room for {:.0} people",
            2.0 * (l2 + a), 2.0 * a, ground[0], ground[1], people));
    } else {
        m.fact("Hall", format!("{:.0} m long, {:.0} m wide and {:.0} m high under {} arches and {} ribs; {:.0} m2 of floor, {:.0} m2 of it water; room for {:.0} people",
        2.0 * (l2 + a), 2.0 * a, f, bays + 1, 2 * (ribs - 1), ground[0], ground[1], people));
        m.fact("Frame", s.h.sums.clone());
    }
    m.fact("Slides", format!("{} slides of {} kinds from three towers ({}), {:.0} m of slide in all, {} masts, the largest {:.0} mm across with {:.0} kN on a pad of {:.1} m. {} lines tried, thrown away: {}",
        rides.len(), count.iter().filter(|c| **c > 0).count(), said.join("; "), long, props, fat * 1000.0, worst, pad, tried,
        (0..14).filter(|i| lost[*i] > 0).map(|i| format!("{} {}", lost[i], flume::why(i))).collect::<Vec<_>>().join(", ")));
    let loops: usize = rides.iter().map(|r| r.loops).sum();
    let shapes = |f: crate::weave::Form| rides.iter().map(|r| r.big.iter().filter(|b| b.form == f).count()).sum::<usize>();
    m.fact("Stuck", format!("{} lines found no place for their masts; {}", unheld_lines, stuck.join(", ")));
    m.fact("Shapes", format!("{} loops, {} cones, {} bowls, {} wave walls, {} wide troughs; {} times one slide passes over or under another; {} slides are bundles of lanes side by side; {} slides join another and end in its water",
        loops, shapes(crate::weave::Form::Cone), shapes(crate::weave::Form::Bowl), shapes(crate::weave::Form::Wall), shapes(crate::weave::Form::Pipe),
        rides.iter().map(|r| r.passes).sum::<usize>(), rides.iter().filter(|r| r.lanes > 1).count(), joined));
    m.fact("Lagoon", format!("{:.0} m2 against a painted sky, its floor 1 in 13 down to 1.35 m, an island with a bridge, {} terraces of 15 cm, {} beds, {} palms and bushes, {} lifeguards who see {:.0} percent of the water within 18 m",
        ground[2], tiers, beds, plants, chairs, 100.0 * (1.0 - unseen.len() as f64 / max(all as f64, 1.0))));
    m.fact("In the water", things.join(", "));
    let _ = beam_for;
    m.fact("Daylight", "1".to_string());

    // ---- where to look from ------------------------------------------------
    m.fact("Lookout", format!("{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}", peak.1.x + peak.2 / 2.0 + 0.2, peak.1.y + 3.6, peak.0 + 2.1, c2.x + 14.0, 0.0, 2.0));
    let stand = |m: &mut Model, name: &str, p: V2, to: V2| {
        let head = angle(to.y - p.y, to.x - p.x) * 180.0 / PI - 90.0;
        m.fact(name, format!("{:.2} {:.2} {:.2} {:.1}", p.x, p.y, floor(p.x, p.y) + 1.65, head));
    };
    stand(m, "Beach", eyes[0], c1);
    stand(m, "Slide deck", eyes[1], p2(far, 0.0));
    stand(m, "Shore", eyes[2], p2(-l2, a * 0.2));
    stand(m, "Side", p2(-l2 - a * 0.1, a * 0.32), p2(-l2 * 0.4, -a * 0.4));
    if has_play {
        stand(m, "Play", by_pool, pc);
    }
    let kindsof = had.iter().filter(|h| **h > 0).count();
    m.fact("Things", format!("{} things of {} kinds out of {}; not here for want of room: {}", had.iter().sum::<usize>(), kindsof, THINGS.len(),
        THINGS.iter().zip(had.iter()).filter(|(_, h)| **h == 0).map(|(t, _)| t.name).collect::<Vec<_>>().join(", ")));
    m.fact("On the deck", format!("{} huts, {} green beds, {} rings of sun beds", huts, green, rest));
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
