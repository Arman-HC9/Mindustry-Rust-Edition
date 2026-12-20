// port of: Arc-160.8/arc-core/src/arc/scene/style/TextureRegionDrawable.java

//! Drawable for a `TextureRegion`.
//! @author Nathan Sweet
//!
//! Port notes: `setRegion` is overridden by `TiledDrawable` (which also resets its tile size); that override lives here as
//! the `tile_size` state, present only in the `TextureRegionDrawable` of a `TiledDrawable`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::base_drawable::BaseDrawable;
use super::drawable::{Drawable, DrawableRef};
use super::transform_drawable::TransformDrawable;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::scene::ui::layout::scl::Scl;
use crate::util::tmp::Tmp;

pub struct TextureRegionDrawable {
    pub(crate) base: BaseDrawable,
    pub(crate) region: RefCell<Option<TextureRegion>>,
    pub(crate) tint: RefCell<Color>,
    pub(crate) scale: Cell<f32>,
    /// `TiledDrawable.tileWidth/tileHeight` (the `setRegion` override)
    pub(crate) tile_size: Option<(Cell<f32>, Cell<f32>)>,
}

impl Default for TextureRegionDrawable {
    fn default() -> Self {
        Self::new()
    }
}

impl TextureRegionDrawable {
    /// Creates an uninitialized TextureRegionDrawable. The texture region must be set before use.
    pub fn new() -> Self {
        TextureRegionDrawable {
            base: BaseDrawable::new(),
            region: RefCell::new(None),
            tint: RefCell::new(Color::rgbf(1.0, 1.0, 1.0)),
            scale: Cell::new(1.0),
            tile_size: None,
        }
    }

    /// `TextureRegionDrawable(TextureRegion region)`
    pub fn new_region(region: &TextureRegion) -> Self {
        let d = Self::new();
        d.set_region(region);
        d
    }

    /// `TextureRegionDrawable(TextureRegion region, float scale)`
    pub fn new_region_scale(region: &TextureRegion, scale: f32) -> Self {
        let d = Self::new();
        d.scale.set(scale);
        d.set_region(region);
        d
    }

    /// `TextureRegionDrawable(TextureRegionDrawable drawable)`
    pub fn copy(drawable: &TextureRegionDrawable) -> Self {
        Self::copy_from(drawable, None)
    }

    /// The copy constructor, with the `setRegion` override of a `TiledDrawable` when `tile_size` is given.
    pub(crate) fn copy_from(drawable: &dyn Drawable, tile_size: Option<(Cell<f32>, Cell<f32>)>) -> Self {
        let d = TextureRegionDrawable { base: BaseDrawable::copy(drawable), tile_size, ..Self::new() };
        let region = drawable.as_texture_region_drawable().expect("TextureRegionDrawable").region.borrow().clone();
        d.set_region_opt(region.as_ref());
        d
    }

    /// `set(TextureRegion region)`
    pub fn set(&self, region: &TextureRegion) -> &Self {
        self.set_region(region);
        self
    }

    pub fn get_region(&self) -> Option<TextureRegion> {
        self.region.borrow().clone()
    }

    /// Like `getRegion()`, for an initialized drawable.
    pub fn region(&self) -> TextureRegion {
        self.get_region().unwrap_or_else(|| panic!("NullPointerException: region is null"))
    }

    pub fn set_region(&self, region: &TextureRegion) {
        self.set_region_opt(Some(region));
    }

    fn set_region_opt(&self, region: Option<&TextureRegion>) {
        let region = region.unwrap_or_else(|| panic!("NullPointerException: region is null"));
        *self.region.borrow_mut() = Some(region.clone());
        self.set_min_width(Scl::scl(self.scale.get() * region.width as f32));
        self.set_min_height(Scl::scl(self.scale.get() * region.height as f32));
        if let Some((w, h)) = &self.tile_size {
            w.set(region.width as f32);
            h.set(region.height as f32);
        }
    }

    /// Creates a new drawable that renders the same as this drawable tinted the specified color.
    /// (Java: `tint(float r, float g, float b, float a)`)
    pub fn tint_rgba(&self, r: f32, g: f32, b: f32, a: f32) -> DrawableRef {
        let c = *Tmp::c1().set(r, g, b, a);
        self.tint(&c)
    }

    /// Creates a new drawable that renders the same as this drawable tinted the specified color.
    pub fn tint(&self, tint: &Color) -> DrawableRef {
        let drawable = TextureRegionDrawable::new_region(&self.region());
        drawable.tint.borrow_mut().set_color(tint);
        Rc::new(drawable)
    }

    fn tinted_color(&self) -> f32 {
        let tint = *self.tint.borrow();
        Tmp::c1().set_color(&tint).mul(&Draw::get_color()).to_float_bits()
    }
}

impl Drawable for TextureRegionDrawable {
    fn base(&self) -> &BaseDrawable {
        &self.base
    }

    fn image_size(&self) -> f32 {
        self.region().width as f32
    }

    fn draw(&self, x: f32, y: f32, width: f32, height: f32) {
        Draw::color_packed(self.tinted_color());
        Draw::rect_wh(&self.region(), x + width / 2.0, y + height / 2.0, width, height);
    }

    fn draw_transformed(&self, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, scale_x: f32, scale_y: f32, rotation: f32) {
        Draw::color_packed(self.tinted_color());
        Draw::rect_origin(&self.region(), x + width / 2.0, y + height / 2.0, width * scale_x, height * scale_y, origin_x, origin_y, rotation);
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.style.TextureRegionDrawable"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_texture_region_drawable(&self) -> Option<&TextureRegionDrawable> {
        Some(self)
    }

    fn as_transform(&self) -> Option<&dyn TransformDrawable> {
        Some(self)
    }
}

impl TransformDrawable for TextureRegionDrawable {}
