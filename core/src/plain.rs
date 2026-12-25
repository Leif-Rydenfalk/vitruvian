//! One plain house, decided before it is drawn.
//!
//! An ordinary detached two storey family house. It is set out on a grid of
//! structural bays, so that every wall of the upper storey stands on a wall
//! of the lower one and every floor finds its two supports. The structure is
//! asked for first, through hold.rs; where the answer is no, the plan changes
//! and the question is asked again. Only then is anything drawn.
//!
//! The variety is in the plan and the form, not in the colour: the number of
//! bays, their widths, the depth of the two ranks, which side the hall is on,
//! which rooms take which bay, whether a bay is split, the roof, the eaves,
//! the openings and the ground round it all follow from the seed.

use crate::canon;
use crate::hold;
use crate::math::*;
use crate::works::*;

/// Round to the module, so that blocks and boards cut square.
fn mod10(v: f64) -> f64 {
    let k = v * 10.0;
    let n = (k + 0.5) as i64 as f64;
    n / 10.0
}

/// What a bay holds on one storey: the room in the front rank and the one in
/// the rear rank, or one room through both.
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    Through(Job),
    Split(Job, Job),
}

struct Draft {
    /// The x of each bay line, from 0 to the length of the house.
    xs: Vec<f64>,
    /// Which bay the hall is in.
    hall: usize,
    front: f64,
    rear: f64,
    ground: Vec<Fill>,
    upper: Vec<Fill>,
    /// A corridor along the front of the upper storey, 0 where none.
    passage: f64,
}

fn bays(d: &Draft, i: usize) -> (f64, f64) {
    (d.xs[i], d.xs[i + 1])
}

/// The plan of one house, before anything is measured.
fn draft(rng: &mut Rng) -> Draft {
    // The hall is a narrow bay of its own, so that the stair and the landing
    // stand over one another and the rooms keep whole bays.
    let hw = mod10(rng.range(2.1, 2.7));
    let rooms = if rng.chance(0.45) { 2 } else { 3 };
    let mut widths: Vec<f64> = Vec::new();
    for _ in 0..rooms {
        widths.push(mod10(rng.range(3.1, 4.4)));
    }
    // Where the hall sits among them.
    let hall = if rooms == 2 {
        if rng.chance(0.5) {
            1
        } else {
            0
        }
    } else {
        rng.below(2) + 1
    };
    let mut xs = vec![0.0];
    let mut k = 0;
    for i in 0..rooms + 1 {
        let w = if i == hall {
            hw
        } else {
            let v = widths[k];
            k += 1;
            v
        };
        let last = xs[xs.len() - 1];
        xs.push(mod10(last + w));
    }
    let front = mod10(rng.range(3.5, 4.4));
    let rear = mod10(rng.range(4.0, 5.1));
    Draft { xs, hall, front, rear, ground: Vec::new(), upper: Vec::new(), passage: 0.0 }
}

/// Which rooms go in which bay, downstairs and up.
fn fill(d: &mut Draft, rng: &mut Rng) {
    let n = d.xs.len() - 1;
    let hall = d.hall;
    // Downstairs: the hall runs through, with the cloakroom behind it.
    let mut g: Vec<Fill> = Vec::new();
    let mut u: Vec<Fill> = Vec::new();
    // The rooms to place, in the order they are wanted beside the hall.
    let garden_side = rng.chance(0.5);
    let mut left_first = true;
    for i in 0..n {
        if i == hall {
            g.push(Fill::Split(Job::Hall, Job::Wc));
            u.push(Fill::Split(Job::Landing, Job::Bath));
            continue;
        }
        let beside = i + 1 == hall || i == hall + 1;
        let f = if beside && left_first {
            left_first = false;
            // The bay next to the hall takes the two rooms one sits in.
            if garden_side {
                Fill::Split(Job::Dining, Job::Living)
            } else {
                Fill::Split(Job::Living, Job::Dining)
            }
        } else if beside {
            Fill::Split(Job::Study, Job::Kitchen)
        } else if rng.chance(0.5) {
            Fill::Split(Job::Utility, Job::Kitchen)
        } else {
            Fill::Through(Job::Living)
        };
        g.push(f);
        // Upstairs the same bay is one bedroom or two.
        let wide = d.xs[i + 1] - d.xs[i];
        let two = wide > 3.4 && rng.chance(0.7);
        u.push(if two { Fill::Split(Job::Bed, Job::Bed) } else { Fill::Through(Job::Bed) });
    }
    // Every house needs one kitchen and no more.
    let kitchens = g
        .iter()
        .filter(|f| matches!(f, Fill::Split(_, Job::Kitchen) | Fill::Split(Job::Kitchen, _)))
        .count();
    if kitchens == 0 {
        for i in 0..n {
            if i != hall {
                g[i] = Fill::Split(Job::Dining, Job::Kitchen);
                break;
            }
        }
    }
    // A bay two away from the hall is reached along a corridor upstairs.
    let far = (0..n).any(|i| {
        let away = if i > hall { i - hall } else { hall - i };
        away > 1
    });
    d.passage = if far { 1.0 } else { 0.0 };
    d.ground = g;
    d.upper = u;
}

/// Lays the rooms of one storey out of the bays.
fn rooms_of(d: &Draft, storey: usize, level: f64, clear: f64, out: &mut Vec<Room>) {
    let fills = if storey == 0 { &d.ground } else { &d.upper };
    let pass = if storey == 0 { 0.0 } else { d.passage };
    for i in 0..fills.len() {
        let (x0, x1) = bays(d, i);
        let keep = i == d.hall;
        let y0 = 0.0;
        let y1 = d.front + d.rear;
        let cut = d.front;
        let hall_bay = i == d.hall;
        let front_from = if hall_bay || pass <= 0.0 { y0 } else { y0 + pass };
        match fills[i] {
            Fill::Through(job) => {
                out.push(Room { job, tag: String::new(), storey, r: [x0, front_from, x1, y1], clear, level });
            }
            Fill::Split(a, b) => {
                out.push(Room { job: a, tag: String::new(), storey, r: [x0, front_from, x1, cut], clear, level });
                out.push(Room { job: b, tag: String::new(), storey, r: [x0, cut, x1, y1], clear, level });
            }
        }
        let _ = keep;
    }
    // The corridor along the front of the upper storey.
    if pass > 0.0 {
        let a = d.xs[0];
        let b = d.xs[d.xs.len() - 1];
        out.push(Room { job: Job::Corridor, tag: String::new(), storey, r: [a, 0.0, b, pass], clear, level });
    }
}

