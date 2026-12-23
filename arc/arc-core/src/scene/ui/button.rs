// port of: Arc-160.8/arc-core/src/arc/scene/ui/Button.java

//! A button is a `Table` with a checked state and additional `ButtonStyle style` fields for pressed, unpressed, and checked.
//! Each time a button is clicked, the checked state is toggled. Being a table, a button can contain any other elements.
//!
//! The button's padding is set to the background drawable's padding when the background changes, overwriting any padding
//! set manually. Padding can still be set on the button's table cells.
//!
//! `ChangeEvent` is fired when the button is clicked. Cancelling the event will restore the checked button state to what is
//! was previously.
//!
//! The preferred size of the button is determined by the background and the button contents.
//! @author Nathan Sweet
//!
//! Port notes: construction is two-phase (`new_part`, then `init*` once the element exists); the button group link is weak.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::button_group::ButtonGroupT;
use super::layout::table::Table;
use crate::core::Core;
use crate::func::boolp::Boolp;
use crate::math::geom::vec2::Vec2;
use crate::scene::element::{new_element, Element, ElementExt, ElementVt};
use crate::scene::event::change_listener::ChangeEvent;
use crate::scene::event::click_listener::{ClickListener, ClickListenerT};
use crate::scene::event::hand_cursor_listener::HandCursorListener;
use crate::scene::event::input_event::InputEvent;
use crate::scene::event::input_listener::InputListener;
use crate::scene::event::touchable::Touchable;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;

/// The style for a button, see `Button`.
/// @author mzechner
#[derive(Clone, Default)]
pub struct ButtonStyle {
    /// Optional.
    pub up: Option<DrawableRef>,
    pub down: Option<DrawableRef>,
    pub over: Option<DrawableRef>,
    pub checked: Option<DrawableRef>,
    pub checked_over: Option<DrawableRef>,
    pub disabled: Option<DrawableRef>,
    /// Optional.
    pub pressed_offset_x: f32,
    pub pressed_offset_y: f32,
    pub unpressed_offset_x: f32,
    pub unpressed_offset_y: f32,
    pub checked_offset_x: f32,
    pub checked_offset_y: f32,
}

impl Style for ButtonStyle {}

