//! Dwellings from constraints. A program becomes a brief for each storey,
//! the solver lays the storeys out, and this file builds them: walls, doors,
//! stairs, windows, roofs and furniture.

use crate::furnish::*;
use crate::kit::*;
use crate::layout::*;
use crate::math::*;
use crate::model::*;
use crate::planned::*;
use crate::region::*;
use crate::rules;

/// What a house is built of, and what that allows.
#[derive(Clone, Copy)]
pub struct Fabric {
    pub name: &'static str,
    /// Longest floor beam.
    pub span: f64,
    pub storeys: usize,
    /// Wall and wall below, or none to keep those of the style.
    pub wall: Option<Mat>,
}
pub const FABRICS: [Fabric; 8] = [
    Fabric { name: "timber frame", span: 4.9, storeys: 4, wall: Some(Mat::Timber) },
    Fabric { name: "brick", span: 4.9, storeys: 5, wall: Some(Mat::Brick) },
    Fabric { name: "stone", span: 5.0, storeys: 4, wall: Some(Mat::Stone) },
    Fabric { name: "earth", span: 3.8, storeys: 2, wall: Some(Mat::Mudbrick) },
    Fabric { name: "solid timber panels", span: 6.0, storeys: 5, wall: Some(Mat::Oak) },
    Fabric { name: "concrete", span: 7.5, storeys: 5, wall: Some(Mat::Concrete) },
    Fabric { name: "steel frame", span: 9.0, storeys: 5, wall: Some(Mat::Whitewash) },
    Fabric { name: "", span: 5.4, storeys: 5, wall: None },
];

pub fn fabric(name: &str) -> Fabric {
    for f in FABRICS.iter() {
        if f.name == name {
            return *f;
        }
    }
    FABRICS[7]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Block,
    Ell,
    Yoo,
    Court,
    /// Every storey finds an outline of its own.
    Free,
}

#[derive(Clone)]
pub struct Home {
    pub floors: Vec<Vec<Want>>,
    pub shape: Shape,
    pub flow: Flow,
    pub width: f64,
    /// Share of the outline taken by the hole.
    pub hole: f64,
    pub hole_name: &'static str,
    /// Neighbours stand against the east and west walls.
    pub row: bool,
    pub look: Look,
    pub fabric: Fabric,
    pub stair_room: &'static str,
    /// Floor to floor.
    pub high: f64,
    /// How much a bend may narrow a room, as a share of its width.
    pub squeeze: f64,
    /// Measure against today's dwelling rules.
    pub today: bool,
    /// A lift stands in the stair hall, as a building with many dwellings on
    /// several storeys must have one.
    pub lift: bool,
}

/// Rooms for a present-day house, shared out over its storeys.
pub fn program(beds: usize, baths: usize, floors: usize, extra: &Vec<Want>, grand: bool) -> Vec<Vec<Want>> {
    let mut low: Vec<Want> = Vec::new();
    let mut high: Vec<Want> = Vec::new();
    let one = floors == 1;
    if grand {
        for n in ["great room", "dining room", "kitchen", "study", "toilet", "utility room", "pantry"] {
            low.push(want(n));
        }
        low.push(Want { area: 20.0, ..want("kitchen") });
        low.remove(2);
    } else if beds < 2 {
        low.push(sized("living room", 20.0));
        low.push(sized("kitchen", 9.0));
    } else if beds < 5 {
        for n in ["living room", "dining room", "kitchen"] {
            low.push(want(n));
        }
    } else {
        for n in ["living room", "family room", "dining room", "kitchen", "study"] {
            low.push(want(n));
        }
    }
    if !grand && beds > 1 && !one {
        low.push(want("toilet"));
    }
    if !grand && beds > 2 {
        low.push(want("utility room"));
    }
    if one {
        low.push(want("hall"));
    }
    for w in extra.iter() {
        if w.zone == Zone::Private || (w.zone == Zone::Wet && w.name != "spa") {
            high.push(*w);
        } else {
            low.push(*w);
        }
    }
    let mut baths_left = if baths < 1 { 1 } else { baths };
    if beds > 0 {
        let at = high.len();
        high.push(if beds == 1 && !grand { want("bedroom") } else { want("main bedroom") });
        if baths_left > 1 {
            high.push(Want { only: at, ..want("en suite") });
            baths_left -= 1;
        }
        if grand {
            high.push(Want { only: at, ..want("wardrobe") });
        }
    }
    high.push(want("bathroom"));
    baths_left -= 1;
    for i in 1..beds {
        let at = high.len();
        high.push(if i % 3 == 2 && !grand { want("single bedroom") } else { want("bedroom") });
        if baths_left > 0 && i > 0 {
            high.push(Want { only: at, ..want("en suite") });
            baths_left -= 1;
        }
    }
    if one {
        let shift = low.len();
        if beds > 1 {
            low.push(corridor(1.15));
        }
        let shift = shift + if beds > 1 { 1 } else { 0 };
        for w in high.iter() {
            low.push(if w.only == ANY { *w } else { Want { only: w.only + shift, ..*w } });
        }
        return vec![low];
    }
    // Upper storeys share the bedrooms, each with the rooms it owns.
    let n = floors - 1;
    let mut total = 0.0;
    for w in high.iter() {
        total += w.area;
    }
    let mut out = vec![low];
    let mut i = 0;
    for f in 0..n {
        let mut now: Vec<Want> = Vec::new();
        let mut sum = 0.0;
        while i < high.len() {
            let mut j = i + 1;
            while j < high.len() && high[j].only == i {
                j += 1;
            }
            if f + 1 < n && sum > total / n as f64 * 0.85 {
                break;
            }
            let base = now.len();
            for k in i..j {
                sum += high[k].area;
                now.push(if high[k].only == ANY { high[k] } else { Want { only: base, ..high[k] } });
            }
            i = j;
        }
        // Each storey with bedrooms has a bathroom of its own.
        let (mut bed, mut bath) = (false, false);
        for w in now.iter() {
            bed = bed || w.zone == Zone::Private;
            bath = bath || w.name == "bathroom";
        }
        if bed && !bath {
            now.push(want("bathroom"));
        }
        if now.is_empty() {
            now.push(want("library"));
            now.push(want("playroom"));
            now.push(want("bathroom"));
        }
        // Fill a storey that is much smaller than the one below.
        let mut floor0 = 0.0;
        for w in out[0].iter() {
            floor0 += w.area;
        }
        for name in ["study", "library", "playroom", "gym", "store"] {
            let mut sum = 0.0;
            for w in now.iter() {
                sum += w.area;
            }
            if sum < floor0 * 0.78 {
                now.push(want(name));
            }
        }
        let mut own = 0;
        for w in now.iter() {
            if w.only == ANY {
                own += 1;
            }
        }
        if own > 4 {
            now.push(corridor(1.15));
        }
        out.push(now);
    }
    out
}

