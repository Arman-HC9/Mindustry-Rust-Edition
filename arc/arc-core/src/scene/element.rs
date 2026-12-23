// port of: Arc-160.8/arc-core/src/arc/scene/Element.java

//! The base of the scene graph: an element has a position, rectangular size, origin, scale, rotation, and color. Its
//! position is relative to its parent. It can receive events, run actions and be laid out.
//!
//! Port notes (the scene graph design):
//! - Elements are shared and mutated through any reference, like Java objects: an element is an `Rc<dyn Element>`
//!   ([`ElementRef`]) and every method takes `&self` (fields are `Cell`/`RefCell`). Create elements with [`new_element`], which
//!   records the element's own weak reference (`this`). The parent link is weak; a group owns its children.
//! - Java inheritance: each class is a struct that embeds its superclass struct (`Group { element: BaseElement, .. }`), and
//!   the overridable methods go through a per-class table of function pointers, [`ElementVt`], built as a `const` from the
//!   superclass table (`ElementVt { draw: Self::draw, ..BaseElement::VT }`). A virtual call (`this.layout()`) always uses the
//!   table of the outermost object, a `super.m()` call is a direct call to the superclass function. Those functions take
//!   `this: &dyn Element` (the whole object) and reach their own part with [`find_class`](dyn Element::find_class).
//! - The Java class `Element` is [`BaseElement`]; `Element` is the trait every element implements (see [`impl_element!`]).
//! - Java interfaces implemented by elements (`Disableable`, `Cullable`) are optional entries of the table.
//! - Element identity (Java `==`) is the address of the [`BaseElement`] (see [`same`]).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::action::ActionRef;
use super::actions::actions::Actions;
use super::event::change_listener::{ChangeEvent, ChangeListener};
use super::event::click_listener::{ClickListener, ClickListenerT};
use super::event::event_listener::{same_listener, EventListener, EventListenerRef};
use super::event::input_event::{InputEvent, InputEventType};
use super::event::input_listener::InputListener;
use super::event::scene_event::SceneEvent;
use super::event::touchable::Touchable;
use super::group::Group;
use super::scene::Scene;
use crate::core::Core;
use crate::func::boolp::Boolp;
use crate::func::prov::Prov;
use crate::graphics::color::Color;
use crate::graphics::g2d::batch::Runnable;
use crate::graphics::g2d::scissor_stack::ScissorStack;
use crate::input::key_code::KeyCode;
use crate::math::geom::rect::Rect;
use crate::math::geom::vec2::Vec2;
use crate::math::mathf;
use crate::rt::fdlibm;
use crate::struct_::delayed_removal_seq::DelayedRemovalSeq;
use crate::struct_::seq::Seq;
use crate::util::align::Align;

/// A shared element reference.
pub type ElementRef = Rc<dyn Element>;

/// A shared rectangle (Java `Rect` references shared between elements, like culling areas).
pub type RectRef = Rc<RefCell<Rect>>;

/// A closure over an element (`draw` of anonymous elements).
pub type ElementFn = Box<dyn Fn(&dyn Element)>;
/// A closure over an element and a delta (`act` of anonymous elements).
pub type ElementActFn = Box<dyn Fn(&dyn Element, f32)>;
/// The runner of `Element.clicked(...)`.
pub type ClickRunner = Rc<dyn Fn(&ElementClickListener)>;

/// The overridable methods of the element classes (Java virtual methods), see the module notes.
#[derive(Clone, Copy)]
pub struct ElementVt {
    /// `getClass().getName()`
    pub class_name: &'static str,
    pub draw: fn(&dyn Element),
    pub act: fn(&dyn Element, f32),
    pub update_visibility: fn(&dyn Element),
    pub hit: fn(&dyn Element, f32, f32, bool) -> Option<ElementRef>,
    pub remove: fn(&dyn Element) -> bool,
    pub clear: fn(&dyn Element),
    pub set_scene: fn(&dyn Element, Option<&Rc<Scene>>),
    pub size_changed: fn(&dyn Element),
    pub rotation_changed: fn(&dyn Element),
    pub get_width: fn(&dyn Element) -> f32,
    pub get_height: fn(&dyn Element) -> f32,
    pub get_rotation: fn(&dyn Element) -> f32,
    pub get_min_width: fn(&dyn Element) -> f32,
    pub get_min_height: fn(&dyn Element) -> f32,
    pub get_pref_width: fn(&dyn Element) -> f32,
    pub get_pref_height: fn(&dyn Element) -> f32,
    pub get_max_width: fn(&dyn Element) -> f32,
    pub get_max_height: fn(&dyn Element) -> f32,
    pub set_size: fn(&dyn Element, f32, f32),
    pub set_layout_enabled: fn(&dyn Element, bool),
    pub validate: fn(&dyn Element),
    pub needs_layout: fn(&dyn Element) -> bool,
    pub invalidate: fn(&dyn Element),
    pub invalidate_hierarchy: fn(&dyn Element),
    pub pack: fn(&dyn Element),
    pub set_fill_parent: fn(&dyn Element, bool),
    pub layout: fn(&dyn Element),
    pub to_string: fn(&dyn Element) -> String,
    // Group
    pub draw_children: fn(&dyn Element),
    pub children_changed: fn(&dyn Element),
    pub add_child: fn(&dyn Element, ElementRef),
    pub add_child_at: fn(&dyn Element, i32, ElementRef),
    pub add_child_before: fn(&dyn Element, &ElementRef, ElementRef),
    pub add_child_after: fn(&dyn Element, &ElementRef, ElementRef),
    pub remove_child: fn(&dyn Element, &ElementRef, bool) -> bool,
    pub clear_children: fn(&dyn Element),
    pub set_transform: fn(&dyn Element, bool),
    /// `Cullable.setCullingArea` (`None`: the class is not `Cullable`)
    pub set_culling_area: Option<fn(&dyn Element, Option<RectRef>)>,
    /// `Disableable.isDisabled` (`None`: the class is not `Disableable`)
    pub is_disabled: Option<fn(&dyn Element) -> bool>,
    /// `Disableable.setDisabled`
    pub set_disabled: Option<fn(&dyn Element, bool)>,
}

/// An element: see the module notes. Implement it with [`impl_element!`].
pub trait Element: Any {
    /// The `Element` part of this object.
    fn base(&self) -> &BaseElement;

    /// The embedded superclass part (`None` for [`BaseElement`]).
    fn super_(&self) -> Option<&dyn Element>;

    /// The class table of the outermost class.
    fn vt(&self) -> &'static ElementVt;

    fn as_any(&self) -> &dyn Any;

    /// `self` as a trait object.
    fn as_dyn(&self) -> &dyn Element;

    /// `instanceof Group`
    fn as_group(&self) -> Option<&Group> {
        self.super_().and_then(|s| s.as_group())
    }
}

/// Implements [`Element`] for a class struct whose superclass part is the field `$field`.
#[macro_export]
macro_rules! impl_element {
    ($ty:ty, $field:ident, $vt:expr) => {
        impl $crate::scene::element::Element for $ty {
            fn base(&self) -> &$crate::scene::element::BaseElement {
                $crate::scene::element::Element::base(&self.$field)
            }

            fn super_(&self) -> Option<&dyn $crate::scene::element::Element> {
                Some(&self.$field)
            }

            fn vt(&self) -> &'static $crate::scene::element::ElementVt {
                &$vt
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn as_dyn(&self) -> &dyn $crate::scene::element::Element {
                self
            }
        }
    };
}

/// Wraps a new element in an `Rc` and records its weak self reference (required by the methods that pass `this` on).
pub fn new_element<T: Element>(element: T) -> Rc<T> {
    let rc = Rc::new(element);
    let weak: Weak<dyn Element> = Rc::downgrade(&rc) as Weak<dyn Element>;
    *rc.base().self_ref.borrow_mut() = Some(weak);
    rc
}

