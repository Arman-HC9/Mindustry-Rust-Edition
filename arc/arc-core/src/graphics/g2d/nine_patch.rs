// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/NinePatch.java

//! A 3x3 grid of texture regions. Any of the regions may be omitted. Padding may be set as a hint on how to inset content on top
//! of the ninepatch (by default the eight "edge" textures of the nine-patch define the padding). When drawn the eight "edge"
//! patches will not be scaled, only the interior patch will be scaled.
//!
//! **NOTE**: This class expects a "post-processed" nine-patch, and not a raw ".9.png" texture. That is, the textures given to
//! this class should *not* include the meta-data pixels from a ".9.png" that describe the layout of the ninepatch over the
//! interior of the graphic. That information should be passed into the constructor either implicitly as the size of the
//! individual patch textures, or via the `left, right, top, bottom` parameters to
//! `NinePatch(Texture, int, int, int, int)` or `NinePatch(TextureRegion, int, int, int, int)`.
//!
//! A correctly created `TextureAtlas` is one way to generate a post-processed nine-patch from a ".9.png" file.
//!
//! Port notes: the Java constructor overloads are `new_*` functions; `NinePatch(TextureRegion... patches)` takes
//! `[Option<TextureRegion>; 9]` (null = absent patch).

use std::rc::Rc;

use super::draw::Draw;
use super::texture_region::TextureRegion;
use crate::graphics::color::{clearFloatBits, whiteFloatBits, Color};
use crate::graphics::texture::{Texture, TextureFilter};
use crate::math::mathf::Mathf;

pub const TOP_LEFT: usize = 0;
pub const TOP_CENTER: usize = 1;
pub const TOP_RIGHT: usize = 2;
pub const MIDDLE_LEFT: usize = 3;
pub const MIDDLE_CENTER: usize = 4;
pub const MIDDLE_RIGHT: usize = 5;
pub const BOTTOM_LEFT: usize = 6;
// alphabetically first in javadoc
pub const BOTTOM_CENTER: usize = 7;
pub const BOTTOM_RIGHT: usize = 8;

#[derive(Clone)]
pub struct NinePatch {
    color: Color,
    texture: Option<Rc<Texture>>,
    bottom_left: i32,
    bottom_center: i32,
    bottom_right: i32,
    middle_left: i32,
    middle_center: i32,
    middle_right: i32,
    top_left: i32,
    top_center: i32,
    top_right: i32,
    left_width: f32,
    right_width: f32,
    middle_width: f32,
    middle_height: f32,
    top_height: f32,
    bottom_height: f32,
    vertices: Vec<f32>,
    idx: i32,
    pad_left: f32,
    pad_right: f32,
    pad_top: f32,
    pad_bottom: f32,
}

impl NinePatch {
    fn empty() -> Self {
        NinePatch {
            color: Color::white,
            texture: None,
            bottom_left: -1,
            bottom_center: -1,
            bottom_right: -1,
            middle_left: -1,
            middle_center: -1,
            middle_right: -1,
            top_left: -1,
            top_center: -1,
            top_right: -1,
            left_width: 0.0,
            right_width: 0.0,
            middle_width: 0.0,
            middle_height: 0.0,
            top_height: 0.0,
            bottom_height: 0.0,
            vertices: vec![0.0; 9 * 4 * 6],
            idx: 0,
            pad_left: -1.0,
            pad_right: -1.0,
            pad_top: -1.0,
            pad_bottom: -1.0,
        }
    }

    /// Create a ninepatch by cutting up the given texture into nine patches. The subsequent parameters define the 4 lines that
    /// will cut the texture region into 9 pieces.
    /// @param left Pixels from left edge.
    /// @param right Pixels from right edge.
    /// @param top Pixels from top edge.
    /// @param bottom Pixels from bottom edge.
    pub fn new_texture_splits(texture: &Rc<Texture>, left: i32, right: i32, top: i32, bottom: i32) -> Self {
        Self::new_splits(&TextureRegion::new_texture(texture), left, right, top, bottom)
    }

