// port of: Arc-160.8/arc-core/src/arc/graphics/Pixmaps.java

//! Various pixmap utilities.
//!
//! Port notes: `noise` uses a fresh color instead of the shared `Tmp.c1` (same values); the cached
//! `drawPixmap` and `tmpArray` statics are thread-locals. Functions creating textures return `Rc<Texture>`.

use std::cell::RefCell;
use std::rc::Rc;

use crate::graphics::color::{self, Color};
use crate::graphics::g2d::pixmap_region::PixmapRegion;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::graphics::pixmap::Pixmap;
use crate::graphics::texture::{Texture, TextureWrap};
use crate::math::geom::geometry::Geometry;
use crate::math::geom::vec2::Vec2;
use crate::math::mathf::Mathf;
use crate::struct_::int_seq::IntSeq;
use crate::util::structs::Structs;

const offsets: [i32; 16] = [1, 0, 1, 1, 0, 1, -1, 1, -1, 0, -1, -1, 0, -1, 1, -1];

thread_local! {
    static DRAW_PIXMAP: RefCell<Option<Pixmap>> = const { RefCell::new(None) };
    static TMP_ARRAY: RefCell<IntSeq> = RefCell::new(IntSeq::new());
}

pub struct Pixmaps;

impl Pixmaps {
    pub fn noise(w: i32, h: i32) -> Pixmap {
        let mut out = Pixmap::new(w, h);
        let mut c1 = Color::new();
        for y in 0..h {
            for x in 0..w {
                out.set_color(x, y, c1.rand());
            }
        }
        out
    }

    pub fn noise_tex(w: i32, h: i32) -> Rc<Texture> {
        let mut p = Self::noise(w, h);
        let tex = Texture::new_pixmap(&p);
        tex.set_wrap(TextureWrap::repeat);
        p.dispose();
        Rc::new(tex)
    }

    pub fn flip(pixmap: &mut Pixmap) {
        let num_bytes = pixmap.width * pixmap.height * 4;
        let mut lines = vec![0u8; num_bytes as usize];
        let num_bytes_per_line = pixmap.width * 4;
        let pixels = &mut pixmap.pixels;
        for i in 0..pixmap.height {
            pixels.set_position((pixmap.height - i - 1) * num_bytes_per_line);
            pixels.get_bytes_range(&mut lines, i * num_bytes_per_line, num_bytes_per_line);
        }
        pixels.clear();
        pixels.put_bytes(&lines);
    }

    pub fn blend(source: &PixmapRegion, over: &PixmapRegion, alpha: f32) -> Pixmap {
        let mut out = Pixmap::new(source.width, source.height);
        let mut tc1 = Color::new();
        let mut tc2 = Color::new();

        for y in 0..source.height {
            for x in 0..source.width {
                tc2.set_int(over.get_raw(x, y));
                let val = tc1.set_int(source.get_raw(x, y)).lerp(&tc2, alpha).rgba();
                out.set_raw(x, y, val);
            }
        }

        out
    }

    /// `median(Pixmap input, int radius, double percentile)`
    pub fn median(input: &Pixmap, radius: i32, percentile: f64) -> Pixmap {
        TMP_ARRAY.with(|t| Self::median_tmp(input, radius, percentile, &mut t.borrow_mut()))
    }

    /// `median(Pixmap input, int radius, double percentile, IntSeq tmp)`
    pub fn median_tmp(input: &Pixmap, radius: i32, percentile: f64, tmp: &mut IntSeq) -> Pixmap {
        let mut pixmap = Pixmap::new(input.width, input.height);
        let (pw, ph) = (pixmap.width, pixmap.height);
        input.each(|x, y| {
            tmp.clear();
            Geometry::circle_bounded(x, y, pw, ph, radius, |cx, cy| tmp.add(input.get(cx, cy)));
            tmp.sort();
            let v = tmp.get(Mathf::clamp_int((tmp.size as f64 * percentile) as i32, 0, tmp.size - 1));
            pixmap.set_raw(x, y, v);
        });
        pixmap
    }

