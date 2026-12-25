//! plans <kind> <from> <to> <file.svg> : draws the plan of every design in a
//! square of its own, in black alone, and measures how alike they are. Colour
//! and furniture cannot help here: if two plans look alike, they are alike.
use vitruvian::catalogue;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, to): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let next = std::sync::Mutex::new(from);
    let all = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let seed = { let mut n = next.lock().unwrap(); *n += 1; *n - 1 };
                if seed >= to { break }
                let ask = catalogue::parse(&format!("kind={};seed={seed}", a[1]));
                if let Ok(Some(m)) = std::panic::catch_unwind(|| catalogue::build(&ask)) {
                    all.lock().unwrap().push((seed, m));
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|x| x.0);
    let (cell, wide) = (520.0, 4);
    let rows = all.len().div_ceil(wide);
    let mut o = format!("<svg xmlns='http://www.w3.org/2000/svg' width='{}' height='{}' font-family='Helvetica' font-size='15'><rect width='100%' height='100%' fill='white'/>", cell * wide as f64, (cell + 90.0) * rows as f64);
    // One scale for all, so that a small one is seen to be small.
    let reach = all.iter().map(|(_, m)| m.focus.map(|f| f[3]).unwrap_or(40.0)).fold(1.0, f64::max);
    let mut letters: Vec<(u64, Vec<String>)> = Vec::new();
    for (i, (seed, m)) in all.iter().enumerate() {
        let (x, y) = ((i % wide) as f64 * cell + cell / 2.0, (i / wide) as f64 * (cell + 90.0) + cell / 2.0 + 40.0);
        let k = cell * 0.48 / reach;
        let count = m.storeys.len().max(1) as i32;
        // The level with the most walls says most.
        let level = (0..count).max_by_key(|s| m.plan.iter().filter(|l| l.storey == *s).count()).unwrap_or(0);
        for l in m.plan.iter().filter(|l| l.storey == level) {
            let w = match l.kind { 0 | 1 => 1.8, 5 => 0.8, _ => 0.0 };
            if w > 0.0 {
                o += &format!("<path d='M{:.1} {:.1}L{:.1} {:.1}' stroke='black' stroke-width='{w}'/>", x + l.a.x * k, y - l.a.y * k, x + l.b.x * k, y - l.b.y * k);
            }
        }
        let fact = |n: &str| m.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default();
        o += &format!("<text x='{:.0}' y='{:.0}'>seed {seed}, level {} of {count}</text>", x - cell / 2.0 + 12.0, y - cell / 2.0 - 16.0, level + 1);
        // The levels from the side, at the same scale.
        for s in m.storeys.iter() {
            let h = s.level * k;
            o += &format!("<path d='M{:.1} {:.1}h26' stroke='black' stroke-width='2'/>", x - cell / 2.0 + 8.0, y + cell / 2.0 + 24.0 - h);
        }
        println!("Air {seed}: {}", fact("Air"));
        println!("{seed}: {} | {} | {} | {}", fact("Complex"), fact("Halls"), fact("Longest walk to a stair"), fact("Search"));
        letters.push((*seed, (1..=count).map(|n| fact(&format!("Letters {n}"))).filter(|s| !s.is_empty()).collect()));
    }
    o += "</svg>";
    std::fs::write(&a[4], o).unwrap();
    // How alike: the share of squares that are of the same sort in both, over
    // squares where at least one is built, in the best of eight positions.
    let mut worst: Vec<(f64, u64, u64)> = Vec::new();
    for i in 0..letters.len() {
        for j in 0..i {
            let (Some(p), Some(q)) = (letters[i].1.first(), letters[j].1.first()) else { continue };
            let grid = |s: &String| s.split('/').filter(|r| !r.is_empty()).map(|r| r.bytes().collect::<Vec<u8>>()).collect::<Vec<_>>();
            let (p, q) = (grid(p), grid(q));
            let n = p.len();
            let mut best: f64 = 0.0;
            for t in 0..8 {
                let (mut same, mut either) = (0.0, 0.0);
                for y in 0..n {
                    for x in 0..n {
                        let (mut u, mut v) = (x, y);
                        if t & 1 > 0 { u = n - 1 - u }
                        if t & 2 > 0 { v = n - 1 - v }
                        if t & 4 > 0 { std::mem::swap(&mut u, &mut v) }
                        let (c, d) = (p[y][x], q[v][u]);
                        if c != b'.' || d != b'.' { either += 1.0 }
                        if c == d && c != b'.' { same += 1.0 }
                    }
                }
                best = best.max(same / f64::max(either, 1.0));
            }
            worst.push((best, letters[j].0, letters[i].0));
        }
    }
    worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    if !worst.is_empty() {
        println!("alike: mean {:.2}, most {:.2} (seeds {} and {})", worst.iter().map(|w| w.0).sum::<f64>() / worst.len() as f64, worst[0].0, worst[0].1, worst[0].2);
    }
}
