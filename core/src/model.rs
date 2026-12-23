//! The building as data: typed elements, spaces, doors and rule checks, with
//! triangles grouped by material. Nothing here knows how it will be drawn.

use crate::math::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat {
    Stone, Limestone, Marble, Brick, Plaster, Concrete, Timber, DarkTimber, Thatch, ClayTile,
    Slate, GlazedTile, Glass, Steel, Bronze, Grass, Earth, Asphalt, Paving, Water,
    Leaf, Snow, Felt, Whitewash, RedPaint, Gold, DoorWood, Partition, FloorWood, FloorStone,
    Mudbrick, Granite, Crop, Fabric, Interior,
}

/// Name and base colour (sRGB). A renderer may ignore the colour.
pub const MATS: [(Mat, &str, u32); 35] = [
    (Mat::Stone, "stone", 0x9d968a), (Mat::Limestone, "limestone", 0xd3c7ab), (Mat::Marble, "marble", 0xe6e2d8),
    (Mat::Brick, "brick", 0x9a4f38), (Mat::Plaster, "plaster", 0xe4d8c0), (Mat::Concrete, "concrete", 0xa9a8a3),
    (Mat::Timber, "timber", 0xa9794a), (Mat::DarkTimber, "dark timber", 0x4a3526), (Mat::Thatch, "thatch", 0xa48a57),
    (Mat::ClayTile, "clay tile", 0xb0573a), (Mat::Slate, "slate", 0x4d555e), (Mat::GlazedTile, "glazed tile", 0x3f6b57),
    (Mat::Glass, "glass", 0x7fa3b5), (Mat::Steel, "steel", 0x7b8288), (Mat::Bronze, "bronze", 0x6d553c),
    (Mat::Grass, "grass", 0x71864a), (Mat::Earth, "earth", 0x8a6f50), (Mat::Asphalt, "asphalt", 0x4b4d50),
    (Mat::Paving, "paving", 0xb0aa9d), (Mat::Water, "water", 0x3f6f86), (Mat::Leaf, "leaf", 0x4f6b35),
    (Mat::Snow, "snow", 0xeef3f7), (Mat::Felt, "felt", 0xddd5c3), (Mat::Whitewash, "whitewash", 0xf1eee6),
    (Mat::RedPaint, "red paint", 0x8c2f25), (Mat::Gold, "gold", 0xc79a3a), (Mat::DoorWood, "door", 0x5b3f2b),
    (Mat::Partition, "partition", 0xece8df), (Mat::FloorWood, "wood floor", 0xb98f62), (Mat::FloorStone, "stone floor", 0xbcb5a6),
    (Mat::Mudbrick, "mudbrick", 0xb98d5e), (Mat::Granite, "granite", 0x84807c), (Mat::Crop, "crop", 0xb7a14e),
    (Mat::Fabric, "fabric", 0xb9ada0), (Mat::Interior, "core wall", 0xc9c6bd),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Wall, Slab, Column, Beam, Roof, Stair, Elevator, Door, Window, Railing, Vault, Ornament,
    Terrain, Road, Tree, Furniture, Footing, Partition, CurtainWall, Bridge,
}

/// Name and IFC 4 class.
pub fn kind_info(k: Kind) -> (&'static str, &'static str) {
    match k {
        Kind::Wall => ("wall", "IFCWALL"),
        Kind::Slab => ("slab", "IFCSLAB"),
        Kind::Column => ("column", "IFCCOLUMN"),
        Kind::Beam => ("beam", "IFCBEAM"),
        Kind::Roof => ("roof", "IFCROOF"),
        Kind::Stair => ("stair", "IFCSTAIR"),
        Kind::Elevator => ("elevator", "IFCTRANSPORTELEMENT"),
        Kind::Door => ("door", "IFCDOOR"),
        Kind::Window => ("window", "IFCWINDOW"),
        Kind::Railing => ("railing", "IFCRAILING"),
        Kind::Vault => ("vault", "IFCROOF"),
        Kind::Ornament => ("ornament", "IFCBUILDINGELEMENTPROXY"),
        Kind::Terrain => ("terrain", "IFCGEOGRAPHICELEMENT"),
        Kind::Road => ("road", "IFCGEOGRAPHICELEMENT"),
        Kind::Tree => ("tree", "IFCGEOGRAPHICELEMENT"),
        Kind::Furniture => ("furniture", "IFCFURNISHINGELEMENT"),
        Kind::Footing => ("footing", "IFCFOOTING"),
        Kind::Partition => ("partition", "IFCWALL"),
        Kind::CurtainWall => ("curtain wall", "IFCCURTAINWALL"),
        Kind::Bridge => ("bridge", "IFCBUILDINGELEMENTPROXY"),
    }
}

