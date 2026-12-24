//! Interiors: a plan with an edge, floors that ring it, a wall, a roof, light,
//! a use and something to look at, each made by itself and all free to
//! combine. The visitor stands inside.

use crate::furnish::{car, soft};
use crate::grammar::{Grammar, Move};
use crate::kit::along;
use crate::math::*;
use crate::model::*;
use crate::shell::{bush, cable, pipe, Shell};

const SPACES: &[Move] = &[
    ("nave", "Long nave", 0), ("rotunda", "Rotunda with a spiral ramp", 2), ("atrium", "Galleried atrium", 1), ("leaning-floors", "Leaning terraces", 2),
    ("canyon-hall", "Canyon of curved floors", 2), ("eye", "Eye of flowing steps", 2), ("vineyard", "Concert hall of terraces", 2), ("column-forest", "Forest of columns", 1),
    ("round-room", "Round room", 0), ("flowing", "Floor that turns into wall", 2), ("grotto", "Cavern", 1), ("salon", "Living space", 0),
    ("sunken", "Sunken lounge", 1), ("aisles", "Nave with aisles", 1), ("arcades", "Crossing arches", 1), ("oval-room", "Long oval", 0),
];
const ROOFS: &[Move] = &[
    ("glass-net", "Net of glass triangles", 1), ("glulam", "Vault of timber ribs", 1), ("waffle", "Coffered slab", 0), ("cycloids", "Vaults with a slot of light", 1),
    ("funnels", "Columns that flare into the roof", 2), ("lilies", "Lily pad columns", 2), ("vortex", "Glass that dips to an eye", 2), ("fold-roof", "Folded plates", 1),
    ("bamboo-waves", "Waves of slats", 2), ("north-lights", "North lights", 0), ("filigree", "Dome of woven stars", 2), ("spine-light", "Ribs up to a line of light", 2),
    ("crown-ribs", "Crown of ribs and coloured glass", 2), ("star-vaults", "Vaults of stars", 2), ("copper-disc", "Copper disc in a ring of light", 2), ("joists", "Timber beams", 0),
    ("eyelids", "Slanted eyes of light", 1), ("lobes", "Four shells and the light between", 2), ("rock-roof", "Rough rock", 1), ("pointed", "Pointed vaults", 1),
    ("plain-ceiling", "Plain ceiling with a cove", 0), ("hex-dome", "Dome of hexagons", 2), ("tents", "Steep shells from the ground", 2), ("portals", "Ribs that carry the light", 2),
    ("glass-grid", "Square glass grid", 0),
];
const WALLS: &[Move] = &[
    ("cast-wall", "Cast concrete", 0), ("window-wall", "Glass wall", 0), ("slat-wall", "Timber slats", 0), ("shelf-wall", "Walls of books", 1),
    ("alabaster", "Thin stone in a deep grid", 1), ("arch-wall", "Arches", 1), ("circle-wall", "Great circles", 2), ("cross-wall", "Concrete with a cross of light", 1),
    ("lattice-wall", "Diagonal steel and glass", 1), ("rough-rock", "Rough rock", 1), ("tall-brick", "Tall brick piers", 1), ("white-wall", "White", 0),
    ("pierced", "Pierced screen", 1), ("coloured-glass", "Coloured glass", 2), ("living-wall", "Living wall", 1), ("ashlar", "Honed stone", 0),
    ("light-fins", "Fins with light between", 1), ("red-rock", "Painted cavern", 2), ("loft-brick", "Red brick and tall windows", 0),
];
const RIMS: &[Move] = &[
    ("white-rims", "White parapets", 0), ("glass-rims", "Glass edges", 0), ("oak-rims", "Oak parapets", 0), ("bronze-rims", "Bronze balusters", 0),
    ("green-rims", "Planted edges", 1), ("light-rims", "Dark edges with a line of light", 1),
];
const FLOORS: &[Move] = &[
    ("stone-floor", "Pale stone", 0), ("oak-floor", "Oak", 0), ("dark-floor", "Dark stone", 0), ("marble-floor", "Marble", 0),
    ("carpet", "Carpet", 0), ("water-floor", "Water at the edge", 1), ("flagstones", "Flagstones", 0), ("smooth-concrete", "Smooth concrete", 0),
];
const LIGHTS: &[Move] = &[
    ("daylight", "Daylight and small spots", 0), ("ring-lights", "Rings of light", 1), ("globes", "Globes", 0), ("light-lines", "Lines of light", 0),
    ("star-lights", "A thousand small lights", 1), ("cove-lights", "Light behind the edges", 0), ("lanterns", "Paper lanterns", 0), ("track-lights", "Tracks", 0),
];
const USES: &[Move] = &[
    ("library-use", "Library", 0), ("museum-use", "Museum", 0), ("concert-use", "Auditorium", 0), ("terminal-use", "Terminal", 0), ("lobby-use", "Lobby", 0),
    ("chapel-use", "Chapel", 0), ("lounge-use", "Lounge", 0), ("dining-use", "Restaurant", 0), ("office-use", "Workroom", 0), ("spa-use", "Baths", 0),
    ("garden-use", "Winter garden", 1), ("metro-use", "Metro platform", 0), ("cars-use", "Car museum", 0), ("home-use", "Home", 0), ("bare-use", "Left open", 0),
];
const HEARTS: &[Move] = &[
    ("clear-centre", "Nothing", 0), ("helix-stair", "Spiral stair", 1), ("escalators", "Escalators", 0), ("waterfall", "Falling water", 2),
    ("grove-trees", "Tall trees", 1), ("mobile", "Hanging cloud of leaves", 1), ("orb-room", "Great sphere", 2), ("mirror-cone", "Cone of mirrors", 2),
    ("book-tower", "Glass tower of books", 2), ("sky-bridges", "Bridges across", 1), ("fountain", "Pool with a sculpture", 0), ("tribune", "Steps to sit on", 1),
    ("inner-drum", "Stone drum", 1), ("glass-lifts", "Glass lifts", 0), ("wire-sphere", "Sphere of tubes", 1), ("hearth", "Hanging fire", 0), ("onyx-wall", "Free-standing wall of veined stone", 0),
    ("sail-walls", "Three curved walls like sails", 1),
];

pub const GRAMMAR: Grammar = Grammar {
    id: "interior", name: "Interior",
    families: &[("Space", SPACES), ("Roof", ROOFS), ("Wall", WALLS), ("Edges", RIMS), ("Floor", FLOORS), ("Light", LIGHTS), ("Use", USES), ("Centre", HEARTS)],
};

/// A point on the edge of the plan and the way out of the room there.
#[derive(Clone, Copy)]
struct Edge {
    p: V2,
    n: V2,
}

/// The room: a rectangle with round corners, which may be a circle.
struct Hall {
    a: f64,
    b: f64,
    c: f64,
    /// Where the roof starts, and how much it rises.
    h: f64,
    rise: f64,
    /// Floors that ring the room, their height and depth.
    n: usize,
    fl: f64,
    deep: f64,
    p: Vec<usize>,
    seed: u64,
    columns: Vec<V2>,
    /// Radius that the centrepiece keeps clear, and half the way through.
    keep: f64,
    way: f64,
    /// Where the visitor stands and looks; nothing is put in the way.
    eye: [f64; 7],
}

fn block(m: &mut Model, mat: Mat, f: &dyn Fn(f64, f64, f64) -> V3, u0: f64, u1: f64, z0: f64, z1: f64, d0: f64, d1: f64) {
    m.hexa(mat, [f(u0, z0, d1), f(u1, z0, d1), f(u1, z0, d0), f(u0, z0, d0), f(u0, z1, d1), f(u1, z1, d1), f(u1, z1, d0), f(u0, z1, d0)]);
}

fn pane(m: &mut Model, mat: Mat, f: &dyn Fn(f64, f64, f64) -> V3, u0: f64, u1: f64, z0: f64, z1: f64, d: f64) {
    m.quad(mat, f(u1, z0, d), f(u0, z0, d), f(u0, z1, d), f(u1, z1, d));
}

/// The line lifted by `z`.
fn raised(l: &Vec<V3>, z: f64) -> Vec<V3> {
    let mut v = Vec::new();
    for q in l.iter() {
        v.push(p3(q.x, q.y, q.z + z));
    }
    v
}

/// Fills a ring from its middle.
fn fan(m: &mut Model, mat: Mat, l: &Vec<V3>) {
    for i in 0..l.len() - 1 {
        m.tri(mat, p3(0.0, 0.0, l[i].z), l[i], l[i + 1]);
    }
}

fn count(l: f64, step: f64) -> usize {
    max(1.0, (l / step + 0.5).floor()) as usize
}

/// A flat square with a round hole, by its middle.
fn holed(m: &mut Model, mat: Mat, x: f64, y: f64, z: f64, half: f64, r: f64) {
    let n = 32;
    let at = |i: usize| -> (V3, V3) {
        let t = i as f64 / n as f64 * TAU;
        let (c, s) = (cos(t), sin(t));
        let k = half / max(if c < 0.0 { -c } else { c }, if s < 0.0 { -s } else { s });
        (p3(x + r * c, y + r * s, z), p3(x + k * c, y + k * s, z))
    };
    for i in 0..n {
        let ((a, b), (c, d)) = (at(i), at(i + 1));
        m.quad(mat, a, c, d, b);
    }
}

impl Hall {
    fn round(&self) -> bool {
        self.c > 1.0
    }
    /// The edge, `d` inside the wall, in bays of about `bay`. Every inset has
    /// the same number of points.
    fn edge(&self, d: f64, bay: f64) -> Vec<Edge> {
        let (a, b, c) = (self.a, self.b, self.c);
        let some = |l: f64| if l < 0.1 { 0 } else { max(1.0, ceil(l / bay)) as usize };
        let (nx, ny) = (some(2.0 * (a - c)), some(2.0 * (b - c)));
        let nc = if c < 1.0 { 1 } else { max(4.0, ceil(c * PI / 2.0 / bay)) as usize };
        let r = max(c - d, min(c, 0.05));
        let (x, y) = (max(a - d - r, 0.0), max(b - d - r, 0.0));
        let mut v = Vec::new();
        for k in 0..4 {
            let turn = (k as f64 - 1.0) * PI / 2.0;
            let (sx, sy) = ([1.0, 1.0, -1.0, -1.0][k], [-1.0, 1.0, 1.0, -1.0][k]);
            let n = if k % 2 == 0 { nx } else { ny };
            let out = p2(cos(turn), sin(turn));
            // The corner that this side starts from.
            let (fx, fy) = if k % 2 == 0 { (-sx * x, sy * y) } else { (sx * x, -sy * y) };
            for i in 0..n {
                let t = i as f64 / n as f64;
                v.push(Edge { p: p2(lerp(fx, sx * x, t) + out.x * r, lerp(fy, sy * y, t) + out.y * r), n: out });
            }
            for i in 0..nc {
                let q = turn + i as f64 / nc as f64 * PI / 2.0;
                let w = p2(cos(q), sin(q));
                v.push(Edge { p: p2(sx * x + w.x * r, sy * y + w.y * r), n: w });
            }
        }
        v
    }
    /// A closed line round the room, `d` inside the wall.
    fn ring(&self, d: f64, bay: f64, z: f64) -> Vec<V3> {
        let mut v = Vec::new();
        for e in self.edge(d, bay).iter() {
            v.push(p3(e.p.x, e.p.y, z));
        }
        v.push(v[0]);
        v
    }
    fn band(&self, m: &mut Model, mat: Mat, lo: &Vec<V3>, hi: &Vec<V3>) {
        let shut = len(sub(lo[0], lo[lo.len() - 1])) < 1e-6;
        m.grid(mat, &vec![lo.clone(), hi.clone()], shut, if self.round() || self.p[0] == 5 { 2 } else { 0 });
    }
    /// The height of the roof over a point.
    fn top(&self, x: f64, y: f64) -> f64 {
        let (a, b, h, r) = (self.a, self.b, self.h, self.rise);
        let u = limit(x / a, -1.0, 1.0);
        let saw = |v: f64, l: f64| v / l - (v / l).floor();
        h + match self.p[1] {
            1 => r * root(1.0 - u * u * 0.96),
            3 => {
                let n = count(2.0 * a, 7.0) as f64;
                let t = saw(x + a, 2.0 * a / n) * 2.0 - 1.0;
                r * root(1.0 - t * t)
            }
            7 => {
                let t = saw(y + b, self.fold());
                r * (if t < 0.5 { t * 2.0 } else { 2.0 - t * 2.0 })
            }
            8 => r * (0.5 - 0.5 * cos((x / a + 1.0) * PI * self.crests())) + r * 0.25 * sin(y / b * PI),
            9 => r * (1.0 - saw(y + b, self.fold())),
            17 => {
                let (p, q) = (if u < 0.0 { -u } else { u }, limit(if y < 0.0 { -y / b } else { y / b }, 0.0, 1.0));
                r * (0.15 + 0.6 * p * q + 0.45 * sin(p * PI) * sin(q * PI) + 0.35 * p * p)
            }
            19 => {
                let l = 2.0 * b / self.vaults() as f64;
                let tip = |t: f64| {
                    let q = ((if t < 0.0 { -t } else { t }) + 0.45) / 1.45;
                    root(1.0 - q * q) / 0.951
                };
                let v = saw(y + b, l) * 2.0 - 1.0;
                if self.p[0] == 13 {
                    // The nave stands between lower aisles.
                    let q = if u < 0.0 { -u } else { u };
                    if q > 0.52 { r * 0.45 * max(tip((q - 0.76) / 0.24), tip(v)) } else { r * max(tip(u / 0.52), tip(v)) }
                } else {
                    r * max(tip(u), tip(v))
                }
            }
            _ => 0.0,
        }
    }
    fn fold(&self) -> f64 {
        2.0 * self.b / count(2.0 * self.b, if self.p[1] == 9 { 6.0 } else { 3.4 }) as f64
    }
    /// Bays of a pointed vault.
    fn vaults(&self) -> usize {
        count(2.0 * self.b, if self.p[0] == 13 { limit(self.a * 0.75, 4.0, 9.0) } else { self.a * 0.9 })
    }
    fn crests(&self) -> f64 {
        max(1.0, (self.a / 9.0 + 0.5).floor())
    }
    /// How far floor `k` reaches in, past its shared depth, at a place round
    /// the edge.
    fn reach(&self, k: usize, t: f64, n: V2) -> f64 {
        let s = k as f64 / max(self.n as f64, 1.0);
        let ph = (self.seed % 97) as f64;
        match self.p[0] {
            3 => self.a * 0.62 * s * limit(-n.x, 0.0, 1.0),
            4 => self.a * (0.17 * (1.0 + sin(t * TAU * 2.0 + s * 2.6 + ph)) + 0.09 * (1.0 + sin(t * TAU * 5.0 - s * 1.7))),
            5 => {
                let swell = 0.05 * sin(t * TAU * 5.0 + s * 3.0 + ph) + 0.03 * sin(t * TAU * 11.0 - s * 5.0);
                self.a * max(0.0, 0.62 * (1.0 - sin(PI * (0.1 + s * 0.86))) + swell * (0.4 + s))
            }
            _ => 0.0,
        }
    }
    fn paint(&self) -> Mat {
        [Mat::Concrete, Mat::Whitewash, Mat::Oak, Mat::Whitewash, Mat::Granite, Mat::Concrete, Mat::Concrete, Mat::Concrete, Mat::Steel,
            Mat::Stone, Mat::Mudbrick, Mat::Whitewash, Mat::Whitewash, Mat::Whitewash, Mat::Whitewash, Mat::Limestone, Mat::Whitewash, Mat::RedPaint, Mat::Brick][self.p[2]]
    }
    fn ground(&self) -> Mat {
        [Mat::FloorStone, Mat::FloorWood, Mat::Slate, Mat::Marble, Mat::Rug, Mat::FloorStone, Mat::Stone, Mat::Concrete][self.p[4]]
    }
    /// Whether something of radius `r` can stand here.
    fn free(&self, x: f64, y: f64, r: f64) -> bool {
        let (u, v) = (if x < 0.0 { -x } else { x }, if y < 0.0 { -y } else { y });
        let c = max(self.c - 1.2, 0.0);
        let (dx, dy) = (max(u - (self.a - 1.2 - c), 0.0), max(v - (self.b - 1.2 - c), 0.0));
        if root(dx * dx + dy * dy) + r > c + 1e-6 && (dx > 0.0 || dy > 0.0) || u + r > self.a - 1.2 || v + r > self.b - 1.2 {
            return false;
        }
        if self.p[7] == 17 && x - r < -self.a * 0.4 {
            return false;
        }
        if u < self.way + r || root(x * x + y * y) < self.keep + r {
            return false;
        }
        // Clear ground in front of the visitor.
        let (ex, ey) = (x - self.eye[0], y - self.eye[1]);
        let (dx, dy) = (self.eye[3] - self.eye[0], self.eye[4] - self.eye[1]);
        let l = max(dist2(p2(dx, dy), p2(0.0, 0.0)), 0.1);
        let (on, off) = ((ex * dx + ey * dy) / l, (ex * dy - ey * dx) / l);
        if on > -1.5 && on < min(6.0, self.b * 0.5) && off * off < (1.2 + r * 0.5) * (1.2 + r * 0.5) || ex * ex + ey * ey < (r + 1.6) * (r + 1.6) {
            return false;
        }
        for q in self.columns.iter() {
            if dist2(*q, p2(x, y)) < r + 0.8 {
                return false;
            }
        }
        true
    }
    /// Places in rows where something `w` by `d` fits, up to `most`.
    fn places(&self, w: f64, d: f64, most: usize) -> Vec<V2> {
        let mut v = Vec::new();
        let (nx, ny) = (((self.a - self.way) / w) as usize, (2.0 * self.b / d) as usize);
        for j in 0..ny {
            for i in 0..nx {
                for s in [-1.0, 1.0] {
                    let q = p2(s * (self.way + (i as f64 + 0.5) * w), (j as f64 + 0.5 - ny as f64 / 2.0) * d);
                    if v.len() < most && self.free(q.x, q.y, min(w, d) * 0.5) {
                        v.push(q);
                    }
                }
            }
        }
        v
    }

    // The wall.

    fn wall(&self, m: &mut Model, z0: f64, z1: f64, rng: &mut Rng) {
        let kind = self.p[2];
        let h = z1 - z0;
        let bay = match kind {
            0 | 7 => 1.8,
            1 | 8 => 2.4,
            3 => 1.1,
            4 => 2.6,
            5 => min(6.4, h * 1.1),
            6 => limit(h * 1.02, 4.0, 24.0),
            9 | 17 => 0.8,
            10 => 3.0,
            12 | 13 => 1.2,
            16 => 1.3,
            18 => 2.3,
            _ => 2.0,
        };
        let e = self.edge(0.0, if self.round() { min(bay, max(1.2, self.c * 0.2)) } else { bay });
        // Clear glass on one side of rooms that look out.
        let open = [5, 9, 11, 12].contains(&self.p[0]);
        let n = e.len();
        for i in 0..n {
            let (p, q) = (e[i], e[(i + 1) % n]);
            let w = dist2(p.p, q.p);
            if w < 0.02 {
                continue;
            }
            let f = |u: f64, z: f64, d: f64| p3(lerp(p.p.x, q.p.x, u) - lerp(p.n.x, q.n.x, u) * d, lerp(p.p.y, q.p.y, u) - lerp(p.n.y, q.n.y, u) * d, z);
            if w < 0.3 {
                pane(m, self.paint(), &f, 0.0, 1.0, z0, z1, 0.0);
                continue;
            }
            let glass = open && p.n.x > 0.7;
            m.el(Kind::Wall, "wall");
            m.line(0, p.p, q.p, 0.3);
            self.panel(m, if glass { 1 } else { kind }, &f, w, z0, z1, p, i, rng);
        }
    }

