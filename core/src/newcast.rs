//! The castle built now. It keeps what a castle is for — a keep, a ward, a
//! moat, towers, a narrow way in over a bridge, and walls that give little
//! away — and says it in board-marked concrete, black steel and glass. The
//! rooms are planned, not decoration: a corridor down the middle, rooms to
//! each side with a window sized to their floor, a core, and a stair at each
//! end, all measured against the same rules as the rest of the engine.

use crate::gothic::{chained_bridge, spiked_parapet, Kit};
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, way};

const PLANS: &[Move] = &[
    ("slab-keep", "One long slab", 0), ("court-keep", "A keep round a court", 1), ("bar-keep", "Two bars with a joint", 1),
    ("cross-keep", "A cross on plan", 1), ("stack-keep", "Stacked and shifted boxes", 2), ("prow-keep", "A keep with a prow", 2),
];
const WARDS: &[Move] = &[
    ("glass-ward", "A ward under glass", 1), ("lawn-ward", "A mown ward", 0), ("gravel-ward", "Gravel and stone", 0),
    ("terrace-ward", "Stepped terraces", 1), ("pine-ward", "Pines in the ward", 0),
];
const MOATS: &[Move] = &[
    ("still-moat", "Still water all round", 1), ("running-moat", "Water that runs through", 1), ("dry-moat", "A dry cut", 0),
    ("reflect-pool", "A sheet of water on one side", 1), ("no-moat", "No moat", 0),
];
const PYLONS: &[Move] = &[
    ("black-pylons", "Black steel pylons", 1), ("glass-towers", "Towers of glass", 1), ("concrete-drums", "Concrete drums", 1),
    ("steel-masts", "Masts and stays", 2), ("no-new-towers", "No towers", 0),
];
const SKINS: &[Move] = &[
    ("board-concrete", "Board-marked concrete", 0), ("fair-concrete", "Fair-faced concrete", 0), ("black-steel-skin", "Black steel plate", 1),
    ("bronze-mesh", "Bronze mesh", 1), ("stone-cladding", "Stone slabs", 0), ("charred-timber", "Charred timber", 1),
];
const SLITS: &[Move] = &[
    ("vertical-slits", "Tall narrow slits", 0), ("horizontal-slits", "Long low slots", 0), ("random-slits", "Slits scattered", 1),
    ("grid-slits", "A strict grid", 0), ("corner-glass", "Glass turning the corner", 1),
];
const BRIDGES: &[Move] = &[
    ("steel-bridge", "A steel plate bridge", 0), ("concrete-bridge", "A concrete bridge", 0), ("glass-bridge", "A bridge of glass", 1),
    ("cable-bridge", "A bridge on cables", 1),
];
const ROOFS: &[Move] = &[
    ("roof-garden", "A garden on the roof", 1), ("flat-roof", "A plain roof", 0), ("folded-roof", "A folded roof", 1),
    ("pool-roof", "A pool on the roof", 1),
];
const NIGHTS: &[Move] = &[
    ("night-glass", "Night, with the glass alight", 2), ("moonlit-concrete", "Moonlight on concrete", 1), ("sea-fog", "Fog", 1),
    ("storm-glass", "A storm", 1), ("amber-dusk", "Dusk", 1), ("bright-day", "A clear day", 0),
];
const LAMPS: &[Move] = &[
    ("slot-lights", "Light from slots in the wall", 1), ("under-lights", "Light from under the floors", 1),
    ("grid-lights", "A grid of ceiling lights", 0), ("no-lights", "No lights", 0),
];
const CORES: &[Move] = &[
    ("atrium-core", "A core open to the sky", 1), ("stair-core", "A stair in the middle", 0), ("void-core", "A void through the keep", 1),
    ("solid-core", "A solid core", 0),
];
const SITES: &[Move] = &[
    ("fjord-site", "Above a fjord", 1), ("forest-site", "In a forest", 0), ("desert-site", "In open desert", 1),
    ("lake-site", "At a lake", 0), ("city-site", "In a city block", 0),
];
const FRAMES: &[Move] = &[
    ("deep-frames", "Deep reveals", 0), ("flush-frames", "Glass flush with the face", 1), ("shadow-gaps", "Shadow gaps", 1),
    ("reveal-frames", "Framed openings", 0),
];

pub const NEWCASTLE: Grammar = Grammar {
    id: "new-castle",
    name: "Modern castles",
    families: &[
        ("Keep", PLANS), ("Ward", WARDS), ("Moat", MOATS), ("Towers", PYLONS), ("Skin", SKINS), ("Openings", SLITS),
        ("Bridge", BRIDGES), ("Roof", ROOFS), ("Mood", NIGHTS), ("Lights", LAMPS), ("Core", CORES), ("Site", SITES),
        ("Frames", FRAMES),
    ],
};

const PLAN: usize = 0;
const WARD: usize = 1;
const MOAT: usize = 2;
const PYLON: usize = 3;
const SKIN: usize = 4;
const SLIT: usize = 5;
const BRIDGE: usize = 6;
const ROOF: usize = 7;
const NIGHT: usize = 8;
const LAMP: usize = 9;
const CORE: usize = 10;
const SITE: usize = 11;
const FRAME: usize = 12;

const RISE: f64 = 3.6;
const SLAB: f64 = 0.45;
const HALL: f64 = 2.6;

fn skins(i: usize) -> (Mat, Mat) {
    match i {
        0 => (Mat::Concrete, Mat::DarkMetal),
        1 => (Mat::Concrete, Mat::Steel),
        2 => (Mat::DarkMetal, Mat::DarkMetal),
        3 => (Mat::Bronze, Mat::DarkMetal),
        4 => (Mat::Granite, Mat::DarkMetal),
        _ => (Mat::DarkTimber, Mat::DarkMetal),
    }
}

/// What each room of a modern keep is and how much floor it wants.
const ROOMS: [(&str, f64, f64, bool); 14] = [
    ("great room", 2.0, 1.39, true),
    ("library", 1.4, 9.29, true),
    ("dining room", 1.2, 1.39, true),
    ("kitchen", 1.2, 18.58, true),
    ("study", 1.0, 18.58, true),
    ("gallery", 1.6, 4.65, true),
    ("bedroom", 1.2, 18.58, true),
    ("bedroom", 1.2, 18.58, true),
    ("bathroom", 0.7, 0.0, false),
    ("dressing room", 0.8, 0.0, false),
    ("gym", 1.2, 4.65, true),
    ("pool", 1.6, 4.65, true),
    ("plant room", 0.8, 0.0, false),
    ("store", 0.7, 0.0, false),
];