pub struct Buf {
    pub pos: Vec<f32>,
    /// x, y, z of the normal and the tint, one byte each.
    pub nrm: Vec<i8>,
}

pub struct Range {
    pub elem: usize,
    pub mat: usize,
    pub start: usize,
    pub count: usize,
}

pub struct Elem {
    pub kind: Kind,
    pub name: String,
    pub storey: i32,
    pub ranges: Vec<Range>,
}

pub struct Space {
    pub name: String,
    pub storey: i32,
    /// Corners in the model's coordinates.
    pub corners: [V2; 4],
    pub area: f64,
    pub height: f64,
    pub glazing: f64,
    pub habitable: bool,
    /// Net floor area per person in square metres, or 0.
    pub load: f64,
    pub exit: bool,
}

pub struct DoorLink {
    pub a: usize,
    /// `OUTSIDE` for a door to open air.
    pub b: usize,
    pub at: V2,
    pub width: f64,
}
pub const OUTSIDE: usize = 999_999_999;

pub struct Storey {
    pub level: f64,
    pub height: f64,
}

pub struct Check {
    pub rule: &'static str,
    pub tested: usize,
    pub failed: usize,
    pub worst: f64,
}

pub struct PlanLine {
    pub storey: i32,
    /// 0 solid wall, 1 window, 2 door, 3 stair or lift line.
    pub kind: u8,
    pub a: V2,
    pub b: V2,
    pub t: f64,
}

#[derive(Clone, Copy)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub c: f64,
    pub s: f64,
}

pub struct Model {
    pub title: String,
    pub bufs: Vec<Buf>,
    pub elems: Vec<Elem>,
    pub spaces: Vec<Space>,
    pub doors: Vec<DoorLink>,
    pub storeys: Vec<Storey>,
    pub checks: Vec<Check>,
    pub plan: Vec<PlanLine>,
    pub facts: Vec<(String, String)>,
    pub frame: Frame,
    pub storey: i32,
    pub tint: i8,
    /// 0 full detail with interiors, 1 outside only.
    pub lod: u8,
    marks: Vec<usize>,
}