    fn panel(&self, m: &mut Model, kind: usize, f: &dyn Fn(f64, f64, f64) -> V3, w: f64, z0: f64, z1: f64, e: Edge, i: usize, rng: &mut Rng) {
        let h = z1 - z0;
        match kind {
            0 => {
                pane(m, Mat::Concrete, f, 0.0, 1.0, z0, z1, 0.0);
                let rows = count(h, 0.9);
                let r = h / rows as f64;
                block(m, Mat::Slate, f, 0.0, 0.012 / w, z0, z1, 0.0, 0.004);
                for k in 0..rows {
                    let z = z0 + k as f64 * r;
                    block(m, Mat::Slate, f, 0.0, 1.0, z, z + 0.012, 0.0, 0.004);
                    if rows < 24 {
                        for (u, v) in [(0.25, 0.28), (0.75, 0.28), (0.25, 0.72), (0.75, 0.72)] {
                            pane(m, Mat::DarkMetal, f, u - 0.014 / w, u + 0.014 / w, z + v * r - 0.014, z + v * r + 0.014, 0.004);
                        }
                    }
                }
            }
            1 => {
                pane(m, Mat::Glass, f, 0.0, 1.0, z0, z1, -0.05);
                block(m, Mat::DarkMetal, f, 0.0, 0.07 / w, z0, z1, 0.0, 0.18);
                let rows = count(h, 3.0);
                for k in 0..rows + 1 {
                    let z = lerp(z0, z1 - 0.07, k as f64 / rows as f64);
                    block(m, Mat::DarkMetal, f, 0.0, 1.0, z, z + 0.07, 0.0, 0.1);
                }
            }
            2 => {
                pane(m, Mat::DarkTimber, f, 0.0, 1.0, z0, z1, 0.0);
                let k = count(w, 0.17);
                for j in 0..k {
                    m.tint = rng.range(-26.0, 26.0) as i8;
                    let u = (j as f64 + 0.25) / k as f64;
                    block(m, Mat::Oak, f, u, u + 0.09 / w, z0, z1, 0.0, 0.09);
                }
                m.tint = 0;
            }
            3 => self.books(m, f, w, z0, z1, 0.42, rng),
            4 => {
                let rows = count(h, w);
                for k in 0..rows {
                    let (a, b) = (z0 + h * k as f64 / rows as f64, z0 + h * (k + 1) as f64 / rows as f64);
                    let g = b - a;
                    m.tint = rng.range(-50.0, 30.0) as i8;
                    pane(m, if (i + k) % 5 == 0 { Mat::Marble } else { Mat::Limestone }, f, 0.0, 1.0, a, b, 0.0);
                    m.tint = 0;
                    // Tapered jambs round each thin stone.
                    let (o, s) = (0.42, 0.19);
                    let c = |u: f64, v: f64, d: f64| f(u, a + g * v, d);
                    for (p, q, r, t) in [
                        (c(0.0, 0.0, o), c(1.0, 0.0, o), c(1.0 - s, s, 0.02), c(s, s, 0.02)), (c(1.0, 0.0, o), c(1.0, 1.0, o), c(1.0 - s, 1.0 - s, 0.02), c(1.0 - s, s, 0.02)),
                        (c(1.0, 1.0, o), c(0.0, 1.0, o), c(s, 1.0 - s, 0.02), c(1.0 - s, 1.0 - s, 0.02)), (c(0.0, 1.0, o), c(0.0, 0.0, o), c(s, s, 0.02), c(s, 1.0 - s, 0.02)),
                    ] {
                        m.quad(Mat::Granite, p, q, r, t);
                    }
                }
            }
            5 => {
                // One arch, whose foot is thin and whose crown is near the top.
                let half = 0.5 - 0.35 / w;
                let crown = z1 - 0.7;
                let spring = max(z0 + 0.1, crown - w * half);
                let at = |t: f64| (0.5 - half * cos(t * PI), spring + (crown - spring) * sin(t * PI));
                for d in [0.0, 0.35] {
                    pane(m, Mat::Concrete, f, 0.0, 0.5 - half, z0, z1, d);
                    pane(m, Mat::Concrete, f, 0.5 + half, 1.0, z0, z1, d);
                    for k in 0..20 {
                        let ((u, a), (v, b)) = (at(k as f64 / 20.0), at((k + 1) as f64 / 20.0));
                        m.quad(Mat::Concrete, f(v, b, d), f(u, a, d), f(u, z1, d), f(v, z1, d));
                    }
                }
                for k in 0..20 {
                    let ((u, a), (v, b)) = (at(k as f64 / 20.0), at((k + 1) as f64 / 20.0));
                    m.quad(Mat::Concrete, f(u, a, 0.0), f(v, b, 0.0), f(v, b, 0.35), f(u, a, 0.35));
                    pane(m, Mat::Glass, f, u, v, z0, max(a, b), 0.12);
                }
                m.quad(Mat::Concrete, f(0.5 - half, z0, 0.0), f(0.5 - half, spring, 0.0), f(0.5 - half, spring, 0.35), f(0.5 - half, z0, 0.35));
                m.quad(Mat::Concrete, f(0.5 + half, z0, 0.0), f(0.5 + half, spring, 0.0), f(0.5 + half, spring, 0.35), f(0.5 + half, z0, 0.35));
                block(m, Mat::DarkMetal, f, 0.48, 0.52, z0, crown, 0.08, 0.14);
            }
            6 => {
                // A square of concrete with a circle cut out, and stacks behind.
                let rows = count(h, w);
                for k in 0..rows {
                    let (a, b) = (z0 + h * k as f64 / rows as f64, z0 + h * (k + 1) as f64 / rows as f64);
                    let mid = (a + b) / 2.0;
                    let r = min(w, b - a) * 0.46;
                    let at = |j: usize| -> ((f64, f64), (f64, f64)) {
                        let t = j as f64 / 48.0 * TAU;
                        let (c, s) = (cos(t), sin(t));
                        let g = 1.0 / max(if c < 0.0 { -c } else { c }, if s < 0.0 { -s } else { s });
                        ((0.5 + r * c / w, mid + r * s), (0.5 + 0.5 * g * c, mid + (b - a) / 2.0 * g * s))
                    };
                    for j in 0..48 {
                        let ((p, q), (s, t)) = (at(j), at(j + 1));
                        m.quad(Mat::Concrete, f(p.0, p.1, 0.4), f(q.0, q.1, 0.4), f(t.0, t.1, 0.4), f(s.0, s.1, 0.4));
                        m.quad(Mat::Concrete, f(p.0, p.1, 0.4), f(s.0, s.1, 0.4), f(s.0, s.1, -0.3), f(p.0, p.1, -0.3));
                    }
                    let fl = (b - a) / count(b - a, 3.4) as f64;
                    for j in 0..count(b - a, 3.4) {
                        let z = a + j as f64 * fl;
                        block(m, Mat::Oak, f, 0.0, 1.0, z - 0.2, z + 1.1, -0.9, -0.8);
                        block(m, Mat::Concrete, f, 0.0, 1.0, z - 0.2, z, -4.0, -0.9);
                        block(m, Mat::Lamp, f, 0.1, 0.9, z + fl - 0.26, z + fl - 0.22, -2.4, -2.3);
                        let g = |u: f64, z: f64, d: f64| f(u, z, d - 3.4);
                        self.books(m, &g, w, z, z + fl - 0.4, 0.42, rng);
                    }
                }
            }
            7 => {
                if e.n.y < 0.7 {
                    return self.panel(m, 0, f, w, z0, z1, e, i, rng);
                }
                // Only the far wall has the cross; one bay draws all of it.
                let x = f(0.0, z0, 0.0).x;
                let r = f(1.0, z0, 0.0).x;
                let (lo, hi) = (min(x, r), max(x, r));
                let (bar, s) = (z0 + h * 0.62, 0.1);
                for (u0, u1) in [(lo, min(hi, -s)), (max(lo, s), hi)] {
                    if u1 > u0 + 1e-6 {
                        m.cube(Mat::Concrete, u0, self.b - 0.3, z0, u1, self.b, bar - s);
                        m.cube(Mat::Concrete, u0, self.b - 0.3, bar + s, u1, self.b, z1);
                    }
                }
                m.cube(Mat::Lamp, lo, self.b + 0.02, bar - s, hi, self.b + 0.05, bar + s);
                m.cube(Mat::Lamp, max(lo, -s), self.b + 0.02, z0, min(hi, s), self.b + 0.05, z1);
            }
            8 => {
                pane(m, Mat::Glass, f, 0.0, 1.0, z0, z1, -0.05);
                let rows = count(h, w * 0.8);
                for k in 0..rows {
                    let (a, b) = (z0 + h * k as f64 / rows as f64, z0 + h * (k + 1) as f64 / rows as f64);
                    let (p, q) = if (i + k) % 2 == 0 { (0.0, 1.0) } else { (1.0, 0.0) };
                    m.bar(Mat::Steel, f(p, a, 0.06), f(q, b, 0.06), 0.2, 0.2);
                }
            }
            9 | 17 => {
                let rows = count(h, 0.8);
                let red = kind == 17;
                let at = |u: f64, k: usize| -> V3 {
                    let q = f(u, z0 + h * k as f64 / rows as f64, 0.0);
                    let (g, s) = (q.x + q.y * 0.7, self.seed);
                    let d = noise(g * 0.23, q.z * 0.3, s) * 1.1 + noise(g * 0.9, q.z * 1.1, s + 5) * 0.5 + noise(g * 2.9, q.z * 2.6, s + 9) * 0.16;
                    f(u, q.z, d)
                };
                for k in 0..rows {
                    let z = z0 + h * (k as f64 + 0.5) / rows as f64;
                    let q = f(0.5, z, 0.0);
                    m.tint = if red { rng.range(30.0, 127.0) } else { rng.range(-34.0, 30.0) } as i8;
                    // A forest stands along the foot of the painted cavern.
                    let wood = 1.0 + 3.4 * noise((q.x + q.y) * 0.8, 0.0, self.seed + 3);
                    let mat = if !red { Mat::Stone } else if z - z0 < wood { Mat::GlazedTile } else { Mat::RedPaint };
                    m.quad(mat, at(1.0, k), at(0.0, k), at(0.0, k + 1), at(1.0, k + 1));
                }
                m.tint = 0;
            }
            10 => {
                pane(m, Mat::Mudbrick, f, 0.0, 1.0, z0, z1, 0.0);
                for (u, d, t) in [(0.0, 0.7, 0.5), (0.0, 0.95, 0.24)] {
                    block(m, Mat::Mudbrick, f, u, u + t / w, z0, z1, 0.0, d);
                }
                let (a, b) = (z0 + h * 0.42, z1 - w * 0.5);
                pane(m, Mat::Glass, f, 0.36, 0.72, a, max(b, a + 0.5), 0.03);
                for u in [0.36, 0.54, 0.72] {
                    block(m, Mat::Mudbrick, f, u - 0.04, u + 0.04, a, max(b, a + 0.5), 0.0, 0.12);
                }
            }
            18 => {
                let (a, b) = (z0 + 0.8, z1 - max(0.35, h * 0.1));
                let (u, v) = (0.22, 0.78);
                for (p, q, s, t) in [(0.0, u, z0, z1), (v, 1.0, z0, z1), (u, v, z0, a), (u, v, b, z1)] {
                    block(m, Mat::Brick, f, p, q, s, t, -0.35, 0.0);
                }
                if i % 2 == 1 {
                    block(m, Mat::Brick, f, u, v, a, b, -0.35, -0.05);
                } else {
                    pane(m, Mat::Glass, f, u, v, a, b, -0.24);
                    let n = count(b - a, 0.6);
                    for k in 0..n + 1 {
                        let z = a + (b - a) * k as f64 / n as f64;
                        block(m, Mat::Whitewash, f, u, v, z - 0.02, z + 0.02, -0.26, -0.2);
                    }
                    for k in 0..4 {
                        let g = lerp(u, v, k as f64 / 3.0);
                        block(m, Mat::Whitewash, f, g - 0.012, g + 0.012, a, b, -0.27, -0.19);
                    }
                    block(m, Mat::Limestone, f, u - 0.02, v + 0.02, a - 0.08, a, -0.35, 0.06);
                }
            }
            12 => {
                pane(m, Mat::Glass, f, 0.0, 1.0, z0, z1, -0.05);
                let rows = count(h, w);
                for k in 0..rows {
                    let (a, g) = (z0 + h * k as f64 / rows as f64, h / rows as f64);
                    for (p, q, r, s) in [(0.0, 0.5, 0.5, 1.0), (0.5, 1.0, 1.0, 0.5), (1.0, 0.5, 0.5, 0.0), (0.5, 0.0, 0.0, 0.5), (0.0, 0.0, 1.0, 1.0), (1.0, 0.0, 0.0, 1.0)] {
                        m.bar(Mat::Whitewash, f(p, a + q * g, 0.05), f(r, a + s * g, 0.05), 0.1, 0.09);
                    }
                    block(m, Mat::Whitewash, f, 0.0, 1.0, a, a + 0.09, 0.0, 0.1);
                }
                block(m, Mat::Whitewash, f, 0.0, 0.09 / w, z0, z1, 0.0, 0.1);
            }
            13 => {
                let rows = count(h, w * 0.8);
                for k in 0..rows {
                    let (a, b) = (z0 + h * k as f64 / rows as f64, z0 + h * (k + 1) as f64 / rows as f64);
                    pane(m, self.stain(i as f64 * 0.35, k as f64 * 0.5), f, 0.04, 0.96, a + 0.04, b - 0.04, 0.0);
                    block(m, Mat::Whitewash, f, 0.0, 1.0, a, a + 0.06, 0.0, 0.12);
                }
                block(m, Mat::Whitewash, f, 0.0, 0.06 / w, z0, z1, 0.0, 0.2);
            }
            14 => {
                pane(m, Mat::Earth, f, 0.0, 1.0, z0, z1, 0.0);
                m.el(Kind::Tree, "living wall");
                let (nx, nz) = (count(w, 0.6), count(h, 0.6));
                for j in 0..nx * nz {
                    let (u, v) = (((j % nx) as f64 + rng.unit()) / nx as f64, ((j / nx) as f64 + rng.unit()) / nz as f64);
                    let q = f(u, z0 + v * h * 0.97, 0.05);
                    bush(m, q, rng.range(0.22, 0.5), rng);
                }
            }
            15 => {
                let rows = count(h, 0.75);
                for k in 0..rows {
                    let (a, b) = (z0 + h * k as f64 / rows as f64, z0 + h * (k + 1) as f64 / rows as f64);
                    let g = if k % 2 == 0 { 0.0 } else { 0.5 };
                    for (u0, u1) in [(0.0, g), (g, 1.0)] {
                        if u1 > u0 {
                            m.tint = rng.range(-22.0, 18.0) as i8;
                            block(m, Mat::Limestone, f, u0 + 0.004, u1 - 0.004, a + 0.006, b - 0.006, -0.1, 0.0);
                        }
                    }
                }
                m.tint = 0;
                pane(m, Mat::Stone, f, 0.0, 1.0, z0, z1, -0.02);
            }
            16 => {
                pane(m, Mat::Glass, f, 0.0, 1.0, z0, z1, -0.5);
                block(m, Mat::Whitewash, f, 0.0, 0.2 / w, z0, z1, -0.5, 0.5);
                block(m, Mat::Whitewash, f, 0.0, 1.0, z0, z0 + 0.3, -0.5, 0.1);
            }
            _ => {
                pane(m, Mat::Whitewash, f, 0.0, 1.0, z0 + 0.06, z1, 0.0);
                pane(m, Mat::DarkMetal, f, 0.0, 1.0, z0, z0 + 0.06, -0.02);
            }
        }
    }

    /// Waves of blue, green and white, as in glass that is cast in colour.
    fn stain(&self, u: f64, v: f64) -> Mat {
        let x = sin(u * 2.1 + v * 0.8) + 0.8 * sin(v * 2.3 - u * 1.3) + noise(u * 1.7, v * 1.9, self.seed);
        if x > 1.25 { Mat::SignBlue } else if x > 0.75 { Mat::GlazedTile } else if x > 0.45 { Mat::Water } else if x < -0.85 { Mat::Gold } else { Mat::Glass }
    }

    /// Shelves with books, over one bay.
    fn books(&self, m: &mut Model, f: &dyn Fn(f64, f64, f64) -> V3, w: f64, z0: f64, z1: f64, step: f64, rng: &mut Rng) {
        m.el(Kind::Furniture, "bookshelves");
        pane(m, Mat::Whitewash, f, 0.0, 1.0, z0, z1, 0.0);
        block(m, Mat::Whitewash, f, 0.0, 0.03 / w, z0, z1, 0.0, 0.32);
        let rows = count(z1 - z0, max(step, (z1 - z0) / 34.0));
        let g = (z1 - z0) / rows as f64;
        let cells = count(w, 1.1);
        for k in 0..rows {
            let z = z0 + k as f64 * g;
            block(m, Mat::Whitewash, f, 0.0, 1.0, z, z + 0.03, 0.0, 0.32);
            for c in 0..cells {
                let u = c as f64 / cells as f64;
                let (a, b) = (rng.range(0.42, 0.62), rng.range(0.55, 0.98));
                for (s, t) in [(0.02, a), (a + 0.004, b)] {
                    m.tint = rng.range(-100.0, 100.0) as i8;
                    let up = z + 0.03 + (g - 0.05) * rng.range(0.66, 0.94);
                    block(m, Mat::Books, f, u + s / cells as f64, u + t / cells as f64, z + 0.03, up, 0.02, 0.24);
                }
            }
        }
        m.tint = 0;
    }

    // Floors that ring the room.

    fn galleries(&self, m: &mut Model, rng: &mut Rng) {
        let bay = if self.round() { max(0.7, self.a / 40.0) } else { 2.0 };
        let o = self.edge(0.0, bay);
        let e = self.edge(self.deep, bay);
        let n = e.len();
        let ramp = self.p[0] == 1;
        let kind = self.p[3];
        let turns = if ramp { 1 } else { self.n };
        for k in 1..turns + 1 {
            m.storey = k as i32;
            let (mut inner, mut outer, mut back) = (Vec::new(), Vec::new(), Vec::new());
            for i in 0..if ramp { n * self.n + 1 } else { n + 1 } {
                let (a, b) = (o[i % n], e[i % n]);
                let z = if ramp { self.fl * i as f64 / n as f64 } else { self.fl * k as f64 };
                let g = self.reach(k, (i % n) as f64 / n as f64, b.n);
                inner.push(p3(b.p.x - b.n.x * g, b.p.y - b.n.y * g, z));
                back.push(p3(b.p.x - b.n.x * (g - 0.14), b.p.y - b.n.y * (g - 0.14), z));
                outer.push(p3(a.p.x, a.p.y, z));
            }
            m.el(Kind::Slab, "gallery floor");
            self.band(m, if self.p[4] == 5 { Mat::FloorStone } else { self.ground() }, &outer, &inner);
            self.band(m, if kind == 5 { Mat::DarkMetal } else if ramp { Mat::Concrete } else { Mat::Ceiling }, &raised(&outer, -0.42), &raised(&inner, -0.42));
            m.el(Kind::Railing, "gallery edge");
            if self.p[0] != 5 {
                m.check("guard.height", 1.1, 1.067, false);
            }
            let edge = if self.p[0] == 5 { 0 } else { kind };
            let (solid, low, high) = match edge {
                0 => (Mat::Whitewash, -0.42, if self.p[0] == 5 { 0.12 } else { 1.1 }),
                1 => (Mat::Whitewash, -0.42, 0.06),
                2 => (Mat::Oak, -0.42, 1.1),
                3 => (Mat::Bronze, -0.42, 0.06),
                4 => (Mat::Whitewash, -0.42, 1.1),
                _ => (Mat::DarkMetal, -0.42, 0.3),
            };
            self.band(m, solid, &raised(&inner, low), &raised(&inner, high));
            self.band(m, solid, &raised(&back, 0.0), &raised(&back, high));
            self.band(m, solid, &raised(&inner, high), &raised(&back, high));
            if self.p[0] == 5 {
                // A glass guard stands back from the edge of each step.
                m.check("guard.height", 1.1, 1.067, false);
                self.band(m, Mat::Glass, &raised(&back, 0.0), &raised(&back, 1.1));
            } else if kind == 1 || kind == 5 {
                self.band(m, Mat::Glass, &raised(&inner, if kind == 5 { 0.3 } else { 0.06 }), &raised(&inner, 1.06));
                self.band(m, Mat::Steel, &raised(&inner, 1.06), &raised(&inner, 1.1));
                self.band(m, Mat::Steel, &raised(&inner, 1.1), &raised(&back, 1.1));
            }
            if kind == 3 && self.p[0] != 5 {
                self.band(m, Mat::Bronze, &raised(&inner, 1.04), &raised(&inner, 1.1));
                self.band(m, Mat::Bronze, &raised(&inner, 1.1), &raised(&back, 1.1));
                for i in 0..inner.len() - 1 {
                    let l = len(sub(inner[i + 1], inner[i]));
                    let c = count(l, if self.n > 8 { 0.4 } else { 0.2 });
                    for j in 0..c {
                        let q = add(inner[i], mul(sub(inner[i + 1], inner[i]), j as f64 / c as f64));
                        m.limb(Mat::Bronze, q, p3(q.x, q.y, q.z + 1.06), 0.014, 0.014, 4);
                    }
                }
            }
            if kind == 5 || self.p[5] == 5 {
                m.el(Kind::Ornament, "line of light");
                let z = if kind == 5 { -0.12 } else { -0.36 };
                let mut lo = Vec::new();
                for i in 0..inner.len() {
                    let d = sub(inner[i], back[i]);
                    lo.push(add(inner[i], mul(d, 0.12)));
                }
                self.band(m, Mat::Lamp, &raised(&lo, z), &raised(&lo, z + if kind == 5 { 0.16 } else { 0.07 }));
            }
            if kind == 4 {
                m.el(Kind::Tree, "edge planting");
                for i in 0..inner.len() - 1 {
                    let c = count(len(sub(inner[i + 1], inner[i])), 0.7);
                    for j in 0..c {
                        let q = add(inner[i], mul(sub(inner[i + 1], inner[i]), (j as f64 + rng.unit() * 0.6) / c as f64));
                        bush(m, p3(q.x, q.y, q.z + rng.range(0.85, 1.1)), rng.range(0.25, 0.55), rng);
                    }
                }
            }
            if self.p[0] == 5 && k > 1 {
                // The steps carry shelves on their faces.
                m.el(Kind::Furniture, "bookshelves");
                for i in 0..inner.len() - 1 {
                    let (a, b) = (inner[i], inner[i + 1]);
                    let out = unit(sub(back[i], inner[i]));
                    let lift = |q: V3, z: f64| add(q, p3(out.x * 0.25, out.y * 0.25, z));
                    m.tint = rng.range(-90.0, 90.0) as i8;
                    let tall = rng.range(0.3, 0.62);
                    m.quad(Mat::Books, lift(a, -self.fl * 0.86), lift(b, -self.fl * 0.86), lift(b, -self.fl * (0.86 - tall)), lift(a, -self.fl * (0.86 - tall)));
                    m.tint = 0;
                    let deep = |q: V3, z: f64| add(q, p3(out.x * 0.5, out.y * 0.5, z));
                    m.quad(Mat::Whitewash, deep(a, -self.fl), deep(b, -self.fl), deep(b, 0.0), deep(a, 0.0));
                }
                m.tint = 0;
            }
        }
        m.storey = 0;
    }

    /// Doors, stairs outside the room, and the list of spaces.
    fn exits(&self, m: &mut Model, name: &str) {
        let (a, b) = (self.a, self.b);
        let load = [4.6, 2.8, 1.4, 9.3, 1.4, 1.4, 1.4, 1.4, 9.3, 4.6, 4.6, 1.4, 4.6, 18.6, 2.8][self.p[6]];
        m.storeys.push(Storey { level: 0.0, height: if self.n > 0 { self.fl } else { self.h } });
        m.storey = 0;
        let hall = m.space(name, -a, -b, a, b, self.h, load, false);
        if self.round() {
            m.spaces[hall].area = 4.0 * a * b - (4.0 - PI) * self.c * self.c;
        }
        let e = self.edge(0.0, 1.5);
        let faces = self.p[6] == 5 || self.p[2] == 7 || self.p[6] == 2;
        for (x, y) in [(0.0, -b), (a, -b * 0.5), (-a, -b * 0.5), (a, b * 0.5), (-a, b * 0.5), (0.0, b)] {
            if y > b * 0.9 && faces {
                continue;
            }
            let mut k = 0;
            for i in 0..e.len() {
                if dist2(e[i].p, p2(x, y)) < dist2(e[k].p, p2(x, y)) {
                    k = i;
                }
            }
            let (p, n) = (e[k].p, e[k].n);
            m.link(hall, OUTSIDE, p.x, p.y, 1.8);
            m.el(Kind::Door, "door");
            let t = p2(-n.y, n.x);
            let l = along(p2(p.x + t.x * 1.1 - n.x * 0.02, p.y + t.y * 1.1 - n.y * 0.02), p2(p.x - t.x * 1.1 - n.x * 0.02, p.y - t.y * 1.1 - n.y * 0.02));
            let d = if self.p[2] == 9 || self.p[2] == 17 { 1.4 } else { 0.55 };
            let mat = if self.p[2] == 11 || self.p[2] == 16 { Mat::Whitewash } else { Mat::DarkMetal };
            m.block(mat, &l, 0.0, 0.14, -d, d, 0.0, 2.6);
            m.block(mat, &l, l.l - 0.14, l.l, -d, d, 0.0, 2.6);
            m.block(mat, &l, 0.0, l.l, -d, d, 2.45, 2.6);
            m.block(Mat::DoorWood, &l, 0.14, l.l * 0.5 - 0.01, -d + 0.1, -d + 0.15, 0.02, 2.45);
            m.block(Mat::DoorWood, &l, l.l * 0.5 + 0.01, l.l - 0.14, -d + 0.1, -d + 0.15, 0.02, 2.45);
            m.block(Mat::DoorWood, &l, 0.14, l.l - 0.14, d - 0.15, d - 0.1, 0.02, 2.45);
            m.block(Mat::Chrome, &l, l.l * 0.5 - 0.1, l.l * 0.5 - 0.06, d - 0.1, d - 0.05, 0.9, 1.3);
            m.block(Mat::Chrome, &l, l.l * 0.5 + 0.06, l.l * 0.5 + 0.1, d - 0.1, d - 0.05, 0.9, 1.3);
        }
        let ends = if self.p[0] == 1 { 1 } else { 2 };
        // The landings of each flight, so that the one above can be joined
        // to it and every gallery has a way down to the hall and out.
        let mut below: Vec<usize> = Vec::new();
        for k in 1..self.n + 1 {
            m.storey = k as i32;
            m.storeys.push(Storey { level: k as f64 * self.fl, height: self.fl });
            let g = m.space(&format!("Gallery {}", k), -a, -b, a, b, self.fl - 0.42, 9.3, false);
            let d = self.deep;
            m.spaces[g].area = 4.0 * a * b - 4.0 * (a - d) * (b - d);
            let mut here: Vec<usize> = Vec::new();
            for end in 0..ends {
                for side in 0..2 {
                    m.place(0.0, 0.0, 0.0, if end == 0 { PI } else { 0.0 });
                    let x = if side == 0 { -3.0 } else { 0.5 };
                    let y = b + 0.8;
                    let dep = m.exit_stair(x, y, (k - 1) as f64 * self.fl, self.fl, 1.15, k == 1);
                    let s = m.space("Exit stair", x, y, x + 2.46, y + dep, self.fl, 0.0, false);
                    m.spaces[s].exit = true;
                    m.link(g, s, x + 1.2, b, 1.0);
                    // The flight goes down to the landing below it, and at
                    // the foot to the floor of the hall.
                    let step = here.len();
                    if k == 1 {
                        m.link(s, hall, x + 1.2, b, 1.0);
                    } else if step < below.len() {
                        m.link(s, below[step], x + 1.2, y + dep / 2.0, 1.15);
                    }
                    here.push(s);
                    m.el(Kind::Wall, "stair shaft");
                    let (lo, hi) = ((k - 1) as f64 * self.fl, k as f64 * self.fl + if k == self.n { 2.6 } else { 0.0 });
                    m.cube(Mat::Concrete, x - 0.2, y - 0.2, lo, x, y + dep + 0.2, hi);
                    m.cube(Mat::Concrete, x + 2.46, y - 0.2, lo, x + 2.66, y + dep + 0.2, hi);
                    m.cube(Mat::Concrete, x, y + dep, lo, x + 2.46, y + dep + 0.2, hi);
                    m.el(Kind::Door, "door");
                    let z = k as f64 * self.fl;
                    m.cube(Mat::DoorWood, x + 0.7, b - 0.12, z, x + 1.7, b - 0.02, z + 2.15);
                }
            }
            m.place(0.0, 0.0, 0.0, 0.0);
            below = here;
        }
        m.storey = 0;
    }

