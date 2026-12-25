//! The shell of a room, and the small things that make it lived in.
//!
//! Every layer here is a rule that works on any rectangle, given its height,
//! its doors, its windows, what it is for, how it looks and how rich it is:
//! skirtings and cornices, panelling, ceilings, floor patterns, casings round
//! the doors, aedicules, hangings, curtains, pictures, lamps and clutter.
//! Nothing is placed by hand, and the same seed gives the same room anywhere.

use crate::furnish::{drape, Look, Room};
use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// What a room is for. The shell and the furniture both read it.
pub const WET: u8 = 0;
pub const SERVICE: u8 = 1;
pub const PUBLIC: u8 = 2;
pub const PRIVATE: u8 = 3;
pub const GRAND: u8 = 4;

pub fn use_of(name: &str) -> u8 {
    match name {
        "bathroom" | "en suite" | "toilet" | "spa" | "garderobe" | "bath house" => WET,
        "kitchen" | "shared kitchen" | "kitchen diner" | "medieval kitchen" | "castle kitchen" | "culina"
        | "utility room" | "laundry" | "pantry" | "medieval pantry" | "store" | "buttery" | "wine cellar"
        | "garage" | "workshop" | "byre" | "guard room" | "dungeon" | "laboratory" | "alchemist" => SERVICE,
        "great hall" | "throne room" | "chapel" | "library" | "ancestral hall" | "treasury" | "gallery"
        | "reception hall" | "drawing room" | "ballroom" => GRAND,
        "bedroom" | "main bedroom" | "single bedroom" | "chamber" | "loft chamber" | "bedchamber" | "solar"
        | "wing room" | "nursery" | "study bedroom" | "studio" | "cubiculum" | "guest room" | "wardrobe"
        | "study" | "suite" => PRIVATE,
        _ => PUBLIC,
    }
}

/// The finishes of one room: what the shell is made of and which patterns it
/// wears. Drawn from the look, the use, the size and the wealth.
#[derive(Clone)]
pub struct Scheme {
    pub look: Look,
    /// 0 plain, 1 palatial.
    pub rich: f64,
    pub use_: u8,
    pub wall: Mat,
    pub trim: Mat,
    pub wood: Mat,
    pub metal: Mat,
    pub stone: Mat,
    pub accent: Mat,
    pub cloth: Mat,
    /// 0 none, 1 dado high, 2 full height, 3 to the picture rail.
    pub wainscot: u8,
    /// 0 flush, 1 raised and fielded, 2 linenfold, 3 boiserie, 4 shiplap, 5 slats.
    pub panel: u8,
    /// 0 plain, 1 beamed, 2 coffered, 3 vaulted, 4 painted, 5 slatted, 6 trayed.
    pub ceiling: u8,
    /// 0 none, 1 herringbone, 2 chevron, 3 flagstones, 4 chequer, 5 medallion, 6 boards.
    pub floorwork: u8,
    /// 0 none, 1 plain, 2 moulded, 3 deep with dentils, 4 timber plate.
    pub cornice: u8,
    pub skirting: f64,
    pub dado: bool,
    pub picture_rail: bool,
}

/// A room's share of the triangle budget, and what it has spent.
pub struct Purse {
    pub was: usize,
    pub cap: usize,
    /// 2 full detail, 1 middling, 0 the big pieces only.
    pub grade: u8,
}

impl Purse {
    /// True while the room may still buy things of this importance, where 0
    /// is needed, 1 is wanted and 2 is a flourish.
    pub fn can(&self, m: &Model, want: u8) -> bool {
        if want > self.grade {
            return false;
        }
        let spent = m.triangles() - self.was;
        spent < self.cap * (3 - want as usize) / 3 + 600
    }
    pub fn spent(&self, m: &Model) -> usize {
        m.triangles() - self.was
    }
}

/// How much a room may spend. The whole model is watched, so that a great
/// castle thins its rooms out and a single room is lavish.
pub fn purse(m: &Model, area: f64) -> Purse {
    let now = m.triangles();
    let grade = if m.lod > 0 {
        0
    } else if now < 900_000 {
        2
    } else if now < 2_400_000 {
        1
    } else {
        0
    };
    let base = [2200.0, 7000.0, 15000.0][grade as usize];
    let cap = (base + limit(area, 4.0, 90.0) * [60.0, 260.0, 620.0][grade as usize]) as usize;
    Purse { was: now, cap, grade }
}

fn one(rng: &mut Rng, list: &[u8]) -> u8 {
    list[rng.below(list.len())]
}

/// The finishes that go with a look.
pub fn scheme(look: Look, name: &str, area: f64, h: f64, rich: f64, rng: &mut Rng) -> Scheme {
    let u = use_of(name);
    let mut s = Scheme {
        look,
        rich,
        use_: u,
        wall: Mat::Partition,
        trim: Mat::Ceiling,
        wood: Mat::Oak,
        metal: Mat::DarkMetal,
        stone: Mat::Marble,
        accent: Mat::RedPaint,
        cloth: Mat::Curtain,
        wainscot: 0,
        panel: 0,
        ceiling: 0,
        floorwork: 6,
        cornice: 1,
        skirting: 0.1,
        dado: false,
        picture_rail: false,
    };
    match look {
        Look::Modern | Look::Minimal | Look::HighTech => {
            s.trim = Mat::Ceiling;
            s.wood = Mat::Oak;
            s.metal = if look == Look::HighTech { Mat::Chrome } else { Mat::DarkMetal };
            s.accent = Mat::Slate;
            s.skirting = if look == Look::Minimal { 0.045 } else { 0.08 };
            s.cornice = if look == Look::Minimal { 0 } else { 1 };
            s.panel = one(rng, &[0, 4, 5]);
            s.wainscot = if rng.chance(0.22) { 2 } else { 0 };
            s.ceiling = if look == Look::HighTech { 5 } else { one(rng, &[0, 0, 6]) };
            s.floorwork = one(rng, &[6, 6, 1, 2]);
        }
        Look::Nordic => {
            s.wood = Mat::Oak;
            s.trim = Mat::Whitewash;
            s.wall = Mat::Whitewash;
            s.accent = Mat::SignBlue;
            s.cloth = Mat::Linen;
            s.skirting = 0.12;
            s.cornice = 1;
            s.panel = one(rng, &[4, 4, 5, 0]);
            s.wainscot = if rng.chance(0.55) { 1 } else { 0 };
            s.dado = true;
            s.ceiling = one(rng, &[0, 1, 5]);
            s.floorwork = 6;
        }
        Look::Industrial => {
            s.wall = Mat::Brick;
            s.trim = Mat::DarkMetal;
            s.wood = Mat::Timber;
            s.metal = Mat::Steel;
            s.stone = Mat::Concrete;
            s.accent = Mat::DarkMetal;
            s.skirting = 0.0;
            s.cornice = 0;
            s.panel = 0;
            s.ceiling = 1;
            s.floorwork = one(rng, &[6, 3]);
        }
        Look::MidCentury => {
            s.wood = Mat::Timber;
            s.trim = Mat::Ceiling;
            s.accent = Mat::Crop;
            s.metal = Mat::Bronze;
            s.skirting = 0.07;
            s.cornice = 0;
            s.panel = 5;
            s.wainscot = if rng.chance(0.4) { 2 } else { 0 };
            s.ceiling = one(rng, &[0, 1]);
            s.floorwork = one(rng, &[6, 1]);
        }
        Look::Deco => {
            s.wall = Mat::Plaster;
            s.trim = Mat::Ceiling;
            s.wood = Mat::DarkTimber;
            s.metal = Mat::Gold;
            s.stone = Mat::Marble;
            s.accent = Mat::Gold;
            s.cloth = Mat::Fabric;
            s.skirting = 0.16;
            s.cornice = 2;
            s.panel = one(rng, &[0, 1]);
            s.wainscot = 3;
            s.picture_rail = true;
            s.ceiling = one(rng, &[6, 4]);
            s.floorwork = one(rng, &[4, 5, 2]);
        }
        Look::Victorian => {
            s.wall = Mat::Partition;
            s.trim = Mat::Ceiling;
            s.wood = Mat::DarkTimber;
            s.metal = Mat::Bronze;
            s.accent = Mat::RedPaint;
            s.cloth = Mat::Curtain;
            s.skirting = 0.21;
            s.cornice = 3;
            s.panel = one(rng, &[1, 1, 0]);
            s.wainscot = 1;
            s.dado = true;
            s.picture_rail = true;
            s.ceiling = one(rng, &[4, 4, 2]);
            s.floorwork = one(rng, &[1, 6, 4]);
        }
        Look::Baroque => {
            s.wall = Mat::Plaster;
            s.trim = Mat::Whitewash;
            s.wood = Mat::DoorWood;
            s.metal = Mat::Gold;
            s.stone = Mat::Marble;
            s.accent = Mat::Gold;
            s.skirting = 0.2;
            s.cornice = 3;
            s.panel = 3;
            s.wainscot = 2;
            s.ceiling = one(rng, &[4, 2, 3]);
            s.floorwork = one(rng, &[5, 2, 4]);
        }
        Look::Renaissance => {
            s.wall = Mat::Plaster;
            s.trim = Mat::Limestone;
            s.wood = Mat::DarkTimber;
            s.metal = Mat::Bronze;
            s.stone = Mat::Limestone;
            s.accent = Mat::GlazedTile;
            s.skirting = 0.18;
            s.cornice = 3;
            s.panel = one(rng, &[1, 3]);
            s.wainscot = 1;
            s.dado = true;
            s.ceiling = one(rng, &[2, 2, 1]);
            s.floorwork = one(rng, &[4, 5, 3]);
        }
        Look::Gothic => {
            s.wall = Mat::Stone;
            s.trim = Mat::Limestone;
            s.wood = Mat::DarkTimber;
            s.metal = Mat::DarkMetal;
            s.stone = Mat::Stone;
            s.accent = Mat::RedPaint;
            s.cloth = Mat::Curtain;
            s.skirting = 0.0;
            s.cornice = 4;
            s.panel = 2;
            s.wainscot = if rng.chance(0.7) { 1 } else { 0 };
            s.ceiling = if h > 3.9 { 0 } else { 1 };
            s.floorwork = one(rng, &[3, 3, 4]);
        }
        Look::Medieval => {
            s.wall = Mat::Whitewash;
            s.trim = Mat::DarkTimber;
            s.wood = Mat::DarkTimber;
            s.metal = Mat::DarkMetal;
            s.stone = Mat::Stone;
            s.accent = Mat::RedPaint;
            s.skirting = 0.0;
            s.cornice = 4;
            s.panel = 2;
            s.wainscot = if rng.chance(0.5) { 1 } else { 0 };
            s.ceiling = if h > 3.9 { 0 } else { 1 };
            s.floorwork = one(rng, &[3, 3, 6]);
        }
        Look::Roman => {
            s.wall = Mat::Plaster;
            s.trim = Mat::Marble;
            s.wood = Mat::DarkTimber;
            s.metal = Mat::Bronze;
            s.stone = Mat::Marble;
            s.accent = Mat::RedPaint;
            s.skirting = 0.14;
            s.cornice = 2;
            s.panel = 0;
            s.wainscot = 1;
            s.dado = true;
            s.ceiling = one(rng, &[2, 0]);
            s.floorwork = one(rng, &[4, 5]);
        }
        Look::Chinese => {
            s.wall = Mat::Whitewash;
            s.trim = Mat::DarkTimber;
            s.wood = Mat::DoorWood;
            s.metal = Mat::Bronze;
            s.accent = Mat::RedPaint;
            s.skirting = 0.1;
            s.cornice = 4;
            s.panel = 5;
            s.wainscot = 2;
            s.ceiling = 1;
            s.floorwork = one(rng, &[4, 3]);
        }
        Look::Japanese => {
            s.wall = Mat::Felt;
            s.trim = Mat::DarkTimber;
            s.wood = Mat::Timber;
            s.metal = Mat::DarkMetal;
            s.accent = Mat::DarkTimber;
            s.cloth = Mat::Linen;
            s.skirting = 0.055;
            s.cornice = 4;
            s.panel = 5;
            s.wainscot = 0;
            s.ceiling = 5;
            s.floorwork = 0;
        }
        Look::Villa => {
            s.wall = Mat::Whitewash;
            s.trim = Mat::Whitewash;
            s.wood = Mat::Oak;
            s.metal = Mat::Bronze;
            s.stone = Mat::Marble;
            s.accent = Mat::Marble;
            s.cloth = Mat::Linen;
            s.skirting = 0.12;
            s.cornice = 2;
            s.panel = one(rng, &[0, 1]);
            s.wainscot = if rng.chance(0.3) { 3 } else { 0 };
            s.ceiling = one(rng, &[6, 0, 2]);
            s.floorwork = one(rng, &[5, 1, 6]);
        }
        Look::Classic => {
            s.wall = Mat::Partition;
            s.trim = Mat::Ceiling;
            s.wood = Mat::Oak;
            s.metal = Mat::Bronze;
            s.accent = Mat::GlazedTile;
            s.skirting = 0.16;
            s.cornice = 2;
            s.panel = one(rng, &[1, 1, 0]);
            s.wainscot = 1;
            s.dado = true;
            s.ceiling = one(rng, &[0, 2, 4]);
            s.floorwork = one(rng, &[1, 6, 5]);
        }
    }
    // What a room is for overrules the look where the two disagree.
    if u == WET {
        s.panel = 0;
        s.wainscot = 0;
        s.ceiling = 0;
        s.floorwork = 4;
        s.skirting = 0.0;
    }
    if u == SERVICE {
        s.wainscot = if s.wainscot > 0 && rng.chance(0.4) { 1 } else { 0 };
        s.cornice = min(s.cornice as f64, 1.0) as u8;
        if s.ceiling > 1 {
            s.ceiling = 1;
        }
    }
    if area < 5.0 {
        s.ceiling = 0;
        s.wainscot = min(s.wainscot as f64, 1.0) as u8;
    }
    if h < 2.35 && s.cornice > 1 {
        s.cornice = 1;
    }
    if rich < 0.35 {
        if s.cornice > 2 {
            s.cornice = 2;
        }
        if s.ceiling == 2 || s.ceiling == 4 {
            s.ceiling = if s.look == Look::Medieval || s.look == Look::Gothic { 1 } else { 0 };
        }
        if s.panel == 3 {
            s.panel = 1;
        }
    }
    if u == GRAND && rich > 0.5 {
        s.picture_rail = s.picture_rail || s.look == Look::Victorian;
    }
    s
}

