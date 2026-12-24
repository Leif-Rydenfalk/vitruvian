//! Two types in the dark: a cathedral and the citadel that grows round one.
//!
//! The cathedral is a Latin cross of nave, aisles, transept, crossing and an
//! apse with chapels around it, with a crypt beneath the choir, and it is
//! built in the elevation that the thirteenth century settled into: arcade,
//! triforium, clerestory, and a rib vault over every bay. Everything is
//! placed by rule from one bay and one width.
//!
//! The citadel takes the same kit and spends it on a city-castle: terraces
//! that climb a cliff, dozens of towers of clustered spires, a palace of
//! ranges with real rooms, bridges over a chasm and a cathedral at the top.
//!
//! Sizes follow the common readings of the great churches (a nave about
//! three times as high as it is wide, a bay a little over half the nave's
//! width); they are design habits, not a structural calculation.

use crate::court;
use crate::gothic::*;
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::way;

// ------------------------------------------------------------ the cathedral

const PLANS: &[Move] = &[
    ("cross-minster", "Latin cross with one transept", 0), ("hall-minster", "Hall church, aisles as high as the nave", 1),
    ("basilica-minster", "Basilica without a transept", 0), ("double-cross", "Two transepts", 1),
    ("chevet-minster", "Chevet of radiating chapels", 1), ("twin-choir", "A choir at each end", 2),
    ("long-minster", "A nave drawn out beyond reason", 1),
];
const FRONTS: &[Move] = &[
    ("twin-towers-front", "Twin west towers", 1), ("single-spire-front", "One great west spire", 2),
    ("screen-front", "A screen front wider than the church", 1), ("porch-front", "A deep open porch", 0),
    ("octagon-front", "Octagonal west towers", 1), ("unfinished-front", "One tower finished, one left short", 1),
];
const CROSSINGS: &[Move] = &[
    ("crossing-fleche", "A timber fleche over the crossing", 0), ("lantern-tower", "A lantern tower", 1),
    ("crossing-dome", "A dome on the crossing", 1), ("crossing-beacon", "A beacon of glass and iron", 2),
    ("low-crossing", "Nothing over the crossing", 0),
];
const TRACERIES: &[Move] = &[
    ("lancet-tracery", "Lancets without tracery", 0), ("rayonnant-tracery", "Rayonnant tracery", 1),
    ("flamboyant-tracery", "Flamboyant tracery", 2), ("plate-tracery", "Plate tracery", 0), ("grid-tracery", "Panelled grids", 1),
];
const PROPS: &[Move] = &[
    ("double-flyers", "Two flying arches to each buttress", 1), ("single-flyers", "One flying arch", 0),
    ("wall-props", "Solid wall buttresses", 0), ("pierced-flyers", "Flyers pierced with arcading", 2),
];
const VAULTS: &[Move] = &[
    ("quadripartite", "Four-part rib vaults", 0), ("sexpartite", "Six-part vaults", 1), ("tierceron-vault", "Tierceron ribs", 1),
    ("fan-vault", "Fan vaults", 2), ("star-net-vault", "Star and net vaults", 1), ("skeleton-vault", "Ribs with the web cut away", 2),
];
// A minster of the dark north is black with soot and weather; the pale
// limestone of the south is the one that has to be asked for by name.
const STONES: &[Move] = &[
    ("soot-ashlar", "Ashlar black with soot", 0), ("grey-minster-stone", "Grey stone and lead", 0), ("blood-sandstone", "Dark red sandstone", 1),
    ("bone-ashlar", "Pale limestone gone grey", 2), ("moss-ashlar", "Stone under moss", 1), ("basalt-ashlar", "Basalt and iron", 0),
];
const MOODS: &[Move] = &[
    ("red-moon", "Under a red moon", 2), ("moonlight", "By moonlight", 1), ("chasm-mist", "Mist out of the chasm", 1),
    ("storm-light", "Storm light", 1), ("dusk-fire", "Dusk, with fire below", 2), ("clear-day", "A clear day", 0),
];
const CLOSES: &[Move] = &[
    ("cliff-close", "On the lip of a cliff", 2), ("flooded-close", "In standing water", 1), ("ash-close", "In ash and dead ground", 1),
    ("forest-close", "Closed in by black firs", 1), ("town-close", "A paved close", 0),
];
const SPIRES: &[Move] = &[
    ("spire-crowd", "A crowd of spires on every tower", 2), ("spire-pair", "A spire on each tower", 1),
    ("spire-ring", "A ring of spirelets round each", 1), ("spire-few", "Few spires", 0),
];
const RIDGES: &[Move] = &[
    ("lead-ridge", "A plain lead ridge", 0), ("crested-ridge", "Iron cresting along the ridge", 1),
    ("gilded-ridge", "A gilded ridge", 1), ("shingle-ridge", "Shingles and a timber ridge", 0),
];
const FIGURES: &[Move] = &[
    ("saints-gallery", "A gallery of saints", 1), ("kings-gallery", "A gallery of kings", 1),
    ("beast-gallery", "A gallery of beasts", 2), ("plain-gallery", "A plain band", 0),
];
const FITTINGS: &[Move] = &[
    ("great-organ", "A great organ over the screen", 1), ("rood-screen", "A stone rood screen", 1),
    ("baldachin-altar", "A baldachin over the altar", 1), ("bare-choir", "A bare choir", 0),
];

pub const MINSTER: Grammar = Grammar {
    id: "dark-cathedral",
    name: "Dark cathedrals",
    families: &[
        ("Plan", PLANS), ("West front", FRONTS), ("Crossing", CROSSINGS), ("Tracery", TRACERIES), ("Props", PROPS),
        ("Vaults", VAULTS), ("Stone", STONES), ("Mood", MOODS), ("Close", CLOSES), ("Spires", SPIRES),
        ("Ridge", RIDGES), ("Figures", FIGURES), ("Fittings", FITTINGS),
    ],
};

const PLAN: usize = 0;
const FRONT: usize = 1;
const CROSS: usize = 2;
const TRACERY: usize = 3;
const PROP: usize = 4;
const VAULT: usize = 5;
const STONE: usize = 6;
const MOOD: usize = 7;
const CLOSE: usize = 8;
const SPIRE: usize = 9;
const RIDGE: usize = 10;
const FIGURE: usize = 11;
const FITTING: usize = 12;

fn stones(i: usize) -> (Mat, Mat, Mat, Mat) {
    match i {
        0 => (Mat::WetStone, Mat::Granite, Mat::Slate, Mat::DarkMetal),
        1 => (Mat::Granite, Mat::WetStone, Mat::Slate, Mat::DarkMetal),
        2 => (Mat::Brick, Mat::Granite, Mat::Slate, Mat::DarkMetal),
        3 => (Mat::Limestone, Mat::Limestone, Mat::Slate, Mat::Bronze),
        4 => (Mat::WetStone, Mat::Granite, Mat::Moss, Mat::Bronze),
        _ => (Mat::WetStone, Mat::WetStone, Mat::DarkMetal, Mat::DarkMetal),
    }
}

/// How steep the window heads are, and how far the tracery divides.
fn tracery_of(i: usize) -> (f64, usize, usize) {
    match i {
        0 => (1.3, 0, 3),
        1 => (1.0, 2, 6),
        2 => (0.92, 2, 3),
        3 => (0.85, 1, 4),
        _ => (1.1, 1, 4),
    }
}

/// Every size of the church, from its width and its number of bays.
pub struct Shape {
    pub bays: usize,
    pub choir: usize,
    pub nw: f64,
    pub aw: f64,
    pub bay: f64,
    pub h: f64,
    pub ah: f64,
    pub arc: f64,
    pub tri: f64,
    pub spr: f64,
    pub wall: f64,
    pub wf: f64,
    pub xn0: f64,
    pub xn1: f64,
    pub xc1: f64,
    pub xq1: f64,
    pub arm: f64,
    pub chapels: usize,
    pub hall: bool,
    pub transept: bool,
}

pub fn shape(wide: f64, bays: usize, plan: usize) -> Shape {
    // A nave is never as wide as the church: the aisles take the rest, and
    // the great churches hold the nave itself to between nine and twenty-two
    // metres however broad they grow.
    let nw = limit(wide * 0.3, 9.0, 22.0);
    let aw = limit((wide - nw) / 2.0, nw * 0.42, nw * 0.68);
    let bay = nw * 0.62;
    let h = nw * 3.02;
    let hall = plan == 1;
    let choir = max(3.0, (bays as f64 * 0.55).floor()) as usize;
    let wf = nw * 0.62;
    let xn0 = wf;
    let xn1 = xn0 + bay * bays as f64;
    let xc1 = xn1 + nw;
    let xq1 = xc1 + bay * choir as f64;
    Shape {
        bays, choir, nw, aw, bay, h,
        ah: if hall { h * 0.94 } else { h * 0.38 },
        arc: h * 0.44, tri: h * 0.13, spr: h * 0.72, wall: limit(max(nw * 0.07, h / 14.0), 0.9, 2.4), wf,
        xn0, xn1, xc1, xq1,
        arm: nw * 0.95,
        chapels: if plan == 4 { 7 } else { 5 },
        hall,
        transept: plan != 2,
    }
}

/// The wall of one bay, from the aisle: a window under a pointed head, with
/// a buttress between this bay and the next, and a gargoyle at the eaves.
fn aisle_bay(m: &mut Model, k: &Kit, s: &Shape, a: V2, b: V2, z: f64, h: f64, lit: bool, p: &Vec<usize>) -> f64 {
    let (ratio, depth, foils) = tracery_of(p[TRACERY]);
    let l = along(a, b);
    let w = min(l.l * 0.62, s.aw * 1.15);
    let sill = z + h * 0.28;
    let head = z + h * 0.88;
    let spring = head - lancet_rise(w, w * ratio);
    let mut glass = 0.0;
    if lit {
        m.wall(Kind::Wall, k.stone, a, b, z, h, s.wall, &[void(l.l / 2.0, w, sill - z, head - z, Top::Pointed)]);
        tracery_window(m, k, &l, l.l / 2.0, w, sill, spring, ratio, s.wall / 2.0 - 0.06, 2 + p[TRACERY] % 2, depth, foils);
        glass = w * (head - sill) * 0.72;
    } else {
        m.wall(Kind::Wall, k.stone, a, b, z, h, s.wall, &[]);
        blind_arcade(m, k, &l, l.l * 0.14, l.l * 0.86, sill, head - sill, w * 0.5, ratio, s.wall / 2.0);
    }
    glass
}

/// A bay of the nave inside: the arcade arch into the aisle, the triforium
/// over it and the clerestory window above, with the shaft that carries the
/// vault running the whole height.
fn nave_bay(m: &mut Model, k: &Kit, s: &Shape, a: V2, b: V2, p: &Vec<usize>) -> f64 {
    let (ratio, depth, foils) = tracery_of(p[TRACERY]);
    let l = along(a, b);
    let pier = min(1.9, s.bay * 0.22);
    let w = l.l - pier;
    let head = s.arc;
    let spring = head - lancet_rise(w, w * ratio);
    // Arcade.
    m.wall(Kind::Wall, k.stone, a, b, 0.0, s.arc + 0.2, s.wall, &[void(l.l / 2.0, w, 0.0, head, Top::Pointed)]);
    m.el(Kind::Ornament, "arcade mouldings");
    for v in [-s.wall / 2.0 - 0.04, s.wall / 2.0 + 0.04] {
        rib(m, k.trim, &l, l.l / 2.0 - w / 2.0, l.l / 2.0 + w / 2.0, spring, w * ratio, v, 0.26, if k.near { 11 } else { 5 });
    }
    // Triforium and clerestory.
    bay_elevation(m, k, &l, 0.0, l.l, 0.0, s.arc + 0.2, s.tri, 0.0, s.wall / 2.0, false);
    let z = s.arc + 0.2 + s.tri;
    // The clerestory wall carries the eaves, so it stands clear above the
    // crown of the vault; the window itself stops under the springing.
    let top = s.h + 1.6;
    let cw = min(l.l * 0.66, s.nw * 0.52);
    let csill = z + 0.9;
    let chead = s.spr + (s.h - s.spr) * 0.36;
    m.wall(Kind::Wall, k.stone, a, b, z, top - z, s.wall, &[void(l.l / 2.0, cw, csill - z, chead - z, Top::Pointed)]);
    tracery_window(m, k, &l, l.l / 2.0, cw, csill, chead - lancet_rise(cw, cw * ratio), ratio, s.wall / 2.0 - 0.06, 2 + p[TRACERY] % 3, depth, foils);
    // The vaulting shaft, which is what makes a bay read as one.
    m.el(Kind::Column, "vaulting shaft");
    let was = m.tint;
    m.tint = k.tint;
    for u in [0.0, l.l] {
        let q = l.flat(u, -s.wall / 2.0 - 0.22);
        m.lathe(k.trim, q.x, q.y, &[(0.3, 0.0), (0.3, s.spr - 0.5), (0.42, s.spr - 0.2), (0.42, s.spr)], if k.near { 9 } else { 5 }, 0.0, TAU, 2);
    }
    m.tint = was;
    cw * (chead - csill) * 0.72
}

