//! Furniture, and the rules for where it goes. Pieces stand against walls or
//! in the middle of a room, clear of doors, with space to use them. Every
//! piece is drawn from parts with believable sizes, and each look gives them
//! their own timber, metal, cloth and legs.

use crate::decor;
use crate::kit::*;
use crate::math::*;
use crate::model::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Modern,
    Classic,
    Medieval,
    Roman,
    Chinese,
    Japanese,
    /// Dark Gothic: black oak, iron, stone and deep colour.
    Gothic,
    Renaissance,
    Baroque,
    Victorian,
    Deco,
    MidCentury,
    Minimal,
    Nordic,
    Industrial,
    /// The warm, pale, stone and linen of a luxury villa.
    Villa,
    HighTech,
}

/// A look that belongs to the last hundred years.
pub fn modernish(l: Look) -> bool {
    match l {
        Look::Modern | Look::Minimal | Look::MidCentury | Look::HighTech | Look::Nordic | Look::Industrial | Look::Villa | Look::Deco => true,
        _ => false,
    }
}

/// A look with mouldings, orders and gilding.
pub fn classical(l: Look) -> bool {
    match l {
        Look::Classic | Look::Victorian | Look::Baroque | Look::Renaissance | Look::Roman | Look::Deco | Look::Villa => true,
        _ => false,
    }
}

/// A look from before the printing press.
pub fn olden(l: Look) -> bool {
    l == Look::Medieval || l == Look::Gothic
}

/// What a look is made of, and how its pieces are shaped.
#[derive(Clone, Copy)]
pub struct Feel {
    pub wood: Mat,
    pub dark: Mat,
    pub metal: Mat,
    pub stone: Mat,
    pub seat: Mat,
    pub cloth: Mat,
    pub accent: Mat,
    /// 0 square, 1 turned, 2 cabriole, 3 steel tube, 4 plinth, 5 trestle,
    /// 6 splayed round, 7 hairpin.
    pub leg: u8,
    /// How much carving and moulding a piece carries, 0 to 1.
    pub carved: f64,
    /// How soft and deep the upholstery is, 0 to 1.
    pub plump: f64,
}

pub fn feel(l: Look) -> Feel {
    let base = Feel {
        wood: Mat::Oak,
        dark: Mat::DarkTimber,
        metal: Mat::DarkMetal,
        stone: Mat::Marble,
        seat: Mat::Fabric,
        cloth: Mat::Curtain,
        accent: Mat::Slate,
        leg: 0,
        carved: 0.0,
        plump: 0.5,
    };
    match l {
        Look::Modern => Feel { leg: 0, plump: 0.6, ..base },
        Look::Minimal => Feel { wood: Mat::Oak, metal: Mat::Chrome, seat: Mat::Felt, accent: Mat::Ceiling, leg: 4, plump: 0.35, ..base },
        Look::HighTech => Feel { wood: Mat::Titanium, dark: Mat::DarkMetal, metal: Mat::Chrome, seat: Mat::Leather, accent: Mat::Steel, leg: 3, plump: 0.4, ..base },
        Look::Nordic => Feel { wood: Mat::Oak, dark: Mat::Timber, metal: Mat::Steel, seat: Mat::Linen, cloth: Mat::Linen, accent: Mat::SignBlue, leg: 6, carved: 0.05, plump: 0.5, ..base },
        Look::MidCentury => Feel { wood: Mat::Timber, dark: Mat::DarkTimber, metal: Mat::Bronze, seat: Mat::Fabric, accent: Mat::Crop, leg: 6, plump: 0.45, ..base },
        Look::Industrial => Feel { wood: Mat::Timber, dark: Mat::DarkTimber, metal: Mat::Steel, stone: Mat::Concrete, seat: Mat::Leather, cloth: Mat::Felt, accent: Mat::DarkMetal, leg: 7, plump: 0.4, ..base },
        Look::Deco => Feel { wood: Mat::DarkTimber, dark: Mat::Screen, metal: Mat::Gold, stone: Mat::Marble, seat: Mat::Fabric, cloth: Mat::Fabric, accent: Mat::Gold, leg: 4, carved: 0.35, plump: 0.7, ..base },
        Look::Victorian => Feel { wood: Mat::DarkTimber, dark: Mat::DarkTimber, metal: Mat::Bronze, seat: Mat::Leather, cloth: Mat::Curtain, accent: Mat::RedPaint, leg: 1, carved: 0.75, plump: 0.9, ..base },
        Look::Baroque => Feel { wood: Mat::DoorWood, dark: Mat::DarkTimber, metal: Mat::Gold, stone: Mat::Marble, seat: Mat::Fabric, cloth: Mat::Fabric, accent: Mat::Gold, leg: 2, carved: 1.0, plump: 0.95, ..base },
        Look::Renaissance => Feel { wood: Mat::DarkTimber, dark: Mat::DarkTimber, metal: Mat::Bronze, stone: Mat::Limestone, seat: Mat::Leather, accent: Mat::GlazedTile, leg: 5, carved: 0.6, plump: 0.4, ..base },
        Look::Gothic => Feel { wood: Mat::DarkTimber, dark: Mat::Screen, metal: Mat::DarkMetal, stone: Mat::Stone, seat: Mat::Leather, cloth: Mat::Curtain, accent: Mat::RedPaint, leg: 5, carved: 0.8, plump: 0.15, ..base },
        Look::Medieval => Feel { wood: Mat::DarkTimber, dark: Mat::DarkTimber, metal: Mat::DarkMetal, stone: Mat::Stone, seat: Mat::Leather, accent: Mat::RedPaint, leg: 5, carved: 0.35, plump: 0.15, ..base },
        Look::Roman => Feel { wood: Mat::DarkTimber, metal: Mat::Bronze, stone: Mat::Marble, seat: Mat::RedPaint, accent: Mat::RedPaint, leg: 1, carved: 0.5, plump: 0.4, ..base },
        Look::Chinese => Feel { wood: Mat::DoorWood, dark: Mat::DarkTimber, metal: Mat::Bronze, seat: Mat::RedPaint, accent: Mat::RedPaint, leg: 1, carved: 0.55, plump: 0.25, ..base },
        Look::Japanese => Feel { wood: Mat::Timber, dark: Mat::DarkTimber, metal: Mat::DarkMetal, seat: Mat::Linen, cloth: Mat::Linen, accent: Mat::DarkTimber, leg: 0, carved: 0.1, plump: 0.3, ..base },
        Look::Villa => Feel { wood: Mat::Oak, dark: Mat::Timber, metal: Mat::Bronze, stone: Mat::Marble, seat: Mat::Linen, cloth: Mat::Linen, accent: Mat::Marble, leg: 0, carved: 0.15, plump: 0.8, ..base },
        Look::Classic => Feel { wood: Mat::Oak, dark: Mat::DarkTimber, metal: Mat::Bronze, seat: Mat::Leather, accent: Mat::GlazedTile, leg: 1, carved: 0.45, plump: 0.75, ..base },
    }
}

/// How rich a look is by habit, before a building says otherwise.
pub fn wealth_of(l: Look) -> f64 {
    match l {
        Look::Baroque => 0.95,
        Look::Victorian | Look::Villa => 0.8,
        Look::Renaissance | Look::Deco | Look::Gothic => 0.72,
        Look::Classic | Look::Chinese | Look::Roman => 0.6,
        Look::Modern | Look::HighTech | Look::MidCentury => 0.5,
        Look::Minimal | Look::Nordic | Look::Japanese => 0.45,
        _ => 0.38,
    }
}

pub struct Room {
    pub r: [f64; 4],
    pub z: f64,
    pub h: f64,
    /// Outside walls: south, east, north, west.
    pub out: [bool; 4],
    solid: Vec<[f64; 4]>,
    clear: Vec<[f64; 4]>,
    /// Doors: along y, position, middle, width.
    pub ways: Vec<(bool, f64, f64, f64)>,
    /// Windows: along y, position, middle, width, sill, head.
    pub wins: Vec<(bool, f64, f64, f64, f64, f64)>,
    pub look: Look,
    /// 0 plain, 1 palatial.
    pub wealth: f64,
    /// False where a vault or a roof shows instead of a ceiling.
    pub ceiled: bool,
    /// The least clear floor left in front of any piece in the room.
    pub least: f64,
    /// Looks whose rules are merged here, each with its weight, and whether
    /// the first keeps the shell and the second the furniture.
    pub mates: Vec<(Look, f64)>,
    pub fill: bool,
    /// Places a piece was drawn in and did not fit, which the next search
    /// leaves alone.
    tried: Vec<[f64; 4]>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Middle,
    Corner,
    Window,
}

fn hits(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] < b[2] - 1e-6 && b[0] < a[2] - 1e-6 && a[1] < b[3] - 1e-6 && b[1] < a[3] - 1e-6
}

impl Room {
    pub fn new(r: [f64; 4], z: f64, h: f64, out: [bool; 4], ways: Vec<(bool, f64, f64, f64)>, look: Look) -> Room {
        let mut clear = Vec::new();
        for (up, pos, mid, w) in ways.iter() {
            // The inspector keeps a square of side max(w, 0.8) clear, its
            // middle 0.45 m out from the door, on both sides of it. Keep at
            // least that much, so that a piece placed here is never a fault.
            let g = max(0.95, 0.45 + max(*w, 0.8) / 2.0 + 0.02);
            let (a, b) = (mid - w / 2.0 - 0.08, mid + w / 2.0 + 0.08);
            clear.push(if *up { [pos - g, a, pos + g, b] } else { [a, pos - g, b, pos + g] });
        }
        let i = |o: bool| if o { 0.2 } else { 0.08 };
        let r = [r[0] + i(out[3]), r[1] + i(out[0]), r[2] - i(out[1]), r[3] - i(out[2])];
        Room { r, z, h, out, solid: Vec::new(), clear, ways, wins: Vec::new(), look, wealth: wealth_of(look), ceiled: true, least: 9.0, mates: Vec::new(), fill: false, tried: Vec::new() }
    }

    pub fn bar_off(&mut self, r: [f64; 4]) {
        self.solid.push(r);
    }

    /// True if a piece with this footprint would stand inside the room and
    /// clear of every other piece and of the way to each door.
    pub fn open(&self, r: [f64; 4]) -> bool {
        for s in self.solid.iter() {
            if hits(s, &r) {
                return false;
            }
        }
        for s in self.clear.iter() {
            if hits(s, &r) {
                return false;
            }
        }
        self.r[0] <= r[0] + 1e-6 && self.r[1] <= r[1] + 1e-6 && r[2] <= self.r[2] + 1e-6 && r[3] <= self.r[3] + 1e-6
    }

    /// Tells the room where its windows are, so that curtains, window seats
    /// and the light of the room can answer to them.
    pub fn glazed(mut self, wins: Vec<(bool, f64, f64, f64, f64, f64)>) -> Room {
        self.wins = wins;
        self
    }
    pub fn worth(mut self, wealth: f64) -> Room {
        self.wealth = limit(wealth, 0.0, 1.0);
        self
    }
    /// A room whose ceiling is a vault or a roof drawn by somebody else.
    pub fn open_above(mut self) -> Room {
        self.ceiled = false;
        self
    }

    /// Floor that no piece and no route has taken: a share of the whole.
    pub fn free(&self) -> f64 {
        let whole = (self.r[2] - self.r[0]) * (self.r[3] - self.r[1]);
        let mut used = 0.0;
        for s in self.solid.iter() {
            used += (s[2] - s[0]) * (s[3] - s[1]);
        }
        if whole < 1e-6 {
            0.0
        } else {
            max(0.0, 1.0 - used / whole)
        }
    }

    /// Footprint of a piece `w` wide and from `d0` to `d1` off a wall.
    fn foot(&self, q: usize, u: f64, w: f64, d0: f64, d1: f64) -> [f64; 4] {
        let r = self.r;
        match q {
            0 => [r[0] + u, r[1] + d0, r[0] + u + w, r[1] + d1],
            1 => [r[2] - d1, r[1] + u, r[2] - d0, r[1] + u + w],
            2 => [r[2] - u - w, r[3] - d1, r[2] - u, r[3] - d0],
            _ => [r[0] + d0, r[3] - u - w, r[0] + d1, r[3] - u],
        }
    }

    /// Finds a stretch of wall for a piece `w` by `d` that needs `room` in
    /// front. Tall pieces keep off outside walls.
    pub fn wall(&mut self, w: f64, d: f64, room: f64, tall: bool, side: Side) -> Option<(f64, f64, u8)> {
        let r = self.r;
        let mut best = 1.0e9;
        let mut at = (0, 0.0);
        for q in 0..4 {
            let l = if q % 2 == 0 { r[2] - r[0] } else { r[3] - r[1] };
            let deep = if q % 2 == 0 { r[3] - r[1] } else { r[2] - r[0] };
            if w > l + 1e-6 || d + room * 0.7 > deep {
                continue;
            }
            let steps = ceil((l - w) / 0.12) as usize;
            for i in 0..steps + 1 {
                let u = if steps == 0 { 0.0 } else { (l - w) * i as f64 / steps as f64 };
                let body = self.foot(q, u, w, 0.0, d);
                let front = self.foot(q, u, w, d, d + room);
                let mut free = true;
                for s in self.solid.iter() {
                    free = free && !hits(s, &body) && !hits(s, &front);
                }
                for s in self.clear.iter() {
                    free = free && !hits(s, &body);
                }
                for s in self.tried.iter() {
                    free = free && !hits(s, &body);
                }
                if !free {
                    continue;
                }
                let off = u + w / 2.0 - l / 2.0;
                let off = if off < 0.0 { -off } else { off };
                let mut cost = match side {
                    Side::Middle => off * 2.0,
                    _ => (l - w) / 2.0 - off,
                };
                if tall && self.out[q] {
                    cost += 6.0;
                }
                if side == Side::Window {
                    cost += if self.out[q] { -4.0 } else { 0.0 };
                }
                for (up, pos, mid, _) in self.ways.iter() {
                    // Not on the wall with the door, if there is a choice.
                    let edge = [r[1], r[2], r[3], r[0]][q];
                    let same = *up == (q % 2 == 1) && pos - edge < 0.5 && edge - pos < 0.5;
                    if same {
                        cost += 1.2;
                    }
                    let _ = mid;
                }
                if cost < best {
                    best = cost;
                    at = (q, u);
                }
            }
        }
        if best > 1.0e8 {
            return None;
        }
        let (q, u) = at;
        let body = self.foot(q, u, w, 0.0, d);
        let front = self.foot(q, u, w, d, d + room);
        self.solid.push(body);
        self.clear.push(front);
        if d > 0.3 {
            self.least = min(self.least, room);
        }
        let p = match q {
            0 => (r[0] + u, r[1]),
            1 => (r[2], r[1] + u),
            2 => (r[2] - u, r[3]),
            _ => (r[0], r[3] - u),
        };
        Some((p.0, p.1, q as u8))
    }

    /// The free place nearest to the middle of the room.
    pub fn middle(&mut self, w: f64, d: f64, gap: f64) -> Option<(f64, f64)> {
        let r = self.r;
        let (cx, cy) = ((r[0] + r[2] - w) / 2.0, (r[1] + r[3] - d) / 2.0);
        let mut best = 1.0e9;
        let mut at = (0.0, 0.0);
        for i in 0..21 {
            for j in 0..21 {
                let x = lerp(r[0] + gap, r[2] - gap - w, i as f64 / 20.0);
                let y = lerp(r[1] + gap, r[3] - gap - d, j as f64 / 20.0);
                if r[2] - r[0] < w + 2.0 * gap || r[3] - r[1] < d + 2.0 * gap {
                    return None;
                }
                let b = [x, y, x + w, y + d];
                let wide = [x - gap * 0.8, y - gap * 0.8, x + w + gap * 0.8, y + d + gap * 0.8];
                let mut free = true;
                for s in self.solid.iter() {
                    free = free && !hits(s, &wide);
                }
                for s in self.clear.iter() {
                    free = free && !hits(s, &b);
                }
                for s in self.tried.iter() {
                    free = free && !hits(s, &b);
                }
                let c = dist2(p2(x, y), p2(cx, cy));
                if free && c < best {
                    best = c;
                    at = (x, y);
                }
            }
        }
        if best > 1.0e8 {
            return None;
        }
        self.solid.push([at.0, at.1, at.0 + w, at.1 + d]);
        self.least = min(self.least, gap);
        Some(at)
    }

    /// How deep a box bites into another one: the least of its three
    /// overlaps, which is what the inspector measures.
    fn bite(a: &[f64; 4], b: &[f64; 4]) -> f64 {
        let dx = min(a[2], b[2]) - max(a[0], b[0]);
        let dy = min(a[3], b[3]) - max(a[1], b[1]);
        min(dx, dy)
    }

    /// Called once a piece has been drawn. It measures what really stands
    /// there, which is often wider than what was asked for, and reserves
    /// that instead. It answers false when the piece as drawn stands in a
    /// door's way, in another piece, or through a wall, so that the caller
    /// can take it away again and look for another place.
    ///
    /// `front` is the clear floor that was asked for ahead of the piece and
    /// `q` the wall it stands against, as `wall` counts them. A piece that
    /// reserved no floor ahead of it passes front = 0.
    pub fn settle(&mut self, m: &mut Model, k: &Mark, front: f64, q: u8) -> bool {
        let asked = match self.solid.pop() {
            Some(b) => b,
            None => return true,
        };
        if front > 0.0 {
            self.clear.pop();
        }
        let real = m.since(k, self.z + 0.06);
        let grown = match real {
            None => asked,
            Some(b) => [min(b[0], asked[0]), min(b[1], asked[1]), max(b[3], asked[2]), max(b[4], asked[3])],
        };
        // Does it stand in a door's way? The first boxes of `clear` are the
        // doors; what comes after is floor kept ahead of other pieces.
        let mut ok = true;
        for i in 0..self.ways.len().min(self.clear.len()) {
            ok = ok && Room::bite(&self.clear[i], &grown) < 0.09;
        }
        for b in self.solid.iter() {
            ok = ok && Room::bite(b, &grown) < 0.09;
        }
        // Does it reach through a wall?
        let out = max(
            max(self.r[0] - grown[0], self.r[1] - grown[1]),
            max(grown[2] - self.r[2], grown[3] - self.r[3]),
        );
        let across = min(grown[2] - grown[0], grown[3] - grown[1]);
        ok = ok && (out < 0.09 || across < 0.11);
        if !ok {
            self.tried.push(asked);
            return false;
        }
        self.solid.push(grown);
        if front > 0.0 {
            self.clear.push(match q % 4 {
                0 => [grown[0], grown[3], grown[2], grown[3] + front],
                1 => [grown[0] - front, grown[1], grown[0], grown[3]],
                2 => [grown[0], grown[1] - front, grown[2], grown[1]],
                _ => [grown[2], grown[1], grown[2] + front, grown[3]],
            });
        }
        true
    }

    /// Forgets the places that pieces failed in, so that a later piece of
    /// another shape may still use them.
    pub fn forget(&mut self) {
        self.tried.clear();
    }
}

pub fn soft(m: &mut Model, mat: Mat, a: V3, b: V3, r: f64, puff: f64) {
    let c = mul(add(a, b), 0.5);
    let h = mul(sub(b, a), 0.5);
    let r = min(r, min(h.x, min(h.y, h.z)) * 0.95);
    let cuts = |e: f64| [-e, -e + r * 0.3, -e + r, 0.0, e - r, e - r * 0.3, e];
    let shape = |p: V3| -> (V3, V3) {
        let q = p3(limit(p.x, -h.x + r, h.x - r), limit(p.y, -h.y + r, h.y - r), limit(p.z, -h.z + r, h.z - r));
        let n = unit(sub(p, q));
        let (u, v) = (p.x / h.x, p.y / h.y);
        let lift = puff * (1.0 - u * u) * (1.0 - v * v) * if p.z > 0.0 { 1.0 } else { 0.0 };
        (add(c, add(add(q, mul(n, r)), p3(0.0, 0.0, lift))), n)
    };
    for f in 0..5 {
        // Four sides and the top. Nobody looks under a cushion.
        let (gu, gv) = match f {
            0 | 1 => (cuts(h.x), cuts(h.z)),
            2 | 3 => (cuts(h.y), cuts(h.z)),
            _ => (cuts(h.x), cuts(h.y)),
        };
        let at = |i: usize, j: usize| match f {
            0 => p3(gu[i], -h.y, gv[j]),
            1 => p3(-gu[i], h.y, gv[j]),
            2 => p3(h.x, gu[i], gv[j]),
            3 => p3(-h.x, -gu[i], gv[j]),
            _ => p3(gu[i], gv[j], h.z),
        };
        for i in 0..6 {
            for j in 0..6 {
                let (p, q, s, t) = (shape(at(i, j)), shape(at(i + 1, j)), shape(at(i + 1, j + 1)), shape(at(i, j + 1)));
                m.tri_n(mat, p.0, q.0, s.0, p.1, q.1, s.1);
                m.tri_n(mat, p.0, s.0, t.0, p.1, s.1, t.1);
            }
        }
    }
}

/// One leg, in the manner of its look. `(x, y)` is its middle at the floor
/// and `(sx, sy)` points away from the middle of the piece.
pub fn leg(m: &mut Model, f: &Feel, mat: Mat, x: f64, y: f64, h: f64, t: f64, sx: f64, sy: f64) {
    match f.leg {
        1 => {
            // Turned: rings and a swell, as on a lathe.
            m.lathe(
                mat,
                x,
                y,
                &[
                    (t * 0.52, 0.0),
                    (t * 0.52, h * 0.05),
                    (t * 0.33, h * 0.09),
                    (t * 0.48, h * 0.17),
                    (t * 0.3, h * 0.26),
                    (t * 0.42, h * 0.46),
                    (t * 0.25, h * 0.58),
                    (t * 0.3, h * 0.64),
                    (t * 0.46, h * 0.82),
                    (t * 0.5, h * 0.94),
                    (t * 0.5, h),
                ],
                10,
                0.0,
                TAU,
                1,
            );
        }
        2 => {
            // Cabriole: out at the knee, in at the ankle, a pad foot.
            let n = 8;
            let at = |s: f64| -> V3 {
                let out = h * (0.13 * sin(s * PI * 0.95) + 0.05 * (1.0 - s) * (1.0 - s) - 0.02 * s);
                p3(x + out * sx, y + out * sy, h * s)
            };
            for k in 0..n {
                let (a, b) = (at(k as f64 / n as f64), at((k + 1) as f64 / n as f64));
                let w = t * lerp(0.95, 0.62, k as f64 / n as f64);
                m.bar(mat, a, b, w, w);
            }
            m.lathe(mat, x + h * 0.18 * sx, y + h * 0.18 * sy, &[(t * 0.3, 0.0), (t * 0.62, t * 0.3), (t * 0.4, t * 0.62)], 10, 0.0, TAU, 1);
        }
        3 | 7 => {
            // Steel: a thin tube, or a hairpin of two.
            if f.leg == 3 {
                m.lathe(f.metal, x, y, &[(t * 0.34, 0.0), (t * 0.34, h)], 10, 0.0, TAU, 2);
            } else {
                for k in [-1.0, 1.0] {
                    m.bar(f.metal, p3(x + k * t * 0.5 * sy + t * 0.3 * sx, y - k * t * 0.5 * sx + t * 0.3 * sy, 0.0), p3(x, y, h), t * 0.22, t * 0.22);
                }
            }
        }
        6 => {
            // Splayed and round, tapering to the floor.
            let s = h * 0.1;
            m.bar(mat, p3(x + s * sx, y + s * sy, 0.0), p3(x, y, h), t * 0.6, t * 0.6);
            m.lathe(mat, x, y, &[(t * 0.5, h * 0.72), (t * 0.5, h)], 8, 0.0, TAU, 2);
        }
        _ => {
            // Square, tapered a little towards the floor.
            m.lathe(mat, x, y, &[(t * 0.36, 0.0), (t * 0.5, h * 0.3), (t * 0.5, h)], 4, PI / 4.0, TAU + PI / 4.0, 2);
        }
    }
}

/// Four legs under a piece `w` by `d`, set `i` in from its corners, or the
/// plinth or trestles that take their place.
pub fn stand(m: &mut Model, f: &Feel, mat: Mat, w: f64, d: f64, h: f64, t: f64, i: f64) {
    if h < 0.02 {
        return;
    }
    match f.leg {
        4 => {
            m.cube(mat, i + t, i + t, 0.0, w - i - t, d - i - t, h);
        }
        5 => {
            // Trestles: a post on a sledge foot, braced by a stretcher.
            for x in [w * 0.17, w * 0.83] {
                m.cube(mat, x - t * 0.8, d * 0.5 - t * 0.8, 0.0, x + t * 0.8, d * 0.5 + t * 0.8, h);
                m.cube(mat, x - t * 1.2, i, 0.0, x + t * 1.2, d - i, t * 1.1);
                m.cube(mat, x - t, i + t, h - t * 1.3, x + t, d - i - t, h);
            }
            m.cube(mat, w * 0.17, d * 0.5 - t * 0.5, h * 0.3, w * 0.83, d * 0.5 + t * 0.5, h * 0.3 + t * 0.9);
        }
        _ => {
            for (x, y, sx, sy) in [
                (i + t / 2.0, i + t / 2.0, -1.0, -1.0),
                (w - i - t / 2.0, i + t / 2.0, 1.0, -1.0),
                (i + t / 2.0, d - i - t / 2.0, -1.0, 1.0),
                (w - i - t / 2.0, d - i - t / 2.0, 1.0, 1.0),
            ] {
                let l = root(2.0);
                leg(m, f, mat, x, y, h, t, sx / l, sy / l);
            }
        }
    }
}

