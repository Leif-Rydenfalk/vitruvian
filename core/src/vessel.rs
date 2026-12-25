//! Boats and ships, from a raft to a freighter. The hull is a set of lines.
//! Keel, frames, planks, decks, masts, sails and engines are then cut to fit
//! those lines and joined in the order in which a yard would do it. The water
//! that the hull pushes aside is measured, and ballast goes in until the ship
//! floats at a sensible depth and rights itself.

use crate::assembly::*;
use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;

const HULLS: &[Move] = &[
    ("raft", "Raft", 1), ("dugout", "Dugout canoe", 1), ("sailboat", "Sailing boat", 1), ("galley", "Galley", 2), ("caravel", "Caravel", 1),
    ("frigate", "Frigate", 2), ("steamship", "Steamship", 1), ("ironclad", "Ironclad", 2), ("freighter", "Freighter", 1),
];
const RIGS: &[Move] = &[
    ("rig-square", "Square sails", 1), ("rig-lateen", "Lateen sails", 1), ("rig-gaff", "Gaff sails", 1), ("rig-junk", "Battened sails", 1), ("rig-claw", "Crab claw sails", 2),
];
const BOWS: &[Move] = &[("bow-raked", "Raked bow", 0), ("bow-full", "Full round bow", 0), ("bow-sharp", "Sharp bow", 0), ("bow-high", "High swept bow", 1)];
const STERNS: &[Move] = &[("stern-flat", "Flat stern", 0), ("stern-pointed", "Pointed stern", 0), ("stern-high", "High stern", 1)];
const WOODS: &[Move] = &[("of-oak", "Oak", 0), ("of-pine", "Pine", 0), ("of-dark-wood", "Tarred wood", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "boat", name: "Boat",
    families: &[("Hull", HULLS), ("Rig", RIGS), ("Bow", BOWS), ("Stern", STERNS), ("Wood", WOODS)],
};

/// The lines of a hull. `s` runs from stern to bow and `v` from keel to rail.
struct Lines {
    l: f64,
    b: f64,
    d: f64,
    /// How far bow and stern rise above the middle, as a share of the depth.
    sheer: (f64, f64),
    /// How far they lean out, as a share of the length.
    rake: (f64, f64),
    /// How blunt the ends are: 0 sharp, 1 full.
    blunt: (f64, f64),
    /// Width of a flat stern as a share of the beam.
    flat: f64,
    /// 0 a V section, 1 a round one.
    full: f64,
    /// How far the sides lean in above the water.
    tumble: f64,
    rocker: f64,
}

impl Lines {
    fn end(&self, s: f64) -> f64 {
        if s < 0.46 { (0.46 - s) / 0.46 } else { (s - 0.46) / 0.54 }
    }
    fn half(&self, s: f64) -> f64 {
        let e = self.end(s);
        let k = lerp(e * e, e * e * e * e, if s < 0.46 { self.blunt.1 } else { self.blunt.0 });
        let flat = if s < 0.46 { self.flat } else { 0.0 };
        (flat + (1.0 - flat) * (1.0 - k)) * self.b / 2.0
    }
    fn keel(&self, s: f64) -> f64 {
        let e = self.end(s);
        self.rocker * self.d * e * e * e
    }
    fn rail(&self, s: f64) -> f64 {
        let e = self.end(s);
        self.d * (1.0 + e * e * if s < 0.46 { self.sheer.1 } else { self.sheer.0 })
    }
    fn at(&self, s: f64, v: f64, side: f64) -> V3 {
        let e = self.end(s);
        let round = root(1.0 - (1.0 - v) * (1.0 - v));
        let w = lerp(v, round, limit(self.full * (1.0 - e * e * 0.75), 0.0, 1.0));
        let lean = max(v - 0.55, 0.0) / 0.45;
        let y = self.half(s) * w * (1.0 - self.tumble * lean * lean * (1.0 - e * e));
        let out = e * e * e * v;
        let x = self.l * (s - 0.5) + if s < 0.46 { -out * self.rake.1 * self.l } else { out * self.rake.0 * self.l };
        p3(x, side * y, lerp(self.keel(s), self.rail(s), v))
    }
    /// The way out of the skin at a place.
    fn out(&self, s: f64, v: f64, side: f64) -> V3 {
        let (a, b) = (self.at(max(s - 0.02, 0.0), v, side), self.at(min(s + 0.02, 1.0), v, side));
        let (c, d) = (self.at(s, max(v - 0.05, 0.0), side), self.at(s, min(v + 0.05, 1.0), side));
        let n = cross(sub(b, a), sub(d, c));
        let n = unit(n);
        if n.y * side < 0.0 { mul(n, -1.0) } else { n }
    }
    /// The place in the hull at a distance from the middle, on the keel.
    fn station(&self, x: f64) -> f64 {
        limit(x / self.l + 0.5, 0.0, 1.0)
    }
    /// Water pushed aside at a draught: volume, height of its middle, and the
    /// second moment of the surface that rights the ship.
    fn under(&self, draught: f64) -> (f64, f64, f64) {
        let (mut vol, mut high, mut right) = (0.0, 0.0, 0.0);
        let dx = self.l / 40.0;
        for i in 0..40 {
            let s = (i as f64 + 0.5) / 40.0;
            let mut last = self.at(s, 0.0, 1.0);
            let mut wide = 0.0;
            for k in 1..31 {
                let p = self.at(s, k as f64 / 30.0, 1.0);
                if last.z >= draught {
                    break;
                }
                let (z, y) = if p.z > draught {
                    let t = (draught - last.z) / (p.z - last.z);
                    (draught, lerp(last.y, p.y, t))
                } else {
                    (p.z, p.y)
                };
                let v = (last.y + y) * (z - last.z) * dx;
                vol += v;
                high += v * (last.z + z) / 2.0;
                wide = y;
                last = p;
            }
            right += 2.0 / 3.0 * wide * wide * wide * dx;
        }
        (vol, if vol > 0.0 { high / vol } else { 0.0 }, right)
    }
    /// How deep the hull sits with so many cubic metres of water pushed aside.
    fn settle(&self, volume: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, self.d);
        for _ in 0..40 {
            let z = (lo + hi) / 2.0;
            if self.under(z).0 < volume {
                lo = z;
            } else {
                hi = z;
            }
        }
        (lo + hi) / 2.0
    }
}

/// How a hull is put together.
struct Yard {
    wood: Mat,
    skin: Mat,
    /// Planks first, joined edge to edge, and frames afterwards.
    shell: bool,
    plank: How,
    frames: usize,
    strakes: usize,
    thick: f64,
    metal: bool,
    /// Height of the deck as a share of the side, or 0 for an open boat.
    deck: f64,
}

struct Hull {
    keel: usize,
    /// Frames, with their places.
    ribs: Vec<(f64, usize)>,
    rails: [usize; 2],
    deck: Vec<usize>,
    top: [usize; 2],
}

fn names(y: &Yard) -> (&'static str, &'static str) {
    if y.metal { ("frame", "plate") } else { ("rib", "plank") }
}

fn ribs(a: &mut Assembly, h: &Lines, y: &Yard, to: &dyn Fn(f64) -> Vec<usize>) -> Vec<(f64, usize)> {
    let mut out = Vec::new();
    let w = y.thick * if y.metal { 5.0 } else { 2.2 };
    for i in 0..y.frames {
        let s = lerp(0.09, 0.93, i as f64 / (y.frames as f64 - 1.0));
        let mut line = Vec::new();
        for k in 0..13 {
            let t = k as f64 / 6.0 - 1.0;
            let (v, side) = (if t < 0.0 { -t } else { t }, if t < 0.0 { 1.0 } else { -1.0 });
            let p = h.at(s, v, side);
            let n = if v < 0.01 { p3(0.0, 0.0, -1.0) } else { h.out(s, v, side) };
            line.push(sub(p, mul(n, (y.thick + w) / 2.0 * 0.96)));
        }
        let ids = to(s);
        out.push((s, a.fix(Kind::Beam, names(y).0, y.wood, Form::Path(line, w, w), if y.metal { How::Riveted } else if y.shell { How::Lashed } else { How::Pegged }, &ids)));
    }
    out
}

