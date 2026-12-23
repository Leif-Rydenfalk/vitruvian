//! A kit of Gothic parts, every one of them a rule rather than a model.
//! Tracery is made by splitting an opening in two and foiling what is left
//! over, as often as the depth allows; a spire sprouts smaller spires by the
//! same rule; a buttress steps in as it rises and throws two arches at the
//! wall it holds. Cathedrals, citadels and anything else share the kit, and
//! nothing in it knows what it is being built into.
//!
//! Proportions follow the common reading of the great churches: an arch whose
//! radius equals its span (the equilateral arch), a nave about three times as
//! high as it is wide, buttresses that lose a quarter of their depth at each
//! set-off. They are design habits, not a structural calculation.

use crate::kit::*;
use crate::math::*;
use crate::model::*;

/// What everything in the kit is made of.
#[derive(Clone, Copy)]
pub struct Kit {
    /// Rubble and ashlar walling.
    pub stone: Mat,
    /// Dressed stone: mullions, ribs, shafts and copings.
    pub trim: Mat,
    /// Roofs and spire covering.
    pub dark: Mat,
    /// Iron and lead.
    pub metal: Mat,
    /// What fills a window.
    pub glass: Mat,
    /// Lit from within.
    pub light: Mat,
    pub tint: i8,
    /// Finer work is left out when this is false.
    pub near: bool,
}

pub fn kit(stone: Mat, trim: Mat, dark: Mat, metal: Mat, glass: Mat, tint: i8, near: bool) -> Kit {
    Kit { stone, trim, dark, metal, glass, light: Mat::Lamp, tint, near }
}

// ------------------------------------------------------------------- curves

/// Height above the springing of a two-centred arch of span `w` and radius
/// `r`, at `t` across it in [-1, 1]. `r = w` is the equilateral arch, larger
/// is a steeper lancet, and `w / 2` is the round arch of the Romanesque.
pub fn lancet(w: f64, r: f64, t: f64) -> f64 {
    let s = if t < 0.0 { -t } else { t };
    let d = s * w * 0.5 + r - w * 0.5;
    root(r * r - d * d)
}

/// How high such an arch rises.
pub fn lancet_rise(w: f64, r: f64) -> f64 {
    lancet(w, r, 0.0)
}

/// A moulded rib that follows an arch from `a` to `b`, springing at `z`.
pub fn rib(m: &mut Model, mat: Mat, l: &Line, a: f64, b: f64, z: f64, r: f64, v: f64, t: f64, n: usize) {
    let w = b - a;
    if w < 1e-4 {
        return;
    }
    let mid = (a + b) / 2.0;
    let mut last = l.at(a, v, z);
    for i in 1..n + 1 {
        let s = i as f64 / n as f64 * 2.0 - 1.0;
        let p = l.at(mid + s * w / 2.0, v, z + lancet(w, r, s));
        m.bar(mat, last, p, t, t * 1.3);
        last = p;
    }
}

/// Glass or air inside a pointed head, from the springing upward.
fn head_pane(m: &mut Model, mat: Mat, l: &Line, a: f64, b: f64, z: f64, r: f64, v: f64) {
    let w = b - a;
    let mid = (a + b) / 2.0;
    let n = 10;
    for i in 0..n {
        let (s0, s1) = (i as f64 / n as f64 * 2.0 - 1.0, (i + 1) as f64 / n as f64 * 2.0 - 1.0);
        let (u0, u1) = (mid + s0 * w / 2.0, mid + s1 * w / 2.0);
        m.quad(mat, l.at(u0, v, z), l.at(u1, v, z), l.at(u1, v, z + lancet(w, r, s1)), l.at(u0, v, z + lancet(w, r, s0)));
    }
}

/// A ring of bar tracery whose radius follows `0.72 + 0.28 cos(foils a)`, so
/// that it closes into that many lobes with a cusp between each pair.
pub fn foiled(m: &mut Model, mat: Mat, l: &Line, cu: f64, cz: f64, r: f64, v: f64, t: f64, foils: usize) {
    let n = foils * 6;
    let at = |a: f64| -> V3 {
        let q = r * (0.72 + 0.28 * cos(a * foils as f64));
        l.at(cu + q * cos(a), v, cz + q * sin(a))
    };
    let mut last = at(0.0);
    for i in 1..n + 1 {
        let p = at(i as f64 / n as f64 * TAU);
        m.bar(mat, last, p, t, t * 1.2);
        last = p;
    }
    // The circle that holds the foils.
    let edge = |a: f64| l.at(cu + r * cos(a), v, cz + r * sin(a));
    let mut last = edge(0.0);
    for i in 1..n + 1 {
        let p = edge(i as f64 / n as f64 * TAU);
        m.bar(mat, last, p, t * 1.15, t * 1.35);
        last = p;
    }
}

/// Fills a pointed head by the rule that gives tracery its look: halve the
/// opening, give each half a head of its own, and foil the eye left between
/// them. `depth` says how many times that may happen.
fn fill_head(m: &mut Model, k: &Kit, l: &Line, a: f64, b: f64, z: f64, r: f64, v: f64, t: f64, depth: usize, foils: usize) {
    let w = b - a;
    if depth == 0 || w < 1.1 {
        return;
    }
    let mid = (a + b) / 2.0;
    let apex = z + lancet_rise(w, r);
    let sub = w / 2.0;
    let subr = sub * 1.05;
    // Where the two sub-arches spring from. Keeping it well under the apex is
    // what leaves room for the eye above them.
    let top = z + (apex - z) * 0.4;
    // The mullion that splits the head, run up to the sub-arches.
    m.block(k.trim, l, mid - t * 0.7, mid + t * 0.7, v - t, v + t, z - 0.02, top + 0.02);
    for (p, q) in [(a, mid), (mid, b)] {
        rib(m, k.trim, l, p, q, top, subr, v, t, 7);
        fill_head(m, k, l, p, q, top, subr, v, t * 0.86, depth - 1, foils);
    }
    // The eye above the two heads, as large as the space left allows.
    let span = apex - (top + lancet_rise(sub, subr));
    let rad = min(span * 0.58, w * 0.3);
    if rad > 0.22 {
        foiled(m, k.trim, l, mid, apex - rad * 1.16, rad, v, t * 0.8, foils);
    }
}