/// A moulded edge round a table top or a shelf: the top itself, and the lip
/// and bead under it that give it thickness.
pub fn slab_top(m: &mut Model, mat: Mat, f: &Feel, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, t: f64) {
    m.cube(mat, x0, y0, z - t, x1, y1, z);
    if f.carved > 0.3 {
        let e = min(t * 0.9, 0.022);
        m.cube(mat, x0 + e, y0 + e, z - t - e, x1 - e, y1 - e, z - t);
        if f.carved > 0.6 {
            m.cube(mat, x0 + e * 2.0, y0 + e * 2.0, z - t - e * 2.4, x1 - e * 2.0, y1 - e * 2.0, z - t - e);
        }
    }
}

/// Cloth that hangs in folds.
pub fn drape(m: &mut Model, mat: Mat, a: V3, b: V3, h: f64, folds: usize, deep: f64) {
    let d = sub(b, a);
    let side = unit(p3(d.y, -d.x, 0.0));
    let n = folds * 6;
    let mut g = Vec::new();
    for k in 0..4 {
        let t = k as f64 / 3.0;
        let mut row = Vec::new();
        for i in 0..n + 1 {
            let s = i as f64 / n as f64;
            let w = sin(s * folds as f64 * TAU) * deep * (0.7 + 0.5 * (1.0 - t)) + deep * 0.4 * sin(s * 17.0 + t);
            let p = add(add(a, mul(d, s)), mul(side, w));
            row.push(p3(p.x, p.y, a.z + h * t));
        }
        g.push(row);
    }
    m.grid(mat, &g, false, 1);
}

// Pieces. Each stands with its back at y = 0 and looks along +y.

/// Blind tracery on a face in the x–z plane: a row of arches, as on a
/// cupboard door, a headboard or the back of a stall.
pub fn tracery(m: &mut Model, mat: Mat, x0: f64, x1: f64, y: f64, z0: f64, z1: f64, bays: usize, t: f64, top: Top) {
    if bays == 0 || z1 - z0 < 0.1 {
        return;
    }
    let step = (x1 - x0) / bays as f64;
    for i in 0..bays {
        let c = x0 + step * (i as f64 + 0.5);
        let w = max(0.04, step - t * 1.8);
        let spring = z1 - arch_rise(top, w);
        if spring < z0 + t {
            continue;
        }
        for s in [-1.0, 1.0] {
            m.cube(mat, c + s * w / 2.0 - t / 2.0, y, z0, c + s * w / 2.0 + t / 2.0, y + t * 1.2, spring);
        }
        let n = 6;
        for k in 0..n {
            let (a, b) = (k as f64 / n as f64 * 2.0 - 1.0, (k + 1) as f64 / n as f64 * 2.0 - 1.0);
            let p = p3(c + a * w / 2.0, y + t * 0.6, spring + arch_at(top, w, a));
            let q = p3(c + b * w / 2.0, y + t * 0.6, spring + arch_at(top, w, b));
            m.bar(mat, p, q, t * 1.2, t);
        }
        // A quatrefoil in the head of the arch.
        if w > 0.2 && arch_rise(top, w) > 0.1 {
            let r = w * 0.15;
            let zc = spring + arch_rise(top, w) * 0.5;
            for k in 0..4 {
                let a = k as f64 / 4.0 * TAU + PI / 4.0;
                m.cube(mat, c + r * cos(a) - r * 0.34, y, zc + r * sin(a) - r * 0.34, c + r * cos(a) + r * 0.34, y + t, zc + r * sin(a) + r * 0.34);
            }
        }
    }
}

/// A fielded panel in a frame, on a face in the x–z plane.
fn door_panel(m: &mut Model, mat: Mat, f: &Feel, x0: f64, x1: f64, y: f64, z0: f64, z1: f64, t: f64) {
    m.cube(mat, x0, y, z0, x1, y + t, z1);
    let e = min(min(x1 - x0, z1 - z0) * 0.14, 0.055);
    if e < 0.01 {
        return;
    }
    if f.carved > 0.25 {
        m.cube(mat, x0 + e, y + t, z0 + e, x1 - e, y + t * 1.6, z1 - e);
        m.cube(mat, x0 + e * 1.8, y + t * 1.6, z0 + e * 1.8, x1 - e * 1.8, y + t * 2.0, z1 - e * 1.8);
    } else {
        m.cube(mat, x0 + e, y - t * 0.5, z0 + e, x1 - e, y + t * 0.2, z1 - e);
    }
}

/// A handle on a front that faces +y: a bail on a plate, a knob, or a bar.
fn handle(m: &mut Model, f: &Feel, x: f64, y: f64, z: f64, wide: bool) {
    match f.leg {
        1 | 2 | 5 => {
            // A back plate and a swinging bail.
            m.cube(f.metal, x - 0.035, y, z - 0.03, x + 0.035, y + 0.006, z + 0.03);
            for k in 0..6 {
                let (a, b) = (PI + k as f64 / 6.0 * PI, PI + (k + 1) as f64 / 6.0 * PI);
                m.bar(
                    f.metal,
                    p3(x + 0.032 * cos(a), y + 0.016, z - 0.016 + 0.032 * sin(a)),
                    p3(x + 0.032 * cos(b), y + 0.016, z - 0.016 + 0.032 * sin(b)),
                    0.007,
                    0.007,
                );
            }
        }
        _ => {
            if wide {
                m.cube(f.metal, x - 0.07, y + 0.014, z - 0.008, x + 0.07, y + 0.026, z + 0.008);
                for s in [-0.062, 0.056] {
                    m.cube(f.metal, x + s, y, z - 0.006, x + s + 0.006, y + 0.016, z + 0.006);
                }
            } else {
                m.cube(f.metal, x - 0.006, y, z - 0.006, x + 0.006, y + 0.018, z + 0.006);
                m.lathe(f.metal, x, y + 0.026, &[(0.0, z - 0.02), (0.019, z - 0.012), (0.019, z + 0.012), (0.0, z + 0.02)], 8, 0.0, TAU, 1);
            }
        }
    }
}

/// A bed `w` wide. A great house gives it four posts, a tester and curtains.
pub fn bed(m: &mut Model, w: f64, f: &Feel, look: Look, rich: f64, head: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "bed");
    let l = 2.08;
    let wood = f.wood;
    let low = look == Look::Japanese;
    let base = if low { 0.1 } else { 0.26 };
    let post = (olden(look) || (classical(look) && rich > 0.55)) && w > 1.15 && head > 2.5;
    // The frame: rails, a boarded base and the legs.
    m.cube(wood, 0.0, 0.02, base - 0.14, w, l, base);
    if !low {
        stand(m, f, wood, w, l, base - 0.14, 0.085, 0.03);
    }
    // The head.
    let hh = if low { 0.0 } else if post { 1.5 } else { lerp(0.75, 1.25, f.plump) };
    if hh > 0.1 {
        match f.leg {
            4 | 3 | 7 | 6 => {
                // Upholstered, buttoned where it is plump.
                soft(m, f.seat, p3(-0.05, 0.0, base - 0.1), p3(w + 0.05, 0.14, base + hh), 0.05, 0.0);
                if f.plump > 0.6 {
                    let n = max(2.0, (w / 0.34).floor()) as usize;
                    for i in 0..n {
                        for k in 0..2 {
                            let x = w * (i as f64 + 0.5) / n as f64;
                            let z = base + hh * (0.35 + 0.3 * k as f64);
                            m.lathe(f.metal, x, 0.12, &[(0.014, z), (0.014, z + 0.01)], 6, 0.0, TAU, 2);
                        }
                    }
                }
            }
            _ => {
                // A boarded head with panels or tracery.
                m.cube(wood, 0.0, 0.0, 0.0, w, 0.07, base + hh);
                let bays = max(1.0, (w / 0.52).floor()) as usize;
                if olden(look) {
                    tracery(m, wood, 0.04, w - 0.04, 0.07, base + 0.1, base + hh - 0.08, bays, 0.028, if look == Look::Gothic { Top::Pointed } else { Top::Round });
                } else {
                    for i in 0..bays {
                        let (a, b) = (w * i as f64 / bays as f64 + 0.03, w * (i + 1) as f64 / bays as f64 - 0.03);
                        door_panel(m, wood, f, a, b, 0.04, base + 0.1, base + hh - 0.1, 0.03);
                    }
                }
                m.cube(wood, -0.02, -0.0, base + hh - 0.08, w + 0.02, 0.09, base + hh);
            }
        }
    }
    // The foot.
    if olden(look) || look == Look::Victorian || look == Look::Baroque {
        m.cube(wood, 0.0, l - 0.07, 0.0, w, l, base + 0.42);
        m.cube(wood, -0.02, l - 0.08, base + 0.38, w + 0.02, l + 0.01, base + 0.46);
    }
    if post {
        // Four posts, a tester, a valance and curtains at the head corners.
        let top = min(head - 0.2, 2.35);
        for (x, y) in [(0.055, 0.055), (w - 0.055, 0.055), (0.055, l - 0.055), (w - 0.055, l - 0.055)] {
            if f.carved > 0.5 {
                m.lathe(
                    wood,
                    x,
                    y,
                    &[(0.055, 0.0), (0.06, 0.1), (0.04, base + 0.5), (0.062, base + 0.62), (0.038, base + 0.75), (0.05, top - 0.3), (0.05, top)],
                    8,
                    PI / 8.0,
                    TAU + PI / 8.0,
                    1,
                );
            } else {
                m.cube(wood, x - 0.05, y - 0.05, 0.0, x + 0.05, y + 0.05, top);
            }
        }
        m.el(Kind::Furniture, "tester");
        m.cube(wood, -0.02, -0.02, top, w + 0.02, l + 0.02, top + 0.09);
        m.cube(f.cloth, 0.0, 0.0, top - 0.02, w, l, top);
        // The valance, pleated.
        for (a, b) in [(p3(0.0, -0.01, top - 0.24), p3(w, -0.01, top - 0.24)), (p3(w, l + 0.01, top - 0.24), p3(0.0, l + 0.01, top - 0.24))] {
            drape(m, f.cloth, a, b, 0.24, max(3.0, w / 0.4) as usize, 0.022);
        }
        for (a, b) in [(p3(-0.01, l, top - 0.24), p3(-0.01, 0.0, top - 0.24)), (p3(w + 0.01, 0.0, top - 0.24), p3(w + 0.01, l, top - 0.24))] {
            drape(m, f.cloth, a, b, 0.24, 5, 0.022);
        }
        m.el(Kind::Furniture, "bed curtains");
        for x in [0.02, w - 0.02] {
            drape(m, f.cloth, p3(x, 0.05, base * 0.2), p3(x, 0.62, base * 0.2), top - 0.3, 4, 0.04);
            drape(m, f.cloth, p3(x, l - 0.6, base * 0.2), p3(x, l - 0.06, base * 0.2), top - 0.3, 4, 0.04);
        }
        m.el(Kind::Furniture, "bed");
    }
    // Mattress, bedding and pillows.
    let mat_top = base + 0.24;
    soft(m, Mat::Linen, p3(0.03, 0.1, base), p3(w - 0.03, l - 0.04, mat_top), 0.07, 0.02);
    let n = if w > 1.25 { 2 } else { 1 };
    for i in 0..n {
        let u = w * (i as f64 + 0.5) / n as f64;
        soft(m, Mat::Linen, p3(u - 0.32, 0.17, mat_top - 0.02), p3(u + 0.32, 0.57, mat_top + 0.12), 0.07, 0.05);
        if f.plump > 0.5 {
            soft(m, Mat::Linen, p3(u - 0.3, 0.2, mat_top + 0.1), p3(u + 0.3, 0.58, mat_top + 0.2), 0.07, 0.04);
        }
        if f.plump > 0.45 && n == 2 {
            soft(m, f.cloth, p3(u - 0.24, 0.44, mat_top + 0.02), p3(u + 0.24, 0.68, mat_top + 0.26), 0.07, 0.03);
        }
    }
    // The cover, with a soft surface and a turned-down edge.
    let cover = [Mat::Linen, f.cloth, Mat::Fabric][rng.below(3)];
    let k = rng.range(0.0, 50.0);
    let mut g = Vec::new();
    for j in 0..15 {
        let v = lerp(0.74, l - 0.02, j as f64 / 14.0);
        let mut row = Vec::new();
        for i in 0..15 {
            let t = i as f64 / 14.0;
            let (x, z) = if t < 0.15 {
                (-0.035, lerp(mat_top - 0.3, mat_top, t / 0.15))
            } else if t > 0.85 {
                (w + 0.035, lerp(mat_top, mat_top - 0.3, (t - 0.85) / 0.15))
            } else {
                (lerp(-0.02, w + 0.02, (t - 0.15) / 0.7), mat_top + 0.055)
            };
            let fz = noise(x * 5.0 + k, v * 3.0, 3) * 0.045 + noise(x * 11.0, v * 9.0 + k, 5) * 0.015;
            row.push(p3(x, v, z + fz - if j == 14 { 0.12 } else { 0.0 }));
        }
        g.push(row);
    }
    m.grid(cover, &g, false, 1);
    soft(m, if cover == Mat::Linen { f.cloth } else { Mat::Linen }, p3(-0.03, 0.68, mat_top - 0.02), p3(w + 0.03, 0.95, mat_top + 0.12), 0.05, 0.0);
    // A throw folded across the foot.
    if w > 1.2 {
        soft(m, if f.plump > 0.6 { f.seat } else { Mat::Rug }, p3(-0.05, l - 0.68, mat_top - 0.02), p3(w + 0.05, l - 0.2, mat_top + 0.1), 0.03, 0.0);
    }
}

fn lamp(m: &mut Model, x: f64, y: f64, z: f64, tall: bool) {
    let h = if tall { 1.45 } else { 0.3 };
    m.el(Kind::Furniture, "lamp");
    m.lathe(Mat::DarkMetal, x, y, &[(0.0, z), (0.1, z), (0.1, z + 0.02), (0.014, z + 0.03), (0.014, z + h)], 14, 0.0, TAU, 2);
    m.lathe(Mat::Lamp, x, y, &[(0.13, z + h), (0.1, z + h + 0.2)], 18, 0.0, TAU, 1);
}

/// A lamp in the manner of its look: a shade on a turned stem, a globe, a
/// cone on a tripod, or a bare bulb on a flex.
pub fn table_lamp(m: &mut Model, f: &Feel, look: Look, x: f64, y: f64, z: f64, h: f64) {
    m.el(Kind::Furniture, "lamp");
    match look {
        Look::Industrial | Look::HighTech => {
            m.lathe(f.metal, x, y, &[(0.0, z), (0.09, z + 0.004), (0.09, z + 0.018), (0.012, z + 0.03), (0.012, z + h * 0.5)], 10, 0.0, TAU, 2);
            m.bar(f.metal, p3(x, y, z + h * 0.5), p3(x + h * 0.26, y + h * 0.1, z + h * 0.92), 0.018, 0.018);
            m.lathe(Mat::Lamp, x + h * 0.26, y + h * 0.1, &[(0.02, z + h), (0.115, z + h * 0.84)], 12, 0.0, TAU, 1);
        }
        Look::Minimal | Look::Modern => {
            m.lathe(f.metal, x, y, &[(0.0, z), (0.065, z + 0.006), (0.02, z + 0.02), (0.02, z + h * 0.62)], 12, 0.0, TAU, 2);
            m.lathe(Mat::Lamp, x, y, &[(0.0, z + h), (h * 0.3, z + h * 0.76), (h * 0.3, z + h * 0.6), (0.0, z + h * 0.58)], 16, 0.0, TAU, 1);
        }
        Look::Japanese | Look::Chinese => {
            m.lathe(f.dark, x, y, &[(0.0, z), (0.07, z + 0.01), (0.015, z + 0.03), (0.015, z + h * 0.3)], 8, 0.0, TAU, 2);
            m.lathe(Mat::Lamp, x, y, &[(0.07, z + h * 0.3), (h * 0.3, z + h * 0.45), (h * 0.3, z + h * 0.8), (0.08, z + h)], 14, 0.0, TAU, 1);
        }
        _ => {
            // A turned stem with a pleated shade.
            m.lathe(
                f.metal,
                x,
                y,
                &[(0.0, z), (0.085, z + 0.006), (0.075, z + 0.03), (0.03, z + 0.07), (0.045, z + h * 0.3), (0.022, z + h * 0.44), (0.03, z + h * 0.6), (0.018, z + h * 0.66)],
                12,
                0.0,
                TAU,
                1,
            );
            let n = 16;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for (rr, zz) in [(h * 0.26, z + h * 0.66), (h * 0.36, z + h)] {
                let mut row = Vec::new();
                for i in 0..n + 1 {
                    let a = i as f64 / n as f64 * TAU;
                    let w = 1.0 + 0.04 * sin(a * n as f64 / 2.0);
                    row.push(p3(x + rr * w * cos(a), y + rr * w * sin(a), zz));
                }
                g.push(row);
            }
            m.grid(Mat::Lamp, &g, true, 2);
        }
    }
}

pub fn nightstand(m: &mut Model, f: &Feel, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "bedside table");
    let wood = f.wood;
    let (w, d) = (0.46, 0.4);
    let legs_h = if f.leg == 4 { 0.1 } else { 0.2 };
    m.cube(wood, 0.0, 0.0, legs_h, w, d, 0.56);
    stand(m, f, wood, w, d, legs_h, 0.05, 0.02);
    for (a, b) in [(legs_h + 0.03, legs_h + 0.15), (legs_h + 0.19, legs_h + 0.33)] {
        m.cube(wood, 0.025, d, a, w - 0.025, d + 0.016, b);
        handle(m, f, w / 2.0, d + 0.016, (a + b) / 2.0, false);
    }
    slab_top(m, wood, f, -0.015, -0.015, w + 0.015, d + 0.015, 0.58, 0.022);
    table_lamp(m, f, look, w * 0.5, d * 0.45, 0.58, 0.38);
    if rng.chance(0.5) {
        decor::books(m, 0.06, 0.2, 0.02, 0.58, 0.07, rng);
    } else {
        m.el(Kind::Furniture, "water glass");
        m.lathe(Mat::Glass, w - 0.11, 0.1, &[(0.034, 0.582), (0.038, 0.69)], 10, 0.0, TAU, 1);
    }
}

/// A cupboard for clothes: a plinth, doors with panels or tracery, and a
/// cornice. Modern looks get flush sliding fronts.
pub fn wardrobe(m: &mut Model, w: f64, h: f64, f: &Feel, look: Look) {
    m.el(Kind::Furniture, "wardrobe");
    let mat = if modernish(look) { f.accent } else { f.wood };
    let plinth = if modernish(look) { 0.04 } else { 0.1 };
    m.cube(f.dark, 0.03, 0.02, 0.0, w - 0.03, 0.55, plinth);
    m.cube(mat, 0.0, 0.0, plinth, w, 0.58, h - 0.07);
    let n = max(1.0, ceil(w / 0.62)) as usize;
    for i in 0..n {
        let (a, b) = (w * i as f64 / n as f64 + 0.006, w * (i + 1) as f64 / n as f64 - 0.006);
        if modernish(look) {
            m.cube(mat, a, 0.58, plinth + 0.01, b, 0.602, h - 0.08);
            let x = if i % 2 == 0 { b - 0.06 } else { a + 0.04 };
            m.cube(f.metal, x, 0.602, h * 0.4, x + 0.014, 0.622, h * 0.58);
        } else {
            door_panel(m, mat, f, a, b, 0.58, plinth + 0.02, h - 0.1, 0.028);
            if olden(look) {
                tracery(m, mat, a + 0.05, b - 0.05, 0.615, h * 0.5, h - 0.16, 1, 0.022, if look == Look::Gothic { Top::Pointed } else { Top::Round });
            }
            handle(m, f, if i % 2 == 0 { b - 0.06 } else { a + 0.06 }, 0.62, h * 0.5, false);
        }
    }
    // A cornice over the top.
    if modernish(look) {
        m.cube(mat, 0.0, 0.0, h - 0.07, w, 0.6, h);
    } else {
        m.cube(f.wood, -0.02, -0.02, h - 0.07, w + 0.02, 0.62, h - 0.03);
        m.cube(f.wood, -0.045, -0.045, h - 0.03, w + 0.045, 0.645, h);
        if f.carved > 0.5 {
            // A broken pediment over the middle.
            let c = w / 2.0;
            for s in [-1.0, 1.0] {
                m.bar(f.wood, p3(c + s * w * 0.3, 0.3, h), p3(c + s * 0.09, 0.3, h + w * 0.1), 0.6, 0.05);
            }
            m.lathe(f.metal, c, 0.3, &[(0.0, h + w * 0.1), (0.045, h + w * 0.12), (0.0, h + w * 0.18)], 8, 0.0, TAU, 1);
        }
    }
}

/// A chair. `kind` picks the design: 0 side chair, 1 ladder-back,
/// 2 carver with arms, 3 moulded shell, 4 spindle back, 5 X-frame,
/// 6 bentwood, 7 a plain stool.
pub fn chair(m: &mut Model, f: &Feel, kind: u8) {
    let wood = f.wood;
    let (w, d) = (0.46, 0.47);
    let seat = 0.44;
    let back = 0.92;
    match kind {
        3 => {
            // A moulded shell on splayed legs.
            let mut g: Vec<Vec<V3>> = Vec::new();
            for j in 0..7 {
                let t = j as f64 / 6.0;
                let z = seat + (back - seat) * smooth(t) * 1.0;
                let lean = 0.1 * t * t;
                let mut row = Vec::new();
                for i in 0..9 {
                    let u = i as f64 / 8.0;
                    let cup = 0.045 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0));
                    let narrow = 1.0 - 0.12 * t;
                    row.push(p3(w / 2.0 + (u - 0.5) * w * narrow, 0.06 - lean, z + cup * if t < 0.1 { 0.0 } else { 1.0 }));
                }
                g.push(row);
            }
            // The pan of the seat.
            let mut pan: Vec<Vec<V3>> = Vec::new();
            for j in 0..6 {
                let v = lerp(0.06, d, j as f64 / 5.0);
                let mut row = Vec::new();
                for i in 0..9 {
                    let u = i as f64 / 8.0;
                    let dip = 0.03 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)) + 0.02 * (1.0 - (2.0 * (j as f64 / 5.0) - 1.0) * (2.0 * (j as f64 / 5.0) - 1.0));
                    row.push(p3(w / 2.0 + (u - 0.5) * w, v, seat - dip));
                }
                pan.push(row);
            }
            m.grid(f.seat, &pan, false, 1);
            m.grid(f.seat, &g, false, 1);
            for (x, y, sx, sy) in [(0.08, 0.1, -1.0, -1.0), (w - 0.08, 0.1, 1.0, -1.0), (0.08, d - 0.08, -1.0, 1.0), (w - 0.08, d - 0.08, 1.0, 1.0)] {
                leg(m, f, f.metal, x, y, seat - 0.03, 0.04, sx * 0.7, sy * 0.7);
            }
        }
        5 => {
            // An X-frame chair with a slung seat and a carved back.
            for s in [0.0, w - 0.05] {
                for k in [-1.0, 1.0] {
                    m.bar(wood, p3(s + 0.025, d / 2.0 - k * 0.2, 0.0), p3(s + 0.025, d / 2.0 + k * 0.2, seat), 0.05, 0.05);
                }
            }
            m.cube(wood, 0.0, 0.0, seat - 0.05, w, d, seat);
            soft(m, f.seat, p3(0.01, 0.01, seat), p3(w - 0.01, d - 0.01, seat + 0.07), 0.025, 0.015);
            for x in [0.02, w - 0.07] {
                m.cube(wood, x, 0.02, seat, x + 0.05, 0.08, back + 0.1);
            }
            m.cube(wood, 0.0, 0.01, back, w, 0.09, back + 0.12);
            soft(m, f.seat, p3(0.05, 0.03, seat + 0.2), p3(w - 0.05, 0.075, back - 0.02), 0.02, 0.0);
        }
        6 => {
            // Bentwood: a round seat and a hoop that rises from it.
            m.lathe(wood, w / 2.0, d / 2.0, &[(0.0, seat - 0.035), (w * 0.49, seat - 0.035), (w * 0.49, seat), (0.0, seat)], 16, 0.0, TAU, 2);
            let n = 16;
            let at = |t: f64| -> V3 {
                // t runs from one side of the seat, up over the back, down.
                let a = t * PI;
                let lift = smooth(min(t, 1.0 - t) / 0.3);
                p3(w / 2.0 + w * 0.46 * cos(a), d * 0.16 - 0.07 * sin(a), lerp(seat, back, lift))
            };
            for k in 0..n {
                m.bar(wood, at(k as f64 / n as f64), at((k + 1) as f64 / n as f64), 0.028, 0.028);
            }
            // Two inner hoops.
            for s in [0.46, 0.72] {
                let inner = |t: f64| -> V3 {
                    let a = t * PI;
                    let lift = smooth(min(t, 1.0 - t) / 0.3);
                    p3(w / 2.0 + w * 0.46 * s * cos(a), d * 0.16 - 0.07 * s * sin(a), lerp(seat + 0.1, lerp(seat, back, 0.78), lift))
                };
                for k in 0..n {
                    m.bar(wood, inner(k as f64 / n as f64), inner((k + 1) as f64 / n as f64), 0.02, 0.02);
                }
            }
            for (x, y, sx, sy) in [(0.07, 0.07, -1.0, -1.0), (w - 0.07, 0.07, 1.0, -1.0), (0.07, d - 0.07, -1.0, 1.0), (w - 0.07, d - 0.07, 1.0, 1.0)] {
                leg(m, f, wood, x, y, seat - 0.035, 0.035, sx * 0.7, sy * 0.7);
            }
        }
        7 => {
            m.cube(wood, 0.02, 0.02, seat - 0.05, w - 0.02, d - 0.02, seat);
            stand(m, f, wood, w, d, seat - 0.05, 0.042, 0.03);
            for z in [seat * 0.35] {
                m.cube(wood, 0.04, 0.05, z, w - 0.04, 0.08, z + 0.03);
                m.cube(wood, 0.04, d - 0.08, z, w - 0.04, d - 0.05, z + 0.03);
            }
        }
        _ => {
            // A frame chair: seat rails, legs, two stiles and a back.
            m.cube(wood, 0.02, 0.02, seat - 0.055, w - 0.02, d - 0.02, seat - 0.015);
            stand(m, f, wood, w, d, seat - 0.055, 0.042, 0.025);
            let tall = if kind == 2 { back + 0.06 } else { back };
            for x in [0.025, w - 0.067] {
                if f.carved > 0.4 {
                    m.lathe(wood, x + 0.021, 0.045, &[(0.021, seat - 0.02), (0.027, seat + 0.06), (0.018, seat + 0.14), (0.024, tall - 0.12), (0.021, tall)], 8, 0.0, TAU, 1);
                } else {
                    m.cube(wood, x, 0.02, seat - 0.02, x + 0.042, 0.062, tall);
                }
            }
            match kind {
                1 => {
                    // Ladder back: three shaped rails.
                    for k in 0..3 {
                        let z = lerp(seat + 0.14, tall - 0.06, k as f64 / 2.0);
                        m.cube(wood, 0.04, 0.026, z, w - 0.04, 0.056, z + 0.062);
                    }
                }
                4 => {
                    // Spindles between the seat and a bowed top rail.
                    let n = 6;
                    for i in 0..n {
                        let x = lerp(0.07, w - 0.07, i as f64 / (n - 1) as f64);
                        m.lathe(wood, x, 0.042, &[(0.014, seat), (0.018, seat + 0.2), (0.012, tall - 0.08)], 6, 0.0, TAU, 1);
                    }
                    m.cube(wood, 0.01, 0.018, tall - 0.08, w - 0.01, 0.066, tall);
                }
                _ => {
                    if f.plump > 0.5 {
                        soft(m, f.seat, p3(0.03, 0.028, seat + 0.1), p3(w - 0.03, 0.07, tall - 0.04), 0.025, 0.01);
                    } else if f.carved > 0.3 {
                        // A splat with a pierced pattern.
                        m.cube(wood, w * 0.5 - 0.075, 0.03, seat + 0.1, w * 0.5 + 0.075, 0.056, tall - 0.08);
                        m.cube(wood, 0.04, 0.03, tall - 0.1, w - 0.04, 0.062, tall);
                        for k in 0..2 {
                            let z = lerp(seat + 0.2, tall - 0.2, k as f64);
                            m.lathe(wood, w * 0.5, z, &[(0.04, 0.028), (0.04, 0.058)], 8, 0.0, TAU, 2);
                        }
                    } else {
                        m.cube(wood, 0.02, 0.026, tall - 0.14, w - 0.02, 0.058, tall);
                    }
                }
            }
            // The seat: a cushion, a woven pad or bare board.
            if f.plump > 0.35 {
                soft(m, f.seat, p3(0.02, 0.02, seat - 0.02), p3(w - 0.02, d - 0.02, seat + 0.045), 0.025, 0.014);
            } else {
                m.cube(f.seat, 0.03, 0.03, seat - 0.018, w - 0.03, d - 0.03, seat + 0.006);
            }
            if kind == 2 {
                // Arms on turned supports.
                for x in [0.03, w - 0.06] {
                    m.cube(wood, x, 0.07, seat + 0.24, x + 0.03, d - 0.04, seat + 0.27);
                    m.lathe(wood, x + 0.015, d - 0.08, &[(0.02, seat - 0.02), (0.026, seat + 0.1), (0.018, seat + 0.24)], 6, 0.0, TAU, 1);
                }
            }
        }
    }
}

