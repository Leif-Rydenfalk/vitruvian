//! Designs that once broke a rule, built again by themselves. Prints what each
//! breaks now and why, and fails if anything does. `hard <part> <of>`.
use vitruvian::catalogue;

const ASKS: [&str; 31] = [
    "kind=water-park-wild;seed=1;floors=0;width=0",
    "kind=within;seed=3;floors=9999;width=9999",
    "kind=complex;seed=1;floors=0;width=0",
    "kind=lagoon;seed=3;floors=9999;width=9999",
    "kind=water-park-wild;seed=3;floors=9999;width=9999",
    "kind=complex;seed=10",
    "kind=complex;seed=12",
    "kind=park-book;seed=1;floors=0;width=0",
    "kind=water-park-wild;seed=4;floors=0;width=0",
    "kind=complex;seed=21",
    "kind=complex;seed=23",
    "kind=park-book;seed=2;floors=1;width=1",
    "kind=water-park-wild;seed=6;width=240",
    "kind=harbour;seed=6",
    "kind=harbour;seed=7",
    "kind=complex;seed=5",
    "kind=complex;seed=3;floors=9999;width=9999",
    "kind=complex;seed=1;floors=9999;width=9999",
    "kind=complex;seed=2;floors=9999;width=9999",
    "kind=complex;seed=3",
    "kind=complex;seed=30",
    "kind=complex;seed=31",
    "kind=complex;seed=32",
    "kind=complex;seed=33",
    "kind=complex;seed=4;floors=60;width=200",
    "kind=complex;seed=5;floors=40;width=150",
    "kind=complex;seed=6;floors=25;width=100",
    "kind=complex;seed=7;floors=16;width=100",
    "kind=complex;seed=1;floors=1;width=1",
    "kind=complex;seed=2;floors=1;width=1",
    "kind=complex;seed=3;floors=1;width=1",
];

fn main() {
    let n = |i: usize| std::env::args().nth(i).and_then(|v| v.parse::<usize>().ok());
    let (part, of) = (n(1).unwrap_or(0), n(2).unwrap_or(1));
    let mut broken = 0;
    for ask in ASKS.iter().skip(part).step_by(of) {
        let t = std::time::Instant::now();
        let Some(m) = catalogue::build(&catalogue::parse(ask)) else {
            println!("{ask}: nothing was built");
            broken += 1;
            continue;
        };
        let bad: Vec<String> = m.checks.iter().filter(|c| c.failed > 0).map(|c| format!("{} at {:.2}", c.rule, c.worst)).collect();
        broken += bad.len();
        println!("{ask}: {} s, {}", t.elapsed().as_secs(), if bad.is_empty() { "nothing broken".to_string() } else { format!("BREAKS {}", bad.join(", ")) });
        for f in m.facts.iter().filter(|f| ["Drawn again", "Longest way out", "Slides for halls", "Halls", "Longest walk to a stair", "Too far from a way out", "Ways out", "Slides", "In the park"].contains(&f.0.as_str())) {
            println!("    {}: {}", f.0, f.1);
        }
    }
    if broken > 0 {
        println!("{broken} rules broken");
        std::process::exit(1);
    }
}
