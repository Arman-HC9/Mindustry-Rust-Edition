// port of: Arc-160.8/arc-core/src/arc/graphics/Pixmap.java

//! A Pixmap represents an image in memory. It has a width and height expressed in pixels, with each pixel being stored in RGBA8888 format.
//! Coordinates of pixels are specified with respect to the top left corner of the image, with the x-axis pointing to the right and the y-axis pointing downwards.
//!
//! The `draw_full` method will scale and stretch the source image to a target image. There either nearest neighbour
//! or bilinear filtering can be used.
//!
//! A Pixmap stores its data in a direct byte buffer. Call `dispose()` when the pixmap is no longer needed.
//!
//! Port notes:
//! - The Java natives (stb_image + malloc) are replaced by a direct `ByteBuffer` and the `png` crate, which
//!   produces the same RGBA8888 output as `stbi_load_from_memory(..., STBI_rgb_alpha)` for PNG input
//!   (palette/tRNS expansion, grayscale → RGB, 16-bit → high byte, no gamma). Like the native path, an
//!   allocated pixmap has a positive handle, so `dispose()`/`is_disposed()` behave as with natives; a
//!   pixmap wrapping a caller's buffer has handle -1. JPEG/BMP input (stb only) is not supported.
//! - A Java `Pixmap` reference held in several places is `share()`: the copy shares the pixel storage.
//! - Java overloads of `draw` are `draw_*` variants named after their arguments.

use std::sync::Arc;

use crate::core::Core;
use crate::files::fi::Fi;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::graphics::color::Color;
use crate::graphics::g2d::pixmap_region::PixmapRegion;
use crate::graphics::gl_class::Gl;
use crate::math::mathf::Mathf;
use crate::rt::nio::ByteBuffer;
use crate::util::disposable::Disposable;

crate::java_enum! {
    /// Different pixel formats.
    pub enum Format {
        alpha,
        intensity,
        luminanceAlpha,
        rgb565,
        rgba4444,
        rgb888,
        rgba8888,
    }
}

impl Format {
    /// `Format.all`
    pub fn all() -> &'static [Format] {
        Format::values()
    }

    pub fn gl_format(self) -> i32 {
        match self {
            Format::alpha | Format::intensity => Gl::alpha,
            Format::luminanceAlpha => Gl::luminanceAlpha,
            Format::rgb565 | Format::rgb888 => Gl::rgb,
            Format::rgba4444 | Format::rgba8888 => Gl::rgba,
        }
    }

    pub fn gl_type(self) -> i32 {
        match self {
            Format::alpha | Format::intensity | Format::luminanceAlpha | Format::rgb888 | Format::rgba8888 => Gl::unsignedByte,
            Format::rgb565 => Gl::unsignedShort565,
            Format::rgba4444 => Gl::unsignedShort4444,
        }
    }
}

pub struct Pixmap {
    /// Size of the pixmap. Do not modify unless you know what you are doing.
    pub width: i32,
    pub height: i32,
    /// Internal data, arranged as RGBA with 1 byte per component. This buffer must be direct.
    pub pixels: ByteBuffer,
    /// Positive for a pixmap owning its memory (Java: native address), 0 once disposed,
    /// -1 when wrapping a caller's buffer. Shared by all `share()` references, like the Java object.
    handle: Arc<AtomicI64>,
}

impl std::fmt::Debug for Pixmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pixmap:{}x{}", self.width, self.height)
    }
}

impl std::fmt::Display for Pixmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pixmap:{}x{}", self.width, self.height)
    }
}

impl Pixmap {
    /// Creates a new Pixmap instance with the given width and height (zero-filled).
    pub fn new(width: i32, height: i32) -> Self {
        // native path: malloc + memset 0
        let size = width.wrapping_mul(height).wrapping_mul(4);
        if size < 0 {
            panic!("ArcRuntimeException: Error creating pixmap (out of memory?)");
        }
        Pixmap { width, height, pixels: ByteBuffer::allocate_direct(size), handle: Arc::new(AtomicI64::new(1)) }
    }

    /// `Pixmap(byte[] encodedData)`
    pub fn new_encoded(encoded_data: &[u8]) -> Self {
        Self::new_encoded_range(encoded_data, 0, encoded_data.len() as i32)
    }

    /// Creates a new Pixmap instance from the given encoded image data (PNG).
    /// Java: `Pixmap(byte[] encodedData, int offset, int len)`
    pub fn new_encoded_range(encoded_data: &[u8], offset: i32, len: i32) -> Self {
        Self::load(encoded_data, offset, len, None)
    }

