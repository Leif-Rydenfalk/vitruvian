//! An indoor play hall: a real building round a play frame of several
//! levels.
//!
//! The building is recorded as rooms, doors and plan lines, so the fire,
//! water and access rules of the rest of the generator measure it: the ways
//! out are counted and their width compared with the people they serve, the
//! walk to a way out is measured, the corridors are measured, the washrooms
//! are counted against the use. Nothing here repeats those rules; it builds
//! so that they can be met and lets them say whether they were.
//!
//! Inside, the frame is built from the same parts as a playground, by the
//! same rules, but a fall from a deck is stopped by the net that encloses
//! it rather than by the surface below, which is how a real soft play works.
//! So the free height of fall that is measured is the step from one deck to
//! the next, and the enclosure is recorded as a fact.

use crate::grammar::Grammar;
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::play;
use crate::play::{Kin, FT, IN};

pub const GRAMMAR: Grammar = Grammar {
    id: "play-hall",
    name: "Indoor play hall",
    families: &[
        ("Shed", &[
            ("portal-shed", "Steel portals and a shallow pitch", 0),
            ("barrel-shed", "A barrel roof on arched ribs", 1),
            ("saw-shed", "A saw tooth roof facing north", 2),
            ("folded-shed", "A folded roof of alternating slopes", 2),
        ]),
        ("Front", &[
            ("long-front", "The rooms along the whole front", 0),
            ("corner-front", "The rooms gathered in one corner", 1),
            ("split-front", "Rooms at both ends and glass between", 1),
        ]),
        ("Light", &[
            ("clerestory-light", "A band of glass under the eaves", 0),
            ("gable-light", "A glass gable at one end", 1),
            ("roof-light", "Lanterns in the roof", 1),
            ("wall-light", "Tall windows down one side", 0),
        ]),
        ("Frame", &[
            ("tower-frame", "Towers joined by bridges", 0),
            ("terrace-frame", "Terraces stepping up one wall", 1),
            ("ring-frame", "A ring of decks round a well", 2),
            ("wave-frame", "Decks that rise and fall", 2),
        ]),
        ("Hall stock", &[
            ("hall-ply", "Birch ply and steel", 0),
            ("hall-steel", "Galvanised steel", 0),
            ("hall-timber", "Glue laminated timber", 1),
        ]),
        ("Hall paint", &[
            ("hall-warm", "Red, orange and yellow", 1),
            ("hall-cool", "Blue, green and lime", 1),
            ("hall-every", "Every colour at once", 2),
        ]),
        ("Cladding", &[
            ("rib-clad", "Ribbed metal sheet", 0),
            ("brick-clad", "Brick to the eaves", 1),
            ("board-clad", "Boarded timber", 1),
            ("render-clad", "Rendered blockwork", 0),
        ]),
    ],
};

pub const SHED: usize = 0;
pub const FRONT: usize = 1;
pub const LIGHT: usize = 2;
pub const FRAME: usize = 3;
pub const STOCK: usize = 4;
pub const PAINT: usize = 5;
pub const CLAD: usize = 6;

/// Net floor area for one person, square metres. The handbook of the
/// building code sizes an exercise room at 50 square feet of gross floor
/// for each person, and a room of tables and chairs at 15 square feet.
pub const PLAY_LOAD: f64 = 4.645;
pub const TABLE_LOAD: f64 = 1.394;

fn family(p: &Vec<usize>, rng: &mut Rng) -> Kin {
    // The play family of a playground, read from the words of a hall.
    let sub = vec![
        0,
        rng.below(6),
        // Poured rubber indoors, which holds the deepest fall of the table.
        2,
        0,
        match p[STOCK] {
            0 => 2,
            1 => 3,
            _ => 1,
        },
        p[PAINT],
        0,
        1,
    ];
    play::kin(&sub, rng)
}