    /// Create a ninepatch by cutting up the given texture region into nine patches. The subsequent parameters define the 4 lines
    /// that will cut the texture region into 9 pieces.
    /// @param left Pixels from left edge.
    /// @param right Pixels from right edge.
    /// @param top Pixels from top edge.
    /// @param bottom Pixels from bottom edge.
    pub fn new_splits(region: &TextureRegion, left: i32, right: i32, top: i32, bottom: i32) -> Self {
        let middle_width = region.width - left - right;
        let middle_height = region.height - top - bottom;

        let sub = |x, y, w, h| Some(TextureRegion::new_region_xywh(region, x, y, w, h));
        let mut patches: [Option<TextureRegion>; 9] = Default::default();
        if top > 0 {
            if left > 0 {
                patches[TOP_LEFT] = sub(0, 0, left, top);
            }
            if middle_width > 0 {
                patches[TOP_CENTER] = sub(left, 0, middle_width, top);
            }
            if right > 0 {
                patches[TOP_RIGHT] = sub(left + middle_width, 0, right, top);
            }
        }
        if middle_height > 0 {
            if left > 0 {
                patches[MIDDLE_LEFT] = sub(0, top, left, middle_height);
            }
            if middle_width > 0 {
                patches[MIDDLE_CENTER] = sub(left, top, middle_width, middle_height);
            }
            if right > 0 {
                patches[MIDDLE_RIGHT] = sub(left + middle_width, top, right, middle_height);
            }
        }
        if bottom > 0 {
            if left > 0 {
                patches[BOTTOM_LEFT] = sub(0, top + middle_height, left, bottom);
            }
            if middle_width > 0 {
                patches[BOTTOM_CENTER] = sub(left, top + middle_height, middle_width, bottom);
            }
            if right > 0 {
                patches[BOTTOM_RIGHT] = sub(left + middle_width, top + middle_height, right, bottom);
            }
        }

        // If split only vertical, move splits from right to center.
        if left == 0 && middle_width == 0 {
            patches[TOP_CENTER] = patches[TOP_RIGHT].take();
            patches[MIDDLE_CENTER] = patches[MIDDLE_RIGHT].take();
            patches[BOTTOM_CENTER] = patches[BOTTOM_RIGHT].take();
        }
        // If split only horizontal, move splits from bottom to center.
        if top == 0 && middle_height == 0 {
            patches[MIDDLE_LEFT] = patches[BOTTOM_LEFT].take();
            patches[MIDDLE_CENTER] = patches[BOTTOM_CENTER].take();
            patches[MIDDLE_RIGHT] = patches[BOTTOM_RIGHT].take();
        }

        let mut n = Self::empty();
        n.load(&patches);
        n
    }

    /// Construct a degenerate "nine" patch with only a center component.
    pub fn new_texture_color(texture: &Rc<Texture>, color: &Color) -> Self {
        let mut n = Self::new_texture(texture);
        n.set_color(color);
        n
    }

    /// Construct a degenerate "nine" patch with only a center component.
    pub fn new_texture(texture: &Rc<Texture>) -> Self {
        Self::new_region(&TextureRegion::new_texture(texture))
    }

    /// Construct a degenerate "nine" patch with only a center component.
    pub fn new_region_color(region: &TextureRegion, color: &Color) -> Self {
        let mut n = Self::new_region(region);
        n.set_color(color);
        n
    }

    /// Construct a degenerate "nine" patch with only a center component.
    pub fn new_region(region: &TextureRegion) -> Self {
        let mut patches: [Option<TextureRegion>; 9] = Default::default();
        patches[MIDDLE_CENTER] = Some(region.clone());
        let mut n = Self::empty();
        n.load(&patches);
        n
    }