    /// `scale(Pixmap pixmap, int width, int height, boolean filter)`
    pub fn scale_to(pixmap: &Pixmap, width: i32, height: i32, filter: bool) -> Pixmap {
        let mut dest = Pixmap::new(width, height);
        dest.draw_full_f(pixmap, 0, 0, pixmap.width, pixmap.height, 0, 0, width, height, filter);
        dest
    }

    /// `scale(Pixmap input, float scale)`
    pub fn scale(input: &Pixmap, scale: f32) -> Pixmap {
        Self::scale_xy(input, scale, scale)
    }

    /// `scale(Pixmap input, float scalex, float scaley)`
    pub fn scale_xy(input: &Pixmap, scalex: f32, scaley: f32) -> Pixmap {
        let mut pixmap = Pixmap::new((input.width as f32 * scalex) as i32, (input.height as f32 * scaley) as i32);
        for y in 0..pixmap.height {
            for x in 0..pixmap.width {
                pixmap.set_raw(x, y, input.get_raw((x as f32 / scalex) as i32, (y as f32 / scaley) as i32));
            }
        }
        pixmap
    }

    /// `outline(PixmapRegion region, Color color, int radius)`
    pub fn outline_region(region: &PixmapRegion, color: &Color, radius: i32) -> Pixmap {
        Self::outline_region_padded(region, color, radius, 0)
    }

