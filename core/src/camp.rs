//! Settlements that grow one building at a time, from a ring of huts round a
//! fire to a town with streets. Every building looks for its own place: homes
//! near the middle, smoke away from homes, mines at the foot of a hill,
//! harbours where the land ends, guards at the edge. What stands never moves
//! when another is added, so a game can ask again after each new building.
//!
//! `parts=campfire,shelter*4,farm` lists the buildings in the order in which
//! they come. `land:N:SIZE:cells` in the moves describes the ground: N by N
//! cells of SIZE metres round the middle, one letter each, from the south
//! west: `.` flat, `^` steep, `~` water.

use crate::assembly::*;
use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;
use crate::works;

const PLANS: &[Move] = &[("round-fire", "Ring round a fire", 0), ("winding", "Winding lanes", 0), ("streets", "Straight streets", 0)];
const AGES: &[Move] = &[
    ("age-fire", "Fire and stone", 0), ("age-bronze", "Bronze", 0), ("age-iron", "Iron", 0), ("age-mills", "Wind and water mills", 0), ("age-steam", "Steam", 0),
    ("age-electric", "Electricity", 0), ("age-atom", "Atoms and rockets", 0), ("age-stars", "Fusion and the stars", 0),
];
const EDGES: &[Move] = &[("open-edge", "Open", 0), ("walled", "Wall and towers", 0)];

pub const GRAMMAR: Grammar = Grammar { id: "settlement", name: "Settlement", families: &[("Plan", PLANS), ("Age", AGES), ("Edge", EDGES)] };

/// What each age builds, in order, and then again.
const LISTS: [&str; 8] = [
    "campfire,shelter,shelter,woodcamp,shelter,fibrecamp,shelter,store,farm,shelter,quarry,shelter,farm,shelter",
    "campfire,shelter,shelter,farm,house,store,claypit,kiln,house,mine,furnace,house,charcoal,scribe,house,farm,foundry,dock",
    "campfire,house,house,farm,store,house,bloomery,house,tower,mine,house,glassworks,charcoal,farm,house,dock,scribe,ballista",
    "campfire,house,house,watermill,windmill,house,farm,house,papermill,school,house,lookout,house,dock,castle,farm,cannon,house",
    "school,house,house,steam,house,factory,house,coalmine,blast,house,rail,house,workshop,dock,farm,house,artillery",
    "school,house,house,factory,generator,house,steelworks,house,oilwell,refinery,house,rail,smelter,house,plastics,dock,farm",
    "lab,house,house,factory,radar,house,reactor,house,computer,uranium,house,launchpad,house,missile,dock,refinery,house",
    "lab,house,house,solar,computer,house,robotworks,turbine,house,chipfab,fusion,house,launchpad,station,house,drone,printer,dock",
];

/// Where a kind of building wants to be: metres from the middle, and its part
/// in the settlement.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Heart,
    Home,
    Work,
    Smoke,
    Field,
    Guard,
    Shore,
    Wall,
    Hill,
    Far,
}

fn nature(kind: &str) -> (f64, Part) {
    match kind {
        "campfire" => (0.0, Part::Heart),
        "shelter" | "house" => (10.0, Part::Home),
        "store" | "scribe" | "school" | "lab" => (15.0, Part::Home),
        "farm" | "solar" => (38.0, Part::Field),
        "woodcamp" | "fibrecamp" | "papermill" | "workshop" | "drone" | "windmill" | "computer" | "battery" => (28.0, Part::Work),
        "quarry" | "mine" | "coalmine" | "uranium" | "claypit" => (46.0, Part::Hill),
        "dock" => (0.0, Part::Shore),
        "wall" => (0.0, Part::Wall),
        "tower" | "ballista" | "cannon" | "artillery" | "mg" | "missile" | "radar" | "shield" | "lookout" => (52.0, Part::Guard),
        "castle" | "factory" | "robotworks" | "chipfab" | "printer" | "station" | "androids" => (44.0, Part::Work),
        "reactor" | "launchpad" | "rocketlab" | "nuke" | "powdermill" | "fusion" | "elevator" | "swarm" | "ringcity" | "asteroid" | "turbine" | "oilwell" => (78.0, Part::Far),
        _ => (42.0, Part::Smoke),
    }
}

