// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/TextureRegion.java

//! Defines a rectangular area of a texture. The coordinate system used has its origin in the upper left corner with the x-axis
//! pointing to the right and the y axis pointing downwards.
//!
//! Port notes: `texture` is a shared `Rc<Texture>` (`None` = Java null). Java `Math.round(float)` is `Mathf::round`
//! semantics (`floor(x + 0.5)`), see `java_round`.
//! A region from a texture atlas (Java `TextureAtlas.AtlasRegion`, a subclass) carries its atlas data in `atlas`; see
//! `texture_atlas`.

use std::rc::Rc;

use crate::graphics::g2d::texture_atlas::AtlasRegion;
use crate::graphics::texture::Texture;

#[derive(Clone, Debug)]
pub struct TextureRegion {
    pub texture: Option<Rc<Texture>>,
    /// Read-only. Use setters to change.
    pub u: f32,
    pub v: f32,
    pub u2: f32,
    pub v2: f32,
    /// Read-only. Use setters to change.
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    /// `TextureAtlas.AtlasRegion` data (shared: its identity is the region's identity), `None` for plain regions.
    pub atlas: Option<Rc<AtlasRegion>>,
}

impl Default for TextureRegion {
    fn default() -> Self {
        TextureRegion { texture: None, u: 0.0, v: 0.0, u2: 0.0, v2: 0.0, width: 0, height: 0, scale: 1.0, atlas: None }
    }
}

/// Java `Math.round(float)`: `(int)floor(x + 0.5f)` with saturation.
#[inline]
fn java_round(x: f32) -> i32 {
    if x.is_nan() { 0 } else { (x + 0.5).floor() as i32 }
}

impl TextureRegion {
    /// Constructs a region with no texture and no coordinates defined.
    pub fn new() -> Self {
        Self::default()
    }

    /// Constructs a region the size of the specified texture.
    pub fn new_texture(texture: &Rc<Texture>) -> Self {
        let mut r = Self::new();
        r.texture = Some(texture.clone());
        r.set_xywh(0, 0, texture.width(), texture.height());
        r
    }

    /// `TextureRegion(Texture texture, int width, int height)`; negative sizes flip the sprite.
    pub fn new_texture_wh(texture: &Rc<Texture>, width: i32, height: i32) -> Self {
        Self::new_texture_xywh(texture, 0, 0, width, height)
    }

    /// `TextureRegion(Texture texture, int x, int y, int width, int height)`
    pub fn new_texture_xywh(texture: &Rc<Texture>, x: i32, y: i32, width: i32, height: i32) -> Self {
        let mut r = Self::new();
        r.texture = Some(texture.clone());
        r.set_xywh(x, y, width, height);
        r
    }

    /// `TextureRegion(Texture texture, float u, float v, float u2, float v2)`
    pub fn new_texture_uv(texture: &Rc<Texture>, u: f32, v: f32, u2: f32, v2: f32) -> Self {
        let mut r = Self::new();
        r.texture = Some(texture.clone());
        r.set_uv(u, v, u2, v2);
        r
    }

    /// `TextureRegion(TextureRegion region, int x, int y, int width, int height)`
    pub fn new_region_xywh(region: &TextureRegion, x: i32, y: i32, width: i32, height: i32) -> Self {
        let mut r = Self::new();
        r.set_region_xywh(region, x, y, width, height);
        r
    }

    /// Helper function to create tiles out of the given texture (see `split`).
    pub fn split_texture(texture: &Rc<Texture>, tile_width: i32, tile_height: i32) -> Option<Vec<Vec<TextureRegion>>> {
        Self::new_texture(texture).split(tile_width, tile_height)
    }

    fn tex(&self) -> &Texture {
        self.texture.as_deref().expect("NullPointerException: region has no texture")
    }

    fn tw(&self) -> i32 {
        self.tex().width()
    }

    fn th(&self) -> i32 {
        self.tex().height()
    }

    /// Sets the texture and sets the coordinates to the size of the specified texture.
    pub fn set_texture(&mut self, texture: &Rc<Texture>) {
        self.texture = Some(texture.clone());
        self.set_xywh(0, 0, texture.width(), texture.height());
    }