/// The house, decided. `seed` chooses everything.
pub fn design(seed: u64) -> Works {
    let mut rng = Rng::new(seed ^ 0x5eed_1f05);
    let mut d = draft(&mut rng);
    fill(&mut d, &mut rng);
    let long = d.xs[d.xs.len() - 1];
    let deep = d.front + d.rear;

    // ---- the structure, before anything else ----
    // The floors span from an outside wall to the spine wall between the two
    // ranks. If a rank is too deep for a joist, the plan is made shallower
    // and asked again.
    let live = 1.92;
    let dead = 0.8;
    let mut front = d.front;
    let mut rear = d.rear;
    let mut guard = 0;
    loop {
        let a = hold::floor(front, live, dead, 0.0);
        let b = hold::floor(rear, live, dead, 0.0);
        if a.is_ok() && b.is_ok() {
            break;
        }
        if a.is_err() {
            front -= 0.2;
        }
        if b.is_err() {
            rear -= 0.2;
        }
        guard += 1;
        if guard > 30 {
            break;
        }
    }
    d.front = mod10(front);
    d.rear = mod10(rear);
    let deep = d.front + d.rear;
    let span = max(d.front, d.rear);
    let fl = hold::floor(span, live, dead, 0.0);
    let fl_h = fl.clone().unwrap_or(hold::Hold {
        what: String::from("no joist found"),
        depth: 0.25,
        width: 0.047,
        gap: 0.3,
        weight: 0.14,
        thrust: 0.0,
        bear: 0.09,
        used: 9.0,
        source: "none",
    });

    // ---- the roof, asked for next, because it decides the top storey ----
    let covers = [Stuff::ClayTile, Stuff::Slate];
    let cover = covers[rng.below(2)];
    let least = hold::least_pitch(stuff_name(cover));
    let mut pitch = mod10(rng.range(max(least + 0.05, 0.62), 1.1) * 100.0) / 100.0;
    if pitch < least + 0.02 {
        pitch = least + 0.1;
    }
    let cw = hold::cover_weight(stuff_name(cover));
    let snow = 1.0;
    let ro = hold::roof(deep, pitch, cw, snow, true);
    let (rafter, rgap, rused) = match &ro {
        Ok(h) => (h.depth, h.gap, h.used),
        Err(_) => (0.245, 0.3, 9.0),
    };
    let slope = root(1.0 + pitch * pitch);
    let run = deep / 2.0 * slope;

    // ---- the storeys ----
    let clear0 = 2.5;
    let clear1 = 2.45;
    let deep0 = mod10((fl_h.depth + 0.07) * 100.0) / 100.0;
    // Storey heights come out in whole brick courses.
    let course = |v: f64| {
        let k = v / 0.075;
        let n = (k + 0.5) as i64 as f64;
        n * 0.075
    };
    let st0 = course(clear0 + deep0);
    let clear0 = st0 - deep0;
    let st1 = course(clear1 + deep0);
    let clear1 = st1 - deep0;
    let levels = vec![
        Level { z: 0.0, clear: clear0, deep: deep0, joist: fl_h.depth, gap: fl_h.gap, span, used: fl_h.used },
        Level { z: st0, clear: clear1, deep: deep0, joist: fl_h.depth, gap: fl_h.gap, span, used: fl_h.used },
    ];

    // ---- the rooms ----
    let mut rooms: Vec<Room> = Vec::new();
    rooms_of(&d, 0, 0.0, clear0, &mut rooms);
    rooms_of(&d, 1, st0, clear1, &mut rooms);
    // A technical room: the smallest service room downstairs becomes it.
    let mut named: Vec<usize> = Vec::new();
    for i in 0..rooms.len() {
        if rooms[i].storey == 0 && rooms[i].job == Job::Utility {
            named.push(i);
        }
    }
    if named.is_empty() {
        // Take a slice off the back of the cloakroom bay for the plant.
        if let Some(i) = (0..rooms.len()).find(|i| rooms[*i].job == Job::Wc && rooms[*i].storey == 0) {
            let r = rooms[i].r;
            if r[3] - r[1] > 3.2 {
                rooms[i].r[3] = r[1] + 1.8;
                rooms.push(Room { job: Job::Plant, tag: String::new(), storey: 0, r: [r[0], r[1] + 1.8, r[2], r[3]], clear: clear0, level: 0.0 });
            }
        }
    } else {
        let i = named[0];
        let r = rooms[i].r;
        if r[2] - r[0] > 3.0 {
            rooms[i].r[2] = r[0] + (r[2] - r[0]) * 0.55;
            rooms.push(Room { job: Job::Plant, tag: String::new(), storey: 0, r: [rooms[i].r[2], r[1], r[2], r[3]], clear: clear0, level: 0.0 });
        }
    }
    // Names, so that a picture can be asked for by room.
    let mut beds = 0;
    for r in rooms.iter_mut() {
        if r.job == Job::Bed {
            beds += 1;
            r.tag = format!("bedroom {}", beds);
        } else {
            r.tag = String::from(r.job.name());
        }
    }
    let entry = (0..rooms.len()).find(|i| rooms[*i].job == Job::Hall).unwrap_or(0);

    // ---- walls ----
    let shell = [0.0, 0.0, long, deep];
    let outer = outer_build();
    let spine = spine_build();
    let part = part_build();
    let mut walls: Vec<Wall> = Vec::new();
    for s in 0..2 {
        let high = if s == 0 { st0 } else { clear1 + deep0 };
        // The four outside walls, anticlockwise, so that open air is on the
        // right of a to b. Their centre lines lie outside the rooms, so that
        // the floor areas measured are the areas one walks on.
        let o = outer.t() / 2.0;
        let c = [p2(-o, -o), p2(long + o, -o), p2(long + o, deep + o), p2(-o, deep + o)];
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            walls.push(Wall { a: b, b: a, storey: s, high, make: outer.clone(), bears: true, outer: true, left: OUT, right: OUT, load: 0.0 });
        }
        // The spine wall between the two ranks.
        walls.push(Wall { a: p2(0.0, d.front), b: p2(long, d.front), storey: s, high, make: spine.clone(), bears: true, outer: false, left: OUT, right: OUT, load: 0.0 });
        // A cross wall on every bay line.
        for i in 1..d.xs.len() - 1 {
            walls.push(Wall { a: p2(d.xs[i], 0.0), b: p2(d.xs[i], deep), storey: s, high, make: part.clone(), bears: true, outer: false, left: OUT, right: OUT, load: 0.0 });
        }
    }
    // Which rooms lie each side of an inside wall.
    for i in 0..walls.len() {
        if walls[i].outer {
            continue;
        }
        let s = walls[i].storey;
        let mid = walls[i].at(walls[i].len() / 2.0);
        let d2 = walls[i].dir();
        let n = p2(-d2.y, d2.x);
        let near = |q: V2| (0..rooms.len()).find(|k| rooms[*k].storey == s && rooms[*k].holds(q));
        walls[i].left = near(p2(mid.x + n.x * 0.3, mid.y + n.y * 0.3)).unwrap_or(OUT);
        walls[i].right = near(p2(mid.x - n.x * 0.3, mid.y - n.y * 0.3)).unwrap_or(OUT);
    }
    // And which room is behind an outside wall, at each bay.
    for i in 0..walls.len() {
        if !walls[i].outer {
            continue;
        }
        let s = walls[i].storey;
        let mid = walls[i].at(walls[i].len() / 2.0);
        let dd = walls[i].dir();
        let n = p2(dd.y, -dd.x);
        let q = p2(mid.x - n.x * 0.4, mid.y - n.y * 0.4);
        walls[i].left = (0..rooms.len()).find(|k| rooms[*k].storey == s && rooms[*k].holds(q)).unwrap_or(OUT);
        walls[i].right = OUT;
    }

    // ---- the stair ----
    let (hx0, hx1) = bays(&d, d.hall);
    let rise = st0;
    let risers = max(ceil(rise / 0.19), 2.0) as usize;
    let riser = rise / risers as f64;
    let going = 0.26;
    let width = min(hx1 - hx0 - 0.4, 1.0);
    // A quarter landing where a straight flight would not fit the hall.
    let straight = (risers as f64 - 1.0) * going;
    let landing = if straight > d.front - 0.6 { width } else { 0.0 };
    let first = if landing > 0.0 { (risers * 2) / 3 } else { risers };
    let stair = Stair {
        r: [hx0 + 0.2, 0.6, hx0 + 0.2 + width, 0.6 + min(straight, d.front - 0.8)],
        from: entry,
        rise,
        risers,
        riser,
        going,
        width,
        landing,
        first,
        headroom: 2.05,
        rail: 0.9,
        gap: 0.09,
        winders: false,
        up: p2(0.0, 1.0),
    };

    // ---- the roof ----
    let ridge = clear1 + (deep / 2.0) * pitch;
    let eaves = mod10(rng.range(0.35, 0.65) * 100.0) / 100.0;
    let form = if rng.chance(0.65) { RoofForm::Gable } else { RoofForm::Hip };
    let roof = Roof {
        form,
        pitch,
        cover,
        rafter,
        gap: rgap,
        run,
        used: rused,
        purlin: run > 4.5,
        eaves,
        verge: if form == RoofForm::Hip { 0.0 } else { mod10(rng.range(0.1, 0.35) * 100.0) / 100.0 },
        gutter: 0.112,
        fall: 0.003,
        pipes: Vec::new(),
        each_pipe: 55.0,
        dormers: Vec::new(),
        valleys: 0,
        chimney: 0.0,
        flashed: true,
        vented: true,
        ridge,
        make: roof_build(),
    };

    // ---- the ground ----
    let street_side = rng.below(4);
    let frontage = 9.0 + rng.range(0.0, 7.0);
    let lot = [-frontage / 2.0, -9.0, long + frontage / 2.0, deep + 13.0];
    let lot = match street_side {
        0 => lot,
        1 => [-9.0, -frontage / 2.0, long + 13.0, deep + frontage / 2.0],
        2 => [-frontage / 2.0, -13.0, long + frontage / 2.0, deep + 9.0],
        _ => [-13.0, -frontage / 2.0, long + 9.0, deep + frontage / 2.0],
    };
    let site = Site {
        lot,
        slope: rng.range(0.0, 0.12),
        falls: p2(0.0, -1.0),
        garden: 180.0,
        street_side,
        street_wide: rng.range(5.6, 9.0),
        traffic: rng.range(0.0, 1.0),
        wind: rng.range(0.0, 360.0),
        gust: 24.0,
        near: [12.0, 14.0, 13.0, 15.0],
        plinth: 0.15,
        zone: 5,
        frost: 0.6,
    };

    // ---- what it is built on ----
    let wall_load = 48.0;
    let foot = hold::footing(wall_load, outer.t(), max(site.frost + 0.15, 0.6));
    let foot_h = foot.clone().unwrap_or(hold::Hold {
        what: String::from("no footing found"),
        depth: 0.3,
        width: 0.6,
        gap: 0.0,
        weight: 4.3,
        thrust: 0.0,
        bear: 0.0,
        used: 9.0,
        source: "none",
    });
    let base = Base {
        deep: max(site.frost + 0.15, 0.6),
        wide: foot_h.width,
        wall: outer.t(),
        press: wall_load / foot_h.width + 6.0,
        soil: 287.0,
        damp: 0.15,
        void: false,
        warm: 0.1,
        make: base_build(),
    };

    let mut w = Works {
        title: format!("Plain house {}", seed),
        kind: HOUSE,
        era: TODAY,
        site,
        plot: Plot {
            drive_wide: 3.0,
            drive_long: 6.0,
            drive_slope: 0.04,
            turn: 6.0,
            path_wide: 1.2,
            path_slope: 0.03,
            terrace: [0.0, 0.0, 0.0, 0.0],
            trees: Vec::new(),
            soakaway: p2(0.0, 0.0),
            paving_fall: 0.02,
            bins: p2(0.0, 0.0),
            paved: 0.0,
            gate: true,
            hedge: true,
            step_riser: 0.14,
        },
        levels,
        rooms,
        walls,
        holes: Vec::new(),
        stair,
        roof,
        base,
        things: Vec::new(),
        gear: Gear {
            points: Vec::new(),
            stacks: Vec::new(),
            stacked: 1.0,
            drain_fall: 0.017,
            main: p2(0.0, 0.0),
            main_deep: 0.9,
            heat: 0.0,
            air: 0.5,
            stack_vent: true,
            traps: true,
            manholes: 2,
            glass_u: 1.3,
        },
        trim: Trim { skirting: 0.12, architrave: 0.07, nosing: 0.025, grip: 0.042, handle: 1.0, bracket: 0.9, sill_fall: 0.1, board: 0.2 },
        shell,
        doors: Vec::new(),
        entry,
        frame_of: Stuff::Block,
        asked: Vec::new(),
    };

    // What the structure answered, before any of it was drawn.
    if let Ok(h) = &fl {
        w.asked.push(format!("floor: {}, {} per cent used, {}", h.what, (h.used * 100.0) as i64, h.source));
    }
    if let Ok(h) = &ro {
        w.asked.push(format!("roof: {}, {} per cent used, {}", h.what, (h.used * 100.0) as i64, h.source));
    }
    if let Ok(h) = &foot {
        w.asked.push(format!("foundation: {}, {} per cent used, {}", h.what, (h.used * 100.0) as i64, h.source));
    }

    // Name the rooms, so that a picture can be asked for one by name.
    let mut seen: Vec<(Job, usize)> = Vec::new();
    for i in 0..w.rooms.len() {
        let job = w.rooms[i].job;
        let n = match seen.iter_mut().find(|s| s.0 == job) {
            Some(s) => {
                s.1 += 1;
                s.1
            }
            None => {
                seen.push((job, 1));
                1
            }
        };
        let many = w.rooms.iter().filter(|r| r.job == job).count() > 1;
        w.rooms[i].tag = if many { format!("{} {}", job.name(), n) } else { job.name().to_string() };
    }

    openings(&mut w, &d, &mut rng);
    ways(&mut w, &d);
    furnish(&mut w, &mut rng);
    services(&mut w);
    grounds(&mut w, &mut rng);
    loads(&mut w);
    canon::mend_all(&mut w, 4);
    loads(&mut w);
    w
}

