// port of: Arc-160.8/arc-core/src/arc/scene/style/Drawable.java

//! A drawable knows how to draw itself at a given rectangular size. It provides border sizes and a minimum size so that other
//! code can determine how to size and position content.
//! @author Nathan Sweet
//!
//! Port notes: drawables are shared (`Rc<dyn Drawable>`) and mutable, so every method takes `&self` (sizes are `Cell`s of
//! the [`BaseDrawable`] each drawable carries). `instanceof` checks use [`Drawable::as_any`] or the typed `as_*` views.

use std::any::Any;
use std::rc::Rc;

use super::base_drawable::BaseDrawable;
use super::nine_patch_drawable::NinePatchDrawable;
use super::texture_region_drawable::TextureRegionDrawable;
use super::transform_drawable::TransformDrawable;

/// A shared drawable reference.
pub type DrawableRef = Rc<dyn Drawable>;

pub trait Drawable: Any {
    /// The size information (every Arc drawable is a `BaseDrawable`).
    fn base(&self) -> &BaseDrawable;

    /// Draws this drawable at the specified bounds.
    fn draw(&self, x: f32, y: f32, width: f32, height: f32);

    /// `draw(float x, float y, float originX, float originY, float width, float height, float scaleX, float scaleY, float rotation)`
    #[allow(clippy::too_many_arguments)]
    fn draw_transformed(&self, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, scale_x: f32, scale_y: f32, rotation: f32);

    fn get_left_width(&self) -> f32 {
        self.base().left_width.get()
    }

    fn set_left_width(&self, left_width: f32) {
        self.base().left_width.set(left_width);
    }

    fn get_right_width(&self) -> f32 {
        self.base().right_width.get()
    }

    fn set_right_width(&self, right_width: f32) {
        self.base().right_width.set(right_width);
    }

    fn get_top_height(&self) -> f32 {
        self.base().top_height.get()
    }

    fn set_top_height(&self, top_height: f32) {
        self.base().top_height.set(top_height);
    }

    fn get_bottom_height(&self) -> f32 {
        self.base().bottom_height.get()
    }

    fn set_bottom_height(&self, bottom_height: f32) {
        self.base().bottom_height.set(bottom_height);
    }

    fn get_min_width(&self) -> f32 {
        self.base().min_width.get()
    }

    fn set_min_width(&self, min_width: f32) {
        self.base().min_width.set(min_width);
    }

    fn get_min_height(&self) -> f32 {
        self.base().min_height.get()
    }

    fn set_min_height(&self, min_height: f32) {
        self.base().min_height.set(min_height);
    }

    fn image_size(&self) -> f32 {
        self.get_min_width()
    }

    /// The Java class name (`getClass().getName()`).
    fn class_name(&self) -> &'static str;

    /// `toString()`: the name, or `getClass().toString()`.
    fn to_java_string(&self) -> String {
        match self.base().get_name() {
            Some(name) => name,
            None => format!("class {}", self.class_name()),
        }
    }

    fn as_any(&self) -> &dyn Any;

    /// `instanceof TextureRegionDrawable` (also true for a `TiledDrawable`)
    fn as_texture_region_drawable(&self) -> Option<&TextureRegionDrawable> {
        None
    }

    /// `instanceof NinePatchDrawable` (also true for a `ScaledNinePatchDrawable`)
    fn as_nine_patch_drawable(&self) -> Option<&NinePatchDrawable> {
        None
    }

    /// `instanceof TransformDrawable`
    fn as_transform(&self) -> Option<&dyn TransformDrawable> {
        None
    }
}
