//! Buildings with a full plan: houses, slabs and towers.

use crate::fuse;
use crate::kit::*;
use crate::frame;
use crate::frame::{Grid, Plate};
use crate::math::*;
use crate::model::*;
use crate::rules;
use crate::tower;

#[derive(Clone, Copy, PartialEq)]
pub enum Cover {
    Flat,
    Gable(Mat, f64),
    Hip(Mat, f64),
    Mansard,
    Song,
    /// A thin flat roof that reaches out over the walls.
    Eaves,
    /// A field of heights over any outline, and what covers it.
    Shell(u8, Mat),
}

#[derive(Clone, Copy)]
pub struct Style {
    pub name: &'static str,
    pub wall: Mat,
    pub trim: Mat,
    pub ground: Mat,
    pub bay: f64,
    /// Window width as a share of the bay.
    pub ratio: f64,
    pub sill: f64,
    pub head: f64,
    pub top: Top,
    pub across: u8,
    pub up: u8,
    pub cover: Cover,
    /// 0 none, 1 iron rail, 2 slab.
    pub balcony: u8,
    pub cornice: bool,
    pub piers: bool,
    pub band: bool,
    pub quoins: bool,
    pub frame: bool,
    pub hood: bool,
    pub shutters: bool,
    /// A second cladding, for some of the volumes.
    pub accent: Mat,
    /// Sun screens before some windows: 0 none, 1 upright fins, 2 louvres.
    pub screen: u8,
}

const PLAIN: Style = Style {
    name: "international", wall: Mat::Whitewash, trim: Mat::Whitewash, ground: Mat::Concrete, bay: 3.0, ratio: 0.8,
    sill: 0.85, head: 2.4, top: Top::Flat, across: 3, up: 1, cover: Cover::Flat, balcony: 0, cornice: false,
    piers: false, band: false, quoins: false, frame: false, hood: false, shutters: false, accent: Mat::Whitewash, screen: 0,
};

pub const STYLES: [Style; 20] = [
    PLAIN,
    Style { name: "bauhaus", wall: Mat::Plaster, trim: Mat::Steel, ratio: 0.88, across: 4, up: 2, balcony: 2, ..PLAIN },
    Style { name: "brutalist", wall: Mat::Concrete, trim: Mat::Concrete, ratio: 0.6, across: 1, bay: 3.6, piers: true, band: true, balcony: 2, ..PLAIN },
    Style { name: "contemporary", wall: Mat::Timber, trim: Mat::DarkMetal, ground: Mat::Limestone, bay: 3.4, ratio: 0.9, sill: 0.05, head: 2.62, across: 2, balcony: 2, cover: Cover::Eaves, ..PLAIN },
    Style { name: "art-deco", wall: Mat::Limestone, trim: Mat::Limestone, ground: Mat::Granite, bay: 2.4, ratio: 0.52, up: 2, across: 2, piers: true, cornice: true, ..PLAIN },
    Style { name: "haussmann", wall: Mat::Limestone, trim: Mat::Limestone, ground: Mat::Limestone, bay: 2.6, ratio: 0.46, sill: 0.12, head: 2.5, across: 2, up: 3, cover: Cover::Mansard, balcony: 1, cornice: true, band: true, hood: true, ..PLAIN },
    Style { name: "georgian", wall: Mat::Brick, trim: Mat::Limestone, ground: Mat::Limestone, bay: 2.6, ratio: 0.42, sill: 0.75, head: 2.45, across: 3, up: 4, cover: Cover::Hip(Mat::Slate, 0.55), cornice: true, band: true, quoins: true, hood: true, ..PLAIN },
    Style { name: "victorian", wall: Mat::Brick, trim: Mat::Limestone, ground: Mat::Brick, bay: 2.4, ratio: 0.44, sill: 0.7, head: 2.5, top: Top::Segment, across: 2, up: 2, cover: Cover::Gable(Mat::Slate, 1.0), cornice: true, band: true, hood: false, ..PLAIN },
    Style { name: "renaissance", wall: Mat::Limestone, trim: Mat::Stone, ground: Mat::Stone, bay: 3.2, ratio: 0.4, sill: 0.6, head: 2.55, top: Top::Round, across: 2, up: 2, cover: Cover::Hip(Mat::ClayTile, 0.4), cornice: true, band: true, quoins: true, ..PLAIN },
    Style { name: "venetian", wall: Mat::Plaster, trim: Mat::Marble, ground: Mat::Limestone, bay: 2.2, ratio: 0.5, sill: 0.3, head: 2.65, top: Top::Ogee, across: 2, up: 1, cover: Cover::Hip(Mat::ClayTile, 0.4), balcony: 1, cornice: true, band: true, ..PLAIN },
    Style { name: "moorish", wall: Mat::Whitewash, trim: Mat::GlazedTile, ground: Mat::Whitewash, bay: 2.8, ratio: 0.38, sill: 0.6, head: 2.5, top: Top::Pointed, across: 2, up: 2, cover: Cover::Flat, cornice: true, band: true, ..PLAIN },
    Style { name: "half-timbered", wall: Mat::Plaster, trim: Mat::DarkTimber, ground: Mat::Stone, bay: 3.4, ratio: 0.38, sill: 0.95, head: 2.2, across: 3, up: 3, cover: Cover::Gable(Mat::ClayTile, 1.3), frame: true, ..PLAIN },
    Style { name: "nordic", wall: Mat::RedPaint, trim: Mat::Whitewash, ground: Mat::Granite, bay: 2.8, ratio: 0.36, sill: 0.85, head: 2.2, across: 2, up: 3, cover: Cover::Gable(Mat::ClayTile, 0.9), quoins: true, ..PLAIN },
    Style { name: "cottage", wall: Mat::Whitewash, trim: Mat::DarkTimber, ground: Mat::Stone, bay: 2.8, ratio: 0.34, sill: 0.9, head: 2.05, across: 2, up: 2, cover: Cover::Gable(Mat::Thatch, 1.2), shutters: false, ..PLAIN },
    Style { name: "mediterranean", wall: Mat::Whitewash, trim: Mat::Timber, ground: Mat::Whitewash, bay: 3.0, ratio: 0.34, sill: 0.8, head: 2.25, across: 2, up: 2, cover: Cover::Hip(Mat::ClayTile, 0.42), shutters: true, ..PLAIN },
    Style { name: "provencal", wall: Mat::Stone, trim: Mat::Limestone, ground: Mat::Stone, bay: 3.0, ratio: 0.33, sill: 0.8, head: 2.25, across: 2, up: 3, cover: Cover::Gable(Mat::ClayTile, 0.45), shutters: true, ..PLAIN },
    Style { name: "industrial", wall: Mat::Brick, trim: Mat::Steel, ground: Mat::Brick, bay: 4.0, ratio: 0.74, sill: 0.8, head: 2.7, top: Top::Segment, across: 5, up: 4, piers: true, cornice: true, ..PLAIN },
    Style { name: "colonial", wall: Mat::Whitewash, trim: Mat::Whitewash, ground: Mat::Brick, bay: 2.8, ratio: 0.36, sill: 0.7, head: 2.35, across: 3, up: 4, cover: Cover::Gable(Mat::Slate, 0.75), shutters: true, cornice: true, hood: true, ..PLAIN },
    Style { name: "chinese", wall: Mat::Whitewash, trim: Mat::RedPaint, ground: Mat::Stone, bay: 3.2, ratio: 0.7, sill: 0.8, head: 2.4, across: 6, up: 5, cover: Cover::Song, frame: false, piers: true, ..PLAIN },
    Style { name: "adobe", wall: Mat::Mudbrick, trim: Mat::Timber, ground: Mat::Mudbrick, bay: 3.2, ratio: 0.3, sill: 0.9, head: 2.0, across: 2, up: 2, cover: Cover::Flat, ..PLAIN },
];

pub fn style(name: &str) -> Style {
    if name == "invented" {
        return Style { name: "invented", ..PLAIN };
    }
    for s in STYLES.iter() {
        if s.name == name {
            return *s;
        }
    }
    PLAIN
}

/// What walls of each kind can do, which bounds what a style may ask.
pub struct Build {
    pub wall: Mat,
    /// Widest opening before the wall needs a frame.
    pub span: f64,
    /// Window share of a bay that the wall can lose.
    pub open: f64,
    pub arch: bool,
    /// Lowest and highest slope that its usual roofs take.
    pub modern: f64,
    pub mates: [Mat; 3],
}
pub const BUILDS: [Build; 9] = [
    Build { wall: Mat::Timber, span: 3.0, open: 0.9, arch: false, modern: 0.7, mates: [Mat::Whitewash, Mat::Stone, Mat::DarkTimber] },
    Build { wall: Mat::DarkTimber, span: 3.0, open: 0.9, arch: false, modern: 0.7, mates: [Mat::Plaster, Mat::Timber, Mat::Granite] },
    Build { wall: Mat::Brick, span: 2.2, open: 0.6, arch: true, modern: 0.4, mates: [Mat::Limestone, Mat::DarkTimber, Mat::Whitewash] },
    Build { wall: Mat::Stone, span: 1.6, open: 0.42, arch: true, modern: 0.3, mates: [Mat::Timber, Mat::Whitewash, Mat::Limestone] },
    Build { wall: Mat::Limestone, span: 2.4, open: 0.6, arch: true, modern: 0.5, mates: [Mat::Timber, Mat::Whitewash, Mat::Bronze] },
    Build { wall: Mat::Whitewash, span: 3.4, open: 0.9, arch: true, modern: 0.7, mates: [Mat::Timber, Mat::Stone, Mat::Concrete] },
    Build { wall: Mat::Plaster, span: 3.0, open: 0.8, arch: true, modern: 0.6, mates: [Mat::Brick, Mat::Timber, Mat::Stone] },
    Build { wall: Mat::Concrete, span: 3.4, open: 0.94, arch: false, modern: 1.0, mates: [Mat::Timber, Mat::Whitewash, Mat::Limestone] },
    Build { wall: Mat::Mudbrick, span: 1.2, open: 0.3, arch: true, modern: 0.1, mates: [Mat::Timber, Mat::Plaster, Mat::Stone] },
];

/// Designs a style within what its material allows. `wall` fixes the
/// material, `span` is how far beams reach and `snow` how much the roof has
/// to shed, both from the request or drawn from the seed.
pub fn invent(wall: Option<Mat>, span: f64, snow: f64, rng: &mut Rng) -> Style {
    let mut i = rng.below(BUILDS.len() - 1);
    if let Some(w) = wall {
        for k in 0..BUILDS.len() {
            if BUILDS[k].wall == w || (w == Mat::Oak && BUILDS[k].wall == Mat::Timber) {
                i = k;
            }
        }
    }
    let b = &BUILDS[i];
    let modern = rng.chance(b.modern);
    // How open and how ornate: the two choices that the rest follow.
    let open = if modern { rng.range(0.62, 1.0) } else { rng.range(0.3, 0.62) } * b.open;
    let rich = if modern { rng.range(0.0, 0.25) } else { rng.range(0.1, 1.0) };
    let mate = b.mates[rng.below(3)];
    let other = b.mates[rng.below(3)];
    let bay = limit(min(b.span / max(open, 0.3), span * 0.72), 2.1, 4.2);
    let tall = open > 0.55;
    let sill = if tall { if rng.chance(0.75) { 0.05 } else { 0.45 } } else { rng.range(0.55, 0.95) };
    let slope = 0.3 + 0.95 * snow + rng.range(-0.08, 0.12);
    let tile = match rng.below(4) {
        0 => Mat::ClayTile,
        1 | 2 => Mat::Slate,
        _ => if snow > 0.3 && !modern { Mat::Thatch } else { Mat::DarkMetal },
    };
    let cover = if modern && snow < 0.55 {
        if rng.chance(0.62) { Cover::Eaves } else { Cover::Flat }
    } else if snow < 0.12 && !modern {
        Cover::Flat
    } else if rng.chance(0.7) {
        Cover::Gable(if modern { [Mat::DarkMetal, Mat::Slate, Mat::Steel, Mat::ClayTile][rng.below(4)] } else { tile }, slope)
    } else {
        Cover::Hip(tile, min(slope, 0.7))
    };
    let metal = [Mat::DarkMetal, Mat::Whitewash, Mat::Bronze, Mat::Oak][rng.below(4)];
    let top = if b.arch && !modern && rng.chance(0.5) { [Top::Segment, Top::Round, Top::Pointed][rng.below(3)] } else { Top::Flat };
    Style {
        name: "invented", wall: b.wall, trim: if modern { metal } else { mate },
        ground: if rng.chance(0.55) { b.wall } else { other }, accent: mate,
        bay, ratio: open, sill, head: if modern { rng.range(2.45, 2.75) } else { rng.range(2.15, 2.5) }, top,
        across: if modern { 1 + rng.below(3) as u8 } else { 2 + rng.below(2) as u8 }, up: if modern { 1 } else { 1 + rng.below(4) as u8 },
        cover, balcony: if modern && rng.chance(0.5) { 2 } else { 0 },
        cornice: rich > 0.62, piers: rng.chance(rich * 0.4), band: rng.chance(rich * 0.8), quoins: rich > 0.5 && rng.chance(0.4),
        frame: false, hood: rich > 0.55 && top == Top::Flat, shutters: !modern && rng.chance(0.35),
        screen: if modern && rng.chance(0.65) { 1 + rng.below(2) as u8 } else { 0 },
    }
}