/// Everything outside one bay: the buttress on the aisle wall, the flying
/// arches that carry the nave's thrust out to it, and the pinnacle that
/// weighs the whole thing down.
fn bay_props(m: &mut Model, k: &Kit, s: &Shape, x: f64, side: f64, p: &Vec<usize>) {
    let y = side * (s.nw / 2.0 + s.aw);
    let a = p2(x - 0.9, y);
    let b = p2(x + 0.9, y);
    let (a, b) = if side < 0.0 { (a, b) } else { (b, a) };
    let l = along(a, b);
    let out = limit(s.aw * 0.4, 1.3, 3.4);
    let top = buttress(m, k, &l, l.l / 2.0, min(2.6, s.bay * 0.42), out, 0.0, s.ah + 1.6, 3, true);
    if p[PROP] == 2 || s.hall {
        return;
    }
    let from = p3(l.flat(l.l / 2.0, out * 0.5).x, l.flat(l.l / 2.0, out * 0.5).y, s.ah + 0.4);
    let to = p3(x, side * (s.nw / 2.0 + s.wall * 0.6), s.spr - 1.0);
    flyers(m, k, from, to, p[PROP] == 0 || p[PROP] == 3);
    let _ = top;
}

/// A radiating chapel off the ambulatory, in its own frame.
fn chapel(m: &mut Model, k: &Kit, s: &Shape, cx: f64, r: f64, a: f64, deep: f64, wide: f64, amb: usize, rooms: bool, p: &Vec<usize>, rng: &mut Rng) {
    let (ratio, depth, foils) = tracery_of(p[TRACERY]);
    // Its own frame, turned out from the ambulatory, laid over whatever frame
    // the church itself stands in, so that a citadel may carry one.
    let was_frame = m.frame;
    let (lx, ly) = (cx + r * cos(a), r * sin(a));
    let (c, sn) = (cos(a), sin(a));
    m.frame = Frame {
        x: was_frame.x + was_frame.c * lx - was_frame.s * ly,
        y: was_frame.y + was_frame.s * lx + was_frame.c * ly,
        z: was_frame.z,
        c: was_frame.c * c - was_frame.s * sn,
        s: was_frame.s * c + was_frame.c * sn,
    };
    let h = s.ah * 0.9;
    let (x0, x1) = (0.0, deep);
    let (y0, y1) = (-wide / 2.0, wide / 2.0);
    if rooms {
        let id = m.space("chapel", x0, y0, x1, y1, h, 1.39, true);
        m.spaces[id].glazing = wide * h * 0.3;
        way(m, id, amb, x0, 0.0, 1.4);
    }
    m.el(Kind::Slab, "chapel floor");
    m.cube(Mat::FloorStone, x0 - 0.4, y0 - 0.4, -0.3, x1 + 0.6, y1 + 0.4, 0.0);
    // Three sides of a polygon, each with a tall window.
    let n = 3;
    let mut ring = Vec::new();
    for i in 0..n + 1 {
        let t = i as f64 / n as f64;
        let q = -PI / 2.0 + t * PI;
        ring.push(p2(x1 - wide * 0.1 + wide * 0.5 * cos(q) * 0.6, wide * 0.5 * sin(q)));
    }
    let side = [p2(x0, y0), ring[0]];
    for (a, b) in [(side[0], side[1])] {
        m.wall(Kind::Wall, k.stone, b, a, 0.0, h, s.wall * 0.8, &[]);
    }
    for i in 0..n {
        let (a, b) = (ring[i], ring[i + 1]);
        let l = along(a, b);
        let w = min(l.l * 0.62, wide * 0.3);
        let (sill, head) = (h * 0.2, h * 0.88);
        m.wall(Kind::Wall, k.stone, a, b, 0.0, h, s.wall * 0.8, &[void(l.l / 2.0, w, sill, head, Top::Pointed)]);
        tracery_window(m, k, &l, l.l / 2.0, w, sill, head - lancet_rise(w, w * ratio), ratio, s.wall * 0.4 - 0.05, 2, depth, foils);
    }
    let last = [ring[n], p2(x0, y1)];
    m.wall(Kind::Wall, k.stone, last[0], last[1], 0.0, h, s.wall * 0.8, &[]);
    if k.near {
        rib_vault(m, k, x0, y0, x1, y1, h * 0.52, h * 0.44, p[VAULT] > 1);
        m.el(Kind::Furniture, "chapel altar");
        m.cube(Mat::Marble, x1 - 1.4, -0.7, 0.0, x1 - 0.5, 0.7, 0.95);
        candles(m, k, x1 - 1.9, -1.1, 0.0, 7, 0.4);
        candles(m, k, x1 - 1.9, 1.1, 0.0, 7, 0.4);
        let _ = rng;
    }
    m.frame = was_frame;
}

/// The crypt: squat drums, low groin vaults and candles, under the choir.
fn crypt(m: &mut Model, k: &Kit, s: &Shape, rooms: bool) -> usize {
    let z = -s.ah * 0.62 - 1.2;
    let high = -z - 0.6;
    // Under the three eastern bays of the choir, which is where a crypt is:
    // under the altar, and no further than one stair can empty it.
    let (x0, x1) = (max(s.xc1 + 1.0, s.xq1 - 1.0 - s.bay * 3.0), s.xq1 - 1.0);
    let (y0, y1) = (-s.nw / 2.0 + 0.6, s.nw / 2.0 - 0.6);
    m.storey = 0;
    m.el(Kind::Slab, "crypt floor");
    m.cube(Mat::FloorStone, x0 - 1.4, y0 - 1.4, z - 0.5, x1 + 1.4, y1 + 1.4, z);
    let mut id = NONE_SPACE;
    if rooms {
        id = m.space("crypt", x0, y0, x1, y1, high, 0.0, false);
    }
    let was = m.tint;
    m.tint = k.tint - 30;
    // The walls that hold the ground out, with the blind arcading a crypt
    // has in place of windows.
    let wall = [p2(x0 - 0.9, y0 - 0.9), p2(x1 + 0.9, y0 - 0.9), p2(x1 + 0.9, y1 + 0.9), p2(x0 - 0.9, y1 + 0.9)];
    for i in 0..4 {
        let (a, b) = (wall[i], wall[(i + 1) % 4]);
        m.wall(Kind::Wall, k.stone, b, a, z, high, 1.6, &[]);
        if k.near {
            let l = along(b, a);
            blind_arcade(m, k, &l, 0.6, l.l - 0.6, z + 0.4, high * 0.6, min(3.0, s.nw * 0.22), 1.0, -0.86);
        }
    }
    let cols = max(2.0, ((x1 - x0) / (s.bay * 0.9)).floor()) as usize;
    let rows = 2;
    for i in 0..cols {
        for j in 0..rows {
            let x = lerp(x0, x1, (i as f64 + 0.5) / cols as f64);
            let y = lerp(y0, y1, (j as f64 + 0.5) / rows as f64);
            m.el(Kind::Column, "crypt pier");
            m.lathe(k.stone, x, y, &[(0.9, z), (0.9, z + 0.3), (0.72, z + 0.6), (0.72, z + high - 0.8), (0.95, z + high - 0.4), (0.95, z + high - 0.2)], if k.near { 10 } else { 5 }, 0.0, TAU, 2);
            if k.near {
                rib_vault(m, k, x - (x1 - x0) / cols as f64 / 2.0, y - (y1 - y0) / rows as f64 / 2.0, x + (x1 - x0) / cols as f64 / 2.0, y + (y1 - y0) / rows as f64 / 2.0, z + high * 0.52, high * 0.4, false);
            }
        }
    }
    if k.near {
        candles(m, k, lerp(x0, x1, 0.5), 0.0, z, 9, 0.5);
        candles(m, k, lerp(x0, x1, 0.2), 0.0, z, 7, 0.4);
        m.el(Kind::Furniture, "tombs");
        for i in 0..4 {
            let x = lerp(x0 + 2.0, x1 - 2.0, (i as f64 + 0.5) / 4.0);
            for sy in [-1.0, 1.0] {
                m.cube(Mat::Marble, x - 1.1, sy * (y1 - 1.5) - 0.5, z, x + 1.1, sy * (y1 - 1.5) + 0.5, z + 0.9);
                m.cube(k.trim, x - 1.2, sy * (y1 - 1.5) - 0.6, z + 0.9, x + 1.2, sy * (y1 - 1.5) + 0.6, z + 1.05);
            }
        }
    }
    m.tint = was;
    m.storey = 1;
    id
}

const NONE_SPACE: usize = 999_999_998;