    // The floor.

    fn floor(&self, m: &mut Model, rng: &mut Rng) {
        let mat = self.ground();
        m.el(Kind::Slab, "floor");
        let edge = self.ring(0.0, 2.0, 0.0);
        if self.p[6] == 11 && !self.round() {
            // Tracks lie on both sides of the platform.
            let x = self.a - 3.6;
            m.cube(mat, -x, -self.b, -1.1, x, self.b, 0.0);
            for s in [-1.0, 1.0] {
                m.cube(Mat::Lamp, s * (x - 0.42) - 0.05, -self.b, 0.0, s * (x - 0.42) + 0.05, self.b, 0.004);
                let (l, r) = (min(s * x, s * self.a), max(s * x, s * self.a));
                m.cube(Mat::Slate, l, -self.b, -1.3, r, self.b, -1.1);
                for g in [-0.72, 0.72] {
                    let c = s * (x + 1.75) + g;
                    m.cube(Mat::Steel, c - 0.04, -self.b, -1.1, c + 0.04, self.b, -0.95);
                }
            }
            return;
        }
        if self.p[0] == 12 {
            // The middle lies three steps down, with a seat all round it.
            let d = min(self.a, self.b) * 0.36;
            let mut last = self.ring(d, 2.0, 0.0);
            self.band(m, mat, &edge, &last);
            for k in 0..4 {
                let z = -0.15 * (k + 1) as f64;
                let drop = self.ring(d + 0.3 * k as f64, 2.0, z);
                self.band(m, mat, &last, &drop);
                last = self.ring(d + 0.3 * (k + 1) as f64, 2.0, z);
                self.band(m, mat, &drop, &last);
            }
            fan(m, Mat::Rug, &last);
            return;
        }
        if self.p[4] == 5 && self.p[0] != 6 {
            let w = min(self.a, self.b) * 0.2;
            let inner = self.ring(w, 2.0, 0.0);
            fan(m, mat, &inner);
            self.band(m, mat, &raised(&inner, -0.35), &inner);
            m.el(Kind::Terrain, "water");
            self.band(m, Mat::Water, &raised(&edge, -0.08), &raised(&inner, -0.08));
            self.band(m, Mat::Slate, &raised(&edge, -0.35), &raised(&inner, -0.35));
            // Causeways to the doors.
            m.el(Kind::Slab, "causeway");
            for (x, y) in [(0.0, -self.b), (0.0, self.b)] {
                m.cube(mat, x - 1.6, min(y, y * 0.6), -0.35, x + 1.6, max(y, y * 0.6), 0.0);
            }
            for y in [-0.5, 0.5] {
                m.cube(mat, -self.a, y * self.b - 1.4, -0.35, self.a, y * self.b + 1.4, -0.001);
            }
            return;
        }
        fan(m, mat, &edge);
        if self.p[4] == 0 || self.p[4] == 3 {
            // An inlaid border.
            for d in [1.4, 2.0] {
                self.band(m, if self.p[4] == 0 { Mat::Granite } else { Mat::Slate }, &self.ring(d, 2.0, 0.004), &self.ring(d + 0.16, 2.0, 0.004));
            }
        }
        if self.p[4] == 6 {
            for _ in 0..(self.a * self.b * 1.6) as usize {
                let (x, y) = (rng.range(-self.a, self.a), rng.range(-self.b, self.b));
                if self.free(x, y, 0.4) {
                    m.tint = rng.range(-40.0, 30.0) as i8;
                    let (w, d) = (rng.range(0.3, 0.8), rng.range(0.25, 0.6));
                    m.cube(Mat::Slate, x - w, y - d, 0.0, x + w, y + d, 0.002 + rng.unit() * 0.004);
                }
            }
            m.tint = 0;
        }
    }

    /// The floor bends up and becomes the wall, more in some places than others.
    fn flow(&self, m: &mut Model) {
        let e = self.edge(0.0, 0.8);
        let n = e.len();
        m.el(Kind::Wall, "floor that turns into wall");
        let mut g = Vec::new();
        for k in 0..15 {
            let t = k as f64 / 14.0;
            let mut row = Vec::new();
            for i in 0..n + 1 {
                let q = e[i % n];
                let s = (i % n) as f64 / n as f64 * TAU;
                let w = smooth((0.55 - q.n.x) / 0.9) * (0.62 + 0.38 * sin(s * 3.0 + 0.8));
                let d = 0.02 + w * self.a * 0.5 * (1.0 - sin(t * PI / 2.0));
                let z = 0.004 + (self.h + self.rise * 0.1) * (1.0 - cos(t * PI / 2.0));
                row.push(p3(q.p.x - q.n.x * d, q.p.y - q.n.y * d, if w < 0.02 { 0.0 } else { z }));
            }
            g.push(row);
        }
        m.grid(Mat::Whitewash, &g, true, 1);
    }

    // The roof.