fn hull(a: &mut Assembly, h: &Lines, y: &Yard) -> Hull {
    let k = max(y.thick * 3.0, h.l * 0.008);
    a.stage("Lay the keel", if y.metal { "A row of plates on edge, straight and level, carries everything that follows." } else { "One long, straight tree is the backbone. Bow and stern timbers rise from its ends." });
    let mut line = Vec::new();
    for i in 0..13 {
        let p = h.at(i as f64 / 12.0, 0.0, 1.0);
        // The ribs sit in its top, however thick the planks are.
        line.push(p3(p.x, 0.0, p.z - k / 2.0 + y.thick * 0.5));
    }
    let keel = a.put(Kind::Beam, "keel", y.wood, Form::Path(line, k * 0.8, k));
    let how = if y.metal { How::Riveted } else { How::Pegged };
    for (s, name) in [(1.0, "stem"), (0.0, "sternpost")] {
        let mut line = Vec::new();
        for i in 0..7 {
            let mut p = h.at(s, i as f64 / 6.0 * 1.06, 1.0);
            p.y = 0.0;
            p.x += if s > 0.5 { 0.25 } else { -0.25 } * k;
            p.z -= if i == 0 { k * 0.4 } else { 0.0 };
            line.push(p);
        }
        a.fix(Kind::Beam, name, y.wood, Form::Path(line, k * 0.7, k * 0.8), how, &[keel]);
    }
    let mut frames = Vec::new();
    let raise = if y.metal { "Frames give the hull its shape and hold the plates apart when the sea presses in." } else { "Ribs give the hull its shape. Each is cut from a branch that already grew in a curve." };
    if !y.shell {
        a.stage(if y.metal { "Raise the frames" } else { "Raise the ribs" }, raise);
        frames = ribs(a, h, y, &|_| vec![keel]);
    }
    a.stage(if y.metal { "Rivet the plates" } else { "Close the hull with planks" }, match y.plank {
        How::Pegged => "Planks come first here. Hidden wooden tongues join each to the next, edge to edge, so the skin itself is strong.",
        How::Riveted if y.metal => "Overlapping plates go on from the bottom up. Heated pins pull them tight against the water.",
        How::Riveted => "Each plank overlaps the one below and is riveted to it. The hull is light, and it bends with the waves.",
        How::Welded => "The plates are melted together at their edges. No rivets, no overlaps, less weight.",
        _ => "Planks lie edge to edge on the ribs. Tarred fibre is hammered into the seams to keep water out.",
    });
    let cols = 14;
    let mut top = [keel, keel];
    let mut skins: Vec<Vec<usize>> = vec![Vec::new(), Vec::new()];
    for i in 0..y.strakes {
        for q in 0..2 {
            let side = if q == 0 { 1.0 } else { -1.0 };
            let mut rows = Vec::new();
            for e in 0..2 {
                let v = (i + e) as f64 / y.strakes as f64;
                let mut row = Vec::new();
                for c in 0..cols + 1 {
                    row.push(h.at(c as f64 / cols as f64, v, side));
                }
                rows.push(row);
            }
            let mut to = vec![if i == 0 { keel } else { top[q] }];
            for f in [1, frames.len() / 2, frames.len().max(2) - 2] {
                if f < frames.len() {
                    to.push(frames[f].1);
                }
            }
            let id = a.fix(Kind::Wall, names(y).1, y.skin, Form::Skin(rows, y.thick), y.plank, &to);
            a.parts[id].tint = ((i * 37 + q * 11) % 50) as i8 - 25;
            top[q] = id;
            skins[q].push(id);
        }
    }
    if h.flat > 0.0 {
        let mut rows = Vec::new();
        for i in 0..7 {
            let v = i as f64 / 6.0;
            let (p, q) = (h.at(0.0, v, 1.0), h.at(0.0, v, -1.0));
            rows.push(vec![p, p3(p.x, 0.0, p.z), q]);
        }
        let to = vec![top[0], top[1], keel + 2];
        a.fix(Kind::Wall, "stern board", y.skin, Form::Skin(rows, y.thick), y.plank, &to);
    }
    if y.shell {
        a.stage("Fit the ribs", raise);
        let (p, q) = (skins[0].clone(), skins[1].clone());
        let n = y.strakes;
        frames = ribs(a, h, y, &|_| vec![p[n / 2], q[n / 2], p[n - 1], q[n - 1]]);
    }
    let mut deck = Vec::new();
    if y.deck > 0.0 {
        a.stage("Lay the deck", "Beams go across from side to side and stop the hull from opening. The deck on top keeps rain and waves out.");
        let w = y.thick * if y.metal { 4.0 } else { 2.4 };
        let mut beams = Vec::new();
        for f in frames.iter() {
            let (p, q) = (h.at(f.0, y.deck, 1.0), h.at(f.0, y.deck, -1.0));
            let drop = p3(0.0, 0.0, -(w + y.thick) / 2.0);
            let id = a.fix(Kind::Beam, "deck beam", y.wood, Form::Path(vec![add(p, drop), add(q, drop)], w, w), if y.metal { How::Riveted } else { How::Pegged }, &[f.1]);
            beams.push(id);
        }
        for i in 0..6 {
            let mut rows = Vec::new();
            for e in 0..2 {
                let t = (i + e) as f64 / 3.0 - 1.0;
                let mut row = Vec::new();
                for c in 0..cols + 1 {
                    let p = h.at(lerp(0.01, 0.985, c as f64 / cols as f64), y.deck, 1.0);
                    row.push(p3(p.x, p.y * t, p.z));
                }
                rows.push(row);
            }
            let n = beams.len();
            let id = a.fix(Kind::Slab, "deck plank", if y.metal { Mat::DarkMetal } else { Mat::FloorWood }, Form::Skin(rows, y.thick), if y.metal { How::Riveted } else { How::Nailed }, &[beams[1], beams[n / 2], beams[n - 2]]);
            a.parts[id].tint = if i % 2 == 0 { 12 } else { -12 };
            deck.push(id);
        }
    }
    let mut rails = [0, 0];
    for q in 0..2 {
        let mut line = Vec::new();
        for c in 0..cols + 1 {
            line.push(add(h.at(c as f64 / cols as f64, 1.0, if q == 0 { 1.0 } else { -1.0 }), p3(0.0, 0.0, y.thick)));
        }
        rails[q] = a.fix(Kind::Railing, "rail", y.wood, Form::Path(line, y.thick * 3.0, y.thick * 2.0), if y.metal { How::Riveted } else { How::Pegged }, &[top[q]]);
    }
    Hull { keel, ribs: frames, rails, deck, top }
}

/// Sailcloth is two millimetres thick. It is drawn thicker, so that its two
/// sides keep their own light and shadow.
const CLOTH: f64 = 0.04;

