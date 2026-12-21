// port of: Arc-160.8/arc-core/src/arc/graphics/Color.java

//! A color class, holding the r, g, b and alpha component as floats in the range [0,1]. All
//! methods perform clamping on the internal values after execution.
//!
//! Port notes: `Color` is `Copy`; Java's static color constants are associated consts with the
//! Java names (`Color::white`). Methods mutate in place and return `&mut Self` for chaining.

use std::fmt;

use crate::math::geom::vec3::Vec3;
use crate::math::mathf::{self, Mathf};
use crate::rt::java::{JavaHash, double_to_raw_long_bits, float_to_int_bits, float_to_raw_int_bits, int_bits_to_float, long_bits_to_double, ushr};

#[derive(Clone, Copy, Default)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[inline]
const fn clamp01(v: f32) -> f32 {
    if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

impl Color {
    pub const white: Color = Color::rgbaf(1.0, 1.0, 1.0, 1.0);
    pub const lightGray: Color = Color::from_rgba8888(0xbfbfbfffu32 as i32);
    pub const gray: Color = Color::from_rgba8888(0x7f7f7fffu32 as i32);
    pub const darkGray: Color = Color::from_rgba8888(0x3f3f3fffu32 as i32);
    pub const black: Color = Color::rgbaf(0.0, 0.0, 0.0, 1.0);
    pub const clear: Color = Color::rgbaf(0.0, 0.0, 0.0, 0.0);

    pub const blue: Color = Color::rgbaf(0.0, 0.0, 1.0, 1.0);
    pub const navy: Color = Color::rgbaf(0.0, 0.0, 0.5, 1.0);
    pub const royal: Color = Color::from_rgba8888(0x4169e1ffu32 as i32);
    pub const slate: Color = Color::from_rgba8888(0x708090ffu32 as i32);
    pub const sky: Color = Color::from_rgba8888(0x87ceebffu32 as i32);
    pub const cyan: Color = Color::rgbaf(0.0, 1.0, 1.0, 1.0);
    pub const teal: Color = Color::rgbaf(0.0, 0.5, 0.5, 1.0);

    pub const green: Color = Color::from_rgba8888(0x00ff00ffu32 as i32);
    pub const acid: Color = Color::from_rgba8888(0x7fff00ffu32 as i32);
    pub const lime: Color = Color::from_rgba8888(0x32cd32ffu32 as i32);
    pub const forest: Color = Color::from_rgba8888(0x228b22ffu32 as i32);
    pub const olive: Color = Color::from_rgba8888(0x6b8e23ffu32 as i32);

    pub const yellow: Color = Color::from_rgba8888(0xffff00ffu32 as i32);
    pub const gold: Color = Color::from_rgba8888(0xffd700ffu32 as i32);
    pub const goldenrod: Color = Color::from_rgba8888(0xdaa520ffu32 as i32);
    pub const orange: Color = Color::from_rgba8888(0xffa500ffu32 as i32);

    pub const brown: Color = Color::from_rgba8888(0x8b4513ffu32 as i32);
    pub const tan: Color = Color::from_rgba8888(0xd2b48cffu32 as i32);
    pub const brick: Color = Color::from_rgba8888(0xb22222ffu32 as i32);

    pub const red: Color = Color::from_rgba8888(0xff0000ffu32 as i32);
    pub const scarlet: Color = Color::from_rgba8888(0xff341cffu32 as i32);
    pub const crimson: Color = Color::from_rgba8888(0xdc143cffu32 as i32);
    pub const coral: Color = Color::from_rgba8888(0xff7f50ffu32 as i32);
    pub const salmon: Color = Color::from_rgba8888(0xfa8072ffu32 as i32);
    pub const pink: Color = Color::from_rgba8888(0xff69b4ffu32 as i32);
    pub const magenta: Color = Color::rgbaf(1.0, 0.0, 1.0, 1.0);

    pub const purple: Color = Color::from_rgba8888(0xa020f0ffu32 as i32);
    pub const violet: Color = Color::from_rgba8888(0xee82eeffu32 as i32);
    pub const maroon: Color = Color::from_rgba8888(0xb03060ffu32 as i32);

    /// `Color()`: all components 0.
    pub const fn new() -> Self {
        Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }
    }

    /// `Color(float r, float g, float b, float a)` (clamped).
    pub const fn rgbaf(r: f32, g: f32, b: f32, a: f32) -> Self {
        Color { r: clamp01(r), g: clamp01(g), b: clamp01(b), a: clamp01(a) }
    }

    /// `Color(float r, float g, float b)` (alpha 1).
    pub const fn rgbf(r: f32, g: f32, b: f32) -> Self {
        Self::rgbaf(r, g, b, 1.0)
    }

    /// `Color(int rgba8888)`
    pub const fn from_rgba8888(value: i32) -> Self {
        let v = value as u32;
        Color {
            r: ((v & 0xff000000) >> 24) as f32 / 255.0,
            g: ((v & 0x00ff0000) >> 16) as f32 / 255.0,
            b: ((v & 0x0000ff00) >> 8) as f32 / 255.0,
            a: (v & 0x000000ff) as f32 / 255.0,
        }
    }

    /// `valueOf(String hex)`: "RRGGBB" or "RRGGBBAA", with optional leading '#'.
    pub fn value_of(hex: &str) -> Color {
        let mut c = Color::new();
        Self::value_of_into(&mut c, hex);
        c
    }

    /// `valueOf(Color color, String hex)`
    pub fn value_of_into<'a>(color: &'a mut Color, hex: &str) -> &'a mut Color {
        let h = hex.as_bytes();
        let offset = if h[0] == b'#' { 1 } else { 0 };
        let r = Self::parse_hex(h, offset, offset + 2);
        let g = Self::parse_hex(h, offset + 2, offset + 4);
        let b = Self::parse_hex(h, offset + 4, offset + 6);
        let a = if h.len() - offset != 8 { 255 } else { Self::parse_hex(h, offset + 6, offset + 8) };
        color.set(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0)
    }

    fn parse_hex(string: &[u8], from: usize, to: usize) -> i32 {
        let mut total = 0;
        for i in from..to {
            // Character.digit returns -1 for a non-hex char
            let c = *string.get(i).unwrap_or_else(|| panic!("StringIndexOutOfBoundsException: Index {i} out of bounds for length {}", string.len()));
            let digit = (c as char).to_digit(16).map_or(-1, |d| d as i32);
            total += digit * if i == from { 16 } else { 1 };
        }
        total
    }

    /// `toFloatBits(int r, int g, int b, int a)`
    pub fn to_float_bits_i(r: i32, g: i32, b: i32, a: i32) -> f32 {
        let color = (a << 24) | (b << 16) | (g << 8) | r;
        Self::int_to_float_color(color)
    }

    /// `toFloatBits(float r, float g, float b, float a)`
    pub fn to_float_bits_f(r: f32, g: f32, b: f32, a: f32) -> f32 {
        let color = (((255.0 * a) as i32) << 24) | (((255.0 * b) as i32) << 16) | (((255.0 * g) as i32) << 8) | ((255.0 * r) as i32);
        Self::int_to_float_color(color)
    }

    /// `toDoubleBits(float r, float g, float b, float a)`
    pub fn to_double_bits_f(r: f32, g: f32, b: f32, a: f32) -> f64 {
        long_bits_to_double(Self::rgba8888_f(r, g, b, a) as i64 & 0x00000000_ffffffff)
    }

    /// `toDoubleBits(int r, int g, int b, int a)`
    pub fn to_double_bits_i(r: i32, g: i32, b: i32, a: i32) -> f64 {
        Self::to_double_bits_f(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0)
    }

    pub fn from_double(&mut self, value: f64) -> &mut Self {
        self.set_rgba8888(double_to_raw_long_bits(value) as i32)
    }

    pub fn abgr_of(r: i32, g: i32, b: i32, a: i32) -> i32 {
        (a << 24) | (b << 16) | (g << 8) | r
    }

    pub fn alpha(alpha: f32) -> i32 {
        (alpha * 255.0) as i32
    }

    pub fn luminance_alpha(luminance: f32, alpha: f32) -> i32 {
        (((luminance * 255.0) as i32) << 8) | (alpha * 255.0) as i32
    }

    pub fn rgb565_f(r: f32, g: f32, b: f32) -> i32 {
        (((r * 31.0) as i32) << 11) | (((g * 63.0) as i32) << 5) | (b * 31.0) as i32
    }

    pub fn rgba4444_f(r: f32, g: f32, b: f32, a: f32) -> i32 {
        (((r * 15.0) as i32) << 12) | (((g * 15.0) as i32) << 8) | (((b * 15.0) as i32) << 4) | (a * 15.0) as i32
    }

    pub fn rgb888_f(r: f32, g: f32, b: f32) -> i32 {
        (((r * 255.0) as i32) << 16) | (((g * 255.0) as i32) << 8) | (b * 255.0) as i32
    }

    pub fn rgba8888_f(r: f32, g: f32, b: f32, a: f32) -> i32 {
        (((r * 255.0) as i32) << 24) | (((g * 255.0) as i32) << 16) | (((b * 255.0) as i32) << 8) | (a * 255.0) as i32
    }

    pub fn argb8888_f(a: f32, r: f32, g: f32, b: f32) -> i32 {
        (((a * 255.0) as i32) << 24) | (((r * 255.0) as i32) << 16) | (((g * 255.0) as i32) << 8) | (b * 255.0) as i32
    }

    pub fn pack_rgba(r: i32, g: i32, b: i32, a: i32) -> i32 {
        (r << 24) | (g << 16) | (b << 8) | a
    }

    pub fn rgb565(&self) -> i32 {
        Self::rgb565_f(self.r, self.g, self.b)
    }

    pub fn rgba4444(&self) -> i32 {
        Self::rgba4444_f(self.r, self.g, self.b, self.a)
    }

    pub fn rgb888(&self) -> i32 {
        Self::rgb888_f(self.r, self.g, self.b)
    }

    pub fn rgba8888(&self) -> i32 {
        Self::rgba8888_f(self.r, self.g, self.b, self.a)
    }

    pub fn argb8888(&self) -> i32 {
        Self::argb8888_f(self.a, self.r, self.g, self.b)
    }

    /// `rgb565(int value)`: sets r, g, b.
    pub fn set_rgb565(&mut self, value: i32) -> &mut Self {
        self.r = ushr(value & 0x0000F800, 11) as f32 / 31.0;
        self.g = ushr(value & 0x000007E0, 5) as f32 / 63.0;
        self.b = (value & 0x0000001F) as f32 / 31.0;
        self
    }

    /// `rgba4444(int value)`
    pub fn set_rgba4444(&mut self, value: i32) -> &mut Self {
        self.r = ushr(value & 0x0000f000, 12) as f32 / 15.0;
        self.g = ushr(value & 0x00000f00, 8) as f32 / 15.0;
        self.b = ushr(value & 0x000000f0, 4) as f32 / 15.0;
        self.a = (value & 0x0000000f) as f32 / 15.0;
        self
    }

    /// `rgb888(int value)`
    pub fn set_rgb888(&mut self, value: i32) -> &mut Self {
        self.r = ushr(value & 0x00ff0000, 16) as f32 / 255.0;
        self.g = ushr(value & 0x0000ff00, 8) as f32 / 255.0;
        self.b = (value & 0x000000ff) as f32 / 255.0;
        self
    }

    /// `rgba8888(int value)`
    pub fn set_rgba8888(&mut self, value: i32) -> &mut Self {
        *self = Color { ..Self::from_rgba8888(value) };
        self
    }

    /// `argb8888(int value)`
    pub fn set_argb8888(&mut self, value: i32) -> &mut Self {
        self.a = ushr(value & 0xff000000u32 as i32, 24) as f32 / 255.0;
        self.r = ushr(value & 0x00ff0000, 16) as f32 / 255.0;
        self.g = ushr(value & 0x0000ff00, 8) as f32 / 255.0;
        self.b = (value & 0x000000ff) as f32 / 255.0;
        self
    }

    /// `abgr8888(float value)`: sets from a packed float color.
    pub fn set_abgr8888(&mut self, value: f32) -> &mut Self {
        let c = Self::float_to_int_color(value);
        self.a = ushr(c & 0xff000000u32 as i32, 24) as f32 / 255.0;
        self.b = ushr(c & 0x00ff0000, 16) as f32 / 255.0;
        self.g = ushr(c & 0x0000ff00, 8) as f32 / 255.0;
        self.r = (c & 0x000000ff) as f32 / 255.0;
        self
    }

    pub fn grays(value: f32) -> Color {
        Color::rgbf(value, value, value)
    }

    pub fn rgb(r: i32, g: i32, b: i32) -> Color {
        Color::rgbf(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    }

    /// Converts the color from a float ABGR encoding to an int ABGR encoding (restoring the alpha bit lost in packing).
    pub fn float_to_int_color(value: f32) -> i32 {
        let mut int_bits = float_to_raw_int_bits(value);
        int_bits |= ((ushr(int_bits, 24) as f32 * (255.0 / 254.0)) as i32) << 24;
        int_bits
    }

    /// Encodes the ABGR int color as a float (the bit at 0x01000000 is masked to avoid NaN).
    pub fn int_to_float_color(value: i32) -> f32 {
        int_bits_to_float(value & 0xfeffffffu32 as i32)
    }

    pub fn rand(&mut self) -> &mut Self {
        let (r, g, b) = (Mathf::random(), Mathf::random(), Mathf::random());
        self.set(r, g, b, 1.0)
    }

    pub fn rand_hue(&mut self) -> &mut Self {
        self.from_hsv(Mathf::random_f(360.0), 1.0, 1.0);
        self.a = 1.0;
        self
    }

    pub fn diff(&self, other: &Color) -> f32 {
        (self.hue() - other.hue()).abs() / 360.0 + (self.value() - other.value()).abs() + (self.saturation() - other.saturation()).abs()
    }

    pub fn rgba(&self) -> i32 {
        self.rgba8888()
    }

    /// `set(Color color)`
    pub fn set_color(&mut self, color: &Color) -> &mut Self {
        *self = *color;
        self
    }

    /// `set(Vec3 vec)`
    pub fn set_vec3(&mut self, vec: &Vec3) -> &mut Self {
        self.set_rgb(vec.x, vec.y, vec.z)
    }

    /// `mul(Color color)`
    pub fn mul(&mut self, color: &Color) -> &mut Self {
        self.r *= color.r;
        self.g *= color.g;
        self.b *= color.b;
        self.a *= color.a;
        self.clamp()
    }

    /// `mul(float value)`: rgb only.
    pub fn mul_f(&mut self, value: f32) -> &mut Self {
        self.r *= value;
        self.g *= value;
        self.b *= value;
        self.clamp()
    }

    /// `mula(float value)`: rgba.
    pub fn mula(&mut self, value: f32) -> &mut Self {
        self.r *= value;
        self.g *= value;
        self.b *= value;
        self.a *= value;
        self.clamp()
    }

    /// `add(Color color)`: rgb only.
    pub fn add(&mut self, color: &Color) -> &mut Self {
        self.r += color.r;
        self.g += color.g;
        self.b += color.b;
        self.clamp()
    }

    /// `sub(Color color)`: rgb only.
    pub fn sub(&mut self, color: &Color) -> &mut Self {
        self.r -= color.r;
        self.g -= color.g;
        self.b -= color.b;
        self.clamp()
    }

    pub fn clamp(&mut self) -> &mut Self {
        // Same comparisons as Java (NaN stays NaN).
        if self.r < 0.0 {
            self.r = 0.0;
        } else if self.r > 1.0 {
            self.r = 1.0;
        }
        if self.g < 0.0 {
            self.g = 0.0;
        } else if self.g > 1.0 {
            self.g = 1.0;
        }
        if self.b < 0.0 {
            self.b = 0.0;
        } else if self.b > 1.0 {
            self.b = 1.0;
        }
        if self.a < 0.0 {
            self.a = 0.0;
        } else if self.a > 1.0 {
            self.a = 1.0;
        }
        self
    }

    /// `set(float r, float g, float b, float a)`
    pub fn set(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r = r;
        self.g = g;
        self.b = b;
        self.a = a;
        self.clamp()
    }

    /// `set(float r, float g, float b)`
    pub fn set_rgb(&mut self, r: f32, g: f32, b: f32) -> &mut Self {
        self.r = r;
        self.g = g;
        self.b = b;
        self.clamp()
    }

    /// `set(int rgba)`
    pub fn set_int(&mut self, rgba: i32) -> &mut Self {
        self.set_rgba8888(rgba)
    }

    pub fn sum(&self) -> f32 {
        self.r + self.g + self.b
    }

    /// `add(float r, float g, float b, float a)`
    pub fn add_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r += r;
        self.g += g;
        self.b += b;
        self.a += a;
        self.clamp()
    }

    /// `add(float r, float g, float b)`
    pub fn add_rgb(&mut self, r: f32, g: f32, b: f32) -> &mut Self {
        self.r += r;
        self.g += g;
        self.b += b;
        self.clamp()
    }

    /// `sub(float r, float g, float b, float a)`
    pub fn sub_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r -= r;
        self.g -= g;
        self.b -= b;
        self.a -= a;
        self.clamp()
    }

    /// `sub(float r, float g, float b)`
    pub fn sub_rgb(&mut self, r: f32, g: f32, b: f32) -> &mut Self {
        self.r -= r;
        self.g -= g;
        self.b -= b;
        self.clamp()
    }

    pub fn inv(&mut self) -> &mut Self {
        self.r = 1.0 - self.r;
        self.g = 1.0 - self.g;
        self.b = 1.0 - self.b;
        self
    }

    /// `r(float r)`
    pub fn set_r(&mut self, r: f32) -> &mut Self {
        self.r = r;
        self
    }

    /// `g(float g)`
    pub fn set_g(&mut self, g: f32) -> &mut Self {
        self.g = g;
        self
    }

    /// `b(float b)`
    pub fn set_b(&mut self, b: f32) -> &mut Self {
        self.b = b;
        self
    }

    /// `a(float a)`
    pub fn set_a(&mut self, a: f32) -> &mut Self {
        self.a = a;
        self
    }

    pub fn mul_a(&mut self, a: f32) -> &mut Self {
        self.a *= a;
        self
    }

    /// `mul(float r, float g, float b, float a)`
    pub fn mul_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r *= r;
        self.g *= g;
        self.b *= b;
        self.a *= a;
        self.clamp()
    }

    /// Linearly interpolates between this color and the target color by t (in place).
    pub fn lerp(&mut self, target: &Color, t: f32) -> &mut Self {
        self.r += t * (target.r - self.r);
        self.g += t * (target.g - self.g);
        self.b += t * (target.b - self.b);
        self.a += t * (target.a - self.a);
        self.clamp()
    }

    /// `lerp(float r, float g, float b, float a, float t)`
    pub fn lerp_rgba(&mut self, r: f32, g: f32, b: f32, a: f32, t: f32) -> &mut Self {
        self.r += t * (r - self.r);
        self.g += t * (g - self.g);
        self.b += t * (b - self.b);
        self.a += t * (a - self.a);
        self.clamp()
    }

    pub fn premultiply_alpha(&mut self) -> &mut Self {
        self.r *= self.a;
        self.g *= self.a;
        self.b *= self.a;
        self
    }

    pub fn dst(&self, other: &Color) -> f32 {
        Vec3::dst_of(self.r, self.g, self.b, other.r, other.g, other.b)
    }

    /// `write(Color to)`: copies this color into `to`.
    pub fn write<'a>(&self, to: &'a mut Color) -> &'a mut Color {
        to.set_color(self)
    }

    pub fn hue(&self) -> f32 {
        self.to_hsv()[0]
    }

    pub fn saturation(&self) -> f32 {
        self.to_hsv()[1]
    }

    pub fn value(&self) -> f32 {
        self.to_hsv()[2]
    }

    /// `hue(float amount)`: sets the hue.
    pub fn set_hue(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[0] = amount;
        self.from_hsv_arr(&hsv)
    }

    /// `saturation(float amount)`
    pub fn set_saturation(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[1] = amount;
        self.from_hsv_arr(&hsv)
    }

    /// `value(float amount)`
    pub fn set_value(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[2] = amount;
        self.from_hsv_arr(&hsv)
    }

    pub fn shift_hue(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[0] += amount;
        self.from_hsv_arr(&hsv)
    }

    pub fn shift_saturation(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[1] += amount;
        self.from_hsv_arr(&hsv)
    }

    pub fn shift_value(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[2] += amount;
        self.from_hsv_arr(&hsv)
    }

    /// Packs the color components into a 32-bit integer with the format ABGR and then converts it to a float.
    pub fn to_float_bits(&self) -> f32 {
        Self::to_float_bits_f(self.r, self.g, self.b, self.a)
    }

    pub fn to_double_bits(&self) -> f64 {
        Self::to_double_bits_f(self.r, self.g, self.b, self.a)
    }

    /// Packs the color components into a 32-bit integer with the format ABGR.
    /// `abgr8888(float value)`: sets this color from packed ABGR float bits.
    pub fn abgr8888(&mut self, value: f32) -> &mut Self {
        let c = Self::float_to_int_color(value);
        self.a = ((c as u32 & 0xff000000) >> 24) as f32 / 255.0;
        self.b = ((c & 0x00ff0000) >> 16) as f32 / 255.0;
        self.g = ((c & 0x0000ff00) >> 8) as f32 / 255.0;
        self.r = (c & 0x000000ff) as f32 / 255.0;
        self
    }

    pub fn abgr(&self) -> i32 {
        (((255.0 * self.a) as i32) << 24) | (((255.0 * self.b) as i32) << 16) | (((255.0 * self.g) as i32) << 8) | ((255.0 * self.r) as i32)
    }

    /// `toString(StringBuilder builder)`: appends the RRGGBBAA hex form (Java pads the whole builder to 8 chars).
    pub fn to_string_into(&self, builder: &mut String) {
        let v = (((255.0 * self.r) as i32) << 24) | (((255.0 * self.g) as i32) << 16) | (((255.0 * self.b) as i32) << 8) | ((255.0 * self.a) as i32);
        builder.push_str(&format!("{:x}", v as u32));
        while builder.encode_utf16().count() < 8 {
            builder.insert(0, '0');
        }
    }

    /// Sets the color from HSV (hue in degrees [0,360], saturation and value in [0,1]).
    pub fn from_hsv(&mut self, h: f32, s: f32, v: f32) -> &mut Self {
        let x = (h / 60.0 + 6.0) % 6.0;
        let i = x as i32;
        let f = x - i as f32;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * f);
        let t = v * (1.0 - s * (1.0 - f));
        let (r, g, b) = match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        self.r = r;
        self.g = g;
        self.b = b;
        self.clamp()
    }

    /// `fromHsv(float[] hsv)`
    pub fn from_hsv_arr(&mut self, hsv: &[f32; 3]) -> &mut Self {
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    /// `toHsv(float[] hsv)`: [hue in degrees, saturation, value].
    pub fn to_hsv(&self) -> [f32; 3] {
        let mut hsv = [0.0f32; 3];
        let max = mathf::java_fmax(mathf::java_fmax(self.r, self.g), self.b);
        let min = mathf::java_fmin(mathf::java_fmin(self.r, self.g), self.b);
        let range = max - min;
        if range == 0.0 {
            hsv[0] = 0.0;
        } else if max == self.r {
            hsv[0] = (60.0 * (self.g - self.b) / range + 360.0) % 360.0;
        } else if max == self.g {
            hsv[0] = 60.0 * (self.b - self.r) / range + 120.0;
        } else {
            hsv[0] = 60.0 * (self.r - self.g) / range + 240.0;
        }
        hsv[1] = if max > 0.0 { 1.0 - min / max } else { 0.0 };
        hsv[2] = max;
        hsv
    }

    /// `toHsv(float[] hsv)` writing into an array.
    pub fn to_hsv_into<'a>(&self, hsv: &'a mut [f32; 3]) -> &'a mut [f32; 3] {
        *hsv = self.to_hsv();
        hsv
    }

    /// `HSVtoRGB(float h, float s, float v, float alpha)` (s and v in percent).
    pub fn hsv_to_rgb_alpha(h: f32, s: f32, v: f32, alpha: f32) -> Color {
        let mut c = Self::hsv_to_rgb(h, s, v);
        c.a = alpha;
        c
    }

    /// `HSVtoRGB(float h, float s, float v)`
    pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
        let mut c = Color::rgbaf(1.0, 1.0, 1.0, 1.0);
        Self::hsv_to_rgb_into(h, s, v, &mut c);
        c
    }

    /// `HSVtoRGB(float h, float s, float v, Color targetColor)`
    pub fn hsv_to_rgb_into(mut h: f32, mut s: f32, mut v: f32, target_color: &mut Color) -> &mut Color {
        if h == 360.0 {
            h = 359.0;
        }
        h = mathf::java_dmax(0.0, mathf::java_dmin(360.0, h as f64)) as f32;
        s = mathf::java_dmax(0.0, mathf::java_dmin(100.0, s as f64)) as f32;
        v = mathf::java_dmax(0.0, mathf::java_dmin(100.0, v as f64)) as f32;
        s /= 100.0;
        v /= 100.0;
        h /= 60.0;
        let i = Mathf::floor(h);
        let f = h - i as f32;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * f);
        let t = v * (1.0 - s * (1.0 - f));
        let (r, g, b) = match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        let a = target_color.a;
        target_color.set(r, g, b, a);
        target_color
    }

    /// `RGBtoHSV(Color c)`: [h (degrees), s (percent), v (percent)], rounded.
    pub fn rgb_to_hsv_color(c: &Color) -> [i32; 3] {
        Self::rgb_to_hsv(c.r, c.g, c.b)
    }

    /// `RGBtoHSV(float r, float g, float b)`
    pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> [i32; 3] {
        let min = mathf::java_fmin(mathf::java_fmin(r, g), b);
        let max = mathf::java_fmax(mathf::java_fmax(r, g), b);
        let mut v = max;
        let delta = max - min;
        let mut s;
        let mut h;
        if max != 0.0 {
            s = delta / max;
        } else {
            s = 0.0;
            h = 0.0;
            return [Mathf::round(h), Mathf::round(s), Mathf::round(v)];
        }
        if delta == 0.0 {
            h = 0.0;
        } else if r == max {
            h = (g - b) / delta;
        } else if g == max {
            h = 2.0 + (b - r) / delta;
        } else {
            h = 4.0 + (r - g) / delta;
        }
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
        s *= 100.0;
        v *= 100.0;
        [Mathf::round(h), Mathf::round(s), Mathf::round(v)]
    }

    pub fn cpy(&self) -> Color {
        *self
    }

    /// `lerp(Color[] colors, float s)`: samples a gradient (alpha set to 1).
    pub fn lerp_colors(&mut self, colors: &[Color], s: f32) -> &mut Self {
        let l = colors.len() as i32;
        let a = colors[Mathf::clamp_int((s * (l - 1) as f32) as i32, 0, l - 1) as usize];
        let b = colors[Mathf::clamp_int((s * (l - 1) as f32 + 1.0) as i32, 0, l - 1) as usize];
        let n = s * (l - 1) as f32 - ((s * (l - 1) as f32) as i32) as f32;
        let i = 1.0 - n;
        self.set(a.r * i + b.r * n, a.g * i + b.g * n, a.b * i + b.b * n, 1.0)
    }

    fn clampf(value: f32) -> i32 {
        (value as i32).clamp(0, 255)
    }

    pub fn ri(rgba: i32) -> i32 {
        ushr(rgba & 0xff000000u32 as i32, 24)
    }

    pub fn gi(rgba: i32) -> i32 {
        ushr(rgba & 0x00ff0000, 16)
    }

    pub fn bi(rgba: i32) -> i32 {
        ushr(rgba & 0x0000ff00, 8)
    }

    pub fn ai(rgba: i32) -> i32 {
        rgba & 0x000000ff
    }

    /// `muli(int ca, int cb)`: multiplies two RGBA8888 colors.
    pub fn muli(ca: i32, cb: i32) -> i32 {
        let (r, g, b, a) = (Self::ri(ca), Self::gi(ca), Self::bi(ca), Self::ai(ca));
        let (r2, g2, b2, a2) = (Self::ri(cb), Self::gi(cb), Self::bi(cb), Self::ai(cb));
        (Self::clampf((r * r2) as f32 / 255.0) << 24)
            | (Self::clampf((g * g2) as f32 / 255.0) << 16)
            | (Self::clampf((b * b2) as f32 / 255.0) << 8)
            | Self::clampf((a * a2) as f32 / 255.0)
    }

    /// `muli(int rgba, float value)`: multiplies rgb, keeps alpha.
    pub fn muli_f(rgba: i32, value: f32) -> i32 {
        let (r, g, b, a) = (Self::ri(rgba), Self::gi(rgba), Self::bi(rgba), Self::ai(rgba));
        (Self::clampf(r as f32 * value) << 24) | (Self::clampf(g as f32 * value) << 16) | (Self::clampf(b as f32 * value) << 8) | a
    }
}