// The walls of a room, in their own coordinates.

/// Wall `q` of a room: 0 south, 1 east, 2 north, 3 west, each running
/// anticlockwise with the room on its left, so that `v` is negative inside.
pub fn wall(room: &Room, q: usize) -> Line {
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    along(c[q], c[(q + 1) % 4])
}

/// The stretches of wall `q` that no door interrupts, with a margin.
pub fn spans(room: &Room, q: usize, margin: f64) -> Vec<(f64, f64)> {
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let a = c[q];
    let l = along(a, c[(q + 1) % 4]);
    let mut cuts: Vec<(f64, f64)> = Vec::new();
    for (up, pos, mid, w) in room.ways.iter() {
        let edge = if q % 2 == 0 { a.y } else { a.x };
        if *up == (q % 2 == 1) && pos - edge < 0.45 && edge - pos < 0.45 {
            let u = match q {
                0 => mid - a.x,
                1 => mid - a.y,
                2 => a.x - mid,
                _ => a.y - mid,
            };
            cuts.push((u - w / 2.0 - margin, u + w / 2.0 + margin));
        }
    }
    for i in 1..cuts.len() {
        let mut j = i;
        while j > 0 && cuts[j - 1].0 > cuts[j].0 {
            cuts.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut u = 0.0;
    for c in cuts.iter() {
        if c.0 > u + 0.12 {
            out.push((u, min(c.0, l.l)));
        }
        u = max(u, c.1);
    }
    if l.l > u + 0.12 {
        out.push((u, l.l));
    }
    out
}

/// The doors in wall `q`: where their middle is and how wide they are.
pub fn doors(room: &Room, q: usize) -> Vec<(f64, f64)> {
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let a = c[q];
    let mut out = Vec::new();
    for (up, pos, mid, w) in room.ways.iter() {
        let edge = if q % 2 == 0 { a.y } else { a.x };
        if *up == (q % 2 == 1) && pos - edge < 0.45 && edge - pos < 0.45 {
            let u = match q {
                0 => mid - a.x,
                1 => mid - a.y,
                2 => a.x - mid,
                _ => a.y - mid,
            };
            out.push((u, *w));
        }
    }
    out
}

/// The windows in wall `q`, as (middle, width, sill, head).
pub fn windows(room: &Room, q: usize) -> Vec<(f64, f64, f64, f64)> {
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    let a = c[q];
    let mut out = Vec::new();
    for (up, pos, mid, w, sill, head) in room.wins.iter() {
        let edge = if q % 2 == 0 { a.y } else { a.x };
        if *up == (q % 2 == 1) && pos - edge < 0.45 && edge - pos < 0.45 {
            let u = match q {
                0 => mid - a.x,
                1 => mid - a.y,
                2 => a.x - mid,
                _ => a.y - mid,
            };
            out.push((u, *w, *sill, *head));
        }
    }
    out
}

/// A stepped moulding round the room at one height. The profile gives, from
/// the bottom up, how far each step stands into the room and where it ends.
pub fn moulding(m: &mut Model, room: &Room, mat: Mat, z0: f64, prof: &[(f64, f64)], margin: f64) {
    for q in 0..4 {
        let l = wall(room, q);
        for (a, b) in spans(room, q, margin).iter() {
            for i in 0..prof.len() - 1 {
                m.block(mat, &l, *a, *b, -prof[i].0, 0.014, z0 + prof[i].1, z0 + prof[i + 1].1);
            }
        }
    }
}

const SKIRT_PLAIN: [(f64, f64); 3] = [(0.018, 0.0), (0.018, 0.78), (0.009, 1.0)];
const SKIRT_MOULD: [(f64, f64); 5] = [(0.026, 0.0), (0.026, 0.6), (0.032, 0.72), (0.02, 0.88), (0.011, 1.0)];

pub fn skirt(m: &mut Model, room: &Room, s: &Scheme) {
    if s.skirting < 0.02 {
        return;
    }
    m.el(Kind::Ornament, "skirting");
    let h = s.skirting;
    let src: &[(f64, f64)] = if s.rich > 0.4 && h > 0.12 { &SKIRT_MOULD } else { &SKIRT_PLAIN };
    let mut prof = Vec::new();
    for (d, t) in src.iter() {
        prof.push((*d, t * h));
    }
    moulding(m, room, s.trim, room.z, &prof, 0.055);
}

pub fn cornice(m: &mut Model, room: &Room, s: &Scheme) {
    let top = room.z + room.h;
    match s.cornice {
        0 => {}
        1 => {
            m.el(Kind::Ornament, "cornice");
            moulding(m, room, s.trim, top - 0.06, &[(0.03, 0.0), (0.03, 0.06)], 0.0);
        }
        2 => {
            m.el(Kind::Ornament, "cornice");
            let d = limit(room.h * 0.055, 0.08, 0.2);
            let mut prof = Vec::new();
            for (a, b) in [(0.018, 0.0), (0.05, 0.18), (0.085, 0.4), (0.12, 0.62), (0.14, 0.86), (0.14, 1.0)] {
                prof.push((a * d / 0.14, b * d));
            }
            moulding(m, room, s.trim, top - d, &prof, 0.0);
        }
        3 => {
            m.el(Kind::Ornament, "cornice");
            let d = limit(room.h * 0.075, 0.14, 0.34);
            let mut prof = Vec::new();
            for (a, b) in [
                (0.02, 0.0),
                (0.055, 0.1),
                (0.04, 0.2),
                (0.075, 0.3),
                (0.075, 0.46),
                (0.13, 0.58),
                (0.11, 0.7),
                (0.17, 0.8),
                (0.21, 0.92),
                (0.21, 1.0),
            ] {
                prof.push((a * d / 0.21, b * d));
            }
            moulding(m, room, s.trim, top - d, &prof, 0.0);
            // Dentils in the deep hollow.
            m.el(Kind::Ornament, "dentils");
            for q in 0..4 {
                let l = wall(room, q);
                for (a, b) in spans(room, q, 0.0).iter() {
                    let n = ((b - a) / (d * 0.46)).floor() as usize;
                    for i in 0..n {
                        let u = lerp(*a, *b, (i as f64 + 0.5) / n as f64);
                        let w = d * 0.16;
                        m.block(s.trim, &l, u - w, u + w, -d * 0.56, -d * 0.33, top - d * 0.56, top - d * 0.46);
                    }
                }
            }
        }
        _ => {
            // A timber wall plate under the joists.
            m.el(Kind::Beam, "wall plate");
            moulding(m, room, s.wood, top - 0.17, &[(0.08, 0.0), (0.08, 0.14), (0.1, 0.17)], 0.0);
        }
    }
}

pub fn rails(m: &mut Model, room: &Room, s: &Scheme, dado_z: f64) {
    if s.dado {
        m.el(Kind::Ornament, "dado rail");
        moulding(
            m,
            room,
            s.trim,
            dado_z,
            &[(0.024, 0.0), (0.034, 0.022), (0.034, 0.05), (0.018, 0.075)],
            0.055,
        );
    }
    if s.picture_rail && room.h > 2.6 {
        m.el(Kind::Ornament, "picture rail");
        moulding(
            m,
            room,
            s.trim,
            room.z + room.h - limit(room.h * 0.17, 0.4, 0.75),
            &[(0.02, 0.0), (0.03, 0.018), (0.016, 0.045)],
            0.0,
        );
    }
}

/// Panelling on every wall between two heights. Each wall is set out in bays
/// of a whole number, so that the joints read as one piece of joinery.
pub fn panelling(m: &mut Model, room: &Room, s: &Scheme, z0: f64, z1: f64, rng: &mut Rng) {
    if z1 - z0 < 0.3 {
        return;
    }
    let name = ["panelling", "raised panelling", "linenfold panelling", "boiserie", "shiplap boards", "timber slats"]
        [s.panel as usize];
    m.el(Kind::Ornament, name);
    let mat = if s.panel >= 4 { s.wood } else if s.look == Look::Victorian || s.look == Look::Classic || s.look == Look::Villa { s.trim } else { s.wood };
    for q in 0..4 {
        let l = wall(room, q);
        // Panelling stops under the windows of an outside wall. Where the room
        // has not been told where its windows are, it stops at dado height.
        let z1 = if room.out[q] {
            let mut sill = 9.0;
            for (_u, _w, s0, _h0) in windows(room, q).iter() {
                sill = min(sill, *s0);
            }
            min(z1, room.z + if sill < 8.0 { max(0.3, sill - 0.03) } else { limit(room.h * 0.3, 0.8, 1.05) })
        } else {
            z1
        };
        if z1 - z0 < 0.3 {
            continue;
        }
        for (a, b) in spans(room, q, 0.055).iter() {
            let run = b - a;
            if run < 0.3 {
                continue;
            }
            match s.panel {
                4 => {
                    // Boards across, with a shadow gap between them.
                    let n = max(2.0, ((z1 - z0) / 0.17).floor()) as usize;
                    for i in 0..n {
                        let (c, d) = (lerp(z0, z1, i as f64 / n as f64), lerp(z0, z1, (i + 1) as f64 / n as f64));
                        m.block(mat, &l, *a, *b, -0.022, 0.014, c + 0.008, d);
                    }
                }
                5 => {
                    // Battens on a dark ground.
                    m.block(s.accent, &l, *a, *b, -0.012, 0.014, z0, z1);
                    let step = if s.look == Look::Japanese { 0.3 } else { 0.1 };
                    let n = max(1.0, (run / step).floor()) as usize;
                    for i in 0..n + 1 {
                        let u = lerp(*a, *b, i as f64 / n as f64);
                        let w = if s.look == Look::Japanese { 0.028 } else { 0.021 };
                        m.block(mat, &l, max(*a, u - w), min(*b, u + w), -0.042, -0.01, z0, z1);
                    }
                    if s.look == Look::Japanese {
                        for t in [0.0, 1.0] {
                            m.block(mat, &l, *a, *b, -0.046, -0.01, lerp(z0, z1, t) - 0.03, lerp(z0, z1, t) + 0.03);
                        }
                    }
                }
                _ => {
                    let bays = max(1.0, (run / 0.78 + 0.35).floor()) as usize;
                    let tiers = if z1 - z0 > 2.1 { 2 } else { 1 };
                    // Frame: stiles, rails and the muntins between the bays.
                    let t = 0.062;
                    m.block(mat, &l, *a, *b, -0.024, 0.014, z0, z0 + t);
                    m.block(mat, &l, *a, *b, -0.024, 0.014, z1 - t, z1);
                    for i in 0..bays + 1 {
                        let u = lerp(*a, *b, i as f64 / bays as f64);
                        m.block(mat, &l, max(*a, u - t / 2.0), min(*b, u + t / 2.0), -0.024, 0.014, z0, z1);
                    }
                    for k in 1..tiers {
                        let z = lerp(z0, z1, k as f64 / tiers as f64);
                        m.block(mat, &l, *a, *b, -0.024, 0.014, z - t / 2.0, z + t / 2.0);
                    }
                    for i in 0..bays {
                        for k in 0..tiers {
                            let (u0, u1) = (lerp(*a, *b, i as f64 / bays as f64) + t / 2.0, lerp(*a, *b, (i + 1) as f64 / bays as f64) - t / 2.0);
                            let (c0, c1) = (lerp(z0, z1, k as f64 / tiers as f64) + t / 2.0, lerp(z0, z1, (k + 1) as f64 / tiers as f64) - t / 2.0);
                            if u1 - u0 < 0.1 || c1 - c0 < 0.1 {
                                continue;
                            }
                            panel_field(m, &l, s, mat, u0, u1, c0, c1, rng);
                        }
                    }
                }
            }
        }
    }
}

/// What fills one bay of panelling.
fn panel_field(m: &mut Model, l: &Line, s: &Scheme, mat: Mat, u0: f64, u1: f64, z0: f64, z1: f64, rng: &mut Rng) {
    match s.panel {
        1 => {
            // Raised and fielded: a chamfer round a flat field.
            m.block(mat, l, u0, u1, -0.012, 0.014, z0, z1);
            m.block(mat, l, u0 + 0.035, u1 - 0.035, -0.021, 0.0, z0 + 0.035, z1 - 0.035);
        }
        2 => {
            // Linenfold: upright folds of carved cloth.
            let n = max(3.0, ((u1 - u0) / 0.052).floor()) as usize;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for k in 0..3 {
                let z = [z0 + 0.02, (z0 + z1) / 2.0, z1 - 0.02][k];
                let pinch = if k == 1 { 1.0 } else { 0.55 };
                let mut row = Vec::new();
                for i in 0..n + 1 {
                    let t = i as f64 / n as f64;
                    let u = lerp(u0, u1, t);
                    let f = 0.5 - 0.5 * cos(t * n as f64 * TAU);
                    row.push(l.at(u, -0.008 - 0.021 * f * pinch, z));
                }
                g.push(row);
            }
            m.grid(mat, &g, false, 2);
            m.block(mat, l, u0, u1, -0.01, 0.014, z0, z0 + 0.03);
            m.block(mat, l, u0, u1, -0.01, 0.014, z1 - 0.03, z1);
        }
        3 => {
            // Boiserie: a gilt bead inside the frame, with a rosette.
            m.block(mat, l, u0, u1, -0.008, 0.014, z0, z1);
            let (a, b, c, d) = (u0 + 0.06, u1 - 0.06, z0 + 0.06, z1 - 0.06);
            if b - a > 0.1 && d - c > 0.1 {
                for (p, q) in [(a, b)] {
                    m.block(s.metal, l, p, q, -0.019, -0.006, c, c + 0.016);
                    m.block(s.metal, l, p, q, -0.019, -0.006, d - 0.016, d);
                }
                m.block(s.metal, l, a, a + 0.016, -0.019, -0.006, c, d);
                m.block(s.metal, l, b - 0.016, b, -0.019, -0.006, c, d);
                let (cu, cz) = ((a + b) / 2.0, (c + d) / 2.0);
                let p = l.at(cu, -0.01, cz);
                for i in 0..6 {
                    let t = i as f64 / 6.0 * TAU;
                    let (e, f) = (0.07 * cos(t), 0.07 * sin(t));
                    let (g, h) = (0.07 * cos(t + 1.05), 0.07 * sin(t + 1.05));
                    m.tri(s.metal, p, l.at(cu + e, -0.016, cz + f), l.at(cu + g, -0.016, cz + h));
                }
            }
        }
        _ => {
            // Flush: a bead frame on the plaster.
            m.block(mat, l, u0 + 0.03, u1 - 0.03, -0.018, -0.004, z0 + 0.03, z0 + 0.046);
            m.block(mat, l, u0 + 0.03, u1 - 0.03, -0.018, -0.004, z1 - 0.046, z1 - 0.03);
            m.block(mat, l, u0 + 0.03, u0 + 0.046, -0.018, -0.004, z0 + 0.03, z1 - 0.03);
            m.block(mat, l, u1 - 0.046, u1 - 0.03, -0.018, -0.004, z0 + 0.03, z1 - 0.03);
            let _ = rng;
        }
    }
}

/// The ceiling: beams, coffers, a vault, paint, slats or a tray.
pub fn ceiling(m: &mut Model, room: &Room, s: &Scheme, rng: &mut Rng) {
    let r = room.r;
    let top = room.z + room.h;
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    let across = w < d;
    match s.ceiling {
        1 => {
            m.el(Kind::Beam, "ceiling joists");
            let long = if across { d } else { w };
            let step = if s.look == Look::Japanese { 0.42 } else { 0.62 };
            let n = max(1.0, (long / step).floor()) as usize;
            let deep = if s.look == Look::Industrial { 0.22 } else { limit(long / 18.0, 0.1, 0.2) };
            let thick = if s.look == Look::Japanese { 0.05 } else { 0.08 };
            for k in 0..n {
                let u = long * (k as f64 + 0.5) / n as f64;
                if across {
                    m.cube(s.wood, r[0] + 0.02, r[1] + u - thick, top - deep, r[2] - 0.02, r[1] + u + thick, top - 0.008);
                } else {
                    m.cube(s.wood, r[0] + u - thick, r[1] + 0.02, top - deep, r[0] + u + thick, r[3] - 0.02, top - 0.008);
                }
            }
            // A girder under the joists where the span is long.
            if long > 4.6 && s.look != Look::Japanese {
                let deep2 = deep + 0.1;
                if across {
                    m.cube(s.wood, (r[0] + r[2]) / 2.0 - 0.13, r[1], top - deep2, (r[0] + r[2]) / 2.0 + 0.13, r[3], top - 0.008);
                } else {
                    m.cube(s.wood, r[0], (r[1] + r[3]) / 2.0 - 0.13, top - deep2, r[2], (r[1] + r[3]) / 2.0 + 0.13, top - 0.008);
                }
            }
        }
        2 => {
            m.el(Kind::Beam, "coffered ceiling");
            let a = max(1.0, (w / 1.25 + 0.3).floor()) as usize;
            let b = max(1.0, (d / 1.25 + 0.3).floor()) as usize;
            let deep = limit(min(w, d) / 16.0, 0.1, 0.22);
            let t = limit(min(w, d) / 28.0, 0.06, 0.13);
            for i in 0..a + 1 {
                let x = lerp(r[0], r[2], i as f64 / a as f64);
                m.cube(s.trim, max(r[0], x - t), r[1], top - deep, min(r[2], x + t), r[3], top - 0.008);
            }
            for j in 0..b + 1 {
                let y = lerp(r[1], r[3], j as f64 / b as f64);
                m.cube(s.trim, r[0], max(r[1], y - t), top - deep, r[2], min(r[3], y + t), top - 0.008);
            }
            // A sunk bead and a rosette in each coffer.
            for i in 0..a {
                for j in 0..b {
                    let (x0, x1) = (lerp(r[0], r[2], i as f64 / a as f64) + t, lerp(r[0], r[2], (i + 1) as f64 / a as f64) - t);
                    let (y0, y1) = (lerp(r[1], r[3], j as f64 / b as f64) + t, lerp(r[1], r[3], (j + 1) as f64 / b as f64) - t);
                    if x1 - x0 < 0.2 || y1 - y0 < 0.2 {
                        continue;
                    }
                    let e = 0.06;
                    m.cube(s.trim, x0 + e, y0 + e, top - deep * 0.42, x1 - e, y0 + e + 0.03, top - 0.012);
                    m.cube(s.trim, x0 + e, y1 - e - 0.03, top - deep * 0.42, x1 - e, y1 - e, top - 0.012);
                    m.cube(s.trim, x0 + e, y0 + e, top - deep * 0.42, x0 + e + 0.03, y1 - e, top - 0.012);
                    m.cube(s.trim, x1 - e - 0.03, y0 + e, top - deep * 0.42, x1 - e, y1 - e, top - 0.012);
                    if s.rich > 0.5 {
                        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                        m.lathe(s.accent, cx, cy, &[(0.0, top - 0.02), (0.08, top - 0.03), (0.1, top - 0.012)], 8, 0.0, TAU, 1);
                    }
                }
            }
        }
        3 => {
            // A plaster vault hung under the slab.
            m.el(Kind::Vault, "plaster vault");
            let rise = limit(min(w, d) * 0.2, 0.3, 0.9);
            let n = 10;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for j in 0..n + 1 {
                let v = j as f64 / n as f64;
                let mut row = Vec::new();
                for i in 0..n + 1 {
                    let u = i as f64 / n as f64;
                    let f = root(max(0.0, 1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)));
                    let k = root(max(0.0, 1.0 - (2.0 * v - 1.0) * (2.0 * v - 1.0)));
                    let lift = if across { f } else { k } * rise;
                    row.push(p3(lerp(r[0], r[2], u), lerp(r[1], r[3], v), top - rise + lift * 0.98));
                }
                g.push(row);
            }
            m.grid(s.trim, &g, false, 1);
        }
        4 => {
            // Painted: a border, a field of another shade, and a rose.
            m.el(Kind::Ornament, "painted ceiling");
            let e = limit(min(w, d) * 0.1, 0.2, 0.6);
            let old = m.tint;
            m.tint = -18;
            m.cube(s.accent, r[0] + e, r[1] + e, top - 0.014, r[2] - e, r[3] - e, top - 0.009);
            m.tint = old;
            for (a, b) in [(e - 0.07, e - 0.04), (e, e + 0.03)] {
                m.cube(s.metal, r[0] + a, r[1] + a, top - 0.016, r[2] - a, r[1] + b, top - 0.008);
                m.cube(s.metal, r[0] + a, r[3] - b, top - 0.016, r[2] - a, r[3] - a, top - 0.008);
                m.cube(s.metal, r[0] + a, r[1] + a, top - 0.016, r[0] + b, r[3] - a, top - 0.008);
                m.cube(s.metal, r[2] - b, r[1] + a, top - 0.016, r[2] - a, r[3] - a, top - 0.008);
            }
        }
        5 => {
            m.el(Kind::Beam, "slatted ceiling");
            let long = if across { d } else { w };
            let n = max(2.0, (long / 0.17).floor()) as usize;
            for k in 0..n {
                let u = long * (k as f64 + 0.5) / n as f64;
                if across {
                    m.cube(s.wood, r[0] + 0.04, r[1] + u - 0.035, top - 0.09, r[2] - 0.04, r[1] + u + 0.035, top - 0.012);
                } else {
                    m.cube(s.wood, r[0] + u - 0.035, r[1] + 0.04, top - 0.09, r[0] + u + 0.035, r[3] - 0.04, top - 0.012);
                }
            }
        }
        6 => {
            // A tray: the middle drops, with a cove and a line of light.
            m.el(Kind::Ornament, "tray ceiling");
            let e = limit(min(w, d) * 0.16, 0.3, 0.9);
            m.cube(s.trim, r[0], r[1], top - 0.14, r[2], r[1] + e, top - 0.01);
            m.cube(s.trim, r[0], r[3] - e, top - 0.14, r[2], r[3], top - 0.01);
            m.cube(s.trim, r[0], r[1] + e, top - 0.14, r[0] + e, r[3] - e, top - 0.01);
            m.cube(s.trim, r[2] - e, r[1] + e, top - 0.14, r[2], r[3] - e, top - 0.01);
            m.el(Kind::Furniture, "cove light");
            let g = 0.06;
            m.cube(Mat::Lamp, r[0] + e - g, r[1] + e - g, top - 0.145, r[2] - e + g, r[1] + e, top - 0.12);
            m.cube(Mat::Lamp, r[0] + e - g, r[3] - e, top - 0.145, r[2] - e + g, r[3] - e + g, top - 0.12);
        }
        _ => {}
    }
    let _ = rng;
}

/// A plaster rose where a light hangs.
pub fn rose(m: &mut Model, x: f64, y: f64, top: f64, r: f64, mat: Mat) {
    m.el(Kind::Ornament, "ceiling rose");
    m.lathe(
        mat,
        x,
        y,
        &[(0.0, top - 0.09), (r * 0.3, top - 0.085), (r * 0.52, top - 0.055), (r * 0.5, top - 0.045), (r * 0.85, top - 0.03), (r, top - 0.012)],
        18,
        0.0,
        TAU,
        1,
    );
}

/// The floor pattern, laid over the floor that is already there.
pub fn floorwork(m: &mut Model, room: &Room, s: &Scheme, rng: &mut Rng) {
    let r = room.r;
    let z = room.z + 0.006;
    let (w, d) = (r[2] - r[0], r[3] - r[1]);
    if w < 0.4 || d < 0.4 {
        return;
    }
    let field = match s.floorwork {
        0 => return,
        3 => Mat::FloorStone,
        4 => s.stone,
        5 => s.stone,
        _ => {
            if s.look == Look::Gothic || s.look == Look::Medieval {
                Mat::Timber
            } else if s.wood == Mat::DarkTimber || s.wood == Mat::DoorWood {
                Mat::DarkTimber
            } else {
                Mat::FloorWood
            }
        }
    };
    // A border frames the patterns that want one.
    let b = if s.floorwork == 1 || s.floorwork == 2 || s.floorwork == 5 {
        limit(min(w, d) * 0.07, 0.12, 0.42)
    } else {
        0.0
    };
    let old = m.tint;
    let name = ["", "herringbone floor", "chevron floor", "flagstones", "chequered floor", "inlaid floor", "board floor"]
        [s.floorwork as usize];
    m.el(Kind::Slab, name);
    if b > 0.0 {
        let edge = if s.floorwork == 5 { s.metal } else { field };
        m.tint = 22;
        m.cube(edge, r[0], r[1], z - 0.002, r[2], r[1] + b, z);
        m.cube(edge, r[0], r[3] - b, z - 0.002, r[2], r[3], z);
        m.cube(edge, r[0], r[1] + b, z - 0.002, r[0] + b, r[3] - b, z);
        m.cube(edge, r[2] - b, r[1] + b, z - 0.002, r[2], r[3] - b, z);
        m.tint = -30;
        for t in [b - 0.055, b - 0.02] {
            m.cube(field, r[0] + t, r[1] + t, z - 0.001, r[2] - t, r[1] + t + 0.018, z + 0.001);
            m.cube(field, r[0] + t, r[3] - t - 0.018, z - 0.001, r[2] - t, r[3] - t, z + 0.001);
            m.cube(field, r[0] + t, r[1] + t, z - 0.001, r[0] + t + 0.018, r[3] - t, z + 0.001);
            m.cube(field, r[2] - t - 0.018, r[1] + t, z - 0.001, r[2] - t, r[3] - t, z + 0.001);
        }
        m.tint = old;
    }
    let (x0, y0, x1, y1) = (r[0] + b, r[1] + b, r[2] - b, r[3] - b);
    let quad = |md: &mut Model, mat: Mat, a: f64, c: f64, e: f64, f: f64| {
        md.quad(mat, p3(a, c, z), p3(e, c, z), p3(e, f, z), p3(a, f, z));
    };
    match s.floorwork {
        1 => {
            // Herringbone, square to the walls: pairs of blocks that step.
            let pl = limit(min(w, d) / 11.0, 0.18, 0.42);
            let pw = pl / 4.0;
            let nx = max(1.0, ((x1 - x0) / (pl + pw)).floor()) as usize;
            let ny = max(1.0, ((y1 - y0) / (pl + pw)).floor()) as usize;
            for j in 0..ny {
                for i in 0..nx {
                    let (a, c) = (x0 + i as f64 * (pl + pw), y0 + j as f64 * (pl + pw));
                    m.tint = (rng.range(-26.0, 26.0)) as i8;
                    quad(m, field, a + 0.004, c + 0.004, min(a + pl, x1), min(c + pw, y1) - 0.004);
                    m.tint = (rng.range(-26.0, 26.0)) as i8;
                    quad(m, field, a + pl + 0.004, c + 0.004, min(a + pl + pw, x1) - 0.004, min(c + pl + pw, y1));
                    m.tint = (rng.range(-26.0, 26.0)) as i8;
                    quad(m, field, a + 0.004, c + pw + 0.004, min(a + pw, x1) - 0.004, min(c + pl + pw, y1));
                    m.tint = (rng.range(-26.0, 26.0)) as i8;
                    quad(m, field, a + pw + 0.004, c + pl + 0.004, min(a + pl + pw, x1), min(c + pl + pw, y1) - 0.004);
                }
            }
        }
        2 => {
            // Chevron: mitred planks that meet on a line down the middle.
            let pw = limit(min(w, d) / 14.0, 0.1, 0.22);
            let n = max(2.0, ((x1 - x0) / pw).floor()) as usize;
            let mid = (y0 + y1) / 2.0;
            for i in 0..n {
                let (a, e) = (lerp(x0, x1, i as f64 / n as f64), lerp(x0, x1, (i + 1) as f64 / n as f64));
                let k = (e - a) * 0.5;
                for s2 in [-1.0, 1.0] {
                    let mut t = mid;
                    while (s2 < 0.0 && t > y0 - pw * 4.0) || (s2 > 0.0 && t < y1 + pw * 4.0) {
                        m.tint = (rng.range(-24.0, 24.0)) as i8;
                        let step = pw * 2.4;
                        let (c, f) = if s2 < 0.0 { (t - step, t) } else { (t, t + step) };
                        let lo = |v: f64| limit(v, y0, y1);
                        m.quad(
                            field,
                            p3(a + 0.004, lo(c), z),
                            p3(e - 0.004, lo(c + k), z),
                            p3(e - 0.004, lo(f + k) - 0.004, z),
                            p3(a + 0.004, lo(f) - 0.004, z),
                        );
                        t += s2 * step;
                    }
                }
            }
        }
        3 => {
            // Flagstones: rows of unequal slabs with wide joints.
            let step = limit(min(w, d) / 6.0, 0.4, 0.95);
            let ny = max(1.0, ((y1 - y0) / step).floor()) as usize;
            for j in 0..ny {
                let (c, f) = (lerp(y0, y1, j as f64 / ny as f64), lerp(y0, y1, (j + 1) as f64 / ny as f64));
                let nx = max(1.0, ((x1 - x0) / step * rng.range(0.8, 1.25)).floor()) as usize;
                let shift = if j % 2 == 0 { 0.0 } else { 0.5 };
                for i in 0..nx + 1 {
                    let a = x0 + (x1 - x0) * (i as f64 - shift) / nx as f64;
                    let e = x0 + (x1 - x0) * (i as f64 + 1.0 - shift) / nx as f64;
                    let (a, e) = (max(a, x0), min(e, x1));
                    if e - a < 0.08 {
                        continue;
                    }
                    m.tint = (rng.range(-30.0, 22.0)) as i8;
                    quad(m, field, a + 0.014, c + 0.014, e - 0.014, f - 0.014);
                }
            }
        }
        4 => {
            // Chequer, set on the diagonal of the room where it is grand.
            let step = limit(min(w, d) / 7.0, 0.3, 0.6);
            let nx = max(1.0, ((x1 - x0) / step).floor()) as usize;
            let ny = max(1.0, ((y1 - y0) / step).floor()) as usize;
            let other = if s.use_ == WET { Mat::Tile } else if field == s.stone { Mat::Slate } else { s.stone };
            for j in 0..ny {
                for i in 0..nx {
                    let (a, e) = (lerp(x0, x1, i as f64 / nx as f64), lerp(x0, x1, (i + 1) as f64 / nx as f64));
                    let (c, f) = (lerp(y0, y1, j as f64 / ny as f64), lerp(y0, y1, (j + 1) as f64 / ny as f64));
                    m.tint = if (i + j) % 2 == 0 { 14 } else { -14 };
                    quad(m, if (i + j) % 2 == 0 { field } else { other }, a + 0.006, c + 0.006, e - 0.006, f - 0.006);
                }
            }
        }
        5 => {
            // A medallion of radiating stone in a field of stone.
            m.tint = 10;
            quad(m, field, x0, y0, x1, y1);
            let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            let rad = min(x1 - x0, y1 - y0) * 0.33;
            m.tint = -26;
            m.lathe(s.accent, cx, cy, &[(rad, z + 0.001), (rad * 0.94, z + 0.002)], 32, 0.0, TAU, 0);
            let n = 16;
            for i in 0..n {
                let (a, b2) = (i as f64 / n as f64 * TAU, (i as f64 + 1.0) / n as f64 * TAU);
                m.tint = if i % 2 == 0 { -34 } else { 18 };
                let k = rad * 0.9;
                m.tri(
                    if i % 2 == 0 { s.accent } else { field },
                    p3(cx, cy, z + 0.001),
                    p3(cx + k * cos(a), cy + k * sin(a), z + 0.001),
                    p3(cx + k * cos(b2), cy + k * sin(b2), z + 0.001),
                );
            }
            m.tint = 24;
            m.lathe(s.metal, cx, cy, &[(rad * 0.2, z + 0.002), (0.0, z + 0.003)], 16, 0.0, TAU, 1);
        }
        _ => {
            // Boards, with the grain and shade of each one its own.
            let pw = limit(min(w, d) / 16.0, 0.09, 0.2);
            let along_y = w < d;
            let n = max(1.0, ((if along_y { x1 - x0 } else { y1 - y0 }) / pw).floor()) as usize;
            for i in 0..n {
                let (a, e) = if along_y {
                    (lerp(x0, x1, i as f64 / n as f64), lerp(x0, x1, (i + 1) as f64 / n as f64))
                } else {
                    (lerp(y0, y1, i as f64 / n as f64), lerp(y0, y1, (i + 1) as f64 / n as f64))
                };
                // Each board is cut into lengths that break joint.
                let run = if along_y { y1 - y0 } else { x1 - x0 };
                let k = max(1.0, (run / limit(run * 0.42, 0.8, 2.6)).floor()) as usize;
                let off = rng.range(0.1, 0.9);
                for j in 0..k + 1 {
                    let t0 = limit((j as f64 - off) / k as f64, 0.0, 1.0);
                    let t1 = limit((j as f64 + 1.0 - off) / k as f64, 0.0, 1.0);
                    if t1 - t0 < 0.02 {
                        continue;
                    }
                    m.tint = (rng.range(-28.0, 24.0)) as i8;
                    if along_y {
                        quad(m, field, a + 0.004, lerp(y0, y1, t0) + 0.006, e - 0.004, lerp(y0, y1, t1) - 0.006);
                    } else {
                        quad(m, field, lerp(x0, x1, t0) + 0.006, a + 0.004, lerp(x0, x1, t1) - 0.006, e - 0.004);
                    }
                }
            }
        }
    }
    m.tint = old;
}

/// An architrave round every door of the room, with a plinth at each foot and
/// a cornice over it where the room is grand.
pub fn casings(m: &mut Model, room: &Room, s: &Scheme) {
    let head = min(room.h - 0.25, if s.use_ == GRAND { 2.6 } else { 2.15 });
    if head < 1.6 {
        return;
    }
    m.el(Kind::Ornament, "door casing");
    let band = if s.rich > 0.45 { 0.115 } else { 0.075 };
    for q in 0..4 {
        let l = wall(room, q);
        for (u, w) in doors(room, q).iter() {
            let (a, b) = (u - w / 2.0 - band, u + w / 2.0 + band);
            if a < -0.1 || b > l.l + 0.1 {
                continue;
            }
            let z = room.z;
            let plinth = if s.skirting > 0.08 { s.skirting + 0.04 } else { 0.0 };
            for (p, qq) in [(a, a + band), (b - band, b)] {
                m.block(s.trim, &l, p, qq, -0.03, 0.014, z + plinth, z + head + band);
                if plinth > 0.0 {
                    m.block(s.trim, &l, p - 0.012, qq + 0.012, -0.042, 0.014, z, z + plinth);
                }
            }
            m.block(s.trim, &l, a, b, -0.03, 0.014, z + head, z + head + band);
            if s.rich > 0.55 && room.h > 2.7 {
                // A shelf on consoles over the door.
                m.block(s.trim, &l, a - 0.07, b + 0.07, -0.085, 0.014, z + head + band, z + head + band + 0.05);
                m.block(s.trim, &l, a - 0.02, b + 0.02, -0.055, 0.014, z + head + band + 0.05, z + head + band + 0.08);
            }
        }
    }
}

/// A framed recess with a figure in it, on a blind wall.
pub fn aedicule(m: &mut Model, l: &Line, s: &Scheme, u: f64, z: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Ornament, "aedicule");
    let w = 0.86;
    let (a, b) = (u - w / 2.0, u + w / 2.0);
    let deep = 0.1;
    let old = m.tint;
    m.tint = -34;
    m.block(s.stone, l, a, b, -deep, 0.014, z, z + h);
    m.tint = old;
    // Pilasters, a plinth and an entablature.
    for (p, q) in [(a, a + 0.11), (b - 0.11, b)] {
        m.block(s.trim, l, p, q, -deep - 0.055, 0.014, z, z + h - 0.12);
        m.block(s.trim, l, p - 0.015, q + 0.015, -deep - 0.075, 0.014, z, z + 0.11);
    }
    m.block(s.trim, l, a - 0.03, b + 0.03, -deep - 0.08, 0.014, z + h - 0.12, z + h - 0.04);
    m.block(s.trim, l, a - 0.055, b + 0.055, -deep - 0.1, 0.014, z + h - 0.04, z + h);
    // A half-dome over the recess.
    let n = 9;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let t = j as f64 / n as f64 * PI / 2.0;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let a2 = PI * i as f64 / n as f64;
            let rr = (w / 2.0 - 0.1) * cos(t);
            row.push(l.at(u + rr * cos(a2), -deep * sin(a2) * cos(t) - 0.01, z + h - 0.14 + (w / 2.0 - 0.1) * sin(t)));
        }
        g.push(row);
    }
    m.tint = -22;
    m.grid(s.stone, &g, false, 1);
    m.tint = old;
    // A shelf, and on it an urn or a bust.
    let sz = z + h * 0.42;
    m.block(s.trim, l, a + 0.07, b - 0.07, -deep - 0.02, -0.005, sz, sz + 0.035);
    let p = l.flat(u, -deep * 0.5);
    if rng.chance(0.5) {
        m.el(Kind::Furniture, "urn");
        m.lathe(
            s.stone,
            p.x,
            p.y,
            &[(0.0, sz + 0.035), (0.08, sz + 0.04), (0.05, sz + 0.1), (0.14, sz + 0.26), (0.1, sz + 0.4), (0.13, sz + 0.44), (0.11, sz + 0.47)],
            14,
            0.0,
            TAU,
            1,
        );
    } else {
        m.el(Kind::Furniture, "bust");
        m.lathe(s.stone, p.x, p.y, &[(0.0, sz + 0.035), (0.09, sz + 0.04), (0.07, sz + 0.14), (0.13, sz + 0.18), (0.1, sz + 0.34)], 12, 0.0, TAU, 1);
        m.lathe(s.stone, p.x, p.y, &[(0.07, sz + 0.34), (0.1, sz + 0.42), (0.09, sz + 0.52), (0.0, sz + 0.58)], 12, 0.0, TAU, 1);
    }
}

