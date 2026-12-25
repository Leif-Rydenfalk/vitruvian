//! Rules of the person who asks, stacked with the rules of architecture:
//! `rules=height<120,rooms=40..60,daylight>0.12,share.glass<0.4,room.library>1`.
//! Each term names a measure of the finished building and a bound, which may
//! be a number or another measure. The engine builds, measures, and searches
//! the variations until all terms and all built-in rules hold, or until its
//! budget is spent; then it returns the nearest one and says what it missed.

use crate::math::*;
use crate::model::*;

/// Measures by name, what they mean and their unit. A name that ends in a dot
/// takes a word, such as `share.glass` or `room.library`.
pub const MEASURES: &[(&str, &str, &str)] = &[
    ("height", "Highest point", "m"),
    ("storeys", "Storeys with a plan", ""),
    ("slides", "Water slides", ""),
    ("rooms", "Rooms and passages", ""),
    ("area", "Net floor area", "m2"),
    ("footprint", "Net area of the ground floor", "m2"),
    ("people", "People that it holds, by occupant load", ""),
    ("exits", "Ways out on the ground floor and exit stairs", ""),
    ("travel", "Longest way to an exit", "m"),
    ("daylight", "Least window area by floor area in a living room or bedroom", ""),
    ("width", "Width from west to east", "m"),
    ("depth", "Depth from south to north", "m"),
    ("slender", "Height by the shorter side", ""),
    ("ceiling", "Lowest room", "m"),
    ("lot", "Land around it", "m2"),
    ("ratio", "Net floor area by land", ""),
    ("triangles", "Detail of the model", ""),
    ("share.", "Share of a material on all built surfaces, such as share.glass", ""),
    ("room.", "Number of rooms with a name, such as room.library", ""),
    ("space.", "Floor area of rooms with a name, such as space.kitchen", "m2"),
    ("count.", "Number of parts with a name, such as count.pool", ""),
];

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Most,
    Least,
    About,
}

struct Term {
    text: String,
    left: String,
    sign: Sign,
    by: f64,
    /// Another measure that scales the bound, or empty.
    right: String,
}

/// Reads the terms. What cannot be read is returned apart, never dropped in
/// silence.
fn read(text: &str) -> (Vec<Term>, Vec<String>) {
    let (mut out, mut bad) = (Vec::new(), Vec::new());
    for part in text.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let mut cut = 0;
        for (i, c) in part.char_indices() {
            if c == '<' || c == '>' || c == '=' {
                cut = i;
                break;
            }
        }
        if cut == 0 {
            bad.push(part.to_string());
            continue;
        }
        let left = part[..cut].trim().to_string();
        let sign = match &part[cut..cut + 1] {
            "<" => Sign::Most,
            ">" => Sign::Least,
            _ => Sign::About,
        };
        let rest = part[cut + 1..].trim();
        let rest = if rest.starts_with('=') { rest[1..].trim() } else { rest };
        let mut add = |sign: Sign, s: &str| {
            let s = s.trim();
            if let Ok(n) = s.parse::<f64>() {
                out.push(Term { text: part.to_string(), left: left.clone(), sign, by: n, right: String::new() });
                return true;
            }
            let mut it = s.splitn(2, '*');
            let (a, b) = (it.next().unwrap_or("").trim(), it.next().unwrap_or("").trim());
            let (n, name) = if b.is_empty() { (1.0, a) } else { (a.parse::<f64>().unwrap_or(-1.0), b) };
            if n > 0.0 && known(name) {
                out.push(Term { text: part.to_string(), left: left.clone(), sign, by: n, right: name.to_string() });
                return true;
            }
            false
        };
        let ok = if let Some(i) = rest.find("..") {
            add(Sign::Least, &rest[..i]) && add(Sign::Most, &rest[i + 2..])
        } else {
            add(sign, rest)
        };
        if !ok || !known(&left) {
            bad.push(part.to_string());
        }
    }
    let mut good = Vec::new();
    for t in out {
        if !bad.contains(&t.text) {
            good.push(t);
        }
    }
    (good, bad)
}

fn known(name: &str) -> bool {
    MEASURES.iter().any(|m| m.0 == name || (m.0.ends_with('.') && name.starts_with(m.0) && name.len() > m.0.len()))
        || crate::rules::RULES.iter().any(|r| r.id == name)
}

fn built(k: Kind) -> bool {
    k != Kind::Terrain && k != Kind::Tree && k != Kind::Road && k != Kind::Furniture
}

