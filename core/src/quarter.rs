//! A whole mixed-use quarter from rules. A block outline becomes streets and
//! passages, the passages become a mall of several floors around glazed atria,
//! the mall becomes shop units with fitted interiors, and what is left over
//! becomes parking and loading below and offices, a hotel and homes above
//! around roof gardens. Every floor carries a plan: rooms, doors, corridors,
//! exit stairs, lifts, toilets, stock rooms, exits and travel distances.
//!
//! The quarter in Umeå that this was written for, Utopia on the Forsete
//! block, is the recipe `utopia-umea`. Its outline is the block as
//! OpenStreetMap draws it; everything else is designed by rule.

use crate::furnish::{furnish, Look, Room};
use crate::grammar::{Grammar, Move};
use crate::frame;
use crate::frame::{Grid, Plate};
use crate::kit::*;
use crate::math::*;
use crate::model::*;
use crate::planned::{deck, way, NONE};

const OUTLINES: &[Move] = &[
    ("forsete-block", "The Forsete block in Umeå, as the map draws it", 0),
    ("long-block", "A long block between two long streets", 0),
    ("wedge-block", "A wedge between streets that meet", 1),
    ("rounded-block", "A block with rounded corners", 1),
    ("lens-block", "A lens, bowed on both long sides", 2),
    ("notched-block", "A block notched at two corners", 1),
    ("split-block", "Two blocks with a lane between them", 2),
    ("broad-block", "A broad, almost square block", 0),
];

const PASSAGES: &[Move] = &[
    ("cross-passage", "Two passages that cross in the middle", 0),
    ("single-passage", "One passage from street to street", 0),
    ("diagonal-cut", "A passage cut across the corners", 1),
    ("triple-passage", "Three arms from a central hall", 1),
    ("ring-walk", "A ring of mall round a middle", 2),
    ("dogleg-passage", "A passage with a dogleg at the hall", 1),
    ("street-arcade", "An arcade along the street as well", 1),
];

const ATRIA: &[Move] = &[
    ("oval-void", "An oval void through all the floors", 0),
    ("light-slot", "A long slot of light over the mall", 0),
    ("paired-voids", "Two voids, one at each end", 0),
    ("round-well", "A round well with a stair in it", 1),
    ("canted-void", "A void whose floors lean out", 2),
    ("stepped-void", "Floors that step back as they rise", 1),
    ("ravine-void", "A narrow ravine the length of the mall", 2),
];

const SKINS: &[Move] = &[
    ("pale-render-grid", "Pale render in a grid of deep reveals", 0),
    ("birch-bands", "Bands of white and dark glass, after the birches", 1),
    ("black-seam-curve", "Black standing seam, with gilt window frames", 2),
    ("larch-fins", "Vertical larch fins over square windows", 1),
    ("brick-piers", "Brick piers and recessed spandrels", 0),
    ("limestone-frames", "Limestone frames round tall windows", 0),
    ("glass-ribbon", "Ribbons of glass between flat bands", 0),
    ("copper-mesh", "Copper mesh before the glass", 2),
    ("folded-panels", "Folded metal panels that catch the light", 2),
    ("charred-boards", "Charred boards, close-spaced", 1),
];

const CROWNS: &[Move] = &[
    ("roof-townhouses", "Town houses in a row on the roof", 1),
    ("curved-crown", "A curved crown that hovers over the block", 2),
    ("roof-gardens", "Gardens and terraces on the roof", 0),
    ("attic-gables", "An attic storey with gables", 1),
    ("seam-pitch", "A shallow pitch of standing seam", 0),
    ("saw-lights", "North lights in a saw over the mall", 1),
    ("glazed-ridge", "A glazed ridge the length of the mall", 1),
];

const ROOSTS: &[Move] = &[
    ("court-homes", "Homes round the whole roof court", 0),
    ("point-homes", "A point block of homes on one corner", 1),
    ("stepped-homes", "Homes that step back from the street", 1),
    ("twin-slab-homes", "Two slabs of homes across the roof", 0),
    ("mews-homes", "A mews of low homes along one side", 1),
    ("bare-roof", "No homes: the roof is plant and terrace", 0),
];

const TOWERS: &[Move] = &[
    ("corner-hotel", "A hotel tower on the sharpest corner", 1),
    ("centre-office", "An office tower over the central hall", 1),
    ("twin-spires", "Two towers at opposite corners", 2),
    ("stepped-tower", "A tower that steps back as it rises", 1),
    ("long-slab", "A slab of offices along one street", 0),
    ("low-block", "No tower: the block keeps one height", 0),
];

const COURTS: &[Move] = &[
    ("birch-court", "Birches in gravel in the roof court", 0),
    ("water-court", "A shallow sheet of water", 1),
    ("glazed-court", "The court glazed over as a winter garden", 2),
    ("deck-court", "Decking, raised beds and benches", 0),
    ("paved-court", "Plain paving, as a square is paved", 0),
];

const GROUNDS: &[Move] = &[
    ("esplanade-front", "A birch-lined esplanade along one side", 0),
    ("market-square", "A market square before the main door", 1),
    ("corner-plaza", "A plaza that opens at one corner", 0),
    ("quay-front", "A quay and water along one side", 1),
    ("tram-street", "A tram street past the doors", 1),
    ("bus-plaza", "A bus plaza, with shelters and a clock", 0),
];

const SEASONS: &[Move] = &[
    ("deep-winter", "Deep winter: snow, bare birches, low light", 1),
    ("late-thaw", "Late thaw: wet paving and old snow", 1),
    ("white-night", "A light summer night", 0),
    ("blue-hour", "The blue hour, with the shops lit", 1),
    ("autumn-gold", "Autumn, with the birches gold", 0),
];

const INSIDES: &[Move] = &[
    ("nordic-pale", "Pale ash, white walls, grey stone floor", 0),
    ("warm-oak-mall", "Oak, brass and a warm stone floor", 0),
    ("dark-terrazzo", "Dark terrazzo and black steel", 1),
    ("raw-concrete", "Fair-faced concrete and galvanised steel", 1),
    ("brass-and-green", "Green tile, brass and mirror", 2),
    ("white-gallery", "A white gallery with a lit ceiling", 0),
];

const ANCHORS: &[Move] = &[
    ("cinema-anchor", "A cinema on the top floor", 1),
    ("gym-anchor", "A gym over the mall", 0),
    ("market-hall", "A market hall of stalls", 1),
    ("bowling-anchor", "A bowling alley and a sports bar", 1),
    ("library-anchor", "A branch library over the mall", 0),
    ("food-hall", "A food hall round the upper void", 0),
];

pub const GRAMMAR: Grammar = Grammar {
    id: "city-quarter",
    name: "City quarters",
    families: &[
        ("Block outline", OUTLINES),
        ("Passages", PASSAGES),
        ("Atria", ATRIA),
        ("Facade system", SKINS),
        ("Roof", CROWNS),
        ("Homes above", ROOSTS),
        ("Tower", TOWERS),
        ("Roof court", COURTS),
        ("Ground", GROUNDS),
        ("Nordic season", SEASONS),
        ("Interior look", INSIDES),
        ("Anchor", ANCHORS),
    ],
};

/// Floor to floor, and the thickness of a slab.
pub const RISE: f64 = 4.7;
const OFFICE: f64 = 3.9;
const HOME: f64 = 3.05;
const CELLAR: f64 = 4.4;
const SLAB: f64 = 0.85;
/// The clear width of the mall between the shopfronts.
const MALL: f64 = 14.0;
/// The width of the void over the lower floors of the mall.
const VOID: f64 = 6.4;
/// Half the width of a stair or lift shaft.
const SHAFT: f64 = 3.1;
/// The service corridor behind the units.
const BACK: f64 = 2.7;
/// How deep a unit may be before it needs a way out at the back.
const DEEPEST: f64 = 15.5;

/// Everything a storey needs to know about how it is dressed.
#[derive(Clone, Copy)]
pub struct Dress {
    pub wall: Mat,
    pub trim: Mat,
    pub metal: Mat,
    pub glass: Mat,
    pub roof: Mat,
    /// Which of `SKINS` the outside wears.
    pub skin: usize,
    pub tint: i8,
    /// Inside the mall: floor, ceiling, balustrade, shopfront frame.
    pub floor: Mat,
    pub ceil: Mat,
    pub rim: Mat,
    pub frame: Mat,
    pub look: Look,
    /// Snow on every flat surface, in metres.
    pub snow: f64,
    /// 0 bare, 1 gold, 2 green leaves.
    pub leaf: u8,
    /// The first storey of the block that holds homes, and the last storey of
    /// all: the wall is not the same at the bottom, in the middle and on top.
    pub homes: usize,
    pub crest: usize,
}

fn skin_dress(skin: usize, inside: usize, season: usize) -> Dress {
    let (wall, trim, metal, glass, tint) = match skin {
        0 => (Mat::Plaster, Mat::Limestone, Mat::DarkMetal, Mat::Glass, 18),
        1 => (Mat::Whitewash, Mat::Whitewash, Mat::Steel, Mat::Glazing, 0),
        2 => (Mat::DarkMetal, Mat::Gold, Mat::Gold, Mat::Glazing, -20),
        3 => (Mat::Timber, Mat::Timber, Mat::DarkMetal, Mat::Glass, 10),
        4 => (Mat::Brick, Mat::Limestone, Mat::DarkMetal, Mat::Glass, 0),
        5 => (Mat::Limestone, Mat::Limestone, Mat::Bronze, Mat::Glass, 14),
        6 => (Mat::Whitewash, Mat::Steel, Mat::Steel, Mat::Glazing, 0),
        7 => (Mat::Bronze, Mat::Bronze, Mat::Bronze, Mat::Glass, -8),
        8 => (Mat::Titanium, Mat::Titanium, Mat::Steel, Mat::Glazing, 0),
        _ => (Mat::DarkTimber, Mat::DarkTimber, Mat::DarkMetal, Mat::Glass, -30),
    };
    let (floor, ceil, rim, frame, look) = match inside {
        0 => (Mat::FloorStone, Mat::Ceiling, Mat::Glass, Mat::Whitewash, Look::Modern),
        1 => (Mat::FloorWood, Mat::Oak, Mat::Glass, Mat::Oak, Look::Classic),
        2 => (Mat::Granite, Mat::DarkMetal, Mat::Glass, Mat::DarkMetal, Look::Modern),
        3 => (Mat::Concrete, Mat::Concrete, Mat::Steel, Mat::Steel, Look::Modern),
        4 => (Mat::Mosaic, Mat::GlazedTile, Mat::Mirror, Mat::Gold, Look::Classic),
        _ => (Mat::Marble, Mat::Ceiling, Mat::Glass, Mat::Whitewash, Look::Modern),
    };
    let roof = match skin {
        2 | 8 => Mat::DarkMetal,
        4 | 5 => Mat::ClayTile,
        9 => Mat::DarkMetal,
        _ => Mat::Slate,
    };
    let (snow, leaf) = match season {
        0 => (0.22, 0),
        1 => (0.06, 0),
        2 => (0.0, 2),
        3 => (0.0, 2),
        _ => (0.0, 1),
    };
    Dress { wall, trim, metal, glass, roof, skin, tint, floor, ceil, rim, frame, look, snow, leaf, homes: 99, crest: 99 }
}

// ---------------------------------------------------------------- the block

/// The block, anticlockwise, `w` long along x and centred on the mall.
fn outline(kind: usize, w: f64, rng: &mut Rng) -> Vec<V2> {
    let d = w * 0.7;
    let (h, k) = (w / 2.0, d / 2.0);
    match kind {
        // Measured off OpenStreetMap: the Forsete block, turned so that the
        // Skolgatan side runs along x. 121 m by 85 m on the ground.
        0 => vec![
            p2(0.1111 * w, 0.3490 * w),
            p2(-0.4674 * w, 0.3490 * w),
            p2(-0.4951 * w, 0.3175 * w),
            p2(-0.4951 * w, -0.3288 * w),
            p2(-0.2039 * w, -0.3303 * w),
            p2(0.5049 * w, -0.3489 * w),
            p2(0.4985 * w, 0.3328 * w),
            p2(0.4783 * w, 0.3490 * w),
        ],
        1 => vec![p2(h, k * 0.74), p2(-h, k * 0.74), p2(-h, -k * 0.74), p2(h, -k * 0.74)],
        2 => vec![p2(h, k * 0.42), p2(-h, k), p2(-h, -k), p2(h, -k * 0.42)],
        3 => {
            // Quarter circles at the four corners, anticlockwise from the
            // south-east.
            let r = min(h, k) * 0.34;
            let mut o = Vec::new();
            for q in 0..4 {
                let (sx, sy) = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)][q];
                let (cx, cy) = (sx * (h - r), sy * (k * 0.86 - r));
                for i in 0..5 {
                    let a = (q as f64 - 1.0) * PI / 2.0 + i as f64 / 4.0 * PI / 2.0;
                    o.push(p2(cx + r * cos(a), cy + r * sin(a)));
                }
            }
            o
        }
        4 => {
            let mut v = Vec::new();
            for i in 0..9 {
                let t = i as f64 / 8.0;
                v.push(p2(h - w * t, k * (0.72 + 0.28 * sin(t * PI))));
            }
            for i in 0..9 {
                let t = i as f64 / 8.0;
                v.push(p2(-h + w * t, -k * (0.72 + 0.28 * sin(t * PI))));
            }
            v
        }
        5 => vec![
            p2(h, k * 0.8), p2(h * 0.74, k * 0.8), p2(h * 0.66, k * 0.52), p2(-h * 0.66, k * 0.52),
            p2(-h * 0.74, k * 0.8), p2(-h, k * 0.8), p2(-h, -k * 0.8), p2(-h * 0.62, -k * 0.8),
            p2(-h * 0.54, -k * 0.5), p2(h * 0.7, -k * 0.5), p2(h, -k * 0.62),
        ],
        // A lane cut in from one street to the middle of the block.
        6 => vec![
            p2(h, k * 0.92), p2(h * 0.13, k * 0.92), p2(h * 0.13, k * 0.26),
            p2(-h * 0.13, k * 0.26), p2(-h * 0.13, k * 0.92), p2(-h, k * 0.92),
            p2(-h, -k * 0.92), p2(h, -k * 0.92),
        ],
        _ => {
            let b = k * (1.1 + rng.range(-0.04, 0.06));
            vec![p2(h, b), p2(-h, b), p2(-h, -b), p2(h, -b)]
        }
    }
}

/// How far the block reaches from the middle line at `x`, up or down.
fn reach(out: &Vec<V2>, x: f64, up: bool) -> f64 {
    let mut best = 0.0;
    let n = out.len();
    for i in 0..n {
        let (a, b) = (out[i], out[(i + 1) % n]);
        if (a.x <= x && b.x > x) || (b.x <= x && a.x > x) {
            let t = (x - a.x) / (b.x - a.x);
            let y = a.y + (b.y - a.y) * t;
            if up && y > best {
                best = y;
            }
            if !up && -y > best {
                best = -y;
            }
        }
    }
    best
}

/// The least the block reaches over a stretch of it.
fn least_reach(out: &Vec<V2>, a: f64, b: f64, up: bool) -> f64 {
    let mut least = 1.0e9;
    for i in 0..9 {
        least = min(least, reach(out, lerp(a, b, i as f64 / 8.0), up));
    }
    least
}

// ---------------------------------------------------------------- the trades

/// A trade that can take a unit: its name, the frontage it wants at least and
/// at most, the floor area it needs for each person, and how often it occurs.
struct Trade {
    name: &'static str,
    least: f64,
    most: f64,
    load: f64,
    times: usize,
}

const TRADES: &[Trade] = &[
    Trade { name: "fashion shop", least: 8.0, most: 17.0, load: 5.57, times: 9 },
    Trade { name: "shoe shop", least: 7.0, most: 11.0, load: 5.57, times: 3 },
    Trade { name: "sports shop", least: 10.0, most: 18.0, load: 5.57, times: 2 },
    Trade { name: "bookshop", least: 9.0, most: 15.0, load: 5.57, times: 1 },
    Trade { name: "pharmacy", least: 7.0, most: 10.0, load: 5.57, times: 1 },
    Trade { name: "optician", least: 6.0, most: 9.0, load: 5.57, times: 2 },
    Trade { name: "jeweller", least: 5.5, most: 8.0, load: 5.57, times: 2 },
    Trade { name: "electronics shop", least: 9.0, most: 16.0, load: 5.57, times: 2 },
    Trade { name: "toy shop", least: 8.0, most: 13.0, load: 5.57, times: 1 },
    Trade { name: "interiors shop", least: 9.0, most: 16.0, load: 5.57, times: 2 },
    Trade { name: "hairdresser", least: 5.5, most: 8.0, load: 5.57, times: 2 },
    Trade { name: "cafe", least: 6.0, most: 12.0, load: 1.39, times: 4 },
    Trade { name: "restaurant", least: 10.0, most: 20.0, load: 1.39, times: 3 },
    Trade { name: "kiosk", least: 4.0, most: 6.0, load: 5.57, times: 3 },
];

/// Trades that take a whole end of a floor.
const BIG: [(&str, f64, f64, f64); 8] = [
    ("supermarket", 26.0, 44.0, 5.57),
    ("cinema", 24.0, 40.0, 1.39),
    ("gym", 22.0, 36.0, 4.65),
    ("market hall", 24.0, 40.0, 2.8),
    ("bowling", 24.0, 38.0, 4.65),
    ("library", 22.0, 36.0, 9.29),
    ("food court", 20.0, 34.0, 1.39),
    ("department store", 30.0, 48.0, 5.57),
];

/// One stretch of a band on one floor.
struct Unit {
    a: f64,
    b: f64,
    /// From the mall edge to the back of the unit.
    deep: f64,
    name: &'static str,
    load: f64,
    room: usize,
    /// Whether a door at the back reaches the service corridor.
    back: bool,
}

/// Fills one band of one floor with units, in order along the mall.
fn band(out: &Vec<V2>, xa: f64, xb: f64, up: bool, big: &[(usize, usize, f64)], used: &mut Vec<usize>, rng: &mut Rng) -> Vec<Unit> {
    while used.len() < TRADES.len() {
        used.push(0);
    }
    let mut v: Vec<Unit> = Vec::new();
    let mut x = xa;
    let mut want = 0;
    while x < xb - 4.0 {
        let left = xb - x;
        // A big trade claims this end of the band if one was asked for here.
        let mut took = false;
        for q in big.iter() {
            if took || v.len() != q.1 {
                continue;
            }
            let (name, least, most, load) = BIG[q.0];
            if left < least {
                continue;
            }
            let wide = min(left, max(least, min(most, q.2)));
            let deep = least_reach(out, x, x + wide, up) - MALL / 2.0 - 0.45;
            if deep < 9.0 {
                continue;
            }
            v.push(Unit { a: x, b: x + wide, deep, name, load, room: NONE, back: true });
            x += wide;
            took = true;
        }
        if took {
            continue;
        }
        // An ordinary unit: the next trade that has not been used up.
        let mut pick = TRADES.len();
        for _ in 0..40 {
            let k = rng.below(TRADES.len());
            if used[k] >= TRADES[k].times {
                continue;
            }
            if TRADES[k].least > left {
                continue;
            }
            // Cafes and restaurants gather, and no two of a kind adjoin.
            if let Some(p) = v.last() {
                if p.name == TRADES[k].name && rng.chance(0.85) {
                    continue;
                }
            }
            pick = k;
            break;
        }
        if pick == TRADES.len() {
            for k in 0..TRADES.len() {
                if TRADES[k].least <= left && used[k] < TRADES[k].times + 4 {
                    pick = k;
                }
            }
        }
        if pick == TRADES.len() {
            break;
        }
        let t = &TRADES[pick];
        let mut wide = rng.range(t.least, t.most);
        if left - wide < t.least {
            wide = left;
        }
        wide = min(wide, left);
        let deep = least_reach(out, x, x + wide, up) - MALL / 2.0 - 0.45;
        if deep < 6.0 {
            x += wide;
            continue;
        }
        used[pick] += 1;
        want += 1;
        let _ = want;
        v.push(Unit { a: x, b: x + wide, deep, name: t.name, load: t.load, room: NONE, back: deep > DEEPEST });
        x += wide;
    }
    v
}

/// Out of the depth a band has: the selling floor, whether a service corridor
/// runs behind it, and what is left over beyond that corridor.
fn split(deep: f64) -> (f64, bool, f64) {
    if deep > DEEPEST + BACK + 9.0 {
        (DEEPEST, true, deep - DEEPEST - BACK)
    } else if deep > 13.0 {
        (deep - BACK, true, 0.0)
    } else {
        (deep, false, 0.0)
    }
}

// ------------------------------------------------------------- the shopfront

/// A glass balustrade with a metal handrail, as galleries have.
fn glass_rail(m: &mut Model, d: &Dress, a: V2, b: V2, z: f64, h: f64) {
    let l = along(a, b);
    m.el(Kind::Railing, "balustrade");
    m.check("guard.height", h, 1.067, false);
    m.block(d.rim, &l, 0.0, l.l, -0.01, 0.01, z + 0.06, z + h - 0.06);
    m.block(d.metal, &l, 0.0, l.l, -0.03, 0.03, z + h - 0.06, z + h);
    m.block(d.metal, &l, 0.0, l.l, -0.025, 0.025, z, z + 0.06);
    if m.lod == 0 {
        let n = max(1.0, (l.l / 1.5).floor()) as usize;
        for i in 0..n + 1 {
            let u = limit(l.l * i as f64 / n as f64, 0.03, l.l - 0.03);
            m.block(d.metal, &l, u - 0.03, u + 0.03, -0.035, 0.035, z, z + h);
        }
    }
}