/// Which chairs a look sits on.
pub fn chair_kind(look: Look, rng: &mut Rng) -> u8 {
    let list: [u8; 4] = match look {
        Look::Modern | Look::Minimal | Look::HighTech => [3, 3, 0, 3],
        Look::MidCentury => [3, 4, 3, 6],
        Look::Nordic => [4, 1, 0, 4],
        Look::Industrial => [0, 6, 7, 0],
        Look::Gothic => [5, 1, 2, 5],
        Look::Medieval => [1, 7, 5, 2],
        Look::Renaissance => [5, 2, 0, 5],
        Look::Baroque | Look::Victorian => [2, 0, 0, 2],
        Look::Japanese => [7, 7, 0, 7],
        _ => [0, 0, 2, 1],
    };
    list[rng.below(4)]
}

fn plate(m: &mut Model, x: f64, y: f64, z: f64) {
    m.lathe(Mat::Ceramic, x, y, &[(0.0, z + 0.006), (0.08, z + 0.006), (0.13, z + 0.022), (0.128, z + 0.026)], 18, 0.0, TAU, 1);
}

/// Knife, fork and spoon beside a plate.
fn cutlery(m: &mut Model, x: f64, y: f64, z: f64) {
    for (o, l) in [(-0.17, 0.2), (0.17, 0.21)] {
        m.cube(Mat::Chrome, x + o - 0.007, y - l / 2.0, z + 0.002, x + o + 0.007, y + l / 2.0, z + 0.006);
        m.cube(Mat::Chrome, x + o - 0.014, y + l / 2.0 - 0.06, z + 0.002, x + o + 0.014, y + l / 2.0, z + 0.008);
    }
}

/// A dining table `w` by `d` with chairs round it, and a place laid at each.
pub fn dining(m: &mut Model, w: f64, d: f64, f: &Feel, look: Look, laid: bool, rng: &mut Rng) {
    m.el(Kind::Furniture, "table");
    let wood = if look == Look::Minimal || look == Look::HighTech { f.stone } else { f.wood };
    let top = if olden(look) { 0.78 } else { 0.75 };
    let thick = if olden(look) { 0.06 } else if f.carved > 0.3 { 0.045 } else { 0.03 };
    slab_top(m, wood, f, 0.0, 0.0, w, d, top, thick);
    let seats = max(1.0, (w / 0.63).floor()) as usize;
    if olden(look) {
        // A refectory table on trestles, with benches along it.
        for x in [w * 0.18, w * 0.82] {
            m.cube(f.wood, x - 0.07, d * 0.4, 0.0, x + 0.07, d * 0.6, top - thick);
            m.cube(f.wood, x - 0.12, 0.08, 0.0, x + 0.12, d - 0.08, 0.1);
            m.cube(f.wood, x - 0.1, 0.11, top - thick - 0.09, x + 0.1, d - 0.11, top - thick);
        }
        m.cube(f.wood, w * 0.18, d / 2.0 - 0.035, 0.3, w * 0.82, d / 2.0 + 0.035, 0.42);
        for y in [-0.46, d + 0.12] {
            m.el(Kind::Furniture, "bench");
            m.cube(f.wood, 0.08, y, 0.43, w - 0.08, y + 0.34, 0.48);
            for x in [0.26, w - 0.36] {
                m.cube(f.wood, x, y + 0.04, 0.0, x + 0.07, y + 0.3, 0.43);
                m.cube(f.wood, x - 0.05, y + 0.02, 0.0, x + 0.12, y + 0.32, 0.05);
            }
            m.cube(f.wood, 0.3, y + 0.14, 0.12, w - 0.3, y + 0.2, 0.17);
        }
    } else if f.leg == 4 && w < 1.7 {
        // A pedestal: a column on a spreading foot.
        let c = (w / 2.0, d / 2.0);
        m.lathe(wood, c.0, c.1, &[(min(w, d) * 0.3, 0.0), (min(w, d) * 0.3, 0.03), (0.09, 0.14), (0.085, top - thick - 0.1), (min(w, d) * 0.22, top - thick)], 16, 0.0, TAU, 1);
    } else {
        stand(m, f, wood, w, d, top - thick, 0.075, 0.035);
        if f.leg != 5 && f.leg != 3 && f.leg != 7 {
            // An apron under the top.
            for (a, b, c, e) in [(0.1, 0.0, w - 0.1, 0.035), (0.1, d - 0.035, w - 0.1, d), (0.0, 0.1, 0.035, d - 0.1), (w - 0.035, 0.1, w, d - 0.1)] {
                m.cube(wood, a, b, top - thick - 0.075, c, e, top - thick);
            }
        }
    }
    if !olden(look) {
        m.el(Kind::Furniture, "chairs");
        let kind = chair_kind(look, rng);
        for i in 0..seats {
            let u = w * (i as f64 + 0.5) / seats as f64;
            let g = m.seat(u - 0.23, -0.36, 0.0, 0);
            chair(m, f, kind);
            m.frame = g;
            let g = m.seat(u + 0.23, d + 0.36, 0.0, 2);
            chair(m, f, kind);
            m.frame = g;
        }
        // Carvers at the ends of a long table.
        if w > 1.9 && d > 0.85 {
            for (x, q) in [(-0.36, 1u8), (w + 0.36, 3)] {
                let g = m.seat(x, d / 2.0 + if q == 1 { -0.23 } else { 0.23 }, 0.0, q);
                chair(m, f, if kind == 3 { 3 } else { 2 });
                m.frame = g;
            }
        }
    }
    if laid {
        m.el(Kind::Furniture, "tableware");
        let old = m.tint;
        if f.carved > 0.25 && !olden(look) {
            // A cloth and a runner.
            m.tint = 30;
            m.cube(Mat::Linen, -0.07, -0.07, top, w + 0.07, d + 0.07, top + 0.004);
            m.tint = old;
        }
        for i in 0..seats {
            let u = w * (i as f64 + 0.5) / seats as f64;
            for y in [0.22, d - 0.22] {
                if olden(look) {
                    m.lathe(Mat::ClayTile, u, y, &[(0.0, top + 0.004), (0.085, top + 0.008), (0.1, top + 0.03)], 12, 0.0, TAU, 1);
                    m.lathe(Mat::Timber, u + 0.19, y, &[(0.0, top + 0.004), (0.07, top + 0.008), (0.1, top + 0.05)], 10, 0.0, TAU, 1);
                } else {
                    plate(m, u, y, top + 0.004);
                    cutlery(m, u, y, top + 0.004);
                    m.lathe(Mat::Glass, u + 0.17, y - 0.09, &[(0.028, top + 0.006), (0.032, top + 0.04), (0.014, top + 0.07), (0.04, top + 0.1), (0.036, top + 0.17)], 10, 0.0, TAU, 1);
                }
            }
        }
        // The middle of the table.
        if olden(look) {
            for k in 0..2 {
                let x = lerp(w * 0.3, w * 0.7, k as f64);
                decor::candle(m, x, d / 2.0, top + 0.004, 0.22, Mat::Linen);
            }
            decor::food(m, w / 2.0, d / 2.0, top + 0.004, rng);
        } else if f.carved > 0.4 {
            decor::candelabra(m, w / 2.0, d / 2.0, top + 0.004, 4, f.metal);
        } else {
            m.lathe(Mat::Ceramic, w / 2.0, d / 2.0, &[(0.0, top + 0.004), (0.06, top + 0.008), (0.09, top + 0.09), (0.045, top + 0.2), (0.055, top + 0.24)], 18, 0.0, TAU, 1);
            sprig(m, w / 2.0, d / 2.0, top + 0.22, 0.3);
        }
        m.tint = old;
    }
}

/// A handful of leaves on stems.
pub fn sprig(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    for i in 0..26 {
        let a = i as f64 * 2.4;
        let t = (i as f64 + 1.0) / 26.0;
        let out = h * (0.2 + 0.5 * t);
        let top = p3(x + out * cos(a), y + out * sin(a), z + h * (1.15 - 0.6 * t));
        let foot = p3(x + 0.01 * cos(a), y + 0.01 * sin(a), z);
        let side = mul(p3(-sin(a), cos(a), 0.0), h * 0.09);
        let mid = add(mul(add(top, foot), 0.5), p3(0.0, 0.0, h * 0.12));
        m.tri(Mat::Leaf, foot, add(mid, side), top);
        m.tri(Mat::Leaf, foot, top, sub(mid, side));
    }
}

/// A plant in a pot: a tree, a palm, a fern or a trimmed ball.
pub fn plant(m: &mut Model, f: &Feel, x: f64, y: f64, z: f64, h: f64, kind: u8) {
    m.el(Kind::Furniture, "plant");
    let pot = if f.carved > 0.4 { f.stone } else { Mat::Ceramic };
    let pr = limit(h * 0.2, 0.12, 0.3);
    m.lathe(
        pot,
        x,
        y,
        &[(pr * 0.65, z), (pr * 0.7, z + pr * 0.1), (pr, z + pr * 1.4), (pr * 1.08, z + pr * 1.6), (pr * 1.0, z + pr * 1.68), (0.0, z + pr * 1.5)],
        18,
        0.0,
        TAU,
        2,
    );
    let foot = z + pr * 1.55;
    match kind % 4 {
        0 => {
            // A small tree: a stem and three tiers of leaves.
            m.lathe(Mat::DarkTimber, x, y, &[(h * 0.02, foot), (h * 0.016, foot + h * 0.5)], 6, 0.0, TAU, 1);
            for k in 0..3 {
                sprig(m, x, y, foot + h * (0.3 + 0.22 * k as f64), h * 0.3);
            }
        }
        1 => {
            // A palm: long leaves that arch out from one crown.
            m.lathe(Mat::DarkTimber, x, y, &[(h * 0.03, foot), (h * 0.022, foot + h * 0.45)], 6, 0.0, TAU, 1);
            for i in 0..9 {
                let a = i as f64 * 0.7;
                let out = h * rng_free(i) * 0.5;
                let tip = p3(x + out * cos(a), y + out * sin(a), foot + h * (0.75 - 0.3 * rng_free(i)));
                let base = p3(x, y, foot + h * 0.45);
                let mid = add(mul(add(tip, base), 0.5), p3(0.0, 0.0, h * 0.18));
                let side = mul(p3(-sin(a), cos(a), 0.0), h * 0.06);
                m.tri(Mat::Leaf, base, add(mid, side), tip);
                m.tri(Mat::Leaf, base, tip, sub(mid, side));
                m.tri(Mat::Leaf, add(mid, side), p3(mid.x, mid.y, mid.z + h * 0.05), tip);
            }
        }
        2 => {
            // A fern: many short fronds from the pot.
            for k in 0..3 {
                sprig(m, x, y, foot + h * 0.08 * k as f64, h * 0.34);
            }
        }
        _ => {
            // A ball of box on a clear stem.
            m.lathe(Mat::DarkTimber, x, y, &[(h * 0.022, foot), (h * 0.018, foot + h * 0.4)], 6, 0.0, TAU, 1);
            m.dome(Mat::Leaf, x, y, foot + h * 0.38, h * 0.26, 0.0, 12);
            m.lathe(Mat::Leaf, x, y, &[(h * 0.26, foot + h * 0.38), (h * 0.2, foot + h * 0.2), (0.0, foot + h * 0.16)], 12, 0.0, TAU, 1);
        }
    }
}

/// A fixed number in [0, 1) for a thing that has no stream of its own.
fn rng_free(i: usize) -> f64 {
    noise(i as f64 * 1.7 + 0.3, i as f64 * 0.9, 23)
}

/// A sofa `w` wide: a frame, a deep seat, back cushions and arms.
pub fn sofa(m: &mut Model, w: f64, f: &Feel, look: Look) {
    m.el(Kind::Furniture, "sofa");
    let mat = f.seat;
    let d = lerp(0.86, 1.0, f.plump);
    let arm = lerp(0.56, 0.68, f.plump);
    let seat = lerp(0.38, 0.44, f.plump);
    let back = lerp(0.74, 0.9, f.plump);
    let foot = if f.leg == 4 { 0.07 } else { 0.14 };
    stand(m, f, f.dark, w, d, foot, 0.06, 0.05);
    // The frame and the deck.
    soft(m, mat, p3(0.0, 0.02, foot - 0.03), p3(w, d, seat - 0.08), 0.04, 0.0);
    soft(m, mat, p3(0.0, 0.0, foot), p3(w, 0.22, back), 0.07, 0.0);
    let aw = lerp(0.17, 0.26, f.plump);
    for x in [0.0, w - aw] {
        if f.carved > 0.5 {
            // A scrolled arm: the roll is a quarter turn of upholstery.
            soft(m, mat, p3(x, 0.02, foot), p3(x + aw, d, arm - aw * 0.42), 0.06, 0.0);
            let r = aw * 0.44;
            let mut g: Vec<Vec<V3>> = Vec::new();
            for k in 0..7 {
                let a = PI - k as f64 / 6.0 * PI * 0.8;
                let mut row = Vec::new();
                for j in 0..5 {
                    let v = lerp(0.02, d, j as f64 / 4.0);
                    row.push(p3(x + aw / 2.0 + r * cos(a), v, arm - aw * 0.42 + r * sin(a) + r));
                }
                g.push(row);
            }
            m.grid(mat, &g, false, 1);
        } else {
            soft(m, mat, p3(x, 0.02, foot), p3(x + aw, d, arm), 0.07, 0.0);
        }
    }
    // Seat and back cushions, one per place.
    let n = max(1.0, ((w - 2.0 * aw) / 0.78).floor()) as usize;
    let s = (w - 2.0 * aw) / n as f64;
    for i in 0..n {
        let x = aw + s * i as f64;
        soft(m, mat, p3(x + 0.008, 0.2, seat - 0.1), p3(x + s - 0.008, d + 0.04, seat), 0.06, 0.03);
        soft(m, mat, p3(x + 0.016, 0.17, seat - 0.02), p3(x + s - 0.016, 0.38, back - 0.03), 0.08, 0.0);
    }
    // Scatter cushions at the ends.
    soft(m, Mat::Linen, p3(aw + 0.04, 0.3, seat + 0.02), p3(aw + 0.46, 0.46, seat + 0.44), 0.07, 0.0);
    if w > 1.6 {
        soft(m, f.cloth, p3(w - aw - 0.46, 0.3, seat + 0.02), p3(w - aw - 0.04, 0.46, seat + 0.44), 0.07, 0.0);
    }
    if look == Look::Villa || look == Look::Nordic {
        // A throw over one arm.
        decor::cloth_over(m, Mat::Linen, p3(aw * 0.5, 0.2, arm + 0.02), p3(aw * 0.5, d - 0.1, arm + 0.02), 0.5, 4);
    }
}

pub fn armchair(m: &mut Model, f: &Feel, wing: bool) {
    m.el(Kind::Furniture, "armchair");
    let mat = f.seat;
    let (w, d) = (0.84, 0.86);
    let foot = if f.leg == 4 { 0.08 } else { 0.16 };
    stand(m, f, f.dark, w, d, foot, 0.05, 0.05);
    let back = if wing { 1.14 } else { lerp(0.8, 0.96, f.plump) };
    soft(m, mat, p3(0.0, 0.0, foot - 0.02), p3(w, 0.2, back), 0.08, 0.0);
    for x in [0.0, w - 0.17] {
        soft(m, mat, p3(x, 0.05, foot - 0.02), p3(x + 0.17, d, lerp(0.56, 0.66, f.plump)), 0.06, 0.0);
        if wing {
            soft(m, mat, p3(x, 0.05, back - 0.42), p3(x + 0.15, 0.34, back - 0.02), 0.06, 0.0);
        }
    }
    soft(m, mat, p3(0.15, 0.17, foot + 0.18), p3(w - 0.15, d + 0.02, foot + 0.3), 0.07, 0.035);
    soft(m, mat, p3(0.17, 0.16, foot + 0.26), p3(w - 0.17, 0.36, back - 0.1), 0.07, 0.0);
    if f.carved > 0.4 {
        // Show the frame at the top of the back.
        m.cube(f.wood, 0.02, 0.0, back - 0.02, w - 0.02, 0.19, back + 0.05);
    }
}

/// A low stool or footstool.
pub fn ottoman(m: &mut Model, f: &Feel, w: f64, d: f64) {
    m.el(Kind::Furniture, "footstool");
    stand(m, f, f.dark, w, d, 0.12, 0.045, 0.04);
    soft(m, f.seat, p3(0.0, 0.0, 0.1), p3(w, d, 0.42), 0.05, 0.03);
    if f.plump > 0.6 {
        for i in 0..2 {
            for j in 0..2 {
                m.lathe(f.metal, w * (0.3 + 0.4 * i as f64), d * (0.3 + 0.4 * j as f64), &[(0.014, 0.4), (0.014, 0.41)], 6, 0.0, TAU, 2);
            }
        }
    }
}

/// A chaise: a long seat with one raised end.
pub fn chaise(m: &mut Model, f: &Feel) {
    m.el(Kind::Furniture, "chaise");
    let (w, l) = (0.72, 1.72);
    stand(m, f, f.dark, w, l, 0.16, 0.05, 0.05);
    soft(m, f.seat, p3(0.0, 0.0, 0.14), p3(w, l, 0.46), 0.06, 0.03);
    soft(m, f.seat, p3(0.0, 0.0, 0.14), p3(w, 0.2, 0.84), 0.08, 0.0);
    soft(m, f.seat, p3(0.0, 0.16, 0.4), p3(w, 0.52, 0.66), 0.08, 0.0);
    soft(m, Mat::Linen, p3(0.1, 0.3, 0.44), p3(w - 0.1, 0.48, 0.72), 0.07, 0.0);
}

fn shelf_goods(m: &mut Model, f: &Feel, a: f64, b: f64, z: f64, tall: f64, kind: u8, rng: &mut Rng) {
    match kind % 5 {
        0 | 1 | 2 => decor::books(m, a, b, 0.0, z, tall, rng),
        3 => {
            let n = 1 + rng.below(2);
            for i in 0..n {
                let x = lerp(a + 0.12, b - 0.12, if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 });
                decor::vessel(m, x, 0.15, z, min(tall * 0.8, 0.26), rng.below(6) as u8, if rng.chance(0.4) { f.metal } else { Mat::Ceramic });
            }
        }
        _ => decor::plates(m, a, b, 0.07, z, rng),
    }
}

/// A bookcase or press: uprights, shelves, a plinth and a cornice.
pub fn shelves(m: &mut Model, w: f64, h: f64, f: &Feel, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "bookcase");
    let wood = f.wood;
    let d = 0.32;
    let plinth = if modernish(look) { 0.03 } else { 0.11 };
    m.cube(f.dark, 0.02, 0.0, 0.0, w - 0.02, d, plinth);
    m.cube(wood, 0.0, 0.0, plinth, w, 0.025, h - 0.06);
    let bays = max(1.0, ceil(w / 0.95)) as usize;
    for i in 0..bays + 1 {
        let x = limit((w - 0.03) * i as f64 / bays as f64, 0.0, w - 0.03);
        m.cube(wood, x, 0.0, plinth, x + 0.03, d, h - 0.06);
    }
    let n = max(2.0, ((h - plinth) / 0.35).floor()) as usize;
    for k in 0..n + 1 {
        let z = plinth + (h - plinth - 0.08) * k as f64 / n as f64;
        m.cube(wood, 0.0, 0.0, z, w, d, z + 0.026);
        if k == n {
            break;
        }
        for i in 0..bays {
            let (a, b) = (w * i as f64 / bays as f64 + 0.045, w * (i + 1) as f64 / bays as f64 - 0.035);
            shelf_goods(m, f, a, b, z + 0.026, (h - plinth - 0.08) / n as f64 - 0.03, rng.below(5) as u8, rng);
        }
    }
    // A cornice, and a pediment where the look carries one.
    if modernish(look) {
        m.cube(wood, 0.0, 0.0, h - 0.06, w, d, h);
    } else {
        m.cube(wood, -0.02, -0.02, h - 0.06, w + 0.02, d + 0.03, h - 0.025);
        m.cube(wood, -0.045, -0.045, h - 0.025, w + 0.045, d + 0.05, h);
        if f.carved > 0.45 && w > 0.9 {
            for s in [-1.0, 1.0] {
                m.bar(wood, p3(w / 2.0 + s * w * 0.32, d * 0.4, h), p3(w / 2.0 + s * 0.07, d * 0.4, h + w * 0.1), 0.55, 0.045);
            }
        }
        if olden(look) {
            tracery(m, wood, 0.06, w - 0.06, d + 0.005, plinth + 0.04, plinth + 0.34, bays * 2, 0.02, if look == Look::Gothic { Top::Pointed } else { Top::Round });
        }
    }
}

/// A dresser: a cupboard below and open shelves of plates above.
pub fn dresser(m: &mut Model, w: f64, h: f64, f: &Feel, rng: &mut Rng) {
    m.el(Kind::Furniture, "dresser");
    let wood = f.wood;
    m.cube(f.dark, 0.03, 0.03, 0.0, w - 0.03, 0.5, 0.1);
    m.cube(wood, 0.0, 0.0, 0.1, w, 0.52, 0.86);
    let n = max(1.0, (w / 0.56).floor()) as usize;
    for i in 0..n {
        let (a, b) = (w * i as f64 / n as f64 + 0.008, w * (i + 1) as f64 / n as f64 - 0.008);
        door_panel(m, wood, f, a, b, 0.52, 0.14, 0.82, 0.026);
        handle(m, f, if i % 2 == 0 { b - 0.06 } else { a + 0.06 }, 0.55, 0.48, false);
    }
    slab_top(m, wood, f, -0.02, -0.02, w + 0.02, 0.56, 0.9, 0.035);
    // The rack above.
    let top = min(h, 2.2);
    m.cube(wood, 0.0, 0.0, 0.9, w, 0.025, top);
    for x in [0.0, w - 0.03] {
        m.cube(wood, x, 0.0, 0.9, x + 0.03, 0.26, top);
    }
    let k = max(2.0, ((top - 0.95) / 0.34).floor()) as usize;
    for i in 0..k {
        let z = 0.98 + (top - 1.02) * i as f64 / k as f64;
        m.cube(wood, 0.0, 0.0, z, w, 0.26, z + 0.024);
        decor::plates(m, 0.06, w - 0.06, 0.05, z + 0.024, rng);
        if i == 0 {
            // Jugs hanging from hooks under the shelf.
            let j = max(1.0, (w / 0.3).floor()) as usize;
            for q in 0..j {
                let x = w * (q as f64 + 0.5) / j as f64;
                decor::vessel(m, x, 0.16, z - 0.17, 0.15, (q % 6) as u8, Mat::Ceramic);
                m.bar(f.metal, p3(x, 0.16, z - 0.02), p3(x, 0.16, z - 0.03), 0.01, 0.01);
            }
        }
    }
    m.cube(wood, -0.02, -0.02, top, w + 0.02, 0.3, top + 0.03);
}