    /// `Pixmap(String file)`: an internal file (`Fi.get(file)` when there is no `Core.files`).
    pub fn new_path(file: &str) -> Self {
        let fi = if Core::has_files() { Core::files().internal(file) } else { Fi::get(file) };
        Self::new_file(&fi)
    }

    /// Creates a new Pixmap instance from the given file. The file must be a Png, Jpeg or Bitmap.
    /// Java: `Pixmap(Fi file)`
    pub fn new_file(file: &Fi) -> Self {
        let bytes = file.read_bytes();
        Self::load(&bytes, 0, bytes.len() as i32, Some(&file.to_string()))
    }

    /// `Pixmap(Fi file)` with the file content already read; `name` is the file's `toString()` (its path).
    pub fn new_encoded_named(bytes: &[u8], name: &str) -> Self {
        Self::load(bytes, 0, bytes.len() as i32, Some(name))
    }

    /// Creates a pixmap from a direct ByteBuffer. Java: `Pixmap(ByteBuffer buffer, int width, int height)`
    pub fn new_buffer(mut buffer: ByteBuffer, width: i32, height: i32) -> Self {
        if !buffer.is_direct() {
            panic!("ArcRuntimeException: Pixmaps may only use direct/native ByteBuffers!");
        }
        let cap = buffer.capacity();
        buffer.set_position(0);
        buffer.set_limit(cap);
        Pixmap { width, height, pixels: buffer, handle: Arc::new(AtomicI64::new(-1)) }
    }

    /// A second Java reference to this pixmap: same pixel storage (writes are visible to both).
    pub fn share(&self) -> Pixmap {
        Pixmap { width: self.width, height: self.height, pixels: self.pixels.clone(), handle: self.handle.clone() }
    }

    /// Whether both pixmaps use the same pixel storage (Java reference equality of `pixels`).
    pub fn same_pixels(&self, other: &Pixmap) -> bool {
        self.pixels.shares_storage(&other.pixels)
    }

    /// @return a newly allocated copy with the same pixels.
    pub fn copy(&self) -> Pixmap {
        let out = Pixmap::new(self.width, self.height);
        copy_mem(&self.pixels, 0, &out.pixels, 0, self.pixels.capacity());
        out
    }

    /// Iterates through every position in this Pixmap.
    pub fn each(&self, mut cons: impl FnMut(i32, i32)) {
        for y in 0..self.height {
            for x in 0..self.width {
                cons(x, y);
            }
        }
    }