/// Java `a == b` for elements.
pub fn same(a: &dyn Element, b: &dyn Element) -> bool {
    std::ptr::eq(a.base(), b.base())
}

/// Java `a == b` for nullable elements.
pub fn same_opt(a: Option<&dyn Element>, b: Option<&dyn Element>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => same(a, b),
        _ => false,
    }
}

/// The Java class `Element` (the data of every element).
pub struct BaseElement {
    self_ref: RefCell<Option<Weak<dyn Element>>>,
    pub color: Cell<Color>,
    pub origin_x: Cell<f32>,
    pub origin_y: Cell<f32>,
    pub scale_x: Cell<f32>,
    pub scale_y: Cell<f32>,
    pub rotation: Cell<f32>,
    pub name: RefCell<Option<String>>,
    pub fill_parent: Cell<bool>,
    pub translation: Cell<Vec2>,
    pub visible: Cell<bool>,
    pub user_object: RefCell<Option<Rc<dyn Any>>>,
    pub touchable: Cell<Touchable>,
    pub(crate) parent: RefCell<Option<Weak<dyn Element>>>,
    pub visibility: RefCell<Option<Boolp>>,
    pub touchablility: RefCell<Option<Prov<Touchable>>>,
    pub cullable: Cell<bool>,
    pub(crate) listeners: RefCell<DelayedRemovalSeq<EventListenerRef>>,
    pub(crate) capture_listeners: RefCell<DelayedRemovalSeq<EventListenerRef>>,
    actions: RefCell<Seq<ActionRef>>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    /// DO NOT modify without calling sizeChanged.
    pub(crate) width: Cell<f32>,
    pub(crate) height: Cell<f32>,
    /// Alpha value of the parent. Should be multiplied with the actor's alpha, allowing a parent's alpha to affect all children.
    pub parent_alpha: Cell<f32>,
    stage: RefCell<Option<Weak<Scene>>>,
    needs_layout: Cell<bool>,
    layout_enabled: Cell<bool>,
    pub(crate) update: RefCell<Option<Runnable>>,
}

impl Default for BaseElement {
    fn default() -> Self {
        BaseElement {
            self_ref: RefCell::new(None),
            color: Cell::new(Color::rgbaf(1.0, 1.0, 1.0, 1.0)),
            origin_x: Cell::new(0.0),
            origin_y: Cell::new(0.0),
            scale_x: Cell::new(1.0),
            scale_y: Cell::new(1.0),
            rotation: Cell::new(0.0),
            name: RefCell::new(None),
            fill_parent: Cell::new(false),
            translation: Cell::new(Vec2::new(0.0, 0.0)),
            visible: Cell::new(true),
            user_object: RefCell::new(None),
            touchable: Cell::new(Touchable::enabled),
            parent: RefCell::new(None),
            visibility: RefCell::new(None),
            touchablility: RefCell::new(None),
            cullable: Cell::new(true),
            listeners: RefCell::new(DelayedRemovalSeq::new()),
            capture_listeners: RefCell::new(DelayedRemovalSeq::new()),
            actions: RefCell::new(Seq::new()),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            width: Cell::new(0.0),
            height: Cell::new(0.0),
            parent_alpha: Cell::new(1.0),
            stage: RefCell::new(None),
            needs_layout: Cell::new(true),
            layout_enabled: Cell::new(true),
            update: RefCell::new(None),
        }
    }
}

