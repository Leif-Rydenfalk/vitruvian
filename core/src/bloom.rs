//! Buildings that follow the rules of art: towers with whole floor plans, and
//! lighter bodies, domes and pavilions for a town around them.
//!
//! Everything here is drawn from one function, the place on the skin at an
//! angle, a height and a distance outwards. Ribs, floor edges, roots and tops
//! follow that function, so they fit any body and any mixture of bodies.

use crate::art::*;
use crate::math::*;
use crate::model::*;
use crate::moves;
use crate::planned;
use crate::shell::*;
use crate::tower;

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

/// A body to draw on: the place on its skin at an angle and a share of its
/// height, moved outwards.
pub struct Stem<'a> {
    pub art: &'a Field,
    pub on: &'a dyn Fn(f64, f64, f64) -> V2,
    pub floors: usize,
    pub h: f64,
    pub z: f64,
    pub near: bool,
    /// How far a solid roof reaches over the wall, or 0 for a glass top.
    pub eaves: f64,
}

fn face(m: &mut Model, mat: Mat, p: [V3; 4], n: [V3; 4]) {
    m.tri_n(mat, p[0], p[1], p[2], n[0], n[1], n[2]);
    m.tri_n(mat, p[0], p[2], p[3], n[0], n[2], n[3]);
}

fn dice(a: usize, b: usize, seed: u64) -> f64 {
    Rng::new((a as u64).wrapping_mul(73856093) ^ (b as u64).wrapping_mul(19349663) ^ seed).unit()
}

/// The skin of one storey, and the edge of its floor.
pub fn storey(m: &mut Model, s: &Stem, angles: &Vec<f64>, f: usize) {
    let art = s.art;
    let n = angles.len();
    let (t0, t1) = (f as f64 / s.floors as f64, (f + 1) as f64 / s.floors as f64);
    let z = s.z + f as f64 * s.h;
    let mut lo: Vec<V3> = Vec::new();
    let mut hi: Vec<V3> = Vec::new();
    for a in angles.iter() {
        let (p, q) = ((s.on)(*a, t0, 0.0), (s.on)(*a, t1, 0.0));
        lo.push(p3(p.x, p.y, z));
        hi.push(p3(q.x, q.y, z + s.h));
    }
    let mut out: Vec<V3> = Vec::new();
    for i in 0..n {
        let (a, b) = (lo[(i + n - 1) % n], lo[(i + 1) % n]);
        out.push(unit(cross(sub(b, a), sub(hi[i], lo[i]))));
    }
    m.el(Kind::CurtainWall, "skin");
    let mut mats: Vec<usize> = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let mid = angles[i] + PI / n as f64;
        let w = art.weights(mid, (t0 + t1) / 2.0);
        let k = art.owner(&w, dice(i, f, art.seed));
        mats.push(k);
        let l = &art.layers[k];
        let scale = art.value(SCALE, &w);
        let d = dice(i * 7 + 3, f * 3 + 1, art.seed);
        let at = |u: f64| -> [V3; 2] { [mix(lo[i], hi[i], u), mix(lo[j], hi[j], u)] };
        if d < scale {
            // A closed scale, one of three kinds.
            let mat = if d < scale * 0.4 { l.mats[2] } else { l.mats[0] };
            let (a, b) = (at(0.0), at(1.0));
            face(m, mat, [a[0], a[1], b[1], b[0]], [out[i], out[j], out[j], out[i]]);
            continue;
        }
        let shut = limit((1.0 - art.value(GLASS, &w)) * 0.85, 0.0, 0.8);
        let (a, b, c) = (at(0.0), at(shut), at(1.0));
        if shut > 0.03 {
            face(m, l.mats[0], [a[0], a[1], b[1], b[0]], [out[i], out[j], out[j], out[i]]);
        }
        face(m, Mat::Glazing, [b[0], b[1], c[1], c[0]], [out[i], out[j], out[j], out[i]]);
    }
    // The edge of the floor above, with its waves.
    m.el(Kind::Slab, "floor edge");
    let mut far: Vec<V2> = Vec::new();
    let mut reach: Vec<f64> = Vec::new();
    for a in angles.iter() {
        let w = art.weights(*a, t1);
        let v = art.value(WAVES, &w);
        let k = (v + 0.5).floor();
        let e = 0.22 + art.value(RIPPLE, &w) * if k > 0.0 { 0.5 + 0.5 * sin(k * a + f as f64 * 0.42 + art.seed as f64 % 6.0) } else { 0.8 };
        far.push((s.on)(*a, t1, e));
        reach.push(e);
    }
    let (z0, z1) = (z + s.h - 0.34, z + s.h + 0.03);
    for i in 0..n {
        let j = (i + 1) % n;
        let mat = art.layers[mats[i]].mats[1];
        let up = |p: V2, z: f64| p3(p.x, p.y, z);
        m.quad(mat, up(far[i], z0), up(far[j], z0), up(far[j], z1), up(far[i], z1));
        m.quad(mat, up(far[i], z1), up(far[j], z1), hi[j], hi[i]);
        m.quad(mat, hi[i], hi[j], up(far[j], z0), up(far[i], z0));
        if s.near && f + 1 < s.floors && min(reach[i], reach[j]) > 0.95 {
            m.quad(Mat::Glass, up(far[i], z1), up(far[j], z1), up(far[j], z1 + 1.1), up(far[i], z1 + 1.1));
        }
    }
}

/// The lines that run up the body, and the roots they stand on.
pub fn ribs(m: &mut Model, s: &Stem) {
    let art = s.art;
    let high = s.floors as f64 * s.h;
    let steps = limit(high / if s.near { 4.0 } else { 7.0 }, 4.0, 48.0) as usize;
    let fat = limit(high / 60.0, 0.55, 1.5);
    let seg = if s.near { 6 } else { 4 };
    for (q, l) in art.layers.iter().enumerate() {
        let cage = art.way == 5 && q == 0;
        if art.way == 0 && q > 0 && l.v[RIBS] <= art.layers[0].v[RIBS] {
            continue;
        }
        let n = if cage { max(10.0, l.v[RIBS]) } else { l.v[RIBS] } as usize;
        if n == 0 {
            continue;
        }
        let deep = l.v[RIBDEEP] * fat;
        let ways: &[f64] = if l.v[WEAVE] > 0.02 { &[1.0, -1.0] } else { &[0.0] };
        m.el(Kind::Beam, "ribs");
        for way in ways.iter() {
            for j in 0..n {
                let angle = |t: f64| (j as f64 / n as f64) * TAU + l.phase + TAU * (l.v[TWIST] + way * l.v[WEAVE]) * t;
                let mut last: Option<(V3, f64)> = None;
                for i in 0..steps + 1 {
                    let t = i as f64 / steps as f64;
                    let a = angle(t);
                    let own = if cage || art.way == 0 { 1.0 } else { art.weights(a, t)[q] };
                    let r = deep * 0.5 * smooth(own * 1.6 - 0.2) * lerp(1.15, 0.7, t);
                    if r < 0.05 {
                        last = None;
                        continue;
                    }
                    let p = (s.on)(a, t, deep * 0.3 + if cage { 1.3 } else { 0.0 });
                    let p = p3(p.x, p.y, s.z + t * high);
                    if let Some((o, ro)) = last {
                        m.limb(l.mats[1], o, p, ro, r, seg);
                    }
                    last = Some((p, r));
                }
            }
        }
    }
    tracery(m, s);
    let w = art.weights(art_phase(art), 0.0);
    let reach = art.value(ROOT, &w) * limit(high / 90.0, 0.35, 1.25);
    if reach < 1.2 {
        return;
    }
    // Roots or flying buttresses, clear of the ways in on the four sides.
    let l = &art.layers[art.owner(&w, 0.4)];
    let pointed = l.v[POINT] > 0.6;
    let up = min(high * 0.3, 7.0 + reach * 1.9);
    m.el(Kind::Beam, "buttress");
    let n = 12;
    for j in 0..n {
        let a = (j as f64 + 0.5) / n as f64 * TAU;
        let k = a / (PI / 2.0);
        if size_of(k - (k + 0.5).floor()) < 0.12 {
            continue;
        }
        let mut pts = Vec::new();
        for i in 0..9 {
            let u = i as f64 / 8.0;
            // A stone arch bows up and a root hangs down.
            let z = if pointed { root(max(0.0, 1.0 - u * u)) } else { (1.0 - u) * (1.0 - u) };
            let p = (s.on)(a, up * (1.0 - u) / high * 0.5, reach * u);
            pts.push(p3(p.x, p.y, 0.0 + up * z));
        }
        pipe(m, l.mats[1], &pts, &|u| lerp(0.42, 0.72, u) * limit(reach / 7.0, 0.5, 1.1), seg);
        if pointed {
            let b = pts[8];
            m.lathe(l.mats[0], b.x, b.y, &[(0.95, 0.0), (0.8, up * 0.42), (1.0, up * 0.44), (0.0, up * 0.85)], 6, 0.0, TAU, 0);
        }
    }
}