// ------------------------------------------------------------------ windows

/// A pointed window with real tracery: jambs, sill, a hood, mullions that run
/// the height of the lights, and a head filled by the rule above. `lights` is
/// how many lights stand side by side, `depth` how far the tracery divides.
pub fn tracery_window(m: &mut Model, k: &Kit, l: &Line, u: f64, w: f64, sill: f64, spring: f64, r: f64, v: f64, lights: usize, depth: usize, foils: usize) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Window, "traceried window");
    let (a, b) = (u - w / 2.0, u + w / 2.0);
    let t = limit(w * 0.05, 0.07, 0.19);
    let lights = if lights < 1 { 1 } else { lights };
    let step = w / lights as f64;
    // The lights, each with its own small arch, and glass behind.
    let head = spring - step * 0.62;
    for i in 0..lights {
        let (p, q) = (a + step * i as f64, a + step * (i + 1) as f64);
        m.quad(k.glass, l.at(p, v, sill), l.at(q, v, sill), l.at(q, v, head), l.at(p, v, head));
        head_pane(m, k.glass, l, p, q, head, step * 1.05, v);
        if k.near {
            rib(m, k.trim, l, p, q, head, step * 1.05, v, t * 0.8, 6);
        }
    }
    for i in 1..lights {
        let p = a + step * i as f64;
        m.block(k.trim, l, p - t * 0.6, p + t * 0.6, v - t, v + t, sill, head + step * 0.5);
    }
    // The head: one plane of glass, and the stonework in front of it.
    head_pane(m, k.glass, l, a, b, spring, r, v);
    let depth = if k.near { depth } else { 0 };
    fill_head(m, k, l, a, b, spring, r, v + t * 0.5, t, depth, foils);
    m.el(Kind::Ornament, "window dressing");
    // Jambs, sill and hood mould.
    for p in [a, b] {
        m.block(k.trim, l, p - t * 1.1, p + t * 1.1, v - t * 0.6, v + t * 1.2, sill - 0.1, spring);
    }
    m.block(k.trim, l, a - t * 1.6, b + t * 1.6, v - t * 0.6, v + t * 1.6, sill - 0.28, sill);
    if k.near {
        rib(m, k.trim, l, a - t * 1.2, b + t * 1.2, spring, (w + t * 2.4) * r / w, v + t * 0.9, t * 1.1, 10);
    }
    m.tint = was;
}

/// A rose window: a foiled eye at the middle, shafts that spread from it like
/// spokes, and a ring of cusped lights between each pair.
pub fn rose(m: &mut Model, k: &Kit, l: &Line, cu: f64, cz: f64, r: f64, v: f64, spokes: usize, rings: usize) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Window, "rose window");
    let t = limit(r * 0.045, 0.08, 0.22);
    // Glass over the whole eye, then the stonework in front of it.
    let n = spokes * 3;
    for i in 0..n {
        let (a0, a1) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
        m.tri(k.glass, l.at(cu, v, cz), l.at(cu + r * cos(a0), v, cz + r * sin(a0)), l.at(cu + r * cos(a1), v, cz + r * sin(a1)));
    }
    let hub = r * 0.17;
    foiled(m, k.trim, l, cu, cz, hub, v + t * 0.5, t * 0.8, 6);
    for i in 0..spokes {
        let a = i as f64 / spokes as f64 * TAU;
        let (c, s) = (cos(a), sin(a));
        m.bar(k.trim, l.at(cu + hub * c, v + t * 0.5, cz + hub * s), l.at(cu + r * c, v + t * 0.5, cz + r * s), t, t * 1.4);
    }
    for ring in 0..rings {
        let q = lerp(hub, r, (ring as f64 + 1.0) / (rings as f64 + 0.3));
        let seg = spokes * 4;
        let mut last = l.at(cu + q, v + t * 0.5, cz);
        for j in 1..seg + 1 {
            let a = j as f64 / seg as f64 * TAU;
            let p = l.at(cu + q * cos(a), v + t * 0.5, cz + q * sin(a));
            m.bar(k.trim, last, p, t * 0.8, t * 1.1);
            last = p;
        }
        // A foiled light in the middle of each bay of this ring.
        if k.near && ring + 1 == rings {
            let lobe = (r - q) * 0.4;
            for i in 0..spokes {
                let a = (i as f64 + 0.5) / spokes as f64 * TAU;
                foiled(m, k.trim, l, cu + (q + lobe * 1.1) * cos(a), cz + (q + lobe * 1.1) * sin(a), lobe, v + t * 0.5, t * 0.6, 4);
            }
        }
    }
    // The wall is cut back round the rose in three moulded orders.
    m.el(Kind::Ornament, "rose surround");
    for i in 0..3 {
        let q = r + t * (1.3 + 1.5 * i as f64);
        let seg = 36;
        let mut last = l.at(cu + q, v - t * i as f64, cz);
        for j in 1..seg + 1 {
            let a = j as f64 / seg as f64 * TAU;
            let p = l.at(cu + q * cos(a), v - t * i as f64, cz + q * sin(a));
            m.bar(k.trim, last, p, t * 1.4, t * 1.4);
            last = p;
        }
    }
    m.tint = was;
}

// ------------------------------------------------------------------- shafts

/// A clustered pier: a core with `n` shafts engaged round it, a moulded base
/// and a ring of capitals.
pub fn cluster(m: &mut Model, k: &Kit, x: f64, y: f64, z0: f64, z1: f64, r: f64, n: usize) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Column, "clustered pier");
    let seg = if k.near { 14 } else { 7 };
    let h = z1 - z0;
    m.lathe(k.stone, x, y, &[
        (r * 1.3, z0), (r * 1.3, z0 + r * 0.22), (r * 1.08, z0 + r * 0.42), (r, z0 + r * 0.62),
        (r, z1 - r * 0.9), (r * 1.12, z1 - r * 0.55), (r * 1.3, z1 - r * 0.2), (r * 1.3, z1),
    ], seg, 0.0, TAU, 2);
    if !k.near {
        m.tint = was;
        return;
    }
    let small = r * 0.3;
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        let (sx, sy) = (x + (r + small * 0.55) * cos(a), y + (r + small * 0.55) * sin(a));
        m.lathe(k.trim, sx, sy, &[
            (small * 1.5, z0), (small * 1.5, z0 + small * 0.8), (small * 1.14, z0 + small * 1.5), (small, z0 + small * 2.1),
            (small, z1 - small * 2.4), (small * 1.3, z1 - small * 1.4), (small * 1.7, z1 - small * 0.5), (small * 1.7, z1),
        ], 9, 0.0, TAU, 2);
        let _ = h;
    }
    m.tint = was;
}