    pub fn replace(&mut self, mut func: impl FnMut(i32) -> i32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let v = func(self.get_raw(x, y));
                self.set_raw(x, y, v);
            }
        }
    }

    /// Fills the complete bitmap with the specified color.
    pub fn fill(&mut self, color: i32) {
        let len = self.width * self.height * 4;
        let mut i = 0;
        while i < len {
            self.pixels.put_int_at(i, color);
            i += 4;
        }
    }

    /// Fills the complete bitmap with the specified color.
    pub fn fill_color(&mut self, color: &Color) {
        self.fill(color.rgba());
    }

    /// @return whether this point is in the pixmap.
    #[inline]
    pub fn in_(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn crop(&self, x: i32, y: i32, width: i32, height: i32) -> Pixmap {
        if self.is_disposed() {
            panic!("IllegalStateException: input is disposed.");
        }
        let mut pixmap = Pixmap::new(width, height);
        pixmap.draw_area(self, 0, 0, x, y, width, height);
        pixmap
    }

    /// @return a newly allocated pixmap, flipped vertically.
    pub fn flip_y(&self) -> Pixmap {
        let mut copy = Pixmap::new(self.width, self.height);

        //TODO this can be optimized significantly by putting each line
        for y in 0..self.height {
            for x in 0..self.width {
                copy.set_raw(x, self.height - 1 - y, self.get_raw(x, y));
            }
        }

        copy
    }

    /// @return a newly allocated pixmap, flipped horizontally.
    pub fn flip_x(&self) -> Pixmap {
        let mut copy = Pixmap::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                copy.set(self.width - 1 - x, y, self.get_raw(x, y));
            }
        }

        copy
    }

    /// @return a newly allocated pixmap with the specified outline.
    pub fn outline_color(&self, color: &Color, radius: i32) -> Pixmap {
        self.outline(color.rgba(), radius)
    }

    /// @return a newly allocated pixmap with the specified outline.
    pub fn outline(&self, color: i32, radius: i32) -> Pixmap {
        let mut pixmap = self.copy();

        //TODO this messes with antialiasing?
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get_a(x, y) == 0 {
                    let mut found = false;
                    'outer: for dx in -radius..=radius {
                        for dy in -radius..=radius {
                            if (dx * dx + dy * dy <= radius * radius) && !Self::empty_color(self.get(x + dx, y + dy)) {
                                found = true;
                                break 'outer;
                            }
                        }
                    }
                    if found {
                        pixmap.set_raw(x, y, color);
                    }
                }
            }
        }
        pixmap
    }

    /// Draws a line between the given coordinates using the provided RGBA color.
    pub fn draw_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut e2;
        let mut err = dx - dy;

        loop {
            self.set(x, y, color);
            if x == x2 && y == y2 {
                return;
            }

            e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }

            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Draws a rectangle outline starting at x, y extending by width to the right and by height downwards (y-axis points downwards) using the provided color.
    pub fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: i32) {
        self.hline(x, x + width - 1, y, color);
        self.hline(x, x + width - 1, y + height - 1, color);
        self.vline(y, y + height - 1, x, color);
        self.vline(y, y + height - 1, x + width - 1, color);
    }

    fn circle_points(&mut self, cx: i32, cy: i32, x: i32, y: i32, col: i32) {
        if x == 0 {
            self.set(cx, cy + y, col);
            self.set(cx, cy - y, col);
            self.set(cx + y, cy, col);
            self.set(cx - y, cy, col);
        } else if x == y {
            self.set(cx + x, cy + y, col);
            self.set(cx - x, cy + y, col);
            self.set(cx + x, cy - y, col);
            self.set(cx - x, cy - y, col);
        } else if x < y {
            self.set(cx + x, cy + y, col);
            self.set(cx - x, cy + y, col);
            self.set(cx + x, cy - y, col);
            self.set(cx - x, cy - y, col);
            self.set(cx + y, cy + x, col);
            self.set(cx - y, cy + x, col);
            self.set(cx + y, cy - x, col);
            self.set(cx - y, cy - x, col);
        }
    }

    pub fn draw_circle(&mut self, x: i32, y: i32, radius: i32, col: i32) {
        let mut px = 0;
        let mut py = radius;
        let mut p = (5 - radius * 4) / 4;

        self.circle_points(x, y, px, py, col);
        while px < py {
            px += 1;
            if p < 0 {
                p += 2 * px + 1;
            } else {
                py -= 1;
                p += 2 * (px - py) + 1;
            }
            self.circle_points(x, y, px, py, col);
        }
    }

    /// `draw(PixmapRegion region)`
    pub fn draw_region(&mut self, region: &PixmapRegion) {
        self.draw_full(&region.pixmap, region.x, region.y, region.width, region.height, 0, 0, region.width, region.height);
    }

    /// `draw(PixmapRegion region, boolean blend)`
    pub fn draw_region_blend(&mut self, region: &PixmapRegion, blend: bool) {
        self.draw_full_fb(&region.pixmap, region.x, region.y, region.width, region.height, 0, 0, region.width, region.height, false, blend);
    }

    /// `draw(PixmapRegion region, int x, int y)`
    pub fn draw_region_at(&mut self, region: &PixmapRegion, x: i32, y: i32) {
        self.draw_full(&region.pixmap, region.x, region.y, region.width, region.height, x, y, region.width, region.height);
    }

    /// `draw(PixmapRegion region, int x, int y, int width, int height)`
    pub fn draw_region_sized(&mut self, region: &PixmapRegion, x: i32, y: i32, width: i32, height: i32) {
        self.draw_full(&region.pixmap, region.x, region.y, region.width, region.height, x, y, width, height);
    }

    /// `draw(PixmapRegion region, int x, int y, int srcx, int srcy, int srcWidth, int srcHeight)`
    pub fn draw_region_area(&mut self, region: &PixmapRegion, x: i32, y: i32, srcx: i32, srcy: i32, src_width: i32, src_height: i32) {
        self.draw_area(&region.pixmap, x, y, region.x + srcx, region.y + srcy, src_width, src_height);
    }

    /// `draw(PixmapRegion region, int srcx, int srcy, int srcWidth, int srcHeight, int dstx, int dsty, int dstWidth, int dstHeight)`
    pub fn draw_region_full(&mut self, region: &PixmapRegion, srcx: i32, srcy: i32, src_width: i32, src_height: i32, dstx: i32, dsty: i32, dst_width: i32, dst_height: i32) {
        self.draw_full(&region.pixmap, region.x + srcx, region.y + srcy, src_width, src_height, dstx, dsty, dst_width, dst_height);
    }

    /// `draw(Pixmap pixmap, boolean blend)`
    pub fn draw_blend(&mut self, pixmap: &Pixmap, blend: bool) {
        self.draw_full_fb(pixmap, 0, 0, pixmap.width, pixmap.height, 0, 0, pixmap.width, pixmap.height, false, blend);
    }

    /// `draw(Pixmap pixmap)`
    pub fn draw(&mut self, pixmap: &Pixmap) {
        self.draw_at(pixmap, 0, 0);
    }

    /// Draws an area from another Pixmap to this Pixmap. Java: `draw(Pixmap pixmap, int x, int y)`
    pub fn draw_at(&mut self, pixmap: &Pixmap, x: i32, y: i32) {
        self.draw_area(pixmap, x, y, 0, 0, pixmap.width, pixmap.height);
    }

    /// Draws an area from another Pixmap to this Pixmap. Java: `draw(Pixmap pixmap, int x, int y, boolean blending)`
    pub fn draw_at_blend(&mut self, pixmap: &Pixmap, x: i32, y: i32, blending: bool) {
        self.draw_full_fb(pixmap, 0, 0, pixmap.width, pixmap.height, x, y, pixmap.width, pixmap.height, false, blending);
    }

    /// Draws an area from another Pixmap to this Pixmap. Java: `draw(Pixmap pixmap, int x, int y, int width, int height)`
    pub fn draw_sized(&mut self, pixmap: &Pixmap, x: i32, y: i32, width: i32, height: i32) {
        self.draw_sized_filter(pixmap, x, y, width, height, false);
    }

    /// Draws an area from another Pixmap to this Pixmap. Java: `draw(Pixmap pixmap, int x, int y, int width, int height, boolean filter)`
    pub fn draw_sized_filter(&mut self, pixmap: &Pixmap, x: i32, y: i32, width: i32, height: i32, filter: bool) {
        self.draw_full_f(pixmap, 0, 0, pixmap.width, pixmap.height, x, y, width, height, filter);
    }

    /// Draws an area from another Pixmap to this Pixmap.
    /// Java: `draw(Pixmap pixmap, int x, int y, int srcx, int srcy, int srcWidth, int srcHeight)`
    pub fn draw_area(&mut self, pixmap: &Pixmap, x: i32, y: i32, srcx: i32, srcy: i32, src_width: i32, src_height: i32) {
        self.draw_full(pixmap, srcx, srcy, src_width, src_height, x, y, src_width, src_height);
    }

    /// Draws an area from another Pixmap to this Pixmap. This will automatically scale and stretch the source image to the
    /// specified target rectangle.
    /// Java: `draw(Pixmap pixmap, int srcx, int srcy, int srcWidth, int srcHeight, int dstx, int dsty, int dstWidth, int dstHeight)`
    pub fn draw_full(&mut self, pixmap: &Pixmap, srcx: i32, srcy: i32, src_width: i32, src_height: i32, dstx: i32, dsty: i32, dst_width: i32, dst_height: i32) {
        self.draw_full_f(pixmap, srcx, srcy, src_width, src_height, dstx, dsty, dst_width, dst_height, false);
    }

    /// Java: `draw(Pixmap, int srcx, int srcy, int srcWidth, int srcHeight, int dstx, int dsty, int dstWidth, int dstHeight, boolean filtering)`
    pub fn draw_full_f(&mut self, pixmap: &Pixmap, srcx: i32, srcy: i32, src_width: i32, src_height: i32, dstx: i32, dsty: i32, dst_width: i32, dst_height: i32, filtering: bool) {
        self.draw_full_fb(pixmap, srcx, srcy, src_width, src_height, dstx, dsty, dst_width, dst_height, filtering, false);
    }

    /// Draws `self` onto itself (Java: `pixmap.draw(pixmap, ...)` with the same object).
    pub fn draw_self(&mut self, srcx: i32, srcy: i32, src_width: i32, src_height: i32, dstx: i32, dsty: i32, dst_width: i32, dst_height: i32, filtering: bool, blending: bool) {
        let me = self.share();
        self.draw_full_fb(&me, srcx, srcy, src_width, src_height, dstx, dsty, dst_width, dst_height, filtering, blending);
    }

    /// Draws an area from another Pixmap to this Pixmap. This will automatically scale and stretch the source image to the
    /// specified target rectangle. Blending is currently unsupported for stretched/scaled pixmaps.
    /// Java: `draw(Pixmap pixmap, int srcx, int srcy, int srcWidth, int srcHeight, int dstx, int dsty, int dstWidth, int dstHeight, boolean filtering, boolean blending)`
    pub fn draw_full_fb(
        &mut self,
        pixmap: &Pixmap,
        srcx: i32,
        srcy: i32,
        src_width: i32,
        src_height: i32,
        dstx: i32,
        dsty: i32,
        dst_width: i32,
        dst_height: i32,
        filtering: bool,
        blending: bool,
    ) {
        let (width, height, owidth, oheight) = (self.width, self.height, pixmap.width, pixmap.height);

        //don't bother drawing invalid regions
        if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
            return;
        }

        if src_width == dst_width && src_height == dst_height {
            //same-size blit, no filtering
            let mut sy = srcy;
            let mut dy = dsty;

            if blending {
                while sy < srcy + src_height {
                    if !(sy < 0 || dy < 0) {
                        if sy >= oheight || dy >= height {
                            break;
                        }
                        let mut sx = srcx;
                        let mut dx = dstx;
                        while sx < srcx + src_width {
                            if !(sx < 0 || dx < 0) {
                                if sx >= owidth || dx >= width {
                                    break;
                                }
                                let v = Self::blend(pixmap.get_raw(sx, sy), self.get_raw(dx, dy));
                                self.set_raw(dx, dy, v);
                            }
                            sx += 1;
                            dx += 1;
                        }
                    }
                    sy += 1;
                    dy += 1;
                }
            } else if !self.same_pixels(pixmap) {
                //make sure the buffers are different to prevent a crash
                let mut start_y = dsty.max(0);
                let end_y = (dsty + dst_height.min(oheight)).min(height).min(dsty - srcy + oheight);
                let start_x = dstx.max(0);
                let end_x = (dstx + dst_width.min(owidth)).min(width).min(dstx - srcx + owidth);
                let offset_y = dsty - srcy;
                let scan_x = srcx.max(-dstx).max(0);
                let scan_width = (end_x - start_x) * 4;

                while start_y < end_y {
                    copy_mem(&pixmap.pixels, ((start_y - offset_y) * owidth + scan_x) * 4, &self.pixels, (start_y * width + start_x) * 4, scan_width);
                    start_y += 1;
                }
            } else {
                //drawing a pixmap onto itself is not a good idea, but it's better than crashing
                while sy < srcy + src_height {
                    if !(sy < 0 || dy < 0) {
                        if sy >= oheight || dy >= height {
                            break;
                        }
                        let mut sx = srcx;
                        let mut dx = dstx;
                        while sx < srcx + src_width {
                            if !(sx < 0 || dx < 0) {
                                if sx >= owidth || dx >= width {
                                    break;
                                }
                                let v = pixmap.get_raw(sx, sy);
                                self.set_raw(dx, dy, v);
                            }
                            sx += 1;
                            dx += 1;
                        }
                    }
                    sy += 1;
                    dy += 1;
                }
            }
        } else if filtering {
            //blit with bilinear filtering
            let x_ratio = (src_width as f32 - 1.0) / dst_width as f32;
            let y_ratio = (src_height as f32 - 1.0) / dst_height as f32;
            let r_x = Mathf::round(x_ratio).max(1);
            let r_y = Mathf::round(y_ratio).max(1);
            let spitch = 4 * owidth;
            let spixels = &pixmap.pixels;

            for i in 0..dst_height {
                let sy = (i as f32 * y_ratio) as i32 + srcy;
                let dy = i + dsty;
                let ydiff = (y_ratio * i as f32 + srcy as f32) - sy as f32;
                if sy < 0 || dy < 0 {
                    continue;
                }
                if sy >= oheight || dy >= height {
                    break;
                }

                for j in 0..dst_width {
                    let sx = (j as f32 * x_ratio) as i32 + srcx;
                    let dx = j + dstx;
                    let xdiff = (x_ratio * j as f32 + srcx as f32) - sx as f32;
                    if sx < 0 || dx < 0 {
                        continue;
                    }
                    if sx >= owidth || dx >= width {
                        break;
                    }

                    let srcp = (sx + sy * owidth) * 4;
                    let c1 = spixels.get_int_at(srcp);
                    let c2 = if sx + r_x < src_width { spixels.get_int_at(srcp + 4 * r_x) } else { c1 };
                    let c3 = if sy + r_y < src_height { spixels.get_int_at(srcp + spitch * r_y) } else { c1 };
                    let c4 = if sx + r_x < src_width && sy + r_y < src_height { spixels.get_int_at(srcp + 4 * r_x + spitch * r_y) } else { c1 };

                    let ta = (1.0 - xdiff) * (1.0 - ydiff);
                    let tb = (xdiff) * (1.0 - ydiff);
                    let tc = (1.0 - xdiff) * (ydiff);
                    let td = (xdiff) * (ydiff);

                    let ch = |c: i32, shift: u32| ((c as u32 >> shift) & 0xff) as f32;
                    let r = (ch(c1, 24) * ta + ch(c2, 24) * tb + ch(c3, 24) * tc + ch(c4, 24) * td) as i32 & 0xff;
                    let g = (ch(c1, 16) * ta + ch(c2, 16) * tb + ch(c3, 16) * tc + ch(c4, 16) * td) as i32 & 0xff;
                    let b = (ch(c1, 8) * ta + ch(c2, 8) * tb + ch(c3, 8) * tc + ch(c4, 8) * td) as i32 & 0xff;
                    let a = (ch(c1, 0) * ta + ch(c2, 0) * tb + ch(c3, 0) * tc + ch(c4, 0) * td) as i32 & 0xff;
                    let srccol = (r << 24) | (g << 16) | (b << 8) | a;

                    let v = if !blending { srccol } else { Self::blend(srccol, self.get_raw(dx, dy)) };
                    self.set_raw(dx, dy, v);
                }
            }
        } else {
            //blit with nearest neighbor filtering
            let xratio = (src_width << 16) / dst_width + 1;
            let yratio = (src_height << 16) / dst_height + 1;

            for i in 0..dst_height {
                let sy = (i.wrapping_mul(yratio) >> 16) + srcy;
                let dy = i + dsty;
                if sy < 0 || dy < 0 {
                    continue;
                }
                if sy >= oheight || dy >= height {
                    break;
                }

                for j in 0..dst_width {
                    let sx = (j.wrapping_mul(xratio) >> 16) + srcx;
                    let dx = j + dstx;
                    if sx < 0 || dx < 0 {
                        continue;
                    }
                    if sx >= owidth || dx >= width {
                        break;
                    }

                    let v = if !blending { pixmap.get_raw(sx, sy) } else { Self::blend(pixmap.get_raw(sx, sy), self.get_raw(dx, dy)) };
                    self.set_raw(dx, dy, v);
                }
            }
        }
    }

    /// Fills a rectangle starting at x, y extending by width to the right and by height downwards (y-axis points downwards) using
    /// the given color.
    pub fn fill_rect(&mut self, mut x: i32, mut y: i32, width: i32, height: i32, color: i32) {
        let mut x2 = x + width - 1;
        let mut y2 = y + height - 1;

        if x >= self.width {
            return;
        }
        if y >= self.height {
            return;
        }
        if x2 < 0 {
            return;
        }
        if y2 < 0 {
            return;
        }
        if x < 0 {
            x = 0;
        }
        if y < 0 {
            y = 0;
        }
        if x2 >= self.width {
            x2 = self.width - 1;
        }
        if y2 >= self.height {
            y2 = self.height - 1;
        }

        y2 += 1;
        while y != y2 {
            self.hline(x, x2, y, color);
            y += 1;
        }
    }

    /// Fills a circle with the center at x,y and a radius using the given color.
    pub fn fill_circle(&mut self, x: i32, y: i32, radius: i32, color: i32) {
        let mut f = 1 - radius;
        let mut dd_f_x = 1;
        let mut dd_f_y = -2 * radius;
        let mut px = 0;
        let mut py = radius;

        self.hline(x, x, y + radius, color);
        self.hline(x, x, y - radius, color);
        self.hline(x - radius, x + radius, y, color);

        while px < py {
            if f >= 0 {
                py -= 1;
                dd_f_y += 2;
                f += dd_f_y;
            }
            px += 1;
            dd_f_x += 2;
            f += dd_f_x;
            self.hline(x - px, x + px, y + py, color);
            self.hline(x - px, x + px, y - py, color);
            self.hline(x - py, x + py, y + px, color);
            self.hline(x - py, x + py, y - px, color);
        }
    }

    /// @return The pixel color in RGBA8888 format, or 0 if out of bounds.
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> i32 {
        if self.in_(x, y) { self.pixels.get_int_at((x + y * self.width) * 4) } else { 0 }
    }

    /// @return The pixel color in RGBA8888 format, clamped to image bounds.
    pub fn get_clamp(&self, x: i32, y: i32) -> i32 {
        self.get_raw(x.min(self.width - 1).max(0), y.min(self.height - 1).max(0))
    }

    /// @return The pixel color in RGBA8888 format. No bounds checks are done!
    #[inline]
    pub fn get_raw(&self, x: i32, y: i32) -> i32 {
        self.pixels.get_int_at((x + y * self.width) * 4)
    }

    /// @return The pixel alpha as a byte, 0-255. No bounds checks are done!
    #[inline]
    pub fn get_a(&self, x: i32, y: i32) -> i32 {
        self.pixels.get_at((x + y * self.width) * 4 + 3) as i32 & 0xff
    }

    /// @return whether the alpha at a position is 0. No bounds checks are done.
    #[inline]
    pub fn empty(&self, x: i32, y: i32) -> bool {
        self.pixels.get_at((x + y * self.width) * 4 + 3) == 0
    }

    /// @return The width of the Pixmap in pixels.
    pub fn get_width(&self) -> i32 {
        self.width
    }

    /// @return The height of the Pixmap in pixels.
    pub fn get_height(&self) -> i32 {
        self.height
    }

    /// Releases all resources associated with this Pixmap.
    pub fn dispose(&mut self) {
        if self.handle.load(Ordering::Relaxed) <= 0 {
            return;
        }
        // free(handle): the storage is released once no other reference (share()) uses it
        self.pixels = ByteBuffer::allocate_direct(0);
        self.handle.store(0, Ordering::Relaxed);
    }

    pub fn is_disposed(&self) -> bool {
        self.handle.load(Ordering::Relaxed) == 0
    }

    /// `set(int x, int y, Color color)`
    pub fn set_color(&mut self, x: i32, y: i32, color: &Color) {
        self.set(x, y, color.rgba());
    }

    /// Sets a pixel at the given location with the given color (RGBA8888), if it is in bounds.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, color: i32) {
        if self.in_(x, y) {
            self.pixels.put_int_at((x + y * self.width) * 4, color);
        }
    }

    /// Sets a pixel at the given location with the given color (RGBA8888). No bounds checks are done!
    #[inline]
    pub fn set_raw(&mut self, x: i32, y: i32, color: i32) {
        self.pixels.put_int_at((x + y * self.width) * 4, color);
    }

    /// Returns the OpenGL ES format of this Pixmap (seventh parameter of `glTexImage2D`): `GL_RGBA`.
    pub fn get_gl_format(&self) -> i32 {
        Gl::rgba
    }

    /// Returns the OpenGL ES format of this Pixmap (third parameter of `glTexImage2D`): `GL_RGBA`.
    pub fn get_gl_internal_format(&self) -> i32 {
        Gl::rgba
    }

    /// Returns the OpenGL ES type of this Pixmap (eighth parameter of `glTexImage2D`): `GL_UNSIGNED_BYTE`.
    pub fn get_gl_type(&self) -> i32 {
        Gl::unsignedByte
    }

    /// @return the direct `ByteBuffer` holding the pixel data.
    pub fn get_pixels(&self) -> &ByteBuffer {
        if self.handle.load(Ordering::Relaxed) == 0 {
            panic!("ArcRuntimeException: Pixmap already disposed");
        }
        &self.pixels
    }

    pub(crate) fn hline(&mut self, mut x1: i32, mut x2: i32, y: i32, color: i32) {
        if y < 0 || y >= self.height {
            return;
        }

        if x1 > x2 {
            std::mem::swap(&mut x1, &mut x2);
        }

        if x1 >= self.width {
            return;
        }
        if x2 < 0 {
            return;
        }

        if x1 < 0 {
            x1 = 0;
        }
        if x2 >= self.width {
            x2 = self.width - 1;
        }
        x2 += 1;

        while x1 != x2 {
            self.set_raw(x1, y, color);
            x1 += 1;
        }
    }

    pub(crate) fn vline(&mut self, mut y1: i32, mut y2: i32, x: i32, color: i32) {
        if x < 0 || x >= self.width {
            return;
        }

        if y1 > y2 {
            std::mem::swap(&mut y1, &mut y2);
        }

        if y1 >= self.height {
            return;
        }
        if y2 < 0 {
            return;
        }

        if y1 < 0 {
            y1 = 0;
        }
        if y2 >= self.height {
            y2 = self.height - 1;
        }
        y2 += 1;

        while y1 != y2 {
            self.set_raw(x, y1, color);
            y1 += 1;
        }
    }

    /// @return the blended result of the input colors
    pub fn blend(src: i32, dst: i32) -> i32 {
        let src_a = src & 0xff;
        if src_a == 0 {
            return dst;
        }

        let mut dst_a = dst & 0xff;
        if dst_a == 0 {
            return src;
        }
        let src = src as u32;
        let dst = dst as u32;
        let mut dst_b = ((dst >> 8) & 0xff) as i32;
        let mut dst_g = ((dst >> 16) & 0xff) as i32;
        let mut dst_r = ((dst >> 24) & 0xff) as i32;

        dst_a -= (dst_a * src_a) / 255;
        let a = dst_a + src_a;
        dst_r = (dst_r * dst_a + ((src >> 24) & 0xff) as i32 * src_a) / a;
        dst_g = (dst_g * dst_a + ((src >> 16) & 0xff) as i32 * src_a) / a;
        dst_b = (dst_b * dst_a + ((src >> 8) & 0xff) as i32 * src_a) / a;
        (dst_r << 24) | (dst_g << 16) | (dst_b << 8) | a
    }

    /// `empty(int i)`: whether the alpha of an RGBA8888 color is 0.
    #[inline]
    pub fn empty_color(i: i32) -> bool {
        (i & 0x000000ff) == 0
    }

    fn load(encoded_data: &[u8], offset: i32, len: i32, file: Option<&str>) -> Self {
        //use native implementation (stb_image → png crate)
        let data = &encoded_data[offset as usize..(offset + len) as usize];
        match decode_rgba(data) {
            Ok((w, h, bytes)) => {
                let mut pixels = ByteBuffer::allocate_direct(bytes.len() as i32);
                pixels.as_mut_slice().copy_from_slice(&bytes);
                pixels.set_position(0);
                Pixmap { width: w, height: h, pixels, handle: Arc::new(AtomicI64::new(1)) }
            }
            Err(reason) => {
                // the Java fallback to PngReader only happens for stb's "Corrupt JPEG" error
                panic!(
                    "ArcRuntimeException: Error loading pixmap from image data: {reason}{}",
                    match file {
                        None => String::new(),
                        Some(f) => format!(" ({f})"),
                    }
                );
            }
        }
    }
}

