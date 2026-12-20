// port of: Arc-160.8/arc-core/src/arc/scene/style/ScaledNinePatchDrawable.java

//! A `NinePatchDrawable` drawn at the UI scale (`Scl`).
//!
//! Port notes: the overridden methods are implemented by the inner `NinePatchDrawable` (see its `scale` state); this type gives
//! the Java class identity (`as_any().is::<ScaledNinePatchDrawable>()`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::base_drawable::BaseDrawable;
use super::drawable::Drawable;
use super::nine_patch_drawable::NinePatchDrawable;
use super::transform_drawable::TransformDrawable;
use crate::graphics::g2d::nine_patch::NinePatch;
use crate::scene::ui::layout::scl::Scl;

pub struct ScaledNinePatchDrawable {
    pub base: NinePatchDrawable,
}

impl ScaledNinePatchDrawable {
    /// `ScaledNinePatchDrawable(NinePatch patch)`
    pub fn new(patch: NinePatch) -> Self {
        Self::new_multiplier(patch, 1.0)
    }

    /// `ScaledNinePatchDrawable(NinePatch patch, float multiplier)`
    pub fn new_multiplier(patch: NinePatch, multiplier: f32) -> Self {
        let base = NinePatchDrawable { scale: Some(Cell::new(Scl::scl(multiplier))), ..NinePatchDrawable::new() };
        base.set_patch(Rc::new(RefCell::new(patch)));
        ScaledNinePatchDrawable { base }
    }

    /// `ScaledNinePatchDrawable(NinePatchDrawable drawable)`: the super constructor calls the overridden `setPatch` before the
    /// `scale` field is initialized (it is still 0 then).
    pub fn copy(drawable: &dyn Drawable) -> Self {
        let base = NinePatchDrawable::copy_from(drawable, Some(Cell::new(0.0)));
        base.scale.as_ref().unwrap().set(Scl::scl(1.0));
        ScaledNinePatchDrawable { base }
    }
}

impl Drawable for ScaledNinePatchDrawable {
    fn base(&self) -> &BaseDrawable {
        &self.base.base
    }

    fn draw(&self, x: f32, y: f32, width: f32, height: f32) {
        self.base.draw(x, y, width, height);
    }

    fn draw_transformed(&self, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, scale_x: f32, scale_y: f32, rotation: f32) {
        self.base.draw_transformed(x, y, origin_x, origin_y, width, height, scale_x, scale_y, rotation);
    }

    fn get_left_width(&self) -> f32 {
        self.base.get_left_width()
    }

    fn get_right_width(&self) -> f32 {
        self.base.get_right_width()
    }

    fn get_top_height(&self) -> f32 {
        self.base.get_top_height()
    }

    fn get_bottom_height(&self) -> f32 {
        self.base.get_bottom_height()
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.style.ScaledNinePatchDrawable"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_nine_patch_drawable(&self) -> Option<&NinePatchDrawable> {
        Some(&self.base)
    }

    fn as_transform(&self) -> Option<&dyn TransformDrawable> {
        Some(self)
    }
}

impl TransformDrawable for ScaledNinePatchDrawable {}
