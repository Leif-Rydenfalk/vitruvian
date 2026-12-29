//! The building as data: typed elements, spaces, doors and rule checks, with
//! triangles grouped by material. Nothing here knows how it will be drawn.

use crate::math::*;
use crate::region::{follow, Arc};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat {
    Stone, Limestone, Marble, Brick, Plaster, Concrete, Timber, DarkTimber, Thatch, ClayTile,
    Slate, GlazedTile, Glass, Steel, Bronze, Grass, Earth, Asphalt, Paving, Water,
    Leaf, Snow, Felt, Whitewash, RedPaint, Gold, DoorWood, Partition, FloorWood, FloorStone,
    Mudbrick, Granite, Crop, Fabric, Interior,
    Linen, Leather, Rug, Worktop, Ceramic, Tile, Chrome, Mirror, Lamp, Screen,
    Books, DarkMetal, RedLight, AmberLight, GreenLight, CarPaint, Rubber, Ceiling, Curtain, Oak,
    Section, Tatami, Blossom, Mosaic, SignBlue,
    /// Coated glass of tall buildings, which mirrors the sky.
    Glazing,
    /// Bright, brushed sheet metal.
    Titanium,
    /// Molten rock: it gives light rather than taking it.
    Lava,
    /// Dark stone that water never leaves.
    WetStone,
    /// What grows on the north face of it.
    Moss,
    /// Leaded lights, each quarry its own colour.
    Stained,
    /// Deep red cloth with a pile.
    Velvet,
    /// A knotted carpet, its field full of flowers and medallions.
    Carpet,
    /// Gel-coated glass fibre, in the colours that water slides are made in.
    Aqua,
    Lagoon,
    Citrus,
    Coral,
    Violet,
    Lime,
    ShellWhite,
    /// Non-slip deck tiling round water, and the blue tiling of a pool tank.
    WetDeck,
    PoolTile,
    /// Water in a pool or a slide: one sees the tiles through it.
    Pool,
    /// Dry beach sand, and the skin of the people who lie on it.
    Sand,
    SkinFair,
    SkinTan,
    SkinDark,
    // Keep existing material indices stable for the viewer.
    CharcoalVelvet, Boucle, BlackLeather, Olive, WoolRed, WoolNavy, WoolCream, Jute, Walnut, BlackMarble, RedClay, Baize, VioletLight, BlueLight, RoughStone, PlantLeaf, BottleGreen, Amber, TintedGlass, Headlight, Taillight, BottlePaint, SandPaint, WinePaint, WovenCarpet, Dusk, Horizon, Daylight, Slick,
}

