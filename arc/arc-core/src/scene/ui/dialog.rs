// port of: Arc-160.8/arc-core/src/arc/scene/ui/Dialog.java

//! Displays a dialog, which is a modal window containing a content table with a button table underneath it. Methods are
//! provided to add a label to the content table and buttons to the button table, but any widgets can be added. When a
//! button is clicked, `result(Object)` is called and the dialog is removed from the stage.
//! @author Nathan Sweet
//!
//! Port notes: `show()`, `hide()` and `addCloseButton()` (overridden by Mindustry's dialogs) are the class table
//! [`DialogVt`] of the dialog (`Dialog::set_dialog_vt`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::label::{Label, LabelStyle};
use super::layout::table::Table;
use super::scroll_pane::ScrollPane;
use crate::core::Core;
use crate::func::prov::Prov;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::g2d::font::Font;
use crate::input::key_code::KeyCode;
use crate::math::geom::vec2::Vec2;
use crate::math::interp;
use crate::math::mathf::Mathf;
use crate::rt::java::math_round_f;
use crate::scene::action::ActionRef;
use crate::scene::actions::actions::Actions;
use crate::scene::element::{new_element, same, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::event_listener::EventListenerRef;
use crate::scene::event::focus_listener::{FocusEvent, FocusListener};
use crate::scene::event::input_event::InputEvent;
use crate::scene::event::input_listener::InputListener;
use crate::scene::event::resize_listener::ResizeListener;
use crate::scene::event::scene_resize_event::SceneResizeEvent;
use crate::scene::event::touchable::Touchable;
use crate::scene::event::visibility_event::VisibilityEvent;
use crate::scene::event::visibility_listener::VisibilityListener;
use crate::scene::scene::Scene;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;
use crate::util::align::Align;

const MOVE: i32 = 1 << 5;

thread_local! {
    static DEFAULT_SHOW_ACTION: RefCell<Prov<ActionRef>> = RefCell::new(Rc::new(|| {
        Actions::sequence(vec![Actions::alpha(0.0), Actions::fade_in_interp(0.4, Some(&interp::fade))]) as ActionRef
    }));
    static DEFAULT_HIDE_ACTION: RefCell<Prov<ActionRef>> = RefCell::new(Rc::new(|| Actions::fade_out_interp(0.4, Some(&interp::fade)) as ActionRef));
}

/// The style for a window, see `Dialog`.
/// @author Nathan Sweet
#[derive(Clone)]
pub struct DialogStyle {
    /// Optional.
    pub background: Option<DrawableRef>,
    pub title_font: Option<Rc<Font>>,
    /// Optional.
    pub title_font_color: Option<Color>,
    /// Optional.
    pub stage_background: Option<DrawableRef>,
}

impl Default for DialogStyle {
    fn default() -> Self {
        DialogStyle { background: None, title_font: None, title_font_color: Some(Color::rgbaf(1.0, 1.0, 1.0, 1.0)), stage_background: None }
    }
}

impl Style for DialogStyle {}

/// The overridable methods of `Dialog` that Mindustry's dialogs override.
#[derive(Clone, Copy)]
pub struct DialogVt {
    /// `show()`
    pub show: fn(&dyn Element),
    /// `hide()`
    pub hide: fn(&dyn Element),
    /// `addCloseButton()`
    pub add_close_button: fn(&dyn Element),
}

pub struct Dialog {
    pub table: Table,
    dvt: Cell<&'static DialogVt>,
    ignore_touch_down: EventListenerRef,
    pub(crate) edge: Cell<i32>,
    pub(crate) dragging: Cell<bool>,
    is_movable: Cell<bool>,
    is_modal: Cell<bool>,
    is_resizable: Cell<bool>,
    center: Cell<bool>,
    resize_border: Cell<i32>,
    keep_within_stage: Cell<bool>,
    style: RefCell<Option<Rc<DialogStyle>>>,
    last_width: Cell<f32>,
    last_height: Cell<f32>,
    previous_keyboard_focus: RefCell<Option<ElementRef>>,
    previous_scroll_focus: RefCell<Option<ElementRef>>,
    focus_listener: RefCell<Option<EventListenerRef>>,
    pub cont: Rc<Table>,
    pub buttons: Rc<Table>,
    pub title: Rc<Label>,
    pub title_table: Rc<Table>,
}

/// `ignoreTouchDown`
struct IgnoreTouchDown;

impl InputListener for IgnoreTouchDown {
    fn touch_down(&self, event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        event.base.cancel();
        false
    }
}

/// The capture listener that brings the dialog to the front.
struct ToFront(Weak<dyn Element>);

impl InputListener for ToFront {
    fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        if let Some(d) = self.0.upgrade() {
            d.to_front();
        }
        false
    }
}

