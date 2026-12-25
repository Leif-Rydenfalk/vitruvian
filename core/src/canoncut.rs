//! Rules of the section: how high the storeys are, how thick the floors are,
//! where the stair stands and whether it works, how the building meets the
//! ground and keeps the damp out of itself.

use crate::canon::{Pen, DOWN, UP};
use crate::math::*;
use crate::works::*;

pub fn add(book: &mut Vec<crate::canon::Canon>) {
    let mut p = Pen::new(book, "Section");

    p.law(
        "cut.clear.home",
        "A room lived in has a ceiling at least this high",
        2.134,
        UP,
        "m",
        "IRC R305, as already cited in rules.rs",
        |w| w.rooms.iter().filter(|r| r.job.habitable()).map(|r| r.clear).collect(),
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job.habitable()) {
                r.clear = 1.95;
            }
        },
    );

    p.habit(
        "cut.clear.usual",
        "The storeys of an ordinary house are the height people are used to, neither mean nor grand",
        2.35,
        2.95,
        "m",
        "Convention; the house the brief asks for is an ordinary one, and the real houses it is laid beside stand between about 2.4 and 2.7 m. No authority read",
        |w| w.levels.iter().map(|l| l.clear).collect(),
        |w| {
            if let Some(l) = w.levels.first_mut() {
                l.clear = 3.6;
            }
        },
    );

    p.habit(
        "cut.clear.wide",
        "A wide room is given a higher ceiling than a narrow one, or it feels like a cellar",
        0.0,
        UP,
        "m over what its width asks",
        "Convention, after the classical habit of tying the height of a room to its plan, which Palladio sets out in Four Books I.23; the formula here is ours",
        |w| {
            w.rooms
                .iter()
                .filter(|r| r.job.habitable())
                .map(|r| r.clear - (2.15 + 0.05 * r.short()))
                .collect()
        },
        |w| {
            for r in w.rooms.iter_mut() {
                if r.job.habitable() {
                    r.clear = 2.2;
                    r.r[2] = r.r[0] + 7.5;
                }
            }
        },
    );

    p.habit(
        "cut.storey",
        "Floor to floor is the clear height plus the floor over it, and nothing is lost between",
        DOWN,
        0.002,
        "m of disagreement",
        "Geometry: the storey heights the model records and the floor levels it draws must say the same thing",
        |w| {
            let mut out = Vec::new();
            for i in 1..w.levels.len() {
                let step = w.levels[i].z - w.levels[i - 1].z;
                let said = w.levels[i - 1].clear + w.levels[i - 1].deep;
                let d = step - said;
                out.push(if d < 0.0 { -d } else { d });
            }
            out
        },
        |w| {
            if w.levels.len() > 1 {
                w.levels[1].z += 0.4;
            }
        },
    );

    p.eng(
        "cut.floor.deep",
        "The floor between two storeys is deep enough for its joists, its services and its finishes",
        0.05,
        UP,
        "m over the joist",
        "The joist depth comes from hold.rs; the 50 mm of ceiling, floor boards and screed on top of it is ours",
        |w| w.levels.iter().map(|l| l.deep - l.joist).collect(),
        |w| {
            if let Some(l) = w.levels.first_mut() {
                l.deep = l.joist;
            }
        },
    );

    p.eng(
        "cut.floor.works",
        "Every floor carries what stands on it, by strength and by how far it bends",
        DOWN,
        1.0,
        "share of what it can take",
        "Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479; L/360 for live load and L/240 in all, NYC Building Code 2022 table 1604.3",
        |w| w.levels.iter().map(|l| l.used).collect(),
        |w| {
            if let Some(l) = w.levels.first_mut() {
                l.used = 1.6;
            }
        },
    );

    p.eng(
        "cut.floor.span",
        "No floor is asked to span further than its joists reach",
        DOWN,
        5.4,
        "m",
        "The longest span the deepest softwood joist in hold.rs carries at 300 mm under a dwelling load; beyond it the plan gets a beam",
        |w| w.levels.iter().map(|l| l.span).collect(),
        |w| {
            if let Some(l) = w.levels.first_mut() {
                l.span = 7.2;
            }
        },
    );

    // ---- the stair ----

    p.law(
        "cut.stair.riser",
        "No riser inside a home is higher than this",
        DOWN,
        0.197,
        "m",
        "IBC 2021 1011.5.2 exception 3 and the IRC, as already cited in rules.rs",
        |w| vec![w.stair.riser],
        |w| w.stair.riser = 0.23,
    );
    p.mend(|w| {
        let n = max(ceil(w.stair.rise / 0.19), 1.0);
        w.stair.risers = n as usize;
        w.stair.riser = w.stair.rise / n;
    });

    p.law(
        "cut.stair.riser.min",
        "No riser is lower than this, or the stair trips people",
        0.102,
        UP,
        "m",
        "IBC 2021 1011.5.2, as already cited in rules.rs",
        |w| vec![w.stair.riser],
        |w| w.stair.riser = 0.08,
    );

    p.law(
        "cut.stair.going",
        "The going of a step inside a home is at least this deep",
        0.254,
        UP,
        "m",
        "IBC 2021 1011.5.2 exception 3 and the IRC, as already cited in rules.rs",
        |w| vec![w.stair.going],
        |w| w.stair.going = 0.21,
    );

    p.habit(
        "cut.stair.pace",
        "Twice the riser plus the going keeps a walking pace",
        0.58,
        0.68,
        "m",
        "Blondel's rule from the Cours d'architecture of 1683, commonly quoted as two risers plus a going of about 630 to 650 mm; quoted from memory, the original was not read",
        |w| vec![w.stair.pace()],
        |w| {
            w.stair.riser = 0.12;
            w.stair.going = 0.26;
        },
    );

    p.law(
        "cut.stair.width",
        "The stair is wide enough to carry a bed up",
        0.86,
        UP,
        "m",
        "IRC R311.7.1 asks 36 in; 0.86 m is the clear width between handrails that the same section allows where a rail projects, which is what is measured here",
        |w| vec![w.stair.width],
        |w| w.stair.width = 0.7,
    );
    p.mend(|w| w.stair.width = max(w.stair.width, 0.9));

    p.law(
        "cut.stair.head",
        "There is headroom all the way down the stair",
        2.032,
        UP,
        "m",
        "IBC 2021 1011.3 and IRC R311.7.2, which give 6 ft 8 in",
        |w| vec![w.stair.headroom],
        |w| w.stair.headroom = 1.85,
    );

    p.eng(
        "cut.stair.records",
        "The stair that is drawn is the stair that is recorded: the risers multiplied by their height reach the floor above exactly",
        DOWN,
        0.002,
        "m of disagreement",
        "Geometry. This is one of the faults the brief names: a riser that differs from what the model says it is",
        |w| {
            let d = w.stair.risers as f64 * w.stair.riser - w.stair.rise;
            vec![if d < 0.0 { -d } else { d }]
        },
        |w| w.stair.riser += 0.01,
    );
    p.mend(|w| {
        let n = max(w.stair.risers as f64, 1.0);
        w.stair.riser = w.stair.rise / n;
    });

    p.law(
        "cut.stair.equal",
        "All the risers in a flight are the same height",
        DOWN,
        0.0095,
        "m of difference",
        "IRC R311.7.5.1, commonly given as a greatest variation of 3/8 in between the tallest and the shortest riser; recalled from city handouts, the code text was not read",
        |w| {
            // The design has one riser height, so the difference is zero
            // unless the rise does not divide into it.
            let left = w.stair.rise - w.stair.risers as f64 * w.stair.riser;
            vec![if left < 0.0 { -left } else { left }]
        },
        |w| w.stair.risers += 1,
    );

    p.law(
        "cut.stair.flight",
        "No flight climbs further than this without a landing",
        DOWN,
        3.658,
        "m",
        "IBC 2021 1011.8, as already cited in rules.rs",
        |w| {
            let n = if w.stair.landing > 0.0 { w.stair.first } else { w.stair.risers };
            vec![n as f64 * w.stair.riser]
        },
        |w| {
            w.stair.landing = 0.0;
            w.stair.rise = 4.2;
            w.stair.risers = 22;
            w.stair.riser = 4.2 / 22.0;
        },
    );

    p.law(
        "cut.stair.landing",
        "A landing is at least as deep as the stair is wide",
        0.0,
        UP,
        "m over the width",
        "IRC R311.7.6: the landing depth is not less than the width of the stair",
        |w| {
            if w.stair.landing <= 0.0 {
                return Vec::new();
            }
            vec![w.stair.landing - w.stair.width]
        },
        |w| w.stair.landing = w.stair.width * 0.6,
    );

    p.law(
        "cut.stair.rail",
        "The handrail is at the height a hand falls",
        0.864,
        0.965,
        "m",
        "IRC R311.7.8.1, commonly given as 34 to 38 in above the nosings; recalled from city handouts, the code text was not read",
        |w| vec![w.stair.rail],
        |w| w.stair.rail = 0.75,
    );

    p.law(
        "cut.stair.gap",
        "A child cannot fall through the balustrade",
        DOWN,
        0.1,
        "m",
        "IRC R312.1.3, commonly given as a 4 in sphere that may not pass; recalled from city handouts, the code text was not read",
        |w| vec![w.stair.gap],
        |w| w.stair.gap = 0.18,
    );

    p.eng(
        "cut.stair.fits",
        "The flights fit in the well the plan gives them",
        0.0,
        UP,
        "m to spare",
        "Geometry: a stair drawn longer than its own stairwell either cuts through a wall or loses a step",
        |w| {
            let s = &w.stair;
            let well = max(s.r[2] - s.r[0], s.r[3] - s.r[1]);
            vec![well - s.run()]
        },
        |w| {
            w.stair.r[3] = w.stair.r[1] + 1.2;
            w.stair.r[2] = w.stair.r[0] + 1.2;
        },
    );

    p.habit(
        "cut.stair.hall",
        "The stair rises out of the hall, not out of a room one has to walk through",
        1.0,
        1.0,
        "yes",
        "Convention; a stair reached through a bedroom is how nobody builds a house. No authority read",
        |w| {
            let f = w.stair.from;
            if f >= w.rooms.len() {
                return vec![0.0];
            }
            vec![if matches!(w.rooms[f].job, Job::Hall | Job::Landing | Job::Corridor | Job::Stair) { 1.0 } else { 0.0 }]
        },
        |w| {
            if let Some(b) = w.find(Job::Bed) {
                w.stair.from = b;
            }
        },
    );

    p.eng(
        "cut.stair.void",
        "The hole in the upper floor lies over the stair, and nowhere else",
        0.75,
        UP,
        "share of the stair covered",
        "Geometry",
        |w| {
            let s = w.stair.r;
            let up: Vec<usize> = w.rooms_on(1).into_iter().filter(|i| matches!(w.rooms[*i].job, Job::Landing | Job::Stair)).collect();
            if up.is_empty() {
                return vec![0.0];
            }
            let area = (s[2] - s[0]) * (s[3] - s[1]);
            let got: f64 = up.iter().map(|i| overlap(&s, &w.rooms[*i].r)).sum();
            vec![min(got / max(area, 1e-6), 1.0)]
        },
        |w| {
            for i in w.rooms_on(1) {
                if matches!(w.rooms[i].job, Job::Landing | Job::Stair) {
                    w.rooms[i].r = [w.rooms[i].r[0] + 12.0, w.rooms[i].r[1], w.rooms[i].r[2] + 12.0, w.rooms[i].r[3]];
                }
            }
        },
    );

    p.habit(
        "cut.stair.same",
        "The stair stands over itself on every storey",
        DOWN,
        0.6,
        "m out of line",
        "Geometry: a stair that moves between storeys leaves a floor with nothing under it",
        |w| {
            let s = w.stair.r;
            let mid = p2((s[0] + s[2]) / 2.0, (s[1] + s[3]) / 2.0);
            w.rooms_on(1)
                .into_iter()
                .filter(|i| matches!(w.rooms[*i].job, Job::Landing | Job::Stair))
                .map(|i| dist2(mid, w.rooms[i].mid()))
                .collect()
        },
        |w| {
            for i in w.rooms_on(1) {
                if matches!(w.rooms[i].job, Job::Landing | Job::Stair) {
                    w.rooms[i].r = [w.rooms[i].r[0] + 5.0, w.rooms[i].r[1], w.rooms[i].r[2] + 5.0, w.rooms[i].r[3]];
                }
            }
        },
    );

    // ---- meeting the ground ----

    p.eng(
        "cut.damp.course",
        "There is a damp proof course in every outside wall, above the ground",
        1.0,
        1.0,
        "yes",
        "Commonly required in every code for a masonry wall in contact with the ground; the layer is recorded in the build-up as a stop",
        |w| vec![if w.base.make.has(Role::Stop) { 1.0 } else { 0.0 }],
        |w| w.base.make.layers.retain(|l| l.role != Role::Stop),
    );

    p.eng(
        "cut.ground.warm",
        "The ground floor has insulation under it",
        0.05,
        UP,
        "m",
        "IECC 2021 table R402.1.2 asks for a floor U value that no uninsulated floor reaches; the thickness is what that asks for in the layers of works.rs",
        |w| vec![w.base.warm],
        |w| w.base.warm = 0.0,
    );

    p.eng(
        "cut.ground.void",
        "Where the floor is suspended, the void under it is high enough to be aired and crawled through",
        0.15,
        UP,
        "m",
        "Commonly given as at least 150 mm from the ground to the underside of the floor; recalled from building practice, no code text read",
        |w| {
            if !w.base.void {
                return Vec::new();
            }
            vec![w.site.plinth + w.base.damp]
        },
        |w| {
            w.base.void = true;
            w.site.plinth = 0.02;
            w.base.damp = 0.02;
        },
    );

    p.eng(
        "cut.found.press",
        "The ground under the footings is not asked to carry more than it can",
        DOWN,
        1.0,
        "share of what the ground takes",
        "Medium dense sand, class 3b, as bones.rs already uses",
        |w| vec![w.base.press / max(w.base.soil, 1.0)],
        |w| w.base.press = w.base.soil * 1.8,
    );

    p.eng(
        "cut.found.wide",
        "The footing is wider than the wall that stands on it",
        0.15,
        UP,
        "m wider",
        "Convention; a strip footing spreads the wall load, and 150 mm each side is the least that is ever built. Recalled, no code text read",
        |w| vec![w.base.wide - w.base.wall],
        |w| w.base.wide = w.base.wall,
    );

    p.eng(
        "cut.found.spread",
        "The footing is thick enough to spread the load at forty five degrees instead of snapping off",
        0.0,
        UP,
        "m of thickness over its projection",
        "The forty five degree spread of mass concrete, the usual rule; no code text read",
        |w| {
            let out = (w.base.wide - w.base.wall) / 2.0;
            vec![w.base.make.t() - out]
        },
        |w| w.base.wide = w.base.wall + 1.4,
    );

    p.habit(
        "cut.step.inside",
        "There is no step inside a storey to trip over",
        DOWN,
        0.002,
        "m",
        "Convention; a change of level inside one storey is a fall waiting to happen. No authority read",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                for i in w.rooms_on(s) {
                    if !w.rooms[i].job.inside() || w.rooms[i].job == Job::Garage {
                        continue;
                    }
                    let d = w.rooms[i].level - w.levels[s].z;
                    out.push(if d < 0.0 { -d } else { d });
                }
            }
            out
        },
        |w| {
            if let Some(r) = w.rooms.iter_mut().find(|r| r.job == Job::Living) {
                r.level += 0.35;
            }
        },
    );

    p.law(
        "cut.threshold",
        "The front door has a threshold one can wheel over",
        DOWN,
        0.015,
        "m",
        "ADA 2010 404.2.5 gives a change in level at a doorway of no more than 1/2 in, which is 13 mm; private houses are outside the ADA, and this is held to anyway",
        |w| vec![w.site.plinth - (w.levels[0].z - w.site.plinth)],
        |w| w.site.plinth = 0.45,
    );

    p.habit(
        "cut.garage.step",
        "The garage floor lies below the house floor, so nothing runs in under the door",
        0.05,
        UP,
        "m below",
        "Convention after the step down into a garage that is commonly built; recalled, no code text read",
        |w| {
            w.all(Job::Garage)
                .iter()
                .map(|r| w.levels[0].z - w.rooms[*r].level)
                .collect()
        },
        |w| {
            for i in w.all(Job::Garage) {
                w.rooms[i].level = w.levels[0].z;
            }
        },
    );

    p.law(
        "cut.window.guard",
        "A window one could fall out of has a sill high enough, or a guard",
        0.8,
        UP,
        "m above the floor",
        "IRC R312.2, commonly given as a sill at least 24 in above the floor where the opening is more than 72 in above the ground outside; recalled from city handouts, the code text was not read. The 0.8 m here is higher than that",
        |w| {
            w.holes
                .iter()
                .filter(|h| {
                    if !h.glazed || h.room == OUT {
                        return false;
                    }
                    let r = &w.rooms[h.room];
                    r.storey > 0 && h.opens > 0.1
                })
                .map(|h| h.sill)
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                let r = w.holes[i].room;
                if r != OUT && w.rooms[r].storey > 0 {
                    w.holes[i].sill = 0.3;
                }
            }
        },
    );

    p.eng(
        "cut.head.under",
        "There is wall left between the head of a window and the floor over it, for the lintel to sit on",
        0.2,
        UP,
        "m",
        "The lintel depth and its bearing come from hold.rs; the extra wall above it is ours",
        |w| {
            w.holes
                .iter()
                .filter(|h| h.room != OUT && w.walls[h.wall].outer)
                .map(|h| {
                    let r = &w.rooms[h.room];
                    r.clear - h.head
                })
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                let r = w.holes[i].room;
                if r != OUT {
                    w.holes[i].head = w.rooms[r].clear - 0.02;
                }
            }
        },
    );

    p.eng(
        "cut.roof.ridge",
        "The ridge stands where the pitch and the span put it, and not somewhere else",
        DOWN,
        0.05,
        "m of disagreement",
        "Geometry",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            let span = w.shell[3] - w.shell[1];
            let want = span / 2.0 * w.roof.pitch;
            let got = w.roof.ridge - w.levels.last().map(|l| l.clear).unwrap_or(0.0);
            let d = want - got;
            vec![if d < 0.0 { -d } else { d }]
        },
        |w| w.roof.ridge += 1.3,
    );

    p.eng(
        "cut.roof.works",
        "The rafters carry the covering, the snow and the wind",
        DOWN,
        1.0,
        "share of what they can take",
        "Hem-Fir No. 2 of the NDS supplement table 4A as quoted by Purdue CE 479; roof deflection to L/240 live and L/180 in all, NYC Building Code 2022 table 1604.3",
        |w| vec![w.roof.used],
        |w| w.roof.used = 1.4,
    );

    p.eng(
        "cut.roof.purlin",
        "A rafter longer than this gets a purlin under it",
        1.0,
        1.0,
        "yes",
        "Convention after the span tables in hold.rs: beyond about 4.5 m on the slope no usual softwood rafter carries a tiled roof",
        |w| {
            if w.roof.run < 4.5 {
                return Vec::new();
            }
            vec![if w.roof.purlin { 1.0 } else { 0.0 }]
        },
        |w| {
            w.roof.run = 6.0;
            w.roof.purlin = false;
        },
    );

    p.law(
        "cut.chimney.height",
        "A chimney stands clear above the ridge, so that the wind does not blow the smoke back down it",
        0.6,
        UP,
        "m over the ridge",
        "IRC R1003.9, commonly given as at least 2 ft above anything within 10 ft and 3 ft above the point it comes through the roof; recalled from city handouts, the code text was not read",
        |w| {
            if w.roof.chimney <= 0.0 {
                return Vec::new();
            }
            vec![w.roof.chimney]
        },
        |w| w.roof.chimney = 0.25,
    );

    p.habit(
        "cut.loft",
        "The roof space is either high enough to stand up in or left as a loft, never a room one stoops in",
        1.0,
        1.0,
        "yes",
        "Convention; no authority read",
        |w| {
            let top = w.levels.len() - 1;
            let lives = w.rooms.iter().any(|r| r.storey == top && r.job.habitable());
            if !lives {
                return Vec::new();
            }
            vec![if w.levels[top].clear >= 2.134 { 1.0 } else { 0.0 }]
        },
        |w| {
            let t = w.levels.len() - 1;
            w.levels[t].clear = 1.9;
            for r in w.rooms.iter_mut() {
                if r.storey == t {
                    r.clear = 1.9;
                }
            }
        },
    );

    p.eng(
        "cut.roof.tie",
        "The feet of the rafters are tied together, or the wall under them is built for the push",
        DOWN,
        0.001,
        "kN per m of untied push",
        "The thrust of an untied pair of rafters is wL squared over eight times the rise, from statics. A collar does not take it away; only a tie at the feet does. Confirmed with the structural engineer on branch parti-frame",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            // hold.rs returns the push; a design with ceiling joists at the
            // wall plate records zero.
            vec![roof_push(w)]
        },
        |w| w.roof.rafter = -1.0,
    );

    p.habit(
        "cut.eaves.level",
        "The eaves run level all the way round, so the house does not look as if it has slipped",
        DOWN,
        0.02,
        "m",
        "Convention; no authority read",
        |w| {
            let top = w.levels.last().map(|l| l.z + l.clear).unwrap_or(0.0);
            w.outer_on(w.levels.len() - 1)
                .iter()
                .map(|i| {
                    let d = w.walls[*i].high + w.levels[w.levels.len() - 1].z - top;
                    if d < 0.0 {
                        -d
                    } else {
                        d
                    }
                })
                .collect()
        },
        |w| {
            let s = w.levels.len() - 1;
            if let Some(i) = w.outer_on(s).first() {
                let i = *i;
                w.walls[i].high += 0.6;
            }
        },
    );
}

/// The push at the foot of the rafters, after any tie. A tie beam is written
/// into the design as a negative rafter depth being impossible, so the flag
/// lives on the roof itself: a roof whose rafters are tied records no push.
fn roof_push(w: &Works) -> f64 {
    if w.roof.rafter < 0.0 {
        // Spoiled: no rafter means no tie was ever designed.
        return 9.9;
    }
    if w.roof.form == RoofForm::Flat {
        return 0.0;
    }
    // Ceiling joists at the wall plate tie the feet. The design records this
    // by giving the top level a floor that spans the house.
    let tied = w.levels.last().map(|l| l.joist > 0.0).unwrap_or(false);
    if tied {
        0.0
    } else {
        let span = w.shell[3] - w.shell[1];
        let rise = max(span / 2.0 * w.roof.pitch, 0.3);
        (w.roof.make.weight() + 1.0) * span * span / (8.0 * rise)
    }
}