/// The front of one unit: glass between slim mullions, a way in, a lit
/// fascia with the name on it, and a bulkhead above.
fn shopfront(m: &mut Model, d: &Dress, a: V2, b: V2, z: f64, clear: f64, wide: f64, ats: &Vec<f64>, rng: &mut Rng) -> f64 {
    let l = along(a, b);
    let head = min(clear - 0.95, 4.0);
    let mid = l.l / 2.0;
    let gap = min(wide, (l.l - 2.2) / max(1.0, ats.len() as f64));
    m.el(Kind::CurtainWall, "shopfront");
    // A way in at each of the places a door is recorded, and the glazed
    // cheeks between them. A wide unit records a door at each end of its
    // front as well as in the middle, and all of them used to name the one
    // way in that was drawn in the middle.
    let mut cuts: Vec<(f64, f64)> = Vec::new();
    for t in ats.iter() {
        let c = min(max(*t * l.l, gap / 2.0 + 0.2), l.l - gap / 2.0 - 0.2);
        cuts.push((c - gap / 2.0, c + gap / 2.0));
    }
    let mut cheeks: Vec<(f64, f64)> = Vec::new();
    let mut at = 0.1;
    for c in cuts.iter() {
        cheeks.push((at, c.0));
        at = c.1;
    }
    cheeks.push((at, l.l - 0.1));
    for ch in cheeks.iter() {
        let (u0, u1) = (ch.0, ch.1);
        if u1 - u0 < 0.2 {
            continue;
        }
        m.block(Mat::Glass, &l, u0, u1, 0.055, 0.075, z + 0.06, z + head);
        let n = max(1.0, ((u1 - u0) / 1.45).floor()) as usize;
        for i in 0..n + 1 {
            let u = lerp(u0, u1, i as f64 / n as f64);
            m.block(d.frame, &l, u - 0.03, u + 0.03, 0.02, 0.11, z + 0.02, z + head);
        }
        m.block(d.frame, &l, u0, u1, 0.02, 0.11, z + 0.02, z + 0.06);
        m.block(d.frame, &l, u0, u1, 0.02, 0.11, z + head - 0.06, z + head);
    }
    // The fascia, the sign on it and the light that washes it.
    m.el(Kind::Ornament, "fascia");
    m.block(d.frame, &l, 0.0, l.l, 0.0, 0.16, z + head, z + clear);
    let sign = [Mat::SignBlue, Mat::DarkMetal, Mat::Gold, Mat::RedPaint, Mat::Whitewash][rng.below(5)];
    let sw = min(l.l * 0.52, 5.4);
    m.block(sign, &l, mid - sw / 2.0, mid + sw / 2.0, 0.16, 0.21, z + head + 0.22, z + clear - 0.26);
    m.el(Kind::Ornament, "shop lighting");
    m.block(Mat::Lamp, &l, 0.25, l.l - 0.25, 0.1, 0.14, z + head - 0.1, z + head - 0.02);
    // The threshold of each way in, and the line in the plan that says the
    // front is open there.
    m.el(Kind::Slab, "threshold");
    for c in cuts.iter() {
        m.block(Mat::Granite, &l, c.0, c.1, -0.25, 0.14, z - 0.02, z + 0.015);
        m.line(2, l.flat(c.0, 0.0), l.flat(c.1, 0.0), 0.1);
    }
    m.check("se.door.clear", gap, 0.8, false);
    m.check("door.clear", gap, 0.815, false);
    gap
}

/// What one trade puts in its unit. It is drawn in the unit's own frame: the
/// mall is at y below zero, the unit runs from y nought to `room` deep, and x
/// runs from nought to `across`.
fn fitout(m: &mut Model, d: &Dress, name: &str, across: f64, room: f64, z: f64, clear: f64, rng: &mut Rng) {
    let (x0, x1) = (0.2, across - 0.2);
    let deep = room - 0.55;
    let wide = x1 - x0;
    if wide < 1.0 || deep < 1.5 {
        return;
    }
    let r = [0.0, 0.3, across, room - 0.25];
    m.el(Kind::Slab, "shop floor");
    let fl = match name {
        "cafe" | "restaurant" | "food court" => Mat::FloorWood,
        "gym" => Mat::Rubber,
        "cinema" => Mat::Rug,
        "supermarket" | "market hall" => Mat::Tile,
        _ => [Mat::FloorWood, Mat::FloorStone, Mat::Marble, Mat::Rug][rng.below(4)],
    };
    m.cube(fl, r[0] + 0.1, r[1], z + 0.001, r[2] - 0.1, r[3], z + 0.02);
    m.el(Kind::Ornament, "shop ceiling");
    m.cube(d.ceil, r[0] + 0.1, r[1], z + clear - 0.22, r[2] - 0.1, r[3], z + clear - 0.18);
    // Lines of light across the unit.
    let rows = max(1.0, (deep / 3.2).floor()) as usize;
    for i in 0..rows {
        let y = deep * (i as f64 + 0.5) / rows as f64;
        m.cube(Mat::Lamp, x0 + 0.4, y - 0.08, z + clear - 0.26, x1 - 0.4, y + 0.08, z + clear - 0.22);
    }
    match name {
        "supermarket" => {
            m.el(Kind::Furniture, "gondolas");
            let n = max(2.0, (wide / 3.3).floor()) as usize;
            for i in 0..n {
                let x = lerp(x0 + 1.4, x1 - 1.4, (i as f64 + 0.5) / n as f64);
                let (ya, yb) = ((3.6), (deep - 1.2));
                m.cube(Mat::Whitewash, x - 0.65, min(ya, yb), z + 0.02, x + 0.65, max(ya, yb), z + 0.35);
                for k in 0..4 {
                    let zz = z + 0.5 + 0.42 * k as f64;
                    m.cube(Mat::Steel, x - 0.62, min(ya, yb), zz, x + 0.62, max(ya, yb), zz + 0.04);
                    m.tint = rng.range(-90.0, 90.0) as i8;
                    m.cube(Mat::Fabric, x - 0.56, min(ya, yb) + 0.1, zz + 0.04, x + 0.56, max(ya, yb) - 0.1, zz + 0.3);
                    m.tint = 0;
                }
            }
            m.el(Kind::Furniture, "checkouts");
            let tills = max(2.0, (wide / 4.2).floor()) as usize;
            for i in 0..tills {
                let x = lerp(x0 + 1.0, x1 - 2.4, i as f64 / max(1.0, tills as f64 - 1.0));
                let (ya, yb) = ((0.9), (2.9));
                m.cube(d.frame, x, min(ya, yb), z + 0.02, x + 0.7, max(ya, yb), z + 0.95);
                m.cube(Mat::Worktop, x - 0.05, min(ya, yb), z + 0.95, x + 0.75, max(ya, yb), z + 1.0);
                m.cube(Mat::Screen, x + 0.2, 1.0, z + 1.0, x + 0.5, 1.05, z + 1.35);
            }
        }
        "market hall" => {
            m.el(Kind::Furniture, "stalls");
            let n = max(2.0, (wide / 4.4).floor()) as usize;
            let rows2 = max(1.0, (deep / 6.0).floor()) as usize;
            for j in 0..rows2 {
                for i in 0..n {
                    let x = lerp(x0 + 0.8, x1 - 0.8, (i as f64 + 0.5) / n as f64);
                    let y = (1.8 + 6.0 * j as f64);
                    let (ya, yb) = (y - 1.0, y + 1.0);
                    m.cube(Mat::DarkTimber, x - 1.5, ya, z + 0.02, x + 1.5, yb, z + 0.9);
                    m.cube(Mat::Worktop, x - 1.6, ya - 0.05, z + 0.9, x + 1.6, yb + 0.05, z + 0.95);
                    for k in 0..7 {
                        let u = lerp(x - 1.4, x + 1.4, (k as f64 + 0.5) / 7.0);
                        m.tint = rng.range(-100.0, 100.0) as i8;
                        m.cube(Mat::Crop, u - 0.17, ya + 0.15, z + 0.95, u + 0.17, yb - 0.15, z + 1.12);
                        m.tint = 0;
                    }
                    for s in [-1.0, 1.0] {
                        m.cube(Mat::Steel, x + s * 1.5 - 0.03, y - 0.03, z + 0.95, x + s * 1.5 + 0.03, y + 0.03, z + 2.5);
                    }
                    m.cube(Mat::Fabric, x - 1.7, ya - 0.2, z + 2.5, x + 1.7, yb + 0.2, z + 2.58);
                }
            }
        }
        "cinema" => {
            let halls = max(2.0, (wide / 13.0).floor()) as usize;
            for i in 0..halls {
                let (a, b) = (lerp(x0, x1, i as f64 / halls as f64), lerp(x0, x1, (i + 1) as f64 / halls as f64));
                m.el(Kind::Partition, "screen wall");
                m.cube(d.frame, a, (deep - 0.5), z, a + 0.2, (deep), z + clear);
                m.el(Kind::Ornament, "screen");
                let (ya, yb) = ((deep - 0.6), (deep - 0.5));
                m.cube(Mat::Screen, a + 1.2, min(ya, yb), z + 1.1, b - 1.2, max(ya, yb), z + clear - 1.0);
                m.el(Kind::Furniture, "seating");
                let rows3 = max(3.0, ((deep - 4.0) / 1.05).floor()) as usize;
                for k in 0..rows3 {
                    let y = (1.6 + 1.05 * k as f64);
                    let zz = z + 0.1 + 0.16 * k as f64;
                    m.cube(Mat::Concrete, a + 0.6, min(y - 0.5, y + 0.5), z, b - 0.6, max(y - 0.5, y + 0.5), zz);
                    let seats = max(2.0, ((b - a - 2.0) / 0.62).floor()) as usize;
                    for s in 0..seats {
                        let u = lerp(a + 0.9, b - 0.9, (s as f64 + 0.5) / seats as f64);
                        m.cube(Mat::RedPaint, u - 0.27, y - 0.3, zz, u + 0.27, y + 0.22, zz + 0.44);
                        m.cube(Mat::RedPaint, u - 0.27, y + 0.22, zz, u + 0.27, y + 0.3, zz + 0.95);
                    }
                }
            }
        }
        "gym" => {
            m.el(Kind::Ornament, "mirror wall");
            let (ya, yb) = ((deep - 0.14), (deep - 0.05));
            m.cube(Mat::Mirror, x0, min(ya, yb), z + 0.4, x1, max(ya, yb), z + 2.6);
            m.el(Kind::Furniture, "machines");
            let n = max(2.0, (wide / 2.6).floor()) as usize;
            let rows4 = max(1.0, (deep / 4.5).floor()) as usize;
            for j in 0..rows4 {
                for i in 0..n {
                    let x = lerp(x0 + 0.9, x1 - 0.9, (i as f64 + 0.5) / n as f64);
                    let y = (1.6 + 4.5 * j as f64);
                    m.cube(Mat::DarkMetal, x - 0.45, y - 0.7, z + 0.02, x + 0.45, y + 0.7, z + 0.26);
                    m.cube(Mat::DarkMetal, x - 0.2, y - 0.1, z + 0.26, x + 0.2, y + 0.6, z + 1.35);
                    m.cube(Mat::Leather, x - 0.3, y - 0.65, z + 0.26, x + 0.3, y + 0.1, z + 0.78);
                    if j == 0 {
                        m.cube(Mat::Screen, x - 0.17, y - 0.12, z + 1.1, x + 0.17, y - 0.08, z + 1.35);
                    }
                }
            }
        }
        "bowling" => {
            m.el(Kind::Slab, "lanes");
            let n = max(4.0, (wide / 1.6).floor()) as usize;
            for i in 0..n {
                let x = lerp(x0 + 0.4, x1 - 0.4 - 1.25, i as f64 / max(1.0, n as f64 - 1.0));
                let (ya, yb) = ((4.0), (deep - 0.6));
                m.cube(Mat::FloorWood, x, min(ya, yb), z + 0.02, x + 1.05, max(ya, yb), z + 0.07);
                m.cube(Mat::DarkMetal, x + 1.05, min(ya, yb), z + 0.02, x + 1.25, max(ya, yb), z + 0.1);
                m.cube(Mat::DarkMetal, x, (deep - 0.6), z + 0.07, x + 1.05, (deep - 0.1), z + 1.7);
                for k in 0..4 {
                    let u = lerp(x + 0.15, x + 0.9, (k as f64 + 0.5) / 4.0);
                    m.cube(Mat::Whitewash, u - 0.05, (deep - 1.1), z + 0.07, u + 0.05, (deep - 0.9), z + 0.4);
                }
            }
            m.el(Kind::Furniture, "benches");
            for i in 0..max(2.0, (wide / 4.0).floor()) as usize {
                let x = lerp(x0 + 1.0, x1 - 2.6, i as f64 / max(1.0, (wide / 4.0).floor() - 1.0));
                m.sofa(x, min((1.4), (2.2)), z, 1.6);
            }
        }
        "library" => {
            m.el(Kind::Furniture, "book stacks");
            let n = max(2.0, (wide / 2.4).floor()) as usize;
            for i in 0..n {
                let x = lerp(x0 + 1.0, x1 - 1.0, (i as f64 + 0.5) / n as f64);
                let (ya, yb) = ((3.4), (deep - 2.2));
                m.cube(Mat::Oak, x - 0.22, min(ya, yb), z + 0.02, x + 0.22, max(ya, yb), z + 2.1);
                for k in 0..5 {
                    m.tint = rng.range(-70.0, 70.0) as i8;
                    m.cube(Mat::Books, x - 0.32, min(ya, yb) + 0.08, z + 0.3 + 0.38 * k as f64, x + 0.32, max(ya, yb) - 0.08, z + 0.6 + 0.38 * k as f64);
                    m.tint = 0;
                }
            }
            m.el(Kind::Furniture, "reading tables");
            for i in 0..2 {
                m.table(lerp(x0 + 1.0, x1 - 3.0, i as f64), min((0.9), (2.3)), z, 2.4, 1.1, 4);
            }
        }
        "food court" => {
            m.el(Kind::Furniture, "counters");
            let n = max(3.0, (wide / 5.2).floor()) as usize;
            for i in 0..n {
                let (a, b) = (lerp(x0, x1, i as f64 / n as f64), lerp(x0, x1, (i + 1) as f64 / n as f64));
                let (ya, yb) = ((deep - 3.4), (deep - 0.4));
                m.tint = rng.range(-60.0, 60.0) as i8;
                m.cube(d.frame, a + 0.2, min(ya, yb), z + 0.02, b - 0.2, max(ya, yb), z + 2.9);
                m.tint = 0;
                m.cube(Mat::Worktop, a + 0.1, min((deep - 3.6), (deep - 3.2)), z + 0.02, b - 0.1, max((deep - 3.6), (deep - 3.2)), z + 1.05);
                m.cube(Mat::Lamp, a + 0.5, (deep - 3.3), z + 2.3, b - 0.5, (deep - 3.1), z + 2.45);
                m.cube(Mat::SignBlue, a + 0.6, (deep - 3.35), z + 2.5, b - 0.6, (deep - 3.3), z + 2.85);
            }
            m.el(Kind::Furniture, "tables");
            let cols = max(1.0, (wide / 3.0).floor()) as usize;
            let tier = max(1.0, ((deep - 4.5) / 2.6).floor()) as usize;
            for j in 0..tier {
                for i in 0..cols {
                    let x = lerp(x0 + 0.6, x1 - 1.6, (i as f64 + 0.2) / cols as f64);
                    let y = (1.0 + 2.6 * j as f64);
                    m.table(x, min(y, y + 0.9), z, 1.0, 0.9, 4);
                }
            }
        }
        "cafe" | "restaurant" => {
            m.el(Kind::Furniture, "counter");
            let (ya, yb) = ((deep - 2.6), (deep - 1.9));
            m.cube(d.frame, x0 + 0.4, min(ya, yb), z + 0.02, x1 - 0.4, max(ya, yb), z + 0.95);
            m.cube(Mat::Worktop, x0 + 0.3, min(ya, yb) - 0.08, z + 0.95, x1 - 0.3, max(ya, yb) + 0.08, z + 1.02);
            m.el(Kind::Furniture, "back bar");
            m.cube(Mat::Oak, x0 + 0.4, min((deep - 0.4), (deep - 0.1)), z + 0.02, x1 - 0.4, max((deep - 0.4), (deep - 0.1)), z + 2.3);
            for k in 0..3 {
                m.tint = rng.range(-60.0, 60.0) as i8;
                m.cube(Mat::Ceramic, x0 + 0.5, min((deep - 0.55), (deep - 0.45)), z + 0.9 + 0.45 * k as f64, x1 - 0.5, max((deep - 0.55), (deep - 0.45)), z + 1.1 + 0.45 * k as f64);
                m.tint = 0;
            }
            m.el(Kind::Furniture, "tables");
            let cols = max(1.0, (wide / 2.4).floor()) as usize;
            let tier = max(1.0, ((deep - 3.6) / 2.3).floor()) as usize;
            for j in 0..tier {
                for i in 0..cols {
                    let x = lerp(x0 + 0.4, x1 - 1.3, (i as f64 + 0.1) / cols as f64);
                    let y = (0.9 + 2.3 * j as f64);
                    m.table(x, min(y, y + 0.8), z, 0.9, 0.8, 2);
                }
            }
            m.el(Kind::Ornament, "pendants");
            for i in 0..cols {
                let x = lerp(x0 + 0.8, x1 - 0.8, (i as f64 + 0.5) / cols as f64);
                m.lathe(Mat::Lamp, x, (1.3), &[(0.0, z + clear - 1.5), (0.14, z + clear - 1.35), (0.0, z + clear - 1.3)], 8, 0.0, TAU, 1);
                m.cube(d.metal, x - 0.01, (1.29), z + clear - 1.3, x + 0.01, (1.31), z + clear - 0.22);
            }
        }
        _ => {
            // An ordinary shop: a wall of shelving, runs of rail or gondola,
            // a till by the way in and a window display behind the glass.
            m.el(Kind::Furniture, "wall shelving");
            for s in [0.0, 1.0] {
                let (a, b) = if s == 0.0 { (x0, x0 + 0.34) } else { (x1 - 0.34, x1) };
                let (ya, yb) = ((1.2), (deep - 0.3));
                m.cube(d.frame, a, min(ya, yb), z + 0.02, b, max(ya, yb), z + 0.12);
                for k in 0..5 {
                    let zz = z + 0.45 + 0.42 * k as f64;
                    m.cube(d.frame, a, min(ya, yb), zz, b, max(ya, yb), zz + 0.035);
                    m.tint = rng.range(-80.0, 80.0) as i8;
                    m.cube(Mat::Linen, a, min(ya, yb) + 0.1, zz + 0.035, b - 0.02, max(ya, yb) - 0.1, zz + 0.3);
                    m.tint = 0;
                }
            }
            m.el(Kind::Furniture, "back wall");
            let (ya, yb) = ((deep - 0.3), (deep - 0.05));
            m.cube(d.frame, x0, min(ya, yb), z + 0.02, x1, max(ya, yb), z + 2.6);
            for k in 0..4 {
                m.tint = rng.range(-80.0, 80.0) as i8;
                m.cube(Mat::Fabric, x0 + 0.3, min((deep - 0.4), (deep - 0.3)), z + 0.55 + 0.5 * k as f64, x1 - 0.3, max((deep - 0.4), (deep - 0.3)), z + 0.9 + 0.5 * k as f64);
                m.tint = 0;
            }
            m.el(Kind::Furniture, "floor fittings");
            let runs = max(1.0, ((wide - 1.6) / 2.6).floor()) as usize;
            let rows5 = max(1.0, ((deep - 3.2) / 2.8).floor()) as usize;
            for j in 0..rows5 {
                for i in 0..runs {
                    let x = lerp(x0 + 1.1, x1 - 1.1, (i as f64 + 0.5) / runs as f64);
                    let y = (2.6 + 2.8 * j as f64);
                    if rng.chance(0.5) {
                        // A rail of hanging clothes.
                        m.cube(d.metal, x - 0.02, y - 0.9, z + 1.55, x + 0.02, y + 0.9, z + 1.6);
                        m.cube(d.metal, x - 0.03, y - 0.03, z + 0.02, x + 0.03, y + 0.03, z + 1.6);
                        let k = 14.0 as usize;
                        for q in 0..k {
                            m.tint = rng.range(-100.0, 60.0) as i8;
                            let v = lerp(y - 0.85, y + 0.85, (q as f64 + 0.5) / k as f64);
                            m.cube(Mat::Fabric, x - 0.2, v - 0.045, z + 0.72, x + 0.2, v + 0.045, z + 1.55);
                            m.tint = 0;
                        }
                    } else {
                        // A low table of folded goods.
                        m.cube(d.frame, x - 0.6, y - 0.5, z + 0.02, x + 0.6, y + 0.5, z + 0.74);
                        for q in 0..3 {
                            m.tint = rng.range(-90.0, 70.0) as i8;
                            m.cube(Mat::Linen, x - 0.5 + 0.36 * q as f64, y - 0.4, z + 0.74, x - 0.18 + 0.36 * q as f64, y + 0.4, z + 0.93);
                            m.tint = 0;
                        }
                    }
                }
            }
            m.el(Kind::Furniture, "till");
            let tx = if rng.chance(0.5) { x0 + 0.5 } else { x1 - 2.2 };
            let (ca, cb) = ((1.0), (1.7));
            m.cube(d.frame, tx, min(ca, cb), z + 0.02, tx + 1.7, max(ca, cb), z + 0.95);
            m.cube(Mat::Worktop, tx - 0.05, min(ca, cb) - 0.05, z + 0.95, tx + 1.75, max(ca, cb) + 0.05, z + 1.02);
            m.cube(Mat::Screen, tx + 0.6, (1.2), z + 1.02, tx + 0.95, (1.25), z + 1.35);
            m.el(Kind::Furniture, "window display");
            for i in 0..2 {
                let x = lerp(x0 + 0.5, x1 - 1.4, i as f64);
                let (pa, pb) = ((0.25), (0.95));
                m.cube(d.frame, x, min(pa, pb), z + 0.02, x + 0.9, max(pa, pb), z + 0.45);
                m.cube(Mat::Plaster, x + 0.3, (0.55), z + 0.45, x + 0.5, (0.75), z + 1.9);
                m.tint = rng.range(-90.0, 90.0) as i8;
                m.cube(Mat::Fabric, x + 0.18, (0.45), z + 1.0, x + 0.62, (0.85), z + 1.65);
                m.tint = 0;
            }
        }
    }
}

// ------------------------------------------------------------------ the void