/// The west front: towers, the three portals, the rose and the gable.
fn west_front(m: &mut Model, k: &Kit, s: &Shape, p: &Vec<usize>, rng: &mut Rng) -> f64 {
    let front = p[FRONT];
    let (ratio, depth, foils) = tracery_of(p[TRACERY]);
    let half = s.nw / 2.0 + s.aw;
    let a = p2(0.0, half);
    let b = p2(0.0, -half);
    let l = along(a, b);
    let h = s.h * 0.86;
    m.el(Kind::Wall, "west front");
    let was = m.tint;
    m.tint = k.tint;
    m.cube(k.stone, -s.wall, -half, 0.0, s.wall, half, h);
    m.tint = was;
    // Three portals, the middle one the greatest.
    let mids = [half, half - s.aw / 2.0 - s.nw / 4.0 + s.aw / 2.0, 0.0];
    let _ = mids;
    let places = [(l.l * 0.5, s.nw * 0.46), (s.aw * 0.5, s.aw * 0.5), (l.l - s.aw * 0.5, s.aw * 0.5)];
    for (i, (u, w)) in places.iter().enumerate() {
        let (u, w) = (*u, *w);
        let ph = if i == 0 { s.arc * 0.86 } else { s.arc * 0.62 };
        portal(m, k, &l, u, w, 0.0, ph, if i == 0 { 5 } else { 3 }, ratio);
        // The portal is a hole through the wall.
        m.el(Kind::Wall, "portal reveal");
        let was = m.tint;
        m.tint = k.tint;
        m.block(Mat::Section, &l, u - w / 2.0, u + w / 2.0, -s.wall, s.wall, 0.0, ph);
        m.tint = was;
    }
    // A gallery of figures over the portals, then the rose.
    let gz = s.arc * 0.98;
    let gh = min(4.2, s.h * 0.075);
    if p[FIGURE] < 3 {
        niche_gallery(m, k, &l, 0.4, l.l - 0.4, gz, gh, min(3.4, s.nw * 0.2), -s.wall);
    } else {
        blind_arcade(m, k, &l, 0.4, l.l - 0.4, gz, gh, min(3.4, s.nw * 0.2), ratio, -s.wall);
    }
    let rz = gz + gh + s.nw * 0.36;
    let rr = min(s.nw * 0.34, (h - rz) * 0.42);
    rose(m, k, &l, l.l / 2.0, rz, rr, -s.wall - 0.02, 8 + p[TRACERY] * 2, 1 + p[TRACERY] % 3);
    m.el(Kind::Window, "rose light");
    m.block(Mat::Section, &l, l.l / 2.0 - rr, l.l / 2.0 + rr, -s.wall, s.wall, rz - rr, rz + rr);
    // Towers. The outer bays of the front rise past the gable.
    let mut top: f64 = h;
    let tw = s.aw;
    let hands = if front == 5 { [1.0, 0.55] } else { [1.0, 1.0] };
    for (i, side) in [-1.0, 1.0].iter().enumerate() {
        let side = *side;
        if front == 1 && side < 0.0 {
            continue;
        }
        if front == 3 {
            break;
        }
        let tall = h + s.h * 0.42 * hands[i];
        let x = 0.0;
        let y = side * (half - tw / 2.0);
        let wide = if front == 1 { s.nw * 0.62 } else { tw * 0.94 };
        m.el(Kind::Wall, "west tower");
        let was = m.tint;
        m.tint = k.tint;
        let seg = if front == 4 { 8 } else { 4 };
        m.lathe(k.stone, x, y, &[(wide * 0.72, 0.0), (wide * 0.72, tall), (wide * 0.8, tall + 0.4), (wide * 0.8, tall + 1.4), (wide * 0.66, tall + 1.4), (wide * 0.66, 0.0)], seg, PI / seg as f64, TAU + PI / seg as f64, 2);
        m.tint = was;
        // Tall belfry openings on every face.
        if k.near {
            for q in 0..seg {
                let aa = (q as f64 + 0.5) / seg as f64 * TAU + PI / seg as f64;
                let (c, sn) = (cos(aa), sin(aa));
                let r = wide * 0.7;
                let hw = wide * 0.44;
                let ll = along(p2(x + r * c + hw * sn, y + r * sn - hw * c), p2(x + r * c - hw * sn, y + r * sn + hw * c));
                let bw = ll.l * 0.62;
                tracery_window(m, k, &ll, ll.l / 2.0, bw, tall - s.h * 0.3, tall - s.h * 0.3 + bw * 0.5, ratio, 0.1, 2, if depth > 1 { 1 } else { depth }, foils);
                blind_arcade(m, k, &ll, ll.l * 0.1, ll.l * 0.9, tall - s.h * 0.56, s.h * 0.17, ll.l * 0.3, ratio, 0.08);
            }
        }
        spiked_parapet(m, k, p2(x - wide * 0.78, y - wide * 0.78), p2(x + wide * 0.78, y - wide * 0.78), tall + 1.4, 1.5, 0.4, false);
        spiked_parapet(m, k, p2(x + wide * 0.78, y + wide * 0.78), p2(x - wide * 0.78, y + wide * 0.78), tall + 1.4, 1.5, 0.4, false);
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                let t = pinnacle(m, k, x + sx * wide * 0.72, y + sy * wide * 0.72, tall + 1.4, wide * 0.15, s.h * 0.13);
                top = max(top, t);
            }
        }
        let kids = [8, 4, 6, 2][p[SPIRE]];
        let deep = [2, 1, 1, 0][p[SPIRE]];
        let t = spire(m, k, x, y, tall + 1.4, wide * 0.62, s.h * (if front == 1 { 0.78 } else { 0.56 }), p[TRACERY] == 1 || p[TRACERY] == 2, kids, deep);
        top = max(top, t);
        // The stair turret that every west tower has in one corner.
        let t = stair_turret(m, k, x - wide * 0.72, y + side * wide * 0.72, 0.0, tall + 3.0, wide * 0.17);
        top = max(top, t);
    }
    // The gable between the towers.
    m.el(Kind::Roof, "west gable");
    let was = m.tint;
    m.tint = k.tint;
    let gy = s.nw / 2.0 + s.wall;
    let peak = h + s.nw * 0.44;
    m.tri(k.stone, p3(-s.wall, -gy, h), p3(-s.wall, gy, h), p3(-s.wall, 0.0, peak));
    m.tri(k.stone, p3(s.wall, gy, h), p3(s.wall, -gy, h), p3(s.wall, 0.0, peak));
    m.quad(k.trim, p3(-s.wall - 0.3, -gy - 0.3, h), p3(s.wall + 0.3, -gy - 0.3, h), p3(s.wall + 0.3, 0.0, peak), p3(-s.wall - 0.3, 0.0, peak));
    m.quad(k.trim, p3(s.wall + 0.3, gy + 0.3, h), p3(-s.wall - 0.3, gy + 0.3, h), p3(-s.wall - 0.3, 0.0, peak), p3(s.wall + 0.3, 0.0, peak));
    m.tint = was;
    if k.near {
        for s2 in [-1.0, 1.0] {
            crockets(m, k.trim, p3(0.0, s2 * gy, h), p3(0.0, 0.0, peak), max(1.1, s.nw * 0.08), s.nw * 0.035);
        }
    }
    finial(m, k, 0.0, 0.0, peak, s.nw * 0.08);
    let _ = rng;
    max(top, peak + s.nw * 0.3)
}