fn outer_build() -> Build {
    Build {
        layers: vec![
            layer(Stuff::Brick, 0.1025, Role::Skin),
            layer(Stuff::Air, 0.06, Role::Cavity),
            layer(Stuff::Foam, 0.1, Role::Warm),
            layer(Stuff::Block, 0.1, Role::Hold),
            layer(Stuff::Plaster, 0.013, Role::Line),
        ],
    }
}

fn spine_build() -> Build {
    Build {
        layers: vec![
            layer(Stuff::Plaster, 0.013, Role::Line),
            layer(Stuff::Block, 0.14, Role::Hold),
            layer(Stuff::Plaster, 0.013, Role::Line),
        ],
    }
}

fn part_build() -> Build {
    Build {
        layers: vec![
            layer(Stuff::Plaster, 0.013, Role::Line),
            layer(Stuff::Block, 0.1, Role::Hold),
            layer(Stuff::Plaster, 0.013, Role::Line),
        ],
    }
}

fn roof_build() -> Build {
    Build {
        layers: vec![
            layer(Stuff::ClayTile, 0.015, Role::Skin),
            layer(Stuff::Air, 0.05, Role::Cavity),
            layer(Stuff::Membrane, 0.001, Role::Stop),
            layer(Stuff::Wool, 0.3, Role::Warm),
            layer(Stuff::Board, 0.013, Role::Line),
        ],
    }
}

