// port of: Arc-160.8/arc-core/src/arc/scene/Scene.java

//! The root of the scene graph: holds the root group, distributes input events to the elements (touch focus, keyboard and
//! scroll focus, enter/exit), acts and draws them through its viewport.
//!
//! Port notes:
//! - A scene is shared (`Rc<Scene>`, `Core.scene`) and used through `&self`: listeners call back into the scene while it is
//!   dispatching an event. To register it in an `InputMultiplexer`, wrap it in [`SceneInput`].
//! - `styleDefaults` is keyed by the Rust type of the style (`addStyle`/`getStyle` take the type parameter).
//! - `instanceof TextField`/`Dialog` checks use the Java class names of the element classes (`is_instance_of`).
//! - `registerStyles` reflects over the public `default*` fields of a style holder; Rust has no field reflection for
//!   arbitrary style types, so a style holder implements [`StyleHolder`] and lists those fields itself.

use crate::scene::element::ElementExt;
use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use super::element::{new_element, same, same_opt, BaseElement, Element, ElementRef, ElementVt};
use super::event::event_listener::{same_listener, EventListenerRef};
use super::event::focus_listener::{FocusEvent, FocusEventType};
use super::event::input_event::{InputEvent, InputEventType};
use super::event::touchable::Touchable;
use super::group::Group;
use crate::core::Core;
use crate::graphics::camera::Camera;
use crate::graphics::g2d::draw::Draw;
use crate::input::input_processor::InputProcessor;
use crate::input::key_code::KeyCode;
use crate::math::geom::rect::Rect;
use crate::math::geom::vec2::Vec2;
use crate::math::mat::Mat;
use crate::struct_::snapshot_seq::SnapshotSeq;
use crate::util::viewport::screen_viewport::ScreenViewport;
use crate::util::viewport::viewport::ViewportImpl;

const POINTERS: usize = 20;

struct TouchFocus {
    listener: EventListenerRef,
    listener_actor: ElementRef,
    target: ElementRef,
    pointer: i32,
    button: KeyCode,
}

/// The root group: its size is the scene size minus the margins.
pub struct SceneRoot {
    pub group: Group,
    scene: Weak<Scene>,
}

impl SceneRoot {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.Scene$2", get_width: Self::get_width, get_height: Self::get_height, ..Group::VT };

    fn scene(this: &dyn Element) -> Rc<Scene> {
        this.find_class::<SceneRoot>().unwrap().scene.upgrade().unwrap()
    }

    fn get_height(this: &dyn Element) -> f32 {
        let s = Self::scene(this);
        s.get_height() - s.margin_top.get() - s.margin_bottom.get()
    }

    fn get_width(this: &dyn Element) -> f32 {
        let s = Self::scene(this);
        s.get_width() - s.margin_left.get() - s.margin_right.get()
    }
}

impl Element for SceneRoot {
    fn base(&self) -> &BaseElement {
        &self.group.element
    }

    fn super_(&self) -> Option<&dyn Element> {
        Some(&self.group)
    }

    fn vt(&self) -> &'static ElementVt {
        &SceneRoot::VT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_dyn(&self) -> &dyn Element {
        self
    }
}

pub struct Scene {
    pub root: Rc<SceneRoot>,
    pub margin_left: Cell<f32>,
    pub margin_right: Cell<f32>,
    pub margin_top: Cell<f32>,
    pub margin_bottom: Cell<f32>,
    style_defaults: RefCell<HashMap<TypeId, Rc<dyn Any>>>,
    temp_coords: Cell<Vec2>,
    pointer_over_actors: RefCell<[Option<ElementRef>; POINTERS]>,
    pointer_touched: RefCell<[bool; POINTERS]>,
    pointer_screen_x: RefCell<[i32; POINTERS]>,
    pointer_screen_y: RefCell<[i32; POINTERS]>,
    touch_focuses: RefCell<SnapshotSeq<Rc<TouchFocus>>>,
    viewport: RefCell<Box<dyn ViewportImpl>>,
    mouse_screen_x: Cell<i32>,
    mouse_screen_y: Cell<i32>,
    mouse_over_element: RefCell<Option<ElementRef>>,
    keyboard_focus: RefCell<Option<ElementRef>>,
    scroll_focus: RefCell<Option<ElementRef>>,
    actions_request_rendering: Cell<bool>,
}