    /// `outline(PixmapRegion region, Color color, int radius, int padding)`
    pub fn outline_region_padded(region: &PixmapRegion, color: &Color, radius: i32, padding: i32) -> Pixmap {
        let outline_color = color.rgba8888();
        let mut out = Pixmap::new(region.width + padding * 2, region.height + padding * 2);
        out.draw_area(&region.pixmap, padding, padding, region.x, region.y, region.width, region.height);

        for y in 0..region.height {
            for x in 0..region.width {
                if region.get_a(x, y) < 255 {
                    let mut found = false;
                    'outer: for rx in -radius..=radius {
                        for ry in -radius..=radius {
                            if Structs::in_bounds(rx + x, ry + y, region.width, region.height) && (rx * rx + ry * ry <= radius * radius) && region.get_a(rx + x, ry + y) != 0 {
                                found = true;
                                break 'outer;
                            }
                        }
                    }
                    if found {
                        out.set(x + padding, y + padding, outline_color);
                    }
                }
            }
        }
        out
    }

    /// Outlines the input pixmap by 1 pixel. Java: `outline(Pixmap input, Color color)`
    pub fn outline(input: &Pixmap, color: &Color) -> Pixmap {
        let mut pixmap = input.copy();
        let col = color.rgba();

        for y in 0..pixmap.height {
            for x in 0..pixmap.width {
                // Java evaluates `input.empty(...)` before the bounds test: out-of-range reads of the
                // neighbouring row/column are within the buffer except at the very first/last pixel.
                let e = |x: i32, y: i32| -> bool {
                    let i = (x + y * input.width) * 4 + 3;
                    if i < 0 || i >= input.pixels.capacity() {
                        panic!("IndexOutOfBoundsException: {i}");
                    }
                    input.empty(x, y)
                };
                if e(x, y) && ((!e(x, y + 1) && y < pixmap.height - 1) || (!e(x, y - 1) && y > 0) || (!e(x - 1, y) && x > 0) || (!e(x + 1, y) && x < pixmap.width - 1)) {
                    pixmap.set(x, y, col);
                }
            }
        }
        pixmap
    }

    pub fn zoom(input: &Pixmap, scale: i32) -> Pixmap {
        let mut pixmap = Pixmap::new(input.width, input.height);
        for x in 0..pixmap.width {
            for y in 0..pixmap.height {
                pixmap.set(x, y, input.get(x / scale + pixmap.width / 2 / scale, y / scale + pixmap.height / 2 / scale));
            }
        }
        pixmap
    }

    /// `resize(Pixmap input, int width, int height)`
    pub fn resize(input: &Pixmap, width: i32, height: i32) -> Pixmap {
        let mut pixmap = Pixmap::new(width, height);
        pixmap.draw_at(input, width / 2 - input.width / 2, height / 2 - input.height / 2);
        pixmap
    }

    /// `resize(Pixmap input, int width, int height, int backgroundColor)`
    pub fn resize_bg(input: &Pixmap, width: i32, height: i32, background_color: i32) -> Pixmap {
        let mut pixmap = Pixmap::new(width, height);
        pixmap.fill(background_color);
        pixmap.draw_at(input, width / 2 - input.width / 2, height / 2 - input.height / 2);
        pixmap
    }

    pub fn crop(input: &Pixmap, x: i32, y: i32, width: i32, height: i32) -> Pixmap {
        if input.is_disposed() {
            panic!("IllegalStateException: input is disposed.");
        }
        let mut pixmap = Pixmap::new(width, height);
        pixmap.draw_area(input, 0, 0, x, y, width, height);
        pixmap
    }

    pub fn rotate(input: &Pixmap, angle: f32) -> Pixmap {
        let mut vector = Vec2::default();
        let mut pixmap = Pixmap::new(input.height, input.width);

        for y in 0..input.height {
            for x in 0..input.width {
                vector.set_xy(x as f32 - input.width as f32 / 2.0 + 0.5, y as f32 - input.height as f32 / 2.0);
                vector.rotate(-angle);
                let px = (vector.x + input.width as f32 / 2.0 + 0.01) as i32;
                let py = (vector.y + input.height as f32 / 2.0 + 0.01) as i32;
                let (pw, ph) = (pixmap.width, pixmap.height);
                pixmap.set(px - input.width / 2 + pw / 2, py - input.height / 2 + ph / 2, input.get(x, y));
            }
        }

        pixmap
    }

    pub fn empty(i: i32) -> bool {
        (i & 0x000000ff) == 0
    }

    pub fn hue_pixmap(width: i32, height: i32) -> Pixmap {
        let mut pixmap = Pixmap::new(width, height);
        let mut color = Color::rgbaf(1.0, 1.0, 1.0, 1.0);

        for x in 0..width {
            color.from_hsv(x as f32 / width as f32 * 360.0, 1.0, 1.0);
            let rgba = color.rgba();
            for y in 0..height {
                pixmap.set(x, y, rgba);
            }
        }
        pixmap
    }

    pub fn hue_texture(width: i32, height: i32) -> Rc<Texture> {
        Rc::new(Texture::new_pixmap(&Self::hue_pixmap(width, height)))
    }

    pub fn blank_pixmap() -> Pixmap {
        let mut pixmap = Pixmap::new(1, 1);
        pixmap.fill(color::whiteRgba());
        pixmap
    }

    pub fn blank_texture() -> Rc<Texture> {
        let texture = Texture::new_pixmap(&Self::blank_pixmap());
        texture.set_wrap_uv(TextureWrap::repeat, TextureWrap::repeat);
        Rc::new(texture)
    }

    pub fn blank_texture_region() -> TextureRegion {
        TextureRegion::new_texture(&Self::blank_texture())
    }

    pub fn draw_pixel(texture: &Texture, x: i32, y: i32, color: i32) {
        DRAW_PIXMAP.with(|d| {
            let mut d = d.borrow_mut();
            let draw_pixmap = d.get_or_insert_with(|| Pixmap::new(1, 1));
            draw_pixmap.set_raw(0, 0, color);
            texture.draw_at(draw_pixmap, Mathf::clamp_int(x, 0, texture.width() - 1), Mathf::clamp_int(y, 0, texture.height() - 1));
        });
    }

    /// Applies alpha bleeding to the target pixmap, but with only one iteration.
    /// This is faster than standard iterative bleeding.
    /// @return the input pixmap with its pixels modified.
    pub fn bleed(image: &mut Pixmap) -> &mut Pixmap {
        let (w, h) = (image.width, image.height);

        for y in 0..h {
            for x in 0..w {
                if image.empty(x, y) {
                    let (mut r, mut g, mut b, mut count) = (0, 0, 0, 0);
                    let pi = (x + y * w) * 4;
                    let pixels = &mut image.pixels;

                    //grab for each direction
                    let mut i = 0;
                    while i < 16 {
                        let nx = x + offsets[i];
                        let ny = y + offsets[i + 1];
                        let index = (ny * w + nx) * 4;
                        if nx >= 0 && ny >= 0 && nx < w && ny < h && pixels.get_at(index + 3) != 0 {
                            r += pixels.get_at(index) as i32 & 0xff;
                            g += pixels.get_at(index + 1) as i32 & 0xff;
                            b += pixels.get_at(index + 2) as i32 & 0xff;
                            count += 1;
                        }
                        i += 2;
                    }

                    if count > 0 {
                        pixels.put_at(pi, (r / count) as i8);
                        pixels.put_at(pi + 1, (g / count) as i8);
                        pixels.put_at(pi + 2, (b / count) as i8);
                    }
                }
            }
        }
        image
    }

    pub fn antialias(pixmap: &mut Pixmap) {
        let mut prev = pixmap.copy();

        let mut p = [0i32; 9];

        for y in 0..prev.height {
            for x in 0..prev.width {
                let a_ = prev.get_clamp(x - 1, y + 1);
                let b_ = prev.get_clamp(x, y + 1);
                let c_ = prev.get_clamp(x + 1, y + 1);
                let d_ = prev.get_clamp(x - 1, y);
                let e_ = prev.get_clamp(x, y);
                let f_ = prev.get_clamp(x + 1, y);
                let g_ = prev.get_clamp(x - 1, y - 1);
                let h_ = prev.get_clamp(x, y - 1);
                let i_ = prev.get_clamp(x + 1, y - 1);

                p.fill(e_);

                if d_ == b_ && d_ != h_ && b_ != f_ {
                    p[0] = d_;
                }
                if (d_ == b_ && d_ != h_ && b_ != f_ && e_ != c_) || (b_ == f_ && b_ != d_ && f_ != h_ && e_ != a_) {
                    p[1] = b_;
                }
                if b_ == f_ && b_ != d_ && f_ != h_ {
                    p[2] = f_;
                }
                if (h_ == d_ && h_ != f_ && d_ != b_ && e_ != a_) || (d_ == b_ && d_ != h_ && b_ != f_ && e_ != g_) {
                    p[3] = d_;
                }
                if (b_ == f_ && b_ != d_ && f_ != h_ && e_ != i_) || (f_ == h_ && f_ != b_ && h_ != d_ && e_ != c_) {
                    p[5] = f_;
                }
                if h_ == d_ && h_ != f_ && d_ != b_ {
                    p[6] = d_;
                }
                if (f_ == h_ && f_ != b_ && h_ != d_ && e_ != g_) || (h_ == d_ && h_ != f_ && d_ != b_ && e_ != i_) {
                    p[7] = h_;
                }
                if f_ == h_ && f_ != b_ && h_ != d_ {
                    p[8] = f_;
                }

                let (mut sumr, mut sumg, mut sumb, mut suma) = (0f32, 0f32, 0f32, 0f32);

                for &val in p.iter() {
                    let v = val as u32;
                    let r = ((v & 0xff000000) >> 24) as f32 / 255.0;
                    let g = ((v & 0x00ff0000) >> 16) as f32 / 255.0;
                    let b = ((v & 0x0000ff00) >> 8) as f32 / 255.0;
                    let a = (v & 0x000000ff) as f32 / 255.0;

                    sumr += r * a;
                    sumg += g * a;
                    sumb += b * a;
                    suma += a;
                }

                let mut fm = if suma <= 0.001 { 0.0 } else { 1.0 / suma };
                sumr *= fm;
                sumg *= fm;
                sumb *= fm;

                let mut total = 0f32;
                let (mut tr, mut tg, mut tb, mut ta) = (0f32, 0f32, 0f32, 0f32);

                for &val in p.iter() {
                    let v = val as u32;
                    let mut r = ((v & 0xff000000) >> 24) as f32 / 255.0;
                    let mut g = ((v & 0x00ff0000) >> 16) as f32 / 255.0;
                    let mut b = ((v & 0x0000ff00) >> 8) as f32 / 255.0;
                    let a = (v & 0x000000ff) as f32 / 255.0;

                    let t = 1.0 - a;

                    r += t * (sumr - r);
                    g += t * (sumg - g);
                    b += t * (sumb - b);

                    tr += r;
                    tg += g;
                    tb += b;
                    ta += a;
                    total += 1.0;
                }

                fm = 1.0 / total;
                pixmap.set_raw(x, y, Color::rgba8888_f(tr * fm, tg * fm, tb * fm, ta * fm));
            }
        }

        prev.dispose();
    }

    /// Applies alpha bleeding to the target pixmap.
    /// @return the input pixmap with its pixels modified.
    /// Java: `bleed(Pixmap image, int maxIterations)`
    pub fn bleed_iter(image: &mut Pixmap, max_iterations: i32) -> &mut Pixmap {
        let total = (image.width * image.height) as usize;
        let (iw, ih) = (image.width, image.height);
        let pixels = &mut image.pixels;

        let mut data = vec![false; total];
        let mut pending = vec![0i32; total];
        let mut changing = vec![0i32; total];
        let mut pending_size = 0usize;
        let mut changing_size = 0usize;

        for i in 0..total {
            if pixels.get_at(i as i32 * 4 + 3) == 0 {
                pending[pending_size] = i as i32;
                pending_size += 1;
            } else {
                data[i] = true;
            }
        }

        let mut iterations = 0;
        let mut last_pending: i64 = -1;
        while pending_size > 0 && pending_size as i64 != last_pending && iterations < max_iterations {
            last_pending = pending_size as i64;
            let mut index = 0usize;

            while index < pending_size {
                let pixel_index = pending[index];
                index += 1;
                let x = pixel_index % iw;
                let y = pixel_index / iw;
                let (mut r, mut g, mut b) = (0, 0, 0);
                let mut count = 0;

                let mut i = 0;
                while i < 16 {
                    let nx = x + offsets[i];
                    let ny = y + offsets[i + 1];
                    i += 2;

                    if nx < 0 || nx >= iw || ny < 0 || ny >= ih {
                        continue;
                    }

                    let current_pixel_index = ny * iw + nx;
                    if data[current_pixel_index as usize] {
                        let si = current_pixel_index * 4;
                        r += pixels.get_at(si) as i32 & 0xff;
                        g += pixels.get_at(si + 1) as i32 & 0xff;
                        b += pixels.get_at(si + 2) as i32 & 0xff;
                        count += 1;
                    }
                }

                if count != 0 {
                    let idx = pixel_index * 4;
                    pixels.put_at(idx, (r / count) as i8);
                    pixels.put_at(idx + 1, (g / count) as i8);
                    pixels.put_at(idx + 2, (b / count) as i8);

                    index -= 1;
                    let value = pending[index];
                    pending_size -= 1;
                    pending[index] = pending[pending_size];
                    changing[changing_size] = value;
                    changing_size += 1;
                }
            }

            for i in 0..changing_size {
                data[changing[i] as usize] = true;
            }
            changing_size = 0;
            iterations += 1;
        }

        image
    }
}