/// The value of a measure in a finished model, or nothing if it has none.
pub fn measure(m: &Model, name: &str) -> Option<f64> {
    let worst = |id: &str| {
        for c in m.checks.iter() {
            if c.rule == id {
                return Some(c.worst);
            }
        }
        None
    };
    let ground = |m: &Model| {
        let mut a = 0.0;
        for s in m.spaces.iter() {
            if s.storey == 0 {
                a += s.area;
            }
        }
        a
    };
    let area = |m: &Model| {
        let mut a = 0.0;
        for s in m.spaces.iter() {
            a += s.area;
        }
        a
    };
    let land = m.lot.map(|l| (l[2] - l[0]) * (l[3] - l[1]));
    let side = |i: usize| m.focus.map(|f| f[i + 3] - f[i]);
    let rooms = !m.spaces.is_empty();
    match name {
        "height" => Some(m.top),
        "slides" => Some(m.elems.iter().filter(|e| e.name == "start light").count() as f64),
        "storeys" => if m.storeys.is_empty() { None } else { Some(m.storeys.len() as f64) },
        "rooms" => if rooms { Some(m.spaces.len() as f64) } else { None },
        "area" => if rooms { Some(area(m)) } else { None },
        "footprint" => if rooms { Some(ground(m)) } else { None },
        "people" => {
            let mut n = 0.0;
            for s in m.spaces.iter() {
                if s.load > 0.0 {
                    n += ceil(s.area / s.load);
                }
            }
            if rooms { Some(n) } else { None }
        }
        "exits" => {
            let mut n = 0.0;
            for s in m.spaces.iter() {
                if s.exit && s.storey == 0 {
                    n += 1.0;
                }
            }
            for d in m.doors.iter() {
                if d.b == OUTSIDE && m.spaces[d.a].storey == 0 {
                    n += 1.0;
                }
            }
            if rooms { Some(n) } else { None }
        }
        "travel" => worst("exit.travel").or(worst("exit.travel.business")),
        "daylight" => worst("room.glazing"),
        "ceiling" => worst("room.height"),
        "width" => side(0),
        "depth" => side(1),
        "slender" => match (side(0), side(1)) {
            (Some(a), Some(b)) => Some(m.top / max(1.0, min(a, b))),
            _ => None,
        },
        "lot" => land,
        "ratio" => if rooms { land.map(|l| area(m) / l) } else { None },
        "triangles" => Some(m.triangles() as f64),
        _ => {
            if let Some(word) = name.strip_prefix("share.") {
                let word = word.replace('-', " ");
                let (mut one, mut all) = (0.0, 0.0);
                for e in m.elems.iter() {
                    if !built(e.kind) {
                        continue;
                    }
                    for r in e.ranges.iter() {
                        let p = &m.bufs[r.mat].pos;
                        let mut a = 0.0;
                        for t in 0..r.count / 3 {
                            let q = |k: usize| {
                                let i = (r.start + t * 3 + k) * 3;
                                p3(p[i] as f64, p[i + 1] as f64, p[i + 2] as f64)
                            };
                            a += len(cross(sub(q(1), q(0)), sub(q(2), q(0)))) / 2.0;
                        }
                        all += a;
                        if MATS[r.mat].1.contains(word.as_str()) {
                            one += a;
                        }
                    }
                }
                return if all > 0.0 { Some(one / all) } else { None };
            }
            if let Some(word) = name.strip_prefix("room.") {
                let word = word.replace('-', " ");
                let mut n = 0.0;
                for s in m.spaces.iter() {
                    if s.name.contains(word.as_str()) {
                        n += 1.0;
                    }
                }
                return Some(n);
            }
            if let Some(word) = name.strip_prefix("space.") {
                let word = word.replace('-', " ");
                let mut n = 0.0;
                for s in m.spaces.iter() {
                    if s.name.contains(word.as_str()) {
                        n += s.area;
                    }
                }
                return Some(n);
            }
            if let Some(word) = name.strip_prefix("count.") {
                let word = word.replace('-', " ");
                let mut n = 0.0;
                for e in m.elems.iter() {
                    if e.name.contains(word.as_str()) {
                        n += 1.0;
                    }
                }
                return Some(n);
            }
            worst(name)
        }
    }
}