/// Pointed arches from rib to rib, in tiers, where a pointed book holds.
fn tracery(m: &mut Model, s: &Stem) {
    let art = s.art;
    let high = s.floors as f64 * s.h;
    let tier = if s.floors > 24 { 5 } else { 3 };
    for (q, l) in art.layers.iter().enumerate() {
        if l.v[POINT] < 0.8 || l.v[RIBS] < 8.0 || l.v[WEAVE] > 0.02 || (art.way == 0 && q > 0) {
            continue;
        }
        let n = l.v[RIBS] as usize;
        let fat = limit(high / 150.0, 0.09, 0.4);
        m.el(Kind::Ornament, "tracery");
        for k in 0..s.floors / tier {
            let (t0, t1) = ((k * tier) as f64 / s.floors as f64, ((k + 1) * tier) as f64 / s.floors as f64);
            for j in 0..n {
                let a = (j as f64 / n as f64) * TAU + l.phase + TAU * l.v[TWIST] * (t0 + t1) * 0.5;
                if art.way != 0 && art.weights(a, t1)[q] < 0.5 {
                    continue;
                }
                let mut last: Option<V3> = None;
                for i in 0..7 {
                    let u = i as f64 / 6.0;
                    let v = size_of(2.0 * u - 1.0);
                    let t = lerp(t0, t1, 0.52 + 0.4 * (1.0 - v * v * 0.6 - v * 0.4));
                    let p = (s.on)(a + u * TAU / n as f64, t, 0.3);
                    let p = p3(p.x, p.y, s.z + t * high);
                    if let Some(o) = last {
                        m.limb(l.mats[1], o, p, fat, fat, 4);
                    }
                    last = Some(p);
                }
            }
        }
    }
}

fn art_phase(art: &Field) -> f64 {
    art.layers[0].phase
}

/// What stands on the last floor: a dome, a spire or an open flower. Returns
/// the height it reaches.
pub fn top(m: &mut Model, s: &Stem, wide: f64) -> f64 {
    let art = s.art;
    let z = s.z + s.floors as f64 * s.h;
    let w = art.weights(art_phase(art), 1.0);
    let k = art.owner(&w, 0.5);
    let l = &art.layers[k];
    let (point, bloom) = (art.value(POINT, &w), art.value(BLOOM, &w));
    let mid = {
        let (a, b) = ((s.on)(0.0, 1.0, 0.0), (s.on)(PI, 1.0, 0.0));
        let (c, d) = ((s.on)(PI / 2.0, 1.0, 0.0), (s.on)(PI * 1.5, 1.0, 0.0));
        p2((a.x + b.x + c.x + d.x) / 4.0, (a.y + b.y + c.y + d.y) / 4.0)
    };
    let look = Look { frame: l.mats[1], metal: l.mats[2], glass: Mat::Glazing, deep: 0.4, seed: art.seed };
    let cols = if s.near { 48 } else { 24 };
    if bloom > 0.5 {
        let n = max(5.0, l.v[LOBES]);
        let h = wide * 0.95;
        let f = Shell::new(8, cols, true, &|u, v| {
            let a = v * TAU;
            let leaf = size_of(cos(n * (a - l.phase - TAU * l.v[TWIST]) * 0.5));
            let p = (s.on)(a + 0.25 * u, 1.0, wide * 0.55 * u * u * (0.4 + 0.6 * leaf));
            p3(p.x, p.y, z + h * u * (0.3 + 0.7 * leaf) * (1.0 - 0.25 * u))
        });
        m.el(Kind::Roof, "petals");
        f.sheet(m, l.mats[0], 0.1);
        f.lining(m, l.mats[2], 0.1, 0, cols);
        m.el(Kind::Beam, "veins");
        for j in 0..cols {
            if j % 2 == 0 {
                f.rib(m, l.mats[1], j, 0, 1, 0.16, 0.4, &all);
            }
        }
        // A lantern in the middle of the flower.
        m.el(Kind::Ornament, "pistil");
        let r = wide * 0.2;
        m.lathe(Mat::Glazing, mid.x, mid.y, &[(r, z), (r * 1.2, z + h * 0.35), (r * 0.6, z + h * 0.7), (0.0, z + h * 0.95)], 12, 0.0, TAU, 1);
        return z + h;
    }
    let h = wide * lerp(0.7, 3.1, smooth(point));
    let turn = TAU * art.value(TWIST, &w) * 0.4;
    let f = Shell::new(if s.near { 14 } else { 7 }, cols, true, &|u, v| {
        let a = v * TAU + turn * u;
        let b = (s.on)(a, 1.0, s.eaves);
        let round = root(max(0.0, 1.0 - u * u));
        let sharp = (1.0 - u) * (1.0 - 0.45 * u * (1.0 - u) * 2.0);
        let k = lerp(round, sharp, smooth(point * 1.3 - 0.1));
        p3(mid.x + (b.x - mid.x) * k, mid.y + (b.y - mid.y) * k, z + h * u - s.eaves * 0.7 * (1.0 - u) * (1.0 - u))
    });
    if s.eaves > 0.0 {
        m.el(Kind::Roof, "roof");
        f.sheet(m, l.mats[1], 0.0);
        f.lining(m, Mat::Timber, 0.06, 0, cols);
        m.el(Kind::Beam, "hips");
        for j in 0..cols {
            if j % 4 == 0 {
                f.rib(m, l.mats[2], j, 0, 1, 0.12, 0.2, &all);
            }
        }
    } else {
        skin(m, &f, if l.v[SCALE] > 0.3 { 9 } else if l.v[WEAVE] > 0.1 { 2 } else if l.v[RIBS] > 5.0 { 5 } else { 0 }, &look, &all);
    }
    if point > 0.55 {
        m.el(Kind::Ornament, "finial");
        let t = z + h;
        m.lathe(l.mats[2], mid.x, mid.y, &[(0.35, t - 2.0), (0.22, t + wide * 0.22), (0.7, t + wide * 0.26), (0.7, t + wide * 0.3), (0.12, t + wide * 0.34), (0.0, t + wide * 0.62)], 8, 0.0, TAU, 1);
        return t + wide * 0.62;
    }
    z + h
}