fn ask(h: &Home, f: usize, mixed: usize, w: f64, d: f64, pins: Option<Pins>, wet: Vec<[f64; 4]>) -> Brief {
    let run = (rules::risers(h.high, 0.19).0 - 1) as f64 * 0.255;
    let mut holes = Vec::new();
    match h.shape {
        Shape::Block => {}
        Shape::Ell => holes.push(Hole { name: h.hole_name, cut: Cut::Notch, w: w * 0.42, d: d * h.hole / 0.42 }),
        Shape::Yoo => holes.push(Hole { name: h.hole_name, cut: Cut::Bay, w: w * 0.38, d: d * h.hole / 0.38 }),
        Shape::Court => {
            let k = root(h.hole);
            holes.push(Hole { name: h.hole_name, cut: Cut::Court, w: w * k, d: d * k });
        }
        Shape::Free => {
            // What the rooms of this storey leave of the outline is open air.
            let mut sum = if h.floors.len() > 1 { (CORE_WIDE + if h.lift { LIFT_WIDE } else { 0.0 }) * (run + 2.0 * LANDING) } else { 0.0 };
            for x in h.floors[f].iter() {
                sum += x.area;
            }
            let spare = w * d - sum * 1.02;
            let mix = [[0.62, 0.38, 0.0], [0.48, 0.3, 0.22], [0.75, 0.25, 0.0], [0.42, 0.33, 0.25]][(f + mixed) % 4];
            for k in mix.iter() {
                let a = spare * k;
                if a > 4.5 {
                    holes.push(Hole { name: h.hole_name, cut: Cut::Free, w: root(a), d: root(a) });
                }
            }
        }
    }
    let under = match (&pins, h.shape) {
        (Some(p), Shape::Free) => p.holes.clone(),
        _ => Vec::new(),
    };
    Brief {
        r: [-w / 2.0, -d / 2.0, w / 2.0, d / 2.0],
        blind: [false, h.row, false, h.row],
        wants: h.floors[f].clone(),
        holes,
        stair: if h.floors.len() > 1 { run } else { 0.0 },
        stair_room: if f == 0 { h.stair_room } else { "landing" },
        lift: h.lift,
        pins,
        flow: h.flow,
        span: h.fabric.span,
        entry: f == 0,
        wet,
        free: h.shape == Shape::Free,
        under,
        squeeze: h.squeeze,
    }
}

pub struct Plans {
    pub w: f64,
    pub d: f64,
    pub floors: Vec<Layout>,
    /// Needs that the best plan still misses.
    pub broken: usize,
}

/// Lays out every storey. The width is given, and the depth grows until the
/// rooms fit.
pub fn plan(h: &Home, effort: usize, rng: &mut Rng) -> Plans {
    let n = h.floors.len();
    let core = if n > 1 { (CORE_WIDE + if h.lift { LIFT_WIDE } else { 0.0 }) * ((rules::risers(h.high, 0.19).0 - 1) as f64 * 0.255 + 2.0 * LANDING) } else { 0.0 };
    let mut need: f64 = 0.0;
    for f in h.floors.iter() {
        let mut sum = core;
        for w in f.iter() {
            sum += w.area;
        }
        need = max(need, sum);
    }
    let gross = need / (1.0 - if h.shape == Shape::Block { 0.0 } else { h.hole });
    let mut w = h.width;
    let mut d = gross / w;
    // A plan can be neither a corridor nor deeper than a row house.
    let most = if h.row { if h.today { 3.2 } else { 1.5 } } else { 1.7 };
    if d > w * most {
        w = root(gross / most);
        d = gross / w;
    }
    // A stair hall in the middle needs a front and a back to it.
    let least = if n > 1 { 8.4 } else { 4.6 };
    if d < least {
        d = least;
        w = max(gross / d, if h.shape == Shape::Block { 6.5 } else { 8.5 });
        w = min(w, h.width);
    }
    let first = rng.below(4);
    let mut best: Option<Plans> = None;
    // Plans tried so far, which caps the time a hard brief may take.
    let mut count = 0;
    for turn in 0..9 {
        if best.is_some() && (h.shape == Shape::Free && count > 7 || (h.shape == Shape::Ell || h.shape == Shape::Yoo) && count > 9) {
            break;
        }
        let grow = 1.0 + 0.045 * turn as f64;
        let (ww, dd) = if turn < 4 { (w, d * grow) } else { (w * (1.0 + 0.03 * (turn - 3) as f64), d * grow) };
        let mut floors: Vec<Layout> = Vec::new();
        let mut pins = None;
        let mut wet = Vec::new();
        let mut broken = 0;
        for f in 0..n {
            // Storeys with the same rooms share a plan.
            let mut same = f > 1 && h.floors[f].len() == h.floors[f - 1].len();
            if same {
                for i in 0..h.floors[f].len() {
                    same = same && h.floors[f][i].name == h.floors[f - 1][i].name && h.floors[f][i].only == h.floors[f - 1][i].only;
                }
            }
            if same {
                let l = floors[f - 1].clone();
                floors.push(l);
                continue;
            }
            count += 1;
            let mut l = solve(&ask(h, f, first + turn, ww, dd, pins.clone(), wet.clone()), effort, rng);
            // Another outline may suit the rooms better.
            for again in 1..if h.shape == Shape::Free { 5 } else { 1 } {
                if l.broken == 0 || count > 7 {
                    break;
                }
                count += 1;
                // Rooms that no door can reach ask for a hall between them.
                let mut b = ask(h, f, first + turn + again, ww, dd, pins.clone(), wet.clone());
                for _ in 0..(again + 1) / 2 {
                    b.wants.push(corridor(1.15));
                }
                let o = solve(&b, effort, rng);
                if o.cost < l.cost {
                    l = o;
                }
            }
            broken += l.broken;
            pins = Some(l.pins.clone());
            wet = Vec::new();
            for r in l.rooms.iter() {
                if r.want.zone == Zone::Wet || r.want.name == "kitchen" {
                    wet.push(r.r);
                }
            }
            floors.push(l);
            if broken > 0 && h.shape == Shape::Free && turn < 8 && best.is_some() {
                break;
            }
        }
        if floors.len() < n {
            continue;
        }
        let better = match &best {
            None => true,
            Some(p) => broken < p.broken,
        };
        if better {
            best = Some(Plans { w: ww, d: dd, floors, broken });
        }
        if broken == 0 {
            break;
        }
    }
    best.unwrap()
}

/// A stretch of outside wall: which way it faces, where it is, and the
/// rooms behind it.
struct Run {
    /// 0 south, 1 east, 2 north, 3 west.
    q: usize,
    pos: f64,
    lo: f64,
    hi: f64,
    parts: Vec<(f64, f64, usize)>,
}

fn runs(l: &Layout, court: bool) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for q in 0..4 {
        let mut bits: Vec<(f64, f64, f64, usize)> = Vec::new();
        for i in 0..l.rooms.len() {
            if l.rooms[i].want.zone == Zone::Void {
                continue;
            }
            let r = l.rooms[i].r;
            let (pos, lo, hi) = match q {
                0 => (r[1], r[0], r[2]),
                1 => (r[2], r[1], r[3]),
                2 => (r[3], r[0], r[2]),
                _ => (r[0], r[1], r[3]),
            };
            // What is left after the neighbours on this side.
            let mut left = vec![(lo, hi)];
            for j in 0..l.rooms.len() {
                if j == i || l.rooms[j].want.zone == Zone::Void {
                    continue;
                }
                let o = l.rooms[j].r;
                let (p, a, b) = match q {
                    0 => (o[3], o[0], o[2]),
                    1 => (o[0], o[1], o[3]),
                    2 => (o[1], o[0], o[2]),
                    _ => (o[2], o[1], o[3]),
                };
                if p - pos > 1e-5 || pos - p > 1e-5 {
                    continue;
                }
                let mut next = Vec::new();
                for (s, e) in left.iter() {
                    if b <= *s + 1e-6 || a >= *e - 1e-6 {
                        next.push((*s, *e));
                        continue;
                    }
                    if a > *s + 1e-6 {
                        next.push((*s, a));
                    }
                    if b < *e - 1e-6 {
                        next.push((b, *e));
                    }
                }
                left = next;
            }
            for (s, e) in left.iter() {
                if *e - *s > 1e-4 {
                    bits.push((pos, *s, *e, i));
                }
            }
        }
        for i in 1..bits.len() {
            let mut j = i;
            while j > 0 && (bits[j - 1].0 > bits[j].0 + 1e-6 || (bits[j - 1].0 > bits[j].0 - 1e-6 && bits[j - 1].1 > bits[j].1)) {
                bits.swap(j - 1, j);
                j -= 1;
            }
        }
        for b in bits.iter() {
            let mut joined = false;
            if let Some(r) = out.last_mut() {
                if r.q == q && b.0 - r.pos < 1e-5 && r.pos - b.0 < 1e-5 && b.1 - r.hi < 1e-5 && r.hi - b.1 < 1e-5 {
                    r.hi = b.2;
                    r.parts.push((b.1, b.2, b.3));
                    joined = true;
                }
            }
            if !joined {
                out.push(Run { q, pos: b.0, lo: b.1, hi: b.2, parts: vec![(b.1, b.2, b.3)] });
            }
        }
    }
    let _ = court;
    out
}

