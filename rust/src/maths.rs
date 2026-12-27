#![allow(dead_code)]
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub const PI: f32 = std::f32::consts::PI;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
impl V2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
impl Add for V2 {
    type Output = V2;
    fn add(self, b: V2) -> V2 {
        V2::new(self.x + b.x, self.y + b.y)
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, b: V2) -> V2 {
        V2::new(self.x - b.x, self.y - b.y)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, b: V2) {
        self.x += b.x;
        self.y += b.y;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl V3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn unit(self) -> V3 {
        self * (1.0 / self.length())
    }
    pub fn cross(a: V3, b: V3) -> V3 {
        V3::new(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
        )
    }
    pub fn mix(a: V3, b: V3, t: f32) -> V3 {
        a + (b - a) * t
    }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, b: V3) -> V3 {
        V3::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, b: V3) -> V3 {
        V3::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        V3::new(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        V3::new(-self.x, -self.y, -self.z)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, b: V3) {
        self.x += b.x;
        self.y += b.y;
        self.z += b.z;
    }
}
impl SubAssign for V3 {
    fn sub_assign(&mut self, b: V3) {
        self.x -= b.x;
        self.y -= b.y;
        self.z -= b.z;
    }
}
impl MulAssign<f32> for V3 {
    fn mul_assign(&mut self, k: f32) {
        self.x *= k;
        self.y *= k;
        self.z *= k;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl V4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    pub fn from_v3(v: V3, w: f32) -> Self {
        Self::new(v.x, v.y, v.z, w)
    }
}

#[inline]
pub fn sin(a: f32) -> f32 {
    a.sin()
}
#[inline]
pub fn cos(a: f32) -> f32 {
    a.cos()
}
#[inline]
pub fn abs(a: f32) -> f32 {
    a.abs()
}
#[inline]
pub fn max(a: f32, b: f32) -> f32 {
    a.max(b)
}
#[inline]
pub fn min(a: f32, b: f32) -> f32 {
    a.min(b)
}
#[inline]
pub fn clamp(x: f32, a: f32, b: f32) -> f32 {
    x.max(a).min(b)
}
#[inline]
pub fn clamp01(x: f32) -> f32 {
    clamp(x, 0.0, 1.0)
}
#[inline]
pub fn smooth(x: f32) -> f32 {
    let t = clamp01(x);
    t * t * (3.0 - 2.0 * t)
}
#[inline]
pub fn frac(x: f32) -> f32 {
    x - x.floor()
}
#[inline]
pub fn wrap_angle(a: f32) -> f32 {
    let mut x = a % (2.0 * PI);
    if x > PI {
        x -= 2.0 * PI;
    }
    if x < -PI {
        x += 2.0 * PI;
    }
    x
}
#[inline]
pub fn hypot(a: f32, b: f32) -> f32 {
    (a * a + b * b).sqrt()
}
#[inline]
pub fn hypot64(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

pub fn random(a: f64, b: f64) -> f64 {
    use std::cell::Cell;
    thread_local! { static SEED: Cell<u64> = Cell::new(0); }
    let mut s = SEED.with(|c| {
        let mut v = c.get();
        if v == 0 {
            v = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1)
                ^ 0x9E3779B97F4A7C15;
        }
        v = v
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        c.set(v);
        v
    });
    if s == 0 {
        s = 1;
    }
    let x = ((s >> 11) as f64) / ((1u64 << 53) as f64);
    a + (b - a) * x
}
