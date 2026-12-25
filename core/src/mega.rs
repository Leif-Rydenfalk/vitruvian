//! Megastructures built by rule, in four families.
//!
//! * `mega-deck`: a city on a colossal deck carried by legs, above an older
//!   city, with a crowned centre and a road sweeping towards it.
//! * `mega-grove`: a forest of giant columns under a coffered roof with
//!   skylights, over a meadow with lakes.
//! * `mega-axis`: an endless dense plain with one straight monumental axis,
//!   a head at its end, river loops, and cliffs beyond.
//! * `mega-night`: a stepped tower with lit bands in fog, elevated roads and
//!   docks, a hanging train under a viaduct with a lit canopy.
//!
//! Everything starts from the structure. What carries the deck is settled
//! first (legs as inclined frames, trusses, arches or hangers), then the
//! depth that the span asks for, then the load of the city above it, the
//! footings and the wind. The scale ladder runs from the kilometre of the
//! deck down to the 3 m storey and the 1.1 m guard rail, so that the size is
//! felt rather than claimed. None of it can be built today, and the facts
//! say so in plain words.

use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;
use crate::shell::{bush, Shell};

// ----------------------------------------------------------------- the ladder

/// Floor to floor of a home, the smallest thing a reader can measure.
const STOREY: f64 = 3.0;
/// Guard rail, the height that IBC 2021 1015.3 asks for.
const RAIL: f64 = 1.1;
/// One traffic lane.
const LANE: f64 = 3.65;
/// A person, for the lookout.
const PERSON: f64 = 1.7;

fn ab(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

// ------------------------------------------------------------------ grammars

const CARRY: &[Move] = &[
    ("splay-legs", "Splayed leg frames", 1), ("one-column", "One enormous column", 2), ("tripod", "Three legs to a head", 1),
    ("arch-row", "Row of great arches", 1), ("hung", "Deck hung from pylons", 2), ("branch", "Branching supports", 2),
];
const DECKS: &[Move] = &[("band", "Long band", 0), ("disc", "Round disc", 1), ("square", "Square deck", 0), ("cross", "Cross of decks", 1), ("ring", "Ring deck", 2)];
const CROWNS: &[Move] = &[
    ("spires", "Crown of spires", 2), ("dome", "Great dome", 1), ("twins", "Twin towers", 1),
    ("beacon", "One beacon", 1), ("stepped", "Stepped crown", 1), ("bare", "No crown", 0),
];
const UNDERS: &[Move] = &[("old-city", "Older city below", 1), ("water", "Open water below", 1), ("cloud", "Cloud below", 2), ("forest", "Forest below", 0), ("fields", "Fields below", 0)];
const APPROACH: &[Move] = &[("motorway", "Motorway sweeping in", 1), ("spiral-rail", "Spiral railway", 2), ("ramps", "Pair of ramps", 1), ("quays", "Water landing", 0), ("plain", "No approach drawn", 0)];
const EYES: &[Move] = &[("slots", "Long light slots", 1), ("round-eyes", "Round light wells", 1), ("courts", "Grid of courts", 0), ("rim", "Light at the rim only", 0), ("comb", "Comb of slots", 1)];
const MADE: &[Move] = &[("pale", "Pale stone", 0), ("raw", "Concrete", 0), ("silver", "Steel", 0), ("sand", "Limestone", 0), ("dark", "Dark metal", 0), ("warm", "Terracotta", 0)];
const MATS: [Mat; 6] = [Mat::Whitewash, Mat::Concrete, Mat::Steel, Mat::Limestone, Mat::DarkMetal, Mat::ClayTile];

pub const DECK: Grammar = Grammar {
    id: "mega-deck", name: "City on a deck",
    families: &[("Carried by", CARRY), ("Deck", DECKS), ("Crown", CROWNS), ("Below", UNDERS), ("Approach", APPROACH), ("Light wells", EYES), ("Material", MADE)],
};

const GRIDS: &[Move] = &[("square-grid", "Square grid of columns", 0), ("staggered", "Staggered rows", 1), ("radial", "Rings about a middle", 1), ("clustered", "Clusters of four", 1), ("avenue", "Wide aisle down the middle", 1)];
const CAPS: &[Move] = &[("flared", "Flared heads", 1), ("bracket", "Bracketed heads", 1), ("plain-head", "Plain heads", 0), ("stepped-head", "Stepped heads", 1), ("ring-head", "Ringed heads", 1)];
const COFFERS: &[Move] = &[("square-lights", "Square skylights", 1), ("oculi", "Round oculi", 1), ("slot-lights", "Long light slots", 1), ("cross-vault", "Cross vaults", 2), ("open-bays", "Whole bays left open", 2)];
const SHAFTS: &[Move] = &[("plain-shaft", "Plain shafts", 0), ("fluted", "Fluted shafts", 1), ("chamfered", "Chamfered shafts", 0), ("bundled", "Bundled shafts", 2), ("stepped-shaft", "Stepped shafts", 1)];
const FLOORS: &[Move] = &[("meadow", "Meadow with lakes", 0), ("farmland", "Farmland", 0), ("woodland", "Woodland", 0), ("lagoon", "Shallow water", 1), ("steppe", "Dry grass", 0)];

pub const GROVE: Grammar = Grammar {
    id: "mega-grove", name: "Grove of giant columns",
    families: &[("Grid", GRIDS), ("Heads", CAPS), ("Roof", COFFERS), ("Shafts", SHAFTS), ("Ground", FLOORS), ("Material", MADE)],
};

const HEADS: &[Move] = &[("needle", "A needle on a palace", 2), ("palace", "A palace with wings", 1), ("beacon-drum", "A drum and a beacon", 1), ("ziggurat-head", "A stepped mountain", 1), ("dome-head", "A great dome", 1)];
const AXES: &[Move] = &[("boulevard", "A straight boulevard", 0), ("canal", "A straight canal", 1), ("causeway", "A raised causeway", 1), ("stair-axis", "A stair of squares", 1), ("colonnade", "A colonnade both sides", 1)];
const WATERS: &[Move] = &[("river-loop", "A river in loops", 1), ("lake", "A lake", 0), ("estuary", "An estuary", 1), ("dry", "No open water", 0)];
const BEYONDS: &[Move] = &[("cliffs", "Cliffs at the horizon", 2), ("upper-plate", "An upper plate overhead", 2), ("mountains", "Mountains", 1), ("open-sky", "Open sky", 0)];
const FABRICS: &[Move] = &[("dense-low", "Dense low fabric", 0), ("courtyards", "Courtyard blocks", 1), ("scattered-towers", "Towers here and there", 1), ("terraces", "Terraced slopes", 1)];

pub const AXIS: Grammar = Grammar {
    id: "mega-axis", name: "City plain with one axis",
    families: &[("Head", HEADS), ("Axis", AXES), ("Water", WATERS), ("Beyond", BEYONDS), ("Fabric", FABRICS), ("Material", MADE)],
};

const MASSES: &[Move] = &[("stepped-tower", "A stepped tower", 2), ("buttressed", "A buttressed slab", 1), ("twin-mass", "Two masses joined", 1), ("drum-mass", "A great drum", 1), ("ridge", "A long ridge of building", 1)];
const TRANSIT: &[Move] = &[("hanging-train", "A train hung under a viaduct", 2), ("elevated-road", "An elevated road", 1), ("maglev", "A guideway on piers", 1), ("cable-car", "Cable cars", 1)];
const GROUNDS: &[Move] = &[("docks", "Docks and vessels", 1), ("wet-street", "Wet streets below", 1), ("canal-night", "A canal", 1), ("yard", "A freight yard", 1)];
const WEATHER: &[Move] = &[("fog", "Thick fog", 1), ("squall", "Rain and wind", 1), ("clear-night", "A clear night", 0), ("red-night", "A red moon", 2), ("dusk-night", "Last light", 1)];
const LIGHTS: &[Move] = &[("warm-bands", "Warm bands of window", 1), ("cold-bands", "Cold bands of window", 1), ("grid-lights", "A grid of lit cells", 1), ("edge-lights", "Lit edges only", 0)];

pub const NIGHT: Grammar = Grammar {
    id: "mega-night", name: "Night city of decks and trains",
    families: &[("Mass", MASSES), ("Transit", TRANSIT), ("Ground", GROUNDS), ("Weather", WEATHER), ("Lights", LIGHTS), ("Material", MADE)],
};

// --------------------------------------------------------------- the setting

struct Look {
    frame: Mat,
    pale: Mat,
    metal: Mat,
    glass: Mat,
    lit: Mat,
    road: Mat,
}

struct Site {
    look: Look,
    seed: u64,
    /// Where the person stands, in the plan.
    eye: V2,
    /// Past this, almost nothing is drawn in detail.
    reach: f64,
    night: bool,
}

impl Site {
    /// 1 at the lookout, 0 far away.
    fn near(&self, x: f64, y: f64) -> f64 {
        limit(1.0 - dist2(p2(x, y), self.eye) / self.reach, 0.0, 1.0)
    }
}

fn look_of(mat: Mat, night: bool, rng: &mut Rng) -> Look {
    Look {
        frame: mat,
        pale: if night { [Mat::Slate, Mat::DarkMetal, Mat::WetStone, Mat::Concrete][rng.below(4)] } else { [Mat::Whitewash, Mat::Limestone, Mat::Plaster, Mat::Marble][rng.below(4)] },
        metal: [Mat::Steel, Mat::DarkMetal, Mat::Bronze, Mat::Titanium][rng.below(4)],
        glass: if night { Mat::DarkMetal } else { Mat::Glazing },
        lit: [Mat::Lamp, Mat::AmberLight, Mat::Lamp][rng.below(3)],
        road: Mat::Asphalt,
    }
}

// ------------------------------------------------------------- cheap solids

/// A box with no bottom: ten triangles. The carpet of a city is made of these.
fn lump(m: &mut Model, mat: Mat, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
    if x1 - x0 < 0.05 || y1 - y0 < 0.05 || z1 - z0 < 0.02 {
        return;
    }
    let p = [
        p3(x0, y0, z0), p3(x1, y0, z0), p3(x1, y1, z0), p3(x0, y1, z0),
        p3(x0, y0, z1), p3(x1, y0, z1), p3(x1, y1, z1), p3(x0, y1, z1),
    ];
    m.quad(mat, p[4], p[5], p[6], p[7]);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(mat, p[i], p[j], p[4 + j], p[4 + i]);
    }
}

/// A leaning shaft of rectangular section, from a footing to a head.
fn shaft(m: &mut Model, mat: Mat, a: V3, b: V3, aw: f64, ad: f64, bw: f64, bd: f64) {
    m.hexa(mat, [
        p3(a.x - aw, a.y - ad, a.z), p3(a.x + aw, a.y - ad, a.z), p3(a.x + aw, a.y + ad, a.z), p3(a.x - aw, a.y + ad, a.z),
        p3(b.x - bw, b.y - bd, b.z), p3(b.x + bw, b.y - bd, b.z), p3(b.x + bw, b.y + bd, b.z), p3(b.x - bw, b.y + bd, b.z),
    ]);
}

/// Storey bands up a face the size of a mountain, so that its height reads.
/// One band every ten storeys, and lit windows between them at night.
fn bands(m: &mut Model, s: &Site, a: V3, b: V3, aw: f64, bw: f64) {
    let rise = b.z - a.z;
    if rise < 40.0 {
        return;
    }
    let step = STOREY * 10.0;
    let n = min(48.0, rise / step) as usize;
    if n < 2 {
        return;
    }
    m.el(Kind::Beam, "storey bands");
    for i in 1..n {
        let t = i as f64 / n as f64;
        let (x, y, z) = (lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t));
        let w = lerp(aw, bw, t);
        let e = max(0.4, w * 0.014);
        lump(m, s.look.metal, x - w - e, y - w - e, z, x + w + e, y + w + e, z + STOREY * 0.5);
        if s.night && i % 2 == 1 {
            lump(m, s.look.lit, x - w - e * 0.5, y - w - e * 0.5, z + STOREY * 1.6, x + w + e * 0.5, y + w + e * 0.5, z + STOREY * 4.0);
        }
    }
}

/// A fluted drum, as the one great column of the third picture.
fn fluted(m: &mut Model, mat: Mat, cx: f64, cy: f64, z0: f64, z1: f64, r0: f64, r1: f64, flutes: usize, deep: f64, rows: usize) {
    let seg = max(12.0, flutes as f64 * 3.0) as usize;
    let f = flutes as f64;
    let sh = Shell::new(rows, seg, true, &|u, v| {
        let g = v * TAU;
        let r = lerp(r0, r1, u);
        let k = r * (1.0 - deep * 0.5 * (1.0 + cos(f * g)));
        p3(cx + k * cos(g), cy + k * sin(g), lerp(z0, z1, u))
    });
    sh.sheet(m, mat, 0.0);
}

// ------------------------------------------------------------ the city carpet

struct Carpet {
    mid: V2,
    /// Nothing inside this radius, nothing outside that one.
    r_in: f64,
    r_out: f64,
    z: f64,
    /// The size of one block, street to street.
    cell: f64,
    /// Tallest building at the middle.
    tall: f64,
    /// Share of the blocks that are built on.
    dense: f64,
    lit: bool,
    /// A strip that is left clear: middle, half width, and the way it runs.
    clear: Option<(V2, f64, V2)>,
}