/// Builds the whole church. `rooms` adds the spaces, doors and checks; the
/// citadel leaves them out for the one it carries, which is seen only.
pub fn minster(m: &mut Model, k: &Kit, s: &Shape, p: &Vec<usize>, rooms: bool, rng: &mut Rng) -> f64 {
    let mut top: f64 = 0.0;
    m.storey = 1;
    if rooms {
        // Floor to floor, so the crypt's own 1.2 m of structure is in it.
        m.storeys.push(Storey { level: -s.ah * 0.62 - 1.2, height: s.ah * 0.62 + 1.2 });
        m.storeys.push(Storey { level: 0.0, height: s.h });
    }
    let half = s.nw / 2.0 + s.aw;
    // The floor of the whole church, and a plinth under its walls.
    m.el(Kind::Slab, "floor");
    let was = m.tint;
    m.tint = k.tint;
    m.cube(Mat::FloorStone, -s.wall - 0.6, -half - 1.6, -0.9, s.xq1 + s.nw * 0.9, half + 1.6, 0.0);
    if s.transept {
        m.cube(Mat::FloorStone, s.xn1 - 0.6, -half - s.arm - 1.6, -0.9, s.xc1 + 0.6, half + s.arm + 1.6, 0.0);
    }
    m.tint = was;

    let mut nave = NONE_SPACE;
    let mut aisle = [NONE_SPACE, NONE_SPACE];
    let mut choir_aisle = [NONE_SPACE, NONE_SPACE];
    let mut arms = [NONE_SPACE, NONE_SPACE];
    let mut choir = NONE_SPACE;
    let mut amb = NONE_SPACE;
    let mut cross = NONE_SPACE;
    if rooms {
        nave = m.space("nave", s.xn0, -s.nw / 2.0, s.xn1, s.nw / 2.0, s.h, 1.39, true);
        for (i, side) in [-1.0, 1.0].iter().enumerate() {
            let side = *side;
            let y0 = if side < 0.0 { -half } else { s.nw / 2.0 };
            aisle[i] = m.space(if side < 0.0 { "north aisle" } else { "south aisle" }, s.xn0, y0, s.xn1, y0 + s.aw, s.ah, 1.39, true);
        }
        cross = m.space("crossing", s.xn1, -s.nw / 2.0, s.xc1, s.nw / 2.0, s.h, 1.39, false);
        choir = m.space("choir", s.xc1, -s.nw / 2.0, s.xq1, s.nw / 2.0, s.h, 1.39, true);
        amb = m.space("ambulatory", s.xq1, -half, s.xq1 + s.nw * 0.62, half, s.ah, 0.0, false);
        for (i, side) in [-1.0, 1.0].iter().enumerate() {
            let side = *side;
            let y0 = if side < 0.0 { -half } else { s.nw / 2.0 };
            choir_aisle[i] = m.space(if side < 0.0 { "north choir aisle" } else { "south choir aisle" }, s.xc1, y0, s.xq1, y0 + s.aw, s.ah, 1.39, true);
            way(m, choir_aisle[i], amb, s.xq1, side * (s.nw / 2.0 + s.aw / 2.0), 2.4);
        }
        if s.transept {
            for (i, side) in [-1.0, 1.0].iter().enumerate() {
                let side = *side;
                let end = side * (s.nw / 2.0 + s.arm);
                let (y0, y1) = if side < 0.0 { (end, -s.nw / 2.0) } else { (s.nw / 2.0, end) };
                arms[i] = m.space(if side < 0.0 { "north transept" } else { "south transept" }, s.xn1, y0, s.xc1, y1, s.h * 0.78, 1.39, true);
                way(m, arms[i], cross, (s.xn1 + s.xc1) / 2.0, side * s.nw / 2.0, 6.0);
                m.link(arms[i], OUTSIDE, (s.xn1 + s.xc1) / 2.0, end, 3.0);
                // The aisles run into the transept, as they always do.
                way(m, aisle[i], arms[i], s.xn1, side * (s.nw / 2.0 + s.aw / 2.0), 2.4);
                way(m, choir_aisle[i], arms[i], s.xc1, side * (s.nw / 2.0 + s.aw / 2.0), 2.4);
            }
        } else {
            for i in 0..2 {
                let side = if i == 0 { -1.0 } else { 1.0 };
                way(m, aisle[i], choir_aisle[i], (s.xn1 + s.xc1) / 2.0, side * (s.nw / 2.0 + s.aw / 2.0), 2.4);
            }
        }
    }

    // ------------------------------------------------------------ the nave
    let mut nave_glass = [0.0, 0.0];
    let mut aisle_glass = [0.0, 0.0, 0.0, 0.0];
    let runs: Vec<(usize, f64, usize)> = vec![(s.bays, s.xn0, 0), (s.choir, s.xc1, 1)];
    for (count, x0, which) in runs.iter() {
        let (count, x0, which) = (*count, *x0, *which);
        for i in 0..count {
            let (a0, a1) = (x0 + s.bay * i as f64, x0 + s.bay * (i + 1) as f64);
            for (si, side) in [-1.0, 1.0].iter().enumerate() {
                let side = *side;
                let inner = if side < 0.0 { (p2(a0, side * s.nw / 2.0), p2(a1, side * s.nw / 2.0)) } else { (p2(a1, side * s.nw / 2.0), p2(a0, side * s.nw / 2.0)) };
                nave_glass[which] += nave_bay(m, k, s, inner.0, inner.1, p);
                let oy = side * half;
                let outer = if side < 0.0 { (p2(a1, oy), p2(a0, oy)) } else { (p2(a0, oy), p2(a1, oy)) };
                // The outer wall of the aisle faces out, so it is reversed.
                let outer = (outer.1, outer.0);
                let g = aisle_bay(m, k, s, outer.0, outer.1, 0.0, s.ah + 1.0, true, p);
                aisle_glass[which * 2 + si] += g;
                if rooms {
                    // Every arch of the arcade is a way through, and every
                    // fourth bay of the aisle has a door to the close.
                    let vessel = if which == 0 { nave } else { choir };
                    let side_space = if which == 0 { aisle[si] } else { choir_aisle[si] };
                    way(m, vessel, side_space, (a0 + a1) / 2.0, side * s.nw / 2.0, 2.4);
                    if i % 4 == 2 || i == 0 || i + 1 == count {
                        m.link(side_space, OUTSIDE, (a0 + a1) / 2.0, oy, 2.2);
                    }
                }
                bay_props(m, k, s, (a0 + a1) / 2.0, side, p);
                // Vaults over nave and aisle.
                if k.near {
                    rib_vault(m, k, a0, side * (s.nw / 2.0), a1, side * half, s.ah * 0.6, s.ah * 0.34, p[VAULT] > 1);
                }
                // A pier between this bay and the next.
                if i + 1 < count || which == 0 {
                    cluster(m, k, a1, side * s.nw / 2.0, 0.0, s.arc * 0.86, min(1.0, s.bay * 0.11), 4 + p[VAULT] % 4);
                }
                cluster(m, k, a0, side * s.nw / 2.0, 0.0, s.arc * 0.86, min(1.0, s.bay * 0.11), 4 + p[VAULT] % 4);
            }
            if k.near {
                let six = p[VAULT] == 1 && i % 2 == 1;
                if !six {
                    let far = if p[VAULT] == 1 && i + 1 < count { a1 + s.bay } else { a1 };
                    rib_vault(m, k, a0, -s.nw / 2.0, far, s.nw / 2.0, s.spr, s.h - s.spr, p[VAULT] != 0);
                }
            }
        }
    }
    if rooms {
        m.spaces[nave].glazing = nave_glass[0];
        m.spaces[choir].glazing = nave_glass[1];
        for i in 0..2 {
            m.spaces[aisle[i]].glazing = aisle_glass[i];
            m.spaces[choir_aisle[i]].glazing = aisle_glass[2 + i];
        }
        way(m, nave, cross, s.xn1, 0.0, 6.0);
        way(m, cross, choir, s.xc1, 0.0, 5.0);
        way(m, choir, amb, s.xq1, 0.0, 4.0);
    }

    // -------------------------------------------------------- the transept
    if s.transept {
        for (si, side) in [-1.0, 1.0].iter().enumerate() {
            let side = *side;
            let end = side * (s.nw / 2.0 + s.arm);
            let (ratio, depth, foils) = tracery_of(p[TRACERY]);
            // The two long walls of the arm.
            for e in [s.xn1, s.xc1] {
                let (a, b) = if (e < s.xc1) == (side < 0.0) { (p2(e, side * s.nw / 2.0), p2(e, end)) } else { (p2(e, end), p2(e, side * s.nw / 2.0)) };
                let l = along(a, b);
                let w = min(l.l * 0.4, s.nw * 0.4);
                m.wall(Kind::Wall, k.stone, a, b, 0.0, s.h * 0.95, s.wall, &[void(l.l * 0.5, w, s.h * 0.2, s.h * 0.62, Top::Pointed)]);
                tracery_window(m, k, &l, l.l * 0.5, w, s.h * 0.2, s.h * 0.62 - lancet_rise(w, w * ratio), ratio, s.wall / 2.0 - 0.06, 3, depth, foils);
                for u in [l.l * 0.22, l.l * 0.78] {
                    buttress(m, k, &l, u, min(2.4, s.nw * 0.14), limit(s.aw * 0.36, 1.2, 3.0), 0.0, s.h * 0.86, 3, true);
                }
                if k.near {
                    gargoyle(m, k, &l, l.l * 0.5, s.wall / 2.0, s.h * 0.92, min(2.4, s.nw * 0.13));
                }
            }
            // The gable end, with a rose and a portal under it.
            let (a, b) = if side < 0.0 { (p2(s.xc1, end), p2(s.xn1, end)) } else { (p2(s.xn1, end), p2(s.xc1, end)) };
            let l = along(a, b);
            let eh = s.h * 0.95;
            m.wall(Kind::Wall, k.stone, a, b, 0.0, eh, s.wall, &[]);
            portal(m, k, &l, l.l / 2.0, min(l.l * 0.36, s.nw * 0.4), 0.0, s.arc * 0.7, 4, ratio);
            m.el(Kind::Wall, "portal reveal");
            let wasx = m.tint;
            m.tint = k.tint;
            m.block(Mat::Section, &l, l.l / 2.0 - min(l.l * 0.36, s.nw * 0.4) / 2.0, l.l / 2.0 + min(l.l * 0.36, s.nw * 0.4) / 2.0, -s.wall, s.wall, 0.0, s.arc * 0.7);
            m.tint = wasx;
            let rr = min(l.l * 0.3, eh * 0.2);
            rose(m, k, &l, l.l / 2.0, eh * 0.66, rr, -s.wall - 0.02, 8 + p[TRACERY] * 2, 1 + p[TRACERY] % 2);
            m.el(Kind::Window, "rose light");
            let wasx = m.tint;
            m.tint = k.tint;
            m.block(Mat::Section, &l, l.l / 2.0 - rr, l.l / 2.0 + rr, -s.wall, s.wall, eh * 0.66 - rr, eh * 0.66 + rr);
            m.tint = wasx;
            if p[FIGURE] < 3 {
                niche_gallery(m, k, &l, 0.6, l.l - 0.6, s.arc * 0.78, min(3.6, s.h * 0.07), min(3.0, s.nw * 0.19), -s.wall);
            }
            // The roof over the arm, and its gable.
            m.el(Kind::Roof, "transept roof");
            let wasx = m.tint;
            m.tint = k.tint;
            let peak = eh + (s.xc1 - s.xn1) * 0.44;
            let xm = (s.xn1 + s.xc1) / 2.0;
            m.tri(k.stone, p3(s.xn1, end - side * s.wall, eh), p3(s.xc1, end - side * s.wall, eh), p3(xm, end - side * s.wall, peak));
            for (x0, x1) in [(s.xn1, xm), (xm, s.xc1)] {
                let z0 = if x0 < xm { eh } else { peak };
                let z1 = if x0 < xm { peak } else { eh };
                m.quad(k.dark, p3(x0, end, z0), p3(x1, end, z1), p3(x1, side * s.nw / 2.0, z1), p3(x0, side * s.nw / 2.0, z0));
            }
            m.tint = wasx;
            if rooms {
                m.spaces[arms[si]].glazing = rr * rr * 2.6 + s.nw * s.h * 0.1;
            }
            if k.near {
                rib_vault(m, k, s.xn1, if side < 0.0 { end } else { s.nw / 2.0 }, s.xc1, if side < 0.0 { -s.nw / 2.0 } else { end }, s.spr * 0.82, (s.h - s.spr) * 0.72, p[VAULT] > 1);
            }
            top = max(top, peak);
        }
    }

    // -------------------------------------------------------- the crossing
    for (a, b) in [(p2(s.xn1, -s.nw / 2.0), p2(s.xc1, -s.nw / 2.0)), (p2(s.xc1, s.nw / 2.0), p2(s.xn1, s.nw / 2.0))] {
        if s.transept {
            break;
        }
        let g = aisle_bay(m, k, s, a, b, 0.0, s.ah + 1.0, true, p);
        let _ = g;
    }
    for x in [s.xn1, s.xc1] {
        for side in [-1.0, 1.0] {
            cluster(m, k, x, side * s.nw / 2.0, 0.0, s.arc * 1.05, min(1.5, s.nw * 0.07), 8);
        }
    }
    let ct = match p[CROSS] {
        0 => {
            let base = s.h + s.nw * 0.26;
            let t = spire(m, k, (s.xn1 + s.xc1) / 2.0, 0.0, base, s.nw * 0.2, s.h * 0.62, true, 4, 1);
            t
        }
        1 | 3 => {
            let open = p[CROSS] == 3;
            let base = s.h + s.nw * 0.2;
            let tall = base + s.nw * (if open { 1.5 } else { 1.1 });
            m.el(Kind::Wall, "lantern tower");
            let was = m.tint;
            m.tint = k.tint;
            let r = s.nw * 0.62;
            m.lathe(k.stone, (s.xn1 + s.xc1) / 2.0, 0.0, &[(r, s.h * 0.4), (r, tall), (r * 1.08, tall + 0.5), (r * 1.08, tall + 1.8), (r * 0.9, tall + 1.8), (r * 0.9, s.h * 0.4)], 4, PI / 4.0, TAU + PI / 4.0, 2);
            m.tint = was;
            let cx = (s.xn1 + s.xc1) / 2.0;
            if k.near {
                for q in 0..4 {
                    let aa = (q as f64 + 0.5) / 4.0 * TAU + PI / 4.0;
                    let (c, sn) = (cos(aa), sin(aa));
                    let hw = r * 0.6;
                    let ll = along(p2(cx + r * c + hw * sn, r * sn - hw * c), p2(cx + r * c - hw * sn, r * sn + hw * c));
                    let (ratio, depth, foils) = tracery_of(p[TRACERY]);
                    tracery_window(m, k, &ll, ll.l / 2.0, ll.l * 0.64, base - s.nw * 0.1, base + s.nw * 0.2, ratio, 0.1, 2, depth, foils);
                    let _ = (depth, foils);
                }
            }
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    pinnacle(m, k, cx + sx * r * 0.98, sy * r * 0.98, tall + 1.8, r * 0.16, s.nw * 0.6);
                }
            }
            spire(m, k, cx, 0.0, tall + 1.8, r * 0.8, s.nw * (if open { 2.4 } else { 1.7 }), open, if p[SPIRE] == 0 { 8 } else { 4 }, 1)
        }
        2 => {
            let base = s.h + s.nw * 0.2;
            let cx = (s.xn1 + s.xc1) / 2.0;
            m.el(Kind::Wall, "crossing drum");
            let was = m.tint;
            m.tint = k.tint;
            m.tube(k.stone, cx, 0.0, s.nw * 0.52, s.nw * 0.6, s.h * 0.5, base + s.nw * 0.3, if k.near { 24 } else { 10 }, 0.0, TAU);
            m.tint = was;
            let t = m.dome(k.dark, cx, 0.0, base + s.nw * 0.3, s.nw * 0.6, 0.55, if k.near { 26 } else { 12 });
            finial(m, k, cx, 0.0, t, s.nw * 0.14);
            t + s.nw * 0.45
        }
        _ => s.h,
    };
    top = max(top, ct);

    // ----------------------------------------------------- choir and chevet
    let cx = s.xq1;
    let r = s.nw / 2.0;
    let rings = 7;
    let (ratio, depth, foils) = tracery_of(p[TRACERY]);
    let mut ring: Vec<V2> = Vec::new();
    for i in 0..rings + 1 {
        let a = -PI / 2.0 + i as f64 / rings as f64 * PI;
        ring.push(p2(cx + r * cos(a), r * sin(a)));
    }
    for i in 0..rings {
        let (a, b) = (ring[i], ring[i + 1]);
        let l = along(a, b);
        // The hemicycle: arcade below, clerestory above, as in the nave.
        let w = l.l * 0.66;
        m.wall(Kind::Wall, k.stone, a, b, 0.0, s.arc + 0.2, s.wall, &[void(l.l / 2.0, w, 0.0, s.arc, Top::Pointed)]);
        let z = s.arc + 0.2 + s.tri;
        m.wall(Kind::Wall, k.stone, a, b, s.arc + 0.2, s.tri, s.wall, &[]);
        let topz = s.h + 1.6;
        let (hsill, hhead) = (z + 0.9, s.spr + (s.h - s.spr) * 0.36);
        m.wall(Kind::Wall, k.stone, a, b, z, topz - z, s.wall, &[void(l.l / 2.0, w * 0.86, hsill - z, hhead - z, Top::Pointed)]);
        tracery_window(m, k, &l, l.l / 2.0, w * 0.86, hsill, hhead - lancet_rise(w * 0.86, w * 0.86 * ratio), ratio, s.wall / 2.0 - 0.06, 2, depth, foils);
        cluster(m, k, a.x, a.y, 0.0, s.arc * 0.86, min(0.9, s.bay * 0.1), 4);
    }
    cluster(m, k, ring[rings].x, ring[rings].y, 0.0, s.arc * 0.86, min(0.9, s.bay * 0.1), 4);
    // The ambulatory floor and its outer wall, pierced by the chapels.
    let ar = r + s.aw;
    m.el(Kind::Slab, "ambulatory floor");
    let was = m.tint;
    m.tint = k.tint;
    m.lathe(Mat::FloorStone, cx, 0.0, &[(0.0, -0.3), (ar + 1.0, -0.3), (ar + 1.0, 0.0), (0.0, 0.0)], 16, -PI / 2.0, PI / 2.0, 0);
    m.tint = was;
    let chaps = s.chapels;
    let mut outer: Vec<V2> = Vec::new();
    for i in 0..chaps * 2 + 1 {
        let a = -PI / 2.0 + i as f64 / (chaps * 2) as f64 * PI;
        outer.push(p2(cx + ar * cos(a), ar * sin(a)));
    }
    for i in 0..chaps * 2 {
        let (a, b) = (outer[i + 1], outer[i]);
        if i % 2 == 1 {
            // The bay that opens into a chapel.
            let l = along(a, b);
            m.wall(Kind::Wall, k.stone, a, b, 0.0, s.ah + 1.0, s.wall * 0.8, &[void(l.l / 2.0, l.l * 0.6, 0.0, s.ah * 0.72, Top::Pointed)]);
        } else {
            let _ = aisle_bay(m, k, s, a, b, 0.0, s.ah + 1.0, false, p);
        }
    }
    let deep = s.aw * 1.15;
    let cw = ar * TAU / 2.0 / chaps as f64 * 0.86;
    for i in 0..chaps {
        let a = -PI / 2.0 + (i as f64 + 0.5) / chaps as f64 * PI;
        chapel(m, k, s, cx, ar - 0.3, a, deep, cw, amb, rooms, p, rng);
    }
    if rooms {
        // Two doors out of the east end, so that the choir has a way out.
        m.link(amb, OUTSIDE, cx + ar * cos(-PI / 2.0 + 0.2), ar * sin(-PI / 2.0 + 0.2), 2.2);
        m.link(amb, OUTSIDE, cx + ar * cos(PI / 2.0 - 0.2), ar * sin(PI / 2.0 - 0.2), 2.2);
    }
    if k.near {
        for i in 0..chaps {
            let a0 = -PI / 2.0 + i as f64 / chaps as f64 * PI;
            let a1 = -PI / 2.0 + (i + 1) as f64 / chaps as f64 * PI;
            let mid = (a0 + a1) / 2.0;
            let p0 = p2(cx + r * cos(mid), r * sin(mid));
            let p1 = p2(cx + ar * cos(mid), ar * sin(mid));
            rib_vault(m, k, min(p0.x, p1.x), min(p0.y, p1.y), max(p0.x, p1.x) + 0.4, max(p0.y, p1.y) + 0.4, s.ah * 0.6, s.ah * 0.3, false);
        }
        // The flying buttresses of a chevet fan out like the spokes they are.
        if p[PROP] != 2 && !s.hall {
            for i in 0..chaps + 1 {
                let a = -PI / 2.0 + i as f64 / chaps as f64 * PI;
                let from = p3(cx + (ar + deep * 0.6) * cos(a), (ar + deep * 0.6) * sin(a), s.ah + 1.0);
                let to = p3(cx + (r + s.wall) * cos(a), (r + s.wall) * sin(a), s.spr - 1.0);
                flyers(m, k, from, to, p[PROP] == 0);
                let q = p2(cx + (ar + deep * 0.6) * cos(a), (ar + deep * 0.6) * sin(a));
                pinnacle(m, k, q.x, q.y, s.ah + 1.0, min(1.1, s.nw * 0.06), s.h * 0.16);
            }
        }
    }
    // The high roof over nave, choir and apse.
    m.el(Kind::Roof, "high roof");
    let was = m.tint;
    m.tint = k.tint;
    let eave = s.h + 1.6;
    let ridge = eave + s.nw * 0.55;
    let xm = s.xq1 + r * 0.4;
    for (x0, x1) in [(-s.wall, s.xn1), (s.xc1, xm)] {
        for side in [-1.0, 1.0] {
            m.quad(k.dark, p3(x0, side * (s.nw / 2.0 + s.wall), eave), p3(x1, side * (s.nw / 2.0 + s.wall), eave), p3(x1, 0.0, ridge), p3(x0, 0.0, ridge));
        }
    }
    if !s.transept {
        for side in [-1.0, 1.0] {
            m.quad(k.dark, p3(s.xn1, side * (s.nw / 2.0 + s.wall), eave), p3(s.xc1, side * (s.nw / 2.0 + s.wall), eave), p3(s.xc1, 0.0, ridge), p3(s.xn1, 0.0, ridge));
        }
    }
    // The half cone over the apse.
    let apex = p3(xm, 0.0, ridge);
    for i in 0..rings {
        let a0 = -PI / 2.0 + i as f64 / rings as f64 * PI;
        let a1 = -PI / 2.0 + (i + 1) as f64 / rings as f64 * PI;
        m.tri(k.dark, p3(cx + (r + s.wall) * cos(a0), (r + s.wall) * sin(a0), eave), p3(cx + (r + s.wall) * cos(a1), (r + s.wall) * sin(a1), eave), apex);
    }
    // The aisle roofs, which are lower and shallower.
    for side in [-1.0, 1.0] {
        m.quad(k.dark, p3(-s.wall, side * half, s.ah + 0.4), p3(s.xq1, side * half, s.ah + 0.4), p3(s.xq1, side * (s.nw / 2.0 + s.wall), s.ah + 1.6), p3(-s.wall, side * (s.nw / 2.0 + s.wall), s.ah + 1.6));
    }
    m.tint = was;
    // The ridge, with its cresting.
    if k.near && p[RIDGE] != 0 {
        m.el(Kind::Ornament, "ridge crest");
        let mat = if p[RIDGE] == 2 { Mat::Gold } else if p[RIDGE] == 1 { k.metal } else { Mat::DarkTimber };
        let n = max(4.0, ((xm + s.wall) / max(1.6, s.nw * 0.1)).floor()) as usize;
        for i in 0..n {
            let x = lerp(-s.wall, xm, (i as f64 + 0.5) / n as f64);
            m.lathe(mat, x, 0.0, &[(0.12, ridge), (0.3, ridge + 0.3), (0.1, ridge + 0.5), (0.0, ridge + 0.95)], 4, 0.0, TAU, 0);
        }
    }
    top = max(top, ridge);

    // ------------------------------------------------------------- the west
    top = max(top, west_front(m, k, s, p, rng));

    // ------------------------------------------------- crypt and the inside
    if rooms {
        let id = crypt(m, k, s, true);
        // The stair down from the ambulatory, which is also the way out.
        let sx = s.xq1 + 0.6;
        let st = m.space("crypt stair", sx, -2.2, sx + 3.0, 2.2, 3.0, 0.0, false);
        m.spaces[st].exit = true;
        m.spaces[st].storey = 0;
        way(m, id, st, sx, 0.0, 1.4);
        way(m, st, amb, sx + 3.0, 0.0, 1.4);
        m.storey = 1;
        m.el(Kind::Stair, "crypt stair");
        let was = m.tint;
        m.tint = k.tint;
        let z = -s.ah * 0.62 - 1.2;
        let (n2, rise) = crate::rules::risers(-z, 0.178);
        m.check("stair.riser", rise, 0.178, true);
        m.check("stair.riser.min", rise, 0.102, false);
        m.check("stair.tread", 0.3, 0.279, false);
        m.check("stair.width", 2.0, 1.118, false);
        m.check("stair.flight", 3.3, 3.658, true);
        m.check("stair.headroom", 2.1, 2.032, false);
        for i in 0..n2 {
            let y = -2.0 + 0.3 * i as f64;
            m.cube(Mat::FloorStone, sx, y, z + rise * i as f64, sx + 2.0, y + 0.3, z + rise * (i + 1) as f64);
        }
        m.tint = was;
        m.link(nave, OUTSIDE, 0.0, 0.0, 4.0);
        m.link(aisle[0], OUTSIDE, 0.0, -s.nw / 2.0 - s.aw / 2.0, 2.2);
        m.link(aisle[1], OUTSIDE, 0.0, s.nw / 2.0 + s.aw / 2.0, 2.2);
    } else {
        crypt(m, k, s, false);
    }
    fittings(m, k, s, p, rng);
    top
}

