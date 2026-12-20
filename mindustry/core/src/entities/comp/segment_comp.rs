// port of: Mindustry-160.8/core/src/mindustry/entities/comp/SegmentComp.java

use std::rc::{Rc, Weak};

use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::ai::types::command_ai::CommandAI;
use crate::async_::physics_process::PhysicsProcess;
use crate::gen_::*;

#[implements(Posc, Rotc, Hitboxc, Unitc)]
#[component]
pub struct SegmentComp {
    #[transient]
    parent_segment: Option<Weak<dyn Segmentc>>,
    #[transient]
    child_segment: Option<Rc<dyn Segmentc>>,
    #[transient]
    head_segment: Option<Weak<dyn Segmentc>>,
    #[transient]
    segment_index: i32,
    parent_id: i32,
}

impl SegmentComp {
    /// `isHead()`
    pub fn is_head<E: Segmentc + ?Sized>(this: &E) -> bool {
        this.parent_segment().and_then(|p| p.upgrade()).is_none()
    }

    /// `addChild(Unit other)`
    pub fn add_child<E: Segmentc + Unitc + ?Sized>(this: &E, other: Rc<dyn Unitc>) {
        if std::ptr::addr_eq(Rc::as_ptr(&other), this as *const E) {
            return;
        }

        if let Some(child) = this.child_segment() {
            child.set_parent_segment(None);
        }

        if let Some(seg) = other.rc_segmentc() {
            if let Some(p) = seg.parent_segment().and_then(|p| p.upgrade()) {
                p.set_child_segment(None);
            }

            this.set_child_segment(Some(seg.clone()));
            if let Some(me) = this.rc_segmentc() {
                seg.set_parent_segment(Some(Rc::downgrade(&me)));
            }
        }
    }

    /// `ignoreSolids()`
    #[replace]
    pub fn ignore_solids<E: Segmentc + Unitc + ?Sized>(this: &E) -> bool {
        this.is_flying() || this.parent_segment().and_then(|p| p.upgrade()).is_some()
    }

    // TODO make it phase through things.
    /// `update()`
    pub fn update<E: Segmentc + Unitc + ?Sized>(this: &E) {
        if this.child_segment().is_some_and(|c| !c.is_valid()) {
            this.set_child_segment(None);
        }

        if this.parent_segment().and_then(|p| p.upgrade()).is_some_and(|p| !p.is_valid()) {
            this.set_parent_segment(None);
        }

        if this.parent_segment().and_then(|p| p.upgrade()).is_none() {
            this.set_segment_index(0);
            if let Some(child) = this.child_segment() {
                if let Some(me) = this.rc_segmentc() {
                    this.set_head_segment(Some(Rc::downgrade(&me)));
                    child.update_segment(me.clone(), me, 1);
                }
            }
        }
    }

    /// `playerControllable()`
    #[replace]
    pub fn player_controllable<E: Segmentc + Unitc + ?Sized>(this: &E) -> bool {
        this.type_().player_controllable.get() && this.is_head()
    }

    /// `shouldUpdateController()`
    #[replace]
    pub fn should_update_controller<E: Segmentc + Unitc + ?Sized>(this: &E) -> bool {
        this.is_head()
    }

    /// `moving()`
    #[replace]
    pub fn moving<E: Segmentc + Unitc + ?Sized>(this: &E) -> bool {
        if this.is_head() {
            !this.vel().is_zero_margin(0.01)
        } else {
            this.delta_len() / Time::get().delta >= 0.01
        }
    }

    /// `collisionLayer()`
    #[replace]
    pub fn collision_layer<E: Segmentc + Unitc + ?Sized>(this: &E) -> i32 {
        if this.parent_segment().and_then(|p| p.upgrade()).is_some() {
            return -1;
        }

        let ty = this.type_();
        if ty.allow_leg_step.get() && ty.leg_physics_layer.get() {
            PhysicsProcess::layerLegs
        } else if this.is_grounded() {
            PhysicsProcess::layerGround
        } else {
            PhysicsProcess::layerFlying
        }
    }

    /// `isCommandable()`
    #[replace]
    pub fn is_commandable<E: Segmentc + Unitc + ?Sized>(this: &E) -> bool {
        this.parent_segment().and_then(|p| p.upgrade()).is_none() && (*this.controller()).controller_any().is::<CommandAI>()
    }

    /// `afterSync()`
    pub fn after_sync<E: Segmentc + Unitc + ?Sized>(this: &E) {
        Self::check_parent(this);
    }

    /// `afterReadAll()`
    pub fn after_read_all<E: Segmentc + Unitc + ?Sized>(this: &E) {
        Self::check_parent(this);
    }

    /// `beforeWrite()`
    pub fn before_write<E: Segmentc + Unitc + ?Sized>(this: &E) {
        this.set_parent_id(this.parent_segment().and_then(|p| p.upgrade()).map_or(-1, |p| p.id()));
    }

    /// `checkParent()`
    pub fn check_parent<E: Segmentc + Unitc + ?Sized>(this: &E) {
        if this.parent_id() != -1 {
            let parent = Groups::unit().get_by_id(this.parent_id());
            if let Some(seg) = parent.as_ref().and_then(|p| p.rc_segmentc()) {
                this.set_parent_segment(Some(Rc::downgrade(&seg)));
                if let Some(me) = this.rc_segmentc() {
                    seg.set_child_segment(Some(me));
                }
                return;
            }

            this.set_parent_id(-1);
        }

        // TODO should this unassign the parent's child too?
        this.set_parent_segment(None);
    }

    /// `updateSegment(Segmentc head, Segmentc parent, int index)`
    pub fn update_segment<E: Segmentc + Unitc + ?Sized>(this: &E, head: Rc<dyn Segmentc>, parent: Rc<dyn Segmentc>, index: i32) {
        let ty = this.type_();
        let mut rotation = Angles::clamp_range(this.rotation(), parent.rotation(), ty.segment_rotation_range.get());
        this.set_segment_index(index);
        this.set_head_segment(Some(Rc::downgrade(&head)));

        let head_delta = head.delta_len();
        // TODO should depend on the head's speed.
        if head_delta > 0.001 {
            rotation = Mathf::slerp_delta(rotation, parent.rotation(), ty.base_rotate_speed.get() * Mathf::clamp(head_delta / ty.speed.get() / Time::get().delta, 0.0, 1.0));
        }
        this.set_rotation(rotation);

        let mut move_vec = Vec2::default();
        move_vec.trns(rotation + 180.0, ty.segment_spacing.get()).add_xy(parent.x(), parent.y()).sub_xy(this.x(), this.y());
        let pref_speed = ty.speed.get() * Time::get().delta * 9999.0;
        this.move_vec(*move_vec.limit(pref_speed)); // TODO other segments are left behind

        if let Some(child) = this.child_segment() {
            if let Some(me) = this.rc_segmentc() {
                child.update_segment(head, me, index + 1);
            }
        }
    }
}