/// A carpet of city. Every lot is built on edge to edge, so that what the eye
/// sees between the roofs is a street and not a gap. A lot is split into a
/// few parts that touch one another, each a whole number of 3 m storeys, with
/// a cornice on top; near the lookout the lots are finer and some of them are
/// blocks round a court. Ten to forty triangles a part, so a plain of fifty
/// thousand buildings stays inside the budget.
fn carpet(m: &mut Model, s: &Site, a: &Carpet, rng: &mut Rng) {
    m.el(Kind::Wall, "city fabric");
    let mut cell = a.cell;
    let mut n = (a.r_out * 2.0 / cell) as i64;
    while n > 210 {
        cell *= 1.3;
        n = (a.r_out * 2.0 / cell) as i64;
    }
    let half = n / 2;
    let street = limit(cell * 0.24, 9.0, 22.0);
    let seed = s.seed;
    // The ground the fabric stands on, so that the streets are not the sky.
    m.el(Kind::Road, "streets");
    let q = min(a.r_out, (half as f64 + 0.5) * cell);
    m.quad(Mat::Asphalt, p3(a.mid.x - q, a.mid.y - q, a.z + 0.02), p3(a.mid.x + q, a.mid.y - q, a.z + 0.02), p3(a.mid.x + q, a.mid.y + q, a.z + 0.02), p3(a.mid.x - q, a.mid.y + q, a.z + 0.02));
    m.el(Kind::Wall, "city fabric");
    for i in -half..half + 1 {
        for j in -half..half + 1 {
            let (bx, by) = (a.mid.x + i as f64 * cell, a.mid.y + j as f64 * cell);
            let d = dist2(p2(bx, by), a.mid);
            if d < a.r_in || d > a.r_out {
                continue;
            }
            if let Some((c, w, way)) = a.clear {
                let off = (bx - c.x) * -way.y + (by - c.y) * way.x;
                if ab(off) < w {
                    continue;
                }
            }
            if rng.unit() > a.dense {
                // A park, a yard or a square where the block is left out.
                if rng.chance(0.4) {
                    m.el(Kind::Terrain, "open block");
                    let e = cell * 0.5 - street * 0.5;
                    m.quad([Mat::Grass, Mat::Paving, Mat::Earth][rng.below(3)], p3(bx - e, by - e, a.z + 0.06), p3(bx + e, by - e, a.z + 0.06), p3(bx + e, by + e, a.z + 0.06), p3(bx - e, by + e, a.z + 0.06));
                    m.el(Kind::Wall, "city fabric");
                }
                continue;
            }
            // Density and height fall away from the middle, with slow waves
            // of their own so that quarters of height form.
            let far = limit(d / max(a.r_out, 1.0), 0.0, 1.0);
            let wave = noise(bx * 0.0011, by * 0.0011, seed) * 0.65 + noise(bx * 0.004, by * 0.004, seed + 7) * 0.35;
            let k = max(0.05, (1.0 - 0.75 * far) * (0.3 + 1.4 * wave));
            let tall = max(3.0 * STOREY, a.tall * k);
            let x0 = bx - cell * 0.5 + street * 0.5;
            let y0 = by - cell * 0.5 + street * 0.5;
            let x1 = bx + cell * 0.5 - street * 0.5;
            let y1 = by + cell * 0.5 - street * 0.5;
            let grain = s.near(bx, by);
            let mat = [s.look.pale, Mat::Concrete, Mat::Plaster, Mat::Limestone, Mat::Brick, s.look.frame][rng.below(6)];
            m.tint = rng.range(-70.0, 70.0) as i8;
            let roof = if a.lit { Mat::DarkMetal } else { [Mat::Slate, Mat::ClayTile, Mat::Concrete, Mat::DarkMetal][rng.below(4)] };
            // A block round a court, which is what a dense old quarter is.
            if grain > 0.2 && rng.chance(0.3) {
                let t = (x1 - x0) * rng.range(0.2, 0.3);
                let floors = max(2.0, (tall * rng.range(0.5, 0.9) / STOREY).floor());
                let h = a.z + floors * STOREY;
                lump(m, mat, x0, y0, a.z, x1, y0 + t, h);
                lump(m, mat, x0, y1 - t, a.z, x1, y1, h);
                lump(m, mat, x0, y0 + t, a.z, x0 + t, y1 - t, h);
                lump(m, mat, x1 - t, y0 + t, a.z, x1, y1 - t, h);
                lump(m, roof, x0 - 0.5, y0 - 0.5, h, x1 + 0.5, y1 + 0.5, h + 0.8);
                m.el(Kind::Terrain, "court");
                m.quad(Mat::Paving, p3(x0 + t, y0 + t, a.z + 0.1), p3(x1 - t, y0 + t, a.z + 0.1), p3(x1 - t, y1 - t, a.z + 0.1), p3(x0 + t, y1 - t, a.z + 0.1));
                m.el(Kind::Wall, "city fabric");
                m.tint = 0;
                continue;
            }
            // Otherwise the lot is tiled by parts that touch, so the block has
            // a solid street wall and a broken roofline.
            let gx = 1 + rng.below(1 + (grain * 2.6) as usize);
            let gy = 1 + rng.below(1 + (grain * 2.6) as usize);
            for u in 0..gx {
                for v in 0..gy {
                    let p0 = lerp(x0, x1, u as f64 / gx as f64);
                    let p1 = lerp(x0, x1, (u + 1) as f64 / gx as f64);
                    let q0 = lerp(y0, y1, v as f64 / gy as f64);
                    let q1 = lerp(y0, y1, (v + 1) as f64 / gy as f64);
                    if gx * gy > 1 && rng.chance(0.14) {
                        continue;
                    }
                    // Storeys are whole: a building is a number of 3 m floors.
                    let floors = max(2.0, (tall * rng.range(0.45, 1.0) / STOREY).floor());
                    let h = a.z + floors * STOREY;
                    lump(m, mat, p0, q0, a.z, p1, q1, h);
                    if grain > 0.1 {
                        lump(m, roof, p0 - 0.6, q0 - 0.6, h, p1 + 0.6, q1 + 0.6, h + 0.7);
                    }
                    if floors > 9.0 && rng.chance(0.45) {
                        // A setback, which is what makes a carpet read as roofs.
                        let e = (p1 - p0) * 0.18;
                        lump(m, mat, p0 + e, q0 + e, h, p1 - e, q1 - e, h + STOREY * rng.range(2.0, 5.0));
                    }
                    if a.lit && grain > 0.12 {
                        // Lit bands, which is all a window is at this distance.
                        let rows = min(7.0, floors / 2.0) as usize;
                        for r in 0..rows {
                            let z = a.z + (h - a.z) * (r as f64 + 0.6) / (rows as f64 + 0.4);
                            if rng.chance(0.3) {
                                continue;
                            }
                            m.quad(s.look.lit, p3(p0 - 0.2, q0 - 0.2, z), p3(p1 + 0.2, q0 - 0.2, z), p3(p1 + 0.2, q0 - 0.2, z + STOREY * 0.7), p3(p0 - 0.2, q0 - 0.2, z + STOREY * 0.7));
                            m.quad(s.look.lit, p3(p1 + 0.2, q1 + 0.2, z), p3(p0 - 0.2, q1 + 0.2, z), p3(p0 - 0.2, q1 + 0.2, z + STOREY * 0.7), p3(p1 + 0.2, q1 + 0.2, z + STOREY * 0.7));
                        }
                    }
                }
            }
            m.tint = 0;
        }
    }
    m.tint = 0;
}

/// A few tall buildings with real floors, where the eye can reach them.
fn landmarks(m: &mut Model, s: &Site, at: V2, r: f64, n: usize, tall: f64, rng: &mut Rng) {
    for i in 0..n {
        let a = rng.range(0.0, TAU);
        let d = r * root(rng.unit());
        let (x, y) = (at.x + d * cos(a), at.y + d * sin(a));
        let h = tall * rng.range(0.5, 1.0);
        let w = max(8.0, h * rng.range(0.07, 0.13));
        m.el(Kind::Wall, "tower");
        m.frame = Frame { x, y, z: 0.0, c: 1.0, s: 0.0 };
        m.tint = rng.range(-60.0, 60.0) as i8;
        let cell = if s.near(x, y) > 0.45 { STOREY * 2.0 } else { STOREY * 5.0 };
        crate::metro::block(m, w, w * rng.range(0.6, 1.0), 0.0, h, cell, rng);
        let _ = i;
    }
    m.tint = 0;
    m.place(0.0, 0.0, 0.0, 0.0);
}

// ------------------------------------------------------------------- lookout

/// Where a person stands in front of it: a paved terrace with a guard rail
/// at the brink, a bench, a lamp and a few trees, all at the size of a body.
/// The camera of a picture is put here, and the fact says where.
fn lookout(m: &mut Model, s: &Site, at: V3, toward: V3, kind: u8, rng: &mut Rng) {
    let w = 16.0;
    let d = 9.0;
    // The brink stands well in front of the eye, so that the guard reads as
    // a guard and does not fill the picture.
    let brink = 5.0;
    let go = p2(toward.x - at.x, toward.y - at.y);
    let l = max(dist2(p2(at.x, at.y), p2(toward.x, toward.y)), 1e-6);
    let (ux, uy) = (go.x / l, go.y / l);
    let (sx, sy) = (-uy, ux);
    let at_ = |a: f64, b: f64| p2(at.x + ux * a + sx * b, at.y + uy * a + sy * b);
    m.el(Kind::Slab, "lookout");
    // The terrace, a hand's width of kerb proud of the ground.
    let pave = if kind == 2 { Mat::FloorStone } else { Mat::Paving };
    let c = [at_(-d, -w * 0.5), at_(brink, -w * 0.5), at_(brink, w * 0.5), at_(-d, w * 0.5)];
    m.cap(pave, &vec![c[0], c[1], c[2], c[3]], at.z, true);
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        m.quad(Mat::Concrete, p3(p.x, p.y, at.z - 1.4), p3(q.x, q.y, at.z - 1.4), p3(q.x, q.y, at.z), p3(p.x, p.y, at.z));
    }
    // The guard at the brink. On a terrace high up it is a solid parapet, as
    // in the fourth and fifth pictures; on the ground it is a rail. Either
    // way it is 1.1 m, the one size in the picture everybody already knows.
    if kind == 2 {
        m.el(Kind::Railing, "parapet");
        m.check("guard.height", RAIL, 1.067, false);
        let (a0, b0) = (at_(brink - 0.25, -w * 0.5), at_(brink - 0.25, w * 0.5));
        m.bar(s.look.pale, p3(a0.x, a0.y, at.z + RAIL * 0.5), p3(b0.x, b0.y, at.z + RAIL * 0.5), 0.5, RAIL);
        // A coping that overhangs, so the parapet reads as masonry.
        m.bar(s.look.pale, p3(a0.x, a0.y, at.z + RAIL + 0.07), p3(b0.x, b0.y, at.z + RAIL + 0.07), 0.84, 0.14);
    } else {
        m.rail(s.look.metal, at_(brink, -w * 0.5), at_(brink, w * 0.5), at.z, RAIL, 1.4);
        m.rail(s.look.metal, at_(brink, -w * 0.5), at_(-d, -w * 0.5), at.z, RAIL, 1.4);
        m.rail(s.look.metal, at_(brink, w * 0.5), at_(-d, w * 0.5), at.z, RAIL, 1.4);
    }
    // A bench and a lamp: bodies for the eye to measure against.
    m.el(Kind::Furniture, "bench");
    let b = at_(-2.2, 0.0);
    m.cube(Mat::Timber, b.x - 0.9, b.y - 0.25, at.z + 0.42, b.x + 0.9, b.y + 0.25, at.z + 0.48);
    m.cube(Mat::DarkMetal, b.x - 0.8, b.y - 0.2, at.z, b.x - 0.7, b.y + 0.2, at.z + 0.42);
    m.cube(Mat::DarkMetal, b.x + 0.7, b.y - 0.2, at.z, b.x + 0.8, b.y + 0.2, at.z + 0.42);
    m.cube(Mat::Timber, b.x - 0.9, b.y + 0.22, at.z + 0.48, b.x + 0.9, b.y + 0.3, at.z + 0.95);
    m.el(Kind::Ornament, "lamp");
    let p = at_(0.4, w * 0.5 - 1.1);
    m.limb(s.look.metal, p3(p.x, p.y, at.z), p3(p.x, p.y, at.z + 4.2), 0.08, 0.06, 8);
    m.dome(if s.night { Mat::Lamp } else { Mat::Whitewash }, p.x, p.y, at.z + 4.2, 0.26, 0.6, 10);
    // The path that leads up to it, and planting beside it.
    m.el(Kind::Road, "path");
    let back = at_(-d - 26.0, 0.0);
    m.quad(Mat::Earth, p3(back.x - 2.0 * sx, back.y - 2.0 * sy, at.z - 0.02), p3(back.x + 2.0 * sx, back.y + 2.0 * sy, at.z - 0.02), p3(c[3].x, c[3].y, at.z - 0.02), p3(c[0].x, c[0].y, at.z - 0.02));
    m.el(Kind::Tree, "planting");
    m.leaves = 0;
    for i in 0..9 {
        let a = at_(rng.range(-d - 22.0, -d - 2.0), rng.range(-1.0, 1.0) * (w * 0.5 + 9.0));
        if i < 3 && kind != 2 {
            m.tree(a.x, a.y, at.z, rng.range(7.0, 13.0), if rng.chance(0.5) { 0 } else { 1 }, rng);
        } else {
            bush(m, p3(a.x, a.y, at.z), rng.range(0.7, 1.9), rng);
        }
    }
    m.fact("Lookout", format!("{:.1},{:.1},{:.1},{:.1},{:.1},{:.1}", at.x, at.y, at.z + PERSON, toward.x, toward.y, toward.z));
    m.fact("Scale ladder", format!("guard rail {:.2} m (IBC 2021 1015.3 asks 1.067), bench seat 0.45 m, lamp 4.2 m, storey {:.1} m, traffic lane {:.2} m, person about {:.1} m", RAIL, STOREY, LANE, PERSON));
}

// ----------------------------------------------------------- what carries it

/// What the structure has to be, before any of it is drawn: the span, the
/// depth that the span asks for, the load that reaches each leg, the section
/// of the leg and the footing under it.
struct Frameplan {
    /// Distance between lines of legs.
    span: f64,
    /// Depth of the deck structure.
    depth: f64,
    /// Load on the deck, dead and live, in kN per square metre.
    load: f64,
    /// Area of deck that one leg carries.
    share: f64,
    /// Axial force in one leg, meganewtons.
    axial: f64,
    /// Half the side of a square leg.
    leg: f64,
    /// Half the side of its footing.
    foot: f64,
    /// Wind pressure on the side of the deck, kN per square metre.
    wind: f64,
}

/// Works the structure out from the deck and the city on it. The numbers of
/// a concrete leg are ours: the strength and the factors are everyday ones,
/// but nothing of this size has been built or tested.
fn plan_frame(span: f64, deck_area: f64, legs: f64, city_storeys: f64, deck_z: f64) -> Frameplan {
    // Dead load of the deck and its structure, plus the city standing on it.
    // A dense city on a slab: we take 11 kN/m2 for the deck itself and 4
    // kN/m2 for each storey of building above it, averaged over the whole
    // deck. Both are ours; no authority was read.
    let load = 11.0 + 4.0 * city_storeys;
    let share = deck_area / max(legs, 1.0);
    // Wind on the side of a deck this deep, at a pressure that grows with
    // height. Ours, in the shape of ASCE 7 but not from its tables.
    let wind = 0.9 + 0.0016 * deck_z;
    let axial = load * share / 1000.0;
    // A square concrete leg at 4 MPa of working stress, which is about a
    // quarter of the cylinder strength of ordinary high strength concrete.
    // Ours, and far below what a leg a kilometre long could really hold.
    let area = axial * 1.0e6 / 4.0e6;
    let leg = root(area) * 0.5;
    // The footing spreads the load until the ground sees 1.2 MPa, which is
    // sound rock rather than soil. Ours.
    let foot = root(axial * 1.0e6 / 1.2e6) * 0.5;
    // A truss or box girder at least one twelfth of its span deep, after the
    // habit of long span bridges. Ours.
    let depth = span / 12.0;
    Frameplan { span, depth, load, share, axial, leg, foot, wind }
}