impl Scene {
    /// Creates a scene with a `ScreenViewport`.
    pub fn new() -> Rc<Scene> {
        let scene = Rc::new_cyclic(|weak: &Weak<Scene>| {
            let root = new_element(SceneRoot { group: Group::new(), scene: weak.clone() });
            Scene {
                root,
                margin_left: Cell::new(0.0),
                margin_right: Cell::new(0.0),
                margin_top: Cell::new(0.0),
                margin_bottom: Cell::new(0.0),
                style_defaults: RefCell::new(HashMap::new()),
                temp_coords: Cell::new(Vec2::new(0.0, 0.0)),
                pointer_over_actors: RefCell::new(Default::default()),
                pointer_touched: RefCell::new([false; POINTERS]),
                pointer_screen_x: RefCell::new([0; POINTERS]),
                pointer_screen_y: RefCell::new([0; POINTERS]),
                touch_focuses: RefCell::new(SnapshotSeq::new()),
                viewport: RefCell::new(Box::new(ScreenViewport::new())),
                mouse_screen_x: Cell::new(0),
                mouse_screen_y: Cell::new(0),
                mouse_over_element: RefCell::new(None),
                keyboard_focus: RefCell::new(None),
                scroll_focus: RefCell::new(None),
                actions_request_rendering: Cell::new(true),
            }
        });
        scene.root.base().touchable.set(Touchable::childrenOnly);
        scene.root().set_scene(Some(&scene));
        let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
        scene.viewport.borrow_mut().update(w, h, true);
        scene
    }

    /// `Scene(Viewport viewport)`
    pub fn new_viewport(viewport: Box<dyn ViewportImpl>) -> Rc<Scene> {
        let scene = Self::new();
        *scene.viewport.borrow_mut() = viewport;
        scene
    }

    /// The root group as an element.
    pub fn root(&self) -> ElementRef {
        self.root.clone()
    }

    fn root_group(&self) -> &Group {
        &self.root.group
    }

    pub fn get_style<T: Any>(&self) -> Rc<T> {
        let style = self.style_defaults.borrow().get(&TypeId::of::<T>()).cloned();
        match style {
            Some(s) => s.downcast::<T>().unwrap(),
            None => panic!("IllegalArgumentException: No default style for type: {}", simple_type_name::<T>()),
        }
    }

    pub fn has_style<T: Any>(&self) -> bool {
        self.style_defaults.borrow().contains_key(&TypeId::of::<T>())
    }

    pub fn add_style<T: Any>(&self, style: Rc<T>) {
        self.style_defaults.borrow_mut().insert(TypeId::of::<T>(), style);
    }

    /// `registerStyles(Class<?> type)` / `registerStyles(Object obj)`: adds every `default*` style of the holder.
    pub fn register_styles(&self, holder: &dyn StyleHolder) {
        for (name, type_id, style) in holder.style_fields() {
            if name.starts_with("default") {
                self.style_defaults.borrow_mut().insert(type_id, style);
            }
        }
    }

    pub fn get_hover_element(&self) -> Option<ElementRef> {
        self.mouse_over_element.borrow().clone()
    }

    pub fn has_field(&self) -> bool {
        self.get_keyboard_focus().is_some_and(|f| is_instance_of(&*f, "arc.scene.ui.TextField"))
    }

    pub fn has_mouse(&self) -> bool {
        self.get_hover_element().is_some()
    }

    /// `hasMouse(float mousex, float mousey)`
    pub fn has_mouse_at(&self, mousex: f32, mousey: f32) -> bool {
        self.hit(mousex, mousey, true).is_some()
    }

    pub fn has_dialog(&self) -> bool {
        self.get_scroll_focus().is_some_and(|f| is_instance_of(&*f, "arc.scene.ui.Dialog"))
            || self.get_keyboard_focus().is_some_and(|f| f.is_descendant_of_by(|e| is_instance_of(e, "arc.scene.ui.Dialog")))
    }

    pub fn has_keyboard(&self) -> bool {
        self.get_keyboard_focus().is_some()
    }

    pub fn has_scroll(&self) -> bool {
        self.get_scroll_focus().is_some()
    }

    /// `getDialog()`: the focused dialog element.
    pub fn get_dialog(&self) -> Option<ElementRef> {
        if let Some(f) = self.get_keyboard_focus() {
            if is_instance_of(&*f, "arc.scene.ui.Dialog") {
                return Some(f);
            }
        }
        if let Some(f) = self.get_scroll_focus() {
            if is_instance_of(&*f, "arc.scene.ui.Dialog") {
                return Some(f);
            }
        }
        None
    }

    pub fn draw(&self) {
        let camera = self.get_camera();
        camera.borrow_mut().update();

        if !self.root.base().visible.get() {
            return;
        }

        Draw::proj_camera(&camera.borrow());

        self.root().draw();
        Draw::flush();
    }

    /// Calls `act(float)` with `Graphics#getDeltaTime()`.
    pub fn act0(&self) {
        self.act(Core::graphics().get_delta_time());
    }