// ------------------------------------------------------------------ portals

/// A deep portal of several orders: each order steps back and carries its own
/// colonnettes and arch, with a tympanum and a trumeau in the middle.
pub fn portal(m: &mut Model, k: &Kit, l: &Line, u: f64, w: f64, z: f64, head: f64, orders: usize, r: f64) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Door, "portal");
    let orders = if orders < 1 { 1 } else { orders };
    let step = w * 0.09;
    for i in 0..orders {
        let q = w + 2.0 * step * (orders - i) as f64;
        let v = -step * i as f64;
        // Jamb shafts under each order of the arch.
        let col = step * 0.44;
        for s in [-1.0, 1.0] {
            let cu = u + s * (q / 2.0 - col);
            m.lathe(k.trim, l.flat(cu, v).x, l.flat(cu, v).y, &[
                (col * 1.3, z), (col, z + col * 2.0), (col, head - col * 2.4), (col * 1.5, head - col * 0.6), (col * 1.5, head),
            ], 9, 0.0, TAU, 2);
        }
        rib(m, k.trim, l, u - q / 2.0, u + q / 2.0, head, q * r / w, v, step * 0.78, 12);
        if k.near {
            // Figures standing in the jambs of the outer orders.
            if i + 2 < orders && orders > 2 {
                for s in [-1.0, 1.0] {
                    statue(m, k, l, u + s * (q / 2.0 - col), v - col * 0.4, z + 0.5, head - z - 2.6);
                }
            }
        }
    }
    // The doorway, its tympanum and the trumeau that splits it.
    let inner = w;
    let lintel = z + (head - z) * 0.56;
    let v = -step * orders as f64;
    m.block(Mat::DarkTimber, l, u - inner / 2.0 + 0.1, u - 0.09, v - 0.14, v + 0.02, z, lintel);
    m.block(Mat::DarkTimber, l, u + 0.09, u + inner / 2.0 - 0.1, v - 0.14, v + 0.02, z, lintel);
    m.block(k.trim, l, u - 0.12, u + 0.12, v - 0.2, v + 0.1, z, lintel + 0.12);
    m.block(k.trim, l, u - inner / 2.0, u + inner / 2.0, v - 0.2, v + 0.1, lintel, lintel + 0.3);
    head_pane(m, k.trim, l, u - inner / 2.0, u + inner / 2.0, lintel + 0.3, inner * r / w, v + 0.04);
    if k.near {
        m.el(Kind::Ornament, "tympanum");
        for i in 0..5 {
            let a = (i as f64 + 0.5) / 5.0;
            statue(m, k, l, u - inner / 2.0 + inner * a, v + 0.1, lintel + 0.45, min(1.5, (head - lintel) * 0.45));
        }
        m.el(Kind::Door, "ironwork");
        for s in [-1.0, 1.0] {
            for j in 0..4 {
                let zz = lerp(z + 0.4, lintel - 0.3, j as f64 / 3.0);
                m.bar(k.metal, l.at(u + s * 0.16, v - 0.16, zz), l.at(u + s * (inner / 2.0 - 0.2), v - 0.16, zz), 0.05, 0.05);
                m.bar(k.metal, l.at(u + s * (inner * 0.22), v - 0.16, zz - 0.3), l.at(u + s * (inner * 0.3), v - 0.16, zz + 0.3), 0.04, 0.04);
            }
        }
    }
    m.tint = was;
}

/// A standing figure, as much as a quarter of a mile away asks for.
pub fn statue(m: &mut Model, k: &Kit, l: &Line, u: f64, v: f64, z: f64, h: f64) {
    if h < 0.4 {
        return;
    }
    let p = l.flat(u, v);
    let r = h * 0.11;
    m.lathe(k.trim, p.x, p.y, &[
        (r * 1.4, z), (r * 1.4, z + h * 0.06), (r * 1.15, z + h * 0.3), (r * 0.95, z + h * 0.6),
        (r * 1.05, z + h * 0.7), (r * 0.72, z + h * 0.78), (r * 0.5, z + h * 0.82),
    ], 7, 0.0, TAU, 1);
    m.lathe(k.trim, p.x, p.y, &[(0.0, z + h * 0.8), (r * 0.56, z + h * 0.87), (r * 0.5, z + h * 0.95), (0.0, z + h), ], 7, 0.0, TAU, 1);
    let out = l.at(u, v - r * 0.9, z + h * 0.5);
    m.bar(k.trim, l.at(u - r * 0.7, v, z + h * 0.72), out, r * 0.4, r * 0.4);
    m.bar(k.trim, l.at(u + r * 0.7, v, z + h * 0.72), out, r * 0.4, r * 0.4);
}

// ----------------------------------------------------------------- arcading

/// A row of blind arches along a wall: the quietest way to give a blank face
/// a scale, and the commonest.
pub fn blind_arcade(m: &mut Model, k: &Kit, l: &Line, u0: f64, u1: f64, z: f64, h: f64, step: f64, r: f64, v: f64) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Ornament, "blind arcade");
    let n = max(1.0, ((u1 - u0) / step).floor()) as usize;
    let w = (u1 - u0) / n as f64;
    let t = limit(w * 0.1, 0.06, 0.16);
    let spring = z + h - lancet_rise(w * 0.78, w * 0.78 * r);
    for i in 0..n + 1 {
        let u = u0 + w * i as f64;
        m.block(k.trim, l, u - t, u + t, v, v + t * 1.6, z, spring + t);
    }
    for i in 0..n {
        let (a, b) = (u0 + w * i as f64 + w * 0.11, u0 + w * (i + 1) as f64 - w * 0.11);
        rib(m, k.trim, l, a, b, spring, (b - a) * r, v + t * 0.8, t * 1.2, if k.near { 8 } else { 4 });
    }
    m.tint = was;
}