// Pictures, hangings and other art, all made by rule.

/// A painted field inside a frame on a wall, in the wall's own coordinates.
/// Each layer of paint lies on the one before, towards the room: away from
/// the wall is where `v` falls.
pub fn canvas(m: &mut Model, l: &Line, u0: f64, u1: f64, z0: f64, z1: f64, v: f64, kind: u8, rng: &mut Rng) {
    let old = m.tint;
    let (w, h) = (u1 - u0, z1 - z0);
    match kind {
        0 => {
            // A landscape: sky, hills, a band of water and a dark foreground.
            m.tint = 30;
            m.block(Mat::SignBlue, l, u0, u1, v, v + 0.002, z0 + h * 0.52, z1);
            m.tint = -20;
            let n = 7;
            for i in 0..n {
                let (a, b) = (lerp(u0, u1, i as f64 / n as f64), lerp(u0, u1, (i + 1) as f64 / n as f64));
                let t = 0.46 + 0.1 * noise(i as f64 * 1.7, 0.5, 11);
                m.tri(Mat::Slate, l.at(b, v - 0.003, z0 + h * 0.5), l.at(a, v - 0.003, z0 + h * 0.5), l.at((a + b) / 2.0, v - 0.003, z0 + h * (t + 0.18)));
            }
            m.tint = 8;
            m.block(Mat::GlazedTile, l, u0, u1, v - 0.005, v - 0.004, z0 + h * 0.22, z0 + h * 0.52);
            m.tint = -48;
            m.block(Mat::Leaf, l, u0, u1, v - 0.007, v - 0.006, z0, z0 + h * 0.26);
        }
        1 => {
            // A portrait: a dark ground, a figure and a pale face.
            m.tint = -55;
            m.block(Mat::Leather, l, u0, u1, v, v + 0.002, z0, z1);
            m.tint = -30;
            m.block(Mat::Slate, l, u0 + w * 0.2, u1 - w * 0.2, v - 0.004, v - 0.003, z0, z0 + h * 0.62);
            m.tint = 40;
            m.block(Mat::Linen, l, u0 + w * 0.38, u1 - w * 0.38, v - 0.006, v - 0.005, z0 + h * 0.6, z0 + h * 0.78);
            m.tint = 12;
            m.block(Mat::Crop, l, u0 + w * 0.3, u1 - w * 0.3, v - 0.005, v - 0.004, z0 + h * 0.3, z0 + h * 0.45);
        }
        2 => {
            // A still life on a table in the dark.
            m.tint = -60;
            m.block(Mat::DarkTimber, l, u0, u1, v, v + 0.002, z0, z1);
            m.tint = -18;
            m.block(Mat::Timber, l, u0, u1, v - 0.004, v - 0.003, z0 + h * 0.1, z0 + h * 0.3);
            for i in 0..5 {
                m.tint = (rng.range(-20.0, 40.0)) as i8;
                let x = lerp(u0 + w * 0.16, u1 - w * 0.16, i as f64 / 4.0);
                let k = [Mat::RedPaint, Mat::Crop, Mat::Leaf, Mat::Gold, Mat::Ceramic][i];
                m.block(k, l, x - w * 0.07, x + w * 0.07, v - 0.006, v - 0.005, z0 + h * 0.28, z0 + h * (0.4 + 0.12 * (i % 2) as f64));
            }
        }
        3 => {
            // Bands and blocks of colour.
            let pick = [Mat::RedPaint, Mat::SignBlue, Mat::Crop, Mat::Slate, Mat::Linen, Mat::GlazedTile];
            m.tint = 20;
            m.block(Mat::Linen, l, u0, u1, v, v + 0.002, z0, z1);
            let n = 2 + rng.below(4);
            for i in 0..n {
                m.tint = (rng.range(-40.0, 40.0)) as i8;
                let (a, b) = (rng.range(0.05, 0.6), rng.range(0.2, 0.5));
                let (c, d) = (rng.range(0.05, 0.6), rng.range(0.15, 0.45));
                m.block(
                    pick[rng.below(6)],
                    l,
                    lerp(u0, u1, a),
                    lerp(u0, u1, min(0.97, a + b)),
                    v - 0.004 - i as f64 * 0.001,
                    v - 0.003 - i as f64 * 0.001,
                    lerp(z0, z1, c),
                    lerp(z0, z1, min(0.97, c + d)),
                );
            }
        }
        4 => {
            // A map: a pale sheet, a coast and a grid.
            m.tint = 34;
            m.block(Mat::Linen, l, u0, u1, v, v + 0.002, z0, z1);
            m.tint = -10;
            let n = 9;
            for i in 0..n {
                let t = i as f64 / (n - 1) as f64;
                let a = lerp(u0 + w * 0.1, u1 - w * 0.1, t);
                let c = 0.25 + 0.4 * noise(t * 4.0, 2.0, 7);
                m.block(Mat::GlazedTile, l, a - w * 0.06, a + w * 0.06, v - 0.004, v - 0.003, z0 + h * c, z0 + h * (c + 0.3));
            }
            m.tint = -34;
            for i in 0..4 {
                let z = lerp(z0, z1, (i as f64 + 0.5) / 4.0);
                m.block(Mat::Slate, l, u0, u1, v - 0.006, v - 0.005, z - 0.003, z + 0.003);
            }
        }
        _ => {
            // Arms: a shield quartered in two tinctures with a charge.
            let pick = [Mat::RedPaint, Mat::SignBlue, Mat::Gold, Mat::Linen, Mat::GlazedTile];
            let (a, b) = (pick[rng.below(5)], pick[rng.below(5)]);
            for i in 0..2 {
                for j in 0..2 {
                    m.tint = 0;
                    m.block(
                        if (i + j) % 2 == 0 { a } else { b },
                        l,
                        lerp(u0, u1, i as f64 / 2.0),
                        lerp(u0, u1, (i + 1) as f64 / 2.0),
                        v,
                        v + 0.002,
                        lerp(z0, z1, j as f64 / 2.0),
                        lerp(z0, z1, (j + 1) as f64 / 2.0),
                    );
                }
            }
            m.tint = 20;
            m.block(Mat::Gold, l, u0 + w * 0.42, u1 - w * 0.42, v - 0.004, v - 0.003, z0 + h * 0.3, z1 - h * 0.2);
            m.block(Mat::Gold, l, u0 + w * 0.25, u1 - w * 0.25, v - 0.004, v - 0.003, z0 + h * 0.52, z0 + h * 0.62);
        }
    }
    m.tint = old;
}