impl BaseElement {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.Element",
        draw: Self::draw,
        act: Self::act,
        update_visibility: Self::update_visibility,
        hit: Self::hit,
        remove: Self::remove,
        clear: Self::clear,
        set_scene: Self::set_scene,
        size_changed: Self::size_changed,
        rotation_changed: Self::rotation_changed,
        get_width: Self::get_width,
        get_height: Self::get_height,
        get_rotation: Self::get_rotation,
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        get_max_width: Self::get_max_width,
        get_max_height: Self::get_max_height,
        set_size: Self::set_size,
        set_layout_enabled: Self::set_layout_enabled,
        validate: Self::validate,
        needs_layout: Self::needs_layout,
        invalidate: Self::invalidate,
        invalidate_hierarchy: Self::invalidate_hierarchy,
        pack: Self::pack,
        set_fill_parent: Self::set_fill_parent,
        layout: Self::layout,
        to_string: Self::to_string,
        draw_children: not_a_group,
        children_changed: not_a_group,
        add_child: |e, _| not_a_group(e),
        add_child_at: |e, _, _| not_a_group(e),
        add_child_before: |e, _, _| not_a_group(e),
        add_child_after: |e, _, _| not_a_group(e),
        remove_child: |e, _, _| {
            not_a_group(e);
            false
        },
        clear_children: not_a_group,
        set_transform: |e, _| not_a_group(e),
        set_culling_area: None,
        is_disabled: None,
        set_disabled: None,
    };

    pub fn new() -> Self {
        Self::default()
    }

    /// `new Element()`
    pub fn create() -> Rc<BaseElement> {
        new_element(BaseElement::new())
    }

    /// Draws the element. Does nothing by default.
    pub fn draw(this: &dyn Element) {
        this.validate();
    }

    /// Updates the actor based on time. Typically this is called each frame by `Scene#act(float)`.
    ///
    /// The default implementation calls `Action#act(float)` on each action and removes actions that are complete.
    /// @param delta Time in seconds since the last frame.
    pub fn act(this: &dyn Element, delta: f32) {
        let b = this.base();
        if b.actions.borrow().size() > 0 {
            if let Some(stage) = this.get_scene() {
                if stage.get_actions_request_rendering() {
                    Core::graphics().request_rendering();
                }
            }
            let mut i = 0;
            while i < b.actions.borrow().size() {
                let action = b.actions.borrow().get(i).clone();
                if action.act(delta) && i < b.actions.borrow().size() {
                    let current = b.actions.borrow().get(i).clone();
                    let action_index = if Rc::ptr_eq(&current, &action) { i } else { index_of_action(&b.actions.borrow(), &action) };
                    if action_index != -1 {
                        b.actions.borrow_mut().remove(action_index);
                        action.set_actor(None);
                        i -= 1;
                    }
                }
                i += 1;
            }
        }
        let touchability = b.touchablility.borrow().clone();
        if let Some(t) = touchability {
            b.touchable.set(t());
        }
        let update = b.update.borrow().clone();
        if let Some(update) = update {
            update();
        }
    }

    pub fn update_visibility(this: &dyn Element) {
        let visibility = this.base().visibility.borrow().clone();
        if let Some(v) = visibility {
            this.base().visible.set(v());
        }
    }

    /// Returns the deepest actor that contains the specified point and is `getTouchable() touchable` and `isVisible()
    /// visible`, or null if no actor was hit. The point is specified in the actor's local coordinate system (0,0 is the
    /// bottom left of the actor and width,height is the upper right).
    ///
    /// This method is used to delegate touchDown, mouse, and enter/exit events. If this method returns null, those events
    /// will not occur on this Actor.
    ///
    /// The default implementation returns this actor if the point is within this actor's bounds.
    /// @param touchable If true, the hit detection will respect the `touchable(Touchable) touchability`.
    pub fn hit(this: &dyn Element, x: f32, y: f32, touchable: bool) -> Option<ElementRef> {
        let b = this.base();
        if touchable && b.touchable.get() != Touchable::enabled {
            return None;
        }
        let t = b.translation.get();
        if x >= t.x && x < b.width.get() + t.x && y >= t.y && y < b.height.get() + t.y {
            Some(this.self_ref())
        } else {
            None
        }
    }

    /// Removes this actor from its parent, if it has a parent.
    pub fn remove(this: &dyn Element) -> bool {
        match this.parent() {
            Some(parent) => parent.remove_child_unfocus(&this.self_ref(), true),
            None => false,
        }
    }

    /// Removes all actions and listeners on this actor.
    pub fn clear(this: &dyn Element) {
        this.clear_actions();
        this.clear_listeners();
    }

    /// Called by the framework when this actor or any parent is added to a group that is in the stage.
    /// @param stage May be null if the actor or any parent is no longer in a stage.
    pub fn set_scene(this: &dyn Element, stage: Option<&Rc<Scene>>) {
        *this.base().stage.borrow_mut() = stage.map(Rc::downgrade);
    }

    /// Called when the actor's size has been changed.
    pub fn size_changed(this: &dyn Element) {
        this.invalidate();
    }

    /// Called when the actor's rotation has been changed.
    pub fn rotation_changed(_this: &dyn Element) {}

    pub fn get_width(this: &dyn Element) -> f32 {
        this.base().width.get()
    }

    pub fn get_height(this: &dyn Element) -> f32 {
        this.base().height.get()
    }

    pub fn get_rotation(this: &dyn Element) -> f32 {
        this.base().rotation.get()
    }

    pub fn get_min_width(this: &dyn Element) -> f32 {
        this.get_pref_width()
    }

    pub fn get_min_height(this: &dyn Element) -> f32 {
        this.get_pref_height()
    }

    pub fn get_pref_width(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn get_pref_height(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn get_max_width(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn get_max_height(_this: &dyn Element) -> f32 {
        0.0
    }

    /// Sets the width and height.
    pub fn set_size(this: &dyn Element, width: f32, height: f32) {
        let b = this.base();
        if b.width.get() != width || b.height.get() != height {
            b.width.set(width);
            b.height.set(height);
            this.size_changed();
        }
    }

    pub fn set_layout_enabled(this: &dyn Element, enabled: bool) {
        this.base().layout_enabled.set(enabled);
        if enabled {
            this.invalidate_hierarchy();
        }
    }

    /// Ensures the actor has been laid out. Calls `layout()` if `invalidate()` has been called since the last time
    /// `validate()` was called, or if the actor otherwise needs to be laid out. This method is usually called in
    /// `Element#draw()` by the actor itself before drawing is performed.
    pub fn validate(this: &dyn Element) {
        let b = this.base();
        if !b.layout_enabled.get() {
            return;
        }
        let parent = this.parent();
        if b.fill_parent.get() {
            if let Some(parent) = parent {
                this.set_size(parent.get_width(), parent.get_height());
            }
        }
        if !b.needs_layout.get() {
            return;
        }
        b.needs_layout.set(false);
        this.layout();
    }

    /// Returns true if the widget's layout has been `invalidate() invalidated`.
    pub fn needs_layout(this: &dyn Element) -> bool {
        this.base().needs_layout.get()
    }

    /// Invalidates this actor's layout, causing `layout()` to happen the next time `validate()` is called. This method
    /// should be called when state changes in the actor that requires a layout but does not change the minimum, preferred,
    /// maximum, or actual size of the actor (meaning it does not affect the parent actor's layout).
    pub fn invalidate(this: &dyn Element) {
        this.base().needs_layout.set(true);
    }

    /// Invalidates this actor and its ascendants, calling `invalidate()` on each. This method should be called when state
    /// changes in the actor that affects the minimum, preferred, maximum, or actual size of the actor (meaning it potentially
    /// affects the parent actor's layout).
    pub fn invalidate_hierarchy(this: &dyn Element) {
        if !this.base().layout_enabled.get() {
            return;
        }
        this.invalidate();
        if let Some(parent) = this.parent() {
            parent.invalidate_hierarchy();
        }
    }

    /// Sizes this actor to its preferred width and height, then calls `validate()`.
    ///
    /// Generally this method should not be called in an actor's constructor because it calls `layout()`, which means a
    /// subclass would have layout() called before the subclass' constructor. Instead, in constructors simply set the actor's
    /// size to `getPrefWidth()` and `getPrefHeight()`. This allows the actor to have a size at construction time for more
    /// convenient use with groups that do not layout their children.
    pub fn pack(this: &dyn Element) {
        this.set_size(this.get_pref_width(), this.get_pref_height());
        this.validate();
    }

    /// If true, this actor will be sized to the parent in `validate()`. If the parent is the stage, the actor will be sized
    /// to the stage. This method is for convenience only when the widget's parent does not set the size of its children
    /// (such as the stage).
    pub fn set_fill_parent(this: &dyn Element, fill_parent: bool) {
        this.base().fill_parent.set(fill_parent);
    }

    /// Computes and caches any information needed for drawing and, if this actor has children, positions and sizes each
    /// child, calls `invalidate()` on any each child whose width or height has changed, and calls `validate()` on each child.
    /// This method should almost never be called directly, instead `validate()` should be used.
    pub fn layout(_this: &dyn Element) {}

    /// `toString()`: the name, or the simple class name.
    pub fn to_string(this: &dyn Element) -> String {
        if let Some(name) = this.base().name.borrow().as_ref() {
            return name.clone();
        }
        let class_name = this.vt().class_name;
        match class_name.rfind('.') {
            Some(i) => class_name[i + 1..].to_string(),
            None => class_name.to_string(),
        }
    }
}

fn not_a_group(this: &dyn Element) {
    panic!("ClassCastException: {} is not a Group", this.vt().class_name);
}

fn index_of_action(actions: &Seq<ActionRef>, action: &ActionRef) -> i32 {
    actions.iter().position(|a| Rc::ptr_eq(a, action)).map_or(-1, |i| i as i32)
}

impl Element for BaseElement {
    fn base(&self) -> &BaseElement {
        self
    }

    fn super_(&self) -> Option<&dyn Element> {
        None
    }

    fn vt(&self) -> &'static ElementVt {
        &BaseElement::VT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_dyn(&self) -> &dyn Element {
        self
    }
}

/// An anonymous `new Element(){ ... }` whose `draw` (and optionally `act`) are closures.
pub struct FnElement {
    pub element: BaseElement,
    pub on_draw: RefCell<Option<ElementFn>>,
    pub on_act: RefCell<Option<ElementActFn>>,
}

impl FnElement {
    pub const VT: ElementVt = ElementVt { draw: Self::draw, act: Self::act, ..BaseElement::VT };

    /// An element whose `draw()` is `draw(this)` (without the `validate()` of `Element.draw`).
    pub fn new(draw: impl Fn(&dyn Element) + 'static) -> Rc<FnElement> {
        new_element(FnElement { element: BaseElement::new(), on_draw: RefCell::new(Some(Box::new(draw))), on_act: RefCell::new(None) })
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<FnElement>().unwrap();
        match s.on_draw.borrow().as_ref() {
            Some(f) => f(this),
            None => BaseElement::draw(this),
        }
    }

    fn act(this: &dyn Element, delta: f32) {
        let s = this.find_class::<FnElement>().unwrap();
        BaseElement::act(this, delta);
        if let Some(f) = s.on_act.borrow().as_ref() {
            f(this, delta);
        }
    }
}

crate::impl_element!(FnElement, element, FnElement::VT);

/// The methods of the Java class `Element` (and the `Group` methods reached through an element), available on every
/// element type and on `dyn Element`.
pub trait ElementExt: Element {
    // ---- class access ----

    /// The `T` part of this object (Java cast to a superclass), walking the embedded superclass parts.
    fn find_class<T: Any>(&self) -> Option<&T> {
        let mut cur: &dyn Element = self.as_dyn();
        loop {
            if let Some(t) = cur.as_any().downcast_ref::<T>() {
                return Some(t);
            }
            cur = cur.super_()?;
        }
    }

    /// `instanceof T`
    fn is<T: Any>(&self) -> bool {
        self.find_class::<T>().is_some()
    }

    /// `this` as a shared reference.
    fn self_ref(&self) -> ElementRef {
        self.base()
            .self_ref
            .borrow()
            .as_ref()
            .and_then(Weak::upgrade)
            .unwrap_or_else(|| panic!("element {} was not created with new_element", self.vt().class_name))
    }

    /// The parent group (Java `parent`).
    fn parent(&self) -> Option<ElementRef> {
        self.base().parent.borrow().as_ref().and_then(Weak::upgrade)
    }

    // ---- virtual methods ----

    fn draw(&self) {
        (self.vt().draw)(self.as_dyn())
    }

    fn act(&self, delta: f32) {
        (self.vt().act)(self.as_dyn(), delta)
    }

    fn update_visibility(&self) {
        (self.vt().update_visibility)(self.as_dyn())
    }

    fn hit(&self, x: f32, y: f32, touchable: bool) -> Option<ElementRef> {
        (self.vt().hit)(self.as_dyn(), x, y, touchable)
    }

    fn remove(&self) -> bool {
        (self.vt().remove)(self.as_dyn())
    }

    fn clear(&self) {
        (self.vt().clear)(self.as_dyn())
    }

    fn set_scene(&self, stage: Option<&Rc<Scene>>) {
        (self.vt().set_scene)(self.as_dyn(), stage)
    }

    fn size_changed(&self) {
        (self.vt().size_changed)(self.as_dyn())
    }

    fn rotation_changed(&self) {
        (self.vt().rotation_changed)(self.as_dyn())
    }

    fn get_width(&self) -> f32 {
        (self.vt().get_width)(self.as_dyn())
    }

    fn get_height(&self) -> f32 {
        (self.vt().get_height)(self.as_dyn())
    }

    fn get_rotation(&self) -> f32 {
        (self.vt().get_rotation)(self.as_dyn())
    }

    fn get_min_width(&self) -> f32 {
        (self.vt().get_min_width)(self.as_dyn())
    }

    fn get_min_height(&self) -> f32 {
        (self.vt().get_min_height)(self.as_dyn())
    }

    fn get_pref_width(&self) -> f32 {
        (self.vt().get_pref_width)(self.as_dyn())
    }

    fn get_pref_height(&self) -> f32 {
        (self.vt().get_pref_height)(self.as_dyn())
    }

    fn get_max_width(&self) -> f32 {
        (self.vt().get_max_width)(self.as_dyn())
    }

    fn get_max_height(&self) -> f32 {
        (self.vt().get_max_height)(self.as_dyn())
    }

    /// Sets the width and height.
    fn set_size(&self, width: f32, height: f32) {
        (self.vt().set_size)(self.as_dyn(), width, height)
    }

    fn set_layout_enabled(&self, enabled: bool) {
        (self.vt().set_layout_enabled)(self.as_dyn(), enabled)
    }

    fn validate(&self) {
        (self.vt().validate)(self.as_dyn())
    }

    fn needs_layout(&self) -> bool {
        (self.vt().needs_layout)(self.as_dyn())
    }

    fn invalidate(&self) {
        (self.vt().invalidate)(self.as_dyn())
    }

    fn invalidate_hierarchy(&self) {
        (self.vt().invalidate_hierarchy)(self.as_dyn())
    }

    fn pack(&self) {
        (self.vt().pack)(self.as_dyn())
    }

    fn set_fill_parent(&self, fill_parent: bool) {
        (self.vt().set_fill_parent)(self.as_dyn(), fill_parent)
    }

    fn layout(&self) {
        (self.vt().layout)(self.as_dyn())
    }

    /// `toString()`
    fn to_java_string(&self) -> String {
        (self.vt().to_string)(self.as_dyn())
    }

    /// `instanceof Disableable && isDisabled()`
    fn disabled(&self) -> bool {
        self.vt().is_disabled.is_some_and(|f| f(self.as_dyn()))
    }

    // ---- fields ----

    fn x(&self) -> f32 {
        self.base().x.get()
    }

    fn y(&self) -> f32 {
        self.base().y.get()
    }

    fn set_x(&self, x: f32) {
        self.base().x.set(x);
    }

    fn set_y(&self, y: f32) {
        self.base().y.set(y);
    }

    fn visible(&self) -> bool {
        self.base().visible.get()
    }

    fn set_visible(&self, visible: bool) {
        self.base().visible.set(visible);
    }

    fn touchable(&self) -> Touchable {
        self.base().touchable.get()
    }

    fn set_touchable(&self, touchable: Touchable) {
        self.base().touchable.set(touchable);
    }

    fn color(&self) -> Color {
        self.base().color.get()
    }

    fn name(&self) -> Option<String> {
        self.base().name.borrow().clone()
    }

    fn set_name(&self, name: Option<&str>) {
        *self.base().name.borrow_mut() = name.map(str::to_string);
    }

    /// `parentAlpha`
    fn parent_alpha(&self) -> f32 {
        self.base().parent_alpha.get()
    }

    // ---- Element methods ----

    fn has_mouse(&self) -> bool {
        let e = Core::scene().hit(Core::input().mouse_x() as f32, Core::input().mouse_y() as f32, true);
        match e {
            Some(e) => same(&*e, self.as_dyn()) || e.is_descendant_of(self.as_dyn()),
            None => false,
        }
    }

    fn has_keyboard(&self) -> bool {
        Core::scene().get_keyboard_focus().is_some_and(|f| same(&*f, self.as_dyn()))
    }

    fn has_scroll(&self) -> bool {
        Core::scene().get_scroll_focus().is_some_and(|f| same(&*f, self.as_dyn()))
    }

    fn request_keyboard(&self) {
        Core::scene().set_keyboard_focus(Some(self.self_ref()));
    }

    fn request_scroll(&self) {
        Core::scene().set_scroll_focus(Some(self.self_ref()));
    }

    /// Sets this actor as the event `SceneEvent#setTarget(Element) target` and propagates the event to this actor and
    /// ancestor actors as necessary. If this actor is not in the stage, the stage must be set before calling this method.
    ///
    /// Events are fired in 2 phases:
    /// 1. The first phase (the "capture" phase) notifies listeners on each actor starting at the root and propagating
    ///    downward to (and including) this actor.
    /// 2. The second phase notifies listeners on each actor starting at this actor and, if `SceneEvent#getBubbles()` is
    ///    true, propagating upward to the root.
    ///
    /// If the event is `SceneEvent#stop() stopped` at any time, it will not propagate to the next actor.
    /// @return true if the event was `SceneEvent#cancel() cancelled`.
    fn fire(&self, event: &dyn SceneEvent) -> bool {
        *event.base().target_actor.borrow_mut() = Some(self.self_ref());

        // Collect ancestors so event propagation is unaffected by hierarchy changes.
        let mut ancestors: Vec<ElementRef> = Vec::new();
        let mut parent = self.parent();
        while let Some(p) = parent {
            parent = p.parent();
            ancestors.push(p);
        }

        let eb = event.base();
        // Notify all parent capture listeners, starting at the root. Ancestors may stop an event before children receive it.
        for current_target in ancestors.iter().rev() {
            current_target.notify(event, true);
            if eb.stopped.get() {
                return eb.cancelled.get();
            }
        }

        // Notify the target capture listeners.
        self.notify(event, true);
        if eb.stopped.get() {
            return eb.cancelled.get();
        }

        // Notify the target listeners.
        self.notify(event, false);
        if !eb.bubbles.get() {
            return eb.cancelled.get();
        }
        if eb.stopped.get() {
            return eb.cancelled.get();
        }

        // Notify all parent listeners, starting at the target. Children may stop an event before ancestors receive it.
        for a in &ancestors {
            a.notify(event, false);
            if eb.stopped.get() {
                return eb.cancelled.get();
            }
        }
        eb.cancelled.get()
    }

    /// Notifies this actor's listeners of the event. The event is not propagated to any parents. Before notifying the
    /// listeners, this actor is set as the `SceneEvent#getListenerActor() listener actor`. The event `SceneEvent#setTarget(Element)
    /// target` must be set before calling this method. If this actor is not in the stage, the stage must be set before
    /// calling this method.
    /// @param capture If true, the capture listeners will be notified instead of the regular listeners.
    /// @return true of the event was `SceneEvent#cancel() cancelled`.
    fn notify(&self, event: &dyn SceneEvent, capture: bool) -> bool {
        let eb = event.base();
        if eb.target_actor.borrow().is_none() {
            panic!("IllegalArgumentException: The event target cannot be null.");
        }

        let b = self.base();
        let listeners = if capture { &b.capture_listeners } else { &b.listeners };
        if listeners.borrow().size() == 0 {
            return eb.cancelled.get();
        }

        *eb.listener_actor.borrow_mut() = Some(self.self_ref());
        eb.capture.set(capture);

        listeners.borrow_mut().begin();
        let n = listeners.borrow().size();
        for i in 0..n {
            let listener = listeners.borrow().get(i).clone();
            if listener.handle(event) {
                eb.handle();
                if let Some(input_event) = event.as_any().downcast_ref::<InputEvent>() {
                    if input_event.type_.get() == Some(InputEventType::touchDown) {
                        let scene = self.get_scene().unwrap_or_else(|| panic!("NullPointerException: element is not in a scene"));
                        scene.add_touch_focus(&listener, &self.self_ref(), &eb.target().unwrap(), input_event.pointer.get(), input_event.key_code.get());
                    }
                }
            }
        }
        listeners.borrow_mut().end();

        eb.cancelled.get()
    }

    /// Adds a listener which listens for drag (touch down and move) events.
    /// Results are returned in positive deltas.
    fn dragged(&self, cons: impl Fn(f32, f32) + 'static) {
        struct Dragged<F> {
            cons: F,
            last: Cell<(f32, f32)>,
        }
        impl<F: Fn(f32, f32) + 'static> InputListener for Dragged<F> {
            fn touch_dragged(&self, _event: &InputEvent, mx: f32, my: f32, pointer: i32) {
                if Core::app().is_mobile() && pointer != 0 {
                    return;
                }
                let (last_x, last_y) = self.last.get();
                (self.cons)(mx - last_x, my - last_y);
                self.last.set((mx, my));
            }

            fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32, _button: KeyCode) -> bool {
                if Core::app().is_mobile() && pointer != 0 {
                    return false;
                }
                self.last.set((x, y));
                true
            }
        }
        self.add_listener(Rc::new(Dragged { cons, last: Cell::new((0.0, 0.0)) }));
    }

    fn scrolled(&self, cons: impl Fn(f32) + 'static) {
        struct Scrolled<F>(F);
        impl<F: Fn(f32) + 'static> InputListener for Scrolled<F> {
            fn scrolled(&self, _event: &InputEvent, _x: f32, _y: f32, _amount_x: f32, amount_y: f32) -> bool {
                (self.0)(amount_y);
                true
            }
        }
        self.add_listener(Rc::new(Scrolled(cons)));
    }

    /// Add a listener to receive events that `hit(float, float, boolean) hit` this actor. See `fire(SceneEvent)`.
    fn add_listener(&self, listener: EventListenerRef) -> bool {
        let mut listeners = self.base().listeners.borrow_mut();
        if !listeners.iter().any(|l| same_listener(l, &listener)) {
            listeners.add(listener);
            return true;
        }
        false
    }

    fn remove_listener(&self, listener: &EventListenerRef) -> bool {
        remove_listener_from(&self.base().listeners, listener)
    }

    fn get_listeners(&self) -> std::cell::RefMut<'_, DelayedRemovalSeq<EventListenerRef>> {
        self.base().listeners.borrow_mut()
    }

    /// Adds a listener that is only notified during the capture phase.
    fn add_capture_listener(&self, listener: EventListenerRef) -> bool {
        let mut listeners = self.base().capture_listeners.borrow_mut();
        if !listeners.iter().any(|l| same_listener(l, &listener)) {
            listeners.add(listener);
        }
        true
    }

    fn remove_capture_listener(&self, listener: &EventListenerRef) -> bool {
        remove_listener_from(&self.base().capture_listeners, listener)
    }

    fn get_capture_listeners(&self) -> std::cell::RefMut<'_, DelayedRemovalSeq<EventListenerRef>> {
        self.base().capture_listeners.borrow_mut()
    }

    fn add_action(&self, action: ActionRef) {
        action.set_actor(Some(&self.self_ref()));
        self.base().actions.borrow_mut().add(action);

        if let Some(stage) = self.get_scene() {
            if stage.get_actions_request_rendering() {
                Core::graphics().request_rendering();
            }
        }
    }

    /// `actions(Action... actions)`: adds a sequence of the actions.
    fn actions(&self, actions: Vec<ActionRef>) {
        self.add_action(Actions::sequence(actions));
    }

    fn remove_action(&self, action: &ActionRef) {
        let index = index_of_action(&self.base().actions.borrow(), action);
        if index != -1 {
            self.base().actions.borrow_mut().remove(index);
            action.set_actor(None);
        }
    }

    fn get_actions(&self) -> std::cell::Ref<'_, Seq<ActionRef>> {
        self.base().actions.borrow()
    }

    /// Returns true if the actor has one or more actions.
    fn has_actions(&self) -> bool {
        self.base().actions.borrow().size() > 0
    }

    /// Removes all actions on this actor.
    fn clear_actions(&self) {
        let actions: Vec<ActionRef> = self.base().actions.borrow().iter().cloned().collect();
        for action in actions.iter().rev() {
            action.set_actor(None);
        }
        self.base().actions.borrow_mut().clear();
    }

    /// Removes all listeners on this actor.
    fn clear_listeners(&self) {
        self.base().listeners.borrow_mut().clear();
        self.base().capture_listeners.borrow_mut().clear();
    }

    /// Returns the stage that this actor is currently in, or null if not in a stage.
    fn get_scene(&self) -> Option<Rc<Scene>> {
        self.base().stage.borrow().as_ref().and_then(Weak::upgrade)
    }

    /// `isDescendantOf(Boolf<Element> actor)`
    fn is_descendant_of_by(&self, actor: impl Fn(&dyn Element) -> bool) -> bool {
        if actor(self.as_dyn()) {
            return true;
        }
        let mut parent = self.parent();
        while let Some(p) = parent {
            if actor(&*p) {
                return true;
            }
            parent = p.parent();
        }
        false
    }

    /// Returns true if this actor is the same as or is the descendant of the specified actor.
    fn is_descendant_of(&self, actor: &dyn Element) -> bool {
        if same(self.as_dyn(), actor) {
            return true;
        }
        let mut parent = self.parent();
        while let Some(p) = parent {
            if same(&*p, actor) {
                return true;
            }
            parent = p.parent();
        }
        false
    }

    /// Returns true if this actor is the same as or is the ascendant of the specified actor.
    fn is_ascendant_of(&self, actor: &dyn Element) -> bool {
        actor.is_descendant_of(self.as_dyn())
    }

    /// Returns true if the actor's parent is not null.
    fn has_parent(&self) -> bool {
        self.parent().is_some()
    }

    /// Returns true if input events are processed by this actor.
    fn is_touchable(&self) -> bool {
        self.base().touchable.get() == Touchable::enabled
    }

    /// Returns the X position of the specified `Align alignment`. (Java: `getX(int alignment)`)
    fn get_x_align(&self, alignment: i32) -> f32 {
        let b = self.base();
        let mut x = b.x.get();
        if (alignment & Align::right) != 0 {
            x += b.width.get();
        } else if (alignment & Align::left) == 0 {
            x += b.width.get() / 2.0;
        }
        x
    }

    /// Returns the Y position of the specified `Align alignment`. (Java: `getY(int alignment)`)
    fn get_y_align(&self, alignment: i32) -> f32 {
        let b = self.base();
        let mut y = b.y.get();
        if (alignment & Align::top) != 0 {
            y += b.height.get();
        } else if (alignment & Align::bottom) == 0 {
            y += b.height.get() / 2.0;
        }
        y
    }

    /// Sets the position of the actor's bottom left corner.
    fn set_position(&self, x: f32, y: f32) {
        let b = self.base();
        if b.x.get() != x || b.y.get() != y {
            b.x.set(x);
            b.y.set(y);
        }
    }

    /// Sets the position using the specified `Align alignment`. Note this may set the position to non-integer coordinates.
    /// (Java: `setPosition(float x, float y, int alignment)`)
    fn set_position_align(&self, mut x: f32, mut y: f32, alignment: i32) {
        let b = self.base();
        if (alignment & Align::right) != 0 {
            x -= b.width.get();
        } else if (alignment & Align::left) == 0 {
            x -= b.width.get() / 2.0;
        }

        if (alignment & Align::top) != 0 {
            y -= b.height.get();
        } else if (alignment & Align::bottom) == 0 {
            y -= b.height.get() / 2.0;
        }

        if b.x.get() != x || b.y.get() != y {
            b.x.set(x);
            b.y.set(y);
        }
    }

    /// Add x and y to current position
    fn move_by(&self, x: f32, y: f32) {
        if x != 0.0 || y != 0.0 {
            let b = self.base();
            b.x.set(b.x.get() + x);
            b.y.set(b.y.get() + y);
        }
    }

    fn set_width(&self, width: f32) {
        let b = self.base();
        if b.width.get() != width {
            b.width.set(width);
            self.size_changed();
        }
    }

    fn set_height(&self, height: f32) {
        let b = self.base();
        if b.height.get() != height {
            b.height.set(height);
            self.size_changed();
        }
    }

    /// Returns y plus height.
    fn get_top(&self) -> f32 {
        self.base().y.get() + self.base().height.get()
    }

    /// Returns x plus width.
    fn get_right(&self) -> f32 {
        self.base().x.get() + self.base().width.get()
    }

    /// `setSize(float size)`
    fn set_size1(&self, size: f32) {
        self.set_size(size, size);
    }

    /// Adds the specified size to the current size. (Java: `sizeBy(float size)`)
    fn size_by1(&self, size: f32) {
        if size != 0.0 {
            let b = self.base();
            b.width.set(b.width.get() + size);
            b.height.set(b.height.get() + size);
            self.size_changed();
        }
    }

    /// Adds the specified size to the current size.
    fn size_by(&self, width: f32, height: f32) {
        if width != 0.0 || height != 0.0 {
            let b = self.base();
            b.width.set(b.width.get() + width);
            b.height.set(b.height.get() + height);
            self.size_changed();
        }
    }

    /// Set bounds the x, y, width, and height.
    fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        let b = self.base();
        if b.x.get() != x || b.y.get() != y {
            b.x.set(x);
            b.y.set(y);
        }
        if b.width.get() != width || b.height.get() != height {
            b.width.set(width);
            b.height.set(height);
            self.size_changed();
        }
    }

    /// Sets the origin position which is relative to the actor's bottom left corner.
    fn set_origin(&self, origin_x: f32, origin_y: f32) {
        self.base().origin_x.set(origin_x);
        self.base().origin_y.set(origin_y);
    }

    /// Sets the origin position to the specified `Align alignment`. (Java: `setOrigin(int alignment)`)
    fn set_origin_align(&self, alignment: i32) {
        let b = self.base();
        if (alignment & Align::left) != 0 {
            b.origin_x.set(0.0);
        } else if (alignment & Align::right) != 0 {
            b.origin_x.set(b.width.get());
        } else {
            b.origin_x.set(b.width.get() / 2.0);
        }

        if (alignment & Align::bottom) != 0 {
            b.origin_y.set(0.0);
        } else if (alignment & Align::top) != 0 {
            b.origin_y.set(b.height.get());
        } else {
            b.origin_y.set(b.height.get() / 2.0);
        }
    }

    /// Sets the scale for both X and Y (Java: `setScale(float scaleXY)`)
    fn set_scale1(&self, scale_xy: f32) {
        self.base().scale_x.set(scale_xy);
        self.base().scale_y.set(scale_xy);
    }

    /// Sets the scale X and scale Y.
    fn set_scale(&self, scale_x: f32, scale_y: f32) {
        self.base().scale_x.set(scale_x);
        self.base().scale_y.set(scale_y);
    }

    /// Adds the specified scale to the current scale. (Java: `scaleBy(float scale)`)
    fn scale_by1(&self, scale: f32) {
        let b = self.base();
        b.scale_x.set(b.scale_x.get() + scale);
        b.scale_y.set(b.scale_y.get() + scale);
    }

    /// Adds the specified scale to the current scale.
    fn scale_by(&self, scale_x: f32, scale_y: f32) {
        let b = self.base();
        b.scale_x.set(b.scale_x.get() + scale_x);
        b.scale_y.set(b.scale_y.get() + scale_y);
    }

    fn set_rotation(&self, degrees: f32) {
        let b = self.base();
        if b.rotation.get() != degrees {
            b.rotation.set(degrees);
            self.rotation_changed();
        }
    }

    fn set_rotation_origin(&self, degrees: f32, align: i32) {
        self.set_origin_align(align);
        let b = self.base();
        if b.rotation.get() != degrees {
            b.rotation.set(degrees);
            self.rotation_changed();
        }
    }

    /// Adds the specified rotation to the current rotation.
    fn rotate_by(&self, amount_in_degrees: f32) {
        if amount_in_degrees != 0.0 {
            let b = self.base();
            b.rotation.set(b.rotation.get() + amount_in_degrees);
            self.rotation_changed();
        }
    }

    /// `setColor(float r, float g, float b, float a)`
    fn set_color_rgba(&self, r: f32, g: f32, b: f32, a: f32) {
        let mut c = self.base().color.get();
        c.set(r, g, b, a);
        self.base().color.set(c);
    }

    /// `setColor(Color color)`
    fn set_color(&self, color: &Color) {
        let mut c = self.base().color.get();
        c.set_color(color);
        self.base().color.set(c);
    }

    /// Changes `color` in place (Java code mutating the public final `color`).
    fn color_mut(&self, f: impl FnOnce(&mut Color)) {
        let mut c = self.base().color.get();
        f(&mut c);
        self.base().color.set(c);
    }

    /// Changes the z-order for this actor so it is in front of all siblings.
    fn to_front(&self) {
        self.set_z_index(i32::MAX);
    }

    /// Changes the z-order for this actor so it is in back of all siblings.
    fn to_back(&self) {
        self.set_z_index(0);
    }

    /// Returns the z-index of this actor.
    fn get_z_index(&self) -> i32 {
        match self.parent() {
            None => -1,
            Some(parent) => parent.as_group().unwrap().index_of_child(self.as_dyn()),
        }
    }

    /// Sets the z-index of this actor. The z-index is the index into the parent's `Group#getChildren() children`, where a
    /// lower index is below a higher index. Setting a z-index higher than the number of children will move the child to the
    /// front. Setting a z-index less than zero is invalid.
    fn set_z_index(&self, mut index: i32) {
        if index < 0 {
            panic!("IllegalArgumentException: ZIndex cannot be < 0.");
        }
        let Some(parent) = self.parent() else { return };
        let group = parent.as_group().unwrap();
        let mut children = group.children.borrow_mut();
        if children.size() == 1 {
            return;
        }
        index = index.min(children.size() - 1);
        if same(&**children.get(index), self.as_dyn()) {
            return;
        }
        let Some(pos) = children.iter().position(|c| same(&**c, self.as_dyn())) else { return };
        let me = children.remove(pos as i32);
        children.insert(index, me);
    }

    /// Calls `clipBegin(float, float, float, float)` to clip this actor's bounds. (Java: `clipBegin()`)
    fn clip_begin0(&self) -> bool {
        let b = self.base();
        self.clip_begin(b.x.get(), b.y.get(), b.width.get(), b.height.get())
    }

    /// Clips the specified screen aligned rectangle, specified relative to the transform matrix of the stage's Batch. The
    /// transform matrix and the stage's camera must not have rotational components. Calling this method must be followed by
    /// a call to `clipEnd()` if true is returned.
    /// @return false if the clipping area is zero and no drawing should occur.
    fn clip_begin(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        if width <= 0.0 || height <= 0.0 {
            return false;
        }
        let table_bounds = Rect::new(x, y, width, height);
        let stage = self.get_scene().unwrap_or_else(|| panic!("NullPointerException: element is not in a scene"));
        let mut scissor_bounds = Rect::default();
        stage.calculate_scissors(&table_bounds, &mut scissor_bounds);
        ScissorStack::push(&mut scissor_bounds)
    }

    /// Ends clipping begun by `clipBegin(float, float, float, float)`.
    fn clip_end(&self) {
        ScissorStack::pop();
    }

    /// Transforms the specified point in screen coordinates to the actor's local coordinate system.
    fn screen_to_local_coordinates<'a>(&self, screen_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let Some(stage) = self.get_scene() else { return screen_coords };
        stage.screen_to_stage_coordinates(screen_coords);
        self.stage_to_local_coordinates(screen_coords)
    }

    /// Transforms the specified point in the stage's coordinates to the actor's local coordinate system.
    fn stage_to_local_coordinates<'a>(&self, stage_coords: &'a mut Vec2) -> &'a mut Vec2 {
        if let Some(parent) = self.parent() {
            parent.stage_to_local_coordinates(stage_coords);
        }
        self.parent_to_local_coordinates(stage_coords);
        stage_coords
    }

    /// Transforms the specified point in the actor's coordinates to be in the stage's coordinates.
    fn local_to_stage_coordinates<'a>(&self, local_coords: &'a mut Vec2) -> &'a mut Vec2 {
        self.local_to_ascendant_coordinates(None, local_coords)
    }

    /// Transforms the specified point in the actor's coordinates to be in the parent's coordinates.
    fn local_to_parent_coordinates<'a>(&self, local_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let b = self.base();
        let rotation = -b.rotation.get();
        let scale_x = b.scale_x.get();
        let scale_y = b.scale_y.get();
        let t = b.translation.get();
        let x = b.x.get() + t.x;
        let y = b.y.get() + t.y;
        if rotation == 0.0 {
            if scale_x == 1.0 && scale_y == 1.0 {
                local_coords.x += x;
                local_coords.y += y;
            } else {
                let origin_x = b.origin_x.get();
                let origin_y = b.origin_y.get();
                local_coords.x = (local_coords.x - origin_x) * scale_x + origin_x + x;
                local_coords.y = (local_coords.y - origin_y) * scale_y + origin_y + y;
            }
        } else {
            let cos = fdlibm::cos((rotation * mathf::degRad) as f64) as f32;
            let sin = fdlibm::sin((rotation * mathf::degRad) as f64) as f32;
            let origin_x = b.origin_x.get();
            let origin_y = b.origin_y.get();
            let tox = (local_coords.x - origin_x) * scale_x;
            let toy = (local_coords.y - origin_y) * scale_y;
            local_coords.x = (tox * cos + toy * sin) + origin_x + x;
            local_coords.y = (tox * -sin + toy * cos) + origin_y + y;
        }
        local_coords
    }

    /// Converts coordinates for this actor to those of a parent actor. The ascendant does not need to be a direct parent.
    fn local_to_ascendant_coordinates<'a>(&self, ascendant: Option<&dyn Element>, local_coords: &'a mut Vec2) -> &'a mut Vec2 {
        self.local_to_parent_coordinates(local_coords);
        let mut actor = self.parent();
        while let Some(a) = actor {
            if ascendant.is_some_and(|asc| same(&*a, asc)) {
                break;
            }
            a.local_to_parent_coordinates(local_coords);
            actor = a.parent();
        }
        local_coords
    }

    /// Converts the coordinates given in the parent's coordinate system to this actor's coordinate system.
    fn parent_to_local_coordinates<'a>(&self, parent_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let b = self.base();
        let rotation = b.rotation.get();
        let scale_x = b.scale_x.get();
        let scale_y = b.scale_y.get();
        let t = b.translation.get();
        let child_x = b.x.get() + t.x;
        let child_y = b.y.get() + t.y;
        if rotation == 0.0 {
            if scale_x == 1.0 && scale_y == 1.0 {
                parent_coords.x -= child_x;
                parent_coords.y -= child_y;
            } else {
                let origin_x = b.origin_x.get();
                let origin_y = b.origin_y.get();
                parent_coords.x = (parent_coords.x - child_x - origin_x) / scale_x + origin_x;
                parent_coords.y = (parent_coords.y - child_y - origin_y) / scale_y + origin_y;
            }
        } else {
            let cos = fdlibm::cos((rotation * mathf::degRad) as f64) as f32;
            let sin = fdlibm::sin((rotation * mathf::degRad) as f64) as f32;
            let origin_x = b.origin_x.get();
            let origin_y = b.origin_y.get();
            let tox = parent_coords.x - child_x - origin_x;
            let toy = parent_coords.y - child_y - origin_y;
            parent_coords.x = (tox * cos + toy * sin) / scale_x + origin_x;
            parent_coords.y = (tox * -sin + toy * cos) / scale_y + origin_y;
        }
        parent_coords
    }

    fn keep_in_stage(&self) {
        let Some(stage) = self.get_scene() else { return };

        let camera = stage.get_camera();
        let position = camera.borrow().position;
        let parent_width = stage.get_width();
        let parent_height = stage.get_height();
        if self.get_x_align(Align::right) - position.x > parent_width / 2.0 {
            self.set_position_align(position.x + parent_width / 2.0, self.get_y_align(Align::right), Align::right);
        }
        if self.get_x_align(Align::left) - position.x < -parent_width / 2.0 {
            self.set_position_align(position.x - parent_width / 2.0, self.get_y_align(Align::left), Align::left);
        }
        if self.get_y_align(Align::top) - position.y > parent_height / 2.0 {
            self.set_position_align(self.get_x_align(Align::top), position.y + parent_height / 2.0, Align::top);
        }
        if self.get_y_align(Align::bottom) - position.y < -parent_height / 2.0 {
            self.set_position_align(self.get_x_align(Align::bottom), position.y - parent_height / 2.0, Align::bottom);
        }
    }

    fn set_translation(&self, x: f32, y: f32) {
        self.base().translation.set(Vec2::new(x, y));
    }

    /// `keyDown(KeyCode key, Runnable l)`
    fn key_down_key(&self, key: KeyCode, l: Runnable) {
        self.key_down(move |pressed| {
            if pressed == key {
                l();
            }
        });
    }

    /// Adds a keydown input listener. (Java: `keyDown(Cons<KeyCode> cons)`)
    fn key_down(&self, cons: impl Fn(KeyCode) + 'static) {
        struct KeyDown<F>(F);
        impl<F: Fn(KeyCode) + 'static> InputListener for KeyDown<F> {
            fn key_down(&self, _event: &InputEvent, keycode: KeyCode) -> bool {
                (self.0)(keycode);
                true
            }
        }
        self.add_listener(Rc::new(KeyDown(cons)));
    }

    /// Fakes a click event on all ClickListeners.
    fn fire_click(&self) {
        let listeners: Vec<EventListenerRef> = self.base().listeners.borrow().iter().cloned().collect();
        for listener in listeners {
            if let Some(click) = listener.as_click_listener() {
                click.clicked(&InputEvent::new(), -1.0, -1.0);
            }
        }
    }

    /// Adds a click listener. (Java: `clicked(Runnable r)`)
    fn clicked(&self, r: Runnable) -> Rc<ElementClickListener> {
        self.clicked_button(KeyCode::mouseLeft, r)
    }

    /// Adds a click listener. (Java: `clicked(KeyCode button, Runnable r)`)
    fn clicked_button(&self, button: KeyCode, r: Runnable) -> Rc<ElementClickListener> {
        self.clicked_tweak(move |l| l.set_button(Some(button)), r)
    }

    /// Adds a click listener. (Java: `clicked(Cons<ClickListener> tweaker, Runnable r)`)
    fn clicked_tweak(&self, tweaker: impl FnOnce(&ClickListener), r: Runnable) -> Rc<ElementClickListener> {
        self.clicked_tweak_cons(tweaker, Some(Rc::new(move |_: &ElementClickListener| r())))
    }

    /// `clicked(Cons<ClickListener> tweaker, Cons<ClickListener> runner)`
    fn clicked_tweak_cons(&self, tweaker: impl FnOnce(&ClickListener), runner: Option<ClickRunner>) -> Rc<ElementClickListener> {
        let click = Rc::new(ElementClickListener { click: ClickListener::new(), elem: Rc::downgrade(&self.self_ref()), runner });
        self.add_listener(click.clone());
        tweaker(&click.click);
        click
    }

    /// Adds a touch listener.
    fn tapped(&self, r: Runnable) -> EventListenerRef {
        struct Tapped(Runnable);
        impl InputListener for Tapped {
            fn touch_down(&self, event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
                (self.0)();
                event.base.stop();
                true
            }
        }
        let result = Rc::new(Tapped(r));
        self.add_listener(result.clone());
        result
    }

    /// Adds a hover/mouse enter listener.
    fn hovered(&self, r: Runnable) {
        struct Hovered(Runnable);
        impl InputListener for Hovered {
            fn enter(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _from_actor: Option<&ElementRef>) {
                (self.0)();
            }
        }
        self.add_listener(Rc::new(Hovered(r)));
    }

    /// Adds a hover/mouse exit listener.
    fn exited(&self, r: Runnable) {
        struct Exited(Runnable);
        impl InputListener for Exited {
            fn exit(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _to_actor: Option<&ElementRef>) {
                (self.0)();
            }
        }
        self.add_listener(Rc::new(Exited(r)));
    }

    /// Adds a mouse up listener.
    fn released(&self, r: Runnable) {
        struct Released(Runnable);
        impl InputListener for Released {
            fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
                true
            }

            fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
                (self.0)();
            }
        }
        self.add_listener(Rc::new(Released(r)));
    }

    /// Fires a change event on all listeners.
    fn change(&self) {
        self.fire(&ChangeEvent::new());
    }

    /// Adds a click listener.
    fn changed(&self, r: Runnable) {
        let elem = Rc::downgrade(&self.self_ref());
        self.add_listener(Rc::new(ChangeListener::new(move |_event, _actor| {
            if !elem.upgrade().is_some_and(|e| e.disabled()) {
                r();
            }
        })));
    }

    fn update(&self, r: Runnable) -> &Self {
        *self.base().update.borrow_mut() = Some(r);
        self
    }

    /// `update(null)`
    fn update_none(&self) -> &Self {
        *self.base().update.borrow_mut() = None;
        self
    }

    fn visible_by(&self, vis: Boolp) -> &Self {
        *self.base().visibility.borrow_mut() = Some(vis);
        self
    }

    /// `touchable(Prov<Touchable> touch)`
    fn touchable_by(&self, touch: Prov<Touchable>) {
        *self.base().touchablility.borrow_mut() = Some(touch);
    }

    // ---- Group methods (panic with ClassCastException when this is not a Group) ----

    /// Adds an actor as a child of this group, removing it from its previous parent. If the actor is already a child of this
    /// group, no changes are made.
    fn add_child(&self, actor: ElementRef) {
        (self.vt().add_child)(self.as_dyn(), actor)
    }

    /// Adds an actor as a child of this group at a specific index, removing it from its previous parent. If the actor is
    /// already a child of this group, no changes are made.
    /// @param index May be greater than the number of children.
    fn add_child_at(&self, index: i32, actor: ElementRef) {
        (self.vt().add_child_at)(self.as_dyn(), index, actor)
    }

    /// Adds an actor as a child of this group immediately before another child actor, removing it from its previous parent.
    fn add_child_before(&self, actor_before: &ElementRef, actor: ElementRef) {
        (self.vt().add_child_before)(self.as_dyn(), actor_before, actor)
    }

    /// Adds an actor as a child of this group immediately after another child actor, removing it from its previous parent.
    fn add_child_after(&self, actor_after: &ElementRef, actor: ElementRef) {
        (self.vt().add_child_after)(self.as_dyn(), actor_after, actor)
    }

    /// Removes an actor from this group and unfocuses it. Calls `removeChild(Element, boolean)` with true.
    fn remove_child(&self, actor: &ElementRef) -> bool {
        self.remove_child_unfocus(actor, true)
    }

    /// Removes an actor from this group.
    /// @param unfocus If true, `Scene#unfocus(Element)` is called.
    /// @return true if the actor was removed from this group.
    fn remove_child_unfocus(&self, actor: &ElementRef, unfocus: bool) -> bool {
        (self.vt().remove_child)(self.as_dyn(), actor, unfocus)
    }

    /// Removes all actors from this group.
    fn clear_children(&self) {
        (self.vt().clear_children)(self.as_dyn())
    }

    fn draw_children(&self) {
        (self.vt().draw_children)(self.as_dyn())
    }

    fn children_changed(&self) {
        (self.vt().children_changed)(self.as_dyn())
    }

    fn set_transform(&self, transform: bool) {
        (self.vt().set_transform)(self.as_dyn(), transform)
    }

    /// `Cullable.setCullingArea` (no-op when this element is not `Cullable`)
    fn set_culling_area(&self, culling_area: Option<RectRef>) {
        if let Some(f) = self.vt().set_culling_area {
            f(self.as_dyn(), culling_area);
        }
    }

    /// Returns an ordered list of child actors in this group.
    fn get_children(&self) -> Vec<ElementRef> {
        self.as_group().map(|g| g.children.borrow().iter().cloned().collect()).unwrap_or_default()
    }
}