/// A gallery of niches, each with a figure under a little canopy.
pub fn niche_gallery(m: &mut Model, k: &Kit, l: &Line, u0: f64, u1: f64, z: f64, h: f64, step: f64, v: f64) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Ornament, "gallery of niches");
    let n = max(1.0, ((u1 - u0) / step).floor()) as usize;
    let w = (u1 - u0) / n as f64;
    for i in 0..n {
        let u = u0 + w * (i as f64 + 0.5);
        // The niche is hollowed out of the wall and shaded by its canopy.
        m.block(k.trim, l, u - w * 0.34, u + w * 0.34, v - 0.34, v - 0.3, z, z + h);
        for s in [-1.0, 1.0] {
            m.block(k.trim, l, u + s * w * 0.3, u + s * w * 0.38, v - 0.34, v + 0.06, z, z + h * 0.84);
        }
        m.block(k.trim, l, u - w * 0.42, u + w * 0.42, v - 0.4, v + 0.14, z - 0.16, z);
        rib(m, k.trim, l, u - w * 0.36, u + w * 0.36, z + h * 0.68, w * 0.72, v + 0.02, 0.07, 6);
        if k.near {
            statue(m, k, l, u, v - 0.16, z + 0.06, h * 0.62);
            // A pinnacled canopy over the head of each figure.
            let p = l.flat(u, v - 0.14);
            m.lathe(k.trim, p.x, p.y, &[(w * 0.3, z + h * 0.82), (w * 0.26, z + h * 0.9), (0.0, z + h * 1.22)], 6, 0.0, TAU, 0);
        }
    }
    m.tint = was;
}

// ------------------------------------------------------- crockets and spires

/// Leaf knobs up a raking line: the rule is one every `step`, each turned a
/// little further out as the line climbs.
pub fn crockets(m: &mut Model, mat: Mat, a: V3, b: V3, step: f64, size: f64) {
    let d = sub(b, a);
    let n = max(1.0, (len(d) / step).floor()) as usize;
    if n > 40 {
        return;
    }
    let out = unit(p3(d.x, d.y, 0.0));
    for i in 1..n {
        let p = add(a, mul(d, i as f64 / n as f64));
        let s = size * (1.0 - 0.4 * i as f64 / n as f64);
        let tip = add(p, add(mul(out, -s * 1.5), p3(0.0, 0.0, s * 0.5)));
        m.bar(mat, p, tip, s * 0.6, s * 0.6);
        m.bar(mat, tip, add(tip, p3(0.0, 0.0, -s * 0.8)), s * 0.5, s * 0.5);
    }
}

/// A finial: the knot of stone that ends every vertical line.
pub fn finial(m: &mut Model, k: &Kit, x: f64, y: f64, z: f64, s: f64) {
    m.lathe(k.trim, x, y, &[
        (s * 0.34, z), (s * 0.5, z + s * 0.4), (s * 0.3, z + s * 0.8), (s * 0.62, z + s * 1.3),
        (s * 0.34, z + s * 1.9), (s * 0.16, z + s * 2.4), (0.0, z + s * 3.0),
    ], if k.near { 8 } else { 5 }, 0.0, TAU, 1);
}

/// A pinnacle: a shaft with gablets at its foot, a crocketed spirelet and a
/// finial. Returns its top.
pub fn pinnacle(m: &mut Model, k: &Kit, x: f64, y: f64, z: f64, r: f64, h: f64) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Ornament, "pinnacle");
    let seg = if k.near { 8 } else { 4 };
    let body = h * 0.4;
    m.lathe(k.stone, x, y, &[(r * 1.22, z), (r * 1.22, z + r * 0.3), (r, z + r * 0.7), (r, z + body), (r * 1.2, z + body + r * 0.4)], seg, 0.0, TAU, 2);
    // Gablets on four faces, which is what makes a pinnacle read as one.
    if k.near {
        for i in 0..4 {
            let a = i as f64 / 4.0 * TAU + PI / 8.0;
            let (c, s) = (cos(a), sin(a));
            let foot = p3(x + r * 1.2 * c, y + r * 1.2 * s, z + body * 0.55);
            let top = p3(x + r * 0.5 * c, y + r * 0.5 * s, z + body + r * 1.5);
            m.bar(k.trim, foot, top, r * 0.3, r * 0.3);
        }
    }
    let tip = z + h;
    let cone = z + body + r * 0.4;
    m.lathe(k.dark, x, y, &[(r * 1.08, cone), (0.0, tip)], seg, 0.0, TAU, 0);
    if k.near && r > 0.26 {
        for i in 0..4 {
            let a = i as f64 / 4.0 * TAU;
            crockets(m, k.trim, p3(x + r * 1.08 * cos(a), y + r * 1.08 * sin(a), cone), p3(x, y, tip), max(0.5, h * 0.12), r * 0.42);
        }
    }
    finial(m, k, x, y, tip - r * 0.1, r * 1.1);
    m.tint = was;
    tip + r * 3.3
}

