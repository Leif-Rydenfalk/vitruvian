//! Rules of what it is made of and how it is put together: which material
//! sits on which, the module of brick and block, joints, what spans what,
//! how it weathers, and then the small sizes that decide whether a room
//! looks built or drawn.

use crate::canon::{Pen, DOWN, UP};
use crate::math::*;
use crate::works::*;

/// Every build-up in the house, with a flag for whether weather reaches it.
fn skins(w: &Works) -> Vec<(Build, bool)> {
    let mut out: Vec<(Build, bool)> = Vec::new();
    for wall in w.walls.iter() {
        out.push((wall.make.clone(), wall.outer));
    }
    out.push((w.roof.make.clone(), true));
    // The ground floor is not weathered: it is buried, and its insulation
    // sits under the slab, so it is judged by energy.floor instead.
    out.push((w.base.make.clone(), false));
    out
}

pub fn add(book: &mut Vec<crate::canon::Canon>) {
    let mut p = Pen::new(book, "Materials");

    p.eng(
        "make.weather",
        "Only a material that takes the weather stands on the outside face",
        1.0,
        1.0,
        "yes",
        "The property is carried on each material in works.rs; render, brick, stone, tile, slate, zinc and concrete take weather, and wool, board, plaster and timber studs do not",
        |w| {
            skins(w)
                .iter()
                .filter(|(_, out)| *out)
                .map(|(b, _)| if stuff_of(b.first()).3 { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            for wall in w.walls.iter_mut() {
                if wall.outer {
                    wall.make.layers.insert(0, layer(Stuff::Wool, 0.05, Role::Warm));
                }
            }
        },
    );

    p.eng(
        "make.order",
        "A heavy material never rests on a soft one: the layer that carries is stronger than what is under it",
        1.0,
        1.0,
        "yes",
        "From the crushing strengths carried on each material in works.rs. The rule itself is as old as building",
        |w| {
            let mut out = Vec::new();
            for (b, _) in skins(w).iter() {
                let mut ok = 1.0;
                for i in 1..b.layers.len() {
                    let a = b.layers[i - 1];
                    let c = b.layers[i];
                    if a.role == Role::Hold && c.role == Role::Hold && stuff_of(a.stuff).2 > stuff_of(c.stuff).2 * 3.0 {
                        ok = 0.0;
                    }
                }
                out.push(ok);
            }
            out
        },
        |w| {
            for wall in w.walls.iter_mut() {
                if wall.outer {
                    wall.make.layers.push(layer(Stuff::Board, 0.05, Role::Hold));
                    wall.make.layers.insert(0, layer(Stuff::Stone, 0.2, Role::Hold));
                }
            }
        },
    );

    p.eng(
        "make.course",
        "The storey height comes out in whole courses of the material it is built in",
        DOWN,
        0.02,
        "m off a course",
        "The brick course of 75 mm, four courses to 300 mm, which every brick country builds to; the block course of 225 mm is the same module. Recalled from building practice, no standard read",
        |w| {
            w.levels
                .iter()
                .map(|l| {
                    let k = l.storey() / 0.075;
                    let near = (k + 0.5) as i64 as f64;
                    let d = (k - near) * 0.075;
                    if d < 0.0 {
                        -d
                    } else {
                        d
                    }
                })
                .collect()
        },
        |w| {
            if let Some(l) = w.levels.first_mut() {
                l.clear += 0.037;
            }
        },
    );

    p.eng(
        "make.cavity",
        "The cavity between the leaves is wide enough to stay clear and to drain",
        0.05,
        0.15,
        "m",
        "Commonly built at 50 to 100 mm clear, and wider where the insulation fills part of it. Recalled from building practice, no code text read",
        |w| {
            (0..w.walls.len())
                .filter(|i| w.walls[*i].outer)
                .map(|i| w.walls[i].make.layers.iter().filter(|l| l.stuff == Stuff::Air).map(|l| l.t).sum::<f64>())
                .filter(|v| *v > 0.0)
                .collect()
        },
        |w| {
            for wall in w.walls.iter_mut() {
                for l in wall.make.layers.iter_mut() {
                    if l.stuff == Stuff::Air {
                        l.t = 0.02;
                    }
                }
            }
        },
    );

    p.eng(
        "make.warm",
        "There is insulation in every surface between the inside and the weather, and it is on the cold side of what carries",
        1.0,
        1.0,
        "yes",
        "IECC 2021 table R402.1.2, already cited in rules.rs for the U values; where the insulation sits is from building practice",
        |w| {
            skins(w)
                .iter()
                .filter(|(_, out)| *out)
                .map(|(b, _)| {
                    let warm = b.layers.iter().position(|l| l.role == Role::Warm);
                    let hold = b.layers.iter().position(|l| l.role == Role::Hold);
                    match (warm, hold) {
                        (Some(a), Some(h)) => {
                            if a < h {
                                1.0
                            } else {
                                0.0
                            }
                        }
                        (Some(_), None) => 1.0,
                        _ => 0.0,
                    }
                })
                .collect()
        },
        |w| {
            for wall in w.walls.iter_mut() {
                wall.make.layers.retain(|l| l.role != Role::Warm);
            }
        },
    );

    p.eng(
        "make.lining",
        "Every room has a lining one can touch, not the back of the blockwork",
        1.0,
        1.0,
        "yes",
        "Convention from building practice; the plaster or board is also the air barrier. No code text read",
        |w| {
            (0..w.walls.len())
                .filter(|i| w.walls[*i].outer)
                .map(|i| if w.walls[i].make.has(Role::Line) { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            for wall in w.walls.iter_mut() {
                wall.make.layers.retain(|l| l.role != Role::Line);
            }
        },
    );

    p.eng(
        "make.timber.ground",
        "No timber is built in near the ground, where it will rot",
        0.15,
        UP,
        "m above the ground",
        "Commonly given as at least 150 mm of masonry between the ground and any timber; recalled from building practice, no code text read",
        |w| {
            let timber = w.walls.iter().any(|wall| wall.make.layers.iter().any(|l| l.stuff == Stuff::Timber));
            if !timber {
                return Vec::new();
            }
            vec![w.site.plinth + w.base.damp]
        },
        |w| {
            w.site.plinth = 0.0;
            w.base.damp = 0.0;
            if let Some(wall) = w.walls.first_mut() {
                wall.make.layers.push(layer(Stuff::Timber, 0.1, Role::Hold));
            }
        },
    );

    p.eng(
        "make.render.ground",
        "Render stops above the ground, so that it does not wick water up behind itself",
        0.15,
        UP,
        "m above the ground",
        "Convention from building practice; render carried down to the soil is the commonest cause of damp in a rendered wall. No code text read",
        |w| {
            let rendered = w.walls.iter().any(|wall| wall.outer && wall.make.first() == Stuff::Render);
            if !rendered {
                return Vec::new();
            }
            vec![w.site.plinth + w.base.damp]
        },
        |w| {
            if let Some(wall) = w.walls.iter_mut().find(|wall| wall.outer) {
                wall.make.layers.insert(0, layer(Stuff::Render, 0.02, Role::Skin));
            }
            w.site.plinth = 0.0;
            w.base.damp = 0.0;
        },
    );

    p.eng(
        "make.wall.load",
        "Every bearing wall is given the load that actually reaches it, and no wall carries nothing while its neighbour carries everything",
        0.5,
        UP,
        "kN per m",
        "The load path is followed in hold.rs. A wall recorded as carrying nothing was never calculated, and the brief is clear that no calculation means not a building",
        |w| (0..w.walls.len()).filter(|i| w.walls[*i].bears).map(|i| w.walls[i].load).collect(),
        |w| {
            for wall in w.walls.iter_mut() {
                wall.load = 0.0;
            }
        },
    );

    p.eng(
        "make.wall.slender",
        "No wall is built taller than twenty times its own thickness without something holding it",
        DOWN,
        20.0,
        "effective height over effective thickness",
        "Brick Industry Association Technical Note 42 (ACI 530 chapter 9), as already cited in rules.rs. The effective height of a wall held at floor and ceiling is three quarters of its height, and the effective thickness of a cavity wall is two thirds of the sum of its leaves: both are the usual masonry rules, recalled from BS 5628 and Eurocode 6 and not re-read",
        |w| {
            (0..w.walls.len())
                .filter(|i| w.walls[*i].bears)
                .map(|i| 0.75 * w.walls[i].high / max(w.walls[i].make.stout(), 1e-6))
                .collect()
        },
        |w| {
            for wall in w.walls.iter_mut() {
                for l in wall.make.layers.iter_mut() {
                    if l.role == Role::Hold {
                        l.t = 0.05;
                    }
                }
            }
        },
    );

    p.eng(
        "make.wall.down",
        "A bearing wall of an upper storey has a bearing wall under it, all the way to a footing",
        0.85,
        UP,
        "share of its length",
        "NYC Building Code 2022 section 1609.1.4, continuous load paths. This is the rule that the villa planner is failing on five seeds in a hundred and sixty",
        |w| {
            (0..w.walls.len())
                .filter(|i| w.walls[*i].bears && w.walls[*i].storey > 0)
                .map(|i| w.held_under(i))
                .collect()
        },
        |w| {
            for i in 0..w.walls.len() {
                if w.walls[i].storey > 0 {
                    w.walls[i].a.y += 2.6;
                    w.walls[i].b.y += 2.6;
                }
            }
        },
    );

    p.eng(
        "make.brace",
        "There is enough wall each way to hold the house against the wind",
        0.4,
        UP,
        "share of the side",
        "Brick Industry Association Technical Note 42 (ACI 530 section 9.3), and timber panels at least 48 in long by the California Building Code section 2308.6.4 as amended by Palo Alto, both as already cited in rules.rs",
        |w| {
            let mut out = Vec::new();
            for s in 0..w.levels.len() {
                let long = max(w.shell[2] - w.shell[0], w.shell[3] - w.shell[1]);
                for way in 0..2 {
                    let mut got = 0.0;
                    for wall in w.walls.iter() {
                        if wall.storey != s || !wall.bears {
                            continue;
                        }
                        let d = wall.dir();
                        let along = if way == 0 { d.x } else { d.y };
                        if along < 0.0 {
                            if -along > 0.86 {
                                got += wall.len();
                            }
                        } else if along > 0.86 {
                            got += wall.len();
                        }
                    }
                    out.push(got / max(long, 1e-6));
                }
            }
            out
        },
        |w| {
            w.walls.retain(|wall| {
                let d = wall.dir();
                (if d.x < 0.0 { -d.x } else { d.x }) > 0.5
            })
        },
    );

    p.eng(
        "make.footing.under",
        "Every wall that carries stands on a footing",
        1.0,
        1.0,
        "yes",
        "IRC R403.1: continuous footings under bearing walls",
        |w| {
            vec![if w.base.wide > 0.0 && w.base.deep > 0.0 { 1.0 } else { 0.0 }]
        },
        |w| w.base.wide = 0.0,
    );

    p.eng(
        "make.span",
        "What spans an opening is a material that spans: steel, concrete, timber or an arch of masonry, never a straight course of bricks on nothing",
        1.0,
        1.0,
        "yes",
        "From statics; a flat bed of mortar has no tensile strength at all. hold.rs picks the lintel",
        |w| {
            w.holes
                .iter()
                .filter(|h| w.walls[h.wall].bears)
                .map(|h| if h.lintel > 0.0 && h.bear > 0.0 { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            for h in w.holes.iter_mut() {
                h.lintel = 0.0;
            }
        },
    );

    p.habit(
        "make.openings.module",
        "Openings are set out in whole modules, so that the blocks and the boards round them cut square",
        DOWN,
        0.011,
        "m off the module",
        "Convention: the 100 mm module that brick, block and board sizes rest on. The rule is ours",
        |w| {
            w.holes
                .iter()
                .map(|h| {
                    let k = h.w * 10.0;
                    let near = (k + 0.5) as i64 as f64;
                    let d = (k - near) / 10.0;
                    if d < 0.0 {
                        -d
                    } else {
                        d
                    }
                })
                .collect()
        },
        |w| {
            if let Some(h) = w.holes.first_mut() {
                h.w += 0.037;
            }
        },
    );

    p.habit(
        "make.materials.few",
        "A wall is built of one material, with at most one other for its base or its trim",
        DOWN,
        2.0,
        "materials on the outside face",
        "Convention; three materials on one elevation is the mark of a house designed by a committee. No authority read",
        |w| {
            let mut seen: Vec<Stuff> = Vec::new();
            for wall in w.walls.iter() {
                if wall.outer && !seen.contains(&wall.make.first()) {
                    seen.push(wall.make.first());
                }
            }
            vec![seen.len() as f64]
        },
        |w| {
            let kinds = [Stuff::Render, Stuff::Stone, Stuff::Timber, Stuff::Concrete];
            for (i, wall) in w.walls.iter_mut().filter(|wall| wall.outer).enumerate() {
                wall.make.layers[0] = layer(kinds[i % 4], 0.1, Role::Skin);
            }
        },
    );

    // ---- the small sizes ----

    let mut p = Pen::new(book, "Detail");

    p.eng(
        "detail.sill.fall",
        "The top of a sill falls outwards, so water runs off it",
        0.06,
        UP,
        "rise over run",
        "Convention from building practice; commonly built at about one in ten. No code text read",
        |w| {
            if w.holes.iter().all(|h| !h.glazed) {
                return Vec::new();
            }
            vec![w.trim.sill_fall]
        },
        |w| {
            w.trim.sill_fall = 0.0;
            for h in w.holes.iter_mut() {
                h.sill_out = 0.0;
                h.drip = false;
            }
        },
    );

    p.habit(
        "detail.skirting",
        "There is a skirting where the wall meets the floor, deep enough to take the knocks",
        0.07,
        0.2,
        "m",
        "Convention; skirtings have run from about 70 mm in a small modern room to 300 mm in a Georgian one. No authority read",
        |w| vec![w.trim.skirting],
        |w| w.trim.skirting = 0.0,
    );

    p.habit(
        "detail.architrave",
        "The door frame is trimmed, so that the join between frame and plaster is covered",
        0.04,
        0.12,
        "m",
        "Convention; no authority read",
        |w| vec![w.trim.architrave],
        |w| w.trim.architrave = 0.0,
    );

    p.habit(
        "detail.board",
        "There is a board inside the window, deep enough to stand something on",
        0.1,
        UP,
        "m",
        "Convention; the inside board of a window follows the reveal and the wall thickness. No authority read",
        |w| vec![w.trim.board],
        |w| w.trim.board = 0.02,
    );

    p.habit(
        "detail.handrail.grip",
        "The handrail is a size a hand closes round",
        0.032,
        0.051,
        "m across",
        "IRC R311.7.8.3, commonly given as a circular rail of 1 1/4 to 2 in; recalled from city handouts, the code text was not read",
        |w| vec![w.trim.grip],
        |w| w.trim.grip = 0.09,
    );

    p.law(
        "detail.nosing",
        "The nosing of a step stands out a little, and not too much",
        0.019,
        0.032,
        "m",
        "IRC R311.7.5.3, commonly given as 3/4 to 1 1/4 in where the tread is less than 11 in; recalled from city handouts, the code text was not read",
        |w| vec![w.trim.nosing],
        |w| w.trim.nosing = 0.06,
    );

    p.law(
        "detail.switch.height",
        "Light switches are at the height a hand finds them without looking",
        0.9,
        1.2,
        "m",
        "ADA 2010 308 gives a reach range of 15 to 48 in, which is 0.38 to 1.22 m; the narrower band here follows the common 1.0 to 1.2 m of housing guidance. Recalled",
        |w| w.gear.points.iter().filter(|q| q.what == "switch").map(|q| q.z).collect(),
        |w| {
            for q in w.gear.points.iter_mut() {
                if q.what == "switch" {
                    q.z = 1.6;
                }
            }
        },
    );

    p.law(
        "detail.socket.height",
        "Sockets are high enough to reach without kneeling",
        0.4,
        1.2,
        "m",
        "ADA 2010 308 gives a reach range of 15 to 48 in; housing guidance commonly asks 450 mm above the floor in a new dwelling. Recalled",
        |w| w.gear.points.iter().filter(|q| q.what == "socket").map(|q| q.z).collect(),
        |w| {
            for q in w.gear.points.iter_mut() {
                if q.what == "socket" {
                    q.z = 0.15;
                }
            }
        },
    );

    p.habit(
        "detail.socket.count",
        "Every room has enough sockets that nobody runs a lead across the floor",
        2.0,
        UP,
        "sockets",
        "Convention; published housing guidance commonly asks four twin sockets in a living room and two in a bedroom. Recalled, no standard read",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.habitable())
                .map(|i| w.gear.points.iter().filter(|q| q.room == i && q.what == "socket").count() as f64)
                .collect()
        },
        |w| w.gear.points.retain(|q| q.what != "socket"),
    );

    p.habit(
        "detail.lamp",
        "Every room has a light in it",
        1.0,
        UP,
        "lamps",
        "Convention; no authority read",
        |w| {
            (0..w.rooms.len())
                .filter(|i| w.rooms[*i].job.inside())
                .map(|i| w.gear.points.iter().filter(|q| q.room == i && q.what == "lamp").count() as f64)
                .collect()
        },
        |w| w.gear.points.retain(|q| q.what != "lamp"),
    );

    p.habit(
        "detail.switch.door",
        "The switch is beside the door, on the side the handle is",
        DOWN,
        0.9,
        "m from a door",
        "Convention; a switch on the hinge side is reached by walking into the dark. No authority read",
        |w| {
            w.gear
                .points
                .iter()
                .filter(|q| q.what == "switch")
                .map(|q| {
                    w.doors
                        .iter()
                        .map(|d| dist2(d.2, q.at))
                        .fold(1.0e9, min)
                })
                .filter(|v| *v < 1.0e8)
                .collect()
        },
        |w| {
            let mids: Vec<V2> = w.rooms.iter().map(|r| r.mid()).collect();
            for q in w.gear.points.iter_mut() {
                if q.what == "switch" && q.room < mids.len() {
                    q.at = mids[q.room];
                }
            }
        },
    );

    p.habit(
        "detail.worktop.height",
        "The kitchen worktop is at the height one works at standing",
        0.85,
        0.96,
        "m",
        "Convention; 900 mm is the height almost every kitchen in the world is built to. Recalled, no standard read",
        |w| w.named("worktop").iter().map(|t| w.things[*t].high).collect(),
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "worktop" {
                    t.high = 1.15;
                }
            }
        },
    );

    p.habit(
        "detail.basin.height",
        "The basin is at the height one washes at",
        0.78,
        0.88,
        "m",
        "Convention; commonly built at 800 to 850 mm. Recalled, no standard read",
        |w| w.named("basin").iter().map(|t| w.things[*t].high).collect(),
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "basin" {
                    t.high = 1.1;
                }
            }
        },
    );

    p.habit(
        "detail.wc.height",
        "The seat of the water closet is at the height one sits",
        0.38,
        0.47,
        "m",
        "Convention; commonly 400 to 420 mm, and 480 mm where it is made easier to use. Recalled, no standard read",
        |w| w.named("wc").iter().map(|t| w.things[*t].high).collect(),
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "wc" {
                    t.high = 0.6;
                }
            }
        },
    );

    p.habit(
        "detail.wc.front",
        "There is room in front of the water closet to sit down and stand up",
        0.6,
        UP,
        "m",
        "Convention; commonly given as 600 mm of clear space in front of the pan. Recalled, no standard read",
        |w| {
            w.named("wc")
                .iter()
                .map(|t| {
                    let th = &w.things[*t];
                    let r = w.rooms[th.room].r;
                    max(max(th.r[0] - r[0], r[2] - th.r[2]), max(th.r[1] - r[1], r[3] - th.r[3]))
                })
                .collect()
        },
        |w| {
            for i in 0..w.things.len() {
                if w.things[i].what == "wc" {
                    let r = w.rooms[w.things[i].room].r;
                    w.things[i].r = [r[0] + 0.05, r[1] + 0.05, r[2] - 0.05, r[3] - 0.05];
                }
            }
        },
    );

    p.habit(
        "detail.reach",
        "Nothing one uses every day is above the height a hand reaches",
        DOWN,
        1.85,
        "m",
        "ADA 2010 308.2.1 gives a high forward reach of 48 in, which is 1.22 m; 1.85 m here is a standing reach for a cupboard in a private house, which is ours",
        |w| w.things.iter().filter(|t| t.what == "cupboard").map(|t| t.high).collect(),
        |w| {
            for t in w.things.iter_mut() {
                if t.what == "cupboard" {
                    t.high = 2.3;
                }
            }
        },
    );

    p.habit(
        "detail.door.handle",
        "The door handle is at the height a hand falls",
        0.85,
        1.1,
        "m",
        "Convention; commonly built at 1.0 m, and accessibility guidance asks 900 to 1100 mm. Recalled, no standard read",
        |w| {
            if w.holes.iter().any(|h| h.door) {
                vec![w.trim.handle]
            } else {
                Vec::new()
            }
        },
        |w| w.trim.handle = 1.45,
    );

    p.eng(
        "detail.gutter.bracket",
        "The gutter is held often enough not to sag and spill",
        DOWN,
        1.0,
        "m between brackets",
        "Convention; commonly 800 mm to 1 m. Recalled from manufacturers' instructions, not re-read",
        |w| {
            if w.roof.form == RoofForm::Flat {
                return Vec::new();
            }
            vec![w.trim.bracket]
        },
        |w| w.trim.bracket = 2.0,
    );

    p.eng(
        "detail.eaves.vent",
        "The eaves are vented, so that air runs up under the roof",
        1.0,
        1.0,
        "yes",
        "Commonly required for a cold roof; recalled from building practice, no code text read",
        |w| {
            if w.roof.make.has(Role::Warm) && !w.roof.vented {
                return Vec::new();
            }
            vec![if w.roof.vented { 1.0 } else { 0.0 }]
        },
        |w| {
            w.roof.vented = false;
            w.roof.make.layers.retain(|l| l.role != Role::Warm);
        },
    );
}
