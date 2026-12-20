// port of: Arc-160.8/arc-core/src/arc/math/Interp.java

//! Takes a linear value in the range of 0-1 and outputs a (usually) non-linear, interpolated value.
//!
//! Port notes: the Java interface constants are module-level statics (`interp::linear`, `interp::pow2`, ...);
//! use them as `&'static dyn Interp`. Nested classes are structs implementing the trait.

use super::mathf::{self, Mathf};

pub trait Interp: Sync {
    /// `a`: alpha value between 0 and 1.
    fn apply(&self, a: f32) -> f32;

    /// `apply(float start, float end, float a)`: alpha between 0 and 1, interpolated from start to end.
    fn apply_range(&self, start: f32, end: f32, a: f32) -> f32 {
        start + (end - start) * self.apply(a)
    }
}

/// A lambda-style interpolation (`Interp x = a -> ...`).
#[derive(Clone, Copy)]
pub struct InterpFn(pub fn(f32) -> f32);

impl Interp for InterpFn {
    #[inline]
    fn apply(&self, a: f32) -> f32 {
        (self.0)(a)
    }
}

#[inline]
fn jpow(a: f32, b: f32) -> f32 {
    crate::rt::fdlibm::pow(a as f64, b as f64) as f32
}

pub static linear: InterpFn = InterpFn(|a| a);
pub static reverse: InterpFn = InterpFn(|a| 1.0 - a);
/// Aka "smoothstep".
pub static smooth: InterpFn = InterpFn(|a| a * a * (3.0 - 2.0 * a));
pub static smooth2: InterpFn = InterpFn(|a| {
    let a = a * a * (3.0 - 2.0 * a);
    a * a * (3.0 - 2.0 * a)
});
pub static one: InterpFn = InterpFn(|_| 1.0);
pub static zero: InterpFn = InterpFn(|_| 0.0);
pub static slope: InterpFn = InterpFn(Mathf::slope);
/// By Ken Perlin.
pub static smoother: InterpFn = InterpFn(|a| a * a * a * (a * (a * 6.0 - 15.0) + 10.0));
pub static fade: InterpFn = InterpFn(|a| a * a * a * (a * (a * 6.0 - 15.0) + 10.0));
pub static pow2: Pow = Pow::new(2.0);
/// Slow, then fast.
pub static pow2In: PowIn = PowIn::new(2.0);
pub static slowFast: PowIn = PowIn::new(2.0);
/// Fast, then slow.
pub static pow2Out: PowOut = PowOut::new(2.0);
pub static fastSlow: PowOut = PowOut::new(2.0);
pub static pow2InInverse: InterpFn = InterpFn(|a| (a as f64).sqrt() as f32);
pub static pow2OutInverse: InterpFn = InterpFn(|a| 1.0 - ((-(a - 1.0)) as f64).sqrt() as f32);
pub static pow3: Pow = Pow::new(3.0);
pub static pow3In: PowIn = PowIn::new(3.0);
pub static pow3Out: PowOut = PowOut::new(3.0);
pub static pow3InInverse: InterpFn = InterpFn(|a| crate::rt::fdlibm::cbrt(a as f64) as f32);
pub static pow3OutInverse: InterpFn = InterpFn(|a| 1.0 - crate::rt::fdlibm::cbrt((-(a - 1.0)) as f64) as f32);
pub static pow4: Pow = Pow::new(4.0);
pub static pow4In: PowIn = PowIn::new(4.0);
pub static pow4Out: PowOut = PowOut::new(4.0);
pub static pow5: Pow = Pow::new(5.0);
pub static pow5In: PowIn = PowIn::new(5.0);
pub static pow10In: PowIn = PowIn::new(10.0);
pub static pow10Out: PowOut = PowOut::new(10.0);
pub static pow5Out: PowOut = PowOut::new(5.0);
pub static sine: InterpFn = InterpFn(|a| (1.0 - Mathf::cos(a * mathf::PI)) / 2.0);
pub static sineIn: InterpFn = InterpFn(|a| 1.0 - Mathf::cos(a * mathf::PI / 2.0));
pub static sineOut: InterpFn = InterpFn(|a| Mathf::sin(a * mathf::PI / 2.0));
pub static exp10: std::sync::LazyLock<Exp> = std::sync::LazyLock::new(|| Exp::new(2.0, 10.0));
pub static exp10In: std::sync::LazyLock<ExpIn> = std::sync::LazyLock::new(|| ExpIn::new(2.0, 10.0));
pub static exp10Out: std::sync::LazyLock<ExpOut> = std::sync::LazyLock::new(|| ExpOut::new(2.0, 10.0));
pub static exp5: std::sync::LazyLock<Exp> = std::sync::LazyLock::new(|| Exp::new(2.0, 5.0));
pub static exp5In: std::sync::LazyLock<ExpIn> = std::sync::LazyLock::new(|| ExpIn::new(2.0, 5.0));
pub static exp5Out: std::sync::LazyLock<ExpOut> = std::sync::LazyLock::new(|| ExpOut::new(2.0, 5.0));
pub static circle: InterpFn = InterpFn(|mut a| {
    if a <= 0.5 {
        a *= 2.0;
        return (1.0 - ((1.0 - a * a) as f64).sqrt() as f32) / 2.0;
    }
    a -= 1.0;
    a *= 2.0;
    (((1.0 - a * a) as f64).sqrt() as f32 + 1.0) / 2.0
});
pub static circleIn: InterpFn = InterpFn(|a| 1.0 - ((1.0 - a * a) as f64).sqrt() as f32);
pub static circleOut: InterpFn = InterpFn(|mut a| {
    a -= 1.0;
    ((1.0 - a * a) as f64).sqrt() as f32
});
pub static elastic: Elastic = Elastic::new(2.0, 10.0, 7, 1.0);
pub static elasticIn: ElasticIn = ElasticIn::new(2.0, 10.0, 6, 1.0);
pub static elasticOut: ElasticOut = ElasticOut::new(2.0, 10.0, 7, 1.0);
pub static swing: Swing = Swing::new(1.5);
pub static swingIn: SwingIn = SwingIn::new(2.0);
pub static swingOut: SwingOut = SwingOut::new(2.0);
pub static bounce: std::sync::LazyLock<Bounce> = std::sync::LazyLock::new(|| Bounce::new(4));
pub static bounceIn: std::sync::LazyLock<BounceIn> = std::sync::LazyLock::new(|| BounceIn::new(4));
pub static bounceOut: std::sync::LazyLock<BounceOut> = std::sync::LazyLock::new(|| BounceOut::new(4));