/// A picture on a wall: frame, mount and a painting made by rule.
pub fn framed(m: &mut Model, l: &Line, s: &Scheme, u: f64, z0: f64, w: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "picture");
    let (a, b) = (u - w / 2.0, u + w / 2.0);
    let gilt = s.rich > 0.45 && (s.look != Look::Modern && s.look != Look::Minimal && s.look != Look::Industrial);
    let frame = if gilt { Mat::Gold } else if s.look == Look::Modern || s.look == Look::Minimal { Mat::DarkMetal } else { s.wood };
    let t = if gilt { 0.065 } else { 0.035 };
    m.block(frame, l, a, b, -0.05, 0.014, z0, z0 + h);
    if gilt {
        // A moulded frame with a raised outer edge.
        // Four strips, so that the picture shows between them.
        m.block(frame, l, a - 0.02, b + 0.02, -0.072, -0.04, z0 - 0.02, z0 + 0.03);
        m.block(frame, l, a - 0.02, b + 0.02, -0.072, -0.04, z0 + h - 0.03, z0 + h + 0.02);
        m.block(frame, l, a - 0.02, a + 0.03, -0.072, -0.04, z0 + 0.03, z0 + h - 0.03);
        m.block(frame, l, b - 0.03, b + 0.02, -0.072, -0.04, z0 + 0.03, z0 + h - 0.03);
    }
    let kinds: [u8; 6] = match s.look {
        Look::Modern | Look::Minimal | Look::MidCentury | Look::HighTech | Look::Deco => [3, 3, 3, 0, 4, 3],
        Look::Gothic | Look::Medieval => [5, 5, 1, 4, 5, 1],
        Look::Industrial | Look::Nordic => [3, 0, 4, 3, 0, 3],
        _ => [0, 1, 2, 1, 0, 4],
    };
    let kind = kinds[rng.below(6)];
    if kind == 3 && !gilt {
        canvas(m, l, a + t, b - t, z0 + t, z0 + h - t, -0.052, kind, rng);
    } else {
        let old = m.tint;
        m.tint = 30;
        m.block(Mat::Linen, l, a + t, b - t, -0.051, 0.0, z0 + t, z0 + h - t);
        m.tint = old;
        let e = t + min(w, h) * 0.1;
        canvas(m, l, a + e, b - e, z0 + e, z0 + h - e, -0.053, kind, rng);
    }
}