/// A sail between two edges that belly out in the wind.
fn sail(a: V3, b: V3, c: V3, d: V3, belly: V3) -> Form {
    let mut rows = Vec::new();
    for i in 0..6 {
        let u = i as f64 / 5.0;
        let mut row = Vec::new();
        for j in 0..7 {
            let t = j as f64 / 6.0;
            let p = add(mul(add(mul(a, 1.0 - t), mul(b, t)), 1.0 - u), mul(add(mul(d, 1.0 - t), mul(c, t)), u));
            row.push(add(p, mul(belly, sin(PI * t) * sin(PI * (0.1 + 0.9 * u) * 0.82) * if i == 0 { 0.0 } else { 1.0 })));
        }
        rows.push(row);
    }
    Form::Skin(rows, CLOTH)
}

struct Rig {
    kind: usize,
    x: f64,
    /// Foot of the mast, height of the deck, and height above the deck.
    foot: f64,
    deck: f64,
    high: f64,
    wide: f64,
    tiers: usize,
}

/// Raises a mast with its sails, and ties it to the rails.
fn mast(a: &mut Assembly, g: &Rig, on: usize, ties: &[(V3, usize)], wood: Mat) -> usize {
    let r = max(g.high * 0.0095, 0.045);
    let top = g.deck + g.high;
    let id = a.fix(Kind::Column, "mast", wood, Form::Pole(p3(g.x, 0.0, g.foot), p3(g.x, 0.0, top), r * 1.2, r * 0.6), How::Fitted, &[on]);
    for t in ties.iter() {
        a.fix(Kind::Railing, "stay", Mat::Rug, rod(p3(g.x, 0.0, top - r * 2.0), t.0, max(r * 0.16, 0.012)), How::Lashed, &[id, t.1]);
    }
    let y = r * 0.55;
    // A mast grows thinner upwards, and a spar lies against it at its own height.
    let near = |z: f64| r * lerp(1.2, 0.6, limit((z - g.foot) / (top - g.foot), 0.0, 1.0));
    let was = a.parts.len();
    let cloth = Mat::Linen;
    match g.kind {
        0 => {
            // Square sails, the largest at the bottom.
            let mut z = g.deck + g.high * 0.12;
            for t in 0..g.tiers {
                let tall = g.high * 0.8 / g.tiers as f64;
                let head = z + tall * 0.92;
                let w = g.wide * (1.0 - 0.17 * t as f64);
                let x = g.x + near(head) + y;
                let yard = a.fix(Kind::Beam, "yard", wood, rod(p3(x, w / 2.0, head), p3(x, -w / 2.0, head), y), How::Lashed, &[id]);
                let s = sail(p3(x, -w * 0.47, head), p3(x, w * 0.47, head), p3(x + w * 0.05, w * 0.5, z), p3(x + w * 0.05, -w * 0.5, z), p3(w * 0.17, 0.0, 0.0));
                a.fix(Kind::Roof, "sail", cloth, s, How::Hung, &[yard]);
                z += tall;
            }
        }
        1 => {
            // One long yard that slants, and a sail with three corners.
            let (l, side) = (g.wide * 1.25, near(g.deck + g.high * 0.6) + y * 0.85);
            let (p, q) = (p3(g.x + l * 0.42, side, g.deck + g.high * 0.12), p3(g.x - l * 0.5, side, g.deck + g.high * 1.18));
            let yard = a.fix(Kind::Beam, "yard", wood, Form::Pole(p, q, y, y * 0.7), How::Lashed, &[id]);
            let clew = p3(g.x - l * 0.46, side, g.deck + g.high * 0.13);
            a.fix(Kind::Roof, "sail", cloth, sail(p, q, clew, clew, p3(0.0, l * 0.12, 0.0)), How::Hung, &[yard]);
        }
        2 => {
            // A boom below and a gaff above, both behind the mast.
            let l = g.wide;
            let (b0, b1) = (p3(g.x - r, 0.0, g.deck + g.high * 0.14), p3(g.x - l, 0.0, g.deck + g.high * 0.12));
            let (t0, t1) = (p3(g.x - r, 0.0, g.deck + g.high * 0.74), p3(g.x - l * 0.72, 0.0, g.deck + g.high * 0.97));
            let boom = a.fix(Kind::Beam, "boom", wood, Form::Pole(b0, b1, y, y * 0.7), How::Turns, &[id]);
            let gaff = a.fix(Kind::Beam, "gaff", wood, Form::Pole(t0, t1, y * 0.9, y * 0.6), How::Turns, &[id]);
            a.fix(Kind::Roof, "sail", cloth, sail(t0, t1, b1, b0, p3(0.0, l * 0.13, 0.0)), How::Lashed, &[gaff, boom]);
        }
        3 => {
            // Battens keep the sail flat, and it folds like a fan.
            let l = g.wide * 1.1;
            let edge = |t: f64| {
                let side = near(g.deck + g.high * lerp(0.1, 0.85, t)) + y * 0.6;
                (p3(g.x + l * 0.22, side, g.deck + g.high * lerp(0.1, 0.8, t)), p3(g.x - l * lerp(0.78, 0.6, t), side, g.deck + g.high * lerp(0.1, 1.0, t)))
            };
            let mut near = Vec::new();
            for k in 0..6 {
                let (p, q) = edge(k as f64 / 5.0);
                near.push(a.fix(Kind::Beam, "batten", wood, rod(p, q, y * 0.6), How::Lashed, &[id]));
            }
            let mut rows = Vec::new();
            for k in 0..6 {
                let (p, q) = edge(k as f64 / 5.0);
                let mut row = Vec::new();
                for j in 0..6 {
                    row.push(add(add(p, mul(sub(q, p), j as f64 / 5.0)), p3(0.0, y * 0.6 + CLOTH / 2.0, 0.0)));
                }
                rows.push(row);
            }
            a.fix(Kind::Roof, "sail", Mat::ClayTile, Form::Skin(rows, CLOTH), How::Sewn, &near);
        }
        _ => {
            // Two spars that meet at the bow, with the sail between them.
            let l = g.wide * 1.3;
            let side = near(g.deck + g.high * 0.72) + y * 0.75;
            let tack = p3(g.x + l * 0.36, side, g.deck + g.high * 0.06);
            let (p, q) = (p3(g.x - l * 0.22, side, g.deck + g.high * 1.12), p3(g.x - l * 0.72, side, g.deck + g.high * 0.5));
            let up = a.fix(Kind::Beam, "upper spar", wood, Form::Pole(tack, p, y, y * 0.6), How::Lashed, &[id]);
            let low = a.fix(Kind::Beam, "lower spar", wood, Form::Pole(tack, q, y, y * 0.6), How::Lashed, &[up]);
            a.fix(Kind::Roof, "sail", cloth, sail(tack, p, q, tack, p3(0.0, l * 0.1, 0.0)), How::Lashed, &[up, low]);
        }
    }
    for q in a.parts[was..].iter_mut() {
        if q.name == "sail" {
            q.solid = 0.002 / CLOTH;
        }
    }
    id
}