/// Ground that a building covers: the middle, half its sides, and its turn.
#[derive(Clone)]
struct Lot {
    at: V2,
    hx: f64,
    hy: f64,
    turn: f64,
    part: Part,
    kind: String,
}

impl Lot {
    fn corner(&self, i: f64, j: f64) -> V2 {
        let (c, s) = (cos(self.turn), sin(self.turn));
        p2(self.at.x + c * i * self.hx - s * j * self.hy, self.at.y + s * i * self.hx + c * j * self.hy)
    }
    /// The gap to a point, or a negative number inside.
    fn gap(&self, p: V2) -> f64 {
        let (c, s) = (cos(self.turn), sin(self.turn));
        let (x, y) = (p.x - self.at.x, p.y - self.at.y);
        let (u, v) = (c * x + s * y, c * y - s * x);
        max((if u < 0.0 { -u } else { u }) - self.hx, (if v < 0.0 { -v } else { v }) - self.hy)
    }
    /// The widest strip that fits between two lots, or a negative number.
    fn between(&self, o: &Lot) -> f64 {
        let mut best = -1.0e9;
        for (a, b) in [(self, o), (o, self)] {
            let (c, s) = (cos(a.turn), sin(a.turn));
            for (x, y, half) in [(c, s, a.hx), (-s, c, a.hy)] {
                let mid = a.at.x * x + a.at.y * y;
                let (mut lo, mut hi) = (1.0e9, -1.0e9);
                for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let q = b.corner(i, j);
                    let t = q.x * x + q.y * y - mid;
                    lo = min(lo, t);
                    hi = max(hi, t);
                }
                best = max(best, max(lo - half, -half - hi));
            }
        }
        best
    }
}

const FLAT: u8 = 0;
const STEEP: u8 = 1;
const WET: u8 = 2;

struct Land {
    n: usize,
    size: f64,
    cells: Vec<u8>,
    seed: u64,
}

impl Land {
    fn read(text: &str, seed: u64) -> Land {
        let mut l = Land { n: 0, size: 1.0, cells: Vec::new(), seed };
        for w in text.split(',') {
            if w.trim().starts_with("land:") {
                let mut it = w.trim()[5..].split(':');
                let n = it.next().unwrap_or("").parse::<usize>().unwrap_or(0);
                let size = it.next().unwrap_or("").parse::<f64>().unwrap_or(0.0);
                let cells: Vec<u8> = it.next().unwrap_or("").bytes().map(|c| if c == b'~' { WET } else if c == b'^' { STEEP } else { FLAT }).collect();
                if n > 1 && n <= 256 && size > 0.1 && cells.len() == n * n {
                    l = Land { n, size, cells, seed };
                }
            }
        }
        l
    }
    /// The coast of a place that nobody described.
    fn coast(&self, x: f64) -> f64 {
        -58.0 + 14.0 * (noise(x / 34.0 + 50.0, 3.0, self.seed) - 0.5)
    }
    fn at(&self, p: V2) -> u8 {
        if self.n == 0 {
            return if p.y < self.coast(p.x) { WET } else { FLAT };
        }
        let half = self.n as f64 * self.size / 2.0;
        let (i, j) = (((p.x + half) / self.size).floor(), ((p.y + half) / self.size).floor());
        if i < 0.0 || j < 0.0 || i >= self.n as f64 || j >= self.n as f64 {
            return STEEP;
        }
        self.cells[j as usize * self.n + i as usize]
    }
    fn holds(&self, l: &Lot) -> bool {
        for i in [-1.0, 0.0, 1.0] {
            for j in [-1.0, 0.0, 1.0] {
                if self.at(l.corner(i, j)) != FLAT {
                    return false;
                }
            }
        }
        true
    }
    /// Steep ground close by.
    fn hill(&self, p: V2, r: f64) -> bool {
        (0..8).any(|k| self.at(p2(p.x + r * cos(k as f64 * PI / 4.0), p.y + r * sin(k as f64 * PI / 4.0))) == STEEP)
    }
}

struct Town<'a> {
    land: &'a Land,
    lots: Vec<Lot>,
    /// Lanes laid out from the start, and how far each is in use.
    lanes: Vec<(Vec<V2>, usize)>,
    paths: Vec<Vec<V2>>,
    lane: f64,
}