/// A woven hanging with a border and a worked field.
pub fn tapestry(m: &mut Model, l: &Line, s: &Scheme, u0: f64, u1: f64, z0: f64, z1: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "tapestry");
    let old = m.tint;
    let ground = [Mat::RedPaint, Mat::GlazedTile, Mat::SignBlue, Mat::Leather][rng.below(4)];
    // The cloth hangs in soft folds from a pole.
    let n = 16;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..4 {
        let t = j as f64 / 3.0;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let k = i as f64 / n as f64;
            let f = 0.012 * sin(k * 7.0 * TAU) * (0.4 + 0.6 * t);
            row.push(l.at(lerp(u0, u1, k), -0.03 - f, lerp(z1, z0, t)));
        }
        g.push(row);
    }
    m.tint = -14;
    m.grid(ground, &g, false, 2);
    m.tint = old;
    m.el(Kind::Ornament, "tapestry pole");
    m.block(s.metal, l, u0 - 0.06, u1 + 0.06, -0.055, -0.02, z1, z1 + 0.035);
    // A border and a scene of trees and figures.
    m.el(Kind::Furniture, "tapestry");
    let (w, h) = (u1 - u0, z1 - z0);
    let e = min(w, h) * 0.09;
    m.tint = 34;
    for (a, b) in [(e * 0.4, e)] {
        m.block(Mat::Crop, l, u0 + a, u1 - a, -0.046, -0.04, z0 + a, z0 + b);
        m.block(Mat::Crop, l, u0 + a, u1 - a, -0.046, -0.04, z1 - b, z1 - a);
        m.block(Mat::Crop, l, u0 + a, u0 + b, -0.046, -0.04, z0 + a, z1 - a);
        m.block(Mat::Crop, l, u1 - b, u1 - a, -0.046, -0.04, z0 + a, z1 - a);
    }
    m.tint = -34;
    let trees = max(2.0, (w / 0.8).floor()) as usize;
    for i in 0..trees {
        let x = lerp(u0 + e * 2.0, u1 - e * 2.0, (i as f64 + 0.5) / trees as f64);
        let th = h * rng.range(0.4, 0.68);
        m.block(Mat::Leaf, l, x - w * 0.055, x + w * 0.055, -0.046, -0.041, z0 + e * 2.0, z0 + e * 2.0 + th);
        m.tint = 24;
        m.block(Mat::Gold, l, x - w * 0.018, x + w * 0.018, -0.047, -0.042, z0 + e * 2.0, z0 + e * 2.0 + th * 0.4);
        m.tint = -34;
    }
    m.tint = old;
}

