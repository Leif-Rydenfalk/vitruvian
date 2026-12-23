//! The castle built now, and grown rather than stacked.
//!
//! A castle is a set of rules: one mass that everything else is measured
//! against, lesser masses that watch the ground between them, a wall that
//! joins them in one unbroken line, water in a cut outside that line, and one
//! narrow way in. None of those rules says a castle is made of boxes. So the
//! keep and its stems are bodies out of `art.rs` — a pair of books of form
//! merged into one skin — and the wall and the moat are curves that follow
//! where the stems stand, not a square drawn round them.

use crate::art::{read as art_read, BLOOM, GLASS, LOBES, POINT, RIBS, TAPER};
use crate::bloom::{body, planned_tower};
use crate::gothic::{chained_bridge, spiked_parapet, Kit};
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// Which two books of form the castle is grown from. A castle wants weight
/// low and line high, so every pair joins something that carries with
/// something that draws.
const BOOKS: &[Move] = &[
    ("rose-castle", "Rose window and bone", 1), ("iron-castle", "Machine and whiplash", 1), ("shell-castle", "Nautilus and arabesque", 1),
    ("wave-castle", "Wave and speed", 2), ("star-castle", "Star and night sky", 1), ("coral-castle", "Coral and bone", 2),
    ("wire-castle", "Circuit and op-waves", 2), ("kiss-castle", "The kiss and the whiplash", 2),
];
const WARDS: &[Move] = &[
    ("glass-ward", "A ward under glass", 1), ("lawn-ward", "A mown ward", 0), ("gravel-ward", "Gravel and stone", 0),
    ("terrace-ward", "Stepped terraces", 1), ("pine-ward", "Pines in the ward", 0),
];
const MOATS: &[Move] = &[
    ("still-moat", "Still water all round", 0), ("running-moat", "Water that runs through", 1), ("dry-moat", "A dry cut", 0),
    ("reflect-pool", "A sheet of water on one side", 1), ("no-moat", "No moat", 1),
];
/// How many lesser stems stand round the keep, and how they are set out.
const STEMS: &[Move] = &[
    ("ring-stems", "Stems in an even ring", 0), ("pair-stems", "Stems set in pairs", 1), ("crowd-stems", "A crowd of stems", 1),
    ("few-stems", "Few and far apart", 0), ("tall-stems", "Tall stems, close in", 1),
];
/// What the wall between the stems does between one and the next.
const WALLS: &[Move] = &[
    ("lobed-wall", "A wall that bulges at each stem", 0), ("wave-wall", "A wall that waves between them", 1),
    ("oval-wall", "One long oval", 0), ("spiral-wall", "A wall that winds in on itself", 2),
    ("teardrop-wall", "A wall drawn out to a point", 1), ("kidney-wall", "A wall folded in on one side", 1),
];
const SKINS: &[Move] = &[
    ("board-concrete", "Board-marked concrete", 0), ("fair-concrete", "Fair-faced concrete", 0), ("black-steel-skin", "Black steel plate", 1),
    ("bronze-mesh", "Bronze mesh", 1), ("stone-cladding", "Stone slabs", 0), ("charred-timber", "Charred timber", 1),
];
const BRIDGES: &[Move] = &[
    ("steel-bridge", "A steel plate bridge", 0), ("concrete-bridge", "A concrete bridge", 0), ("glass-bridge", "A bridge of glass", 1),
    ("cable-bridge", "A bridge on cables", 1),
];
const NIGHTS: &[Move] = &[
    ("night-glass", "Night, with the glass alight", 2), ("moonlit-concrete", "Moonlight on concrete", 1), ("sea-fog", "Fog", 1),
    ("storm-glass", "A storm", 1), ("amber-dusk", "Dusk", 1), ("bright-day", "A clear day", 0),
];
const LAMPS: &[Move] = &[
    ("slot-lights", "Light from slots in the wall", 1), ("under-lights", "Light from under the floors", 1),
    ("grid-lights", "A grid of ceiling lights", 0), ("no-lights", "No lights", 0),
];
/// What crowns the keep. The books make a point of some kind; this says what
/// the point is made of and what stands at its foot.
const CROWNS: &[Move] = &[
    ("lantern-crown", "A lantern of light at the top", 0), ("spur-crown", "Spurs round the spire", 1),
    ("beacon-crown", "A beacon on the point", 1), ("bare-crown", "Nothing but the point", 0),
];
const SITES: &[Move] = &[
    ("fjord-site", "Above a fjord", 1), ("forest-site", "In a forest", 0), ("desert-site", "In open desert", 1),
    ("lake-site", "At a lake", 0), ("city-site", "In a city block", 0),
];