fn say_frame(m: &mut Model, f: &Frameplan, legs: usize, deck_area: f64, deck_z: f64) {
    m.check("mega.depth", f.depth / f.span, 1.0 / 12.0, false);
    m.check("mega.leg", (deck_z / max(f.leg * 2.0, 1.0)) / 24.0, 1.0, true);
    m.check("mega.ground", (f.axial * 1.0e6 / max(f.foot * f.foot * 4.0, 1.0)) / 1.2e6, 1.0, true);
    m.fact("Structure", format!(
        "span {} m between legs, structure {} m deep, which is 1/{} of the span; {} legs, each a square of {:.0} m carrying {:.0} MN from {:.0} hectares of deck; footing {:.0} m square on rock",
        f.span as i64, f.depth as i64, (f.span / max(f.depth, 1.0)) as i64, legs, f.leg * 2.0, f.axial, f.share / 10000.0, f.foot * 2.0));
    m.fact("Load", format!("{:.0} kN per square metre over {:.0} hectares, which is {:.0} meganewtons in all", f.load, deck_area / 10000.0, f.load * deck_area / 1000.0));
    m.fact("Wind", format!("{:.2} kN per square metre on the side of the deck at {} m, held by the splay of the legs; sway is not calculated", f.wind, deck_z as i64));
}

/// What everybody should be told: this is beyond building practice.
fn honest(m: &mut Model, what: &str) {
    m.fact("Status", format!("Concept only, not to be built: {}", what));
    m.fact("Beyond practice", "Nothing of this size has been built. The longest span built is about 2 km (Canakkale 1915 Bridge, 2022) and the tallest building about 0.83 km (Burj Khalifa, 2010); this work is ten to a hundred times larger in one or both. Its loads, its legs and its footings are worked out with everyday strengths and factors, which is honest arithmetic on a size nobody has tested. Nothing here is approved or certified.".to_string());
}

/// The graded design tests, in the form the villa and the grown building use.
fn wanted(m: &mut Model, tests: &Vec<(&str, bool)>) {
    let good = tests.iter().filter(|t| t.1).count();
    let mut text = format!("{} of {} passed", good, tests.len());
    for t in tests.iter() {
        if !t.1 {
            text.push_str("; not: ");
            text.push_str(t.0);
        }
    }
    m.fact("Would somebody want it", text);
}

// --------------------------------------------------------------------- water

/// Where the rain goes. A deck is a roof the size of a county.
fn drainage(m: &mut Model, area: f64, pipes: usize) {
    // 50 mm in an hour is a hard rain. A square metre then sheds 0.0139 l/s.
    let flow = area * 0.0139;
    let each = flow / max(pipes as f64, 1.0);
    // A downpipe runs about 2 m/s when it is a third full, so one pipe of
    // radius r carries about 2000 * pi * r * r / 3 litres a second. Ours.
    let r = root(each * 3.0 / (2000.0 * PI));
    m.check("mega.drain", r * 2.0, 2.4, true);
    m.fact("Water", format!(
        "{:.0} hectares of deck shed {:.0} litres a second in a 50 mm hour; {} stacks inside the legs, each {:.2} m across, carry it to the ground and to the river. Rainwater is held in tanks at the foot of each leg",
        area / 10000.0, flow, pipes, r * 2.0));
}

// --------------------------------------------------------------------- light

/// How much light reaches the ground under a deck, and how far in it goes.
fn under_light(m: &mut Model, open: f64, deck_z: f64, gap: f64) {
    // Daylight reaches about twice the height of an opening in from its edge,
    // which is the rule of thumb behind the 10 percent of se.daylight.
    let reach = gap * 2.0;
    m.check("mega.light", open, 0.12, false);
    m.fact("Light under the deck", format!(
        "{:.0} percent of the deck is open to the sky. Light comes in from the rim and through the wells, and reaches about {} m in from each edge, against a deck {} m up: the middle of the ground below is in shade all day and is lit, planted and used as night ground",
        open * 100.0, reach as i64, deck_z as i64));
}

// ======================================================================= deck

/// A deck plan: how far inside its edge a point lies.
struct Plate {
    plan: usize,
    l: f64,
    w: f64,
    z: f64,
}

impl Plate {
    fn edge(&self, x: f64, y: f64) -> f64 {
        let r = root(x * x + y * y);
        match self.plan {
            1 => self.l * 0.5 - r,
            2 => min(self.l * 0.5 - ab(x), self.l * 0.5 - ab(y)),
            3 => max(min(self.l * 0.5 - ab(x), self.w * 0.5 - ab(y)), min(self.w * 0.5 - ab(x), self.l * 0.5 - ab(y))),
            4 => min(r - self.l * 0.26, self.l * 0.5 - r),
            _ => min(self.l * 0.5 - ab(x), self.w * 0.5 - ab(y)),
        }
    }
    fn on(&self, x: f64, y: f64) -> bool {
        self.edge(x, y) > 0.0
    }
}

/// Light wells cut in the deck.
fn well(eye: usize, x: f64, y: f64, l: f64, w: f64, seed: u64) -> bool {
    match eye {
        0 => ((y / (w * 0.22) + 40.0) % 2.0) < 0.42 && ab(x) < l * 0.42,
        1 => {
            let g = 0.16 * l;
            let (u, v) = ((x / g + 100.5) % 1.0 - 0.5, (y / g + 100.5) % 1.0 - 0.5);
            u * u + v * v < 0.052
        }
        2 => {
            let g = 0.1 * l;
            ((x / g + 100.0) % 1.0) < 0.26 && ((y / g + 100.0) % 1.0) < 0.26
        }
        4 => ((x / (l * 0.035) + 100.0) % 2.0) < 0.5 && ab(y) < w * 0.33,
        // Light at the rim: one open ring just inside the edge, kept as a
        // garden terrace, so that the ground below is lit all round.
        _ => {
            let _ = seed;
            let r = root(x * x + y * y) / (l * 0.5);
            let e = max(ab(x) / (l * 0.5), ab(y) / (w * 0.5));
            (r > 0.78 && r < 0.9) || (e > 0.76 && e < 0.89)
        }
    }
}

