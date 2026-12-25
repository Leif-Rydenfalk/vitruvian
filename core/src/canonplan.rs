//! Rules of the plan: what stands where, how big it is, how one moves
//! through it, where the light comes from, and whether the furniture fits.

use crate::canon::{Pen, DOWN, UP};
use crate::math::*;
use crate::works::*;

/// The rooms of a storey, as rectangles.
fn pairs(w: &Works) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 0..w.rooms.len() {
        for j in i + 1..w.rooms.len() {
            if w.rooms[i].storey != w.rooms[j].storey || !w.rooms[i].job.inside() || !w.rooms[j].job.inside() {
                continue;
            }
            out.push(overlap(&w.rooms[i].r, &w.rooms[j].r));
        }
    }
    out
}

pub fn add(book: &mut Vec<crate::canon::Canon>) {
    let mut p = Pen::new(book, "Plan");

    // ---- the plan holds together ----

    p.eng(
        "plan.overlap",
        "Two rooms on one storey never stand on the same floor",
        DOWN,
        0.01,
        "m2 shared",
        "Geometry",
        pairs,
        |w| {
            if w.rooms.len() > 1 {
                let r = w.rooms[0].r;
                w.rooms[1].storey = w.rooms[0].storey;
                w.rooms[1].r = r;
            }
        },
    );

    p.eng(
        "plan.inside",
        "Every room lies inside the outside walls of the house",
        DOWN,
        0.02,
        "m outside the shell",
        "Geometry",
        |w| {
            let s = w.shell;
            w.rooms
                .iter()
                .filter(|r| r.job.inside())
                .map(|r| max(max(s[0] - r.r[0], s[1] - r.r[1]), max(r.r[2] - s[2], r.r[3] - s[3])))
                .collect()
        },
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job.inside()) {
                r.r[0] -= 3.0;
                r.r[2] -= 3.0;
            }
        },
    );

    p.eng(
        "plan.carried",
        "Every upper room stands on walls of the storey below, along enough of its edge to carry it",
        0.4,
        UP,
        "share of its edge",
        "NYC Building Code 2022 section 1609.1.4, continuous load paths; the share is ours",
        |w| {
            let mut out = Vec::new();
            for i in 0..w.rooms.len() {
                let r = &w.rooms[i];
                if r.storey == 0 || !r.job.inside() {
                    continue;
                }
                let mut held = 0;
                let n = 24;
                for k in 0..n {
                    let t = k as f64 / n as f64 * 4.0;
                    let s = t - (t as usize as f64);
                    let q = match t as usize {
                        0 => p2(lerp(r.r[0], r.r[2], s), r.r[1]),
                        1 => p2(r.r[2], lerp(r.r[1], r.r[3], s)),
                        2 => p2(lerp(r.r[2], r.r[0], s), r.r[3]),
                        _ => p2(r.r[0], lerp(r.r[3], r.r[1], s)),
                    };
                    if w.carried(r.storey, q) {
                        held += 1;
                    }
                }
                out.push(held as f64 / n as f64);
            }
            out
        },
        |w| {
            let d = 14.0;
            for r in w.rooms.iter_mut() {
                if r.storey > 0 {
                    r.r = [r.r[0] + d, r.r[1] + d, r.r[2] + d, r.r[3] + d];
                }
            }
        },
    );

    p.eng(
        "plan.wall.over",
        "A wall of an upper storey stands on a wall below it, not on the middle of a floor",
        0.85,
        UP,
        "share of its length",
        "NYC Building Code 2022 section 1609.1.4; the share is ours, because a short length may sit on a beam",
        |w| (0..w.walls.len()).filter(|i| w.walls[*i].storey > 0).map(|i| w.held_under(i)).collect(),
        |w| {
            for i in 0..w.walls.len() {
                if w.walls[i].storey > 0 {
                    w.walls[i].a.x += 3.3;
                    w.walls[i].b.x += 3.3;
                }
            }
        },
    );

    p.law(
        "plan.room.area",
        "A room lived in holds at least this much floor",
        6.5,
        UP,
        "m2",
        "IRC R304; IPMC 404, as already cited in rules.rs",
        |w| w.rooms.iter().filter(|r| r.job.habitable()).map(|r| r.area()).collect(),
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Bed) {
                r.r[2] = r.r[0] + 1.8;
                r.r[3] = r.r[1] + 2.0;
            }
        },
    );

    p.law(
        "plan.room.side",
        "A room lived in measures at least this in both directions",
        2.134,
        UP,
        "m",
        "IRC R304, as already cited in rules.rs",
        |w| w.rooms.iter().filter(|r| r.job.habitable()).map(|r| r.short()).collect(),
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Bed) {
                r.r[2] = r.r[0] + 1.6;
            }
        },
    );

    p.law(
        "plan.living.area",
        "The living room holds at least this much floor",
        11.15,
        UP,
        "m2",
        "IPMC 2024 table 404.5, as already cited in rules.rs",
        |w| w.all(Job::Living).iter().map(|r| w.rooms[*r].area()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Living) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 2.6;
                w.rooms[i].r[3] = w.rooms[i].r[1] + 2.6;
            }
        },
    );

    p.habit(
        "plan.bed.double",
        "A bedroom with a double bed holds at least this much floor",
        11.0,
        UP,
        "m2",
        "Convention after commonly published space standards for a two person bedroom (about 11.5 m2); recalled, no standard re-read",
        |w| {
            w.all(Job::Bed)
                .iter()
                .filter(|r| w.thing(**r, "double bed").is_some())
                .map(|r| w.rooms[*r].area())
                .collect()
        },
        |w| {
            for i in w.all(Job::Bed) {
                if w.thing(i, "double bed").is_some() {
                    w.rooms[i].r[2] = w.rooms[i].r[0] + 2.6;
                    w.rooms[i].r[3] = w.rooms[i].r[1] + 3.2;
                }
            }
        },
    );

    p.habit(
        "plan.bed.single",
        "A bedroom with one bed holds at least this much floor",
        7.5,
        UP,
        "m2",
        "Convention after commonly published space standards for a single bedroom (about 7.5 m2); recalled, no standard re-read",
        |w| {
            w.all(Job::Bed)
                .iter()
                .filter(|r| w.thing(**r, "double bed").is_none())
                .map(|r| w.rooms[*r].area())
                .collect()
        },
        |w| {
            for i in w.all(Job::Bed) {
                if w.thing(i, "double bed").is_none() {
                    w.rooms[i].r[3] = w.rooms[i].r[1] + 2.2;
                    w.rooms[i].r[2] = w.rooms[i].r[0] + 2.2;
                }
            }
        },
    );

    p.habit(
        "plan.room.ratio",
        "A room lived in is neither square to the millimetre nor a corridor: its sides keep a good proportion",
        1.0,
        2.0,
        "long over short",
        "Palladio, Four Books of Architecture I.21, the seven shapes he calls best, which run from the square to the double square",
        |w| w.rooms.iter().filter(|r| r.job.habitable()).map(|r| r.long() / max(r.short(), 1e-6)).collect(),
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Living) {
                r.r[2] = r.r[0] + (r.r[3] - r.r[1]) * 3.4;
            }
        },
    );

    p.habit(
        "plan.kitchen.area",
        "The kitchen holds its worktops, its appliances and somebody working",
        6.5,
        UP,
        "m2",
        "Convention; commonly published minimum kitchens run from about 6.5 m2, recalled not re-read",
        |w| w.all(Job::Kitchen).iter().map(|r| w.rooms[*r].area()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Kitchen) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 1.9;
                w.rooms[i].r[3] = w.rooms[i].r[1] + 2.2;
            }
        },
    );

    p.habit(
        "plan.kitchen.run",
        "The kitchen has enough worktop to cook on",
        2.4,
        UP,
        "m of worktop",
        "Convention; commonly given guidance is about 2.4 to 3 m of run beside sink and cooker, recalled not re-read",
        |w| {
            w.all(Job::Kitchen)
                .iter()
                .map(|r| {
                    w.things_in(*r)
                        .iter()
                        .filter(|t| w.things[**t].what == "worktop")
                        .map(|t| max(w.things[*t].r[2] - w.things[*t].r[0], w.things[*t].r[3] - w.things[*t].r[1]))
                        .sum::<f64>()
                })
                .collect()
        },
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "worktop" {
                    t.r[2] = t.r[0] + 0.5;
                    t.r[3] = t.r[1] + 0.5;
                }
            }
        },
    );

    p.habit(
        "plan.kitchen.work",
        "Facing worktops stand far enough apart for an oven door and somebody behind it",
        1.0,
        UP,
        "m",
        "Convention; commonly given as 1.0 m least and about 1.2 m where two people work, recalled not re-read",
        |w| {
            let mut out = Vec::new();
            for r in w.all(Job::Kitchen) {
                let ts: Vec<usize> = w.things_in(r).into_iter().filter(|t| w.things[*t].what == "worktop").collect();
                for (k, i) in ts.iter().enumerate() {
                    for j in ts.iter().skip(k + 1) {
                        let (a, b) = (&w.things[*i], &w.things[*j]);
                        let dx = max(a.r[0] - b.r[2], b.r[0] - a.r[2]);
                        let dy = max(a.r[1] - b.r[3], b.r[1] - a.r[3]);
                        if dx > 0.0 && dy > 0.0 {
                            continue;
                        }
                        out.push(max(dx, dy));
                    }
                }
            }
            out
        },
        |w| {
            let ts = w.named("worktop");
            if ts.len() > 1 {
                let r = w.things[ts[0]].r;
                w.things[ts[1]].r = [r[0], r[3] + 0.6, r[2], r[3] + 1.2];
            }
        },
    );

    p.habit(
        "plan.kitchen.triangle",
        "Sink, cooker and cold store stand in a working triangle that is neither cramped nor a hike",
        3.6,
        7.9,
        "m round",
        "The kitchen work triangle, commonly attributed to the University of Illinois Small Homes Council of the 1940s and widely published since; recalled, the original was not read",
        |w| {
            let mut out = Vec::new();
            for r in w.all(Job::Kitchen) {
                let s = w.thing(r, "sink");
                let c = w.thing(r, "cooker");
                let f = w.thing(r, "fridge");
                if let (Some(s), Some(c), Some(f)) = (s, c, f) {
                    let (a, b, d) = (w.things[s].mid(), w.things[c].mid(), w.things[f].mid());
                    out.push(dist2(a, b) + dist2(b, d) + dist2(d, a));
                }
            }
            out
        },
        |w| {
            if let Some(t) = w.named("fridge").first() {
                let i = *t;
                w.things[i].r = [w.things[i].r[0] + 9.0, w.things[i].r[1], w.things[i].r[2] + 9.0, w.things[i].r[3]];
            }
        },
    );

    p.taste(
        "plan.kitchen.window",
        "There is a window by the sink, because that is where one stands longest",
        DOWN,
        2.5,
        "m from the sink to a window",
        "Alexander, A Pattern Language, pattern 192 Windows Overlooking Life, and ordinary practice; recalled, the measure is ours",
        |w| {
            let mut out = Vec::new();
            for r in w.all(Job::Kitchen) {
                if let Some(s) = w.thing(r, "sink") {
                    let at = w.things[s].mid();
                    let mut near = 1.0e6;
                    for h in w.light_of(r) {
                        near = min(near, dist2(at, w.wall_of(h).at(w.holes[h].s)));
                    }
                    out.push(near);
                }
            }
            out
        },
        |w| {
            for r in w.all(Job::Kitchen) {
                for h in w.light_of(r) {
                    w.holes[h].glazed = false;
                }
            }
        },
    );

    p.habit(
        "plan.bath.area",
        "The bathroom holds a bath or shower, a basin and a water closet with room to dry oneself",
        3.3,
        UP,
        "m2",
        "Convention; commonly published minimum bathrooms are about 3.3 to 4.5 m2, recalled not re-read",
        |w| w.all(Job::Bath).iter().map(|r| w.rooms[*r].area()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Bath) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 1.3;
                w.rooms[i].r[3] = w.rooms[i].r[1] + 1.6;
            }
        },
    );

    p.habit(
        "plan.wc.width",
        "A water closet has room to sit down and shut the door",
        0.8,
        UP,
        "m across",
        "Convention; commonly given as 800 mm clear width and 1.5 m length for a closet with a basin, recalled not re-read",
        |w| w.all(Job::Wc).iter().map(|r| w.rooms[*r].short()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Wc) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 0.6;
            }
        },
    );

    p.habit(
        "plan.wc.ground",
        "There is a water closet on the storey one comes in at",
        1.0,
        UP,
        "rooms",
        "Convention after the requirement in several national codes for a closet at entrance level in a new dwelling; recalled, text not read",
        |w| {
            let n = w
                .rooms
                .iter()
                .filter(|r| r.storey == 0 && matches!(r.job, Job::Wc | Job::Bath))
                .count();
            vec![n as f64]
        },
        |w| w.rooms.retain(|r| !(r.storey == 0 && matches!(r.job, Job::Wc | Job::Bath))),
    );

    p.law(
        "plan.bath.storey",
        "Every storey with a bedroom has a water closet and a basin on it or on the one next to it",
        1.0,
        UP,
        "yes",
        "IPMC 2024 404.4.3, as already cited in rules.rs",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                if !w.rooms.iter().any(|r| r.storey == s && r.job == Job::Bed) {
                    continue;
                }
                let near = w
                    .rooms
                    .iter()
                    .any(|r| matches!(r.job, Job::Bath | Job::Wc) && (r.storey == s || r.storey + 1 == s || r.storey == s + 1));
                out.push(if near { 1.0 } else { 0.0 });
            }
            out
        },
        |w| w.rooms.retain(|r| !matches!(r.job, Job::Bath | Job::Wc)),
    );

    p.law(
        "plan.through",
        "No bedroom and no bathroom is the only way to another room",
        1.0,
        1.0,
        "yes",
        "IPMC 2024 404.4.2, as already cited in rules.rs",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.inside() && !matches!(w.rooms[*i].job, Job::Store | Job::Plant))
                .map(|i| if w.reached_politely(i) { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            // Hang a bedroom off a bedroom.
            let beds = w.all(Job::Bed);
            if beds.len() > 1 {
                let (a, b) = (beds[0], beds[1]);
                w.doors.retain(|d| d.0 != b && d.1 != b);
                let at = w.rooms[b].mid();
                w.doors.push((a, b, at, 0.8));
            }
        },
    );

    p.habit(
        "plan.wc.kitchen",
        "No water closet opens straight into a kitchen or a room where one eats",
        1.0,
        1.0,
        "yes",
        "Convention after the rule in several national codes that a closet does not open directly into a room where food is prepared; recalled, text not read",
        |w| {
            let mut out = Vec::new();
            for d in w.doors.iter() {
                if d.0 == OUT || d.1 == OUT {
                    continue;
                }
                let (a, b) = (w.rooms[d.0].job, w.rooms[d.1].job);
                let bad = (matches!(a, Job::Wc | Job::Bath) && matches!(b, Job::Kitchen | Job::Dining))
                    || (matches!(b, Job::Wc | Job::Bath) && matches!(a, Job::Kitchen | Job::Dining));
                out.push(if bad { 0.0 } else { 1.0 });
            }
            out
        },
        |w| {
            if let (Some(a), Some(b)) = (w.find(Job::Wc), w.find(Job::Kitchen)) {
                let at = w.rooms[a].mid();
                w.doors.push((a, b, at, 0.8));
            }
        },
    );

    p.habit(
        "plan.pass.share",
        "Halls, stairs and landings take their share of the floor and no more: too little and rooms become corridors, too much and the house is a corridor",
        0.07,
        0.2,
        "share of the floor",
        "Convention; the villa planner already gives corridors 30 percent as its limit, and published guidance for houses commonly lands near 12 percent. Recalled, no authority read",
        |w| vec![w.passing()],
        |w| {
            if let Some(i) = w.find(Job::Hall) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 9.0;
                w.rooms[i].r[3] = w.rooms[i].r[1] + 7.0;
            }
        },
    );

    p.law(
        "plan.hall.width",
        "A hallway is at least this wide",
        0.914,
        UP,
        "m",
        "IRC R311.6, as already cited in rules.rs",
        |w| {
            w.rooms
                .iter()
                .filter(|r| matches!(r.job, Job::Hall | Job::Corridor | Job::Landing))
                .map(|r| r.short())
                .collect()
        },
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Corridor || r.job == Job::Hall) {
                r.r[2] = r.r[0] + 0.7;
            }
        },
    );
    p.mend(|w| {
        for r in w.rooms.iter_mut() {
            if matches!(r.job, Job::Hall | Job::Corridor | Job::Landing) && r.w() < 1.0 {
                r.r[2] = r.r[0] + 1.0;
            }
        }
    });

    p.habit(
        "plan.hall.entry",
        "The hall one comes into has room to stand, shut the door and take off a coat",
        3.0,
        UP,
        "m2",
        "Convention; no authority read",
        |w| vec![w.rooms[w.entry].area()],
        |w| {
            let i = w.entry;
            w.rooms[i].r[2] = w.rooms[i].r[0] + 1.1;
            w.rooms[i].r[3] = w.rooms[i].r[1] + 1.4;
        },
    );

    p.habit(
        "plan.hall.coats",
        "There is somewhere by the door for coats and boots",
        1.0,
        UP,
        "pieces",
        "Alexander, A Pattern Language, pattern 130 Entrance Room; recalled, the measure is ours",
        |w| vec![w.things_in(w.entry).len() as f64],
        |w| {
            let e = w.entry;
            w.things.retain(|t| t.room != e);
        },
    );

    p.taste(
        "plan.sight.private",
        "From the front door one does not look straight into a bathroom or a bed",
        1.0,
        1.0,
        "yes",
        "Ours, after the gradient of intimacy in Alexander's pattern 127",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            let mut out = Vec::new();
            for e in w.doors.iter() {
                if e.0 == OUT || e.1 == OUT {
                    continue;
                }
                let (a, b) = (w.rooms[e.0].job, w.rooms[e.1].job);
                let open = matches!(a, Job::Bed | Job::Bath | Job::Wc) || matches!(b, Job::Bed | Job::Bath | Job::Wc);
                if !open {
                    continue;
                }
                // A door into a private room should not be within sight and
                // reach straight ahead of the front door.
                out.push(if dist2(e.2, d) < 2.0 { 0.0 } else { 1.0 });
            }
            out
        },
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return,
            };
            if let Some(b) = w.find(Job::Wc).or_else(|| w.find(Job::Bath)) {
                w.doors.push((w.entry, b, p2(d.x + 0.3, d.y + 0.3), 0.8));
            }
        },
    );

    p.taste(
        "plan.sight.long",
        "The house has one long view through it, so it feels bigger than its plan",
        6.0,
        UP,
        "m",
        "Alexander, A Pattern Language, pattern 131 The Flow Through Rooms; recalled, the measure is ours",
        |w| {
            let mut best: f64 = 0.0;
            for i in 0..w.rooms.len() {
                for j in 0..w.rooms.len() {
                    if i == j || w.rooms[i].storey != w.rooms[j].storey {
                        continue;
                    }
                    if !w.rooms[i].job.inside() || !w.rooms[j].job.inside() {
                        continue;
                    }
                    if w.doors.iter().any(|d| (d.0 == i && d.1 == j) || (d.0 == j && d.1 == i)) {
                        best = max(best, dist2(w.rooms[i].mid(), w.rooms[j].mid()));
                    }
                }
            }
            vec![best]
        },
        |w| w.doors.retain(|d| d.1 == OUT),
    );

    p.taste(
        "plan.zone.depth",
        "Private rooms lie deeper in the house than the rooms visitors use",
        0.0,
        UP,
        "steps deeper",
        "Alexander, A Pattern Language, pattern 127 Intimacy Gradient; recalled, the measure is ours",
        |w| {
            let mut pubd = 0.0;
            let mut pubn = 0.0;
            let mut prid = 0.0;
            let mut prin = 0.0;
            for i in 0..w.rooms.len() {
                let d = w.depth_of(i) as f64;
                if d > 100.0 {
                    continue;
                }
                match w.rooms[i].job.zone() {
                    Zone::Public => {
                        pubd += d;
                        pubn += 1.0;
                    }
                    Zone::Private => {
                        prid += d;
                        prin += 1.0;
                    }
                    _ => {}
                }
            }
            if pubn < 1.0 || prin < 1.0 {
                return Vec::new();
            }
            vec![prid / prin - pubd / pubn]
        },
        |w| {
            // Put a bedroom straight off the entrance and bury the living room.
            if let (Some(b), Some(l)) = (w.find(Job::Bed), w.find(Job::Living)) {
                let at = w.rooms[b].mid();
                w.doors.push((w.entry, b, at, 0.8));
                w.doors.retain(|d| !((d.0 == w.entry && d.1 == l) || (d.1 == w.entry && d.0 == l)));
            }
        },
    );

    p.habit(
        "plan.kitchen.near",
        "The kitchen is near the door the shopping comes in by",
        DOWN,
        3.0,
        "rooms away",
        "Convention; no authority read",
        |w| w.all(Job::Kitchen).iter().map(|r| w.depth_of(*r) as f64).collect(),
        |w| {
            if let Some(k) = w.find(Job::Kitchen) {
                w.doors.retain(|d| d.0 != k && d.1 != k);
                if let Some(b) = w.all(Job::Bed).last() {
                    let at = w.rooms[k].mid();
                    w.doors.push((*b, k, at, 0.8));
                }
            }
        },
    );

    p.habit(
        "plan.eat.near",
        "The room one eats in touches the kitchen",
        DOWN,
        1.0,
        "rooms between",
        "Convention; carrying dinner through a third room is how nobody builds",
        |w| {
            let k = match w.find(Job::Kitchen) {
                Some(k) => k,
                None => return Vec::new(),
            };
            w.all(Job::Dining)
                .iter()
                .map(|d| {
                    if w.doors.iter().any(|e| (e.0 == k && e.1 == *d) || (e.1 == k && e.0 == *d)) {
                        0.0
                    } else {
                        2.0
                    }
                })
                .collect()
        },
        |w| {
            if let (Some(k), Some(d)) = (w.find(Job::Kitchen), w.find(Job::Dining)) {
                w.doors.retain(|e| !((e.0 == k && e.1 == d) || (e.1 == k && e.0 == d)));
            }
        },
    );

    p.law(
        "plan.reach",
        "Every room is reached from the front door through doors",
        1.0,
        1.0,
        "yes",
        "IBC 2021 1003 and 1016, the means of egress, as already cited in rules.rs",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.inside())
                .map(|i| if w.reached(i) { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            if let Some(b) = w.all(Job::Bed).last() {
                let b = *b;
                w.doors.retain(|d| d.0 != b && d.1 != b);
            }
        },
    );

    p.habit(
        "plan.travel",
        "From the furthest room to the front door is a walk, not a journey",
        DOWN,
        28.0,
        "m",
        "Convention; the villa planner already holds itself to 30 m from the hall. No authority read",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            w.rooms
                .iter()
                .filter(|r| r.job.inside())
                .map(|r| {
                    let m = r.mid();
                    dist2(m, d) + r.storey as f64 * 6.0
                })
                .collect()
        },
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Bed) {
                r.r = [r.r[0] + 40.0, r.r[1], r.r[2] + 40.0, r.r[3]];
            }
        },
    );

    // ---- light and air ----

    p.law(
        "plan.glazing",
        "A room lived in has glass over at least this share of its floor",
        0.08,
        UP,
        "share of the floor",
        "IRC R303.1, as already cited in rules.rs",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.habitable())
                .map(|i| w.daylight(i))
                .collect()
        },
        |w| {
            for h in w.holes.iter_mut() {
                if h.glazed {
                    h.w = h.w * 0.25;
                }
            }
        },
    );
    p.mend(|w| {
        for i in 0..w.holes.len() {
            if !w.holes[i].glazed {
                continue;
            }
            let r = w.holes[i].room;
            if r == OUT || !w.rooms[r].job.habitable() {
                continue;
            }
            if w.daylight(r) < 0.1 {
                let more = w.holes[i].w * 1.25;
                let wall = w.walls[w.holes[i].wall].len();
                w.holes[i].w = min(more, wall - 0.9);
            }
        }
    });

    p.law(
        "plan.air.open",
        "The windows of a room open over at least this share of its floor, where no fan airs it",
        0.04,
        UP,
        "share of the floor",
        "IBC 2021 1202.5.1, as already cited in rules.rs",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.habitable())
                .map(|i| {
                    let a = w.rooms[i].area();
                    let o: f64 = w.light_of(i).iter().map(|h| w.holes[*h].area() * w.holes[*h].opens).sum();
                    o / max(a, 1e-6)
                })
                .collect()
        },
        |w| {
            for h in w.holes.iter_mut() {
                h.opens = 0.0;
            }
        },
    );

    p.habit(
        "plan.daylight.deep",
        "A room is not deeper from its window than daylight reaches",
        DOWN,
        6.5,
        "m from the window",
        "Convention after the commonly taught rule that useful daylight reaches about two and a half times the head height of the window; recalled, no authority read",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.habitable())
                .map(|i| w.deep_of(i))
                .collect()
        },
        |w| {
            if let Some(i) = w.find(Job::Living) {
                w.rooms[i].r[3] = w.rooms[i].r[1] + 11.0;
            }
        },
    );

    p.taste(
        "plan.light.two",
        "The rooms one spends the day in take light from more than one side",
        2.0,
        UP,
        "sides",
        "Alexander, A Pattern Language, pattern 159 Light on Two Sides of Every Room; recalled",
        |w| w.all(Job::Living).iter().map(|r| w.sides_lit(*r) as f64).collect(),
        |w| {
            if let Some(i) = w.find(Job::Living) {
                let keep = w.light_of(i).first().copied();
                for h in w.light_of(i) {
                    if Some(h) != keep {
                        w.holes[h].glazed = false;
                    }
                }
            }
        },
    );

    p.habit(
        "plan.cross.air",
        "At least one room on a storey opens on two sides, so the house can be aired through",
        1.0,
        UP,
        "rooms",
        "Convention; cross ventilation is in every textbook but the number here is ours",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                let n = w
                    .rooms_on(s)
                    .into_iter()
                    .filter(|i| w.rooms[*i].job.habitable() && w.sides_lit(*i) >= 2)
                    .count();
                out.push(n as f64);
            }
            out
        },
        |w| {
            for i in 0..w.holes.len() {
                let wall = w.holes[i].wall;
                if w.walls[wall].facing() > 180.0 {
                    w.holes[i].glazed = false;
                }
            }
        },
    );

    p.law(
        "plan.bed.escape",
        "A bedroom window is big enough to climb out of",
        0.53,
        UP,
        "m2",
        "IRC R310, as already cited in rules.rs; the clear opening, the sill and the hinges are not measured",
        |w| {
            w.all(Job::Bed)
                .iter()
                .map(|r| {
                    w.light_of(*r).iter().map(|h| w.holes[*h].area() * w.holes[*h].opens).fold(0.0, max)
                })
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                let r = w.holes[i].room;
                if r != OUT && w.rooms[r].job == Job::Bed {
                    w.holes[i].opens = 0.2;
                    w.holes[i].w = 0.7;
                }
            }
        },
    );

    p.law(
        "plan.bed.sill",
        "The sill of an escape window is low enough to climb over",
        DOWN,
        1.118,
        "m above the floor",
        "IRC R310.2.2, commonly given as a 44 in maximum sill height; recalled from city handouts, the code text was not read",
        |w| {
            let mut out = Vec::new();
            for r in w.all(Job::Bed) {
                for h in w.light_of(r) {
                    if w.holes[h].opens > 0.3 {
                        out.push(w.holes[h].sill);
                    }
                }
            }
            out
        },
        |w| {
            for i in 0..w.holes.len() {
                let r = w.holes[i].room;
                if r != OUT && w.rooms[r].job == Job::Bed {
                    w.holes[i].sill = 1.5;
                }
            }
        },
    );

    p.habit(
        "plan.wet.vent",
        "Every room with a drain in it can be aired, by a window or a duct",
        1.0,
        1.0,
        "yes",
        "IBC 2021 1202.5 asks for natural or mechanical ventilation; which of the two is assumed here is ours",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.wet())
                .map(|i| {
                    let win = w.light_of(i).iter().any(|h| w.holes[*h].opens > 0.1);
                    let duct = w.gear.points.iter().any(|q| q.room == i && q.what == "extract");
                    if win || duct {
                        1.0
                    } else {
                        0.0
                    }
                })
                .collect()
        },
        |w| {
            w.gear.points.retain(|q| q.what != "extract");
            for i in 0..w.holes.len() {
                let r = w.holes[i].room;
                if r != OUT && w.rooms[r].job.wet() {
                    w.holes[i].opens = 0.0;
                }
            }
        },
    );

    p.habit(
        "plan.wet.stack",
        "Rooms with drains stand over one another or beside a shaft, so the pipes run straight",
        0.5,
        UP,
        "share of the wet rooms",
        "Our habit for the room that drains and risers need; no authority found. The same rule stands in rules.rs as water.stack",
        |w| vec![w.wet_stacked()],
        |w| w.gear.stacks.clear(),
    );

    p.habit(
        "plan.store.share",
        "The house has cupboards, a store and a loft hatch: enough put away that the rooms stay rooms",
        0.025,
        UP,
        "share of the floor",
        "Convention after published space standards that ask for built in storage of about 1.5 m2 in a small dwelling; recalled, no standard re-read",
        |w| {
            let all = w.floor_area();
            let st: f64 = w.rooms.iter().filter(|r| r.job == Job::Store).map(|r| r.area()).sum();
            let cup: f64 = w.things.iter().filter(|t| t.what == "wardrobe" || t.what == "cupboard").map(|t| t.area()).sum();
            vec![(st + cup) / max(all, 1.0)]
        },
        |w| {
            w.rooms.retain(|r| r.job != Job::Store);
            w.things.retain(|t| t.what != "wardrobe" && t.what != "cupboard");
        },
    );

    p.habit(
        "plan.bed.wardrobe",
        "Every bedroom has somewhere to hang clothes",
        0.45,
        UP,
        "m2 of wardrobe",
        "Convention; a wardrobe is 0.6 m deep and at least 0.75 m wide. No authority read",
        |w| {
            w.all(Job::Bed)
                .iter()
                .map(|r| w.things_in(*r).iter().filter(|t| w.things[**t].what == "wardrobe").map(|t| w.things[*t].area()).sum())
                .collect()
        },
        |w| w.things.retain(|t| t.what != "wardrobe"),
    );

    // ---- doors ----

    p.law(
        "plan.door.clear",
        "A door inside a home leaves this much clear when it is open",
        0.76,
        UP,
        "m",
        "BFS 2024:12, 1 kap. 6 par., second paragraph, as already cited in rules.rs; the ADA 2010 404.2.3 figure of 0.815 m is wider and is not applied inside a private house",
        |w| w.holes.iter().filter(|h| h.door && h.room != OUT && h.other != OUT).map(|h| h.w).collect(),
        |w| {
            if let Some(h) = w.holes.iter_mut().find(|h| h.door) {
                h.w = 0.6;
            }
        },
    );

    p.habit(
        "plan.door.front",
        "The front door is wide enough to carry furniture through",
        0.85,
        UP,
        "m",
        "Convention; accessibility codes ask about 0.8 m clear and furniture asks more. No authority read for the number",
        |w| w.front_door().map(|d| vec![d.1]).unwrap_or_default(),
        |w| {
            let e = w.entry;
            for d in w.doors.iter_mut() {
                if d.0 == e && d.1 == OUT {
                    d.3 = 0.7;
                }
            }
        },
    );

    p.law(
        "plan.door.head",
        "Every door is high enough to walk through",
        1.98,
        UP,
        "m",
        "Commonly built at 2.04 m; the 1.98 m here is the 6 ft 6 in leaf that older codes and IBC 1003.2 headroom of 2.03 m stand near. The IBC text was read in rules.rs for 1011.3 only",
        |w| w.holes.iter().filter(|h| h.door).map(|h| h.head).collect(),
        |w| {
            if let Some(h) = w.holes.iter_mut().find(|h| h.door) {
                h.head = 1.75;
            }
        },
    );

    p.habit(
        "plan.door.swing",
        "A door swings into the room it serves, not into the hall where somebody is walking",
        1.0,
        1.0,
        "yes",
        "Convention; a leaf that opens into a corridor is struck by the person walking down it. No authority read",
        |w| {
            let mut out = Vec::new();
            for h in w.holes.iter() {
                if !h.door || h.room == OUT || h.other == OUT || h.swing == 0 {
                    continue;
                }
                let a = w.rooms[h.room].job.pass();
                let b = w.rooms[h.other].job.pass();
                if a == b {
                    continue;
                }
                // The leaf must end up in the room that is not a passage.
                let into_other = h.swing == 1;
                out.push(if into_other == !b { 0.0 } else { 1.0 });
            }
            out
        },
        |w| {
            for h in w.holes.iter_mut() {
                h.swing = -h.swing;
            }
        },
    );

    p.habit(
        "plan.door.clearfloor",
        "The floor in front of a door is kept clear, so it swings and a person passes",
        0.9,
        UP,
        "m",
        "Design habit, as rules.rs already states for furnish.door; ADA 2010 404.2.4 gives manoeuvring clearances at accessible doors, which this is not",
        |w| (0..w.doors.len()).map(|d| w.clear_at(d)).collect(),
        |w| {
            if let Some(d) = w.doors.first() {
                let (room, _, at, _) = *d;
                if room != OUT {
                    w.things.push(Thing { what: "chest", room, r: [at.x - 0.4, at.y - 0.3, at.x + 0.4, at.y + 0.3], high: 0.8, face: p2(0.0, 1.0), want: 0.45 });
                }
            }
        },
    );

    p.habit(
        "plan.door.corner",
        "A door stands near the corner of a room, so the leaf lies back along the wall and the room keeps its middle",
        DOWN,
        1.4,
        "m from the corner",
        "Convention; a door in the middle of a wall cuts the room in two. Alexander's pattern 196 Corner Doors says the same. Recalled",
        |w| {
            let mut out = Vec::new();
            for h in w.holes.iter() {
                if !h.door || h.room == OUT || h.other == OUT {
                    continue;
                }
                let wall = &w.walls[h.wall];
                out.push(min(h.s - h.w / 2.0, wall.len() - h.s - h.w / 2.0));
            }
            out
        },
        |w| {
            for h in w.holes.iter_mut() {
                if h.door {
                    h.s = w.walls[h.wall].len() / 2.0;
                }
            }
        },
    );

    p.habit(
        "plan.door.pair",
        "Two doors do not swing into one another",
        0.6,
        UP,
        "m apart",
        "Convention; no authority read",
        |w| {
            let mut out = Vec::new();
            for i in 0..w.doors.len() {
                for j in i + 1..w.doors.len() {
                    let d = dist2(w.doors[i].2, w.doors[j].2);
                    if d < 2.4 {
                        out.push(d);
                    }
                }
            }
            out
        },
        |w| {
            if w.doors.len() > 1 {
                let at = w.doors[0].2;
                w.doors[1].2 = p2(at.x + 0.2, at.y);
            }
        },
    );

    p.habit(
        "plan.door.stair",
        "No door opens onto a step",
        0.4,
        UP,
        "m of landing",
        "IRC R311.7.6 asks for a landing at the top and bottom of a stair; its depth is not less than the width of the stair. The 0.4 m here is the clearance from a door, which is ours",
        |w| {
            let s = &w.stair;
            let foot = p2((s.r[0] + s.r[2]) / 2.0, s.r[1]);
            w.doors
                .iter()
                .filter(|d| dist2(d.2, foot) < 2.5)
                .map(|d| dist2(d.2, foot))
                .collect()
        },
        |w| {
            let s = w.stair.r;
            let foot = p2((s[0] + s[2]) / 2.0, s[1]);
            w.doors.push((w.entry, w.entry, p2(foot.x, foot.y + 0.15), 0.8));
        },
    );

    // ---- furniture ----

    p.habit(
        "plan.kit.route",
        "A way is kept clear round every piece of furniture",
        0.3,
        UP,
        "m",
        "Design habit, as rules.rs already states for furnish.route, after the 36 in accessible route of ADA 2010 403.5.1, which this is not",
        |w| {
            (0..w.rooms.len())
                .filter(|i| !w.things_in(*i).is_empty())
                .map(|i| w.tightest(i))
                .collect()
        },
        |w| {
            if let Some(t) = w.things.first().map(|t| t.r) {
                if w.things.len() > 1 {
                    w.things[1].r = [t[2] + 0.1, t[1], t[2] + 0.7, t[3]];
                }
            }
        },
    );

    p.habit(
        "plan.kit.free",
        "A room keeps floor that nothing stands on",
        0.4,
        UP,
        "share free",
        "Convention; a room filled over about sixty percent cannot be walked through. No authority read",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.habitable())
                .map(|i| w.free_floor(i))
                .collect()
        },
        |w| {
            if let Some(i) = w.find(Job::Living) {
                let r = w.rooms[i].r;
                w.things.push(Thing { what: "crate", room: i, r: [r[0], r[1], r[2], r[3] - 0.2], high: 0.8, face: p2(0.0, 1.0), want: 0.0 });
            }
        },
    );

    p.habit(
        "plan.bed.side",
        "There is clear floor along one side of every bed",
        0.6,
        UP,
        "m",
        "Design habit, as rules.rs already states for furnish.bedside; no authority found",
        |w| {
            let mut out = Vec::new();
            for t in w.things.iter() {
                if !t.what.contains("bed") {
                    continue;
                }
                let r = w.rooms[t.room].r;
                out.push(max(max(t.r[0] - r[0], r[2] - t.r[2]), max(t.r[1] - r[1], r[3] - t.r[3])));
            }
            out
        },
        |w| {
            for t in w.things.iter_mut() {
                if t.what.contains("bed") {
                    let r = w.rooms[t.room].r;
                    let (dw, dd) = (t.r[2] - t.r[0], t.r[3] - t.r[1]);
                    t.r = [r[0] + 0.1, r[1] + 0.1, r[0] + 0.1 + dw, r[1] + 0.1 + dd];
                }
            }
        },
    );

    p.habit(
        "plan.bed.foot",
        "There is room to pass at the foot of a bed",
        0.55,
        UP,
        "m",
        "Convention; commonly given as 550 to 700 mm to walk past a bed. Recalled, no authority read",
        |w| {
            let mut out = Vec::new();
            for t in w.things.iter() {
                if !t.what.contains("bed") {
                    continue;
                }
                let r = w.rooms[t.room].r;
                let foot = p2(t.r[0] + t.face.x, t.r[1] + t.face.y);
                let _ = foot;
                out.push(max(r[3] - t.r[3], t.r[1] - r[1]));
            }
            out
        },
        |w| {
            for t in w.things.iter_mut() {
                if t.what.contains("bed") {
                    let r = w.rooms[t.room].r;
                    t.r[1] = r[1] + 0.2;
                    t.r[3] = r[3] - 0.2;
                }
            }
        },
    );

    p.habit(
        "plan.table.pitch",
        "There is a place at the table for everybody who lives here",
        0.6,
        UP,
        "m of table a place",
        "Common table setting, as rules.rs already states for furnish.pitch; no authority found",
        |w| {
            w.named("table")
                .iter()
                .map(|t| {
                    let th = &w.things[*t];
                    let round = 2.0 * (th.r[2] - th.r[0] + th.r[3] - th.r[1]);
                    let seats = max(w.all(Job::Bed).len() as f64 * 1.5, 4.0);
                    round / seats
                })
                .collect()
        },
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "table" {
                    t.r[2] = t.r[0] + 0.6;
                    t.r[3] = t.r[1] + 0.6;
                }
            }
        },
    );

    p.habit(
        "plan.table.chair",
        "There is room behind a chair to stand up and walk past",
        0.9,
        UP,
        "m",
        "Convention; a chair pulled out takes about 0.6 m and somebody passing behind it another 0.45 m. Recalled, no authority read",
        |w| {
            w.named("table")
                .iter()
                .map(|t| {
                    let th = &w.things[*t];
                    let r = w.rooms[th.room].r;
                    min(min(th.r[0] - r[0], r[2] - th.r[2]), min(th.r[1] - r[1], r[3] - th.r[3]))
                })
                .collect()
        },
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "table" {
                    let r = w.rooms[t.room].r;
                    t.r = [r[0] + 0.3, r[1] + 0.3, r[2] - 0.3, r[3] - 0.3];
                }
            }
        },
    );

    p.habit(
        "plan.sit.talk",
        "Seats that face one another stand close enough to talk across",
        DOWN,
        2.7,
        "m",
        "Common advice on seating groups, as rules.rs already states for furnish.talk; no authority found",
        |w| {
            let mut out = Vec::new();
            for i in w.all(Job::Living) {
                let seats: Vec<usize> = w.things_in(i).into_iter().filter(|t| w.things[*t].what == "sofa" || w.things[*t].what == "armchair").collect();
                for (k, a) in seats.iter().enumerate() {
                    for b in seats.iter().skip(k + 1) {
                        out.push(dist2(w.things[*a].mid(), w.things[*b].mid()));
                    }
                }
            }
            out
        },
        |w| {
            let s = w.named("armchair");
            if let Some(i) = s.first() {
                let i = *i;
                w.things[i].r = [w.things[i].r[0] + 4.0, w.things[i].r[1], w.things[i].r[2] + 4.0, w.things[i].r[3]];
            }
        },
    );

    p.habit(
        "plan.sit.screen",
        "A screen stands far enough from the seat to be watched and near enough to be read",
        1.8,
        4.5,
        "m",
        "Convention after commonly published viewing distances of about one and a half to two and a half times the screen width; recalled, no standard read",
        |w| {
            let mut out = Vec::new();
            for i in w.all(Job::Living) {
                if let (Some(s), Some(t)) = (w.thing(i, "sofa"), w.thing(i, "screen")) {
                    out.push(dist2(w.things[s].mid(), w.things[t].mid()));
                }
            }
            out
        },
        |w| {
            if let Some(t) = w.named("screen").first() {
                let i = *t;
                let s = w.things[i].r;
                w.things[i].r = [s[0] + 6.0, s[1], s[2] + 6.0, s[3]];
            }
        },
    );

    p.taste(
        "plan.sit.focus",
        "The seats face something: a window, a hearth, or one another, not a blank wall",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 185 Sitting Circle and 181 The Fire; recalled, the measure is ours",
        |w| {
            w.all(Job::Living)
                .iter()
                .map(|i| {
                    let s = match w.thing(*i, "sofa") {
                        Some(s) => s,
                        None => return 1.0,
                    };
                    let at = w.things[s].mid();
                    let f = w.things[s].face;
                    let aim = p2(at.x + f.x * 3.0, at.y + f.y * 3.0);
                    let win = w.light_of(*i).iter().any(|h| dist2(aim, w.wall_of(*h).at(w.holes[*h].s)) < 3.0);
                    let other = w.things_in(*i).iter().any(|t| {
                        let th = &w.things[*t];
                        (th.what == "armchair" || th.what == "screen" || th.what == "hearth") && dist2(aim, th.mid()) < 3.0
                    });
                    if win || other {
                        1.0
                    } else {
                        0.0
                    }
                })
                .collect()
        },
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "sofa" {
                    t.face = p2(-t.face.x, -t.face.y);
                }
            }
            // And take away what it might have faced.
            w.things.retain(|t| t.what != "screen" && t.what != "armchair");
        },
    );

    // ---- the rooms that serve ----

    p.habit(
        "plan.utility.outer",
        "The utility room has an outside wall, for the drier and the waste",
        1.0,
        UP,
        "walls",
        "Convention; no authority read",
        |w| w.all(Job::Utility).iter().map(|r| w.outer_of(*r).len() as f64).collect(),
        |w| {
            for i in 0..w.walls.len() {
                if let Some(u) = w.find(Job::Utility) {
                    if w.walls[i].left == u || w.walls[i].right == u {
                        w.walls[i].outer = false;
                    }
                }
            }
        },
    );

    p.habit(
        "plan.plant.room",
        "The technical room holds the plant with room to work in front of it",
        2.5,
        UP,
        "m2",
        "Convention; a heat pump cylinder and a unit want about 1.2 m2 and 0.6 m of working space. Recalled, no authority read",
        |w| w.all(Job::Plant).iter().map(|r| w.rooms[*r].area()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Plant) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 0.9;
                w.rooms[i].r[3] = w.rooms[i].r[1] + 1.0;
            }
        },
    );

    p.habit(
        "plan.plant.exists",
        "There is somewhere for the heating, the hot water and the meters that is not a cupboard in a bedroom",
        1.0,
        UP,
        "rooms",
        "Convention; no authority read",
        |w| vec![w.all(Job::Plant).len() as f64 + w.all(Job::Utility).len() as f64],
        |w| w.rooms.retain(|r| !matches!(r.job, Job::Plant | Job::Utility)),
    );

    p.habit(
        "plan.garage.wide",
        "A garage holds a car and lets its doors open",
        2.9,
        UP,
        "m across",
        "Convention; a car is about 1.9 m wide and a door wants 0.5 m each side. Recalled, no authority read",
        |w| w.all(Job::Garage).iter().map(|r| w.rooms[*r].short()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Garage) {
                w.rooms[i].r[2] = w.rooms[i].r[0] + 2.3;
            }
        },
    );

    p.habit(
        "plan.garage.long",
        "A garage is long enough for a car and to walk round its nose",
        5.4,
        UP,
        "m",
        "Convention; a family car is about 4.7 m long. Recalled, no authority read",
        |w| w.all(Job::Garage).iter().map(|r| w.rooms[*r].long()).collect(),
        |w| {
            if let Some(i) = w.find(Job::Garage) {
                w.rooms[i].r[3] = w.rooms[i].r[1] + 4.2;
            }
        },
    );

    p.habit(
        "plan.module",
        "Rooms are set out on a module, so that blocks, boards and tiles cut without waste",
        DOWN,
        0.011,
        "m off the module",
        "Convention: 100 mm, the module that brick, block and board sizes in most of the world rest on; the rule itself is ours",
        |w| {
            let m = |v: f64| {
                let k = v * 10.0;
                let near = (k + 0.5) as i64 as f64;
                let d = k - near;
                (if d < 0.0 { -d } else { d }) / 10.0
            };
            w.rooms
                .iter()
                .filter(|r| r.job.inside())
                .flat_map(|r| vec![m(r.w()), m(r.d())])
                .collect()
        },
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job.inside()) {
                r.r[2] += 0.043;
            }
        },
    );

    p.habit(
        "plan.area",
        "This house is the size of an ordinary family house, not a mansion and not a flat",
        110.0,
        190.0,
        "m2 of floor",
        "The programme asked for: an ordinary detached two storey family house of 120 to 180 m2, with a little slack either side for walls",
        |w| vec![w.floor_area()],
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Living) {
                r.r[2] += 40.0;
            }
        },
    );
    p.only(HOUSE, ALL_ERAS);

    p.habit(
        "plan.storeys",
        "It has the storeys it says it has",
        2.0,
        2.0,
        "storeys",
        "The programme asked for a two storey house",
        |w| vec![w.levels.len() as f64],
        |w| {
            if let Some(l) = w.levels.last().cloned() {
                w.levels.push(l);
            }
        },
    );
    p.only(HOUSE, ALL_ERAS);
}