/// Fins or louvres that stand before a stretch of wall.
pub fn screen(m: &mut Model, mat: Mat, sort: u8, a: V2, b: V2, z: f64, h: f64) {
    let l = along(a, b);
    m.el(Kind::Ornament, "sun screen");
    let v = 0.42;
    for zz in [z + 0.02, z + h - 0.1] {
        m.block(Mat::DarkMetal, &l, 0.0, l.l, v - 0.03, v + 0.03, zz, zz + 0.08);
    }
    if sort == 1 {
        let n = max(1.0, (l.l / 0.17).floor());
        for i in 0..n as usize + 1 {
            let u = limit(l.l * i as f64 / n, 0.02, l.l - 0.02);
            m.block(mat, &l, u - 0.02, u + 0.02, v - 0.06, v + 0.06, z + 0.1, z + h - 0.1);
        }
    } else if sort == 3 {
        // Slats both ways, with squares of air between them.
        let n = max(1.0, (l.l / 0.3).floor()) as usize;
        for i in 0..n + 1 {
            let u = limit(l.l * i as f64 / n as f64, 0.02, l.l - 0.02);
            m.block(mat, &l, u - 0.018, u + 0.018, v - 0.03, v + 0.03, z + 0.1, z + h - 0.1);
        }
        let k = max(1.0, ((h - 0.2) / 0.3).floor()) as usize;
        for i in 0..k + 1 {
            let zz = z + 0.12 + (h - 0.24) * i as f64 / k as f64;
            m.block(mat, &l, 0.0, l.l, v - 0.028, v + 0.028, zz - 0.018, zz + 0.018);
        }
    } else {
        let n = max(1.0, ((h - 0.2) / 0.14).floor());
        for i in 0..n as usize {
            let zz = z + 0.12 + (h - 0.24) * (i as f64 + 0.5) / n;
            m.block(mat, &l, 0.0, l.l, v - 0.05, v + 0.05, zz - 0.015, zz + 0.015);
        }
    }
}

pub const NONE: usize = 888_888_888;

/// Depth of the bay behind the lifts of a tower, which holds the toilets.
pub const BAY: f64 = 2.8;

/// One storey of outside wall. Each segment is a stretch that belongs to one
/// room, and gets windows of its own that never cross a partition.
/// Curtains drawn back at both sides of the larger windows.
fn curtains(m: &mut Model, l: &Line, segs: &[(f64, f64, usize)], opens: &[Open], z: f64) {
    m.el(Kind::Furniture, "curtains");
    for s in segs.iter() {
        if s.2 >= NONE || !m.spaces[s.2].habitable || m.spaces[s.2].name.contains("kitchen") || m.spaces[s.2].name == "gym" {
            continue;
        }
        for o in opens.iter() {
            if o.u < s.0 || o.u > s.1 || o.w < 1.1 || o.fill == Fill::Door {
                continue;
            }
            let (u0, u1) = (max(o.u - o.w / 2.0 - 0.22, s.0 + 0.1), min(o.u + o.w / 2.0 + 0.22, s.1 - 0.1));
            let top = z + o.head + 0.09;
            let foot = if o.sill > 0.4 { z + o.sill - 0.12 } else { z + 0.02 };
            m.block(m.sash, l, u0 - 0.05, u1 + 0.05, -0.285, -0.26, top, top + 0.025);
            let w = min(0.42, o.w * 0.17);
            for (a, b) in [(u0, u0 + w), (u1 - w, u1)] {
                crate::furnish::drape(m, Mat::Curtain, l.at(a, -0.27, foot), l.at(b, -0.27, foot), top - foot, 5, 0.032);
            }
        }
    }
}

pub fn facade(m: &mut Model, st: &Style, a: V2, b: V2, z: f64, h: f64, segs: &[(f64, f64, usize)], entry: f64, level: usize, last: bool, light: bool) {
    let l = along(a, b);
    let mut opens: Vec<Open> = Vec::new();
    let head = min(st.head + max(0.0, h - 3.1) * 0.75, h - 0.42);
    for s in segs.iter() {
        let (u0, u1, room) = *s;
        let wide = u1 - u0;
        if entry > u0 && entry < u1 {
            let leaf = if wide > 3.0 { 1.5 } else { 1.05 };
            opens.push(door(entry, leaf, 2.25));
            // The door was recorded before this wall was drawn, and a wide
            // front gets a wider opening, so the record is put right.
            m.fit(l.flat(entry, 0.0), leaf);
            if wide > 5.2 {
                let w = min(1.4, (wide - 2.6) / 2.0 - 0.5);
                let k = Open { u: (u0 + entry - 0.75) / 2.0, w, sill: st.sill, head, top: st.top, fill: Fill::Window(st.across, st.up) };
                opens.insert(opens.len() - 1, k);
                opens.push(Open { u: (u1 + entry + 0.75) / 2.0, ..k });
                if room < NONE {
                    m.spaces[room].glazing += 2.0 * w * (head - st.sill);
                }
            } else {
                // A window in the longer stretch beside the door.
                let half = if wide > 3.0 { 0.75 } else { 0.53 };
                let (l, r) = (entry - half - u0, u1 - entry - half);
                let w = min(max(l, r) - 0.55, 3.2);
                let mut sill = st.sill;
                if room < NONE && m.spaces[room].habitable && w > 0.55 {
                    sill = max(0.1, min(sill, head - m.spaces[room].area * 0.086 / w));
                }
                if w > 0.55 {
                    let u = if l > r { u0 + l / 2.0 } else { u1 - r / 2.0 };
                    let k = Open { u, w, sill, head, top: st.top, fill: Fill::Window(if w < 1.0 { 1 } else { st.across }, st.up) };
                    if l > r {
                        opens.insert(opens.len() - 1, k);
                    } else {
                        opens.push(k);
                    }
                    if room < NONE {
                        m.spaces[room].glazing += w * (head - sill) - w * arch_rise(st.top, w) * 0.22;
                    }
                }
            }
            // Still short of light: the door is glass as well.
            if room < NONE && m.spaces[room].habitable && m.spaces[room].glazing < m.spaces[room].area * 0.082 {
                for o in opens.iter_mut() {
                    if o.fill == Fill::Door {
                        o.fill = Fill::Window(1, 1);
                        o.sill = 0.02;
                        o.head = max(2.25, head);
                        m.spaces[room].glazing += o.w * (o.head - 0.1) * 0.92;
                    }
                }
            }
            continue;
        }
        if room == NONE || wide < 1.1 {
            continue;
        }
        let usable = wide - 0.5;
        let n = max(1.0, (usable / st.bay + 0.25).floor());
        let bay = usable / n;
        let mut w = min(bay * st.ratio, 3.4);
        let mut low = st.sill;
        let need = m.spaces[room].area * 0.082 / n / (head - st.sill - arch_rise(st.top, w) * 0.3);
        if m.spaces[room].habitable {
            w = max(w, min(need, bay * 0.86));
            // Too short a wall for its room: the glass goes further down.
            if need > bay * 0.86 {
                low = max(0.1, head - (head - st.sill) * need / (bay * 0.86));
            }
        }
        w = max(0.5, w);
        let small = !m.spaces[room].habitable && wide < 3.0;
        for i in 0..n as usize {
            let u = u0 + 0.25 + (i as f64 + 0.5) * bay;
            let (ww, sill) = if small { (min(w, 0.7), max(st.sill, 1.1)) } else { (w, low) };
            let fill = if light { Fill::Window(0, 0) } else { Fill::Window(if ww < 1.0 && st.across > 2 { 2 } else { st.across }, st.up) };
            opens.push(Open { u, w: ww, sill, head, top: st.top, fill });
            let area = ww * (head - sill) - (ww * arch_rise(st.top, ww)) * 0.22;
            m.spaces[room].glazing += area;
        }
    }
    let mat = if level == 0 { st.ground } else { st.wall };
    m.wall(Kind::Wall, mat, a, b, z, h, 0.36, &opens);
    if m.leaves > 0 && m.lod == 0 && m.lining == Some(Mat::Partition) {
        curtains(m, &l, segs, &opens, z);
    }
    let v = 0.18;
    m.el(Kind::Ornament, "facade trim");
    if m.lod > 0 {
        if st.cornice && last {
            m.block(st.trim, &l, -0.3, l.l + 0.3, v, v + 0.4, z + h - 0.35, z + h);
        }
        if st.frame {
            frame(m, st, &l, z, h, &opens, v);
        }
        return;
    }
    for o in opens.iter() {
        let (u0, u1) = (o.u - o.w / 2.0, o.u + o.w / 2.0);
        let s = z + o.sill;
        let spring = z + o.head - arch_rise(o.top, o.w);
        if o.sill > 0.2 && !st.frame {
            m.block(st.trim, &l, u0 - 0.08, u1 + 0.08, v, v + 0.09, s - 0.09, s);
        }
        if light {
            continue;
        }
        if st.hood || st.quoins || (st.top != Top::Flat && st.trim != st.wall) {
            m.block(st.trim, &l, u0 - 0.13, u0, v, v + 0.05, s, spring);
            m.block(st.trim, &l, u1, u1 + 0.13, v, v + 0.05, s, spring);
            if o.top == Top::Flat {
                m.block(st.trim, &l, u0 - 0.13, u1 + 0.13, v, v + 0.05, spring, spring + 0.15);
            } else {
                m.archivolt(st.trim, a, b, z, o, v, v + 0.05, 0.13);
            }
        }
        if st.hood && level > 0 && level < 3 {
            m.block(st.trim, &l, u0 - 0.24, u1 + 0.24, v, v + 0.2, spring + 0.22, spring + 0.3);
        }
        if st.shutters && o.fill != Fill::Door {
            m.block(Mat::GlazedTile, &l, u0 - o.w * 0.5 - 0.02, u0 - 0.02, v, v + 0.05, s, spring);
            m.block(Mat::GlazedTile, &l, u1 + 0.02, u1 + o.w * 0.5 + 0.02, v, v + 0.05, s, spring);
        }
        if st.balcony == 1 && level > 0 && o.fill != Fill::Door {
            for k in 0..9 {
                let u = lerp(u0, u1, k as f64 / 8.0);
                m.block(Mat::Steel, &l, u - 0.012, u + 0.012, v + 0.1, v + 0.125, s, z + 1.07);
            }
            m.block(Mat::Steel, &l, u0 - 0.05, u1 + 0.05, v, v + 0.14, z + 1.03, z + 1.07);
        }
    }
    if st.balcony == 1 && (level == 2 || level == 5) && !last {
        m.block(st.trim, &l, 0.2, l.l - 0.2, v, v + 0.75, z - 0.18, z);
        m.block(Mat::Steel, &l, 0.2, l.l - 0.2, v + 0.7, v + 0.74, z + 1.03, z + 1.07);
        let n = (l.l / 0.16) as usize;
        for k in 0..n {
            let u = 0.2 + (l.l - 0.4) * k as f64 / n as f64;
            m.block(Mat::Steel, &l, u, u + 0.018, v + 0.71, v + 0.73, z, z + 1.03);
        }
    }
    if st.balcony == 2 && level > 0 {
        for s in segs.iter() {
            if s.2 < NONE && m.spaces[s.2].habitable && s.1 - s.0 > 3.4 {
                let (u0, u1) = (s.0 + 0.35, s.1 - 0.35);
                m.el(Kind::Slab, "balcony");
                m.block(if st.wall == Mat::Concrete { Mat::Concrete } else { st.trim }, &l, u0, u1, v, v + 1.45, z - 0.2, z);
                m.el(Kind::Railing, "guard");
                m.check("guard.height", 1.07, 1.067, false);
                if st.wall == Mat::Concrete {
                    m.block(Mat::Concrete, &l, u0, u1, v + 1.35, v + 1.45, z, z + 1.07);
                } else {
                    m.block(Mat::Glass, &l, u0, u1, v + 1.4, v + 1.42, z, z + 1.03);
                    m.block(Mat::Steel, &l, u0, u1, v + 1.38, v + 1.44, z + 1.03, z + 1.07);
                }
            }
        }
        m.el(Kind::Ornament, "facade trim");
    }
    if st.band && level > 0 {
        m.block(st.trim, &l, -0.05, l.l + 0.05, v, v + 0.1, z - 0.13, z + 0.12);
    }
    if st.piers {
        let n = max(1.0, (l.l / (st.bay * 2.0)).floor()) as usize;
        for k in 0..n + 1 {
            let u = l.l * k as f64 / n as f64;
            let mut hit = false;
            for o in opens.iter() {
                if u + 0.3 > o.u - o.w / 2.0 && u - 0.3 < o.u + o.w / 2.0 {
                    hit = true;
                }
            }
            if !hit {
                let deep = if st.wall == Mat::Concrete { 0.6 } else { 0.22 };
                m.block(if st.name == "invented" { st.wall } else { st.trim }, &l, max(0.0, u - 0.25), min(l.l, u + 0.25), v, v + deep, z, z + h);
            }
        }
    }
    if st.quoins {
        let n = (h / 0.4) as usize;
        for k in 0..n {
            let w = if k % 2 == 0 { 0.55 } else { 0.34 };
            let z0 = z + k as f64 * h / n as f64;
            m.block(st.trim, &l, -v, w, v, v + 0.04, z0 + 0.01, z0 + h / n as f64 - 0.01);
            m.block(st.trim, &l, l.l - w, l.l + v, v, v + 0.04, z0 + 0.01, z0 + h / n as f64 - 0.01);
        }
    }
    if st.cornice && last {
        m.block(st.trim, &l, -0.3, l.l + 0.3, v, v + 0.16, z + h - 0.55, z + h - 0.32);
        m.block(st.trim, &l, -0.4, l.l + 0.4, v, v + 0.4, z + h - 0.32, z + h - 0.08);
        let n = (l.l / 0.45) as usize;
        for k in 0..n {
            let u = (k as f64 + 0.5) * l.l / n as f64;
            m.block(st.trim, &l, u - 0.09, u + 0.09, v, v + 0.32, z + h - 0.46, z + h - 0.32);
        }
    }
    if st.frame && level > 0 {
        frame(m, st, &l, z, h, &opens, v);
    }
}