/// A sideboard or credenza under a wall.
pub fn sideboard(m: &mut Model, w: f64, f: &Feel, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "sideboard");
    let wood = f.wood;
    let foot = if f.leg == 4 { 0.08 } else { 0.21 };
    m.cube(wood, 0.0, 0.0, foot, w, 0.46, 0.84);
    stand(m, f, wood, w, 0.46, foot, 0.055, 0.025);
    let n = max(2.0, (w / 0.48).floor()) as usize;
    for i in 0..n {
        let (a, b) = (w * i as f64 / n as f64 + 0.006, w * (i + 1) as f64 / n as f64 - 0.006);
        if i % 3 == 1 {
            for (c, e) in [(foot + 0.03, foot + 0.2), (foot + 0.23, foot + 0.4), (foot + 0.43, foot + 0.6)] {
                m.cube(wood, a, 0.46, c, b, 0.478, e);
                handle(m, f, (a + b) / 2.0, 0.478, (c + e) / 2.0, true);
            }
        } else {
            door_panel(m, wood, f, a, b, 0.46, foot + 0.03, 0.81, 0.022);
            handle(m, f, if i % 2 == 0 { b - 0.05 } else { a + 0.05 }, 0.482, 0.5, false);
        }
    }
    slab_top(m, if f.carved > 0.3 { f.stone } else { wood }, f, -0.015, -0.015, w + 0.015, 0.49, 0.88, 0.03);
    // What stands on it.
    table_lamp(m, f, look, 0.22, 0.24, 0.88, 0.34);
    if w > 1.0 {
        decor::vessel(m, w - 0.26, 0.24, 0.88, 0.3, rng.below(6) as u8, if f.carved > 0.4 { f.metal } else { Mat::Ceramic });
        sprig(m, w - 0.26, 0.24, 1.14, 0.22);
    }
    if rng.chance(0.6) {
        let n = 1 + rng.below(3);
        for i in 0..n {
            decor::vessel(m, w * 0.5 + i as f64 * 0.1 - 0.1, 0.22, 0.88, 0.22, 2, Mat::Glass);
        }
    }
}

/// A chest of drawers.
pub fn drawers(m: &mut Model, w: f64, h: f64, f: &Feel) {
    m.el(Kind::Furniture, "chest of drawers");
    let wood = f.wood;
    let foot = if f.leg == 4 { 0.06 } else { 0.17 };
    m.cube(wood, 0.0, 0.0, foot, w, 0.52, h - 0.03);
    stand(m, f, wood, w, 0.52, foot, 0.055, 0.02);
    let n = max(2.0, ((h - foot) / 0.22).floor()) as usize;
    for i in 0..n {
        let (a, b) = (lerp(foot + 0.02, h - 0.06, i as f64 / n as f64), lerp(foot + 0.02, h - 0.06, (i + 1) as f64 / n as f64));
        m.cube(wood, 0.014, 0.52, a + 0.008, w - 0.014, 0.542, b - 0.008);
        if f.carved > 0.3 {
            m.cube(wood, 0.03, 0.542, a + 0.022, w - 0.03, 0.552, b - 0.022);
        }
        for k in 0..2 {
            handle(m, f, w * (0.3 + 0.4 * k as f64), 0.546, (a + b) / 2.0, false);
        }
    }
    slab_top(m, wood, f, -0.018, -0.018, w + 0.018, 0.55, h, 0.03);
}

pub fn television(m: &mut Model, w: f64, f: &Feel) {
    m.el(Kind::Furniture, "media unit");
    m.cube(f.wood, 0.0, 0.0, 0.14, w, 0.42, 0.46);
    stand(m, f, f.wood, w, 0.42, 0.14, 0.05, 0.03);
    for i in 0..3 {
        let (a, b) = (w * i as f64 / 3.0 + 0.006, w * (i + 1) as f64 / 3.0 - 0.006);
        m.cube(f.wood, a, 0.42, 0.16, b, 0.438, 0.44);
        handle(m, f, (a + b) / 2.0, 0.44, 0.3, true);
    }
    m.el(Kind::Furniture, "television");
    let (a, b) = (w / 2.0 - min(0.78, w / 2.0 - 0.05), w / 2.0 + min(0.78, w / 2.0 - 0.05));
    m.cube(Mat::DarkMetal, a, 0.05, 0.72, b, 0.082, 1.6);
    m.cube(Mat::Screen, a + 0.012, 0.082, 0.732, b - 0.012, 0.085, 1.588);
    m.cube(Mat::DarkMetal, w / 2.0 - 0.12, 0.1, 0.46, w / 2.0 + 0.12, 0.3, 0.72);
}

pub fn coffee_table(m: &mut Model, w: f64, d: f64, f: &Feel, rng: &mut Rng) {
    m.el(Kind::Furniture, "coffee table");
    let top = if f.stone == Mat::Marble && f.carved < 0.4 { f.stone } else { f.wood };
    slab_top(m, top, f, 0.0, 0.0, w, d, 0.4, 0.035);
    stand(m, f, if f.leg == 3 || f.leg == 7 { f.metal } else { f.wood }, w, d, 0.365, 0.045, 0.03);
    if f.leg != 4 && f.leg != 5 {
        m.cube(f.wood, 0.05, 0.05, 0.1, w - 0.05, d - 0.05, 0.13);
        decor::books(m, w * 0.1, w * 0.4, 0.06, 0.13, 0.08, rng);
    }
    let old = m.tint;
    m.tint = -30;
    m.cube(Mat::Books, w * 0.12, d * 0.26, 0.4, w * 0.12 + 0.3, d * 0.26 + 0.22, 0.428);
    m.tint = 20;
    m.cube(Mat::Linen, w * 0.12 + 0.02, d * 0.26 + 0.02, 0.428, w * 0.12 + 0.27, d * 0.26 + 0.2, 0.45);
    m.tint = old;
    decor::vessel(m, w * 0.72, d * 0.5, 0.4, 0.2, 1, Mat::Ceramic);
    if rng.chance(0.6) {
        sprig(m, w * 0.72, d * 0.5, 0.48, 0.18);
    }
}

/// A desk: a top, drawers and a chair, with a screen or papers on it.
pub fn desk(m: &mut Model, w: f64, f: &Feel, look: Look, rng: &mut Rng) {
    m.el(Kind::Furniture, "desk");
    let wood = f.wood;
    let d = 0.7;
    slab_top(m, wood, f, 0.0, 0.0, w, d, 0.745, 0.035);
    if f.carved > 0.4 && w > 1.2 {
        // A pedestal desk: drawers on each side under a leather top.
        for x in [0.0, w - 0.44] {
            m.cube(wood, x, 0.04, 0.03, x + 0.44, d - 0.04, 0.71);
            for k in 0..3 {
                let z = 0.1 + k as f64 * 0.2;
                m.cube(wood, x + 0.02, d - 0.04, z, x + 0.42, d - 0.022, z + 0.17);
                handle(m, f, x + 0.22, d - 0.018, z + 0.085, false);
            }
        }
        let old = m.tint;
        m.tint = -20;
        m.cube(Mat::Leather, 0.07, 0.06, 0.745, w - 0.07, d - 0.06, 0.749);
        m.tint = old;
    } else {
        stand(m, f, if f.leg == 0 && modernish(look) { f.metal } else { wood }, w, d, 0.71, 0.05, 0.03);
        m.cube(wood, w - 0.46, 0.06, 0.38, w - 0.06, d - 0.04, 0.71);
        for k in 0..2 {
            let z = 0.44 + k as f64 * 0.16;
            m.cube(wood, w - 0.44, d - 0.04, z, w - 0.08, d - 0.022, z + 0.13);
            handle(m, f, w - 0.26, d - 0.018, z + 0.065, true);
        }
    }
    if modernish(look) && look != Look::Villa {
        m.el(Kind::Furniture, "screen");
        let c = w * 0.45;
        m.cube(f.metal, c - 0.11, 0.2, 0.749, c + 0.11, 0.34, 0.762);
        m.cube(f.metal, c - 0.02, 0.25, 0.762, c + 0.02, 0.28, 0.95);
        m.cube(f.metal, c - 0.33, 0.27, 0.88, c + 0.33, 0.29, 1.26);
        m.cube(Mat::Screen, c - 0.32, 0.29, 0.89, c + 0.32, 0.293, 1.25);
        m.cube(Mat::DarkMetal, c - 0.22, 0.44, 0.749, c + 0.22, 0.56, 0.762);
        m.lathe(f.metal, c + 0.3, 0.5, &[(0.035, 0.749), (0.03, 0.772)], 10, 0.0, TAU, 1);
    } else {
        decor::papers(m, w * 0.45, 0.34, 0.749, rng);
    }
    decor::books(m, 0.06, 0.34, 0.02, 0.749, 0.26, rng);
    table_lamp(m, f, look, w - 0.17, 0.16, 0.749, 0.4);
    m.el(Kind::Furniture, "chair");
    let g = m.seat(w * 0.45 + 0.23, 1.08, 0.0, 2);
    chair(m, f, chair_kind(look, rng));
    m.frame = g;
}

/// Base units with a sink and hob, a worktop, and wall units with a hood.
pub fn kitchen_run(m: &mut Model, w: f64, f: &Feel, look: Look, tall: bool) {
    m.el(Kind::Furniture, "kitchen units");
    let front = if modernish(look) { f.accent } else if olden(look) { f.wood } else { Mat::GlazedTile };
    m.cube(Mat::DarkMetal, 0.0, 0.0, 0.0, w, 0.52, 0.1);
    m.cube(front, 0.0, 0.0, 0.1, w, 0.57, 0.87);
    let n = max(1.0, ceil(w / 0.6)) as usize;
    let s = w / n as f64;
    let hob = if n > 3 { n - 2 } else { n - 1 };
    let sink = if n > 2 { 1 } else { 0 };
    for i in 0..n {
        let (a, b) = (s * i as f64 + 0.003, s * (i + 1) as f64 - 0.003);
        if i == hob {
            m.cube(Mat::DarkMetal, a, 0.57, 0.12, b, 0.592, 0.86);
            m.cube(Mat::Screen, a + 0.06, 0.592, 0.24, b - 0.06, 0.595, 0.6);
            m.cube(Mat::Chrome, a + 0.06, 0.592, 0.69, b - 0.06, 0.63, 0.71);
        } else if i % 3 == 2 {
            for (z0, z1) in [(0.115, 0.36), (0.366, 0.61), (0.616, 0.86)] {
                m.cube(front, a, 0.57, z0, b, 0.59, z1);
                m.cube(Mat::DarkMetal, a + s * 0.25, 0.59, z1 - 0.05, b - s * 0.25, 0.61, z1 - 0.038);
            }
        } else if olden(look) || look == Look::Victorian {
            door_panel(m, front, f, a, b, 0.57, 0.115, 0.86, 0.022);
            handle(m, f, b - 0.05, 0.6, 0.5, false);
        } else {
            m.cube(front, a, 0.57, 0.115, b, 0.59, 0.86);
            m.cube(Mat::DarkMetal, b - 0.06, 0.59, 0.62, b - 0.048, 0.61, 0.78);
        }
    }
    m.el(Kind::Furniture, "worktop");
    let x = s * sink as f64 + 0.05;
    let (sx0, sx1) = (x, x + s - 0.1);
    let t = if olden(look) { Mat::Timber } else if f.stone == Mat::Marble { Mat::Marble } else { Mat::Worktop };
    m.cube(t, 0.0, 0.0, 0.87, sx0, 0.61, 0.905);
    m.cube(t, sx1, 0.0, 0.87, w, 0.61, 0.905);
    m.cube(t, sx0, 0.0, 0.87, sx1, 0.13, 0.905);
    m.cube(t, sx0, 0.5, 0.87, sx1, 0.61, 0.905);
    m.el(Kind::Furniture, "sink");
    m.cube(Mat::Chrome, sx0, 0.13, 0.72, sx1, 0.5, 0.725);
    for (a, b, c, d) in [(sx0, 0.13, sx0 + 0.006, 0.5), (sx1 - 0.006, 0.13, sx1, 0.5), (sx0, 0.13, sx1, 0.136), (sx0, 0.494, sx1, 0.5)] {
        m.cube(Mat::Chrome, a, b, 0.72, c, d, 0.907);
    }
    let c = (sx0 + sx1) / 2.0;
    tap(m, c, 0.08, 0.905, 0.3);
    m.el(Kind::Furniture, "hob");
    let h0 = s * hob as f64 + 0.03;
    m.cube(Mat::Screen, h0, 0.07, 0.905, h0 + s - 0.06, 0.54, 0.912);
    m.lathe(Mat::Chrome, h0 + s * 0.3, 0.2, &[(0.0, 0.914), (0.09, 0.914), (0.09, 1.03), (0.084, 1.03), (0.084, 0.93), (0.0, 0.93)], 18, 0.0, TAU, 2);
    m.el(Kind::Partition, "splashback");
    m.cube(if olden(look) { Mat::Brick } else { Mat::Tile }, 0.0, 0.0, 0.905, w, 0.012, 1.45);
    if tall {
        m.el(Kind::Furniture, "wall units");
        for i in 0..n {
            let (a, b) = (s * i as f64 + 0.002, s * (i + 1) as f64 - 0.002);
            if i == hob {
                m.cube(Mat::Chrome, a, 0.0, 1.55, b, 0.45, 1.62);
                m.cube(Mat::Chrome, a + s * 0.28, 0.0, 1.62, b - s * 0.28, 0.26, 2.2);
            } else if olden(look) {
                // Open shelves instead of cupboards.
                for k in 0..3 {
                    let z = 1.5 + k as f64 * 0.24;
                    m.cube(f.wood, a, 0.0, z, b, 0.28, z + 0.025);
                }
            } else {
                m.cube(front, a, 0.0, 1.45, b, 0.33, 2.2);
                m.cube(front, a, 0.33, 1.45, b, 0.35, 2.2);
                m.cube(Mat::DarkMetal, a + s * 0.3, 0.35, 1.5, b - s * 0.3, 0.37, 1.52);
            }
        }
    }
    m.el(Kind::Furniture, "kitchenware");
    m.cube(f.wood, w - 0.42, 0.08, 0.905, w - 0.1, 0.1, 1.2);
    for i in 0..3 {
        decor::vessel(m, w - 0.36 + i as f64 * 0.1, 0.2, 0.906, 0.13 + 0.04 * (i % 2) as f64, (i * 2) as u8, Mat::Ceramic);
    }
    sprig(m, 0.12, 0.2, 1.0, 0.2);
    m.lathe(Mat::ClayTile, 0.12, 0.2, &[(0.0, 0.906), (0.05, 0.906), (0.065, 1.01)], 12, 0.0, TAU, 1);
}

fn tap(m: &mut Model, x: f64, y: f64, z: f64, h: f64) {
    m.drum(Mat::Chrome, x, y, 0.014, z, z + h, 10);
    m.bar(Mat::Chrome, p3(x, y, z + h), p3(x, y + 0.19, z + h - 0.01), 0.022, 0.022);
    m.drum(Mat::Chrome, x, y + 0.18, 0.011, z + h - 0.06, z + h, 8);
}

fn fridge(m: &mut Model) {
    m.el(Kind::Furniture, "refrigerator");
    m.cube(Mat::Steel, 0.0, 0.0, 0.03, 0.7, 0.62, 1.95);
    m.cube(Mat::Steel, 0.0, 0.625, 0.04, 0.7, 0.66, 0.72);
    m.cube(Mat::Steel, 0.0, 0.625, 0.73, 0.7, 0.66, 1.95);
    for (a, b) in [(0.45, 0.68), (0.78, 1.4)] {
        m.cube(Mat::Chrome, 0.05, 0.68, a, 0.07, 0.7, b);
    }
}

/// A cast-iron range with an oven and a hood, for an old kitchen.
pub fn range_cooker(m: &mut Model, w: f64, f: &Feel) {
    m.el(Kind::Furniture, "range");
    m.cube(Mat::DarkMetal, 0.0, 0.0, 0.08, w, 0.66, 0.9);
    m.cube(f.metal, 0.0, 0.0, 0.0, w, 0.66, 0.08);
    for i in 0..2 {
        let (a, b) = (w * i as f64 / 2.0 + 0.04, w * (i + 1) as f64 / 2.0 - 0.04);
        m.cube(Mat::Screen, a, 0.66, 0.2, b, 0.676, 0.7);
        m.cube(Mat::Chrome, a + 0.03, 0.676, 0.72, b - 0.03, 0.7, 0.75);
    }
    m.cube(Mat::Screen, 0.0, 0.0, 0.9, w, 0.64, 0.93);
    for i in 0..4 {
        m.lathe(Mat::DarkMetal, w * (i as f64 + 0.5) / 4.0, 0.32, &[(0.075, 0.93), (0.075, 0.95), (0.065, 0.955)], 12, 0.0, TAU, 2);
    }
    m.el(Kind::Furniture, "hood");
    m.cube(f.metal, -0.05, 0.0, 1.5, w + 0.05, 0.56, 1.58);
    m.cube(f.metal, w * 0.3, 0.0, 1.58, w * 0.7, 0.3, 2.3);
}

/// A heavy table for chopping, with knives and a board.
pub fn block_table(m: &mut Model, w: f64, f: &Feel, rng: &mut Rng) {
    m.el(Kind::Furniture, "chopping block");
    let d = 0.72;
    m.cube(f.wood, 0.0, 0.0, 0.84, w, d, 0.92);
    for (x, y) in [(0.06, 0.06), (w - 0.18, 0.06), (0.06, d - 0.18), (w - 0.18, d - 0.18)] {
        m.cube(f.wood, x, y, 0.0, x + 0.12, y + 0.12, 0.84);
    }
    m.cube(f.wood, 0.1, 0.1, 0.22, w - 0.1, 0.18, 0.28);
    m.cube(f.wood, 0.1, d - 0.18, 0.22, w - 0.1, d - 0.1, 0.28);
    decor::food(m, w * 0.35, d * 0.5, 0.92, rng);
    for i in 0..3 {
        let x = w * 0.7 + i as f64 * 0.07;
        m.cube(Mat::Chrome, x, d * 0.4, 0.922, x + 0.012, d * 0.4 + 0.22, 0.928);
        m.cube(Mat::DarkTimber, x - 0.004, d * 0.4 - 0.12, 0.922, x + 0.016, d * 0.4, 0.936);
    }
}

/// A rack of pots and herbs hung from the ceiling.
pub fn pot_rack(m: &mut Model, x: f64, y: f64, top: f64, w: f64, f: &Feel, rng: &mut Rng) {
    m.el(Kind::Furniture, "pot rack");
    let z = top - 0.75;
    for s in [-1.0, 1.0] {
        m.cube(f.wood, x - w / 2.0, y + s * 0.18 - 0.03, z, x + w / 2.0, y + s * 0.18 + 0.03, z + 0.06);
        for t in [-0.4, 0.4] {
            m.bar(f.metal, p3(x + t * w, y + s * 0.18, z + 0.06), p3(x + t * w, y + s * 0.18, top), 0.016, 0.016);
        }
    }
    let n = max(2.0, (w / 0.26).floor()) as usize;
    for i in 0..n {
        let u = x + w * ((i as f64 + 0.5) / n as f64 - 0.5);
        let s = if i % 2 == 0 { -0.18 } else { 0.18 };
        m.bar(f.metal, p3(u, y + s, z), p3(u, y + s, z - 0.06), 0.008, 0.008);
        if rng.chance(0.7) {
            let r = rng.range(0.07, 0.12);
            m.lathe(f.metal, u, y + s, &[(0.0, z - 0.3), (r * 0.7, z - 0.29), (r, z - 0.12), (r * 0.96, z - 0.1), (r * 0.66, z - 0.26)], 12, 0.0, TAU, 1);
            m.bar(f.metal, p3(u, y + s, z - 0.1), p3(u, y + s, z - 0.06), 0.008, 0.008);
        } else {
            // A bunch of herbs.
            for k in 0..5 {
                let a = k as f64 * 1.25;
                m.bar(Mat::Leaf, p3(u, y + s, z - 0.06), p3(u + 0.05 * cos(a), y + s + 0.05 * sin(a), z - 0.3), 0.016, 0.016);
            }
        }
    }
}

pub fn island(m: &mut Model, w: f64, f: &Feel) {
    m.el(Kind::Furniture, "kitchen island");
    m.cube(f.accent, 0.04, 0.04, 0.08, w - 0.04, 0.62, 0.87);
    m.cube(if f.stone == Mat::Concrete { f.stone } else { Mat::Marble }, 0.0, 0.0, 0.87, w, 0.95, 0.92);
    m.cube(Mat::DarkMetal, 0.08, 0.08, 0.0, w - 0.08, 0.58, 0.08);
    let n = max(1.0, (w / 0.62).floor()) as usize;
    m.el(Kind::Furniture, "stools");
    for i in 0..n {
        let x = w * (i as f64 + 0.5) / n as f64;
        m.lathe(f.wood, x, 1.0, &[(0.0, 0.66), (0.17, 0.655), (0.18, 0.69), (0.0, 0.7)], 16, 0.0, TAU, 1);
        for k in 0..4 {
            let a = k as f64 * PI / 2.0 + PI / 4.0;
            m.bar(f.metal, p3(x + 0.2 * cos(a), 1.0 + 0.2 * sin(a), 0.0), p3(x + 0.12 * cos(a), 1.0 + 0.12 * sin(a), 0.66), 0.022, 0.022);
        }
        m.lathe(f.metal, x, 1.0, &[(0.17, 0.26), (0.17, 0.28)], 12, 0.0, TAU, 2);
    }
    m.el(Kind::Furniture, "fruit bowl");
    m.lathe(Mat::Ceramic, w * 0.3, 0.45, &[(0.0, 0.922), (0.06, 0.925), (0.16, 1.0), (0.155, 1.005), (0.0, 0.95)], 20, 0.0, TAU, 1);
    for i in 0..5 {
        let a = i as f64 * 1.3;
        m.dome(if i % 2 == 0 { Mat::RedPaint } else { Mat::Crop }, w * 0.3 + 0.07 * cos(a), 0.45 + 0.07 * sin(a), 0.97, 0.042, 0.0, 10);
    }
    m.el(Kind::Furniture, "chopping board");
    m.cube(f.wood, w * 0.6, 0.3, 0.922, w * 0.6 + 0.3, 0.52, 0.94);
}

fn toilet(m: &mut Model) {
    m.el(Kind::Furniture, "toilet");
    soft(m, Mat::Ceramic, p3(0.02, 0.0, 0.42), p3(0.4, 0.17, 0.8), 0.03, 0.0);
    m.cube(Mat::Chrome, 0.17, 0.05, 0.8, 0.25, 0.11, 0.806);
    let mut g = Vec::new();
    for (k, z) in [(0.62, 0.0), (0.66, 0.15), (0.95, 0.34), (1.0, 0.4), (0.97, 0.42), (0.0, 0.425)] {
        let mut row = Vec::new();
        for i in 0..21 {
            let a = (i % 20) as f64 / 20.0 * TAU;
            row.push(p3(0.21 + 0.19 * k * cos(a), 0.38 + 0.26 * k * sin(a), z));
        }
        g.push(row);
    }
    m.grid(Mat::Ceramic, &g, true, 1);
}

fn vanity(m: &mut Model, w: f64, f: &Feel, rng: &mut Rng) {
    m.el(Kind::Furniture, "washbasin");
    m.cube(f.wood, 0.0, 0.0, 0.45, w, 0.44, 0.8);
    m.cube(f.wood, 0.004, 0.44, 0.46, w - 0.004, 0.455, 0.79);
    handle(m, f, w / 2.0, 0.458, 0.62, true);
    m.cube(if f.stone == Mat::Marble { Mat::Marble } else { Mat::Worktop }, 0.0, 0.0, 0.8, w, 0.47, 0.83);
    let c = w / 2.0;
    m.lathe(Mat::Ceramic, c, 0.25, &[(0.0, 0.831), (0.12, 0.832), (0.19, 0.94), (0.183, 0.945), (0.1, 0.85), (0.0, 0.845)], 24, 0.0, TAU, 1);
    tap(m, c, 0.045, 0.83, 0.22);
    m.el(Kind::Furniture, "mirror");
    m.cube(f.metal, 0.03, 0.0, 1.1, w - 0.03, 0.02, 1.95);
    m.cube(Mat::Mirror, 0.045, 0.02, 1.115, w - 0.045, 0.023, 1.935);
    m.cube(Mat::Lamp, 0.1, 0.0, 2.0, w - 0.1, 0.05, 2.03);
    m.el(Kind::Furniture, "bathroom things");
    for i in 0..2 + rng.below(3) {
        decor::vessel(m, 0.1 + i as f64 * 0.09, 0.14, 0.832, 0.1 + 0.04 * (i % 2) as f64, (i + 2) as u8, Mat::Glass);
    }
    decor::cloth_over(m, Mat::Linen, p3(w - 0.06, 0.1, 0.78), p3(w - 0.06, 0.4, 0.78), 0.3, 3);
}