    /// `set(int x, int y, int width, int height)`; negative sizes flip the sprite.
    pub fn set_xywh(&mut self, x: i32, y: i32, width: i32, height: i32) -> &mut Self {
        let inv_tex_width = 1.0 / self.tw() as f32;
        let inv_tex_height = 1.0 / self.th() as f32;
        self.set_uv(x as f32 * inv_tex_width, y as f32 * inv_tex_height, (x + width) as f32 * inv_tex_width, (y + height) as f32 * inv_tex_height);
        self.width = width.abs();
        self.height = height.abs();
        self
    }

    /// `set(float u, float v, float u2, float v2)`
    pub fn set_uv(&mut self, mut u: f32, mut v: f32, mut u2: f32, mut v2: f32) {
        let (tex_width, tex_height) = (self.tw(), self.th());
        self.width = java_round((u2 - u).abs() * tex_width as f32);
        self.height = java_round((v2 - v).abs() * tex_height as f32);

        // For a 1x1 region, adjust UVs toward pixel center to avoid filtering artifacts on AMD GPUs when drawing very stretched.
        if self.width == 1 && self.height == 1 {
            let adjust_x = 0.25 / tex_width as f32;
            u += adjust_x;
            u2 -= adjust_x;
            let adjust_y = 0.25 / tex_height as f32;
            v += adjust_y;
            v2 -= adjust_y;
        }

        self.u = u;
        self.v = v;
        self.u2 = u2;
        self.v2 = v2;
    }

    /// Sets the texture and coordinates to the specified region. Java: `set(TextureRegion region)`
    pub fn set_region(&mut self, region: &TextureRegion) {
        self.texture = region.texture.clone();
        self.scale = region.scale;
        self.u = region.u;
        self.v = region.v;
        self.u2 = region.u2;
        self.v2 = region.v2;
        self.width = region.width;
        self.height = region.height;
    }

    /// Sets the texture to that of the specified region and sets the coordinates relative to the specified region.
    pub fn set_region_xywh(&mut self, region: &TextureRegion, x: i32, y: i32, width: i32, height: i32) {
        self.texture = region.texture.clone();
        self.scale = region.scale;
        self.set_xywh(region.get_x() + x, region.get_y() + y, width, height);
    }

    /// `set(Texture texture, int x, int y, int width, int height)`
    pub fn set_texture_xywh(&mut self, texture: &Rc<Texture>, x: i32, y: i32, width: i32, height: i32) {
        self.texture = Some(texture.clone());
        self.set_xywh(x, y, width, height);
    }

    pub fn set_u(&mut self, u: f32) {
        self.u = u;
        self.width = java_round((self.u2 - u).abs() * self.tw() as f32);
    }

    pub fn set_v(&mut self, v: f32) {
        self.v = v;
        self.height = java_round((self.v2 - v).abs() * self.th() as f32);
    }

    pub fn set_u2(&mut self, u2: f32) {
        self.u2 = u2;
        self.width = java_round((u2 - self.u).abs() * self.tw() as f32);
    }

    pub fn set_v2(&mut self, v2: f32) {
        self.v2 = v2;
        self.height = java_round((v2 - self.v).abs() * self.th() as f32);
    }

    pub fn get_x(&self) -> i32 {
        java_round(self.u * self.tw() as f32)
    }

    /// `setX(int x)`
    pub fn set_x(&mut self, x: i32) {
        self.set_u(x as f32 / self.tw() as f32);
    }

    /// `setX(float x)`
    pub fn set_x_f(&mut self, x: f32) {
        self.set_u(x / self.tw() as f32);
    }

    pub fn get_y(&self) -> i32 {
        java_round(self.v * self.th() as f32)
    }

    /// `setY(int y)`
    pub fn set_y(&mut self, y: i32) {
        self.set_v(y as f32 / self.th() as f32);
    }

    /// `setY(float y)`
    pub fn set_y_f(&mut self, y: f32) {
        self.set_v(y / self.th() as f32);
    }