pub const NEWCASTLE: Grammar = Grammar {
    id: "new-castle",
    name: "Modern castles",
    families: &[
        ("Books", BOOKS), ("Ward", WARDS), ("Moat", MOATS), ("Stems", STEMS), ("Wall", WALLS),
        ("Skin", SKINS), ("Bridge", BRIDGES), ("Mood", NIGHTS), ("Lights", LAMPS), ("Crown", CROWNS), ("Site", SITES),
    ],
};

const BOOK: usize = 0;
const WARD: usize = 1;
const MOAT: usize = 2;
const STEM: usize = 3;
const WALLW: usize = 4;
const SKIN: usize = 5;
const BRIDGE: usize = 6;
const NIGHT: usize = 7;
const LAMP: usize = 8;
const CROWN: usize = 9;
const SITE: usize = 10;

const RISE: f64 = 3.6;

fn arctan(y: f64, x: f64) -> f64 {
    let a = angle(y, x);
    if a < 0.0 { a + TAU } else { a }
}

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

/// The two books each castle is grown from, and the way they are merged.
fn books(i: usize) -> (&'static str, &'static str) {
    match i {
        0 => ("rose-window*2,bones", "around"),
        1 => ("circuit,whiplash*2", "strands"),
        2 => ("nautilus*2,arabesque", "rise"),
        3 => ("great-wave,speed*2", "sides"),
        4 => ("arabesque*2,starry-night", "patches"),
        5 => ("coral,bones*2", "graft"),
        6 => ("circuit*2,op-waves", "together"),
        _ => ("kiss,whiplash*2", "sides"),
    }
}

/// Where the lesser stems stand, as angle and how far out in radii.
fn stand(p: &Vec<usize>, i: usize, n: usize) -> (f64, f64) {
    let t = i as f64 / n as f64;
    match p[STEM] {
        // Pairs: two close, then a gap, then two close.
        1 => (TAU * (t + 0.09 * if i % 2 == 0 { -1.0 } else { 1.0 }), 1.0),
        // A crowd, pushed in and out so they do not read as a fence.
        2 => (TAU * t, 0.88 + 0.26 * ((i % 3) as f64 / 2.0)),
        // Close in, which is what makes them read as one mass with the keep.
        4 => (TAU * t, 0.82),
        _ => (TAU * t, 1.0),
    }
}

/// The line of the curtain wall: a closed curve that passes outside every
/// stem. `t` runs from 0 to 1 once round.
fn curtain(p: &Vec<usize>, t: f64, n: usize, ring: f64, bulge: f64) -> V2 {
    let a = t * TAU;
    let lobe = cos(a * n as f64);
    let q = match p[WALLW] {
        // It bulges out where a stem stands and draws in between them.
        0 => ring * (1.0 + bulge * 0.5 * (lobe + 1.0)),
        // It waves across the stems instead of round them.
        1 => ring * (1.0 + bulge * 0.62 * sin(a * n as f64 + PI * 0.5)),
        // One long oval, which gives the castle a front and a flank.
        2 => ring * (1.0 + 0.26 * cos(a * 2.0)),
        // It winds in on itself, so the way in runs along the wall.
        3 => ring * (0.86 + 0.3 * t + bulge * 0.3 * lobe),
        // Drawn out to a point on one side, which is the prow of the castle.
        4 => ring * (0.84 + 0.42 * smooth(cos(a) * 0.5 + 0.5) + bulge * 0.22 * lobe),
        // Folded in on one flank, so the ward wraps round a court.
        _ => ring * (1.06 - 0.34 * smooth(cos(a + PI) * 0.6 + 0.5) + bulge * 0.26 * lobe),
    };
    p2(q * cos(a), q * sin(a))
}

