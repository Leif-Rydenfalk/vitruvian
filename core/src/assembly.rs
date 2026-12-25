//! Things as parts and joints. A thing is a list of parts in the order in
//! which they are put together, and a list of joints that say what holds each
//! part and how. From that list the engine draws the thing whole, half built
//! or pulled apart, weighs it, and measures whether every part is held,
//! whether the parts that are said to be joined do touch, and whether each
//! had something to hold on to when its turn came.

use crate::math::*;
use crate::model::*;

/// How two parts are held together.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Rests, Lashed, Pegged, Fitted, Nailed, Mortar, Cast, Riveted, Bolted, Welded, Sewn, Hung, Turns, Packed,
}

/// The name of a joint, and what a person making it has to know.
pub const HOWS: [(How, &str, &str); 14] = [
    (How::Rests, "rests", "Its own weight holds it. It must stand flat, and nothing may pull it up."),
    (How::Lashed, "lashed", "Cord goes round both parts again and again, and then between them to pull the turns tight."),
    (How::Pegged, "pegged", "A tongue cut on one part goes into a hole in the other, and a dry peg is driven through both."),
    (How::Fitted, "fitted", "One part is cut so that it sits inside the other and cannot slide out."),
    (How::Nailed, "nailed", "Nails or bronze and iron pins go through one part into the next. The wood grips them."),
    (How::Mortar, "laid in mortar", "Wet mortar fills the gap and turns to stone. It is strong when pressed and weak when pulled."),
    (How::Cast, "cast", "It was poured as a liquid against the other part, and went hard there."),
    (How::Riveted, "riveted", "A red hot pin goes through both plates and is hammered flat. As it cools it shrinks and pulls them together."),
    (How::Bolted, "bolted", "A bolt and a nut press the parts together. It can be undone again."),
    (How::Welded, "welded", "The edges of both parts are melted together, so that they become one piece."),
    (How::Sewn, "sewn", "Thread or cord goes through holes along both edges."),
    (How::Hung, "hung", "It hangs from the other part and may swing."),
    (How::Turns, "on a bearing", "It turns on the other part. The place where they rub is round, smooth and greased."),
    (How::Packed, "packed", "Earth, clay or stones are pressed round it until it cannot move."),
];

pub fn how_name(h: How) -> &'static str {
    HOWS[h as usize].1
}

/// The shape of a part, in metres.
#[derive(Clone)]
pub enum Form {
    /// A bar that follows a line: its width across and its height.
    Path(Vec<V3>, f64, f64),
    /// A round pole from one end to the other, with the radius at each.
    Pole(V3, V3, f64, f64),
    /// A block: the middle of its foot, its length, depth and height, and its turn.
    Block(V3, V3, f64),
    /// A profile of radius and height, turned about an upright axis, with the number of sides.
    Turned(V3, Vec<(f64, f64)>, usize),
    /// A sheet through rows of points, and its thickness.
    Skin(Vec<Vec<V3>>, f64),
    /// An upright prism on an anticlockwise outline.
    Prism(Vec<V2>, f64, f64),
}

pub struct Part {
    pub name: String,
    pub kind: Kind,
    pub mat: Mat,
    pub form: Form,
    pub stage: usize,
    /// It stands on the ground, or is the first part of something that floats.
    pub ground: bool,
    /// The share of its outline that is solid.
    pub solid: f64,
    pub tint: i8,
    /// Where its triangles are: material, first vertex and number of vertices.
    pub drawn: Vec<(usize, usize, usize)>,
}

pub struct Joint {
    pub a: usize,
    pub b: usize,
    pub how: How,
    pub at: V3,
    pub gap: f64,
}

/// A place in a layout: what stands there, where, and how it is turned.
#[derive(Clone)]
pub struct Plot {
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub reach: f64,
    pub seed: u64,
}

/// Parts that turn together: the first of them and the one after the last,
/// a point on the axle, its direction, and turns in a second.
pub struct Spin {
    pub from: usize,
    pub to: usize,
    pub at: V3,
    pub axis: V3,
    pub speed: f64,
}