fn base_build() -> Build {
    Build {
        layers: vec![
            layer(Stuff::Gravel, 0.15, Role::Skin),
            layer(Stuff::Foam, 0.12, Role::Warm),
            layer(Stuff::Membrane, 0.001, Role::Stop),
            layer(Stuff::Concrete, 0.15, Role::Hold),
            layer(Stuff::Screed, 0.065, Role::Line),
        ],
    }
}

/// Windows and outside doors, one beat to a bay, so that the storeys line up.
fn openings(w: &mut Works, d: &Draft, rng: &mut Rng) {
    let long = d.xs[d.xs.len() - 1];
    let deep = d.front + d.rear;
    let sill = 0.85;
    for i in 0..w.walls.len() {
        if !w.walls[i].outer {
            continue;
        }
        let s = w.walls[i].storey;
        let head = if s == 0 { 2.2 } else { 2.05 };
        let wall_len = w.walls[i].len();
        let dd = w.walls[i].dir();
        let along_x = (if dd.x < 0.0 { -dd.x } else { dd.x }) > 0.5;
        // One opening at the middle of every bay this wall runs past. The
        // place along the wall is found by projection, so that it holds
        // whichever way the wall was written down.
        let mut aims: Vec<V2> = Vec::new();
        if along_x {
            let y = if w.walls[i].a.y < deep / 2.0 { 0.0 } else { deep };
            for k in 0..d.xs.len() - 1 {
                aims.push(p2((d.xs[k] + d.xs[k + 1]) / 2.0, y));
            }
        } else {
            let x = if w.walls[i].a.x < long / 2.0 { 0.0 } else { long };
            for c in [d.front / 2.0, d.front + d.rear / 2.0] {
                aims.push(p2(x, c));
            }
        }
        let wide = mod10(rng.range(0.9, 1.3));
        for aim in aims {
            let a = w.walls[i].a;
            let t = (aim.x - a.x) * dd.x + (aim.y - a.y) * dd.y;
            if t < 0.9 || t > wall_len - 0.9 {
                continue;
            }
            let mid = w.walls[i].at(t);
            let n = p2(dd.y, -dd.x);
            let q = p2(mid.x - n.x * 0.45, mid.y - n.y * 0.45);
            let room = (0..w.rooms.len()).find(|k| w.rooms[*k].storey == s && w.rooms[*k].holds(q));
            let room = match room {
                Some(r) => r,
                None => continue,
            };
            if matches!(w.rooms[room].job, Job::Stair) {
                continue;
            }
            let lin = hold::lintel(wide + 0.2, w.rooms[room].clear - head, 6.0);
            let (ld, lb) = match lin {
                Ok(h) => (h.depth, h.bear),
                Err(_) => (0.15, 0.15),
            };
            w.holes.push(Hole {
                wall: i,
                door: false,
                s: t,
                w: wide,
                sill,
                head,
                reveal: 0.07,
                lintel: ld,
                bear: lb,
                opens: 0.5,
                room,
                other: OUT,
                swing: 0,
                glazed: true,
                frame: 0.2,
                sill_out: 0.04,
                drip: true,
            });
        }
    }
    // The front door, in the hall bay on the street side.
    let (hx0, hx1) = bays(d, d.hall);
    let hc = (hx0 + hx1) / 2.0;
    let street = w.site.street_side;
    let mut best = (usize::MAX, 0.0);
    for i in 0..w.walls.len() {
        if !w.walls[i].outer || w.walls[i].storey != 0 {
            continue;
        }
        let q = (w.walls[i].facing() / 90.0 + 0.5) as usize % 4;
        let want = match street {
            0 => 2,
            1 => 1,
            2 => 0,
            _ => 3,
        };
        if q == want {
            let a = w.walls[i].a;
            let dd = w.walls[i].dir();
            let along_x = (if dd.x < 0.0 { -dd.x } else { dd.x }) > 0.5;
            let aim = if along_x { p2(hc, a.y) } else { p2(a.x, (d.front) / 2.0) };
            let t = (aim.x - a.x) * dd.x + (aim.y - a.y) * dd.y;
            best = (i, t);
        }
    }
    if best.0 != usize::MAX {
        let i = best.0;
        let t = limit(best.1, 1.0, w.walls[i].len() - 1.0);
        // The window of the hall gives way to the door.
        let hall = w.entry;
        w.holes.retain(|h| !(h.wall == i && h.room == hall));
        let wide = 0.95;
        w.holes.push(Hole {
            wall: i,
            door: true,
            s: t,
            w: wide,
            sill: 0.0,
            head: 2.1,
            reveal: 0.07,
            lintel: 0.15,
            bear: 0.15,
            opens: 1.0,
            room: hall,
            other: OUT,
            swing: 1,
            glazed: false,
            frame: 1.0,
            sill_out: 0.03,
            drip: true,
        });
        let at = w.walls[i].at(t);
        w.doors.push((hall, OUT, at, wide));
    }
    // A garden door out of the room that looks at the garden.
    let garden_q = match street {
        0 => 0,
        1 => 3,
        2 => 2,
        _ => 1,
    };
    let mut done = false;
    for i in 0..w.walls.len() {
        if done || !w.walls[i].outer || w.walls[i].storey != 0 {
            continue;
        }
        if (w.walls[i].facing() / 90.0 + 0.5) as usize % 4 != garden_q {
            continue;
        }
        let mut pick = usize::MAX;
        for h in w.holes_in(i) {
            let r = w.holes[h].room;
            if r != OUT && matches!(w.rooms[r].job, Job::Living | Job::Dining | Job::Kitchen) {
                pick = h;
                break;
            }
        }
        if pick == usize::MAX {
            continue;
        }
        w.holes[pick].sill = 0.0;
        w.holes[pick].head = 2.2;
        w.holes[pick].w = 1.6;
        w.holes[pick].door = true;
        w.holes[pick].swing = -1;
        let room = w.holes[pick].room;
        let at = w.walls[i].at(w.holes[pick].s);
        w.doors.push((room, OUT, at, 1.6));
        done = true;
    }
}

