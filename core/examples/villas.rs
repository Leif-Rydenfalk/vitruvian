//! villas <from> <to> [kind] : builds many designs of a type, and says which
//! rules and tests each breaks, how large it is and how long it took.
use std::collections::BTreeMap;
use std::sync::Mutex;
use vitruvian::catalogue;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, to): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let kind = a.get(3).cloned().unwrap_or("modern-villa".to_string());
    let next = Mutex::new(from);
    let all: Mutex<BTreeMap<String, Vec<String>>> = Mutex::new(BTreeMap::new());
    let lines: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let seed = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                if seed >= to {
                    break;
                }
                let t = std::time::Instant::now();
                let ask = format!("kind={kind};seed={seed}");
                let done = std::panic::catch_unwind(|| catalogue::build(&catalogue::parse(&ask)));
                let mut m = match done {
                    Ok(Some(m)) => m,
                    _ => {
                        all.lock().unwrap().entry("PANIC".to_string()).or_default().push(format!("{seed}"));
                        continue;
                    }
                };
                let ms = t.elapsed().as_millis();
                let mut all = all.lock().unwrap();
                let mut said = Vec::new();
                for c in m.checks.iter().filter(|c| c.failed > 0) {
                    said.push(format!("{} {}/{} at {:.2}", c.rule, c.failed, c.tested, c.worst));
                    all.entry(format!("rule {}", c.rule)).or_default().push(format!("{seed}"));
                }
                let dark = fact_of(&m, "Rooms short of daylight");
                if !dark.is_empty() && kind.starts_with("castle") {
                    said.push(format!("dark: {}", dark.chars().take(160).collect::<String>()));
                }
                let halls: Vec<String> = m.spaces.iter().filter(|s| ["great hall", "throne room", "chapel"].contains(&s.name.as_str())).map(|s| format!("{} {:.0} m2 {:.1} m high", s.name, s.area, s.height)).collect();
                if kind.starts_with("castle") {
                    said.push(format!("rooms: {}; {}", fact_of(&m, "Castle rooms"), halls.join("; ")));
                }
                let weak = fact_of(&m, "Structure unsolved");
                if !weak.is_empty() {
                    said.push(format!("unsolved: {}", weak.chars().take(500).collect::<String>()));
                }
                let shut = fact_of(&m, "Rooms with no way out");
                if !shut.is_empty() {
                    said.push(format!("shut: {}", shut.chars().take(260).collect::<String>()));
                }
                catalogue::inspected(&mut m);
                let r = vitruvian::inspect::inspect(&m);
                for t in fact_of(&m, "Would somebody want it").split("; not: ").skip(1) {
                    all.entry(format!("wanted {t}")).or_default().push(format!("{seed}"));
                }
                for t in vitruvian::inspect::TESTS {
                    if r.state(t.id) == vitruvian::inspect::FAILED {
                        said.push(format!("[{}]", t.id));
                        all.entry(format!("test {}", t.id)).or_default().push(format!("{seed}"));
                    }
                }
                let fact = |n: &str| m.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default();
                let idea = fact("Sentence") + &format!("{} + {} / {} / {} / {}", fact("Idea"), fact("Second idea"), fact("Storeys"), fact("Edge"), fact("Roof"));
                let mut ids: Vec<&str> = Vec::new();
                let mut found: Vec<String> = Vec::new();
                for hard in [true, false] {
                    for f in r.findings.iter() {
                        let fault = f.severity == vitruvian::inspect::FAULT;
                        if fault == hard && (f.severity != vitruvian::inspect::NOTE || f.id == "face.flicker") && !ids.contains(&f.id) {
                            ids.push(f.id);
                            found.push(format!("{}: {} ({})", f.id, f.text, f.place));
                        }
                    }
                }
                lines.lock().unwrap().insert(seed, format!("{seed}: {idea} | {} triangles, {ms} ms | {} | {} | {}", m.triangles(), said.join(", "), (fact("Would somebody want it") + " " + &fact("Structure unsolved") + " " + &fact("Shapes") + " " + &fact("Things") + " " + &fact("Splash pads") + " " + &fact("Beds round the masts") + " " + &fact("Stuck") + " " + &fact("Slides") + " " + &fact("Slide") + " " + &fact("Park 1") + " " + &fact("Park 1 search") + " | " + &fact("Hall")).chars().take(3600).collect::<String>(), found.join(" ;; ").chars().take(3200).collect::<String>()));
            });
        }
    });
    for l in lines.lock().unwrap().values() {
        println!("{l}");
    }
    println!("--- of {}", to - from);
    for (k, v) in all.lock().unwrap().iter() {
        println!("{k}: {} ({})", v.len(), v.iter().take(12).cloned().collect::<Vec<_>>().join(" "));
    }
}

fn fact_of(m: &vitruvian::model::Model, n: &str) -> String {
    m.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default()
}
