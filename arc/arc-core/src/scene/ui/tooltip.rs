// port of: Arc-160.8/arc-core/src/arc/scene/ui/Tooltip.java

//! A listener that shows a tooltip element when the mouse is over another element.
//! @author Nathan Sweet
//!
//! Port notes: the container (an anonymous `Table` subclass in Java) is a [`TooltipContainer`]; the target element is held
//! weakly by the container (the element owns this listener, a strong reference would be a cycle). `Tooltips` is a
//! thread-local singleton (`Tooltips::get_instance`). Its overridable `showAction`/`hideAction` are plain methods.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::label::Label;
use super::layout::table::Table;
use crate::core::Core;
use crate::input::key_code::KeyCode;
use crate::math::geom::vec2::Vec2;
use crate::math::interp;
use crate::scene::actions::actions::Actions;
use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::input_event::InputEvent;
use crate::scene::event::input_listener::InputListener;
use crate::scene::event::touchable::Touchable;
use crate::util::timer::{Task, Timer};

/// The container table of a tooltip (removes itself when its target leaves the scene).
pub struct TooltipContainer {
    pub table: Table,
    target_actor: RefCell<Option<Weak<dyn Element>>>,
}

impl TooltipContainer {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.Tooltip$1", act: Self::act, ..Table::VT };

    fn act(this: &dyn Element, delta: f32) {
        crate::scene::group::Group::act(this, delta);
        let c = this.find_class::<TooltipContainer>().unwrap();
        let target = c.target_actor.borrow().clone();
        if let Some(target) = target {
            if target.upgrade().is_none_or(|t| t.get_scene().is_none()) {
                this.remove();
            }
        }
    }

    /// `targetActor`
    pub fn target_actor(&self) -> Option<ElementRef> {
        self.target_actor.borrow().as_ref().and_then(|w| w.upgrade())
    }
}

crate::impl_element!(TooltipContainer, table, TooltipContainer::VT);