/// Doors between rooms. Every room gets one onto a way through.
fn ways(w: &mut Works, _d: &Draft) {
    let n = w.rooms.len();
    for i in 0..n {
        for j in i + 1..n {
            if w.rooms[i].storey != w.rooms[j].storey {
                continue;
            }
            let (a, b) = (w.rooms[i].r, w.rooms[j].r);
            // Do they share a wall long enough for a door?
            let gap_x = max(a[0] - b[2], b[0] - a[2]);
            let gap_y = max(a[1] - b[3], b[1] - a[3]);
            let touch_x = gap_x > -0.3 && gap_x < 0.4 && min(a[3], b[3]) - max(a[1], b[1]) > 1.1;
            let touch_y = gap_y > -0.3 && gap_y < 0.4 && min(a[2], b[2]) - max(a[0], b[0]) > 1.1;
            if !touch_x && !touch_y {
                continue;
            }
            let (ja, jb) = (w.rooms[i].job, w.rooms[j].job);
            // No door straight between two private rooms, nor from a room
            // one eats in into a closet.
            let both_rooms = !ja.pass() && !jb.pass();
            let bad = (matches!(ja, Job::Wc | Job::Bath) && matches!(jb, Job::Kitchen | Job::Dining))
                || (matches!(jb, Job::Wc | Job::Bath) && matches!(ja, Job::Kitchen | Job::Dining))
                || (matches!(ja, Job::Bed) && matches!(jb, Job::Bed))
                || (both_rooms && (matches!(ja, Job::Bed) || matches!(jb, Job::Bed)));
            if bad {
                continue;
            }
            // Downstairs a kitchen and a dining room may open into each other.
            if both_rooms && !(matches!(ja, Job::Kitchen | Job::Dining | Job::Living) && matches!(jb, Job::Kitchen | Job::Dining | Job::Living)) {
                continue;
            }
            let at = if touch_x {
                let y0 = max(a[1], b[1]);
                let y1 = min(a[3], b[3]);
                let x = if a[2] <= b[0] { (a[2] + b[0]) / 2.0 } else { (b[2] + a[0]) / 2.0 };
                p2(x, y0 + min(0.85, (y1 - y0) / 2.0))
            } else {
                let x0 = max(a[0], b[0]);
                let x1 = min(a[2], b[2]);
                let y = if a[3] <= b[1] { (a[3] + b[1]) / 2.0 } else { (b[3] + a[1]) / 2.0 };
                p2(x0 + min(0.85, (x1 - x0) / 2.0), y)
            };
            let wide = if matches!(ja, Job::Wc | Job::Bath) || matches!(jb, Job::Wc | Job::Bath) { 0.8 } else { 0.9 };
            // The leaf swings into the room that is not a way through.
            let swing = if ja.pass() && !jb.pass() {
                1
            } else if jb.pass() && !ja.pass() {
                -1
            } else {
                1
            };
            w.doors.push((i, j, at, wide));
            w.holes.push(Hole {
                wall: 0,
                door: true,
                s: 0.0,
                w: wide,
                sill: 0.0,
                head: 2.04,
                reveal: 0.0,
                lintel: 0.1,
                bear: 0.15,
                opens: 1.0,
                room: i,
                other: j,
                swing,
                glazed: false,
                frame: 1.0,
                sill_out: 0.0,
                drip: false,
            });
            // Which wall it sits in, and where along it.
            let k = w.holes.len() - 1;
            let mut best = (usize::MAX, 1.0e9, 0.0);
            for q in 0..w.walls.len() {
                if w.walls[q].outer || w.walls[q].storey != w.rooms[i].storey {
                    continue;
                }
                let dd = w.walls[q].dir();
                let l = w.walls[q].len();
                let t = limit((at.x - w.walls[q].a.x) * dd.x + (at.y - w.walls[q].a.y) * dd.y, 0.0, l);
                let away = dist2(at, w.walls[q].at(t));
                if away < best.1 {
                    best = (q, away, t);
                }
            }
            if best.0 != usize::MAX {
                w.holes[k].wall = best.0;
                w.holes[k].s = best.2;
            } else {
                w.holes.pop();
            }
        }
    }
}

