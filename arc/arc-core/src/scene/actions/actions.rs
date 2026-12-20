// port of: Arc-160.8/arc-core/src/arc/scene/actions/Actions.java

//! Static convenience methods for using pooled actions, intended for static import.
//! @author Nathan Sweet
//!
//! Port notes: actions are not pooled (see `Action`); each method returns a new `Rc<…Action>`. Overloads are suffixed, and
//! the optional `Interp` arguments are `Option<&'static dyn Interp>`.

use crate::scene::element::ElementExt;
use std::rc::Rc;

use super::add_action::AddAction;
use super::add_listener_action::AddListenerAction;
use super::after_action::AfterAction;
use super::alpha_action::AlphaAction;
use super::color_action::ColorAction;
use super::delay_action::DelayAction;
use super::layout_action::LayoutAction;
use super::move_by_action::MoveByAction;
use super::move_to_action::MoveToAction;
use super::origin_action::OriginAction;
use super::parallel_action::ParallelAction;
use super::remove_action::RemoveAction;
use super::remove_actor_action::RemoveActorAction;
use super::remove_listener_action::RemoveListenerAction;
use super::repeat_action::RepeatAction;
use super::rotate_by_action::RotateByAction;
use super::rotate_to_action::RotateToAction;
use super::runnable_action::RunnableAction;
use super::scale_by_action::ScaleByAction;
use super::scale_to_action::ScaleToAction;
use super::sequence_action::SequenceAction;
use super::size_by_action::SizeByAction;
use super::size_to_action::SizeToAction;
use super::time_scale_action::TimeScaleAction;
use super::touchable_action::TouchableAction;
use super::translate_by_action::TranslateByAction;
use super::visible_action::VisibleAction;
use crate::graphics::color::Color;
use crate::graphics::g2d::batch::Runnable;
use crate::math::interp::Interp;
use crate::scene::action::{Action, ActionRef};
use crate::scene::element::ElementRef;
use crate::scene::event::event_listener::EventListenerRef;
use crate::scene::event::touchable::Touchable;

type I = Option<&'static dyn Interp>;

pub struct Actions;

impl Actions {
    /// Adds the specified action to the target element.
    pub fn add_action(action: ActionRef) -> Rc<AddAction> {
        let add_action = Rc::new(AddAction::new());
        add_action.set_action(Some(action));
        add_action
    }

    /// `addAction(Action action, Element targetActor)`
    pub fn add_action_to(action: ActionRef, target_actor: &ElementRef) -> Rc<AddAction> {
        let add_action = Rc::new(AddAction::new());
        add_action.set_target(Some(target_actor));
        add_action.set_action(Some(action));
        add_action
    }

    /// Removes the specified action from the target element.
    pub fn remove_action(action: ActionRef) -> Rc<RemoveAction> {
        let remove_action = Rc::new(RemoveAction::new());
        remove_action.set_action(Some(action));
        remove_action
    }

    /// `removeAction(Action action, Element targetActor)`
    pub fn remove_action_from(action: ActionRef, target_actor: &ElementRef) -> Rc<RemoveAction> {
        let remove_action = Rc::new(RemoveAction::new());
        remove_action.set_target(Some(target_actor));
        remove_action.set_action(Some(action));
        remove_action
    }