/// The hole in the slab of one upper floor of the mall.
fn hole(kind: usize, f: usize, xa: f64, xb: f64) -> Vec<[f64; 4]> {
    let mid = (xa + xb) / 2.0;
    let long = xb - xa;
    let h = VOID / 2.0;
    let step = f as f64 - 1.0;
    match kind {
        0 => {
            // An oval: five rectangles that together round the ends.
            let l = min(long * 0.42, 34.0) / 2.0;
            let mut v = Vec::new();
            for i in 0..5 {
                let t = (i as f64 + 0.5) / 5.0;
                let k = h * root(1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0) * 0.82);
                v.push([mid - l + 2.0 * l * (i as f64) / 5.0, -k, mid - l + 2.0 * l * (i as f64 + 1.0) / 5.0, k]);
            }
            v
        }
        1 => vec![[xa + 7.0, -h, xb - 7.0, h]],
        2 => vec![
            [xa + 5.0, -h, xa + 5.0 + min(long * 0.26, 24.0), h],
            [xb - 5.0 - min(long * 0.26, 24.0), -h, xb - 5.0, h],
        ],
        3 => {
            let r = h;
            let mut v = Vec::new();
            for i in 0..5 {
                let t = (i as f64 + 0.5) / 5.0;
                let k = r * root(1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0) * 0.92);
                v.push([mid - r + 2.0 * r * (i as f64) / 5.0, -k, mid - r + 2.0 * r * (i as f64 + 1.0) / 5.0, k]);
            }
            v
        }
        4 => {
            let k = min(h + 1.1 * step, MALL / 2.0 - 2.2);
            vec![[mid - min(long * 0.36, 30.0), -k, mid + min(long * 0.36, 30.0), k]]
        }
        5 => {
            let l = min(long * 0.36, 30.0);
            vec![[mid - l + 4.5 * step, -h, mid + l - 4.5 * step, h]]
        }
        _ => vec![[xa + 4.0, -2.6, xb - 4.0, 2.6]],
    }
}

/// A pair of escalators that rise from `z` along +x, and the well they stand
/// in. Returns how far along they reach.
fn escalators(m: &mut Model, d: &Dress, x: f64, y: f64, z: f64, rise: f64, rng: &mut Rng) -> f64 {
    let run = rise * 1.732;
    let land = 1.6;
    let whole = run + 2.0 * land;
    let w = 1.1;
    m.el(Kind::Stair, "escalator");
    for s in [0.0, 1.0] {
        let v = y + (s - 0.5) * (w + 0.3);
        let (v0, v1) = (v - w / 2.0, v + w / 2.0);
        // The truss, the steps and the comb plates at each end.
        m.cube(d.metal, x, v0, z - 0.55, x + whole, v1, z - 0.05);
        let n = max(4.0, (run / 0.42).floor()) as usize;
        for i in 0..n {
            let t = i as f64 / n as f64;
            let u = x + land + run * t;
            let zz = z + rise * t;
            m.cube(Mat::Steel, u, v0, zz - 0.06, u + 0.42, v1, zz + 0.02);
            m.cube(Mat::Steel, u, v0, zz + 0.02, u + 0.06, v1, zz + 0.24);
        }
        m.cube(Mat::Steel, x, v0, z - 0.06, x + land, v1, z + 0.02);
        m.cube(Mat::Steel, x + land + run, v0, z + rise - 0.06, x + whole, v1, z + rise + 0.02);
        m.el(Kind::Railing, "escalator balustrade");
        for q in [v0 - 0.08, v1 + 0.08] {
            let a = p3(x + land * 0.4, q, z + 0.95);
            let b = p3(x + land + run, q, z + rise + 0.95);
            // A glass sheet that follows the slope, and the handrail on it.
            m.quad(d.rim, a, p3(a.x, a.y, a.z - 0.93), p3(b.x, b.y, b.z - 0.93), b);
            m.bar(d.metal, p3(a.x - land * 0.4, a.y, a.z - 0.02), p3(b.x + land, b.y, b.z - 0.02), 0.07, 0.05);
        }
    }
    let _ = rng;
    whole
}

/// A bridge of the floor across the void.
fn bridge(m: &mut Model, d: &Dress, x: f64, w: f64, z: f64, y0: f64, y1: f64) {
    m.el(Kind::Slab, "bridge");
    m.cube(Mat::Concrete, x - w / 2.0, y0, z - SLAB, x + w / 2.0, y1, z - 0.02);
    m.cube(d.floor, x - w / 2.0, y0, z - 0.02, x + w / 2.0, y1, z);
    glass_rail(m, d, p2(x - w / 2.0, y0), p2(x - w / 2.0, y1), z, 1.12);
    glass_rail(m, d, p2(x + w / 2.0, y1), p2(x + w / 2.0, y0), z, 1.12);
}

// ------------------------------------------------------------------ the core

/// A stair and lift core in one band. `front` puts its doors on the mall
/// side, which is where they belong on the storeys of the mall itself; the
/// same shaft carried up past the mall has its door at the back instead,
/// facing the wing it serves, and the stair is then reached through the lift
/// lobby. Returns the space of the stair, which is an exit, and the lobby.
fn core(m: &mut Model, d: &Dress, x: f64, side: f64, z: f64, clear: f64, rise: f64, top: bool, down: bool, front: bool, mall: usize) -> (usize, usize) {
    let w = 6.8;
    let dep = 6.6;
    let (y0, y1) = if side > 0.0 { (MALL / 2.0, MALL / 2.0 + dep) } else { (-MALL / 2.0 - dep, -MALL / 2.0) };
    let was = m.seat(x, if side > 0.0 { y0 } else { y1 }, 0.0, if side > 0.0 { 0 } else { 2 });
    // In this frame the mall is at y below nought and the core runs to +y.
    let stair = m.space("exit stair", -w / 2.0, 0.1, -w / 2.0 + 3.1, dep - 0.2, clear, 0.0, false);
    m.spaces[stair].exit = true;
    let lobby = m.space("lift lobby", -w / 2.0 + 3.3, 0.1, w / 2.0, dep - 0.2, clear, 0.0, false);
    if !front {
        // The stair is behind the lobby, so it is entered from it.
        m.link(stair, lobby, -w / 2.0 + 3.2, dep / 2.0, 1.1);
    }
    if m.lod == 0 {
        m.el(Kind::Partition, "core wall");
        let gates = vec![door(0.95, 1.25, 2.1), door(w / 2.0 + 1.9, 1.3, 2.2)];
        let shut: Vec<Open> = Vec::new();
        let back = vec![door(w / 2.0 + 1.9, 1.3, 2.2)];
        let through = vec![door(dep / 2.0, 1.1, 2.1)];
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0, 0.0), p2(w / 2.0, 0.0), z, clear, 0.25, if front { &gates } else { &shut });
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0 + 3.2, 0.0), p2(-w / 2.0 + 3.2, dep - 0.1), z, clear, 0.2, if front { &shut } else { &through });
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0, dep - 0.1), p2(w / 2.0, dep - 0.1), z, clear, 0.2, if front { &shut } else { &back });
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0, 0.0), p2(-w / 2.0, dep - 0.1), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Interior, p2(w / 2.0, 0.0), p2(w / 2.0, dep - 0.1), z, clear, 0.2, &[]);
        if !top {
            m.exit_stair(-w / 2.0 + 0.1, 0.3, z, rise, 1.2, down);
        }
        m.lift(-w / 2.0 + 3.6, 0.3, z, rise, true, true);
        m.el(Kind::Ornament, "exit sign");
        if front {
            m.cube(Mat::GreenLight, -w / 2.0 + 0.55, -0.16, z + 2.2, -w / 2.0 + 1.25, -0.12, z + 2.42);
        } else {
            m.cube(Mat::GreenLight, -w / 2.0 + 3.4, dep + 0.02, z + 2.2, -w / 2.0 + 4.1, dep + 0.06, z + 2.42);
        }
    }
    let _ = mall;
    m.frame = was;
    m.check("se.exit.passage", 1.2, 1.2, false);
    (stair, lobby)
}

/// Toilets and a baby room off the mall.
fn toilets(m: &mut Model, d: &Dress, x: f64, side: f64, z: f64, clear: f64) -> usize {
    let w = 7.6;
    let dep = 6.2;
    let (y0, y1) = if side > 0.0 { (MALL / 2.0, MALL / 2.0 + dep) } else { (-MALL / 2.0 - dep, -MALL / 2.0) };
    let was = m.seat(x, if side > 0.0 { y0 } else { y1 }, 0.0, if side > 0.0 { 0 } else { 2 });
    let hall = m.space("toilet lobby", -w / 2.0, 0.1, w / 2.0, 2.4, clear, 0.0, false);
    let a = m.space("toilet", -w / 2.0, 2.4, -0.2, dep - 0.2, clear, 0.0, false);
    let b = m.space("toilet", 0.2, 2.4, w / 2.0, dep - 0.2, clear, 0.0, false);
    way(m, hall, a, -w / 4.0, 2.4, 0.95);
    way(m, hall, b, w / 4.0, 2.4, 0.95);
    if m.lod == 0 {
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0, 0.0), p2(w / 2.0, 0.0), z, clear, 0.2, &[door(w / 2.0 - 0.95, 1.8, 2.3)]);
        m.wall(Kind::Partition, Mat::Partition, p2(-w / 2.0, 2.4), p2(w / 2.0, 2.4), z, clear, 0.12, &[door(w / 4.0, 0.95, 2.1), door(w * 0.75, 0.95, 2.1)]);
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0, 0.0), p2(-w / 2.0, dep - 0.1), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Interior, p2(w / 2.0, 0.0), p2(w / 2.0, dep - 0.1), z, clear, 0.2, &[]);
        m.wall(Kind::Partition, Mat::Interior, p2(-w / 2.0, dep - 0.1), p2(w / 2.0, dep - 0.1), z, clear, 0.2, &[]);
        m.el(Kind::Slab, "tiled floor");
        m.cube(Mat::Tile, -w / 2.0, 0.1, z + 0.001, w / 2.0, dep - 0.2, z + 0.02);
        for s in [-1.0, 1.0] {
            let bx = s * (w / 4.0);
            for i in 0..3 {
                let u = bx - 1.6 + 1.15 * i as f64;
                m.el(Kind::Partition, "cubicle");
                m.cube(Mat::Partition, u, dep - 1.9, z + 0.15, u + 0.04, dep - 0.2, z + 2.05);
                m.bath(u + 0.3, dep - 1.1, z);
            }
            m.el(Kind::Furniture, "basins");
            m.cube(Mat::Worktop, bx - 1.6, 2.5, z + 0.8, bx + 1.6, 3.1, z + 0.86);
            m.el(Kind::Ornament, "mirror");
            m.cube(Mat::Mirror, bx - 1.6, 2.46, z + 1.0, bx + 1.6, 2.5, z + 2.1);
        }
        m.el(Kind::Ornament, "toilet sign");
        m.cube(Mat::DarkMetal, -0.4, -0.13, z + 2.4, 0.4, -0.1, z + 2.7);
    }
    let _ = d;
    let _ = y0;
    let _ = y1;
    m.frame = was;
    hall
}

// ----------------------------------------------------------------- surfaces

/// A floor plate that follows the block, in fine strips, with holes in it.
fn plate(m: &mut Model, mat: Mat, out: &Vec<V2>, x0: f64, x1: f64, z0: f64, z1: f64, holes: &Vec<[f64; 4]>, inset: f64) {
    let n = max(2.0, ((x1 - x0) / 1.1).floor()) as usize;
    for i in 0..n {
        let a = lerp(x0, x1, i as f64 / n as f64);
        let b = lerp(x0, x1, (i + 1) as f64 / n as f64);
        let mid = (a + b) / 2.0;
        let up = reach(out, mid, true) - inset;
        let dn = reach(out, mid, false) - inset;
        if up + dn < 1.0 {
            continue;
        }
        deck(m, mat, [a, -dn, b, up], z0, z1, holes);
    }
}

/// A block of a thousand rooms cannot carry furniture in every one of them and
/// still be drawn in a browser. The flats are fitted out in the order they are
/// built, from the lowest storey up, until the model has spent its share; the
/// repeats above that keep their walls, doors and fittings and stand empty.
/// The houses on the roof are furnished whatever is left, because they are
/// what the block is looked at for.
fn fit_more(m: &Model) -> bool {
    m.lod == 0 && m.triangles() < 1_100_000
}

/// What the houses on the roof may spend: the rest of the block's share.
fn fit_roof(m: &Model) -> bool {
    m.lod == 0 && m.triangles() < 1_700_000
}

/// A floor or a roof over one wing, following the outline of the block rather
/// than a rectangle, so that the slab reaches as far as the wall does and no
/// room is left open to the sky. Returns the area it covered.
fn wing_deck(m: &mut Model, mat: Mat, out: &Vec<V2>, x0: f64, x1: f64, y0: f64, up: bool, z0: f64, z1: f64) -> f64 {
    let n = max(2.0, ((x1 - x0) / 2.2).floor()) as usize;
    let mut area = 0.0;
    for i in 0..n {
        let xa = lerp(x0, x1, i as f64 / n as f64);
        let xb = lerp(x0, x1, (i + 1) as f64 / n as f64);
        let mid = (xa + xb) / 2.0;
        let r = reach(out, mid, up) - 0.3;
        if r - y0 < 3.0 {
            continue;
        }
        let (a, b) = if up { (y0, r) } else { (-r, -y0) };
        m.cube(mat, xa, a, z0, xb, b, z1);
        area += (xb - xa) * (r - y0);
    }
    area
}

/// One storey of the outside wall, in the chosen facade system. `segs` are the
/// stretches that belong to rooms, so that windows never cross a partition.
fn skin(m: &mut Model, d: &Dress, a: V2, b: V2, z: f64, h: f64, level: usize, shops: bool, gaps: &Vec<(f64, f64)>, rng: &mut Rng) -> f64 {
    let l = along(a, b);
    if l.l < 0.6 {
        return 0.0;
    }
    let was = m.tint;
    m.tint = d.tint;
    let bay = match d.skin {
        0 => 3.6,
        1 => 4.4,
        2 => 3.2,
        3 => 3.0,
        4 => 2.9,
        5 => 3.4,
        6 => 5.0,
        7 => 3.8,
        8 => 3.6,
        _ => 2.6,
    };
    let n = max(1.0, (l.l / bay).floor()) as usize;
    let step = l.l / n as f64;
    let mut glass = 0.0;
    let mut opens: Vec<Open> = Vec::new();
    if shops {
        // At the street the ground floor is nearly all glass.
        for i in 0..n {
            let u = step * (i as f64 + 0.5);
            let w = step - 0.55;
            opens.push(Open { u, w, sill: 0.25, head: h - 1.1, top: Top::Flat, fill: Fill::Window(max(2.0, (w / 1.3).floor()) as u8, 2) });
            glass += w * (h - 1.35);
        }
    } else {
        let (sill, head, share) = match d.skin {
            0 => (0.75, h - 0.85, 0.62),
            1 => (0.05, h - 0.5, 0.86),
            2 => (0.65, h - 0.75, 0.6),
            3 => (0.9, h - 1.1, 0.5),
            4 => (0.85, h - 0.9, 0.52),
            5 => (0.6, h - 0.8, 0.56),
            6 => (0.55, h - 0.45, 0.9),
            7 => (0.3, h - 0.5, 0.78),
            8 => (0.5, h - 0.7, 0.68),
            _ => (0.95, h - 1.15, 0.44),
        };
        // The bays are grouped, not one endless rhythm: a run of wide windows
        // and then a narrow one over the pier. The group changes with the
        // storey, so no two floors read the same, and the top floor is an
        // attic band with its windows drawn in.
        let group = 3 + (level + d.skin) % 3;
        let crest = level == d.crest && level > 0;
        let (sill, head) = if crest { (sill + 0.32, head - 0.22) } else { (sill, head) };
        for i in 0..n {
            let u = step * (i as f64 + 0.5);
            let pier = n > 2 && i % group == group - 1;
            let w = step * share * if pier { 0.58 } else { 1.0 };
            opens.push(Open { u, w, sill, head, top: Top::Flat, fill: Fill::Window(max(1.0, (w / 0.9).floor()) as u8, 2) });
            glass += w * (head - sill);
        }
    }
    // Where a bridge comes in from a core shaft the wall opens for the whole
    // width of it. A window with a room on both sides is not a window, and
    // the bridge has to get through: the windows in the way come out and an
    // opening takes their place.
    if !gaps.is_empty() {
        let mut keep: Vec<Open> = Vec::new();
        for o in opens.iter() {
            let mut hit = false;
            for g in gaps.iter() {
                if o.u + o.w / 2.0 > g.0 && o.u - o.w / 2.0 < g.1 {
                    hit = true;
                }
            }
            if !hit {
                keep.push(*o);
            }
        }
        for g in gaps.iter() {
            let (g0, g1) = (max(0.06, min(g.0, g.1)), min(l.l - 0.06, max(g.0, g.1)));
            if g1 - g0 < 0.8 {
                continue;
            }
            keep.push(void((g0 + g1) / 2.0, g1 - g0, 0.0, h - 0.06, Top::Flat));
        }
        // A wall is drawn along its openings in turn, so they go back in the
        // order they stand in.
        for i in 1..keep.len() {
            let mut j = i;
            while j > 0 && keep[j - 1].u > keep[j].u {
                let swap = keep[j - 1];
                keep[j - 1] = keep[j];
                keep[j] = swap;
                j -= 1;
            }
        }
        glass = 0.0;
        for o in keep.iter() {
            if o.fill != Fill::Void {
                glass += o.w * (o.head - o.sill);
            }
        }
        opens = keep;
    }
    let t = if shops { 0.4 } else { 0.42 };
    m.wall(Kind::Wall, if shops { d.trim } else { d.wall }, a, b, z, h, t, &opens);
    if m.lod == 0 && !shops && level >= d.homes && level < 99 {
        // Homes stand out from offices: a balcony at every third bay, moved
        // along by one bay from storey to storey, so they never stack into a
        // column and the wall is read across as well as up.
        m.el(Kind::Slab, "balcony");
        let off = level % 3;
        for (i, o) in opens.iter().enumerate() {
            if (i + off) % 3 != 0 || o.w < 1.1 || o.fill == Fill::Void {
                continue;
            }
            let (u0, u1) = (o.u - o.w / 2.0 - 0.45, o.u + o.w / 2.0 + 0.45);
            m.block(d.trim, &l, u0, u1, 0.3, 1.45, z - 0.18, z + 0.04);
            m.block(d.glass, &l, u0 + 0.06, u1 - 0.06, 1.37, 1.43, z + 0.04, z + 1.02);
            m.block(d.metal, &l, u0, u1, 1.35, 1.45, z + 1.02, z + 1.09);
            m.block(d.metal, &l, u0, u0 + 0.07, 0.3, 1.45, z + 0.04, z + 1.09);
            m.block(d.metal, &l, u1 - 0.07, u1, 0.3, 1.45, z + 0.04, z + 1.09);
        }
    }
    if m.lod == 0 && !shops && level == d.crest && level > 0 {
        // A cornice marks the attic storey off from the floors below.
        m.el(Kind::Ornament, "cornice");
        m.block(d.trim, &l, 0.0, l.l, 0.1, 0.52, z - 0.14, z + 0.14);
    }
    if m.lod == 0 {
        match d.skin {
            // Deep reveals, and a sill course under each window.
            0 => {
                for o in opens.iter() {
                    m.el(Kind::Ornament, "reveal");
                    for s in [-1.0, 1.0] {
                        m.block(d.trim, &l, o.u + s * o.w / 2.0 - 0.1, o.u + s * o.w / 2.0 + 0.1, 0.06, 0.36, z + o.sill, z + o.head);
                    }
                }
                if !opens.is_empty() {
                    // One string course under all of them, so the wall is
                    // banded by storey and not pricked out window by window.
                    m.el(Kind::Ornament, "string course");
                    let o = &opens[0];
                    m.block(d.trim, &l, 0.0, l.l, 0.06, 0.44, z + o.sill - 0.14, z + o.sill);
                }
            }
            // Bands of white and dark glass, offset storey by storey, after
            // the bark of a birch.
            1 => {
                m.el(Kind::CurtainWall, "glass bands");
                let k = max(3.0, (l.l / 1.15).floor()) as usize;
                let shift = (level % 3) as f64 * 0.37;
                for i in 0..k {
                    let u0 = l.l * (i as f64 + shift * 0.3) / k as f64;
                    let u1 = l.l * (i as f64 + 0.94 + shift * 0.3) / k as f64;
                    if u1 > l.l {
                        continue;
                    }
                    let dark = (i + level * 2) % 3 == 0;
                    m.block(if dark { Mat::Glazing } else { Mat::Whitewash }, &l, u0, u1, 0.23, 0.27, z + 0.08, z + h - 0.08);
                    m.block(d.metal, &l, u1, min(l.l, u1 + 0.07), 0.2, 0.3, z, z + h);
                }
                m.block(d.metal, &l, 0.0, l.l, 0.2, 0.3, z + h - 0.08, z + h);
            }
            // Standing seam, with the window frames in gilt.
            2 => {
                m.el(Kind::Ornament, "standing seam");
                let k = max(3.0, (l.l / 0.42).floor()) as usize;
                for i in 0..k + 1 {
                    let u = l.l * i as f64 / k as f64;
                    m.block(d.wall, &l, u - 0.025, u + 0.025, 0.2, 0.28, z, z + h);
                }
                for o in opens.iter() {
                    m.el(Kind::Ornament, "gilt frame");
                    for s in [-1.0, 1.0] {
                        m.block(Mat::Gold, &l, o.u + s * o.w / 2.0 - 0.07, o.u + s * o.w / 2.0 + 0.07, 0.17, 0.3, z + o.sill - 0.07, z + o.head + 0.07);
                    }
                    m.block(Mat::Gold, &l, o.u - o.w / 2.0 - 0.07, o.u + o.w / 2.0 + 0.07, 0.17, 0.3, z + o.sill - 0.07, z + o.sill + 0.07);
                    m.block(Mat::Gold, &l, o.u - o.w / 2.0 - 0.07, o.u + o.w / 2.0 + 0.07, 0.17, 0.3, z + o.head - 0.07, z + o.head + 0.07);
                }
            }
            // Vertical fins of larch, close before the wall.
            3 => {
                m.el(Kind::Ornament, "larch fins");
                let k = max(4.0, (l.l / 0.33).floor()) as usize;
                for i in 0..k + 1 {
                    let u = limit(l.l * i as f64 / k as f64, 0.0, l.l);
                    m.block(d.trim, &l, u - 0.035, u + 0.035, 0.22, 0.42, z, z + h);
                }
            }
            // Brick piers between recessed spandrels.
            4 => {
                for i in 0..n + 1 {
                    m.el(Kind::Wall, "pier");
                    let u = limit(step * i as f64, 0.0, l.l);
                    m.block(d.wall, &l, u - 0.3, u + 0.3, 0.2, 0.42, z, z + h);
                }
                m.el(Kind::Ornament, "band course");
                m.block(d.trim, &l, 0.0, l.l, 0.2, 0.33, z + h - 0.3, z + h - 0.16);
            }
            // Limestone frames round each window.
            5 => {
                for o in opens.iter() {
                    m.el(Kind::Ornament, "stone frame");
                    for s in [-1.0, 1.0] {
                        m.block(d.trim, &l, o.u + s * (o.w / 2.0 + 0.16) - 0.16, o.u + s * (o.w / 2.0 + 0.16) + 0.16, 0.18, 0.36, z + o.sill - 0.2, z + o.head + 0.24);
                    }
                    m.block(d.trim, &l, o.u - o.w / 2.0 - 0.32, o.u + o.w / 2.0 + 0.32, 0.18, 0.4, z + o.sill - 0.2, z + o.sill);
                    m.block(d.trim, &l, o.u - o.w / 2.0 - 0.32, o.u + o.w / 2.0 + 0.32, 0.18, 0.38, z + o.head, z + o.head + 0.24);
                }
            }
            // Ribbons of glass between flat bands.
            6 => {
                m.el(Kind::Ornament, "spandrel band");
                m.block(d.trim, &l, 0.0, l.l, 0.19, 0.34, z + h - 0.62, z + h);
                m.block(d.trim, &l, 0.0, l.l, 0.19, 0.3, z, z + 0.42);
            }
            // A mesh of copper rods hung before the glass.
            7 => {
                m.el(Kind::Ornament, "copper mesh");
                let k = max(5.0, (l.l / 0.3).floor()) as usize;
                for i in 0..k + 1 {
                    let u = limit(l.l * i as f64 / k as f64, 0.0, l.l);
                    m.block(d.trim, &l, u - 0.02, u + 0.02, 0.44, 0.48, z, z + h);
                }
                let v = max(3.0, (h / 0.6).floor()) as usize;
                for i in 0..v + 1 {
                    let zz = z + h * i as f64 / v as f64;
                    m.block(d.trim, &l, 0.0, l.l, 0.445, 0.475, zz - 0.02, zz + 0.02);
                }
            }
            // Folded panels that catch the light.
            8 => {
                m.el(Kind::Ornament, "folded panels");
                let k = max(3.0, (l.l / 1.3).floor()) as usize;
                for i in 0..k {
                    let u0 = l.l * i as f64 / k as f64;
                    let u1 = l.l * (i + 1) as f64 / k as f64;
                    let mid = (u0 + u1) / 2.0;
                    let out = if i % 2 == 0 { 0.52 } else { 0.3 };
                    let a0 = l.at(u0, 0.21, z);
                    let b0 = l.at(mid, out, z);
                    let c0 = l.at(u1, 0.21, z);
                    let a1 = l.at(u0, 0.21, z + h);
                    let b1 = l.at(mid, out, z + h);
                    let c1 = l.at(u1, 0.21, z + h);
                    m.quad(d.wall, a0, b0, b1, a1);
                    m.quad(d.wall, b0, c0, c1, b1);
                }
            }
            // Close-spaced charred boards.
            _ => {
                m.el(Kind::Ornament, "charred boards");
                let k = max(4.0, (h / 0.22).floor()) as usize;
                for i in 0..k {
                    let zz = z + h * (i as f64 + 0.5) / k as f64;
                    m.block(d.wall, &l, 0.0, l.l, 0.2, 0.29, zz - 0.09, zz + 0.09);
                }
            }
        }
    }
    let _ = rng;
    m.tint = was;
    glass
}