pub struct Assembly {
    pub name: String,
    pub parts: Vec<Part>,
    pub joints: Vec<Joint>,
    /// The steps of the work: a name, and why it is done.
    pub stages: Vec<(String, String)>,
    pub spins: Vec<Spin>,
    /// Places where smoke or steam leaves, and how much.
    pub smoke: Vec<(V3, f64)>,
    pub plots: Vec<Plot>,
    /// Paths between the plots, and how wide they are.
    pub ways: Vec<(Vec<V2>, f64)>,
    /// How deep it sits in the water, or nothing for a thing on land.
    pub draught: Option<f64>,
}

/// Weight of a cubic metre in kilograms.
pub fn heavy(m: Mat) -> f64 {
    match m {
        Mat::Timber | Mat::FloorWood | Mat::DoorWood => 550.0,
        Mat::Oak | Mat::DarkTimber => 720.0,
        Mat::Thatch | Mat::Crop | Mat::Leaf | Mat::Moss => 180.0,
        Mat::Fabric | Mat::Linen | Mat::Curtain | Mat::Felt | Mat::Rug | Mat::Leather => 700.0,
        Mat::Stone | Mat::Limestone | Mat::Granite | Mat::WetStone | Mat::Marble | Mat::Slate => 2600.0,
        Mat::Brick | Mat::ClayTile | Mat::Mudbrick | Mat::Earth => 1800.0,
        Mat::Steel | Mat::DarkMetal | Mat::Chrome | Mat::RedPaint | Mat::CarPaint => 7850.0,
        Mat::Bronze | Mat::Gold => 8700.0,
        Mat::Titanium => 4500.0,
        Mat::Glass | Mat::Glazing | Mat::Stained => 2500.0,
        Mat::Rubber => 1100.0,
        _ => 2300.0,
    }
}

