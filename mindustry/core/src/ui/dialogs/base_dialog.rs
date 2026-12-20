// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/BaseDialog.java

//! Port notes: subclasses embed their parent (`BaseDialog { dialog: Dialog }`) and are built in two steps like the
//! arc.scene widgets: `new_part` creates the fields, `init(this, ...)` runs the constructor body once the `Rc` exists.
//! `Dialog.addCloseButton()` is virtual: `BaseDialog` replaces it through [`DialogVt`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementVt};
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::dialog::{Dialog, DialogStyle, DialogVt};
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;

use crate::core::game_state::State;
use crate::game::event_type::ResizeEvent;
use crate::gen_::{Icon, Sounds, Tex};
use crate::graphics::pal::Pal;
use crate::vars::Vars;

/// `BaseDialog`
pub struct BaseDialog {
    pub dialog: Dialog,
    pub was_paused: Cell<bool>,
    /// If true, this dialog will pause the game while open.
    pub should_pause: Cell<bool>,
    pub title_image: RefCell<Option<Rc<Image>>>,
}

impl BaseDialog {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.dialogs.BaseDialog", ..Dialog::VT };
    pub const DVT: DialogVt = DialogVt { add_close_button: |e| Self::add_close_button_base(e), ..Dialog::DVT };

    /// The fields of `BaseDialog(String title, DialogStyle style)`.
    pub fn new_part(title: &str, style: &DialogStyle) -> BaseDialog {
        BaseDialog { dialog: Dialog::new_part(title, style), was_paused: Cell::new(false), should_pause: Cell::new(false), title_image: RefCell::new(None) }
    }

    /// The body of `BaseDialog(String title, DialogStyle style)`.
    pub fn init(this: &dyn Element, style: Rc<DialogStyle>) {
        Dialog::init(this, style);
        let b = this.find_class::<BaseDialog>().expect("BaseDialog");
        b.dialog.set_dialog_vt(&Self::DVT);
        this.set_fill_parent(true);
        b.title.set_alignment(Align::center);
        b.title_table.row();
        let img = b.title_table.image_color(Some(Tex::whiteui()), Pal::accent).grow_x().height(3.0).pad(4.0).get();
        *b.title_image.borrow_mut() = Some(img);

        let weak = Rc::downgrade(&this.self_ref());
        let w1 = weak.clone();
        b.dialog.hidden(Rc::new(move || {
            let Some(e) = w1.upgrade() else { return };
            let b = e.find_class::<BaseDialog>().expect("BaseDialog");
            let state = Vars::state();
            if b.should_pause.get() && state.is_game() && !Vars::net().active() && !b.was_paused.get() {
                state.set(State::playing);
            }
            Sounds::uiBack().play();
        }));

        let w2 = weak;
        b.dialog.shown(Rc::new(move || {
            let Some(e) = w2.upgrade() else { return };
            let b = e.find_class::<BaseDialog>().expect("BaseDialog");
            let state = Vars::state();
            if b.should_pause.get() && state.is_game() && !Vars::net().active() {
                b.was_paused.set(state.is(State::paused));
                state.set(State::paused);
            }
        }));
    }

    /// `new BaseDialog(String title, DialogStyle style)`
    pub fn new_style(title: &str, style: Rc<DialogStyle>) -> Rc<BaseDialog> {
        let d = new_element(Self::new_part(title, &style));
        Self::init(&*d, style);
        d
    }

    /// `new BaseDialog(String title)`
    pub fn new(title: &str) -> Rc<BaseDialog> {
        Self::new_style(title, Core::scene().get_style::<DialogStyle>())
    }

    /// `setTitleColor(Color color)`
    pub fn set_title_color(&self, color: &Color) {
        if let Some(img) = self.title_image.borrow().as_ref() {
            img.set_color(color);
        }
        self.dialog.title.set_color(color);
    }

    /// Places the buttons as an overlay on top of the content. Used when the content can be scrolled through.
    /// `makeButtonOverlay()`
    pub fn make_button_overlay(&self) {
        let d = &self.dialog;
        d.self_ref().clear_children();
        d.table.add(d.title_table.clone()).grow_x().row();
        d.table.stack(vec![d.cont.clone() as _, d.buttons.clone() as _]).grow();
        d.buttons.bottom();
    }

    /// `onResize(Runnable run)`
    pub fn on_resize(this: &Rc<dyn Element>, run: Rc<dyn Fn()>) {
        let weak = Rc::downgrade(this);
        let l = Events::on(move |_: &ResizeEvent| {
            let Some(e) = weak.upgrade() else { return };
            let d = e.find_class::<Dialog>().expect("Dialog");
            // ignore resize events while the Android text input dialog is shown - this does lead to buggy layout when rotated,
            // but it's better than clearing the text.
            let is_top = Core::scene().get_dialog().is_some_and(|t| std::ptr::addr_eq(&*t as *const dyn Element, &*e as *const dyn Element));
            if d.is_shown() && is_top && !Core::input().is_showing_text_input() {
                run();
                d.update_scroll_focus();
            }
        });
        std::mem::forget(l);
    }

    /// `addCloseListener()`
    pub fn add_close_listener(&self) {
        self.dialog.close_on_back();
    }

    /// `addCloseButton(float width)`
    pub fn add_close_button_width(&self, width: f32) {
        let d = &self.dialog;
        d.buttons.defaults().size_wh(width, 64.0);
        let weak = Rc::downgrade(&d.self_ref());
        d.buttons.button_image("@back", Icon::left(), Rc::new(move || {
            if let Some(e) = weak.upgrade() {
                e.find_class::<Dialog>().expect("Dialog").hide();
            }
        })).size_wh(width, 64.0);

        self.add_close_listener();
    }

    /// `addCloseButton()`
    fn add_close_button_base(this: &dyn Element) {
        this.find_class::<BaseDialog>().expect("BaseDialog").add_close_button_width(210.0);
    }
}

arc_core::impl_element!(BaseDialog, dialog, BaseDialog::VT);

impl std::ops::Deref for BaseDialog {
    type Target = Dialog;

    fn deref(&self) -> &Dialog {
        &self.dialog
    }
}

#[allow(dead_code)]
fn _types(_: &Table, _: DrawableRef) {}