/// Stone, or coal and water, low in the hull until it sits and stands well.
fn ballast(a: &mut Assembly, h: &Lines, keel: usize, want: f64, metal: bool) {
    a.stage(if metal { "Lay iron in the bottom" } else { "Load ballast" }, "Weight low in the hull keeps it upright. Without it the first strong wind would roll the ship over.");
    let mut round = 0;
    let mut goal = want;
    // In iron ships it goes before and behind the engine.
    let (places, long) = if metal { ([0.17, 0.6, 0.78], 0.13) } else { ([0.31, 0.47, 0.63], 0.16) };
    let mut on = [keel; 3];
    while round < 8 {
        let (w, c) = a.balance();
        let need = h.under(goal * h.d).0 * 1025.0 - w;
        let mut added = 0.0;
        if need > 20.0 {
            for i in 0..3 {
                let s = places[i];
                // As wide as the hull is at the bottom of this layer.
                let v = 0.1 * round as f64 + 0.02;
                let wide = min(h.at(s - long / 2.0, v, 1.0).y, h.at(s + long / 2.0, v, 1.0).y) * 1.9;
                let size = p3(h.l * long, wide, h.d * 0.1);
                let p = h.at(s, 0.0, 1.0);
                let id = a.fix(Kind::Footing, if metal { "iron ballast" } else { "ballast" }, if metal { Mat::DarkMetal } else { Mat::Stone }, Form::Block(p3(p.x, 0.0, p.z + round as f64 * size.z), size, 0.0), How::Rests, &[on[i]]);
                on[i] = id;
                let full = a.weight(id);
                let share = min(need / 3.0 / full, if metal { 0.45 } else { 0.8 });
                a.parts[id].solid = share;
                added += full * share;
            }
        }
        let (w2, c2) = a.balance();
        let t = h.settle(w2 / 1025.0);
        let (v, kb, right) = h.under(t);
        let gm = kb + right / max(v, 1e-9) - c2.z;
        if added + 40.0 >= need && gm > 0.3 {
            break;
        }
        if added + 40.0 >= need {
            goal = min(goal + 0.06, 0.7);
        }
        let _ = c;
        round += 1;
    }
}

/// `more` is what a float out to one side adds to the righting.
fn afloat(m: &mut Model, a: &mut Assembly, h: &Lines, more: f64) {
    let (w, c) = a.balance();
    let t = h.settle(w / 1025.0);
    let (v, kb, right) = h.under(t);
    a.draught = Some(t);
    float_facts(m, t, (h.d - t) / h.d, kb + (right + more) / max(v, 1e-9) - c.z);
}

fn float_facts(m: &mut Model, draught: f64, free: f64, gm: f64) {
    m.check("ship.float", free, 0.2, false);
    m.check("ship.upright", gm, 0.15, false);
    let cm = |x: f64| (x * 100.0) as i64;
    m.fact("Afloat", format!("It sits {} cm deep, and {} percent of its side stays dry", cm(draught), cm(free)));
    m.fact("Righting", format!("Metacentric height {} cm, without cargo and crew", cm(gm)));
}

fn rudder(a: &mut Assembly, h: &Lines, wood: Mat, t: f64, on: usize) {
    let (p, q) = (h.at(0.0, 0.02, 1.0), h.at(0.0, 0.8, 1.0));
    let w = h.l * 0.035;
    let g = t * 1.6;
    let rows = vec![vec![p3(p.x - g, 0.0, p.z), p3(p.x - g - w, 0.0, p.z)], vec![p3(q.x - g, 0.0, q.z), p3(q.x - g - w * 0.7, 0.0, q.z)]];
    a.fix(Kind::Door, "rudder", wood, Form::Skin(rows, t * 1.5), How::Turns, &[on]);
}

/// Everything that can be asked for: the kind of hull and its length.
pub fn build(m: &mut Model, id: &str, text: &str, wide: f64, rng: &mut Rng) -> f64 {
    let mut lock = GRAMMAR.read(text);
    if let Some(x) = HULLS.iter().position(|x| id.ends_with(x.0)) {
        lock[0] = Some(x);
    }
    let v = view(text);
    // Hulls and the rigs that people gave them.
    let fit = |p: &Vec<usize>| {
        let like: &[usize] = match p[0] { 0 => &[0, 4], 1 => &[4], 2 => &[0, 1, 2, 3, 4], 3 => &[0], 4 => &[0, 1], 5 => &[0], _ => &[2] };
        (if like.contains(&p[1]) { 4.0 } else { 0.0 }) + if p[0] == 3 && p[3] == 0 { -3.0 } else { 0.0 }
    };
    let p = GRAMMAR.design(&lock, &fit, rng);
    let usual = [(3.5, 5.5, 9.0), (4.5, 6.0, 14.0), (6.0, 8.5, 14.0), (13.0, 16.0, 38.0), (14.0, 17.0, 28.0), (22.0, 26.0, 52.0), (22.0, 28.0, 90.0), (26.0, 32.0, 100.0), (40.0, 70.0, 220.0)][p[0]];
    let l = if wide > 0.0 { limit(wide, usual.0, usual.2) } else { usual.1 * rng.range(0.94, 1.08) };
    let mut a = Assembly::new(HULLS[p[0]].1);
    GRAMMAR.describe(m, &p);
    m.fact("Length", format!("{} m", (l * 10.0) as i64 as f64 / 10.0));
    match p[0] {
        0 => raft(m, &mut a, &p, l, rng),
        1 => dugout(m, &mut a, &p, l, rng),
        2 | 3 | 4 | 5 => timber(m, &mut a, &p, l, rng),
        _ => iron(m, &mut a, &p, l, rng),
    }
    let t = a.draught.unwrap_or(0.0);
    if !v.bare {
        m.el(Kind::Terrain, "water");
        m.drum(Mat::Water, 0.0, 0.0, 2000.0, -0.3, 0.0, 64);
        m.fact("Foot", "On the open sea".to_string());
    }
    m.place(0.0, 0.0, -t, 0.0);
    let top = show(m, a, &v) - t;
    m.place(0.0, 0.0, 0.0, 0.0);
    m.focus = Some([-l * 0.6, -l * 0.3, -t, l * 0.6, l * 0.3, top]);
    top
}

fn raft(m: &mut Model, a: &mut Assembly, p: &Vec<usize>, l: f64, rng: &mut Rng) {
    let r = rng.range(0.15, 0.2);
    let n = (limit(l * 0.62, 2.4, 5.0) / (2.0 * r)) as usize;
    let b = n as f64 * 2.0 * r;
    a.stage("Float the logs", "Dry, light logs lie side by side in shallow water, where they weigh nothing to move.");
    let mut logs = Vec::new();
    for i in 0..n {
        let y = (i as f64 + 0.5) * 2.0 * r - b / 2.0;
        // The middle logs reach further, so that the raft parts the water.
        let e = 1.0 - size_of(y) / b;
        let id = a.put(Kind::Beam, "log", Mat::Timber, Form::Pole(p3(-l * 0.45, y, r), p3(l * (0.32 + 0.2 * e), y, r), r, r * 0.93));
        a.parts[id].tint = rng.range(-30.0, 30.0) as i8;
        logs.push(id);
    }
    a.stage("Lash the cross poles", "Cord holds every log to every pole. When a wave lifts one log, the others go with it.");
    let c = r * 0.42;
    let mut cross_ = Vec::new();
    for x in [-0.38, -0.1, 0.12, 0.3] {
        cross_.push(a.fix(Kind::Beam, "cross pole", Mat::DarkTimber, rod(p3(x * l, -b / 2.0, 2.0 * r + c), p3(x * l, b / 2.0, 2.0 * r + c), c), How::Lashed, &logs));
    }
    a.stage("Lay a floor", "Split canes keep feet and food out of the water.");
    let z = 2.0 * (r + c);
    for i in 0..7 {
        let y = (i as f64 - 3.0) * b * 0.125;
        let id = a.fix(Kind::Slab, "cane floor", Mat::Thatch, block(-l * 0.13, y, z, l * 0.54, b * 0.115, 0.03), How::Lashed, &[cross_[0], cross_[1], cross_[2]]);
        a.parts[id].tint = if i % 2 == 0 { 14 } else { -14 };
    }
    a.stage("Set the mast", "A mast stands on the cross pole, and four cords hold it up.");
    let high = l * 0.72;
    let mut ties = Vec::new();
    for (k, x) in [(0, -0.38), (3, 0.3)] {
        for s in [-1.0, 1.0] {
            ties.push((p3(x * l, s * b * 0.46, 2.0 * r + c), cross_[k]));
        }
    }
    mast(a, &Rig { kind: p[1], x: l * 0.12, foot: 2.0 * r + 2.0 * c, deck: z, high, wide: min(l * 0.55, b * 1.1), tiers: 1 }, cross_[2], &ties, Mat::DarkTimber);
    a.stage("Tie on the steering oar", "One long oar over the back turns the raft.");
    let fork = a.fix(Kind::Beam, "oar rest", Mat::DarkTimber, rod(p3(-l * 0.38, 0.0, 2.0 * r), p3(-l * 0.38, 0.0, lerp(z + 0.55, -0.25, 0.25)), 0.04), How::Lashed, &[cross_[0]]);
    a.fix(Kind::Beam, "steering oar", Mat::DarkTimber, rod(p3(-l * 0.3, 0.0, z + 0.55), p3(-l * 0.62, 0.0, -0.25), 0.035), How::Lashed, &[fork]);
    let (w, c) = a.balance();
    let area = l * 0.88 * b;
    // Round logs fill about four fifths of the box around them.
    let t = w / 1025.0 / (area * 0.785);
    a.draught = Some(t);
    float_facts(m, t, (2.0 * r - t) / (2.0 * r), t / 2.0 + b * b / 12.0 / max(t * 0.785, 1e-6) - c.z);
}

