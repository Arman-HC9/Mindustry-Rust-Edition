// port of: Arc-160.8/arc-core/src/arc/scene/style/NinePatchDrawable.java

//! Drawable for a `NinePatch`.
//!
//! The drawable sizes are set when the ninepatch is set, but they are separate values. Eg, `Drawable#getLeftWidth()` could
//! be set to more than `NinePatch#getLeftWidth()` in order to provide more space on the left than actually exists in the
//! ninepatch.
//!
//! The min size is set to the ninepatch total size by default. It could be set to the left+right and top+bottom, excluding the
//! middle size, to allow the drawable to be sized down as small as possible.
//! @author Nathan Sweet
//!
//! Port notes: the overrides of `ScaledNinePatchDrawable` (`setPatch`, the padding getters, `draw`) are selected by the
//! `scale` state, present only in the `NinePatchDrawable` of a `ScaledNinePatchDrawable`. The patch is shared
//! (`Rc<RefCell<NinePatch>>`) like the Java reference.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::base_drawable::BaseDrawable;
use super::drawable::Drawable;
use super::transform_drawable::TransformDrawable;
use crate::graphics::color::Color;
use crate::graphics::g2d::nine_patch::NinePatch;

pub type NinePatchRef = Rc<RefCell<NinePatch>>;

#[derive(Default)]
pub struct NinePatchDrawable {
    pub(crate) base: BaseDrawable,
    pub(crate) patch: RefCell<Option<NinePatchRef>>,
    /// `ScaledNinePatchDrawable.scale`
    pub(crate) scale: Option<Cell<f32>>,
}

impl NinePatchDrawable {
    /// Creates an uninitialized NinePatchDrawable. The ninepatch must be `set` before use.
    pub fn new() -> Self {
        Self::default()
    }

    /// `NinePatchDrawable(NinePatch patch)`
    pub fn new_patch(patch: NinePatch) -> Self {
        let d = Self::new();
        d.set_patch(Rc::new(RefCell::new(patch)));
        d
    }

    /// `NinePatchDrawable(NinePatchDrawable drawable)`
    pub fn copy(drawable: &dyn Drawable) -> Self {
        Self::copy_from(drawable, None)
    }

    pub(crate) fn copy_from(drawable: &dyn Drawable, scale: Option<Cell<f32>>) -> Self {
        let d = NinePatchDrawable { base: BaseDrawable::copy(drawable), patch: RefCell::new(None), scale };
        let patch = drawable.as_nine_patch_drawable().expect("NinePatchDrawable").patch.borrow().clone();
        d.set_patch(patch.unwrap_or_else(|| panic!("NullPointerException: patch is null")));
        d
    }

    pub fn get_patch(&self) -> Option<NinePatchRef> {
        self.patch.borrow().clone()
    }

    fn patch(&self) -> NinePatchRef {
        self.get_patch().unwrap_or_else(|| panic!("NullPointerException: patch is null"))
    }

    pub fn set_patch(&self, patch: NinePatchRef) {
        {
            let p = patch.borrow();
            *self.patch.borrow_mut() = Some(patch.clone());
            self.set_min_width(p.get_total_width());
            self.set_min_height(p.get_total_height());
            self.set_top_height(p.get_pad_top());
            self.set_right_width(p.get_pad_right());
            self.set_bottom_height(p.get_pad_bottom());
            self.set_left_width(p.get_pad_left());
        }
        if let Some(scale) = &self.scale {
            let p = patch.borrow();
            self.set_min_width(p.get_total_width() * scale.get());
            self.set_min_height(p.get_total_height() * scale.get());
        }
    }

    /// Creates a new drawable that renders the same as this drawable tinted the specified color.
    pub fn tint(&self, tint: &Color) -> Rc<NinePatchDrawable> {
        let drawable = NinePatchDrawable::copy(self);
        let patch = NinePatch::copy_color(&drawable.patch().borrow(), tint);
        drawable.set_patch(Rc::new(RefCell::new(patch)));
        Rc::new(drawable)
    }

    fn scaled(&self, f: impl Fn(&NinePatch) -> f32) -> Option<f32> {
        self.scale.as_ref().map(|s| f(&self.patch().borrow()) * s.get())
    }
}

impl Drawable for NinePatchDrawable {
    fn base(&self) -> &BaseDrawable {
        &self.base
    }

    fn draw(&self, x: f32, y: f32, width: f32, height: f32) {
        match &self.scale {
            None => self.patch().borrow_mut().draw(x, y, width, height),
            Some(scale) => {
                let scale = scale.get();
                self.patch().borrow_mut().draw_transformed(x, y, 0.0, 0.0, width / scale, height / scale, scale, scale, 0.0);
            }
        }
    }

    fn draw_transformed(&self, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, scale_x: f32, scale_y: f32, rotation: f32) {
        self.patch().borrow_mut().draw_transformed(x, y, origin_x, origin_y, width, height, scale_x, scale_y, rotation);
    }

    fn get_left_width(&self) -> f32 {
        self.scaled(NinePatch::get_pad_left).unwrap_or_else(|| self.base.left_width.get())
    }

    fn get_right_width(&self) -> f32 {
        self.scaled(NinePatch::get_pad_right).unwrap_or_else(|| self.base.right_width.get())
    }

    fn get_top_height(&self) -> f32 {
        self.scaled(NinePatch::get_pad_top).unwrap_or_else(|| self.base.top_height.get())
    }

    fn get_bottom_height(&self) -> f32 {
        self.scaled(NinePatch::get_pad_bottom).unwrap_or_else(|| self.base.bottom_height.get())
    }

    fn class_name(&self) -> &'static str {
        if self.scale.is_some() {
            "arc.scene.style.ScaledNinePatchDrawable"
        } else {
            "arc.scene.style.NinePatchDrawable"
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_nine_patch_drawable(&self) -> Option<&NinePatchDrawable> {
        Some(self)
    }

    fn as_transform(&self) -> Option<&dyn TransformDrawable> {
        Some(self)
    }
}

impl TransformDrawable for NinePatchDrawable {}