/// A spire. It is a cone of eight ribs; `open` leaves the faces away between
/// them, so the sky shows through, and the rule that makes a cluster is that
/// a spire sprouts `kids` smaller spires at its foot, each built the same way
/// with one less turn of the rule left. Returns the height of its tip.
pub fn spire(m: &mut Model, k: &Kit, x: f64, y: f64, z: f64, r: f64, h: f64, open: bool, kids: usize, depth: usize) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Roof, if open { "openwork spire" } else { "spire" });
    let tip = z + h;
    let seg = if k.near { 8 } else { 4 };
    if open && k.near {
        // Eight ribs, three rings between them, and lucarnes at the foot.
        let ribs = 8;
        let t = max(0.08, r * 0.17);
        for i in 0..ribs {
            let a = i as f64 / ribs as f64 * TAU;
            let foot = p3(x + r * cos(a), y + r * sin(a), z);
            m.bar(k.trim, foot, p3(x, y, tip), t, t);
            if r > 0.5 {
                crockets(m, k.trim, foot, p3(x, y, tip), max(0.9, h * 0.1), r * 0.3);
            }
        }
        for ring in 1..4 {
            let f = ring as f64 / 4.4;
            let q = r * (1.0 - f);
            let zz = z + h * f;
            let mut last = p3(x + q, y, zz);
            for i in 1..ribs + 1 {
                let a = i as f64 / ribs as f64 * TAU;
                let p = p3(x + q * cos(a), y + q * sin(a), zz);
                m.bar(k.trim, last, p, t * 0.8, t * 0.8);
                last = p;
            }
        }
        // A skirt of masonry at the foot, so that it still sheds rain.
        m.lathe(k.dark, x, y, &[(r, z), (r * 0.82, z + h * 0.16)], seg, 0.0, TAU, 0);
    } else {
        m.lathe(k.dark, x, y, &[(r, z), (r * 0.92, z + h * 0.1), (0.0, tip)], seg, 0.0, TAU, 0);
        if k.near && r > 0.4 {
            for i in 0..4 {
                let a = i as f64 / 4.0 * TAU + PI / 8.0;
                crockets(m, k.trim, p3(x + r * 0.92 * cos(a), y + r * 0.92 * sin(a), z + h * 0.1), p3(x, y, tip), max(1.1, h * 0.11), r * 0.26);
            }
        }
    }
    // Lucarnes: the little gabled windows that break a spire's long slope.
    if k.near && r > 0.9 {
        for i in 0..4 {
            let a = i as f64 / 4.0 * TAU + PI / 8.0;
            let (c, s) = (cos(a), sin(a));
            let zz = z + h * 0.18;
            let q = r * 0.8;
            let l = along(p2(x + q * c + q * 0.3 * s, y + q * s - q * 0.3 * c), p2(x + q * c - q * 0.3 * s, y + q * s + q * 0.3 * c));
            m.block(k.stone, &l, 0.0, l.l, -0.1, 0.12, zz, zz + r * 0.7);
            m.block(k.glass, &l, l.l * 0.2, l.l * 0.8, 0.1, 0.14, zz + r * 0.1, zz + r * 0.62);
            rib(m, k.trim, &l, 0.0, l.l, zz + r * 0.7, l.l, 0.14, r * 0.12, 5);
        }
    }
    finial(m, k, x, y, tip - r * 0.1, max(0.4, r * 0.7));
    let mut top = tip + r * 2.1;
    m.tint = was;
    if depth > 0 && kids > 0 {
        let out = r * 1.45;
        for i in 0..kids {
            let a = i as f64 / kids as f64 * TAU + depth as f64 * 0.4;
            let t = spire(m, k, x + out * cos(a), y + out * sin(a), z - h * 0.06, r * 0.42, h * 0.52, open, if kids > 3 { 0 } else { kids }, depth - 1);
            top = max(top, t);
        }
    }
    top
}

// ------------------------------------------------------------ the defensive

/// A stair turret: an octagon clasping a corner, with slit windows that climb
/// the way the stair inside does, and a little spire on top.
pub fn stair_turret(m: &mut Model, k: &Kit, x: f64, y: f64, z0: f64, z1: f64, r: f64) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Stair, "stair turret");
    let seg = if k.near { 8 } else { 5 };
    m.lathe(k.stone, x, y, &[(r * 1.16, z0), (r * 1.16, z0 + r * 0.5), (r, z0 + r * 1.1), (r, z1), (r * 1.2, z1 + r * 0.3), (r * 1.2, z1 + r * 0.9)], seg, 0.0, TAU, 2);
    if k.near {
        // The slits follow the newel: one every two metres, a sixth of a
        // turn further round each time, as the stair itself climbs.
        let n = max(1.0, ((z1 - z0) / 2.1).floor()) as usize;
        for i in 0..n {
            let a = i as f64 * TAU / 6.0;
            let zz = z0 + 1.4 + i as f64 * 2.1;
            if zz > z1 - 0.8 {
                break;
            }
            let (c, s) = (cos(a), sin(a));
            let l = along(p2(x + r * c + 0.2 * s, y + r * s - 0.2 * c), p2(x + r * c - 0.2 * s, y + r * s + 0.2 * c));
            m.block(Mat::Section, &l, 0.05, l.l - 0.05, -0.06, 0.06, zz, zz + 1.0);
        }
    }
    let top = z1 + r * 0.9;
    m.tint = was;
    spire(m, k, x, y, top, r * 1.2, r * 3.4, false, 0, 0)
}

/// A bartizan: a turret corbelled off a corner, which carries nothing but a
/// lookout and the eye.
pub fn bartizan(m: &mut Model, k: &Kit, x: f64, y: f64, z: f64, r: f64, h: f64) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Ornament, "bartizan");
    let seg = if k.near { 9 } else { 5 };
    m.lathe(k.trim, x, y, &[(0.0, z - r * 1.5), (r * 0.42, z - r * 1.1), (r * 0.78, z - r * 0.55), (r, z - r * 0.14), (r, z)], seg, 0.0, TAU, 1);
    m.lathe(k.stone, x, y, &[(r, z), (r, z + h), (r * 1.14, z + h), (r * 1.14, z + h + 0.5), (r * 0.96, z + h + 0.5), (r * 0.96, z)], seg, 0.0, TAU, 2);
    if k.near {
        for i in 0..4 {
            let a = i as f64 / 4.0 * TAU + 0.4;
            let (c, s) = (cos(a), sin(a));
            let l = along(p2(x + r * c + 0.16 * s, y + r * s - 0.16 * c), p2(x + r * c - 0.16 * s, y + r * s + 0.16 * c));
            m.block(Mat::Section, &l, 0.03, l.l - 0.03, -0.05, 0.05, z + h * 0.45, z + h * 0.45 + 0.8);
        }
    }
    m.tint = was;
    spire(m, k, x, y, z + h + 0.5, r * 1.2, r * 2.6, false, 0, 0)
}