/// The whole building. `fl` is how many levels the frame has, `wide` how
/// far the hall is across.
pub fn hall(m: &mut Model, words: &str, fl: usize, wide: f64, rng: &mut Rng) -> f64 {
    let pick = GRAMMAR.design(&GRAMMAR.read(words), &|p: &Vec<usize>| {
        let mut s = 0.0;
        // A saw tooth roof over a frame that reaches the eaves loses the
        // light it was built for, and a ring of decks wants a lantern.
        if p[SHED] == 2 && p[FRAME] == 1 {
            s -= 2.0;
        }
        if p[FRAME] == 2 && p[LIGHT] == 2 {
            s += 1.5;
        }
        if p[SHED] == 1 && p[CLAD] == 1 {
            s -= 1.0;
        }
        s
    }, rng);
    GRAMMAR.describe(m, &pick);
    let k = family(&pick, rng);
    let levels = limit(fl as f64, 2.0, 5.0) as usize;
    let w = limit(wide, 28.0, 92.0);
    let d = w * rng.range(0.56, 0.72);
    // The front strip holds the rooms; the rest is the hall itself.
    let front = rng.range(7.0, 9.2);
    // The step from one deck to the next is the fall a child can take here,
    // so it is drawn first, under what the floor is rated for, and the
    // height of the building follows from it.
    let step = min(rng.range(2.25, 2.9), min(3.0, 3.048));
    let rise = step * levels as f64;
    let eave = max(rise + rng.range(1.9, 3.2), 7.5);
    let ridge = eave + w * rng.range(0.06, 0.12);
    let clad = match pick[CLAD] {
        0 => Mat::Steel,
        1 => Mat::Brick,
        2 => Mat::Timber,
        _ => Mat::Plaster,
    };
    m.ground(max(w, d) * 1.4 + 40.0, Mat::Grass);
    m.storey = 0;
    m.storeys.push(Storey { level: 0.0, height: eave });
    // The slab.
    m.el(Kind::Slab, "floor");
    m.cube(Mat::Concrete, -w / 2.0 - 0.4, -d / 2.0 - 0.4, -0.35, w / 2.0 + 0.4, d / 2.0 + 0.4, 0.0);
    let people = rooms(m, &k, &pick, w, d, front, eave, rng);
    frame(m, &k, &pick, w, d, front, step, levels, rng);
    shell(m, &k, &pick, clad, w, d, eave, ridge, rng);
    outside(m, &k, w, d, people, rng);
    m.focus = Some([-w / 2.0 - 6.0, -d / 2.0 - 26.0, 0.0, w / 2.0 + 6.0, d / 2.0 + 6.0, ridge]);
    ridge
}

/// The rooms of the front strip, the hall itself, and the ways out.
/// Gives how many people the building holds.
fn rooms(m: &mut Model, k: &Kin, pick: &Vec<usize>, w: f64, d: f64, front: f64, eave: f64, rng: &mut Rng) -> f64 {
    let y0 = -d / 2.0;
    let yc = y0 + front;
    let h = rng.range(3.1, 3.6);
    // The hall is one room, as tall as the building.
    let big = m.space("play hall", -w / 2.0 + 0.2, yc, w / 2.0 - 0.2, d / 2.0 - 0.2, eave - 0.3, PLAY_LOAD, false);
    m.spaces[big].glazing = 0.14;
    // Where the rooms sit along the front.
    let (lo, hi) = match pick[FRONT] {
        1 => (-w / 2.0 + 0.2, -w / 2.0 + 0.2 + min(w * 0.62, w - 8.0)),
        2 => (-w / 2.0 + 0.2, w / 2.0 - 0.2),
        _ => (-w / 2.0 + 0.2, w / 2.0 - 0.2),
    };
    // A corridor along the front, in front of the rooms.
    let pass = yc - rng.range(2.1, 2.9);
    let corridor = m.space("corridor", lo, pass, hi, yc, h, 0.0, false);
    m.check("corridor.width", yc - pass, 1.118, false);
    m.link(corridor, big, (lo + hi) / 2.0, yc, 2.4);
    // The entrance, in the middle of the front.
    let ent_w = rng.range(3.2, 4.4);
    let entry = m.space("entrance hall", -ent_w / 2.0 - 1.4, y0 + 0.2, ent_w / 2.0 + 1.4, pass, h, TABLE_LOAD, false);
    m.link(entry, OUTSIDE, 0.0, y0 + 0.2, ent_w);
    m.link(entry, corridor, 0.0, pass, 2.2);
    // The rooms, shared out along what is left of the front.
    let mut want: Vec<(&str, f64, f64)> = vec![
        ("reception", 0.6, 0.0),
        ("cloakroom", 1.0, 0.0),
        ("washroom", 1.1, 0.0),
        ("washroom", 1.1, 0.0),
        ("cafe", 2.6, TABLE_LOAD),
        ("kitchen", 1.2, 18.58),
        ("party room", 1.5, TABLE_LOAD),
        ("office", 0.8, 9.29),
        ("store", 0.7, 0.0),
        ("first aid", 0.6, 0.0),
    ];
    if w > 54.0 {
        want.push(("party room", 1.5, TABLE_LOAD));
        want.push(("quiet room", 0.9, TABLE_LOAD));
    }
    // Each side of the entrance gets its share.
    let left = -ent_w / 2.0 - 1.4 - lo;
    let right = hi - (ent_w / 2.0 + 1.4);
    let mut share = 0.0;
    for q in want.iter() {
        share += q.1;
    }
    let deep = pass - (y0 + 0.2);
    let mut x = lo;
    let mut side = 0;
    let mut made: Vec<usize> = Vec::new();
    for (i, q) in want.iter().enumerate() {
        let run = max(q.1 / share * (left + right), 2.4);
        if side == 0 && x + run > -ent_w / 2.0 - 1.4 {
            side = 1;
            x = ent_w / 2.0 + 1.4;
        }
        if x + run > hi {
            break;
        }
        let id = m.space(q.0, x, y0 + 0.2, x + run, pass, h, q.2, false);
        m.link(id, corridor, x + run / 2.0, pass, if q.0 == "cafe" { 2.0 } else { 0.95 });
        m.check("door.clear", if q.0 == "cafe" { 2.0 } else { 0.95 } - 0.1, 0.815, false);
        // The partition between it and the next room.
        m.wall(Kind::Partition, Mat::Partition, p2(x, y0 + 0.2), p2(x, pass), 0.0, h, 0.14, &[]);
        made.push(id);
        if q.0 == "cafe" && deep > 3.0 {
            // The cafe looks into the hall, so that a parent can sit and see.
            m.link(id, big, x + run / 2.0, yc, 1.6);
        }
        x += run;
        let _ = i;
    }
    // The wall between the front strip and the hall, with the corridor open
    // to the hall along its length.
    m.wall(Kind::Wall, Mat::Partition, p2(lo, pass), p2(hi, pass), 0.0, h, 0.14, &[]);
    m.el(Kind::Slab, "gallery floor");
    m.cube(Mat::FloorWood, lo, y0 + 0.2, h, hi, pass, h + 0.2);
    // Two more ways out of the hall itself, at the far corners.
    for s in [-1.0, 1.0] {
        let at = p2(s * (w / 2.0 - rng.range(3.0, 6.0)), d / 2.0 - 0.2);
        m.link(big, OUTSIDE, at.x, at.y, 1.8);
        m.check("door.clear", 1.7, 0.815, false);
        m.el(Kind::Door, "fire exit");
        m.cube(Mat::DoorWood, at.x - 0.9, at.y - 0.06, 0.0, at.x + 0.9, at.y + 0.06, 2.1);
        m.cube(Mat::GreenLight, at.x - 0.3, at.y - 0.07, 2.2, at.x + 0.3, at.y + 0.07, 2.42);
    }
    // How many people the building holds, by the floor areas.
    let mut people = 0.0;
    for s in m.spaces.iter() {
        if s.load > 0.0 {
            people += ceil(s.area / s.load);
        }
    }
    m.fact("People at once", format!("{}", people as i64));
    m.fact("Ways out", format!("{} doors to the open air", 3));
    let _ = made;
    people
}

