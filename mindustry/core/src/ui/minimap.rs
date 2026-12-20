// port of: Mindustry-160.8/core/src/mindustry/ui/Minimap.java

//! Port notes: `Minimap extends Table` is composition: [`Minimap::table`] is the element added to the HUD.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt, FnElement};
use arc_core::scene::event::click_listener::{ClickListener, ClickListenerT};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;

use crate::gen_::Tex;
use crate::vars::Vars;

/// `Minimap`
pub struct Minimap {
    pub table: Rc<Table>,
}

/// `new ClickListener(KeyCode.mouseRight){ clicked(...) }` of the minimap element: pans the camera
struct PanClick {
    click: ClickListener,
}

impl InputListener for PanClick {
    arc_core::click_listener_input!(all);
}

impl ClickListenerT for PanClick {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, event: &InputEvent, cx: f32, cy: f32) {
        let renderer = Vars::renderer();
        let Some(region) = renderer.minimap.get_region() else { return };
        let Some(this) = event.base.listener() else { return };
        let (x, y, w, h) = (this.base().x.get(), this.base().y.get(), this.get_width(), this.get_height());

        let sx = (cx - x) / w;
        let sy = (cy - y) / h;
        let world = Vars::world();
        let scaled_x = Mathf::lerp(region.u, region.u2, sx) * world.width() as f32 * Vars::tilesize as f32;
        let scaled_y = Mathf::lerp(1.0 - region.v2, 1.0 - region.v, sy) * world.height() as f32 * Vars::tilesize as f32;

        Vars::control().input().pan_camera(&arc_core::math::geom::vec2::Vec2::new(scaled_x, scaled_y));
    }
}

/// the zoom listener of the minimap table
struct ZoomListener;

impl InputListener for ZoomListener {
    fn scrolled(&self, _event: &InputEvent, _x: f32, _y: f32, _amountx: f32, amounty: f32) -> bool {
        Vars::renderer().minimap.zoom_by(amounty);
        true
    }
}

/// `new ClickListener(){ ... }` of the minimap table: toggles the big minimap
struct ToggleClick {
    click: ClickListener,
}

impl InputListener for ToggleClick {
    arc_core::click_listener_input!(touch_down, enter, exit, as_click);

    fn touch_up(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) {
        if self.click.in_tap_square() {
            ClickListener::touch_up_(self, event, x, y, pointer, button);
        } else {
            self.click.pressed.set(false);
            self.click.pressed_pointer.set(-1);
            self.click.pressed_button.set(None);
            self.click.cancelled.set(false);
        }
    }

    fn touch_dragged(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {
        if !self.click.in_tap_square_xy(x, y) {
            self.click.invalidate_tap_square();
        }
        ClickListener::touch_dragged_(self, event, x, y, pointer);

        if Vars::mobile() {
            let world = Vars::world();
            let max = world.width().min(world.height()) as f32 / 16.0 / 2.0;
            let h = event.base.listener().map(|l| l.get_height()).unwrap_or(1.0);
            Vars::renderer().minimap.set_zoom(1.0 + y / h * (max - 1.0));
        }
    }
}

impl ClickListenerT for ToggleClick {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &InputEvent, _x: f32, _y: f32) {
        if let Some(m) = Vars::ui().minimapfrag.borrow().as_ref() {
            m.toggle();
        }
    }
}

impl Minimap {
    /// `new Minimap()`
    pub fn new() -> Minimap {
        let table = Table::create();
        table.background(Some(Tex::pane()));
        let margin = 5.0;
        table.set_touchable(Touchable::enabled);

        let e = FnElement::new(|this| {
            let renderer = Vars::renderer();
            let Some(region) = renderer.minimap.get_region() else { return };
            if !this.clip_begin0() {
                return;
            }
            let b = this.base();
            let (x, y, w, h) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());

            Draw::rect_wh(&region, x + w / 2.0, y + h / 2.0, w, h);

            if renderer.minimap.get_texture().is_some() {
                Draw::alpha(this.parent_alpha());
                renderer.minimap.draw_entities(x, y, w, h, false);
            }

            this.clip_end();
        });
        e.set_size(Scl::scl(140.0), Scl::scl(140.0));
        *e.on_act.borrow_mut() = Some(Box::new(move |this: &dyn Element, _delta| {
            this.set_position(Scl::scl(margin), Scl::scl(margin));
        }));
        e.add_listener(Rc::new(PanClick { click: ClickListener::new_button(Some(KeyCode::mouseRight)) }));
        table.add(e).size(140.0);

        table.margin(margin);

        table.add_listener(Rc::new(ZoomListener));

        let click = ClickListener::new();
        click.tap_square_size.set(Scl::scl(11.0));
        table.add_listener(Rc::new(ToggleClick { click }));

        let tw = Rc::downgrade(&table);
        table.update(Rc::new(move || {
            let Some(t) = tw.upgrade() else { return };
            let e = Core::scene().get_hover_element();
            if e.as_ref().is_some_and(|e| e.is_descendant_of(&*t)) {
                t.request_scroll();
            } else if t.has_scroll() {
                Core::scene().set_scroll_focus(None);
            }
        }));

        Minimap { table }
    }
}

impl Default for Minimap {
    fn default() -> Self {
        Self::new()
    }
}