pub fn tub(m: &mut Model, l: f64, f: &Feel, claw: bool) {
    m.el(Kind::Furniture, "bath");
    let mut g = Vec::new();
    for (k, z) in [(0.86, 0.0), (0.97, 0.25), (1.0, 0.56), (0.97, 0.575), (0.93, 0.56), (0.84, 0.2), (0.0, 0.17)] {
        let mut row = Vec::new();
        for i in 0..33 {
            let a = (i % 32) as f64 / 32.0 * TAU;
            let (c, s) = (cos(a), sin(a));
            // Between an ellipse and a rectangle.
            let fe = 1.0 / root(root(c * c * c * c + s * s * s * s));
            row.push(p3(l / 2.0 + l / 2.0 * k * c * fe, 0.38 + 0.36 * k * s * fe, z + if claw { 0.16 } else { 0.0 }));
        }
        g.push(row);
    }
    m.grid(Mat::Ceramic, &g, true, 1);
    if claw {
        for (x, y) in [(l * 0.14, 0.1), (l * 0.86, 0.1), (l * 0.14, 0.66), (l * 0.86, 0.66)] {
            m.lathe(f.metal, x, y, &[(0.055, 0.0), (0.07, 0.04), (0.04, 0.1), (0.05, 0.17), (0.07, 0.2)], 8, 0.0, TAU, 1);
        }
    }
    tap(m, 0.2, 0.03, 0.57 + if claw { 0.16 } else { 0.0 }, 0.18);
}

fn shower(m: &mut Model, w: f64, d: f64, h: f64) {
    m.el(Kind::Furniture, "shower");
    m.cube(Mat::Ceramic, 0.0, 0.0, 0.0, w, d, 0.04);
    m.cube(Mat::Glass, 0.0, d - 0.01, 0.04, w * 0.55, d, 2.0);
    m.cube(Mat::Glass, w - 0.01, 0.0, 0.04, w, d, 2.0);
    m.cube(Mat::Chrome, 0.0, d - 0.015, 2.0, w, d + 0.005, 2.02);
    let z = min(2.15, h - 0.15);
    m.bar(Mat::Chrome, p3(w * 0.4, 0.03, 0.95), p3(w * 0.4, 0.03, z), 0.022, 0.022);
    m.bar(Mat::Chrome, p3(w * 0.4, 0.03, z), p3(w * 0.4, 0.36, z), 0.022, 0.022);
    m.drum(Mat::Chrome, w * 0.4, 0.36, 0.12, z - 0.03, z - 0.015, 20);
}

fn washer(m: &mut Model) {
    m.el(Kind::Furniture, "washing machine");
    m.cube(Mat::Ceramic, 0.0, 0.0, 0.02, 0.6, 0.58, 0.85);
    let mut g = Vec::new();
    for (r, y) in [(0.2, 0.581), (0.2, 0.61), (0.15, 0.61), (0.0, 0.59)] {
        let mut row = Vec::new();
        for i in 0..25 {
            let a = (i % 24) as f64 / 24.0 * TAU;
            row.push(p3(0.3 + r * cos(a), y, 0.45 + r * sin(a)));
        }
        g.push(row);
    }
    m.grid(Mat::Screen, &g, true, 2);
    m.cube(Mat::DarkMetal, 0.35, 0.58, 0.74, 0.55, 0.585, 0.81);
}

/// A fireplace with its chimney breast, a fire and what stands beside it.
pub fn fireplace(m: &mut Model, f: &Feel, look: Look, h: f64, rich: f64, rng: &mut Rng) {
    m.el(Kind::Furniture, "fireplace");
    let (stone, w) = match look {
        Look::Medieval | Look::Gothic => (f.stone, 2.1),
        Look::Modern | Look::Minimal | Look::HighTech => (Mat::Plaster, 1.6),
        Look::Industrial => (Mat::Brick, 1.5),
        _ => (if rich > 0.5 { Mat::Marble } else { f.stone }, 1.55),
    };
    let old_look = olden(look);
    let (o0, o1, oh) = (w * 0.22, w * 0.78, if old_look { 1.3 } else { 0.78 });
    let d = if old_look { 0.72 } else { 0.34 };
    // The jambs: plain piers, or pilasters with a moulded cap.
    for (a, b) in [(0.0, o0), (o1, w)] {
        m.cube(stone, a, 0.0, 0.0, b, d, oh);
        if rich > 0.45 && !old_look {
            m.cube(stone, a - 0.025, 0.0, 0.0, b + 0.025, d + 0.03, 0.1);
            m.cube(stone, a - 0.03, 0.0, oh - 0.07, b + 0.03, d + 0.04, oh);
        }
    }
    // The lintel or arch over the opening.
    if old_look {
        let n = 10;
        for k in 0..n {
            let (t0, t1) = (k as f64 / n as f64 * 2.0 - 1.0, (k + 1) as f64 / n as f64 * 2.0 - 1.0);
            let ow = o1 - o0;
            let q = |t: f64, v: f64| p3((o0 + o1) / 2.0 + t * ow / 2.0, v, oh + arch_at(Top::Segment, ow, t));
            m.hexa(stone, [
                q(t0, 0.0), q(t1, 0.0), q(t1, d), q(t0, d),
                p3((o0 + o1) / 2.0 + t0 * ow / 2.0, 0.0, oh + 0.32), p3((o0 + o1) / 2.0 + t1 * ow / 2.0, 0.0, oh + 0.32),
                p3((o0 + o1) / 2.0 + t1 * ow / 2.0, d, oh + 0.32), p3((o0 + o1) / 2.0 + t0 * ow / 2.0, d, oh + 0.32),
            ]);
        }
    } else {
        m.cube(stone, 0.0, 0.0, oh, w, d, oh + 0.17);
        if rich > 0.4 {
            // A carved centre tablet.
            m.cube(stone, w * 0.4, 0.0, oh + 0.02, w * 0.6, d + 0.03, oh + 0.15);
            m.lathe(f.metal, w * 0.5, d + 0.02, &[(0.0, oh + 0.045), (0.035, oh + 0.06), (0.0, oh + 0.115)], 8, 0.0, TAU, 1);
        }
    }
    // The firebox, the hearth stone and the mantel shelf.
    m.cube(if old_look { Mat::Brick } else { Mat::Slate }, o0, 0.0, 0.0, o1, 0.05, oh);
    m.cube(Mat::Slate, -0.06, 0.0, 0.0, w + 0.06, d + 0.45, 0.035);
    let shelf = oh + if old_look { 0.32 } else { 0.17 };
    m.cube(if old_look { f.wood } else { stone }, -0.1, 0.0, shelf, w + 0.1, d + 0.11, shelf + 0.055);
    if rich > 0.45 {
        m.cube(if old_look { f.wood } else { stone }, -0.07, 0.0, shelf - 0.04, w + 0.07, d + 0.08, shelf);
    }
    // The breast above, and a mirror or a picture over the shelf.
    let top = shelf + 0.055;
    if old_look {
        m.hexa(stone, [
            p3(0.0, 0.0, top), p3(w, 0.0, top), p3(w, d, top), p3(0.0, d, top),
            p3(w * 0.27, 0.0, h), p3(w * 0.73, 0.0, h), p3(w * 0.73, d * 0.45, h), p3(w * 0.27, d * 0.45, h),
        ]);
    } else {
        m.cube(Mat::Ceiling, 0.08, 0.0, top, w - 0.08, 0.2, h);
        if rich > 0.35 {
            m.el(Kind::Furniture, "overmantel");
            let mh = min(h - top - 0.3, 1.1);
            if mh > 0.4 {
                m.cube(if rich > 0.6 { Mat::Gold } else { f.wood }, w * 0.18, 0.2, top + 0.14, w * 0.82, 0.235, top + 0.14 + mh);
                m.cube(Mat::Mirror, w * 0.18 + 0.05, 0.235, top + 0.19, w * 0.82 - 0.05, 0.238, top + 0.09 + mh);
            }
        }
    }
    // What is in the grate, and the irons beside it.
    m.el(Kind::Furniture, "fire");
    let hearth_z = 0.035;
    if old_look {
        for i in 0..4 {
            let x = lerp(o0 + 0.14, o1 - 0.34, i as f64 / 3.0);
            m.bar(Mat::DarkTimber, p3(x, 0.14, hearth_z + 0.05 * (i % 2) as f64), p3(x + 0.24, 0.34, hearth_z + 0.04), 0.075, 0.075);
        }
    } else {
        m.cube(Mat::DarkMetal, o0 + 0.06, 0.06, hearth_z, o1 - 0.06, 0.3, hearth_z + 0.06);
        for i in 0..5 {
            let x = lerp(o0 + 0.1, o1 - 0.1, i as f64 / 4.0);
            m.bar(Mat::DarkTimber, p3(x, 0.1, hearth_z + 0.06), p3(x + 0.1, 0.3, hearth_z + 0.14), 0.06, 0.06);
        }
    }
    for i in 0..5 {
        let x = lerp(o0 + 0.15, o1 - 0.15, i as f64 / 4.0);
        m.lathe(Mat::AmberLight, x, 0.2, &[(0.0, hearth_z + 0.08), (0.05, hearth_z + 0.17), (0.022, hearth_z + 0.3), (0.0, hearth_z + 0.4 + 0.06 * (i % 2) as f64)], 8, 0.0, TAU, 1);
    }
    // Fire irons and a basket of logs.
    m.el(Kind::Furniture, "fire irons");
    for i in 0..3 {
        let x = w + 0.2 + i as f64 * 0.055;
        m.bar(f.metal, p3(x, d + 0.2, 0.04), p3(x, d + 0.2, 0.72), 0.014, 0.014);
    }
    m.lathe(f.metal, w + 0.28, d + 0.2, &[(0.0, 0.03), (0.07, 0.04), (0.06, 0.07), (0.02, 0.1), (0.02, 0.76), (0.035, 0.8)], 8, 0.0, TAU, 1);
    m.el(Kind::Furniture, "log basket");
    m.lathe(f.wood, -0.3, d + 0.2, &[(0.0, 0.03), (0.2, 0.04), (0.24, 0.34), (0.22, 0.34), (0.18, 0.06)], 12, 0.0, TAU, 1);
    for i in 0..4 {
        let a = i as f64 * 1.6;
        m.bar(Mat::DarkTimber, p3(-0.3 + 0.12 * cos(a), d + 0.1, 0.3), p3(-0.3 + 0.12 * cos(a), d + 0.32, 0.36), 0.06, 0.06);
    }
    // On the shelf: candlesticks, a clock, a vase.
    m.el(Kind::Furniture, "mantelpiece");
    for x in [w * 0.12, w * 0.88] {
        decor::candle(m, x, d * 0.5, top, 0.2, Mat::Linen);
    }
    if rng.chance(0.6) {
        m.lathe(f.metal, w * 0.5, d * 0.5, &[(0.0, top), (0.09, top + 0.01), (0.07, top + 0.06), (0.1, top + 0.24), (0.07, top + 0.28)], 12, 0.0, TAU, 1);
        m.lathe(Mat::Linen, w * 0.5, d * 0.5 - 0.01, &[(0.055, top + 0.14), (0.055, top + 0.142)], 12, 0.0, TAU, 2);
    } else {
        decor::vessel(m, w * 0.5, d * 0.5, top, 0.24, 4, Mat::Ceramic);
    }
}

/// A closed stove on a plinth, with a flue.
pub fn stove(m: &mut Model, f: &Feel, h: f64) {
    m.el(Kind::Furniture, "stove");
    m.cube(f.stone, 0.0, 0.0, 0.0, 0.62, 0.52, 0.18);
    m.cube(Mat::DarkMetal, 0.06, 0.04, 0.18, 0.56, 0.48, 0.95);
    m.cube(Mat::Screen, 0.14, 0.48, 0.36, 0.48, 0.49, 0.72);
    m.lathe(Mat::AmberLight, 0.31, 0.3, &[(0.0, 0.3), (0.1, 0.45), (0.05, 0.62), (0.0, 0.7)], 8, 0.0, TAU, 1);
    m.cube(Mat::DarkMetal, 0.03, 0.02, 0.95, 0.59, 0.5, 1.0);
    m.drum(Mat::DarkMetal, 0.31, 0.26, 0.07, 1.0, h, 10);
}

pub fn piano(m: &mut Model, grand: bool, f: &Feel) {
    m.el(Kind::Furniture, "piano");
    let k = Mat::Screen;
    if grand {
        // A grand: the case bends round the long strings, on three legs.
        let shape: Vec<V2> = vec![
            p2(0.0, 0.0), p2(1.52, 0.0), p2(1.52, 0.62), p2(1.46, 1.16), p2(1.26, 1.66),
            p2(0.94, 2.0), p2(0.52, 2.14), p2(0.2, 1.96), p2(0.06, 1.5), p2(0.0, 0.9),
        ];
        m.prism(k, &shape, 0.56, 1.0);
        for (x, y) in [(0.14, 0.2), (1.38, 0.2), (0.76, 1.8)] {
            m.lathe(k, x, y, &[(0.06, 0.0), (0.075, 0.1), (0.055, 0.5), (0.065, 0.56)], 8, 0.0, TAU, 1);
            m.lathe(f.metal, x, y, &[(0.05, 0.0), (0.05, 0.05)], 8, 0.0, TAU, 2);
        }
        // The lid, propped open.
        m.quad(k, p3(0.08, 0.1, 1.02), p3(1.44, 0.1, 1.02), p3(1.3, 1.6, 1.5), p3(0.22, 1.6, 1.5));
        m.bar(k, p3(0.76, 1.3, 1.02), p3(0.76, 1.42, 1.38), 0.03, 0.03);
        m.cube(Mat::Ceramic, 0.16, 0.06, 1.0, 1.36, 0.26, 1.015);
        for i in 0..42 {
            if i % 7 != 2 && i % 7 != 6 {
                let x = 0.18 + i as f64 * 0.0282;
                m.cube(k, x, 0.06, 1.015, x + 0.011, 0.18, 1.03);
            }
        }
    } else {
        m.cube(k, 0.0, 0.0, 0.0, 1.5, 0.38, 1.22);
        m.cube(k, 0.0, 0.38, 0.6, 1.5, 0.66, 0.72);
        m.cube(k, 0.0, 0.58, 0.0, 0.08, 0.66, 0.6);
        m.cube(k, 1.42, 0.58, 0.0, 1.5, 0.66, 0.6);
        m.cube(Mat::Ceramic, 0.1, 0.42, 0.72, 1.4, 0.6, 0.735);
        for i in 0..36 {
            if i % 7 != 2 && i % 7 != 6 {
                let x = 0.125 + i as f64 * 0.0355;
                m.cube(k, x, 0.42, 0.735, x + 0.013, 0.53, 0.75);
            }
        }
    }
    m.el(Kind::Furniture, "piano stool");
    let (sx, sy) = if grand { (0.76, 2.3) } else { (0.75, 1.1) };
    m.cube(Mat::Leather, sx - 0.3, sy - 0.17, 0.42, sx + 0.3, sy + 0.17, 0.5);
    m.cube(k, sx - 0.25, sy - 0.12, 0.0, sx + 0.25, sy + 0.12, 0.42);
}

pub fn chest(m: &mut Model, w: f64, f: &Feel) {
    m.el(Kind::Furniture, "chest");
    m.cube(f.wood, 0.0, 0.0, 0.06, w, 0.52, 0.48);
    m.cube(f.wood, -0.02, 0.0, 0.48, w + 0.02, 0.54, 0.57);
    for x in [0.0, w - 0.09] {
        m.cube(f.wood, x, 0.0, 0.0, x + 0.09, 0.52, 0.1);
    }
    for x in [w * 0.18, w * 0.72] {
        m.cube(f.metal, x, -0.004, 0.05, x + 0.055, 0.544, 0.58);
    }
    m.cube(f.metal, w * 0.46, 0.515, 0.3, w * 0.54, 0.545, 0.44);
    if f.carved > 0.3 {
        tracery(m, f.wood, 0.1, w - 0.1, 0.525, 0.12, 0.44, max(1.0, (w / 0.34).floor()) as usize, 0.02, Top::Round);
    }
}

pub fn barrel(m: &mut Model, x: f64, y: f64, r: f64, h: f64) {
    m.el(Kind::Furniture, "barrel");
    m.lathe(Mat::Timber, x, y, &[(r * 0.8, 0.0), (r * 0.97, h * 0.3), (r, h * 0.5), (r * 0.97, h * 0.7), (r * 0.8, h)], 18, 0.0, TAU, 1);
    m.cap(Mat::Timber, &ring(x, y, r * 0.8, 18), h - 0.03, true);
    for k in [0.12, 0.3, 0.7, 0.88] {
        let q = r * (0.8 + 0.2 * sin(k * PI)) + 0.008;
        m.lathe(Mat::DarkMetal, x, y, &[(q, h * k - 0.02), (q, h * k + 0.02)], 18, 0.0, TAU, 1);
    }
}

fn ring(x: f64, y: f64, r: f64, n: usize) -> Vec<V2> {
    let mut v = Vec::new();
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU;
        v.push(p2(x + r * cos(a), y + r * sin(a)));
    }
    v
}

pub fn hearth(m: &mut Model, x: f64, y: f64) {
    m.el(Kind::Furniture, "open hearth");
    m.cube(Mat::Stone, x - 0.7, y - 0.55, 0.0, x + 0.7, y + 0.55, 0.12);
    for i in 0..6 {
        let a = i as f64 / 6.0 * TAU;
        m.bar(Mat::DarkTimber, p3(x + 0.35 * cos(a), y + 0.35 * sin(a), 0.14), p3(x, y, 0.3), 0.07, 0.07);
        m.lathe(Mat::AmberLight, x + 0.12 * cos(a), y + 0.12 * sin(a), &[(0.0, 0.14), (0.06, 0.25), (0.0, 0.5)], 8, 0.0, TAU, 1);
    }
    m.el(Kind::Furniture, "cauldron");
    for a in [0.4, 2.5, 4.6] {
        m.bar(Mat::DarkMetal, p3(x + 0.6 * cos(a), y + 0.6 * sin(a), 0.1), p3(x, y, 1.5), 0.03, 0.03);
    }
    m.lathe(Mat::DarkMetal, x, y, &[(0.0, 0.62), (0.18, 0.66), (0.24, 0.82), (0.2, 0.98), (0.22, 1.0), (0.18, 0.96)], 18, 0.0, TAU, 1);
}

/// A hanging light, by its look: a shade, a globe, a lantern, a ring of
/// candles, a cluster of bulbs, or a chandelier of arms.
pub fn pendant(m: &mut Model, x: f64, y: f64, z: f64, h: f64, f: &Feel, look: Look, rich: f64) {
    if h < 2.0 {
        return;
    }
    m.el(Kind::Furniture, "ceiling light");
    let top = z + h;
    match look {
        Look::Modern | Look::Minimal | Look::Nordic => {
            m.drum(f.metal, x, y, 0.006, top - 0.72, top, 6);
            m.lathe(f.metal, x, y, &[(0.03, top - 0.72), (0.21, top - 0.92)], 22, 0.0, TAU, 1);
            m.dome(Mat::Lamp, x, y, top - 0.93, 0.06, 0.0, 12);
        }
        Look::HighTech => {
            m.drum(f.metal, x, y, 0.09, top - 0.06, top, 16);
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU;
                m.bar(f.metal, p3(x, y, top - 0.06), p3(x + 0.34 * cos(a), y + 0.34 * sin(a), top - 0.5), 0.02, 0.02);
                m.lathe(Mat::Lamp, x + 0.34 * cos(a), y + 0.34 * sin(a), &[(0.07, top - 0.5), (0.07, top - 0.56)], 10, 0.0, TAU, 2);
            }
        }
        Look::Industrial => {
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU;
                let (u, v) = (x + 0.3 * cos(a), y + 0.3 * sin(a));
                m.drum(f.metal, u, v, 0.005, top - 0.85, top, 5);
                m.lathe(f.metal, u, v, &[(0.02, top - 0.85), (0.19, top - 1.02), (0.185, top - 1.04)], 14, 0.0, TAU, 2);
                m.lathe(Mat::Lamp, u, v, &[(0.0, top - 1.14), (0.05, top - 1.08), (0.05, top - 1.03)], 8, 0.0, TAU, 1);
            }
        }
        Look::MidCentury => {
            m.drum(f.metal, x, y, 0.006, top - 0.5, top, 6);
            for i in 0..5 {
                let a = i as f64 / 5.0 * TAU;
                let (u, v) = (x + 0.26 * cos(a), y + 0.26 * sin(a));
                m.bar(f.metal, p3(x, y, top - 0.5), p3(u, v, top - 0.62), 0.014, 0.014);
                m.dome(Mat::Lamp, u, v, top - 0.78, 0.09, 0.0, 10);
                m.lathe(f.metal, u, v, &[(0.09, top - 0.78), (0.055, top - 0.62)], 10, 0.0, TAU, 1);
            }
        }
        Look::Deco => {
            m.drum(f.metal, x, y, 0.014, top - 0.6, top, 8);
            for k in 0..3 {
                let r = 0.34 - k as f64 * 0.1;
                m.lathe(Mat::Lamp, x, y, &[(r, top - 0.6 + k as f64 * 0.1), (r * 0.72, top - 0.52 + k as f64 * 0.1)], 18, 0.0, TAU, 1);
            }
        }
        Look::Chinese | Look::Japanese => {
            m.drum(f.dark, x, y, 0.006, top - 0.4, top, 6);
            m.lathe(Mat::Lamp, x, y, &[(0.1, top - 0.75), (0.19, top - 0.66), (0.19, top - 0.5), (0.1, top - 0.4)], 18, 0.0, TAU, 1);
            for z0 in [top - 0.72, top - 0.6, top - 0.48] {
                m.lathe(f.dark, x, y, &[(0.2, z0), (0.2, z0 + 0.012)], 18, 0.0, TAU, 2);
            }
        }
        Look::Medieval | Look::Gothic => {
            // A ring of candles on a chain.
            let c = top - min(1.4, h * 0.36);
            let r = limit(h * 0.22, 0.4, 0.8);
            m.drum(f.metal, x, y, 0.014, c + 0.9, top, 5);
            m.tube(f.metal, x, y, r - 0.05, r, c, c + 0.09, 18, 0.0, TAU);
            let n = 8;
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let (u, v) = (x + r * cos(a), y + r * sin(a));
                m.lathe(f.metal, u, v, &[(0.05, c + 0.09), (0.03, c + 0.14)], 8, 0.0, TAU, 1);
                decor::candle(m, u, v, c + 0.14, 0.2, Mat::Linen);
                if i % 2 == 0 {
                    m.bar(f.metal, p3(u, v, c + 0.09), p3(x, y, c + 0.95), 0.016, 0.016);
                }
            }
        }
        _ => {
            // A chandelier: a turned stem and arms that carry lights.
            let c = top - min(1.0, h * 0.3);
            m.drum(f.metal, x, y, 0.012, c + 0.18, top, 8);
            m.lathe(
                f.metal,
                x,
                y,
                &[(0.0, c - 0.2), (0.07, c - 0.12), (0.045, c - 0.02), (0.075, c + 0.04), (0.03, c + 0.12), (0.03, c + 0.2)],
                12,
                0.0,
                TAU,
                1,
            );
            let n = if rich > 0.6 { 8 } else { 6 };
            let r = limit(h * 0.11, 0.26, 0.45);
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let (u, v) = (x + r * cos(a), y + r * sin(a));
                for k in 0..4 {
                    let q = |t: f64| p3(lerp(x, u, smooth(t)), lerp(y, v, smooth(t)), c - 0.02 + 0.16 * sin(t * PI * 0.85));
                    m.bar(f.metal, q(k as f64 / 4.0), q((k + 1) as f64 / 4.0), 0.018, 0.018);
                }
                m.lathe(f.metal, u, v, &[(0.05, c + 0.1), (0.028, c + 0.15), (0.028, c + 0.2)], 8, 0.0, TAU, 1);
                if rich > 0.55 {
                    decor::candle(m, u, v, c + 0.2, 0.18, Mat::Linen);
                } else {
                    m.lathe(Mat::Lamp, u, v, &[(0.07, c + 0.2), (0.085, c + 0.34)], 10, 0.0, TAU, 1);
                }
                // Drops of cut glass.
                if rich > 0.7 {
                    for k in 0..3 {
                        let t = (k as f64 + 1.0) / 4.0;
                        let (du, dv) = (lerp(x, u, t), lerp(y, v, t));
                        m.lathe(Mat::Glass, du, dv, &[(0.0, c - 0.1), (0.022, c - 0.05), (0.0, c + 0.02)], 6, 0.0, TAU, 1);
                    }
                }
            }
        }
    }
}

