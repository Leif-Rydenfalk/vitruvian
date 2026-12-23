//! Vectors, deterministic trigonometry and the random stream.
//! Sine and cosine are computed here, not by the platform, so that every
//! compiler and every target yields the same building from the same seed.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const PI: f64 = 3.141592653589793;
pub const TAU: f64 = 6.283185307179586;

pub fn p2(x: f64, y: f64) -> V2 {
    V2 { x, y }
}
pub fn p3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}
pub fn add(a: V3, b: V3) -> V3 {
    p3(a.x + b.x, a.y + b.y, a.z + b.z)
}
pub fn sub(a: V3, b: V3) -> V3 {
    p3(a.x - b.x, a.y - b.y, a.z - b.z)
}
pub fn mul(a: V3, k: f64) -> V3 {
    p3(a.x * k, a.y * k, a.z * k)
}
pub fn dot(a: V3, b: V3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub fn cross(a: V3, b: V3) -> V3 {
    p3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}
pub fn len(a: V3) -> f64 {
    root(dot(a, a))
}
pub fn unit(a: V3) -> V3 {
    let l = len(a);
    if l < 1e-12 {
        p3(0.0, 0.0, 1.0)
    } else {
        mul(a, 1.0 / l)
    }
}
pub fn root(x: f64) -> f64 {
    if x <= 0.0 {
        0.0
    } else {
        x.sqrt()
    }
}
pub fn dist2(a: V2, b: V2) -> f64 {
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    root(dx * dx + dy * dy)
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn min(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}
pub fn max(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}
pub fn limit(x: f64, a: f64, b: f64) -> f64 {
    max(a, min(b, x))
}
pub fn ceil(x: f64) -> f64 {
    -((-x).floor())
}
pub fn smooth(t: f64) -> f64 {
    let t = limit(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn sin(x: f64) -> f64 {
    let mut a = x - TAU * (x / TAU + 0.5).floor();
    if a > PI / 2.0 {
        a = PI - a;
    } else if a < -PI / 2.0 {
        a = -PI - a;
    }
    let q = a * a;
    a * (1.0
        - q / 6.0
            * (1.0
                - q / 20.0
                    * (1.0
                        - q / 42.0
                            * (1.0 - q / 72.0 * (1.0 - q / 110.0 * (1.0 - q / 156.0 * (1.0 - q / 210.0)))))))
}
/// The angle of a direction, between minus and plus half a turn, to about a
/// quarter of a degree.
pub fn angle(y: f64, x: f64) -> f64 {
    let (u, v) = (if x < 0.0 { -x } else { x }, if y < 0.0 { -y } else { y });
    if u + v < 1e-12 {
        return 0.0;
    }
    let t = if u > v { v / u } else { u / v };
    let near = t * (PI / 4.0 + 0.273 * (1.0 - t));
    let a = if u > v { near } else { PI / 2.0 - near };
    let a = if x < 0.0 { PI - a } else { a };
    if y < 0.0 { -a } else { a }
}

pub fn cos(x: f64) -> f64 {
    sin(x + PI / 2.0)
}

/// SplitMix64.
#[derive(Clone, Copy)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        // Stirred first, or seed 4 would walk one step behind seed 3.
        let mut r = Rng { state: seed.wrapping_add(0x1234_5678_9ABC_DEF1) };
        let a = r.next();
        let b = Rng { state: a ^ seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) }.next();
        Rng { state: b }
    }
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// In [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 12) as f64 / 4503599627370496.0
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % (n as u64)) as usize }
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
}

/// Smooth value noise in [0, 1].
pub fn noise(x: f64, y: f64, seed: u64) -> f64 {
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (smooth(x - fx), smooth(y - fy));
    let at = |i: f64, j: f64| -> f64 {
        let a = (fx + i) as i64 as u64;
        let b = (fy + j) as i64 as u64;
        let mut r = Rng::new(a.wrapping_mul(73856093) ^ b.wrapping_mul(19349663) ^ seed);
        r.unit()
    };
    lerp(lerp(at(0.0, 0.0), at(1.0, 0.0), tx), lerp(at(0.0, 1.0), at(1.0, 1.0), tx), ty)
}