fn size_of(x: f64) -> f64 {
    if x < 0.0 { -x } else { x }
}

fn dugout(m: &mut Model, a: &mut Assembly, p: &Vec<usize>, l: f64, rng: &mut Rng) {
    let b = limit(l * 0.16, 0.8, 1.6);
    let h = Lines { l, b, d: b * 0.62, sheer: (0.35, 0.3), rake: (0.05, 0.04), blunt: (0.3, 0.4), flat: 0.0, full: 0.9, tumble: 0.05, rocker: 0.22 };
    let wood = [Mat::Oak, Mat::Timber, Mat::DarkTimber][p[4]];
    a.stage("Hollow the log", "Small fires char the wood, and an adze scrapes it away. Too little and it is heavy, too much and it leaks.");
    let mut rows = Vec::new();
    for i in 0..13 {
        let t = i as f64 / 6.0 - 1.0;
        let (v, side) = (size_of(t), if t < 0.0 { 1.0 } else { -1.0 });
        let mut row = Vec::new();
        for c in 0..19 {
            row.push(h.at(c as f64 / 18.0, v, side));
        }
        rows.push(row);
    }
    let body = a.put(Kind::Wall, "hollowed log", wood, Form::Skin(rows, 0.045));
    a.stage("Spread the sides", "Hot water softens the wood. Seats are pushed in to hold the sides apart as it cools.");
    let mut seats = Vec::new();
    let n = max(2.0, (l / 1.5).floor()) as usize;
    for i in 0..n {
        let s = lerp(0.24, 0.76, i as f64 / (n as f64 - 1.0));
        let q = h.at(s, 0.78, 1.0);
        seats.push(a.fix(Kind::Furniture, "seat", Mat::Timber, block(q.x, 0.0, q.z - 0.015, 0.22, q.y * 2.0, 0.035), How::Pegged, &[body]));
    }
    a.stage("Lash on the outrigger", "A small log out to one side makes a narrow boat hard to tip over.");
    let out = l * 0.3;
    let rf = 0.11;
    // The log lies half in the water, so either way the boat leans, it pushes back.
    let float = p3(0.0, out, h.settle(a.weight(body) * 1.8 / 1025.0));
    let mut booms = Vec::new();
    for s in [0.33, 0.68] {
        let q = h.at(s, 1.0, 1.0);
        let line = vec![p3(q.x, -q.y, q.z + 0.03), p3(q.x, q.y, q.z + 0.03), p3(q.x, out * 0.7, q.z + 0.08), p3(q.x, out, float.z + rf + 0.02)];
        booms.push(a.fix(Kind::Beam, "outrigger pole", Mat::DarkTimber, Form::Path(line, 0.055, 0.055), How::Lashed, &[body]));
    }
    a.fix(Kind::Beam, "outrigger log", Mat::Timber, Form::Pole(p3(-l * 0.32, out, float.z), p3(l * 0.36, out, float.z), rf, rf * 0.8), How::Lashed, &booms);
    if l > 5.6 {
        a.stage("Raise a sail", "The wind does the paddling.");
        let q = h.at(0.62, 0.0, 1.0);
        let (e, f) = (h.at(0.33, 1.0, 1.0), h.at(0.68, 1.0, 1.0));
        let ties = [(p3(e.x, out * 0.7, e.z + 0.08), booms[0]), (p3(f.x, -f.y, f.z + 0.03), booms[1])];
        mast(a, &Rig { kind: p[1], x: q.x, foot: q.z, deck: h.d, high: l * 0.55, wide: l * 0.42, tiers: 1 }, body, &ties, Mat::DarkTimber);
    }
    a.stage("Carve the paddles", "A flat blade pushes much more water than a stick.");
    for i in 0..2 {
        let q = a.parts[seats[i]].form.centre();
        let y = if i == 0 { 0.12 } else { -0.12 };
        let pole = a.fix(Kind::Furniture, "paddle", Mat::Timber, rod(p3(q.x - 0.55, y, q.z + 0.035), p3(q.x + 0.5, y, q.z + 0.035), 0.017), How::Rests, &[seats[i]]);
        a.fix(Kind::Furniture, "paddle blade", Mat::Timber, block(q.x + 0.66, y, q.z + 0.025, 0.4, 0.15, 0.02), How::Fitted, &[pole]);
    }
    let _ = rng;
    let (w, _) = a.balance();
    let half_in = size_of(h.settle(w / 1025.0) - float.z) < rf * 0.8;
    afloat(m, a, &h, if half_in { l * 0.68 * 2.0 * rf * out * out } else { 0.0 });
}