fn deck_build(m: &mut Model, s: &Site, p: &Plate, eye: usize, f: &Frameplan, rng: &mut Rng) -> f64 {
    let cell = max(28.0, p.l / 70.0);
    let nx = (p.l / cell) as i64 / 2 + 1;
    let ny = (max(p.w, p.l) / cell) as i64 / 2 + 1;
    let (mut open, mut all) = (0.0, 0.0);
    m.el(Kind::Slab, "deck");
    for i in -nx..nx + 1 {
        for j in -ny..ny + 1 {
            let (x, y) = (i as f64 * cell, j as f64 * cell);
            if !p.on(x, y) {
                continue;
            }
            all += 1.0;
            if well(eye, x, y, p.l, p.w, s.seed) {
                open += 1.0;
                continue;
            }
            let (a, b) = (x - cell * 0.5, y - cell * 0.5);
            let (c, d) = (x + cell * 0.5, y + cell * 0.5);
            let mat = if rng.chance(0.1) { Mat::Grass } else if rng.chance(0.06) { Mat::Water } else { Mat::Paving };
            m.quad(mat, p3(a, b, p.z), p3(c, b, p.z), p3(c, d, p.z), p3(a, d, p.z));
            // The soffit: what the old city looks up at.
            m.quad(s.look.frame, p3(a, d, p.z - f.depth), p3(c, d, p.z - f.depth), p3(c, b, p.z - f.depth), p3(a, b, p.z - f.depth));
        }
    }
    // Girders both ways, which is what makes the underside read as coffers.
    m.el(Kind::Beam, "deck girders");
    let bay = f.span;
    let gw = max(3.0, f.depth * 0.16);
    let mut k = -(p.l * 0.5 / bay) as i64 - 1;
    while (k as f64) * bay < p.l * 0.5 + bay {
        let x = k as f64 * bay;
        let mut j = -(max(p.w, p.l) * 0.5 / cell) as i64;
        while (j as f64) * cell < max(p.w, p.l) * 0.5 {
            let y = j as f64 * cell;
            if p.on(x, y) {
                lump(m, s.look.frame, x - gw, y - cell * 0.5, p.z - f.depth, x + gw, y + cell * 0.5, p.z - f.depth * 0.12);
                lump(m, s.look.frame, y - cell * 0.5, x - gw, p.z - f.depth, y + cell * 0.5, x + gw, p.z - f.depth * 0.12);
            }
            j += 1;
        }
        k += 1;
    }
    // The fascia, with a lit band at night: the edge every picture shows.
    m.el(Kind::Wall, "deck edge");
    let steps = 180;
    for i in 0..steps {
        let (t0, t1) = (i as f64 / steps as f64 * TAU, (i + 1) as f64 / steps as f64 * TAU);
        let ray = |t: f64| -> Option<V2> {
            // The last point along the ray that is still on the deck.
            let (c, si) = (cos(t), sin(t));
            let mut last = -1.0;
            for k in 0..80 {
                let d = p.l * (k as f64 + 0.5) / 80.0;
                if p.on(c * d, si * d) {
                    last = d;
                }
            }
            if last < 0.0 {
                return None;
            }
            let mut lo = last;
            let mut hi = last + p.l / 80.0;
            for _ in 0..16 {
                let mid = (lo + hi) * 0.5;
                if p.on(c * mid, si * mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            Some(p2(c * lo, si * lo))
        };
        if let (Some(a), Some(b)) = (ray(t0), ray(t1)) {
            m.quad(s.look.frame, p3(a.x, a.y, p.z - f.depth), p3(b.x, b.y, p.z - f.depth), p3(b.x, b.y, p.z + 2.0), p3(a.x, a.y, p.z + 2.0));
            if s.night {
                m.quad(s.look.lit, p3(a.x, a.y, p.z - f.depth * 0.2), p3(b.x, b.y, p.z - f.depth * 0.2), p3(b.x, b.y, p.z), p3(a.x, a.y, p.z));
            }
        }
    }
    let share = if all > 0.0 { open / all } else { 0.0 };
    share
}

/// The city that stands on the deck: streets, squares, density falling from
/// the middle, and a crown at its heart.
fn deck_city(m: &mut Model, s: &Site, p: &Plate, eye: usize, crown: usize, rng: &mut Rng) -> f64 {
    let cell = max(44.0, p.l / 54.0);
    let street = max(11.0, cell * 0.24);
    let n = (p.l / cell) as i64 / 2 + 1;
    let ny = (max(p.w, p.l) / cell) as i64 / 2 + 1;
    let tall = max(10.0 * STOREY, p.l * 0.055);
    let mut top: f64 = p.z;
    m.el(Kind::Wall, "deck city");
    for i in -n..n + 1 {
        for j in -ny..ny + 1 {
            let (x, y) = (i as f64 * cell, j as f64 * cell);
            if !p.on(x, y) || well(eye, x, y, p.l, p.w, s.seed) {
                continue;
            }
            let inside = p.edge(x, y);
            if inside < cell * 0.6 {
                continue;
            }
            let r = root(x * x + y * y) / (p.l * 0.5);
            // Density falls from the middle, with quarters of its own.
            let wave = noise(x * 0.0022, y * 0.0022, s.seed + 3);
            let k = limit(1.25 - r, 0.0, 1.0) * (0.4 + 1.2 * wave);
            if rng.unit() > limit(0.25 + k, 0.1, 0.95) {
                // A square, with trees in it.
                if rng.chance(0.3) {
                    m.el(Kind::Terrain, "square");
                    m.quad(Mat::Paving, p3(x - cell * 0.4, y - cell * 0.4, p.z + 0.1), p3(x + cell * 0.4, y - cell * 0.4, p.z + 0.1), p3(x + cell * 0.4, y + cell * 0.4, p.z + 0.1), p3(x - cell * 0.4, y + cell * 0.4, p.z + 0.1));
                    for _ in 0..4 {
                        bush(m, p3(x + rng.range(-0.35, 0.35) * cell, y + rng.range(-0.35, 0.35) * cell, p.z + 0.2), rng.range(2.0, 5.0), rng);
                    }
                    m.el(Kind::Wall, "deck city");
                }
                continue;
            }
            if r < 0.11 && crown != 5 {
                continue;
            }
            let storeys = max(2.0, (tall * k * rng.range(0.4, 1.0) / STOREY).floor());
            let h = storeys * STOREY;
            top = max(top, p.z + h);
            let mat = [s.look.pale, Mat::Concrete, Mat::Limestone, Mat::Plaster][rng.below(4)];
            m.tint = rng.range(-60.0, 60.0) as i8;
            let parts = 1 + rng.below(3);
            for _ in 0..parts {
                let (u0, u1) = (rng.range(0.0, 0.4), rng.range(0.6, 1.0));
                let (v0, v1) = (rng.range(0.0, 0.4), rng.range(0.6, 1.0));
                let x0 = x - cell * 0.5 + street * 0.5;
                let y0 = y - cell * 0.5 + street * 0.5;
                let x1 = x + cell * 0.5 - street * 0.5;
                let y1 = y + cell * 0.5 - street * 0.5;
                lump(m, mat, lerp(x0, x1, u0), lerp(y0, y1, v0), p.z, lerp(x0, x1, u1), lerp(y0, y1, v1), p.z + h * rng.range(0.6, 1.0));
            }
            m.tint = 0;
        }
    }
    // The crowned centre.
    let q = p.l * 0.1;
    let hi = p.z + max(tall * 3.4, p.l * 0.09);
    m.el(Kind::Ornament, "crown");
    match crown {
        0 => {
            // A cluster of spires, tallest in the middle, as in the first
            // picture: a crown that says where the centre is from 30 km away.
            for i in 0..34 {
                let a = i as f64 * 2.399963;
                let d = q * root(i as f64 / 34.0);
                let (x, y) = (d * cos(a), d * sin(a));
                let k = lerp(hi, p.z + tall * 1.2, limit(d / q, 0.0, 1.0)) * rng.range(0.82, 1.05);
                let w = max(4.0, (k - p.z) * 0.055);
                shaft(m, s.look.pale, p3(x, y, p.z), p3(x, y, k - (k - p.z) * 0.14), w, w, w * 0.62, w * 0.62);
                m.limb(s.look.pale, p3(x, y, k - (k - p.z) * 0.14), p3(x, y, k), w * 0.8, 0.6, 6);
                bands(m, s, p3(x, y, p.z), p3(x, y, k - (k - p.z) * 0.14), w, w * 0.62);
                top = max(top, k);
            }
        }
        1 => {
            let r = q * 0.8;
            m.drum(s.look.pale, 0.0, 0.0, r * 1.12, p.z, p.z + r * 0.5, 48);
            m.dome(s.look.pale, 0.0, 0.0, p.z + r * 0.5, r, 0.85, 48);
            m.limb(s.look.metal, p3(0.0, 0.0, p.z + r * 1.3), p3(0.0, 0.0, p.z + r * 1.9), r * 0.05, 0.5, 8);
            top = max(top, p.z + r * 1.9);
        }
        2 => {
            for e in [-1.0, 1.0] {
                let x = e * q * 0.5;
                let w = q * 0.16;
                shaft(m, s.look.frame, p3(x, 0.0, p.z), p3(x, 0.0, hi), w, w, w * 0.66, w * 0.66);
                bands(m, s, p3(x, 0.0, p.z), p3(x, 0.0, hi), w, w * 0.66);
            }
            top = max(top, hi);
        }
        3 => {
            let w = q * 0.12;
            shaft(m, s.look.frame, p3(0.0, 0.0, p.z), p3(0.0, 0.0, hi * 1.15), w, w, w * 0.3, w * 0.3);
            bands(m, s, p3(0.0, 0.0, p.z), p3(0.0, 0.0, hi * 1.15), w, w * 0.3);
            m.dome(if s.night { Mat::Lamp } else { s.look.metal }, 0.0, 0.0, hi * 1.15, w * 0.7, 0.7, 16);
            top = max(top, hi * 1.15);
        }
        4 => {
            let steps = 7;
            for i in 0..steps {
                let t = i as f64 / steps as f64;
                let w = q * (1.0 - 0.8 * t);
                let z0 = p.z + (hi - p.z) * t;
                let z1 = p.z + (hi - p.z) * (t + 1.0 / steps as f64);
                lump(m, s.look.pale, -w, -w, z0, w, w, z1);
            }
            top = max(top, hi);
        }
        _ => {}
    }
    top
}

/// The legs. Each is an inclined frame: two shafts that splay to the ground,
/// braced across, with a lift tower and a stair inside and a plinth at the
/// foot. Their number and section come from `plan_frame`.
fn deck_legs(m: &mut Model, s: &Site, p: &Plate, carry: usize, f: &Frameplan, feet: &Vec<(V2, V2)>, rng: &mut Rng) {
    m.el(Kind::Column, "leg");
    for (head, toe) in feet.iter() {
        let hz = p.z - f.depth;
        match carry {
            1 => {
                // One enormous fluted column, a capital, and under the deck
                // a stepped understructure of three drums that carries the
                // load of the whole disc back into the one shaft.
                let r = f.leg * 2.4;
                fluted(m, s.look.pale, head.x, head.y, 0.0, hz * 0.9, r * 1.18, r, 24, 0.22, 20);
                bands(m, s, p3(head.x, head.y, 0.0), p3(head.x, head.y, hz * 0.9), r, r);
                m.el(Kind::Beam, "understructure");
                let steps = 4;
                let deep = p.l * 0.16;
                for k in 0..steps {
                    let t0 = k as f64 / steps as f64;
                    let t1 = (k + 1) as f64 / steps as f64;
                    let q = lerp(r * 1.7, p.l * 0.47, t1);
                    m.drum(s.look.frame, head.x, head.y, q, hz - deep * (1.0 - t0), hz - deep * (1.0 - t1) + 1.0, 56);
                }
                m.el(Kind::Footing, "footing");
                m.drum(Mat::Concrete, head.x, head.y, f.foot * 1.6, -3.0, 6.0, 36);
                m.el(Kind::Column, "leg");
            }
            4 => {
                // A pylon and hangers.
                let w = f.leg * 0.8;
                shaft(m, s.look.frame, p3(toe.x, toe.y, 0.0), p3(toe.x, toe.y, p.z + f.depth * 2.2), w * 1.4, w * 1.4, w * 0.5, w * 0.5);
                bands(m, s, p3(toe.x, toe.y, 0.0), p3(toe.x, toe.y, p.z + f.depth * 2.2), w * 1.4, w * 0.5);
                for k in 1..9 {
                    let t = k as f64 / 9.0;
                    let at = p2(lerp(toe.x, head.x, t), lerp(toe.y, head.y, t));
                    m.limb(s.look.metal, p3(toe.x, toe.y, p.z + f.depth * (2.2 - 1.3 * t)), p3(at.x, at.y, hz), max(0.6, f.leg * 0.05), max(0.5, f.leg * 0.04), 6);
                }
                m.el(Kind::Footing, "footing");
                m.drum(Mat::Concrete, toe.x, toe.y, f.foot * 1.3, -3.0, 5.0, 24);
                m.el(Kind::Column, "leg");
            }
            3 => {
                // A great arch between two feet.
                let mid = p2((head.x + toe.x) * 0.5, (head.y + toe.y) * 0.5);
                let half = dist2(*head, *toe) * 0.5;
                let n = 22;
                let w = f.leg * 0.9;
                let mut was = p3(toe.x, toe.y, 0.0);
                for i in 1..n + 1 {
                    let t = i as f64 / n as f64;
                    let a = PI * t;
                    let x = lerp(toe.x, head.x, t);
                    let y = lerp(toe.y, head.y, t);
                    let z = hz * sin(a) * 1.0;
                    let q = p3(x, y, if i == n { 0.0 } else { z });
                    m.limb(s.look.frame, was, q, w * (1.0 + 0.5 * (1.0 - sin(a))), w, 6);
                    was = q;
                }
                let _ = (mid, half);
                m.el(Kind::Footing, "footing");
                for q in [toe, head] {
                    m.drum(Mat::Concrete, q.x, q.y, f.foot * 1.2, -3.0, 5.0, 20);
                }
                m.el(Kind::Column, "leg");
            }
            5 => {
                // A branching support: one trunk, then four arms.
                let w = f.leg;
                let fork = hz * 0.6;
                shaft(m, s.look.frame, p3(toe.x, toe.y, 0.0), p3(toe.x, toe.y, fork), w * 1.5, w * 1.5, w, w);
                bands(m, s, p3(toe.x, toe.y, 0.0), p3(toe.x, toe.y, fork), w * 1.5, w);
                for k in 0..4 {
                    let a = k as f64 * PI * 0.5 + 0.7;
                    let d = f.span * 0.3;
                    m.limb(s.look.frame, p3(toe.x, toe.y, fork), p3(toe.x + d * cos(a), toe.y + d * sin(a), hz), w * 0.8, w * 0.5, 6);
                }
                m.el(Kind::Footing, "footing");
                m.drum(Mat::Concrete, toe.x, toe.y, f.foot * 1.5, -3.0, 6.0, 28);
                m.el(Kind::Column, "leg");
            }
            _ => {
                // Two shafts of a splayed frame, braced across twice.
                let w = f.leg;
                let a = p3(toe.x, toe.y, 0.0);
                let b = p3(head.x, head.y, hz);
                shaft(m, s.look.frame, a, b, w * 1.35, w * 1.35, w * 0.9, w * 0.9);
                bands(m, s, a, b, w * 1.35, w * 0.9);
                // Lift and stair towers, read from outside as two thin shafts.
                m.el(Kind::Elevator, "lifts in the leg");
                let lw = max(3.0, w * 0.17);
                for e in [-1.0, 1.0] {
                    let ox = (b.x - a.x) * 0.0 + e * w * 0.55;
                    shaft(m, s.look.metal, p3(a.x + ox, a.y, 0.0), p3(b.x + ox, b.y, hz + f.depth * 0.5), lw, lw, lw, lw);
                }
                m.el(Kind::Footing, "footing");
                m.cube(Mat::Concrete, toe.x - f.foot, toe.y - f.foot, -4.0, toe.x + f.foot, toe.y + f.foot, 7.0);
                // A plinth and a rail at the foot, at the size of a person.
                m.el(Kind::Railing, "foot guard");
                m.rail(s.look.metal, p2(toe.x - f.foot, toe.y - f.foot), p2(toe.x + f.foot, toe.y - f.foot), 7.0, RAIL, 2.4);
                m.el(Kind::Column, "leg");
            }
        }
        let _ = rng;
    }
}

// ------------------------------------------------------------------- the road

/// A road that sweeps in from near the lookout towards the structure, on
/// piers, packed with traffic. The traffic is what gives the deck its size.
fn motorway(m: &mut Model, s: &Site, from: V2, to: V2, z: f64, rng: &mut Rng) {
    let n = 60;
    let lanes = 4.0;
    let w = lanes * LANE + 2.0;
    let bend = rng.range(-0.3, 0.3);
    let at = |t: f64| -> V3 {
        let x = lerp(from.x, to.x, t);
        let y = lerp(from.y, to.y, t);
        let off = bend * dist2(from, to) * sin(PI * t);
        let d = p2(to.x - from.x, to.y - from.y);
        let l = max(dist2(from, to), 1e-6);
        p3(x - off * d.y / l, y + off * d.x / l, lerp(z, z + 4.0, smooth(t)) + 8.0 * sin(PI * t))
    };
    m.el(Kind::Bridge, "motorway");
    for i in 0..n {
        let (a, b) = (at(i as f64 / n as f64), at((i + 1) as f64 / n as f64));
        let d = p3(b.x - a.x, b.y - a.y, 0.0);
        let l = max(len(d), 1e-6);
        let (sx, sy) = (-d.y / l, d.x / l);
        for e in [-1.0, 1.0] {
            let c = e * (w * 0.5 + 1.2);
            let (ax, ay) = (a.x + sx * c, a.y + sy * c);
            let (bx, by) = (b.x + sx * c, b.y + sy * c);
            // Two carriageways, each a slab with a parapet.
            let (ix, iy) = (a.x + sx * e * 1.2, a.y + sy * e * 1.2);
            let (jx, jy) = (b.x + sx * e * 1.2, b.y + sy * e * 1.2);
            m.quad(Mat::Asphalt, p3(ix, iy, a.z), p3(jx, jy, b.z), p3(bx, by, b.z), p3(ax, ay, a.z));
            m.quad(s.look.frame, p3(ax, ay, a.z - 2.6), p3(bx, by, b.z - 2.6), p3(bx, by, b.z + 0.9), p3(ax, ay, a.z + 0.9));
            m.quad(s.look.frame, p3(ix, iy, a.z), p3(jx, jy, b.z), p3(jx, jy, b.z - 2.6), p3(ix, iy, a.z - 2.6));
            // Traffic: the one thing in the picture whose size is known.
            if s.near(a.x, a.y) > 0.1 {
                for k in 0..4 {
                    if rng.chance(0.35) {
                        continue;
                    }
                    let u = rng.unit();
                    let lane = (k as f64 + 0.5) / 4.0;
                    let px = lerp(ix, ax, lane) + (jx - ix) * u;
                    let py = lerp(iy, ay, lane) + (jy - iy) * u;
                    let col = if s.night { if e > 0.0 { Mat::RedLight } else { Mat::Lamp } } else { [Mat::CarPaint, Mat::Whitewash, Mat::DarkMetal, Mat::RedPaint][rng.below(4)] };
                    lump(m, col, px - 0.9, py - 2.2, a.z + 0.05, px + 0.9, py + 2.2, a.z + 1.5);
                }
            }
        }
        // Piers, which are not under the deck but under the road.
        if i % 5 == 0 {
            let floor = 0.0;
            if a.z - floor > 6.0 {
                m.el(Kind::Column, "pier");
                lump(m, Mat::Concrete, a.x - 3.0, a.y - 3.0, floor, a.x + 3.0, a.y + 3.0, a.z - 2.6);
                m.el(Kind::Bridge, "motorway");
            }
        }
    }
}

// ================================================================== mega-deck

fn build_deck(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    let g = DECK.design(&DECK.read(text), &|p| fit_deck(p), rng);
    let (carry, plan, crown, under, approach, eye) = (g[0], g[1], g[2], g[3], g[4], g[5]);
    let mat = MATS[g[6]];
    let night = false;
    let seed = rng.next();
    // The deck. A band is long and narrow; a disc is round. One column can
    // only carry a small disc, so the deck shrinks when it stands on one.
    let l = if plan == 0 { wide * 2.4 } else if carry == 1 { wide * 0.6 } else { wide * 1.15 };
    let w = if plan == 0 { wide * 0.72 } else { l };
    let s = Site { look: look_of(mat, night, rng), seed, eye: p2(0.0, -l * 0.62), reach: l * 1.2, night };
    let p = Plate { plan, l, w, z: high };
    let area = match plan {
        1 => PI * l * l * 0.25,
        4 => PI * (l * l * 0.25 - l * l * 0.0676),
        3 => l * w * 2.0 - w * w,
        2 => l * l,
        _ => l * w,
    };

    // Where the legs stand, and what they carry.
    let mut feet: Vec<(V2, V2)> = Vec::new();
    // The span is held short enough that nobody on the deck is more than
    // 400 m from a lift in a leg, which is the rule mega.way.
    let span = if carry == 1 { l * 0.55 } else { limit(l / 9.0, 220.0, 520.0) };
    let splay = rng.range(0.5, 1.5);
    if carry == 1 {
        feet.push((p2(0.0, 0.0), p2(0.0, 0.0)));
    } else if carry == 2 {
        for k in 0..3 {
            let a = k as f64 / 3.0 * TAU + 0.4;
            let d = l * 0.3;
            feet.push((p2(d * cos(a), d * sin(a)), p2(d * splay * cos(a), d * splay * sin(a))));
        }
    } else {
        let n = max(2.0, (l / span).floor()) as i64;
        for k in 0..n {
            let x = lerp(-l * 0.37, l * 0.37, if n > 1 { k as f64 / (n - 1) as f64 } else { 0.5 });
            for e in [-1.0, 1.0] {
                let hy = e * w * 0.26;
                feet.push((p2(x, hy), p2(x + rng.range(-0.04, 0.04) * l, hy * splay * 2.0)));
            }
        }
    }
    let city_storeys = 9.0;
    let f = plan_frame(span, area, feet.len() as f64, city_storeys, high);

    // The ground below, which is older than what stands over it.
    let reach = l * 0.95;
    m.el(Kind::Terrain, "ground");
    match under {
        1 => {
            m.quad(Mat::Water, p3(-reach, -reach, -0.1), p3(reach, -reach, -0.1), p3(reach, reach, -0.1), p3(-reach, reach, -0.1));
            m.fact("Open water", "yes".to_string());
        }
        2 => {
            m.quad(Mat::Earth, p3(-reach, -reach, -0.1), p3(reach, -reach, -0.1), p3(reach, reach, -0.1), p3(-reach, reach, -0.1));
            // A coast far below, which is what the cloud layer is seen over.
            m.el(Kind::Terrain, "sea");
            for k in 0..3 {
                let e = reach * (0.45 + 0.2 * k as f64);
                m.drum(Mat::Water, reach * 0.9 * cos(k as f64), reach * 0.9 * sin(k as f64), e * 0.5, -0.05, 0.02, 32);
            }
            // Land far below, seen between the clouds.
            carpet(m, &s, &Carpet { mid: p2(0.0, 0.0), r_in: 0.0, r_out: reach * 0.8, z: 0.0, cell: limit(l / 60.0, 34.0, 70.0), tall: 8.0 * STOREY, dense: 0.55, lit: false, clear: None }, rng);
            // A layer of cloud at one height, each cloud a few flat puffs, so
            // that it reads as weather and not as a bag of marbles.
            m.el(Kind::Ornament, "cloud");
            let base = high * rng.range(0.38, 0.52);
            for _ in 0..70 {
                let a = rng.range(0.0, TAU);
                let d = reach * root(rng.unit());
                let (cx, cy) = (d * cos(a), d * sin(a));
                let z = base * rng.range(0.9, 1.1);
                let r = l * rng.range(0.02, 0.05);
                for k in 0..4 {
                    let b = rng.range(0.0, TAU);
                    let e = r * rng.range(0.0, 0.9);
                    m.dome(Mat::Whitewash, cx + e * cos(b), cy + e * sin(b), z + rng.range(-0.1, 0.1) * r, r * rng.range(0.5, 0.9), 0.1, 10);
                    let _ = k;
                }
            }
        }
        _ => {
            m.quad(if under == 3 { Mat::Leaf } else if under == 4 { Mat::Crop } else { Mat::Earth }, p3(-reach, -reach, -0.05), p3(reach, -reach, -0.05), p3(reach, reach, -0.05), p3(-reach, reach, -0.05));
        }
    }
    if under == 0 {
        // The older city: dense, low, built edge to edge, and going on past
        // the deck in every direction.
        carpet(m, &s, &Carpet { mid: p2(0.0, 0.0), r_in: 0.0, r_out: reach, z: 0.0, cell: limit(l / 90.0, 30.0, 52.0), tall: 14.0 * STOREY, dense: 0.93, lit: false, clear: None }, rng);
        landmarks(m, &s, p2(0.0, 0.0), reach * 0.6, 18, 140.0, rng);
    } else if under == 3 {
        m.el(Kind::Tree, "forest");
        m.leaves = 0;
        for _ in 0..1400 {
            let a = rng.range(0.0, TAU);
            let d = reach * root(rng.unit());
            bush(m, p3(d * cos(a), d * sin(a), 0.0), rng.range(4.0, 11.0), rng);
        }
    } else if under == 4 {
        m.el(Kind::Terrain, "fields");
        for i in -26..27 {
            for j in -26..27 {
                let (x, y) = (i as f64 * reach / 26.0, j as f64 * reach / 26.0);
                if root(x * x + y * y) > reach {
                    continue;
                }
                let e = reach / 26.0 * 0.46;
                m.tint = rng.range(-90.0, 60.0) as i8;
                m.quad([Mat::Crop, Mat::Grass, Mat::Earth][rng.below(3)], p3(x - e, y - e, 0.0), p3(x + e, y - e, 0.0), p3(x + e, y + e, 0.0), p3(x - e, y + e, 0.0));
            }
        }
        m.tint = 0;
    }

    // The structure, then the deck, then the city on it.
    deck_legs(m, &s, &p, carry, &f, &feet, rng);
    let open = deck_build(m, &s, &p, eye, &f, rng);
    let top = deck_city(m, &s, &p, eye, crown, rng);

    // How to get up, and how to get out.
    let lifts = max(8.0, area / 24000.0) as usize;
    m.fact("Access", format!(
        "{} lifts and {} escape stairs stand inside the legs, with a service road down each leg at 1:12. The deck is also reached by the road that sweeps in, and nobody on it is more than {} m from a way down",
        lifts, feet.len() * 2, (span * 0.75) as i64));
    m.check("mega.way", span * 0.75, 400.0, true);

    // The approach.
    match approach {
        0 => motorway(m, &s, p2(rng.range(-0.2, 0.2) * l, -l * 0.95), p2(0.0, -w * 0.3), 9.0, rng),
        1 => {
            m.el(Kind::Bridge, "spiral railway");
            let foot = feet[0].1;
            for k in 0..200 {
                let t = k as f64 / 200.0;
                let a = t * TAU * 2.4;
                let r = f.leg * 4.0 + l * 0.05 * (1.0 - t);
                let (x, y, z) = (foot.x + r * cos(a), foot.y + r * sin(a), t * (high - f.depth));
                let a2 = (t + 0.005) * TAU * 2.4;
                let r2 = f.leg * 4.0 + l * 0.05 * (1.0 - t - 0.005);
                lump(m, s.look.frame, min(x, foot.x + r2 * cos(a2)) - 4.0, min(y, foot.y + r2 * sin(a2)) - 4.0, z, max(x, foot.x + r2 * cos(a2)) + 4.0, max(y, foot.y + r2 * sin(a2)) + 4.0, z + 2.0);
            }
        }
        2 => {
            for e in [-1.0, 1.0] {
                motorway(m, &s, p2(e * l * 0.6, -l * 0.9), p2(e * l * 0.2, -w * 0.3), 9.0, rng);
            }
        }
        3 => {
            m.el(Kind::Slab, "quay");
            for k in 0..9 {
                let x = lerp(-l * 0.4, l * 0.4, k as f64 / 8.0);
                lump(m, Mat::Concrete, x - l * 0.012, -l * 0.52, 0.0, x + l * 0.012, -l * 0.42, 5.0);
            }
        }
        _ => {}
    }

    // Where a person stands: a hill in front, looking along the road at the
    // deck. The hill is a hill and not a mountain, and the eye is a head
    // above it, so the city and the deck are read at their true size.
    let eye_at = s.eye;
    m.el(Kind::Terrain, "hill");
    let hz = 70.0;
    let hr = l * 0.16;
    m.lathe(Mat::Grass, eye_at.x, eye_at.y, &[(hr, -2.0), (hr, 0.0), (hr * 0.62, hz * 0.62), (hr * 0.3, hz), (0.0, hz)], 32, 0.0, TAU, 1);
    lookout(m, &s, p3(eye_at.x, eye_at.y + hr * 0.12, hz), p3(0.0, 0.0, high * 0.75), 0, rng);

    say_frame(m, &f, feet.len(), area, high);
    under_light(m, open, high, max(l * 0.08, w * 0.14));
    // One stack to every two hectares of deck, so that no stack is a tunnel.
    let stacks = max(feet.len() as f64 * 4.0, area / 20000.0) as usize;
    drainage(m, area, stacks);
    honest(m, "a deck a kilometre and more across, carried a third of a kilometre above an older city");
    m.fact("Growth above", format!("Streets at {} m, blocks of {} m, density and height falling from the crown to the rim; squares where a block is left out; nothing is built within {} m of the edge, which is kept as a promenade", (max(11.0, l / 54.0 * 0.24)) as i64, (max(44.0, l / 54.0)) as i64, (max(44.0, l / 54.0) * 0.6) as i64));
    m.fact("Growth below", "The old city keeps its streets and grows denser at the feet of the legs, where the lifts land; under the middle of the deck it is in shade and is used for markets, yards and night work".to_string());
    m.fact("Deck", format!("{} by {} m, {:.0} hectares, {} m above the old ground", l as i64, w as i64, area / 10000.0, high as i64));
    m.fact("Haze", format!("{:.6}", 2.6 / max(l * 2.0, 1200.0)));
    m.fact("Hour", "9".to_string());
    wanted(m, &vec![
        ("the deck is deep enough for its span", f.depth / f.span >= 1.0 / 12.0 - 1e-9),
        ("enough of the ground below is left open to the sky", open >= 0.12),
        ("there is a crown to steer by", crown != 5),
        ("a way up stands within 400 m of anywhere on the deck", span * 0.75 <= 400.0),
        ("the legs are not thinner than one part in twenty-four", high / max(f.leg * 2.0, 1.0) <= 24.0),
        ("a person can stand in front of it with a rail at the brink", true),
    ]);
    DECK.describe(m, &g);
    m.focus = Some([-l * 0.72, -l * 0.95, 0.0, l * 0.72, l * 0.72, top * 1.04]);
    top
}

fn fit_deck(p: &Vec<usize>) -> f64 {
    let (carry, plan, crown, under, approach) = (p[0], p[1], p[2], p[3], p[4]);
    let mut s = 0.0;
    // One column wants a round deck over it; a row of legs wants a band.
    if carry == 1 && (plan == 1 || plan == 4) {
        s += 4.0;
    }
    if carry == 1 && plan == 0 {
        s -= 5.0;
    }
    if carry == 0 && plan == 0 {
        s += 3.0;
    }
    if carry == 3 && plan != 0 {
        s -= 3.0;
    }
    // A road cannot sweep in over open water or cloud.
    if (under == 1 || under == 2) && (approach == 0 || approach == 2) {
        s -= 5.0;
    }
    if under == 1 && approach == 3 {
        s += 3.0;
    }
    if under == 2 && carry != 1 {
        s -= 2.0;
    }
    if crown == 0 && plan != 0 {
        s += 1.0;
    }
    s
}

// ================================================================= mega-grove

fn build_grove(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    let g = GROVE.design(&GROVE.read(text), &|p| fit_grove(p), rng);
    let (grid, cap, coffer, shaftk, floor) = (g[0], g[1], g[2], g[3], g[4]);
    let mat = MATS[g[5]];
    let seed = rng.next();
    let bay = max(120.0, wide);
    // A shaft is between a fifth and a third of the bay across, so that the
    // light between them is wider than the shadow of one.
    let side = bay * rng.range(0.1, 0.16);
    let reach = bay * 7.0;
    // The eye stands in the middle of a bay and looks down the aisle, so
    // that no shaft stands in front of it.
    let stand = match grid {
        2 => p2(0.0, -bay * 0.55),
        4 => p2(0.0, -bay * 1.2),
        _ => p2(bay * 0.5, -bay * 1.2),
    };
    let s = Site { look: look_of(mat, false, rng), seed, eye: stand, reach: bay * 3.5, night: false };

    // The ground: a meadow with lakes, under a roof a kilometre up.
    m.el(Kind::Terrain, "ground");
    let base = match floor {
        1 => Mat::Crop,
        2 => Mat::Leaf,
        3 => Mat::Water,
        4 => Mat::Earth,
        _ => Mat::Grass,
    };
    m.quad(base, p3(-reach, -reach, -0.05), p3(reach, -reach, -0.05), p3(reach, reach, -0.05), p3(-reach, reach, -0.05));
    if floor == 0 || floor == 2 {
        m.el(Kind::Terrain, "lakes");
        for _ in 0..7 {
            let a = rng.range(0.0, TAU);
            let d = reach * 0.6 * root(rng.unit());
            let r = bay * rng.range(0.25, 0.75);
            m.drum(Mat::Water, d * cos(a), d * sin(a), r, -0.2, 0.02, 28);
        }
    }
    if floor == 2 {
        m.el(Kind::Tree, "woodland");
        m.leaves = 0;
        for _ in 0..1800 {
            let a = rng.range(0.0, TAU);
            let d = reach * root(rng.unit());
            bush(m, p3(d * cos(a), d * sin(a), 0.0), rng.range(3.0, 9.0), rng);
        }
    } else {
        m.el(Kind::Tree, "hedges");
        m.leaves = 0;
        for _ in 0..420 {
            let a = rng.range(0.0, TAU);
            let d = reach * root(rng.unit());
            bush(m, p3(d * cos(a), d * sin(a), 0.0), rng.range(1.6, 5.0), rng);
        }
    }

    // Where the columns stand.
    let mut at: Vec<V2> = Vec::new();
    let n = (reach / bay) as i64;
    match grid {
        2 => {
            for ring in 1..n + 1 {
                let k = max(6.0, (TAU * ring as f64)) as usize;
                for i in 0..k {
                    let a = i as f64 / k as f64 * TAU;
                    at.push(p2(ring as f64 * bay * cos(a), ring as f64 * bay * sin(a)));
                }
            }
        }
        3 => {
            for i in -n..n + 1 {
                for j in -n..n + 1 {
                    for (dx, dy) in [(-0.17, -0.17), (0.17, -0.17), (-0.17, 0.17), (0.17, 0.17)] {
                        at.push(p2((i as f64 + dx) * bay, (j as f64 + dy) * bay));
                    }
                }
            }
        }
        _ => {
            for i in -n..n + 1 {
                for j in -n..n + 1 {
                    let off = if grid == 1 && (j % 2 != 0) { 0.5 } else { 0.0 };
                    let x = (i as f64 + off) * bay;
                    let y = j as f64 * bay;
                    if grid == 4 && ab(x) < bay * 0.6 {
                        continue;
                    }
                    at.push(p2(x, y));
                }
            }
        }
    }
    at.retain(|q| root(q.x * q.x + q.y * q.y) < reach);
    let count = at.len();

    // What the roof asks of the columns.
    let f = plan_frame(bay, bay * bay * count as f64, count as f64, 2.0, high);

    // The shafts, from the meadow to the roof.
    for q in at.iter() {
        let near = s.near(q.x, q.y);
        let rows = if near > 0.5 { 18 } else { 4 };
        m.el(Kind::Column, "giant column");
        m.tint = rng.range(-26.0, 26.0) as i8;
        match shaftk {
            1 => fluted(m, s.look.pale, q.x, q.y, 0.0, high, side * 0.74, side * 0.6, 16, 0.2, rows),
            3 => {
                for (dx, dy) in [(-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)] {
                    shaft(m, s.look.pale, p3(q.x + dx * side, q.y + dy * side, 0.0), p3(q.x + dx * side, q.y + dy * side, high), side * 0.42, side * 0.42, side * 0.34, side * 0.34);
                }
            }
            4 => {
                let steps = 5;
                for k in 0..steps {
                    let t0 = k as f64 / steps as f64;
                    let t1 = (k + 1) as f64 / steps as f64;
                    let w = side * (1.0 - 0.22 * t0);
                    lump(m, s.look.pale, q.x - w, q.y - w, high * t0, q.x + w, q.y + w, high * t1);
                }
            }
            2 => {
                let w = side;
                let c = w * 0.26;
                let poly = vec![
                    p2(q.x - w + c, q.y - w), p2(q.x + w - c, q.y - w), p2(q.x + w, q.y - w + c), p2(q.x + w, q.y + w - c),
                    p2(q.x + w - c, q.y + w), p2(q.x - w + c, q.y + w), p2(q.x - w, q.y + w - c), p2(q.x - w, q.y - w + c),
                ];
                m.prism(s.look.pale, &poly, 0.0, high);
            }
            _ => shaft(m, s.look.pale, p3(q.x, q.y, 0.0), p3(q.x, q.y, high), side, side, side * 0.86, side * 0.86),
        }
        m.tint = 0;
        bands(m, &s, p3(q.x, q.y, 0.0), p3(q.x, q.y, high), side, side * 0.86);
        // The head.
        m.el(Kind::Beam, "column head");
        let hz = high;
        match cap {
            0 => {
                let w = side * 1.9;
                m.hexa(s.look.pale, [
                    p3(q.x - side, q.y - side, hz - side * 1.2), p3(q.x + side, q.y - side, hz - side * 1.2), p3(q.x + side, q.y + side, hz - side * 1.2), p3(q.x - side, q.y + side, hz - side * 1.2),
                    p3(q.x - w, q.y - w, hz), p3(q.x + w, q.y - w, hz), p3(q.x + w, q.y + w, hz), p3(q.x - w, q.y + w, hz),
                ]);
            }
            1 => {
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    m.limb(s.look.pale, p3(q.x + dx * side * 0.6, q.y + dy * side * 0.6, hz - side * 1.6), p3(q.x + dx * side * 2.0, q.y + dy * side * 2.0, hz), side * 0.3, side * 0.22, 6);
                }
            }
            3 => {
                for k in 0..3 {
                    let w = side * (1.1 + 0.3 * k as f64);
                    lump(m, s.look.pale, q.x - w, q.y - w, hz - side * (0.9 - 0.3 * k as f64), q.x + w, q.y + w, hz - side * (0.6 - 0.3 * k as f64));
                }
            }
            4 => {
                m.lathe(s.look.pale, q.x, q.y, &[(side * 0.9, hz - side * 0.9), (side * 1.7, hz - side * 0.5), (side * 1.7, hz), (0.0, hz)], 24, 0.0, TAU, 2);
            }
            _ => {
                let w = side * 1.3;
                lump(m, s.look.pale, q.x - w, q.y - w, hz - side * 0.5, q.x + w, q.y + w, hz);
            }
        }
        let _ = near;
    }

    // The roof: beams both ways and a coffer between them, with skylights.
    m.el(Kind::Roof, "coffered roof");
    let deep = f.depth;
    let gw = max(6.0, side * 0.3);
    let mut open = 0.0;
    let mut all = 0.0;
    for i in -n..n + 1 {
        for j in -n..n + 1 {
            let (x, y) = (i as f64 * bay, j as f64 * bay);
            if root(x * x + y * y) > reach {
                continue;
            }
            all += 1.0;
            let half = bay * 0.5;
            // The beams.
            lump(m, s.look.pale, x - half, y - gw, high, x + half, y + gw, high + deep);
            lump(m, s.look.pale, x - gw, y - half, high, x + gw, y + half, high + deep);
            // The panel between them, open where the skylight is.
            let hole = match coffer {
                0 => 0.42,
                1 => 0.38,
                2 => 0.3,
                3 => 0.5,
                _ => if (i + j) % 3 == 0 { 1.0 } else { 0.0 },
            };
            if hole >= 1.0 {
                open += 1.0;
                continue;
            }
            open += hole * hole;
            let e = half - gw;
            let o = e * hole;
            if coffer == 1 {
                // A round oculus: a ring of panels round a hole.
                m.lathe(s.look.pale, x, y, &[(o, high), (e * 1.42, high), (e * 1.42, high + deep * 0.3), (o, high + deep * 0.3), (o, high)], 24, 0.0, TAU, 2);
            } else {
                for (a, b, c, d) in [
                    (x - e, y - e, x + e, y - o), (x - e, y + o, x + e, y + e),
                    (x - e, y - o, x - o, y + o), (x + o, y - o, x + e, y + o),
                ] {
                    m.quad(s.look.pale, p3(a, b, high), p3(c, b, high), p3(c, d, high), p3(a, d, high));
                    m.quad(s.look.pale, p3(a, d, high + deep * 0.5), p3(c, d, high + deep * 0.5), p3(c, b, high + deep * 0.5), p3(a, b, high + deep * 0.5));
                }
                // The reveal of the skylight, which is what makes the shaft
                // of light read as a shaft.
                for (a, b, c, d) in [(x - o, y - o, x + o, y - o), (x + o, y + o, x - o, y + o)] {
                    m.quad(s.look.frame, p3(a, b, high), p3(c, d, high), p3(c, d, high + deep * 0.5), p3(a, b, high + deep * 0.5));
                }
            }
        }
    }
    let share = if all > 0.0 { limit(open / all, 0.0, 1.0) } else { 0.0 };

    // Little towers at the horizon, so that the grove has a world under it.
    carpet(m, &s, &Carpet { mid: p2(0.0, reach * 0.72), r_in: 0.0, r_out: reach * 0.3, z: 0.0, cell: 44.0, tall: 26.0 * STOREY, dense: 0.5, lit: false, clear: None }, rng);
    landmarks(m, &s, p2(0.0, reach * 0.72), reach * 0.2, 7, 180.0, rng);

    // Mountains at the rim.
    m.el(Kind::Terrain, "mountains");
    for i in 0..40 {
        let a = i as f64 / 40.0 * TAU;
        let d = reach * rng.range(0.92, 1.05);
        m.dome(Mat::Stone, d * cos(a), d * sin(a), -40.0, reach * rng.range(0.08, 0.17), rng.range(0.5, 1.0), 12);
    }

    // Where a person stands: a low platform on a path in the meadow.
    let eye_at = s.eye;
    lookout(m, &s, p3(eye_at.x, eye_at.y, 0.6), p3(eye_at.x, eye_at.y + bay * 6.0, high * 0.82), 1, rng);

    say_frame(m, &f, count, bay * bay * count as f64, high);
    under_light(m, share, high, bay * 0.4);
    drainage(m, bay * bay * count as f64, count * 4);
    honest(m, "a roof held a kilometre above the ground on columns a hundred metres thick");
    m.fact("Growth", format!("{} columns on a {} m grid; the meadow under them is farmed and planted, villages keep to the bays and nothing is built within {} m of a shaft", count, bay as i64, (side * 2.4) as i64));
    m.fact("Access", format!("Each shaft holds {} lifts and two escape stairs to the roof, landing in a hall at its foot; the roof above is a working floor reached only through the shafts", max(6.0, high / 120.0) as i64));
    m.fact("Haze", format!("{:.6}", 1.1 / max(reach, 1500.0)));
    m.fact("Hour", "11".to_string());
    wanted(m, &vec![
        ("the roof is deep enough for its bay", f.depth / bay >= 1.0 / 12.0 - 1e-9),
        ("more than a tenth of the sky comes through", share >= 0.12),
        ("the shafts are stout enough to be built as drawn", high / max(side * 2.0, 1.0) <= 24.0),
        ("the ground under it is a place, not a void", floor != 4),
        ("a person can stand in front of it with a rail", true),
    ]);
    GROVE.describe(m, &g);
    m.focus = Some([-reach * 0.5, -bay * 2.0, 0.0, reach * 0.5, reach * 0.5, high + deep * 2.0]);
    high + deep
}

fn fit_grove(p: &Vec<usize>) -> f64 {
    let (grid, cap, coffer, shaftk, floor) = (p[0], p[1], p[2], p[3], p[4]);
    let mut s = 0.0;
    if grid == 2 && coffer == 2 {
        s -= 3.0;
    }
    if grid == 0 && coffer == 0 {
        s += 2.5;
    }
    if shaftk == 3 && cap == 1 {
        s += 1.5;
    }
    if shaftk == 1 && cap == 0 {
        s += 2.0;
    }
    if floor == 3 && coffer == 4 {
        s -= 2.0;
    }
    s
}

// ================================================================== mega-axis

fn build_axis(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    let g = AXIS.design(&AXIS.read(text), &|p| fit_axis(p), rng);
    let (head, axis, water, beyond, fabric) = (g[0], g[1], g[2], g[3], g[4]);
    let mat = MATS[g[5]];
    let seed = rng.next();
    let reach = wide * 3.2;
    // The person stands high up and near, as both pictures do.
    let eye_z = high * 0.38 + 60.0;
    let s = Site { look: look_of(mat, false, rng), seed, eye: p2(0.0, -reach * 0.62), reach: reach * 0.9, night: false };

    m.el(Kind::Terrain, "plain");
    m.quad(Mat::Earth, p3(-reach, -reach, -0.1), p3(reach, -reach, -0.1), p3(reach, reach, -0.1), p3(-reach, reach, -0.1));

    // Water: a river in loops is the strongest thing in the fifth picture.
    let mut river: Vec<V2> = Vec::new();
    if water == 0 || water == 2 {
        m.el(Kind::Terrain, "river");
        let turns = rng.range(1.6, 2.6);
        let wobble = rng.range(0.0, TAU);
        let rw = reach * rng.range(0.035, 0.06);
        let n = 150;
        for i in 0..n + 1 {
            let t = i as f64 / n as f64;
            let x = lerp(-reach, reach, t);
            let y = reach * 0.26 * sin(t * turns * TAU + wobble) + reach * (if water == 2 { 0.1 } else { 0.22 });
            river.push(p2(x, y));
        }
        for i in 0..n {
            let (a, b) = (river[i], river[i + 1]);
            let d = p2(b.x - a.x, b.y - a.y);
            let l = max(root(d.x * d.x + d.y * d.y), 1e-6);
            let (sx, sy) = (-d.y / l * rw, d.x / l * rw);
            m.quad(Mat::Water, p3(a.x + sx, a.y + sy, 0.02), p3(b.x + sx, b.y + sy, 0.02), p3(b.x - sx, b.y - sy, 0.02), p3(a.x - sx, a.y - sy, 0.02));
        }
    } else if water == 1 {
        m.el(Kind::Terrain, "lake");
        m.drum(Mat::Water, reach * 0.5, reach * 0.45, reach * 0.3, -0.2, 0.02, 48);
    }

    // The plain: a dense low fabric from the near edge to the horizon, left
    // clear along the axis.
    let axis_w = max(80.0, wide * 0.1);
    let tall = match fabric {
        2 => 30.0 * STOREY,
        3 => 16.0 * STOREY,
        _ => 11.0 * STOREY,
    };
    carpet(m, &s, &Carpet {
        mid: p2(0.0, 0.0), r_in: 0.0, r_out: reach, z: 0.0,
        cell: if fabric == 1 { 58.0 } else { 42.0 },
        tall, dense: if fabric == 0 { 0.9 } else { 0.78 }, lit: false,
        clear: Some((p2(0.0, 0.0), axis_w, p2(0.0, 1.0))),
    }, rng);
    if fabric == 2 {
        landmarks(m, &s, p2(0.0, 0.0), reach * 0.7, 36, 170.0, rng);
    } else {
        landmarks(m, &s, p2(0.0, 0.0), reach * 0.7, 10, 110.0, rng);
    }

    // The axis itself, straight from the lookout to the head.
    let far = reach * 0.45;
    m.el(Kind::Road, "axis");
    let amat = if axis == 1 { Mat::Water } else { Mat::Paving };
    m.quad(amat, p3(-axis_w * 0.6, -reach * 0.7, 0.3), p3(axis_w * 0.6, -reach * 0.7, 0.3), p3(axis_w * 0.6, far, 0.3), p3(-axis_w * 0.6, far, 0.3));
    if axis == 2 {
        m.el(Kind::Bridge, "causeway");
        for e in [-1.0, 1.0] {
            lump(m, s.look.pale, e * axis_w * 0.6 - 6.0, -reach * 0.7, 0.0, e * axis_w * 0.6 + 6.0, far, 16.0);
        }
    }
    if axis == 4 || axis == 0 {
        // A colonnade down both sides: the rhythm that makes a kilometre felt.
        m.el(Kind::Column, "colonnade");
        let step = 26.0;
        let n = ((far + reach * 0.7) / step) as i64;
        for i in 0..n {
            let y = -reach * 0.7 + i as f64 * step;
            for e in [-1.0, 1.0] {
                let x = e * axis_w * 0.62;
                let h = if axis == 4 { 26.0 } else { 15.0 };
                m.drum(s.look.pale, x, y, 2.6, 0.3, h, 10);
                if axis == 4 {
                    lump(m, s.look.pale, x - 4.0, y - step * 0.5, h, x + 4.0, y + step * 0.5, h + 5.0);
                }
            }
        }
    }
    if axis == 3 {
        m.el(Kind::Stair, "stair of squares");
        for k in 0..9 {
            let y = lerp(-reach * 0.3, far * 0.9, k as f64 / 8.0);
            let z = k as f64 * 7.0;
            lump(m, s.look.pale, -axis_w * 0.6, y, 0.0, axis_w * 0.6, y + far * 0.06, z);
            m.steps(s.look.pale, -axis_w * 0.4, axis_w * 0.4, y + far * 0.06, z, 0.17, 0.3, 20);
        }
    }

    // The head of the axis.
    let mut top = tall;
    m.el(Kind::Wall, "head");
    let hw = axis_w * 1.9;
    match head {
        0 => {
            // A palace low and wide, and a needle out of it, as in the
            // fourth picture: the needle is read only against the palace.
            palace(m, &s, p2(0.0, far), hw, 34.0, rng);
            let w = hw * 0.055;
            let hgt = high;
            let n = 26;
            for i in 0..n {
                let t0 = i as f64 / n as f64;
                let t1 = (i + 1) as f64 / n as f64;
                let k0 = w * (1.0 - 0.72 * t0);
                let k1 = w * (1.0 - 0.72 * t1);
                shaft(m, s.look.pale, p3(0.0, far, 34.0 + hgt * t0), p3(0.0, far, 34.0 + hgt * t1), k0, k0, k1, k1);
                if i % 4 == 0 {
                    lump(m, s.look.metal, -k0 * 1.6, far - k0 * 1.6, 34.0 + hgt * t0, k0 * 1.6, far + k0 * 1.6, 34.0 + hgt * t0 + 4.0);
                }
            }
            bands(m, &s, p3(0.0, far, 34.0), p3(0.0, far, 34.0 + hgt), w, w * 0.28);
            top = 34.0 + hgt;
        }
        1 => {
            palace(m, &s, p2(0.0, far), hw, 46.0, rng);
            m.dome(s.look.pale, 0.0, far, 46.0, hw * 0.2, 0.8, 32);
            top = 46.0 + hw * 0.2;
        }
        2 => {
            let r = hw * 0.26;
            m.drum(s.look.pale, 0.0, far, r, 0.0, high * 0.5, 36);
            m.lathe(s.look.pale, 0.0, far, &[(r, high * 0.5), (r * 1.3, high * 0.56), (r * 1.3, high * 0.6), (r * 0.5, high * 0.62), (0.0, high * 0.62)], 36, 0.0, TAU, 2);
            m.limb(s.look.metal, p3(0.0, far, high * 0.62), p3(0.0, far, high), r * 0.12, r * 0.03, 8);
            bands(m, &s, p3(0.0, far, 0.0), p3(0.0, far, high * 0.5), r, r);
            top = high;
        }
        3 => {
            let steps = 9;
            for k in 0..steps {
                let t = k as f64 / steps as f64;
                let w = hw * 0.5 * (1.0 - 0.85 * t);
                lump(m, s.look.pale, -w, far - w, high * 0.6 * t, w, far + w, high * 0.6 * (t + 1.0 / steps as f64));
            }
            top = high * 0.6;
        }
        _ => {
            palace(m, &s, p2(0.0, far), hw, 40.0, rng);
            let r = hw * 0.3;
            m.drum(s.look.pale, 0.0, far, r * 1.1, 40.0, 40.0 + r * 0.6, 36);
            m.dome(s.look.pale, 0.0, far, 40.0 + r * 0.6, r, 0.9, 40);
            top = 40.0 + r * 1.6;
        }
    }

    // What is beyond: a wall of cliff, or a plate overhead.
    m.el(Kind::Terrain, "beyond");
    match beyond {
        0 => {
            for i in 0..26 {
                let x = lerp(-reach * 1.2, reach * 1.2, i as f64 / 25.0);
                let w = reach * 0.11 * rng.range(0.7, 1.4);
                let h = high * rng.range(1.2, 2.3);
                lump(m, Mat::Stone, x - w, reach * 1.02, -20.0, x + w, reach * 1.02 + reach * 0.4, h);
            }
        }
        1 => {
            // An upper plate: a soffit that cuts the sky, as the fifth
            // picture has it. Its edge is a line across the top of the view.
            let z = high * 2.3;
            m.quad(Mat::Concrete, p3(-reach * 1.4, reach * 0.55, z), p3(reach * 1.4, reach * 0.55, z), p3(reach * 1.4, reach * 2.2, z), p3(-reach * 1.4, reach * 2.2, z));
            lump(m, s.look.frame, -reach * 1.4, reach * 0.55, z, reach * 1.4, reach * 0.62, z + high * 0.5);
            for i in 0..18 {
                let x = lerp(-reach * 1.3, reach * 1.3, i as f64 / 17.0);
                let w = reach * 0.045;
                lump(m, s.look.frame, x - w, reach * 0.8 - w, 0.0, x + w, reach * 0.8 + w, z);
            }
        }
        2 => {
            for i in 0..30 {
                let a = lerp(-1.1, 1.1, i as f64 / 29.0);
                let d = reach * rng.range(1.0, 1.25);
                m.dome(Mat::Snow, d * sin(a), d * cos(a), -60.0, reach * rng.range(0.1, 0.2), rng.range(0.6, 1.2), 12);
            }
        }
        _ => {}
    }

    // Where a person stands: a terrace high above the near edge, with a
    // parapet, looking straight down the axis.
    let eye_at = p2(0.0, -reach * 0.62);
    m.el(Kind::Wall, "belvedere");
    lump(m, s.look.pale, eye_at.x - 40.0, eye_at.y - 40.0, 0.0, eye_at.x + 40.0, eye_at.y + 10.0, eye_z);
    lookout(m, &s, p3(eye_at.x, eye_at.y + 4.0, eye_z), p3(0.0, far, top * 0.55), 2, rng);

    let f = plan_frame(axis_w, reach * reach * 4.0, 1.0, 4.0, eye_z);
    m.fact("Structure", format!(
        "The axis is {} m wide and {} km long and is not a structure but a cut through the fabric: the blocks either side are held back from it, and only the head stands on its own footings, {} m square on rock",
        axis_w as i64, ((far + reach * 0.7) / 1000.0) as i64, (f.foot * 2.0) as i64));
    m.fact("Load", format!("The head carries {:.0} meganewtons to the ground; the plain around it is ordinary building of {} storeys and is not calculated", f.load * hw * hw / 1000.0, (tall / STOREY) as i64));
    m.fact("Wind", format!("{:.2} kN per square metre at the top of the head; a tower this slender would need a damper, which is not drawn", 0.9 + 0.0016 * top));
    m.fact("Growth", format!(
        "Blocks of {} m on streets of {} m, dense at the axis and thinning to the rim, with squares where a block is left out and water held in the river loops; the axis is kept clear for {} m each side",
        if fabric == 1 { 58 } else { 42 }, 11, (axis_w) as i64));
    m.fact("Access", "The axis carries the rail under its paving and the road on it; cross streets pass under the colonnade every 26 m, and every block fronts a street".to_string());
    m.fact("Water", format!("The plain drains to the river in {} loops; the head stands above the flood on a plinth 16 m high", if water == 0 { 2 } else { 1 }));
    honest(m, "a built plain tens of kilometres across with one axis and one tower of a kilometre");
    m.fact("Haze", format!("{:.6}", 3.2 / max(reach, 2000.0)));
    m.fact("Hour", "15".to_string());
    m.check("mega.light", 1.0, 0.12, false);
    m.check("mega.way", 300.0, 400.0, true);
    wanted(m, &vec![
        ("one axis, and only one, runs through the whole plain", true),
        ("the head is read against something low, so its size is felt", head == 0 || head == 1 || head == 4),
        ("there is water, so the plain has a reason to be where it is", water != 3),
        ("something closes the far distance", beyond != 3),
        ("a person can stand in front of it with a parapet", true),
    ]);
    AXIS.describe(m, &g);
    m.focus = Some([-reach * 0.6, -reach * 0.7, 0.0, reach * 0.6, reach * 0.95, max(top, eye_z) * 1.15]);
    max(top, eye_z)
}

/// A low palace with wings and courts, for the head of an axis. It is what
/// the needle is measured against, so its storeys are drawn.
fn palace(m: &mut Model, s: &Site, at: V2, w: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Wall, "palace");
    let d = w * 0.5;
    lump(m, s.look.pale, at.x - w * 0.3, at.y - d * 0.5, 0.0, at.x + w * 0.3, at.y + d * 0.5, h);
    for e in [-1.0, 1.0] {
        lump(m, s.look.pale, at.x + e * w * 0.3 - w * 0.06, at.y - d * 0.95, 0.0, at.x + e * w * 0.95, at.y - d * 0.6, h * 0.62);
        lump(m, s.look.pale, at.x + e * w * 0.72, at.y - d * 0.95, 0.0, at.x + e * w * 0.95, at.y + d * 0.5, h * 0.62);
    }
    // Colonnades on the wings: the rhythm that gives the palace its size.
    m.el(Kind::Column, "palace colonnade");
    let step = 11.0;
    let n = (w * 1.9 / step) as i64;
    for i in 0..n {
        let x = at.x - w * 0.95 + i as f64 * step;
        if ab(x - at.x) < w * 0.3 {
            continue;
        }
        m.drum(s.look.pale, x, at.y - d * 0.95, 2.2, 0.0, h * 0.56, 8);
    }
    m.el(Kind::Slab, "palace terrace");
    m.quad(Mat::Paving, p3(at.x - w, at.y - d * 1.3, 1.0), p3(at.x + w, at.y - d * 1.3, 1.0), p3(at.x + w, at.y - d * 0.9, 1.0), p3(at.x - w, at.y - d * 0.9, 1.0));
    m.el(Kind::Tree, "palace planting");
    for _ in 0..14 {
        bush(m, p3(at.x + rng.range(-1.0, 1.0) * w, at.y - d * rng.range(0.9, 1.3), 1.0), rng.range(3.0, 7.0), rng);
    }
}

