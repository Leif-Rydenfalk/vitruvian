//! What happens if nothing is added and only the numbers go up: the same
//! generators, asked for more and more rooms. Prints what holds and what breaks.
//! The last ask is far more than anybody may have: it must end soon all the same.
use vitruvian::catalogue;

fn main() {
    let mut asks: Vec<(String, String)> = Vec::new();
    for size in [80, 150] {
        asks.push((format!("modern villa at {size} percent"), format!("kind=modern-villa;seed=5;width={size}")));
    }
    // One villa part, and then more of it, always in the same white style.
    for (parts, bays, high) in [(1, 6, 3), (1, 24, 3), (4, 24, 3), (200, 31, 60)] {
        let mut words: Vec<String> = Vec::new();
        for i in 0..parts {
            words.push(format!("{}*{}:{}/white", if i % 2 == 0 { "villa" } else { "wave" }, bays, high));
        }
        asks.push((format!("{parts} parts of {bays} bays and {high} storeys"), format!("kind=grown;seed=5;parts={}", words.join(","))));
    }
    for (name, ask) in asks {
        let t = std::time::Instant::now();
        let done = std::panic::catch_unwind(|| catalogue::build(&catalogue::parse(&ask)));
        let ms = t.elapsed().as_millis();
        match done {
            Ok(Some(m)) => {
                let rooms = m.spaces.iter().filter(|s| !["corridor", "exit stair", "hall", "landing", "stair"].contains(&s.name.as_str())).count();
                let bad: Vec<String> = m.checks.iter().filter(|c| c.failed > 0).map(|c| format!("{} {}/{} worst {:.2}", c.rule, c.failed, c.tested, c.worst)).collect();
                let wide = m.spaces.iter().flat_map(|s| s.corners.iter()).fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |b, p| [b[0].min(p.x), b[1].max(p.x), b[2].min(p.y), b[3].max(p.y)]);
                let fact = |n: &str| m.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default();
                println!("{name}: {rooms} rooms, {} spaces, {:.0} x {:.0} m, {} triangles, {ms} ms | broken: {} | {} | {}", m.spaces.len(), wide[1] - wide[0], wide[3] - wide[2], m.triangles(), if bad.is_empty() { "nothing".to_string() } else { bad.join(", ") }, fact("Would somebody want it"), fact("Rooms furnished"));
            }
            _ => println!("{name}: panic or nothing after {ms} ms"),
        }
    }
}