impl Model {
    pub fn new() -> Model {
        let mut bufs = Vec::new();
        let mut marks = Vec::new();
        for _ in 0..MATS.len() {
            bufs.push(Buf { pos: Vec::new(), nrm: Vec::new() });
            marks.push(0);
        }
        Model {
            title: String::new(), bufs, elems: Vec::new(), spaces: Vec::new(), doors: Vec::new(),
            storeys: Vec::new(), checks: Vec::new(), plan: Vec::new(), facts: Vec::new(),
            frame: Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 },
            storey: 0, tint: 0, lod: 0, marks,
        }
    }

    pub fn fact(&mut self, k: &str, v: String) {
        self.facts.push((k.to_string(), v));
    }

    pub fn place(&mut self, x: f64, y: f64, z: f64, angle: f64) {
        self.frame = Frame { x, y, z, c: cos(angle), s: sin(angle) };
    }

    pub fn world(&self, p: V2) -> V2 {
        let f = self.frame;
        p2(f.x + f.c * p.x - f.s * p.y, f.y + f.s * p.x + f.c * p.y)
    }

    /// Closes the current element and opens another.
    pub fn el(&mut self, kind: Kind, name: &str) {
        self.close();
        self.elems.push(Elem { kind, name: name.to_string(), storey: self.storey, ranges: Vec::new() });
    }

    pub fn close(&mut self) {
        let id = self.elems.len();
        for i in 0..self.bufs.len() {
            let now = self.bufs[i].pos.len() / 3;
            let was = self.marks[i];
            if now > was {
                if id > 0 {
                    let r = Range { elem: id - 1, mat: i, start: was, count: now - was };
                    self.elems[id - 1].ranges.push(r);
                }
                self.marks[i] = now;
            }
        }
        if id > 0 && self.elems[id - 1].ranges.is_empty() {
            self.elems.pop();
        }
    }

    pub fn triangles(&self) -> usize {
        let mut n = 0;
        for b in self.bufs.iter() {
            n += b.pos.len() / 9;
        }
        n
    }

    /// Records one measurement against a rule. `low` says that the measured
    /// value has to stay at or below the limit, and otherwise at or above it.
    pub fn check(&mut self, rule: &'static str, value: f64, bound: f64, low: bool) {
        let ok = if low { value <= bound + 1e-6 } else { value >= bound - 1e-6 };
        for i in 0..self.checks.len() {
            if self.checks[i].rule == rule {
                let c = &mut self.checks[i];
                c.tested += 1;
                if !ok {
                    c.failed += 1;
                }
                if (low && value > c.worst) || (!low && value < c.worst) {
                    c.worst = value;
                }
                return;
            }
        }
        self.checks.push(Check { rule, tested: 1, failed: if ok { 0 } else { 1 }, worst: value });
    }

    fn vertex(&mut self, m: Mat, p: V3, n: V3) {
        let f = self.frame;
        let tint = self.tint;
        let b = &mut self.bufs[m as usize];
        b.pos.push((f.x + f.c * p.x - f.s * p.y) as f32);
        b.pos.push((f.y + f.s * p.x + f.c * p.y) as f32);
        b.pos.push((f.z + p.z) as f32);
        b.nrm.push(((f.c * n.x - f.s * n.y) * 127.0) as i8);
        b.nrm.push(((f.s * n.x + f.c * n.y) * 127.0) as i8);
        b.nrm.push((n.z * 127.0) as i8);
        b.nrm.push(tint);
    }

    pub fn tri_n(&mut self, m: Mat, a: V3, b: V3, c: V3, na: V3, nb: V3, nc: V3) {
        if len(cross(sub(b, a), sub(c, a))) < 1e-9 {
            return;
        }
        self.vertex(m, a, na);
        self.vertex(m, b, nb);
        self.vertex(m, c, nc);
    }
    pub fn tri(&mut self, m: Mat, a: V3, b: V3, c: V3) {
        let n = unit(cross(sub(b, a), sub(c, a)));
        self.tri_n(m, a, b, c, n, n, n);
    }
    pub fn quad(&mut self, m: Mat, a: V3, b: V3, c: V3, d: V3) {
        self.tri(m, a, b, c);
        self.tri(m, a, c, d);
    }
    /// Bottom ring then top ring, each anticlockwise from above.
    pub fn hexa(&mut self, m: Mat, p: [V3; 8]) {
        self.quad(m, p[3], p[2], p[1], p[0]);
        self.quad(m, p[4], p[5], p[6], p[7]);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad(m, p[i], p[j], p[4 + j], p[4 + i]);
        }
    }
    pub fn cube(&mut self, m: Mat, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
        if x1 - x0 < 1e-6 || y1 - y0 < 1e-6 || z1 - z0 < 1e-6 {
            return;
        }
        self.hexa(m, [
            p3(x0, y0, z0), p3(x1, y0, z0), p3(x1, y1, z0), p3(x0, y1, z0),
            p3(x0, y0, z1), p3(x1, y0, z1), p3(x1, y1, z1), p3(x0, y1, z1),
        ]);
    }
    /// A bar of rectangular section between two points.
    pub fn bar(&mut self, m: Mat, a: V3, b: V3, w: f64, h: f64) {
        let d = unit(sub(b, a));
        let mut side = cross(d, p3(0.0, 0.0, 1.0));
        if len(side) < 1e-6 {
            side = p3(1.0, 0.0, 0.0);
        }
        let side = mul(unit(side), w / 2.0);
        let up = mul(unit(cross(side, d)), h / 2.0);
        let q = |o: V3, i: f64, j: f64| add(o, add(mul(side, i), mul(up, j)));
        self.hexa(m, [
            q(a, 1.0, -1.0), q(b, 1.0, -1.0), q(b, -1.0, -1.0), q(a, -1.0, -1.0),
            q(a, 1.0, 1.0), q(b, 1.0, 1.0), q(b, -1.0, 1.0), q(a, -1.0, 1.0),
        ]);
    }

    /// A surface through rows of points. Mode 0 is faceted, 1 is smooth, and
    /// 2 is smooth along each row but creased between rows.
    pub fn grid(&mut self, m: Mat, g: &Vec<Vec<V3>>, closed: bool, mode: u8) {
        let rows = g.len();
        if rows < 2 {
            return;
        }
        let cols = g[0].len();
        let zero = p3(0.0, 0.0, 0.0);
        let mut whole: Vec<Vec<V3>> = Vec::new();
        if mode == 1 {
            for _ in 0..rows {
                whole.push(vec![zero; cols]);
            }
            for i in 0..rows - 1 {
                for j in 0..cols - 1 {
                    let n = add(
                        cross(sub(g[i][j + 1], g[i][j]), sub(g[i + 1][j], g[i][j])),
                        cross(sub(g[i + 1][j], g[i + 1][j + 1]), sub(g[i][j + 1], g[i + 1][j + 1])),
                    );
                    whole[i][j] = add(whole[i][j], n);
                    whole[i][j + 1] = add(whole[i][j + 1], n);
                    whole[i + 1][j] = add(whole[i + 1][j], n);
                    whole[i + 1][j + 1] = add(whole[i + 1][j + 1], n);
                }
            }
            for i in 0..rows {
                if closed {
                    let s = add(whole[i][0], whole[i][cols - 1]);
                    whole[i][0] = s;
                    whole[i][cols - 1] = s;
                }
                for j in 0..cols {
                    whole[i][j] = unit(whole[i][j]);
                }
            }
        }
        for i in 0..rows - 1 {
            let mut band: Vec<V3> = Vec::new();
            if mode == 2 {
                band = vec![zero; cols];
                for j in 0..cols - 1 {
                    let n = add(
                        cross(sub(g[i][j + 1], g[i][j]), sub(g[i + 1][j], g[i][j])),
                        cross(sub(g[i + 1][j], g[i + 1][j + 1]), sub(g[i][j + 1], g[i + 1][j + 1])),
                    );
                    band[j] = add(band[j], n);
                    band[j + 1] = add(band[j + 1], n);
                }
                if closed {
                    let s = add(band[0], band[cols - 1]);
                    band[0] = s;
                    band[cols - 1] = s;
                }
                for j in 0..cols {
                    band[j] = unit(band[j]);
                }
            }
            for j in 0..cols - 1 {
                let (a, b, c, d) = (g[i][j], g[i][j + 1], g[i + 1][j + 1], g[i + 1][j]);
                if mode == 0 {
                    self.quad(m, a, b, c, d);
                } else if mode == 1 {
                    let (na, nb, nc, nd) = (whole[i][j], whole[i][j + 1], whole[i + 1][j + 1], whole[i + 1][j]);
                    self.tri_n(m, a, b, c, na, nb, nc);
                    self.tri_n(m, a, c, d, na, nc, nd);
                } else {
                    let (na, nb) = (band[j], band[j + 1]);
                    self.tri_n(m, a, b, c, na, nb, nb);
                    self.tri_n(m, a, c, d, na, nb, na);
                }
            }
        }
    }

    /// Turns a profile of (radius, height) about a vertical axis.
    pub fn lathe(&mut self, m: Mat, cx: f64, cy: f64, prof: &[(f64, f64)], seg: usize, a0: f64, a1: f64, mode: u8) {
        let mut g = Vec::new();
        for i in 0..prof.len() {
            let (r, z) = prof[i];
            let mut row = Vec::new();
            for k in 0..seg + 1 {
                let a = lerp(a0, a1, k as f64 / seg as f64);
                row.push(p3(cx + r * cos(a), cy + r * sin(a), z));
            }
            g.push(row);
        }
        self.grid(m, &g, a1 - a0 > TAU - 1e-6, mode);
    }
    pub fn drum(&mut self, m: Mat, cx: f64, cy: f64, r: f64, z0: f64, z1: f64, seg: usize) {
        self.lathe(m, cx, cy, &[(0.0, z0), (r, z0), (r, z1), (0.0, z1)], seg, 0.0, TAU, 2);
    }
    /// A ring wall with an inner radius.
    pub fn tube(&mut self, m: Mat, cx: f64, cy: f64, r0: f64, r1: f64, z0: f64, z1: f64, seg: usize, a0: f64, a1: f64) {
        self.lathe(m, cx, cy, &[(r0, z0), (r1, z0), (r1, z1), (r0, z1), (r0, z0)], seg, a0, a1, 2);
    }

    /// A vertical prism on a simple anticlockwise polygon.
    pub fn prism(&mut self, m: Mat, poly: &[V2], z0: f64, z1: f64) {
        let n = poly.len();
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            self.quad(m, p3(a.x, a.y, z0), p3(b.x, b.y, z0), p3(b.x, b.y, z1), p3(a.x, a.y, z1));
        }
        self.cap(m, poly, z1, true);
        self.cap(m, poly, z0, false);
    }

    /// Fills a simple anticlockwise polygon by clipping ears.
    pub fn cap(&mut self, m: Mat, poly: &[V2], z: f64, up: bool) {
        let mut left: Vec<V2> = Vec::new();
        for p in poly.iter() {
            left.push(*p);
        }
        let turn = |a: V2, b: V2, c: V2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        let mut guard = 0;
        while left.len() > 2 && guard < 4000 {
            guard += 1;
            let n = left.len();
            let mut cut = n;
            for i in 0..n {
                let (a, b, c) = (left[(i + n - 1) % n], left[i], left[(i + 1) % n]);
                if turn(a, b, c) <= 0.0 {
                    continue;
                }
                let mut clear = true;
                for k in 0..n {
                    let q = left[k];
                    if q == a || q == b || q == c {
                        continue;
                    }
                    if turn(a, b, q) >= 0.0 && turn(b, c, q) >= 0.0 && turn(c, a, q) >= 0.0 {
                        clear = false;
                        break;
                    }
                }
                if clear {
                    cut = i;
                    break;
                }
            }
            if cut == n {
                cut = 0;
            }
            let (a, b, c) = (left[(cut + n - 1) % n], left[cut], left[(cut + 1) % n]);
            let at = |p: V2| p3(p.x, p.y, z);
            if up {
                self.tri(m, at(a), at(b), at(c));
            } else {
                self.tri(m, at(c), at(b), at(a));
            }
            left.remove(cut);
        }
    }

    /// Adds a rectangular space and returns its index.
    pub fn space(&mut self, name: &str, x0: f64, y0: f64, x1: f64, y1: f64, height: f64, load: f64, habitable: bool) -> usize {
        let c = [self.world(p2(x0, y0)), self.world(p2(x1, y0)), self.world(p2(x1, y1)), self.world(p2(x0, y1))];
        self.spaces.push(Space {
            name: name.to_string(), storey: self.storey, corners: c, area: (x1 - x0) * (y1 - y0),
            height, glazing: 0.0, habitable, load, exit: false,
        });
        self.spaces.len() - 1
    }
    pub fn link(&mut self, a: usize, b: usize, x: f64, y: f64, width: f64) {
        let at = self.world(p2(x, y));
        self.doors.push(DoorLink { a, b, at, width });
    }
    pub fn line(&mut self, kind: u8, a: V2, b: V2, t: f64) {
        if self.lod == 0 {
            let l = PlanLine { storey: self.storey, kind, a: self.world(a), b: self.world(b), t };
            self.plan.push(l);
        }
    }
}