/// Choir stalls, the screen, the organ, the altar and its canopy.
fn fittings(m: &mut Model, k: &Kit, s: &Shape, p: &Vec<usize>, rng: &mut Rng) {
    if !k.near {
        return;
    }
    let was = m.tint;
    // Choir stalls, two tiers, down both sides of the choir.
    m.el(Kind::Furniture, "choir stalls");
    let rows = max(3.0, ((s.xq1 - s.xc1 - 4.0) / 0.72).floor()) as usize;
    for side in [-1.0, 1.0] {
        let y = side * (s.nw / 2.0 - 1.6);
        m.cube(Mat::DarkTimber, s.xc1 + 2.0, y - side * 0.7, 0.0, s.xq1 - 2.0, y, 0.5);
        m.cube(Mat::DarkTimber, s.xc1 + 2.0, y, 0.0, s.xq1 - 2.0, y + side * 0.25, 2.6);
        for i in 0..rows {
            let x = lerp(s.xc1 + 2.0, s.xq1 - 2.0, (i as f64 + 0.5) / rows as f64);
            m.cube(Mat::DarkTimber, x - 0.05, y - side * 0.78, 0.0, x + 0.05, y, 1.1);
            // A canopy over each stall, as every choir has.
            m.cube(Mat::DarkTimber, x - 0.3, y - side * 0.1, 2.6, x + 0.3, y + side * 0.25, 3.0);
            m.lathe(Mat::DarkTimber, x, y - side * 0.2, &[(0.16, 3.0), (0.1, 3.3), (0.0, 3.8)], 5, 0.0, TAU, 0);
        }
    }
    // The altar, raised on steps at the end of the choir.
    let ax = s.xq1 - 1.2;
    m.el(Kind::Slab, "sanctuary steps");
    m.tint = k.tint;
    for i in 0..3 {
        m.cube(Mat::Marble, ax - 5.0 + i as f64 * 0.4, -s.nw / 2.0 + 0.8 + i as f64 * 0.4, 0.0, s.xq1, s.nw / 2.0 - 0.8 - i as f64 * 0.4, 0.18 * (i + 1) as f64);
    }
    m.tint = was;
    m.el(Kind::Furniture, "high altar");
    m.cube(Mat::Marble, ax - 1.4, -1.3, 0.54, ax + 0.1, 1.3, 1.5);
    m.cube(Mat::Gold, ax - 1.5, -1.4, 1.5, ax + 0.2, 1.4, 1.62);
    candles(m, k, ax - 0.6, -2.4, 0.54, 7, 0.4);
    candles(m, k, ax - 0.6, 2.4, 0.54, 7, 0.4);
    if p[FITTING] == 2 {
        // A baldachin on four twisted shafts.
        m.el(Kind::Ornament, "baldachin");
        let h = min(s.h * 0.4, 14.0);
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                let x = ax - 0.7 + sx * 1.9;
                let y = sy * 2.1;
                let mut prof = Vec::new();
                for i in 0..13 {
                    let t = i as f64 / 12.0;
                    prof.push((0.26 * (1.0 + 0.18 * sin(t * 9.0)), 0.54 + t * h * 0.78));
                }
                m.lathe(Mat::Bronze, x, y, &prof, 10, 0.0, TAU, 1);
            }
        }
        m.cube(Mat::Bronze, ax - 3.0, -2.6, 0.54 + h * 0.78, ax + 1.8, 2.6, 0.54 + h * 0.86);
        m.lathe(Mat::Gold, ax - 0.7, 0.0, &[(2.4, 0.54 + h * 0.86), (1.4, 0.54 + h * 1.0), (0.0, 0.54 + h * 1.25)], 10, 0.0, TAU, 1);
    }
    // The screen across the crossing, and the organ over it.
    if p[FITTING] == 0 || p[FITTING] == 1 {
        m.el(Kind::Wall, "rood screen");
        m.tint = k.tint;
        let x = s.xc1 - 0.6;
        let l = along(p2(x, -s.nw / 2.0), p2(x, s.nw / 2.0));
        let h = min(s.arc * 0.62, 9.0);
        let mark = m.plan.len();
        m.wall(Kind::Wall, k.trim, p2(x, -s.nw / 2.0), p2(x, s.nw / 2.0), 0.0, h, 0.7, &[void(l.l / 2.0, min(3.4, s.nw * 0.2), 0.0, h * 0.78, Top::Pointed)]);
        // The screen stands free, and carries nothing but the organ.
        for q in m.plan[mark..].iter_mut() {
            q.veil = true;
        }
        niche_gallery(m, k, &l, 0.6, l.l / 2.0 - min(3.4, s.nw * 0.2) / 2.0 - 0.4, h * 0.14, h * 0.6, min(2.4, s.nw * 0.14), -0.36);
        niche_gallery(m, k, &l, l.l / 2.0 + min(3.4, s.nw * 0.2) / 2.0 + 0.4, l.l - 0.6, h * 0.14, h * 0.6, min(2.4, s.nw * 0.14), -0.36);
        m.tint = was;
        if p[FITTING] == 0 {
            m.el(Kind::Furniture, "organ");
            let ow = s.nw * 0.72;
            m.cube(Mat::DarkTimber, x - 1.4, -ow / 2.0, h, x + 1.0, ow / 2.0, h + 1.2);
            let pipes = max(9.0, (ow / 0.34).floor()) as usize;
            for i in 0..pipes {
                let y = lerp(-ow / 2.0 + 0.2, ow / 2.0 - 0.2, (i as f64 + 0.5) / pipes as f64);
                let t = (i as f64 / pipes as f64 - 0.5) * 2.0;
                let tall = min(s.arc * 0.5, 10.0) * (0.45 + 0.55 * root(1.0 - t * t));
                let r = 0.1 + 0.07 * root(1.0 - t * t);
                m.lathe(Mat::Chrome, x - 0.2, y, &[(r, h + 1.2), (r, h + 1.2 + tall), (r * 0.6, h + 1.5 + tall), (0.0, h + 1.7 + tall)], 7, 0.0, TAU, 2);
            }
            m.cube(Mat::DarkTimber, x - 1.6, -ow / 2.0 - 0.3, h + 1.2 + min(s.arc * 0.5, 10.0), x + 1.2, ow / 2.0 + 0.3, h + 2.0 + min(s.arc * 0.5, 10.0));
        }
    }
    // Banners down the nave, and candle stands between the piers.
    m.el(Kind::Furniture, "banners");
    for i in 0..s.bays {
        let x = s.xn0 + s.bay * (i as f64 + 0.5);
        for side in [-1.0, 1.0] {
            if i % 2 == (if side < 0.0 { 0 } else { 1 }) {
                let y = side * (s.nw / 2.0 - 0.3);
                let hgt = min(s.arc * 0.5, 7.0);
                let mat = [Mat::RedPaint, Mat::Fabric, Mat::GlazedTile][i % 3];
                m.cube(mat, x - 1.1, y - side * 0.08, s.arc * 0.95 - hgt, x + 1.1, y, s.arc * 0.95);
                m.bar(k.metal, p3(x - 1.3, y, s.arc * 0.95), p3(x + 1.3, y, s.arc * 0.95), 0.08, 0.08);
            }
        }
        if i % 2 == 0 {
            candles(m, k, x, -s.nw / 2.0 + 1.6, 0.0, 9, 0.5);
            candles(m, k, x, s.nw / 2.0 - 1.6, 0.0, 9, 0.5);
        }
    }
    let _ = rng;
    m.tint = was;
}

