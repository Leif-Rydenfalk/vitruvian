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
    for s in 0..n {
        if m.spaces[s].exit {
            continue;
        }
        // The worst corner, each by its own best door.
        let mut best = 0.0;
        for c in 0..4 {
            let mut near = far;
            for x in 0..touch[s].len() {
                let i = touch[s][x];
                near = min(near, door[i] + walk(m.spaces[s].corners[c], m.doors[i].at));
            }
            best = max(best, near);
        }
        m.check("exit.connected", if best < far / 2.0 { 1.0 } else { 0.0 }, 1.0, false);
        if best < far / 2.0 && se {
            // Sweden: a shop or assembly room is class 2B, the rest class 1
            // or 3. The bounds already hold the third that a sprinklered
            // compartment is allowed.
            let shop = m.spaces[s].load > 5.0 && m.spaces[s].load < 6.0;
            if shop {
                m.check("se.exit.travel.shop", best, 40.0, true);
            } else {
                m.check("se.exit.travel.work", best, 60.0, true);
                if best > 60.0 {
                    println!("FAR {} storey={} level={:.1} load={:.1} c0=({:.1},{:.1}) c2=({:.1},{:.1}) best={:.2} doors={}", m.spaces[s].name, m.spaces[s].storey, m.spaces[s].level, m.spaces[s].load, m.spaces[s].corners[0].x, m.spaces[s].corners[0].y, m.spaces[s].corners[2].x, m.spaces[s].corners[2].y, best, touch[s].len());
                    for x in 0..touch[s].len() {
                        let i = touch[s][x];
                        let other = if m.doors[i].a == s { m.doors[i].b } else { m.doors[i].a };
                        let who = if other == OUTSIDE { "outside".to_string() } else { format!("{}[{}]", m.spaces[other].name, m.spaces[other].storey) };
                        println!("  FARDOOR at=({:.1},{:.1}) cost={:.2} to {}", m.doors[i].at.x, m.doors[i].at.y, door[i], who);
                    }
                    let mut told = 0;
                    for i in 0..m.doors.len() {
                        let (ja, jb) = (m.doors[i].a, m.doors[i].b);
                        let same = m.spaces[ja].storey == m.spaces[s].storey && m.spaces[ja].corners[0].y > 0.0;
                        if same && told < 60 && (jb == OUTSIDE || m.spaces[jb].name != "lift lobby") {
                            told += 1;
                            let (a, b) = (m.doors[i].a, m.doors[i].b);
                            let na = if a == OUTSIDE { "outside".to_string() } else { format!("{}[{}]", m.spaces[a].name, m.spaces[a].storey) };
                            let nb = if b == OUTSIDE { "outside".to_string() } else { format!("{}[{}]", m.spaces[b].name, m.spaces[b].storey) };
                            println!("  FARCHAIN at=({:.1},{:.1}) cost={:.2} {} | {}", m.doors[i].at.x, m.doors[i].at.y, door[i], na, nb);
                        }
                    }
                }
            }
        }
        if best < far / 2.0 {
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