    /// Rings from the wall to the middle, at a height for each share of the
    /// way out.
    fn dome(&self, bay: f64, rows: usize, from: f64, z: &dyn Fn(f64) -> f64) -> Vec<Vec<V3>> {
        let e = self.ring(0.0, bay, 0.0);
        let mut g = Vec::new();
        for k in 0..rows + 1 {
            let s = lerp(1.0, from, k as f64 / rows as f64);
            let mut row = Vec::new();
            for q in e.iter() {
                row.push(p3(q.x * s, q.y * s, z(s)));
            }
            g.push(row);
        }
        g
    }
    /// A sheet over the whole rectangle of the plan.
    fn sheet(&self, m: &mut Model, mat: Mat, nx: usize, ny: usize, lift: f64) {
        let mut g = Vec::new();
        for j in 0..ny + 1 {
            let mut row = Vec::new();
            for i in 0..nx + 1 {
                let (x, y) = (lerp(-self.a, self.a, i as f64 / nx as f64), lerp(-self.b, self.b, j as f64 / ny as f64));
                row.push(p3(x, y, self.top(x * 0.99999, y * 0.99999) + lift));
            }
            g.push(row);
        }
        m.grid(mat, &g, false, 1);
    }
    /// Cells of about `step` metres over the rectangle: middle and half sizes.
    fn cells(&self, step: f64) -> (Vec<V2>, f64, f64) {
        let (nx, ny) = (count(2.0 * self.a, step), count(2.0 * self.b, step));
        let (w, d) = (self.a / nx as f64, self.b / ny as f64);
        let mut v = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                v.push(p2(-self.a + (2 * i + 1) as f64 * w, -self.b + (2 * j + 1) as f64 * d));
            }
        }
        (v, w, d)
    }
    /// Whether a point lies within the plan, give or take `r`.
    fn within(&self, x: f64, y: f64, r: f64) -> bool {
        let (u, v) = (if x < 0.0 { -x } else { x }, if y < 0.0 { -y } else { y });
        let (dx, dy) = (max(u - (self.a - self.c), 0.0), max(v - (self.b - self.c), 0.0));
        let inner = min(max(u - (self.a - self.c), v - (self.b - self.c)), 0.0);
        root(dx * dx + dy * dy) + inner < self.c + r
    }

    fn roof(&self, m: &mut Model, rng: &mut Rng) {
        let (a, b, h, r) = (self.a, self.b, self.h, self.rise);
        m.storey = self.n as i32;
        m.el(Kind::Roof, "roof");
        let bay = max(1.4, min(a, b) / 11.0);
        match self.p[1] {
            0 | 6 | 21 => {
                let dip = self.p[1] == 6;
                let from = if dip { 0.13 } else { 0.04 };
                let z = |s: f64| if dip {
                    let q = (s - 0.56) / 0.44;
                    h + r * (1.0 - q * q)
                } else {
                    h + r * (1.0 - s * s)
                };
                let rows = count(min(a, b), bay * 0.95);
                if self.p[1] == 21 {
                    let e = self.ring(0.0, bay * 1.35, 0.0);
                    let k = e.len() - 1;
                    let cols = k - k % 2;
                    let lines = (rows * 3 / 8) * 2 + 2;
                    let shell = Shell::new(lines, cols, true, &|u, v| {
                        let q = e[min((v * k as f64 + 0.5).floor(), k as f64 - 1.0) as usize];
                        let s = 1.0 - u * 0.97;
                        p3(q.x * s, q.y * s, h + r * root(1.0 - s * s))
                    });
                    shell.sheet(m, Mat::Glass, 0.0);
                    m.el(Kind::Beam, "hexagon frame");
                    let w = 0.05 + bay * 0.035;
                    for i in 0..lines {
                        for j in 0..cols {
                            let odd = (i / 2 + j) % 2 == 0;
                            if i % 2 == 0 && odd {
                                m.limb(Mat::Whitewash, shell.off(i, j, -0.1), shell.off(i + 1, j, -0.1), w, w, 6);
                            }
                            if i % 2 == 1 {
                                let (p, q) = if odd { (i, i + 1) } else { (i + 1, i) };
                                m.limb(Mat::Whitewash, shell.off(p, j, -0.1), shell.off(q, j + 1, -0.1), w, w, 6);
                            }
                        }
                    }
                    return;
                }
                if !self.round() && !dip {
                    return self.net(m, bay);
                }
                let g = self.dome(bay, rows, from, &z);
                m.grid(Mat::Glass, &g, true, 1);
                m.el(Kind::Beam, "roof net");
                let (w, mat) = (0.035 + bay * 0.02, if dip || self.seed % 3 != 0 { Mat::Whitewash } else { Mat::DarkMetal });
                for i in 0..g.len() {
                    let s = 1.0 - i as f64 / g.len() as f64;
                    let skip = if s > 0.55 { 1 } else if s > 0.28 { 2 } else { 4 };
                    for j in 0..g[0].len() - 1 {
                        m.limb(mat, g[i][j], g[i][j + 1], w, w, 4);
                        if i + 1 < g.len() && j % skip == 0 {
                            m.limb(mat, g[i][j], g[i + 1][j], w, w, 4);
                            let to = min((j + skip) as f64, g[0].len() as f64 - 1.0) as usize;
                            m.limb(mat, g[i][to], g[i + 1][j], w, w, 4);
                        }
                    }
                }
                if dip {
                    let last = g[g.len() - 1].clone();
                    pipe(m, Mat::Whitewash, &last, &|_| 0.3, 8);
                } else {
                    fan(m, Mat::Glass, &g[g.len() - 1]);
                }
            }
            1 => {
                let n = count(2.0 * b, limit(a * 0.32, 2.4, 5.0));
                m.el(Kind::Beam, "timber rib");
                for k in 0..n + 1 {
                    let y = lerp(-b + 0.2, b - 0.2, k as f64 / n as f64);
                    let mut l = Vec::new();
                    for i in 0..33 {
                        let x = -a * cos(i as f64 / 32.0 * PI);
                        l.push(p3(x, y, self.top(x, y) - 0.4));
                    }
                    let s = crate::shell::Spine::new(l, &|_| p3(0.0, 0.0, 1.0));
                    crate::shell::sweep(m, Mat::Oak, &s, &|_| crate::shell::slab(-0.13, -0.42, 0.13, 0.4), 0);
                }
                m.el(Kind::Roof, "roof boards and glass");
                for i in 0..32 {
                    let (x, w) = (-a * cos(i as f64 / 32.0 * PI), -a * cos((i + 1) as f64 / 32.0 * PI));
                    let (p, q) = (self.top(x, 0.0) + 0.03, self.top(w, 0.0) + 0.03);
                    let glass = i % 8 > 1 && i % 8 < 6;
                    m.quad(if glass { Mat::Glass } else { Mat::Timber }, p3(x, -b, p), p3(x, b, p), p3(w, b, q), p3(w, -b, q));
                    m.bar(Mat::Oak, p3(x, -b, p - 0.06), p3(x, b, p - 0.06), 0.08, 0.12);
                }
            }
            2 | 24 => {
                let glass = self.p[1] == 24;
                let (list, w, d) = self.cells(limit(a * 0.16, 1.5, 3.6));
                let deep = w * if glass { 0.5 } else { 0.62 };
                for q in list.iter() {
                    if !self.within(q.x, q.y, w * 2.0) {
                        continue;
                    }
                    let mat = if glass { Mat::Whitewash } else { Mat::Concrete };
                    let c = |u: f64, v: f64, z: f64| p3(q.x + u * w, q.y + v * d, h + z);
                    let k = if glass { 0.88 } else { 0.8 };
                    let t = if glass { 0.88 } else { 0.62 };
                    for (s, e) in [((-1.0, -1.0), (1.0, -1.0)), ((1.0, -1.0), (1.0, 1.0)), ((1.0, 1.0), (-1.0, 1.0)), ((-1.0, 1.0), (-1.0, -1.0))] {
                        m.quad(mat, c(s.0, s.1, 0.0), c(e.0, e.1, 0.0), c(e.0 * k, e.1 * k, 0.0), c(s.0 * k, s.1 * k, 0.0));
                        m.quad(mat, c(s.0 * k, s.1 * k, 0.0), c(e.0 * k, e.1 * k, 0.0), c(e.0 * t, e.1 * t, deep), c(s.0 * t, s.1 * t, deep));
                    }
                    let top = [c(-t, -t, deep), c(t, -t, deep), c(t, t, deep), c(-t, t, deep)];
                    if glass {
                        m.quad(Mat::Glass, top[0], top[1], top[2], top[3]);
                    } else {
                        m.quad(mat, top[0], top[1], top[2], top[3]);
                        m.drum(Mat::Lamp, q.x, q.y, 0.11, h + deep - 0.06, h + deep - 0.02, 10);
                    }
                }
            }
            3 => {
                let n = count(2.0 * a, 7.0);
                let w = 2.0 * a / n as f64;
                for k in 0..n {
                    let x = -a + (k as f64 + 0.5) * w;
                    let at = |t: f64| p2(x - w * 0.5 * cos(t * PI), h + r * sin(t * PI));
                    for i in 0..32 {
                        let (p, q) = (at(i as f64 / 32.0), at((i + 1) as f64 / 32.0));
                        let slot = i == 15 || i == 16;
                        m.quad(if slot { Mat::Glass } else { Mat::Concrete }, p3(p.x, -b, p.y), p3(p.x, b, p.y), p3(q.x, b, q.y), p3(q.x, -b, q.y));
                    }
                    m.el(Kind::Beam, "vault edge");
                    m.cube(Mat::Concrete, x - w * 0.5 - 0.3, -b, h - 0.6, x - w * 0.5 + 0.3, b, h + 0.02);
                    m.cube(Mat::Concrete, x + w * 0.5 - 0.3, -b, h - 0.6, x + w * 0.5 + 0.3, b, h + 0.02);
                    m.el(Kind::Ornament, "reflector");
                    // Wings of bright metal send the daylight up onto the vault.
                    let z = h + r - 0.75;
                    for s in [-1.0, 1.0] {
                        for (u, v, p, q) in [(0.05, 0.6, 0.0, 0.16), (0.6, 1.2, 0.16, 0.22)] {
                            m.quad(Mat::Steel, p3(x + s * u, -b + 0.6, z + p), p3(x + s * u, b - 0.6, z + p), p3(x + s * v, b - 0.6, z + q), p3(x + s * v, -b + 0.6, z + q));
                        }
                        m.cube(Mat::Lamp, x + s * 0.5 - 0.04, -b + 0.6, z + 0.2, x + s * 0.5 + 0.04, b - 0.6, z + 0.23);
                    }
                    m.el(Kind::Roof, "roof");
                }
            }
            4 | 5 => {
                let lily = self.p[1] == 5;
                let (list, w, d) = self.cells(self.grove());
                let half = min(w, d);
                if lily {
                    m.quad(Mat::Glass, p3(-a, -b, h + 0.5), p3(a, -b, h + 0.5), p3(a, b, h + 0.5), p3(-a, b, h + 0.5));
                    for k in 0..count(2.0 * b, 0.6) {
                        let y = -b + 0.3 + k as f64 * 0.6;
                        m.bar(Mat::Whitewash, p3(-a, y, h + 0.42), p3(a, y, h + 0.42), 0.07, 0.07);
                    }
                }
                for q in list.iter() {
                    if !self.within(q.x, q.y, half) {
                        continue;
                    }
                    let stands = self.within(q.x, q.y, -1.0) && root(q.x * q.x + q.y * q.y) > self.keep + 0.4;
                    m.el(Kind::Column, "column that flares");
                    if lily {
                        let l = half * 0.95;
                        let z0 = if stands { 0.0 } else { h - 0.6 };
                        let mut f = vec![(0.14, z0), (0.24 + h * 0.012, max(h - 1.5, z0)), (0.55, h - 1.4), (0.62, h - 0.9), (1.1, h - 0.62)];
                        f.push((l, h - 0.5));
                        f.push((l, h - 0.12));
                        f.push((0.0, h - 0.12));
                        m.lathe(Mat::Concrete, q.x, q.y, &f, 40, 0.0, TAU, 2);
                    } else {
                        // The skin of the ceiling runs down into the column.
                        let l = half * 0.98;
                        let foot = limit(half * 0.12, 0.35, 1.3);
                        let from = if stands { 0.0 } else { 0.62 };
                        let mut f = Vec::new();
                        for i in 0..21 {
                            let t = lerp(from, 1.0, i as f64 / 20.0);
                            let k = max(0.0, (t - 0.18) / 0.82);
                            f.push((foot + (l - foot) * k * k * k, h * (1.0 - (1.0 - t) * (1.0 - t) * 0.35 - (1.0 - t) * 0.65)));
                        }
                        m.lathe(Mat::Whitewash, q.x, q.y, &f, 40, 0.0, TAU, 1);
                        for i in 0..10 {
                            let g = i as f64 / 10.0 * TAU;
                            let mut line = Vec::new();
                            for e in f.iter() {
                                line.push(p3(q.x + (e.0 + 0.03) * cos(g), q.y + (e.0 + 0.03) * sin(g), e.1 - 0.04));
                            }
                            pipe(m, if i % 2 == 0 { Mat::Lamp } else { Mat::DarkMetal }, &line, &|_| 0.035, 4);
                        }
                        holed(m, Mat::Whitewash, q.x, q.y, h, half, l);
                        if w > d * 1.02 || d > w * 1.02 {
                            m.quad(Mat::Whitewash, p3(q.x - w, q.y - d, h + 0.02), p3(q.x + w, q.y - d, h + 0.02), p3(q.x + w, q.y + d, h + 0.02), p3(q.x - w, q.y + d, h + 0.02));
                        }
                        // A window in the ceiling where four columns meet.
                        m.drum(Mat::Glass, q.x + w, q.y + d, half * 0.36, h - 0.02, h, 24);
                        m.tube(Mat::SignBlue, q.x + w, q.y + d, half * 0.34, half * 0.38, h - 0.25, h, 24, 0.0, TAU);
                    }
                }
            }
            7 => {
                let n = count(2.0 * b, self.fold()) * 2;
                for k in 0..n {
                    let (y0, y1) = (lerp(-b, b, k as f64 / n as f64), lerp(-b, b, (k + 1) as f64 / n as f64));
                    let (z0, z1) = if k % 2 == 0 { (h, h + r) } else { (h + r, h) };
                    m.quad(Mat::Whitewash, p3(-a, y0, z0), p3(a, y0, z0), p3(a, y1, z1), p3(-a, y1, z1));
                    if k % 2 == 1 {
                        m.cube(Mat::Lamp, -a + 0.4, y1 - 0.05, h + 0.2, a - 0.4, y1 + 0.05, h + 0.24);
                    }
                }
            }
            8 => {
                self.sheet(m, Mat::Whitewash, 60, 24, 0.4);
                m.el(Kind::Ornament, "slats");
                let step = max(0.22, b / 170.0);
                for k in 0..count(2.0 * b, step) {
                    let y = -b + (k as f64 + 0.5) * step;
                    m.tint = rng.range(-30.0, 30.0) as i8;
                    for i in 0..48 {
                        let (x, w) = (lerp(-a, a, i as f64 / 48.0), lerp(-a, a, (i + 1) as f64 / 48.0));
                        let (p, q) = (self.top(x * 0.9999, y), self.top(w * 0.9999, y));
                        m.quad(Mat::Oak, p3(x, y - step * 0.36, p), p3(w, y - step * 0.36, q), p3(w, y + step * 0.36, q), p3(x, y + step * 0.36, p));
                    }
                }
                m.tint = 0;
                // Oval windows along the crests, and props that lean out to them.
                let c = self.crests() as usize;
                for i in 0..c {
                    let x = -a + (2.0 * i as f64 + 1.0) * a / c as f64;
                    for k in 0..count(2.0 * b, 9.0) {
                        let y = -b + 4.5 + k as f64 * 9.0;
                        if y > b - 1.5 {
                            continue;
                        }
                        m.el(Kind::Window, "roof window");
                        let mut l = Vec::new();
                        for j in 0..25 {
                            let t = j as f64 / 24.0 * TAU;
                            let q = p2(x + 1.0 * cos(t), y + 1.9 * sin(t));
                            l.push(p3(q.x, q.y, self.top(q.x, q.y) - 0.06));
                        }
                        pipe(m, Mat::Whitewash, &l, &|_| 0.13, 6);
                        for j in 0..24 {
                            m.tri(Mat::Lamp, p3(x, y, self.top(x, y) - 0.05), l[j], l[j + 1]);
                        }
                    }
                }
                m.el(Kind::Column, "leaning prop");
                let k = count(2.0 * b, 9.0);
                for i in 0..k {
                    let t = i as f64 / max(k as f64 - 1.0, 1.0);
                    let y = -b + (i as f64 + 0.5) * 2.0 * b / k as f64;
                    let mat = if t < 0.34 { Mat::SignBlue } else if t < 0.67 { Mat::Gold } else { Mat::RedPaint };
                    for s in [-1.0, 1.0] {
                        let x = s * a * 0.72;
                        m.drum(Mat::Concrete, x, y, 0.55, 0.0, 2.6, 20);
                        for e in [-0.24, 0.2] {
                            let g = limit(x + e * a * 1.6, -a * 0.97, a * 0.97);
                            m.limb(mat, p3(x, y, 2.5), p3(g, y, self.top(g, y)), 0.24, 0.13, 12);
                        }
                    }
                }
            }
            9 => {
                let l = self.fold();
                for k in 0..count(2.0 * b, l) {
                    let y = -b + k as f64 * l;
                    m.quad(Mat::Whitewash, p3(-a, y, h + r), p3(a, y, h + r), p3(a, y + l, h), p3(-a, y + l, h));
                    m.quad(Mat::Glass, p3(-a, y, h), p3(a, y, h), p3(a, y, h + r), p3(-a, y, h + r));
                    m.bar(Mat::Steel, p3(-a, y, h), p3(a, y, h), 0.25, 0.45);
                    for i in 0..count(2.0 * a, 1.6) + 1 {
                        let x = lerp(-a, a, i as f64 / count(2.0 * a, 1.6) as f64);
                        m.bar(Mat::Steel, p3(x, y, h), p3(x, y, h + r), 0.06, 0.1);
                        m.bar(Mat::Steel, p3(x, y, h + r - 0.1), p3(x, y + l, h - 0.1), 0.06, 0.16);
                    }
                }
            }
            10 => {
                let z = |s: f64| h + r * (1.0 - s * s);
                m.grid(Mat::Glass, &self.dome(2.2, 12, 0.02, &|s| z(s) + 1.6), true, 1);
                m.el(Kind::Ornament, "woven stars");
                // Four layers of one star pattern at four sizes and turns.
                for k in 0..4 {
                    let s = max(1.7, a * 0.1) * [1.0, 1.5, 0.8, 1.2][k];
                    let (c, d) = (cos(k as f64 * 0.41), sin(k as f64 * 0.41));
                    let i1 = ((a + b) * 1.1 / s) as i64;
                    let w = 0.05 + s * 0.035;
                    for i in -i1..i1 + 1 {
                        for j in -i1..i1 + 1 {
                            let at = |u: f64, v: f64| -> V3 {
                                let (x, y) = ((i as f64 + u) * s, (j as f64 + v) * s);
                                let (x, y) = (x * c - y * d, x * d + y * c);
                                let q = root(x * x / a / a + y * y / b / b);
                                p3(x, y, z(min(q, 1.0)) + 0.3 * k as f64)
                            };
                            let o = at(0.5, 0.5);
                            if !self.within(o.x, o.y, 0.0) {
                                continue;
                            }
                            for (u, v, p, q) in [(0.0, 0.0, 1.0, 1.0), (1.0, 0.0, 0.0, 1.0), (0.0, 0.0, 1.0, 0.0), (0.0, 0.0, 0.0, 1.0)] {
                                let (e, f) = (at(u, v), at(p, q));
                                let side = mul(unit(cross(sub(f, e), p3(0.0, 0.0, 1.0))), w);
                                m.quad(if k % 2 == 0 { Mat::Steel } else { Mat::Whitewash }, sub(e, side), add(e, side), add(f, side), sub(f, side));
                            }
                        }
                    }
                }
            }
            11 | 12 => {
                let crown = self.p[1] == 12;
                let e = self.edge(0.0, if crown { max(2.0, a * 0.24) } else { limit(a * 0.055, 0.9, 2.0) });
                let n = e.len();
                let foot = h * (if crown { 0.02 } else { 0.32 });
                let at = |i: usize, u: f64, t: f64| -> V3 {
                    let (p, q) = (e[i % n].p, e[(i + 1) % n].p);
                    let (x, y) = (lerp(p.x, q.x, u), lerp(p.y, q.y, u));
                    if crown {
                        // The ribs lean in, then stand up into the crown.
                        let s = 1.0 - 0.76 * root(1.0 - (1.0 - t) * (1.0 - t)) * (0.35 + 0.65 * t);
                        return p3(x * s, y * s, lerp(foot, h + r, t * (0.75 + 0.25 * t)));
                    }
                    let s = cos(t * PI / 2.0);
                    let k = lerp(0.045, 1.0, s);
                    p3(x * k, y * lerp(0.86, 1.0, s), foot + (h + r - foot) * sin(t * PI / 2.0))
                };
                for i in 0..n {
                    let mut l = Vec::new();
                    for j in 0..25 {
                        l.push(at(i, 0.0, j as f64 / 24.0));
                    }
                    m.el(Kind::Beam, "rib");
                    let out = e[i].n;
                    let s = crate::shell::Spine::new(l, &|_| p3(out.x, out.y, 0.3));
                    let w = if crown { a * 0.022 } else { 0.11 };
                    let d = if crown { a * 0.04 } else { 0.3 + a * 0.014 };
                    crate::shell::sweep(m, Mat::Whitewash, &s, &|t| crate::shell::slab(-w * (1.0 + 0.6 * (1.0 - t)), -d * (1.5 - t * 0.7), w * (1.0 + 0.6 * (1.0 - t)), d * 0.3), 0);
                    m.el(Kind::Window, "glass between ribs");
                    let cols = if crown { 4 } else { 1 };
                    for j in 0..24 {
                        for c in 0..cols {
                            let (u, v) = (c as f64 / cols as f64, (c + 1) as f64 / cols as f64);
                            let (s, t) = (j as f64 / 24.0, (j + 1) as f64 / 24.0);
                            let mat = if crown { self.stain((i * 4 + c) as f64 * 0.22, j as f64 * 0.22) } else if j % 6 == 0 { Mat::Whitewash } else { Mat::Glass };
                            m.quad(mat, at(i, u, s), at(i, v, s), at(i, v, t), at(i, u, t));
                        }
                    }
                }
                m.el(Kind::Window, "light at the top");
                let mut l = Vec::new();
                for i in 0..n + 1 {
                    l.push(at(i % n, 0.0, 1.0));
                }
                fan(m, Mat::Glass, &l);
                if crown {
                    pipe(m, Mat::Whitewash, &l, &|_| a * 0.03, 10);
                } else {
                    for k in 0..count(1.7 * b, 1.4) {
                        let y = -b * 0.85 + k as f64 * 1.4;
                        m.bar(Mat::Whitewash, p3(-a * 0.05, y, h + r), p3(a * 0.05, y, h + r), 0.1, 0.2);
                    }
                }
            }
            13 => {
                let (list, w, d) = self.cells(limit(a * 0.42, 3.0, 6.5));
                let half = min(w, d);
                for q in list.iter() {
                    if !self.within(q.x, q.y, half) {
                        continue;
                    }
                    // A bowl of points that opens to a light.
                    let mut g = Vec::new();
                    for k in 0..7 {
                        let t = k as f64 / 6.0;
                        let mut row = Vec::new();
                        for i in 0..25 {
                            let f = i as f64 / 24.0 * TAU;
                            let s = if i % 2 == 0 { 1.0 } else { 0.74 + 0.2 * t };
                            let rad = half * lerp(1.0, 0.16, root(t)) * s;
                            row.push(p3(q.x + rad * cos(f), q.y + rad * sin(f), h + r * 0.5 * t * t + if i % 2 == 0 { 0.0 } else { 0.3 * (1.0 - t) }));
                        }
                        g.push(row);
                    }
                    m.grid(Mat::Limestone, &g, true, 0);
                    m.drum(Mat::Lamp, q.x, q.y, half * 0.17, h + r * 0.5 - 0.05, h + r * 0.5, 16);
                    m.tube(Mat::Gold, q.x, q.y, half * 0.17, half * 0.24, h + r * 0.5 - 0.12, h + r * 0.5 - 0.06, 24, 0.0, TAU);
                }
                m.quad(Mat::Limestone, p3(-a, -b, h + 0.32), p3(a, -b, h + 0.32), p3(a, b, h + 0.32), p3(-a, b, h + 0.32));
            }
            14 => {
                let z = |s: f64| h + r * (1.0 - s * s) + 0.4;
                m.grid(Mat::Glass, &self.dome(1.6, 4, 0.7, &|s| z(s) + 0.5), true, 1);
                m.el(Kind::Beam, "roof fin");
                for e in self.edge(0.0, 0.8).iter() {
                    let (o, i) = (p3(e.p.x, e.p.y, h), p3(e.p.x * 0.72, e.p.y * 0.72, z(0.72)));
                    m.bar(Mat::Concrete, o, i, 0.16, 0.5);
                }
                m.el(Kind::Ornament, "copper disc");
                m.grid(Mat::Bronze, &self.dome(0.9, 14, 0.0, &|s| z(s * 0.73) - 0.1), true, 1);
                for k in 0..26 {
                    let s = 0.73 * (k as f64 + 0.5) / 26.0;
                    let mut l = Vec::new();
                    for q in self.ring(0.0, 1.6, 0.0).iter() {
                        l.push(p3(q.x * s, q.y * s, z(s) - 0.13));
                    }
                    pipe(m, Mat::Bronze, &l, &|_| 0.035, 4);
                }
                self.band(m, Mat::Bronze, &self.dome(0.9, 1, 0.73, &|_| z(0.73) - 0.35)[1], &self.dome(0.9, 1, 0.73, &|_| z(0.73) + 0.3)[1]);
            }
            15 => {
                let (deck, beam) = if self.p[2] == 11 { (Mat::Whitewash, Mat::Whitewash) } else { (Mat::FloorWood, Mat::Timber) };
                m.quad(deck, p3(-a, -b, h + 0.02), p3(a, -b, h + 0.02), p3(a, b, h + 0.02), p3(-a, b, h + 0.02));
                m.el(Kind::Beam, "joist");
                for i in 0..count(2.0 * a, 0.75) + 1 {
                    let x = lerp(-a + 0.1, a - 0.1, i as f64 / count(2.0 * a, 0.75) as f64);
                    m.tint = rng.range(-40.0, 30.0) as i8;
                    m.cube(beam, x - 0.06, -b, h - 0.3, x + 0.06, b, h + 0.02);
                }
                m.tint = 0;
                for i in 0..count(2.0 * b, 5.0) {
                    let y = -b + (i as f64 + 0.5) * 2.0 * b / count(2.0 * b, 5.0) as f64;
                    m.cube(beam, -a, y - 0.15, h - 0.68, a, y + 0.15, h - 0.3);
                }
                m.el(Kind::Ornament, "duct");
                let mut l = Vec::new();
                for i in 0..13 {
                    l.push(p3(a * 0.55, lerp(-b, b, i as f64 / 12.0), h - 1.0));
                }
                pipe(m, Mat::Steel, &l, &|_| 0.22, 16);
            }
            16 => {
                let (list, w, d) = self.cells(limit(a * 0.36, 3.2, 8.0));
                for q in list.iter() {
                    if !self.within(q.x, q.y, w * 2.0) {
                        continue;
                    }
                    // Each panel lifts one corner and leaves an eye of glass.
                    let z = |x: f64, y: f64| h + r * 0.5 * (x + 1.0) * 0.5 * (0.6 + 0.4 * y);
                    let c = |x: f64, y: f64| p3(q.x + x * w, q.y + y * d, z(x, y));
                    let (n, bow) = (10, 0.34);
                    for i in 0..n {
                        let (s, t) = (i as f64 / n as f64 * 2.0 - 1.0, (i + 1) as f64 / n as f64 * 2.0 - 1.0);
                        let g = |s: f64| bow * (1.0 - s * s);
                        let (u, v) = (|s: f64| c(s + g(s) * 0.7, s - g(s) * 0.7), |s: f64| c(s - g(s) * 0.7, s + g(s) * 0.7));
                        m.quad(Mat::Glass, u(s), u(t), v(t), v(s));
                        m.quad(Mat::Whitewash, c(1.0, s), c(1.0, t), u(t), u(s));
                        m.quad(Mat::Whitewash, v(s), v(t), c(t, 1.0), c(s, 1.0));
                        m.tri(Mat::Whitewash, c(1.0, -1.0), c(1.0, s), u(s));
                        m.tri(Mat::Whitewash, c(s, -1.0), c(t, -1.0), u(s));
                        m.tri(Mat::Whitewash, c(t, -1.0), u(t), u(s));
                        m.tri(Mat::Whitewash, v(s), c(-1.0, t), c(-1.0, s));
                        m.tri(Mat::Whitewash, v(s), v(t), c(-1.0, t));
                    }
                    m.quad(Mat::Whitewash, c(1.0, -1.0), c(1.0, 1.0), p3(q.x + w, q.y + d, h), p3(q.x + w, q.y - d, h));
                    m.bar(Mat::Concrete, p3(q.x - w, q.y - d, h - 0.2), p3(q.x - w, q.y + d, h - 0.2), 0.3, 0.5);
                    m.bar(Mat::Concrete, p3(q.x - w, q.y - d, h - 0.2), p3(q.x + w, q.y - d, h - 0.2), 0.3, 0.5);
                }
            }
            17 => {
                // Four shells that never touch; light falls between them.
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        let gap = |t: f64| 0.03 + 0.045 * sin(t * PI);
                        let mut g = Vec::new();
                        for j in 0..29 {
                            let mut row = Vec::new();
                            for i in 0..29 {
                                let (u, v) = (i as f64 / 28.0, j as f64 / 28.0);
                                let (x, y) = (lerp(gap(v), 1.0, u), lerp(gap(u), 1.0, v));
                                let droop = 0.5 * r * (1.0 - u) * (1.0 - v) * (1.0 - u) * (1.0 - v);
                                row.push(p3(sx * x * a, sy * y * b, self.top(x * a * 0.9999, y * b * 0.9999) - droop));
                            }
                            g.push(row);
                        }
                        m.grid(Mat::Whitewash, &g, false, 1);
                        let mut side = Vec::new();
                        for row in g.iter() {
                            side.push(row[0]);
                        }
                        for l in [g[0].clone(), side] {
                            pipe(m, Mat::Whitewash, &l, &|_| 0.16, 8);
                        }
                    }
                }
                m.el(Kind::Window, "light between shells");
                self.sheet(m, Mat::Glass, 24, 24, 0.5);
            }
            18 => {
                let red = self.p[2] == 17;
                let step = max(0.8, a / 24.0);
                let (nx, ny) = (count(2.0 * a, step), count(2.0 * b, step));
                let s = self.seed;
                let at = |i: usize, j: usize| -> V3 {
                    let (x, y) = (lerp(-a, a, i as f64 / nx as f64), lerp(-b, b, j as f64 / ny as f64));
                    let u = x / a;
                    p3(x, y, h + r * root(1.0 - u * u * 0.98) * 0.8 - noise(x * 0.3, y * 0.3, s) * 1.3 - noise(x * 1.3, y * 1.3, s + 2) * 0.5)
                };
                for j in 0..ny {
                    for i in 0..nx {
                        m.tint = if red { rng.range(40.0, 127.0) } else { rng.range(-30.0, 26.0) } as i8;
                        m.quad(if red { Mat::RedPaint } else { Mat::Stone }, at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
                    }
                }
                m.tint = 0;
                if self.p[6] == 11 {
                    m.el(Kind::Ornament, "light beam");
                    for x in [-0.42, 0.42] {
                        m.cube(Mat::DarkMetal, x * a - 0.35, -b, h - 1.1, x * a + 0.35, b, h - 0.6);
                        for k in 0..count(2.0 * b, 2.2) {
                            let y = -b + 0.4 + k as f64 * 2.2;
                            m.cube(Mat::Lamp, x * a - 0.12, y, h - 1.13, x * a + 0.12, min(y + 1.6, b), h - 1.1);
                        }
                    }
                    for k in 0..count(2.0 * b, 6.0) {
                        let y = -b + 3.0 + k as f64 * 6.0;
                        m.cube(Mat::DarkMetal, -a, y - 0.15, h - 0.9, a, y + 0.15, h - 0.6);
                    }
                }
            }
            19 => {
                let bays = self.vaults();
                let mat = if self.p[2] == 10 { Mat::Mudbrick } else { Mat::Whitewash };
                self.sheet(m, mat, if self.p[0] == 13 { 100 } else { 32 }, bays * 18, 0.0);
                m.el(Kind::Beam, "vault rib");
                let l = 2.0 * b / bays as f64;
                let w = 0.1 + a * 0.012;
                for k in 0..bays {
                    let y = -b + k as f64 * l;
                    let n = if self.p[0] == 13 { 9 } else { 3 };
                    let k = if n == 9 { 0.52 } else { 1.0 };
                    let list = [
                        (-k, 0.0, k, 1.0), (k, 0.0, -k, 1.0), (-k, 0.0, k, 0.0), (-1.0, 0.0, -k, 1.0), (-k, 0.0, -1.0, 1.0), (-1.0, 0.0, -k, 0.0),
                        (k, 0.0, 1.0, 1.0), (1.0, 0.0, k, 1.0), (k, 0.0, 1.0, 0.0),
                    ];
                    for j in 0..n {
                        let (x0, y0, x1, y1) = list[j];
                        let mut line = Vec::new();
                        for i in 0..25 {
                            let t = i as f64 / 24.0;
                            let (x, v) = (lerp(x0, x1, t) * a * 0.995, y + lerp(y0, y1, t) * l);
                            line.push(p3(x, v, self.top(x, limit(v, -b + 0.01, b - 0.01)) - 0.05));
                        }
                        pipe(m, mat, &line, &|_| w, 6);
                    }
                }
            }
            22 => {
                // Folded sheets that stand on the ground, each a step taller.
                let n = count(2.0 * b, 4.0);
                for k in 0..n {
                    let t = k as f64 / max(n as f64 - 1.0, 1.0);
                    let g = 0.8 + 0.3 * (if t > 0.45 { (t - 0.45) / 0.55 } else { (0.45 - t) / 0.45 * 0.6 });
                    let (y0, y1) = (lerp(-b, b, k as f64 / n as f64), lerp(-b, b, (k + 1) as f64 / n as f64));
                    let peak = (h + r) * g;
                    for s in [-1.0, 1.0] {
                        let (f, c) = (p3(s * a, y0, 0.0), p3(0.0, y0, peak));
                        let q = |p: V3, y: f64, o: f64| p3(p.x - s * o * 0.9, y, max(p.z - o * 0.35, 0.0));
                        m.quad(Mat::Whitewash, q(f, y0, 0.0), q(f, y1, 0.0), q(c, y1, 0.0), q(c, y0, 0.0));
                        // The lit return at the front of each sheet.
                        let i = 0.55;
                        let (g, e) = (p3(s * (a - i), y0, 0.0), p3(0.0, y0, peak - i * peak / a));
                        m.quad(Mat::Whitewash, f, c, e, g);
                        m.quad(Mat::Whitewash, g, e, p3(0.0, y1 - 0.8, e.z), p3(g.x, y1 - 0.8, 0.0));
                        m.bar(Mat::Lamp, p3(g.x, y1 - 0.7, 0.2), p3(0.0, y1 - 0.7, e.z - 0.1), 0.06, 0.06);
                    }
                }
                let peak = (h + r) * 1.1;
                m.tri(Mat::Whitewash, p3(-a, -b, 0.0), p3(a, -b, 0.0), p3(0.0, -b, (h + r) * 0.98));
                // The end is one tall window of coloured glass.
                m.el(Kind::Window, "end window");
                let rows = 14;
                for j in 0..rows {
                    let (z0, z1) = (peak * j as f64 / rows as f64, peak * (j + 1) as f64 / rows as f64);
                    let w = a * (1.0 - z0 / peak);
                    let c = count(2.0 * w, 1.1);
                    for i in 0..c {
                        let (x0, x1) = (lerp(-w, w, i as f64 / c as f64), lerp(-w, w, (i + 1) as f64 / c as f64));
                        let mat = if (if x0 + x1 < 0.0 { -x0 - x1 } else { x0 + x1 }) < a * 0.9 { self.stain(x0 * 0.6, z0 * 0.5) } else { Mat::Glass };
                        m.quad(mat, p3(x0, b - 0.02, z0), p3(x1, b - 0.02, z0), p3(x1, b - 0.02, z1), p3(x0, b - 0.02, z1));
                        m.bar(Mat::Whitewash, p3(x0, b - 0.08, z0), p3(x0, b - 0.08, z1), 0.1, 0.1);
                    }
                    m.bar(Mat::Whitewash, p3(-w, b - 0.08, z0), p3(w, b - 0.08, z0), 0.1, 0.1);
                }
            }
            23 => {
                // Ribs that rise from the floor and bend over, lit between.
                let n = count(2.0 * b, 2.0);
                for k in 0..n {
                    let y = lerp(-b, b, (k as f64 + 0.5) / n as f64);
                    let t = k as f64 / n as f64;
                    let lean = 0.16 * sin(t * PI * 1.3 + 0.4);
                    let peak = h + r * (0.75 + 0.25 * sin(t * PI));
                    let f = [p2(-a, 0.0), p2(-a * (1.0 - lean), h * 0.62), p2(-a * 0.42, peak), p2(a * 0.42, peak), p2(a * (1.0 - lean), h * 0.62), p2(a, 0.0)];
                    let s = lerp(0.75, 0.95, 0.5);
                    let d = b / n as f64;
                    for i in 0..5 {
                        let (p, q) = (f[i], f[i + 1]);
                        let inn = |v: V2| p2(v.x * s, v.y - (1.0 - s) * a * 0.5 * v.y / peak);
                        let (u, v) = (inn(p), inn(q));
                        let c = |g: V2, e: f64| p3(g.x, y + e * d, g.y);
                        for e in [-0.42, 0.42] {
                            m.quad(Mat::Oak, c(p, e), c(q, e), c(v, e), c(u, e));
                        }
                        m.quad(Mat::Oak, c(u, -0.42), c(v, -0.42), c(v, 0.42), c(u, 0.42));
                        m.quad(Mat::Whitewash, c(p, 0.42), c(q, 0.42), c(q, 1.58), c(p, 1.58));
                        let low = |g: V2| p2(g.x * 0.997, g.y - 0.02);
                        m.quad(Mat::Lamp, c(low(u), -0.16), c(low(v), -0.16), c(low(v), 0.1), c(low(u), 0.1));
                    }
                }
            }
            _ => {
                let mut z = h;
                if a > 3.0 {
                    // The middle is raised, with light behind its edge.
                    let (x, y) = (a - 1.2, b - 1.2);
                    z = h + 0.35;
                    for (p, q, s, t) in [(-a, -b, a, -y), (-a, y, a, b), (-a, -y, -x, y), (x, -y, a, y)] {
                        m.cube(Mat::Ceiling, p, q, h, s, t, h + 0.08);
                    }
                    for (p, q, s, t) in [(-x - 0.3, -y - 0.3, x + 0.3, -y - 0.22), (-x - 0.3, y + 0.22, x + 0.3, y + 0.3), (-x - 0.3, -y, -x - 0.22, y), (x + 0.22, -y, x + 0.3, y)] {
                        m.cube(Mat::Lamp, p, q, h + 0.12, s, t, h + 0.17);
                    }
                }
                let mat = if self.p[3] == 5 && self.p[4] != 2 { Mat::DarkMetal } else if self.p[0] == 14 { Mat::Concrete } else { Mat::Ceiling };
                m.quad(mat, p3(-a, -b, z), p3(a, -b, z), p3(a, b, z), p3(-a, b, z));
                for q in self.cells(2.6).0.iter() {
                    m.drum(Mat::Lamp, q.x, q.y, 0.06, z - 0.012, z - 0.004, 8);
                }
            }
        }
        // Glass closes the ends of a roof that is not level.
        if [1, 3, 7, 8, 9, 17, 19].contains(&self.p[1]) {
            m.el(Kind::Window, "end glass");
            let e = self.edge(0.0, 0.8);
            for i in 0..e.len() {
                let (p, q) = (e[i].p, e[(i + 1) % e.len()].p);
                let (s, t) = (self.top(p.x, p.y), self.top(q.x, q.y));
                if s - h > 0.03 || t - h > 0.03 {
                    let mat = if self.p[1] == 19 { self.paint() } else { Mat::Glass };
                    m.quad(mat, p3(p.x, p.y, h), p3(q.x, q.y, h), p3(q.x, q.y, t), p3(p.x, p.y, s));
                    if i % 3 == 0 && mat == Mat::Glass {
                        m.bar(Mat::DarkMetal, p3(p.x, p.y, h), p3(p.x, p.y, s), 0.07, 0.07);
                    }
                }
            }
        }
        m.storey = 0;
    }
    /// Glass triangles over a rectangle, highest along the middle.
    fn net(&self, m: &mut Model, bay: f64) {
        let (a, b) = (self.a, self.b);
        let (nx, ny) = (count(2.0 * a, bay), count(2.0 * b, bay));
        let mut g = Vec::new();
        for j in 0..ny + 1 {
            let mut row = Vec::new();
            for i in 0..nx + 1 {
                let (x, y) = (lerp(-a, a, i as f64 / nx as f64), lerp(-b, b, j as f64 / ny as f64));
                row.push(p3(x, y, self.over(x, y)));
            }
            g.push(row);
        }
        m.grid(Mat::Glass, &g, false, 1);
        m.el(Kind::Beam, "roof net");
        let (w, mat) = (0.035 + bay * 0.02, if self.seed % 3 != 0 { Mat::Whitewash } else { Mat::DarkMetal });
        for j in 0..ny + 1 {
            for i in 0..nx + 1 {
                if i < nx {
                    m.limb(mat, g[j][i], g[j][i + 1], w, w, 4);
                }
                if j < ny && i < nx {
                    let (p, q) = if (i + j) % 2 == 0 { (g[j][i], g[j + 1][i + 1]) } else { (g[j][i + 1], g[j + 1][i]) };
                    m.limb(mat, p, q, w, w, 4);
                }
                if j < ny && self.p[2] != 8 {
                    m.limb(mat, g[j][i], g[j + 1][i], w, w, 4);
                }
            }
        }
    }
    /// The distance between columns that carry their own roof.
    fn grove(&self) -> f64 {
        if self.p[1] == 5 { limit(self.a * 0.34, 4.0, 7.5) } else { limit(self.a * 0.75, 5.0, 26.0) }
    }

    // Columns.

    fn plant_columns(&mut self) {
        let (a, b) = (self.a, self.b);
        let mut v = Vec::new();
        if self.p[1] == 4 || self.p[1] == 5 {
            for q in self.cells(self.grove()).0.iter() {
                if self.within(q.x, q.y, -1.0) && root(q.x * q.x + q.y * q.y) > self.keep + 0.4 {
                    v.push(*q);
                }
            }
        } else if self.p[0] == 7 || self.p[0] == 14 {
            let (list, _, _) = self.cells(limit(a * 0.42, 4.2, 8.4));
            for q in list.iter() {
                if self.within(q.x, q.y, -1.0) && root(q.x * q.x + q.y * q.y) > self.keep + 0.4 {
                    v.push(*q);
                }
            }
        } else if self.p[0] == 13 {
            let n = self.vaults();
            for i in 1..n {
                let y = -b + i as f64 * 2.0 * b / n as f64;
                for s in [-0.52, 0.52] {
                    if root(s * a * s * a + y * y) > self.keep + 0.4 {
                        v.push(p2(s * a, y));
                    }
                }
            }
        }
        self.columns = v;
    }

    fn columns(&self, m: &mut Model) {
        if self.p[1] == 4 || self.p[1] == 5 {
            return;
        }
        let h = self.h;
        if self.p[0] == 14 {
            // Thin concrete arches run from column to column, both ways.
            m.el(Kind::Vault, "arch");
            let (_, w, d) = self.cells(limit(self.a * 0.42, 4.2, 8.4));
            for q in self.columns.iter() {
                m.drum(Mat::Concrete, q.x, q.y, 0.17, 0.0, h * 0.4, 16);
                for (dx, dy, l) in [(1.0, 0.0, 2.0 * w), (0.0, 1.0, 2.0 * d), (-1.0, 0.0, 2.0 * w), (0.0, -1.0, 2.0 * d)] {
                    let n = 14;
                    let z = |t: f64| h * 0.04 + h * 0.76 * root(1.0 - (1.0 - t) * (1.0 - t));
                    for i in 0..n {
                        let (s, t) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
                        let c = |u: f64, o: f64, g: f64| p3(q.x + dx * u * l * 0.5 - dy * o, q.y + dy * u * l * 0.5 + dx * o, g);
                        m.hexa(Mat::Concrete, [c(s, -0.1, z(s)), c(t, -0.1, z(t)), c(t, 0.1, z(t)), c(s, 0.1, z(s)), c(s, -0.1, h), c(t, -0.1, h), c(t, 0.1, h), c(s, 0.1, h)]);
                    }
                }
            }
            return;
        }
        for (i, q) in self.columns.iter().enumerate() {
            m.el(Kind::Column, "column");
            let r = limit(h * 0.035, 0.18, 0.75);
            match self.p[1] {
                13 => {
                    // A trunk that parts twice before it meets the vaults.
                    let knot = p3(q.x, q.y, h * 0.55);
                    m.lathe([Mat::Granite, Mat::Limestone, Mat::Stone][i % 3], q.x, q.y, &[(r * 1.5, 0.0), (r * 1.15, h * 0.05), (r, h * 0.3), (r * 0.95, h * 0.5)], 16, 0.0, TAU, 0);
                    m.lathe(Mat::Limestone, q.x, q.y, &[(r, h * 0.49), (r * 1.7, h * 0.53), (r * 1.7, h * 0.57), (r * 0.8, h * 0.61)], 16, 0.0, TAU, 1);
                    for k in 0..4 {
                        let g = (k as f64 + 0.5) / 4.0 * TAU;
                        let e = p3(q.x + h * 0.1 * cos(g), q.y + h * 0.1 * sin(g), h * 0.8);
                        m.limb(Mat::Limestone, knot, e, r * 0.55, r * 0.42, 10);
                        for j in 0..3 {
                            let f = g + (j as f64 - 1.0) * 0.8;
                            m.limb(Mat::Limestone, e, p3(e.x + h * 0.09 * cos(f), e.y + h * 0.09 * sin(f), h * 1.03), r * 0.4, r * 0.24, 8);
                        }
                    }
                }
                19 => {
                    // A bundle of shafts, square on the plan.
                    let mat = if self.p[2] == 10 { Mat::Mudbrick } else if self.p[2] == 11 { Mat::Whitewash } else { Mat::Limestone };
                    let w = r * 1.5;
                    m.cube(mat, q.x - w, q.y - w, 0.0, q.x + w, q.y + w, h + 0.3);
                    m.cube(mat, q.x - w * 1.35, q.y - w * 0.55, 0.0, q.x + w * 1.35, q.y + w * 0.55, h + 0.1);
                    m.cube(mat, q.x - w * 0.55, q.y - w * 1.35, 0.0, q.x + w * 0.55, q.y + w * 1.35, h + 0.1);
                }
                20 if self.p[2] == 1 => {
                    let (w, n) = (limit(h * 0.24, 0.6, 1.9), 14);
                    let at = |i: usize, z: f64, o: f64| {
                        let g = i as f64 / n as f64 * TAU + z * o;
                        let k = w * (1.0 + 0.16 * sin(z * 0.7 + q.x));
                        p3(q.x + k * cos(g), q.y + k * sin(g), z)
                    };
                    for i in 0..n {
                        for o in [-0.13, 0.13] {
                            for j in 0..6 {
                                m.limb(Mat::Whitewash, at(i, h * j as f64 / 6.0, o), at(i, h * (j + 1) as f64 / 6.0, o), 0.06, 0.06, 8);
                            }
                        }
                    }
                    for j in 1..6 {
                        let z = h * j as f64 / 6.0;
                        let k = w * (1.0 + 0.16 * sin(z * 0.7 + q.x));
                        m.tube(Mat::Whitewash, q.x, q.y, k - 0.04, k + 0.04, z - 0.04, z + 0.04, 28, 0.0, TAU);
                    }
                    m.tube(Mat::Lamp, q.x, q.y, w * 0.4, w * 0.5, h - 0.05, h - 0.01, 28, 0.0, TAU);
                }
                _ => m.lathe(if self.p[2] == 2 { Mat::Oak } else { Mat::Concrete }, q.x, q.y, &[(r * 1.05, 0.0), (r, h * 0.7), (r * 1.05, max(h * 0.86, h - 2.0)), (r * 1.9, h + self.lift(*q))], 28, 0.0, TAU, 1),
            }
        }
    }
    /// How far a column goes on past the foot of the roof.
    fn lift(&self, q: V2) -> f64 {
        max(0.0, self.top(q.x, q.y) - self.h)
    }
}