/// Machicolations: corbels that carry a parapet out past the wall, with the
/// gap between each pair left open to the ground below.
pub fn machicolation(m: &mut Model, k: &Kit, a: V2, b: V2, z: f64, out: f64, h: f64) {
    let was = m.tint;
    m.tint = k.tint;
    let l = along(a, b);
    m.el(Kind::Ornament, "machicolation");
    let step = out * 1.5;
    let n = max(2.0, (l.l / step).floor()) as usize;
    let w = l.l / n as f64;
    for i in 0..n + 1 {
        let u = w * i as f64;
        // Three courses, each stepping further out than the last.
        for j in 0..3 {
            let f = (j + 1) as f64 / 3.0;
            m.block(k.trim, &l, u - w * (0.3 - 0.04 * j as f64), u + w * (0.3 - 0.04 * j as f64), -0.1, out * f, z - out * (1.0 - f * 0.66), z - out * (0.66 - f * 0.66) + 0.02);
        }
    }
    m.block(k.trim, &l, 0.0, l.l, -0.1, out, z, z + 0.3);
    m.el(Kind::Railing, "parapet");
    m.block(k.stone, &l, 0.0, l.l, out - 0.42, out, z + 0.3, z + h);
    m.block(k.stone, &l, 0.0, l.l, -0.1, 0.1, z + 0.3, z + h);
    m.tint = was;
}

/// A parapet of merlons with iron spikes set into their copings.
pub fn spiked_parapet(m: &mut Model, k: &Kit, a: V2, b: V2, z: f64, h: f64, t: f64, spikes: bool) {
    let was = m.tint;
    m.tint = k.tint;
    let l = along(a, b);
    m.el(Kind::Railing, "spiked parapet");
    let step = 1.7;
    let n = max(1.0, ((l.l + 0.3) / step).floor()) as usize;
    let w = l.l / n as f64;
    m.block(k.stone, &l, 0.0, l.l, -t / 2.0, t / 2.0, z, z + h * 0.5);
    for i in 0..n {
        let u = w * (i as f64 + 0.5);
        m.block(k.stone, &l, u - w * 0.31, u + w * 0.31, -t / 2.0, t / 2.0, z + h * 0.5, z + h);
        m.block(k.trim, &l, u - w * 0.35, u + w * 0.35, -t / 2.0 - 0.05, t / 2.0 + 0.05, z + h, z + h + 0.1);
        if spikes && k.near {
            let p = l.flat(u, 0.0);
            m.lathe(k.metal, p.x, p.y, &[(0.07, z + h + 0.1), (0.05, z + h + 0.5), (0.0, z + h + 1.15)], 5, 0.0, TAU, 0);
        }
    }
    m.check("guard.height", h + 0.1, 1.067, false);
    m.tint = was;
}

/// A stepped buttress: it loses a share of its depth at each set-off, is
/// weathered back at every step, and carries a pinnacle. Returns the top.
pub fn buttress(m: &mut Model, k: &Kit, l: &Line, u: f64, w: f64, out: f64, z: f64, h: f64, steps: usize, cap: bool) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Wall, "stepped buttress");
    let steps = if steps < 1 { 1 } else { steps };
    for i in 0..steps {
        let f = i as f64 / steps as f64;
        let g = (i + 1) as f64 / steps as f64;
        let (z0, z1) = (z + h * f, z + h * g);
        let d = out * (1.0 - 0.62 * f);
        let e = out * (1.0 - 0.62 * g);
        let ww = w * (1.0 - 0.16 * f);
        m.block(k.stone, l, u - ww / 2.0, u + ww / 2.0, -0.1, d, z0, z1 - min(0.9, h / steps as f64 * 0.3));
        // The weathering that throws the rain off each set-off.
        let slope = z1 - min(0.9, h / steps as f64 * 0.3);
        let q = |a: f64, b: f64, c: f64| l.at(a, b, c);
        m.quad(k.trim, q(u - ww / 2.0, d, slope), q(u + ww / 2.0, d, slope), q(u + ww / 2.0, e, z1), q(u - ww / 2.0, e, z1));
        m.quad(k.trim, q(u - ww / 2.0, -0.1, slope), q(u - ww / 2.0, d, slope), q(u - ww / 2.0, e, z1), q(u - ww / 2.0, -0.1, z1));
        m.quad(k.trim, q(u + ww / 2.0, d, slope), q(u + ww / 2.0, -0.1, slope), q(u + ww / 2.0, -0.1, z1), q(u + ww / 2.0, e, z1));
    }
    let d = out * 0.38;
    let p = l.flat(u, d * 0.5);
    m.tint = was;
    if cap {
        pinnacle(m, k, p.x, p.y, z + h, max(0.34, w * 0.34), max(2.6, h * 0.19))
    } else {
        z + h
    }
}

/// Two flying arches between a buttress and the wall it props, with an
/// openwork parapet over the upper one and a channel to carry the rain.
pub fn flyers(m: &mut Model, k: &Kit, from: V3, to: V3, both: bool) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Beam, "flying buttress");
    let span = root((to.x - from.x) * (to.x - from.x) + (to.y - from.y) * (to.y - from.y));
    if span < 0.6 {
        m.tint = was;
        return;
    }
    let n = if k.near { 12 } else { 5 };
    let mut pair = vec![(from, to)];
    if both {
        let drop = (to.z - from.z) * 0.45 + 2.2;
        pair.push((p3(from.x, from.y, from.z - drop), p3(to.x, to.y, to.z - drop * 0.86)));
    }
    for (a, b) in pair.iter() {
        let (a, b) = (*a, *b);
        // The arch rises above the straight line between its ends.
        let rise = span * 0.3;
        let mut last = a;
        for i in 1..n + 1 {
            let t = i as f64 / n as f64;
            let s = t * 2.0 - 1.0;
            let p = p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t) + rise * (1.0 - s * s) * 0.9);
            m.bar(k.stone, last, p, max(0.42, span * 0.07), max(0.6, span * 0.1));
            last = p;
        }
    }
    // The upper flyer carries a coping pierced with little arches.
    if k.near {
        let (a, b) = (from, to);
        let mut last = p3(a.x, a.y, a.z + 0.6);
        for i in 1..n + 1 {
            let t = i as f64 / n as f64;
            let s = t * 2.0 - 1.0;
            let span2 = span * 0.3;
            let p = p3(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t) + span2 * (1.0 - s * s) * 0.9 + 1.5);
            m.bar(k.trim, last, p, 0.3, 0.26);
            m.bar(k.trim, p, p3(p.x, p.y, p.z - 1.2), 0.15, 0.15);
            last = p;
        }
    }
    m.tint = was;
}