    /// `setWidth(int width)`
    pub fn set_width(&mut self, width: i32) {
        self.set_width_f(width as f32);
    }

    /// `setHeight(int height)`
    pub fn set_height(&mut self, height: i32) {
        self.set_height_f(height as f32);
    }

    /// `setWidth(float width)`
    pub fn set_width_f(&mut self, width: f32) {
        if self.is_flip_x() {
            self.set_u(self.u2 + width / self.tw() as f32);
        } else {
            self.set_u2(self.u + width / self.tw() as f32);
        }
    }

    /// `setHeight(float height)`
    pub fn set_height_f(&mut self, height: f32) {
        if self.is_flip_y() {
            self.set_v(self.v2 + height / self.th() as f32);
        } else {
            self.set_v2(self.v + height / self.th() as f32);
        }
    }

    pub fn flip(&mut self, x: bool, y: bool) {
        if x {
            std::mem::swap(&mut self.u, &mut self.u2);
        }
        if y {
            std::mem::swap(&mut self.v, &mut self.v2);
        }
        // AtlasRegion.flip
        if let Some(a) = &self.atlas {
            a.flip(x, y);
        }
    }

    /// @return whether this region was found in `Core.atlas` (is not its error region).
    pub fn found(&self) -> bool {
        crate::core::Core::has_atlas() && crate::core::Core::atlas().is_found(self)
    }

    /// `scale * Draw.scl`
    pub fn scl(&self) -> f32 {
        self.scale * crate::graphics::g2d::draw::Draw::scl()
    }

    /// `asAtlas()`: the atlas data (Java: a cast, `ClassCastException` for a plain region).
    pub fn as_atlas(&self) -> &AtlasRegion {
        self.atlas.as_deref().unwrap_or_else(|| panic!("ClassCastException: arc.graphics.g2d.TextureRegion cannot be cast to arc.graphics.g2d.TextureAtlas$AtlasRegion"))
    }

    /// @return x/y aspect ratio
    pub fn ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn is_flip_x(&self) -> bool {
        self.u > self.u2
    }

    pub fn is_flip_y(&self) -> bool {
        self.v > self.v2
    }

    /// Offsets the region relative to the current region. Generally the region's size should be the entire size of the texture in
    /// the direction(s) it is scrolled.
    pub fn scroll(&mut self, x_amount: f32, y_amount: f32) {
        if x_amount != 0.0 {
            let width = (self.u2 - self.u) * self.tw() as f32;
            self.u = (self.u + x_amount) % 1.0;
            self.u2 = self.u + width / self.tw() as f32;
        }
        if y_amount != 0.0 {
            let height = (self.v2 - self.v) * self.th() as f32;
            self.v = (self.v + y_amount) % 1.0;
            self.v2 = self.v + height / self.th() as f32;
        }
    }

    /// Helper function to create tiles out of this TextureRegion starting from the top left corner going to the right and ending at
    /// the bottom right corner. Only complete tiles will be returned.
    /// @return a 2D array of TextureRegions indexed by [column][row] (Java `tiles[cx][cy]`); `None` without texture.
    pub fn split(&self, tile_width: i32, tile_height: i32) -> Option<Vec<Vec<TextureRegion>>> {
        let texture = self.texture.as_ref()?;
        let mut x;
        let mut y = self.get_y();
        let sw = self.width / tile_width;
        let sh = self.height / tile_height;

        let start_x = self.get_x();
        let mut tiles = vec![vec![TextureRegion::new(); sh.max(0) as usize]; sw.max(0) as usize];
        for cy in 0..sh {
            x = start_x;
            for cx in 0..sw {
                tiles[cx as usize][cy as usize] = TextureRegion::new_texture_xywh(texture, x, y, tile_width, tile_height);
                x += tile_width;
            }
            y += tile_height;
        }

        Some(tiles)
    }

    /// Java `toString()`
    pub fn to_string_java(&self) -> String {
        format!(
            "TextureRegion{{texture={}, width={}, height={}}}",
            self.texture.as_ref().map(|t| t.to_string_java()).unwrap_or_else(|| "null".into()),
            self.width,
            self.height
        )
    }
}