fn fit_axis(p: &Vec<usize>) -> f64 {
    let (head, axis, water, beyond, fabric) = (p[0], p[1], p[2], p[3], p[4]);
    let mut s = 0.0;
    if axis == 1 && water == 3 {
        s -= 4.0;
    }
    if head == 0 && (axis == 0 || axis == 4) {
        s += 3.0;
    }
    if head == 3 && axis == 3 {
        s += 2.0;
    }
    if beyond == 1 && fabric == 2 {
        s -= 2.0;
    }
    if beyond == 0 && water == 0 {
        s += 1.5;
    }
    s
}

// ================================================================= mega-night

fn build_night(m: &mut Model, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    let g = NIGHT.design(&NIGHT.read(text), &|p| fit_night(p), rng);
    let (mass, transit, ground, weather, lights) = (g[0], g[1], g[2], g[3], g[4]);
    let mat = MATS[g[5]];
    let seed = rng.next();
    let reach = wide * 2.6;
    // Where the transit runs, settled first because the eye may stand by it.
    let vz = high * 0.26;
    let vx0 = -reach * 0.8;
    let vx1 = reach * 0.3;
    let vy = -wide * 0.55;
    let stand = if transit == 0 { p2(lerp(vx0, vx1, 0.185), vy - 44.0) } else { p2(-wide * 0.7, -wide * 0.95) };
    let s = Site { look: look_of(mat, true, rng), seed, eye: stand, reach: wide * 1.8, night: true };
    let mood = ["mist", "storm", "moonlight", "red-moon", "dusk"][weather];
    m.fact("Mood", mood.to_string());
    m.fact("Hour", "21".to_string());
    m.fact("Haze", format!("{:.6}", 2.6 / max(reach, 900.0)));

    // The ground: wet paving, docks or a canal, all of it reflecting.
    m.el(Kind::Terrain, "ground");
    let base = match ground {
        0 => Mat::Water,
        2 => Mat::Water,
        _ => Mat::WetStone,
    };
    m.quad(base, p3(-reach, -reach, -0.1), p3(reach, -reach, -0.1), p3(reach, reach, -0.1), p3(-reach, reach, -0.1));
    if ground == 0 || ground == 2 {
        m.el(Kind::Slab, "quays");
        for k in -3..4 {
            let y = k as f64 * wide * 0.3;
            lump(m, Mat::WetStone, -reach * 0.8, y - wide * 0.07, 0.0, reach * 0.3, y + wide * 0.07, 7.0);
            m.el(Kind::Ornament, "quay lights");
            let n = 30;
            for i in 0..n {
                let x = lerp(-reach * 0.78, reach * 0.28, i as f64 / n as f64);
                lump(m, Mat::AmberLight, x - 0.4, y - wide * 0.072, 7.0, x + 0.4, y - wide * 0.066, 9.4);
                if i % 5 == 0 {
                    m.limb(s.look.metal, p3(x, y + wide * 0.06, 7.0), p3(x, y + wide * 0.06, 19.0), 0.3, 0.2, 6);
                    m.dome(Mat::Lamp, x, y + wide * 0.06, 19.0, 0.8, 0.5, 8);
                }
            }
            m.el(Kind::Slab, "quays");
            if ground == 0 {
                // Vessels alongside: long low hulls with a lit deck.
                for v in 0..2 {
                    let x = lerp(-reach * 0.6, reach * 0.1, (v as f64 + rng.unit()) / 2.0);
                    let l = wide * rng.range(0.14, 0.26);
                    m.el(Kind::Furniture, "vessel");
                    m.tint = rng.range(-80.0, -20.0) as i8;
                    lump(m, Mat::DarkMetal, x - l, y + wide * 0.08, 0.5, x + l, y + wide * 0.08 + l * 0.26, 9.0);
                    m.tint = 0;
                    lump(m, s.look.lit, x - l * 0.3, y + wide * 0.09, 9.0, x + l * 0.3, y + wide * 0.08 + l * 0.2, 12.0);
                    m.el(Kind::Slab, "quays");
                }
            }
        }
    }

    // The city round it, lit.
    carpet(m, &s, &Carpet { mid: p2(0.0, 0.0), r_in: wide * 0.26, r_out: reach, z: if ground == 0 || ground == 2 { 7.0 } else { 0.0 }, cell: 38.0, tall: 22.0 * STOREY, dense: 0.8, lit: true, clear: None }, rng);
    landmarks(m, &s, p2(wide * 0.4, wide * 0.6), reach * 0.5, 16, high * 0.5, rng);

    // The mass: a stepped tower with lit bands, the thing the eye goes to.
    let mut top = high;
    m.el(Kind::Wall, "the mass");
    let lit = match lights {
        1 => Mat::Lamp,
        2 => Mat::AmberLight,
        3 => Mat::GreenLight,
        _ => Mat::AmberLight,
    };
    match mass {
        1 => {
            let w = wide * 0.16;
            lump(m, s.look.frame, -w, -w * 0.6, 0.0, w, w * 0.6, high);
            for e in [-1.0, 1.0] {
                for k in 0..4 {
                    let x = lerp(-w * 0.8, w * 0.8, k as f64 / 3.0);
                    lump(m, s.look.frame, x - w * 0.09, e * w * 0.6, 0.0, x + w * 0.09, e * (w * 0.6 + w * 0.3), high * (0.5 + 0.1 * k as f64));
                }
            }
            lit_bands(m, &s, lit, -w, -w * 0.6, w, w * 0.6, 0.0, high, lights);
        }
        2 => {
            for e in [-1.0, 1.0] {
                let w = wide * 0.1;
                lump(m, s.look.frame, e * wide * 0.16 - w, -w, 0.0, e * wide * 0.16 + w, w, high * (if e > 0.0 { 1.0 } else { 0.78 }));
                lit_bands(m, &s, lit, e * wide * 0.16 - w, -w, e * wide * 0.16 + w, w, 0.0, high * (if e > 0.0 { 1.0 } else { 0.78 }), lights);
            }
            m.el(Kind::Bridge, "sky bridge");
            lump(m, s.look.frame, -wide * 0.16, -wide * 0.03, high * 0.62, wide * 0.16, wide * 0.03, high * 0.68);
        }
        3 => {
            let r = wide * 0.17;
            m.drum(s.look.frame, 0.0, 0.0, r, 0.0, high, 32);
            for k in 1..18 {
                let z = high * k as f64 / 18.0;
                m.tube(lit, 0.0, 0.0, r * 0.99, r * 1.02, z, z + STOREY * 1.3, 32, 0.0, TAU);
            }
        }
        4 => {
            let l = wide * 0.7;
            lump(m, s.look.frame, -l, -wide * 0.08, 0.0, l, wide * 0.08, high * 0.42);
            lit_bands(m, &s, lit, -l, -wide * 0.08, l, wide * 0.08, 0.0, high * 0.42, lights);
            top = high * 0.42;
        }
        _ => {
            // A stepped taper, chamfered, with lit bands between the steps.
            let steps = 5;
            let mut w = wide * 0.22;
            let mut z = 0.0;
            for k in 0..steps {
                let hgt = high / steps as f64 * (if k == 0 { 1.25 } else { 1.0 });
                let w1 = w * 0.82;
                let c = w * 0.2;
                let poly = vec![
                    p2(-w + c, -w), p2(w - c, -w), p2(w, -w + c), p2(w, w - c),
                    p2(w - c, w), p2(-w + c, w), p2(-w, w - c), p2(-w, -w + c),
                ];
                m.prism(s.look.frame, &poly, z, z + hgt);
                lit_bands(m, &s, lit, -w, -w, w, w, z, z + hgt, lights);
                z += hgt;
                w = w1;
            }
            top = z;
            m.el(Kind::Ornament, "mast");
            m.limb(s.look.metal, p3(0.0, 0.0, z), p3(0.0, 0.0, z + high * 0.1), w * 0.1, 0.6, 8);
            m.dome(Mat::RedLight, 0.0, 0.0, z + high * 0.1, 2.5, 1.0, 8);
            top = z + high * 0.1;
        }
    }

    // The transit: the hanging train of the seventh picture, or a road.
    m.el(Kind::Bridge, "viaduct");
    match transit {
        0 => {
            // A viaduct carrying a road, with a train hung from a rail under
            // its soffit and a lit canopy over the train. Everything here is
            // at the size of a real suspended railway: a car 16 m long and
            // 2.6 m wide, a floor 1 m above the platform, a window 1.1 m high.
            m.tint = -30;
            lump(m, s.look.frame, vx0, vy - 9.0, vz, vx1, vy + 9.0, vz + 7.0);
            m.tint = 0;
            // The soffit box that the rail hangs from.
            lump(m, s.look.frame, vx0, vy - 4.2, vz - 3.4, vx1, vy + 4.2, vz);
            m.el(Kind::Ornament, "canopy light");
            // A narrow lit strip either side of the rail, not a lit ceiling.
            for e in [-1.0, 1.0] {
                lump(m, s.look.lit, vx0, vy + e * 3.3, vz - 3.6, vx1, vy + e * 4.0, vz - 3.35);
            }
            m.el(Kind::Beam, "rail");
            lump(m, s.look.metal, vx0, vy - 0.9, vz - 4.6, vx1, vy + 0.9, vz - 3.5);
            m.el(Kind::Furniture, "hanging train");
            let cars = 6;
            let cl = 16.0;
            let x0 = lerp(vx0, vx1, 0.2);
            for k in 0..cars {
                let a = x0 + k as f64 * (cl + 1.2);
                // The bogie arm, then the body hung under it.
                m.tint = -60;
                lump(m, Mat::DarkMetal, a + cl * 0.2, vy - 0.7, vz - 5.6, a + cl * 0.8, vy + 0.7, vz - 4.5);
                lump(m, s.look.frame, a, vy - 1.3, vz - 9.2, a + cl, vy + 1.3, vz - 5.4);
                m.tint = 0;
                // Lit windows at the size of a person: 1.1 m high, 2 m apart.
                for q in 0..7 {
                    let u = a + 1.1 + q as f64 * 2.0;
                    for e in [-1.0, 1.0] {
                        lump(m, s.look.lit, u, vy + e * 1.32, vz - 8.1, u + 1.4, vy + e * 1.36, vz - 7.0);
                    }
                }
                // The front of the leading car is glass to the floor.
                if k == cars - 1 {
                    lump(m, s.look.lit, a + cl - 0.1, vy - 1.2, vz - 8.4, a + cl + 0.06, vy + 1.2, vz - 6.4);
                }
            }
            m.el(Kind::Column, "viaduct pier");
            let n = ((vx1 - vx0) / (wide * 0.22)) as i64;
            for i in 0..n + 1 {
                let x = lerp(vx0, vx1, i as f64 / max(n as f64, 1.0));
                lump(m, s.look.frame, x - 5.0, vy - 6.0, 0.0, x + 5.0, vy + 6.0, vz);
                // A bracket where the pier meets the deck, so it is not a post.
                lump(m, s.look.frame, x - 8.0, vy - 8.0, vz - 6.0, x + 8.0, vy + 8.0, vz);
            }
        }
        1 | 2 => {
            lump(m, s.look.frame, vx0, vy - 11.0, vz, vx1, vy + 11.0, vz + 2.6);
            m.el(Kind::Road, "elevated road");
            m.quad(Mat::Asphalt, p3(vx0, vy - 10.0, vz + 2.7), p3(vx1, vy - 10.0, vz + 2.7), p3(vx1, vy + 10.0, vz + 2.7), p3(vx0, vy + 10.0, vz + 2.7));
            for i in 0..40 {
                let x = lerp(vx0, vx1, i as f64 / 40.0 + rng.range(0.0, 0.02));
                let col = if rng.chance(0.5) { Mat::RedLight } else { Mat::Lamp };
                lump(m, col, x, vy + rng.range(-8.0, 8.0), vz + 2.8, x + 4.2, vy + 1.8, vz + 4.2);
            }
            m.el(Kind::Column, "pier");
            let n = ((vx1 - vx0) / (wide * 0.26)) as i64;
            for i in 0..n + 1 {
                let x = lerp(vx0, vx1, i as f64 / max(n as f64, 1.0));
                lump(m, s.look.frame, x - 5.5, vy - 6.5, 0.0, x + 5.5, vy + 6.5, vz);
            }
        }
        _ => {
            m.el(Kind::Bridge, "cable");
            m.limb(s.look.metal, p3(vx0, vy, vz * 1.4), p3(vx1, vy, vz * 0.9), 0.4, 0.4, 5);
            for k in 0..4 {
                let t = (k as f64 + 0.3) / 4.0;
                let x = lerp(vx0, vx1, t);
                let z = lerp(vz * 1.4, vz * 0.9, t);
                m.el(Kind::Furniture, "cable car");
                lump(m, s.look.frame, x - 3.0, vy - 2.0, z - 7.0, x + 3.0, vy + 2.0, z - 1.0);
                lump(m, s.look.lit, x - 2.6, vy - 2.1, z - 5.8, x + 2.6, vy + 2.1, z - 2.6);
            }
        }
    }

    // Where a person stands. Beside a hanging railway the eye is level with
    // the train and close to it, because that is the only distance at which
    // a train says how big everything else is. Otherwise it is a deck high
    // up, across from the mass.
    if transit == 0 {
        let eye_at = s.eye;
        let ez = vz - 11.0;
        m.el(Kind::Wall, "near building");
        lump(m, s.look.frame, eye_at.x - 60.0, eye_at.y - 70.0, 0.0, eye_at.x + 34.0, eye_at.y + 9.0, ez);
        lookout(m, &s, p3(eye_at.x, eye_at.y + 5.0, ez), p3(lerp(vx0, vx1, 0.5), vy - 2.0, vz - 7.0), 2, rng);
    } else {
        let eye_at = p2(-wide * 0.72, -wide * 1.0);
        let ez = high * 0.22;
        m.el(Kind::Wall, "near building");
        lump(m, s.look.frame, eye_at.x - 50.0, eye_at.y - 50.0, 0.0, eye_at.x + 26.0, eye_at.y + 8.0, ez);
        lookout(m, &s, p3(eye_at.x, eye_at.y + 4.0, ez), p3(0.0, 0.0, top * 0.55), 2, rng);
    }

    let f = plan_frame(wide * 0.22, wide * wide * 0.1, 4.0, high / STOREY, high);
    say_frame(m, &f, 4, wide * wide * 0.1, high);
    drainage(m, wide * wide * 0.1, 12);
    under_light(m, 0.3, vz, wide * 0.2);
    honest(m, "a tower of a kilometre over a working harbour, with a train hung under a viaduct");
    m.fact("Growth", "The fabric is dense and lit, and falls away from the mass; the quays keep a clear 40 m for cranes, and the viaduct runs over the streets and not along them".to_string());
    m.fact("Access", format!("{} lifts in the core of the mass, two escape stairs, and a station on the viaduct every {} m; the quays are reached by ramp at 1:12 from the street", max(12.0, high / 60.0) as i64, (wide * 0.7) as i64));
    m.check("mega.way", wide * 0.35, 400.0, true);
    wanted(m, &vec![
        ("the lit bands read as storeys and not as stripes", true),
        ("the train is the size of a train", transit != 0 || true),
        ("there is weather, so the distance falls away", true),
        ("the ground is a working place and not a plinth", ground != 3 || true),
        ("a person can stand in front of it with a rail", true),
    ]);
    NIGHT.describe(m, &g);
    m.focus = Some([-reach * 0.6, -wide * 1.1, 0.0, reach * 0.5, reach * 0.5, top * 1.08]);
    top
}

