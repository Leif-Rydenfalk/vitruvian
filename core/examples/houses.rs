//! Runs the rule book over the plain house.
//!
//!   cargo run --release -p vitruvian --example houses teeth
//!   cargo run --release -p vitruvian --example houses seeds 1 200
//!   cargo run --release -p vitruvian --example houses page out/rulebook.html
//!
//! `teeth` tries every rule on a good house and then on its own bad example,
//! and reports the rules that do not catch what they exist to catch.
//! `seeds` runs many houses and reports every rule that ever fails, and how
//! different the houses are from one another.

use vitruvian::canon;
use vitruvian::plain;
use vitruvian::works::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let what = args.get(1).map(|s| s.as_str()).unwrap_or("teeth");
    match what {
        "teeth" => teeth(),
        "seeds" => {
            let a: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            let b: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(200);
            seeds(a, b);
        }
        "beside" => {
            let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(7);
            let w = plain::design(seed);
            println!("{}", vitruvian::beside::text(&w));
        }
        "page" => {
            let out = args.get(2).cloned().unwrap_or_else(|| String::from("out/rulebook.html"));
            let w = plain::design(7);
            let html = canon::page(&w, &w.title);
            std::fs::write(&out, html).unwrap();
            println!("wrote {}", out);
        }
        _ => println!("teeth | seeds <from> <to> | page <file>"),
    }
}

fn teeth() {
    let w = plain::design(7);
    let book = canon::book();
    println!("{} rules in the book", book.len());
    let t = canon::teeth(&w);
    let mut blunt: Vec<&str> = Vec::new();
    let mut idle: Vec<&str> = Vec::new();
    let mut broken: Vec<&str> = Vec::new();
    let mut mends = (0, 0);
    for r in t.iter() {
        if r.measured == 0 {
            idle.push(r.id);
        } else if !r.catches {
            blunt.push(r.id);
        }
        if !r.good {
            broken.push(r.id);
        }
        if let Some(ok) = r.mends {
            mends.1 += 1;
            if ok {
                mends.0 += 1;
            }
        }
    }
    println!("FAILS on the house ({}): {}", broken.len(), broken.join(", "));
    println!("NOT MEASURED on this house ({}): {}", idle.len(), idle.join(", "));
    println!("DOES NOT CATCH ITS OWN BAD EXAMPLE ({}): {}", blunt.len(), blunt.join(", "));
    println!("mends that put a spoiled house right: {} of {}", mends.0, mends.1);
    for line in canon::broken(&w) {
        println!("  {}", line);
    }
}

fn seeds(from: u64, to: u64) {
    let book = canon::book();
    let mut fails: Vec<(usize, usize)> = (0..book.len()).map(|i| (i, 0)).collect();
    let mut shapes: Vec<(f64, f64, usize, usize, f64)> = Vec::new();
    let mut areas = (1.0e9f64, 0.0f64);
    let mut worst = (0u64, 0usize);
    let mut clean = 0;
    for s in from..=to {
        let w = plain::design(s);
        let mut bad = 0;
        for (i, c) in book.iter().enumerate() {
            if w.kind & c.kinds == 0 {
                continue;
            }
            let f = canon::test(c, &w);
            if f.failed > 0 {
                fails[i].1 += 1;
                bad += 1;
            }
        }
        if bad == 0 {
            clean += 1;
        }
        if bad > worst.1 {
            worst = (s, bad);
        }
        let a = w.floor_area();
        areas.0 = if a < areas.0 { a } else { areas.0 };
        areas.1 = if a > areas.1 { a } else { areas.1 };
        shapes.push((
            w.shell[2] - w.shell[0],
            w.shell[3] - w.shell[1],
            w.rooms.len(),
            w.all(Job::Bed).len(),
            w.roof.pitch,
        ));
    }
    let n = (to - from + 1) as usize;
    println!("{} houses, {} with every rule holding, worst seed {} with {} rules broken", n, clean, worst.0, worst.1);
    println!("floor area from {:.0} to {:.0} m2", areas.0, areas.1);
    let mut rows: Vec<(usize, &str)> = fails.iter().filter(|f| f.1 > 0).map(|f| (f.1, book[f.0].id)).collect();
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    for (count, id) in rows.iter() {
        println!("  fails on {} of {}: {}", count, n, id);
    }
    // How different are they? Count how many pairs share a shape.
    let mut same = 0;
    for i in 0..shapes.len() {
        for j in i + 1..shapes.len() {
            let (a, b) = (&shapes[i], &shapes[j]);
            let near = |x: f64, y: f64| {
                let d = x - y;
                (if d < 0.0 { -d } else { d }) < 0.25
            };
            if near(a.0, b.0) && near(a.1, b.1) && a.2 == b.2 && a.3 == b.3 && near(a.4, b.4) {
                same += 1;
            }
        }
    }
    let pairs = shapes.len() * (shapes.len() - 1) / 2;
    println!("pairs of houses that are the same size, shape, room count and roof: {} of {}", same, pairs);
}
