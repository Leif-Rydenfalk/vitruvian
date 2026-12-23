//! Merging the insides of rooms: the looks of two to four traditions in one
//! room. Every look is a book of wishes about the same few things, the walls,
//! the ceiling, the floor, the timber, the metal, the cloth and the way a
//! piece of furniture stands and is carved. Two books can be merged in two
//! ways. `settle` gives each of those things one answer, so the whole room
//! speaks one new language. `fill` keeps the shell of the first book and
//! furnishes it from the second, as when a new home is put in an old hall.

use crate::chamber::LOOKS;
use crate::decor::{scheme, Scheme};
use crate::furnish::*;
use crate::math::*;
use crate::model::Verdict;

pub const WAYS: [(&str, &str, &str); 2] = [
    ("settle", "Every finish is settled once", "one answer for the walls, one for the timber, one for the carving"),
    ("fill", "The shell of one, the furniture of the other", "the first keeps the room, the second what stands in it"),
];

/// The looks in the order of the words in `LOOKS`.
pub const ORDER: [Look; 17] = [
    Look::Gothic, Look::Medieval, Look::Renaissance, Look::Baroque, Look::Victorian, Look::Deco, Look::MidCentury, Look::Minimal,
    Look::Japanese, Look::Nordic, Look::Industrial, Look::Villa, Look::HighTech, Look::Modern, Look::Classic, Look::Roman, Look::Chinese,
];

fn called(l: Look) -> String {
    let i = ORDER.iter().position(|x| *x == l).unwrap_or(0);
    LOOKS[i].1.to_string()
}

/// Reads `as-gothic*2,as-hightech*1`. With fewer than two known looks, the
/// rest are drawn.
pub fn read(text: &str, rng: &mut Rng) -> Vec<(Look, f64)> {
    let mut out: Vec<(Look, f64)> = Vec::new();
    for one in text.split(',') {
        let mut it = one.trim().split('*');
        let id = it.next().unwrap_or("");
        let w = limit(it.next().unwrap_or("1").parse::<f64>().unwrap_or(1.0), 0.05, 20.0);
        if let Some(i) = LOOKS.iter().position(|l| l.0 == id) {
            if out.len() < 4 && !out.iter().any(|o| o.0 == ORDER[i]) {
                out.push((ORDER[i], w));
            }
        }
    }
    while out.len() < 2 {
        let l = ORDER[rng.below(ORDER.len())];
        if !out.iter().any(|o| o.0 == l) {
            out.push((l, 1.0));
        }
    }
    out
}

/// Which book has its way with one thing: a draw, weighed by how much each
/// book counts.
fn who(mates: &[(Look, f64)], rng: &mut Rng) -> usize {
    let mut all = 0.0;
    for b in mates.iter() {
        all += b.1;
    }
    let mut at = rng.range(0.0, all);
    for (i, b) in mates.iter().enumerate() {
        at -= b.1;
        if at <= 0.0 {
            return i;
        }
    }
    mates.len() - 1
}

fn percent(x: f64) -> String {
    format!("{} %", (x * 100.0).round())
}