// ------------------------------------------------------------- the quarter

/// Everything the storeys share.
struct Quarter {
    out: Vec<V2>,
    x0: f64,
    x1: f64,
    xa: f64,
    xb: f64,
    mall: usize,
    atrium: usize,
    /// Where the cores stand, and where the passages cross.
    cores: Vec<f64>,
    cross: Vec<f64>,
    loo: f64,
}

/// A slot that no shop may take: a core, the toilets or a cross passage.
fn slots(q: &Quarter, side: f64) -> Vec<(f64, f64, usize)> {
    let mut v: Vec<(f64, f64, usize)> = Vec::new();
    for x in q.cores.iter() {
        v.push((x - 3.6, x + 3.6, 0));
    }
    for x in q.cross.iter() {
        v.push((x - 4.0, x + 4.0, 2));
    }
    if side > 0.0 {
        v.push((q.loo - 4.1, q.loo + 4.1, 1));
    }
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v[j - 1].0 > v[j].0 {
            v.swap(j - 1, j);
            j -= 1;
        }
    }
    v
}

/// The roof over the atrium: a glazed vault or a ridge on steel trusses.
fn atrium_roof(m: &mut Model, d: &Dress, q: &Quarter, z: f64, rng: &mut Rng) {
    let (xa, xb) = (q.xa - 1.0, q.xb + 1.0);
    let half = MALL / 2.0 + 1.6;
    let rise = min(half * 0.75, 6.0);
    m.el(Kind::Roof, "atrium roof");
    let n = max(6.0, ((xb - xa) / 2.6).floor()) as usize;
    let k = 9;
    let mut g: Vec<Vec<V3>> = Vec::new();
    for i in 0..n + 1 {
        let x = lerp(xa, xb, i as f64 / n as f64);
        let mut row = Vec::new();
        for j in 0..k + 1 {
            let t = j as f64 / k as f64;
            let y = lerp(-half, half, t);
            let zz = z + rise * root(max(0.0, 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0)));
            row.push(p3(x, y, zz));
        }
        g.push(row);
    }
    m.grid(Mat::Glass, &g, false, 1);
    if m.lod == 0 {
        // Arched trusses across, and purlins along.
        m.el(Kind::Beam, "roof truss");
        let trusses = max(3.0, ((xb - xa) / 5.2).floor()) as usize;
        for i in 0..trusses + 1 {
            let x = lerp(xa, xb, i as f64 / trusses as f64);
            for j in 0..k {
                let t0 = j as f64 / k as f64;
                let t1 = (j + 1) as f64 / k as f64;
                let p = |t: f64| p3(x, lerp(-half, half, t), z + rise * root(max(0.0, 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0))));
                m.bar(d.metal, p(t0), p(t1), 0.14, 0.3);
                let low = |t: f64| p3(x, lerp(-half, half, t), z + rise * root(max(0.0, 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0))) - 0.95);
                m.bar(d.metal, low(t0), low(t1), 0.1, 0.1);
                m.bar(d.metal, p(t0), low(t1), 0.05, 0.05);
            }
        }
        m.el(Kind::Beam, "purlin");
        for j in 0..k + 1 {
            let t = j as f64 / k as f64;
            let y = lerp(-half, half, t);
            let zz = z + rise * root(max(0.0, 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0)));
            m.bar(d.metal, p3(xa, y, zz - 0.09), p3(xb, y, zz - 0.09), 0.07, 0.11);
        }
    }
    let _ = rng;
}

/// The cellar: parking bays round an aisle, with a loading dock and plant.
fn cellar(m: &mut Model, d: &Dress, q: &Quarter, rng: &mut Rng) {
    let z = -CELLAR;
    let clear = CELLAR - SLAB;
    m.storey = 0;
    m.storeys.push(Storey { level: z, height: CELLAR });
    let (xa, xb) = (q.xa, q.xb);
    m.el(Kind::Slab, "cellar slab");
    plate(m, Mat::Concrete, &q.out, q.x0, q.x1, z - 0.45, z, &Vec::new(), 0.3);
    // The wall that holds the earth back and carries the ground floor at the
    // edge of the block. It follows the floor, step by step, as the slab does.
    if m.lod == 0 {
        m.el(Kind::Wall, "retaining wall");
        let n = max(2.0, ((q.x1 - q.x0) / 1.1).floor()) as usize;
        let (mut first, mut last) = ((0.0, 0.0), (0.0, 0.0));
        let mut step = (0.0, 0.0);
        for i in 0..n {
            let a = lerp(q.x0, q.x1, i as f64 / n as f64);
            let b = lerp(q.x0, q.x1, (i + 1) as f64 / n as f64);
            let mid = (a + b) / 2.0;
            let up = reach(&q.out, mid, true) - 0.3;
            let dn = reach(&q.out, mid, false) - 0.3;
            if up + dn < 1.0 {
                continue;
            }
            if first.0 == 0.0 && first.1 == 0.0 {
                first = (a, up);
                m.wall(Kind::Wall, Mat::Concrete, p2(a, -dn), p2(a, up), z, CELLAR, 0.35, &[]);
            } else {
                // Where the block is wider or narrower than the step before,
                // the wall turns the corner, so that it closes all the way
                // round and leaves no open end in the plan.
                if up != step.0 {
                    m.wall(Kind::Wall, Mat::Concrete, p2(a, step.0), p2(a, up), z, CELLAR, 0.35, &[]);
                }
                if dn != step.1 {
                    m.wall(Kind::Wall, Mat::Concrete, p2(a, -step.1), p2(a, -dn), z, CELLAR, 0.35, &[]);
                }
            }
            step = (up, dn);
            last = (b, up);
            m.wall(Kind::Wall, Mat::Concrete, p2(a, up), p2(b, up), z, CELLAR, 0.35, &[]);
            m.wall(Kind::Wall, Mat::Concrete, p2(b, -dn), p2(a, -dn), z, CELLAR, 0.35, &[]);
            let _ = first;
        }
        if last.0 != 0.0 {
            m.wall(Kind::Wall, Mat::Concrete, p2(last.0, last.1), p2(last.0, -step.1), z, CELLAR, 0.35, &[]);
        }
    }
    let hall = m.space("parking aisle", xa, -MALL / 2.0 - 1.0, xb, MALL / 2.0 + 1.0, clear, 0.0, false);
    // The stairs of the cores come down to here, and each is a way out.
    for x in q.cores.iter() {
        for t in [1.0, -1.0] {
            // The front wall of the stair stands on the edge of the aisle, not
            // 0.8 m inside it: the door is in that wall, and the stair must not
            // take floor that the aisle already has. The stair keeps its depth.
            let (a, b) = (t * (MALL / 2.0 + 1.0), t * (MALL / 2.0 + 6.3));
            let s = m.space("exit stair", *x - 3.4, min(a, b), *x - 0.3, max(a, b), clear, 0.0, false);
            m.spaces[s].exit = true;
            way(m, hall, s, *x - 1.85, t * (MALL / 2.0 + 1.0), 1.25);
            m.check("se.exit.door", 1.25, 1.15, false);
            if m.lod == 0 {
                m.el(Kind::Partition, "stair wall");
                m.wall(Kind::Partition, Mat::Interior, p2(*x - 3.4, a), p2(*x - 0.3, a), z, clear, 0.22, &[door(1.55, 1.25, 2.1)]);
                m.wall(Kind::Partition, Mat::Interior, p2(*x - 3.4, a), p2(*x - 3.4, b), z, clear, 0.22, &[]);
                m.wall(Kind::Partition, Mat::Interior, p2(*x - 0.3, a), p2(*x - 0.3, b), z, clear, 0.22, &[]);
                m.el(Kind::Ornament, "exit sign");
                m.cube(Mat::GreenLight, *x - 2.3, a - t * 0.1, z + 2.2, *x - 1.6, a - t * 0.04, z + 2.42);
            }
        }
    }
    let mut bays = 0;
    for side in [-1.0, 1.0] {
        // The stairs of the cores come down in front of the bays. A bay is
        // laid in a length of wall between them, so that no bay is recorded
        // over a stair that stands in it.
        let mut spans: Vec<(f64, f64)> = vec![(xa + 1.0, xb)];
        for cx in q.cores.iter() {
            let (ca, cb) = (*cx - 3.6, *cx - 0.1);
            let mut cut: Vec<(f64, f64)> = Vec::new();
            for sp in spans.iter() {
                if cb <= sp.0 || ca >= sp.1 {
                    cut.push(*sp);
                    continue;
                }
                if sp.0 < ca {
                    cut.push((sp.0, ca));
                }
                if cb < sp.1 {
                    cut.push((cb, sp.1));
                }
            }
            spans = cut;
        }
        for span in spans.iter() {
        let mut x = span.0;
        while x < span.1 - 6.0 {
            let deep = min(reach(&q.out, x + 3.0, side > 0.0) - MALL / 2.0 - 1.4, 18.0);
            if deep < 5.0 {
                x += 6.0;
                continue;
            }
            let wide = min(span.1 - x, 16.0);
            let name = if bays == 0 { "loading dock" } else if bays == 1 { "plant room" } else { "parking" };
            let (y0, y1) = if side > 0.0 { (MALL / 2.0 + 1.0, MALL / 2.0 + 1.0 + deep) } else { (-MALL / 2.0 - 1.0 - deep, -MALL / 2.0 - 1.0) };
            let s = m.space(name, x, y0, x + wide, y1, clear, 0.0, false);
            let edge = if side > 0.0 { y0 } else { y1 };
            way(m, hall, s, x + wide * 0.25, edge, 3.2);
            if wide > 9.0 {
                way(m, hall, s, x + wide * 0.75, edge, 3.2);
            }
            // A bay has no wall along the aisle. The plan records each way
            // into it as an opening of its own width, so that the ways can
            // be measured; the rest of the front has nothing built on it and
            // so has no line.
            if m.lod == 0 {
                m.line(4, p2(x + wide * 0.25 - 1.6, edge), p2(x + wide * 0.25 + 1.6, edge), 0.0);
                if wide > 9.0 {
                    m.line(4, p2(x + wide * 0.75 - 1.6, edge), p2(x + wide * 0.75 + 1.6, edge), 0.0);
                }
            }
            if m.lod == 0 && name == "parking" {
                m.el(Kind::Road, "bay markings");
                let n = max(1.0, (wide / 2.6).floor()) as usize;
                for i in 0..n + 1 {
                    let u = x + wide * i as f64 / n as f64;
                    m.cube(Mat::Whitewash, u - 0.05, min(y0, y1) + 0.3, z + 0.001, u + 0.05, min(y0, y1) + 0.3 + min(deep, 5.0), z + 0.012);
                }
                for i in 0..n {
                    if rng.chance(0.55) {
                        continue;
                    }
                    let u = x + wide * (i as f64 + 0.5) / n as f64;
                    m.el(Kind::Furniture, "car");
                    m.tint = rng.range(-90.0, 90.0) as i8;
                    let cy = min(y0, y1) + 0.9;
                    m.cube(Mat::CarPaint, u - 0.85, cy, z + 0.3, u + 0.85, cy + 4.3, z + 1.1);
                    m.cube(Mat::Glass, u - 0.78, cy + 1.1, z + 1.1, u + 0.78, cy + 3.0, z + 1.45);
                    m.tint = 0;
                    for (wx, wy) in [(-0.85, 0.8), (0.85, 0.8), (-0.85, 3.2), (0.85, 3.2)] {
                        m.cube(Mat::Rubber, u + wx - 0.05, cy + wy - 0.33, z + 0.02, u + wx + 0.05, cy + wy + 0.33, z + 0.68);
                    }
                }
            }
            bays += 1;
            x += wide;
        }
        }
    }
    if m.lod == 0 {
        m.el(Kind::Slab, "cellar deck");
        plate(m, Mat::Asphalt, &q.out, q.x0, q.x1, z, z + 0.02, &Vec::new(), 0.35);
    }
    let _ = d;
    // The ramp up to the street, at the far end.
    let rx = q.x1 - 12.0;
    m.el(Kind::Road, "ramp");
    let n = 14;
    for i in 0..n {
        let t = i as f64 / n as f64;
        let t1 = (i + 1) as f64 / n as f64;
        let y = lerp(MALL / 2.0 + 1.0, reach(&q.out, rx, true) + 7.0, t);
        let y1 = lerp(MALL / 2.0 + 1.0, reach(&q.out, rx, true) + 7.0, t1);
        m.cube(Mat::Asphalt, rx - 3.2, y, z + CELLAR * t - 0.3, rx + 3.2, y1 + 0.02, z + CELLAR * t1);
    }
    way(m, hall, OUTSIDE, rx, MALL / 2.0 + 1.0, 3.2);
}

