//! Measures the finished plan: rooms, glazing, exits and travel distance.

use crate::math::*;
use crate::model::*;

/// Exits that a storey needs for its occupants.
pub fn exits_needed(people: f64) -> usize {
    if people <= 49.0 {
        1
    } else if people <= 500.0 {
        2
    } else if people <= 1000.0 {
        3
    } else {
        4
    }
}

/// Walking distance along the axes, which overstates the straight line.
fn walk(a: V2, b: V2) -> f64 {
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    (if dx < 0.0 { -dx } else { dx }) + (if dy < 0.0 { -dy } else { dy })
}

pub fn audit(m: &mut Model, business: bool, se: bool) {
    let far = 1.0e9;
    let n = m.spaces.len();
    if n == 0 {
        return;
    }
    // Distance from each door to an exit. A door to open air, or into an
    // exit stair, is an exit.
    let mut door: Vec<f64> = Vec::new();
    for d in m.doors.iter() {
        let out = d.b == OUTSIDE || (d.b < n && m.spaces[d.b].exit) || m.spaces[d.a].exit;
        door.push(if out { 0.0 } else { far });
    }
    let mut touch: Vec<Vec<usize>> = Vec::new();
    for _ in 0..n {
        touch.push(Vec::new());
    }
    for i in 0..m.doors.len() {
        let (a, b) = (m.doors[i].a, m.doors[i].b);
        touch[a].push(i);
        if b < n {
            touch[b].push(i);
        }
    }
    let mut moved = true;
    let mut rounds = 0;
    while moved && rounds < 200 {
        moved = false;
        rounds += 1;
        for s in 0..n {
            for x in 0..touch[s].len() {
                for y in 0..touch[s].len() {
                    let (i, j) = (touch[s][x], touch[s][y]);
                    let via = door[j] + walk(m.doors[i].at, m.doors[j].at);
                    if via + 1e-9 < door[i] {
                        door[i] = via;
                        moved = true;
                    }
                }
            }
        }
    }
    let mut dark: Vec<String> = Vec::new();
    let mut shut: Vec<String> = Vec::new();
    // The longest way out of the building, and the room it is measured from,
    // so that a travel rule that breaks says where to look.
    let mut worst = 0.0;
    let mut worst_room = String::new();
    for s in 0..n {
        if m.spaces[s].exit {
            continue;
        }
        // The worst place in it, each by its own best door. A room that is no
        // box has its floor written down in parts: nobody can stand in the
        // corner of the box round it, so its own edges are used.
        let mut best = 0.0;
        let own: Vec<V2> = if m.spaces[s].parts.is_empty() {
            m.spaces[s].corners.to_vec()
        } else {
            m.spaces[s].parts.iter().flatten().copied().collect()
        };
        for c in own.iter() {
            let mut near = far;
            for x in 0..touch[s].len() {
                let i = touch[s][x];
                near = min(near, door[i] + walk(*c, m.doors[i].at));
            }
            best = max(best, near);
        }
        m.check("exit.connected", if best < far / 2.0 { 1.0 } else { 0.0 }, 1.0, false);
        if best >= far / 2.0 {
            shut.push(format!("{} on storey {}", m.spaces[s].name, m.spaces[s].storey));
        }
        if best < far / 2.0 && se {
            // Sweden: a shop or assembly room is class 2B, the rest class 1
            // or 3. The bounds already hold the third that a sprinklered
            // compartment is allowed.
            let shop = m.spaces[s].load > 5.0 && m.spaces[s].load < 6.0;
            if shop {
                m.check("se.exit.travel.shop", best, 40.0, true);
            } else {
                m.check("se.exit.travel.work", best, 60.0, true);
            }
        }
        if best < far / 2.0 && best > worst {
            worst = best;
            worst_room = format!("{} on storey {}", m.spaces[s].name, m.spaces[s].storey);
        }
        if best < far / 2.0 && !m.paced {
            if business {
                m.check("exit.travel.business", best, 91.44, true);
            } else {
                m.check("exit.travel", best, 76.2, true);
            }
        }
        if m.spaces[s].habitable {
            let (area, high, glass) = (m.spaces[s].area, m.spaces[s].height, m.spaces[s].glazing);
            let c = m.spaces[s].corners;
            let side = min(dist2(c[0], c[1]), dist2(c[1], c[2]));
            m.check("room.area", area, 6.5, false);
            m.check("room.side", side, 2.134, false);
            m.check("room.height", high, 2.134, false);
            m.check("room.glazing", glass / area, 0.08, false);
            if glass < area * 0.08 {
                dark.push(format!("{} on storey {} ({} of {} m\u{b2})", m.spaces[s].name, m.spaces[s].storey, (glass * 10.0).round() / 10.0, (area * 10.0).round() / 10.0));
            }
            if m.spaces[s].name.contains("bedroom") {
                m.check("home.escape", glass, 0.53, false);
            }
        }
    }
    if !dark.is_empty() {
        m.fact("Rooms short of daylight", dark.join(", "));
    }
    if !shut.is_empty() {
        m.fact("Rooms with no way out", shut.join(", "));
    }
    if !worst_room.is_empty() {
        m.fact("Longest way out", format!("{} m from {}", (worst * 10.0).round() / 10.0, worst_room));
    }
    let mut total = 0.0;
    for f in 0..m.storeys.len() {
        let mut people = 0.0;
        let mut exits = 0;
        for s in m.spaces.iter() {
            if s.storey == f as i32 && s.load > 0.0 {
                people += ceil(s.area / s.load);
            }
            if s.storey == f as i32 && s.exit {
                exits += 1;
            }
        }
        for d in m.doors.iter() {
            if d.b == OUTSIDE && m.spaces[d.a].storey == f as i32 && !m.spaces[d.a].exit {
                exits += 1;
            }
        }
        total += people;
        // Inside a dwelling the stair itself leads out.
        if people > 0.0 && (exits > 0 || people > 49.0) {
            m.check("exit.count", exits as f64 / exits_needed(people) as f64, 1.0, false);
        }
    }
    if total > 0.0 {
        m.fact("Occupant load", format!("{} people", total as i64));
    }
    let mut area = 0.0;
    for s in m.spaces.iter() {
        area += s.area;
    }
    m.fact("Rooms", format!("{}", n));
    m.fact("Net floor area", format!("{} m2", area as i64));
}