    /// Construct a nine patch from the given nine texture regions. The provided patches must be consistently sized (e.g., any
    /// left edge textures must have the same width, etc). Patches may be `null`. Patch indices are specified via the public
    /// members `TOP_LEFT`, `TOP_CENTER`, etc.
    pub fn new_patches(patches: &[Option<TextureRegion>]) -> Self {
        if patches.len() != 9 {
            panic!("IllegalArgumentException: NinePatch needs nine TextureRegions");
        }

        let mut n = Self::empty();
        n.load(patches);

        let w = |i: usize| patches[i].as_ref().map(|p| p.width as f32);
        let h = |i: usize| patches[i].as_ref().map(|p| p.height as f32);
        let differs = |v: Option<f32>, expected: f32| v.is_some_and(|v| v != expected);

        let left_width = n.get_left_width();
        if differs(w(TOP_LEFT), left_width) || differs(w(MIDDLE_LEFT), left_width) || differs(w(BOTTOM_LEFT), left_width) {
            panic!("ArcRuntimeException: Left side patches must have the same width");
        }

        let right_width = n.get_right_width();
        if differs(w(TOP_RIGHT), right_width) || differs(w(MIDDLE_RIGHT), right_width) || differs(w(BOTTOM_RIGHT), right_width) {
            panic!("ArcRuntimeException: Right side patches must have the same width");
        }

        let bottom_height = n.get_bottom_height();
        if differs(h(BOTTOM_LEFT), bottom_height) || differs(h(BOTTOM_CENTER), bottom_height) || differs(h(BOTTOM_RIGHT), bottom_height) {
            panic!("ArcRuntimeException: Bottom side patches must have the same height");
        }

        let top_height = n.get_top_height();
        if differs(h(TOP_LEFT), top_height) || differs(h(TOP_CENTER), top_height) || differs(h(TOP_RIGHT), top_height) {
            panic!("ArcRuntimeException: Top side patches must have the same height");
        }
        n
    }

    /// `NinePatch(NinePatch ninePatch)`
    pub fn copy(nine_patch: &NinePatch) -> Self {
        nine_patch.clone()
    }

    /// `NinePatch(NinePatch ninePatch, Color color)`
    pub fn copy_color(nine_patch: &NinePatch, color: &Color) -> Self {
        let mut n = nine_patch.clone();
        n.color = *color;
        n
    }

    fn load(&mut self, patches: &[Option<TextureRegion>]) {
        let color = whiteFloatBits(); // placeholder color, overwritten at draw time

        if let Some(p) = &patches[BOTTOM_LEFT] {
            self.bottom_left = self.add(p, color, false, false);
            self.left_width = p.width as f32;
            self.bottom_height = p.height as f32;
        }
        if let Some(p) = &patches[BOTTOM_CENTER] {
            self.bottom_center = self.add(p, color, true, false);
            self.middle_width = self.middle_width.max(p.width as f32);
            self.bottom_height = self.bottom_height.max(p.height as f32);
        }
        if let Some(p) = &patches[BOTTOM_RIGHT] {
            self.bottom_right = self.add(p, color, false, false);
            self.right_width = self.right_width.max(p.width as f32);
            self.bottom_height = self.bottom_height.max(p.height as f32);
        }
        if let Some(p) = &patches[MIDDLE_LEFT] {
            self.middle_left = self.add(p, color, false, true);
            self.left_width = self.left_width.max(p.width as f32);
            self.middle_height = self.middle_height.max(p.height as f32);
        }
        if let Some(p) = &patches[MIDDLE_CENTER] {
            self.middle_center = self.add(p, color, true, true);
            self.middle_width = self.middle_width.max(p.width as f32);
            self.middle_height = self.middle_height.max(p.height as f32);
        }
        if let Some(p) = &patches[MIDDLE_RIGHT] {
            self.middle_right = self.add(p, color, false, true);
            self.right_width = self.right_width.max(p.width as f32);
            self.middle_height = self.middle_height.max(p.height as f32);
        }
        if let Some(p) = &patches[TOP_LEFT] {
            self.top_left = self.add(p, color, false, false);
            self.left_width = self.left_width.max(p.width as f32);
            self.top_height = self.top_height.max(p.height as f32);
        }
        if let Some(p) = &patches[TOP_CENTER] {
            self.top_center = self.add(p, color, true, false);
            self.middle_width = self.middle_width.max(p.width as f32);
            self.top_height = self.top_height.max(p.height as f32);
        }
        if let Some(p) = &patches[TOP_RIGHT] {
            self.top_right = self.add(p, color, false, false);
            self.right_width = self.right_width.max(p.width as f32);
            self.top_height = self.top_height.max(p.height as f32);
        }
        if (self.idx as usize) < self.vertices.len() {
            self.vertices.truncate(self.idx as usize);
        }
    }