/// Petals around the place where one body grows out of another.
// It starts inside the body, so that it grows out of it.
fn collar(m: &mut Model, s: &Stem, wide: f64) {
    if s.art.way != 6 || s.art.layers.len() < 2 {
        return;
    }
    let mut all_w = 0.0;
    for l in s.art.layers.iter() {
        all_w += l.weight;
    }
    let l = &s.art.layers[0];
    let t = l.weight / all_w;
    let z = s.z + t * s.floors as f64 * s.h;
    let n = max(6.0, l.v[LOBES]);
    let f = Shell::new(5, if s.near { 72 } else { 54 }, true, &|u, v| {
        let a = v * TAU;
        let leaf = size_of(cos(n * 0.5 * a));
        let p = (s.on)(a, max(0.0, t - 0.05), wide * 0.34 * u - 0.3);
        p3(p.x, p.y, z - 0.05 * s.floors as f64 * s.h + wide * 0.75 * u * (0.25 + 0.75 * leaf))
    });
    m.el(Kind::Ornament, "collar");
    f.sheet(m, l.mats[0], 0.12);
    f.lining(m, l.mats[2], 0.12, 0, f.cols());
}

/// A pointed or round frame around a way in.
fn portal(m: &mut Model, mat: Mat, at: V2, way: V2, w: f64, h: f64, pointed: bool) {
    m.el(Kind::Ornament, "portal");
    let side = p2(-way.y, way.x);
    for ring in 0..3 {
        let (o, g) = (0.5 * ring as f64, 1.0 + 0.16 * (2 - ring) as f64);
        let mut pts = Vec::new();
        for i in 0..13 {
            let u = -1.0 + i as f64 / 6.0;
            let rise = if pointed { 1.0 - size_of(u) * size_of(u) * 0.45 - size_of(u) * 0.2 } else { root(max(0.0, 1.0 - u * u)) * 0.65 + 0.35 };
            let (x, z) = if i == 0 || i == 12 { (u, 0.0) } else { (u, rise) };
            pts.push(p3(at.x + way.x * o + side.x * x * w * 0.5 * g, at.y + way.y * o + side.y * x * w * 0.5 * g, z * h * g));
        }
        pipe(m, mat, &pts, &|_| 0.17, 6);
    }
}

/// A tower with every floor planned, in the shape that the rules make.
pub fn tower(m: &mut Model, parts: &str, way: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let (art, verdicts) = read(parts, way, rng);
    m.fact("Merged from", art.layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>().join(" + "));
    if art.layers.len() > 1 {
        m.fact("Way of merging", WAYS[art.way].1.to_string());
    }
    let count = |k: &str| verdicts.iter().filter(|v| v.kind == k).count();
    m.fact("Rules merged", format!("{} agree, {} added, {} kept in their own place, {} met in between", count("agree"), count("add"), count("move"), count("meet")));
    m.merged = verdicts;
    m.ground(wide * 2.6 + 30.0, Mat::Grass);
    m.place(0.0, 0.0, 0.0, 0.0);
    let (top, r) = planned_tower(m, art, wide, floors, rng);
    grounds(m, r, rng);
    m.place(0.0, 0.0, 0.0, 0.0);
    m.focus = Some([-r - 9.0, -r - 9.0, 0.0, r + 9.0, r + 9.0, top]);
    top
}

/// Builds the planned tower where the model's frame stands. Returns its top
/// and its reach on the ground.
pub fn planned_tower(m: &mut Model, art: Field, wide: f64, floors: usize, rng: &mut Rng) -> (f64, f64) {
    let lock = moves::read("circle,prism,upright,whole,single,glass,garden", moves::OPEN);
    let wish = tower::Wish { floors, width: wide, homes: false, lock, reach: wide * 2.0, podium: (0, 0.0, 0.0) };
    let sways = art.sways();
    let (high, genes) = planned::dressed(m, &wish, rng, &mut |genes: &mut Vec<tower::Gene>| {
        for g in genes.iter_mut() {
            g.dress_as(art.clone(), if sways { 7 } else { 0 });
            // Desks sit within reach of daylight on every floor.
            for _ in 0..14 {
                let mut far = 0.0;
                for q in 0..6 {
                    let f = g.floors * q / 6;
                    far = max(far, tower::within(&g.plate(f as f64, f, false), g.core).y - g.core.y);
                }
                if far <= 12.4 {
                    break;
                }
                g.scale *= 0.97;
            }
        }
    });
    let mut r = 8.0;
    if let Some(g) = genes.first() {
        for q in g.edge(0.0, true).iter() {
            r = max(r, root(q.x * q.x + q.y * q.y));
        }
        for q in 0..4 {
            let a = q as f64 * PI / 2.0;
            if let Some(art) = &g.art {
                let l = &art.layers[0];
                portal(m, l.mats[2], g.on(a, 0.0, 0.25), p2(cos(a), sin(a)), 4.6, 3.9, l.v[POINT] > 0.6);
            }
        }
    }
    (high, r)
}

/// The skin of one storey of a planned tower, in the axes of its core.
pub fn wall(m: &mut Model, g: &tower::Gene, z: f64, h: f64, f: usize) -> bool {
    let art = match &g.art {
        Some(a) => a,
        None => return false,
    };
    let o = g.shift(f);
    let on = |a: f64, t: f64, out: f64| -> V2 {
        let p = g.on(a, t * g.floors as f64, out);
        p2(p.x - o.x, p.y - o.y)
    };
    let s = Stem { art, on: &on, floors: g.floors, h, z: z - f as f64 * h, near: true, eaves: 0.0 };
    storey(m, &s, &g.angles, f);
    true
}

/// Ribs, roots and top of a planned tower.
pub fn finish(m: &mut Model, g: &tower::Gene, z: f64, h: f64) -> f64 {
    let art = match &g.art {
        Some(a) => a,
        None => return z,
    };
    let on = |a: f64, t: f64, out: f64| g.on(a, t * g.floors as f64, out);
    let s = Stem { art, on: &on, floors: g.floors, h, z: z - g.floors as f64 * h, near: true, eaves: 0.0 };
    m.el(Kind::Roof, "roof");
    m.prism(Mat::Concrete, &g.edge(g.floors as f64 - 0.01, false), z - 0.05, z + 0.3);
    ribs(m, &s);
    let wide = g.scale * art.r(0.7, 1.0);
    collar(m, &s, g.scale);
    top(m, &s, max(6.0, wide))
}

