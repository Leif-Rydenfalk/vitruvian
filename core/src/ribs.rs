//! A room inside a great ribbed hull.
//!
//! The shell is a section swept along an axis. Frames stand across it at a
//! steady pitch, and the bays between the frames are what the room is made
//! of: shelves of books, cabinets, pictures, a screen, or a band of light
//! over the crown. One end carries a single round window as wide as a room.
//!
//! The hull is built, not drawn: the section, the axis, the pitch of the
//! frames and the use of each bay all come from rules, so a barrel, a
//! tapering cone and a hull that bends in plan are the same few lines.

use crate::decor;
use crate::furnish::{dining, feel, plant, Look};
use crate::grammar::{Grammar, Move};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::pods::{abs, banquette, shag};

const HULLS: &[Move] = &[
    ("barrel-hull", "A straight barrel", 0), ("ogive-hull", "A pointed section", 1), ("bent-hull", "A hull that bends in plan", 2),
    ("taper-hull", "A hull that tapers", 1), ("wide-hull", "A flattened hull", 0),
];
const FRAMES: &[Move] = &[
    ("close-frames", "Frames close together", 0), ("deep-frames", "Deep frames", 1), ("wide-frames", "Frames far apart", 0), ("paired-frames", "Frames in pairs", 1),
];
const EYES: &[Move] = &[
    ("great-eye", "One great round window", 1), ("eye-pair", "Two round windows", 1), ("eye-and-door", "A round window and a way out", 0), ("visor", "A long visor of glass", 2),
];
const BAYS: &[Move] = &[
    ("book-bays", "Books between the frames", 0), ("cabinet-bays", "Cabinets between the frames", 0),
    ("mixed-bays", "Books, cabinets and pictures", 1), ("open-bays", "Mostly open panels", 0),
];
const SEATS: &[Move] = &[
    ("pit-seat", "One long run of seating", 0), ("ell-seat", "Seating in an L", 0), ("ewe-seat", "Seating in a U", 1), ("twin-seat", "Two groups of seats", 1),
];
const DECKS: &[Move] = &[("poured-deck", "Poured stone", 0), ("plank-deck", "Planks", 0), ("stone-deck", "Stone flags", 0)];
const ENDS: &[Move] = &[("shut-end", "A closed bulkhead", 0), ("arch-end", "An arch to another bay", 1), ("hatch-end", "A hatch", 1)];
const HOURS: &[Move] = &[("day-hull", "Day", 0), ("dusk-hull", "Dusk", 0), ("low-sun-hull", "Low sun", 0)];

pub const GRAMMAR: Grammar = Grammar {
    id: "interior-ribs",
    name: "Ribbed hulls",
    families: &[
        ("Hull", HULLS), ("Frames", FRAMES), ("Daylight", EYES), ("Bays", BAYS),
        ("Seats", SEATS), ("Deck", DECKS), ("Far end", ENDS), ("Light", HOURS),
    ],
};

fn fit(p: &Vec<usize>) -> f64 {
    let mut s = 0.0;
    // A great eye wants a hull that does not taper away from it.
    if p[2] == 0 && p[0] == 3 {
        s -= 1.0;
    }
    // A long visor reads against deep frames.
    if p[2] == 3 && p[1] == 1 {
        s += 0.6;
    }
    // Books want frames far enough apart to stand between.
    if p[3] == 0 && p[1] == 0 {
        s -= 0.8;
    }
    s
}

/// The hull: where its axis runs and what its section is.
struct Hull {
    /// 0 barrel, 1 ogive, 2 bent, 3 taper, 4 flattened.
    sort: usize,
    /// Half width and half height of the section at the start.
    rx: f64,
    rz: f64,
    /// How high the middle of the section stands over the deck.
    cz: f64,
    /// How long it is, and how far it bends over that length.
    long: f64,
    bend: f64,
    /// How much the section shrinks from end to end.
    taper: f64,
}