    pub fn origin_center() -> ActionRef {
        Rc::new(OriginAction::new())
    }
    pub fn move_to_interp(x: f32, y: f32, duration: f32, interpolation: I) -> Rc<MoveToAction> {
        let action = Rc::new(MoveToAction::new());
        action.set_position(x, y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn move_to_duration(x: f32, y: f32, duration: f32) -> Rc<MoveToAction> {
        Self::move_to_interp(x, y, duration, None)
    }

    pub fn move_to(x: f32, y: f32) -> Rc<MoveToAction> {
        Self::move_to_interp(x, y, 0.0, None)
    }

    pub fn move_to_aligned_interp(x: f32, y: f32, alignment: i32, duration: f32, interpolation: I) -> Rc<MoveToAction> {
        let action = Rc::new(MoveToAction::new());
        action.set_position_align(x, y, alignment);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn move_to_aligned_duration(x: f32, y: f32, alignment: i32, duration: f32) -> Rc<MoveToAction> {
        Self::move_to_aligned_interp(x, y, alignment, duration, None)
    }

    pub fn move_to_aligned(x: f32, y: f32, alignment: i32) -> Rc<MoveToAction> {
        Self::move_to_aligned_interp(x, y, alignment, 0.0, None)
    }

    pub fn move_by_interp(amount_x: f32, amount_y: f32, duration: f32, interpolation: I) -> Rc<MoveByAction> {
        let action = Rc::new(MoveByAction::new());
        action.set_amount(amount_x, amount_y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn move_by_duration(amount_x: f32, amount_y: f32, duration: f32) -> Rc<MoveByAction> {
        Self::move_by_interp(amount_x, amount_y, duration, None)
    }

    pub fn move_by(amount_x: f32, amount_y: f32) -> Rc<MoveByAction> {
        Self::move_by_interp(amount_x, amount_y, 0.0, None)
    }

    pub fn translate_to(amount_x: f32, amount_y: f32) -> Rc<RunnableAction> {
        let action = Rc::new(RunnableAction::new());
        let weak = Rc::downgrade(&action);
        action.set_runnable(Some(Rc::new(move || {
            let action = weak.upgrade().unwrap();
            let actor = action.base.actor().unwrap_or_else(|| panic!("NullPointerException: actor is null"));
            actor.set_translation(amount_x, amount_y);
        })));
        action
    }

    pub fn translate_by_interp(amount_x: f32, amount_y: f32, duration: f32, interpolation: I) -> Rc<TranslateByAction> {
        let action = Rc::new(TranslateByAction::new());
        action.set_amount(amount_x, amount_y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn translate_by_duration(amount_x: f32, amount_y: f32, duration: f32) -> Rc<TranslateByAction> {
        Self::translate_by_interp(amount_x, amount_y, duration, None)
    }

    pub fn translate_by(amount_x: f32, amount_y: f32) -> Rc<TranslateByAction> {
        Self::translate_by_interp(amount_x, amount_y, 0.0, None)
    }

    pub fn size_to_interp(x: f32, y: f32, duration: f32, interpolation: I) -> Rc<SizeToAction> {
        let action = Rc::new(SizeToAction::new());
        action.set_size(x, y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn size_to_duration(x: f32, y: f32, duration: f32) -> Rc<SizeToAction> {
        Self::size_to_interp(x, y, duration, None)
    }

    pub fn size_to(x: f32, y: f32) -> Rc<SizeToAction> {
        Self::size_to_interp(x, y, 0.0, None)
    }

    pub fn size_by_interp(amount_x: f32, amount_y: f32, duration: f32, interpolation: I) -> Rc<SizeByAction> {
        let action = Rc::new(SizeByAction::new());
        action.set_amount(amount_x, amount_y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn size_by_duration(amount_x: f32, amount_y: f32, duration: f32) -> Rc<SizeByAction> {
        Self::size_by_interp(amount_x, amount_y, duration, None)
    }

    pub fn size_by(amount_x: f32, amount_y: f32) -> Rc<SizeByAction> {
        Self::size_by_interp(amount_x, amount_y, 0.0, None)
    }

    pub fn scale_to_interp(x: f32, y: f32, duration: f32, interpolation: I) -> Rc<ScaleToAction> {
        let action = Rc::new(ScaleToAction::new());
        action.set_scale(x, y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn scale_to_duration(x: f32, y: f32, duration: f32) -> Rc<ScaleToAction> {
        Self::scale_to_interp(x, y, duration, None)
    }

    pub fn scale_to(x: f32, y: f32) -> Rc<ScaleToAction> {
        Self::scale_to_interp(x, y, 0.0, None)
    }

    pub fn scale_by_interp(amount_x: f32, amount_y: f32, duration: f32, interpolation: I) -> Rc<ScaleByAction> {
        let action = Rc::new(ScaleByAction::new());
        action.set_amount(amount_x, amount_y);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn scale_by_duration(amount_x: f32, amount_y: f32, duration: f32) -> Rc<ScaleByAction> {
        Self::scale_by_interp(amount_x, amount_y, duration, None)
    }

    pub fn scale_by(amount_x: f32, amount_y: f32) -> Rc<ScaleByAction> {
        Self::scale_by_interp(amount_x, amount_y, 0.0, None)
    }

    pub fn rotate_to_interp(rotation: f32, duration: f32, interpolation: I) -> Rc<RotateToAction> {
        let action = Rc::new(RotateToAction::new());
        action.set_rotation(rotation);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn rotate_to_duration(rotation: f32, duration: f32) -> Rc<RotateToAction> {
        Self::rotate_to_interp(rotation, duration, None)
    }

    pub fn rotate_to(rotation: f32) -> Rc<RotateToAction> {
        Self::rotate_to_interp(rotation, 0.0, None)
    }

    pub fn rotate_by_interp(rotation_amount: f32, duration: f32, interpolation: I) -> Rc<RotateByAction> {
        let action = Rc::new(RotateByAction::new());
        action.set_amount(rotation_amount);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn rotate_by_duration(rotation_amount: f32, duration: f32) -> Rc<RotateByAction> {
        Self::rotate_by_interp(rotation_amount, duration, None)
    }

    pub fn rotate_by(rotation_amount: f32) -> Rc<RotateByAction> {
        Self::rotate_by_interp(rotation_amount, 0.0, None)
    }

    /// Transitions from the color at the time this action starts to the specified color.
    pub fn color_interp(color: &Color, duration: f32, interpolation: I) -> Rc<ColorAction> {
        let action = Rc::new(ColorAction::new());
        action.set_end_color(color);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn color_duration(color: &Color, duration: f32) -> Rc<ColorAction> {
        Self::color_interp(color, duration, None)
    }

    pub fn color(color: &Color) -> Rc<ColorAction> {
        Self::color_interp(color, 0.0, None)
    }

    /// Transitions from the alpha at the time this action starts to the specified alpha.
    pub fn alpha_interp(a: f32, duration: f32, interpolation: I) -> Rc<AlphaAction> {
        let action = Rc::new(AlphaAction::new());
        action.set_alpha(a);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn alpha_duration(a: f32, duration: f32) -> Rc<AlphaAction> {
        Self::alpha_interp(a, duration, None)
    }

    pub fn alpha(a: f32) -> Rc<AlphaAction> {
        Self::alpha_interp(a, 0.0, None)
    }

    /// Transitions from the alpha at the time this action starts to an alpha of 0.
    pub fn fade_out(duration: f32) -> Rc<AlphaAction> {
        Self::alpha_interp(0.0, duration, None)
    }

    /// `fadeOut(float duration, Interp interpolation)`
    pub fn fade_out_interp(duration: f32, interpolation: I) -> Rc<AlphaAction> {
        let action = Rc::new(AlphaAction::new());
        action.set_alpha(0.0);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    /// Transitions from the alpha at the time this action starts to an alpha of 1.
    pub fn fade_in(duration: f32) -> Rc<AlphaAction> {
        Self::alpha_interp(1.0, duration, None)
    }

    /// `fadeIn(float duration, Interp interpolation)`
    pub fn fade_in_interp(duration: f32, interpolation: I) -> Rc<AlphaAction> {
        let action = Rc::new(AlphaAction::new());
        action.set_alpha(1.0);
        action.set_duration(duration);
        action.set_interpolation(interpolation);
        action
    }

    pub fn show() -> Rc<VisibleAction> {
        Self::visible(true)
    }

    pub fn hide() -> Rc<VisibleAction> {
        Self::visible(false)
    }

    pub fn visible(visible: bool) -> Rc<VisibleAction> {
        let action = Rc::new(VisibleAction::new());
        action.set_visible(visible);
        action
    }

    pub fn touchable(touchable: Touchable) -> Rc<TouchableAction> {
        let action = Rc::new(TouchableAction::new());
        action.touchable(touchable);
        action
    }

    pub fn remove() -> Rc<RemoveActorAction> {
        Rc::new(RemoveActorAction::new())
    }

    /// `remove(Element removeActor)`
    pub fn remove_actor(remove_actor: &ElementRef) -> Rc<RemoveActorAction> {
        let action = Rc::new(RemoveActorAction::new());
        action.set_target(Some(remove_actor));
        action
    }

    pub fn delay(duration: f32) -> Rc<DelayAction> {
        let action = Rc::new(DelayAction::new());
        action.set_duration(duration);
        action
    }

    /// `delay(float duration, Action delayedAction)`
    pub fn delay_action(duration: f32, delayed_action: ActionRef) -> Rc<DelayAction> {
        let action = Rc::new(DelayAction::new());
        action.set_duration(duration);
        action.set_action(Some(delayed_action));
        action
    }

    pub fn time_scale(scale: f32, scaled_action: ActionRef) -> Rc<TimeScaleAction> {
        let action = Rc::new(TimeScaleAction::new());
        action.set_scale(scale);
        action.set_action(Some(scaled_action));
        action
    }

    /// `sequence(Action... actions)` (and the 0 to 5 argument overloads)
    pub fn sequence(actions: Vec<ActionRef>) -> Rc<SequenceAction> {
        let action = Rc::new(SequenceAction::new());
        for a in actions {
            action.add_action(a);
        }
        action
    }

    /// `parallel(Action... actions)` (and the 0 to 5 argument overloads)
    pub fn parallel(actions: Vec<ActionRef>) -> Rc<ParallelAction> {
        let action = Rc::new(ParallelAction::new());
        for a in actions {
            action.add_action(a);
        }
        action
    }

    pub fn repeat(count: i32, repeated_action: ActionRef) -> Rc<RepeatAction> {
        let action = Rc::new(RepeatAction::new());
        action.set_count(count);
        action.set_action(Some(repeated_action));
        action
    }

    pub fn forever(repeated_action: ActionRef) -> Rc<RepeatAction> {
        let action = Rc::new(RepeatAction::new());
        action.set_count(RepeatAction::FOREVER);
        action.set_action(Some(repeated_action));
        action
    }

    pub fn run(runnable: Runnable) -> Rc<RunnableAction> {
        let action = Rc::new(RunnableAction::new());
        action.set_runnable(Some(runnable));
        action
    }

    pub fn layout(enabled: bool) -> Rc<LayoutAction> {
        let action = Rc::new(LayoutAction::new());
        action.set_layout_enabled(enabled);
        action
    }

    pub fn after(action: ActionRef) -> Rc<AfterAction> {
        let after_action = Rc::new(AfterAction::new());
        after_action.set_action(Some(action));
        after_action
    }

    pub fn add_listener(listener: EventListenerRef, capture: bool) -> Rc<AddListenerAction> {
        let add_action = Rc::new(AddListenerAction::new());
        add_action.set_listener(Some(listener));
        add_action.set_capture(capture);
        add_action
    }

    /// `addListener(EventListener listener, boolean capture, Element targetActor)`
    pub fn add_listener_to(listener: EventListenerRef, capture: bool, target_actor: &ElementRef) -> Rc<AddListenerAction> {
        let add_action = Rc::new(AddListenerAction::new());
        add_action.set_target(Some(target_actor));
        add_action.set_listener(Some(listener));
        add_action.set_capture(capture);
        add_action
    }

    pub fn remove_listener(listener: EventListenerRef, capture: bool) -> Rc<RemoveListenerAction> {
        let add_action = Rc::new(RemoveListenerAction::new());
        add_action.set_listener(Some(listener));
        add_action.set_capture(capture);
        add_action
    }

    /// `removeListener(EventListener listener, boolean capture, Element targetActor)`
    pub fn remove_listener_from(listener: EventListenerRef, capture: bool, target_actor: &ElementRef) -> Rc<RemoveListenerAction> {
        let add_action = Rc::new(RemoveListenerAction::new());
        add_action.set_target(Some(target_actor));
        add_action.set_listener(Some(listener));
        add_action.set_capture(capture);
        add_action
    }
}
