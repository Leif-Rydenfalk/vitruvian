//! What people build to live, make and defend, from a campfire to the foot of
//! a space elevator. Every one is put together from the same few components:
//! footings, frames, trusses, courses of masonry, sheets, tanks, lattice
//! masts, furnaces, pipes and engines. The seed varies the sizes, the number
//! of bays, the materials and what stands where.

use crate::assembly::*;
use crate::grammar::{Grammar, Move};
use crate::math::*;
use crate::model::*;

const FIRST: &[Move] = &[
    ("campfire", "Campfire", 0), ("shelter", "Hut", 0), ("farm", "Farm", 0), ("store", "Granary", 0), ("woodcamp", "Woodcutters", 0), ("fibrecamp", "Fibre gatherers", 0), ("quarry", "Quarry", 0),
    ("claypit", "Clay pit", 0), ("kiln", "Kiln", 0), ("house", "Brick house", 0), ("wall", "Wall", 0), ("mine", "Mine", 0), ("furnace", "Copper furnace", 0), ("charcoal", "Charcoal pit", 0),
    ("scribe", "Scribes' house", 0), ("foundry", "Bronze foundry", 0), ("glassworks", "Glassworks", 0), ("dock", "Harbour", 0), ("bloomery", "Iron bloomery", 0), ("tower", "Watchtower", 0),
    ("steelpot", "Crucible steel works", 0), ("papermill", "Paper mill", 0), ("watermill", "Water mill", 0), ("lookout", "Lighthouse", 0), ("ballista", "Catapult", 0), ("windmill", "Windmill", 0),
    ("powdermill", "Powder mill", 0), ("castle", "Castle", 0), ("school", "University", 0), ("cannon", "Cannon", 0),
    ("blast", "Blast furnace", 0), ("coalmine", "Coal mine", 0), ("steam", "Steam engine", 0), ("factory", "Factory", 0), ("workshop", "Machine shop", 0), ("rail", "Railway", 0), ("artillery", "Artillery", 0),
    ("steelworks", "Steelworks", 0), ("generator", "Power station", 0), ("oilwell", "Oil well", 0), ("refinery", "Refinery", 0), ("smelter", "Aluminium smelter", 0), ("plastics", "Plastics plant", 0), ("mg", "Guard post", 0),
    ("rocketlab", "Rocket range", 0), ("radar", "Radar", 0), ("missile", "Missile battery", 0), ("uranium", "Uranium mine", 0), ("nuke", "Silo", 0), ("reactor", "Reactor", 0), ("lab", "Research laboratory", 0),
    ("launchpad", "Launch pad", 0), ("computer", "Computing centre", 0), ("chipfab", "Chip factory", 0), ("robotworks", "Robot works", 0), ("solar", "Solar field", 0), ("drone", "Drone base", 0), ("shield", "Missile defence", 0),
    ("station", "Space station yard", 0), ("battery", "Battery works", 0), ("androids", "Android works", 0), ("turbine", "Giant wind turbine", 0), ("printer", "Print hall", 0), ("electrolyser", "Hydrogen plant", 0),
    ("fuelplant", "Ice fuel plant", 0), ("fusion", "Fusion plant", 0), ("asteroid", "Asteroid tug", 0), ("elevator", "Space elevator", 0), ("ringcity", "Ring city", 0), ("swarm", "Star swarm", 0),
];
const WALLS: &[Move] = &[("in-daub", "Clay on woven sticks", 0), ("in-brick", "Brick", 0), ("in-stone", "Stone", 0), ("in-boards", "Boards", 0)];
const ROOFS: &[Move] = &[("under-thatch", "Thatch", 0), ("under-tile", "Clay tile", 0), ("under-shingle", "Wooden shingles", 0), ("under-slate", "Slate", 0)];

pub const GRAMMAR: Grammar = Grammar { id: "works", name: "Building and machine", families: &[("Thing", FIRST), ("Wall", WALLS), ("Roof", ROOFS)] };

const K: Kind = Kind::Furniture;
const B: Kind = Kind::Beam;
const W: Kind = Kind::Wall;
const C: Kind = Kind::Column;
const O: Kind = Kind::Ornament;
const F: Kind = Kind::Footing;

fn v(x: f64, y: f64, z: f64) -> V3 {
    p3(x, y, z)
}

struct Site {
    a: Assembly,
    r: Rng,
    wall: Mat,
    roof: Mat,
    wood: Mat,
}

impl Site {
    fn vary(&mut self, x: f64) -> f64 {
        x * self.r.range(0.92, 1.1)
    }
    fn say(&mut self, name: &str, why: &str) {
        self.a.stage(name, why);
    }

    /// Ground made firm: a slab or a bed of stones, sunk a little.
    fn base(&mut self, x: f64, y: f64, w: f64, d: f64, h: f64, m: Mat) -> usize {
        self.a.put(F, "footing", m, block(x, y, -0.7, w, d, 0.7 + h))
    }

    /// A house of posts and beams on a footing. Gives its first roof side.
    fn house(&mut self, x: f64, y: f64, w: f64, d: f64, h: f64) -> usize {
        let (wall, roof, wood) = (self.wall, self.roof, self.wood);
        let stone = if wall == Mat::Stone || wall == Mat::Brick { Mat::Limestone } else { Mat::Stone };
        self.say("Lay the footing", "Stone keeps the wood off the wet ground, where it would rot.");
        let foot = self.base(x, y, w + 0.4, d + 0.4, 0.22, stone);
        let z = 0.22;
        self.say("Raise the frame", "Posts stand on the footing. Beams join their tops, and the corners cannot fold.");
        let (nx, ny) = (max(2.0, (w / 2.0 + 0.5).floor()) as usize, max(2.0, (d / 2.2 + 0.5).floor()) as usize);
        let mut posts = Vec::new();
        for i in 0..nx + 1 {
            for j in 0..ny + 1 {
                if i > 0 && i < nx && j > 0 && j < ny {
                    continue;
                }
                let (px, py) = (x - w / 2.0 + w * i as f64 / nx as f64, y - d / 2.0 + d * j as f64 / ny as f64);
                posts.push((px, py, self.a.fix(C, "post", wood, bar(v(px, py, z), v(px, py, z + h), 0.2, 0.2), How::Pegged, &[foot])));
            }
        }
        let on = |f: &dyn Fn(f64, f64) -> bool| -> Vec<usize> {
            let mut o = Vec::new();
            for p in posts.iter() {
                if f(p.0, p.1) {
                    o.push(p.2);
                }
            }
            o
        };
        let (x0, x1, y0, y1) = (x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0);
        let near = |a: f64, b: f64| a - b < 0.01 && b - a < 0.01;
        let top = z + h + 0.1;
        let front = self.a.fix(B, "beam", wood, bar(v(x0 - 0.1, y0, top), v(x1 + 0.1, y0, top), 0.2, 0.2), How::Pegged, &on(&|_, q| near(q, y0)));
        let back = self.a.fix(B, "beam", wood, bar(v(x0 - 0.1, y1, top), v(x1 + 0.1, y1, top), 0.2, 0.2), How::Pegged, &on(&|_, q| near(q, y1)));
        for q in [x0, x1] {
            self.a.fix(B, "tie beam", wood, bar(v(q, y0, top), v(q, y1, top), 0.18, 0.2), How::Pegged, &[front, back]);
        }
        self.say("Close the walls", match wall {
            Mat::Brick => "Bricks overlap the joints below them, so that no crack can run straight down.",
            Mat::Stone => "Each stone lies on two. Mortar only fills the gaps.",
            Mat::Timber => "Boards are nailed over the frame, and each covers the edge of the next.",
            _ => "Sticks are woven between the posts, and wet clay with straw is pressed into them.",
        });
        let door = 0.95;
        for (side, at) in [(0, y0), (1, y1)] {
            for i in 0..nx {
                let (a, b) = (x0 + w * i as f64 / nx as f64, x0 + w * (i as f64 + 1.0) / nx as f64);
                let ids = on(&|p, q| near(q, at) && (near(p, a) || near(p, b)));
                let m = (a + b) / 2.0;
                let out = if side == 0 { -1.0 } else { 1.0 };
                if side == 0 && i == nx / 2 {
                    let s = (b - a - door) / 2.0;
                    for (c, k) in [(a + s / 2.0, 0), (b - s / 2.0, 1)] {
                        let id = self.a.fix(W, "wall", wall, block(c, at, z, s, 0.16, h), How::Fitted, &[ids[k]]);
                        self.a.join(id, foot, How::Rests);
                    }
                    self.a.fix(W, "lintel wall", wall, block(m, at, z + 2.02, door + 0.02, 0.16, h - 2.0), How::Fitted, &[front]);
                    self.a.fix(Kind::Door, "door", Mat::DoorWood, block(m, at - 0.02, z, door, 0.07, 2.02), How::Turns, &[self.a.parts.len() - 3]);
                } else {
                    let id = self.a.fix(W, "wall", wall, block(m, at, z, b - a, 0.16, h), How::Fitted, &ids);
                    self.a.join(id, foot, How::Rests);
                    self.a.fix(Kind::Window, "window", Mat::Lamp, block(m, at + out * 0.07, z + h * 0.42, min(0.7, (b - a) * 0.4), 0.06, h * 0.32), How::Fitted, &[id]);
                    self.a.fix(O, "window frame", wood, block(m, at + out * 0.1, z + h * 0.39, min(0.86, (b - a) * 0.5), 0.06, 0.07), How::Nailed, &[id]);
                }
            }
        }
        for at in [x0, x1] {
            for j in 0..ny {
                let (a, b) = (y0 + d * j as f64 / ny as f64, y0 + d * (j as f64 + 1.0) / ny as f64);
                let id = self.a.fix(W, "wall", wall, block(at, (a + b) / 2.0, z, 0.16, b - a, h), How::Fitted, &on(&|p, q| near(p, at) && (near(q, a) || near(q, b))));
                if j % 2 == 0 {
                    self.a.fix(Kind::Window, "window", Mat::Lamp, block(at + if at > x { 0.07 } else { -0.07 }, (a + b) / 2.0, z + h * 0.42, 0.06, 0.6, h * 0.3), How::Fitted, &[id]);
                }
            }
        }
        self.roof_on(x, y, w, d, top + 0.1, front, back, roof)
    }

    /// Rafters, a ridge and two covered sides, with the ridge along x.
    fn roof_on(&mut self, x: f64, y: f64, w: f64, d: f64, z: f64, front: usize, back: usize, roof: Mat) -> usize {
        let wood = self.wood;
        self.say("Set the roof", match roof {
            Mat::Thatch => "Bundles of straw lie thick and steep, and the rain runs down the outside of them.",
            Mat::Slate => "Slates hang on pegs, and each row covers the holes of the row below.",
            _ => "Each row lies over the one below it, so water never finds the gap.",
        });
        let slope = if roof == Mat::Thatch { 1.0 } else if roof == Mat::Slate { 0.85 } else { 0.7 };
        let up = d / 2.0 * slope;
        let n = max(2.0, (w / 1.3).floor()) as usize;
        let mut pairs = Vec::new();
        for i in 0..n + 1 {
            let q = x - w / 2.0 + w * i as f64 / n as f64;
            let a = self.a.fix(B, "rafter", wood, bar(v(q, y - d / 2.0 - 0.35, z - 0.35 * slope + 0.05), v(q, y, z + up + 0.05), 0.11, 0.14), How::Pegged, &[front]);
            let b = self.a.fix(B, "rafter", wood, bar(v(q, y + d / 2.0 + 0.35, z - 0.35 * slope + 0.05), v(q, y, z + up + 0.05), 0.11, 0.14), How::Pegged, &[back, a]);
            pairs.push((a, b));
        }
        for q in [x - w / 2.0, x + w / 2.0] {
            let end = if q < x { pairs[0] } else { pairs[n] };
            self.a.fix(W, "gable", self.wall, Form::Skin(vec![vec![v(q, y - d / 2.0, z - 0.1), v(q, y + d / 2.0, z - 0.1)], vec![v(q, y - 0.05, z + up - 0.05), v(q, y + 0.05, z + up - 0.05)]], 0.14), How::Fitted, &[end.0, end.1]);
        }
        let t = if roof == Mat::Thatch { 0.24 } else { 0.07 };
        let mut first = 0;
        for (side, k) in [(-1.0, 0), (1.0, 1)] {
            let rows = 6;
            for i in 0..rows {
                let (a, b) = (i as f64 / rows as f64, (i as f64 + 1.12) / rows as f64);
                let at = |s: f64, e: f64| {
                    let s = min(s, 1.0);
                    let yy = y + side * (d / 2.0 + 0.45) * (1.0 - s);
                    v(x + e * (w / 2.0 + 0.4), yy, z + up - (d / 2.0 + 0.45) * (1.0 - s) * slope + 0.12 + t / 2.0 + 0.012 * (rows - i) as f64)
                };
                let (l, r, m) = (pairs[0], pairs[n], pairs[n / 2]);
                let pick = |p: (usize, usize)| if k == 0 { p.0 } else { p.1 };
                let id = self.a.fix(Kind::Roof, "roof cover", roof, Form::Skin(vec![vec![at(a, -1.0), at(a, 1.0)], vec![at(b, -1.0), at(b, 1.0)]], t), if roof == Mat::Thatch { How::Sewn } else { How::Nailed }, &[pick(l), pick(r), pick(m)]);
                self.a.parts[id].tint = self.r.range(-26.0, 26.0) as i8;
                if first == 0 {
                    first = id;
                }
            }
        }
        self.a.fix(Kind::Roof, "ridge", roof, bar(v(x - w / 2.0 - 0.42, y, z + up + 0.12 + t), v(x + w / 2.0 + 0.42, y, z + up + 0.12 + t), 0.3, 0.12), How::Rests, &[pairs[0].0, pairs[n].0]);
        // The ridge lies on the cover, not on the rafters.
        let r = self.a.parts.len() - 1;
        let j = self.a.joints.len();
        self.a.joints.truncate(j - 2);
        self.a.join(r, first + 5, How::Rests);
        first
    }

    /// A wall of courses round a square room, open at the door.
    fn courses(&mut self, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, t: f64, n: usize, mat: Mat, on: usize, door: f64) -> usize {
        let step = h / n as f64;
        let mut split = false;
        let mut last = [on; 4];
        for i in 0..n {
            let zz = z + i as f64 * step;
            let turn = i % 2 == 0;
            // The corners change hands from course to course.
            let (a, b) = if turn { (w, d - 2.0 * t) } else { (w - 2.0 * t, d) };
            let sides = [(x, y - d / 2.0 + t / 2.0, a, t), (x, y + d / 2.0 - t / 2.0, a, t), (x - w / 2.0 + t / 2.0, y, t, b), (x + w / 2.0 - t / 2.0, y, t, b)];
            for (k, s) in sides.iter().enumerate() {
                let tint = self.r.range(-30.0, 30.0) as i8;
                if k == 0 && door > 0.0 && zz < z + door * 1.9 {
                    let l = (s.2 - door) / 2.0;
                    let below = last[0];
                    for e in [-1.0, 1.0] {
                        let id = self.a.fix(W, "course", mat, block(s.0 + e * (door + l) / 2.0, s.1, zz, l, s.3, step), How::Mortar, &[below + if i > 0 && e > 0.0 { 1 } else { 0 }]);
                        self.a.parts[id].tint = tint;
                        if e < 0.0 {
                            last[0] = id;
                        }
                    }
                    split = true;
                    continue;
                }
                let id = self.a.fix(W, "course", mat, block(s.0, s.1, zz, s.2, s.3, step), How::Mortar, &[last[k]]);
                if k == 0 && split {
                    // The stone over the door rests on both sides of it.
                    self.a.join(id, last[0] + 1, How::Mortar);
                    split = false;
                }
                self.a.parts[id].tint = tint;
                last[k] = id;
            }
        }
        last[1]
    }

    /// A chimney of rings, each a little narrower. Gives its top ring.
    fn stack(&mut self, x: f64, y: f64, z: f64, h: f64, r: f64, mat: Mat, on: usize) -> usize {
        let n = max(2.0, (h / 2.0 + 0.5).floor()) as usize;
        let mut last = on;
        for i in 0..n {
            let (a, b) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            let k = |t: f64| r * (1.0 - 0.35 * t);
            let id = self.a.fix(C, "chimney", mat, Form::Turned(v(x, y, z + a * h), vec![(0.0, 0.0), (k(a), 0.0), (k(b), h / n as f64), (0.0, h / n as f64)], 14), if mat == Mat::Steel { How::Bolted } else { How::Mortar }, &[last]);
            self.a.parts[id].tint = if i % 2 == 0 { 10 } else { -10 };
            self.a.hollow(id, 0.4);
            last = id;
        }
        let id = self.a.fix(O, "chimney cap", Mat::DarkMetal, Form::Turned(v(x, y, z + h), vec![(0.0, 0.0), (r * 0.76, 0.0), (r * 0.76, 0.18), (0.0, 0.18)], 14), How::Rests, &[last]);
        self.a.smoke.push((v(x, y, z + h + 0.3), limit(r, 0.3, 1.2)));
        id
    }

    /// A round tank of steel rings under a dome.
    fn tank(&mut self, x: f64, y: f64, r: f64, h: f64, mat: Mat) -> usize {
        let foot = self.a.put(F, "tank bed", Mat::Concrete, Form::Turned(v(x, y, -0.5), vec![(0.0, 0.0), (r + 0.25, 0.0), (r + 0.25, 0.6), (0.0, 0.6)], 20));
        let n = max(2.0, (h / 1.4).floor()) as usize;
        let mut last = foot;
        for i in 0..n {
            let id = self.a.fix(W, "tank ring", mat, Form::Turned(v(x, y, 0.1 + h * i as f64 / n as f64), vec![(0.0, 0.0), (r, 0.0), (r, h / n as f64), (0.0, h / n as f64)], 20), How::Welded, &[last]);
            self.a.hollow(id, 0.03);
            self.a.parts[id].tint = if i % 2 == 0 { 6 } else { -8 };
            last = id;
        }
        let dome = self.a.fix(Kind::Roof, "tank roof", mat, Form::Turned(v(x, y, 0.1 + h), vec![(0.0, 0.0), (r, 0.0), (r * 0.86, r * 0.2), (r * 0.5, r * 0.36), (0.0, r * 0.42)], 20), How::Welded, &[last]);
        self.a.hollow(dome, 0.05);
        for k in 0..2 {
            let q = x + 0.25 - 0.5 * k as f64;
            self.a.fix(Kind::Railing, "ladder", Mat::Steel, rod(v(q, y - r - 0.12, 0.1), v(q, y - r - 0.12, 0.1 + h), 0.03), How::Welded, &[foot]);
        }
        dome
    }

    /// A lattice mast that narrows, with braces that make triangles.
    fn lattice(&mut self, x: f64, y: f64, z: f64, h: f64, w0: f64, w1: f64, mat: Mat, on: usize) -> usize {
        let at = |t: f64, i: usize| {
            let w = lerp(w0, w1, t) / 2.0;
            let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
            v(x + c.0 * w, y + c.1 * w, z + h * t)
        };
        let n = max(2.0, (h / max(w0 * 1.3, 1.6)).floor()) as usize;
        let t = limit(h * 0.007, 0.04, 0.14);
        let mut legs = [0; 4];
        for i in 0..4 {
            legs[i] = self.a.fix(C, "mast leg", mat, rod(at(0.0, i), at(1.0, i), t), How::Bolted, &[on]);
        }
        for k in 0..n {
            let (a, b) = (k as f64 / n as f64, (k as f64 + 1.0) / n as f64);
            for i in 0..4 {
                let to = [legs[i], legs[(i + 1) % 4]];
                self.a.fix(B, "brace", mat, rod(at(a, i), at(b, i + 1), t * 0.6), How::Bolted, &to);
                self.a.fix(B, "ring bar", mat, rod(at(b, i), at(b, i + 1), t * 0.6), How::Bolted, &to);
            }
        }
        self.a.fix(Kind::Slab, "mast head", mat, block(x, y, z + h - 0.02, w1 + t * 2.0, w1 + t * 2.0, 0.1), How::Bolted, &legs)
    }