/// Posts, rails and braces of a timber frame.
fn frame(m: &mut Model, st: &Style, l: &Line, z: f64, h: f64, opens: &[Open], v: f64) {
    let t = 0.16;
    m.el(Kind::Beam, "timber frame");
    for zz in [z, z + h - t] {
        m.block(st.trim, l, 0.0, l.l, v, v + 0.045, zz, zz + t);
    }
    let mut cuts = vec![0.0, l.l - t];
    for o in opens.iter() {
        cuts.push(o.u - o.w / 2.0 - t);
        cuts.push(o.u + o.w / 2.0);
        if o.sill > 0.2 {
            m.block(st.trim, l, o.u - o.w / 2.0, o.u + o.w / 2.0, v, v + 0.045, z + o.sill - t * 0.8, z + o.sill);
        }
        m.block(st.trim, l, o.u - o.w / 2.0, o.u + o.w / 2.0, v, v + 0.045, z + o.head, z + o.head + t * 0.8);
    }
    for i in 1..cuts.len() {
        let mut j = i;
        while j > 0 && cuts[j - 1] > cuts[j] {
            cuts.swap(j - 1, j);
            j -= 1;
        }
    }
    for u in cuts.iter() {
        m.block(st.trim, l, *u, *u + t, v, v + 0.045, z + t, z + h - t);
    }
    for i in 0..cuts.len() - 1 {
        let (a, b) = (cuts[i] + t, cuts[i + 1]);
        let mut open = false;
        for o in opens.iter() {
            if o.u > a && o.u < b {
                open = true;
            }
        }
        if !open && b - a > 0.45 {
            let (p, q) = if i % 2 == 0 { (a, b) } else { (b, a) };
            let zb = z + t;
            let reach = min(h - 2.0 * t, (b - a) * 1.6);
            m.bar(st.trim, l.at(p, v + 0.022, zb), l.at(q, v + 0.022, zb + reach), 0.045, 0.14);
            if b - a > 1.0 {
                m.bar(st.trim, l.at(q, v + 0.022, zb), l.at(p, v + 0.022, zb + reach), 0.045, 0.14);
            }
        }
    }
}

/// A floor with rectangular holes.
pub fn deck(m: &mut Model, mat: Mat, r: [f64; 4], z0: f64, z1: f64, holes: &[[f64; 4]]) {
    let mut ys = vec![r[1], r[3]];
    for h in holes.iter() {
        ys.push(limit(h[1], r[1], r[3]));
        ys.push(limit(h[3], r[1], r[3]));
    }
    for i in 1..ys.len() {
        let mut j = i;
        while j > 0 && ys[j - 1] > ys[j] {
            ys.swap(j - 1, j);
            j -= 1;
        }
    }
    for i in 0..ys.len() - 1 {
        let (a, b) = (ys[i], ys[i + 1]);
        if b - a < 1e-4 {
            continue;
        }
        let mid = (a + b) / 2.0;
        let mut x = r[0];
        while x < r[2] - 1e-6 {
            // The nearest hole at or to the right of x in this strip.
            let mut start = r[2];
            let mut end = r[2];
            for h in holes.iter() {
                if mid > h[1] && mid < h[3] && h[2] > x + 1e-6 && h[0] < start {
                    start = max(h[0], x);
                    end = h[2];
                }
            }
            m.cube(mat, x, a, z0, start, b, z1);
            x = max(end, start);
        }
    }
}

fn part(m: &mut Model, a: V2, b: V2, z: f64, h: f64, t: f64, opens: &[Open]) {
    m.wall(Kind::Partition, Mat::Partition, a, b, z, h, t, opens);
}

pub fn way(m: &mut Model, a: usize, b: usize, x: f64, y: f64, w: f64) {
    m.check("door.clear", w - 0.1, 0.815, false);
    m.link(a, b, x, y, w);
}

/// The flat roof of a modern house: timber below, metal at the edge, gravel
/// on top.
pub fn eaves(m: &mut Model, r: [f64; 4], z: f64, holes: &Vec<[f64; 4]>) {
    m.el(Kind::Roof, "roof slab");
    deck(m, Mat::Timber, r, z, z + 0.04, holes);
    deck(m, Mat::DarkMetal, r, z + 0.04, z + 0.32, holes);
    let i = [r[0] + 0.15, r[1] + 0.15, r[2] - 0.15, r[3] - 0.15];
    deck(m, Mat::Granite, i, z + 0.32, z + 0.36, holes);
}

pub fn put_roof(m: &mut Model, st: &Style, x0: f64, y0: f64, x1: f64, y1: f64, z: f64) -> f64 {
    let e = 0.18;
    match st.cover {
        Cover::Flat => {
            m.el(Kind::Roof, "flat roof");
            m.cube(Mat::Concrete, x0 - e, y0 - e, z, x1 + e, y1 + e, z + 0.3);
            let c = [p2(x0, y0), p2(x1, y0), p2(x1, y1), p2(x0, y1)];
            for i in 0..4 {
                m.wall(Kind::Wall, st.wall, c[i], c[(i + 1) % 4], z + 0.3, 1.07, 0.25, &[]);
            }
            z + 1.37
        }
        Cover::Eaves => {
            eaves(m, [x0 - 1.15, y0 - 1.15, x1 + 1.15, y1 + 1.15], z, &Vec::new());
            z + 0.36
        }
        Cover::Gable(mat, slope) => {
            if x1 - x0 >= y1 - y0 {
                m.gable(mat, st.wall, x0 - e, y0 - e, x1 + e, y1 + e, z, slope, 0.45, if mat == Mat::Thatch { 0.42 } else { 0.18 })
            } else {
                let f = m.frame;
                m.frame = Frame { x: f.x, y: f.y, z: f.z, c: -f.s, s: f.c };
                let t = m.gable(mat, st.wall, y0 - e, -x1 - e, y1 + e, -x0 + e, z, slope, 0.45, if mat == Mat::Thatch { 0.42 } else { 0.18 });
                m.frame = f;
                t
            }
        }
        Cover::Hip(mat, slope) => m.hip(mat, x0 - e, y0 - e, x1 + e, y1 + e, z, slope, 0.5),
        Cover::Mansard => m.mansard(st.wall, x0 - e, y0 - e, x1 + e, y1 + e, z, 3.0, 2.6),
        Cover::Shell(sort, mat) => crate::dwell::shell(m, st, sort, mat, &vec![[x0, y0, x1, y1]], z),
        Cover::Song => m.song_roof(Mat::Slate, x0 - 1.1, y0 - 1.1, x1 + 1.1, y1 + 1.1, z + 0.15, 0.28, 0.7, 0.0),
    }
}

fn chimney(m: &mut Model, x: f64, y: f64, z0: f64, z1: f64) {
    m.el(Kind::Ornament, "chimney");
    m.cube(Mat::Brick, x - 0.4, y - 0.3, z0, x + 0.4, y + 0.3, z1);
    m.cube(Mat::Stone, x - 0.47, y - 0.37, z1, x + 0.47, y + 0.37, z1 + 0.14);
}

