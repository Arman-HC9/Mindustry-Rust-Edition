// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/LoadingFragment.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::func::floatp::Floatp;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::input::key_code::KeyCode;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;

use crate::graphics::pal::Pal;
use crate::ui::bar::Bar;
use crate::ui::styles::Styles;
use crate::ui::warning_bar::WarningBar;

/// `LoadingFragment`
#[derive(Default)]
pub struct LoadingFragment {
    table: RefCell<Option<Rc<Table>>>,
    button: RefCell<Option<Rc<dyn Element>>>,
    bar: RefCell<Option<Rc<Bar>>>,
    name_label: RefCell<Option<Rc<Label>>>,
    cancel_listener: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    prog_value: Rc<Cell<f32>>,
}

impl LoadingFragment {
    /// `new LoadingFragment()`
    pub fn new() -> LoadingFragment {
        LoadingFragment::default()
    }

    fn table(&self) -> Rc<Table> {
        self.table.borrow().clone().expect("NullPointerException: LoadingFragment.table")
    }

    fn bar(&self) -> Rc<Bar> {
        self.bar.borrow().clone().expect("NullPointerException: LoadingFragment.bar")
    }

    fn button(&self) -> Rc<dyn Element> {
        self.button.borrow().clone().expect("NullPointerException: LoadingFragment.button")
    }

    fn name_label(&self) -> Rc<Label> {
        self.name_label.borrow().clone().expect("NullPointerException: LoadingFragment.nameLabel")
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let cancel = self.cancel_listener.clone();
        Table::fill_group_table(parent, None, |t| {
            // rect must fill screen completely.
            let tw = Rc::downgrade(t);
            t.rect(Rc::new(move |_x, _y, _w, _h| {
                if let Some(t) = tw.upgrade() {
                    Draw::alpha(t.base().color.get().a);
                }
                Styles::black8().draw(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
            }));
            t.set_visible(false);
            t.base().touchable.set(Touchable::enabled);

            t.add_empty().height(133.0).row();
            t.add(WarningBar::new()).grow_x().height(24.0);
            t.row();
            let name = t.add_str("@loading").pad(10.0).style(Some(&*Styles::outline_label() as &dyn std::any::Any)).get();
            *self.name_label.borrow_mut() = Some(name.clone());
            t.row();
            t.add(WarningBar::new()).grow_x().height(24.0);
            t.row();
            name.set_text("@loading");
            let bar = t.add(Bar::new_empty()).pad(3.0).pad_top(6.0).size_wh(500.0, 40.0).visible(false).get();
            *self.bar.borrow_mut() = Some(bar);
            t.row();
            let c2 = cancel.clone();
            let button = t
                .button(
                    "@cancel",
                    Some(Rc::new(move || {
                        let l = c2.borrow().clone();
                        if let Some(l) = l {
                            l();
                        }
                    })),
                )
                .pad(20.0)
                .size_wh(250.0, 70.0)
                .visible(false)
                .get();
            let c3 = cancel.clone();
            button.key_down(move |key| {
                let l = c3.borrow().clone();
                if let Some(l) = l {
                    if key == KeyCode::back || key == KeyCode::escape {
                        l();
                    }
                }
            });
            *self.button.borrow_mut() = Some(button);
            *self.table.borrow_mut() = Some(t.clone());
        });
    }

    /// `toFront()`
    pub fn to_front(&self) {
        self.table().to_front();
    }

    /// `setProgress(Floatp progress)`
    pub fn set_progress_prov(&self, progress: Floatp) {
        let bar = self.bar();
        bar.reset(0.0);
        bar.set_visible(true);
        let p = progress.clone();
        bar.set(Rc::new(move || format!("{}%", (p() * 100.0) as i32)), progress, &Pal::accent);
    }

    /// `snapProgress()`
    pub fn snap_progress(&self) {
        self.bar().snap();
    }

    /// `setProgress(float progress)`
    pub fn set_progress(&self, progress: f32) {
        self.prog_value.set(progress);
        if !self.bar().visible() {
            let v = self.prog_value.clone();
            self.set_progress_prov(Rc::new(move || v.get()));
        }
    }

    /// `showProgressBar()`
    pub fn show_progress_bar(&self) {
        if !self.bar().visible() {
            let v = self.prog_value.clone();
            self.set_progress_prov(Rc::new(move || v.get()));
        }
    }

    /// `showingProgress()`
    pub fn showing_progress(&self) -> bool {
        self.bar().visible()
    }

    /// `setButton(Runnable listener)`
    pub fn set_button(&self, listener: Rc<dyn Fn()>) {
        let b = self.button();
        b.set_visible(true);
        b.request_keyboard();
        *self.cancel_listener.borrow_mut() = Some(listener);
    }

    /// `setText(String text)`
    pub fn set_text(&self, text: &str) {
        self.name_label().set_text(text);
    }

    /// `setText(String text, Color color)`
    pub fn set_text_color(&self, text: &str, color: &Color) {
        self.name_label().set_text(text);
        self.name_label().set_color(color);
    }

    /// `show()`
    pub fn show(&self) {
        self.show_text("@loading");
    }

    /// `show(String text)`
    pub fn show_text(&self, text: &str) {
        self.button().set_visible(false);
        *self.cancel_listener.borrow_mut() = None;
        self.bar().set_visible(false);
        let t = self.table();
        t.clear_actions();
        t.base().touchable.set(Touchable::enabled);
        self.name_label().set_color(&Color::white);
        self.name_label().set_text(text);
        t.set_visible(true);
        t.color_mut(|c| c.a = 1.0);
        t.to_front();
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.table().visible()
    }

    /// `hide()`
    pub fn hide(&self) {
        let t = self.table();
        t.clear_actions();
        t.to_front();
        self.button().set_visible(false);
        t.base().touchable.set(Touchable::disabled);
        t.actions(vec![Actions::fade_out(0.5), Actions::visible(false)]);
        let focus = Core::scene().get_keyboard_focus();
        if focus.is_some_and(|f| std::ptr::addr_eq(&*f as *const dyn Element, &*self.button() as *const dyn Element)) {
            Core::scene().set_keyboard_focus(None);
        }
    }
}

#[allow(dead_code)]
fn _t(_: &Button) {}