    /// Calls the `Element#act(float)` method on each actor in the stage. Typically called each frame. This method also fires
    /// enter and exit events.
    /// @param delta Time in seconds since the last frame.
    pub fn act(&self, delta: f32) {
        let rb = self.root.base();
        rb.y.set(self.margin_bottom.get());
        rb.x.set(self.margin_left.get());
        rb.height.set(self.get_height() - self.margin_bottom.get() - self.margin_top.get());
        rb.width.set(self.get_width() - self.margin_left.get() - self.margin_right.get());

        // Update over actors. Done in act() because actors may change position, which can fire enter/exit without an input event.
        for pointer in 0..POINTERS {
            let over_last = self.pointer_over_actors.borrow()[pointer].clone();
            // Check if pointer is gone.
            if !self.pointer_touched.borrow()[pointer] {
                if let Some(over_last) = over_last {
                    self.pointer_over_actors.borrow_mut()[pointer] = None;
                    let mut c = Vec2::new(self.pointer_screen_x.borrow()[pointer] as f32, self.pointer_screen_y.borrow()[pointer] as f32);
                    self.screen_to_stage_coordinates(&mut c);
                    self.temp_coords.set(c);
                    // Exit over last.
                    let event = InputEvent::obtain();
                    event.type_.set(Some(InputEventType::exit));
                    event.stage_x.set(c.x);
                    event.stage_y.set(c.y);
                    *event.related_actor.borrow_mut() = Some(over_last.clone());
                    event.pointer.set(pointer as i32);
                    over_last.fire(&event);
                    event.free();
                }
                continue;
            }
            // Update over actor for the pointer.
            let (sx, sy) = (self.pointer_screen_x.borrow()[pointer], self.pointer_screen_y.borrow()[pointer]);
            let over = self.fire_enter_and_exit(over_last, sx, sy, pointer as i32);
            self.pointer_over_actors.borrow_mut()[pointer] = over;
        }

        // Update over element for the mouse on the desktop.
        if Core::app().is_desktop() || Core::app().is_web() {
            let last = self.mouse_over_element.borrow().clone();
            let over = self.fire_enter_and_exit(last, self.mouse_screen_x.get(), self.mouse_screen_y.get(), -1);
            *self.mouse_over_element.borrow_mut() = over;
        } else {
            let over = self.hit(self.mouse_screen_x.get() as f32, self.mouse_screen_y.get() as f32, true);
            *self.mouse_over_element.borrow_mut() = over;
        }

        let scroll_focus = self.get_scroll_focus();
        if scroll_focus.as_ref().is_some_and(|f| !f.base().visible.get() || f.get_scene().is_none()) {
            *self.scroll_focus.borrow_mut() = None;
        }
        let keyboard_focus = self.get_keyboard_focus();
        if keyboard_focus.as_ref().is_some_and(|f| !f.base().visible.get() || f.get_scene().is_none()) {
            *self.keyboard_focus.borrow_mut() = None;
        }

        if let Some(scroll_focus) = self.get_scroll_focus() {
            let mut curr = scroll_focus;
            while let Some(parent) = curr.parent() {
                if !curr.base().visible.get() {
                    *self.scroll_focus.borrow_mut() = None;
                    break;
                }
                curr = parent;
            }
        }

        self.root().act(delta);
    }

    pub fn find(&self, name: &str) -> Option<ElementRef> {
        self.root_group().find(name)
    }

    pub fn find_visible(&self, name: &str) -> Option<ElementRef> {
        self.root_group().find_visible(name)
    }

    /// `find(Boolf<Element> pred)`
    pub fn find_by(&self, pred: &dyn Fn(&dyn Element) -> bool) -> Option<ElementRef> {
        self.root_group().find_by(pred)
    }

    fn fire_enter_and_exit(&self, over_last: Option<ElementRef>, screen_x: i32, screen_y: i32, pointer: i32) -> Option<ElementRef> {
        // Find the actor under the point.
        let mut c = Vec2::new(screen_x as f32, screen_y as f32);
        self.screen_to_stage_coordinates(&mut c);
        self.temp_coords.set(c);
        let over = self.hit(c.x, c.y, true);
        if same_opt(over.as_deref(), over_last.as_deref()) {
            return over_last;
        }

        // Exit overLast.
        if let Some(over_last) = &over_last {
            let event = InputEvent::obtain();
            event.stage_x.set(c.x);
            event.stage_y.set(c.y);
            event.pointer.set(pointer);
            event.type_.set(Some(InputEventType::exit));
            *event.related_actor.borrow_mut() = over.clone();
            over_last.fire(&event);
            event.free();
        }
        // Enter over.
        if let Some(over) = &over {
            let event = InputEvent::obtain();
            event.stage_x.set(c.x);
            event.stage_y.set(c.y);
            event.pointer.set(pointer);
            event.type_.set(Some(InputEventType::enter));
            *event.related_actor.borrow_mut() = over_last.clone();
            over.fire(&event);
            event.free();
        }
        over
    }