impl<T: Element + ?Sized> ElementExt for T {}

fn remove_listener_from(listeners: &RefCell<DelayedRemovalSeq<EventListenerRef>>, listener: &EventListenerRef) -> bool {
    let index = listeners.borrow().iter().position(|l| same_listener(l, listener));
    match index {
        Some(i) => {
            listeners.borrow_mut().remove(i as i32);
            true
        }
        None => false,
    }
}

/// The click listener added by `Element.clicked(...)`: runs the runner unless the element is disabled.
pub struct ElementClickListener {
    pub click: ClickListener,
    elem: Weak<dyn Element>,
    runner: Option<ClickRunner>,
}

impl InputListener for ElementClickListener {
    crate::click_listener_input!(all);
}

impl ClickListenerT for ElementClickListener {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &InputEvent, _x: f32, _y: f32) {
        if let Some(runner) = &self.runner {
            if !self.elem.upgrade().is_some_and(|e| e.disabled()) {
                runner(self);
            }
        }
    }
}

impl std::ops::Deref for ElementClickListener {
    type Target = ClickListener;

    fn deref(&self) -> &ClickListener {
        &self.click
    }
}

/// Upcasts a typed element reference.
pub fn as_ref<T: Element>(e: &Rc<T>) -> ElementRef {
    e.clone() as ElementRef
}

#[allow(dead_code)]
fn _assert_object_safe(_: &dyn EventListener) {}
