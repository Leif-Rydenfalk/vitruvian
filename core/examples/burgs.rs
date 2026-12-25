//! burgs <seeds> : measures how different grown castles are from one another.
//!
//! Two things are measured for every seed. The ground plan is rasterised into
//! a grid of 28 by 28 cells over the castle's own bounding box, so that a
//! plan is a pattern and not a size. The skyline is the highest point built
//! in each of 48 directions round the centre, divided by the tallest point,
//! so that a skyline is a shape and not a height. Two castles are then
//! compared cell by cell and direction by direction.
//!
//! What is reported is the average and the smallest difference over every
//! pair, the number of pairs that are nearly the same, and the spread of the
//! things that make a castle: how many wards, towers, rooms and periods, and
//! which rooms it holds.

use std::collections::BTreeMap;
use std::sync::Mutex;
use vitruvian::burg;
use vitruvian::catalogue;
use vitruvian::examples;
use vitruvian::model::{Kind, Model};

const GRID: usize = 28;
const RAYS: usize = 48;

struct Print {
    seed: u64,
    plan: Vec<bool>,
    sky: Vec<f64>,
    rooms: usize,
    kinds: usize,
    top: f64,
    wide: f64,
    text: String,
}

fn fact(m: &Model, n: &str) -> String {
    m.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default()
}

fn take(m: &Model, seed: u64) -> Print {
    // The ground plan: every room of every storey, flattened.
    let (mut x0, mut y0, mut x1, mut y1) = (1.0e18f64, 1.0e18f64, -1.0e18f64, -1.0e18f64);
    for s in m.spaces.iter() {
        for c in s.corners.iter() {
            x0 = x0.min(c.x);
            y0 = y0.min(c.y);
            x1 = x1.max(c.x);
            y1 = y1.max(c.y);
        }
    }
    let mut plan = vec![false; GRID * GRID];
    let (w, d) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    for s in m.spaces.iter() {
        for j in 0..GRID {
            for i in 0..GRID {
                if plan[j * GRID + i] {
                    continue;
                }
                let px = x0 + (i as f64 + 0.5) * w / GRID as f64;
                let py = y0 + (j as f64 + 0.5) * d / GRID as f64;
                let mut inside = true;
                for k in 0..4 {
                    let (a, b) = (s.corners[k], s.corners[(k + 1) % 4]);
                    if (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x) < 0.0 {
                        inside = false;
                    }
                }
                if inside {
                    plan[j * GRID + i] = true;
                }
            }
        }
    }
    // The skyline: the highest built point in each direction from the middle.
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let mut sky = vec![0.0f64; RAYS];
    let mut top = 0.0f64;
    // How far the built fabric reaches, walls and towers included, which is
    // what a published size across measures. The rooms alone miss the
    // curtain, and a curtain is most of a castle.
    let (mut bx0, mut by0, mut bx1, mut by1) = (1.0e18f64, 1.0e18f64, -1.0e18f64, -1.0e18f64);
    for e in m.elems.iter() {
        if e.kind == Kind::Terrain || e.kind == Kind::Tree || e.kind == Kind::Road {
            continue;
        }
        for r in e.ranges.iter() {
            let q = &m.bufs[r.mat].pos;
            let mut v = r.start;
            while v < r.start + r.count {
                let (x, y, z) = (q[v * 3] as f64, q[v * 3 + 1] as f64, q[v * 3 + 2] as f64);
                let a = (y - cy).atan2(x - cx);
                let k = (((a / std::f64::consts::TAU + 1.0) * RAYS as f64) as usize) % RAYS;
                if z > sky[k] {
                    sky[k] = z;
                }
                top = top.max(z);
                bx0 = bx0.min(x);
                by0 = by0.min(y);
                bx1 = bx1.max(x);
                by1 = by1.max(y);
                v += 7;
            }
        }
    }
    if top > 1.0 {
        for s in sky.iter_mut() {
            *s /= top;
        }
    }
    let mut names: Vec<&str> = Vec::new();
    for s in m.spaces.iter() {
        if !names.contains(&s.name.as_str()) {
            names.push(s.name.as_str());
        }
    }
    let text = format!("{} | {} | {}", fact(m, "Site"), fact(m, "How it grew"), fact(m, "Building periods"));
    let built = if bx1 > bx0 { (bx1 - bx0).max(by1 - by0) } else { w.max(d) };
    Print { seed, plan, sky, rooms: m.spaces.len(), kinds: names.len(), top, wide: built, text }
}