    /// Applies a touch down event to the stage and returns true if an actor in the scene `SceneEvent#handle() handled` the
    /// event.
    pub fn touch_down(&self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        if !self.is_inside_viewport(screen_x, screen_y) {
            return false;
        }

        let p = pointer as usize;
        self.pointer_touched.borrow_mut()[p] = true;
        self.pointer_screen_x.borrow_mut()[p] = screen_x;
        self.pointer_screen_y.borrow_mut()[p] = screen_y;

        let mut c = Vec2::new(screen_x as f32, screen_y as f32);
        self.screen_to_stage_coordinates(&mut c);
        self.temp_coords.set(c);

        let event = InputEvent::obtain();
        event.type_.set(Some(InputEventType::touchDown));
        event.stage_x.set(c.x);
        event.stage_y.set(c.y);
        event.pointer.set(pointer);
        event.key_code.set(button);

        match self.hit(c.x, c.y, true) {
            None => {
                if self.root.base().touchable.get() == Touchable::enabled {
                    self.root().fire(&event);
                }
            }
            Some(target) => {
                target.fire(&event);
            }
        }

        let handled = event.base.handled.get();
        event.free();
        handled
    }

    /// Applies a touch moved event to the stage and returns true if an actor in the scene `SceneEvent#handle() handled` the
    /// event. Only `InputListener listeners` that returned true for touchDown will receive this event.
    pub fn touch_dragged(&self, screen_x: i32, screen_y: i32, pointer: i32) -> bool {
        let p = pointer as usize;
        self.pointer_screen_x.borrow_mut()[p] = screen_x;
        self.pointer_screen_y.borrow_mut()[p] = screen_y;
        self.mouse_screen_x.set(screen_x);
        self.mouse_screen_y.set(screen_y);

        if self.touch_focuses.borrow().size() == 0 {
            return false;
        }

        let mut c = Vec2::new(screen_x as f32, screen_y as f32);
        self.screen_to_stage_coordinates(&mut c);
        self.temp_coords.set(c);

        let event = InputEvent::obtain();
        event.type_.set(Some(InputEventType::touchDragged));
        event.stage_x.set(c.x);
        event.stage_y.set(c.y);
        event.pointer.set(pointer);

        let focuses = self.touch_focuses.borrow_mut().begin();
        for focus in focuses.iter() {
            if focus.pointer != pointer {
                continue;
            }
            if !self.touch_focuses.borrow().iter().any(|f| Rc::ptr_eq(f, focus)) {
                continue; // Touch focus already gone.
            }
            *event.base.target_actor.borrow_mut() = Some(focus.target.clone());
            *event.base.listener_actor.borrow_mut() = Some(focus.listener_actor.clone());
            if focus.listener.handle(&event) {
                event.base.handle();
            }
        }
        self.touch_focuses.borrow_mut().end();

        let handled = event.base.handled.get();
        event.free();
        handled
    }

    /// Applies a touch up event to the stage and returns true if an actor in the scene `SceneEvent#handle() handled` the
    /// event. Only `InputListener listeners` that returned true for touchDown will receive this event.
    pub fn touch_up(&self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        let p = pointer as usize;
        self.pointer_touched.borrow_mut()[p] = false;
        self.pointer_screen_x.borrow_mut()[p] = screen_x;
        self.pointer_screen_y.borrow_mut()[p] = screen_y;

        if self.touch_focuses.borrow().size() == 0 {
            return false;
        }

        let mut c = Vec2::new(screen_x as f32, screen_y as f32);
        self.screen_to_stage_coordinates(&mut c);
        self.temp_coords.set(c);

        let event = InputEvent::obtain();
        event.type_.set(Some(InputEventType::touchUp));
        event.stage_x.set(c.x);
        event.stage_y.set(c.y);
        event.pointer.set(pointer);
        event.key_code.set(button);

        let focuses = self.touch_focuses.borrow_mut().begin();
        for focus in focuses.iter() {
            if focus.pointer != pointer || focus.button != button {
                continue;
            }
            if !self.remove_focus(focus) {
                continue; // Touch focus already gone.
            }
            *event.base.target_actor.borrow_mut() = Some(focus.target.clone());
            *event.base.listener_actor.borrow_mut() = Some(focus.listener_actor.clone());
            if focus.listener.handle(&event) {
                event.base.handle();
            }
        }
        self.touch_focuses.borrow_mut().end();

        let handled = event.base.handled.get();
        event.free();
        handled
    }

    fn remove_focus(&self, focus: &Rc<TouchFocus>) -> bool {
        let mut focuses = self.touch_focuses.borrow_mut();
        match focuses.iter().position(|f| Rc::ptr_eq(f, focus)) {
            Some(i) => {
                focuses.remove(i as i32);
                true
            }
            None => false,
        }
    }

