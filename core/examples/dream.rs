//! dream [count] : builds many dream cities and cave lounges, and prints the
//! rules that fail, the weight of the models and how long they take.
use std::collections::BTreeMap;
use std::time::Instant;
use vitruvian::catalogue;

fn main() {
    let count: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(120);
    for kind in ["keep", "dark-citadel", "new-castle", "crag", "interior-cave", "dream-city"] {
        let n = if kind == "dream-city" || kind == "interior-cave" { count } else { 3 };
        let (mut tris, mut ms, mut most, mut slow) = (0, 0, 0, 0);
        let mut bad: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for seed in 1..n + 1 {
            let size = if kind == "dream-city" && seed % 3 == 1 { ";floors=9;width=520" } else if kind == "dream-city" && seed % 7 == 2 { ";floors=3;width=140" } else if kind == "interior-cave" && seed % 3 == 1 { ";floors=1;width=10" } else if kind == "interior-cave" && seed % 3 == 2 { ";floors=6;width=30" } else { "" };
            let ask = format!("kind={kind};seed={seed}{size}");
            let t = Instant::now();
            let m = catalogue::build(&catalogue::parse(&ask)).expect("known type");
            let took = t.elapsed().as_millis() as usize;
            tris += m.triangles();
            ms += took;
            most = most.max(m.triangles());
            slow = slow.max(took);
            for c in m.checks.iter().filter(|c| c.failed > 0) {
                bad.entry(c.rule.to_string()).or_default().push(format!("{seed}:{:.2}", c.worst));
            }
            for f in m.facts.iter().filter(|f| f.0 == "Way broken at") {
                println!("  way {seed}: {}", f.1);
            }
            if seed == 2 || kind == "dream-city" && (seed == 1 || seed == 3) {
                let mut parts: BTreeMap<String, usize> = BTreeMap::new();
                for e in &m.elems {
                    *parts.entry(e.name.clone()).or_default() += e.ranges.iter().map(|r| r.count / 3).sum::<usize>();
                }
                let mut parts: Vec<_> = parts.into_iter().collect();
                parts.sort_by_key(|p| std::cmp::Reverse(p.1));
                println!("  {:?}", &parts[..parts.len().min(9)]);
            }
        }
        println!("{kind}: {n} built, mean {} triangles, most {most}, mean {} ms, slowest {slow} ms", tris / n as usize, ms / n as usize);
        for (rule, who) in &bad {
            println!("  BREAKS {rule} in {}: {}", who.len(), who[..who.len().min(14)].join(" "));
        }
    }
}