/// Name and base colour (sRGB). A renderer may ignore the colour.
pub const MATS: [(Mat, &str, u32); 111] = [
    (Mat::Stone, "stone", 0x9d968a), (Mat::Limestone, "limestone", 0xd3c7ab), (Mat::Marble, "marble", 0xe6e2d8),
    (Mat::Brick, "brick", 0x9a4f38), (Mat::Plaster, "plaster", 0xe4d8c0), (Mat::Concrete, "concrete", 0xa9a8a3),
    (Mat::Timber, "timber", 0xa9794a), (Mat::DarkTimber, "dark timber", 0x4a3526), (Mat::Thatch, "thatch", 0xa48a57),
    (Mat::ClayTile, "clay tile", 0xb0573a), (Mat::Slate, "slate", 0x4d555e), (Mat::GlazedTile, "glazed tile", 0x3f6b57),
    (Mat::Glass, "glass", 0x7fa3b5), (Mat::Steel, "steel", 0x7b8288), (Mat::Bronze, "bronze", 0x6d553c),
    (Mat::Grass, "grass", 0x71864a), (Mat::Earth, "earth", 0x8a6f50), (Mat::Asphalt, "asphalt", 0x4b4d50),
    (Mat::Paving, "paving", 0xb0aa9d), (Mat::Water, "water", 0x3f6f86), (Mat::Leaf, "leaf", 0x7a9450),
    (Mat::Snow, "snow", 0xeef3f7), (Mat::Felt, "felt", 0xddd5c3), (Mat::Whitewash, "whitewash", 0xf1eee6),
    (Mat::RedPaint, "red paint", 0x8c2f25), (Mat::Gold, "gold", 0xc79a3a), (Mat::DoorWood, "door", 0x5b3f2b),
    (Mat::Partition, "partition", 0xece8df), (Mat::FloorWood, "wood floor", 0xb98f62), (Mat::FloorStone, "stone floor", 0xbcb5a6),
    (Mat::Mudbrick, "mudbrick", 0xb98d5e), (Mat::Granite, "granite", 0x84807c), (Mat::Crop, "crop", 0xb7a14e),
    (Mat::Fabric, "fabric", 0x8d8f8c), (Mat::Interior, "core wall", 0xc9c6bd),
    (Mat::Linen, "linen", 0xe9e6df), (Mat::Leather, "leather", 0x7a4a2c), (Mat::Rug, "rug", 0x9c8f7d),
    (Mat::Worktop, "worktop", 0xd9d7d2), (Mat::Ceramic, "ceramic", 0xf3f3f0), (Mat::Tile, "wall tile", 0xe3e5e2),
    (Mat::Chrome, "chrome", 0xd0d3d6), (Mat::Mirror, "mirror", 0xe8edee), (Mat::Lamp, "lamp", 0xffe2b5),
    (Mat::Screen, "screen", 0x101214), (Mat::Books, "books", 0x7d5a48), (Mat::DarkMetal, "dark metal", 0x2b2d2f),
    (Mat::RedLight, "red light", 0xff2a1a), (Mat::AmberLight, "amber light", 0xffa31a), (Mat::GreenLight, "green light", 0x1ee07a),
    (Mat::CarPaint, "car paint", 0x6f8fa3), (Mat::Rubber, "rubber", 0x1d1d1e), (Mat::Ceiling, "ceiling", 0xf4f2ec),
    (Mat::Curtain, "curtain", 0xd8d0c0), (Mat::Oak, "oak", 0xb08a5b),
    (Mat::Section, "section", 0x33302d), (Mat::Tatami, "tatami", 0xb9b07a), (Mat::Blossom, "blossom", 0xc8417e),
    (Mat::Mosaic, "mosaic", 0xc9bca2), (Mat::SignBlue, "sign", 0x1c4f9c), (Mat::Glazing, "coated glass", 0x9db9c6),
    (Mat::Titanium, "titanium", 0xc3c5c4),
    (Mat::Lava, "lava", 0xff4a12), (Mat::WetStone, "wet stone", 0x3d4044), (Mat::Moss, "moss", 0x4c5c33),
    (Mat::Stained, "stained glass", 0x3a4e9c),
    (Mat::Velvet, "velvet", 0x6e1820), (Mat::Carpet, "carpet", 0x7c241d),
    (Mat::Aqua, "aqua fibreglass", 0x1aa6c4), (Mat::Lagoon, "lagoon fibreglass", 0x1c62b4),
    (Mat::Citrus, "citrus fibreglass", 0xf0bb1c), (Mat::Coral, "coral fibreglass", 0xe6512c),
    (Mat::Violet, "violet fibreglass", 0x7a4bab), (Mat::Lime, "lime fibreglass", 0x6cbd40),
    (Mat::ShellWhite, "white fibreglass", 0xedf1f2),
    (Mat::WetDeck, "wet deck", 0xc3b8a6), (Mat::PoolTile, "pool tile", 0x2f90b5),
    (Mat::Pool, "pool water", 0x18a7c4),
    (Mat::Sand, "sand", 0xdcc08c), (Mat::SkinFair, "fair skin", 0xd9a07c),
    (Mat::SkinTan, "tan skin", 0xb0744c), (Mat::SkinDark, "dark skin", 0x6b4129),
    (Mat::CharcoalVelvet, "charcoal velvet", 0x353130),
    (Mat::Boucle, "cream boucle", 0xd8cdb9),
    (Mat::BlackLeather, "black leather", 0x211d1b),
    (Mat::Olive, "olive cloth", 0x565240),
    (Mat::WoolRed, "red wool", 0x7d2a20),
    (Mat::WoolNavy, "navy wool", 0x222c44),
    (Mat::WoolCream, "cream wool", 0xcab48f),
    (Mat::Jute, "jute", 0xa98a5c),
    (Mat::Walnut, "walnut", 0x64432c),
    (Mat::BlackMarble, "black marble", 0x1a1b1d),
    (Mat::RedClay, "red clay", 0xa04f38),
    (Mat::Baize, "baize", 0x1f5a3c),
    (Mat::VioletLight, "violet light", 0x7a45ff),
    (Mat::BlueLight, "blue light", 0x4aa6ff),
    (Mat::RoughStone, "rough stone", 0x77736b),
    (Mat::PlantLeaf, "plant leaf", 0x3c5a2c),
    (Mat::BottleGreen, "green bottle", 0x1f3a26),
    (Mat::Amber, "amber glass", 0x9a5418),
    (Mat::TintedGlass, "tinted window", 0x14181b),
    (Mat::Headlight, "headlight", 0xf2f4f2),
    (Mat::Taillight, "tail light", 0x8f1410),
    (Mat::BottlePaint, "green car paint", 0x1f3a31),
    (Mat::SandPaint, "sand car paint", 0x9a9a7c),
    (Mat::WinePaint, "wine car paint", 0x4a1018),
    (Mat::WovenCarpet, "woven carpet", 0xb39a78),
    (Mat::Dusk, "dusk light", 0x8d86a4),
    (Mat::Horizon, "horizon light", 0xe0824a),
    (Mat::Daylight, "day light", 0xcfe2f7),
    (Mat::Slick, "wet fibreglass", 0xf1f4f4),
];

