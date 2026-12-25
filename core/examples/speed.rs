//! Times one building at a time: the whole design with its
//! rounds, one drawing, and the calculation of the structure alone.
use std::time::Instant;
use vitruvian::catalogue;

fn main() {
    // An argument names the types to time, so that one of them can be looked
    // at on its own: speed grown-web,villa-10000
    let only: Vec<String> = std::env::args().skip(1).flat_map(|a| a.split(',').map(|s| s.to_string()).collect::<Vec<_>>()).collect();
    println!("{:16} {:>7} {:>7} {:>7} {:>7} ms  rounds", "type", "whole", "once", "bones", "inspect");
    let mut slow = 0;
    for e in catalogue::ENTRIES.iter() {
        if !only.is_empty() && !only.iter().any(|o| o == e.id) {
            continue;
        }
        let spec = catalogue::parse(&format!("kind={};seed=2", e.id));
        let t = Instant::now();
        let m = catalogue::build(&spec).expect("known type");
        let whole = t.elapsed().as_millis();
        let t = Instant::now();
        let mut one = catalogue::once(&spec).expect("known type");
        let full = t.elapsed().as_millis();
        let t = Instant::now();
        if !one.spaces.is_empty() {
            catalogue::again(&mut one, &spec);
        }
        let bones = t.elapsed().as_millis();
        let mended = m.facts.iter().find(|f| f.0 == "Mended").map_or(String::new(), |f| f.1.clone());
        let mut m = m;
        let t = Instant::now();
        let faults = catalogue::inspected(&mut m);
        let look = t.elapsed().as_millis();
        println!("{:16} {whole:>7} {full:>7} {bones:>7} {look:>7}     {faults} faults {mended}", e.id);
        slow += (whole > 1000) as usize;
    }
    println!("{slow} types take more than a second");
}