#[derive(Clone, Copy, Debug)]
pub struct Pow {
    pub power: f32,
}

impl Pow {
    pub const fn new(power: f32) -> Self {
        Pow { power }
    }
}

impl Interp for Pow {
    fn apply(&self, a: f32) -> f32 {
        if a <= 0.5 {
            return jpow(a * 2.0, self.power) / 2.0;
        }
        jpow((a - 1.0) * 2.0, self.power) / (if self.power % 2.0 == 0.0 { -2.0 } else { 2.0 }) + 1.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PowIn {
    pub power: f32,
}

impl PowIn {
    pub const fn new(power: f32) -> Self {
        PowIn { power }
    }
}

impl Interp for PowIn {
    fn apply(&self, a: f32) -> f32 {
        jpow(a, self.power)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PowOut {
    pub power: f32,
}

impl PowOut {
    pub const fn new(power: f32) -> Self {
        PowOut { power }
    }
}

impl Interp for PowOut {
    fn apply(&self, a: f32) -> f32 {
        jpow(a - 1.0, self.power) * (if self.power % 2.0 == 0.0 { -1.0 } else { 1.0 }) + 1.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Exp {
    pub value: f32,
    pub power: f32,
    pub min: f32,
    pub scale: f32,
}

impl Exp {
    pub fn new(value: f32, power: f32) -> Self {
        let min = jpow(value, -power);
        Exp { value, power, min, scale: 1.0 / (1.0 - min) }
    }
}

impl Interp for Exp {
    fn apply(&self, a: f32) -> f32 {
        if a <= 0.5 {
            return (jpow(self.value, self.power * (a * 2.0 - 1.0)) - self.min) * self.scale / 2.0;
        }
        (2.0 - (jpow(self.value, -self.power * (a * 2.0 - 1.0)) - self.min) * self.scale) / 2.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ExpIn(pub Exp);

impl ExpIn {
    pub fn new(value: f32, power: f32) -> Self {
        ExpIn(Exp::new(value, power))
    }
}

impl Interp for ExpIn {
    fn apply(&self, a: f32) -> f32 {
        (jpow(self.0.value, self.0.power * (a - 1.0)) - self.0.min) * self.0.scale
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ExpOut(pub Exp);

impl ExpOut {
    pub fn new(value: f32, power: f32) -> Self {
        ExpOut(Exp::new(value, power))
    }
}

impl Interp for ExpOut {
    fn apply(&self, a: f32) -> f32 {
        1.0 - (jpow(self.0.value, -self.0.power * a) - self.0.min) * self.0.scale
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Elastic {
    pub value: f32,
    pub power: f32,
    pub scale: f32,
    pub bounces: f32,
}

impl Elastic {
    pub const fn new(value: f32, power: f32, bounces: i32, scale: f32) -> Self {
        Elastic {
            value,
            power,
            scale,
            bounces: bounces as f32 * mathf::PI * (if bounces % 2 == 0 { 1.0 } else { -1.0 }),
        }
    }
}

impl Interp for Elastic {
    fn apply(&self, mut a: f32) -> f32 {
        if a <= 0.5 {
            a *= 2.0;
            return jpow(self.value, self.power * (a - 1.0)) * Mathf::sin(a * self.bounces) * self.scale / 2.0;
        }
        a = 1.0 - a;
        a *= 2.0;
        1.0 - jpow(self.value, self.power * (a - 1.0)) * Mathf::sin(a * self.bounces) * self.scale / 2.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ElasticIn(pub Elastic);

impl ElasticIn {
    pub const fn new(value: f32, power: f32, bounces: i32, scale: f32) -> Self {
        ElasticIn(Elastic::new(value, power, bounces, scale))
    }
}

impl Interp for ElasticIn {
    fn apply(&self, a: f32) -> f32 {
        if a as f64 >= 0.99 {
            return 1.0;
        }
        jpow(self.0.value, self.0.power * (a - 1.0)) * Mathf::sin(a * self.0.bounces) * self.0.scale
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ElasticOut(pub Elastic);

impl ElasticOut {
    pub const fn new(value: f32, power: f32, bounces: i32, scale: f32) -> Self {
        ElasticOut(Elastic::new(value, power, bounces, scale))
    }
}

impl Interp for ElasticOut {
    fn apply(&self, a: f32) -> f32 {
        if a == 0.0 {
            return 0.0;
        }
        let a = 1.0 - a;
        1.0 - jpow(self.0.value, self.0.power * (a - 1.0)) * Mathf::sin(a * self.0.bounces) * self.0.scale
    }
}

#[derive(Clone, Debug)]
pub struct BounceOut {
    pub widths: Vec<f32>,
    pub heights: Vec<f32>,
}

impl BounceOut {
    /// `BounceOut(float[] widths, float[] heights)`
    pub fn with_arrays(widths: Vec<f32>, heights: Vec<f32>) -> Self {
        if widths.len() != heights.len() {
            panic!("IllegalArgumentException: Must be the same number of widths and heights.");
        }
        BounceOut { widths, heights }
    }

    /// `BounceOut(int bounces)`
    pub fn new(bounces: i32) -> Self {
        if !(2..=5).contains(&bounces) {
            panic!("IllegalArgumentException: bounces cannot be < 2 or > 5: {bounces}");
        }
        let mut widths = vec![0f32; bounces as usize];
        let mut heights = vec![0f32; bounces as usize];
        heights[0] = 1.0;
        match bounces {
            2 => {
                widths[0] = 0.6;
                widths[1] = 0.4;
                heights[1] = 0.33;
            }
            3 => {
                widths[0] = 0.4;
                widths[1] = 0.4;
                widths[2] = 0.2;
                heights[1] = 0.33;
                heights[2] = 0.1;
            }
            4 => {
                widths[0] = 0.34;
                widths[1] = 0.34;
                widths[2] = 0.2;
                widths[3] = 0.15;
                heights[1] = 0.26;
                heights[2] = 0.11;
                heights[3] = 0.03;
            }
            5 => {
                widths[0] = 0.3;
                widths[1] = 0.3;
                widths[2] = 0.2;
                widths[3] = 0.1;
                widths[4] = 0.1;
                heights[1] = 0.45;
                heights[2] = 0.3;
                heights[3] = 0.15;
                heights[4] = 0.06;
            }
            _ => {}
        }
        widths[0] *= 2.0;
        BounceOut { widths, heights }
    }

    fn apply_out(&self, mut a: f32) -> f32 {
        if a == 1.0 {
            return 1.0;
        }
        a += self.widths[0] / 2.0;
        let mut width = 0.0;
        let mut height = 0.0;
        for i in 0..self.widths.len() {
            width = self.widths[i];
            if a <= width {
                height = self.heights[i];
                break;
            }
            a -= width;
        }
        a /= width;
        let z = 4.0 / width * height * a;
        1.0 - (z - z * a) * width
    }
}

impl Interp for BounceOut {
    fn apply(&self, a: f32) -> f32 {
        self.apply_out(a)
    }
}

#[derive(Clone, Debug)]
pub struct Bounce(pub BounceOut);

impl Bounce {
    pub fn with_arrays(widths: Vec<f32>, heights: Vec<f32>) -> Self {
        Bounce(BounceOut::with_arrays(widths, heights))
    }

    pub fn new(bounces: i32) -> Self {
        Bounce(BounceOut::new(bounces))
    }

    fn out(&self, a: f32) -> f32 {
        let w = &self.0.widths;
        let test = a + w[0] / 2.0;
        if test < w[0] {
            return test / (w[0] / 2.0) - 1.0;
        }
        self.0.apply_out(a)
    }
}

impl Interp for Bounce {
    fn apply(&self, a: f32) -> f32 {
        if a <= 0.5 {
            return (1.0 - self.out(1.0 - a * 2.0)) / 2.0;
        }
        self.out(a * 2.0 - 1.0) / 2.0 + 0.5
    }
}

#[derive(Clone, Debug)]
pub struct BounceIn(pub BounceOut);

impl BounceIn {
    pub fn with_arrays(widths: Vec<f32>, heights: Vec<f32>) -> Self {
        BounceIn(BounceOut::with_arrays(widths, heights))
    }

    pub fn new(bounces: i32) -> Self {
        BounceIn(BounceOut::new(bounces))
    }
}

impl Interp for BounceIn {
    fn apply(&self, a: f32) -> f32 {
        1.0 - self.0.apply_out(1.0 - a)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Swing {
    scale: f32,
}

impl Swing {
    pub const fn new(scale: f32) -> Self {
        Swing { scale: scale * 2.0 }
    }
}

impl Interp for Swing {
    fn apply(&self, mut a: f32) -> f32 {
        let scale = self.scale;
        if a <= 0.5 {
            a *= 2.0;
            return a * a * ((scale + 1.0) * a - scale) / 2.0;
        }
        a -= 1.0;
        a *= 2.0;
        a * a * ((scale + 1.0) * a + scale) / 2.0 + 1.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwingOut {
    scale: f32,
}

impl SwingOut {
    pub const fn new(scale: f32) -> Self {
        SwingOut { scale }
    }
}

impl Interp for SwingOut {
    fn apply(&self, mut a: f32) -> f32 {
        a -= 1.0;
        a * a * ((self.scale + 1.0) * a + self.scale) + 1.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwingIn {
    scale: f32,
}

impl SwingIn {
    pub const fn new(scale: f32) -> Self {
        SwingIn { scale }
    }
}

impl Interp for SwingIn {
    fn apply(&self, a: f32) -> f32 {
        a * a * ((self.scale + 1.0) * a - self.scale)
    }
}
