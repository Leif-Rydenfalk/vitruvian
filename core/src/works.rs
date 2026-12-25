//! The building as a set of decisions, before a single triangle is drawn.
//!
//! Everything a rule could want to measure is written down here: the ground,
//! the rooms, every wall with its layers, every hole with its sill, head,
//! reveal and lintel, the roof with its rafters and gutters, the stair with
//! its risers, the furniture, the drains, the sockets. Geometry is made from
//! this, so measuring this is measuring the building, and a fault found here
//! is a fault fixed in the plan rather than hidden in the check.

use crate::math::*;

/// No room on the other side: open air.
pub const OUT: usize = usize::MAX;

// Which buildings a rule speaks about.
pub const HOUSE: u32 = 1;
pub const BLOCK: u32 = 2;
pub const PUBLIC: u32 = 4;
pub const CASTLE: u32 = 8;
pub const BATHS: u32 = 16;
pub const TOWER: u32 = 32;
pub const BARN: u32 = 64;
pub const ALL_KINDS: u32 = 0xffff_ffff;

// Which eras a rule speaks about.
pub const ANCIENT: u32 = 1;
pub const MEDIEVAL: u32 = 2;
pub const EARLY: u32 = 4;
pub const INDUSTRIAL: u32 = 8;
pub const MODERN: u32 = 16;
pub const TODAY: u32 = 32;
pub const ALL_ERAS: u32 = 0xffff_ffff;

/// What a room is for. The zone, the loads and the wet rooms follow from it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job {
    Hall,
    Living,
    Dining,
    Kitchen,
    Bed,
    Bath,
    Wc,
    Store,
    Utility,
    Plant,
    Stair,
    Landing,
    Corridor,
    Study,
    Garage,
    Porch,
    Terrace,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    Public,
    Private,
    Service,
    Pass,
    Outside,
}

impl Job {
    pub fn name(self) -> &'static str {
        match self {
            Job::Hall => "hall",
            Job::Living => "living room",
            Job::Dining => "dining room",
            Job::Kitchen => "kitchen",
            Job::Bed => "bedroom",
            Job::Bath => "bathroom",
            Job::Wc => "cloakroom",
            Job::Store => "store",
            Job::Utility => "utility",
            Job::Plant => "technical room",
            Job::Stair => "stair",
            Job::Landing => "landing",
            Job::Corridor => "corridor",
            Job::Study => "study",
            Job::Garage => "garage",
            Job::Porch => "porch",
            Job::Terrace => "terrace",
        }
    }
    pub fn zone(self) -> Zone {
        match self {
            Job::Living | Job::Dining | Job::Kitchen => Zone::Public,
            Job::Bed | Job::Study => Zone::Private,
            Job::Bath | Job::Wc | Job::Store | Job::Utility | Job::Plant | Job::Garage => Zone::Service,
            Job::Hall | Job::Stair | Job::Landing | Job::Corridor => Zone::Pass,
            Job::Porch | Job::Terrace => Zone::Outside,
        }
    }
    /// A room with a drain in it.
    pub fn wet(self) -> bool {
        matches!(self, Job::Bath | Job::Wc | Job::Kitchen | Job::Utility | Job::Plant)
    }
    /// A room lived in, which the dwelling rules measure for light and size.
    pub fn habitable(self) -> bool {
        matches!(self, Job::Living | Job::Dining | Job::Kitchen | Job::Bed | Job::Study)
    }
    pub fn inside(self) -> bool {
        !matches!(self, Job::Porch | Job::Terrace)
    }
    /// Way through the house rather than a room to stay in.
    pub fn pass(self) -> bool {
        self.zone() == Zone::Pass
    }
    /// Live load in kN per m2, IBC 2021 table 1607.1 as quoted in rules.rs.
    pub fn live(self) -> f64 {
        match self {
            Job::Stair | Job::Landing | Job::Hall | Job::Corridor => 1.92,
            Job::Garage => 1.92,
            Job::Store | Job::Plant => 2.4,
            Job::Terrace => 1.92,
            _ => 1.92,
        }
    }
}

/// What a layer of a wall, floor or roof is made of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stuff {
    Brick,
    Block,
    Stone,
    Concrete,
    Timber,
    Board,
    Wool,
    Foam,
    Render,
    Plaster,
    Screed,
    Felt,
    Membrane,
    Air,
    ClayTile,
    Slate,
    Steel,
    Glass,
    Zinc,
    Gravel,
    Earth,
}