// Pieces. Each stands at the origin of the frame that `place` sets.

/// A frame inside another.
fn nested(f: Frame, x: f64, y: f64, z: f64, turn: f64) -> Frame {
    let (c, s) = (cos(turn), sin(turn));
    Frame { x: f.x + f.c * x - f.s * y, y: f.y + f.s * x + f.c * y, z: f.z + z, c: f.c * c - f.s * s, s: f.s * c + f.c * s }
}

fn chair(m: &mut Model, seat: Mat) {
    m.cube(seat, -0.24, -0.22, 0.42, 0.24, 0.24, 0.47);
    m.cube(seat, -0.24, -0.26, 0.47, 0.24, -0.21, 0.86);
    for (x, y) in [(-0.21, -0.2), (0.18, -0.2), (-0.21, 0.18), (0.18, 0.18)] {
        m.cube(Mat::DarkMetal, x, y, 0.0, x + 0.03, y + 0.03, 0.42);
    }
}

/// Faces +y.
fn sofa(m: &mut Model, w: f64, mat: Mat) {
    m.el(Kind::Furniture, "sofa");
    m.cube(Mat::DarkMetal, -w / 2.0 + 0.1, -0.38, 0.0, w / 2.0 - 0.1, 0.38, 0.12);
    soft(m, mat, p3(-w / 2.0, -0.46, 0.12), p3(w / 2.0, 0.46, 0.32), 0.06, 0.0);
    let n = count(w, 0.95);
    for i in 0..n {
        let (x0, x1) = (-w / 2.0 + 0.14 + (w - 0.28) * i as f64 / n as f64, -w / 2.0 + 0.14 + (w - 0.28) * (i + 1) as f64 / n as f64);
        soft(m, mat, p3(x0 + 0.01, -0.28, 0.3), p3(x1 - 0.01, 0.46, 0.48), 0.07, 0.03);
        soft(m, mat, p3(x0 + 0.01, -0.44, 0.44), p3(x1 - 0.01, -0.2, 0.8), 0.09, 0.0);
    }
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.07);
        soft(m, mat, p3(x - 0.08, -0.46, 0.26), p3(x + 0.08, 0.46, 0.62), 0.06, 0.0);
    }
}

fn low_table(m: &mut Model, r: f64) {
    m.el(Kind::Furniture, "low table");
    m.drum(Mat::Marble, 0.0, 0.0, r, 0.32, 0.36, 28);
    m.lathe(Mat::Bronze, 0.0, 0.0, &[(r * 0.5, 0.0), (r * 0.12, 0.16), (r * 0.6, 0.32)], 20, 0.0, TAU, 1);
}

fn round_table(m: &mut Model, r: f64, seats: usize, seat: Mat) {
    m.el(Kind::Furniture, "table");
    m.drum(Mat::Oak, 0.0, 0.0, r, 0.71, 0.75, 28);
    m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.28, 0.0), (0.04, 0.05), (0.04, 0.66), (0.16, 0.71)], 14, 0.0, TAU, 1);
    let was = m.frame;
    m.el(Kind::Furniture, "chair");
    for i in 0..seats {
        let g = (i as f64 + 0.5) / seats as f64 * TAU;
        m.frame = nested(was, (r + 0.28) * cos(g), (r + 0.28) * sin(g), 0.0, g + PI / 2.0);
        chair(m, seat);
    }
    m.frame = was;
}

/// A tub with a plant in it.
fn planter(m: &mut Model, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "plant tub");
    m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.28, 0.0), (0.42, 0.6), (0.36, 0.6), (0.34, 0.5), (0.0, 0.5)], 20, 0.0, TAU, 2);
    for _ in 0..3 {
        m.tuft(rng.range(-0.1, 0.1), rng.range(-0.1, 0.1), 0.5, h, 26, Mat::Leaf, rng);
    }
}

/// A form for a plinth or the middle of a pool.
fn sculpture(m: &mut Model, h: f64, mat: Mat, rng: &mut Rng) {
    m.el(Kind::Ornament, "sculpture");
    match rng.below(4) {
        0 => {
            // A closed ribbon.
            let (k, w) = (rng.range(0.25, 0.45), h * 0.09);
            let mut l = Vec::new();
            for i in 0..73 {
                let t = i as f64 / 72.0 * TAU;
                let r = h * (0.3 + k * 0.3 * cos(3.0 * t));
                l.push(p3(r * cos(2.0 * t), r * sin(2.0 * t), h * 0.5 + h * 0.4 * sin(3.0 * t)));
            }
            pipe(m, mat, &l, &|_| w, 10);
        }
        1 => {
            let mut f = Vec::new();
            for i in 0..29 {
                let t = i as f64 / 28.0;
                f.push((h * 0.17 * (0.25 + sin(t * PI) * (0.7 + 0.5 * sin(t * 19.0))), h * t));
            }
            m.lathe(mat, 0.0, 0.0, &f, 28, 0.0, TAU, 1);
        }
        2 => {
            for i in 0..14 {
                let t = i as f64 / 14.0;
                let g = t * PI * 1.2;
                let (x, y) = (h * 0.22 * (1.0 - t * 0.5) * cos(g), h * 0.22 * (1.0 - t * 0.5) * sin(g));
                m.bar(mat, p3(-x, -y, h * t + 0.02), p3(x, y, h * t + 0.02), h * 0.07, h * 0.07);
            }
        }
        _ => {
            let mut f = Vec::new();
            for i in 0..17 {
                let t = i as f64 / 16.0 * PI;
                f.push((max(0.0, h * 0.42 * sin(t)), h * 0.42 * (1.0 - cos(t))));
            }
            m.lathe(mat, 0.0, 0.0, &f, 36, 0.0, TAU, 1);
        }
    }
}

/// A picture that hangs at `z`, its back on y = 0, and looks along +y.
fn picture(m: &mut Model, w: f64, h: f64, z: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "painting");
    m.cube(Mat::DarkTimber, -w / 2.0 - 0.05, 0.0, z - 0.05, w / 2.0 + 0.05, 0.05, z + h + 0.05);
    m.cube(Mat::Linen, -w / 2.0, 0.05, z, w / 2.0, 0.055, z + h);
    let mats = [Mat::RedPaint, Mat::SignBlue, Mat::Gold, Mat::DarkMetal, Mat::GlazedTile, Mat::Linen, Mat::Leather];
    for k in 0..5 {
        let (u, v) = (rng.range(-0.46, 0.2) * w, rng.range(0.04, 0.6) * h);
        let (p, q) = (rng.range(0.12, 0.6) * w, rng.range(0.08, 0.5) * h);
        m.cube(mats[rng.below(7)], u, 0.055, z + v, min(u + p, w * 0.48), 0.057 + k as f64 * 0.001, z + min(v + q, h * 0.97));
    }
}

/// A bridge between two points at one height, with glass at its sides.
fn bridge(m: &mut Model, a: V2, b: V2, z: f64, w: f64) {
    let l = along(a, b);
    m.el(Kind::Bridge, "bridge");
    m.block(Mat::FloorWood, &l, 0.0, l.l, -w / 2.0, w / 2.0, z - 0.05, z + 0.02);
    m.block(Mat::Whitewash, &l, 0.0, l.l, -w / 2.0, w / 2.0, z - 0.4, z - 0.05);
    m.el(Kind::Railing, "bridge guard");
    m.check("guard.height", 1.1, 1.067, false);
    for s in [-1.0, 1.0] {
        let v = s * (w / 2.0 - 0.04);
        m.block(Mat::Glass, &l, 0.0, l.l, v - 0.01, v + 0.01, z + 0.02, z + 1.09);
        m.block(Mat::Steel, &l, 0.0, l.l, v - 0.03, v + 0.03, z + 1.09, z + 1.13);
    }
}

fn globe(m: &mut Model, mat: Mat, c: V3, r: f64, flat: f64) {
    let mut f = Vec::new();
    for i in 0..9 {
        let t = i as f64 / 8.0 * PI;
        f.push((max(0.0, r * sin(t)), c.z - r * flat * cos(t)));
    }
    m.lathe(mat, c.x, c.y, &f, 14, 0.0, TAU, 1);
}

impl Hall {
    /// The roof as seen from below, where something may hang from it.
    fn over(&self, x: f64, y: f64) -> f64 {
        let s = min(1.0, root(x * x / self.a / self.a + y * y / self.b / self.b));
        match self.p[1] {
            0 if !self.round() => {
                let (u, v) = (x / self.a, y / self.b);
                self.h + self.rise * root(max(0.0, (1.0 - u * u) * (1.0 - v * v * v * v)))
            }
            0 | 10 | 14 => self.h + self.rise * (1.0 - s * s),
            21 => self.h + self.rise * root(1.0 - s * s),
            11 => self.h + self.rise * (1.0 - s),
            12 | 13 => self.h,
            22 => max(1.0, (self.h + self.rise) * 0.8 * (1.0 - if x < 0.0 { -x } else { x } / self.a)),
            _ => self.top(x, y),
        }
    }
    /// Half the width and length of the open middle.
    fn open(&self) -> (f64, f64) {
        let d = if self.n > 0 { self.deep + if self.p[0] == 4 { self.a * 0.4 } else if self.p[0] == 5 { self.a * 0.1 } else { 0.0 } } else { 0.0 };
        (max(self.a - d, self.a * 0.3), max(self.b - d, self.b * 0.3))
    }

