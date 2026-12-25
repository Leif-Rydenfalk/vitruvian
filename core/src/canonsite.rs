//! Rules of the ground: sun, wind, slope, the way in, the drive, water off
//! the land, neighbours and privacy.

use crate::canon::{Pen, DOWN, UP};
use crate::math::*;
use crate::works::*;

pub fn add(book: &mut Vec<crate::canon::Canon>) {
    let mut p = Pen::new(book, "Site");

    p.taste(
        "site.sun.living",
        "The room people sit in all day has a window on a face that gets sun, not a north wall only",
        0.45,
        UP,
        "share of due south",
        "Alexander, A Pattern Language, pattern 128 Indoor Sunlight, recalled not re-read; the measure is ours",
        |w| w.all(Job::Living).iter().map(|r| w.sun_of(*r)).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                h.glazed = h.glazed && !matches!(w.rooms.get(h.room).map(|r| r.job), Some(Job::Living));
            }
        },
    );

    p.taste(
        "site.sun.kitchen",
        "The kitchen gets morning sun, so breakfast is not eaten in the dark",
        0.2,
        UP,
        "share of due south",
        "Alexander, A Pattern Language, pattern 138 Sleeping to the East and the sun side of a house; recalled, and the measure is ours",
        |w| w.all(Job::Kitchen).iter().map(|r| w.sun_of(*r)).collect(),
        |w| {
            for h in w.holes.iter_mut() {
                if matches!(w.rooms.get(h.room).map(|r| r.job), Some(Job::Kitchen)) {
                    h.glazed = false;
                }
            }
        },
    );

    p.taste(
        "site.sun.terrace",
        "The terrace lies on the sunny side of the house, not in its shadow",
        0.0,
        UP,
        "m towards the sun",
        "Ours: a terrace in the shade of its own house is never sat on",
        |w| {
            let m = w.mid();
            let t = p2((w.plot.terrace[0] + w.plot.terrace[2]) / 2.0, (w.plot.terrace[1] + w.plot.terrace[3]) / 2.0);
            if w.plot.terrace[2] <= w.plot.terrace[0] {
                return Vec::new();
            }
            vec![m.y - t.y]
        },
        |w| {
            let d = w.shell[3] - w.shell[1] + 4.0;
            w.plot.terrace[1] += d;
            w.plot.terrace[3] += d;
        },
    );

    p.habit(
        "site.slope.build",
        "The ground under the house is flat enough to build on without a retaining wall above head height",
        DOWN,
        0.2,
        "rise over run",
        "Convention: beyond about one in five a house needs cut, fill and retaining; no authority read",
        |w| vec![w.site.slope],
        |w| w.site.slope = 0.35,
    );

    p.habit(
        "site.slope.cut",
        "No earth is held back by a wall taller than this without a design of its own",
        DOWN,
        1.2,
        "m",
        "Convention: 1.2 m is the usual height above which a retaining wall is designed, recalled not re-read",
        |w| vec![w.site.slope * (w.shell[3] - w.shell[1]) / 2.0],
        |w| w.site.slope = 0.4,
    );

    p.habit(
        "site.drive.slope",
        "The drive is not steeper than this, so a car does not ground or slide in ice",
        DOWN,
        0.125,
        "rise over run",
        "Convention after commonly quoted driveway guidance of one in eight, recalled not re-read",
        |w| vec![w.plot.drive_slope],
        |w| w.plot.drive_slope = 0.22,
    );
    p.mend(|w| w.plot.drive_slope = min(w.plot.drive_slope, 0.11));

    p.habit(
        "site.drive.width",
        "A drive for one car is at least this wide between its edges",
        2.4,
        UP,
        "m",
        "Convention after the common 2.4 by 4.8 m parking bay, recalled not re-read",
        |w| vec![w.plot.drive_wide],
        |w| w.plot.drive_wide = 1.7,
    );
    p.mend(|w| w.plot.drive_wide = max(w.plot.drive_wide, 3.0));

    p.habit(
        "site.drive.length",
        "A car stands on the drive clear of the footway",
        4.8,
        UP,
        "m",
        "Convention after the common 4.8 m parking bay length, recalled not re-read",
        |w| vec![w.plot.drive_long],
        |w| w.plot.drive_long = 3.2,
    );
    p.mend(|w| w.plot.drive_long = max(w.plot.drive_long, 5.2));

    p.habit(
        "site.drive.turn",
        "Where the drive is long, there is room to turn, so nobody reverses into the street",
        5.5,
        UP,
        "m across",
        "Convention: a car turns in about 11 m across, so a three point turn wants about 5.5 m of width; recalled, no authority read",
        |w| if w.plot.drive_long > 15.0 { vec![w.plot.turn] } else { Vec::new() },
        |w| {
            w.plot.drive_long = 22.0;
            w.plot.turn = 3.0;
        },
    );

    p.habit(
        "site.path.width",
        "The path to the front door is wide enough for two to pass, or for one with shopping",
        0.9,
        UP,
        "m",
        "ADA 2010 403.5.1 gives 0.915 m for an accessible route; for a private path this is our habit",
        |w| vec![w.plot.path_wide],
        |w| w.plot.path_wide = 0.6,
    );
    p.mend(|w| w.plot.path_wide = max(w.plot.path_wide, 1.2));

    p.habit(
        "site.path.slope",
        "The path to the door is gentle enough not to be a ramp",
        DOWN,
        0.05,
        "rise over run",
        "ADA 2010 405.2 calls anything steeper than one in twenty a ramp, which then needs rails and landings",
        |w| vec![w.plot.path_slope],
        |w| w.plot.path_slope = 0.1,
    );

    p.eng(
        "site.paving.fall",
        "Paving beside the house falls away from the wall",
        0.0125,
        UP,
        "rise over run",
        "Convention after the commonly given fall of one in sixty to one in eighty on paving, recalled not re-read",
        |w| vec![w.plot.paving_fall],
        |w| w.plot.paving_fall = -0.01,
    );
    p.mend(|w| w.plot.paving_fall = max(w.plot.paving_fall, 0.017));

    p.eng(
        "site.damp.ground",
        "The damp course stands clear above the finished ground, so rain splashing off the paving stays below it",
        0.15,
        UP,
        "m",
        "Commonly given as 150 mm, two brick courses, above finished ground; recalled from building practice, no code text read",
        |w| vec![w.base.damp],
        |w| w.base.damp = 0.05,
    );
    p.mend(|w| w.base.damp = max(w.base.damp, 0.15));

    p.eng(
        "site.found.frost",
        "The underside of the footing lies below the frost line",
        0.0,
        UP,
        "m below frost",
        "IRC R403.1.4: footings below the frost line of the locality and at least 12 in below undisturbed ground",
        |w| vec![w.base.deep - w.site.frost],
        |w| w.base.deep = w.site.frost * 0.5,
    );
    p.mend(|w| w.base.deep = max(w.base.deep, w.site.frost + 0.1));

    p.eng(
        "site.found.least",
        "No footing is shallower than this, whatever the frost",
        0.45,
        UP,
        "m",
        "IRC R403.1.4 gives 12 in below undisturbed ground; 0.45 m is that rounded up, which is ours",
        |w| vec![w.base.deep],
        |w| w.base.deep = 0.2,
    );

    p.habit(
        "site.soak.away",
        "Rainwater soaks away far enough from the house not to wet its footings",
        5.0,
        UP,
        "m",
        "Commonly given as at least 5 m from a building; recalled from drainage practice, no code text read",
        |w| {
            let m = w.mid();
            vec![dist2(m, w.plot.soakaway) - (w.shell[2] - w.shell[0]) / 2.0]
        },
        |w| {
            let m = w.mid();
            w.plot.soakaway = p2(m.x + 1.0, m.y + 1.0);
        },
    );

    p.eng(
        "site.drain.fall",
        "The foul drain falls steeply enough to carry solids and gently enough not to leave them behind",
        0.009,
        0.025,
        "rise over run",
        "Commonly given for a 100 mm foul drain as between one in forty and one in a hundred and ten; recalled, no code text read",
        |w| vec![w.gear.drain_fall],
        |w| w.gear.drain_fall = 0.004,
    );
    p.mend(|w| w.gear.drain_fall = limit(w.gear.drain_fall, 0.012, 0.022));

    p.eng(
        "site.water.deep",
        "The water main is buried deep enough not to freeze and shallow enough to dig up",
        0.75,
        1.35,
        "m",
        "Commonly given as between 750 and 1350 mm of cover; recalled from water regulations, text not read",
        |w| vec![w.gear.main_deep],
        |w| w.gear.main_deep = 0.4,
    );

    p.law(
        "site.lot.wall",
        "The building stands clear of the plot line",
        1.524,
        UP,
        "m",
        "Commonly given for walls without a fire rating, IRC table R302.1, as already cited in rules.rs",
        |w| {
            let l = w.site.lot;
            let s = w.shell;
            vec![s[0] - l[0], s[1] - l[1], l[2] - s[2], l[3] - s[3]]
        },
        |w| w.shell[0] = w.site.lot[0] + 0.4,
    );

    p.habit(
        "site.neighbour.face",
        "Habitable windows do not look straight into a neighbour's at close range",
        11.0,
        UP,
        "m",
        "Convention after the widely used twenty one metre rule between facing habitable windows, halved here because only one side is ours; recalled, no authority read",
        |w| w.site.near.iter().map(|d| *d).collect(),
        |w| w.site.near[0] = 4.0,
    );

    p.habit(
        "site.lot.cover",
        "The house does not eat the whole plot",
        DOWN,
        0.45,
        "share of the plot",
        "Convention; coverage limits vary by district, and the New York City Zoning Resolution 23-361 is the one already cited in rules.rs",
        |w| vec![w.cover() / max(w.lot_area(), 1.0)],
        |w| {
            w.site.lot[2] = w.shell[2] + 1.6;
            w.site.lot[3] = w.shell[3] + 1.6;
            w.site.lot[0] = w.shell[0] - 1.6;
            w.site.lot[1] = w.shell[1] - 1.6;
        },
    );

    p.habit(
        "site.garden.deep",
        "There is a garden behind the house deep enough to be private and to sit in",
        8.0,
        UP,
        "m",
        "Convention; commonly given guidance for private rear gardens is about 10 m, recalled not re-read",
        |w| {
            let l = w.site.lot;
            let s = w.shell;
            vec![match w.site.street_side {
                0 => l[3] - s[3],
                1 => s[0] - l[0],
                2 => s[1] - l[1],
                _ => l[2] - s[2],
            }]
        },
        |w| {
            w.site.lot[3] = w.shell[3] + 3.0;
        },
    );

    p.law(
        "site.street.set",
        "The front wall stands back from the street as the district asks",
        3.048,
        UP,
        "m",
        "New York City Zoning Resolution 23-321, the front yard rule already cited in rules.rs",
        |w| {
            let k = w.kerb();
            let s = w.shell;
            vec![match w.site.street_side {
                0 => s[1] - k.y,
                1 => k.x - s[2],
                2 => k.y - s[3],
                _ => s[0] - k.x,
            }]
        },
        |w| {
            let d = w.shell[1] - w.site.lot[1] - 1.0;
            w.shell[1] -= d;
            w.shell[3] -= d;
        },
    );

    p.taste(
        "site.door.seen",
        "The front door is seen from the street, with nothing standing in front of it",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 110 Main Entrance; recalled, and the measure is ours",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            let k = w.kerb();
            let mut clear = 1.0;
            for (at, wide) in w.plot.trees.iter() {
                // A tree on the sight line, within its own spread.
                let v = p2(k.x - d.x, k.y - d.y);
                let l = max(dist2(k, d), 1e-6);
                let t = limit(((at.x - d.x) * v.x + (at.y - d.y) * v.y) / (l * l), 0.0, 1.0);
                if dist2(*at, p2(d.x + v.x * t, d.y + v.y * t)) < wide / 2.0 {
                    clear = 0.0;
                }
            }
            vec![clear]
        },
        |w| {
            if let Some((d, _)) = w.front_door() {
                let k = w.kerb();
                w.plot.trees.push((p2((d.x + k.x) / 2.0, (d.y + k.y) / 2.0), 6.0));
            }
        },
    );

    p.taste(
        "site.door.face",
        "The front door is on the face that one arrives at, not round the back",
        0.3,
        UP,
        "agreement with the way in",
        "Ours: a visitor should not have to walk round a house to find the door",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            let m = w.mid();
            let s = w.to_street();
            let v = p2(d.x - m.x, d.y - m.y);
            let l = max(dist2(m, d), 1e-6);
            vec![(v.x * s.x + v.y * s.y) / l]
        },
        |w| {
            if let Some((d, _)) = w.front_door() {
                let m = w.mid();
                for e in w.doors.iter_mut() {
                    if e.1 == OUT && e.0 == w.entry {
                        e.2 = p2(d.x, m.y + (m.y - d.y));
                    }
                }
            }
        },
    );

    p.habit(
        "site.car.door",
        "From the car to the front door is a short walk in the rain",
        DOWN,
        25.0,
        "m",
        "Convention; nobody carries shopping far. No authority read",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            let k = w.kerb();
            vec![dist2(d, k)]
        },
        |w| {
            let l = w.site.lot;
            w.site.lot[1] = l[1] - 40.0;
        },
    );

    p.habit(
        "site.bins",
        "The bins stand where they can be wheeled to the kerb without going through the house",
        DOWN,
        25.0,
        "m to the kerb",
        "Convention after the commonly quoted 25 m carrying distance for household waste, recalled not re-read",
        |w| vec![dist2(w.plot.bins, w.kerb())],
        |w| {
            let k = w.kerb();
            w.plot.bins = p2(k.x, k.y + 48.0);
        },
    );

    p.taste(
        "site.bins.hidden",
        "The bins do not stand in front of a living room window",
        3.0,
        UP,
        "m from the living room",
        "Ours",
        |w| w.all(Job::Living).iter().map(|r| dist2(w.rooms[*r].mid(), w.plot.bins)).collect(),
        |w| {
            if let Some(r) = w.find(Job::Living) {
                w.plot.bins = w.rooms[r].mid();
            }
        },
    );

    p.habit(
        "site.tree.near",
        "No tree stands so close that its roots reach the footings or its crown the roof",
        0.0,
        UP,
        "m clear of the wall",
        "Convention after arboricultural guidance that a broadleaf on shrinkable clay is kept about its mature height away; recalled, no authority read",
        |w| {
            let s = w.shell;
            w.plot
                .trees
                .iter()
                .map(|(at, wide)| {
                    let q = p2(limit(at.x, s[0], s[2]), limit(at.y, s[1], s[3]));
                    dist2(*at, q) - wide / 2.0 - 1.0
                })
                .collect()
        },
        |w| {
            let m = w.mid();
            w.plot.trees.push((p2(m.x, w.shell[1] - 0.5), 8.0));
        },
    );

    p.taste(
        "site.wind.door",
        "The front door does not face straight into the wind without a porch to break it",
        1.0,
        1.0,
        "yes",
        "Ours, after the sheltered entrance of Alexander's pattern 110 and ordinary practice in a windy place",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            let m = w.mid();
            let v = p2(d.x - m.x, d.y - m.y);
            let l = max(dist2(m, d), 1e-6);
            let a = w.site.wind * PI / 180.0;
            let wind = p2(sin(a), cos(a));
            let face = (v.x * wind.x + v.y * wind.y) / l;
            let porch = w.find(Job::Porch).is_some();
            vec![if face < 0.7 || porch { 1.0 } else { 0.0 }]
        },
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return,
            };
            let m = w.mid();
            w.site.wind = angle(d.x - m.x, d.y - m.y) * 180.0 / PI;
            w.rooms.retain(|r| r.job != Job::Porch);
        },
    );

    p.habit(
        "site.plinth",
        "The ground floor stands above the ground outside it",
        0.1,
        UP,
        "m",
        "Convention; a floor level with the garden takes in water. Commonly 150 mm, recalled not re-read",
        |w| vec![w.site.plinth],
        |w| w.site.plinth = 0.0,
    );
    p.mend(|w| w.site.plinth = max(w.site.plinth, 0.15));

    p.taste(
        "site.quiet.beds",
        "Bedrooms do not all face a busy street",
        0.0,
        UP,
        "share away from the street",
        "Ours: on a busy street the sleeping rooms look at the garden",
        |w| {
            if w.site.traffic < 0.5 {
                return Vec::new();
            }
            let beds = w.all(Job::Bed);
            if beds.is_empty() {
                return Vec::new();
            }
            let s = w.to_street();
            let m = w.mid();
            let away = beds
                .iter()
                .filter(|r| {
                    let q = w.rooms[**r].mid();
                    (q.x - m.x) * s.x + (q.y - m.y) * s.y < 0.0
                })
                .count();
            vec![away as f64 - 0.5]
        },
        |w| {
            w.site.traffic = 1.0;
            let s = w.to_street();
            let m = w.mid();
            let d = p2(s.x * 12.0, s.y * 12.0);
            for r in w.rooms.iter_mut() {
                if r.job == Job::Bed {
                    let q = r.mid();
                    if (q.x - m.x) * s.x + (q.y - m.y) * s.y < 0.0 {
                        r.r = [r.r[0] + d.x, r.r[1] + d.y, r.r[2] + d.x, r.r[3] + d.y];
                    }
                }
            }
        },
    );

    p.habit(
        "site.terrace.size",
        "The terrace holds a table and chairs with room to walk round them",
        10.0,
        UP,
        "m2",
        "Convention: a table for six with chairs pulled out wants about 3 by 3 m; recalled, no authority read",
        |w| {
            let t = w.plot.terrace;
            if t[2] <= t[0] {
                return Vec::new();
            }
            vec![(t[2] - t[0]) * (t[3] - t[1])]
        },
        |w| {
            w.plot.terrace[2] = w.plot.terrace[0] + 1.5;
            w.plot.terrace[3] = w.plot.terrace[1] + 1.5;
        },
    );

    p.habit(
        "site.terrace.deep",
        "The terrace is deep enough to put a chair on without blocking the door",
        2.4,
        UP,
        "m",
        "Convention: a chair pulled out needs about 0.9 m, a table 0.9 m, and a way past 0.6 m",
        |w| {
            let t = w.plot.terrace;
            if t[2] <= t[0] {
                return Vec::new();
            }
            vec![min(t[2] - t[0], t[3] - t[1])]
        },
        |w| w.plot.terrace[3] = w.plot.terrace[1] + 1.2,
    );

    p.taste(
        "site.terrace.door",
        "The terrace lies outside a room one sits in, not outside a store",
        1.0,
        1.0,
        "yes",
        "Alexander, A Pattern Language, pattern 163 Outdoor Room; recalled, and the measure is ours",
        |w| {
            let t = w.plot.terrace;
            if t[2] <= t[0] {
                return Vec::new();
            }
            let c = p2((t[0] + t[2]) / 2.0, (t[1] + t[3]) / 2.0);
            let mut best = 1.0e9;
            let mut good = 0.0;
            for i in 0..w.rooms.len() {
                if w.rooms[i].storey != 0 || !w.rooms[i].job.inside() {
                    continue;
                }
                let d = dist2(w.rooms[i].mid(), c);
                if d < best {
                    best = d;
                    good = if matches!(w.rooms[i].job, Job::Living | Job::Dining | Job::Kitchen) { 1.0 } else { 0.0 };
                }
            }
            vec![good]
        },
        |w| {
            if let Some(r) = w.find(Job::Store).or_else(|| w.find(Job::Utility)) {
                let m = w.rooms[r].mid();
                w.plot.terrace = [m.x - 2.0, m.y - 6.0, m.x + 2.0, m.y - 2.0];
            }
        },
    );

    p.habit(
        "site.garden.slope",
        "The garden one sits in is flat enough for a chair to stand",
        DOWN,
        0.1,
        "rise over run",
        "Convention; no authority read",
        |w| vec![w.site.slope],
        |w| w.site.slope = 0.18,
    );

    p.taste(
        "site.shadow.south",
        "The house does not stand so close to the sunny boundary that it shades its own garden all winter",
        0.5,
        UP,
        "share of its height",
        "Convention after the commonly used twenty five degree rule for daylight between buildings, recalled not re-read",
        |w| {
            let gap = w.shell[1] - w.site.lot[1];
            vec![gap / max(w.top(), 1.0)]
        },
        |w| {
            let d = w.shell[1] - w.site.lot[1] - 0.5;
            w.shell[1] -= d;
            w.shell[3] -= d;
        },
    );

    p.habit(
        "site.street.width",
        "The street the house is reached from is wide enough for two cars and a fire engine",
        5.5,
        UP,
        "m",
        "Convention; the Swedish building statute of 1874 already cited in rules.rs asks for far more in a town, and fire access guidance commonly asks about 3.7 m of carriageway",
        |w| vec![w.site.street_wide],
        |w| w.site.street_wide = 3.0,
    );

    p.habit(
        "site.fire.reach",
        "A fire appliance can stand within reach of the front door",
        DOWN,
        45.0,
        "m",
        "Commonly given as 45 m from an appliance to the furthest point of a dwelling; recalled from fire access guidance, text not read",
        |w| {
            let d = match w.front_door() {
                Some(d) => d.0,
                None => return Vec::new(),
            };
            vec![dist2(d, w.kerb())]
        },
        |w| {
            w.site.lot[1] -= 60.0;
        },
    );
}