impl std::ops::Deref for TooltipContainer {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

pub struct Tooltip {
    me: Weak<Tooltip>,
    pub manager: Rc<Tooltips>,
    pub container: Rc<TooltipContainer>,
    pub allow_mobile: Cell<bool>,
    /// An override of `setContainerPosition` (the anonymous subclasses of Java): called instead of the default placement.
    pub container_position_hook: RefCell<Option<Rc<dyn Fn(&Tooltip, &ElementRef, f32, f32)>>>,
    pub instant: Cell<bool>,
    pub always: Cell<bool>,
    pub(crate) show: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Tooltip {
    /// `new Tooltip(Cons<Table> contents)`
    pub fn new(contents: impl FnOnce(&Table)) -> Rc<Tooltip> {
        Self::new_manager(contents, Tooltips::get_instance())
    }

    /// `new Tooltip(Cons<Table> contents, Runnable show)`
    pub fn new_show(contents: impl FnOnce(&Table), show: Rc<dyn Fn()>) -> Rc<Tooltip> {
        let t = Self::new_manager(contents, Tooltips::get_instance());
        *t.show.borrow_mut() = Some(show);
        t
    }

    /// `new Tooltip(Cons<Table> contents, Tooltips manager)`
    pub fn new_manager(contents: impl FnOnce(&Table), manager: Rc<Tooltips>) -> Rc<Tooltip> {
        let container = new_element(TooltipContainer { table: Table::new(), target_actor: RefCell::new(None) });
        Table::init(&*container);
        contents(&container.table);
        //make scale/alpha small for fade in
        let mut color = container.base().color.get();
        color.a = 0.2;
        container.base().color.set(color);
        container.set_scale1(0.05);
        container.base().touchable.set(Touchable::disabled);
        Rc::new_cyclic(|me| Tooltip { me: me.clone(), manager, container, allow_mobile: Cell::new(false), container_position_hook: RefCell::new(None), instant: Cell::new(true), always: Cell::new(false), show: RefCell::new(None) })
    }

    pub fn get_manager(&self) -> Rc<Tooltips> {
        self.manager.clone()
    }

    pub fn get_container(&self) -> Rc<TooltipContainer> {
        self.container.clone()
    }

    /// If true, this tooltip is shown without delay when hovered.
    pub fn set_instant(&self, instant: bool) {
        self.instant.set(instant);
    }

    /// If true, this tooltip is shown even when tooltips are not `Tooltips#enabled`.
    pub fn set_always(&self, always: bool) {
        self.always.set(always);
    }

    fn rc(&self) -> Rc<Tooltip> {
        self.me.upgrade().unwrap()
    }

    /// `targetActor = element` (for hooks)
    pub fn set_target_actor(&self, element: &ElementRef) {
        *self.container.target_actor.borrow_mut() = Some(Rc::downgrade(element));
    }

    fn container_ref(&self) -> ElementRef {
        self.container.clone()
    }

    /// `setContainerPosition(Element element, float x, float y)`
    pub fn set_container_position(&self, element: &ElementRef, x: f32, y: f32) {
        let hook = self.container_position_hook.borrow().clone();
        if let Some(h) = hook {
            h(self, element, x, y);
            return;
        }
        self.set_container_position_base(element, x, y);
    }

    /// `Tooltip.setContainerPosition` (the base behavior)
    pub fn set_container_position_base(&self, element: &ElementRef, x: f32, y: f32) {
        *self.container.target_actor.borrow_mut() = Some(Rc::downgrade(element));
        let Some(stage) = element.get_scene() else { return };

        let container = self.container_ref();
        container.pack();
        let (offset_x, offset_y, dist) = (self.manager.offset_x.get(), self.manager.offset_y.get(), self.manager.edge_distance.get());
        let mut point = Vec2::new(x + offset_x, y - offset_y - container.get_height());
        element.local_to_stage_coordinates(&mut point);
        if point.y < dist {
            point = Vec2::new(x + offset_x, y + offset_y);
            element.local_to_stage_coordinates(&mut point);
        }
        if point.x < dist {
            point.x = dist;
        }
        if point.x + container.get_width() > stage.get_width() - dist {
            point.x = stage.get_width() - dist - container.get_width();
        }
        if point.y + container.get_height() > stage.get_height() - dist {
            point.y = stage.get_height() - dist - container.get_height();
        }
        container.set_position(point.x, point.y);

        let mut point = Vec2::new(element.get_width() / 2.0, element.get_height() / 2.0);
        element.local_to_stage_coordinates(&mut point);
        point.x -= container.x();
        point.y -= container.y();
        container.set_origin(point.x, point.y);
    }

    pub fn show(self: &Rc<Self>, element: &ElementRef, x: f32, y: f32) {
        self.set_container_position(element, x, y);
        self.manager.enter(self);
        self.container_ref().pack();
        let show = self.show.borrow().clone();
        if let Some(show) = show {
            show();
        }
    }

    pub fn hide(self: &Rc<Self>) {
        self.manager.hide(self);
    }
}

/// The listener half of a tooltip (`Tooltip extends InputListener`): add it with `element.add_listener(tooltip)`.
impl InputListener for Tooltip {
    fn touch_down(&self, event: &InputEvent, x: f32, y: f32, _pointer: i32, _button: KeyCode) -> bool {
        let me = self.rc();
        if self.allow_mobile.get() && Core::app().is_mobile() {
            if let Some(actor) = event.base.listener() {
                me.show(&actor, x, y);
            }
        }
        if self.instant.get() {
            self.container.to_front();
            return true;
        }
        self.manager.touch_down(&me);
        true
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        //hide tooltip on touch up on mobile, since
        if Core::app().is_mobile() && self.allow_mobile.get() {
            self.rc().hide();
        }
    }