/// Decodes PNG data to RGBA8888 like `stbi_load_from_memory(..., STBI_rgb_alpha)`.
fn decode_rgba(data: &[u8]) -> Result<(i32, i32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("image too large")?;
    let mut buf = vec![0u8; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (info.width as usize, info.height as usize);
    let src = &buf[..info.buffer_size()];
    let mut out = vec![0u8; w * h * 4];
    let stride = info.line_size;
    for y in 0..h {
        let row = &src[y * stride..];
        for x in 0..w {
            let o = (y * w + x) * 4;
            let px: [u8; 4] = match info.color_type {
                png::ColorType::Rgba => [row[x * 4], row[x * 4 + 1], row[x * 4 + 2], row[x * 4 + 3]],
                png::ColorType::Rgb => [row[x * 3], row[x * 3 + 1], row[x * 3 + 2], 255],
                png::ColorType::GrayscaleAlpha => [row[x * 2], row[x * 2], row[x * 2], row[x * 2 + 1]],
                png::ColorType::Grayscale => [row[x], row[x], row[x], 255],
                png::ColorType::Indexed => return Err("unexpanded palette".into()),
            };
            out[o..o + 4].copy_from_slice(&px);
        }
    }
    Ok((w as i32, h as i32, out))
}

/// `Pixmap.copyMem`: copies `len` bytes between the backing storages, ignoring positions and limits.
/// (Java 16+ supports direct byte buffer transfer without modifying state: `Java16Buffers`.)
pub(crate) fn copy_mem(src: &ByteBuffer, src_offset: i32, dst: &ByteBuffer, dst_offset: i32, len: i32) {
    crate::unsafe_buffers::java16_buffers::Java16Buffers::copy(src, src_offset, dst, dst_offset, len);
}

impl Disposable for Pixmap {
    fn dispose(&mut self) {
        Pixmap::dispose(self);
    }

    fn is_disposed(&self) -> bool {
        Pixmap::is_disposed(self)
    }
}