pub fn mat_name(m: Mat) -> &'static str {
    MATS[m as usize].1
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Wall, Slab, Column, Beam, Roof, Stair, Elevator, Door, Window, Railing, Vault, Ornament,
    Terrain, Road, Tree, Furniture, Footing, Partition, CurtainWall, Bridge, Duct,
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
        Kind::Duct => ("air duct", "IFCDUCTSEGMENT"),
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
    /// Height of its floor in the model's coordinates.
    pub level: f64,
    /// Corners in the model's coordinates.
    pub corners: [V2; 4],
    /// The floor itself in convex pieces, where four corners cannot say it.
    pub parts: Vec<Vec<V2>>,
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

/// One storey of the building. `level` is the top of its finished floor.
/// `height` is floor to floor: the step up to the level of the storey above,
/// and for the topmost storey the height of its own room. The inspector
/// measures the steps between the levels against these heights, so a storey
/// that records a clear height instead will be reported as a disagreement.
pub struct Storey {
    pub level: f64,
    pub height: f64,
}

/// What a building is used for, named as the occupancy groups of the building
/// code name it. Rules of fire, water, air and access follow from it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Occ {
    /// Not stated yet.
    None,
    /// A-3: worship, libraries, galleries, halls and other gatherings.
    Assembly,
    /// B: offices and services over a counter.
    Business,
    /// E: schools below college age.
    School,
    /// F-1: making things.
    Factory,
    /// I-2: care for people who stay the night.
    Care,
    /// M: shops.
    Shop,
    /// R-1: hotels and other beds for a night.
    Hotel,
    /// R-2: flats and other homes of more than two households.
    Flats,
    /// R-3: one or two households.
    House,
    /// S-1: storage.
    Store,
    /// U: nobody lives or works in it.
    Utility,
}

/// How far a model is measured against the codes of a new building.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// As a new building.
    New,
    /// Existing or historic: not checked as new.
    Historic,
    /// A study of form, or of one room, and not a whole building with services.
    Study,
}

pub struct Check {
    pub rule: &'static str,
    pub tested: usize,
    pub failed: usize,
    pub worst: f64,
}

/// A rule that the person asked for, and how the building answers it.
pub struct Asked {
    pub text: String,
    pub measure: String,
    pub sign: &'static str,
    pub value: Option<f64>,
    pub bound: Option<f64>,
    pub ok: bool,
}

/// How one wish came out when books of rules were merged.
#[derive(Clone)]
pub struct Verdict {
    pub rule: String,
    /// agree, add, move, meet, one room or law.
    pub kind: &'static str,
    /// Who wished what, and why.
    pub sides: Vec<(String, String, String)>,
    pub result: String,
    /// The same thing measured on the finished building.
    pub built: String,
}