/// A dwelling. Wide ones have a stair hall in the middle with rooms on both
/// sides, and narrow ones have a hall and one room behind.
pub fn house(m: &mut Model, st: &Style, w: f64, d: f64, floors: usize, rng: &mut Rng) -> f64 {
    let h = 3.0;
    let slab = 0.36;
    let clear = h - slab;
    let base = 0.35;
    let d = max(d, 7.2);
    let w = max(w, if floors > 1 { 8.8 } else { 7.6 });
    let (x0, y0, x1, y1) = (-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
    let hw = if floors > 1 { 2.3 } else { 1.7 };
    let (a, b) = (-hw / 2.0, hw / 2.0);
    let jetty = if st.frame { 0.35 } else { 0.0 };
    m.storey = 0;
    m.el(Kind::Footing, "plinth");
    m.cube(if st.ground == Mat::Whitewash { Mat::Stone } else { st.ground }, x0 - 0.25, y0 - 0.25, -0.3, x1 + 0.25, y1 + 0.25, base - 0.01);
    let start = y0 + 1.45;
    let length = (rules::risers(h, 0.19).0 - 1) as f64 * 0.255;
    let mut z = base;
    let mut below = NONE;
    for f in 0..floors {
        m.storey = f as i32;
        m.stand_on(z);
        if m.lod == 0 || m.storeys.len() < floors {
            if m.lod == 0 {
                m.storeys.push(Storey { level: z, height: h });
            }
        }
        // A jetty pushes each upper floor of a timber frame over the street.
        let y0 = y0 - jetty * f as f64;
        let hole = [a + 0.08, start - 0.05, a + 1.05, start + length];
        m.el(Kind::Slab, "floor");
        if f == 0 {
            m.cube(Mat::FloorWood, x0, y0, z - 0.02, x1, y1, z);
        } else {
            deck(m, Mat::Timber, [x0, y0, x1, y1], z - slab, z - 0.02, &[hole]);
            deck(m, Mat::FloorWood, [x0, y0, x1, y1], z - 0.02, z, &[hole]);
        }
        let ym = if d > 7.8 { 0.0 } else { 0.2 };
        let hall = m.space(if f == 0 { "hall" } else { "landing" }, a, y0, b, y1, clear, 18.58, false);
        if below != NONE {
            // The stair, counted at its slope from the middle.
            m.link(hall, below, a + 0.56, start + length / 2.0, 0.92);
        }
        below = hall;
        let open_plan = f == 0;
        let names = if f == 0 { ["living room", "", "kitchen", "dining room"] } else { ["bedroom", "bedroom", "bathroom", "bedroom"] };
        let mut left = Vec::new();
        if open_plan {
            left.push(m.space(names[0], x0, y0, a, y1, clear, 18.58, true));
        } else {
            left.push(m.space(names[0], x0, y0, a, ym, clear, 18.58, true));
            left.push(m.space(names[1], x0, ym, a, y1, clear, 18.58, true));
        }
        let front = m.space(names[3], b, y0, x1, ym, clear, 18.58, true);
        let back = m.space(names[2], b, ym, x1, y1, clear, 18.58, f == 0);
        if m.lod == 0 {
            // Partitions, with a door from the hall into every room.
            let dy = d / 4.0;
            let mut la = Vec::new();
            let near = y0 + 0.75;
            let far = y1 - 0.8;
            la.push(door(near - y0, 0.95, 2.05));
            way(m, left[0], hall, a, near, 0.95);
            if left.len() > 1 {
                la.push(door(far - y0, 0.95, 2.05));
                way(m, left[1], hall, a, far, 0.95);
            }
            part(m, p2(a, y0), p2(a, y1), z, clear, 0.14, &la);
            part(m, p2(b, y0), p2(b, y1), z, clear, 0.14, &[door(dy, 0.95, 2.05), door(far - y0, 0.95, 2.05)]);
            way(m, front, hall, b, y0 + dy, 0.95);
            way(m, back, hall, b, far, 0.95);
            part(m, p2(b, ym), p2(x1, ym), z, clear, 0.12, &[]);
            if left.len() > 1 {
                part(m, p2(x0, ym), p2(a, ym), z, clear, 0.12, &[]);
            }
            if f + 1 < floors {
                m.home_stair(a + 0.1, start, z, h, 0.92);
            } else if f > 0 {
                m.rail(Mat::Timber, p2(a + 1.05, start), p2(a + 1.05, start + length), z, 1.07, 0.14);
            }
            if f == 0 {
                m.sofa(x0 + 0.6, 0.6, z, 2.1);
                m.table(b + 1.0, y0 + 1.1, z, min(1.8, x1 - b - 1.8), 0.9, 4);
                m.counter(b + 1.2, y1 - 0.85, z, x1 - b - 1.5);
                m.el(Kind::Furniture, "fireplace");
                m.cube(Mat::Brick, x0 + 0.2, -d / 4.0 - 0.7, z, x0 + 0.6, -d / 4.0 + 0.7, z + 1.2);
                m.cube(Mat::Brick, x0 + 0.2, -d / 4.0 - 0.4, z + 1.2, x0 + 0.55, -d / 4.0 + 0.4, z + clear);
            } else {
                m.bed(x0 + 0.7, y0 + 0.5, z, 1.6);
                m.bed(x0 + 0.7, y1 - 2.6, z, 1.2);
                m.bed(x1 - 2.0, y0 + 0.5, z, 1.2);
                m.bath(b + 0.9 + 0.4, ym + 0.12, z);
            }
        }
        let last = f + 1 == floors;
        let dd = y1 - y0;
        let fy = ym - y0;
        let entry = if f == 0 { w / 2.0 } else { -1.0 };
        let l1 = if left.len() > 1 { left[1] } else { left[0] };
        facade(m, st, p2(x0, y0), p2(x1, y0), z, h, &[(0.0, a - x0, left[0]), (a - x0, b - x0, hall), (b - x0, w, front)], entry, f, last, false);
        facade(m, st, p2(x1, y0), p2(x1, y1), z, h, &[(0.0, fy, front), (fy, dd, back)], -1.0, f, last, false);
        facade(m, st, p2(x1, y1), p2(x0, y1), z, h, &[(0.0, x1 - b, back), (x1 - b, x1 - a, hall), (x1 - a, w, l1)], entry, f, last, false);
        if left.len() > 1 {
            facade(m, st, p2(x0, y1), p2(x0, y0), z, h, &[(0.0, dd - fy, left[1]), (dd - fy, dd, left[0])], -1.0, f, last, false);
        } else {
            facade(m, st, p2(x0, y1), p2(x0, y0), z, h, &[(0.0, dd, left[0])], -1.0, f, last, false);
        }
        if f == 0 {
            way(m, hall, OUTSIDE, 0.0, y0, 1.05);
            way(m, hall, OUTSIDE, 0.0, y1, 1.05);
            m.steps(Mat::Stone, -0.9, 0.9, y0 - 0.2, 0.0, base, 0.3, 2);
        }
        z += h;
    }
    if st.hood && m.lod == 0 {
        m.el(Kind::Ornament, "porch");
        let py = y0 - 1.3;
        for sx in [-1.0, 1.0] {
            m.column(Mat::Whitewash, sx * 1.05, py + 0.2, base, 2.5, 0.26, 0);
        }
        m.el(Kind::Ornament, "porch");
        m.cube(Mat::Whitewash, -1.4, py, base + 2.5, 1.4, y0 - 0.18, base + 2.8);
        m.hexa(Mat::Whitewash, [
            p3(-1.5, py - 0.1, base + 2.8), p3(1.5, py - 0.1, base + 2.8), p3(1.5, y0 - 0.18, base + 2.8), p3(-1.5, y0 - 0.18, base + 2.8),
            p3(-0.01, py - 0.1, base + 3.4), p3(0.01, py - 0.1, base + 3.4), p3(0.01, y0 - 0.18, base + 3.4), p3(-0.01, y0 - 0.18, base + 3.4),
        ]);
        m.cube(Mat::Stone, -1.4, py, -0.2, 1.4, y0 - 0.25, base);
    }
    m.storey = floors as i32 - 1;
    let yf = y0 - jetty * (floors as f64 - 1.0);
    let top = put_roof(m, st, x0, yf, x1, y1, z);
    if st.cover != Cover::Flat && st.cover != Cover::Song && st.cover != Cover::Eaves {
        chimney(m, x0 + 0.45, -d / 4.0, z, top + 0.9);
        if w > 11.0 || rng.chance(0.4) {
            chimney(m, x1 - 0.45, d / 4.0, z, top + 0.7);
        }
    }
    top
}

#[derive(Clone, Copy, PartialEq)]
pub enum Program {
    Homes,
    Hotel,
    Offices,
    School,
    Hospital,
}

/// Rooms on both sides of a corridor, with an exit stair at each end.
pub fn slab(m: &mut Model, st: &Style, prog: Program, w: f64, floors: usize, rng: &mut Rng) -> f64 {
    let (unit_w, cw, h, load, deep) = match prog {
        Program::Homes => (8.0, 1.5, 3.05, 18.58, 7.4),
        Program::Hotel => (4.2, 1.7, 3.1, 18.58, 6.8),
        Program::Offices => (5.0, 1.8, 3.8, 13.94, 6.6),
        Program::School => (9.0, 2.5, 3.7, 1.86, 7.4),
        Program::Hospital => (6.0, 2.5, 4.0, 22.3, 7.2),
    };
    let sw = 1.2;
    let shaft = 2.0 * sw + 0.16 + 0.24;
    let w = max(w, shaft * 2.0 + unit_w * 2.0 + 5.0);
    let d = 2.0 * deep + cw;
    let slab = 0.5;
    let base = 0.3;
    let (x0, y0, x1, y1) = (-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
    let (c0, c1) = (-cw / 2.0, cw / 2.0);
    let gross = w * d * floors as f64;
    let mut lifts = ceil(gross / 4181.0) as usize;
    if floors > 1 && lifts < 1 {
        lifts = 1;
    }
    if floors == 1 {
        lifts = 0;
    }
    if prog == Program::Hospital && lifts < 2 && floors > 1 {
        lifts = 2;
    }
    if lifts > 8 {
        lifts = 8;
    }
    let bank = lifts as f64 * 2.33;
    // Classrooms hold so many that a long school needs a third exit.
    let third = prog == Program::School && floors > 1 && w > 64.0;
    let xc = bank / 2.0 + 0.06;
    let passage = if prog == Program::School { 0.0 } else { load };
    let light = floors > 9;
    if m.lod == 0 {
        m.fact("Gross floor area", format!("{} m2", gross as i64));
        m.fact("Lifts", format!("{}", lifts));
        match prog {
            Program::School => m.check("corridor.school", cw, 1.829, false),
            Program::Hospital => m.check("corridor.hospital", cw, 2.438, false),
            _ => m.check("corridor.width", cw, 1.118, false),
        }
        if lifts > 0 {
            m.check("lift.area", gross / lifts as f64, 4181.0, true);
        }
        // The last room door is less than a metre and a half past the stair.
        m.check("exit.deadend", 1.5, 6.096, true);
    }
    m.storey = 0;
    m.el(Kind::Footing, "plinth");
    m.cube(Mat::Concrete, x0 - 0.3, y0 - 0.3, -0.4, x1 + 0.3, y1 + 0.3, base - 0.02);
    let mut z = base;
    for f in 0..floors {
        m.storey = f as i32;
        m.stand_on(z);
        if m.lod == 0 && m.storeys.len() <= f {
            m.storeys.push(Storey { level: z, height: h });
        }
        let last = f + 1 == floors;
        let clear = h - slab;
        let n_deep = y1 - c1;
        let mut holes: Vec<[f64; 4]> = Vec::new();
        let stair_deep = 5.6;
        if f > 0 {
            holes.push([x0 + 0.1, c1 + 1.25, x0 + shaft - 0.1, c1 + stair_deep]);
            holes.push([x1 - shaft + 0.1, c1 + 1.25, x1 - 0.1, c1 + stair_deep]);
            if lifts > 0 {
                holes.push([-bank / 2.0, c1 + 0.06, bank / 2.0, c1 + 1.8]);
            }
            if third {
                holes.push([xc + 0.1, c1 + 1.25, xc + shaft - 0.1, c1 + stair_deep]);
            }
        }
        m.el(Kind::Slab, "floor slab");
        if m.lod == 0 {
            deck(m, Mat::Concrete, [x0, y0, x1, y1], z - slab, z - 0.02, &holes);
            deck(m, if prog == Program::Homes || prog == Program::Hotel { Mat::FloorWood } else { Mat::FloorStone }, [x0, y0, x1, y1], z - 0.02, z, &holes);
        }
        // Room lines: (start, end, north).
        let mut bays: Vec<(f64, f64, bool)> = Vec::new();
        let spans = [
            (x0, x1, false),
            (x0 + shaft, -bank / 2.0 - 0.06, true),
            (xc + if third { shaft } else { 0.0 }, x1 - shaft, true),
        ];
        for s in spans.iter() {
            if lifts == 0 && s.2 && s.0 > 0.0 {
                break;
            }
            let end = if lifts == 0 && s.2 { x1 - shaft } else { s.1 };
            let len = end - s.0;
            let mut n = max(1.0, (len / unit_w + 0.35).floor()) as usize;
            if !s.2 && n % 2 == 0 {
                n += 1;
                if len / (n as f64) < unit_w * 0.82 {
                    n -= 2;
                }
            }
            for i in 0..n {
                bays.push((s.0 + len * i as f64 / n as f64, s.0 + len * (i + 1) as f64 / n as f64, s.2));
            }
        }
        // A room is held as four corners. Where the building follows a bent
        // axis the corridor bends with it, and one rectangle from end to end
        // would be a chord that cuts into the rooms along it, so the
        // corridor is then recorded bay by bay. A straight building keeps
        // one corridor.
        let mut cuts: Vec<f64> = vec![x0, x1];
        if !m.axis.is_empty() {
            for b in bays.iter() {
                cuts.push(b.0);
                cuts.push(b.1);
            }
            for i in 1..cuts.len() {
                let mut j = i;
                while j > 0 && cuts[j - 1] > cuts[j] {
                    let keep = cuts[j - 1];
                    cuts[j - 1] = cuts[j];
                    cuts[j] = keep;
                    j -= 1;
                }
            }
        }
        let mut halls: Vec<(f64, f64, usize)> = Vec::new();
        for i in 0..cuts.len() - 1 {
            if cuts[i + 1] - cuts[i] < 0.5 {
                continue;
            }
            let part = m.space("corridor", cuts[i], c0, cuts[i + 1], c1, clear, passage, false);
            if let Some(p) = halls.last() {
                let before = p.2;
                m.link(before, part, cuts[i], 0.0, cw);
                // Nothing stands between two pieces of one corridor, and the
                // plan says that the whole width is open.
                if m.lod == 0 {
                    m.line(4, p2(cuts[i], c0), p2(cuts[i], c1), 0.0);
                }
            }
            halls.push((cuts[i], cuts[i + 1], part));
        }
        let corridor = halls[0].2;
        let far_hall = halls[halls.len() - 1].2;
        let sa = m.space("exit stair A", x0, c1, x0 + shaft, y1, clear, 0.0, false);
        let sb = m.space("exit stair B", x1 - shaft, c1, x1, y1, clear, 0.0, false);
        m.spaces[sa].exit = true;
        m.spaces[sb].exit = true;
        let mut south_doors: Vec<Open> = Vec::new();
        let mut north_doors: Vec<Open> = vec![door(shaft / 2.0 - 0.6, 1.0, 2.1)];
        way(m, hall_at(&halls, x0 + shaft / 2.0), sa, x0 + shaft / 2.0, c1, 1.0);
        way(m, hall_at(&halls, x1 - shaft / 2.0), sb, x1 - shaft / 2.0, c1, 1.0);
        let mut stair_c = None;
        let mut south: Vec<(f64, f64, usize)> = Vec::new();
        let mut north: Vec<(f64, f64, usize)> = vec![(0.0, shaft, sa)];
        if third {
            let sc = m.space("exit stair C", xc, c1, xc + shaft, y1, clear, 0.0, false);
            m.spaces[sc].exit = true;
            way(m, hall_at(&halls, xc + shaft / 2.0), sc, xc + shaft / 2.0, c1, 1.0);
            north_doors.push(door(xc + shaft / 2.0 - x0, 1.0, 2.1));
            stair_c = Some((xc - x0, xc + shaft - x0, sc));
        }
        let mut entry = -1.0;
        let mut wc_done = false;
        for i in 0..bays.len() {
            let (a, b, up) = bays[i];
            let mid = (a + b) / 2.0;
            let lobby = f == 0 && !up && a < 0.0 && b > 0.0;
            // Every storey where people work or learn gets its toilets.
            let wc = up && !wc_done && b - a > 4.0 && (prog == Program::Offices || prog == Program::School || prog == Program::Hospital);
            let facade_room;
            let door_x;
            if lobby {
                let s = m.space("lobby", a, y0, b, c0, clear, passage, false);
                door_x = mid;
                south_doors.push(void(mid - x0, 1.8, 0.0, 2.3, Top::Flat));
                m.link(s, hall_at(&halls, mid), mid, c0, 1.8);
                way(m, s, OUTSIDE, mid, y0, 1.5);
                entry = mid - x0;
                facade_room = vec![(a, b, s)];
                if m.lod == 0 {
                    m.sofa(a + 0.8, y0 + 2.2, z, 2.0);
                    m.el(Kind::Furniture, "desk");
                    m.cube(Mat::Granite, b - 2.6, y0 + 2.4, z, b - 0.9, y0 + 3.0, z + 1.1);
                }
            } else {
                let (rooms, dx) = if wc {
                    wc_done = true;
                    toilet_bay(m, a, b, c1, y1, z, clear, hall_at(&halls, mid))
                } else {
                    unit_plan(m, prog, a, b, up, c0, c1, y0, y1, z, clear, load, hall_at(&halls, mid), rng)
                };
                facade_room = rooms;
                door_x = dx;
                if up {
                    north_doors.push(door(door_x - x0, 1.0, 2.1));
                    if wc {
                        north_doors.push(door(b - 0.9 - x0, 1.0, 2.1));
                    }
                } else {
                    south_doors.push(door(door_x - x0, 1.0, 2.1));
                }
            }
            if up && a > 0.0 {
                if let Some(c) = stair_c.take() {
                    north.push(c);
                }
            }
            for r in facade_room.iter() {
                if up {
                    north.push((r.0 - x0, r.1 - x0, r.2));
                } else {
                    south.push((r.0 - x0, r.1 - x0, r.2));
                }
            }
            if m.lod == 0 {
                let t = 0.2;
                if up {
                    part(m, p2(a, c1), p2(a, y1), z, clear, t, &[]);
                    if i + 1 == bays.len() || !bays[i + 1].2 || bays[i + 1].0 > b + 0.05 {
                        part(m, p2(b, c1), p2(b, y1), z, clear, t, &[]);
                    }
                } else if a > x0 + 0.05 {
                    part(m, p2(a, y0), p2(a, c0), z, clear, t, &[]);
                }
            }
        }
        north.push((w - shaft, w, sb));
        north_doors.push(door(w - shaft / 2.0 + 0.6 - 1.2, 1.0, 2.1));
        if m.lod == 0 {
            part(m, p2(x0, c0), p2(x1, c0), z, clear, 0.16, &south_doors);
            // The corridor's north wall stops at the lifts, whose fronts
            // stand in it.
            if lifts > 0 {
                let (mut lw, mut rw) = (Vec::new(), Vec::new());
                for o in north_doors.iter() {
                    // Each opening goes to the wall that holds the whole of
                    // it. Splitting at the middle instead put an opening
                    // whose place lay over the lift bank beyond the end of
                    // the left wall, where the hole was drawn in nothing.
                    let (u0, u1) = (o.u + x0 - o.w / 2.0, o.u + x0 + o.w / 2.0);
                    if u1 < -bank / 2.0 {
                        lw.push(*o);
                    } else if u0 > bank / 2.0 {
                        rw.push(Open { u: o.u - (bank / 2.0 - x0), ..*o });
                    }
                }
                part(m, p2(x0, c1), p2(-bank / 2.0, c1), z, clear, 0.16, &lw);
                part(m, p2(bank / 2.0, c1), p2(x1, c1), z, clear, 0.16, &rw);
                for k in 0..lifts {
                    m.lift(-bank / 2.0 + k as f64 * 2.33, c1, z - if f > 0 { slab } else { 0.0 }, h, false, f == 0);
                }
            } else {
                part(m, p2(x0, c1), p2(x1, c1), z, clear, 0.16, &north_doors);
            }
            if !last {
                m.exit_stair(x0 + 0.2, c1 + 0.12, z, h, sw, false);
                m.exit_stair(x1 - shaft + 0.04, c1 + 0.12, z, h, sw, false);
                if third {
                    m.exit_stair(xc + 0.12, c1 + 0.12, z, h, sw, false);
                }
            }
        }
        let flip = |v: &Vec<(f64, f64, usize)>| -> Vec<(f64, f64, usize)> {
            let mut r = Vec::new();
            for i in 0..v.len() {
                let s = v[v.len() - 1 - i];
                r.push((w - s.1, w - s.0, s.2));
            }
            r
        };
        let back = flip(&north);
        facade(m, st, p2(x0, y0), p2(x1, y0), z, h, &south, entry, f, last, light);
        facade(m, st, p2(x1, y1), p2(x0, y1), z, h, &back, -1.0, f, last, light);
        let side = n_deep;
        let e = if f == 0 { side + cw / 2.0 } else { -1.0 };
        let mid = [(side + 0.1, side + cw - 0.1, far_hall)];
        let mid0 = [(side + 0.1, side + cw - 0.1, corridor)];
        facade(m, st, p2(x1, y0), p2(x1, y1), z, h, &mid, e, f, last, light);
        facade(m, st, p2(x0, y1), p2(x0, y0), z, h, &mid0, e, f, last, light);
        if f == 0 {
            way(m, corridor, OUTSIDE, x0, 0.0, 1.05);
            way(m, far_hall, OUTSIDE, x1, 0.0, 1.05);
            // The way in is level, by a ramp.
            m.el(Kind::Slab, "entrance ramp");
            let run = base * 12.5;
            m.check("ramp.slope", base / run, 0.08334, true);
            m.check("ramp.rise", base, 0.76, true);
            let c = entry + x0;
            m.hexa(Mat::Paving, [
                p3(c - 1.3, y0 - run - 0.2, -0.1), p3(c + 1.3, y0 - run - 0.2, -0.1), p3(c + 1.3, y0 - 0.15, -0.1), p3(c - 1.3, y0 - 0.15, -0.1),
                p3(c - 1.3, y0 - run - 0.2, 0.0), p3(c + 1.3, y0 - run - 0.2, 0.0), p3(c + 1.3, y0 - 0.15, base), p3(c - 1.3, y0 - 0.15, base),
            ]);
            m.el(Kind::Slab, "canopy");
            m.cube(if st.trim == Mat::Steel { Mat::Steel } else { st.trim }, c - 2.0, y0 - 2.2, z + 2.6, c + 2.0, y0 - 0.1, z + 2.76);
        }
        z += h;
    }
    let top = put_roof(m, st, x0, y0, x1, y1, z);
    if st.cover == Cover::Flat || st.cover == Cover::Eaves {
        m.el(Kind::Roof, "plant room");
        let mat = if st.wall == Mat::Concrete { Mat::Concrete } else { Mat::Steel };
        m.cube(mat, -bank / 2.0 - 1.5, c0 - 1.0, z + 0.3, bank / 2.0 + 1.5, c1 + 3.0, z + 3.2);
    }
    top
}

/// The piece of a corridor that holds a point along the building.
fn hall_at(halls: &Vec<(f64, f64, usize)>, x: f64) -> usize {
    let mut out = halls[0].2;
    for h in halls.iter() {
        if x >= h.0 - 0.05 && x <= h.1 + 0.05 {
            out = h.2;
        }
    }
    out
}

/// One bay of toilets, two rooms side by side off the corridor, which the
/// plumbing code asks for in a building where people work or learn.
pub fn toilet_bay(m: &mut Model, a: f64, b: f64, c1: f64, y1: f64, z: f64, h: f64, corridor: usize) -> (Vec<(f64, f64, usize)>, f64) {
    let mid = (a + b) / 2.0;
    let ta = m.space("toilets", a, c1, mid, y1, h, 0.0, false);
    let tb = m.space("toilets", mid, c1, b, y1, h, 0.0, false);
    way(m, corridor, ta, a + 0.9, c1, 1.0);
    way(m, corridor, tb, b - 0.9, c1, 1.0);
    if m.lod == 0 {
        part(m, p2(mid, c1), p2(mid, y1), z, h, 0.12, &[]);
        let n = max(2.0, min(6.0, ((mid - a - 0.6) / 1.4).floor())) as usize;
        for k in 0..n {
            m.bath(a + 0.3, c1 + 1.9 + k as f64 * 1.4, z);
            m.bath(b - 1.6, c1 + 1.9 + k as f64 * 1.4, z);
        }
    }
    (vec![(a, mid, ta), (mid, b, tb)], a + 0.9)
}

/// Splits one bay into rooms. Returns the stretches of outside wall with the
/// room behind each, and where the bay's door is.
pub fn unit_plan(m: &mut Model, prog: Program, a: f64, b: f64, up: bool, c0: f64, c1: f64, y0: f64, y1: f64, z: f64, h: f64, load: f64, corridor: usize, rng: &mut Rng) -> (Vec<(f64, f64, usize)>, f64) {
    let bw = b - a;
    // Distance from the corridor to a coordinate.
    let y = |v: f64| if up { c1 + v } else { c0 - v };
    let deep = if up { y1 - c1 } else { c0 - y0 };
    let edge = if up { c1 } else { c0 };
    let sp = |m: &mut Model, name: &str, u0: f64, u1: f64, v0: f64, v1: f64, live: bool| -> usize {
        let (p, q) = (min(y(v0), y(v1)), max(y(v0), y(v1)));
        m.space(name, a + u0, p, a + u1, q, h, load, live)
    };
    let full = m.lod == 0;
    match prog {
        Program::Homes => {
            let strip = 2.4;
            let hall_w = bw - 2.6;
            let split = bw * 0.53;
            let hall = sp(m, "entrance hall", 0.0, hall_w, 0.0, strip, false);
            let bath = sp(m, "bathroom", hall_w, bw, 0.0, strip, false);
            let live = sp(m, "living room", 0.0, split, strip, deep, true);
            let bed = sp(m, "bedroom", split, bw, strip, deep, true);
            let dx = a + 1.0;
            way(m, corridor, hall, dx, edge, 1.0);
            if full {
                let t = 0.12;
                part(m, p2(a, y(strip)), p2(b, y(strip)), z, h, t, &[door(1.2, 0.95, 2.05), door((split + hall_w) / 2.0, 0.95, 2.05)]);
                part(m, p2(a + hall_w, y(0.0)), p2(a + hall_w, y(strip)), z, h, t, &[door(strip / 2.0 + 0.3, 0.95, 2.05)]);
                part(m, p2(a + split, y(strip)), p2(a + split, y(deep)), z, h, t, &[]);
                way(m, hall, live, a + 1.2, y(strip), 0.95);
                way(m, hall, bed, a + (split + hall_w) / 2.0, y(strip), 0.95);
                way(m, hall, bath, a + hall_w, y(strip / 2.0 + 0.3), 0.95);
                let lo = min(y(strip), y(deep));
                m.sofa(a + 0.5, if up { lo + 3.4 } else { lo + 0.6 }, z, 2.1);
                m.table(a + 1.0, if up { lo + 1.9 } else { lo + 2.4 }, z, 1.4, 0.8, 4);
                m.bed(a + split + 0.6, if up { lo + 1.6 } else { lo + 0.6 }, z, 1.6);
                m.bath(a + hall_w + 0.4, if up { y(0.0) + 0.2 } else { y(strip) + 0.2 }, z);
            }
            (vec![(a, a + split, live), (a + split, b, bed)], dx)
        }
        Program::Hotel => {
            let strip = 2.3;
            let bath_w = 2.3;
            let lobby = sp(m, "entry", 0.0, bw - bath_w, 0.0, strip, false);
            let bath = sp(m, "bathroom", bw - bath_w, bw, 0.0, strip, false);
            let room = sp(m, "guest room", 0.0, bw, strip, deep, true);
            let dx = a + (bw - bath_w) / 2.0;
            way(m, corridor, lobby, dx, edge, 1.0);
            // The entry opens into the room for the whole width beside the
            // bathroom. Nothing is built across it, and the plan says so,
            // with the width that is really open. On a bent building the
            // frame stretches a little, so the width is measured where the
            // opening is built and not in the local plan.
            let gap = (p2(a, y(strip)), p2(a + bw - bath_w, y(strip)));
            m.link(lobby, room, dx, y(strip), dist2(m.world(gap.0), m.world(gap.1)));
            if full {
                m.line(4, gap.0, gap.1, 0.0);
                part(m, p2(a + bw - bath_w, y(strip)), p2(b, y(strip)), z, h, 0.12, &[]);
                part(m, p2(a + bw - bath_w, y(0.0)), p2(a + bw - bath_w, y(strip)), z, h, 0.12, &[door(strip / 2.0 + 0.2, 0.95, 2.05)]);
                way(m, lobby, bath, a + bw - bath_w, y(strip / 2.0 + 0.2), 0.95);
                let lo = min(y(strip), y(deep));
                m.bed(a + 0.6, lo + 1.2, z, 1.8);
                m.bath(a + bw - bath_w + 0.4, if up { y(0.0) + 0.2 } else { y(strip) + 0.2 }, z);
            }
            (vec![(a, b, room)], dx)
        }
        _ => {
            let name = match prog {
                Program::School => "classroom",
                Program::Hospital => "ward",
                _ => if rng.chance(0.18) { "meeting room" } else { "office" },
            };
            let room = sp(m, name, 0.0, bw, 0.0, deep, false);
            m.spaces[room].load = load;
            let dx = a + 0.9;
            way(m, corridor, room, dx, edge, 1.0);
            if full {
                let lo = min(y(0.0), y(deep));
                if prog == Program::School {
                    for i in 0..4 {
                        for j in 0..3 {
                            m.table(a + 1.5 + i as f64 * (bw - 2.6) / 4.0, lo + 1.4 + j as f64 * 1.7, z, 1.2, 0.5, 1);
                        }
                    }
                } else if prog == Program::Hospital {
                    m.bed(a + 1.2, lo + 2.4, z, 1.0);
                    m.bed(b - 2.2, lo + 2.4, z, 1.0);
                } else if name == "meeting room" {
                    m.table(a + 1.2, lo + 2.2, z, bw - 2.4, 1.3, 8);
                } else {
                    m.table(a + 0.6, lo + 1.4, z, 1.6, 0.8, 1);
                    m.table(b - 2.2, lo + 3.6, z, 1.6, 0.8, 1);
                }
            }
            (vec![(a, b, room)], dx)
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Form {
    Box,
    Taper,
    Twist,
    Round,
    Setback,
    Triangle,
    Organic,
    Diagrid,
    /// Found by search.
    Made,
}

/// The outline of a tower at a share `t` of its height.
fn outline(form: Form, w: f64, d: f64, t: f64, seed: f64) -> Vec<V2> {
    let mut v = Vec::new();
    match form {
        Form::Round | Form::Diagrid | Form::Organic => {
            let n = 48;
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let k = match form {
                    Form::Diagrid => 0.84 + 0.2 * sin(PI * (0.12 + t * 0.8)) - 0.3 * smooth((t - 0.7) / 0.3),
                    Form::Organic => 1.0 + 0.09 * sin(a * 3.0 + t * 3.5 + seed) + 0.05 * sin(a * 2.0 - t * 4.0) - 0.16 * t * t,
                    _ => 1.0,
                };
                v.push(p2(w / 2.0 * k * cos(a), d / 2.0 * k * sin(a)));
            }
        }
        Form::Triangle => {
            // Three long sides with cut corners.
            let r = w * 0.72;
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU - PI / 2.0;
                for s in [-0.2, 0.2] {
                    let k = 1.0 - 0.18 * t;
                    v.push(p2(r * k * cos(a + s), r * k * sin(a + s)));
                }
            }
        }
        _ => {
            let k = if form == Form::Taper { 1.0 - 0.38 * t } else { 1.0 };
            let turn = if form == Form::Twist { t * PI * 0.5 } else { 0.0 };
            let (c, s) = (cos(turn), sin(turn));
            for q in [p2(-1.0, -1.0), p2(1.0, -1.0), p2(1.0, 1.0), p2(-1.0, 1.0)] {
                let (x, y) = (q.x * w / 2.0 * k, q.y * d / 2.0 * k);
                v.push(p2(c * x - s * y, s * x + c * y));
            }
        }
    }
    v
}

/// One storey of glass between two outlines.
fn curtain(m: &mut Model, lo: &Vec<V2>, hi: &Vec<V2>, z: f64, h: f64, diagrid: bool, level: usize) {
    m.el(Kind::CurtainWall, "curtain wall");
    let n = lo.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let l = dist2(lo[i], lo[j]);
        let k = if m.lod > 0 { 1 } else { max(1.0, (l / 1.6 + 0.5).floor()) as usize };
        for q in 0..k {
            let (t0, t1) = (q as f64 / k as f64, (q + 1) as f64 / k as f64);
            let at = |p: &Vec<V2>, t: f64, z: f64| p3(lerp(p[i].x, p[j].x, t), lerp(p[i].y, p[j].y, t), z);
            let (a, b, c, d) = (at(lo, t0, z), at(lo, t1, z), at(hi, t1, z + h), at(hi, t0, z + h));
            self_quad(m, a, b, c, d);
            if m.lod == 0 && !diagrid {
                m.bar(Mat::Steel, a, d, 0.07, 0.14);
            }
        }
        // The edge of the floor, seen as a band.
        let out = |p: V2, k: f64| p2(p.x * k, p.y * k);
        let (a, b) = (out(lo[i], 1.004), out(lo[j], 1.004));
        m.quad(Mat::Steel, p3(a.x, a.y, z - 0.35), p3(b.x, b.y, z - 0.35), p3(b.x, b.y, z + 0.18), p3(a.x, a.y, z + 0.18));
        if diagrid && i % 4 == (level % 4) && level % 1 == 0 {
            let _ = i;
        }
    }
}
fn self_quad(m: &mut Model, a: V3, b: V3, c: V3, d: V3) {
    m.quad(Mat::Glass, a, b, c, d);
}

/// The lifts and stairs that a tower needs.
struct Shaft {
    w: f64,
    d: f64,
    gx: usize,
    gy: usize,
    lifts: usize,
    cw: f64,
    cd: f64,
    fill: f64,
}

/// A tower or a group of towers that the engine designs within a wish.
pub fn made(m: &mut Model, wish: &tower::Wish, rng: &mut Rng) -> f64 {
    dressed(m, wish, rng, &mut |_| {}).0
}

/// The same, after `dress` has given the towers what they wear. Returns the
/// height and the towers.
pub fn dressed(m: &mut Model, wish: &tower::Wish, rng: &mut Rng, dress: &mut dyn FnMut(&mut Vec<tower::Gene>)) -> (f64, Vec<tower::Gene>) {
    let floors = if wish.floors < 8 { 8 } else { wish.floors };
    let wish = tower::Wish { floors, ..*wish };
    let h = if wish.homes { 3.5 } else { 4.0 };
    let sizes = |width: f64, floors: usize| -> (f64, V2) {
        let c = shaft_for(Form::Made, floors, width, wish.homes);
        (c.w, p2(c.cw / 2.0, c.cd / 2.0))
    };
    let (fine, tries) = if m.lod == 0 { (56, 420) } else { (28, 110) };
    let mut group = tower::design(&wish, &sizes, fine, tries, rng);
    if !wish.homes {
        // Desks sit within reach of daylight, so a floor too deep is drawn in.
        for g in group.genes.iter_mut() {
            let f = g.floors * 2 / 3;
            for _ in 0..12 {
                if tower::within(&g.plate(f as f64, f, false), g.core).y - g.core.y <= 12.4 {
                    break;
                }
                g.scale *= 0.97;
            }
        }
    }
    dress(&mut group.genes);
    let st = style("international");
    let was = m.frame;
    if m.lod == 0 {
        tower::describe(m, &group.design);
    }
    if group.podium.0 > 0 {
        tower::podium(m, group.podium.1, group.podium.2, group.podium.0, false, rng);
        m.frame = was;
    }
    let mut top = 0.0;
    for g in group.genes.iter() {
        m.frame = nudge(was, g.home);
        top = max(top, tall(m, &st, Form::Made, g.floors, g.width, wish.homes, Some(g), rng));
    }
    m.frame = was;
    top = max(top, tower::join(m, &group, 0.3, h, rng));
    m.frame = was;
    (top, group.genes)
}

/// A frame moved by a distance along its own axes.
fn nudge(f: Frame, d: V2) -> Frame {
    Frame { x: f.x + f.c * d.x - f.s * d.y, y: f.y + f.s * d.x + f.c * d.y, ..f }
}

/// A tower around a core of lifts and two exit stairs.
pub fn tower(m: &mut Model, st: &Style, form: Form, floors: usize, width: f64, homes: bool, rng: &mut Rng) -> f64 {
    tall(m, st, form, floors, width, homes, None, rng)
}
fn shaft_for(form: Form, floors: usize, width: f64, homes: bool) -> Shaft {
    let sw = 1.25;
    let shaft = 2.0 * sw + 0.16 + 0.24;
    let pass = 1.8;
    let group = 4.0 * 2.33;
    let cd1 = 6.6;
    // Size the lifts for the floor area, and the floor for the core.
    let (mut gx, mut gy) = (1usize, 1usize);
    let (mut w, mut d) = (0.0, 0.0);
    let (mut lifts, mut cw, mut cd) = (0usize, 0.0, 0.0);
    let mut fill = 0.0;
    for _ in 0..14 {
        cw = gx as f64 * group + 2.0 * pass + 2.0 * shaft;
        cd = gy as f64 * cd1;
        let span = if homes { 8.5 } else { 11.0 };
        w = max(width, cw + 2.0 * span * 0.8);
        d = min(w, cd + 2.0 * span);
        if form == Form::Setback {
            // The shaft may stand on a quarter of the lot, so the lot is wide.
            w = max(width, (cw + 9.0) * 2.0);
            d = max(w * 0.62, (cd + 14.0) * 2.0);
        } else if form == Form::Round || form == Form::Diagrid || form == Form::Organic {
            let r = root(cw * cw + cd * cd) + 13.0;
            // A round floor can only be as wide as daylight allows.
            let k = if form == Form::Round { 0.72 } else { 0.62 };
            w = max(r, min(width, (cd + 25.0) / k));
            d = w;
        } else if form == Form::Twist {
            w = max(width, root(cw * cw + cd * cd) + 8.0);
            // A wide floor grows long, so that daylight still reaches in.
            d = min(w, (cd + 25.0) / 0.72);
        } else if form == Form::Made {
            // Wide enough for the core and a ring of rooms
            // around it, and no wider than daylight reaches.
            let need = root((cw + 14.0) * (cd + 14.0));
            w = max(need, min(width, (cd + 25.0) / 0.97));
            d = w;
        } else if form == Form::Triangle {
            w = max(width, cw * 1.75);
            d = w;
        } else if form == Form::Taper {
            w = max(width, (cw + 5.0) / 0.62);
            d = max((cd + 12.0) / 0.62, min(w * 0.8, (cd + 25.0) / 0.76));
        }
        fill = match form {
            Form::Round | Form::Diagrid | Form::Organic => 0.785,
            Form::Triangle => 0.72,
            Form::Setback => 0.42,
            Form::Made => 0.92,
            Form::Taper => 0.67,
            _ => 1.0,
        };
        lifts = max(2.0, ceil(w * d * fill * floors as f64 / 4181.0)) as usize;
        let groups = (lifts + 7) / 8;
        if groups <= gx * gy {
            break;
        }
        if gy <= gx {
            gy += 1;
        } else {
            gx += 1;
        }
    }
    if lifts > gx * gy * 8 {
        lifts = gx * gy * 8;
    }
    // Behind the lift groups sits a bay for the toilets, which every floor of
    // a tower needs. The rooms around the core keep the depth they had, so
    // that the way out stays as short as it was.
    Shaft { w, d, gx, gy, lifts, cw, cd: cd + BAY, fill }
}
fn tall(m: &mut Model, st: &Style, form: Form, floors: usize, width: f64, homes: bool, gene: Option<&tower::Gene>, rng: &mut Rng) -> f64 {
    let floors = if floors < 8 { 8 } else { floors };
    let h = if homes { 3.5 } else { 4.0 };
    // The ceiling hangs under beams that reach from the core to the glass.
    let clear = h - 0.75;
    let sw = 1.25;
    let shaft = 2.0 * sw + 0.16 + 0.24;
    let pass = 1.8;
    let group = 4.0 * 2.33;
    let cd1 = 6.6;
    let Shaft { w, d, gx, gy, lifts, cw, cd, fill } = shaft_for(form, floors, width, homes);
    let gross = w * d * fill * floors as f64;
    let home = m.frame;
    let first = m.lod == 0 && !m.facts.iter().any(|f| f.0 == "Lifts");
    let (kx0, kx1) = (-cw / 2.0, cw / 2.0);
    let (ky0, ky1) = (-cd / 2.0, cd / 2.0);
    let street = 30.48;
    let total = floors as f64 * h;
    let masonry = form == Form::Setback;
    if first {
        m.fact("Gross floor area", format!("{} m2", gross as i64));
        m.fact("Lifts", format!("{} in {} groups", lifts, gx * gy));
        m.fact("Core", format!("{} percent of a typical floor", (cw * cd * 100.0 / (w * d * if masonry { 0.25 } else { fill })) as i64));
        m.fact("Slenderness", format!("1 to {}", ((total / min(w, d)) * 10.0) as i64 as f64 / 10.0));
        m.check("lift.area", gross / lifts as f64, 4181.0, true);
        m.check("corridor.width", pass, 1.118, false);
        m.check("exit.deadend", if gx > 0 { 1.2 } else { 0.0 }, 6.096, true);
    }
    let mut z = 0.3;
    let mut plates: Vec<Plate> = Vec::new();
    m.storey = 0;
    m.el(Kind::Footing, "plinth");
    if gene.is_none() {
        m.drum(Mat::Paving, 0.0, 0.0, w * 0.95, -0.1, 0.0, 64);
    }
    if let Some(g) = gene {
        m.prism(Mat::Granite, &g.plate(0.0, 0, true), -0.4, 0.05);
    } else {
        m.cube(Mat::Granite, -w / 2.0 - 0.3, -d / 2.0 - 0.3, -0.4, w / 2.0 + 0.3, d / 2.0 + 0.3, if form == Form::Box || masonry { 0.28 } else { 0.05 });
    }
    let seed = rng.range(0.0, 6.0);
    let mut inset = 0.0;
    let mut prior = (-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
    let desk_every = if floors > 40 { 2 } else { 1 };
    for f in 0..floors {
        m.storey = f as i32;
        m.stand_on(z);
        if m.lod == 0 {
            m.storeys.push(Storey { level: z, height: h });
        }
        let (t0, t1) = (f as f64 / floors as f64, (f + 1) as f64 / floors as f64);
        let mut r = (-w / 2.0, -d / 2.0, w / 2.0, d / 2.0);
        // The edge of this storey where it is not the plate of the tower,
        // as on a podium, which is wider.
        let mut face: Option<Vec<V2>> = None;
        let (lo, hi);
        if masonry {
            // The 1916 rule, taken in steps of four storeys.
            let limit_z = street * 1.5;
            let step_top = ((f / 4) + 1) as f64 * 4.0 * h + 0.3;
            let want = max(0.0, (step_top - limit_z) / 3.0);
            // On a quarter of the lot the tower may go on without limit.
            let most = min(w, d) * 0.5;
            let mut i = min(want, most);
            while i > 0.0 && (w - 2.0 * i) * (d - 2.0 * i) < w * d * 0.245 {
                i -= 0.25;
            }
            if want > 0.0 && (w - 2.0 * want) * (d - 2.0 * want) <= w * d * 0.25 || want >= most {
                // Hold at a quarter exactly.
                i = 0.0;
                while (w - 2.0 * i) * (d - 2.0 * i) > w * d * 0.25 {
                    i += 0.05;
                }
            }
            inset = max(inset, i);
            r = (-w / 2.0 + inset, -d / 2.0 + inset, w / 2.0 - inset, d / 2.0 - inset);
            let share = (r.2 - r.0) * (r.3 - r.1) / (w * d);
            let top = z + h - 0.3;
            if m.lod == 0 {
                if share <= 0.25 {
                    m.check("zoning.tower", share, 0.25, true);
                } else {
                    m.check("zoning.plane", top / (limit_z + 3.0 * inset), 1.0, true);
                }
            }
            lo = vec![p2(r.0, r.1), p2(r.2, r.1), p2(r.2, r.3), p2(r.0, r.3)];
            hi = lo.clone();
            if f > 0 && r.0 - prior.0 > 0.2 {
                m.el(Kind::Slab, "terrace");
                m.cube(Mat::Limestone, prior.0 - 0.18, prior.1 - 0.18, z - 0.4, prior.2 + 0.18, prior.3 + 0.18, z - 0.02);
                let c = [p2(prior.0, prior.1), p2(prior.2, prior.1), p2(prior.2, prior.3), p2(prior.0, prior.3)];
                for i in 0..4 {
                    m.wall(Kind::Wall, st.wall, c[i], c[(i + 1) % 4], z - 0.02, 1.09, 0.3, &[]);
                }
            }
            prior = r;
        } else {
            if let Some(g) = gene {
                // Everything on the floor moves with its core.
                m.frame = nudge(home, g.shift(f));
                lo = fuse::plate(g, f as f64, f);
                let next = if f + 1 < floors || g.wear.is_none() && g.art.is_none() { fuse::plate(g, (f + 1) as f64, f) } else { lo.clone() };
                // A jump is a step in the building, and a small change a lean.
                let mut jump = 0.0;
                for i in 0..lo.len() {
                    jump = max(jump, dist2(lo[i], next[i]));
                }
                if jump > 1.6 && f + 1 < floors {
                    tower::step_back(m, &lo, &next, z + h, rng);
                    hi = lo.clone();
                } else {
                    hi = next.clone();
                }
                let q = g.podium;
                if f < q.0 {
                    let mut base = tower::foot(g, q.1, q.2);
                    let o = g.shift(f);
                    for v in base.iter_mut() {
                        *v = p2(v.x - o.x, v.y - o.y);
                    }
                    // This storey is the podium, so the podium is its floor
                    // and its wall, and the rooms of it are held to the
                    // podium and not to the plate of the tower above.
                    face = Some(base.clone());
                    m.el(Kind::Slab, "podium slab");
                    m.prism(Mat::Partition, &base, z - 0.3, z - 0.02);
                    tower::skin(m, g, &base, &base, z, h, f);
                    if f + 1 == q.0 {
                        tower::step_back(m, &base, &next, z + h, rng);
                    }
                }
            } else {
                lo = outline(form, w, d, t0, seed);
                hi = outline(form, w, d, t1, seed);
            }
        }
        if m.lod == 0 {
            let o = gene.map_or(p2(0.0, 0.0), |g| g.shift(f));
            let mut edge: Vec<V2> = lo.iter().map(|p| p2(p.x + o.x, p.y + o.y)).collect();
            if let Some(g) = gene {
                if f < g.podium.0 {
                    edge = tower::foot(g, g.podium.1, g.podium.2);
                }
            }
            plates.push(Plate { edge, hold: vec![[kx0 + o.x, ky0 + o.y, kx1 + o.x, ky1 + o.y]], shun: Vec::new(), must: Vec::new(), z, h });
        }
        // The wide floors at the foot hold more than 500 people, and need more
        // than the two stairs of the core.
        let crowd = masonry && (r.2 - r.0) * (r.3 - r.1) / 13.94 > 470.0;
        // Floors.
        if m.lod == 0 {
            // The outline of the storey, as a glazed wall in the plan. The
            // plan of a tower held the core alone before this, and nothing
            // could be measured against the edge of the storey.
            let seen = match &face {
                Some(v) => v.clone(),
                None => lo.clone(),
            };
            for i in 0..seen.len() {
                m.line(1, seen[i], seen[(i + 1) % seen.len()], 0.1);
            }
            m.el(Kind::Slab, "floor slab");
            let mut slim = Vec::new();
            for p in lo.iter() {
                slim.push(p2(p.x * 0.995, p.y * 0.995));
            }
            if f == 0 {
                m.prism(Mat::FloorStone, &slim, z - 0.3, z);
            } else {
                // The ring outside the core, then the core with its shafts.
                // On a transfer floor the stairs from below still arrive where
                // the core stood.
                let mut inner = [kx0, ky0, kx1, ky1];
                let mut old = p2(0.0, 0.0);
                if let Some(g) = gene {
                    let (a, b) = (g.shift(f - 1), g.shift(f));
                    old = p2(a.x - b.x, a.y - b.y);
                    let e = p2(max(old.x, -old.x), max(old.y, -old.y));
                    let most = tower::within(&lo, p2(kx1, ky1));
                    let (x, y) = (kx1 + e.x + 0.2, ky1 + e.y + 0.2);
                    if e.x + e.y > 0.2 && x < most.x && y < most.y {
                        inner = [-x, -y, x, y];
                    } else {
                        old = p2(0.0, 0.0);
                    }
                }
                if !masonry {
                    ring_floor(m, &slim, inner, z - 0.3, z);
                }
                let mut holes = vec![
                    [kx0 + 0.1, ky0 + 1.35, kx0 + shaft - 0.1, ky0 + 6.0],
                    [kx1 - shaft + 0.1, ky0 + 1.35, kx1 - 0.1, ky0 + 6.0],
                ];
                for g in 0..gy {
                    let cy = ky0 + (g as f64 + 0.5) * cd1;
                    holes.push([kx0 + shaft + pass, cy - 3.25, kx1 - shaft - pass, cy - 1.52]);
                    holes.push([kx0 + shaft + pass, cy + 1.52, kx1 - shaft - pass, cy + 3.25]);
                }
                if inner[2] > kx1 {
                    for q in 0..2 {
                        let b = holes[q];
                        holes.push([b[0] + old.x, b[1] + old.y, b[2] + old.x, b[3] + old.y]);
                    }
                }
                if crowd {
                    for x in [kx1 + 6.0, kx0 - 6.0 - shaft] {
                        holes.push([x + 0.1, ky0 + 1.35, x + shaft - 0.1, ky0 + 6.0]);
                    }
                }
                let all = if masonry { [r.0, r.1, r.2, r.3] } else { inner };
                deck(m, Mat::Concrete, all, z - 0.3, z, &holes);
            }
        }
        // Rooms. The four sides of the floor join at the corners.
        let (mut ex, mut ey) = ((r.2 - r.0) / 2.0, (r.3 - r.1) / 2.0);
        if !masonry {
            let k = match form {
                Form::Round => 0.72,
                Form::Diagrid | Form::Organic => 0.62,
                Form::Triangle => 0.5,
                Form::Twist => 0.72,
                Form::Taper => 1.0 - 0.38 * t1,
                _ => 1.0,
            };
            ex = max(w / 2.0 * k, kx1 + 1.0);
            ey = max(d / 2.0 * k, ky1 + 1.0);
            // The rooms may not reach past the floor they stand on. The
            // share above is what each shape usually allows; this holds it
            // to what the plate of this storey really is.
            let q = match &face {
                Some(v) => tower::within(v, p2(kx1, ky1)),
                None => tower::within(&lo, p2(kx1, ky1)),
            };
            if form == Form::Made {
                ex = q.x;
                ey = q.y;
            } else {
                ex = min(ex, q.x);
                ey = min(ey, q.y);
            }
        }
        if m.lod == 0 {
            let load = if homes { 18.58 } else { 13.94 };
            let zone = if f == 0 { "lobby" } else if homes { "apartments" } else { "open office" };
            let n = m.space(zone, -ex, ky1, ex, ey, clear, load, false);
            let s = m.space(zone, -ex, -ey, ex, ky0, clear, load, false);
            let e = m.space(zone, kx1, ky0, ex, ky1, clear, load, false);
            let o = m.space(zone, -ex, ky0, kx0, ky1, clear, load, false);
            m.link(n, e, (kx1 + ex) / 2.0, ky1, ex - kx1);
            m.link(s, e, (kx1 + ex) / 2.0, ky0, ex - kx1);
            m.link(n, o, (kx0 - ex) / 2.0, ky1, ex - kx1);
            m.link(s, o, (kx0 - ex) / 2.0, ky0, ex - kx1);
            // The four zones are parts of one open plate. Where two of them
            // meet there is no wall, so the plan records the boundary as
            // open for its whole width. Thickness is none, because nothing
            // is built there and nothing can be carried on it.
            for (u0, u1) in [(kx1, ex), (-ex, kx0)] {
                m.line(4, p2(u0, ky1), p2(u1, ky1), 0.0);
                m.line(4, p2(u0, ky0), p2(u1, ky0), 0.0);
            }
            let hall = m.space("lift hall", kx0 + shaft, ky0, kx1 - shaft, ky1, clear, 0.0, false);
            let sa = m.space("exit stair A", kx0, ky0, kx0 + shaft, ky0 + cd1, clear, 0.0, false);
            let sb = m.space("exit stair B", kx1 - shaft, ky0, kx1, ky0 + cd1, clear, 0.0, false);
            m.spaces[sa].exit = true;
            m.spaces[sb].exit = true;
            if crowd {
                for (x, zone, name) in [(kx1 + 6.0, e, "exit stair C"), (kx0 - 6.0 - shaft, o, "exit stair D")] {
                    let extra = m.space(name, x, ky0, x + shaft, ky0 + cd1, clear, 0.0, false);
                    m.spaces[extra].exit = true;
                    m.spaces[zone].area -= shaft * cd1;
                    if let Some(p) = plates.last_mut() {
                        p.shun.push([x, ky0, x + shaft, ky0 + cd1]);
                    }
                    way(m, zone, extra, x + shaft, ky0 + 0.8, 1.0);
                    part(m, p2(x, ky0), p2(x + shaft, ky0), z, clear, 0.2, &[]);
                    part(m, p2(x, ky0 + cd1), p2(x + shaft, ky0 + cd1), z, clear, 0.2, &[]);
                    part(m, p2(x, ky0), p2(x, ky0 + cd1), z, clear, 0.2, &[]);
                    part(m, p2(x + shaft, ky0), p2(x + shaft, ky0 + cd1), z, clear, 0.2, &[door(0.8, 1.0, 2.1)]);
                    if f > 0 {
                        m.storey = f as i32 - 1;
                        m.exit_stair(x + 0.13, ky0 + 0.15, z - h, h, sw, false);
                        m.storey = f as i32;
                    }
                }
            }
            let (pa, pb) = (kx0 + shaft + pass / 2.0, kx1 - shaft - pass / 2.0);
            for px in [pa, pb] {
                m.link(n, hall, px, ky1, 1.2);
                m.link(s, hall, px, ky0, 1.2);
            }
            way(m, hall, sa, kx0 + shaft, ky0 + 0.8, 1.0);
            way(m, hall, sb, kx1 - shaft, ky0 + 0.8, 1.0);
            // The walls of the core grow with the storeys they carry, and
            // grow outwards, so the shafts stay clear.
            let t = limit(ceil((0.15 + 0.0125 * (floors - f) as f64) * 20.0) / 20.0, 0.25, 1.1);
            let grow = (t - 0.25) / 2.0;
            // The walls inside it grow too, away from the stairs.
            let t2 = limit(ceil((0.18 + 0.005 * (floors - f) as f64) * 20.0) / 20.0, 0.2, 0.5);
            let thin = (t2 - 0.2) / 2.0;
            let cu = cw;
            let gate = |y: f64, rev: bool| -> Vec<Open> {
                let mut v = vec![door(shaft + pass / 2.0, 1.2, 2.15), door(cu - shaft - pass / 2.0, 1.2, 2.15)];
                let _ = (y, rev);
                v[0].fill = Fill::Door;
                v
            };
            m.wall(Kind::Wall, Mat::Interior, p2(kx0, ky0 - grow), p2(kx1, ky0 - grow), z, clear + 0.1, t, &gate(ky0, false));
            m.wall(Kind::Wall, Mat::Interior, p2(kx1, ky1 + grow), p2(kx0, ky1 + grow), z, clear + 0.1, t, &gate(ky1, true));
            m.wall(Kind::Wall, Mat::Interior, p2(kx1 + grow, ky0), p2(kx1 + grow, ky1), z, clear + 0.1, t, &[]);
            m.wall(Kind::Wall, Mat::Interior, p2(kx0 - grow, ky1), p2(kx0 - grow, ky0), z, clear + 0.1, t, &[]);
            // The toilets fill the bay behind the lifts, on both sides of the
            // hall, on every floor.
            let mut toilets = Vec::new();
            let ty = ky1 - BAY;
            if ty > ky0 + 1.4 {
                toilets.push(door(ty - ky0 + 1.4, 0.95, 2.1));
                let ta = m.space("toilets", kx0, ty, kx0 + shaft, ky1, clear, 0.0, false);
                let tb = m.space("toilets", kx1 - shaft, ty, kx1, ky1, clear, 0.0, false);
                way(m, hall, ta, kx0 + shaft, ty + 1.4, 0.95);
                way(m, hall, tb, kx1 - shaft, ty + 1.4, 0.95);
                part(m, p2(kx0, ty), p2(kx0 + shaft, ty), z, clear, 0.2, &[]);
                part(m, p2(kx1 - shaft, ty), p2(kx1, ty), z, clear, 0.2, &[]);
                for k in 0..2 {
                    m.bath(kx0 + 0.3, ty + 0.4 + k as f64 * 1.4, z);
                    m.bath(kx1 - 1.6, ty + 0.4 + k as f64 * 1.4, z);
                }
            }
            let mut sd = vec![door(0.8, 1.0, 2.1)];
            for q in toilets.iter() {
                sd.push(*q);
            }
            part(m, p2(kx0 + shaft + thin, ky0), p2(kx0 + shaft + thin, ky1), z, clear, t2, &sd);
            part(m, p2(kx1 - shaft - thin, ky0), p2(kx1 - shaft - thin, ky1), z, clear, t2, &sd);
            if f + 1 < floors {
                m.exit_stair(kx0 + 0.15, ky0 + 0.15, z, h, sw, false);
                m.exit_stair(kx1 - shaft + 0.1, ky0 + 0.15, z, h, sw, false);
            }
            // Lifts, four on each side of a hall.
            let mut left = lifts;
            for g in 0..gx * gy {
                let col = g % gx;
                let row = g / gx;
                let bx = kx0 + shaft + pass + col as f64 * group;
                let cy = ky0 + (row as f64 + 0.5) * cd1;
                for k in 0..8 {
                    if left == 0 {
                        break;
                    }
                    left -= 1;
                    let x = bx + (k / 2) as f64 * 2.33;
                    if k % 2 == 0 {
                        m.lift(x, cy + 1.5, z - 0.3, h, false, f % 7 == 0);
                    } else {
                        m.lift(x, cy - 3.25, z - 0.3, h, true, f % 7 == 3);
                    }
                }
            }
            if f == 0 {
                way(m, s, OUTSIDE, 0.0, -ey, 1.8);
                way(m, n, OUTSIDE, 0.0, ey, 1.8);
                way(m, e, OUTSIDE, ex, 0.0, 1.8);
                way(m, o, OUTSIDE, -ex, 0.0, 1.8);
                m.el(Kind::Furniture, "reception");
                m.cube(Mat::Marble, -3.0, ky0 - 3.0, z, 3.0, ky0 - 2.2, z + 1.1);
            } else if f % desk_every == 0 {
                m.el(Kind::Furniture, "desks");
                let rows = 2;
                for q in 0..rows {
                    let n = ((2.0 * ex - 3.0) / 3.2).floor() as usize;
                    for i in 0..n {
                        let x = -ex + 2.0 + i as f64 * 3.2;
                        for side in [-1.0, 1.0] {
                            let y = side * (ky1 + 1.9 + q as f64 * 2.6);
                            if y * side + 0.9 > ey {
                                continue;
                            }
                            m.cube(Mat::FloorWood, x, y - 0.4, z + 0.7, x + 1.6, y + 0.4, z + 0.74);
                            m.cube(Mat::DarkTimber, x + 0.55, y - side * 0.85, z + 0.42, x + 1.05, y - side * 0.85 + 0.4, z + 0.9);
                        }
                    }
                }
            }
            if f == floors * 2 / 3 && !homes {
                let far = max(ey - ky1, 0.0);
                m.check("lease.span", far, 12.8, true);
            }
        }
        if m.lod > 0 && masonry {
            m.space("floor", r.0, r.1, r.2, r.3, clear, 0.0, false);
        }
        if m.lod > 0 && !masonry {
            // From outside, the floors and the core still show.
            let mut slim = Vec::new();
            for (i, p) in lo.iter().enumerate() {
                if lo.len() < 13 || i % 3 == 0 {
                    slim.push(p2(p.x * 0.985, p.y * 0.985));
                }
            }
            m.el(Kind::Slab, "floor slab");
            m.prism(Mat::Partition, &slim, z - 0.3, z);
            m.cube(Mat::Interior, kx0, ky0, z, kx1, ky1, z + h);
        }
        if masonry {
            let c = [p2(r.0, r.1), p2(r.2, r.1), p2(r.2, r.3), p2(r.0, r.3)];
            // The spaces are inside, so the segments carry the north zone.
            let room = if m.spaces.is_empty() { NONE } else { m.spaces.len() - 1 };
            for i in 0..4 {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                let l = dist2(a, b);
                let entry = if f == 0 { l / 2.0 } else { -1.0 };
                facade(m, st, a, b, z, h, &[(0.0, l, room)], entry, f, f + 1 == floors, true);
                if m.lod == 0 {
                    let line = along(a, b);
                    m.el(Kind::Ornament, "pier");
                    let n = max(2.0, (l / 4.8).floor()) as usize;
                    for k in 0..n + 1 {
                        let u = 0.2 + (l - 0.4) * k as f64 / n as f64;
                        m.block(st.trim, &line, u - 0.3, u + 0.3, 0.1, 0.45, z, z + h);
                    }
                }
            }
        } else {
            match gene {
                Some(g) => if f >= g.podium.0 && !crate::bloom::wall(m, g, z, h, f) && !fuse::wear(m, g, &lo, &hi, z, h, f) {
                    tower::skin(m, g, &lo, &hi, z, h, f)
                },
                None => curtain(m, &lo, &hi, z, h, form == Form::Diagrid, f),
            }
        }
        z += h;
    }
    // The columns, from the roof down to the ground.
    m.frame = home;
    let grid = if homes { Grid { step: 6.5, reach: 5.6, inset: 1.0, load: 13.0, skin: 0.0 } } else { Grid { step: 8.4, reach: 7.2, inset: if masonry { 0.6 } else { 1.1 }, load: 13.5, skin: if masonry { 34.0 } else { 0.0 } } };
    for (f, row) in frame::frame(&plates, &grid).iter().enumerate() {
        m.storey = f as i32;
        frame::raise(m, Mat::Concrete, row, plates[f].z, plates[f].h, 0.3, floors >= 9);
    }
    // The diagrid's bars cross the whole height.
    if form == Form::Diagrid {
        m.storey = floors as i32 - 1;
        m.el(Kind::Beam, "diagrid");
        let steps = floors / 3;
        for i in 0..16 {
            for s in 0..steps {
                for dir in [-1.0, 1.0] {
                    let at = |k: usize| {
                        let t = min(1.0, k as f64 * 3.0 / floors as f64);
                        let o = outline(form, w, d, t, seed);
                        let idx = (i * 3) as f64 + dir * k as f64 * 1.5;
                        let base = idx.floor();
                        let fr = idx - base;
                        let q = |v: f64| o[(((v as i64) % 48 + 48) % 48) as usize];
                        let (a, b) = (q(base), q(base + 1.0));
                        p3(lerp(a.x, b.x, fr) * 1.01, lerp(a.y, b.y, fr) * 1.01, 0.3 + t * total)
                    };
                    m.bar(Mat::Whitewash, at(s), at(s + 1), 0.5, 0.5);
                }
            }
        }
    }
    m.storey = floors as i32 - 1;
    if let Some(g) = gene {
        m.frame = home;
        if g.art.is_some() {
            return crate::bloom::finish(m, g, z, h);
        }
        if g.wear.is_some() {
            return fuse::roof(m, g, z, rng);
        }
        tower::net(m, g, 0.3, h, g.podium.0);
        tower::stilts(m, g, 0.3, h);
        return tower::crown(m, g, z, rng);
    }
    m.el(Kind::Roof, "roof");
    let last = if masonry { vec![p2(prior.0, prior.1), p2(prior.2, prior.1), p2(prior.2, prior.3), p2(prior.0, prior.3)] } else { outline(form, w, d, 1.0, seed) };
    m.prism(Mat::Concrete, &last, z - 0.05, z + 0.35);
    let mut top = z + 0.35;
    if masonry {
        // A stepped crown and a spire.
        let mut half = (min(prior.2 - prior.0, prior.3 - prior.1)) / 2.0 - 1.5;
        for i in 0..5 {
            m.el(Kind::Ornament, "crown");
            let tall = 4.5 - i as f64 * 0.4;
            m.cube(st.wall, -half, -half, top, half, half, top + tall);
            for s in [-1.0, 1.0] {
                for k in 0..5 {
                    let u = -half + half * 2.0 * (k as f64 + 0.5) / 5.0;
                    m.cube(st.trim, u - 0.25, s * half - 0.2, top, u + 0.25, s * half + 0.2, top + tall + 0.8);
                    m.cube(st.trim, s * half - 0.2, u - 0.25, top, s * half + 0.2, u + 0.25, top + tall + 0.8);
                }
            }
            top += tall;
            half *= 0.72;
        }
        m.el(Kind::Ornament, "spire");
        m.lathe(Mat::Steel, 0.0, 0.0, &[(half, top), (half * 0.45, top + 6.0), (0.25, top + 12.0), (0.0, top + total * 0.12 + 14.0)], 12, 0.0, TAU, 0);
        top += total * 0.12 + 14.0;
    } else {
        m.el(Kind::Roof, "plant room");
        m.cube(Mat::Steel, kx0 * 0.8, ky0, top, kx1 * 0.8, ky1, top + 5.0);
        m.el(Kind::CurtainWall, "parapet");
        curtain(m, &last, &last, z + 0.35, 3.0, false, 0);
        if form == Form::Taper || form == Form::Twist {
            m.el(Kind::Ornament, "mast");
            m.lathe(Mat::Steel, 0.0, 0.0, &[(0.9, top + 5.0), (0.5, top + 14.0), (0.0, top + 5.0 + total * 0.16)], 10, 0.0, TAU, 2);
            top += total * 0.16;
        }
        top += 5.0;
    }
    top
}

/// The part of a convex floor outside a rectangle.
fn ring_floor(m: &mut Model, p: &Vec<V2>, core: [f64; 4], z0: f64, z1: f64) {
    let n = p.len();
    let (cx, cy) = (core[2], core[3]);
    // Where a ray from the centre leaves the core.
    let hit = |q: V2| -> V2 {
        let ax = if q.x < 0.0 { -q.x } else { q.x };
        let ay = if q.y < 0.0 { -q.y } else { q.y };
        let k = max(ax / cx, ay / cy);
        if k < 1e-9 { p2(0.0, 0.0) } else { p2(q.x / k, q.y / k) }
    };
    let corners = [p2(-cx, -cy), p2(cx, -cy), p2(cx, cy), p2(-cx, cy)];
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        // Cut the edge where rays through the core's corners cross it.
        let mut cuts = vec![0.0, 1.0];
        for c in corners.iter() {
            let den = (b.x - a.x) * c.y - (b.y - a.y) * c.x;
            if den > 1e-9 || den < -1e-9 {
                let t = (a.y * c.x - a.x * c.y) / den;
                let q = p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
                if t > 1e-6 && t < 1.0 - 1e-6 && q.x * c.x + q.y * c.y > 0.0 {
                    cuts.push(t);
                }
            }
        }
        for i in 1..cuts.len() {
            let mut j = i;
            while j > 0 && cuts[j - 1] > cuts[j] {
                cuts.swap(j - 1, j);
                j -= 1;
            }
        }
        for k in 0..cuts.len() - 1 {
            let e = |t: f64| p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t));
            let (u, v) = (e(cuts[k]), e(cuts[k + 1]));
            let (hu, hv) = (hit(u), hit(v));
            let at = |q: V2, z: f64| p3(q.x, q.y, z);
            m.quad(Mat::FloorStone, at(u, z1), at(v, z1), at(hv, z1), at(hu, z1));
            m.quad(Mat::Concrete, at(hu, z0), at(hv, z0), at(v, z0), at(u, z0));
            m.quad(Mat::Concrete, at(u, z0), at(v, z0), at(v, z1), at(u, z1));
        }
    }
}