/// Heat let through one metre (W/mK), weight (kg/m3), crushing strength
/// (kN/m2) and whether weather may reach it.
pub fn stuff_of(s: Stuff) -> (f64, f64, f64, bool) {
    match s {
        Stuff::Brick => (0.77, 1900.0, 2500.0, true),
        Stuff::Block => (0.19, 700.0, 1800.0, false),
        Stuff::Stone => (2.0, 2400.0, 6000.0, true),
        Stuff::Concrete => (1.75, 2400.0, 12000.0, true),
        Stuff::Timber => (0.13, 500.0, 2200.0, false),
        Stuff::Board => (0.25, 900.0, 300.0, false),
        Stuff::Wool => (0.035, 30.0, 5.0, false),
        Stuff::Foam => (0.022, 35.0, 120.0, false),
        Stuff::Render => (0.8, 1800.0, 1500.0, true),
        Stuff::Plaster => (0.57, 1300.0, 600.0, false),
        Stuff::Screed => (1.15, 2000.0, 8000.0, false),
        Stuff::Felt => (0.23, 1100.0, 20.0, true),
        Stuff::Membrane => (0.23, 1000.0, 20.0, false),
        Stuff::Air => (0.0, 1.2, 0.0, false),
        Stuff::ClayTile => (1.0, 2000.0, 2000.0, true),
        Stuff::Slate => (2.2, 2700.0, 6000.0, true),
        Stuff::Steel => (50.0, 7850.0, 250000.0, true),
        Stuff::Glass => (1.0, 2500.0, 1000.0, true),
        Stuff::Zinc => (110.0, 7100.0, 100000.0, true),
        Stuff::Gravel => (2.0, 1800.0, 200.0, true),
        Stuff::Earth => (1.5, 1800.0, 100.0, true),
    }
}

pub fn stuff_name(s: Stuff) -> &'static str {
    match s {
        Stuff::Brick => "brick",
        Stuff::Block => "light block",
        Stuff::Stone => "stone",
        Stuff::Concrete => "concrete",
        Stuff::Timber => "timber",
        Stuff::Board => "board",
        Stuff::Wool => "mineral wool",
        Stuff::Foam => "foam",
        Stuff::Render => "render",
        Stuff::Plaster => "plaster",
        Stuff::Screed => "screed",
        Stuff::Felt => "felt",
        Stuff::Membrane => "membrane",
        Stuff::Air => "cavity",
        Stuff::ClayTile => "clay tile",
        Stuff::Slate => "slate",
        Stuff::Steel => "steel",
        Stuff::Glass => "glass",
        Stuff::Zinc => "zinc",
        Stuff::Gravel => "gravel",
        Stuff::Earth => "earth",
    }
}

/// What a layer is there for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    /// Takes the weather.
    Skin,
    /// Air behind the skin, drained and vented.
    Cavity,
    /// Keeps the heat in.
    Warm,
    /// Carries the load.
    Hold,
    /// The face one touches inside.
    Line,
    /// Stops damp or air.
    Stop,
}

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub stuff: Stuff,
    pub t: f64,
    pub role: Role,
}

pub fn layer(stuff: Stuff, t: f64, role: Role) -> Layer {
    Layer { stuff, t, role }
}

/// A build-up of layers, outside first.
#[derive(Clone, Debug)]
pub struct Build {
    pub layers: Vec<Layer>,
}

impl Build {
    pub fn t(&self) -> f64 {
        self.layers.iter().map(|l| l.t).sum()
    }
    /// Heat through it, W/m2K, with the surface resistances of ISO 6946 as
    /// they are commonly quoted (0.13 in, 0.04 out).
    pub fn u(&self) -> f64 {
        let mut r = 0.13 + 0.04;
        for l in self.layers.iter() {
            if l.stuff == Stuff::Air {
                // An unvented cavity, commonly quoted at 0.18 m2K/W.
                r += 0.18;
            } else {
                r += l.t / max(stuff_of(l.stuff).0, 1e-6);
            }
        }
        1.0 / r
    }
    /// Weight of a square metre in kN.
    pub fn weight(&self) -> f64 {
        let mut kg = 0.0;
        for l in self.layers.iter() {
            kg += l.t * stuff_of(l.stuff).1;
        }
        kg * 9.81 / 1000.0
    }
    pub fn has(&self, role: Role) -> bool {
        self.layers.iter().any(|l| l.role == role)
    }
    /// The thickness of the layers that carry.
    pub fn hold(&self) -> f64 {
        self.layers.iter().filter(|l| l.role == Role::Hold).map(|l| l.t).sum()
    }
    /// The thickness a wall is judged slender by. Two leaves of masonry tied
    /// across a cavity act as two thirds of their sum, which is the usual
    /// masonry rule; a single leaf acts as itself.
    pub fn stout(&self) -> f64 {
        let heavy = |s: Stuff| matches!(s, Stuff::Brick | Stuff::Block | Stuff::Stone | Stuff::Concrete);
        let leaves: Vec<f64> = self.layers.iter().filter(|l| heavy(l.stuff)).map(|l| l.t).collect();
        let sum: f64 = leaves.iter().sum();
        if leaves.len() > 1 && self.layers.iter().any(|l| l.stuff == Stuff::Air) {
            sum * 2.0 / 3.0
        } else if leaves.is_empty() {
            self.hold()
        } else {
            leaves.iter().fold(0.0, |a, b| max(a, *b))
        }
    }
    pub fn first(&self) -> Stuff {
        self.layers.first().map(|l| l.stuff).unwrap_or(Stuff::Air)
    }
}