/// A body without rooms of its own, for a town: skin, floors, ribs and top.
pub fn body(m: &mut Model, art: &Field, at: V2, r: f64, floors: usize, h: f64, eaves: f64) -> f64 {
    let on = |a: f64, t: f64, out: f64| -> V2 {
        let c = art.centre(t);
        let q = r * art.r(a, t) + out;
        p2(at.x + c.x * r + q * cos(a), at.y + c.y * r + q * sin(a))
    };
    let s = Stem { art, on: &on, floors, h, z: 0.15, near: false, eaves };
    let n = limit(r * 2.6, 20.0, 40.0) as usize;
    let mut angles = Vec::new();
    for i in 0..n {
        angles.push(i as f64 / n as f64 * TAU);
    }
    for f in 0..floors {
        storey(m, &s, &angles, f);
        if f % 3 == 0 {
            m.el(Kind::Slab, "floor");
            let p: Vec<V2> = angles.iter().map(|a| on(*a, f as f64 / floors as f64, -0.1)).collect();
            m.cap(Mat::FloorStone, &p, 0.17 + f as f64 * h, true);
        }
    }
    let p: Vec<V2> = angles.iter().map(|a| on(*a, 1.0, 0.0)).collect();
    m.el(Kind::Roof, "roof");
    m.cap(Mat::Concrete, &p, 0.15 + floors as f64 * h, true);
    ribs(m, &s);
    collar(m, &s, r);
    top(m, &s, r * art.r(0.7, 1.0))
}

/// Curved beds, paths and trees around a tower.
fn grounds(m: &mut Model, r: f64, rng: &mut Rng) {
    m.el(Kind::Terrain, "paving");
    let turn = rng.range(0.0, TAU);
    let mut edge = Vec::new();
    for i in 0..72 {
        let a = i as f64 / 72.0 * TAU;
        let q = r + 13.0 + 3.5 * sin(5.0 * a + turn);
        edge.push(p2(q * cos(a), q * sin(a)));
    }
    m.cap(Mat::Paving, &edge, 0.0, true);
    for k in 0..5 {
        let a0 = turn + k as f64 / 5.0 * TAU;
        // A bed in the shape of a leaf that swings outwards.
        let mut g = Vec::new();
        for i in 0..13 {
            let u = i as f64 / 12.0;
            let a = a0 + 0.75 * u;
            let q = r + 16.0 + 20.0 * u;
            let w = 3.4 * sin(PI * u);
            g.push(vec![p3((q + w) * cos(a), (q + w) * sin(a), 0.03), p3(q * cos(a), q * sin(a), 0.03 + 0.5 * sin(PI * u)), p3((q - w) * cos(a), (q - w) * sin(a), 0.03)]);
        }
        m.el(Kind::Terrain, "planting");
        m.grid(Mat::Leaf, &g, false, 1);
        for i in 0..4 {
            let u = 0.2 + 0.2 * i as f64;
            let (a, q) = (a0 + 0.75 * u, r + 16.0 + 20.0 * u);
            m.tree(q * cos(a), q * sin(a), 0.3, rng.range(6.0, 10.0), if i % 3 == 1 { 1 } else { 0 }, rng);
        }
    }
}