/// What lies round the church: a paved close, water, ash, a cliff or firs.
fn close(m: &mut Model, k: &Kit, s: &Shape, sort: usize, rng: &mut Rng) {
    let half = s.nw / 2.0 + s.aw;
    let long = s.xq1 + s.nw;
    let reach = max(long * 0.8, 150.0);
    m.storey = 0;
    m.el(Kind::Terrain, "close");
    let n = if m.lod == 0 { 90 } else { 36 };
    let mid = long / 2.0;
    let keep = half + s.arm * 0.6 + 3.0;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let x = mid + (i as f64 / n as f64 - 0.5) * reach * 2.4;
            let y = (j as f64 / n as f64 - 0.5) * reach * 2.4;
            let d = max((if x - mid < 0.0 { mid - x } else { x - mid }) / (long * 0.6), (if y < 0.0 { -y } else { y }) / keep);
            let out = max(0.0, d - 1.0);
            let z = match sort {
                // A cliff that falls away on one side.
                0 => {
                    let lip = smooth((y / keep - 1.0) * 1.1);
                    -lip * (70.0 + 60.0 * noise(x * 0.012, y * 0.012, 31)) + (noise(x * 0.05, y * 0.05, 7) - 0.5) * 2.4 * smooth(out)
                }
                1 => -min(2.2, out * 5.0) + (noise(x * 0.06, y * 0.06, 9) - 0.5) * 0.6,
                _ => (noise(x * 0.03, y * 0.03, 11) - 0.5) * 7.0 * smooth(out * 0.7) - 0.1,
            };
            row.push(p3(x, y, min(z, -0.1)));
        }
        g.push(row);
    }
    let was = m.tint;
    let mat = match sort {
        0 => Mat::Granite,
        1 => Mat::WetStone,
        2 => Mat::Earth,
        3 => Mat::Earth,
        _ => Mat::Paving,
    };
    m.tint = if sort == 2 { -40 } else { k.tint / 2 };
    m.grid(mat, &g, false, if sort == 4 { 0 } else { 1 });
    m.tint = was;
    // The paving that the church itself stands on.
    m.el(Kind::Road, "paved close");
    m.cube(Mat::Paving, -s.nw * 0.9, -keep + 1.0, -0.4, long + s.nw * 0.4, keep - 1.0, -0.06);
    if sort == 1 {
        m.el(Kind::Terrain, "standing water");
        m.quad(Mat::Water, p3(mid - reach * 1.2, -reach * 1.2, -1.0), p3(mid + reach * 1.2, -reach * 1.2, -1.0), p3(mid + reach * 1.2, reach * 1.2, -1.0), p3(mid - reach * 1.2, reach * 1.2, -1.0));
    }
    if sort == 3 && m.lod == 0 {
        let leaves = m.leaves;
        m.leaves = 180;
        for _ in 0..180 {
            let x = rng.range(mid - reach, mid + reach);
            let y = rng.range(-reach, reach);
            let d = max((if x - mid < 0.0 { mid - x } else { x - mid }) / (long * 0.6), (if y < 0.0 { -y } else { y }) / keep);
            if d > 1.25 && noise(x * 0.02, y * 0.02, 5) > 0.42 {
                m.tree(x, y, -0.2, rng.range(12.0, 30.0), 1, rng);
            }
        }
        m.leaves = leaves;
    }
    m.storey = 1;
}

/// The whole dark cathedral, from a request of words.
pub fn cathedral(m: &mut Model, text: &str, wide: f64, bays: usize, rng: &mut Rng) -> f64 {
    let lock = MINSTER.read(text);
    let p = MINSTER.design(&lock, &|_: &Vec<usize>| 0.0, rng);
    MINSTER.describe(m, &p);
    m.fact("Mood", ["red-moon", "moonlight", "mist", "storm", "dusk", "day"][p[MOOD]].to_string());
    let (stone, trim, dark, metal) = stones(p[STONE]);
    let tint = [-88, -56, -44, -18, -52, -76][p[STONE]];
    let k = kit(stone, trim, dark, metal, Mat::Stained, tint, m.lod == 0);
    m.sash = trim;
    let s = shape(wide, bays, p[PLAN]);
    close(m, &k, &s, p[CLOSE], rng);
    let top = minster(m, &k, &s, &p, true, rng);
    m.focus = Some([-s.nw, -(s.nw / 2.0 + s.aw + s.arm) - 6.0, 0.0, s.xq1 + s.nw * 1.2, s.nw / 2.0 + s.aw + s.arm + 6.0, top]);
    m.fact("Nave", format!("{} m wide, {} m to the vault", (s.nw * 10.0) as i64 as f64 / 10.0, (s.h * 10.0) as i64 as f64 / 10.0));
    m.check("gothic.nave", s.h / s.nw, 3.0, false);
    top
}

// -------------------------------------------------------------- the citadel

const SEATS: &[Move] = &[
    ("chasm-seat", "A plateau split by a chasm", 1), ("needle-seat", "A needle of rock", 2), ("lava-seat", "A rock above a lava field", 2),
    ("sea-stack-seat", "A stack out of the sea", 1), ("glacier-seat", "A spur above a glacier", 1),
];
const TIERS: &[Move] = &[
    ("three-tiers", "Three terraces", 0), ("five-tiers", "Five terraces", 1), ("spiral-tiers", "Terraces that wind round", 2),
    ("twin-tiers", "Two great terraces", 0), ("cascade-tiers", "Terraces falling down one side", 1),
];
const KEEPS: &[Move] = &[
    ("cathedral-keep", "A cathedral at the summit", 2), ("donjon-keep", "A great donjon", 1), ("hall-keep", "A long hall", 0),
    ("spire-keep", "A tower of spires", 2), ("vault-keep", "A vaulted hall under a dome", 1),
];
const DREAD_TOWERS: &[Move] = &[
    ("needle-towers", "Needles", 1), ("cluster-towers", "Towers of clustered spires", 2), ("horn-towers", "Horned crowns", 2),
    ("drum-towers", "Drums", 0), ("square-dread-towers", "Square towers", 0), ("tiered-towers", "Towers in tiers", 1),
];
const DREAD_CROWNS: &[Move] = &[
    ("spiked-crowns", "Spiked parapets", 1), ("machicolated-crowns", "Machicolations", 1), ("openwork-crowns", "Openwork spires", 2),
    ("bartizan-crowns", "Bartizans at every corner", 1), ("banner-crowns", "Banners on the parapets", 0),
];
const SPANS: &[Move] = &[
    ("chain-spans", "Bridges hung on chains", 1), ("arch-spans", "Arched bridges", 0), ("flying-spans", "Long thin spans", 2),
    ("drawbridge-spans", "Drawbridges", 0), ("no-spans", "No bridges", 0),
];
const DREAD_GATES: &[Move] = &[
    ("dread-barbican", "A barbican before the gate", 1), ("twin-dread-gate", "Twin gate towers", 0), ("tunnel-gate", "A tunnel through the rock", 1),
    ("portcullis-gate", "A portcullis of iron", 0), ("bridge-gate", "The gate at the end of a bridge", 1),
];
// The same rule on the rock: black is the ordinary stone of this place.
const DREAD_STONES: &[Move] = &[
    ("black-basalt", "Black basalt", 0), ("iron-granite", "Granite and iron", 0), ("bone-limestone", "Pale limestone gone grey", 2),
    ("red-tuff", "Red tuff", 1), ("drowned-stone", "Stone that never dries", 1), ("ash-stone", "Stone under ash", 0),
];
const SKIES: &[Move] = &[
    ("blood-moon-sky", "A blood moon", 2), ("cold-moon-sky", "A cold moon", 1), ("drowned-mist", "Mist to the parapets", 1),
    ("thunder-sky", "Thunder", 1), ("ember-dusk", "Dusk over embers", 2), ("grey-day", "A grey day", 0),
];
const GROUNDS: &[Move] = &[
    ("lava-moat", "Lava in the chasm", 2), ("mist-chasm", "Mist in the chasm", 1), ("dry-chasm", "A dry chasm", 0),
    ("iron-wood", "Dead trees below", 1), ("boneyard", "A field of stones below", 1),
];
const LIGHTS: &[Move] = &[
    ("lit-windows", "Every window lit", 1), ("brazier-walls", "Braziers along the walls", 1), ("dark-windows", "Nothing lit", 0),
    ("lantern-spires", "Lanterns at the spire tips", 1),
];
const RANGES: &[Move] = &[
    ("two-ranges", "Two ranges round the court", 0), ("three-ranges", "Three ranges", 0), ("four-ranges", "Four ranges", 1),
    ("court-ranges", "Ranges round two courts", 1),
];
const ROADS: &[Move] = &[
    ("switchback-road", "A road that climbs in zigzags", 0), ("tunnel-road", "A road through the rock", 1),
    ("stair-road", "A great stair", 1), ("ramp-road", "One long ramp", 0),
];

pub const CITADEL: Grammar = Grammar {
    id: "dark-citadel",
    name: "Dark citadels",
    families: &[
        ("Seat", SEATS), ("Terraces", TIERS), ("Summit", KEEPS), ("Towers", DREAD_TOWERS), ("Crowns", DREAD_CROWNS),
        ("Bridges", SPANS), ("Gate", DREAD_GATES), ("Stone", DREAD_STONES), ("Sky", SKIES), ("Below", GROUNDS),
        ("Lights", LIGHTS), ("Palace", RANGES), ("Road", ROADS),
    ],
};

const SEAT: usize = 0;
const TIER: usize = 1;
const SUMMIT: usize = 2;
const DTOWER: usize = 3;
const DCROWN: usize = 4;
const SPAN: usize = 5;
const DGATE: usize = 6;
const DSTONE: usize = 7;
const SKY: usize = 8;
const BELOW: usize = 9;
const LIGHT: usize = 10;
const RANGE: usize = 11;
const ROAD: usize = 12;

fn dread_stones(i: usize) -> (Mat, Mat, Mat, Mat) {
    match i {
        0 => (Mat::WetStone, Mat::WetStone, Mat::DarkMetal, Mat::DarkMetal),
        1 => (Mat::Granite, Mat::WetStone, Mat::DarkMetal, Mat::DarkMetal),
        2 => (Mat::Limestone, Mat::Limestone, Mat::Slate, Mat::Bronze),
        3 => (Mat::Brick, Mat::Granite, Mat::Slate, Mat::Bronze),
        4 => (Mat::WetStone, Mat::Granite, Mat::Moss, Mat::DarkMetal),
        _ => (Mat::Granite, Mat::WetStone, Mat::Slate, Mat::DarkMetal),
    }
}

/// The rock the citadel sits on, with a chasm through it.
struct Rock {
    seat: usize,
    r: f64,
    tiers: usize,
    step: f64,
    chasm: f64,
    seed: u64,
}