/// One ring of the curtain, as a closed polygon.
fn curtain_ring(p: &Vec<usize>, n: usize, ring: f64, bulge: f64, steps: usize) -> Vec<V2> {
    let mut out: Vec<V2> = Vec::new();
    for i in 0..steps {
        out.push(curtain(p, i as f64 / steps as f64, n, ring, bulge));
    }
    out
}

/// A polygon grown outwards from the middle by `k`.
fn widened(poly: &Vec<V2>, k: f64) -> Vec<V2> {
    let mut out: Vec<V2> = Vec::new();
    for q in poly.iter() {
        out.push(p2(q.x * k, q.y * k));
    }
    out
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let lock = NEWCASTLE.read(text);
    let p = NEWCASTLE.design(&lock, &|_: &Vec<usize>| 0.0, rng);
    NEWCASTLE.describe(m, &p);
    m.fact("Mood", ["red-moon", "moonlight", "mist", "storm", "dusk", "day"][p[NIGHT]].to_string());
    let (wall, metal) = skins(p[SKIN]);
    let tint: i8 = [-10, 0, -40, -18, -24, -30][p[SKIN]];
    let k = Kit { stone: wall, trim: wall, dark: Mat::DarkMetal, metal, glass: Mat::Glass, light: Mat::Lamp, tint, near: m.lod == 0 };

    // ------------------------------------------------------------- the art
    let (parts, way) = books(p[BOOK]);
    let (mut art, verdicts) = art_read(parts, way, rng);
    // The books give the form; the castle gives the matter and the two rules
    // no castle breaks. A castle is cut stone with metal in it and glass set
    // deep, and it ends in a point, never in a flower: so the skin of every
    // layer is overruled, BLOOM is put down and POINT is put up, and the
    // shaft is told to draw in as it rises.
    for i in 0..art.layers.len() {
        let l = &mut art.layers[i];
        l.mats = if i % 2 == 0 { [wall, Mat::DarkMetal, Mat::Glass] } else { [Mat::Granite, metal, Mat::Glass] };
        l.v[BLOOM] = min(l.v[BLOOM], 0.22);
        l.v[POINT] = max(l.v[POINT], 0.62 + 0.12 * (i % 3) as f64);
        l.v[TAPER] = max(l.v[TAPER], 0.3);
        l.v[RIBS] = max(l.v[RIBS], 4.0);
    }
    let mut names: Vec<String> = Vec::new();
    for l in art.layers.iter() {
        names.push(l.name.clone());
    }
    m.fact("Grown from", names.join(" + "));
    m.merged = verdicts;

    // A keep of twelve to twenty storeys: tall enough that the stems round it
    // read as lesser, which is the whole of what a keep is.
    let storeys = limit(11.0 + floors as f64, 12.0, 20.0) as usize;
    let ward = limit(wide * 0.62, 70.0, 150.0);
    // The keep is a planned tower, and a planned tower of this many storeys
    // needs the width the engine gives one: narrower and its core, its stairs
    // and the walk to them stop working.
    let core = limit(ward * 0.46, 34.0, 56.0);

    // ------------------------------------------------------------- the site
    m.storey = 0;
    m.el(Kind::Terrain, "ground");
    let reach = ward * 2.0;
    let n = if m.lod == 0 { 64 } else { 28 };
    let was = m.tint;
    m.tint = match p[SITE] {
        2 => 30,
        4 => -30,
        _ => 0,
    };
    let base = match p[SITE] {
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
            let far = root(x * x + y * y);
            let out = max(0.0, far / (ward * 1.25) - 1.0);
            let z = match p[SITE] {
                0 => -smooth((y / ward - 1.2) * 0.7) * (46.0 + 30.0 * noise(x * 0.01, y * 0.01, 3)) + (noise(x * 0.04, y * 0.04, 1) - 0.5) * 2.0 * smooth(out),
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

    // ------------------------------------------------------------ the stems
    let count = match p[STEM] {
        2 => 8,
        3 => 5,
        4 => 7,
        _ => 6,
    };
    let ring = max(ward * 0.62, core * 0.92);
    // A stem whose own spire can reach the keep’s is not a lesser stem, and
    // the spire grows with the width, so the width is what has to be held.
    let srad = limit(ring * 0.2, 4.2, 8.6);
    let mut stems: Vec<(V2, f64, f64)> = Vec::new();
    for i in 0..count {
        let (a, out) = stand(&p, i, count);
        let q = ring * out;
        let at = p2(q * cos(a), q * sin(a));
        // No two the same height: a ring of equals is a fence, not a castle.
        let tall = 4.0 + 3.4 * ((i * 5) % 7) as f64 / 6.0 + if p[STEM] == 4 { 2.4 } else { 0.0 };
        let r = srad * (0.8 + 0.3 * ((i * 3) % 5) as f64 / 4.0);
        stems.push((at, r, tall));
    }

    // ------------------------------------------------------- moat and wall
    // The wall is a closed curve that passes outside every stem, and the cut
    // outside it follows the same curve, so the two read as one move.
    let bulge = 0.22;
    let steps = if m.lod == 0 { 96 } else { 40 };
    let line = curtain_ring(&p, count, ring + srad * 1.25, bulge, steps);
    let wh = limit(storeys as f64 * RISE * 0.16, 6.0, 13.0);
    let wt = limit(ward * 0.016, 0.9, 1.7);
    let deep = -ward * 0.09 - 2.6;
    // The way in is at the foot of the curve, on the face nearest the road.
    let gate_at = steps * 3 / 4;
    if p[MOAT] != 4 {
        m.el(Kind::Terrain, "moat");
        let was = m.tint;
        m.tint = -36;
        // The far bank is the ground itself, cut: it keeps the colour of the
        // site, or the castle ends up standing on a plate of bare earth.
        let bank = widened(&line, 1.14);
        let bed = widened(&line, 1.05);
        for i in 0..steps {
            let j = (i + 1) % steps;
            // Water on one side only when the word asks for it.
            if p[MOAT] == 3 && !(i > steps / 2 && i < steps * 7 / 8) {
                continue;
            }
            m.quad(base, p3(bank[i].x, bank[i].y, -0.04), p3(bank[j].x, bank[j].y, -0.04), p3(bed[j].x, bed[j].y, deep), p3(bed[i].x, bed[i].y, deep));
            m.quad(Mat::Concrete, p3(bed[i].x, bed[i].y, deep), p3(bed[j].x, bed[j].y, deep), p3(line[j].x, line[j].y, 0.06), p3(line[i].x, line[i].y, 0.06));
            if p[MOAT] != 2 {
                m.el(Kind::Terrain, "moat water");
                let wl = deep * 0.26;
                m.quad(Mat::Water, p3(bed[i].x * 1.085, bed[i].y * 1.085, wl), p3(bed[j].x * 1.085, bed[j].y * 1.085, wl), p3(bed[j].x, bed[j].y, wl), p3(bed[i].x, bed[i].y, wl));
                m.quad(Mat::Water, p3(bed[i].x, bed[i].y, wl), p3(bed[j].x, bed[j].y, wl), p3(line[j].x * 0.994, line[j].y * 0.994, wl), p3(line[i].x * 0.994, line[i].y * 0.994, wl));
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
    m.cap(surface, &line, 0.06, true);
    if p[WARD] == 3 {
        for i in 1..4 {
            let step = widened(&line, 1.0 - i as f64 * 0.17);
            m.cap(Mat::Concrete, &step, 0.06 + i as f64 * 0.38, true);
            for t in 0..steps {
                let l = along(step[t], step[(t + 1) % steps]);
                m.block(Mat::Concrete, &l, 0.0, l.l, -0.09, 0.09, 0.06, 0.06 + i as f64 * 0.38);
            }
        }
    }
    m.tint = was;
    {
        // The wall itself: battered, walked along the top, and bent at every
        // step, so there is not one straight run anywhere in it.
        let was = m.tint;
        m.tint = tint;
        let batter = wh * 0.24;
        for i in 0..steps {
            let j = (i + 1) % steps;
            let gap = i + 2 > gate_at && i < gate_at + 2;
            let l = along(line[i], line[j]);
            if l.l < 0.05 {
                continue;
            }
            if !gap {
                m.el(Kind::Wall, "curtain wall");
                m.hexa(wall, [
                    l.at(0.0, -wt / 2.0 - batter, -0.4), l.at(l.l, -wt / 2.0 - batter, -0.4), l.at(l.l, wt / 2.0, -0.4), l.at(0.0, wt / 2.0, -0.4),
                    l.at(0.0, -wt / 2.0, wh * 0.44), l.at(l.l, -wt / 2.0, wh * 0.44), l.at(l.l, wt / 2.0, wh * 0.44), l.at(0.0, wt / 2.0, wh * 0.44),
                ]);
                m.block(wall, &l, 0.0, l.l, -wt / 2.0, wt / 2.0, wh * 0.44, wh);
                if m.lod == 0 && i % 3 == 0 {
                    m.el(Kind::Window, "wall slot");
                    m.block(Mat::Glass, &l, l.l * 0.5 - 0.13, l.l * 0.5 + 0.13, -wt / 2.0 - 0.05, wt / 2.0 + 0.05, wh * 0.46, wh - 1.45);
                }
            }
            // The walk is carried over the gate as well as along the wall.
            m.el(Kind::Slab, "wall walk");
            m.block(Mat::Concrete, &l, 0.0, l.l, -wt / 2.0 - 0.2, wt * 1.6, wh, wh + 0.24);
            m.el(Kind::Wall, "parapet");
            m.block(wall, &l, 0.0, l.l, -wt / 2.0 - 0.2, -wt / 2.0 + 0.12, wh + 0.24, wh + 1.32);
        }
        m.el(Kind::Railing, "parapet rail");
        m.check("guard.height", 1.25, 1.067, false);
        for i in 0..steps {
            let j = (i + 1) % steps;
            m.rail(Mat::DarkMetal, p2(line[j].x * 0.955, line[j].y * 0.955), p2(line[i].x * 0.955, line[i].y * 0.955), wh + 0.24, 1.25, 1.7);
        }
        m.tint = was;
    }

    // ------------------------------------------------------------- the keep
    // A planned tower: real floors, a core, stairs and lifts, wearing the
    // merged skin. It stands a little back from the gate, as a keep does.
    let kx = ward * 0.06;
    m.place(kx, 0.0, 0.06, 0.0);
    let (high, kr) = planned_tower(m, art.clone(), core, storeys, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    let mut top = high;

    // The crown. The books bring the keep to a point; what stands at that
    // point is the one thing a castle is recognised by from miles off, so it
    // is a rule of the castle and not of the art.
    {
        let was = m.tint;
        m.tint = tint;
        // The books end the keep in a needle. Anything set on that needle has
        // to be the width of a needle, or it hangs in the air above the spire
        // instead of finishing it.
        let r = limit(kr * 0.07, 0.9, 2.2);
        match p[CROWN] {
            0 => {
                m.el(Kind::Ornament, "lantern");
                m.lathe(Mat::Glass, kx, 0.0, &[(r * 0.5, high - r * 5.0), (r, high - r * 3.6), (r, high - r * 1.0), (r * 0.3, high + r * 0.6)], if m.lod == 0 { 12 } else { 7 }, 0.0, TAU, 1);
                m.el(Kind::Ornament, "light in the lantern");
                m.lathe(Mat::Lamp, kx, 0.0, &[(r * 0.6, high - r * 3.4), (r * 0.6, high - r * 1.2)], 7, 0.0, TAU, 1);
                top = max(top, high + r * 0.6);
            }
            1 => {
                // Spurs: lesser points leaning off the great one, which is
                // what makes a spire read as tall from the ground.
                m.el(Kind::Ornament, "spurs");
                let n = if m.lod == 0 { 8 } else { 4 };
                for i in 0..n {
                    let a = i as f64 / n as f64 * TAU;
                    let (bx, by) = (kx + kr * 0.62 * cos(a), kr * 0.62 * sin(a));
                    let foot = high - kr * 1.15;
                    m.limb(metal, p3(bx, by, foot), p3(kx + r * cos(a), r * sin(a), high + kr * 0.12), r * 0.42, 0.06, 4);
                }
                top = max(top, high + kr * 0.12);
            }
            2 => {
                m.el(Kind::Ornament, "beacon");
                m.lathe(metal, kx, 0.0, &[(r * 0.3, high - r * 3.0), (r * 0.3, high + r * 0.6), (r * 1.1, high + r * 1.0), (r * 1.1, high + r * 1.3), (0.0, high + r * 2.8)], 7, 0.0, TAU, 1);
                m.el(Kind::Ornament, "fire");
                m.lathe(Mat::Lamp, kx, 0.0, &[(r * 0.85, high + r * 1.02), (r * 0.6, high + r * 2.2)], 7, 0.0, TAU, 1);
                top = max(top, high + r * 2.8);
            }
            _ => {}
        }
        m.tint = was;
    }

    // The lesser stems, out of the same art, each a different height, and
    // each one tied into the wall it stands on.
    for i in 0..count {
        let (at, r, tall) = stems[i];
        let h = RISE * (1.0 + 0.1 * (i % 3) as f64);
        let t = body(m, &art, at, r, tall as usize, h, if art.layers[0].v[GLASS] > 0.7 { 0.0 } else { 0.9 });
        top = max(top, t);
        if p[LAMP] == 1 && m.lod == 0 {
            m.el(Kind::Ornament, "stem light");
            m.lathe(Mat::Lamp, at.x, at.y, &[(r * 0.9, t + 0.3), (r * 0.9, t + 0.55)], 8, 0.0, TAU, 0);
        }
    }

    // --------------------------------------------- the hall between two stems
    // A castle's hall is the one room it shows. It is hung between the first
    // two stems, all glass between stone, and it is a real room with a floor,
    // a way out and the daylight its floor asks for.
    {
        let (a0, r0, _) = stems[0];
        let (a1, r1, _) = stems[1];
        let mid = p2((a0.x + a1.x) / 2.0, (a0.y + a1.y) / 2.0);
        let span = root((a1.x - a0.x) * (a1.x - a0.x) + (a1.y - a0.y) * (a1.y - a0.y));
        let clear = span - r0 - r1;
        if clear > 7.0 {
            let turn = arctan(a1.y - a0.y, a1.x - a0.x);
            let hw = clear * 0.5 - 0.4;
            let hd = limit(span * 0.3, 5.0, 11.0);
            let hh = RISE * 1.9;
            let was_frame = m.frame;
            m.place(mid.x, mid.y, 0.06, turn);
            m.storey = 0;
            let hall = m.space("great hall", -hw + 0.3, -hd / 2.0 + 0.3, hw - 0.3, hd / 2.0 - 0.3, hh - 0.4, 4.65, true);
            let was = m.tint;
            m.tint = tint;
            m.el(Kind::Slab, "hall floor");
            m.cube(Mat::Granite, -hw, -hd / 2.0, -0.12, hw, hd / 2.0, 0.06);
            // Piers of stone, and between every two of them a long light.
            let bays = max(3.0, (hw * 2.0 / 5.2).floor()) as usize;
            let mut glass = 0.0;
            m.el(Kind::Column, "hall pier");
            for side in [-1.0, 1.0] {
                for i in 0..bays + 1 {
                    let x = lerp(-hw, hw, i as f64 / bays as f64);
                    m.cube(wall, x - 0.4, side * hd / 2.0 - 0.4, 0.0, x + 0.4, side * hd / 2.0 + 0.4, hh);
                }
            }
            m.el(Kind::CurtainWall, "hall glass");
            for i in 0..bays {
                let (a, b) = (lerp(-hw, hw, i as f64 / bays as f64) + 0.4, lerp(-hw, hw, (i + 1) as f64 / bays as f64) - 0.4);
                for y in [-hd / 2.0, hd / 2.0] {
                    m.cube(Mat::Glass, a, y - 0.04, 0.26, b, y + 0.04, hh - 0.26);
                    glass += (b - a) * (hh - 0.52);
                }
            }
            m.el(Kind::Roof, "hall roof");
            // A roof that curves, because nothing here is flat.
            let ribs = if m.lod == 0 { 14 } else { 6 };
            for i in 0..ribs {
                let (u0, u1) = (lerp(-hw, hw, i as f64 / ribs as f64), lerp(-hw, hw, (i + 1) as f64 / ribs as f64));
                let lift = |u: f64| hh + 0.3 + hd * 0.17 * cos(PI * u / (hw * 1.6));
                m.quad(Mat::Glass, p3(u0, -hd / 2.0, hh + 0.1), p3(u1, -hd / 2.0, hh + 0.1), p3(u1, 0.0, lift(u1)), p3(u0, 0.0, lift(u0)));
                m.quad(Mat::Glass, p3(u0, 0.0, lift(u0)), p3(u1, 0.0, lift(u1)), p3(u1, hd / 2.0, hh + 0.1), p3(u0, hd / 2.0, hh + 0.1));
            }
            m.tint = was;
            m.spaces[hall].glazing = glass * 0.8;
            m.frame = was_frame;
            m.link(hall, OUTSIDE, mid.x, mid.y, 2.4);
            m.spaces[hall].exit = true;
            top = max(top, hh + hd * 0.2);
        }
    }

    // ------------------------------------------------- the bridge and gate
    // The gate is in the wall, and the bridge crosses the cut on the line the
    // wall itself takes, so the way in is bent like everything else.
    let at = line[gate_at];
    let far = root(at.x * at.x + at.y * at.y) + 0.001;
    let (ux, uy) = (at.x / far, at.y / far);
    let out = p2(at.x + ux * (far * 0.34 + 10.0), at.y + uy * (far * 0.34 + 10.0));
    m.el(Kind::Bridge, "bridge");
    let was = m.tint;
    m.tint = tint;
    let (bx, by) = (-uy, ux);
    match p[BRIDGE] {
        3 => {
            chained_bridge(m, &k, out, p2(at.x - ux * 1.5, at.y - uy * 1.5), 1.2, 3.4, 3.0);
        }
        2 => {
            for s in [-1.0, 1.0] {
                m.rail(Mat::Glass, p2(out.x + bx * s * 1.9, out.y + by * s * 1.9), p2(at.x + bx * s * 1.9, at.y + by * s * 1.9), 0.92, 1.1, 1.6);
            }
            m.quad(Mat::Steel, p3(out.x - bx * 2.0, out.y - by * 2.0, 0.78), p3(out.x + bx * 2.0, out.y + by * 2.0, 0.78), p3(at.x + bx * 2.0, at.y + by * 2.0, 0.78), p3(at.x - bx * 2.0, at.y - by * 2.0, 0.78));
        }
        _ => {
            let mat = if p[BRIDGE] == 0 { Mat::DarkMetal } else { Mat::Concrete };
            let l = along(p2(out.x, out.y), p2(at.x, at.y));
            m.block(mat, &l, 0.0, l.l, -2.2, 2.2, 0.4, 0.95);
            spiked_parapet(m, &k, p2(out.x - bx * 2.2, out.y - by * 2.2), p2(at.x - bx * 2.2, at.y - by * 2.2), 0.95, 1.1, 0.16, false);
            spiked_parapet(m, &k, p2(at.x + bx * 2.2, at.y + by * 2.2), p2(out.x + bx * 2.2, out.y + by * 2.2), 0.95, 1.1, 0.16, false);
        }
    }
    // The gatehouse: two drums that lean in, with the way between them.
    m.el(Kind::Wall, "gatehouse");
    let gh = wh + ward * 0.07;
    let pointed = art.layers[0].v[POINT] > 0.55;
    let faces = max(5.0, min(art.layers[0].v[LOBES], 9.0)) as usize;
    for s in [-1.0, 1.0] {
        let (gx, gy) = (at.x + bx * s * 5.2, at.y + by * s * 5.2);
        let mut prof: Vec<(f64, f64)> = vec![(4.2, deep * 0.5), (4.2, wh * 0.32), (3.4, wh * 0.92), (3.3, gh)];
        if pointed {
            prof.push((3.8, gh));
            prof.push((0.0, gh + ward * 0.07));
        } else {
            prof.push((3.9, gh));
            prof.push((3.9, gh + 0.7));
            prof.push((3.1, gh + 0.7));
        }
        prof.push((3.1, 0.0));
        m.lathe(wall, gx, gy, &prof, if m.lod == 0 { faces * 2 } else { faces }, 0.0, TAU, 2);
    }
    m.el(Kind::Road, "gate way");
    m.cube(Mat::Granite, at.x - 3.2, at.y - 3.2, 0.0, at.x + 3.2, at.y + 3.2, 0.08);
    m.tint = was;
    top = max(top, gh + ward * 0.08);

    // The frame holds the castle and the water round it, and nothing else.
    let hold = (ring + srad * 1.25) * 1.02;
    m.focus = Some([-hold, -hold, deep, hold, hold, max(top, high)]);
    m.fact("Keep", format!("{} storeys, {} m across, {} stems", storeys, (kr * 2.0) as i64, count));
    max(top, high)
}