/// One floor of the mall: the concourse, the units each side with their
/// shopfronts and interiors, the service corridors, the cores and the toilets.
fn mall_floor(m: &mut Model, d: &Dress, q: &Quarter, f: usize, anchor: usize, used: &mut Vec<usize>, under: &mut Vec<(usize, usize)>, rng: &mut Rng) -> usize {
    let z = f as f64 * RISE;
    let clear = RISE - SLAB;
    let last = f + 1 == q.mall;
    m.storey = f as i32 + 1;
    m.storeys.push(Storey { level: z, height: RISE });
    let near = m.lod == 0;
    let mut holes: Vec<[f64; 4]> = Vec::new();
    if f > 0 {
        for h in hole(q.atrium, f, q.xa, q.xb).iter() {
            m.void(h);
            holes.push(*h);
        }
    }
    m.el(Kind::Slab, "floor slab");
    plate(m, Mat::Concrete, &q.out, q.x0, q.x1, z - SLAB, z - 0.02, &holes, 0.3);
    if near {
        plate(m, d.floor, &q.out, q.x0, q.x1, z - 0.02, z, &holes, 0.3);
    }
    // Bridges across the void, where the floor has shops along both of its
    // sides and the walk would otherwise go all the way round.
    if f > 0 && near && !holes.is_empty() {
        let mut vx0 = holes[0][0];
        let mut vx1 = holes[0][2];
        for h in holes.iter() {
            vx0 = min(vx0, h[0]);
            vx1 = max(vx1, h[2]);
        }
        let n = max(1.0, ((vx1 - vx0) / 17.0).floor()) as usize;
        for i in 0..n {
            let x = lerp(vx0 + 2.6, vx1 - 2.6, (i as f64 + 0.5) / n as f64);
            for h in holes.iter() {
                if x > h[0] + 1.7 && x < h[2] - 1.7 && h[3] - h[1] > 2.6 {
                    bridge(m, d, x, 2.6, z, h[1] - 0.35, h[3] + 0.35);
                    break;
                }
            }
        }
    }
    let hall = m.space("mall", q.xa, -MALL / 2.0, q.xb, MALL / 2.0, clear, 0.0, false);
    m.check("se.exit.passage", MALL / 2.0 - VOID / 2.0, 1.2, false);
    m.check("corridor.width", MALL / 2.0 - VOID / 2.0, 1.118, false);
    // The two ends of the mall are its main doors: a glazed screen with two
    // pairs of doors in it. The doors used to be recorded 2.4 m apart with
    // nothing drawn at the end of the mall at all, so each of them named an
    // opening that the plan did not have, and two openings 3.6 m wide 2.4 m
    // apart would have run into one another.
    if f == 0 {
        for x in [q.xa, q.xb] {
            way(m, hall, OUTSIDE, x, -2.6, 3.6);
            way(m, hall, OUTSIDE, x, 2.6, 3.6);
            if m.lod == 0 {
                let gates = vec![door(MALL / 2.0 - 2.6, 3.6, 2.6), door(MALL / 2.0 + 2.6, 3.6, 2.6)];
                m.wall(Kind::CurtainWall, Mat::Glass, p2(x, -MALL / 2.0), p2(x, MALL / 2.0), z, clear, 0.2, &gates);
            }
        }
    }
    // The cores of this storey, to join to the ones below.
    let mut here: Vec<(usize, usize)> = Vec::new();
    for side in [1.0, -1.0] {
        // The cores and the toilets, which no shop may take.
        let mut svc: Vec<(f64, f64, usize)> = Vec::new();
        for x in q.cores.iter() {
            let (stair, lobby) = core(m, d, *x, side, z, clear, RISE, last, f == 0, true, q.mall);
            // The core is seated in its own frame, which is turned about on
            // the south side of the mall, so its two doors are at x minus or
            // plus these, with the side, and not always to the same hand.
            way(m, hall, stair, *x - side * 2.45, side * MALL / 2.0, 1.25);
            way(m, hall, lobby, *x + side * 1.9, side * MALL / 2.0, 1.3);
            m.check("se.exit.door", 1.25, 1.15, false);
            // The flight and the lift go down to the storey below, which is
            // the way out of every floor above the mall.
            let step = here.len();
            if step < under.len() {
                // The same turn about applies here: on the south side the
                // flight and the lift stand at x plus these, not minus, and
                // the link was recorded 2.8 m outside the stair it names.
                m.link(stair, under[step].0, *x - side * 2.45, side * (MALL / 2.0 + 1.6), 1.25);
                m.link(lobby, under[step].1, *x + side * 1.4, side * (MALL / 2.0 + 1.6), 1.3);
            }
            here.push((stair, lobby));
            // Behind the core, a goods lobby that the service corridors run
            // into, so that nobody walks the whole length of the block.
            // `reach` is measured from the middle of the mall, and the depth
            // a shop is cut from is measured from its edge, so the half width
            // of the mall comes off before the band is split. Without that
            // the lobby ran 6.6 m past the back wall of the block.
            let far = reach(&q.out, *x, side > 0.0) - 0.4;
            let (sell, _, _) = split(max(0.0, far - MALL / 2.0));
            let (a, b) = (MALL / 2.0 + 6.5, min(MALL / 2.0 + sell + BACK, far));
            if b - a < 2.0 {
                continue;
            }
            let (y0, y1) = if side > 0.0 { (a, b) } else { (-b, -a) };
            let gl = m.space("goods lobby", *x - 3.4, y0, *x + 3.4, y1, clear, 0.0, false);
            way(m, lobby, gl, *x + side * 1.4, side * a, 1.4);
            m.check("se.exit.passage", 1.4, 1.2, false);
            svc.push((*x - 3.4, *x + 3.4, gl));
            if m.lod == 0 {
                m.el(Kind::Slab, "service floor");
                m.cube(Mat::Concrete, *x - 3.4, min(y0, y1), z + 0.001, *x + 3.4, max(y0, y1), z + 0.02);
                m.el(Kind::Partition, "goods lobby wall");
                m.wall(Kind::Partition, Mat::Interior, p2(*x - 3.4, side * a), p2(*x + 3.4, side * a), z, clear, 0.2, &[door(3.4 + side * 1.4, 1.4, 2.2)]);
                m.lift(*x - 2.6, min(y0, y1) + 0.3, z, RISE, false, false);
            }
        }
        if side > 0.0 {
            let loo = toilets(m, d, q.loo, side, z, clear);
            // The block stands on q.loo, and its door is drawn 0.95 m to one
            // hand of that. It was recorded 2.9 m to the other hand, where
            // the plan has the front of the next shop along.
            way(m, hall, loo, q.loo - side * 0.95, side * MALL / 2.0, 1.8);
            m.check("se.turn", 1.6, 1.5, false);
        }
        // Free stretches between them.
        let sl = slots(q, side);
        let mut segs: Vec<(f64, f64)> = Vec::new();
        let mut cur = q.xa;
        for s in sl.iter() {
            if s.0 > cur + 6.0 {
                segs.push((cur, s.0));
            }
            cur = max(cur, s.1);
        }
        if q.xb > cur + 6.0 {
            segs.push((cur, q.xb));
        }
        for (si, seg) in segs.iter().enumerate() {
            let mut big: Vec<(usize, usize, f64)> = Vec::new();
            if si == 0 && side < 0.0 && f == 0 {
                big.push((0, 0, 38.0));
            }
            if si == 0 && side > 0.0 && f == 0 && segs.len() > 1 {
                big.push((7, 0, 44.0));
            }
            if si == 0 && last && side > 0.0 {
                big.push((anchor, 0, 34.0));
            }
            if si == 0 && last && side < 0.0 {
                big.push((6, 0, 30.0));
            }
            let list = band(&q.out, seg.0, seg.1, side > 0.0, &big, used, rng);
            let mut lane = NONE;
            let mut last_at = seg.0;
            let mut last_sell = 0.0;
            for u in list.iter() {
                let (sell, has_back, outer) = split(u.deep);
                let (y0, y1) = if side > 0.0 {
                    (MALL / 2.0, MALL / 2.0 + sell)
                } else {
                    (-MALL / 2.0 - sell, -MALL / 2.0)
                };
                let id = m.space(u.name, u.a, y0, u.b, y1, clear, u.load, false);
                // A unit wider than three doors has a way in near each end
                // as well as in the middle, so that nobody in a deep store
                // walks the length of it to leave. The same places along the
                // front whichever way the run is drawn.
                let ats = if u.b - u.a > 9.0 { vec![0.2, 0.5, 0.8] } else { vec![0.5] };
                let gap = if near {
                    shopfront(m, d, if side > 0.0 { p2(u.a, MALL / 2.0) } else { p2(u.b, -MALL / 2.0) }, if side > 0.0 { p2(u.b, MALL / 2.0) } else { p2(u.a, -MALL / 2.0) }, z, clear, min(4.6, (u.b - u.a) * 0.42), &ats, rng)
                } else {
                    3.0
                };
                for t in ats.iter() {
                    way(m, hall, id, lerp(u.a, u.b, *t), side * MALL / 2.0, gap);
                }
                // How far a shopper is from the first fork in the way out.
                let shared = min(sell, (u.b - u.a) / 2.0 + 1.0) + if has_back { 1.5 } else { sell * 0.6 };
                m.check("se.exit.shared.shop", shared, 20.0, true);
                if near {
                    m.wall(Kind::Partition, Mat::Partition, p2(u.b, y0), p2(u.b, y1), z, clear, 0.2, &[]);
                    let (sx, sq) = if side > 0.0 { (u.a, 0) } else { (u.b, 2) };
                    let was = m.seat(sx, side * MALL / 2.0, 0.0, sq);
                    fitout(m, d, u.name, u.b - u.a, sell, z, clear, rng);
                    m.frame = was;
                }
                // The service corridor behind, and what stands beyond it.
                if has_back {
                    let (c0, c1) = if side > 0.0 {
                        (MALL / 2.0 + sell, MALL / 2.0 + sell + BACK)
                    } else {
                        (-MALL / 2.0 - sell - BACK, -MALL / 2.0 - sell)
                    };
                    let ch = m.space("service corridor", u.a, c0, u.b, c1, clear, 0.0, false);
                    // The near wall of the corridor faces the shop, the far
                    // one what stands behind it. Neither used to be drawn, so
                    // the doors recorded in them named openings the plan did
                    // not have.
                    let (yf, yb) = if side > 0.0 { (c0, c1) } else { (c1, c0) };
                    let dx = max(u.a + 0.7, (u.a + u.b) / 2.0 - 1.4);
                    way(m, id, ch, dx, side * (MALL / 2.0 + sell), 1.2);
                    m.check("se.exit.door", 1.2, 1.15, false);
                    m.check("corridor.width", BACK, 1.118, false);
                    // 2.4 m, which is the width of the opening drawn in the
                    // wall between one length of the corridor and the next.
                    if lane < NONE {
                        way(m, lane, ch, u.a, side * (MALL / 2.0 + sell + BACK / 2.0), 2.4);
                    } else {
                        for g in svc.iter() {
                            if g.1 < u.a + 4.0 && g.1 > u.a - 4.0 {
                                way(m, g.2, ch, u.a, side * (MALL / 2.0 + sell + BACK / 2.0), 2.4);
                                if near {
                                    m.wall(Kind::Partition, Mat::Interior, p2(u.a, c0), p2(u.a, c1), z, clear, 0.2, &[door(BACK / 2.0, 2.4, 2.4)]);
                                }
                            }
                        }
                    }
                    lane = ch;
                    last_at = u.b;
                    last_sell = sell;
                    if near {
                        m.wall(Kind::Partition, Mat::Interior, p2(u.b, c0), p2(u.b, c1), z, clear, 0.2, &[door(BACK / 2.0, 2.4, 2.4)]);
                        m.wall(Kind::Partition, Mat::Interior, p2(u.a, yf), p2(u.b, yf), z, clear, 0.2, &[door(dx - u.a, 1.2, 2.1)]);
                        m.el(Kind::Slab, "service floor");
                        m.cube(Mat::Concrete, u.a, c0, z + 0.001, u.b, c1, z + 0.02);
                    }
                    if outer > 7.0 {
                        // Shallow enough that nobody walks too far to a door.
                        // A shop opens on the street only where this band
                        // reaches the street. Where the band is deeper than
                        // the room is allowed to be, the room stops short of
                        // the street wall, and a door to the street would
                        // stand inside the block.
                        let street = f == 0 && outer <= 11.5;
                        let outer = min(outer, 11.5);
                        let (o0, o1) = if side > 0.0 { (c1, c1 + outer) } else { (c0 - outer, c0) };
                        let back = m.space(if street { "street shop" } else { "stock room" }, u.a, o0, u.b, o1, clear, if street { u.load } else { 0.0 }, false);
                        way(m, ch, back, (u.a + u.b) / 2.0, side * (MALL / 2.0 + sell + BACK), 1.2);
                        if near {
                            m.wall(Kind::Partition, Mat::Interior, p2(u.a, yb), p2(u.b, yb), z, clear, 0.2, &[door((u.b - u.a) / 2.0, 1.2, 2.1)]);
                        }
                        if street {
                            // The front of the shop on the street, so that
                            // the way out is drawn where it is recorded.
                            let gap = if near {
                                let (fa, fb) = if side > 0.0 { (p2(u.a, o1), p2(u.b, o1)) } else { (p2(u.b, o0), p2(u.a, o0)) };
                                shopfront(m, d, fa, fb, z, clear, min(4.6, (u.b - u.a) * 0.42), &vec![0.5], rng)
                            } else {
                                1.4
                            };
                            way(m, back, OUTSIDE, (u.a + u.b) / 2.0, side * (MALL / 2.0 + sell + BACK + outer), gap);
                            m.check("se.exit.door", gap, 1.15, false);
                            if near {
                                let (sx, sq) = if side > 0.0 { (u.a, 2) } else { (u.b, 0) };
                                let was = m.seat(sx, side * (MALL / 2.0 + sell + BACK + outer), 0.0, sq);
                                fitout(m, d, u.name, u.b - u.a, outer, z, clear, rng);
                                m.frame = was;
                            }
                        } else if near {
                            m.el(Kind::Furniture, "racking");
                            let rows = max(1.0, (outer / 2.4).floor()) as usize;
                            for i in 0..rows {
                                let y = lerp(min(o0, o1) + 1.0, max(o0, o1) - 1.0, (i as f64 + 0.5) / rows as f64);
                                for k in 0..3 {
                                    m.cube(Mat::Steel, u.a + 0.4, y - 0.5, z + 0.3 + 0.75 * k as f64, u.b - 0.4, y + 0.5, z + 0.38 + 0.75 * k as f64);
                                }
                            }
                        }
                        if near {
                            m.wall(Kind::Partition, Mat::Interior, p2(u.b, min(o0, o1)), p2(u.b, max(o0, o1)), z, clear, 0.2, &[]);
                        }
                    }
                }
            }
            // The far end of the chain reaches the next goods lobby.
            if lane < NONE {
                for g in svc.iter() {
                    if g.0 < last_at + 4.0 && g.0 > last_at - 4.0 {
                        way(m, g.2, lane, last_at, side * (MALL / 2.0 + last_sell + BACK / 2.0), 2.4);
                    }
                }
            }
        }
    }
    // Lifts of glass and the escalators stand in the well.
    if !last && near {
        let holes2 = hole(q.atrium, f + 1, q.xa, q.xb);
        for h in holes2.iter() {
            if h[2] - h[0] < 11.0 {
                continue;
            }
            let run = escalators(m, d, h[0] + 1.0, (h[1] + h[3]) / 2.0, z, RISE, rng);
            if h[2] - h[0] > run + 13.0 {
                escalators(m, d, h[2] - 1.0 - run, (h[1] + h[3]) / 2.0, z, RISE, rng);
            }
        }
    }
    if f > 0 && near {
        // The galleries each side of the well, and bridges across it.
        for h in holes.iter() {
            glass_rail(m, d, p2(h[0], h[1]), p2(h[2], h[1]), z, 1.12);
            glass_rail(m, d, p2(h[2], h[3]), p2(h[0], h[3]), z, 1.12);
        }
    }
    // Benches, planters and a kiosk or two down the middle of the concourse.
    if near {
        let n = max(1.0, ((q.xb - q.xa) / 16.0).floor()) as usize;
        for i in 0..n {
            let x = lerp(q.xa + 6.0, q.xb - 6.0, (i as f64 + 0.5) / n as f64);
            let inside = f > 0 && q.atrium != 6;
            if inside {
                continue;
            }
            if i % 3 == 1 && f == 0 {
                m.el(Kind::Furniture, "kiosk");
                m.cube(d.frame, x - 2.1, -1.6, z + 0.02, x + 2.1, 1.6, z + 0.95);
                m.cube(Mat::Worktop, x - 2.2, -1.7, z + 0.95, x + 2.2, 1.7, z + 1.02);
                m.cube(Mat::Glass, x - 2.0, -1.5, z + 1.02, x + 2.0, 1.5, z + 2.2);
                m.cube(d.frame, x - 2.2, -1.7, z + 2.2, x + 2.2, 1.7, z + 2.45);
                m.cube(Mat::Lamp, x - 1.9, -1.4, z + 2.12, x + 1.9, 1.4, z + 2.2);
            } else {
                m.el(Kind::Furniture, "bench");
                m.cube(d.frame, x - 1.3, -0.3, z + 0.02, x + 1.3, 0.3, z + 0.42);
                m.cube(Mat::Oak, x - 1.4, -0.35, z + 0.42, x + 1.4, 0.35, z + 0.48);
                m.el(Kind::Furniture, "planter");
                for s in [-1.0, 1.0] {
                    m.cube(Mat::Granite, x - 1.0, s * 2.6 - 0.6, z + 0.02, x + 1.0, s * 2.6 + 0.6, z + 0.55);
                    m.shrub([x - 0.9, s * 2.6 - 0.5, x + 0.9, s * 2.6 + 0.5], z + 0.55, 1.3, 0.5, None, rng);
                }
            }
        }
    }
    *under = here;
    hall
}

// ------------------------------------------------------- homes, rooms, work

