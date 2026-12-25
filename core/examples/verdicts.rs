//! verdicts : builds every type in the catalogue and prints which of the three
//! things it says about its own structure: calculated and stands, calculated
//! and fails, or not calculated and therefore a picture and not a building.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use vitruvian::{bones, catalogue};

fn main() {
    let seeds: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(2);
    let mut jobs: Vec<(&str, &str, u32)> = Vec::new();
    for e in catalogue::ENTRIES.iter() {
        for seed in 1..seeds + 1 {
            jobs.push((e.id, e.group, seed));
        }
    }
    let (next, lines) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let Some((id, group, seed)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let m = catalogue::build(&catalogue::parse(&format!("kind={id};seed={seed}"))).expect("known type");
                let said = m.facts.iter().find(|f| f.0 == "Structure verdict").map_or(String::new(), |f| f.1.clone());
                let (group_of, rest) = if let Some(r) = said.strip_prefix(bones::STANDS) {
                    ("STANDS", r)
                } else if let Some(r) = said.strip_prefix(bones::FAILS) {
                    ("FAILS", r)
                } else if let Some(r) = said.strip_prefix(bones::PICTURE) {
                    ("PICTURE", r)
                } else {
                    ("NOTHING SAID", said.as_str())
                };
                let status = m.facts.iter().find(|f| f.0 == "Status").map_or(String::new(), |f| f.1.clone());
                let rest = rest.trim_start_matches(": ");
                lines.lock().expect("no panic while held").push(format!(
                    "{group_of:12} {id:18} {seed} {group:24} {} | {}",
                    rest.chars().take(150).collect::<String>(),
                    status.chars().take(110).collect::<String>()
                ));
            });
        }
    });
    let mut lines = lines.into_inner().expect("threads are done");
    lines.sort();
    for l in lines.iter() {
        println!("{l}");
    }
    for name in ["STANDS", "FAILS", "PICTURE", "NOTHING SAID"] {
        println!("{name}: {}", lines.iter().filter(|l| l.starts_with(name)).count());
    }
    // Nothing may stay silent about its structure.
    if lines.iter().any(|l| l.starts_with("NOTHING SAID")) {
        std::process::exit(1);
    }
}