    /// A dish that listens to the sky, on a stand.
    fn dish(&mut self, x: f64, y: f64, z: f64, r: f64, tilt: f64, on: usize) -> usize {
        let post = self.a.fix(C, "dish stand", Mat::Steel, rod(v(x, y, z), v(x, y, z + r * 0.75), r * 0.12), How::Bolted, &[on]);
        let from = self.a.parts.len();
        let c = v(x, y, z + r * 0.75);
        let axis = v(0.0, -sin(tilt), cos(tilt));
        let u = v(1.0, 0.0, 0.0);
        let w = cross(axis, u);
        let mut rows = Vec::new();
        for i in 0..6 {
            let t = 0.02 + 0.98 * i as f64 / 5.0;
            let mut row = Vec::new();
            for k in 0..19 {
                let a = k as f64 / 18.0 * TAU;
                row.push(add(c, add(mul(axis, r * 0.34 * t * t), add(mul(u, r * t * cos(a)), mul(w, r * t * sin(a))))));
            }
            rows.push(row);
        }
        let id = self.a.fix(O, "dish", Mat::Whitewash, Form::Skin(rows, max(0.02, r * 0.02)), How::Turns, &[post]);
        let head = add(c, mul(axis, r * 0.8));
        for k in 0..3 {
            let a = k as f64 / 3.0 * TAU;
            let e = add(c, add(mul(axis, r * 0.34 * 0.64), add(mul(u, r * 0.8 * cos(a)), mul(w, r * 0.8 * sin(a)))));
            self.a.fix(B, "receiver arm", Mat::Steel, rod(e, head, 0.03), How::Bolted, &[id]);
        }
        self.a.fix(O, "receiver", Mat::RedPaint, rod(add(head, mul(axis, -r * 0.05)), add(head, mul(axis, r * 0.06)), r * 0.07), How::Bolted, &[id + 1, id + 2, id + 3]);
        let to = self.a.parts.len();
        self.a.spins.push(Spin { from, to, at: c, axis: v(0.0, 0.0, 1.0), speed: 0.0 });
        id
    }

    fn pipe(&mut self, line: &[V3], r: f64, mat: Mat, to: &[usize]) -> usize {
        let mut last = Vec::new();
        for t in to.iter() {
            last.push(*t);
        }
        for i in 1..line.len() {
            let id = self.a.fix(O, "pipe", mat, rod(line[i - 1], line[i], r), How::Welded, &last);
            self.a.hollow(id, 0.2);
            last = vec![id];
        }
        last[0]
    }

    /// A steel hall: footings, portal frames, sheets, a roof and a gate.
    /// `saw` gives the roof north lights. Gives a frame that others may use.
    fn hall(&mut self, x: f64, y: f64, w: f64, d: f64, h: f64, skin: Mat, saw: bool) -> usize {
        let old = skin == Mat::Brick;
        let frame = if old { Mat::DarkMetal } else { Mat::Steel };
        self.say("Pour the floor", "Concrete is mixed wet and goes hard in a day. Machines need a floor that does not move.");
        let slab = self.base(x, y, w + 0.6, d + 0.6, 0.15, Mat::Concrete);
        let z = 0.15;
        self.say("Raise the frames", if old { "Cast iron posts carry the roof, so the walls can be full of windows." } else { "Each frame is two posts and a beam, bolted into one stiff piece." });
        let n = max(2.0, (w / 3.4 + 0.5).floor()) as usize;
        let rise = if saw { 0.0 } else { d * 0.11 };
        let mut beams = Vec::new();
        let mut posts = Vec::new();
        for i in 0..n + 1 {
            let q = x - w / 2.0 + w * i as f64 / n as f64;
            let a = self.a.fix(C, "frame post", frame, bar(v(q, y - d / 2.0, z), v(q, y - d / 2.0, z + h), 0.22, 0.3), How::Bolted, &[slab]);
            let b = self.a.fix(C, "frame post", frame, bar(v(q, y + d / 2.0, z), v(q, y + d / 2.0, z + h), 0.22, 0.3), How::Bolted, &[slab]);
            let line = vec![v(q, y - d / 2.0, z + h), v(q, y, z + h + rise), v(q, y + d / 2.0, z + h)];
            beams.push(self.a.fix(B, "frame beam", frame, Form::Path(line, 0.2, 0.32), if old { How::Riveted } else { How::Bolted }, &[a, b]));
            posts.push((a, b));
        }
        self.say("Close the walls", if old { "Brick fills the space between the posts. It keeps the weather out and carries only itself." } else { "Thin folded sheets are stiff because of their folds." });
        for i in 0..n {
            let (a, b) = (x - w / 2.0 + w * i as f64 / n as f64, x - w / 2.0 + w * (i as f64 + 1.0) / n as f64);
            let m = (a + b) / 2.0;
            for (k, at) in [(0, y - d / 2.0), (1, y + d / 2.0)] {
                let to = if k == 0 { [posts[i].0, posts[i + 1].0] } else { [posts[i].1, posts[i + 1].1] };
                let out = if k == 0 { -1.0 } else { 1.0 };
                if k == 0 && i == n / 2 {
                    self.a.fix(Kind::Door, "gate", Mat::DarkMetal, block(m, at, z, b - a, 0.1, h * 0.66), How::Turns, &to);
                    self.a.fix(W, "wall", skin, block(m, at, z + h * 0.66, b - a, 0.2, h * 0.34), How::Bolted, &to);
                    continue;
                }
                let id = self.a.fix(W, "wall", skin, block(m, at, z, b - a, 0.2, h), if old { How::Mortar } else { How::Bolted }, &to);
                let tall = if old { h * 0.55 } else { h * 0.2 };
                self.a.fix(Kind::Window, "window", if i % 2 == 0 { Mat::Lamp } else { Mat::Glass }, block(m, at + out * 0.09, z + h * 0.88 - tall, (b - a) * 0.72, 0.08, tall), How::Fitted, &[id]);
                if old {
                    for e in [-0.18, 0.0, 0.18] {
                        self.a.fix(O, "window bar", Mat::DarkMetal, block(m + e * (b - a), at + out * 0.13, z + h * 0.88 - tall, 0.05, 0.05, tall), How::Fitted, &[id + 1]);
                    }
                }
            }
        }
        for (q, k) in [(x - w / 2.0, 0), (x + w / 2.0, n)] {
            let id = self.a.fix(W, "end wall", skin, block(q, y, z, 0.2, d - 0.2, h), if old { How::Mortar } else { How::Bolted }, &[posts[k].0, posts[k].1]);
            let out = if k == 0 { -1.0 } else { 1.0 };
            for e in [-0.25, 0.25] {
                self.a.fix(Kind::Window, "window", Mat::Glass, block(q + out * 0.09, y + e * d, z + h * 0.35, 0.08, d * 0.26, h * 0.45), How::Fitted, &[id]);
            }
            if rise > 0.0 {
                self.a.fix(W, "gable", skin, Form::Skin(vec![vec![v(q, y - d / 2.0, z + h - 0.05), v(q, y + d / 2.0, z + h - 0.05)], vec![v(q, y - 0.05, z + h + rise), v(q, y + 0.05, z + h + rise)]], 0.16), How::Bolted, &[beams[k]]);
            }
        }
        self.say("Cover the roof", if saw { "The roof is a row of teeth. Glass faces away from the sun, so the light is even and nobody is dazzled." } else { "Long sheets run from the ridge to the gutter without a joint." });
        for i in 0..n {
            let (a, b) = (x - w / 2.0 + w * i as f64 / n as f64, x - w / 2.0 + w * (i as f64 + 1.0) / n as f64);
            let to = [beams[i], beams[i + 1]];
            if saw {
                let up = min((b - a) * 0.5, 1.9);
                let zz = z + h + 0.17;
                self.a.fix(Kind::Window, "north light", Mat::Glass, Form::Skin(vec![vec![v(a, y - d / 2.0, zz), v(a, y + d / 2.0, zz)], vec![v(a + 0.12, y - d / 2.0, zz + up), v(a + 0.12, y + d / 2.0, zz + up)]], 0.06), How::Bolted, &[to[0]]);
                let g = self.a.parts.len() - 1;
                self.a.fix(Kind::Roof, "roof tooth", if old { Mat::Slate } else { Mat::Titanium }, Form::Skin(vec![vec![v(a, y - d / 2.0 - 0.2, zz + up + 0.03), v(a, y + d / 2.0 + 0.2, zz + up + 0.03)], vec![v(b, y - d / 2.0 - 0.2, zz), v(b, y + d / 2.0 + 0.2, zz)]], 0.1), How::Bolted, &[to[1], g]);
                for e in [-1.0, 1.0] {
                    let yy = y + e * (d / 2.0 - 0.06);
                    self.a.fix(W, "tooth end", skin, Form::Skin(vec![vec![v(a + 0.05, yy, zz - 0.05), v(b, yy, zz - 0.05)], vec![v(a + 0.12, yy, zz + up), v(a + 0.2, yy, zz + up)]], 0.1), How::Bolted, &[g]);
                }
            } else {
                for e in [-1.0, 1.0] {
                    let zz = z + h + 0.21;
                    let id = self.a.fix(Kind::Roof, "roof sheet", if old { Mat::Slate } else { Mat::Titanium }, Form::Skin(vec![vec![v(a, y + e * (d / 2.0 + 0.3), zz - 0.03), v(b, y + e * (d / 2.0 + 0.3), zz - 0.03)], vec![v(a, y, zz + rise), v(b, y, zz + rise)]], 0.08), How::Bolted, &to);
                    self.a.parts[id].tint = if i % 2 == 0 { 8 } else { -8 };
                }
            }
        }
        posts[0].1
    }

    /// A pile of loose material.
    fn heap(&mut self, x: f64, y: f64, r: f64, mat: Mat) -> usize {
        let n = 6;
        let mut first = 0;
        for i in 0..n {
            let a = i as f64 / n as f64 * TAU + self.r.range(-0.3, 0.3);
            let k = if i == 0 { 0.0 } else { r * 0.5 };
            let s = r * if i == 0 { 0.8 } else { self.r.range(0.4, 0.6) };
            let id = self.a.put(K, "heap", mat, Form::Turned(v(x + k * cos(a), y + k * sin(a), -0.1), vec![(0.0, 0.0), (s, 0.0), (s * 0.72, s * 0.45), (s * 0.3, s * 0.8), (0.0, s * 0.9)], 9));
            self.a.parts[id].tint = self.r.range(-25.0, 25.0) as i8;
            if i == 0 {
                first = id;
            }
        }
        first
    }

    fn logs(&mut self, x: f64, y: f64, n: usize, l: f64) {
        let r = 0.17;
        let mut under: Vec<usize> = Vec::new();
        for i in 0..n {
            under.push(self.a.put(K, "log", self.wood, rod(v(x + i as f64 * 2.0 * r, y - l / 2.0, r), v(x + i as f64 * 2.0 * r, y + l / 2.0, r), r)));
        }
        for i in 0..n.max(1) - 1 {
            let q = x + (i as f64 + 0.5) * 2.0 * r;
            self.a.fix(K, "log", self.wood, rod(v(q, y - l / 2.0, r * 2.73), v(q, y + l / 2.0, r * 2.73), r), How::Rests, &[under[i], under[i + 1]]);
        }
    }

    fn barrels(&mut self, x: f64, y: f64, n: usize, mat: Mat) {
        for i in 0..n {
            let id = self.a.put(K, "barrel", mat, Form::Turned(v(x + (i % 3) as f64 * 0.72, y + (i / 3) as f64 * 0.72, 0.0), vec![(0.0, 0.0), (0.27, 0.0), (0.33, 0.45), (0.27, 0.9), (0.0, 0.9)], 12));
            self.a.hollow(id, 0.5);
        }
    }

    /// A round furnace: a base, rings that lean in, a fire hole and a flue.
    fn oven(&mut self, x: f64, y: f64, r: f64, h: f64, mat: Mat, neck: f64) -> usize {
        let foot = self.a.put(F, "hearth", Mat::Stone, Form::Turned(v(x, y, -0.4), vec![(0.0, 0.0), (r * 1.12, 0.0), (r * 1.12, 0.55), (0.0, 0.55)], 16));
        let mut last = foot;
        let n = 5;
        let k = |t: f64| r * lerp(1.0, neck, t * t);
        for i in 0..n {
            let (a, b) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            let id = self.a.fix(W, "furnace ring", mat, Form::Turned(v(x, y, 0.15 + h * a), vec![(0.0, 0.0), (k(a), 0.0), (k(b), h / n as f64), (0.0, h / n as f64)], 16), How::Mortar, &[last]);
            self.a.hollow(id, 0.5);
            self.a.parts[id].tint = self.r.range(-20.0, 20.0) as i8;
            last = id;
        }
        self.a.fix(O, "fire hole", Mat::Lava, block(x, y - r * 0.93, 0.15, r * 0.55, r * 0.3, min(h * 0.3, 0.8)), How::Fitted, &[foot + 1]);
        last
    }

    /// A gun barrel on a carriage. `up` is its angle.
    fn barrel(&mut self, x: f64, y: f64, z: f64, l: f64, r: f64, up: f64, mat: Mat, on: usize) -> usize {
        let to = v(x, y - cos(up) * l, z + sin(up) * l);
        let id = self.a.fix(O, "barrel", mat, Form::Pole(v(x, y, z), to, r * 1.35, r * 0.85), How::Turns, &[on]);
        self.a.fix(O, "muzzle", mat, Form::Pole(add(to, mul(v(0.0, cos(up), -sin(up)), r)), add(to, mul(v(0.0, -cos(up), sin(up)), r)), r * 1.1, r * 1.1), How::Fitted, &[id]);
        id
    }

    fn wheel(&mut self, at: V3, r: f64, w: f64, mat: Mat, to: &[usize]) -> usize {
        self.a.fix(K, "wheel", mat, rod(v(at.x - w / 2.0, at.y, at.z), v(at.x + w / 2.0, at.y, at.z), r), How::Turns, to)
    }

    /// Four posts with a floor between them.
    fn deck(&mut self, x: f64, y: f64, z: f64, w: f64, d: f64, wood: Mat) -> usize {
        let mut legs = Vec::new();
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            legs.push(self.a.put(C, "post", wood, rod(v(x + a * w * 0.46, y + b * d * 0.46, -0.6), v(x + a * w * 0.46, y + b * d * 0.46, z), 0.12)));
        }
        for s in [0, 2] {
            let (a, b) = (if s == 0 { -1.0 } else { 1.0 }, legs[s]);
            self.a.fix(B, "bearer", wood, bar(v(x - w / 2.0, y + a * d * 0.46, z + 0.08), v(x + w / 2.0, y + a * d * 0.46, z + 0.08), 0.14, 0.16), How::Pegged, &[b, legs[s + 1]]);
        }
        let n = self.a.parts.len();
        let mut last = 0;
        let m = (w / 0.42) as usize;
        for i in 0..m {
            last = self.a.fix(Kind::Slab, "floor board", Mat::Timber, block(x - w / 2.0 + (i as f64 + 0.5) * w / m as f64, y, z + 0.16, w / m as f64 * 0.94, d, 0.05), How::Nailed, &[n - 2, n - 1]);
            self.a.parts[last].tint = self.r.range(-20.0, 20.0) as i8;
        }
        last
    }

    /// A rocket in rings, with fins, a nose and engines.
    fn rocket(&mut self, x: f64, y: f64, z: f64, h: f64, r: f64, on: usize) -> usize {
        let bell = self.a.fix(O, "engine bell", Mat::DarkMetal, Form::Turned(v(x, y, z), vec![(0.0, 0.0), (r * 0.75, 0.0), (r * 0.4, r * 0.9), (0.0, r * 0.9)], 14), How::Bolted, &[on]);
        self.a.hollow(bell, 0.1);
        let z = z + r * 0.9;
        let n = max(3.0, (h / (r * 3.0)).floor()) as usize;
        let mut last = bell;
        let mut first = 0;
        for i in 0..n {
            let id = self.a.fix(W, if i % 2 == 0 { "fuel tank" } else { "oxygen tank" }, if i == n - 2 { Mat::RedPaint } else { Mat::Whitewash }, Form::Turned(v(x, y, z + h * i as f64 / n as f64), vec![(0.0, 0.0), (r, 0.0), (r, h / n as f64), (0.0, h / n as f64)], 18), if i == 0 { How::Bolted } else { How::Welded }, &[last]);
            self.a.hollow(id, 0.02);
            if i == 0 {
                first = id;
            }
            last = id;
        }
        self.a.fix(O, "nose", Mat::Whitewash, Form::Turned(v(x, y, z + h), vec![(0.0, 0.0), (r, 0.0), (r * 0.8, r * 1.2), (r * 0.4, r * 2.2), (0.0, r * 2.8)], 18), How::Bolted, &[last]);
        for i in 0..4 {
            let a = i as f64 * PI / 2.0 + PI / 4.0;
            let p = |q: f64, zz: f64| v(x + q * cos(a), y + q * sin(a), zz);
            self.a.fix(O, "fin", Mat::RedPaint, Form::Skin(vec![vec![p(r * 0.95, z), p(r * 2.0, z - r * 0.5)], vec![p(r * 0.95, z + r * 2.6), p(r * 1.7, z + r * 1.1)]], max(0.04, r * 0.08)), How::Bolted, &[first]);
        }
        last
    }
}

/// True if the word names something that can be built here.
pub fn knows(kind: &str) -> bool {
    FIRST.iter().any(|f| f.0 == kind)
}

/// Puts one together. `wall` and `roof` are places in their families.
pub fn assemble(kind: &str, wall: usize, roof: usize, rng: &mut Rng) -> Assembly {
    let at = FIRST.iter().position(|f| f.0 == kind).unwrap_or(0);
    let wood = if rng.chance(0.5) { Mat::DarkTimber } else { Mat::Oak };
    let mut s = Site {
        a: Assembly::new(FIRST[at].1), r: *rng,
        wall: [Mat::Plaster, Mat::Brick, Mat::Stone, Mat::Timber][wall % 4], roof: [Mat::Thatch, Mat::ClayTile, Mat::DarkTimber, Mat::Slate][roof % 4], wood,
    };
    thing(&mut s, FIRST[at].0);
    s.a
}

pub fn build(m: &mut Model, text: &str, rng: &mut Rng) -> f64 {
    let look = view(text);
    let p = GRAMMAR.design(&GRAMMAR.read(text), &|p| if p[1] == 0 && p[2] == 3 { -2.0 } else { 0.0 }, rng);
    GRAMMAR.describe(m, &p);
    let a = assemble(FIRST[p[0]].0, p[1], p[2], rng);
    let mut far: f64 = 4.0;
    for q in a.parts.iter() {
        if q.ground {
            let c = q.form.centre();
            far = max(far, dist2(p2(c.x, c.y), p2(0.0, 0.0)));
        }
    }
    if !look.bare {
        m.ground(far * 1.6 + 6.0, Mat::Grass);
    }
    let top = show(m, a, &look);
    m.focus = Some([-far - 1.0, -far - 1.0, 0.0, far + 1.0, far + 1.0, min(top, 120.0)]);
    top
}