    /// Applies a mouse moved event to the stage and returns true if an actor in the scene `SceneEvent#handle() handled` the
    /// event. This event only occurs on the desktop.
    pub fn mouse_moved(&self, screen_x: i32, screen_y: i32) -> bool {
        if !self.is_inside_viewport(screen_x, screen_y) {
            return false;
        }

        self.mouse_screen_x.set(screen_x);
        self.mouse_screen_y.set(screen_y);

        let mut c = Vec2::new(screen_x as f32, screen_y as f32);
        self.screen_to_stage_coordinates(&mut c);
        self.temp_coords.set(c);

        let event = InputEvent::obtain();
        event.type_.set(Some(InputEventType::mouseMoved));
        event.stage_x.set(c.x);
        event.stage_y.set(c.y);

        let target = self.hit(c.x, c.y, true).unwrap_or_else(|| self.root());
        target.fire(&event);

        let handled = event.base.handled.get();
        event.free();
        handled
    }

    /// Applies a mouse scroll event to the stage and returns true if an actor in the scene `SceneEvent#handle() handled`
    /// the event. This event only occurs on the desktop.
    pub fn scrolled(&self, amount_x: f32, amount_y: f32) -> bool {
        let target = self.get_scroll_focus().unwrap_or_else(|| self.root());

        let mut c = Vec2::new(self.mouse_screen_x.get() as f32, self.mouse_screen_y.get() as f32);
        self.screen_to_stage_coordinates(&mut c);
        self.temp_coords.set(c);

        let event = InputEvent::obtain();
        event.type_.set(Some(InputEventType::scrolled));
        event.scroll_amount_x.set(amount_x);
        event.scroll_amount_y.set(amount_y);
        event.stage_x.set(c.x);
        event.stage_y.set(c.y);
        target.fire(&event);

        let handled = event.base.handled.get();
        event.free();
        handled
    }

    fn key_event(&self, type_: InputEventType, f: impl FnOnce(&InputEvent)) -> bool {
        let target = self.get_keyboard_focus().unwrap_or_else(|| self.root());
        let event = InputEvent::obtain();
        event.type_.set(Some(type_));
        f(&event);
        target.fire(&event);
        let handled = event.base.handled.get();
        event.free();
        handled
    }

    /// Applies a key down event to the actor that has `Scene#setKeyboardFocus(Element) keyboard focus`, if any, and
    /// returns true if the event was `SceneEvent#handle() handled`.
    pub fn key_down(&self, key_code: KeyCode) -> bool {
        self.key_event(InputEventType::keyDown, |e| e.key_code.set(key_code))
    }

    /// Applies a key up event to the actor that has `Scene#setKeyboardFocus(Element) keyboard focus`, if any, and returns
    /// true if the event was `SceneEvent#handle() handled`.
    pub fn key_up(&self, key_code: KeyCode) -> bool {
        self.key_event(InputEventType::keyUp, |e| e.key_code.set(key_code))
    }

    /// Applies a key typed event to the actor that has `Scene#setKeyboardFocus(Element) keyboard focus`, if any, and
    /// returns true if the event was `SceneEvent#handle() handled`.
    pub fn key_typed(&self, character: u16) -> bool {
        self.key_event(InputEventType::keyTyped, |e| e.character.set(character))
    }

    /// Adds the listener to be notified for all touchDragged and touchUp events for the specified pointer and button. The
    /// actor will be used as the `SceneEvent#getListenerActor() listener actor` and `SceneEvent#getTarget() target`.
    pub fn add_touch_focus(&self, listener: &EventListenerRef, listener_actor: &ElementRef, target: &ElementRef, pointer: i32, button: KeyCode) {
        let focus = Rc::new(TouchFocus { listener: listener.clone(), listener_actor: listener_actor.clone(), target: target.clone(), pointer, button });
        self.touch_focuses.borrow_mut().add(focus);
    }

    /// Removes the listener from being notified for all touchDragged and touchUp events for the specified pointer and button.
    /// Note the listener may never receive a touchUp event if this method is used.
    pub fn remove_touch_focus(&self, listener: &EventListenerRef, listener_actor: &dyn Element, target: &dyn Element, pointer: i32, button: KeyCode) {
        let mut focuses = self.touch_focuses.borrow_mut();
        let mut i = focuses.size() - 1;
        while i >= 0 {
            let focus = focuses.get(i).clone();
            if same_listener(&focus.listener, listener)
                && same(&*focus.listener_actor, listener_actor)
                && same(&*focus.target, target)
                && focus.pointer == pointer
                && focus.button == button
            {
                focuses.remove(i);
            }
            i -= 1;
        }
    }

    fn cancel_event() -> InputEvent {
        let event = InputEvent::obtain();
        event.type_.set(Some(InputEventType::touchUp));
        event.stage_x.set(i32::MIN as f32);
        event.stage_y.set(i32::MIN as f32);
        event
    }