    fn lights(&self, m: &mut Model, rng: &mut Rng) {
        let (a, b) = self.open();
        let kind = self.p[5];
        m.el(Kind::Ornament, "lights");
        let hang = |x: f64, y: f64, share: f64| limit(self.over(x, y) * share, 2.7, max(2.7, self.over(x, y) - 0.5));
        match kind {
            1 => {
                let n = if self.b > self.a * 1.5 { count(self.b, self.a) } else { 1 };
                for k in 0..n {
                    let y = if n == 1 { 0.0 } else { lerp(-b, b, (k as f64 + 0.5) / n as f64) };
                    for (j, s) in [0.5, 0.36, 0.22].iter().enumerate() {
                        let r = min(a, b) * s;
                        let z = hang(0.0, y, 0.6 + 0.1 * j as f64);
                        let g = rng.range(0.0, TAU);
                        let (x, v) = (a * 0.08 * cos(g), y + a * 0.08 * sin(g));
                        m.tube(Mat::DarkMetal, x, v, r, r + 0.12, z + 0.05, z + 0.16, 72, 0.0, TAU);
                        m.tube(Mat::Lamp, x, v, r + 0.01, r + 0.11, z, z + 0.05, 72, 0.0, TAU);
                        for i in 0..3 {
                            let q = g + i as f64 / 3.0 * TAU;
                            let (p, w) = (x + r * cos(q), v + r * sin(q));
                            cable(m, Mat::Steel, p3(p, w, z), p3(p, w, self.over(p, w)), 0.012);
                        }
                    }
                }
            }
            2 | 6 => {
                let r = if kind == 2 { limit(a * 0.022, 0.11, 0.35) } else { limit(a * 0.05, 0.25, 0.8) };
                let (list, _, _) = self.cells(limit(a * 0.36, 1.9, 7.0));
                for q in list.iter() {
                    let (x, y) = (q.x * a / self.a, q.y * b / self.b);
                    if !self.within(x, y, -1.0) || root(x * x + y * y) < self.keep * 0.8 {
                        continue;
                    }
                    let z = hang(x, y, rng.range(0.55, 0.8));
                    globe(m, if kind == 2 { Mat::Lamp } else { Mat::Linen }, p3(x, y, z), r, if kind == 2 { 1.0 } else { rng.range(0.6, 1.1) });
                    if kind == 6 {
                        globe(m, Mat::Lamp, p3(x, y, z), r * 0.45, 1.0);
                        for i in 0..5 {
                            let t = i as f64 / 4.0 - 0.5;
                            m.tube(Mat::Oak, x, y, r * 1.005 * root(1.0 - t * t * 1.6), r * 1.02 * root(1.0 - t * t * 1.6) + 0.008, z + t * r * 1.4, z + t * r * 1.4 + 0.012, 14, 0.0, TAU);
                        }
                    }
                    cable(m, Mat::DarkMetal, p3(x, y, z + r * 0.8), p3(x, y, self.over(x, y)), 0.008);
                }
            }
            3 => {
                let n = count(2.0 * a, limit(a * 0.35, 1.8, 6.0));
                for i in 0..n {
                    let x = lerp(-a, a, (i as f64 + 0.5) / n as f64);
                    let k = count(2.0 * b, 6.0);
                    for j in 0..k {
                        let y = lerp(-b, b, (j as f64 + 0.5) / k as f64);
                        let l = b / k as f64 * 0.86;
                        if self.within(x, y + l, -0.3) && self.within(x, y - l, -0.3) && (x * x + y * y > self.keep * self.keep) {
                            let z = hang(x, y, 0.8);
                            m.cube(Mat::DarkMetal, x - 0.04, y - l, z, x + 0.04, y + l, z + 0.08);
                            m.cube(Mat::Lamp, x - 0.03, y - l, z - 0.02, x + 0.03, y + l, z);
                            for s in [-0.8, 0.8] {
                                cable(m, Mat::Steel, p3(x, y + s * l, z), p3(x, y + s * l, self.over(x, y + s * l)), 0.006);
                            }
                        }
                    }
                }
            }
            4 => {
                let n = limit(a * b * 1.2, 80.0, 900.0) as usize;
                for _ in 0..n {
                    let (x, y) = (rng.range(-a, a) * 0.92, rng.range(-b, b) * 0.92);
                    if !self.within(x, y, -0.5) {
                        continue;
                    }
                    let z = hang(x, y, rng.range(0.6, 0.95));
                    m.lathe(Mat::Lamp, x, y, &[(0.0, z - 0.05), (0.045, z), (0.0, z + 0.05)], 6, 0.0, TAU, 1);
                    cable(m, Mat::Steel, p3(x, y, z), p3(x, y, self.over(x, y)), 0.004);
                }
            }
            5 => {
                if (self.p[0] == 11 || self.p[0] == 12) && self.p[1] == 20 {
                    for k in 0..3 {
                        let (x, y) = (a * (0.3 + 0.16 * k as f64), b * (0.3 + 0.14 * k as f64));
                        let z = self.h - 0.06 - 0.05 * k as f64;
                        for (p, q, s, t) in [(-x, -y, x, 0.14 - y), (-x, y - 0.14, x, y), (-x, -y, 0.14 - x, y), (x - 0.14, -y, x, y)] {
                            m.cube(Mat::Oak, p, q, z - 0.1, s, t, z);
                            if k < 2 {
                                let g = 0.05;
                                m.cube(Mat::Lamp, p + g, q + g, z, s - g, t - g, z + 0.03);
                            }
                        }
                    }
                }
                if self.n == 0 && ![11, 12, 22].contains(&self.p[1]) {
                    self.band(m, Mat::Whitewash, &self.ring(0.02, 1.5, self.h - 0.5), &self.ring(0.32, 1.5, self.h - 0.5));
                    self.band(m, Mat::Whitewash, &self.ring(0.32, 1.5, self.h - 0.5), &self.ring(0.32, 1.5, self.h - 0.3));
                    self.band(m, Mat::Lamp, &self.ring(0.06, 1.5, self.h - 0.46), &self.ring(0.22, 1.5, self.h - 0.46));
                }
            }
            7 => {
                for s in [-0.45, 0.45] {
                    let (x, z) = (s * a, hang(s * a, 0.0, 0.82));
                    m.cube(Mat::DarkMetal, x - 0.025, -b * 0.9, z, x + 0.025, b * 0.9, z + 0.05);
                    for k in 0..count(1.7 * b, 1.6) {
                        let y = -b * 0.85 + k as f64 * 1.6;
                        let g = rng.range(-0.3, 0.3);
                        m.limb(Mat::DarkMetal, p3(x, y, z - 0.04), p3(x + s * 0.3, y + g * 0.3, z - 0.24), 0.05, 0.05, 10);
                        m.limb(Mat::Lamp, p3(x + s * 0.3, y + g * 0.3, z - 0.24), p3(x + s * 0.31, y + g * 0.31, z - 0.247), 0.042, 0.042, 10);
                        if k % 4 == 0 {
                            cable(m, Mat::Steel, p3(x, y, z), p3(x, y, self.over(x, y)), 0.008);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // What the room is for.

    fn stock(&self, m: &mut Model, rng: &mut Rng) {
        let cloth = [Mat::Fabric, Mat::Leather, Mat::Linen, Mat::RedPaint, Mat::DarkMetal][rng.below(5)];
        let mut n = 0;
        if self.p[0] == 6 {
            return self.terraces(m, cloth, rng);
        }
        if self.p[0] == 12 {
            // The seat that lines the sunken floor.
            let d = min(self.a, self.b) * 0.36 + 1.2;
            m.el(Kind::Furniture, "lounge seat");
            for (u, v, z0, z1) in [(0.02, 0.02, -0.6, 0.12), (0.02, 0.28, 0.12, 0.12), (0.28, 0.28, 0.12, -0.18), (0.28, 0.95, -0.18, -0.18), (0.95, 0.95, -0.18, -0.6)] {
                self.band(m, cloth, &self.ring(d + u, 1.0, z0), &self.ring(d + v, 1.0, z1));
            }
            m.place(0.0, 0.0, -0.6, 0.0);
            if self.keep < 0.5 {
                low_table(m, 0.8);
            }
            m.place(0.0, 0.0, 0.0, 0.0);
        }
        match self.p[6] {
            0 => {
                for q in self.places(5.4, 3.4, 60).iter() {
                    m.place(q.x, q.y, 0.0, 0.0);
                    if n % 3 == 2 {
                        let f = |u: f64, z: f64, d: f64| p3(-1.8 + u * 3.6, d, z);
                        let g = |u: f64, z: f64, d: f64| p3(1.8 - u * 3.6, -d, z);
                        self.books(m, &f, 3.6, 0.08, 2.0, 0.38, rng);
                        self.books(m, &g, 3.6, 0.08, 2.0, 0.38, rng);
                    } else {
                        m.el(Kind::Furniture, "reading table");
                        m.cube(Mat::Oak, -1.8, -0.55, 0.7, 1.8, 0.55, 0.75);
                        m.cube(Mat::DarkMetal, -1.6, -0.4, 0.0, -1.54, 0.4, 0.7);
                        m.cube(Mat::DarkMetal, 1.54, -0.4, 0.0, 1.6, 0.4, 0.7);
                        for x in [-0.9, 0.9] {
                            m.cube(Mat::Bronze, x - 0.01, -0.01, 0.75, x + 0.01, 0.01, 1.1);
                            m.cube(Mat::Bronze, x - 0.28, -0.08, 1.1, x + 0.28, 0.08, 1.14);
                            m.cube(Mat::Lamp, x - 0.26, -0.06, 1.085, x + 0.26, 0.06, 1.1);
                        }
                        m.el(Kind::Furniture, "chair");
                        for i in 0..4 {
                            for s in [-1.0, 1.0] {
                                m.place(q.x - 1.35 + i as f64 * 0.9, q.y + s * 0.8, 0.0, if s > 0.0 { PI } else { 0.0 });
                                chair(m, cloth);
                            }
                        }
                    }
                    n += 1;
                }
            }
            1 => {
                for q in self.places(6.2, 5.2, 48).iter() {
                    let turn = [0.0, PI / 2.0][rng.below(2)];
                    m.place(q.x, q.y, 0.0, turn);
                    if n % 3 == 0 && self.h > 3.0 {
                        let w = rng.range(2.6, 4.0);
                        m.el(Kind::Partition, "display wall");
                        m.cube(Mat::Partition, -w / 2.0, -0.18, 0.0, w / 2.0, 0.18, 2.9);
                        for s in [0.0, PI] {
                            m.place(q.x, q.y, 0.0, turn + s);
                            m.frame = nested(m.frame, 0.0, 0.18, 0.0, 0.0);
                            picture(m, w * rng.range(0.4, 0.7), rng.range(1.0, 1.7), 0.95, rng);
                        }
                    } else if n % 3 == 1 {
                        m.el(Kind::Furniture, "plinth");
                        m.cube(Mat::Partition, -0.4, -0.4, 0.0, 0.4, 0.4, 0.95);
                        m.place(q.x, q.y, 0.95, turn);
                        sculpture(m, rng.range(0.7, 1.2), [Mat::Bronze, Mat::Marble, Mat::Gold, Mat::DarkMetal][rng.below(4)], rng);
                    } else {
                        m.el(Kind::Furniture, "bench");
                        soft(m, Mat::Leather, p3(-0.9, -0.3, 0.28), p3(0.9, 0.3, 0.46), 0.05, 0.01);
                        m.cube(Mat::Oak, -0.8, -0.22, 0.0, 0.8, 0.22, 0.28);
                    }
                    n += 1;
                }
            }
            2 => {
                let from = self.b * 0.42;
                m.el(Kind::Slab, "stage");
                let w = self.a * if self.round() { 0.62 } else { 0.84 };
                m.cube(Mat::FloorWood, -w, from + 1.2, 0.0, w, self.b * if self.round() { 0.85 } else { 0.97 }, 0.95);
                self.players(m, 0.0, (from + self.b * 0.9) * 0.5 + 0.4, 0.95, min(w, self.b * 0.24));
                m.el(Kind::Furniture, "seats");
                for q in self.places(0.62, 1.05, 1500).iter() {
                    if q.y < from - 0.6 {
                        self.stall(m, q.x, q.y, 0.0, PI / 2.0, cloth);
                    }
                }
            }
            3 => {
                for q in self.places(6.0, 5.0, 50).iter() {
                    m.place(q.x, q.y, 0.0, 0.0);
                    if n % 6 == 4 {
                        m.el(Kind::Furniture, "information screen");
                        m.cube(Mat::DarkMetal, -1.7, -0.12, 0.0, -1.5, 0.12, 3.2);
                        m.cube(Mat::DarkMetal, 1.5, -0.12, 0.0, 1.7, 0.12, 3.2);
                        m.cube(Mat::Screen, -1.7, -0.14, 1.9, 1.7, 0.14, 3.3);
                        for k in 0..7 {
                            for s in [-0.15, 0.142] {
                                m.cube(Mat::Lamp, -1.5, s, 2.02 + k as f64 * 0.17, -1.5 + rng.range(1.2, 2.9), s + 0.008, 2.07 + k as f64 * 0.17);
                            }
                        }
                    } else {
                        m.el(Kind::Furniture, "row of seats");
                        for s in [-1.0, 1.0] {
                            m.place(q.x, q.y, 0.0, if s > 0.0 { 0.0 } else { PI });
                            for i in 0..6 {
                                let x = -1.8 + i as f64 * 0.62;
                                soft(m, cloth, p3(x, 0.12, 0.38), p3(x + 0.55, 0.62, 0.46), 0.03, 0.0);
                                m.cube(cloth, x, 0.06, 0.46, x + 0.55, 0.11, 0.92);
                            }
                            m.cube(Mat::Chrome, -1.8, 0.28, 0.32, 1.9, 0.36, 0.38);
                            m.cube(Mat::Chrome, -1.4, 0.3, 0.0, -1.34, 0.36, 0.32);
                            m.cube(Mat::Chrome, 1.4, 0.3, 0.0, 1.46, 0.36, 0.32);
                        }
                    }
                    n += 1;
                }
            }
            5 => {
                let to = self.b - max(3.6, self.b * 0.16);
                m.el(Kind::Furniture, "pew");
                let wide = min(self.a * if self.columns.len() > 0 { 0.42 } else { 0.84 }, 9.0);
                for k in 0..count((to + self.b * 0.8 - 2.0) * if self.round() { 0.8 } else { 1.0 }, 1.0) {
                    let y = to - 2.4 - k as f64;
                    let s = if self.round() { root(max(0.0, 1.0 - y * y / self.b / self.b)) } else { 1.0 };
                    let w = min(if self.p[7] == 17 { min(wide, self.a * 0.4) } else { wide }, self.a * 0.86 * s);
                    if w < 2.0 {
                        continue;
                    }
                    for s in [-1.0, 1.0] {
                        let (x0, x1) = (min(s * 0.95, s * w), max(s * 0.95, s * w));
                        m.cube(Mat::DarkTimber, x0, y, 0.4, x1, y + 0.42, 0.44);
                        m.cube(Mat::DarkTimber, x0, y - 0.04, 0.44, x1, y, 0.86);
                        m.cube(Mat::DarkTimber, x0, y - 0.04, 0.0, x0 + 0.05, y + 0.42, 0.86);
                        m.cube(Mat::DarkTimber, x1 - 0.05, y - 0.04, 0.0, x1, y + 0.42, 0.86);
                    }
                }
                m.el(Kind::Slab, "sanctuary step");
                let w = self.a * if self.round() { 0.45 } else { 0.8 };
                m.cube(self.ground(), -w, to - 0.8, 0.0, w, self.b - 0.4, 0.16);
                m.cube(self.ground(), -w * 0.9, to, 0.16, w * 0.9, self.b - 0.4, 0.32);
                m.el(Kind::Furniture, "altar");
                m.cube(Mat::Marble, -1.1, to + 1.0, 0.32, 1.1, to + 1.8, 1.27);
                m.cube(Mat::Linen, -0.5, to + 0.98, 0.7, 0.5, to + 1.0, 1.275);
                for x in [-0.8, 0.8] {
                    m.drum(Mat::Linen, x, to + 1.4, 0.035, 1.27, 1.6, 10);
                    m.drum(Mat::Lamp, x, to + 1.4, 0.02, 1.6, 1.65, 8);
                }
            }
            4 | 6 => {
                m.el(Kind::Furniture, "reception");
                if self.a > 7.0 && self.free(self.a * 0.5, -self.b * 0.3, 2.2) {
                    m.place(self.a * 0.5, -self.b * 0.3, 0.0, 0.0);
                    m.tube(Mat::Oak, 0.0, 0.0, 1.5, 1.95, 0.08, 1.02, 48, 0.0, TAU);
                    m.tube(Mat::Marble, 0.0, 0.0, 1.4, 2.05, 1.02, 1.07, 48, 0.0, TAU);
                    m.tube(Mat::Lamp, 0.0, 0.0, 1.9, 1.94, 0.02, 0.08, 48, 0.0, TAU);
                }
                for q in self.places(6.4, 6.0, 26).iter() {
                    if dist2(*q, p2(self.a * 0.5, -self.b * 0.3)) < 4.4 {
                        continue;
                    }
                    m.place(q.x, q.y, 0.0, rng.below(4) as f64 * PI / 2.0);
                    let was = m.frame;
                    m.el(Kind::Furniture, "rug");
                    m.cube(Mat::Rug, -2.3, -1.9, 0.0, 2.3, 1.9, 0.012);
                    low_table(m, 0.6);
                    let c = if n % 2 == 0 { cloth } else { Mat::Linen };
                    m.frame = nested(was, 0.0, -1.45, 0.0, 0.0);
                    sofa(m, 2.5, c);
                    for (x, g) in [(-1.75, -1.2), (1.75, 1.2)] {
                        m.frame = nested(was, x, 0.6, 0.0, g);
                        sofa(m, 0.86, Mat::Leather);
                    }
                    m.frame = nested(was, 2.0, -1.9, 0.0, 0.0);
                    planter(m, 1.5, rng);
                    n += 1;
                }
            }
            7 => {
                for q in self.places(2.7, 2.6, 110).iter() {
                    m.place(q.x, q.y, 0.0, rng.range(0.0, PI));
                    round_table(m, 0.45 + 0.15 * (n % 2) as f64, 4, cloth);
                    m.drum(Mat::Lamp, 0.0, 0.0, 0.03, 0.75, 0.83, 8);
                    n += 1;
                }
            }
            8 => {
                for q in self.places(3.6, 3.2, 120).iter() {
                    m.place(q.x, q.y, 0.0, 0.0);
                    m.el(Kind::Furniture, "desk");
                    m.cube(Mat::Oak, -1.6, -0.75, 0.71, 1.6, 0.75, 0.74);
                    m.cube(Mat::Fabric, -1.6, -0.02, 0.74, 1.6, 0.02, 1.12);
                    for x in [-1.5, 1.44] {
                        m.cube(Mat::Whitewash, x, -0.7, 0.0, x + 0.06, 0.7, 0.71);
                    }
                    for x in [-0.8, 0.8] {
                        for s in [-1.0, 1.0] {
                            m.cube(Mat::Screen, x - 0.3, s * 0.24 - 0.015, 0.9, x + 0.3, s * 0.24 + 0.015, 1.25);
                            m.cube(Mat::DarkMetal, x - 0.08, s * 0.24 - 0.06, 0.74, x + 0.08, s * 0.24 + 0.06, 0.9);
                            m.place(q.x + x, q.y + s * 1.05, 0.0, if s > 0.0 { PI } else { 0.0 });
                            chair(m, cloth);
                            m.place(q.x, q.y, 0.0, 0.0);
                        }
                    }
                }
            }
            9 => {
                m.el(Kind::Slab, "pool");
                let (w, l) = (self.a * 0.5, self.b * 0.55);
                if self.keep < w {
                    m.cube(Mat::Tile, -w - 0.4, -l - 0.4, 0.0, w + 0.4, l + 0.4, 0.28);
                    m.el(Kind::Terrain, "water");
                    m.cube(Mat::Water, -w, -l, 0.28, w, l, 0.3);
                }
                m.el(Kind::Furniture, "lounger");
                for k in 0..count(2.0 * self.b * 0.7, 1.7) {
                    for s in [-1.0, 1.0] {
                        let (x, y) = (s * self.a * 0.78, -self.b * 0.7 + k as f64 * 1.7);
                        if self.free(x, y, 0.9) {
                            m.place(x, y, 0.0, s * PI / 2.0);
                            soft(m, Mat::Linen, p3(-0.33, -0.95, 0.26), p3(0.33, 0.6, 0.38), 0.04, 0.0);
                            m.bar(Mat::Linen, p3(0.0, -0.5, 0.42), p3(0.0, -1.0, 0.75), 0.64, 0.08);
                            m.cube(Mat::Oak, -0.3, -0.8, 0.0, 0.3, 0.5, 0.26);
                        }
                    }
                }
            }
            10 => {
                for q in self.places(4.2, 4.2, 70).iter() {
                    let (x, y) = (q.x + rng.range(-0.5, 0.5), q.y + rng.range(-0.5, 0.5));
                    m.el(Kind::Slab, "planting bed");
                    let r = rng.range(1.4, 2.0);
                    m.tube(Mat::Stone, x, y, r, r + 0.14, 0.0, 0.42, 24, 0.0, TAU);
                    m.drum(Mat::Earth, x, y, r, 0.0, 0.36, 24);
                    if self.over(x, y) > 5.0 && n % 2 == 0 {
                        let near = dist2(p2(x, y), p2(self.eye[0], self.eye[1])) < 30.0;
                        let sort = [0, 2, 2, 2][rng.below(4)];
                        m.leaves = if sort == 2 && near { 1100 } else { 260 };
                        m.tree(x, y, 0.4, min(self.over(x, y) * 0.62, rng.range(4.0, 11.0)), sort, rng);
                        m.leaves = 0;
                    }
                    for _ in 0..34 {
                        let (g, d) = (rng.range(0.0, TAU), r * root(rng.unit()) * 0.92);
                        if rng.chance(0.6) {
                            m.tuft(x + d * cos(g), y + d * sin(g), 0.36, rng.range(0.5, 1.5), 16, Mat::Leaf, rng);
                        } else {
                            m.el(Kind::Tree, "low planting");
                            bush(m, p3(x + d * cos(g), y + d * sin(g), 0.3), rng.range(0.12, 0.3), rng);
                        }
                    }
                    n += 1;
                }
            }
            11 => {
                if !self.round() {
                    self.train(m, rng);
                }
                m.el(Kind::Furniture, "platform bench");
                for k in 0..count(2.0 * self.b * 0.8, 9.0) {
                    let y = -self.b * 0.75 + k as f64 * 9.0;
                    if root(y * y) > self.keep + 1.5 {
                        m.cube(Mat::Oak, -0.3, y - 1.2, 0.4, 0.3, y + 1.2, 0.46);
                        m.cube(Mat::DarkMetal, -0.2, y - 0.9, 0.0, 0.2, y - 0.8, 0.4);
                        m.cube(Mat::DarkMetal, -0.2, y + 0.8, 0.0, 0.2, y + 0.9, 0.4);
                        m.cube(Mat::DarkMetal, -0.06, y + 3.0, 0.0, 0.06, y + 3.12, 2.2);
                        m.cube(Mat::SignBlue, -0.05, y + 2.3, 1.2, 0.05, y + 3.9, 2.2);
                    }
                }
            }
            12 => {
                for q in self.places(6.6, 6.8, 24).iter() {
                    m.el(Kind::Slab, "car stand");
                    m.drum(Mat::Whitewash, q.x, q.y, 2.9, 0.0, 0.14, 56);
                    m.tube(Mat::Lamp, q.x, q.y, 2.9, 2.93, 0.03, 0.07, 56, 0.0, TAU);
                    let g = rng.range(0.0, TAU);
                    m.place(q.x, q.y, 0.14, g);
                    m.frame = nested(m.frame, -0.0, -2.25, 0.0, 0.0);
                    car(m, [Mat::CarPaint, Mat::RedPaint, Mat::Chrome, Mat::DarkMetal, Mat::Whitewash][rng.below(5)]);
                }
            }
            13 => self.home(m, cloth, rng),
            _ => {
                for q in self.places(9.0, 12.0, 8).iter() {
                    m.place(q.x, q.y, 0.0, 0.0);
                    m.el(Kind::Furniture, "bench");
                    soft(m, Mat::Leather, p3(-1.0, -0.3, 0.28), p3(1.0, 0.3, 0.46), 0.05, 0.01);
                    m.cube(Mat::Steel, -0.8, -0.2, 0.0, 0.8, 0.2, 0.28);
                }
            }
        }
        m.place(0.0, 0.0, 0.0, 0.0);
    }

    fn stall(&self, m: &mut Model, x: f64, y: f64, z: f64, turn: f64, mat: Mat) {
        // `turn` is the way that the seat looks.
        let (c, s) = (cos(turn), sin(turn));
        let at = |u: f64, v: f64, h: f64| p3(x + c * v + s * u, y + s * v - c * u, z + h);
        let part = |m: &mut Model, u: f64, v0: f64, v1: f64, h0: f64, h1: f64| {
            m.hexa(mat, [at(u, v0, h0), at(-u, v0, h0), at(-u, v1, h0), at(u, v1, h0), at(u, v0 - 0.04, h1), at(-u, v0 - 0.04, h1), at(-u, v1, h1), at(u, v1, h1)]);
        };
        part(m, 0.26, -0.22, 0.24, 0.28, 0.46);
        part(m, 0.26, -0.3, -0.2, 0.3, 0.95);
    }

    fn players(&self, m: &mut Model, x: f64, y: f64, z: f64, r: f64) {
        m.el(Kind::Furniture, "grand piano");
        m.place(x, y - r * 0.35, z, 0.0);
        let mut l = Vec::new();
        for (u, v) in [(-1.3, -0.75), (0.2, -0.75), (0.95, -0.55), (1.25, -0.1), (1.0, 0.3), (0.3, 0.45), (-0.4, 0.75), (-1.3, 0.75)] {
            l.push(p2(u, v));
        }
        m.prism(Mat::Rubber, &l, 0.62, 0.98);
        m.cube(Mat::Linen, -1.46, -0.65, 0.7, -1.3, 0.65, 0.74);
        for (u, v) in [(-1.1, -0.55), (-1.1, 0.55), (0.9, -0.1)] {
            m.drum(Mat::Rubber, u, v, 0.05, 0.0, 0.62, 10);
        }
        m.el(Kind::Furniture, "chair");
        for k in 1..4 {
            let d = r * (0.3 + 0.22 * k as f64);
            for i in 0..count(d * PI, 1.2) {
                let g = (i as f64 + 0.5) / count(d * PI, 1.2) as f64 * PI;
                m.place(x + d * cos(g), y + d * sin(g) * 0.7, z, g + PI / 2.0);
                chair(m, Mat::DarkTimber);
            }
        }
        m.place(0.0, 0.0, 0.0, 0.0);
    }

    /// Blocks of seats that climb away from the stage on every side.
    fn terraces(&self, m: &mut Model, cloth: Mat, rng: &mut Rng) {
        let stage = min(self.a, self.b) * 0.3;
        m.el(Kind::Slab, "stage");
        m.drum(Mat::FloorWood, 0.0, 0.0, stage, 0.0, 0.8, 48);
        self.players(m, 0.0, -stage * 0.1, 0.8, stage * 0.85);
        let blocks = 11;
        for k in 0..blocks {
            let (g0, g1) = (k as f64 / blocks as f64 * TAU, (k + 1) as f64 / blocks as f64 * TAU);
            let up = rng.range(0.0, 1.6) + if k % 2 == 0 { 0.6 } else { 0.0 };
            let mid = (g0 + g1) / 2.0;
            // The way out to the wall along this block.
            let mut far = stage;
            while self.within(far * cos(mid), far * sin(mid), -0.6) && far < 80.0 {
                far += 0.25;
            }
            let rows = ((far - stage - 1.4) / 0.95) as usize;
            for j in 0..rows {
                let r = stage + 1.4 + j as f64 * 0.95;
                // A step up in the middle parts the block in two.
                let half = j > rows / 2;
                let shift = if half { (g1 - g0) / 4.0 } else { 0.0 };
                let z = up * smooth(j as f64 / 3.0) + 0.24 * j as f64 + if half { 1.1 } else { 0.0 };
                let (a0, a1) = (g0 + shift + 0.55 / r, g1 + shift - 0.55 / r);
                m.el(Kind::Slab, "seat terrace");
                m.tube(Mat::FloorWood, 0.0, 0.0, r - 0.45, r + 0.5, max(0.0, z - 0.9), z, 10, a0, a1);
                if j == 0 || j == rows / 2 + 1 {
                    // The front of each block is a low folded wall.
                    m.el(Kind::Wall, "terrace front");
                    m.tube(Mat::Whitewash, 0.0, 0.0, r - 0.62, r - 0.46, max(0.0, z - 2.4), z + 0.82, 10, a0, a1);
                }
                m.el(Kind::Furniture, "seats");
                let n = ((a1 - a0) * r / 0.58) as usize;
                for i in 0..n {
                    let g = lerp(a0, a1, (i as f64 + 0.5) / n as f64);
                    if self.within(r * cos(g), r * sin(g), -0.5) {
                        self.stall(m, r * cos(g), r * sin(g), z, g + PI, cloth);
                    }
                }
                m.el(Kind::Stair, "aisle steps");
                for i in 0..2 {
                    m.tube(Mat::Slate, 0.0, 0.0, r - 0.45 + i as f64 * 0.475, r + 0.03 + i as f64 * 0.475, max(0.0, z - 0.5), z + 0.12 * i as f64 - 0.06, 2, g1 + shift - 0.55 / r, g1 + shift + 0.55 / r);
                }
            }
        }
        // Reflectors hang over the players.
        m.el(Kind::Ornament, "sound reflector");
        let z = self.h * 0.7;
        for k in 0..9 {
            let (g, r) = (k as f64 / 8.0 * TAU, if k == 8 { 0.0 } else { stage * 0.62 });
            let (x, y) = (r * cos(g), r * sin(g));
            m.lathe(Mat::Oak, x, y, &[(0.0, z - 0.3), (stage * 0.16, z - 0.2), (stage * 0.26, z), (0.0, z + 0.05)], 24, 0.0, TAU, 1);
            m.tube(Mat::Lamp, x, y, stage * 0.05, stage * 0.08, z - 0.32, z - 0.28, 20, 0.0, TAU);
            cable(m, Mat::Steel, p3(x, y, z), p3(x, y, self.over(x, y)), 0.012);
        }
    }

    fn train(&self, m: &mut Model, rng: &mut Rng) {
        let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let x = s * (self.a - 1.85);
        m.el(Kind::Furniture, "train");
        let l = 22.0;
        for k in 0..count(2.0 * self.b * 0.7, l) {
            let y = self.b * 0.95 - l * (k + 1) as f64;
            let y0 = max(y, -self.b * 0.5);
            let y1 = y + l - 0.5;
            if y1 < y0 + 4.0 {
                continue;
            }
            m.cube(Mat::Steel, x - 1.3, y0, -0.7, x + 1.3, y1, 0.95);
            m.cube(Mat::Glazing, x - 1.28, y0 + 0.1, 0.95, x + 1.28, y1 - 0.1, 1.85);
            m.cube(Mat::Steel, x - 1.3, y0, 1.85, x + 1.3, y1, 2.55);
            m.cube(Mat::SignBlue, x - 1.31, y0, 0.2, x + 1.31, y1, 0.34);
            for i in 0..count(y1 - y0, 4.2) {
                let v = y0 + 1.6 + i as f64 * 4.2;
                if v + 1.4 < y1 {
                    m.cube(Mat::RedPaint, x - 1.32, v, 0.02, x + 1.32, v + 1.4, 2.0);
                    m.cube(Mat::Glazing, x - 1.33, v + 0.15, 0.95, x + 1.33, v + 0.62, 1.8);
                    m.cube(Mat::Glazing, x - 1.33, v + 0.78, 0.95, x + 1.33, v + 1.25, 1.8);
                }
            }
        }
    }

    fn home(&self, m: &mut Model, cloth: Mat, rng: &mut Rng) {
        let (a, b) = (self.a, self.b);
        // Sitting in front, eating beyond, cooking along the far wall.
        m.el(Kind::Furniture, "rug");
        let y = -b * 0.25;
        let sunk = self.p[0] == 12;
        if !sunk && self.keep < 1.0 {
            m.cube(Mat::Rug, -2.1, y - 1.7, 0.0, 2.1, y + 1.7, 0.015);
            m.place(0.0, y - 1.6, 0.0, 0.0);
            sofa(m, 3.0, cloth);
            m.place(-2.0, y + 0.1, 0.0, -PI / 2.0);
            sofa(m, 2.2, cloth);
            m.place(1.9, y + 0.4, 0.0, PI / 2.0 + 0.3);
            sofa(m, 0.86, Mat::Leather);
            m.place(0.1, y + 0.1, 0.0, 0.0);
            low_table(m, 0.55);
        }
        m.place(if self.p[2] == 9 || self.p[2] == 15 { a * 0.42 } else { -a * 0.42 }, b * if self.p[2] == 9 || self.p[2] == 15 { 0.3 } else { 0.48 }, 0.0, 0.0);
        m.table(-1.3, -0.5, 0.0, 2.6, 1.0, 8);
        let stone = self.p[2] == 9 || self.p[2] == 15;
        let w = min(a - 1.75, 3.4);
        let mid = (1.45 + w / 2.0) * if stone { -1.0 } else { 1.0 };
        m.place(if stone { -a * 0.45 } else { a * 0.42 }, b * 0.6, 0.0, 0.0);
        m.el(Kind::Furniture, "kitchen island");
        m.cube(Mat::DarkTimber, -1.4, -0.4, 0.08, 1.4, 0.4, 0.88);
        m.cube(Mat::Marble, -1.5, -0.5, 0.88, 1.5, 0.5, 0.94);
        for x in [-0.9, 0.0, 0.9] {
            m.drum(Mat::Oak, x, -0.85, 0.19, 0.6, 0.65, 18);
            m.drum(Mat::DarkMetal, x, -0.85, 0.02, 0.0, 0.6, 8);
            m.drum(Mat::DarkMetal, x, -0.85, 0.17, 0.0, 0.02, 18);
        }
        m.place(0.0, 0.0, 0.0, 0.0);
        m.el(Kind::Furniture, "kitchen wall");
        m.cube(Mat::DarkTimber, mid - w / 2.0, b - 0.7, 0.0, mid + w / 2.0, b - 0.06, 0.9);
        m.cube(Mat::Marble, mid - w / 2.0, b - 0.72, 0.9, mid + w / 2.0, b - 0.06, 0.94);
        m.cube(Mat::Oak, mid - w / 2.0, b - 0.42, 1.5, mid + w / 2.0, b - 0.06, 2.3);
        m.cube(Mat::Lamp, mid - w / 2.0, b - 0.4, 1.485, mid + w / 2.0, b - 0.36, 1.5);
        if stone {
            let w = min(1.6, (a - 1.6) / 2.5);
            let (x, y) = (1.35 + w * 1.25, b - 0.05);
            m.el(Kind::Wall, "chimney");
            m.cube(Mat::Stone, x - w, y - 1.1, 0.0, x - w * 0.55, y, self.h);
            m.cube(Mat::Stone, x + w * 0.55, y - 1.1, 0.0, x + w, y, self.h);
            m.cube(Mat::Stone, x - w * 0.55, y - 1.1, 1.25, x + w * 0.55, y, self.h);
            m.cube(Mat::DarkMetal, x - w * 0.55, y - 0.25, 0.0, x + w * 0.55, y, 1.25);
            m.cube(Mat::Stone, x - w * 1.25, y - 1.9, 0.0, x + w * 1.25, y - 0.2, 0.22);
            m.cube(Mat::Oak, x - w * 1.1, y - 1.25, 1.4, x + w * 1.1, y - 1.05, 1.5);
            m.el(Kind::Furniture, "fire");
            for i in 0..7 {
                let g = (i as f64 / 6.0 - 0.5) * w * 0.7;
                m.lathe(Mat::AmberLight, x + g, y - 0.6 + 0.05 * (i % 3) as f64, &[(0.0, 0.26), (0.06, 0.36), (0.0, 0.45 + rng.unit() * 0.35)], 6, 0.0, TAU, 1);
            }
            for i in 0..3 {
                m.limb(Mat::DarkTimber, p3(x - w * 0.35, y - 0.75 + 0.14 * i as f64, 0.28), p3(x + w * 0.35, y - 0.7 + 0.12 * i as f64, 0.3), 0.06, 0.05, 8);
            }
            globe(m, Mat::RedPaint, p3(x + w * 0.85, y - 1.35, 1.05), 0.26, 1.0);
            m.limb(Mat::DarkMetal, p3(x + w * 0.85, y - 1.0, 1.75), p3(x + w * 0.85, y - 1.35, 1.3), 0.02, 0.02, 6);
            m.el(Kind::Furniture, "window seat");
            let (y0, y1) = (-b * 0.44, b * 0.42);
            m.cube(Mat::Oak, a - 1.05, y0, 0.08, a - 0.28, y1, 0.34);
            let n = count(y1 - y0, 1.0);
            for i in 0..n {
                let (p, q) = (lerp(y0, y1, i as f64 / n as f64), lerp(y0, y1, (i + 1) as f64 / n as f64));
                soft(m, Mat::Linen, p3(a - 1.05, p + 0.01, 0.34), p3(a - 0.28, q - 0.01, 0.48), 0.05, 0.02);
                if i % 2 == 0 {
                    soft(m, [Mat::RedPaint, Mat::Gold][i / 2 % 2], p3(a - 0.62, p + 0.2, 0.48), p3(a - 0.4, q - 0.2, 0.9), 0.07, 0.03);
                }
            }
        }
        // Books, pictures and plants along the closed side.
        m.place(-a + 0.05, 0.0, 0.0, -PI / 2.0);
        let l = min(b * 0.8, 4.2);
        let f = |u: f64, z: f64, d: f64| p3(-u * l + b * 0.3, d, z);
        if ![9, 17].contains(&self.p[2]) {
            self.books(m, &f, l, 0.1, min(self.h - 0.4, 2.5), 0.38, rng);
            m.place(-a + 0.05, -b * 0.6, 0.0, -PI / 2.0);
            picture(m, 1.5, 1.1, 1.1, rng);
        }
        for (x, y) in [(a * 0.82, -b * 0.82), (-a * 0.82, b * 0.8), (a * 0.84, b * 0.2)] {
            m.place(x, y, 0.0, 0.0);
            planter(m, rng.range(1.3, 2.0), rng);
        }
    }

    // The centre.

    fn heart(&self, m: &mut Model, rng: &mut Rng) {
        let (a, b, h, k) = (self.a, self.b, self.h, self.keep);
        let far = b - if self.n > 0 { self.deep } else { 0.0 };
        match self.p[7] {
            1 => self.helix(m, k, far),
            2 => {
                let up = if self.n > 0 { self.fl } else { limit(h * 0.5, 2.8, 4.5) };
                let run = up / 0.57735;
                let y = -run * 0.5;
                m.el(Kind::Stair, "escalator");
                for s in [-1.0, 1.0] {
                    let x = s * 0.95;
                    let q = |x: f64, y: f64, z: f64| p3(x, y, z);
                    let c = |u: f64, v0: f64, v1: f64, w: f64| [q(u, y - 1.2, v0), q(u + w, y - 1.2, v0), q(u + w, y + run + 1.2, up + v0), q(u, y + run + 1.2, up + v0), q(u, y - 1.2, v1), q(u + w, y - 1.2, v1), q(u + w, y + run + 1.2, up + v1), q(u, y + run + 1.2, up + v1)];
                    m.hexa(Mat::Steel, c(x - 0.7, -0.75, -0.1, 1.4));
                    m.hexa(Mat::Glass, c(x - 0.66, 0.0, 0.9, 0.02));
                    m.hexa(Mat::Glass, c(x + 0.64, 0.0, 0.9, 0.02));
                    m.hexa(Mat::Rubber, c(x - 0.7, 0.9, 0.98, 0.1));
                    m.hexa(Mat::Rubber, c(x + 0.6, 0.9, 0.98, 0.1));
                    m.hexa(Mat::Lamp, c(x - 0.63, -0.02, 0.02, 0.03));
                    let n = count(run, 0.4);
                    for i in 0..n {
                        let v = y + i as f64 * run / n as f64;
                        let z = (i + 1) as f64 * up / n as f64;
                        m.cube(Mat::DarkMetal, x - 0.5, v, z - 0.3, x + 0.5, v + run / n as f64, z);
                    }
                }
                bridge(m, p2(0.0, y + run + 0.6), p2(0.0, far), up, 3.4);
            }
            3 => {
                let (r, top) = (k * 0.5, self.over(0.0, 0.0) - if self.p[1] == 6 { 0.0 } else { 0.2 });
                m.el(Kind::Terrain, "pool");
                m.tube(Mat::Slate, 0.0, 0.0, k * 0.92, k, 0.0, 0.45, 64, 0.0, TAU);
                m.drum(Mat::Water, 0.0, 0.0, k * 0.92, 0.0, 0.36, 64);
                m.el(Kind::Ornament, "falling water");
                let r = if self.p[1] == 6 { min(r, 0.12 * a) } else { r };
                if self.p[1] != 6 {
                    m.tube(Mat::Whitewash, 0.0, 0.0, r * 0.9, r * 1.1, top - 0.3, top + 0.1, 48, 0.0, TAU);
                }
                // Threads of water that break up as they fall.
                for _ in 0..1500 {
                    let g = rng.range(0.0, TAU);
                    let d = r * rng.range(0.93, 1.03);
                    let z1 = top - (top - 0.4) * rng.unit() * rng.unit();
                    let z0 = max(0.36, z1 - rng.range(0.1, 0.34) * top);
                    let w = rng.range(0.006, 0.02) * root(a / 12.0);
                    let (x, y) = (d * cos(g), d * sin(g));
                    m.limb(Mat::Snow, p3(x, y, z0), p3(x * 0.98, y * 0.98, z1), w, w * 0.6, 3);
                }
                for _ in 0..260 {
                    let (g, d) = (rng.range(0.0, TAU), r * rng.range(0.8, 1.35));
                    let z = 0.36 + rng.unit() * rng.unit() * 0.9;
                    globe(m, Mat::Snow, p3(d * cos(g), d * sin(g), z), rng.range(0.02, 0.05), 1.0);
                }
            }
            4 => {
                m.el(Kind::Slab, "planting bed");
                m.tube(Mat::Limestone, 0.0, 0.0, k * 0.85, k, 0.0, 0.46, 56, 0.0, TAU);
                m.drum(Mat::Earth, 0.0, 0.0, k * 0.85, 0.0, 0.4, 48);
                let n = if k > 3.0 { 5 } else { 1 };
                for i in 0..n {
                    let g = i as f64 / n as f64 * TAU + 0.4;
                    let d = if n == 1 { 0.0 } else { k * 0.55 };
                    m.leaves = 900;
                    m.tree(d * cos(g), d * sin(g), 0.4, limit(h * rng.range(0.5, 0.8), 2.4, 14.0), [0, 0, 2][rng.below(3)], rng);
                }
                for _ in 0..(k * k * 5.0) as usize {
                    let (g, d) = (rng.range(0.0, TAU), k * 0.8 * root(rng.unit()));
                    m.tuft(d * cos(g), d * sin(g), 0.4, rng.range(0.3, 0.8), 14, Mat::Leaf, rng);
                }
            }
            5 => {
                m.el(Kind::Ornament, "hanging leaves");
                let (r, mat) = (min(a, b) * 0.4, [Mat::Gold, Mat::Whitewash, Mat::Bronze, Mat::Glass][rng.below(4)]);
                let ph = rng.range(0.0, TAU);
                let n = limit(r * r * 34.0, 300.0, 2600.0) as usize;
                for i in 0..n {
                    // Leaves lie on two sheets that wind round each other.
                    let (t, u) = (rng.unit(), rng.range(-1.0, 1.0));
                    let g = ph + t * TAU * 0.9 + if i % 2 == 0 { 0.0 } else { PI };
                    let d = r * (0.25 + 0.75 * sin(t * PI));
                    let (x, y) = (d * cos(g) - u * r * 0.4 * sin(g), d * sin(g) + u * r * 0.4 * cos(g));
                    let top = self.over(x, y);
                    let z = max(2.6, h * (0.42 + 0.42 * t) + u * h * 0.05);
                    if z > top - 0.3 {
                        continue;
                    }
                    let s = 0.1 + r * 0.012;
                    let q = rng.range(0.0, TAU);
                    let (e, f) = (p3(s * cos(q), s * sin(q), s * 0.5 * sin(q * 3.0)), p3(-s * 0.4 * sin(q), s * 0.4 * cos(q), 0.0));
                    let c = p3(x, y, z);
                    m.quad(mat, sub(c, e), add(c, f), add(c, e), sub(c, f));
                    if i % 3 == 0 {
                        cable(m, Mat::Steel, c, p3(x, y, top), 0.003);
                    }
                }
            }
            6 => {
                m.el(Kind::Ornament, "sphere");
                let r = min(k, h * 0.42);
                globe_fine(m, Mat::Whitewash, p3(0.0, 0.0, r * 0.94), r);
                for i in 1..9 {
                    // Fine rows of perforations round the ball.
                    let t = i as f64 / 9.0 * PI;
                    m.tube(Mat::Lamp, 0.0, 0.0, r * sin(t) - 0.02, r * sin(t) + 0.006, r * 0.94 - r * cos(t), r * 0.94 - r * cos(t) + 0.02, 96, 0.0, TAU);
                }
            }
            7 => {
                let top = self.over(0.0, 0.0) - 0.2;
                let n = 30;
                m.el(Kind::Ornament, "cone of mirrors");
                let rows = 12;
                let rad = |t: f64| lerp(k * 0.3, k * 0.95, t * t);
                for j in 0..rows {
                    let (s, t) = (j as f64 / rows as f64, (j + 1) as f64 / rows as f64);
                    let (z0, z1) = (lerp(h * 0.28, top, s), lerp(h * 0.28, top, t));
                    for i in 0..n {
                        let (g, f) = (i as f64 / n as f64 * TAU, (i + 0) as f64 / n as f64 * TAU + TAU / n as f64 * 0.94);
                        // Each mirror leans out a little more than the cone.
                        let c = |g: f64, r: f64, z: f64| p3(r * cos(g), r * sin(g), z);
                        let (r0, r1) = (rad(s), rad(t) + 0.12);
                        m.quad(Mat::Mirror, c(g, r0, z0), c(f, r0, z0), c(f, r1, z1 - 0.04), c(g, r1, z1 - 0.04));
                    }
                    m.tube(Mat::DarkMetal, 0.0, 0.0, rad(t) - 0.1, rad(t) + 0.02, z1 - 0.06, z1, n, 0.0, TAU);
                }
                m.lathe(Mat::Steel, 0.0, 0.0, &[(k * 0.95, 0.5), (k * 0.6, 0.75), (k * 0.45, h * 0.14), (k * 0.3, h * 0.28)], 48, 0.0, TAU, 1);
                m.tube(Mat::DarkTimber, 0.0, 0.0, k * 0.8, k, 0.0, 0.46, 48, 0.0, TAU);
            }
            8 => {
                let (w, l) = (k * 0.68, k * 0.68 * 1.3);
                let z1 = h - max(0.6, h * 0.1);
                let n = count(z1, 2.6);
                m.el(Kind::Furniture, "glass book tower");
                for f in 0..n {
                    let (z0, z2) = (z1 * f as f64 / n as f64, z1 * (f + 1) as f64 / n as f64);
                    m.cube(Mat::DarkMetal, -w, -l, z2 - 0.16, w, l, z2);
                    for (p, q, s) in [(p2(-w, -l), p2(w, -l), 2.0 * w), (p2(w, -l), p2(w, l), 2.0 * l), (p2(w, l), p2(-w, l), 2.0 * w), (p2(-w, l), p2(-w, -l), 2.0 * l)] {
                        let line = along(p, q);
                        // Shelves stand behind the glass and look out.
                        m.block(Mat::DarkTimber, &line, 0.6, s - 0.6, -0.75, -0.6, z0, z2 - 0.16);
                        let rows = count(z2 - z0 - 0.4, 0.42);
                        let g = (z2 - z0 - 0.3) / rows as f64;
                        for k in 0..rows {
                            let z = z0 + 0.05 + k as f64 * g;
                            m.block(Mat::DarkTimber, &line, 0.6, s - 0.6, -0.6, -0.3, z - 0.03, z);
                            let c = count(s - 1.2, 0.55);
                            for i in 0..c {
                                let u = 0.6 + (s - 1.2) * i as f64 / c as f64;
                                m.tint = rng.range(-80.0, 80.0) as i8;
                                m.block([Mat::Books, Mat::Leather, Mat::Oak][rng.below(3)], &line, u + 0.01, u + (s - 1.2) / c as f64 * rng.range(0.8, 0.98), -0.6, -0.34, z, z + g * rng.range(0.66, 0.86));
                            }
                            m.tint = 0;
                        }
                        m.block(Mat::Lamp, &line, 0.3, s - 0.3, -0.24, -0.12, z2 - 0.19, z2 - 0.165);
                        for i in 0..count(s, 1.5) + 1 {
                            let u = min(i as f64 * s / count(s, 1.5) as f64, s);
                            m.block(Mat::DarkMetal, &line, u - 0.03, u + 0.03, 0.0, 0.12, z0, z2);
                            m.block(Mat::Glass, &line, u - 0.012, u + 0.012, 0.12, 0.5, z0, z2);
                        }
                    }
                }
            }
            9 => {
                if self.n > 0 {
                    for f in 1..self.n + 1 {
                        let y = (noise(f as f64 * 1.7, 0.0, self.seed) - 0.5) * far * 1.1;
                        let g = (noise(f as f64 * 2.9, 4.0, self.seed) - 0.5) * far * 0.9;
                        bridge(m, p2(-a + self.deep, y), p2(a - self.deep, limit(y + g, -far * 0.8, far * 0.8)), f as f64 * self.fl, 2.4);
                    }
                } else {
                    let z = limit(h * 0.42, 2.7, 4.6);
                    bridge(m, p2(-a, b * 0.3), p2(a, b * 0.3), z, 2.6);
                    if h > 9.0 {
                        bridge(m, p2(-a, -b * 0.1), p2(a, b * 0.1), z * 1.8, 2.2);
                    }
                }
            }
            10 => {
                m.el(Kind::Terrain, "pool");
                m.tube(Mat::Slate, 0.0, 0.0, k * 0.9, k, 0.0, 0.4, 56, 0.0, TAU);
                m.drum(Mat::Water, 0.0, 0.0, k * 0.9, 0.0, 0.33, 56);
                m.drum(Mat::Granite, 0.0, 0.0, k * 0.28, 0.0, 0.6, 32);
                m.place(0.0, 0.0, 0.6, 0.0);
                sculpture(m, limit(h * 0.35, 1.2, 6.0), [Mat::Bronze, Mat::Gold, Mat::Chrome, Mat::Marble][rng.below(4)], rng);
                m.place(0.0, 0.0, 0.0, 0.0);
            }
            11 => {
                let w = self.a * (if self.round() { 0.55 } else { 0.8 }) - self.deep * 0.5;
                let n = count(min(h * 0.45, b * 0.5), 0.45);
                m.el(Kind::Stair, "steps to sit on");
                for i in 0..n {
                    let y = far - 0.4 - (n - i) as f64 * 0.9;
                    let z = (i + 1) as f64 * 0.45;
                    m.cube(Mat::Oak, -w, y, 0.0, w, y + 0.9, z);
                    m.cube(Mat::Lamp, -w, y - 0.012, z - 0.06, w, y - 0.002, z - 0.04);
                    // Three small steps climb each large one.
                    for (j, x) in [(1, -0.8), (2, -0.8)] {
                        let g = y - 0.6 + 0.3 * (j - 1) as f64;
                        m.cube(Mat::DarkTimber, x, g, 0.0, x + 1.6, y, z - 0.45 + 0.15 * j as f64);
                    }
                    for j in 0..count(w, 1.6) {
                        let x = rng.range(-w + 0.5, w - 0.5);
                        if (x > 1.2 || x < -1.2) && j % 2 == 0 {
                            soft(m, [Mat::Fabric, Mat::Leather, Mat::Linen, Mat::RedPaint][rng.below(4)], p3(x - 0.25, y + 0.2, z), p3(x + 0.25, y + 0.7, z + 0.1), 0.04, 0.02);
                        }
                    }
                }
            }
            12 => {
                m.el(Kind::Wall, "stone drum");
                let z = min(h * 0.82, self.over(0.0, 0.0) - 0.5);
                m.tube(Mat::Limestone, 0.0, 0.0, k - 0.3, k, 0.0, z, 72, 0.0, TAU);
                m.tube(Mat::Limestone, 0.0, 0.0, k - 0.35, k + 0.25, z, z + 0.35, 72, 0.0, TAU);
                m.tube(Mat::Limestone, 0.0, 0.0, k, k + 0.12, z * 0.72, z * 0.76, 72, 0.0, TAU);
                m.drum(Mat::Whitewash, 0.0, 0.0, k - 0.3, z - 0.1, z, 48);
                for i in 0..12 {
                    let g = (i as f64 + 0.5) / 12.0 * TAU;
                    let w = 0.07;
                    m.tube(Mat::DarkMetal, 0.0, 0.0, k, k + 0.02, z * 0.2, z * 0.64, 4, g - w, g + w);
                }
            }
            13 => {
                m.el(Kind::Elevator, "glass lift");
                let top = min(h, max(self.n as f64 * self.fl + 2.9, 5.0));
                for s in [-1.0, 1.0] {
                    let (x, y) = (s * 1.35, 0.0);
                    for (u, v) in [(-1.1, -1.0), (1.1, -1.0), (1.1, 1.0), (-1.1, 1.0)] {
                        m.cube(Mat::Steel, x + u - 0.07, y + v - 0.07, 0.0, x + u + 0.07, y + v + 0.07, top);
                    }
                    m.cube(Mat::Glass, x - 1.1, y - 1.02, 0.0, x + 1.1, y - 1.0, top);
                    m.cube(Mat::Glass, x - 1.1, y + 1.0, 0.0, x + 1.1, y + 1.02, top);
                    for i in 0..count(top, 1.4) + 1 {
                        let z = i as f64 * top / count(top, 1.4) as f64;
                        for v in [-1.0, 1.0] {
                            m.cube(Mat::Steel, x - 1.1, y + v - 0.04, z - 0.04, x + 1.1, y + v + 0.04, z + 0.04);
                        }
                    }
                    let c = rng.range(0.0, 0.75) * (top - 2.6);
                    m.cube(Mat::DarkMetal, x - 0.95, y - 0.85, c, x + 0.95, y + 0.85, c + 0.1);
                    m.cube(Mat::Glass, x - 0.95, y - 0.85, c + 0.1, x + 0.95, y + 0.85, c + 2.2);
                    m.cube(Mat::DarkMetal, x - 0.95, y - 0.85, c + 2.2, x + 0.95, y + 0.85, c + 2.4);
                    m.cube(Mat::Lamp, x - 0.7, y - 0.6, c + 2.18, x + 0.7, y + 0.6, c + 2.2);
                }
                for f in 1..self.n + 1 {
                    bridge(m, p2(0.0, 1.05), p2(0.0, far), f as f64 * self.fl, 2.6);
                }
            }
            14 => {
                m.el(Kind::Ornament, "sphere of tubes");
                let r = min(k, h * 0.4);
                let c = p3(0.0, 0.0, r * 1.12 + 0.3);
                let n = (r * 60.0) as usize;
                // Short tubes over a ball, each turned from its neighbour.
                for i in 0..min(n as f64, 460.0) as usize {
                    let t = (i as f64 + 0.5) / min(n as f64, 460.0);
                    let v = 1.0 - 2.0 * t;
                    let g = i as f64 * 2.399963;
                    let s = root(1.0 - v * v);
                    let o = p3(s * cos(g), s * sin(g), v);
                    let u = unit(cross(o, p3(0.0, 0.0, 1.0)));
                    let w = cross(o, u);
                    let q = i as f64 * 1.1;
                    let d = mul(add(mul(u, cos(q)), mul(w, sin(q))), r * 0.17);
                    let e = add(c, mul(o, r));
                    m.limb(if i % 7 == 0 { Mat::Gold } else { Mat::Bronze }, sub(e, d), add(e, d), r * 0.012, r * 0.012, 6);
                }
                for i in 0..3 {
                    let g = i as f64 / 3.0 * TAU;
                    m.limb(Mat::DarkMetal, p3(k * 0.5 * cos(g), k * 0.5 * sin(g), 0.0), p3(r * 0.45 * cos(g), r * 0.45 * sin(g), r * 0.24 + 0.3), 0.09, 0.05, 8);
                }
                m.tube(Mat::Slate, 0.0, 0.0, k * 0.86, k, 0.0, 0.4, 48, 0.0, TAU);
                m.drum(Mat::Water, 0.0, 0.0, k * 0.86, 0.0, 0.33, 48);
            }
            16 => {
                m.el(Kind::Wall, "veined wall");
                let top = min(h - 0.02, 3.4);
                let w = a * 0.5;
                for i in 0..4 {
                    // Slabs that open like a book.
                    let (x0, x1) = (lerp(-w, w, i as f64 / 4.0), lerp(-w, w, (i + 1) as f64 / 4.0));
                    for j in 0..2 {
                        let (z0, z1) = (top * j as f64 / 2.0, top * (j + 1) as f64 / 2.0);
                        m.tint = if (i + j) % 2 == 0 { -14 } else { 10 };
                        m.cube(Mat::Marble, x0 + 0.004, -0.09, z0 + 0.003, x1 - 0.004, 0.09, z1 - 0.003);
                        let n = 26;
                        for k in 0..n {
                            // Bands of stone run to the joints and come back, as in opened slabs.
                            let (u, v) = if i % 2 == 0 { (x0, x1) } else { (x1, x0) };
                            let (p, q) = if j % 2 == 0 { (z1, z0) } else { (z0, z1) };
                            let g = |t: f64, x: f64| lerp(p, q, limit(t * 1.5 - 0.5 * x + 0.05 * sin(x * 7.0 + t * 9.0) + 0.06 * sin(t * 23.0), 0.002, 0.998));
                            let (s0, s1) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
                            m.tint = (noise(k as f64 * 1.7, 3.0, self.seed) * 200.0 - 100.0) as i8;
                            let mat = [Mat::Limestone, Mat::Marble, Mat::Mudbrick, Mat::Limestone, Mat::Stone, Mat::Limestone, Mat::Oak][(noise(k as f64 * 2.3, 9.0, self.seed) * 6.99) as usize];
                            for y in [-0.093, 0.093] {
                                for c in 0..10 {
                                    let (e, d) = (c as f64 / 10.0, (c + 1) as f64 / 10.0);
                                    m.quad(mat, p3(lerp(u, v, e), y, g(s0, e)), p3(lerp(u, v, d), y, g(s0, d)), p3(lerp(u, v, d), y, g(s1, d)), p3(lerp(u, v, e), y, g(s1, e)));
                                }
                            }
                        }
                    }
                }
                m.tint = 0;
                m.el(Kind::Column, "chrome column");
                for (x, y) in [(-a * 0.62, -b * 0.4), (a * 0.62, -b * 0.4), (-a * 0.62, b * 0.4), (a * 0.62, b * 0.4)] {
                    m.cube(Mat::Chrome, x - 0.1, y - 0.02, 0.0, x + 0.1, y + 0.02, h);
                    m.cube(Mat::Chrome, x - 0.02, y - 0.1, 0.0, x + 0.02, y + 0.1, h);
                }
                for x in [-0.9, 0.9] {
                    m.place(x, -1.6, 0.0, PI);
                    sofa(m, 0.8, Mat::Linen);
                }
                m.place(0.0, 0.0, 0.0, 0.0);
            }
            17 => {
                m.el(Kind::Wall, "sail wall");
                for i in 0..3 {
                    let e = i as f64;
                    let (x0, l) = (-a * (0.46 + 0.17 * e), b * (0.8 - 0.17 * e));
                    let tall = min(h * (0.97 - 0.2 * e), self.over(x0, 0.0) - 0.3);
                    for d in [0.0, 0.3] {
                        let mut g = Vec::new();
                        for j in 0..17 {
                            let v = j as f64 / 16.0;
                            let mut row = Vec::new();
                            for k in 0..41 {
                                let u = k as f64 / 20.0 - 1.0;
                                // Part of a ball: it bows away from the room and leans back over it.
                                let z = tall * root(max(0.0, 1.0 - u * u * 0.86)) * v;
                                let bow = a * 0.13 * (1.0 - u * u);
                                row.push(p3(x0 - bow - d + a * 0.2 * (z / tall) * (z / tall), u * l, z));
                            }
                            g.push(row);
                        }
                        m.grid(Mat::Whitewash, &g, false, 1);
                        // Joints between the cast panels.
                        if d < 0.1 {
                            for j in 1..5 {
                                pipe(m, Mat::Concrete, &g[j * 3], &|_| 0.012, 4);
                            }
                        }
                        if d > 0.1 {
                            let mut rim = g[16].clone();
                            for q in rim.iter_mut() {
                                q.x += 0.15;
                            }
                            pipe(m, Mat::Whitewash, &rim, &|_| 0.16, 8);
                        }
                    }
                }
            }
            15 => {
                m.el(Kind::Furniture, "hanging fire");
                let z = if self.p[0] == 12 { -0.6 } else { 0.0 };
                m.drum(Mat::Slate, 0.0, 0.0, k * 0.9, z, z + 0.3, 36);
                m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.0, z + 0.5), (0.45, z + 0.56), (0.62, z + 0.8), (0.55, z + 0.86), (0.4, z + 0.66), (0.0, z + 0.62)], 36, 0.0, TAU, 1);
                m.lathe(Mat::DarkMetal, 0.0, 0.0, &[(0.68, z + 1.35), (0.3, z + 1.9), (0.14, z + 2.3), (0.14, self.over(0.0, 0.0))], 36, 0.0, TAU, 1);
                for i in 0..9 {
                    let g = i as f64 * 2.4;
                    let d = 0.05 * i as f64 * 0.7;
                    m.lathe(Mat::AmberLight, d * cos(g), d * sin(g), &[(0.0, z + 0.66), (0.05, z + 0.74), (0.0, z + rng.range(0.86, 1.12))], 6, 0.0, TAU, 1);
                }
            }
            _ => {}
        }
        m.leaves = 0;
    }

    /// A ribbon of steps, one turn for each storey, with a bridge from each
    /// landing.
    /// Turns of the spiral stair, and the height of one.
    fn climb(&self) -> (usize, f64) {
        if self.n > 0 {
            return (self.n, self.fl);
        }
        let k = count(self.h * 0.62, 3.8);
        (k, limit(self.h * 0.62 / k as f64, 2.7, 4.6))
    }
    fn helix(&self, m: &mut Model, r: f64, far: f64) {
        let (levels, rise) = self.climb();
        let steps = ceil(rise / 0.17) as usize;
        let inner = r * 0.42;
        m.check("stair.riser", rise / steps as f64, 0.178, true);
        m.check("stair.tread", TAU * (r + inner) * 0.5 / steps as f64, 0.279, false);
        m.check("stair.width", r - inner - 0.16, 1.118, false);
        m.check("guard.height", 1.1, 1.067, false);
        m.el(Kind::Stair, "spiral stair");
        let at = |d: f64, i: f64, z: f64| -> V3 {
            let g = PI / 2.0 + i / steps as f64 * TAU;
            p3(d * cos(g), d * sin(g), z + i * rise / steps as f64)
        };
        let all = steps * levels;
        for i in 0..all {
            let (s, t) = (i as f64, i as f64 + 1.0);
            let z = t * rise / steps as f64;
            let c = |d: f64, i: f64, z: f64| {
                let q = at(d, i, 0.0);
                p3(q.x, q.y, z)
            };
            let (a, b, e, f) = (c(inner, s, z), c(r, s, z), c(r, t, z), c(inner, t, z));
            m.quad(Mat::Slate, a, b, e, f);
            let lo = z - rise / steps as f64;
            m.quad(Mat::Slate, p3(a.x, a.y, lo), p3(b.x, b.y, lo), b, a);
        }
        let mut l = Vec::new();
        for _ in 0..8 {
            l.push(Vec::new());
        }
        for i in 0..all + 1 {
            let i = i as f64;
            for (k, (d, z)) in [(inner, -0.32), (r, -0.32), (r, 1.1), (r - 0.08, 1.1), (r - 0.08, 0.0), (inner, 1.1), (inner + 0.08, 1.1), (inner + 0.08, 0.0)].iter().enumerate() {
                l[k].push(at(*d, i, *z));
            }
        }
        let mat = if self.p[3] == 5 || self.p[4] == 2 { Mat::DarkMetal } else { Mat::Whitewash };
        for (p, q) in [(0, 1), (1, 2), (2, 3), (3, 4), (0, 5), (5, 6), (6, 7)] {
            m.grid(mat, &vec![l[p].clone(), l[q].clone()], false, 2);
        }
        for k in 1..levels + 1 {
            bridge(m, p2(-(r + inner) * 0.0, inner), p2(0.0, far), k as f64 * rise, 1.7);
        }
    }

    /// Where the visitor stands, what they look at, and how wide they see.
    fn view(&self) -> [f64; 7] {
        let (a, b) = self.open();
        let (mut x, mut y, mut z) = (-a * 0.12, -b * 0.86, 1.62);
        let (mut tx, mut ty, mut tz) = (0.0, b * 0.4, 1.6 + self.h * 0.22);
        let mut wide = 72.0;
        if self.p[7] != 0 && self.keep > 0.5 {
            x = -a * 0.42;
        }
        match self.p[0] {
            1 => {
                y = -b * 0.8;
                ty = 0.0;
                tz = self.h * 0.62;
                wide = 84.0;
            }
            2 | 3 | 4 => {
                tz = self.h * 0.34;
                wide = 80.0;
            }
            5 => {
                x = -self.a * 0.08;
                y = -self.b * 0.58;
                tx = self.a * 0.8;
                ty = self.b * 0.16;
                tz = self.h * 0.42;
                wide = 88.0;
            }
            6 => {
                x = -a * 0.45;
                y = -b * 0.74;
                z = 9.0;
                ty = 0.0;
                tz = 4.0;
            }
            7 | 14 => {
                x = -a * 0.16;
                y = -b * 0.7;
                tx = a * 0.2;
                tz = self.h * 0.5;
            }
            11 | 12 => {
                x = -a * 0.7;
                y = -b * 0.86;
                tx = a * 0.35;
                ty = b * 0.3;
                tz = 1.2;
                wide = 78.0;
            }
            _ => {}
        }
        if self.p[6] == 5 {
            x = 0.0;
            tx = 0.0;
        }
        if self.p[1] == 12 {
            y = -b * 0.6;
            ty = b * 0.5;
        }
        if self.p[1] == 19 {
            tz = self.h * 0.78;
            wide = 80.0;
        }
        if self.p[6] == 12 {
            tz = self.h * 0.2;
        }
        if [0, 6, 10, 12, 14, 21].contains(&self.p[1]) {
            tz = max(tz, self.h * 0.6);
        }
        if self.p[0] == 1 && self.p[6] != 12 {
            tz = self.h * 0.92;
            ty = b * 0.12;
        }
        if self.p[1] == 3 {
            x = 0.0;
            tx = 0.0;
            tz = self.h * 0.72;
            wide = 62.0;
        }
        if self.p[6] == 13 && (self.p[2] == 9 || self.p[2] == 15) {
            // Across the seats to the fire.
            x = -a * 0.42;
            y = -b * 0.72;
            tx = a * 0.5;
            ty = b * 0.8;
            tz = 1.5;
            wide = 66.0;
        }
        if self.p[7] == 8 && self.n == 0 {
            x = -a * 0.8;
            y = -b * 0.62;
            tx = a * 0.1;
            ty = b * 0.1;
            tz = self.h * 0.46;
            wide = 80.0;
        }
        if self.p[7] == 16 {
            x = -a * 0.35;
            y = -b * 0.62;
            tx = -a * 0.1;
            ty = 0.0;
            tz = 1.6;
            wide = 66.0;
        }
        if self.p[7] == 17 {
            x = a * 0.12;
            tx = -a * 0.16;
            tz = self.h * 0.5;
            wide = 84.0;
        }
        if self.p[7] == 1 && self.n == 0 && self.round() && self.p[6] == 14 {
            // From the bridge, down through the eye of the stair.
            let (k, up) = self.climb();
            x = 0.0;
            y = self.keep * 0.42 - 0.2;
            z = k as f64 * up + 1.62;
            tx = 0.0;
            ty = -self.keep * 0.1;
            tz = 0.0;
            wide = 104.0;
        }
        for q in self.columns.iter() {
            if dist2(*q, p2(x, y)) < 1.6 {
                x = q.x + 2.4;
            }
        }
        [x, y, z, tx, ty, tz, wide]
    }
}

fn globe_fine(m: &mut Model, mat: Mat, c: V3, r: f64) {
    let mut f = Vec::new();
    for i in 0..33 {
        let t = i as f64 / 32.0 * PI;
        f.push((max(0.0, r * sin(t)), c.z - r * cos(t)));
    }
    m.lathe(mat, c.x, c.y, &f, 72, 0.0, TAU, 1);
}

/// How well the parts agree. What clashes loses; nothing is ruled out.
fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    let small = p[0] == 11 || p[0] == 12;
    let round = [1, 4, 5, 8, 15].contains(&p[0]);
    let long = [0, 10, 13, 15].contains(&p[0]);
    // Homes and lounges want low roofs and soft things.
    if small {
        s += if [2, 3, 15, 20, 17, 7].contains(&p[1]) { 1.0 } else { -5.0 };
        s += if [6, 13].contains(&p[6]) { 1.0 } else { -4.0 };
        s += if [0, 1, 4, 5, 15, 16].contains(&p[7]) { 0.5 } else { -5.0 };
    } else if p[6] == 13 {
        s -= 5.0;
    }
    if (p[0] == 6) != (p[6] == 2 && p[0] == 6) {
        s -= 20.0;
    }
    if p[0] == 6 && ![0, 5].contains(&p[7]) {
        s -= 6.0;
    }
    if round && [1, 3, 7, 8, 9, 15, 19, 22, 23].contains(&p[1]) {
        s -= 3.0;
    }
    if !round && [12, 14, 21].contains(&p[1]) {
        s -= 1.5;
    }
    if long && [1, 8, 11, 19, 22, 23, 3].contains(&p[1]) {
        s += 1.0;
    }
    // Floors all round and a roof that comes down to the ground do not mix.
    if [2, 3, 4, 5, 1].contains(&p[0]) && [4, 5, 11, 12, 22, 23, 18, 13].contains(&p[1]) {
        s -= 6.0;
    }
    if [7, 14, 13].contains(&p[0]) && ![0, 9].contains(&p[7]) {
        s -= 2.0;
    }
    if (p[0] == 10) != (p[2] == 9 || p[2] == 17) || (p[0] == 10) != (p[1] == 18) {
        s -= 3.0;
    }
    if (p[2] == 7) != (p[6] == 5 && p[2] == 7) || p[2] == 7 && ![0, 13].contains(&p[0]) {
        s -= 6.0;
    }
    if p[6] == 11 && (round || small || p[7] != 0) || p[6] == 11 && [4, 5].contains(&p[1]) {
        s -= 6.0;
    }
    if p[6] == 5 && ![0, 5, 14, 17].contains(&p[7]) || p[6] == 9 && p[7] != 0 {
        s -= 2.5;
    }
    if p[7] == 17 && ![0, 9].contains(&p[0]) {
        s -= 5.0;
    }
    if p[1] == 6 && p[7] != 3 {
        s -= 1.5;
    }
    if [4, 14].contains(&p[2]) && [1, 3].contains(&p[2]) {
        s -= 1.0;
    }
    s
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: f64, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    let mut a = wide * 0.5;
    let fl = 4.2;
    let galleries = [1, 2, 3, 4, 5].contains(&p[0]) && !(p[0] == 2 && p[2] == 6);
    let ratio = [2.3, 1.0, 1.35, 1.7, 1.55, 1.35, 1.15, 1.5, 1.0, 1.6, 2.2, 1.3, 1.15, 2.3, 1.35, 1.8][p[0]];
    // A ramp needs length to stay gentle, and floors need room to look across.
    if galleries {
        a = max(a, 9.0);
    }
    if p[0] == 1 {
        a = min(a, 24.0);
    }
    if p[0] == 6 {
        a = max(a, 12.0);
    }
    let (mut b, mut c) = (min(a * ratio * rng.range(0.94, 1.08), 88.0), 0.05);
    if [1, 8].contains(&p[0]) || p[0] == 2 && p[2] == 6 {
        b = a;
    }
    match p[0] {
        1 | 8 | 15 => c = a,
        4 | 5 => c = a * 0.92,
        6 => c = a * 0.55,
        9 => c = a * 0.45,
        _ => {}
    }
    // Some roofs are made for a square corner, and a crown for a round room.
    if [22, 23].contains(&p[1]) {
        c = 0.05;
    }
    if p[1] == 12 && c < 1.0 && a > 4.0 {
        c = a * 0.98;
    }
    let c = min(c, min(a, b));
    let n = if galleries { max(1.0, min(if p[0] == 5 { floors * 1.7 } else { floors }, if p[0] == 1 { 7.0 } else { 20.0 })) as usize } else { 0 };
    let slope = if p[0] == 1 { min(fl, TAU * a * 0.85 * 0.075) } else if p[0] == 5 { 2.45 } else { fl };
    let h = if galleries {
        (n as f64 + 1.0) * slope
    } else if p[0] == 11 || p[0] == 12 {
        2.9 + 0.6 * min(floors - 1.0, 4.0)
    } else if p[0] == 2 {
        2.0 * a
    } else if p[0] == 7 || p[0] == 14 {
        3.4 + 1.5 * min(floors - 1.0, 5.0)
    } else {
        max(3.6, floors * fl * 0.95)
    };
    let h = if p[0] == 6 { max(h, 3.0 + (b - a * 0.3) * 0.62) } else { h };
    let rise = match p[1] {
        0 => a * 0.3,
        1 => a * 0.62,
        3 => 2.0 * a / count(2.0 * a, 7.0) as f64 * 0.4,
        6 => a * 0.42,
        7 => limit(a * 0.14, 0.7, 2.0),
        8 => limit(a * 0.26, 0.8, 4.2),
        9 => limit(a * 0.2, 1.2, 3.0),
        10 => a * 0.32,
        11 => a * 0.75,
        12 => a * 0.7,
        13 => limit(a * 0.3, 1.0, 4.0),
        14 => a * 0.24,
        16 => limit(a * 0.2, 1.0, 3.6),
        17 => a * 0.42,
        18 => a * 0.4,
        19 => a * if p[0] == 13 { 0.5 } else { 0.85 },
        21 => a * 0.8,
        22 => max(0.0, a * 1.75 - h),
        23 => a * 0.3,
        _ => 0.0,
    };
    let keep = match p[7] {
        1 => limit(a * if n == 0 { 0.4 } else { 0.2 }, 2.35, 4.6),
        3 => if p[1] == 6 { a * 0.24 } else { a * 0.2 },
        4 => limit(a * 0.26, 1.0, 9.0),
        6 => a * 0.4,
        7 => a * 0.3,
        8 => a * 0.62,
        10 => a * 0.24,
        12 => a * 0.36,
        13 => 3.0,
        14 => limit(a * 0.26, 1.0, 9.0),
        15 => 1.0,
        16 => 0.4,
        _ => 0.0,
    };
    let mut p = p;
    if p[0] == 6 && ![0, 5].contains(&p[7]) || p[6] == 11 && ![0, 5].contains(&p[7]) {
        p[7] = 0;
    }
    if p[0] == 6 {
        p[6] = 2;
    }
    let keep = if p[7] == 0 { 0.0 } else { keep };
    let deep = if n == 0 { 0.0 } else if p[0] == 5 { a * 0.05 } else { limit(a * 0.2, 2.2, 6.0) };
    let way = if p[7] == 2 { 2.7 } else if p[6] == 2 { 0.7 } else if p[6] == 1 && p[1] == 3 { 2.8 } else { 1.3 };
    let mut hall = Hall { a, b, c, h, rise, n, fl: slope, deep, p, seed: rng.next() % 100000, columns: Vec::new(), keep, way, eye: [0.0; 7] };
    hall.plant_columns();
    hall.eye = hall.view();
    let name = USES[hall.p[6]].1;
    hall.exits(m, name);
    hall.floor(m, rng);
    // A roof that starts at the ground is its own wall.
    if hall.p[1] == 11 && n == 0 {
        hall.wall(m, 0.0, h * 0.32, rng);
    } else if ![12, 22].contains(&hall.p[1]) || n > 0 {
        if n > 0 && [3, 4, 5, 6].contains(&hall.p[2]) {
            for k in 0..n + 1 {
                hall.wall(m, k as f64 * slope, (k + 1) as f64 * slope - 0.42, rng);
            }
        } else {
            hall.wall(m, if hall.p[6] == 11 && !hall.round() { -1.3 } else { 0.0 }, h, rng);
        }
    }
    if n > 0 {
        hall.galleries(m, rng);
    }
    if hall.p[0] == 9 {
        hall.flow(m);
    }
    hall.roof(m, rng);
    hall.columns(m);
    hall.lights(m, rng);
    hall.stock(m, rng);
    hall.heart(m, rng);
    let e = hall.eye;
    m.fact("View", format!("{},{},{},{},{},{},{}", e[0], e[1], e[2], e[3], e[4], e[5], e[6]));
    GRAMMAR.describe(m, &hall.p);
    m.fact("Size", format!("{} by {} m, {} m high", (2.0 * a) as i64, (2.0 * b) as i64, (h + 0.5) as i64));
    h + rise
}