/// Points every metre along a line.
fn steps(line: &Vec<V2>) -> Vec<V2> {
    let mut out = Vec::new();
    for i in 1..line.len() {
        let (a, b) = (line[i - 1], line[i]);
        let n = max(1.0, ceil(dist2(a, b))) as usize;
        for k in 0..n {
            let t = k as f64 / n as f64;
            out.push(p2(lerp(a.x, b.x, t), lerp(a.y, b.y, t)));
        }
    }
    if let Some(p) = line.last() {
        out.push(*p);
    }
    out
}

const PATH: f64 = 1.3;

impl<'a> Town<'a> {
    fn lay(land: &'a Land, plan: usize, rng: &mut Rng) -> Town<'a> {
        let mut lanes = Vec::new();
        let long = 112.0;
        if plan == 1 {
            let n = 3 + rng.below(2);
            let from = rng.range(0.0, TAU);
            for i in 0..n {
                let mut a = from + (i as f64 + rng.range(-0.18, 0.18)) / n as f64 * TAU;
                let mut p = p2(6.0 * cos(a), 6.0 * sin(a));
                let mut line = vec![p];
                let mut r = 6.0;
                while r < long {
                    // A path leans away from what is hard to cross.
                    let mut best = (1.0e9, a);
                    for k in 0..7 {
                        let b = a + (k as f64 - 3.0) * 0.16 + rng.range(-0.06, 0.06);
                        let q = p2(p.x + 5.0 * cos(b), p.y + 5.0 * sin(b));
                        let bad = if land.at(q) != FLAT { 50.0 } else { 0.0 } - dist2(q, p2(0.0, 0.0)) * 0.4 + rng.range(0.0, 1.2);
                        if bad < best.0 {
                            best = (bad, b);
                        }
                    }
                    a = best.1;
                    p = p2(p.x + 5.0 * cos(a), p.y + 5.0 * sin(a));
                    if land.at(p) != FLAT {
                        break;
                    }
                    line.push(p);
                    r += 5.0;
                }
                if line.len() > 1 {
                    lanes.push((line, 1));
                }
            }
        } else if plan == 2 {
            let turn = rng.range(-0.3, 0.3);
            let (c, s) = (cos(turn), sin(turn));
            let block = rng.range(30.0, 38.0);
            // Four streets make a square round an open green. The others begin on them.
            for (k, up) in [(0.5, false), (-0.5, false), (0.5, true), (-0.5, true), (1.5, false), (-1.5, false), (1.5, true), (-1.5, true)] {
                let inner = k * k < 1.0;
                for way in [-1.0, 1.0] {
                    let mut line = Vec::new();
                    for i in 0..23 {
                        let (u, v) = (way * (i as f64 * 5.0 + if inner { 0.0 } else { block / 2.0 }), k * block);
                        let (u, v) = if up { (v, u) } else { (u, v) };
                        let p = p2(c * u - s * v, s * u + c * v);
                        if land.at(p) != FLAT {
                            break;
                        }
                        line.push(p);
                    }
                    if line.len() > 1 {
                        let square = ceil(block / 10.0) as usize;
                        let used = if inner { square.min(line.len() - 1) } else { 0 };
                        lanes.push((line, used));
                    }
                }
            }
        }
        Town { land, lots: Vec::new(), lanes, paths: Vec::new(), lane: if plan == 2 { 5.0 } else { 2.6 } }
    }

    fn free(&self, l: &Lot) -> bool {
        let lone = l.part == Part::Wall;
        for o in self.lots.iter() {
            let need = if lone && o.part == Part::Wall { -0.6 } else if (l.part == Part::Home && smoky(o.part)) || (smoky(l.part) && o.part == Part::Home) { 12.0 } else if l.part == Part::Far || o.part == Part::Far { 9.0 } else { 2.2 };
            if dist2(o.at, l.at) < o.hx + o.hy + l.hx + l.hy + need && l.between(o) < need {
                return false;
            }
        }
        for w in self.lanes.iter() {
            for p in steps(&w.0) {
                if l.gap(p) < self.lane / 2.0 + 0.3 {
                    return false;
                }
            }
        }
        for w in self.paths.iter() {
            for p in steps(w) {
                if l.gap(p) < PATH / 2.0 + 0.3 {
                    return false;
                }
            }
        }
        true
    }

    /// The way from a door to the nearest lane or path, clear of every lot.
    fn reach(&self, door: V2, own: &Lot) -> Option<Vec<V2>> {
        let mut near: Vec<(f64, V2)> = Vec::new();
        for l in self.lanes.iter().map(|l| &l.0).chain(self.paths.iter()) {
            let mut best = (1.0e9, door);
            for p in steps(l) {
                let d = dist2(p, door);
                if d < best.0 {
                    best = (d, p);
                }
            }
            near.push(best);
        }
        if self.lanes.is_empty() {
            let l = max(dist2(door, p2(0.0, 0.0)), 1e-6);
            near.push((l - 3.0, p2(door.x / l * 3.0, door.y / l * 3.0)));
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let clear = |a: V2, b: V2| {
            steps(&vec![a, b]).iter().all(|p| self.land.at(*p) == FLAT && own.gap(*p) > -0.9 && self.lots.iter().all(|o| o.gap(*p) > PATH / 2.0))
        };
        for (d, p) in near.iter().take(6) {
            if clear(door, *p) {
                return Some(vec![door, *p]);
            }
            // One bend, to either side, a little wider each time.
            let l = max(*d, 1e-6);
            let (ux, uy) = ((p.x - door.x) / l, (p.y - door.y) / l);
            for k in 1..9 {
                for side in [-1.0, 1.0] {
                    for t in [0.3, 0.6] {
                        let w = side * k as f64 * 2.5;
                        let q = p2(door.x + ux * l * t - uy * w, door.y + uy * l * t + ux * w);
                        if clear(door, q) && clear(q, *p) {
                            return Some(vec![door, q, *p]);
                        }
                    }
                }
            }
        }
        None
    }

    /// Finds the place that suits a building best.
    fn seek(&self, kind: &str, foot: [f64; 4], rng: &mut Rng) -> Option<(Lot, Option<Vec<V2>>)> {
        let (want, part) = nature(kind);
        let (hx, hy) = ((foot[2] - foot[0]) / 2.0, (foot[3] - foot[1]) / 2.0);
        let mut found: Vec<(f64, Lot)> = Vec::new();
        let lot = |x: f64, y: f64, turn: f64| Lot { at: p2(x, y), hx, hy, turn, part, kind: kind.to_string() };
        // Turned so that its door looks this way.
        let facing = |x: f64, y: f64| angle(x, -y);
        if part == Part::Heart && self.lots.iter().all(|l| l.part != Part::Heart) && self.land.at(p2(0.0, 0.0)) == FLAT {
            let l = lot(0.0, 0.0, 0.0);
            let open = self.lots.iter().all(|o| l.between(o) > 0.5);
            if open {
                return Some((l, None));
            }
        }
        if part == Part::Shore {
            for k in 0..96 {
                let a = k as f64 / 96.0 * TAU;
                let (x, y) = (cos(a), sin(a));
                let mut r = 6.0;
                while r < 130.0 && self.land.at(p2(x * r, y * r)) == FLAT {
                    r += 1.0;
                }
                let wet = |d: f64| self.land.at(p2(x * (r + d), y * (r + d))) == WET;
                if wet(1.0) && wet(6.0) && wet(11.0) {
                    // Its pier points at the sea, and the sheds stay on land.
                    let mid = (foot[1] + foot[3]) / 2.0;
                    found.push((-r + rng.range(0.0, 4.0), lot(x * (r - mid), y * (r - mid), facing(x, y))));
                }
            }
        } else if part == Part::Wall {
            // Pieces side by side on a ring, from the front round both sides.
            for ring in 0..3 {
                let r = 62.0 + 34.0 * ring as f64;
                let n = (TAU * r / (2.0 * hx - 0.5)) as i32;
                for k in 0..n {
                    let i = if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 };
                    let a = i as f64 / n as f64 * TAU + PI / 2.0;
                    let (x, y) = (cos(a), sin(a));
                    found.push((-(k as f64) - 1000.0 * ring as f64, lot(x * r, y * r, facing(x, y))));
                }
            }
        } else {
            for k in 0..420 {
                let wide = 1.0 + k as f64 / 120.0;
                let l = if self.lanes.is_empty() || part == Part::Guard || part == Part::Far || part == Part::Hill || k % 5 == 4 && part != Part::Home {
                    let a = rng.range(0.0, TAU);
                    let r = max(hy + 4.5, want + rng.range(-6.0, 14.0) * wide);
                    let (x, y) = (cos(a), sin(a));
                    let out = if part == Part::Guard { 1.0 } else { -1.0 };
                    lot(x * r, y * r, facing(x * out, y * out))
                } else {
                    let w = &self.lanes[rng.below(self.lanes.len())].0;
                    let s = rng.unit() * (w.len() as f64 - 1.0);
                    let i = s.floor() as usize;
                    let (a, b) = (w[i], w[i + 1]);
                    let d = max(dist2(a, b), 1e-6);
                    let (ux, uy) = ((b.x - a.x) / d, (b.y - a.y) / d);
                    let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
                    let off = side * (hy + self.lane / 2.0 + rng.range(0.6, 2.4));
                    let t = s - i as f64;
                    let (nx, ny) = (-uy * off, ux * off);
                    lot(lerp(a.x, b.x, t) + nx, lerp(a.y, b.y, t) + ny, facing(-nx, -ny))
                };
                let r = dist2(l.at, p2(0.0, 0.0));
                let miss = if r > want { r - want } else { (want - r) * if part == Part::Home { 0.2 } else { 1.4 } };
                let mut good = -miss + rng.range(0.0, 3.0);
                if part == Part::Hill && self.land.hill(l.at, hy + 9.0) {
                    good += 40.0;
                }
                if part == Part::Guard {
                    let mut alone: f64 = 60.0;
                    for o in self.lots.iter() {
                        if o.part == Part::Guard {
                            alone = min(alone, dist2(o.at, l.at));
                        }
                    }
                    good += alone * 0.6;
                }
                // The same work stands together, and fields lie side by side.
                if part == Part::Field || part == Part::Smoke {
                    for o in self.lots.iter() {
                        if o.part == part && dist2(o.at, l.at) < 26.0 {
                            good += 4.0;
                        }
                    }
                }
                found.push((good, l));
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, l) in found {
            if part != Part::Shore && !self.land.holds(&l) || !self.free(&l) {
                continue;
            }
            if part == Part::Wall {
                return Some((l, None));
            }
            let (c, s) = (cos(l.turn), sin(l.turn));
            // A harbour is entered from the land side.
            let e = if part == Part::Shore { l.hy + 0.6 } else { -l.hy - 0.6 };
            let door = p2(l.at.x - s * e, l.at.y + c * e);
            if let Some(way) = self.reach(door, &l) {
                return Some((l, Some(way)));
            }
        }
        None
    }

    fn add(&mut self, l: Lot, way: Option<Vec<V2>>) {
        self.lots.push(l);
        if let Some(w) = way {
            let end = w[w.len() - 1];
            for lane in self.lanes.iter_mut() {
                for i in 0..lane.0.len() {
                    if dist2(lane.0[i], end) < 5.1 {
                        lane.1 = lane.1.max((i + 1).min(lane.0.len() - 1));
                    }
                }
            }
            self.paths.push(w);
        }
    }
}

fn smoky(p: Part) -> bool {
    p == Part::Smoke || p == Part::Far
}

/// The ground that a building covers, below the height of a person.
fn foot(a: &Assembly) -> [f64; 4] {
    let mut b = [1.0e9, 1.0e9, -1.0e9, -1.0e9];
    for p in a.parts.iter() {
        for (q, r) in p.form.samples().iter() {
            if q.z - r < 2.2 && q.z + r > -0.3 {
                b = [min(b[0], q.x - r), min(b[1], q.y - r), max(b[2], q.x + r), max(b[3], q.y + r)];
            }
        }
    }
    b
}

/// `floors` is the number of buildings where no list is given.
pub fn build(m: &mut Model, parts: &str, text: &str, floors: usize, seed: u64, rng: &mut Rng) -> f64 {
    let mut lock = GRAMMAR.read(text);
    let look = view(text);
    let only = text.split(',').any(|w| w.trim() == "plan");
    let own = !parts.trim().is_empty();
    if own && lock[1].is_none() {
        lock[1] = Some(0);
    }
    let fit = |p: &Vec<usize>| {
        let like: &[usize] = if p[1] < 2 { &[0, 1] } else if p[1] < 4 { &[1] } else { &[2] };
        (if like.contains(&p[0]) { 5.0 } else { 0.0 }) - if p[2] == 1 && (p[1] < 1 || p[1] > 3) { 4.0 } else { 0.0 }
    };
    let p = GRAMMAR.design(&lock, &fit, rng);
    let mut list: Vec<&str> = Vec::new();
    if own {
        for w in parts.split(',') {
            let mut it = w.trim().splitn(2, '*');
            let k = it.next().unwrap_or("");
            let n = it.next().unwrap_or("1").parse::<usize>().unwrap_or(1);
            for _ in 0..n.min(200) {
                if works::knows(k) && list.len() < 400 {
                    list.push(k);
                }
            }
        }
    } else {
        let all: Vec<&str> = LISTS[p[1]].split(',').collect();
        for i in 0..floors {
            let k = all[i % all.len()];
            // One heart, one castle, one school, however large the town.
            list.push(if i >= all.len() && ["campfire", "castle", "school", "lab", "launchpad", "reactor", "fusion", "dock"].contains(&k) { "house" } else { k });
        }
        if p[2] == 1 {
            for i in 0..58 {
                list.push(if i % 15 == 14 { "tower" } else { "wall" });
            }
        }
    }
    let land = Land::read(text, seed);
    let mut town = Town::lay(&land, p[0], &mut Rng::new(seed ^ 0x1A9E));
    let mut a = Assembly::new("Settlement");
    let (wall, roof) = (rng.below(4), rng.below(4));
    let mut feet: Vec<(String, u64, [f64; 4])> = Vec::new();
    let mut lost = 0;
    for (i, kind) in list.iter().enumerate() {
        // A few variants of each kind, so that streets do not repeat.
        let same = list[..i].iter().filter(|k| *k == kind).count() as u64;
        let s = seed.wrapping_mul(31).wrapping_add(same % 5);
        let known = feet.iter().find(|f| f.0 == *kind && f.1 == s).map(|f| f.2);
        let f = match known {
            Some(f) => f,
            None => {
                let f = foot(&works::assemble(kind, wall, roof, &mut Rng::new(s)));
                feet.push((kind.to_string(), s, f));
                f
            }
        };
        let own = Rng::new(seed.wrapping_mul(0x9E37).wrapping_add(i as u64));
        match town.seek(kind, f, &mut { own }) {
            Some((l, way)) => {
                let (c, n) = (cos(l.turn), sin(l.turn));
                let (x, y) = ((f[0] + f[2]) / 2.0, (f[1] + f[3]) / 2.0);
                a.plots.push(Plot { kind: kind.to_string(), x: l.at.x - c * x + n * y, y: l.at.y - n * x - c * y, turn: l.turn, reach: root(l.hx * l.hx + l.hy * l.hy), seed: s });
                town.add(l, way);
            }
            None => {
                // Its place in the list is kept, so that others do not move.
                a.plots.push(Plot { kind: String::new(), x: 0.0, y: 0.0, turn: 0.0, reach: 0.0, seed: s });
                lost += 1;
            }
        }
    }
    // A street that is used reaches back to the one it begins on.
    for i in 0..town.lanes.len() {
        if p[0] != 2 || town.lanes[i].1 == 0 {
            continue;
        }
        let from = town.lanes[i].0[0];
        for j in 0..town.lanes.len() {
            let meets = town.lanes[j].0.iter().position(|q| dist2(*q, from) < 2.6);
            if let Some(k) = meets {
                if j != i {
                    town.lanes[j].1 = town.lanes[j].1.max(k);
                }
            }
        }
    }
    for l in town.lanes.iter() {
        if l.1 > 0 {
            a.ways.push((l.0[..l.1 + 1].to_vec(), town.lane));
        }
    }
    for w in town.paths.iter() {
        a.ways.push((w.clone(), PATH));
    }
    if !look.quick {
        for i in 0..town.lots.len() {
            let l = &town.lots[i];
            for o in town.lots[..i].iter() {
                if dist2(o.at, l.at) > 60.0 {
                    continue;
                }
                let g = l.between(o);
                if l.part != Part::Wall || o.part != Part::Wall {
                    m.check("camp.clear", g, 2.0, false);
                }
                // Two corners that look past each other are further apart than their sides say.
                let near = dist2(o.at, l.at) < o.hx + o.hy + l.hx + l.hy + 12.0;
                if near && l.part == Part::Home && smoky(o.part) || near && o.part == Part::Home && smoky(l.part) {
                    m.check("camp.smoke", g, 12.0, false);
                }
            }
            if l.part != Part::Shore {
                m.check("camp.dry", if land.holds(l) { 1.0 } else { 0.0 }, 1.0, false);
            }
        }
        for (w, wide) in a.ways.iter() {
            for q in steps(w) {
                for l in town.lots.iter() {
                    if dist2(l.at, q) < l.hx + l.hy + 3.0 {
                        m.check("camp.way", l.gap(q) + 1.0, if *wide > PATH { wide / 2.0 } else { 0.0 }, false);
                    }
                }
            }
        }
    }
    GRAMMAR.describe(m, &p);
    m.fact("Buildings", format!("{} of {} found a place", list.len() - lost, list.len()));
    let mut far: f64 = 24.0;
    for l in town.lots.iter() {
        far = max(far, dist2(l.at, p2(0.0, 0.0)) + l.hx + l.hy);
    }
    let mut top: f64 = 0.0;
    if !only {
        if !look.bare {
            ground(m, &land, far + 22.0);
        }
        m.el(Kind::Road, "ways");
        let mat = if p[1] < 3 { Mat::Earth } else if p[1] < 4 { Mat::Stone } else if p[1] < 5 { Mat::Paving } else { Mat::Asphalt };
        for (k, (w, wide)) in a.ways.iter().enumerate() {
            let z = 0.03 + 0.0007 * (k % 20) as f64;
            for i in 1..w.len() {
                m.bar(mat, p3(w[i - 1].x, w[i - 1].y, z), p3(w[i].x, w[i].y, z), *wide, 0.05);
                m.drum(mat, w[i].x, w[i].y, wide / 2.0, z - 0.02, z + 0.024, 10);
            }
        }
        for q in a.plots.iter() {
            if q.kind.is_empty() {
                continue;
            }
            let mut b = works::assemble(&q.kind, wall, roof, &mut Rng::new(q.seed));
            m.place(q.x, q.y, 0.0, q.turn);
            b.draw(m, 1000, 0.0);
            for s in b.parts.iter() {
                top = max(top, s.form.centre().z);
            }
        }
        m.place(0.0, 0.0, 0.0, 0.0);
    }
    m.close();
    m.focus = Some([-far, -far, 0.0, far, far, min(top + 4.0, 60.0)]);
    m.made = Some(a);
    top
}

/// Grass that slopes into the water.
fn ground(m: &mut Model, land: &Land, r: f64) {
    m.el(Kind::Terrain, "ground");
    // Fine where people live, and wider and wider steps out to the horizon.
    let n = 72;
    let mut line = Vec::new();
    for i in 0..n + 1 {
        line.push(r * (2.0 * i as f64 / n as f64 - 1.0));
    }
    let wide = if land.n == 0 {
        let mut e = r;
        while e < 2000.0 {
            e = min(e * 1.35, 2000.0);
            line.push(e);
            line.insert(0, -e);
        }
        e
    } else { r };
    let n = line.len() - 1;
    let mut rows = Vec::new();
    for j in 0..n + 1 {
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let (x, y) = (line[i], line[j]);
            let z = if land.n == 0 { -4.0 * smooth((land.coast(x) - y + 1.0) / 11.0) } else {
                match land.at(p2(x, y)) {
                    WET => -2.5,
                    STEEP => 2.5,
                    _ => 0.0,
                }
            };
            row.push(p3(x, y, z));
        }
        rows.push(row);
    }
    m.grid(Mat::Grass, &rows, false, 1);
    m.el(Kind::Terrain, "sea");
    m.cube(Mat::Water, -wide, -wide, -4.4, wide, wide, -0.7);
    if land.n == 0 {
        // The ground is drawn to the horizon already.
        m.fact("Foot", "By the open sea".to_string());
    }
}
