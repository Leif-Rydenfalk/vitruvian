//! cargo run --release --example partis N OUT.svg : draws N plans of the villa
//! from an idea, and measures how much they differ from one another.

use vitruvian::layout::{Zone, ANY};
use vitruvian::math::*;
use vitruvian::parti::*;

/// The ground plan as a picture of 32 by 32, moved to its middle and scaled
/// to one area, in eight positions, so that a turned copy counts as a copy.
fn print_of(rooms: &[[V2; 4]]) -> Vec<Vec<bool>> {
    let mut whole = 0.0;
    let mut c = p2(0.0, 0.0);
    for r in rooms {
        let a = area(r);
        let m = middle(r);
        whole += a;
        c = p2(c.x + m.x * a, c.y + m.y * a);
    }
    let c = p2(c.x / whole, c.y / whole);
    let k = whole.sqrt() * 2.6 / 32.0;
    (0..8)
        .map(|t| {
            (0..1024)
                .map(|i| {
                    let (mut x, y) = (((i % 32) as f64 - 15.5) * k, ((i / 32) as f64 - 15.5) * k);
                    if t > 3 {
                        x = -x;
                    }
                    let (x, y) = match t % 4 { 0 => (x, y), 1 => (-y, x), 2 => (-x, -y), _ => (y, -x) };
                    rooms.iter().any(|r| within(r, p2(c.x + x, c.y + y)) > 0.0)
                })
                .collect()
        })
        .collect()
}

fn unlike(a: &[Vec<bool>], b: &[Vec<bool>]) -> f64 {
    let mut best: f64 = 1.0;
    for q in b {
        let (mut i, mut u) = (0.0, 0.0);
        for k in 0..1024 {
            i += (a[0][k] && q[k]) as u8 as f64;
            u += (a[0][k] || q[k]) as u8 as f64;
        }
        best = best.min(1.0 - i / u);
    }
    best
}

