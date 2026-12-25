//! Rules of the outside: how much of a wall is glass and which way it looks,
//! how openings line up and what stands between them, the base, the middle
//! and the top of a wall, and then the roof, its pitch, its eaves, its
//! gutters and what comes through it.

use crate::canon::{Pen, DOWN, UP};
use crate::math::*;
use crate::works::*;

/// Which way a hole looks, in quarters: 0 north, 1 east, 2 south, 3 west.
fn face(w: &Works, h: usize) -> usize {
    (w.walls[w.holes[h].wall].facing() / 90.0 + 0.5) as usize % 4
}

/// Where a hole sits along its facade, measured in the world.
fn along(w: &Works, h: usize) -> f64 {
    let wall = &w.walls[w.holes[h].wall];
    let at = wall.at(w.holes[h].s);
    if face(w, h) % 2 == 0 {
        at.x
    } else {
        at.y
    }
}

/// Every window of a storey.
fn windows(w: &Works, storey: usize) -> Vec<usize> {
    (0..w.holes.len())
        .filter(|i| {
            let h = &w.holes[*i];
            h.glazed && w.walls[h.wall].outer && w.walls[h.wall].storey == storey
        })
        .collect()
}

pub fn add(book: &mut Vec<crate::canon::Canon>) {
    let mut p = Pen::new(book, "Facade");

    p.habit(
        "skin.glass.south",
        "The sunny face carries most of the glass, but not so much that the house cooks in summer",
        0.18,
        0.45,
        "share of the wall",
        "Convention; passive solar guidance commonly puts 25 to 40 percent of glass on the sun side. Recalled, no authority read. IECC C402.4.1 sets a limit for other buildings that was not read",
        |w| {
            let v = w.window_wall(2);
            if v <= 0.0 {
                Vec::new()
            } else {
                vec![v]
            }
        },
        |w| {
            for i in 0..w.holes.len() {
                if face(w, i) == 2 {
                    w.holes[i].w *= 2.4;
                }
            }
        },
    );

    p.habit(
        "skin.glass.north",
        "The cold face carries little glass",
        0.0,
        0.22,
        "share of the wall",
        "Convention after passive design guidance; recalled, no authority read",
        |w| {
            let v = w.window_wall(0);
            if v <= 0.0 {
                Vec::new()
            } else {
                vec![v]
            }
        },
        |w| {
            for i in 0..w.holes.len() {
                if face(w, i) == 0 {
                    w.holes[i].w *= 3.0;
                    w.holes[i].sill = 0.1;
                }
            }
        },
    );

    p.habit(
        "skin.glass.sides",
        "The faces that take the low morning and evening sun carry a middling amount of glass",
        0.0,
        0.32,
        "share of the wall",
        "Convention; east and west glass is the hardest to shade. Recalled, no authority read",
        |w| vec![w.window_wall(1), w.window_wall(3)].into_iter().filter(|v| *v > 0.0).collect(),
        |w| {
            for i in 0..w.holes.len() {
                if face(w, i) == 1 {
                    w.holes[i].w *= 3.0;
                }
            }
        },
    );

    p.habit(
        "skin.align",
        "A window on an upper storey stands over one below it, or over the wall between two",
        DOWN,
        0.25,
        "m out of line",
        "Convention; openings that wander about a wall are the first thing that makes a drawing look invented. Alberti, On the Art of Building III and VII, asks for openings to answer one another. Recalled, not re-read",
        |w| {
            let mut out = Vec::new();
            for a in windows(w, 1) {
                let fa = face(w, a);
                let x = along(w, a);
                let mut near = 1.0e9;
                for b in windows(w, 0) {
                    if face(w, b) != fa {
                        continue;
                    }
                    let d = x - along(w, b);
                    near = min(near, if d < 0.0 { -d } else { d });
                }
                if near < 1.0e8 {
                    out.push(near);
                }
            }
            out
        },
        |w| {
            for i in 0..w.holes.len() {
                if w.walls[w.holes[i].wall].storey == 1 {
                    w.holes[i].s += 0.9;
                }
            }
        },
    );

    p.habit(
        "skin.corner",
        "There is solid wall at the corner of the house, because that is where it is held up and where it is seen",
        0.45,
        UP,
        "m of wall to the corner",
        "Convention; a window run into a corner leaves nothing to carry the floor and reads as a drawing rather than a building. No authority read",
        |w| {
            let mut out = Vec::new();
            for i in 0..w.holes.len() {
                let wall = &w.walls[w.holes[i].wall];
                if !wall.outer {
                    continue;
                }
                let h = &w.holes[i];
                out.push(min(h.s - h.w / 2.0, wall.len() - h.s - h.w / 2.0));
            }
            out
        },
        |w| {
            if let Some(i) = (0..w.holes.len()).find(|i| w.walls[w.holes[*i].wall].outer) {
                w.holes[i].s = w.holes[i].w / 2.0 + 0.05;
            }
        },
    );

    p.eng(
        "skin.pier",
        "Between two openings there is a pier wide enough to carry what is over them",
        0.44,
        UP,
        "m",
        "Convention after the usual least pier in brickwork of two bricks, 440 mm; the strength check itself is hold.rs. Recalled, no code text read",
        |w| {
            let mut out = Vec::new();
            for wall in 0..w.walls.len() {
                if !w.walls[wall].outer {
                    continue;
                }
                let mut hs: Vec<usize> = w.holes_in(wall);
                hs.sort_by(|a, b| w.holes[*a].s.partial_cmp(&w.holes[*b].s).unwrap_or(core::cmp::Ordering::Equal));
                for k in 1..hs.len() {
                    let (a, b) = (&w.holes[hs[k - 1]], &w.holes[hs[k]]);
                    out.push(b.s - b.w / 2.0 - (a.s + a.w / 2.0));
                }
            }
            out
        },
        |w| {
            let n = w.holes.len();
            if n > 1 {
                let wall = w.holes[0].wall;
                let s = w.holes[0].s + w.holes[0].w / 2.0 + 0.1;
                w.holes[1].wall = wall;
                w.holes[1].s = s + w.holes[1].w / 2.0;
            }
        },
    );

    p.eng(
        "skin.openings.sum",
        "Openings do not eat so much of a bearing wall that nothing is left to carry the house",
        DOWN,
        0.5,
        "share of the wall length",
        "Convention; the strength of what is left is checked by hold.rs. Recalled, no code text read",
        |w| {
            (0..w.walls.len())
                .filter(|i| w.walls[*i].outer && w.walls[*i].bears)
                .map(|i| {
                    let cut: f64 = w.holes_in(i).iter().map(|h| w.holes[*h].w).sum();
                    cut / max(w.walls[i].len(), 1e-6)
                })
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                w.holes[i].w *= 2.2;
            }
        },
    );

    p.habit(
        "skin.bay",
        "The openings of a face keep a regular beat, so the wall reads as built rather than punched at random",
        DOWN,
        0.45,
        "m of wander in the beat",
        "Convention after the regular bays of every traditional facade; Alberti and Palladio both set out openings in equal intervals. Recalled, not re-read",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                for q in 0..4 {
                    let mut xs: Vec<f64> = windows(w, s).into_iter().filter(|h| face(w, *h) == q).map(|h| along(w, h)).collect();
                    if xs.len() < 3 {
                        continue;
                    }
                    for i in 1..xs.len() {
                        let mut j = i;
                        while j > 0 && xs[j - 1] > xs[j] {
                            xs.swap(j - 1, j);
                            j -= 1;
                        }
                    }
                    let gaps: Vec<f64> = (1..xs.len()).map(|i| xs[i] - xs[i - 1]).collect();
                    let mean: f64 = gaps.iter().sum::<f64>() / gaps.len() as f64;
                    let mut worst: f64 = 0.0;
                    for g in gaps.iter() {
                        let d = g - mean;
                        worst = max(worst, if d < 0.0 { -d } else { d });
                    }
                    out.push(worst);
                }
            }
            out
        },
        |w| {
            let n = w.holes.len();
            for i in 0..n {
                if i % 2 == 0 {
                    w.holes[i].s += 0.8;
                }
            }
        },
    );

    p.habit(
        "skin.head.align",
        "The heads of the windows of one storey stand at one height",
        DOWN,
        0.03,
        "m",
        "Convention; the line of the heads is what holds a facade together, and a lintel course is laid level anyway. No authority read",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                let hs = windows(w, s);
                if hs.len() < 2 {
                    continue;
                }
                let mean: f64 = hs.iter().map(|h| w.holes[*h].head).sum::<f64>() / hs.len() as f64;
                for h in hs.iter() {
                    let d = w.holes[*h].head - mean;
                    out.push(if d < 0.0 { -d } else { d });
                }
            }
            out
        },
        |w| {
            if let Some(i) = (0..w.holes.len()).find(|i| w.holes[*i].glazed) {
                w.holes[i].head -= 0.35;
            }
        },
    );

    p.habit(
        "skin.sill.align",
        "The sills of the windows of one storey stand at one height, unless the opening is a door to the garden",
        DOWN,
        0.05,
        "m",
        "Convention; no authority read",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                let hs: Vec<usize> = windows(w, s).into_iter().filter(|h| w.holes[*h].sill > 0.3).collect();
                if hs.len() < 2 {
                    continue;
                }
                let mean: f64 = hs.iter().map(|h| w.holes[*h].sill).sum::<f64>() / hs.len() as f64;
                for h in hs.iter() {
                    let d = w.holes[*h].sill - mean;
                    out.push(if d < 0.0 { -d } else { d });
                }
            }
            out
        },
        |w| {
            let hs: Vec<usize> = (0..w.holes.len()).filter(|i| w.holes[*i].glazed && w.holes[*i].sill > 0.3).collect();
            if let Some(i) = hs.first() {
                w.holes[*i].sill += 0.4;
            }
        },
    );

    p.habit(
        "skin.hierarchy",
        "The windows of the storey one lives on are at least as tall as those above them",
        0.0,
        UP,
        "m taller than the storey above",
        "Convention after the hierarchy of storeys in every classical facade, where the main floor is the tallest; Palladio and Alberti both build it in. Recalled, not re-read",
        |w| {
            let low = windows(w, 0);
            let high = windows(w, 1);
            if low.is_empty() || high.is_empty() {
                return Vec::new();
            }
            let a: f64 = low.iter().map(|h| w.holes[*h].high()).sum::<f64>() / low.len() as f64;
            let b: f64 = high.iter().map(|h| w.holes[*h].high()).sum::<f64>() / high.len() as f64;
            vec![a - b]
        },
        |w| {
            for i in 0..w.holes.len() {
                if w.holes[i].glazed && w.walls[w.holes[i].wall].storey == 0 {
                    w.holes[i].head -= 0.5;
                }
            }
        },
    );

    p.habit(
        "skin.window.upright",
        "A window of an ordinary house stands taller than it is wide",
        1.1,
        2.4,
        "high over wide",
        "Convention after the upright window of almost every traditional house, which follows from what a lintel will span and from how daylight reaches into a room. No authority read",
        |w| {
            (0..w.holes.len())
                .filter(|i| w.holes[*i].glazed && !w.holes[*i].door && w.walls[w.holes[*i].wall].outer)
                .map(|i| w.holes[i].high() / max(w.holes[i].w, 1e-6))
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                if w.holes[i].glazed {
                    w.holes[i].w = w.holes[i].high() * 2.5;
                }
            }
        },
    );

    p.habit(
        "skin.window.least",
        "No window is a slit",
        0.45,
        UP,
        "m wide",
        "Convention; no authority read",
        |w| (0..w.holes.len()).filter(|i| w.holes[*i].glazed).map(|i| w.holes[i].w).collect(),
        |w| {
            if let Some(i) = (0..w.holes.len()).find(|i| w.holes[*i].glazed) {
                w.holes[i].w = 0.25;
            }
        },
    );

    p.habit(
        "skin.window.head",
        "The head of a window is high enough to throw light to the back of the room",
        1.95,
        UP,
        "m above the floor",
        "Convention; daylight reaches about two and a half times the head height into a room. Recalled, no authority read",
        |w| {
            (0..w.holes.len())
                .filter(|i| w.holes[*i].glazed && !w.holes[*i].door)
                .map(|i| w.holes[i].head)
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                if w.holes[i].glazed {
                    w.holes[i].head = 1.7;
                }
            }
        },
    );

    p.habit(
        "skin.window.sill",
        "The sill of a window one sits beside is low enough to see the garden over and high enough to stand furniture under",
        0.6,
        1.15,
        "m above the floor",
        "Convention; a sill at about 850 mm clears a worktop and a radiator and lets somebody seated see out. Recalled, no authority read",
        |w| {
            (0..w.holes.len())
                .filter(|i| {
                    let h = &w.holes[*i];
                    h.glazed && !h.door && h.sill > 0.2 && h.room != OUT && w.rooms[h.room].job.habitable()
                })
                .map(|i| w.holes[i].sill)
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                if w.holes[i].glazed && w.holes[i].sill > 0.2 {
                    w.holes[i].sill = 1.4;
                }
            }
        },
    );

    p.eng(
        "skin.lintel.bear",
        "Every opening has a lintel over it that sits far enough on the wall at each end",
        0.1,
        UP,
        "m of bearing",
        "Convention; a lintel commonly bears 150 mm each end on brickwork, and hold.rs sizes it. Recalled, no code text read",
        |w| w.holes.iter().filter(|h| w.walls[h.wall].bears).map(|h| h.bear).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                h.bear = 0.04;
            }
        },
    );

    p.eng(
        "skin.lintel.depth",
        "The lintel is deep enough for its span",
        0.09,
        UP,
        "m",
        "The depths come from the pressed steel box lintels that hold.rs chooses; their capacities are our first sizing from commonly published tables, recalled not re-read",
        |w| w.holes.iter().filter(|h| w.walls[h.wall].bears).map(|h| h.lintel).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                h.lintel = 0.02;
            }
        },
    );

    p.eng(
        "skin.sill.throw",
        "Every window has a sill that throws the rain clear of the wall under it",
        0.025,
        UP,
        "m of projection",
        "Convention; a sill without a projection and a drip runs water down the wall and stains it. Recalled from building practice, no code text read",
        |w| w.holes.iter().filter(|h| h.glazed && w.walls[h.wall].outer).map(|h| h.sill_out).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                h.sill_out = 0.0;
            }
        },
    );

    p.eng(
        "skin.sill.drip",
        "The underside of the sill has a groove, so that the water drops off instead of running back under it",
        1.0,
        1.0,
        "yes",
        "Convention from building practice; without a drip the water tracks back along the soffit of the sill and into the wall. No code text read",
        |w| {
            w.holes
                .iter()
                .filter(|h| h.glazed && w.walls[h.wall].outer)
                .map(|h| if h.drip { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            for h in w.holes.iter_mut() {
                h.drip = false;
            }
        },
    );

    p.habit(
        "skin.reveal",
        "The window frame sits back in the thickness of the wall, so the opening has a shadow",
        0.05,
        0.16,
        "m",
        "Convention; a frame flush with the face is the single clearest mark of a drawing that was never built. In a cavity wall the frame sits behind the outer leaf anyway. No authority read",
        |w| w.holes.iter().filter(|h| w.walls[h.wall].outer).map(|h| h.reveal).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                h.reveal = 0.0;
            }
        },
    );
    p.mend(|w| {
        for h in w.holes.iter_mut() {
            if h.reveal < 0.05 {
                h.reveal = 0.07;
            }
        }
    });

    p.habit(
        "skin.frame.share",
        "The frame and the sash take a real share of the opening, because glass does not hold itself up",
        0.1,
        0.32,
        "share of the opening",
        "Convention; a timber casement takes about a fifth of its opening. Recalled, no authority read",
        |w| w.holes.iter().filter(|h| h.glazed).map(|h| h.frame).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                h.frame = 0.02;
            }
        },
    );

    p.habit(
        "skin.base",
        "The wall has a base: a plinth of its own that meets the ground",
        0.15,
        1.0,
        "m high",
        "Convention after the base, middle and top of every wall that was ever built well; Alberti III, and every pattern book since. Recalled, not re-read",
        |w| vec![w.site.plinth + w.base.damp + 0.15],
        |w| {
            w.site.plinth = 0.0;
            w.base.damp = -0.1;
        },
    );

    p.habit(
        "skin.top",
        "The wall has a top: the eaves or a cornice that stands out from it and throws the water off",
        0.25,
        UP,
        "m of projection",
        "Convention; a wall that runs into the roof with nothing between is how a cartoon house is drawn. No authority read",
        |w| vec![w.roof.eaves],
        |w| w.roof.eaves = 0.03,
    );
    p.mend(|w| w.roof.eaves = max(w.roof.eaves, 0.3));

    p.habit(
        "skin.eaves",
        "The eaves stand out enough to shelter the wall and not so far that the house looks like a hat",
        0.25,
        0.95,
        "m",
        "Convention; a 450 to 600 mm eaves is the common range on a house of this size. Recalled, no authority read",
        |w| vec![w.roof.eaves],
        |w| w.roof.eaves = 1.6,
    );

    p.habit(
        "skin.verge",
        "The roof stands out at the gable too, so the end wall is not left bare",
        0.05,
        0.6,
        "m",
        "Convention; a verge of 50 to 300 mm is usual, more where the roof is heavy. Recalled, no authority read",
        |w| {
            if w.roof.form == RoofForm::Hip || w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            vec![w.roof.verge]
        },
        |w| w.roof.verge = 0.0,
    );

    p.taste(
        "skin.door.shelter",
        "The front door has something over it: a porch, a hood or the eaves",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 130 Entrance Room and 112 Entrance Transition; recalled, the measure is ours",
        |w| {
            let porch = w.find(Job::Porch).is_some();
            vec![if porch || w.roof.eaves > 0.5 { 1.0 } else { 0.0 }]
        },
        |w| {
            w.rooms.retain(|r| r.job != Job::Porch);
            w.roof.eaves = 0.3;
        },
    );

    p.habit(
        "skin.door.wider",
        "The front door is wider than the doors inside",
        0.0,
        UP,
        "m wider",
        "Convention; the way in is the one opening that is given weight. No authority read",
        |w| {
            let f = match w.front_door() {
                Some(d) => d.1,
                None => return Vec::new(),
            };
            let most = w
                .holes
                .iter()
                .filter(|h| h.door && h.room != OUT && h.other != OUT)
                .map(|h| h.w)
                .fold(0.0, max);
            if most <= 0.0 {
                return Vec::new();
            }
            vec![f - most]
        },
        |w| {
            let e = w.entry;
            for d in w.doors.iter_mut() {
                if d.0 == e && d.1 == OUT {
                    d.3 = 0.7;
                }
            }
        },
    );

    p.eng(
        "skin.wall.thick",
        "The outside wall is thick enough to hold the house up, keep the heat in and keep the rain out",
        0.28,
        0.55,
        "m",
        "The thickness follows from the layers in works.rs: an outer leaf, a drained cavity, insulation, the leaf that carries and a lining. The strength is checked by hold.rs",
        |w| (0..w.walls.len()).filter(|i| w.walls[*i].outer).map(|i| w.walls[i].t()).collect(),
        |w| {
            for i in 0..w.walls.len() {
                if w.walls[i].outer {
                    w.walls[i].make.layers.retain(|l| l.role == Role::Hold);
                }
            }
        },
    );

    p.eng(
        "skin.wall.plumb",
        "The outside walls stand plumb above one another, so the weight goes straight down",
        DOWN,
        0.12,
        "m out of line",
        "NYC Building Code 2022 section 1609.1.4, continuous load paths. This is also one of the faults the brief names: parts that float",
        |w| {
            let mut out = Vec::new();
            for i in 0..w.walls.len() {
                if !w.walls[i].outer || w.walls[i].storey == 0 {
                    continue;
                }
                let a = w.walls[i].a;
                let mut near = 1.0e9;
                for j in 0..w.walls.len() {
                    if !w.walls[j].outer || w.walls[j].storey != w.walls[i].storey - 1 {
                        continue;
                    }
                    let d = w.walls[j].dir();
                    let l = w.walls[j].len();
                    let t = limit((a.x - w.walls[j].a.x) * d.x + (a.y - w.walls[j].a.y) * d.y, 0.0, l);
                    near = min(near, dist2(a, w.walls[j].at(t)));
                }
                if near < 1.0e8 {
                    out.push(near);
                }
            }
            out
        },
        |w| {
            for i in 0..w.walls.len() {
                if w.walls[i].outer && w.walls[i].storey > 0 {
                    w.walls[i].a.x += 1.1;
                    w.walls[i].b.x += 1.1;
                }
            }
        },
    );

    p.taste(
        "skin.shape.simple",
        "The outline of the house is simple enough to roof and to heat",
        DOWN,
        1.45,
        "wall per square root of floor",
        "Convention; every jog costs a valley, a flashing and a cold corner. The measure, the perimeter over the square root of the area against that of a square, is ours",
        |w| {
            let a = w.cover();
            let round = 2.0 * (w.shell[2] - w.shell[0] + w.shell[3] - w.shell[1]);
            vec![round / (4.0 * root(max(a, 1e-6)))]
        },
        |w| {
            w.shell[2] = w.shell[0] + 30.0;
            w.shell[3] = w.shell[1] + 2.4;
        },
    );

    p.taste(
        "skin.shape.proportion",
        "The house is longer than it is deep, as a house with rooms on both sides of a wall has to be",
        1.1,
        2.6,
        "long over deep",
        "Convention; a house deeper than about 11 m cannot light its middle, and a square plan has no front. No authority read",
        |w| {
            let x = w.shell[2] - w.shell[0];
            let y = w.shell[3] - w.shell[1];
            vec![max(x, y) / max(min(x, y), 1e-6)]
        },
        |w| w.shell[2] = w.shell[0] + (w.shell[3] - w.shell[1]) * 3.4,
    );

    p.habit(
        "skin.depth",
        "The house is not so deep that its middle never sees daylight",
        DOWN,
        13.0,
        "m",
        "Convention; a daylit room reaches about 6.5 m from its window, so a house lit from both sides stops at about 13 m. The number is ours",
        |w| vec![min(w.shell[2] - w.shell[0], w.shell[3] - w.shell[1])],
        |w| w.shell[3] = w.shell[1] + 17.0,
    );

    // ---- the roof ----

    let mut p = Pen::new(book, "Roof");

    p.law(
        "roof.pitch.cover",
        "The roof is pitched at least as steeply as its covering is laid",
        0.0,
        UP,
        "rise over run above the least",
        "IBC minimum pitches as given by roofonline.com, already cited in rules.rs: clay tile and slate at 4 in 12, which is 1 in 3",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            let least = crate::hold::least_pitch(stuff_name(w.roof.cover));
            vec![w.roof.pitch - least]
        },
        |w| w.roof.pitch = 0.15,
    );
    p.mend(|w| {
        let least = crate::hold::least_pitch(stuff_name(w.roof.cover));
        if w.roof.pitch < least {
            w.roof.pitch = least + 0.05;
        }
    });

    p.habit(
        "roof.pitch.usual",
        "A tiled roof is pitched in the range that tiled roofs are pitched in",
        0.55,
        1.2,
        "rise over run",
        "Convention; about 30 to 50 degrees, which is where plain tiles and slates have been laid for centuries. Recalled, no authority read",
        |w| {
            if w.roof.form == RoofForm::Flat || w.roof.cover == Stuff::Zinc {
                return Vec::new();
            }
            vec![w.roof.pitch]
        },
        |w| w.roof.pitch = 1.9,
    );

    p.eng(
        "roof.covers",
        "The roof covers every room on the top storey",
        0.995,
        UP,
        "share covered",
        "Ours: the roof is measured against the floor area it stands over, as rules.rs already states for roof.covers",
        |w| {
            let top = w.levels.len() - 1;
            let rooms = w.rooms_on(top);
            if rooms.is_empty() {
                return Vec::new();
            }
            let all: f64 = rooms.iter().filter(|i| w.rooms[**i].job.inside()).map(|i| w.rooms[*i].area()).sum();
            let under: f64 = rooms
                .iter()
                .filter(|i| w.rooms[**i].job.inside())
                .map(|i| overlap(&w.rooms[*i].r, &w.shell))
                .sum();
            vec![under / max(all, 1e-6)]
        },
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.storey == 1) {
                r.r = [r.r[0] + 20.0, r.r[1], r.r[2] + 20.0, r.r[3]];
            }
        },
    );

    p.habit(
        "roof.valleys",
        "The roof has as few valleys as it can, because every valley is a leak waiting its turn",
        DOWN,
        2.0,
        "valleys",
        "Convention; a valley is the commonest place for a pitched roof to fail. No authority read",
        |w| vec![w.roof.valleys as f64],
        |w| w.roof.valleys = 6,
    );

    p.eng(
        "roof.flash",
        "Every place where the roof meets a wall or a chimney is flashed",
        1.0,
        1.0,
        "yes",
        "Commonly required wherever a roof abuts; recalled from building practice, no code text read",
        |w| vec![if w.roof.flashed { 1.0 } else { 0.0 }],
        |w| w.roof.flashed = false,
    );

    p.eng(
        "roof.vent",
        "The roof is either vented above the insulation or built as a warm roof, so that it does not rot from inside",
        1.0,
        1.0,
        "yes",
        "Commonly required; a cold roof deck with no air over the insulation gathers condensation. Recalled from building practice, no code text read",
        |w| vec![if w.roof.vented || w.roof.make.has(Role::Warm) { 1.0 } else { 0.0 }],
        |w| {
            w.roof.vented = false;
            w.roof.make.layers.retain(|l| l.role != Role::Warm);
        },
    );

    p.eng(
        "roof.gutter",
        "There is a gutter at the eaves, big enough for the roof that drains into it",
        0.09,
        UP,
        "m across",
        "Convention; a 112 mm half round gutter is the common size for a house roof of this area. Recalled from drainage tables, not re-read",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            vec![w.roof.gutter]
        },
        |w| w.roof.gutter = 0.04,
    );

    p.eng(
        "roof.gutter.fall",
        "The gutter falls towards its downpipe",
        0.0015,
        0.01,
        "rise over run",
        "Convention; commonly laid at about 1 in 350 to 1 in 600. Recalled, no code text read",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            vec![w.roof.fall]
        },
        |w| w.roof.fall = 0.0,
    );

    p.eng(
        "roof.pipes",
        "There are enough downpipes for the rain that falls on the roof",
        1.0,
        UP,
        "pipes",
        "Convention; commonly about one downpipe for each 40 to 60 m2 of roof on the plan. Recalled from drainage tables, not re-read",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            let need = ceil(w.cover() / max(w.roof.each_pipe, 1.0));
            vec![w.roof.pipes.len() as f64 - need + 1.0]
        },
        |w| w.roof.pipes.clear(),
    );
    p.mend(|w| {
        let need = ceil(w.cover() / max(w.roof.each_pipe, 1.0)) as usize;
        while w.roof.pipes.len() < need {
            let k = w.roof.pipes.len();
            let s = w.shell;
            let at = match k % 4 {
                0 => p2(s[0], s[1]),
                1 => p2(s[2], s[1]),
                2 => p2(s[2], s[3]),
                _ => p2(s[0], s[3]),
            };
            w.roof.pipes.push(at);
        }
    });

    p.habit(
        "roof.pipes.corner",
        "The downpipes run down at the corners, where they are least seen",
        DOWN,
        1.2,
        "m from a corner",
        "Convention; a downpipe down the middle of a front is the mark of an afterthought. No authority read",
        |w| {
            let s = w.shell;
            let corners = [p2(s[0], s[1]), p2(s[2], s[1]), p2(s[2], s[3]), p2(s[0], s[3])];
            w.roof
                .pipes
                .iter()
                .map(|at| corners.iter().map(|c| dist2(*at, *c)).fold(1.0e9, min))
                .collect()
        },
        |w| {
            let m = w.mid();
            for q in w.roof.pipes.iter_mut() {
                q.x = m.x;
            }
        },
    );

    p.habit(
        "roof.dormer.width",
        "A dormer is a window in a roof, not a storey pretending to be one",
        0.5,
        2.4,
        "m wide",
        "Convention; a dormer wider than about 2.4 m needs its own structure and starts to read as a wall. No authority read",
        |w| w.roof.dormers.iter().map(|d| d.w).collect(),
        |w| {
            if let Some(d) = w.roof.dormers.first_mut() {
                d.w = 5.5;
            }
        },
    );

    p.habit(
        "roof.dormer.set",
        "A dormer stands back from the verge and clear of the eaves",
        0.6,
        UP,
        "m from the end of the roof",
        "Convention; a dormer run into the verge has nowhere for its flashing to go. No authority read",
        |w| {
            let long = w.shell[2] - w.shell[0];
            w.roof
                .dormers
                .iter()
                .map(|d| min(d.s - d.w / 2.0, long - d.s - d.w / 2.0))
                .collect()
        },
        |w| {
            if let Some(d) = w.roof.dormers.first_mut() {
                d.s = d.w / 2.0;
            }
        },
    );

    p.habit(
        "roof.dormer.share",
        "The dormers take less than half the roof, or it is not a roof any more",
        DOWN,
        0.5,
        "share of the eaves",
        "Convention; no authority read",
        |w| {
            if w.roof.dormers.is_empty() {
                return Vec::new();
            }
            let long = max(w.shell[2] - w.shell[0], 1e-6);
            let sum: f64 = w.roof.dormers.iter().map(|d| d.w).sum();
            vec![sum / long]
        },
        |w| {
            let long = w.shell[2] - w.shell[0];
            w.roof.dormers.push(Dormer { s: long / 2.0, w: long * 0.7, gable: true });
        },
    );

    p.habit(
        "roof.ridge.line",
        "The ridge runs along the long way of the house, so the roof is not a tent",
        1.0,
        1.0,
        "yes",
        "Convention; a ridge across the short way gives two huge gables and a roof that costs twice as much. No authority read",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            let x = w.shell[2] - w.shell[0];
            let y = w.shell[3] - w.shell[1];
            vec![if x >= y { 1.0 } else { 0.0 }]
        },
        |w| {
            let x = w.shell[2] - w.shell[0];
            w.shell[3] = w.shell[1] + x + 2.0;
        },
    );

    p.eng(
        "roof.rafter.gap",
        "The rafters stand at a spacing that the battens and the boards are made for",
        0.28,
        0.62,
        "m",
        "Convention; 400 and 600 mm are the spacings every sheet material is cut for. No authority read",
        |w| vec![w.roof.gap],
        |w| w.roof.gap = 1.1,
    );

    p.eng(
        "roof.rafter.depth",
        "The rafters are deep enough for their span",
        0.09,
        UP,
        "m",
        "Sized by hold.rs from Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479",
        |w| vec![w.roof.rafter],
        |w| w.roof.rafter = 0.05,
    );
}