fn thing(s: &mut Site, id: &str) {
    match id {
        "campfire" => {
            s.say("Set a ring of stones", "Stones keep the fire where it belongs and stay warm long after it is out.");
            let n = 9 + s.r.below(4);
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                let r = s.r.range(0.17, 0.25);
                let id = s.a.put(K, "stone", Mat::Stone, Form::Turned(v(0.85 * cos(a), 0.85 * sin(a), -0.05), vec![(0.0, 0.0), (r * 0.9, 0.02), (r, r * 0.5), (r * 0.6, r), (0.0, r * 1.1)], 7));
                s.a.parts[id].tint = s.r.range(-30.0, 30.0) as i8;
            }
            s.say("Lean the wood together", "Air must reach the flames from below. A pile without gaps goes out.");
            let hub = s.a.put(K, "firewood", Mat::DarkTimber, Form::Pole(v(0.02, 0.0, 0.0), v(0.0, 0.0, 0.62), 0.05, 0.04));
            for i in 0..6 {
                let a = i as f64 / 6.0 * TAU + 0.2;
                s.a.fix(K, "firewood", s.wood, Form::Pole(v(0.5 * cos(a), 0.5 * sin(a), 0.04), v(0.05 * cos(a), 0.05 * sin(a), 0.62), 0.06, 0.045), How::Rests, &[hub]);
            }
            s.a.fix(O, "embers", Mat::Lava, Form::Turned(v(0.0, 0.0, -0.02), vec![(0.0, 0.0), (0.42, 0.0), (0.2, 0.12), (0.0, 0.16)], 9), How::Rests, &[hub]);
            s.say("Roll up some seats", "People who sit in a circle can all see each other. That is where stories began.");
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU + 0.5;
                let (c, d) = (v(2.0 * cos(a), 2.0 * sin(a), 0.18), v(-sin(a) * 0.8, cos(a) * 0.8, 0.0));
                s.a.put(K, "log seat", s.wood, rod(add(c, d), sub(c, d), 0.2));
            }
            s.a.smoke.push((v(0.0, 0.0, 0.9), 0.4));
        }
        "shelter" => {
            let r = s.vary(1.9);
            let h = s.vary(2.7);
            s.say("Dig in a ring of poles", "Bent young trees meet at the top. A round hut has no corner for the wind to pull at.");
            let n = 10;
            let mut poles = Vec::new();
            for i in 0..n {
                let a = (i as f64 + 0.5) / n as f64 * TAU - PI / 2.0;
                let at = |k: f64, z: f64| v(r * k * cos(a), r * k * sin(a), z);
                poles.push(s.a.put(C, "bent pole", s.wood, Form::Path(vec![at(1.0, -0.4), at(1.0, h * 0.42), at(0.74, h * 0.72), at(0.36, h * 0.92), at(0.02, h)], 0.07, 0.07)));
            }
            s.say("Tie the hoops", "Hoops hold the poles apart and stop the hut from twisting.");
            for (k, z) in [(1.0, h * 0.3), (0.74, h * 0.72), (0.36, h * 0.92)] {
                let mut line = Vec::new();
                for i in 0..n + 1 {
                    let a = (i as f64 + 0.5) / n as f64 * TAU - PI / 2.0;
                    line.push(v(r * k * cos(a), r * k * sin(a), z));
                }
                s.a.fix(B, "hoop", s.wood, Form::Path(line, 0.045, 0.045), How::Lashed, &poles);
            }
            s.say("Cover it with grass", "Bundles go on from the bottom up, so that rain runs over each and never under it.");
            for i in 0..5 {
                let mut rows = Vec::new();
                for e in 0..2 {
                    let t = i as f64 / 5.0 + e as f64 * 0.24;
                    let mut row = Vec::new();
                    let open = if i < 2 { 0.30 } else { 0.0 };
                    for k in 0..21 {
                        let a = -PI / 2.0 + open + (TAU - 2.0 * open) * k as f64 / 20.0;
                        // It lies on the poles, bend by bend.
                        let q = if t < 0.42 { 1.0 } else if t < 0.72 { lerp(1.0, 0.74, (t - 0.42) / 0.3) } else if t < 0.92 { lerp(0.74, 0.36, (t - 0.72) / 0.2) } else { lerp(0.36, 0.02, min((t - 0.92) / 0.08, 1.0)) };
                        let w = r * q + 0.12 + if e == 0 { 0.09 } else { 0.0 };
                        row.push(v(w * cos(a), w * sin(a), h * min(t, 1.02)));
                    }
                    rows.push(row);
                }
                let id = s.a.fix(Kind::Roof, "thatch", Mat::Thatch, Form::Skin(rows, 0.14), How::Sewn, &[poles[2], poles[5], poles[7]]);
                s.a.parts[id].tint = if i % 2 == 0 { 12 } else { -14 };
            }
            s.a.fix(Kind::Door, "door skin", Mat::Leather, Form::Skin(vec![vec![v(-r * 0.3, -r * 0.96, 0.05), v(r * 0.3, -r * 0.96, 0.05)], vec![v(-r * 0.3, -r * 0.96, h * 0.4), v(r * 0.3, -r * 0.96, h * 0.4)]], 0.03), How::Hung, &[poles[0], poles[n - 1]]);
        }
        "house" => {
            let (w, d, h) = (s.vary(4.6), s.vary(3.8), s.vary(2.6));
            s.house(0.0, 0.0, w, d, h);
            s.say("Build the chimney", "Smoke goes up and out, and the room stays clean.");
            let f = s.a.put(F, "chimney foot", Mat::Stone, block(w / 2.0 + 0.45, 0.0, -0.6, 0.75, 1.0, 0.9));
            s.stack(w / 2.0 + 0.48, 0.0, 0.3, h + d * 0.62, 0.36, Mat::Brick, f);
        }
        "farm" => {
            s.say("Turn the soil", "A plough opens the ground, and roots can go down.");
            let n = 7;
            let mut rows = Vec::new();
            for i in 0..n {
                let x = (i as f64 - 3.0) * 1.1;
                rows.push(s.a.put(Kind::Terrain, "furrow", Mat::Earth, Form::Skin(vec![vec![v(x - 0.5, -4.0, 0.02), v(x - 0.5, 4.0, 0.02)], vec![v(x, -4.0, 0.22), v(x, 4.0, 0.22)], vec![v(x + 0.5, -4.0, 0.02), v(x + 0.5, 4.0, 0.02)]], 0.1)));
            }
            s.say("Sow the seed", "One grain becomes fifty. Some of them are saved for the next spring.");
            for i in 0..n {
                let green = i % 3 == 2;
                for k in 0..12 {
                    let y = -3.7 + k as f64 * 0.67 + s.r.range(-0.1, 0.1);
                    let x = (i as f64 - 3.0) * 1.1;
                    let h = if green { 0.35 } else { s.r.range(0.7, 0.95) };
                    s.a.fix(Kind::Tree, "crop", if green { Mat::Leaf } else { Mat::Crop }, Form::Turned(v(x, y, 0.2), vec![(0.0, 0.0), (0.06, 0.0), (0.24, h * 0.7), (0.0, h)], 5), How::Packed, &[rows[i]]);
                }
            }
            s.say("Fence it", "A fence keeps goats out, or in.");
            for side in [-1.0, 1.0] {
                let mut posts = Vec::new();
                for k in 0..5 {
                    posts.push(s.a.put(C, "fence post", s.wood, rod(v(side * 4.3, -4.2 + 2.1 * k as f64, -0.4), v(side * 4.3, -4.2 + 2.1 * k as f64, 1.0), 0.06)));
                }
                for z in [0.45, 0.85] {
                    s.a.fix(Kind::Railing, "fence rail", s.wood, rod(v(side * 4.3, -4.3, z), v(side * 4.3, 4.3, z), 0.04), How::Lashed, &posts);
                }
            }
        }
        "store" => {
            let r = s.vary(1.9);
            s.say("Stand it on legs", "Flat stones on the legs stop mice from climbing in.");
            let mut tops = Vec::new();
            for i in 0..6 {
                let a = i as f64 / 6.0 * TAU;
                let q = v(r * 0.8 * cos(a), r * 0.8 * sin(a), -0.5);
                let leg = s.a.put(C, "leg", s.wood, rod(q, v(q.x, q.y, 0.9), 0.12));
                tops.push(s.a.fix(O, "mouse stone", Mat::Stone, Form::Turned(v(q.x, q.y, 0.9), vec![(0.0, 0.0), (0.34, 0.0), (0.3, 0.1), (0.0, 0.1)], 10), How::Rests, &[leg]));
            }
            let floor = s.a.fix(Kind::Slab, "floor", s.wood, Form::Turned(v(0.0, 0.0, 1.0), vec![(0.0, 0.0), (r, 0.0), (r, 0.16), (0.0, 0.16)], 18), How::Rests, &tops);
            s.say("Raise the wall", "Clay walls keep grain dry and cool, so that it lasts until the next harvest.");
            let mut last = floor;
            for i in 0..4 {
                last = s.a.fix(W, "clay ring", s.wall, Form::Turned(v(0.0, 0.0, 1.16 + 0.55 * i as f64), vec![(0.0, 0.0), (r * (0.9 + 0.02 * i as f64), 0.0), (r * (0.92 + 0.02 * i as f64), 0.55), (0.0, 0.55)], 18), How::Mortar, &[last]);
                s.a.hollow(last, 0.2);
                s.a.parts[last].tint = if i % 2 == 0 { 8 } else { -8 };
            }
            s.a.fix(Kind::Door, "hatch", Mat::DoorWood, block(0.0, -r * 0.93, 1.5, 0.75, 0.14, 1.0), How::Turns, &[floor + 1]);
            s.a.fix(Kind::Stair, "ladder", s.wood, bar(v(0.0, -r - 0.9, 0.0), v(0.0, -r + 0.02, 1.1), 0.4, 0.06), How::Rests, &[floor]);
            s.say("Put on the roof", "It reaches far out, so rain falls clear of the wall.");
            for i in 0..4 {
                let (a, b) = (1.0 - i as f64 / 4.0, 1.0 - (i as f64 + 1.0) / 4.0);
                let q = r * 1.35;
                last = s.a.fix(Kind::Roof, "roof ring", s.roof, Form::Turned(v(0.0, 0.0, 3.34 + 0.52 * i as f64), vec![(0.0, 0.0), (q * a + 0.08, -0.06), (q * b, 0.52), (0.0, 0.52)], 16), How::Lashed, &[last]);
                s.a.hollow(last, 0.3);
            }
        }
        "woodcamp" => {
            s.say("Raise a roof on four posts", "Wood that dries under a roof burns well and does not rot.");
            let mut posts = Vec::new();
            for (x, y) in [(-0.4, -1.8), (2.6, -1.8), (2.6, 1.0), (-0.4, 1.0)] {
                posts.push(s.a.put(C, "post", s.wood, rod(v(x, y, -0.5), v(x, y, if y < 0.0 { 2.4 } else { 1.9 }), 0.09)));
            }
            for (a, b, y, z) in [(0, 1, -1.8, 2.45), (2, 3, 1.0, 1.95)] {
                s.a.fix(B, "beam", s.wood, rod(v(-0.7, y, z), v(2.9, y, z), 0.08), How::Lashed, &[posts[a], posts[b]]);
            }
            for i in 0..6 {
                let x = -0.65 + i as f64 * 0.62;
                s.a.fix(Kind::Roof, "roof board", s.roof, Form::Skin(vec![vec![v(x, -2.3, 2.66), v(x + 0.6, -2.3, 2.66)], vec![v(x, 1.5, 1.98), v(x + 0.6, 1.5, 1.98)]], 0.07), How::Nailed, &[5, 4]);
            }
            s.say("Stack the logs", "Each log rests in the dip between two others.");
            s.logs(-3.4, 0.2, 5, 3.2);
            s.say("Set up the block", "The axe goes into the block, not into a foot.");
            let q = s.a.put(K, "chopping block", s.wood, Form::Turned(v(1.1, -0.4, 0.0), vec![(0.0, 0.0), (0.4, 0.0), (0.36, 0.6), (0.0, 0.6)], 12));
            s.a.fix(K, "axe handle", Mat::Timber, rod(v(1.1, -0.4, 0.62), v(1.75, -0.4, 1.05), 0.025), How::Rests, &[q]);
            s.a.fix(K, "axe head", Mat::DarkMetal, block(1.14, -0.4, 0.56, 0.24, 0.05, 0.16), How::Fitted, &[q, q + 1]);
        }
        "fibrecamp" => {
            s.say("Set the racks", "Stems hang here until the soft parts have rotted away and the strong threads are left.");
            let l = s.vary(4.2);
            for k in 0..3 {
                let y = -1.6 + 1.6 * k as f64;
                let a = s.a.put(C, "post", s.wood, rod(v(-l / 2.0, y, -0.5), v(-l / 2.0, y, 1.9), 0.07));
                let b = s.a.put(C, "post", s.wood, rod(v(l / 2.0, y, -0.5), v(l / 2.0, y, 1.9), 0.07));
                let t = s.a.fix(B, "rail", s.wood, rod(v(-l / 2.0 - 0.2, y, 1.94), v(l / 2.0 + 0.2, y, 1.94), 0.05), How::Lashed, &[a, b]);
                for i in 0..9 {
                    let x = (i as f64 - 4.0) * l * 0.1;
                    let id = s.a.fix(O, "fibre bundle", if i % 3 == 0 { Mat::Tatami } else { Mat::Thatch }, Form::Turned(v(x, y, 0.55), vec![(0.0, 0.0), (0.13, 0.04), (0.09, 1.0), (0.05, 1.36), (0.0, 1.38)], 6), How::Hung, &[t]);
                    s.a.parts[id].tint = s.r.range(-25.0, 25.0) as i8;
                }
            }
            s.say("Twist the cord", "Two strands are twisted one way, and round each other the other way. They lock.");
            for i in 0..3 {
                s.a.put(K, "coil of rope", Mat::Rug, Form::Turned(v(-1.0 + i as f64, 2.9, 0.0), vec![(0.16, 0.0), (0.4, 0.0), (0.42, 0.16), (0.36, 0.3), (0.16, 0.3)], 14));
            }
        }
        "quarry" => {
            s.say("Open the rock face", "Stone splits along lines. A good mason sees them before the first blow.");
            let mut last = 0;
            for i in 0..4 {
                let w = 6.4 - 0.9 * i as f64;
                for k in 0..4 {
                    let x = (k as f64 - 1.5) * w / 4.0;
                    let f = block(x, 1.8 + 0.45 * i as f64, if i == 0 { -0.4 } else { 0.85 * i as f64 }, w / 4.0 - 0.03, 2.6 - 0.35 * i as f64, if i == 0 { 1.25 } else { 0.85 });
                    let id = if i == 0 { s.a.put(Kind::Terrain, "rock", Mat::Limestone, f) } else { s.a.fix(Kind::Terrain, "rock", Mat::Limestone, f, How::Rests, &[last + k]) };
                    s.a.parts[id].tint = s.r.range(-40.0, 25.0) as i8;
                }
                last = s.a.parts.len() - 4;
            }
            s.say("Cut the blocks", "Dry wooden wedges are driven into holes and made wet. They swell and crack the rock.");
            for i in 0..7 {
                let t = s.r.range(-0.3, 0.3);
                let id = s.a.put(K, "cut block", Mat::Limestone, Form::Block(v(-2.6 + 0.95 * i as f64, -0.9 - (i % 2) as f64 * 0.9, 0.0), v(0.75, 0.6, 0.5), t));
                s.a.parts[id].tint = s.r.range(-20.0, 30.0) as i8;
            }
            s.say("Raise the crane", "A long arm and a rope let three people lift what ten could not.");
            let p = s.a.put(C, "crane post", s.wood, rod(v(3.6, 0.0, -0.7), v(3.6, 0.0, 3.6), 0.14));
            for a in [-0.7, 0.7] {
                s.a.fix(B, "strut", s.wood, rod(v(3.6 + a, 0.0, 0.0), v(3.6, 0.0, 1.5), 0.07), How::Pegged, &[p]);
            }
            let arm = s.a.fix(B, "crane arm", s.wood, Form::Pole(v(4.6, 0.9, 3.3), v(1.4, -1.98, 4.25), 0.12, 0.08), How::Turns, &[p]);
            let rope = s.a.fix(Kind::Railing, "rope", Mat::Rug, rod(v(1.5, -1.89, 4.2), v(1.5, -1.89, 1.9), 0.025), How::Lashed, &[arm]);
            s.a.fix(K, "hanging block", Mat::Limestone, block(1.5, -1.89, 1.35, 0.7, 0.55, 0.55), How::Lashed, &[rope]);
        }
        "claypit" => {
            s.say("Dig the pit", "Clay lies under the soil near water. It is rock that rivers ground to dust.");
            s.a.put(Kind::Terrain, "pit edge", Mat::Earth, Form::Turned(v(0.0, 0.0, -0.2), vec![(2.1, 0.0), (3.0, 0.0), (2.75, 0.42), (2.3, 0.48), (2.0, 0.22)], 18));
            s.a.put(Kind::Terrain, "wet clay", Mat::ClayTile, Form::Turned(v(0.0, 0.0, -0.4), vec![(0.0, 0.0), (2.15, 0.0), (2.1, 0.46), (0.0, 0.42)], 18));
            for i in 0..3 {
                let a = 0.6 + i as f64 * 2.1;
                s.heap(2.0 * cos(a) * 1.75, 2.0 * sin(a) * 1.75, 0.6, Mat::ClayTile);
            }
            s.say("Shape the bricks", "Clay is pressed into a wooden box, turned out, and left in the sun.");
            for i in 0..12 {
                s.a.put(K, "wet brick", Mat::ClayTile, block(-3.4 + (i % 6) as f64 * 0.4, -3.6 - (i / 6) as f64 * 0.35, 0.0, 0.3, 0.16, 0.1));
            }
        }
        "kiln" | "furnace" | "bloomery" => {
            let (r, h, mat, neck) = match id { "kiln" => (1.6, 2.3, Mat::ClayTile, 0.45), "furnace" => (1.05, 2.5, Mat::Mudbrick, 0.6), _ => (1.25, 3.3, Mat::Stone, 0.5) };
            s.say("Build the shaft", "Hot air rises. A tall, narrow oven pulls fresh air in below, and the fire burns hotter.");
            let r = s.vary(r);
            let top = s.oven(0.0, 0.0, r, h, mat, neck);
            s.stack(0.0, 0.0, 0.15 + h, h * 0.4, r * neck * 0.95, mat, top);
            s.say("Fit the bellows", "A leather bag blows air into the fire. More air means more heat.");
            let stand = s.a.put(K, "bellows stand", s.wood, block(-r - 0.95, -0.2, 0.0, 0.9, 0.6, 0.3));
            let bag = s.a.fix(K, "bellows", Mat::Leather, Form::Skin(vec![vec![v(-r - 1.4, -0.45, 0.42), v(-r - 1.4, 0.05, 0.42)], vec![v(-r - 0.5, -0.25, 0.42), v(-r - 0.5, -0.15, 0.42)]], 0.26), How::Rests, &[stand]);
            s.a.fix(O, "air pipe", Mat::ClayTile, rod(v(-r - 0.55, -0.2, 0.42), v(-r * 0.9, -0.2, 0.42), 0.07), How::Fitted, &[bag, 1]);
            s.say("Pile up what goes in and what comes out", match id { "kiln" => "Soft clay goes in. Brick comes out, and water can never soften it again.", "furnace" => "Green stone and charcoal go in. Red metal runs out.", _ => "Rusty rock and charcoal go in. A glowing sponge of iron comes out, to be hammered." });
            for i in 0..12 {
                let (x, y) = (r + 0.7 + (i % 3) as f64 * 0.42, -0.6 + (i / 3 % 2) as f64 * 0.24);
                let id = if i < 6 { s.a.put(K, if id == "kiln" { "brick" } else { "ingot" }, match id { "kiln" => Mat::Brick, "furnace" => Mat::Bronze, _ => Mat::DarkMetal }, block(x, y, 0.0, 0.38, 0.2, 0.16)) } else {
                    let n = s.a.parts.len();
                    s.a.fix(K, if id == "kiln" { "brick" } else { "ingot" }, match id { "kiln" => Mat::Brick, "furnace" => Mat::Bronze, _ => Mat::DarkMetal }, block(x, y, 0.16, 0.38, 0.2, 0.16), How::Rests, &[n - 6])
                };
                s.a.parts[id].tint = s.r.range(-20.0, 20.0) as i8;
            }
            s.heap(-0.4, r + 1.2, 0.7, if id == "kiln" { Mat::ClayTile } else { Mat::DarkMetal });
        }
        "charcoal" => {
            s.say("Stack the wood", "Logs stand close together round a pole, like a tent.");
            s.a.put(K, "centre pole", s.wood, rod(v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.9), 0.09));
            for i in 0..14 {
                let a = i as f64 / 14.0 * TAU;
                s.a.fix(K, "log", s.wood, rod(v(1.35 * cos(a), 1.35 * sin(a), 0.1), v(0.08 * cos(a), 0.08 * sin(a), 1.75), 0.1), How::Rests, &[0]);
            }
            s.say("Cover it with earth", "Without air the wood cannot burn. It only bakes, until almost pure carbon is left.");
            let c = s.a.fix(Kind::Terrain, "earth cover", Mat::Earth, Form::Turned(v(0.0, 0.0, -0.05), vec![(1.55, 0.0), (1.95, 0.0), (1.7, 0.7), (1.05, 1.45), (0.35, 1.95), (0.16, 1.95)], 18), How::Packed, &[1, 5, 9]);
            s.a.hollow(c, 0.3);
            s.a.smoke.push((v(0.0, 0.0, 2.1), 0.5));
            s.logs(2.6, 0.0, 4, 2.0);
            s.heap(-2.9, 0.4, 0.7, Mat::DarkMetal);
        }
        "wall" => {
            s.say("Dig a trench", "A wall is only as good as the ground under it.");
            let f = s.base(0.0, 0.0, 6.6, 1.5, 0.0, Mat::Stone);
            s.say("Lay the courses", "Each stone lies across the joint of two below, so no crack runs through.");
            let mut prev: Vec<(f64, f64, usize)> = vec![(-3.3, 3.3, f)];
            for i in 0..6 {
                let n = 7 + i % 2;
                let mut now = Vec::new();
                for k in 0..n {
                    let (a, b) = (-3.2 + 6.4 * k as f64 / n as f64, -3.2 + 6.4 * (k as f64 + 1.0) / n as f64);
                    let mut on = Vec::new();
                    for q in prev.iter() {
                        if q.1 > a + 0.05 && q.0 < b - 0.05 {
                            on.push(q.2);
                        }
                    }
                    let id = s.a.fix(W, "stone", Mat::Stone, block((a + b) / 2.0, 0.0, 0.46 * i as f64, b - a - 0.02, 1.15 - 0.05 * i as f64, 0.46), How::Mortar, &on);
                    s.a.parts[id].tint = s.r.range(-40.0, 40.0) as i8;
                    now.push((a, b, id));
                }
                prev = now;
            }
            s.say("Top it with teeth", "People stand behind the teeth and look through the gaps.");
            for k in 0..prev.len() / 2 {
                let q = prev[k * 2];
                s.a.fix(W, "merlon", Mat::Stone, block((q.0 + q.1) / 2.0, -0.2, 2.76, 0.72, 0.5, 0.75), How::Mortar, &[q.2]);
            }
        }
        "mine" | "uranium" | "coalmine" => {
            let deep = id != "mine";
            s.say("Cut into the hill", "Follow the coloured rock.");
            let rock = if id == "coalmine" { Mat::DarkMetal } else { Mat::Stone };
            for i in 0..5 {
                let a = (i as f64 - 2.0) * 0.75;
                let q = s.a.put(Kind::Terrain, "rock", if i == 2 { rock } else { Mat::Stone }, Form::Turned(v(2.7 * sin(a), 2.4 - 0.2 * cos(a), -0.4), vec![(0.0, 0.0), (1.9, 0.0), (1.6, 1.5), (0.9, 2.8 + (i % 2) as f64 * 0.6), (0.0, 3.1 + (i % 2) as f64 * 0.6)], 9));
                s.a.parts[q].tint = s.r.range(-30.0, 10.0) as i8;
            }
            s.say("Prop the tunnel", "Two posts and a beam, again and again. The beam creaks before it breaks, and that saves lives.");
            for k in 0..3 {
                let y = -0.6 + 0.9 * k as f64;
                let a = s.a.put(C, "prop", s.wood, rod(v(-0.95, y, -0.2), v(-0.95, y, 2.1), 0.12));
                let b = s.a.put(C, "prop", s.wood, rod(v(0.95, y, -0.2), v(0.95, y, 2.1), 0.12));
                s.a.fix(B, "cap", s.wood, rod(v(-1.2, y, 2.2), v(1.2, y, 2.2), 0.13), How::Pegged, &[a, b]);
            }
            s.a.put(O, "tunnel mouth", Mat::Rubber, block(0.0, 0.7, 0.0, 1.7, 0.4, 2.05));
            s.say("Lay the rails", "A cart that needs ten people on soft ground needs one on rails.");
            let mut ties = Vec::new();
            for i in 0..8 {
                ties.push(s.a.put(K, "sleeper", s.wood, block(0.0, -4.6 + 0.62 * i as f64, -0.05, 1.3, 0.16, 0.12)));
            }
            for x in [-0.42, 0.42] {
                s.a.fix(K, "rail", Mat::Steel, bar(v(x, -4.8, 0.11), v(x, 0.6, 0.11), 0.06, 0.08), How::Nailed, &ties);
            }
            let r = s.a.parts.len();
            let mut ws = Vec::new();
            for y in [-3.4, -2.6] {
                ws.push(s.a.fix(K, "axle and wheels", Mat::DarkMetal, rod(v(-0.5, y, 0.33), v(0.5, y, 0.33), 0.18), How::Rests, &[r - 1, r - 2]));
            }
            let cart = s.a.fix(K, "cart", s.wood, block(0.0, -3.0, 0.48, 0.95, 1.5, 0.62), How::Turns, &ws);
            s.a.hollow(cart, 0.4);
            s.a.fix(K, "ore", if id == "coalmine" { Mat::Rubber } else if id == "uranium" { Mat::Crop } else { Mat::GlazedTile }, Form::Turned(v(0.0, -3.0, 1.05), vec![(0.0, 0.0), (0.44, 0.0), (0.3, 0.22), (0.0, 0.3)], 8), How::Rests, &[cart]);
            if deep {
                s.say("Raise the winding tower", "A wheel at the top carries a rope. One cage goes up while the other goes down.");
                let f = s.base(-4.6, 0.6, 3.2, 3.2, 0.1, Mat::Concrete);
                let h = s.vary(8.5);
                let t = s.lattice(-4.6, 0.6, 0.1, h, 2.6, 1.3, Mat::DarkMetal, f);
                let from = s.a.parts.len();
                let w = s.wheel(v(-4.6, 0.6, h + 1.1), 1.05, 0.2, Mat::DarkMetal, &[t]);
                for k in 0..4 {
                    let a = k as f64 * PI / 4.0;
                    s.a.fix(K, "spoke", Mat::Steel, bar(v(-4.72, 0.6 - 0.95 * cos(a), h + 1.1 - 0.95 * sin(a)), v(-4.72, 0.6 + 0.95 * cos(a), h + 1.1 + 0.95 * sin(a)), 0.06, 0.06), How::Riveted, &[w]);
                }
                let to = s.a.parts.len();
                s.a.spins.push(Spin { from, to, at: v(-4.6, 0.6, h + 1.1), axis: v(1.0, 0.0, 0.0), speed: 0.25 });
                s.hall(-4.2, 5.2, 6.4, 4.2, 3.2, if id == "coalmine" { Mat::Brick } else { Mat::Steel }, false);
                s.heap(3.4, -2.6, 1.6, if id == "coalmine" { Mat::Rubber } else { Mat::Crop });
            } else {
                s.heap(2.5, -2.4, 1.0, Mat::GlazedTile);
            }
        }
        "scribe" | "foundry" | "glassworks" | "steelpot" | "papermill" | "powdermill" => {
            let (w, d) = (s.vary(5.2), s.vary(4.0));
            let h = s.vary(2.7);
            s.house(0.0, 0.0, w, d, h);
            let x = w / 2.0;
            match id {
                "scribe" => {
                    s.say("Set out the tables", "Marks pressed in clay stay when the speaker has gone home.");
                    for i in 0..2 {
                        let y = -d / 2.0 - 1.3;
                        let q = -1.6 + 3.2 * i as f64;
                        let mut legs = Vec::new();
                        for (a, b) in [(-0.55, -0.25), (0.55, -0.25), (0.55, 0.25), (-0.55, 0.25)] {
                            legs.push(s.a.put(K, "table leg", s.wood, rod(v(q + a, y + b, 0.0), v(q + a, y + b, 0.7), 0.04)));
                        }
                        let t = s.a.fix(K, "table", Mat::Timber, block(q, y, 0.7, 1.4, 0.75, 0.06), How::Pegged, &legs);
                        for k in 0..3 {
                            s.a.fix(K, "tablet", Mat::ClayTile, Form::Block(v(q - 0.4 + 0.4 * k as f64, y, 0.76), v(0.26, 0.34, 0.05), 0.2 * k as f64), How::Rests, &[t]);
                        }
                    }
                }
                "powdermill" => {
                    s.say("Keep the barrels apart", "One spark is enough. The roof is light on purpose, so that a blast goes up and not out.");
                    s.barrels(x + 1.3, -1.0, 9, s.wood);
                }
                "papermill" => {
                    s.say("Hang the sheets", "Rags are beaten to pulp in water. A sieve lifts a thin layer, and it dries into a sheet.");
                    for k in 0..2 {
                        let y = -0.9 + 1.8 * k as f64;
                        let a = s.a.put(C, "post", s.wood, rod(v(x + 0.9, y, -0.4), v(x + 0.9, y, 1.9), 0.06));
                        let b = s.a.put(C, "post", s.wood, rod(v(x + 3.7, y, -0.4), v(x + 3.7, y, 1.9), 0.06));
                        let l = s.a.fix(Kind::Railing, "line", Mat::Rug, rod(v(x + 0.9, y, 1.8), v(x + 3.7, y, 1.8), 0.02), How::Lashed, &[a, b]);
                        for i in 0..5 {
                            s.a.fix(O, "paper", Mat::Linen, block(x + 1.25 + 0.53 * i as f64, y, 1.05, 0.44, 0.02, 0.76), How::Hung, &[l]);
                        }
                    }
                }
                _ => {
                    s.say("Build the furnace", match id { "foundry" => "Nine parts of copper and one part of tin melt together into something harder than both.", "glassworks" => "Sand and ash melt and glow. While soft, the glass can be blown like a bubble.", _ => "Iron and charcoal are sealed in small pots and kept white hot for days." });
                    let r = if id == "glassworks" { 1.7 } else { 1.1 };
                    let hh = if id == "glassworks" { 3.6 } else { 2.2 };
                    let t = s.oven(x + r + 1.0, 0.0, r, hh, if id == "steelpot" { Mat::Stone } else { Mat::Brick }, 0.4);
                    s.stack(x + r + 1.0, 0.0, 0.15 + hh, 2.6, r * 0.38, Mat::Brick, t);
                    for i in 0..5 {
                        let q = v(x + 0.6 + 0.62 * i as f64, -r - 1.4, 0.0);
                        s.a.put(K, "pot", match id { "foundry" => Mat::Bronze, "glassworks" => Mat::Glass, _ => Mat::ClayTile }, Form::Turned(q, vec![(0.0, 0.0), (0.15, 0.0), (0.25, 0.22), (0.12, 0.42), (0.16, 0.5), (0.0, 0.46)], 12));
                    }
                }
            }
        }
        "dock" => {
            s.say("Drive the piles", "A heavy stone falls on the pile again and again, until it goes no deeper.");
            let l = s.vary(13.0);
            let n = (l / 2.2) as usize;
            let mut caps = Vec::new();
            for i in 0..n {
                let y = 1.5 - i as f64 * 2.2;
                let mut p = Vec::new();
                for x in [-1.5, 1.5] {
                    p.push(s.a.put(C, "pile", Mat::DarkTimber, rod(v(x, y, -5.0), v(x, y, 1.5), 0.17)));
                }
                caps.push(s.a.fix(B, "cap beam", s.wood, bar(v(-1.8, y, 0.9), v(1.8, y, 0.9), 0.2, 0.24), How::Bolted, &p));
            }
            s.say("Lay the deck", "Gaps between the boards let the spray through.");
            for i in 0..8 {
                let x = -1.54 + i as f64 * 0.44;
                let id = s.a.fix(Kind::Slab, "deck board", Mat::Timber, block(x, 1.9 - l / 2.0 + 0.2, 1.02, 0.4, l, 0.07), How::Nailed, &[caps[0], caps[n - 1], caps[n / 2]]);
                s.a.parts[id].tint = s.r.range(-25.0, 25.0) as i8;
            }
            s.say("Raise the crane", "Goods swing from ship to shore without touching the water.");
            let cy = 1.5 - (n - 2) as f64 * 2.2;
            let f = s.a.fix(C, "crane post", s.wood, rod(v(1.1, cy, 1.0), v(1.1, cy, 5.2), 0.15), How::Pegged, &[caps[n - 2], n * 3 + 6]);
            let arm = s.a.fix(B, "crane arm", s.wood, Form::Pole(v(1.0, cy, 3.0), v(4.4, cy, 5.8), 0.13, 0.09), How::Turns, &[f]);
            let rope = s.a.fix(Kind::Railing, "rope", Mat::Rug, rod(v(4.3, cy, 5.7), v(4.3, cy, 3.2), 0.025), How::Lashed, &[arm]);
            s.a.fix(K, "crate", Mat::Timber, block(4.3, cy, 2.35, 0.9, 0.9, 0.85), How::Lashed, &[rope]);
            for (i, mat) in [Mat::Timber, Mat::ClayTile, Mat::SignBlue].iter().enumerate() {
                s.a.fix(K, "crate", *mat, block(-1.0 + 0.12 * i as f64, -l * 0.3 - 1.1 * i as f64, 1.09, 0.85, 0.85, 0.8), How::Rests, &[n * 3 + 1]);
            }
            s.house(0.0, 5.0, 4.6, 3.6, 2.5);
        }
        "tower" | "lookout" => {
            let light = id == "lookout";
            let r = s.vary(if light { 1.9 } else { 1.8 });
            let h = s.vary(if light { 13.0 } else { 7.6 });
            s.say("Set the foot", "A tall thing needs a wide foot.");
            let f = s.a.put(F, "foot", Mat::Stone, Form::Turned(v(0.0, 0.0, -0.8), vec![(0.0, 0.0), (r * 1.35, 0.0), (r * 1.25, 1.2), (0.0, 1.2)], 20));
            s.say("Lay ring upon ring", "In a round tower every stone presses on its neighbours, and none can fall inwards.");
            let n = (h / 1.1) as usize;
            let mut last = f;
            let top = if light { 0.62 } else { 0.86 };
            for i in 0..n {
                let (a, b) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
                let id = s.a.fix(W, "ring", if light && (i / 2) % 2 == 1 { Mat::RedPaint } else if light { Mat::Whitewash } else { Mat::Stone }, Form::Turned(v(0.0, 0.0, 0.4 + h * a), vec![(0.0, 0.0), (r * lerp(1.0, top, a), 0.0), (r * lerp(1.0, top, b), h / n as f64), (0.0, h / n as f64)], 20), How::Mortar, &[last]);
                s.a.hollow(id, 0.5);
                s.a.parts[id].tint = s.r.range(-22.0, 22.0) as i8;
                last = id;
            }
            s.a.fix(Kind::Door, "door", Mat::DoorWood, block(0.0, -r * 0.98, 0.4, 0.95, 0.25, 1.9), How::Turns, &[f + 1]);
            for i in 0..3 {
                let t = 0.35 + 0.2 * i as f64;
                s.a.fix(Kind::Window, "window", Mat::Lamp, block(0.0, -r * lerp(1.0, top, t) * 0.98, 0.4 + h * t, 0.35, 0.16, 0.7), How::Fitted, &[f + 1 + (n as f64 * t) as usize]);
            }
            let z = 0.4 + h;
            let q = r * top;
            s.say("Lay the platform", "From here one person sees further than a hundred on the beach.");
            let deck = s.a.fix(Kind::Slab, "platform", if light { Mat::DarkMetal } else { s.wood }, Form::Turned(v(0.0, 0.0, z), vec![(0.0, 0.0), (q * 1.5, 0.0), (q * 1.55, 0.22), (0.0, 0.22)], 20), How::Mortar, &[last]);
            let mut posts = Vec::new();
            for i in 0..8 {
                let a = (i as f64 + 0.5) / 8.0 * TAU;
                let p = v(q * 1.42 * cos(a), q * 1.42 * sin(a), z + 0.2);
                posts.push(s.a.fix(Kind::Railing, "post", if light { Mat::DarkMetal } else { s.wood }, rod(p, v(p.x, p.y, z + if light { 1.2 } else { 2.5 }), 0.06), How::Fitted, &[deck]));
            }
            let mut line = Vec::new();
            for i in 0..9 {
                let a = (i as f64 + 0.5) / 8.0 * TAU;
                line.push(v(q * 1.42 * cos(a), q * 1.42 * sin(a), z + 1.15));
            }
            s.a.fix(Kind::Railing, "rail", if light { Mat::DarkMetal } else { s.wood }, Form::Path(line, 0.08, 0.08), How::Pegged, &posts);
            if light {
                s.say("Light the lamp", "A curved glass bends the light into one beam that ships see from thirty kilometres away.");
                let room = s.a.fix(Kind::Window, "lamp room", Mat::Lamp, Form::Turned(v(0.0, 0.0, z + 0.2), vec![(0.0, 0.0), (q * 0.72, 0.0), (q * 0.72, 1.5), (0.0, 1.5)], 12), How::Bolted, &[deck]);
                s.a.hollow(room, 0.05);
                for i in 0..6 {
                    let a = i as f64 / 6.0 * TAU;
                    s.a.fix(C, "lamp bar", Mat::DarkMetal, rod(v(q * 0.74 * cos(a), q * 0.74 * sin(a), z + 0.2), v(q * 0.74 * cos(a), q * 0.74 * sin(a), z + 1.7), 0.04), How::Bolted, &[deck]);
                }
                s.a.fix(Kind::Roof, "cap", Mat::DarkMetal, Form::Turned(v(0.0, 0.0, z + 1.7), vec![(0.0, 0.0), (q * 0.95, 0.0), (q * 0.6, 0.5), (q * 0.1, 0.9), (0.0, 1.4)], 16), How::Bolted, &[room]);
            } else {
                s.a.fix(Kind::Roof, "roof", s.roof, Form::Turned(v(0.0, 0.0, z + 2.45), vec![(0.0, 0.0), (q * 1.75, -0.1), (q * 0.9, 0.95), (0.0, 1.9)], 16), How::Pegged, &posts);
                let n = s.a.parts.len() - 1;
                s.a.hollow(n, 0.15);
            }
        }
        "castle" => {
            let w = s.vary(10.0);
            s.say("Choose firm ground", "Rock is best. Nobody can dig a tunnel under it.");
            let f = s.base(0.0, 0.0, w + 3.4, w + 3.4, 0.1, Mat::Stone);
            s.say("Raise the walls", "Two faces of cut stone, with rubble and mortar between them.");
            let top = s.courses(0.0, 0.0, 0.1, w, w, 5.4, 0.9, 6, Mat::Stone, f, 2.0);
            let n = (w / 1.4) as usize;
            for i in 0..n {
                let x = -w / 2.0 + (i as f64 + 0.5) * w / n as f64;
                s.a.fix(W, "merlon", Mat::Stone, block(x, w / 2.0 - 0.3, 5.5, 0.7, 0.5, 0.75), How::Mortar, &[top]);
                s.a.fix(W, "merlon", Mat::Stone, block(x, -w / 2.0 + 0.3, 5.5, 0.7, 0.5, 0.75), How::Mortar, &[top - 1]);
            }
            s.say("Build the corner towers", "From a round tower you can see along two walls at once, and a ram slides off it.");
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (x, y) = (a * w / 2.0, b * w / 2.0);
                let mut last = f;
                for i in 0..7 {
                    last = s.a.fix(W, "tower ring", Mat::Stone, Form::Turned(v(x, y, 0.1 + 1.2 * i as f64), vec![(0.0, 0.0), (1.7 - 0.02 * i as f64, 0.0), (1.68 - 0.02 * i as f64, 1.2), (0.0, 1.2)], 16), How::Mortar, &[last]);
                    s.a.hollow(last, 0.55);
                    s.a.parts[last].tint = s.r.range(-22.0, 22.0) as i8;
                }
                let c = s.a.fix(W, "tower crown", Mat::Limestone, Form::Turned(v(x, y, 8.5), vec![(0.0, 0.0), (1.95, 0.25), (1.95, 0.9), (0.0, 0.9)], 16), How::Mortar, &[last]);
                s.a.fix(Kind::Roof, "tower roof", s.roof, Form::Turned(v(x, y, 9.4), vec![(0.0, 0.0), (2.1, 0.0), (1.0, 1.7), (0.0, 3.4)], 16), How::Pegged, &[c]);
            }
            s.say("Build the keep", "The last safe place. Its door is high above the ground.");
            let keep = s.courses(0.0, 0.8, 0.1, 4.6, 4.2, 11.0, 0.8, 9, Mat::Limestone, f, 0.0);
            for i in 0..3 {
                s.a.fix(Kind::Window, "window", Mat::Lamp, block(-1.1 + 1.1 * i as f64, 0.8 - 2.1, 7.5, 0.4, 0.14, 1.0), How::Fitted, &[keep - 1 - 4 * 2]);
            }
            let floor = s.a.fix(Kind::Slab, "keep floor", s.wood, block(0.0, 0.8, 11.1, 5.2, 4.8, 0.25), How::Rests, &[keep]);
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                s.a.fix(W, "turret", Mat::Limestone, Form::Turned(v(a * 2.3, 0.8 + b * 2.1, 11.35), vec![(0.0, 0.0), (0.7, 0.0), (0.7, 1.3), (0.0, 1.3)], 12), How::Mortar, &[floor]);
            }
            s.a.fix(Kind::Door, "gate", Mat::DoorWood, block(0.0, -w / 2.0 + 0.3, 0.1, 2.0, 0.2, 3.6), How::Turns, &[f]);
        }
        "ballista" => {
            s.say("Frame the base", "Heavy timber, because everything that throws forward also kicks back.");
            let mut long = Vec::new();
            for x in [-0.9, 0.9] {
                long.push(s.a.put(B, "side beam", s.wood, bar(v(x, -1.9, 0.45), v(x, 1.9, 0.45), 0.26, 0.3)));
            }
            for y in [-1.6, 0.0, 1.6] {
                s.a.fix(B, "cross beam", s.wood, bar(v(-1.05, y, 0.45), v(1.05, y, 0.45), 0.2, 0.22), How::Pegged, &long);
            }
            for y in [-1.3, 1.3] {
                for x in [-1.18, 1.18] {
                    s.wheel(v(x, y, 0.42), 0.42, 0.14, Mat::DarkTimber, &[if x < 0.0 { long[0] } else { long[1] }]);
                }
            }
            s.say("Raise the A frames", "Two triangles hold the axle. A triangle cannot change its shape.");
            let mut legs = Vec::new();
            for x in [-0.8, 0.8] {
                for y in [-1.4, 1.4] {
                    legs.push(s.a.fix(C, "leg", s.wood, bar(v(x, y, 0.5), v(x, 0.0, 3.2), 0.16, 0.16), How::Pegged, &[if x < 0.0 { long[0] } else { long[1] }]));
                }
            }
            let axle = s.a.fix(B, "axle", Mat::DarkMetal, rod(v(-1.0, 0.0, 3.2), v(1.0, 0.0, 3.2), 0.09), How::Turns, &legs);
            s.say("Hang the arm and the weight", "The heavy box falls a little way, and the long end flies a long way. That is a lever.");
            let arm = s.a.fix(B, "arm", s.wood, Form::Pole(v(0.0, 1.2, 3.95), v(0.0, -4.0, 0.72), 0.16, 0.08), How::Turns, &[axle]);
            let id = s.a.fix(K, "weight box", Mat::DarkTimber, block(0.0, 1.15, 2.7, 0.85, 0.85, 1.2), How::Hung, &[arm]);
            s.a.hollow(id, 1.0);
            s.a.fix(K, "sling", Mat::Leather, Form::Path(vec![v(0.0, -4.0, 0.72), v(0.0, -2.6, 0.25), v(0.0, -1.4, 0.2)], 0.1, 0.03), How::Lashed, &[arm]);
            for i in 0..5 {
                s.a.put(K, "stone ball", Mat::Stone, Form::Turned(v(1.9 + 0.5 * (i % 3) as f64, 0.5 - 0.6 * (i / 3) as f64, 0.0), vec![(0.0, 0.0), (0.18, 0.05), (0.24, 0.22), (0.17, 0.4), (0.0, 0.46)], 10));
            }
        }
        "windmill" => {
            let r = s.vary(2.2);
            let h = s.vary(7.4);
            s.say("Build the tower", "It must be tall, because the wind near the ground is weak.");
            let f = s.a.put(F, "foot", Mat::Stone, Form::Turned(v(0.0, 0.0, -0.7), vec![(0.0, 0.0), (r * 1.2, 0.0), (r * 1.12, 1.0), (0.0, 1.0)], 16));
            let mut last = f;
            for i in 0..7 {
                let (a, b) = (i as f64 / 7.0, (i as f64 + 1.0) / 7.0);
                last = s.a.fix(W, "tower ring", s.wall, Form::Turned(v(0.0, 0.0, 0.3 + h * a), vec![(0.0, 0.0), (r * (1.0 - 0.36 * a), 0.0), (r * (1.0 - 0.36 * b), h / 7.0), (0.0, h / 7.0)], 16), How::Mortar, &[last]);
                s.a.hollow(last, 0.3);
                s.a.parts[last].tint = if i % 2 == 0 { 8 } else { -8 };
            }
            s.a.fix(Kind::Door, "door", Mat::DoorWood, block(0.0, -r * 0.99, 0.3, 0.95, 0.24, 1.95), How::Turns, &[f + 1]);
            for i in 0..2 {
                // The tower narrows, so the window goes where its wall is.
                let part = 0.45 + 0.27 * i as f64;
                let ring = min((part * 7.0).floor(), 6.0) as usize;
                s.a.fix(Kind::Window, "window", Mat::Lamp, block(0.0, 0.06 - r * (1.0 - 0.36 * part), 0.3 + h * part - 0.35, 0.5, 0.3, 0.7), How::Fitted, &[f + 1 + ring]);
            }
            let z = 0.3 + h;
            let q = r * 0.66;
            s.say("Set the cap", "The whole cap turns, so that the sails can face any wind.");
            let cap = s.a.fix(Kind::Roof, "cap", s.roof, Form::Turned(v(0.0, 0.0, z), vec![(0.0, 0.0), (q * 1.12, 0.0), (q * 1.05, 0.7), (q * 0.7, 1.4), (0.0, 1.8)], 16), How::Turns, &[last]);
            s.a.hollow(cap, 0.15);
            let hub = v(0.0, -q - 0.75, z + 0.75);
            let from = s.a.parts.len();
            let ax = s.a.fix(B, "axle", s.wood, rod(v(0.0, 0.3, z + 0.75), hub, 0.17), How::Turns, &[cap]);
            s.say("Fit the sails", "Each sail is twisted a little, like a propeller. The wind pushes it sideways.");
            let l = min(h * 0.72, 5.4);
            for i in 0..4 {
                let a = i as f64 * PI / 2.0 + 0.4;
                let at = |t: f64, w: f64, y: f64| v(cos(a) * t - sin(a) * w, hub.y + 0.06 + y, hub.z + sin(a) * t + cos(a) * w);
                let spar = s.a.fix(B, "sail beam", s.wood, Form::Pole(at(0.0, 0.0, 0.0), at(l, 0.0, 0.0), 0.1, 0.05), How::Pegged, &[ax]);
                s.a.fix(O, "sail cloth", Mat::Linen, Form::Skin(vec![vec![at(l * 0.18, 0.0, -0.06), at(l * 0.98, 0.0, -0.05)], vec![at(l * 0.18, 1.15, 0.28), at(l * 0.98, 1.05, 0.08)]], 0.02), How::Lashed, &[spar]);
                for k in 0..5 {
                    let t = l * (0.2 + 0.19 * k as f64);
                    s.a.fix(B, "sail bar", s.wood, rod(at(t, -0.05, 0.0), at(t, 1.12, 0.3 - 0.05 * k as f64), 0.025), How::Pegged, &[spar]);
                }
            }
            let to = s.a.parts.len();
            s.a.spins.push(Spin { from, to, at: hub, axis: v(0.0, 1.0, 0.0), speed: 0.14 });
        }
        "watermill" => {
            let (w, d) = (4.4, s.vary(4.0));
            s.house(0.0, 0.0, w, d, 2.9);
            s.say("Hang the wheel", "The river falls into the buckets, and its weight turns the wheel all day and all night.");
            let r = s.vary(1.8);
            let c = v(w / 2.0 + 1.0, 0.0, r + 0.15);
            let mut st = Vec::new();
            for q in [0.35, 1.65] {
                st.push(s.a.put(C, "bearing block", Mat::Stone, block(w / 2.0 + q, 0.0, -0.4, 0.3, 0.7, c.z + 0.4)));
            }
            let from = s.a.parts.len();
            let ax = s.a.fix(B, "axle", s.wood, rod(v(c.x - 0.95, 0.0, c.z), v(c.x + 0.95, 0.0, c.z), 0.13), How::Turns, &st);
            let n = 12;
            let mut arms = Vec::new();
            for q in [-0.4, 0.4] {
                for i in 0..n / 2 {
                    let a = i as f64 / n as f64 * TAU * 2.0;
                    arms.push(s.a.fix(B, "spoke", s.wood, bar(v(c.x + q, 0.0, c.z), v(c.x + q, r * cos(a), c.z + r * sin(a)), 0.09, 0.09), How::Pegged, &[ax]));
                }
                let mut line = Vec::new();
                for i in 0..n + 1 {
                    let a = i as f64 / n as f64 * TAU;
                    line.push(v(c.x + q, r * cos(a), c.z + r * sin(a)));
                }
                let k = arms.len();
                arms.push(s.a.fix(B, "rim", s.wood, Form::Path(line, 0.1, 0.22), How::Pegged, &[arms[k - 1], arms[k - 3], arms[k - 5]]));
            }
            for i in 0..n {
                let a = i as f64 / n as f64 * TAU;
                s.a.fix(K, "bucket", Mat::Timber, bar(v(c.x - 0.46, r * 1.0 * cos(a), c.z + r * 1.0 * sin(a)), v(c.x + 0.46, r * 1.0 * cos(a), c.z + r * 1.0 * sin(a)), 0.34, 0.06), How::Nailed, &[arms[n / 2], arms[n + 1]]);
            }
            let to = s.a.parts.len();
            s.a.spins.push(Spin { from, to, at: c, axis: v(1.0, 0.0, 0.0), speed: 0.1 });
        }
        "school" => {
            let w = s.vary(10.0);
            let d = 6.6;
            s.say("Lay the steps", "Everyone can see the building from far away, and that is the idea.");
            let mut f = 0;
            for i in 0..3 {
                let g = 0.8 * (2 - i) as f64;
                let q = block(0.0, 0.0, if i == 0 { -0.6 } else { 0.2 * i as f64 }, w + g, d + g, if i == 0 { 0.8 } else { 0.2 });
                f = if i == 0 { s.a.put(F, "step", Mat::Limestone, q) } else { s.a.fix(F, "step", Mat::Limestone, q, How::Mortar, &[f]) };
            }
            s.say("Raise walls and columns", "A column is a tree made of stone. It carries weight very well when it stands straight.");
            let back = s.courses(0.0, 0.8, 0.6, w * 0.84, d * 0.68, 4.0, 0.45, 5, Mat::Limestone, f, 1.3);
            let mut cols = Vec::new();
            for i in 0..6 {
                let x = (i as f64 - 2.5) * w * 0.17;
                cols.push(s.a.fix(C, "column", Mat::Marble, Form::Turned(v(x, -d / 2.0 + 0.5, 0.6), vec![(0.0, 0.0), (0.42, 0.0), (0.42, 0.18), (0.31, 0.25), (0.26, 3.6), (0.42, 3.85), (0.42, 4.0), (0.0, 4.0)], 16), How::Rests, &[f]));
            }
            s.say("Lay the great beam", "Long stones reach from column to column.");
            let beam = s.a.fix(B, "great beam", Mat::Limestone, block(0.0, 0.0, 4.6, w * 0.95, d * 0.98, 0.55), How::Rests, &cols);
            s.a.join(beam, back, How::Rests);
            s.a.hollow(beam, 0.4);
            for e in [-1.0, 1.0] {
                s.a.fix(Kind::Roof, "roof side", s.roof, Form::Skin(vec![vec![v(e * w * 0.5, -d / 2.0 - 0.1, 5.18), v(e * w * 0.5, d / 2.0 + 0.1, 5.18)], vec![v(0.0, -d / 2.0 - 0.1, 6.7), v(0.0, d / 2.0 + 0.1, 6.7)]], 0.14), How::Mortar, &[beam]);
            }
            for y in [-d / 2.0 + 0.1, d / 2.0 - 0.1] {
                s.a.fix(W, "pediment", Mat::Marble, Form::Skin(vec![vec![v(-w * 0.46, y, 5.12), v(w * 0.46, y, 5.12)], vec![v(-0.06, y, 6.5), v(0.06, y, 6.5)]], 0.16), How::Mortar, &[beam]);
            }
            s.say("Close the dome", "Rings of stone, each a little smaller. Every ring is locked before the next begins.");
            let mut last = beam;
            for i in 0..5 {
                let (a, b) = (i as f64 / 5.0 * PI / 2.0, (i as f64 + 1.0) / 5.0 * PI / 2.0);
                let z = 5.15 + 0.9;
                last = if i == 0 { s.a.fix(W, "drum", Mat::Limestone, Form::Turned(v(0.0, 0.9, 5.15), vec![(0.0, 0.0), (2.05, 0.0), (2.05, 0.95), (0.0, 0.95)], 20), How::Mortar, &[last]) } else { last };
                last = s.a.fix(Kind::Vault, "dome ring", Mat::SignBlue, Form::Turned(v(0.0, 0.9, z), vec![(0.0, 1.9 * sin(a)), (1.95 * cos(a), 1.9 * sin(a)), (1.95 * cos(b), 1.9 * sin(b)), (0.0, 1.9 * sin(b))], 20), How::Mortar, &[last]);
                s.a.hollow(last, 0.2);
            }
            s.a.fix(O, "gold top", Mat::Gold, Form::Pole(v(0.0, 0.9, 7.9), v(0.0, 0.9, 8.9), 0.12, 0.02), How::Fitted, &[last]);
        }
        "cannon" | "artillery" | "mg" => {
            if id == "mg" {
                s.say("Fill the sandbags", "Loose sand stops what goes straight through wood.");
                let mut prev: Vec<usize> = Vec::new();
                for k in 0..4 {
                    let mut now = Vec::new();
                    for i in 0..9 {
                        let a = PI + (i as f64 + if k % 2 == 0 { 0.5 } else { 0.0 }) / 9.0 * PI;
                        let f = Form::Block(v(1.8 * cos(a), 1.8 * sin(a), 0.27 * k as f64), v(0.66, 0.42, 0.28), a + PI / 2.0);
                        let id = if k == 0 { s.a.put(W, "sandbag", Mat::Felt, f) } else { s.a.fix(W, "sandbag", Mat::Felt, f, How::Rests, &[prev[i]]) };
                        s.a.parts[id].tint = s.r.range(-30.0, 30.0) as i8;
                        now.push(id);
                    }
                    prev = now;
                }
                s.say("Set the stand", "Three legs always stand firm, on any ground.");
                let mut legs = Vec::new();
                for i in 0..3 {
                    let a = i as f64 / 3.0 * TAU + PI / 2.0;
                    legs.push(s.a.put(C, "leg", Mat::DarkMetal, rod(v(0.6 * cos(a), -0.7 + 0.6 * sin(a), 0.0), v(0.0, -0.7, 1.15), 0.035)));
                }
                let q = s.a.fix(K, "receiver", Mat::DarkMetal, block(0.0, -0.75, 1.12, 0.16, 0.6, 0.2), How::Turns, &legs);
                s.barrel(0.0, -1.0, 1.24, 1.1, 0.035, 0.02, Mat::DarkMetal, q);
            } else if id == "cannon" {
                s.say("Cast the barrel", "Bronze is poured round a core of clay. When it has cooled, the core is broken out.");
                let f = s.base(0.0, 0.0, 3.8, 3.4, 0.25, Mat::Stone);
                let mut wheels = Vec::new();
                for x in [-0.7, 0.7] {
                    wheels.push(s.wheel(v(x, -0.5, 0.75), 0.5, 0.12, Mat::DarkTimber, &[f]));
                }
                let ax = s.a.fix(B, "axle", s.wood, rod(v(-0.75, -0.5, 0.75), v(0.75, -0.5, 0.75), 0.09), How::Turns, &wheels);
                let mut cheeks = Vec::new();
                for x in [-0.42, 0.42] {
                    cheeks.push(s.a.fix(K, "carriage side", s.wood, Form::Skin(vec![vec![v(x, -0.9, 0.6), v(x, 1.3, 0.45)], vec![v(x, -0.9, 1.25), v(x, 0.9, 0.85)]], 0.14), How::Pegged, &[ax]));
                }
                s.a.fix(B, "bed", s.wood, bar(v(-0.45, 1.0, 0.55), v(0.45, 1.0, 0.55), 0.3, 0.2), How::Pegged, &cheeks);
                s.a.fix(K, "tail block", s.wood, block(0.0, 1.05, 0.25, 0.7, 0.4, 0.22), How::Rests, &[f]);
                let n = s.a.parts.len();
                s.a.join(n - 1, n - 2, How::Rests);
                let pins = s.a.fix(O, "pins", Mat::Bronze, rod(v(-0.5, -0.45, 1.22), v(0.5, -0.45, 1.22), 0.08), How::Rests, &cheeks);
                s.barrel(0.0, 0.7, 1.15, 2.6, 0.24, 0.1, Mat::Bronze, pins);
                s.say("Stack the shot", "A pile of balls holds itself up, four below and one on top.");
                for i in 0..6 {
                    s.a.fix(K, "shot", Mat::DarkMetal, Form::Turned(v(1.25 + 0.34 * (i % 2) as f64, 0.2 + 0.34 * (i / 2) as f64, 0.25), vec![(0.0, 0.0), (0.12, 0.04), (0.16, 0.16), (0.12, 0.28), (0.0, 0.32)], 10), How::Rests, &[f]);
                }
            } else {
                s.say("Pour the ring", "The gun kicks with the weight of a truck. Concrete takes the blow.");
                let f = s.a.put(F, "gun ring", Mat::Concrete, Form::Turned(v(0.0, 0.0, -0.7), vec![(0.0, 0.0), (2.7, 0.0), (2.5, 0.9), (0.0, 0.9)], 20));
                let from = s.a.parts.len();
                let t = s.a.fix(K, "turntable", Mat::DarkMetal, Form::Turned(v(0.0, 0.0, 0.2), vec![(0.0, 0.0), (1.5, 0.0), (1.5, 0.3), (0.0, 0.3)], 20), How::Turns, &[f]);
                let mut c = Vec::new();
                for x in [-0.6, 0.6] {
                    c.push(s.a.fix(K, "cradle", Mat::Moss, Form::Skin(vec![vec![v(x, -0.9, 0.5), v(x, 1.1, 0.5)], vec![v(x, -0.4, 1.9), v(x, 0.5, 1.9)]], 0.18), How::Bolted, &[t]));
                }
                let p = s.a.fix(B, "pin", Mat::Steel, rod(v(-0.75, 0.0, 1.75), v(0.75, 0.0, 1.75), 0.13), How::Turns, &c);
                s.say("Mount the barrel", "Spiral grooves inside make the shell spin, and a spinning shell flies straight.");
                let up = s.r.range(0.45, 0.75);
                s.barrel(0.0, 0.55, 1.45, 5.8, 0.19, up, Mat::Steel, p);
                s.a.fix(W, "shield", Mat::Moss, Form::Skin(vec![vec![v(-1.25, -0.75, 0.55), v(1.25, -0.75, 0.55)], vec![v(-1.1, -0.35, 1.35), v(1.1, -0.35, 1.35)]], 0.07), How::Bolted, &c);
                let to = s.a.parts.len();
                s.a.spins.push(Spin { from, to, at: v(0.0, 0.0, 0.2), axis: v(0.0, 0.0, 1.0), speed: 0.0 });
                s.barrels(3.2, -0.8, 6, Mat::Bronze);
            }
        }
        "rail" => {
            s.say("Lay sleepers on gravel", "Gravel lets water run away and spreads the weight of the train.");
            let l = 13.0;
            s.a.put(F, "gravel", Mat::Stone, Form::Skin(vec![vec![v(-1.5, -l / 2.0, 0.0), v(-1.5, l / 2.0, 0.0)], vec![v(-1.1, -l / 2.0, 0.16), v(-1.1, l / 2.0, 0.16)], vec![v(1.1, -l / 2.0, 0.16), v(1.1, l / 2.0, 0.16)], vec![v(1.5, -l / 2.0, 0.0), v(1.5, l / 2.0, 0.0)]], 0.2));
            let mut t = Vec::new();
            for i in 0..18 {
                t.push(s.a.fix(K, "sleeper", s.wood, block(0.0, -l / 2.0 + 0.4 + 0.71 * i as f64, 0.22, 2.0, 0.24, 0.16), How::Packed, &[0]));
            }
            for x in [-0.72, 0.72] {
                s.a.fix(K, "rail", Mat::Steel, bar(v(x, -l / 2.0, 0.46), v(x, l / 2.0, 0.46), 0.08, 0.16), How::Nailed, &t);
            }
            let (r0, r1) = (19, 20);
            s.say("Build the locomotive", "Fire heats water in a long boiler. Steam pushes a piston, and rods turn the wheels.");
            let mut w = Vec::new();
            for y in [-3.4, -2.3, -1.2] {
                for x in [-0.72, 0.72] {
                    w.push(s.wheel(v(x, y, 1.02), 0.48, 0.12, Mat::RedPaint, &[if x < 0.0 { r0 } else { r1 }]));
                }
            }
            for q in [0, 2, 4] {
                s.a.fix(B, "axle", Mat::Steel, rod(v(-0.72, -3.4 + 0.55 * q as f64, 1.02), v(0.72, -3.4 + 0.55 * q as f64, 1.02), 0.07), How::Fitted, &[w[q], w[q + 1]]);
            }
            let n = s.a.parts.len();
            let bed = s.a.fix(B, "frame", Mat::DarkMetal, block(0.0, -2.1, 1.05, 1.1, 4.6, 0.3), How::Turns, &[n - 1, n - 2, n - 3]);
            let boiler = s.a.fix(K, "boiler", Mat::GlazedTile, rod(v(0.0, -4.3, 2.0), v(0.0, -0.9, 2.0), 0.68), How::Riveted, &[bed]);
            s.a.hollow(boiler, 0.15);
            for y in [-4.0, -2.9, -1.8] {
                s.a.fix(O, "boiler band", Mat::Gold, rod(v(0.0, y - 0.05, 2.0), v(0.0, y + 0.05, 2.0), 0.71), How::Riveted, &[boiler]);
            }
            s.stack(0.0, -3.8, 2.6, 1.1, 0.24, Mat::Steel, boiler);
            s.a.fix(O, "steam dome", Mat::Gold, Form::Turned(v(0.0, -2.35, 2.6), vec![(0.0, 0.0), (0.28, 0.0), (0.28, 0.25), (0.15, 0.45), (0.0, 0.5)], 12), How::Riveted, &[boiler]);
            let cab = s.a.fix(W, "cab", Mat::GlazedTile, block(0.0, -0.2, 1.35, 1.7, 1.5, 1.7), How::Riveted, &[bed]);
            s.a.hollow(cab, 0.05);
            for x in [-0.86, 0.86] {
                s.a.fix(Kind::Window, "window", Mat::Lamp, block(x, -0.2, 2.15, 0.05, 0.8, 0.6), How::Fitted, &[cab]);
            }
            s.a.fix(Kind::Roof, "cab roof", Mat::DarkMetal, block(0.0, -0.2, 3.05, 2.0, 1.8, 0.1), How::Riveted, &[cab]);
            s.say("Couple the wagon", "A chain lets each wagon start a moment after the one before, so the engine can get them all moving.");
            let mut w = Vec::new();
            for y in [1.9, 3.9] {
                w.push(s.a.fix(K, "axle and wheels", Mat::DarkMetal, rod(v(-0.8, y, 0.92), v(0.8, y, 0.92), 0.38), How::Turns, &[r0, r1]));
            }
            let box_ = s.a.fix(K, "wagon", s.wood, block(0.0, 2.9, 1.2, 1.8, 3.4, 1.0), How::Turns, &w);
            s.a.hollow(box_, 0.2);
            s.a.fix(O, "coupling", Mat::Steel, rod(v(0.0, 0.15, 1.3), v(0.0, 1.3, 1.3), 0.05), How::Hung, &[bed, box_]);
            s.a.fix(K, "coal", Mat::Rubber, Form::Turned(v(0.0, 2.9, 2.15), vec![(0.0, 0.0), (0.85, 0.0), (0.5, 0.35), (0.0, 0.5)], 9), How::Rests, &[box_]);
        }
        "steam" | "blast" | "workshop" | "factory" | "steelworks" | "generator" | "smelter" | "plastics" | "lab" | "computer" | "chipfab" | "robotworks" | "station" | "battery" | "androids" | "printer" | "electrolyser" => industry(s, id),
        "oilwell" => {
            s.say("Drill down", "A turning pipe with teeth goes down a kilometre or more.");
            let f = s.base(0.0, 0.0, 3.0, 7.0, 0.2, Mat::Concrete);
            let t = s.lattice(0.0, 0.4, 0.2, 3.6, 1.6, 0.5, Mat::Steel, f);
            s.say("Fit the rocking beam", "One end goes up when the other goes down, and each stroke lifts a little oil.");
            let beam = s.a.fix(B, "rocking beam", Mat::RedPaint, bar(v(0.0, 3.0, 4.05), v(0.0, -2.6, 3.95), 0.32, 0.5), How::Turns, &[t]);
            s.a.fix(O, "horse head", Mat::RedPaint, Form::Skin(vec![vec![v(0.0, -2.55, 3.1), v(0.0, -2.95, 3.3)], vec![v(0.0, -2.5, 4.5), v(0.0, -3.05, 4.15)]], 0.36), How::Bolted, &[beam]);
            let head = s.a.parts.len() - 1;
            let well = s.a.fix(O, "well head", Mat::DarkMetal, Form::Turned(v(0.0, -2.9, 0.2), vec![(0.0, 0.0), (0.4, 0.0), (0.3, 0.3), (0.2, 0.8), (0.0, 0.85)], 12), How::Bolted, &[f]);
            s.a.fix(Kind::Railing, "rod", Mat::Steel, rod(v(0.0, -2.9, 1.0), v(0.0, -2.9, 3.3), 0.03), How::Hung, &[head, well]);
            let motor = s.a.fix(K, "motor", Mat::DarkMetal, block(0.0, 2.7, 0.2, 0.9, 1.1, 0.9), How::Bolted, &[f]);
            for x in [-0.55, 0.55] {
                s.a.fix(K, "crank", Mat::Steel, bar(v(x, 2.7, 0.9), v(x, 2.95, 1.9), 0.12, 0.3), How::Turns, &[motor]);
                let c = s.a.parts.len() - 1;
                s.a.fix(B, "push rod", Mat::Steel, bar(v(x, 2.95, 1.85), v(x * 0.35, 2.85, 3.9), 0.08, 0.08), How::Turns, &[c, beam]);
            }
            s.tank(4.4, 0.6, 1.3, 2.8, Mat::Whitewash);
        }
        "refinery" => {
            s.say("Raise the columns", "Hot oil rises as a gas. Heavy parts turn liquid low down, and light parts near the top.");
            let f = s.base(-1.0, -1.6, 10.0, 3.4, 0.2, Mat::Concrete);
            let mut tops = Vec::new();
            for i in 0..4 {
                let x = -4.6 + 2.3 * i as f64;
                let h = s.vary(6.0 + 1.7 * i as f64);
                let r = 0.62 - 0.05 * i as f64;
                let mut last = f;
                let n = 4 + i;
                for k in 0..n {
                    last = s.a.fix(W, "column ring", Mat::Titanium, Form::Turned(v(x, -1.6, 0.2 + h * k as f64 / n as f64), vec![(0.0, 0.0), (r, 0.0), (r, h / n as f64 - 0.12), (r + 0.12, h / n as f64 - 0.12), (r + 0.12, h / n as f64), (0.0, h / n as f64)], 14), How::Welded, &[last]);
                    s.a.hollow(last, 0.05);
                }
                s.a.fix(O, "column head", Mat::Steel, Form::Turned(v(x, -1.6, 0.2 + h), vec![(0.0, 0.0), (r, 0.0), (r * 0.7, r * 0.4), (0.0, r * 0.55)], 14), How::Welded, &[last]);
                tops.push((x, h, last));
            }
            s.say("Join the pipes", "Every pipe has one job, and its colour says which.");
            for i in 0..3 {
                let (a, b) = (tops[i], tops[i + 1]);
                let z = a.1 * 0.7;
                s.pipe(&[v(a.0, -1.6 - 0.5, z), v(a.0, -3.0, z), v(b.0, -3.0, z), v(b.0, -1.6 - 0.45, z)], 0.11, [Mat::RedPaint, Mat::SignBlue, Mat::Crop][i], &[a.2 - 1]);
            }
            s.say("Set the tanks", "Petrol, kerosene, diesel and tar are kept apart.");
            for i in 0..3 {
                s.tank(-4.0 + 4.0 * i as f64, 2.8, 1.6, 2.6 + 0.4 * i as f64, Mat::Whitewash);
            }
            s.say("Light the flare", "Gas that cannot be used is burned high up, where it hurts nobody.");
            let g = s.base(6.6, 0.0, 1.8, 1.8, 0.1, Mat::Concrete);
            let t = s.lattice(6.6, 0.0, 0.1, 11.0, 1.3, 0.4, Mat::Steel, g);
            s.a.fix(O, "flare", Mat::Lava, Form::Turned(v(6.6, 0.0, 11.18), vec![(0.0, 0.0), (0.22, 0.1), (0.34, 0.6), (0.12, 1.3), (0.0, 1.7)], 8), How::Rests, &[t]);
        }
        "rocketlab" | "launchpad" => {
            let big = id == "launchpad";
            let k = if big { 1.0 } else { 0.5 };
            s.say("Pour the pad", "The flame is hot enough to melt steel. A trench leads it away.");
            let f = s.a.put(F, "pad", Mat::Concrete, Form::Turned(v(0.0, 0.0, -1.0), vec![(0.0, 0.0), (7.2 * k + 0.6, 0.0), (6.9 * k + 0.6, 1.0 + 0.8 * k), (0.0, 1.0 + 0.8 * k)], 24));
            let z = 0.8 * k;
            s.say("Raise the launch tower", "It holds the rocket until the last second, and fills it with fuel that boils at any warmth.");
            let h = 13.0 * k + 1.0;
            s.lattice(-3.4 * k - 0.5, 0.0, z, h * 1.18, 1.9 * k + 0.2, 1.4 * k, Mat::RedPaint, f);
            let legs = f + 1;
            s.say("Stack the rocket", "Most of a rocket is fuel, and most of the fuel lifts the rest of the fuel.");
            let st = s.a.fix(K, "launch ring", Mat::DarkMetal, Form::Turned(v(0.0, 0.0, z), vec![(0.9 * k, 0.0), (1.5 * k, 0.0), (1.5 * k, 0.5), (0.9 * k, 0.5), (0.9 * k, 0.0)], 18), How::Bolted, &[f]);
            for i in 0..3 {
                let a = i as f64 * PI / 1.5 + PI / 2.0;
                s.a.fix(B, "hold bar", Mat::Steel, bar(v(1.4 * k * cos(a), 1.4 * k * sin(a), z + 0.5), v(0.2 * k * cos(a), 0.2 * k * sin(a), z + 0.5), 0.2, 0.12), How::Welded, &[st]);
            }
            let r = 1.25 * k;
            let from = s.a.parts.len();
            let rk = s.rocket(0.0, 0.0, z + 0.55, h * 0.8, r, st + 1);
            let to = s.a.parts.len();
            // The rocket is one body, and the game lets it fly.
            s.a.spins.push(Spin { from, to, at: v(0.0, 0.0, z + 0.55), axis: v(0.0, 0.0, 1.0), speed: 0.0 });
            for t in [0.45, 0.8] {
                let zz = z + h * t;
                s.a.fix(B, "service arm", Mat::RedPaint, bar(v(-2.4 * k - 0.4, -0.72 * k - 0.05, zz), v(-r * 0.9, 0.0, zz), 0.3 * k + 0.08, 0.3 * k + 0.08), How::Turns, &[legs + 1]);
                let _ = rk;
            }
            if big {
                s.tank(8.8, 4.2, 1.5, 3.8, Mat::Whitewash);
                s.tank(8.8, 0.0, 1.5, 3.8, Mat::Whitewash);
            } else {
                s.wall = Mat::Whitewash;
                s.house(6.4, 2.0, 4.2, 3.4, 2.5);
            }
        }
        "radar" | "shield" | "asteroid" | "swarm" => {
            let r = match id { "radar" => 3.0, "shield" => 1.6, "asteroid" => 3.8, _ => 6.0 };
            let r = s.vary(r);
            s.say("Pour the foot", "If the foot moves by a hair, the beam misses by a kilometre.");
            let f = s.a.put(F, "foot", Mat::Concrete, Form::Turned(v(0.0, 0.0, -0.8), vec![(0.0, 0.0), (r * 0.8 + 0.6, 0.0), (r * 0.7 + 0.6, 1.0), (0.0, 1.0)], 20));
            let h = r * 1.3;
            let t = s.a.fix(C, "tower", Mat::Whitewash, Form::Turned(v(0.0, 0.0, 0.2), vec![(0.0, 0.0), (r * 0.5, 0.0), (r * 0.36, h), (0.0, h)], 18), How::Bolted, &[f]);
            s.a.hollow(t, 0.15);
            let ring = s.a.fix(Kind::Slab, "walkway", Mat::Steel, Form::Turned(v(0.0, 0.0, 0.2 + h), vec![(0.0, 0.0), (r * 0.6, 0.0), (r * 0.6, 0.15), (0.0, 0.15)], 18), How::Bolted, &[t]);
            s.say("Lift the dish", if id == "radar" { "It shouts in radio waves and listens for the echo. The time until the echo tells how far." } else { "A curved bowl gathers weak waves from the whole sky into one point." });
            s.dish(0.0, 0.0, 0.35 + h, r, if id == "radar" { 1.2 } else { 0.5 }, ring);
            if id == "shield" {
                s.say("Set the launchers", "They wait in tubes, and answer in seconds.");
                for q in 0..2 {
                    let x = -4.6 + 9.2 * q as f64;
                    let b = s.base(x, 0.0, 3.0, 4.0, 0.2, Mat::Concrete);
                    let c = s.a.fix(K, "launcher", Mat::Moss, block(x, 0.6, 0.2, 2.4, 1.6, 0.9), How::Bolted, &[b]);
                    for i in 0..6 {
                        let xx = x - 0.75 + 0.75 * (i % 3) as f64;
                        s.a.fix(K, "tube", Mat::Moss, rod(v(xx, 1.1, 0.8 + 0.75 * (i / 3) as f64), v(xx, -1.5, 2.6 + 0.75 * (i / 3) as f64), 0.33), How::Bolted, &[if i < 3 { c } else { c + i - 2 }]);
                    }
                }
            } else {
                s.wall = Mat::Whitewash;
                s.hall(r + 5.6, 2.0, 5.8, 4.4, 3.2, Mat::Whitewash, false);
            }
            if id == "swarm" {
                s.say("Aim the mirrors", "Thousands of thin mirrors round a star, each as light as a leaf.");
                for i in 0..10 {
                    let a = i as f64 / 10.0 * TAU;
                    let q = v(13.0 * cos(a), 13.0 * sin(a), 0.0);
                    let p = s.a.put(C, "mirror post", Mat::Steel, rod(v(q.x, q.y, -0.5), v(q.x, q.y, 2.0), 0.1));
                    s.a.fix(O, "mirror", Mat::Mirror, Form::Skin(vec![vec![v(q.x - 1.4, q.y - 0.6, 1.4), v(q.x + 1.4, q.y - 0.6, 1.4)], vec![v(q.x - 1.4, q.y + 0.6, 2.7), v(q.x + 1.4, q.y + 0.6, 2.7)]], 0.05), How::Bolted, &[p]);
                }
            }
        }
        "missile" => {
            s.say("Build the launcher", "It lies flat on the road and stands up to fire.");
            let f = s.base(0.0, 0.0, 6.0, 7.4, 0.15, Mat::Concrete);
            let b = s.a.fix(K, "launcher bed", Mat::Moss, block(0.0, 0.8, 0.15, 4.4, 3.4, 0.9), How::Bolted, &[f]);
            let mut rails = Vec::new();
            for i in 0..4 {
                let x = -1.56 + 1.04 * i as f64;
                rails.push(s.a.fix(B, "launch rail", Mat::DarkMetal, bar(v(x, 2.0, 1.0), v(x, -1.6, 4.4), 0.2, 0.16), How::Turns, &[b]));
            }
            s.say("Load the missiles", "One of them can fly further than a person walks in a week. Nobody can call it back.");
            for i in 0..4 {
                let x = -1.56 + 1.04 * i as f64;
                let rail = rails[i];
                let d = unit(v(0.0, -3.6, 3.4));
                let up = v(0.0, 0.686, 0.727);
                let at = |t: f64| add(add(v(x, 2.0, 1.0), mul(d, t)), mul(up, 0.44));
                let body = s.a.fix(O, "missile body", if i % 2 == 0 { Mat::Whitewash } else { Mat::Felt }, rod(at(0.2), at(4.6), 0.34), How::Rests, &[rail]);
                s.a.hollow(body, 0.3);
                s.a.fix(O, "nose", Mat::RedPaint, Form::Pole(at(4.6), at(5.6), 0.34, 0.03), How::Bolted, &[body]);
                for k in 0..4 {
                    let a = k as f64 * PI / 2.0 + PI / 4.0;
                    let o = add(mul(v(1.0, 0.0, 0.0), cos(a)), mul(up, sin(a)));
                    s.a.fix(O, "fin", Mat::DarkMetal, Form::Skin(vec![vec![add(at(0.25), mul(o, 0.3)), add(at(0.25), mul(o, 0.62))], vec![add(at(1.2), mul(o, 0.3)), add(at(0.7), mul(o, 0.62))]], 0.04), How::Bolted, &[body]);
                }
            }
        }
        "nuke" => {
            s.say("Close the lid", "The lid weighs more than a house. Everyone hopes that it is never opened.");
            let f = s.a.put(F, "silo collar", Mat::Concrete, Form::Turned(v(0.0, 0.0, -1.2), vec![(0.0, 0.0), (3.6, 0.0), (3.4, 1.6), (0.0, 1.6)], 28));
            let lid = s.a.fix(Kind::Door, "lid", Mat::DarkMetal, Form::Turned(v(0.0, 0.0, 0.4), vec![(0.0, 0.0), (2.3, 0.0), (2.1, 0.45), (0.0, 0.5)], 28), How::Rests, &[f]);
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU;
                let p = |r: f64, t: f64| v(r * cos(a + t), r * sin(a + t), 0.93);
                s.a.fix(O, "warning mark", Mat::Crop, Form::Skin(vec![vec![p(0.4, -0.5), p(0.4, 0.0), p(0.4, 0.5)], vec![p(1.7, -0.5), p(1.7, 0.0), p(1.7, 0.5)]], 0.1), How::Riveted, &[lid]);
            }
            for y in [-1.1, 1.1] {
                s.a.fix(K, "lid rail", Mat::Steel, bar(v(1.5, y, 0.46), v(7.0, y, 0.46), 0.18, 0.14), How::Bolted, &[f]);
            }
            s.say("Fence it in", "Two keys, two people, two rooms. No single person may decide.");
            let mut posts = Vec::new();
            for i in 0..14 {
                let a = i as f64 / 14.0 * TAU;
                posts.push(s.a.put(C, "fence post", Mat::Steel, rod(v(8.4 * cos(a), 8.4 * sin(a), -0.4), v(8.4 * cos(a), 8.4 * sin(a), 2.2), 0.06)));
            }
            for z in [0.6, 1.4, 2.1] {
                let mut line = Vec::new();
                for i in 0..14 {
                    let a = i as f64 / 14.0 * TAU;
                    line.push(v(8.4 * cos(a), 8.4 * sin(a), z));
                }
                s.a.fix(Kind::Railing, "wire", Mat::Steel, Form::Path(line, 0.03, 0.03), How::Lashed, &posts);
            }
        }
        "reactor" => {
            s.say("Build the containment", "One metre of concrete and steel round the reactor. Whatever happens inside stays inside.");
            let f = s.a.put(F, "foot", Mat::Concrete, Form::Turned(v(5.0, 0.0, -1.0), vec![(0.0, 0.0), (3.6, 0.0), (3.6, 1.2), (0.0, 1.2)], 24));
            let mut last = f;
            for i in 0..4 {
                last = s.a.fix(W, "containment ring", Mat::Concrete, Form::Turned(v(5.0, 0.0, 0.2 + 1.3 * i as f64), vec![(0.0, 0.0), (3.1, 0.0), (3.1, 1.3), (0.0, 1.3)], 24), How::Cast, &[last]);
                s.a.hollow(last, 0.4);
                s.a.parts[last].tint = if i % 2 == 0 { 8 } else { -6 };
            }
            s.a.fix(Kind::Vault, "containment dome", Mat::Concrete, Form::Turned(v(5.0, 0.0, 5.4), vec![(0.0, 0.0), (3.1, 0.0), (2.85, 1.1), (2.2, 2.1), (1.2, 2.8), (0.0, 3.05)], 24), How::Cast, &[last]);
            s.say("Raise the cooling tower", "Warm air rises inside and pulls cool air in below. The white cloud is only water.");
            let h = s.vary(13.0);
            let mut legs = Vec::new();
            let at = |t: f64| 4.6 * (0.62 + 1.05 * (t - 0.72) * (t - 0.72));
            for i in 0..16 {
                let a = i as f64 / 16.0 * TAU;
                let b = (i as f64 + 0.5) / 16.0 * TAU;
                legs.push(s.a.put(C, "slanted leg", Mat::Concrete, rod(v(-5.0 + 5.35 * cos(a), 5.35 * sin(a), -0.5), v(-5.0 + at(0.0) * cos(b), at(0.0) * sin(b), 1.4), 0.14)));
            }
            let mut below = legs;
            for i in 0..6 {
                let mut rows = Vec::new();
                for e in 0..3 {
                    let t = (i as f64 + e as f64 / 2.0) / 6.0;
                    let mut row = Vec::new();
                    for k in 0..25 {
                        let a = k as f64 / 24.0 * TAU;
                        row.push(v(-5.0 + at(t) * cos(a), at(t) * sin(a), 1.35 + h * t));
                    }
                    rows.push(row);
                }
                let id = s.a.fix(W, "tower shell", Mat::Whitewash, Form::Skin(rows, 0.16), How::Cast, &below);
                s.a.parts[id].tint = if i % 2 == 0 { 6 } else { -6 };
                below = vec![id];
            }
            s.a.smoke.push((v(-5.0, 0.0, 1.6 + h), 2.4));
            s.hall(2.0, 6.6, 9.0, 4.6, 4.2, Mat::Whitewash, false);
        }
        "solar" => {
            s.say("Set the posts", "They face the noon sun.");
            for i in 0..3 {
                for j in 0..3 {
                    let (x, y) = (-3.3 + 3.3 * i as f64, -2.8 + 2.8 * j as f64);
                    let mut p = Vec::new();
                    for e in [-0.9, 0.9] {
                        p.push(s.a.put(C, "post", Mat::Steel, rod(v(x + e, y, -0.6), v(x + e, y, 1.15), 0.06)));
                    }
                    let t = s.a.fix(B, "tilt rail", Mat::Steel, bar(v(x - 1.4, y, 1.2), v(x + 1.4, y, 1.2), 0.08, 0.1), How::Bolted, &p);
                    s.a.fix(O, "panel frame", Mat::Chrome, Form::Skin(vec![vec![v(x - 1.5, y - 0.95, 0.72), v(x + 1.5, y - 0.95, 0.72)], vec![v(x - 1.5, y + 0.95, 1.82), v(x + 1.5, y + 0.95, 1.82)]], 0.07), How::Bolted, &[t]);
                    let q = s.a.parts.len() - 1;
                    for k in 0..4 {
                        let a = x - 1.42 + 0.72 * k as f64;
                        s.a.fix(O, "solar cells", Mat::SignBlue, Form::Skin(vec![vec![v(a, y - 0.92, 0.79), v(a + 0.66, y - 0.92, 0.79)], vec![v(a, y + 0.86, 1.82), v(a + 0.66, y + 0.86, 1.82)]], 0.03), How::Fitted, &[q]);
                    }
                }
            }
            s.say("Connect the wires", "Light knocks electrons loose in the silicon, and the wires lead them away.");
            s.a.put(K, "inverter", Mat::Whitewash, block(5.7, 0.0, -0.2, 0.7, 1.4, 1.7));
        }
        "drone" => {
            s.say("Paint the landing ring", "The drones see it from above.");
            let f = s.a.put(F, "pad", Mat::Concrete, Form::Turned(v(0.0, 0.0, -0.5), vec![(0.0, 0.0), (3.6, 0.0), (3.4, 0.75), (0.0, 0.75)], 24));
            s.a.fix(O, "landing ring", Mat::Lamp, Form::Turned(v(0.0, 0.0, 0.24), vec![(2.5, 0.0), (2.75, 0.0), (2.75, 0.04), (2.5, 0.04), (2.5, 0.0)], 28), How::Fitted, &[f]);
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU + 0.4;
                let c = v(1.5 * cos(a), 1.5 * sin(a), 0.25);
                s.say("Assemble a drone", "Four small propellers. Two turn left and two turn right, or it would spin.");
                let mut feet = Vec::new();
                for e in [-0.3, 0.3] {
                    feet.push(s.a.fix(K, "skid", Mat::DarkMetal, rod(v(c.x + e, c.y - 0.35, c.z + 0.03), v(c.x + e, c.y + 0.35, c.z + 0.03), 0.03), How::Rests, &[f]));
                    let n = s.a.parts.len() - 1;
                    s.a.fix(K, "strut", Mat::DarkMetal, rod(v(c.x + e, c.y, c.z + 0.03), v(c.x + e * 0.4, c.y, c.z + 0.34), 0.025), How::Bolted, &[n]);
                }
                let n = s.a.parts.len();
                let body = s.a.fix(K, "drone body", Mat::Whitewash, Form::Turned(v(c.x, c.y, c.z + 0.3), vec![(0.0, 0.0), (0.24, 0.02), (0.28, 0.12), (0.16, 0.24), (0.0, 0.26)], 12), How::Bolted, &[n - 1, n - 3]);
                for k in 0..4 {
                    let b = k as f64 * PI / 2.0 + PI / 4.0;
                    let e = v(c.x + 0.7 * cos(b), c.y + 0.7 * sin(b), c.z + 0.45);
                    let arm = s.a.fix(K, "arm", Mat::RedPaint, rod(v(c.x + 0.1 * cos(b), c.y + 0.1 * sin(b), c.z + 0.42), e, 0.035), How::Bolted, &[body]);
                    let mo = s.a.fix(K, "motor", Mat::DarkMetal, rod(v(e.x, e.y, e.z - 0.04), v(e.x, e.y, e.z + 0.1), 0.06), How::Bolted, &[arm]);
                    s.a.fix(K, "propeller", Mat::Rubber, bar(v(e.x - 0.28, e.y - 0.1, e.z + 0.11), v(e.x + 0.28, e.y + 0.1, e.z + 0.11), 0.05, 0.015), How::Turns, &[mo]);
                }
            }
        }
        "turbine" => {
            let h = s.vary(34.0);
            s.say("Pour the foot", "Under the grass lies a block of concrete as heavy as three hundred cars.");
            let f = s.a.put(F, "foot", Mat::Concrete, Form::Turned(v(0.0, 0.0, -1.4), vec![(0.0, 0.0), (4.6, 0.0), (2.2, 1.6), (0.0, 1.6)], 24));
            s.say("Stack the tower", "Four rings come by ship, and the greatest crane on the coast lifts them.");
            let mut last = f;
            for i in 0..5 {
                let (a, b) = (i as f64 / 5.0, (i as f64 + 1.0) / 5.0);
                last = s.a.fix(C, "tower ring", Mat::Whitewash, Form::Turned(v(0.0, 0.0, 0.2 + h * a), vec![(0.0, 0.0), (lerp(1.5, 0.8, a), 0.0), (lerp(1.5, 0.8, b), h / 5.0), (0.0, h / 5.0)], 20), How::Bolted, &[last]);
                s.a.hollow(last, 0.06);
            }
            let house = s.a.fix(K, "generator house", Mat::Whitewash, block(0.0, 0.6, 0.2 + h, 1.7, 4.4, 1.7), How::Turns, &[last]);
            s.a.hollow(house, 0.15);
            s.say("Hang the blades", "Each is longer than an aeroplane wing and does the same thing. The wind lifts it round.");
            let hub = v(0.0, -2.5, h + 1.05);
            let from = s.a.parts.len();
            let c = s.a.fix(K, "hub", Mat::Whitewash, Form::Pole(v(0.0, -1.5, hub.z), v(0.0, -3.4, hub.z), 0.85, 0.35), How::Turns, &[house]);
            let l = h * 0.5;
            for i in 0..3 {
                let a = i as f64 / 3.0 * TAU + 0.5;
                let at = |t: f64, w: f64, y: f64| v(cos(a) * t - sin(a) * w, hub.y + y, hub.z + sin(a) * t + cos(a) * w);
                let mut rows = Vec::new();
                for k in 0..8 {
                    let t = k as f64 / 7.0;
                    let w = 1.7 * (1.0 - 0.82 * t) * if k == 0 { 0.45 } else { 1.0 };
                    let tw = 0.55 * (1.0 - t);
                    rows.push(vec![at(l * t + 0.3, -w * 0.35, -tw * 0.35), at(l * t + 0.3, w * 0.1, 0.0), at(l * t + 0.3, w * 0.65, tw * 0.65)]);
                }
                s.a.fix(O, "blade", Mat::Whitewash, Form::Skin(rows, 0.16), How::Bolted, &[c]);
            }
            let to = s.a.parts.len();
            s.a.spins.push(Spin { from, to, at: hub, axis: v(0.0, 1.0, 0.0), speed: 0.12 });
        }
        "fuelplant" => {
            s.say("Set the dome", "Ice is melted in here, and electricity splits the water into two gases.");
            let f = s.a.put(F, "ring", Mat::Concrete, Form::Turned(v(0.0, 0.0, -0.5), vec![(0.0, 0.0), (4.5, 0.0), (4.4, 0.7), (0.0, 0.7)], 24));
            let mut ribs = Vec::new();
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU;
                let mut line = Vec::new();
                for k in 0..7 {
                    let t = k as f64 / 6.0 * PI / 2.0;
                    line.push(v(4.0 * cos(t) * cos(a), 4.0 * cos(t) * sin(a), 0.2 + 3.6 * sin(t)));
                }
                ribs.push(s.a.fix(B, "dome rib", Mat::Steel, Form::Path(line, 0.14, 0.14), How::Bolted, &[f]));
            }
            let mut rows = Vec::new();
            for k in 0..7 {
                let t = k as f64 / 6.0 * PI / 2.0;
                let mut row = Vec::new();
                for i in 0..25 {
                    let a = i as f64 / 24.0 * TAU;
                    row.push(v(4.06 * cos(t) * cos(a), 4.06 * cos(t) * sin(a), 0.2 + 3.68 * sin(t)));
                }
                rows.push(row);
            }
            s.a.fix(Kind::Vault, "dome skin", Mat::Whitewash, Form::Skin(rows, 0.06), How::Bolted, &ribs);
            s.say("Stand the tanks", "Oxygen, hydrogen and water each get a tank of their own. The two gases may only meet in the engine.");
            for i in 0..3 {
                let d = s.tank(6.6, -3.6 + 3.6 * i as f64, 1.4, 4.0, if i == 1 { Mat::SignBlue } else { Mat::Whitewash });
                let _ = d;
            }
            s.pipe(&[v(3.9, 0.0, 0.8), v(5.3, 0.0, 0.8)], 0.16, Mat::Steel, &[ribs[0]]);
        }
        "fusion" => {
            s.say("Wind the magnets", "The fire is hotter than the middle of the sun. Nothing can touch it, so magnets hold it in the air.");
            let f = s.base(0.0, 0.0, 16.0, 16.0, 0.3, Mat::Concrete);
            let (r0, r1) = (5.2, 1.7);
            let mut stands = Vec::new();
            for i in 0..12 {
                let a = i as f64 / 12.0 * TAU;
                stands.push(s.a.fix(C, "magnet foot", Mat::DarkMetal, block(r0 * cos(a), r0 * sin(a), 0.3, 0.8, 0.8, 0.85), How::Bolted, &[f]));
            }
            let c = 0.3 + 0.6 + r1 + 0.2;
            let mut rows = Vec::new();
            for i in 0..13 {
                let t = i as f64 / 12.0 * TAU;
                let mut row = Vec::new();
                for k in 0..37 {
                    let a = k as f64 / 36.0 * TAU;
                    row.push(v((r0 + r1 * cos(t)) * cos(a), (r0 + r1 * cos(t)) * sin(a), c + r1 * sin(t)));
                }
                rows.push(row);
            }
            let ring = s.a.fix(K, "plasma vessel", Mat::Titanium, Form::Skin(rows, 0.12), How::Bolted, &stands);
            for i in 0..12 {
                let a = i as f64 / 12.0 * TAU;
                let mut line = Vec::new();
                for k in 0..13 {
                    let t = k as f64 / 12.0 * TAU;
                    let q = r0 + (r1 + 0.2) * cos(t);
                    line.push(v(q * cos(a), q * sin(a), c + (r1 + 0.2) * sin(t)));
                }
                s.a.fix(K, "magnet coil", if i % 2 == 0 { Mat::SignBlue } else { Mat::Bronze }, Form::Path(line, 0.5, 0.36), How::Bolted, &[ring]);
            }
            s.say("Set the centre magnet", "It starts the current that heats the gas.");
            let q = s.a.fix(C, "centre magnet", Mat::Bronze, Form::Turned(v(0.0, 0.0, 0.3), vec![(0.0, 0.0), (1.8, 0.0), (1.8, 0.5), (1.2, 0.7), (1.2, 5.6), (1.8, 5.8), (1.8, 6.3), (0.0, 6.3)], 20), How::Bolted, &[f]);
            s.a.fix(O, "light", Mat::Lamp, Form::Turned(v(0.0, 0.0, 6.6), vec![(0.0, 0.0), (0.7, 0.0), (0.5, 0.6), (0.0, 0.8)], 16), How::Bolted, &[q]);
        }
        "elevator" => {
            s.say("Anchor the cable", "The far end swings round with the planet, and that keeps the cable tight. It pulls up, not down.");
            let f = s.a.put(F, "anchor", Mat::Concrete, Form::Turned(v(0.0, 0.0, -2.0), vec![(0.0, 0.0), (9.0, 0.0), (8.0, 2.6), (5.0, 5.0), (0.0, 5.6)], 28));
            let mut arms = Vec::new();
            for i in 0..8 {
                let a = i as f64 / 8.0 * TAU;
                arms.push(s.a.fix(C, "anchor arm", Mat::Titanium, Form::Path(vec![v(8.0 * cos(a), 8.0 * sin(a), 0.4), v(4.6 * cos(a), 4.6 * sin(a), 7.0), v(0.9 * cos(a), 0.9 * sin(a), 14.0)], 0.7, 0.7), How::Cast, &[f]));
            }
            let c = s.a.fix(C, "collar", Mat::Steel, Form::Turned(v(0.0, 0.0, 13.2), vec![(0.0, 0.0), (1.3, 0.0), (1.3, 1.6), (0.0, 1.6)], 18), How::Welded, &arms);
            s.say("Spin the cable", "It is made of carbon threads. Steel would break under its own weight.");
            let cable = s.a.fix(C, "cable", Mat::Titanium, Form::Pole(v(0.0, 0.0, 13.0), v(0.0, 0.0, 2600.0), 0.42, 0.3), How::Cast, &[c]);
            s.say("Send up the climbers", "Each trip takes days, and costs little more than the electricity.");
            for i in 0..7 {
                let z = 34.0 + 34.0 * (i * i) as f64;
                let car = s.a.fix(K, "climber", if i % 2 == 0 { Mat::RedPaint } else { Mat::Whitewash }, Form::Turned(v(0.0, 0.0, z), vec![(0.0, 0.0), (1.2, 0.0), (2.2, 1.4), (2.2, 5.0), (1.2, 6.4), (0.0, 6.4)], 16), How::Turns, &[cable]);
                s.a.hollow(car, 0.05);
                s.a.fix(Kind::Window, "climber window", Mat::Lamp, Form::Turned(v(0.0, 0.0, z + 2.6), vec![(0.0, 0.0), (2.26, 0.0), (2.26, 0.9), (0.0, 0.9)], 16), How::Fitted, &[car]);
            }
        }
        "ringcity" => {
            s.say("Build the ground station", "From here the parts go up.");
            let f = s.a.put(F, "station", Mat::Concrete, Form::Turned(v(0.0, 0.0, -1.0), vec![(0.0, 0.0), (6.0, 0.0), (5.6, 1.6), (0.0, 1.6)], 24));
            let hall = s.a.fix(W, "control room", Mat::Whitewash, Form::Turned(v(0.0, 0.0, 0.6), vec![(0.0, 0.0), (4.0, 0.0), (4.2, 2.6), (0.0, 3.2)], 20), How::Bolted, &[f]);
            s.a.hollow(hall, 0.1);
            s.dish(0.0, 0.0, 3.6, 2.2, 0.6, hall);
            s.say("Close the ring", "It turns, and the turning presses people to the floor like weight. Fifty thousand live inside.");
            // In orbit: held by its own motion, so it stands on nothing.
            let r = 900.0;
            let c = v(0.0, 900.0, 1500.0);
            let mut first = 0;
            for i in 0..24 {
                let mut rows = Vec::new();
                for e in 0..9 {
                    let t = e as f64 / 8.0 * TAU;
                    let mut row = Vec::new();
                    for k in 0..5 {
                        let a = (i as f64 + k as f64 / 4.0) / 24.0 * TAU;
                        let q = r + 34.0 * cos(t);
                        row.push(v(c.x + q * cos(a), c.y + q * sin(a) * 0.35 + 62.0 * sin(t), c.z + q * sin(a) * 0.93));
                    }
                    rows.push(row);
                }
                let form = Form::Skin(rows, 1.0);
                let mat = if i % 3 == 0 { Mat::Lamp } else { Mat::Titanium };
                let id = if i == 0 { s.a.put(W, "ring part", mat, form) } else { s.a.fix(W, "ring part", mat, form, How::Welded, &[first + i - 1]) };
                s.a.hollow(id, 0.02);
                if i == 0 {
                    first = id;
                }
            }
        }
        _ => {
            let (w, d) = (s.vary(4.6), s.vary(3.8));
            s.house(0.0, 0.0, w, d, 2.6);
        }
    }
}

