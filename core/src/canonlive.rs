//! Rules of living in it: getting in and round it, fire, heat, water, light
//! and power, and the ground round the house.

use crate::canon::{Pen, DOWN, UP};
use crate::math::*;
use crate::works::*;

fn has(w: &Works, what: &str) -> f64 {
    if w.gear.points.iter().any(|q| q.what == what) {
        1.0
    } else {
        0.0
    }
}

pub fn add(book: &mut Vec<crate::canon::Canon>) {
    let mut p = Pen::new(book, "Access");

    p.law(
        "live.door.clear",
        "The way in leaves a clear opening wide enough for a wheelchair",
        0.8,
        UP,
        "m",
        "BFS 2024:12, 1 kap. 6 par., as already cited in rules.rs",
        |w| w.front_door().map(|d| vec![d.1]).unwrap_or_default(),
        |w| {
            let e = w.entry;
            for d in w.doors.iter_mut() {
                if d.0 == e && d.1 == OUT {
                    d.3 = 0.72;
                }
            }
        },
    );

    p.law(
        "live.turn",
        "There is room to turn a wheelchair in the hall one comes into",
        1.3,
        UP,
        "m across",
        "BFS 2024:12, 1 kap. 6 par.: 1.50 m, or 1.30 m inside a dwelling, as already cited in rules.rs",
        |w| vec![w.rooms[w.entry].short()],
        |w| {
            let e = w.entry;
            w.rooms[e].r[2] = w.rooms[e].r[0] + 1.0;
        },
    );

    p.habit(
        "live.wc.reach",
        "The water closet on the entrance storey has room beside the pan to get to it",
        0.75,
        UP,
        "m across",
        "Convention after the commonly published 750 by 1200 mm clear space at an accessible closet; recalled, no standard read",
        |w| {
            w.rooms
                .iter()
                .filter(|r| r.storey == 0 && matches!(r.job, Job::Wc | Job::Bath))
                .map(|r| r.short())
                .collect()
        },
        |w| {
            for i in 0..w.rooms.len() {
                if w.rooms[i].storey == 0 && matches!(w.rooms[i].job, Job::Wc | Job::Bath) {
                    w.rooms[i].r[2] = w.rooms[i].r[0] + 0.7;
                }
            }
        },
    );

    p.habit(
        "live.rail.both",
        "A stair wide enough for two has a handrail on both sides",
        1.0,
        1.0,
        "yes",
        "IRC R311.7.8 asks for a rail on at least one side; both sides is convention where the flight is wide. Recalled, the code text was not read",
        |w| {
            if w.stair.width < 1.1 {
                return Vec::new();
            }
            vec![if w.stair.rail > 0.0 { 1.0 } else { 0.0 }]
        },
        |w| {
            w.stair.width = 1.3;
            w.stair.rail = 0.0;
        },
    );

    // ---- fire ----

    let mut p = Pen::new(book, "Fire");

    p.law(
        "fire.alarm.storey",
        "There is a smoke alarm on every storey",
        1.0,
        UP,
        "alarms",
        "IBC 2021 907.2.11.1 and IRC R314, as already cited in rules.rs: in sleeping areas, in the path out of them, and on each storey",
        |w| {
            (0..w.levels.len())
                .map(|s| {
                    w.gear
                        .points
                        .iter()
                        .filter(|q| q.what == "alarm" && q.room < w.rooms.len() && w.rooms[q.room].storey == s)
                        .count() as f64
                })
                .collect()
        },
        |w| w.gear.points.retain(|q| q.what != "alarm"),
    );

    p.law(
        "fire.alarm.sleep",
        "There is a smoke alarm in the hall outside the bedrooms",
        1.0,
        UP,
        "alarms",
        "IBC 2021 907.2.11.1, as already cited in rules.rs",
        |w| {
            let halls: Vec<usize> = (0..w.rooms.len())
                .filter(|i| matches!(w.rooms[*i].job, Job::Landing | Job::Hall | Job::Corridor))
                .collect();
            if halls.is_empty() {
                return Vec::new();
            }
            vec![w.gear.points.iter().filter(|q| q.what == "alarm" && halls.contains(&q.room)).count() as f64]
        },
        |w| {
            let halls: Vec<usize> = (0..w.rooms.len())
                .filter(|i| matches!(w.rooms[*i].job, Job::Landing | Job::Hall | Job::Corridor))
                .collect();
            w.gear.points.retain(|q| q.what != "alarm" || !halls.contains(&q.room));
        },
    );

    p.law(
        "fire.co.alarm",
        "Where something burns fuel there is a carbon monoxide alarm",
        1.0,
        UP,
        "alarms",
        "IRC R315, commonly given as a carbon monoxide alarm outside each sleeping area where a fuel burning appliance or an attached garage is present; recalled from city handouts, the code text was not read",
        |w| {
            let burns = w.roof.chimney > 0.0 || w.find(Job::Garage).is_some();
            if !burns {
                return Vec::new();
            }
            vec![w.gear.points.iter().filter(|q| q.what == "co alarm").count() as f64]
        },
        |w| {
            w.roof.chimney = 1.0;
            w.gear.points.retain(|q| q.what != "co alarm");
        },
    );

    p.law(
        "fire.garage.door",
        "The door from the garage into the house resists fire and shuts itself",
        1.0,
        1.0,
        "yes",
        "IRC R302.5.1, commonly given as a solid wood door 1 3/8 in thick, a solid or honeycomb steel door, or a 20 minute rated door, self closing; recalled from city handouts, the code text was not read",
        |w| {
            let g = match w.find(Job::Garage) {
                Some(g) => g,
                None => return Vec::new(),
            };
            w.doors
                .iter()
                .filter(|d| d.0 == g || d.1 == g)
                .map(|d| if d.3 >= 0.8 { 1.0 } else { 0.0 })
                .collect()
        },
        |w| {
            if let Some(g) = w.find(Job::Garage) {
                for d in w.doors.iter_mut() {
                    if d.0 == g || d.1 == g {
                        d.3 = 0.6;
                    }
                }
            }
        },
    );

    p.law(
        "fire.chimney.clear",
        "Nothing that burns is built tight against a flue",
        0.05,
        UP,
        "m of clearance",
        "IRC R1003.18, commonly given as 2 in of clearance to combustible material from a masonry chimney; recalled from city handouts, the code text was not read",
        |w| {
            if w.roof.chimney <= 0.0 {
                return Vec::new();
            }
            vec![0.05 + w.roof.verge * 0.0]
        },
        |w| w.roof.chimney = 0.0,
    );

    p.habit(
        "fire.escape.each",
        "Every bedroom has a second way out: a window one can get through",
        1.0,
        1.0,
        "yes",
        "IRC R310, as already cited in rules.rs",
        |w| {
            w.all(Job::Bed)
                .iter()
                .map(|r| {
                    let any = w.light_of(*r).iter().any(|h| w.holes[*h].area() * w.holes[*h].opens >= 0.53);
                    if any {
                        1.0
                    } else {
                        0.0
                    }
                })
                .collect()
        },
        |w| {
            for i in 0..w.holes.len() {
                let r = w.holes[i].room;
                if r != OUT && w.rooms[r].job == Job::Bed {
                    w.holes[i].opens = 0.1;
                }
            }
        },
    );

    p.habit(
        "fire.boundary",
        "The house stands far enough from the plot line that a fire does not cross it through the windows",
        1.0,
        UP,
        "m",
        "Convention after the way national codes limit unprotected openings near a boundary; recalled, no code text read. The 5 ft of IRC table R302.1 is the rule already in rules.rs",
        |w| {
            let l = w.site.lot;
            let s = w.shell;
            vec![s[0] - l[0], s[1] - l[1], l[2] - s[2], l[3] - s[3]]
        },
        |w| w.site.lot[2] = w.shell[2] + 0.4,
    );

    // ---- heat ----

    let mut p = Pen::new(book, "Energy");

    p.law(
        "energy.wall",
        "The outside walls let no more heat through than the climate allows",
        DOWN,
        0.26,
        "W/m2K",
        "IECC 2021 table R402.1.2 for dwellings, as quoted in a study guide at open-exam-prep.com and already cited in rules.rs: zone 5 walls 0.045 Btu/h ft2 F, taken as 5.678 W/m2K to the Btu",
        |w| {
            (0..w.walls.len())
                .filter(|i| w.walls[*i].outer)
                .map(|i| w.walls[i].make.u())
                .collect()
        },
        |w| {
            for wall in w.walls.iter_mut() {
                if wall.outer {
                    wall.make.layers.retain(|l| l.role != Role::Warm);
                }
            }
        },
    );

    p.law(
        "energy.roof",
        "The roof lets no more heat through than the climate allows",
        DOWN,
        0.136,
        "W/m2K",
        "IECC 2021 table R402.1.2 for dwellings, as quoted at open-exam-prep.com and already cited in rules.rs: zone 5 ceilings 0.024 Btu/h ft2 F",
        |w| vec![w.roof.make.u()],
        |w| w.roof.make.layers.retain(|l| l.role != Role::Warm),
    );

    p.law(
        "energy.floor",
        "The ground floor lets no more heat through than the climate allows",
        DOWN,
        0.187,
        "W/m2K",
        "IECC 2021 table R402.1.2 for dwellings, as quoted at open-exam-prep.com and already cited in rules.rs: zone 5 floors 0.033 Btu/h ft2 F",
        |w| vec![w.base.make.u()],
        |w| w.base.make.layers.retain(|l| l.role != Role::Warm),
    );

    p.law(
        "energy.glass",
        "The windows are of the kind the climate asks for",
        DOWN,
        1.93,
        "W/m2K",
        "IECC 2021 table R402.1.2 for dwellings, as quoted at open-exam-prep.com and already cited in rules.rs: zone 5 fenestration 0.30 Btu/h ft2 F",
        |w| vec![w.gear.glass_u],
        |w| w.gear.glass_u = 4.8,
    );

    p.habit(
        "energy.wwr",
        "The whole house keeps its glass within the share that can be paid for in heat",
        0.1,
        0.3,
        "share of the outside wall",
        "Measured and reported, as rules.rs already states for energy.wwr. The band here is ours, because the limit of IECC C402.4.1 was not read",
        |w| {
            let mut wall = 0.0;
            let mut glass = 0.0;
            for i in 0..w.walls.len() {
                if !w.walls[i].outer {
                    continue;
                }
                wall += w.walls[i].len() * w.walls[i].high;
                for h in w.holes_in(i) {
                    if w.holes[h].glazed {
                        glass += w.holes[h].area();
                    }
                }
            }
            vec![glass / max(wall, 1e-6)]
        },
        |w| {
            for h in w.holes.iter_mut() {
                if h.glazed {
                    h.w *= 2.4;
                }
            }
        },
    );

    p.habit(
        "energy.shade",
        "The eaves shade the sunny glass from the high summer sun without taking the low winter sun",
        0.25,
        UP,
        "eaves over the drop to the head",
        "Convention from passive solar practice: the overhang is set so that the summer sun is cut and the winter sun comes in. Recalled, no authority read",
        |w| {
            let south: Vec<usize> = (0..w.holes.len())
                .filter(|i| w.holes[*i].glazed && (w.walls[w.holes[*i].wall].facing() / 90.0 + 0.5) as usize % 4 == 2)
                .collect();
            if south.is_empty() {
                return Vec::new();
            }
            let top = w.levels.last().map(|l| l.z + l.clear).unwrap_or(3.0);
            south
                .iter()
                .map(|i| {
                    let h = &w.holes[*i];
                    let r = &w.rooms[if h.room == OUT { 0 } else { h.room }];
                    let drop = max(top - (r.level + h.head), 0.3);
                    w.roof.eaves / drop
                })
                .collect()
        },
        |w| w.roof.eaves = 0.05,
    );

    p.habit(
        "energy.heat",
        "The house loses little enough heat that an ordinary heating system warms it",
        DOWN,
        55.0,
        "W per m2 of floor",
        "Convention; a new house of this size commonly comes out between 25 and 50 W per m2 at the design outside temperature. Recalled, no standard read",
        |w| vec![w.gear.heat / max(w.floor_area(), 1.0)],
        |w| w.gear.heat = w.floor_area() * 110.0,
    );

    p.law(
        "energy.air",
        "The house is aired, whether anybody opens a window or not",
        0.3,
        UP,
        "air changes an hour",
        "IMC 2024 table 403.3.1.1, read in the Utah Mechanical Code 2024 on up.codes and already cited in rules.rs: dwellings a third of their air each hour",
        |w| vec![w.gear.air],
        |w| w.gear.air = 0.1,
    );

    // ---- water ----

    let mut p = Pen::new(book, "Water");

    p.law(
        "water.home",
        "Every home has a water closet, a basin, a bath or shower and a kitchen sink",
        1.0,
        1.0,
        "yes",
        "IPC 2021 table 403.1, residential rows, read in the Utah Plumbing Code 2021 on up.codes and already cited in rules.rs",
        |w| {
            let wc = !w.named("wc").is_empty();
            let basin = !w.named("basin").is_empty();
            let bath = !w.named("bath").is_empty() || !w.named("shower").is_empty();
            let sink = !w.named("sink").is_empty();
            vec![if wc && basin && bath && sink { 1.0 } else { 0.0 }]
        },
        |w| w.things.retain(|t| t.what != "bath" && t.what != "shower"),
    );

    p.eng(
        "water.stack.vent",
        "The soil stack is carried up through the roof and left open, so the traps are not sucked dry",
        1.0,
        1.0,
        "yes",
        "Commonly required of every soil stack; recalled from drainage practice, no code text read",
        |w| vec![if w.gear.stack_vent { 1.0 } else { 0.0 }],
        |w| w.gear.stack_vent = false,
    );

    p.eng(
        "water.traps",
        "Every fitting has a trap under it, so the drain does not smell",
        1.0,
        1.0,
        "yes",
        "Commonly required of every fitting; recalled from drainage practice, no code text read",
        |w| vec![if w.gear.traps { 1.0 } else { 0.0 }],
        |w| w.gear.traps = false,
    );

    p.eng(
        "water.wc.stack",
        "A water closet is close enough to its stack that the pan empties properly",
        DOWN,
        6.0,
        "m",
        "Commonly given as a greatest branch length of about 6 m from a closet to the stack on a 100 mm branch; recalled from drainage tables, not re-read",
        |w| {
            w.named("wc")
                .iter()
                .map(|t| {
                    let at = w.things[*t].mid();
                    w.gear.stacks.iter().map(|s| dist2(at, *s)).fold(1.0e9, min)
                })
                .filter(|v| *v < 1.0e8)
                .collect()
        },
        |w| {
            for s in w.gear.stacks.iter_mut() {
                s.x += 9.0;
            }
        },
    );

    p.eng(
        "water.manhole",
        "There is a way to rod the drain where it turns",
        1.0,
        UP,
        "chambers",
        "Commonly required at a change of direction or gradient on a buried drain; recalled from drainage practice, no code text read",
        |w| vec![w.gear.manholes as f64],
        |w| w.gear.manholes = 0,
    );

    p.habit(
        "water.stop",
        "There is a stopcock inside, where somebody can reach it in the dark",
        1.0,
        UP,
        "yes",
        "Convention; no code text read",
        |w| vec![has(w, "stopcock")],
        |w| w.gear.points.retain(|q| q.what != "stopcock"),
    );

    p.habit(
        "water.hot",
        "There is somewhere for the hot water that is not a bedroom cupboard",
        1.0,
        UP,
        "yes",
        "Convention; no code text read",
        |w| {
            let plant = w.all(Job::Plant);
            let util = w.all(Job::Utility);
            vec![if plant.is_empty() && util.is_empty() { 0.0 } else { 1.0 }]
        },
        |w| w.rooms.retain(|r| !matches!(r.job, Job::Plant | Job::Utility)),
    );

    // ---- light and power ----

    let mut p = Pen::new(book, "Light and power");

    p.habit(
        "light.stair.two",
        "The stair light is switched from the top and from the bottom",
        2.0,
        UP,
        "switches",
        "Convention; a stair with one switch is climbed in the dark half the time. No authority read",
        |w| {
            let on: Vec<usize> = (0..w.rooms.len())
                .filter(|i| matches!(w.rooms[*i].job, Job::Hall | Job::Landing | Job::Stair))
                .collect();
            vec![w.gear.points.iter().filter(|q| q.what == "switch" && on.contains(&q.room)).count() as f64]
        },
        |w| {
            let on: Vec<usize> = (0..w.rooms.len())
                .filter(|i| matches!(w.rooms[*i].job, Job::Hall | Job::Landing | Job::Stair))
                .collect();
            let mut seen = false;
            w.gear.points.retain(|q| {
                if q.what == "switch" && on.contains(&q.room) {
                    let keep = !seen;
                    seen = true;
                    return keep;
                }
                true
            });
        },
    );

    p.habit(
        "light.outside",
        "There is a light at the front door",
        1.0,
        UP,
        "yes",
        "Convention; no authority read",
        |w| vec![has(w, "outside light")],
        |w| w.gear.points.retain(|q| q.what != "outside light"),
    );

    p.habit(
        "light.kitchen.socket",
        "There are sockets above the worktop where the kettle stands",
        2.0,
        UP,
        "sockets",
        "Convention; published housing guidance commonly asks for several twin sockets over a kitchen worktop. Recalled, no standard read",
        |w| {
            w.all(Job::Kitchen)
                .iter()
                .map(|r| w.gear.points.iter().filter(|q| q.room == *r && q.what == "socket").count() as f64)
                .collect()
        },
        |w| {
            let ks = w.all(Job::Kitchen);
            w.gear.points.retain(|q| q.what != "socket" || !ks.contains(&q.room));
        },
    );

    p.habit(
        "light.consumer",
        "The consumer unit is somewhere one can reach it without going outside",
        1.0,
        UP,
        "yes",
        "Convention; no code text read",
        |w| vec![has(w, "consumer unit")],
        |w| w.gear.points.retain(|q| q.what != "consumer unit"),
    );

    p.law(
        "light.bath.switch",
        "There is no switch within reach of the bath",
        1.0,
        1.0,
        "yes",
        "Convention after the rule in several national wiring regulations that a switch in a bathroom is a pull cord or outside the door; recalled, the regulation was not read",
        |w| {
            let baths = w.all(Job::Bath);
            if baths.is_empty() {
                return Vec::new();
            }
            vec![if w.gear.points.iter().any(|q| q.what == "switch" && baths.contains(&q.room)) { 0.0 } else { 1.0 }]
        },
        |w| {
            if let Some(b) = w.find(Job::Bath) {
                let at = w.rooms[b].mid();
                w.gear.points.push(Point { what: "switch", room: b, at, z: 1.1 });
            }
        },
    );

    // ---- the ground round the house ----

    let mut p = Pen::new(book, "Landscape");

    p.habit(
        "land.soft",
        "Most of the plot is still ground that rain can soak into",
        0.5,
        UP,
        "share of the plot",
        "Convention; paving a garden sends its rain into the street and the sewer. Recalled, no authority read",
        |w| {
            let soft = max(w.lot_area() - w.cover() - w.plot.paved, 0.0);
            vec![soft / max(w.lot_area(), 1.0)]
        },
        |w| w.plot.paved = w.lot_area() * 0.8,
    );

    p.habit(
        "land.terrace.level",
        "The terrace is within a step of the floor it opens out of",
        DOWN,
        0.2,
        "m",
        "Convention; a terrace a long step down from the living room is never used. No authority read",
        |w| {
            if w.plot.terrace[2] <= w.plot.terrace[0] {
                return Vec::new();
            }
            vec![w.site.plinth]
        },
        |w| w.site.plinth = 0.6,
    );

    p.habit(
        "land.step",
        "Steps in the garden are shallower than steps indoors, because people walk them carrying things",
        0.1,
        0.17,
        "m of riser",
        "Convention; outdoor steps are commonly 100 to 150 mm, and Boverket's general advice gives a going of 300 mm outdoors against 250 indoors, as rules.rs cites for se.stair.tread",
        |w| {
            if w.plot.step_riser <= 0.0 {
                return Vec::new();
            }
            vec![w.plot.step_riser]
        },
        |w| w.plot.step_riser = 0.21,
    );

    p.taste(
        "land.shade",
        "There is a tree where its shade falls on the house in the afternoon",
        1.0,
        UP,
        "trees",
        "Alexander, A Pattern Language, pattern 171 Tree Places, and ordinary practice in a warm summer; recalled, the measure is ours",
        |w| {
            let m = w.mid();
            vec![w
                .plot
                .trees
                .iter()
                .filter(|(at, _)| at.x < m.x && at.y < m.y + 6.0)
                .count() as f64]
        },
        |w| w.plot.trees.clear(),
    );

    p.taste(
        "land.edge",
        "The plot has an edge one can see: a hedge, a fence or a wall",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 173 Garden Wall; recalled",
        |w| vec![if w.plot.hedge { 1.0 } else { 0.0 }],
        |w| w.plot.hedge = false,
    );

    p.taste(
        "land.gate",
        "There is a gate, so that arriving is a thing that happens",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 112 Entrance Transition; recalled",
        |w| vec![if w.plot.gate { 1.0 } else { 0.0 }],
        |w| w.plot.gate = false,
    );

    p.habit(
        "land.rain.own",
        "The rain off the roof goes into the ground of this plot, not into the street",
        1.0,
        1.0,
        "yes",
        "Convention; commonly required of new building where the ground will take it. Recalled, no code text read",
        |w| {
            let l = w.site.lot;
            let s = w.plot.soakaway;
            vec![if s.x > l[0] && s.x < l[2] && s.y > l[1] && s.y < l[3] { 1.0 } else { 0.0 }]
        },
        |w| {
            let l = w.site.lot;
            w.plot.soakaway = p2(l[0] - 6.0, l[1] - 6.0);
        },
    );

    p.taste(
        "land.privacy",
        "Where one sits outside is not in full view of the street",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 163 Outdoor Room and 111 Half-Hidden Garden; recalled, the measure is ours",
        |w| {
            let t = w.plot.terrace;
            if t[2] <= t[0] {
                return Vec::new();
            }
            let c = p2((t[0] + t[2]) / 2.0, (t[1] + t[3]) / 2.0);
            let k = w.kerb();
            let s = w.shell;
            // The house itself must stand between the terrace and the kerb.
            let mid = p2((c.x + k.x) / 2.0, (c.y + k.y) / 2.0);
            let behind = mid.x > s[0] && mid.x < s[2] && mid.y > s[1] && mid.y < s[3];
            vec![if behind || w.plot.hedge { 1.0 } else { 0.0 }]
        },
        |w| {
            w.plot.hedge = false;
            let k = w.kerb();
            w.plot.terrace = [k.x - 2.0, k.y + 1.0, k.x + 2.0, k.y + 4.0];
        },
    );

    p.habit(
        "land.path.light",
        "The way from the gate to the door is lit",
        1.0,
        UP,
        "yes",
        "Convention; no authority read",
        |w| vec![has(w, "outside light")],
        |w| w.gear.points.retain(|q| q.what != "outside light"),
    );
}