/// The furniture, placed against the walls it belongs against.
fn furnish(w: &mut Works, rng: &mut Rng) {
    let n = w.rooms.len();
    for i in 0..n {
        let r = w.rooms[i].r;
        let (x0, y0, x1, y1) = (r[0], r[1], r[2], r[3]);
        let mut put = |what: &'static str, a: f64, b: f64, c: f64, e: f64, high: f64, face: V2, want: f64, out: &mut Vec<Thing>| {
            out.push(Thing { what, room: i, r: [a, b, c, e], high, face, want });
        };
        match w.rooms[i].job {
            Job::Living => {
                let sw = min(2.1, x1 - x0 - 1.0);
                put("sofa", x0 + 0.25, y0 + 0.25, x0 + 0.25 + sw, y0 + 1.15, 0.8, p2(0.0, 1.0), 0.6, &mut w.things);
                put("armchair", x1 - 1.05, y0 + 1.6, x1 - 0.25, y0 + 2.4, 0.8, p2(-1.0, 0.0), 0.5, &mut w.things);
                put("screen", x0 + 0.5, y1 - 0.45, x0 + 1.7, y1 - 0.25, 1.1, p2(0.0, -1.0), 0.0, &mut w.things);
                put("rug", x0 + 0.6, y0 + 1.4, x0 + 2.6, y0 + 3.0, 0.01, p2(0.0, 1.0), 0.0, &mut w.things);
            }
            Job::Dining => {
                let cx = (x0 + x1) / 2.0;
                let cy = (y0 + y1) / 2.0;
                put("table", cx - 0.75, cy - 0.45, cx + 0.75, cy + 0.45, 0.74, p2(0.0, 1.0), 0.0, &mut w.things);
                put("cupboard", x0 + 0.2, y1 - 0.65, x0 + 1.4, y1 - 0.25, 1.8, p2(0.0, -1.0), 0.45, &mut w.things);
            }
            Job::Kitchen => {
                let run = min(x1 - x0 - 0.4, 3.4);
                put("worktop", x0 + 0.2, y1 - 0.85, x0 + 0.2 + run, y1 - 0.25, 0.9, p2(0.0, -1.0), 0.6, &mut w.things);
                put("worktop", x0 + 0.2, y0 + 0.25, x0 + 0.2 + run * 0.6, y0 + 0.85, 0.9, p2(0.0, 1.0), 0.6, &mut w.things);
                put("sink", x0 + 0.5, y1 - 0.8, x0 + 1.1, y1 - 0.3, 0.9, p2(0.0, -1.0), 0.6, &mut w.things);
                put("cooker", x0 + 1.5, y1 - 0.8, x0 + 2.1, y1 - 0.3, 0.9, p2(0.0, -1.0), 0.6, &mut w.things);
                put("fridge", x0 + 0.3, y0 + 0.3, x0 + 0.9, y0 + 0.9, 1.8, p2(0.0, 1.0), 0.6, &mut w.things);
                put("cupboard", x0 + 1.2, y0 + 0.3, x0 + 2.0, y0 + 0.9, 1.7, p2(0.0, 1.0), 0.45, &mut w.things);
            }
            Job::Bed => {
                let double = (x1 - x0) * (y1 - y0) > 11.0;
                let bw = if double { 1.5 } else { 0.95 };
                let what = if double { "double bed" } else { "single bed" };
                let cx = (x0 + x1) / 2.0;
                put(what, cx - bw / 2.0, y1 - 2.1, cx + bw / 2.0, y1 - 0.1, 0.55, p2(0.0, -1.0), 0.6, &mut w.things);
                put("wardrobe", x0 + 0.15, y0 + 0.15, x0 + 1.25, y0 + 0.75, 2.0, p2(0.0, 1.0), 0.6, &mut w.things);
            }
            Job::Bath => {
                put("bath", x0 + 0.15, y0 + 0.15, x0 + 0.85, y0 + 1.85, 0.55, p2(1.0, 0.0), 0.6, &mut w.things);
                put("basin", x1 - 0.75, y0 + 0.2, x1 - 0.15, y0 + 0.7, 0.82, p2(-1.0, 0.0), 0.6, &mut w.things);
                put("wc", x1 - 0.75, y1 - 0.85, x1 - 0.15, y1 - 0.15, 0.42, p2(-1.0, 0.0), 0.6, &mut w.things);
            }
            Job::Wc => {
                put("wc", x0 + 0.2, y1 - 0.85, x0 + 0.8, y1 - 0.15, 0.42, p2(0.0, -1.0), 0.6, &mut w.things);
                put("basin", x1 - 0.65, y1 - 0.65, x1 - 0.15, y1 - 0.15, 0.82, p2(0.0, -1.0), 0.55, &mut w.things);
            }
            Job::Hall => {
                put("cupboard", x1 - 0.55, y0 + 0.3, x1 - 0.15, y0 + 1.2, 2.0, p2(-1.0, 0.0), 0.5, &mut w.things);
            }
            Job::Study => {
                put("desk", x0 + 0.25, y0 + 0.25, x0 + 1.55, y0 + 0.85, 0.74, p2(0.0, 1.0), 0.7, &mut w.things);
                put("cupboard", x1 - 0.5, y0 + 0.3, x1 - 0.15, y1 - 0.3, 2.0, p2(-1.0, 0.0), 0.5, &mut w.things);
            }
            Job::Utility => {
                put("worktop", x0 + 0.2, y0 + 0.25, x0 + 1.4, y0 + 0.85, 0.9, p2(0.0, 1.0), 0.6, &mut w.things);
                put("sink", x0 + 0.3, y0 + 0.3, x0 + 0.8, y0 + 0.8, 0.9, p2(0.0, 1.0), 0.6, &mut w.things);
            }
            _ => {}
        }
        let _ = rng;
    }
}

