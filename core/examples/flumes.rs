//! flumes <from> <to> : builds a slide tower for each seed and says, for
//! each one, what it made, which rules it broke, what the inspector found,
//! how different the shapes are, and how long it took.
use std::collections::BTreeMap;
use std::sync::Mutex;
use vitruvian::catalogue;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, to): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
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
                // A small site is one flume; a big one a whole tower of them.
                let width = 60 + (seed * 37) % 110;
                let t = std::time::Instant::now();
                let ask = format!("kind=water-slide;seed={seed};width={width}");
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
                catalogue::inspected(&mut m);
                let r = vitruvian::inspect::inspect(&m);
                let fact = |n: &str| m.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default();
                for t in vitruvian::inspect::TESTS {
                    if r.state(t.id) == vitruvian::inspect::FAILED {
                        said.push(format!("[{}]", t.id));
                        all.entry(format!("test {}", t.id)).or_default().push(format!("{seed}"));
                    }
                }
                if m.triangles() > 2_500_000 {
                    all.entry("TRIANGLES over 2.5 M".to_string()).or_default().push(format!("{seed}"));
                }
                if ms > 1500 {
                    all.entry("SLOW over 1.5 s".to_string()).or_default().push(format!("{seed}"));
                }
                if fact("Slide 1").is_empty() {
                    all.entry("NO SLIDE".to_string()).or_default().push(format!("{seed}"));
                }
                let found: Vec<String> = r.findings.iter().filter(|f| f.severity != vitruvian::inspect::NOTE).take(4).map(|f| format!("{}: {}", f.id, f.text)).collect();
                lines.lock().unwrap().insert(seed, format!(
                    "{seed} w{width}: {} tri, {ms} ms | {} | {} | {} | {} | {} | {}",
                    m.triangles(),
                    said.join(", "),
                    fact("Slide 1").chars().take(230).collect::<String>(),
                    fact("Supports").chars().take(200).collect::<String>(),
                    fact("Clearance"),
                    fact("Would somebody want it").chars().take(200).collect::<String>(),
                    found.join(" ;; ").chars().take(300).collect::<String>()
                ));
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