    fn add(&mut self, region: &TextureRegion, color: f32, is_stretch_w: bool, is_stretch_h: bool) -> i32 {
        let region_texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        match &self.texture {
            None => self.texture = Some(region_texture),
            Some(t) => {
                if !Rc::ptr_eq(t, &region_texture) {
                    panic!("IllegalArgumentException: All regions must be from the same texture.");
                }
            }
        }
        let texture = self.texture.as_ref().unwrap();

        let mut u = region.u;
        let mut v = region.v2;
        let mut u2 = region.u2;
        let mut v2 = region.v;

        // Add half pixel offsets on stretchable dimensions to avoid color bleeding when GL_LINEAR
        // filtering is used for the texture. This nudges the texture coordinate to the center
        // of the texel where the neighboring pixel has 0% contribution in Linear blending mode.
        if texture.get_mag_filter() == TextureFilter::linear || texture.get_min_filter() == TextureFilter::linear {
            if is_stretch_w {
                let half_texel_width = 0.5 / texture.width() as f32;
                u += half_texel_width;
                u2 -= half_texel_width;
            }
            if is_stretch_h {
                let half_texel_height = 0.5 / texture.height() as f32;
                v -= half_texel_height;
                v2 += half_texel_height;
            }
        }

        let mix_color = clearFloatBits();
        let i = self.idx as usize;
        let vertices = &mut self.vertices;
        vertices[i + 2] = color;
        vertices[i + 3] = u;
        vertices[i + 4] = v;
        vertices[i + 5] = mix_color;

        vertices[i + 8] = color;
        vertices[i + 9] = u;
        vertices[i + 10] = v2;
        vertices[i + 11] = mix_color;

        vertices[i + 14] = color;
        vertices[i + 15] = u2;
        vertices[i + 16] = v2;
        vertices[i + 17] = mix_color;

        vertices[i + 20] = color;
        vertices[i + 21] = u2;
        vertices[i + 22] = v;
        vertices[i + 23] = mix_color;
        self.idx += 24;

        self.idx - 24
    }

    /// Set the coordinates and color of a ninth of the patch.
    fn set(&mut self, idx: i32, x: f32, y: f32, width: f32, height: f32, color: f32) {
        let fx2 = x + width;
        let fy2 = y + height;
        let mix_color = clearFloatBits();
        let i = idx as usize;
        let vertices = &mut self.vertices;
        vertices[i] = x;
        vertices[i + 1] = y;
        vertices[i + 2] = color;
        vertices[i + 5] = mix_color;

        vertices[i + 6] = x;
        vertices[i + 7] = fy2;
        vertices[i + 8] = color;
        vertices[i + 11] = mix_color;

        vertices[i + 12] = fx2;
        vertices[i + 13] = fy2;
        vertices[i + 14] = color;
        vertices[i + 17] = mix_color;

        vertices[i + 18] = fx2;
        vertices[i + 19] = y;
        vertices[i + 20] = color;
        vertices[i + 23] = mix_color;
    }