/// Drains, air, power and the heat the house loses.
fn services(w: &mut Works) {
    // One stack, in the wall between the cloakroom and the bathroom over it.
    let wet: Vec<usize> = (0..w.rooms.len()).filter(|i| w.rooms[*i].job.wet()).collect();
    if let Some(i) = wet.iter().find(|i| w.rooms[**i].storey == 0 && w.rooms[**i].job == Job::Wc) {
        let m = w.rooms[*i].mid();
        w.gear.stacks.push(m);
    } else if let Some(i) = wet.first() {
        w.gear.stacks.push(w.rooms[*i].mid());
    }
    w.gear.stacked = w.wet_stacked();
    for i in 0..w.rooms.len() {
        let r = &w.rooms[i];
        if !r.job.inside() {
            continue;
        }
        let m = r.mid();
        w.gear.points.push(Point { what: "lamp", room: i, at: m, z: r.clear - 0.1 });
        w.gear.points.push(Point { what: "switch", room: i, at: m, z: 1.05 });
        if r.job.habitable() {
            let n = if r.area() > 12.0 { 4 } else { 2 };
            for k in 0..n {
                let t = (k as f64 + 0.5) / n as f64;
                w.gear.points.push(Point { what: "socket", room: i, at: p2(lerp(r.r[0], r.r[2], t), r.r[1] + 0.1), z: 0.45 });
            }
        }
        if r.job.wet() {
            w.gear.points.push(Point { what: "extract", room: i, at: m, z: r.clear - 0.3 });
        }
        if matches!(r.job, Job::Hall | Job::Landing | Job::Corridor) {
            w.gear.points.push(Point { what: "alarm", room: i, at: m, z: r.clear });
        }
    }
    // A switch at both ends of the stair.
    if let Some(l) = (0..w.rooms.len()).find(|i| w.rooms[*i].job == Job::Landing) {
        let m = w.rooms[l].mid();
        w.gear.points.push(Point { what: "switch", room: l, at: m, z: 1.05 });
    }
    let e = w.entry;
    let at = w.rooms[e].mid();
    w.gear.points.push(Point { what: "outside light", room: e, at, z: 2.2 });
    w.gear.points.push(Point { what: "stopcock", room: e, at, z: 0.5 });
    if let Some(p) = w.find(Job::Plant).or_else(|| w.find(Job::Utility)) {
        let at = w.rooms[p].mid();
        w.gear.points.push(Point { what: "consumer unit", room: p, at, z: 1.4 });
    }
    // A switch beside each door, rather than in the middle of the room.
    let doors = w.doors.clone();
    for q in w.gear.points.iter_mut() {
        if q.what != "switch" {
            continue;
        }
        let mut best = (1.0e9, q.at);
        for d in doors.iter() {
            if d.0 != q.room && d.1 != q.room {
                continue;
            }
            let away = dist2(d.2, q.at);
            if away < best.0 {
                best = (away, d.2);
            }
        }
        if best.0 < 1.0e8 {
            q.at = best.1;
        }
    }
    // The heat it loses: the shell, and the air that is changed.
    let mut loss = 0.0;
    for i in 0..w.walls.len() {
        if !w.walls[i].outer {
            continue;
        }
        let a = w.walls[i].len() * w.walls[i].high;
        let glass: f64 = w.holes_in(i).iter().filter(|h| w.holes[**h].glazed).map(|h| w.holes[*h].area()).sum();
        loss += (a - glass) * w.walls[i].make.u() + glass * w.gear.glass_u;
    }
    loss += w.cover() * w.roof.make.u();
    loss += w.cover() * w.base.make.u();
    let volume: f64 = w.rooms.iter().filter(|r| r.job.inside()).map(|r| r.area() * r.clear).sum();
    loss += volume * w.gear.air * 0.33;
    w.gear.heat = loss * 24.0;
}