fn spread(name: &str, list: &[Vec<Vec<bool>>]) {
    let (mut sum, mut n, mut near) = (0.0, 0.0, Vec::new());
    for i in 0..list.len() {
        let mut least: f64 = 1.0;
        for j in 0..list.len() {
            if i != j {
                let d = unlike(&list[i], &list[j]);
                sum += d;
                n += 1.0;
                least = least.min(d);
            }
        }
        near.push(least);
    }
    near.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{name}: {} plans, mean difference {:.3}, to the nearest other plan {:.3} in the middle, copies {}", list.len(), sum / n, near[near.len() / 2], near.iter().filter(|x| **x < 0.12).count());
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: u64 = a.get(1).map_or(48, |x| x.parse().unwrap());
    let path = a.get(2).cloned().unwrap_or("partis.svg".into());
    let moves = a.get(3).cloned().unwrap_or_default();
    let (cols, box_) = (8, 52.0);
    let mut o = String::new();
    let (mut none, mut tried, mut lost) = (0, 0, [0; 7]);
    let mut prints = Vec::new();
    let mut kept = 0;
    let time = std::time::Instant::now();
    for seed in 1..=n {
        let mut rng = Rng::new(seed);
        let beds = 3 + rng.below(4);
        let size = rng.range(0.9, 1.35);
        let p = match solve(&GRAMMAR.read(&moves), beds, size, 3.15, &mut rng) {
            Some(p) => p,
            None => {
                none += 1;
                continue;
            }
        };
        let asked = GRAMMAR.read(&moves);
        kept += asked.iter().zip(p.pick.iter()).all(|(a, b)| a.map_or(true, |a| a == *b)) as usize;
        tried += p.tried;
        for i in 0..7 {
            lost[i] += p.lost[i];
        }
        if seed <= 400 {
            prints.push(print_of(&p.cells.iter().filter(|c| c.storey == 0).map(|c| c.c).collect::<Vec<_>>()));
        }
        if seed > 64 {
            continue;
        }
        let k = seed as usize - 1;
        let (cx, cy) = ((k % cols) as f64 * box_ + box_ / 2.0, (k / cols) as f64 * box_ + box_ / 2.0);
        let pt = |v: V2| format!("{:.2},{:.2}", cx + v.x, cy - v.y);
        for f in 0..p.floors {
            for c in p.cells.iter().filter(|c| c.storey == f) {
                let fill = match c.want.zone { Zone::Pass => "#f3ead6", Zone::Public => "#f2b56b", Zone::Private => "#8fb7dd", Zone::Wet => "#79c7bd", _ => "#b9b3a9" };
                let q: Vec<String> = c.c.iter().map(|v| pt(*v)).collect();
                if f == 0 {
                    o += &format!("<polygon points='{}' fill='{fill}' stroke='#222' stroke-width='.18'/>", q.join(" "));
                } else {
                    o += &format!("<polygon points='{}' fill='{fill}' fill-opacity='.35' stroke='{}' stroke-width='.3' stroke-dasharray='.8 .4'/>", q.join(" "), if f == 1 { "#c0262d" } else { "#5b2a86" });
                }
            }
        }
        for g in p.gates.iter() {
            let e = &p.edges[g.edge];
            if p.cells[e.a].storey == 0 {
                let l = dist2(e.p, e.q);
                let m = p2((e.p.x + e.q.x) / 2.0, (e.p.y + e.q.y) / 2.0);
                let d = p2((e.q.x - e.p.x) / l * g.w / 2.0, (e.q.y - e.p.y) / l * g.w / 2.0);
                o += &format!("<polyline points='{} {}' stroke='#fff' stroke-width='.45'/>", pt(p2(m.x - d.x, m.y - d.y)), pt(p2(m.x + d.x, m.y + d.y)));
            }
        }
        for q in p.posts.iter() {
            o += &format!("<circle cx='{:.2}' cy='{:.2}' r='.3' fill='#c0262d'/>", cx + q.1.x, cy - q.1.y);
        }
        let e = &p.edges[p.entry];
        o += &format!("<circle cx='{:.2}' cy='{:.2}' r='.6' fill='#111'/>", cx + (e.p.x + e.q.x) / 2.0, cy - (e.p.y + e.q.y) / 2.0);
        o += &format!("<text x='{}' y='{}' font-size='1.6' text-anchor='middle' font-family='Helvetica'>{seed}: {} / {} / {} / {}</text>", cx, cy + 25.0, GRAMMAR.families[0].1[p.pick[0]].0, GRAMMAR.families[1].1[p.pick[1]].0, GRAMMAR.families[2].1[p.pick[2]].0, GRAMMAR.families[3].1[p.pick[3]].0);
        let _ = ANY;
    }
    let rows = (n.min(64) as usize + cols - 1) / cols;
    std::fs::write(&path, format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {} {}' width='1900'><rect width='100%' height='100%' fill='#fff'/>{o}</svg>", cols as f64 * box_, rows as f64 * box_)).unwrap();
    println!("{n} asked, {none} without a plan, moves kept {kept}, {:.1} plans drawn for each, {:.1} ms each", tried as f64 / n as f64, time.elapsed().as_millis() as f64 / n as f64);
    println!("thrown away: overlap {}, no way in {}, too small {}, no daylight {}, wall before a window {}, no front door {}, no support or plot {}", lost[0], lost[1], lost[2], lost[3], lost[4], lost[5], lost[6]);
    println!("{} designs before a seed varies their sizes", GRAMMAR.count());
    spread("villa from an idea", &prints);
    if a.len() > 4 {
        // The house planner that was there before, measured the same way.
        let old: Vec<_> = (1..=60u64)
            .filter_map(|s| vitruvian::catalogue::once(&vitruvian::catalogue::parse(&format!("kind=luxury;seed={s}"))))
            .map(|m| print_of(&m.spaces.iter().filter(|s| s.storey == 0).map(|s| s.corners).collect::<Vec<_>>()))
            .collect();
        spread("villa before", &old);
        spread("the first 60 of the new ones", &prints[..60.min(prints.len())]);
    }
}