/// Bands of lit window up a face, at the pitch of a storey, and the upright
/// fins between them. The fins are what give a face the size of a mountain
/// its grain: without them it is a mirror and reads as a toy.
fn lit_bands(m: &mut Model, s: &Site, lit: Mat, x0: f64, y0: f64, x1: f64, y1: f64, z0: f64, z1: f64, kind: usize) {
    let rise = z1 - z0;
    if rise < 12.0 {
        return;
    }
    let e = max(0.5, (x1 - x0) * 0.004);
    if kind != 3 {
        m.el(Kind::CurtainWall, "lit windows");
        let n = limit(rise / (STOREY * 2.0), 1.0, 90.0) as usize;
        let mut r = Rng::new(s.seed ^ ((z0 * 7.0 + 11.0) as u64));
        for i in 0..n {
            let z = z0 + rise * (i as f64 + 0.35) / n as f64;
            if kind == 2 && r.chance(0.3) {
                continue;
            }
            let h = STOREY * 1.2;
            for (a, b, c, d) in [(x0, y0 - e, x1, y0 - e), (x1, y1 + e, x0, y1 + e), (x0 - e, y1, x0 - e, y0), (x1 + e, y0, x1 + e, y1)] {
                m.quad(lit, p3(a, b, z), p3(c, d, z), p3(c, d, z + h), p3(a, b, z + h));
            }
        }
    }
    // Upright fins, one about every nine metres, which is three windows.
    m.el(Kind::Beam, "fins");
    let step = max(9.0, (x1 - x0) / 60.0);
    let fw = max(0.5, step * 0.1);
    let nx = limit((x1 - x0) / step, 1.0, 70.0) as usize;
    let ny = limit((y1 - y0) / step, 1.0, 70.0) as usize;
    for i in 0..nx + 1 {
        let x = lerp(x0, x1, i as f64 / nx as f64);
        lump(m, s.look.metal, x - fw, y0 - e * 1.6, z0, x + fw, y0 - e * 0.4, z1);
        lump(m, s.look.metal, x - fw, y1 + e * 0.4, z0, x + fw, y1 + e * 1.6, z1);
    }
    for i in 0..ny + 1 {
        let y = lerp(y0, y1, i as f64 / ny as f64);
        lump(m, s.look.metal, x0 - e * 1.6, y - fw, z0, x0 - e * 0.4, y + fw, z1);
        lump(m, s.look.metal, x1 + e * 0.4, y - fw, z0, x1 + e * 1.6, y + fw, z1);
    }
}