/// The move/resize listener.
struct DragListener {
    dialog: Weak<dyn Element>,
    start_x: Cell<f32>,
    start_y: Cell<f32>,
    last_x: Cell<f32>,
    last_y: Cell<f32>,
}

impl DragListener {
    fn update_edge(&self, e: &dyn Element, x: f32, y: f32) {
        let d = Dialog::d(e);
        let t = &d.table;
        let mut border = d.resize_border.get() as f32 / 2.0;
        let width = e.get_width();
        let height = e.get_height();
        let pad_top = t.get_margin_top();
        let pad_right = t.get_margin_right();
        let right = width - pad_right;
        let mut edge = 0;
        if d.is_resizable.get() && x >= t.get_margin_left() - border && x <= right + border && y >= t.get_margin_bottom() - border {
            if x < t.get_margin_left() + border {
                edge |= Align::left;
            }
            if x > right - border {
                edge |= Align::right;
            }
            if y < t.get_margin_bottom() + border {
                edge |= Align::bottom;
            }
            if edge != 0 {
                border += 25.0;
            }
            if x < t.get_margin_left() + border {
                edge |= Align::left;
            }
            if x > right - border {
                edge |= Align::right;
            }
            if y < t.get_margin_bottom() + border {
                edge |= Align::bottom;
            }
        }
        if d.is_movable.get() && edge == 0 && y <= height && y >= height - pad_top && x >= t.get_margin_left() && x <= right {
            edge = MOVE;
        }
        d.edge.set(edge);
    }
}

impl InputListener for DragListener {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, button: KeyCode) -> bool {
        let Some(e) = self.dialog.upgrade() else { return false };
        let d = Dialog::d(&*e);
        if button == KeyCode::mouseLeft {
            self.update_edge(&*e, x, y);
            d.dragging.set(d.edge.get() != 0);
            self.start_x.set(x);
            self.start_y.set(y);
            self.last_x.set(x - e.get_width());
            self.last_y.set(y - e.get_height());
        }
        d.edge.get() != 0 || d.is_modal.get()
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        if let Some(e) = self.dialog.upgrade() {
            Dialog::d(&*e).dragging.set(false);
        }
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        let Some(e) = self.dialog.upgrade() else { return };
        let d = Dialog::d(&*e);
        if !d.dragging.get() {
            return;
        }
        let mut width = e.get_width();
        let mut height = e.get_height();
        let mut window_x = e.x();
        let mut window_y = e.y();

        let min_width = e.get_min_width();
        let min_height = e.get_min_height();
        let stage = e.get_scene().unwrap_or_else(|| panic!("NullPointerException: stage is null"));
        let clamp_position = d.keep_within_stage.get() && e.parent().is_some_and(|p| same(&*p, &*stage.root()));
        let edge = d.edge.get();
        let (start_x, start_y) = (self.start_x.get(), self.start_y.get());

