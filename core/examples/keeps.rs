//! Castles by their rooms: how many, what they are for, what stands in them,
//! and every fault the inspector finds, with nothing left out.
//! `keeps 6` builds six seeds of every kind of castle, `keeps 6 houses` six of
//! every medieval house and burg.
use std::collections::BTreeMap;
use vitruvian::{catalogue, inspect, model::Kind, rules};

const KINDS: [&str; 8] = ["keep", "castle-hill", "castle-moat", "castle-ridge", "chateau", "castle-japan", "abbey-mount", "walled-city"];

const HOUSES: [&str; 5] = ["hall-house", "byre-house", "burgess-house", "longhouse", "castle-grown"];

fn main() {
    let kinds: &[&str] = if std::env::args().nth(2).is_some_and(|a| a == "houses") { &HOUSES } else { &KINDS };
    let seeds: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(4);
    let mut all: BTreeMap<String, usize> = BTreeMap::new();
    let mut causes: BTreeMap<String, usize> = BTreeMap::new();
    for kind in kinds.iter() {
        for seed in 1..=seeds {
            let start = std::time::Instant::now();
            let m = catalogue::build(&catalogue::parse(&format!("kind={kind};seed={seed}"))).expect("known type");
            let ms = start.elapsed().as_millis();
            let mut names: BTreeMap<&str, usize> = BTreeMap::new();
            for s in m.spaces.iter() {
                *names.entry(s.name.as_str()).or_default() += 1;
            }
            let pieces = m.elems.iter().filter(|e| e.kind == Kind::Furniture).count();
            println!("\n{kind} {seed}: {ms} ms, {}k triangles, {} rooms, {} doors, {pieces} pieces of furniture", m.triangles() / 1000, m.spaces.len(), m.doors.len());
            println!("  rooms: {}", names.iter().map(|(n, k)| format!("{n} {k}")).collect::<Vec<_>>().join(", "));
            for c in m.checks.iter().filter(|c| c.failed > 0) {
                println!("  FAIL {} {}/{}", rules::rule(c.rule).id, c.failed, c.tested);
                *all.entry(format!("rule {}", c.rule)).or_default() += 1;
            }
            for x in m.facts.iter().filter(|x| matches!(x.0.as_ref(), "Rooms short of daylight" | "Structure unsolved" | "Doors above the ground")) {
                println!("  {}: {}", x.0, x.1.chars().take(500).collect::<String>());
            }
            if m.checks.iter().any(|c| c.rule == "exit.count" && c.failed > 0) {
                for f in 0..m.storeys.len() {
                    let on = |s: &&vitruvian::model::Space| s.storey == f as i32;
                    let people: f64 = m.spaces.iter().filter(on).filter(|s| s.load > 0.0).map(|s| (s.area / s.load).ceil()).sum();
                    println!("  storey {f}: {people} people, {} stairs that lead out", m.spaces.iter().filter(on).filter(|s| s.exit).count());
                }
            }
            let mut seen: BTreeMap<String, (usize, String)> = BTreeMap::new();
            for f in inspect::inspect(&m).findings.iter() {
                let e = seen.entry(f.id.to_string()).or_insert((0, format!("storey {} {}: {}", f.storey, f.place, f.text)));
                e.0 += 1;
                // The same words without their numbers are one cause.
                let text: String = f.text.chars().filter(|c| !c.is_ascii_digit() && *c != '.' && *c != '-').collect();
                // Which wall a piece cuts, where that wall stands, and in which room.
                if f.id == "furnish.clash" && f.text.contains("a wall") {
                    let gap = |a: vitruvian::math::V2, b: vitruvian::math::V2| {
                        let (dx, dy) = (b.x - a.x, b.y - a.y);
                        let t = (((f.at.x - a.x) * dx + (f.at.y - a.y) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                        ((a.x + dx * t - f.at.x).powi(2) + (a.y + dy * t - f.at.y).powi(2)).sqrt()
                    };
                    let mut near: Vec<_> = m.plan.iter().filter(|l| l.storey == f.storey && l.t > 0.0).map(|l| (gap(l.a, l.b) - l.t / 2.0, l)).collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let room = m.spaces.iter().filter(|s| s.storey == f.storey && (s.level - f.at.z).abs() < 2.5).min_by(|a, b| {
                        let d = |s: &&vitruvian::model::Space| s.corners.iter().map(|c| (c.x - f.at.x).powi(2) + (c.y - f.at.y).powi(2)).sum::<f64>();
                        d(a).total_cmp(&d(b))
                    });
                    println!("  AT {} {:.2},{:.2},{:.2} in {}: {}", f.place, f.at.x, f.at.y, f.at.z, room.map_or("no room".into(), |s| format!("{} at {:.2}", s.name, s.level)), f.text);
                    for (d, l) in near.iter().take(2) {
                        println!("     {d:.2} from wall kind {} z {:.2} t {:.2} ({:.2},{:.2})-({:.2},{:.2})", l.kind, l.z, l.t, l.a.x, l.a.y, l.b.x, l.b.y);
                    }
                }
                *causes.entry(format!("{} {}: {}", f.id, f.place.split(" from ").next().unwrap_or(""), text.split_whitespace().collect::<Vec<_>>().join(" "))).or_default() += 1;
            }
            for (r, (n, first)) in seen {
                println!("  FAULT {r} x{n}, first: {first}");
                *all.entry(format!("fault {r}")).or_default() += 1;
            }
        }
    }
    println!("\nCastles with each failure, of {}:", kinds.len() * seeds as usize);
    for (k, n) in all {
        println!("  {n:>3} {k}");
    }
    println!("\nFindings by cause, over all castles (at most eight of one test are listed per castle):");
    let mut list: Vec<(String, usize)> = causes.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    for (k, n) in list.iter().take(60) {
        println!("  {n:>3} {k}");
    }
}