/// The drive, the path, the terrace and what grows.
fn grounds(w: &mut Works, rng: &mut Rng) {
    let s = w.shell;
    let l = w.site.lot;
    let to = w.to_street();
    let door = w.front_door().map(|d| d.0).unwrap_or(w.mid());
    // The path runs from the door straight out to the kerb.
    let k = w.kerb();
    w.plot.path_wide = 1.2;
    w.plot.drive_wide = 3.0;
    w.plot.drive_long = max(dist2(door, k) * 0.7, 5.5);
    w.plot.turn = if w.plot.drive_long > 15.0 { 6.0 } else { 3.0 };
    // The terrace lies on the garden side of the house, away from the street.
    let deep = 3.2;
    w.plot.terrace = match w.site.street_side {
        0 => [s[0] + 1.0, s[3], s[0] + 6.0, s[3] + deep],
        1 => [s[0] - deep, s[1] + 1.0, s[0], s[1] + 6.0],
        2 => [s[0] + 1.0, s[1] - deep, s[0] + 6.0, s[1]],
        _ => [s[2], s[1] + 1.0, s[2] + deep, s[1] + 6.0],
    };
    // Rain goes into the ground of this plot, well clear of the footings.
    let m = w.mid();
    let away = p2(m.x - to.x * (deep + 7.0), m.y - to.y * (deep + 7.0));
    w.plot.soakaway = p2(limit(away.x, l[0] + 1.0, l[2] - 1.0), limit(away.y, l[1] + 1.0, l[3] - 1.0));
    // The bins stand by the kerb, out of sight of the living room.
    w.plot.bins = p2(lerp(k.x, m.x, 0.15) + 2.0, lerp(k.y, m.y, 0.15));
    // Trees, clear of the house and of the way to the door.
    let mut trees: Vec<(V2, f64)> = Vec::new();
    let count = 2 + rng.below(3);
    for _ in 0..count {
        for _ in 0..40 {
            let at = p2(rng.range(l[0] + 2.0, l[2] - 2.0), rng.range(l[1] + 2.0, l[3] - 2.0));
            let wide = rng.range(3.0, 7.0);
            let q = p2(limit(at.x, s[0], s[2]), limit(at.y, s[1], s[3]));
            if dist2(at, q) < wide / 2.0 + 2.0 {
                continue;
            }
            // Not on the sight line from the kerb to the door.
            let v = p2(k.x - door.x, k.y - door.y);
            let ll = max(dist2(k, door), 1e-6);
            let t = limit(((at.x - door.x) * v.x + (at.y - door.y) * v.y) / (ll * ll), 0.0, 1.0);
            if dist2(at, p2(door.x + v.x * t, door.y + v.y * t)) < wide / 2.0 + 1.0 {
                continue;
            }
            trees.push((at, wide));
            break;
        }
    }
    // One of them where its shade falls on the house in the afternoon.
    trees.push((p2(s[0] - 5.0, s[1] - 2.0), 6.0));
    w.plot.trees = trees;
    w.plot.paved = w.plot.drive_wide * w.plot.drive_long + w.plot.path_wide * dist2(door, k) + 5.0 * deep;
    w.plot.gate = true;
    w.plot.hedge = true;
}

/// Follows the weight down, so that no wall is recorded as carrying nothing.
fn loads(w: &mut Works) {
    let deep = w.shell[3] - w.shell[1];
    let roof_w = w.roof.make.weight() + 1.0;
    let floor_w = 0.14 + 0.8 + 1.92;
    for i in 0..w.walls.len() {
        if !w.walls[i].bears {
            continue;
        }
        let s = w.walls[i].storey;
        let dd = w.walls[i].dir();
        let along_x = (if dd.x < 0.0 { -dd.x } else { dd.x }) > 0.5;
        // A wall that runs along the house carries the floors; a cross wall
        // carries only itself and what sits on it.
        let take = if along_x {
            // Half the rank each side of it.
            if w.walls[i].outer {
                deep * 0.25
            } else {
                deep * 0.5
            }
        } else {
            0.4
        };
        let above = (2 - s) as f64;
        let mut load = take * (floor_w * above + roof_w * if along_x { 1.0 } else { 0.2 });
        load += w.walls[i].make.weight() * w.walls[i].high * above;
        w.walls[i].load = max(load, 0.6);
    }
    let outer = w
        .walls
        .iter()
        .filter(|wall| wall.outer && wall.storey == 0)
        .map(|wall| wall.load)
        .fold(0.0, max);
    if let Ok(f) = hold::footing(outer, w.base.wall, w.base.deep) {
        w.base.wide = f.width;
        w.base.press = outer / f.width + 6.0;
    }
}

/// Every rule, run on one house.
pub fn report(seed: u64) -> (Works, Vec<String>) {
    let w = design(seed);
    let bad = canon::broken(&w);
    (w, bad)
}