/// The halls of the machine age, and what stands in and around them.
fn industry(s: &mut Site, id: &str) {
    let old = ["steam", "blast", "workshop", "factory", "steelworks", "generator"].contains(&id);
    let (w, d, h, saw, skin) = match id {
        "steam" => (6.6, 5.2, 3.6, false, Mat::Brick),
        "blast" => (7.0, 5.0, 3.4, false, Mat::Brick),
        "workshop" => (8.6, 6.4, 3.6, true, Mat::Brick),
        "factory" => (13.5, 8.6, 4.6, true, Mat::Brick),
        "steelworks" => (15.0, 8.0, 6.0, false, Mat::Brick),
        "generator" => (11.0, 6.6, 5.2, false, Mat::Brick),
        "smelter" => (16.0, 6.0, 4.2, false, Mat::Titanium),
        "plastics" => (8.0, 6.0, 4.0, false, Mat::Whitewash),
        "lab" => (10.0, 5.6, 5.4, false, Mat::Glazing),
        "computer" => (11.0, 6.6, 4.2, false, Mat::DarkMetal),
        "chipfab" => (16.0, 9.5, 5.0, false, Mat::Whitewash),
        "robotworks" => (13.0, 8.4, 5.2, true, Mat::Whitewash),
        "station" => (12.0, 8.6, 7.4, false, Mat::Whitewash),
        "battery" => (9.0, 5.0, 3.4, false, Mat::Whitewash),
        "androids" => (17.0, 10.5, 7.2, true, Mat::Titanium),
        "printer" => (11.0, 8.0, 5.6, false, Mat::Whitewash),
        _ => (10.0, 5.6, 4.2, false, Mat::Whitewash),
    };
    let (w, d, h) = (s.vary(w), s.vary(d), s.vary(h));
    s.hall(0.0, 0.0, w, d, h, skin, saw);
    let back = d / 2.0 + 1.6;
    let right = w / 2.0;
    let chimneys: &[(f64, f64, f64)] = match id {
        "steam" => &[(0.3, 9.5, 0.7)],
        "blast" => &[(-0.32, 8.0, 0.55)],
        "factory" => &[(0.36, 12.0, 0.85), (0.2, 10.4, 0.75)],
        "steelworks" => &[(-0.32, 14.0, 0.75), (-0.12, 14.0, 0.75), (0.08, 14.0, 0.75)],
        "generator" => &[(0.3, 17.0, 1.1), (0.0, 17.0, 1.1)],
        "smelter" => &[(0.4, 8.0, 0.6)],
        _ => &[],
    };
    if !chimneys.is_empty() {
        s.say("Raise the chimneys", "Tall chimneys pull harder on the fire. They also send the smoke to somebody else, and in the end it comes back.");
        for c in chimneys.iter() {
            let hh = s.vary(c.1);
            let f = s.a.put(F, "chimney foot", Mat::Stone, block(c.0 * w, back, -0.8, c.2 * 2.8, c.2 * 2.8, 1.6));
            s.stack(c.0 * w, back, 0.8, hh, c.2, if old { Mat::Brick } else { Mat::Steel }, f);
        }
    }
    match id {
        "steam" | "generator" => {
            s.say("Set boiler and engine", "Water needs seventeen hundred times more room as steam. That push does the work.");
            let x = -right - 2.4;
            let b = s.base(x, 0.0, 3.4, 5.0, 0.3, Mat::Brick);
            let bo = s.a.fix(K, "boiler", Mat::DarkMetal, rod(v(x - 0.4, -2.0, 1.25), v(x - 0.4, 2.0, 1.25), 0.95), How::Riveted, &[b]);
            s.a.hollow(bo, 0.12);
            for y in [-1.6, 0.0, 1.6] {
                s.a.fix(O, "boiler band", Mat::Bronze, rod(v(x - 0.4, y - 0.06, 1.25), v(x - 0.4, y + 0.06, 1.25), 0.99), How::Riveted, &[bo]);
            }
            let from = s.a.parts.len();
            let st = s.a.put(C, "bearing", Mat::DarkMetal, block(x + 1.0, 0.0, 0.0, 0.3, 0.5, 1.6));
            let fw = s.wheel(v(x + 1.3, 0.0, 1.6), 1.25, 0.18, Mat::RedPaint, &[st]);
            for k in 0..4 {
                let a = k as f64 * PI / 4.0;
                s.a.fix(K, "spoke", Mat::DarkMetal, bar(v(x + 1.42, -1.1 * cos(a), 1.6 - 1.1 * sin(a)), v(x + 1.42, 1.1 * cos(a), 1.6 + 1.1 * sin(a)), 0.07, 0.07), How::Riveted, &[fw]);
            }
            let to = s.a.parts.len();
            s.a.spins.push(Spin { from: from + 1, to, at: v(x + 1.3, 0.0, 1.6), axis: v(1.0, 0.0, 0.0), speed: 0.5 });
            if id == "generator" {
                s.say("Send the power away", "Thin wires at very high voltage lose the least on the way.");
                let f = s.base(right + 3.0, 0.0, 2.4, 2.4, 0.1, Mat::Concrete);
                s.lattice(right + 3.0, 0.0, 0.1, 9.0, 1.7, 0.6, Mat::Steel, f);
                let leg = f + 1;
                for z in [6.6, 8.2] {
                    s.a.fix(B, "cross arm", Mat::Steel, bar(v(right + 1.0, -0.45, z), v(right + 5.0, -0.45, z), 0.12, 0.12), How::Bolted, &[leg]);
                    let c = s.a.parts.len() - 1;
                    for e in [1.1, 4.9] {
                        s.a.fix(O, "insulator", Mat::Ceramic, Form::Turned(v(right + e, -0.45, z - 0.75), vec![(0.0, 0.0), (0.14, 0.0), (0.08, 0.15), (0.14, 0.3), (0.08, 0.45), (0.05, 0.72), (0.0, 0.72)], 8), How::Hung, &[c]);
                    }
                }
            }
        }
        "blast" => {
            s.say("Raise the furnace", "Ore, coal and limestone go in at the top, day and night. Iron runs out at the foot. It is never allowed to go cold.");
            let x = right + 3.4;
            let t = s.oven(x, 0.0, 2.1, 8.2, Mat::Brick, 0.6);
            let first = t - 4;
            for (i, z) in [1.6, 3.6, 5.8].iter().enumerate() {
                let _ = i;
                let q = 2.1 * lerp(1.0, 0.6, (z / 8.2) * (z / 8.2)) + 0.03;
                s.a.fix(O, "iron band", Mat::DarkMetal, Form::Turned(v(x, 0.0, 0.15 + z), vec![(q - 0.1, 0.0), (q + 0.06, 0.0), (q + 0.06, 0.24), (q - 0.1, 0.24), (q - 0.1, 0.0)], 18), How::Riveted, &[first + (z / 1.64) as usize]);
            }
            s.a.fix(O, "furnace top", Mat::DarkMetal, Form::Turned(v(x, 0.0, 8.35), vec![(0.0, 0.0), (1.55, 0.0), (1.55, 0.3), (0.7, 0.9), (0.0, 0.9)], 18), How::Riveted, &[t]);
            s.a.smoke.push((v(x, 0.0, 9.4), 1.2));
            s.a.fix(B, "skip bridge", Mat::DarkMetal, bar(v(x, 8.0, 0.2), v(x, 1.2, 8.5), 1.0, 0.24), How::Riveted, &[t]);
            for i in 0..5 {
                s.a.put(K, "iron bar", Mat::Lava, block(x - 1.4 + 0.7 * i as f64, -4.0, 0.0, 0.4, 1.6, 0.16));
            }
        }
        "workshop" => {
            s.say("Set out the machines", "A machine that cuts metal exactly can make the parts for the next machine.");
            for i in 0..3 {
                let x = -w * 0.3 + w * 0.3 * i as f64;
                let y = -d / 2.0 - 1.8;
                let b = s.a.put(K, "machine bed", Mat::DarkMetal, block(x, y, 0.0, 1.5, 0.6, 0.75));
                let hd = s.a.fix(K, "head", Mat::GlazedTile, block(x - 0.5, y, 0.75, 0.4, 0.5, 0.5), How::Bolted, &[b]);
                s.a.fix(K, "spindle", Mat::Chrome, rod(v(x - 0.32, y, 1.0), v(x + 0.5, y, 1.0), 0.07), How::Turns, &[hd]);
            }
        }
        "factory" => {
            s.say("Fill the yard", "Things that took a week by hand now take a minute.");
            for i in 0..6 {
                s.a.put(K, "crate", Mat::Timber, block(-right - 1.6 - (i % 2) as f64 * 1.1, -2.0 + (i / 2) as f64 * 1.3, 0.0, 1.0, 1.0, 0.9));
            }
        }
        "steelworks" => {
            s.say("Pour the steel", "Air is blown through the liquid iron. It burns away the carbon, and the metal turns from brittle to tough.");
            let y = -d / 2.0 - 2.4;
            let mut st = Vec::new();
            for x in [-1.5, 1.5] {
                st.push(s.a.put(C, "ladle stand", Mat::DarkMetal, block(x, y, 0.0, 0.4, 0.7, 2.5)));
            }
            let p = s.a.fix(B, "ladle pin", Mat::Steel, rod(v(-1.5, y, 2.3), v(1.5, y, 2.3), 0.14), How::Turns, &st);
            let l = s.a.fix(K, "ladle", Mat::DarkMetal, Form::Turned(v(0.0, y, 1.1), vec![(0.0, 0.0), (0.75, 0.0), (1.05, 1.7), (0.0, 1.55)], 16), How::Welded, &[p]);
            s.a.fix(O, "liquid steel", Mat::Lava, Form::Turned(v(0.0, y, 2.66), vec![(0.0, 0.0), (0.9, 0.0), (0.9, 0.12), (0.0, 0.12)], 16), How::Rests, &[l]);
            for i in 0..4 {
                s.a.put(K, "steel beam", Mat::Steel, block(4.2, y - 0.9 + 0.5 * i as f64, 0.0, 4.4, 0.3, 0.3));
            }
        }
        "smelter" => {
            s.say("Fill the pots", "So much current runs through each pot that the metal falls out of the melted clay.");
            for i in 0..7 {
                let x = -w * 0.4 + w * 0.133 * i as f64;
                let y = -d / 2.0 - 1.7;
                let p = s.a.put(K, "pot", Mat::DarkMetal, block(x, y, 0.0, 1.5, 1.6, 0.9));
                s.a.fix(O, "glow", Mat::Lava, block(x, y, 0.88, 1.1, 1.2, 0.06), How::Rests, &[p]);
                s.a.fix(K, "carbon rod", Mat::Rubber, block(x, y, 0.9, 0.4, 0.8, 0.8), How::Hung, &[p + 1]);
            }
            s.tank(right + 2.6, 0.0, 1.5, 5.4, Mat::Titanium);
        }
        "plastics" | "electrolyser" => {
            s.say("Set the round tanks", "Gas pushes equally in every direction, so the best tank is a ball.");
            for i in 0..3 {
                let x = -w * 0.32 + w * 0.32 * i as f64;
                let y = -d / 2.0 - 3.0;
                let mut legs = Vec::new();
                for k in 0..5 {
                    let a = k as f64 / 5.0 * TAU;
                    legs.push(s.a.put(C, "tank leg", Mat::Steel, rod(v(x + 1.3 * cos(a), y + 1.3 * sin(a), -0.4), v(x + 1.3 * cos(a), y + 1.3 * sin(a), 2.0), 0.09)));
                }
                let mut prof = Vec::new();
                for k in 0..11 {
                    let a = (k as f64 / 10.0 - 0.5) * PI;
                    prof.push((1.42 * cos(a), 2.0 + 1.42 * sin(a)));
                }
                let b = s.a.fix(W, "round tank", [Mat::Whitewash, Mat::Blossom, Mat::SignBlue][if id == "plastics" { i } else { 0 }], Form::Turned(v(x, y, 0.0), prof, 20), How::Welded, &legs);
                s.a.hollow(b, 0.04);
                s.pipe(&[v(x, y + 1.38, 2.0), v(x, -d / 2.0 - 0.05, 2.0)], 0.12, Mat::Steel, &[b]);
            }
        }
        "lab" => {
            s.say("Raise the antenna", "Half of science is listening.");
            let f = s.base(right + 2.8, 0.0, 2.6, 2.6, 0.2, Mat::Concrete);
            s.dish(right + 2.8, 0.0, 0.2, 1.7, 0.6, f);
        }
        "computer" | "battery" => {
            s.say(if id == "computer" { "Cool the machines" } else { "Line up the cells" }, if id == "computer" { "Almost all the power ends as heat. Half of the work is getting rid of it." } else { "They fill up when there is too much power and empty when there is too little." });
            for i in 0..8 {
                let x = -w * 0.4 + w * 0.115 * i as f64;
                let y = -d / 2.0 - 2.2;
                let b = s.a.put(K, if id == "computer" { "cooler" } else { "battery" }, if i % 2 == 0 { Mat::Whitewash } else { Mat::Titanium }, block(x, y, -0.1, w * 0.1, 2.0, 2.3));
                if id == "computer" {
                    s.a.fix(O, "fan", Mat::Rubber, Form::Turned(v(x, y, 2.2), vec![(0.0, 0.0), (0.42, 0.0), (0.42, 0.1), (0.0, 0.1)], 14), How::Turns, &[b]);
                } else {
                    s.a.fix(O, "charge light", Mat::GreenLight, block(x, y - 1.02, 1.5, w * 0.06, 0.05, 0.12), How::Fitted, &[b]);
                }
            }
        }
        "chipfab" => {
            s.say("Clean the air", "One speck of dust is a hundred times wider than the lines on a chip. The air is changed every six seconds.");
            for i in 0..4 {
                let x = -w * 0.36 + w * 0.24 * i as f64;
                let y = d / 2.0 + 1.9;
                let f = s.a.put(K, "air plant", Mat::Steel, block(x, y, -0.1, 2.2, 2.4, 2.5));
                s.pipe(&[v(x, y, 2.4), v(x, y, h * 0.7), v(x, d / 2.0 + 0.05, h * 0.7)], 0.42, Mat::Titanium, &[f]);
            }
            s.tank(right + 2.2, 0.0, 1.1, 5.0, Mat::Whitewash);
        }
        "robotworks" | "androids" => {
            s.say("Set up the arms", "Each arm has six joints, like a shoulder, an elbow and a wrist.");
            for i in 0..3 {
                let x = -w * 0.3 + w * 0.3 * i as f64;
                let y = -d / 2.0 - 2.4;
                let b = s.a.put(K, "arm foot", Mat::DarkMetal, Form::Turned(v(x, y, -0.1), vec![(0.0, 0.0), (0.6, 0.0), (0.5, 0.45), (0.0, 0.45)], 14));
                let t = s.a.fix(K, "shoulder", Mat::RedPaint, rod(v(x, y, 0.3), v(x, y, 1.0), 0.34), How::Turns, &[b]);
                let u = s.a.fix(K, "upper arm", Mat::RedPaint, Form::Pole(v(x, y, 1.0), v(x + 0.5, y - 0.2, 2.6), 0.24, 0.18), How::Turns, &[t]);
                let e = s.a.fix(K, "elbow", Mat::DarkMetal, rod(v(x + 0.5, y - 0.45, 2.6), v(x + 0.5, y + 0.05, 2.6), 0.24), How::Turns, &[u]);
                let l = s.a.fix(K, "lower arm", Mat::RedPaint, Form::Pole(v(x + 0.5, y - 0.2, 2.6), v(x + 1.7, y - 0.7, 1.9), 0.17, 0.11), How::Turns, &[e]);
                s.a.fix(K, "hand", Mat::Chrome, Form::Path(vec![v(x + 1.7, y - 0.7, 1.9), v(x + 1.95, y - 0.8, 1.55), v(x + 1.8, y - 0.75, 1.3)], 0.09, 0.09), How::Turns, &[l]);
            }
        }
        "station" => {
            s.say("Join the modules", "Each module goes up alone. In orbit they click together, and a ring of hooks pulls the seals tight.");
            let x = right + 4.6;
            let mut feet = Vec::new();
            for y in [-2.6, 2.6] {
                feet.push(s.a.put(C, "cradle", Mat::Steel, block(x, y, -0.2, 2.4, 0.5, 1.5)));
            }
            let c = s.a.fix(K, "module", Mat::Whitewash, rod(v(x, -3.6, 2.4), v(x, 3.6, 2.4), 1.15), How::Rests, &feet);
            s.a.hollow(c, 0.06);
            for y in [-3.7, 3.7] {
                s.a.fix(O, "docking ring", Mat::DarkMetal, rod(v(x, y - 0.14, 2.4), v(x, y + 0.14, 2.4), 0.8), How::Bolted, &[c]);
            }
            for e in [-1.0, 1.0] {
                let b = s.a.fix(B, "wing beam", Mat::Steel, rod(v(x + e * 1.1, 0.0, 2.5), v(x + e * 1.6, 0.0, 2.9), 0.09), How::Turns, &[c]);
                s.a.fix(O, "solar wing", Mat::SignBlue, Form::Skin(vec![vec![v(x + e * 1.5, -2.8, 2.9), v(x + e * 1.5, 0.0, 2.9), v(x + e * 1.5, 2.8, 2.9)], vec![v(x + e * 2.7, -2.8, 4.4), v(x + e * 2.7, 0.0, 4.4), v(x + e * 2.7, 2.8, 4.4)]], 0.06), How::Turns, &[b]);
            }
        }
        "printer" => {
            s.say("Set up the great printer", "It draws the thing one thin layer at a time, and nothing is cut away.");
            let y = -d / 2.0 - 4.4;
            let b = s.base(0.0, y, 7.0, 6.0, 0.3, Mat::DarkMetal);
            let mut p = Vec::new();
            for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                p.push(s.a.fix(C, "guide post", Mat::RedPaint, bar(v(3.1 * i, y + 2.6 * j, 0.3), v(3.1 * i, y + 2.6 * j, 5.2), 0.3, 0.3), How::Bolted, &[b]));
            }
            let r0 = s.a.fix(B, "guide", Mat::Steel, bar(v(-3.1, y - 2.6, 4.6), v(-3.1, y + 2.6, 4.6), 0.2, 0.2), How::Turns, &[p[0], p[3]]);
            let r1 = s.a.fix(B, "guide", Mat::Steel, bar(v(3.1, y - 2.6, 4.6), v(3.1, y + 2.6, 4.6), 0.2, 0.2), How::Turns, &[p[1], p[2]]);
            let g = s.a.fix(B, "gantry", Mat::Whitewash, bar(v(-3.1, y, 4.6), v(3.1, y, 4.6), 0.35, 0.35), How::Turns, &[r0, r1]);
            let hd = s.a.fix(K, "print head", Mat::DarkMetal, block(1.5, y, 3.5, 0.6, 0.6, 1.0), How::Turns, &[g]);
            s.a.fix(O, "nozzle", Mat::Bronze, Form::Pole(v(1.5, y, 3.52), v(1.5, y, 3.05), 0.16, 0.04), How::Fitted, &[hd]);
            let mut last = b;
            for i in 0..9 {
                let q = 1.5 + 0.35 * sin(i as f64 * 0.8);
                last = s.a.fix(K, "printed layer", Mat::SignBlue, Form::Turned(v(0.0, y, 0.3 + 0.3 * i as f64), vec![(0.0, 0.0), (q, 0.0), (q, 0.3), (0.0, 0.3)], 18), How::Cast, &[last]);
                s.a.parts[last].tint = if i % 2 == 0 { 14 } else { -14 };
            }
        }
        _ => {}
    }
}