    /// Cancels touch focus for all listeners with the specified listener actor.
    /// @see #cancelTouchFocus()
    pub fn cancel_touch_focus_of(&self, actor: &dyn Element) {
        let event = Self::cancel_event();

        // Cancel all current touch focuses for the specified listener, allowing for concurrent modification, and never cancel
        // the same focus twice.
        let items = self.touch_focuses.borrow_mut().begin();
        for focus in items.iter() {
            if !same(&*focus.listener_actor, actor) {
                continue;
            }
            if !self.remove_focus(focus) {
                continue; // Touch focus already gone.
            }
            *event.base.target_actor.borrow_mut() = Some(focus.target.clone());
            *event.base.listener_actor.borrow_mut() = Some(focus.listener_actor.clone());
            event.pointer.set(focus.pointer);
            event.key_code.set(focus.button);
            focus.listener.handle(&event);
            // Cannot return TouchFocus to pool, as it may still be in use (eg if cancelTouchFocus is called from touchDragged).
        }
        self.touch_focuses.borrow_mut().end();
        event.free();
    }

    /// Sends a touchUp event to all listeners that are registered to receive touchDragged and touchUp events and removes
    /// their touch focus. This method removes all touch focus listeners, but sends a touchUp event so that the state of the
    /// listeners remains consistent (listeners typically expect to receive touchUp eventually). The location of the touchUp
    /// is `Integer#MIN_VALUE`. Listeners can use `InputEvent#isTouchFocusCancel()` to ignore this event if needed.
    pub fn cancel_touch_focus(&self) {
        self.cancel_touch_focus_except(None, None);
    }

    /// Cancels touch focus for all listeners except the specified listener.
    /// @see #cancelTouchFocus()
    pub fn cancel_touch_focus_except(&self, except_listener: Option<&EventListenerRef>, except_actor: Option<&dyn Element>) {
        let event = Self::cancel_event();

        // Cancel all current touch focuses except for the specified listener, allowing for concurrent modification, and never
        // cancel the same focus twice.
        let items = self.touch_focuses.borrow_mut().begin();
        for focus in items.iter() {
            let same_l = match except_listener {
                Some(l) => same_listener(&focus.listener, l),
                None => false,
            };
            if same_l && same_opt(Some(&*focus.listener_actor), except_actor) {
                continue;
            }
            if !self.remove_focus(focus) {
                continue; // Touch focus already gone.
            }
            *event.base.target_actor.borrow_mut() = Some(focus.target.clone());
            *event.base.listener_actor.borrow_mut() = Some(focus.listener_actor.clone());
            event.pointer.set(focus.pointer);
            event.key_code.set(focus.button);
            focus.listener.handle(&event);
            // Cannot return TouchFocus to pool, as it may still be in use (eg if cancelTouchFocus is called from touchDragged).
        }
        self.touch_focuses.borrow_mut().end();
        event.free();
    }

    /// Adds an actor to the root of the stage.
    /// Adds and returns a table. This table will fill the whole scene.
    pub fn table(&self) -> Rc<crate::scene::ui::layout::table::Table> {
        let table = crate::scene::ui::layout::table::Table::create();
        table.set_fill_parent(true);
        self.add(table.clone());
        table
    }

    /// Adds and returns a table. This table will fill the whole scene. (`table(Cons<Table> cons)`)
    pub fn table_cons(&self, cons: impl FnOnce(&Rc<crate::scene::ui::layout::table::Table>)) -> Rc<crate::scene::ui::layout::table::Table> {
        let table = crate::scene::ui::layout::table::Table::create();
        table.set_fill_parent(true);
        self.add(table.clone());
        cons(&table);
        table
    }

    /// Adds and returns a table. This table will fill the whole scene. (`table(Drawable style, Cons<Table> cons)`)
    pub fn table_style_cons(
        &self,
        style: Option<crate::scene::style::drawable::DrawableRef>,
        cons: impl FnOnce(&Rc<crate::scene::ui::layout::table::Table>),
    ) -> Rc<crate::scene::ui::layout::table::Table> {
        let table = crate::scene::ui::layout::table::Table::create_background(style);
        table.set_fill_parent(true);
        self.add(table.clone());
        cons(&table);
        table
    }

    pub fn add(&self, actor: ElementRef) {
        self.root().add_child(actor);
    }

    /// Adds an action to the root of the stage.
    pub fn add_action(&self, action: super::action::ActionRef) {
        self.root().add_action(action);
    }

    /// Returns the root's child actors.
    pub fn get_elements(&self) -> Vec<ElementRef> {
        self.root().get_children()
    }

    /// Adds a listener to the root.
    pub fn add_listener(&self, listener: EventListenerRef) -> bool {
        self.root().add_listener(listener)
    }

    /// Removes a listener from the root.
    pub fn remove_listener(&self, listener: &EventListenerRef) -> bool {
        self.root().remove_listener(listener)
    }

    /// Adds a capture listener to the root.
    pub fn add_capture_listener(&self, listener: EventListenerRef) -> bool {
        self.root().add_capture_listener(listener)
    }