fn timber(m: &mut Model, a: &mut Assembly, p: &Vec<usize>, l: f64, rng: &mut Rng) {
    let kind = p[0];
    let (galley, frigate, boat) = (kind == 3, kind == 5, kind == 2);
    let ratio = if galley { 0.2 } else if frigate { 0.3 } else if boat { 0.31 } else { 0.32 };
    let b = l * ratio * rng.range(0.95, 1.06);
    let d = b * if galley { 0.55 } else if boat { 0.46 } else { 0.62 };
    let bow = p[2];
    let stern = p[3];
    let h = Lines {
        l, b, d,
        sheer: (if bow == 3 { 0.95 } else { 0.42 }, if stern == 2 { 0.95 } else if galley { 0.7 } else { 0.35 }),
        rake: ([0.12, 0.05, 0.07, 0.1][bow], if stern == 1 { 0.05 } else { 0.03 }),
        blunt: ([0.4, 1.0, 0.05, 0.4][bow], if stern == 1 { 0.3 } else { 0.8 }),
        flat: if stern == 1 { 0.0 } else if boat { 0.5 } else { 0.62 },
        full: if galley { 0.95 } else if boat { 0.8 } else { 1.0 }, tumble: if frigate { 0.2 } else if kind == 4 { 0.12 } else { 0.0 }, rocker: if boat { 0.18 } else { 0.05 },
    };
    let wood = [Mat::Oak, Mat::Timber, Mat::DarkTimber][p[4]];
    let y = Yard {
        wood: Mat::DarkTimber, skin: wood, shell: galley || boat && p[1] == 0, plank: if galley { How::Pegged } else if boat { How::Riveted } else { How::Nailed },
        frames: if boat { 8 } else { 14 }, strakes: if boat { 6 } else { 9 }, thick: max(0.028, l * 0.0032), metal: false, deck: if boat { 0.0 } else if galley { 0.72 } else { 0.8 },
    };
    let u = hull(a, &h, &y);
    if boat {
        a.stage("Fit the seats", "They hold the sides apart, and people sit on them.");
        for s in [0.25, 0.45, 0.64] {
            let q = h.at(s, 0.7, 1.0);
            a.fix(Kind::Furniture, "seat", Mat::Timber, block(q.x, 0.0, q.z - 0.02, l * 0.035, q.y * 2.0, 0.04), How::Pegged, &[u.top[0] - 2, u.top[1] - 2]);
        }
    }
    if galley {
        a.stage("Put the oars out", "Many people pull at the same moment. A drum keeps them together.");
        let n = (l * 0.6 / 0.95) as usize;
        for i in 0..n {
            let s = lerp(0.2, 0.8, i as f64 / (n as f64 - 1.0));
            for q in 0..2 {
                let side = if q == 0 { 1.0 } else { -1.0 };
                let r = add(h.at(s, 1.0, side), p3(0.0, 0.0, y.thick * 2.4));
                let oar = a.fix(Kind::Furniture, "oar", Mat::Timber, rod(p3(r.x, r.y - side * b * 0.24, r.z + 0.3), p3(r.x, r.y + side * b * 0.75, r.z - 0.94), 0.035), How::Fitted, &[u.rails[q]]);
                a.fix(Kind::Furniture, "oar blade", Mat::Timber, bar(p3(r.x, r.y + side * b * 0.75, r.z - 0.94), p3(r.x, r.y + side * b * 0.92, r.z - 1.15), 0.03, 0.2), How::Fitted, &[oar]);
            }
        }
        a.stage("Cast the ram", "A bronze beak at the water line. The ship itself is the weapon.");
        let q = h.at(1.0, 0.22, 1.0);
        a.fix(Kind::Ornament, "ram", Mat::Bronze, Form::Pole(p3(q.x - 0.1, 0.0, q.z), p3(q.x + l * 0.07, 0.0, q.z + 0.08), b * 0.09, 0.05), How::Fitted, &[u.keel + 1]);
    }
    if kind == 4 || frigate {
        a.stage("Build up the stern", "A raised deck lets the helmsman see over the ship, and the cabin is under it.");
        let s0 = if stern == 2 { 0.34 } else { 0.25 };
        let (e, f) = (h.at(0.04, y.deck, 1.0), h.at(s0, y.deck, 1.0));
        let up = d * if stern == 2 { 0.75 } else { 0.5 };
        // The deck rises to the stern, so the foot of the cabin lies where the hull is narrower.
        let w = min(h.at(0.04, y.deck * 0.92 * min(f.z / e.z, 1.0), 1.0).y, f.y) * 1.8;
        let z = min(e.z, f.z) - 0.02;
        let cabin = a.fix(Kind::Wall, "stern cabin", wood, block((e.x + f.x) / 2.0, 0.0, z, f.x - e.x, w, up), How::Nailed, &[u.deck[2], u.deck[3]]);
        a.hollow(cabin, 0.08);
        a.fix(Kind::Slab, "quarterdeck", Mat::FloorWood, block((e.x + f.x) / 2.0, 0.0, z + up, (f.x - e.x) * 1.04, w * 1.05, y.thick * 1.4), How::Nailed, &[cabin]);
        let n = 4;
        for i in 0..n {
            let yy = (i as f64 - (n as f64 - 1.0) / 2.0) * w * 0.22;
            a.fix(Kind::Window, "stern window", Mat::Lamp, block(e.x - 0.02, yy, z + up * 0.42, 0.06, w * 0.13, up * 0.32), How::Fitted, &[cabin]);
        }
        for s in [-1.0, 1.0] {
            let mut posts = Vec::new();
            for k in 0..4 {
                let x = lerp(e.x + 0.1, f.x - 0.1, k as f64 / 3.0);
                posts.push(a.fix(Kind::Railing, "post", Mat::DarkTimber, rod(p3(x, s * w * 0.5, z + up + y.thick), p3(x, s * w * 0.5, z + up + 0.75), 0.04), How::Pegged, &[cabin + 1]));
            }
            a.fix(Kind::Railing, "quarterdeck rail", Mat::DarkTimber, bar(p3(e.x, s * w * 0.5, z + up + 0.75), p3(f.x, s * w * 0.5, z + up + 0.75), 0.07, 0.07), How::Pegged, &posts);
        }
        a.stage("Roll in the guns", "Each gun rests on a small cart, so that it can jump back when it fires.");
        let n = if frigate { (l / 3.6) as usize } else { 2 };
        for i in 0..n {
            let s = lerp(0.42, 0.78, i as f64 / max(1.0, n as f64 - 1.0));
            for side in [-1.0, 1.0] {
                let q = h.at(s, y.deck, side);
                let k = h.at(s, 1.0, side);
                let (cx, cy) = (q.x, q.y - side * 0.75);
                let cart = a.fix(Kind::Furniture, "gun cart", Mat::DarkTimber, block(cx, cy, q.z, 0.5, 1.0, 0.36), How::Rests, &[if side > 0.0 { u.deck[5] } else { u.deck[0] }]);
                a.fix(Kind::Ornament, "gun", if frigate { Mat::DarkMetal } else { Mat::Bronze }, Form::Pole(p3(cx, cy - side * 0.4, q.z + 0.46), p3(cx, k.y + side * 0.55, q.z + 0.5), 0.13, 0.08), How::Fitted, &[cart]);
            }
        }
    }
    a.stage("Hang the rudder", "It turns on pins at the stern. Before it, ships were steered with a long oar.");
    rudder(a, &h, Mat::DarkTimber, y.thick * 1.6, u.keel + 2);
    a.stage("Raise the masts and bend on the sails", match p[1] {
        1 => "A sail that slants can use wind from the side, so the ship can work its way against the wind.",
        2 => "Two spars stretch the sail behind the mast, and one or two people can handle it.",
        3 => "Battens hold the sail flat. It can be made smaller in a moment by letting it fold.",
        4 => "The sail is a claw between two spars. It lifts like a wing.",
        _ => "Square sails catch the most wind from behind. Many of them are easier to handle than one great one.",
    });
    let masts: Vec<(f64, f64)> = if boat || galley { vec![(0.58, 1.0)] } else if frigate { vec![(0.77, 0.9), (0.52, 1.0), (0.3, 0.76)] } else { vec![(0.72, 0.85), (0.47, 1.0), (0.24, 0.62)] };
    let tall = l * if boat { 0.95 } else if galley { 0.62 } else { 0.84 };
    for (i, (s, k)) in masts.iter().enumerate() {
        let foot = h.at(*s, 0.0, 1.0);
        let deck = if boat { h.rail(*s) } else { h.at(*s, y.deck, 1.0).z };
        let mut ties = Vec::new();
        for ds in [-0.07, 0.03] {
            for q in 0..2 {
                ties.push((add(h.at(s + ds, 1.0, if q == 0 { 1.0 } else { -1.0 }), p3(0.0, 0.0, y.thick)), u.rails[q]));
            }
        }
        let fore = p[1] == 0;
        // The mizzen of an old ship is often a lateen.
        let rig = if !boat && !galley && i == 2 { 1 } else { p[1] };
        let gap = if masts.len() > 1 { l * 0.24 } else { l * 0.42 };
        let wide = if fore { min(b * 1.75, l * 0.5) * k } else { gap * 1.15 * if boat { 1.0 } else { 0.9 } };
        mast(a, &Rig { kind: rig, x: foot.x, foot: foot.z, deck: deck + if boat { 0.1 } else { 0.8 }, high: tall * k, wide, tiers: if frigate { 3 } else if kind == 4 && rig == 0 { 2 } else { 1 } }, u.keel, &ties, Mat::DarkTimber);
    }
    if !galley && !(boat && p[1] != 2) {
        let q = h.at(1.0, 1.0, 1.0);
        let end = p3(q.x + l * 0.16, 0.0, q.z + l * 0.05);
        let sprit = a.fix(Kind::Beam, "bowsprit", Mat::DarkTimber, Form::Pole(p3(q.x - 0.2, 0.0, q.z), end, l * 0.007, l * 0.004), How::Fitted, &[u.keel + 1]);
        // The foremost mast stands first among the masts.
        let (s, k) = masts[0];
        let x = h.at(s, 0.0, 1.0).x;
        let head = p3(x, 0.0, h.rail(s) + tall * k * 0.8);
        let fore = a.parts.iter().position(|z| z.name == "mast").unwrap_or(0);
        let stay = a.fix(Kind::Railing, "forestay", Mat::Rug, rod(end, head, 0.018), How::Lashed, &[sprit, fore]);
        let along = |t: f64| add(end, mul(sub(head, end), t));
        let clew = p3(lerp(end.x, x, 0.86), 0.12, h.rail(s) + l * 0.045);
        let jib = a.fix(Kind::Roof, "jib", Mat::Linen, sail(along(0.06), along(0.86), clew, clew, p3(0.0, l * 0.035, 0.0)), How::Hung, &[stay]);
        a.hollow(jib, 0.002 / CLOTH);
    }
    let _ = u.ribs.len();
    ballast(a, &h, u.keel, if boat { 0.36 } else { 0.46 }, false);
    afloat(m, a, &h, 0.0);
}