/// How unlike two castles are, from 0 (the same) to 1.
fn apart(a: &Print, b: &Print) -> (f64, f64) {
    let mut cells = 0.0;
    for i in 0..GRID * GRID {
        if a.plan[i] != b.plan[i] {
            cells += 1.0;
        }
    }
    let mut sky = 0.0;
    for i in 0..RAYS {
        sky += (a.sky[i] - b.sky[i]).abs();
    }
    (cells / (GRID * GRID) as f64, sky / RAYS as f64)
}

/// The grey test: the plan and the skyline drawn with no material at all, so
/// that only the shape can tell two castles apart.
fn grey(p: &Print) -> String {
    let mut out = String::new();
    let step = GRID / 14;
    for j in (0..GRID).step_by(step) {
        for i in (0..GRID).step_by(step) {
            let mut on = false;
            for b in 0..step {
                for a in 0..step {
                    if p.plan[(j + b) * GRID + i + a] {
                        on = true;
                    }
                }
            }
            out.push(if on { '#' } else { '.' });
        }
        out.push(' ');
        // The skyline of this band of directions, as a column of its own.
        let k = j * RAYS / GRID;
        let h = p.sky[k % RAYS];
        out.push_str(&"|".repeat(1 + (h * 12.0) as usize));
        out.push('\n');
    }
    out
}