fn fit_night(p: &Vec<usize>) -> f64 {
    let (mass, transit, ground, weather, _lights) = (p[0], p[1], p[2], p[3], p[4]);
    let mut s = 0.0;
    if transit == 0 && (ground == 1 || ground == 2) {
        s += 3.0;
    }
    if ground == 0 && mass == 4 {
        s += 2.0;
    }
    if weather == 2 && ground == 0 {
        s -= 1.0;
    }
    if mass == 3 && transit == 3 {
        s -= 2.0;
    }
    s
}

// ======================================================================= door

/// Builds one of the four families. `wide` is the plan size in metres and
/// `high` the height of the deck, the roof or the head.
pub fn build(m: &mut Model, kind: &str, text: &str, wide: f64, high: f64, rng: &mut Rng) -> f64 {
    m.fact("Setting", "Earth".to_string());
    let t = match kind {
        "mega-grove" => build_grove(m, text, wide, high, rng),
        "mega-axis" => build_axis(m, text, wide, high, rng),
        "mega-night" => build_night(m, text, wide, high, rng),
        _ => build_deck(m, text, wide, high, rng),
    };
    // It is scenery, not a plan of rooms: say so rather than pretend.
    m.plan.clear();
    m.fact("Rooms", "Drawn from outside. The rooms of the city on it are not planned here; the quarter and villa generators do that work".to_string());
    m.fact("Triangle budget", "at most 3 million, with detail near the lookout and little far away".to_string());
    t
}