/// How many bays of rooms fit down one side, from the length left between
/// the two stair towers and how deep a room wants to be.
fn bays_of(w: f64, d: f64, shaft: f64) -> usize {
    let run = w - shaft * 2.0;
    max(3.0, (run / (d * 0.44)).floor()) as usize
}

/// One storey of the keep: a corridor down the middle, a stair at each end,
/// a core, and rooms to each side with a window sized to their floor.
fn storey(m: &mut Model, k: &Kit, wall: Mat, glass: Mat, w: f64, d: f64, f: usize, z: f64, p: &Vec<usize>, start: usize, rng: &mut Rng) -> usize {
    let (x0, x1) = (-w / 2.0, w / 2.0);
    let (y0, y1) = (-d / 2.0, d / 2.0);
    // The stair towers take the two ends, the whole depth of the keep; the
    // corridor runs between them.
    let shaft = 2.9;
    let clear = RISE - SLAB;
    m.storey = f as i32;
    m.storeys.push(Storey { level: z, height: RISE });
    m.el(Kind::Slab, "floor slab");
    let mut holes: Vec<[f64; 4]> = Vec::new();
    if f > 0 {
        holes.push([x0 + 0.05, y0 + 0.05, x0 + shaft, y1 - 0.05]);
        holes.push([x1 - shaft, y0 + 0.05, x1 - 0.05, y1 - 0.05]);
    }
    // A core open through the floors, over the middle of the corridor.
    let core = bays_of(w, d, shaft) / 2;
    if f > 0 && (p[CORE] == 0 || p[CORE] == 2) {
        let run = (x1 - shaft) - (x0 + shaft);
        let step = run / bays_of(w, d, shaft) as f64;
        let a = x0 + shaft + step * core as f64;
        holes.push([a + 0.2, -HALL / 2.0, a + step - 0.2, HALL / 2.0]);
    }
    deck(m, Mat::Concrete, [x0, y0, x1, y1], z - SLAB, z - 0.03, &holes);
    deck(m, if f == 0 { Mat::FloorStone } else { Mat::FloorWood }, [x0, y0, x1, y1], z - 0.03, z, &holes);
    let hall = m.space("corridor", x0 + shaft, -HALL / 2.0, x1 - shaft, HALL / 2.0, clear, 0.0, false);
    m.check("corridor.width", HALL, 1.118, false);
    m.check("exit.deadend", 1.2, 6.096, true);
    // A stair at each end: the two ways out that every storey needs.
    for (i, sx) in [x0, x1 - shaft].iter().enumerate() {
        let sx = *sx;
        let s = m.space(if i == 0 { "west stair" } else { "east stair" }, sx + 0.1, y0 + 0.1, sx + shaft - 0.1, y1 - 0.1, clear, 0.0, false);
        m.spaces[s].exit = true;
        way(m, hall, s, if i == 0 { sx + shaft } else { sx }, 0.0, 1.2);
        m.exit_stair(sx + 0.2, y0 + 0.3, z, RISE, 1.2, f > 0);
    }
    // Rooms along both sides, as many as the length gives.
    let run = (x1 - shaft) - (x0 + shaft);
    let bays = bays_of(w, d, shaft);
    let step = run / bays as f64;
    let mut at = start;
    for side in [-1.0, 1.0] {
        for i in 0..bays {
            let a = x0 + shaft + step * i as f64;
            let b = a + step;
            if side > 0.0 && i == core {
                // The lift and the plant shaft take this bay; its face is
                // blank, which is what a keep wants anyway.
                m.lift(a + (step - 2.33) / 2.0, HALL / 2.0, z, RISE, false, f == 0);
                m.el(Kind::Wall, "core wall");
                let was = m.tint;
                m.tint = k.tint;
                m.cube(wall, a, y1 - 0.45, z, b, y1, z + RISE);
                m.tint = was;
                continue;
            }
            let (name, want, load, hab) = ROOMS[at % ROOMS.len()];
            at += 1;
            let _ = want;
            let (ry0, ry1) = if side < 0.0 { (y0, -HALL / 2.0) } else { (HALL / 2.0, y1) };
            let id = m.space(name, a + 0.1, ry0 + 0.1, b - 0.1, ry1 - 0.1, clear, load, hab);
            let area = m.spaces[id].area;
            way(m, hall, id, (a + b) / 2.0, side * HALL / 2.0, 1.0);
            // The window: as much glass as the floor behind it asks for.
            let need = if hab { area * 0.145 } else { area * 0.04 };
            let wall_line = if side < 0.0 { along(p2(b, y0), p2(a, y0)) } else { along(p2(a, y1), p2(b, y1)) };
            let (a2, b2) = if side < 0.0 { (p2(b, y0), p2(a, y0)) } else { (p2(a, y1), p2(b, y1)) };
            // Slits leave stone between them, and that stone is daylight the
            // room does not get, so the opening is widened by what they take.
            let keep = if p[SLIT] == 2 { 0.86 * 0.91 } else if p[SLIT] == 0 { 0.86 } else { 1.0 };
            let gw = limit(need / (clear * 0.6 * keep), 0.5, step * 0.93);
            let gh = min(clear * 0.72, need / (gw * keep));
            let (sill, head) = match p[SLIT] {
                1 => (clear * 0.42, clear * 0.42 + gh),
                _ => (clear * 0.14, clear * 0.14 + gh),
            };
            let cuts: Vec<Open> = if p[SLIT] == 0 || p[SLIT] == 2 {
                // Tall slits: the glass is cut into several of them.
                let n = max(1.0, (gw / 0.7).floor()) as usize;
                let mut v = Vec::new();
                for j in 0..n {
                    // Scattered slits vary in width, never in place: an
                    // opening out of order would cut the wall to pieces.
                    let vary = if p[SLIT] == 2 { 0.82 + 0.18 * noise(a * 0.3, j as f64, 17) } else { 1.0 };
                    v.push(Open {
                        u: wall_line.l / 2.0 - gw / 2.0 + gw * (j as f64 + 0.5) / n as f64,
                        w: gw / n as f64 * 0.86 * vary, sill: clear * 0.1, head: clear * 0.86, top: Top::Flat,
                        fill: Fill::Window(1, 3),
                    });
                }
                v
            } else {
                vec![Open { u: wall_line.l / 2.0, w: gw, sill, head, top: Top::Flat, fill: Fill::Window(max(1.0, (gw / 1.4).floor()) as u8, 2) }]
            };
            let mut glazed = 0.0;
            for o in cuts.iter() {
                glazed += o.w * (o.head - o.sill) * 0.84;
            }
            m.sash = k.metal;
            m.wall(Kind::Wall, wall, a2, b2, z, RISE, 0.45, &cuts);
            m.spaces[id].glazing = glazed;
            // The reveal, which is what gives a thick wall its shadow.
            if m.lod == 0 && p[FRAME] != 1 {
                m.el(Kind::Ornament, "reveal");
                for o in cuts.iter() {
                    m.block(k.metal, &wall_line, o.u - o.w / 2.0 - 0.09, o.u + o.w / 2.0 + 0.09, 0.30, 0.40, z + o.sill - 0.09, z + o.head + 0.09);
                    m.block(k.stone, &wall_line, o.u - o.w / 2.0 - 0.30, o.u - o.w / 2.0 - 0.09, 0.0, 0.42, z + o.sill - 0.09, z + o.head + 0.09);
                    m.block(k.stone, &wall_line, o.u + o.w / 2.0 + 0.09, o.u + o.w / 2.0 + 0.30, 0.0, 0.42, z + o.sill - 0.09, z + o.head + 0.09);
                }
            }
            if m.lod == 0 && p[LAMP] == 0 {
                m.el(Kind::Ornament, "light slot");
                m.block(Mat::Lamp, &wall_line, 0.3, wall_line.l - 0.3, 0.2, 0.24, z + clear - 0.26, z + clear - 0.16);
            }
            let _ = glass;
        }
    }
    // The partitions between the rooms, and the corridor walls.
    m.el(Kind::Partition, "partition");
    for side in [-1.0, 1.0] {
        for i in 0..bays + 1 {
            let a = x0 + shaft + step * i as f64;
            m.cube(Mat::Partition, a - 0.06, if side < 0.0 { y0 } else { HALL / 2.0 }, z, a + 0.06, if side < 0.0 { -HALL / 2.0 } else { y1 }, z + RISE - SLAB);
        }
        for i in 0..bays {
            if side > 0.0 && i == core {
                continue;
            }
            let a = x0 + shaft + step * i as f64;
            let b = a + step;
            let y = side * HALL / 2.0;
            m.cube(Mat::Partition, a, y - 0.06, z, (a + b) / 2.0 - 0.6, y + 0.06, z + RISE - SLAB);
            m.cube(Mat::Partition, (a + b) / 2.0 + 0.6, y - 0.06, z, b, y + 0.06, z + RISE - SLAB);
            m.cube(Mat::Partition, (a + b) / 2.0 - 0.6, y - 0.06, z + 2.25, (a + b) / 2.0 + 0.6, y + 0.06, z + RISE - SLAB);
        }
    }
    if m.lod == 0 && p[LAMP] == 2 {
        m.el(Kind::Ornament, "ceiling lights");
        for i in 0..bays * 2 {
            let x = lerp(x0 + shaft, x1 - shaft, (i as f64 + 0.5) / (bays * 2) as f64);
            m.cube(Mat::Lamp, x - 0.5, -0.2, z + RISE - SLAB - 0.08, x + 0.5, 0.2, z + RISE - SLAB - 0.02);
        }
    }
    let _ = rng;
    at
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let lock = NEWCASTLE.read(text);
    let p = NEWCASTLE.design(&lock, &|_: &Vec<usize>| 0.0, rng);
    NEWCASTLE.describe(m, &p);
    m.fact("Mood", ["red-moon", "moonlight", "mist", "storm", "dusk", "day"][p[NIGHT]].to_string());
    let (wall, metal) = skins(p[SKIN]);
    let tint: i8 = [-10, 0, -40, -18, -24, -30][p[SKIN]];
    let k = Kit { stone: wall, trim: wall, dark: Mat::DarkMetal, metal, glass: Mat::Glass, light: Mat::Lamp, tint, near: m.lod == 0 };
    let floors = limit(floors as f64, 1.0, 8.0) as usize;
    // The ward is the enclosure, not the plot: a castle's ward is tight
    // round its keep, or the keep stops reading as the thing that holds it.
    let ward = limit(wide * 0.56, 34.0, 112.0);
    // The plan decides the keep's proportion: a long thin slab, a deep block
    // round a court, a stack, or the wedge of a prow.
    let (long, fat) = match p[PLAN] {
        0 => (0.62, 0.34),
        1 => (0.48, 0.62),
        2 => (0.66, 0.4),
        3 => (0.5, 0.5),
        4 => (0.54, 0.44),
        _ => (0.6, 0.38),
    };
    // The keep fills most of its ward: that is what makes it a keep.
    let w = limit(ward * (long + 0.42), 24.0, 86.0);
    let d = limit(w * fat, 13.0, 26.0);
    let moat = ward * 0.5;
    let water = p[MOAT] != 2 && p[MOAT] != 4;

    // ------------------------------------------------------------- the site
    m.storey = 0;
    m.el(Kind::Terrain, "ground");
    let reach = ward * 2.2;
    let n = if m.lod == 0 { 70 } else { 30 };
    let was = m.tint;
    m.tint = match p[SITE] {
        2 => 30,
        4 => -30,
        _ => 0,
    };
    let base = match p[SITE] {
        1 => Mat::Grass,
        2 => Mat::Earth,
        4 => Mat::Asphalt,
        _ => Mat::Grass,
    };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let x = (i as f64 / n as f64 - 0.5) * reach * 2.0;
            let y = (j as f64 / n as f64 - 0.5) * reach * 2.0;
            let out = max(0.0, max(if x < 0.0 { -x } else { x }, if y < 0.0 { -y } else { y }) / moat - 1.0);
            let z = match p[SITE] {
                // A fjord: the land drops away to the north.
                0 => -smooth((y / moat - 1.0) * 0.7) * (46.0 + 30.0 * noise(x * 0.01, y * 0.01, 3)) + (noise(x * 0.04, y * 0.04, 1) - 0.5) * 2.0 * smooth(out),
                3 => -min(1.4, out * 2.4),
                _ => (noise(x * 0.02, y * 0.02, 2) - 0.5) * 5.0 * smooth(out * 0.8),
            };
            row.push(p3(x, y, min(z, -0.08)));
        }
        g.push(row);
    }
    m.grid(base, &g, false, 1);
    m.tint = was;
    if p[SITE] == 3 || p[SITE] == 0 {
        m.el(Kind::Terrain, "water");
        let z = if p[SITE] == 0 { -34.0 } else { -1.1 };
        m.quad(Mat::Water, p3(-reach, -reach, z), p3(reach, -reach, z), p3(reach, reach, z), p3(-reach, reach, z));
    }
    if (p[SITE] == 1 || p[WARD] == 4) && m.lod == 0 {
        let leaves = m.leaves;
        m.leaves = 0;
        for _ in 0..if p[SITE] == 1 { 150 } else { 30 } {
            let (x, y) = (rng.range(-reach * 0.8, reach * 0.8), rng.range(-reach * 0.8, reach * 0.8));
            // The ground round a castle is cleared: that is half of what a
            // castle is for, and trees in the moat would hide the whole of it.
            let open = ward * 1.55;
            let inside = (if x < 0.0 { -x } else { x }) < open && (if y < 0.0 { -y } else { y }) < open;
            let in_ward = (if x < 0.0 { -x } else { x }) < moat - 4.0 && (if y < 0.0 { -y } else { y }) < moat - 4.0;
            let clear = (if x < 0.0 { -x } else { x }) > w * 0.7 || (if y < 0.0 { -y } else { y }) > d * 0.9;
            if (p[SITE] == 1 && !inside) || (p[WARD] == 4 && in_ward && clear) {
                m.tree(x, y, -0.1, rng.range(9.0, 22.0), 1, rng);
            }
        }
        m.leaves = leaves;
    }

    // ------------------------------------------------------- moat and ward
    let lip = moat;
    let cut = ward * 0.115;
    let inner = lip - cut;
    // The ward is not a square. Its corners are cut away, so the wall turns
    // eight times and the towers stand on the turns, where they can see
    // along two faces at once.
    let chamfer = inner * 0.3;
    let edge = |r: f64, ch: f64| -> Vec<V2> {
        vec![
            p2(r, -r + ch), p2(r, r - ch), p2(r - ch, r), p2(-r + ch, r),
            p2(-r, r - ch), p2(-r, -r + ch), p2(-r + ch, -r), p2(r - ch, -r),
        ]
    };
    let face = edge(inner, chamfer);
    let brink = edge(lip, chamfer + cut);
    let bed = edge(lip - cut * 2.0, chamfer);
    let deep = -ward * 0.085 - 2.6;
    if p[MOAT] != 4 {
        // A cut with sides that fall away, not a channel dropped on the lawn.
        m.el(Kind::Terrain, "moat");
        let was = m.tint;
        m.tint = -36;
        let n = face.len();
        for i in 0..n {
            let j = (i + 1) % n;
            // Only one side of the ward holds water when the word asks it.
            let only = p[MOAT] == 3 && !(i == 6 || i == 7);
            if only {
                continue;
            }
            // The outer bank, falling from the land to the bed.
            m.quad(Mat::Earth, p3(brink[i].x, brink[i].y, -0.04), p3(brink[j].x, brink[j].y, -0.04), p3(bed[j].x, bed[j].y, deep), p3(bed[i].x, bed[i].y, deep));
            // The inner face, which is the foot of the wall and is built.
            m.quad(Mat::Concrete, p3(bed[i].x, bed[i].y, deep), p3(bed[j].x, bed[j].y, deep), p3(face[j].x, face[j].y, 0.06), p3(face[i].x, face[i].y, 0.06));
            if water {
                m.el(Kind::Terrain, "moat water");
                let wl = deep * 0.26;
                let g = lerp(1.0, 0.0, 0.0);
                let _ = g;
                m.quad(Mat::Water, p3(bed[i].x * 1.12, bed[i].y * 1.12, wl), p3(bed[j].x * 1.12, bed[j].y * 1.12, wl), p3(bed[j].x, bed[j].y, wl), p3(bed[i].x, bed[i].y, wl));
                m.quad(Mat::Water, p3(bed[i].x, bed[i].y, wl), p3(bed[j].x, bed[j].y, wl), p3(face[j].x * 0.995, face[j].y * 0.995, wl), p3(face[i].x * 0.995, face[i].y * 0.995, wl));
                m.el(Kind::Terrain, "moat");
            }
        }
        m.tint = was;
    }
    m.el(Kind::Road, "ward");
    let was = m.tint;
    m.tint = if p[WARD] == 2 { -18 } else { 0 };
    let surface = match p[WARD] {
        1 => Mat::Grass,
        2 => Mat::Granite,
        4 => Mat::Grass,
        _ => Mat::Paving,
    };
    m.cap(surface, &face, 0.06, true);
    if p[WARD] == 3 {
        for i in 1..4 {
            let q = 1.0 - i as f64 * 0.19;
            let mut step: Vec<V2> = Vec::new();
            for v in face.iter() {
                step.push(p2(v.x * q, v.y * q));
            }
            m.cap(Mat::Concrete, &step, 0.06 + i as f64 * 0.35, true);
            for t in 0..step.len() {
                let (a, b) = (step[t], step[(t + 1) % step.len()]);
                let l = along(a, b);
                m.block(Mat::Concrete, &l, 0.0, l.l, -0.1, 0.1, 0.06, 0.06 + i as f64 * 0.35);
            }
        }
    }
    m.tint = was;

    // ------------------------------------------------------ the curtain wall
    // It is thick, it leans back on its own foot, and a walk runs along the
    // top of it behind a parapet: the three things that make a wall a wall.
    // A curtain wall is read against the keep behind it: between a third and
    // a half of its height, never more, or the keep stops being the keep.
    let wh = limit(min(ward * 0.12, floors as f64 * RISE * 0.38), 5.0, 13.0);
    let wt = limit(ward * 0.016, 0.9, 1.7);
    let batter = wh * 0.22;
    let gate_face = 6;
    {
        let was = m.tint;
        m.tint = tint;
        let n = face.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let l = along(face[i], face[j]);
            if l.l < 2.0 {
                continue;
            }
            // The gate takes the middle out of the face it stands on.
            let hole = if i == gate_face { 3.1 } else { 0.0 };
            for (u0, u1) in [(0.0, l.l / 2.0 - hole), (l.l / 2.0 + hole, l.l)] {
                if u1 - u0 < 0.3 {
                    continue;
                }
                m.el(Kind::Wall, "curtain wall");
                // The battered foot: wider at the ground, leaning in.
                m.hexa(wall, [
                    l.at(u0, -wt / 2.0 - batter, -0.3), l.at(u1, -wt / 2.0 - batter, -0.3), l.at(u1, wt / 2.0, -0.3), l.at(u0, wt / 2.0, -0.3),
                    l.at(u0, -wt / 2.0, wh * 0.42), l.at(u1, -wt / 2.0, wh * 0.42), l.at(u1, wt / 2.0, wh * 0.42), l.at(u0, wt / 2.0, wh * 0.42),
                ]);
                m.block(wall, &l, u0, u1, -wt / 2.0, wt / 2.0, wh * 0.42, wh);
                if m.lod == 0 {
                    // A shadow gap under the walk, and a slot of light in it.
                    m.el(Kind::Ornament, "wall slot");
                    m.block(Mat::DarkMetal, &l, u0 + 0.1, u1 - 0.1, -wt / 2.0 - 0.06, -wt / 2.0 + 0.02, wh - 1.05, wh - 0.78);
                    let slots = max(1.0, ((u1 - u0) / 5.4).floor()) as usize;
                    for s in 0..slots {
                        let u = lerp(u0, u1, (s as f64 + 0.5) / slots as f64);
                        m.block(Mat::Glass, &l, u - 0.11, u + 0.11, -wt / 2.0 - 0.04, wt / 2.0 + 0.04, wh * 0.5, wh - 1.5);
                    }
                }
                // The walk itself, and what a person on it holds on to.
                m.el(Kind::Slab, "wall walk");
                m.block(Mat::Concrete, &l, u0, u1, -wt / 2.0 - 0.18, wt * 1.5, wh, wh + 0.22);
            }
        }
        m.el(Kind::Railing, "parapet");
        m.check("guard.height", 1.25, 1.067, false);
        for i in 0..n {
            let j = (i + 1) % n;
            let l = along(face[i], face[j]);
            if l.l < 2.0 {
                continue;
            }
            m.block(wall, &l, 0.0, l.l, -wt / 2.0 - 0.18, -wt / 2.0 + 0.1, wh + 0.22, wh + 1.3);
            m.rail(Mat::DarkMetal, p2(face[j].x * 0.93, face[j].y * 0.93), p2(face[i].x * 0.93, face[i].y * 0.93), wh + 0.22, 1.25, 1.6);
        }
        m.tint = was;
    }

    // ------------------------------------------------------------ the keep
    let lift = if p[WARD] == 3 { 1.11 } else { 0.06 };
    let mut at = 0;
    for f in 0..floors {
        at = storey(m, &k, wall, Mat::Glass, w, d, f, lift + f as f64 * RISE, &p, at, rng);
    }
    let top = lift + floors as f64 * RISE;
    // The two short ends, which are blank: that is the castle idea.
    let was = m.tint;
    m.tint = tint;
    m.el(Kind::Wall, "end wall");
    for sx in [-1.0, 1.0] {
        let x = sx * w / 2.0;
        m.cube(wall, x - 0.45, -d / 2.0, lift, x + 0.45, d / 2.0, top);
        // A slot of glass up the end: the only thing the blank face gives.
        if p[SLIT] == 4 {
            m.cube(Mat::Glass, x - 0.5, -d / 2.0 + 0.6, lift + 0.4, x + 0.5, -d / 2.0 + 2.0, top - 0.4);
        }
    }
    // A prow: a wedge of wall cutting out past the west end.
    if p[PLAN] == 5 {
        let nose = p3(-w / 2.0 - d * 0.36, 0.0, lift);
        for sy in [-1.0, 1.0] {
            m.tri(wall, p3(-w / 2.0, sy * d / 2.0, lift), nose, p3(-w / 2.0, sy * d / 2.0, top));
            m.tri(wall, nose, p3(-w / 2.0 - d * 0.36, 0.0, top), p3(-w / 2.0, sy * d / 2.0, top));
            m.tri(wall, p3(-w / 2.0, sy * d / 2.0, top), p3(-w / 2.0 - d * 0.36, 0.0, top), p3(-w / 2.0, 0.0, top));
        }
    }
    // Stacked boxes: a slab that oversails the one below it.
    if p[PLAN] == 4 && floors > 2 {
        for i in 2..floors {
            if i % 2 == 0 {
                m.cube(wall, -w / 2.0 - 1.8, -d / 2.0 - 0.45, lift + i as f64 * RISE, -w / 2.0 - 0.45, d / 2.0 + 0.45, lift + (i + 1) as f64 * RISE);
            } else {
                m.cube(wall, w / 2.0 + 0.45, -d / 2.0 - 0.45, lift + i as f64 * RISE, w / 2.0 + 1.8, d / 2.0 + 0.45, lift + (i + 1) as f64 * RISE);
            }
        }
    }
    m.tint = was;
    // The way in: a door from the ward into the corridor.
    m.el(Kind::Door, "entrance");
    let l = along(p2(-2.0, -d / 2.0 - 0.01), p2(2.0, -d / 2.0 - 0.01));
    m.block(Mat::DarkMetal, &l, 0.0, l.l, -0.06, 0.06, lift, lift + 2.7);
    m.block(Mat::Glass, &l, 0.15, l.l - 0.15, -0.02, 0.02, lift + 0.1, lift + 2.6);
    // A canopy over it, and steps up.
    m.el(Kind::Roof, "canopy");
    m.cube(Mat::Concrete, -3.4, -d / 2.0 - 4.2, lift + 2.95, 3.4, -d / 2.0, lift + 3.25);
    m.el(Kind::Stair, "entrance steps");
    m.steps(Mat::Concrete, -3.0, 3.0, -d / 2.0, 0.06, lift - 0.06, 0.34, max(1.0, ((lift - 0.06) / 0.17).floor()) as usize);
    // The corridor on the ground floor opens to the ward.
    let mut hall0 = 0;
    for i in 0..m.spaces.len() {
        if m.spaces[i].name == "corridor" && m.spaces[i].storey == 0 {
            hall0 = i;
        }
    }
    m.link(hall0, OUTSIDE, 0.0, -d / 2.0, 1.6);

    // ------------------------------------------------------------- the roof
    m.storey = floors as i32 - 1;
    m.el(Kind::Roof, "roof");
    let was = m.tint;
    m.tint = tint;
    m.cube(Mat::Concrete, -w / 2.0 - 0.45, -d / 2.0 - 0.45, top, w / 2.0 + 0.45, d / 2.0 + 0.45, top + 0.4);
    m.tint = was;
    match p[ROOF] {
        0 => {
            m.el(Kind::Terrain, "roof garden");
            m.cube(Mat::Grass, -w / 2.0 + 1.2, -d / 2.0 + 1.2, top + 0.4, w / 2.0 - 1.2, d / 2.0 - 1.2, top + 0.7);
            if m.lod == 0 {
                let leaves = m.leaves;
                m.leaves = 160;
                for i in 0..6 {
                    m.tree(lerp(-w / 2.0 + 3.0, w / 2.0 - 3.0, (i as f64 + 0.5) / 6.0), rng.range(-d * 0.3, d * 0.3), top + 0.7, rng.range(3.4, 5.4), 0, rng);
                }
                m.leaves = leaves;
            }
        }
        2 => {
            m.el(Kind::Roof, "folded roof");
            let n = 7;
            for i in 0..n {
                let a = lerp(-w / 2.0, w / 2.0, i as f64 / n as f64);
                let b = lerp(-w / 2.0, w / 2.0, (i + 1) as f64 / n as f64);
                let up = if i % 2 == 0 { 2.2 } else { 0.4 };
                let dn = if i % 2 == 0 { 0.4 } else { 2.2 };
                m.quad(Mat::DarkMetal, p3(a, -d / 2.0, top + 0.4 + up), p3(b, -d / 2.0, top + 0.4 + dn), p3(b, d / 2.0, top + 0.4 + dn), p3(a, d / 2.0, top + 0.4 + up));
            }
        }
        3 => {
            m.el(Kind::Terrain, "roof pool");
            m.cube(Mat::Granite, -w / 2.0 + 1.6, -d / 2.0 + 1.6, top + 0.4, w / 2.0 - 1.6, d / 2.0 - 1.6, top + 0.5);
            m.quad(Mat::Water, p3(-w / 2.0 + 1.8, -d / 2.0 + 1.8, top + 0.86), p3(w / 2.0 - 1.8, -d / 2.0 + 1.8, top + 0.86), p3(w / 2.0 - 1.8, d / 2.0 - 1.8, top + 0.86), p3(-w / 2.0 + 1.8, d / 2.0 - 1.8, top + 0.86));
        }
        _ => {}
    }
    m.rail(Mat::DarkMetal, p2(-w / 2.0, -d / 2.0), p2(w / 2.0, -d / 2.0), top + 0.4, 1.1, 1.3);
    m.rail(Mat::DarkMetal, p2(w / 2.0, d / 2.0), p2(-w / 2.0, d / 2.0), top + 0.4, 1.1, 1.3);

    // ---------------------------------------------------------- the towers
    let mut high = top + 2.0;
    if p[PYLON] != 4 {
        // One tower on each cut corner of the ward, standing in the wall and
        // not beside it. They are thick enough to hold a stair and a room,
        // they lean in as they rise, and no two are the same height.
        for q in 0..4 {
            let (va, vb) = (face[1 + q * 2], face[(2 + q * 2) % 8]);
            let mid = p2((va.x + vb.x) / 2.0, (va.y + vb.y) / 2.0);
            let far = root(mid.x * mid.x + mid.y * mid.y) + 0.001;
            let r = limit(ward * 0.075, 3.4, 9.0);
            let x = mid.x * (1.0 + r * 0.34 / far);
            let y = mid.y * (1.0 + r * 0.34 / far);
            // Round, five-sided, six-sided: the corner decides, so one castle
            // never has four of the same.
            let faces = match (p[PYLON], q % 3) {
                (2, 0) => if m.lod == 0 { 22 } else { 9 },
                (2, 1) => 6,
                (2, _) => 5,
                (_, 0) => if m.lod == 0 { 20 } else { 9 },
                (_, 1) => 7,
                (_, _) => 5,
            };
            // A corner tower that the keep looks down on is a buttress, not a
            // tower: it is held against the keep as well as against the wall.
            let th = max(wh * (1.5 + 0.42 * (q % 3) as f64) + ward * 0.07, top * (0.72 + 0.17 * (q % 3) as f64));
            let was = m.tint;
            m.tint = tint;
            m.el(Kind::Column, "corner tower");
            // The batter: wide at the water, drawn in at the top.
            let rb = r * 1.22;
            m.lathe(wall, x, y, &[
                (rb, max(deep, -9.0)), (rb, wh * 0.3), (r, wh * 0.82), (r * 0.94, th),
                (r * 1.1, th), (r * 1.1, th + 0.5), (r * 0.9, th + 0.5), (r * 0.9, 0.0),
            ], faces, 0.0, TAU, 2);
            if m.lod == 0 {
                // Deep slots up the tower, one to each storey, set in reveals.
                m.el(Kind::Window, "tower slot");
                let steps = max(2.0, (th / RISE).floor()) as usize;
                for i in 1..steps {
                    let a = (q as f64 * 0.7 + i as f64) * TAU / min(faces as f64, 8.0);
                    let z = i as f64 * RISE;
                    let rr = lerp(rb, r * 0.94, limit(z / th, 0.0, 1.0));
                    let (c, sn) = (cos(a), sin(a));
                    let l = along(p2(x + rr * c + 0.36 * sn, y + rr * sn - 0.36 * c), p2(x + rr * c - 0.36 * sn, y + rr * sn + 0.36 * c));
                    m.block(Mat::Glass, &l, 0.02, l.l - 0.02, -0.5, -0.34, z + 0.7, z + RISE - 1.1);
                    m.block(Mat::DarkMetal, &l, -0.12, l.l + 0.12, -0.56, 0.1, z + 0.5, z + 0.62);
                }
            }
            m.tint = was;
            if p[LAMP] == 1 {
                m.el(Kind::Ornament, "tower light");
                m.lathe(Mat::Lamp, x, y, &[(r * 1.12, th + 0.56), (r * 1.12, th + 0.8)], 8, 0.0, TAU, 0);
            }
            high = max(high, th + ward * 0.04);
        }
    }

    // ------------------------------------------------- the bridge and gate
    let gy = -lip - cut - ward * 0.1;
    m.el(Kind::Bridge, "bridge");
    let was = m.tint;
    m.tint = tint;
    match p[BRIDGE] {
        3 => {
            chained_bridge(m, &k, p2(0.0, gy), p2(0.0, -inner), 1.2, 3.4, 3.0);
        }
        2 => {
            m.cube(Mat::Steel, -2.0, gy, 0.6, 2.0, -inner, 0.8);
            m.cube(Mat::Glass, -1.9, gy, 0.8, 1.9, -inner, 0.92);
            m.rail(Mat::Glass, p2(-1.9, gy), p2(-1.9, -inner), 0.92, 1.1, 1.6);
            m.rail(Mat::Glass, p2(1.9, -inner), p2(1.9, gy), 0.92, 1.1, 1.6);
        }
        _ => {
            let mat = if p[BRIDGE] == 0 { Mat::DarkMetal } else { Mat::Concrete };
            m.cube(mat, -2.2, gy, 0.4, 2.2, -inner, 0.95);
            spiked_parapet(m, &k, p2(-2.2, gy), p2(-2.2, -inner), 0.95, 1.1, 0.16, false);
            spiked_parapet(m, &k, p2(2.2, -inner), p2(2.2, gy), 0.95, 1.1, 0.16, false);
        }
    }
    // The gatehouse sits in the wall, not in front of it: two masses with
    // the way between them and the wall walk carried over the top.
    m.el(Kind::Wall, "gatehouse");
    let gh = wh + ward * 0.055;
    for sx in [-1.0, 1.0] {
        let x = sx * 5.4;
        m.lathe(wall, x, -inner, &[
            (4.3, -2.0), (4.3, wh * 0.34), (3.5, wh * 0.9), (3.4, gh),
            (3.9, gh), (3.9, gh + 0.6), (3.2, gh + 0.6), (3.2, 0.0),
        ], if m.lod == 0 { 7 } else { 5 }, 0.0, TAU, 2);
        if m.lod == 0 {
            m.el(Kind::Window, "gate slot");
            for i in 1..3 {
                let z = wh * 0.3 + i as f64 * RISE;
                m.cube(Mat::Glass, x - 0.22, -inner - 3.6, z, x + 0.22, -inner - 3.3, z + 2.2);
            }
            m.el(Kind::Wall, "gatehouse");
        }
    }
    // The lintel over the way, and the walk across it.
    m.block(wall, &along(p2(-5.4, -inner), p2(5.4, -inner)), -3.9, 14.7, -wt / 2.0 - 0.8, wt / 2.0 + 0.8, wh * 0.72, wh + 0.22);
    m.block(Mat::Concrete, &along(p2(-5.4, -inner), p2(5.4, -inner)), -3.9, 14.7, -wt / 2.0 - 0.8, wt * 1.5, wh + 0.22, wh + 0.46);
    // The slot through, with its jambs: the one narrow way in.
    m.el(Kind::Road, "gate way");
    m.cube(Mat::Granite, -3.1, -inner - 1.4, 0.0, 3.1, -inner + 1.4, 0.08);
    // The outer blade, which is all the castle shows to the road.
    m.el(Kind::Wall, "barbican");
    m.cube(wall, -ward * 0.15, gy - 0.9, -0.3, -3.3, gy + 0.9, ward * 0.085);
    m.cube(wall, 3.3, gy - 0.9, -0.3, ward * 0.15, gy + 0.9, ward * 0.085);
    m.cube(wall, -ward * 0.15, gy - 0.9, ward * 0.085 - 0.9, ward * 0.15, gy + 0.9, ward * 0.085);
    m.tint = was;
    high = max(high, gh + 1.0);
    if m.lod == 0 {
        m.el(Kind::Door, "gate leaf");
        for sx in [-1.0, 1.0] {
            m.cube(Mat::DarkMetal, sx * 0.08, gy - 0.1, 0.95, sx * 1.9, gy + 0.1, 3.4);
        }
    }
    // ------------------------------------------------------------ one idea
    // Every plan carries a single strong move above the roof line, because
    // what a castle is remembered by is its silhouette and nothing else.
    {
        let was = m.tint;
        m.tint = tint;
        let rise = RISE * (1.5 + 0.5 * (p[PLAN] % 3) as f64);
        match p[PLAN] {
            // A slab split by a seam of glass from the ground to above it.
            0 => {
                m.el(Kind::Wall, "split mass");
                for sx in [-1.0, 1.0] {
                    m.hexa(wall, [
                        p3(sx * 1.6, -d / 2.0 - 0.5, lift), p3(sx * (w * 0.3), -d / 2.0 - 0.5, lift), p3(sx * (w * 0.3), d / 2.0 + 0.5, lift), p3(sx * 1.6, d / 2.0 + 0.5, lift),
                        p3(sx * 2.4, -d / 2.0 * 0.86, top + rise), p3(sx * (w * 0.26), -d / 2.0 * 0.86, top + rise), p3(sx * (w * 0.26), d / 2.0 * 0.86, top + rise), p3(sx * 2.4, d / 2.0 * 0.86, top + rise),
                    ]);
                }
                m.el(Kind::CurtainWall, "seam");
                for sy in [-1.0, 1.0] {
                    m.cube(Mat::Glass, -1.5, sy * (d / 2.0 + 0.44), lift + 0.3, 1.5, sy * (d / 2.0 + 0.5), top + rise - 0.4);
                }
                high = max(high, top + rise);
            }
            // A drum that steps in as it rises, set against the long side.
            1 => {
                m.el(Kind::Column, "stepped drum");
                let dr = limit(d * 0.42, 3.4, 8.0);
                let dy = d / 2.0 + dr * 0.42;
                let mut prof: Vec<(f64, f64)> = Vec::new();
                let steps = 4;
                for i in 0..steps + 1 {
                    let t = i as f64 / steps as f64;
                    let q = dr * (1.0 - 0.26 * t);
                    prof.push((q, lerp(-1.0, top + rise, t)));
                    if i < steps {
                        prof.push((q, lerp(-1.0, top + rise, (i as f64 + 1.0) / steps as f64) - 0.4));
                        prof.push((q * 0.97, lerp(-1.0, top + rise, (i as f64 + 1.0) / steps as f64) - 0.4));
                    }
                }
                prof.push((dr * 0.72, top + rise));
                prof.push((dr * 0.72, -1.0));
                m.lathe(wall, -w * 0.22, dy, &prof, if m.lod == 0 { 20 } else { 9 }, 0.0, TAU, 2);
                high = max(high, top + rise);
            }
            // A wedge that leans out over the ward as it goes up.
            2 => {
                m.el(Kind::Wall, "leaning wedge");
                let lean = d * 0.5;
                m.hexa(wall, [
                    p3(-w * 0.34, -d / 2.0 - 0.5, top - RISE * 1.2), p3(w * 0.34, -d / 2.0 - 0.5, top - RISE * 1.2), p3(w * 0.34, d / 2.0 + 0.5, top - RISE * 1.2), p3(-w * 0.34, d / 2.0 + 0.5, top - RISE * 1.2),
                    p3(-w * 0.3, -d / 2.0 - 0.5 - lean, top + rise), p3(w * 0.3, -d / 2.0 - 0.5 - lean, top + rise), p3(w * 0.3, d / 2.0 + 0.2, top + rise), p3(-w * 0.3, d / 2.0 + 0.2, top + rise),
                ]);
                m.el(Kind::CurtainWall, "wedge glass");
                m.cube(Mat::Glass, -w * 0.29, -d / 2.0 - 0.52 - lean, top - RISE * 0.3, w * 0.29, -d / 2.0 - 0.44 - lean, top + rise - 0.5);
                high = max(high, top + rise);
            }
            // Two stone masses at the ends with a glass hall hung between.
            3 => {
                m.el(Kind::Wall, "end mass");
                for sx in [-1.0, 1.0] {
                    m.hexa(wall, [
                        p3(sx * (w * 0.5 - d * 0.52), -d / 2.0 - 0.5, lift), p3(sx * (w / 2.0 + 0.5), -d / 2.0 - 0.5, lift), p3(sx * (w / 2.0 + 0.5), d / 2.0 + 0.5, lift), p3(sx * (w * 0.5 - d * 0.52), d / 2.0 + 0.5, lift),
                        p3(sx * (w * 0.5 - d * 0.42), -d / 2.0 * 0.82, top + rise), p3(sx * (w / 2.0 + 0.1), -d / 2.0 * 0.82, top + rise), p3(sx * (w / 2.0 + 0.1), d / 2.0 * 0.82, top + rise), p3(sx * (w * 0.5 - d * 0.42), d / 2.0 * 0.82, top + rise),
                    ]);
                }
                m.el(Kind::CurtainWall, "hung hall");
                m.cube(Mat::Glass, -(w * 0.5 - d * 0.5), -d / 2.0 * 0.8, top + 0.6, w * 0.5 - d * 0.5, d / 2.0 * 0.8, top + rise - 0.9);
                m.el(Kind::Beam, "hung frame");
                for sy in [-1.0, 1.0] {
                    m.cube(Mat::DarkMetal, -(w * 0.5 - d * 0.5), sy * d / 2.0 * 0.8 - 0.1, top + rise - 0.9, w * 0.5 - d * 0.5, sy * d / 2.0 * 0.8 + 0.1, top + rise - 0.5);
                }
                high = max(high, top + rise);
            }
            // A crown drawn in on every side, so the stack ends in a point.
            4 => {
                m.el(Kind::Wall, "drawn crown");
                m.hexa(wall, [
                    p3(-w / 2.0 - 0.45, -d / 2.0 - 0.45, top), p3(w / 2.0 + 0.45, -d / 2.0 - 0.45, top), p3(w / 2.0 + 0.45, d / 2.0 + 0.45, top), p3(-w / 2.0 - 0.45, d / 2.0 + 0.45, top),
                    p3(-w * 0.2, -d * 0.2, top + rise), p3(w * 0.2, -d * 0.2, top + rise), p3(w * 0.2, d * 0.2, top + rise), p3(-w * 0.2, d * 0.2, top + rise),
                ]);
                high = max(high, top + rise);
            }
            // The prow carried up into a blade that cuts the sky.
            _ => {
                m.el(Kind::Wall, "prow blade");
                let nose = -w / 2.0 - d * 0.36;
                for sy in [-1.0, 1.0] {
                    m.tri(wall, p3(-w / 2.0 + d * 0.3, sy * d * 0.22, top), p3(nose, 0.0, top), p3(nose + d * 0.2, 0.0, top + rise));
                    m.tri(wall, p3(-w / 2.0 + d * 0.3, sy * d * 0.22, top), p3(nose + d * 0.2, 0.0, top + rise), p3(-w / 2.0 + d * 0.3, 0.0, top + rise * 0.5));
                }
                m.el(Kind::CurtainWall, "blade glass");
                m.cube(Mat::Glass, nose + d * 0.2, -0.06, top + 0.4, -w / 2.0 + d * 0.3, 0.06, top + rise - 0.4);
                high = max(high, top + rise);
            }
        }
        m.tint = was;
    }

    // ------------------------------------------------- the glass great hall
    // A castle's hall was the one room it showed off. Here it is all glass
    // between stone piers, leaning out of the keep's long side into the ward.
    {
        let hy0 = d / 2.0 + 0.45;
        let hy1 = min(inner - 3.0, hy0 + limit(d * 0.72, 9.0, 17.0));
        if hy1 > hy0 + 6.0 {
            let hw = w * 0.52;
            let hh = RISE * 1.86;
            m.storey = 0;
            let hall = m.space("great hall", -hw / 2.0 + 0.3, hy0 + 0.3, hw / 2.0 - 0.3, hy1 - 0.3, hh - 0.4, 4.65, true);
            let was = m.tint;
            m.tint = tint;
            m.el(Kind::Column, "hall pier");
            // Stone piers, and a long light between every two of them.
            let bays = max(3.0, (hw / 5.6).floor()) as usize;
            let mut glass = 0.0;
            for side in [-1.0, 1.0] {
                for i in 0..bays + 1 {
                    let x = lerp(-hw / 2.0, hw / 2.0, i as f64 / bays as f64);
                    m.cube(wall, x - 0.42, side * (hy1 - hy0) / 2.0 + (hy0 + hy1) / 2.0 - 0.42, 0.06, x + 0.42, side * (hy1 - hy0) / 2.0 + (hy0 + hy1) / 2.0 + 0.42, hh);
                }
            }
            for i in 0..bays {
                let (a, b) = (lerp(-hw / 2.0, hw / 2.0, i as f64 / bays as f64) + 0.42, lerp(-hw / 2.0, hw / 2.0, (i + 1) as f64 / bays as f64) - 0.42);
                for y in [hy0, hy1] {
                    m.el(Kind::CurtainWall, "hall glass");
                    m.cube(Mat::Glass, a, y - 0.04, 0.3, b, y + 0.04, hh - 0.25);
                    glass += (b - a) * (hh - 0.55);
                }
            }
            // The end wall towards the ward, glass from floor to beam.
            m.el(Kind::CurtainWall, "hall glass");
            m.cube(Mat::Glass, hw / 2.0 - 0.04, hy0, 0.3, hw / 2.0 + 0.04, hy1, hh - 0.25);
            m.cube(Mat::Glass, -hw / 2.0 - 0.04, hy0, 0.3, -hw / 2.0 + 0.04, hy1, hh - 0.25);
            glass += 2.0 * (hy1 - hy0) * (hh - 0.55);
            m.el(Kind::Roof, "hall roof");
            m.cube(Mat::Concrete, -hw / 2.0 - 0.7, hy0 - 0.7, hh, hw / 2.0 + 0.7, hy1 + 0.7, hh + 0.42);
            m.el(Kind::Slab, "hall floor");
            m.cube(Mat::Granite, -hw / 2.0, hy0, -0.1, hw / 2.0, hy1, 0.06);
            m.tint = was;
            m.spaces[hall].glazing = glass * 0.8;
            m.link(hall, OUTSIDE, 0.0, hy1, 2.4);
            for i in 0..m.spaces.len() {
                if m.spaces[i].name == "corridor" && m.spaces[i].storey == 0 {
                    m.link(i, hall, 0.0, hy0, 2.2);
                }
            }
        }
    }
    let hold = lip + cut + ward * 0.16;
    m.focus = Some([-hold, -hold - ward * 0.22, deep, hold, hold, max(high, top + 4.0)]);
    m.fact("Keep", format!("{} by {} m, {} storeys", w as i64, d as i64, floors));
    max(high, top + 4.0)
}