/// The finishes of the shell, the feel of the furniture, the finishes that go
/// with the furniture, and how every rule came out.
pub fn settle(room: &Room, name: &str, area: f64, rng: &mut Rng) -> (Scheme, Feel, Scheme, Vec<Verdict>) {
    let b = &room.mates;
    let mut shells: Vec<Scheme> = Vec::new();
    let mut feels: Vec<Feel> = Vec::new();
    for (look, _) in b.iter() {
        shells.push(scheme(*look, name, area, room.h, room.wealth, rng));
        feels.push(feel(*look));
    }
    let mut out: Vec<Verdict> = Vec::new();
    let mut note = |rule: &str, same: bool, mean: bool, asks: Vec<String>, why: &str, result: String| {
        let mut sides = Vec::new();
        for (i, a) in asks.iter().enumerate() {
            sides.push((called(b[i].0), a.clone(), why.to_string()));
        }
        out.push(Verdict {
            rule: rule.to_string(),
            kind: if same { "agree" } else if mean { "meet" } else { "move" },
            sides,
            built: result.clone(),
            result,
        });
    };
    if room.fill {
        // The last book furnishes; the first keeps the room.
        let n = b.len() - 1;
        let whose = |i: usize| format!("as {} has it", called(b[i].0));
        let own = |what: &str| b.iter().map(|l| format!("{} {}", called(l.0), what)).collect::<Vec<_>>();
        note("Walls, ceiling and floor", false, false, own("shell"), "the room itself", whose(0));
        note("Furniture and its timber", false, false, own("furniture"), "what stands in it", whose(n));
        note("Lamps, hangings and pictures", false, false, own("fittings"), "what hangs in it", whose(n));
        let inner = shells.remove(n);
        let shell = shells.remove(0);
        return (shell, feels[n], inner, out);
    }
    let walls = who(b, rng);
    let ceiling = who(b, rng);
    let floor = who(b, rng);
    let timber = who(b, rng);
    let metal = who(b, rng);
    let cloth = who(b, rng);
    let legs = who(b, rng);
    let hang = who(b, rng);
    let mut s = shells[walls].clone();
    s.ceiling = shells[ceiling].ceiling;
    s.cornice = shells[ceiling].cornice;
    s.floorwork = shells[floor].floorwork;
    s.stone = shells[floor].stone;
    s.wood = shells[timber].wood;
    s.metal = shells[metal].metal;
    s.cloth = shells[cloth].cloth;
    s.accent = shells[cloth].accent;
    let mut f = feels[legs];
    f.wood = feels[timber].wood;
    f.dark = feels[timber].dark;
    f.metal = feels[metal].metal;
    f.stone = feels[floor].stone;
    f.seat = feels[cloth].seat;
    f.cloth = feels[cloth].cloth;
    f.accent = feels[cloth].accent;
    // What has a size meets in between: how much is carved, how deep a seat is.
    let (mut all, mut carved, mut plump) = (0.0, 0.0, 0.0);
    for (i, l) in b.iter().enumerate() {
        all += l.1;
        carved += feels[i].carved * l.1;
        plump += feels[i].plump * l.1;
    }
    f.carved = carved / all;
    f.plump = plump / all;
    let mats = |pick: &dyn Fn(usize) -> String| (0..b.len()).map(|i| pick(i)).collect::<Vec<_>>();
    let same = |v: &Vec<String>| v.iter().all(|x| *x == v[0]);
    let a = mats(&|i| format!("{:?}", shells[i].wall).to_lowercase());
    let r = a[walls].clone();
    note("What the walls are made of", same(&a), false, a, "the material it is known by", r);
    let a = mats(&|i| ["flat", "beamed", "coffered", "vaulted", "painted", "slatted", "trayed"][shells[i].ceiling as usize % 7].to_string());
    let r = a[ceiling].clone();
    note("Ceiling", same(&a), false, a, "how the room is closed above", r);
    let a = mats(&|i| ["plain", "herringbone", "chevron", "flagstones", "chequer", "medallion", "boards"][shells[i].floorwork as usize % 7].to_string());
    let r = a[floor].clone();
    note("Pattern of the floor", same(&a), false, a, "how the floor was laid", r);
    let a = mats(&|i| format!("{:?}", feels[i].wood).to_lowercase());
    let r = a[timber].clone();
    note("Timber", same(&a), false, a, "the wood at hand", r);
    let a = mats(&|i| format!("{:?}", feels[i].metal).to_lowercase());
    let r = a[metal].clone();
    note("Metal", same(&a), false, a, "handles, lamps and frames", r);
    let a = mats(&|i| format!("{:?}", feels[i].seat).to_lowercase());
    let r = a[cloth].clone();
    note("What seats are covered in", same(&a), false, a, "touch", r);
    let a = mats(&|i| ["square", "turned", "cabriole", "steel tube", "a plinth", "trestle", "splayed", "hairpin"][feels[i].leg as usize % 8].to_string());
    let r = a[legs].clone();
    note("How furniture stands", same(&a), false, a, "the leg gives a piece away", r);
    let a = mats(&|i| percent(feels[i].carved));
    note("How much is carved", same(&a), true, a, "hours at the bench", percent(f.carved));
    let a = mats(&|i| percent(feels[i].plump));
    note("How deep a seat is", same(&a), true, a, "how one sits", percent(f.plump));
    let mut inner = s.clone();
    inner.look = shells[hang].look;
    (s, f, inner, out)
}