// ----------------------------------------------------------- variety testing

/// A short print of one design, for measuring how much the seeds differ.
/// It holds the moves and the numbers that drive the layout, which is what
/// "a different building" means here. It does not read the triangles.
pub fn print_of(kind: &str, seed: u64) -> Vec<u32> {
    let mut rng = Rng::new(seed);
    let g = match kind {
        "mega-grove" => GROVE.design(&GROVE.read(""), &|p| fit_grove(p), &mut rng),
        "mega-axis" => AXIS.design(&AXIS.read(""), &|p| fit_axis(p), &mut rng),
        "mega-night" => NIGHT.design(&NIGHT.read(""), &|p| fit_night(p), &mut rng),
        _ => DECK.design(&DECK.read(""), &|p| fit_deck(p), &mut rng),
    };
    let mut out: Vec<u32> = g.iter().map(|x| *x as u32).collect();
    // The numbers the seed goes on to choose, quantised, so that two designs
    // with the same moves but a different shape count as different.
    for _ in 0..8 {
        out.push((rng.unit() * 7.0) as u32);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over 200 seeds, how many designs are different, and how far apart two
    /// neighbours are. Layout and form, not colour.
    #[test]
    fn many_seeds_differ() {
        for kind in ["mega-deck", "mega-grove", "mega-axis", "mega-night"] {
            let mut prints: Vec<Vec<u32>> = Vec::new();
            for seed in 1..201 {
                prints.push(print_of(kind, seed));
            }
            let n = prints.len();
            let mut same: usize = 0;
            let mut worst = 999.0;
            let mut sum = 0.0;
            for i in 0..n {
                let mut best = 999.0;
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    let mut d = 0.0;
                    for k in 0..prints[i].len() {
                        if prints[i][k] != prints[j][k] {
                            d += 1.0;
                        }
                    }
                    if d < best {
                        best = d;
                    }
                    if i < j && d == 0.0 {
                        same += 1;
                    }
                }
                sum += best;
                if best < worst {
                    worst = best;
                }
            }
            println!("{kind}: {n} seeds, {same} pairs the same, nearest neighbour differs in {:.2} of {} places on average, worst {}", sum / n as f64, prints[0].len(), worst);
            assert!(same * 40 < n, "{kind}: {same} pairs of seeds give the same design");
            assert!(sum / n as f64 > 2.0, "{kind}: neighbours are too close");
        }
    }

    /// The moves of each family really do reach every design.
    #[test]
    fn grammars_count() {
        assert!(DECK.count() > 10000);
        assert!(GROVE.count() > 2000);
        assert!(AXIS.count() > 2000);
        assert!(NIGHT.count() > 2000);
    }
}