    /// Removes a listener from the root.
    pub fn remove_capture_listener(&self, listener: &EventListenerRef) -> bool {
        self.root().remove_capture_listener(listener)
    }

    /// Removes the root's children, actions, and listeners.
    pub fn clear(&self) {
        self.unfocus_all();
        self.root().clear();
    }

    /// Removes the touch, keyboard, and scroll focused actors.
    pub fn unfocus_all(&self) {
        self.set_scroll_focus(None);
        self.set_keyboard_focus(None);
        self.cancel_touch_focus();
    }

    /// Removes the touch, keyboard, and scroll focus for the specified actor and any descendants.
    pub fn unfocus(&self, actor: &dyn Element) {
        self.cancel_touch_focus_of(actor);
        if self.get_scroll_focus().is_some_and(|f| f.is_descendant_of(actor)) {
            self.set_scroll_focus(None);
        }
        if self.get_keyboard_focus().is_some_and(|f| f.is_descendant_of(actor)) {
            self.set_keyboard_focus(None);
        }
    }

    fn set_focus(&self, focus: &RefCell<Option<ElementRef>>, type_: FocusEventType, actor: Option<ElementRef>) -> bool {
        if same_opt(focus.borrow().as_deref(), actor.as_deref()) {
            return true;
        }
        let event = FocusEvent::obtain();
        event.type_.set(Some(type_));
        let old_focus = focus.borrow().clone();
        if let Some(old) = &old_focus {
            event.focused.set(false);
            *event.related_actor.borrow_mut() = actor.clone();
            old.fire(&event);
        }
        let mut success = !event.base.cancelled.get();
        if success {
            *focus.borrow_mut() = actor.clone();
            if let Some(actor) = &actor {
                event.focused.set(true);
                *event.related_actor.borrow_mut() = old_focus.clone();
                actor.fire(&event);
                success = !event.base.cancelled.get();
                if !success {
                    self.set_focus(focus, type_, old_focus);
                }
            }
        }
        event.free();
        success
    }

    /// Sets the actor that will receive key events.
    /// @param actor May be null.
    /// @return true if the unfocus and focus events were not cancelled by a `FocusListener`.
    pub fn set_keyboard_focus(&self, actor: Option<ElementRef>) -> bool {
        self.set_focus(&self.keyboard_focus, FocusEventType::keyboard, actor)
    }

    /// Gets the actor that will receive key events.
    /// @return May be null.
    pub fn get_keyboard_focus(&self) -> Option<ElementRef> {
        self.keyboard_focus.borrow().clone()
    }

    /// Sets the actor that will receive scroll events.
    /// @param actor May be null.
    /// @return true if the unfocus and focus events were not cancelled by a `FocusListener`.
    pub fn set_scroll_focus(&self, actor: Option<ElementRef>) -> bool {
        self.set_focus(&self.scroll_focus, FocusEventType::scroll, actor)
    }

    /// Gets the actor that will receive scroll events.
    /// @return May be null.
    pub fn get_scroll_focus(&self) -> Option<ElementRef> {
        self.scroll_focus.borrow().clone()
    }