pub fn floor_of(name: &str, z: Zone, look: Look) -> Mat {
    match (look, z) {
        (_, Zone::Wet) => Mat::Tile,
        (Look::Japanese, Zone::Public) | (Look::Japanese, Zone::Private) => if name == "kitchen" { Mat::FloorWood } else { Mat::Tatami },
        (Look::Roman, Zone::Public) | (Look::Roman, Zone::Pass) => Mat::Mosaic,
        (Look::Roman, _) | (Look::Chinese, _) => Mat::FloorStone,
        (Look::Medieval, Zone::Private) => Mat::FloorWood,
        (Look::Medieval, _) => Mat::FloorStone,
        _ => match name {
            "utility room" | "laundry" | "garage" | "gym" => Mat::Concrete,
            "hall" | "vestibule" => Mat::FloorStone,
            _ => Mat::FloorWood,
        },
    }
}

/// Builds the home where the drawing axes stand. Returns its height.
pub fn raise(m: &mut Model, st: &Style, h: &Home, p: &Plans, rng: &mut Rng) -> f64 {
    let st = &match h.fabric.wall {
        Some(w) if st.name != "invented" => Style { wall: w, ground: w, ..*st },
        _ => *st,
    };
    m.sash = match st.name {
        "contemporary" | "bauhaus" | "international" | "industrial" | "brutalist" | "art-deco" => Mat::DarkMetal,
        "invented" => if st.trim == Mat::Bronze || st.trim == Mat::DarkMetal || st.trim == Mat::Oak { st.trim } else if st.ratio > 0.5 { Mat::DarkMetal } else { Mat::Whitewash },
        "georgian" | "colonial" | "victorian" | "nordic" | "haussmann" => Mat::Whitewash,
        _ => Mat::Oak,
    };
    if h.look == Look::Medieval {
        m.sash = Mat::DarkTimber;
    }
    let n = p.floors.len();
    let hh = h.high;
    // Deep enough for the beams of a wide room, if the storey has the height.
    // Old beams show under the ceiling, and are deeper.
    let slab = limit(hh - 2.4, 0.28, if h.today { 0.38 } else { 0.55 });
    let clear = hh - slab;
    let base = if h.look == Look::Roman || h.look == Look::Medieval { 0.15 } else { 0.35 };
    let (x0, y0, x1, y1) = (-p.w / 2.0, -p.d / 2.0, p.w / 2.0, p.d / 2.0);
    let full = m.lod == 0;
    let voids = &p.floors[0].pins.holes;
    m.storey = 0;
    m.el(Kind::Footing, "plinth");
    let foot = if st.ground == Mat::Whitewash || st.ground == Mat::Mudbrick || st.ground == Mat::Timber { Mat::Stone } else { st.ground };
    let mut paint: Vec<(R, u8)> = vec![([x0, y0, x1, y1], 1)];
    for v in voids.iter() {
        paint.push((*v, 0));
    }
    for t in grown(&Map::new(&paint).tiles(2), 0.22).tiles(2).iter() {
        m.cube(foot, t[0], t[1], -0.3, t[2], t[3], base - 0.02);
    }
    if h.shape != Shape::Free {
        for v in voids.iter() {
            yard(m, *v, p, h, base, rng);
        }
    }
    // The wall that takes the garage door.
    let mut garage: (f64, usize, f64) = (0.0, 0, 0.0);
    for r in runs(&p.floors[0], false).iter() {
        for q in r.parts.iter() {
            let l = q.1 - q.0;
            let score = min(l, 5.6) + if r.q == 0 { 2.5 } else if r.q == 2 { -1.5 } else { 0.0 };
            if p.floors[0].rooms[q.2].want.name == "garage" && l > 2.9 && score > garage.0 {
                garage = (score, r.q, r.pos);
            }
        }
    }
    m.lining = if h.look == Look::Medieval && st.wall == Mat::Stone { None } else { Some(if h.look == Look::Medieval { Mat::Whitewash } else { Mat::Partition }) };
    let mut z = base;
    let mut below = NONE;
    let run = (rules::risers(hh, 0.19).0 - 1) as f64 * 0.255;
    for f in 0..n {
        let l = &p.floors[f];
        m.storey = f as i32;
        m.stand_on(z);
        if full {
            m.storeys.push(Storey { level: z, height: hh });
        }
        let voids = &l.pins.holes;
        let mut holes: Vec<[f64; 4]> = voids.clone();
        if f > 0 {
            if let Some(c) = &l.pins.core {
                let r = c.r;
                let a = if c.up { if c.high { r[2] - STAIR_WIDE - 0.09 } else { r[0] + 0.09 } } else if c.high { r[3] - STAIR_WIDE - 0.09 } else { r[1] + 0.09 };
                holes.push(if c.up { [a, r[1] + LANDING, a + STAIR_WIDE, r[1] + LANDING + run] } else { [r[0] + LANDING, a, r[0] + LANDING + run, a + STAIR_WIDE] });
            }
            m.el(Kind::Slab, "floor");
            deck(m, if h.look == Look::Modern { Mat::Ceiling } else { Mat::Timber }, [x0, y0, x1, y1], z - slab, z - 0.02, &holes);
            level(m, st, h, p, f, z, slab, base, rng);
        }
        // Rooms, each with its own floor.
        let mut ids = Vec::new();
        for r in l.rooms.iter() {
            let q = r.r;
            if r.want.zone == Zone::Void {
                if h.flow == Flow::Court && f == 0 {
                    let s = m.space(r.want.name, q[0], q[1], q[2], q[3], 30.0, 0.0, false);
                    ids.push(s);
                } else {
                    ids.push(NONE);
                }
                continue;
            }
            let live = r.want.light && h.today;
            ids.push(m.space(r.want.name, q[0], q[1], q[2], q[3], clear, if h.today { 18.58 } else { 0.0 }, live));
            m.el(Kind::Slab, "floor finish");
            deck(m, floor_of(r.want.name, r.want.zone, h.look), q, z - 0.02, z, &holes);
        }
        if let Some(c) = &l.pins.core {
            let core = ids[l.rooms.len() - 1 - voids.len()];
            if below != NONE {
                let r = c.r;
                m.link(core, below, (r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0, STAIR_WIDE);
            }
            below = core;
        }
        if h.today && full {
            measure(m, l, p, f);
        }
        // Inside walls, with the doors that the plan found.
        for i in 0..l.rooms.len() {
            for j in 0..i {
                let (a, b) = (&l.rooms[i], &l.rooms[j]);
                if a.want.zone == Zone::Void || b.want.zone == Zone::Void {
                    continue;
                }
                let s = match shared(&a.r, &b.r) {
                    Some(s) => s,
                    None => continue,
                };
                let mut opens: Vec<Open> = Vec::new();
                for g in l.gates.iter() {
                    if (g.a == i && g.b == j) || (g.a == j && g.b == i) {
                        // The plan can move a room after it has found this
                        // gate, so the opening goes where the wall between
                        // the two rooms now runs, and the door is recorded
                        // at the same place. A jamb needs 0.1 m of wall.
                        let edge = g.w / 2.0 + 0.1;
                        let mid = if s.hi - s.lo < g.w + 0.2 { (s.lo + s.hi) / 2.0 } else { limit(g.mid, s.lo + edge, s.hi - edge) };
                        opens.push(if g.open {
                            void(mid - s.lo, g.w, 0.0, min(2.3, clear - 0.12), Top::Flat)
                        } else if h.look == Look::Medieval || h.look == Look::Roman {
                            Open { top: Top::Segment, ..door(mid - s.lo, g.w, 2.05) }
                        } else {
                            door(mid - s.lo, g.w, 2.05)
                        });
                        if h.today {
                            m.check("door.clear", g.w - 0.1, 0.815, false);
                        }
                        let (x, y) = if s.up { (s.pos, mid) } else { (mid, s.pos) };
                        m.link(ids[i], ids[j], x, y, g.w);
                    }
                }
                // A wall takes its openings in order along it.
                for x in 1..opens.len() {
                    let mut y = x;
                    while y > 0 && opens[y - 1].u > opens[y].u {
                        let keep = opens[y - 1];
                        opens[y - 1] = opens[y];
                        opens[y] = keep;
                        y -= 1;
                    }
                }
                if full {
                    let (a, b) = if s.up { (p2(s.pos, s.lo), p2(s.pos, s.hi)) } else { (p2(s.lo, s.pos), p2(s.hi, s.pos)) };
                    let t = 0.15;
                    let mat = match h.look {
                        Look::Medieval => Mat::Whitewash,
                        Look::Roman => Mat::Plaster,
                        _ => Mat::Partition,
                    };
                    m.wall(Kind::Partition, mat, a, b, z, clear, t, &opens);
                    if h.look == Look::Medieval {
                        studs(m, a, b, z, clear, &opens);
                    }
                }
            }
        }
        // Outside walls.
        for r in runs(l, h.flow == Flow::Court).iter() {
            let (a, b, back) = match r.q {
                0 => (p2(r.lo, r.pos), p2(r.hi, r.pos), false),
                1 => (p2(r.pos, r.lo), p2(r.pos, r.hi), false),
                2 => (p2(r.hi, r.pos), p2(r.lo, r.pos), true),
                _ => (p2(r.pos, r.hi), p2(r.pos, r.lo), true),
            };
            let outline = match r.q {
                0 => r.pos < y0 + 1e-5,
                1 => r.pos > x1 - 1e-5,
                2 => r.pos > y1 - 1e-5,
                _ => r.pos < x0 + 1e-5,
            };
            if h.row && r.q % 2 == 1 && outline {
                m.wall(Kind::Wall, st.wall, a, b, z, hh, 0.3, &[]);
                continue;
            }
            let mut parts: Vec<(f64, f64, usize)> = Vec::new();
            let mut entry = -1.0;
            let mut doors: Vec<(usize, f64)> = Vec::new();
            let mut french: Vec<usize> = Vec::new();
            for k in 0..r.parts.len() {
                let s = if back { r.parts[r.parts.len() - 1 - k] } else { r.parts[k] };
                let (u0, u1) = if back { (r.hi - s.1, r.hi - s.0) } else { (s.0 - r.lo, s.1 - r.lo) };
                parts.push((u0, u1, ids[s.2]));
                for g in l.gates.iter() {
                    let here = g.up == (r.q % 2 == 1) && g.pos - r.pos < 1e-5 && r.pos - g.pos < 1e-5 && g.mid > s.0 && g.mid < s.1;
                    let street = g.b == ANY && g.a == s.2 && f == 0;
                    let court = g.b != ANY && ((g.a == s.2 && l.rooms[g.b].want.zone == Zone::Void) || (g.b == s.2 && l.rooms[g.a].want.zone == Zone::Void));
                    if here && court && h.shape == Shape::Free {
                        if st.sill >= 0.5 {
                            french.push(k);
                        }
                        // The glass slides, so the window is the door.
                        let (x, y) = if g.up { (g.pos, g.mid) } else { (g.mid, g.pos) };
                        if f == 0 {
                            m.link(ids[s.2], OUTSIDE, x, y, 1.0);
                            m.spot("garden", p2(x, y), way_out(r.q));
                        }
                    } else if here && (street || court) {
                        entry = if back { r.hi - g.mid } else { g.mid - r.lo };
                        let (x, y) = if g.up { (g.pos, g.mid) } else { (g.mid, g.pos) };
                        if street {
                            m.check("door.clear", 0.95, 0.815, false);
                            m.link(ids[s.2], OUTSIDE, x, y, 1.05);
                            m.spot("door", p2(x, y), way_out(r.q));
                        } else {
                            let o = if g.a == s.2 { g.b } else { g.a };
                            if ids[o] != NONE {
                                m.link(ids[s.2], ids[o], x, y, 1.0);
                            } else if f == 0 {
                                m.link(ids[s.2], OUTSIDE, x, y, 1.0);
                                m.spot("garden", p2(x, y), way_out(r.q));
                            }
                        }
                        doors.push((k, entry));
                    }
                }
            }
            // Some volumes take the second cladding.
            let own = Style { wall: st.accent, ground: st.accent, ..*st };
            let st = if st.name == "invented" && accent(r, f, x0 + y1) { &own } else { st };
            let mut drive = NONE;
            for k in 0..parts.len() {
                let i = if back { r.parts[r.parts.len() - 1 - k].2 } else { r.parts[k].2 };
                if f == 0 && garage.0 > 0.0 && garage.1 == r.q && garage.2 == r.pos && l.rooms[i].want.name == "garage" {
                    drive = k;
                }
            }
            if full && st.screen > 0 && f > 0 {
                let line = along(a, b);
                for k in 0..parts.len() {
                    let i = if back { r.parts[r.parts.len() - 1 - k].2 } else { r.parts[k].2 };
                    let (u0, u1, _) = parts[k];
                    if u1 - u0 > 2.0 && l.rooms[i].want.zone == Zone::Private && rng.chance(0.55) {
                        let cover = rng.range(0.4, 0.75) * (u1 - u0);
                        let u = if rng.chance(0.5) { u0 } else { u1 - cover };
                        screen(m, if st.screen != 2 { Mat::Timber } else { Mat::DarkMetal }, st.screen, line.flat(u, 0.0), line.flat(u + cover, 0.0), z, hh);
                    }
                }
            }
            if doors.len() < 2 && drive == NONE && french.is_empty() {
                facade(m, st, a, b, z, hh, &parts, entry, f, f + 1 == n, false);
                continue;
            }
            // A wall holds one door, so each room gets its own stretch.
            let line = along(a, b);
            for k in 0..parts.len() {
                let (u0, u1, id) = parts[k];
                if k == drive {
                    garage_door(m, st, line.flat(u0, 0.0), line.flat(u1, 0.0), z, hh);
                    let mid = line.flat((u0 + u1) / 2.0, 0.0);
                    m.spot("garage", mid, way_out(r.q));
                    continue;
                }
                let mut e = -1.0;
                for d in doors.iter() {
                    if d.0 == k {
                        e = d.1 - u0;
                    }
                }
                let glazed = Style { sill: 0.06, ratio: max(st.ratio, 0.42), shutters: false, ..*st };
                let st = if french.contains(&k) { &glazed } else { st };
                facade(m, st, line.flat(u0, 0.0), line.flat(u1, 0.0), z, hh, &[(0.0, u1 - u0, id)], e, f, f + 1 == n, false);
            }
        }
        if full {
            inside(m, h, l, f, z, clear, [x0, y0, x1, y1], f + 1 < n, rng);
        }
        if let (Some(c), true) = (&l.pins.core, full) {
            let r = c.r;
            let keep = if c.up {
                let a = if c.high { r[2] - STAIR_WIDE - 0.09 } else { r[0] + 0.09 };
                m.seat(a, r[1] + LANDING, 0.0, 0)
            } else {
                // Along x: the local x axis points down the page.
                let a = if c.high { r[3] - 0.09 } else { r[1] + 0.09 + STAIR_WIDE };
                m.seat(r[0] + LANDING, a, 0.0, 3)
            };
            if f + 1 < n {
                m.home_stair(0.0, 0.0, z, hh, STAIR_WIDE);
            }
            if f > 0 {
                let free = if c.up != c.high { STAIR_WIDE } else { 0.0 };
                m.rail(Mat::Timber, p2(free, 0.0), p2(free, run), z, 1.07, 0.12);
                if f + 1 == n {
                    m.rail(Mat::Timber, p2(0.0, 0.0), p2(STAIR_WIDE, 0.0), z, 1.07, 0.12);
                }
            }
            m.frame = keep;
            // A residence of several storeys needs a lift, which stands in the
            // stair hall beside the flight.
            if h.lift && n > 1 {
                if c.up {
                    let x = if c.high { r[0] + 0.1 } else { r[2] - 2.43 };
                    m.lift(x, r[1] + 0.1, z, hh, true, f == 0);
                } else {
                    let y = if c.high { r[1] + 0.1 } else { r[3] - 1.95 };
                    m.lift(r[0] + 0.1, y, z, hh, c.high, f == 0);
                }
            }
        }
        if f == 0 {
            for g in l.gates.iter() {
                if g.b == ANY {
                    let f0 = m.seat(g.mid, 0.0, 0.0, 0);
                    m.steps(Mat::Stone, -0.95, 0.95, g.pos - 0.2, 0.0, base, 0.3, if base > 0.2 { 2 } else { 1 });
                    if full && st.hood {
                        porch(m, g.pos, base);
                    } else if full && h.look == Look::Modern {
                        m.el(Kind::Roof, "canopy");
                        m.cube(Mat::DarkMetal, -1.1, g.pos - 1.15, base + 2.5, 1.1, g.pos - 0.17, base + 2.58);
                        m.cube(Mat::Lamp, -0.09, g.pos - 0.6, base + 2.485, 0.09, g.pos - 0.42, base + 2.5);
                    }
                    m.frame = f0;
                }
            }
        }
        z += hh;
    }
    m.lining = None;
    m.storey = n as i32 - 1;
    let top = roofs(m, st, [x0, y0, x1, y1], &p.floors[n - 1].pins.holes, h, z);
    top
}

/// Measures the plan against dwelling rules that need its doors.
fn measure(m: &mut Model, l: &Layout, p: &Plans, f: usize) {
    for g in l.gates.iter() {
        if g.b == ANY || l.rooms[g.b].want.zone == Zone::Void {
            continue;
        }
        let (from, to) = (l.rooms[g.a].want, l.rooms[g.b].want);
        let owned = to.only == g.a;
        let bad = !owned && (from.zone == Zone::Private || from.zone == Zone::Wet);
        m.check("home.through", if bad { 0.0 } else { 1.0 }, 1.0, false);
    }
    for r in l.rooms.iter() {
        let (x, y) = (r.r[2] - r.r[0], r.r[3] - r.r[1]);
        if r.want.zone == Zone::Pass {
            m.check("home.hall", min(x, y) - 0.15, 0.914, false);
        }
        if r.want.name == "living room" || r.want.name == "great room" {
            m.check("home.living", x * y, 11.15, false);
        }
    }
    let mut near = false;
    for k in 0..p.floors.len() {
        if k + 1 >= f && k <= f + 1 {
            for r in p.floors[k].rooms.iter() {
                near = near || (r.want.zone == Zone::Wet && r.want.only == ANY);
            }
        }
    }
    for i in 0..l.rooms.len() {
        if l.rooms[i].want.zone != Zone::Private {
            continue;
        }
        let mut own = false;
        for r in l.rooms.iter() {
            own = own || (r.want.only == i && r.want.zone == Zone::Wet);
        }
        m.check("home.wc", if near || own { 1.0 } else { 0.0 }, 1.0, false);
    }
}

/// Paving, planting and water in the open part of a plan.
fn yard(m: &mut Model, v: [f64; 4], p: &Plans, h: &Home, base: f64, rng: &mut Rng) {
    let name = {
        let mut s = "garden";
        for r in p.floors[0].rooms.iter() {
            if r.want.zone == Zone::Void {
                s = r.want.name;
            }
        }
        s
    };
    let (cx, cy) = ((v[0] + v[2]) / 2.0, (v[1] + v[3]) / 2.0);
    let (w, d) = (v[2] - v[0], v[3] - v[1]);
    m.el(Kind::Terrain, name);
    if h.shape == Shape::Court {
        m.cube(if h.look == Look::Roman { Mat::Mosaic } else { Mat::Paving }, v[0], v[1], -0.3, v[2], v[3], base - 0.03);
        if h.look == Look::Roman {
            // The impluvium, which gathers rain from the open roof.
            m.el(Kind::Ornament, "impluvium");
            let (a, b) = (w * 0.22, d * 0.25);
            m.cube(Mat::Marble, cx - a - 0.2, cy - b - 0.2, base - 0.03, cx + a + 0.2, cy + b + 0.2, base + 0.08);
            m.cube(Mat::Water, cx - a, cy - b, base, cx + a, cy + b, base + 0.085);
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                m.column(Mat::Marble, cx + sx * (a + 0.45), cy + sy * (b + 0.45), base, h.high - 0.2, 0.36, 1);
            }
        } else if m.lod == 0 {
            m.tree(cx + w * 0.2, cy + d * 0.15, base - 0.05, min(5.0, h.high * 1.5), 0, rng);
            m.el(Kind::Furniture, "planters");
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
                let (x, y) = (cx + sx * (w / 2.0 - 0.8), cy + sy * (d / 2.0 - 0.8));
                m.lathe(Mat::ClayTile, x, y, &[(0.0, base), (0.2, base), (0.28, base + 0.45), (0.25, base + 0.45), (0.0, base + 0.4)], 16, 0.0, TAU, 1);
                m.dome(Mat::Leaf, x, y, base + 0.4, 0.42, 0.0, 10);
            }
        }
    } else if h.today && m.lod == 0 {
        m.cube(Mat::Paving, v[0], v[1], -0.3, v[2], v[3], base - 0.05);
        if w > 4.0 && d > 3.4 {
            m.el(Kind::Furniture, "garden furniture");
            let f = m.seat(cx - 0.9, cy - 0.45, base - 0.05, 0);
            m.cube(Mat::Timber, 0.0, 0.0, 0.7, 1.8, 0.9, 0.74);
            for (x, y) in [(0.08, 0.08), (1.65, 0.08), (0.08, 0.75), (1.65, 0.75)] {
                m.cube(Mat::DarkMetal, x, y, 0.0, x + 0.07, y + 0.07, 0.7);
            }
            for y in [-0.45, 1.05] {
                m.cube(Mat::Timber, 0.05, y, 0.4, 1.75, y + 0.32, 0.45);
                for x in [0.15, 1.58] {
                    m.cube(Mat::DarkMetal, x, y + 0.05, 0.0, x + 0.06, y + 0.27, 0.4);
                }
            }
            m.frame = f;
        }
    } else {
        m.cube(Mat::Grass, v[0], v[1], -0.3, v[2], v[3], 0.02);
    }
}