pub fn car(m: &mut Model, mat: Mat) {
    m.el(Kind::Furniture, "car");
    let (w, l) = (1.82, 4.5);
    // Sections along the length: y, half width low, half width high, z low, belt, roof.
    let prof = [
        (0.0, 0.62, 0.55, 0.38, 0.62, 0.62), (0.1, 0.84, 0.74, 0.26, 0.72, 0.72), (0.9, 0.91, 0.78, 0.22, 0.84, 0.86),
        (1.35, 0.91, 0.76, 0.22, 0.9, 1.0), (2.05, 0.91, 0.64, 0.22, 0.94, 1.42), (2.9, 0.91, 0.64, 0.22, 0.95, 1.46),
        (3.8, 0.91, 0.66, 0.24, 0.96, 1.2), (4.38, 0.86, 0.74, 0.3, 0.94, 1.0), (4.5, 0.74, 0.7, 0.42, 0.86, 0.88),
    ];
    let row = |p: (f64, f64, f64, f64, f64, f64)| -> Vec<V3> {
        let c = w / 2.0;
        let (y, a, b, z0, z1, z2) = p;
        vec![p3(c - a, y, z0), p3(c - a, y, z1), p3(c - b, y, z2), p3(c + b, y, z2), p3(c + a, y, z1), p3(c + a, y, z0)]
    };
    for i in 0..prof.len() - 1 {
        let (a, b) = (row(prof[i]), row(prof[i + 1]));
        for k in 0..5 {
            let cabin = prof[i].5 - prof[i].4 > 0.2 || prof[i + 1].5 - prof[i + 1].4 > 0.2;
            let glass = cabin && (k == 1 || k == 3 || (k == 2 && (prof[i].5 < 1.3 || prof[i + 1].5 < 1.3)));
            m.quad(if glass { Mat::Screen } else { mat }, a[k], b[k], b[k + 1], a[k + 1]);
        }
    }
    let (a, b) = (row(prof[0]), row(prof[8]));
    m.quad(mat, a[0], a[1], a[4], a[5]);
    m.quad(mat, b[5], b[4], b[1], b[0]);
    for x in [0.16, w - 0.5] {
        m.cube(Mat::Lamp, x, -0.01, 0.56, x + 0.34, 0.06, 0.66);
        m.cube(Mat::RedLight, x, l - 0.05, 0.74, x + 0.34, l + 0.01, 0.84);
    }
    for y in [0.85, 3.6] {
        for (x0, x1) in [(0.0, 0.22), (w - 0.22, w)] {
            let mut g = Vec::new();
            for (r, x) in [(0.0, x0), (0.2, x0), (0.33, x0), (0.33, x1), (0.2, x1), (0.0, x1)] {
                let mut row = Vec::new();
                for i in 0..19 {
                    let a = (i % 18) as f64 / 18.0 * TAU;
                    row.push(p3(x, y + r * cos(a), 0.33 + r * sin(a)));
                }
                g.push(row);
            }
            m.grid(Mat::Rubber, &g, true, 2);
        }
        for x in [-0.004, w - 0.016] {
            let v = ring(y, 0.33, 0.2, 16);
            for i in 0..16 {
                let (a, b) = (v[i], v[(i + 1) % 16]);
                let x = x + if x > 0.0 { 0.02 } else { 0.0 };
                m.tri(Mat::Chrome, p3(x, y, 0.33), p3(x, a.x, a.y), p3(x, b.x, b.y));
            }
        }
    }
}

/// Finds a place by the wall and draws a piece there.
macro_rules! by_wall {
    ($m:ident, $room:ident, $z:ident, $w:expr, $d:expr, $front:expr, $tall:expr, $side:expr, $draw:expr) => {{
        let (pw, pd, pf) = ($w, $d, $front);
        let mut got = None;
        for _ in 0..4 {
            let at = $room.wall(pw, pd, pf, $tall, $side);
            if let Some((x, y, q)) = at {
                let k = $m.mark();
                let fr = $m.seat(x, y, $z, q);
                $draw;
                $m.frame = fr;
                if $room.settle($m, &k, pf, q) {
                    got = at;
                    break;
                }
                $m.undo(&k);
            } else {
                break;
            }
        }
        $room.forget();
        got
    }};
}