    fn prepare_vertices(&mut self, x: f32, y: f32, width: f32, height: f32) {
        let center_column_x = x + self.left_width;
        let right_column_x = x + width - self.right_width;
        let middle_row_y = y + self.bottom_height;
        let top_row_y = y + height - self.top_height;
        let mut tmp_draw_color = self.color;
        let c = tmp_draw_color.mul(&Draw::get_color()).to_float_bits();

        if self.bottom_left != -1 {
            self.set(self.bottom_left, x, y, center_column_x - x, middle_row_y - y, c);
        }
        if self.bottom_center != -1 {
            self.set(self.bottom_center, center_column_x, y, right_column_x - center_column_x, middle_row_y - y, c);
        }
        if self.bottom_right != -1 {
            self.set(self.bottom_right, right_column_x, y, x + width - right_column_x, middle_row_y - y, c);
        }
        if self.middle_left != -1 {
            self.set(self.middle_left, x, middle_row_y, center_column_x - x, top_row_y - middle_row_y, c);
        }
        if self.middle_center != -1 {
            self.set(self.middle_center, center_column_x, middle_row_y, right_column_x - center_column_x, top_row_y - middle_row_y, c);
        }
        if self.middle_right != -1 {
            self.set(self.middle_right, right_column_x, middle_row_y, x + width - right_column_x, top_row_y - middle_row_y, c);
        }
        if self.top_left != -1 {
            self.set(self.top_left, x, top_row_y, center_column_x - x, y + height - top_row_y, c);
        }
        if self.top_center != -1 {
            self.set(self.top_center, center_column_x, top_row_y, right_column_x - center_column_x, y + height - top_row_y, c);
        }
        if self.top_right != -1 {
            self.set(self.top_right, right_column_x, top_row_y, x + width - right_column_x, y + height - top_row_y, c);
        }
    }

    fn vert(&self, n: i32) {
        if let Some(t) = &self.texture {
            Draw::vert(t, &self.vertices, 0, n);
        }
    }

    /// `draw(float x, float y, float width, float height)`
    pub fn draw(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.prepare_vertices(x, y, width, height);
        self.vert(self.idx);
    }

