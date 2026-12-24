//! Builds a sample of every type on all cores. Prints the needs that are not
//! met, failed checks, size and time, and writes the plans of the houses to
//! `out/`. Fails if a build panics. `check 1 4` takes the second of four
//! shares of the work.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use vitruvian::{catalogue, export, rules};

const HOUSES: [&str; 5] = ["house", "luxury", "estate", "farmhouse", "student-house"];

fn main() {
    std::fs::create_dir_all("out").expect("out/ can be made");
    let mut jobs: Vec<(&str, u32)> = Vec::new();
    for e in catalogue::ENTRIES.iter() {
        for seed in 1..if HOUSES.contains(&e.id) { 7 } else { 3 } {
            jobs.push((e.id, seed));
        }
    }
    let args: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    if let [share, of] = args[..] {
        jobs = jobs.into_iter().enumerate().filter(|(i, _)| i % of == share).map(|(_, j)| j).collect();
    }
    let (next, lines, bad) = (AtomicUsize::new(0), Mutex::new(Vec::new()), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let Some((id, seed)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let start = Instant::now();
                let made = std::panic::catch_unwind(|| catalogue::build(&catalogue::parse(&format!("kind={id};seed={seed}"))).expect("known type"));
                let ms = start.elapsed().as_millis();
                let line = match made {
                    Err(_) => {
                        bad.fetch_add(1, Ordering::Relaxed);
                        format!("{id:16} {seed} PANIC")
                    }
                    Ok(m) => {
                        for storey in 0..if HOUSES.contains(id) { 2 } else { 1 } {
                            if storey == 0 && *seed == 1 || HOUSES.contains(id) {
                                std::fs::write(format!("out/{id}-{seed}-{storey}.svg"), export::plan_svg(&m, storey)).expect("plan is written");
                            }
                        }
                        let unmet = m.facts.iter().find(|f| f.0 == "Unmet needs").map_or(String::new(), |f| format!(" unmet {}", f.1));
                        let failed: String = m.checks.iter().filter(|c| c.failed > 0).map(|c| format!(" FAIL {} {}/{};", rules::rule(c.rule).text, c.failed, c.tested)).collect();
                        let bones: String = m.facts.iter().filter(|f| ["Structure", "Foundation", "Structure unsolved"].contains(&f.0.as_str())).map(|f| format!("\n      {}: {}", f.0, f.1)).collect();
                        format!("{id:16} {seed} {ms:>6} ms {:>5}k{unmet}{failed}{bones}", m.triangles() / 1000)
                    }
                };
                lines.lock().expect("no panic while held").push(line);
            });
        }
    });
    let mut lines = lines.into_inner().expect("threads are done");
    lines.sort();
    std::fs::write(format!("out/checks-{}.txt", args.first().unwrap_or(&0)), lines.join("\n") + "\n").expect("list is written");
    println!("{}", lines.join("\n"));
    if bad.into_inner() > 0 {
        std::process::exit(1);
    }
}
