//! A day in the building. People get up, wash, cook, work, swim and sleep, and
//! walk between rooms through the doors and stairs of the plan. Furniture is
//! not in their way, and habits are averages of our own, not a survey.

use crate::math::*;
use crate::model::*;

pub struct Person {
    pub name: String,
    /// Hours, x, y and z of each turn on the way through the day.
    pub line: Vec<[f64; 4]>,
    /// When something starts, what it is, and where.
    pub acts: Vec<(f64, &'static str, String)>,
    /// Metres walked.
    pub far: f64,
}

/// Hour, what is done, and the rooms that suit it, best first. `own` is the
/// sleeper's room, and a star means a place out in the grounds.
type Act = (f64, &'static str, &'static str);

const COOK: &[Act] = &[(6.5, "Washes", "own bath"), (6.9, "Makes breakfast", "kitchen,culina,hearth"), (7.4, "Eats breakfast", "breakfast,dining,kitchen,triclinium,hearth"), (8.2, "Tidies up", "utility,laundry,pantry,kitchen"), (8.8, "Works at a desk", "study,library,office,tablinum,shop,living,great room"), (10.8, "Has coffee", "kitchen,living,hearth"), (11.1, "Works at a desk", "study,library,office,tablinum,shop,living,great room"), (12.6, "Cooks lunch", "kitchen,culina,hearth"), (13.0, "Eats lunch", "dining,kitchen,triclinium,hearth"), (14.0, "Works in the garden", "*garden,*path,out"), (15.6, "Swims", "*pool,spa,gym,living,hearth"), (17.4, "Cooks dinner", "kitchen,culina,hearth"), (18.5, "Eats dinner", "dining,kitchen,triclinium,hearth"), (19.6, "Sits with the others", "great room,living,family,drawing,hall,hearth,court"), (22.0, "Washes", "own bath"), (22.3, "Sleeps", "own")];
const WORKER: &[Act] = &[(6.7, "Trains", "gym,*court,living"), (7.1, "Washes", "own bath"), (7.5, "Eats breakfast", "breakfast,dining,kitchen,triclinium,hearth"), (8.1, "Leaves for work", "out"), (17.6, "Comes home", "hall,vestibule,entry,fauces,cross passage"), (17.8, "Changes clothes", "wardrobe,own"), (18.5, "Eats dinner", "dining,kitchen,triclinium,hearth"), (19.4, "Washes up", "kitchen,culina,hearth"), (19.9, "Watches a film", "home cinema,family,living,great room,hearth"), (22.2, "Washes", "own bath"), (22.6, "Sleeps", "own")];
const CHILD: &[Act] = &[(7.0, "Washes", "own bath"), (7.4, "Eats breakfast", "breakfast,dining,kitchen,triclinium,hearth"), (8.0, "Leaves for school", "out"), (15.4, "Comes home", "hall,vestibule,entry,fauces,cross passage"), (15.6, "Has a snack", "kitchen,culina,hearth"), (16.0, "Plays", "*pool,*court,playroom,family,living,great room,court,hearth"), (17.2, "Does homework", "study bedroom,own"), (18.5, "Eats dinner", "dining,kitchen,triclinium,hearth"), (19.4, "Plays", "playroom,music,family,living,great room,hearth"), (20.4, "Washes", "own bath"), (20.7, "Reads and sleeps", "own")];
const GUEST: &[Act] = &[(8.0, "Washes", "own bath"), (8.6, "Eats breakfast", "own kitchen"), (9.6, "Swims", "*pool,living"), (11.0, "Reads in the garden", "*garden,*pool,living"), (13.0, "Eats lunch", "own kitchen"), (14.2, "Plays", "*court,*garden,living"), (16.0, "Rests", "own"), (18.5, "Eats dinner with the hosts", "dining,kitchen"), (20.0, "Sits with the others", "great room,living,family"), (22.0, "Washes", "own bath"), (22.4, "Sleeps", "own")];

fn middle(s: &Space) -> V2 {
    p2((s.corners[0].x + s.corners[2].x) / 2.0, (s.corners[0].y + s.corners[2].y) / 2.0)
}

struct Net {
    touch: Vec<Vec<usize>>,
}

/// The way from one room to another: doors, in order. `to` may be `OUTSIDE`.
fn route(m: &Model, net: &Net, a: usize, start: V2, to: usize, end: V2) -> Option<Vec<usize>> {
    let n = m.doors.len();
    let mut cost: Vec<f64> = vec![1.0e9; n];
    let mut from: Vec<usize> = vec![OUTSIDE; n];
    let mut done: Vec<bool> = vec![false; n];
    for d in net.touch[a].iter() {
        cost[*d] = dist2(start, m.doors[*d].at);
    }
    let mut best = OUTSIDE;
    let mut least = 1.0e8;
    loop {
        let mut i = OUTSIDE;
        for k in 0..n {
            if !done[k] && cost[k] < 1.0e8 && (i == OUTSIDE || cost[k] < cost[i]) {
                i = k;
            }
        }
        if i == OUTSIDE || cost[i] >= least {
            break;
        }
        done[i] = true;
        let d = &m.doors[i];
        if d.a == to || d.b == to {
            let c = cost[i] + dist2(d.at, end) * if to == OUTSIDE { 3.0 } else { 1.0 };
            if c < least {
                least = c;
                best = i;
            }
        }
        for s in [d.a, d.b] {
            if s == OUTSIDE || s >= net.touch.len() {
                continue;
            }
            // A bedroom or bathroom is no passage.
            let shut = s != a && s != to && (m.spaces[s].name.contains("bed") || m.spaces[s].name.contains("bath") || m.spaces[s].name == "en suite");
            for k in net.touch[s].iter() {
                let c = cost[i] + dist2(d.at, m.doors[*k].at) + if shut { 40.0 } else { 0.0 };
                if c < cost[*k] {
                    cost[*k] = c;
                    from[*k] = i;
                }
            }
        }
    }
    if best == OUTSIDE {
        return None;
    }
    let mut way = vec![best];
    let mut i = best;
    while from[i] != OUTSIDE {
        i = from[i];
        way.push(i);
    }
    way.reverse();
    Some(way)
}

pub fn day(m: &Model) -> Vec<Person> {
    let n = m.spaces.len();
    let mut out = Vec::new();
    if n == 0 || n > 400 || m.doors.is_empty() {
        return out;
    }
    let mut net = Net { touch: Vec::new() };
    for _ in 0..n {
        net.touch.push(Vec::new());
    }
    for (i, d) in m.doors.iter().enumerate() {
        net.touch[d.a].push(i);
        if d.b < n {
            net.touch[d.b].push(i);
        }
    }
    // Rooms joined through doors belong to one dwelling.
    let mut home: Vec<usize> = Vec::new();
    for i in 0..n {
        home.push(i);
    }
    let mut moved = true;
    while moved {
        moved = false;
        for d in m.doors.iter() {
            if d.b < n && home[d.a] != home[d.b] {
                let k = home[d.a].min(home[d.b]);
                home[d.a] = k;
                home[d.b] = k;
                moved = true;
            }
        }
    }
    let level = |s: i32| -> f64 { if s >= 0 && (s as usize) < m.storeys.len() { m.storeys[s as usize].level } else { 0.0 } };
    // Who sleeps where: two in the main bedroom, and one in each other.
    let mut beds: Vec<(usize, usize)> = Vec::new();
    for word in ["main bedroom", "solar", "bedroom", "chamber", "cubiculum", "wing room", "zashiki", "tatami"] {
        for i in 0..n {
            let name = m.spaces[i].name.as_str();
            if !name.contains(word) || beds.iter().any(|b| b.0 == i) || beds.len() > 10 {
                continue;
            }
            beds.push((i, beds.len()));
            if word == "main bedroom" || word == "solar" {
                beds.push((i, beds.len()));
            }
        }
    }
    let mut kids = 0;
    let mut guests = 0;
    for (own, k) in beds.iter() {
        let guest = home[*own] != 0;
        let (list, name) = if guest {
            guests += 1;
            (GUEST, format!("Guest {}", guests))
        } else if *k == 0 {
            (COOK, "Adult 1".to_string())
        } else if *k == 1 {
            (WORKER, "Adult 2".to_string())
        } else if m.spaces[*own].name == "study bedroom" {
            kids += 1;
            (CHILD, format!("Student {}", kids))
        } else {
            kids += 1;
            (CHILD, format!("Child {}", kids))
        };
        let mut rng = Rng::new(*k as u64 * 977 + 5);
        let late = rng.range(-0.12, 0.35);
        let spot = |s: usize, rng: &mut Rng| -> V2 {
            let c = &m.spaces[s].corners;
            let (u, v) = (rng.range(0.28, 0.72), rng.range(0.28, 0.72));
            let (a, b) = (p2(lerp(c[0].x, c[1].x, u), lerp(c[0].y, c[1].y, u)), p2(lerp(c[3].x, c[2].x, u), lerp(c[3].y, c[2].y, u)));
            p2(lerp(a.x, b.x, v), lerp(a.y, b.y, v))
        };
        let mut at = *own;
        let mut here = spot(at, &mut rng);
        let mut z = level(m.spaces[at].storey);
        let mut p = Person { name, line: vec![[0.0, here.x, here.y, z]], acts: vec![(0.0, "Sleeps", m.spaces[at].name.clone())], far: 0.0 };
        // The way back in from the grounds.
        let mut track: Vec<V2> = Vec::new();
        let mut gate = OUTSIDE;
        for (hour, what, places) in list.iter() {
            let mut goal = OUTSIDE;
            let mut walk: Option<usize> = None;
            let mut found = false;
            for word in places.split(',') {
                if found {
                    break;
                }
                if word == "out" {
                    found = true;
                } else if word == "own" {
                    goal = *own;
                    found = true;
                } else if let Some(w) = word.strip_prefix('*') {
                    walk = m.walks.iter().position(|x| x.0 == w);
                    found = walk.is_some();
                } else {
                    // The nearest room of that name, in the same dwelling.
                    let (mine, word) = match word.strip_prefix("own ") {
                        Some(w) => (true, w),
                        None => (guest, word),
                    };
                    let mut least = 1.0e9;
                    let shared = !mine || !guest;
                    for i in 0..n {
                        let name = m.spaces[i].name.as_str();
                        let fits = name.contains(word) || word == "bath" && name == "en suite";
                        let same = if word == "bath" || mine && !shared { home[i] == home[*own] } else { home[i] == 0 };
                        if !fits || !same || word == "bath" && name == "en suite" && !m.doors.iter().any(|d| d.a == i && d.b == *own || d.b == i && d.a == *own) {
                            continue;
                        }
                        let from = if word == "bath" { *own } else { 0 };
                        let far = dist2(middle(&m.spaces[i]), middle(&m.spaces[from])) + 9.0 * if m.spaces[i].storey != m.spaces[from].storey { 1.0 } else { 0.0 } - if name == "en suite" { 20.0 } else { 0.0 };
                        if far < least {
                            least = far;
                            goal = i;
                            found = true;
                        }
                    }
                }
            }
            if !found {
                continue;
            }
            // Hosts' rooms are another house to a guest: out by one door and
            // in by the other.
            let mut turns: Vec<[f64; 3]> = Vec::new();
            let begin = here;
            if gate != OUTSIDE {
                for q in track.iter().rev() {
                    turns.push([q.x, q.y, 0.0]);
                }
                let d = &m.doors[gate];
                turns.push([d.at.x, d.at.y, level(m.spaces[d.a].storey)]);
                here = d.at;
                at = d.a;
                gate = OUTSIDE;
                track.truncate(0);
            }
            if goal != OUTSIDE && home[goal] != home[at] {
                let end = middle(&m.spaces[goal]);
                let (out_, in_) = (route(m, &net, at, here, OUTSIDE, end), route(m, &net, goal, end, OUTSIDE, here));
                if let (Some(a), Some(b)) = (out_, in_) {
                    for d in a.iter().chain(b.iter().rev()) {
                        let q = m.doors[*d].at;
                        turns.push([q.x, q.y, level(m.spaces[m.doors[*d].a].storey)]);
                    }
                    let q = spot(goal, &mut rng);
                    turns.push([q.x, q.y, level(m.spaces[goal].storey)]);
                    here = q;
                    at = goal;
                } else {
                    continue;
                }
            } else if goal == at {
                let q = spot(goal, &mut rng);
                turns.push([q.x, q.y, level(m.spaces[at].storey)]);
                here = q;
            } else {
                let end = match (goal, walk) {
                    (OUTSIDE, Some(w)) => m.walks[w].1[0],
                    (OUTSIDE, None) => p2(here.x, -1.0e3),
                    _ => middle(&m.spaces[goal]),
                };
                let way = match route(m, &net, at, here, goal, end) {
                    Some(w) => w,
                    None => continue,
                };
                let mut in_ = at;
                for d in way.iter() {
                    let door = &m.doors[*d];
                    let next = if door.a == in_ { door.b } else { door.a };
                    // On a stair the climb runs from the middle of the hall.
                    turns.push([door.at.x, door.at.y, level(m.spaces[in_].storey)]);
                    if next < n {
                        in_ = next;
                    }
                }
                if goal != OUTSIDE {
                    let q = spot(goal, &mut rng);
                    turns.push([q.x, q.y, level(m.spaces[goal].storey)]);
                    here = q;
                    at = goal;
                } else {
                    gate = way[way.len() - 1];
                    let d = m.doors[gate].at;
                    if let Some(w) = walk {
                        track = m.walks[w].1.clone();
                    } else {
                        let c = middle(&m.spaces[m.doors[gate].a]);
                        let l = max(dist2(c, d), 0.1);
                        track = vec![p2(d.x + (d.x - c.x) / l * 6.0, d.y + (d.y - c.y) / l * 6.0)];
                    }
                    for q in track.iter() {
                        turns.push([q.x, q.y, 0.0]);
                    }
                    here = track[track.len() - 1];
                }
            }
            let mut t = max(hour + late, p.line[p.line.len() - 1][0] + 0.01);
            let mut was = [begin.x, begin.y, z];
            p.line.push([t, was[0], was[1], was[2]]);
            p.acts.push((t, *what, if goal == OUTSIDE { match walk { Some(w) => m.walks[w].0.to_string(), None => "outside".to_string() } } else { m.spaces[goal].name.clone() }));
            for q in turns.iter() {
                let far = dist2(p2(was[0], was[1]), p2(q[0], q[1])) + 1.8 * max(q[2] - was[2], was[2] - q[2]);
                p.far += far;
                // Four kilometres an hour, as people walk at home.
                t += far / 4000.0;
                p.line.push([t, q[0], q[1], q[2]]);
                was = *q;
            }
            z = was[2];
        }
        out.push(p);
    }
    out
}

pub fn note(m: &mut Model) {
    let people = day(m);
    if people.is_empty() {
        return;
    }
    let mut sum = 0.0;
    for p in people.iter() {
        sum += p.far;
    }
    m.fact("People who live here", format!("{}", people.len()));
    m.fact("Walked in a day at home", format!("{} m each", (sum / people.len() as f64) as i64));
}