impl Rock {
    /// How high the rock is at a point, by the terrace it belongs to.
    fn high(&self, x: f64, y: f64) -> f64 {
        let d = root(x * x + y * y);
        let wob = (noise(x * 0.02, y * 0.02, self.seed) - 0.5) * self.r * 0.14;
        let d = d + wob;
        let mut z = 0.0;
        for i in 0..self.tiers {
            let edge = self.r * (1.0 - i as f64 / (self.tiers as f64 + 0.6));
            z = max(z, self.step * (i + 1) as f64 * smooth((edge - d) / (self.r * 0.08) + 1.0));
        }
        // Below the lowest terrace the rock falls away in strata.
        if d > self.r {
            let e = d - self.r;
            let n = noise(x * 0.035, y * 0.035, self.seed + 3) - 0.5;
            let bands = 0.03 * sin(e * 0.5 + n * 6.0);
            let fall = smooth(1.0 - e / (self.r * 0.9));
            z = (self.step + bands * self.r) * fall - e * 0.9;
            if self.seat == 1 {
                z -= e * 1.3;
            }
        }
        // The chasm: a line across the rock that wanders as it goes.
        if self.chasm > 0.0 {
            let across = y + (noise(x * 0.012, 0.0, self.seed + 9) - 0.5) * self.r * 0.3;
            let w = self.chasm;
            let cut = smooth(1.0 - (if across < 0.0 { -across } else { across }) / w);
            z -= cut * (self.step * self.tiers as f64 + self.r * 0.7);
        }
        z
    }
}

/// A tower of the citadel: a shaft and whatever crowns it. Returns its top.
fn dread_tower(m: &mut Model, k: &Kit, sort: usize, crown: usize, spires: bool, x: f64, y: f64, z0: f64, h: f64, r: f64, lit: bool, rng: &mut Rng) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Wall, "tower");
    let seg = match sort {
        3 => if k.near { 20 } else { 9 },
        4 => 4,
        _ => if k.near { 10 } else { 5 },
    };
    let turn = if sort == 4 { PI / 4.0 } else { 0.0 };
    let z1 = z0 + h;
    let prof: Vec<(f64, f64)> = match sort {
        0 => vec![(r * 1.5, z0), (r * 1.2, z0 + h * 0.12), (r * 0.9, z0 + h * 0.6), (r * 0.78, z1), (r * 0.95, z1 + r * 0.4), (r * 0.95, z1 + r * 1.3), (r * 0.8, z1 + r * 1.3), (r * 0.8, z0)],
        5 => vec![(r * 1.6, z0), (r * 1.6, z0 + h * 0.3), (r * 1.25, z0 + h * 0.33), (r * 1.25, z0 + h * 0.62), (r * 0.98, z0 + h * 0.65), (r * 0.98, z1), (r * 1.15, z1 + r * 0.4), (r * 1.15, z1 + r * 1.2), (r * 0.95, z1 + r * 1.2), (r * 0.95, z0)],
        _ => vec![(r * 1.35, z0), (r * 1.1, z0 + h * 0.14), (r, z0 + h * 0.5), (r, z1), (r * 1.2, z1 + r * 0.45), (r * 1.2, z1 + r * 1.35), (r * 1.02, z1 + r * 1.35), (r * 1.02, z0)],
    };
    m.lathe(k.stone, x, y, &prof, seg, turn, TAU + turn, 2);
    // Windows, as slits or lit openings, round the shaft.
    if k.near {
        let floors = max(2.0, (h / 4.4).floor()) as usize;
        let faces = if sort == 4 { 4 } else { 6 };
        for f in 1..floors {
            for q in 0..faces {
                if (f + q) % 2 == 1 {
                    continue;
                }
                let a = (q as f64 + 0.5) / faces as f64 * TAU + turn + f as f64 * 0.2;
                let (c, sn) = (cos(a), sin(a));
                let zz = z0 + h * (f as f64 / floors as f64) + 0.9;
                let hw = min(0.6, r * 0.22);
                let l = along(p2(x + r * c + hw * sn, y + r * sn - hw * c), p2(x + r * c - hw * sn, y + r * sn + hw * c));
                m.block(if lit { k.light } else { Mat::Section }, &l, 0.04, l.l - 0.04, -0.06, 0.1, zz, zz + min(2.4, r * 0.9));
            }
        }
    }
    let pz = z1 + r * 1.35;
    m.tint = was;
    // The crown.
    let mut top = pz;
    match crown {
        1 => {
            let n = if sort == 4 { 4 } else { 8 };
            for i in 0..n {
                let (a0, a1) = (i as f64 / n as f64 * TAU + turn, (i + 1) as f64 / n as f64 * TAU + turn);
                let q = r * 1.02;
                machicolation(m, k, p2(x + q * cos(a0), y + q * sin(a0)), p2(x + q * cos(a1), y + q * sin(a1)), z1 + r * 0.3, r * 0.3, 1.9);
            }
            top = z1 + r * 0.3 + 1.9;
        }
        3 => {
            let n = if sort == 4 { 4 } else { 6 };
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU + turn + PI / n as f64;
                let t = bartizan(m, k, x + r * 1.1 * cos(a), y + r * 1.1 * sin(a), z1 - r * 0.6, r * 0.34, r * 1.2);
                top = max(top, t);
            }
        }
        4 => {
            m.el(Kind::Ornament, "banners");
            for i in 0..4 {
                let a = i as f64 / 4.0 * TAU + turn;
                let (c, sn) = (cos(a), sin(a));
                m.bar(k.metal, p3(x + r * c, y + r * sn, pz), p3(x + r * c, y + r * sn, pz + r * 2.2), 0.1, 0.1);
                m.cube(Mat::RedPaint, x + r * c - r * 0.5, y + r * sn - 0.03, pz + r * 0.6, x + r * c + r * 0.5, y + r * sn + 0.03, pz + r * 2.0);
                top = max(top, pz + r * 2.2);
            }
        }
        _ => {}
    }
    // The spires. A cluster is the rule applied twice.
    if spires {
        let kids = match sort {
            1 => 6,
            2 => 3,
            0 => 0,
            _ => 4,
        };
        let depth = if sort == 1 { 2 } else { 1 };
        let tall = h * (if sort == 0 { 1.15 } else { 0.72 });
        let t = spire(m, k, x, y, pz, r * 0.92, tall, crown == 2, kids, depth);
        top = max(top, t);
        if sort == 2 {
            // Horns: spires that lean out instead of standing straight.
            for i in 0..4 {
                let a = i as f64 / 4.0 * TAU + 0.6;
                let t = spire(m, k, x + r * 1.5 * cos(a), y + r * 1.5 * sin(a), pz - r * 0.3, r * 0.4, tall * 0.74, false, 0, 0);
                top = max(top, t);
            }
        }
    } else {
        spiked_parapet(m, k, p2(x - r, y - r), p2(x + r, y - r), pz, 1.8, 0.4, true);
        spiked_parapet(m, k, p2(x + r, y + r), p2(x - r, y + r), pz, 1.8, 0.4, true);
        top = pz + 2.6;
    }
    let _ = rng;
    top
}

/// A curtain wall between two points, following the rock.
fn curtain(m: &mut Model, k: &Kit, rock: &Rock, a: V2, b: V2, h: f64, crown: usize, lit: bool) {
    let l = along(a, b);
    let n = max(2.0, (l.l / 6.0).floor()) as usize;
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Wall, "curtain wall");
    let t = 2.4;
    let mut zs = Vec::new();
    for i in 0..n + 1 {
        let q = l.flat(l.l * i as f64 / n as f64, 0.0);
        zs.push(rock.high(q.x, q.y));
    }
    let mut top = -1.0e9;
    for z in zs.iter() {
        top = max(top, *z);
    }
    let crest = top + h;
    for i in 0..n {
        let (u0, u1) = (l.l * i as f64 / n as f64, l.l * (i + 1) as f64 / n as f64);
        let foot = min(zs[i], zs[i + 1]) - 4.0;
        // Battered: wider at the foot than at the head.
        m.hexa(k.stone, [
            l.at(u0, t * 0.9, foot), l.at(u1, t * 0.9, foot), l.at(u1, -t * 0.9, foot), l.at(u0, -t * 0.9, foot),
            l.at(u0, t / 2.0, crest), l.at(u1, t / 2.0, crest), l.at(u1, -t / 2.0, crest), l.at(u0, -t / 2.0, crest),
        ]);
    }
    m.tint = was;
    if crown == 1 {
        machicolation(m, k, a, b, crest, 1.3, 1.9);
    } else {
        spiked_parapet(m, k, a, b, crest, 2.0, 0.6, crown == 0);
        spiked_parapet(m, k, b, a, crest, 1.4, 0.5, false);
    }
    if lit && m.lod == 0 {
        // Braziers along the wall walk.
        m.el(Kind::Furniture, "braziers");
        let b = max(1.0, (l.l / 14.0).floor()) as usize;
        for i in 0..b {
            let u = l.l * (i as f64 + 0.5) / b as f64;
            let q = l.flat(u, 0.0);
            m.lathe(k.metal, q.x, q.y, &[(0.14, crest), (0.14, crest + 0.7), (0.5, crest + 1.2), (0.5, crest + 1.5)], 7, 0.0, TAU, 2);
            m.lathe(k.light, q.x, q.y, &[(0.46, crest + 1.3), (0.3, crest + 1.8), (0.0, crest + 2.3)], 7, 0.0, TAU, 1);
        }
    }
}