/// `Color.whiteFloatBits` etc.
pub fn whiteFloatBits() -> f32 {
    Color::white.to_float_bits()
}
pub fn clearFloatBits() -> f32 {
    Color::clear.to_float_bits()
}
pub fn blackFloatBits() -> f32 {
    Color::black.to_float_bits()
}
pub fn whiteRgba() -> i32 {
    Color::white.rgba()
}
pub fn clearRgba() -> i32 {
    Color::clear.rgba()
}
pub fn blackRgba() -> i32 {
    Color::black.rgba()
}

impl PartialEq for Color {
    /// Java `equals`: same packed ABGR value.
    fn eq(&self, other: &Self) -> bool {
        self.abgr() == other.abgr()
    }
}

impl JavaHash for Color {
    fn java_hash(&self) -> i32 {
        let h = |v: f32| if v != 0.0 { float_to_int_bits(v) } else { 0 };
        let mut result = h(self.r);
        result = result.wrapping_mul(31).wrapping_add(h(self.g));
        result = result.wrapping_mul(31).wrapping_add(h(self.b));
        result = result.wrapping_mul(31).wrapping_add(h(self.a));
        result
    }
}

impl fmt::Display for Color {
    /// RRGGBBAA hex.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::new();
        self.to_string_into(&mut s);
        f.write_str(&s)
    }
}

impl fmt::Debug for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