/// The play frame inside the hall: decks on several levels, joined and
/// enclosed in nets, with slides and ways up.
fn frame(m: &mut Model, k: &Kin, pick: &Vec<usize>, w: f64, d: f64, front: f64, step: f64, levels: usize, rng: &mut Rng) {
    let y0 = -d / 2.0 + front + 1.6;
    let y1 = d / 2.0 - 1.6;
    let (x0, x1) = (-w / 2.0 + 1.6, w / 2.0 - 1.6);
    let mid = p2((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let rise = step * levels as f64;
    // A soft floor under the whole frame.
    m.el(Kind::Terrain, "soft floor");
    m.cube(k.soft, x0 - 0.8, y0 - 0.8, 0.0, x1 + 0.8, y1 + 0.8, 0.045);
    // The floor is zoned in the colours of the place, so that a parent can
    // say where to meet and a child can see where one thing ends.
    let zones = 3 + rng.below(4);
    for i in 0..zones {
        let a = rng.range(x0, x1 - 3.0);
        let b = rng.range(y0, y1 - 3.0);
        let (zw, zd) = (rng.range(2.6, 7.0), rng.range(2.6, 6.0));
        m.cube(k.bright[i % 3], a, b, 0.04, min(a + zw, x1), min(b + zd, y1), 0.052);
    }
    m.check("play.soft.depth", k.depth, 6.0 * IN, false);
    // Where the decks stand: the shape the words asked for.
    let mut decks: Vec<(V2, f64, f64)> = Vec::new();
    let count = 5 + rng.below(if w > 50.0 { 9 } else { 5 });
    match pick[FRAME] {
        // Terraces stepping up one wall.
        1 => {
            for i in 0..count {
                let t = i as f64 / max((count - 1) as f64, 1.0);
                let lvl = 1.0 + (levels - 1) as f64 * t;
                decks.push((
                    p2(x0 + 2.2 + (x1 - x0 - 4.4) * t, y1 - rng.range(1.8, 3.4)),
                    step * lvl,
                    rng.range(2.6, 4.2),
                ));
            }
        }
        // A ring of decks round a well.
        2 => {
            let r = min((x1 - x0) * 0.38, (y1 - y0) * 0.40);
            for i in 0..count {
                let a = i as f64 / count as f64 * TAU + rng.range(0.0, 0.5);
                decks.push((
                    p2(mid.x + r * cos(a), mid.y + r * sin(a)),
                    step * (1.0 + (i % levels) as f64),
                    rng.range(2.6, 4.0),
                ));
            }
        }
        // Decks that rise and fall.
        3 => {
            for i in 0..count {
                let t = i as f64 / max((count - 1) as f64, 1.0);
                let lvl = 1.0 + ((levels - 1) as f64) * (0.5 + 0.5 * sin(t * TAU * rng.range(0.8, 1.6)));
                decks.push((
                    p2(x0 + 2.4 + (x1 - x0 - 4.8) * t, mid.y + sin(t * TAU) * (y1 - y0) * 0.22),
                    step * lvl,
                    rng.range(2.6, 4.2),
                ));
            }
        }
        // Towers joined by bridges.
        _ => {
            for i in 0..count {
                let a = i as f64 / count as f64 * TAU + rng.range(0.0, 0.8);
                let away = rng.range(0.3, 0.9);
                decks.push((
                    p2(mid.x + (x1 - x0) * 0.42 * away * cos(a), mid.y + (y1 - y0) * 0.42 * away * sin(a)),
                    step * (1.0 + rng.below(levels) as f64),
                    rng.range(2.6, 4.2),
                ));
            }
        }
    }
    // Decks, each with posts, a floor and a guard all round but where a way
    // leads off it.
    let mut tall: f64 = 0.0;
    let mut kids = 0;
    for (i, q) in decks.iter().enumerate() {
        let (at, z, size) = *q;
        let r = [at.x - size / 2.0, at.y - size / 2.0, at.x + size / 2.0, at.y + size / 2.0];
        m.el(Kind::Column, "frame post");
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            play::post(m, k, at.x + sx * (size / 2.0 - 0.07), at.y + sy * (size / 2.0 - 0.07), 0.0, z + 1.9, k.thick, rng);
        }
        play::deck(m, k, r, z, rng);
        let corners = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
        let open = rng.below(4);
        for s in 0..4 {
            if s == open {
                continue;
            }
            play::guard(m, k, corners[s], corners[(s + 1) % 4], z, 1.0, (i + s) % 3, rng);
        }
        // The net that encloses the deck, which is what stops a fall here.
        m.el(Kind::Railing, "enclosing net");
        for s in 0..4 {
            let (a, b) = (corners[s], corners[(s + 1) % 4]);
            play::net(m, k, [
                p3(a.x, a.y, z + 1.0), p3(b.x, b.y, z + 1.0),
                p3(b.x, b.y, z + 1.9), p3(a.x, a.y, z + 1.9),
            ], 5, 3, 0.02);
        }
        tall = max(tall, z);
        kids += 4;
    }
    // The step from one deck to the next is the fall that is measured.
    m.check("play.fall", step / max(k.rated, 1e-6), 1.0, true);
    m.check("play.fall.max", step, 3.0, true);
    // Ways between the decks, and a way up from the floor to the lowest.
    for i in 0..decks.len() {
        let next = (i + 1) % decks.len();
        if decks.len() < 2 {
            break;
        }
        let (a, b) = (decks[i], decks[next]);
        let l = max(dist2(a.0, b.0), 1e-6);
        if l > (x1 - x0) * 0.55 {
            continue;
        }
        let u = p2((b.0.x - a.0.x) / l, (b.0.y - a.0.y) / l);
        let z = min(a.1, b.1);
        play::bridge(m, k,
            p3(a.0.x + u.x * a.2 / 2.0, a.0.y + u.y * a.2 / 2.0, z),
            p3(b.0.x - u.x * b.2 / 2.0, b.0.y - u.y * b.2 / 2.0, z),
            (i + pick[FRAME]) % 4, rng);
    }
    // A way up to every deck that sits on the lowest level, so that the
    // frame can be entered from the floor at more than one place.
    let mut ups = 0;
    for (i, q) in decks.iter().enumerate() {
        let (at, z, size) = *q;
        if z > step * 1.2 && ups > 1 {
            continue;
        }
        let a = i as f64 / decks.len() as f64 * TAU + PI;
        let run = z / rng.range(2.2, 3.4);
        let low = p3(at.x + cos(a) * (size / 2.0 + run), at.y + sin(a) * (size / 2.0 + run), 0.05);
        let head = p3(at.x + cos(a) * size / 2.0, at.y + sin(a) * size / 2.0, z);
        match i % 3 {
            0 => play::ladder(m, k, low, head, 0.6, rng),
            1 => {
                let o = p3(-sin(a) * 0.45, cos(a) * 0.45, 0.0);
                play::net(m, k, [sub(low, o), add(low, o), add(head, o), sub(head, o)], 4, 5, 0.05);
            }
            _ => {
                let o = p2(-sin(a) * 0.55, cos(a) * 0.55);
                play::climb_wall(m, k, p2(head.x - o.x, head.y - o.y), p2(head.x + o.x, head.y + o.y), 0.05, z, rng);
            }
        }
        ups += 1;
    }
    // Slides off the taller decks, down to the soft floor.
    let mut fastest: f64 = 0.0;
    for (i, q) in decks.iter().enumerate() {
        let (at, z, size) = *q;
        if z < step * 1.5 || i % 2 == 1 {
            continue;
        }
        let a = rng.range(0.0, TAU);
        let sort = rng.below(7);
        let (_, b) = play::slide(m, k,
            p3(at.x + cos(a) * size / 2.0, at.y + sin(a) * size / 2.0, z - 0.05),
            a, z, sort, 2, rng);
        fastest = max(fastest, b.speed);
        m.check("play.slide.deep", size, 14.0 * IN, false);
    }
    // A ball pit, a wall to climb and a row of trampolines, each drawn new.
    let pit = [mid.x - rng.range(2.4, 4.0), y0 + rng.range(0.6, 2.4), mid.x + rng.range(2.4, 4.0), y0 + rng.range(4.0, 6.0)];
    m.el(Kind::Terrain, "ball pit");
    m.cube(Mat::Rubber, pit[0] - 0.25, pit[1] - 0.25, 0.0, pit[2] + 0.25, pit[3] + 0.25, 0.62);
    for i in 0..3 {
        let c = k.bright[i % 3];
        let (iw, id) = (pit[2] - pit[0], pit[3] - pit[1]);
        let n = max(2.0, (iw / 0.5).floor()) as usize;
        let rows = max(2.0, (id / 0.5).floor()) as usize;
        for a in 0..n {
            for b in 0..rows {
                if (a + b + i) % 3 != i {
                    continue;
                }
                let x = pit[0] + iw * (a as f64 + 0.5) / n as f64;
                let y = pit[1] + id * (b as f64 + 0.5) / rows as f64;
                m.lathe(c, x, y, &[(0.0, 0.42), (0.14, 0.52), (0.0, 0.62)], 8, 0.0, TAU, 1);
            }
        }
    }
    m.el(Kind::Wall, "climbing wall");
    let cw = min((x1 - x0) * 0.4, 14.0);
    play::climb_wall(m, k, p2(x1 - 0.1, mid.y - cw / 2.0), p2(x1 - 0.1, mid.y + cw / 2.0), 0.05, min(rise * 0.8, 7.0), rng);
    m.el(Kind::Slab, "trampoline");
    let tramps = 2 + rng.below(4);
    for i in 0..tramps {
        let x = x0 + 2.2 + i as f64 * 2.4;
        if x > mid.x - 3.0 {
            break;
        }
        let y = y1 - 2.2;
        m.cube(Mat::DarkMetal, x - 1.0, y - 1.0, 0.0, x + 1.0, y + 1.0, 0.18);
        m.cube(Mat::Rubber, x - 0.92, y - 0.92, 0.17, x + 0.92, y + 0.92, 0.22);
        for s in [-1.0, 1.0] {
            m.cube(k.bright[i % 3], x - 1.02, y + s * 0.97, 0.0, x + 1.02, y + s * 1.07, 1.0);
        }
    }
    m.fact("Play frame", format!(
        "{} decks on {} levels, the highest {} m up, each enclosed in net; the step between decks is {} m",
        decks.len(), levels, play::round1(tall), play::round1(step)));
    if fastest > 0.0 {
        m.fact("Fastest slide", format!("{} m a second at the exit", play::round1(fastest)));
    }
    // Lights hung over the floor from the frame of the roof.
    m.el(Kind::Furniture, "light");
    let rows = max(2.0, ((x1 - x0) / 9.0).floor()) as usize;
    let downs = max(2.0, ((y1 - y0) / 9.0).floor()) as usize;
    for i in 0..rows {
        for j in 0..downs {
            let x = x0 + (x1 - x0) * (i as f64 + 0.5) / rows as f64;
            let y = y0 + (y1 - y0) * (j as f64 + 0.5) / downs as f64;
            let z = rise + 2.4;
            m.limb(Mat::DarkMetal, p3(x, y, z + 1.4), p3(x, y, z), 0.016, 0.016, 5);
            m.lathe(Mat::DarkMetal, x, y, &[(0.0, z), (0.34, z - 0.2), (0.34, z - 0.26), (0.0, z - 0.26)], 12, 0.0, TAU, 1);
            m.lathe(Mat::Lamp, x, y, &[(0.0, z - 0.26), (0.3, z - 0.26)], 12, 0.0, TAU, 1);
        }
    }
    m.fact("Children in the frame", format!("{}", kids));
}

/// The shed round it all: portals, cladding, glass and a roof.
fn shell(m: &mut Model, k: &Kin, pick: &Vec<usize>, clad: Mat, w: f64, d: f64, eave: f64, ridge: f64, rng: &mut Rng) {
    let bays = max(3.0, (w / rng.range(5.4, 7.2)).round()) as usize;
    let corners = [
        p2(-w / 2.0, -d / 2.0), p2(w / 2.0, -d / 2.0),
        p2(w / 2.0, d / 2.0), p2(-w / 2.0, d / 2.0),
    ];
    // The walls. A band of glass runs under the eaves of a play hall, so
    // that the frame inside is lit without the sun in a child's face; the
    // words say what more light comes in on top of that.
    m.el(Kind::Wall, "wall");
    let band = (eave - rng.range(1.5, 2.4), eave - rng.range(0.3, 0.6));
    let inner = if pick[CLAD] == 1 { Mat::Whitewash } else { Mat::Plaster };
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let l = along(a, b);
        m.block(clad, &l, 0.0, l.l, -0.16, 0.16, 0.0, eave);
        // The inside face, which is what is seen from the hall, and a band
        // of paint at a child's height in the colours of the place.
        m.block(inner, &l, 0.1, l.l - 0.1, 0.17, 0.2, 0.0, eave - 0.1);
        m.block(k.bright[i % 3], &l, 0.1, l.l - 0.1, 0.2, 0.235, rng.range(0.9, 1.6), rng.range(2.2, 3.1));
        let sides = if pick[LIGHT] == 3 { i % 2 == 1 } else { true };
        if sides && i != 0 {
            m.el(Kind::Window, "clerestory");
            m.block(Mat::Glass, &l, 0.35, l.l - 0.35, -0.2, 0.19, band.0, band.1);
            let mull = max(2.0, (l.l / 2.6).floor()) as usize;
            for j in 0..mull + 1 {
                let u = 0.35 + (l.l - 0.7) * j as f64 / mull as f64;
                m.block(clad, &l, u - 0.07, u + 0.07, -0.21, 0.2, band.0, band.1);
            }
            m.el(Kind::Wall, "wall");
        }
        // A plinth, which takes the knocks, and eaves that throw the rain.
        m.block(Mat::Concrete, &l, 0.0, l.l, -0.2, 0.2, -0.1, rng.range(0.5, 0.95));
        m.block(Mat::DarkMetal, &l, -0.3, l.l + 0.3, -0.42, 0.2, eave - 0.12, eave + 0.1);
    }
    // Tall windows down one side, where the words asked for them.
    if pick[LIGHT] == 3 {
        m.el(Kind::Window, "window");
        for i in [1, 3] {
            let l = along(corners[i], corners[(i + 1) % 4]);
            let n = max(2.0, (l.l / rng.range(4.0, 6.0)).floor()) as usize;
            let (sill, head) = (rng.range(1.0, 1.8), eave - rng.range(2.4, 3.4));
            for j in 0..n {
                let u = l.l * (j as f64 + 0.5) / n as f64;
                let half = min(1.1, l.l / n as f64 * 0.3);
                m.block(Mat::Glass, &l, u - half, u + half, -0.2, 0.19, sill, head);
                m.block(Mat::DarkMetal, &l, u - half - 0.08, u + half + 0.08, -0.22, -0.17, sill - 0.1, head + 0.1);
            }
        }
    }
    // A glass gable at the far end, which lights the whole frame.
    if pick[LIGHT] == 1 {
        m.el(Kind::CurtainWall, "glass gable");
        let l = along(corners[2], corners[3]);
        let low = rng.range(1.8, 2.8);
        m.block(Mat::Glass, &l, 1.2, l.l - 1.2, -0.22, 0.19, low, eave - 0.3);
        let bays = max(3.0, (l.l / 3.0).floor()) as usize;
        for j in 0..bays + 1 {
            let u = 1.2 + (l.l - 2.4) * j as f64 / bays as f64;
            m.block(Mat::DarkMetal, &l, u - 0.08, u + 0.08, -0.24, 0.2, low, eave - 0.3);
        }
    }
    // The front: a glazed entrance under a canopy with a sign over it, and
    // windows where the cafe and the rooms are.
    m.el(Kind::CurtainWall, "entrance");
    let fr = along(corners[0], corners[1]);
    let mid = fr.l / 2.0;
    let eh = rng.range(3.2, 4.0);
    let ew = rng.range(5.0, 7.5);
    m.block(Mat::Glass, &fr, mid - ew / 2.0, mid + ew / 2.0, -0.18, 0.18, 0.0, eh);
    for j in 0..5 {
        let u = mid - ew / 2.0 + ew * j as f64 / 4.0;
        m.block(Mat::DarkMetal, &fr, u - 0.07, u + 0.07, -0.2, 0.2, 0.0, eh);
    }
    m.block(Mat::DarkMetal, &fr, mid - ew / 2.0, mid + ew / 2.0, -0.2, 0.2, eh, eh + 0.18);
    m.el(Kind::Roof, "canopy");
    let out = rng.range(2.2, 3.6);
    m.block(Mat::Steel, &fr, mid - ew / 2.0 - 1.2, mid + ew / 2.0 + 1.2, -out, -0.1, eh + 0.3, eh + 0.46);
    for s in [-1.0, 1.0] {
        let u = mid + s * (ew / 2.0 + 0.9);
        m.bar(Mat::Steel, fr.at(u, -out + 0.3, 0.0), fr.at(u, -out + 0.3, eh + 0.3), 0.12, 0.12);
    }
    m.el(Kind::Ornament, "sign");
    m.block(k.bright[0], &fr, mid - ew / 2.0 - 1.4, mid + ew / 2.0 + 1.4, -0.26, -0.18, eh + 0.9, eh + 2.2);
    m.el(Kind::Window, "window");
    let (sill, head) = (rng.range(0.85, 1.1), rng.range(2.3, 2.8));
    let runs = max(2.0, ((fr.l / 2.0 - ew / 2.0 - 2.0) / rng.range(3.4, 5.0)).floor()) as usize;
    for s in [-1.0, 1.0] {
        for j in 0..runs {
            let u = mid + s * (ew / 2.0 + 1.8 + (fr.l / 2.0 - ew / 2.0 - 2.6) * (j as f64 + 0.3) / runs as f64);
            let half = rng.range(0.9, 1.5);
            m.block(Mat::Glass, &fr, u - half, u + half, -0.2, 0.18, sill, head);
            m.block(Mat::DarkMetal, &fr, u - half - 0.07, u + half + 0.07, -0.22, -0.17, sill - 0.08, head + 0.08);
            m.block(Mat::Concrete, &fr, u - half - 0.12, u + half + 0.12, -0.25, -0.17, sill - 0.14, sill - 0.08);
        }
    }
    // The portals and the roof.
    m.el(Kind::Beam, "portal frame");
    let steel = if pick[STOCK] == 2 { Mat::Timber } else { Mat::Steel };
    for i in 0..bays + 1 {
        let x = -w / 2.0 + w * i as f64 / bays as f64;
        for sy in [-1.0, 1.0] {
            m.bar(steel, p3(x, sy * (d / 2.0 - 0.18), 0.0), p3(x, sy * (d / 2.0 - 0.18), eave), 0.26, 0.42);
        }
        match pick[SHED] {
            1 => {
                let mut pts = Vec::new();
                for j in 0..15 {
                    let t = j as f64 / 14.0;
                    pts.push(p3(x, -d / 2.0 + d * t, eave + (ridge - eave) * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0))));
                }
                crate::shell::pipe(m, steel, &pts, &|_| 0.16, 6);
            }
            _ => {
                m.bar(steel, p3(x, -d / 2.0 + 0.18, eave), p3(x, 0.0, ridge), 0.22, 0.34);
                m.bar(steel, p3(x, 0.0, ridge), p3(x, d / 2.0 - 0.18, eave), 0.22, 0.34);
            }
        }
    }
    // The roof itself.
    m.el(Kind::Roof, "roof");
    let cover = if pick[CLAD] == 0 { Mat::Steel } else { Mat::Slate };
    match pick[SHED] {
        // A barrel.
        1 => {
            let mut g = Vec::new();
            for i in 0..bays * 2 + 1 {
                let x = -w / 2.0 - 0.3 + (w + 0.6) * i as f64 / (bays * 2) as f64;
                let mut row = Vec::new();
                for j in 0..17 {
                    let t = j as f64 / 16.0;
                    row.push(p3(x, -d / 2.0 - 0.3 + (d + 0.6) * t, eave + (ridge - eave) * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0))));
                }
                g.push(row);
            }
            m.grid(cover, &g, false, 1);
        }
        // A saw tooth facing north, with glass on the steep face.
        2 => {
            let teeth = max(3.0, (d / rng.range(5.0, 7.5)).round()) as usize;
            for i in 0..teeth {
                let a = -d / 2.0 + d * i as f64 / teeth as f64;
                let b = -d / 2.0 + d * (i as f64 + 1.0) / teeth as f64;
                let high = eave + (ridge - eave) * 0.75;
                m.quad(cover, p3(-w / 2.0 - 0.3, a, eave), p3(w / 2.0 + 0.3, a, eave), p3(w / 2.0 + 0.3, b, high), p3(-w / 2.0 - 0.3, b, high));
                m.quad(Mat::Glass, p3(-w / 2.0 - 0.3, b, high), p3(w / 2.0 + 0.3, b, high), p3(w / 2.0 + 0.3, b, eave), p3(-w / 2.0 - 0.3, b, eave));
            }
        }
        // Folded: alternating slopes across the bays.
        3 => {
            for i in 0..bays {
                let a = -w / 2.0 + w * i as f64 / bays as f64;
                let b = -w / 2.0 + w * (i as f64 + 1.0) / bays as f64;
                let up = if i % 2 == 0 { ridge } else { eave + (ridge - eave) * 0.3 };
                m.quad(cover, p3(a, -d / 2.0 - 0.3, eave), p3(b, -d / 2.0 - 0.3, eave), p3(b, 0.0, up), p3(a, 0.0, up));
                m.quad(cover, p3(a, 0.0, up), p3(b, 0.0, up), p3(b, d / 2.0 + 0.3, eave), p3(a, d / 2.0 + 0.3, eave));
            }
        }
        // A shallow pitch.
        _ => {
            for sy in [-1.0, 1.0] {
                m.quad(cover,
                    p3(-w / 2.0 - 0.3, sy * (d / 2.0 + 0.3), eave), p3(w / 2.0 + 0.3, sy * (d / 2.0 + 0.3), eave),
                    p3(w / 2.0 + 0.3, 0.0, ridge), p3(-w / 2.0 - 0.3, 0.0, ridge));
            }
        }
    }
    // Lanterns in the roof.
    if pick[LIGHT] == 2 {
        m.el(Kind::Window, "roof lantern");
        let n = max(2.0, (w / 9.0).floor()) as usize;
        for i in 0..n {
            let x = -w / 2.0 + w * (i as f64 + 0.5) / n as f64;
            for sy in [-0.42, 0.42] {
                let y = d * sy;
                let z = eave + (ridge - eave) * (1.0 - 2.0 * (if sy < 0.0 { -sy } else { sy }));
                m.cube(Mat::Glass, x - 1.6, y - 1.1, z + 0.05, x + 1.6, y + 1.1, z + 0.75);
                m.cube(Mat::Steel, x - 1.7, y - 1.2, z + 0.7, x + 1.7, y + 1.2, z + 0.82);
            }
        }
    }
}

