//! The grey test for towers: draw many seeds, measure the outline, the plan
//! and the crown of each, and report how different they really are. Colour
//! is not variety; the shape of the thing is.
//!
//! `cargo run --release -p vitruvian --example skyline [seeds]`

use vitruvian::math::*;
use vitruvian::skyline::*;

/// The outline of one tower as numbers: sixteen radii at five heights, each
/// divided by the width at the foot, so only the shape is compared.
fn signature(d: &Design) -> Vec<f64> {
    let sh = Shape { d: d.clone(), levels: Vec::new(), top: 1.0 };
    let mut out = Vec::with_capacity(80);
    for i in 0..5 {
        let t = i as f64 / 4.0;
        let ring = sh.ring(t, 16);
        for q in ring.iter() {
            out.push(root(q.x * q.x + q.y * q.y) / max(d.half, 1e-6));
        }
    }
    out
}

fn apart(a: &Vec<f64>, b: &Vec<f64>) -> f64 {
    let mut sum = 0.0;
    for i in 0..a.len() {
        let e = a[i] - b[i];
        sum += e * e;
    }
    root(sum / a.len() as f64)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seeds: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
    let mut sigs: Vec<Vec<f64>> = Vec::new();
    let mut families: Vec<String> = Vec::new();
    let mut outlines: Vec<String> = Vec::new();
    let mut crowns = [0usize; CROWNS.len()];
    let mut plans = [0usize; PLANS.len()];
    let mut curves = [0usize; CURVES.len()];
    let mut shafts = [0usize; SHAFTS.len()];
    let mut feet = [0usize; FEET.len()];
    for s in 0..seeds {
        let mut rng = Rng::new(s as u64 ^ 0x5b17_0e51_c0de_1a7d);
        let d = Design::pick(&mut rng, 20 + (s % 100), 24.0 + (s % 30) as f64);
        crowns[d.crown] += 1;
        plans[d.plan] += 1;
        curves[d.curve] += 1;
        shafts[d.shaft] += 1;
        feet[d.foot] += 1;
        families.push(format!("{} {} {} {} {} {} {} {}", d.plan, d.curve, d.twist, d.shaft, d.bone, d.skin, d.crown, d.foot));
        outlines.push(format!("{} {} {}", d.plan, d.curve, d.crown));
        sigs.push(signature(&d));
    }
    let count = |v: &Vec<String>| -> usize {
        let mut seen: Vec<&String> = Vec::new();
        for q in v.iter() {
            if !seen.iter().any(|p| *p == q) {
                seen.push(q);
            }
        }
        seen.len()
    };
    // How close the two most alike towers are, and how many pairs are so
    // close that a person would call them the same building.
    let mut closest = 9.0f64;
    let mut twins = 0usize;
    let mut sum = 0.0;
    let mut pairs = 0usize;
    for i in 0..sigs.len() {
        for j in i + 1..sigs.len() {
            let e = apart(&sigs[i], &sigs[j]);
            closest = min(closest, e);
            sum += e;
            pairs += 1;
            if e < 0.02 {
                twins += 1;
            }
        }
    }
    println!("seeds: {}", seeds);
    println!("family tuples: {} of {}", count(&families), seeds);
    println!("plan, curve and crown together: {} of {}", count(&outlines), seeds);
    println!("outline distance: closest {:.4}, mean {:.4}", closest, sum / max(pairs as f64, 1.0));
    println!("pairs closer than 2 percent: {}", twins);
    let show = |name: &str, counts: &[usize], names: &[&str]| {
        let mut line = String::new();
        for i in 0..counts.len() {
            line = format!("{}{} {}, ", line, names[i], counts[i]);
        }
        println!("{}: {}", name, line);
    };
    show("plans", &plans, &PLANS);
    show("curves", &curves, &CURVES);
    show("crowns", &crowns, &CROWNS);
    show("shafts", &shafts, &SHAFTS);
    show("feet", &feet, &FEET);
    let empty = crowns.iter().filter(|q| **q == 0).count()
        + plans.iter().filter(|q| **q == 0).count()
        + curves.iter().filter(|q| **q == 0).count();
    println!("--- families never drawn: {}", empty);
    println!("--- twins: {}", twins);
    grey(24);
}

/// The grey test: twenty four towers side by side in one grey, as the
/// shape a person would see from the street. If two look alike, the rules
/// have no variety in them yet.
fn grey(n: usize) {
    let (cell_w, cell_h) = (210.0, 430.0);
    let cols = 6;
    let rows = (n + cols - 1) / cols;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><rect width=\"100%\" height=\"100%\" fill=\"#f2f1ee\"/>",
        cols as f64 * cell_w, rows as f64 * cell_h, cols as f64 * cell_w, rows as f64 * cell_h
    );
    for i in 0..n {
        let mut rng = Rng::new(i as u64 ^ 0x5b17_0e51_c0de_1a7d);
        let d = Design::pick(&mut rng, 30 + i * 4, 22.0 + (i % 11) as f64 * 2.0);
        let sh = Shape { d: d.clone(), levels: Vec::new(), top: 1.0 };
        let steps = 90;
        let mut left = String::new();
        let mut right = String::new();
        // The silhouette: how far the plate reaches each way at each height.
        let mut most: f64 = 1.0;
        let mut pts: Vec<(f64, f64, f64)> = Vec::new();
        for q in 0..=steps {
            let t = q as f64 / steps as f64;
            let ring = sh.ring(t, 40);
            let (mut lo, mut hi) = (0.0f64, 0.0f64);
            for p in ring.iter() {
                lo = min(lo, p.x);
                hi = max(hi, p.x);
            }
            most = max(most, max(hi, -lo));
            pts.push((t, lo, hi));
        }
        let (ox, oy) = ((i % cols) as f64 * cell_w + cell_w / 2.0, (i / cols) as f64 * cell_h + cell_h - 40.0);
        let sx = cell_w * 0.40 / most;
        let sy = cell_h - 70.0;
        for (t, lo, hi) in pts.iter() {
            left = format!("{} {},{}", left, ox + lo * sx, oy - t * sy);
            right = format!("{},{} {}", ox + hi * sx, oy - t * sy, right);
        }
        svg = format!(
            "{}<polygon points=\"{}{}\" fill=\"#8e8d88\" stroke=\"#55544f\" stroke-width=\"0.7\"/>",
            svg, left, right
        );
        svg = format!(
            "{}<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"9\" text-anchor=\"middle\" fill=\"#55544f\">{} {} {}</text>",
            svg, ox, oy + 14.0, PLANS[d.plan], CURVES[d.curve], CROWNS[d.crown]
        );
    }
    svg = format!("{}</svg>", svg);
    let _ = std::fs::create_dir_all("out");
    if std::fs::write("out/grey.svg", svg).is_ok() {
        println!("grey sheet: out/grey.svg, {} towers", n);
    }
}