// Curtains, blinds and shutters.

/// Drapes at a window, or at the ends of a glazed wall. The pole runs the
/// width of the opening and the cloth falls to just above the floor.
pub fn curtains(m: &mut Model, room: &Room, s: &Scheme, rng: &mut Rng) {
    if !room.drapes {
        return;
    }
    let top = room.z + room.h;
    let heavy = s.rich > 0.4 && s.use_ != WET && s.use_ != SERVICE;
    for q in 0..4 {
        if !room.out[q] {
            continue;
        }
        let l = wall(room, q);
        let wins = windows(room, q);
        let mut runs: Vec<(f64, f64, f64)> = Vec::new();
        if wins.is_empty() {
            // No window is known, so the cloth dresses the ends of the wall.
            for (a, b) in spans(room, q, 0.1).iter() {
                if b - a > 1.4 {
                    runs.push((*a, *b, room.z + 0.04));
                }
            }
        } else {
            for (u, w, sill, _) in wins.iter() {
                runs.push((u - w / 2.0 - 0.16, u + w / 2.0 + 0.16, if *sill > 0.7 { room.z + sill - 0.04 } else { room.z + 0.04 }));
            }
        }
        for (a, b, foot) in runs.iter() {
            // The cloth ends before the walls that meet this one.
            let (a, b) = (&max(*a, 0.2), &min(*b, l.l - 0.2));
            if b - a < 0.5 {
                continue;
            }
            let head = min(top - 0.12, room.z + 2.9);
            if head - foot < 0.8 {
                continue;
            }
            if crate::furnish::olden(s.look) {
                // Shutters closed a window then; cloth hung round the bed.
                // Ours, from memory. The draw below is made all the same, so
                // that everything else in the room stays as it was.
                if heavy {
                    rng.chance(0.5);
                }
                continue;
            }
            m.el(Kind::Ornament, "curtain pole");
            let pole = if s.look == Look::Minimal || s.look == Look::HighTech { Mat::Chrome } else { s.metal };
            if heavy {
                // A pelmet hides the track.
                m.block(s.cloth, &l, *a - 0.08, *b + 0.08, -0.16, -0.03, head - 0.26, head);
                m.block(s.metal, &l, *a - 0.08, *b + 0.08, -0.17, -0.02, head - 0.28, head - 0.25);
            } else {
                m.block(pole, &l, *a - 0.1, *b + 0.1, -0.1, -0.06, head - 0.03, head + 0.01);
                for u in [*a - 0.1, *b + 0.1] {
                    let p = l.flat(u, -0.08);
                    m.lathe(pole, p.x, p.y, &[(0.0, head - 0.05), (0.035, head - 0.02), (0.035, head + 0.0), (0.0, head + 0.04)], 8, 0.0, TAU, 1);
                }
            }
            m.el(Kind::Furniture, "curtains");
            let w = min((b - a) * 0.3, 0.5);
            for (c, d) in [(*a - 0.06, *a - 0.06 + w), (*b + 0.06 - w, *b + 0.06)] {
                let p = l.flat(c, -0.1);
                let qq = l.flat(d, -0.1);
                drape(m, s.cloth, p3(p.x, p.y, *foot), p3(qq.x, qq.y, *foot), head - foot - 0.3, 4, 0.04);
            }
            if heavy && rng.chance(0.5) {
                // A sheer behind the heavy cloth.
                let p = l.flat(*a + 0.02, -0.055);
                let qq = l.flat(*b - 0.02, -0.055);
                drape(m, Mat::Linen, p3(p.x, p.y, *foot), p3(qq.x, qq.y, *foot), head - foot - 0.32, 9, 0.016);
            }
        }
    }
}