impl ButtonStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ButtonStyle(Drawable up, Drawable down, Drawable checked)`
    pub fn new_drawables(up: Option<DrawableRef>, down: Option<DrawableRef>, checked: Option<DrawableRef>) -> Self {
        ButtonStyle { up, down, checked, ..Self::default() }
    }

    /// `ButtonStyle(ButtonStyle style)`
    pub fn copy(style: &ButtonStyle) -> Self {
        style.clone()
    }
}

/// The click listener of a button: toggles the checked state.
pub struct ButtonClickListener {
    pub click: ClickListener,
    button: Weak<dyn Element>,
}

impl InputListener for ButtonClickListener {
    crate::click_listener_input!(all);
}

impl ClickListenerT for ButtonClickListener {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &InputEvent, _x: f32, _y: f32) {
        let Some(button) = self.button.upgrade() else { return };
        if button.disabled() {
            return;
        }
        let b = Button::b(&*button);
        b.set_checked_fire(!b.is_checked.get(), true);
    }
}

/// The methods of `Button` that a subclass may override.
pub struct ButtonVt {
    /// `isPressed()`
    pub is_pressed: fn(&dyn Element) -> bool,
    /// `isOver()`
    pub is_over: fn(&dyn Element) -> bool,
}

pub struct Button {
    pub table: Table,
    /// The class table of the methods that a subclass may override.
    pub bvt: Cell<&'static ButtonVt>,
    pub(crate) is_checked: Cell<bool>,
    pub(crate) is_disabled: Cell<bool>,
    pub(crate) button_group: RefCell<Option<Weak<dyn ButtonGroupT>>>,
    pub(crate) disabled_provider: RefCell<Option<Boolp>>,
    style: RefCell<Option<Rc<ButtonStyle>>>,
    click_listener: RefCell<Option<Rc<ButtonClickListener>>>,
    programmatic_change_events: Cell<bool>,
}

impl Button {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.Button",
        act: Self::act,
        draw: Self::draw,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        is_disabled: Some(Self::is_disabled_vt),
        set_disabled: Some(Self::set_disabled_vt),
        ..Table::VT
    };

    pub const BVT: ButtonVt = ButtonVt { is_pressed: |this| Self::b(this).click().click.is_visual_pressed(), is_over: |this| Self::b(this).click().click.is_over() };

    /// The fields of a new button.
    pub fn new_part() -> Button {
        Button {
            table: Table::new(),
            bvt: Cell::new(&Self::BVT),
            is_checked: Cell::new(false),
            is_disabled: Cell::new(false),
            button_group: RefCell::new(None),
            disabled_provider: RefCell::new(None),
            style: RefCell::new(None),
            click_listener: RefCell::new(None),
            programmatic_change_events: Cell::new(false),
        }
    }

    /// The body of `Button(ButtonStyle style)`.
    pub fn init_style(this: &dyn Element, style: Rc<ButtonStyle>) {
        Table::init(this);
        Self::initialize(this);
        Self::b(this).set_style(style);
        this.set_size(this.get_pref_width(), this.get_pref_height());
    }

    /// The `initialize()` part of the constructors (for subclasses that run the rest of `Button(ButtonStyle)` with their own
    /// `setStyle` override).
    pub fn init_part(this: &dyn Element) {
        Self::initialize(this);
    }

    /// The body of `Button()` (the scene's default `ButtonStyle`).
    pub fn init(this: &dyn Element) {
        Table::init(this);
        Self::initialize(this);
        let b = Self::b(this);
        let style = Core::scene().get_style::<ButtonStyle>();
        *b.style.borrow_mut() = Some(style.clone());
        let background = b.background_for(&style);
        b.table.set_background(background);
    }

    /// `new Button(ButtonStyle style)`
    pub fn new_style(style: Rc<ButtonStyle>) -> Rc<Button> {
        let b = new_element(Button::new_part());
        Self::init_style(&*b, style);
        b
    }

    /// `new Button()`
    pub fn new() -> Rc<Button> {
        let b = new_element(Button::new_part());
        Self::init(&*b);
        b
    }

    /// `new Button(Drawable up)`
    pub fn new_up(up: Option<DrawableRef>) -> Rc<Button> {
        Self::new_style(Rc::new(ButtonStyle::new_drawables(up, None, None)))
    }

    /// `new Button(Drawable up, Drawable down)`
    pub fn new_up_down(up: Option<DrawableRef>, down: Option<DrawableRef>) -> Rc<Button> {
        Self::new_style(Rc::new(ButtonStyle::new_drawables(up, down, None)))
    }

    /// `new Button(Drawable up, Drawable down, Drawable checked)`
    pub fn new_up_down_checked(up: Option<DrawableRef>, down: Option<DrawableRef>, checked: Option<DrawableRef>) -> Rc<Button> {
        Self::new_style(Rc::new(ButtonStyle::new_drawables(up, down, checked)))
    }

    pub(crate) fn b(this: &dyn Element) -> &Button {
        this.find_class::<Button>().unwrap()
    }

    pub fn act(this: &dyn Element, delta: f32) {
        crate::scene::group::Group::act(this, delta);
        let provider = Self::b(this).disabled_provider.borrow().clone();
        if let Some(p) = provider {
            this.vt().set_disabled.unwrap()(this, p());
        }
    }

    fn initialize(this: &dyn Element) {
        this.base().touchable.set(Touchable::enabled);
        let click = Rc::new(ButtonClickListener { click: ClickListener::new(), button: Rc::downgrade(&this.self_ref()) });
        *Self::b(this).click_listener.borrow_mut() = Some(click.clone());
        this.add_listener(click);
        this.add_listener(Rc::new(HandCursorListener::new()));
    }

    /// `setChecked(boolean isChecked, boolean fireEvent)`
    pub(crate) fn set_checked_fire(&self, is_checked: bool, fire_event: bool) {
        if self.is_checked.get() == is_checked {
            return;
        }
        let this = self.self_ref();
        let group = self.button_group.borrow().as_ref().and_then(Weak::upgrade);
        if let Some(group) = group {
            if !group.can_check(&*this, is_checked) {
                return;
            }
        }
        self.is_checked.set(is_checked);

        if fire_event {
            let change_event = ChangeEvent::new();
            if this.fire(&change_event) {
                self.is_checked.set(!is_checked);
            }
        }
    }

    /// Toggles the checked state. This method changes the checked state, which fires a `ChangeEvent` (if programmatic change
    /// events are enabled), so can be used to simulate a button click.
    pub fn toggle(&self) {
        self.set_checked(!self.is_checked.get());
    }

    pub fn is_checked(&self) -> bool {
        self.is_checked.get()
    }

    pub fn set_checked(&self, is_checked: bool) {
        self.set_checked_fire(is_checked, self.programmatic_change_events.get());
    }

    fn click(&self) -> Rc<ButtonClickListener> {
        self.click_listener.borrow().clone().unwrap()
    }

    pub fn is_pressed(&self) -> bool {
        (self.bvt.get().is_pressed)(&*self.self_ref())
    }

    pub fn is_over(&self) -> bool {
        (self.bvt.get().is_over)(&*self.self_ref())
    }

    pub fn get_click_listener(&self) -> Rc<ButtonClickListener> {
        self.click()
    }

    pub fn is_disabled(&self) -> bool {
        self.is_disabled.get()
    }

    fn is_disabled_vt(this: &dyn Element) -> bool {
        Self::b(this).is_disabled.get()
    }

    /// `setDisabled(Boolp prov)`
    pub fn set_disabled_by(&self, prov: Option<Boolp>) {
        *self.disabled_provider.borrow_mut() = prov;
    }

    /// When true, the button will not toggle `isChecked()` when clicked and will not fire a `ChangeEvent`.
    pub fn set_disabled(&self, is_disabled: bool) {
        self.is_disabled.set(is_disabled);
    }

    fn set_disabled_vt(this: &dyn Element, is_disabled: bool) {
        Self::b(this).is_disabled.set(is_disabled);
    }

    pub fn children_pressed(&self) -> bool {
        let mut b = false;
        let input = Core::input();
        let (mx, my) = (input.mouse_x() as f32, input.mouse_y() as f32);
        if let Some(g) = self.table.as_group() {
            g.for_each(&mut |element| {
                let mut v = Vec2::new(mx, my);
                element.stage_to_local_coordinates(&mut v);
                if let Some(button) = element.find_class::<Button>() {
                    if button.click().click.is_over_element(&**element, v.x, v.y) {
                        b = true;
                    }
                }
            });
        }
        b
    }

    /// If false, `setChecked(boolean)` and `toggle()` will not fire `ChangeEvent`, event will be fired only when user
    /// clicked the button
    pub fn set_programmatic_change_events(&self, programmatic_change_events: bool) {
        self.programmatic_change_events.set(programmatic_change_events);
    }

    /// Returns the button's style. Modifying the returned style may not have an effect until `setStyle(ButtonStyle)` is
    /// called.
    pub fn get_style(&self) -> Rc<ButtonStyle> {
        self.style.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: style is null"))
    }

    fn background_for(&self, style: &ButtonStyle) -> Option<DrawableRef> {
        if self.is_pressed() && !self.is_disabled() {
            if style.down.is_none() { style.up.clone() } else { style.down.clone() }
        } else if self.is_disabled() && style.disabled.is_some() {
            style.disabled.clone()
        } else if self.is_checked.get() && style.checked.is_some() {
            if self.is_over() && style.checked_over.is_some() { style.checked_over.clone() } else { style.checked.clone() }
        } else if self.is_over() && style.over.is_some() {
            style.over.clone()
        } else {
            style.up.clone()
        }
    }

    pub fn set_style(&self, style: Rc<ButtonStyle>) {
        *self.style.borrow_mut() = Some(style.clone());
        let background = self.background_for(&style);
        self.table.set_background(background);
    }

    /// Changes the style object without refreshing anything: `getStyle().field = value` in Java.
    pub(crate) fn replace_style_object(&self, style: Rc<ButtonStyle>) {
        *self.style.borrow_mut() = Some(style);
    }

    /// @return May be null.
    pub fn get_button_group(&self) -> Option<Rc<dyn ButtonGroupT>> {
        self.button_group.borrow().as_ref().and_then(Weak::upgrade)
    }

    pub fn draw(this: &dyn Element) {
        this.validate();
        let s = Self::b(this);
        let style = s.get_style();

        let is_disabled = this.disabled();
        let is_pressed = s.is_pressed();
        let is_checked = s.is_checked();
        let is_over = s.is_over();

        let background = if is_disabled && style.disabled.is_some() {
            style.disabled.clone()
        } else if is_pressed && style.down.is_some() {
            style.down.clone()
        } else if is_checked && style.checked.is_some() {
            if style.checked_over.is_some() && is_over { style.checked_over.clone() } else { style.checked.clone() }
        } else if is_over && style.over.is_some() {
            style.over.clone()
        } else if style.up.is_some() {
            style.up.clone()
        } else {
            None
        };
        s.table.set_background(background);

        let (offset_x, offset_y) = if is_pressed && !is_disabled {
            (style.pressed_offset_x, style.pressed_offset_y)
        } else if is_checked && !is_disabled {
            (style.checked_offset_x, style.checked_offset_y)
        } else {
            (style.unpressed_offset_x, style.unpressed_offset_y)
        };

        let children = this.get_children();
        for c in &children {
            c.move_by(offset_x, offset_y);
        }
        Table::draw(this);
        for c in &this.get_children() {
            c.move_by(-offset_x, -offset_y);
        }

        if let Some(stage) = this.get_scene() {
            if stage.get_actions_request_rendering() && is_pressed != s.click().click.is_pressed() {
                Core::graphics().request_rendering();
            }
        }
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        let mut width = Table::get_pref_width(this);
        let style = Self::b(this).get_style();
        if let Some(d) = &style.up {
            width = width.max(d.get_min_width());
        }
        if let Some(d) = &style.down {
            width = width.max(d.get_min_width());
        }
        if let Some(d) = &style.checked {
            width = width.max(d.get_min_width());
        }
        width
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let mut height = Table::get_pref_height(this);
        let style = Self::b(this).get_style();
        if let Some(d) = &style.up {
            height = height.max(d.get_min_height());
        }
        if let Some(d) = &style.down {
            height = height.max(d.get_min_height());
        }
        if let Some(d) = &style.checked {
            height = height.max(d.get_min_height());
        }
        height
    }

    pub fn get_min_width(this: &dyn Element) -> f32 {
        this.get_pref_width()
    }

    pub fn get_min_height(this: &dyn Element) -> f32 {
        this.get_pref_height()
    }
}

crate::impl_element!(Button, table, Button::VT);

impl std::ops::Deref for Button {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}
