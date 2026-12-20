// port of: Arc-160.8/extensions/fx/src/arc/fx/util/FxWidgetGroup.java

//! A `WidgetGroup` that captures its children into an `FxProcessor` and draws the result with the effect chain applied.
//!
//! Port notes: a scene class (`impl_element!` + class table); the processor is in a `RefCell`.

use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;

use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementVt, RectRef};
use arc_core::scene::group::Group;
use arc_core::scene::scene::Scene;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;

use crate::fx::fx_processor::FxProcessor;

pub struct FxWidgetGroup {
    pub widget: WidgetGroup,
    fx_processor: RefCell<FxProcessor>,
    initialized: Cell<bool>,
    resize_pending: Cell<bool>,
    match_widget_size: Cell<bool>,
}

arc_core::impl_element!(FxWidgetGroup, widget, FxWidgetGroup::VT);

impl FxWidgetGroup {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.fx.util.FxWidgetGroup",
        set_scene: Self::set_scene,
        size_changed: Self::size_changed,
        draw: Self::draw,
        draw_children: Self::draw_children,
        set_culling_area: Some(Self::set_culling_area),
        set_transform: Self::set_transform,
        ..WidgetGroup::VT
    };

    pub fn create() -> Rc<FxWidgetGroup> {
        let g = new_element(FxWidgetGroup {
            widget: WidgetGroup::new(),
            fx_processor: RefCell::new(FxProcessor::new()),
            initialized: Cell::new(false),
            resize_pending: Cell::new(false),
            match_widget_size: Cell::new(false),
        });
        Group::set_transform(&*g, false);
        g
    }

    fn f(this: &dyn Element) -> &FxWidgetGroup {
        this.find_class::<FxWidgetGroup>().unwrap()
    }

    pub fn get_fx_processor(&self) -> RefMut<'_, FxProcessor> {
        self.fx_processor.borrow_mut()
    }

    pub fn is_match_widget_size(&self) -> bool {
        self.match_widget_size.get()
    }

    /// @param matchWidgetSize if true, the internal `FxProcessor` will be resized to match `FxWidgetGroup`'s size (stage
    /// units and not screen pixels).
    pub fn set_match_widget_size(&self, match_widget_size: bool) {
        if self.match_widget_size.get() == match_widget_size {
            return;
        }

        self.match_widget_size.set(match_widget_size);
        self.resize_pending.set(true);
    }

    pub fn set_scene(this: &dyn Element, stage: Option<&Rc<Scene>>) {
        Group::set_scene(this, stage);

        if stage.is_some() {
            Self::initialize(this);
        } else {
            Self::reset(this);
        }
    }

    pub fn size_changed(this: &dyn Element) {
        WidgetGroup::size_changed(this);
        Self::f(this).resize_pending.set(true);
    }

    pub fn draw(this: &dyn Element) {
        let f = Self::f(this);
        Draw::flush();

        Self::perform_pending_resize(this);

        {
            let mut fx = f.fx_processor.borrow_mut();
            fx.clear();
            fx.begin();
        }

        this.validate();
        this.draw_children();

        Draw::flush();

        {
            let mut fx = f.fx_processor.borrow_mut();
            fx.end();
            fx.apply_effects();
        }

        // If something was captured, render result to the screen.
        let fx = f.fx_processor.borrow();
        if fx.has_result() {
            let b = this.base();
            let color = b.color.get();
            Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get());
            let texture = fx.get_result_buffer().borrow().get_texture().clone();
            let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
            Draw::rect_wh(&Draw::wrap(&texture), x + width / 2.0, y + height / 2.0, width, height);
        }
    }

    pub fn draw_children(this: &dyn Element) {
        let capturing = Self::f(this).fx_processor.borrow().is_capturing();

        if capturing {
            // Imitate "transform" child drawing for when capturing into VfxManager.
            Group::set_transform(this, true);
        }
        if !capturing {
            // Clip children to VfxWidget area when not capturing into FBO.
            this.clip_begin0();
        }

        Group::draw_children(this);
        Draw::flush();

        if capturing {
            Group::set_transform(this, false);
        }

        if !capturing {
            this.clip_end();
        }
    }

    /// Deprecated in Java.
    pub fn set_culling_area(_this: &dyn Element, _culling_area: Option<RectRef>) {
        panic!("UnsupportedOperationException: VfxWidgetGroup doesn't support culling area.");
    }

    /// Deprecated in Java.
    pub fn set_transform(_this: &dyn Element, _transform: bool) {
        panic!("UnsupportedOperationException: VfxWidgetGroup doesn't support transform.");
    }

    fn initialize(this: &dyn Element) {
        let f = Self::f(this);
        if f.initialized.get() {
            return;
        }

        Self::perform_pending_resize(this);

        f.resize_pending.set(false);
        f.initialized.set(true);
    }

    fn reset(this: &dyn Element) {
        let f = Self::f(this);
        if !f.initialized.get() {
            return;
        }

        f.fx_processor.borrow_mut().dispose();

        f.resize_pending.set(false);
        f.initialized.set(false);
    }

    fn perform_pending_resize(this: &dyn Element) {
        let f = Self::f(this);
        if !f.resize_pending.get() {
            return;
        }

        let (width, height);

        // Size may be zero if the widget wasn't laid out yet.
        if this.get_width() as i32 == 0 || this.get_height() as i32 == 0 {
            // If the size of the widget is not defined,
            // just resize to a small buffer to keep the memory footprint low.
            width = 16;
            height = 16;
        } else if f.match_widget_size.get() {
            // Set buffer to match the size of the widget.
            width = Mathf::floor(this.get_width());
            height = Mathf::floor(this.get_height());
        } else {
            // Set buffer to match the screen pixel density.
            let scene = this.get_scene().unwrap_or_else(|| panic!("NullPointerException: scene is null"));
            let viewport = scene.get_viewport();
            let ppu = viewport.viewport().get_screen_width() as f32 / viewport.viewport().get_world_width();
            width = Mathf::floor(this.get_width() * ppu);
            height = Mathf::floor(this.get_height() * ppu);
        }

        f.fx_processor.borrow_mut().resize(width, height);

        f.resize_pending.set(false);
    }
}