#[derive(Clone)]
pub struct PlanLine {
    pub storey: i32,
    /// 0 solid wall, 1 window, 2 door, 3 stair or lift line, 4 open arch.
    pub kind: u8,
    pub a: V2,
    pub b: V2,
    pub t: f64,
    /// Glass, or too low to carry a floor.
    pub veil: bool,
    /// Height of the floor it stands on.
    pub z: f64,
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
    /// What the building is used for.
    pub occ: Occ,
    /// A place under the open sky with a fence round it and no roof over it.
    pub open_air: bool,
    /// The way to a stair was measured over the floor itself.
    pub paced: bool,
    /// How far it is measured against the codes of a new building.
    pub stage: Stage,
    /// Heat let through the shell, in W/m2K: wall, glass, roof, floor.
    /// Zero where the services module has not worked it out.
    pub shell_u: [f64; 4],
    pub bufs: Vec<Buf>,
    /// The light on each corner of each triangle, by material, where the
    /// model works out its own light: the root of a quarter of it.
    pub lit: Vec<Vec<u8>>,
    pub elems: Vec<Elem>,
    pub spaces: Vec<Space>,
    pub doors: Vec<DoorLink>,
    /// Optional station traversal data, in join order.
    pub station_connectors: Vec<crate::graph3d::station::ConnectorMeta>,
    /// Full-precision placement and connectivity behind a mixed-structure scene.
    pub structure_graph: Option<Box<crate::graph3d::structures::StructureGraph>>,
    pub storeys: Vec<Storey>,
    pub checks: Vec<Check>,
    pub asked: Vec<Asked>,
    pub merged: Vec<Verdict>,
    /// The highest point that was built.
    pub top: f64,
    pub plan: Vec<PlanLine>,
    /// What it is built of, member by member.
    pub bones: Vec<crate::bones::Member>,
    /// The wall being drawn carries nothing.
    pub veil: bool,
    pub facts: Vec<(String, String)>,
    pub frame: Frame,
    pub storey: i32,
    pub tint: i8,
    /// 0 full detail with interiors, 1 outside only.
    pub lod: u8,
    /// Leaves on each broad tree, or 0 for a tree seen from afar.
    pub leaves: usize,
    /// Frames of windows.
    pub sash: Mat,
    /// Inner face of outside walls, if it differs from the outside.
    pub lining: Option<Mat>,
    /// Nothing is built above this height, and solids are capped there.
    pub cut: f64,
    /// The axis that the plan follows, or nothing for a straight one.
    pub axis: Vec<Arc>,
    /// Where the whole of it stands, after the axis.
    pub base: Frame,
    /// The storey being built and the height of its floor.
    pub deck: Option<(i32, f64)>,
    /// Places the surroundings answer to: a name, a point and the way out.
    pub spots: Vec<(&'static str, V2, V2)>,
    /// The part that a picture should show: two corners, or nothing.
    pub focus: Option<[f64; 6]>,
    /// Ways through the grounds, from the garden door to a named place.
    /// Land that belongs to the building, for setting it among others.
    pub lot: Option<[f64; 4]>,
    pub walks: Vec<(&'static str, Vec<V2>)>,
    /// Firm ground above the street: four corners, a height, and 1 where
    /// a building of its own stands there, or 2 for a house.
    pub firm: Vec<([V2; 4], f64, u8)>,
    /// Columns that must be at least so thick: storey, foot and side.
    pub thick: Vec<(i32, V2, f64)>,
    /// The same, as the last calculation asks for it.
    pub thicker: Vec<(i32, V2, f64)>,
    /// Holes in the floor of a storey that a room reaches across.
    pub voids: Vec<(i32, [V2; 4])>,
    /// Walls that must be at least so thick: storey, ends and thickness.
    pub stout: Vec<(i32, V2, V2, f64)>,
    pub stouter: Vec<(i32, V2, V2, f64)>,
    /// Columns to add: storey, place, height of the floor and of the storey.
    pub props: Vec<(i32, V2, f64, f64)>,
    pub propped: Vec<(i32, V2, f64, f64)>,
    /// A draft: the furniture stays out.
    pub bare: bool,
    /// Its walls, frame and floors are of cast concrete throughout.
    pub cast: bool,
    /// Keep the plan where the details are left out.
    pub plain: bool,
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
            station_connectors: Vec::new(),
            structure_graph: None,
            stout: Vec::new(), stouter: Vec::new(), props: Vec::new(), propped: Vec::new(), bare: false, cast: false, firm: Vec::new(), voids: Vec::new(), thick: Vec::new(), thicker: Vec::new(), plain: false, title: String::new(), occ: Occ::None, open_air: false, paced: false, stage: Stage::New, shell_u: [0.0; 4], bufs, lit: Vec::new(), elems: Vec::new(), spaces: Vec::new(), doors: Vec::new(),
            storeys: Vec::new(), checks: Vec::new(), asked: Vec::new(), merged: Vec::new(), top: 0.0, plan: Vec::new(), bones: Vec::new(), veil: false, facts: Vec::new(),
            frame: Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 },
            storey: 0, tint: 0, lod: 0, leaves: 0, sash: Mat::Timber, lining: None, cut: 1.0e9, axis: Vec::new(), base: Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0 }, deck: None, spots: Vec::new(), focus: None, walks: Vec::new(), lot: None, marks,
        }
    }

    /// Points pictures at the rooms that stand now, up to `top`.
    pub fn look_at_rooms(&mut self, top: f64) {
        let mut b = [1.0e9, 1.0e9, 0.0, -1.0e9, -1.0e9, top];
        for s in self.spaces.iter() {
            for c in s.corners.iter() {
                b[0] = min(b[0], c.x);
                b[1] = min(b[1], c.y);
                b[3] = max(b[3], c.x);
                b[4] = max(b[4], c.y);
            }
        }
        if b[3] > b[0] {
            self.focus = Some(b);
        }
    }

    pub fn fact(&mut self, k: &str, v: String) {
        self.facts.push((k.to_string(), v));
    }

    pub fn place(&mut self, x: f64, y: f64, z: f64, angle: f64) {
        self.frame = Frame { x, y, z, c: cos(angle), s: sin(angle) };
    }

    fn level(&self, p: V2) -> V2 {
        let f = self.frame;
        p2(f.x + f.c * p.x - f.s * p.y, f.y + f.s * p.x + f.c * p.y)
    }
    pub fn world(&self, p: V2) -> V2 {
        let q = self.level(p);
        let q = if self.axis.is_empty() { q } else { follow(&self.axis, q.x, q.y).0 };
        let b = self.base;
        p2(b.x + b.c * q.x - b.s * q.y, b.y + b.s * q.x + b.c * q.y)
    }
    /// Notes a place on an outside wall, with the way out of it.
    pub fn spot(&mut self, name: &'static str, at: V2, out: V2) {
        let (a, b) = (self.world(at), self.world(p2(at.x + out.x * 0.1, at.y + out.y * 0.1)));
        let l = max(dist2(a, b), 1e-9);
        self.spots.push((name, a, p2((b.x - a.x) / l, (b.y - a.y) / l)));
    }

    /// Moves the drawing axes to a point in the present ones, turned by
    /// quarter turns, and returns the present axes to go back to.
    pub fn seat(&mut self, x: f64, y: f64, z: f64, quarter: u8) -> Frame {
        let f = self.frame;
        let p = self.level(p2(x, y));
        let (c, s) = match quarter % 4 {
            0 => (1.0, 0.0),
            1 => (0.0, 1.0),
            2 => (-1.0, 0.0),
            _ => (0.0, -1.0),
        };
        self.frame = Frame { x: p.x, y: p.y, z: f.z + z, c: f.c * c - f.s * s, s: f.s * c + f.c * s };
        f
    }

    /// Closes the current element and opens another.
    pub fn el(&mut self, kind: Kind, name: &str) {
        self.close();
        self.elems.push(Elem { kind, name: name.to_string(), storey: self.storey, ranges: Vec::new() });
    }

    /// The thickness of a wall, after what the last calculation asked for.
    pub fn stouten(&self, a: V2, b: V2, t: f64) -> f64 {
        let mut t = t;
        if self.stout.is_empty() {
            return t;
        }
        let (a, b) = (self.world(a), self.world(b));
        let c = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        for s in self.stout.iter() {
            if s.0 != self.storey {
                continue;
            }
            let l = dist2(s.1, s.2);
            if l < 1e-6 {
                continue;
            }
            let (dx, dy) = ((s.2.x - s.1.x) / l, (s.2.y - s.1.y) / l);
            let off = |p: V2| (p.x - s.1.x) * -dy + (p.y - s.1.y) * dx;
            let u = (c.x - s.1.x) * dx + (c.y - s.1.y) * dy;
            let near = |p: V2| off(p) < 0.3 && off(p) > -0.3;
            if near(a) && near(b) && u > -0.2 && u < l + 0.2 {
                t = max(t, s.3);
            }
        }
        t
    }

    /// The thickest that any stretch of wall along a line has become, for
    /// what hangs on that wall and must not end up inside it.
    pub fn stoutest(&self, a: V2, b: V2, t: f64) -> f64 {
        let mut t = self.stouten(a, b, t);
        let (a, b) = (self.world(a), self.world(b));
        let l = dist2(a, b);
        if l < 1e-6 {
            return t;
        }
        let (dx, dy) = ((b.x - a.x) / l, (b.y - a.y) / l);
        let to = |p: V2| ((p.x - a.x) * dx + (p.y - a.y) * dy, (p.y - a.y) * dx - (p.x - a.x) * dy);
        for s in self.stout.iter().filter(|s| s.0 == self.storey) {
            let (p, q) = (to(s.1), to(s.2));
            if max(p.1, -p.1) < 0.3 && max(q.1, -q.1) < 0.3 && min(max(p.0, q.0), l) - max(min(p.0, q.0), 0.0) > 0.2 {
                t = max(t, s.3);
            }
        }
        t
    }

    /// Gives the element being built another name.
    pub fn rename(&mut self, name: &str) {
        if let Some(e) = self.elems.last_mut() {
            e.name = name.to_string();
        }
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

    /// Every corner that was drawn, but for one material.
    pub fn corners(&self, but: Mat) -> Vec<V3> {
        let mut v = Vec::new();
        for (i, b) in self.bufs.iter().enumerate() {
            if i == but as usize {
                continue;
            }
            for p in b.pos.chunks(3) {
                v.push(p3(p[0] as f64, p[1] as f64, p[2] as f64));
            }
        }
        v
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
        self.push(m, p3(f.x + f.c * p.x - f.s * p.y, f.y + f.s * p.x + f.c * p.y, f.z + p.z), p3(f.c * n.x - f.s * n.y, f.s * n.x + f.c * n.y, n.z));
    }
    fn push(&mut self, m: Mat, p: V3, n: V3) {
        let tint = self.tint;
        let f = self.base;
        let p = p3(f.x + f.c * p.x - f.s * p.y, f.y + f.s * p.x + f.c * p.y, f.z + p.z);
        let n = p3(f.c * n.x - f.s * n.y, f.s * n.x + f.c * n.y, n.z);
        let b = &mut self.bufs[m as usize];
        b.pos.push(p.x as f32);
        b.pos.push(p.y as f32);
        b.pos.push(p.z as f32);
        b.nrm.push((n.x * 127.0) as i8);
        b.nrm.push((n.y * 127.0) as i8);
        b.nrm.push((n.z * 127.0) as i8);
        b.nrm.push(tint);
    }

    /// Lays a triangle along the axis, in strips where the axis turns.
    fn lay(&mut self, m: Mat, t: [(V3, V3); 3]) {
        if self.axis.is_empty() {
            for q in t.iter() {
                self.vertex(m, q.0, q.1);
            }
            return;
        }
        let f = self.frame;
        let mut flat: Vec<(V3, V3)> = Vec::new();
        let (mut lo, mut hi) = (1.0e9, -1.0e9);
        for (p, n) in t.iter() {
            let q = p3(f.x + f.c * p.x - f.s * p.y, f.y + f.s * p.x + f.c * p.y, f.z + p.z);
            lo = min(lo, q.x);
            hi = max(hi, q.x);
            flat.push((q, p3(f.c * n.x - f.s * n.y, f.s * n.x + f.c * n.y, n.z)));
        }
        let mut cuts: Vec<f64> = Vec::new();
        for i in 0..self.axis.len() {
            let a = self.axis[i];
            if a.s > lo + 1e-6 && a.s < hi - 1e-6 {
                cuts.push(a.s);
            }
            if a.k == 0.0 || i + 1 >= self.axis.len() {
                continue;
            }
            let step = 1.0;
            let end = min(self.axis[i + 1].s, hi);
            let mut x = a.s + (max(0.0, (lo - a.s) / step).floor() + 1.0) * step;
            while x < end - 1e-6 {
                if x > lo + 1e-6 {
                    cuts.push(x);
                }
                x += step;
            }
        }
        cuts.push(hi + 1.0);
        let mut rest = flat;
        for x in cuts.iter() {
            let (mut left, mut right): (Vec<(V3, V3)>, Vec<(V3, V3)>) = (Vec::new(), Vec::new());
            for i in 0..rest.len() {
                let (p, q) = (rest[i], rest[(i + 1) % rest.len()]);
                if p.0.x <= *x {
                    left.push(p);
                }
                if p.0.x >= *x {
                    right.push(p);
                }
                if (p.0.x < *x && q.0.x > *x) || (p.0.x > *x && q.0.x < *x) {
                    let k = (*x - p.0.x) / (q.0.x - p.0.x);
                    let mut w = (add(p.0, mul(sub(q.0, p.0), k)), add(p.1, mul(sub(q.1, p.1), k)));
                    w.0.x = *x;
                    left.push(w);
                    right.push(w);
                }
            }
            for i in 2..left.len() {
                for j in [0, i - 1, i] {
                    let (p, n) = left[j];
                    let (at, a) = follow(&self.axis, p.x, p.y);
                    let (c, s) = (cos(a), sin(a));
                    self.push(m, p3(at.x, at.y, p.z), p3(c * n.x - s * n.y, s * n.x + c * n.y, n.z));
                }
            }
            rest = right;
            if rest.len() < 3 {
                break;
            }
        }
    }

    pub fn tri_n(&mut self, m: Mat, a: V3, b: V3, c: V3, na: V3, nb: V3, nc: V3) {
        if len(cross(sub(b, a), sub(c, a))) < 1e-9 {
            return;
        }
        let top = self.cut - self.frame.z;
        if a.z <= top && b.z <= top && c.z <= top {
            self.lay(m, [(a, na), (b, nb), (c, nc)]);
            return;
        }
        let ring = [(a, na), (b, nb), (c, nc)];
        let mut kept: Vec<(V3, V3)> = Vec::new();
        for i in 0..3 {
            let (p, q) = (ring[i], ring[(i + 1) % 3]);
            if p.0.z <= top {
                kept.push(p);
            }
            if (p.0.z <= top) != (q.0.z <= top) {
                let t = (top - p.0.z) / (q.0.z - p.0.z);
                kept.push((add(p.0, mul(sub(q.0, p.0), t)), add(p.1, mul(sub(q.1, p.1), t))));
            }
        }
        for i in 2..kept.len() {
            self.lay(m, [kept[0], kept[i - 1], kept[i]]);
        }
    }

    /// Closes a solid that the section plane opens.
    fn cap_cut(&mut self, m: Mat, p: &[V3; 8]) {
        let top = self.cut - self.frame.z;
        let mut ring: Vec<V3> = Vec::new();
        for i in 0..4 {
            let j = (i + 1) % 4;
            for (a, b) in [(p[i], p[4 + i]), (p[i], p[j]), (p[4 + i], p[4 + j])] {
                if (a.z <= top) != (b.z <= top) {
                    ring.push(add(a, mul(sub(b, a), (top - a.z) / (b.z - a.z))));
                }
            }
        }
        if ring.len() < 3 {
            return;
        }
        let mut c = p3(0.0, 0.0, 0.0);
        for q in ring.iter() {
            c = add(c, mul(*q, 1.0 / ring.len() as f64));
        }
        // Around the centre, by a slope that grows with the angle.
        let turn = |q: V3| -> f64 {
            let d = sub(q, c);
            let s = (if d.x < 0.0 { -d.x } else { d.x }) + (if d.y < 0.0 { -d.y } else { d.y }) + 1.0e-12;
            if d.y >= 0.0 { 1.0 - d.x / s } else { 3.0 + d.x / s }
        };
        for i in 1..ring.len() {
            let mut j = i;
            while j > 0 && turn(ring[j - 1]) > turn(ring[j]) {
                ring.swap(j - 1, j);
                j -= 1;
            }
        }
        let id = self.elems.len();
        let solid = id > 0 && (self.elems[id - 1].kind == Kind::Wall || self.elems[id - 1].kind == Kind::Partition);
        let mat = if solid { Mat::Section } else { m };
        let n = p3(0.0, 0.0, 1.0);
        for i in 2..ring.len() {
            self.tri_n(mat, ring[0], ring[i - 1], ring[i], n, n, n);
        }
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
        if self.cut < 1.0e8 {
            self.cap_cut(m, &p);
        }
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
        let (mut w, mut h) = (w, h);
        if !self.thick.is_empty() && max(a.z - b.z, b.z - a.z) > 1.4 && self.elems.last().map_or(false, |e| e.kind == Kind::Column) {
            // A column as thick as the last calculation asks for, wherever on
            // its way down it was measured.
            let (p, q) = (self.world(p2(a.x, a.y)), self.world(p2(b.x, b.y)));
            let l = dist2(p, q);
            let tall = max(a.z - b.z, b.z - a.z) > 6.0;
            for k in self.thick.iter() {
                let u = if l < 1e-6 { 0.0 } else { ((k.1.x - p.x) * (q.x - p.x) + (k.1.y - p.y) * (q.y - p.y)) / (l * l) };
                let u = if u < 0.0 { 0.0 } else if u > 1.0 { 1.0 } else { u };
                let near = dist2(k.1, p2(p.x + (q.x - p.x) * u, p.y + (q.y - p.y) * u));
                if near < 0.45 && (tall || k.0 == self.storey) {
                    w = max(w, k.2);
                    h = max(h, k.2);
                }
            }
        }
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
        // A closed ring ends where it began. One that was given without its
        // last point is closed here, or a slit would be left open in it.
        if closed && g[0].len() > 2 && g.iter().any(|w| len(sub(w[0], w[w.len() - 1])) > 1e-6) {
            let mut whole = g.clone();
            for w in whole.iter_mut() {
                let first = w[0];
                w.push(first);
            }
            self.grid(m, &whole, true, mode);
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
        // A round column swells with what the last calculation asks for.
        let mut swell = 1.0;
        if !self.thick.is_empty() && a1 - a0 > 6.2 && self.elems.last().map_or(false, |e| e.kind == Kind::Column) {
            let (mut lo, mut hi, mut wide) = (1.0e9, -1.0e9, 0.0);
            for q in prof.iter() {
                lo = min(lo, q.1);
                hi = max(hi, q.1);
                wide = max(wide, q.0);
            }
            let p = self.world(p2(cx, cy));
            for k in self.thick.iter() {
                if hi - lo > 1.4 && wide > 0.05 && dist2(k.1, p) < 0.2 && (hi - lo > 6.0 || k.0 == self.storey) {
                    swell = min(max(swell, k.2 / (2.0 * wide)), 3.0);
                }
            }
        }
        let mut g = Vec::new();
        for i in 0..prof.len() {
            let (r, z) = prof[i];
            let r = r * swell;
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
    /// Rooms made from now on stand on this floor, given in the present frame.
    pub fn stand_on(&mut self, z: f64) {
        self.deck = Some((self.storey, self.base.z + self.frame.z + z));
    }
    pub fn space(&mut self, name: &str, x0: f64, y0: f64, x1: f64, y1: f64, height: f64, load: f64, habitable: bool) -> usize {
        let c = [self.world(p2(x0, y0)), self.world(p2(x1, y0)), self.world(p2(x1, y1)), self.world(p2(x0, y1))];
        let mut area = 0.0;
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            area += (a.x * b.y - b.x * a.y) / 2.0;
        }
        let area = if self.axis.is_empty() { (x1 - x0) * (y1 - y0) } else { area };
        let level = self.floor();
        self.spaces.push(Space {
            name: name.to_string(), storey: self.storey, level, corners: c, parts: Vec::new(), area,
            height, glazing: 0.0, habitable, load, exit: false,
        });
        self.spaces.len() - 1
    }
    /// The height of the floor that is being built.
    fn floor(&self) -> f64 {
        let listed = if self.storey >= 0 && (self.storey as usize) < self.storeys.len() { self.storeys[self.storey as usize].level } else { 0.0 };
        match self.deck {
            Some((s, z)) if s == self.storey => z,
            _ => listed,
        }
    }
    /// Marks a hole in the floor of this storey.
    pub fn void(&mut self, r: &[f64; 4]) {
        let c = [self.world(p2(r[0], r[1])), self.world(p2(r[2], r[1])), self.world(p2(r[2], r[3])), self.world(p2(r[0], r[3]))];
        self.voids.push((self.storey, c));
    }
    /// Firm ground above the street, such as a terrace cut in rock.
    pub fn bedrock(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, own: u8) {
        let c = [self.world(p2(x0, y0)), self.world(p2(x1, y0)), self.world(p2(x1, y1)), self.world(p2(x0, y1))];
        self.firm.push((c, self.base.z + z, own));
    }
    pub fn link(&mut self, a: usize, b: usize, x: f64, y: f64, width: f64) {
        let at = self.world(p2(x, y));
        self.doors.push(DoorLink { a, b, at, width });
    }
    /// The width of the opening that was drawn for a door recorded earlier,
    /// so that the record and the hole in the wall say the same thing. The
    /// hole is the truth: a door is recorded before the wall round it is
    /// drawn, and the wall may give it a wider opening than was asked for.
    pub fn fit(&mut self, at: V2, width: f64) {
        let q = self.world(at);
        let mut best = 0.6 * 0.6;
        let mut found = self.doors.len();
        for i in 0..self.doors.len() {
            let d = self.doors[i].at;
            let away = (d.x - q.x) * (d.x - q.x) + (d.y - q.y) * (d.y - q.y);
            if away < best {
                best = away;
                found = i;
            }
        }
        if found < self.doors.len() {
            self.doors[found].width = width;
        }
    }
    pub fn line(&mut self, kind: u8, a: V2, b: V2, t: f64) {
        if self.lod == 0 || self.plain {
            let l = PlanLine { z: self.floor(), storey: self.storey, kind, a: self.world(a), b: self.world(b), t, veil: self.veil };
            self.plan.push(l);
        }
    }
}