// Light.

/// A sconce on a wall: a bracket, a shade or a candle, and the glow.
pub fn sconce(m: &mut Model, l: &Line, s: &Scheme, u: f64, z: f64) {
    m.el(Kind::Furniture, "wall light");
    let p = l.flat(u, -0.02);
    match s.look {
        Look::Gothic | Look::Medieval => {
            m.block(s.metal, l, u - 0.02, u + 0.02, -0.26, 0.0, z, z + 0.04);
            m.block(s.metal, l, u - 0.02, u + 0.02, -0.06, 0.0, z, z + 0.3);
            let q = l.flat(u, -0.22);
            m.lathe(s.metal, q.x, q.y, &[(0.07, z + 0.04), (0.045, z + 0.08), (0.03, z + 0.1)], 8, 0.0, TAU, 1);
            m.lathe(Mat::Linen, q.x, q.y, &[(0.022, z + 0.1), (0.018, z + 0.26)], 6, 0.0, TAU, 1);
            m.lathe(Mat::AmberLight, q.x, q.y, &[(0.0, z + 0.26), (0.03, z + 0.31), (0.0, z + 0.4)], 6, 0.0, TAU, 1);
        }
        Look::Deco | Look::Baroque | Look::Victorian | Look::Classic | Look::Renaissance => {
            m.block(s.metal, l, u - 0.03, u + 0.03, -0.09, 0.0, z - 0.1, z + 0.14);
            for k in [-1.0, 1.0] {
                let q = l.flat(u + k * 0.14, -0.14);
                m.bar(s.metal, p3(p.x, p.y, z), p3(q.x, q.y, z + 0.1), 0.022, 0.022);
                m.lathe(s.metal, q.x, q.y, &[(0.045, z + 0.1), (0.028, z + 0.14), (0.028, z + 0.2)], 8, 0.0, TAU, 1);
                m.lathe(Mat::Lamp, q.x, q.y, &[(0.07, z + 0.2), (0.085, z + 0.34)], 10, 0.0, TAU, 1);
            }
        }
        _ => {
            m.block(s.metal, l, u - 0.05, u + 0.05, -0.07, 0.0, z - 0.08, z + 0.08);
            let q = l.flat(u, -0.1);
            m.lathe(Mat::Lamp, q.x, q.y, &[(0.07, z + 0.02), (0.1, z + 0.18)], 10, 0.0, TAU, 1);
        }
    }
}

/// A candle with a flame, standing on something.
pub fn candle(m: &mut Model, x: f64, y: f64, z: f64, h: f64, mat: Mat) {
    m.lathe(mat, x, y, &[(0.0, z), (0.045, z + 0.004), (0.028, z + 0.03), (0.016, z + 0.05), (0.016, z + h)], 8, 0.0, TAU, 1);
    m.lathe(Mat::AmberLight, x, y, &[(0.0, z + h), (0.016, z + h + 0.022), (0.0, z + h + 0.07)], 6, 0.0, TAU, 1);
}

/// A branched stand of candles.
pub fn candelabra(m: &mut Model, x: f64, y: f64, z: f64, arms: usize, mat: Mat) {
    m.el(Kind::Furniture, "candelabra");
    m.lathe(
        mat,
        x,
        y,
        &[(0.0, z), (0.1, z + 0.005), (0.08, z + 0.03), (0.025, z + 0.07), (0.03, z + 0.2), (0.02, z + 0.26), (0.02, z + 0.4)],
        10,
        0.0,
        TAU,
        1,
    );
    candle(m, x, y, z + 0.4, 0.2, Mat::Linen);
    for i in 0..arms {
        let a = i as f64 / arms as f64 * TAU;
        let (u, v) = (x + 0.16 * cos(a), y + 0.16 * sin(a));
        for k in 0..4 {
            let t0 = k as f64 / 4.0;
            let t1 = (k + 1) as f64 / 4.0;
            let q = |t: f64| p3(lerp(x, u, smooth(t)), lerp(y, v, smooth(t)), z + 0.2 + 0.14 * sin(t * PI * 0.9));
            m.bar(mat, q(t0), q(t1), 0.018, 0.018);
        }
        m.lathe(mat, u, v, &[(0.05, z + 0.3), (0.028, z + 0.33), (0.028, z + 0.35)], 8, 0.0, TAU, 1);
        candle(m, u, v, z + 0.35, 0.16, Mat::Linen);
    }
}

/// An iron basket of burning wood on a tripod.
pub fn brazier(m: &mut Model, x: f64, y: f64, z: f64, r: f64) {
    m.el(Kind::Furniture, "brazier");
    for i in 0..3 {
        let a = i as f64 / 3.0 * TAU + 0.5;
        m.bar(Mat::DarkMetal, p3(x + r * 1.1 * cos(a), y + r * 1.1 * sin(a), z), p3(x + r * 0.5 * cos(a), y + r * 0.5 * sin(a), z + 0.7), 0.035, 0.035);
    }
    m.lathe(Mat::DarkMetal, x, y, &[(r * 0.5, z + 0.7), (r, z + 0.9), (r * 0.96, z + 0.9)], 12, 0.0, TAU, 2);
    for i in 0..5 {
        let a = i as f64 * 1.3;
        m.lathe(
            Mat::AmberLight,
            x + r * 0.4 * cos(a),
            y + r * 0.4 * sin(a),
            &[(0.0, z + 0.86), (r * 0.28, z + 0.98), (r * 0.12, z + 1.12), (0.0, z + 1.25 + 0.08 * (i % 2) as f64)],
            6,
            0.0,
            TAU,
            1,
        );
    }
}

/// A torch in a ring on a wall.
pub fn torch(m: &mut Model, l: &Line, u: f64, z: f64) {
    m.el(Kind::Furniture, "torch");
    m.block(Mat::DarkMetal, l, u - 0.02, u + 0.02, -0.055, 0.0, z, z + 0.22);
    let p = l.flat(u, -0.14);
    m.lathe(Mat::DarkMetal, p.x, p.y, &[(0.07, z + 0.1), (0.075, z + 0.16), (0.055, z + 0.17)], 10, 0.0, TAU, 2);
    m.bar(Mat::DarkTimber, p3(p.x, p.y, z + 0.02), p3(p.x, p.y, z + 0.34), 0.038, 0.038);
    m.lathe(Mat::AmberLight, p.x, p.y, &[(0.0, z + 0.3), (0.07, z + 0.42), (0.03, z + 0.56), (0.0, z + 0.7)], 7, 0.0, TAU, 1);
}

// Clutter: the small things that follow the surface they sit on.

/// Books standing and leaning along a shelf.
pub fn books(m: &mut Model, x0: f64, x1: f64, y: f64, z: f64, tall: f64, rng: &mut Rng) {
    let mut x = x0;
    let old = m.tint;
    let mats = [Mat::Books, Mat::RedPaint, Mat::GlazedTile, Mat::Linen, Mat::Slate, Mat::Leather, Mat::SignBlue, Mat::Curtain];
    while x < x1 {
        let w = rng.range(0.018, 0.05);
        if x + w > x1 || rng.chance(0.05) {
            break;
        }
        m.tint = rng.range(-90.0, 90.0) as i8;
        let h = tall * rng.range(0.68, 0.95);
        let d = y + rng.range(0.19, 0.24);
        m.cube(mats[rng.below(8)], x, y + 0.03, z, x + w - 0.002, d, z + h);
        if rng.chance(0.14) {
            // A gilt band on the spine.
            m.tint = 40;
            m.cube(Mat::Gold, x, y + 0.026, z + h * 0.72, x + w - 0.002, y + 0.032, z + h * 0.8);
        }
        x += w;
    }
    // A few laid flat at the end of the run.
    if x1 - x > 0.12 && rng.chance(0.4) {
        let mut zz = z;
        for _ in 0..1 + rng.below(3) {
            m.tint = rng.range(-80.0, 60.0) as i8;
            let t = rng.range(0.022, 0.04);
            m.cube(mats[rng.below(8)], x + 0.01, y + 0.03, zz, min(x1, x + 0.17), y + 0.22, zz + t);
            zz += t;
        }
    }
    m.tint = old;
}

/// Plates standing on their edge at the back of a shelf.
pub fn plates(m: &mut Model, x0: f64, x1: f64, y: f64, z: f64, rng: &mut Rng) {
    let n = max(1.0, ((x1 - x0) / 0.24).floor()) as usize;
    let old = m.tint;
    for i in 0..n {
        let x = lerp(x0 + 0.12, x1 - 0.12, if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 });
        m.tint = rng.range(-20.0, 20.0) as i8;
        let r = rng.range(0.085, 0.12);
        let mut g: Vec<Vec<V3>> = Vec::new();
        for (k, v) in [(0.0, 0.0), (0.82, 0.004), (1.0, 0.016), (0.99, 0.02)] {
            let mut row = Vec::new();
            for j in 0..15 {
                let a = j as f64 / 14.0 * TAU;
                row.push(p3(x + r * k * cos(a), y + v, z + r + r * k * sin(a)));
            }
            g.push(row);
        }
        m.grid(Mat::Ceramic, &g, true, 1);
    }
    m.tint = old;
}