/// One wall, as a centre line with a build-up.
#[derive(Clone, Debug)]
pub struct Wall {
    pub a: V2,
    pub b: V2,
    pub storey: usize,
    /// Height from the floor it stands on to the floor above or to the eaves.
    pub high: f64,
    pub make: Build,
    pub bears: bool,
    /// Weather on one face.
    pub outer: bool,
    /// Rooms on the left and right of a to b, `OUT` for open air.
    pub left: usize,
    pub right: usize,
    /// Load that reaches its foot, kN per metre run.
    pub load: f64,
}

impl Wall {
    pub fn len(&self) -> f64 {
        dist2(self.a, self.b)
    }
    pub fn t(&self) -> f64 {
        self.make.t()
    }
    pub fn dir(&self) -> V2 {
        let l = max(self.len(), 1e-9);
        p2((self.b.x - self.a.x) / l, (self.b.y - self.a.y) / l)
    }
    /// The way the weather face looks: 0 north, 90 east, 180 south, 270 west.
    /// y grows north, x grows east, and open air is on the right of a to b.
    pub fn facing(&self) -> f64 {
        let d = self.dir();
        let n = p2(d.y, -d.x);
        let mut a = angle(n.x, n.y) * 180.0 / PI;
        while a < 0.0 {
            a += 360.0;
        }
        while a >= 360.0 {
            a -= 360.0;
        }
        a
    }
    /// How much sun the face gets, 1 due south and 0 due north.
    pub fn sun(&self) -> f64 {
        let a = self.facing() * PI / 180.0;
        (1.0 - cos(a)) / 2.0
    }
    pub fn at(&self, s: f64) -> V2 {
        let d = self.dir();
        p2(self.a.x + d.x * s, self.a.y + d.y * s)
    }
}

/// A window or a door in a wall.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub wall: usize,
    pub door: bool,
    /// Along the wall from its first end to the middle of the hole.
    pub s: f64,
    pub w: f64,
    /// Above the finished floor of its storey.
    pub sill: f64,
    pub head: f64,
    /// How deep the frame sits behind the outer face.
    pub reveal: f64,
    /// Depth of the lintel over it, and its bearing at each end.
    pub lintel: f64,
    pub bear: f64,
    /// Share of the opening that swings or slides open.
    pub opens: f64,
    /// Rooms it joins; `OUT` for open air.
    pub room: usize,
    pub other: usize,
    /// 1 opens away from `room`, -1 towards it, 0 slides.
    pub swing: i8,
    pub glazed: bool,
    /// Frame and sash take this share of the opening.
    pub frame: f64,
    /// How far the sill stands out from the face of the wall, and whether it
    /// has a groove underneath to break the water off.
    pub sill_out: f64,
    pub drip: bool,
}

impl Hole {
    pub fn high(&self) -> f64 {
        self.head - self.sill
    }
    pub fn area(&self) -> f64 {
        self.w * self.high()
    }
    /// Area of glass, the frame taken off.
    pub fn glass(&self) -> f64 {
        if self.glazed {
            self.area() * (1.0 - self.frame)
        } else {
            0.0
        }
    }
}

/// One storey.
#[derive(Clone, Debug)]
pub struct Level {
    /// Top of the finished floor.
    pub z: f64,
    /// Floor to ceiling.
    pub clear: f64,
    /// Ceiling, joists, services and floor above.
    pub deep: f64,
    /// Depth of the joist or slab that carries it, and how far apart.
    pub joist: f64,
    pub gap: f64,
    /// The longest span it carries.
    pub span: f64,
    /// How hard the floor works, 0 to 1.
    pub used: f64,
}

