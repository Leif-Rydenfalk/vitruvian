//! Times one building at a time: the whole design, one full drawing, one
//! drawing for the calculation, and the calculation alone.
use std::time::Instant;
use vitruvian::catalogue;

fn main() {
    println!("{:16} {:>7} {:>7} {:>7} {:>7} ms  rounds", "type", "whole", "full", "trial", "bones");
    let mut slow = 0;
    for e in catalogue::ENTRIES.iter() {
        let spec = catalogue::parse(&format!("kind={};seed=2", e.id));
        let t = Instant::now();
        let m = catalogue::build(&spec).expect("known type");
        let whole = t.elapsed().as_millis();
        let t = Instant::now();
        let mut one = catalogue::once(&spec, false).expect("known type");
        let full = t.elapsed().as_millis();
        let t = Instant::now();
        catalogue::once(&spec, true).expect("known type");
        let trial = t.elapsed().as_millis();
        let t = Instant::now();
        if !one.spaces.is_empty() {
            catalogue::again(&mut one, &spec);
        }
        let bones = t.elapsed().as_millis();
        let mended = m.facts.iter().find(|f| f.0 == "Mended").map_or("", |f| f.1.as_str());
        println!("{:16} {whole:>7} {full:>7} {trial:>7} {bones:>7}     {mended}", e.id);
        slow += (whole > 1000) as usize;
    }
    println!("{slow} types take more than a second");
}