/// Every named castle laid beside what is published about it. The published
/// figures are estimated from memory and were not checked against a survey:
/// they are a calibration, not a claim about the buildings.
fn after() {
    println!();
    println!("Named castles sent through the same rules, laid beside what is published.");
    println!("The published figures are ESTIMATED FROM MEMORY, not checked against a survey.");
    println!("Across is the whole enclosure. High is the tallest tower above the ward it stands");
    println!("on, not above sea level, because the height of a hill is not the height of a castle.");
    println!("{:<24} {:>7} {:>7} {:>6} | {:>7} {:>7} {:>6} | {:>5} {:>5} {:>6}",
        "after", "across", "ours", "off", "high", "ours", "off", "rooms", "kinds", "faults");
    for e in examples::EXAMPLES.iter() {
        if e.3 != "castle-grown" {
            continue;
        }
        let ask = format!("kind=castle-grown;seed=4;floors={};width={};moves=like:{}", e.4, e.5, e.0);
        let done = std::panic::catch_unwind(|| catalogue::build(&catalogue::parse(&ask)));
        let s = match burg::said(e.0) {
            Some(s) => *s,
            None => continue,
        };
        match done {
            Ok(Some(m)) => {
                let p = take(&m, 0);
                let r = vitruvian::inspect::inspect(&m);
                let bad: usize = r.findings.iter().filter(|f| f.severity == vitruvian::inspect::FAULT).count();
                let broke: usize = m.checks.iter().filter(|c| c.failed > 0).count();
                let off = |a: f64, b: f64| 100.0 * (b - a) / a.max(1.0);
                // The height of the fabric, as the model itself recorded it.
                let high: f64 = fact(&m, "Tallest tower").split(' ').next()
                    .and_then(|t| t.parse::<f64>().ok()).unwrap_or(p.top);
                println!("{:<24} {:>7.0} {:>7.0} {:>5.0}% | {:>7.0} {:>7.0} {:>5.0}% | {:>5} {:>5} {:>6}",
                    e.1.replace("After ", ""), s.1, p.wide, off(s.1, p.wide),
                    s.2, high, off(s.2, high), p.rooms, p.kinds, bad + broke);
            }
            _ => println!("{:<24} {:>7.0} {:>7}", e.1.replace("After ", ""), s.1, "PANIC"),
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seeds: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
    let next = Mutex::new(1u64);
    let out: Mutex<Vec<Print>> = Mutex::new(Vec::new());
    let bad: Mutex<Vec<u64>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let seed = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                if seed > seeds {
                    break;
                }
                let ask = format!("kind=castle-grown;seed={seed}");
                let done = std::panic::catch_unwind(|| catalogue::build(&catalogue::parse(&ask)));
                match done {
                    Ok(Some(m)) => {
                        if m.spaces.is_empty() {
                            bad.lock().unwrap().push(seed);
                        } else {
                            let p = take(&m, seed);
                            out.lock().unwrap().push(p);
                        }
                    }
                    _ => bad.lock().unwrap().push(seed),
                }
            });
        }
    });
    let mut all = out.into_inner().unwrap();
    all.sort_by_key(|p| p.seed);
    let bad = bad.into_inner().unwrap();
    println!("built {} of {}, {} failed {:?}", all.len(), seeds, bad.len(), bad.iter().take(20).collect::<Vec<_>>());
    if all.len() < 2 {
        println!("too few to compare");
        return;
    }
    let (mut sum_plan, mut sum_sky, mut n) = (0.0, 0.0, 0.0);
    let (mut low_plan, mut low_sky) = (1.0e9f64, 1.0e9f64);
    let mut twins = 0;
    let mut worst = (1.0e9, 0u64, 0u64);
    for i in 0..all.len() {
        for j in 0..i {
            let (dp, ds) = apart(&all[i], &all[j]);
            sum_plan += dp;
            sum_sky += ds;
            n += 1.0;
            low_plan = low_plan.min(dp);
            low_sky = low_sky.min(ds);
            if dp < 0.04 && ds < 0.03 {
                twins += 1;
            }
            if dp + ds < worst.0 {
                worst = (dp + ds, all[j].seed, all[i].seed);
            }
        }
    }
    println!("ground plan: average {:.3} of the grid differs, closest pair {:.3}", sum_plan / n, low_plan);
    println!("skyline: average {:.3} of the height differs, closest pair {:.3}", sum_sky / n, low_sky);
    println!("pairs that are nearly the same: {} of {} ({:.4} percent)", twins, n as u64, 100.0 * twins as f64 / n);
    println!("closest pair of all: seeds {} and {} at {:.3}", worst.1, worst.2, worst.0);
    // The spread of what a castle is made of.
    let mut rooms: BTreeMap<usize, usize> = BTreeMap::new();
    let mut tops: Vec<f64> = Vec::new();
    let mut wides: Vec<f64> = Vec::new();
    let mut kinds: BTreeMap<usize, usize> = BTreeMap::new();
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    for p in all.iter() {
        *rooms.entry(p.rooms / 10).or_default() += 1;
        *kinds.entry(p.kinds).or_default() += 1;
        tops.push(p.top);
        wides.push(p.wide);
        *said.entry(p.text.clone()).or_default() += 1;
    }
    tops.sort_by(|a, b| a.partial_cmp(b).unwrap());
    wides.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("rooms per castle, in tens: {:?}", rooms);
    println!("kinds of room per castle: {:?}", kinds);
    println!("height from {:.1} to {:.1} m, middle {:.1}", tops[0], tops[tops.len() - 1], tops[tops.len() / 2]);
    println!("across from {:.1} to {:.1} m, middle {:.1}", wides[0], wides[wides.len() - 1], wides[wides.len() / 2]);
    println!("distinct site, growth and period strings: {} of {}", said.len(), all.len());
    let mut most: Vec<(&String, &usize)> = said.iter().collect();
    most.sort_by(|a, b| b.1.cmp(a.1));
    for (k, v) in most.iter().take(6) {
        println!("  {v} x {k}");
    }
    // The grey test, on the shape alone.
    println!();
    println!("The grey test: 24 seeds as plan and skyline, with no material at all.");
    for p in all.iter().take(24) {
        println!("seed {} | {}", p.seed, p.text);
        print!("{}", grey(p));
    }
    after();
}