/// A flat off a corridor, drawn in its own frame: the corridor is at y below
/// nought, the flat runs from nought to `deep`, and x from nought to `across`.
fn flat(m: &mut Model, d: &Dress, across: f64, deep: f64, z: f64, clear: f64, lobby: usize, rng: &mut Rng) {
    let w = across - 0.15;
    if w < 5.4 || deep < 9.0 {
        return;
    }
    // A hall down the middle, service either side of it, and the two rooms
    // that people live in along the outside wall.
    let (h0, h1) = (w * 0.36, w * 0.36 + 1.9);
    let back = deep - 5.3;
    let hall = m.space("hall", h0, 0.0, h1, back, clear, 0.0, false);
    way(m, lobby, hall, (h0 + h1) / 2.0, 0.0, 1.0);
    m.check("se.door.clear", 1.0, 0.8, false);
    m.check("home.hall", h1 - h0, 0.914, false);
    let bath = m.space("bathroom", 0.0, 0.0, h0, 2.75, clear, 0.0, false);
    way(m, hall, bath, h0, 1.4, 0.95);
    let dress = m.space("wardrobe", 0.0, 2.75, h0, back, clear, 0.0, false);
    way(m, hall, dress, h0, (2.75 + back) / 2.0, 0.95);
    let util = m.space("utility room", h1, 0.0, w, 2.75, clear, 0.0, false);
    way(m, hall, util, h1, 1.4, 0.95);
    let store = m.space("store", h1, 2.75, w, back, clear, 0.0, false);
    way(m, hall, store, h1, (2.75 + back) / 2.0, 0.95);
    let cut = max(h1, w * 0.56);
    let live = m.space("living room", 0.0, back, cut, deep - 0.25, clear, 18.58, true);
    way(m, hall, live, (h0 + h1) / 2.0, back, 1.2);
    let bed = m.space("main bedroom", cut, back, w, deep - 0.25, clear, 18.58, true);
    // The door of the bedroom is in the wall between it and the living room,
    // which is where it is drawn. It was recorded as a door from the hall,
    // a metre away from the hall it named.
    way(m, live, bed, cut, back + 0.95, 0.95);
    // The window wall is the outside one, and it lights both rooms.
    let tall = min(clear - 1.0, 1.85);
    m.spaces[live].glazing = cut * tall * 0.72;
    m.spaces[bed].glazing = (w - cut) * tall * 0.72;
    m.check("home.living", cut * (deep - 0.25 - back), 11.15, false);
    m.check("se.turn", 1.35, 1.3, false);
    m.check("se.home.door", 0.8, 0.76, false);
    m.check("room.height", clear, 2.4, false);
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Slab, "flat floor");
    m.cube(Mat::FloorWood, 0.05, 0.05, z + 0.001, w - 0.05, deep - 0.3, z + 0.025);
    m.cube(Mat::Tile, 0.05, 0.05, z + 0.001, h0 - 0.05, 2.7, z + 0.03);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(w, 0.0), z, clear, 0.12, &[
        door(1.4, 0.95, 2.1),
        door((h0 + h1) / 2.0, 1.0, 2.1),
        door(h1 + 1.4, 0.95, 2.1),
    ]);
    m.wall(Kind::Partition, Mat::Partition, p2(h0, 0.0), p2(h0, back), z, clear, 0.1, &[door(1.4, 0.95, 2.1), door((2.75 + back) / 2.0, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(h1, 0.0), p2(h1, back), z, clear, 0.1, &[door(1.4, 0.95, 2.1), door((2.75 + back) / 2.0, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 2.75), p2(h0, 2.75), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(h1, 2.75), p2(w, 2.75), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, back), p2(w, back), z, clear, 0.12, &[door((h0 + h1) / 2.0, 1.2, 2.2)]);
    m.wall(Kind::Partition, Mat::Partition, p2(cut, back), p2(cut, deep - 0.25), z, clear, 0.12, &[door(0.95, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(w, 0.0), p2(w, deep - 0.25), z, clear, 0.12, &[]);
    let out = [false, false, true, false];
    let look = d.look;
    if fit_more(m) {
        let mut room = Room::new([cut, back, w, deep - 0.25], z, clear, out, vec![(true, cut, back + 0.9, 0.9)], look);
        furnish(m, "main bedroom", &mut room, rng);
        let mut sit = Room::new([0.0, back, cut, deep - 0.25], z, clear, out, vec![(false, back, (h0 + h1) / 2.0, 1.2)], look);
        furnish(m, "living room", &mut sit, rng);
        let mut kit = Room::new([0.0, deep - 3.5, min(cut, 3.4), deep - 0.25], z, clear, out, vec![], look);
        furnish(m, "kitchen", &mut kit, rng);
        let mut wet = Room::new([0.0, 0.0, h0, 2.75], z, clear, [false, false, false, false], vec![(true, h0, 1.4, 0.85)], look);
        furnish(m, "bathroom", &mut wet, rng);
    }
    let _ = util;
    let _ = store;
    let _ = dress;
}

/// A hotel bedroom off a corridor, in the same frame as a flat.
fn hotel_room(m: &mut Model, d: &Dress, across: f64, deep: f64, z: f64, clear: f64, lobby: usize, rng: &mut Rng) {
    let w = across;
    let bath = m.space("en suite", 0.0, 0.0, 2.3, 2.5, clear, 0.0, false);
    let room = m.space("guest room", 0.0, 2.5, w, deep - 0.25, clear, 18.58, true);
    let hall = m.space("hall", 2.3, 0.0, w, 2.5, clear, 0.0, false);
    way(m, lobby, hall, (2.3 + w) / 2.0, 0.0, 1.0);
    way(m, hall, bath, 2.3, 1.25, 0.95);
    way(m, hall, room, (2.3 + w) / 2.0, 2.5, 1.0);
    m.check("se.door.clear", 1.0, 0.8, false);
    m.spaces[room].glazing = w * min(clear - 1.1, 1.9) * 0.7;
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Slab, "room floor");
    m.cube(Mat::Rug, 0.05, 2.55, z + 0.001, w - 0.05, deep - 0.3, z + 0.025);
    m.cube(Mat::Tile, 0.05, 0.05, z + 0.001, 2.25, 2.45, z + 0.03);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(w, 0.0), z, clear, 0.12, &[door((2.3 + w) / 2.0, 1.0, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(2.3, 0.0), p2(2.3, 2.5), z, clear, 0.1, &[door(1.25, 0.95, 2.1)]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 2.5), p2(2.3, 2.5), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(0.0, 2.5), z, clear, 0.1, &[]);
    m.wall(Kind::Partition, Mat::Partition, p2(w, 0.0), p2(w, deep - 0.25), z, clear, 0.12, &[]);
    m.bed(w / 2.0 - 0.9, deep - 2.9, z, 1.8);
    m.el(Kind::Furniture, "desk");
    m.cube(Mat::Oak, 0.3, 3.0, z + 0.72, 1.6, 3.6, z + 0.76);
    m.cube(d.metal, 0.35, 3.05, z, 0.42, 3.55, z + 0.72);
    m.cube(d.metal, 1.48, 3.05, z, 1.55, 3.55, z + 0.72);
    m.el(Kind::Ornament, "mirror");
    m.cube(Mat::Mirror, 0.28, 3.0, z + 0.95, 0.32, 3.7, z + 1.8);
    m.el(Kind::Furniture, "armchair");
    m.sofa(w - 1.1, deep - 1.3, z, 0.9);
    m.bath(0.2, 0.3, z);
    let _ = rng;
    let _ = room;
}

/// An office suite off a corridor, in the same frame as a flat.
fn office_room(m: &mut Model, d: &Dress, across: f64, deep: f64, z: f64, clear: f64, lobby: usize, rng: &mut Rng) {
    let w = across;
    let meet = m.space("meeting room", 0.0, 0.0, w, 3.6, clear, 1.39, false);
    let open = m.space("office", 0.0, 3.6, w, deep - 0.25, clear, 13.94, true);
    way(m, lobby, meet, w / 2.0, 0.0, 1.2);
    way(m, meet, open, w / 2.0, 3.6, 1.6);
    let tall = min(clear - 1.1, 1.9);
    m.spaces[open].glazing = w * tall * 0.8;
    m.check("se.door.clear", 1.2, 0.8, false);
    if m.lod > 0 {
        return;
    }
    m.el(Kind::Slab, "office floor");
    m.cube(Mat::Rug, 0.05, 0.05, z + 0.001, w - 0.05, deep - 0.3, z + 0.025);
    m.wall(Kind::Partition, Mat::Partition, p2(0.0, 0.0), p2(w, 0.0), z, clear, 0.12, &[Open { u: w / 2.0, w: 1.2, sill: 0.0, head: 2.2, top: Top::Flat, fill: Fill::Door }]);
    m.wall(Kind::CurtainWall, Mat::Glass, p2(0.0, 3.6), p2(w, 3.6), z, clear, 0.08, &[door(w / 2.0, 1.6, 2.4)]);
    m.wall(Kind::Partition, Mat::Partition, p2(w, 0.0), p2(w, deep - 0.25), z, clear, 0.12, &[]);
    m.el(Kind::Furniture, "desks");
    let cols = max(1.0, ((w - 1.0) / 1.7).floor()) as usize;
    let rows = max(1.0, ((deep - 6.0) / 2.4).floor()) as usize;
    for j in 0..rows {
        for i in 0..cols {
            let x = lerp(0.7, w - 0.7, (i as f64 + 0.5) / cols as f64);
            let y = 5.0 + 2.4 * j as f64;
            m.cube(Mat::Worktop, x - 0.75, y - 0.35, z + 0.72, x + 0.75, y + 0.35, z + 0.76);
            m.cube(d.metal, x - 0.7, y - 0.3, z, x - 0.62, y + 0.3, z + 0.72);
            m.cube(d.metal, x + 0.62, y - 0.3, z, x + 0.7, y + 0.3, z + 0.72);
            m.cube(Mat::Screen, x - 0.3, y + 0.2, z + 0.76, x + 0.3, y + 0.24, z + 1.2);
            m.cube(Mat::DarkMetal, x - 0.28, y - 0.3, z + 0.25, x + 0.28, y - 0.05, z + 0.3);
            m.cube(Mat::DarkMetal, x - 0.28, y - 0.33, z + 0.3, x + 0.28, y - 0.28, z + 0.75);
            let _ = rng;
        }
    }
    m.table(w / 2.0 - 1.4, 1.2, z, 2.8, 1.2, 6);
    let _ = meet;
}

/// One floor of a wing or a tower: a corridor down the middle, with flats,
/// guest rooms or offices each side, and stairs and lifts along it. `kind` is
/// 0 for offices, 1 for a hotel and 2 for homes.
/// Returns the floor area it has roofed over, which is the bridges on the top
/// storey: everything else here is roofed by the deck of the storey above.
fn block_floor(m: &mut Model, d: &Dress, r: [f64; 4], z: f64, clear: f64, rise: f64, kind: usize, top: bool, down: bool, cores: &Vec<(f64, usize)>, under: &mut Vec<(usize, usize)>, rng: &mut Rng) -> f64 {
    let deep = r[3] - r[1];
    let long = r[2] - r[0];
    if deep < 9.5 || long < 12.0 {
        return 0.0;
    }
    // A floor that leans on the shafts and has none of them in reach has no
    // way down at all, so it is left as bare deck: a corridor that reaches no
    // stair is worse than a roof.
    if !cores.is_empty() {
        let mut any = false;
        for (cx, _) in cores.iter() {
            if *cx >= r[0] + 2.0 && *cx <= r[2] - 4.4 {
                any = true;
            }
        }
        if !any {
            return 0.0;
        }
    }
    let corr = 2.3;
    // A deep wing has rooms on both sides of its corridor. A shallow one has
    // a gallery along the court, with the rooms behind it.
    let two = deep > 2.0 * 9.5 + corr;
    let unit = if two { min((deep - corr) / 2.0, 13.0) } else { 0.0 };
    // No room is deeper than a window can light, and what a band has over
    // that used to become a store strip between the corridor and the rooms,
    // with the doors of the rooms recorded on the far side of it: a door that
    // names the corridor then stands three metres from it. A few metres go to
    // the corridor instead, so that every room opens on the corridor itself.
    let spare = max(0.0, deep - unit - corr - 13.0);
    let corr = corr + min(spare, 3.4);
    let cy0 = r[1] + unit;
    let cy1 = cy0 + corr;
    let both = r[3] - cy1 > 8.0;
    let (edge, sgn) = if two { (cy0, -1.0) } else { (cy1, 1.0) };
    let (sa, sb) = (min(edge + sgn * 0.1, edge + sgn * 5.4), max(edge + sgn * 0.1, edge + sgn * 5.4));
    let hall = m.space("corridor", r[0] + 0.2, cy0, r[2] - 0.2, cy1, clear, 0.0, false);
    let mut roofed = 0.0;
    // When the mall cores hand this floor their shafts, the bridges to them
    // are its way out and it builds no stairs of its own: the ones it used to
    // build stood over the mall roof and came down to nothing. Each bridge
    // crosses the court side of the floor, so the rooms there stop for the
    // width of the bridge; the bands it takes are collected here.
    let own = cores.is_empty();
    let mut cut: Vec<f64> = Vec::new();
    // The shafts of the mall cores come up at the court edge. A bridge over
    // the court joins each of them to this corridor, so that every flat and
    // every office above the mall has a stair and a lift down to the street.
    // The door of the shaft is 1.9 m to the right of its middle, so the
    // bridge is set there and not on the middle of the shaft.
    for (cx, lobby) in cores.iter() {
        if *cx < r[0] + 2.0 || *cx > r[2] - 4.4 {
            continue;
        }
        let (ba, bb) = (*cx + 0.6, *cx + 3.2);
        let shaft = MALL / 2.0 + 6.5;
        cut.push(ba - 0.2);
        if cy0 - shaft < 0.4 {
            m.link(hall, *lobby, *cx + 1.9, cy0, 1.3);
            continue;
        }
        let br = m.space("bridge", ba, shaft, bb, cy0, clear, 0.0, false);
        m.link(br, *lobby, *cx + 1.9, shaft, 1.3);
        m.link(hall, br, *cx + 1.9, cy0, bb - ba);
        m.check("se.exit.passage", bb - ba, 1.2, false);
        if top {
            // Nothing stands over the top bridge, so it carries its own roof.
            roofed += (bb - ba) * (cy0 - shaft);
            if m.lod == 0 {
                m.el(Kind::Roof, "bridge roof");
                m.cube(Mat::Concrete, ba, shaft, z + clear, bb, cy0, z + clear + 0.34);
                m.cube(d.roof, ba, shaft, z + clear + 0.34, bb, cy0, z + clear + 0.42);
            }
        }
        if m.lod == 0 {
            m.el(Kind::Slab, "bridge deck");
            m.cube(Mat::Concrete, ba, shaft, z - 0.42, bb, cy0, z - 0.02);
            m.cube(d.floor, ba, shaft, z - 0.02, bb, cy0, z);
            m.el(Kind::Railing, "bridge rail");
            for e in [ba, bb] {
                m.rail(d.metal, p2(e, shaft), p2(e, cy0), z, 1.1, 0.1);
            }
            // The bridge is open at the corridor for its whole width, and
            // the door at the shaft is drawn in the wall of the shaft.
            m.line(4, p2(ba, cy0), p2(bb, cy0), 0.0);
        }
    }
    if kind == 2 {
        m.check("se.lift.homes", 1.0, 1.0, false);
    }
    m.check("se.exit.passage", corr - 0.2, 1.2, false);
    m.check("corridor.width", corr - 0.2, 1.118, false);
    // Stairs and lifts, near enough together that nobody walks 30 m one way.
    let mut ends: Vec<f64> = Vec::new();
    let mut here: Vec<(usize, usize)> = Vec::new();
    if own {
        let stops = max(2.0, ceil(long / 34.0)) as usize;
        for i in 0..stops {
            ends.push(lerp(r[0] + 0.2, r[2] - 3.6, i as f64 / max(1.0, stops as f64 - 1.0)));
        }
        for (i, x) in ends.iter().enumerate() {
            let s = m.space("exit stair", *x, sa, *x + 3.4, sb, clear, 0.0, false);
            m.spaces[s].exit = true;
            way(m, hall, s, *x + 1.7, edge, 1.25);
            m.check("se.exit.door", 1.25, 1.15, false);
            if m.lod == 0 {
                if !top {
                    m.exit_stair(*x + 0.1, sa + 0.2, z, rise, 1.2, down);
                }
                m.wall(Kind::Partition, Mat::Interior, p2(*x, edge), p2(*x + 3.4, edge), z, clear, 0.2, &[door(1.7, 1.25, 2.1)]);
                // The front of the lift lobby beside it, with the way in
                // that the corridor door is recorded at. It was not drawn,
                // so that door named the stair's opening 3.1 m away.
                m.wall(Kind::Partition, Mat::Interior, p2(*x + 3.5, edge), p2(*x + 6.2, edge), z, clear, 0.2, &[door(1.3, 1.25, 2.1)]);
                m.wall(Kind::Partition, Mat::Interior, p2(*x, sa), p2(*x, sb), z, clear, 0.2, &[]);
                m.wall(Kind::Partition, Mat::Interior, p2(*x + 3.4, sa), p2(*x + 3.4, sb), z, clear, 0.2, &[]);
                m.lift(*x + 3.6, sa + 0.3, z, rise, false, true);
            }
            let lb = m.space("lift lobby", *x + 3.5, sa + 0.2, *x + 6.2, sb - 2.1, clear, 0.0, false);
            way(m, hall, lb, *x + 4.8, edge, 1.25);
            // The flight and the lift join this floor to the one below it. The
            // lowest floor of a block above the mall is joined to nothing: its
            // stairs stand over the mall roof and are not drawn going down
            // through the mall to the street, which is a fault of its own and is
            // not covered up here with a door to the open air five floors up.
            if i < under.len() {
                // At the door of the stair and not in the middle of it: the
                // floor below is laid out the same way, so a point on the
                // door line lies in the room below as well as in this one.
                m.link(s, under[i].0, *x + 1.7, edge, 1.25);
                m.link(lb, under[i].1, *x + 4.8, edge, 1.25);
            }
            here.push((s, lb));
        }
    } else {
        // A floor that leans on the shafts has no stair of its own to hand to
        // the floor above it, so it hands it the corridor: a tower standing
        // on this floor comes down its own stair into that corridor, and out
        // over a bridge from there.
        here.push((hall, hall));
    }
    // The units, in the runs that the stairs or the bridges leave free. A
    // bridge only breaks the court side, so the band behind the corridor
    // keeps its rooms the whole length of the wing.
    let want = match kind {
        1 => 4.5,
        2 => 9.9,
        _ => 10.6,
    };
    for s in 0..2 {
        let outer = s == 1;
        if outer && !both {
            continue;
        }
        if !two && !outer {
            continue;
        }
        let mut taken: Vec<f64> = Vec::new();
        if own {
            for e in ends.iter() {
                taken.push(*e);
            }
        } else if !outer {
            for e in cut.iter() {
                taken.push(*e);
            }
        }
        // The wing rounds off at both ends, where its floor and its roof stop
        // short of the block outline, so the rooms keep as far from the ends
        // as the stairs used to stand: a room 13 m deep at the very end would
        // hang over the edge of the roof.
        // A run shorter than one unit holds no unit: it used to be let
        // through at four metres, and a six metre run between the end of a
        // wing and its first bridge then became a flat with a bedroom 1.72 m
        // across, which is under the 7 ft that room.side asks for.
        let mut runs: Vec<(f64, f64)> = Vec::new();
        let mut at = r[0] + 3.8;
        for e in taken.iter() {
            if *e - at >= want {
                runs.push((at, *e));
            }
            // The stair is 3.4 m across and the lift lobby beside it reaches
            // 6.2 m: a run that began at 3.6 m put a bedroom in the lobby.
            at = max(at, *e + 6.4);
        }
        if r[2] - 3.6 - at >= want {
            runs.push((at, r[2] - 3.6));
        }
        for k in 0..runs.len() {
            let a = runs[k].0;
            let b = runs[k].1;
            let n = max(1.0, ((b - a) / want).floor()) as usize;
            let w = (b - a) / n as f64;
            for i in 0..n {
                let x = a + w * i as f64;
                // No room is deeper than a window can light: what is left
                // over behind the corridor becomes storage and services.
                let whole = if outer { r[3] - cy1 } else { unit };
                let dp = min(whole, 13.0);
                let gap = whole - dp;
                // A band deeper than a room and a store strip cannot be served
                // from this corridor at all, so nothing is put in it.
                if gap > 8.0 {
                    continue;
                }
                if dp < 8.0 {
                    continue;
                }
                if outer && gap > 1.6 {
                    let near = min(gap, 8.0);
                    let st = m.space("store", x, cy1, x + w, cy1 + near, clear, 0.0, false);
                    way(m, hall, st, x + w / 2.0, cy1, 1.0);
                    if gap > near + 1.6 {
                        let back = m.space("plant room", x, cy1 + near, x + w, cy1 + gap, clear, 0.0, false);
                        way(m, st, back, x + w / 2.0, cy1 + near, 1.0);
                    }
                    if m.lod == 0 {
                        m.el(Kind::Slab, "service floor");
                        m.cube(Mat::Concrete, x, cy1, z + 0.001, x + w, cy1 + gap, z + 0.02);
                        m.wall(Kind::Partition, Mat::Interior, p2(x + w, cy1), p2(x + w, cy1 + gap), z, clear, 0.2, &[]);
                    }
                }
                let (sy, sq) = if outer { (cy1 + gap, 0) } else { (cy0, 2) };
                let was = m.seat(if outer { x } else { x + w }, sy, 0.0, sq);
                match kind {
                    1 => hotel_room(m, d, w, dp, z, clear, hall, rng),
                    2 => flat(m, d, w, dp, z, clear, hall, rng),
                    _ => office_room(m, d, w, dp, z, clear, hall, rng),
                }
                m.frame = was;
            }
        }
    }
    if m.lod == 0 {
        m.el(Kind::Slab, "corridor floor");
        m.cube(if kind == 1 { Mat::Rug } else { d.floor }, r[0] + 0.2, cy0, z + 0.001, r[2] - 0.2, cy1, z + 0.025);
        m.el(Kind::Ornament, "corridor ceiling");
        m.cube(Mat::Ceiling, r[0] + 0.2, cy0, z + clear - 0.4, r[2] - 0.2, cy1, z + clear - 0.36);
        let lamps = max(1.0, (long / 4.5).floor()) as usize;
        for i in 0..lamps {
            let x = lerp(r[0] + 1.0, r[2] - 1.0, (i as f64 + 0.5) / lamps as f64);
            m.cube(Mat::Lamp, x - 0.5, (cy0 + cy1) / 2.0 - 0.12, z + clear - 0.44, x + 0.5, (cy0 + cy1) / 2.0 + 0.12, z + clear - 0.4);
        }
    }
    *under = here;
    roofed
}

/// The columns of the block, one frame for each side of the mall. They run
/// from the roof of the wings through the shops to the cellar.
fn bones(m: &mut Model, q: &Quarter, levels: &Vec<(f64, f64, usize)>, mall: usize, yc: f64) {
    for side in [1.0, -1.0] {
        let half = |inner: f64| -> Vec<V2> {
            let n = max(3.0, ceil((q.x1 - q.x0) / 3.0)) as usize;
            let mut out = Vec::new();
            for i in 0..n + 1 {
                let x = lerp(q.x0 + 0.6, q.x1 - 0.6, i as f64 / n as f64);
                let y = reach(&q.out, x, side > 0.0) - 0.4;
                if y > inner + 2.5 {
                    out.push(p2(x, side * y));
                }
            }
            if out.len() > 1 {
                let (a, b) = (out[0].x, out[out.len() - 1].x);
                out.push(p2(b, side * inner));
                out.push(p2(a, side * inner));
            }
            out
        };
        let rect = |x0: f64, x1: f64, y0: f64, y1: f64| [x0, min(side * y0, side * y1), x1, max(side * y0, side * y1)];
        let low = half(MALL / 2.0 + 0.1);
        if low.len() < 4 {
            continue;
        }
        let mut floors: Vec<Plate> = Vec::new();
        for f in 0..mall + 1 {
            let (z, h) = if f == 0 { (-CELLAR, CELLAR) } else { ((f - 1) as f64 * RISE, RISE) };
            let mut hold = Vec::new();
            for x in q.cores.iter() {
                hold.push(if f == 0 { rect(*x - 3.4, *x - 0.3, MALL / 2.0 + 0.2, MALL / 2.0 + 5.5) } else { rect(*x - 3.4, *x + 3.4, MALL / 2.0, MALL / 2.0 + 6.5) });
            }
            let mut shun = Vec::new();
            if f == 1 {
                for x in q.cross.iter() {
                    shun.push(rect(*x - 3.6, *x + 3.6, MALL / 2.0, 90.0));
                }
            }
            // The ends of the mall, where the outline rounds off beside it.
            let mut must: Vec<V2> = [q.xa + 0.8, q.xb - 0.8].iter().map(|x| p2(*x, side * (MALL / 2.0 + 0.35))).collect();
            if f == 0 {
                // Only the stairs of a core come down to the cellar, so
                // columns stand under the rest of its walls.
                for x in q.cores.iter() {
                    must.push(p2(*x + 3.4, side * (MALL / 2.0 + 0.35)));
                    must.push(p2(*x + 3.4, side * (MALL / 2.0 + 6.4)));
                }
                // An even row along each side of the aisle.
                let k = ceil((q.xb - q.xa) / 6.5);
                for i in 1..k as usize {
                    let x = lerp(q.xa + 0.8, q.xb - 0.8, i as f64 / k);
                    if !hold.iter().any(|r| x > r[0] - 0.8 && x < r[2] + 0.8) {
                        must.push(p2(x, side * (MALL / 2.0 + 0.35)));
                    }
                }
            }
            floors.push(Plate { edge: low.clone(), hold, shun, must, z, h });
        }
        let far = least_reach(&q.out, q.xa + 1.0, q.xb - 1.0, side > 0.0) - 0.45;
        let high = half(yc);
        if far - yc >= 9.5 && high.len() > 3 {
            for lv in levels.iter() {
                let (deep, corr) = (far - yc, 2.3);
                let unit = if deep > 2.0 * 9.5 + corr { min((deep - corr) / 2.0, 13.0) } else { 0.0 };
                let shun = vec![rect(q.xa - 3.0, q.xb + 3.0, yc + unit, yc + unit + corr)];
                floors.push(Plate { edge: high.clone(), hold: Vec::new(), shun, must: Vec::new(), z: lv.0, h: lv.1 });
            }
        }
        let grid = Grid { step: 7.8, reach: 4.8, inset: 0.75, load: 19.0, skin: 0.0 };
        for (f, row) in frame::frame(&floors, &grid).iter().enumerate() {
            m.storey = f as i32;
            frame::raise(m, Mat::Concrete, row, floors[f].z, floors[f].h, 0.3, floors.len() >= 9);
        }
    }
}

// -------------------------------------------------------------- the ground

/// A birch: a white trunk with dark scars, and leaves unless it is winter.
fn birch(m: &mut Model, d: &Dress, x: f64, y: f64, z: f64, h: f64, rng: &mut Rng) {
    m.el(Kind::Tree, "birch");
    let r = h * 0.011 + 0.035;
    let lean = p3(rng.range(-0.04, 0.04) * h, rng.range(-0.04, 0.04) * h, 0.0);
    let top = add(p3(x, y, z + h * 0.52), lean);
    m.limb(Mat::Whitewash, p3(x, y, z - 0.2), top, r * 1.5, r * 0.9, 7);
    if m.lod == 0 {
        for _ in 0..7 {
            let t = rng.range(0.1, 0.9);
            let a = rng.range(0.0, TAU);
            let zz = z + h * 0.52 * t;
            let rr = r * (1.5 - 0.6 * t);
            m.cube(Mat::DarkTimber, x + rr * cos(a) - 0.1, y + rr * sin(a) - 0.02, zz, x + rr * cos(a) + 0.1, y + rr * sin(a) + 0.02, zz + 0.05);
        }
    }
    let mut tips: Vec<V3> = Vec::new();
    let arms = if m.lod == 0 { 5 } else { 3 };
    for i in 0..arms {
        let a = rng.range(0.0, TAU) + i as f64 * 1.25;
        let e = add(top, p3(cos(a) * h * 0.2, sin(a) * h * 0.2, h * rng.range(0.26, 0.42)));
        m.limb(Mat::Whitewash, top, e, r * 0.8, r * 0.3, 5);
        let twigs = if m.lod == 0 { 4 } else { 2 };
        for k in 0..twigs {
            let b = a + rng.range(-0.9, 0.9);
            let f = add(e, p3(cos(b) * h * 0.13, sin(b) * h * 0.13, h * rng.range(0.03, 0.14)));
            m.limb(Mat::DarkTimber, e, f, r * 0.3, r * 0.1, 3);
            tips.push(f);
            let _ = k;
        }
    }
    if d.leaf > 0 {
        let mat = if d.leaf == 1 { Mat::Crop } else { Mat::Leaf };
        let n = if m.lod == 0 { 260 } else { 40 };
        let heart = add(top, p3(0.0, 0.0, h * 0.2));
        for i in 0..n {
            let t = tips[i % tips.len()];
            let at = add(t, p3(rng.range(-1.0, 1.0) * h * 0.08, rng.range(-1.0, 1.0) * h * 0.08, rng.range(-1.2, 0.5) * h * 0.06));
            let out = unit(add(sub(at, heart), p3(0.0, 0.0, h * 0.05)));
            m.tint = rng.range(-70.0, 50.0) as i8;
            m.leaf(mat, at, out, h * 0.016 + 0.05, rng);
        }
        m.tint = 0;
    } else if d.snow > 0.02 {
        for i in 0..(if m.lod == 0 { 40 } else { 8 }) {
            let t = tips[i % tips.len()];
            m.cube(Mat::Snow, t.x - 0.06, t.y - 0.06, t.z, t.x + 0.06, t.y + 0.06, t.z + 0.04);
        }
    }
}

/// A street lamp of the kind that stands along a Nordic esplanade.
fn lamppost(m: &mut Model, d: &Dress, x: f64, y: f64, z: f64) {
    m.el(Kind::Ornament, "street lamp");
    m.lathe(d.metal, x, y, &[(0.14, z), (0.1, z + 0.4), (0.06, z + 4.2)], 8, 0.0, TAU, 2);
    m.cube(d.metal, x - 0.05, y - 0.05, z + 4.2, x + 0.05, y + 0.65, z + 4.3);
    m.cube(Mat::Lamp, x - 0.16, y + 0.4, z + 4.1, x + 0.16, y + 0.78, z + 4.22);
}

/// The outline cut into short straight runs, so that a wall can follow it.
fn perimeter(out: &Vec<V2>, most: f64) -> Vec<(V2, V2)> {
    let mut v = Vec::new();
    let n = out.len();
    for i in 0..n {
        let (a, b) = (out[i], out[(i + 1) % n]);
        let l = dist2(a, b);
        let k = max(1.0, ceil(l / most)) as usize;
        for j in 0..k {
            let t0 = j as f64 / k as f64;
            let t1 = (j + 1) as f64 / k as f64;
            v.push((p2(lerp(a.x, b.x, t0), lerp(a.y, b.y, t0)), p2(lerp(a.x, b.x, t1), lerp(a.y, b.y, t1))));
        }
    }
    v
}

/// The court on the roof of the mall, round the glazed roof over the atrium.
fn court(m: &mut Model, d: &Dress, q: &Quarter, z: f64, yc: f64, kind: usize, rng: &mut Rng) {
    let half = MALL / 2.0 + 2.2;
    m.el(Kind::Slab, "court paving");
    for s in [-1.0, 1.0] {
        let (a, b) = (s * half, s * yc);
        m.cube(Mat::Paving, q.xa - 4.0, min(a, b), z + 0.02, q.xb + 4.0, max(a, b), z + 0.14);
    }
    if m.lod > 0 {
        return;
    }
    let n = max(2.0, ((q.xb - q.xa) / 7.0).floor()) as usize;
    for s in [-1.0, 1.0] {
        let mid = s * (half + yc) / 2.0;
        let band = (yc - half) * 0.56;
        match kind {
            0 => {
                m.el(Kind::Terrain, "gravel");
                m.cube(Mat::Granite, q.xa - 3.0, min(mid - band / 2.0, mid + band / 2.0), z + 0.14, q.xb + 3.0, max(mid - band / 2.0, mid + band / 2.0), z + 0.2);
                for i in 0..n {
                    let x = lerp(q.xa, q.xb, (i as f64 + 0.5) / n as f64);
                    birch(m, d, x + rng.range(-1.2, 1.2), mid + rng.range(-1.0, 1.0), z + 0.2, rng.range(7.0, 11.0), rng);
                }
            }
            1 => {
                m.el(Kind::Slab, "water table");
                m.cube(Mat::Granite, q.xa, min(mid - band / 2.0, mid + band / 2.0), z + 0.14, q.xb, max(mid - band / 2.0, mid + band / 2.0), z + 0.34);
                m.cube(Mat::Water, q.xa + 0.3, min(mid - band / 2.0, mid + band / 2.0) + 0.3, z + 0.3, q.xb - 0.3, max(mid - band / 2.0, mid + band / 2.0) - 0.3, z + 0.33);
            }
            2 => {
                m.el(Kind::CurtainWall, "winter garden");
                for (u, v) in [(p2(q.xa, s * half), p2(q.xb, s * half)), (p2(q.xb, s * yc), p2(q.xa, s * yc))] {
                    let l = along(u, v);
                    m.block(Mat::Glass, &l, 0.0, l.l, -0.03, 0.0, z + 0.14, z + 3.4);
                    let k = max(2.0, (l.l / 2.6).floor()) as usize;
                    for i in 0..k + 1 {
                        let uu = limit(l.l * i as f64 / k as f64, 0.04, l.l - 0.04);
                        m.block(d.metal, &l, uu - 0.04, uu + 0.04, -0.06, 0.06, z + 0.14, z + 3.4);
                    }
                }
                m.el(Kind::Roof, "winter garden roof");
                // The roof is glazed between the shafts of the cores, which
                // go on up through the court to the wings.
                let mut runs: Vec<(f64, f64)> = vec![(q.xa, q.xb)];
                for cx in q.cores.iter() {
                    let (ca, cb) = (cx - 3.6, cx + 3.6);
                    let mut cut: Vec<(f64, f64)> = Vec::new();
                    for sp in runs.iter() {
                        if cb <= sp.0 || ca >= sp.1 {
                            cut.push(*sp);
                            continue;
                        }
                        if sp.0 < ca {
                            cut.push((sp.0, ca));
                        }
                        if cb < sp.1 {
                            cut.push((cb, sp.1));
                        }
                    }
                    runs = cut;
                }
                for sp in runs.iter() {
                    m.cube(Mat::Glass, sp.0, min(s * half, s * yc), z + 3.4, sp.1, max(s * half, s * yc), z + 3.46);
                }
                for i in 0..n {
                    let x = lerp(q.xa, q.xb, (i as f64 + 0.5) / n as f64);
                    m.shrub([x - 1.2, mid - 1.2, x + 1.2, mid + 1.2], z + 0.14, 1.9, 0.6, Some(Mat::Blossom), rng);
                }
            }
            3 => {
                m.el(Kind::Slab, "decking");
                let k = max(4.0, (band / 0.16).floor()) as usize;
                for i in 0..k {
                    let y = mid + band * ((i as f64 + 0.5) / k as f64 - 0.5);
                    m.cube(Mat::Timber, q.xa, y - 0.07, z + 0.14, q.xb, y + 0.07, z + 0.2);
                }
                for i in 0..n {
                    let x = lerp(q.xa, q.xb, (i as f64 + 0.5) / n as f64);
                    m.el(Kind::Furniture, "raised bed");
                    m.cube(Mat::Timber, x - 1.6, mid - 1.0, z + 0.2, x + 1.6, mid + 1.0, z + 0.65);
                    m.shrub([x - 1.5, mid - 0.9, x + 1.5, mid + 0.9], z + 0.65, 1.1, 0.7, None, rng);
                }
            }
            _ => {
                m.el(Kind::Ornament, "paving joints");
                let k = max(2.0, ((q.xb - q.xa) / 3.2).floor()) as usize;
                for i in 0..k + 1 {
                    let x = lerp(q.xa - 3.0, q.xb + 3.0, i as f64 / k as f64);
                    m.cube(Mat::Granite, x - 0.03, min(s * half, s * yc), z + 0.14, x + 0.03, max(s * half, s * yc), z + 0.155);
                }
            }
        }
        if d.snow > 0.03 {
            m.el(Kind::Roof, "snow");
            m.cube(Mat::Snow, q.xa - 3.0, min(s * half, s * yc) + 0.2, z + 0.2, q.xb + 3.0, max(s * half, s * yc) - 0.2, z + 0.2 + d.snow);
        }
    }
}

/// A row of town houses standing on the roof of the mall.
fn townhouses(m: &mut Model, d: &Dress, q: &Quarter, z: f64, yc: f64, storeys: usize, rng: &mut Rng) -> f64 {
    let half = MALL / 2.0 + 2.6;
    let deep = min(yc - half - 2.0, 11.0);
    if deep < 7.0 {
        return z;
    }
    let long = q.xb - q.xa - 16.0;
    let n = max(2.0, (long / 7.4).floor()) as usize;
    let w = long / n as f64;
    let mut top = z;
    // The houses have a storey of their own for each of their floors. They
    // used to share the last storey of the block, which put every upper floor
    // in the same place as the ground floor under it.
    let first = m.storeys.len() as i32;
    for f in 0..storeys {
        m.storeys.push(Storey { level: z + 0.14 + HOME * f as f64, height: HOME });
    }
    for s in [-1.0, 1.0] {
        let y0 = s * (half + 1.0);
        for i in 0..n {
            let x = q.xa + 8.0 + w * i as f64;
            // The shafts of the cores come up through the court to the wings,
            // so the row of houses has a gap where each of them stands.
            let mut taken = false;
            for cx in q.cores.iter() {
                taken = taken || (x < cx + 3.8 && x + w > cx - 3.8);
            }
            if taken {
                continue;
            }
            let was = m.seat(x, y0, 0.0, if s > 0.0 { 0 } else { 2 });
            m.tint = ((i % 3) as f64 * 9.0 - 9.0) as i8;
            let mut below = NONE;
            for f in 0..storeys {
                m.storey = first + f as i32;
                let zz = z + 0.14 + HOME * f as f64;
                let clear = HOME - 0.3;
                let hall = m.space("hall", 0.2, 0.0, 1.8, deep - 0.2, clear, 0.0, false);
                if f == 0 {
                    way(m, hall, OUTSIDE, 1.0, 0.0, 1.0);
                    m.spaces[hall].exit = true;
                } else if below < NONE {
                    way(m, hall, below, 1.0, deep / 2.0, 1.0);
                }
                let live = m.space(if f == 0 { "living room" } else { "bedroom" }, 1.8, 0.0, w - 0.3, deep - 0.2, clear, 18.58, true);
                way(m, hall, live, 1.8, deep / 2.0, 0.95);
                m.spaces[live].glazing = (w - 2.4) * 1.9 + deep * 1.2;
                m.check("room.height", clear, 2.4, false);
                if m.lod == 0 {
                    m.el(Kind::Slab, "house floor");
                    m.cube(Mat::Concrete, 0.0, 0.0, zz - 0.3, w - 0.1, deep, zz - 0.02);
                    m.cube(Mat::FloorWood, 0.1, 0.1, zz - 0.02, w - 0.2, deep - 0.1, zz);
                    m.wall(Kind::Partition, Mat::Partition, p2(1.8, 0.0), p2(1.8, deep - 0.2), zz, clear, 0.12, &[door(deep / 2.0, 0.95, 2.1)]);
                    let o = [Open { u: (w - 2.7) / 2.0 + 0.9, w: w - 3.4, sill: if f == 0 { 0.1 } else { 0.5 }, head: clear - 0.35, top: Top::Flat, fill: Fill::Window(4, 2) }];
                    let fr = skin(m, d, p2(1.8, deep), p2(w - 0.3, deep), zz, HOME, f, false, &Vec::new(), rng);
                    let _ = fr;
                    let _ = o;
                    m.wall(Kind::Wall, d.wall, p2(w - 0.3, 0.0), p2(w - 0.3, deep), zz, HOME, 0.3, &[]);
                    m.wall(Kind::Wall, d.wall, p2(0.2, deep), p2(0.2, 0.0), zz, HOME, 0.3, &[]);
                    let front = if f == 0 {
                        vec![door(1.0, 1.0, 2.2), Open { u: (w + 1.8) / 2.0, w: w - 3.4, sill: 0.1, head: clear - 0.35, top: Top::Flat, fill: Fill::Window(4, 2) }]
                    } else {
                        vec![Open { u: (w + 1.8) / 2.0, w: w - 3.4, sill: 0.45, head: clear - 0.35, top: Top::Flat, fill: Fill::Window(4, 2) }]
                    };
                    m.wall(Kind::Wall, d.wall, p2(w - 0.3, 0.0), p2(0.2, 0.0), zz, HOME, 0.3, &front);
                    if f > 0 {
                        m.el(Kind::Railing, "balcony");
                        m.cube(d.metal, 1.8, -1.4, zz - 0.1, w - 0.3, 0.0, zz);
                        m.rail(d.metal, p2(1.8, -1.4), p2(w - 0.3, -1.4), zz, 1.1, 0.14);
                    }
                    if f + 1 < storeys {
                        m.home_stair(0.3, 0.6, zz, HOME, 1.1);
                    }
                    if fit_roof(m) {
                        let mut room = Room::new([1.8, 0.0, w - 0.3, deep - 0.2], zz, clear, [true, false, true, false], vec![(true, 1.8, deep / 2.0, 0.95)], d.look);
                        furnish(m, if f == 0 { "living room" } else { "bedroom" }, &mut room, rng);
                        if f == 0 {
                            let mut kit = Room::new([w - 4.2, deep - 3.6, w - 0.3, deep - 0.2], zz, clear, [false, false, true, false], vec![], d.look);
                            furnish(m, "kitchen", &mut kit, rng);
                        }
                    }
                }
                below = hall;
                top = max(top, zz + HOME);
            }
            // The roof of each house: a shallow pitch of standing seam.
            if m.lod == 0 {
                let zz = z + 0.14 + HOME * storeys as f64;
                m.el(Kind::Roof, "house roof");
                m.gable(d.roof, d.wall, 0.1, -0.1, w - 0.2, deep + 0.1, zz, 0.42, 0.3, 0.2);
                if d.snow > 0.03 {
                    m.cube(Mat::Snow, 0.2, 0.0, zz + 0.3, w - 0.3, deep, zz + 0.3 + d.snow * 0.7);
                }
            }
            m.tint = 0;
            m.frame = was;
        }
    }
    top
}

// ------------------------------------------------------------------- build

pub fn build(m: &mut Model, text: &str, wide: f64, floors: usize, seed: u64, rng: &mut Rng) -> f64 {
    let lock = GRAMMAR.read(text);
    let p = GRAMMAR.design(&lock, &|_| 0.0, rng);
    GRAMMAR.describe(m, &p);
    let mut d = skin_dress(p[3], p[10], p[9]);
    m.sash = d.metal;
    if m.leaves == 0 {
        m.leaves = if m.lod == 0 { 900 } else { 120 };
    }
    let rng = &mut Rng::new(seed ^ 0x9A17E5);
    let out = outline(p[0], wide, rng);
    let (mut x0, mut x1) = (1.0e9, -1.0e9);
    for v in out.iter() {
        x0 = min(x0, v.x);
        x1 = max(x1, v.x);
    }
    let mall = if floors >= 5 { 3 } else { 2 };
    let (xa, xb) = (x0 + 5.5, x1 - 5.5);
    // Cores far enough apart to be useful and near enough to be reached.
    // A core at least every thirty metres, so that nobody in a shop walks
    // further than BFS 2024:7 allows. The two end cores stand 7 m from the
    // end of the mall and not 10 m: with 10 m a shop at the end of a wedge
    // block walks 40.49 m to a stair, and 40 m is all that 7 kap. 19 par.
    // allows a shop with sprinklers. The cores between them are then no more
    // than 28 m apart, measured so that the 40 m holds in the middle of the
    // mall as well as at its ends.
    let n = max(2.0, ceil((xb - xa - 14.0) / 28.0) + 1.0) as usize;
    let mut cores: Vec<f64> = Vec::new();
    for i in 0..n {
        cores.push(lerp(xa + 7.0, xb - 7.0, if n < 2 { 0.5 } else { i as f64 / (n as f64 - 1.0) }));
    }
    for i in 0..cores.len() - 1 {
        m.check("se.exit.apart", cores[i + 1] - cores[i], 5.0, false);
    }
    let mut mids: Vec<f64> = Vec::new();
    for i in 0..cores.len() - 1 {
        mids.push((cores[i] + cores[i + 1]) / 2.0);
    }
    let mut cross: Vec<f64> = Vec::new();
    match p[1] {
        0 => {
            cross.push(mids[mids.len() / 2]);
        }
        2 => {
            cross.push(mids[mids.len() - 1]);
        }
        3 => {
            cross.push(mids[0]);
        }
        4 => {
            cross.push(mids[0]);
            cross.push(mids[mids.len() - 1]);
        }
        5 => {
            cross.push(mids[(mids.len() + 1) / 2]);
        }
        _ => {}
    }
    let mut loo = mids[mids.len() - 1];
    for x in cross.iter() {
        if *x == loo {
            loo = mids[0];
        }
    }
    let q = Quarter { out, x0, x1, xa, xb, mall, atrium: p[2], cores, cross, loo };
    let ztop = mall as f64 * RISE;
    // The streets round the block, and the ground they stand on.
    let rim = max(x1 - x0, reach(&q.out, 0.0, true) + reach(&q.out, 0.0, false)) * 0.5 + 46.0;
    m.el(Kind::Terrain, "ground");
    m.drum(if d.snow > 0.03 { Mat::Snow } else { Mat::Paving }, 0.0, 0.0, rim, -0.6, -0.02, 48);
    ground(m, &d, &q, p[8], rng);
    cellar(m, &d, &q, rng);
    let mut halls: Vec<usize> = Vec::new();
    let mut used: Vec<usize> = Vec::new();
    // The cores of the storey below, so that each storey has a way down.
    let mut under: Vec<(usize, usize)> = Vec::new();
    for f in 0..mall {
        let hall = mall_floor(m, &d, &q, f, p[11], &mut used, &mut under, rng);
        halls.push(hall);
    }
    // The passages that cut from street to street through the bands.
    m.storey = 1;
    for x in q.cross.iter() {
        for side in [1.0, -1.0] {
            let far = reach(&q.out, *x, side > 0.0) - 0.4;
            let (y0, y1) = if side > 0.0 { (MALL / 2.0, far) } else { (-far, -MALL / 2.0) };
            if y1 - y0 < 5.0 {
                continue;
            }
            let pass = m.space("passage", x - 3.6, y0, x + 3.6, y1, RISE - SLAB, 0.0, false);
            way(m, halls[0], pass, *x, side * MALL / 2.0, 3.6);
            way(m, pass, OUTSIDE, *x, side * far, 3.2);
            m.check("se.exit.door", 3.2, 1.15, false);
            m.check("se.exit.passage", 7.2, 1.2, false);
            if m.lod == 0 {
                m.el(Kind::Slab, "passage floor");
                m.cube(d.floor, x - 3.6, y0, 0.001, x + 3.6, y1, 0.025);
                for s in [-1.0, 1.0] {
                    m.wall(Kind::Partition, Mat::Interior, p2(x + s * 3.6, y0), p2(x + s * 3.6, y1), 0.0, RISE - SLAB, 0.2, &[]);
                }
                // The screens at the two ends, one on the mall and one on the
                // street, with the way through drawn in each of them. The
                // passage had neither, so both of its doors named openings
                // the plan did not have.
                let (ym, ys) = if side > 0.0 { (y0, y1) } else { (y1, y0) };
                m.wall(Kind::CurtainWall, Mat::Glass, p2(x - 3.6, ym), p2(x + 3.6, ym), 0.0, RISE - SLAB, 0.15, &[door(3.6, 3.6, 2.6)]);
                m.wall(Kind::CurtainWall, Mat::Glass, p2(x - 3.6, ys), p2(x + 3.6, ys), 0.0, RISE - SLAB, 0.15, &[door(3.6, 3.2, 2.6)]);
                m.el(Kind::Ornament, "passage lights");
                let k = max(2.0, ((y1 - y0) / 3.4).floor()) as usize;
                for i in 0..k {
                    let y = lerp(y0, y1, (i as f64 + 0.5) / k as f64);
                    m.cube(Mat::Lamp, x - 2.4, y - 0.1, RISE - SLAB - 0.3, x + 2.4, y + 0.1, RISE - SLAB - 0.24);
                }
            }
        }
    }
    // The glazed roof over the atrium, and the roof of the bands.
    m.storey = mall as i32;
    atrium_roof(m, &d, &q, ztop - 0.3, rng);
    // The wings stand on the street edge, so that the roof of the mall is a
    // court wide enough for gardens and a row of houses.
    let deep0 = (least_reach(&q.out, q.xa, q.xb, true) + least_reach(&q.out, q.xa, q.xb, false)) / 2.0;
    // Everything above the mall goes down to the street by the shafts at the
    // mall edge, so no room up there stands further out than the escape
    // allows. The walk is the room's own depth, its width, up to 16 m along
    // the corridor to the nearest bridge, the bridge over the court and the
    // shaft's own lobby; the court and the rooms on the court side cancel
    // out of that sum, because a room on the court side is a room the bridge
    // does not have to cross. What is left is the far wall of the room and
    // the 22 m that its width and the corridor take: measured on the block
    // of 121 m the worst bedroom walks 55.4 m of the 60 that 7 kap. 19 par.
    // allows a sprinklered home, with its far wall 41.7 m out. Rooms are
    // therefore kept within 43 m of the middle of the mall, and a block
    // deeper than that carries a strip of roof behind its wings. The court
    // is capped as well, so that a wing still has 17.5 m to stand in.
    let serve = MALL / 2.0 + 36.0;
    let yc = min(max(MALL / 2.0 + 6.9, deep0 - 17.5), serve - 17.5);
    m.el(Kind::Roof, "podium roof");
    plate(m, Mat::Concrete, &q.out, q.x0, q.x1, ztop - SLAB, ztop, &vec![[q.xa - 4.5, -yc, q.xb + 4.5, yc]], 0.3);
    court(m, &d, &q, ztop, yc, p[7], rng);
    // What stands above: wings along the two long sides, and perhaps a tower.
    let up = if floors > mall { floors - mall } else { 0 };
    // How many of the levels above the mall are homes: the rest are offices,
    // and the hotel is in the tower.
    let keep = match p[5] {
        5 => 0,
        0 => 3,
        2 => 3,
        _ => 2,
    };
    let homes_from = if up > keep { up - keep } else { 0 };
    // The wall now knows where the homes begin and where the block ends.
    d.homes = mall + homes_from;
    d.crest = if up > 0 { mall + up - 1 } else { 99 };
    let mut z = ztop;
    let mut levels: Vec<(f64, f64, usize)> = Vec::new();
    for u in 0..up {
        let homes = u >= homes_from;
        let rise = if homes { HOME + 0.16 } else { OFFICE };
        levels.push((z, rise, if homes { 2 } else { 0 }));
        z += rise;
    }
    // A tower, where the design asks for one. Where it stands in a wing the
    // wing leaves the place to it: the tower builds its own corridor, rooms
    // and stairs there, and two floors in one place are two rooms in one
    // place. A tower over the court stands clear of both wings.
    let spots: Vec<(f64, f64)> = match p[6] {
        0 => vec![(q.xb - 13.0, 1.0)],
        1 => vec![(0.0, 0.0)],
        2 => vec![(q.xa + 13.0, 1.0), (q.xb - 13.0, -1.0)],
        3 => vec![(q.xb - 15.0, 1.0)],
        4 => Vec::new(),
        _ => Vec::new(),
    };
    let tower_half = if p[6] == 1 { 13.0 } else { 11.5 };
    // The cores of the floor below each wing floor, one list for each side of
    // the court, so that every floor has a way down its own stair.
    let mut north_under: Vec<(usize, usize)> = Vec::new();
    let mut south_under: Vec<(usize, usize)> = Vec::new();
    // The cores of the mall are carried up past its roof to serve the wings.
    // `under` holds the cores of the top storey of the mall, the north side
    // first and the south side after it, so the shafts above go on where
    // those leave off and every floor of a wing has a way down to the street.
    let mut north_core: Vec<(usize, usize)> = Vec::new();
    let mut south_core: Vec<(usize, usize)> = Vec::new();
    // The roof the shafts and the bridges carry themselves, which the wing
    // roof below does not reach over.
    let mut capped = 0.0;
    for i in 0..under.len() {
        if i < q.cores.len() {
            north_core.push(under[i]);
        } else {
            south_core.push(under[i]);
        }
    }
    for (u, lv) in levels.iter().enumerate() {
        m.storey = (mall + 1 + u) as i32;
        m.storeys.push(Storey { level: lv.0, height: lv.1 });
        let clear = lv.1 - if lv.2 == 2 { 0.6 } else { 0.64 };
        let last = u + 1 == up;
        for side in [1.0, -1.0] {
            let far = least_reach(&q.out, q.xa + 1.0, q.xb - 1.0, side > 0.0) - 0.45;
            if far - yc < 9.5 {
                continue;
            }
            let (a, b) = (yc, min(far, serve));
            if m.lod == 0 {
                m.el(Kind::Slab, "floor slab");
                wing_deck(m, Mat::Concrete, &q.out, q.x0, q.x1, yc, side > 0.0, lv.0 - 0.42, lv.0 - 0.02);
                wing_deck(m, if lv.2 == 2 { Mat::FloorWood } else { d.floor }, &q.out, q.x0, q.x1, yc, side > 0.0, lv.0 - 0.02, lv.0);
            }
            // The shaft of each core, one more storey of it, with its door at
            // the back where the wing is. It is built before the wing is
            // seated, because the core seats itself.
            let mut mine: Vec<(f64, usize)> = Vec::new();
            {
                let below = if side > 0.0 { north_core.clone() } else { south_core.clone() };
                let mut here: Vec<(usize, usize)> = Vec::new();
                for (k, cx) in q.cores.iter().enumerate() {
                    let (stair, lobby) = core(m, &d, *cx, side, lv.0, clear, lv.1, last, true, false, mall);
                    if k < below.len() {
                        m.link(stair, below[k].0, *cx - side * 2.45, side * (MALL / 2.0 + 3.3), 1.1);
                        m.link(lobby, below[k].1, *cx + side * 1.9, side * (MALL / 2.0 + 3.3), 1.3);
                    }
                    if last {
                        // The top of the shaft is roofed over, since there is
                        // no storey above it to do that.
                        let (ya, yb) = (side * (MALL / 2.0), side * (MALL / 2.0 + 6.6));
                        capped += 6.8 * 6.4;
                        if m.lod == 0 {
                            m.el(Kind::Roof, "core roof");
                            m.cube(Mat::Concrete, *cx - 3.5, min(ya, yb), lv.0 + clear, *cx + 3.5, max(ya, yb), lv.0 + clear + 0.34);
                            m.cube(d.roof, *cx - 3.5, min(ya, yb), lv.0 + clear + 0.34, *cx + 3.5, max(ya, yb), lv.0 + clear + 0.42);
                        }
                    }
                    here.push((stair, lobby));
                    // In the frame of the wing the shaft stands at this x,
                    // which is the far side of the court on the south.
                    mine.push((side * *cx, lobby));
                }
                if side > 0.0 {
                    north_core = here;
                } else {
                    south_core = here;
                }
            }
            let was = m.seat(0.0, if side > 0.0 { 0.0 } else { 0.0 }, 0.0, if side > 0.0 { 0 } else { 2 });
            if m.lod == 0 {
                // The wall that faces the court, with the gallery behind it.
                // It is cut where a bridge crosses it to a core shaft: the
                // bands are measured from the end the wall starts at, and
                // only the shafts that the floor bridges are counted, so that
                // the wall is not opened where no bridge comes.
                let mut gaps: Vec<(f64, f64)> = Vec::new();
                for (bx, _) in mine.iter() {
                    if *bx < q.xa - 1.0 || *bx > q.xb - 1.4 {
                        continue;
                    }
                    gaps.push((q.xb + 3.0 - (*bx + 3.2), q.xb + 3.0 - (*bx + 0.6)));
                }
                let fr = skin(m, &d, p2(q.xb + 3.0, a), p2(q.xa - 3.0, a), lv.0, lv.1, mall + u, false, &gaps, rng);
                let _ = fr;
            }
            let under = if side > 0.0 { &mut north_under } else { &mut south_under };
            capped += block_floor(m, &d, [q.xa - 3.0, a, q.xb + 3.0, b], lv.0, clear, lv.1, lv.2, last, u > 0, &mine, under, rng);
            m.frame = was;
        }
    }
    // The roof over the wings, on the same footprint as their floors, so that
    // no room on the top storey is left open to the sky.
    let mut roofed = 0.0;
    if up > 0 && m.lod == 0 {
        m.el(Kind::Roof, "wing roof");
        for side in [1.0, -1.0] {
            let far = least_reach(&q.out, q.xa + 1.0, q.xb - 1.0, side > 0.0) - 0.45;
            if far - yc < 9.5 {
                continue;
            }
            roofed += wing_deck(m, Mat::Concrete, &q.out, q.x0, q.x1, yc, side > 0.0, z - 0.42, z - 0.08);
            wing_deck(m, d.roof, &q.out, q.x0, q.x1, yc, side > 0.0, z - 0.08, z);
            // A parapet, so the roof is not a bare edge.
            for e in perimeter(&q.out, 6.5).iter() {
                let mid = p2((e.0.x + e.1.x) / 2.0, (e.0.y + e.1.y) / 2.0);
                if mid.y * side < yc - 1.5 {
                    continue;
                }
                m.el(Kind::Wall, "parapet");
                m.wall(Kind::Wall, d.wall, e.0, e.1, z, 0.95, 0.3, &[]);
            }
        }
    }
    // Every room on the top storey of the wings has that roof over it.
    if up > 0 && m.lod == 0 {
        let lastst = (mall + up) as i32;
        let mut under = 0.0;
        for sp in m.spaces.iter() {
            if sp.storey == lastst {
                under += sp.area;
            }
        }
        if under > 1.0 {
            m.check("roof.covers", (roofed + capped) / under, 1.0, false);
        }
    }
    if m.lod == 0 {
        bones(m, &q, &levels, mall, yc);
    }
    // The outside wall, storey by storey, all the way round.
    let runs = perimeter(&q.out, 6.5);
    let mut lit = 0.0;
    for (i, e) in runs.iter().enumerate() {
        let mid = p2((e.0.x + e.1.x) / 2.0, (e.0.y + e.1.y) / 2.0);
        let wing = (if mid.y < 0.0 { -mid.y } else { mid.y }) > yc - 1.5;
        for f in 0..mall {
            m.storey = f as i32 + 1;
            let g = skin(m, &d, e.0, e.1, f as f64 * RISE, RISE, f, f == 0, &Vec::new(), rng);
            lit += g;
        }
        if wing {
            for (u, lv) in levels.iter().enumerate() {
                m.storey = (mall + 1 + u) as i32;
                skin(m, &d, e.0, e.1, lv.0, lv.1, mall + u, false, &Vec::new(), rng);
            }
        } else if m.lod == 0 {
            // Where the block steps back, the roof of the podium is a terrace.
            m.el(Kind::Railing, "roof guard");
            m.rail(d.metal, e.0, e.1, ztop, 1.12, 0.16);
        }
        let _ = i;
    }
    for h in halls.iter() {
        m.spaces[*h].glazing = (q.xb - q.xa) * MALL * 0.35;
    }
    let _ = lit;
    // The crown.
    let mut top = z;
    m.storey = m.storeys.len() as i32 - 1;
    match p[4] {
        0 => {
            top = max(top, townhouses(m, &d, &q, ztop, yc, 2 + rng.below(2), rng));
        }
        1 => {
            // A curved crown, hovering over the block on its own columns.
            m.el(Kind::Roof, "crown");
            let half = (q.xb - q.xa) * 0.42;
            let k = 22;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..k + 1 {
                let t = i as f64 / k as f64;
                let x = lerp(-half, half, t);
                let dip = 1.0 - 0.72 * (2.0 * t - 1.0) * (2.0 * t - 1.0);
                let mut row = Vec::new();
                for j in 0..7 {
                    let s = j as f64 / 6.0;
                    let y = lerp(-yc - 3.0, yc + 3.0, s);
                    row.push(p3(x, y, z + 2.0 + 5.0 * dip - 3.0 * (2.0 * s - 1.0) * (2.0 * s - 1.0)));
                }
                g.push(row);
            }
            m.grid(d.roof, &g, false, 1);
            m.el(Kind::Column, "crown columns");
            for i in 0..6 {
                let x = lerp(-half + 4.0, half - 4.0, i as f64 / 5.0);
                for s in [-1.0, 1.0] {
                    m.drum(d.metal, x, s * (yc + 1.0), 0.3, z, z + 3.4, 10);
                }
            }
            top = z + 7.2;
        }
        2 => {
            m.el(Kind::Roof, "roof garden");
            for s in [-1.0, 1.0] {
                let far = least_reach(&q.out, q.xa, q.xb, s > 0.0) - 0.45;
                m.cube(Mat::Grass, q.xa, min(s * yc, s * far), z, q.xb, max(s * yc, s * far), z + 0.2);
                if m.lod == 0 {
                    let k = max(2.0, ((q.xb - q.xa) / 9.0).floor()) as usize;
                    for i in 0..k {
                        let x = lerp(q.xa + 2.0, q.xb - 2.0, (i as f64 + 0.5) / k as f64);
                        birch(m, &d, x, s * (yc + far) / 2.0, z + 0.2, rng.range(5.0, 8.0), rng);
                    }
                }
            }
            top = z + 1.0;
        }
        3 => {
            for s in [-1.0, 1.0] {
                let far = least_reach(&q.out, q.xa, q.xb, s > 0.0) - 0.45;
                m.el(Kind::Roof, "attic");
                top = max(top, m.gable(d.roof, d.wall, q.xa, min(s * yc, s * far), q.xb, max(s * yc, s * far), z, 0.95, 0.45, 0.3));
            }
        }
        4 => {
            for s in [-1.0, 1.0] {
                let far = least_reach(&q.out, q.xa, q.xb, s > 0.0) - 0.45;
                m.el(Kind::Roof, "seam roof");
                top = max(top, m.hip(d.roof, q.xa, min(s * yc, s * far), q.xb, max(s * yc, s * far), z, 0.42, 0.5));
            }
        }
        5 => {
            m.el(Kind::Roof, "north lights");
            let k = max(3.0, ((q.xb - q.xa) / 7.0).floor()) as usize;
            for i in 0..k {
                let a = lerp(q.xa, q.xb, i as f64 / k as f64);
                let b = lerp(q.xa, q.xb, (i + 1) as f64 / k as f64);
                for s in [-1.0, 1.0] {
                    let far = least_reach(&q.out, a, b, s > 0.0) - 0.45;
                    let (y0, y1) = (min(s * yc, s * far), max(s * yc, s * far));
                    m.quad(d.roof, p3(a, y0, z), p3(b, y0, z), p3(b, y1, z + 2.4), p3(a, y1, z + 2.4));
                    m.quad(Mat::Glass, p3(a, y0, z), p3(a, y0, z + 2.4), p3(b, y0, z + 2.4), p3(b, y0, z));
                }
            }
            top = z + 2.4;
        }
        _ => {
            m.el(Kind::Roof, "glazed ridge");
            let half = yc;
            let k = 16;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for i in 0..k + 1 {
                let x = lerp(q.xa, q.xb, i as f64 / k as f64);
                let mut row = Vec::new();
                for j in 0..5 {
                    let t = j as f64 / 4.0;
                    row.push(p3(x, lerp(-half, half, t), z + 4.0 * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0))));
                }
                g.push(row);
            }
            m.grid(Mat::Glass, &g, false, 1);
            top = z + 4.2;
        }
    }
    for (k, s) in spots.iter().enumerate() {
        // As in the wings: each floor of the tower is joined to the one below.
        let mut tall_under: Vec<(usize, usize)> = Vec::new();
        let hotel = p[6] != 1;
        let half = tower_half;
        let wing = s.1 != 0.0;
        // A tower on a wing stands on top of it and in the same band, so that
        // its corridor sits over the corridor below and its own stair comes
        // down into it: that corridor is the way out of the tower, over a
        // bridge to a core shaft. It is seated like the wing, turned about on
        // the south side. A tower over the court stands on its own: no deeper
        // than two rooms and a corridor, or its far rooms sit a plant room
        // away from a stair.
        let (tx, ya, yb) = if wing {
            let wf = least_reach(&q.out, q.xa + 1.0, q.xb - 1.0, s.1 > 0.0) - 0.45;
            (s.1 * s.0, yc, min(wf, serve))
        } else {
            let h = min(yc - 1.0, 11.0);
            (s.0, -h, h)
        };
        if wing {
            tall_under = if s.1 > 0.0 { north_under.clone() } else { south_under.clone() };
        }
        let seat = m.seat(0.0, 0.0, 0.0, if s.1 < 0.0 { 2 } else { 0 });
        let mut zz = z;
        let high = max(2.0, floors as f64 / 3.0) as usize;
        for f in 0..high {
            let rise = OFFICE;
            // Each floor of a tower is a storey of its own. They used to
            // share the last one, which made every room of every floor stand
            // in the same place as the rooms of all the others.
            m.storey = m.storeys.len() as i32;
            m.storeys.push(Storey { level: zz, height: rise });
            let shrink = if p[6] == 3 { (f / 4) as f64 * 1.6 } else { 0.0 };
            let r = [tx - half + shrink, ya + shrink * 0.5, tx + half - shrink, yb - shrink * 0.5];
            if r[2] - r[0] < 12.0 || r[3] - r[1] < 10.0 {
                break;
            }
            if m.lod == 0 {
                m.el(Kind::Slab, "tower slab");
                m.cube(Mat::Concrete, r[0], r[1], zz - 0.42, r[2], r[3], zz - 0.02);
                m.cube(d.floor, r[0], r[1], zz - 0.02, r[2], r[3], zz);
            }
            let _ = block_floor(m, &d, r, zz, rise - 0.34, rise, if hotel { 1 } else { 0 }, f + 1 == high, f > 0, &Vec::new(), &mut tall_under, rng);
            let e = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
            for i in 0..4 {
                for run in perimeter(&vec![e[i], e[(i + 1) % 4]], 6.5).iter() {
                    if dist2(run.0, run.1) < 0.2 {
                        continue;
                    }
                    skin(m, &d, run.0, run.1, zz, rise, f, false, &Vec::new(), rng);
                }
            }
            zz += rise;
        }
        if m.lod == 0 {
            m.el(Kind::Roof, "tower roof");
            m.cube(d.roof, tx - half, ya, zz - 0.3, tx + half, yb, zz);
            m.el(Kind::Ornament, "plant screen");
            m.rail(d.metal, p2(tx - half, ya), p2(tx + half, ya), zz, 2.2, 0.5);
        }
        m.frame = seat;
        top = max(top, zz);
        let _ = k;
    }
    // Snow settles on every flat roof and ledge.
    if d.snow > 0.03 && m.lod == 0 {
        m.el(Kind::Roof, "snow");
        for s in [-1.0, 1.0] {
            let far = least_reach(&q.out, q.xa + 1.0, q.xb - 1.0, s > 0.0) - 0.45;
            if far - yc < 9.5 {
                continue;
            }
            wing_deck(m, Mat::Snow, &q.out, q.x0, q.x1, yc + 0.4, s > 0.0, z, z + d.snow);
        }
    }
    m.look_at_rooms(top);
    // What the quarter holds, counted from the rooms themselves.
    let mut shops = 0;
    let mut homes = 0;
    let mut beds = 0;
    let mut area = 0.0;
    for sp in m.spaces.iter() {
        area += sp.area;
        if sp.name == "guest room" {
            beds += 1;
        }
        if sp.name == "living room" {
            homes += 1;
        }
        if sp.load > 5.0 && sp.load < 6.0 {
            shops += 1;
        }
    }
    m.fact("Shop units", format!("{}", shops));
    m.fact("Homes", format!("{}", homes));
    m.fact("Hotel rooms", format!("{}", beds));
    m.fact("Gross floor area", format!("{} m2", area as i64));
    // Swedish daylight, by the rule of thumb that stands for a daylight
    // factor of one per cent.
    for i in 0..m.spaces.len() {
        if m.spaces[i].habitable && m.spaces[i].area > 0.0 {
            m.check("se.daylight", m.spaces[i].glazing / m.spaces[i].area, 0.10, false);
        }
    }
    top
}

