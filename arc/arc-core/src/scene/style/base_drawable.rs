// port of: Arc-160.8/arc-core/src/arc/scene/style/BaseDrawable.java

//! Drawable that stores the size information but doesn't draw anything.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::{Cell, RefCell};

use super::drawable::Drawable;

#[derive(Default)]
pub struct BaseDrawable {
    name: RefCell<Option<String>>,
    pub(crate) left_width: Cell<f32>,
    pub(crate) right_width: Cell<f32>,
    pub(crate) top_height: Cell<f32>,
    pub(crate) bottom_height: Cell<f32>,
    pub(crate) min_width: Cell<f32>,
    pub(crate) min_height: Cell<f32>,
}

impl BaseDrawable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new empty drawable with the same sizing information as the specified drawable.
    pub fn copy(drawable: &dyn Drawable) -> Self {
        BaseDrawable {
            name: RefCell::new(drawable.base().get_name()),
            left_width: Cell::new(drawable.get_left_width()),
            right_width: Cell::new(drawable.get_right_width()),
            top_height: Cell::new(drawable.get_top_height()),
            bottom_height: Cell::new(drawable.get_bottom_height()),
            min_width: Cell::new(drawable.get_min_width()),
            min_height: Cell::new(drawable.get_min_height()),
        }
    }

    pub fn get_name(&self) -> Option<String> {
        self.name.borrow().clone()
    }

    pub fn set_name(&self, name: Option<&str>) {
        *self.name.borrow_mut() = name.map(str::to_string);
    }
}

impl Drawable for BaseDrawable {
    fn base(&self) -> &BaseDrawable {
        self
    }

    fn draw(&self, _x: f32, _y: f32, _width: f32, _height: f32) {}

    fn draw_transformed(&self, _x: f32, _y: f32, _origin_x: f32, _origin_y: f32, _width: f32, _height: f32, _scale_x: f32, _scale_y: f32, _rotation: f32) {}

    fn class_name(&self) -> &'static str {
        "arc.scene.style.BaseDrawable"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
