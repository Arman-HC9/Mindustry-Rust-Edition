// port of: Mindustry-160.8/core/src/mindustry/entities/comp/ChildComp.java

use std::rc::Rc;

use arc_core::math::angles::Angles;
use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Posc, Rotc)]
#[component]
pub struct ChildComp {
    parent: Option<Rc<dyn Posc>>,
    rot_with_parent: bool,
    offset_x: f32,
    offset_y: f32,
    offset_pos: f32,
    offset_rot: f32,
}

impl ChildComp {
    /// `add()`
    pub fn add<E: Childc + ?Sized>(this: &E) {
        if let Some(parent) = this.parent() {
            this.set_offset_x(this.x() - parent.get_x());
            this.set_offset_y(this.y() - parent.get_y());
            if this.rot_with_parent() {
                if let Some(r) = parent.as_rotc() {
                    this.set_offset_pos(-r.rotation());
                    this.set_offset_rot(this.rotation() - r.rotation());
                } else if let Some(rot) = parent.as_rot_block() {
                    this.set_offset_pos(-rot.build_rotation());
                    this.set_offset_rot(this.rotation() - rot.build_rotation());
                }
            }
        }
    }

    /// `update()`
    pub fn update<E: Childc + ?Sized>(this: &E) {
        if let Some(parent) = this.parent() {
            if this.rot_with_parent() {
                if let Some(r) = parent.as_rotc() {
                    this.set_x(parent.get_x() + Angles::trnsx_xy(r.rotation() + this.offset_pos(), this.offset_x(), this.offset_y()));
                    this.set_y(parent.get_y() + Angles::trnsy_xy(r.rotation() + this.offset_pos(), this.offset_x(), this.offset_y()));
                    this.set_rotation(r.rotation() + this.offset_rot());
                } else if let Some(rot) = parent.as_rot_block() {
                    this.set_x(parent.get_x() + Angles::trnsx_xy(rot.build_rotation() + this.offset_pos(), this.offset_x(), this.offset_y()));
                    this.set_y(parent.get_y() + Angles::trnsy_xy(rot.build_rotation() + this.offset_pos(), this.offset_x(), this.offset_y()));
                    this.set_rotation(rot.build_rotation() + this.offset_rot());
                }
            } else {
                this.set_x(parent.get_x() + this.offset_x());
                this.set_y(parent.get_y() + this.offset_y());
            }
        }
    }
}