impl Hull {
    /// The axes of the section at a share of the way along.
    fn frame(&self, t: f64) -> (V3, V3, V3) {
        if self.sort == 2 && abs(self.bend) > 1e-6 {
            // The axis is an arc of a circle in plan.
            let r = self.long / self.bend;
            let a = self.bend * t;
            let o = p3(r * (1.0 - cos(a)), r * sin(a), 0.0);
            (o, p3(cos(a), -sin(a), 0.0), p3(0.0, 0.0, 1.0))
        } else {
            (p3(0.0, self.long * t, 0.0), p3(1.0, 0.0, 0.0), p3(0.0, 0.0, 1.0))
        }
    }
    fn size(&self, t: f64) -> (f64, f64) {
        let k = lerp(1.0, self.taper, t);
        (self.rx * k, self.rz * k)
    }
    /// A point of the section at an angle, measured from the deck.
    fn sect(&self, t: f64, a: f64) -> (f64, f64) {
        let (rx, rz) = self.size(t);
        let (c, s) = (cos(a), sin(a));
        match self.sort {
            1 => {
                // Pointed at the crown, full at the sides.
                let k = 1.0 - 0.16 * s * s * s * s;
                let up = if s > 0.0 { 1.0 + 0.2 * s * s * s * s } else { 1.0 };
                (rx * c * k, self.cz + rz * s * up)
            }
            4 => (rx * c * (1.0 + 0.1 * (1.0 - s * s)), self.cz + rz * s * 0.86),
            _ => (rx * c, self.cz + rz * s),
        }
    }
    /// Where the section meets the deck: the angle on the right-hand side.
    fn waterline(&self, t: f64) -> f64 {
        // Bisection, because the section is not always an ellipse.
        let (mut lo, mut hi) = (-PI / 2.0, 0.0);
        for _ in 0..26 {
            let mid = (lo + hi) / 2.0;
            if self.sect(t, mid).1 < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }
    /// How far out the skin stands at a height, on the right-hand side.
    fn out_at(&self, t: f64, z: f64) -> f64 {
        let (mut lo, mut hi) = (self.waterline(t), PI / 2.0);
        for _ in 0..26 {
            let mid = (lo + hi) / 2.0;
            if self.sect(t, mid).1 < z {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.sect(t, (lo + hi) / 2.0).0
    }
    fn world(&self, t: f64, a: f64, inset: f64) -> V3 {
        let (o, side, up) = self.frame(t);
        let (x, z) = self.sect(t, a);
        let r = len(p3(x, 0.0, z - self.cz));
        let (nx, nz) = if r > 1e-6 { (x / r, (z - self.cz) / r) } else { (1.0, 0.0) };
        add(o, add(mul(side, x + nx * inset), mul(up, z + nz * inset)))
    }
}

/// One bay between two frames, and what it is used for.
struct Bay {
    t0: f64,
    t1: f64,
    /// 0 plain, 1 books, 2 cabinet, 3 pictures, 4 screen, 5 light slot.
    left: u8,
    right: u8,
    over: u8,
}

pub fn build(m: &mut Model, text: &str, wide: f64, floors: f64, rng: &mut Rng) -> f64 {
    let p = GRAMMAR.design(&GRAMMAR.read(text), &fit, rng);
    let look = Look::MidCentury;
    let f = feel(look);
    let night = p[7] == 1;
    match p[7] {
        1 => m.fact("Mood", "dusk".to_string()),
        2 => m.fact("Hour", "7.2".to_string()),
        _ => m.fact("Hour", "10.5".to_string()),
    }
    let wide = limit(wide, 8.0, 40.0);
    let rx = wide * 0.5;
    let rz = rx * match p[0] {
        1 => rng.range(0.82, 0.96),
        4 => rng.range(0.56, 0.68),
        _ => rng.range(0.68, 0.82),
    };
    let hull = Hull {
        sort: p[0],
        rx,
        rz,
        cz: rz * rng.range(0.16, 0.3),
        long: limit(wide * rng.range(1.5, 2.6) * (0.7 + 0.3 * floors), 10.0, 70.0),
        bend: if p[0] == 2 { rng.range(0.5, 1.1) * if rng.chance(0.5) { 1.0 } else { -1.0 } } else { 0.0 },
        taper: if p[0] == 3 { rng.range(0.62, 0.82) } else { 1.0 },
    };
    let high = hull.cz + rz;
    m.place(0.0, 0.0, 0.0, 0.0);
    m.storeys.push(Storey { level: 0.0, height: high });
    m.storey = 0;

    // ---------------------------------------------------------- the frames
    let pitch = match p[1] {
        0 => rng.range(0.95, 1.25),
        2 => rng.range(2.0, 2.8),
        _ => rng.range(1.4, 1.8),
    };
    let depth = match p[1] {
        1 => rng.range(0.3, 0.44),
        _ => rng.range(0.14, 0.24),
    };
    let band = limit(pitch * 0.2, 0.14, 0.4);
    let n = max(3.0, (hull.long / pitch).floor()) as usize;
    // Stations along the hull: the edges of every frame and of every bay.
    let mut rows: Vec<(f64, f64)> = Vec::new();
    for i in 0..n + 1 {
        let s = i as f64 / n as f64;
        let w = band / hull.long;
        let paired = p[1] == 3;
        let edges: Vec<(f64, f64)> = if paired {
            vec![(s - w * 2.2, 0.0), (s - w * 1.4, depth), (s - w * 0.5, depth), (s - w * 0.2, 0.0), (s + w * 0.2, 0.0), (s + w * 0.5, depth), (s + w * 1.4, depth), (s + w * 2.2, 0.0)]
        } else {
            vec![(s - w * 1.6, 0.0), (s - w, depth), (s + w, depth), (s + w * 1.6, 0.0)]
        };
        for (t, d) in edges {
            if t > 0.0 && t < 1.0 {
                rows.push((t, d));
            }
        }
    }
    rows.push((0.0, depth));
    rows.push((1.0, depth));
    for i in 1..rows.len() {
        let mut j = i;
        while j > 0 && rows[j - 1].0 > rows[j].0 {
            rows.swap(j - 1, j);
            j -= 1;
        }
    }
    // The bays, each with a use drawn for its left, its right and its crown.
    let mut bays: Vec<Bay> = Vec::new();
    for i in 0..n {
        let (t0, t1) = ((i as f64 + 0.14) / n as f64, (i as f64 + 0.86) / n as f64);
        let draw = |rng: &mut Rng| -> u8 {
            match p[3] {
                0 => [1, 1, 1, 1, 2, 3][rng.below(6)],
                1 => [2, 2, 1, 2, 3, 0][rng.below(6)],
                2 => [1, 2, 3, 1, 4, 0][rng.below(6)],
                _ => [0, 0, 1, 0, 3, 0][rng.below(6)],
            }
        };
        bays.push(Bay { t0, t1, left: draw(rng), right: draw(rng), over: if rng.chance(0.34) { 5 } else { 0 } });
    }
    // Exactly one screen, where a screen is wanted at all.
    let mut seen = false;
    for b in bays.iter_mut() {
        for q in [&mut b.left, &mut b.right] {
            if *q == 4 {
                if seen {
                    *q = 1;
                } else {
                    seen = true;
                }
            }
        }
    }

    // ------------------------------------------------------------ the skin
    let t = rng.range(0.12, 0.2);
    let seg = if m.lod == 0 { 72 } else { 24 };
    m.el(Kind::Wall, "hull");
    let was = m.tint;
    let mut inner: Vec<Vec<V3>> = Vec::new();
    let mut outer: Vec<Vec<V3>> = Vec::new();
    for (s, d) in rows.iter() {
        let a0 = hull.waterline(*s);
        let a1 = PI - a0;
        let mut ring = Vec::new();
        let mut out = Vec::new();
        for j in 0..seg + 1 {
            let a = lerp(a0, a1, j as f64 / seg as f64);
            ring.push(hull.world(*s, a, -*d));
            out.push(hull.world(*s, a, t));
        }
        inner.push(ring);
        outer.push(out);
    }
    m.tint = -4;
    m.grid(Mat::Plaster, &inner, false, 2);
    m.tint = -22;
    m.grid(Mat::Concrete, &outer, false, 2);
    // The edge where the skin is cut, at the deck on both sides.
    for side in 0..2 {
        let mut g: Vec<Vec<V3>> = Vec::new();
        for i in 0..rows.len() {
            let j = if side == 0 { 0 } else { seg };
            g.push(vec![inner[i][j], outer[i][j]]);
        }
        if side == 0 {
            g.reverse();
        }
        m.grid(Mat::Concrete, &g, false, 0);
    }
    m.tint = was;
    // A band of glass over the crown of the bays that ask for one.
    m.el(Kind::Window, "roof light");
    for b in bays.iter() {
        if b.over != 5 {
            continue;
        }
        let mut g: Vec<Vec<V3>> = Vec::new();
        for k in 0..7 {
            let s = lerp(b.t0, b.t1, k as f64 / 6.0);
            let mut row = Vec::new();
            for j in 0..11 {
                let a = lerp(PI * 0.34, PI * 0.66, j as f64 / 10.0);
                row.push(hull.world(s, a, 0.015));
            }
            g.push(row);
        }
        m.grid(Mat::Glass, &g, false, 1);
    }

    // ------------------------------------------------------------ the deck
    let deck = [Mat::Concrete, Mat::FloorWood, Mat::FloorStone][p[5]];
    m.el(Kind::Slab, "deck");
    m.tint = 8;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..rows.len() {
        let s = rows[i].0;
        let (o, side, _) = hull.frame(s);
        let w = hull.out_at(s, 0.0);
        g.push(vec![add(o, mul(side, -w)), add(o, mul(side, w))]);
    }
    m.grid(deck, &g, false, 0);
    m.tint = was;

    // --------------------------------------------------------- the two ends
    // The far end carries the great window; the near end the way in.
    let (eye_r, eyes): (f64, Vec<(f64, f64)>) = match p[2] {
        0 => (min(hull.rx * hull.taper * 0.62, high * 0.52), vec![(0.0, 0.0)]),
        1 => (min(hull.rx * hull.taper * 0.34, high * 0.3), vec![(-0.5, 0.0), (0.5, 0.0)]),
        2 => (min(hull.rx * hull.taper * 0.4, high * 0.34), vec![(-0.45, 0.0)]),
        _ => (min(hull.rx * hull.taper * 0.3, high * 0.26), vec![(-0.72, 0.0), (0.0, 0.0), (0.72, 0.0)]),
    };
    let mut glass = 0.0;
    for end in 0..2 {
        let s = end as f64;
        let (o, side, up) = hull.frame(s);
        let a0 = hull.waterline(s);
        let a1 = PI - a0;
        let rim: Vec<V3> = (0..seg + 1).map(|j| hull.world(s, lerp(a0, a1, j as f64 / seg as f64), -depth)).collect();
        // Which holes this end carries.
        let holes: Vec<(V3, f64, f64, bool)> = if end == 1 {
            eyes.iter().map(|(u, v)| {
                let k = eye_r;
                (add(o, add(mul(side, u * hull.rx * hull.taper * 0.9), mul(up, high * 0.5 + v + k * 0.15))), k, k, true)
            }).collect()
        } else {
            vec![(add(o, add(mul(side, 0.0), mul(up, 1.12))), 0.62, 1.12, p[6] == 2)]
        };
        m.el(Kind::Wall, "bulkhead");
        m.tint = -10;
        // The bulkhead, from its rim in to the holes, cut like a pie.
        let n = seg;
        for j in 0..n {
            let (a, b) = (rim[j], rim[j + 1]);
            // The nearest hole takes this slice of the plate.
            let mid = mul(add(a, b), 0.5);
            let mut best = 0;
            let mut near = 1.0e9;
            for (q, h) in holes.iter().enumerate() {
                let d = len(sub(mid, h.0));
                if d < near {
                    near = d;
                    best = q;
                }
            }
            let h = holes[best];
            let edge = |q: V3| -> V3 {
                let d = sub(q, h.0);
                let (x, z) = (dot(d, side) / h.1, dot(d, up) / h.2);
                let l = max(root(x * x + z * z), 1e-6);
                add(h.0, add(mul(side, x / l * h.1), mul(up, z / l * h.2)))
            };
            m.quad(Mat::Plaster, a, b, edge(b), edge(a));
        }
        m.tint = was;
        // The frame, the glass and the bars of each hole.
        for h in holes.iter() {
            let ring = |k: f64, along: f64| -> Vec<V3> {
                (0..37).map(|j| {
                    let a = j as f64 / 36.0 * TAU;
                    let d = if end == 1 { 1.0 } else { -1.0 };
                    add(add(h.0, mul(cross(side, up), along * d)), add(mul(side, h.1 * k * cos(a)), mul(up, h.2 * k * sin(a))))
                }).collect()
            };
            m.el(Kind::Window, "round window");
            m.tint = -14;
            let g = vec![ring(1.0, -0.1), ring(1.14, -0.14), ring(1.14, t + 0.16), ring(1.0, t + 0.12)];
            m.grid(f.wood, &g, true, 2);
            m.tint = was;
            if !h.3 {
                continue;
            }
            let face = ring(0.98, t * 0.5);
            let c = add(h.0, mul(cross(side, up), t * 0.5 * if end == 1 { 1.0 } else { -1.0 }));
            m.el(Kind::Window, "glass");
            for j in 0..36 {
                m.tri(Mat::Glass, c, face[j], face[j + 1]);
                m.tri(Mat::Glass, c, face[j + 1], face[j]);
            }
            glass += PI * h.1 * h.2;
            if h.1 > 0.9 {
                m.el(Kind::Window, "glazing bars");
                let spokes = max(4.0, (h.1 * 2.4).floor()) as usize;
                for q in 0..spokes {
                    let a = q as f64 / spokes as f64 * PI;
                    let e = add(mul(side, h.1 * cos(a)), mul(up, h.2 * sin(a)));
                    m.bar(f.metal, sub(c, e), add(c, e), 0.05, 0.05);
                }
                for k in [0.4, 0.72] {
                    let r: Vec<V3> = ring(k, t * 0.5);
                    for j in 0..36 {
                        m.bar(f.metal, r[j], r[j + 1], 0.04, 0.04);
                    }
                }
            }
        }
        // The way in, at the near end, recorded as a door.
        if end == 0 {
            let q = o;
            m.el(Kind::Door, "way in");
            m.tint = -20;
            m.block(f.dark, &along(p2(q.x - 0.62, q.y - 0.05), p2(q.x + 0.62, q.y - 0.05)), 0.0, 1.24, -0.06, 0.0, 0.0, 2.24);
            m.tint = was;
        }
    }

    // ----------------------------------------------------------- the room
    let area = {
        let mut a = 0.0;
        for i in 0..40 {
            let s = (i as f64 + 0.5) / 40.0;
            a += 2.0 * hull.out_at(s, 0.0) * hull.long / 40.0;
        }
        a
    };
    let room = m.space("Living space", -hull.rx - 1.0, -1.0, hull.rx + 1.0, hull.long + 1.0, high, 1.92, false);
    m.spaces[room].area = area;
    m.spaces[room].glazing = glass;
    m.spaces[room].exit = true;
    let near = hull.frame(0.0).0;
    m.link(room, OUTSIDE, near.x, near.y, 1.24);
    if p[6] == 2 {
        let far = hull.frame(1.0).0;
        m.link(room, OUTSIDE, far.x, far.y, 1.1);
    }

    // ------------------------------------------- what stands in each bay
    let mut things = 0;
    for b in bays.iter() {
        for side in 0..2 {
            let use_ = if side == 0 { b.left } else { b.right };
            if use_ == 0 {
                continue;
            }
            let sgn = if side == 0 { -1.0 } else { 1.0 };
            let (o0, s0, _) = hull.frame(b.t0);
            let (o1, s1, _) = hull.frame(b.t1);
            // The line of the bay at the deck, with the room on its right.
            let pull = 0.06;
            let (a, bb) = (
                p2(o0.x + s0.x * sgn * (hull.out_at(b.t0, 1.2) - pull), o0.y + s0.y * sgn * (hull.out_at(b.t0, 1.2) - pull)),
                p2(o1.x + s1.x * sgn * (hull.out_at(b.t1, 1.2) - pull), o1.y + s1.y * sgn * (hull.out_at(b.t1, 1.2) - pull)),
            );
            let l = if sgn > 0.0 { along(bb, a) } else { along(a, bb) };
            if l.l < 0.6 {
                continue;
            }
            match use_ {
                1 => {
                    // Shelves from the deck up, standing in the hull's curve:
                    // each board is as deep as the skin allows at its height.
                    let tall = min(high * 0.78, 2.6);
                    let boards = max(3.0, (tall / 0.38).floor()) as usize;
                    m.el(Kind::Furniture, "bookcase");
                    let back = 0.02;
                    for k in 0..boards + 1 {
                        let z = tall * k as f64 / boards as f64;
                        let deep = limit(hull.out_at((b.t0 + b.t1) / 2.0, z) - hull.out_at((b.t0 + b.t1) / 2.0, 1.2) + 0.36, 0.2, 0.52);
                        m.tint = -16;
                        m.block(f.wood, &l, 0.0, l.l, -deep, -back, z, z + 0.04);
                        if k == boards {
                            continue;
                        }
                        let step = tall / boards as f64;
                        // What stands on this board.
                        let fr = m.frame;
                        let q = l.flat(0.05, -deep + 0.06);
                        m.place(q.x, q.y, 0.0, angle(l.dy, l.dx));
                        let run = l.l - 0.1;
                        let mut x = 0.0;
                        while x < run - 0.1 {
                            if rng.chance(0.78) {
                                let w = min(run - x, rng.range(0.22, 0.75));
                                m.el(Kind::Furniture, "books");
                                decor::books(m, x, x + w, 0.0, z + 0.04, min(step * 0.78, rng.range(0.22, 0.34)), rng);
                                x += w + rng.range(0.02, 0.1);
                                things += 6;
                            } else {
                                m.el(Kind::Furniture, "vessel");
                                decor::vessel(m, x + 0.1, 0.07, z + 0.04, rng.range(0.1, min(step * 0.72, 0.26)), rng.below(6) as u8, [Mat::Ceramic, Mat::Bronze, Mat::Glass][rng.below(3)]);
                                x += rng.range(0.24, 0.4);
                                things += 1;
                            }
                        }
                        m.frame = fr;
                    }
                    // The cheeks of the case, which hold the boards up.
                    for u in [0.0, l.l - 0.04] {
                        m.el(Kind::Furniture, "bookcase cheek");
                        let deep = 0.44;
                        m.tint = -16;
                        m.block(f.wood, &l, u, u + 0.04, -deep, -back, 0.0, tall);
                    }
                    m.tint = was;
                }
                2 => {
                    m.el(Kind::Furniture, "cabinet");
                    m.tint = -12;
                    m.block(f.dark, &l, 0.0, l.l, -0.5, -0.04, 0.0, 0.84);
                    m.block(Mat::Worktop, &l, -0.02, l.l + 0.02, -0.54, -0.02, 0.84, 0.88);
                    let doors = max(1.0, (l.l / 0.6).floor()) as usize;
                    for k in 0..doors {
                        let u = l.l * k as f64 / doors as f64;
                        m.block(f.wood, &l, u + 0.012, u + l.l / doors as f64 - 0.012, -0.52, -0.5, 0.05, 0.8);
                        m.lathe(f.metal, l.flat(u + l.l / doors as f64 * 0.5, -0.53).x, l.flat(u + l.l / doors as f64 * 0.5, -0.53).y, &[(0.02, 0.46), (0.02, 0.62)], 6, 0.0, TAU, 2);
                    }
                    m.tint = was;
                    let fr = m.frame;
                    let q = l.flat(0.1, -0.3);
                    m.place(q.x, q.y, 0.0, angle(l.dy, l.dx));
                    decor::papers(m, 0.1, 0.0, 0.88, rng);
                    decor::vessel(m, l.l * 0.5, 0.0, 0.88, 0.22, rng.below(6) as u8, Mat::Ceramic);
                    m.frame = fr;
                    things += 4;
                }
                3 => {
                    let s = decor::scheme(look, "living room", area, high, 0.6, rng);
                    let k = 1 + rng.below(3);
                    for q in 0..k {
                        let w = rng.range(0.3, 0.7);
                        let hh = w * rng.range(0.7, 1.3);
                        decor::framed(m, &l, &s, lerp(0.15, 0.85, (q as f64 + 0.5) / k as f64) * l.l, 1.05 + rng.range(-0.1, 0.5), w, hh, rng);
                        things += 1;
                    }
                }
                4 => {
                    m.el(Kind::Furniture, "screen");
                    let w = min(l.l - 0.3, 2.6);
                    let u = l.l / 2.0;
                    m.block(Mat::DarkMetal, &l, u - w / 2.0, u + w / 2.0, -0.12, -0.05, 0.85, 0.85 + w * 0.5625);
                    m.block(Mat::Screen, &l, u - w / 2.0 + 0.03, u + w / 2.0 - 0.03, -0.13, -0.12, 0.88, 0.82 + w * 0.5625);
                    things += 1;
                }
                _ => {}
            }
        }
    }

    // ------------------------------------------------------- the seating
    let mid_t = rng.range(0.3, 0.5);
    let (o, side, _) = hull.frame(mid_t);
    let seat_mat = [Mat::Leather, Mat::Leather, Mat::Fabric, Mat::Felt][rng.below(4)];
    let deep = rng.range(1.0, 1.35);
    let high_s = rng.range(0.56, 0.72);
    let w = hull.out_at(mid_t, 0.8) * rng.range(0.56, 0.78);
    let long = hull.long * rng.range(0.16, 0.26);
    let fwd = p3(-side.y, side.x, 0.0);
    let at = |u: f64, v: f64| p2(o.x + side.x * u + fwd.x * v, o.y + side.y * u + fwd.y * v);
    let runs: Vec<Vec<V2>> = match p[4] {
        0 => vec![vec![at(-w, -long), at(-w, long)]],
        1 => vec![vec![at(w, -long), at(-w, -long), at(-w, long)]],
        2 => vec![vec![at(w, long), at(w, -long), at(-w, -long), at(-w, long)]],
        _ => vec![vec![at(-w, -long), at(-w, long)], vec![at(w, long), at(w, -long)]],
    };
    for run in runs.iter() {
        // Cut the corners into small steps so the seat turns smoothly.
        let mut line: Vec<V2> = Vec::new();
        for i in 1..run.len() {
            let steps = max(2.0, (dist2(run[i - 1], run[i]) / 0.25).floor()) as usize;
            for k in 0..steps {
                let t = k as f64 / steps as f64;
                line.push(p2(lerp(run[i - 1].x, run[i].x, t), lerp(run[i - 1].y, run[i].y, t)));
            }
        }
        line.push(run[run.len() - 1]);
        m.tint = 10;
        banquette(m, &line, 0.0, deep, high_s, seat_mat, true, rng);
        m.tint = was;
        things += line.len() / 6;
    }
    // The low table between the runs, a plinth of planks.
    let c = at(0.0, 0.0);
    m.el(Kind::Furniture, "plinth table");
    m.tint = -10;
    let (tw, td) = (min(w * 0.9, 1.5), min(long * 0.9, 1.0));
    for k in 0..4 {
        let u = lerp(-tw, tw - tw * 0.5, k as f64 / 3.0);
        let q0 = at(u, -td);
        let q1 = at(u, td);
        let l = along(q0, q1);
        m.block(f.wood, &l, 0.0, l.l, -tw * 0.5 + 0.01, tw * 0.5 - 0.01, 0.3, 0.38);
    }
    m.block(f.dark, &along(at(-tw, -td), at(tw, -td)), 0.0, 2.0 * tw, -0.04, 0.0, 0.0, 0.32);
    m.block(f.dark, &along(at(-tw, td), at(tw, td)), 0.0, 2.0 * tw, 0.0, 0.04, 0.0, 0.32);
    m.tint = was;
    let fr = m.frame;
    m.place(c.x, c.y, 0.38, rng.range(0.0, 3.0));
    decor::books(m, -0.3, 0.1, 0.0, 0.0, 0.14, rng);
    decor::food(m, 0.3, 0.1, 0.0, rng);
    m.frame = fr;
    things += 8;
    // A rug under the whole group.
    shag(m, c.x, c.y, 0.014, w * 1.4, long * 1.5, Mat::Rug, rng.next() % 9999);

    // ------------------------------------------- a table to eat at, by the eye
    let eat_t = rng.range(0.74, 0.86);
    let (eo, eside, _) = hull.frame(eat_t);
    let efwd = p3(-eside.y, eside.x, 0.0);
    let seats = 4 + 2 * rng.below(3);
    let tl = 0.62 * (seats as f64 / 2.0);
    if hull.out_at(eat_t, 0.8) > tl * 0.5 + 1.0 {
        let fr = m.frame;
        let q = p2(eo.x - efwd.x * 0.5 - eside.x * 0.5, eo.y - efwd.y * 0.5 - eside.y * 0.5);
        m.place(q.x, q.y, 0.0, angle(efwd.y, efwd.x));
        let laid = rng.chance(0.6);
        dining(m, 1.0, tl, &f, look, laid, rng);
        m.frame = fr;
        things += seats * 2;
    }

    // -------------------------------------------------- plants and lamps
    for i in 0..5 {
        let s = rng.range(0.08, 0.95);
        let (o, side, _) = hull.frame(s);
        let u = (if rng.chance(0.5) { 1.0 } else { -1.0 }) * (hull.out_at(s, 0.6) - rng.range(0.5, 1.2));
        if abs(u) < 0.5 {
            continue;
        }
        plant(m, &f, o.x + side.x * u, o.y + side.y * u, 0.0, rng.range(0.7, 1.9), [1, 2, 0, 1, 2][i]);
        things += 1;
    }
    m.el(Kind::Ornament, "hull lamp");
    for b in bays.iter() {
        if b.over == 5 {
            continue;
        }
        for sgn in [-1.0, 1.0] {
            let s = (b.t0 + b.t1) / 2.0;
            let q = hull.world(s, if sgn > 0.0 { PI * 0.22 } else { PI * 0.78 }, -depth - 0.02);
            m.lathe(Mat::Lamp, q.x, q.y, &[(0.0, q.z - 0.04), (0.09, q.z - 0.02), (0.09, q.z)], 10, 0.0, TAU, 1);
            things += 1;
        }
    }

    // --------------------------------------------------- what is measured
    let mut low = high;
    for i in 0..30 {
        let s = (i as f64 + 0.5) / 30.0;
        let w = hull.out_at(s, 1.2);
        // Over the walking floor, which is the part not under the shelves.
        let mut z = 0.2;
        while z < high {
            if hull.out_at(s, z) < w - 0.6 {
                break;
            }
            z += 0.05;
        }
        low = min(low, z);
    }
    m.check("pods.head", low, 2.286, false);
    m.check("room.height", low, 2.134, false);
    m.check("room.glazing", if area > 0.0 { glass / area } else { 0.0 }, 0.08, false);
    m.check("pods.ways", if p[6] == 2 { 2.0 } else { 1.0 }, 2.0, false);
    let mut tests: Vec<(&'static str, bool)> = Vec::new();
    tests.push(("Two ways out", p[6] == 2));
    tests.push(("Daylight worth the name", glass / max(area, 1.0) > 0.08));
    tests.push(("A head's room down the whole hull", low > 2.28));
    tests.push(("Seats for six or more", area > 30.0));
    tests.push(("Somewhere to eat", hull.out_at(eat_t, 0.8) > tl * 0.5 + 1.0));
    tests.push(("Walls that hold more than paint", things > 40));
    tests.push(("More than one bay in the hull", bays.len() > 2));
    let good = tests.iter().filter(|t| t.1).count();
    let mut line = format!("{} of {} passed", good, tests.len());
    for q in tests.iter() {
        if !q.1 {
            line.push_str("; not: ");
            line.push_str(q.0);
        }
    }
    m.fact("Would somebody want it", line);
    GRAMMAR.describe(m, &p);
    m.fact("Hull", format!("{} m long, {} m across, {} m high, {} frames", hull.long as i64, (2.0 * hull.rx) as i64, high as i64, n));
    m.fact("Small things", format!("{}", things));
    let _ = night;
    // Seen from just inside the way in, down the hull to the great window.
    let far = hull.frame(0.92).0;
    m.fact("View", format!("{},{},{},{},{},{},{}", near.x - 0.6, near.y + 1.6, 1.62, far.x, far.y, high * 0.42, 76.0));
    high
}