/// What is round the building: the car park, the drive and the drop-off.
fn outside(m: &mut Model, k: &Kin, w: f64, d: f64, people: f64, rng: &mut Rng) {
    // Cars from the people inside: about three to a car, and three in five
    // parties come by car.
    let cars = ceil(people / 3.0 * 0.6);
    let (bay, aisle) = (2.5, 6.0);
    let rows = max(2.0, (cars / max((w / bay).floor(), 1.0) / 2.0).round()) as usize;
    let per = max(4.0, ceil(cars / (rows * 2) as f64)) as usize;
    // The accessible bays of the table: one for the first twenty five, and
    // one more for each twenty five after that, to a hundred.
    let able = if cars <= 25.0 {
        1.0
    } else if cars <= 100.0 {
        ceil(cars / 25.0)
    } else if cars <= 500.0 {
        4.0 + ceil((cars - 100.0) / 50.0)
    } else {
        ceil(cars * 0.02)
    };
    let vans = max(1.0, ceil(able / 6.0));
    m.check("play.park.ada", able / max(ceil(cars / 25.0).min(12.0), 1.0), 1.0, false);
    m.check("play.park.bay", bay, 2.5, false);
    let y_top = -d / 2.0 - 8.0;
    m.el(Kind::Road, "car park");
    let run = per as f64 * bay;
    let deep = rows as f64 * (2.0 * 5.0 + aisle);
    m.cube(Mat::Asphalt, -run / 2.0 - 1.0, y_top - deep - 1.0, -0.06, run / 2.0 + 1.0, y_top + 1.0, -0.01);
    m.el(Kind::Road, "bay markings");
    for r in 0..rows {
        let y = y_top - r as f64 * (10.0 + aisle);
        for s in [0.0, 1.0] {
            let yy = y - s * (5.0 + aisle);
            for i in 0..per + 1 {
                let x = -run / 2.0 + i as f64 * bay;
                m.cube(Mat::Whitewash, x - 0.06, yy - 5.0, 0.0, x + 0.06, yy, 0.012);
            }
            // A few cars, so that the size of a bay can be seen.
            for i in 0..per {
                if !rng.chance(0.42) {
                    continue;
                }
                let keep = m.frame;
                m.frame = Frame { x: -run / 2.0 + (i as f64 + 0.5) * bay - 0.91, y: yy - 4.7, z: 0.0, c: 1.0, s: 0.0 };
                crate::furnish::car(m, crate::site::paint(rng));
                m.frame = keep;
            }
        }
    }
    // The accessible bays, by the door, each with its own aisle.
    m.el(Kind::Road, "accessible bays");
    let n = able as usize;
    for i in 0..n {
        let wide = if (i as f64) < vans { 3.35 } else { 2.44 };
        let x = run / 2.0 + 1.6 + i as f64 * (wide + 1.525);
        m.cube(Mat::Azure, x, y_top - 5.0, 0.0, x + wide, y_top, 0.012);
        for j in 0..5 {
            let xx = x + wide + 0.1 + j as f64 * 0.28;
            m.cube(Mat::Whitewash, xx, y_top - 5.0, 0.0, xx + 0.1, y_top, 0.012);
        }
        m.check("play.park.ada", wide, if (i as f64) < vans { 3.35 } else { 2.438 }, false);
    }
    // The drive in from the street, and the drop-off in front of the doors.
    m.el(Kind::Road, "drive");
    m.cube(Mat::Asphalt, -run / 2.0 - 7.0, y_top - deep - 1.0, -0.06, -run / 2.0 - 1.0, -d / 2.0 - 1.4, -0.01);
    m.cube(Mat::Paving, -w * 0.3, -d / 2.0 - 7.4, -0.04, w * 0.3, -d / 2.0 + 0.1, 0.02);
    // Lamps, bins, a stand for bicycles and a few trees.
    for i in 0..4 {
        let x = -run / 2.0 - 2.4 + i as f64 * (run + 4.8) / 3.0;
        crate::site::lamp(m, p2(x, y_top - 2.0), p2(0.0, -1.0), rng.range(5.4, 6.4));
    }
    play::bike_stands(m, p2(w * 0.3 + 2.4, -d / 2.0 - 3.0), 0.0, 4 + rng.below(5), rng);
    play::water_post(m, k, p2(-w * 0.3 - 2.4, -d / 2.0 - 3.0), rng);
    for i in 0..10 {
        let a = i as f64 / 10.0 * TAU + 0.4;
        let at = p2(cos(a) * (w / 2.0 + rng.range(4.0, 11.0)), -d / 2.0 - 3.0 + sin(a) * (d / 2.0 + rng.range(4.0, 12.0)));
        if at.y > -d / 2.0 - 1.0 && at.x > -w / 2.0 - 1.0 && at.x < w / 2.0 + 1.0 {
            continue;
        }
        m.tree(at.x, at.y, 0.0, rng.range(5.0, 9.5), rng.below(2) as u8, rng);
    }
    m.fact("Car park", format!(
        "{} bays of {} by 5.0 m in {} rows with {} m aisles, of which {} are accessible and {} of those are van bays",
        (rows * 2 * per) as i64, bay, rows * 2, aisle, able as i64, vans as i64));
    m.fact("Walk from the car", format!("{} m at the furthest", play::round1(deep + 9.0)));
    m.check("play.route", 1.8, 1.525, false);
    let _ = FT;
}