/// The citadel.
pub fn citadel(m: &mut Model, text: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let lock = CITADEL.read(text);
    let p = CITADEL.design(&lock, &|_: &Vec<usize>| 0.0, rng);
    CITADEL.describe(m, &p);
    m.fact("Mood", ["red-moon", "moonlight", "mist", "storm", "dusk", "day"][p[SKY]].to_string());
    let (stone, trim, dark, metal) = dread_stones(p[DSTONE]);
    let tint = [-92, -74, -16, -40, -66, -58][p[DSTONE]];
    let k = kit(stone, trim, dark, metal, Mat::Stained, tint, m.lod == 0);
    m.sash = trim;
    let seed = rng.next();
    let tiers = [3, 5, 4, 2, 4][p[TIER]];
    let r = wide * 0.5;
    let rock = Rock {
        seat: p[SEAT],
        r,
        tiers,
        step: wide * 0.085,
        chasm: if p[SEAT] == 0 { r * 0.3 } else { 0.0 },
        seed,
    };
    let lit = p[LIGHT] != 2;
    let mut top = 0.0;

    // ------------------------------------------------------------ the rock
    m.storey = 0;
    m.el(Kind::Terrain, "rock");
    let n = if m.lod == 0 { 160 } else { 60 };
    let reach = r * 2.3;
    let was = m.tint;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let x = (i as f64 / n as f64 - 0.5) * reach * 2.0;
            let y = (j as f64 / n as f64 - 0.5) * reach * 2.0;
            // Off the grid, so that the rock does not read as rows.
            let a = x + reach / n as f64 * 1.2 * (noise(x * 0.3, y * 0.3, seed + 40) - 0.5);
            let b = y + reach / n as f64 * 1.2 * (noise(x * 0.3, y * 0.3, seed + 41) - 0.5);
            row.push(p3(a, b, rock.high(a, b)));
        }
        g.push(row);
    }
    for j in 0..n {
        for i in 0..n {
            let (a, b, c, d) = (g[j][i], g[j][i + 1], g[j + 1][i + 1], g[j + 1][i]);
            let hi = max(max(a.z, b.z), max(c.z, d.z));
            let lo = min(min(a.z, b.z), min(c.z, d.z));
            // Strata: bands of harder rock, lighter and standing proud.
            let band = sin(a.z * 0.42 + noise(a.x * 0.02, a.y * 0.02, seed + 7) * 5.0);
            let grain = noise(a.x * 0.25, a.z * 0.4, seed + 8) - 0.5;
            let steep = hi - lo;
            let mat = if steep < 2.2 && a.z > rock.step * 0.5 && noise(a.x * 0.05, a.y * 0.05, seed + 12) > 0.56 { Mat::Moss } else { stone };
            m.tint = if mat == Mat::Moss { -20 } else { limit(tint as f64 * 0.6 - 26.0 + 30.0 * band + 46.0 * grain - min(40.0, steep * 4.0), -125.0, 60.0) as i8 };
            m.tri(mat, a, b, c);
            m.tri(mat, a, c, d);
        }
    }
    m.tint = was;
    // What lies in the chasm and round the rock.
    m.el(Kind::Terrain, if p[BELOW] == 0 { "lava" } else { "ground" });
    let floor_z = -r * 0.75;
    let bed = match p[BELOW] {
        0 => Mat::Lava,
        _ => Mat::Earth,
    };
    m.tint = if p[BELOW] == 0 { 0 } else { -60 };
    m.quad(bed, p3(-reach * 1.6, -reach * 1.6, floor_z), p3(reach * 1.6, -reach * 1.6, floor_z), p3(reach * 1.6, reach * 1.6, floor_z), p3(-reach * 1.6, reach * 1.6, floor_z));
    m.tint = was;
    if p[SEAT] == 3 {
        m.el(Kind::Terrain, "sea");
        m.quad(Mat::Water, p3(-reach * 1.6, -reach * 1.6, -r * 0.12), p3(reach * 1.6, -reach * 1.6, -r * 0.12), p3(reach * 1.6, reach * 1.6, -r * 0.12), p3(-reach * 1.6, reach * 1.6, -r * 0.12));
    }
    if p[BELOW] == 0 && rock.chasm > 0.0 {
        // Lava falls out of the chasm wall.
        m.el(Kind::Terrain, "lava falls");
        for i in 0..5 {
            let x = lerp(-r * 0.8, r * 0.8, (i as f64 + 0.5) / 5.0);
            let y = rock.chasm * 0.9 * if i % 2 == 0 { 1.0 } else { -1.0 };
            let z = rock.high(x, y * 1.4);
            m.bar(Mat::Lava, p3(x, y, z), p3(x, y * 0.6, floor_z + 0.4), max(1.4, r * 0.016), max(1.4, r * 0.016));
        }
    }
    if p[BELOW] == 3 && m.lod == 0 {
        let leaves = m.leaves;
        m.leaves = 0;
        for _ in 0..90 {
            let (x, y) = (rng.range(-reach, reach), rng.range(-reach, reach));
            if rock.high(x, y) < 0.4 {
                m.tree(x, y, floor_z, rng.range(10.0, 26.0), 1, rng);
            }
        }
        m.leaves = leaves;
    }
    m.storey = 0;

    // ---------------------------------------------------------- the wards
    let faces = 9;
    for t in 0..tiers {
        let edge = r * (1.0 - t as f64 / (tiers as f64 + 0.6)) - r * 0.02;
        let z = rock.step * (t + 1) as f64;
        let h = wide * (0.075 - 0.006 * t as f64);
        let mut ring: Vec<V2> = Vec::new();
        for i in 0..faces {
            let a = i as f64 / faces as f64 * TAU + t as f64 * 0.21;
            let q = edge * (0.92 + 0.12 * noise(cos(a) * 3.0, sin(a) * 3.0, seed + t as u64));
            ring.push(p2(q * cos(a), q * sin(a)));
        }
        for i in 0..faces {
            let (a, b) = (ring[i], ring[(i + 1) % faces]);
            // No wall across the chasm.
            if rock.chasm > 0.0 && (a.y > -rock.chasm && a.y < rock.chasm || b.y > -rock.chasm && b.y < rock.chasm) {
                continue;
            }
            curtain(m, &k, &rock, a, b, h, p[DCROWN], p[LIGHT] == 1);
            // A tower at each angle of the wall.
            let tr = wide * (0.028 - 0.0022 * t as f64);
            let th = h * (2.1 + 0.5 * ((i + t) % 3) as f64);
            let tz = rock.high(a.x, a.y) - 5.0;
            let tt = dread_tower(m, &k, p[DTOWER], p[DCROWN], p[DTOWER] != 3 && p[DTOWER] != 4, a.x, a.y, tz, th + z - tz, tr, lit, rng);
            top = max(top, tt);
        }
        let _ = z;
    }

    // ------------------------------------------------- the palace of ranges
    let plat = rock.step * tiers as f64;
    // A range is served by a stair at each end, so its gallery may not run
    // further than a person can walk out of; that bounds the court.
    let court = min(r * 0.3, 50.0);
    let ranges = [2, 3, 4, 4][p[RANGE]];
    let coat = court::Coat {
        stone,
        trim,
        metal,
        roof: dark,
        tint,
        arch: 0,
        modern: 0,
        flat: true,
    };
    let floors = limit(floors as f64, 3.0, 7.0) as usize;
    let mut used: Vec<usize> = Vec::new();
    let mut galleries: Vec<Vec<usize>> = Vec::new();
    // The ranges stand on the four sides of a square court, each as long as
    // the court is wide, so that they meet at the corner towers.
    let q = court + court::DEEP * 0.5;
    let ox = r * 0.22;
    // A range stops at the inner wall of the corner tower that it meets. If
    // it ran to the corner itself, its gallery would cross the gallery of the
    // next range and the hall in the tower, which is two floors in one place.
    let nook = court::DEEP * 0.62 - 0.4;
    let long = 2.0 * q - 2.0 * nook;
    // A citadel has dozens of rooms that are the same room again. The one a
    // visitor comes into is built in full; the repeats are built plain, which
    // is most of the weight of the model for none of the picture.
    let was_lod = m.lod;
    m.plain = was_lod == 0;
    let far = q + court::DEEP + 4.0;
    m.bedrock(ox - far, -far, ox + far, far, plat, 1);
    for i in 0..ranges {
        m.lod = if i == 0 { was_lod } else { max(was_lod as f64, 1.0) as u8 };
        let a = i as f64 / 4.0 * TAU;
        let at = p3(-q * sin(a) + ox, q * cos(a), plat);
        let g = court::Range {
            at,
            turn: a,
            long,
            floors,
            joined: [true, true],
            entry: i == 0,
            coat,
        };
        let (t, gal) = court::range(m, &g, &mut used, rng);
        galleries.push(gal);
        top = max(top, t);
    }
    m.lod = was_lod;
    m.place(0.0, 0.0, 0.0, 0.0);
    // Corner towers that join the galleries of the ranges meeting there.
    let half = p2(nook + 0.4, nook + 0.4);
    for i in 0..ranges {
        if ranges < 4 && i + 1 == ranges {
            break;
        }
        let j = (i + 1) % ranges;
        let a = (i as f64 + 0.5) / 4.0 * TAU;
        let far = q * 1.4142135623730951;
        let at = p3(-far * sin(a) + ox, far * cos(a), plat);
        let doors: Vec<(usize, f64, &Vec<usize>)> = vec![(1, half.y, &galleries[i]), (0, half.x, &galleries[j])];
        m.lod = max(was_lod as f64, 1.0) as u8;
        let t = court::corner(m, &coat, at, half, floors, &doors);
        m.lod = was_lod;
        top = max(top, t);
    }
    m.plain = false;
    m.place(0.0, 0.0, 0.0, 0.0);

    // -------------------------------------------------------- the summit
    let sz = plat + rock.step * 0.4;
    match p[SUMMIT] {
        0 => {
            let s = shape(wide * 0.3, 4, 0);
            m.place(r * 0.22 - s.xq1 * 0.5, 0.0, sz, PI / 2.0);
            let q: Vec<usize> = vec![0, 0, 1, 1, 0, 2, 0, 0, 4, 0, 1, 0, 3];
            let t = minster(m, &k, &s, &q, false, rng);
            m.place(0.0, 0.0, 0.0, 0.0);
            top = max(top, sz + t);
        }
        3 => {
            let t = dread_tower(m, &k, 1, 2, true, r * 0.22, 0.0, sz - 8.0, wide * 0.38, wide * 0.05, lit, rng);
            top = max(top, t);
        }
        _ => {
            let t = dread_tower(m, &k, if p[SUMMIT] == 1 { 4 } else { 5 }, p[DCROWN], p[SUMMIT] != 2, r * 0.22, 0.0, sz - 8.0, wide * (if p[SUMMIT] == 1 { 0.3 } else { 0.2 }), wide * 0.065, lit, rng);
            top = max(top, t);
        }
    }

    // ------------------------------------------------ gate, road and spans
    let gate_a = p2(-r * 0.62, -r * 0.5);
    let gz = rock.high(gate_a.x, gate_a.y);
    let gl = along(p2(gate_a.x - wide * 0.05, gate_a.y), p2(gate_a.x + wide * 0.05, gate_a.y));
    let was = m.tint;
    m.tint = tint;
    m.el(Kind::Wall, "gatehouse");
    m.block(stone, &gl, -wide * 0.02, gl.l + wide * 0.02, -wide * 0.03, wide * 0.03, gz - 8.0, gz + wide * 0.11);
    m.block(Mat::Section, &gl, gl.l * 0.3, gl.l * 0.7, -wide * 0.035, wide * 0.035, gz, gz + wide * 0.05);
    m.tint = was;
    iron_gate(m, &k, &gl, gl.l / 2.0, gl.l * 0.4, gz, wide * 0.05, 1.0);
    machicolation(m, &k, gl.flat(0.0, wide * 0.03), gl.flat(gl.l, wide * 0.03), gz + wide * 0.11, 1.4, 2.0);
    for u in [-wide * 0.02, gl.l + wide * 0.02] {
        let q = gl.flat(u, 0.0);
        let t = dread_tower(m, &k, p[DTOWER], p[DCROWN], p[DTOWER] != 3, q.x, q.y, gz - 9.0, wide * 0.16, wide * 0.027, lit, rng);
        top = max(top, t);
    }
    // Bridges over the chasm, from terrace to terrace.
    if p[SPAN] != 4 && rock.chasm > 0.0 {
        for i in 0..3 {
            let x = lerp(-r * 0.55, r * 0.55, (i as f64 + 0.5) / 3.0);
            let w = rock.chasm * 1.5;
            let a = p2(x, -w);
            let b = p2(x, w);
            let z = max(rock.high(a.x, a.y), rock.high(b.x, b.y)) + 1.0;
            if p[SPAN] == 0 {
                chained_bridge(m, &k, a, b, z, max(3.0, wide * 0.035), max(4.0, wide * 0.05));
            } else {
                // An arch, with the same spiked rail over it.
                let l = along(a, b);
                let was = m.tint;
                m.tint = tint;
                m.el(Kind::Bridge, "arched bridge");
                let n = if m.lod == 0 { 16 } else { 7 };
                let ww = max(3.0, wide * 0.035);
                for q in 0..n {
                    let (t0, t1) = (q as f64 / n as f64, (q + 1) as f64 / n as f64);
                    let arc = |t: f64| -> f64 {
                        let s = t * 2.0 - 1.0;
                        z - l.l * 0.4 * (1.0 - root(max(0.0, 1.0 - s * s)))
                    };
                    m.hexa(stone, [
                        l.at(l.l * t0, ww / 2.0, arc(t0) - 2.0), l.at(l.l * t1, ww / 2.0, arc(t1) - 2.0), l.at(l.l * t1, -ww / 2.0, arc(t1) - 2.0), l.at(l.l * t0, -ww / 2.0, arc(t0) - 2.0),
                        l.at(l.l * t0, ww / 2.0, z), l.at(l.l * t1, ww / 2.0, z), l.at(l.l * t1, -ww / 2.0, z), l.at(l.l * t0, -ww / 2.0, z),
                    ]);
                }
                m.tint = was;
                spiked_parapet(m, &k, l.flat(0.0, ww / 2.0), l.flat(l.l, ww / 2.0), z, 1.2, 0.3, true);
                spiked_parapet(m, &k, l.flat(l.l, -ww / 2.0), l.flat(0.0, -ww / 2.0), z, 1.2, 0.3, true);
            }
        }
    }
    // The road up to the gate.
    m.el(Kind::Road, "road");
    let was = m.tint;
    m.tint = -50;
    let legs = if p[ROAD] == 0 { 5 } else { 1 };
    for i in 0..legs {
        let t0 = i as f64 / legs as f64;
        let t1 = (i + 1) as f64 / legs as f64;
        let swing = if p[ROAD] == 0 { if i % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
        let a = p2(lerp(-r * 1.4, gate_a.x, t0), lerp(-r * 1.1, gate_a.y, t0) + swing * r * 0.2);
        let b = p2(lerp(-r * 1.4, gate_a.x, t1), lerp(-r * 1.1, gate_a.y, t1) - swing * r * 0.2);
        let l = along(a, b);
        let (za, zb) = (rock.high(a.x, a.y), rock.high(b.x, b.y));
        m.hexa(Mat::Paving, [
            l.at(0.0, 3.0, za - 3.0), l.at(l.l, 3.0, zb - 3.0), l.at(l.l, -3.0, zb - 3.0), l.at(0.0, -3.0, za - 3.0),
            l.at(0.0, 3.0, za + 0.2), l.at(l.l, 3.0, zb + 0.2), l.at(l.l, -3.0, zb + 0.2), l.at(0.0, -3.0, za + 0.2),
        ]);
    }
    m.tint = was;
    m.focus = Some([-reach * 0.7, -reach * 0.7, -r * 0.6, reach * 0.7, reach * 0.7, top]);
    m.fact("Towers", format!("{}", tiers * faces + 3));
    top
}