/// The streets, pavements, trees and furniture round the block. `kind` is the
/// ground family: an esplanade, a square, a plaza, a quay, a tram street or a
/// bus plaza, which lies against the first long side.
fn ground(m: &mut Model, d: &Dress, q: &Quarter, kind: usize, rng: &mut Rng) {
    let runs = perimeter(&q.out, 9.0);
    let wide = match kind {
        0 => 26.0,
        1 => 22.0,
        3 => 24.0,
        _ => 18.0,
    };
    m.storey = 1;
    for (i, e) in runs.iter().enumerate() {
        let l = along(e.0, e.1);
        let mid = p2((e.0.x + e.1.x) / 2.0, (e.0.y + e.1.y) / 2.0);
        // The side that the chosen ground lies against: the west end, where
        // the esplanade of the real block runs.
        let special = mid.x < q.x0 + (q.x1 - q.x0) * 0.08;
        let w = if special { wide } else { 13.0 };
        m.el(Kind::Road, "pavement");
        m.block(if d.snow > 0.03 { Mat::Snow } else { Mat::Paving }, &l, 0.0, l.l, 0.25, 4.6, -0.04, 0.14);
        m.el(Kind::Road, "carriageway");
        m.block(Mat::Asphalt, &l, 0.0, l.l, 4.6, w, -0.04, 0.02);
        m.el(Kind::Road, "kerb");
        m.block(Mat::Granite, &l, 0.0, l.l, 4.46, 4.62, -0.04, 0.15);
        if m.lod > 0 {
            continue;
        }
        if !special {
            m.el(Kind::Road, "lane marking");
            let k = max(1.0, (l.l / 4.0).floor()) as usize;
            for j in 0..k {
                let u = l.l * (j as f64 + 0.3) / k as f64;
                m.block(Mat::Whitewash, &l, u, u + l.l / k as f64 * 0.4, w * 0.6 - 0.06, w * 0.6 + 0.06, 0.02, 0.03);
            }
        }
        // Trees along the kerb, and a lamp between every second pair.
        let step = if special { 7.0 } else { 11.0 };
        let k = max(1.0, (l.l / step).floor()) as usize;
        for j in 0..k {
            let u = l.l * (j as f64 + 0.5) / k as f64;
            let rows = if special && kind == 0 { 2 } else { 1 };
            for t in 0..rows {
                let v = if rows == 2 { 5.6 + 9.0 * t as f64 } else { 2.6 };
                let at = l.flat(u, v);
                if special && kind == 3 {
                    continue;
                }
                m.el(Kind::Terrain, "tree pit");
                m.cube(Mat::Earth, at.x - 0.8, at.y - 0.8, 0.0, at.x + 0.8, at.y + 0.8, 0.14);
                birch(m, d, at.x, at.y, 0.12, rng.range(8.0, 13.0), rng);
            }
            if j % 2 == 0 {
                let at = l.flat(u + step * 0.5, 3.9);
                lamppost(m, d, at.x, at.y, 0.14);
            }
        }
        if special {
            match kind {
                1 => {
                    // Market stalls on the square before the main door.
                    let n = max(2.0, (l.l / 6.0).floor()) as usize;
                    for j in 0..n {
                        let at = l.flat(l.l * (j as f64 + 0.5) / n as f64, 9.0);
                        m.el(Kind::Furniture, "market stall");
                        m.cube(Mat::DarkTimber, at.x - 1.4, at.y - 0.9, 0.14, at.x + 1.4, at.y + 0.9, 0.95);
                        m.tint = rng.range(-80.0, 80.0) as i8;
                        m.cube(Mat::Fabric, at.x - 1.7, at.y - 1.2, 2.3, at.x + 1.7, at.y + 1.2, 2.4);
                        m.tint = 0;
                        for s in [-1.0, 1.0] {
                            m.cube(Mat::Steel, at.x + s * 1.4 - 0.03, at.y - 0.03, 0.95, at.x + s * 1.4 + 0.03, at.y + 0.03, 2.3);
                        }
                    }
                }
                3 => {
                    m.el(Kind::Terrain, "quay");
                    m.block(Mat::Granite, &l, 0.0, l.l, 6.0, 7.0, -1.2, 0.3);
                    m.block(Mat::Water, &l, 0.0, l.l, 7.0, wide + 24.0, -1.2, -0.25);
                }
                4 => {
                    m.el(Kind::Road, "tram rails");
                    for v in [8.0, 9.44, 12.0, 13.44] {
                        m.block(Mat::Steel, &l, 0.0, l.l, v - 0.035, v + 0.035, 0.0, 0.06);
                    }
                }
                5 => {
                    // Shelters, and a clock on a post.
                    let n = max(1.0, (l.l / 16.0).floor()) as usize;
                    for j in 0..n {
                        let at = l.flat(l.l * (j as f64 + 0.5) / n as f64, 7.4);
                        m.el(Kind::Ornament, "bus shelter");
                        m.cube(Mat::Glass, at.x - 3.0, at.y - 0.05, 0.3, at.x + 3.0, at.y + 0.05, 2.3);
                        m.cube(d.metal, at.x - 3.2, at.y - 1.6, 2.3, at.x + 3.2, at.y + 1.6, 2.42);
                        for s in [-1.0, 1.0] {
                            m.cube(d.metal, at.x + s * 3.0 - 0.06, at.y - 0.06, 0.0, at.x + s * 3.0 + 0.06, at.y + 0.06, 2.3);
                        }
                        m.el(Kind::Furniture, "bench");
                        m.cube(Mat::Oak, at.x - 2.2, at.y + 0.1, 0.42, at.x + 2.2, at.y + 0.55, 0.48);
                    }
                    let at = l.flat(l.l * 0.5, 11.0);
                    m.el(Kind::Ornament, "clock");
                    m.lathe(d.metal, at.x, at.y, &[(0.12, 0.14), (0.08, 4.0)], 8, 0.0, TAU, 2);
                    m.lathe(Mat::Whitewash, at.x, at.y, &[(0.0, 4.0), (0.5, 4.05), (0.5, 4.3), (0.0, 4.35)], 14, 0.0, TAU, 1);
                }
                _ => {}
            }
        }
        let _ = i;
    }
    // Banks of ploughed snow along the kerbs.
    if d.snow > 0.05 && m.lod == 0 {
        for (i, e) in runs.iter().enumerate() {
            // The plough leaves a low ridge, not a wall: it rises in the
            // middle of a run and dies away at both ends, and every third run
            // is left clear for a crossing or a door.
            if i % 3 == 2 {
                continue;
            }
            let l = along(e.0, e.1);
            if l.l < 2.4 {
                continue;
            }
            m.el(Kind::Terrain, "snow bank");
            let high = min(0.35, d.snow * rng.range(1.8, 2.9));
            let k = max(4.0, (l.l / 1.3).floor()) as usize;
            let wob = rng.range(0.0, 6.2);
            let mut g: Vec<Vec<V3>> = Vec::new();
            for a in 0..k + 1 {
                let t = a as f64 / k as f64;
                let u = lerp(0.5, l.l - 0.5, t);
                let ends = 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0);
                let rough = 0.78 + 0.22 * sin(wob + t * 9.0);
                let mut row = Vec::new();
                for b in 0..5 {
                    let v = b as f64 / 4.0;
                    let at = l.flat(u, lerp(4.62, 6.18, v));
                    let across = 1.0 - (2.0 * v - 1.0) * (2.0 * v - 1.0);
                    row.push(p3(at.x, at.y, 0.02 + high * ends * rough * root(across)));
                }
                g.push(row);
            }
            m.grid(Mat::Snow, &g, false, 1);
        }
    }
}