    fn mouse_moved(&self, event: &InputEvent, x: f32, y: f32) -> bool {
        if self.container.has_parent() {
            return false;
        }
        if let Some(actor) = event.base.listener() {
            self.set_container_position(&actor, x, y);
        }
        true
    }

    fn enter(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, from_actor: Option<&ElementRef>) {
        if Core::app().is_mobile() {
            return;
        }
        if (pointer != -1 || Core::input().is_touched()) && !self.allow_mobile.get() {
            return;
        }
        let Some(element) = event.base.listener() else { return };
        if let Some(from) = from_actor {
            if from.is_descendant_of(&*element) {
                return;
            }
        }
        self.rc().show(&element, x, y);
    }

    fn exit(&self, event: &InputEvent, _x: f32, _y: f32, _pointer: i32, to_actor: Option<&ElementRef>) {
        //on mobile, tooltips only hide once you stop holding.
        if self.allow_mobile.get() && Core::app().is_mobile() {
            return;
        }
        if let (Some(to), Some(listener)) = (to_actor, event.base.listener()) {
            if to.is_descendant_of(&*listener) {
                return;
            }
        }
        self.rc().hide();
    }
}

/// `Func<String, Tooltip>`
pub type TooltipProvider = Rc<dyn Fn(&str) -> Rc<Tooltip>>;

/// Keeps track of an application's tooltips.
/// @author Nathan Sweet
pub struct Tooltips {
    me: Weak<Tooltips>,
    /// Default text tooltip provider.
    pub text_provider: RefCell<TooltipProvider>,
    /// Seconds from when an element is hovered to when the tooltip is shown. Default is 2. Call `hideAll()` after
    /// changing to reset internal state.
    pub initial_time: Cell<f32>,
    /// Once a tooltip is shown, this is used instead of `initialTime`. Default is 0.
    pub subsequent_time: Cell<f32>,
    /// Seconds to use `subsequentTime`. Default is 1.5.
    pub reset_time: Cell<f32>,
    /// If false, tooltips will not be shown. Default is true.
    pub enabled: Cell<bool>,
    /// If false, tooltips will be shown without animations. Default is false.
    pub animations: Cell<bool>,
    /// The distance from the mouse position to offset the tooltip element. Default is 15,19.
    pub offset_x: Cell<f32>,
    pub offset_y: Cell<f32>,
    /// The distance from the tooltip element position to the edge of the screen where the element will be shown on the
    /// other side of the mouse cursor. Default is 7.
    pub edge_distance: Cell<f32>,
    time: Rc<Cell<f32>>,
    reset_task: Task,
    show_tooltip: Rc<RefCell<Option<Rc<Tooltip>>>>,
    show_task: Task,
}

thread_local! {
    static INSTANCE: RefCell<Option<Rc<Tooltips>>> = const { RefCell::new(None) };
}

impl Tooltips {
    fn new() -> Rc<Tooltips> {
        Rc::new_cyclic(|me: &Weak<Tooltips>| {
            let initial_time = 2.0;
            let time = Rc::new(Cell::new(initial_time));
            let show_tooltip: Rc<RefCell<Option<Rc<Tooltip>>>> = Rc::new(RefCell::new(None));
            let reset_task = {
                let me = me.clone();
                let time = time.clone();
                Task::new(move || {
                    if let Some(m) = me.upgrade() {
                        time.set(m.initial_time.get());
                    }
                })
            };
            let show_task = {
                let me = me.clone();
                Task::new(move || {
                    if let Some(m) = me.upgrade() {
                        m.run_show_task();
                    }
                })
            };
            Tooltips {
                me: me.clone(),
                text_provider: RefCell::new(Rc::new(|text: &str| {
                    let text = text.to_string();
                    Tooltip::new(move |t| {
                        t.add(Label::new(&text));
                    })
                })),
                initial_time: Cell::new(initial_time),
                subsequent_time: Cell::new(0.0),
                reset_time: Cell::new(1.5),
                enabled: Cell::new(true),
                animations: Cell::new(false),
                offset_x: Cell::new(15.0),
                offset_y: Cell::new(19.0),
                edge_distance: Cell::new(7.0),
                time,
                reset_task,
                show_tooltip,
                show_task,
            }
        })
    }