impl Level {
    /// Floor to floor.
    pub fn storey(&self) -> f64 {
        self.clear + self.deep
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RoofForm {
    Gable,
    Hip,
    Mono,
    Mansard,
    Flat,
}

#[derive(Clone, Debug)]
pub struct Dormer {
    /// Along the eaves from the left end of the front, and its width.
    pub s: f64,
    pub w: f64,
    pub gable: bool,
}

#[derive(Clone, Debug)]
pub struct Roof {
    pub form: RoofForm,
    /// Rise over run.
    pub pitch: f64,
    pub cover: Stuff,
    /// Depth of a rafter and how far apart they stand.
    pub rafter: f64,
    pub gap: f64,
    /// Span of one rafter from wall plate to ridge, along the slope.
    pub run: f64,
    pub used: f64,
    /// A purlin halfway, where the rafter is long.
    pub purlin: bool,
    /// How far the eaves stand out from the wall face, and the verge.
    pub eaves: f64,
    pub verge: f64,
    /// Width of the gutter and the fall along it.
    pub gutter: f64,
    pub fall: f64,
    /// Where the downpipes stand.
    pub pipes: Vec<V2>,
    /// Roof area that one downpipe takes, m2.
    pub each_pipe: f64,
    pub dormers: Vec<Dormer>,
    /// Valleys where two slopes meet inwards.
    pub valleys: usize,
    /// Height of the chimney over the ridge, 0 for none.
    pub chimney: f64,
    pub flashed: bool,
    /// Vented cold roof or warm roof.
    pub vented: bool,
    /// Height of the ridge over the top finished floor.
    pub ridge: f64,
    pub make: Build,
}

#[derive(Clone, Debug)]
pub struct Base {
    /// Depth of the underside of the footing below finished ground.
    pub deep: f64,
    /// Width of the footing and the wall on it.
    pub wide: f64,
    pub wall: f64,
    /// Pressure under it, kN per m2, and what the ground takes.
    pub press: f64,
    pub soil: f64,
    /// Height of the damp course above finished ground.
    pub damp: f64,
    /// A ventilated void under the ground floor, or a slab on the ground.
    pub void: bool,
    /// Insulation under the floor.
    pub warm: f64,
    pub make: Build,
}

#[derive(Clone, Debug)]
pub struct Stair {
    /// The well it stands in, on the lower storey.
    pub r: [f64; 4],
    pub from: usize,
    /// Floor to floor that it climbs.
    pub rise: f64,
    pub risers: usize,
    pub riser: f64,
    pub going: f64,
    pub width: f64,
    /// Depth of the landing where it turns, 0 for a straight flight.
    pub landing: f64,
    /// Risers in the first flight, where there is a landing.
    pub first: usize,
    pub headroom: f64,
    pub rail: f64,
    /// The widest gap in the balustrade.
    pub gap: f64,
    /// Winders instead of a landing.
    pub winders: bool,
    /// Which way one climbs from the hall, as a unit vector.
    pub up: V2,
}

impl Stair {
    /// How far the flights reach along the climb.
    pub fn run(&self) -> f64 {
        let n = if self.landing > 0.0 { self.first } else { self.risers };
        (n as f64 - 1.0) * self.going
    }
    /// Riser plus twice the going, the old comfort measure.
    pub fn pace(&self) -> f64 {
        2.0 * self.riser + self.going
    }
}

/// A piece of furniture or a fitting.
#[derive(Clone, Debug)]
pub struct Thing {
    pub what: &'static str,
    pub room: usize,
    /// Its footprint on the floor.
    pub r: [f64; 4],
    pub high: f64,
    /// The way it faces, as a unit vector.
    pub face: V2,
    /// Clear floor it needs in front, along `face`.
    pub want: f64,
}

impl Thing {
    pub fn mid(&self) -> V2 {
        p2((self.r[0] + self.r[2]) / 2.0, (self.r[1] + self.r[3]) / 2.0)
    }
    pub fn area(&self) -> f64 {
        (self.r[2] - self.r[0]) * (self.r[3] - self.r[1])
    }
}

/// The small sizes that decide whether a room looks built or drawn.
#[derive(Clone, Copy, Debug)]
pub struct Trim {
    /// Height of the skirting where the wall meets the floor.
    pub skirting: f64,
    /// Width of the architrave round a door.
    pub architrave: f64,
    /// How far the nosing of a step stands out over the riser.
    pub nosing: f64,
    /// Across the handrail, where a hand closes round it.
    pub grip: f64,
    /// Height of a door handle above the floor.
    pub handle: f64,
    /// Between the brackets that hold the gutter.
    pub bracket: f64,
    /// Fall across the top of a window sill.
    pub sill_fall: f64,
    /// Depth of the board inside a window.
    pub board: f64,
}

/// A switch, a socket or a lamp.
#[derive(Clone, Debug)]
pub struct Point {
    pub what: &'static str,
    pub room: usize,
    pub at: V2,
    pub z: f64,
}

#[derive(Clone, Debug)]
pub struct Gear {
    pub points: Vec<Point>,
    /// Wet rooms and the stack they drain into.
    pub stacks: Vec<V2>,
    /// Share of the wet rooms that stand over a stack.
    pub stacked: f64,
    /// Fall of the drain under the ground floor.
    pub drain_fall: f64,
    /// Where the water comes in and how deep it is buried.
    pub main: V2,
    pub main_deep: f64,
    /// Heat lost at the design outside temperature, in watts.
    pub heat: f64,
    /// Air changes an hour that the vents give.
    pub air: f64,
    /// The soil stack is carried up and open above the roof.
    pub stack_vent: bool,
    /// Every fitting has a trap under it.
    pub traps: bool,
    /// Inspection chambers on the drain run.
    pub manholes: usize,
    /// Heat through the glass, W/m2K.
    pub glass_u: f64,
}

/// The ground and everything on it.
#[derive(Clone, Debug)]
pub struct Site {
    /// The plot, as a rectangle.
    pub lot: [f64; 4],
    /// Fall of the ground, rise over run, and the way it falls down.
    pub slope: f64,
    pub falls: V2,
    /// Which way the garden side looks, in degrees from north.
    pub garden: f64,
    /// Which side of the lot the street runs along: 0 south, 1 east,
    /// 2 north, 3 west. The kerb lies on that edge of the lot.
    pub street_side: usize,
    /// How wide the street is, and how busy, from 0 to 1.
    pub street_wide: f64,
    pub traffic: f64,
    /// The wind that matters, in degrees from north, and its speed in m/s.
    pub wind: f64,
    pub gust: f64,
    /// Neighbours: how far away a wall of theirs stands, each side.
    pub near: [f64; 4],
    /// Height of the house's own ground above the street.
    pub plinth: f64,
    /// Climate zone, as the energy code counts them.
    pub zone: usize,
    /// How deep the frost goes.
    pub frost: f64,
}

/// The drive, the paths and what grows.
#[derive(Clone, Debug)]
pub struct Plot {
    /// Width, length and slope of the drive.
    pub drive_wide: f64,
    pub drive_long: f64,
    pub drive_slope: f64,
    /// Room to turn a car, in metres across.
    pub turn: f64,
    /// Width and slope of the path to the front door.
    pub path_wide: f64,
    pub path_slope: f64,
    /// Terrace by the living room.
    pub terrace: [f64; 4],
    /// Trees: where and how wide they grow.
    pub trees: Vec<(V2, f64)>,
    /// Where the rain goes, and how far from the wall.
    pub soakaway: V2,
    /// Fall of the paving away from the wall.
    pub paving_fall: f64,
    /// Bins and a place for them.
    pub bins: V2,
    /// How much of the plot is hard: drive, paths and terrace, in m2.
    pub paved: f64,
    /// A gate at the front and a hedge or fence at the boundary.
    pub gate: bool,
    pub hedge: bool,
    /// The riser of a step in the garden.
    pub step_riser: f64,
}

/// One whole building, decided.
#[derive(Clone, Debug)]
pub struct Works {
    pub title: String,
    pub kind: u32,
    pub era: u32,
    pub site: Site,
    pub plot: Plot,
    pub levels: Vec<Level>,
    pub rooms: Vec<Room>,
    pub walls: Vec<Wall>,
    pub holes: Vec<Hole>,
    pub stair: Stair,
    pub roof: Roof,
    pub base: Base,
    pub things: Vec<Thing>,
    pub gear: Gear,
    pub trim: Trim,
    /// The outline of the house on the ground.
    pub shell: [f64; 4],
    /// Doors between rooms: room, room or OUT, where, width.
    pub doors: Vec<(usize, usize, V2, f64)>,
    /// Which room the front door opens into.
    pub entry: usize,
    /// What it is framed in.
    pub frame_of: Stuff,
    /// What the structure library was asked and what it answered, in its own
    /// words, so that the drawing can say what was calculated and by what.
    pub asked: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Room {
    pub job: Job,
    pub tag: String,
    pub storey: usize,
    /// Inner faces: x0, y0, x1, y1.
    pub r: [f64; 4],
    pub clear: f64,
    pub level: f64,
}

impl Room {
    pub fn w(&self) -> f64 {
        self.r[2] - self.r[0]
    }
    pub fn d(&self) -> f64 {
        self.r[3] - self.r[1]
    }
    pub fn area(&self) -> f64 {
        self.w() * self.d()
    }
    pub fn short(&self) -> f64 {
        min(self.w(), self.d())
    }
    pub fn long(&self) -> f64 {
        max(self.w(), self.d())
    }
    pub fn mid(&self) -> V2 {
        p2((self.r[0] + self.r[2]) / 2.0, (self.r[1] + self.r[3]) / 2.0)
    }
    pub fn holds(&self, p: V2) -> bool {
        p.x > self.r[0] - 1e-9 && p.x < self.r[2] + 1e-9 && p.y > self.r[1] - 1e-9 && p.y < self.r[3] + 1e-9
    }
}

pub fn overlap(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    let x = min(a[2], b[2]) - max(a[0], b[0]);
    let y = min(a[3], b[3]) - max(a[1], b[1]);
    if x <= 0.0 || y <= 0.0 {
        0.0
    } else {
        x * y
    }
}

impl Works {
    pub fn rooms_on(&self, storey: usize) -> Vec<usize> {
        (0..self.rooms.len()).filter(|i| self.rooms[*i].storey == storey).collect()
    }
    pub fn find(&self, job: Job) -> Option<usize> {
        (0..self.rooms.len()).find(|i| self.rooms[*i].job == job)
    }
    pub fn all(&self, job: Job) -> Vec<usize> {
        (0..self.rooms.len()).filter(|i| self.rooms[*i].job == job).collect()
    }
    /// Floor inside the outside walls, every storey.
    pub fn floor_area(&self) -> f64 {
        self.rooms.iter().filter(|r| r.job.inside()).map(|r| r.area()).sum()
    }
    /// Share of the floor given to halls, stairs, landings and corridors.
    pub fn passing(&self) -> f64 {
        let all = self.floor_area();
        if all < 1e-6 {
            return 0.0;
        }
        let pass: f64 = self.rooms.iter().filter(|r| r.job.inside() && r.job.pass()).map(|r| r.area()).sum();
        pass / all
    }
    /// The holes of one wall.
    pub fn holes_in(&self, wall: usize) -> Vec<usize> {
        (0..self.holes.len()).filter(|i| self.holes[*i].wall == wall).collect()
    }
    /// The holes that light one room.
    pub fn light_of(&self, room: usize) -> Vec<usize> {
        (0..self.holes.len())
            .filter(|i| {
                let h = &self.holes[*i];
                h.glazed && (h.room == room || h.other == room) && (h.room == OUT || h.other == OUT)
            })
            .collect()
    }
    /// Glass as a share of the floor of a room.
    pub fn daylight(&self, room: usize) -> f64 {
        let a = self.rooms[room].area();
        if a < 1e-6 {
            return 0.0;
        }
        let g: f64 = self.light_of(room).iter().map(|i| self.holes[*i].glass()).sum();
        g / a
    }
    /// How many outside walls a room has a window in.
    pub fn sides_lit(&self, room: usize) -> usize {
        let mut seen: Vec<i32> = Vec::new();
        for i in self.light_of(room) {
            let w = &self.walls[self.holes[i].wall];
            let q = (w.facing() / 90.0 + 0.5) as i32 % 4;
            if !seen.contains(&q) {
                seen.push(q);
            }
        }
        seen.len()
    }
    /// The outside walls of a storey.
    pub fn outer_on(&self, storey: usize) -> Vec<usize> {
        (0..self.walls.len()).filter(|i| self.walls[*i].outer && self.walls[*i].storey == storey).collect()
    }
    /// Glass over wall, for the faces that look one way.
    pub fn window_wall(&self, quarter: usize) -> f64 {
        let mut wall = 0.0;
        let mut glass = 0.0;
        for i in 0..self.walls.len() {
            let w = &self.walls[i];
            if !w.outer {
                continue;
            }
            if ((w.facing() / 90.0 + 0.5) as usize % 4) != quarter {
                continue;
            }
            wall += w.len() * w.high;
            for h in self.holes_in(i) {
                if self.holes[h].glazed {
                    glass += self.holes[h].area();
                }
            }
        }
        if wall < 1e-6 {
            0.0
        } else {
            glass / wall
        }
    }
    /// The doors of a room.
    pub fn doors_of(&self, room: usize) -> Vec<usize> {
        (0..self.doors.len()).filter(|i| self.doors[*i].0 == room || self.doors[*i].1 == room).collect()
    }
    /// The things in a room.
    pub fn things_in(&self, room: usize) -> Vec<usize> {
        (0..self.things.len()).filter(|i| self.things[*i].room == room).collect()
    }
    /// Whether one can walk from the hall to a room through doors.
    pub fn reached(&self, room: usize) -> bool {
        let mut seen = vec![false; self.rooms.len()];
        let mut front = vec![self.entry];
        seen[self.entry] = true;
        while let Some(k) = front.pop() {
            if k == room {
                return true;
            }
            for d in self.doors_of(k) {
                let (a, b, _, _) = self.doors[d];
                let o = if a == k { b } else { a };
                if o != OUT && !seen[o] {
                    seen[o] = true;
                    front.push(o);
                }
            }
            // The stair joins the storeys.
            if self.rooms[k].job == Job::Stair || self.rooms[k].job == Job::Landing {
                for (i, r) in self.rooms.iter().enumerate() {
                    if !seen[i] && (r.job == Job::Stair || r.job == Job::Landing) && i != k {
                        seen[i] = true;
                        front.push(i);
                    }
                }
            }
        }
        false
    }
    /// Whether one can reach a room without passing through a bedroom or a
    /// bathroom.
    pub fn reached_politely(&self, room: usize) -> bool {
        let mut seen = vec![false; self.rooms.len()];
        let mut front = vec![self.entry];
        seen[self.entry] = true;
        while let Some(k) = front.pop() {
            if k == room {
                return true;
            }
            let j = self.rooms[k].job;
            if k != self.entry && k != room && matches!(j, Job::Bed | Job::Bath | Job::Wc) {
                continue;
            }
            for d in self.doors_of(k) {
                let (a, b, _, _) = self.doors[d];
                let o = if a == k { b } else { a };
                if o != OUT && !seen[o] {
                    seen[o] = true;
                    front.push(o);
                }
            }
            if matches!(j, Job::Stair | Job::Landing) {
                for (i, r) in self.rooms.iter().enumerate() {
                    if !seen[i] && matches!(r.job, Job::Stair | Job::Landing) && i != k {
                        seen[i] = true;
                        front.push(i);
                    }
                }
            }
        }
        false
    }
    /// Steps on the way from the hall to a room, by rooms passed.
    pub fn depth_of(&self, room: usize) -> usize {
        let mut far = vec![999usize; self.rooms.len()];
        far[self.entry] = 0;
        let mut again = true;
        while again {
            again = false;
            for k in 0..self.rooms.len() {
                if far[k] == 999 {
                    continue;
                }
                let mut nexts: Vec<usize> = Vec::new();
                for d in self.doors_of(k) {
                    let (a, b, _, _) = self.doors[d];
                    let o = if a == k { b } else { a };
                    if o != OUT {
                        nexts.push(o);
                    }
                }
                if matches!(self.rooms[k].job, Job::Stair | Job::Landing) {
                    for (i, r) in self.rooms.iter().enumerate() {
                        if matches!(r.job, Job::Stair | Job::Landing) && i != k {
                            nexts.push(i);
                        }
                    }
                }
                for o in nexts {
                    if far[o] > far[k] + 1 {
                        far[o] = far[k] + 1;
                        again = true;
                    }
                }
            }
        }
        far[room]
    }
    /// The wall that a hole sits in.
    pub fn wall_of(&self, hole: usize) -> &Wall {
        &self.walls[self.holes[hole].wall]
    }
    /// The highest point of the building over the ground.
    pub fn top(&self) -> f64 {
        let last = self.levels.last().map(|l| l.z + l.clear).unwrap_or(0.0);
        max(last, self.levels.last().map(|l| l.z).unwrap_or(0.0) + self.roof.ridge)
    }
    /// Its footprint.
    pub fn cover(&self) -> f64 {
        (self.shell[2] - self.shell[0]) * (self.shell[3] - self.shell[1])
    }
    pub fn lot_area(&self) -> f64 {
        (self.site.lot[2] - self.site.lot[0]) * (self.site.lot[3] - self.site.lot[1])
    }
    /// The room a point on a storey falls in.
    pub fn room_at(&self, storey: usize, p: V2) -> Option<usize> {
        self.rooms_on(storey).into_iter().find(|i| self.rooms[*i].holds(p))
    }
    /// A named piece of furniture in a room.
    pub fn thing(&self, room: usize, what: &str) -> Option<usize> {
        (0..self.things.len()).find(|i| self.things[*i].room == room && self.things[*i].what == what)
    }
    pub fn named(&self, what: &str) -> Vec<usize> {
        (0..self.things.len()).filter(|i| self.things[*i].what == what).collect()
    }
    /// The middle of the house on the ground.
    pub fn mid(&self) -> V2 {
        p2((self.shell[0] + self.shell[2]) / 2.0, (self.shell[1] + self.shell[3]) / 2.0)
    }
    /// The front door: where it is and how wide.
    pub fn front_door(&self) -> Option<(V2, f64)> {
        for d in self.doors.iter() {
            if d.1 == OUT && d.0 == self.entry {
                return Some((d.2, d.3));
            }
        }
        None
    }
    /// The nearest point of the kerb to the middle of the house.
    pub fn kerb(&self) -> V2 {
        let l = self.site.lot;
        let m = self.mid();
        match self.site.street_side {
            0 => p2(m.x, l[1]),
            1 => p2(l[2], m.y),
            2 => p2(m.x, l[3]),
            _ => p2(l[0], m.y),
        }
    }
    /// A unit vector from the house towards the street.
    pub fn to_street(&self) -> V2 {
        match self.site.street_side {
            0 => p2(0.0, -1.0),
            1 => p2(1.0, 0.0),
            2 => p2(0.0, 1.0),
            _ => p2(-1.0, 0.0),
        }
    }
    /// The outside walls that bound a room: the ones whose line runs along a
    /// side of it, for as much of that side as a window would need.
    pub fn outer_of(&self, room: usize) -> Vec<usize> {
        let r = &self.rooms[room];
        let off = |a: f64, b: f64| {
            let d = a - b;
            if d < 0.0 {
                -d
            } else {
                d
            }
        };
        (0..self.walls.len())
            .filter(|i| {
                let wall = &self.walls[*i];
                if !wall.outer || wall.storey != r.storey {
                    return false;
                }
                let d = wall.dir();
                let along_x = (if d.x < 0.0 { -d.x } else { d.x }) > 0.5;
                let reach = wall.t() + 0.05;
                if along_x {
                    let near = min(off(wall.a.y, r.r[1]), off(wall.a.y, r.r[3]));
                    near < reach && min(wall.a.x, wall.b.x) < r.r[2] - 0.3 && max(wall.a.x, wall.b.x) > r.r[0] + 0.3
                } else {
                    let near = min(off(wall.a.x, r.r[0]), off(wall.a.x, r.r[2]));
                    near < reach && min(wall.a.y, wall.b.y) < r.r[3] - 0.3 && max(wall.a.y, wall.b.y) > r.r[1] + 0.3
                }
            })
            .collect()
    }
    /// The most sun any lit face of a room gets, 1 due south and 0 due north.
    pub fn sun_of(&self, room: usize) -> f64 {
        let mut best = 0.0;
        for h in self.light_of(room) {
            best = max(best, self.wall_of(h).sun());
        }
        best
    }
    /// How far from a window the deepest corner of a room lies.
    pub fn deep_of(&self, room: usize) -> f64 {
        let lit = self.light_of(room);
        if lit.is_empty() {
            return 1.0e6;
        }
        let r = &self.rooms[room];
        let mut worst: f64 = 0.0;
        for cx in [r.r[0], r.r[2]] {
            for cy in [r.r[1], r.r[3]] {
                let p = p2(cx, cy);
                let mut near = 1.0e9;
                for h in lit.iter() {
                    let w = self.wall_of(*h);
                    let q = w.at(self.holes[*h].s);
                    near = min(near, dist2(p, q));
                }
                worst = max(worst, near);
            }
        }
        worst
    }
    /// Clear floor in front of a door, up to a metre, before furniture.
    pub fn clear_at(&self, door: usize) -> f64 {
        let (a, b, at, _) = self.doors[door];
        let mut least: f64 = 1.2;
        for side in [a, b] {
            if side == OUT {
                continue;
            }
            for t in self.things_in(side) {
                let th = &self.things[t];
                let q = th.mid();
                let d = dist2(at, q);
                // Only furniture that stands across the way counts.
                let own = max((th.r[2] - th.r[0]) / 2.0, (th.r[3] - th.r[1]) / 2.0);
                least = min(least, max(d - own, 0.0));
            }
        }
        least
    }
    /// The share of wet rooms that stand over a drain stack.
    pub fn wet_stacked(&self) -> f64 {
        let wet: Vec<usize> = (0..self.rooms.len()).filter(|i| self.rooms[*i].job.wet()).collect();
        if wet.is_empty() {
            return 1.0;
        }
        let mut n = 0;
        for i in wet.iter() {
            let m = self.rooms[*i].mid();
            if self.gear.stacks.iter().any(|s| dist2(*s, m) < max(self.rooms[*i].long(), 2.0)) {
                n += 1;
            }
        }
        n as f64 / wet.len() as f64
    }
    /// Floor of a room that no furniture stands on, as a share.
    pub fn free_floor(&self, room: usize) -> f64 {
        let a = self.rooms[room].area();
        if a < 1e-6 {
            return 1.0;
        }
        let took: f64 = self.things_in(room).iter().map(|i| self.things[*i].area()).sum();
        max(1.0 - took / a, 0.0)
    }
    /// The widest piece of furniture that blocks the way round a room: the
    /// least gap between two things, or between a thing and a wall.
    pub fn tightest(&self, room: usize) -> f64 {
        let ts = self.things_in(room);
        let r = self.rooms[room].r;
        let mut least: f64 = 3.0;
        for (k, i) in ts.iter().enumerate() {
            let a = &self.things[*i];
            for j in ts.iter().skip(k + 1) {
                let b = &self.things[*j];
                let dx = max(a.r[0] - b.r[2], b.r[0] - a.r[2]);
                let dy = max(a.r[1] - b.r[3], b.r[1] - a.r[3]);
                // Only things that face one another across a way.
                if dx > 0.0 && dy > 0.0 {
                    continue;
                }
                let gap = max(dx, dy);
                if gap > 0.0 {
                    least = min(least, gap);
                }
            }
            let edge = min(min(a.r[0] - r[0], r[2] - a.r[2]), min(a.r[1] - r[1], r[3] - a.r[3]));
            if edge > 0.02 {
                least = min(least, edge);
            }
        }
        least
    }
    /// The level a room stands on.
    pub fn level_of(&self, room: usize) -> &Level {
        let s = min(self.rooms[room].storey as f64, (self.levels.len() - 1) as f64) as usize;
        &self.levels[s]
    }
    /// How far the floor over a room has to span, taking the short way.
    pub fn span_of(&self, room: usize) -> f64 {
        self.rooms[room].short()
    }
    /// Whether a wall of the storey below stands under this one, along most
    /// of its length.
    pub fn held_under(&self, wall: usize) -> f64 {
        let w = &self.walls[wall];
        if w.storey == 0 {
            return 1.0;
        }
        let n = 9;
        let mut held = 0;
        for k in 0..n {
            let s = w.len() * (k as f64 + 0.5) / n as f64;
            if self.carried(w.storey, w.at(s)) {
                held += 1;
            }
        }
        held as f64 / n as f64
    }
    /// Whether anything carries a point of the upper floor: a wall of the
    /// storey below under it, within half a metre.
    pub fn carried(&self, storey: usize, p: V2) -> bool {
        if storey == 0 {
            return true;
        }
        for w in self.walls.iter() {
            if w.storey != storey - 1 {
                continue;
            }
            let d = w.dir();
            let l = w.len();
            let t = limit((p.x - w.a.x) * d.x + (p.y - w.a.y) * d.y, 0.0, l);
            if dist2(p, p2(w.a.x + d.x * t, w.a.y + d.y * t)) < w.t() / 2.0 + 0.05 {
                return true;
            }
        }
        false
    }
}