/// A seed for one room, from what it is for, where it is and one draw from
/// the building's own stream.
fn room_seed(name: &str, room: &Room, salt: u64) -> u64 {
    let mut k = salt ^ 0x5BF0_3635_CA1D_7E99;
    for b in name.as_bytes().iter() {
        k = (k ^ *b as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    for v in [room.r[0], room.r[1], room.r[2], room.r[3], room.z, room.h] {
        k = (k ^ ((v * 1024.0) as i64 as u64)).wrapping_mul(0x0000_0100_0000_01B3);
    }
    k
}

/// Fills a room by its name: the shell it wears, the furniture in it, the
/// light that falls on it, and the small things that make it lived in.
pub fn furnish(m: &mut Model, name: &str, room: &mut Room, rng: &mut Rng) {
    // The inside of a room draws on a stream of its own, keyed to where the
    // room is and what it is for. However much detail it spends, the building
    // around it is drawn from exactly the same numbers as before, and the same
    // room always holds the same things.
    let mut own = Rng::new(room_seed(name, room, rng.next()));
    let rng = &mut own;
    let look = room.look;
    let f = feel(look);
    let (rw, rd) = (room.r[2] - room.r[0], room.r[3] - room.r[1]);
    let area = rw * rd;
    if area < 0.8 || rw < 0.5 || rd < 0.5 {
        return;
    }
    let mut f = f;
    let mut s = decor::scheme(look, name, area, room.h, room.wealth, rng);
    let mut inner = None;
    if room.mates.len() > 1 {
        let (shell, feel, scheme, verdicts) = crate::looks::settle(room, name, area, rng);
        s = shell;
        f = feel;
        inner = Some(scheme);
        m.merged = verdicts;
    }
    let p = decor::purse(m, area);
    decor::shell(m, room, &s, &p, rng);
    // The shell is up. In a room of merged looks, what stands in it may
    // follow another book from here on.
    if let Some(scheme) = inner {
        room.look = scheme.look;
        s = scheme;
    }
    for _ in room.ways.iter() {
        m.check("furnish.door", 0.95, 0.9, false);
    }
    place(m, name, room, &f, &s, &p, rng);
    // The kinds a home goods store sells, over and above the pieces above,
    // and zones for a room too large to furnish from its walls alone.
    crate::things::fill(m, name, room, &f, &s, &p, rng);
    if p.can(m, 1) {
        hang(m, name, room, &f, &s, &p, rng);
    }
    lights(m, name, room, &f, &s, &p, rng);
    if room.least < 8.0 {
        m.check("furnish.route", room.least, 0.3, false);
    }
}

/// The furniture and lamps alone, for a room whose walls do not stand square.
pub fn furniture(m: &mut Model, name: &str, room: &mut Room, rng: &mut Rng) {
    let mut own = Rng::new(room_seed(name, room, rng.next()));
    let rng = &mut own;
    let f = feel(room.look);
    let (rw, rd) = (room.r[2] - room.r[0], room.r[3] - room.r[1]);
    if rw * rd < 0.8 || rw < 0.5 || rd < 0.5 {
        return;
    }
    let s = decor::scheme(room.look, name, rw * rd, room.h, room.wealth, rng);
    let p = decor::purse(m, rw * rd);
    place(m, name, room, &f, &s, &p, rng);
    lights(m, name, room, &f, &s, &p, rng);
}

/// Pictures, hangings, mirrors and aedicules on the walls, above whatever
/// stands against them. About one piece for every two and a half metres of
/// inside wall, and none on the wall with the windows.
fn hang(m: &mut Model, name: &str, room: &Room, f: &Feel, s: &decor::Scheme, p: &decor::Purse, rng: &mut Rng) {
    if s.use_ == decor::WET || s.use_ == decor::SERVICE {
        return;
    }
    let top = room.z + room.h;
    let mut left = limit((((room.r[2] - room.r[0]) + (room.r[3] - room.r[1])) * 2.0 / 2.6).floor(), 1.0, 7.0) as usize;
    let tall_walls = room.h > 2.9;
    for q in 0..4 {
        if room.out[q] || left == 0 {
            continue;
        }
        let l = decor::wall(room, q);
        for (a, b) in decor::spans(room, q, 0.2).iter() {
            if left == 0 || !p.can(m, 1) {
                break;
            }
            let run = b - a;
            if run < 0.75 {
                continue;
            }
            let u = (a + b) / 2.0;
            // The highest thing the wall already wears sets the bottom edge.
            let foot = if s.wainscot == 1 { room.z + limit(room.h * 0.3, 0.8, 1.05) + 0.1 } else { room.z + 1.0 };
            let head = top - if s.picture_rail { limit(room.h * 0.17, 0.4, 0.75) + 0.05 } else { 0.3 };
            if head - foot < 0.4 {
                continue;
            }
            if olden(room.look) && run > 1.7 && tall_walls && rng.chance(0.65) {
                let w = min(run - 0.4, 3.2);
                decor::tapestry(m, &l, s, u - w / 2.0, u + w / 2.0, max(foot, head - w * 0.85), head, rng);
                left -= 1;
            } else if s.use_ == decor::GRAND && s.rich > 0.6 && run > 1.3 && tall_walls && rng.chance(0.45) {
                decor::aedicule(m, &l, s, u, room.z + s.skirting, min(head - room.z - s.skirting, 2.5), rng);
                left -= 1;
            } else {
                // One picture, or a pair, or a set of three.
                let n = if run > 2.4 && rng.chance(0.4) { 3 } else if run > 1.7 && rng.chance(0.4) { 2 } else { 1 };
                let w = min(min(run / (n as f64 + 0.6), (head - foot) * 1.3), if s.rich > 0.5 { 1.1 } else { 0.8 });
                let h = w * rng.range(0.68, 1.25);
                if h > head - foot {
                    continue;
                }
                for i in 0..n {
                    let x = lerp(u - (n as f64 - 1.0) * w * 0.62, u + (n as f64 - 1.0) * w * 0.62, if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 });
                    decor::framed(m, &l, s, x, lerp(foot, head - h, 0.45), w, h, rng);
                }
                left -= 1;
            }
        }
    }
    let _ = (name, f);
}

/// Light by rule: a fitting over the middle of the room for every sixteen
/// square metres, sconces along the walls where the look carries them, and
/// the glow of a candle or a torch in an old service room.
fn lights(m: &mut Model, name: &str, room: &Room, f: &Feel, s: &decor::Scheme, p: &decor::Purse, rng: &mut Rng) {
    let r = room.r;
    let (rw, rd) = (r[2] - r[0], r[3] - r[1]);
    let area = rw * rd;
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    if s.use_ == decor::WET || name == "garage" || name == "store" {
        m.el(Kind::Furniture, "ceiling light");
        m.drum(Mat::Lamp, cx, cy, 0.14, room.z + room.h - 0.04, room.z + room.h - 0.006, 16);
        return;
    }
    let want = limit((area / 16.0 + 0.6).floor(), 1.0, 4.0) as usize;
    let (nx, ny) = if want <= 1 {
        (1, 1)
    } else if want == 2 {
        if rw > rd { (2, 1) } else { (1, 2) }
    } else if want == 3 {
        if rw > rd { (3, 1) } else { (1, 3) }
    } else {
        (2, 2)
    };
    for i in 0..nx {
        for j in 0..ny {
            let x = lerp(r[0] + rw / (nx as f64 * 2.0), r[2] - rw / (nx as f64 * 2.0), if nx == 1 { 0.5 } else { i as f64 / (nx - 1) as f64 });
            let y = lerp(r[1] + rd / (ny as f64 * 2.0), r[3] - rd / (ny as f64 * 2.0), if ny == 1 { 0.5 } else { j as f64 / (ny - 1) as f64 });
            if s.rich > 0.45 && classical(room.look) && room.ceiled && room.h < 3.95 {
                decor::rose(m, x, y, room.z + room.h, limit(min(rw, rd) * 0.1, 0.2, 0.46), s.trim);
            }
            pendant(m, x, y, room.z, room.h, f, room.look, s.rich);
        }
    }
    // Sconces: on the inside walls, about every two and a half metres.
    if (s.rich > 0.45 || olden(room.look)) && room.h > 2.4 && p.can(m, 2) {
        let z = room.z + min(room.h * 0.62, 1.95);
        for q in 0..4 {
            if room.out[q] {
                continue;
            }
            let l = decor::wall(room, q);
            for (a, b) in decor::spans(room, q, 0.3).iter() {
                let n = ((b - a) / 2.6).floor() as usize;
                for i in 0..n {
                    let u = lerp(*a, *b, (i as f64 + 0.5) / n as f64);
                    if olden(room.look) && s.use_ == decor::SERVICE {
                        decor::torch(m, &l, u, z - 0.2);
                    } else {
                        decor::sconce(m, &l, s, u, z);
                    }
                }
            }
        }
    }
    let _ = rng;
}

/// Puts the furniture of one room in its place.
fn place(m: &mut Model, name: &str, room: &mut Room, f: &Feel, s: &decor::Scheme, p: &decor::Purse, rng: &mut Rng) {
    let look = room.look;
    let r = room.r;
    let (z, h) = (room.z, room.h);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let (rw, rd) = (r[2] - r[0], r[3] - r[1]);
    let area = rw * rd;
    let rich = s.rich;
    if crate::chamber::special(m, name, room, f, s, p, rng) {
        return;
    }
    match name {
        "bedroom" | "main bedroom" | "single bedroom" | "chamber" | "loft chamber" | "solar" | "wing room" | "nursery"
        | "study bedroom" | "studio" | "cubiculum" | "guest room" | "bedchamber" | "sky villa" => {
            let w = match name {
                "main bedroom" | "guest room" | "bedchamber" | "sky villa" => 1.8,
                "single bedroom" | "nursery" | "study bedroom" | "cubiculum" => 1.0,
                "bedroom" => if area > 11.0 { 1.6 } else { 1.4 },
                _ => 1.4,
            };
            let tables = if w > 1.2 { 1.02 } else { 0.5 };
            let mut spot = None;
            for side in [tables, 0.0] {
                if spot.is_none() {
                    spot = room.wall(w + side, 2.1, 0.62, false, if w > 1.2 { Side::Middle } else { Side::Corner });
                    if let Some((x, y, q)) = spot {
                        m.check("furnish.bedside", 0.62, 0.6, false);
                        let fr = m.seat(x, y, z, q);
                        let g = m.seat(if w > 1.2 { side / 2.0 } else { side }, 0.0, 0.0, 0);
                        bed(m, w, f, look, rich, h, rng);
                        m.frame = g;
                        if side > 0.0 {
                            let g = m.seat(0.02, 0.0, 0.0, 0);
                            nightstand(m, f, look, rng);
                            m.frame = g;
                            if w > 1.2 {
                                let g = m.seat(w + side - 0.48, 0.0, 0.0, 0);
                                nightstand(m, f, look, rng);
                                m.frame = g;
                            }
                        }
                        if rw > 2.8 && rd > 2.8 && p.can(m, 2) {
                            let e = (w + side) / 2.0;
                            decor::rug(m, [e - w * 0.8, 0.85, e + w * 0.8, 2.65], 0.0, s, rng);
                        }
                        m.frame = fr;
                    }
                }
            }
            if olden(look) || look == Look::Roman {
                by_wall!(m, room, z, 1.15, 0.54, 0.5, false, Side::Corner, chest(m, 1.15, f));
                by_wall!(m, room, z, 0.5, 0.5, 0.35, false, Side::Corner, {
                    m.el(Kind::Furniture, "stool");
                    chair(m, f, 7)
                });
                if area > 14.0 {
                    by_wall!(m, room, z, 0.9, 0.5, 0.45, true, Side::Corner, {
                        m.el(Kind::Furniture, "wash stand");
                        m.cube(f.wood, 0.0, 0.0, 0.76, 0.9, 0.46, 0.82);
                        stand(m, f, f.wood, 0.9, 0.46, 0.76, 0.06, 0.03);
                        decor::vessel(m, 0.3, 0.23, 0.82, 0.22, 1, Mat::Ceramic);
                        decor::vessel(m, 0.62, 0.23, 0.82, 0.26, 0, Mat::Ceramic);
                    });
                }
            } else {
                let lw = limit(area * 0.13, 0.9, 2.6);
                if by_wall!(m, room, z, lw, 0.62, 0.72, true, Side::Corner, wardrobe(m, lw, min(h - 0.12, 2.35), f, look)).is_none() {
                    by_wall!(m, room, z, 0.9, 0.62, 0.55, true, Side::Corner, wardrobe(m, 0.9, min(h - 0.12, 2.2), f, look));
                }
                if area > 10.0 {
                    by_wall!(m, room, z, 1.0, 0.54, 0.48, false, Side::Corner, drawers(m, 1.0, 0.95, f));
                    m.check("furnish.reach", 0.48, 0.45, false);
                }
                if name == "study bedroom" || name == "studio" || area > 13.0 {
                    by_wall!(m, room, z, 1.3, 0.72, 0.78, false, Side::Window, desk(m, 1.3, f, look, rng));
                }
                if area > 15.0 {
                    by_wall!(m, room, z, 0.86, 0.88, 0.45, false, Side::Corner, armchair(m, f, rich > 0.6));
                }
                if area > 24.0 && rich > 0.5 {
                    by_wall!(m, room, z, 0.74, 1.74, 0.45, false, Side::Corner, chaise(m, f));
                }
            }
            if name == "solar" || name == "bedchamber" {
                by_wall!(m, room, z, 2.2, 0.85, 0.95, true, Side::Middle, fireplace(m, f, look, h, rich, rng));
            }
            if area > 9.0 && p.can(m, 2) {
                by_wall!(m, room, z, 0.5, 0.5, 0.3, false, Side::Corner, plant(m, f, 0.25, 0.25, 0.0, 1.1, rng.below(4) as u8));
            }
        }
        "living room" | "great room" | "family room" | "drawing room" | "common room" | "reception" | "salon"
        | "reception hall" | "hearth room" | "lounge" | "ballroom"
            if !olden(look) && look != Look::Chinese && look != Look::Japanese =>
        {
            let w = limit(max(rw, rd) * 0.42, 1.7, 2.9);
            // The sofa, its rug and its table are one group.
            let deep = min(rw, rd);
            let reach = if deep > 3.7 { 2.95 } else { 2.35 };
            let mut placed = room.wall(w, reach, 0.35, false, Side::Middle);
            if placed.is_none() {
                placed = room.wall(1.7, 2.2, 0.3, false, Side::Corner);
            }
            if let Some((x, y, q)) = placed {
                let fr = m.seat(x, y, z, q);
                sofa(m, w, f, look);
                if p.can(m, 1) {
                    decor::rug(m, [-0.2, 0.5, w + 0.2, 2.45], 0.0, s, rng);
                }
                let g = m.seat(w / 2.0 - 0.58, 1.3, 0.0, 0);
                coffee_table(m, 1.16, 0.64, f, rng);
                m.frame = g;
                if reach > 2.5 && w > 1.9 {
                    let g = m.seat(w * 0.32 + 0.43, 2.9, 0.0, 2);
                    armchair(m, f, rich > 0.6 && classical(look));
                    m.frame = g;
                    m.check("furnish.talk", 2.9 - 0.9, 2.7, true);
                    if w > 2.3 {
                        let g = m.seat(w * 0.68 + 0.43, 2.9, 0.0, 2);
                        armchair(m, f, rich > 0.6 && classical(look));
                        m.frame = g;
                    }
                } else if deep > 2.9 {
                    let g = m.seat(w * 0.5 - 0.3, 2.1, 0.0, 0);
                    ottoman(m, f, 0.6, 0.5);
                    m.frame = g;
                }
                m.frame = fr;
            }
            if classical(look) || area > 32.0 {
                by_wall!(m, room, z, 1.75, 0.45, 0.85, true, Side::Middle, fireplace(m, f, look, h, rich, rng));
            }
            if modernish(look) && name != "reception" && name != "ballroom" && rng.chance(0.75) {
                by_wall!(m, room, z, 2.1, 0.46, 0.65, true, Side::Middle, television(m, 2.1, f));
            }
            if name == "reception" {
                by_wall!(m, room, z, 2.6, 1.6, 0.7, false, Side::Middle, {
                    m.el(Kind::Furniture, "reception desk");
                    m.cube(f.wood, 0.0, 0.9, 0.0, 2.6, 1.5, 1.08);
                    m.cube(f.stone, -0.03, 0.85, 1.08, 2.63, 1.55, 1.13);
                    m.cube(f.stone, 0.0, 0.86, 0.0, 2.6, 0.9, 1.0);
                    let g = m.seat(1.0, 0.25, 0.0, 0);
                    chair(m, f, 3);
                    m.frame = g;
                });
            }
            if area > 28.0 {
                let si = limit(area / 14.0, 1.4, 3.0);
                if name == "great room" || name == "common room" || name == "ballroom" {
                    if let Some((x, y)) = room.middle(si, 1.0, 0.76) {
                        let kept = m.mark();
                        let fr = m.seat(x, y, z, 0);
                        dining(m, si, 1.0, f, look, true, rng);
                        m.frame = fr;
                        m.check("furnish.route", 0.76, 0.3, false);
                        room.settle(m, &kept, 0.0, 0);
                    }
                }
                if by_wall!(m, room, z, w, 1.02, 0.85, false, Side::Middle, sofa(m, w, f, look)).is_some() && (name == "common room" || name == "drawing room") {
                    by_wall!(m, room, z, 0.86, 0.88, 0.45, false, Side::Corner, armchair(m, f, false));
                }
            }
            if area > 18.0 || rich > 0.55 {
                let sw = limit(max(rw, rd) * 0.3, 0.9, 1.9);
                by_wall!(m, room, z, sw, 0.34, 0.55, true, Side::Corner, shelves(m, sw, min(h - 0.3, 2.2), f, look, rng));
            }
            if area > 20.0 {
                by_wall!(m, room, z, 1.5, 0.5, 0.48, false, Side::Middle, sideboard(m, 1.5, f, look, rng));
            }
            if p.can(m, 2) {
                by_wall!(m, room, z, 0.52, 0.52, 0.3, false, Side::Corner, plant(m, f, 0.26, 0.26, 0.0, 1.7, rng.below(4) as u8));
                by_wall!(m, room, z, 0.4, 0.4, 0.3, false, Side::Corner, {
                    m.el(Kind::Furniture, "floor lamp");
                    if modernish(look) {
                        m.lathe(f.metal, 0.2, 0.2, &[(0.0, 0.0), (0.17, 0.012), (0.02, 0.03), (0.02, 1.5)], 14, 0.0, TAU, 2);
                        m.lathe(Mat::Lamp, 0.2, 0.2, &[(0.2, 1.5), (0.16, 1.76)], 16, 0.0, TAU, 1);
                    } else {
                        lamp(m, 0.2, 0.2, 0.0, true);
                    }
                });
                if area > 26.0 {
                    by_wall!(m, room, z, 0.52, 0.52, 0.3, false, Side::Corner, plant(m, f, 0.26, 0.26, 0.0, 1.2, rng.below(4) as u8));
                }
            }
        }
        "dining room" | "breakfast room" | "kitchen diner" => {
            if name == "kitchen diner" {
                let l = limit(max(rw, rd) - 1.4, 2.4, 4.2);
                by_wall!(m, room, z, l, 0.66, 0.95, true, Side::Corner, kitchen_run(m, l, f, look, true));
                by_wall!(m, room, z, 0.72, 0.72, 0.8, true, Side::Corner, fridge(m));
            }
            let l = limit(max(rw, rd) - 2.2, 1.2, 3.0);
            let turn = rd > rw;
            let (a, b) = if turn { (0.98, l) } else { (l, 0.98) };
            let mut spot = room.middle(a, b, 0.78);
            if spot.is_none() {
                spot = room.middle(a, b, 0.5);
            }
            if let Some((x, y)) = spot {
                let kept = m.mark();
                let fr = m.seat(if turn { x + 0.98 } else { x }, y, z, if turn { 1 } else { 0 });
                dining(m, l, 0.98, f, look, true, rng);
                m.frame = fr;
                room.settle(m, &kept, 0.0, 0);
            }
            by_wall!(m, room, z, 1.5, 0.5, 0.45, false, Side::Middle, sideboard(m, 1.5, f, look, rng));
            if area > 16.0 && rich > 0.45 {
                by_wall!(m, room, z, 1.75, 0.45, 0.8, true, Side::Middle, fireplace(m, f, look, h, rich, rng));
            }
            if p.can(m, 2) {
                by_wall!(m, room, z, 0.5, 0.5, 0.3, false, Side::Corner, plant(m, f, 0.25, 0.25, 0.0, 1.4, rng.below(4) as u8));
            }
        }
        "kitchen" | "shared kitchen" => {
            let l = limit(max(rw, rd) - 0.8, 1.8, 4.8);
            let mut ok = false;
            for k in [l, l * 0.8, l * 0.62, 1.8] {
                if !ok {
                    ok = by_wall!(m, room, z, k, 0.66, 0.98, true, Side::Corner, kitchen_run(m, k, f, look, true)).is_some();
                }
            }
            by_wall!(m, room, z, 0.72, 0.72, 0.72, true, Side::Corner, fridge(m));
            if name == "shared kitchen" {
                by_wall!(m, room, z, 2.4, 0.66, 0.98, true, Side::Corner, kitchen_run(m, 2.4, f, look, true));
            }
            let w = limit(max(rw, rd) * 0.45, 1.3, 2.6);
            let turn = rd > rw;
            let (a, b) = if turn { (1.2, w) } else { (w, 1.2) };
            if area > 11.0 {
                if let Some((x, y)) = room.middle(a, b, 0.98) {
                    let kept = m.mark();
                    let fr = m.seat(if turn { x + 1.2 } else { x }, y, z, if turn { 1 } else { 0 });
                    island(m, w, f);
                    m.frame = fr;
                    pendant(m, x + a / 2.0, y + b / 2.0, z, h, f, look, s.rich);
                } else if let Some((x, y)) = room.middle(a, b, 0.64) {
                    let kept = m.mark();
                    let fr = m.seat(if turn { x + 1.2 } else { x }, y, z, if turn { 1 } else { 0 });
                    island(m, w, f);
                    m.frame = fr;
                    room.settle(m, &kept, 0.0, 0);
                    room.settle(m, &kept, 0.0, 0);
                }
            } else {
                by_wall!(m, room, z, 0.82, 0.92, 0.5, false, Side::Corner, {
                    m.el(Kind::Furniture, "small table");
                    slab_top(m, f.wood, f, 0.0, 0.0, 0.82, 0.62, 0.75, 0.03);
                    stand(m, f, f.wood, 0.82, 0.62, 0.72, 0.05, 0.03);
                });
            }
        }
        "bathroom" | "en suite" | "toilet" | "spa" | "cloakroom" | "garderobe" => {
            m.el(Kind::Partition, "wall tiles");
            tiles(m, room, if h > 2.2 { 2.1 } else { h });
            if name == "garderobe" {
                by_wall!(m, room, z, 0.8, 0.6, 0.5, false, Side::Corner, {
                    m.el(Kind::Furniture, "garderobe seat");
                    m.cube(f.stone, 0.0, 0.0, 0.0, 0.8, 0.58, 0.46);
                    m.lathe(Mat::Screen, 0.4, 0.3, &[(0.16, 0.455), (0.16, 0.46)], 16, 0.0, TAU, 2);
                    m.cube(f.wood, 0.03, 0.03, 0.46, 0.77, 0.55, 0.5);
                });
                by_wall!(m, room, z, 0.5, 0.42, 0.4, false, Side::Corner, {
                    m.el(Kind::Furniture, "ewer and basin");
                    m.cube(f.wood, 0.0, 0.0, 0.72, 0.5, 0.4, 0.78);
                    stand(m, f, f.wood, 0.5, 0.4, 0.72, 0.05, 0.02);
                    decor::vessel(m, 0.17, 0.2, 0.78, 0.2, 1, Mat::Ceramic);
                    decor::vessel(m, 0.37, 0.2, 0.78, 0.26, 0, Mat::Ceramic);
                });
                return;
            }
            by_wall!(m, room, z, 0.42, 0.7, 0.5, false, Side::Corner, toilet(m));
            let mut w = limit(max(rw, rd) * 0.45, 0.5, 1.6);
            if name == "toilet" || name == "cloakroom" {
                w = 0.45;
            }
            if by_wall!(m, room, z, w, 0.5, 0.55, true, Side::Middle, vanity(m, w, f, rng)).is_none() {
                by_wall!(m, room, z, 0.45, 0.5, 0.35, false, Side::Corner, vanity(m, 0.45, f, rng));
            }
            let mut have = false;
            if name == "bathroom" || name == "spa" || area > 6.5 {
                have = by_wall!(m, room, z, 1.7, 0.78, 0.5, false, Side::Corner, tub(m, 1.7, f, classical(look) && rich > 0.5)).is_some();
            }
            if name != "toilet" && name != "cloakroom" && (!have || area > 6.0) {
                by_wall!(m, room, z, 0.94, 0.94, 0.45, true, Side::Corner, shower(m, 0.94, 0.94, h));
            }
            if name == "spa" {
                by_wall!(m, room, z, 1.9, 0.6, 0.5, false, Side::Corner, {
                    m.el(Kind::Furniture, "steam bench");
                    m.cube(f.wood, 0.0, 0.0, 0.42, 1.9, 0.58, 0.48);
                    m.cube(f.wood, 0.0, 0.0, 0.0, 1.9, 0.08, 0.42);
                    for k in 0..5 {
                        m.cube(f.wood, 0.0, 0.0, 0.62 + k as f64 * 0.14, 1.9, 0.05, 0.69 + k as f64 * 0.14);
                    }
                });
                if area > 14.0 {
                    if let Some((x, y)) = room.middle(min(rw - 1.8, 3.0), min(rd - 1.8, 2.0), 0.9) {
                        let kept = m.mark();
                        m.el(Kind::Slab, "plunge pool");
                        let (w2, d2) = (min(rw - 1.8, 3.0), min(rd - 1.8, 2.0));
                        m.cube(f.stone, x, y, z, x + w2, y + d2, z + 0.16);
                        m.quad(Mat::Water, p3(x + 0.2, y + 0.2, z + 0.14), p3(x + w2 - 0.2, y + 0.2, z + 0.14), p3(x + w2 - 0.2, y + d2 - 0.2, z + 0.14), p3(x + 0.2, y + d2 - 0.2, z + 0.14));
                        room.settle(m, &kept, 0.0, 0);
                    }
                }
                by_wall!(m, room, z, 0.8, 1.9, 0.4, false, Side::Corner, {
                    m.el(Kind::Furniture, "lounger");
                    m.cube(f.wood, 0.05, 0.1, 0.3, 0.75, 1.8, 0.36);
                    stand(m, f, f.wood, 0.8, 1.9, 0.3, 0.05, 0.05);
                    soft(m, Mat::Linen, p3(0.07, 0.12, 0.34), p3(0.73, 1.3, 0.44), 0.04, 0.02);
                    let g = m.seat(0.07, 1.3, 0.3, 0);
                    soft(m, Mat::Linen, p3(0.0, 0.0, 0.0), p3(0.66, 0.5, 0.36), 0.04, 0.0);
                    m.frame = g;
                });
            }
        }
        "study" | "library" | "music room" | "study room" | "tablinum" | "office" | "workroom" => {
            if name == "music room" {
                let grand = area > 26.0 && rich > 0.5;
                by_wall!(m, room, z, if grand { 1.6 } else { 1.52 }, if grand { 2.4 } else { 0.72 }, 0.72, true, Side::Middle, piano(m, grand, f));
                by_wall!(m, room, z, 1.95, 1.02, 0.75, false, Side::Middle, sofa(m, 1.95, f, look));
                for _ in 0..2 {
                    by_wall!(m, room, z, 0.5, 0.5, 0.35, false, Side::Corner, {
                        m.el(Kind::Furniture, "music stand");
                        m.lathe(f.metal, 0.25, 0.25, &[(0.0, 0.0), (0.2, 0.014), (0.02, 0.04), (0.02, 1.0)], 10, 0.0, TAU, 2);
                        m.cube(f.metal, 0.03, 0.22, 1.0, 0.47, 0.26, 1.3);
                    });
                }
            } else if name == "study room" || name == "office" || name == "workroom" {
                let n = limit((area / 9.0).floor(), 1.0, 4.0) as usize;
                for _ in 0..n {
                    if let Some((x, y)) = room.middle(1.9, 0.98, 0.76) {
                        let kept = m.mark();
                        let fr = m.seat(x, y, z, 0);
                        dining(m, 1.9, 0.98, f, look, false, rng);
                        m.frame = fr;
                        room.settle(m, &kept, 0.0, 0);
                    }
                }
            } else {
                by_wall!(m, room, z, 1.55, 0.72, 0.82, false, Side::Window, desk(m, 1.55, f, look, rng));
            }
            let l = limit(max(rw, rd) - 1.6, 0.9, 3.8);
            for k in [l, l * 0.6, 0.9] {
                by_wall!(m, room, z, k, 0.34, 0.58, true, Side::Corner, shelves(m, k, min(h - 0.25, 2.5), f, look, rng));
            }
            by_wall!(m, room, z, 0.86, 0.88, 0.45, false, Side::Corner, armchair(m, f, classical(look) && rich > 0.5));
            if name == "library" || name == "study" {
                if area > 13.0 {
                    by_wall!(m, room, z, 0.6, 0.6, 0.4, false, Side::Corner, {
                        m.el(Kind::Furniture, "globe");
                        let cc = 0.3;
                        for k in 0..3 {
                            let a = k as f64 / 3.0 * TAU;
                            m.bar(f.wood, p3(cc + 0.14 * cos(a), cc + 0.14 * sin(a), 0.0), p3(cc, cc, 0.56), 0.035, 0.035);
                        }
                        m.lathe(f.metal, cc, cc, &[(0.22, 0.56), (0.225, 0.572), (0.2, 0.58)], 18, 0.0, TAU, 2);
                        m.dome(Mat::GlazedTile, cc, cc, 0.6, 0.2, 0.0, 14);
                        m.lathe(Mat::GlazedTile, cc, cc, &[(0.0, 0.6 - 0.2), (0.2, 0.6)], 14, 0.0, TAU, 1);
                    });
                }
                if area > 16.0 && rich > 0.45 {
                    by_wall!(m, room, z, 0.52, 0.52, 0.4, false, Side::Corner, {
                        m.el(Kind::Furniture, "telescope");
                        let cc = 0.26;
                        for k in 0..3 {
                            let a = k as f64 / 3.0 * TAU + 0.4;
                            m.bar(f.wood, p3(cc + 0.2 * cos(a), cc + 0.2 * sin(a), 0.0), p3(cc, cc, 0.95), 0.03, 0.03);
                        }
                        m.lathe(f.metal, cc, cc, &[(0.05, 0.95), (0.05, 1.05)], 8, 0.0, TAU, 2);
                        m.bar(f.metal, p3(cc, cc - 0.22, 0.78), p3(cc, cc + 0.3, 1.32), 0.08, 0.08);
                        m.bar(f.metal, p3(cc, cc + 0.3, 1.32), p3(cc, cc + 0.42, 1.44), 0.055, 0.055);
                    });
                }
            }
            if p.can(m, 2) {
                by_wall!(m, room, z, 0.5, 0.5, 0.3, false, Side::Corner, plant(m, f, 0.25, 0.25, 0.0, 1.3, rng.below(4) as u8));
            }
        }
        "hall" | "landing" | "vestibule" | "genkan" | "gatehouse" | "fauces" | "gallery" | "corridor" | "cross passage" | "entry" | "lobby" => {
            if !olden(look) {
                by_wall!(m, room, z, 1.0, 0.36, 0.78, false, Side::Middle, {
                    m.el(Kind::Furniture, "console");
                    slab_top(m, if rich > 0.5 { f.stone } else { f.wood }, f, 0.0, 0.0, 1.0, 0.34, 0.8, 0.03);
                    stand(m, f, if modernish(look) { f.metal } else { f.wood }, 1.0, 0.34, 0.77, 0.04, 0.02);
                    m.cube(if rich > 0.5 { Mat::Gold } else { f.wood }, 0.14, 0.01, 1.05, 0.86, 0.035, 1.9);
                    m.cube(Mat::Mirror, 0.175, 0.035, 1.085, 0.825, 0.04, 1.865);
                    decor::vessel(m, 0.22, 0.17, 0.8, 0.26, 0, Mat::Ceramic);
                    sprig(m, 0.22, 0.17, 1.04, 0.2);
                    decor::books(m, 0.62, 0.86, 0.06, 0.8, 0.07, rng);
                });
            } else {
                by_wall!(m, room, z, 1.15, 0.54, 0.5, false, Side::Corner, chest(m, 1.15, f));
                for _ in 0..2 {
                    by_wall!(m, room, z, 0.5, 0.42, 0.35, false, Side::Corner, {
                        m.el(Kind::Furniture, "bench");
                        m.cube(f.wood, 0.0, 0.0, 0.42, 0.5, 0.4, 0.48);
                        stand(m, f, f.wood, 0.5, 0.4, 0.42, 0.07, 0.03);
                    });
                }
            }
            if area > 7.0 && p.can(m, 2) {
                by_wall!(m, room, z, 0.5, 0.5, 0.3, false, Side::Corner, plant(m, f, 0.25, 0.25, 0.0, 1.6, rng.below(4) as u8));
            }
        }
        "utility room" | "laundry" => {
            let n = limit(area / 3.5, 1.0, 6.0) as usize;
            for _ in 0..n {
                by_wall!(m, room, z, 0.62, 0.62, 0.62, false, Side::Corner, washer(m));
            }
            by_wall!(m, room, z, 1.2, 0.66, 0.62, true, Side::Corner, kitchen_run(m, 1.2, f, look, false));
            by_wall!(m, room, z, 0.9, 0.4, 0.45, true, Side::Corner, {
                m.el(Kind::Furniture, "airer");
                for x in [0.02, 0.86] {
                    m.cube(f.metal, x, 0.0, 0.0, x + 0.03, 0.36, 1.9);
                }
                for k in 0..5 {
                    let zz = 0.9 + k as f64 * 0.2;
                    m.cube(f.metal, 0.02, 0.1, zz, 0.89, 0.13, zz + 0.025);
                }
                decor::cloth_over(m, Mat::Linen, p3(0.1, 0.115, 1.5), p3(0.5, 0.115, 1.5), 0.5, 4);
            });
        }
        "pantry" | "store" | "wine cellar" | "buttery" | "medieval pantry" => {
            if name == "buttery" || name == "wine cellar" {
                for _ in 0..4 {
                    by_wall!(m, room, z, 0.74, 0.74, 0.35, false, Side::Corner, barrel(m, 0.37, 0.37, 0.34, 0.95));
                }
                for _ in 0..2 {
                    by_wall!(m, room, z, min(1.6, max(rw, rd) - 0.4), 0.42, 0.5, true, Side::Corner, {
                        m.el(Kind::Furniture, "wine rack");
                        let w = min(1.6, max(rw, rd) - 0.4);
                        let rows = max(3.0, ((min(h, 2.2) - 0.3) / 0.2).floor()) as usize;
                        let cols = max(3.0, (w / 0.16).floor()) as usize;
                        for i in 0..cols + 1 {
                            let x = w * i as f64 / cols as f64;
                            m.cube(f.wood, x - 0.012, 0.0, 0.12, x + 0.012, 0.4, 0.12 + rows as f64 * 0.2);
                        }
                        for k in 0..rows + 1 {
                            let zz = 0.12 + k as f64 * 0.2;
                            m.cube(f.wood, 0.0, 0.0, zz - 0.012, w, 0.4, zz + 0.012);
                        }
                        for k in 0..rows {
                            for i in 0..cols {
                                if rng.chance(0.72) {
                                    let x = w * (i as f64 + 0.5) / cols as f64;
                                    let zz = 0.12 + k as f64 * 0.2 + 0.075;
                                    m.lathe(Mat::GlazedTile, x, 0.0, &[(0.0, 0.0), (0.0, 0.0)], 3, 0.0, TAU, 1);
                                    m.bar(Mat::GlazedTile, p3(x, 0.06, zz), p3(x, 0.3, zz), 0.07, 0.07);
                                    m.bar(Mat::GlazedTile, p3(x, 0.3, zz), p3(x, 0.38, zz), 0.03, 0.03);
                                }
                            }
                        }
                    });
                }
            }
            for _ in 0..2 {
                by_wall!(m, room, z, min(1.3, max(rw, rd) - 0.3), 0.42, 0.5, true, Side::Corner, {
                    m.el(Kind::Furniture, "shelving");
                    let w = min(1.3, max(rw, rd) - 0.3);
                    for k in 0..5 {
                        let zz = 0.25 + k as f64 * 0.42;
                        m.cube(Mat::Timber, 0.0, 0.0, zz, w, 0.38, zz + 0.03);
                        if k < 4 {
                            for i in 0..5 {
                                let x = w * (i as f64 + 0.5) / 5.0;
                                decor::vessel(m, x, 0.2, zz + 0.03, 0.22, ((i + k) % 6) as u8, if (i + k) % 2 == 0 { Mat::Ceramic } else { Mat::ClayTile });
                            }
                        }
                    }
                    for x in [0.0, w - 0.04] {
                        m.cube(Mat::Timber, x, 0.0, 0.0, x + 0.04, 0.38, 2.0);
                    }
                });
            }
            if olden(look) {
                by_wall!(m, room, z, 1.2, 0.5, 0.4, false, Side::Corner, {
                    m.el(Kind::Furniture, "salting table");
                    m.cube(Mat::Timber, 0.0, 0.0, 0.8, 1.2, 0.48, 0.86);
                    stand(m, f, Mat::Timber, 1.2, 0.48, 0.8, 0.08, 0.04);
                    decor::food(m, 0.6, 0.24, 0.86, rng);
                });
            }
        }
        "wardrobe" => {
            for _ in 0..2 {
                let l = max(0.9, max(rw, rd) - 0.4);
                by_wall!(m, room, z, l, 0.62, 0.62, true, Side::Corner, wardrobe(m, l, min(h - 0.12, 2.35), f, look));
            }
            by_wall!(m, room, z, 1.0, 0.54, 0.48, false, Side::Corner, drawers(m, 1.0, 0.9, f));
            if area > 7.0 {
                by_wall!(m, room, z, 0.5, 0.5, 0.35, false, Side::Corner, {
                    m.el(Kind::Furniture, "stool");
                    chair(m, f, 7)
                });
            }
        }
        "garage" => {
            if let Some((x, y)) = room.middle(1.9, 4.55, 0.3) {
                let kept = m.mark();
                let fr = m.seat(x + 0.04, y, z, 0);
                car(m, Mat::CarPaint);
                m.frame = fr;
            } else if let Some((x, y)) = room.middle(4.55, 1.9, 0.3) {
                let kept = m.mark();
                let fr = m.seat(x + 4.55, y + 0.04, z, 1);
                car(m, Mat::CarPaint);
                m.frame = fr;
                room.settle(m, &kept, 0.0, 0);
                room.settle(m, &kept, 0.0, 0);
            }
            by_wall!(m, room, z, min(2.2, max(rw, rd) - 0.5), 0.7, 0.4, true, Side::Corner, {
                let w = min(2.2, max(rw, rd) - 0.5);
                m.el(Kind::Furniture, "work bench");
                m.cube(Mat::Timber, 0.0, 0.0, 0.84, w, 0.66, 0.92);
                m.cube(Mat::Steel, 0.04, 0.04, 0.0, 0.1, 0.62, 0.84);
                m.cube(Mat::Steel, w - 0.1, 0.04, 0.0, w - 0.04, 0.62, 0.84);
                m.cube(Mat::Steel, 0.04, 0.1, 0.2, w - 0.04, 0.16, 0.26);
                m.el(Kind::Furniture, "tool board");
                m.cube(Mat::Timber, 0.0, 0.0, 1.1, w, 0.02, 1.9);
                for i in 0..12 {
                    let x = w * (i as f64 + 0.5) / 12.0;
                    let k = i % 4;
                    if k == 0 {
                        m.cube(Mat::DarkMetal, x - 0.012, 0.02, 1.2, x + 0.012, 0.035, 1.5);
                        m.cube(Mat::Timber, x - 0.02, 0.02, 1.5, x + 0.02, 0.04, 1.62);
                    } else if k == 1 {
                        m.cube(Mat::DarkMetal, x - 0.055, 0.02, 1.3, x + 0.055, 0.032, 1.34);
                        m.cube(Mat::Timber, x - 0.012, 0.02, 1.34, x + 0.012, 0.038, 1.52);
                    } else if k == 2 {
                        m.lathe(Mat::Chrome, x, 0.03, &[(0.025, 1.24), (0.025, 1.46)], 8, 0.0, TAU, 2);
                    } else {
                        m.cube(Mat::Steel, x - 0.03, 0.02, 1.26, x + 0.03, 0.034, 1.56);
                    }
                }
            });
            for _ in 0..2 {
                by_wall!(m, room, z, 0.5, 0.5, 0.3, false, Side::Corner, {
                    m.el(Kind::Furniture, "tyres");
                    for k in 0..3 {
                        m.lathe(Mat::Rubber, 0.25, 0.25, &[(0.12, 0.02 + k as f64 * 0.21), (0.32, 0.04 + k as f64 * 0.21), (0.32, 0.19 + k as f64 * 0.21), (0.12, 0.21 + k as f64 * 0.21)], 16, 0.0, TAU, 2);
                    }
                });
            }
        }
        "home cinema" | "cinema" => {
            by_wall!(m, room, z, min(3.2, rw - 0.4), 0.3, 0.9, true, Side::Middle, {
                m.el(Kind::Furniture, "screen");
                let w = min(3.2, rw - 0.4);
                m.cube(Mat::DarkMetal, 0.0, 0.0, 0.7, w, 0.08, 0.76);
                m.cube(Mat::Screen, 0.03, 0.06, 0.76, w - 0.03, 0.075, min(h - 0.4, 2.5));
                m.cube(Mat::DarkMetal, 0.0, 0.0, min(h - 0.4, 2.5), w, 0.08, min(h - 0.34, 2.56));
                for x in [-0.22, w + 0.04] {
                    m.cube(Mat::Felt, x, 0.0, 0.1, x + 0.18, 0.22, 1.9);
                }
            });
            let rows = limit((rd / 1.5).floor(), 1.0, 3.0) as usize;
            for k in 0..rows {
                if let Some((x, y)) = room.middle(min(2.6, rw - 0.8), 1.0, 0.45) {
                    let kept = m.mark();
                    let fr = m.seat(x, y, z + k as f64 * 0.0, 0);
                    sofa(m, min(2.6, rw - 0.8), f, look);
                    m.frame = fr;
                    room.settle(m, &kept, 0.0, 0);
                }
            }
            if p.can(m, 2) {
                for _ in 0..2 {
                    by_wall!(m, room, z, 0.4, 0.3, 0.0, true, Side::Corner, {
                        m.el(Kind::Furniture, "wall light");
                        m.lathe(Mat::Lamp, 0.2, 0.12, &[(0.1, 1.5), (0.14, 1.9)], 10, 0.0, TAU, 1);
                    });
                }
            }
        }
        "gym" => {
            for _ in 0..3 {
                by_wall!(m, room, z, 0.92, 1.9, 0.45, false, Side::Window, {
                    m.el(Kind::Furniture, "treadmill");
                    m.cube(Mat::DarkMetal, 0.05, 0.2, 0.06, 0.87, 1.85, 0.2);
                    m.cube(Mat::Rubber, 0.17, 0.25, 0.2, 0.75, 1.83, 0.21);
                    m.bar(Mat::DarkMetal, p3(0.1, 0.3, 0.2), p3(0.1, 0.1, 1.3), 0.05, 0.05);
                    m.bar(Mat::DarkMetal, p3(0.82, 0.3, 0.2), p3(0.82, 0.1, 1.3), 0.05, 0.05);
                    m.cube(Mat::Screen, 0.1, 0.05, 1.25, 0.82, 0.12, 1.55);
                });
            }
            by_wall!(m, room, z, 1.8, 0.42, 0.85, true, Side::Middle, {
                m.el(Kind::Furniture, "weights");
                for k in 0..3 {
                    let zz = 0.3 + k as f64 * 0.35;
                    m.cube(Mat::DarkMetal, 0.0, 0.0, zz, 1.8, 0.35, zz + 0.04);
                    for i in 0..7 {
                        let x = 0.15 + i as f64 * 0.25;
                        soft(m, Mat::Rubber, p3(x - 0.05, 0.03, zz + 0.05), p3(x + 0.05, 0.12, zz + 0.17), 0.02, 0.0);
                        soft(m, Mat::Rubber, p3(x - 0.05, 0.24, zz + 0.05), p3(x + 0.05, 0.33, zz + 0.17), 0.02, 0.0);
                        m.bar(Mat::Chrome, p3(x, 0.1, zz + 0.11), p3(x, 0.26, zz + 0.11), 0.028, 0.028);
                    }
                }
            });
            by_wall!(m, room, z, min(2.4, rw - 0.4), 0.06, 0.0, true, Side::Middle, {
                m.el(Kind::Furniture, "mirror wall");
                let w = min(2.4, rw - 0.4);
                m.cube(Mat::Mirror, 0.0, 0.0, 0.3, w, 0.02, min(h - 0.3, 2.3));
            });
            if area > 20.0 {
                if let Some((x, y)) = room.middle(1.9, 0.9, 0.5) {
                    let kept = m.mark();
                    let fr = m.seat(x, y, z, 0);
                    m.el(Kind::Furniture, "bench press");
                    m.cube(Mat::DarkMetal, 0.85, 0.1, 0.0, 1.05, 0.8, 0.1);
                    m.cube(Mat::DarkMetal, 0.9, 0.3, 0.1, 1.0, 0.6, 0.42);
                    soft(m, Mat::Rubber, p3(0.78, 0.2, 0.42), p3(1.12, 0.74, 0.5), 0.03, 0.0);
                    for x2 in [0.1, 1.76] {
                        m.cube(Mat::DarkMetal, x2 - 0.05, 0.3, 0.0, x2 + 0.05, 0.6, 1.05);
                    }
                    m.bar(Mat::Chrome, p3(0.0, 0.45, 1.05), p3(1.9, 0.45, 1.05), 0.03, 0.03);
                    for x2 in [0.22, 1.64] {
                        m.lathe(Mat::Rubber, x2, 0.45, &[(0.03, 1.05), (0.24, 1.05), (0.24, 1.09), (0.03, 1.09)], 14, 0.0, TAU, 2);
                    }
                    m.frame = fr;
                    room.settle(m, &kept, 0.0, 0);
                }
            }
        }
        "playroom" => {
            by_wall!(m, room, z, 1.4, 0.34, 0.55, true, Side::Corner, shelves(m, 1.4, 1.15, f, look, rng));
            if p.can(m, 1) {
                decor::rug(m, [cx - 1.0, cy - 0.7, cx + 1.0, cy + 0.7], z, s, rng);
            }
            m.el(Kind::Furniture, "toys");
            for i in 0..9 {
                let (x, y) = (cx + rng.range(-0.8, 0.8), cy + rng.range(-0.5, 0.5));
                let k = [Mat::RedPaint, Mat::Crop, Mat::GlazedTile, Mat::SignBlue][i % 4];
                m.cube(k, x, y, z + 0.018, x + 0.12, y + 0.12, z + 0.138);
            }
            by_wall!(m, room, z, 0.9, 0.62, 0.6, false, Side::Window, {
                m.el(Kind::Furniture, "play table");
                slab_top(m, f.wood, f, 0.0, 0.0, 0.9, 0.6, 0.52, 0.03);
                stand(m, f, f.wood, 0.9, 0.6, 0.49, 0.05, 0.03);
                for x in [0.1, 0.56] {
                    let g = m.seat(x, 0.9, 0.0, 2);
                    m.el(Kind::Furniture, "child's chair");
                    m.cube(f.wood, 0.0, 0.0, 0.27, 0.3, 0.3, 0.31);
                    stand(m, f, f.wood, 0.3, 0.3, 0.27, 0.035, 0.02);
                    m.cube(f.wood, 0.0, 0.0, 0.31, 0.3, 0.04, 0.6);
                    m.frame = g;
                }
            });
        }
        "hearth room" | "living room" | "great room" if olden(look) => {
            let l = limit(max(rw, rd) * 0.45, 1.6, 4.4);
            let turn = rd > rw;
            if let Some((x, y)) = room.middle(1.4, 1.1, 0.72) {
                let kept = m.mark();
                let fr = m.seat(x + 0.7, y + 0.55, z, 0);
                hearth(m, 0.0, 0.0);
                m.frame = fr;
                room.settle(m, &kept, 0.0, 0);
            }
            let (a, b) = if turn { (1.7, l) } else { (l, 1.7) };
            if let Some((x, y)) = room.middle(a, b, 0.5) {
                let kept = m.mark();
                let fr = m.seat(if turn { x + 1.28 } else { x }, if turn { y } else { y + 0.42 }, z, if turn { 1 } else { 0 });
                dining(m, l, 0.88, f, look, true, rng);
                m.frame = fr;
                room.settle(m, &kept, 0.0, 0);
            }
            by_wall!(m, room, z, 1.15, 0.54, 0.4, false, Side::Corner, chest(m, 1.15, f));
            by_wall!(m, room, z, 1.6, 0.52, 0.5, true, Side::Corner, dresser(m, 1.6, min(h - 0.3, 2.2), f, rng));
            by_wall!(m, room, z, 0.74, 0.74, 0.35, false, Side::Corner, barrel(m, 0.37, 0.37, 0.32, 0.88));
            if area > 24.0 {
                by_wall!(m, room, z, 0.5, 0.5, 0.35, false, Side::Corner, {
                    m.el(Kind::Furniture, "stool");
                    chair(m, f, 7)
                });
            }
        }
        "medieval kitchen" | "castle kitchen" | "culina" => {
            by_wall!(m, room, z, 2.2, 0.85, 1.1, true, Side::Middle, fireplace(m, f, Look::Medieval, h, rich, rng));
            if let Some((x, y)) = room.middle(min(1.8, rw - 1.4), 0.78, 0.6) {
                let kept = m.mark();
                let fr = m.seat(x, y, z, 0);
                block_table(m, min(1.8, rw - 1.4), f, rng);
                m.frame = fr;
                if h > 2.6 {
                    pot_rack(m, x + min(1.8, rw - 1.4) / 2.0, y + 0.36, z + h, min(1.6, rw - 1.6), f, rng);
                }
                room.settle(m, &kept, 0.0, 0);
            }
            by_wall!(m, room, z, 1.6, 0.54, 0.5, true, Side::Corner, dresser(m, 1.6, min(h - 0.3, 2.2), f, rng));
            for _ in 0..2 {
                by_wall!(m, room, z, 0.74, 0.74, 0.3, false, Side::Corner, barrel(m, 0.37, 0.37, 0.32, 0.88));
            }
            by_wall!(m, room, z, 1.0, 0.5, 0.45, false, Side::Corner, {
                m.el(Kind::Furniture, "water trough");
                m.cube(f.stone, 0.0, 0.0, 0.0, 1.0, 0.48, 0.62);
                m.quad(Mat::Water, p3(0.07, 0.06, 0.56), p3(0.93, 0.06, 0.56), p3(0.93, 0.42, 0.56), p3(0.07, 0.42, 0.56));
            });
        }
        "shop" | "workshop" | "taberna" => {
            by_wall!(m, room, z, 1.9, 1.3, 0.65, false, Side::Window, {
                m.el(Kind::Furniture, "counter");
                m.cube(f.wood, 0.0, 0.7, 0.0, 1.9, 1.25, 0.88);
                for i in 0..3 {
                    let (a, b) = (1.9 * i as f64 / 3.0 + 0.02, 1.9 * (i + 1) as f64 / 3.0 - 0.02);
                    door_panel(m, f.wood, f, a, b, 0.66, 0.12, 0.82, 0.024);
                }
                m.cube(Mat::Timber, -0.04, 0.65, 0.88, 1.94, 1.3, 0.93);
                for i in 0..5 {
                    decor::vessel(m, 0.25 + i as f64 * 0.34, 0.95, 0.93, 0.22, (i * 2 % 6) as u8, Mat::ClayTile);
                }
            });
            by_wall!(m, room, z, 1.4, 0.35, 0.55, true, Side::Corner, shelves(m, 1.4, min(h - 0.3, 2.0), f, look, rng));
            for _ in 0..2 {
                by_wall!(m, room, z, 0.74, 0.74, 0.3, false, Side::Corner, barrel(m, 0.37, 0.37, 0.32, 0.88));
            }
            if name == "workshop" {
                by_wall!(m, room, z, 1.8, 0.7, 0.75, true, Side::Corner, {
                    m.el(Kind::Furniture, "work bench");
                    m.cube(Mat::Timber, 0.0, 0.0, 0.84, 1.8, 0.66, 0.92);
                    stand(m, f, Mat::Timber, 1.8, 0.66, 0.84, 0.1, 0.05);
                    m.el(Kind::Furniture, "vice");
                    m.cube(Mat::DarkMetal, 1.52, 0.6, 0.86, 1.72, 0.78, 1.02);
                    m.el(Kind::Furniture, "tools");
                    m.cube(Mat::Timber, 0.0, 0.0, 1.15, 1.8, 0.02, 1.85);
                    for i in 0..9 {
                        let x = 1.8 * (i as f64 + 0.5) / 9.0;
                        m.cube(if i % 2 == 0 { Mat::DarkMetal } else { Mat::Timber }, x - 0.018, 0.02, 1.25, x + 0.018, 0.04, 1.25 + 0.14 + 0.1 * (i % 3) as f64);
                    }
                });
            }
        }
        "byre" => {
            let n = (max(rw, rd) / 1.5) as usize;
            for _ in 0..n {
                by_wall!(m, room, z, 1.3, 1.9, 0.3, false, Side::Corner, {
                    m.el(Kind::Furniture, "stall");
                    m.cube(Mat::Timber, 0.0, 0.0, 0.0, 0.07, 1.8, 1.2);
                    m.cube(Mat::Timber, 0.07, 0.0, 0.35, 1.3, 0.4, 0.7);
                    m.cube(Mat::Crop, 0.1, 0.04, 0.6, 1.27, 0.36, 0.78);
                    m.cube(Mat::Crop, 0.1, 0.45, 0.0, 1.25, 1.75, 0.06);
                });
            }
        }
        "triclinium" => {
            // Three couches around a table.
            m.el(Kind::Furniture, "dining couches");
            let si = min(2.0, min(rw, rd) * 0.5);
            for (dx, dy, q) in [(-si / 2.0, -si / 2.0 - 0.75, 0u8), (si / 2.0 + 0.75, -si / 2.0, 1), (-si / 2.0 - 0.75, si / 2.0, 3)] {
                let fr = m.seat(cx + dx, cy + dy, z, q);
                m.cube(f.wood, 0.0, 0.0, 0.0, si, 0.75, 0.32);
                stand(m, f, f.wood, si, 0.75, 0.3, 0.07, 0.04);
                soft(m, Mat::RedPaint, p3(0.0, 0.0, 0.3), p3(si, 0.75, 0.5), 0.06, 0.02);
                soft(m, Mat::Linen, p3(0.0, 0.0, 0.46), p3(0.4, 0.6, 0.66), 0.06, 0.0);
                m.frame = fr;
            }
            m.lathe(f.stone, cx, cy, &[(0.0, z), (0.25, z), (0.06, z + 0.1), (0.06, z + 0.5), (0.42, z + 0.52), (0.42, z + 0.56), (0.0, z + 0.56)], 24, 0.0, TAU, 2);
            for i in 0..3 {
                let a = i as f64 * 2.1;
                decor::vessel(m, cx + 0.2 * cos(a), cy + 0.2 * sin(a), z + 0.56, 0.18, (i * 2) as u8, f.metal);
            }
        }
        "ancestral hall" | "reception hall" | "living room" | "great room" if look == Look::Chinese => {
            by_wall!(m, room, z, 2.2, 0.55, 1.6, true, Side::Middle, {
                m.el(Kind::Furniture, "altar table");
                m.cube(f.wood, -0.1, 0.05, 1.0, 2.3, 0.5, 1.06);
                stand(m, f, f.wood, 2.2, 0.5, 1.0, 0.07, 0.05);
                m.cube(Mat::RedPaint, 0.55, 0.0, 1.25, 1.65, 0.02, 2.4);
                m.cube(Mat::Linen, 0.62, 0.02, 1.32, 1.58, 0.024, 2.33);
                for x in [0.2, 2.0] {
                    decor::vessel(m, x, 0.27, 1.06, 0.3, 4, Mat::Ceramic);
                }
                decor::candle(m, 1.1, 0.27, 1.06, 0.24, Mat::RedPaint);
                m.el(Kind::Furniture, "armchairs");
                for x in [0.25, 1.35] {
                    let g = m.seat(x, 0.75, 0.0, 0);
                    chair(m, f, 0);
                    m.frame = g;
                }
            });
            for _ in 0..2 {
                by_wall!(m, room, z, 1.7, 0.6, 0.65, false, Side::Middle, {
                    m.el(Kind::Furniture, "chairs and tea table");
                    for x in [0.0, 1.2] {
                        let g = m.seat(x, 0.05, 0.0, 0);
                        chair(m, f, 0);
                        m.frame = g;
                    }
                    m.cube(f.wood, 0.58, 0.08, 0.66, 1.1, 0.48, 0.7);
                    let g = m.seat(0.58, 0.08, 0.0, 0);
                    stand(m, f, f.wood, 0.52, 0.4, 0.66, 0.04, 0.02);
                    m.frame = g;
                    decor::vessel(m, 0.84, 0.28, 0.7, 0.12, 2, Mat::Ceramic);
                });
            }
        }
        "zashiki" | "tatami room" | "living room" | "great room" if look == Look::Japanese => {
            m.el(Kind::Furniture, "low table");
            let fr = m.seat(cx - 0.6, cy - 0.4, z, 0);
            m.cube(f.dark, 0.0, 0.0, 0.32, 1.2, 0.8, 0.36);
            stand(m, f, f.dark, 1.2, 0.8, 0.32, 0.06, 0.03);
            for (x, y) in [(0.35, -0.45), (0.35, 1.25), (-0.5, 0.4), (1.7, 0.4)] {
                soft(m, Mat::SignBlue, p3(x - 0.27, y - 0.27, 0.0), p3(x + 0.27, y + 0.27, 0.07), 0.03, 0.01);
            }
            decor::vessel(m, 0.6, 0.4, 0.36, 0.14, 2, Mat::ClayTile);
            m.frame = fr;
            by_wall!(m, room, z, 0.9, 0.42, 0.0, true, Side::Middle, {
                m.el(Kind::Furniture, "tokonoma");
                m.cube(f.dark, 0.0, 0.0, 0.0, 0.9, 0.4, 0.12);
                m.cube(f.dark, 0.0, 0.38, 0.12, 0.04, 0.42, min(h - 0.2, 2.1));
                m.cube(f.dark, 0.86, 0.38, 0.12, 0.9, 0.42, min(h - 0.2, 2.1));
                m.cube(Mat::Linen, 0.18, 0.02, 0.7, 0.72, 0.028, min(h - 0.5, 1.8));
                decor::vessel(m, 0.45, 0.2, 0.12, 0.26, 2, Mat::ClayTile);
                sprig(m, 0.45, 0.2, 0.38, 0.24);
            });
        }
        "chapel" => {
            by_wall!(m, room, z, 1.7, 0.75, 1.3, false, Side::Window, {
                m.el(Kind::Furniture, "altar");
                m.cube(f.stone, 0.0, 0.0, 0.0, 1.7, 0.7, 0.95);
                m.cube(Mat::Linen, -0.04, -0.01, 0.95, 1.74, 0.73, 0.99);
                decor::cloth_over(m, Mat::Linen, p3(0.0, 0.72, 0.95), p3(1.7, 0.72, 0.95), 0.4, 6);
                m.cube(Mat::Gold, 0.82, 0.12, 0.99, 0.88, 0.16, 1.66);
                m.cube(Mat::Gold, 0.65, 0.12, 1.38, 1.05, 0.16, 1.44);
                for x in [0.3, 1.4] {
                    decor::candle(m, x, 0.3, 0.99, 0.3, Mat::Linen);
                }
                if olden(look) {
                    tracery(m, f.stone, 0.1, 1.6, 0.7, 0.1, 0.85, 3, 0.03, Top::Pointed);
                }
            });
            let rows = limit(((rd - 2.4) / 0.95).floor(), 1.0, 6.0) as usize;
            for _ in 0..rows {
                by_wall!(m, room, z, min(2.2, rw - 0.6), 0.95, 0.3, false, Side::Middle, {
                    m.el(Kind::Furniture, "pew");
                    let w = min(2.2, rw - 0.6);
                    m.cube(f.wood, 0.0, 0.3, 0.44, w, 0.72, 0.49);
                    m.cube(f.wood, 0.0, 0.66, 0.0, w, 0.72, 1.0);
                    for x in [0.0, w - 0.06] {
                        m.cube(f.wood, x, 0.28, 0.0, x + 0.06, 0.74, 0.92);
                    }
                    m.cube(f.wood, 0.0, 0.0, 0.3, w, 0.06, 0.42);
                });
            }
        }
        // Rooms that many people share: the same pieces, set out in rows.
        "classroom" | "scriptorium" | "lecture room" | "study hall" => {
            let along_x = rw >= rd;
            let (wide, deep) = if along_x { (rw, rd) } else { (rd, rw) };
            let bw = min(wide * 0.62, 3.8);
            by_wall!(m, room, z, bw, 0.12, 1.3, true, Side::Middle, {
                m.el(Kind::Furniture, "board");
                m.cube(f.dark, 0.0, 0.0, 0.84, bw, 0.035, min(h - 0.55, 2.15));
                m.cube(f.wood, -0.05, 0.0, 0.79, bw + 0.05, 0.1, 0.85);
                m.cube(Mat::Linen, bw * 0.2, 0.035, 1.1, bw * 0.45, 0.038, 1.75);
            });
            // A desk for two, with 0.9 m of gangway behind each row.
            let kind = chair_kind(look, rng);
            let (pw, pd) = (1.3, 0.56);
            let cols = max(1.0, ((wide - 1.0) / (pw + 0.22)).floor()) as usize;
            let rows_ = max(1.0, ((deep - 2.0) / (pd + 1.02)).floor()) as usize;
            for j in 0..rows_ {
                for i in 0..cols {
                    let u = lerp(r[0] + 0.4, r[2] - 0.4 - if along_x { pw } else { pd }, if cols == 1 { 0.5 } else { i as f64 / (cols - 1) as f64 });
                    let v = lerp(r[1] + 1.4, r[3] - 0.7 - if along_x { pd } else { pw }, if rows_ == 1 { 0.5 } else { j as f64 / (rows_ - 1) as f64 });
                    let (a, b) = if along_x { (pw, pd) } else { (pd, pw) };
                    let cell = [u, v, u + a, v + b];
                    if !room.open(cell) {
                        continue;
                    }
                    room.bar_off(cell);
                    let fr = m.seat(u, v, z, if along_x { 0 } else { 1 });
                    m.el(Kind::Furniture, "desk");
                    slab_top(m, f.wood, f, 0.0, 0.0, pw, pd, 0.74, 0.03);
                    stand(m, f, if modernish(look) { f.metal } else { f.wood }, pw, pd, 0.71, 0.04, 0.025);
                    decor::books(m, pw * 0.1, pw * 0.34, 0.1, 0.74, 0.06, rng);
                    decor::papers(m, pw * 0.64, 0.28, 0.742, rng);
                    for e in [pw * 0.27, pw * 0.73] {
                        let g = m.seat(e - 0.23, -0.32, 0.0, 0);
                        chair(m, f, kind);
                        m.frame = g;
                    }
                    m.frame = fr;
                }
            }
            m.check("furnish.route", 1.02, 0.3, false);
            by_wall!(m, room, z, 1.5, 0.35, 0.55, true, Side::Corner, shelves(m, 1.5, min(h - 0.4, 2.1), f, look, rng));
        }
        "ward" | "dormitory" | "treatment room" | "infirmary" => {
            // Beds along the wall, a locker beside each and a curtain between.
            let along_x = rw >= rd;
            let n = max(1.0, (if along_x { rw } else { rd } / 2.3).floor()) as usize;
            for i in 0..n {
                let side = if along_x { rw } else { rd } / n as f64;
                let u = r[0] + if along_x { side * i as f64 + 0.2 } else { 0.4 };
                let v = r[1] + if along_x { 0.4 } else { side * i as f64 + 0.2 };
                let (a, b) = if along_x { (1.1, 2.2) } else { (2.2, 1.1) };
                let cell = [u, v, u + a + 0.6, v + b];
                if !room.open(cell) {
                    continue;
                }
                room.bar_off(cell);
                let fr = m.seat(u, v, z, if along_x { 0 } else { 1 });
                bed(m, 1.0, f, look, 0.1, h, rng);
                let g = m.seat(1.12, 0.1, 0.0, 0);
                m.el(Kind::Furniture, "locker");
                m.cube(Mat::Whitewash, 0.0, 0.0, 0.0, 0.44, 0.44, 0.74);
                m.cube(f.metal, 0.08, 0.44, 0.5, 0.36, 0.456, 0.54);
                decor::vessel(m, 0.22, 0.22, 0.74, 0.14, 2, Mat::Glass);
                m.frame = g;
                if h > 2.4 {
                    m.el(Kind::Furniture, "curtain track");
                    let z1 = z + min(h - 0.3, 2.1);
                    m.cube(Mat::Chrome, u + a + 0.55, v, z1, u + a + 0.6, v + b, z1 + 0.04);
                    drape(m, Mat::Curtain, p3(u + a + 0.575, v + b, z1 - 1.75), p3(u + a + 0.575, v + b * 0.35, z1 - 1.75), 1.75, 5, 0.04);
                }
                m.frame = fr;
            }
            by_wall!(m, room, z, 0.9, 0.5, 0.5, true, Side::Corner, vanity(m, 0.9, f, rng));
        }
        "canteen" | "refectory" | "dining hall" | "mess" | "great hall" => {
            let along_x = rw >= rd;
            let run = min(if along_x { rw } else { rd } - 1.8, 7.0);
            let n = max(1.0, ((if along_x { rd } else { rw } - 1.4) / 2.6).floor()) as usize;
            for i in 0..n {
                let step = (if along_x { rd } else { rw }) / n as f64;
                let (u, v) = if along_x {
                    (r[0] + ((r[2] - r[0]) - run) / 2.0, r[1] + step * i as f64 + step / 2.0 - 0.44)
                } else {
                    (r[0] + step * i as f64 + step / 2.0 - 0.44, r[1] + ((r[3] - r[1]) - run) / 2.0)
                };
                let (a, b) = if along_x { (run, 0.88) } else { (0.88, run) };
                let cell = [u - if along_x { 0.0 } else { 0.5 }, v - if along_x { 0.5 } else { 0.0 }, u + a + if along_x { 0.0 } else { 0.5 }, v + b + if along_x { 0.5 } else { 0.0 }];
                if !room.open(cell) {
                    continue;
                }
                room.bar_off(cell);
                let fr = m.seat(u, v, z, if along_x { 0 } else { 1 });
                dining(m, run, 0.88, f, if olden(look) { Look::Medieval } else { look }, i == 0, rng);
                m.frame = fr;
            }
            by_wall!(m, room, z, 2.4, 0.7, 1.0, true, Side::Corner, {
                m.el(Kind::Furniture, "serving counter");
                m.cube(f.accent, 0.0, 0.1, 0.0, 2.4, 0.66, 0.88);
                m.cube(Mat::Chrome, -0.03, 0.06, 0.88, 2.43, 0.7, 0.93);
                m.cube(Mat::Chrome, 0.0, 0.02, 0.93, 2.4, 0.06, 1.0);
                for i in 0..4 {
                    let x = 2.4 * (i as f64 + 0.5) / 4.0;
                    m.cube(Mat::Steel, x - 0.24, 0.18, 0.9, x + 0.24, 0.56, 0.94);
                    decor::food(m, x, 0.37, 0.94, rng);
                }
                m.cube(Mat::Lamp, 0.1, 0.1, 1.42, 2.3, 0.6, 1.46);
            });
        }
        "assembly hall" | "chapter house" | "church" | "auditorium" | "quiet room" => {
            // Rows of seats or stalls facing a platform at the far end.
            let along_x = rw >= rd;
            let (wide, deep) = if along_x { (rw, rd) } else { (rd, rw) };
            let stage = min(deep * 0.22, 2.6);
            m.el(Kind::Slab, "platform");
            if along_x {
                m.cube(f.wood, r[0] + 0.2, r[3] - stage, z, r[2] - 0.2, r[3], z + 0.19);
                room.bar_off([r[0], r[3] - stage - 0.7, r[2], r[3]]);
            } else {
                m.cube(f.wood, r[2] - stage, r[1] + 0.2, z, r[2], r[3] - 0.2, z + 0.19);
                room.bar_off([r[2] - stage - 0.7, r[1], r[2], r[3]]);
            }
            let fr = m.seat(if along_x { cx - 0.35 } else { r[2] - stage * 0.5 }, if along_x { r[3] - stage * 0.5 } else { cy + 0.35 }, z + 0.19, if along_x { 2 } else { 3 });
            if name == "chapter house" || name == "church" || name == "quiet room" {
                m.el(Kind::Furniture, "lectern");
                m.lathe(f.wood, 0.35, 0.3, &[(0.24, 0.0), (0.24, 0.05), (0.07, 0.16), (0.07, 1.0), (0.16, 1.08)], 10, 0.0, TAU, 1);
                m.bar(f.wood, p3(0.35, 0.3, 1.05), p3(0.35, 0.44, 1.18), 0.46, 0.05);
                decor::books(m, 0.2, 0.5, 0.26, 1.2, 0.07, rng);
            } else {
                m.el(Kind::Furniture, "rostrum");
                m.cube(f.wood, 0.0, 0.0, 0.0, 0.7, 0.5, 1.1);
                m.cube(f.wood, -0.04, -0.04, 1.1, 0.74, 0.54, 1.16);
            }
            m.frame = fr;
            let kind = if olden(look) { 1 } else { chair_kind(look, rng) };
            let cols = max(1.0, ((wide - 1.6) / 0.62).floor()) as usize;
            let rows_ = max(1.0, ((deep - stage - 2.0) / 0.92).floor()) as usize;
            m.el(Kind::Furniture, "seating");
            for j in 0..rows_ {
                for i in 0..cols {
                    let u = lerp(r[0] + 0.7, r[2] - 0.7 - if along_x { 0.56 } else { 0.62 }, if cols == 1 { 0.5 } else { i as f64 / (cols - 1) as f64 });
                    let v = lerp(r[1] + 0.9, r[3] - stage - 1.0 - if along_x { 0.62 } else { 0.56 }, if rows_ == 1 { 0.5 } else { j as f64 / (rows_ - 1) as f64 });
                    let (u, v) = if along_x { (u, v) } else { (v, u) };
                    let (a, b) = if along_x { (0.56, 0.62) } else { (0.62, 0.56) };
                    let cell = [u, v, u + a, v + b];
                    if !room.open(cell) {
                        continue;
                    }
                    let fr = m.seat(if along_x { u } else { u + a }, if along_x { v } else { v }, z, if along_x { 0 } else { 1 });
                    chair(m, f, kind);
                    m.frame = fr;
                }
            }
            m.check("furnish.route", 0.3, 0.3, false);
        }
        _ => {}
    }
}

/// Glazed tiles on the walls of a wet room, up to a height.
fn tiles(m: &mut Model, room: &Room, h: f64) {
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    for q in 0..4 {
        if room.out[q] {
            // Windows are here, so the tiles stop below the sill.
            line_board(m, room, q, c[q], c[(q + 1) % 4], Mat::Tile, 0.008, 0.95);
        } else {
            line_board(m, room, q, c[q], c[(q + 1) % 4], Mat::Tile, 0.008, h);
        }
    }
}

/// A thin board along one wall of the room, broken at its doors.
fn line_board(m: &mut Model, room: &Room, q: usize, a: V2, b: V2, mat: Mat, t: f64, h: f64) {
    let l = along(a, b);
    let mut cuts: Vec<(f64, f64)> = Vec::new();
    for (up, pos, mid, w) in room.ways.iter() {
        let edge = if q % 2 == 0 { a.y } else { a.x };
        if *up == (q % 2 == 1) && pos - edge < 0.4 && edge - pos < 0.4 {
            let u = match q {
                0 => mid - a.x,
                1 => mid - a.y,
                2 => a.x - mid,
                _ => a.y - mid,
            };
            cuts.push((u - w / 2.0 - 0.07, u + w / 2.0 + 0.07));
        }
    }
    for i in 1..cuts.len() {
        let mut j = i;
        while j > 0 && cuts[j - 1].0 > cuts[j].0 {
            cuts.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut u = 0.0;
    for c in cuts.iter() {
        m.block(mat, &l, u, max(u, c.0), -t, 0.012, room.z, room.z + h);
        u = max(u, c.1);
    }
    m.block(mat, &l, u, l.l, -t, 0.012, room.z, room.z + h);
}

pub fn skirting(m: &mut Model, room: &Room, mat: Mat, h: f64) {
    m.el(Kind::Ornament, "skirting board");
    let r = room.r;
    let c = [p2(r[0], r[1]), p2(r[2], r[1]), p2(r[2], r[3]), p2(r[0], r[3])];
    for q in 0..4 {
        line_board(m, room, q, c[q], c[(q + 1) % 4], mat, 0.004, h);
    }
}