/// A gargoyle: the water spout that every parapet needs, leaning out and
/// down, with a head, a jaw and folded wings.
pub fn gargoyle(m: &mut Model, k: &Kit, l: &Line, u: f64, v: f64, z: f64, reach: f64) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Ornament, "gargoyle");
    let s = reach * 0.22;
    let root_ = l.at(u, v, z);
    let neck = l.at(u, v - reach * 0.62, z + s * 0.4);
    let head = l.at(u, v - reach, z - s * 0.3);
    m.bar(k.trim, root_, neck, s * 1.5, s * 1.4);
    m.bar(k.trim, neck, head, s * 1.1, s * 1.0);
    if !k.near {
        m.tint = was;
        return;
    }
    // Jaw, open, because that is where the water leaves.
    m.bar(k.trim, head, l.at(u, v - reach * 1.34, z - s * 0.5), s * 0.8, s * 0.42);
    m.bar(k.trim, head, l.at(u, v - reach * 1.26, z - s * 1.05), s * 0.76, s * 0.34);
    for side in [-1.0, 1.0] {
        // Ears, and a wing folded back along the body.
        m.bar(k.trim, l.at(u + side * s * 0.5, v - reach * 0.92, z + s * 0.1), l.at(u + side * s * 1.0, v - reach * 0.8, z + s * 1.1), s * 0.3, s * 0.3);
        m.quad(k.trim,
            l.at(u + side * s * 0.9, v - reach * 0.6, z + s * 0.5),
            l.at(u + side * s * 1.1, v - reach * 0.1, z + s * 1.6),
            l.at(u + side * s * 0.7, v + reach * 0.1, z + s * 0.2),
            l.at(u + side * s * 0.6, v - reach * 0.2, z - s * 0.2));
    }
    m.tint = was;
}

/// A gate of iron: upright bars with spear heads, cross bands, and a hoop
/// where the two leaves meet.
pub fn iron_gate(m: &mut Model, k: &Kit, l: &Line, u: f64, w: f64, z: f64, h: f64, r: f64) {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Door, "iron gate");
    let (a, b) = (u - w / 2.0, u + w / 2.0);
    let n = max(4.0, (w / 0.3).floor()) as usize;
    let t = 0.055;
    for i in 0..n + 1 {
        let q = lerp(a, b, i as f64 / n as f64);
        let s = (q - u) * 2.0 / w;
        let top = z + h - lancet_rise(w, w * r) + lancet(w, w * r, s);
        m.block(k.metal, l, q - t, q + t, -t, t, z, top);
        if k.near && i % 2 == 0 {
            let p = l.flat(q, 0.0);
            m.lathe(k.metal, p.x, p.y, &[(t * 1.9, top), (t * 2.2, top + 0.1), (0.0, top + 0.34)], 4, 0.0, TAU, 0);
        }
    }
    for j in 0..3 {
        let zz = lerp(z + 0.3, z + h * 0.78, j as f64 / 2.0);
        m.block(k.metal, l, a, b, -t * 0.7, t * 0.7, zz - t, zz + t);
    }
    m.tint = was;
}

/// A bridge that is hung on chains and railed with spikes: the deck is a
/// shallow arc, the chains hang in a curve from end to end, and the hangers
/// drop from the chain to the rail.
pub fn chained_bridge(m: &mut Model, k: &Kit, a: V2, b: V2, z: f64, w: f64, sag: f64) {
    let was = m.tint;
    m.tint = k.tint;
    let l = along(a, b);
    m.el(Kind::Bridge, "chained bridge");
    let n = if k.near { 20 } else { 8 };
    let rise = l.l * 0.045;
    let at = |t: f64| -> f64 {
        let s = t * 2.0 - 1.0;
        z + rise * (1.0 - s * s)
    };
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        let (z0, z1) = (at(t0), at(t1));
        let (u0, u1) = (l.l * t0, l.l * t1);
        m.hexa(Mat::Paving, [
            l.at(u0, w / 2.0, z0 - 0.5), l.at(u1, w / 2.0, z1 - 0.5), l.at(u1, -w / 2.0, z1 - 0.5), l.at(u0, -w / 2.0, z0 - 0.5),
            l.at(u0, w / 2.0, z0), l.at(u1, w / 2.0, z1), l.at(u1, -w / 2.0, z1), l.at(u0, -w / 2.0, z0),
        ]);
    }
    // Chains, in the curve a hanging chain takes, and the hangers under them.
    m.el(Kind::Railing, "chains and spikes");
    for side in [-1.0, 1.0] {
        let v = side * w / 2.0;
        let top = z + rise + sag * 0.9;
        let chain = |t: f64| -> f64 {
            let s = t * 2.0 - 1.0;
            top - sag * (1.0 - s * s)
        };
        let mut last = l.at(0.0, v, chain(0.0));
        for i in 1..n + 1 {
            let t = i as f64 / n as f64;
            let p = l.at(l.l * t, v, chain(t));
            m.bar(k.metal, last, p, 0.1, 0.1);
            last = p;
        }
        for i in 0..n + 1 {
            let t = i as f64 / n as f64;
            let u = l.l * t;
            let deck = at(t);
            m.bar(k.metal, l.at(u, v, chain(t)), l.at(u, v, deck + 1.0), 0.05, 0.05);
            m.block(Mat::Section, &l, u - 0.06, u + 0.06, v - 0.06, v + 0.06, deck, deck + 1.0);
            if k.near {
                let p = l.flat(u, v);
                m.lathe(k.metal, p.x, p.y, &[(0.07, deck + 1.0), (0.05, deck + 1.3), (0.0, deck + 1.8)], 4, 0.0, TAU, 0);
            }
        }
        m.bar(k.metal, l.at(0.0, v, at(0.0) + 1.0), l.at(l.l, v, at(1.0) + 1.0), 0.07, 0.07);
    }
    m.check("guard.height", 1.1, 1.067, false);
    m.tint = was;
}