fn porch(m: &mut Model, y0: f64, base: f64) {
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

/// Oak posts and rails that show on both faces of an old inside wall.
fn studs(m: &mut Model, a: V2, b: V2, z: f64, h: f64, opens: &[Open]) {
    let l = along(a, b);
    m.el(Kind::Beam, "timber studs");
    m.block(Mat::DarkTimber, &l, 0.0, l.l, -0.08, 0.08, z + h - 0.16, z + h);
    let n = max(1.0, (l.l / 0.8).floor()) as usize;
    for i in 0..n + 1 {
        let u = limit(l.l * i as f64 / n as f64, 0.07, l.l - 0.07);
        let mut free = true;
        for o in opens.iter() {
            free = free && (u + 0.09 < o.u - o.w / 2.0 || u - 0.09 > o.u + o.w / 2.0);
        }
        if free {
            m.block(Mat::DarkTimber, &l, u - 0.07, u + 0.07, -0.08, 0.08, z, z + h - 0.16);
        }
    }
}

/// Ceilings, skirting, beams and furniture of one storey.
fn inside(m: &mut Model, h: &Home, l: &Layout, f: usize, z: f64, clear: f64, o: [f64; 4], over: bool, rng: &mut Rng) {
    let old = h.look == Look::Medieval;
    for i in 0..l.rooms.len() {
        let r = l.rooms[i];
        if r.want.zone == Zone::Void {
            continue;
        }
        let q = r.r;
        let mut hole: Vec<[f64; 4]> = Vec::new();
        let is_core = l.pins.core.is_some() && i == l.rooms.len() - 1 - l.pins.holes.len();
        if let (Some(c), true, true) = (&l.pins.core, is_core, over) {
            let e = c.r;
            let a = if c.up { if c.high { e[2] - STAIR_WIDE - 0.09 } else { e[0] + 0.09 } } else if c.high { e[3] - STAIR_WIDE - 0.09 } else { e[1] + 0.09 };
            hole.push(if c.up { [a, e[1] + LANDING, a + STAIR_WIDE, e[1] + LANDING + c.run] } else { [e[0] + LANDING, a, e[0] + LANDING + c.run, a + STAIR_WIDE] });
        }
        m.el(Kind::Slab, "ceiling");
        let zc = z + clear;
        deck(m, if old { Mat::Timber } else { Mat::Ceiling }, q, zc - 0.015, zc, &hole);
        let (rw, rd) = (q[2] - q[0], q[3] - q[1]);
        if (old || h.look == Look::Chinese) && !is_core {
            m.el(Kind::Beam, "ceiling beams");
            let across = rw < rd;
            let long = if across { rd } else { rw };
            let n = max(1.0, (long / 0.75).floor()) as usize;
            for k in 0..n {
                let u = long * (k as f64 + 0.5) / n as f64;
                if across {
                    m.cube(Mat::DarkTimber, q[0] + 0.07, q[1] + u - 0.07, zc - 0.17, q[2] - 0.07, q[1] + u + 0.07, zc - 0.015);
                } else {
                    m.cube(Mat::DarkTimber, q[0] + u - 0.07, q[1] + 0.07, zc - 0.17, q[0] + u + 0.07, q[3] - 0.07, zc - 0.015);
                }
            }
        } else if min(rw, rd) > h.fabric.span && !is_core {
            // The room is wider than a floor beam reaches, so a girder helps.
            m.el(Kind::Beam, "girder");
            if rw < rd {
                m.cube(Mat::Ceiling, (q[0] + q[2]) / 2.0 - 0.13, q[1], zc - 0.26, (q[0] + q[2]) / 2.0 + 0.13, q[3], zc - 0.015);
            } else {
                m.cube(Mat::Ceiling, q[0], (q[1] + q[3]) / 2.0 - 0.13, zc - 0.26, q[2], (q[1] + q[3]) / 2.0 + 0.13, zc - 0.015);
            }
        }
        let mut ways = Vec::new();
        for g in l.gates.iter() {
            if g.a == i || g.b == i {
                ways.push((g.up, g.pos, g.mid, g.w));
            }
        }
        let e = 1e-5;
        let mut out = [q[1] < o[1] + e, q[2] > o[2] - e, q[3] > o[3] - e, q[0] < o[0] + e];
        for v in l.pins.holes.iter() {
            if let Some(s) = shared(&q, v) {
                let k = if s.up { if s.pos > (q[0] + q[2]) / 2.0 { 1 } else { 3 } } else if s.pos > (q[1] + q[3]) / 2.0 { 2 } else { 0 };
                out[k] = true;
            }
        }
        let mut room = Room::new(q, z, clear - 0.015, out, ways, h.look);
        if is_core {
            let c = l.pins.core.unwrap();
            let e = c.r;
            let a = if c.up { if c.high { e[2] - STAIR_WIDE - 0.09 } else { e[0] + 0.09 } } else if c.high { e[3] - STAIR_WIDE - 0.09 } else { e[1] + 0.09 };
            room.bar_off(if c.up { [a, e[1] + LANDING - 0.3, a + STAIR_WIDE, e[1] + LANDING + c.run + 0.3] } else { [e[0] + LANDING - 0.3, a, e[0] + LANDING + c.run + 0.3, a + STAIR_WIDE] });
        }
        // The shell of the room — skirting, cornice, panelling, ceiling and
        // floor pattern — is drawn by furnish, which knows the whole room.
        let _ = old;
        furnish(m, r.want.name, &mut room, rng);
    }
    let _ = f;
}

/// Roofs a plan with a hole in it as wings, each along its length.
fn way_out(q: usize) -> V2 {
    [p2(0.0, -1.0), p2(1.0, 0.0), p2(0.0, 1.0), p2(-1.0, 0.0)][q]
}

/// Whether a wall belongs to a volume in the second cladding. Walls of one
/// recess agree, because the choice hangs on the storey and the depth.
fn accent(r: &Run, f: usize, salt: f64) -> bool {
    let k = ((r.pos * 3.7 + salt * 11.3 + f as f64 * 5.1) * 0.61803).floor() as i64;
    k.rem_euclid(5) < 2
}

/// A wall with a door for cars, in level panels.
pub fn garage_door(m: &mut Model, st: &Style, a: V2, b: V2, z: f64, h: f64) {
    let l = along(a, b);
    let w = if l.l > 5.7 { 5.0 } else { min(2.7, l.l - 0.5) };
    let head = 2.3;
    m.wall(Kind::Wall, st.ground, a, b, z, h, 0.36, &[void(l.l / 2.0, w, 0.0, head, Top::Flat)]);
    m.el(Kind::Door, "garage door");
    let (u0, u1) = (l.l / 2.0 - w / 2.0, l.l / 2.0 + w / 2.0);
    let mat = if st.trim == Mat::Whitewash || st.trim == Mat::Limestone { Mat::Whitewash } else { m.sash };
    for i in 0..5 {
        let z0 = z + head * i as f64 / 5.0;
        m.block(mat, &l, u0, u1, -0.02, 0.03, z0 + 0.006, z0 + head / 5.0 - 0.006);
    }
    m.block(Mat::DarkMetal, &l, u0, u1, -0.03, 0.0, z, z + head);
}

/// What happens between two storeys: roof terraces with guards, soffits
/// under rooms that reach out, and columns where they reach too far.
fn level(m: &mut Model, st: &Style, h: &Home, p: &Plans, f: usize, z: f64, slab: f64, base: f64, rng: &mut Rng) {
    let o = [-p.w / 2.0, -p.d / 2.0, p.w / 2.0, p.d / 2.0];
    let (low, now) = (&p.floors[f - 1].pins.holes, &p.floors[f].pins.holes);
    // 1 open over rooms, 2 rooms over rooms, 3 rooms over open air.
    let mut paint: Vec<(R, u8)> = vec![(o, 2)];
    for v in low.iter() {
        paint.push((*v, 3));
    }
    for v in now.iter() {
        paint.push((*v, 1));
    }
    for v in low.iter() {
        for w in now.iter() {
            let i = [max(v[0], w[0]), max(v[1], w[1]), min(v[2], w[2]), min(v[3], w[3])];
            if i[2] > i[0] + 1e-6 && i[3] > i[1] + 1e-6 {
                paint.push((i, 0));
            }
        }
    }
    let map = Map::new(&paint);
    let glass = st.ratio > 0.5 && st.sill < 0.5;
    for t in map.tiles(2).iter() {
        let mut access = false;
        for g in p.floors[f].gates.iter() {
            if g.b == ANY || p.floors[f].rooms[g.b].want.zone != Zone::Void {
                continue;
            }
            let (x, y) = if g.up { (g.pos, g.mid) } else { (g.mid, g.pos) };
            access = access || gap(t, x, y) < 0.05;
        }
        let _ = access;
        m.el(Kind::Slab, "terrace");
        m.cube(Mat::Concrete, t[0], t[1], z - slab, t[2], t[3], z - 0.07);
        m.cube(if glass && (f + p.w as usize) % 2 == 0 { Mat::Timber } else { Mat::Paving }, t[0], t[1], z - 0.07, t[2], t[3], z - 0.02);
        if m.lod == 0 && t[2] - t[0] > 2.6 && t[3] - t[1] > 2.6 {
            terrace_set(m, *t, z - 0.02, rng);
        }
    }
    for e in map.edges(2, 1).iter() {
        let (a, b) = e.ends();
        if glass {
            let l = along(a, b);
            m.el(Kind::Railing, "guard");
            m.check("guard.height", 1.09, 1.067, false);
            m.block(st.wall, &l, -0.185, l.l + 0.185, -0.02, 0.187, z - slab - 0.02, z + 0.06);
            m.block(Mat::Glass, &l, 0.0, l.l, 0.06, 0.08, z + 0.06, z + 1.05);
            m.block(Mat::DarkMetal, &l, -0.03, l.l + 0.03, 0.05, 0.09, z + 1.05, z + 1.09);
        } else {
            m.wall(Kind::Wall, st.wall, a, b, z - 0.02, 1.09, 0.25, &[]);
            m.el(Kind::Ornament, "coping");
            m.block(st.trim, &along(a, b), -0.16, dist2(a, b) + 0.16, -0.16, 0.16, z + 1.07, z + 1.12);
        }
    }
    let over = map.tiles(8);
    let held = map.tiles(4);
    for t in over.iter() {
        m.el(Kind::Slab, "soffit");
        m.cube(if h.look == Look::Modern { Mat::Timber } else { Mat::Ceiling }, t[0], t[1], z - slab - 0.03, t[2], t[3], z - slab);
    }
    for e in map.edges(8, 1).iter() {
        let (a, b) = e.ends();
        m.block(st.wall, &along(a, b), -0.18, dist2(a, b) + 0.18, -0.1, 0.18, z - slab - 0.03, z);
    }
    // A slab of the span can reach out by some 0.45 of it.
    let reach = h.fabric.span * 0.45;
    let mut posts: Vec<V2> = Vec::new();
    for t in over.iter() {
        for (x, y) in [(t[0] + 0.15, t[1] + 0.15), (t[2] - 0.15, t[1] + 0.15), (t[2] - 0.15, t[3] - 0.15), (t[0] + 0.15, t[3] - 0.15)] {
            let mut d = 1.0e9;
            for k in held.iter() {
                d = min(d, gap(k, x, y));
            }
            for q in posts.iter() {
                d = min(d, dist2(*q, p2(x, y)) * 0.9);
            }
            if d > reach {
                posts.push(p2(x, y));
            }
        }
    }
    let hh = h.high;
    for q in posts.iter() {
        // Down to the first floor that has a room there, or to the ground.
        let mut k = f as i32 - 1;
        let mut foot = z - hh;
        while k > 0 {
            let mut open = false;
            for v in p.floors[k as usize - 1].pins.holes.iter() {
                open = open || gap(v, q.x, q.y) < 1e-9;
            }
            if !open {
                break;
            }
            k -= 1;
            foot -= hh;
        }
        let foot = if k <= 0 { foot - base } else { foot };
        m.el(Kind::Column, "post");
        if h.fabric.span > 5.2 {
            m.drum(if st.ratio > 0.5 { Mat::DarkMetal } else { st.trim }, q.x, q.y, 0.08, foot, z - slab, 14);
        } else {
            m.bar(Mat::Timber, p3(q.x, q.y, foot), p3(q.x, q.y, z - slab), 0.2, 0.2);
        }
    }
}

/// Seats, a table or planters on a terrace, as it has room for.
pub fn terrace_set(m: &mut Model, t: R, z: f64, rng: &mut Rng) {
    let (w, d) = (t[2] - t[0], t[3] - t[1]);
    m.el(Kind::Furniture, "planter");
    let n = 1 + rng.below(3);
    for i in 0..n {
        let c = [(t[0] + 0.55, t[1] + 0.55), (t[2] - 0.55, t[3] - 0.55), (t[2] - 0.55, t[1] + 0.55)][i];
        m.cube(Mat::Concrete, c.0 - 0.24, c.1 - 0.24, z, c.0 + 0.24, c.1 + 0.24, z + 0.45);
        m.tuft(c.0, c.1, z + 0.43, rng.range(0.5, 0.9), 60, Mat::Leaf, rng);
    }
    let (cx, cy) = ((t[0] + t[2]) / 2.0, (t[1] + t[3]) / 2.0);
    m.el(Kind::Furniture, "terrace seat");
    let along_x = w > d;
    let f = m.seat(cx, cy, z, if along_x { 0 } else { 1 });
    m.cube(Mat::Oak, -0.55, -0.3, 0.3, 0.55, 0.3, 0.34);
    for (x, y) in [(-0.5, -0.25), (0.44, -0.25), (-0.5, 0.19), (0.44, 0.19)] {
        m.cube(Mat::DarkMetal, x, y, 0.0, x + 0.06, y + 0.06, 0.3);
    }
    if min(w, d) > 3.4 {
        for y in [-1.45, 0.75] {
            m.cube(Mat::DarkMetal, -0.9, y, 0.12, 0.9, y + 0.7, 0.2);
            crate::furnish::soft(m, Mat::Linen, p3(-0.88, y + 0.02, 0.2), p3(0.88, y + 0.68, 0.4), 0.05, 0.01);
            let k = if y < 0.0 { y - 0.08 } else { y + 0.62 };
            crate::furnish::soft(m, Mat::Linen, p3(-0.88, k, 0.36), p3(0.88, k + 0.16, 0.74), 0.05, 0.01);
        }
    }
    m.frame = f;
}

/// Roofs over any outline. Flat ones follow it; pitched ones run a ridge
/// along each wing and meet in valleys.
fn roofs(m: &mut Model, st: &Style, o: [f64; 4], voids: &Vec<[f64; 4]>, h: &Home, z: f64) -> f64 {
    if voids.is_empty() {
        return put_roof(m, st, o[0], o[1], o[2], o[3], z);
    }
    let mut paint: Vec<(R, u8)> = vec![(o, 1)];
    for v in voids.iter() {
        paint.push((*v, 0));
    }
    let map = Map::new(&paint);
    if st.cover == Cover::Eaves || st.cover == Cover::Flat {
        let far = if st.cover == Cover::Eaves { 1.05 } else { 0.18 };
        let wide = grown(&map.tiles(2), far);
        m.el(Kind::Roof, "roof slab");
        for t in wide.tiles(2).iter() {
            if st.cover == Cover::Eaves {
                m.cube(Mat::Timber, t[0], t[1], z, t[2], t[3], z + 0.04);
                m.cube(Mat::DarkMetal, t[0], t[1], z + 0.04, t[2], t[3], z + 0.3);
                m.cube(Mat::Granite, t[0], t[1], z + 0.3, t[2], t[3], z + 0.33);
            } else {
                m.cube(Mat::Concrete, t[0], t[1], z, t[2], t[3], z + 0.3);
            }
        }
        for e in wide.edges(2, 1).iter() {
            if st.cover == Cover::Eaves {
                let (a, b) = e.ends();
                m.block(Mat::DarkMetal, &along(a, b), 0.0, dist2(a, b), -0.12, 0.0, z + 0.3, z + 0.37);
            }
        }
        if st.cover == Cover::Eaves {
            return z + 0.37;
        }
        for e in map.edges(2, 1).iter() {
            let (a, b) = e.ends();
            m.wall(Kind::Wall, st.wall, a, b, z + 0.3, 0.75, 0.25, &[]);
            m.el(Kind::Ornament, "coping");
            m.block(st.trim, &along(a, b), -0.16, dist2(a, b) + 0.16, -0.16, 0.16, z + 1.03, z + 1.09);
        }
        return z + 1.09;
    }
    if let Cover::Shell(sort, mat) = st.cover {
        return crate::dwell::shell(m, st, sort, mat, &map.tiles(2), z);
    }
    let mut top = z;
    let g = 0.18;
    for r in map.wings(2).iter() {
        let up = r[3] - r[1] > r[2] - r[0];
        let t = match st.cover {
            Cover::Song => m.song_roof(Mat::Slate, r[0] - 0.8, r[1] - 0.8, r[2] + 0.8, r[3] + 0.8, z + 0.15, 0.28, 0.4, 0.0),
            Cover::Mansard => m.mansard(st.wall, r[0] - g, r[1] - g, r[2] + g, r[3] + g, z, 3.0, 2.6),
            Cover::Hip(mat, slope) if h.shape == Shape::Free => m.hip(mat, r[0] - g, r[1] - g, r[2] + g, r[3] + g, z, slope, 0.5),
            Cover::Gable(mat, slope) | Cover::Hip(mat, slope) => {
                let thick = if mat == Mat::Thatch { 0.42 } else { 0.18 };
                if up {
                    let f = m.seat(0.0, 0.0, 0.0, 1);
                    let t = m.gable(mat, st.wall, r[1] - g, -r[2] - g, r[3] + g, -r[0] + g, z, slope, 0.4, thick);
                    m.frame = f;
                    t
                } else {
                    m.gable(mat, st.wall, r[0] - g, r[1] - g, r[2] + g, r[3] + g, z, slope, 0.4, thick)
                }
            }
            _ => z,
        };
        top = max(top, t);
    }
    top
}


/// A named kind of house, ready to plan. `size` is the plot width.
pub fn preset(id: &str, size: f64, beds: usize, baths: usize, floors: usize, extra: &Vec<Want>, fab: Fabric) -> Home {
    let list = |v: &[(&str, f64)]| -> Vec<Want> {
        let mut o = Vec::new();
        for (n, a) in v.iter() {
            o.push(if *a > 0.0 { sized(n, *a) } else { want(n) });
        }
        o
    };
    let mut h = Home {
        floors: Vec::new(), shape: Shape::Block, flow: Flow::Hall, width: size, hole: 0.2, hole_name: "garden", row: false,
        look: Look::Modern, fabric: fab, stair_room: "hall", high: 2.95, squeeze: 1.0, today: true, lift: false,
    };
    match id {
        "luxury" => {
            let mut all = extra.clone();
            for n in ["home cinema", "gym", "spa", "wine cellar", "garage"] {
                all.push(want(n));
            }
            h.floors = program(beds, baths, floors, &all, true);
            h.shape = Shape::Free;
            h.hole = 0.3;
            h.hole_name = "terrace";
            h.high = 3.3;
        }
        "hall-house" => {
            // Service end, cross passage, open hall and a parlour with the solar above.
            h.floors = vec![
                list(&[("cross passage", 0.0), ("great hall", 0.0), ("buttery", 0.0), ("medieval pantry", 0.0), ("medieval kitchen", 0.0), ("chamber", 12.0)]),
            ];
            if floors > 1 {
                h.floors.push(list(&[("solar", 0.0), ("chamber", 0.0), ("chamber", 0.0), ("chapel", 0.0), ("store", 7.0)]));
                h.floors[0][0] = sized("store", 5.0);
                h.stair_room = "cross passage";
            }
            h.flow = Flow::Enfilade;
            h.look = Look::Medieval;
            h.today = false;
            h.high = 3.2;
        }
        "burgess-house" => {
            // A trader's house: shop to the street, living above.
            h.floors = vec![list(&[("shop", 22.0), ("workshop", 0.0), ("medieval kitchen", 0.0), ("store", 0.0)])];
            h.floors.push(list(&[("hearth room", 26.0), ("chamber", 0.0), ("medieval pantry", 5.0)]));
            for _ in 2..floors {
                h.floors.push(list(&[("chamber", 16.0), ("chamber", 0.0), ("loft chamber", 0.0)]));
            }
            h.flow = Flow::Enfilade;
            h.row = true;
            h.look = Look::Medieval;
            h.today = false;
            h.high = 2.95;
        }
        "byre-house" => {
            h.floors = vec![list(&[("cross passage", 0.0), ("hearth room", 0.0), ("byre", 0.0), ("chamber", 0.0), ("medieval pantry", 6.0)])];
            h.flow = Flow::Enfilade;
            h.look = Look::Medieval;
            h.today = false;
            h.high = 2.7;
        }
        "domus" => {
            h.floors = vec![list(&[("fauces", 0.0), ("taberna", 0.0), ("taberna", 0.0), ("tablinum", 0.0), ("triclinium", 0.0), ("triclinium", 16.0),
                ("cubiculum", 0.0), ("cubiculum", 0.0), ("cubiculum", 0.0), ("cubiculum", 0.0), ("culina", 0.0)])];
            h.flow = Flow::Court;
            h.shape = Shape::Court;
            h.hole = 0.22;
            h.hole_name = "court";
            h.look = Look::Roman;
            h.today = false;
            h.high = 4.0;
        }
        "siheyuan" => {
            h.floors = vec![list(&[("gatehouse", 0.0), ("reception hall", 0.0), ("ancestral hall", 0.0), ("wing room", 0.0), ("wing room", 0.0),
                ("wing room", 0.0), ("wing room", 0.0), ("study", 0.0), ("kitchen", 12.0), ("store", 7.0)])];
            h.flow = Flow::Court;
            h.shape = Shape::Court;
            h.hole = 0.3;
            h.hole_name = "court";
            h.look = Look::Chinese;
            h.today = false;
            h.high = 3.4;
        }
        "shotgun" => {
            h.floors = vec![list(&[("living room", 18.0), ("bedroom", 0.0), ("bedroom", 0.0), ("bathroom", 0.0), ("kitchen", 12.0)])];
            h.flow = Flow::Enfilade;
            h.width = min(size, 4.4);
            h.today = false;
            h.look = Look::Classic;
        }
        "farmhouse" => {
            h.floors = program(beds, baths, floors, extra, false);
            h.shape = Shape::Free;
            h.hole = 0.24;
            h.look = Look::Classic;
        }
        "student-house" => {
            // En suite bedrooms around shared rooms.
            let mut all = list(&[("reception", 0.0), ("common room", 0.0), ("study room", 0.0), ("gym", 0.0), ("laundry", 0.0), ("home cinema", 0.0), ("toilet", 0.0)]);
            for w in extra.iter() {
                all.push(*w);
            }
            h.floors = vec![all];
            for _ in 1..max(2.0, floors as f64) as usize {
                let mut up = list(&[("shared kitchen", 0.0)]);
                up.push(corridor(1.4));
                for _ in 0..6 {
                    let at = up.len();
                    up.push(want("study bedroom"));
                    up.push(Want { only: at, area: 3.8, least: 3.0, narrow: 1.4, ..want("en suite") });
                }
                h.floors.push(up);
            }
            h.shape = Shape::Free;
            h.hole = 0.2;
            h.hole_name = "terrace";
            h.high = 3.2;
            h.lift = true;
        }
        _ => {
            h.floors = program(beds, baths, floors, extra, false);
            h.shape = Shape::Free;
            h.hole = 0.24;
            h.hole_name = "terrace";
        }
    }
    h
}