fn iron(m: &mut Model, a: &mut Assembly, p: &Vec<usize>, l: f64, rng: &mut Rng) {
    let kind = p[0];
    let (war, cargo) = (kind == 7, kind == 8);
    let b = l * if war { 0.2 } else if cargo { 0.165 } else { 0.21 };
    let d = b * if cargo { 0.62 } else { 0.6 };
    let h = Lines {
        l, b, d, sheer: (0.32, 0.16), rake: (if war { -0.03 } else { 0.05 }, 0.01), blunt: (if cargo { 0.75 } else { 0.35 }, 0.7), flat: if cargo { 0.6 } else { 0.3 },
        full: 1.15, tumble: if war { 0.12 } else { 0.0 }, rocker: 0.0,
    };
    let coat = if war { Mat::Steel } else { [Mat::RedPaint, Mat::DarkMetal, Mat::SignBlue][rng.below(3)] };
    let y = Yard { wood: Mat::DarkMetal, skin: coat, shell: false, plank: if cargo { How::Welded } else { How::Riveted }, frames: 16, strakes: 8, thick: max(0.03, l * 0.0011), metal: true, deck: 0.86 };
    let u = hull(a, &h, &y);
    // Plates are far thinner than they are drawn.
    for q in a.parts.iter_mut() {
        q.solid = if q.name == "plate" || q.name == "deck plank" || q.name == "stern board" { 0.42 } else { 0.22 };
    }
    let z = h.at(0.5, y.deck, 1.0).z;
    a.stage("Put in the engine", if cargo { "Oil burns inside the cylinders and pushes the pistons, which turn the shaft." } else { "Fire boils water. The steam pushes the engine round, and the shaft carries that to the stern." });
    let r = d * 0.26;
    let floor = h.keel(0.4);
    let bed = a.fix(Kind::Footing, "engine bed", Mat::DarkMetal, block(-l * 0.13, 0.0, floor, l * 0.2, b * 0.3, d * 0.1), How::Riveted, &[u.keel]);
    a.hollow(bed, 0.2);
    let boiler = a.fix(Kind::Furniture, if cargo { "engine" } else { "boiler" }, Mat::DarkMetal, rod(p3(-l * 0.07, 0.0, floor + d * 0.1 + r), p3(l * 0.03, 0.0, floor + d * 0.1 + r), r), How::Bolted, &[bed]);
    a.hollow(boiler, 0.12);
    let gear = a.fix(Kind::Furniture, if cargo { "gearbox" } else { "steam engine" }, Mat::Bronze, block(-l * 0.13, 0.0, floor + d * 0.1, l * 0.05, b * 0.16, d * 0.42), How::Bolted, &[bed]);
    a.hollow(gear, 0.25);
    let stern = h.at(0.0, 0.16, 1.0);
    let hub = p3(stern.x - l * 0.012, 0.0, stern.z);
    let shaft = a.fix(Kind::Beam, "shaft", Mat::Chrome, rod(p3(-l * 0.13, 0.0, stern.z + 0.02), hub, d * 0.022), How::Turns, &[gear]);
    let screw = a.fix(Kind::Ornament, "propeller hub", Mat::Bronze, rod(p3(hub.x - d * 0.06, 0.0, hub.z), p3(hub.x + d * 0.04, 0.0, hub.z), d * 0.05), How::Fitted, &[shaft]);
    for i in 0..4 {
        let t = i as f64 * PI / 2.0 + 0.3;
        let at = |r: f64, w: f64| p3(hub.x + w * 0.5, r * cos(t) - w * sin(t), hub.z + r * sin(t) + w * cos(t));
        let w = d * 0.06;
        a.fix(Kind::Ornament, "propeller blade", Mat::Bronze, Form::Skin(vec![vec![at(d * 0.03, -w * 0.5), at(d * 0.03, w * 0.5)], vec![at(d * 0.1, -w), at(d * 0.1, w)], vec![at(d * 0.14, -w * 0.6), at(d * 0.14, w * 0.6)]], 0.02), How::Cast, &[screw]);
    }
    a.stage("Hang the rudder", "It stands behind the propeller, where the water runs fastest.");
    rudder(a, &h, coat, y.thick * 2.0, u.keel + 2);
    a.stage("Build the house", "The people live and steer from here.");
    // A cargo ship keeps its house at the back, so that the holds lie together.
    let hx = if cargo { -l * 0.33 } else { -l * 0.04 };
    let base = min(h.at(h.station(hx - l * 0.1), y.deck, 1.0).z, z) - 0.03;
    let tiers = if cargo { 4 } else { 2 };
    let step = if cargo { 2.7 } else { 2.2 };
    let mut under = vec![u.deck[2], u.deck[3]];
    let mut low = base;
    let mut last = 0;
    for i in 0..tiers {
        let k = 1.0 - 0.13 * i as f64;
        let (w, dd) = (l * if cargo { 0.1 } else if war { 0.24 } else { 0.32 } * k * if i > 0 && !cargo { 0.45 } else { 1.0 }, h.half(h.station(hx)) * 2.0 * 0.74 * k);
        let x = hx + if i > 0 && !cargo { l * 0.07 } else { 0.0 };
        let id = a.fix(Kind::Wall, "deckhouse", if war { Mat::Steel } else { Mat::Whitewash }, block(x, 0.0, low, w, dd, step), if cargo { How::Welded } else { How::Riveted }, &under);
        a.hollow(id, 0.012);
        let n = (w / 1.5) as usize;
        for side in [-1.0, 1.0] {
            for j in 0..n {
                a.fix(Kind::Window, "porthole", if j % 3 == 0 { Mat::Lamp } else { Mat::Glass }, rod(p3(x + (j as f64 + 0.5) / n as f64 * w - w / 2.0, side * dd * 0.49, low + step * 0.6), p3(x + (j as f64 + 0.5) / n as f64 * w - w / 2.0, side * (dd / 2.0 + 0.04), low + step * 0.6), 0.2), How::Bolted, &[id]);
            }
        }
        if i == tiers - 1 {
            a.fix(Kind::Window, "bridge window", Mat::Glass, block(x + w / 2.0, 0.0, low + step * 0.45, 0.08, dd * 0.92, step * 0.36), How::Bolted, &[id]);
        }
        under = vec![id];
        low += step;
        last = id;
    }
    a.stage("Raise funnel and mast", "The funnel carries the smoke away from the deck. From the mast a lookout sees further.");
    let n = if cargo { 1 } else { 1 + rng.below(2) };
    for i in 0..n {
        let x = if cargo { hx - l * 0.062 } else { hx - l * (0.045 + 0.085 * i as f64) };
        let r = b * 0.085;
        let foot = if cargo { base } else { base + step };
        let to = if cargo { u.deck[2] } else { under_first(a) };
        let f = a.fix(Kind::Column, "funnel", if war { Mat::Steel } else { Mat::ClayTile }, Form::Pole(p3(x, 0.0, foot), p3(x - 0.3, 0.0, foot + b * 0.95), r, r * 0.92), How::Riveted, &[to]);
        a.hollow(f, 0.03);
        a.fix(Kind::Ornament, "funnel top", Mat::DarkMetal, Form::Pole(p3(x - 0.3, 0.0, foot + b * 0.95), p3(x - 0.34, 0.0, foot + b * 1.08), r * 1.05, r * 1.05), How::Riveted, &[f]);
        a.hollow(f + 1, 0.03);
        a.smoke.push((p3(x - 0.34, 0.0, foot + b * 1.1), 1.0));
    }
    let mx = if cargo { hx } else { hx + l * 0.07 };
    let tall = b * 0.9;
    let mid_ = a.fix(Kind::Column, "mast", Mat::Steel, Form::Pole(p3(mx, 0.0, low - 0.05), p3(mx, 0.0, low + tall), 0.13, 0.06), How::Riveted, &[last]);
    a.fix(Kind::Beam, "signal yard", Mat::Steel, rod(p3(mx, -tall * 0.25, low + tall * 0.7), p3(mx, tall * 0.25, low + tall * 0.7), 0.05), How::Bolted, &[mid_]);
    if war {
        a.stage("Mount the turrets", "A turret turns, so the guns can aim without turning the whole ship.");
        for (s, dir) in [(0.78, 1.0), (0.2, -1.0)] {
            let q = h.at(s, y.deck, 1.0);
            let r = min(q.y * 0.62, b * 0.3);
            let ring = a.fix(Kind::Footing, "turret ring", Mat::DarkMetal, Form::Turned(p3(q.x, 0.0, q.z - 0.02), vec![(0.0, 0.0), (r * 0.85, 0.0), (r * 0.85, 0.5), (0.0, 0.5)], 20), How::Riveted, &[u.deck[2], u.deck[3]]);
            a.hollow(ring, 0.15);
            let from = a.parts.len();
            let tur = a.fix(Kind::Wall, "turret", Mat::Steel, Form::Turned(p3(q.x, 0.0, q.z + 0.46), vec![(0.0, 0.0), (r, 0.0), (r * 0.94, 1.5), (0.0, 1.7)], 20), How::Turns, &[ring]);
            a.hollow(tur, 0.14);
            for o in [-0.32, 0.32] {
                a.fix(Kind::Ornament, "gun", Mat::DarkMetal, Form::Pole(p3(q.x + dir * r * 0.7, o * r, q.z + 1.25), p3(q.x + dir * r * 2.9, o * r, q.z + 1.6), 0.22, 0.14), How::Fitted, &[tur]);
            }
            let to = a.parts.len();
            a.spins.push(Spin { from, to, at: p3(q.x, 0.0, q.z), axis: p3(0.0, 0.0, 1.0), speed: 0.0 });
        }
    } else if cargo {
        a.stage("Load the containers", "Every box in the world has the same size, so one crane fits them all.");
        let (bw, bd, bh) = (l * 0.082, b * 0.17, b * 0.17);
        for i in 0..7 {
            let x = -l * 0.22 + i as f64 * l * 0.09;
            let q = h.at(h.station(x), y.deck, 1.0);
            let far = min(h.at(h.station(x + bw / 2.0), y.deck, 1.0).y, h.at(h.station(x - bw / 2.0), y.deck, 1.0).y);
            for j in 0..5 {
                let yy = (j as f64 - 2.0) * bd * 1.04;
                if size_of(yy) + bd / 2.0 > far {
                    continue;
                }
                let mut on = u.deck[if yy > 0.1 { if yy > bd * 1.5 { 4 } else { 3 } } else if yy < -bd * 1.5 { 1 } else { 2 }];
                for k in 0..1 + rng.below(3) {
                    let mat = [Mat::RedPaint, Mat::SignBlue, Mat::ClayTile, Mat::GlazedTile, Mat::Steel, Mat::Crop][rng.below(6)];
                    let id = a.fix(Kind::Furniture, "container", mat, block(x, yy, q.z - 0.02 + k as f64 * bh, bw, bd, bh), How::Bolted, &[on]);
                    a.hollow(id, 0.02);
                    on = id;
                }
            }
        }
    } else {
        a.stage("Hang the boats", "Enough boats for everyone on board. That rule came after the Titanic.");
        for side in [-1.0, 1.0] {
            for i in 0..2 {
                let x = hx - l * 0.02 - i as f64 * l * 0.09;
                let dd = h.half(h.station(hx)) * 0.74;
                a.fix(Kind::Furniture, "lifeboat", Mat::Whitewash, Form::Pole(p3(x - l * 0.03, side * (dd + 0.45), base + step * 0.9), p3(x + l * 0.03, side * (dd + 0.45), base + step * 0.9), 0.46, 0.4), How::Hung, &[under_first(a)]);
                let id = a.parts.len() - 1;
                a.hollow(id, 0.15);
            }
        }
        a.stage("Fit the cargo crane", "Steam lifts what twenty people could not.");
        let q = h.at(0.74, y.deck, 1.0);
        let post = a.fix(Kind::Column, "crane post", Mat::Steel, Form::Pole(p3(q.x, 0.0, h.keel(0.74)), p3(q.x, 0.0, q.z + b * 0.9), 0.2, 0.12), How::Riveted, &[u.keel]);
        a.fix(Kind::Beam, "crane arm", Mat::Steel, Form::Pole(p3(q.x + 0.1, 0.0, q.z + 0.6), p3(q.x + l * 0.13, 0.0, q.z + b * 0.72), 0.12, 0.07), How::Turns, &[post]);
        a.fix(Kind::Railing, "crane rope", Mat::DarkMetal, rod(p3(q.x, 0.0, q.z + b * 0.88), p3(q.x + l * 0.13, 0.0, q.z + b * 0.72), 0.03), How::Hung, &[post, post + 1]);
        a.fix(Kind::Slab, "hatch", Mat::Timber, block(q.x + l * 0.05, 0.0, q.z - 0.02, l * 0.07, b * 0.34, 0.4), How::Rests, &[u.deck[2], u.deck[3]]);
    }
    ballast(a, &h, u.keel, if war { 0.6 } else { 0.5 }, true);
    afloat(m, a, &h, 0.0);
}

/// The lowest deckhouse.
fn under_first(a: &Assembly) -> usize {
    a.parts.iter().position(|p| p.name == "deckhouse").unwrap_or(0)
}