/// A jug, a bowl, a bottle or a jar, by its number.
pub fn vessel(m: &mut Model, x: f64, y: f64, z: f64, h: f64, kind: u8, mat: Mat) {
    match kind % 6 {
        0 => m.lathe(mat, x, y, &[(0.0, z), (h * 0.3, z + h * 0.04), (h * 0.42, z + h * 0.45), (h * 0.3, z + h * 0.8), (h * 0.36, z + h * 0.95), (h * 0.33, z + h)], 14, 0.0, TAU, 1),
        1 => m.lathe(mat, x, y, &[(0.0, z), (h * 0.5, z + h * 0.1), (h * 0.62, z + h * 0.6), (h * 0.6, z + h), (h * 0.55, z + h * 0.92)], 16, 0.0, TAU, 1),
        2 => m.lathe(mat, x, y, &[(0.0, z), (h * 0.2, z + h * 0.03), (h * 0.26, z + h * 0.4), (h * 0.1, z + h * 0.66), (h * 0.09, z + h), (h * 0.12, z + h)], 12, 0.0, TAU, 1),
        3 => m.lathe(mat, x, y, &[(0.0, z), (h * 0.34, z + h * 0.05), (h * 0.34, z + h * 0.72), (h * 0.3, z + h * 0.84), (h * 0.3, z + h)], 12, 0.0, TAU, 1),
        4 => m.lathe(mat, x, y, &[(0.0, z), (h * 0.28, z + h * 0.06), (h * 0.36, z + h * 0.5), (h * 0.22, z + h * 0.88), (h * 0.26, z + h)], 14, 0.0, TAU, 1),
        _ => m.lathe(mat, x, y, &[(0.0, z), (h * 0.45, z + h * 0.08), (h * 0.5, z + h * 0.55), (h * 0.44, z + h * 0.85), (h * 0.2, z + h * 0.88), (h * 0.18, z + h)], 14, 0.0, TAU, 1),
    }
}

/// A few leaves on stems in a pot or a vase.
pub fn sprig(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    for i in 0..26 {
        let a = i as f64 * 2.4;
        let t = (i as f64 + 1.0) / 26.0;
        let out = h * (0.2 + 0.5 * t);
        let top = p3(x + out * cos(a), y + out * sin(a), z + h * (1.15 - 0.6 * t));
        let foot = p3(x + 0.01 * cos(a), y + 0.01 * sin(a), z);
        let side = mul(p3(-sin(a), cos(a), 0.0), h * 0.09);
        let mid = add(mul(add(top, foot), 0.5), p3(0.0, 0.0, h * 0.12));
        m.tri(Mat::Leaf, foot, add(mid, side), top);
        m.tri(Mat::Leaf, foot, top, sub(mid, side));
    }
}

/// Bread, fruit, cheese and a ham on a board.
pub fn food(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "food");
    let old = m.tint;
    m.tint = -20;
    m.cube(Mat::Timber, x - 0.2, y - 0.14, z, x + 0.2, y + 0.14, z + 0.018);
    m.tint = 0;
    for i in 0..3 {
        let a = rng.range(0.0, TAU);
        let (u, v) = (x + 0.13 * cos(a), y + 0.08 * sin(a));
        match i {
            0 => {
                m.tint = -16;
                m.lathe(Mat::Crop, u, v, &[(0.0, z + 0.018), (0.07, z + 0.03), (0.075, z + 0.08), (0.04, z + 0.11), (0.0, z + 0.115)], 10, 0.0, TAU, 1);
            }
            1 => {
                m.tint = 20;
                for k in 0..4 {
                    let b = rng.range(0.0, TAU);
                    m.dome(if k % 2 == 0 { Mat::RedPaint } else { Mat::Leaf }, u + 0.04 * cos(b), v + 0.04 * sin(b), z + 0.018, 0.028, 0.0, 8);
                }
            }
            _ => {
                m.tint = 24;
                m.lathe(Mat::Crop, u, v, &[(0.0, z + 0.018), (0.055, z + 0.018), (0.055, z + 0.05), (0.0, z + 0.05)], 8, 0.0, TAU, 2);
            }
        }
    }
    m.tint = old;
}

/// Papers, a book open, a quill and an inkwell on a writing surface.
pub fn papers(m: &mut Model, x: f64, y: f64, z: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "papers");
    let old = m.tint;
    for i in 0..3 {
        m.tint = 28;
        let (a, b) = (rng.range(-0.1, 0.1), rng.range(-0.06, 0.06));
        m.cube(Mat::Linen, x + a - 0.1, y + b - 0.07, z + i as f64 * 0.002, x + a + 0.1, y + b + 0.07, z + 0.002 + i as f64 * 0.002);
    }
    m.tint = -40;
    m.cube(Mat::Leather, x + 0.16, y - 0.09, z, x + 0.37, y + 0.09, z + 0.03);
    m.tint = 34;
    m.cube(Mat::Linen, x + 0.17, y - 0.085, z + 0.03, x + 0.36, y + 0.085, z + 0.034);
    m.tint = old;
    m.lathe(Mat::DarkMetal, x - 0.17, y + 0.1, &[(0.0, z), (0.028, z + 0.004), (0.03, z + 0.04), (0.02, z + 0.05)], 10, 0.0, TAU, 1);
    m.bar(Mat::Linen, p3(x - 0.17, y + 0.1, z + 0.04), p3(x - 0.12, y + 0.2, z + 0.2), 0.008, 0.008);
}

/// Cloths, towels or a throw folded over an edge.
pub fn cloth_over(m: &mut Model, mat: Mat, a: V3, b: V3, drop: f64, folds: usize) {
    let d = sub(b, a);
    let side = unit(p3(d.y, -d.x, 0.0));
    let n = folds * 4;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for k in 0..5 {
        let t = k as f64 / 4.0;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let s = i as f64 / n as f64;
            let w = sin(s * folds as f64 * TAU) * 0.012;
            let p = add(add(a, mul(d, s)), mul(side, w));
            let lift = if t < 0.2 { 0.0 } else { -(t - 0.2) / 0.8 * drop };
            row.push(p3(p.x, p.y, a.z + lift));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
}

/// A rug with a border, a field and a fringe.
pub fn rug(m: &mut Model, r: [f64; 4], z: f64, s: &Scheme, rng: &mut Rng) {
    m.el(Kind::Furniture, "rug");
    let old = m.tint;
    let (ground, border) = match s.look {
        Look::Modern | Look::Minimal | Look::Nordic | Look::MidCentury => (Mat::Rug, Mat::Linen),
        Look::Industrial | Look::HighTech => (Mat::Felt, Mat::Slate),
        Look::Japanese => (Mat::Tatami, Mat::DarkTimber),
        _ => (Mat::RedPaint, Mat::Gold),
    };
    let e = limit(min(r[2] - r[0], r[3] - r[1]) * 0.09, 0.06, 0.2);
    m.tint = -10;
    m.cube(ground, r[0], r[1], z, r[2], r[3], z + 0.012);
    m.tint = 26;
    for (a, b) in [(e * 0.45, e * 0.75), (e, e * 1.25)] {
        m.cube(border, r[0] + a, r[1] + a, z + 0.012, r[2] - a, r[1] + b, z + 0.0145);
        m.cube(border, r[0] + a, r[3] - b, z + 0.012, r[2] - a, r[3] - a, z + 0.0145);
        m.cube(border, r[0] + a, r[1] + a, z + 0.012, r[0] + b, r[3] - a, z + 0.0145);
        m.cube(border, r[2] - b, r[1] + a, z + 0.012, r[2] - a, r[3] - a, z + 0.0145);
    }
    // A worked field: lozenges down the middle, or nothing where it is plain.
    if s.look != Look::Minimal && s.look != Look::Japanese {
        m.tint = 18;
        let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        let long = max(r[2] - r[0], r[3] - r[1]);
        let n = max(1.0, (long / 0.9).floor()) as usize;
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64;
            let (x, y) = if r[2] - r[0] > r[3] - r[1] { (lerp(r[0] + e * 2.0, r[2] - e * 2.0, t), cy) } else { (cx, lerp(r[1] + e * 2.0, r[3] - e * 2.0, t)) };
            let k = min(min(r[2] - r[0], r[3] - r[1]) * 0.22, 0.34);
            for j in 0..4 {
                let a = j as f64 / 4.0 * TAU + PI / 4.0;
                let b = (j + 1) as f64 / 4.0 * TAU + PI / 4.0;
                m.tri(border, p3(x, y, z + 0.0145), p3(x + k * cos(a), y + k * sin(a), z + 0.0145), p3(x + k * cos(b), y + k * sin(b), z + 0.0145));
            }
        }
    }
    m.tint = old;
    // A fringe at the two short ends.
    if s.look != Look::Modern && s.look != Look::Minimal {
        m.el(Kind::Furniture, "rug fringe");
        let along_x = r[2] - r[0] > r[3] - r[1];
        for t in [0.0, 1.0] {
            let n = 18;
            for i in 0..n {
                let k = (i as f64 + 0.5) / n as f64;
                let (x, y) = if along_x {
                    (lerp(r[0], r[2], t) + (t - 0.5) * 0.1, lerp(r[1], r[3], k))
                } else {
                    (lerp(r[0], r[2], k), lerp(r[1], r[3], t) + (t - 0.5) * 0.1)
                };
                let _ = rng.unit();
                m.cube(Mat::Linen, x - 0.025, y - 0.008, z + 0.002, x + 0.025, y + 0.008, z + 0.008);
            }
        }
    }
}

/// Everything the shell draws, in the order that reads best if the budget
/// runs out: floor, skirting, cornice, panelling, ceiling, casings, curtains.
pub fn shell(m: &mut Model, room: &Room, s: &Scheme, p: &Purse, rng: &mut Rng) {
    if p.can(m, 0) {
        floorwork(m, room, s, rng);
    }
    skirt(m, room, s);
    cornice(m, room, s);
    let dado_z = room.z + limit(room.h * 0.3, 0.8, 1.05);
    if p.can(m, 1) {
        rails(m, room, s, dado_z);
        match s.wainscot {
            1 => panelling(m, room, s, room.z + s.skirting, dado_z, rng),
            2 => panelling(m, room, s, room.z + s.skirting, room.z + room.h - 0.08, rng),
            3 => panelling(m, room, s, room.z + s.skirting, room.z + room.h - limit(room.h * 0.17, 0.4, 0.75), rng),
            _ => {}
        }
    }
    if p.can(m, 1) && room.ceiled && room.h < 3.95 {
        ceiling(m, room, s, rng);
    }
    if p.can(m, 1) {
        casings(m, room, s);
    }
    if p.can(m, 2) {
        curtains(m, room, s, rng);
    }
}