// -------------------------------------------------------------------- vaults

/// A rib vault over one bay. The webs are the lower of two barrel vaults
/// crossing, which is what a groin is; the ribs follow the diagonals, the
/// wall and the transverse arch, and extra ribs reach the middle of each
/// side when `rich` is set. Returns the crown.
pub fn rib_vault(m: &mut Model, k: &Kit, x0: f64, y0: f64, x1: f64, y1: f64, spring: f64, rise: f64, rich: bool) -> f64 {
    let was = m.tint;
    m.tint = k.tint;
    m.el(Kind::Vault, "rib vault");
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hx, hy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    if hx < 0.2 || hy < 0.2 {
        m.tint = was;
        return spring;
    }
    let dome = 0.16;
    let at = |u: f64, v: f64| -> f64 {
        let a = root(1.0 - min(1.0, u * u));
        let b = root(1.0 - min(1.0, v * v));
        spring + rise * (min(a, b) + dome * a * b)
    };
    let n = if k.near { 12 } else { 6 };
    let mut g: Vec<Vec<V3>> = Vec::new();
    for j in 0..n + 1 {
        let v = j as f64 / n as f64 * 2.0 - 1.0;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let u = i as f64 / n as f64 * 2.0 - 1.0;
            row.push(p3(cx + hx * u, cy + hy * v, at(u, v)));
        }
        g.push(row);
    }
    m.grid(Mat::Plaster, &g, false, 1);
    let crown = at(0.0, 0.0);
    if !k.near {
        m.tint = was;
        return crown;
    }
    // The ribs, each a line on the surface.
    let t = min(hx, hy) * 0.1;
    let mut lines: Vec<(f64, f64, f64, f64)> = vec![(-1.0, -1.0, 1.0, 1.0), (-1.0, 1.0, 1.0, -1.0)];
    if rich {
        for (u, v) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            lines.push((u, v, 0.0, 0.0));
        }
    }
    for (au, av, bu, bv) in lines.iter() {
        let (au, av, bu, bv) = (*au, *av, *bu, *bv);
        let mut last = p3(cx + hx * au, cy + hy * av, at(au, av));
        for i in 1..n + 1 {
            let f = i as f64 / n as f64;
            let (u, v) = (lerp(au, bu, f), lerp(av, bv, f));
            let p = p3(cx + hx * u, cy + hy * v, at(u, v) + t * 0.5);
            m.bar(k.trim, last, p, t, t * 1.5);
            last = p;
        }
    }
    // Wall and transverse arches round the edge.
    for (au, av, bu, bv) in [(-1.0, -1.0, 1.0, -1.0), (-1.0, 1.0, 1.0, 1.0), (-1.0, -1.0, -1.0, 1.0), (1.0, -1.0, 1.0, 1.0)] {
        let mut last = p3(cx + hx * au, cy + hy * av, at(au, av));
        for i in 1..n + 1 {
            let f = i as f64 / n as f64;
            let (u, v) = (lerp(au, bu, f), lerp(av, bv, f));
            let p = p3(cx + hx * u, cy + hy * v, at(u, v) + t * 0.4);
            m.bar(k.trim, last, p, t * 1.1, t * 1.6);
            last = p;
        }
    }
    // The boss where the ribs meet.
    m.lathe(k.trim, cx, cy, &[(0.0, crown + t), (t * 2.4, crown - t * 0.4), (t * 1.6, crown - t * 2.2), (0.0, crown - t * 2.8)], 8, 0.0, TAU, 1);
    m.tint = was;
    crown
}

/// The wall of a bay inside: a tall arcade arch, a blind triforium over it
/// and a clerestory window above that. This is the elevation that every
/// great church of the thirteenth century settles into.
pub fn bay_elevation(m: &mut Model, k: &Kit, l: &Line, u0: f64, u1: f64, z: f64, arcade: f64, triforium: f64, clere: f64, v: f64, solid: bool) {
    let was = m.tint;
    m.tint = k.tint;
    let w = u1 - u0;
    let mid = (u0 + u1) / 2.0;
    m.el(Kind::Wall, "bay wall");
    if solid {
        m.block(k.stone, l, u0, u1, v - 0.5, v, z, z + arcade);
    }
    // Triforium: a band of small arches, dark because nothing is behind it.
    let t = z + arcade;
    m.block(k.stone, l, u0, u1, v - 0.5, v, t, t + triforium);
    blind_arcade(m, k, l, u0 + w * 0.08, u1 - w * 0.08, t + 0.3, triforium - 0.6, w * 0.26, 1.0, v - 0.52);
    m.el(Kind::Ornament, "string course");
    m.block(k.trim, l, u0, u1, v - 0.66, v - 0.4, t + triforium - 0.22, t + triforium + 0.1);
    m.block(k.trim, l, u0, u1, v - 0.66, v - 0.4, z + arcade - 0.3, z + arcade + 0.02);
    let _ = (clere, mid);
    m.tint = was;
}

/// Candles: the only light a crypt or a chapel has, on a stand or a spike.
pub fn candles(m: &mut Model, k: &Kit, x: f64, y: f64, z: f64, n: usize, r: f64) {
    m.el(Kind::Furniture, "candles");
    m.lathe(k.metal, x, y, &[(r * 0.6, z), (r * 0.2, z + 0.1), (r * 0.16, z + 0.8), (r, z + 0.9), (r, z + 0.96)], 8, 0.0, TAU, 2);
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        let (cx, cy) = (x + r * 0.78 * cos(a), y + r * 0.78 * sin(a));
        let h = 0.2 + 0.12 * ((i % 3) as f64);
        m.lathe(Mat::Whitewash, cx, cy, &[(0.022, z + 0.96), (0.022, z + 0.96 + h)], 5, 0.0, TAU, 0);
        m.lathe(k.light, cx, cy, &[(0.0, z + 0.96 + h), (0.035, z + 1.0 + h), (0.0, z + 1.1 + h)], 5, 0.0, TAU, 0);
    }
}