fn mid(a: V3, b: V3, t: f64) -> V3 {
    add(a, mul(sub(b, a), t))
}
fn size(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// The axes of a bar, as `Model::bar` lays them.
fn axes(a: V3, b: V3) -> (V3, V3, V3) {
    let d = unit(sub(b, a));
    let mut side = cross(d, p3(0.0, 0.0, 1.0));
    if len(side) < 1e-6 {
        side = p3(1.0, 0.0, 0.0);
    }
    let side = unit(side);
    (d, side, unit(cross(side, d)))
}

/// How far a point is outside a box round the origin.
fn box_gap(x: f64, y: f64, z: f64, hx: f64, hy: f64, hz: f64) -> f64 {
    let (a, b, c) = (max(size(x) - hx, 0.0), max(size(y) - hy, 0.0), max(size(z) - hz, 0.0));
    root(a * a + b * b + c * c)
}

/// The distance from a point to a triangle.
fn tri_gap(p: V3, a: V3, b: V3, c: V3) -> f64 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return len(ap);
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return len(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = if d1 - d3 > 1e-12 { d1 / (d1 - d3) } else { 0.0 };
        return len(sub(p, mid(a, b, t)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return len(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = if d2 - d6 > 1e-12 { d2 / (d2 - d6) } else { 0.0 };
        return len(sub(p, mid(a, c, t)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let s = (d4 - d3) + (d5 - d6);
        let t = if s > 1e-12 { (d4 - d3) / s } else { 0.0 };
        return len(sub(p, mid(b, c, t)));
    }
    let s = va + vb + vc;
    if s < 1e-18 {
        return len(ap);
    }
    len(sub(p, add(a, add(mul(ab, vb / s), mul(ac, vc / s)))))
}

impl Form {
    /// Points in the part, and how far it reaches round each of them.
    pub fn samples(&self) -> Vec<(V3, f64)> {
        let mut out = Vec::new();
        match self {
            Form::Path(line, w, h) => {
                for i in 1..line.len() {
                    let (a, b) = (line[i - 1], line[i]);
                    let (_, side, up) = axes(a, b);
                    for k in 0..9 {
                        let c = mid(a, b, k as f64 / 8.0);
                        out.push((c, min(*w, *h) / 2.0));
                        if k % 4 == 0 {
                            for (i, j) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                                out.push((add(c, add(mul(side, i * w / 2.0), mul(up, j * h / 2.0))), 0.0));
                            }
                        }
                    }
                }
            }
            Form::Pole(a, b, ra, rb) => {
                for k in 0..41 {
                    let t = k as f64 / 40.0;
                    out.push((mid(*a, *b, t), lerp(*ra, *rb, t)));
                }
            }
            Form::Block(at, s, turn) => {
                let (c, n) = (cos(*turn), sin(*turn));
                for i in 0..5 {
                    for j in 0..5 {
                        for k in 0..5 {
                            let (x, y) = ((i as f64 / 4.0 - 0.5) * s.x, (j as f64 / 4.0 - 0.5) * s.y);
                            out.push((p3(at.x + c * x - n * y, at.y + n * x + c * y, at.z + s.z * k as f64 / 4.0), 0.0));
                        }
                    }
                }
            }
            Form::Turned(at, prof, _) => {
                for q in prof.iter() {
                    for k in 0..12 {
                        let a = k as f64 / 12.0 * TAU;
                        out.push((p3(at.x + q.0 * cos(a), at.y + q.0 * sin(a), at.z + q.1), 0.0));
                    }
                    out.push((p3(at.x, at.y, at.z + q.1), 0.0));
                }
            }
            Form::Skin(rows, t) => {
                for r in rows.iter() {
                    for p in r.iter() {
                        out.push((*p, t / 2.0));
                    }
                }
            }
            Form::Prism(poly, z0, z1) => {
                for i in 0..poly.len() {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    for k in 0..4 {
                        let t = k as f64 / 4.0;
                        for j in 0..5 {
                            out.push((p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(*z0, *z1, j as f64 / 4.0)), 0.0));
                        }
                    }
                }
            }
        }
        out
    }

    /// How far a point is from the part, or nothing if it is inside.
    fn away(&self, p: V3) -> f64 {
        let mut best = 1.0e9;
        match self {
            Form::Path(line, w, h) => {
                for i in 1..line.len() {
                    let (a, b) = (line[i - 1], line[i]);
                    let (d, side, up) = axes(a, b);
                    let q = sub(p, mid(a, b, 0.5));
                    best = min(best, box_gap(dot(q, d), dot(q, side), dot(q, up), len(sub(b, a)) / 2.0, w / 2.0, h / 2.0));
                }
            }
            Form::Pole(a, b, ra, rb) => {
                let d = sub(*b, *a);
                let t = limit(dot(sub(p, *a), d) / max(dot(d, d), 1e-12), 0.0, 1.0);
                best = max(0.0, len(sub(p, mid(*a, *b, t))) - lerp(*ra, *rb, t));
            }
            Form::Block(at, s, turn) => {
                let (c, n) = (cos(*turn), sin(*turn));
                let (x, y) = (p.x - at.x, p.y - at.y);
                best = box_gap(c * x + n * y, c * y - n * x, p.z - at.z - s.z / 2.0, s.x / 2.0, s.y / 2.0, s.z / 2.0);
            }
            Form::Turned(at, prof, _) => {
                let r = dist2(p2(p.x, p.y), p2(at.x, at.y));
                let z = p.z - at.z;
                for i in 1..prof.len() {
                    let (a, b) = (prof[i - 1], prof[i]);
                    let (dr, dz) = (b.0 - a.0, b.1 - a.1);
                    let t = limit(((r - a.0) * dr + (z - a.1) * dz) / max(dr * dr + dz * dz, 1e-12), 0.0, 1.0);
                    let (qr, qz) = (a.0 + dr * t, a.1 + dz * t);
                    best = min(best, root((r - qr) * (r - qr) + (z - qz) * (z - qz)));
                    // Between the axis and this side of it.
                    let (lo, hi) = (min(a.1, b.1), max(a.1, b.1));
                    if hi - lo > 1e-9 && z >= lo && z <= hi && r <= a.0 + dr * (z - a.1) / dz {
                        best = 0.0;
                    }
                }
            }
            Form::Skin(rows, t) => {
                for i in 1..rows.len() {
                    let (g, h) = (&rows[i - 1], &rows[i]);
                    for j in 1..g.len() {
                        best = min(best, tri_gap(p, g[j - 1], g[j], h[j]));
                        best = min(best, tri_gap(p, g[j - 1], h[j], h[j - 1]));
                    }
                }
                best = max(0.0, best - t / 2.0);
            }
            Form::Prism(poly, z0, z1) => {
                let mut inside = true;
                let mut edge = 1.0e9;
                for i in 0..poly.len() {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    let (dx, dy) = (b.x - a.x, b.y - a.y);
                    if dx * (p.y - a.y) - dy * (p.x - a.x) < 0.0 {
                        inside = false;
                    }
                    let t = limit(((p.x - a.x) * dx + (p.y - a.y) * dy) / max(dx * dx + dy * dy, 1e-12), 0.0, 1.0);
                    edge = min(edge, dist2(p2(p.x, p.y), p2(a.x + dx * t, a.y + dy * t)));
                }
                let e = if inside { 0.0 } else { edge };
                let u = max(max(z0 - p.z, p.z - z1), 0.0);
                best = root(e * e + u * u);
            }
        }
        best
    }

    /// Cubic metres of the outline.
    pub fn volume(&self) -> f64 {
        match self {
            Form::Path(line, w, h) => {
                let mut l = 0.0;
                for i in 1..line.len() {
                    l += len(sub(line[i], line[i - 1]));
                }
                l * w * h
            }
            Form::Pole(a, b, ra, rb) => PI / 3.0 * len(sub(*b, *a)) * (ra * ra + ra * rb + rb * rb),
            Form::Block(_, s, _) => s.x * s.y * s.z,
            Form::Turned(_, prof, _) => {
                let mut v = 0.0;
                for i in 1..prof.len() {
                    let (a, b) = (prof[i - 1], prof[i]);
                    v += PI / 3.0 * (b.1 - a.1) * (a.0 * a.0 + a.0 * b.0 + b.0 * b.0);
                }
                size(v)
            }
            Form::Skin(rows, t) => {
                let mut v = 0.0;
                for i in 1..rows.len() {
                    for j in 1..rows[i].len() {
                        let (a, b, c, d) = (rows[i - 1][j - 1], rows[i - 1][j], rows[i][j], rows[i][j - 1]);
                        v += (len(cross(sub(b, a), sub(c, a))) + len(cross(sub(c, a), sub(d, a)))) / 2.0;
                    }
                }
                v * t
            }
            Form::Prism(poly, z0, z1) => {
                let mut v = 0.0;
                for i in 0..poly.len() {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    v += (a.x * b.y - b.x * a.y) / 2.0;
                }
                size(v * (z1 - z0))
            }
        }
    }

    /// The middle of the part.
    pub fn centre(&self) -> V3 {
        let s = self.samples();
        let mut c = p3(0.0, 0.0, 0.0);
        for q in s.iter() {
            c = add(c, mul(q.0, 1.0 / s.len() as f64));
        }
        c
    }
}

/// Draws a sheet with two faces and an edge.
fn sheet(m: &mut Model, mat: Mat, rows: &Vec<Vec<V3>>, t: f64) {
    let (n, k) = (rows.len(), rows[0].len());
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for i in 0..n {
        let (mut f, mut b) = (Vec::new(), Vec::new());
        for j in 0..k {
            let along = sub(rows[i][if j + 1 < k { j + 1 } else { j }], rows[i][if j > 0 { j - 1 } else { j }]);
            let up = sub(rows[if i + 1 < n { i + 1 } else { i }][j], rows[if i > 0 { i - 1 } else { i }][j]);
            let c = cross(along, up);
            let o = if len(c) < 1e-9 { p3(0.0, 0.0, 0.0) } else { mul(unit(c), t / 2.0) };
            f.push(add(rows[i][j], o));
            b.push(sub(rows[i][j], o));
        }
        front.push(f);
        b.reverse();
        back.push(b);
    }
    m.grid(mat, &front, false, 1);
    m.grid(mat, &back, false, 1);
    if t < 0.018 {
        return;
    }
    let (last, end) = (n - 1, k - 1);
    for j in 0..end {
        m.quad(mat, back[0][end - j], back[0][end - j - 1], front[0][j + 1], front[0][j]);
        m.quad(mat, front[last][j], front[last][j + 1], back[last][end - j - 1], back[last][end - j]);
    }
    for i in 0..last {
        m.quad(mat, front[i][0], front[i + 1][0], back[i + 1][end], back[i][end]);
        m.quad(mat, back[i][0], back[i + 1][0], front[i + 1][end], front[i][end]);
    }
}

/// Draws a round pole between any two points.
fn pole(m: &mut Model, mat: Mat, a: V3, b: V3, ra: f64, rb: f64) {
    let wide = max(ra, rb);
    let sides = if wide < 0.035 { 4 } else if wide < 0.12 { 8 } else if wide < 0.6 { 12 } else { 20 };
    let d = unit(sub(b, a));
    let u = unit(cross(if size(d.z) > 0.9 { p3(1.0, 0.0, 0.0) } else { p3(0.0, 0.0, 1.0) }, d));
    let v = cross(d, u);
    let mut g = Vec::new();
    for (c, r) in [(a, 0.0), (a, ra), (b, rb), (b, 0.0)] {
        let mut row = Vec::new();
        for k in 0..sides + 1 {
            let t = k as f64 / sides as f64 * TAU;
            row.push(add(c, add(mul(u, r * cos(t)), mul(v, r * sin(t)))));
        }
        g.push(row);
    }
    m.grid(mat, &g, true, 2);
}

pub fn block(x: f64, y: f64, z: f64, w: f64, d: f64, h: f64) -> Form {
    Form::Block(p3(x, y, z), p3(w, d, h), 0.0)
}
pub fn rod(a: V3, b: V3, r: f64) -> Form {
    Form::Pole(a, b, r, r)
}
pub fn bar(a: V3, b: V3, w: f64, h: f64) -> Form {
    Form::Path(vec![a, b], w, h)
}

impl Assembly {
    pub fn new(name: &str) -> Assembly {
        Assembly {
            name: name.to_string(), parts: Vec::new(), joints: Vec::new(), stages: Vec::new(), spins: Vec::new(), smoke: Vec::new(),
            plots: Vec::new(), ways: Vec::new(), draught: None,
        }
    }

    /// Begins the next step of the work.
    pub fn stage(&mut self, name: &str, why: &str) {
        self.stages.push((name.to_string(), why.to_string()));
    }

    fn part(&mut self, kind: Kind, name: &str, mat: Mat, form: Form, ground: bool) -> usize {
        if self.stages.is_empty() {
            self.stage("Begin", "");
        }
        self.parts.push(Part { name: name.to_string(), kind, mat, form, stage: self.stages.len() - 1, ground, solid: 1.0, tint: 0, drawn: Vec::new() });
        self.parts.len() - 1
    }

    /// Sets a part on the ground.
    pub fn put(&mut self, kind: Kind, name: &str, mat: Mat, form: Form) -> usize {
        self.part(kind, name, mat, form, true)
    }

    /// Adds a part and joins it to parts that are there already.
    pub fn fix(&mut self, kind: Kind, name: &str, mat: Mat, form: Form, how: How, to: &[usize]) -> usize {
        let id = self.part(kind, name, mat, form, false);
        for t in to.iter() {
            self.join(id, *t, how);
        }
        id
    }

    pub fn join(&mut self, a: usize, b: usize, how: How) {
        self.joints.push(Joint { a, b, how, at: p3(0.0, 0.0, 0.0), gap: 0.0 });
    }

    /// Says that only a share of a part is solid, as in a boiler.
    pub fn hollow(&mut self, id: usize, solid: f64) -> usize {
        self.parts[id].solid = solid;
        id
    }

    pub fn weight(&self, id: usize) -> f64 {
        let p = &self.parts[id];
        p.form.volume() * p.solid * heavy(p.mat)
    }

    /// Its weight in kilograms, and the point where that weight acts.
    pub fn balance(&self) -> (f64, V3) {
        let (mut w, mut c) = (0.0, p3(0.0, 0.0, 0.0));
        for i in 0..self.parts.len() {
            let k = self.weight(i);
            w += k;
            c = add(c, mul(self.parts[i].form.centre(), k));
        }
        (w, if w > 0.0 { mul(c, 1.0 / w) } else { c })
    }

    /// Where two parts are nearest, and the distance there.
    fn meet(&self, a: usize, b: usize) -> (V3, f64) {
        let (f, g) = (&self.parts[a].form, &self.parts[b].form);
        let (mut at, mut gap) = (f.centre(), 1.0e9);
        for (x, y) in [(f, g), (g, f)] {
            for s in x.samples().iter() {
                let d = max(0.0, y.away(s.0) - s.1);
                if d < gap - 1e-9 {
                    gap = d;
                    at = s.0;
                }
            }
        }
        // The points are far apart on a long part. From the nearest of them,
        // walk to where the two distances together are smallest.
        if gap > 0.01 {
            let sum = |p: V3| f.away(p) + g.away(p);
            let (mut p, mut best, mut step) = (at, sum(at), 0.4);
            for _ in 0..80 {
                let was = p;
                for i in 0..27 {
                    let d = p3((i % 3) as f64 - 1.0, (i / 3 % 3) as f64 - 1.0, (i / 9) as f64 - 1.0);
                    let q = add(was, mul(d, step));
                    let e = sum(q);
                    if e < best - 1e-9 {
                        best = e;
                        p = q;
                    }
                }
                if len(sub(p, was)) < 1e-9 {
                    step /= 2.0;
                    if step < 0.003 {
                        break;
                    }
                }
            }
            if best < gap {
                gap = best;
                at = p;
            }
        }
        (at, gap)
    }

    /// Measures the joints, the hold of every part and the order of the work.
    pub fn measure(&mut self, m: &mut Model) {
        let n = self.parts.len();
        for i in 0..self.joints.len() {
            let (at, gap) = self.meet(self.joints[i].a, self.joints[i].b);
            self.joints[i].at = at;
            self.joints[i].gap = gap;
            m.check("make.touch", gap, 0.05, true);
        }
        let mut held = vec![false; n];
        for i in 0..n {
            held[i] = self.parts[i].ground;
        }
        // In the order of the work: each part needs one that is already held.
        for i in 0..n {
            for j in self.joints.iter() {
                if j.a == i && j.b < i && held[j.b] || j.b == i && j.a < i && held[j.a] {
                    held[i] = true;
                }
            }
            m.check("make.order", if held[i] { 1.0 } else { 0.0 }, 1.0, false);
        }
        // And in the end, whatever the order was.
        let mut more = true;
        while more {
            more = false;
            for j in self.joints.iter() {
                if held[j.a] != held[j.b] {
                    held[j.a] = true;
                    held[j.b] = true;
                    more = true;
                }
            }
        }
        for h in held.iter() {
            m.check("make.held", if *h { 1.0 } else { 0.0 }, 1.0, false);
        }
        let (w, c) = self.balance();
        if self.draught.is_none() && n > 0 {
            // The weight acts above the ground that its feet cover.
            let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
            for p in self.parts.iter() {
                if p.ground {
                    for s in p.form.samples().iter() {
                        b = [min(b[0], s.0.x - s.1), min(b[1], s.0.y - s.1), max(b[2], s.0.x + s.1), max(b[3], s.0.y + s.1)];
                    }
                }
            }
            let room = min(min(c.x - b[0], b[2] - c.x), min(c.y - b[1], b[3] - c.y));
            m.check("make.steady", room, 0.0, false);
        }
        m.fact("Parts", format!("{} parts, {} joints, {} steps", n, self.joints.len(), self.stages.len()));
        m.fact("Weight", if w < 10000.0 { format!("{} kg", w as i64) } else { format!("{} t", (w / 1000.0) as i64) });
    }

    /// Draws the parts up to a step, moved away from the middle by `apart`.
    pub fn draw(&mut self, m: &mut Model, upto: usize, apart: f64) {
        let f = m.frame;
        let heart = if apart > 0.0 { self.balance().1 } else { p3(0.0, 0.0, 0.0) };
        for i in 0..self.parts.len() {
            self.parts[i].drawn.clear();
            if self.parts[i].stage >= upto {
                continue;
            }
            if apart > 0.0 {
                let c = self.parts[i].form.centre();
                let d = mul(sub(c, heart), apart);
                let z = max(d.z, 0.0) + apart * 0.35 * self.parts[i].stage as f64;
                m.frame = Frame { x: f.x + f.c * d.x - f.s * d.y, y: f.y + f.s * d.x + f.c * d.y, z: f.z + z, c: f.c, s: f.s };
            }
            let p = &self.parts[i];
            m.close();
            let was = m.elems.len();
            m.el(p.kind, &p.name);
            let tint = m.tint;
            m.tint = p.tint;
            let mat = p.mat;
            match &p.form {
                Form::Path(line, w, h) => {
                    for k in 1..line.len() {
                        m.bar(mat, line[k - 1], line[k], *w, *h);
                    }
                }
                Form::Pole(a, b, ra, rb) => pole(m, mat, *a, *b, *ra, *rb),
                Form::Block(at, s, turn) => {
                    let (c, n) = (cos(*turn), sin(*turn));
                    let q = |x: f64, y: f64, z: f64| p3(at.x + c * x * s.x - n * y * s.y, at.y + n * x * s.x + c * y * s.y, at.z + z * s.z);
                    m.hexa(mat, [
                        q(-0.5, -0.5, 0.0), q(0.5, -0.5, 0.0), q(0.5, 0.5, 0.0), q(-0.5, 0.5, 0.0),
                        q(-0.5, -0.5, 1.0), q(0.5, -0.5, 1.0), q(0.5, 0.5, 1.0), q(-0.5, 0.5, 1.0),
                    ]);
                }
                Form::Turned(at, prof, seg) => {
                    let mut lifted = Vec::new();
                    for q in prof.iter() {
                        lifted.push((q.0, q.1 + at.z));
                    }
                    m.lathe(mat, at.x, at.y, &lifted, *seg, 0.0, TAU, 2);
                }
                Form::Skin(rows, t) => sheet(m, mat, rows, *t),
                Form::Prism(poly, z0, z1) => m.prism(mat, poly, *z0, *z1),
            }
            m.tint = tint;
            m.close();
            if m.elems.len() > was {
                let mut at = Vec::new();
                for r in m.elems[was].ranges.iter() {
                    at.push((r.mat, r.start, r.count));
                }
                self.parts[i].drawn = at;
            }
        }
        m.frame = f;
    }
}

/// Reads `step:4`, `apart:0.6`, `bare` and `quick` from the moves.
pub struct View {
    pub upto: usize,
    pub apart: f64,
    /// Without ground or water round it.
    pub bare: bool,
    /// Without measuring, for a game that builds many.
    pub quick: bool,
}

pub fn view(text: &str) -> View {
    let mut v = View { upto: 1000, apart: 0.0, bare: false, quick: false };
    for w in text.split(',') {
        let w = w.trim();
        if w.starts_with("step:") {
            v.upto = w[5..].parse::<usize>().unwrap_or(1000);
        } else if w.starts_with("apart:") {
            v.apart = limit(w[6..].parse::<f64>().unwrap_or(0.0), 0.0, 3.0);
        } else if w == "bare" {
            v.bare = true;
        } else if w == "quick" {
            v.quick = true;
        }
    }
    v
}

/// Measures and draws a finished list of parts, and leaves it in the model.
pub fn show(m: &mut Model, mut a: Assembly, v: &View) -> f64 {
    if !v.quick {
        a.measure(m);
    }
    a.draw(m, if v.upto == 0 { 1 } else { v.upto }, v.apart);
    let mut top = 0.0;
    for p in a.parts.iter() {
        for s in p.form.samples().iter() {
            top = max(top, s.0.z + s.1);
        }
    }
    m.made = Some(a);
    top
}