/// A pavilion with a roof like a flower or a shell, laid out as a cafe with a
/// kitchen and toilets. `turn` is the way its front looks.
pub fn cafe(m: &mut Model, art: &Field, at: V2, r: f64, turn: f64, rng: &mut Rng) {
    let was = m.frame;
    m.place(at.x, at.y, 0.0, turn + PI / 2.0);
    m.storey = 0;
    m.stand_on(0.05);
    let l = &art.layers[0];
    let n = max(5.0, art.layers[art.layers.len() - 1].v[LOBES]);
    let pointed = l.v[POINT] > 0.6;
    let out = 1.42;
    // The roof at a share of the radius of the wall.
    let roof = |k: f64, a: f64| -> f64 {
        let u = min(k / out, 1.0);
        let fold = if pointed { size_of(cos(n * a * 0.5)) } else { 0.5 + 0.5 * cos(n * a) };
        3.35 + r * 0.42 * (1.0 - u * u) * if pointed { 1.0 + 0.8 * (1.0 - u) } else { 1.0 } + r * 0.17 * u * u * fold
    };
    m.el(Kind::Terrain, "terrace");
    m.drum(Mat::Paving, 0.0, 0.0, r * 1.75, -0.3, 0.02, 40);
    m.el(Kind::Slab, "floor");
    m.drum(Mat::FloorWood, 0.0, 0.0, r + 0.1, -0.2, 0.05, 40);
    let s = Shell::new(9, 56, true, &|u, v| {
        let (a, k) = (v * TAU, out * (1.0 - u) + 0.02);
        let fold = if pointed { size_of(cos(n * a * 0.5)) } else { 0.5 + 0.5 * cos(n * a) };
        let k = k * (1.0 - 0.13 * (1.0 - fold) * (1.0 - u));
        p3(r * k * cos(a), r * k * sin(a), roof(k, a))
    });
    m.el(Kind::Roof, "roof shell");
    s.sheet(m, l.mats[0], 0.12);
    s.lining(m, Mat::Timber, 0.12, 0, 56);
    m.el(Kind::Beam, "roof ribs");
    for j in 0..(n as usize * 2) {
        s.rib(m, l.mats[1], j * 56 / (n as usize * 2), 0, 1, 0.2, 0.5, &all);
    }
    // Glass between posts, open at the ways in.
    let doors = [-PI / 2.0, 0.0, PI];
    let posts = 28;
    for i in 0..posts {
        let (a, b) = (i as f64 / posts as f64 * TAU - PI / posts as f64, (i + 1) as f64 / posts as f64 * TAU - PI / posts as f64);
        let mid = (a + b) / 2.0;
        let p = |a: f64, z: f64| p3(r * cos(a), r * sin(a), z);
        m.el(Kind::Column, "post");
        m.limb(l.mats[1], p(a, 0.05), p(a, roof(1.0, a)), 0.07, 0.07, 5);
        let open = doors.iter().any(|d| size_of(moves::wrap(mid - d)) < 0.12);
        m.el(Kind::CurtainWall, "glass");
        let from = if open { 2.4 } else { 0.05 };
        m.quad(Mat::Glass, p(a, from), p(b, from), p(b, roof(1.0, b)), p(a, roof(1.0, a)));
    }
    for d in doors.iter() {
        portal(m, l.mats[2], p2(r * 1.02 * cos(*d), r * 1.02 * sin(*d)), p2(cos(*d), sin(*d)), 2.6, 3.0, pointed);
    }
    // One large room, and a kitchen and toilets behind it.
    let (x, y0, y1) = (r * 0.72, -r * 0.66, r * 0.34);
    let back = r * 0.86;
    let hall = m.space("cafe", -x, y0, x, y1, 3.3, 1.39, false);
    let half = r * 0.44;
    let kitchen = m.space("kitchen", 0.08, y1 + 0.12, half, back, 2.7, 18.58, false);
    let wc = m.space("toilets", -half, y1 + 0.12, -0.08, back, 2.7, 0.0, false);
    let z = 0.05;
    m.wall(Kind::Partition, Mat::Partition, p2(-half, y1), p2(half, y1), z, 2.8, 0.12, &[crate::kit::door(half - 1.7, 1.0, 2.1), crate::kit::door(half + 1.6, 1.0, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(half, y1), p2(half, back), z, 2.8, 0.12, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(half, back), p2(-half, back), z, 2.8, 0.12, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(-half, back), p2(-half, y1), z, 2.8, 0.12, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, y1), p2(0.0, back), z, 2.8, 0.12, &[]);
    m.el(Kind::Slab, "ceiling of the back rooms");
    m.cube(Mat::Ceiling, -half - 0.06, y1 - 0.06, z + 2.8, half + 0.06, back + 0.06, z + 2.92);
    planned::way(m, hall, kitchen, 1.6, y1, 1.0);
    planned::way(m, hall, wc, -1.7, y1, 1.0);
    planned::way(m, hall, OUTSIDE, 0.0, -r, 1.8);
    planned::way(m, hall, OUTSIDE, r, 0.0, 1.2);
    planned::way(m, hall, OUTSIDE, -r, 0.0, 1.2);
    m.counter(0.5, back - 0.75, z, half - 0.8);
    m.bath(-half + 0.4, back - 0.9, z);
    // The bar in front of the kitchen, and round tables in rings.
    m.el(Kind::Furniture, "bar");
    m.cube(l.mats[1], 2.3, y1 - 1.5, z, half + 1.4, y1 - 0.9, z + 1.05);
    m.cube(Mat::Marble, 2.25, y1 - 1.56, z + 1.05, half + 1.45, y1 - 0.84, z + 1.1);
    m.cube(Mat::Chrome, half, y1 - 1.4, z + 1.1, half + 0.8, y1 - 0.95, z + 1.6);
    let mut spots: Vec<(V2, bool)> = Vec::new();
    for (k, q) in [(6usize, 0.36), (11, 0.72)] {
        for i in 0..k {
            let a = -PI + (i as f64 + 0.5) / k as f64 * PI;
            // Ways to the doors stay free.
            if doors.iter().any(|d| size_of(moves::wrap(a - d)) < 1.1 / (r * q)) {
                continue;
            }
            spots.push((p2(r * q * cos(a), r * q * sin(a)), true));
        }
    }
    for i in 0..9 {
        let a = -PI / 2.0 + (i as f64 - 4.0) * 0.34;
        if i != 4 {
            spots.push((p2(r * 1.42 * cos(a), r * 1.42 * sin(a)), false));
        }
    }
    for (p, inside) in spots.iter() {
        m.el(Kind::Furniture, "cafe table");
        m.lathe(l.mats[2], p.x, p.y, &[(0.24, z), (0.05, z + 0.06), (0.05, z + 0.7), (0.38, z + 0.72), (0.38, z + 0.75), (0.0, z + 0.75)], 12, 0.0, TAU, 0);
        for c in 0..3 {
            let a = c as f64 / 3.0 * TAU + p.x;
            let (cx, cy) = (p.x + 0.68 * cos(a), p.y + 0.68 * sin(a));
            m.lathe(l.mats[1], cx, cy, &[(0.17, z), (0.04, z + 0.05), (0.04, z + 0.42), (0.21, z + 0.45), (0.0, z + 0.47)], 8, 0.0, TAU, 0);
        }
        if *inside {
            let top = roof(root(p.x * p.x + p.y * p.y) / r, angle(p.y, p.x));
            m.el(Kind::Furniture, "lamp");
            cable(m, Mat::DarkMetal, p3(p.x, p.y, top - 0.1), p3(p.x, p.y, 2.35), 0.012);
            m.lathe(Mat::Lamp, p.x, p.y, &[(0.02, 2.4), (0.17, 2.2), (0.13, 2.05), (0.0, 2.02)], 10, 0.0, TAU, 1);
        }
    }
    let _ = rng;
    m.frame = was;
}

/// A point beside a line, at a share of its length.
fn spot(s: &Spine, u: f64, x: f64, z: f64) -> V3 {
    s.point(u * s.long(), x, z)
}

/// A piece of a building that was placed in the town, and its reach.
struct Plot {
    at: V2,
    r: f64,
    high: f64,
}

/// A town grown from the rules of art: lanes that swirl out of a domed
/// garden, a railway on arches, cafes, houses and tall towers.
pub fn town(m: &mut Model, parts: &str, way: &str, wide: f64, floors: usize, rng: &mut Rng) -> f64 {
    let land = wide / 2.0;
    let words = if parts.trim().is_empty() { "rose-window*1.4,circuit*1.2,whiplash,coral".to_string() } else { parts.to_string() };
    let list: Vec<String> = words.split(',').map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).take(6).collect();
    let (whole, verdicts) = read(&words, if way.is_empty() { "together" } else { way }, rng);
    m.fact("Merged from", whole.layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>().join(" + "));
    m.merged = verdicts;
    // Every building merges one or two of the books in a way of its own.
    let pick = |rng: &mut Rng, one: bool| -> Field {
        let i = rng.below(list.len());
        let text = if one || list.len() < 2 { list[i].clone() } else { format!("{},{}", list[i], list[(i + 1 + rng.below(list.len() - 1)) % list.len()]) };
        let w = if way.is_empty() { WAYS[rng.below(7)].0.to_string() } else { way.to_string() };
        read(&text, &w, rng).0
    };
    m.ground(land * 1.5, Mat::Grass);
    m.place(0.0, 0.0, 0.0, 0.0);
    let swirl = rng.range(0.75, 1.15) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let arms = 6;
    let a0 = rng.range(0.0, TAU);
    let ring = |k: usize, a: f64| -> f64 { [40.0, 0.5 * land + 12.0, land * 0.93][k] * (1.0 + 0.035 * sin(3.0 * a + a0) + 0.02 * sin(5.0 * a - a0)) };
    let arm = |k: usize, r: f64| -> f64 { a0 + k as f64 / arms as f64 * TAU + swirl * (r / 30.0 - 1.0) / (0.6 + r / 60.0) * 0.9 };
    let polar = |a: f64, r: f64| p2(r * cos(a), r * sin(a));
    // Streets: ribbons of paving with a stone edge.
    let ribbon = |m: &mut Model, line: &Vec<V2>, w: f64, mat: Mat, z: f64| {
        let mut g = Vec::new();
        for i in 0..line.len() {
            let (p, q) = (line[if i > 0 { i - 1 } else { 0 }], line[if i + 1 < line.len() { i + 1 } else { i }]);
            let l = max(dist2(p, q), 1e-6);
            let n = p2((q.y - p.y) / l * w, -(q.x - p.x) / l * w);
            g.push(vec![p3(line[i].x + n.x, line[i].y + n.y, z), p3(line[i].x - n.x, line[i].y - n.y, z)]);
        }
        m.grid(mat, &g, false, 1);
    };
    let mut lanes: Vec<Vec<V2>> = Vec::new();
    for k in 0..arms {
        lanes.push((0..41).map(|i| { let r = lerp(30.0, land * 1.02, i as f64 / 40.0); polar(arm(k, r), r) }).collect());
    }
    for k in 0..3 {
        lanes.push((0..121).map(|i| { let a = i as f64 / 120.0 * TAU; polar(a, ring(k, a)) }).collect());
    }
    m.el(Kind::Road, "lane");
    for (i, l) in lanes.iter().enumerate() {
        // One arm is water, with the ring streets crossing over it.
        if i == 2 {
            ribbon(m, l, 5.4, Mat::Limestone, 0.1);
            ribbon(m, l, 4.6, Mat::Water, 0.16);
        } else {
            ribbon(m, l, 3.3, Mat::Paving, 0.04);
        }
    }
    m.el(Kind::Terrain, "square");
    let edge: Vec<V2> = (0..90).map(|i| { let a = i as f64 / 90.0 * TAU; polar(a, 37.0 + 2.0 * sin(3.0 * a + a0)) }).collect();
    m.cap(Mat::Paving, &edge, 0.04, true);
    // Kerbs of pale stone, open where lanes meet.
    m.el(Kind::Road, "kerb");
    for (k, l) in lanes.iter().enumerate() {
        for i in 0..l.len() - 1 {
            let d = max(dist2(l[i], l[i + 1]), 1e-6);
            let n = p2((l[i + 1].y - l[i].y) / d, -(l[i + 1].x - l[i].x) / d);
            for e in [-1.0, 1.0] {
                let w = e * if k == 2 { 5.4 } else { 3.4 };
                let (a, b) = (p2(l[i].x + n.x * w, l[i].y + n.y * w), p2(l[i + 1].x + n.x * w, l[i + 1].y + n.y * w));
                let c = p2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                if root(c.x * c.x + c.y * c.y) < 41.0 || lanes.iter().enumerate().any(|(o, x)| o != k && x.iter().any(|q| dist2(*q, c) < d * 0.5 + 4.2)) {
                    continue;
                }
                m.bar(Mat::Limestone, p3(a.x, a.y, 0.08), p3(b.x, b.y, 0.08), 0.35, 0.22);
            }
        }
    }

    // The railway: nearly straight at the station, and curved beyond it.
    let away = land * 0.62;
    let bend = land * rng.range(0.3, 0.5) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let turn = rng.range(0.0, TAU);
    let rail = |u: f64| -> V2 {
        let (x, y) = (u * land * 1.32, -away + bend * u * size_of(u));
        p2(x * cos(turn) - y * sin(turn), x * sin(turn) + y * cos(turn))
    };
    let dark = whole.layers[0].mats;
    let deck = 9.0;
    let line = Spine::path(110, &|u| { let p = rail(u * 2.0 - 1.0); p3(p.x, p.y, deck) });
    m.el(Kind::Bridge, "viaduct");
    sweep(m, dark[0], &line, &|_| slab(-4.6, -1.0, 4.6, 0.0), 0);
    for x in [-4.6, 4.4] {
        sweep(m, dark[1], &line, &|_| slab(x, 0.0, x + 0.2, 1.05), 0);
    }
    for x in [-2.9, -1.46, 1.46, 2.9] {
        sweep(m, Mat::Steel, &line, &|_| slab(x - 0.04, 0.0, x + 0.04, 0.16), 0);
    }
    let spans = (line.long() / 17.0) as usize;
    for i in 0..spans {
        let (s0, s1) = (i as f64 / spans as f64, (i + 1) as f64 / spans as f64);
        for x in [-3.7, 3.7] {
            let mut pts = Vec::new();
            for q in 0..11 {
                let u = q as f64 / 10.0;
                let v = size_of(2.0 * u - 1.0);
                pts.push(spot(&line, lerp(s0, s1, u), x, -9.0 + 7.8 * root(max(0.0, 1.0 - v * v * 0.98)) * (1.0 - 0.08 * v)));
            }
            pipe(m, dark[1], &pts, &|u| 0.38 + 0.4 * (2.0 * u - 1.0) * (2.0 * u - 1.0), 6);
        }
    }
    // A train on each track.
    for (x, c) in [(-2.18, 0.61), (2.18, 0.3)] {
        for car in 0..4 {
            let s0 = c + car as f64 * 20.6 / line.long();
            let s1 = s0 + 19.8 / line.long();
            let part = Spine::path(6, &|u| spot(&line, lerp(s0, s1, u), x, 0.0));
            m.el(Kind::Furniture, "train");
            let body = |k: f64, lo: f64, hi: f64| -> Vec<(f64, f64)> { vec![(-1.35 * k, lo), (1.35 * k, lo), (1.42 * k, (lo + hi) / 2.0), (1.1 * k, hi), (-1.1 * k, hi), (-1.42 * k, (lo + hi) / 2.0)] };
            sweep(m, Mat::Whitewash, &part, &|_| body(1.0, 0.5, 3.8), 0);
            sweep(m, Mat::Glazing, &part, &|_| body(1.035, 1.75, 2.85), 0);
            for e in [0.0, 1.0] {
                let (a, b) = (spot(&part, e, -1.3, 0.6), spot(&part, e, 1.3, 0.6));
                m.quad(dark[2], a, b, spot(&part, e, 1.05, 3.7), spot(&part, e, -1.05, 3.7));
                m.quad(dark[2], b, a, spot(&part, e, -1.05, 3.7), spot(&part, e, 1.05, 3.7));
            }
        }
    }
    // The station: platforms beside the tracks under a pointed glass shell.
    let half = 38.0 / line.long();
    let (s0, s1) = (0.5 - half, 0.5 + half);
    let stop = Spine::path(24, &|u| spot(&line, lerp(s0, s1, u), 0.0, 0.0));
    m.el(Kind::Slab, "platform");
    for x in [-9.4, 4.7] {
        sweep(m, dark[0], &stop, &|_| slab(x, -0.8, x + 4.7, 1.0), 0);
        sweep(m, Mat::FloorStone, &stop, &|_| slab(x + 0.05, 1.0, x + 4.65, 1.03), 0);
    }
    let hall = Shell::new(20, 18, false, &|u, v| {
        let x = 1.0 - 2.0 * v;
        let k = 0.78 + 0.22 * sin(PI * u);
        let high = 13.5 * k * (1.0 + 0.1 * cos(u * TAU * 5.0));
        // Two arcs that meet in a point.
        let up = root(max(0.0, 1.0 - size_of(x) * size_of(x))) * 0.72 + (1.0 - size_of(x)) * 0.28;
        spot(&stop, u, -x * 10.4 * k, 1.0 + high * up)
    });
    skin(m, &hall, 2, &Look { frame: dark[1], metal: dark[2], glass: Mat::Glass, deep: 0.5, seed: whole.seed }, &all);
    for u in [0.0, 1.0] {
        m.el(Kind::Beam, "gable");
        let pts: Vec<V3> = (0..19).map(|j| hall.on(u, j as f64 / 18.0, 0.1)).collect();
        pipe(m, dark[2], &pts, &|_| 0.42, 6);
    }
    m.el(Kind::Column, "station leg");
    for i in 0..7 {
        let u = i as f64 / 6.0;
        for x in [-9.0, 9.0] {
            let (a, b) = (spot(&stop, u, x, -0.8), spot(&stop, u, x * 0.92, -9.0));
            m.limb(dark[1], b, a, 0.75, 0.4, 6);
        }
    }
    // Stairs in three flights and a lift, down from each platform.
    for (e, side) in [(0.2, -1.0), (0.8, 1.0)] {
        let p = spot(&stop, e, side * 9.4, 0.0);
        let q = spot(&stop, e, side * 10.4, 0.0);
        let was = m.frame;
        m.place(p.x, p.y, 0.0, angle(q.y - p.y, q.x - p.x) - PI / 2.0);
        m.el(Kind::Stair, "station stair");
        // Seen from its foot: the last step meets the platform at y 0.
        let n = 57;
        let r = (deck + 1.03) / n as f64;
        let mut y = 0.0;
        let mut z = deck + 1.03;
        for flight in 0..3 {
            for _ in 0..19 {
                m.cube(Mat::Granite, -1.4, y, z - r - 0.1, 1.4, y + 0.29, z - r);
                y += 0.28;
                z -= r;
            }
            let from = y - 19.0 * 0.28;
            for x in [-1.45, 1.45] {
                m.bar(dark[1], p3(x, from, z + 19.0 * r), p3(x, y, z), 0.1, 0.4);
                m.bar(dark[2], p3(x, from, z + 19.0 * r + 1.0), p3(x, y, z + 1.0), 0.06, 0.06);
            }
            if flight < 2 {
                m.cube(Mat::Granite, -1.5, y, z - 0.2, 1.5, y + 1.5, z);
                m.limb(dark[1], p3(0.0, y + 0.75, 0.0), p3(0.0, y + 0.75, z - 0.2), 0.35, 0.25, 6);
                y += 1.5;
            }
        }
        m.el(Kind::Elevator, "station lift");
        m.cube(Mat::Glass, 3.0, 0.0, 0.0, 5.4, 2.2, deck + 4.6);
        m.cube(dark[2], 3.2, 0.2, 0.1, 5.2, 2.0, 2.4);
        m.cube(dark[1], 2.9, -0.1, deck + 4.6, 5.5, 2.3, deck + 4.8);
        m.frame = was;
    }

    // Where things may stand.
    let track: Vec<V2> = (0..90).map(|i| rail(i as f64 / 89.0 * 2.0 - 1.0)).collect();
    let mut plots: Vec<Plot> = vec![Plot { at: p2(0.0, 0.0), r: 27.0, high: 0.0 }];
    // The stairs and the lifts of the station keep their ground.
    for (e, side) in [(0.2, -1.0), (0.8, 1.0)] {
        for d in [14.0, 24.0] {
            let p = spot(&stop, e, side * d, 0.0);
            plots.push(Plot { at: p2(p.x, p.y), r: 6.0, high: 0.0 });
        }
    }
    let free = |p: V2, r: f64, plots: &Vec<Plot>, gap: f64| -> bool {
        root(p.x * p.x + p.y * p.y) + r < land * 1.06
            && !lanes.iter().any(|l| l.iter().any(|q| dist2(*q, p) < r + 5.4))
            && !track.iter().any(|q| dist2(*q, p) < r + 12.0)
            && !plots.iter().any(|q| dist2(q.at, p) < r + q.r + gap)
    };
    let mut high = 0.0;
    // The one tower with every room, then what stands around it.
    let mut main = p2(land * 0.75, 0.0);
    let mut best = 1.0e9;
    for i in 0..900 {
        let r = land * (0.3 + 0.55 * root(i as f64 / 900.0));
        let p = polar(i as f64 * 2.399963, r);
        let d = size_of(r - land * 0.68);
        if d < best && free(p, 24.0, &plots, 4.0) {
            best = d;
            main = p;
        }
    }
    if best < 1.0e8 {
        let art = pick(rng, false);
        m.place(main.x, main.y, 0.0, angle(-main.y, -main.x));
        let (t, _) = planned_tower(m, art, 34.0, floors, rng);
        m.place(0.0, 0.0, 0.0, 0.0);
        high = max(high, t);
        plots.push(Plot { at: main, r: 24.0, high: t });
    }
    m.storey = 0;
    // Cafes first, for they want the lanes.
    let mut cafes = 0;
    for i in 0..500 {
        if cafes >= 7 {
            break;
        }
        let r = 52.0 + (land - 62.0) * root(i as f64 / 500.0);
        let p = polar(i as f64 * 2.399963 + a0, r);
        let size = rng.range(8.6, 10.6);
        let mut near = 1.0e9;
        let mut door = p2(0.0, 0.0);
        for l in lanes.iter() {
            for q in l.iter() {
                if dist2(*q, p) < near {
                    near = dist2(*q, p);
                    door = *q;
                }
            }
        }
        if near < size * 1.75 + 14.0 && free(p, size * 1.7, &plots, 1.0) {
            let art = pick(rng, true);
            cafe(m, &art, p, size, angle(door.y - p.y, door.x - p.x), rng);
            plots.push(Plot { at: p, r: size * 1.75, high: 8.0 });
            cafes += 1;
        }
    }
    // Then towers, middle houses and small ones, each where it still fits.
    let (mut towers, mut houses) = (0, 0);
    for (class, count, tries) in [(0usize, 9usize, 700usize), (1, 26, 1100), (2, 60, 2200)] {
        let mut n = 0;
        for i in 0..tries {
            if n >= count {
                break;
            }
            let r = 46.0 + (land - 50.0) * root((i as f64 + 0.5) / tries as f64);
            let p = polar(i as f64 * 2.399963 + a0 * (class + 1) as f64, r);
            let size = [rng.range(12.5, 17.0), rng.range(8.5, 11.5), rng.range(5.6, 7.6)][class];
            if !free(p, size * 1.18, &plots, [7.0, 4.0, 2.2][class]) {
                continue;
            }
            let far = r / land;
            let fl = match class {
                0 => (floors as f64 * rng.range(0.55, 1.1)) as usize,
                1 => (floors as f64 * rng.range(0.16, 0.36) * (1.2 - 0.4 * far)) as usize + 3,
                _ => 3 + rng.below(4),
            };
            let art = pick(rng, class == 2);
            let mut t = 0.0;
            if class == 2 {
                // A house is two or three stems that have grown together.
                let mut art = art;
                for l in art.layers.iter_mut() {
                    l.v[BLOOM] = 0.0;
                    l.v[POINT] = max(l.v[POINT], 0.45);
                    l.v[RIPPLE] = min(l.v[RIPPLE], 0.5);
                    l.v[GLASS] = min(l.v[GLASS], 0.52);
                    l.v[ROOT] = 0.0;
                    l.v[RIBS] = min(l.v[RIBS], 12.0);
                }
                let stems = 2 + rng.below(2);
                let a = rng.range(0.0, TAU);
                for q in 0..stems {
                    let a = a + q as f64 / stems as f64 * TAU;
                    let at = p2(p.x + size * 0.46 * cos(a), p.y + size * 0.46 * sin(a));
                    body(m, &art, at, size * [0.68, 0.58, 0.5][q], fl + 2 - q, 3.3, 0.55);
                }
            } else {
                t = body(m, &art, p, size, fl, 3.7, if class == 1 && rng.chance(0.4) { 0.8 } else { 0.0 });
            }
            // A bed of leaves around the foot, open at three places.
            m.el(Kind::Terrain, "planting");
            for q in 0..3 {
                let a0 = q as f64 / 3.0 * TAU + p.x;
                let g: Vec<Vec<V3>> = (0..9).map(|i| {
                    let u = i as f64 / 8.0;
                    let a = a0 + 1.6 * u;
                    let w = 0.9 * sin(PI * limit(u, 0.04, 0.96));
                    let r = size * 1.24;
                    let at = |r: f64, z: f64| p3(p.x + r * cos(a), p.y + r * sin(a), z);
                    vec![at(r + w, 0.02), at(r + w * 0.4, 0.75), at(r - w * 0.4, 0.75), at(r - w, 0.02)]
                }).collect();
                m.grid(Mat::Leaf, &g, false, 1);
            }
            high = max(high, t);
            plots.push(Plot { at: p, r: size * 1.18, high: 3.7 * fl as f64 });
            n += 1;
        }
        if class == 0 { towers = n } else { houses += n }
    }
    // Bridges in the air between towers that stand close.
    let mut bridges = 0;
    for i in 0..plots.len() {
        for j in i + 1..plots.len() {
            let (p, q) = (&plots[i], &plots[j]);
            let d = dist2(p.at, q.at);
            let low = min(p.high, q.high);
            if low < 60.0 || d > 78.0 || bridges > 5 {
                continue;
            }
            let z = low * rng.range(0.4, 0.62);
            let mut pts = Vec::new();
            for k in 0..15 {
                let u = k as f64 / 14.0;
                let side = 5.0 * sin(PI * u);
                let (nx, ny) = ((q.at.y - p.at.y) / d, -(q.at.x - p.at.x) / d);
                pts.push(p3(lerp(p.at.x, q.at.x, u) + nx * side, lerp(p.at.y, q.at.y, u) + ny * side, z));
            }
            m.el(Kind::Bridge, "sky bridge");
            pipe(m, Mat::Glass, &pts, &|_| 2.1, 12);
            let floor = Spine::new(pts.clone(), &|_| p3(0.0, 0.0, 1.0));
            sweep(m, dark[1], &floor, &|_| slab(-1.6, -1.5, 1.6, -1.25), 0);
            for k in 0..29 {
                let (o, side, up, _) = floor.frame(k as f64 / 28.0 * floor.long());
                let mut hoop = Vec::new();
                for a in 0..13 {
                    let a = a as f64 / 12.0 * TAU;
                    hoop.push(add(o, add(mul(side, 2.2 * cos(a)), mul(up, 2.2 * sin(a)))));
                }
                pipe(m, dark[2], &hoop, &|_| 0.12, 4);
            }
            bridges += 1;
        }
    }

    // The garden under glass in the middle.
    let art = pick(rng, false);
    let shell = Shell::new(16, 60, true, &|u, v| {
        let p = polar(v * TAU, 24.0 * (0.94 + 0.06 * art.r(v * TAU, 0.0)));
        let k = root(max(0.0, 1.0 - u * u)) * 0.8 + (1.0 - u) * 0.2;
        p3(p.x * k, p.y * k, 0.1 + 25.0 * u)
    });
    // The ways in, on four sides, stay open.
    let gate = |i: usize, j: usize| !(i < 3 && (j + 2) % 15 < 3);
    skin(m, &shell, 2, &Look { frame: dark[1], metal: dark[2], glass: Mat::Glass, deep: 0.55, seed: art.seed }, &gate);
    for q in 0..4 {
        let a = (q as f64 * 15.0) / 60.0 * TAU;
        portal(m, dark[2], polar(a, 24.4), p2(cos(a), sin(a)), 7.0, 5.6, true);
    }
    m.el(Kind::Ornament, "dome finial");
    m.lathe(dark[2], 0.0, 0.0, &[(1.6, 24.4), (1.1, 26.6), (0.3, 27.4), (0.3, 30.0), (0.8, 30.6), (0.0, 36.0)], 10, 0.0, TAU, 1);
    let art = pick(rng, true);
    cafe(m, &art, p2(0.0, 0.0), 8.8, a0, rng);
    for i in 0..16 {
        let a = (i as f64 + 0.5) / 16.0 * TAU;
        let p = polar(a, 19.0);
        m.tree(p.x, p.y, 0.0, rng.range(5.0, 9.0), if i % 4 == 1 { 2 } else { 0 }, rng);
    }
    // Lamps and trees along the lanes.
    let mut trees = 0;
    for (k, l) in lanes.iter().enumerate() {
        for i in 1..l.len() - 1 {
            let (p, q) = (l[i - 1], l[i + 1]);
            let d = max(dist2(p, q), 1e-6);
            let n = p2((q.y - p.y) / d, -(q.x - p.x) / d);
            let e = if i % 2 == 0 { 1.0 } else { -1.0 };
            let gap = if k == 2 { 6.6 } else { 4.6 };
            let at = p2(l[i].x + n.x * e * gap, l[i].y + n.y * e * gap);
            let clear = !plots.iter().any(|w| dist2(w.at, at) < w.r + 1.5) && !track.iter().any(|w| dist2(*w, at) < 8.0)
                && !lanes.iter().enumerate().any(|(o, l)| o != k && l.iter().any(|w| dist2(*w, at) < if o == 2 { 6.2 } else { 4.4 }));
            if !clear {
                continue;
            }
            if i % 3 == 0 && trees < 150 {
                m.tree(at.x, at.y, 0.0, rng.range(5.5, 9.0), 0, rng);
                trees += 1;
            } else if i % 3 == 1 {
                // A lamp like a stem that bows over the lane.
                m.el(Kind::Furniture, "street lamp");
                let pts: Vec<V3> = (0..8).map(|c| { let u = c as f64 / 7.0; p3(at.x - n.x * e * 2.2 * u * u * u, at.y - n.y * e * 2.2 * u * u * u, 5.6 * sin(PI * 0.62 * u)) }).collect();
                pipe(m, dark[1], &pts, &|u| lerp(0.12, 0.05, u), 5);
                let end = pts[7];
                m.lathe(Mat::Lamp, end.x, end.y, &[(0.05, end.z), (0.3, end.z - 0.2), (0.22, end.z - 0.5), (0.0, end.z - 0.6)], 8, 0.0, TAU, 1);
            }
        }
    }
    // Woods around the town.
    for i in 0..90 {
        let a = i as f64 * 2.399963;
        let p = polar(a, land * rng.range(1.1, 1.42));
        if !track.iter().any(|w| dist2(*w, p) < 10.0) {
            m.tree(p.x, p.y, 0.0, rng.range(7.0, 13.0), if i % 5 == 0 { 1 } else { 0 }, rng);
        }
    }
    // Small bridges where the ring streets cross the water.
    for k in 0..3 {
        let mut r = [40.0, 0.5 * land + 12.0, land * 0.93][k];
        for _ in 0..12 {
            r = ring(k, arm(2, r));
        }
        let a = arm(2, r);
        let c = polar(a, r);
        let (p, q) = (polar(a - 0.01, ring(k, a - 0.01)), polar(a + 0.01, ring(k, a + 0.01)));
        let d = max(dist2(p, q), 1e-6);
        let to = p2((q.x - p.x) / d, (q.y - p.y) / d);
        let path = Spine::path(16, &|u| { let s = (u - 0.5) * 34.0; p3(c.x + to.x * s, c.y + to.y * s, 0.08 + 0.7 * smooth(1.0 - size_of(u - 0.5) * 2.0)) });
        m.el(Kind::Bridge, "foot bridge");
        sweep(m, dark[0], &path, &|_| slab(-3.2, -0.06, 3.2, 0.0), 0);
        for x in [-3.1, 3.1] {
            let pts: Vec<V3> = (0..17).map(|i| spot(&path, i as f64 / 16.0, x, 1.0)).collect();
            pipe(m, dark[2], &pts, &|_| 0.05, 5);
            for i in 0..17 {
                cable(m, dark[1], spot(&path, i as f64 / 16.0, x, 0.0), spot(&path, i as f64 / 16.0, x, 1.0), 0.03);
            }
        }
    }
    m.fact("Town", format!("{} towers, {} houses, {} cafes, {} sky bridges, a railway station", towers + 1, houses, cafes + 1, bridges));
    m.fact("Room plans", format!("The tallest planned tower and {} cafes have every room; the other {} buildings have skins and floors", cafes + 1, towers + houses));
    m.focus = Some([-land * 0.7, -land * 0.7, 0.0, land * 0.7, land * 0.7, high]);
    high
}