    pub fn get_viewport(&self) -> std::cell::RefMut<'_, Box<dyn ViewportImpl>> {
        self.viewport.borrow_mut()
    }

    pub fn set_viewport(&self, viewport: Box<dyn ViewportImpl>) {
        *self.viewport.borrow_mut() = viewport;
    }

    /// The viewport's world width.
    pub fn get_width(&self) -> f32 {
        self.viewport.borrow().viewport().get_world_width()
    }

    /// The viewport's world height.
    pub fn get_height(&self) -> f32 {
        self.viewport.borrow().viewport().get_world_height()
    }

    /// The viewport's camera.
    pub fn get_camera(&self) -> Rc<RefCell<Camera>> {
        self.viewport.borrow().viewport().get_camera()
    }

    /// Returns the `Element` at the specified location in stage coordinates. Hit testing is performed in the order the
    /// actors were inserted into the stage, last inserted actors being tested first. To get stage coordinates from screen
    /// coordinates, use `screenToStageCoordinates(Vec2)`.
    /// @param touchable If true, the hit detection will respect the `Element#setTouchable(Touchable) touchability`.
    /// @return May be null if no actor was hit.
    pub fn hit(&self, stage_x: f32, stage_y: f32, touchable: bool) -> Option<ElementRef> {
        let mut c = Vec2::new(stage_x, stage_y);
        self.root.parent_to_local_coordinates_dyn(&mut c);
        self.temp_coords.set(c);
        self.root().hit(c.x, c.y, touchable)
    }

    /// Transforms the screen coordinates to stage coordinates.
    /// @param screenCoords Input screen coordinates and output for resulting stage coordinates.
    pub fn screen_to_stage_coordinates<'a>(&self, screen_coords: &'a mut Vec2) -> &'a mut Vec2 {
        self.viewport.borrow().viewport().unproject(screen_coords);
        screen_coords
    }

    /// Transforms the stage coordinates to screen coordinates.
    /// @param stageCoords Input stage coordinates and output for resulting screen coordinates.
    pub fn stage_to_screen_coordinates<'a>(&self, stage_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let viewport = self.viewport.borrow();
        viewport.viewport().project(stage_coords);
        stage_coords.y = viewport.viewport().get_screen_height() as f32 - stage_coords.y;
        stage_coords
    }

    /// Transforms the coordinates to screen coordinates. The coordinates can be anywhere in the stage since the transform
    /// matrix describes how to convert them. The transform matrix is typically obtained from `Batch#getTransform()`
    /// during `Element#draw()`.
    pub fn to_screen_coordinates<'a>(&self, coords: &'a mut Vec2, transform_matrix: &Mat) -> &'a mut Vec2 {
        self.viewport.borrow().viewport().to_screen_coordinates(coords, transform_matrix)
    }

    /// Calculates window scissor coordinates from local coordinates using the batch's current transformation matrix.
    pub fn calculate_scissors(&self, local_rect: &Rect, scissor_rect: &mut Rect) {
        let transform_matrix = Draw::trans();
        self.viewport.borrow().viewport().calculate_scissors(&transform_matrix, local_rect, scissor_rect);
    }

    pub fn get_actions_request_rendering(&self) -> bool {
        self.actions_request_rendering.get()
    }

    /// If true, any actions executed during a call to `act()`) will result in a call to `Graphics#requestRendering()`.
    /// Widgets that animate or otherwise require additional rendering may check this setting before calling
    /// `Graphics#requestRendering()`. Default is true.
    pub fn set_actions_request_rendering(&self, actions_request_rendering: bool) {
        self.actions_request_rendering.set(actions_request_rendering);
    }

    /// Check if screen coordinates are inside the viewport's screen area.
    pub fn is_inside_viewport(&self, screen_x: i32, mut screen_y: i32) -> bool {
        let viewport = self.viewport.borrow();
        let v = viewport.viewport();
        let x0 = v.get_screen_x();
        let x1 = x0 + v.get_screen_width();
        let y0 = v.get_screen_y();
        let y1 = y0 + v.get_screen_height();
        screen_y = Core::graphics().get_height() - screen_y;
        screen_x >= x0 && screen_x < x1 && screen_y >= y0 && screen_y < y1
    }

    pub fn resize(&self, width: i32, height: i32) {
        self.viewport.borrow_mut().update(width, height, true);
    }
}

impl SceneRoot {
    fn parent_to_local_coordinates_dyn(self: &Rc<Self>, c: &mut Vec2) {
        let e: &dyn Element = &**self;
        e.parent_to_local_coordinates(c);
    }
}

/// `instanceof <class>` by Java class name: true if this element or one of its superclass parts has the class name.
pub fn is_instance_of(e: &dyn Element, class_name: &str) -> bool {
    let mut cur: Option<&dyn Element> = Some(e);
    while let Some(c) = cur {
        if c.vt().class_name == class_name {
            return true;
        }
        cur = c.super_();
    }
    false
}

fn simple_type_name<T>() -> &'static str {
    let name = std::any::type_name::<T>();
    name.rsplit("::").next().unwrap_or(name)
}

/// Registers a scene in an `InputMultiplexer` (Java: the `Scene` is itself an `InputProcessor`).
pub struct SceneInput(pub Rc<Scene>);

impl InputProcessor for SceneInput {
    fn key_down(&mut self, keycode: KeyCode) -> bool {
        self.0.key_down(keycode)
    }

    fn key_up(&mut self, keycode: KeyCode) -> bool {
        self.0.key_up(keycode)
    }

    fn key_typed(&mut self, character: u16) -> bool {
        self.0.key_typed(character)
    }

    fn touch_down(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.0.touch_down(screen_x, screen_y, pointer, button)
    }

    fn touch_up(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.0.touch_up(screen_x, screen_y, pointer, button)
    }

    fn touch_dragged(&mut self, screen_x: i32, screen_y: i32, pointer: i32) -> bool {
        self.0.touch_dragged(screen_x, screen_y, pointer)
    }

    fn mouse_moved(&mut self, screen_x: i32, screen_y: i32) -> bool {
        self.0.mouse_moved(screen_x, screen_y)
    }

    fn scrolled(&mut self, amount_x: f32, amount_y: f32) -> bool {
        self.0.scrolled(amount_x, amount_y)
    }
}

/// A holder of public style fields (Java `registerStyles` reflects over its `default*` fields): the fields in declaration
/// order, as (field name, style type, style).
pub trait StyleHolder {
    fn style_fields(&self) -> Vec<(&'static str, TypeId, Rc<dyn Any>)>;
}
