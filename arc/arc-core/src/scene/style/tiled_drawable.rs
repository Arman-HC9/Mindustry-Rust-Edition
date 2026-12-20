// port of: Arc-160.8/arc-core/src/arc/scene/style/TiledDrawable.java

//! Draws a `TextureRegion` repeatedly to fill the area, instead of stretching it.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::base_drawable::BaseDrawable;
use super::drawable::Drawable;
use super::texture_region_drawable::TextureRegionDrawable;
use super::transform_drawable::TransformDrawable;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::util::tmp::Tmp;

pub struct TiledDrawable {
    /// the `TextureRegionDrawable` part (its `tile_size` holds `tileWidth/tileHeight`)
    pub base: TextureRegionDrawable,
    color: RefCell<Color>,
}

impl Default for TiledDrawable {
    fn default() -> Self {
        Self::new()
    }
}

impl TiledDrawable {
    fn tile_cells() -> Option<(Cell<f32>, Cell<f32>)> {
        Some((Cell::new(0.0), Cell::new(0.0)))
    }

    pub fn new() -> Self {
        TiledDrawable { base: TextureRegionDrawable { tile_size: Self::tile_cells(), ..TextureRegionDrawable::new() }, color: RefCell::new(Color::rgbaf(1.0, 1.0, 1.0, 1.0)) }
    }

    /// `TiledDrawable(TextureRegion region)`
    pub fn new_region(region: &TextureRegion) -> Self {
        let d = Self::new();
        d.set_region(region);
        d
    }

    /// `TiledDrawable(TextureRegionDrawable drawable)`
    pub fn copy(drawable: &dyn Drawable) -> Self {
        TiledDrawable { base: TextureRegionDrawable::copy_from(drawable, Self::tile_cells()), color: RefCell::new(Color::rgbaf(1.0, 1.0, 1.0, 1.0)) }
    }

    pub fn set_region(&self, region: &TextureRegion) {
        self.base.set_region(region);
    }

    pub fn get_region(&self) -> Option<TextureRegion> {
        self.base.get_region()
    }

    pub fn set_tile_size(&self, w: f32, h: f32) {
        let (tw, th) = self.base.tile_size.as_ref().unwrap();
        tw.set(w);
        th.set(h);
    }

    pub fn get_color(&self) -> std::cell::RefMut<'_, Color> {
        self.color.borrow_mut()
    }

    pub fn tint(&self, tint: &Color) -> Rc<TiledDrawable> {
        let drawable = TiledDrawable::copy(self);
        drawable.color.borrow_mut().set_color(tint);
        drawable.set_left_width(self.get_left_width());
        drawable.set_right_width(self.get_right_width());
        drawable.set_top_height(self.get_top_height());
        drawable.set_bottom_height(self.get_bottom_height());
        Rc::new(drawable)
    }
}

impl Drawable for TiledDrawable {
    fn base(&self) -> &BaseDrawable {
        &self.base.base
    }

    fn image_size(&self) -> f32 {
        self.base.image_size()
    }

    fn draw(&self, mut x: f32, mut y: f32, width: f32, height: f32) {
        let region = self.base.region();
        let (tw, th) = self.base.tile_size.as_ref().unwrap();
        let (region_width, region_height) = (tw.get(), th.get());
        let full_x = (width / region_width) as i32;
        let full_y = (height / region_height) as i32;
        let remaining_x = width - region_width * full_x as f32;
        let remaining_y = height - region_height * full_y as f32;
        let (start_x, start_y) = (x, y);
        Draw::color_c(&self.color.borrow());
        for _ in 0..full_x {
            y = start_y;
            for _ in 0..full_y {
                Draw::rect_wh(&region, x, y, region_width, region_height);
                y += region_height;
            }
            x += region_width;
        }
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        let u = region.u;
        let v2 = region.v2;
        let draw_tmp = |u: f32, v2: f32, u2: f32, v: f32, x: f32, y: f32| {
            let tr = Tmp::tr1();
            tr.set_texture(&texture);
            tr.set_uv(u, v2, u2, v);
            let tr = tr.clone();
            Draw::rect_wh(&tr, x + remaining_x / 2.0, y + remaining_y / 2.0, remaining_x, remaining_y);
        };
        if remaining_x > 0.0 {
            // Right edge.
            let u2 = u + remaining_x / texture.width() as f32;
            let mut v = region.v;
            y = start_y;
            for _ in 0..full_y {
                draw_tmp(u, v2, u2, v, x, y);
                y += region_height;
            }
            // Upper right corner.
            if remaining_y > 0.0 {
                v = v2 - remaining_y / texture.height() as f32;
                draw_tmp(u, v2, u2, v, x, y);
            }
        }
        if remaining_y > 0.0 {
            // Top edge.
            let u2 = region.u2;
            let v = v2 - remaining_y / texture.height() as f32;
            x = start_x;
            for _ in 0..full_x {
                draw_tmp(u, v2, u2, v, x, y);
                x += region_width;
            }
        }
    }

    fn draw_transformed(&self, _x: f32, _y: f32, _origin_x: f32, _origin_y: f32, _width: f32, _height: f32, _scale_x: f32, _scale_y: f32, _rotation: f32) {
        panic!("UnsupportedOperationException");
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.style.TiledDrawable"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_texture_region_drawable(&self) -> Option<&TextureRegionDrawable> {
        Some(&self.base)
    }

    fn as_transform(&self) -> Option<&dyn TransformDrawable> {
        Some(self)
    }
}

impl TransformDrawable for TiledDrawable {}