    /// `draw(float x, float y, float originX, float originY, float width, float height, float scaleX, float scaleY, float rotation)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_transformed(&mut self, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, scale_x: f32, scale_y: f32, rotation: f32) {
        self.prepare_vertices(x, y, width, height);
        let world_origin_x = x + origin_x;
        let world_origin_y = y + origin_y;
        let n = self.idx as usize;
        let vertices = &mut self.vertices;
        if rotation != 0.0 {
            let mut i = 0;
            while i < n {
                let vx = (vertices[i] - world_origin_x) * scale_x;
                let vy = (vertices[i + 1] - world_origin_y) * scale_y;
                let cos = Mathf::cos_deg(rotation);
                let sin = Mathf::sin_deg(rotation);
                vertices[i] = cos * vx - sin * vy + world_origin_x;
                vertices[i + 1] = sin * vx + cos * vy + world_origin_y;
                i += 6;
            }
        } else if scale_x != 1.0 || scale_y != 1.0 {
            let mut i = 0;
            while i < n {
                vertices[i] = (vertices[i] - world_origin_x) * scale_x + world_origin_x;
                vertices[i + 1] = (vertices[i + 1] - world_origin_y) * scale_y + world_origin_y;
                i += 6;
            }
        }
        self.vert(n as i32);
    }

    /// Copy given color. The color will be blended with the batch color, then combined with the texture colors at
    /// draw time. Default is white.
    pub fn get_color(&mut self) -> &mut Color {
        &mut self.color
    }

    /// Copy given color. The color will be blended with the batch color, then combined with the texture colors at
    /// draw time. Default is white.
    pub fn set_color(&mut self, color: &Color) {
        self.color = *color;
    }

    pub fn get_left_width(&self) -> f32 {
        self.left_width
    }

    /// Set the draw-time width of the three left edge patches
    pub fn set_left_width(&mut self, left_width: f32) {
        self.left_width = left_width;
    }

    pub fn get_right_width(&self) -> f32 {
        self.right_width
    }

    /// Set the draw-time width of the three right edge patches
    pub fn set_right_width(&mut self, right_width: f32) {
        self.right_width = right_width;
    }

    pub fn get_top_height(&self) -> f32 {
        self.top_height
    }

    /// Set the draw-time height of the three top edge patches
    pub fn set_top_height(&mut self, top_height: f32) {
        self.top_height = top_height;
    }

    pub fn get_bottom_height(&self) -> f32 {
        self.bottom_height
    }

    /// Set the draw-time height of the three bottom edge patches
    pub fn set_bottom_height(&mut self, bottom_height: f32) {
        self.bottom_height = bottom_height;
    }

    pub fn get_middle_width(&self) -> f32 {
        self.middle_width
    }

    /// Set the width of the middle column of the patch. At render time, this is implicitly the requested render-width of the
    /// entire nine patch, minus the left and right width. This value is only used for computing the `default total width`.
    pub fn set_middle_width(&mut self, middle_width: f32) {
        self.middle_width = middle_width;
    }

    pub fn get_middle_height(&self) -> f32 {
        self.middle_height
    }

    /// Set the height of the middle row of the patch. At render time, this is implicitly the requested render-height of the
    /// entire nine patch, minus the top and bottom height. This value is only used for computing the
    /// `default total height`.
    pub fn set_middle_height(&mut self, middle_height: f32) {
        self.middle_height = middle_height;
    }

    pub fn get_total_width(&self) -> f32 {
        self.left_width + self.middle_width + self.right_width
    }

    pub fn get_total_height(&self) -> f32 {
        self.top_height + self.middle_height + self.bottom_height
    }

    /// Set the padding for content inside this ninepatch. By default the padding is set to match the exterior of the ninepatch, so
    /// the content should fit exactly within the middle patch.
    pub fn set_padding(&mut self, left: f32, right: f32, top: f32, bottom: f32) {
        self.pad_left = left;
        self.pad_right = right;
        self.pad_top = top;
        self.pad_bottom = bottom;
    }

    /// Returns the left padding if set, else returns `getLeftWidth()`.
    pub fn get_pad_left(&self) -> f32 {
        if self.pad_left == -1.0 { self.get_left_width() } else { self.pad_left }
    }

    /// See `setPadding(float, float, float, float)`
    pub fn set_pad_left(&mut self, left: f32) {
        self.pad_left = left;
    }

    /// Returns the right padding if set, else returns `getRightWidth()`.
    pub fn get_pad_right(&self) -> f32 {
        if self.pad_right == -1.0 { self.get_right_width() } else { self.pad_right }
    }

    /// See `setPadding(float, float, float, float)`
    pub fn set_pad_right(&mut self, right: f32) {
        self.pad_right = right;
    }

    /// Returns the top padding if set, else returns `getTopHeight()`.
    pub fn get_pad_top(&self) -> f32 {
        if self.pad_top == -1.0 { self.get_top_height() } else { self.pad_top }
    }

    /// See `setPadding(float, float, float, float)`
    pub fn set_pad_top(&mut self, top: f32) {
        self.pad_top = top;
    }

    /// Returns the bottom padding if set, else returns `getBottomHeight()`.
    pub fn get_pad_bottom(&self) -> f32 {
        if self.pad_bottom == -1.0 { self.get_bottom_height() } else { self.pad_bottom }
    }

    /// See `setPadding(float, float, float, float)`
    pub fn set_pad_bottom(&mut self, bottom: f32) {
        self.pad_bottom = bottom;
    }

    /// Multiplies the top/left/bottom/right sizes and padding by the specified amount.
    pub fn scale(&mut self, scale_x: f32, scale_y: f32) {
        self.left_width *= scale_x;
        self.right_width *= scale_x;
        self.top_height *= scale_y;
        self.bottom_height *= scale_y;
        self.middle_width *= scale_x;
        self.middle_height *= scale_y;
        if self.pad_left != -1.0 {
            self.pad_left *= scale_x;
        }
        if self.pad_right != -1.0 {
            self.pad_right *= scale_x;
        }
        if self.pad_top != -1.0 {
            self.pad_top *= scale_y;
        }
        if self.pad_bottom != -1.0 {
            self.pad_bottom *= scale_y;
        }
    }

    pub fn get_texture(&self) -> Option<&Rc<Texture>> {
        self.texture.as_ref()
    }
}