        if (edge & MOVE) != 0 {
            let amount_x = x - start_x;
            let amount_y = y - start_y;
            window_x += amount_x;
            window_y += amount_y;
        }
        if (edge & Align::left) != 0 {
            let mut amount_x = x - start_x;
            if width - amount_x < min_width {
                amount_x = -(min_width - width);
            }
            if clamp_position && window_x + amount_x < 0.0 {
                amount_x = -window_x;
            }
            width -= amount_x;
            window_x += amount_x;
        }
        if (edge & Align::bottom) != 0 {
            let mut amount_y = y - start_y;
            if height - amount_y < min_height {
                amount_y = -(min_height - height);
            }
            if clamp_position && window_y + amount_y < 0.0 {
                amount_y = -window_y;
            }
            height -= amount_y;
            window_y += amount_y;
        }
        if (edge & Align::right) != 0 {
            let mut amount_x = x - self.last_x.get() - width;
            if width + amount_x < min_width {
                amount_x = min_width - width;
            }
            if clamp_position && window_x + width + amount_x > stage.get_width() {
                amount_x = stage.get_width() - window_x - width;
            }
            width += amount_x;
        }
        if (edge & Align::top) != 0 {
            let mut amount_y = y - self.last_y.get() - height;
            if height + amount_y < min_height {
                amount_y = min_height - height;
            }
            if clamp_position && window_y + height + amount_y > stage.get_height() {
                amount_y = stage.get_height() - window_y - height;
            }
            height += amount_y;
        }
        e.set_bounds(
            math_round_f(window_x) as f32,
            math_round_f(window_y) as f32,
            math_round_f(width) as f32,
            math_round_f(height) as f32,
        );
    }

    fn mouse_moved(&self, _event: &InputEvent, x: f32, y: f32) -> bool {
        let Some(e) = self.dialog.upgrade() else { return false };
        self.update_edge(&*e, x, y);
        Dialog::d(&*e).is_modal.get()
    }

    fn scrolled(&self, _event: &InputEvent, _x: f32, _y: f32, _amount_x: f32, _amount_y: f32) -> bool {
        self.dialog.upgrade().is_some_and(|e| Dialog::d(&*e).is_modal.get())
    }

    fn key_down(&self, _event: &InputEvent, _keycode: KeyCode) -> bool {
        self.dialog.upgrade().is_some_and(|e| Dialog::d(&*e).is_modal.get())
    }

    fn key_up(&self, _event: &InputEvent, _keycode: KeyCode) -> bool {
        self.dialog.upgrade().is_some_and(|e| Dialog::d(&*e).is_modal.get())
    }

    fn key_typed(&self, _event: &InputEvent, _character: u16) -> bool {
        self.dialog.upgrade().is_some_and(|e| Dialog::d(&*e).is_modal.get())
    }
}

