// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/PixmapRegion.java

//! Defines a region of a pixmap, like a TextureRegion.
//!
//! Port notes: `pixmap` is a shared reference (`Pixmap::share()`): it sees the same pixels as the original.

use crate::graphics::color::Color;
use crate::graphics::pixmap::Pixmap;
use crate::graphics::pixmaps::Pixmaps;

#[derive(Debug)]
pub struct PixmapRegion {
    pub pixmap: Pixmap,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Clone for PixmapRegion {
    fn clone(&self) -> Self {
        PixmapRegion { pixmap: self.pixmap.share(), x: self.x, y: self.y, width: self.width, height: self.height }
    }
}

impl PixmapRegion {
    /// `PixmapRegion(Pixmap pixmap, int x, int y, int width, int height)`
    pub fn new_area(pixmap: &Pixmap, x: i32, y: i32, width: i32, height: i32) -> Self {
        PixmapRegion { pixmap: pixmap.share(), x, y, width, height }
    }

    /// `PixmapRegion(Pixmap pixmap)`
    pub fn new(pixmap: &Pixmap) -> Self {
        Self::new_area(pixmap, 0, 0, pixmap.width, pixmap.height)
    }

    /// @return the RGBA value at a region position.
    pub fn get(&self, x: i32, y: i32) -> i32 {
        self.pixmap.get(self.x + x, self.y + y)
    }

    /// @return the RGBA value at a region position without bounds checks.
    pub fn get_raw(&self, x: i32, y: i32) -> i32 {
        self.pixmap.get_raw(self.x + x, self.y + y)
    }

    /// @return the alpha value at a region position, 0 - 255.
    pub fn get_a(&self, x: i32, y: i32) -> i32 {
        self.pixmap.get_a(self.x + x, self.y + y)
    }

    /// `get(int x, int y, Color color)`
    pub fn get_color(&self, x: i32, y: i32, color: &mut Color) -> i32 {
        let c = self.get(x, y);
        color.set_int(c);
        c
    }

    /// `set(Pixmap pixmap)`
    pub fn set(&mut self, pixmap: &Pixmap) -> &mut Self {
        self.set_area(pixmap, 0, 0, pixmap.width, pixmap.height)
    }

    /// `set(Pixmap pixmap, int x, int y, int width, int height)`
    pub fn set_area(&mut self, pixmap: &Pixmap, x: i32, y: i32, width: i32, height: i32) -> &mut Self {
        self.pixmap = pixmap.share();
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self
    }

    /// Allocates a new pixmap based on this region data.
    pub fn crop(&self) -> Pixmap {
        Pixmaps::crop(&self.pixmap, self.x, self.y, self.width, self.height)
    }

    /// Allocates a new pixmap with specific offsets.
    pub fn crop_area(&self, x: i32, y: i32, width: i32, height: i32) -> Pixmap {
        Pixmaps::crop(&self.pixmap, self.x + x, self.y + y, width, height)
    }
}