    pub fn get_instance() -> Rc<Tooltips> {
        INSTANCE.with(|i| i.borrow_mut().get_or_insert_with(Tooltips::new).clone())
    }

    fn run_show_task(&self) {
        let Some(show_tooltip) = self.show_tooltip.borrow().clone() else { return };

        let Some(stage) = show_tooltip.container.target_actor().and_then(|t| t.get_scene()) else { return };
        let container: ElementRef = show_tooltip.container.clone();
        stage.add(container.clone());
        container.to_front();
        container.clear_actions();
        self.show_action(&show_tooltip);

        if !show_tooltip.instant.get() {
            self.time.set(self.subsequent_time.get());
            self.reset_task.cancel();
        }
    }

    /// `create(String text)`
    pub fn create(&self, text: &str) -> Rc<Tooltip> {
        let provider = self.text_provider.borrow().clone();
        provider(text)
    }

    /// `create(String text, boolean mobile)`
    pub fn create_mobile(&self, text: &str, mobile: bool) -> Rc<Tooltip> {
        let result = self.create(text);
        result.allow_mobile.set(mobile);
        result
    }

    pub fn touch_down(&self, tooltip: &Rc<Tooltip>) {
        self.show_task.cancel();
        if tooltip.container.remove() {
            self.reset_task.cancel();
        }
        self.reset_task.run();
        if self.enabled.get() || tooltip.always.get() {
            *self.show_tooltip.borrow_mut() = Some(tooltip.clone());
            Timer::schedule(&self.show_task, self.time.get());
        }
    }

    pub fn enter(&self, tooltip: &Rc<Tooltip>) {
        *self.show_tooltip.borrow_mut() = Some(tooltip.clone());
        self.show_task.cancel();
        if self.enabled.get() || tooltip.always.get() {
            if self.time.get() == 0.0 || tooltip.instant.get() {
                self.show_task.run();
            } else {
                Timer::schedule(&self.show_task, self.time.get());
            }
        }
    }

    pub fn hide(&self, tooltip: &Rc<Tooltip>) {
        *self.show_tooltip.borrow_mut() = None;
        self.show_task.cancel();
        if tooltip.container.has_parent() {
            self.hide_action(tooltip);
            self.reset_task.cancel();
            Timer::schedule(&self.reset_task, self.reset_time.get());
        }
    }

    /// Called when tooltip is shown. Default implementation sets actions to animate showing.
    pub fn show_action(&self, tooltip: &Rc<Tooltip>) {
        let action_time = if self.animations.get() {
            if self.time.get() > 0.0 { 0.5 } else { 0.15 }
        } else {
            0.1
        };
        let container = tooltip.container.clone();
        container.set_transform(true);
        container.add_action(Actions::parallel(vec![
            Actions::fade_in_interp(action_time, Some(&interp::fade)),
            Actions::scale_to_interp(1.0, 1.0, action_time, Some(&interp::fade)),
        ]));
    }

    /// Called when tooltip is hidden. Default implementation sets actions to animate hiding and to remove the element from
    /// the stage when the actions are complete.
    pub fn hide_action(&self, tooltip: &Rc<Tooltip>) {
        tooltip.container.add_action(Actions::sequence(vec![
            Actions::parallel(vec![Actions::alpha_interp(0.2, 0.2, Some(&interp::fade)), Actions::scale_to_interp(0.05, 0.05, 0.2, Some(&interp::fade))]),
            Actions::remove(),
        ]));
    }

    pub fn instant(&self) {
        self.time.set(0.0);
        self.show_task.run();
        self.show_task.cancel();
    }

    /// The `Rc` of this manager.
    pub fn self_rc(&self) -> Rc<Tooltips> {
        self.me.upgrade().unwrap()
    }
}