impl Dialog {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.Dialog",
        act: Self::act,
        draw: Self::draw,
        hit: Self::hit,
        set_scene: Self::set_scene,
        ..Table::VT
    };

    pub const DVT: DialogVt = DialogVt { show: |e| Self::show_base(e), hide: Self::hide_base, add_close_button: |_| {} };

    /// The fields of `Dialog(String title, DialogStyle style)` (the constructor body is [`Dialog::init`]).
    pub fn new_part(title: &str, style: &DialogStyle) -> Dialog {
        let title = Label::new_style(Some(title), Some(&LabelStyle::new_font(style.title_font.clone(), style.title_font_color)));
        Dialog {
            table: Table::new(),
            dvt: Cell::new(&Self::DVT),
            ignore_touch_down: Rc::new(IgnoreTouchDown),
            edge: Cell::new(0),
            dragging: Cell::new(false),
            is_movable: Cell::new(false),
            is_modal: Cell::new(true),
            is_resizable: Cell::new(false),
            center: Cell::new(true),
            resize_border: Cell::new(8),
            keep_within_stage: Cell::new(true),
            style: RefCell::new(None),
            last_width: Cell::new(-1.0),
            last_height: Cell::new(-1.0),
            previous_keyboard_focus: RefCell::new(None),
            previous_scroll_focus: RefCell::new(None),
            focus_listener: RefCell::new(None),
            cont: Table::create(),
            buttons: Table::create(),
            title,
            title_table: Table::create(),
        }
    }

    /// The body of `Dialog(String title, DialogStyle style)`.
    pub fn init(this: &dyn Element, style: Rc<DialogStyle>) {
        Table::init(this);
        let d = Self::d(this);
        let t = &d.table;
        this.base().touchable.set(Touchable::enabled);
        t.set_clip(true);

        d.title.set_ellipsis(true);
        d.title_table.add(d.title.clone()).expand_x().fill_x().min_width(0.0);
        t.add(d.title_table.clone()).grow_x().row();

        d.set_style(style);
        this.set_width(150.0);
        this.set_height(150.0);

        let me = Rc::downgrade(&this.self_ref());
        this.add_capture_listener(Rc::new(ToFront(me.clone())));

        this.add_listener(Rc::new(DragListener {
            dialog: me.clone(),
            start_x: Cell::new(0.0),
            start_y: Cell::new(0.0),
            last_x: Cell::new(0.0),
            last_y: Cell::new(0.0),
        }));

        this.set_origin_align(Align::center);
        t.defaults().pad(3.0);
        t.add(d.cont.clone()).expand().fill();
        t.row();
        t.add(d.buttons.clone()).fill_x();

        d.cont.defaults().pad(3.0);
        d.buttons.defaults().pad(3.0);

        let focus_changed = {
            let me = me.clone();
            move |event: &FocusEvent| {
                let Some(e) = me.upgrade() else { return };
                let d = Self::d(&*e);
                let Some(stage) = e.get_scene() else { return };
                let top_most = {
                    let root = stage.root();
                    let children = root.get_children();
                    children.last().is_some_and(|c| same(&**c, &*e))
                };
                if d.is_modal.get() && top_most {
                    // Dialog is top most actor.
                    let new_focused_actor = event.related();
                    if let Some(n) = new_focused_actor {
                        let is_prev = |p: &RefCell<Option<ElementRef>>| p.borrow().as_ref().is_some_and(|p| same(&*n, &**p));
                        if !n.is_descendant_of(&*e) && !(is_prev(&d.previous_keyboard_focus) || is_prev(&d.previous_scroll_focus)) {
                            event.base.cancel();
                        }
                    }
                }
            }
        };
        let focus_changed = Rc::new(focus_changed);
        let (f1, f2) = (focus_changed.clone(), focus_changed);
        let focus_listener = FocusListener {
            on_keyboard_focus_changed: Some(Box::new(move |event, _actor, focused| {
                if !focused {
                    f1(event);
                }
            })),
            on_scroll_focus_changed: Some(Box::new(move |event, _actor, focused| {
                if !focused {
                    f2(event);
                }
            })),
        };
        *d.focus_listener.borrow_mut() = Some(Rc::new(focus_listener));

        let me2 = me;
        d.shown(Rc::new(move || {
            if let Some(e) = me2.upgrade() {
                Self::d(&*e).update_scroll_focus();
            }
        }));
    }

    /// `new Dialog()`
    pub fn new_empty() -> Rc<Dialog> {
        Self::new("")
    }

    /// `new Dialog(String title)` (the scene's default `DialogStyle`)
    pub fn new(title: &str) -> Rc<Dialog> {
        Self::new_style(title, Core::scene().get_style::<DialogStyle>())
    }

    /// `new Dialog(String title, DialogStyle style)`
    pub fn new_style(title: &str, style: Rc<DialogStyle>) -> Rc<Dialog> {
        let d = new_element(Self::new_part(title, &style));
        Self::init(&*d, style);
        d
    }

    pub(crate) fn d(this: &dyn Element) -> &Dialog {
        this.find_class::<Dialog>().unwrap()
    }

    /// Replaces the overridable methods (subclasses).
    pub fn set_dialog_vt(&self, vt: &'static DialogVt) {
        self.dvt.set(vt);
    }

    fn style(&self) -> Rc<DialogStyle> {
        self.style.borrow().clone().unwrap()
    }

    /// Returns the window's style. Modifying the returned style may not have an effect until `setStyle(DialogStyle)` is
    /// called.
    pub fn get_style(&self) -> Rc<DialogStyle> {
        self.style()
    }

    pub fn set_style(&self, style: Rc<DialogStyle>) {
        *self.style.borrow_mut() = Some(style.clone());
        self.table.set_background(style.background.clone());
        //title.setStyle(new LabelStyle(style.titleFont, style.titleFontColor));
        self.self_ref().invalidate_hierarchy();
    }

    fn keep_within_stage_(&self) {
        if !self.keep_within_stage.get() {
            return;
        }
        self.self_ref().keep_in_stage();
    }

    pub fn act(this: &dyn Element, delta: f32) {
        (Table::VT.act)(this, delta);
        let d = Self::d(this);
        if this.get_scene().is_some() {
            d.keep_within_stage_();

            if d.center.get() && !d.is_movable.get() && this.get_actions().size() == 0 {
                d.center_window();
            }

            //fire resize events.
            let scene = Core::scene();
            let root = scene.root();
            if d.last_width.get() >= 0.0 && d.last_height.get() >= 0.0 && (!Mathf::equal(d.last_width.get(), root.get_width()) || !Mathf::equal(d.last_height.get(), root.get_height())) {
                this.fire(&SceneResizeEvent::new());
            }

            d.last_width.set(root.get_width());
            d.last_height.set(root.get_height());
        }
    }

    pub fn draw(this: &dyn Element) {
        let d = Self::d(this);
        let stage = this.get_scene().unwrap_or_else(|| panic!("NullPointerException: stage is null"));
        if stage.get_keyboard_focus().is_none() {
            //get top dialog in the scene and focus keyboard on that
            let children = Core::scene().root().get_children();
            let highest_dialog = children.iter().rev().find(|c| c.find_class::<Dialog>().is_some()).cloned();
            stage.set_keyboard_focus(Some(highest_dialog.unwrap_or_else(|| this.self_ref())));
        }

        let style = d.style();
        if style.stage_background.is_some() {
            let translation = this.base().translation.get();
            let mut tmp_position = Vec2::new(translation.x, translation.y);
            this.stage_to_local_coordinates(&mut tmp_position);
            let mut tmp_size = Vec2::new(stage.get_width(), stage.get_height());
            this.stage_to_local_coordinates(&mut tmp_size);
            let (x, y) = (this.x(), this.y());
            d.draw_stage_background(x + tmp_position.x, y + tmp_position.y, x + tmp_size.x, y + tmp_size.y);
        }

        (Table::VT.draw)(this);
    }

    pub fn draw_stage_background(&self, x: f32, y: f32, width: f32, height: f32) {
        let b = &self.table.widget.group.element;
        let color = b.color.get();
        Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get());
        self.style().stage_background.as_ref().unwrap().draw(x, y, width, height);
    }

    pub fn hit(this: &dyn Element, x: f32, y: f32, touchable: bool) -> Option<ElementRef> {
        let hit = (Table::VT.hit)(this, x, y, touchable);
        if hit.is_none() && Self::d(this).is_modal.get() && (!touchable || this.base().touchable.get() == Touchable::enabled) {
            return Some(this.self_ref());
        }
        hit
    }

    /// Centers the dialog in the scene.
    pub fn center_window(&self) {
        let scene = Core::scene();
        let this = self.self_ref();
        this.set_position(
            math_round_f(((scene.get_width() - scene.margin_left.get() - scene.margin_right.get()) - this.get_width()) / 2.0) as f32,
            math_round_f(((scene.get_height() - scene.margin_top.get() - scene.margin_bottom.get()) - this.get_height()) / 2.0) as f32,
        );
    }

    pub fn is_movable(&self) -> bool {
        self.is_movable.get()
    }

    pub fn set_movable(&self, is_movable: bool) {
        self.is_movable.set(is_movable);
    }

    pub fn is_modal(&self) -> bool {
        self.is_modal.get()
    }

    pub fn set_modal(&self, is_modal: bool) {
        self.is_modal.set(is_modal);
    }

    pub fn set_keep_within_stage(&self, keep_within_stage: bool) {
        self.keep_within_stage.set(keep_within_stage);
    }

    pub fn is_centered(&self) -> bool {
        self.center.get()
    }

    pub fn set_centered(&self, center: bool) {
        self.center.set(center);
    }

    pub fn is_resizable(&self) -> bool {
        self.is_resizable.get()
    }

    pub fn set_resizable(&self, is_resizable: bool) {
        self.is_resizable.set(is_resizable);
    }

    pub fn set_resize_border(&self, resize_border: i32) {
        self.resize_border.set(resize_border);
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging.get()
    }

    pub fn update_scroll_focus(&self) {
        let done = Rc::new(Cell::new(false));
        let me = Rc::downgrade(&self.self_ref());
        crate::rt::main_post::post(move || {
            let Some(e) = me.upgrade() else { return };
            let Some(group) = e.as_group() else { return };
            let done = done.clone();
            group.for_each(&mut |child| {
                if done.get() {
                    return;
                }
                if child.find_class::<ScrollPane>().is_some() {
                    Core::scene().set_scroll_focus(Some(child.clone()));
                    done.set(true);
                }
            });
        });
    }

    pub fn set_hide_action(prov: Prov<ActionRef>) {
        DEFAULT_HIDE_ACTION.with(|a| *a.borrow_mut() = prov);
    }

    pub fn set_show_action(prov: Prov<ActionRef>) {
        DEFAULT_SHOW_ACTION.with(|a| *a.borrow_mut() = prov);
    }

    fn default_show_action() -> ActionRef {
        let prov = DEFAULT_SHOW_ACTION.with(|a| a.borrow().clone());
        prov()
    }

    fn default_hide_action() -> ActionRef {
        let prov = DEFAULT_HIDE_ACTION.with(|a| a.borrow().clone());
        prov()
    }

    fn focus_listener(&self) -> EventListenerRef {
        self.focus_listener.borrow().clone().unwrap()
    }

    pub fn set_scene(this: &dyn Element, stage: Option<&Rc<Scene>>) {
        let d = Self::d(this);
        if let Some(fl) = d.focus_listener.borrow().clone() {
            if stage.is_none() {
                this.add_listener(fl);
            } else {
                this.remove_listener(&fl);
            }
        }
        (Table::VT.set_scene)(this, stage);
    }

    /// Adds a show() listener.
    pub fn shown(&self, run: Rc<dyn Fn()>) {
        self.self_ref().add_listener(Rc::new(VisibilityListener {
            on_shown: Some(Box::new(move || {
                run();
                false
            })),
            on_hidden: None,
        }));
    }

    /// Adds a hide() listener.
    pub fn hidden(&self, run: Rc<dyn Fn()>) {
        self.self_ref().add_listener(Rc::new(VisibilityListener {
            on_shown: None,
            on_hidden: Some(Box::new(move || {
                run();
                false
            })),
        }));
    }

    /// Runs the callback when this dialog is resized or hidden.
    pub fn resized_shown(&self, run: Rc<dyn Fn()>) {
        self.resized(run.clone());
        self.shown(run);
    }

    /// Adds a scene resize listener.
    pub fn resized(&self, run: Rc<dyn Fn()>) {
        self.resized_invoke(false, run);
    }

    /// Adds a scene resize listener, optionally invoking it immediately.
    pub fn resized_invoke(&self, invoke: bool, run: Rc<dyn Fn()>) {
        if invoke {
            run();
        }
        let me = Rc::downgrade(&self.self_ref());
        self.self_ref().add_listener(Rc::new(ResizeListener::new(move || {
            run();
            //refocus scrollpanes automatically after a rebuild
            if let Some(e) = me.upgrade() {
                Self::d(&*e).update_scroll_focus();
            }
        })));
    }

    /// `addCloseButton()` (virtual; no default implementation, should be implemented by subclasses)
    pub fn add_close_button(&self) {
        (self.dvt.get().add_close_button)(&*self.self_ref());
    }

    /// Adds a listener for back/escape keys to hide this dialog.
    pub fn close_on_back(&self) {
        self.close_on_back_then(Rc::new(|| {}));
    }

    /// `closeOnBack(Runnable callback)`
    pub fn close_on_back_then(&self, callback: Rc<dyn Fn()>) {
        let me = Rc::downgrade(&self.self_ref());
        self.self_ref().key_down(move |key| {
            if key == KeyCode::escape || key == KeyCode::back {
                let me = me.clone();
                crate::rt::main_post::post(move || {
                    if let Some(e) = me.upgrade() {
                        Self::d(&*e).hide();
                    }
                });
                callback();
            }
        });
    }

    pub fn is_shown(&self) -> bool {
        self.self_ref().get_scene().is_some()
    }

    /// `Packs` the dialog and adds it to the stage with custom action which can be null for instant show
    pub fn show_action(&self, stage: &Rc<Scene>, action: Option<ActionRef>) -> &Self {
        let this = self.self_ref();
        this.set_origin_align(Align::center);
        self.table.set_clip(false);
        this.set_transform(true);

        this.fire(&VisibilityEvent::new_hide(false));

        this.clear_actions();
        this.remove_capture_listener(&self.ignore_touch_down);

        *self.previous_keyboard_focus.borrow_mut() = None;
        let actor = stage.get_keyboard_focus();
        if let Some(actor) = actor {
            if !actor.is_descendant_of(&*this) {
                *self.previous_keyboard_focus.borrow_mut() = Some(actor);
            }
        }

        *self.previous_scroll_focus.borrow_mut() = None;
        let actor = stage.get_scroll_focus();
        if let Some(actor) = actor {
            if !actor.is_descendant_of(&*this) {
                *self.previous_scroll_focus.borrow_mut() = Some(actor);
            }
        }

        this.pack();
        stage.add(this.clone());
        stage.set_keyboard_focus(Some(this.clone()));
        stage.set_scroll_focus(Some(this.clone()));
        if let Some(action) = action {
            this.add_action(action);
        }
        this.pack();
        self
    }

    /// Shows this dialog if it was hidden, and vice versa.
    pub fn toggle(&self) {
        if self.is_shown() {
            self.hide();
        } else {
            self.show();
        }
    }

    /// `show()` (virtual)
    pub fn show(&self) {
        (self.dvt.get().show)(&*self.self_ref());
    }

    /// `show()` of `Dialog`.
    pub fn show_base(this: &dyn Element) {
        Self::d(this).show_scene(&Core::scene());
    }

    /// `Packs` the dialog and adds it to the stage, centered with default fadeIn action
    pub fn show_scene(&self, stage: &Rc<Scene>) -> &Self {
        self.show_action(stage, Some(Self::default_show_action()));
        self.center_window();
        self
    }

    /// Hides the dialog with the given action and then removes it from the stage.
    pub fn hide_action(&self, action: Option<ActionRef>) {
        let this = self.self_ref();
        this.fire(&VisibilityEvent::new_hide(true));

        if let Some(stage) = this.get_scene() {
            this.remove_listener(&self.focus_listener());
            let stale = |p: &RefCell<Option<ElementRef>>| p.borrow().as_ref().is_some_and(|p| p.get_scene().is_none() || !p.base().visible.get());
            if stale(&self.previous_keyboard_focus) {
                *self.previous_keyboard_focus.borrow_mut() = None;
            }
            let actor = stage.get_keyboard_focus();
            if actor.is_none_or(|a| a.is_descendant_of(&*this)) {
                stage.set_keyboard_focus(self.previous_keyboard_focus.borrow().clone());
            }

            if stale(&self.previous_scroll_focus) {
                *self.previous_scroll_focus.borrow_mut() = None;
            }
            let actor = stage.get_scroll_focus();
            if actor.is_none_or(|a| a.is_descendant_of(&*this)) {
                stage.set_scroll_focus(self.previous_scroll_focus.borrow().clone());
            }
        }
        if let Some(action) = action {
            this.add_capture_listener(self.ignore_touch_down.clone());
            this.add_action(Actions::sequence(vec![action, Actions::remove_listener(self.ignore_touch_down.clone(), true), Actions::remove()]));
        } else {
            this.remove();
        }
    }

    /// Hides the dialog. Called automatically when a button is clicked. The default implementation fades out the dialog
    /// over 400 milliseconds. (virtual)
    pub fn hide(&self) {
        (self.dvt.get().hide)(&*self.self_ref());
    }

    /// `hide()` of `Dialog`.
    pub fn hide_base(this: &dyn Element) {
        let d = Self::d(this);
        if !d.is_shown() {
            return;
        }
        this.set_origin_align(Align::center);
        d.table.set_clip(false);
        this.set_transform(true);

        d.hide_action(Some(Self::default_hide_action()));
    }
}

crate::impl_element!(Dialog, table, Dialog::VT);

impl std::ops::Deref for Dialog {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}