/// How far a model is from the terms: 0 when all of them hold.
fn judge(m: &mut Model, terms: &Vec<Term>) -> f64 {
    let mut miss = 0.0;
    let mut asked = Vec::new();
    for t in terms.iter() {
        let value = measure(m, &t.left);
        let bound = if t.right.is_empty() { Some(t.by) } else { measure(m, &t.right).map(|r| r * t.by) };
        let (mut ok, mut off) = (false, 3.0);
        if let (Some(v), Some(b)) = (value, bound) {
            let scale = max(0.05, if b < 0.0 { -b } else { b });
            off = match t.sign {
                Sign::Most => (v - b) / scale,
                Sign::Least => (b - v) / scale,
                Sign::About => (if v > b { v - b } else { b - v }) / scale - 0.05,
            };
            ok = off <= 1.0e-6;
        }
        if !ok {
            // Many small misses are worse than one of the same sum.
            miss += 0.2 + min(off, 3.0);
        }
        asked.push(Asked { text: t.text.clone(), measure: t.left.clone(), sign: match t.sign { Sign::Most => "at most", Sign::Least => "at least", Sign::About => "about" }, value, bound, ok });
    }
    for c in m.checks.iter() {
        if c.failed > 0 {
            miss += 5.0;
        }
    }
    m.asked = asked;
    miss
}

/// What the search may change: the seed always, the sizes only if the person
/// left them open.
#[derive(Clone, Copy)]
pub struct Try {
    pub seed: u64,
    pub floors: i32,
    pub width: i32,
}

/// Searches for a building that keeps all rules. `make` builds one try.
pub fn solve(text: &str, first: Try, floors: Option<(i32, i32)>, width: Option<(i32, i32)>, make: &dyn Fn(Try) -> Option<Model>) -> Option<Model> {
    let (terms, bad) = read(text);
    let mut best = make(first)?;
    let mut miss = judge(&mut best, &terms);
    let mut at = first;
    let mut spent = best.triangles();
    let mut tries = 1;
    let fit = |v: f64, r: (i32, i32)| limit(v + 0.5, r.0 as f64, r.1 as f64) as i32;
    while miss > 0.0 && tries < 48 && spent < 24_000_000 {
        // The miss that counts most says what to change.
        let mut pull = 1.0;
        let mut tall = false;
        let mut most = 0.0;
        for a in best.asked.iter() {
            if let (false, Some(v), Some(b)) = (a.ok, a.value, a.bound) {
                let k = if v > 0.0 && b > 0.0 { limit(b / v, 0.3, 3.0) } else { 1.0 };
                let off = if k > 1.0 { k } else { 1.0 / k };
                let sized = ["height", "storeys", "rooms", "area", "footprint", "people", "width", "depth", "slender", "ratio", "lot", "travel"].contains(&a.measure.as_str());
                if sized && off > most {
                    most = off;
                    pull = k;
                    tall = ["height", "storeys", "slender"].contains(&a.measure.as_str());
                }
            }
        }
        let mut next = at;
        let turn = tries % 4;
        if most > 0.0 && turn != 0 {
            // Steps overshoot a little, then settle.
            let k = if turn == 3 { root(pull) } else if pull > 1.0 { pull * 1.04 } else { pull * 0.96 };
            let up = floors.is_some() && (tall || turn == 1 || width.is_none());
            if let (true, Some(r)) = (up, floors) {
                next.floors = fit(at.floors as f64 * k, r);
            } else if let Some(r) = width {
                next.width = fit(at.width as f64 * k, r);
            }
        }
        if next.floors == at.floors && next.width == at.width {
            next.seed = first.seed + tries as u64 * 7919;
        }
        tries += 1;
        if let Some(mut m) = make(next) {
            spent += m.triangles();
            let s = judge(&mut m, &terms);
            if s < miss {
                miss = s;
                best = m;
                at = next;
            }
        }
    }
    for b in bad.iter() {
        best.asked.push(Asked { text: b.clone(), measure: String::new(), sign: "not understood", value: None, bound: None, ok: false });
    }
    let mut met = 0;
    for a in best.asked.iter() {
        if a.ok {
            met += 1;
        }
    }
    let of = best.asked.len();
    best.fact("Rules asked for", format!("{} of {} met after {} designs", met, of, tries));
    if at.seed != first.seed || at.floors != first.floors || at.width != first.width {
        best.fact("Found at", format!("seed {}, sizes {} and {}", at.seed, at.floors, at.width));
    }
    Some(best)
}
